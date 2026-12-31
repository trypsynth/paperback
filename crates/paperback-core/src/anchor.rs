//! Finds saved places again after a document's text has changed, as when its file was edited or a new version of Paperback reads it differently (#1425).
//!
//! An [`Anchor`] keeps the letters just before a place and just after it. Spaces and line breaks are neither kept nor compared, since how lines are joined and how many are blank is what changes most between two readings of the same file.

use aho_corasick::AhoCorasick;
use serde::{Deserialize, Serialize};

use crate::document::{DocLen, DocPos, Document, DocumentBuffer, TocItem};

/// How many letters are kept on each side. Kept whole rather than grown until unique, which would mean searching the text on every save.
const KEPT: usize = 64;
/// The fewest trusted on one side alone.
const FEWEST: usize = 32;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Anchor {
	#[serde(default, skip_serializing_if = "String::is_empty")]
	before: String,
	#[serde(default, skip_serializing_if = "String::is_empty")]
	after: String,
	/// The table of contents entry the place is under, for when the words around it are gone.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	section: String,
	#[serde(default)]
	into_section: DocLen,
}

/// Where a place is now. The two differ by the space between its letters, which belongs to neither: a place, or the start of a range, goes to the letter after it, and the end of a range stays on the letter before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landing {
	pub start: DocPos,
	pub end: DocPos,
}

impl Landing {
	const fn on(position: DocPos) -> Self {
		Self { start: position, end: position }
	}
}

impl Anchor {
	#[must_use]
	pub fn at(document: &Document, position: DocPos) -> Self {
		let buffer = &document.buffer;
		let (before, after) = buffer.content.split_at(buffer.byte_at(position).get());
		let is_letter = |c: &char| !c.is_whitespace();
		let mut backwards: Vec<char> = before.chars().rev().filter(is_letter).take(KEPT).collect();
		backwards.reverse();
		let section = sections(&document.toc_items)
			.into_iter()
			.filter(|item| item.offset <= position)
			.max_by_key(|item| item.offset);
		Self {
			before: backwards.into_iter().collect(),
			after: after.chars().filter(is_letter).take(KEPT).collect(),
			section: section.map(|item| item.name.clone()).unwrap_or_default(),
			into_section: section.map(|item| position - item.offset).unwrap_or_default(),
		}
	}

	/// What to look for, the most telling first, each with how many bytes into it the place is.
	fn needles(&self) -> Vec<(String, usize)> {
		let mut needles = vec![(format!("{}{}", self.before, self.after), self.before.len())];
		let (before, after) = (last(&self.before, FEWEST), first(&self.after, FEWEST));
		for (needle, at) in
			[(self.after.as_str(), 0), (self.before.as_str(), self.before.len()), (after, 0), (before, before.len())]
		{
			if needle.chars().count() >= FEWEST {
				needles.push((needle.to_string(), at));
			}
		}
		needles
	}

	/// The same share of the way through the text, or the same distance into the section where the new text still has it.
	fn estimate(&self, position: DocPos, old_len: DocLen, document: &Document) -> DocPos {
		let end = document.buffer.end();
		let scaled = scale(position.get(), old_len.get(), end.get());
		if self.section.is_empty() {
			return DocPos::from_raw(scaled);
		}
		let sections = sections(&document.toc_items);
		let Some(section) = sections
			.iter()
			.filter(|item| item.name == self.section)
			.min_by_key(|item| (item.offset + self.into_section).get().abs_diff(scaled))
		else {
			return DocPos::from_raw(scaled);
		};
		let next =
			sections.iter().map(|item| item.offset).filter(|&offset| offset > section.offset).min().unwrap_or(end);
		(section.offset + self.into_section).min(next)
	}
}

fn sections(items: &[TocItem]) -> Vec<&TocItem> {
	let mut all = Vec::new();
	let mut left: Vec<&TocItem> = items.iter().rev().collect();
	while let Some(item) = left.pop() {
		all.push(item);
		left.extend(item.children.iter().rev());
	}
	all
}

/// The same share of `new_len` as `part` is of `old_len`.
pub(crate) fn scale(part: usize, old_len: usize, new_len: usize) -> usize {
	let scaled = new_len as u64 * part as u64 / old_len.max(1) as u64;
	usize::try_from(scaled).map_or(new_len, |scaled| scaled.min(new_len))
}

