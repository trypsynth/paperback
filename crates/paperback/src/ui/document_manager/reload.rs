use std::{fs, path::Path, time::SystemTime};

use paperback_core::{
	config::ConfigManager,
	display::DisplaySettings,
	document::{DocPos, PageLayout, ParseSettings, Rendition, Renditions, rendition_beside},
	parser::braille,
	session::DocumentSession,
	util::encoding::TextEncoding,
};
use patois::LanguageManager;
use wxdragon::prelude::*;

use super::{
	DocumentManager, DocumentTab,
	ocr::{joins_lines, restore_recognized},
	reread::{Request, Tell},
};
use crate::{
	text_window::{TextWindow, should_use_whole_document, target_window_bounds},
	ui::{
		navigation::announce_text_for_command,
		readability::{ParagraphLook, ReadabilityStyle, readability_style},
		text_render::style_and_fill,
	},
	working_copy::WorkingCopy,
};

/// Metadata-only, since `config::compute_document_hash` reads up to 2 MiB per check (every activation and tab switch) and still misses mid-file edits in larger files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FileFingerprint {
	modified: SystemTime,
	len: u64,
}

impl FileFingerprint {
	pub(super) const fn len(self) -> u64 {
		self.len
	}
}

pub(super) fn read_fingerprint(path: &Path) -> Option<FileFingerprint> {
	let meta = fs::metadata(path).ok()?;
	Some(FileFingerprint { modified: meta.modified().ok()?, len: meta.len() })
}

impl DocumentManager {
	/// Re-parses rather than transforming in place so every format's table rendering stays identical via the shared parse-time helper.
	/// Each document is read with its own settings, since it can keep a page layout of its own.
	pub fn apply_parse_settings(&mut self) {
		for tab in &mut self.tabs {
			tab.read_next = Some(tab.read_next.take().unwrap_or_else(Request::settings));
		}
		self.start_waiting_reads();
	}

	/// Shows every open document again under the display settings, without reading any of them again, keeping each caret on the text it was on.
	pub fn apply_display_settings(&mut self) {
		let (style, display) = {
			let cfg = self.config.lock().unwrap();
			(readability_style(&cfg), cfg.display_settings())
		};
		for tab in &mut self.tabs {
			if *tab.session.display_settings() == display {
				continue;
			}
			let caret = tab.reading_caret();
			let caret = tab.session.to_parsed(caret.min(tab.session.handle().document().buffer.end()));
			tab.session.set_display_settings(display.clone());
			show_at(tab, tab.session.to_shown(caret), &style);
			// The mark was in the text as it was shown, which no longer is.
			tab.selection_mark.set(None);
			tab.incremental_selection.borrow_mut().take();
		}
		self.remember_display_maps();
	}

	/// Call before `session` takes the place of the tab's, so its bookmarks and other saved places move to where they are in that.
	pub(super) fn follow_session(&self, index: usize, session: &DocumentSession) {
		let (Some(tab), Ok(mut cfg)) = (self.tabs.get(index), self.config.try_lock()) else { return };
		let path = tab.file_path.to_string_lossy();
		if tab.track {
			cfg.set_document_position(&path, tab.reading_caret());
			cfg.follow_session(&path, &tab.session, session);
		} else {
			cfg.set_display_map(&path, session.display_map());
		}
	}

	/// The config keeps positions in each document's parsed text, so it has to know how each open one is shown; a stale map would save a position on the wrong words.
	fn remember_display_maps(&self) {
		// `try_lock` for the same reason as in `reload_tab_if_changed`: a nested modal loop's opener may hold it, and the next reload or toggle brings the map up to date.
		let Ok(mut cfg) = self.config.try_lock() else {
			return;
		};
		for tab in &self.tabs {
			cfg.set_display_map(&tab.file_path.to_string_lossy(), tab.session.display_map());
		}
	}

