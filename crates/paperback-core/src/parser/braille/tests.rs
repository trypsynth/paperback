use std::path::Path;

use braille_kit::cell::{is_cell, north_american_cell};

use super::*;
use crate::{parser::parser_supports_extension, util::test_support::TempDir};

fn parse_with(
	parser: &dyn Parser,
	name: &str,
	contents: impl AsRef<[u8]>,
	context: impl FnOnce(ParserContext) -> ParserContext,
) -> Result<Document> {
	let dir = TempDir::new("braille-parser");
	let path = dir.write_str(name, contents);
	parser.parse(&context(ParserContext::new(path)))
}

fn parse(parser: &dyn Parser, name: &str, contents: impl AsRef<[u8]>) -> Document {
	parse_with(parser, name, contents, |context| context).expect("parse braille document")
}

fn page_markers(document: &Document) -> Vec<(usize, String)> {
	document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::PageBreak)
		.map(|marker| (marker.position.get(), marker.text.clone()))
		.collect()
}

fn cells(ascii: &str) -> String {
	ascii.chars().map(|character| north_american_cell(character).unwrap_or(character)).collect()
}

#[test]
fn back_translates_with_the_default_table() {
	let document = parse(&BrfParser, "orbit.brf", ",! ,ORBIT ,R1D] #BJ IS ! _W'S MO/\n");
	assert_eq!(document.buffer.content, "The Orbit Reader 20 is the world's most\n");
}

#[test]
fn back_translates_with_the_table_asked_for() {
	let document =
		parse_with(&BrfParser, "g1.brf", "AB\n", |context| ParserContext { braille_table: "en-ueb-g1.ctb", ..context })
			.unwrap();
	assert_eq!(document.buffer.content, "ab\n");
	assert_eq!(parse(&BrfParser, "g2.brf", "AB\n").buffer.content, "about\n");
}

#[test]
fn refuses_a_table_it_does_not_have() {
	let error = parse_with(&BrfParser, "book.brf", "AB\n", |context| ParserContext {
		braille_table: "no-such-table.ctb",
		..context
	})
	.unwrap_err();
	assert!(error.to_string().contains("no-such-table.ctb"), "{error}");
}

/// A paragraph that runs onto the next page is one paragraph, and that page's marker falls on its first word there.
#[test]
fn joins_a_paragraph_across_a_page_and_marks_where_the_page_begins() {
	let document = parse(&BrfParser, "pages.brf", "  HELLO HELLO HELLO HELLO HELLO HELLOS\r\n\x0c_W\r\n\x0c");
	assert_eq!(document.buffer.content, "hello hello hello hello hello hellos world\n");
	assert_eq!(page_markers(&document), [(0, "Page 1".to_string()), (37, "Page 2".to_string())]);
}

fn keeping_braille(context: ParserContext) -> ParserContext {
	context.with_keep_braille(true)
}

#[test]
fn reads_a_brl_from_duxbury_as_a_braille_ready_file() {
	assert!(parser_supports_extension("BRL"));
	let document = parse(&BrfParser, "orbit.brl", ",! ,ORBIT ,R1D] #BJ IS ! _W'S MO/\r\n\x0c\x1a");
	assert_eq!(document.buffer.content, "The Orbit Reader 20 is the world's most\n");
}

#[test]
fn refuses_a_brl_that_isnt_braille_ascii() {
	let error =
		parse_with(&BrfParser, "drawing.brl", b"BRL\0\x01\x02\x03 v4 \x05\x06\x07\x08\x0e\x0f", |context| context)
			.unwrap_err();
	assert!(error.to_string().contains("isn't braille ASCII"), "{error}");
}

