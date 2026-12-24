//! The mark is a document position so it survives window reloads, and text is read from the session since the control only holds a slice.

use std::{rc::Rc, sync::Mutex};

#[cfg(target_os = "windows")]
use paperback_core::document::DocLen;
use paperback_core::{
	config::ConfigManager,
	document::DocPos,
	session::{ExpandOutcome, IncrementalSelection, ReduceOutcome, SelectionStep, SelectionUnit},
};
use patois::{nt, t};
use wxdragon::{clipboard::Clipboard, prelude::*};

use super::{
	document_manager::{CopySource, DocumentManager, DocumentTab, TabIncrementalSelection, copy_source},
	navigation,
	text_render::reload_window_around,
};
use crate::ui::navigation::{announce_for_command, announce_for_selection_command, announce_text_for_command};

enum CopyOutcome {
	NoMark,
	Empty,
	Text(String),
}

fn ordered_ends(mark: DocPos, caret: DocPos) -> (DocPos, DocPos) {
	if mark <= caret { (mark, caret) } else { (caret, mark) }
}

/// Shared with plain Ctrl+C, since both are the same action to the reader.
pub fn copied_announcement(count: usize) -> String {
	// TRANSLATORS: Announced after text is copied, with Ctrl+C or from the marked beginning of a selection. The %d placeholder is replaced with the number of characters copied. Plural form is chosen by that count.
	nt("%d character copied.", "%d characters copied.", u64::try_from(count).unwrap_or(0)).replacen(
		"%d",
		&count.to_string(),
		1,
	)
}

/// Flushed because on Windows wx hands the clipboard a data object Paperback owns, which goes when the app exits; a failed flush still leaves the text while running, so only the write decides success.
pub fn copy_to_clipboard(text: &str) -> bool {
	let clipboard = Clipboard::get();
	let copied = clipboard.set_text(text);
	if copied {
		clipboard.flush();
	}
	copied
}

pub fn handle_set_selection_start(dm: &Rc<Mutex<DocumentManager>>, live_region_label: StaticText, from_keyboard: bool) {
	{
		let dm = dm.lock().unwrap();
		let Some(position) = dm.active_tab().map(navigation::doc_caret) else {
			return;
		};
		dm.set_selection_mark(Some(position));
	}
	// TRANSLATORS: Announced when the reader marks the beginning of a selection to copy from later.
	announce_for_command(live_region_label, from_keyboard, t("Beginning of selection set."));
}

pub fn handle_copy_from_selection_start(
	dm: &Rc<Mutex<DocumentManager>>,
	live_region_label: StaticText,
	from_keyboard: bool,
) {
	// The clipboard write stays outside the lock: OLE can pump messages on Windows, and a handler re-locking this non-reentrant mutex would deadlock.
	let outcome = {
		let dm = dm.lock().unwrap();
		let Some(tab) = dm.active_tab() else {
			return;
		};
		match dm.selection_mark() {
			None => CopyOutcome::NoMark,
			Some(mark) => {
				// Spent either way, so a second press says so rather than quietly copying from a mark the reader has moved past.
				dm.set_selection_mark(None);
				let (from, to) = ordered_ends(mark, navigation::doc_caret(tab));
				// Inclusive: the caret sits at the start of the character being spoken, so ending there would drop the one the reader stopped on.
				let end = tab.session.pos_after_char_at(to);
				let text = tab.session.text_range(from, end);
				if text.is_empty() { CopyOutcome::Empty } else { CopyOutcome::Text(text) }
			}
		}
	};
	let message = match outcome {
		// TRANSLATORS: Announced when the copy-from-selection shortcut is pressed before any beginning of a selection has been marked.
		CopyOutcome::NoMark => t("Cannot copy; set beginning of selection first."),
		// TRANSLATORS: Announced when a copy had nothing to copy: no text was selected, or the marked beginning of a selection is at the reader's own position, leaving nothing between the two.
		CopyOutcome::Empty => t("Nothing to copy."),
		CopyOutcome::Text(text) => {
			// Counted in chars: an astral-plane character is one to a listener, though two of a text control's units.
			let count = text.chars().count();
			if copy_to_clipboard(&text) {
				copied_announcement(count)
			} else {
				// TRANSLATORS: Announced when the copy ran but the text could not be put on the clipboard, so nothing was copied.
				t("Could not copy to the clipboard.")
			}
		}
	};
	announce_for_command(live_region_label, from_keyboard, message);
}

