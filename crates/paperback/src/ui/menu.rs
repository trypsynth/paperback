#[cfg(target_os = "windows")]
use paperback_core::config::KeyChord;
use paperback_core::config::{ActionId, ConfigManager, ShortcutCategory};
use patois::t;
use wx_utils::shortcuts;
use wxdragon::prelude::*;

use crate::ui::commands::{self, Enable};

mod audio_menu;
mod bookmarks_menu;
mod builder;
mod edit_menu;
mod file_menu;
mod go_menu;
mod help_menu;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod services_menu;
mod state;
mod tools_menu;
mod view_menu;

pub use builder::{MenuEntry, format_menu_label, item_with_help};
use builder::{build_menu, claim_access_key, deduplicate_access_keys};
pub use file_menu::recent_documents_for_menu;
pub use state::{requirement, update_menu_item_states, update_reopen_state};

/// `category` is `None` for a menu whose items have no shortcuts of their own, as the Services menu's don't yet.
pub struct TopMenu {
	pub category: Option<ShortcutCategory>,
	pub entries: Vec<MenuEntry>,
}

pub fn menus(config: &ConfigManager, compact_go: bool) -> Vec<TopMenu> {
	let mut menus = vec![
		TopMenu { category: Some(ShortcutCategory::File), entries: file_menu::entries(config) },
		TopMenu { category: Some(ShortcutCategory::Edit), entries: edit_menu::entries(config) },
		TopMenu { category: Some(ShortcutCategory::View), entries: view_menu::entries(config) },
		TopMenu { category: Some(ShortcutCategory::Go), entries: go_menu::entries(config, compact_go) },
		TopMenu { category: Some(ShortcutCategory::Bookmarks), entries: bookmarks_menu::entries(config) },
		TopMenu { category: Some(ShortcutCategory::Audio), entries: audio_menu::entries(config) },
		TopMenu { category: Some(ShortcutCategory::Tools), entries: tools_menu::entries(config) },
		#[cfg(any(target_os = "windows", target_os = "macos"))]
		TopMenu { category: None, entries: services_menu::entries() },
		TopMenu { category: Some(ShortcutCategory::Help), entries: help_menu::entries(config) },
	];
	for menu in &mut menus {
		deduplicate_access_keys(&mut menu.entries);
	}
	menus
}

fn titles(menus: &[TopMenu]) -> Vec<String> {
	let mut used = Vec::new();
	menus
		.iter()
		.map(|menu| {
			let mut label = title(menu.category);
			claim_access_key(&mut label, &mut used);
			label
		})
		.collect()
}

fn title(category: Option<ShortcutCategory>) -> String {
	let Some(category) = category else {
		// TRANSLATORS: Top-level "Services" menu label in the menu bar, for online services such as Scribe for Documents
		return t("&Services");
	};
	match category {
		// TRANSLATORS: Top-level "File" menu label in the menu bar
		ShortcutCategory::File => t("&File"),
		// TRANSLATORS: Top-level "Edit" menu label in the menu bar
		ShortcutCategory::Edit => t("&Edit"),
		// TRANSLATORS: Top-level "View" menu label in the menu bar
		ShortcutCategory::View => t("&View"),
		// TRANSLATORS: Top-level "Go" menu label in the menu bar
		ShortcutCategory::Go => t("&Go"),
		// TRANSLATORS: Top-level "Bookmarks" menu label in the menu bar
		ShortcutCategory::Bookmarks => t("&Bookmarks"),
		// TRANSLATORS: Top-level "Audio" menu label in the menu bar
		ShortcutCategory::Audio => t("&Audio"),
		// TRANSLATORS: Top-level "Tools" menu label in the menu bar
		ShortcutCategory::Tools => t("&Tools"),
		// TRANSLATORS: Top-level "Help" menu label in the menu bar
		ShortcutCategory::Help => t("&Help"),
	}
}

pub const fn is_keyboard_only(action: ActionId) -> bool {
	matches!(action, ActionId::AnnouncePercent)
}

/// Kept out of the accelerator table: wxMSW maps punctuation with `VkKeyScan` once for the layout at build time and drops its modifiers, so on layouts where `;` is Shift+comma (Finnish, German), Ctrl+; ran Ctrl+comma (#1134).
#[cfg(target_os = "windows")]
pub fn is_punctuation_chord(chord: &KeyChord) -> bool {
	let mut chars = chord.key.chars();
	matches!((chars.next(), chars.next()), (Some(ch), None) if !ch.is_ascii_alphanumeric())
}

