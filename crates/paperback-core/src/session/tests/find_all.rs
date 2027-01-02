use super::*;
use crate::reader_core::SearchOptions;

fn session_with_marks(content: &str, markers: Vec<Marker>) -> DocumentSession {
	let mut buffer = DocumentBuffer::with_content(content.to_string());
	for marker in markers {
		buffer.add_marker(marker);
	}
	session_from_buffer(buffer)
}

#[test]
fn find_all_groups_by_line_and_orders_rows() {
	let session = session_with_content("alpha beta\ngamma beta\n\ndelta beta\n");
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	assert_eq!(rows.len(), 3, "the blank middle line holds no match and is skipped");
	assert_eq!(rows[0].text, "alpha beta");
	assert_eq!(rows[1].text, "gamma beta");
	assert_eq!(rows[2].text, "delta beta");
	assert_eq!(rows[0].page, None);
	assert!(rows.iter().all(|row| row.matches.len() == 1));
}

#[test]
fn find_all_dedupes_by_line_identity_not_text() {
	let session = session_with_content("same word same\nother\nsame word same\n");
	let rows = session.find_all_lines("same", SearchOptions::empty());
	assert_eq!(rows.len(), 2, "two identical sentences on two lines are two rows");
	assert_eq!(rows[0].text, "same word same");
	assert_eq!(rows[1].text, "same word same");
	assert_eq!(rows[0].matches.len(), 2, "both occurrences on the line are kept on its one row");
	assert_eq!(rows[1].matches.len(), 2);
	assert_eq!((rows[0].matches[0].start, rows[0].matches[0].end), (0.into(), 4.into()));
	assert_eq!((rows[0].matches[1].start, rows[0].matches[1].end), (10.into(), 14.into()));
}

#[test]
fn find_all_multiple_matches_on_a_line_preserve_order() {
	let session = session_with_content("a a a\n");
	let rows = session.find_all_lines("a", SearchOptions::empty());
	assert_eq!(rows.len(), 1);
	let spans = &rows[0].matches;
	assert_eq!(spans.len(), 3);
	assert_eq!((spans[0].start, spans[0].end), (0.into(), 1.into()));
	assert_eq!((spans[1].start, spans[1].end), (2.into(), 3.into()));
	assert_eq!((spans[2].start, spans[2].end), (4.into(), 5.into()));
}

#[test]
fn find_all_respects_case_and_whole_word() {
	let session = session_with_content("The cat. the the theatre\n");
	let options = SearchOptions::WHOLE_WORD | SearchOptions::MATCH_CASE;
	let rows = session.find_all_lines("the", options);
	assert_eq!(rows.len(), 1);
	assert_eq!(rows[0].matches.len(), 2, "\"The\" and \"theatre\" are excluded");
}

#[test]
fn find_all_uses_regex_and_real_spans() {
	let session = session_with_content("a12 b345 c6\n");
	let rows = session.find_all_lines(r"\d+", SearchOptions::REGEX);
	assert_eq!(rows.len(), 1);
	let spans = &rows[0].matches;
	assert_eq!(spans.len(), 3);
	assert_eq!((spans[0].start, spans[0].end), (1.into(), 3.into()));
	assert_eq!((spans[1].start, spans[1].end), (5.into(), 8.into()));
	assert_eq!((spans[2].start, spans[2].end), (10.into(), 11.into()));
}

#[test]
fn find_all_without_page_markers_reports_no_page() {
	let session = session_with_content("just beta here\n");
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	assert_eq!(rows.len(), 1);
	assert_eq!(rows[0].page, None);
}

#[test]
fn find_all_assigns_pages_from_page_break_markers() {
	let session = session_with_marks(
		"aaa beta\nbbb beta\nccc beta\n",
		vec![
			Marker::new(MarkerType::PageBreak, 0.into()),
			Marker::new(MarkerType::PageBreak, 9.into()),
			Marker::new(MarkerType::PageBreak, 18.into()),
		],
	);
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	assert_eq!(rows.len(), 3);
	let pages: Vec<_> = rows.iter().map(|row| row.page.as_deref()).collect();
	assert_eq!(pages, [Some("1"), Some("2"), Some("3")]);
}

#[test]
fn find_all_gives_a_line_the_books_own_page_number() {
	let page = |position: usize, number: &str| {
		Marker::new(MarkerType::PageBreak, DocPos::from_raw(position)).with_reference(number.to_string())
	};
	let session = session_with_marks("aaa beta\nbbb beta\nccc beta\n", vec![page(9, "xii"), page(18, "1")]);
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	let pages: Vec<_> = rows.iter().map(|row| row.page.as_deref()).collect();
	assert_eq!(pages, [None, Some("xii"), Some("1")]);
}

#[test]
fn find_all_keeps_the_whole_line_across_an_astral_char() {
	let session = session_with_content("beta 😀 beta\n");
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	assert_eq!(rows.len(), 1);
	assert_eq!(rows[0].text, "beta 😀 beta");
	assert_eq!(rows[0].matches.len(), 2);
}

#[test]
fn find_all_counts_an_astral_char_as_one_position() {
	let session = session_with_content("beta 😀 beta\n");
	let rows = session.find_all_lines("beta", SearchOptions::empty());
	assert_eq!((rows[0].matches[1].start, rows[0].matches[1].end), (7.into(), 11.into()));
}

#[test]
fn find_all_is_empty_for_no_matches_or_empty_query() {
	let session = session_with_content("nothing to see\n");
	assert!(session.find_all_lines("zzz", SearchOptions::empty()).is_empty());
	assert!(session.find_all_lines("", SearchOptions::empty()).is_empty());
}
