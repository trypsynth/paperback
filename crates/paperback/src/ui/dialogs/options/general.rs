//! The General tab: how the app starts and behaves.
use std::{cell::RefCell, rc::Rc};

use paperback_core::config::{ConfigManager, KeyChord, ShortcutsConfig};
use patois::{nt, t, wx, wx::populate_language_choice};
use wxdragon::prelude::*;

use super::{super::link_spin_label, Changed, OPTION_PADDING, labeled_row};
use crate::{
	config_ext::{UPDATE_WAITS, get_update_wait, set_update_wait},
	translation_manager::TranslationManager,
	ui::dialogs::{Keymap, prompt_for_shortcuts},
};

const MAX_RECENT_DOCUMENTS: i32 = 100;

#[derive(Clone, Debug)]
pub struct GeneralSettings {
	pub restore_previous_documents: bool,
	pub auto_reload_documents: bool,
	pub recent_documents_to_show: i32,
	pub start_maximized: bool,
	pub minimize_to_tray: bool,
	pub check_for_updates_on_startup: bool,
	/// One of [`UPDATE_WAITS`].
	pub update_wait: i32,
	/// A language code, or empty for the system's language.
	pub language: String,
	pub hotkey: Option<KeyChord>,
	pub shortcuts: ShortcutsConfig,
}

impl GeneralSettings {
	pub fn load(config: &ConfigManager) -> Self {
		Self {
			restore_previous_documents: config.get_app_bool("restore_previous_documents", true),
			auto_reload_documents: config.get_app_bool("auto_reload_documents", true),
			recent_documents_to_show: config.get_app_int("recent_documents_to_show", 25).clamp(0, MAX_RECENT_DOCUMENTS),
			start_maximized: config.get_app_bool("start_maximized", false),
			minimize_to_tray: config.get_app_bool("minimize_to_tray", false),
			check_for_updates_on_startup: config.get_app_bool("check_for_updates_on_startup", true),
			update_wait: get_update_wait(config),
			language: config.get_app_string("language", ""),
			hotkey: config.get_hotkey(),
			shortcuts: config.get_shortcuts(),
		}
	}

	pub fn save(&self, config: &mut ConfigManager) {
		config.set_app_bool("restore_previous_documents", self.restore_previous_documents);
		config.set_app_bool("auto_reload_documents", self.auto_reload_documents);
		config.set_app_int("recent_documents_to_show", self.recent_documents_to_show);
		config.set_app_bool("start_maximized", self.start_maximized);
		config.set_app_bool("minimize_to_tray", self.minimize_to_tray);
		config.set_app_bool("check_for_updates_on_startup", self.check_for_updates_on_startup);
		set_update_wait(config, self.update_wait);
		config.set_app_string("language", &self.language);
		config.set_hotkey(self.hotkey.as_ref());
		config.set_shortcuts(&self.shortcuts);
	}
}

pub(super) struct GeneralTab {
	restore_docs: CheckBox,
	auto_reload: CheckBox,
	recent_docs: SpinCtrl,
	start_maximized: CheckBox,
	minimize_to_tray: CheckBox,
	check_for_updates: CheckBox,
	update_wait: Choice,
	language: Choice,
	language_codes: Vec<String>,
	/// The language shown at first.
	current_language: RefCell<String>,
	/// The setting, empty for the system's language until the reader chooses another than the one shown.
	language_setting: RefCell<String>,
	hotkey: Rc<RefCell<Option<KeyChord>>>,
	shortcuts: Rc<RefCell<ShortcutsConfig>>,
}

