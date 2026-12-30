//! Reads open documents again off the UI thread, after a setting that changes their text or a change to their file (#1425). A document keeps the text it has, and can be read, until its new text is ready.

use std::{
	cell::Cell,
	path::PathBuf,
	rc::Rc,
	sync::Mutex,
	time::{Duration, Instant},
};

use live_region::Priority;
use paperback_core::{document::ParseSettings, parser::PASSWORD_REQUIRED_ERROR_PREFIX, session::DocumentSession};
use patois::t;

use super::{
	DocumentManager,
	background::{Parsed, Read, parse_off_ui, when_free},
	lifecycle::{build_document_load_error_message, prompt_for_password, show_error_dialog},
	ocr::{joins_lines, restore_recognized},
	reload::{FileFingerprint, install_session, parse_settings, parse_with_text, read_fingerprint},
};
use crate::{
	ui::{
		main_window::update_title_from_manager, navigation::announce_for_command, once, readability::readability_style,
	},
	working_copy::WorkingCopy,
};

/// A setting that takes longer than this to show says when it has, since the reader has gone back to reading by then.
const TELL_AFTER: Duration = Duration::from_secs(1);
const HELD_RETRY_MS: i32 = 250;

thread_local! {
	static HOLDS: Cell<u32> = const { Cell::new(0) };
}

/// Keeps every document's text as it is while it lives, for a dialog that lists places in the text and goes to the one chosen.
pub struct TextHold(());

impl TextHold {
	pub fn new() -> Self {
		HOLDS.set(HOLDS.get() + 1);
		Self(())
	}

	fn any() -> bool {
		HOLDS.get() > 0
	}
}

impl Drop for TextHold {
	fn drop(&mut self) {
		HOLDS.set(HOLDS.get() - 1);
	}
}

/// How the reader hears that a document has been read again. In order of which wins when two are asked for together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Tell {
	/// Only if it took a while.
	IfSlow,
	/// Once the screen reader has finished what it's saying, as the reader didn't ask.
	Politely,
	Asked {
		from_keyboard: bool,
	},
}

pub(super) struct Request {
	/// Its file changed or the reader asked, so it's read even under the same settings, and its password asked for again if it has a new one.
	file: bool,
	tell: Tell,
	/// A link's new download, which takes the place of the tab's copy once it has been read.
	copy: Option<WorkingCopy>,
}

impl Request {
	pub(super) const fn settings() -> Self {
		Self { file: false, tell: Tell::IfSlow, copy: None }
	}

	pub(super) const fn file(tell: Tell) -> Self {
		Self { file: true, tell, copy: None }
	}

	pub(super) const fn download(copy: WorkingCopy, from_keyboard: bool) -> Self {
		Self { file: true, tell: Tell::Asked { from_keyboard }, copy: Some(copy) }
	}

	fn and(self, older: Option<Self>) -> Self {
		let Some(older) = older else { return self };
		Self { file: self.file || older.file, tell: self.tell.max(older.tell), copy: self.copy.or(older.copy) }
	}
}

/// What a tab knows of its reading in the background.
pub(super) struct Reading {
	id: u64,
	file: bool,
	/// Its text was replaced some other way meanwhile, so what comes back would be older.
	pub(super) outdated: bool,
	/// OCR put more pages in the old text meanwhile.
	pub(super) recognized: bool,
}

/// What the reading itself was started with.
struct Started {
	id: u64,
	request: Request,
	settings: ParseSettings,
	local_path: PathBuf,
	/// From before the reading, so a change to the file during it is still noticed.
	fingerprint: Option<FileFingerprint>,
	/// One the reader has just typed.
	password: Option<String>,
	at: Instant,
}

impl DocumentManager {
	/// Reads the tab's document again once nothing else is reading it. The active one starts straight away.
	pub(super) fn read_again(&mut self, index: usize, request: Request) {
		let Some(tab) = self.tabs.get_mut(index) else { return };
		tab.read_next = Some(request.and(tab.read_next.take()));
		self.start_waiting_reads();
	}

