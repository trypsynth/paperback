//! Japanese braille from IBM's braille editing system and the editors that write its files: BES (`%BET4`) and the older BET (`%BET2`). Japanese libraries and town halls publish braille in them, as the Japan Braille Library and Tsukuba's newsletter do.
//!
//! A file is braille as it is embossed, read with MOMO's `momors-braille-format`. Unlike a BRF, each line says whether its paragraph ends there or wraps onto the next, so paragraphs are joined by that rather than guessed from their indents. MOMO's `momors-braille` back-translates the braille to kana; kanji can't come back, as brailling a text keeps only its reading.

use std::{collections::HashMap, fs, iter, mem, sync::OnceLock};

use anyhow::{Context, Result};
use momors_braille::{BackTransUnknownCharPolicy, BrailleBackTranslator};
use momors_braille_format::{Line, PrintImage, read_bes, read_bet};

use super::{BLANK, Layout, NUMBER_SIGN, as_braille, is_digit_cell, print_buffer};
use crate::{
	document::{Document, ParserContext},
	parser::{
		Parser,
		util::{path::extract_title_from_path, toc::build_toc_from_buffer},
	},
};

/// In a page's data, ends each line.
const LINE_END: u8 = 0xfe;

/// Before the end of a line, says how far in the wrapped lines after it are set, in the byte after it.
const INDENT_MARK: u8 = 0xf6;

/// Before the end of a line, says the next line is a heading, one the transcriber picked for the contents page.
const HEADING_MARK: u8 = 0xf4;

/// How much further in than its first line a heading's later lines are set at most. A marked line further in than that is the author's name, set to the right under the title.
const HEADING_STEP: usize = 4;

/// Dot 2, a small tsu, which a run of stands for the leaders between a contents entry and its page number.
const LEADER: char = '\u{2802}';

pub struct BesParser;

impl Parser for BesParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing BES file");
		let bytes =
			fs::read(&context.file_path).with_context(|| format!("Failed to open BES file '{}'", context.file_path))?;
		let (image, heading_lines) =
			read(&bytes).with_context(|| format!("'{}' is not a BES or BET file", context.file_path))?;
		let layout = layout(&image, &heading_lines, context.strip_running_text);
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
		Ok(document)
	}
}

/// The lines of each page that are headings.
type HeadingLines = Vec<Vec<usize>>;

/// BES and BET share a magic and differ in the version after it, and a file named either way may be the other.
fn read(bytes: &[u8]) -> momors_braille_format::Result<(PrintImage, HeadingLines)> {
	if bytes.get(4) == Some(&b'2') {
		return Ok((read_bet(bytes)?, Vec::new()));
	}
	let mut bytes = bytes.to_vec();
	let heading_lines = take_marks(&mut bytes);
	Ok((read_bes(&bytes)?, heading_lines))
}

