use std::{
	cell::{Cell, RefCell},
	collections::HashSet,
	path::{Path, PathBuf},
	rc::{Rc, Weak},
	sync::Mutex,
	time::Instant,
};

use paperback_core::{
	config::PlacesIn,
	display::DisplayMap,
	document::{DocPos, ParseSettings},
	parser::PASSWORD_REQUIRED_ERROR_PREFIX,
	session::DocumentSession,
};
use patois::t;
use wxdragon::prelude::*;

use super::{
	DocumentManager, DocumentTab, POSITION_SAVE_INTERVAL_SECS,
	background::{Parsed, Read, Window, parse_off_ui, when_free},
	ocr::{is_own_scan, joins_recognized_text, restore_recognized},
	parse_settings, read_fingerprint, reading_path,
	reread::Request,
	title_or_filename,
};
use crate::{
	audio_player,
	audio_player::AudioPlayer,
	scanning::{export::Format, messages, store},
	shell,
	ui::{
		dialogs::scan::{CloseChoice, ask_to_save_scan, choose_save_path},
		main_window::{rebuild_menu_bar, update_title_from_manager},
		menu, pictures,
		readability::{
			ParagraphLook, apply_bg_color_to_ctrl, apply_foreground_color_to_ctrl, apply_margins,
			build_font_from_readability, set_line_length,
		},
		reader_input, scan_row, scan_session,
		text_render::{load_window_into_ctrl, set_link_marking},
	},
	working_copy::WorkingCopy,
};

impl DocumentManager {
	/// Starts opening the document, which is parsed in the background and then selected and focused; false if it couldn't be started, such as when the file is missing.
	pub fn open_file(&mut self, self_rc: &Rc<Mutex<Self>>, path: &Path) -> bool {
		self.open_file_impl(self_rc, path, true, false, Opening::Background(Then::selected()))
	}

	/// As [`Self::open_file`], then `after` runs with whether it opened. It runs only when this returns true.
	pub fn open_file_then(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		path: &Path,
		after: impl FnOnce(&Rc<Mutex<Self>>, bool) + 'static,
	) -> bool {
		let then = Then { after: Some(Box::new(after)), ..Then::selected() };
		self.open_file_impl(self_rc, path, true, false, Opening::Background(then))
	}

	/// Opens the document before returning, for one Paperback has just written and whose caller goes on to use its tab, such as a scan's first page.
	pub fn open_file_now(&mut self, self_rc: &Rc<Mutex<Self>>, path: &Path) -> bool {
		self.open_file_impl(self_rc, path, true, false, Opening::Now(None))
	}

	/// A document left open last time, put at `at` among the tabs. Only the one the reader was reading is `select`ed, so the rest don't take the focus from it as they come in. `after` runs only when this returns true.
	pub fn open_file_restore(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		path: &Path,
		at: Option<usize>,
		select: bool,
		after: impl FnOnce(&Rc<Mutex<Self>>, bool) + 'static,
	) -> bool {
		let then = Then { select, at, after: Some(Box::new(after)) };
		self.open_file_impl(self_rc, path, true, true, Opening::Background(then))
	}

	pub fn open_help_file(&mut self, self_rc: &Rc<Mutex<Self>>, path: &Path) -> bool {
		self.open_file_impl(self_rc, path, false, false, Opening::Background(Then::selected()))
	}

	pub fn open_source_file(&mut self, self_rc: &Rc<Mutex<Self>>, path: &Path, title: &str) -> bool {
		self.open_file_impl(self_rc, path, false, false, Opening::Now(Some(title)))
	}

	pub fn open_link(&mut self, self_rc: &Rc<Mutex<Self>>, link: &str, copy: WorkingCopy) -> bool {
		self.parse_and_add_tab(self_rc, Path::new(link), Some(copy), true, None, None)
	}

