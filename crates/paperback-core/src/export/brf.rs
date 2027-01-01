//! A document as a Braille Ready File: translated with a liblouis table, and set out on an embosser's pages the way BANA's Braille Formats does, with headings centered, paragraphs indented, and lists and tables running over further in.
mod pages;
mod transcriber;

use anyhow::Result;
use rayon::prelude::*;

use self::{
	pages::{Block, Setting},
	transcriber::{Spacing, Transcriber},
};
use crate::{
	document::{DocLen, DocPos, DocumentBuffer, DocumentHandle, Marker, MarkerType, is_heading_marker},
	parser::{braille::DEFAULT_TABLE, convert::block_spans::LINE_BREAK},
};

/// What an embosser's letter-size paper holds, and so what most braille is laid out for.
pub const DEFAULT_CELLS_PER_LINE: usize = 40;
pub const DEFAULT_LINES_PER_PAGE: usize = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrfOptions {
	/// One of [`crate::parser::braille::braille_tables`].
	pub table: &'static str,
	/// 0 leaves every paragraph on one line, for a braille display that wraps lines itself, and then there are no pages either.
	pub cells_per_line: usize,
	/// 0 is one page of any length.
	pub lines_per_page: usize,
}

impl Default for BrfOptions {
	fn default() -> Self {
		Self { table: DEFAULT_TABLE, cells_per_line: DEFAULT_CELLS_PER_LINE, lines_per_page: DEFAULT_LINES_PER_PAGE }
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brf {
	pub text: String,
	/// How many of the document's letters there are, and how many the table had no braille for and wrote as full cells.
	pub letters: usize,
	pub unknown_letters: usize,
}

impl Brf {
	/// Whether the table is for another script than the document's, so that much of the braille is only full cells. A few foreign words in a book aren't that.
	#[must_use]
	pub const fn is_wrong_table(&self) -> bool {
		self.unknown_letters * 10 > self.letters
	}
}

/// The document in North American Braille ASCII, whatever the table's language, since embossers and braille displays expect it.
///
/// # Errors
///
/// Returns an error if the table can't be read, or writes eight-dot braille, which a Braille Ready File can't hold.
pub fn render(doc: &DocumentHandle, options: &BrfOptions) -> Result<Brf> {
	let buffer = &doc.document().buffer;
	let transcriber = Transcriber::new(options.table, &buffer.content)?;
	let blocks: Vec<Block> = lines(buffer)
		.into_par_iter()
		.map(|line| Block { cells: transcriber.transcribe(line.text, line.spacing, &line.emphasis), ..line.block })
		.collect();
	let letters = buffer.content.chars().filter(|character| character.is_alphabetic()).count();
	let unknown_letters = buffer.content.chars().filter(|&character| transcriber.is_unknown_letter(character)).count();
	Ok(Brf { text: pages::write(&blocks, options.cells_per_line, options.lines_per_page), letters, unknown_letters })
}

/// A line of the document's text, and how braille sets it out.
struct Line<'a> {
	text: &'a str,
	spacing: Spacing,
	emphasis: Vec<Marker>,
	/// Without its cells yet.
	block: Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
	Paragraph,
	/// A paragraph with line breaks of its own, as verse and addresses have, whose lines need telling apart from ones that run over.
	BrokenParagraph,
	Heading(i32),
	/// Where the outermost list starts, as one list can follow another.
	List(DocPos),
	/// Where the table starts.
	Table(DocPos),
	Preformatted,
	Separator,
}

/// The markers of one kind in reading order, for a walk over the lines that asks only about places further and further on.
struct Spans<'a> {
	markers: Vec<&'a Marker>,
	next: usize,
	open: Vec<&'a Marker>,
}

impl<'a> Spans<'a> {
	fn new(buffer: &'a DocumentBuffer, is_wanted: impl Fn(&Marker) -> bool) -> Self {
		let mut markers: Vec<&Marker> = buffer.markers.iter().filter(|marker| is_wanted(marker)).collect();
		markers.sort_by(|a, b| a.position.cmp(&b.position).then_with(|| b.length.cmp(&a.length)));
		Self { markers, next: 0, open: Vec::new() }
	}

	/// The markers over any of the text from `start` to `end`, outermost first.
	fn over(&mut self, start: DocPos, end: DocPos) -> &[&'a Marker] {
		self.open.retain(|marker| marker.position + marker.length > start);
		while let Some(marker) = self.markers.get(self.next).filter(|marker| marker.position < end) {
			if marker.position + marker.length > start {
				self.open.push(marker);
			}
			self.next += 1;
		}
		&self.open
	}

	/// The first marker placed from `start` up to and including `end`; those before are passed for good.
	fn placed(&mut self, start: DocPos, end: DocPos) -> Option<&'a Marker> {
		while self.markers.get(self.next).is_some_and(|marker| marker.position < start) {
			self.next += 1;
		}
		self.markers.get(self.next).copied().filter(|marker| marker.position <= end)
	}
}

/// How many lists deep each outermost list goes, by where it starts: every item of a list runs over to the same cell, past its deepest item's start.
fn list_depths(buffer: &DocumentBuffer) -> Vec<(DocPos, usize)> {
	let mut lists = Spans::new(buffer, |marker| marker.mtype == MarkerType::List);
	let mut depths: Vec<(DocPos, usize)> = Vec::new();
	for list in lists.markers.clone() {
		let open = lists.over(list.position, list.position + DocLen::ONE);
		let Some(outermost) = open.first() else { continue };
		match depths.last_mut() {
			Some((start, depth)) if *start == outermost.position => *depth = (*depth).max(open.len()),
			_ => depths.push((outermost.position, open.len())),
		}
	}
	depths
}