	/// Those waiting because of a setting go one at a time, since with many books open they'd otherwise all be parsed at once.
	pub(super) fn start_waiting_reads(&mut self) {
		let active = self.active_tab_index();
		let mut order: Vec<usize> = (0..self.tabs.len()).collect();
		order.sort_by_key(|&index| Some(index) != active);
		let mut busy = self.tabs.iter().any(|tab| tab.reading.as_ref().is_some_and(|reading| !reading.file));
		for index in order {
			let tab = &mut self.tabs[index];
			let Some(request) = tab
				.read_next
				.take_if(|request| tab.reading.is_none() && (request.file || !busy || Some(index) == active))
			else {
				continue;
			};
			let for_setting = !request.file;
			let started = self.start_read(index, request, None);
			busy |= started && for_setting;
		}
	}

	/// False when there was no need, as the document was read with the same settings.
	fn start_read(&mut self, index: usize, request: Request, password: Option<String>) -> bool {
		let Some(manager) = self.this.upgrade() else { return false };
		let (saved_password, forced_extension, settings, display) = {
			// `try_lock` because something up the stack, such as a modal dialog's opener, may hold it; the request then waits for the next one.
			let Ok(config) = self.config.try_lock() else {
				self.tabs[index].read_next = Some(request);
				return false;
			};
			let path = self.tabs[index].file_path.to_string_lossy();
			(
				config.get_document_password(&path),
				config.get_document_format(&path),
				parse_settings(&config, &path),
				config.display_settings(),
			)
		};
		let id = self.next_job_id.get();
		let tab = &mut self.tabs[index];
		if !request.file && *tab.session.parse_settings() == settings {
			return false;
		}
		self.next_job_id.set(id.wrapping_add(1));
		let local_path = request.copy.as_ref().map_or_else(|| tab.local_path(), WorkingCopy::path).to_path_buf();
		let fingerprint = read_fingerprint(&local_path);
		if request.file && request.copy.is_none() {
			// Now rather than when it's done, so coming back to the window meanwhile doesn't read it twice, and a file that can't be read isn't tried on every return.
			tab.disk_fingerprint = fingerprint;
		}
		tab.reading = Some(Reading { id, file: request.file, outdated: false, recognized: false });
		tracing::info!(path = %tab.file_path.display(), file = request.file, "reading the document again");
		let (parse_path, parse_password) = (local_path.clone(), password.clone().unwrap_or(saved_password));
		let started =
			Started { id, request, settings: settings.clone(), local_path, fingerprint, password, at: Instant::now() };
		parse_off_ui(
			self.frame,
			None,
			move || parse_with_text(&parse_path, &parse_password, &forced_extension, settings, display).map(Read::from),
			move |parsed| finish_read(&manager, started, parsed),
		);
		true
	}

	fn tab_reading(&self, id: u64) -> Option<usize> {
		self.tabs.iter().position(|tab| tab.reading.as_ref().is_some_and(|reading| reading.id == id))
	}

	/// Puts the new text in, unless it's already out of date, in which case the document waits to be read again.
	fn finish_parsed(&mut self, index: usize, started: Started, session: DocumentSession) {
		let Some(reading) = self.tabs[index].reading.take() else { return };
		let path = self.tabs[index].file_path.to_string_lossy().into_owned();
		let (settings, display, style) = {
			let config = self.config.lock().unwrap();
			(parse_settings(&config, &path), config.display_settings(), readability_style(&config))
		};
		if reading.outdated || settings != started.settings {
			tracing::debug!(%path, "what was read is out of date; reading it again");
			let tab = &mut self.tabs[index];
			let newer = tab.read_next.take();
			tab.read_next = Some(match newer {
				Some(newer) => newer.and(Some(started.request)),
				None => started.request,
			});
			return;
		}
		let Started { request, local_path, fingerprint, password, at, .. } = started;
		let is_active = self.active_tab_index() == Some(index);
		if is_active {
			self.catch_caret_up();
		}
		let mut session = session;
		session.set_display_settings(display);
		if reading.recognized {
			restore_recognized(
				&mut session,
				&local_path,
				joins_lines(&local_path) && settings.page_layout.joins_lines(),
			);
		}
		self.follow_session(index, &session);
		let tab = &mut self.tabs[index];
		let unchanged = session.handle().document().buffer.content == tab.session.handle().document().buffer.content;
		install_session(tab, session, unchanged, &style);
		tab.disk_fingerprint = fingerprint;
		if let Some(copy) = request.copy {
			tab.working_copy = Some(copy);
			self.record_download(index);
		}
		if let Some(password) = password {
			self.config.lock().unwrap().set_document_password(&path, &password);
		}
		tracing::info!(%path, file = request.file, seconds = at.elapsed().as_secs_f32(), "document read again");
		if !is_active {
			return;
		}
		if !unchanged {
			self.read_aloud_from_caret();
		}
		update_title_from_manager(&self.frame, self);
		self.update_status_bar();
		self.reset_sound_line();
		// TRANSLATORS: Announced by screen readers after a document was re-read from disk, either because the reader asked for it with F5 or because its file changed on disk
		let message = t("Document reloaded.");
		match request.tell {
			Tell::IfSlow if at.elapsed() < TELL_AFTER => {}
			// Medium so an unrequested reload waits for the current utterance instead of cutting the reader off.
			Tell::IfSlow | Tell::Politely => {
				live_region::announce_with_priority(self.live_region_label, &message, Priority::Medium);
			}
			// High, since the reader asked; `announce_for_command` adds the delay that lets it land after a closing menu's chain.
			Tell::Asked { from_keyboard } => announce_for_command(self.live_region_label, from_keyboard, message),
		}
	}
}

