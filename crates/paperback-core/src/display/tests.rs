use super::*;
use crate::document::{DocumentBuffer, Marker, TocItem};

const HIDE: DisplaySettings = DisplaySettings {
	hide_images: true,
	math_form: MathForm::AsciiMath,
	math_language: String::new(),
	remove_blank_lines: false,
};

fn pos(raw: usize) -> DocPos {
	DocPos::from_raw(raw)
}

/// `content` with a picture marker over each `[...]`, and a heading over the line `heading` starts.
fn document(content: &str, heading: Option<&str>) -> Document {
	let mut buffer = DocumentBuffer::with_content(content.to_string());
	let mut rest = content;
	let mut offset = 0;
	while let Some(open) = rest.find('[') {
		let close = rest[open..].find(']').unwrap() + open + 1;
		let start = DocLen::of(&content[..offset + open]).as_pos();
		let mtype = if rest[open..].starts_with("[Figure") { MarkerType::Figure } else { MarkerType::Image };
		buffer.add_marker(Marker::new(mtype, start).with_length(DocLen::of(&rest[open..close])));
		offset += close;
		rest = &content[offset..];
	}
	if let Some(heading) = heading {
		let start = DocLen::of(&content[..content.find(heading).unwrap()]).as_pos();
		buffer.add_marker(Marker::new(MarkerType::Heading1, start).with_level(1).with_length(DocLen::of(heading)));
	}
	buffer.markers.sort_by_key(|marker| marker.position);
	let mut doc = Document::new();
	doc.set_buffer(buffer);
	doc
}

fn shown(content: &str) -> String {
	build(&document(content, None), &HIDE).map_or_else(|| content.to_string(), |(doc, _)| doc.buffer.content)
}

#[test]
fn a_picture_on_a_line_of_its_own_takes_its_line_with_it() {
	assert_eq!(shown("One.\n[Image: a cat]\nTwo.\n"), "One.\nTwo.\n");
}

#[test]
fn a_picture_in_a_sentence_leaves_one_space() {
	assert_eq!(shown("A [Image: a cat] sleeps.\n"), "A sleeps.\n");
}

#[test]
fn pictures_side_by_side_leave_one_space() {
	assert_eq!(shown("Font Size [Image: a][Image: b] Print [Image: c] Download\n"), "Font Size Print Download\n");
}

#[test]
fn a_line_of_badges_goes_with_its_line_break() {
	assert_eq!(shown("Title\n[Image: build] [Image: license]\nText.\n"), "Title\nText.\n");
}

#[test]
fn a_table_ending_in_a_hidden_picture_ends_where_its_text_does() {
	let content = "Cell [Image: x]\nAfter.\n";
	let mut doc = document(content, None);
	doc.buffer.add_marker(Marker::new(MarkerType::Table, DocPos::ZERO).with_length(DocLen::of("Cell [Image: x]")));
	doc.buffer.markers.sort_by_key(|marker| marker.position);
	let (shown, _) = build(&doc, &HIDE).unwrap();
	assert_eq!(shown.buffer.content, "Cell\nAfter.\n");
	let table = shown.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Table).unwrap();
	assert_eq!(table.length, DocLen::of("Cell"));
}

#[test]
fn a_picture_before_a_full_stop_takes_the_space_before_it() {
	assert_eq!(shown("the unknowns [Image: x]. Then\n"), "the unknowns. Then\n");
}

#[test]
fn a_picture_between_blank_lines_leaves_one_blank_line() {
	assert_eq!(shown("One.\n\n[Image: a chart]\n\nTwo.\n"), "One.\n\nTwo.\n");
	assert_eq!(shown("[Image: a chart]\n\nTwo.\n"), "Two.\n");
	assert_eq!(shown("One.\n\n[Image: a]\n[Image: b]\n\nTwo.\n"), "One.\n\nTwo.\n");
}

#[test]
fn a_picture_at_the_very_end_takes_the_line_break_before_it() {
	assert_eq!(shown("One.\n[Figure: a map]"), "One.");
}

#[test]
fn pictures_back_to_back_all_go() {
	assert_eq!(shown("One.\n[Image: a]\n[Image: b]\nTwo.\n"), "One.\nTwo.\n");
}

#[test]
fn a_scanned_page_keeps_its_picture() {
	let mut doc = document("[Image: page 1]\n", None);
	doc.buffer.add_marker(Marker::new(MarkerType::ImageOnlyPage, DocPos::ZERO));
	assert!(build(&doc, &HIDE).is_none());
}

#[test]
fn nothing_is_built_without_pictures_or_with_them_shown() {
	assert!(build(&document("No pictures here.\n", None), &HIDE).is_none());
	assert!(build(&document("One.\n[Image: a]\n", None), &DisplaySettings::default()).is_none());
}