	/// The open document's key in the config, when it is laid out as pages and so can have a page layout of its own.
	pub fn active_paged_document(&self) -> Option<String> {
		let tab = self.active_tab()?;
		PageLayout::applies_to(&tab.local_path().to_string_lossy())
			.then(|| tab.file_path.to_string_lossy().into_owned())
	}

	/// `None` hands the open document back to the app's page layout; it is read again only if that changes how it reads.
	pub fn set_active_page_layout(&mut self, layout: Option<PageLayout>) {
		let (Some(index), Some(path)) = (self.active_tab_index(), self.active_paged_document()) else {
			return;
		};
		{
			let mut cfg = self.config.lock().unwrap();
			cfg.set_document_page_layout(&path, layout);
			cfg.flush();
		}
		self.read_again(index, Request::settings());
	}

	/// The open book's key in the config, when it is a braille book read with a table a reader can choose for it alone.
	pub fn active_braille_document(&self) -> Option<String> {
		let tab = self.active_tab()?;
		braille::reads_with_a_braille_table(&tab.local_path().to_string_lossy())
			.then(|| tab.file_path.to_string_lossy().into_owned())
	}

	/// `None` hands the open braille book back to the app's table, telling EBAE from UEB again.
	pub fn set_active_braille_table(&mut self, table: Option<&str>) {
		let (Some(index), Some(path)) = (self.active_tab_index(), self.active_braille_document()) else {
			return;
		};
		{
			let mut cfg = self.config.lock().unwrap();
			if cfg.get_document_braille_table(&path) == table {
				return;
			}
			cfg.set_document_braille_table(&path, table);
			cfg.flush();
		}
		self.read_again(index, Request::settings());
	}

	/// The open document's key in the config, when it is bare text whose encoding the reader can choose.
	pub fn active_text_document(&self) -> Option<String> {
		let tab = self.active_tab()?;
		tab.session.takes_text_encoding().then(|| tab.file_path.to_string_lossy().into_owned())
	}

	/// `None` goes back to detecting the open document's encoding.
	pub fn set_active_encoding(&mut self, encoding: Option<TextEncoding>) {
		let (Some(index), Some(path)) = (self.active_tab_index(), self.active_text_document()) else {
			return;
		};
		{
			let mut cfg = self.config.lock().unwrap();
			cfg.set_document_encoding(&path, encoding);
			cfg.flush();
		}
		self.read_again(index, Request::settings());
	}

	/// The versions the open document holds and which of them is read, or is about to be; `None` when it has only one.
	pub fn active_versions(&self) -> Option<(Vec<Rendition>, usize)> {
		let tab = self.active_tab().filter(|tab| tab.track)?;
		let Renditions { all, current, .. } = tab.session.parsed().renditions.as_ref()?;
		let wanted = all.iter().position(|version| Some(&version.path) == tab.wanted_version.as_ref());
		Some((all.clone(), wanted.unwrap_or(*current)))
	}

	/// By version, whether the reader passes over it on the way to the next or previous one.
	pub fn passed_over_versions(&self, path: &Path, versions: &[Rendition]) -> Vec<bool> {
		let config = self.config.lock().unwrap();
		let passed_over = config.passed_over_renditions(&path.to_string_lossy());
		versions.iter().map(|version| passed_over.contains(&version.path)).collect()
	}

	pub fn pass_over_versions(&self, path: &Path, versions: &[Rendition], passed_over: &[bool]) {
		let passed_over = versions
			.iter()
			.zip(passed_over)
			.filter(|&(_, &passed_over)| passed_over)
			.map(|(version, _)| version.path.clone())
			.collect();
		let mut config = self.config.lock().unwrap();
		config.pass_over_renditions(&path.to_string_lossy(), passed_over);
		config.flush();
	}

