#![cfg(target_os = "windows")]

mod common;

use std::{thread, time::Duration};

use common::Notifications;
use paperback_core::config::{ActionId, ConfigData, KeyChord};
use windows::Win32::UI::Accessibility::NotificationProcessing_ImportantMostRecent as IMPORTANT;

const NO_DOCUMENT: &str = "No document is open.";
const NOTHING_TO_REOPEN: &str = "No recently closed documents.";
/// Long enough for a second announcement from the same key press to have arrived.
const SETTLE: Duration = Duration::from_millis(1200);

fn empty_window(name: &str) -> (common::App, Notifications) {
	empty_window_with(name, |_| {})
}

fn empty_window_with(name: &str, configure: impl FnOnce(&mut ConfigData)) -> (common::App, Notifications) {
	let app = common::launch_without_document_with(name, configure);
	common::main_window(app.pid);
	// The window takes the keyboard focus a moment after it exists, longer on a cold start.
	common::wait_for_focus(app.pid, Duration::from_secs(60), |_, _| true);
	thread::sleep(Duration::from_secs(2));
	let notifications = Notifications::listen(app.pid);
	(app, notifications)
}

/// One press, one announcement: a duplicate from a second handler would turn up as a second unread copy.
fn expect_once(notifications: &Notifications, press: impl FnOnce(), message: &str) {
	press();
	notifications.wait_for(message, IMPORTANT);
	assert_eq!(notifications.count_after(message, SETTLE), 0, "{message:?} was announced more than once");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn shortcuts_that_need_a_document_say_so_once_each() {
	let (_app, notifications) = empty_window("no-document-shortcuts");
	expect_once(&notifications, || common::press_ctrl('F'), NO_DOCUMENT);
	expect_once(&notifications, || common::press_ctrl('T'), NO_DOCUMENT);
	expect_once(&notifications, || common::press_ctrl('G'), NO_DOCUMENT);
	expect_once(&notifications, || common::press_ctrl('P'), NO_DOCUMENT);
	// Plain navigation keys have nothing to type into with no document, so they are shortcuts too.
	expect_once(&notifications, || common::press('H'), NO_DOCUMENT);
}

/// Ctrl+Shift+H is bound to nothing until a reader binds it, and then it is a shortcut like any other.
/// Every press is checked on its own, after a wait for a late second copy, so a handler that answers twice cannot hide behind a neighbouring press.
#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_long_mixed_run_of_presses_gets_one_announcement_each() {
	let (_app, notifications) = empty_window("no-document-mixed-run");
	for _ in 0..3 {
		expect_once(&notifications, || common::press_ctrl('F'), NO_DOCUMENT);
		expect_once(&notifications, || common::press_ctrl('G'), NO_DOCUMENT);
		expect_once(&notifications, || common::press_ctrl('1'), NO_DOCUMENT);
		expect_once(&notifications, || common::press('H'), NO_DOCUMENT);
		expect_once(&notifications, common::delete_key, NO_DOCUMENT);
		expect_once(&notifications, common::ctrl_tab, NO_DOCUMENT);
		expect_once(&notifications, || common::press_ctrl_shift('T'), NOTHING_TO_REOPEN);
	}
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_shortcut_the_reader_bound_says_so_and_an_unbound_one_stays_silent() {
	let (_app, notifications) = empty_window_with("no-document-custom-chord", |config| {
		config.app.shortcuts.set_chord(ActionId::WordCount, Some(KeyChord::new(true, false, true, "H")));
	});
	expect_once(&notifications, || common::press_ctrl_shift('H'), NO_DOCUMENT);
	common::press_ctrl_shift('J');
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0, "Ctrl+Shift+J is bound to nothing");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn the_same_shortcut_announces_every_time_it_is_pressed() {
	let (_app, notifications) = empty_window("no-document-repeated");
	for _ in 0..3 {
		expect_once(&notifications, || common::press_ctrl('F'), NO_DOCUMENT);
	}
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn reopening_with_nothing_closed_says_so_rather_than_that_no_document_is_open() {
	let (_app, notifications) = empty_window("no-document-reopen");
	expect_once(&notifications, || common::press_ctrl_shift('T'), NOTHING_TO_REOPEN);
	assert_eq!(notifications.count_after(NO_DOCUMENT, Duration::ZERO), 0);
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn shortcuts_that_need_no_document_still_run() {
	let (app, notifications) = empty_window("no-document-settings");
	common::press_ctrl_punctuation(',');
	assert!(common::window_appears(app.pid, "Settings", Duration::from_secs(10)), "Ctrl+, did not open Settings");
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0, "Settings is not a document command");
	common::escape();
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn with_a_document_open_the_shortcuts_run_and_stay_quiet() {
	let app = common::launch("no-document-open");
	common::wait_for_reader_focus(app.pid);
	let notifications = Notifications::listen(app.pid);
	common::press_ctrl('F');
	assert!(common::window_appears(app.pid, "Find", Duration::from_secs(10)), "Ctrl+F did not open Find");
	common::escape();
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0);
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn closing_the_last_document_and_opening_it_again_switch_the_announcement() {
	let app = common::launch("no-document-close-reopen");
	common::wait_for_reader_focus(app.pid);
	let notifications = Notifications::listen(app.pid);
	common::ctrl_f4();
	// Closing announces the document it closed; what is asked for is what the next shortcut says.
	thread::sleep(Duration::from_secs(2));
	expect_once(&notifications, || common::press_ctrl('F'), NO_DOCUMENT);
	common::press_ctrl_shift('T');
	common::wait_for_reader_focus(app.pid);
	common::press_ctrl('F');
	assert!(common::window_appears(app.pid, "Find", Duration::from_secs(10)), "Ctrl+F did not open Find");
	common::escape();
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0, "announced again once the document was back");
}

/// Tabs are switched and closed by keys that are not in the shortcut table, so they have their own path to the same message.
macro_rules! tab_key_says_so_once {
	($name:ident, $press:expr) => {
		#[test]
		#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
		fn $name() {
			let (_app, notifications) = empty_window(stringify!($name));
			expect_once(&notifications, $press, NO_DOCUMENT);
		}
	};
}

tab_key_says_so_once!(ctrl_1_says_so_once, || common::press_ctrl('1'));
tab_key_says_so_once!(ctrl_9_says_so_once, || common::press_ctrl('9'));
tab_key_says_so_once!(ctrl_tab_says_so_once, common::ctrl_tab);
tab_key_says_so_once!(delete_says_so_once, common::delete_key);

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn with_a_document_open_the_tab_keys_stay_quiet() {
	let app = common::launch("no-document-tab-keys-open");
	common::wait_for_reader_focus(app.pid);
	let notifications = Notifications::listen(app.pid);
	common::press_ctrl('1');
	common::ctrl_tab();
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0);
}

/// A dialog is its own window, so its fields and its own Ctrl+Tab are never the main window's to answer.
#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn keys_typed_in_a_dialog_with_no_document_open_are_left_alone() {
	let (app, notifications) = empty_window("no-document-dialog-keys");
	common::press_ctrl_punctuation(',');
	assert!(common::window_appears(app.pid, "Settings", Duration::from_secs(10)), "Ctrl+, did not open Settings");
	thread::sleep(Duration::from_secs(1));
	common::press_ctrl('A');
	common::press_ctrl('C');
	common::press('H');
	common::ctrl_tab();
	common::press_ctrl('1');
	assert_eq!(notifications.count_after(NO_DOCUMENT, SETTLE), 0, "a key meant for Settings was announced");
	common::escape();
}