/// The paragraphs and pages are found as for print, and only the translation is left out.
#[test]
fn keeps_a_brf_in_braille_when_asked() {
	let brf = "  HELLO HELLO HELLO HELLO HELLO HELLOS\r\n\x0c_W\r\n\x0c";
	let document = parse_with(&BrfParser, "pages.brf", brf, keeping_braille).unwrap();
	let expected = cells("HELLO HELLO HELLO HELLO HELLO HELLOS _W").replace(BLANK, " ");
	assert_eq!(document.buffer.content, format!("{expected}\n"));
	assert_eq!(page_markers(&document), [(0, "Page 1".to_string()), (37, "Page 2".to_string())]);
}

/// The table still says which braille ASCII the file is in, as French writes the capital sign `¨`, which North American Braille ASCII has no cell for.
#[test]
fn reads_a_kept_brf_in_the_braille_ascii_of_its_tables_country() {
	let french =
		|context: ParserContext| ParserContext { braille_table: "fr-bfu-comp6.utb", ..context }.with_keep_braille(true);
	let document = parse_with(&BrfParser, "fr.brf", "¨le ¨président\n", french).unwrap();
	let text = document.buffer.content.trim_end();
	assert!(text.chars().all(|character| character == ' ' || is_cell(character)), "{text}");
	assert_eq!(text.split(' ').count(), 2);
}

#[test]
fn keeps_a_pef_in_braille_when_asked() {
	let pef = pef("", &volume(&[&[",ABOUT ,,NCBI       #A", "  ,SOME FACTS"], &["  HELLO       A#A"]]));
	let document = parse_with(&PefParser, "ncbi.pef", pef, keeping_braille).unwrap();
	let lines: Vec<String> =
		[",ABOUT ,,NCBI", ",SOME FACTS", "HELLO"].iter().map(|line| cells(line).replace(BLANK, " ")).collect();
	assert_eq!(document.buffer.content, format!("{}\n", lines.join("\n")));
	assert_eq!(page_markers(&document), [(0, "Page 1".to_string()), (26, "Page 2".to_string())]);
}

/// DAISY Pipeline writes Norwegian with Braillo's table, whose capital sign is `*` rather than liblouis's `´`.
#[test]
fn reads_norwegian_written_with_another_countrys_braille_ascii() {
	let norwegian = |context: ParserContext| ParserContext { braille_table: "no-no-g0.utb", ..context };
	let document = parse_with(&BrfParser, "no.brf", "  *HEI *VERDEN, DETTE ER EN BOK.\r\n", norwegian).unwrap();
	assert_eq!(document.buffer.content, "Hei Verden, dette er en bok.\n");
}

#[test]
fn titles_a_brf_after_its_file() {
	let document = parse(&BrfParser, "The Orbit Reader.BRF", "A\n");
	assert_eq!(document.title, "The Orbit Reader");
}

fn pef(meta: &str, volumes: &str) -> String {
	format!(
		r#"<?xml version="1.0" encoding="UTF-8"?><pef xmlns="http://www.daisy.org/ns/2008/pef" version="2008-1"><head><meta xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:format>application/x-pef+xml</dc:format>{meta}</meta></head><body>{volumes}</body></pef>"#
	)
}

