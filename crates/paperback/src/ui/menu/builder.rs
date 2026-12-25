use paperback_core::config::{ActionId, ConfigManager};
#[cfg(not(target_os = "macos"))]
use wx_utils::shortcuts;
use wxdragon::prelude::*;

pub struct MenuItemSpec {
	pub id: i32,
	pub label: String,
	pub help: Option<String>,
}

pub enum MenuEntry {
	Item(MenuItemSpec),
	Check(MenuItemSpec, bool),
	/// One of a run of items side by side, of which only one is checked.
	Radio(MenuItemSpec, bool),
	Disabled(String),
	Separator,
	Submenu {
		label: String,
		help: String,
		entries: Vec<Self>,
	},
}

pub const fn item(id: i32, label: String) -> MenuEntry {
	MenuEntry::Item(MenuItemSpec { id, label, help: None })
}

pub const fn item_with_help(id: i32, label: String, help: String) -> MenuEntry {
	MenuEntry::Item(MenuItemSpec { id, label, help: Some(help) })
}

pub const fn check(id: i32, label: String, help: String, checked: bool) -> MenuEntry {
	MenuEntry::Check(MenuItemSpec { id, label, help: Some(help) }, checked)
}

pub const fn radio(id: i32, label: String, help: String, checked: bool) -> MenuEntry {
	MenuEntry::Radio(MenuItemSpec { id, label, help: Some(help) }, checked)
}

pub const fn submenu(label: String, help: String, entries: Vec<MenuEntry>) -> MenuEntry {
	MenuEntry::Submenu { label, help, entries }
}

pub fn build_menu(entries: &[MenuEntry]) -> Menu {
	let menu = Menu::builder().build();
	append_menu_entries(&menu, entries);
	menu
}

pub fn append_menu_entries(menu: &Menu, entries: &[MenuEntry]) {
	for entry in entries {
		match entry {
			MenuEntry::Item(spec) => {
				let _ = menu.append(spec.id, &spec.label, spec.help.as_deref().unwrap_or(""), ItemKind::Normal);
			}
			MenuEntry::Check(spec, checked) => {
				let _ = menu.append(spec.id, &spec.label, spec.help.as_deref().unwrap_or(""), ItemKind::Check);
				menu.check_item(spec.id, *checked);
			}
			MenuEntry::Radio(spec, checked) => {
				let _ = menu.append(spec.id, &spec.label, spec.help.as_deref().unwrap_or(""), ItemKind::Radio);
				menu.check_item(spec.id, *checked);
			}
			MenuEntry::Disabled(label) => {
				if let Some(item) = menu.append(ID_ANY.try_into().unwrap(), label, "", ItemKind::Normal) {
					item.enable(false);
				}
			}
			MenuEntry::Separator => menu.append_separator(),
			MenuEntry::Submenu { label, help, entries } => {
				let _ = menu.append_submenu(build_menu(entries), label, help);
			}
		}
	}
}

/// Labels are translated separately, so two items can share a letter, and pressing it then only cycles between them.
pub fn deduplicate_access_keys(entries: &mut [MenuEntry]) {
	let mut used = Vec::new();
	for entry in entries {
		match entry {
			MenuEntry::Item(spec) | MenuEntry::Check(spec, _) | MenuEntry::Radio(spec, _) => {
				claim_access_key(&mut spec.label, &mut used);
			}
			MenuEntry::Submenu { label, entries, .. } => {
				claim_access_key(label, &mut used);
				deduplicate_access_keys(entries);
			}
			MenuEntry::Separator | MenuEntry::Disabled(_) => {}
		}
	}
}

pub fn claim_access_key(label: &mut String, used: &mut Vec<char>) {
	// The shortcut after a tab is shown in its own column and is no part of the access key.
	let text_end = label.find('\t').unwrap_or(label.len());
	let Some((at, key)) = access_key(&label[..text_end]) else { return };
	if !used.contains(&fold(key)) {
		used.push(fold(key));
		return;
	}
	let mut plain = label.clone();
	plain.remove(at);
	let text = &plain[..text_end - 1];
	let free = |same_kind: bool| {
		text.char_indices().find(|&(_, c)| {
			c.is_alphanumeric() && (!same_kind || c.is_ascii() == key.is_ascii()) && !used.contains(&fold(c))
		})
	};
	// A Latin key stays Latin so a Japanese "(&F)" never moves onto a kana; an accented or Cyrillic one may take any letter, as "Á" in Portuguese has nowhere else to go.
	let free = free(true).or_else(|| if key.is_ascii() { None } else { free(false) });
	if let Some((i, c)) = free {
		used.push(fold(c));
		plain.insert(i, '&');
		*label = plain;
	}
}

