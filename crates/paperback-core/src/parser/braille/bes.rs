//! Japanese braille from IBM's braille editing system and the editors that write its files: BES (`%BET4`) and the older BET (`%BET2`). Japanese libraries and town halls publish braille in them, as the Japan Braille Library and Tsukuba's newsletter do.
//!
//! A file is braille as it is embossed, read and joined into paragraphs by `braille-kit` with MOMO's `momors-braille-format`. Unlike a BRF, each line says whether its paragraph ends there or wraps onto the next, so paragraphs are joined by that rather than guessed from their indents. MOMO's `momors-braille` back-translates the braille to kana; kanji can't come back, as brailling a text keeps only its reading.

use std::{fs, sync::OnceLock};

use anyhow::{Context, Result};
use braille_kit::bes::{layout, read};
use momors_braille::{BackTransUnknownCharPolicy, BrailleBackTranslator};

use super::{Print, as_braille, print_buffer};
use crate::{
	document::{BrailleSource, Document, ParserContext},
	parser::{
		Parser,
		util::{path::extract_title_from_path, toc::build_toc_from_buffer},
	},
};

pub struct BesParser;

impl Parser for BesParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing BES file");
		let bytes =
			fs::read(&context.file_path).with_context(|| format!("Failed to open BES file '{}'", context.file_path))?;
		let image = read(&bytes).with_context(|| format!("'{}' is not a BES or BET file", context.file_path))?;
		let layout = layout(&image, context.strip_running_text);
		let buffer = if context.keep_braille {
			print_buffer(&layout, as_braille)
		} else {
			let translator = translator()?;
			print_buffer(&layout, |paragraph| back_translate(translator, paragraph))
		};
		tracing::debug!(path = %context.file_path, pages = image.pages.len(), "parsed BES file");
		let mut document = Document::new().with_title(extract_title_from_path(&context.file_path));
		document.toc_items = build_toc_from_buffer(&buffer);
		document.set_buffer(buffer);
		// eBraille's registry has no name yet for Japanese kana braille, and liblouis no table.
		let named = Some(("ja-Brai".to_owned(), "Japanese no-grade".to_owned()));
		document.braille_source = Some(BrailleSource { table: None, named });
		Ok(document)
	}
}

/// Cells it has no kana for are kept as cells rather than dropped, so a reader sees that something was there.
fn translator() -> Result<&'static BrailleBackTranslator> {
	static TRANSLATOR: OnceLock<BrailleBackTranslator> = OnceLock::new();
	if let Some(translator) = TRANSLATOR.get() {
		return Ok(translator);
	}
	let translator = BrailleBackTranslator::from_embedded()
		.context("MOMO's Japanese braille table could not be read")?
		.with_unknown_char_policy(BackTransUnknownCharPolicy::PassThrough);
	Ok(TRANSLATOR.get_or_init(|| translator))
}

/// The paragraph's kana, and for each of its cells where that cell's kana begins.
fn back_translate(translator: &BrailleBackTranslator, paragraph: &str) -> Print {
	let result = translator.back_translate_aligned(paragraph);
	let cells = paragraph.chars().count();
	let mut positions = vec![None; cells];
	let mut offset = 0;
	for segment in &result.segments {
		for position in positions.iter_mut().take(segment.cell_end.min(cells)).skip(segment.cell_start) {
			*position = Some(offset);
		}
		offset += segment.text.chars().count();
	}
	// A cell no segment covers, as a prefix that came to nothing, begins where the next cell's text does.
	let mut next = result.text.chars().count();
	let positions = positions
		.into_iter()
		.rev()
		.map(|position| {
			next = position.unwrap_or(next);
			next
		})
		.collect::<Vec<_>>()
		.into_iter()
		.rev()
		.collect();
	// The Japanese translator gives no emphasis.
	Print { text: result.text, positions, emphasis: Vec::new() }
}

#[cfg(test)]
mod tests {
	use braille_kit::bes::{Line, PrintImage};
	use momors_braille_format::write_bes;

	use super::*;
	use crate::{document::MarkerType, util::test_support::TempDir};

	fn image(pages: &[&[(&str, bool)]]) -> PrintImage {
		let mut image = PrintImage::new(32, 18);
		image.pages =
			pages.iter().map(|page| page.iter().map(|&(content, end)| Line::new(content, end)).collect()).collect();
		image
	}