	/// A document Paperback writes and doesn't keep, such as a Scribe conversion, so it stays out of recent documents and the next session. `at` is the tab it goes in front of, or the end when `None`.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	pub fn open_untracked_copy(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		copy: WorkingCopy,
		title: &str,
		at: Option<usize>,
	) -> bool {
		let path = copy.path().to_path_buf();
		self.parse_and_add_tab(self_rc, &path, Some(copy), false, Some(title), at)
	}

	fn open_file_impl(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		path: &Path,
		track: bool,
		is_restore: bool,
		opening: Opening<'_>,
	) -> bool {
		if !path.exists() {
			// TRANSLATORS: Error message shown when the requested document file does not exist; {} is the file path
			let template = t("File not found: {}");
			let message = template.replace("{}", &path.to_string_lossy());
			// TRANSLATORS: Generic error dialog title
			show_error_dialog(&self.notebook, &message, &t("Error"));
			return false;
		}
		if let Some(index) = self.find_tab_by_path(path) {
			if let Opening::Background(then) = opening {
				if then.select {
					self.notebook.set_selection(index);
					self.finish_page_change(false);
				}
				let dm = Rc::clone(self_rc);
				when_free(move || finished(&dm, then, true));
			} else {
				self.notebook.set_selection(index);
				self.finish_page_change(false);
			}
			return true;
		}
		if self.opening.iter().any(|opening| opening == path) {
			tracing::debug!(path = %path.display(), "already opening this document");
			if let Opening::Background(then) = opening {
				let dm = Rc::clone(self_rc);
				when_free(move || finished(&dm, Then { select: false, ..then }, true));
			}
			return true;
		}
		let import_path = path.with_extension("paperback");
		if !is_restore && import_path.exists() {
			// TRANSLATORS: Prompt asking whether to import a document's previously saved settings and bookmarks found alongside it
			let message = t("A .paperback file was found for this document. Would you like to import it?");
			// TRANSLATORS: Title of the dialog prompting to import a document's saved settings and bookmarks
			let title = t("Import document data");
			if wx_utils::confirm(&self.notebook, &message, &title) {
				let mut config = self.config.lock().unwrap();
				config.import_settings_from_file(&path.to_string_lossy(), import_path.to_str().unwrap());
			}
		}
		match opening {
			Opening::Now(title_override) => self.parse_and_add_tab(self_rc, path, None, track, title_override, None),
			Opening::Background(then) => {
				let request = {
					let config = self.config.lock().unwrap();
					let path_str = path.to_string_lossy();
					OpenRequest {
						path: path.to_path_buf(),
						password: config.get_document_password(&path_str),
						forced_extension: config.get_document_format(&path_str),
						settings: parse_settings(&config, &path_str),
						places_in: config.places_in(&path_str),
						retried: false,
						track,
						then,
					}
				};
				tracing::info!(path = %path.display(), "opening document");
				self.opening.push(path.to_path_buf());
				start_parse(self_rc, self.frame, request);
				true
			}
		}
	}

	fn parse_and_add_tab(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		path: &Path,
		working_copy: Option<WorkingCopy>,
		track: bool,
		title_override: Option<&str>,
		at: Option<usize>,
	) -> bool {
		let (password, forced_extension, settings, places_in) = {
			let config = self.config.lock().unwrap();
			let path_str = path.to_string_lossy();
			let forced_extension = config.get_document_format(&path_str);
			let password = config.get_document_password(&path_str);
			let settings = parse_settings(&config, &path_str);
			let places_in = config.places_in(&path_str);
			drop(config);
			(password, forced_extension, settings, places_in)
		};
		let path_str = path.to_string_lossy().to_string();
		let parse_path = reading_path(path, working_copy.as_ref()).to_string_lossy().into_owned();
		let open = |password: &str| read(&parse_path, password, &forced_extension, settings.clone(), &places_in);
		tracing::info!(path = %path.display(), "opening document");
		match open(&password) {
			Ok(read) => {
				self.add_session_tab(self_rc, path, working_copy, read, &password, track, title_override, at, true)
			}
			Err(err) => {
				if err.starts_with(PASSWORD_REQUIRED_ERROR_PREFIX) {
					let mut config = self.config.lock().unwrap();
					config.set_document_password(&path_str, "");
					drop(config);
					let password = prompt_for_password(&self.notebook);
					let Some(password) = password else {
						// TRANSLATORS: Error shown when the user dismisses the password prompt for an encrypted document without entering one
						show_error_dialog(&self.notebook, &t("Password is required."), &t("Error"));
						return false;
					};
					match open(&password) {
						Ok(read) => self.add_session_tab(
							self_rc,
							path,
							working_copy,
							read,
							&password,
							track,
							title_override,
							at,
							true,
						),
						Err(retry_error) => {
							tracing::error!(path = %path.display(), error = %retry_error, "failed to open document");
							let message = build_document_load_error_message(path, &retry_error);
							// TRANSLATORS: Generic error dialog title
							show_error_dialog(&self.notebook, &message, &t("Error"));
							false
						}
					}
				} else {
					tracing::error!(path = %path.display(), error = %err, "failed to open document");
					let message = build_document_load_error_message(path, &err);
					// TRANSLATORS: Generic error dialog title
					show_error_dialog(&self.notebook, &message, &t("Error"));
					false
				}
			}
		}
	}

	fn add_session_tab(
		&mut self,
		self_rc: &Rc<Mutex<Self>>,
		path: &Path,
		working_copy: Option<WorkingCopy>,
		Read { mut session, others }: Read,
		password: &str,
		track: bool,
		title_override: Option<&str>,
		at: Option<usize>,
		select: bool,
	) -> bool {
		if let Some(index) = self.find_tab_by_path(path) {
			if select {
				self.notebook.set_selection(index);
				self.finish_page_change(false);
			}
			return true;
		}
		let local_path = reading_path(path, working_copy.as_ref()).to_path_buf();
		let title = title_override.map_or_else(|| title_or_filename(session.title(), &local_path), ToString::to_string);
		let panel = Panel::builder(&self.notebook).build();
		let mut config = self.config.lock().unwrap();
		// Before the position is read, since it was saved against the text OCR put in.
		restore_recognized(
			&mut session,
			&local_path,
			joins_recognized_text(&local_path, &path.to_string_lossy(), &config),
		);
		session.set_display_settings(config.display_settings());
		// Before any position is read or saved, since the config keeps them in the parsed text, and moves them if that has changed since. A source view of a text file has the file's own entry, as they have the same content, but not its text.
		if track {
			config.follow_text_with(&path.to_string_lossy(), &session, &others);
		} else {
			config.set_display_map(&path.to_string_lossy(), session.display_map());
		}
		let word_wrap = config.get_app_bool("word_wrap", true);
		set_line_length(config.get_app_int("max_line_length", 0), word_wrap);
		set_link_marking(config.get_app_bool("mark_links", true));
		let text_ctrl =
			reader_input::build_text_ctrl(panel, word_wrap, self_rc, self.frame, self.from_keyboard.clone());
		let rf = config.get_readability_font();
		if let Some(font) = build_font_from_readability(&rf) {
			text_ctrl.set_font(&font);
		}
		apply_margins(text_ctrl.widget());
		apply_foreground_color_to_ctrl(text_ctrl.widget(), rf.color);
		apply_bg_color_to_ctrl(text_ctrl.widget(), config.get_bg_color());
		let scan_row = is_own_scan(&local_path).then(|| {
			scan_session::build_row(panel, self.frame, self_rc, &self.config, self.live_region_label, &local_path)
		});
		scan_row::arrange(panel, text_ctrl.widget(), scan_row);
		// The notebook sizes the page only once it's added, and text loaded before that is wrapped at the control's tiny default width, then all over again at the real one (#1456).
		panel.set_size(self.notebook.get_client_size());
		panel.layout();
		let path_str = path.to_string_lossy();
		if let Some(start) = session.start_position() {
			config.seed_document_position(&path_str, start);
		}
		config.seed_document_notes(&path_str, session.document_notes());
		let doc_len = session.document_len();
		let initial_pos = config.get_validated_document_position(&path_str, doc_len.as_pos()).unwrap_or_default();
		let look = ParagraphLook {
			line_spacing: config.get_line_spacing(),
			paragraph_spacing: config.get_paragraph_spacing(),
			letter_spacing: config.get_letter_spacing(),
			alignment: config.get_text_alignment(),
		};
		let (window, slice) = load_window_into_ctrl(text_ctrl, &session, initial_pos, doc_len, look);
		pictures::show(text_ctrl, &session, &slice, &window, false);
		// `insert_page(select: true)` can synchronously fire page-changed, whose handler locks `self.config` again; `Mutex` isn't reentrant, so holding it here deadlocked the app.
		drop(config);
		let tab_index = at.filter(|&at| at < self.tabs.len()).unwrap_or(self.tabs.len());
		self.notebook.insert_page(tab_index, &panel, &title, select, None);
		let mut config = self.config.lock().unwrap();
		let nav_history = config.get_navigation_history(&path_str);
		session.set_history(&nav_history.positions, nav_history.index);
		let audio_player = session.audio().cloned().and_then(|timeline| match AudioPlayer::new(timeline) {
			Ok(mut player) => {
				player.set_speed(audio_player::saved_speed(&config));
				Some(player)
			}
			Err(err) => {
				tracing::warn!(error = %err, "failed to initialize audio playback for this document");
				None
			}
		});
		self.tabs.insert(
			tab_index,
			DocumentTab {
				panel,
				text_ctrl,
				scan_row,
				session,
				file_path: path.to_path_buf(),
				working_copy,
				track,
				audio_player,
				disk_fingerprint: read_fingerprint(&local_path),
				preferred_column: Cell::new(None),
				selection_mark: Cell::new(None),
				incremental_selection: RefCell::new(None),
				window,
				#[cfg(target_os = "windows")]
				link_marks: super::LinkMarks::default(),
				look: Cell::new(look),
				ocr_job: None,
				reading: None,
				read_next: None,
				wanted_version: None,
				unreadable_versions: HashSet::new(),
				activity: None,
			},
		);
		if !password.is_empty() {
			config.set_document_password(&path_str, password);
		}
		{
			let tab = &self.tabs[tab_index];
			let local = tab.window.to_local(initial_pos);
			tab.text_ctrl.set_insertion_point(local);
			tab.text_ctrl.show_position(local);
		}
		// Resume from the saved time rather than the caret, which only lands on a clip start and is stale if the caret wasn't following the audio.
		let saved_audio_time = config.get_document_audio_time(&path_str);
		if let Some(player) = self.tabs[tab_index].audio_player.as_mut() {
			match saved_audio_time {
				Some(time_ms) => {
					player.seek_to_ms(time_ms);
				}
				None => {
					player.seek_to_position(initial_pos);
				}
			}
		}
		if track {
			config.add_recent_document(&path_str);
			// The jump list opens files; a link's working copy is gone once its tab closes.
			if self.tabs[tab_index].working_copy.is_none() {
				shell::add_recent_document(path);
			}
			config.set_document_opened(&path_str, true);
			config.add_opened_document(&path_str);
			let tab = &self.tabs[tab_index];
			if let (Some(copy), Some(fingerprint)) = (&tab.working_copy, tab.disk_fingerprint) {
				config.set_document_download(&path_str, &copy.file_name(), fingerprint.len());
			}
		}
		config.flush();
		drop(config);
		// On Windows `insert_page` sends page-changed while this holds the manager, so its handler's `try_lock` misses it and the tab left behind would keep playing.
		if select {
			self.finish_page_change(false);
		}
		true
	}

	/// A scan in progress is deleted when closed, so the reader is asked first whether to save it; false if they cancelled.
	pub fn close_document(&mut self, index: usize, save_state: bool) -> bool {
		let Some(tab) = self.tabs.get(index) else {
			return false;
		};
		let path = tab.local_path().to_path_buf();
		let title = super::display_title(tab);
		// Its pages are still being read into it: closing now would lose them, and the run would have nowhere to put them.
		if scan_session::is_busy_with(&path) {
			wx_utils::show_info(&self.notebook, messages::still_reading(), &title);
			return false;
		}
		if !store::is_in_progress(&path) || !path.exists() {
			return self.close_document_without_asking(index, save_state);
		}
		let position = tab.reading_caret();
		match ask_to_save_scan(&self.notebook, &title) {
			CloseChoice::Cancel => false,
			CloseChoice::Save => {
				let Some((destination, format)) = choose_save_path(&self.notebook, &path, &title) else {
					return false;
				};
				if format != Format::Archive {
					self.export_then_close(path, destination, format);
					return false;
				}
				let title_path = destination.clone();
				if let Err(error) = store::save_copy(&path, &destination) {
					show_error_dialog(&self.notebook, &messages::not_saved(&error), &t("Error"));
					return false;
				}
				tracing::info!(path = %title_path.display(), at = position.get(), "saved a scan before closing it");
				self.discard_scan(index, &path)
			}
			CloseChoice::Discard => self.discard_scan(index, &path),
		}
	}

	/// Saves the scan's pages as images or a PDF, and closes it once that's done. It stays open if saving fails or is cancelled.
	fn export_then_close(&self, path: PathBuf, destination: PathBuf, format: Format) {
		let (this, frame) = (Weak::clone(&self.this), self.frame);
		let scan = path.clone();
		scan_session::export_pages(frame, self.live_region_label, path, destination, format, move || {
			let Some(this) = this.upgrade() else { return };
			let mut manager = this.lock().unwrap();
			if let Some(index) = manager.find_tab_by_path(&scan) {
				manager.discard_scan(index, &scan);
				update_title_from_manager(&frame, &manager);
				let has_docs = manager.tab_count() > 0;
				let has_reopen = manager.has_recently_closed();
				if has_docs {
					manager.restore_focus();
				} else {
					manager.notebook().set_focus();
				}
				drop(manager);
				menu::update_menu_item_states(&frame, has_docs);
				menu::update_reopen_state(&frame, has_reopen);
			}
		});
	}

	pub(crate) fn discard_scan(&mut self, index: usize, path: &Path) -> bool {
		let closed = self.close_document_without_asking(index, false);
		// Reopen Last Closed would only find it gone.
		if self.recently_closed.last().is_some_and(|last| last == path) {
			self.recently_closed.pop();
		}
		store::discard(path, &mut self.config.lock().unwrap());
		closed
	}

	pub fn close_document_without_asking(&mut self, index: usize, save_state: bool) -> bool {
		if index >= self.tabs.len() {
			return false;
		}
		if self.tabs.get(index).map(|tab| &tab.file_path) == self.speaker_tab.as_ref() {
			self.stop_read_aloud();
		}
		if let Some(tab) = self.tabs.get(index) {
			tracing::info!(path = %tab.file_path.display(), "closing document");
			// Reopening an untracked document would give it the wrong title and make it tracked.
			if tab.track {
				self.recently_closed.push(tab.file_path.clone());
			}
			let path_str = tab.file_path.to_string_lossy();
			let mut config = self.config.lock().unwrap();
			if save_state && tab.track {
				let position = tab.reading_caret();
				config.set_document_position(&path_str, position);
				config.set_document_audio_time(
					&path_str,
					tab.audio_player.as_ref().and_then(AudioPlayer::resume_point_ms),
				);
				let (history, history_index) = tab.session.get_history();
				config.set_navigation_history(&path_str, history, history_index);
				config.set_document_opened(&path_str, false);
			}
			if tab.track {
				config.anchor_places(&path_str, &tab.session);
			}
			config.remove_opened_document(&path_str);
			config.set_display_map(&path_str, &DisplayMap::default());
			config.flush();
		}
		if let Some(tab) = self.tabs.get_mut(index)
			&& let Some(player) = tab.audio_player.as_mut()
		{
			player.stop();
		}
		// Before the tab goes, or the worker keeps its own clone of the cancel flag and reads on for a closed document; quiet, since the count would describe a document no longer open.
		self.stop_ocr_at(index, true);
		if let Some(tab) = self.tabs.get(index) {
			scan_session::document_closed(tab.local_path());
			pictures::forget(tab.text_ctrl);
		}
		let _page = self.notebook.get_page(index);
		self.notebook.remove_page(index);
		self.tabs.remove(index);
		let count = self.tabs.len();
		if count > 0 {
			let new_index = index.min(count - 1);
			self.notebook.set_selection(new_index);
			self.finish_page_change(false);
		}
		true
	}

	pub fn active_index_after_closing(&self, index: usize) -> Option<usize> {
		let count = self.tabs.len();
		if index >= count || count <= 1 {
			return None;
		}
		let new_index = index.min(count - 2);
		Some(if new_index < index { new_index } else { new_index + 1 })
	}

	pub fn close_all_documents(&mut self) {
		while !self.tabs.is_empty() {
			// Cancelled for a scan the reader didn't want to lose: the rest stay open with it.
			if !self.close_document(0, true) {
				return;
			}
		}
		let mut config = self.config.lock().unwrap();
		config.clear_opened_documents();
		config.flush();
	}

	/// After a document is reopened, as when a saved scan replaces the one in progress.
	pub fn place_caret(&self, position: DocPos) {
		if let Some(tab) = self.active_tab() {
			let position = position.min(tab.session.document_len().as_pos());
			let local = tab.window.to_local(position);
			tab.text_ctrl.set_insertion_point(local);
			tab.text_ctrl.show_position(local);
		}
	}

	pub fn save_all_positions(&self) {
		let mut config = self.config.lock().unwrap();
		for tab in &self.tabs {
			if !tab.track {
				continue;
			}
			let position = tab.reading_caret();
			let path_str = tab.file_path.to_string_lossy();
			config.set_document_position(&path_str, position);
			config.set_document_audio_time(&path_str, tab.audio_player.as_ref().and_then(AudioPlayer::resume_point_ms));
			let (history, history_index) = tab.session.get_history();
			config.set_navigation_history(&path_str, history, history_index);
			config.anchor_places(&path_str, &tab.session);
		}
		config.flush();
	}

	/// The app exits without dropping its tabs, so link copies would otherwise stay in the temporary folder.
	pub fn remove_working_copies(&mut self) {
		for tab in &mut self.tabs {
			tab.working_copy = None;
		}
	}

	pub fn save_position_throttled(&self) {
		let now = Instant::now();
		if let Some(last_save) = self.last_position_save.get()
			&& now.duration_since(last_save).as_secs() < POSITION_SAVE_INTERVAL_SECS
		{
			return;
		}
		if let Some(tab) = self.active_tab()
			&& tab.track
		{
			let position = tab.reading_caret();
			let path_str = tab.file_path.to_string_lossy();
			let mut config = self.config.lock().unwrap();
			config.set_document_position(&path_str, position);
			config.set_document_audio_time(&path_str, tab.audio_player.as_ref().and_then(AudioPlayer::resume_point_ms));
			config.anchor_places(&path_str, &tab.session);
			config.flush();
		}
		self.last_position_save.set(Some(now));
	}
}

