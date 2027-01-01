//! A shortcut for a command that can't run says why, once, through the live region.
//!
//! A disabled menu item takes its accelerator with it, so without this the key is dropped before any handler sees it and the reader hears nothing. Both key paths that run ahead of the menu, the frame's char hook (Windows, Linux) and the macOS event monitor, ask [`unavailable`] first. What each command needs is the `Enable` it already declares (see [`menu::requirement`]), so the item that is greyed out and the message its shortcut gives can't come apart.

use std::{rc::Rc, sync::Mutex};

use patois::t;
use wxdragon::prelude::*;

use super::{
	commands::Enable,
	document_manager::{DocumentManager, tab_index_for_key},
	menu::requirement,
	navigation::announce_for_command,
};

/// What the app has right now, as far as commands care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Availability {
	pub has_document: bool,
	pub has_recently_closed: bool,
	pub has_recent_documents: bool,
}

impl Availability {
	/// `None` while the manager or the config is locked, where the state can't be read without waiting; the key then goes on as before rather than risk a hang.
	pub fn read(dm: &Rc<Mutex<DocumentManager>>) -> Option<Self> {
		let dm = dm.try_lock().ok()?;
		let has_recent_documents = dm.config.try_lock().ok()?.has_recent_documents();
		Some(Self {
			has_document: dm.tab_count() > 0,
			has_recently_closed: dm.has_recently_closed(),
			has_recent_documents,
		})
	}

	pub const fn allows(self, enable: Enable) -> bool {
		match enable {
			Enable::Always => true,
			Enable::HasDocument => self.has_document,
			Enable::HasRecentlyClosed => self.has_recently_closed,
			Enable::HasRecentDocuments => self.has_recent_documents,
		}
	}
}

/// What the command with menu id `id` is missing, or `None` if it can run.
pub fn missing(id: i32, availability: Availability) -> Option<Enable> {
	let needs = requirement(id);
	(!availability.allows(needs)).then_some(needs)
}

/// The one message for a missing document is shared by every command that needs one; the other two are different situations with their own wording.
pub fn message(missing: Enable) -> String {
	match missing {
		// TRANSLATORS: Announced when a command that works on the open document is used while no document is open
		Enable::HasDocument => t("No document is open."),
		// TRANSLATORS: Announced when Reopen Last Closed is used and no closed document is left to reopen
		Enable::HasRecentlyClosed => t("No recently closed documents."),
		// TRANSLATORS: Announced when Clear Recent Documents is used while the Recent Documents list is empty
		Enable::HasRecentDocuments => t("No recent documents."),
		Enable::Always => String::new(),
	}
}

/// For a handler that finds no document where its menu item should have kept it from running, so its message is the shortcut's.
pub fn no_document() -> String {
	message(Enable::HasDocument)
}

/// What the shortcut for the command with menu id `id` is missing right now, if anything. A shortcut that can run is left alone, so nothing changes while a document is open.
pub fn unavailable(id: i32, dm: &Rc<Mutex<DocumentManager>>) -> Option<Enable> {
	Availability::read(dm).and_then(|availability| missing(id, availability))
}

/// For [`is_document_key`] keys, which have no menu id to ask about.
pub fn missing_document(dm: &Rc<Mutex<DocumentManager>>) -> Option<Enable> {
	Availability::read(dm).filter(|availability| !availability.has_document).map(|_| Enable::HasDocument)
}

/// From the keyboard, so it is spoken at once: no menu is closing for the focus chain to read over it.
pub fn announce(missing: Enable, live_region_label: StaticText) {
	announce_for_command(live_region_label, true, message(missing));
}

/// Keys that act on the open document without being in the shortcut table: switching tabs (Ctrl or Cmd with a digit, Ctrl+Tab, Ctrl+Page Up and Page Down) and Delete, which closes the tab it is pressed on. `ctrl` is wxWidgets' idea of it, which on macOS is Command.
///
/// On Windows Ctrl+Page Up and Page Down never get here: wxMSW's dialog navigation turns them into a window-change key and spends them before the char hook (`src/msw/window.cpp`, `MSWProcessMessage`), and wxDragon doesn't expose that event. They are listed for the platforms whose hook does see them.
pub fn is_document_key(key: i32, ctrl: bool, alt: bool, shift: bool) -> bool {
	tab_index_for_key(key, ctrl, alt, shift).is_some()
		|| (ctrl && !alt && matches!(key, WXK_TAB | WXK_PAGEUP | WXK_PAGEDOWN))
		|| (!ctrl && !alt && !shift && matches!(key, WXK_DELETE | WXK_NUMPAD_DELETE))
}

/// Whether a control of this wxWidgets class takes typed text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typing {
	No,
	Always,
	/// A text control is also what the reader is, read-only, so it is asked.
	IfEditable,
}

