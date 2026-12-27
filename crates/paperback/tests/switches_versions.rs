#![cfg(target_os = "windows")]

mod common;

use std::{thread, time::Duration};

use common::{App, Notifications, fixture};

const TIMEOUT: Duration = Duration::from_secs(30);

fn launch(test_name: &str) -> App {
	let app = common::launch_on(test_name, fixture::write_versions, |_| {});
	common::wait_for_reader_focus(app.pid);
	common::wait_for_title(app.pid, &title(fixture::ENGLISH_TITLE));
	app
}

fn title(document: &str) -> String {
	format!("{document} - Paperback")
}

fn window_title(app: &App) -> String {
	common::main_window(app.pid).get_name().unwrap_or_default()
}

/// Presses Read on the version `down` places below the one being read.
fn read_from_list(app: &App, down: usize) {
	common::ctrl_f8();
	common::wait_for_focus(app.pid, TIMEOUT, |control_type, name| !common::is_reader(control_type, name));
	for _ in 0..down {
		common::arrow_down();
		thread::sleep(Duration::from_millis(50));
	}
	common::enter();
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn the_list_closes_once_the_version_chosen_can_be_read() {
	let app = launch("reads-chosen-version");
	read_from_list(&app, 1);
	common::wait_for_focus(app.pid, TIMEOUT, common::is_reader);
	assert_eq!(window_title(&app), title(fixture::DUTCH_TITLE));
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn cancelling_while_the_version_chosen_is_read_stays_with_the_old_one() {
	let app = launch("cancels-chosen-version");
	read_from_list(&app, 1);
	thread::sleep(Duration::from_millis(300));
	common::escape();
	common::wait_for_focus(app.pid, TIMEOUT, common::is_reader);
	thread::sleep(Duration::from_secs(10));
	assert_eq!(window_title(&app), title(fixture::ENGLISH_TITLE));
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_version_that_cannot_be_read_is_told_and_the_old_one_stays() {
	let app = launch("chooses-unreadable-version");
	let notifications = Notifications::listen(app.pid);
	read_from_list(&app, 2);
	notifications.wait_for_prefix("That version can't be read.", TIMEOUT);
	common::wait_for_focus(app.pid, TIMEOUT, common::is_reader);
	assert_eq!(window_title(&app), title(fixture::ENGLISH_TITLE));
}
