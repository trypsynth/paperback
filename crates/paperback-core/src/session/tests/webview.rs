use std::{
	fmt::Write as _,
	fs::{self, File},
	io::Write,
	path::{Path, PathBuf},
};

use rstest::rstest;
use zip::{ZipWriter, write::FileOptions};

use super::*;
use crate::{
	export::html,
	util::{encoding::TextEncoding, test_support::TempDir},
};

#[test]
fn webview_target_path_returns_none_for_missing_markdown_file() {
	let session = DocumentSession {
		handle: sample_session(ParserFlags::NONE).handle,
		file_path: "C:\\docs\\chapter.md".to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::NONE,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	};
	assert!(session.webview_target_path(0.into(), "C:\\temp").is_none());
}

// #774: every format but EPUB, HTML and Markdown reported that its content could not be determined.
#[test]
fn webview_target_path_renders_a_format_without_markup_as_html() {
	let dir = TempDir::new("webview");
	let session = session_with_path("book.mobi");
	let target = session.webview_target_path(0.into(), &dir.to_string_lossy()).expect("a web view target");
	assert!(target.path.ends_with("document.html"), "{}", target.path);
	let html = fs::read_to_string(&target.path).unwrap();
	assert!(html.contains("<h1>"), "headings are rendered: {html}");
	assert!(html.contains("line1"), "content is rendered: {html}");
}