fn volume(pages: &[&[&str]]) -> String {
	let mut markup = String::new();
	for rows in pages {
		markup.push_str("<page>");
		for row in *rows {
			markup.push_str("<row>");
			markup.push_str(&cells(row));
			markup.push_str("</row>");
		}
		markup.push_str("</page>");
	}
	let pages = markup;
	format!(r#"<volume cols="28" rows="4" rowgap="0" duplex="false"><section>{pages}</section></volume>"#)
}

#[test]
fn reads_pef_rows_as_lines_and_pages() {
	let document = parse(
		&PefParser,
		"ncbi.pef",
		pef("", &volume(&[&[",ABOUT ,,NCBI       #A", "  ,SOME FACTS"], &["  HELLO       A#A"]])),
	);
	assert_eq!(document.buffer.content, "About NCBI\nSome facts\nhello\n");
	assert_eq!(page_markers(&document), [(0, "Page 1".to_string()), (22, "Page 2".to_string())]);
	assert!(document.toc_items.is_empty(), "a single volume needs no table of contents");
}

#[test]
fn ignores_line_breaks_inside_pef_rows() {
	let row = |text: &str| format!("<row>{}\n</row>\n", cells(text));
	let volumes = format!(
		r#"<volume cols="40" rows="4" rowgap="0" duplex="false"><section><page>{}{}</page></section></volume>"#,
		row("  HELLO HELLO HELLO HELLO HELLO HELLOS"),
		row("_W")
	);
	assert_eq!(
		parse(&PefParser, "rows.pef", pef("", &volumes)).buffer.content,
		"hello hello hello hello hello hellos world\n"
	);
}

#[test]
fn lists_pef_volumes_in_the_table_of_contents() {
	let document =
		parse(&PefParser, "two.pef", pef("", &(volume(&[&["  ONE"], &["  TWO"]]) + &volume(&[&["  ?REE"]]))));
	let toc: Vec<_> = document.toc_items.iter().map(|item| (item.name.as_str(), item.offset.get())).collect();
	assert_eq!(toc, [("Volume 1", 0), ("Volume 2", 8)]);
}

#[test]
fn takes_title_and_author_from_pef_metadata() {
	let meta = "<dc:title>The Fall of the House of Usher</dc:title><dc:creator>Edgar Allan Poe</dc:creator>";
	let document = parse(&PefParser, "usher.pef", pef(meta, &volume(&[&["A"]])));
	assert_eq!(document.title, "The Fall of the House of Usher");
	assert_eq!(document.author, "Edgar Allan Poe");
}

#[test]
fn titles_a_pef_without_one_after_its_file() {
	let document = parse(&PefParser, "about ncbi.pef", pef("", ""));
	assert_eq!(document.title, "about ncbi");
}

#[test]
fn refuses_xml_that_is_not_pef() {
	let result = parse_with(
		&PefParser,
		"other.pef",
		r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"/>"#,
		|context| context,
	);
	assert!(result.is_err());
}

#[test]
fn lists_the_tables_people_choose_by_name() {
	let tables = braille_tables();
	let ueb = tables.iter().find(|table| table.file_name() == DEFAULT_TABLE).expect("the default table is listed");
	assert!(ueb.display_name().contains("nified"), "{}", ueb.display_name());
	assert!(
		tables.iter().all(|table| {
			!Path::new(table.file_name())
				.extension()
				.is_some_and(|extension| extension.eq_ignore_ascii_case("cti") || extension.eq_ignore_ascii_case("uti"))
		}),
		"included pieces are not offered"
	);
	let us = tables
		.iter()
		.find(|table| table.file_name() == "en-us-g2.ctb")
		.expect("tables without metadata are listed too");
	assert_eq!(us.display_name(), "English, U.S. Grade 2 (ABAE) table");
	assert!(
		tables.windows(2).all(|pair| pair[0].display_name().to_lowercase() <= pair[1].display_name().to_lowercase())
	);
	let slovak = tables.iter().position(|table| table.file_name() == "sk-g1.ctb").expect("Slovak grade 1 is listed");
	let unnamed =
		tables.iter().position(|table| table.file_name() == "sk-sk-g1.utb").expect("unnamed tables are listed");
	assert!(unnamed.abs_diff(slovak) < 5, "a table named by its file sits among the named ones for its language");
	assert_eq!(tables[slovak].label(), "Slovak braille (sk-g1.ctb)");
	assert_eq!(tables[unnamed].label(), "sk-sk-g1.utb");
	assert_eq!(table_name(DEFAULT_TABLE), Some(DEFAULT_TABLE));
	assert_eq!(table_name("no-such-table.ctb"), None);
}

#[test]
fn a_table_liblouis_merged_away_is_read_as_the_one_that_took_it_over() {
	assert_eq!(chosen_table("es.tbl"), "es-g1.ctb");
	assert_eq!(chosen_table("no-such-table.ctb"), DEFAULT_TABLE);
}

#[rstest::rstest]
#[case("en-Brai-US", "UEB grade2", Some(6), Some("en-ueb-g2.ctb"))]
#[case("en-Brai-US", "UEB grade1", Some(6), Some("en-ueb-g1.ctb"))]
#[case("en-Brai-US", "EBAE grade2", None, Some("en-us-g2.ctb"))]
#[case("de-Brai", "German grade2", Some(6), Some("de-g2.ctb"))]
// liblouis marks only the detailed German grade 0 and 1 tables as reading both ways.
#[case("de-Brai", "German grade1", None, Some("de-g1-detailed.ctb"))]
#[case("de-Brai", "German grade0", None, Some("de-g0-detailed.utb"))]
#[case("fr-Brai", "French grade2", None, Some("fr-bfu-g2.ctb"))]
#[case("fr-Brai", "French uncontracted no-grade", None, Some("fr-bfu-comp6.utb"))]
#[case("nl-Brai-NL", "Dutch grade0", Some(6), Some("nl-NL-g0.utb"))]
#[case("nl-Brai", "Dutch no-grade", None, Some("nl-NL-g0.utb"))]
#[case("xx-Brai", "Unknown grade2", None, None)]
fn finds_the_table_an_ebraille_book_names(
	#[case] language: &str,
	#[case] system: &str,
	#[case] cells: Option<u8>,
	#[case] table: Option<&str>,
) {
	assert_eq!(table_for_code(BrailleCode { language, system, cells }), table);
}

/// Made-up EBAE: "to", "by" and "into" joined to the next word and "ble" in "table", each a sign UEB doesn't use.
const EBAE_LINES: &str = ",HE W5T 6! /ORE 0! ROAD & BACK 96! T[N\n,! TA# IS 6! LEFT 0! DOOR\n";

/// Made-up UEB: its round brackets, which EBAE writes differently.
const UEB_LINES: &str = ",SEE ! MAP \"<P#E\"> & ! LI/ \"<P#F\">\n";

#[test]
fn a_book_in_ebae_is_read_as_ebae_with_the_default_ueb_table() {
	let document = parse(&BrfParser, "ebae.brf", EBAE_LINES.repeat(3));
	let content = &document.buffer.content;
	assert!(
		content.starts_with(
			"He went to the store by the road and back into the town The table is to the left by the door"
		),
		"{content}"
	);
}

/// The bold, italic, and underlined stretches of a document, in order, with the text each covers.
fn emphasis(document: &Document) -> Vec<(MarkerType, String)> {
	let characters: Vec<char> = document.buffer.content.chars().collect();
	let mut markers: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| matches!(marker.mtype, MarkerType::Bold | MarkerType::Italic | MarkerType::Underline))
		.collect();
	markers.sort_by_key(|marker| marker.position);
	markers
		.into_iter()
		.map(|marker| {
			let start = marker.position.get();
			(marker.mtype, characters[start..start + marker.length.get()].iter().collect())
		})
		.collect()
}

