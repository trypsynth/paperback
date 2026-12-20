use super::*;
use crate::{
	document::{DocLen, DocPos, TocItem},
	ocr::image_only_placeholder,
};

fn session_with_image_only_page() -> DocumentSession {
	let placeholder = image_only_placeholder();
	// The wording depends on the platform's OCR support and can be translated.
	let page_three_offset = 9 + DocLen::of(&placeholder).get() + 1;
	let content = format!("page one\n{placeholder}\npage three\n");
	let mut buffer = DocumentBuffer::with_content(content);
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 0.into()));
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 9.into()));
	buffer.add_marker(Marker::new(MarkerType::ImageOnlyPage, 9.into()));
	buffer.add_marker(Marker::new(MarkerType::PageBreak, page_three_offset.into()));
	session_from_buffer(buffer)
}

#[test]
fn line_bounds_at_and_line_text_at_return_the_containing_line() {
	let session = session_with_content("aaa\nbbb\nccc");
	assert_eq!(session.line_bounds_at(0.into()), Some((0.into(), 3.into())));
	assert_eq!(session.line_text_at(0.into()), "aaa");
	assert_eq!(session.line_bounds_at(5.into()), Some((4.into(), 7.into())));
	assert_eq!(session.line_text_at(5.into()), "bbb");
	assert_eq!(session.line_bounds_at(11.into()), Some((8.into(), 11.into())));
	assert_eq!(session.line_text_at(11.into()), "ccc");
}

#[test]
fn image_only_pages_reports_the_page_number_and_offset() {
	let session = session_with_image_only_page();
	assert_eq!(session.image_only_pages(), vec![(2, 9.into())]);
}

#[test]
fn image_only_page_at_matches_anywhere_on_the_placeholder_line() {
	let session = session_with_image_only_page();
	let page_three_offset = session.page_position(3).unwrap();
	for position in (9..page_three_offset.get()).map(DocPos::from) {
		assert_eq!(session.image_only_page_at(position), Some(9.into()), "caret at {position}");
	}
	assert_eq!(session.image_only_page_at(0.into()), None);
	assert_eq!(session.image_only_page_at(8.into()), None);
	assert_eq!(session.image_only_page_at(page_three_offset), None);
	assert_eq!(session.image_only_page_at(page_three_offset + 2.into()), None);
}

#[test]
fn replace_image_only_pages_swaps_the_line_and_clears_the_marker() {
	let mut session = session_with_image_only_page();
	let page_three_offset = session.page_position(3).unwrap();
	assert_eq!(session.line_text_at(page_three_offset), "page three");
	let outcome = session.replace_image_only_pages(&[(9.into(), "recognized text".to_string())]);
	assert_eq!(session.line_text_at(9.into()), "recognized text");
	assert!(session.image_only_pages().is_empty());
	assert_eq!(session.image_only_page_at(9.into()), None);
	assert_eq!(outcome.shown.total_delta, 25 - i64::try_from(page_three_offset).unwrap());
	assert_eq!(session.page_position(3).unwrap(), 25);
	assert_eq!(session.line_text_at(session.page_position(3).unwrap()), "page three");
}

#[test]
fn replace_image_only_pages_ignores_offsets_that_are_not_placeholders() {
	let mut session = session_with_image_only_page();
	let outcome = session.replace_image_only_pages(&[(0.into(), "not a placeholder".to_string())]);
	assert_eq!(outcome.shown.total_delta, 0);
	assert_eq!(session.line_text_at(0.into()), "page one");
	assert_eq!(session.image_only_pages(), vec![(2, 9.into())]);
}

/// Breaks come from the buffer's running position, so a fixture with an astral character still lines up.
fn session_with_paged_lines(lines: &[&str]) -> DocumentSession {
	let mut buffer = DocumentBuffer::new();
	for line in lines {
		buffer.add_marker(Marker::new(MarkerType::PageBreak, buffer.end()));
		buffer.append(line);
		buffer.append("\n");
	}
	session_from_buffer(buffer)
}

