use std::{env, fs, fs::File, io::Write, path::Path};

use zip::{ZipWriter, write::FileOptions};

use super::*;
use crate::{
	ConfigManagerFfi,
	config::ConfigManager,
	document::DocLen,
	types::{NavDirection, NavTarget},
	util::test_support::TempDir,
};

#[test]
fn first_content_line_after_skips_headers_and_blank_lines() {
	let session = session_with_content("27\n\nChapter One\nThe old house stood at the end of the lane.\n");
	assert_eq!(session.first_content_line_after(0.into()), "Chapter One");
}

#[test]
fn first_content_line_after_skips_bare_page_number_header() {
	let session = session_with_content("27\n\nThe old house stood at the end of the lane.\n");
	assert_eq!(session.first_content_line_after(0.into()), "The old house stood at the end of the lane.");
}

#[test]
fn first_content_line_after_returns_empty_without_content() {
	let session = session_with_content("27\n\n");
	assert_eq!(session.first_content_line_after(0.into()), "");
}

#[test]
fn first_content_line_after_reads_ranges_after_astral_characters() {
	let session = session_with_content("😀\n\n27\nA 😀 paragraph.\nLast line");
	assert_eq!(session.first_content_line_after(0.into()), "A 😀 paragraph.");
}

#[test]
fn navigation_result_constructors_have_expected_flags() {
	let not_found = NavigationResult::not_found();
	assert!(!not_found.found);
	assert!(!not_found.not_supported);
	let not_supported = NavigationResult::not_supported();
	assert!(!not_supported.found);
	assert!(not_supported.not_supported);
}

#[test]
fn link_activation_result_not_found_defaults() {
	let result = LinkActivationResult::not_found();
	assert!(!result.found);
	assert_eq!(result.action, LinkAction::NotFound);
	assert_eq!(result.offset, 0);
	assert_eq!(result.url, "");
}

#[test]
fn set_history_clamps_out_of_range_index() {
	let mut session = sample_session(ParserFlags::NONE);
	session.set_history(&[10.into(), 20.into()], 99);
	let (history, index) = session.get_history();
	assert_eq!(history, &[10, 20]);
	assert_eq!(index, 1);
}

#[test]
fn set_history_empty_resets_index_to_zero() {
	let mut session = sample_session(ParserFlags::NONE);
	session.set_history(&[], 99);
	let (history, index) = session.get_history();
	assert!(history.is_empty());
	assert_eq!(index, 0);
}

#[test]
fn record_jump_keeps_only_jumps_worth_returning_from() {
	let mut session = sample_session(ParserFlags::NONE);
	session.record_jump(100.into(), 450.into());
	session.record_jump(450.into(), 500.into());
	session.record_jump(500.into(), 900.into());
	let (history, index) = session.get_history();
	assert_eq!(history, &[100, 500]);
	assert_eq!(index, 1);
}

// #835: going back from a contents link landed at the top of the contents, not the entry chosen.
#[test]
fn going_back_returns_to_the_line_the_jump_started_from() {
	let mut session = sample_session(ParserFlags::NONE);
	let contents_top = DocPos::from(1_000);
	let entry = DocPos::from(1_600);
	let introduction = DocPos::from(40_000);
	session.record_jump(0.into(), contents_top);
	session.record_jump(entry, introduction);
	let back = session.history_go_back(introduction);
	assert!(back.found);
	assert_eq!(back.offset, entry, "back goes to the entry, not to {contents_top}");
}

// The other half of #835: back from Ctrl+Home landed at the start of the chapter, not the paragraph being read.
#[test]
fn going_back_from_the_start_of_the_document_returns_to_the_paragraph_being_read() {
	let mut session = sample_session(ParserFlags::NONE);
	let chapter = DocPos::from(20_000);
	let paragraph = DocPos::from(24_500);
	session.record_jump(500.into(), chapter);
	session.record_jump(paragraph, 0.into());
	let back = session.history_go_back(0.into());
	assert!(back.found);
	assert_eq!(back.offset, paragraph);
	let forward = session.history_go_forward(paragraph);
	assert!(forward.found);
	assert_eq!(forward.offset, 0);
}