#[test]
fn the_picture_markers_go_and_everything_after_moves_back() {
	let mut doc = document("One.\n[Image: a cat]\nTwo.\n", Some("Two."));
	doc.toc_items.push(TocItem::new("Two".to_string(), String::new(), pos(20)));
	doc.id_positions.insert("two".to_string(), pos(20));
	let (shown, _) = build(&doc, &HIDE).unwrap();
	assert!(shown.buffer.markers.iter().all(|marker| marker.mtype == MarkerType::Heading1));
	assert_eq!(shown.buffer.markers[0].position, pos(5));
	assert_eq!(shown.toc_items[0].offset, pos(5));
	assert_eq!(shown.id_positions["two"], pos(5));
}

#[test]
fn a_list_around_an_inline_picture_gets_shorter() {
	let content = "A [Image: x] b.\n";
	let mut doc = document(content, None);
	doc.buffer.add_marker(Marker::new(MarkerType::List, DocPos::ZERO).with_length(DocLen::of(content)));
	doc.buffer.markers.sort_by_key(|marker| marker.position);
	let (shown, _) = build(&doc, &HIDE).unwrap();
	let list = shown.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::List).unwrap();
	assert_eq!(list.length, DocLen::of("A b.\n"));
}

#[test]
fn positions_outside_pictures_go_there_and_back() {
	let (_, map) = build(&document("One.\n[Image: a cat]\nTwo.\n", None), &HIDE).unwrap();
	for parsed in [0, 3, 5 + DocLen::of("[Image: a cat]\n").get(), 25] {
		assert_eq!(map.to_parsed(map.to_shown(pos(parsed))), pos(parsed), "{parsed}");
	}
}

#[test]
fn a_position_on_a_hidden_picture_is_shown_where_it_was() {
	let (_, map) = build(&document("One.\n[Image: a cat]\nTwo.\n", None), &HIDE).unwrap();
	assert_eq!(map.to_shown(pos(9)), pos(5));
	assert_eq!(map.to_parsed(pos(5)), pos(20));
	assert_eq!(map.to_parsed_start(pos(5)), pos(5));
}

const SQUARE: &str = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";

fn words() -> DisplaySettings {
	DisplaySettings { math_form: MathForm::Words, math_language: "en".to_string(), ..DisplaySettings::default() }
}

/// `content` with a formula over each `x^2`, and pictures and a heading as [`document`] puts them.
fn math_document(content: &str, heading: Option<&str>) -> Document {
	let mut doc = document(content, heading);
	for (byte, found) in content.match_indices("x^2") {
		let marker = Marker::new(MarkerType::Formula, DocLen::of(&content[..byte]).as_pos());
		doc.buffer.add_marker(
			marker.with_text(found.to_string()).with_reference(SQUARE.to_string()).with_length(DocLen::of(found)),
		);
	}
	doc.buffer.markers.sort_by_key(|marker| marker.position);
	doc
}

#[test]
fn formulas_are_shown_in_words_with_their_markers_over_them() {
	let (doc, map) = build(&math_document("If x^2 is y, x^2 ends.\n", None), &words()).unwrap();
	assert_eq!(doc.buffer.content, "If x squared is y, x squared ends.\n");
	for marker in &doc.buffer.markers {
		assert_eq!(doc.buffer.text(marker.position..marker.position + marker.length), "x squared");
		assert_eq!((marker.text.as_str(), marker.reference.as_str()), ("x squared", SQUARE));
	}
	assert_eq!(map.to_shown(pos(7)), 13, "is");
	assert_eq!(map.to_parsed(pos(13)), 7);
	assert_eq!(map.to_parsed(pos(8)), 3, "inside the formula is at its start");
	assert_eq!(map.to_shown(pos(5)), 3);
	assert_eq!(map.to_parsed_start(pos(12)), 6, "text put in after a formula doesn't take it in");
}

#[test]
fn a_heading_is_announced_with_its_formula_as_shown() {
	let mut doc = math_document("About x^2\nText.\n", Some("About x^2"));
	doc.buffer.markers.iter_mut().find(|marker| marker.mtype == MarkerType::Heading1).unwrap().text =
		"About x^2".to_string();
	let (doc, _) = build(&doc, &words()).unwrap();
	let heading = doc.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Heading1).unwrap();
	assert_eq!(heading.text, "About x squared");
	assert_eq!(heading.length, DocLen::of("About x squared"));
}

#[test]
fn a_formula_in_a_hidden_picture_goes_with_it() {
	let settings = DisplaySettings { hide_images: true, ..words() };
	let (doc, _) = build(&math_document("One.\n[Image: x^2]\nThen x^2.\n", None), &settings).unwrap();
	assert_eq!(doc.buffer.content, "One.\nThen x squared.\n");
	assert_eq!(doc.buffer.markers.len(), 1);
}

#[test]
fn a_formula_that_cannot_be_written_another_way_keeps_its_text() {
	let mut doc = math_document("If x^2 is y.\n", None);
	doc.buffer.markers[0].reference = "not MathML".to_string();
	assert!(build(&doc, &words()).is_none());
}
