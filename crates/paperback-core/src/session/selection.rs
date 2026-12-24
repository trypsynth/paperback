use icu_properties::{CodePointMapData, props::GeneralCategory};

use super::DocumentSession;
use crate::document::{DocLen, DocPos, DocumentBuffer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SelectionUnit {
	Word,
	Sentence,
	Line,
	Paragraph,
	Page,
	Document,
}

impl SelectionUnit {
	pub const ALL: [Self; 6] = [Self::Word, Self::Sentence, Self::Line, Self::Paragraph, Self::Page, Self::Document];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionStep {
	pub unit: SelectionUnit,
	pub start: DocPos,
	pub end: DocPos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementalSelection {
	/// Where the caret sat when incremental selection began.
	pub origin: DocPos,
	/// Selection that existed before the first expand, restored when reducing past the first step.
	pub initial_range: (DocPos, DocPos),
	pub steps: Vec<SelectionStep>,
	pub from_cursor: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpandOutcome {
	Selected(SelectionStep),
	AlreadyDocument,
	Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReduceOutcome {
	Selected(SelectionStep),
	Cleared { start: DocPos, end: DocPos },
	NoSelection,
}

/// Optional visual line bounds from the reading control so word-wrapped lines are selectable on platforms that report them.
pub type LineBoundsFn<'a> = &'a dyn Fn(DocPos) -> Option<(DocPos, DocPos)>;

impl IncrementalSelection {
	pub const fn new(origin: DocPos, initial_range: (DocPos, DocPos), from_cursor: bool) -> Self {
		let (start, end) = ordered(initial_range.0, initial_range.1);
		Self { origin, initial_range: (start, end), steps: Vec::new(), from_cursor }
	}

	pub fn current_step(&self) -> Option<SelectionStep> {
		self.steps.last().copied()
	}

	pub fn current_range(&self) -> (DocPos, DocPos) {
		self.current_step().map_or(self.initial_range, |step| (step.start, step.end))
	}

	pub fn expand(&mut self, session: &DocumentSession, visual_line: Option<LineBoundsFn<'_>>) -> ExpandOutcome {
		let doc_len = session.document_len();
		if doc_len.is_zero() {
			return ExpandOutcome::Empty;
		}
		let current = self.current_range();
		if self.steps.is_empty()
			&& (self.from_cursor || current.0 == current.1)
			&& session.line_text_at(self.origin).trim().is_empty()
		{
			return ExpandOutcome::Empty;
		}
		let start_index = self
			.current_step()
			.and_then(|step| SelectionUnit::ALL.iter().position(|&u| u == step.unit))
			.map_or(0, |index| index + 1);
		for &unit in &SelectionUnit::ALL[start_index..] {
			let candidate = if self.from_cursor {
				session.selection_bounds_at(self.origin, unit, visual_line)
			} else {
				session.selection_bounds_covering(current.0, current.1, unit, visual_line)
			};
			let Some((start, end)) = candidate else {
				continue;
			};
			if start >= end {
				continue;
			}
			let differs = if self.from_cursor {
				(start, end) != current
			} else {
				start <= current.0 && end >= current.1 && (start, end) != current
			};
			if differs {
				let step = SelectionStep { unit, start, end };
				self.steps.push(step);
				return ExpandOutcome::Selected(step);
			}
		}
		if self.steps.is_empty() && !session.covers_entire_document(current.0, current.1) {
			ExpandOutcome::Empty
		} else {
			ExpandOutcome::AlreadyDocument
		}
	}

	pub fn reduce(&mut self) -> ReduceOutcome {
		if self.steps.pop().is_none() {
			return ReduceOutcome::NoSelection;
		}
		self.current_step().map_or(
			ReduceOutcome::Cleared { start: self.initial_range.0, end: self.initial_range.1 },
			ReduceOutcome::Selected,
		)
	}
}

impl DocumentSession {
	/// Exclusive-end range for the given unit containing `position`. Returns `None` when the unit does not exist in this document (for example, `Page` with no page markers).
	#[must_use]
	pub fn selection_bounds_at(
		&self,
		position: DocPos,
		unit: SelectionUnit,
		visual_line: Option<LineBoundsFn<'_>>,
	) -> Option<(DocPos, DocPos)> {
		let buf = &self.handle.document().buffer;
		if buf.is_empty() {
			return None;
		}
		let pos = position.min(buf.end());
		match unit {
			SelectionUnit::Word => Some(word_bounds_at(buf, pos)),
			SelectionUnit::Sentence => Some(sentence_bounds_at(buf, pos)),
			SelectionUnit::Line => visual_line.and_then(|lookup| lookup(pos).or_else(|| self.line_bounds_at(pos))),
			SelectionUnit::Paragraph => self.line_bounds_at(pos),
			SelectionUnit::Page => self.page_bounds_at(pos),
			SelectionUnit::Document => Some((DocPos::ZERO, buf.end())),
		}
	}

	/// Exclusive-end range covering every unit of the given kind that intersects `start..end`.
	#[must_use]
	pub fn selection_bounds_covering(
		&self,
		start: DocPos,
		end: DocPos,
		unit: SelectionUnit,
		visual_line: Option<LineBoundsFn<'_>>,
	) -> Option<(DocPos, DocPos)> {
		let buf = &self.handle.document().buffer;
		if buf.is_empty() {
			return None;
		}
		let (from, to) = ordered(start.min(buf.end()), end.min(buf.end()));
		if from == to {
			return self.selection_bounds_at(from, unit, visual_line);
		}
		let last = last_pos_in_range(buf, from, to);
		let first = first_non_whitespace_in_range(buf, from, to).unwrap_or(from);
		let last_content = last_non_whitespace_in_range(buf, from, to).unwrap_or(last);
		let (head_anchor, tail_anchor) = match unit {
			SelectionUnit::Word | SelectionUnit::Sentence => (first, last_content),
			SelectionUnit::Line | SelectionUnit::Paragraph | SelectionUnit::Page | SelectionUnit::Document => {
				(from, last)
			}
		};
		let head = self.selection_bounds_at(head_anchor, unit, visual_line)?;
		let tail = self.selection_bounds_at(tail_anchor, unit, visual_line)?;
		let merged = (head.0.min(tail.0).min(from), head.1.max(tail.1).max(to));
		Some(merged)
	}

	#[must_use]
	pub fn page_bounds_at(&self, position: DocPos) -> Option<(DocPos, DocPos)> {
		let buf = &self.handle.document().buffer;
		if buf.is_empty() || self.page_count() == 0 {
			return None;
		}
		let offsets = self.page_offsets();
		let pos = position.min(buf.end());
		let (raw_start, raw_end) = if pos < offsets[0] {
			(DocPos::ZERO, offsets[0])
		} else {
			let idx = offsets.partition_point(|&offset| offset <= pos).saturating_sub(1);
			let start = offsets[idx];
			let end = offsets.get(idx + 1).copied().unwrap_or_else(|| buf.end());
			(start, end)
		};
		Some(trim_trailing_newlines(buf, raw_start, raw_end))
	}

	#[must_use]
	pub fn covers_entire_document(&self, start: DocPos, end: DocPos) -> bool {
		let buf = &self.handle.document().buffer;
		if buf.is_empty() {
			return false;
		}
		let (from, to) = ordered(start.min(buf.end()), end.min(buf.end()));
		let trimmed = trim_trailing_newlines(buf, DocPos::ZERO, buf.end());
		from == DocPos::ZERO && to >= trimmed.1 && to > from
	}

	#[must_use]
	pub fn whole_pages_covered(&self, start: DocPos, end: DocPos) -> usize {
		let buf = &self.handle.document().buffer;
		let (from, to) = ordered(start.min(buf.end()), end.min(buf.end()));
		if from >= to {
			return 0;
		}
		let last = last_pos_in_range(buf, from, to);
		let (Some(first_page), Some(last_page)) = (self.page_bounds_at(from), self.page_bounds_at(last)) else {
			return 0;
		};
		if from != first_page.0 || to < last_page.1 {
			return 0;
		}
		let offsets = self.page_offsets();
		let page_index = |pos: DocPos| offsets.partition_point(|&offset| offset <= pos);
		page_index(last) - page_index(from) + 1
	}
}

const fn ordered(a: DocPos, b: DocPos) -> (DocPos, DocPos) {
	if a.get() <= b.get() { (a, b) } else { (b, a) }
}

fn last_pos_in_range(buf: &DocumentBuffer, start: DocPos, end: DocPos) -> DocPos {
	if end <= start { start } else { (end - DocLen::ONE).min(buf.end()) }
}

fn first_non_whitespace_in_range(buf: &DocumentBuffer, start: DocPos, end: DocPos) -> Option<DocPos> {
	let text = buf.text(start..end);
	let offset = text.chars().position(|c| !c.is_whitespace())?;
	Some(start + DocLen::from_raw(offset))
}

fn last_non_whitespace_in_range(buf: &DocumentBuffer, start: DocPos, end: DocPos) -> Option<DocPos> {
	let text = buf.text(start..end);
	let mut last = None;
	for (idx, c) in text.chars().enumerate() {
		if !c.is_whitespace() {
			last = Some(idx);
		}
	}
	last.map(|offset| start + DocLen::from_raw(offset))
}

fn trim_trailing_newlines(buf: &DocumentBuffer, start: DocPos, end: DocPos) -> (DocPos, DocPos) {
	let text = buf.text(start..end);
	let trimmed = text.trim_end_matches(['\r', '\n']);
	let new_end = start + DocLen::of(trimmed);
	(start, new_end.max(start))
}

fn is_word_char(c: char) -> bool {
	c.is_alphanumeric() || c == '_'
}

fn is_word_extender(c: char) -> bool {
	matches!(c, '\u{200C}' | '\u{200D}')
		|| matches!(
			CodePointMapData::<GeneralCategory>::new().get(c),
			GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark | GeneralCategory::EnclosingMark
		)
}

fn extends_word(chars: &[char], idx: usize) -> bool {
	chars[..=idx].iter().rev().find(|&&c| !is_word_extender(c)).is_some_and(|&c| is_word_char(c))
}

const fn is_apostrophe(c: char) -> bool {
	matches!(c, '\'' | '\u{2019}')
}

fn line_slice(buf: &DocumentBuffer, pos: DocPos) -> (DocPos, String) {
	let newlines = buf.newline_positions();
	let idx = newlines.partition_point(|&p| p < pos);
	let start = if idx == 0 { DocPos::ZERO } else { newlines[idx - 1] + DocLen::ONE };
	let end = newlines.get(idx).copied().unwrap_or_else(|| buf.end());
	(start, buf.text(start..end).to_string())
}

fn is_part_of_word(chars: &[char], idx: usize) -> bool {
	if extends_word(chars, idx) {
		return true;
	}
	is_apostrophe(chars[idx])
		&& idx > 0
		&& idx + 1 < chars.len()
		&& extends_word(chars, idx - 1)
		&& is_word_char(chars[idx + 1])
}

fn word_bounds_at(buf: &DocumentBuffer, pos: DocPos) -> (DocPos, DocPos) {
	let (line_start, line_text) = line_slice(buf, pos);
	let chars: Vec<char> = line_text.chars().collect();
	if chars.is_empty() {
		return (pos, pos);
	}
	let rel = (pos - line_start).get().min(chars.len());
	let anchor = if rel < chars.len() && is_part_of_word(&chars, rel) {
		Some((rel, true))
	} else if rel > 0 && is_part_of_word(&chars, rel - 1) {
		Some((rel - 1, true))
	} else if rel < chars.len() && !chars[rel].is_whitespace() {
		Some((rel, false))
	} else if rel > 0 && !chars[rel - 1].is_whitespace() {
		Some((rel - 1, false))
	} else {
		None
	};
	let Some((idx, is_word)) = anchor else {
		return (pos, pos);
	};
	let matches = |i: usize| {
		if is_word { is_part_of_word(&chars, i) } else { !chars[i].is_whitespace() && !is_part_of_word(&chars, i) }
	};
	let mut start = idx;
	while start > 0 && matches(start - 1) {
		start -= 1;
	}
	let mut end = idx + 1;
	while end < chars.len() && matches(end) {
		end += 1;
	}
	(line_start + DocLen::from_raw(start), line_start + DocLen::from_raw(end))
}

const fn is_unspaced_sentence_end(c: char) -> bool {
	matches!(c, '\u{3002}' | '\u{FF01}' | '\u{FF1F}' | '\u{0964}' | '\u{0965}' | '\u{06D4}')
}

const fn is_sentence_terminator(c: char) -> bool {
	matches!(c, '.' | '!' | '?' | '\u{061F}') || is_unspaced_sentence_end(c)
}

const fn is_closing_quote_or_bracket(c: char) -> bool {
	matches!(
		c,
		'"' | '\''
			| '\u{201D}'
			| '\u{2019}'
			| ')'
			| ']'
			| '}'
			| '\u{00BB}'
			| '\u{300D}'
			| '\u{300F}'
			| '\u{3011}'
			| '\u{FF09}'
			| '\u{FF3D}'
	)
}

fn is_abbreviation_before_dot(chars: &[char], dot_idx: usize) -> bool {
	const ABBREVIATIONS: &[&str] = &["mr", "mrs", "ms", "dr", "prof", "st", "vs", "fig", "vol", "ch", "pp", "ed"];
	const MAY_END_SENTENCE: &[&str] = &["etc", "inc", "ltd", "co", "sr", "jr"];
	let mut start = dot_idx;
	while start > 0 && chars[start - 1].is_alphabetic() {
		start -= 1;
	}
	let len = dot_idx - start;
	if len == 0 {
		return false;
	}
	let following = chars[dot_idx + 1..].iter().copied().find(|c| c.is_alphanumeric());
	let before_capital = following.is_some_and(char::is_uppercase);
	if len == 1 && chars[start].is_ascii_uppercase() {
		let after_lowercase_word = chars[..start]
			.iter()
			.rposition(|c| !c.is_whitespace())
			.is_some_and(|last| last + 1 < start && chars[last].is_lowercase());
		return !(chars[start] == 'I' && after_lowercase_word && before_capital);
	}
	let word: String = chars[start..dot_idx].iter().map(char::to_ascii_lowercase).collect();
	if ABBREVIATIONS.contains(&word.as_str()) {
		return true;
	}
	if word == "no" {
		return following.is_some_and(char::is_numeric);
	}
	if MAY_END_SENTENCE.contains(&word.as_str()) {
		let next_word: String = chars[dot_idx + 1..]
			.iter()
			.skip_while(|c| !c.is_alphanumeric())
			.take_while(|c| c.is_alphanumeric())
			.map(char::to_ascii_lowercase)
			.collect();
		return !before_capital || MAY_END_SENTENCE.contains(&next_word.as_str());
	}
	start >= 2 && chars[start - 1] == '.' && len == 1 && chars[start - 2].is_ascii_alphabetic()
}

/// Returns the exclusive end index of the sentence terminator (including trailing closing quotes/brackets) if `idx` ends a sentence.
fn sentence_end_after(chars: &[char], idx: usize) -> Option<usize> {
	let c = chars[idx];
	if !is_sentence_terminator(c) {
		return None;
	}
	if is_unspaced_sentence_end(c) {
		let mut end = idx + 1;
		while end < chars.len() && (is_closing_quote_or_bracket(chars[end]) || is_sentence_terminator(chars[end])) {
			end += 1;
		}
		return Some(end);
	}
	if idx + 1 < chars.len() && is_sentence_terminator(chars[idx + 1]) {
		return None;
	}
	let is_ellipsis = c == '.' && idx > 0 && chars[idx - 1] == '.';
	if c == '.' && !is_ellipsis {
		let digit_before = idx > 0 && chars[idx - 1].is_ascii_digit();
		let digit_after = idx + 1 < chars.len() && chars[idx + 1].is_ascii_digit();
		if digit_before && digit_after {
			return None;
		}
		if is_abbreviation_before_dot(chars, idx) {
			return None;
		}
	}
	let mut end = idx + 1;
	while end < chars.len() && is_closing_quote_or_bracket(chars[end]) {
		end += 1;
	}
	if end < chars.len() && !chars[end].is_whitespace() {
		return None;
	}
	if is_ellipsis
		&& let Some(next_char) = chars[end..].iter().copied().find(|ch| !ch.is_whitespace())
		&& next_char.is_lowercase()
	{
		return None;
	}
	Some(end)
}

fn sentence_spans(chars: &[char]) -> Vec<(usize, usize)> {
	let mut spans = Vec::new();
	let mut start = 0;
	let mut i = 0;
	while i < chars.len() {
		if let Some(raw_end) = sentence_end_after(chars, i) {
			push_trimmed_span(&mut spans, chars, start, raw_end);
			start = raw_end;
			i = raw_end;
		} else {
			i += 1;
		}
	}
	push_trimmed_span(&mut spans, chars, start, chars.len());
	spans
}

fn push_trimmed_span(spans: &mut Vec<(usize, usize)>, chars: &[char], mut start: usize, mut end: usize) {
	while start < end && chars[start].is_whitespace() {
		start += 1;
	}
	while end > start && chars[end - 1].is_whitespace() {
		end -= 1;
	}
	if start < end {
		spans.push((start, end));
	}
}

fn sentence_bounds_at(buf: &DocumentBuffer, pos: DocPos) -> (DocPos, DocPos) {
	let (line_start, line_text) = line_slice(buf, pos);
	let chars: Vec<char> = line_text.chars().collect();
	let spans = sentence_spans(&chars);
	if spans.is_empty() {
		return (pos, pos);
	}
	let rel = (pos - line_start).get().min(chars.len());
	let chosen = spans
		.iter()
		.copied()
		.find(|&(s, e)| rel >= s && rel < e)
		.or_else(|| spans.iter().copied().find(|&(s, _)| s > rel))
		.unwrap_or_else(|| spans[spans.len() - 1]);
	(line_start + DocLen::from_raw(chosen.0), line_start + DocLen::from_raw(chosen.1))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{
		document::{Document, DocumentBuffer, DocumentHandle, Marker, MarkerType, ParseSettings, ParserFlags},
		session::Display,
	};

	fn session_with(content: &str, markers: &[Marker]) -> DocumentSession {
		let mut buffer = DocumentBuffer::with_content(content.to_string());
		for marker in markers {
			buffer.add_marker(marker.clone());
		}
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		DocumentSession {
			handle: DocumentHandle::new(doc),
			file_path: "book.epub".to_string(),
			history: Vec::new(),
			history_index: 0,
			parser_flags: ParserFlags::empty(),
			parse_settings: ParseSettings::default(),
			password: String::new(),
			display: Display::default(),
		}
	}

	fn slice(session: &DocumentSession, range: (DocPos, DocPos)) -> String {
		session.text_range(range.0, range.1)
	}

	#[test]
	fn word_bounds_handles_contractions_punctuation_and_edges() {
		let session = session_with("Don't stop, Dr. Smith! Hello\u{1F600} world", &[]);
		let word =
			|at: usize| slice(&session, session.selection_bounds_at(at.into(), SelectionUnit::Word, None).unwrap());
		assert_eq!(word(0), "Don't");
		assert_eq!(word(3), "Don't");
		assert_eq!(word(5), "Don't");
		assert_eq!(word(6), "stop");
		assert_eq!(word(10), "stop");
		assert_eq!(word(session.document_len().get()), "world");
	}

	#[test]
	fn sentence_bounds_respects_abbreviations_decimals_ellipses_and_quotes() {
		let text = "Dr. Smith paid $3.14! \"Wait... really?\" Yes, Mr. Jones did.";
		let session = session_with(text, &[]);
		let sent = |needle: &str| {
			let pos = DocLen::of(&text[..text.find(needle).unwrap()]).as_pos();
			slice(&session, session.selection_bounds_at(pos, SelectionUnit::Sentence, None).unwrap())
		};
		assert_eq!(sent("Smith"), "Dr. Smith paid $3.14!");
		assert_eq!(sent("3.14"), "Dr. Smith paid $3.14!");
		assert_eq!(sent("Wait"), "\"Wait... really?\"");
		assert_eq!(sent("Jones"), "Yes, Mr. Jones did.");
	}

	#[test]
	fn sentence_bounds_handles_cjk_punctuation() {
		let text = "这是第一句。这是第二句！第三句？";
		let session = session_with(text, &[]);
		let sent = |needle: &str| {
			let pos = DocLen::of(&text[..text.find(needle).unwrap()]).as_pos();
			slice(&session, session.selection_bounds_at(pos, SelectionUnit::Sentence, None).unwrap())
		};
		assert_eq!(sent("第一"), "这是第一句。");
		assert_eq!(sent("第二"), "这是第二句！");
		assert_eq!(sent("第三"), "第三句？");
	}

	#[test]
	fn sentence_bounds_stops_at_newline() {
		let text = "Chapter One\nFirst sentence. Second sentence.";
		let session = session_with(text, &[]);
		let first = session.selection_bounds_at(0.into(), SelectionUnit::Sentence, None).unwrap();
		assert_eq!(slice(&session, first), "Chapter One");
		let second = session.selection_bounds_at(12.into(), SelectionUnit::Sentence, None).unwrap();
		assert_eq!(slice(&session, second), "First sentence.");
	}

	#[test]
	fn page_bounds_skips_when_no_pages_and_handles_multiple_pages() {
		let plain = session_with("Hello world.", &[]);
		assert_eq!(plain.page_bounds_at(0.into()), None);
		let text = "Cover\nPage one text.\nPage two text.";
		let markers = [
			Marker::new(MarkerType::PageBreak, DocLen::of("Cover\n").as_pos()),
			Marker::new(MarkerType::PageBreak, DocLen::of("Cover\nPage one text.\n").as_pos()),
		];
		let paged = session_with(text, &markers);
		assert_eq!(slice(&paged, paged.page_bounds_at(0.into()).unwrap()), "Cover");
		let p1 = paged.page_bounds_at(DocLen::of("Cover\nPage").as_pos()).unwrap();
		assert_eq!(slice(&paged, p1), "Page one text.");
		assert_eq!(paged.whole_pages_covered(p1.0, p1.1), 1);
		assert_eq!(paged.whole_pages_covered(p1.0, p1.1 + DocLen::ONE), 1);
		assert_eq!(paged.whole_pages_covered(p1.0, p1.1 - DocLen::ONE), 0);
		let p2 = paged.page_bounds_at(DocLen::of("Cover\nPage one text.\nPage").as_pos()).unwrap();
		assert_eq!(slice(&paged, p2), "Page two text.");
		assert_eq!(paged.whole_pages_covered(p1.0, p2.1), 2);
		assert_eq!(paged.whole_pages_covered(p1.0, p2.1 - DocLen::ONE), 0);
		assert_eq!(plain.whole_pages_covered(0.into(), 5.into()), 0);
	}

	#[test]
	fn expand_and_reduce_walk_all_levels_and_restore_previous_boundaries() {
		let text = "First sentence. Second sentence.\nNext paragraph.\nPage two.";
		let p2 = DocLen::of("First sentence. Second sentence.\nNext paragraph.\n").as_pos();
		let markers = [Marker::new(MarkerType::PageBreak, DocPos::ZERO), Marker::new(MarkerType::PageBreak, p2)];
		let session = session_with(text, &markers);
		let mut state = IncrementalSelection::new(1.into(), (1.into(), 1.into()), false);
		let step = |s: ExpandOutcome| match s {
			ExpandOutcome::Selected(step) => step,
			other => panic!("expected Selected, got {other:?}"),
		};
		let word = step(state.expand(&session, None));
		assert_eq!(word.unit, SelectionUnit::Word);
		assert_eq!(slice(&session, (word.start, word.end)), "First");
		let sentence = step(state.expand(&session, None));
		assert_eq!(sentence.unit, SelectionUnit::Sentence);
		assert_eq!(slice(&session, (sentence.start, sentence.end)), "First sentence.");
		let line = step(state.expand(&session, None));
		assert_eq!(line.unit, SelectionUnit::Paragraph);
		assert_eq!(slice(&session, (line.start, line.end)), "First sentence. Second sentence.");
		let page = step(state.expand(&session, None));
		assert_eq!(page.unit, SelectionUnit::Page);
		assert_eq!(slice(&session, (page.start, page.end)), "First sentence. Second sentence.\nNext paragraph.");
		let doc = step(state.expand(&session, None));
		assert_eq!(doc.unit, SelectionUnit::Document);
		assert_eq!(slice(&session, (doc.start, doc.end)), text);
		assert_eq!(state.expand(&session, None), ExpandOutcome::AlreadyDocument);
		assert_eq!(state.reduce(), ReduceOutcome::Selected(page));
		assert_eq!(state.reduce(), ReduceOutcome::Selected(line));
		assert_eq!(state.reduce(), ReduceOutcome::Selected(sentence));
		assert_eq!(state.reduce(), ReduceOutcome::Selected(word));
		assert_eq!(state.reduce(), ReduceOutcome::Cleared { start: 1.into(), end: 1.into() });
		assert_eq!(state.reduce(), ReduceOutcome::NoSelection);
	}

	#[test]
	fn word_bounds_keep_combining_marks_and_joiners() {
		let word = |text: &str, at: usize| {
			let session = session_with(text, &[]);
			slice(&session, session.selection_bounds_at(at.into(), SelectionUnit::Word, None).unwrap())
		};
		for at in 0..6 {
			assert_eq!(word("नमस्ते दुनिया", at), "नमस्ते");
		}
		assert_eq!(word("cafe\u{301}s open", 0), "cafe\u{301}s");
		assert_eq!(word("cafe\u{301}'s open", 7), "cafe\u{301}'s");
		assert_eq!(word("می\u{200C}خواهم رفت", 0), "می\u{200C}خواهم");
		assert_eq!(word("a \u{1F469}\u{200D}\u{1F4BB} b", 2), "\u{1F469}\u{200D}\u{1F4BB}");
	}

	#[test]
	fn sentences_end_after_ambiguous_abbreviations_only_before_a_new_sentence() {
		let first = |text: &str| {
			let session = session_with(text, &[]);
			slice(&session, session.selection_bounds_at(0.into(), SelectionUnit::Sentence, None).unwrap())
		};
		assert_eq!(first("She said no. Then he left."), "She said no.");
		assert_eq!(first("See no. 5 for more. Thanks."), "See no. 5 for more.");
		assert_eq!(first("So did I. We went home."), "So did I.");
		assert_eq!(first("Ask J. Smith now. Go."), "Ask J. Smith now.");
		assert_eq!(first("Read J. I. Packer now. Go."), "Read J. I. Packer now.");
		assert_eq!(first("Pens, etc. are here. Go."), "Pens, etc. are here.");
		assert_eq!(first("Bring pens, etc. They help."), "Bring pens, etc.");
		assert_eq!(first("Acme Co. Ltd. is big. Go."), "Acme Co. Ltd. is big.");
	}

	#[test]
	fn sentences_end_at_danda_and_arabic_script_marks() {
		let first = |text: &str| {
			let session = session_with(text, &[]);
			slice(&session, session.selection_bounds_at(0.into(), SelectionUnit::Sentence, None).unwrap())
		};
		assert_eq!(first("यह पहला है। यह दूसरा है।"), "यह पहला है।");
		assert_eq!(first("یہ پہلا ہے۔ یہ دوسرا ہے۔"), "یہ پہلا ہے۔");
		assert_eq!(first("كيف حالك؟ أنا بخير."), "كيف حالك؟");
		assert_eq!(first("真的？！好。"), "真的？！");
	}

	#[test]
	fn expanding_on_a_blank_line_selects_nothing() {
		let session = session_with("One.\n\n  \nTwo.", &[Marker::new(MarkerType::PageBreak, DocPos::ZERO)]);
		for from_cursor in [false, true] {
			for at in [5, 6, 7] {
				let mut state = IncrementalSelection::new(at.into(), (at.into(), at.into()), from_cursor);
				assert_eq!(state.expand(&session, None), ExpandOutcome::Empty);
			}
		}
	}

	#[test]
	fn expanding_a_fully_selected_document_says_so() {
		let session = session_with("One.\nTwo.", &[]);
		let mut state = IncrementalSelection::new(0.into(), (0.into(), session.document_len().as_pos()), false);
		assert_eq!(state.expand(&session, None), ExpandOutcome::AlreadyDocument);
	}

	#[test]
	fn a_paragraph_across_a_page_break_expands_to_both_pages() {
		let text = "Intro.\nSplit para graph.\nEnd.\nLast page.";
		let at = |needle: &str| DocPos::from_raw(text.find(needle).unwrap());
		let markers = [DocPos::ZERO, at("graph"), at("Last")].map(|pos| Marker::new(MarkerType::PageBreak, pos));
		let session = session_with(text, &markers);
		let mut state = IncrementalSelection::new(at("para"), (at("para"), at("para")), false);
		let step = loop {
			match state.expand(&session, None) {
				ExpandOutcome::Selected(step) if step.unit == SelectionUnit::Page => break step,
				ExpandOutcome::Selected(_) => {}
				other => panic!("expected a page, got {other:?}"),
			}
		};
		assert_eq!(slice(&session, (step.start, step.end)), "Intro.\nSplit para graph.\nEnd.");
		assert_eq!(session.whole_pages_covered(step.start, step.end), 2);
	}

	#[test]
	fn expand_existing_selection_vs_from_original_cursor() {
		let text = "Hello world. Next sentence.";
		let session = session_with(text, &[]);
		let mut keep_existing = IncrementalSelection::new(8.into(), (3.into(), 8.into()), false);
		let ExpandOutcome::Selected(existing_step) = keep_existing.expand(&session, None) else {
			panic!("expected selection");
		};
		assert_eq!(slice(&session, (existing_step.start, existing_step.end)), "Hello world");
		let mut from_cursor = IncrementalSelection::new(8.into(), (3.into(), 8.into()), true);
		let ExpandOutcome::Selected(cursor_step) = from_cursor.expand(&session, None) else {
			panic!("expected selection");
		};
		assert_eq!(slice(&session, (cursor_step.start, cursor_step.end)), "world");
		assert_eq!(from_cursor.reduce(), ReduceOutcome::Cleared { start: 3.into(), end: 8.into() });
	}

	#[test]
	fn visual_line_distinguishes_line_from_paragraph_and_respects_mode() {
		let text = "One two three four five six seven.";
		let session = session_with(text, &[]);
		let visual_line = |pos: DocPos| {
			if pos < 14.into() { Some((0.into(), 14.into())) } else { Some((14.into(), DocLen::of(text).as_pos())) }
		};
		let mut expand_existing = IncrementalSelection::new(1.into(), (1.into(), 1.into()), false);
		assert_eq!(
			expand_existing.expand(&session, Some(&visual_line)),
			ExpandOutcome::Selected(SelectionStep { unit: SelectionUnit::Word, start: 0.into(), end: 3.into() })
		);
		let ExpandOutcome::Selected(sent) = expand_existing.expand(&session, Some(&visual_line)) else {
			panic!("expected sentence");
		};
		assert_eq!(sent.unit, SelectionUnit::Sentence);
		assert_eq!(slice(&session, (sent.start, sent.end)), text);
		assert_eq!(expand_existing.expand(&session, Some(&visual_line)), ExpandOutcome::AlreadyDocument);
		let mut from_cursor = IncrementalSelection::new(1.into(), (1.into(), 1.into()), true);
		let _ = from_cursor.expand(&session, Some(&visual_line));
		let _ = from_cursor.expand(&session, Some(&visual_line));
		let ExpandOutcome::Selected(line) = from_cursor.expand(&session, Some(&visual_line)) else {
			panic!("expected visual line from cursor");
		};
		assert_eq!(line.unit, SelectionUnit::Line);
		assert_eq!(slice(&session, (line.start, line.end)), "One two three ");
	}
}