#[test]
fn nav_helpers_build_expected_request() {
	assert_eq!(DocumentSession::nav_direction(true), NavDirection::Next);
	assert_eq!(DocumentSession::nav_direction(false), NavDirection::Previous);
	let req = DocumentSession::nav_request(7.into(), true, false, NavTarget::Heading, 2);
	assert_eq!(req.position, 7);
	assert!(req.wrap);
	assert_eq!(req.direction, NavDirection::Previous);
	assert_eq!(req.target, NavTarget::Heading);
	assert_eq!(req.level_filter, 2);
}

#[test]
fn navigate_section_returns_not_supported_without_flag() {
	let session = sample_session(ParserFlags::NONE);
	let result = session.navigate_section(0.into(), false, true);
	assert!(!result.found);
	assert!(result.not_supported);
}

#[test]
fn navigate_list_and_list_item_require_support_flag() {
	let session = sample_session(ParserFlags::NONE);
	assert!(session.navigate_list(0.into(), false, true).not_supported);
	assert!(session.navigate_list_item(0.into(), false, true).not_supported);
	let session = sample_session(ParserFlags::SUPPORTS_LISTS);
	assert!(!session.navigate_list(0.into(), false, true).not_supported);
	assert!(!session.navigate_list_item(0.into(), false, true).not_supported);
}

#[test]
fn history_navigation_returns_not_found_when_empty() {
	let mut session = sample_session(ParserFlags::NONE);
	assert!(!session.history_go_back(0.into()).found);
	assert!(!session.history_go_forward(0.into()).found);
}

#[test]
fn history_navigation_updates_index_and_returns_targets() {
	let mut session = sample_session(ParserFlags::NONE);
	session.set_history(&[10.into(), 20.into(), 30.into()], 2);
	let back = session.history_go_back(30.into());
	assert!(back.found);
	assert_eq!(back.offset, 20);
	let forward = session.history_go_forward(20.into());
	assert!(forward.found);
	assert_eq!(forward.offset, 30);
}

#[test]
fn navigate_page_returns_found_and_page_marker_index() {
	let session = sample_session(ParserFlags::NONE);
	let result = session.navigate_page(0.into(), false, true);
	assert!(result.found);
	assert!(!result.not_supported);
	assert_eq!(result.offset, 8);
	assert!(result.marker_index >= 0);
}

#[test]
fn navigate_link_returns_found_when_link_exists() {
	let session = sample_session(ParserFlags::NONE);
	let result = session.navigate_link(0.into(), false, true);
	assert!(result.found);
	assert!(!result.not_supported);
	assert_eq!(result.offset, 6);
}

#[test]
fn navigate_table_and_separator_return_found() {
	let session = sample_session(ParserFlags::NONE);
	let table = session.navigate_table(0.into(), false, true);
	assert!(table.found);
	assert_eq!(table.offset, 12);
	let separator = session.navigate_separator(0.into(), false, true);
	assert!(separator.found);
	assert_eq!(separator.offset, 5);
}

#[test]
fn navigate_heading_respects_level_support() {
	let session = sample_session(ParserFlags::NONE);
	let any_level = session.navigate_heading(0.into(), true, true, 0);
	assert!(!any_level.not_supported);
	assert!(any_level.found);
	let missing_level = session.navigate_heading(0.into(), true, true, 2);
	assert!(missing_level.not_supported);
	assert!(!missing_level.found);
}

#[test]
fn navigate_section_returns_found_when_flag_enabled() {
	let session = sample_session(ParserFlags::SUPPORTS_SECTIONS);
	let result = session.navigate_section(0.into(), true, true);
	assert!(result.found);
	assert!(!result.not_supported);
}

/// A plain audio bundle has no newlines, so the line around any marker is the whole book of blanks.
#[test]
fn navigate_section_in_an_audio_only_book_announces_the_file_name() {
	let mut buffer = DocumentBuffer::new();
	for name in ["Track 1", "Track 2", "Track 3"] {
		let position = buffer.end();
		buffer.append(" ");
		buffer.add_marker(Marker::new(MarkerType::SectionBreak, position).with_text(name.to_string()));
	}
	let mut doc = Document::new().with_title("Some Audiobook".to_string());
	doc.set_buffer(buffer);
	doc.audio_only = true;
	let session = DocumentSession {
		handle: DocumentHandle::new(doc),
		file_path: "Some Audiobook.zip".to_string(),
		history: Vec::new(),
		history_index: 0,
		parser_flags: ParserFlags::SUPPORTS_SECTIONS,
		parse_settings: ParseSettings::default(),
		password: String::new(),
		display: Display::default(),
	};
	let second = session.navigate_section(0.into(), false, true);
	assert!(second.found);
	assert_eq!(second.marker_text, "Track 2");
	let back = session.navigate_section(second.offset, false, false);
	assert!(back.found);
	assert_eq!(back.marker_text, "Track 1");
}