	/// Reads the open document on in the next or previous version that can be read and isn't passed over, going round at the ends; false when there is none.
	pub fn step_version(&mut self, next: bool, from_keyboard: bool) -> bool {
		let Some((versions, current)) = self.active_versions() else { return false };
		let Some(tab) = self.active_tab() else { return false };
		let skipped: Vec<bool> = versions
			.iter()
			.zip(self.passed_over_versions(&tab.file_path, &versions))
			.map(|(version, passed_over)| passed_over || tab.unreadable_versions.contains(&version.path))
			.collect();
		let Some(index) = rendition_beside(current, &skipped, next) else { return false };
		self.set_active_version(&versions[index].path, from_keyboard);
		true
	}

	/// Reads the open document on in the version at `rendition`, at the same place.
	pub fn set_active_version(&mut self, rendition: &str, from_keyboard: bool) {
		self.want_version(rendition, Request::version(from_keyboard));
	}

	/// Like [`Self::set_active_version`], for a list that stays open while [`Self::is_version_wanted`].
	pub fn read_listed_version(&mut self, rendition: &str) {
		self.want_version(rendition, Request::listed_version());
	}

	fn want_version(&mut self, rendition: &str, request: Request) {
		let (Some(index), Some((versions, current))) = (self.active_tab_index(), self.active_versions()) else {
			return;
		};
		if versions[current].path != rendition {
			self.tabs[index].wanted_version = Some(rendition.to_string());
			self.read_again(index, request);
		} else if self.tabs[index].wanted_version.is_none() {
			self.choose_version(index, rendition);
		}
	}

	/// Whether another version of the document at `path` was asked for and hasn't been read yet.
	pub fn is_version_wanted(&self, path: &Path) -> bool {
		self.find_tab_by_path(path).is_some_and(|index| self.tabs[index].wanted_version.is_some())
	}

	/// Stays with the version the document at `path` is read in, whichever was asked for.
	pub fn keep_version(&mut self, path: &Path) {
		if let Some(index) = self.find_tab_by_path(path) {
			self.tabs[index].wanted_version = None;
		}
	}

	/// Reads the open document on in the version remembered for it, after that has changed.
	pub fn read_chosen_version(&mut self) {
		let Some((versions, current)) = self.active_versions() else { return };
		let path = self.active_tab().map(|tab| tab.file_path.to_string_lossy().into_owned()).unwrap_or_default();
		let chosen = self.config.lock().unwrap().chosen_rendition(&path);
		if let Some(chosen) = versions.iter().find(|version| Some(&version.path) == chosen.as_ref())
			&& chosen.path != versions[current].path
		{
			self.set_active_version(&chosen.path, false);
		}
	}

	/// Remembers that the reader wants this version, whichever would be selected.
	pub(super) fn choose_version(&self, index: usize, rendition: &str) {
		if let Ok(mut config) = self.config.try_lock() {
			config.choose_rendition(&self.tabs[index].file_path.to_string_lossy(), rendition);
		}
	}

	/// Says which version the tab is read in, with the line the caret is on unless that is being read aloud.
	pub(super) fn announce_version(&self, index: usize, from_keyboard: bool) {
		let tab = &self.tabs[index];
		let Some(version) = tab.session.parsed().rendition() else { return };
		let line = if self.reading_tab_index().is_some() {
			String::new()
		} else {
			tab.session.line_text_at(tab.reading_caret())
		};
		let message = format!("{}\n{line}", version.label);
		announce_text_for_command(self.live_region_label, from_keyboard, &message);
	}

	/// Reads a link's document again from a new download. The old one stays if the new one can't be read.
	pub fn reload_link(&mut self, index: usize, copy: WorkingCopy, from_keyboard: bool) {
		self.stop_ocr_at(index, true);
		self.read_again(index, Request::download(copy, from_keyboard));
	}

