use std::io::Write as _;

use super::*;
use crate::document::is_heading_marker;

fn value_stream(values: &[(&str, Value)]) -> Vec<u8> {
	let mut data = VALUE_STREAM_MAGIC.to_vec();
	for (name, value) in values {
		data.extend_from_slice(&u16::try_from(name.len() + 1).unwrap().to_le_bytes());
		data.extend_from_slice(name.as_bytes());
		data.push(0);
		match value {
			Value::Int(number) => {
				data.extend_from_slice(&VT_I4.to_le_bytes());
				data.extend_from_slice(&i32::try_from(*number).unwrap().to_le_bytes());
			}
			Value::Text(text) => {
				data.extend_from_slice(&VT_STRING.to_le_bytes());
				data.extend_from_slice(&u32::try_from(text.len() + 1).unwrap().to_le_bytes());
				data.extend_from_slice(text.as_bytes());
				data.push(0);
			}
		}
	}
	data
}

fn bookmark_values(index: usize, description: &str, page: i64, position: i64) -> [(String, Value); 3] {
	[
		(format!("Bookmark {index} Description"), Value::Text(description.to_string())),
		(format!("Bookmark {index} Page Num"), Value::Int(page)),
		(format!("Bookmark {index} Position"), Value::Int(position)),
	]
}

#[test]
fn a_value_stream_gives_its_numbers_and_strings() {
	let data = value_stream(&[("Num Bookmarks", Value::Int(57)), ("FileTag", Value::Text("K1Even=F".into()))]);
	let values = read_values(&data);
	assert_eq!(values.get("Num Bookmarks"), Some(&Value::Int(57)));
	assert_eq!(values.get("FileTag"), Some(&Value::Text("K1Even=F".into())));
}

#[test]
fn a_value_of_an_unknown_type_ends_the_stream_without_losing_what_came_before() {
	let mut data = value_stream(&[("Main Page Count", Value::Int(3))]);
	data.extend_from_slice(&[6, 0, b'O', b'd', b'd', b'i', b't', 0, 99, 0, 1, 2, 3]);
	let values = read_values(&data);
	assert_eq!(values.len(), 1);
	assert_eq!(values.get("Main Page Count"), Some(&Value::Int(3)));
}

#[test]
fn a_stream_without_the_magic_or_cut_short_gives_what_it_can() {
	assert!(read_values(b"not a value stream").is_empty());
	let data = value_stream(&[("A", Value::Int(1)), ("B", Value::Text("long text".into()))]);
	assert_eq!(read_values(&data[..data.len() - 4]).len(), 1);
}

#[test]
fn a_description_gives_its_level_and_keeps_the_digits_after_it() {
	assert_eq!(parse_description("Preface"), Some(("Preface".into(), 0)));
	assert_eq!(parse_description("\u{1b}a11.1 Terminology"), Some(("1.1 Terminology".into(), 1)));
	assert_eq!(parse_description("\u{1b}a23.3.1 Alcohol Consumption"), Some(("3.3.1 Alcohol Consumption".into(), 2)));
	assert_eq!(parse_description("\u{1b}a1 \n1.3 Epidemiology"), Some(("1.3 Epidemiology".into(), 1)));
	assert_eq!(
		parse_description("Chapter 3 \nDiagnosis and Treatment Indications \n"),
		Some(("Chapter 3 Diagnosis and Treatment Indications".into(), 0))
	);
}

#[test]
fn kurzweils_own_bookmarks_and_empty_ones_are_left_out() {
	assert_eq!(parse_description("*7;1* \"\""), None);
	assert_eq!(parse_description("* \"\""), None, "as versions 6 to 14 name it");
	assert_eq!(parse_description("\u{1b}a1  "), None);
	assert_eq!(parse_description("*Important* point"), Some(("*Important* point".into(), 0)));
	assert_eq!(parse_description("* footnote"), Some(("* footnote".into(), 0)));
}