/// Leaves the mark in place so the copy and the jump can be used in either order, repeatedly.
pub fn handle_jump_to_selection_start(
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	live_region_label: StaticText,
	from_keyboard: bool,
) {
	let (message, history_update) = {
		let mut dm = dm.lock().unwrap();
		let Some(tab) = dm.active_tab_mut() else {
			return;
		};
		match tab.selection_mark.get() {
			None => (
				// TRANSLATORS: Announced when the shortcut that jumps back to the beginning of a marked selection is pressed with no beginning marked.
				t("Cannot jump; set beginning of selection first."),
				None,
			),
			Some(mark) => {
				let update = navigation::move_to_offset_and_record_history(tab, mark);
				// TRANSLATORS: Announced after jumping back to the marked beginning of the selection.
				(t("Jumped to beginning of selection."), tab.track.then_some(update))
			}
		}
	};
	announce_for_command(live_region_label, from_keyboard, message);
	navigation::persist_navigation_history(config, history_update.as_ref());
}

enum ReadSelectionOutcome {
	Empty,
	Document,
	Pages(usize),
	Text(String),
}

fn applied_ctrl_range(tab: &DocumentTab) -> (i64, i64) {
	let (from, to) = navigation::selected_range(tab.text_ctrl);
	(from.get(), to.get())
}

fn selected_doc_range(tab: &DocumentTab) -> (DocPos, DocPos) {
	let doc_len = tab.session.document_len();
	let source = copy_source(
		tab.text_ctrl.get_selection(),
		tab.text_ctrl.get_last_position(),
		tab.window.is_whole_document(doc_len),
	);
	if source == CopySource::WholeDocument {
		(DocPos::ZERO, doc_len.as_pos())
	} else {
		navigation::doc_selected_range(tab)
	}
}

#[cfg(target_os = "windows")]
fn visual_line_doc_bounds(tab: &DocumentTab, pos: DocPos) -> Option<(DocPos, DocPos)> {
	if pos < tab.window.start() || pos > tab.window.end() {
		return None;
	}
	let local = tab.window.to_local(pos);
	let (local_start, local_end) = super::reader_units::visual_line_at(tab.text_ctrl, local)?;
	let doc_start = tab.window.to_doc(local_start);
	let doc_end = tab.window.to_doc(local_end);
	if doc_start >= doc_end {
		return None;
	}
	let text = tab.session.text_range(doc_start, doc_end);
	let trimmed = text.trim_end_matches(['\r', '\n']);
	let trimmed_end = doc_start + DocLen::of(trimmed);
	(trimmed_end > doc_start).then_some((doc_start, trimmed_end))
}

fn load_range(tab: &mut DocumentTab, start: DocPos, end: DocPos) {
	if start < tab.window.start() || start > tab.window.end() {
		reload_window_around(tab, start, "incremental selection");
	}
	while tab.window.end() < end {
		let loaded_end = tab.window.end();
		if !DocumentManager::extend_window_forward(tab) {
			reload_window_around(tab, start, "append failed");
			return;
		}
		if tab.window.end() <= loaded_end {
			return;
		}
	}
}

fn apply_doc_selection(tab: &mut DocumentTab, start: DocPos, end: DocPos) -> (i64, i64) {
	tab.text_ctrl.set_focus();
	if tab.session.covers_entire_document(start, end) {
		tab.text_ctrl.select_all();
		return applied_ctrl_range(tab);
	}
	load_range(tab, start, end);
	let last = tab.text_ctrl.get_last_position();
	let local_start = tab.window.to_local(start).min(last);
	let local_end = tab.window.to_local(end).min(last);
	if local_start == local_end {
		tab.text_ctrl.set_insertion_point(local_start);
		tab.text_ctrl.show_position(local_start);
	} else {
		tab.text_ctrl.set_selection(local_start, local_end);
	}
	applied_ctrl_range(tab)
}

