use std::{iter, ptr};

use rstest::rstest;

use super::*;
use crate::{
	document,
	document::DocPos,
	types::{BlockInfo, FormatInfo, HeadingInfo, LinkInfo, ListInfo, ListItemInfo, SeparatorInfo, TableInfo},
};

struct MockConverter {
	headings: Vec<HeadingInfo>,
	links: Vec<LinkInfo>,
	images: Vec<ImageInfo>,
	figures: Vec<ImageInfo>,
	tables: Vec<TableInfo>,
	formulas: Vec<FormulaInfo>,
	separators: Vec<SeparatorInfo>,
	lists: Vec<ListInfo>,
	list_items: Vec<ListItemInfo>,
	bolds: Vec<FormatInfo>,
	italics: Vec<FormatInfo>,
	underlines: Vec<FormatInfo>,
	preformatted: Vec<FormatInfo>,
	code: Vec<FormatInfo>,
	superscripts: Vec<FormatInfo>,
	subscripts: Vec<FormatInfo>,
	blocks: Vec<BlockInfo>,
}

impl ConverterOutput for MockConverter {
	fn get_headings(&self) -> &[HeadingInfo] {
		&self.headings
	}

	fn get_links(&self) -> &[LinkInfo] {
		&self.links
	}

	fn get_images(&self) -> &[ImageInfo] {
		&self.images
	}

	fn get_figures(&self) -> &[ImageInfo] {
		&self.figures
	}

	fn get_tables(&self) -> &[TableInfo] {
		&self.tables
	}

	fn get_formulas(&self) -> &[FormulaInfo] {
		&self.formulas
	}

	fn get_separators(&self) -> &[SeparatorInfo] {
		&self.separators
	}

	fn get_lists(&self) -> &[ListInfo] {
		&self.lists
	}

	fn get_list_items(&self) -> &[ListItemInfo] {
		&self.list_items
	}

	fn get_bolds(&self) -> &[FormatInfo] {
		&self.bolds
	}

	fn get_italics(&self) -> &[FormatInfo] {
		&self.italics
	}

	fn get_underlines(&self) -> &[FormatInfo] {
		&self.underlines
	}

	fn get_preformatted(&self) -> &[FormatInfo] {
		&self.preformatted
	}

	fn get_code(&self) -> &[FormatInfo] {
		&self.code
	}

	fn get_superscripts(&self) -> &[FormatInfo] {
		&self.superscripts
	}

	fn get_subscripts(&self) -> &[FormatInfo] {
		&self.subscripts
	}

	fn get_blocks(&self) -> &[BlockInfo] {
		&self.blocks
	}
}
fn sample_converter() -> MockConverter {
	MockConverter {
		headings: vec![HeadingInfo { offset: 1.into(), level: 2, text: "Heading".to_string() }],
		links: vec![LinkInfo { offset: 2.into(), text: "Link".to_string(), reference: "#a".to_string() }],
		images: vec![],
		figures: vec![],
		tables: vec![TableInfo {
			offset: 3.into(),
			text: "T".to_string(),
			html_content: "<table/>".to_string(),
			length: 11.into(),
		}],
		formulas: vec![FormulaInfo {
			offset: 7.into(),
			text: "x".to_string(),
			mathml: "<math><mi>x</mi></math>".to_string(),
			length: 1.into(),
		}],
		separators: vec![SeparatorInfo { offset: 4.into(), length: 7.into() }],
		lists: vec![ListInfo { offset: 5.into(), item_count: 3, length: 4.into(), opening_tag: "<ul>".to_string() }],
		list_items: vec![ListItemInfo {
			offset: 6.into(),
			level: 1,
			text: "Item".to_string(),
			prefix_length: 0.into(),
			number: None,
		}],
		bolds: vec![],
		italics: vec![],
		underlines: vec![],
		preformatted: vec![],
		code: vec![],
		superscripts: vec![],
		subscripts: vec![],
		blocks: vec![],
	}
}

#[test]
fn join_extensions_formats_and_skips_empty_entries() {
	let joined = join_extensions(["txt", "", "md"]);
	assert_eq!(joined, "*.txt;*.md");
}