#[test]
fn a_bel_before_a_description_or_its_level_is_dropped() {
	assert_eq!(parse_description("\u{7}Table Creation and Editing"), Some(("Table Creation and Editing".into(), 0)));
	assert_eq!(
		parse_description("\u{7}\u{1b}a1Scanner Button Configuration."),
		Some(("Scanner Button Configuration.".into(), 1))
	);
	assert_eq!(parse_description("\u{2022} Bullet"), Some(("\u{2022} Bullet".into(), 0)), "a bullet is text");
	assert_eq!(parse_description("\u{1b}a2* \"\""), None, "version 9 gave the reading place a level");
}

#[test]
fn bookmarks_come_in_book_order_whatever_order_they_were_made_in() {
	let values: HashMap<String, Value> = [
		bookmark_values(0, "*7;1* \"\"", 6, 11),
		bookmark_values(1, "Chapter 2", 9, 0),
		bookmark_values(2, "Chapter 1", 2, 0),
		bookmark_values(3, "\u{1b}a11.1 Terminology", 2, 300),
	]
	.into_iter()
	.flatten()
	.chain([("Num Bookmarks".to_string(), Value::Int(3))])
	.collect();
	let names: Vec<_> = bookmarks(&values).into_iter().map(|bookmark| (bookmark.name, bookmark.page)).collect();
	assert_eq!(names, [("Chapter 1".into(), 2), ("1.1 Terminology".into(), 2), ("Chapter 2".into(), 9)]);
}

#[test]
fn bookmarks_nest_by_level_even_when_one_skips_a_level() {
	let bookmark = |name: &str, level| (Bookmark { name: name.into(), level, page: 0, position: 0 }, DocPos::ZERO);
	let items = toc_items(&[
		bookmark("Preface", 0),
		bookmark("Chapter 1", 0),
		bookmark("1.1", 1),
		bookmark("1.1.1", 2),
		bookmark("1.2", 1),
		bookmark("1.2.0.1", 3),
		bookmark("Chapter 2", 0),
	]);
	let shape = |item: &TocItem| {
		(item.name.clone(), item.children.iter().map(|child| child.children.len()).collect::<Vec<_>>())
	};
	assert_eq!(
		items.iter().map(shape).collect::<Vec<_>>(),
		[("Preface".into(), vec![]), ("Chapter 1".into(), vec![1, 1]), ("Chapter 2".into(), vec![])]
	);
	assert_eq!(items[1].children[1].children[0].name, "1.2.0.1");
}

#[test]
fn capitalised_control_words_are_lowercased_and_nothing_else() {
	let mut rtf = br"\b \ATXnt100000 T\ATXnt0 able \\ATX \'C9\ATXendtbl".to_vec();
	lowercase_control_words(&mut rtf);
	assert_eq!(rtf, br"\b \atxnt100000 T\atxnt0 able \\ATX \'C9\atxendtbl");
}

#[test]
fn a_drop_cap_keeps_its_letter_and_the_rest_of_its_word() {
	let mut rtf = br"{\rtf1\ansi {\fonttbl{\f0 Arial;}}\plain \fs20 {\*\kesr 1,2,3,4}\f1 \fs36 \b \ATXnt100000 T\ATXnt0 able {\*\kesr 5,6,7,8}of Contents
\par }"
		.to_vec();
	lowercase_control_words(&mut rtf);
	assert_eq!(rtf_to_buffer(&rtf).unwrap().buffer.content, "Table of Contents");
}

#[test]
fn a_bookmark_snaps_to_its_name_nearest_its_position() {
	let page = format!("Preface\nIntro text.\n1.1 Terminology\n{}\nSee 1.1 Terminology again.", "Body. ".repeat(40));
	let page = page.as_str();
	let heading = page.find("1.1 Terminology").unwrap();
	// Stored a little past the heading, and a little before it, as Kurzweil's counts drift both ways.
	assert_eq!(locate(page, "1.1 Terminology", heading + 20), heading);
	assert_eq!(locate(page, "1.1   terminology", heading - 6), heading, "spacing and case aside");
	let later = page.rfind("1.1 Terminology").unwrap();
	assert_eq!(locate(page, "1.1 Terminology", later + 2), later);
	// A position gone stale after the page was edited, far from the only place the name is.
	assert_eq!(locate(page, "Preface", page.len()), 0);
}

