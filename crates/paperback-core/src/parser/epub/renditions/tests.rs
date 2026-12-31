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

fn container(rootfiles: &[&str]) -> Container {
	let rootfile = |(index, attributes): (usize, &&str)| {
		format!(r#"<rootfile full-path="{index}.opf" media-type="application/oebps-package+xml" {attributes}/>"#)
	};
	let rootfiles = rootfiles.iter().enumerate().map(rootfile).collect::<Vec<_>>().concat();
	parse_container(&format!(
		r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:r="http://www.idpf.org/2013/rendition"><rootfiles>{rootfiles}</rootfiles></container>"#
	))
	.expect("parse the container")
}

#[rstest]
#[case::unmarked(&["", ""], 0)]
#[case::text(&["", r#"r:accessMode="textual""#], 1)]
#[case::text_among_others(&[r#"r:accessMode="visual""#, r#"r:accessMode="auditory textual""#], 1)]
#[case::pictures(&["", r#"r:accessMode="visual""#], 0)]
#[case::flowing(&[r#"r:layout="pre-paginated""#, r#"r:layout="reflowable""#], 1)]
#[case::pages(&["", r#"r:layout="pre-paginated""#], 0)]
#[case::the_last_that_suits(&["", r#"r:layout="reflowable""#, r#"r:layout="reflowable""#, r#"r:layout="pre-paginated""#], 2)]
#[case::every_condition(&["", r#"r:layout="reflowable" r:accessMode="visual""#], 0)]
#[case::default_that_does_not_suit(&[r#"r:layout="pre-paginated""#, r#"r:accessMode="visual""#], 0)]
#[case::label_is_no_condition(&["", r#"r:label="Large""#], 0)]
#[case::language(&[r#"r:language="en""#, r#"r:language="nl""#, r#"r:language="de""#], 1)]
#[case::language_with_a_region(&["", r#"r:language="NL-be""#, r#"r:language="nlx""#], 1)]
#[case::the_last_in_the_language(&[r#"r:language="nl""#, r#"r:language="nl""#], 1)]
#[case::never_by_itself(&[r#"r:language="nl""#, r#"r:language="nl" r:media="not all""#], 0)]
fn the_last_rendition_whose_conditions_all_hold_is_selected(#[case] rootfiles: &[&str], #[case] expected: usize) {
	assert_eq!(container(rootfiles).select(None, Some("nl_NL")), Some(expected));
}

#[rstest]
#[case::region("pt-BR", &["", r#"r:language="pt-BR""#, r#"r:language="pt-PT""#])]
#[case::another_region("pt_BR", &["", r#"r:language="pt-PT""#])]
#[case::region_that_cannot_be_read("nl-BE", &["", r#"r:language="nl""#, r#"r:language="nl-BE" r:layout="pre-paginated""#])]
#[case::simplified("zh_CN", &["", r#"r:language="zh-Hans""#, r#"r:language="zh-Hant""#])]
#[case::simplified_by_region("zh-Hans-CN", &["", r#"r:language="zh-CN""#, r#"r:language="zh-TW""#])]
#[case::traditional("zh-HK", &["", r#"r:language="zh-Hant""#, r#"r:language="zh-CN""#])]
#[case::chinese_alone("zh", &["", r#"r:language="zh""#, r#"r:language="zh-TW""#])]
#[case::another_script("zh-CN", &["", r#"r:language="zh-Hant""#])]
#[case::script("sr-Latn-RS", &["", r#"r:language="sr-Latn""#, r#"r:language="sr-Cyrl""#])]
#[case::extension("nl-u-rg-bezzzz", &["", r#"r:language="nl""#, r#"r:language="nl-RG""#])]
fn the_rendition_nearest_the_readers_language_is_selected(#[case] language: &str, #[case] rootfiles: &[&str]) {
	assert_eq!(container(rootfiles).select(None, Some(language)), Some(1));
}

#[test]
fn a_rendition_that_was_selected_and_cannot_be_read_gives_way_to_the_first() {
	let dir = TempDir::new("renditions-unreadable");
	let mut files = files();
	files[3].1 = "<package>".to_string();
	let context =
		ParserContext { rendition_language: Some("nl".to_string()), ..ParserContext::new(write(&dir, &files)) };
	assert_eq!(EpubParser.parse(&context).expect("parse the book").title, "The Mill");
	assert!(EpubParser.parse(&ParserContext { rendition: Some(DUTCH.to_string()), ..context }).is_err());
}

#[test]
fn a_language_does_not_count_for_a_reader_without_one() {
	assert_eq!(container(&["", r#"r:media="all" r:language="fr""#]).select(None, None), Some(1));
}

#[test]
fn the_rendition_asked_for_opens_whatever_its_conditions() {
	let container = container(&["", r#"r:accessMode="visual""#, r#"r:accessMode="textual""#]);
	assert_eq!(container.select(Some("1.opf"), None), Some(1));
	assert_eq!(container.select(Some("9.opf"), None), Some(2));
}
