use std::{
	cell::{Cell, RefCell},
	rc::Rc,
	sync::Mutex,
};

use live_region::LiveRegion;
use paperback_core::config::ConfigManager;
use patois::t;
use wxdragon::{prelude::*, timer::Timer};

#[cfg(any(target_os = "windows", target_os = "linux"))]
use super::HotkeyHandle;
use super::{
	DocumentManager, FindDialogState, MainWindow, background, commands, dialogs, find, get_update_channel, help, menu,
	menu_edit, menu_file, menu_go, menu_ids, menu_tools, menu_view, sleep_timer, updater,
};
#[cfg(not(target_os = "macos"))]
use crate::ui::reader_input;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use crate::ui::scribe_conversion;
use crate::{
	problem_report,
	ui::{availability, navigation::announce_for_command},
};

impl MainWindow {
	pub(super) fn bind_menu_events(
		frame: &Frame,
		doc_manager: &Rc<Mutex<DocumentManager>>,
		config: &Rc<Mutex<ConfigManager>>,
		find_dialog: &Rc<Mutex<Option<FindDialogState>>>,
		live_region: LiveRegion,
		from_keyboard: &Rc<Cell<bool>>,
		#[cfg(any(target_os = "windows", target_os = "linux"))] hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>,
	) -> Vec<Rc<Timer<Frame>>> {
		let frame_copy = *frame;
		let dm = Rc::clone(doc_manager);
		let config = Rc::clone(config);
		let find_dialog = Rc::clone(find_dialog);
		let from_keyboard = Rc::clone(from_keyboard);
		#[cfg(any(target_os = "windows", target_os = "linux"))]
		let hotkey_handle_for_options = Rc::clone(hotkey_handle);
		// Kept by the menu handler, which lasts as long as the window, since closing Settings only hides it.
		#[cfg(target_os = "macos")]
		let settings_window = Rc::new(RefCell::new(None));
		let sleep_timer = sleep_timer::SleepTimer::new(frame, doc_manager, &config);
		// Taken before the menu closure captures the SleepTimer: the returned vec is what keeps the wx timer alive.
		let sleep_timer_handle = Rc::clone(sleep_timer.timer());
		let mut timers = background::start_timers(frame, doc_manager);
		timers.push(sleep_timer_handle);
		background::bind_resize(frame, doc_manager);
		let (dm_for_open, config_for_open) = (Rc::clone(&dm), Rc::clone(&config));
		frame.on_menu_opened(move |_| {
			// So a command picked from the menu acts on the word being read, not where the caret waited for VoiceOver.
			if let Ok(mut dm) = dm_for_open.try_lock() {
				dm.catch_caret_up();
			}
			menu_view::sync_page_layout_items(&frame_copy, &dm_for_open, &config_for_open);
			menu_view::sync_braille_code_items(&frame_copy, &dm_for_open, &config_for_open);
			menu_view::sync_encoding_items(&frame_copy, &dm_for_open, &config_for_open);
		});
		frame.on_menu(move |event| {
			let id = event.get_id();
			if menu_view::handle_page_layout(&dm, id)
				|| menu_view::handle_braille_code(&dm, id)
				|| menu_view::handle_encoding(&dm, id)
			{
				return;
			}
			#[cfg(target_os = "macos")]
			if id == menu_ids::CLOSE
				&& settings_window.borrow().as_ref().is_some_and(dialogs::SettingsWindow::close_if_in_front)
			{
				return;
			}
			// Cleared whatever the outcome, so a key that led nowhere can't leave it set for a later menu click.
			let from_keyboard = from_keyboard.replace(false);
			if commands::dispatch(
				id,
				&commands::Ctx { frame: &frame_copy, dm: &dm, config: &config, live_region, from_keyboard },
			) {
				return;
			}
			match id {
				menu_ids::FIND => {
					find::show_find_dialog(&frame_copy, &dm, &config, &find_dialog, live_region);
				}
				menu_ids::FIND_NEXT => {
					find::handle_find_action(&frame_copy, &dm, &config, &find_dialog, live_region, true, from_keyboard);
				}
				menu_ids::FIND_PREVIOUS => {
					find::handle_find_action(
						&frame_copy,
						&dm,
						&config,
						&find_dialog,
						live_region,
						false,
						from_keyboard,
					);
				}
				menu_ids::ANNOUNCE_PERCENT => {
					if let Ok(dm_ref) = dm.try_lock() {
						dm_ref.announce_current_percent(from_keyboard);
					}
				}
				menu_ids::GO_TO_LINE => {
					menu_go::handle_go_to_line(&frame_copy, &dm, &config, live_region);
				}
				menu_ids::GO_TO_PAGE => {
					menu_go::handle_go_to_page(&frame_copy, &dm, &config, live_region, from_keyboard);
				}
				menu_ids::GO_TO_PERCENT => {
					menu_go::handle_go_to_percent(&frame_copy, &dm, &config, live_region);
				}
				menu_ids::TOGGLE_WORD_WRAP => {
					let new_state = {
						let mut cfg = config.lock().unwrap();
						let v = !cfg.get_app_bool("word_wrap", false);
						cfg.set_app_bool("word_wrap", v);
						cfg.flush();
						v
					};
					{
						let dm_for_wrap = Rc::clone(&dm);
						let mut dm_ref = dm.lock().unwrap();
						dm_ref.apply_word_wrap(&dm_for_wrap, new_state);
					}
					if let Some(menu_bar) = frame_copy.get_menu_bar() {
						menu_bar.check_item(menu_ids::TOGGLE_WORD_WRAP, new_state);
					}
					// TRANSLATORS: Announced when toggling word wrap; the message reflects the new state
					let msg = if new_state { t("Word wrap on.") } else { t("Word wrap off.") };
					announce_for_command(live_region, from_keyboard, msg);
					dm.lock().unwrap().restore_focus();
				}
				menu_ids::TOGGLE_FULL_SCREEN => {
					let new_state = !frame_copy.is_full_screen();
					frame_copy.show_full_screen(new_state);
					if let Some(menu_bar) = frame_copy.get_menu_bar() {
						menu_bar.check_item(menu_ids::TOGGLE_FULL_SCREEN, new_state);
					}
					// TRANSLATORS: Announced when toggling full screen mode; the message reflects the new state
					let msg = if new_state { t("Full screen on.") } else { t("Full screen off.") };
					announce_for_command(live_region, from_keyboard, msg);
				}
				menu_ids::EXPORT_TO_PLAIN_TEXT => {
					menu_file::handle_export_to_plain_text(&frame_copy, &dm);
				}
				menu_ids::EXPORT_TO_HTML => {
					menu_file::handle_export_to_html(&frame_copy, &dm);
				}
				menu_ids::EXPORT_TO_MARKDOWN => {
					menu_file::handle_export_to_markdown(&frame_copy, &dm);
				}
				menu_ids::EXPORT_TO_BRAILLE => {
					menu_file::handle_export_to_braille(&frame_copy, &dm, &config);
				}
				menu_ids::EXPORT_TO_EBRAILLE => {
					menu_file::handle_export_to_ebraille(&frame_copy, &dm, &config);
				}
				menu_ids::EXPORT_SELECTION => {
					menu_file::handle_export_selection(&frame_copy, &dm);
				}
				menu_ids::SAVE_IMAGE => {
					menu_file::handle_save_image(&frame_copy, &dm);
				}
				menu_ids::READ_IMAGE_TEXT => {
					dm.lock().unwrap().read_picture_at_caret(from_keyboard);
				}
				menu_ids::EXPORT_DOCUMENT_DATA => {
					menu_file::handle_export_document_data(&frame_copy, &dm, &config);
				}
				menu_ids::EXPORT_NOTES_AND_BOOKMARKS => {
					menu_file::handle_export_notes_and_bookmarks(&frame_copy, &dm, &config);
				}
				menu_ids::IMPORT_DOCUMENT_DATA => {
					menu_file::handle_import_document_data(&frame_copy, &dm, &config);
				}
				#[cfg(any(target_os = "windows", target_os = "macos"))]
				menu_ids::CONVERT_WITH_SCRIBE => {
					scribe_conversion::convert_with_scribe(&frame_copy, &dm, live_region);
				}
				#[cfg(any(target_os = "windows", target_os = "macos"))]
				menu_ids::MY_SCRIBE_DOCUMENTS => {
					scribe_conversion::my_documents(&frame_copy, &dm, live_region);
				}
				menu_ids::WORD_COUNT => {
					menu_tools::handle_word_count(&frame_copy, &dm, &config);
				}
				menu_ids::DOCUMENT_INFO => {
					menu_tools::handle_document_info(&frame_copy, &dm);
				}
				menu_ids::TABLE_OF_CONTENTS => {
					menu_go::handle_table_of_contents(&frame_copy, &dm, &config, live_region, from_keyboard);
				}
				menu_ids::ELEMENTS_LIST => {
					menu_go::handle_elements_list(&frame_copy, &dm, &config, live_region);
				}
				menu_ids::OPEN_IN_WEB_VIEW => {
					menu_view::handle_open_in_web_view(&frame_copy, &dm);
				}
				menu_ids::REVEAL_FILE_IN_FOLDER => {
					help::handle_reveal_file_in_folder(&frame_copy, &dm);
				}
				menu_ids::VIEW_SOURCE => {
					menu_view::handle_view_source(&frame_copy, &dm);
				}
				menu_ids::OPTIONS | menu_ids::PREFERENCES => {
					menu_tools::handle_options(
						&frame_copy,
						&dm,
						&config,
						#[cfg(any(target_os = "windows", target_os = "linux"))]
						&hotkey_handle_for_options,
						#[cfg(target_os = "macos")]
						&settings_window,
					);
				}
				menu_ids::CUSTOMIZE_SHORTCUTS => {
					menu_tools::handle_customize_shortcuts(
						&frame_copy,
						&dm,
						&config,
						#[cfg(any(target_os = "windows", target_os = "linux"))]
						&hotkey_handle_for_options,
					);
				}
				menu_ids::SLEEP_TIMER => {
					sleep_timer.toggle(&frame_copy, &dm, &config, live_region, from_keyboard);
				}
				menu_ids::BATCH_OCR => {
					menu_tools::handle_batch_ocr(&frame_copy, &dm, live_region, from_keyboard);
				}
				menu_ids::RECOGNIZE_CURRENT_PAGE => {
					dm.lock().unwrap().recognize_current_page(from_keyboard);
				}
				menu_ids::ABOUT => {
					dialogs::show_about_dialog(&frame_copy);
				}
				menu_ids::VIEW_HELP_BROWSER => {
					help::handle_view_help_browser(&frame_copy);
				}
				menu_ids::VIEW_HELP_PAPERBACK => {
					help::handle_view_help_paperback(&frame_copy, &dm, &config);
				}
				menu_ids::CHECK_FOR_UPDATES => {
					let channel = get_update_channel(&config.lock().unwrap());
					updater::run_update_check(&frame_copy, false, channel);
				}
				menu_ids::DONATE => {
					help::handle_donate(&frame_copy);
				}
				menu_ids::REPORT_PROBLEM => problem_report::show(&frame_copy),
				menu_ids::COPY => {
					// Other macOS controls keep Cocoa's responder-chain copy; only the reader needs our handling and announcement.
					#[cfg(target_os = "macos")]
					if !dm.lock().unwrap().active_tab().is_some_and(|tab| tab.text_ctrl.has_focus()) {
						event.skip(true);
						return;
					}
					event.skip(false);
					menu_edit::handle_copy(&dm, live_region, from_keyboard);
				}
				#[cfg(not(target_os = "macos"))]
				menu_ids::SELECT_ALL => {
					menu_edit::handle_select_all(&dm, live_region, from_keyboard);
				}
				_ => {
					menu_file::handle_fallback(id, &frame_copy, &dm, &config, live_region, from_keyboard);
				}
			}
		});
		timers
	}
}