/// The action a key runs: the one bound to what the key reports, or else the one bound to the punctuation the same key types on a US keyboard. On a Hungarian keyboard the `;` shortcuts are on the key labelled `é` (#1251), and GTK reports Shift+, as `<` on any layout (#1250). A key that reports a letter or digit keeps it, so a layout's own letters never become punctuation shortcuts.
pub fn shortcut_for_key(
	config: &ConfigManager,
	key: i32,
	ctrl: bool,
	alt: bool,
	shift: bool,
	raw_key_flags: Option<u32>,
) -> Option<ActionId> {
	config.find_shortcut_action(key, ctrl, alt, shift).or_else(|| {
		if u8::try_from(key).is_ok_and(|key| key.is_ascii_alphanumeric()) {
			return None;
		}
		let us = shortcuts::us_punctuation_at(raw_key_flags?)?;
		config.find_shortcut_action(i32::from(us as u8), ctrl, alt, shift)
	})
}

pub fn create_menu_bar(config: &ConfigManager) -> MenuBar {
	let compact_go = config.get_app_bool("compact_go_menu", true);
	let menus = menus(config, compact_go);
	let mut builder = MenuBar::builder();
	for (menu, title) in menus.iter().zip(titles(&menus)) {
		builder = builder.append(build_menu(&menu.entries), &title);
	}
	let menu_bar = builder.build();
	commands::apply_enable_to(&menu_bar, Enable::HasRecentDocuments, config.has_recent_documents());
	menu_bar
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;
	use crate::ui::menu_ids;

	/// Raw flags as Windows gives them for a key press: a repeat count of 1 and the scan code in bits 16 to 23.
	#[cfg(target_os = "windows")]
	const fn scan_code(code: u32) -> u32 {
		1 | (code << 16)
	}

	#[cfg(target_os = "windows")]
	#[test]
	fn the_hungarian_keys_at_us_punctuation_run_its_shortcuts() {
		let config = ConfigManager::new();
		// wxMSW reports the key by the Latin-1 letter it types, uppercased.
		let e_acute = i32::from(b'\xC9');
		let a_acute = i32::from(b'\xC1');
		assert_eq!(
			shortcut_for_key(&config, e_acute, false, false, false, Some(scan_code(0x27))),
			Some(ActionId::SeekAudioBackward)
		);
		assert_eq!(
			shortcut_for_key(&config, a_acute, true, false, false, Some(scan_code(0x28))),
			Some(ActionId::IncreaseAudioVolume)
		);
	}

	#[cfg(target_os = "windows")]
	#[test]
	fn what_a_key_reports_wins_over_its_place() {
		let config = ConfigManager::new();
		// Shift+1 types ' on Hungarian, and stays Previous Heading rather than becoming Shift+'.
		let by_report = shortcut_for_key(&config, i32::from(b'1'), false, false, true, Some(scan_code(0x02)));
		assert_eq!(by_report, config.find_shortcut_action(i32::from(b'1'), false, false, true));
		assert_ne!(by_report, Some(ActionId::IncreaseAudioSeekAmount));
		// A letter at a US punctuation place, as `M` is on a French keyboard, is never taken for `;`.
		let unbound = (b'A'..=b'Z')
			.map(i32::from)
			.find(|&letter| config.find_shortcut_action(letter, false, false, false).is_none());
		let unbound = unbound.expect("a letter with no shortcut");
		assert_eq!(shortcut_for_key(&config, unbound, false, false, false, Some(scan_code(0x27))), None);
	}

	#[cfg(target_os = "linux")]
	#[test]
	fn gtk_shift_comma_runs_the_shift_comma_shortcut() {
		let config = ConfigManager::new();
		// GTK reports Shift+, as <; the comma key's hardware code is its evdev code, 51, plus 8.
		assert_eq!(
			shortcut_for_key(&config, i32::from(b'<'), false, false, true, Some(59)),
			Some(ActionId::ContainerStart)
		);
	}

	#[test]
	fn without_raw_flags_only_what_the_key_reports_counts() {
		let config = ConfigManager::new();
		assert_eq!(
			shortcut_for_key(&config, i32::from(b';'), false, false, false, None),
			Some(ActionId::SeekAudioBackward)
		);
		assert_eq!(shortcut_for_key(&config, i32::from(b'\xC9'), false, false, false, None), None);
	}

	fn ids(entries: &[MenuEntry], out: &mut Vec<i32>) {
		for entry in entries {
			match entry {
				MenuEntry::Item(spec) | MenuEntry::Check(spec, _) | MenuEntry::Radio(spec, _) => out.push(spec.id),
				MenuEntry::Submenu { entries, .. } => ids(entries, out),
				MenuEntry::Separator | MenuEntry::Disabled(_) => {}
			}
		}
	}

	fn action_for(id: i32) -> Option<ActionId> {
		ActionId::all().iter().copied().find(|&action| menu_ids::action_to_menu_id(action) == id)
	}

	/// macOS puts Exit and Settings in the application menu.
	const fn omitted_on_this_platform(action: ActionId) -> bool {
		cfg!(target_os = "macos") && matches!(action, ActionId::Exit | ActionId::Options)
	}

	#[cfg(not(target_os = "macos"))]
	fn access_key(label: &str) -> Option<char> {
		let text = label.split('\t').next().unwrap_or(label);
		let mut chars = text.chars();
		while let Some(c) = chars.next() {
			if c == '&' {
				match chars.next() {
					Some('&') => {}
					Some(key) => return key.to_lowercase().next(),
					None => return None,
				}
			}
		}
		None
	}

	#[cfg(not(target_os = "macos"))]
	fn top_level_labels(entries: &[MenuEntry]) -> Vec<&str> {
		entries
			.iter()
			.filter_map(|entry| match entry {
				MenuEntry::Item(spec) | MenuEntry::Check(spec, _) | MenuEntry::Radio(spec, _) => {
					Some(spec.label.as_str())
				}
				MenuEntry::Submenu { label, .. } => Some(label.as_str()),
				MenuEntry::Separator | MenuEntry::Disabled(_) => None,
			})
			.collect()
	}

	#[cfg(not(target_os = "macos"))]
	fn access_key_clashes<'a>(labels: impl IntoIterator<Item = &'a str>) -> Vec<String> {
		let mut seen: Vec<(char, &str)> = Vec::new();
		let mut clashes = Vec::new();
		for label in labels {
			let Some(key) = access_key(label) else { continue };
			if let Some((_, earlier)) = seen.iter().find(|(seen_key, _)| *seen_key == key) {
				clashes.push(format!("{earlier:?} and {label:?} share {key:?}"));
			} else {
				seen.push((key, label));
			}
		}
		clashes
	}

	#[cfg(not(target_os = "macos"))]
	#[test]
	fn access_keys_are_unique_at_the_top_of_each_menu() {
		let menus = menus(&ConfigManager::new(), true);
		let titles: Vec<String> = menus.iter().map(|menu| title(menu.category)).collect();
		let mut clashes: Vec<String> = access_key_clashes(titles.iter().map(String::as_str))
			.into_iter()
			.map(|c| format!("menu bar: {c}"))
			.collect();
		for menu in &menus {
			clashes.extend(
				access_key_clashes(top_level_labels(&menu.entries))
					.into_iter()
					.map(|c| format!("{:?} menu: {c}", menu.category)),
			);
		}
		assert!(clashes.is_empty(), "\n{}", clashes.join("\n"));
	}

	#[test]
	fn only_announce_percentage_is_keyboard_only() {
		let keyboard_only: Vec<ActionId> =
			ActionId::all().iter().copied().filter(|&action| is_keyboard_only(action)).collect();
		assert_eq!(keyboard_only, [ActionId::AnnouncePercent]);
	}

	#[test]
	fn menus_follow_the_shortcut_categories_in_order() {
		let categories: Vec<ShortcutCategory> =
			menus(&ConfigManager::new(), true).iter().filter_map(|menu| menu.category).collect();
		assert_eq!(categories, ShortcutCategory::all());
	}

	#[rstest]
	#[case::compact_go(true)]
	#[case::flat_go(false)]
	fn every_item_sits_in_the_menu_of_its_category(#[case] compact_go: bool) {
		for menu in menus(&ConfigManager::new(), compact_go) {
			let mut found = Vec::new();
			ids(&menu.entries, &mut found);
			for action in found.into_iter().filter_map(action_for) {
				assert_eq!(Some(action.category()), menu.category, "{action:?} is in the {:?} menu", menu.category);
			}
		}
	}

	#[rstest]
	#[case::compact_go(true)]
	#[case::flat_go(false)]
	fn every_action_has_one_menu_item_unless_keyboard_only(#[case] compact_go: bool) {
		let mut found = Vec::new();
		for menu in menus(&ConfigManager::new(), compact_go) {
			ids(&menu.entries, &mut found);
		}
		for &action in ActionId::all() {
			let id = menu_ids::action_to_menu_id(action);
			let count = found.iter().filter(|&&found_id| found_id == id).count();
			let expected = usize::from(!(is_keyboard_only(action) || omitted_on_this_platform(action)));
			assert_eq!(count, expected, "{action:?} has {count} menu items");
		}
	}
}