fn finish_read(manager: &Rc<Mutex<DocumentManager>>, started: Started, parsed: Parsed) {
	if TextHold::any() {
		let frame = manager.lock().unwrap().frame;
		let manager = Rc::clone(manager);
		once::after(&frame, HELD_RETRY_MS, move || when_free(move || finish_read(&manager, started, parsed)));
		return;
	}
	let mut guard = manager.lock().unwrap();
	let Some(index) = guard.tab_reading(started.id) else {
		// Closed meanwhile.
		guard.start_waiting_reads();
		return;
	};
	match parsed {
		Parsed::Ready(Ok(read)) => guard.finish_parsed(index, started, read.session),
		Parsed::Ready(Err(error))
			if error.starts_with(PASSWORD_REQUIRED_ERROR_PREFIX)
				&& started.request.file
				&& started.password.is_none() =>
		{
			let (frame, path) = (guard.frame, guard.tabs[index].file_path.to_string_lossy().into_owned());
			guard.config.lock().unwrap().set_document_password(&path, "");
			drop(guard);
			// The tab still counts as being read, so nothing else reads it while the question is up.
			let password = prompt_for_password(&frame);
			guard = manager.lock().unwrap();
			if let Some(index) = guard.tab_reading(started.id) {
				guard.tabs[index].reading = None;
				// Dismissing keeps the old text without an error, since the file changing wasn't the reader's doing.
				if password.is_some() {
					guard.start_read(index, started.request, password);
				}
			}
		}
		Parsed::Ready(Err(error)) => {
			let tab = &mut guard.tabs[index];
			tab.reading = None;
			tracing::error!(path = %tab.file_path.display(), %error, "failed to read the document again");
			if started.password.is_some() {
				let (frame, message) =
					(guard.frame, build_document_load_error_message(&guard.tabs[index].file_path, &error));
				drop(guard);
				// TRANSLATORS: Generic error dialog title
				show_error_dialog(&frame, &message, &t("Error"));
				guard = manager.lock().unwrap();
			}
		}
		Parsed::Cancelled => guard.tabs[index].reading = None,
	}
	guard.start_waiting_reads();
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn requests_made_together_keep_what_each_asked_for() {
		let copy = WorkingCopy::new("book.epub").unwrap();
		let path = copy.path().to_path_buf();
		let both = Request::settings().and(Some(Request::download(copy, true)));
		assert!(both.file);
		assert_eq!(both.tell, Tell::Asked { from_keyboard: true });
		assert_eq!(both.copy.as_ref().map(WorkingCopy::path), Some(path.as_path()));
		let quiet = Request::file(Tell::Politely).and(Some(Request::settings()));
		assert_eq!(quiet.tell, Tell::Politely);
	}

	#[test]
	fn a_newer_download_replaces_an_older_one() {
		let (older, newer) = (WorkingCopy::new("book.epub").unwrap(), WorkingCopy::new("book.epub").unwrap());
		let path = newer.path().to_path_buf();
		let both = Request::download(newer, false).and(Some(Request::download(older, false)));
		assert_eq!(both.copy.unwrap().path(), path);
	}

	#[test]
	fn the_text_is_held_until_every_dialog_lets_go() {
		let first = TextHold::new();
		let second = TextHold::new();
		drop(first);
		assert!(TextHold::any());
		drop(second);
		assert!(!TextHold::any());
	}
}