fn access_key(text: &str) -> Option<(usize, char)> {
	let mut chars = text.char_indices();
	while let Some((at, c)) = chars.next() {
		if c == '&' {
			match chars.next() {
				Some((_, '&')) => {}
				Some((_, key)) => return Some((at, key)),
				None => return None,
			}
		}
	}
	None
}

fn fold(c: char) -> char {
	c.to_lowercase().next().unwrap_or(c)
}

pub fn format_menu_label(base: &str, action: ActionId, config: &ConfigManager) -> String {
	// wxOSX needs `Ctrl`/`Alt`/`RawCtrl` so AppKit installs native equivalents and maps them to the active layout itself.
	#[cfg(target_os = "macos")]
	let shortcut = config.get_shortcut_menu_str(action);
	#[cfg(not(target_os = "macos"))]
	let shortcut = {
		let chord = config.get_shortcut_chord(action);
		let shortcut = chord.as_ref().map_or_else(String::new, shortcuts::display_chord);
		// A trailing no-break space keeps the shortcut on show but stops wxWidgets parsing it into an accelerator, as it is one character too many for a key.
		#[cfg(target_os = "windows")]
		let shortcut = if chord.as_ref().is_some_and(super::is_punctuation_chord) {
			format!("{shortcut}\u{a0}")
		} else {
			shortcut
		};
		shortcut
	};
	wx_utils::menu_label(base, &shortcut)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn labels(entries: &[MenuEntry]) -> Vec<&str> {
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

	/// The German Go menu as the machine translation left it, where Alt+Z and Alt+V each reached two items.
	#[test]
	fn a_later_item_moves_to_a_free_letter_of_its_own_label() {
		let mut entries = vec![
			item(1, "Gehe &zurück\tAlt+Left".to_string()),
			item(2, "Gehe &vorwärts\tAlt+Right".to_string()),
			MenuEntry::Separator,
			item(3, "&Zur Seite gehen".to_string()),
			submenu("&Verknüpfungen".to_string(), String::new(), vec![item(4, "&Vorherige".to_string())]),
		];
		deduplicate_access_keys(&mut entries);
		assert_eq!(
			labels(&entries),
			vec!["Gehe &zurück\tAlt+Left", "Gehe &vorwärts\tAlt+Right", "Z&ur Seite gehen", "V&erknüpfungen"]
		);
	}

	#[test]
	fn each_submenu_has_letters_of_its_own() {
		let mut entries = vec![
			item(1, "&Previous".to_string()),
			submenu("&Links".to_string(), String::new(), vec![item(2, "&Previous Link".to_string())]),
		];
		deduplicate_access_keys(&mut entries);
		let MenuEntry::Submenu { entries: inner, .. } = &entries[1] else { panic!("not a submenu") };
		assert_eq!(labels(inner), vec!["&Previous Link"]);
	}

	#[test]
	fn the_french_menu_bar_stops_sharing_its_a() {
		let mut used = Vec::new();
		let titles: Vec<String> = ["&Fichier", "&Affichage", "&Aller", "&Audio", "&Aide"]
			.into_iter()
			.map(|title| {
				let mut title = title.to_string();
				claim_access_key(&mut title, &mut used);
				title
			})
			.collect();
		assert_eq!(titles, vec!["&Fichier", "&Affichage", "A&ller", "A&udio", "A&ide"]);
	}

	#[test]
	fn a_latin_key_is_never_moved_onto_a_kana() {
		let mut entries = vec![item(1, "ファイル(&F)".to_string()), item(2, "フォント(&F)".to_string())];
		deduplicate_access_keys(&mut entries);
		assert_eq!(labels(&entries), vec!["ファイル(&F)", "フォント(&F)"]);
	}

	#[test]
	fn an_accented_key_can_move_to_a_plain_letter() {
		let mut entries = vec![item(1, "Avançar &Áudio".to_string()), item(2, "Retroceder &Áudio".to_string())];
		deduplicate_access_keys(&mut entries);
		assert_eq!(labels(&entries), vec!["Avançar &Áudio", "&Retroceder Áudio"]);
	}

	#[cfg(target_os = "windows")]
	#[test]
	fn a_punctuation_shortcut_is_shown_but_not_parsed_as_an_accelerator() {
		let config = ConfigManager::new();
		assert_eq!(format_menu_label("&Settings...", ActionId::Options, &config), "&Settings...\tCtrl+,\u{a0}");
		assert_eq!(format_menu_label("&Find...", ActionId::Find, &config), "&Find...\tCtrl+F");
	}

	#[test]
	fn a_literal_ampersand_is_not_an_access_key() {
		let mut entries = vec![
			item(1, "&Save".to_string()),
			item(2, "Search && &Replace".to_string()),
			item(3, "&Rock && Roll".to_string()),
		];
		deduplicate_access_keys(&mut entries);
		assert_eq!(labels(&entries), vec!["&Save", "Search && &Replace", "R&ock && Roll"]);
	}
}
