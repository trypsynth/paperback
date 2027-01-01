//! A closure on a control cannot borrow the tab that owns it, so handlers reach the active (focused) tab through the document manager.
use std::{cell::Cell, rc::Rc, sync::Mutex};

use paperback_core::config::ActionId;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use paperback_core::document::DocPos;
use patois::t;
use wxdragon::{
	event::{EventType, KeyboardEvent},
	prelude::*,
};

use super::{
	bookmark_sounds::MoveUnit,
	document_manager::{DocumentManager, tab_index_for_key},
	menu, menu_ids, readability,
	reader_ctrl::ReaderCtrl,
};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use super::{document_manager::DocumentTab, text_render::reload_window_around};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use crate::text_window::CtrlPos;

mod activation;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use windows::try_navigate_line_by_column;

pub(super) fn build_text_ctrl(
	panel: Panel,
	word_wrap: bool,
	self_rc: &Rc<Mutex<DocumentManager>>,
	frame: Frame,
	from_keyboard: Rc<Cell<bool>>,
) -> ReaderCtrl {
	let style = TextCtrlStyle::MultiLine
		| TextCtrlStyle::ReadOnly
		| TextCtrlStyle::Rich2
		| if word_wrap { TextCtrlStyle::WordWrap } else { TextCtrlStyle::DontWrap };
	let text_ctrl = ReaderCtrl::new(TextCtrl::builder(&panel).with_style(style).build());
	// With a line length set, the column of text stays in the middle as the window changes width.
	let widget = text_ctrl.widget();
	widget.on_size(move |event| {
		event.skip(true);
		if readability::line_length_set() {
			readability::apply_margins(widget);
		}
	});
	let dm_for_enter = Rc::clone(self_rc);
	let frame_for_char = frame;
	activation::bind_activation(text_ctrl.widget(), move |enter| {
		// A picture that is also a link follows the link, as Enter always has; its text is read from the context menu instead.
		if enter {
			let handled = {
				let mut dm = dm_for_enter.lock().unwrap();
				if dm.image_only_page_at_caret().is_some() {
					dm.start_ocr_for_current_page();
					true
				} else if dm.image_file_name_at_caret().is_some() && !dm.link_at_caret() {
					dm.read_picture_at_caret(true);
					true
				} else {
					false
				}
			};
			if handled {
				return;
			}
		}
		// Drop the manager lock before opening the modal dialog, whose handlers may lock it again.
		let dialog = {
			let dm = dm_for_enter.lock().unwrap();
			dm.activate_current_formula()
				.map(|html| {
					// TRANSLATORS: Title of the dialog displaying a formula as MathML
					(t("Formula View"), html)
				})
				.or_else(|| {
					// TRANSLATORS: Title of the dialog showing a table activated in the document
					dm.activate_current_table().map(|html| (t("Table View"), html))
				})
				.map(|(title, html)| (dm.frame, title, html))
		};
		if let Some((frame, title, html)) = dialog {
			super::dialogs::show_web_view_dialog(&frame, &title, &html, false);
		} else {
			let mut dm = dm_for_enter.lock().unwrap();
			dm.activate_current_link();
		}
	});
	let dm_for_char = Rc::clone(self_rc);
	text_ctrl.on_char(move |event| {
		if let WindowEventData::Keyboard(kbd) = event {
			if let Some(action) = shortcut_for_shifted_character(&kbd, &dm_for_char) {
				run_shortcut(action, &dm_for_char, &frame_for_char);
			} else {
				kbd.event.skip(true);
			}
		}
	});
	// The unit of the last key pressed, set on key-down and taken on key-up.
	let pending_move: Rc<Cell<Option<MoveUnit>>> = Rc::new(Cell::new(None));
	let dm_for_key_up = Rc::clone(self_rc);
	let pending_move_for_key_up = Rc::clone(&pending_move);
	text_ctrl.bind_internal(EventType::KEY_UP, move |event| {
		event.skip(true);
		let moved_by = (!event.get_key_code().is_some_and(is_modifier_key)).then(|| pending_move_for_key_up.take());
		if let Ok(mut dm) = dm_for_key_up.try_lock() {
			// Before the status bar reads the position, so it reports the compacted window.
			dm.compact_window_after_user_move();
			dm.update_status_bar();
			dm.save_position_throttled();
			if let Some(moved_by) = moved_by {
				dm.sound_key_move(moved_by);
			}
		}
	});
	#[cfg(target_os = "windows")]
	{
		super::document_manager::bind_link_marking(text_ctrl, self_rc);
		let dm_for_caret = Rc::clone(self_rc);
		let hwnd = text_ctrl.widget().get_handle().addr();
		super::external_caret::watch_caret(text_ctrl, move |moved| {
			super::document_manager::mark_links_soon(text_ctrl);
			if !moved.external {
				return;
			}
			let (before, after) = (moved.before, moved.after);
			if let Ok(dm) = dm_for_caret.try_lock() {
				dm.sound_external_move(hwnd, before, after);
			} else {
				super::app::when_unlocked(move |window| {
					window.document_manager().lock().unwrap().sound_external_move(hwnd, before, after);
				});
			}
		});
	}
	let dm_for_mouse = Rc::clone(self_rc);
	text_ctrl.bind_internal(EventType::LEFT_UP, move |event| {
		event.skip(true);
		if let Ok(mut dm) = dm_for_mouse.try_lock() {
			dm.set_preferred_column(None);
			dm.compact_window_after_user_move();
			dm.update_status_bar();
			dm.save_position_throttled();
			// A click onto a bookmark is deliberate enough for the sound; this compares against the last arrow-key position, which is why jumps keep it current.
			dm.check_bookmark_sounds();
			// The Mac's links are marked in the text view, which follows a click on one itself.
			let (from, to) = text_ctrl.get_selection();
			if cfg!(not(target_os = "macos")) && from == to && dm.link_at_caret() {
				super::app::when_unlocked(|window| window.document_manager().lock().unwrap().activate_current_link());
			}
		}
	});
	let text_ctrl_for_menu = text_ctrl;
	let dm_for_keys = Rc::clone(self_rc);
	let frame_for_keys = frame;
	text_ctrl.on_key_down(move |event| {
		if let WindowEventData::Keyboard(kbd) = &event
			&& let Some(key) = kbd.get_key_code()
		{
			if !is_modifier_key(key) {
				pending_move.set(move_unit_for_key(key, kbd.control_down(), kbd.alt_down()));
			}
			if (key == WXK_F10 && kbd.shift_down()) || key == WXK_WINDOWS_MENU {
				kbd.event.skip(false);
				show_reader_context_menu(text_ctrl_for_menu, &dm_for_keys);
				return;
			}
			// The reading control eats Ctrl+C and Ctrl+A in its window procedure before wx checks accelerators, so raise the menu command here to get the click's announcement (and whole-document copy).
			// `bind_key_source` finds no `ActionId` for a stock command, so the keyboard mark is set here, else the announcement is deferred as for a menu click and read over by the focus chain.
			// macOS handles Copy in `mac_shortcuts` before Cocoa's Edit menu; Select All stays native.
			#[cfg(not(target_os = "macos"))]
			if let Some(stock_id) = stock_edit_command(key, kbd.control_down(), kbd.alt_down(), kbd.shift_down()) {
				kbd.event.skip(false);
				from_keyboard.set(true);
				if !frame_for_keys.process_menu_command(stock_id) {
					from_keyboard.set(false);
				}
				return;
			}
			if let Some(to_end) = document_edge_for_key(key, kbd.control_down(), kbd.shift_down(), kbd.alt_down()) {
				kbd.event.skip(false);
				if let Ok(mut dm) = dm_for_keys.try_lock() {
					dm.set_preferred_column(None);
					dm.jump_to_document_edge(to_end);
				}
				return;
			}
			#[cfg(target_os = "windows")]
			if (key == WXK_DOWN || key == WXK_UP) && !kbd.shift_down() && !kbd.control_down() && !kbd.alt_down() {
				let going_down = key == WXK_DOWN;
				let nav_result = dm_for_keys.try_lock().ok().and_then(|mut dm| {
					let start_of_line = dm.config.lock().unwrap().get_app_bool("line_start_navigation", false);
					let pref_col = dm.preferred_column();
					dm.active_tab_mut()
						.and_then(|tab| navigate_line_by_column(tab, going_down, pref_col, start_of_line))
				});
				if let Some((new_pos, new_col)) = nav_result {
					kbd.event.skip(false);
					text_ctrl_for_menu.set_insertion_point(new_pos);
					text_ctrl_for_menu.show_position(new_pos);
					if let Ok(dm) = dm_for_keys.try_lock() {
						dm.set_preferred_column(Some(new_col));
						dm.update_status_bar();
					}
				} else {
					kbd.event.skip(true);
				}
				return;
			}
			#[cfg(target_os = "macos")]
			if (key == WXK_DOWN || key == WXK_UP) && !kbd.shift_down() && !kbd.control_down() && !kbd.alt_down() {
				let handled = dm_for_keys.try_lock().is_ok_and(|mut dm| {
					let start_of_line = dm.config.lock().unwrap().get_app_bool("line_start_navigation", false);
					if !start_of_line {
						return false;
					}
					let new_pos =
						dm.active_tab_mut().and_then(|tab| navigate_line_by_column(tab, key == WXK_DOWN, None, true));
					if let Some((new_pos, _)) = new_pos {
						macos::set_line_start(text_ctrl_for_menu, new_pos);
						dm.update_status_bar();
						true
					} else {
						false
					}
				});
				if handled {
					kbd.event.skip(false);
					return;
				}
			}
			#[cfg(target_os = "windows")]
			if let Ok(dm) = dm_for_keys.try_lock() {
				dm.set_preferred_column(None);
			}
			let action = {
				if let Ok(dm) = dm_for_keys.try_lock()
					&& let Ok(config) = dm.config.try_lock()
				{
					menu::shortcut_for_key(
						&config,
						key,
						kbd.control_down(),
						kbd.alt_down(),
						kbd.shift_down(),
						kbd.get_raw_key_flags(),
					)
				} else {
					None
				}
			};
			if let Some(act) = action {
				// Selection commands are dispatched here because F10 means "activate the menu bar" to Windows, so Alt+F10 may never reach the accelerator table; a key the accelerator consumed never arrives here, so both cannot run.
				let plain = !kbd.control_down() && !kbd.alt_down();
				if menu::is_keyboard_only(act) || plain || is_selection_command(act) || cfg!(target_os = "linux") {
					kbd.event.skip(false);
					if menu::is_keyboard_only(act) {
						// No menu item means the dispatcher never clears the mark, which would then leak into the next menu click.
						from_keyboard.set(false);
					}
					run_shortcut(act, &dm_for_keys, &frame_for_keys);
					return;
				}
			}
			// After the shortcut table so a reader's own Ctrl+digit binding wins; `switch_to_tab` announces because the lock held here blocks the notebook handler's announcement.
			if let Some(index) = tab_index_for_key(key, kbd.control_down(), kbd.alt_down(), kbd.shift_down()) {
				kbd.event.skip(false);
				if let Ok(mut dm) = dm_for_keys.try_lock() {
					dm.switch_to_tab(index);
				}
				return;
			}
		}
		event.skip(true);
	});
	let text_ctrl_for_right_click = text_ctrl;
	let dm_for_right_click = Rc::clone(self_rc);
	text_ctrl.bind_internal(EventType::RIGHT_UP, move |event| {
		event.skip(false);
		show_reader_context_menu(text_ctrl_for_right_click, &dm_for_right_click);
	});
	// VoiceOver's VO+Shift+M arrives as a context-menu event; left unhandled, wx hands it to
	// NSTextView, which shows Cocoa's stock text menu instead of ours.
	#[cfg(target_os = "macos")]
	{
		let dm_for_voiceover_menu = Rc::clone(self_rc);
		text_ctrl.bind_internal(EventType::CONTEXT_MENU, move |event| {
			event.skip(false);
			show_reader_context_menu(text_ctrl, &dm_for_voiceover_menu);
		});
	}
	text_ctrl
}

