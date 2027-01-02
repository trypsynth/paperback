use std::{
	fs,
	io::{Cursor, Read},
};

use ebraille::{Navigation, Package, Publication, check_reader};

use super::*;
use crate::{
	document::{BrailleSource, Document, ParserContext},
	parser::{self, braille},
	util::test_support::TempDir,
};

fn options() -> EbrailleOptions {
	EbrailleOptions {
		table: "en-ueb-g1.ctb",
		details: BookDetails {
			title: "A Book".to_owned(),
			author: "Jane Doe".to_owned(),
			copyright_date: "2004".to_owned(),
			producer: "Quiet Press".to_owned(),
			is_complete: true,
		},
	}
}

/// A document read from a file of this name.
fn read(name: &str, text: &str) -> Document {
	let dir = TempDir::new("export-ebraille");
	let path = dir.join_str(name);
	fs::write(&path, text).expect("write the document");
	parser::parse_document(&ParserContext::new(path)).expect("read the document")
}

fn export(document: Document, options: &EbrailleOptions) -> Vec<u8> {
	render(&DocumentHandle::new(document), options).expect("export the document").bytes
}

/// What is in the body of each content document, without the white space between its elements.
fn bodies(bytes: &[u8]) -> Vec<String> {
	let report = check_reader(Cursor::new(bytes.to_vec())).expect("check the book");
	let warnings: Vec<String> = report.findings.iter().map(ToString::to_string).collect();
	assert!(warnings.iter().all(|warning| !warning.contains("isn't braille")), "{warnings:?}");
	let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).expect("open the book");
	(1..)
		.map_while(|number| {
			let mut text = String::new();
			zip.by_name(&format!("ebraille/part-{number}.html"))
				.ok()?
				.read_to_string(&mut text)
				.expect("read a content document");
			let body = text.split_once("<body>")?.1.split_once("</body>")?.0;
			Some(body.replace('\n', ""))
		})
		.collect()
}

fn open(bytes: Vec<u8>) -> (Package, Navigation) {
	let mut book = Publication::from_reader(Cursor::new(bytes)).expect("open the book");
	let package = book.package().clone();
	let navigation = book.navigation(&package).expect("read the navigation");
	(package, navigation)
}

fn html(text: &str) -> String {
	let bodies = bodies(&export(read("book.html", text), &options()));
	assert_eq!(bodies.len(), 1, "{bodies:?}");
	bodies.concat()
}

#[test]
fn writes_headings_and_paragraphs() {
	assert_eq!(
		html("<h1>One</h1><p>go</p><h2><b>Two</b></h2>"),
		"<h1 id=\"place-0\">⠠⠕⠝⠑</h1><p>⠛⠕</p><h2 id=\"place-2\">⠠⠞⠺⠕</h2>"
	);
}

#[test]
fn puts_indicators_in_the_emphasis_they_are_for() {
	assert_eq!(
		html("<p>go <i>on</i> up <b>to it</b> <u>so</u></p>"),
		"<p>⠛⠕ <em>⠨⠂⠕⠝</em> ⠥⠏ <strong>⠘⠂⠞⠕ ⠘⠂⠊⠞</strong> <em class=\"underline\">⠸⠂⠎⠕</em></p>"
	);
}

#[test]
fn contracts_words_across_the_parts_of_a_line() {
	let options = EbrailleOptions { table: "en-ueb-g2.ctb", ..options() };
	let document = read("book.html", "<p><a href=\"https://a.org\">r</a>ight now</p>");
	assert_eq!(bodies(&export(document, &options)), ["<p><a href=\"https://a.org\">⠐⠗</a> ⠝⠪</p>"]);
}

#[test]
fn numbers_and_bullets_are_in_the_text_of_lists() {
	assert_eq!(
		html("<ol><li>one</li><li>two<ul><li>in</li></ul></li></ol>"),
		"<ol><li>⠼⠁⠲ ⠕⠝⠑</li><li>⠼⠃⠲ ⠞⠺⠕<ul><li>⠤ ⠊⠝</li></ul></li></ol>"
	);
}

#[test]
fn writes_tables_with_their_headings() {
	assert_eq!(
		html("<table><tr><th>a</th><th colspan=\"2\">b</th></tr><tr><th>c</th><td>d</td><td></td></tr></table>"),
		"<table><tr><th scope=\"col\">⠁</th><th scope=\"col\" colspan=\"2\">⠃</th></tr><tr><th scope=\"row\">⠉</th><td>⠙</td><td></td></tr></table>"
	);
}