/// How a document is opened: `Now` before the call returns, with the tab title to use if not the document's own, or in the background.
enum Opening<'a> {
	Now(Option<&'a str>),
	Background(Then),
}

type After = Box<dyn FnOnce(&Rc<Mutex<DocumentManager>>, bool)>;

/// What follows a document opened in the background.
struct Then {
	/// Whether its tab is selected and focused, with a progress window if it takes a while.
	select: bool,
	at: Option<usize>,
	after: Option<After>,
}

impl Then {
	const fn selected() -> Self {
		Self { select: true, at: None, after: None }
	}
}

struct OpenRequest {
	path: PathBuf,
	password: String,
	forced_extension: String,
	settings: ParseSettings,
	places_in: PlacesIn,
	/// After the reader has typed a password, so a wrong one is reported rather than asked for again.
	retried: bool,
	track: bool,
	then: Then,
}

/// Reads a document, and the other versions its saved places are in. Safe on any thread.
fn read(
	path: &str,
	password: &str,
	forced_extension: &str,
	settings: ParseSettings,
	places_in: &PlacesIn,
) -> Result<Read, String> {
	let session = DocumentSession::new(path, password, forced_extension, settings)?;
	let others = places_in.read(&session);
	Ok(Read { session, others })
}

fn start_parse(dm: &Rc<Mutex<DocumentManager>>, frame: Frame, request: OpenRequest) {
	let window = request.then.select.then(|| {
		let name =
			request.path.file_name().map_or_else(|| request.path.to_string_lossy(), |name| name.to_string_lossy());
		Window {
			// TRANSLATORS: Title of the window shown while a document that takes a while is opened
			title: t("Opening Document"),
			// TRANSLATORS: Message in the window shown while a document that takes a while is opened; {} is the file name
			message: t("Opening {}...").replace("{}", &name),
		}
	});
	let parse_path = request.path.to_string_lossy().into_owned();
	let OpenRequest { password, forced_extension, settings, places_in, .. } = &request;
	let (password, forced_extension, settings, places_in) =
		(password.clone(), forced_extension.clone(), settings.clone(), places_in.clone());
	let dm = Rc::clone(dm);
	parse_off_ui(
		frame,
		window,
		move || read(&parse_path, &password, &forced_extension, settings, &places_in),
		move |parsed| finish_open(&dm, request, parsed),
	);
}

