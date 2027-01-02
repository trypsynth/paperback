use wxdragon::prelude::*;

use crate::ui::{
	commands::{self, Enable},
	menu_ids,
};

/// Only commands not yet in the command table; those declare `Enable::HasDocument` instead.
const DOCUMENT_DEPENDENT_IDS: &[i32] = &[
	menu_ids::FIND,
	menu_ids::FIND_NEXT,
	menu_ids::FIND_PREVIOUS,
	menu_ids::GO_TO_LINE,
	menu_ids::GO_TO_PERCENT,
	menu_ids::GO_TO_PAGE,
	menu_ids::WORD_COUNT,
	menu_ids::DOCUMENT_INFO,
	menu_ids::TABLE_OF_CONTENTS,
	menu_ids::ELEMENTS_LIST,
	menu_ids::REVEAL_FILE_IN_FOLDER,
	menu_ids::OPEN_IN_WEB_VIEW,
	menu_ids::VIEW_SOURCE,
	menu_ids::IMPORT_DOCUMENT_DATA,
	menu_ids::EXPORT_DOCUMENT_DATA,
	menu_ids::EXPORT_TO_PLAIN_TEXT,
	menu_ids::EXPORT_TO_HTML,
	menu_ids::EXPORT_TO_MARKDOWN,
	menu_ids::EXPORT_TO_BRAILLE,
	menu_ids::EXPORT_TO_EBRAILLE,
	menu_ids::EXPORT_NOTES_AND_BOOKMARKS,
	menu_ids::BATCH_OCR,
	menu_ids::RECOGNIZE_CURRENT_PAGE,
	menu_ids::EXPORT_SELECTION,
];

/// Needs a document but has no menu item, so it is never enabled or disabled; only its shortcut can reach it.
const KEYBOARD_ONLY_DOCUMENT_IDS: &[i32] = &[menu_ids::ANNOUNCE_PERCENT];

/// Stock Edit items. macOS leaves their enabled state to its native Edit menu, so only the shortcut path asks about them there.
const DOCUMENT_DEPENDENT_EDIT_IDS: &[i32] = &[menu_ids::COPY, menu_ids::SELECT_ALL];

/// What a command needs before it can run. Read by the enable pass and by `availability`, so the item that is disabled and the shortcut that says why come from the same lists.
pub fn requirement(id: i32) -> Enable {
	if let Some(command) = commands::find(id) {
		return command.enable;
	}
	if DOCUMENT_DEPENDENT_IDS.contains(&id)
		|| DOCUMENT_DEPENDENT_EDIT_IDS.contains(&id)
		|| KEYBOARD_ONLY_DOCUMENT_IDS.contains(&id)
	{
		Enable::HasDocument
	} else {
		Enable::Always
	}
}

pub fn update_menu_item_states(frame: &Frame, has_document: bool) {
	let Some(menu_bar) = frame.get_menu_bar() else {
		return;
	};
	for &id in DOCUMENT_DEPENDENT_IDS {
		menu_bar.enable_item(id, has_document);
	}
	#[cfg(not(target_os = "macos"))]
	for &id in DOCUMENT_DEPENDENT_EDIT_IDS {
		menu_bar.enable_item(id, has_document);
	}
	commands::apply_enable(frame, Enable::HasDocument, has_document);
}

pub fn update_reopen_state(frame: &Frame, has_recently_closed: bool) {
	commands::apply_enable(frame, Enable::HasRecentlyClosed, has_recently_closed);
}

#[cfg(test)]
mod tests {
	use paperback_core::config::ActionId;

	use super::*;

	/// What the enable pass switches with the document, for the platform this runs on.
	fn switched_with_the_document(id: i32) -> bool {
		commands::find(id).is_some_and(|command| command.enable == Enable::HasDocument)
			|| DOCUMENT_DEPENDENT_IDS.contains(&id)
			|| (cfg!(not(target_os = "macos")) && DOCUMENT_DEPENDENT_EDIT_IDS.contains(&id))
	}

	/// A menu item that is greyed out must have a shortcut that says why, and a shortcut that says "no document" must belong to an item that is greyed out, or is keyboard-only or native.
	#[test]
	fn the_menu_and_the_shortcuts_agree_on_what_needs_a_document() {
		let mut ids: Vec<i32> = ActionId::all().iter().map(|&action| menu_ids::action_to_menu_id(action)).collect();
		ids.extend(DOCUMENT_DEPENDENT_EDIT_IDS);
		for id in ids {
			let needs_document = requirement(id) == Enable::HasDocument;
			let expected = switched_with_the_document(id)
				|| KEYBOARD_ONLY_DOCUMENT_IDS.contains(&id)
				|| (cfg!(target_os = "macos") && DOCUMENT_DEPENDENT_EDIT_IDS.contains(&id));
			assert_eq!(needs_document, expected, "menu id {id}");
		}
	}

	/// The lists can't hold an id twice, which would hide a mistake in either.
	#[test]
	fn no_id_is_listed_twice() {
		let mut all: Vec<i32> =
			[DOCUMENT_DEPENDENT_IDS, DOCUMENT_DEPENDENT_EDIT_IDS, KEYBOARD_ONLY_DOCUMENT_IDS].concat();
		let before = all.len();
		all.sort_unstable();
		all.dedup();
		assert_eq!(all.len(), before);
		for id in all {
			assert!(commands::find(id).is_none(), "{id} is in the command table, which declares its own requirement");
		}
	}
}
