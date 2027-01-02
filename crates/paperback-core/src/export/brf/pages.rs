//! Braille set out on pages: wrapped to the line length, spaced with blank lines, and written as braille ASCII.
use std::{iter, mem};

use braille_kit::cell::{BLANK, north_american_ascii};

/// Cells left clear on each side of a centered line. BANA asks for three; a fourth is what tells a centered line from an indented one when the file is read back.
const CENTERED_MARGIN: usize = 4;

/// Dots 2 and 5, which a line across the page is made of.
const SEPARATOR: char = '\u{2812}';
const SEPARATOR_LEN: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Setting {
	Centered,
	/// The blank cells before its first line, and before the lines it runs over onto.
	Indented {
		first: usize,
		runover: usize,
	},
	/// A line across the page, whatever the text drew it with.
	Separator,
}

#[derive(Debug)]
pub(super) struct Block {
	pub cells: String,
	pub setting: Setting,
	pub blank_before: bool,
	/// A heading at the foot of a page belongs on the next, with what it heads.
	pub keep_with_next: bool,
}

/// The words of `cells` in lines of at most `width`, the first after `first` blank cells and the rest after `runover`. Blank cells between words are kept, as they set a table's columns apart, except where a line ends.
fn wrap(cells: &str, first: usize, runover: usize, width: usize) -> Vec<String> {
	// An indent of more than half the line, as deep lists and code have on a narrow one, would leave a word or two a line.
	let (first, runover) = (first.min(width / 2), runover.min(width / 2));
	// A word that only fits a line without the indent, such as a rule drawn across a braille page, is better whole than indented.
	let first_word = cells.trim_matches(BLANK).split(BLANK).next().unwrap_or_default().chars().count();
	let first = if first_word <= width { first.min(width - first_word) } else { first };
	let mut lines = Vec::new();
	let mut line = blanks(first);
	let mut line_len = first;
	let mut is_empty = true;
	let mut gap = 0;
	for word in cells.trim_matches(BLANK).split(BLANK) {
		if word.is_empty() {
			gap += 1;
			continue;
		}
		let mut word = word;
		let mut word_len = word.chars().count();
		if !is_empty && line_len + gap + word_len > width {
			lines.push(mem::replace(&mut line, blanks(runover)));
			line_len = runover;
			is_empty = true;
		}
		if !is_empty {
			line.push_str(&blanks(gap));
			line_len += gap;
		}
		// Longer than a whole line, as a web address can be. It is cut with nothing to show it, since a hyphen would read as part of it.
		while line_len + word_len > width {
			let room = width - line_len;
			let (head, tail) = super::super::split_after_chars(word, room);
			line.push_str(head);
			lines.push(mem::replace(&mut line, blanks(runover)));
			line_len = runover;
			word = tail;
			word_len -= room;
		}
		line.push_str(word);
		line_len += word_len;
		is_empty = false;
		gap = 1;
	}
	if !is_empty {
		lines.push(line);
	}
	lines
}

fn blanks(count: usize) -> String {
	iter::repeat_n(BLANK, count).collect()
}

fn centered(line: &str, width: usize) -> String {
	let mut centered = blanks(width.saturating_sub(line.chars().count()) / 2);
	centered.push_str(line);
	centered
}

fn set_out(block: &Block, width: usize) -> Vec<String> {
	match block.setting {
		Setting::Indented { first, runover } => wrap(&block.cells, first, runover, width),
		Setting::Separator => {
			vec![centered(&iter::repeat_n(SEPARATOR, SEPARATOR_LEN.min(width)).collect::<String>(), width)]
		}
		Setting::Centered => {
			let margins = CENTERED_MARGIN * 2;
			let room = if width > margins * 2 { width - margins } else { width };
			wrap(&block.cells, 0, 0, room).iter().map(|line| centered(line, width)).collect()
		}
	}
}

/// Each block on a line of its own, with nothing but its braille.
fn unwrapped(block: &Block) -> String {
	match block.setting {
		Setting::Separator => iter::repeat_n(SEPARATOR, SEPARATOR_LEN).collect(),
		_ => block.cells.trim_matches(BLANK).to_string(),
	}
}

pub(super) fn write(blocks: &[Block], width: usize, height: usize) -> String {
	let mut out = String::new();
	if width == 0 {
		for line in blocks.iter().map(unwrapped).filter(|line| !line.is_empty()) {
			push_line(&mut out, &line);
		}
		return out;
	}
	let set: Vec<(Vec<String>, &Block)> =
		blocks.iter().map(|block| (set_out(block, width), block)).filter(|(lines, _)| !lines.is_empty()).collect();
	let mut used = 0;
	for (index, (lines, block)) in set.iter().enumerate() {
		let is_heading_run = index > 0 && set[index - 1].1.keep_with_next;
		if height > 0 && used > 0 && block.keep_with_next && !is_heading_run {
			let needed = kept_together(&set[index..]);
			if needed <= height && used + needed > height {
				end_page(&mut out, &mut used);
			}
		}
		if block.blank_before && used > 0 && (height == 0 || used < height) {
			push_line(&mut out, "");
			used += 1;
		}
		for line in lines {
			if height > 0 && used == height {
				end_page(&mut out, &mut used);
			}
			push_line(&mut out, line);
			used += 1;
		}
	}
	if height > 0 && used > 0 {
		end_page(&mut out, &mut used);
	}
	out
}

/// The lines a run of headings takes up with the first line of what it heads, counting the blank lines between.
fn kept_together(set: &[(Vec<String>, &Block)]) -> usize {
	let mut needed = 0;
	for (lines, block) in set {
		needed += usize::from(block.blank_before);
		if !block.keep_with_next {
			return needed + 1;
		}
		needed += lines.len();
	}
	needed
}

fn end_page(out: &mut String, used: &mut usize) {
	out.push('\x0c');
	*used = 0;
}

fn push_line(out: &mut String, line: &str) {
	out.extend(line.trim_end_matches(BLANK).chars().filter_map(north_american_ascii));
	out.push_str("\r\n");
}
