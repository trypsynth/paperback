use std::mem;

use super::*;
use crate::{
	display::DisplaySettings,
	document::{DocLen, DocPos},
	math::MathForm,
	util::test_support::TempDir,
};

const HIDE: DisplaySettings = DisplaySettings {
	hide_images: true,
	math_form: MathForm::AsciiMath,
	math_language: String::new(),
	remove_blank_lines: false,
};
const PICTURE: &str = "[Image: a cat]";

/// Three pages, the second with a picture on a line of its own between two of text.
fn session_with_picture() -> DocumentSession {
	let content = format!("page one\nbefore\n{PICTURE}\nafter\npage three\n");
	let mut buffer = DocumentBuffer::with_content(content.clone());
	for page_start in ["page one", "before", "page three"] {
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position_in(&content, page_start)));
	}
	buffer.add_marker(Marker::new(MarkerType::Image, position_in(&content, PICTURE)).with_length(DocLen::of(PICTURE)));
	session_from_buffer(buffer)
}

fn position_in(content: &str, text: &str) -> DocPos {
	DocLen::of(&content[..content.find(text).unwrap()]).as_pos()
}

fn position_of(session: &DocumentSession, text: &str) -> DocPos {
	position_in(&session.content(), text)
}

#[test]
fn hiding_pictures_takes_them_out_and_showing_them_puts_them_back() {
	let mut session = session_with_picture();
	session.set_display_settings(HIDE);
	assert_eq!(session.content(), "page one\nbefore\nafter\npage three\n");
	assert!(session.handle().document().buffer.markers.iter().all(|marker| marker.mtype != MarkerType::Image));
	session.set_display_settings(DisplaySettings::default());
	assert_eq!(session.content(), format!("page one\nbefore\n{PICTURE}\nafter\npage three\n"));
	assert!(session.display_map().is_identity());
}

#[test]
fn a_place_is_kept_exactly_when_only_the_display_settings_differ() {
	let line = "the same line\n";
	let content = format!("{}{PICTURE}\n{}", line.repeat(20), line.repeat(20));
	let open = || {
		let mut buffer = DocumentBuffer::with_content(content.clone());
		let picture = Marker::new(MarkerType::Image, position_in(&content, PICTURE));
		buffer.add_marker(picture.with_length(DocLen::of(PICTURE)));
		session_from_buffer(buffer)
	};
	let (shown, mut hidden) = (open(), open());
	hidden.set_display_settings(HIDE);
	let gone = PICTURE.len() + 1;
	let (picture, tenth, thirtieth) = (line.len() * 20, line.len() * 9, line.len() * 29 + gone);
	for (before, after) in [(tenth, tenth), (picture + 3, picture), (thirtieth, thirtieth - gone)] {
		assert_eq!(hidden.place_from(&shown, before.into()), Some(after.into()));
	}
	assert_eq!(shown.place_from(&hidden, (thirtieth - gone).into()), Some(thirtieth.into()));
}

#[test]
fn back_keeps_its_places_across_a_toggle() {
	let mut session = session_with_picture();
	let after = position_of(&session, "after");
	session.set_history(&[after], 0);
	session.set_display_settings(HIDE);
	assert_eq!(session.get_history().0, [position_of(&session, "after")]);
	session.set_display_settings(DisplaySettings::default());
	assert_eq!(session.get_history().0, [after]);
}

#[test]
fn a_files_own_notes_stay_in_the_parsed_text_while_pictures_are_hidden() {
	let mut session = session_with_picture();
	let after = position_of(&session, "after");
	let mut document = mem::take(&mut session.handle).into_document();
	document.notes = vec![(after, "a note".to_string())];
	session.handle = DocumentHandle::new(document);
	session.set_display_settings(HIDE);
	assert_eq!(session.document_notes(), [(after, "a note".to_string())]);
	assert_ne!(position_of(&session, "after"), after);
}

#[test]
fn a_page_recognized_with_its_picture_hidden_replaces_the_picture_too() {
	let mut session = session_with_picture();
	session.set_display_settings(HIDE);
	let edit = session.replace_ocr_pages(&[(2, "recognized".to_string())]);
	assert_eq!(session.content(), "page one\nrecognized\npage three\n");
	assert_eq!(edit.shown.total_delta, i64::try_from(DocLen::of("recognized\n").get()).unwrap() - 13);
	assert_eq!(edit.parsed.total_delta, edit.shown.total_delta - i64::try_from(DocLen::of(PICTURE).get()).unwrap() - 1);
	session.set_display_settings(DisplaySettings::default());
	assert_eq!(session.content(), "page one\nrecognized\npage three\n");
}

#[test]
fn a_page_after_a_hidden_picture_is_recognized_in_its_place() {
	let mut session = session_with_picture();
	session.set_display_settings(HIDE);
	session.replace_ocr_pages(&[(3, "THREE".to_string())]);
	assert_eq!(session.content(), "page one\nbefore\nafter\nTHREE\n");
	session.set_display_settings(DisplaySettings::default());
	assert_eq!(session.content(), format!("page one\nbefore\n{PICTURE}\nafter\nTHREE\n"));
}

#[test]
fn g_finds_no_picture_while_they_are_hidden() {
	let mut session = session_with_picture();
	session.set_display_settings(HIDE);
	assert_eq!(session.handle().first_marker_index(MarkerType::Image), None);
}

#[test]
fn a_text_file_shows_one_blank_line_of_several_and_keeps_its_places_when_none_is_shown() {
	let dir = TempDir::new("blank-lines");
	let content = "One.\n\n\n\nTwo.\n\nThree.\n";
	let path = dir.write_str("book.txt", content);
	let mut session = DocumentSession::new(&path, "", "", ParseSettings::default()).unwrap();
	assert_eq!(session.content(), "One.\n\nTwo.\n\nThree.\n");
	let three = position_of(&session, "Three.");
	let saved = session.to_parsed(three);
	assert_eq!(saved, position_in(content, "Three."), "places are kept in the file's own text");
	session.set_history(&[three], 0);
	session.set_display_settings(DisplaySettings { remove_blank_lines: true, ..DisplaySettings::default() });
	assert_eq!(session.content(), "One.\nTwo.\nThree.\n");
	assert_eq!(session.to_shown(saved), position_of(&session, "Three."));
	assert_eq!(session.get_history().0, [position_of(&session, "Three.")]);
}