/// Accelerators turn a shortcut into a menu command before the text control sees it, so the mark is set on `CHAR_HOOK`, the last point the key is still a key.
/// On macOS `mac_shortcuts` sets the mark itself for menu shortcuts; this hook covers keys left to wxWidgets.
/// On Windows Ctrl/Alt punctuation chords have no accelerator (see `menu::is_punctuation_chord`), so this hook runs them; plain punctuation stays with the book so typing elsewhere is never a shortcut.
/// It is also where a shortcut for a command that can't run is answered: a disabled item takes its accelerator with it, so nothing downstream would ever hear the key (see `availability`).
pub(super) fn bind_key_source(
	frame: &Frame,
	config: &Rc<Mutex<ConfigManager>>,
	doc_manager: &Rc<Mutex<DocumentManager>>,
	live_region: LiveRegion,
	from_keyboard: Rc<Cell<bool>>,
) {
	let config = Rc::clone(config);
	let dm = Rc::clone(doc_manager);
	#[cfg(target_os = "windows")]
	let frame_for_hook = *frame;
	frame.bind_internal(EventType::CHAR_HOOK, move |event| {
		let Some(key) = event.get_key_code() else { return };
		let Ok(cfg) = config.try_lock() else { return };
		let action = menu::shortcut_for_key(
			&cfg,
			key,
			event.control_down(),
			event.alt_down(),
			event.shift_down(),
			event.get_raw_key_flags(),
		);
		#[cfg(target_os = "windows")]
		let punctuation =
			action.and_then(|action| cfg.get_shortcut_chord(action)).is_some_and(menu::is_punctuation_chord);
		drop(cfg);
		// Ahead of the mark below: nothing follows to read it, and it would be left for the next menu click.
		let command = action.map(menu_ids::action_to_menu_id);
		#[cfg(not(target_os = "macos"))]
		let command = command.or_else(|| {
			reader_input::stock_edit_command(key, event.control_down(), event.alt_down(), event.shift_down())
		});
		let missing = match command {
			Some(id) => availability::unavailable(id, &dm),
			None if availability::is_document_key(key, event.control_down(), event.alt_down(), event.shift_down()) => {
				availability::missing_document(&dm)
			}
			None => None,
		};
		// A key typed into a field is the reader's own; the lookup is only paid for by a key that would be announced.
		if let Some(missing) = missing
			&& !availability::is_typing_in(event.get_event_object())
		{
			availability::announce(missing, live_region);
			event.skip(false);
			return;
		}
		if action.is_some() {
			from_keyboard.set(true);
		}
		// Otherwise deliberately never skipped: the accelerator still has to run, since it is what delivers the command the mark will be read by.
		#[cfg(target_os = "windows")]
		if let Some(action) = action
			&& (event.control_down() || event.alt_down())
			&& !menu::is_keyboard_only(action)
			&& punctuation
		{
			event.skip(false);
			if !frame_for_hook.process_menu_command(menu_ids::action_to_menu_id(action)) {
				from_keyboard.set(false);
			}
		}
	});
}
