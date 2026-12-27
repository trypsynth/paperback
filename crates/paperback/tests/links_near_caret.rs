//! In a document with thousands of links, a screen reader finds the ones it reads marked, and nothing gets slow.
#![cfg(target_os = "windows")]

mod common;

use std::{
	collections::VecDeque,
	thread,
	time::{Duration, Instant},
};

use common::{
	App, Notifications,
	fixture::{self, LINK_LINE, LINK_TEXT},
	reader::Reader,
};
use windows::Win32::UI::Accessibility::NotificationProcessing_ImportantMostRecent as IMPORTANT;

const LINKS: usize = 6000;
/// Enough text for only a part of it to be loaded.
const LINKS_IN_LARGE_BOOK: usize = 40_000;
/// Long enough for a jump to be over.
const SETTLED: Duration = Duration::from_secs(3);
/// Within this time of a caret move, the links around it are marked.
const MARKED: Duration = Duration::from_millis(100);
/// Shorter than it takes to move the marks to another part of the text.
const DURING_CHANGE: Duration = Duration::from_millis(20);
const QUICK: Duration = Duration::from_millis(500);
/// How far NVDA's Say All reads ahead of the caret.
const LINES_AHEAD: usize = 10;

fn open(test_name: &str, links: usize) -> (App, Reader) {
	let app = common::launch_on(test_name, |dir| fixture::write_links(dir, links), |_| {});
	common::wait_for_reader_focus(app.pid);
	(app, Reader::focused())
}

/// Whether the link in the line at `position` is one to a screen reader. `None` in a line without a link.
fn link_is_marked(reader: &Reader, position: i32) -> Option<bool> {
	let line = reader.line(position);
	let link = i32::try_from(LINK_LINE.find(LINK_TEXT)?).ok()?;
	(line.text == LINK_LINE).then(|| reader.says_link(line.start + link))
}