#[test]
fn a_bookmark_whose_name_is_not_on_the_page_goes_to_the_start_of_its_line() {
	let page = "First line\nSecond line here\nThird";
	assert_eq!(locate(page, "Nowhere", 15), 11);
	assert_eq!(locate(page, "Nowhere", 3), 0);
	assert_eq!(locate(page, "Nowhere", 500), page.rfind('\n').unwrap() + 1, "past the end of the page");
	assert_eq!(locate(page, "", 15), 11);
}

fn page_rtf(body: &str) -> Vec<u8> {
	format!(
		"{{\\rtf1\\ansi\\deff0 {{\\fonttbl\r\n{{\\f0\\fswiss\\fcharset0 ARIAL;}}\r\n}}\r\n\\paperw12240\\ATXph0 \\plain \\fs20 {body}\r\n\\par }}"
	)
	.into_bytes()
}

fn write_kes(pages: &[(&str, Vec<u8>)], values: &[(&str, Value)]) -> tempfile::NamedTempFile {
	let file = tempfile::Builder::new().suffix(".kes").tempfile().unwrap();
	let mut compound = CompoundFile::create(file.reopen().unwrap()).unwrap();
	compound.create_stream("/File Data").unwrap().write_all(&value_stream(values)).unwrap();
	for (name, rtf) in pages {
		compound.create_storage(format!("/{name}")).unwrap();
		compound.create_stream(format!("/{name}/RTF Text")).unwrap().write_all(rtf).unwrap();
		compound.create_stream(format!("/{name}/Text Bitmap")).unwrap().write_all(b"BM").unwrap();
	}
	compound.flush().unwrap();
	file
}

fn parse(file: &tempfile::NamedTempFile) -> Document {
	KesParser.parse(&ParserContext::new(file.path().to_string_lossy().into_owned())).unwrap()
}

#[test]
fn a_book_reads_its_pages_in_number_order_with_a_marker_for_each() {
	let file = write_kes(
		&[
			("Page 2", page_rtf(r"{\*\kesr 1,1,1,1}\b Second\b0  page")),
			("Page 10", page_rtf("Tenth page")),
			("Page 1", page_rtf("First page")),
		],
		&[("Main Page Count", Value::Int(3))],
	);
	let document = parse(&file);
	assert_eq!(document.buffer.content, "First page\nSecond page\nTenth page");
	let pages: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::PageBreak)
		.map(|marker| (marker.position.get(), marker.text.as_str()))
		.collect();
	assert_eq!(pages, [(0, "Page 1"), (11, "Page 2"), (23, "Page 3")], "numbered as read, whatever their storage");
	let bold = document.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Bold).unwrap();
	assert_eq!((bold.position.get(), bold.length.get()), (11, 6), "formatting moves with its page");
}

#[test]
fn bold_left_on_at_the_end_of_a_page_stops_there() {
	let file = write_kes(
		&[("Page 1", page_rtf(r"\b HOGREFE\softline  ")), ("Page 2", page_rtf(r"Library"))],
		&[("Main Page Count", Value::Int(2))],
	);
	let document = parse(&file);
	assert_eq!(document.buffer.content, "HOGREFE\nLibrary");
	let bold = document.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Bold).unwrap();
	assert_eq!((bold.position.get(), bold.length.get()), (0, 7));
	assert!(document.toc_items.is_empty());
}

