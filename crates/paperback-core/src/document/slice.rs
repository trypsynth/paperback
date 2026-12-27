use std::{collections::HashSet, ops::Range};

use super::{
	Document, DocumentBuffer, Marker, MarkerType, TocItem, is_heading_marker,
	position::{DocLen, DocPos},
};
use crate::{export::link_span_end, parser::convert::block_spans::LINE_BREAK};

struct Span {
	start: DocPos,
	end: DocPos,
	/// Where `start` landed in the extracted content.
	offset: DocPos,
}

impl Document {
	/// Copies `ranges` into a new document, merging overlapping or touching spans and rebasing markers, table of contents entries and link targets; returns `None` when nothing in `ranges` overlaps the text.
	#[must_use]
	pub fn extract_ranges(&self, ranges: &[Range<DocPos>]) -> Option<Self> {
		let merged = merge_ranges(ranges, self.buffer.end());
		if merged.is_empty() {
			return None;
		}
		let mut content = String::new();
		let mut spans = Vec::with_capacity(merged.len());
		for range in merged {
			// Adjacent spans were merged above, so every remaining boundary is a gap that needs a break.
			if !spans.is_empty() {
				content.push('\n');
			}
			let offset = DocLen::of(&content).as_pos();
			content.push_str(self.buffer.text(range.clone()));
			spans.push(Span { start: range.start, end: range.end, offset });
		}
		// A position exactly on a boundary belongs to the span it heads, except at the very end of the document.
		let rebase = |position: DocPos| -> Option<DocPos> {
			spans
				.iter()
				.find(|span| position >= span.start && position < span.end)
				.or_else(|| spans.last().filter(|span| position == span.end && position == self.buffer.end()))
				.map(|span| span.offset + (position - span.start))
		};
		let mut buffer = DocumentBuffer::with_content(content);
		for marker in self.slice_markers(&spans) {
			buffer.add_marker(marker);
		}
		let mut out = Self::new().with_title(self.title.clone()).with_author(self.author.clone());
		out.toc_items = self.toc_items.iter().filter_map(|item| rebase_toc(item, &rebase)).collect();
		let dropped_fragments: HashSet<&str> = self
			.id_positions
			.iter()
			.filter(|(_, position)| rebase(**position).is_none())
			.filter_map(|(id, _)| id.split_once('#').map(|(_, fragment)| fragment))
			.collect();
		out.id_positions = self
			.id_positions
			.iter()
			.filter(|(id, _)| !dropped_fragments.contains(id.as_str()))
			.filter_map(|(id, position)| rebase(*position).map(|at| (id.clone(), at)))
			.collect();
		out.spine_items.clone_from(&self.spine_items);
		out.manifest_items.clone_from(&self.manifest_items);
		out.audio_only = self.audio_only;
		out.set_buffer(buffer);
		Some(out)
	}

	fn slice_markers(&self, spans: &[Span]) -> Vec<Marker> {
		let mut markers: Vec<&Marker> = self.buffer.markers.iter().collect();
		markers.sort_by_key(|marker| marker.position);
		let line_breaks: HashSet<usize> =
			markers.iter().filter(|marker| is_line_break(marker)).map(|marker| marker.position.get()).collect();
		let mut out = enclosing_sections(&markers, spans);
		for marker in markers {
			let end = self.marker_end(marker, &line_breaks);
			let first = spans.partition_point(|span| span.end <= marker.position);
			for span in spans[first..].iter().take_while(|span| span.start < end) {
				out.extend(self.clip_marker(marker, end, span));
			}
		}
		out
	}

	fn marker_end(&self, marker: &Marker, line_breaks: &HashSet<usize>) -> DocPos {
		let point = marker.position + DocLen::ONE;
		if !marker.length.is_zero() {
			return marker.position + marker.length;
		}
		if marker.mtype == MarkerType::Link {
			return link_span_end(marker).unwrap_or(point);
		}
		if marker.mtype != MarkerType::ListItem && !is_heading_marker(marker.mtype) {
			return point;
		}
		let newlines = self.buffer.newline_positions();
		let first = newlines.partition_point(|&newline| newline < marker.position);
		newlines[first..]
			.iter()
			.copied()
			.find(|&newline| !line_breaks.contains(&(newline + DocLen::ONE).get()))
			.unwrap_or_else(|| self.buffer.end())
			.max(point)
	}