#[test]
fn keeps_lines_set_out_in_the_text() {
	assert_eq!(html("<pre>go\n  on</pre><p>to<br>it</p>"), "<pre>⠛⠕  ⠕⠝</pre><p>⠞⠕<br/>⠊⠞</p>");
}

#[test]
fn a_link_leads_to_the_block_its_target_is_in() {
	assert_eq!(
		html("<p>see <a href=\"#n\">it</a></p><p>so <b id=\"n\">on</b></p>"),
		"<p>⠎⠑⠑ <a href=\"#place-1\">⠊⠞</a></p><p id=\"place-1\">⠎⠕ <strong>⠘⠂⠕⠝</strong></p>"
	);
}

#[test]
fn a_link_that_is_a_target_itself_stays_a_link() {
	assert_eq!(
		html("<p><a id=\"a\" href=\"#b\">go</a></p><p><a id=\"b\" href=\"#a\">on</a></p>"),
		"<p id=\"place-0\"><a href=\"#place-1\">⠛⠕</a></p><p id=\"place-1\"><a href=\"#place-0\">⠕⠝</a></p>"
	);
}

/// A document with a page break at each of these places, each page named for its number.
fn paged(content: &str, pages: &[usize]) -> Document {
	let mut buffer = DocumentBuffer::with_content(content.to_owned());
	for (index, &position) in pages.iter().enumerate() {
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position.into()).with_text(format!("Page {}", index + 1)));
	}
	let mut document = Document::new();
	document.set_buffer(buffer);
	document
}

#[test]
fn pages_have_their_numbers_between_blocks_and_in_them() {
	let page = |number: &str, id: usize, label: &str| {
		format!("<span id=\"page-{id}\" role=\"doc-pagebreak\"{label}>{number}</span>")
	};
	let bytes = export(paged("go on\nto it\nso", &[0, 3, 8, 12]), &options());
	let expected = format!(
		"<div>{}</div><p>⠛⠕ {} ⠕⠝</p><p>⠞⠕ {} ⠊⠞</p><div>{}</div><p>⠎⠕</p>",
		page("⠼⠁", 1, ""),
		page("⠼⠃", 2, ""),
		page("⠼⠉", 3, ""),
		page("⠼⠙", 4, "")
	);
	assert_eq!(bodies(&bytes), [expected.as_str()]);
	let (package, navigation) = open(bytes);
	let titles: Vec<_> = navigation.pages.iter().map(|page| page.title.as_deref()).collect();
	assert_eq!(titles, [Some("1"), Some("2"), Some("3"), Some("4")]);
	assert_eq!(package.metadata.values("pageBreakSource").collect::<Vec<_>>(), ["A Book"]);
}

#[test]
fn chapters_are_documents_of_their_own_unless_they_are_short() {
	let long = "word ".repeat(SHORTEST_PART / 4);
	let text = format!("<h1>A</h1><p>{long}</p><h1>B</h1><p>b</p><h2>C</h2><p>{long}</p><h1>D</h1><p>d</p>");
	let bytes = export(read("book.html", &text), &options());
	let starts: Vec<String> =
		bodies(&bytes).iter().map(|body| body.chars().skip_while(|c| *c != '>').take(4).collect()).collect();
	assert_eq!(starts, [">⠠⠁<", ">⠠⠃<", ">⠠⠙<"]);
	let contents = open(bytes).1.contents;
	assert_eq!(contents.iter().map(|item| item.label.as_str()).collect::<Vec<_>>(), ["⠠⠁", "⠠⠃", "⠠⠙"]);
	assert_eq!(contents[1].children[0].label, "⠠⠉");
}

#[test]
fn says_what_the_book_is() {
	let metadata = open(export(read("book.html", "<p>a</p>"), &options())).0.metadata;
	assert_eq!(metadata.title(), Some("A Book"));
	assert_eq!(metadata.languages().collect::<Vec<_>>(), ["en-Brai"]);
	assert_eq!(metadata.braille_codes().map(|code| code.to_string()).collect::<Vec<_>>(), ["UEB grade1"]);
	assert_eq!(metadata.is_complete(), Some(true));
	assert_eq!(metadata.values("dc:date").next().map(str::len), Some(10));
}

#[test]
fn a_corrected_book_keeps_its_identifier() {
	let parts = ["A Book", "Jane Doe"];
	assert_eq!(identifier(parts.into_iter()), identifier(parts.into_iter()));
	assert_ne!(identifier(parts.into_iter()), identifier(["A BookJane Doe"].into_iter()));
}