#[test]
fn bookmarks_count_pages_from_zero_and_become_contents_and_headings() {
	let file = write_kes(
		&[
			("Page 1", page_rtf(r"Title page")),
			("Page 2", page_rtf(r"Chapter 1\par Some text that runs on.\par 1.1 Terminology\par More text.")),
			("Page 3", page_rtf(r"Chapter 2\par The end.")),
		],
		&[
			("Num Bookmarks", Value::Int(3)),
			("Bookmark 0 Description", Value::Text("\u{1b}a11.1 Terminology".into())),
			("Bookmark 0 Page Num", Value::Int(1)),
			("Bookmark 0 Position", Value::Int(45)),
			("Bookmark 1 Description", Value::Text("Chapter 1".into())),
			("Bookmark 1 Page Num", Value::Int(1)),
			("Bookmark 1 Position", Value::Int(0)),
			("Bookmark 2 Description", Value::Text("Chapter 2".into())),
			("Bookmark 2 Page Num", Value::Int(2)),
			("Bookmark 2 Position", Value::Int(2)),
			("Bookmark 3 Description", Value::Text("*7;1* \"\"".into())),
			("Bookmark 3 Page Num", Value::Int(1)),
			("Bookmark 3 Position", Value::Int(5)),
		],
	);
	let document = parse(&file);
	let text = &document.buffer.content;
	let at = |needle: &str| DocPos::from_raw(text[..text.find(needle).unwrap()].chars().count());
	let toc = &document.toc_items;
	assert_eq!(toc.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["Chapter 1", "Chapter 2"]);
	assert_eq!((toc[0].offset, toc[1].offset), (at("Chapter 1"), at("Chapter 2")));
	assert_eq!(toc[0].children.len(), 1);
	assert_eq!(
		(toc[0].children[0].name.as_str(), toc[0].children[0].offset),
		("1.1 Terminology", at("1.1 Terminology"))
	);
	let headings: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| is_heading_marker(marker.mtype))
		.map(|marker| (marker.mtype, marker.position))
		.collect();
	assert_eq!(
		headings,
		[
			(MarkerType::Heading1, at("Chapter 1")),
			(MarkerType::Heading2, at("1.1 Terminology")),
			(MarkerType::Heading1, at("Chapter 2"))
		]
	);
}

#[test]
fn a_bookmark_on_a_page_since_deleted_is_left_out() {
	let file = write_kes(
		&[("Page 1", page_rtf("Only page"))],
		&[
			("Num Bookmarks", Value::Int(2)),
			("Bookmark 0 Description", Value::Text("Gone".into())),
			("Bookmark 0 Page Num", Value::Int(7)),
			("Bookmark 0 Position", Value::Int(0)),
			("Bookmark 1 Description", Value::Text("Before".into())),
			("Bookmark 1 Page Num", Value::Int(-1)),
			("Bookmark 1 Position", Value::Int(0)),
			("Bookmark 2 Description", Value::Text("Only".into())),
			("Bookmark 2 Page Num", Value::Int(0)),
			("Bookmark 2 Position", Value::Int(0)),
		],
	);
	let names: Vec<_> = parse(&file).toc_items.into_iter().map(|item| item.name).collect();
	assert_eq!(names, ["Only"]);
}

#[test]
fn pages_go_in_their_sections_order_and_unlisted_ones_last() {
	let storages: HashMap<u64, String> =
		[0, 3, 5, 9, 11].into_iter().map(|id| (id, format!("Page {}", id + 1))).collect();
	let values: HashMap<String, Value> = [
		("Main Section Count".to_string(), Value::Int(2)),
		("Section 0 Pages".to_string(), Value::Text("9;3;7;".into())),
		("Section 1 Pages".to_string(), Value::Text("0;9;".into())),
	]
	.into_iter()
	.collect();
	let ids: Vec<u64> = page_order(&values, &storages).into_iter().map(|(id, _)| id).collect();
	assert_eq!(ids, [9, 3, 0, 5, 11], "a missing id and a repeat are skipped");
	assert_eq!(
		page_order(&HashMap::new(), &storages).into_iter().map(|(id, _)| id).collect::<Vec<_>>(),
		[0, 3, 5, 9, 11]
	);
}

#[test]
fn pages_moved_after_scanning_read_in_their_new_order_and_bookmarks_follow() {
	let file = write_kes(
		&[("Page 1", page_rtf(r"Scanned first, read second")), ("Page 2", page_rtf(r"Scanned second, read first"))],
		&[
			("Section 0 Pages", Value::Text("1;0;".into())),
			("Num Bookmarks", Value::Int(2)),
			("Bookmark 0 Description", Value::Text("Scanned first".into())),
			("Bookmark 0 Page Num", Value::Int(0)),
			("Bookmark 0 Position", Value::Int(0)),
			("Bookmark 1 Description", Value::Text("Scanned second".into())),
			("Bookmark 1 Page Num", Value::Int(1)),
			("Bookmark 1 Position", Value::Int(0)),
		],
	);
	let document = parse(&file);
	assert_eq!(document.buffer.content, "Scanned second, read first\nScanned first, read second");
	let toc: Vec<_> = document.toc_items.iter().map(|item| (item.name.as_str(), item.offset.get())).collect();
	assert_eq!(toc, [("Scanned second", 0), ("Scanned first", 27)]);
}

