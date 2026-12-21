use std::ops::Range;

use super::{
	DocumentSession, ReadingAheadFfi, ReadingStepFfi, SearchOptionsFfi, SegmentDirectionFfi, SegmentTypeFfi,
	StepUnitFfi,
};
use crate::{
	document::{DocLen, DocPos, MarkerType, TocItem},
	speech::SpeechParagraph,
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

	/// What continuous reading speaks around `position`, for the speech engine to prepare ahead; always by paragraph, since a heading or link step's text is only the marker's title.
	#[must_use]
	pub fn reading_ahead(&self, position: DocPos) -> ReadingAheadFfi {
		let paragraph = |at, direction| {
			let segment = self.get_text_segment(at, SegmentTypeFfi::Paragraph, direction);
			(segment.found && !segment.text.trim().is_empty()).then_some(segment)
		};
		let next = paragraph(position, SegmentDirectionFfi::Next);
		let after_next = next.as_ref().and_then(|next| paragraph(next.start_pos, SegmentDirectionFfi::Next));
		let previous =
			paragraph(position, SegmentDirectionFfi::Previous).filter(|previous| previous.start_pos != position);
		ReadingAheadFfi {
			next: next.map(|s| s.text).unwrap_or_default(),
			after_next: after_next.map(|s| s.text).unwrap_or_default(),
			previous: previous.map(|s| s.text).unwrap_or_default(),
		}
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
		let (from, to) = (buffer.byte_at(text_start).get(), buffer.byte_at(text_start).get() + segment.text.len());
		let mut formulas: Vec<(Range<usize>, String)> = buffer
			.markers
			.iter()
			.filter(|marker| {
				marker.mtype == MarkerType::Formula
					&& marker.length > DocLen::ZERO
					&& marker.position >= text_start
					&& marker.position < segment.end_pos
			})
			.map(|marker| {
				let end = buffer.byte_at(marker.position + marker.length).get();
				(buffer.byte_at(marker.position).get()..end, marker.reference.clone())
			})
			.filter(|(range, _)| range.end <= to)
			.map(|(range, mathml)| (range.start - from..range.end - from, mathml))
			.collect();
		formulas.sort_by_key(|(range, _)| range.start);
		formulas.dedup_by(|(next, _), (kept, _)| next.start < kept.end);
		Some(SpeechParagraph { start: segment.start_pos, text_start, text: segment.text, formulas })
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
