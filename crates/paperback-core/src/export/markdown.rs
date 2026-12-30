use std::{borrow::Cow, collections::HashMap, iter};

use crate::{
	document::{DocLen, DocPos, Document, DocumentBuffer, Marker, MarkerType},
	parser::markdown::{TASK_CHECKED, TASK_UNCHECKED},
};

fn is_task_state(marker: &Marker) -> bool {
	marker.mtype == MarkerType::Block && matches!(marker.reference.as_str(), TASK_CHECKED | TASK_UNCHECKED)
}

/// The bullet or number that starts an item in Markdown, for one whose own is known to be in the text.
fn item_marker(item: &Marker) -> Option<String> {
	if item.prefix_length.is_zero() {
		return None;
	}
	if item.reference.is_empty() {
		return Some("- ".to_string());
	}
	// Markdown takes no negative number and at most nine digits.
	item.reference.parse::<u32>().ok().filter(|&number| number < 1_000_000_000).map(|number| format!("{number}. "))
}

/// What to write in place of each stretch of text to make the lists ones in Markdown: an item's own bullet or number, and the indent that keeps a line in the item it belongs to.
fn list_edits(buffer: &DocumentBuffer) -> Vec<(DocPos, DocPos, String)> {
	struct List {
		end: DocPos,
		/// How far the text of its current item is indented.
		width: usize,
	}
	let of_type = |mtype| buffer.markers.iter().filter(move |marker| marker.mtype == mtype);
	let items: HashMap<usize, &Marker> =
		of_type(MarkerType::ListItem).map(|item| (item.position.get(), item)).collect();
	if items.is_empty() {
		return Vec::new();
	}
	let mut lists: Vec<(DocPos, DocPos)> =
		of_type(MarkerType::List).map(|list| (list.position, list.position + list.length)).collect();
	lists.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
	let mut lists = lists.into_iter().peekable();
	let mut open: Vec<List> = Vec::new();
	let mut edits = Vec::new();
	let newlines = buffer.newline_positions();
	let starts = iter::once(DocPos::ZERO).chain(newlines.iter().map(|&newline| newline + DocLen::ONE));
	for (line, start) in starts.enumerate() {
		while let Some((_, end)) = lists.next_if(|&(list, _)| list <= start) {
			open.push(List { end, width: 0 });
		}
		open.retain(|list| list.end > start);
		let line_end = newlines.get(line).copied();
		if let Some(item) = items.get(&start.get()) {
			let marker = item_marker(item);
			let current = open.pop();
			let indent: usize = open.iter().map(|list| list.width).sum();
			if let Some(list) = current {
				open.push(List { width: marker.as_ref().map_or(0, String::len), ..list });
			}
			if let Some(marker) = marker {
				// An empty item's bullet loses its trailing space to the line trim, so its prefix can reach past the line.
				let until = start + item.prefix_length;
				let until = line_end.map_or(until, |end| until.min(end));
				edits.push((start, until, format!("{}{marker}", " ".repeat(indent))));
			}
		} else if line_end != Some(start) {
			let indent: usize = open.iter().map(|list| list.width).sum();
			if indent > 0 {
				edits.push((start, start, " ".repeat(indent)));
			}
		}
	}
	edits
}