#[test]
fn join_extensions_returns_empty_for_empty_input() {
	let joined = join_extensions(iter::empty::<&str>());
	assert_eq!(joined, "");
}

#[rstest]
#[case("http://example.com", true)]
#[case("HTTPS://example.com", true)]
#[case("MailTo:test@example.com", true)]
#[case("ftp://example.com", false)]
#[case("#local", false)]
#[case("https//example.com", false)]
#[case("mailtox:test@example.com", false)]
#[case("httpx://example.com", false)]
fn is_external_url_classifies_schemes(#[case] url: &str, #[case] expected: bool) {
	assert_eq!(is_external_url(url), expected);
}

#[rstest]
#[case("http://example.org/a.epub", true)]
#[case("HTTPS://example.org/a.epub", true)]
#[case("https://", false)]
#[case("mailto:someone@example.org", false)]
#[case("ftp://example.org/a.epub", false)]
#[case("C:\\books\\a.epub", false)]
#[case("https.epub", false)]
fn is_remote_url_takes_only_http_and_https_links(#[case] text: &str, #[case] expected: bool) {
	assert_eq!(is_remote_url(text), expected);
}

#[rstest]
#[case("https://example.org/books/a.epub", Some("a.epub"))]
#[case("https://example.org/a.epub?x=1#top", Some("a.epub"))]
#[case("https://example.org/My%20Book.pdf", Some("My Book.pdf"))]
#[case("https://example.org/dir%2Fb.pdf", Some("b.pdf"))]
#[case("https://example.org/download?id=3", Some("download"))]
#[case("https://example.org/books/", None)]
#[case("https://example.org", None)]
#[case("https://example.org?file=a.pdf", None)]
fn url_file_name_is_the_last_path_segment(#[case] url: &str, #[case] expected: Option<&str>) {
	assert_eq!(url_file_name(url).as_deref(), expected);
}

#[rstest]
#[case("https://example.org/a.EPUB", Some("epub"))]
#[case("https://example.org/setup.exe?download=1", Some("exe"))]
#[case("https://example.org/download.php?id=3", Some("php"))]
#[case("https://example.org/download?id=3", None)]
#[case("https://example.org/.hidden", None)]
#[case("https://example.org", None)]
fn url_extension_reads_the_last_segment(#[case] url: &str, #[case] expected: Option<&str>) {
	assert_eq!(url_extension(url).as_deref(), expected);
}

#[rstest]
#[case("txt", true)]
#[case(".TXT", true)]
#[case("log", true)]
#[case("m4b", true)]
#[case(".M4B", true)]
#[case("m4a", false)]
#[case("mp3", true)]
#[case("", false)]
#[case(".", false)]
#[case("notarealextension", false)]
#[case(" txt", false)]
#[case("txt ", false)]
#[case("..txt", true)]
#[case("...log", true)]
fn parser_supports_extension_classifies_inputs(#[case] extension: &str, #[case] expected: bool) {
	assert_eq!(parser_supports_extension(extension), expected);
}

#[test]
fn file_filter_string_contains_supported_and_fallback_groups() {
	let filter = build_file_filter_string();
	assert!(filter.contains("All Supported Files ("));
	assert!(filter.contains("*.txt"));
	assert!(filter.contains("*.epub"));
	#[cfg(not(target_os = "macos"))]
	assert!(filter.ends_with("All Files (*.*)|*.*"));
}

