use std::{
	cell::{Cell, RefCell},
	rc::Rc,
	sync::Mutex,
};

use paperback_core::{config::ConfigManager, document::DocumentStats};
use patois::t;
use wxdragon::prelude::*;

use super::{DocumentManager, dialogs, menu, update_title_from_manager};
#[cfg(any(target_os = "windows", target_os = "linux"))]
use super::{HotkeyHandle, re_register_hotkey};
#[cfg(target_os = "macos")]
use crate::ui::once;
use crate::{
	translation_manager::TranslationManager,
	ui::{availability, navigation::announce_for_command, readability, text_render},
};

pub(super) fn handle_word_count(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>, config: &Rc<Mutex<ConfigManager>>) {
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	let selection = tab.selected_text();
	let is_selection = !selection.trim().is_empty();
	let word_count =
		if is_selection { DocumentStats::from_text(&selection).word_count } else { tab.session.stats().word_count };
	let audio_only = (!is_selection
		&& tab.session.handle().document().audio_only
		&& tab.session.audio().is_some_and(|timeline| !timeline.is_empty()))
	.then(|| {
		let stats = tab.session.stats();
		dialogs::AudioOnlySummary {
			file_count: stats.audio_file_count,
			total_duration_ms: stats.audio_total_duration_ms,
		}
	});
	drop(dm_ref);
	let wpm = config.lock().unwrap().get_app_int("reading_speed_wpm", 150);
	dialogs::show_word_count_dialog(frame, word_count, wpm, is_selection, audio_only);
}

pub(super) fn handle_document_info(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	let (path, title, author, stats) =
		(tab.file_path.clone(), tab.session.title(), tab.session.author(), tab.session.stats().clone());
	drop(dm_ref);
	dialogs::show_document_info_dialog(frame, &path, &title, &author, &stats);
}

/// One item both starts and stops a batch, so nothing needs enabling or disabling as a job starts and ends.
pub(super) fn handle_batch_ocr(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	live_region_label: StaticText,
	from_keyboard: bool,
) {
	let (max_page, running) = {
		let dm_ref = dm.lock().unwrap();
		let Some(tab) = dm_ref.active_tab() else {
			announce_for_command(live_region_label, from_keyboard, availability::no_document());
			return;
		};
		(i32::try_from(tab.session.page_count()).unwrap_or(i32::MAX), dm_ref.batch_ocr_running())
	};
	if running {
		if wx_utils::confirm(
			frame,
			// TRANSLATORS: Confirmation asked when Batch OCR is chosen while a batch is already running
			t("Batch OCR is running. Stop it?"),
			// TRANSLATORS: Title of the Batch OCR dialog
			&t("Batch OCR"),
		) {
			dm.lock().unwrap().cancel_ocr(false);
		}
		return;
	}
	if let Some(range) = dialogs::show_batch_ocr_dialog(frame, max_page) {
		dm.lock().unwrap().start_batch_ocr(range.start, range.end, range.include_text_pages);
	}
}

/// Shows the Settings window, which stays open and applies each change as it's made, or brings it to the front. `window` keeps it while the app runs.
#[cfg(target_os = "macos")]
pub(super) fn handle_options(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	window: &Rc<RefCell<Option<dialogs::SettingsWindow>>>,
) {
	if window.borrow().is_none() {
		let settings = live_settings(*frame, dm, config, window, &Rc::default());
		*window.borrow_mut() = Some(settings);
	}
	if let Some(settings) = window.borrow().as_ref() {
		settings.show(frame);
	}
}