#[must_use]
pub fn render(doc: &Document) -> String {
	let content = &doc.buffer.content;
	enum Mk<'a> {
		Prefix(&'static str),
		LinkOpen,
		LinkClose(String),
		BoldOpen,
		BoldClose,
		ItalicOpen,
		ItalicClose,
		Replace { until: DocPos, with: Cow<'a, str> },
	}
	struct Ev<'a> {
		pos: DocPos,
		kind: Mk<'a>,
		/// Closing in the reverse of opening order keeps two spans over the same text nested rather than interleaved.
		span: usize,
	}
	let mut events: Vec<Ev> = list_edits(&doc.buffer)
		.into_iter()
		.map(|(pos, until, with)| Ev { pos, kind: Mk::Replace { until, with: with.into() }, span: 0 })
		.collect();
	for (span, marker) in doc.buffer.markers.iter().enumerate() {
		let pos = marker.position;
		match marker.mtype {
			MarkerType::Heading1 => events.push(Ev { pos, kind: Mk::Prefix("# "), span }),
			MarkerType::Heading2 => events.push(Ev { pos, kind: Mk::Prefix("## "), span }),
			MarkerType::Heading3 => events.push(Ev { pos, kind: Mk::Prefix("### "), span }),
			MarkerType::Heading4 => events.push(Ev { pos, kind: Mk::Prefix("#### "), span }),
			MarkerType::Heading5 => events.push(Ev { pos, kind: Mk::Prefix("##### "), span }),
			MarkerType::Heading6 => events.push(Ev { pos, kind: Mk::Prefix("###### "), span }),
			MarkerType::Link => {
				let Some(end) = super::link_span_end(marker) else { continue };
				events.push(Ev { pos, kind: Mk::LinkOpen, span });
				events.push(Ev { pos: end, kind: Mk::LinkClose(marker.reference.clone()), span });
			}
			MarkerType::Bold if !marker.length.is_zero() => {
				let end = pos + marker.length;
				events.push(Ev { pos, kind: Mk::BoldOpen, span });
				events.push(Ev { pos: end, kind: Mk::BoldClose, span });
			}
			MarkerType::Italic if !marker.length.is_zero() => {
				let end = pos + marker.length;
				events.push(Ev { pos, kind: Mk::ItalicOpen, span });
				events.push(Ev { pos: end, kind: Mk::ItalicClose, span });
			}
			MarkerType::Separator => {
				// The leading newline keeps "---" from being read as a setext heading underline.
				events.push(Ev { pos, kind: Mk::Replace { until: pos + marker.length, with: "\n---\n".into() }, span });
			}
			MarkerType::Block if is_task_state(marker) => {
				let until = pos + marker.length;
				events.push(Ev { pos, kind: Mk::Replace { until, with: marker.reference.as_str().into() }, span });
			}
			// Underline is dropped: CommonMark has no underline, and raw `<u>` is worse than none.
			_ => {}
		}
	}
	// Spans starting together close in reverse, so a bold link is `**[text](url)**`, not `[**text](url)**`.
	events.sort_by(|a, b| {
		let class = |k: &Mk| match k {
			Mk::LinkClose(_) | Mk::BoldClose | Mk::ItalicClose => 0u8,
			Mk::Replace { .. } => 1,
			Mk::Prefix(_) => 2,
			Mk::LinkOpen | Mk::BoldOpen | Mk::ItalicOpen => 3,
		};
		let (ca, cb) = (class(&a.kind), class(&b.kind));
		a.pos
			.cmp(&b.pos)
			.then_with(|| ca.cmp(&cb))
			.then_with(|| if ca == 0 { b.span.cmp(&a.span) } else { a.span.cmp(&b.span) })
	});
	let mut md = String::with_capacity(content.len() + events.len() * 4);
	let mut event_idx = 0usize;
	let mut position = DocPos::ZERO;
	let mut skip_until: Option<DocPos> = None;
	let mut skip_from = DocPos::ZERO;
	let mut rest = content.as_str();
	while !rest.is_empty() {
		while event_idx < events.len() && events[event_idx].pos <= position {
			// What starts along with the skipped text also covers what follows it, such as bold around a whole list.
			if skip_until.is_some_and(|until| skip_from < events[event_idx].pos && events[event_idx].pos < until) {
				event_idx += 1;
				continue;
			}
			match &events[event_idx].kind {
				Mk::Prefix(p) => md.push_str(p),
				Mk::LinkOpen => md.push('['),
				Mk::LinkClose(url) => {
					md.push(']');
					if !url.is_empty() {
						md.push('(');
						md.push_str(url);
						md.push(')');
					}
				}
				Mk::BoldOpen | Mk::BoldClose => md.push_str("**"),
				Mk::ItalicOpen | Mk::ItalicClose => md.push('*'),
				Mk::Replace { until, with } => {
					md.push_str(with);
					skip_until = Some(*until);
					skip_from = events[event_idx].pos;
				}
			}
			event_idx += 1;
		}
		if skip_until.is_some_and(|until| position >= until) {
			skip_until = None;
		}
		let next_event = events.get(event_idx).map(|event| event.pos);
		let stop = skip_until.into_iter().chain(next_event).min();
		let (run, tail) = stop.map_or((rest, ""), |stop| super::split_after_chars(rest, stop.get() - position.get()));
		rest = tail;
		position = stop.unwrap_or(position);
		if skip_until.is_none() {
			md.push_str(run);
		}
	}
	while event_idx < events.len() {
		match &events[event_idx].kind {
			Mk::LinkClose(url) => {
				md.push(']');
				if !url.is_empty() {
					md.push('(');
					md.push_str(url);
					md.push(')');
				}
			}
			Mk::BoldClose => md.push_str("**"),
			Mk::ItalicClose => md.push('*'),
			_ => {}
		}
		event_idx += 1;
	}
	normalize_newlines(&md)
}

