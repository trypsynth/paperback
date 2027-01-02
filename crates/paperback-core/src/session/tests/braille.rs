use std::{fs, sync::Arc};

use super::*;
use crate::{
	export::{brf::BrfOptions, ebraille::BookDetails},
	ffi_config::ConfigManagerFfi,
	parser::braille::DEFAULT_TABLE,
	session::braille::{BrailleExportChoices, BrailleFormat, braille_export_tables, missing_book_detail},
	util::test_support::TempDir,
};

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

fn choices(session: &Arc<DocumentSession>, config: &ConfigManagerFfi, format: BrailleFormat) -> BrailleExportChoices {
	config.braille_export_choices(format, Arc::clone(session))
}

#[test]
fn a_phone_exports_either_format_from_what_it_was_given_to_start_from() {
	let config = ConfigManagerFfi::in_memory();
	let session = Arc::new(DocumentSession::from_text("the cat sat on the mat"));
	let brf = choices(&session, &config, BrailleFormat::Brf);
	assert_eq!((brf.cells_per_line, brf.lines_per_page), (40, 25));
	let export = session.export_braille_ffi(BrailleFormat::Brf, brf).unwrap();
	assert!(export.bytes.starts_with(b"  ! CAT SAT ON ! MAT"));
	assert!(!export.is_wrong_table);
	let mut ebraille = choices(&session, &config, BrailleFormat::Ebraille);
	assert!(ebraille.details.is_complete);
	ebraille.details = BookDetails {
		title: " The Cat ".to_owned(),
		author: "A. Cat".to_owned(),
		copyright_date: "2004 ".to_owned(),
		producer: "Quiet Press".to_owned(),
		is_complete: true,
	};
	assert_eq!(missing_book_detail(ebraille.details.clone()), None);
	assert!(session.export_braille_ffi(BrailleFormat::Ebraille, ebraille).unwrap().bytes.starts_with(b"PK"));
}

#[test]
fn a_phone_starts_from_its_last_export() {
	let config = ConfigManagerFfi::in_memory();
	let session = Arc::new(DocumentSession::from_text("the cat sat on the mat"));
	let mut chosen = choices(&session, &config, BrailleFormat::Brf);
	chosen.table = "fr-bfu-g2.ctb".to_owned();
	chosen.cells_per_line = 20;
	config.remember_braille_export(BrailleFormat::Brf, chosen.clone(), Arc::clone(&session));
	assert_eq!(choices(&session, &config, BrailleFormat::Brf), chosen);
	let mut book = choices(&session, &config, BrailleFormat::Ebraille);
	assert_eq!(book.table, "fr-bfu-g2.ctb");
	book.details.producer = "Quiet Press".to_owned();
	config.remember_braille_export(BrailleFormat::Ebraille, book, Arc::clone(&session));
	assert_eq!(choices(&session, &config, BrailleFormat::Ebraille).details.producer, "Quiet Press");
}

#[test]
fn a_phone_asks_no_table_of_a_book_in_braille() {
	let dir = TempDir::new("session-brf-phone");
	let path = dir.join_str("cat.brf");
	fs::write(&path, SPELLED_OUT).unwrap();
	let config = ConfigManagerFfi::in_memory();
	let session = Arc::new(open(&path, "", false));
	assert!(!session.asks_for_braille_table(BrailleFormat::Brf));
	let mut chosen = choices(&session, &config, BrailleFormat::Brf);
	chosen.table = "fr-bfu-g2.ctb".to_owned();
	let export = session.export_braille_ffi(BrailleFormat::Brf, chosen.clone()).unwrap();
	assert!(export.bytes.starts_with(SPELLED_OUT.as_bytes()));
	config.remember_braille_export(BrailleFormat::Brf, chosen, Arc::clone(&session));
	assert_eq!(choices(&session, &config, BrailleFormat::Brf).table, DEFAULT_TABLE);
	fs::remove_file(&path).unwrap();
	let choices = choices(&session, &config, BrailleFormat::Brf);
	assert!(session.export_braille_ffi(BrailleFormat::Brf, choices).is_err());
}

#[test]
fn every_table_a_phone_offers_has_a_name_and_ebraille_offers_only_codes_it_can_name() {
	let brf = braille_export_tables(BrailleFormat::Brf);
	let ebraille = braille_export_tables(BrailleFormat::Ebraille);
	assert!(brf.iter().all(|table| !table.label.is_empty()));
	assert!(ebraille.len() < brf.len());
	assert!(ebraille.iter().all(|table| brf.contains(table)));
}
