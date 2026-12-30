use rstest::{fixture, rstest};

use super::*;
use crate::{
	parser::epub::fixture::{self, ENGLISH, GERMAN, files},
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