#[test]
fn webview_target_path_anchors_the_reading_position_in_the_rendering() {
	let dir = TempDir::new("webview");
	let mut session = session_with_path("book.mobi");
	let mut document = Document::new();
	document.set_buffer(DocumentBuffer::with_content(
		"first line
second line
"
		.to_string(),
	));
	session.handle = DocumentHandle::new(document);
	let second_line = DocPos::from(session.content().find("second").unwrap());
	let target = session.webview_target_path(second_line, &dir.to_string_lossy()).expect("a web view target");
	assert_eq!(target.fragment.as_deref(), Some("pos-11"));
	let html = fs::read_to_string(&target.path).unwrap();
	let anchor = html.find(r#"id="pos-11""#).unwrap_or_else(|| panic!("no anchor in {html}"));
	let line = html.find("second line").unwrap_or_else(|| panic!("no second line in {html}"));
	assert!(anchor < line, "the anchor opens the line it marks: {html}");
}

#[test]
fn webview_target_path_returns_none_for_a_document_with_no_text() {
	let dir = TempDir::new("webview");
	let out = dir.join("view");
	let mut session = session_with_path("book.m4b");
	session.handle = DocumentHandle::new(Document::new());
	assert!(session.webview_target_path(0.into(), &out.to_string_lossy()).is_none());
	assert!(!out.exists(), "nothing is written for a document with no text");
}

// #861: a book of tens of millions of characters rendered whole locks the machine up while the web view lays it out.
#[test]
fn webview_target_path_renders_only_a_window_of_a_very_long_document() {
	let dir = TempDir::new("webview");
	let mut session = session_with_path("book.mobi");
	let mut content = String::new();
	for i in 0..60_000 {
		let _ = writeln!(content, "paragraph number {i} with a few words in it");
	}
	let mut document = Document::new();
	document.set_buffer(DocumentBuffer::with_content(content.clone()));
	session.handle = DocumentHandle::new(document);
	let doc_len = session.document_len();
	assert!(doc_len.get() > 1_000_000, "the test document has to be longer than one window");
	let middle = DocPos::from(doc_len.get() / 2);
	let target = session.webview_target_path(middle, &dir.to_string_lossy()).expect("a web view target");
	let html = fs::read_to_string(&target.path).unwrap();
	assert!(html.len() < content.len() / 2, "only a window is rendered: {} of {}", html.len(), content.len());
	assert!(html.contains(&format!(r#"id="pos-{middle}""#)), "the reading position is anchored");
	assert!(!html.contains("paragraph number 0 "), "the far start of the book is left out");
	assert!(!html.contains("paragraph number 59999 "), "the far end of the book is left out");
}

#[test]
fn webview_target_path_renders_a_short_document_whole() {
	let dir = TempDir::new("webview");
	let session = session_with_path("book.mobi");
	let target = session.webview_target_path(0.into(), &dir.to_string_lossy()).expect("a web view target");
	let html = fs::read_to_string(&target.path).unwrap();
	assert_eq!(html, html::render_with_anchor(&session.handle, Some(0.into())));
}

#[test]
fn extract_resource_returns_false_for_non_epub_files() {
	let session = DocumentSession {
		handle: sample_session(ParserFlags::NONE).handle,
		file_path: "C:\\docs\\chapter.txt".to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::NONE,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	};
	assert_eq!(session.extract_resource("anything", "out.file").ok(), Some(false));
}

fn session_with_path(file_path: &str) -> DocumentSession {
	DocumentSession {
		handle: sample_session(ParserFlags::NONE).handle,
		file_path: file_path.to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::NONE,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	}
}

#[test]
fn source_view_available_matches_text_source_formats() {
	assert!(session_with_path("book.epub").source_view_available());
	assert!(session_with_path("page.html").source_view_available());
	assert!(session_with_path("page.htm").source_view_available());
	assert!(session_with_path("page.xhtml").source_view_available());
	assert!(session_with_path("notes.md").source_view_available());
	assert!(session_with_path("notes.markdown").source_view_available());
	assert!(!session_with_path("doc.pdf").source_view_available());
	assert!(!session_with_path("doc.docx").source_view_available());
	assert!(!session_with_path("plain.txt").source_view_available());
}

#[test]
fn view_source_returns_none_for_unsupported_format() {
	let dir = TempDir::new("webview");
	let src = dir.join("doc.pdf");
	fs::write(&src, b"%PDF-1.7").unwrap();
	let session = session_with_path(&src.to_string_lossy());
	assert!(session.view_source(0.into(), &dir.to_string_lossy()).is_none());
}

#[test]
fn view_source_writes_html_source_and_maps_caret_forward() {
	let dir = TempDir::new("webview");
	let html = "<html><body><p id=\"a\">Alpha</p><p id=\"b\">Bravo</p></body></html>";
	let src = dir.join("page.html");
	fs::write(&src, html.as_bytes()).unwrap();
	let session = session_with_path(&src.to_string_lossy());
	let at_start = session.view_source(0.into(), &dir.to_string_lossy()).expect("source at start");
	assert!(at_start.path.ends_with("page.html.source.txt"));
	assert_eq!(fs::read_to_string(&at_start.path).unwrap(), html);
	let at_bravo = session.view_source(6.into(), &dir.to_string_lossy()).expect("source at bravo");
	assert!(at_bravo.caret > at_start.caret);
	let tail: String = html.chars().skip(at_bravo.caret.get()).collect();
	assert!(tail.contains("Bravo"), "caret should land at/before the second paragraph: {tail}");
}

#[test]
fn view_source_for_markdown_maps_caret_to_current_block() {
	let dir = TempDir::new("webview");
	let md = "# Title\n\nFirst paragraph.\n\nSecond paragraph.\n";
	let src = dir.join("notes.md");
	fs::write(&src, md.as_bytes()).unwrap();
	// A real session populates id_positions with pb-block-N anchors.
	let session =
		DocumentSession::new(&src.to_string_lossy(), "", "", ParseSettings::default()).expect("open markdown");
	let rendered = session.content();
	let pos = DocPos::from(rendered.find("Second").expect("second block rendered"));
	let view = session.view_source(pos, &dir.to_string_lossy()).expect("markdown source");
	assert!(view.path.ends_with("notes.md.source.txt"));
	assert_eq!(fs::read_to_string(&view.path).unwrap(), md);
	let tail: String = md.chars().skip(view.caret.get()).collect();
	assert!(tail.starts_with("Second paragraph."), "caret should be at the current block: {tail}");
}

#[test]
fn a_document_and_its_source_are_read_in_the_encoding_chosen() {
	let dir = TempDir::new("webview");
	let src = dir.join("notes.md");
	// "café" in Windows-1252, whose last byte is a Cyrillic letter in Windows-1251.
	fs::write(&src, b"caf\xE9\n").unwrap();
	let settings = ParseSettings { encoding: TextEncoding::for_name("windows-1251"), ..ParseSettings::default() };
	let session = DocumentSession::new(&src.to_string_lossy(), "", "", settings).expect("open markdown");
	assert!(session.content().contains("cafй"));
	let view = session.view_source(0.into(), &dir.to_string_lossy()).expect("markdown source");
	assert_eq!(fs::read_to_string(&view.path).unwrap(), "cafй\n");
	let target = session.webview_target_path(0.into(), &dir.to_string_lossy()).expect("a web view target");
	assert!(fs::read_to_string(&target.path).unwrap().contains("cafй"));
}

#[rstest]
#[case("page.html", "<p>caf\u{E9}</p>")]
#[case("notes.rst", "caf\u{E9}")]
#[case("notes.txt", "caf\u{E9}")]
fn every_bare_text_format_takes_an_encoding(#[case] name: &str, #[case] text: &str) {
	let dir = TempDir::new("text-encoding");
	let src = dir.join(name);
	fs::write(&src, text.as_bytes()).unwrap();
	let settings = ParseSettings { encoding: TextEncoding::for_name("windows-1252"), ..ParseSettings::default() };
	let session = DocumentSession::new(&src.to_string_lossy(), "", "", settings).expect("open text");
	assert!(session.takes_text_encoding());
	assert!(session.content().contains("cafÃ©"), "{}", session.content());
}

#[test]
fn a_zip_of_pages_takes_no_encoding() {
	let mut session = session_with_path("newspaper.ZIP");
	session.parser_flags = ParserFlags::SUPPORTS_TEXT_ENCODING;
	assert!(!session.takes_text_encoding());
}

#[test]
fn extract_resource_for_missing_epub_returns_error() {
	let session = DocumentSession {
		handle: sample_session(ParserFlags::NONE).handle,
		file_path: "C:\\path\\does\\not\\exist.epub".to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::NONE,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	};
	assert!(session.extract_resource("x", "y").is_err());
}

fn build_epub_with_relative_image(dir: &Path) -> PathBuf {
	use zip::{ZipWriter, write::FileOptions};
	let epub_path = dir.join("book.epub");
	let file = File::create(&epub_path).expect("create epub file");
	let mut writer = ZipWriter::new(file);
	let opts = FileOptions::<()>::default();
	writer.start_file("mimetype", opts).unwrap();
	writer.write_all(b"application/epub+zip").unwrap();
	writer.start_file("META-INF/container.xml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
	<rootfiles>
		<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
	</rootfiles>
</container>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/content.opf", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid">
	<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
		<dc:title>Test Book</dc:title>
		<dc:identifier id="bookid">test-book</dc:identifier>
	</metadata>
	<manifest>
		<item id="chapter1" href="Text/chapter1.xhtml" media-type="application/xhtml+xml"/>
		<item id="cover-img" href="Images/cover.jpg" media-type="image/jpeg"/>
	</manifest>
	<spine>
		<itemref idref="chapter1"/>
	</spine>
</package>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/Text/chapter1.xhtml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body>
	<p>Chapter text.</p>
	<img src="../Images/cover.jpg" alt="Cover"/>
</body></html>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/Images/cover.jpg", opts).unwrap();
	// No hex digit right after the \xNN escapes: gen-pot's xgettext reads this file in C mode, where \x escapes are greedy.
	writer.write_all(b"\xFF\xD8\xFF\xE0placeholder-jpeg-bytes").unwrap();
	writer.finish().unwrap();
	epub_path
}

#[test]
fn webview_target_path_extracts_sibling_image_resources() {
	let temp_root = TempDir::new("webview_test");
	let epub_path = build_epub_with_relative_image(&temp_root);
	let session =
		DocumentSession::new(&epub_path.to_string_lossy(), "", "", ParseSettings::default()).expect("parse test epub");
	let target = session.webview_target_path(0.into(), &temp_root.to_string_lossy()).expect("webview target");
	let section_content = fs::read_to_string(&target.path).expect("read extracted section");
	assert!(section_content.contains("Images/cover.jpg"));
	let image_path = Path::new(&target.path).parent().unwrap().parent().unwrap().join("Images/cover.jpg");
	assert!(image_path.exists(), "expected image extracted at {}", image_path.display());
}

/// A backslash separates folders only on Windows, where a section named `..\..\x` was written above the temp folder.
#[test]
fn webview_target_path_keeps_a_section_inside_the_temp_folder() {
	let dir = TempDir::new("webview_escape");
	let epub_path = dir.join("escape.epub");
	let mut writer = ZipWriter::new(File::create(&epub_path).unwrap());
	let opts = FileOptions::<()>::default();
	writer.start_file("META-INF/container.xml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0">
	<rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
		)
		.unwrap();
	writer.start_file("content.opf", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
	<manifest><item id="chapter1" href="..\..\escaped.xhtml" media-type="application/xhtml+xml"/></manifest>
	<spine><itemref idref="chapter1"/></spine>
</package>"#,
		)
		.unwrap();
	writer.start_file(r"..\..\escaped.xhtml", opts).unwrap();
	writer
		.write_all(br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Chapter text.</p></body></html>"#)
		.unwrap();
	writer.finish().unwrap();
	let session =
		DocumentSession::new(&epub_path.to_string_lossy(), "", "", ParseSettings::default()).expect("parse test epub");
	let temp_dir = dir.join("temp");
	let target = session.webview_target_path(0.into(), &temp_dir.to_string_lossy()).expect("webview target");
	assert!(!dir.join("escaped.xhtml").exists(), "the section was written outside the temp folder");
	assert!(fs::read_to_string(&target.path).unwrap().contains("Chapter text."), "the section still shows");
}

fn build_epub_with_linked_sections(dir: &Path) -> PathBuf {
	let epub_path = dir.join("linked.epub");
	let file = fs::File::create(&epub_path).unwrap();
	let mut writer = ZipWriter::new(file);
	let opts = FileOptions::<()>::default();
	writer.start_file("META-INF/container.xml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0">
	<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/content.opf", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid">
	<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
		<dc:title>Linked Book</dc:title>
		<dc:identifier id="bookid">linked-book</dc:identifier>
	</metadata>
	<manifest>
		<item id="toc" href="Text/toc.xhtml" media-type="application/xhtml+xml"/>
		<item id="chapter1" href="Text/chapter1.xhtml" media-type="application/xhtml+xml"/>
	</manifest>
	<spine>
		<itemref idref="toc"/>
		<itemref idref="chapter1"/>
	</spine>
</package>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/Text/toc.xhtml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body>
	<h1>Contents</h1>
	<p><a href="chapter1.xhtml">Chapter One</a></p>
</body></html>"#,
		)
		.unwrap();
	writer.start_file("OEBPS/Text/chapter1.xhtml", opts).unwrap();
	writer
		.write_all(
			br#"<?xml version="1.0"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body>
	<p>Chapter text.</p>
</body></html>"#,
		)
		.unwrap();
	writer.finish().unwrap();
	epub_path
}

/// The section a table of contents links to must be on disk too, or the web view fails with `ERR_FILE_NOT_FOUND` (#719).
#[test]
fn webview_target_path_extracts_linked_sibling_sections() {
	let temp_root = TempDir::new("webview_toc");
	let epub_path = build_epub_with_linked_sections(&temp_root);
	let session =
		DocumentSession::new(&epub_path.to_string_lossy(), "", "", ParseSettings::default()).expect("parse test epub");
	let target = session.webview_target_path(0.into(), &temp_root.to_string_lossy()).expect("webview target");
	let toc_content = fs::read_to_string(&target.path).expect("read extracted toc");
	assert!(toc_content.contains("chapter1.xhtml"), "expected the toc to link to the chapter");
	let linked = Path::new(&target.path).parent().unwrap().join("chapter1.xhtml");
	assert!(linked.exists(), "expected linked section extracted at {}", linked.display());
}

/// #873: the web view sliced documents the reader showed whole, dropping their last pages and links past the slice.
#[test]
fn a_document_the_reader_shows_whole_is_not_sliced_by_the_web_view() {
	let paragraph = "The quick brown fox jumps over the lazy dog and keeps on running.\n";
	let repeats = WHOLE_DOCUMENT_LEN.get() / paragraph.len() - 200;
	let mut content = paragraph.repeat(repeats);
	content.push_str("THE VERY LAST PARAGRAPH OF THE BOOK\n");
	let len = DocLen::of(&content);
	assert!(
		len > WINDOW_LEN && len <= WHOLE_DOCUMENT_LEN,
		"the fixture has to sit in the band the reader shows whole, got {len}"
	);

	let dir = TempDir::new("webview");
	let mut session = session_with_content(&content);
	session.file_path = "book.mobi".to_string();
	let target = session.webview_target_path(0.into(), &dir.to_string_lossy()).expect("a web view target");
	let html = fs::read_to_string(&target.path).unwrap();

	assert!(html.contains("THE VERY LAST PARAGRAPH OF THE BOOK"), "the end of the book is rendered");
	assert!(
		!html.contains("This view shows the part of the document you are reading."),
		"a whole document must not announce itself as partial"
	);
}

#[test]
fn a_document_past_the_threshold_is_still_sliced() {
	let paragraph = "The quick brown fox jumps over the lazy dog and keeps on running.\n";
	let repeats = WHOLE_DOCUMENT_LEN.get() / paragraph.len() * 2;
	let content = paragraph.repeat(repeats);
	let len = DocLen::of(&content);
	assert!(len > WHOLE_DOCUMENT_LEN, "the fixture has to outrun the threshold, got {len}");

	let dir = TempDir::new("webview");
	let mut session = session_with_content(&content);
	session.file_path = "book.mobi".to_string();
	let target = session.webview_target_path(0.into(), &dir.to_string_lossy()).expect("a web view target");
	let html = fs::read_to_string(&target.path).unwrap();

	assert!(html.contains("This view shows the part of the document you are reading."), "a sliced document says so");
}