#[test]
fn navigate_bookmark_and_note_return_not_found_with_empty_config() {
	let session = sample_session(ParserFlags::NONE);
	let config = ConfigManager::new();
	assert!(!session.navigate_bookmark(&config, "book.epub", 0.into(), false, true).found);
	assert!(!session.navigate_note(&config, "book.epub", 0.into(), false, true).found);
}

/// A document opened from a link is parsed from a temporary copy but remembered under the link.
#[test]
fn navigate_bookmark_reads_the_bookmarks_of_the_path_given() {
	let session = sample_session(ParserFlags::NONE);
	let mut config = ConfigManager::in_memory();
	config.add_bookmark("https://example.org/book.epub", 6.into(), 6.into(), "");
	config.add_bookmark("book.epub", 12.into(), 12.into(), "");
	let first = session.navigate_bookmark(&config, "https://example.org/book.epub", 0.into(), false, true);
	assert_eq!((true, DocPos::from(6)), (first.found, first.offset));
	assert!(!session.navigate_bookmark(&config, "https://example.org/book.epub", 6.into(), false, true).found);
}

#[test]
fn bookmark_display_at_position_reads_the_bookmarks_of_the_path_given() {
	let session = sample_session(ParserFlags::NONE);
	let mut config = ConfigManager::in_memory();
	config.add_bookmark("https://example.org/book.epub", 6.into(), 6.into(), "saved under the link");
	config.add_bookmark("book.epub", 12.into(), 12.into(), "saved under the copy");
	let display = session.bookmark_display_at_position(&config, "https://example.org/book.epub", 6.into());
	assert_eq!((true, "saved under the link"), (display.found, display.note.as_str()));
	assert!(!session.bookmark_display_at_position(&config, "https://example.org/book.epub", 12.into()).found);
}

#[test]
fn bookmark_display_at_position_returns_not_found_without_data() {
	let session = sample_session(ParserFlags::NONE);
	let config = ConfigManager::new();
	let display = session.bookmark_display_at_position(&config, "book.epub", 0.into());
	assert!(!display.found);
	assert_eq!(display.note, "");
	assert_eq!(display.snippet, "");
}

#[test]
fn bookmark_display_at_position_reads_snippet_in_positions() {
	let content = "\u{1F600} intro\nfirst line\nsecond \u{1F600} line\nthird";
	let session = session_with_content(content);
	let pos = |needle: &str| DocLen::of(&content[..content.find(needle).unwrap()]).as_pos();
	let mut config = ConfigManager::in_memory();
	let range_start = pos("line\nsecond");
	let range_end = pos("\nsecond");
	config.add_bookmark("book.epub", range_start, range_end, "");
	config.add_bookmark("book.epub", pos("third"), pos("third"), "");
	config.add_bookmark("book.epub", pos("second"), pos("second"), "");
	assert_eq!(session.bookmark_display_at_position(&config, "book.epub", range_start).snippet, "line");
	assert_eq!(session.bookmark_display_at_position(&config, "book.epub", pos("third")).snippet, "third");
	assert_eq!(
		session.bookmark_display_at_position(&config, "book.epub", pos("second")).snippet,
		"second \u{1F600} line"
	);
}

#[test]
fn bookmark_rows_carry_their_text_and_start_nearest_the_reader() {
	let content = "first line\nsecond line\nthird";
	let session = session_with_content(content);
	let pos = |needle: &str| DocLen::of(&content[..content.find(needle).unwrap()]).as_pos();
	let config = ConfigManagerFfi::in_memory();
	config.with_mut(|c| {
		c.add_bookmark("book.epub", pos("second"), pos("second"), "a note");
		c.add_bookmark("book.epub", pos("line\nsecond"), pos("\nsecond"), "");
	});
	let all = session.bookmark_rows(&config, "book.epub".into(), pos("third"), ffi::BookmarkFilterType::All);
	let shown: Vec<_> = all.rows.iter().map(|r| (r.snippet.as_str(), r.note.as_str())).collect();
	assert_eq!(vec![("line", ""), ("second line", "a note")], shown);
	assert_eq!(1, all.closest_index);
	let notes = session.bookmark_rows(&config, "book.epub".into(), 0.into(), ffi::BookmarkFilterType::NotesOnly);
	assert_eq!(1, notes.rows.len());
}