/// A line drawn across the page with characters, as plain text does, which takes as many cells as the writer's screen had columns.
fn is_rule(text: &str) -> bool {
	const SHORTEST: usize = 6;
	let text = text.trim();
	text.chars().next().is_some_and(|first| {
		matches!(first, '-' | '=' | '_' | '*' | '~' | '#' | '+' | '.' | '\u{2010}'..='\u{2015}' | '\u{2500}'..='\u{257f}')
			&& text.chars().all(|character| character == first)
			&& text.chars().nth(SHORTEST - 1).is_some()
	})
}

fn lines(buffer: &DocumentBuffer) -> Vec<Line<'_>> {
	let of_type = |mtype| Spans::new(buffer, move |marker| marker.mtype == mtype);
	let mut headings = Spans::new(buffer, |marker| is_heading_marker(marker.mtype));
	let mut breaks = Spans::new(buffer, |marker| marker.mtype == MarkerType::Block && marker.reference == LINE_BREAK);
	let mut separators = of_type(MarkerType::Separator);
	let mut items = of_type(MarkerType::ListItem);
	let mut lists = of_type(MarkerType::List);
	let mut tables = of_type(MarkerType::Table);
	let mut preformatted = of_type(MarkerType::Preformatted);
	let mut emphasis = Spans::new(buffer, |marker| transcriber::emphasis_class(marker.mtype).is_some());
	let depths = list_depths(buffer);
	let mut lines: Vec<Line> = Vec::new();
	let mut previous: Option<Kind> = None;
	let mut blank_since = false;
	let mut start = DocPos::ZERO;
	for text in buffer.content.split('\n') {
		let end = start + DocLen::of(text);
		let next_start = end + DocLen::ONE;
		if text.trim().is_empty() {
			blank_since |= previous.is_some();
			start = next_start;
			continue;
		}
		let goes_on = breaks.placed(start, start).is_some();
		let is_broken = goes_on || breaks.placed(next_start, next_start).is_some();
		let open_lists = lists.over(start, end);
		let indent = text.chars().take_while(|character| character.is_whitespace()).count();
		let (kind, first, runover) = if let Some(heading) = headings.placed(start, end) {
			(Kind::Heading(i32::from(heading.mtype) + 1), 0, 0)
		} else if let Some(Kind::Heading(level)) = previous.filter(|_| goes_on) {
			(Kind::Heading(level), 0, 0)
		} else if separators.placed(start, end).is_some() || is_rule(text) {
			(Kind::Separator, 0, 0)
		} else if !preformatted.over(start, end).is_empty() {
			(Kind::Preformatted, indent, indent + 2)
		} else if let Some(table) = tables.over(start, end).first() {
			(Kind::Table(table.position), 0, 2)
		} else if let Some(outermost) = open_lists.first() {
			let deepest = depths.partition_point(|&(list, _)| list <= outermost.position);
			let runover = deepest.checked_sub(1).map_or(1, |index| depths[index].1) * 2;
			let first = if items.placed(start, end).is_some() { (open_lists.len() - 1) * 2 } else { runover };
			(Kind::List(outermost.position), first, runover)
		} else if is_broken {
			(Kind::BrokenParagraph, 0, 2)
		} else {
			(Kind::Paragraph, 2, 0)
		};
		let setting = match kind {
			Kind::Heading(..=1) => Setting::Centered,
			Kind::Heading(2) => Setting::Indented { first: 4, runover: 4 },
			Kind::Heading(_) => Setting::Indented { first: 6, runover: 6 },
			Kind::Separator => Setting::Separator,
			_ => Setting::Indented { first, runover },
		};
		let is_heading = matches!(kind, Kind::Heading(_));
		let blank_before = previous.is_some_and(|previous| match (previous, kind) {
			_ if goes_on => false,
			(_, Kind::Heading(_) | Kind::Separator | Kind::BrokenParagraph)
			| (Kind::Heading(..=1) | Kind::Separator, _) => true,
			// A paragraph's indent already tells it from the one before.
			(Kind::Heading(_), _) | (Kind::Paragraph, Kind::Paragraph) => false,
			(Kind::Preformatted, Kind::Preformatted) => blank_since,
			(previous, kind) => previous != kind,
		});
		let whole = (start + DocLen::from_raw(indent))..(start + DocLen::of(text.trim_end()));
		let emphasis = emphasis
			.over(start, end)
			.iter()
			// A heading is set apart by where it's placed, so braille leaves out bold or italic over all of it.
			.filter(|marker| {
				!is_heading || marker.position > whole.start || marker.position + marker.length < whole.end
			})
			.map(|marker| {
				let from = marker.position.max(start);
				let until = (marker.position + marker.length).min(end);
				Marker::new(marker.mtype, from.since(start).as_pos()).with_length(until.since(from))
			})
			.collect();
		let spacing =
			if matches!(kind, Kind::Table(_) | Kind::Preformatted) { Spacing::Kept } else { Spacing::Collapsed };
		lines.push(Line {
			text,
			spacing,
			emphasis,
			block: Block { cells: String::new(), setting, blank_before, keep_with_next: is_heading },
		});
		previous = Some(kind);
		blank_since = false;
		start = next_start;
	}
	lines
}

#[cfg(test)]
mod tests;