fn typing_in(class_name: &str) -> Typing {
	match class_name {
		"wxTextCtrl" => Typing::IfEditable,
		"wxComboBox" | "wxSearchCtrl" | "wxSpinCtrl" | "wxSpinCtrlDouble" | "wxStyledTextCtrl" | "wxRichTextCtrl" => {
			Typing::Always
		}
		_ => Typing::No,
	}
}

/// Whether `window`, the one a key was typed into, is a field the reader is typing in. A key typed there is theirs, never ours to announce over, so the shortcut and document keys step aside.
pub fn is_typing_in(window: Option<Window>) -> bool {
	let Some(window) = window else { return false };
	match window.get_class_name().as_deref().map(typing_in) {
		Some(Typing::Always) => true,
		Some(Typing::IfEditable) => window.as_widget::<TextCtrl>().is_some_and(|text| text.is_editable()),
		Some(Typing::No) | None => false,
	}
}

#[cfg(test)]
mod tests {
	use paperback_core::config::{ActionId, KeyChord, ShortcutsConfig};
	use rstest::rstest;

	use super::*;
	use crate::ui::{commands, menu_ids};

	const NOTHING: Availability =
		Availability { has_document: false, has_recently_closed: false, has_recent_documents: false };
	const DOCUMENT: Availability = Availability { has_document: true, ..NOTHING };

	fn id(action: ActionId) -> i32 {
		menu_ids::action_to_menu_id(action)
	}

	/// Spelled out once per action with no catch-all arm, so a new `ActionId` does not compile until someone decides what it needs, and a wrong decision in `menu::requirement` fails the test below.
	fn needs(action: ActionId) -> Enable {
		use ActionId as A;
		match action {
			A::Open
			| A::OpenFromUrl
			| A::ScanDocument
			| A::ShowAllRecentDocuments
			| A::Exit
			| A::ToggleWordWrap
			| A::ToggleFullScreen
			| A::IncreaseAudioSeekAmount
			| A::DecreaseAudioSeekAmount
			| A::Options
			| A::SleepTimer
			| A::CustomizeShortcuts
			| A::About
			| A::ViewHelpBrowser
			| A::ViewHelpPaperback
			| A::CheckForUpdates
			| A::Donate
			| A::ReportProblem => Enable::Always,
			A::ReopenLastClosed => Enable::HasRecentlyClosed,
			A::ClearRecentDocuments => Enable::HasRecentDocuments,
			A::ScanMorePages
			| A::SaveScanAs
			| A::Close
			| A::CloseAll
			| A::Reload
			| A::Versions
			| A::NextVersion
			| A::PreviousVersion
			| A::Find
			| A::FindNext
			| A::FindPrevious
			| A::GoToLine
			| A::GoToPercent
			| A::GoToPage
			| A::GoBack
			| A::GoForward
			| A::AnnouncePercent
			| A::SetTemporaryBookmark
			| A::JumpToTemporaryBookmark
			| A::PreviousSection
			| A::NextSection
			| A::PreviousHeading
			| A::NextHeading
			| A::PreviousHeading1
			| A::NextHeading1
			| A::PreviousHeading2
			| A::NextHeading2
			| A::PreviousHeading3
			| A::NextHeading3
			| A::PreviousHeading4
			| A::NextHeading4
			| A::PreviousHeading5
			| A::NextHeading5
			| A::PreviousHeading6
			| A::NextHeading6
			| A::PreviousPage
			| A::NextPage
			| A::PreviousBookmark
			| A::NextBookmark
			| A::PreviousNote
			| A::NextNote
			| A::JumpToAllBookmarks
			| A::JumpToBookmarksOnly
			| A::JumpToNotesOnly
			| A::ViewNoteText
			| A::PreviousLink
			| A::NextLink
			| A::PreviousImage
			| A::NextImage
			| A::PreviousFigure
			| A::NextFigure
			| A::PreviousTable
			| A::NextTable
			| A::PreviousFormula
			| A::NextFormula
			| A::PreviousSeparator
			| A::NextSeparator
			| A::PreviousList
			| A::NextList
			| A::PreviousListItem
			| A::NextListItem
			| A::ContainerStart
			| A::ContainerEnd
			| A::WordCount
			| A::DocumentInfo
			| A::TableOfContents
			| A::ElementsList
			| A::RevealFileInFolder
			| A::OpenInWebView
			| A::ViewSource
			| A::ToggleBookmark
			| A::BookmarkWithNote
			| A::SetSelectionStart
			| A::CopyFromSelectionStart
			| A::JumpToSelectionStart
			| A::ExpandSelection
			| A::ReduceSelection
			| A::ReadSelection
			| A::PlayPauseAudio
			| A::GoToAudioTime
			| A::AnnounceChapterProgress
			| A::SeekAudioForward
			| A::SeekAudioBackward
			| A::IncreaseAudioSpeed
			| A::DecreaseAudioSpeed
			| A::IncreaseAudioVolume
			| A::DecreaseAudioVolume
			| A::BatchOcr
			| A::RecognizeCurrentPage
			| A::ImportDocumentData
			| A::ExportDocumentData
			| A::ExportNotesAndBookmarks
			| A::ExportToPlainText
			| A::ExportToHtml
			| A::ExportToMarkdown
			| A::ExportSelection => Enable::HasDocument,
		}
	}

