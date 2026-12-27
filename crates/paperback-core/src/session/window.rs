use std::{collections::BTreeMap, ops::Range};

use super::{DocumentSession, LineMarker};
use crate::{
	document::{ContentBytePos, DocLen, DocPos, DocumentBuffer, MarkerType, is_heading_marker, merge_ranges},
	parser::{is_external_url, util::toc::marker_type_to_heading_level},
};

pub const WINDOW_LEN: DocLen = DocLen::from_raw(500_000);

/// Shared by the reader and the web view: when they decided separately, a document in between was whole in one and sliced in the other, and the web view dropped text and links past its slice.
pub const WHOLE_DOCUMENT_LEN: DocLen = DocLen::from_raw(WINDOW_LEN.get() + WINDOW_LEN.get() / 2);

#[derive(Debug, Clone)]
pub struct WindowSlice {
	/// After paragraph snapping, so it may differ from the start that was asked for.
	pub start: DocPos,
	pub end: DocPos,
	pub text: String,
	/// Positions are in `text` (`start` is the document position of 0), not in the document.
	pub markers: Vec<LineMarker>,
	/// Sorted and non-overlapping; positions are in `text`.
	pub paragraphs: Vec<ParagraphFormat>,
	/// Sorted by position; positions are in `text`.
	pub pictures: Vec<PicturePlace>,
}

/// A picture the reader can draw, above the paragraph its placeholder text is in. The text stays as it is, so a screen reader reads
/// the placeholder and no position in the book moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PicturePlace {
	/// The placeholder, such as "[Image: a cat]".
	pub start: DocPos,
	pub end: DocPos,
	/// Where the text that is not drawn ends: the placeholder, and when it starts a paragraph with more text after it, the spaces
	/// that only parted the two, which drawn would indent the paragraph's first line.
	pub hidden_end: DocPos,
	/// The description inside the placeholder, when it has one.
	pub caption: Option<(DocPos, DocPos)>,
	/// The paragraph the placeholder is in, up to but not including its line break.
	pub paragraph_start: DocPos,
	pub paragraph_end: DocPos,
	/// For [`DocumentSession::picture_bytes`].
	pub source: String,
}

