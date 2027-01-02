use std::collections::HashMap;

use serde::{
	Deserialize, Deserializer, Serialize,
	de::{value, value::StrDeserializer},
};

mod action_id;

pub use action_id::ActionId;
pub use key_chord::KeyChord;
use key_chord::{Modifiers, wx};

/// The system-wide chord that shows and hides the window.
#[must_use]
pub fn default_window_hotkey() -> KeyChord {
	KeyChord::new("P").ctrl().alt()
}

/// What a wx key event holds. wx reports Command as Ctrl on macOS.
#[must_use]
pub fn held_modifiers(ctrl: bool, alt: bool, shift: bool) -> Modifiers {
	Modifiers::NONE.with(Modifiers::CTRL, ctrl).with(Modifiers::ALT, alt).with(Modifiers::SHIFT, shift)
}

/// A binding that can't be read is the same as none, since failing on it would lose the rest of the config.
fn parse_stored(chord: &str) -> Option<KeyChord> {
	KeyChord::parse_optional(chord).ok().flatten()
}

/// Stores the hotkey as a chord whose key is empty when the reader has cleared it. Older configs kept the key as one char, so a cleared hotkey was NUL.
pub(super) mod stored_hotkey {
	use key_chord::{Key, KeyChord, Modifiers};
	use serde::{Deserialize, Deserializer, Serialize, Serializer};

	#[expect(clippy::struct_excessive_bools, reason = "the config file has a flag for each modifier")]
	#[derive(Default, Serialize, Deserialize)]
	struct Stored {
		ctrl: bool,
		#[serde(default)]
		raw_ctrl: bool,
		alt: bool,
		shift: bool,
		#[serde(default)]
		win: bool,
		key: String,
	}

	#[expect(clippy::ref_option, reason = "serde passes the field by reference")]
	pub fn serialize<S: Serializer>(hotkey: &Option<KeyChord>, serializer: S) -> Result<S::Ok, S::Error> {
		match hotkey {
			Some(chord) => chord.serialize(serializer),
			None => Stored::default().serialize(serializer),
		}
	}

	pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<KeyChord>, D::Error> {
		let stored = Stored::deserialize(deserializer)?;
		let modifiers = Modifiers::NONE
			.with(Modifiers::CTRL, stored.ctrl)
			.with(Modifiers::RAW_CTRL, stored.raw_ctrl)
			.with(Modifiers::ALT, stored.alt)
			.with(Modifiers::SHIFT, stored.shift)
			.with(Modifiers::WIN, stored.win);
		Ok(stored.key.parse::<Key>().ok().map(|key| KeyChord::from(key).with_modifiers(modifiers)))
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutCategory {
	File,
	Edit,
	View,
	Go,
	Bookmarks,
	Audio,
	Tools,
	Help,
}

impl ShortcutCategory {
	pub const fn all() -> &'static [Self] {
		&[Self::File, Self::Edit, Self::View, Self::Go, Self::Bookmarks, Self::Audio, Self::Tools, Self::Help]
	}

	pub fn display_name(self) -> String {
		match self {
			// TRANSLATORS: Name of the "File" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::File => crate::t("File"),
			// TRANSLATORS: Name of the "Edit" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Edit => crate::t("Edit"),
			// TRANSLATORS: Name of the "View" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::View => crate::t("View"),
			// TRANSLATORS: Name of the "Go" (navigation) category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Go => crate::t("Go"),
			// TRANSLATORS: Name of the "Bookmarks" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Bookmarks => crate::t("Bookmarks"),
			// TRANSLATORS: Name of the "Audio" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Audio => crate::t("Audio"),
			// TRANSLATORS: Name of the "Tools" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Tools => crate::t("Tools"),
			// TRANSLATORS: Name of the "Help" category of keyboard shortcuts, shown as a tab label in the Customize Keyboard Shortcuts dialog
			Self::Help => crate::t("Help"),
		}
	}

	pub fn actions(self) -> Vec<ActionId> {
		ActionId::all().iter().copied().filter(|a| a.category() == self).collect()
	}
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ShortcutsConfig {
	#[serde(default, deserialize_with = "known_actions")]
	pub bindings: HashMap<ActionId, Option<String>>,
}

/// Drops the binding of an action that no longer exists. Failing on it would fail the whole config, which is then replaced with the defaults, losing every setting and bookmark.
fn known_actions<'de, D: Deserializer<'de>>(deserializer: D) -> Result<HashMap<ActionId, Option<String>>, D::Error> {
	let stored = HashMap::<String, Option<String>>::deserialize(deserializer)?;
	Ok(stored
		.into_iter()
		.filter_map(|(name, chord)| {
			let action = ActionId::deserialize(StrDeserializer::<value::Error>::new(&name)).ok()?;
			Some((action, chord))
		})
		.collect())
}

impl ShortcutsConfig {
	pub fn get_chord(&self, action: ActionId) -> Option<KeyChord> {
		if let Some(entry) = self.bindings.get(&action) {
			match entry {
				Some(s) => parse_stored(s),
				None => None,
			}
		} else {
			action.default_chord().filter(|chord| !self.is_bound_to_another(action, chord))
		}
	}

	fn is_bound_to_another(&self, action: ActionId, chord: &KeyChord) -> bool {
		self.bindings.iter().any(|(&other, bound)| {
			other != action && bound.as_deref().and_then(parse_stored).is_some_and(|bound| bound == *chord)
		})
	}

	pub fn chords(&self) -> Vec<(ActionId, KeyChord)> {
		ActionId::all().iter().filter_map(|&action| Some((action, self.get_chord(action)?))).collect()
	}

	pub fn get_display_str(&self, action: ActionId) -> String {
		// TRANSLATORS: Shown in the Customize Keyboard Shortcuts list in place of a key combination when an action has no shortcut assigned
		self.get_chord(action).map_or_else(|| crate::t("None"), |c| c.to_string())
	}

	pub fn set_chord(&mut self, action: ActionId, chord: Option<KeyChord>) {
		self.bindings.insert(action, chord.map(|c| c.to_string()));
	}

	pub fn reset_action(&mut self, action: ActionId) {
		self.bindings.remove(&action);
	}

	pub fn reset_category(&mut self, category: ShortcutCategory) {
		for action in category.actions() {
			self.bindings.remove(&action);
		}
	}

	pub fn reset_all(&mut self) {
		self.bindings.clear();
	}

	pub fn find_action(&self, key_code: i32, ctrl: bool, alt: bool, shift: bool) -> Option<ActionId> {
		let key = wx::key_from_code(key_code)?;
		let held = held_modifiers(ctrl, alt, shift);
		ActionId::all()
			.iter()
			.copied()
			.find(|&action| self.get_chord(action).is_some_and(|chord| chord.matches(key, held)))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_custom_binding_wins_over_another_actions_default() {
		let mut config = ShortcutsConfig::default();
		config.set_chord(ActionId::ToggleWordWrap, Some(KeyChord::new("F6")));
		assert_eq!(config.get_chord(ActionId::ExpandSelection), None);
		assert_eq!(config.get_chord(ActionId::ToggleWordWrap), Some(KeyChord::new("F6")));
		config.reset_action(ActionId::ToggleWordWrap);
		assert_eq!(config.get_chord(ActionId::ExpandSelection), Some(KeyChord::new("F6")));
	}

	#[test]
	fn a_binding_for_an_action_that_no_longer_exists_is_dropped() {
		let config: ShortcutsConfig =
			toml::from_str("[bindings]\nan_action_since_removed = \"Ctrl+Q\"\noptions = \"Ctrl+Shift+O\"\n").unwrap();
		assert_eq!(config.bindings.len(), 1);
		assert_eq!(config.bindings.get(&ActionId::Options), Some(&Some("Ctrl+Shift+O".to_string())));
	}

	/// #982: on a Japanese keyboard `=` and `'` take Shift, so the reader looks them up by the character typed, with no modifiers.
	#[test]
	fn punctuation_defaults_are_found_by_the_character_they_type() {
		let sc = ShortcutsConfig::default();
		assert_eq!(sc.find_action(i32::from(b'='), false, false, false), Some(ActionId::AnnouncePercent));
		assert_eq!(sc.find_action(i32::from(b'\''), false, false, false), Some(ActionId::SeekAudioForward));
		assert_eq!(sc.find_action(i32::from(b'='), false, false, true), Some(ActionId::AnnounceChapterProgress));
	}

	/// 344 is `WXK_F5`, the key code the text control reports.
	#[test]
	fn f5_reloads_the_document() {
		let chord = ActionId::Reload.default_chord().expect("reload ships a default chord");
		assert_eq!(chord, KeyChord::new("F5"));
		assert!(
			chord.matches(wx::key_from_code(344).unwrap(), held_modifiers(false, false, false)),
			"F5 on its own must match"
		);
		assert_eq!(ShortcutsConfig::default().find_action(344, false, false, false), Some(ActionId::Reload));
		assert!(
			!chord.matches(wx::key_from_code(344).unwrap(), held_modifiers(true, false, false)),
			"must not answer for Ctrl+F5"
		);
		assert!(
			!chord.matches(wx::key_from_code(344).unwrap(), held_modifiers(false, true, false)),
			"must not answer for Alt+F5"
		);
		assert!(
			!chord.matches(wx::key_from_code(344).unwrap(), held_modifiers(false, false, true)),
			"must not answer for Shift+F5"
		);
	}

	/// `find_action` returns the first match, so of two actions sharing a default chord the later one could never be reached.
	#[test]
	fn no_two_actions_share_a_default_chord() {
		let all = ActionId::all();
		for mac in [false, true] {
			for (index, &first) in all.iter().enumerate() {
				let Some(first_chord) = first.default_chord_on(mac) else {
					continue;
				};
				for &second in &all[index + 1..] {
					let Some(second_chord) = second.default_chord_on(mac) else {
						continue;
					};
					assert_ne!(
						first_chord, second_chord,
						"{first:?} and {second:?} ship the same default chord (mac: {mac})"
					);
				}
			}
		}
	}

	#[test]
	fn shortcuts_config_set_reset_and_find() {
		let mut sc = ShortcutsConfig::default();
		let default_open = sc.get_chord(ActionId::Open);
		assert!(default_open.is_some());
		let new_chord = KeyChord::new("K").ctrl().alt();
		sc.set_chord(ActionId::Open, Some(new_chord));
		assert_eq!(sc.get_chord(ActionId::Open), Some(new_chord));
		let matched = sc.find_action(75, true, true, false);
		assert_eq!(matched, Some(ActionId::Open));
		sc.reset_action(ActionId::Open);
		assert_eq!(sc.get_chord(ActionId::Open), default_open);
	}

	#[cfg(target_os = "macos")]
	#[test]
	fn play_pause_audio_uses_physical_control_on_macos() {
		let chord = ActionId::PlayPauseAudio.default_chord().unwrap();
		assert_eq!(chord, KeyChord::new("Space").raw_ctrl());
	}

	/// Pinned to the key codes the text control reports (348 and 349 are wxdragon's `WXK_F9` and `WXK_F10`), so a typo fails here rather than shipping a dead shortcut.
	#[cfg(not(target_os = "macos"))]
	#[test]
	fn selection_shortcuts_are_alt_f9_f10_and_alt_shift_f9() {
		for (action, key_code, key_name, own_shift) in [
			(ActionId::SetSelectionStart, 348, "F9", false),
			(ActionId::CopyFromSelectionStart, 349, "F10", false),
			(ActionId::JumpToSelectionStart, 348, "F9", true),
		] {
			let chord = action.default_chord().expect("every selection command ships a default");
			assert_eq!(
				chord,
				KeyChord::new(key_name).with_modifiers(held_modifiers(false, true, own_shift)),
				"{action:?} default chord"
			);
			assert!(
				chord.matches(wx::key_from_code(key_code).unwrap(), held_modifiers(false, true, own_shift)),
				"{action:?} must match its own chord"
			);
			assert!(
				!chord.matches(wx::key_from_code(key_code).unwrap(), held_modifiers(false, true, !own_shift)),
				"{action:?} must not answer for the other Alt form"
			);
			// F10 alone is the menu bar and Shift+F10 the context menu.
			assert!(
				!chord.matches(wx::key_from_code(key_code).unwrap(), held_modifiers(false, false, false)),
				"{action:?} must not match the bare key"
			);
			assert!(
				!chord.matches(wx::key_from_code(key_code).unwrap(), held_modifiers(false, false, true)),
				"{action:?} must not match Shift+{key_name}"
			);
		}
	}

	#[test]
	fn shortcut_category_actions_coverage() {
		let mut total_actions = 0;
		for cat in ShortcutCategory::all() {
			let actions = cat.actions();
			assert!(!actions.is_empty());
			for action in &actions {
				assert_eq!(action.category(), *cat);
			}
			total_actions += actions.len();
		}
		assert_eq!(total_actions, ActionId::all().len());
	}

	#[test]
	fn file_category_holds_document_commands() {
		assert_eq!(
			ShortcutCategory::File.actions(),
			[
				ActionId::Open,
				ActionId::OpenFromUrl,
				ActionId::ScanDocument,
				ActionId::ScanMorePages,
				ActionId::SaveScanAs,
				ActionId::Close,
				ActionId::CloseAll,
				ActionId::ReopenLastClosed,
				ActionId::ShowAllRecentDocuments,
				ActionId::ClearRecentDocuments,
				ActionId::Exit,
				ActionId::RevealFileInFolder,
				ActionId::ImportDocumentData,
				ActionId::ExportDocumentData,
				ActionId::ExportNotesAndBookmarks,
				ActionId::ExportToPlainText,
				ActionId::ExportToHtml,
				ActionId::ExportToMarkdown,
				ActionId::ExportToBraille,
				ActionId::ExportToEbraille,
			]
		);
	}

	#[test]
	fn tools_category_holds_the_tools_actions() {
		assert_eq!(
			ShortcutCategory::Tools.actions(),
			[
				ActionId::WordCount,
				ActionId::DocumentInfo,
				ActionId::ExportSelection,
				ActionId::Options,
				ActionId::SleepTimer,
				ActionId::BatchOcr,
				ActionId::RecognizeCurrentPage,
				ActionId::CustomizeShortcuts,
			]
		);
	}

	#[test]
	fn table_of_contents_and_elements_list_are_go_commands() {
		assert_eq!(ActionId::TableOfContents.category(), ShortcutCategory::Go);
		assert_eq!(ActionId::ElementsList.category(), ShortcutCategory::Go);
	}

	#[test]
	fn edit_category_holds_find_and_selection() {
		assert_eq!(
			ShortcutCategory::Edit.actions(),
			[
				ActionId::Find,
				ActionId::FindNext,
				ActionId::FindPrevious,
				ActionId::SetSelectionStart,
				ActionId::CopyFromSelectionStart,
				ActionId::JumpToSelectionStart,
				ActionId::ExpandSelection,
				ActionId::ReduceSelection,
				ActionId::ReadSelection,
			]
		);
	}

	/// 345 is `WXK_F6`, the key code the text control reports.
	#[test]
	fn incremental_selection_shortcuts_are_f6_shift_f6_and_ctrl_f6() {
		let sc = ShortcutsConfig::default();
		assert_eq!(sc.find_action(345, false, false, false), Some(ActionId::ExpandSelection));
		assert_eq!(sc.find_action(345, false, false, true), Some(ActionId::ReduceSelection));
		assert_eq!(sc.find_action(345, true, false, false), Some(ActionId::ReadSelection));
	}

	/// 347 is `WXK_F8`, the key code the text control reports.
	#[test]
	fn version_shortcuts_are_f8_shift_f8_and_ctrl_f8() {
		let sc = ShortcutsConfig::default();
		assert_eq!(sc.find_action(347, false, false, false), Some(ActionId::NextVersion));
		assert_eq!(sc.find_action(347, false, false, true), Some(ActionId::PreviousVersion));
		assert_eq!(sc.find_action(347, true, false, false), Some(ActionId::Versions));
	}

	#[test]
	fn view_category_holds_display_commands() {
		assert_eq!(
			ShortcutCategory::View.actions(),
			[
				ActionId::Reload,
				ActionId::Versions,
				ActionId::NextVersion,
				ActionId::PreviousVersion,
				ActionId::OpenInWebView,
				ActionId::ViewSource,
				ActionId::ToggleWordWrap,
				ActionId::ToggleFullScreen,
			]
		);
	}

	#[test]
	fn bookmarks_category_holds_creating_and_jumping() {
		assert_eq!(
			ShortcutCategory::Bookmarks.actions(),
			[
				ActionId::SetTemporaryBookmark,
				ActionId::JumpToTemporaryBookmark,
				ActionId::PreviousBookmark,
				ActionId::NextBookmark,
				ActionId::PreviousNote,
				ActionId::NextNote,
				ActionId::JumpToAllBookmarks,
				ActionId::JumpToBookmarksOnly,
				ActionId::JumpToNotesOnly,
				ActionId::ViewNoteText,
				ActionId::ToggleBookmark,
				ActionId::BookmarkWithNote,
			]
		);
	}

	#[test]
	fn audio_category_holds_the_playback_commands() {
		assert_eq!(
			ShortcutCategory::Audio.actions(),
			[
				ActionId::PlayPauseAudio,
				ActionId::GoToAudioTime,
				ActionId::AnnounceChapterProgress,
				ActionId::SeekAudioForward,
				ActionId::SeekAudioBackward,
				ActionId::IncreaseAudioSeekAmount,
				ActionId::DecreaseAudioSeekAmount,
				ActionId::IncreaseAudioSpeed,
				ActionId::DecreaseAudioSpeed,
				ActionId::IncreaseAudioVolume,
				ActionId::DecreaseAudioVolume,
			]
		);
	}

	#[test]
	fn formula_shortcuts_are_discoverable_and_customizable() {
		let mut config = ShortcutsConfig::default();
		assert_eq!(config.find_action(i32::from(b'M'), false, false, false), Some(ActionId::NextFormula));
		assert_eq!(config.find_action(i32::from(b'M'), false, false, true), Some(ActionId::PreviousFormula));
		assert_eq!(ActionId::NextFormula.category(), ShortcutCategory::Go);
		config.set_chord(ActionId::NextFormula, Some(KeyChord::new("M").ctrl().alt().shift()));
		assert_eq!(config.find_action(i32::from(b'M'), false, false, false), None);
		assert_eq!(config.find_action(i32::from(b'M'), true, true, true), Some(ActionId::NextFormula));
		let serialized = toml::to_string(&config).unwrap();
		assert!(serialized.contains("next_formula"));
		let restored: ShortcutsConfig = toml::from_str(&serialized).unwrap();
		assert_eq!(restored.get_chord(ActionId::NextFormula), config.get_chord(ActionId::NextFormula));
	}
}