const fn is_selection_command(action: ActionId) -> bool {
	matches!(
		action,
		ActionId::SetSelectionStart
			| ActionId::CopyFromSelectionStart
			| ActionId::JumpToSelectionStart
			| ActionId::ExpandSelection
			| ActionId::ReduceSelection
			| ActionId::ReadSelection
	)
}

// Takes the key and modifiers, not a `KeyboardEvent`, so it can be tested outside a running app; Shift and Alt chords are left for the reader's own bindings.
#[cfg(not(target_os = "macos"))]
pub(in crate::ui) const fn stock_edit_command(key: i32, control: bool, alt: bool, shift: bool) -> Option<i32> {
	if !control || alt || shift {
		return None;
	}
	if key == 'C' as i32 {
		Some(menu_ids::COPY)
	} else if key == 'A' as i32 {
		Some(menu_ids::SELECT_ALL)
	} else {
		None
	}
}

fn run_shortcut(action: ActionId, dm: &Rc<Mutex<DocumentManager>>, frame: &Frame) {
	let Ok(dm) = dm.try_lock() else { return };
	if action == ActionId::AnnouncePercent {
		dm.announce_current_percent(true);
	} else {
		drop(dm);
		frame.process_menu_command(menu_ids::action_to_menu_id(action));
	}
}