#[test]
fn marks_what_a_brfs_indicators_make_bold_italic_or_underlined() {
	let document = parse(&BrfParser, "type.brf", "SEE .1BOOK ^1NOW _1HERE\n");
	assert_eq!(document.buffer.content, "see book now here\n");
	assert_eq!(
		emphasis(&document),
		[
			(MarkerType::Italic, "book".to_owned()),
			(MarkerType::Bold, "now".to_owned()),
			(MarkerType::Underline, "here".to_owned())
		]
	);
}

#[test]
fn a_book_in_ueb_is_read_as_ueb_when_the_reader_picked_ebae() {
	let document = parse_with(&BrfParser, "ueb.brf", UEB_LINES.repeat(3), |context| ParserContext {
		braille_table: "en-us-g2.ctb",
		..context
	})
	.unwrap();
	assert!(document.buffer.content.starts_with("See the map (p5) and the list (p6)\n"), "{}", document.buffer.content);
}

#[test]
fn a_pef_in_ebae_is_read_as_ebae() {
	let rows = EBAE_LINES.repeat(3).lines().map(|line| ["<row>", &cells(line), "</row>"].concat()).collect::<String>();
	let pef = format!(
		r#"<?xml version="1.0" encoding="UTF-8"?><pef version="2008-1" xmlns="http://www.daisy.org/ns/2008/pef"><head><meta xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:format>application/x-pef+xml</dc:format><dc:identifier>x</dc:identifier></meta></head><body><volume cols="40" rows="25" rowgap="0" duplex="false"><section><page>{rows}</page></section></volume></body></pef>"#
	);
	let document = parse(&PefParser, "ebae.pef", pef);
	assert!(document.buffer.content.contains("to the store by the road"), "{}", document.buffer.content);
}

