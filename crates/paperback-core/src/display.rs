//! The display step of #1425. Settings that change only how a document is shown, such as hiding its images, make the shown text from the parsed text without parsing the file again, and a [`DisplayMap`] converts positions between the two. Saved positions stay in the parsed text, so no display setting moves a bookmark, a note or the last position.

use std::{collections::HashSet, ops::Range};

use crate::document::{DocLen, DocPos, Document, Edit, MarkerType};

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisplaySettings {
	/// Pictures and figures leave the text with their descriptions, so reading and G don't stop at them (#1357). Scanned and comic pages keep theirs, since there the picture is the page and OCR reads it.
	pub hide_images: bool,
}

/// One stretch of the parsed text that the shown text has differently: `parsed_start..parsed_end` is shown as `shown_len` characters from `shown_start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
	parsed_start: DocPos,
	parsed_end: DocPos,
	shown_start: DocPos,
	shown_len: DocLen,
}

impl Span {
	fn shown_end(&self) -> DocPos {
		self.shown_start + self.shown_len
	}
}

/// Converts positions between a document's parsed text and the text shown for it. Empty when they are the same text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayMap {
	spans: Vec<Span>,
}

impl DisplayMap {
	#[must_use]
	pub fn is_identity(&self) -> bool {
		self.spans.is_empty()
	}

	/// A position inside a stretch the shown text leaves out, such as a hidden picture, is shown where the text after it starts.
	#[must_use]
	pub fn to_shown(&self, parsed: DocPos) -> DocPos {
		let after = self.spans.partition_point(|span| span.parsed_end <= parsed);
		if let Some(span) = self.spans.get(after)
			&& span.parsed_start <= parsed
		{
			return span.shown_start + (parsed - span.parsed_start).min(span.shown_len);
		}
		after.checked_sub(1).map_or(parsed, |before| {
			let span = &self.spans[before];
			span.shown_end() + (parsed - span.parsed_end)
		})
	}

	/// Where stretches are left out back to back, the shown position between them is the parsed text after the last, which is the text the reader is on.
	#[must_use]
	pub fn to_parsed(&self, shown: DocPos) -> DocPos {
		let after = self.spans.partition_point(|span| span.shown_end() <= shown);
		if let Some(span) = self.spans.get(after)
			&& span.shown_start <= shown
		{
			return span.parsed_start + (shown - span.shown_start).min(span.parsed_end - span.parsed_start);
		}
		after.checked_sub(1).map_or(shown, |before| {
			let span = &self.spans[before];
			span.parsed_end + (shown - span.shown_end())
		})
	}

	/// Like [`Self::to_parsed`], except that where stretches were left out it is the parsed text before them, so an edit starting there takes them in too.
	#[must_use]
	pub fn to_parsed_start(&self, shown: DocPos) -> DocPos {
		let at = self.spans.partition_point(|span| span.shown_end() < shown);
		match self.spans.get(at) {
			Some(span) if span.shown_start <= shown => {
				span.parsed_start + (shown - span.shown_start).min(span.parsed_end - span.parsed_start)
			}
			_ => self.to_parsed(shown),
		}
	}

	/// `edits` are sorted and don't overlap, in the parsed text's positions.
	fn of_edits(edits: &[Edit]) -> Self {
		let mut spans = Vec::with_capacity(edits.len());
		let mut delta = 0i64;
		for edit in edits {
			let shown_start = shifted(edit.start, delta);
			let shown_len = DocLen::of(&edit.text);
			spans.push(Span { parsed_start: edit.start, parsed_end: edit.end, shown_start, shown_len });
			delta += i64::try_from(shown_len.get()).unwrap_or(i64::MAX)
				- i64::try_from((edit.end - edit.start).get()).unwrap_or(i64::MAX);
		}
		Self { spans }
	}
}

fn shifted(position: DocPos, delta: i64) -> DocPos {
	let distance = usize::try_from(delta.unsigned_abs()).unwrap_or(usize::MAX);
	if delta < 0 {
		DocPos::from_raw(position.get().saturating_sub(distance))
	} else {
		DocPos::from_raw(position.get().saturating_add(distance))
	}
}