	pub(super) fn record_download(&self, index: usize) {
		let tab = &self.tabs[index];
		if let (Some(copy), Some(size)) = (&tab.working_copy, tab.disk_fingerprint.map(FileFingerprint::len)) {
			let link = tab.file_path.to_string_lossy();
			let name = copy.file_name();
			let mut config = self.config.lock().unwrap();
			if config.get_document_download_size(&link) != Some(size)
				|| config.get_document_download_name(&link).as_deref() != Some(name.as_str())
			{
				config.set_document_download(&link, &name, size);
				config.flush();
			}
		}
	}

	/// Reads the document again if its file has changed, unless the reader turned that off.
	pub fn reload_tab_if_changed(&mut self, index: usize) {
		let Some(tab) = self.tabs.get(index).filter(|tab| tab.track) else { return };
		let current = read_fingerprint(tab.local_path());
		if current.is_none() || tab.disk_fingerprint == current {
			return;
		}
		// `try_lock` because a frame-activation caller may be inside a nested modal loop whose opener holds the lock.
		if self.config.try_lock().is_ok_and(|cfg| cfg.get_app_bool("auto_reload_documents", true)) {
			self.read_again(index, Request::file(Tell::Politely));
		}
	}

	/// Reads the document again because the reader asked, whether or not its file has changed.
	pub fn reload_tab(&mut self, index: usize, from_keyboard: bool) {
		// A source view's title is applied once at open, so a re-parse would leave "Source: ..." over an ordinary reading.
		if self.tabs.get(index).is_none_or(|tab| !tab.track || read_fingerprint(tab.local_path()).is_none()) {
			return;
		}
		// Or its pages would land in the new text; quietly, because its page count would describe the replaced text.
		self.stop_ocr_at(index, true);
		self.read_again(index, Request::file(Tell::Asked { from_keyboard }));
	}

	/// For an untracked document Paperback writes itself, a Scribe conversion still arriving. Read before returning, as its writer goes on to say it can be read, and may write the next part at any time.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	pub fn refresh_tab(&mut self, index: usize) {
		let Some(tab) = self.tabs.get_mut(index) else { return };
		let (forced_extension, settings, display, style) = {
			let Ok(cfg) = self.config.try_lock() else { return };
			let path = tab.file_path.to_string_lossy();
			(
				cfg.get_document_format(&path),
				parse_settings(&cfg, &path),
				cfg.display_settings(),
				readability_style(&cfg),
			)
		};
		let path = tab.local_path().to_path_buf();
		match parse_with_text(&path, "", &forced_extension, settings, display) {
			Ok(session) => {
				self.follow_session(index, &session);
				let tab = &mut self.tabs[index];
				let unchanged =
					session.handle().document().buffer.content == tab.session.handle().document().buffer.content;
				install_session(tab, session, unchanged, &style);
				if let Some(reading) = tab.reading.as_mut() {
					reading.outdated = true;
				}
			}
			Err(error) => tracing::error!(path = %path.display(), %error, "failed to re-parse document"),
		}
	}
}

/// `path` is the document's key in the config, which for a link is the link.
pub(super) fn parse_settings(cfg: &ConfigManager, path: &str) -> ParseSettings {
	let own_braille_table = cfg.get_document_braille_table(path);
	ParseSettings {
		render_tables_inline: cfg.get_app_bool("render_tables_inline", true),
		page_layout: cfg.page_layout_for(path),
		strip_running_text: cfg.get_app_bool("strip_running_text", true),
		markdown_dollar_math: cfg.get_app_bool("markdown_dollar_math", true),
		braille_table: own_braille_table
			.unwrap_or_else(|| braille::chosen_table(&cfg.get_app_string("braille_table", braille::DEFAULT_TABLE))),
		braille_table_fixed: own_braille_table.is_some(),
		keep_braille: cfg.get_app_bool("keep_braille", false),
		encoding: cfg.get_document_encoding(path),
		rendition: cfg.chosen_rendition(path),
		rendition_language: Some(language(cfg)),
	}
}