#[test]
fn a_mini_stream_length_kurzweil_left_unrounded_still_opens() {
	let file = write_kes(&[("Page 1", page_rtf("Hello"))], &[("Main Page Count", Value::Int(1))]);
	let mut bytes = fs::read(file.path()).unwrap();
	let sector_len = 1usize << u16::from_le_bytes([bytes[0x1E], bytes[0x1F]]);
	let length_at =
		(usize::try_from(u32::from_le_bytes(bytes[0x30..0x34].try_into().unwrap())).unwrap() + 1) * sector_len + 0x78;
	let length = u32::from_le_bytes(bytes[length_at..length_at + 4].try_into().unwrap());
	assert!(length >= 64 && length % 64 == 0);
	bytes[length_at..length_at + 4].copy_from_slice(&(length - 5).to_le_bytes());
	fs::write(file.path(), &bytes).unwrap();
	assert!(CompoundFile::open_strict(Cursor::new(bytes)).is_err(), "only Strict refuses it");
	assert_eq!(parse(&file).buffer.content, "Hello");
}

#[test]
fn a_new_book_with_nothing_scanned_into_it_opens_empty() {
	let file = write_kes(&[], &[("Main Page Count", Value::Int(0))]);
	let document = parse(&file);
	assert!(document.buffer.content.is_empty());
	assert!(document.toc_items.is_empty());
}

#[test]
fn a_compound_file_with_neither_pages_nor_book_data_is_not_a_kes_book() {
	let file = tempfile::Builder::new().suffix(".kes").tempfile().unwrap();
	let mut compound = CompoundFile::create(file.reopen().unwrap()).unwrap();
	compound.create_stream("/WordDocument").unwrap().write_all(b"not a book").unwrap();
	compound.flush().unwrap();
	let error = KesParser.parse(&ParserContext::new(file.path().to_string_lossy().into_owned())).unwrap_err();
	assert!(error.to_string().contains("neither pages nor book data"), "{error}");
}

#[test]
fn the_reading_position_is_bookmark_0_and_its_last_appended_move() {
	let mut data = value_stream(&[
		("Bookmark 0 Description", Value::Text("*7;1* \"\"".into())),
		("Bookmark 0 Page Num", Value::Int(6)),
		("Bookmark 0 Position", Value::Int(11)),
		("Num Bookmarks", Value::Int(0)),
	]);
	// Kurzweil appends later moves after the rest of the stream.
	data.extend_from_slice(
		&value_stream(&[("Bookmark 0 Page Num", Value::Int(81)), ("Bookmark 0 Position", Value::Int(119))])
			[VALUE_STREAM_MAGIC.len()..],
	);
	assert_eq!(reading_position(&read_values(&data)), Some((81, 119)));
}

#[test]
fn a_readers_own_bookmark_0_is_not_a_reading_position() {
	let values: HashMap<String, Value> = bookmark_values(0, "Preface", 2, 0).into_iter().collect();
	assert_eq!(reading_position(&values), None);
	assert_eq!(reading_position(&HashMap::new()), None);
	let older: HashMap<String, Value> = bookmark_values(0, "* \"\"", 3, 40).into_iter().collect();
	assert_eq!(reading_position(&older), Some((3, 40)));
	let with_level: HashMap<String, Value> = bookmark_values(0, "\u{1b}a2* \"\"", 0, 2).into_iter().collect();
	assert_eq!(reading_position(&with_level), Some((0, 2)));
}