// Markdown ignores single newlines, so every break becomes a blank line.
fn normalize_newlines(s: &str) -> String {
	let mut out = String::with_capacity(s.len() + s.len() / 4);
	let mut nl_run = 0usize;
	for (index, line) in s.split('\n').enumerate() {
		if index > 0 {
			nl_run += 1;
		}
		if line.is_empty() {
			continue;
		}
		if nl_run > 0 {
			out.push_str("\n\n");
		}
		nl_run = 0;
		out.push_str(line);
	}
	if nl_run > 0 {
		out.push('\n');
	}
	out
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;
	use crate::parser::{
		add_converter_markers,
		convert::html_to_text::{HtmlSourceMode, HtmlToText},
	};

	fn simple_doc(content: &str, markers: Vec<Marker>) -> Document {
		let mut buffer = DocumentBuffer::with_content(content.to_string());
		for marker in markers {
			buffer.add_marker(marker);
		}
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		doc
	}

	fn from_html(html: &str) -> Document {
		let mut converter = HtmlToText::new();
		converter.convert(html, HtmlSourceMode::NativeHtml);
		let mut buffer = DocumentBuffer::with_content(converter.take_text());
		add_converter_markers(&mut buffer, &converter, DocPos::ZERO);
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		doc
	}

	#[rstest]
	#[case::bullets("<ul><li>One</li><li>Two</li></ul><p>After</p>", "- One\n\n- Two\n\nAfter")]
	#[case::nested(
		"<ul><li>One<ul><li>Two<ul><li>Three</li></ul></li></ul></li><li>Four</li></ul>",
		"- One\n\n  - Two\n\n    - Three\n\n- Four"
	)]
	#[case::numbers(
		"<ol start=\"9\"><li>Nine</li><li>Ten<ul><li>In ten</li></ul></li></ol>",
		"9. Nine\n\n10. Ten\n\n    - In ten"
	)]
	#[case::letters("<ol type=\"a\"><li>One</li><li>Two</li></ol>", "1. One\n\n2. Two")]
	#[case::paragraphs(
		"<ul><li><p>One</p><p>More</p><ul><li>Two</li></ul><p>Still one</p></li></ul><p>After</p>",
		"- One\n\n  More\n\n  - Two\n\n  Still one\n\nAfter"
	)]
	#[case::formatted("<ul><li><b>One</b></li><li><a href=\"#x\">Two</a></li></ul>", "- **One**\n\n- [Two](#x)")]
	#[case::two_lists("<ul><li>One</li></ul><p>Between</p><ol><li>Two</li></ol>", "- One\n\nBetween\n\n1. Two")]
	fn lists_are_lists_in_markdown(#[case] html: &str, #[case] expected: &str) {
		assert_eq!(render(&from_html(html)).trim_end(), expected);
	}

	#[test]
	fn an_item_whose_text_may_not_start_with_its_bullet_is_left_as_it_is() {
		let list = Marker::new(MarkerType::List, 0.into()).with_length(9.into());
		let items = [0, 6].map(|position| Marker::new(MarkerType::ListItem, position.into()));
		let doc = simple_doc("• One\nTwo", vec![list, items[0].clone(), items[1].clone()]);
		assert_eq!(render(&doc), "• One\n\nTwo");
	}

	#[test]
	fn bold_around_a_whole_list_starts_after_the_bullet() {
		let doc = simple_doc(
			"• One",
			vec![
				Marker::new(MarkerType::Bold, 0.into()).with_length(5.into()),
				Marker::new(MarkerType::ListItem, 0.into()).with_prefix_length(2.into()),
			],
		);
		assert_eq!(render(&doc), "- **One**");
	}

	#[test]
	fn test_bold_basic() {
		let doc = simple_doc("bold text", vec![Marker::new(MarkerType::Bold, 0.into()).with_length(4.into())]);
		let md = render(&doc);
		assert!(md.contains("**bold**"), "Expected **bold** in markdown: {md}");
	}

	#[test]
	fn test_italic_basic() {
		let doc = simple_doc("italic text", vec![Marker::new(MarkerType::Italic, 0.into()).with_length(6.into())]);
		let md = render(&doc);
		assert!(md.contains("*italic*"), "Expected *italic* in markdown: {md}");
	}

	#[test]
	fn test_underline_produces_no_syntax() {
		let doc =
			simple_doc("underline text", vec![Marker::new(MarkerType::Underline, 0.into()).with_length(9.into())]);
		let md = render(&doc);
		assert!(md.contains("underline"), "Expected text 'underline' in markdown: {md}");
		assert!(!md.contains("__"), "Expected no __ syntax for underline");
		assert!(!md.contains("_underline_"), "Expected no _underline_ italic-like syntax");
		assert!(!md.contains("<u>"), "Expected no <u> HTML in markdown output");
	}

	#[test]
	fn test_nested_bold_italic() {
		let doc = simple_doc(
			"bold italic",
			vec![
				Marker::new(MarkerType::Bold, 0.into()).with_length(4.into()),
				Marker::new(MarkerType::Italic, 5.into()).with_length(6.into()),
			],
		);
		let md = render(&doc);
		assert!(md.contains("**bold**"), "Expected **bold** in markdown: {md}");
		assert!(md.contains("*italic*"), "Expected *italic* in markdown: {md}");
	}

	// A bold hotspot gives two spans over the same characters, and interleaving them is no bold link to any renderer.
	#[test]
	fn a_bold_link_nests_rather_than_interleaving() {
		let doc = simple_doc(
			"define",
			vec![
				Marker::new(MarkerType::Bold, 0.into()).with_length(6.into()),
				Marker::new(MarkerType::Link, 0.into())
					.with_text("define".to_string())
					.with_reference("topic7".to_string()),
			],
		);
		assert_eq!(render(&doc).trim(), "**[define](topic7)**");
	}

	#[test]
	fn a_linked_bold_run_nests_the_other_way_round() {
		let doc = simple_doc(
			"define",
			vec![
				Marker::new(MarkerType::Link, 0.into())
					.with_text("define".to_string())
					.with_reference("topic7".to_string()),
				Marker::new(MarkerType::Bold, 0.into()).with_length(6.into()),
			],
		);
		assert_eq!(render(&doc).trim(), "[**define**](topic7)");
	}

	#[test]
	fn test_bold_close_at_end_of_content() {
		let doc = simple_doc("bold", vec![Marker::new(MarkerType::Bold, 0.into()).with_length(4.into())]);
		let md = render(&doc);
		assert!(md.contains("**bold**"), "Expected **bold** in markdown with closing **: {md}");
		let count = md.matches("**").count();
		assert_eq!(count, 2, "Expected exactly 2 occurrences of ** (open and close)");
	}

	#[test]
	fn test_italic_close_at_end_of_content() {
		let doc = simple_doc("italic", vec![Marker::new(MarkerType::Italic, 0.into()).with_length(6.into())]);
		let md = render(&doc);
		assert!(md.contains("*italic*"), "Expected *italic* in markdown with closing *: {md}");
		let count = md.matches('*').count();
		assert_eq!(count, 2, "Expected exactly 2 occurrences of * (open and close)");
	}

	// An empty `<i></i>` before a heading wrote `*# *Chapter`.
	#[test]
	fn an_empty_span_writes_no_syntax() {
		let doc = simple_doc(
			"Chapter 1",
			vec![
				Marker::new(MarkerType::Italic, 0.into()).with_length(0.into()),
				Marker::new(MarkerType::Bold, 0.into()).with_length(0.into()),
				Marker::new(MarkerType::Heading1, 0.into()).with_level(1),
			],
		);
		assert_eq!(render(&doc).trim(), "# Chapter 1");
	}
}
