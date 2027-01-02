use std::fs;

use super::*;
use crate::{export::brf::BrfOptions, util::test_support::TempDir};

/// "the" spelled out, which contracted braille never does, so translating the print again would change it.
const SPELLED_OUT: &str = "  ,A CAT SAT ON THE MAT4";

fn open(path: &str, forced_extension: &str, keep_braille: bool) -> DocumentSession {
	let settings = ParseSettings { keep_braille, ..ParseSettings::default() };
	DocumentSession::new(path, "", forced_extension, settings).unwrap()
}

#[test]
fn a_braille_book_is_exported_in_its_own_braille() {
	let dir = TempDir::new("session-brf");
	for (name, forced_extension) in [("cat.brf", ""), ("cat.txt", "brf")] {
		let path = dir.join_str(name);
		fs::write(&path, format!("{SPELLED_OUT}\r\n")).unwrap();
		for keep_braille in [false, true] {
			let session = open(&path, forced_extension, keep_braille);
			assert!(session.is_from_braille());
			let brf = session.to_brf(forced_extension, &BrfOptions::default()).unwrap();
			assert_eq!(brf.text.lines().next(), Some(SPELLED_OUT), "{name}, keeping braille: {keep_braille}");
			assert!(!brf.coverage.is_wrong_table());
		}
	}
}

#[test]
fn print_is_translated_with_the_table_and_page_size_asked_for() {
	let session = DocumentSession::from_text("the cat sat on the mat");
	assert!(!session.is_from_braille());
	let line = |options: BrfOptions| session.to_brf("", &options).unwrap().text.lines().next().unwrap().to_owned();
	assert_eq!(line(BrfOptions::default()), "  ! CAT SAT ON ! MAT");
	assert_eq!(line(BrfOptions { table: "en-ueb-g1.ctb", ..BrfOptions::default() }), "  THE CAT SAT ON THE MAT");
	assert_eq!(line(BrfOptions { cells_per_line: 12, ..BrfOptions::default() }), "  ! CAT SAT");
}

#[test]
fn a_braille_book_that_has_gone_is_not_exported_from_its_print() {
	let dir = TempDir::new("session-brf-gone");
	let path = dir.join_str("cat.brf");
	fs::write(&path, SPELLED_OUT).unwrap();
	let session = open(&path, "", false);
	fs::remove_file(&path).unwrap();
	assert!(session.to_brf("", &BrfOptions::default()).is_err());
}