#[test]
fn a_braille_book_keeps_its_braille_and_its_code() {
	let mut document = paged("⠓⠑⠇⠇⠕ ⡓", &[]);
	let named = Some(("de-Brai".to_owned(), "German grade0".to_owned()));
	document.braille_source = Some(BrailleSource { table: None, named });
	let bytes = export(document, &options());
	assert_eq!(bodies(&bytes), ["<p>⠓⠑⠇⠇⠕ ⡓</p>"]);
	assert_eq!(open(bytes).0.metadata.languages().collect::<Vec<_>>(), ["de-Brai"]);
}

#[test]
fn what_is_not_braille_in_a_braille_book_becomes_a_full_cell() {
	let mut document = paged("⠓⠑‘⠇\u{200b}⠕", &[]);
	document.braille_source = Some(BrailleSource { table: Some("en-ueb-g2.ctb"), named: None });
	assert_eq!(bodies(&export(document, &options())), ["<p>⠓⠑⠿⠇⠕</p>"]);
}

#[test]
fn paperback_reads_the_book_it_writes() {
	let text = "<h1>One</h1><p>The cat sat on the mat.</p><h2>Two</h2><ul><li>A dog</li></ul><p><a href=\"#x\">Back</a> to <b id=\"x\">it</b></p>";
	let bytes = export(read("book.html", text), &options());
	let dir = TempDir::new("export-ebraille-again");
	let path = dir.join_str("book.ebrl");
	fs::write(&path, bytes).expect("write the book");
	let book = parser::parse_document(&ParserContext::new(path)).expect("read the book");
	assert_eq!((book.title.as_str(), book.author.as_str()), ("A Book", "Jane Doe"));
	let lines: Vec<&str> = book.buffer.content.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
	assert_eq!(lines, ["One", "The cat sat on the mat.", "Two", "• A dog", "Back to it"]);
	let of = |wanted: MarkerType| book.buffer.markers.iter().filter(|marker| marker.mtype == wanted).count();
	assert_eq!((of(MarkerType::Heading1), of(MarkerType::Heading2), of(MarkerType::Link)), (1, 1, 1));
	assert_eq!(book.toc_items.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["One"]);
	assert_eq!(book.toc_items[0].children[0].name, "Two");
}

#[test]
fn every_table_offered_has_a_code_that_finds_a_table_for_it() {
	for table in braille::ebraille_tables() {
		let (language, code) = named_code(table.file_name()).expect("a code");
		let code = code.to_string();
		let found =
			braille::table_for_code(braille::BrailleCode { language: &language, system: &code, cells: Some(6) });
		assert!(found.is_some(), "{} is {code}", table.file_name());
	}
}

#[test]
fn refuses_a_book_without_what_ebraille_requires() {
	let mut options = options();
	options.details.producer.clear();
	let error = render(&DocumentHandle::new(read("book.html", "<p>a</p>")), &options).unwrap_err();
	assert!(format!("{error:#}").contains("a11y:producer"), "{error:#}");
}

#[test]
fn refuses_a_document_without_text() {
	let error = render(&DocumentHandle::new(paged("", &[])), &options()).unwrap_err();
	assert!(error.to_string().contains("no text"), "{error:#}");
}

#[test]
fn knows_a_copyright_date() {
	for date in ["2004", "2004-10", "2004-02-29", "2000-02-29"] {
		assert!(is_copyright_date(date), "{date}");
	}
	for date in ["", "04", "0000", "2004-13", "2004-1", "2003-02-29", "1900-02-29", "2004-10-31-1", "c. 2004", "2004-"]
	{
		assert!(!is_copyright_date(date), "{date}");
	}
}

#[test]
fn the_first_missing_detail_is_the_one_asked_for() {
	let mut details = BookDetails::default();
	assert_eq!(details.missing(), Some(BookDetail::Title));
	details.title = "Emma".to_owned();
	assert_eq!(details.missing(), Some(BookDetail::Author));
	details.author = "Jane Austen".to_owned();
	assert_eq!(details.missing(), Some(BookDetail::CopyrightDate));
	details.copyright_date = "last year".to_owned();
	assert_eq!(details.missing(), Some(BookDetail::CopyrightDate));
	details.copyright_date = "1815".to_owned();
	assert_eq!(details.missing(), Some(BookDetail::Producer));
	details.producer = "  ".to_owned();
	assert_eq!(details.trimmed().missing(), Some(BookDetail::Producer));
	details.producer = "Quiet Press".to_owned();
	assert_eq!(details.missing(), None);
}
