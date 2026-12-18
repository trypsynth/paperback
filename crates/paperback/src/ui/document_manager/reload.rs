use std::{fs, path::Path, time::SystemTime};

use paperback_core::{
	config::ConfigManager,
	document::{DocPos, PageLayout, ParseSettings},
	parser::{PASSWORD_REQUIRED_ERROR_PREFIX, braille},
	session::DocumentSession,
};
use patois::t;
use wxdragon::prelude::*;

use super::{
	DocumentManager, DocumentTab,
	lifecycle::{build_document_load_error_message, prompt_for_password, show_error_dialog},
	ocr::{joins_lines, restore_recognized},
};
use crate::{
	text_window::{TextWindow, should_use_whole_document, target_window_bounds},
	ui::{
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
		let (style, parse_inputs) = {
			let cfg = self.config.lock().unwrap();
			let parse_inputs: Vec<(String, String, ParseSettings)> = self
				.tabs
				.iter()
				.map(|tab| {
					let path_str = tab.file_path.to_string_lossy();
					(
						cfg.get_document_password(&path_str),
						cfg.get_document_format(&path_str),
						parse_settings(&cfg, &path_str),
					)
				})
				.collect();
			(readability_style(&cfg), parse_inputs)
		};
		for (tab, (password, forced_extension, settings)) in self.tabs.iter_mut().zip(parse_inputs) {
			let _ = reparse_tab_in_place(tab, &password, &forced_extension, settings, &style);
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
		let (inputs, style) = {
			let cfg = self.config.lock().unwrap();
			let before = cfg.page_layout_for(&path);
			cfg.set_document_page_layout(&path, layout);
			cfg.flush();
			let inputs = (cfg.page_layout_for(&path) != before).then(|| {
				(cfg.get_document_password(&path), cfg.get_document_format(&path), parse_settings(&cfg, &path))
			});
			(inputs, readability_style(&cfg))
		};
		if let Some((password, forced_extension, settings)) = inputs {
			let _ = reparse_tab_in_place(&mut self.tabs[index], &password, &forced_extension, settings, &style);
		}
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
		let (inputs, style) = {
			let cfg = self.config.lock().unwrap();
			if cfg.get_document_braille_table(&path) == table {
				return;
			}
			cfg.set_document_braille_table(&path, table);
			cfg.flush();
			let inputs =
				(cfg.get_document_password(&path), cfg.get_document_format(&path), parse_settings(&cfg, &path));
			(inputs, readability_style(&cfg))
		};
		let (password, forced_extension, settings) = inputs;
		let _ = reparse_tab_in_place(&mut self.tabs[index], &password, &forced_extension, settings, &style);
	}

	pub fn reload_link(&mut self, index: usize, copy: WorkingCopy) -> bool {
		let Some(tab) = self.tabs.get_mut(index) else {
			return false;
		};
		let previous = (tab.working_copy.replace(copy), tab.disk_fingerprint);
		if !self.reload_tab(index, true) {
			let tab = &mut self.tabs[index];
			(tab.working_copy, tab.disk_fingerprint) = previous;
			return false;
		}
		let tab = &self.tabs[index];
		if let (Some(copy), Some(size)) = (&tab.working_copy, tab.disk_fingerprint.map(FileFingerprint::len)) {
			let link = tab.file_path.to_string_lossy();
			let name = copy.file_name();
			let config = self.config.lock().unwrap();
			if config.get_document_download_size(&link) != Some(size)
				|| config.get_document_download_name(&link).as_deref() != Some(name.as_str())
			{
				config.set_document_download(&link, &name, size);
				config.flush();
			}
		}
		true
	}

	pub fn reload_tab_if_changed(&mut self, index: usize) -> bool {
		self.reload_tab(index, false)
	}

	/// `forced` (F5) skips the changed-file and auto-reload checks, since turning that setting off asks not to be reloaded unasked and F5 is asking.
	pub fn reload_tab(&mut self, index: usize, forced: bool) -> bool {
		let Some(tab) = self.tabs.get(index) else {
			return false;
		};
		// A source view's title is applied once at open, so a re-parse would leave "Source: ..." over an ordinary reading.
		if !tab.track {
			return false;
		}
		self.reparse(index, forced)
	}

	/// For an untracked document Paperback writes itself, such as a Scribe conversion still arriving.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	pub fn refresh_tab(&mut self, index: usize) -> bool {
		index < self.tabs.len() && self.reparse(index, true)
	}

	fn reparse(&mut self, index: usize, forced: bool) -> bool {
		let tab = &self.tabs[index];
		let Some(current) = read_fingerprint(tab.local_path()) else {
			return false;
		};
		if !forced && tab.disk_fingerprint == Some(current) {
			return false;
		}
		let path_str = tab.file_path.to_string_lossy().to_string();
		if forced {
			// Or its pages would land in the new text; quietly, because its page count would describe the replaced text.
			self.stop_ocr_at(index, true);
		}
		// `try_lock` because a frame-activation caller may be inside a nested modal loop whose opener holds the lock.
		let Ok(cfg) = self.config.try_lock() else {
			return false;
		};
		if !forced && !cfg.get_app_bool("auto_reload_documents", true) {
			return false;
		}
		let password = cfg.get_document_password(&path_str);
		let forced_extension = cfg.get_document_format(&path_str);
		let settings = parse_settings(&cfg, &path_str);
		let style = readability_style(&cfg);
		drop(cfg);
		let tab = &mut self.tabs[index];
		let (positions, history_index) = tab.session.get_history();
		let positions = positions.to_vec();
		let reloaded = match reparse_tab_in_place(tab, &password, &forced_extension, settings, &style) {
			Ok(()) => true,
			Err(err) if err.starts_with(PASSWORD_REQUIRED_ERROR_PREFIX) => {
				// Recorded before the prompt so a re-entrant call during its modal loop sees the file as unchanged and skips a second prompt.
				tab.disk_fingerprint = Some(current);
				self.reprompt_password_and_reparse(index, &path_str, &forced_extension, settings, &style)
			}
			Err(_) => false,
		};
		let tab = &mut self.tabs[index];
		if reloaded {
			tab.session.set_history(&positions, history_index);
			tracing::info!(path = %path_str, forced, "document reloaded");
		} else {
			tab.disk_fingerprint = Some(current);
		}
		reloaded
	}

	fn reprompt_password_and_reparse(
		&mut self,
		index: usize,
		path_str: &str,
		forced_extension: &str,
		settings: ParseSettings,
		style: &ReadabilityStyle,
	) -> bool {
		if let Ok(cfg) = self.config.try_lock() {
			cfg.set_document_password(path_str, "");
		}
		// Dismissing keeps the old content without an error, since the reload wasn't the reader's doing.
		let Some(password) = prompt_for_password(&self.notebook) else {
			return false;
		};
		let tab = &mut self.tabs[index];
		match reparse_tab_in_place(tab, &password, forced_extension, settings, style) {
			Ok(()) => {
				if !password.is_empty()
					&& let Ok(cfg) = self.config.try_lock()
				{
					cfg.set_document_password(path_str, &password);
				}
				true
			}
			Err(err) => {
				let message = build_document_load_error_message(&self.tabs[index].file_path, &err);
				// TRANSLATORS: Generic error dialog title
				show_error_dialog(&self.notebook, &message, &t("Error"));
				false
			}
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
	}
}

pub(super) fn reparse_tab_in_place(
	tab: &mut DocumentTab,
	password: &str,
	forced_extension: &str,
	settings: ParseSettings,
	style: &ReadabilityStyle,
) -> Result<(), String> {
	let parse_path = tab.local_path().to_string_lossy().into_owned();
	let mut new_session = match DocumentSession::new(&parse_path, password, forced_extension, settings) {
		Ok(session) => session,
		Err(err) => {
			tracing::error!(path = %parse_path, error = %err, "failed to re-parse document");
			return Err(err);
		}
	};
	let unchanged = new_session.handle().document().buffer.content == tab.session.handle().document().buffer.content;
	let local_path = tab.local_path().to_path_buf();
	restore_recognized(&mut new_session, &local_path, joins_lines(&local_path) && settings.page_layout.joins_lines());
	install_session(tab, new_session, unchanged, style);
	Ok(())
}

/// A scan that grows is parsed off the UI thread, with its text put back, then installed with [`install_session`].
pub(super) fn parse_with_text(path: &Path, settings: ParseSettings) -> Result<DocumentSession, String> {
	let parse_path = path.to_string_lossy().into_owned();
	let mut session = DocumentSession::new(&parse_path, "", "", settings)?;
	restore_recognized(&mut session, path, joins_lines(path) && settings.page_layout.joins_lines());
	Ok(session)
}

/// Puts a freshly parsed session in the tab, keeping the caret where it was (by anchor where there is one).
pub(super) fn install_session(
	tab: &mut DocumentTab,
	new_session: DocumentSession,
	unchanged: bool,
	style: &ReadabilityStyle,
) {
	let new_fingerprint = read_fingerprint(tab.local_path());
	let current_pos = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
	let pos = current_pos.min(tab.session.handle().document().buffer.end());
	// Uses the full `id_positions` key, not `nearest_fragment_before`, which strips EPUB's "path#" prefix and so fails the lookup after reparsing.
	let stable_anchor = {
		let id_positions = &tab.session.handle().document().id_positions;
		id_positions
			.iter()
			.filter(|&(_, &off)| off <= pos)
			.max_by_key(|&(_, &off)| off)
			.map(|(key, &anchor_off)| (key.clone(), pos - anchor_off))
	};
	let old_len = tab.session.document_len().get().max(1);
	// Text that only changed after the caret, as a document still arriving does, keeps the reader where they were rather than moving them in proportion.
	let unmoved = unchanged || {
		let (old, new) =
			(&tab.session.handle().document().buffer.content, &new_session.handle().document().buffer.content);
		old.chars().zip(new.chars()).take_while(|(old, new)| old == new).count() >= pos.get()
	};
	tab.session = new_session;
	// Scaled by length rather than through the whole-number percentage, which in a book of millions of characters is tens of thousands off.
	let doc_len = tab.session.document_len();
	let proportional = || DocPos::from_raw(pos.get().saturating_mul(doc_len.get()) / old_len);
	let restored_pos = if unmoved {
		pos
	} else if let Some((ref key, within)) = stable_anchor {
		tab.session
			.handle()
			.document()
			.id_positions
			.get(key)
			.map_or_else(proportional, |&new_anchor_off| new_anchor_off + within)
	} else {
		proportional()
	};
	// A whole-document load through RTF takes minutes on a book of tens of millions of characters, which is what a reload used to do; load the same window navigation would, around the restored position.
	let slice = if should_use_whole_document(doc_len) {
		tab.session.get_window(DocPos::ZERO, doc_len.as_pos())
	} else {
		let (start, end) = target_window_bounds(restored_pos, doc_len);
		tab.session.get_window(start, end)
	};
	tab.window = TextWindow::of(&slice);
	style_and_fill(tab.text_ctrl, &tab.session, &slice, &tab.window, style);
	tab.look.set(ParagraphLook::of(style));
	tab.panel.layout();
	let restored = tab.window.to_local(restored_pos);
	tab.text_ctrl.set_insertion_point(restored);
	tab.text_ctrl.show_position(restored);
	tab.disk_fingerprint = new_fingerprint;
	// The caret was re-derived rather than carried over, so there's nothing honest to map the old mark onto.
	tab.selection_mark.set(None);
}