fn first(text: &str, count: usize) -> &str {
	text.char_indices().nth(count).map_or(text, |(end, _)| &text[..end])
}

fn last(text: &str, count: usize) -> &str {
	text.char_indices().rev().nth(count - 1).map_or(text, |(start, _)| &text[start..])
}

/// How often something was looked for and found, and the place nearest to where it was expected.
#[derive(Clone, Copy, Default)]
struct Found {
	times: usize,
	nearest: usize,
}

/// Where each place, given by its position in a text `old_len` long, is in `document`; `None` when its words are gone or can't be told from others like them.
#[must_use]
pub fn find(places: &[(DocPos, &Anchor)], old_len: DocLen, document: &Document) -> Vec<Option<Landing>> {
	let letters: String = document.buffer.content.chars().filter(|c| !c.is_whitespace()).collect();
	let mut needles = Vec::new();
	let mut owners = Vec::new();
	for (index, (position, anchor)) in places.iter().enumerate() {
		let expected = scale(position.get(), old_len.get(), letters.len());
		for (nth, (needle, at)) in anchor.needles().into_iter().enumerate() {
			if !needle.is_empty() {
				needles.push(needle);
				owners.push((index, nth == 0, at, expected));
			}
		}
	}
	let searcher = match AhoCorasick::new(&needles) {
		Ok(searcher) => searcher,
		Err(error) => {
			tracing::warn!(%error, places = places.len(), "could not look for saved places in the changed text");
			return vec![None; places.len()];
		}
	};
	let mut found = vec![Found::default(); needles.len()];
	for hit in searcher.find_overlapping_iter(&letters) {
		let id = hit.pattern().as_usize();
		let (_, _, at, expected) = owners[id];
		let place = hit.start() + at;
		let found = &mut found[id];
		if found.times == 0 || place.abs_diff(expected) < found.nearest.abs_diff(expected) {
			found.nearest = place;
		}
		found.times += 1;
	}
	// Words on one side alone can be the last copy left of a passage the text had twice, so far from where they were they aren't trusted.
	let reach = letters.len() / 10 + 2000;
	let mut bytes = vec![None; places.len()];
	for (&(index, whole, _, expected), found) in owners.iter().zip(&found) {
		// Both sides found more than once is a passage the text repeats, and the nearest is the likeliest.
		let trusted =
			if whole { found.times > 0 } else { found.times == 1 && found.nearest.abs_diff(expected) <= reach };
		if bytes[index].is_none() && trusted {
			bytes[index] = Some(found.nearest);
		}
	}
	landings(&bytes, &document.buffer)
}

/// As [`find`], with an estimate for a place whose words are gone.
#[must_use]
pub fn find_or_estimate(places: &[(DocPos, &Anchor)], old_len: DocLen, document: &Document) -> Vec<Landing> {
	find(places, old_len, document)
		.into_iter()
		.zip(places)
		.map(|(found, (position, anchor))| {
			found.unwrap_or_else(|| Landing::on(anchor.estimate(*position, old_len, document)))
		})
		.collect()
}

/// Turns bytes into the text without its spaces back into positions, in one pass over the text.
fn landings(bytes: &[Option<usize>], buffer: &DocumentBuffer) -> Vec<Option<Landing>> {
	let mut wanted: Vec<(usize, usize)> =
		bytes.iter().enumerate().filter_map(|(index, byte)| Some(((*byte)?, index))).collect();
	wanted.sort_unstable();
	let mut landings = vec![None; bytes.len()];
	let mut wanted = wanted.into_iter().peekable();
	let mut letter_bytes = 0;
	let mut end = DocPos::ZERO;
	for (index, c) in buffer.content.chars().enumerate() {
		if c.is_whitespace() {
			continue;
		}
		while let Some((_, place)) = wanted.next_if(|&(byte, _)| byte <= letter_bytes) {
			landings[place] = Some(Landing { start: DocPos::from_raw(index), end });
		}
		if wanted.peek().is_none() {
			return landings;
		}
		letter_bytes += c.len_utf8();
		end = DocPos::from_raw(index + 1);
	}
	for (_, place) in wanted {
		landings[place] = Some(Landing { start: buffer.end(), end });
	}
	landings
}

#[cfg(test)]
mod tests;
