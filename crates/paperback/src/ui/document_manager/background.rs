//! Documents are parsed on a worker thread, since a large one takes seconds or minutes and the window has to keep answering meanwhile (#885).

use std::{
	any::Any,
	cell::{Cell, RefCell},
	collections::HashMap,
	panic::{self, AssertUnwindSafe},
	sync::{Arc, Mutex, PoisonError},
	thread,
	time::Duration,
};

use paperback_core::session::DocumentSession;
use wx_utils::progress::{Ended, run_without_estimate};
use wxdragon::prelude::*;

use crate::ui::{app::when_unlocked, once};

/// A parse that ends sooner shows no window, since one that flashes up for every book only interrupts a screen reader.
const WINDOW_DELAY_MS: i32 = 1000;
const POLL: Duration = Duration::from_millis(50);

pub(crate) enum Parsed {
	Ready(Result<Box<DocumentSession>, String>),
	Cancelled,
}

/// The progress window's title and message, shown if the parse is still going after [`WINDOW_DELAY_MS`].
pub(crate) struct Window {
	pub title: String,
	pub message: String,
}

type Slot = Arc<Mutex<Option<Result<DocumentSession, String>>>>;

struct Job {
	done: Box<dyn FnOnce(Parsed)>,
	slot: Slot,
	windowed: bool,
}

thread_local! {
	static JOBS: RefCell<HashMap<u64, Job>> = RefCell::new(HashMap::new());
	static ACTIONS: RefCell<HashMap<u64, Box<dyn FnOnce()>>> = RefCell::new(HashMap::new());
	static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

fn next_id() -> u64 {
	let id = NEXT_ID.get();
	NEXT_ID.set(id.wrapping_add(1));
	id
}

/// Runs `action` on the UI thread once no modal holds the document manager or the config, so it can lock both. Call it on the UI thread.
pub(crate) fn when_free(action: impl FnOnce() + 'static) {
	let id = next_id();
	ACTIONS.with_borrow_mut(|actions| actions.insert(id, Box::new(action)));
	when_unlocked(move |_| {
		if let Some(action) = ACTIONS.with_borrow_mut(|actions| actions.remove(&id)) {
			action();
		}
	});
}

/// Runs `parse` on a worker thread and gives its result to `done` on the UI thread, once no modal holds the document manager or the config. With a `window`, a progress window comes up if the parse takes a while, and its Cancel gives `done` [`Parsed::Cancelled`] straight away; the parse itself can't be stopped, so its result is dropped when it comes.
pub(crate) fn parse_off_ui(
	frame: Frame,
	window: Option<Window>,
	parse: impl FnOnce() -> Result<DocumentSession, String> + Send + 'static,
	done: impl FnOnce(Parsed) + 'static,
) {
	let id = next_id();
	let slot: Slot = Arc::default();
	JOBS.with_borrow_mut(|jobs| {
		jobs.insert(id, Job { done: Box::new(done), slot: Arc::clone(&slot), windowed: false })
	});
	let worker_slot = Arc::clone(&slot);
	let spawned = thread::Builder::new().name("paperback-parse".into()).spawn(move || {
		// A parser that panics would otherwise leave the job, and any progress window, waiting for good.
		let result =
			panic::catch_unwind(AssertUnwindSafe(parse)).unwrap_or_else(|payload| Err(panic_message(&*payload)));
		*worker_slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
		when_unlocked(move |_| finish(id));
	});
	if let Err(err) = spawned {
		tracing::warn!(error = %err, "failed to spawn the parse worker thread");
		*slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(Err(err.to_string()));
		when_unlocked(move |_| finish(id));
		return;
	}
	if let Some(window) = window {
		once::after(&frame, WINDOW_DELAY_MS, move || show_window(frame, id, &window));
	}
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
	payload
		.downcast_ref::<&str>()
		.map(ToString::to_string)
		.or_else(|| payload.downcast_ref::<String>().cloned())
		.unwrap_or_else(|| "the reader stopped unexpectedly".to_owned())
}

/// Once a progress window has come up, it delivers the result instead, after it has closed.
fn finish(id: u64) {
	let job = JOBS.with_borrow_mut(|jobs| match jobs.get(&id) {
		Some(job) if !job.windowed => jobs.remove(&id),
		_ => None,
	});
	if let Some(job) = job {
		deliver(job);
	}
}

fn deliver(job: Job) {
	let result = job.slot.lock().unwrap_or_else(PoisonError::into_inner).take();
	(job.done)(result.map_or(Parsed::Cancelled, |result| Parsed::Ready(result.map(Box::new))));
}

fn show_window(frame: Frame, id: u64, window: &Window) {
	let slot = JOBS.with_borrow_mut(|jobs| {
		jobs.get_mut(&id).map(|job| {
			job.windowed = true;
			Arc::clone(&job.slot)
		})
	});
	let Some(slot) = slot else { return };
	tracing::info!("parsing is taking a while; showing a progress window");
	run_without_estimate(
		&frame,
		&window.title,
		&window.message,
		move |progress| {
			while slot.lock().unwrap_or_else(PoisonError::into_inner).is_none() && !progress.is_cancelled() {
				thread::sleep(POLL);
			}
		},
		move |(), ended| {
			when_unlocked(move |_| {
				let Some(job) = JOBS.with_borrow_mut(|jobs| jobs.remove(&id)) else { return };
				if ended == Ended::Cancelled {
					tracing::info!("parsing cancelled; its result will be dropped");
					(job.done)(Parsed::Cancelled);
				} else {
					deliver(job);
				}
			});
		},
	);
}
