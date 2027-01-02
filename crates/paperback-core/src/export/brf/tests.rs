use std::fs;

use rstest::rstest;

use super::*;
use crate::{
	document::{Document, ParserContext},
	parser::{
		Parser, add_converter_markers,
		braille::{BrfParser, table_name},
		convert::html_to_text::{HtmlSourceMode, HtmlToText},
	},
};

fn from_html(html: &str) -> DocumentHandle {
	let mut converter = HtmlToText::with_render_tables_inline(true);
	converter.convert(html, HtmlSourceMode::NativeHtml);
	let mut buffer = DocumentBuffer::with_content(converter.take_text());
	add_converter_markers(&mut buffer, &converter, DocPos::ZERO);
	let mut doc = Document::new();
	doc.set_buffer(buffer);
	DocumentHandle::new(doc)
}

fn from_text(text: &str) -> DocumentHandle {
	let mut doc = Document::new();
	doc.set_buffer(DocumentBuffer::with_content(text.to_string()));
	DocumentHandle::new(doc)
}

/// Uncontracted, so the tests read as their print does.
fn options(cells_per_line: usize, lines_per_page: usize) -> BrfOptions {
	BrfOptions { table: "en-ueb-g1.ctb", cells_per_line, lines_per_page }
}

fn brf(doc: &DocumentHandle, cells_per_line: usize, lines_per_page: usize) -> String {
	render(doc, &options(cells_per_line, lines_per_page)).expect("braille").text.replace("\r\n", "\n")
}

/// Each paragraph on its own line, for a test of the translation alone.
fn words(text: &str) -> String {
	brf(&from_text(text), 0, 0).trim_end().to_string()
}

#[rstest]
#[case::paragraphs("<p>one two three four five six</p><p>seven</p>", "  ONE TWO THREE FOUR\nFIVE SIX\n  SEVEN\n")]
#[case::heading("<p>a</p><h1>top</h1><p>b</p>", "  A\n\n        TOP\n\n  B\n")]
#[case::lower_headings("<h2>two</h2><p>a</p><h3>three</h3><p>b</p>", "    TWO\n  A\n\n      THREE\n  B\n")]
#[case::nested_list(
	"<ul><li>a<ul><li>one two three four five</li></ul></li><li>b</li></ul>",
	"_4 A\n  - ONE TWO THREE\n    FOUR FIVE\n_4 B\n"
)]
#[case::two_lists("<ul><li>a</li></ul><ol><li>b</li></ol><p>c</p>", "_4 A\n\n#A4 B\n\n  C\n")]
#[case::verse(
	"<p>a</p><p>one two three four five<br>six</p><p>b</p>",
	"  A\n\nONE TWO THREE FOUR\n  FIVE\nSIX\n\n  B\n"
)]
#[case::broken_heading("<h1>one<br>two</h1><p>a</p>", "        ONE\n        TWO\n\n  A\n")]
#[case::separator("<p>a</p><hr><p>b</p>", "  A\n\n    333333333333\n\n  B\n")]
#[case::table(
	"<p>x</p><table><tr><th>a</th><th>b</th></tr><tr><td>c</td><td>d</td></tr></table><p>y</p>",
	"  X\n\nA  B\nC  D\n\n  Y\n"
)]
#[case::code("<pre>a\n  b\n\nc</pre>", "A\n  B\n\nC\n")]
fn each_part_of_a_document_is_set_out_as_braille_does(#[case] html: &str, #[case] expected: &str) {
	assert_eq!(brf(&from_html(html), 20, 0), expected);
}

#[test]
fn a_word_longer_than_a_line_is_cut_rather_than_run_past_it() {
	assert_eq!(brf(&from_text("a bbbbbbbbbbbbbbbbbbbbbbbbb c"), 10, 0), "  A\nBBBBBBBBBB\nBBBBBBBBBB\nBBBBB C\n");
}

#[rstest]
#[case::drawn_in_print("----------------------------------------", "  A\n\n    333333333333\n\n  B\n")]
#[case::too_short("***", "  A\n  \"9\"9\"9\n  B\n")]
#[case::as_wide_as_a_braille_page(
	"\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}\u{2824}",
	"  A\n--------------------\n  B\n"
)]
fn a_rule_stays_in_one_piece(#[case] rule: &str, #[case] expected: &str) {
	assert_eq!(brf(&from_text(&format!("a\n{rule}\nb")), 20, 0), expected);
}

#[rstest]
#[case::its_own_script("He said hello.", false)]
#[case::a_foreign_word("The word \u{434}\u{430} is how the Russian book says yes.", false)]
#[case::another_script("\u{43f}\u{440}\u{438}\u{432}\u{435}\u{442}", true)]
#[case::no_letters("12 \u{2603}", false)]
fn a_table_for_another_script_is_noticed(#[case] text: &str, #[case] expected: bool) {
	let brf = render(&from_text(text), &BrfOptions::default()).expect("braille");
	assert_eq!(brf.coverage.is_wrong_table(), expected, "{brf:?}");
}

#[test]
fn pages_end_in_a_form_feed_and_start_without_a_blank_line() {
	assert_eq!(brf(&from_text("a\nb\nc"), 20, 2), "  A\n  B\n\x0c  C\n\x0c");
	assert_eq!(
		brf(&from_html("<p>a</p><p>b</p><hr><p>c</p>"), 20, 2),
		"  A\n  B\n\x0c    333333333333\n\n\x0c  C\n\x0c"
	);
}