/// The language set for the app, or else the system's.
fn language(cfg: &ConfigManager) -> String {
	let language = cfg.get_app_string("language", "");
	if language.is_empty() { LanguageManager::system_language() } else { language }
}

/// Reads a document and puts back the text OCR found in it. Safe on any thread; its result goes in a tab with [`install_session`].
pub(super) fn parse_with_text(
	path: &Path,
	password: &str,
	forced_extension: &str,
	settings: ParseSettings,
	display: DisplaySettings,
) -> Result<DocumentSession, String> {
	let joins = joins_lines(path) && settings.page_layout.joins_lines();
	let mut session = DocumentSession::new(&path.to_string_lossy(), password, forced_extension, settings)?;
	session.set_display_settings(display);
	restore_recognized(&mut session, path, joins);
	Ok(session)
}

/// Puts a freshly parsed session in the tab, keeping the caret on the words it was on (or near a link target in the text, where those are gone).
pub(super) fn install_session(
	tab: &mut DocumentTab,
	new_session: DocumentSession,
	unchanged: bool,
	style: &ReadabilityStyle,
) {
	let new_fingerprint = read_fingerprint(tab.local_path());
	let current_pos = tab.reading_caret();
	let pos = current_pos.min(tab.session.handle().document().buffer.end());
	let mut new_session = new_session;
	if let Some(place) = new_session.follow_rendition(&tab.session, pos) {
		tab.session = new_session;
		show_new_text_at(tab, place, new_fingerprint, style);
		return;
	}
	// Uses the full `id_positions` key, not `nearest_fragment_before`, which strips EPUB's "path#" prefix and so fails the lookup after reparsing.
	let anchors: Vec<(String, DocPos)> =
		tab.session.handle().document().id_positions.iter().map(|(key, &offset)| (key.clone(), offset)).collect();
	let old_len = tab.session.document_len().get().max(1);
	// Text that only changed after a position, as a document still arriving does, keeps it where it was rather than moving it in proportion.
	let unchanged_chars = if unchanged {
		usize::MAX
	} else {
		let (old, new) =
			(&tab.session.handle().document().buffer.content, &new_session.handle().document().buffer.content);
		old.chars().zip(new.chars()).take_while(|(old, new)| old == new).count()
	};
	let (history, history_index) = {
		let (history, index) = tab.session.get_history();
		(history.to_vec(), index)
	};
	let places: Vec<DocPos> = history.iter().copied().chain([pos]).collect();
	let found = if unchanged { vec![None; places.len()] } else { new_session.places_from(&tab.session, &places) };
	tab.session = new_session;
	// Scaled by length rather than through the whole-number percentage, which in a book of millions of characters is tens of thousands off.
	let doc_len = tab.session.document_len();
	let new_anchors = &tab.session.handle().document().id_positions;
	// The caret and Back's history go through the same mapping, or Back would land on whatever text now sits at the old offsets.
	let remap = |(pos, found): (DocPos, Option<DocPos>)| -> DocPos {
		if pos.get() <= unchanged_chars {
			return pos;
		}
		if let Some(found) = found {
			return found;
		}
		anchors
			.iter()
			.filter(|&&(_, offset)| offset <= pos)
			.max_by_key(|&&(_, offset)| offset)
			.and_then(|(key, offset)| new_anchors.get(key).map(|&new_offset| new_offset + (pos - *offset)))
			.unwrap_or_else(|| DocPos::from_raw(pos.get().saturating_mul(doc_len.get()) / old_len))
	};
	let mut history: Vec<DocPos> = places.into_iter().zip(found).map(remap).collect();
	let restored_pos = history.pop().unwrap_or_default();
	tab.session.set_history(&history, history_index);
	show_new_text_at(tab, restored_pos, new_fingerprint, style);
}