#[test]
fn kurzweils_positions_count_two_for_a_line_break_and_the_empty_lines_before_the_text() {
	// As Kurzweil 1000 version 14 counted page 1 of its version 12 guide: a CR LF before the title, and one after each paragraph.
	let page = "Title\nFirst sentence.\nShift+F11 lowers volume.";
	let kurzweil = "\r\nTitle\r\nFirst sentence.\r\nShift+F11 lowers volume.";
	for word in ["Title", "First", "Shift+F11", "lowers"] {
		assert_eq!(page_offset(page, "\n", kurzweil.find(word).unwrap()), page.find(word).unwrap(), "{word}");
	}
	assert_eq!(page_offset(page, "", 0), 0);
	assert_eq!(page_offset(page, "\n", 1), 0, "within the lead");
	assert_eq!(page_offset(page, "", 10_000), page.chars().count());
}

#[test]
fn reading_resumes_at_the_start_of_the_word() {
	assert_eq!(word_start("one two three", 6), 4);
	assert_eq!(word_start("one two three", 4), 4);
	assert_eq!(word_start("one two three", 2), 0);
	assert_eq!(word_start("one\ntwo", 500), 4);
}

#[test]
fn a_book_opens_where_kurzweil_left_off() {
	let file = write_kes(
		&[
			("Page 1", page_rtf("Title page")),
			("Page 2", page_rtf(r"Chapter 1\par Reading went on to here and further.")),
		],
		&[
			("Bookmark 0 Description", Value::Text("*7;1* \"\"".into())),
			("Bookmark 0 Page Num", Value::Int(1)),
			("Bookmark 0 Position", Value::Int(31)),
		],
	);
	let document = parse(&file);
	let text = &document.buffer.content;
	let here = text[..text.find("here").unwrap()].chars().count();
	assert_eq!(document.start_position, Some(DocPos::from_raw(here)));
	assert!(document.toc_items.is_empty(), "the reading position is no contents entry");
}

#[test]
fn a_book_left_at_its_start_or_on_a_missing_page_has_no_start_position() {
	for (page, position) in [(0, 0), (9, 5)] {
		let file = write_kes(
			&[("Page 1", page_rtf("Only page"))],
			&[
				("Bookmark 0 Description", Value::Text("*7;1* \"\"".into())),
				("Bookmark 0 Page Num", Value::Int(page)),
				("Bookmark 0 Position", Value::Int(position)),
			],
		);
		assert_eq!(parse(&file).start_position, None);
	}
}

#[test]
fn text_notes_are_the_documents_own_notes_each_on_its_word() {
	let file = write_kes(
		&[("Page 1", page_rtf("Shift+F11 lowers volume.")), ("Page 2", page_rtf("Second page here."))],
		&[
			("Num TextNotes", Value::Int(3)),
			("TextNote 1 Description", Value::Text("On page two".into())),
			("TextNote 1 Page Num", Value::Int(1)),
			("TextNote 1 Position", Value::Int(7)),
			("TextNote 2 Description", Value::Text("TEST NOTE\r\nONE".into())),
			("TextNote 2 Page Num", Value::Int(0)),
			("TextNote 2 Position", Value::Int(12)),
			("TextNote 3 Description", Value::Text("On a deleted page".into())),
			("TextNote 3 Page Num", Value::Int(7)),
			("TextNote 3 Position", Value::Int(0)),
		],
	);
	let document = parse(&file);
	let text = &document.buffer.content;
	assert_eq!(text, "Shift+F11 lowers volume.\nSecond page here.", "the notes are no part of the text");
	let at = |needle: &str| DocPos::from_raw(text[..text.find(needle).unwrap()].chars().count());
	assert_eq!(
		document.notes,
		[(at("lowers"), "TEST NOTE ONE".to_string()), (at("page here"), "On page two".to_string())],
		"on the word, in book order, and none on a deleted page"
	);
	assert!(!document.buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Link));
}

