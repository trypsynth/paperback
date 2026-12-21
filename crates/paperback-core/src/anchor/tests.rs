use super::*;

const OLD: &str = "Chapter One\n\nIt was the best of times, it was the worst of times, it was the age of wisdom, it was the age of foolishness.\n\nChapter Two\n\nThere were a king with a large jaw and a queen with a plain face, on the throne of England; there were others elsewhere.\n";

fn document(text: &str) -> Document {
	let mut document = Document::new();
	document.set_buffer(DocumentBuffer::with_content(text.to_string()));
	document
}

fn position(text: &str, words: &str) -> DocPos {
	DocLen::of(&text[..text.find(words).unwrap()]).as_pos()
}

/// Where the place before `words` in `old` is found in `new`.
fn moved(old: &str, words: &str, new: &str) -> Option<Landing> {
	let old_document = document(old);
	let at = position(old, words);
	let anchor = Anchor::at(&old_document, at);
	find(&[(at, &anchor)], old_document.buffer.len(), &document(new))[0]
}

#[test]
fn a_place_is_found_after_text_is_added_before_it() {
	let new = format!("A preface.\n\n{OLD}");
	assert_eq!(moved(OLD, "queen", &new).unwrap().start, position(&new, "queen"));
}

#[test]
fn lines_joined_or_blank_lines_dropped_make_no_difference() {
	let new = OLD.replace("\n\n", "\n").replace(", ", ",\n");
	assert_eq!(moved(OLD, "it was the age of wisdom", &new).unwrap().start, position(&new, "it was the age of wisdom"));
}

#[test]
fn the_words_on_one_side_are_enough() {
	let new = OLD.replace("There were a king with a large jaw", "There was a monarch");
	assert_eq!(moved(OLD, "and a queen", &new).unwrap().start, position(&new, "and a queen"));
}

#[test]
fn the_end_of_a_range_stays_on_its_last_letter() {
	let new = format!("New.\n{}", OLD.replace("times, it", "times,\n\n   it"));
	let landing = moved(OLD, " it was the worst", &new).unwrap();
	assert_eq!(landing.end, position(&new, "\n\n   it was the worst"));
	assert_eq!(landing.start, position(&new, "it was the worst"));
}

#[test]
fn a_repeated_passage_goes_to_the_nearest() {
	let old = "The same line, over and over again.\n".repeat(40);
	let at = DocPos::from_raw(36 * 20);
	let old_document = document(&old);
	let anchor = Anchor::at(&old_document, at);
	let landing = find(&[(at, &anchor)], old_document.buffer.len(), &old_document)[0].unwrap();
	assert_eq!(landing.start, at);
}

#[test]
fn letters_of_more_than_one_byte_are_counted_as_letters() {
	let old = "Съешь ещё этих мягких французских булок, да выпей чаю. Широкая электрификация южных губерний даст мощный толчок.";
	let new = format!("Предисловие.\n{old}");
	assert_eq!(moved(old, "чаю", &new).unwrap().start, position(&new, "чаю"));
}

#[test]
fn a_place_whose_words_are_gone_goes_as_far_into_its_section() {
	let with_toc = |text: &str| {
		let mut document = document(text);
		document.toc_items = ["Chapter One", "Chapter Two"]
			.map(|name| TocItem::new(name.to_string(), String::new(), position(text, name)))
			.to_vec();
		document
	};
	let old = with_toc(OLD);
	let at = position(OLD, "queen");
	let anchor = Anchor::at(&old, at);
	let new = format!(
		"{}\n\nChapter One\n\nAll different here.\n\nChapter Two\n\n{}",
		"Preface. ".repeat(50),
		"Nothing the same. ".repeat(20)
	);
	let places = [(at, &anchor)];
	assert_eq!(find(&places, old.buffer.len(), &with_toc(&new)), [None]);
	let landing = find_or_estimate(&places, old.buffer.len(), &with_toc(&new))[0];
	assert_eq!(landing.start, position(&new, "Chapter Two") + (at - position(OLD, "Chapter Two")));
}

#[test]
fn a_text_with_nothing_in_it_finds_nothing() {
	assert_eq!(moved("\n\n\n", "\n", "\n\n"), None);
	assert_eq!(moved(OLD, "queen", ""), None);
}