/// A scan's new pages go on after the text already in the control, so the caret, the selection and a screen reader's place stay as they are. Text that changed earlier, as a rescanned page's does, is put in whole.
pub(super) fn install_grown(tab: &mut DocumentTab, mut session: DocumentSession, style: &ReadabilityStyle) {
	let (old, new) = (&tab.session.handle().document().buffer.content, &session.handle().document().buffer.content);
	if !grows(old, new) || tab.look.get() != ParagraphLook::of(style) {
		install_session(tab, session, false, style);
		return;
	}
	let to_end = tab.window.end() >= tab.session.document_len().as_pos();
	let (history, index) = tab.session.get_history();
	session.set_history(history, index);
	tab.session = session;
	tab.disk_fingerprint = read_fingerprint(tab.local_path());
	// Otherwise the new pages come in as the reader gets near them.
	if !to_end {
		return;
	}
	let doc_len = tab.session.document_len();
	loop {
		let end = tab.window.end();
		if !DocumentManager::extend_window_forward(tab) {
			tracing::warn!("a scan's new pages could not be added to the text; putting it in again");
			let position = tab.reading_caret();
			show_at(tab, position, style);
			return;
		}
		if tab.window.end() == end || tab.window.end() >= doc_len.as_pos() || !should_use_whole_document(doc_len) {
			return;
		}
	}
}

/// Whether `new` is `old` with more after it, on a line of its own, since text is only ever added to the control by whole paragraphs.
fn grows(old: &str, new: &str) -> bool {
	old.ends_with('\n') && new.len() > old.len() && new.starts_with(old)
}

fn show_new_text_at(
	tab: &mut DocumentTab,
	position: DocPos,
	fingerprint: Option<FileFingerprint>,
	style: &ReadabilityStyle,
) {
	show_at(tab, position, style);
	tab.disk_fingerprint = fingerprint;
	// The caret was re-derived rather than carried over, so there's nothing honest to map the old mark onto.
	tab.selection_mark.set(None);
	tab.incremental_selection.borrow_mut().take();
}

/// Fills the tab's text control from its session around `position`, with the caret there.
fn show_at(tab: &mut DocumentTab, restored_pos: DocPos, style: &ReadabilityStyle) {
	let doc_len = tab.session.document_len();
	// A whole-document load through RTF takes minutes on a book of tens of millions of characters, which is what a reload used to do; load the same window navigation would, around the restored position.
	let slice = if should_use_whole_document(doc_len) {
		tab.session.get_window(DocPos::ZERO, doc_len.as_pos())
	} else {
		let (start, end) = target_window_bounds(restored_pos, doc_len);
		tab.session.get_window(start, end)
	};
	#[cfg(target_os = "windows")]
	tab.unmark_links();
	tab.window = TextWindow::of(&slice);
	style_and_fill(tab.text_ctrl, &tab.session, &slice, &tab.window, style);
	tab.look.set(ParagraphLook::of(style));
	tab.panel.layout();
	let restored = tab.window.to_local(restored_pos);
	tab.text_ctrl.set_insertion_point(restored);
	tab.text_ctrl.show_position(restored);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_text_added_after_the_last_line_is_appended() {
		assert!(grows("One\n", "One\nTwo\n"));
		assert!(!grows("One\n", "One\n"), "nothing to add");
		assert!(!grows("One", "One more\n"), "the last line changed");
		assert!(!grows("One\nTwo\n", "Uno\nTwo\nThree\n"), "an earlier page changed");
	}

	#[test]
	fn a_document_is_read_in_the_language_set_for_the_app_or_else_the_systems() {
		let dir = tempfile::tempdir().unwrap();
		let mut config = ConfigManager::new();
		assert!(config.initialize(dir.path().join("Paperback.toml")));
		let language = |config: &ConfigManager| parse_settings(config, "book.epub").rendition_language;
		assert_eq!(language(&config), Some(LanguageManager::system_language()));
		config.set_app_string("language", "en");
		assert_eq!(language(&config).as_deref(), Some("en"));
	}
}
