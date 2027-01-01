use std::{cell::RefCell, collections::VecDeque, mem, path::Path, rc::Rc, sync::Mutex};

use live_region::LiveRegion;
use paperback_core::{config::ConfigManager, parser::is_remote_url};
use wxdragon::prelude::*;

use super::{
	DocumentManager, ensure_parser_ready_for_path, links::open_links_then, rebuild_menu_bar, update_title_from_manager,
};
use crate::{
	scanning::store,
	ui::{once, scan_session},
};

#[derive(Default)]
struct RestoreState {
	restored: bool,
	closing: bool,
}

pub(super) fn schedule_restore_documents(
	frame: Frame,
	doc_manager: Rc<Mutex<DocumentManager>>,
	config: Rc<Mutex<ConfigManager>>,
	live_region: LiveRegion,
) {
	store::repair_added_to();
	let restore = config.lock().unwrap().get_app_bool("restore_previous_documents", true);
	if !restore {
		// Nothing is reopened, so scans in progress left from last time are offered once the window is up.
		offer_unsaved_scans_soon(frame, doc_manager, config);
		return;
	}
	let state = Rc::new(Mutex::new(RestoreState::default()));
	let state_for_close = Rc::clone(&state);
	frame.on_close(move |_event| {
		state_for_close.lock().unwrap().closing = true;
	});
	let state_for_destroy = Rc::clone(&state);
	frame.on_destroy(move |_event| {
		state_for_destroy.lock().unwrap().closing = true;
	});
	let state_for_idle = Rc::clone(&state);
	frame.on_idle(move |_event| {
		let mut state = state_for_idle.lock().unwrap();
		if state.restored || state.closing {
			return;
		}
		// The first idle event can come inside a modal dialog's loop, such as Open As for a file given on the command line, while it holds the config or the document manager; a later one comes once it closes.
		if config.try_lock().is_err() || doc_manager.try_lock().is_err() {
			return;
		}
		state.restored = true;
		drop(state);
		let pre_restore_active = doc_manager.lock().unwrap().active_tab_index();
		let active_path = config.lock().unwrap().get_app_string("active_document", "");
		let paths = config.lock().unwrap().get_opened_documents();
		tracing::info!(count = paths.len(), "restoring previously open documents");
		let plan = {
			let cfg = config.lock().unwrap();
			plan(paths, |link| cfg.get_document_download_size(link), RESTORE_DOWNLOAD_LIMIT)
		};
		// A document opened from the command line keeps the focus; otherwise the one read last takes it, or the first when that one isn't among them.
		let select = pre_restore_active.is_none().then(|| first_to_open(&plan.files, &active_path)).flatten();
		let queue = order(&plan.files, select.as_deref());
		let restoring = Restoring {
			frame,
			doc_manager: Rc::clone(&doc_manager),
			config: Rc::clone(&config),
			live_region,
			files: plan.files,
			queue,
			select,
			failed: Vec::new(),
			links: plan.links,
			dropped: plan.dropped,
			pre_restore_active,
			active_path,
		};
		restore_next(&Rc::new(RefCell::new(restoring)));
	});
}

/// The documents left open last time, opened in the background one after another, the one read last first, so the window is usable while the rest come in.
struct Restoring {
	frame: Frame,
	doc_manager: Rc<Mutex<DocumentManager>>,
	config: Rc<Mutex<ConfigManager>>,
	live_region: LiveRegion,
	/// In the order of their tabs.
	files: Vec<String>,
	queue: VecDeque<String>,
	select: Option<String>,
	failed: Vec<String>,
	links: Vec<String>,
	dropped: Vec<String>,
	pre_restore_active: Option<usize>,
	active_path: String,
}