#[test]
fn add_converter_markers_transfers_all_marker_types_with_offset() {
	let converter = sample_converter();
	let mut buffer = DocumentBuffer::new();
	add_converter_markers(&mut buffer, &converter, 100.into());
	assert_eq!(buffer.markers.len(), 7);
	assert_eq!(buffer.markers[0].mtype, MarkerType::Heading2);
	assert_eq!(buffer.markers[0].position, 101);
	assert_eq!(buffer.markers[0].text, "Heading");
	assert_eq!(buffer.markers[1].mtype, MarkerType::Link);
	assert_eq!(buffer.markers[1].position, 102);
	assert_eq!(buffer.markers[1].reference, "#a");
	assert_eq!(buffer.markers[2].mtype, MarkerType::Table);
	assert_eq!(buffer.markers[2].length, 11);
	assert_eq!(buffer.markers[3].mtype, MarkerType::Separator);
	assert_eq!(buffer.markers[3].length, 7);
	assert_eq!(buffer.markers[4].mtype, MarkerType::List);
	assert_eq!(buffer.markers[4].level, 3);
	assert_eq!(buffer.markers[5].mtype, MarkerType::ListItem);
	assert_eq!(buffer.markers[5].level, 1);
	assert_eq!(buffer.markers[6].mtype, MarkerType::Formula);
	assert_eq!(buffer.markers[6].position, 107);
	assert_eq!(buffer.markers[6].text, "x");
	assert_eq!(buffer.markers[6].reference, "<math><mi>x</mi></math>");
	assert_eq!(buffer.markers[6].length, 1);
}

#[test]
fn add_converter_markers_excluding_links_skips_link_markers() {
	let converter = sample_converter();
	let mut buffer = DocumentBuffer::new();
	add_converter_markers_excluding_links(&mut buffer, &converter, 10.into(), &str::to_string);
	assert_eq!(buffer.markers.len(), 6);
	assert!(buffer.markers.iter().all(|marker| marker.mtype != MarkerType::Link));
	assert!(buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Formula && marker.position == 17));
}

#[test]
fn add_converter_markers_handles_empty_converter_output() {
	let converter = MockConverter {
		headings: vec![],
		links: vec![],
		images: vec![],
		figures: vec![],
		tables: vec![],
		formulas: vec![],
		separators: vec![],
		lists: vec![],
		list_items: vec![],
		bolds: vec![],
		italics: vec![],
		underlines: vec![],
		preformatted: vec![],
		code: vec![],
		superscripts: vec![],
		subscripts: vec![],
		blocks: vec![],
	};
	let mut buffer = DocumentBuffer::new();
	add_converter_markers(&mut buffer, &converter, DocPos::ZERO);
	assert!(buffer.markers.is_empty());
}

#[test]
fn resolve_extension_routes_loose_ncc_html_to_opf() {
	let book_directory = Path::new("books").join("daisy2");
	assert_eq!(resolve_extension(&book_directory.join("ncc.html")), Some("opf"));
	assert_eq!(resolve_extension(&book_directory.join("NCC.HTML")), Some("opf"));
}

#[test]
fn resolve_extension_leaves_other_html_files_alone() {
	let chapter = Path::new("books").join("chapter1.html");
	assert_eq!(resolve_extension(&chapter), Some("html"));
}

#[test]
fn parse_document_errors_when_missing_extension() {
	let context = ParserContext::new("no_extension".to_string());
	let err = parse_document(&context).expect_err("expected missing extension error");
	assert!(err.to_string().contains("No file extension found"));
}

#[test]
fn parse_document_errors_for_unknown_forced_extension() {
	let context = ParserContext::new("anything".to_string()).with_forced_extension("unknown_ext".to_string());
	let err = parse_document(&context).expect_err("expected unknown parser error");
	assert!(err.to_string().contains("No parser found for extension"));
}

#[test]
fn get_parser_flags_for_context_returns_none_for_unknown_extension() {
	let context = ParserContext::new("doc.unknown_ext".to_string());
	assert_eq!(get_parser_flags_for_context(&context), ParserFlags::NONE);
}

#[test]
fn m4b_parser_advertises_audio_book_navigation() {
	let context = ParserContext::new("book.m4b".to_string());
	assert_eq!(
		get_parser_flags_for_context(&context),
		ParserFlags::SUPPORTS_SECTIONS | ParserFlags::SUPPORTS_TOC | ParserFlags::SUPPORTS_AUDIO
	);
}

