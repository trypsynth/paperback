use rstest::rstest;

use super::{
	fixture::{DUTCH, ENGLISH, GERMAN, files, write},
	*,
};
use crate::{
	document::{Document, ParserContext, Renditions},
	parser::{Parser, epub::EpubParser},
	util::test_support::TempDir,
};

fn read(path: &str, rendition: Option<&str>) -> Document {
	let context = ParserContext { rendition: rendition.map(str::to_string), ..ParserContext::new(path.to_string()) };
	EpubParser.parse(&context).expect("parse the book")
}

fn renditions(document: &Document) -> &Renditions {
	document.renditions.as_ref().expect("several renditions")
}

/// What each mapped place is on, to the end of its line.
fn mapped_text(document: &Document) -> Vec<Option<&str>> {
	let places = renditions(document).places.iter();
	places.map(|place| document.buffer.text((*place)?..document.buffer.end()).lines().next()).collect()
}

#[test]
fn a_book_lists_its_renditions_and_opens_in_the_first() {
	let dir = TempDir::new("renditions-list");
	let document = read(&write(&dir, &files()), None);
	let all = &renditions(&document).all;
	assert_eq!(all.iter().map(|one| one.path.as_str()).collect::<Vec<_>>(), [ENGLISH, DUTCH, GERMAN]);
	assert_eq!(
		all.iter().map(|one| one.label.as_str()).collect::<Vec<_>>(),
		["Mill, English", "Molen, Nederlands", "Die Mühle"]
	);
	assert_eq!(all[1].language.as_deref(), Some("nl"));
	assert_eq!(document.rendition().map(|one| one.path.as_str()), Some(ENGLISH));
	assert_eq!(document.title, "The Mill");
}

#[rstest]
#[case(Some(DUTCH), "De molen")]
#[case(Some(GERMAN), "Die Mühle")]
#[case(Some("EPUB/gone.opf"), "The Mill")]
fn a_book_opens_in_the_rendition_asked_for(#[case] asked: Option<&str>, #[case] title: &str) {
	let dir = TempDir::new("renditions-ask");
	assert_eq!(read(&write(&dir, &files()), asked).title, title);
}

#[test]
fn a_book_with_one_rendition_lists_none() {
	let dir = TempDir::new("renditions-one");
	let mut files = files();
	files[0].1 = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="EPUB/nl.opf" media-type="application/oebps-package+xml"/><rootfile full-path="mill.pdf" media-type="application/pdf"/></rootfiles></container>"#.to_string();
	let document = read(&write(&dir, &files), None);
	assert!(document.renditions.is_none());
	assert_eq!(document.title, "De molen");
}

#[rstest]
#[case(ENGLISH, ["The Mill", "The mill turns.", "The miller sings.", "Rain falls.", "The River", "The river runs."])]
#[case(DUTCH, ["De molen", "De molen draait.", "De molenaar zingt en het regent.", "De molenaar zingt en het regent.", "De rivier", "De rivier stroomt."])]
#[case(GERMAN, ["Die Mühle", "Die Mühle dreht. Der Müller singt.", "Der Müller singt.", "Regen fällt.", "Der Fluss", "Der Fluss fließt."])]
fn every_mapped_place_is_found_in_each_rendition(#[case] rendition: &str, #[case] expected: [&str; 6]) {
	let dir = TempDir::new("renditions-map");
	let document = read(&write(&dir, &files()), Some(rendition));
	assert_eq!(mapped_text(&document), expected.map(Some));
	assert!(document.id_positions.keys().all(|id| !id.contains(MARK)), "{:?}", document.id_positions);
}

/// The manifest item in each package has the id of the page's own `itemref`, or of no element at all.
#[rstest]
#[case("one")]
#[case("gone")]
fn a_page_is_found_by_its_number_when_its_id_is_not_that_of_an_itemref(#[case] id: &str) {
	let dir = TempDir::new("renditions-assertion");
	let mut files = files();
	files[1].1 = files[1].1.replace("epubcfi(/6/2!", &format!("epubcfi(/6/2[{id}]!"));
	let document = read(&write(&dir, &files), Some(ENGLISH));
	assert_eq!(mapped_text(&document)[..2], [Some("The Mill"), Some("The mill turns.")]);
}

#[test]
fn finding_places_leaves_the_text_as_it_is() {
	let dir = TempDir::new("renditions-text");
	let mut files = files();
	let mapped = read(&write(&dir, &files), Some(GERMAN)).buffer.content;
	files.remove(1);
	let document = read(&write(&dir, &files), Some(GERMAN));
	assert_eq!(document.buffer.content, mapped);
	assert!(renditions(&document).places.is_empty());
}

#[test]
fn a_mapping_that_is_not_xml_leaves_the_book_readable() {
	let dir = TempDir::new("renditions-broken");
	let mut files = files();
	files[1].1 = "<html><body><nav></body>".to_string();
	let document = read(&write(&dir, &files), Some(DUTCH));
	assert_eq!(document.title, "De molen");
	assert!(renditions(&document).places.is_empty());
}

#[test]
fn a_place_a_rendition_does_not_have_is_unknown() {
	let dir = TempDir::new("renditions-gap");
	let mut files = files();
	files[1].1 = files[1].1.replace(r#"<li><a href="nl.opf#epubcfi(/6/2!/4/4[v1])"/></li>"#, "");
	let document = read(&write(&dir, &files), Some(DUTCH));
	assert_eq!(mapped_text(&document)[..3], [Some("De molen"), None, Some("De molenaar zingt en het regent.")]);
}

#[test]
fn renditions_with_the_same_name_are_told_apart() {
	let dir = TempDir::new("renditions-names");
	let mut files = files();
	files[0].1 = files[0].1.replace(r#" rendition:label="Mill, English""#, "");
	files[4].1 = files[4].1.replace("Die Mühle", "The Mill");
	let document = read(&write(&dir, &files), None);
	assert_eq!(
		renditions(&document).all.iter().map(|one| one.label.as_str()).collect::<Vec<_>>(),
		["The Mill (EPUB/en.opf)", "Molen, Nederlands", "The Mill (EPUB/de.opf)"]
	);
}