	/// Every combination of what the app can have, so the answer is checked in each state rather than in a few.
	fn every_state() -> impl Iterator<Item = Availability> {
		(0..8).map(|bits| Availability {
			has_document: bits & 1 != 0,
			has_recently_closed: bits & 2 != 0,
			has_recent_documents: bits & 4 != 0,
		})
	}

	#[test]
	fn every_action_is_held_to_what_it_needs() {
		for &action in ActionId::all() {
			assert_eq!(requirement(id(action)), needs(action), "{action:?}");
		}
	}

	#[test]
	fn every_action_is_missing_exactly_what_it_needs_in_every_state() {
		for &action in ActionId::all() {
			for state in every_state() {
				let expected = (!state.allows(needs(action))).then_some(needs(action));
				assert_eq!(missing(id(action), state), expected, "{action:?} with {state:?}");
			}
		}
	}

	/// The table's own declaration and the classification above are separate statements of the same fact.
	#[test]
	fn the_command_table_agrees() {
		for command in commands::COMMANDS {
			assert_eq!(command.enable, needs(command.action), "{:?}", command.action);
			assert_eq!(requirement(command.id()), command.enable, "{:?}", command.action);
		}
	}

	#[test]
	fn the_reader_can_do_without_a_document_for_what_needs_none() {
		for &action in ActionId::all().iter().filter(|&&action| needs(action) == Enable::Always) {
			for state in every_state() {
				assert_eq!(missing(id(action), state), None, "{action:?} with {state:?}");
			}
		}
	}

	/// Ctrl+Shift+T reopens a document, so it needs one to have been closed, not one to be open.
	#[test]
	fn reopen_needs_a_closed_document_whether_or_not_one_is_open() {
		let reopen = id(ActionId::ReopenLastClosed);
		assert_eq!(missing(reopen, NOTHING), Some(Enable::HasRecentlyClosed));
		assert_eq!(missing(reopen, DOCUMENT), Some(Enable::HasRecentlyClosed));
		assert_eq!(missing(reopen, Availability { has_recently_closed: true, ..NOTHING }), None);
	}

	#[test]
	fn clear_recent_documents_needs_a_recent_document() {
		let clear = id(ActionId::ClearRecentDocuments);
		assert_eq!(missing(clear, DOCUMENT), Some(Enable::HasRecentDocuments));
		assert_eq!(missing(clear, Availability { has_recent_documents: true, ..NOTHING }), None);
	}

	/// Open, close, reopen: what a shortcut says follows the state at that moment, not an earlier one.
	#[test]
	fn the_answer_follows_a_document_being_opened_closed_and_reopened() {
		let find = id(ActionId::Find);
		let reopen = id(ActionId::ReopenLastClosed);
		let empty = NOTHING;
		let open = DOCUMENT;
		let closed = Availability { has_recently_closed: true, ..NOTHING };
		let reopened = DOCUMENT;
		assert_eq!(missing(find, empty), Some(Enable::HasDocument));
		assert_eq!(missing(find, open), None);
		assert_eq!(missing(find, closed), Some(Enable::HasDocument));
		assert_eq!(missing(reopen, closed), None);
		assert_eq!(missing(find, reopened), None);
		assert_eq!(missing(reopen, reopened), Some(Enable::HasRecentlyClosed));
	}

	#[test]
	fn copy_and_select_all_need_a_document() {
		for stock in [menu_ids::COPY, menu_ids::SELECT_ALL] {
			assert_eq!(missing(stock, NOTHING), Some(Enable::HasDocument));
			assert_eq!(missing(stock, DOCUMENT), None);
		}
	}

	/// What a reader's own chord runs is what the shortcut table says it runs, whatever the default was.
	/// `matches` takes either Control or Command for `ctrl`, so chords on the Mac's own Control key, such as Control+Command+F, are left out.
	fn action_for_chord(shortcuts: &ShortcutsConfig, key: i32, ctrl: bool, alt: bool, shift: bool) -> Option<ActionId> {
		shortcuts
			.chords()
			.into_iter()
			.find(|(_, chord)| !chord.raw_ctrl && chord.matches(key, ctrl, alt, shift))
			.map(|(action, _)| action)
	}