/// A declared format with no parser would show in the installer and open dialog but fail to open.
#[test]
fn every_declared_format_has_exactly_one_parser() {
	let registered: Vec<&'static FormatMeta> =
		ParserRegistry::global().all_parsers().iter().map(RegisteredParser::format).collect();
	for format in paperback_formats::ALL {
		let count = registered.iter().filter(|candidate| ptr::eq(**candidate, *format)).count();
		assert_eq!(count, 1, "{} must have exactly one registered parser, found {count}", format.name);
	}
	assert_eq!(registered.len(), paperback_formats::ALL.len(), "a parser was registered for an unlisted format");
}

#[test]
fn registration_order_matches_the_format_table() {
	let registered: Vec<&str> = ParserRegistry::global().all_parsers().iter().map(RegisteredParser::name).collect();
	let declared: Vec<&str> = paperback_formats::ALL.iter().map(|format| format.name).collect();
	assert_eq!(registered, declared);
}

#[test]
fn zip_is_offered_to_daisy_then_bard_braille_then_word_then_fb2_then_html() {
	let names: Vec<_> = ParserRegistry::global().get_parsers_for_extension("zip").iter().map(|p| p.name()).collect();
	assert_eq!(
		names,
		vec![
			paperback_formats::DAISY.name,
			paperback_formats::BARD_BRAILLE.name,
			paperback_formats::WORD.name,
			paperback_formats::FB2.name,
			paperback_formats::HTML.name
		]
	);
}

#[test]
fn file_filter_lists_groups_in_registration_order() {
	let filter = build_file_filter_string();
	// Groups are "Label (*.ext;…)|*.ext;…" pairs, so every other field is a label.
	let labels: Vec<&str> =
		filter.split('|').step_by(2).filter_map(|group| group.split_once(" (").map(|(label, _)| label)).collect();
	let expected: Vec<&str> = ParserRegistry::global().all_parsers().iter().map(RegisteredParser::name).collect();
	assert_eq!(labels.first().copied(), Some("All Supported Files"));
	assert_eq!(&labels[1..=expected.len()], expected.as_slice());
}

#[test]
fn file_filter_string_contains_text_files_group_name() {
	let filter = build_file_filter_string();
	assert!(filter.contains("Text Files ("));
}
#[test]
fn add_tables_separators_lists_sets_table_marker_length() {
	let converter = MockConverter {
		headings: vec![],
		links: vec![],
		images: vec![],
		figures: vec![],
		tables: vec![TableInfo {
			offset: 10.into(),
			text: "T".to_string(),
			html_content: "<table/>".to_string(),
			length: 7.into(),
		}],
		formulas: vec![],
		separators: vec![],
		lists: vec![],
		list_items: vec![],
		bolds: vec![],
		italics: vec![],
		underlines: vec![],
		preformatted: vec![],
		code: vec![],
		superscripts: vec![],
		subscripts: vec![],
		blocks: vec![],
	};
	let mut buffer = DocumentBuffer::new();
	let base_offset = DocPos::from_raw(100);
	add_converter_markers(&mut buffer, &converter, base_offset);
	let table_marker = buffer.markers.iter().find(|m| m.mtype == MarkerType::Table).expect("Table marker");
	assert_eq!(table_marker.position, base_offset + 10.into(), "position = offset + table.offset");
	assert_eq!(table_marker.length, 7, "marker length must equal table length, not byte length");
	assert_eq!(table_marker.reference, "<table/>", "marker reference must be the table HTML");
}

#[test]
fn heading_markers_are_written_for_every_entry_of_a_table_of_contents() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Alpha\nBeta\nGamma\n");
	let items = vec![
		with_children(
			TocItem::new("Alpha".to_string(), String::new(), DocPos::ZERO),
			vec![TocItem::new("Beta".to_string(), String::new(), 6.into())],
		),
		TocItem::new("Gamma".to_string(), String::new(), 11.into()),
	];
	add_heading_markers(&mut buffer, &items, 1);
	let headings: Vec<(MarkerType, DocPos, String)> =
		buffer.markers.iter().map(|m| (m.mtype, m.position, m.text.clone())).collect();
	assert_eq!(
		headings,
		vec![
			(MarkerType::Heading1, 0.into(), "Alpha".to_string()),
			(MarkerType::Heading2, 6.into(), "Beta".to_string()),
			(MarkerType::Heading1, 11.into(), "Gamma".to_string()),
		]
	);
}