fn pages_announcement(count: usize) -> String {
	if count > 1 {
		nt("%d page selected.", "%d pages selected.", u64::try_from(count).unwrap_or(0)).replacen(
			"%d",
			&count.to_string(),
			1,
		)
	} else {
		selection_unit_announcement(SelectionUnit::Page)
	}
}

fn step_announcement(tab: &DocumentTab, step: SelectionStep) -> String {
	match step.unit {
		SelectionUnit::Page => pages_announcement(tab.session.whole_pages_covered(step.start, step.end)),
		unit => selection_unit_announcement(unit),
	}
}

fn selection_unit_announcement(unit: SelectionUnit) -> String {
	match unit {
		// TRANSLATORS: Announced when incremental text selection selects a word.
		SelectionUnit::Word => t("Word selected."),
		// TRANSLATORS: Announced when incremental text selection selects a sentence.
		SelectionUnit::Sentence => t("Sentence selected."),
		// TRANSLATORS: Announced when incremental text selection selects a line.
		SelectionUnit::Line => t("Line selected."),
		// TRANSLATORS: Announced when incremental text selection selects a paragraph.
		SelectionUnit::Paragraph => t("Paragraph selected."),
		// TRANSLATORS: Announced when incremental text selection selects a page.
		SelectionUnit::Page => t("Page selected."),
		// TRANSLATORS: Announced when incremental text selection selects the entire document.
		SelectionUnit::Document => t("Document selected."),
	}
}

fn read_selection_message(outcome: ReadSelectionOutcome) -> String {
	match outcome {
		// TRANSLATORS: Announced when the Read Selection shortcut is pressed with nothing selected.
		ReadSelectionOutcome::Empty => t("No text selected."),
		// TRANSLATORS: Announced when reading the selection and the entire document is selected.
		ReadSelectionOutcome::Document => t("Document selected."),
		ReadSelectionOutcome::Pages(count) => pages_announcement(count),
		ReadSelectionOutcome::Text(text) => text,
	}
}

pub fn handle_expand_selection(
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	live_region_label: StaticText,
	from_keyboard: bool,
) {
	let from_cursor = config.lock().unwrap().get_app_bool("expand_selection_from_cursor", false);
	let (message, changed_selection) = {
		let mut dm = dm.lock().unwrap();
		let Some(tab) = dm.active_tab_mut() else {
			return;
		};
		let mut state =
			tab.active_incremental_selection().filter(|state| state.from_cursor == from_cursor).unwrap_or_else(|| {
				let origin = navigation::doc_caret(tab);
				let initial_range = selected_doc_range(tab);
				IncrementalSelection::new(origin, initial_range, from_cursor)
			});
		#[cfg(target_os = "windows")]
		let outcome = state.expand(&tab.session, Some(&|pos| visual_line_doc_bounds(tab, pos)));
		#[cfg(not(target_os = "windows"))]
		let outcome = state.expand(&tab.session, None);
		match outcome {
			ExpandOutcome::Selected(step) => {
				let applied = apply_doc_selection(tab, step.start, step.end);
				*tab.incremental_selection.borrow_mut() =
					Some(TabIncrementalSelection { state, applied_ctrl_range: applied });
				(step_announcement(tab, step), true)
			}
			ExpandOutcome::AlreadyDocument => {
				// TRANSLATORS: Announced when pressing Expand Selection while the entire document is already selected.
				(t("Entire document already selected."), false)
			}
			ExpandOutcome::Empty => {
				// TRANSLATORS: Announced when pressing Expand Selection in an empty document or where nothing can be selected.
				(t("Nothing to select."), false)
			}
		}
	};
	if changed_selection {
		announce_for_selection_command(live_region_label, from_keyboard, message);
	} else {
		announce_for_command(live_region_label, from_keyboard, message);
	}
}