/// Two breaks at one offset, as the PDF parser leaves for a blank page.
fn session_with_blank_middle_page() -> DocumentSession {
	let mut buffer = DocumentBuffer::new();
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 0.into()));
	buffer.append("page one\n");
	buffer.add_marker(Marker::new(MarkerType::PageBreak, buffer.end()));
	buffer.add_marker(Marker::new(MarkerType::PageBreak, buffer.end()));
	buffer.append("page three\n");
	session_from_buffer(buffer)
}

fn marker_count(session: &DocumentSession, mtype: MarkerType) -> usize {
	session.handle.document().buffer.markers.iter().filter(|marker| marker.mtype == mtype).count()
}

#[test]
fn page_text_bounds_covers_each_page_and_ends_the_last_one_at_the_document_end() {
	let session = session_with_paged_lines(&["page one", "page two", "page three"]);
	assert_eq!(session.page_text_bounds(1), Some((0.into(), 9.into())));
	assert_eq!(session.page_text_bounds(2), Some((9.into(), 18.into())));
	assert_eq!(session.page_text_bounds(3), Some((18.into(), 29.into())));
	assert_eq!(session.page_text_bounds(4), None);
	assert_eq!(session.page_text_bounds(0), None);
	assert_eq!(session.page_text_bounds(-1), None);
}

#[test]
fn page_text_bounds_of_a_blank_page_is_empty_rather_than_negative() {
	let session = session_with_blank_middle_page();
	assert_eq!(session.page_text_bounds(2), Some((9.into(), 9.into())));
	let mut session = session;
	session.replace_ocr_pages(&[(2, "found something".to_string())]);
	assert_eq!(session.line_text_at(9.into()), "found something");
	assert_eq!(session.page_count(), 3);
}

/// Callers pass ASCII, whose byte and position lengths agree.
fn expected_delta(new_text: &str, old_text: &str) -> i64 {
	i64::try_from(new_text.len()).unwrap_or(0) - i64::try_from(old_text.len()).unwrap_or(0)
}

#[test]
fn replace_ocr_pages_swaps_a_text_page_and_leaves_the_pagination_alone() {
	let mut session = session_with_paged_lines(&["page one", "page two", "page three"]);
	let before = session.page_position(3).unwrap();
	let outcome = session.replace_ocr_pages(&[(2, "NEW".to_string())]);
	assert_eq!(outcome.shown.total_delta, expected_delta("NEW\n", "page two\n"));
	assert_eq!(session.page_count(), 3);
	assert_eq!(
		i64::try_from(session.page_position(3).unwrap()).unwrap(),
		i64::try_from(before).unwrap() + outcome.shown.total_delta
	);
	assert_eq!(session.current_page(session.page_position(3).unwrap()), 3);
}

#[test]
fn replace_ocr_pages_leaves_the_next_page_starting_on_its_own_line() {
	let mut session = session_with_paged_lines(&["page one", "page two", "page three"]);
	session.replace_ocr_pages(&[(2, "NEW".to_string())]);
	assert_eq!(session.line_text_at(session.page_position(3).unwrap()), "page three");
	assert_eq!(session.line_bounds_at(session.page_position(3).unwrap()), Some((13.into(), 23.into())));
}

#[test]
fn replace_ocr_pages_discards_the_markers_inside_a_replaced_text_page() {
	let mut buffer = DocumentBuffer::with_content("page one\npage two\npage three\n".to_string());
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 0.into()));
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 9.into()));
	buffer.add_marker(Marker::new(MarkerType::Heading1, 10.into()).with_level(1).with_text("Two".to_string()));
	buffer.add_marker(
		Marker::new(MarkerType::Link, 12.into())
			.with_text("two".to_string())
			.with_reference("https://example.com".to_string()),
	);
	buffer.add_marker(Marker::new(MarkerType::PageBreak, 18.into()));
	let mut session = session_from_buffer(buffer);
	session.replace_ocr_pages(&[(2, "NEW".to_string())]);
	assert_eq!(marker_count(&session, MarkerType::Heading1), 0);
	assert_eq!(marker_count(&session, MarkerType::Link), 0);
	assert_eq!(marker_count(&session, MarkerType::PageBreak), 3);
}