/// The shape of an old CHM reference that marks up two of its six hundred pages.
#[test]
fn an_entry_whose_section_wrote_its_own_heading_is_left_alone() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Alpha\nBeta\nGamma\n");
	buffer.add_marker(Marker::new(MarkerType::Heading1, 6.into()).with_text("Beta".to_string()).with_level(1));
	let items = vec![
		TocItem::new("Alpha".to_string(), String::new(), DocPos::ZERO),
		TocItem::new("Beta".to_string(), String::new(), 6.into()),
		TocItem::new("Gamma".to_string(), String::new(), 11.into()),
	];
	add_heading_markers_where(&mut buffer, &items, 1, &|offset| offset != 6);
	let positions: Vec<DocPos> =
		buffer.markers.iter().filter(|m| document::is_heading_marker(m.mtype)).map(|m| m.position).collect();
	assert_eq!(positions, vec![6, 0, 11], "the one already there, then the two filled in");
	assert_eq!(positions.iter().filter(|p| **p == 6).count(), 1, "the marked-up section is not doubled");
}

#[test]
fn the_children_of_a_turned_down_entry_are_still_offered() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Alpha\nBeta\n");
	let items = vec![with_children(
		TocItem::new("Alpha".to_string(), String::new(), DocPos::ZERO),
		vec![TocItem::new("Beta".to_string(), String::new(), 6.into())],
	)];
	add_heading_markers_where(&mut buffer, &items, 1, &|offset| offset != 0);
	let positions: Vec<DocPos> = buffer.markers.iter().map(|m| m.position).collect();
	assert_eq!(positions, vec![6], "the parent is skipped and the child is kept");
}

#[test]
fn an_entry_that_never_resolved_heads_nothing() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Alpha\n");
	let items = vec![with_children(
		TocItem::new("Folder".to_string(), String::new(), DocPos::from_raw(usize::MAX)),
		vec![TocItem::new("Alpha".to_string(), String::new(), DocPos::ZERO)],
	)];
	add_heading_markers_where(&mut buffer, &items, 1, &|_| true);
	let positions: Vec<DocPos> = buffer.markers.iter().map(|m| m.position).collect();
	assert_eq!(positions, vec![0], "only the entry with a page of its own");
}

fn with_children(mut item: TocItem, children: Vec<TocItem>) -> TocItem {
	item.children = children;
	item
}

#[test]
fn add_toc_heading_markers_fills_in_unmarked_chapters() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Chapter One text\nChapter Two text\nChapter Three text\n");
	let toc = vec![
		TocItem::new("Chapter One".to_string(), String::new(), DocPos::ZERO),
		TocItem::new("Chapter Two".to_string(), String::new(), 17.into()),
		TocItem::new("Chapter Three".to_string(), String::new(), 34.into()),
	];
	add_toc_heading_markers(&mut buffer, &toc);
	let headings: Vec<DocPos> =
		buffer.markers.iter().filter(|m| is_heading_marker(m.mtype)).map(|m| m.position).collect();
	assert_eq!(headings, vec![0, 17, 34], "one heading per table-of-contents entry");
}

#[test]
fn add_toc_heading_markers_heads_the_whole_line_an_anchor_falls_inside() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("The end.\nCHAPTER 1\nIt was cold.\nCHAPTER 2\n");
	let toc = vec![
		TocItem::new("C HAPTER 1".to_string(), String::new(), 10.into()),
		TocItem::new("Chapter Two".to_string(), String::new(), 34.into()),
	];
	add_toc_heading_markers(&mut buffer, &toc);
	let headings: Vec<(DocPos, &str)> =
		buffer.markers.iter().filter(|m| is_heading_marker(m.mtype)).map(|m| (m.position, m.text.as_str())).collect();
	assert_eq!(
		headings,
		vec![(9.into(), "CHAPTER 1"), (34.into(), "Chapter Two")],
		"a label that isn't the line keeps its anchor"
	);
}

