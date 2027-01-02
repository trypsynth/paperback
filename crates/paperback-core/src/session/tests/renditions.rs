use rstest::{fixture, rstest};

use super::*;
use crate::{
	parser::epub::fixture::{self, DUTCH, ENGLISH, GERMAN, files, on},
	util::test_support::TempDir,
};

fn open(rendition: &str) -> DocumentSession {
	fixture::open(&TempDir::new("session-renditions"), &files(), rendition)
}

#[fixture]
fn english() -> DocumentSession {
	open(ENGLISH)
}

#[rstest]
fn a_session_says_which_renditions_there_are(english: DocumentSession) {
	assert_eq!(english.renditions().len(), 3);
	assert_eq!(english.parsed().rendition(), english.renditions().first());
	assert_eq!(open(GERMAN).parsed().rendition(), english.renditions().last());
	assert_eq!(open("EPUB/gone.opf").parse_settings().rendition.as_deref(), Some("EPUB/gone.opf"));
	assert!(DocumentSession::from_text("one").renditions().is_empty());
}

#[test]
fn a_rendition_that_cannot_be_read_gives_way_to_the_one_that_suits() {
	let dir = TempDir::new("session-unreadable");
	let mut files = files();
	files[3].1 = "<package>".to_string();
	let settings = ParseSettings {
		rendition: Some(DUTCH.to_string()),
		rendition_language: Some("de".to_string()),
		..ParseSettings::default()
	};
	let session = DocumentSession::new(&fixture::write(&dir, &files), "", "", settings).unwrap();
	assert_eq!(session.title(), "Die Mühle");
	assert_eq!(session.parse_settings().rendition.as_deref(), Some(DUTCH));
}

#[rstest]
#[case::on(ENGLISH, &[], true, Some(DUTCH))]
#[case::back_round_the_start(ENGLISH, &[], false, Some(GERMAN))]
#[case::past_one(ENGLISH, &[DUTCH], true, Some(GERMAN))]
#[case::from_one_that_is_still_being_read(DUTCH, &[], true, Some(GERMAN))]
#[case::none_left(ENGLISH, &[DUTCH, GERMAN], true, None)]
#[case::from_one_there_is_not("EPUB/gone.opf", &[], true, None)]
fn the_apps_step_from_one_rendition_to_another(
	english: DocumentSession,
	#[case] from: &str,
	#[case] skipped: &[&str],
	#[case] forward: bool,
	#[case] expected: Option<&str>,
) {
	assert_eq!(english.rendition_ffi().as_ref(), english.renditions_ffi().first());
	let skipped = skipped.iter().map(ToString::to_string).collect();
	let beside = english.rendition_beside(from.to_string(), skipped, forward);
	assert_eq!(beside.map(|rendition| rendition.path).as_deref(), expected);
}

#[rstest]
fn a_caret_that_does_not_move_comes_back_where_it_was(english: DocumentSession) {
	let caret = on(&english, "falls");
	let mut dutch = open(DUTCH);
	let there = dutch.follow_rendition(&english, caret).unwrap();
	assert_eq!(there, on(&dutch, "De molenaar"));
	let mut german = open(GERMAN);
	let next = german.follow_rendition(&dutch, there).unwrap();
	assert_eq!(next, on(&german, "Regen"));
	assert_eq!(open(ENGLISH).follow_rendition(&german, next), Some(caret));
}

#[rstest]
fn a_place_goes_to_what_another_rendition_links_and_back_where_it_was(english: DocumentSession) {
	let place = on(&english, "falls");
	let dutch = open(DUTCH);
	let there = dutch.place_from(&english, place).unwrap();
	assert_eq!(there, on(&dutch, "De molenaar"));
	assert_eq!(open(ENGLISH).place_from(&dutch, there), Some(place));
}

#[rstest]
fn a_caret_that_moved_goes_on_from_there(english: DocumentSession) {
	let mut dutch = open(DUTCH);
	dutch.follow_rendition(&english, on(&english, "falls")).unwrap();
	let mut back = open(ENGLISH);
	assert_eq!(back.follow_rendition(&dutch, on(&dutch, "draait")), Some(on(&english, "The mill turns")));
}

#[rstest]
fn the_history_comes_along(mut english: DocumentSession) {
	english.set_history(&[on(&english, "sings"), on(&english, "runs")], 1);
	let mut german = open(GERMAN);
	german.follow_rendition(&english, DocPos::ZERO).unwrap();
	assert_eq!(german.get_history(), (&[on(&german, "Der Müller"), on(&german, "Der Fluss fließt")][..], 1));
}

#[rstest]
fn the_same_rendition_read_again_is_not_followed(english: DocumentSession) {
	assert_eq!(open(ENGLISH).follow_rendition(&english, on(&english, "falls")), None);
}
