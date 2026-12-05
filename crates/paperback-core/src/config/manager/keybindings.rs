use super::ConfigManager;
use crate::config::shortcuts::{ActionId, KeyChord, ShortcutsConfig, default_window_hotkey};

impl ConfigManager {
	/// `None` when the reader cleared it.
	pub fn get_hotkey(&self) -> Option<KeyChord> {
		if !self.initialized {
			return Some(default_window_hotkey());
		}
		stored_hotkey(&self.data.borrow().app.hotkey)
	}

	pub fn set_hotkey(&self, hotkey: Option<&KeyChord>) {
		if !self.initialized {
			return;
		}
		self.data.borrow_mut().app.hotkey = hotkey.cloned().unwrap_or_else(|| KeyChord::new(false, false, false, ""));
		self.dirty.set(true);
	}

	pub fn get_shortcuts(&self) -> ShortcutsConfig {
		if !self.initialized {
			return ShortcutsConfig::default();
		}
		self.data.borrow().app.shortcuts.clone()
	}

	pub fn set_shortcuts(&self, shortcuts: &ShortcutsConfig) {
		if !self.initialized {
			return;
		}
		self.data.borrow_mut().app.shortcuts = shortcuts.clone();
		*self.shortcut_chords.borrow_mut() = shortcuts.chords();
		self.dirty.set(true);
	}

	/// The first action, in `ActionId::all()` order, whose chord passes `matches`.
	pub fn find_shortcut(&self, matches: impl Fn(&KeyChord) -> bool) -> Option<ActionId> {
		self.shortcut_chords.borrow().iter().find(|(_, chord)| matches(chord)).map(|&(action, _)| action)
	}

	pub fn find_shortcut_action(&self, key_code: i32, ctrl: bool, alt: bool, shift: bool) -> Option<ActionId> {
		self.find_shortcut(|chord| chord.matches(key_code, ctrl, alt, shift))
	}

	pub fn get_shortcut_chord(&self, action: ActionId) -> Option<KeyChord> {
		self.shortcut_chords.borrow().iter().find(|&&(a, _)| a == action).map(|(_, chord)| chord.clone())
	}

	pub fn get_shortcut_menu_str(&self, action: ActionId) -> String {
		self.get_shortcut_chord(action).map_or_else(String::new, |chord| chord.to_shortcut_string())
	}
}

/// Older configs kept the key as one char, so Space was " " and a cleared hotkey was NUL.
fn stored_hotkey(stored: &KeyChord) -> Option<KeyChord> {
	let key = match stored.key.as_str() {
		"" | "\0" => return None,
		" " => "Space".to_string(),
		key => KeyChord::normalize_key_name(key),
	};
	Some(KeyChord { key, ..stored.clone() })
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{
		config::{AppSettings, settings::ConfigData},
		util::test_support::TempDir,
	};

	fn config() -> ConfigManager {
		let mut config = ConfigManager::new();
		config.initialized = true;
		config
	}

	#[test]
	fn a_hotkey_saved_before_the_shortcuts_dialog_held_it_reads_back() {
		let read = |key: &str| {
			let app: AppSettings = toml::from_str(&format!(
				"[hotkey]\nctrl = true\nalt = true\nshift = false\nwin = false\nkey = \"{key}\"\n"
			))
			.unwrap();
			stored_hotkey(&app.hotkey)
		};
		assert_eq!(read("P"), Some(default_window_hotkey()));
		assert_eq!(read(" ").map(|chord| chord.key), Some("Space".to_string()));
		assert_eq!(read("\\u0000"), None);
	}

	#[test]
	fn a_cleared_hotkey_stays_cleared_and_a_missing_one_is_the_default() {
		let config = config();
		config.set_hotkey(None);
		assert_eq!(config.get_hotkey(), None);
		config.set_hotkey(Some(&KeyChord::new(true, false, true, "F5").with_win(true)));
		assert_eq!(
			config.get_hotkey().map(|chord| chord.to_shortcut_string()),
			Some(KeyChord::new(true, false, true, "F5").with_win(true).to_shortcut_string())
		);
		let app: AppSettings = toml::from_str("").unwrap();
		assert_eq!(stored_hotkey(&app.hotkey), Some(default_window_hotkey()));
	}

	#[test]
	fn a_shortcut_change_reaches_the_keystroke_lookup_and_the_menu() {
		let config = config();
		let next_heading = ActionId::NextHeading.default_chord().unwrap();
		assert_eq!(config.find_shortcut(|chord| *chord == next_heading), Some(ActionId::NextHeading));
		let mut shortcuts = config.get_shortcuts();
		shortcuts.set_chord(ActionId::NextHeading, Some(KeyChord::new(true, true, false, "K")));
		config.set_shortcuts(&shortcuts);
		assert_eq!(config.find_shortcut(|chord| *chord == next_heading), None);
		assert_eq!(config.find_shortcut_action(i32::from(b'K'), true, true, false), Some(ActionId::NextHeading));
		assert_eq!(
			config.get_shortcut_menu_str(ActionId::NextHeading),
			KeyChord::new(true, true, false, "K").to_shortcut_string()
		);
	}

	#[test]
	fn shortcuts_read_from_the_config_file_reach_the_keystroke_lookup() {
		let mut data = ConfigData::default();
		data.app.shortcuts.set_chord(ActionId::NextHeading, Some(KeyChord::new(true, true, false, "K")));
		let dir = TempDir::new("shortcuts-from-config-file");
		let path = dir.write("paperback.toml", toml::to_string_pretty(&data).unwrap());
		let mut reader = ConfigManager::new();
		reader.initialize(path);
		assert_eq!(reader.find_shortcut_action(i32::from(b'K'), true, true, false), Some(ActionId::NextHeading));
	}
}