#[test]
fn add_toc_heading_markers_heads_the_whole_short_line_that_holds_the_label() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Intro.\nWord 18: CONCUR (kun-KUR)\nTo agree.\n");
	let toc = vec![TocItem::new("CONCUR".to_string(), String::new(), 16.into())];
	add_toc_heading_markers(&mut buffer, &toc);
	let headings: Vec<(DocPos, &str)> =
		buffer.markers.iter().filter(|m| is_heading_marker(m.mtype)).map(|m| (m.position, m.text.as_str())).collect();
	assert_eq!(headings, vec![(7.into(), "Word 18: CONCUR (kun-KUR)")]);
}

#[test]
fn add_toc_heading_markers_keeps_the_anchor_of_an_entry_inside_a_paragraph() {
	let mut buffer = DocumentBuffer::new();
	let paragraph = format!("{} Concur means to agree, and it {}\n", "word ".repeat(20), "goes on ".repeat(10));
	buffer.append(&paragraph);
	let anchor = paragraph.find("Concur").unwrap();
	let toc = vec![TocItem::new("Concur".to_string(), String::new(), anchor.into())];
	add_toc_heading_markers(&mut buffer, &toc);
	let headings: Vec<(DocPos, &str)> =
		buffer.markers.iter().filter(|m| is_heading_marker(m.mtype)).map(|m| (m.position, m.text.as_str())).collect();
	assert_eq!(headings, vec![(anchor.into(), "Concur")], "a paragraph is not a title");
}

#[test]
fn align_toc_to_title_lines_lands_on_a_title_line_but_keeps_a_shorter_label() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Intro.\nWord 18: CONCUR (kun-KUR)\n");
	let mut toc = vec![TocItem::new("CONCUR".to_string(), String::new(), 16.into())];
	align_toc_to_title_lines(&buffer, &mut toc);
	assert_eq!((toc[0].offset, toc[0].name.as_str()), (7.into(), "CONCUR"));
}

#[test]
fn align_toc_to_title_lines_moves_an_entry_to_its_line() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("The end.\nCHAPTER 1\nIt was cold.\nCHAPTER 2\n");
	let mut toc = vec![with_children(
		TocItem::new("C HAPTER 1".to_string(), String::new(), 10.into()),
		vec![TocItem::new("Chapter Two".to_string(), String::new(), 34.into())],
	)];
	align_toc_to_title_lines(&buffer, &mut toc);
	assert_eq!((toc[0].offset, toc[0].name.as_str()), (9.into(), "CHAPTER 1"));
	assert_eq!(
		(toc[0].children[0].offset, toc[0].children[0].name.as_str()),
		(34.into(), "Chapter Two"),
		"a label that isn't the line stays"
	);
}

#[test]
fn align_toc_to_title_lines_keeps_the_label_of_an_entry_at_its_line_start() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Un compromised Performance\n");
	let mut toc = vec![TocItem::new("Uncompromised Performance".to_string(), String::new(), DocPos::ZERO)];
	align_toc_to_title_lines(&buffer, &mut toc);
	assert_eq!(toc[0].name, "Uncompromised Performance");
}

#[test]
fn add_toc_heading_markers_does_not_double_an_existing_heading() {
	let mut buffer = DocumentBuffer::new();
	buffer.append("Chapter One text\nChapter Two text\n");
	buffer.add_marker(Marker::new(MarkerType::Heading1, 17.into()).with_text("Chapter Two".to_string()).with_level(1));
	let toc = vec![
		TocItem::new("Chapter One".to_string(), String::new(), DocPos::ZERO),
		TocItem::new("Chapter Two".to_string(), String::new(), 17.into()),
	];
	add_toc_heading_markers(&mut buffer, &toc);
	let heads_at_17 = buffer.markers.iter().filter(|m| is_heading_marker(m.mtype) && m.position == 17).count();
	assert_eq!(heads_at_17, 1, "the marked-up chapter is not doubled");
	assert!(
		buffer.markers.iter().any(|m| is_heading_marker(m.mtype) && m.position == 0),
		"the unmarked one is filled in"
	);
}