// Layouts that need Shift for punctuation (`=` is Shift+- on Japanese keyboards) never match on key-down; letters are excluded so Shift+letter never runs the letter's shortcut.
fn shortcut_for_shifted_character(kbd: &KeyboardEvent, dm: &Rc<Mutex<DocumentManager>>) -> Option<ActionId> {
	if !kbd.shift_down() || kbd.control_down() || kbd.alt_down() {
		return None;
	}
	let code = kbd.get_unicode_key().and_then(|code| u32::try_from(code).ok())?;
	let typed = char::from_u32(code).filter(char::is_ascii_punctuation)?;
	let dm = dm.try_lock().ok()?;
	// `try_lock` because a dialog opened with the config locked can deliver this key's character from its modal loop, where waiting would hang.
	let config = dm.config.try_lock().ok()?;
	config.find_shortcut_action(i32::from(typed as u8), false, false, false)
}

const fn move_unit_for_key(key: i32, control: bool, alt: bool) -> Option<MoveUnit> {
	match key {
		WXK_LEFT | WXK_RIGHT if control && !alt => Some(MoveUnit::Word),
		WXK_LEFT | WXK_RIGHT => Some(MoveUnit::Character),
		WXK_UP | WXK_DOWN if alt => None,
		WXK_UP | WXK_DOWN if control => Some(MoveUnit::Paragraph),
		WXK_UP | WXK_DOWN => Some(MoveUnit::Line),
		_ => None,
	}
}

