use std::{
	cell::{Cell, RefCell},
	collections::HashSet,
	ops::Range,
	path::{Path, PathBuf},
	rc::{Rc, Weak},
	sync::Mutex,
	time::Instant,
};

use paperback_core::{
	config::ConfigManager,
	document::DocPos,
	parser::is_remote_url,
	session::{DocumentSession, IncrementalSelection, LinkAction},
	util::html::MATHML_STYLES,
};
use patois::t;
use wxdragon::prelude::*;

use super::navigation::{move_to_offset_and_record_history, persist_navigation_history};
#[cfg(target_os = "windows")]
use crate::link_marks::LinkMarks;
use crate::{
	audio_player::AudioPlayer,
	read_aloud::Speaker,
	text_window::TextWindow,
	ui::{
		bookmark_sounds::Unit,
		navigation::{announce, selected_range},
		readability::ParagraphLook,
		reader_ctrl::ReaderCtrl,
		scan_row::ScanRow,
	},
	working_copy::WorkingCopy,
};

mod appearance;
mod audio;
mod background;
mod image_ocr;
mod lifecycle;
#[cfg(target_os = "windows")]
mod link_marks;
pub(crate) use lifecycle::prompt_for_password;
#[cfg(target_os = "windows")]
pub use link_marks::{bind_link_marking, mark_links_soon};
mod ocr;
mod position;
mod read_aloud;
mod reload;
mod reread;
pub use reread::TextHold;
mod scan;
pub use scan::{parse_scan, scan_parse_settings};
mod tabs;
mod window;
use reload::{FileFingerprint, parse_settings, read_fingerprint};
pub use window::{CopySource, copy_source};

pub struct DocumentTab {
	pub panel: Panel,
	pub text_ctrl: ReaderCtrl,
	/// Under the text of a document Paperback scanned.
	pub scan_row: Option<ScanRow>,
	pub session: DocumentSession,
	/// For a document opened from a link, the link itself, since its settings, recent-documents entry and tab are all keyed by this.
	pub file_path: PathBuf,
	pub working_copy: Option<WorkingCopy>,
	pub track: bool,
	pub audio_player: Option<AudioPlayer>,
	disk_fingerprint: Option<FileFingerprint>,
	/// Per tab, so passing through a short line doesn't pull the caret left for good and one document's column never carries into another.
	pub preferred_column: Cell<Option<i64>>,
	/// Document-absolute rather than a `text_ctrl` position because the loaded window can be swapped out between marking and copying.
	pub selection_mark: Cell<Option<DocPos>>,
	/// Active incremental selection (F6 / Shift+F6) and the control range it last wrote.
	pub incremental_selection: RefCell<Option<TabIncrementalSelection>>,
	/// Covers the whole document except for huge ones, which get a partial window.
	pub window: TextWindow,
	#[cfg(target_os = "windows")]
	link_marks: LinkMarks,
	/// The spacing and alignment last applied, which `text_render` applies again to each part of a large book it loads.
	pub look: Cell<ParagraphLook>,
	ocr_job: Option<ocr::OcrJob>,
	reading: Option<reread::Reading>,
	/// Asked for, and waiting for its turn.
	read_next: Option<reread::Request>,
	/// The version of the document the reader asked for, until it has been read.
	wanted_version: Option<String>,
	/// The versions that turned out not to be readable, while the file stays the same.
	unreadable_versions: HashSet<String>,
	/// What is still going on with the document, such as a conversion, for the status bar.
	activity: Option<String>,
}

/// Pairs the document-level incremental selection stack with the range last applied to the text control so external caret moves invalidate it.
#[derive(Debug, Clone)]
pub struct TabIncrementalSelection {
	pub state: IncrementalSelection,
	pub applied_ctrl_range: (i64, i64),
}

pub fn title_or_filename(title: String, path: &Path) -> String {
	if title.is_empty() {
		// TRANSLATORS: Fallback document title shown in tabs and lists when a document has no title and its file name cannot be determined
		path.file_name().map_or_else(|| t("Untitled"), |s| s.to_string_lossy().to_string())
	} else {
		title
	}
}

