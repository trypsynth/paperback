use std::ops::Range;

use super::{
	DocumentSession, ReadingAheadFfi, ReadingStepFfi, SearchOptionsFfi, SegmentDirectionFfi, SegmentTypeFfi,
	StepUnitFfi, TextSegmentFfi,
};
use crate::{
	document::{ContentBytePos, DocLen, DocPos, MarkerType, TocItem},
	speech::{SpeechParagraph, spoken_formulas},
};

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl DocumentSession {
	/// One press of the mobile reading bar's previous or next, or the segment under `position` for `Current`.
	#[must_use]
	pub fn reading_step(&self, position: DocPos, unit: StepUnitFfi, direction: SegmentDirectionFfi) -> ReadingStepFfi {
		let landed = match unit {
			StepUnitFfi::Segment { segment_type } => {
				let segment = self.get_text_segment(position, segment_type, direction);
				segment.found.then_some((segment.start_pos, segment.text))
			}
			StepUnitFfi::Find { query, options } => self.find_step(position, &query, options, direction),
		};
		let Some((landed_at, text)) = landed else { return ReadingStepFfi::not_found(position) };
		// A previous that lands where it started, at the top of the book, is no move; reading it again would sound like one.
		if landed_at == position && !matches!(direction, SegmentDirectionFfi::Current) {
			return ReadingStepFfi::not_found(position);
		}
		let text = if text.trim().is_empty() { self.section_title_at(landed_at) } else { text };
		ReadingStepFfi { found: true, position: landed_at, text }
	}

	/// `text`, which a step to `position` gave, as a voice of `voice_language` should say it: with its formulas in words, whatever they are shown as. An empty language is the app's.
	#[must_use]
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
	pub fn spoken_text(&self, position: DocPos, text: String, voice_language: String) -> String {
		let buffer = &self.handle.document().buffer;
		// A match found inside a paragraph is read with all of the paragraph, so the text may start before the position.
		let paragraph = self.get_text_segment(position, SegmentTypeFfi::Paragraph, SegmentDirectionFfi::Current);
		let start = [position, paragraph.start_pos].into_iter().find_map(|from| {
			let from = buffer.byte_at(from);
			let rest = buffer.slice(from..);
			let trimmed = rest.trim_start();
			trimmed.starts_with(&text).then(|| from + (rest.len() - trimmed.len()))
		});
		let Some(start) = start else { return text };
		spoken_formulas(&text, &self.formulas_in(start..start + text.len()), &voice_language).0
	}

	/// What continuous reading speaks around `position`, for the speech engine to prepare ahead, as [`Self::spoken_text`] gives it; always by paragraph, since a heading or link step's text is only the marker's title.
	#[must_use]
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
	pub fn reading_ahead(&self, position: DocPos, voice_language: String) -> ReadingAheadFfi {
		let paragraph = |at, direction| {
			let segment = self.get_text_segment(at, SegmentTypeFfi::Paragraph, direction);
			(segment.found && !segment.text.trim().is_empty()).then_some(segment)
		};
		let spoken = |segment: Option<TextSegmentFfi>| {
			segment.map(|s| self.spoken_text(s.start_pos, s.text, voice_language.clone())).unwrap_or_default()
		};
		let next = paragraph(position, SegmentDirectionFfi::Next);
		let after_next = next.as_ref().and_then(|next| paragraph(next.start_pos, SegmentDirectionFfi::Next));
		let previous =
			paragraph(position, SegmentDirectionFfi::Previous).filter(|previous| previous.start_pos != position);
		ReadingAheadFfi { next: spoken(next), after_next: spoken(after_next), previous: spoken(previous) }
	}

	/// The title of the table of contents entry `position` is in: the latest one starting at or before it, and of entries sharing a start the deepest, as it names the most.
	#[must_use]
	pub fn section_title_at(&self, position: DocPos) -> String {
		fn walk<'a>(items: &'a [TocItem], position: DocPos, best: &mut Option<&'a TocItem>) {
			for item in items {
				if item.offset <= position && best.is_none_or(|b| item.offset >= b.offset) {
					*best = Some(item);
				}
				walk(&item.children, position, best);
			}
		}
		let mut best = None;
		walk(&self.handle.document().toc_items, position, &mut best);
		best.map(|item| item.name.clone()).unwrap_or_default()
	}
}