/// Finds the headings a BES file marks, and blanks out the indents it gives wrapped lines. `read_bes` skips both marks but not the indent's own byte, which it reads as a cell at the end of the line. Writing the mark over that byte leaves it nothing to read, and the page as long as it says it is.
fn take_marks(bytes: &mut [u8]) -> HeadingLines {
	// two headers of 512 bytes, then a byte before the first page
	const PAGES: usize = 1024;
	const PAGE_MARK: u8 = 0xfd;
	let mut heading_lines = Vec::new();
	let mut start = if bytes.get(PAGES) == Some(&0xff) { PAGES + 1 } else { PAGES };
	// each page is its size, which counts itself, and its data
	while let Some(&[low, high]) = bytes.get(start..start + 2) {
		let size = usize::from(u16::from_le_bytes([low, high]));
		let Some([PAGE_MARK, page @ ..]) = bytes.get_mut(start + 2..start + size) else { break };
		let mut lines = Vec::new();
		let mut line = 0;
		let mut index = 0;
		while index < page.len() {
			match page[index] {
				LINE_END => line += 1,
				HEADING_MARK => lines.push(line + 1),
				INDENT_MARK if page.get(index + 1).is_some_and(|&next| next != LINE_END) => {
					index += 1;
					page[index] = INDENT_MARK;
				}
				_ => {}
			}
			index += 1;
		}
		heading_lines.push(lines);
		start += size;
	}
	heading_lines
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
fn back_translate(translator: &BrailleBackTranslator, paragraph: &str) -> (String, Vec<usize>) {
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
	(result.text, positions)
}

/// The braille rejoined into paragraphs by the line ends the file records, and where each page begins. A page's first line is kept for its header: blank, or a page number at its end, after a title that is running text. `heading_lines` are the lines the file marks as headings.
fn layout(image: &PrintImage, heading_lines: &[Vec<usize>], strip_running_text: bool) -> Layout {
	let mut layout = Layout::default();
	let mut current: Option<String> = None;
	// how far in the current paragraph's first line starts, for an entry whose lines are set under it
	let mut first_indent = 0;
	let mut waiting_pages = Vec::new();
	let width = image
		.pages
		.iter()
		.flatten()
		.map(|line| line.content.trim_end_matches(BLANK).chars().count())
		.max()
		.unwrap_or(0);
	for (page_index, page) in image.pages.iter().enumerate() {
		let headings = page_headings(page, heading_lines.get(page_index).map_or(&[], Vec::as_slice));
		layout.page_starts.push(None);
		waiting_pages.push(layout.page_starts.len() - 1);
		for (index, line) in page.iter().enumerate() {
			let header = (index == 0 && !line.logical_end).then(|| header_title(&line.content)).flatten();
			let (content, ends) = match header {
				Some(title) if strip_running_text || title.is_empty() => continue,
				Some(title) => (title, true),
				None => (line.content.clone(), line.logical_end),
			};
			// A line inside a box ends there, as the box's side does, whatever the file says.
			let (content, boxed) = unboxed(&content);
			let indent = indent_of(&content);
			if current.is_none() {
				first_indent = indent;
			}
			let next = page.get(index + 1).map(|line| line.content.as_str());
			let ends = boxed || (ends && !next.is_some_and(|next| hangs(&content, indent, first_indent, next, width)));
			// A heading's lines are one paragraph, however they were ended, and the line before one isn't part of it.
			let ends = match (headings.get(&index), headings.get(&(index + 1))) {
				(Some(this), Some(next)) => next.first != this.first,
				(None, Some(_)) => true,
				(Some(_), None) => line.logical_end,
				_ => ends,
			};
			let content = without_leaders(content.trim_start_matches(BLANK));
			if content.trim_end_matches(BLANK).is_empty() || is_frame(&content) {
				layout.finish(&mut current);
				continue;
			}
			let starts_heading = headings.get(&index).filter(|heading| heading.first == index);
			if starts_heading.is_some() {
				// the last page's text can stop without saying its paragraph ended
				finish_trimmed(&mut layout, &mut current);
			}
			let paragraph_index = layout.paragraphs.len();
			let paragraph = current.get_or_insert_with(String::new);
			if starts_heading.is_some_and(|heading| !heading.is_author) {
				layout.headings.push(paragraph_index);
			}
			// A wrapped line keeps the blank cell it broke at, and one that broke inside a word, as a long address does, has none to keep.
			let cell = paragraph.chars().count();
			for page in mem::take(&mut waiting_pages) {
				layout.page_starts[page] = Some((paragraph_index, cell));
			}
			paragraph.push_str(&content);
			if !ends && !paragraph.ends_with(BLANK) && line.logical_end {
				paragraph.push(BLANK);
			}
			if ends {
				finish_trimmed(&mut layout, &mut current);
			}
		}
	}
	finish_trimmed(&mut layout, &mut current);
	layout
}

/// Ends the open paragraph, without the blank cell its last line broke at.
fn finish_trimmed(layout: &mut Layout, current: &mut Option<String>) {
	if let Some(paragraph) = current.as_mut() {
		let trimmed = paragraph.trim_end_matches(BLANK).len();
		paragraph.truncate(trimmed);
	}
	layout.finish(current);
}

/// The heading a marked line belongs to.
struct HeadingLine {
	/// The heading's first line.
	first: usize,
	/// Whether it's the author's name, which the transcriber marks along with the title above it for the contents page to give both.
	is_author: bool,
}

/// Gathers a page's marked lines into headings, as a title of two or three lines has each of them marked.
fn page_headings(page: &[Line], marked: &[usize]) -> HashMap<usize, HeadingLine> {
	// the lines an author's post and society can take between the title and the name
	const AUTHOR_WITHIN: usize = 4;
	let mut headings: HashMap<usize, HeadingLine> = HashMap::new();
	// the last title's last line, and its indent
	let mut title: Option<(usize, usize)> = None;
	for &index in marked {
		// the rule over a title can be marked with it
		let Some(line) = page.get(index).filter(|line| !is_frame(line.content.trim_start_matches(BLANK))) else {
			continue;
		};
		let indent = indent_of(&line.content);
		if let Some(above) = index.checked_sub(1).and_then(|above| headings.get(&above)) {
			let first = above.first;
			let first_indent = indent_of(&page[first].content);
			let is_author = above.is_author;
			if !page[index - 1].logical_end || (first_indent..=first_indent + HEADING_STEP).contains(&indent) {
				headings.insert(index, HeadingLine { first, is_author });
				if !is_author {
					title = Some((index, first_indent));
				}
				continue;
			}
		}
		let is_author = title
			.is_some_and(|(last, title_indent)| index - last <= AUTHOR_WITHIN && indent > title_indent + HEADING_STEP);
		headings.insert(index, HeadingLine { first: index, is_author });
		if !is_author {
			title = Some((index, indent));
		}
	}
	headings
}

fn indent_of(content: &str) -> usize {
	content.chars().take_while(|&cell| cell == BLANK).count()
}

/// Whether a line the file ends goes on in the next one all the same, as a contents entry or a list item too long for its line does when each line was ended by hand: the next line is set further in than the entry's first, and its first word wouldn't have fitted on this one.
fn hangs(content: &str, indent: usize, first_indent: usize, next: &str, width: usize) -> bool {
	// the closing marks a sentence can end with, after its full stop, question or exclamation mark
	const CLOSINGS: [char; 2] = ['\u{2824}', '\u{2834}'];
	const ENDINGS: [char; 3] = ['\u{2832}', '\u{2816}', '\u{2822}'];
	let content = content.trim_end_matches(BLANK);
	let next_indent = indent_of(next);
	let Some(word) =
		next[next.len().min(next_indent * BLANK.len_utf8())..].split(BLANK).next().filter(|word| !word.is_empty())
	else {
		return false;
	};
	first_indent >= 1
		&& indent >= first_indent
		&& next_indent > first_indent
		&& !content.trim_end_matches(CLOSINGS).ends_with(ENDINGS)
		&& !is_frame(next)
		&& !next.contains("\u{2802}\u{2802}\u{2802}")
		&& content.chars().count() + 1 + word.chars().count() > width
}

/// A page's header line is the page's number set at the right margin, perhaps after a title: returns the title, which is empty when there is none. A line that isn't one is `None`.
fn header_title(line: &str) -> Option<String> {
	let cells: Vec<char> = line.trim_end_matches(BLANK).chars().collect();
	let token_start = cells.iter().rposition(|&cell| cell == BLANK).map_or(0, |index| index + 1);
	let token = &cells[token_start..];
	let is_page_number = token.len() >= 2
		&& token.len() <= 6
		&& token[0] == NUMBER_SIGN
		&& token[1..].iter().all(|&cell| is_digit_cell(cell) || is_lower_digit_cell(cell));
	let blanks = cells[..token_start].iter().rev().take_while(|&&cell| cell == BLANK).count();
	(cells.is_empty() || (is_page_number && (blanks >= 2 || blanks == token_start))).then(|| {
		cells[..token_start - blanks.min(token_start)].iter().collect::<String>().trim_start_matches(BLANK).to_string()
	})
}

/// Japanese braille numbers the pages before the text with the digits a to j moved down a row, from ⠂ for 1 to ⠴ for 0.
const fn is_lower_digit_cell(cell: char) -> bool {
	matches!(
		cell,
		'\u{2802}'
			| '\u{2806}'
			| '\u{2812}'
			| '\u{2832}'
			| '\u{2822}'
			| '\u{2816}'
			| '\u{2836}'
			| '\u{2826}'
			| '\u{2814}'
			| '\u{2834}'
	)
}

/// A line of one cell over and over, perhaps with a corner at either end, draws a frame around a title or a box, as ⠿⠛⠛⠛⠿ does, and so does a longer one of two cells in turn, as ⠪⠕⠪⠕. It is decoration, not text, so it only ends the paragraph before it.
fn is_frame(content: &str) -> bool {
	let cells: Vec<char> = content.trim_end_matches(BLANK).chars().collect();
	const SHORTEST: usize = 6;
	if cells.len() < SHORTEST {
		return false;
	}
	// longer than a word that says a thing over and over
	const SHORTEST_PAIRED: usize = 16;
	if cells.len() >= SHORTEST_PAIRED && !cells.contains(&BLANK) && cells.iter().zip(&cells[2..]).all(|(a, b)| a == b) {
		return true;
	}
	let inner = &cells[1..cells.len() - 1];
	inner.iter().all(|&cell| cell == inner[0] && cell != BLANK)
}

/// The cells a box's sides are drawn with, left and right: ⠿ for a box of full cells, ⠇ and ⠸ for one of lines, as a title page draws inside another, and those doubled for a heavier line.
const BOX_SIDES: [(&str, &str); 3] =
	[("\u{283f}", "\u{283f}"), ("\u{2807}", "\u{2838}"), ("\u{2807}\u{2807}", "\u{2838}\u{2838}")];

/// A line inside a box, without the box's sides, or boxes' sides when one is drawn inside another, and whether it had any.
fn unboxed(content: &str) -> (String, bool) {
	let mut inner = content.trim_matches(BLANK);
	let mut boxed = false;
	// a side stands apart from what the box holds, so a word that starts and ends with these cells isn't taken for one
	while let Some(within) = BOX_SIDES.iter().find_map(|(left, right)| {
		let within = inner.strip_prefix(left)?.strip_suffix(right)?;
		(within.starts_with(BLANK) && within.ends_with(BLANK)).then_some(within)
	}) {
		inner = within.trim_matches(BLANK);
		boxed = true;
	}
	(if boxed { inner.to_string() } else { content.to_string() }, boxed)
}

/// A contents entry's leaders, three or more small tsu in a row before its page number, read as one space. A run with words after it is an ellipsis, ⠂⠂⠂, and stays; a line of nothing else, a rule or a leader that wrapped, goes.
fn without_leaders(content: &str) -> String {
	let cells: Vec<char> = content.chars().collect();
	let mut out = String::with_capacity(content.len());
	let mut index = 0;
	while index < cells.len() {
		let cell = cells[index];
		let run = cells[index..].iter().take_while(|&&cell| cell == LEADER).count();
		if run < 3 {
			out.extend(&cells[index..index + run.max(1)]);
			index += run.max(1);
			continue;
		}
		let after = &cells[index + run..];
		let rest = &after[after.iter().take_while(|&&cell| cell == BLANK).count()..];
		let alone = out.chars().all(|cell| cell == BLANK) && rest.is_empty();
		if !alone && !is_page_number(rest) {
			out.extend(iter::repeat_n(cell, run));
			index += run;
			continue;
		}
		if !out.ends_with(BLANK) {
			out.push(BLANK);
		}
		index += run + (after.len() - rest.len());
	}
	out
}

/// A number sign and digits, and nothing after but blanks.
fn is_page_number(cells: &[char]) -> bool {
	let end = cells.iter().rposition(|&cell| cell != BLANK).map_or(0, |last| last + 1);
	match &cells[..end] {
		[NUMBER_SIGN, digits @ ..] => !digits.is_empty() && digits.iter().all(|&cell| is_digit_cell(cell)),
		_ => false,
	}
}

#[cfg(test)]
mod tests {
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
	fn front_matter_pages_are_numbered_with_lowered_digits() {
		assert_eq!(header_title("⠀⠀⠀⠀⠼⠆"), Some(String::new()));
		assert_eq!(header_title("⠀⠀⠀⠀⠼⠁⠚"), Some(String::new()));
		assert_eq!(header_title(""), Some(String::new()));
		assert_eq!(header_title("⠀⠀⠓⠜⠒⠀⠼⠃⠚⠃⠋⠏⠴"), None);
	}

	#[test]
	fn frames_and_leaders_are_not_text() {
		assert!(is_frame("⠿⠛⠛⠛⠛⠛⠛⠛⠛⠿"));
		assert!(is_frame("⠛⠛⠛⠛⠛⠛⠛⠛"));
		assert!(is_frame("⠖⠒⠒⠒⠒⠒⠒⠲"));
		assert!(!is_frame("⠞⠈⠺⠡⠴⠔⠀⠓⠜⠒"));
		assert!(!is_frame("⠿⠛⠿"));
		assert!(is_frame("⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕⠪⠕"));
		assert!(!is_frame("⠪⠕⠪⠕⠪⠕"));
		assert_eq!(without_leaders("⠥⠂⠨⠮⠒⠀⠂⠂⠂⠂⠂⠀⠼⠉"), "⠥⠂⠨⠮⠒⠀⠼⠉");
		assert_eq!(without_leaders("⠥⠂⠕"), "⠥⠂⠕");
		assert_eq!(without_leaders("⠀⠀⠀⠂⠂⠂⠂⠂⠂⠂⠂"), "⠀⠀⠀");
		// an ellipsis inside speech, 「……ダッタノカ」, is text: dropping it would leave the opening 「 before a blank, which reads as closing
		assert_eq!(without_leaders("⠤⠂⠂⠂⠀⠐⠕⠂⠕⠎⠡⠤"), "⠤⠂⠂⠂⠀⠐⠕⠂⠕⠎⠡⠤");
		assert_eq!(without_leaders("⠊⠺⠚⠳⠃⠀⠂⠂⠂"), "⠊⠺⠚⠳⠃⠀⠂⠂⠂");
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
		assert_eq!(unboxed("⠇⠇⠀⠀⠇⠀⠁⠴⠏⠀⠸⠀⠀⠸⠸"), ("⠁⠴⠏".to_string(), true));
		assert!(!unboxed("⠿⠿⠀⠁⠿").1);
		assert!(unboxed("⠿⠀⠀⠿").1);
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
		// a sentence's end isn't carried on, nor is a line with room left for the next one's first word
		assert!(!hangs("⠀⠀⠓⠜⠒⠲", 2, 2, "⠀⠀⠀⠀⠞⠒⠚⠩", 6));
		assert!(!hangs("⠀⠀⠓⠜⠒", 2, 2, "⠀⠀⠀⠀⠞⠒⠚⠩", 32));
		assert!(hangs("⠀⠀⠓⠜⠒", 2, 2, "⠀⠀⠀⠀⠞⠒⠚⠩", 6));
	}

	/// `write_bes` writes neither mark, so each is put in by hand: `marks` gives a page, a line, and what goes before that line's end.
	fn with_marks(image: &PrintImage, marks: &[(usize, usize, &[u8])]) -> Vec<u8> {
		let bytes = write_bes(image);
		let mut out = bytes[..1025].to_vec();
		let mut start = 1025;
		for page in 0..image.pages.len() {
			let size = usize::from(u16::from_le_bytes([bytes[start], bytes[start + 1]]));
			let mut data = Vec::new();
			let mut line = 0;
			for &byte in &bytes[start + 2..start + size] {
				if byte == LINE_END {
					for (_, _, mark) in marks.iter().filter(|mark| (mark.0, mark.1) == (page, line)) {
						data.extend_from_slice(mark);
					}
					line += 1;
				}
				data.push(byte);
			}
			out.extend(u16::try_from(data.len() + 2).unwrap().to_le_bytes());
			out.extend(data);
			start += size;
		}
		out.extend_from_slice(&bytes[start..]);
		out
	}

	fn parse_bytes(bytes: Vec<u8>) -> Document {
		let dir = TempDir::new("bes-parser");
		let path = dir.write_str("book.bes", bytes);
		BesParser.parse(&ParserContext::new(path)).expect("parse BES file")
	}

	#[test]
	fn a_wrapped_line_s_indent_is_not_a_cell() {
		// as the Braille Authority's newsletter 27 has it, where the 8 read as ⠈ and ran into the 9 after it
		let pages = image(&[&[("⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁", false), ("⠀⠀⠀⠀⠀⠀⠮⠒⠪⠩⠀", false), ("⠼⠊⠐⠡⠝", true), ("⠀⠀⠓⠜⠒", true)]]);
		let document = parse_bytes(with_marks(&pages, &[(0, 1, &[INDENT_MARK, 0xa8]), (0, 2, &[INDENT_MARK, 0xa0])]));
		assert_eq!(document.buffer.content, format!("{} 9ガツ\nリヨー\n", kana("⠮⠒⠪⠩")));
	}

	fn kana(cells: &str) -> String {
		back_translate(translator().unwrap(), cells).0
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
		let mark: &[u8] = &[HEADING_MARK];
		let document =
			parse_bytes(with_marks(&pages, &[(0, 0, mark), (0, 1, mark), (0, 2, mark), (0, 4, mark), (0, 6, mark)]));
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
		let document = parse_bytes(with_marks(&pages, &[(1, 0, &[HEADING_MARK])]));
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