impl GeneralTab {
	pub(super) fn new(panel: Panel, padding: i32, changed: &Changed) -> Self {
		let restore_docs =
			// TRANSLATORS: Option to restore documents that were open when the app was last closed
			CheckBox::builder(&panel).with_label(&t("&Restore previously opened documents on startup")).build();
		let auto_reload =
			// TRANSLATORS: Option to automatically reload an open document when its file changes on disk
			CheckBox::builder(&panel).with_label(&t("&Automatically reload changed documents")).build();
		let recent_docs_label =
			// TRANSLATORS: Label for the number of recently opened documents to keep in history
			StaticText::builder(&panel).with_label(&t("Number of &recent documents to show:")).build();
		let recent_docs = SpinCtrl::builder(&panel).with_range(0, MAX_RECENT_DOCUMENTS).build();
		link_spin_label(recent_docs, recent_docs_label);
		// TRANSLATORS: Option to start the app maximized
		let start_maximized = CheckBox::builder(&panel).with_label(&t("&Start maximized")).build();
		// TRANSLATORS: Option to minimize the app window to the system tray instead of the taskbar
		let minimize_to_tray = CheckBox::builder(&panel).with_label(&t("&Minimize to system tray")).build();
		let check_for_updates =
			// TRANSLATORS: Option to check for app updates automatically on startup
			CheckBox::builder(&panel).with_label(&t("Check for &updates on startup")).build();
		// TRANSLATORS: Label for the dropdown choosing how long Paperback waits, after someone says no to an update, before it offers one again at startup
		let update_wait_label_text = t("Update remi&nder:");
		let update_wait_label = StaticText::builder(&panel).with_label(&update_wait_label_text).build();
		let update_wait = Choice::builder(&panel).build();
		for hours in UPDATE_WAITS {
			update_wait.append(&update_wait_name(hours));
		}
		// TRANSLATORS: Label for the language selection dropdown
		let language_label_text = t("&Language:");
		let language_label = StaticText::builder(&panel).with_label(&language_label_text).build();
		let language = Choice::builder(&panel).build();
		let languages = TranslationManager::instance().lock().unwrap().available_languages();
		let language_codes = populate_language_choice(&language, &languages);
		// TRANSLATORS: Button label to open the Keyboard Shortcuts customization dialog
		let shortcuts_button = Button::builder(&panel).with_label(&t("Customize &Keyboard Shortcuts...")).build();
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add(&restore_docs, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&auto_reload, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(recent_docs_label, &recent_docs, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&start_maximized, 0, SizerFlag::All, OPTION_PADDING);
		#[cfg(target_os = "windows")]
		sizer.add(&minimize_to_tray, 0, SizerFlag::All, OPTION_PADDING);
		#[cfg(not(target_os = "windows"))]
		minimize_to_tray.show(false);
		sizer.add(&check_for_updates, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(update_wait_label, &update_wait, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(language_label, &language, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&shortcuts_button, 0, SizerFlag::All, OPTION_PADDING);
		panel.set_sizer(sizer, true);
		for check in [restore_docs, auto_reload, start_maximized, minimize_to_tray, check_for_updates] {
			changed.check_box(check);
		}
		changed.spin(recent_docs);
		changed.choice(update_wait);
		changed.choice(language);
		let hotkey = Rc::new(RefCell::new(None));
		let shortcuts = Rc::new(RefCell::new(ShortcutsConfig::default()));
		let (hotkey_state, shortcuts_state, changed) = (Rc::clone(&hotkey), Rc::clone(&shortcuts), changed.clone());
		shortcuts_button.on_click(move |_| {
			let initial =
				Keymap { shortcuts: shortcuts_state.borrow().clone(), window_hotkey: hotkey_state.borrow().clone() };
			if let Some(updated) = prompt_for_shortcuts(&panel, &initial) {
				*shortcuts_state.borrow_mut() = updated.shortcuts;
				*hotkey_state.borrow_mut() = updated.window_hotkey;
				changed.now();
			}
		});
		Self {
			restore_docs,
			auto_reload,
			recent_docs,
			start_maximized,
			minimize_to_tray,
			check_for_updates,
			update_wait,
			language,
			language_codes,
			current_language: RefCell::default(),
			language_setting: RefCell::default(),
			hotkey,
			shortcuts,
		}
	}

	pub(super) fn show(&self, settings: &GeneralSettings) {
		self.restore_docs.set_value(settings.restore_previous_documents);
		self.auto_reload.set_value(settings.auto_reload_documents);
		self.recent_docs.set_value(settings.recent_documents_to_show);
		self.start_maximized.set_value(settings.start_maximized);
		self.minimize_to_tray.set_value(settings.minimize_to_tray);
		self.check_for_updates.set_value(settings.check_for_updates_on_startup);
		let wait_index = UPDATE_WAITS.iter().position(|hours| *hours == settings.update_wait).unwrap_or_default();
		self.update_wait.set_selection(u32::try_from(wait_index).unwrap_or_default());
		let current_language = if settings.language.is_empty() {
			TranslationManager::instance().lock().unwrap().current_language()
		} else {
			settings.language.clone()
		};
		if let Some(index) = self.language_codes.iter().position(|code| code == &current_language) {
			self.language.set_selection(u32::try_from(index).unwrap_or(0));
		}
		*self.current_language.borrow_mut() = current_language;
		self.language_setting.borrow_mut().clone_from(&settings.language);
		self.hotkey.borrow_mut().clone_from(&settings.hotkey);
		self.shortcuts.borrow_mut().clone_from(&settings.shortcuts);
	}

	pub(super) fn values(&self) -> GeneralSettings {
		let mut language = self.language_setting.borrow_mut();
		if let Some(chosen) = wx::resolve_language_choice(&self.language, &self.language_codes) {
			*language = language_setting(&language, &self.current_language.borrow(), chosen);
		}
		GeneralSettings {
			restore_previous_documents: self.restore_docs.is_checked(),
			auto_reload_documents: self.auto_reload.is_checked(),
			recent_documents_to_show: self.recent_docs.value(),
			start_maximized: self.start_maximized.is_checked(),
			minimize_to_tray: self.minimize_to_tray.is_checked(),
			check_for_updates_on_startup: self.check_for_updates.is_checked(),
			update_wait: self
				.update_wait
				.get_selection()
				.and_then(|index| UPDATE_WAITS.get(index as usize).copied())
				.unwrap_or_default(),
			language: language.clone(),
			hotkey: self.hotkey.borrow().clone(),
			shortcuts: self.shortcuts.borrow().clone(),
		}
	}
}

/// What to save for the language `chosen`, when the setting was `saved` and `shown` stood for that.
fn language_setting(saved: &str, shown: &str, chosen: String) -> String {
	if saved.is_empty() && chosen == shown { String::new() } else { chosen }
}

fn update_wait_name(hours: i32) -> String {
	match hours {
		// TRANSLATORS: Choice in the dropdown "Update reminder:"
		0 => t("Next time Paperback starts"),
		// TRANSLATORS: Choice in the dropdown "Update reminder:"
		24 => t("After 1 day"),
		hours => {
			// TRANSLATORS: Choice in the dropdown "Update reminder:"; %d is the number of hours
			nt("After %d hour", "After %d hours", u64::try_from(hours).unwrap_or_default()).replacen(
				"%d",
				&hours.to_string(),
				1,
			)
		}
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::language_setting;

	#[rstest]
	#[case::left_as_it_was("", "en", "en", "")]
	#[case::chosen("", "en", "nl", "nl")]
	#[case::set_before("en", "en", "en", "en")]
	#[case::chosen_again("nl", "en", "en", "en")]
	fn the_systems_language_stays_until_another_is_chosen(
		#[case] saved: &str,
		#[case] shown: &str,
		#[case] chosen: &str,
		#[case] expected: &str,
	) {
		assert_eq!(language_setting(saved, shown, chosen.to_string()), expected);
	}
}