const fn is_modifier_key(key: i32) -> bool {
	key == WXK_CONTROL || key == WXK_RAW_CONTROL || key == WXK_SHIFT || key == WXK_ALT
}

// wx reports Command as `control_down`, so this covers Cmd+Home/End; Cmd+Up/Down too since most Apple keyboards lack Home/End, and bare Home/End there only scroll.
const fn document_edge_for_key(key: i32, control: bool, shift: bool, alt: bool) -> Option<bool> {
	if !control || shift || alt {
		return None;
	}
	match key {
		WXK_HOME => Some(false),
		WXK_END => Some(true),
		#[cfg(target_os = "macos")]
		WXK_UP => Some(false),
		#[cfg(target_os = "macos")]
		WXK_DOWN => Some(true),
		_ => None,
	}
}

// Retries once after a reload at a loaded-window edge that isn't the document's, which would otherwise strand the caret.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn navigate_line_by_column(
	tab: &mut DocumentTab,
	going_down: bool,
	pref_col: Option<i64>,
	start_of_line: bool,
) -> Option<(CtrlPos, i64)> {
	if let Some(result) = try_navigate_line_by_column(tab, going_down, pref_col, start_of_line)? {
		return Some(result);
	}
	let doc_len = tab.session.document_len();
	let has_more = if going_down { tab.window.end() < doc_len.as_pos() } else { tab.window.start() > DocPos::ZERO };
	if !has_more {
		return None;
	}
	let doc_pos = tab.window.to_doc(tab.text_ctrl.get_insertion_point().max(CtrlPos::ZERO));
	reload_window_around(tab, doc_pos, "line navigation");
	let local = tab.window.to_local(doc_pos);
	tab.text_ctrl.set_insertion_point(local);
	try_navigate_line_by_column(tab, going_down, pref_col, start_of_line)?
}