impl DocumentSession {
	/// The paragraph to read aloud at `position`, or the next or previous one, passing over blank paragraphs in the same direction (forward for `Current`).
	pub(crate) fn speech_paragraph(&self, position: DocPos, direction: SegmentDirectionFfi) -> Option<SpeechParagraph> {
		let onward = if matches!(direction, SegmentDirectionFfi::Previous) {
			SegmentDirectionFfi::Previous
		} else {
			SegmentDirectionFfi::Next
		};
		let mut segment = self.get_text_segment(position, SegmentTypeFfi::Paragraph, direction);
		while segment.found && segment.text.trim().is_empty() {
			let next = self.get_text_segment(segment.start_pos, SegmentTypeFfi::Paragraph, onward);
			if next.start_pos == segment.start_pos {
				return None;
			}
			segment = next;
		}
		if !segment.found {
			return None;
		}
		// The text is trimmed, so a word's place in it is counted from past the paragraph's leading whitespace.
		let buffer = &self.handle.document().buffer;
		let raw = buffer.slice(buffer.byte_at(segment.start_pos)..buffer.byte_at(segment.end_pos));
		let leading = &raw[..raw.len() - raw.trim_start().len()];
		let text_start = segment.start_pos + DocLen::of(leading);
		let from = buffer.byte_at(text_start);
		let formulas = self.formulas_in(from..from + segment.text.len());
		Some(SpeechParagraph { start: segment.start_pos, text_start, text: segment.text, formulas })
	}

	/// The formulas wholly within `range`, in order, as the bytes each takes up counted from its start, and its `MathML`.
	fn formulas_in(&self, range: Range<ContentBytePos>) -> Vec<(Range<usize>, String)> {
		let buffer = &self.handle.document().buffer;
		let (start, end) = (buffer.pos_at_byte(range.start), buffer.pos_at_byte(range.end));
		let byte = |position| buffer.byte_at(position).get() - range.start.get();
		let mut formulas: Vec<(Range<usize>, String)> = buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::Formula && marker.length > DocLen::ZERO)
			.map(|marker| (marker.position, marker.position + marker.length, marker))
			.filter(|(from, to, _)| *from >= start && *to <= end)
			.map(|(from, to, marker)| (byte(from)..byte(to), marker.reference.clone()))
			.collect();
		formulas.sort_by_key(|(range, _)| range.start);
		formulas.dedup_by(|(next, _), (kept, _)| next.start < kept.end);
		formulas
	}

	/// Lands on the match itself rather than its paragraph's start, so the next search starts past it.
	fn find_step(
		&self,
		position: DocPos,
		query: &str,
		options: SearchOptionsFfi,
		direction: SegmentDirectionFfi,
	) -> Option<(DocPos, String)> {
		let (start, forward) = match direction {
			SegmentDirectionFfi::Current => (position, true),
			// A forward search counts a match at its start position, which would find the current match again.
			SegmentDirectionFfi::Next => (position + DocLen::ONE, true),
			SegmentDirectionFfi::Previous => (position, false),
		};
		let found = self.search_ffi(query.to_string(), start, SearchOptionsFfi { forward, ..options });
		if !found.found {
			return None;
		}
		let paragraph = self.get_text_segment(found.position, SegmentTypeFfi::Paragraph, SegmentDirectionFfi::Current);
		Some((found.position, paragraph.text))
	}
}

impl ReadingStepFfi {
	const fn not_found(position: DocPos) -> Self {
		Self { found: false, position, text: String::new() }
	}
}