/// `paused_reading` is whether the sample paused reading, to carry on as Settings closes.
#[cfg(target_os = "macos")]
fn live_settings(
	frame: Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	window: &Rc<RefCell<Option<dialogs::SettingsWindow>>>,
	paused_reading: &Rc<Cell<bool>>,
) -> dialogs::SettingsWindow {
	let (sample_dm, sample_config, sample_paused) = (Rc::clone(dm), Rc::clone(config), Rc::clone(paused_reading));
	let play_sample: dialogs::PlaySample =
		Rc::new(move |engine: &str, voice: Option<String>, rate: i32, pitch: i32| {
			let configured_engine = sample_config.lock().unwrap().get_app_string("tts_engine", "");
			let mut dm = sample_dm.lock().unwrap();
			// Reading pauses the first time the sample plays, so the sample isn't spoken over the book, and carries on once Settings closes.
			if !sample_paused.get() {
				sample_paused.set(dm.pause_read_aloud());
			}
			dm.play_speech_sample(&configured_engine, engine, voice, rate, pitch);
		});
	let (load_dm, load_config) = (Rc::clone(dm), Rc::clone(config));
	// Something up the stack, such as a dialog shown from a menu, can hold either lock as Settings comes to the front, and then the settings aren't shown again.
	let load: Rc<dyn Fn() -> Option<(dialogs::OptionsDialogResult, bool)>> = Rc::new(move || {
		let book = active_book(&*load_dm.try_lock().ok()?);
		let config = load_config.try_lock().ok()?;
		let settings = dialogs::OptionsDialogResult::load(&config, book.as_deref());
		Some((settings, book.is_some()))
	});
	let (apply_dm, apply_config, apply_paused) = (Rc::clone(dm), Rc::clone(config), Rc::clone(paused_reading));
	let rebuild_window = Rc::downgrade(window);
	let apply = Rc::new(move |options: &dialogs::OptionsDialogResult| {
		let book = active_book(&apply_dm.lock().unwrap());
		let applied = apply_settings(&frame, &apply_dm, &apply_config, book.as_deref(), options);
		if applied.engine_changed {
			apply_paused.set(false);
		}
		// Settings is built again in the new language, once the change that called this is over.
		if applied.language_changed {
			let (dm, config, window, paused) =
				(Rc::clone(&apply_dm), Rc::clone(&apply_config), rebuild_window.clone(), Rc::clone(&apply_paused));
			once::after(&frame, 0, move || {
				let Some(window) = window.upgrade() else { return };
				let old = window.borrow_mut().take();
				if let Some(old) = old {
					old.dismiss();
				}
				let settings = live_settings(frame, &dm, &config, &window, &paused);
				settings.show(&frame);
				*window.borrow_mut() = Some(settings);
			});
		}
	});
	let (closed_dm, closed_paused) = (Rc::clone(dm), Rc::clone(paused_reading));
	let closed = Rc::new(move || {
		let mut dm = closed_dm.lock().unwrap();
		dm.stop_speech_sample();
		if closed_paused.replace(false) {
			dm.resume_read_aloud();
		}
	});
	dialogs::SettingsWindow::new(dialogs::LiveContext { frame, load, apply, play_sample, closed })
}

/// The path of the open document, which can keep a voice of its own.
fn active_book(dm: &DocumentManager) -> Option<String> {
	dm.active_tab().map(|tab| tab.file_path.to_string_lossy().into_owned())
}

#[cfg(not(target_os = "macos"))]
pub(super) fn handle_options(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	#[cfg(any(target_os = "windows", target_os = "linux"))] hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>,
) {
	let book = active_book(&dm.lock().unwrap());
	let configured_engine = config.lock().unwrap().get_app_string("tts_engine", "");
	// Reading pauses the first time the sample plays, so the sample isn't spoken over the book, and carries on once Settings closes.
	let paused_reading = Rc::new(Cell::new(false));
	let (sample_dm, sample_paused) = (Rc::clone(dm), Rc::clone(&paused_reading));
	let play_sample: dialogs::PlaySample =
		Rc::new(move |engine: &str, voice: Option<String>, rate: i32, pitch: i32| {
			let mut dm = sample_dm.lock().unwrap();
			if !sample_paused.get() {
				sample_paused.set(dm.pause_read_aloud());
			}
			dm.play_speech_sample(&configured_engine, engine, voice, rate, pitch);
		});
	let context = dialogs::OptionsContext { book: book.clone(), play_sample };
	let initial = dialogs::OptionsDialogResult::load(&config.lock().unwrap(), book.as_deref());
	// Shown unlocked, since a held lock stops read aloud, media keys and the update quitting while it's open.
	let options = dialogs::show_options_dialog(frame, &initial, context);
	dm.lock().unwrap().stop_speech_sample();
	let Some(options) = options else {
		if paused_reading.get() {
			dm.lock().unwrap().resume_read_aloud();
		}
		return;
	};
	// A different engine stops reading, so there's nothing left to carry on.
	let applied = apply_settings(
		frame,
		dm,
		config,
		book.as_deref(),
		&options,
		#[cfg(any(target_os = "windows", target_os = "linux"))]
		hotkey_handle,
	);
	if paused_reading.get() && !applied.engine_changed {
		dm.lock().unwrap().resume_read_aloud();
	}
}

/// What applying settings changed that the caller acts on.
struct Applied {
	/// A different speech engine stops reading.
	engine_changed: bool,
	#[cfg_attr(
		not(target_os = "macos"),
		expect(dead_code, reason = "only the Mac's Settings, built in the language, acts on it")
	)]
	language_changed: bool,
}