	fn clip_marker(&self, marker: &Marker, end: DocPos, span: &Span) -> Option<Marker> {
		let from = marker.position.max(span.start);
		let to = end.min(span.end);
		if is_line_break(marker) && from == span.start {
			return None;
		}
		if from > marker.position && (!spans_text(marker) || self.is_blank(from..to)) {
			return None;
		}
		let is_cut = from > marker.position || to < end;
		if is_cut
			&& marker.mtype == MarkerType::Table
			&& !marker.reference.is_empty()
			&& !(self.is_blank(marker.position..from) && self.is_blank(to..end))
		{
			return None;
		}
		let mut clipped = marker.clone();
		clipped.position = span.offset + (from - span.start);
		if !marker.length.is_zero() || (is_cut && marker.mtype == MarkerType::Link) {
			clipped.length = to - from;
		}
		let removed = from - marker.position;
		clipped.prefix_length = marker.prefix_length.max(removed) - removed;
		Some(clipped)
	}

	fn is_blank(&self, range: Range<DocPos>) -> bool {
		let end = self.buffer.end();
		self.buffer.text(range.start.min(end)..range.end.min(end)).trim().is_empty()
	}
}

fn is_line_break(marker: &Marker) -> bool {
	marker.mtype == MarkerType::Block && marker.reference == LINE_BREAK
}

const fn spans_text(marker: &Marker) -> bool {
	is_heading_marker(marker.mtype)
		|| matches!(
			marker.mtype,
			MarkerType::Link
				| MarkerType::List
				| MarkerType::ListItem
				| MarkerType::Table
				| MarkerType::Bold
				| MarkerType::Italic
				| MarkerType::Underline
				| MarkerType::Preformatted
				| MarkerType::Code
				| MarkerType::Superscript
				| MarkerType::Subscript
				| MarkerType::Block
		)
}

fn enclosing_sections(markers: &[&Marker], spans: &[Span]) -> Vec<Marker> {
	let sections: Vec<&Marker> = markers
		.iter()
		.copied()
		.filter(|marker| marker.mtype == MarkerType::SectionBreak && !marker.reference.is_empty())
		.collect();
	let mut current = None;
	let mut out = Vec::new();
	for span in spans {
		let enclosing = sections.partition_point(|section| section.position <= span.start).checked_sub(1);
		if let Some(index) = enclosing.filter(|_| enclosing != current)
			&& sections[index].position < span.start
		{
			let mut section = sections[index].clone();
			section.position = span.offset;
			section.length = DocLen::ZERO;
			out.push(section);
		}
		current = sections.partition_point(|section| section.position < span.end).checked_sub(1);
	}
	out
}

pub fn merge_ranges(ranges: &[Range<DocPos>], end: DocPos) -> Vec<Range<DocPos>> {
	let mut normalized: Vec<Range<DocPos>> = ranges
		.iter()
		.filter_map(|range| {
			let start = range.start.min(end);
			let stop = range.end.min(end);
			(start < stop).then_some(start..stop)
		})
		.collect();
	normalized.sort_unstable_by_key(|range| (range.start, range.end));
	let mut merged: Vec<Range<DocPos>> = Vec::new();
	for range in normalized {
		if let Some(previous) = merged.last_mut().filter(|previous| range.start <= previous.end) {
			previous.end = previous.end.max(range.end);
		} else {
			merged.push(range);
		}
	}
	merged
}