impl DocumentTab {
	/// From the document rather than the control, which on Windows holds stand-ins for characters it can't store.
	pub fn selected_text(&self) -> String {
		if let Some(selection) = self.active_incremental_selection() {
			let (from, to) = selection.current_range();
			return self.session.text_range(from, to);
		}
		let (from, to) = self.text_ctrl.get_selection();
		self.session.text_range(self.window.to_doc(from), self.window.to_doc(to))
	}

	pub fn selection_range(&self) -> Option<Range<DocPos>> {
		let doc_len = self.session.document_len();
		let selection = self.text_ctrl.get_selection();
		match window::copy_source(selection, self.text_ctrl.get_last_position(), self.window.is_whole_document(doc_len))
		{
			window::CopySource::Nothing => None,
			window::CopySource::Selection => {
				let (from, to) = selection;
				Some(self.window.to_doc(from)..self.window.to_doc(to))
			}
			window::CopySource::WholeDocument => Some(DocPos::ZERO..doc_len.as_pos()),
		}
	}

	pub fn active_incremental_selection(&self) -> Option<IncrementalSelection> {
		let saved = self.incremental_selection.borrow();
		let saved = saved.as_ref()?;
		let (from, to) = selected_range(self.text_ctrl);
		(saved.applied_ctrl_range == (from.get(), to.get())).then(|| saved.state.clone())
	}

	pub fn reading_caret(&self) -> DocPos {
		self.active_incremental_selection()
			.map_or_else(|| self.window.to_doc(self.text_ctrl.get_insertion_point()), |selection| selection.origin)
	}

	pub fn local_path(&self) -> &Path {
		reading_path(&self.file_path, self.working_copy.as_ref())
	}
}

fn reading_path<'a>(file_path: &'a Path, working_copy: Option<&'a WorkingCopy>) -> &'a Path {
	working_copy.map_or(file_path, WorkingCopy::path)
}

pub fn display_title(tab: &DocumentTab) -> String {
	title_or_filename(tab.session.title(), tab.local_path())
}

/// Only bare Ctrl, since `Ctrl+Shift+digit` and `Ctrl+Alt+digit` belong to the shortcut table or the system; wxWidgets reports Cmd as `control_down`, so this covers Cmd+1 on macOS too.
pub fn tab_index_for_key(key: i32, control: bool, alt: bool, shift: bool) -> Option<usize> {
	if !control || alt || shift {
		return None;
	}
	// Ctrl+0 is not a tenth tab: this feature can't reach a tenth document, and a key that doesn't work is worse than none.
	let digit = if (i32::from(b'1')..=i32::from(b'9')).contains(&key) {
		key - i32::from(b'0')
	} else if (WXK_NUMPAD1..=WXK_NUMPAD9).contains(&key) {
		key - WXK_NUMPAD1 + 1
	} else {
		return None;
	};
	usize::try_from(digit - 1).ok()
}

const POSITION_SAVE_INTERVAL_SECS: u64 = 3;

