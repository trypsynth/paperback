use super::*;

#[test]
fn activate_link_returns_not_found_outside_link_text() {
	let session = sample_session(ParserFlags::NONE);
	let result = session.activate_link(2.into());
	assert!(!result.found);
	assert_eq!(result.action, LinkAction::NotFound);
}

#[test]
fn activate_link_resolves_external_links() {
	let session = sample_session(ParserFlags::NONE);
	let result = session.activate_link(7.into());
	assert!(result.found);
	assert_eq!(result.action, LinkAction::External);
	assert_eq!(result.url, "https://example.com");
}

/// Enter on a picture follows its link instead of reading it, so the reader asks this first.
#[test]
fn is_on_link_matches_where_activation_finds_a_link() {
	let session = sample_session(ParserFlags::NONE);
	assert!(session.is_on_link(7.into()));
	assert!(!session.is_on_link(2.into()));
}

#[test]
fn link_list_reports_closest_index_and_text() {
	let session = sample_session(ParserFlags::NONE);
	let list = session.link_list(7.into());
	assert_eq!(list.items.len(), 1);
	assert_eq!(list.items[0].offset, 6);
	assert_eq!(list.items[0].text, "line2");
	assert_eq!(list.closest_index, 0);
}

#[test]
fn element_list_returns_table_markers_with_their_caption_text() {
	let session = sample_session(ParserFlags::NONE);
	let list = session.element_list(MarkerType::Table, 0.into());
	assert_eq!(list.items.len(), 1);
	assert_eq!(list.items[0].offset, 12);
	assert_eq!(list.items[0].text, "line3");
	assert_eq!(list.closest_index, -1);
	assert_eq!(session.element_list(MarkerType::Table, 12.into()).closest_index, 0);
}

#[test]
fn element_list_lists_markers_fall_back_to_the_line_they_sit_on() {
	let session = sample_session(ParserFlags::NONE);
	let list = session.element_list(MarkerType::List, 7.into());
	assert_eq!(list.items.len(), 1);
	assert_eq!(list.items[0].offset, 6);
	assert_eq!(list.items[0].text, "line2");
	assert_eq!(list.closest_index, 0);
}

#[test]
fn element_list_prefers_a_marker_caption_over_the_line_content() {
	let mut buffer = DocumentBuffer::with_content("Price list    Quantity\n".to_string());
	buffer.add_marker(
		Marker::new(MarkerType::Table, 0.into()).with_text("Annual Report".to_string()).with_length(24.into()),
	);
	let session = session_from_buffer(buffer);
	let list = session.element_list(MarkerType::Table, 0.into());
	assert_eq!(list.items[0].text, "Annual Report");
}

#[test]
fn element_list_preserves_the_indented_first_list_line() {
	let mut buffer = DocumentBuffer::with_content("  - Alpha\n".to_string());
	buffer.add_marker(Marker::new(MarkerType::List, 0.into()).with_level(1));
	let session = session_from_buffer(buffer);
	let list = session.element_list(MarkerType::List, 0.into());
	assert_eq!(list.items[0].text, "  - Alpha");
}

#[test]
fn element_list_closest_index_tracks_the_last_marker_at_or_before_position() {
	let mut buffer = DocumentBuffer::with_content("AAA\nBBB\nCCC\n".to_string());
	buffer.add_marker(Marker::new(MarkerType::List, 4.into()).with_level(1));
	buffer.add_marker(Marker::new(MarkerType::List, 0.into()).with_level(1));
	let session = session_from_buffer(buffer);
	let rows = session.element_list(MarkerType::List, 4.into());
	assert_eq!(rows.items.len(), 2);
	assert_eq!((rows.items[0].offset, rows.items[0].text.as_str()), (0.into(), "AAA"));
	assert_eq!((rows.items[1].offset, rows.items[1].text.as_str()), (4.into(), "BBB"));
	assert_eq!(session.element_list(MarkerType::List, 0.into()).closest_index, 0);
	assert_eq!(session.element_list(MarkerType::List, 3.into()).closest_index, 0);
	assert_eq!(session.element_list(MarkerType::List, 4.into()).closest_index, 1);
}

#[test]
fn element_list_is_empty_when_the_type_is_absent() {
	let session = sample_session(ParserFlags::NONE);
	let list = session.element_list(MarkerType::Image, 0.into());
	assert!(list.items.is_empty());
	assert_eq!(list.closest_index, -1);
}

#[test]
fn activate_link_returns_not_found_when_reference_missing() {
	let mut buffer = DocumentBuffer::with_content("line1\nline2".to_string());
	buffer.add_marker(Marker::new(MarkerType::Link, 6.into()).with_text("line2".to_string()));
	let mut doc = Document::new();
	doc.set_buffer(buffer);
	let session = DocumentSession {
		handle: DocumentHandle::new(doc),
		file_path: "book.epub".to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::NONE,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	};
	let result = session.activate_link(7.into());
	assert!(!result.found);
	assert_eq!(result.action, LinkAction::NotFound);
}

/// RNIB sends each day's newspaper as a zip of web pages, one per supplement, and every page names its articles `contref1`, `contref2` and so on.
#[test]
fn a_zip_of_web_pages_reads_each_page_and_keeps_its_contents_links_to_itself() {
	use std::{fs::File, io::Write};

	use zip::{ZipWriter, write::FileOptions};

	use crate::util::test_support::TempDir;

	let page = |paper: &str| {
		format!(
			r##"<html><body><h1>{paper}</h1><ul><li><a href="#contref1">To the {paper} story</a></li></ul><h2 id="contref1">{paper} story</h2><p>Text.</p></body></html>"##
		)
	};
	let dir = TempDir::new("html-zip");
	let path = dir.join("The Paper - HTML.zip");
	let mut writer = ZipWriter::new(File::create(&path).unwrap());
	// The zip's order, not the names', is the paper's: the main paper first.
	for (name, paper) in [("Paper_-_HTML.html", "News"), ("Paper_-_Fun_-_HTML.html", "Fun")] {
		writer.start_file(name, FileOptions::<()>::default()).unwrap();
		writer.write_all(page(paper).as_bytes()).unwrap();
	}
	writer.finish().unwrap();
	let session = DocumentSession::new(&path.to_string_lossy(), "", "", ParseSettings::default()).expect("parse zip");
	let content = session.content();
	let at = |text: &str| {
		DocLen::of(&content[..content.find(text).unwrap_or_else(|| panic!("{text:?} not in {content:?}"))]).as_pos()
	};
	assert!(at("News") < at("Fun"), "the zip's first page comes first: {content:?}");
	for paper in ["News", "Fun"] {
		let result = session.activate_link(at(&format!("To the {paper} story")) + 2.into());
		assert_eq!(result.action, LinkAction::Internal, "{paper}'s contents link");
		assert_eq!(
			result.offset,
			at(&format!("\n{paper} story\n")) + 1.into(),
			"{paper}'s link lands on its own story"
		);
	}
}