impl PicturePlace {
	/// A placeholder with no other text on its line, whose description can be shown as a caption under the picture.
	#[must_use]
	pub fn is_own_paragraph(&self) -> bool {
		self.start == self.paragraph_start && self.end == self.paragraph_end
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParagraphFormat {
	pub start: DocPos,
	pub end: DocPos,
	pub heading_level: Option<u8>,
	pub list_item: bool,
}

impl DocumentSession {
	#[must_use]
	pub const fn document_len(&self) -> DocLen {
		self.handle.document().buffer.len()
	}

	/// Not snapped to paragraphs like [`Self::get_window`], since the caller is naming two caret positions.
	#[must_use]
	pub fn text_range(&self, start: DocPos, end: DocPos) -> String {
		self.handle.document().buffer.text(start..end).to_string()
	}

	/// A caret sits at the start of the character a screen reader is speaking, so an exclusive end at the caret would drop it.
	#[must_use]
	pub fn pos_after_char_at(&self, position: DocPos) -> DocPos {
		let buf = &self.handle.document().buffer;
		(position.min(buf.end()) + DocLen::ONE).min(buf.end())
	}

	#[must_use]
	pub fn get_window(&self, raw_start: DocPos, raw_end: DocPos) -> WindowSlice {
		let buf = &self.handle.document().buffer;
		let raw_start = raw_start.min(buf.end());
		let raw_end = raw_end.min(buf.end()).max(raw_start);
		let byte_start = snap_start_to_paragraph_boundary(buf, buf.byte_at(raw_start));
		let byte_end = snap_end_to_paragraph_boundary(buf, buf.byte_at(raw_end));
		let start = buf.pos_at_byte(byte_start);
		let end = buf.pos_at_byte(byte_end);
		let text = buf.slice(byte_start..byte_end).to_string();
		let markers = buf
			.markers
			.iter()
			.filter_map(|m| {
				let length = match m.mtype {
					MarkerType::Bold | MarkerType::Italic | MarkerType::Underline => m.length,
					MarkerType::Link if !m.reference.is_empty() => m.link_len(),
					_ => return None,
				};
				let marker_start = m.position;
				let marker_end = m.position + length;
				if marker_end <= start || marker_start >= end {
					return None;
				}
				let clipped_start = marker_start.max(start);
				let clipped_end = marker_end.min(end);
				(clipped_end > clipped_start).then(|| LineMarker {
					mtype: m.mtype,
					position: (clipped_start - start).as_pos(),
					text: String::new(),
					reference: String::new(),
					level: 0,
					length: clipped_end - clipped_start,
				})
			})
			.collect();
		WindowSlice {
			start,
			end,
			text,
			markers,
			paragraphs: paragraph_formats(buf, start, end),
			pictures: self.pictures_in(start, end),
		}
	}

	/// The stretches of text between `start` and `end` that are links with a target, in order. Links that touch or overlap are one stretch.
	#[must_use]
	pub fn links_in(&self, start: DocPos, end: DocPos) -> Vec<Range<DocPos>> {
		let markers = self.handle.document().buffer.markers.iter();
		let links: Vec<Range<DocPos>> = markers
			.filter(|marker| marker.mtype == MarkerType::Link && !marker.reference.is_empty())
			.map(|marker| marker.position.max(start)..marker.position + marker.link_len())
			.collect();
		merge_ranges(&links, end)
	}

	fn pictures_in(&self, start: DocPos, end: DocPos) -> Vec<PicturePlace> {
		let buf = &self.handle.document().buffer;
		let mut pictures: Vec<PicturePlace> = buf
			.markers
			.iter()
			.filter(|m| matches!(m.mtype, MarkerType::Image | MarkerType::Figure))
			.filter(|m| !m.length.is_zero() && m.position >= start && m.position + m.length <= end)
			.filter(|m| !m.reference.is_empty() && !is_external_url(&m.reference))
			.filter_map(|m| {
				let marker_end = m.position + m.length;
				let (paragraph_start, paragraph_end) = self.line_bounds_at(m.position)?;
				// The description ends the placeholder, just before its closing bracket.
				let hidden_end = if m.position == paragraph_start && marker_end < paragraph_end {
					let after = buf.text(marker_end..paragraph_end);
					let spaces = &after[..after.len() - after.trim_start_matches([' ', '\u{a0}']).len()];
					marker_end + DocLen::of(spaces)
				} else {
					marker_end
				};
				let caption = (!m.text.is_empty()
					&& buf.text(m.position..marker_end).ends_with(&format!("{}]", m.text)))
				.then(|| {
					let caption_end = marker_end - DocLen::ONE;
					let caption_start = caption_end - DocLen::of(&m.text);
					((caption_start - start).as_pos(), (caption_end - start).as_pos())
				});
				Some(PicturePlace {
					start: (m.position - start).as_pos(),
					end: (marker_end - start).as_pos(),
					hidden_end: (hidden_end.min(end) - start).as_pos(),
					caption,
					paragraph_start: (paragraph_start.max(start) - start).as_pos(),
					paragraph_end: (paragraph_end.min(end) - start).as_pos(),
					source: m.reference.clone(),
				})
			})
			.collect();
		pictures.sort_by_key(|p| p.start);
		// A figure and the picture inside it can both name the same placeholder; one drawing is enough.
		pictures.dedup_by(|later, earlier| later.start < earlier.end);
		pictures
	}
}

/// Both bounds must sit on paragraph boundaries. A heading marks its whole paragraph because headings resolved from a table of contents can point partway into a line.
fn paragraph_formats(buf: &DocumentBuffer, start: DocPos, end: DocPos) -> Vec<ParagraphFormat> {
	let mut by_paragraph: BTreeMap<ContentBytePos, (ContentBytePos, Option<u8>, bool)> = BTreeMap::new();
	for marker in &buf.markers {
		let (length, heading_level, list_item) = match marker.mtype {
			MarkerType::List => (marker.length, None, true),
			MarkerType::ListItem => (DocLen::ONE, None, true),
			mtype if is_heading_marker(mtype) => {
				(DocLen::ONE, u8::try_from(marker_type_to_heading_level(mtype)).ok(), false)
			}
			_ => continue,
		};
		let span_start = marker.position.max(start);
		let span_end = (marker.position + length).min(end);
		if span_start >= span_end {
			continue;
		}
		let span_end = buf.byte_at(span_end);
		let mut paragraph_start = snap_start_to_paragraph_boundary(buf, buf.byte_at(span_start));
		loop {
			let paragraph_end = snap_end_to_paragraph_boundary(buf, paragraph_start);
			let (_, level, item) = by_paragraph.entry(paragraph_start).or_insert((paragraph_end, None, false));
			*level = level.or(heading_level);
			*item |= list_item;
			if paragraph_end >= span_end {
				break;
			}
			paragraph_start = paragraph_end;
		}
	}
	let local = |byte| (buf.pos_at_byte(byte) - start).as_pos();
	let mut runs: Vec<ParagraphFormat> = Vec::new();
	for (paragraph_start, (paragraph_end, heading_level, list_item)) in by_paragraph {
		let (run_start, run_end) = (local(paragraph_start), local(paragraph_end));
		match runs.last_mut() {
			Some(last)
				if last.end == run_start && last.heading_level == heading_level && last.list_item == list_item =>
			{
				last.end = run_end;
			}
			_ => runs.push(ParagraphFormat { start: run_start, end: run_end, heading_level, list_item }),
		}
	}
	runs
}

pub(super) fn snap_start_to_paragraph_boundary(buffer: &DocumentBuffer, byte_idx: ContentBytePos) -> ContentBytePos {
	buffer.slice(..byte_idx).rfind('\n').map_or(ContentBytePos::ZERO, |i| ContentBytePos::from_raw(i + 1))
}

pub(super) fn snap_end_to_paragraph_boundary(buffer: &DocumentBuffer, byte_idx: ContentBytePos) -> ContentBytePos {
	buffer.slice(byte_idx..).find('\n').map_or_else(|| buffer.content_end(), |i| byte_idx + i + 1)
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
		for m in markers {
			buffer.add_marker(m.clone());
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

	#[test]
	fn get_window_full_range_round_trips_whole_document() {
		let session = session_with("first paragraph\nsecond paragraph\nthird paragraph", &[]);
		let len = session.document_len().as_pos();
		let slice = session.get_window(0.into(), len);
		assert_eq!(slice.start, 0);
		assert_eq!(slice.end, len);
		assert_eq!(slice.text, "first paragraph\nsecond paragraph\nthird paragraph");
	}

	#[test]
	fn get_window_snaps_edges_outward_to_paragraph_boundaries() {
		let content = "first paragraph\nsecond paragraph\nthird paragraph";
		let session = session_with(content, &[]);
		let mid_second_start = DocPos::from(content.find("second").unwrap() + 3);
		let mid_second_end = DocPos::from(content.find("second paragraph").unwrap() + 10);
		let slice = session.get_window(mid_second_start, mid_second_end);
		assert_eq!(slice.text, "second paragraph\n");
	}

	#[test]
	fn get_window_clamps_out_of_range_bounds() {
		let session = session_with("hello world", &[]);
		let len = session.document_len().as_pos();
		let slice = session.get_window(0.into(), 100_000.into());
		assert_eq!(slice.start, 0);
		assert_eq!(slice.end, len);
		assert_eq!(slice.text, "hello world");
	}

	#[test]
	fn get_window_clips_and_rebases_markers_straddling_the_window() {
		let content = "alpha\nbeta gamma\ndelta";
		let marker_start = 3;
		let marker_len = 9;
		assert_eq!(&content[marker_start..marker_start + marker_len], "ha\nbeta g");
		let markers = [Marker::new(MarkerType::Bold, marker_start.into()).with_length(marker_len.into())];
		let session = session_with(content, &markers);
		let raw_start = DocPos::from(content.find("beta").unwrap());
		let slice = session.get_window(raw_start, raw_start + 2.into());
		assert_eq!(slice.text, "beta gamma\n");
		assert_eq!(slice.markers.len(), 1);
		let m = &slice.markers[0];
		let clipped = &slice.text[m.position.get()..(m.position + m.length).get()];
		assert_eq!(clipped, "beta g");
	}

	#[test]
	fn get_window_excludes_markers_entirely_outside_the_window() {
		let content = "alpha\nbeta gamma\ndelta";
		let markers = [Marker::new(MarkerType::Italic, 0.into()).with_length(5.into())];
		let session = session_with(content, &markers);
		let raw_start = DocPos::from(content.find("delta").unwrap());
		let slice = session.get_window(raw_start, raw_start + 2.into());
		assert_eq!(slice.text, "delta");
		assert!(slice.markers.is_empty());
	}

	#[test]
	fn get_window_filters_to_bold_italic_underline_only() {
		let content = "some heading text";
		let markers = [
			Marker::new(MarkerType::Heading1, 0.into()).with_length(4.into()),
			Marker::new(MarkerType::Bold, 0.into()).with_length(4.into()),
		];
		let session = session_with(content, &markers);
		let slice = session.get_window(0.into(), session.document_len().as_pos());
		assert_eq!(slice.markers.len(), 1);
		assert_eq!(slice.markers[0].mtype, MarkerType::Bold);
	}

	fn link(position: usize, text: &str, reference: &str) -> Marker {
		Marker::new(MarkerType::Link, position.into()).with_text(text.to_string()).with_reference(reference.to_string())
	}

	fn link_texts(slice: &WindowSlice) -> Vec<&str> {
		slice
			.markers
			.iter()
			.filter(|m| m.mtype == MarkerType::Link)
			.map(|m| &slice.text[m.position.get()..(m.position + m.length).get()])
			.collect()
	}

	#[test]
	fn get_window_includes_links_spanning_their_text() {
		let session = session_with("Intro link Body", &[link(6, "link", "#target")]);
		let slice = session.get_window(0.into(), session.document_len().as_pos());
		assert_eq!(slice.markers.len(), 1);
		assert_eq!(link_texts(&slice), ["link"]);
	}

	#[test]
	fn get_window_clips_a_link_at_the_window_edge() {
		let content = "one two\nthree four";
		let session = session_with(content, &[link(4, "two\nthree", "https://example.com/")]);
		let raw_start = DocPos::from(content.find("four").unwrap());
		let slice = session.get_window(raw_start, raw_start + 2.into());
		assert_eq!(slice.text, "three four");
		assert_eq!(link_texts(&slice), ["three"]);
	}

	#[test]
	fn get_window_leaves_out_links_without_a_target() {
		let session = session_with("Intro link Body", &[link(6, "link", "")]);
		let slice = session.get_window(0.into(), session.document_len().as_pos());
		assert!(slice.markers.is_empty());
	}

	fn links_between(links: &[Marker], start: usize, end: usize) -> Vec<(usize, usize)> {
		let session = session_with("one two three four five", links);
		session.links_in(start.into(), end.into()).iter().map(|link| (link.start.get(), link.end.get())).collect()
	}

	#[test]
	fn links_in_clips_links_and_leaves_out_those_elsewhere_or_without_a_target() {
		let links = [link(0, "one", "#a"), link(4, "two", ""), link(8, "three", "#b"), link(19, "five", "#c")];
		assert_eq!(links_between(&links, 0, 23), [(0, 3), (8, 13), (19, 23)]);
		assert_eq!(links_between(&links, 2, 10), [(2, 3), (8, 10)]);
		assert_eq!(links_between(&links, 3, 8), []);
	}

	#[test]
	fn links_in_joins_links_that_touch_or_overlap() {
		let links = [link(0, "one ", "#a"), link(4, "two three", "#b"), link(8, "three", "#c"), link(14, "four", "#d")];
		assert_eq!(links_between(&links, 0, 23), [(0, 13), (14, 18)]);
	}

	fn paragraph(start: usize, end: usize, heading_level: Option<u8>, list_item: bool) -> ParagraphFormat {
		ParagraphFormat { start: start.into(), end: end.into(), heading_level, list_item }
	}

	fn whole_window_paragraphs(content: &str, markers: &[Marker]) -> Vec<ParagraphFormat> {
		let session = session_with(content, markers);
		session.get_window(0.into(), session.document_len().as_pos()).paragraphs
	}

	#[test]
	fn heading_marks_its_whole_paragraph_with_its_level() {
		let content = "intro\nTitle\nbody\n";
		let markers = [Marker::new(MarkerType::Heading2, 6.into())];
		assert_eq!(whole_window_paragraphs(content, &markers), vec![paragraph(6, 12, Some(2), false)]);
	}

	// Headings found through the table of contents sit wherever their anchor was, which can be partway into a line.
	#[test]
	fn heading_marker_mid_line_marks_the_containing_paragraph() {
		let content = "intro\nsome Title here\nbody";
		let markers = [Marker::new(MarkerType::Heading1, content.find("Title").unwrap().into())];
		assert_eq!(whole_window_paragraphs(content, &markers), vec![paragraph(6, 22, Some(1), false)]);
	}

	#[test]
	fn list_span_marks_every_paragraph_it_covers_as_one_run() {
		// The "b" line continues the first item: it is in the list without a bullet of its own.
		let content = "before\n• a\nb\n• c\nafter\n";
		let markers = [Marker::new(MarkerType::List, 7.into()).with_length(10.into())];
		assert_eq!(whole_window_paragraphs(content, &markers), vec![paragraph(7, 17, None, true)]);
	}

	// Tagged PDF lists carry no length, so their items are all there is to go on.
	#[test]
	fn list_item_without_a_list_span_marks_its_paragraph() {
		let content = "x\n• item\ny";
		let markers = [Marker::new(MarkerType::ListItem, 2.into())];
		assert_eq!(whole_window_paragraphs(content, &markers), vec![paragraph(2, 9, None, true)]);
	}

	#[test]
	fn heading_inside_a_list_carries_both() {
		let content = "• a\nHead\n• b\n";
		let markers = [
			Marker::new(MarkerType::List, 0.into()).with_length(13.into()),
			Marker::new(MarkerType::Heading3, 4.into()),
		];
		assert_eq!(
			whole_window_paragraphs(content, &markers),
			vec![paragraph(0, 4, None, true), paragraph(4, 9, Some(3), true), paragraph(9, 13, None, true)]
		);
	}

	#[test]
	fn paragraph_formats_outside_the_window_are_dropped_and_straddling_lists_are_clipped() {
		let content = "Head\n• a\n• b\n• c\ntail\n";
		let markers = [
			Marker::new(MarkerType::Heading1, 0.into()),
			Marker::new(MarkerType::List, 5.into()).with_length(12.into()),
		];
		let session = session_with(content, &markers);
		// Positions, not bytes: each bullet is one position but three bytes.
		let slice = session.get_window(9.into(), 10.into());
		assert_eq!(slice.text, "• b\n");
		assert_eq!(slice.paragraphs, vec![paragraph(0, 4, None, true)]);
	}

	#[test]
	fn paragraph_formats_are_window_local() {
		let content = "aaa\nbbb\nHead\nccc";
		let markers = [Marker::new(MarkerType::Heading6, 8.into())];
		let session = session_with(content, &markers);
		let slice = session.get_window(4.into(), session.document_len().as_pos());
		assert_eq!(slice.text, "bbb\nHead\nccc");
		assert_eq!(slice.paragraphs, vec![paragraph(4, 9, Some(6), false)]);
	}

	#[test]
	fn paragraph_positions_count_an_astral_character_as_one() {
		let content = "a\u{1F600}b\nHead\n";
		let markers = [Marker::new(MarkerType::Heading1, 4.into())];
		assert_eq!(whole_window_paragraphs(content, &markers), vec![paragraph(4, 9, Some(1), false)]);
	}
	// The UI extends a window by requesting from the loaded window's end and appending, so an end must already be a boundary or every extension repeats or drops a paragraph.
	#[test]
	fn a_windows_end_is_a_boundary_that_the_next_window_starts_exactly_on() {
		let content = "alpha paragraph
beta paragraph
gamma paragraph
delta paragraph
epsilon";
		let session = session_with(content, &[]);
		let len = session.document_len().as_pos();
		let first = session.get_window(0.into(), 20.into());
		assert!(first.end > 0.into() && first.end < len, "need a window that stops short of the end");
		let second = session.get_window(first.end, len);
		assert_eq!(second.start, first.end, "the next window must begin where the last one ended");
		assert_eq!(
			format!("{}{}", first.text, second.text),
			session.get_window(0.into(), len).text,
			"appending the two must reconstruct the document exactly"
		);
	}

	#[test]
	fn repeated_extensions_reconstruct_the_document() {
		let mut content = String::new();
		for i in 0..50 {
			use std::fmt::Write as _;
			let _ = writeln!(content, "paragraph number {i} with some words in it");
		}
		let session = session_with(&content, &[]);
		let len = session.document_len().as_pos();
		let mut assembled = String::new();
		let mut cursor = DocPos::ZERO;
		while cursor < len {
			let slice = session.get_window(cursor, cursor + 30.into());
			assert_eq!(slice.start, cursor, "extension must abut the previous window");
			assert!(slice.end > cursor, "extension must make progress");
			assembled.push_str(&slice.text);
			cursor = slice.end;
		}
		assert_eq!(assembled, content);
	}

	#[test]
	fn text_range_round_trips_the_whole_document() {
		let content = "first paragraph\nsecond paragraph\nthird paragraph";
		let session = session_with(content, &[]);
		assert_eq!(session.text_range(0.into(), session.document_len().as_pos()), content);
	}

	#[test]
	fn text_range_extracts_an_interior_range_without_snapping() {
		let content = "first paragraph\nsecond paragraph\nthird paragraph";
		let session = session_with(content, &[]);
		let start = DocPos::from(content.find("second").unwrap() + 3);
		let end = DocPos::from(content.find("second paragraph").unwrap() + 10);
		assert_eq!(session.text_range(start, end), "ond par");
		assert_eq!(session.get_window(start, end).text, "second paragraph\n");
	}

	#[test]
	fn text_range_clamps_and_handles_empty_or_reversed_ranges() {
		let session = session_with("hello world", &[]);
		let len = session.document_len().as_pos();
		assert_eq!(session.text_range(0.into(), 100_000.into()), "hello world");
		assert_eq!(session.text_range(0.into(), len), "hello world");
		assert_eq!(session.text_range(3.into(), 3.into()), "");
		assert_eq!(session.text_range(7.into(), 2.into()), "");
		assert_eq!(session.text_range(len + 5.into(), len + 9.into()), "");
	}

	#[test]
	fn pos_after_char_at_covers_the_character_the_caret_is_on() {
		let session = session_with("hello world", &[]);
		let end = |pos| session.pos_after_char_at(pos);
		assert_eq!(session.text_range(0.into(), end(0.into())), "h");
		assert_eq!(session.text_range(0.into(), end(6.into())), "hello w");
		assert_eq!(end(session.document_len().as_pos()), session.document_len().as_pos());
		assert_eq!(end(10_000.into()), session.document_len().as_pos());
	}

	#[test]
	fn pos_after_char_at_spans_an_astral_character() {
		let session = session_with("a\u{1F600}bc", &[]);
		let end = |pos| session.pos_after_char_at(pos);
		assert_eq!(session.text_range(0.into(), end(0.into())), "a");
		assert_eq!(session.text_range(1.into(), end(1.into())), "\u{1F600}");
		assert_eq!(session.text_range(2.into(), end(2.into())), "b");
		assert_eq!(session.text_range(0.into(), end(3.into())), "a\u{1F600}bc");
	}

	#[test]
	fn text_range_agrees_with_the_buffer_on_astral_characters() {
		let session = session_with("a\u{1F600}bc", &[]);
		assert_eq!(session.document_len(), 4);
		assert_eq!(session.text_range(0.into(), 4.into()), "a\u{1F600}bc");
		assert_eq!(session.text_range(1.into(), 2.into()), "\u{1F600}");
		assert_eq!(session.text_range(2.into(), 4.into()), "bc");
	}
}
