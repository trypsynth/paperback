//! What a panic ends. One while a document is being read fails that document, as a file no parser expected shouldn't close the others. Anywhere else it still ends the desktop app, since going on with a lock poisoned or a change half made is worse, and the UI toolkit would otherwise swallow it and do just that. The phone apps leave it to uniffi, which turns it into an error for Swift or Kotlin.

use std::{
	any::Any,
	cell::Cell,
	panic::{self, AssertUnwindSafe},
	process,
	sync::{
		Once,
		atomic::{AtomicUsize, Ordering},
	},
};

thread_local! {
	static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// How many [`catch`]es are running, since rayon runs their work on threads that don't know about them.
static CATCHING: AtomicUsize = AtomicUsize::new(0);

struct Caught;

impl Caught {
	fn new() -> Self {
		DEPTH.set(DEPTH.get() + 1);
		CATCHING.fetch_add(1, Ordering::SeqCst);
		Self
	}
}

impl Drop for Caught {
	fn drop(&mut self) {
		DEPTH.set(DEPTH.get() - 1);
		CATCHING.fetch_sub(1, Ordering::SeqCst);
	}
}

/// Runs `work`, giving what it panicked with as the error. `work` must own what it changes, or leave it fit to use.
pub fn catch<T>(work: impl FnOnce() -> T) -> Result<T, String> {
	let _caught = Caught::new();
	panic::catch_unwind(AssertUnwindSafe(work)).map_err(|payload| message(&*payload))
}

/// Runs `work` on a thread whose panic is passed on to the one that joins it, which has to be in a [`catch`].
pub(crate) fn passed_on<T>(work: impl FnOnce() -> T) -> T {
	let _caught = Caught::new();
	work()
}

fn message(payload: &(dyn Any + Send)) -> String {
	payload
		.downcast_ref::<&str>()
		.map(ToString::to_string)
		.or_else(|| payload.downcast_ref::<String>().cloned())
		.unwrap_or_else(|| "the reader stopped unexpectedly".to_owned())
}

fn are_caught() -> bool {
	DEPTH.try_with(Cell::get).unwrap_or(0) > 0
		|| (rayon::current_thread_index().is_some() && CATCHING.load(Ordering::SeqCst) > 0)
}

/// Makes a panic outside [`catch`] end the process, once whatever hook is set by now has recorded it. For the desktop app; see the top of this file.
pub fn end_process_unless_caught() {
	static INSTALL: Once = Once::new();
	INSTALL.call_once(|| {
		let record = panic::take_hook();
		panic::set_hook(Box::new(move |info| {
			record(info);
			if !are_caught() {
				process::abort();
			}
		}));
	});
}

#[cfg(test)]
mod tests {
	use std::{env, process::Command, thread};

	use rayon::prelude::*;

	use super::*;

	#[test]
	fn a_panic_becomes_the_error() {
		assert_eq!(catch(|| 5), Ok(5));
		assert_eq!(catch(|| panic!("page {}", 3)), Err::<(), _>("page 3".to_string()));
		assert_eq!(DEPTH.get(), 0);
	}

	#[test]
	fn a_panic_on_a_thread_the_work_started_is_caught_too() {
		assert!(catch(|| assert!((0..100).into_par_iter().all(|_| are_caught()))).is_ok());
		let known = catch(|| thread::scope(|scope| scope.spawn(|| passed_on(are_caught)).join().unwrap()));
		assert_eq!(known, Ok(true));
	}

	#[test]
	fn a_panic_nothing_catches_ends_the_process() {
		const CHILD: &str = "PAPERBACK_TEST_UNCAUGHT_PANIC";
		if env::var_os(CHILD).is_some() {
			end_process_unless_caught();
			assert!(catch(|| panic!("caught")).is_err());
			let _ = thread::spawn(|| panic!("not caught")).join();
			process::exit(0);
		}
		let ended = Command::new(env::current_exe().unwrap())
			.args(["--exact", "panics::tests::a_panic_nothing_catches_ends_the_process", "--nocapture"])
			.env(CHILD, "1")
			.output()
			.unwrap();
		let said = String::from_utf8_lossy(&ended.stderr);
		assert!(!ended.status.success());
		assert!(said.contains("not caught"), "{said}");
	}
}