#[test]
fn a_reader_who_picked_another_language_keeps_it_for_a_book_in_ebae() {
	let french = parse_with(&BrfParser, "ebae.brf", EBAE_LINES.repeat(3), |context| ParserContext {
		braille_table: "fr-bfu-g2.ctb",
		..context
	})
	.unwrap();
	assert!(!french.buffer.content.contains("to the store"), "{}", french.buffer.content);
}

#[test]
fn a_short_note_with_few_signs_of_either_code_keeps_the_reader_s_table() {
	let pages = vec![vec![cells("6! /ORE \"<P#E\">")]];
	assert_eq!(english::table_for(&pages, "en-ueb-g2.ctb"), "en-ueb-g2.ctb");
	assert_eq!(english::table_for(&pages, "en-us-g2.ctb"), "en-us-g2.ctb");
}

#[test]
fn a_table_the_reader_fixed_for_the_book_is_kept_even_for_a_book_in_the_other_code() {
	let fixed = |context: ParserContext| ParserContext { braille_table_fixed: true, ..context };
	let document = parse_with(&BrfParser, "ebae.brf", EBAE_LINES.repeat(3), fixed).unwrap();
	assert!(!document.buffer.content.contains("to the store"), "{}", document.buffer.content);
}

#[test]
fn only_brf_pef_and_bard_packages_take_a_braille_table_of_their_own() {
	assert!(reads_with_a_braille_table("book.BRF"));
	assert!(reads_with_a_braille_table("book.pef"));
	assert!(reads_with_a_braille_table("13478.bopf"));
	assert!(!reads_with_a_braille_table("book.ebrl"));
	assert!(!reads_with_a_braille_table("book.epub"));
}

#[test]
fn marks_an_italic_passage_in_a_later_paragraph() {
	let document = parse(&BrfParser, "passage.brf", "  ,F/ P>AGRAPH4\n  .7,! CAT SAT.' ON ! MAT4\n");
	let italic = emphasis(&document);
	assert_eq!(italic, [(MarkerType::Italic, "The cat sat".to_owned())], "{:?}", document.buffer.content);
}

#[test]
fn keeps_the_indicators_and_marks_nothing_when_braille_is_kept() {
	let document = parse_with(&BrfParser, "type.brf", "SEE .1BOOK\n", keeping_braille).unwrap();
	assert!(emphasis(&document).is_empty());
}

#[test]
fn marks_emphasis_in_braille_beside_print_in_a_line() {
	let mut document = Document::new();
	document.set_buffer(DocumentBuffer::with_content(format!("[Figure: {}] and {}", cells("A .1CAT"), cells("^1DOG"))));
	let (translator, _) = tables::back_translator(DEFAULT_TABLE).unwrap();
	back_translate_document(&mut document, &translator);
	assert_eq!(document.buffer.content, "[Figure: a cat] and dog");
	assert_eq!(emphasis(&document), [(MarkerType::Italic, "cat".to_owned()), (MarkerType::Bold, "dog".to_owned())]);
}