pub fn handle_reduce_selection(dm: &Rc<Mutex<DocumentManager>>, live_region_label: StaticText, from_keyboard: bool) {
	let (message, changed_selection) = {
		let mut dm = dm.lock().unwrap();
		let Some(tab) = dm.active_tab_mut() else {
			return;
		};
		let Some(mut state) = tab.active_incremental_selection() else {
			tab.incremental_selection.borrow_mut().take();
			drop(dm);
			// TRANSLATORS: Announced when pressing Reduce Selection with no active incremental selection.
			announce_for_command(live_region_label, from_keyboard, t("No selection to reduce."));
			return;
		};
		match state.reduce() {
			ReduceOutcome::Selected(step) => {
				let applied = apply_doc_selection(tab, step.start, step.end);
				*tab.incremental_selection.borrow_mut() =
					Some(TabIncrementalSelection { state, applied_ctrl_range: applied });
				(step_announcement(tab, step), true)
			}
			ReduceOutcome::Cleared { start, end } => {
				apply_doc_selection(tab, start, end);
				tab.incremental_selection.borrow_mut().take();
				// TRANSLATORS: Announced when reducing an incremental selection restores the original cursor position or clears it.
				let message = if start == end { t("Selection cleared.") } else { t("Original selection restored.") };
				(message, true)
			}
			ReduceOutcome::NoSelection => {
				tab.incremental_selection.borrow_mut().take();
				// TRANSLATORS: Announced when pressing Reduce Selection with no active incremental selection.
				(t("No selection to reduce."), false)
			}
		}
	};
	if changed_selection {
		announce_for_selection_command(live_region_label, from_keyboard, message);
	} else {
		announce_for_command(live_region_label, from_keyboard, message);
	}
}

fn classify_selected_range(tab: &DocumentTab, from: DocPos, to: DocPos) -> ReadSelectionOutcome {
	if from >= to {
		return ReadSelectionOutcome::Empty;
	}
	if tab.session.covers_entire_document(from, to) {
		return ReadSelectionOutcome::Document;
	}
	match tab.session.whole_pages_covered(from, to) {
		0 => ReadSelectionOutcome::Text(tab.session.text_range(from, to)),
		count => ReadSelectionOutcome::Pages(count),
	}
}

pub fn handle_read_selection(dm: &Rc<Mutex<DocumentManager>>, live_region_label: StaticText, from_keyboard: bool) {
	let outcome = {
		let dm = dm.lock().unwrap();
		let Some(tab) = dm.active_tab() else {
			return;
		};
		let (from, to) =
			tab.active_incremental_selection().map_or_else(|| selected_doc_range(tab), |state| state.current_range());
		classify_selected_range(tab, from, to)
	};
	announce_text_for_command(live_region_label, from_keyboard, &read_selection_message(outcome));
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ordered_ends_normalizes_to_document_order() {
		let (four, five, nine) = (DocPos::from_raw(4), DocPos::from_raw(5), DocPos::from_raw(9));
		assert_eq!(ordered_ends(five, nine), (five, nine));
		assert_eq!(ordered_ends(nine, five), (five, nine));
		assert_eq!(ordered_ends(four, four), (four, four));
	}

	#[test]
	fn copied_announcement_names_the_character_count() {
		assert_eq!(copied_announcement(42), "42 characters copied.");
		assert_eq!(copied_announcement(0), "0 characters copied.");
	}

	#[test]
	fn copied_announcement_singular_for_one_character() {
		assert_eq!(copied_announcement(1), "1 character copied.");
	}

	#[test]
	fn read_selection_message_reports_empty_page_document_and_text() {
		assert_eq!(read_selection_message(ReadSelectionOutcome::Empty), "No text selected.");
		assert_eq!(read_selection_message(ReadSelectionOutcome::Pages(1)), "Page selected.");
		assert_eq!(read_selection_message(ReadSelectionOutcome::Pages(2)), "2 pages selected.");
		assert_eq!(read_selection_message(ReadSelectionOutcome::Document), "Document selected.");
		assert_eq!(read_selection_message(ReadSelectionOutcome::Text("hello".to_string())), "hello");
	}
}