#[cfg(target_os = "macos")]
#[expect(clippy::option_option, reason = "the outer None and the inner None mean different things to the retry above")]
fn try_navigate_line_by_column(
	tab: &DocumentTab,
	going_down: bool,
	_pref_col: Option<i64>,
	_start_of_line: bool,
) -> Option<Option<(CtrlPos, i64)>> {
	macos::try_adjacent_line_start(tab.text_ctrl, going_down)
}

fn show_reader_context_menu(text_ctrl: ReaderCtrl, dm: &Rc<Mutex<DocumentManager>>) {
	text_ctrl.set_focus();
	let (on_image, has_selection) = dm.try_lock().map_or((false, false), |dm| {
		(dm.image_file_name_at_caret().is_some(), dm.active_tab().is_some_and(|tab| tab.selection_range().is_some()))
	});
	let mut builder = Menu::builder();
	if on_image {
		// TRANSLATORS: Right-click context menu item and status text to save the picture under the caret to a file
		builder = builder.append_item(menu_ids::SAVE_IMAGE, &t("Save &image as..."), &t("Save image as"));
		// TRANSLATORS: Right-click context menu item and status text to show the text recognized in the picture under the caret
		builder = builder.append_item(
			menu_ids::READ_IMAGE_TEXT,
			&t("Read &text in picture"),
			&t("Read the text in the picture"),
		);
		builder = builder.append_separator();
	}
	if has_selection {
		// TRANSLATORS: Right-click context menu item and status text to export the selected text as plain text, HTML, or Markdown
		builder = builder.append_item(menu_ids::EXPORT_SELECTION, &t("&Export selection..."), &t("Export selection"));
		builder = builder.append_separator();
	}
	let mut menu = builder
		// TRANSLATORS: Right-click context menu item and status text to bookmark the current position
		.append_item(menu_ids::TOGGLE_BOOKMARK, &t("Create &bookmark"), &t("Create bookmark"))
		// TRANSLATORS: Right-click context menu item and status text to bookmark the current position with an attached note
		.append_item(menu_ids::BOOKMARK_WITH_NOTE, &t("Bookmark with &note"), &t("Create bookmark with note"))
		.append_separator()
		// TRANSLATORS: Right-click context menu item and status text to open the find dialog
		.append_item(menu_ids::FIND, &t("&Find"), &t("Find text"))
		// TRANSLATORS: Right-click context menu item and status text to repeat the last search forward
		.append_item(menu_ids::FIND_NEXT, &t("Find &next"), &t("Find next match"))
		// TRANSLATORS: Right-click context menu item and status text to repeat the last search backward
		.append_item(menu_ids::FIND_PREVIOUS, &t("Find &previous"), &t("Find previous match"))
		.append_separator()
		// TRANSLATORS: Right-click context menu item and status text to jump to a specific page
		.append_item(menu_ids::GO_TO_PAGE, &t("Go to &page"), &t("Go to page"))
		// TRANSLATORS: Right-click context menu item and status text to jump to a specific line
		.append_item(menu_ids::GO_TO_LINE, &t("Go to &line"), &t("Go to line"))
		// TRANSLATORS: Right-click context menu item and status text to jump to a percentage through the document
		.append_item(menu_ids::GO_TO_PERCENT, &t("Go to &percent"), &t("Go to percent"))
		.build();
	text_ctrl.popup_menu(&mut menu, None);
}