pub struct DocumentManager {
	pub(super) frame: Frame,
	notebook: Notebook,
	tabs: Vec<DocumentTab>,
	pub(super) config: Rc<Mutex<ConfigManager>>,
	live_region_label: StaticText,
	/// For work that ends after the call that started it has returned.
	this: Weak<Mutex<Self>>,
	last_position_save: Cell<Option<Instant>>,
	last_sound_position: Cell<Option<DocPos>>,
	/// The word, line or paragraph the last move went to, under the unit setting.
	last_sound_unit: Cell<Option<Unit>>,
	/// The clip synced audio last followed, and the playback time then.
	last_followed_clip: Cell<Option<(usize, u64)>>,
	last_audio_seek_position: Cell<Option<i64>>,
	last_focus_in_text: Cell<bool>,
	/// On the scanning buttons when the window was last left, where a page is scanned and the window left for another until it's in.
	#[cfg(target_os = "windows")]
	last_focus_in_scan_row: Cell<bool>,
	recently_closed: Vec<PathBuf>,
	/// Documents being parsed in the background, so asking for one again doesn't parse it twice.
	opening: Vec<PathBuf>,
	/// Set by the frame's char hook; `menu_events::bind_key_source` explains why the book's own key handler can't.
	pub(super) from_keyboard: Rc<Cell<bool>>,
	/// So a worker whose tab has been closed is recognisable as stale rather than mistaken for one on a reopened tab.
	next_job_id: Cell<u64>,
	image_ocr_job: Option<(u64, PathBuf, bool)>,
	/// Made the first time read aloud is asked for, and kept, since starting the speech engine takes a moment.
	speaker: Option<Speaker>,
	/// The document being read aloud, so reading stops when another becomes active.
	speaker_tab: Option<PathBuf>,
	/// The word being read while the caret stays behind it, since `VoiceOver` reads every caret move over the reading voice.
	caret_behind: Option<DocPos>,
}

impl DocumentManager {
	pub const fn new(
		frame: Frame,
		notebook: Notebook,
		config: Rc<Mutex<ConfigManager>>,
		live_region_label: StaticText,
		from_keyboard: Rc<Cell<bool>>,
		this: Weak<Mutex<Self>>,
	) -> Self {
		Self {
			frame,
			notebook,
			tabs: Vec::new(),
			config,
			live_region_label,
			this,
			last_position_save: Cell::new(None),
			last_sound_position: Cell::new(None),
			last_sound_unit: Cell::new(None),
			last_followed_clip: Cell::new(None),
			last_audio_seek_position: Cell::new(None),
			last_focus_in_text: Cell::new(true),
			#[cfg(target_os = "windows")]
			last_focus_in_scan_row: Cell::new(false),
			recently_closed: Vec::new(),
			opening: Vec::new(),
			from_keyboard,
			next_job_id: Cell::new(0),
			image_ocr_job: None,
			speaker: None,
			speaker_tab: None,
			caret_behind: None,
		}
	}

	pub fn active_tab_index(&self) -> Option<usize> {
		let selection = self.notebook.selection();
		if selection >= 0 { usize::try_from(selection).ok() } else { None }
	}

	pub fn active_tab(&self) -> Option<&DocumentTab> {
		self.active_tab_index().and_then(|i| self.tabs.get(i))
	}

	#[cfg(target_os = "windows")]
	pub fn preferred_column(&self) -> Option<i64> {
		self.active_tab().and_then(|tab| tab.preferred_column.get())
	}

	pub fn set_preferred_column(&self, column: Option<i64>) {
		if let Some(tab) = self.active_tab() {
			tab.preferred_column.set(column);
		}
	}

	pub fn selection_mark(&self) -> Option<DocPos> {
		self.active_tab().and_then(|tab| tab.selection_mark.get())
	}

	pub fn set_selection_mark(&self, position: Option<DocPos>) {
		if let Some(tab) = self.active_tab() {
			tab.selection_mark.set(position);
		}
	}

	pub fn set_audio_speed(&mut self, speed: f32) {
		for player in self.tabs.iter_mut().filter_map(|tab| tab.audio_player.as_mut()) {
			player.set_speed(speed);
		}
	}

	pub fn active_tab_mut(&mut self) -> Option<&mut DocumentTab> {
		self.active_tab_index().and_then(|i| self.tabs.get_mut(i))
	}

	pub fn get_tab(&self, index: usize) -> Option<&DocumentTab> {
		self.tabs.get(index)
	}

	pub const fn tab_count(&self) -> usize {
		self.tabs.len()
	}

	pub fn open_paths(&self) -> Vec<String> {
		self.tabs.iter().map(|tab| tab.file_path.to_string_lossy().to_string()).collect()
	}