/// Reads as a screen reader's Say All does, some lines ahead of the caret, which follows line by line. Gives the lines whose link wasn't marked.
fn read_on(reader: &Reader, from: i32, lines: usize) -> Vec<i32> {
	let mut unmarked = Vec::new();
	let mut ahead = VecDeque::new();
	let mut next = reader.line(from).start;
	for _ in 0..lines {
		while ahead.len() < LINES_AHEAD {
			if link_is_marked(reader, next) == Some(false) {
				unmarked.push(next);
			}
			ahead.push_back(next);
			next += i32::try_from(reader.line(next).text.len()).expect("a short line") + 1;
		}
		reader.move_caret(ahead.pop_front().expect("a line"));
	}
	unmarked
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn moving_deep_in_the_text_is_quick() {
	let (_app, reader) = open("links-moving", LINKS_IN_LARGE_BOOK);
	common::ctrl_end();
	thread::sleep(SETTLED);
	reader.move_caret(reader.caret() - 200_000);
	thread::sleep(SETTLED);
	let slowest = (0..60)
		.map(|_| {
			let from = reader.caret();
			common::arrow_up();
			reader.wait_for_move(from)
		})
		.max()
		.expect("moves");
	assert!(slowest < QUICK, "a move took {slowest:?}");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn f5_is_quick_and_keeps_the_place() {
	let (app, reader) = open("links-f5", LINKS);
	common::press('H');
	common::press('H');
	let position = common::wait_for_status_prefix(app.pid, &format!("Line {}, ", LINKS + 2));
	let (caret, text) = (reader.caret(), common::reader_text(app.pid));
	let notifications = Notifications::listen(app.pid);
	let asked = Instant::now();
	common::f5();
	notifications.wait_for("Document reloaded.", IMPORTANT);
	let took = asked.elapsed();
	assert!(took < Duration::from_secs(1), "reloading took {took:?}");
	common::wait_for_status_prefix(app.pid, &position);
	assert_eq!(reader.caret(), caret);
	assert!(common::reader_text(app.pid) == text, "the text changed");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn jumping_is_quick_and_the_first_line_read_is_the_one_jumped_to() {
	let (_app, reader) = open("links-jumping", LINKS_IN_LARGE_BOOK);
	let mut slowest = Duration::ZERO;
	let mut wrong = Vec::new();
	let steps: [fn(); 2] = [common::arrow_down, common::arrow_up];
	let leaps: [fn(); 2] = [common::ctrl_end, common::ctrl_home];
	for jump in 0..6 {
		// Away from where the caret is while the text is replaced, onto a line with a link.
		steps[jump % 2]();
		thread::sleep(SETTLED);
		let from = reader.caret();
		if link_is_marked(&reader, from) != Some(true) {
			wrong.push(format!("jump {jump}: no link where it starts at {from}"));
		}
		leaps[jump % 2]();
		slowest = slowest.max(reader.wait_for_move(from));
		let read = || (reader.caret(), reader.line(reader.caret()).text);
		let first = read();
		thread::sleep(SETTLED);
		let settled = read();
		if first != settled {
			wrong.push(format!("jump {jump}: first {first:?}, then {settled:?}"));
		}
	}
	assert!(wrong.is_empty(), "{wrong:#?}");
	assert!(slowest < QUICK, "a jump took {slowest:?}");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn links_are_marked_wherever_the_caret_goes() {
	let (_app, reader) = open("links-anywhere", LINKS_IN_LARGE_BOOK);
	let mut unmarked = Vec::new();
	let mut check = |how: &str| {
		let caret = reader.caret();
		if link_is_marked(&reader, caret) != Some(true) {
			unmarked.push(format!("{how} at {caret}"));
		}
	};
	for _ in 0..40 {
		let from = reader.caret();
		common::page_down();
		reader.wait_for_move(from);
		check("Page Down");
	}
	let from = reader.caret();
	common::hold_arrow_down(200);
	reader.wait_for_move(from);
	thread::sleep(SETTLED);
	check("held arrow");
	for position in [300_000, 100_000, 250_000, 1000] {
		reader.move_caret(position);
		thread::sleep(MARKED);
		check("moved by a screen reader");
		thread::sleep(SETTLED);
	}
	for position in [300_000, 100_000] {
		reader.move_caret(position);
		thread::sleep(DURING_CHANGE);
	}
	thread::sleep(SETTLED);
	check("moved while the marks were changing");
	reader.move_caret(300_000);
	thread::sleep(SETTLED);
	check("moved back to where it was before the change");
	assert!(unmarked.is_empty(), "{unmarked:#?}");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn links_ahead_are_marked_while_reading_on() {
	let (_app, reader) = open("links-reading", LINKS_IN_LARGE_BOOK);
	assert_eq!(read_on(&reader, 0, 600), Vec::<i32>::new());
	// Near the end of the loaded text, where more is added.
	let end = reader.end();
	reader.move_caret(end - 40_000);
	common::wait_until(Duration::from_secs(60), || reader.end() != end, || "no text was added".to_owned());
	reader.move_caret(end - 10_000);
	thread::sleep(MARKED);
	assert_eq!(read_on(&reader, end - 10_000, 600), Vec::<i32>::new());
	assert!(reader.caret() > end, "read into the text that was added");
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn links_are_marked_again_after_changing_word_wrap() {
	let (app, reader) = open("links-word-wrap", LINKS);
	reader.move_caret(100_000);
	let notifications = Notifications::listen(app.pid);
	common::alt('V');
	common::press('O');
	notifications.wait_for_prefix("Word wrap", Duration::from_secs(10));
	thread::sleep(SETTLED);
	common::wait_for_reader_focus(app.pid);
	let reader = Reader::focused();
	assert_eq!(link_is_marked(&reader, reader.caret()), Some(true));
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn no_link_is_marked_with_the_setting_off() {
	let app = common::launch_on(
		"links-off",
		|dir| fixture::write_links(dir, LINKS),
		|config| {
			config.app.extra.insert("mark_links".to_owned(), false.into());
		},
	);
	common::wait_for_reader_focus(app.pid);
	let reader = Reader::focused();
	for position in [100, 100_000] {
		reader.move_caret(position);
		thread::sleep(SETTLED);
		assert_eq!(link_is_marked(&reader, position), Some(false));
	}
}