#[cfg(test)]
mod move_unit_tests {
	use wxdragon::prelude::*;

	use super::{is_modifier_key, move_unit_for_key};
	use crate::ui::bookmark_sounds::MoveUnit;

	#[test]
	fn arrows_name_the_unit_they_move_by() {
		assert_eq!(move_unit_for_key(WXK_RIGHT, false, false), Some(MoveUnit::Character));
		assert_eq!(move_unit_for_key(WXK_LEFT, true, false), Some(MoveUnit::Word));
		assert_eq!(move_unit_for_key(WXK_DOWN, false, false), Some(MoveUnit::Line));
		assert_eq!(move_unit_for_key(WXK_UP, true, false), Some(MoveUnit::Paragraph));
	}

	#[test]
	fn alt_with_left_or_right_steps_a_character() {
		assert_eq!(move_unit_for_key(WXK_LEFT, false, true), Some(MoveUnit::Character));
		assert_eq!(move_unit_for_key(WXK_RIGHT, true, true), Some(MoveUnit::Character));
	}

	#[test]
	fn other_keys_name_no_unit() {
		assert_eq!(move_unit_for_key(WXK_DOWN, false, true), None, "Alt+Down");
		assert_eq!(move_unit_for_key(WXK_HOME, false, false), None, "Home");
		assert_eq!(move_unit_for_key(WXK_PAGEDOWN, false, false), None, "Page Down");
		assert_eq!(move_unit_for_key('H' as i32, false, false), None, "H");
	}

	#[test]
	fn only_ctrl_shift_and_alt_are_modifier_keys() {
		for key in [WXK_CONTROL, WXK_RAW_CONTROL, WXK_SHIFT, WXK_ALT] {
			assert!(is_modifier_key(key), "{key}");
		}
		for key in [WXK_LEFT, WXK_DOWN, 'C' as i32] {
			assert!(!is_modifier_key(key), "{key}");
		}
	}
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
	use super::stock_edit_command;
	use crate::ui::menu_ids;

	const C: i32 = 'C' as i32;
	const A: i32 = 'A' as i32;

	/// The intercept has to recognise exactly these two chords, or it would take one the reader bound to something else.
	#[test]
	fn only_plain_control_names_a_stock_edit_command() {
		assert_eq!(stock_edit_command(C, true, false, false), Some(menu_ids::COPY), "Ctrl+C copies");
		assert_eq!(stock_edit_command(A, true, false, false), Some(menu_ids::SELECT_ALL), "Ctrl+A selects all");
		assert_eq!(stock_edit_command(C, false, false, false), None, "a bare C types a c");
		assert_eq!(stock_edit_command(C, true, true, false), None, "Ctrl+Alt+C may be the reader's own");
		assert_eq!(stock_edit_command(C, true, false, true), None, "Ctrl+Shift+C may be the reader's own");
	}

	#[test]
	fn only_the_letters_c_and_a_name_a_command() {
		assert_eq!(stock_edit_command('V' as i32, true, false, false), None, "Ctrl+V pastes");
		assert_eq!(stock_edit_command('X' as i32, true, false, false), None, "Ctrl+X cuts");
		assert_eq!(stock_edit_command('S' as i32, true, false, false), None, "Ctrl+S is not ours");
	}
}