fn restore_next(restoring: &Rc<RefCell<Restoring>>) {
	loop {
		let Some(path_str) = restoring.borrow_mut().queue.pop_front() else {
			finish_restoring(restoring);
			return;
		};
		let (frame, doc_manager, config, label, select, at) = {
			let state = restoring.borrow();
			let at = tab_after(&state.files, &path_str, &state.doc_manager.lock().unwrap());
			(
				state.frame,
				Rc::clone(&state.doc_manager),
				Rc::clone(&state.config),
				state.live_region,
				state.select.as_deref() == Some(path_str.as_str()),
				at,
			)
		};
		let path = Path::new(&path_str);
		let ready = if path.exists() {
			scan_session::prepare_to_reopen(path, label) && ensure_parser_ready_for_path(&frame, path, &config)
		} else {
			tracing::info!(path = %path.display(), "previously open document is missing; forgetting it");
			false
		};
		let next = Rc::clone(restoring);
		let reported = path_str.clone();
		let started = ready
			&& doc_manager.lock().unwrap().open_file_restore(&doc_manager, path, at, select, move |dm, opened| {
				if !opened {
					next.borrow_mut().failed.push(reported);
				}
				if opened && select {
					// A large book keeps the window busy for seconds, and a screen reader told about focus meanwhile is left silent on it (#920); repeating it costs nothing otherwise.
					focus_again_once_settled(&next.borrow().frame, dm);
				}
				restore_next(&next);
			});
		if started {
			return;
		}
		restoring.borrow_mut().failed.push(path_str);
	}
}

fn finish_restoring(restoring: &Rc<RefCell<Restoring>>) {
	let mut state = restoring.borrow_mut();
	let (frame, dm, cfg) = (state.frame, Rc::clone(&state.doc_manager), Rc::clone(&state.config));
	{
		let mut config = cfg.lock().unwrap();
		// A link too large to download again stays in the recent documents only.
		for path in state.failed.iter().chain(&state.dropped) {
			config.remove_opened_document(path);
		}
		config.flush();
	}
	let links = mem::take(&mut state.links);
	let reselect = !links.is_empty();
	let (pre_restore_active, active_path) = (state.pre_restore_active, mem::take(&mut state.active_path));
	let nothing_selected = state.select.is_none();
	drop(state);
	// After the links open, since opening them selects their tabs.
	open_links_then(&frame, &dm.clone(), &cfg.clone(), links, move || {
		if reselect {
			select_restored_tab(&dm, pre_restore_active, &active_path);
		}
		update_title_from_manager(&frame, &dm.lock().unwrap());
		rebuild_menu_bar(&frame, &dm, &cfg);
		if reselect || nothing_selected {
			dm.lock().unwrap().restore_focus();
			focus_again_once_settled(&frame, &dm);
		}
		scan_session::offer_unsaved_scans(frame, &dm, &cfg);
	});
}

fn offer_unsaved_scans_soon(frame: Frame, doc_manager: Rc<Mutex<DocumentManager>>, config: Rc<Mutex<ConfigManager>>) {
	let timer_holder: Rc<RefCell<Option<Timer<Frame>>>> = Rc::new(RefCell::new(None));
	let holder = Rc::clone(&timer_holder);
	let timer = Timer::new(&frame);
	timer.on_tick(move |_event| {
		// The tick can come inside a modal holding the manager, such as the password prompt for a file given on the command line, where locking it hung the app; it tries again later instead.
		if doc_manager.try_lock().is_err() || config.try_lock().is_err() {
			if let Some(timer) = holder.borrow().as_ref() {
				timer.start(OFFER_DELAY_MS, true);
			}
			return;
		}
		*holder.borrow_mut() = None;
		scan_session::offer_unsaved_scans(frame, &doc_manager, &config);
	});
	if timer.start(OFFER_DELAY_MS, true) {
		*timer_holder.borrow_mut() = Some(timer);
	}
}

/// After the window has come up and the screen reader has spoken it.
const OFFER_DELAY_MS: i32 = 1500;

const RESTORE_DOWNLOAD_LIMIT: u64 = 2 * 1024 * 1024;