#[test]
fn the_empty_paragraph_after_each_one_is_no_blank_line() {
	// As Kurzweil 1000 writes a page: `\par \par` between every two paragraphs, some empty ones carrying only formatting, and a run of them before a new section.
	let file = write_kes(
		&[
			(
				"Page 1",
				page_rtf(r"First paragraph.\par \fi240 \par Second {\i paragraph.}\par \i0 \par \par  \par Third."),
			),
			("Page 2", page_rtf(r"Next page.\par \par Last.")),
		],
		&[("Main Page Count", Value::Int(2))],
	);
	let document = parse(&file);
	assert_eq!(document.buffer.content, "First paragraph.\nSecond paragraph.\nThird.\nNext page.\nLast.");
	let italic: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::Italic)
		.map(|marker| document.buffer.text(marker.position..marker.position + marker.length))
		.collect();
	assert_eq!(italic, ["paragraph."]);
}

#[test]
fn formatting_starting_among_dropped_blank_lines_moves_to_the_words_after() {
	// As in #1523's book, where bold starts again on the blank line after the one "Answers" ends its own on.
	let file = write_kes(
		&[("Page 1", page_rtf(r"Quiz.\par {\b Answers}\par \par {\b \par Evaluation}"))],
		&[("Main Page Count", Value::Int(1))],
	);
	let document = parse(&file);
	assert_eq!(document.buffer.content, "Quiz.\nAnswers\nEvaluation");
	let bold: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::Bold)
		.map(|marker| document.buffer.text(marker.position..marker.position + marker.length))
		.collect();
	assert_eq!(bold, ["Answers", "Evaluation"]);
}

#[test]
fn kurzweils_places_count_the_blank_lines_the_text_drops() {
	// Kurzweil counts "Intro.\r\n\r\nSecond paragraph here." with its empty paragraph, so "here" is at 27, which is 24 in the text without it.
	let file = write_kes(
		&[("Page 1", page_rtf(r"Intro.\par \par Second paragraph here."))],
		&[
			("Bookmark 0 Description", Value::Text("*7;1* \"\"".into())),
			("Bookmark 0 Page Num", Value::Int(0)),
			("Bookmark 0 Position", Value::Int(27)),
			("Num TextNotes", Value::Int(1)),
			("TextNote 1 Description", Value::Text("A note".into())),
			("TextNote 1 Page Num", Value::Int(0)),
			("TextNote 1 Position", Value::Int(10)),
			("Num Bookmarks", Value::Int(1)),
			("Bookmark 1 Description", Value::Text("Second".into())),
			("Bookmark 1 Page Num", Value::Int(0)),
			("Bookmark 1 Position", Value::Int(10)),
			("Num LinkSources", Value::Int(1)),
			("LinkSource 1 Description", Value::Text("Second paragraph".into())),
			("LinkSource 1 Destination", Value::Text("www.example.com".into())),
			("LinkSource 1 Page Num", Value::Int(0)),
			("LinkSource 1 Position", Value::Int(10)),
		],
	);
	let document = parse(&file);
	let text = &document.buffer.content;
	assert_eq!(text, "Intro.\nSecond paragraph here.");
	let at = |needle: &str| DocPos::from_raw(text.find(needle).unwrap());
	assert_eq!(document.start_position, Some(at("here")));
	assert_eq!(document.notes, [(at("Second"), "A note".to_string())]);
	assert_eq!(document.toc_items[0].offset, at("Second"));
	let link = document.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Link).unwrap();
	assert_eq!((link.position, link.link_len().get()), (at("Second"), 16));
}