#[test]
fn a_heading_moves_to_the_page_of_what_it_heads() {
	let doc = from_html("<p>a</p><p>b</p><h2>one</h2><h3>two</h3><p>c</p>");
	assert_eq!(brf(&doc, 20, 6), "  A\n  B\n\x0c    ONE\n\n      TWO\n  C\n\x0c");
	assert_eq!(brf(&doc, 20, 7), "  A\n  B\n\n    ONE\n\n      TWO\n  C\n\x0c");
}

#[test]
fn headings_that_fill_a_page_still_go_on_to_the_next() {
	let doc = from_html("<h1>one</h1><h1>two</h1><h1>three</h1><p>a</p>");
	let text = brf(&doc, 20, 3);
	assert_eq!(text.split_whitespace().collect::<Vec<_>>(), ["ONE", "TWO", "THREE", "A"]);
	assert!(text.split('\x0c').all(|page| page.lines().count() <= 3), "{text:?}");
}

#[test]
fn with_no_line_length_each_paragraph_is_one_line_without_pages() {
	let doc = from_html("<h1>top</h1><p>one two three four five six seven</p><hr><p>b</p>");
	assert_eq!(brf(&doc, 0, 25), "TOP\nONE TWO THREE FOUR FIVE SIX SEVEN\n333333333333\nB\n");
}

#[test]
fn emphasis_is_shown_except_over_a_whole_heading() {
	assert_eq!(brf(&from_html("<p>a <i>word</i> b</p>"), 0, 0), "A .1WORD B\n");
	assert_eq!(brf(&from_html("<h1><b>word</b></h1><p>a</p>"), 0, 0), "WORD\nA\n");
}

#[rstest]
#[case::known("café", "CAF^/E")]
#[case::in_two_characters("cafe\u{301}", "CAF^/E")]
#[case::soft_hyphen("hy\u{ad}phen", "HYPHEN")]
#[case::wide_letter("\u{ff46}ine", "FINE")]
#[case::unknown("a \u{2603} b", "A = B")]
#[case::spaces("a  b\u{a0}c\td", "A B C D")]
fn every_character_comes_out_as_something_readable(#[case] text: &str, #[case] expected: &str) {
	assert_eq!(words(text), expected);
}

/// French writes é as the full cell, which is also how an unknown character comes out.
#[test]
fn a_letter_written_as_the_full_cell_is_a_known_one() {
	let options = BrfOptions { table: "fr-bfu-comp6.utb", ..BrfOptions::default() };
	let brf = render(&from_text("\u{e9}t\u{e9} \u{2603}"), &options).expect("braille");
	assert_eq!((brf.text.as_str(), brf.coverage.unknown_letters), ("  =T= =\r\n\x0c", 0));
}

#[test]
fn emphasis_stays_on_its_word_when_characters_before_it_change_length() {
	let mut buffer = DocumentBuffer::with_content("\u{338f}\u{ad}x  word b".to_string());
	buffer.add_marker(Marker::new(MarkerType::Italic, 5.into()).with_length(4.into()));
	let mut doc = Document::new();
	doc.set_buffer(buffer);
	assert_eq!(brf(&DocumentHandle::new(doc), 0, 0), "KGX .1WORD B\n");
}

#[test]
fn text_that_is_braille_already_is_not_translated() {
	assert_eq!(words("\u{2820}\u{2813}\u{280a} \u{2801}"), ",HI A");
	assert_eq!(words("\u{28c1}\u{2801}"), "AA", "dots 7 and 8 have no place in a BRF");
}

#[rstest]
#[case::says_so("de-de-comp8.ctb", false)]
#[case::says_nothing("en-us-comp8.ctb", false)]
#[case::says_eight_but_is_not("tr-g2.tbl", true)]
#[case::foreign_letters_only("zh-tw.ctb", true)]
fn only_six_dot_tables_write_a_brf(#[case] table: &str, #[case] expected: bool) {
	let table = table_name(table).expect("the table");
	let result = render(&from_text("a"), &BrfOptions { table, ..BrfOptions::default() });
	assert_eq!(result.is_ok(), expected, "{result:?}");
}

/// Most tables' own braille ASCII is their country's, and the file is in North American.
#[rstest]
#[case::german("de-g1.ctb", "der große bär läuft über die straße, und 12 kinder hören schöne lieder.")]
#[case::russian("ru-litbrl.ctb", "привет, как дела у вас сегодня в 2020 году?")]
#[case::english("en-ueb-g2.ctb", "The children went together into the city at 5.")]
fn an_exported_file_reads_back_in_its_language(#[case] table: &str, #[case] text: &str) {
	let table = table_name(table).expect("the table");
	let brf = render(&from_text(text), &BrfOptions { table, ..BrfOptions::default() }).expect("braille");
	let dir = tempfile::tempdir().expect("a folder");
	let path = dir.path().join("book.brf");
	fs::write(&path, brf.text).expect("write");
	let context = ParserContext::new(path.to_string_lossy().into_owned())
		.with_braille_table(table)
		.with_braille_table_fixed(true);
	let read = BrfParser.parse(&context).expect("parse");
	assert_eq!(read.buffer.content.trim_end(), text);
}

#[test]
fn an_empty_document_is_an_empty_file() {
	assert_eq!(brf(&from_text(""), 40, 25), "");
	assert_eq!(brf(&from_text("\n\n"), 40, 25), "");
}