	pub fn find_tab_by_path(&self, path: &Path) -> Option<usize> {
		let target = normalized_path_key(path);
		// A link only matches itself, so there is no file of any tab to look up on disk.
		if is_remote_url(&target) {
			return self.tabs.iter().position(|tab| tab.file_path == path);
		}
		self.tabs.iter().position(|tab| normalized_path_key(&tab.file_path) == target)
	}

	pub fn pop_recently_closed(&mut self) -> Option<PathBuf> {
		self.recently_closed.pop()
	}

	pub fn push_recently_closed(&mut self, path: PathBuf) {
		self.recently_closed.push(path);
	}

	pub const fn has_recently_closed(&self) -> bool {
		!self.recently_closed.is_empty()
	}

	pub const fn notebook(&self) -> &Notebook {
		&self.notebook
	}

	pub fn activate_current_link(&mut self) {
		let history_update = {
			let Some(tab) = self.active_tab_mut() else {
				return;
			};
			let pos = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
			let result = tab.session.activate_link(pos);
			if !result.found {
				return;
			}
			match result.action {
				LinkAction::Internal => {
					let update = move_to_offset_and_record_history(tab, result.offset);
					tab.track.then_some(update)
				}
				LinkAction::External => {
					launch_default_browser(&result.url, BrowserLaunchFlags::Default);
					return;
				}
				LinkAction::NotFound => return,
			}
		};
		// TRANSLATORS: Announcement read by screen readers after following an internal link within the document
		announce(self.live_region_label, t("Navigated to internal link."));
		persist_navigation_history(&self.config, history_update.as_ref());
	}
	pub fn activate_current_table(&self) -> Option<String> {
		self.active_tab().and_then(|tab| {
			let pos = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
			tab.session.get_table_at_position(pos)
		})
	}

	pub fn activate_current_formula(&self) -> Option<String> {
		self.active_tab().and_then(|tab| {
			let pos = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
			tab.session.get_formula_at_position(pos).map(|mathml| {
				format!(
					"<style>{MATHML_STYLES}\nmath {{ font-size: 2.5em; }} body {{ display: flex; justify-content: center; margin-top: 2em; }}</style>{mathml}"
				)
			})
		})
	}
}

fn normalized_path_key(path: &Path) -> String {
	let as_given = path.to_string_lossy();
	if is_remote_url(&as_given) {
		return as_given.into_owned();
	}
	let normalized = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
	let value = normalized.to_string_lossy().to_string();
	#[cfg(target_os = "windows")]
	{
		value.to_ascii_lowercase()
	}
	#[cfg(not(target_os = "windows"))]
	{
		value
	}
}

#[cfg(test)]
mod tests {
	use std::{
		env, fs,
		path::{Path, PathBuf},
		process,
	};

	use wxdragon::prelude::{WXK_NUMPAD1, WXK_NUMPAD3, WXK_NUMPAD9};

	use super::{
		normalized_path_key, position::position_announcement, read_fingerprint, reading_path, tab_index_for_key,
	};
	use crate::working_copy::WorkingCopy;

	#[test]
	fn a_tab_with_a_working_copy_is_read_from_the_copy() {
		let copy = WorkingCopy::new("book.epub").unwrap();
		assert_eq!(reading_path(Path::new("https://example.org/book.epub"), Some(&copy)), copy.path());
	}

	#[test]
	fn a_tab_without_a_working_copy_is_read_from_its_file() {
		assert_eq!(reading_path(Path::new("books/book.epub"), None), Path::new("books/book.epub"));
	}

	/// A link's path is case-sensitive, so links differing only in case are two documents, even on Windows.
	#[test]
	fn a_link_is_matched_as_written() {
		assert_eq!(normalized_path_key(Path::new("https://example.org/Book.EPUB")), "https://example.org/Book.EPUB");
	}