#[test]
fn a_link_covers_its_words_and_goes_to_its_destination() {
	// As Kurzweil 1000 version 14 saved a link made on "Phrase corrections" to "new utility" on another page.
	let file = write_kes(
		&[
			("Page 1", page_rtf(r"Intro.\par Phrase corrections and pronunciations are supported.")),
			("Page 2", page_rtf(r"Other page.")),
			("Page 3", page_rtf(r"The second feature is a new utility called KOCRUtil.")),
		],
		&[
			("Num LinkSources", Value::Int(4)),
			("LinkSource 4 Description", Value::Text("Other".into())),
			("LinkSource 4 Destination", Value::Text(r"C:\Books\other.kes".into())),
			("LinkSource 4 Page Num", Value::Int(1)),
			("LinkSource 4 Position", Value::Int(0)),
			("Num LinkDests", Value::Int(1)),
			("LinkSource 1 Description", Value::Text("Phrase corrections".into())),
			("LinkSource 1 Destination", Value::Text("#1".into())),
			("LinkSource 1 Page Num", Value::Int(0)),
			("LinkSource 1 Position", Value::Int(8)),
			("LinkSource 2 Description", Value::Text("Other".into())),
			("LinkSource 2 Destination", Value::Text("#gone".into())),
			("LinkSource 2 Page Num", Value::Int(1)),
			("LinkSource 2 Position", Value::Int(0)),
			("LinkSource 3 Description", Value::Text("since edited".into())),
			("LinkSource 3 Destination", Value::Text("www.example.com".into())),
			("LinkSource 3 Page Num", Value::Int(1)),
			("LinkSource 3 Position", Value::Int(0)),
			("LinkDest 1 Description", Value::Text("1".into())),
			("LinkDest 1 Page Num", Value::Int(2)),
			("LinkDest 1 Position", Value::Int(24)),
		],
	);
	let document = parse(&file);
	let text = &document.buffer.content;
	let at = |needle: &str| DocPos::from_raw(text[..text.find(needle).unwrap()].chars().count());
	let links: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::Link)
		.map(|marker| (marker.position, marker.text.as_str(), marker.reference.as_str(), marker.link_len().get()))
		.collect();
	assert_eq!(
		links,
		[(at("Phrase"), "Phrase corrections", "#link-1", 18), (at("Other"), "Other", "https://www.example.com", 5)],
		"a link to a destination since deleted or to another book is left out, one to a site gets its scheme, and one whose words changed covers the word it starts on"
	);
	assert_eq!(document.id_positions.get("link-1"), Some(&at("new utility")));
}

#[test]
fn a_bookmark_deleted_but_left_past_the_count_stays_deleted() {
	// As in the version 6 guide, whose bookmark 17 is past its count of 16.
	let mut values = vec![("Num Bookmarks".to_string(), Value::Int(1))];
	values.extend(bookmark_values(1, "Kept", 0, 0));
	values.extend(bookmark_values(2, "Baud Rate: Try 38,400.", 0, 5));
	let values: HashMap<String, Value> = values.into_iter().collect();
	let names: Vec<_> = bookmarks(&values).into_iter().map(|bookmark| bookmark.name).collect();
	assert_eq!(names, ["Kept"]);
}

#[test]
fn pages_of_only_a_picture_each_have_a_page_of_their_own() {
	let file = write_kes(
		&[("Page 1", page_rtf("")), ("Page 2", page_rtf("")), ("Page 3", page_rtf("Chapter 1"))],
		&[("Main Page Count", Value::Int(3))],
	);
	let document = parse(&file);
	let pages: Vec<_> = document
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::PageBreak)
		.map(|marker| marker.position.get())
		.collect();
	assert_eq!(pages, [0, 1, 2]);
	assert_eq!(document.buffer.content, "\n\nChapter 1");
}

#[test]
fn formatting_left_after_a_pages_last_words_stays_on_that_page() {
	let file = write_kes(
		&[("Page 1", page_rtf(r"First page\par {\b \par}")), ("Page 2", page_rtf("Second page"))],
		&[("Main Page Count", Value::Int(2))],
	);
	let document = parse(&file);
	let second = DocPos::from_raw(document.buffer.content.find("Second").unwrap());
	assert!(
		!document.buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Bold && marker.position >= second),
		"{:?}",
		document.buffer.markers
	);
}

#[test]
fn a_page_whose_rtf_is_empty_reads_its_plain_text() {
	let file = write_kes(&[("Page 1", b"\0\0".to_vec())], &[("Main Page Count", Value::Int(1))]);
	{
		let handle = fs::OpenOptions::new().read(true).write(true).open(file.path()).unwrap();
		let mut compound = CompoundFile::open(handle).unwrap();
		compound.create_stream("/Page 1/ASCII Text").unwrap().write_all(b"\r\nPlain words\r\n").unwrap();
		compound.flush().unwrap();
	}
	assert_eq!(parse(&file).buffer.content, "Plain words");
}