	fn parse(image: &PrintImage, context: impl FnOnce(ParserContext) -> ParserContext) -> Document {
		let dir = TempDir::new("bes-parser");
		let path = dir.write_str("book.bes", write_bes(image));
		BesParser.parse(&context(ParserContext::new(path))).expect("parse BES file")
	}

	fn page_markers(document: &Document) -> Vec<usize> {
		document
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::PageBreak)
			.map(|marker| marker.position.get())
			.collect()
	}

	/// Pages as the Japan Braille Library writes them: a header with the page number at the right, a heading, and a paragraph that wraps across lines and onto the next page.
	fn library_pages() -> PrintImage {
		image(&[
			&[
				("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁", false),
				("⠀⠀⠀⠀⠀⠀⠓⠜⠒⠀⠞⠒⠚⠩", true),
				("", true),
				("⠀⠀⠞⠈⠺⠡⠴⠔⠀⠓⠜⠒⠀", false),
				("⠹⠙⠇⠄⠀", false),
			],
			&[("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠃", false), ("⠓⠜⠒⠀⠞⠒⠚⠩⠐⠡⠀⠧⠝⠜⠒⠐⠟⠹⠲", true)],
		])
	}

	#[test]
	fn joins_wrapped_lines_by_the_line_ends_the_file_records() {
		let document = parse(&library_pages(), |context| context);
		assert_eq!(
			document.buffer.content,
			"リヨー トーロク\nトショカンヲ リヨー スルニワ リヨー トーロクガ ヒツヨーデス。\n"
		);
	}

	#[test]
	fn marks_each_page_where_its_text_begins() {
		let document = parse(&library_pages(), |context| context);
		let second = document.buffer.content.chars().position(|character| character == 'リ').unwrap();
		let markers = page_markers(&document);
		assert_eq!(markers[0], 0);
		// the second page begins mid-paragraph, at its first word
		let text: String = document.buffer.content.chars().skip(markers[1]).take(3).collect();
		assert_eq!(text, "リヨー");
		assert!(markers[1] > second);
	}

	#[test]
	fn keeps_the_braille_when_asked() {
		let document = parse(&library_pages(), |context| ParserContext { keep_braille: true, ..context });
		assert_eq!(document.buffer.content, "⠓⠜⠒ ⠞⠒⠚⠩\n⠞⠈⠺⠡⠴⠔ ⠓⠜⠒ ⠹⠙⠇⠄ ⠓⠜⠒ ⠞⠒⠚⠩⠐⠡ ⠧⠝⠜⠒⠐⠟⠹⠲\n");
	}

	#[test]
	fn a_header_s_title_is_running_text() {
		let pages = image(&[&[("⠀⠀⠀⠀⠞⠒⠚⠩⠀⠀⠼⠁", false), ("⠀⠀⠓⠜⠒", true)]]);
		assert_eq!(parse(&pages, |context| context).buffer.content, "リヨー\n");
		let kept = parse(&pages, |context| ParserContext { strip_running_text: false, ..context });
		assert_eq!(kept.buffer.content, "トーロク\nリヨー\n");
	}

	#[test]
	fn a_title_page_drawn_in_a_box_is_read_a_line_at_a_time() {
		// as a novel from the Mobile braille circle draws one, a box of lines inside a box of full cells, every line wrapping onto the next
		let pages = image(&[&[
			("⠿⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠿⠀", false),
			("⠿⠀⠀⠀⠈⠹⠅⠒⠐⠯⠙⠀⠀⠀⠀⠿⠀", false),
			("⠿⠀⠀⠖⠒⠒⠒⠒⠒⠒⠒⠒⠲⠀⠀⠿⠀", false),
			("⠿⠀⠀⠇⠀⠀⠁⠴⠏⠀⠀⠀⠸⠀⠀⠿⠀", false),
			("⠿⠀⠀⠓⠒⠒⠒⠒⠒⠒⠒⠒⠚⠀⠀⠿⠀", false),
			("⠿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠿⠀", false),
			("⠿⠀⠀⠀⠐⠕⠃⠼⠁⠡⠴⠀⠀⠀⠀⠿⠀", false),
			("⠿⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠿", true),
		]]);
		assert_eq!(parse(&pages, |context| context).buffer.content, "シュナーベル\nアンネ\nダイ1カン\n");
	}

	#[test]
	fn a_contents_entry_ended_by_hand_at_each_line_is_one_paragraph() {
		// as the Braille Authority of Japan's magazine lists its back issues: every line ended by hand, an entry's second line set two cells under its first, and the closing bracket on that second line
		let pages = image(&[&[
			("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁", false),
			("⠀⠀⠀⠀⠀⠀⠤⠐⠕⠃⠼⠉⠐⠪⠒⠤⠶⠼⠁⠊⠛⠛⠏⠴⠀⠼⠁⠐⠡⠝", true),
			("⠀⠀⠀⠀⠀⠀⠀⠀⠥⠝⠡⠶", true),
			("⠀⠀⠀⠀⠇⠮⠴⠀⠟⠴⠐⠳", true),
			("⠀⠀⠀⠀⠀⠀⠟⠴⠐⠳", true),
		]]);
		assert_eq!(
			parse(&pages, |context| context).buffer.content,
			"「ダイ3ゴー」（1977ネン 1ガツ ハツカ）\nニホン テンジ\nテンジ\n"
		);
	}

	/// The same pages with each heading marked on the line before it, given as a page and the heading's line.
	fn with_headings(mut image: PrintImage, headings: &[(usize, usize)]) -> PrintImage {
		for &(page, line) in headings {
			image.pages[page][line - 1].next_is_heading = true;
		}
		image
	}

	#[test]
	fn marked_lines_are_headings() {
		// a title over two lines, the author's society, which isn't marked, and the author, which is; then a heading after text
		let pages = image(&[&[
			("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁", false),
			("⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕", false),
			("⠀⠀⠀⠀⠀⠀⠓⠜⠒", true),
			("⠀⠀⠀⠀⠀⠀⠀⠀⠞⠒⠚⠩", true),
			("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠟⠴⠐⠳", true),
			("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠁⠴⠏", true),
			("⠀⠀⠓⠜⠒⠲", true),
			("⠀⠀⠀⠀⠞⠒⠚⠩", true),
			("⠀⠀⠓⠜⠒⠲", true),
		]]);
		let document = parse(&with_headings(pages, &[(0, 1), (0, 2), (0, 3), (0, 5), (0, 7)]), |context| context);
		assert_eq!(document.buffer.content, "リヨー トーロク\nテンジ\nアンネ\nリヨー。\nトーロク\nリヨー。\n");
		let headings: Vec<(&str, usize)> = document
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::Heading1)
			.map(|marker| (marker.text.as_str(), marker.position.get()))
			.collect();
		assert_eq!(headings, [("リヨー トーロク", 0), ("トーロク", 22)]);
		let toc: Vec<&str> = document.toc_items.iter().map(|item| item.name.as_str()).collect();
		assert_eq!(toc, ["リヨー トーロク", "トーロク"]);
	}

	#[test]
	fn a_heading_ends_the_text_the_last_page_stopped_in() {
		let pages = image(&[
			&[("⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁", false), ("⠀⠀⠓⠜⠒⠀", false)],
			&[("⠀⠀⠀⠀⠀⠀⠀⠀⠼⠃", false), ("⠀⠀⠀⠀⠀⠀⠞⠒⠚⠩", true), ("⠀⠀⠟⠴⠐⠳", true)],
		]);
		let document = parse(&with_headings(pages, &[(1, 1)]), |context| context);
		assert_eq!(document.buffer.content, "リヨー\nトーロク\nテンジ\n");
		assert_eq!(document.toc_items[0].name, "トーロク");
	}

	#[test]
	fn reads_the_older_bet_files_too() {
		// BET has no extended header, and its pages follow one another unsized, each after a page mark.
		let mut bytes = b"%BET2".to_vec();
		bytes.resize(512, b' ');
		bytes[0x16..0x1a].copy_from_slice(b"3318");
		// ⠓⠜⠒ wrapped onto ⠞⠒⠚⠩, which ends the paragraph
		bytes.extend([0xfd, 0xb3, 0xbc, 0xb2, 0xa0, 0xfe, 0xbe, 0xb2, 0xba, 0xc9, 0x0d, 0xfe, 0xff]);
		let dir = TempDir::new("bes-parser");
		let path = dir.write_str("book.bet", bytes);
		let document = BesParser.parse(&ParserContext::new(path)).expect("parse BET file");
		assert_eq!(document.buffer.content, "リヨー トーロク\n");
	}

	#[test]
	fn a_file_that_is_not_bes_is_an_error() {
		let dir = TempDir::new("bes-parser");
		let path = dir.write_str("book.bes", "not braille at all, just some text that is long enough");
		assert!(BesParser.parse(&ParserContext::new(path)).is_err());
	}
}
