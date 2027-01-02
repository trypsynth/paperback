use super::*;

/// A cover, and pages with `numbers` after it, each of ten characters.
fn book(numbers: &[&str]) -> DocumentSession {
	let mut buffer = DocumentBuffer::with_content("The mill.\n".repeat(numbers.len() + 1));
	for (index, number) in numbers.iter().enumerate() {
		let position = DocPos::from_raw((index + 1) * 10);
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position).with_reference((*number).to_string()));
	}
	session_from_buffer(buffer)
}

fn number_at(session: &DocumentSession, position: usize) -> Option<String> {
	session.page_number_at(DocPos::from_raw(position))
}

#[test]
fn a_page_goes_by_the_number_the_book_gives_it() {
	let session = book(&["xi", "xii", "", "1"]);
	let numbers = session.page_numbers();
	assert!(numbers.are_the_books());
	assert_eq!((numbers.get(1), numbers.get(2), numbers.get(4)), (Some("xi"), Some("xii"), Some("1")));
	assert_eq!((numbers.get(3), numbers.get(5)), (None, None), "a page without a number, and no page at all");
	assert_eq!((numbers.count(), numbers.last()), (4, Some("1")));
	assert_eq!(number_at(&session, 25).as_deref(), Some("xii"));
	assert_eq!(number_at(&session, 35), None);
}

#[test]
fn text_ahead_of_a_books_first_page_has_no_number() {
	assert_eq!(number_at(&book(&["10", "12"]), 5), None);
}

#[test]
fn pages_are_counted_when_the_book_gives_no_numbers() {
	let session = book(&["", ""]);
	let numbers = session.page_numbers();
	assert!(!numbers.are_the_books());
	assert_eq!((numbers.get(1), numbers.get(2), numbers.get(3)), (Some("1"), Some("2"), None));
	assert_eq!(number_at(&session, 5).as_deref(), Some("1"), "text ahead of the first page counts as page 1");
	assert_eq!(number_at(&session, 25).as_deref(), Some("2"));
	assert_eq!(number_at(&session_with_content("no pages"), 0), None);
}

#[test]
fn a_page_is_found_by_its_number() {
	let numbers = book(&["xi", "xii", "", "1", "3"]).page_numbers();
	assert_eq!(numbers.find("xii", 0), Some(2));
	assert_eq!(numbers.find(" 3 ", 0), Some(5));
	assert_eq!(numbers.find("2", 0), None);
	assert_eq!(numbers.find("", 0), None);
	assert_eq!(book(&["", ""]).page_numbers().find("2", 0), Some(2));
}

#[test]
fn case_matters_only_when_it_tells_two_pages_apart() {
	let numbers = book(&["xii", "A1", "XII"]).page_numbers();
	assert_eq!(numbers.find("a1", 0), Some(2));
	assert_eq!(numbers.find("XII", 0), Some(3));
	assert_eq!(numbers.find("Xii", 0), Some(1));
}

#[test]
fn a_number_used_twice_leads_to_the_next_page_with_it() {
	let numbers = book(&["1", "2", "1", "2"]).page_numbers();
	assert_eq!(numbers.find("2", 0), Some(2));
	assert_eq!(numbers.find("2", 2), Some(4));
	assert_eq!(numbers.find("2", 4), Some(2));
	assert_eq!(numbers.find("1", 2), Some(3));
}

#[test]
fn a_number_used_once_is_found_from_its_own_page() {
	assert_eq!(book(&["1", "2"]).page_numbers().find("2", 2), Some(2));
}