	#[test]
	fn ctrl_digit_names_a_tab_by_the_order_the_documents_were_opened() {
		for (digit, expected) in [(1, 0), (2, 1), (5, 4), (9, 8)] {
			assert_eq!(tab_index_for_key(i32::from(b'0') + digit, true, false, false), Some(expected));
		}
	}

	#[test]
	fn the_numpad_row_names_the_same_tab_as_the_digits() {
		for offset in 0..9 {
			let key = WXK_NUMPAD1 + offset;
			assert_eq!(
				tab_index_for_key(key, true, false, false),
				tab_index_for_key(i32::from(b'1') + offset, true, false, false)
			);
		}
	}

	/// Bare digits belong to heading navigation and Alt+digit to the menu bar's mnemonics.
	#[test]
	fn a_digit_without_control_is_not_a_tab() {
		assert_eq!(tab_index_for_key(i32::from(b'1'), false, false, false), None);
		assert_eq!(tab_index_for_key(i32::from(b'1'), false, true, false), None);
		assert_eq!(tab_index_for_key(i32::from(b'1'), false, false, true), None);
	}

	#[test]
	fn ctrl_shift_and_ctrl_alt_digits_are_left_alone() {
		assert_eq!(tab_index_for_key(i32::from(b'3'), true, false, true), None);
		assert_eq!(tab_index_for_key(i32::from(b'3'), true, true, false), None);
		assert_eq!(tab_index_for_key(WXK_NUMPAD3, true, false, true), None);
	}

	#[test]
	fn ctrl_zero_names_no_tab() {
		assert_eq!(tab_index_for_key(i32::from(b'0'), true, false, false), None);
	}

	#[test]
	fn keys_beside_the_digits_name_no_tab() {
		assert_eq!(tab_index_for_key(i32::from(b'0') - 1, true, false, false), None);
		assert_eq!(tab_index_for_key(i32::from(b'9') + 1, true, false, false), None);
		assert_eq!(tab_index_for_key(WXK_NUMPAD1 - 1, true, false, false), None);
		assert_eq!(tab_index_for_key(WXK_NUMPAD9 + 1, true, false, false), None);
	}

	struct TempFile {
		path: PathBuf,
	}

	impl TempFile {
		fn with_content(name: &str, content: &[u8]) -> Self {
			let path = env::temp_dir().join(format!("paperback-fingerprint-{}-{name}", process::id()));
			fs::write(&path, content).unwrap();
			Self { path }
		}
	}

	impl Drop for TempFile {
		fn drop(&mut self) {
			let _ = fs::remove_file(&self.path);
		}
	}

	#[test]
	fn fingerprint_of_missing_path_is_none() {
		let path = env::temp_dir().join(format!("paperback-fingerprint-{}-does-not-exist", process::id()));
		assert_eq!(read_fingerprint(&path), None);
	}

	#[test]
	fn announcement_without_a_page_is_the_bare_percentage() {
		assert_eq!(position_announcement(15, None), "15%");
	}

	#[test]
	fn announcement_with_a_page_names_both() {
		assert_eq!(position_announcement(15, Some(30)), "15%, page 30");
	}

	/// The `%` rides in on the `%s` argument because `t()` does no printf-style unescaping, so a `%%` msgid would be heard doubled.
	#[test]
	fn announcement_keeps_the_percentage_sign_intact() {
		assert!(position_announcement(7, Some(412)).starts_with("7%,"));
	}

	#[test]
	fn unchanged_file_keeps_the_same_fingerprint() {
		let file = TempFile::with_content("unchanged", b"stable content");
		let first = read_fingerprint(&file.path);
		assert!(first.is_some());
		assert_eq!(first, read_fingerprint(&file.path));
	}

	#[test]
	fn rewriting_with_a_different_length_changes_the_fingerprint() {
		let file = TempFile::with_content("grows", b"short");
		let before = read_fingerprint(&file.path);
		fs::write(&file.path, b"content that is clearly longer").unwrap();
		let after = read_fingerprint(&file.path);
		assert!(before.is_some() && after.is_some());
		assert_ne!(before, after);
	}
}