fn finish_open(dm: &Rc<Mutex<DocumentManager>>, mut request: OpenRequest, parsed: Parsed) {
	let frame = dm.lock().unwrap().frame;
	let opened = match parsed {
		Parsed::Cancelled => {
			tracing::info!(path = %request.path.display(), "opening cancelled");
			false
		}
		Parsed::Ready(Ok(read)) => {
			let mut manager = dm.lock().unwrap();
			manager.opening.retain(|opening| *opening != request.path);
			let OpenRequest { path, password, track, then, .. } = &request;
			let opened = manager.add_session_tab(dm, path, None, *read, password, *track, None, then.at, then.select);
			// A setting changed while it was opening.
			if let Some(index) = manager.find_tab_by_path(path) {
				manager.read_again(index, Request::settings());
			}
			opened
		}
		Parsed::Ready(Err(err)) if err.starts_with(PASSWORD_REQUIRED_ERROR_PREFIX) && !request.retried => {
			let config = Rc::clone(&dm.lock().unwrap().config);
			config.lock().unwrap().set_document_password(&request.path.to_string_lossy(), "");
			if let Some(password) = prompt_for_password(&frame) {
				request.password = password;
				request.retried = true;
				start_parse(dm, frame, request);
				return;
			}
			// TRANSLATORS: Error shown when the user dismisses the password prompt for an encrypted document without entering one
			show_error_dialog(&frame, &t("Password is required."), &t("Error"));
			false
		}
		Parsed::Ready(Err(err)) => {
			tracing::error!(path = %request.path.display(), error = %err, "failed to open document");
			let message = build_document_load_error_message(&request.path, &err);
			// TRANSLATORS: Generic error dialog title
			show_error_dialog(&frame, &message, &t("Error"));
			false
		}
	};
	dm.lock().unwrap().opening.retain(|opening| *opening != request.path);
	finished(dm, request.then, opened);
}