fn select_restored_tab(doc_manager: &Rc<Mutex<DocumentManager>>, pre_restore_active: Option<usize>, active_path: &str) {
	let dm = doc_manager.lock().unwrap();
	let target = pre_restore_active
		.or_else(|| if active_path.is_empty() { None } else { dm.find_tab_by_path(Path::new(active_path)) });
	if let Some(index) = target {
		dm.notebook().set_selection(index);
	}
}

/// Long enough for a large book to finish laying out, short enough not to move a reader from under their first keystroke.
const FOCUS_SETTLE_DELAY_MS: i32 = 250;

fn focus_again_once_settled(frame: &Frame, doc_manager: &Rc<Mutex<DocumentManager>>) {
	let doc_manager = Rc::clone(doc_manager);
	once::after(frame, FOCUS_SETTLE_DELAY_MS, move || {
		let dm = doc_manager.lock().unwrap();
		dm.restore_focus();
		// Focus is usually already on the text, and refocusing tells a screen reader nothing, so the retry announces itself.
		#[cfg(target_os = "windows")]
		dm.announce_focus();
	});
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct RestorePlan {
	files: Vec<String>,
	links: Vec<String>,
	dropped: Vec<String>,
}

pub(super) fn plan(paths: Vec<String>, size_of: impl Fn(&str) -> Option<u64>, limit: u64) -> RestorePlan {
	let mut plan = RestorePlan::default();
	for path in paths {
		if !is_remote_url(&path) {
			plan.files.push(path);
		} else if size_of(&path).is_some_and(|size| size <= limit) {
			plan.links.push(path);
		} else {
			plan.dropped.push(path);
		}
	}
	plan
}

/// The document to open first and select: the one read last, or else the first.
fn first_to_open(files: &[String], active_path: &str) -> Option<String> {
	files.iter().find(|path| *path == active_path).or_else(|| files.first()).cloned()
}

/// `first`, then the rest in the order of their tabs.
pub(super) fn order(files: &[String], first: Option<&str>) -> VecDeque<String> {
	first
		.map(ToString::to_string)
		.into_iter()
		.chain(files.iter().filter(|path| Some(path.as_str()) != first).cloned())
		.collect()
}

/// Where `path`'s tab goes so the tabs keep their order: before the first open tab of a document that came after it, or at the end.
fn tab_after(files: &[String], path: &str, dm: &DocumentManager) -> Option<usize> {
	let later = files.iter().skip_while(|file| *file != path).skip(1);
	later.filter_map(|file| dm.find_tab_by_path(Path::new(file))).min()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_document_read_last_opens_first_and_the_rest_keep_their_order() {
		let files = strings(&["a", "b", "c", "d"]);
		assert_eq!(order(&files, Some("c")), strings(&["c", "a", "b", "d"]));
		assert_eq!(order(&files, None), strings(&["a", "b", "c", "d"]));
		assert_eq!(first_to_open(&files, "c").as_deref(), Some("c"));
		assert_eq!(first_to_open(&files, "gone").as_deref(), Some("a"));
		assert_eq!(first_to_open(&[], "c"), None);
	}

	fn strings(items: &[&str]) -> Vec<String> {
		items.iter().map(ToString::to_string).collect()
	}

	#[test]
	fn plan_downloads_again_only_the_links_whose_last_download_was_small() {
		let sizes = |link: &str| match link {
			"https://a.org/small.epub" => Some(100),
			"https://a.org/limit.epub" => Some(1_000),
			"https://a.org/large.pdf" => Some(1_001),
			_ => None,
		};
		let paths = strings(&[
			"https://a.org/large.pdf",
			"C:\\books\\one.epub",
			"https://a.org/small.epub",
			"https://a.org/never-sized.epub",
			"C:\\books\\two.epub",
			"https://a.org/limit.epub",
		]);
		assert_eq!(
			plan(paths, sizes, 1_000),
			RestorePlan {
				files: strings(&["C:\\books\\one.epub", "C:\\books\\two.epub"]),
				links: strings(&["https://a.org/small.epub", "https://a.org/limit.epub"]),
				dropped: strings(&["https://a.org/large.pdf", "https://a.org/never-sized.epub"]),
			}
		);
	}
}