/// The shown text for `parsed` under `settings`, with the map between the two; `None` when the settings leave the document as it is.
#[must_use]
pub fn build(parsed: &Document, settings: DisplaySettings) -> Option<(Document, DisplayMap)> {
	if !settings.hide_images {
		return None;
	}
	let pages: HashSet<DocPos> = parsed
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::ImageOnlyPage)
		.map(|marker| marker.position)
		.collect();
	let is_hidden = |mtype: MarkerType, position: DocPos| {
		matches!(mtype, MarkerType::Image | MarkerType::Figure) && !pages.contains(&position)
	};
	if !parsed.buffer.markers.iter().any(|marker| is_hidden(marker.mtype, marker.position)) {
		return None;
	}
	let edits = picture_edits(parsed, &is_hidden);
	let mut shown = parsed.clone();
	shown.buffer.markers.retain(|marker| {
		let end = marker.position + marker.length;
		let consumed = edits.iter().any(|edit| {
			marker.position >= edit.start
				&& end <= edit.end
				&& (marker.length > DocLen::ZERO || marker.position > edit.start)
		});
		!is_hidden(marker.mtype, marker.position) && !consumed
	});
	let map = DisplayMap::of_edits(&edits);
	shown.replace_ranges(edits);
	Some((shown, map))
}

/// Each run of hidden pictures, with the line break of a line they have to themselves (and a blank line, where one each side would leave two), or one of the spaces either side of them in a sentence, so no blank line or double space is left.
fn picture_edits(parsed: &Document, is_hidden: &impl Fn(MarkerType, DocPos) -> bool) -> Vec<Edit> {
	let buffer = &parsed.buffer;
	let end_of_text = buffer.end();
	let char_at = |position: DocPos| {
		(position < end_of_text).then(|| buffer.text(position..position + DocLen::ONE).chars().next()).flatten()
	};
	let before =
		|position: DocPos, back: usize| position.get().checked_sub(back).and_then(|raw| char_at(DocPos::from_raw(raw)));
	let mut pictures: Vec<(DocPos, DocPos)> = buffer
		.markers
		.iter()
		.filter(|marker| is_hidden(marker.mtype, marker.position) && marker.length > DocLen::ZERO)
		.map(|marker| (marker.position, (marker.position + marker.length).min(end_of_text)))
		.collect();
	pictures.sort_unstable();
	// Pictures with only spaces between them, as a row of badges has, are one run, so the run is seen to have its line to itself.
	let mut ranges = merge(pictures, |gap| buffer.text(gap).chars().all(|c| c == ' ' || c == '\t'));
	for (start, end) in &mut ranges {
		let (previous, next) = (before(*start, 1), char_at(*end));
		let line_start = previous.is_none_or(|c| c == '\n');
		if line_start && next == Some('\n') {
			let blank_before = previous.is_none() || before(*start, 2).is_none_or(|c| c == '\n');
			*end += if blank_before && char_at(*end + DocLen::ONE) == Some('\n') {
				DocLen::from_raw(2)
			} else {
				DocLen::ONE
			};
		} else if (line_start && next.is_none() && previous.is_some())
			|| (previous == Some(' ')
				&& next.is_none_or(|c| c.is_whitespace() || matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']')))
		{
			// The line break or space before it goes instead, where nothing after it could take one.
			*start -= DocLen::ONE;
		}
	}
	let mut runs = merge(ranges, |gap| gap.start == gap.end);
	// Picture lines one after another are one run only now, so the blank line after them is checked again.
	for (start, end) in &mut runs {
		let blank_before = before(*start, 1).is_none_or(|c| c == '\n') && before(*start, 2).is_none_or(|c| c == '\n');
		if blank_before && before(*end, 1) == Some('\n') && char_at(*end) == Some('\n') {
			*end += DocLen::ONE;
		}
	}
	runs.into_iter().map(|(start, end)| Edit { start, end, text: String::new() }).collect()
}

/// Sorted ranges, with overlapping ones made one, and neighbors too where `joins` accepts what lies between them.
fn merge(ranges: Vec<(DocPos, DocPos)>, joins: impl Fn(Range<DocPos>) -> bool) -> Vec<(DocPos, DocPos)> {
	let mut merged: Vec<(DocPos, DocPos)> = Vec::with_capacity(ranges.len());
	for (start, end) in ranges {
		match merged.last_mut() {
			Some(last) if start <= last.1 || joins(last.1..start) => last.1 = last.1.max(end),
			_ => merged.push((start, end)),
		}
	}
	merged
}

#[cfg(test)]
mod tests;