/// Covers the seam the narrower tests leave open: the parser stores the file name, but `reader_navigate` decides whether it reaches the UI.
#[test]
fn navigate_section_names_each_file_of_a_real_plain_audio_zip() {
	let dir = env::temp_dir().join("paperback-session-plain-audio-section-nav-test");
	fs::create_dir_all(&dir).unwrap();
	let zip_path = dir.join("Some Audiobook.zip");
	{
		let file = File::create(&zip_path).unwrap();
		let mut writer = ZipWriter::new(file);
		for entry in ["Track 2.mp3", "Track 10.mp3", "Track 1.mp3"] {
			writer.start_file(entry, FileOptions::<()>::default()).unwrap();
			writer.write_all(b"fake-audio").unwrap();
		}
		writer.finish().unwrap();
	}
	let session = DocumentSession::new(&zip_path.to_string_lossy(), "", "", ParseSettings::default())
		.expect("plain audio zip opens");
	let mut announced = Vec::new();
	let mut position = session.document_len().as_pos();
	for _ in 0..3 {
		let result = session.navigate_section(position, false, false);
		assert!(result.found);
		announced.push(result.marker_text.clone());
		position = result.offset;
	}
	assert_eq!(announced, vec!["Track 10", "Track 2", "Track 1"]);
	assert!(!session.navigate_section(position, false, false).found, "no file before the first to step onto");
}

/// A vocabulary book (#1383) with no headings of its own, whose contents point at the word in the middle of each entry's line.
fn write_epub_with_contents_inside_lines(path: &Path) {
	let mut writer = ZipWriter::new(fs::File::create(path).unwrap());
	for (name, text) in [
		(
			"META-INF/container.xml",
			r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
		),
		(
			"content.opf",
			r#"<package xmlns="http://www.idpf.org/2007/opf" version="2.0"><metadata/><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="words" href="words.html" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="words"/></spine></package>"#,
		),
		(
			"toc.ncx",
			r#"<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><navMap><navPoint id="a"><navLabel><text>VANGUARD</text></navLabel><content src="words.html#a"/></navPoint><navPoint id="b"><navLabel><text>CONCUR</text></navLabel><content src="words.html#b"/></navPoint></navMap></ncx>"#,
		),
		(
			"words.html",
			r#"<html><body><p>Level 1</p><p>Word 17: <span id="a"></span>VANGUARD (VAN-gahrd)</p><p>The forefront of an action.</p><p>Word 18: <span id="b"></span>CONCUR (kun-KUR)</p><p>To agree.</p></body></html>"#,
		),
	] {
		writer.start_file(name, FileOptions::<()>::default()).unwrap();
		writer.write_all(text.as_bytes()).unwrap();
	}
	writer.finish().unwrap();
}

#[test]
fn a_heading_made_from_a_contents_entry_inside_a_line_reads_the_whole_line() {
	let dir = TempDir::new("contents_inside_lines");
	let path = dir.join("words.epub");
	write_epub_with_contents_inside_lines(&path);
	let session = DocumentSession::new(&path.to_string_lossy(), "", "", ParseSettings::default()).unwrap();
	let first = session.navigate_heading(0.into(), false, true, 0);
	assert_eq!(first.marker_text, "Word 17: VANGUARD (VAN-gahrd)");
	let second = session.navigate_heading(first.offset, false, true, 0);
	assert_eq!(second.marker_text, "Word 18: CONCUR (kun-KUR)");
	let headings: Vec<String> = session.heading_tree(0.into()).items.into_iter().map(|item| item.text).collect();
	assert_eq!(headings, ["Word 17: VANGUARD (VAN-gahrd)", "Word 18: CONCUR (kun-KUR)"]);
	let contents: Vec<&str> = session.handle.document().toc_items.iter().map(|item| item.name.as_str()).collect();
	assert_eq!(contents, ["VANGUARD", "CONCUR"], "the contents keep the book's own labels");
}