/// A dropped entry's children go with it, since their positions mean nothing without their parent.
fn rebase_toc(item: &TocItem, rebase: &impl Fn(DocPos) -> Option<DocPos>) -> Option<TocItem> {
	let mut copy = item.clone();
	copy.offset = rebase(item.offset)?;
	copy.children = item.children.iter().filter_map(|child| rebase_toc(child, rebase)).collect();
	Some(copy)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{
		document::DocumentHandle,
		export::{self, ExportFormat},
	};

	fn pos(raw: usize) -> DocPos {
		DocPos::from_raw(raw)
	}

	#[test]
	fn empty_and_inverted_ranges_return_none() {
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("hello world".to_string()));
		assert!(doc.extract_ranges(&[]).is_none());
		assert!(doc.extract_ranges(&[pos(5)..pos(5)]).is_none());
		assert!(doc.extract_ranges(&[pos(8)..pos(3)]).is_none());
		assert!(doc.extract_ranges(&[pos(99)..pos(120)]).is_none());
	}

	#[test]
	fn adjacent_and_overlapping_ranges_merge_without_extra_newlines() {
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("aaabbbccc".to_string()));
		let out = doc.extract_ranges(&[pos(3)..pos(6), pos(0)..pos(4)]).unwrap();
		assert_eq!(out.buffer.content, "aaabbb");
		let touching = doc.extract_ranges(&[pos(0)..pos(3), pos(3)..pos(6)]).unwrap();
		assert_eq!(touching.buffer.content, "aaabbb");
	}

	#[test]
	fn disjoint_ranges_are_separated_by_a_newline_and_rebase_markers() {
		let mut buffer = DocumentBuffer::with_content("first\nsecond\nthird\n".to_string());
		buffer.add_marker(Marker::new(MarkerType::Heading1, pos(0)).with_level(1));
		buffer.add_marker(Marker::new(MarkerType::Heading2, pos(13)).with_level(2));
		let mut doc = Document::new().with_title("Book".to_string());
		doc.set_buffer(buffer);
		let out = doc.extract_ranges(&[pos(13)..pos(19), pos(0)..pos(6)]).unwrap();
		assert_eq!(out.buffer.content, "first\n\nthird\n");
		let headings: Vec<(MarkerType, DocPos)> =
			out.buffer.markers.iter().map(|marker| (marker.mtype, marker.position)).collect();
		assert_eq!(headings, vec![(MarkerType::Heading1, pos(0)), (MarkerType::Heading2, pos(7))]);
	}

	#[test]
	fn exporting_a_selected_heading_preserves_markup() {
		let mut buffer = DocumentBuffer::with_content("Intro\nChapter One\nBody text.\n".to_string());
		buffer.add_marker(Marker::new(MarkerType::Heading1, pos(6)).with_level(1).with_text("Chapter One".to_string()));
		let mut doc = Document::new().with_title("Sample".to_string());
		doc.set_buffer(buffer);
		let out = doc.extract_ranges(&[pos(6)..pos(28)]).unwrap();
		let handle = DocumentHandle::new(out);
		assert_eq!(export::render(&handle, ExportFormat::Text), "Chapter One\nBody text.");
		let html = export::render(&handle, ExportFormat::Html);
		assert!(html.contains("<h1>\nChapter One</h1>"), "{html}");
		assert!(!html.contains("part of the document you are reading"), "{html}");
		let md = export::render(&handle, ExportFormat::Markdown);
		assert!(md.contains("# Chapter One"), "{md}");
	}

	fn doc_with(content: &str, markers: Vec<Marker>) -> Document {
		let mut buffer = DocumentBuffer::with_content(content.to_string());
		for marker in markers {
			buffer.add_marker(marker);
		}
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		doc
	}

	fn rendered(doc: &Document, ranges: &[Range<DocPos>], format: ExportFormat) -> String {
		export::render(&DocumentHandle::new(doc.extract_ranges(ranges).unwrap()), format).into_owned()
	}

	#[test]
	fn a_range_starting_inside_a_heading_keeps_it_a_heading() {
		let doc = doc_with("Chapter One\nBody\n", vec![Marker::new(MarkerType::Heading1, pos(0)).with_level(1)]);
		assert_eq!(rendered(&doc, &[pos(8)..pos(17)], ExportFormat::Markdown), "# One\n\nBody\n");
		assert_eq!(rendered(&doc, &[pos(11)..pos(17)], ExportFormat::Markdown).trim(), "Body");
	}

	#[test]
	fn a_range_starting_after_a_line_break_in_a_heading_keeps_it_a_heading() {
		let doc = doc_with(
			"One\nTwo\nBody",
			vec![
				Marker::new(MarkerType::Heading1, pos(0)).with_level(1),
				Marker::new(MarkerType::Block, pos(4)).with_reference(LINE_BREAK.to_string()),
			],
		);
		let html = rendered(&doc, &[pos(4)..pos(12)], ExportFormat::Html);
		assert!(html.contains("<h1>\nTwo</h1>"), "{html}");
		assert!(html.contains("<p>Body</p>"), "{html}");
	}

	#[test]
	fn a_range_starting_inside_a_code_block_keeps_it_preformatted() {
		let doc =
			doc_with("one\n  two\nend", vec![Marker::new(MarkerType::Preformatted, pos(0)).with_length(9.into())]);
		let html = rendered(&doc, &[pos(4)..pos(13)], ExportFormat::Html);
		assert!(html.contains("<pre>\n  two</pre>"), "{html}");
		assert!(html.contains("<p>end</p>"), "{html}");
	}

	#[test]
	fn a_range_starting_inside_a_list_keeps_the_list() {
		let item = |at: usize, number: &str| {
			Marker::new(MarkerType::ListItem, pos(at)).with_reference(number.to_string()).with_prefix_length(3.into())
		};
		let list = Marker::new(MarkerType::List, pos(0)).with_reference("<ol>".to_string()).with_length(15.into());
		let doc = doc_with("1. aa\n2. bbbb\n", vec![list, item(0, "1"), item(6, "2")]);
		let whole_item = rendered(&doc, &[pos(6)..pos(14)], ExportFormat::Html);
		assert!(whole_item.contains("<ol>\n<li value=\"2\">\nbbbb</li>"), "{whole_item}");
		let part = rendered(&doc, &[pos(11)..pos(14)], ExportFormat::Html);
		assert!(part.contains("<ol>\n<li value=\"2\">\nbb</li>"), "{part}");
	}

	#[test]
	fn a_partly_selected_table_exports_only_the_selected_text() {
		let table = Marker::new(MarkerType::Table, pos(0))
			.with_reference("<table><tr><td>first</td></tr><tr><td>second</td></tr></table>".to_string())
			.with_length(13.into());
		let doc = doc_with("first\nsecond\nend", vec![table]);
		for (range, kept, left_out) in [(0..6, "first", "second"), (6..16, "second", "first")] {
			let html = rendered(&doc, &[pos(range.start)..pos(range.end)], ExportFormat::Html);
			assert!(html.contains(kept) && !html.contains(left_out) && !html.contains("<table>"), "{html}");
		}
		assert!(rendered(&doc, &[pos(0)..pos(12)], ExportFormat::Html).contains("<table>"));
	}

	#[test]
	fn a_cut_link_ends_with_its_range() {
		let link = Marker::new(MarkerType::Link, pos(0))
			.with_text("long link text".to_string())
			.with_reference("https://a.org".to_string());
		let doc = doc_with("long link text\nother words here\n", vec![link]);
		let md = rendered(&doc, &[pos(0)..pos(4), pos(15)..pos(31)], ExportFormat::Markdown);
		assert_eq!(md, "[long](https://a.org)\n\nother words here");
		let tail = rendered(&doc, &[pos(5)..pos(15)], ExportFormat::Markdown);
		assert_eq!(tail.trim(), "[link text](https://a.org)");
	}

	#[test]
	fn links_never_land_on_another_sections_id() {
		let section =
			|at: usize, path: &str| Marker::new(MarkerType::SectionBreak, pos(at)).with_reference(path.to_string());
		let link = |at: usize, text: &str, href: &str| {
			Marker::new(MarkerType::Link, pos(at)).with_text(text.to_string()).with_reference(href.to_string())
		};
		let mut doc = doc_with(
			"intro\nnext self\nsecond\n",
			vec![section(0, "a.xhtml"), link(6, "next", "b.xhtml#x"), link(11, "self", "#x"), section(16, "b.xhtml")],
		);
		doc.spine_items = vec!["a".to_string(), "b".to_string()];
		doc.manifest_items =
			[("a", "a.xhtml"), ("b", "b.xhtml")].map(|(id, path)| (id.to_string(), path.to_string())).into();
		for (id, at) in [("x", 6), ("a.xhtml#x", 6), ("b.xhtml#x", 16)] {
			doc.id_positions.insert(id.to_string(), pos(at));
		}
		let html = rendered(&doc, &[pos(6)..pos(16)], ExportFormat::Html);
		assert!(html.contains("<a href=\"b.xhtml#x\">"), "{html}");
		assert!(html.contains("<a href=\"#pos-0\">"), "{html}");
	}

	#[test]
	fn toc_entries_and_ids_rebase_or_drop_with_their_children() {
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("0123456789abcdefghij".to_string()));
		let mut dropped = TocItem::new("Dropped".to_string(), String::new(), pos(0));
		dropped.children.push(TocItem::new("Orphan".to_string(), String::new(), pos(12)));
		let kept = TocItem::new("Kept".to_string(), String::new(), pos(12));
		doc.toc_items = vec![dropped, kept];
		doc.id_positions.insert("before".to_string(), pos(2));
		doc.id_positions.insert("inside".to_string(), pos(14));
		doc.id_positions.insert("at_end".to_string(), pos(16));
		let out = doc.extract_ranges(&[pos(10)..pos(16)]).unwrap();
		assert_eq!(out.toc_items.len(), 1);
		assert_eq!(out.toc_items[0].name, "Kept");
		assert_eq!(out.toc_items[0].offset, 2);
		assert!(!out.id_positions.contains_key("before"));
		assert_eq!(out.id_positions.get("inside").copied(), Some(pos(4)));
		assert!(!out.id_positions.contains_key("at_end"));
		doc.id_positions.insert("document_end".to_string(), pos(20));
		let tail = doc.extract_ranges(&[pos(10)..pos(20)]).unwrap();
		assert_eq!(tail.id_positions.get("document_end").copied(), Some(pos(10)));
	}
}