fn finished(dm: &Rc<Mutex<DocumentManager>>, then: Then, opened: bool) {
	if opened && then.select {
		let (frame, config) = {
			let manager = dm.lock().unwrap();
			update_title_from_manager(&manager.frame, &manager);
			manager.focus_document_text();
			(manager.frame, Rc::clone(&manager.config))
		};
		rebuild_menu_bar(&frame, dm, &config);
	}
	if let Some(after) = then.after {
		after(dm, opened);
	}
}

pub(crate) fn prompt_for_password(parent: &dyn WxWidget) -> Option<String> {
	// TRANSLATORS: Label for the password entry field in the "Document Password" prompt dialog
	let dialog = TextEntryDialog::builder(parent, &t("Password:"), &t("Document Password")).password().build();
	if dialog.show_modal() != ID_OK {
		return None;
	}
	dialog.get_value().filter(|value| !value.trim().is_empty())
}

pub(super) fn show_error_dialog(parent: &dyn WxWidget, message: &str, title: &str) {
	wx_utils::show_error(parent, message, title);
}

pub(super) fn build_document_load_error_message(path: &Path, error: &str) -> String {
	let details = error.trim().strip_prefix(PASSWORD_REQUIRED_ERROR_PREFIX).map_or_else(|| error.trim(), str::trim);
	if details.is_empty() {
		// TRANSLATORS: Generic error message shown when a document fails to load with no further detail available
		return t("Failed to load document.");
	}
	// TRANSLATORS: "File" label prefix in the document-load error dialog; {} is the file path
	let file_line = t("File: {}").replace("{}", &path.display().to_string());
	// TRANSLATORS: "Details" label prefix in the document-load error dialog; {} is the underlying error message
	let details_line = t("Details: {}").replace("{}", details);
	// TRANSLATORS: Generic error message shown when a document fails to load, followed by file and detail lines
	format!("{}\n\n{file_line}\n{details_line}", t("Failed to load document."))
}