/// Saves `options` and applies whatever differs from the config to the open documents, the speech engine and the menus.
fn apply_settings(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	book: Option<&str>,
	options: &dialogs::OptionsDialogResult,
	#[cfg(any(target_os = "windows", target_os = "linux"))] hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>,
) -> Applied {
	let current_language = TranslationManager::instance().lock().unwrap().current_language();
	let old = dialogs::OptionsDialogResult::load(&config.lock().unwrap(), book);
	let mut cfg = config.lock().unwrap();
	options.save(&mut cfg, book);
	logkeeper::set_level(options.advanced.log_level);
	cfg.flush();
	tracing::info!("settings saved");
	#[cfg(any(target_os = "windows", target_os = "linux"))]
	re_register_hotkey(hotkey_handle, options.general.hotkey.as_ref());
	drop(cfg);
	let (was, look) = (&old.appearance, &options.appearance);
	let font_changed = was.readability_font != look.readability_font;
	let bg_color_changed = was.bg_color != look.bg_color;
	// A new font is set by refilling the text, since setting it on the control as it stands gives every character the plain font, and
	// headings, bold, and links lose their formatting.
	// A new background is set by refilling too: a picture's hidden placeholder is drawn in the background's colour, and whether a line drawing is drawn light depends on it.
	// Link marks are put on as the text is filled in, so turning them on or off refills it too.
	let link_marks_changed = old.documents.mark_links != options.documents.mark_links;
	let needs_rebuild = was.word_wrap != look.word_wrap || font_changed || bg_color_changed || link_marks_changed;
	readability::set_line_length(look.line_length, look.word_wrap);
	text_render::set_link_marking(options.documents.mark_links);
	if needs_rebuild {
		let dm_for_wrap = Rc::clone(dm);
		let mut dm_ref = dm.lock().unwrap();
		dm_ref.apply_word_wrap(&dm_for_wrap, look.word_wrap);
		dm_ref.restore_focus();
	} else {
		let dm_ref = dm.lock().unwrap();
		if was.line_length != look.line_length {
			dm_ref.apply_margins();
		}
		if was.line_spacing != look.line_spacing {
			dm_ref.apply_line_spacing(look.line_spacing);
		}
		if was.text_alignment != look.text_alignment {
			dm_ref.apply_text_alignment(look.text_alignment);
		}
		if was.letter_spacing != look.letter_spacing {
			dm_ref.apply_letter_spacing(look.letter_spacing);
		}
		if was.paragraph_spacing != look.paragraph_spacing {
			dm_ref.apply_paragraph_spacing(look.paragraph_spacing);
		}
	}
	if old.documents.reads_differently(&options.documents) {
		dm.lock().unwrap().apply_parse_settings();
	}
	// Empty is the system's language, which is the one in use: the Mac's Settings saves each page over the config, which can hold it.
	let language_changed = !options.general.language.is_empty() && current_language != options.general.language;
	if language_changed || old.reading.compact_go_menu != options.reading.compact_go_menu {
		if language_changed {
			let _ = TranslationManager::instance().lock().unwrap().set_language(&options.general.language);
		}
		let dm_ref = dm.lock().unwrap();
		update_title_from_manager(frame, &dm_ref);
	}
	// After the language, which formulas in words follow. Those being read again are included, as reading can fail or turn out not to be needed.
	if language_changed || old.documents != options.documents {
		dm.lock().unwrap().apply_display_settings();
	}
	let mut engine_changed = false;
	if let (Some(was), Some(now)) = (&old.audio.speech, &options.audio.speech)
		&& was != now
	{
		let mut dm_ref = dm.lock().unwrap();
		if was.engine == now.engine {
			dm_ref.restart_read_aloud();
		} else {
			dm_ref.set_speech_engine(&now.engine);
			engine_changed = true;
		}
	}
	// Only for what the menus show, since on macOS this runs at each change, and building the menu bar again each time would be wasted.
	let menus_changed = language_changed
		|| old.reading.compact_go_menu != options.reading.compact_go_menu
		|| old.general.shortcuts != options.general.shortcuts
		|| old.general.recent_documents_to_show != options.general.recent_documents_to_show
		|| old.appearance.word_wrap != options.appearance.word_wrap;
	if menus_changed {
		let menu_bar = menu::create_menu_bar(&config.lock().unwrap());
		frame.set_menu_bar(menu_bar);
		let dm_ref = dm.lock().unwrap();
		let has_docs = dm_ref.tab_count() > 0;
		let has_reopen = dm_ref.has_recently_closed();
		drop(dm_ref);
		menu::update_menu_item_states(frame, has_docs);
		menu::update_reopen_state(frame, has_reopen);
	}
	Applied { engine_changed, language_changed }
}

pub(super) fn handle_customize_shortcuts(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	#[cfg(any(target_os = "windows", target_os = "linux"))] hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>,
) {
	let initial = {
		let cfg = config.lock().unwrap();
		dialogs::Keymap { shortcuts: cfg.get_shortcuts(), window_hotkey: cfg.get_hotkey() }
	};
	if let Some(updated) = dialogs::prompt_for_shortcuts(frame, &initial) {
		{
			let mut cfg = config.lock().unwrap();
			cfg.set_shortcuts(&updated.shortcuts);
			cfg.set_hotkey(updated.window_hotkey.as_ref());
			cfg.flush();
		}
		#[cfg(any(target_os = "windows", target_os = "linux"))]
		if updated.window_hotkey != initial.window_hotkey {
			re_register_hotkey(hotkey_handle, updated.window_hotkey.as_ref());
		}
		let menu_bar = menu::create_menu_bar(&config.lock().unwrap());
		frame.set_menu_bar(menu_bar);
		let dm_ref = dm.lock().unwrap();
		let has_docs = dm_ref.tab_count() > 0;
		let has_reopen = dm_ref.has_recently_closed();
		drop(dm_ref);
		menu::update_menu_item_states(frame, has_docs);
		menu::update_reopen_state(frame, has_reopen);
	}
}