	#[test]
	fn a_chord_the_reader_binds_is_held_to_the_command_it_runs() {
		let mut shortcuts = ShortcutsConfig::default();
		let h = i32::from(b'H');
		assert_eq!(action_for_chord(&shortcuts, h, true, false, true), None, "Ctrl+Shift+H starts unbound");
		shortcuts.set_chord(ActionId::WordCount, Some(KeyChord::new(true, false, true, "H")));
		let bound = action_for_chord(&shortcuts, h, true, false, true).expect("bound now");
		assert_eq!(bound, ActionId::WordCount);
		assert_eq!(missing(id(bound), NOTHING), Some(Enable::HasDocument));
		// A command that needs nothing stays free on a chord that used to belong to one that did.
		shortcuts.set_chord(ActionId::Options, Some(KeyChord::new(true, false, true, "H")));
		shortcuts.set_chord(ActionId::WordCount, None);
		let rebound = action_for_chord(&shortcuts, h, true, false, true).expect("bound now");
		assert_eq!(rebound, ActionId::Options);
		assert_eq!(missing(id(rebound), NOTHING), None);
	}

	#[test]
	fn an_unbound_command_has_no_shortcut_to_announce() {
		let mut shortcuts = ShortcutsConfig::default();
		shortcuts.set_chord(ActionId::Find, None);
		assert_eq!(action_for_chord(&shortcuts, i32::from(b'F'), true, false, false), None);
	}

	#[rstest]
	#[case::ctrl_1(i32::from(b'1'))]
	#[case::ctrl_5(i32::from(b'5'))]
	#[case::ctrl_9(i32::from(b'9'))]
	#[case::ctrl_numpad_1(WXK_NUMPAD1)]
	#[case::ctrl_numpad_9(WXK_NUMPAD9)]
	#[case::ctrl_tab(WXK_TAB)]
	#[case::ctrl_page_up(WXK_PAGEUP)]
	#[case::ctrl_page_down(WXK_PAGEDOWN)]
	fn the_keys_that_switch_tabs_are_document_keys(#[case] key: i32) {
		assert!(is_document_key(key, true, false, false), "Ctrl+{key}");
	}

	#[rstest]
	#[case::ctrl_shift_tab(WXK_TAB, true, false, true, true)]
	#[case::delete(WXK_DELETE, false, false, false, true)]
	#[case::numpad_delete(WXK_NUMPAD_DELETE, false, false, false, true)]
	#[case::ctrl_zero(i32::from(b'0'), true, false, false, false)]
	#[case::a_bare_digit_is_a_heading_shortcut(i32::from(b'1'), false, false, false, false)]
	#[case::alt_digit(i32::from(b'1'), false, true, false, false)]
	#[case::ctrl_alt_digit(i32::from(b'1'), true, true, false, false)]
	#[case::ctrl_shift_digit(i32::from(b'1'), true, false, true, false)]
	#[case::bare_tab_moves_focus(WXK_TAB, false, false, false, false)]
	#[case::alt_tab_is_the_systems(WXK_TAB, false, true, false, false)]
	#[case::ctrl_delete_deletes_a_word(WXK_DELETE, true, false, false, false)]
	#[case::shift_delete(WXK_DELETE, false, false, true, false)]
	#[case::a_letter(i32::from(b'H'), true, false, false, false)]
	fn only_those_exact_keys_are_document_keys(
		#[case] key: i32,
		#[case] ctrl: bool,
		#[case] alt: bool,
		#[case] shift: bool,
		#[case] expected: bool,
	) {
		assert_eq!(is_document_key(key, ctrl, alt, shift), expected);
	}

	#[rstest]
	#[case::text_field("wxTextCtrl", Typing::IfEditable)]
	#[case::combo_box("wxComboBox", Typing::Always)]
	#[case::search_box("wxSearchCtrl", Typing::Always)]
	#[case::spin_box("wxSpinCtrl", Typing::Always)]
	#[case::notebook("wxNotebook", Typing::No)]
	#[case::list("wxListBox", Typing::No)]
	#[case::button("wxButton", Typing::No)]
	#[case::label("wxStaticText", Typing::No)]
	#[case::frame("wxFrame", Typing::No)]
	fn controls_are_told_apart_by_whether_they_take_typing(#[case] class: &str, #[case] expected: Typing) {
		assert_eq!(typing_in(class), expected);
	}

	#[test]
	fn the_messages_are_distinct_and_the_document_one_is_the_requested_text() {
		let messages =
			[message(Enable::HasDocument), message(Enable::HasRecentlyClosed), message(Enable::HasRecentDocuments)];
		assert_eq!(messages[0], "No document is open.");
		assert_eq!(messages[1], "No recently closed documents.");
		assert_eq!(messages[2], "No recent documents.");
		assert_eq!(message(Enable::Always), "");
	}
}