#[test]
fn replace_ocr_pages_still_takes_the_placeholder_path_for_an_image_only_page() {
	let mut session = session_with_image_only_page();
	let placeholder_len = i64::try_from(DocLen::of(&image_only_placeholder())).unwrap();
	let outcome = session.replace_ocr_pages(&[(2, "recognized".to_string())]);
	assert_eq!(session.line_text_at(9.into()), "recognized");
	assert_eq!(outcome.shown.total_delta, 10 - placeholder_len);
	assert_eq!(session.line_text_at(session.page_position(3).unwrap() - DocLen::ONE), "recognized");
	assert_eq!(session.line_text_at(session.page_position(3).unwrap()), "page three");
	assert_eq!(session.image_only_pages(), vec![]);
}

#[test]
fn replace_ocr_pages_ignores_pages_the_document_does_not_have() {
	let mut session = session_with_paged_lines(&["page one", "page two"]);
	let outcome = session.replace_ocr_pages(&[(9, "out of range".to_string())]);
	assert_eq!(outcome.shown.total_delta, 0);
	assert_eq!(session.line_text_at(0.into()), "page one");
	assert_eq!(session.page_count(), 2);
}

#[test]
fn replace_ocr_pages_measures_spans_in_positions() {
	let mut session = session_with_paged_lines(&["\u{1F600} one", "page two", "page three"]);
	let third = session.page_position(3).unwrap();
	assert_eq!(session.line_text_at(third), "page three");
	let outcome = session.replace_ocr_pages(&[(2, "NEW".to_string())]);
	assert_eq!(outcome.shown.total_delta, expected_delta("NEW\n", "page two\n"));
	assert_eq!(
		i64::try_from(session.page_position(3).unwrap()).unwrap(),
		i64::try_from(third).unwrap() + outcome.shown.total_delta
	);
	assert_eq!(session.line_text_at(session.page_position(3).unwrap()), "page three");
}

#[test]
fn a_comic_page_stays_page_aligned_after_being_recognized() {
	let content = format!("{}\n{}\n", image_only_placeholder(), image_only_placeholder());
	let mut buffer = DocumentBuffer::with_content(content);
	for position in [DocPos::ZERO, (DocLen::of(&image_only_placeholder()) + DocLen::ONE).as_pos()] {
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position));
		buffer.add_marker(Marker::new(MarkerType::ImageOnlyPage, position));
	}
	let mut session = session_from_buffer(buffer);
	session.replace_ocr_pages(&[(1, "balloon one".to_string())]);
	assert_eq!(session.image_only_pages(), vec![(2, 12.into())]);
	assert_eq!(session.page_count(), 2);
	assert_eq!(session.line_text_at(0.into()), "balloon one");
	session.replace_ocr_pages(&[(1, "better balloon".to_string())]);
	assert_eq!(session.page_count(), 2);
	assert_eq!(session.line_text_at(0.into()), "better balloon");
	assert_eq!(session.line_text_at(session.page_position(2).unwrap()), image_only_placeholder());
}

#[test]
fn replace_ocr_pages_moves_the_toc_and_history_after_the_page() {
	let mut buffer = DocumentBuffer::new();
	for line in ["a", "b", "c"] {
		buffer.add_marker(Marker::new(MarkerType::PageBreak, buffer.end()));
		buffer.append(line);
		buffer.append("\n");
	}
	let mut doc = Document::new();
	doc.set_buffer(buffer);
	let mut part = TocItem::new("Part".to_string(), String::new(), 0.into());
	part.children.push(TocItem::new("Three".to_string(), String::new(), 4.into()));
	doc.toc_items = vec![part];
	let mut session = session_from_buffer(DocumentBuffer::new());
	session.handle = DocumentHandle::new(doc);
	session.set_history(&[4.into()], 0);
	session.replace_ocr_pages(&[(2, "NEW".to_string())]);
	let toc = &session.handle().document().toc_items;
	assert_eq!(toc[0].offset, DocPos::from(0));
	assert_eq!(toc[0].children[0].offset, DocPos::from(6));
	assert_eq!(session.get_history().0, [DocPos::from(6)]);
}
