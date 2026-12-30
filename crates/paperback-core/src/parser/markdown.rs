use std::{collections::HashMap, fs};

use anyhow::{Context, Result};
use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
use pulldown_cmark::{Event, Options, Parser as MarkdownParserImpl, Tag, TagEnd, html::push_html};

use crate::{
	document::{DocLen, DocPos, Document, DocumentBuffer, Marker, MarkerType, ParserContext},
	parser::{
		Parser, add_converter_markers,
		convert::html_to_text::{HtmlSourceMode, HtmlToText},
		util::{path::extract_title_from_path, toc::build_toc_from_headings},
	},
	t,
	util::encoding::convert_to_utf8,
};

/// What the ids around the states of a task list's items start with, before whether it is checked and its number.
const TASK_STATE: &str = "pb-task-";
pub const TASK_CHECKED: &str = "[x]";
pub const TASK_UNCHECKED: &str = "[ ]";

/// Shared by rendering and source lookup, which must agree to keep block anchors in sync.
const fn markdown_options(dollar_math: bool) -> Options {
	let options =
		Options::ENABLE_TABLES.union(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS).union(Options::ENABLE_TASKLISTS);
	if dollar_math { options.union(Options::ENABLE_MATH) } else { options }
}

fn front_matter(markdown: &str) -> Option<&str> {
	let rest = markdown.trim_start_matches('\u{feff}').strip_prefix("---")?;
	let rest = rest.strip_prefix("\r\n").or_else(|| rest.strip_prefix('\n'))?;
	let mut offset = 0;
	for line in rest.split_inclusive('\n') {
		if matches!(line.trim_end(), "---" | "...") {
			return Some(&rest[..offset]);
		}
		offset += line.len();
	}
	None
}

fn front_matter_field(front_matter: &str, key: &str) -> Option<String> {
	let mut lines = front_matter.lines().peekable();
	while let Some(line) = lines.next() {
		let Some(value) = line.strip_prefix(key).and_then(|rest| rest.strip_prefix(':')) else { continue };
		let unquote = |text: &str| text.trim().trim_matches(['"', '\'']).trim().to_string();
		let value = value.trim();
		let value = if value.is_empty() {
			let mut items = Vec::new();
			while let Some(item) = lines.next_if(|next| next.trim_start().starts_with("- ")) {
				items.push(unquote(&item.trim_start()[2..]));
			}
			items.join(", ")
		} else if let Some(list) = value.strip_prefix('[').and_then(|inner| inner.strip_suffix(']')) {
			list.split(',').map(unquote).collect::<Vec<_>>().join(", ")
		} else {
			unquote(value)
		};
		return Some(value).filter(|value| !value.is_empty());
	}
	None
}

/// The empty `pb-block-N` anchors give every block a stable id, so a position in the converted text maps back to a `#fragment` in a web view.
#[must_use]
pub fn markdown_to_html(markdown_text: &str, dollar_math: bool) -> String {
	let parser = MarkdownParserImpl::new_ext(markdown_text, markdown_options(dollar_math)).into_offset_iter();
	// Created per document so that equations and similar environments are numbered from (1) in each one.
	let mut math =
		LatexToMathML::new(MathCoreConfig { xml_namespace: true, annotation: true, ..Default::default() }, Vec::new())
			.expect("math conversion configuration is valid");
	let mut block_counter = 0usize;
	let mut image_depth = 0usize;
	let mut task_counter = 0usize;
	let mut events = Vec::new();
	for (event, range) in parser {
		match &event {
			Event::Start(Tag::Paragraph | Tag::Heading { .. } | Tag::Item | Tag::BlockQuote(_) | Tag::CodeBlock(_)) => {
				block_counter += 1;
				events.push(Event::Html(format!("<span id=\"pb-block-{block_counter}\"></span>").into()));
			}
			Event::Start(Tag::Image { .. }) => image_depth += 1,
			Event::End(TagEnd::Image) => image_depth -= 1,
			Event::TaskListMarker(checked) => {
				// Words rather than an `<input>`, which the text converter drops, or a symbol, which not every voice speaks.
				let state = if *checked {
					// TRANSLATORS: State of a ticked item in a document's task list, shown in square brackets before its text, e.g. "[Checked] Buy milk"
					t("Checked")
				} else {
					// TRANSLATORS: State of an unticked item in a document's task list, shown in square brackets before its text, e.g. "[Not checked] Buy milk"
					t("Not checked")
				};
				task_counter += 1;
				events.push(Event::InlineHtml(format!("<span id=\"{TASK_STATE}{checked}-{task_counter}\">").into()));
				events.push(Event::Text(format!("[{state}]").into()));
				events.push(Event::InlineHtml("</span> ".into()));
				continue;
			}
			_ => {}
		}
		let (latex, display, delimiter) = match &event {
			// Inside an image, emitted text goes into its plain-text alt attribute, so math stays as TeX.
			Event::InlineMath(latex) if image_depth == 0 => (latex, MathDisplay::Inline, "$"),
			Event::DisplayMath(latex) if image_depth == 0 => (latex, MathDisplay::Block, "$$"),
			_ => {
				events.push(event);
				continue;
			}
		};
		// math-core turns blank TeX into an empty `<mrow>`, which MathCAT reads as a backslash.
		if latex.trim().is_empty() {
			continue;
		}
		// Rebuilt from the TeX because a multi-line formula's source range includes container prefixes such as `> ` on later lines.
		let source_text = Event::Text(format!("{delimiter}{latex}{delimiter}").into());
		// pulldown-cmark reads "$10-$" in "$10-$20" as math; like Pandoc, a closing `$` followed by a digit isn't math.
		// `$PATH:$HOME` is still misread, which is ambiguous without knowing the writer, hence `ParserContext::markdown_dollar_math`.
		let closes_before_digit =
			display == MathDisplay::Inline && markdown_text[range.end..].starts_with(|c: char| c.is_ascii_digit());
		if closes_before_digit {
			events.push(source_text);
			continue;
		}
		match math.convert_with_global_state(latex, display) {
			Ok(converted) => events.push(Event::InlineHtml(converted.mathml.into())),
			Err(error) => {
				tracing::debug!(%error, "could not convert Markdown formula; preserving its source");
				events.push(source_text);
			}
		}
	}
	let mut html_content = String::new();
	push_html(&mut html_content, events.into_iter());
	html_content
}

/// Marks where the states of a task list's items are, for an export to write them as they were in the file, and takes out the ids that say so.
fn mark_task_states(buffer: &mut DocumentBuffer, id_positions: &mut HashMap<String, DocPos>) {
	id_positions.retain(|id, position| {
		let Some(checked) = id.strip_prefix(TASK_STATE) else { return true };
		let (source, state) =
			if checked.starts_with("true") { (TASK_CHECKED, t("Checked")) } else { (TASK_UNCHECKED, t("Not checked")) };
		buffer.add_marker(
			Marker::new(MarkerType::Block, *position)
				.with_reference(source.to_string())
				.with_length(DocLen::of(&format!("[{state}]"))),
		);
		false
	});
}

/// Must number blocks exactly as [`markdown_to_html`] does given the same `dollar_math`, to map a `pb-block-N` anchor back to the source.
#[must_use]
pub fn block_source_offset(markdown_text: &str, block_index: usize, dollar_math: bool) -> Option<usize> {
	let parser = MarkdownParserImpl::new_ext(markdown_text, markdown_options(dollar_math)).into_offset_iter();
	let mut block_counter = 0usize;
	for (event, range) in parser {
		if matches!(
			event,
			Event::Start(Tag::Paragraph | Tag::Heading { .. } | Tag::Item | Tag::BlockQuote(_) | Tag::CodeBlock(_))
		) {
			block_counter += 1;
			if block_counter == block_index {
				return Some(range.start);
			}
		}
	}
	None
}

pub struct MarkdownParser;

impl Parser for MarkdownParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing markdown file");
		let bytes = fs::read(&context.file_path)
			.with_context(|| format!("Failed to open Markdown file '{}'", context.file_path))?;
		let markdown_content =
			context.encoding.map_or_else(|| convert_to_utf8(&bytes), |encoding| encoding.decode(&bytes));
		let html_content = markdown_to_html(&markdown_content, context.markdown_dollar_math);
		let mut converter = HtmlToText::with_render_tables_inline(context.render_tables_inline);
		converter.convert(&html_content, HtmlSourceMode::Markdown);
		let metadata = front_matter(&markdown_content);
		// A level-one heading opening the file names it, as it does most READMEs, when there is no front matter to say.
		let opening_heading = converter
			.get_headings()
			.first()
			.filter(|heading| heading.level == 1 && heading.offset == DocPos::ZERO)
			.map(|heading| heading.text.clone());
		let title = metadata
			.and_then(|metadata| front_matter_field(metadata, "title"))
			.or(opening_heading)
			.unwrap_or_else(|| extract_title_from_path(&context.file_path));
		let author = metadata.and_then(|metadata| front_matter_field(metadata, "author")).unwrap_or_default();
		let text = converter.take_text();
		let mut buffer = DocumentBuffer::with_content(text);
		let mut id_positions = converter.get_id_positions().clone();
		add_converter_markers(&mut buffer, &converter, DocPos::ZERO);
		mark_task_states(&mut buffer, &mut id_positions);
		let toc_items = build_toc_from_headings(converter.get_headings());
		let mut doc = Document::new().with_title(title).with_author(author);
		doc.set_buffer(buffer);
		doc.toc_items = toc_items;
		doc.id_positions = id_positions;
		tracing::debug!(path = %context.file_path, chars = doc.buffer.content.chars().count(), "parsed markdown file");
		Ok(doc)
	}
}

#[cfg(test)]
mod tests {
	use roxmltree::Document as XmlDocument;
	use rstest::rstest;
	use scraper::{Html, Selector};

	use super::*;
	use crate::{document::ParseSettings, export::markdown::render, util::test_support::TempDir};

	fn parse_markdown(source: &str) -> Document {
		let dir = TempDir::new("markdown-parser");
		let path = dir.write_str("formulas.md", source);
		MarkdownParser.parse(&ParserContext::new(path)).expect("parse Markdown document")
	}

	#[rstest]
	#[case::inline("$x^2$", "😀 Before ", "x^2", " after.")]
	#[case::display("$$x^2$$", "😀 Before\n", "x^2", "\nafter.")]
	#[case::fraction(r"$\frac{a}{b}$", "😀 Before ", "a/b", " after.")]
	fn math_reaches_the_reading_buffer_and_formula_markers(
		#[case] source: &str,
		#[case] prefix: &str,
		#[case] formula_text: &str,
		#[case] suffix: &str,
	) {
		let doc = parse_markdown(&format!("😀 Before {source} after."));
		assert_eq!(doc.buffer.content, format!("{prefix}{formula_text}{suffix}"));
		let formulas: Vec<_> = doc.buffer.markers.iter().filter(|marker| marker.mtype == MarkerType::Formula).collect();
		assert_eq!(formulas.len(), 1);
		let formula = formulas[0];
		assert_eq!(formula.text, formula_text);
		assert_eq!(formula.position, DocLen::of(prefix).as_pos());
		assert_eq!(formula.length, DocLen::of(formula_text));
		let mathml = XmlDocument::parse(&formula.reference).expect("valid MathML reference");
		assert_eq!(mathml.root_element().tag_name().namespace(), Some("http://www.w3.org/1998/Math/MathML"));
	}

	#[test]
	fn preserves_tex_in_mathml_annotations() {
		let html = Html::parse_fragment(&markdown_to_html(r"$x < y$ and $\sqrt{x}$", true));
		let selector = Selector::parse("math annotation[encoding='application/x-tex']").unwrap();
		let annotations: Vec<_> = html.select(&selector).map(|node| node.text().collect::<String>()).collect();
		assert_eq!(annotations, ["x < y", r"\sqrt{x}"]);
	}

	#[test]
	fn numbered_environments_share_state_only_within_a_document() {
		let source = "$$\\begin{equation}x=1\\end{equation}$$\n\n$$\\begin{align}y&=2\\end{align}$$";
		let selector = Selector::parse("math mtext").unwrap();
		for _ in 0..2 {
			let html = Html::parse_fragment(&markdown_to_html(source, true));
			let numbers: Vec<_> = html.select(&selector).map(|node| node.text().collect::<String>()).collect();
			assert_eq!(numbers, ["(1)", "(2)"]);
		}
	}

	#[rstest]
	#[case::inline_code("`$x^2$`", "$x^2$")]
	#[case::fenced_code("```tex\n$x^2$\n$$y^2$$\n```", "$x^2$\n$$y^2$$")]
	#[case::escaped(r"\$x^2\$", "$x^2$")]
	#[case::currency("Prices: $5.00 and $10.00.", "Prices: $5.00 and $10.00.")]
	#[case::unclosed("Unclosed $x^2", "Unclosed $x^2")]
	#[case::price_range("Tickets cost $10-$20 each.", "Tickets cost $10-$20 each.")]
	#[case::price_alternatives("Prices: $5/$10 per unit.", "Prices: $5/$10 per unit.")]
	#[case::image_alt("![Plot of $x^2$ curve](a.png)", "[Image: Plot of $x^2$ curve]")]
	fn literal_dollars_remain_text(#[case] source: &str, #[case] expected: &str) {
		let doc = parse_markdown(source);
		assert_eq!(doc.buffer.content, expected);
		assert!(!doc.buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Formula));
	}

	#[rstest]
	#[case::unsupported(r"$\unknown{x}$")]
	#[case::malformed(r"$\frac{x}$")]
	#[case::html_in_unsupported_formula(r"$\unknown{<img src=x>}$")]
	fn failed_formulas_preserve_source_and_later_formulas(#[case] source: &str) {
		let markdown = format!("Before {source} then $x^2$.");
		let doc = parse_markdown(&markdown);
		assert_eq!(doc.buffer.content, format!("Before {source} then x^2."));
		let formulas: Vec<_> = doc.buffer.markers.iter().filter(|marker| marker.mtype == MarkerType::Formula).collect();
		assert_eq!(formulas.len(), 1);
		assert_eq!(formulas[0].text, "x^2");
		assert_eq!(formulas[0].position, DocLen::of(&format!("Before {source} then ")).as_pos());
		let html = markdown_to_html(&markdown, true);
		assert!(!html.contains("<img"));
	}

	#[test]
	fn headings_name_formulas_as_the_reading_buffer_does() {
		let doc = parse_markdown("## Proof of $x^2$\n\nBody.");
		let heading = doc.buffer.markers.iter().find(|marker| marker.mtype == MarkerType::Heading2).unwrap();
		assert_eq!(doc.buffer.content, "Proof of x^2\nBody.");
		assert_eq!((heading.text.as_str(), doc.toc_items[0].name.as_str()), ("Proof of x^2", "Proof of x^2"));
	}

	#[test]
	fn table_cells_read_formulas_once() {
		let doc = parse_markdown("| Proof of $x^2$ |\n| --- |");
		assert_eq!(doc.buffer.content, "Proof of x^2");
	}

	#[test]
	fn dollar_math_can_be_turned_off() {
		let dir = TempDir::new("markdown-parser");
		let path = dir.write_str("shell.md", "Install to $HOME/bin:$PATH.");
		let settings = ParseSettings { markdown_dollar_math: false, ..ParseSettings::default() };
		let doc = MarkdownParser.parse(&ParserContext::new(path).with_parse_settings(settings)).unwrap();
		assert_eq!(doc.buffer.content, "Install to $HOME/bin:$PATH.");
		assert!(!doc.buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Formula));
	}

	#[test]
	fn failed_formulas_in_block_quotes_omit_quote_markers() {
		let doc = parse_markdown("> $$\n> \\frac{x}\n> $$");
		assert_eq!(doc.buffer.content, "$$ \\frac{x} $$");
	}

	#[test]
	fn blank_display_math_produces_nothing() {
		let doc = parse_markdown("Before\n\n$$\n$$\n\nAfter.");
		assert_eq!(doc.buffer.content, "Before\nAfter.");
		assert!(!doc.buffer.markers.iter().any(|marker| marker.mtype == MarkerType::Formula));
	}

	#[test]
	fn source_anchors_point_past_multiline_math() {
		let source = "$x^2$\n\n$$\n\\begin{aligned}\nx &= 1\\\\\ny &= 2\n\\end{aligned}\n$$\n\nAfter.";
		let doc = parse_markdown(source);
		assert_eq!(block_source_offset(source, 3, true), source.find("After."));
		assert_eq!(doc.id_positions["pb-block-3"], doc.buffer.content.find("After.").unwrap());
		assert_eq!(block_source_offset(source, 4, true), None);
	}

	#[test]
	fn markdown_to_html_injects_block_anchors() {
		let html = markdown_to_html("# Title\n\nFirst paragraph.\n\nSecond paragraph.\n", true);
		let anchor_2 = html.find(r#"<span id="pb-block-2"></span>"#).expect("second anchor present");
		let anchor_3 = html.find(r#"<span id="pb-block-3"></span>"#).expect("third anchor present");
		let first_para = html.find("<p>First paragraph.</p>").expect("first paragraph present");
		let second_para = html.find("<p>Second paragraph.</p>").expect("second paragraph present");
		assert!(html.contains(r#"<span id="pb-block-1"></span>"#), "got: {html}");
		assert!(anchor_2 < first_para && first_para < anchor_3 && anchor_3 < second_para, "got: {html}");
	}

	#[test]
	fn block_source_offset_points_at_block_start_in_source() {
		let source = "# Title\n\nFirst paragraph.\n\nSecond paragraph.\n";
		// Block 1 = heading, 2 = first paragraph, 3 = second paragraph.
		assert_eq!(block_source_offset(source, 1, true), Some(source.find("# Title").unwrap()));
		assert_eq!(block_source_offset(source, 2, true), Some(source.find("First paragraph.").unwrap()));
		assert_eq!(block_source_offset(source, 3, true), Some(source.find("Second paragraph.").unwrap()));
		assert_eq!(block_source_offset(source, 99, true), None);
	}

	#[test]
	fn markdown_block_anchors_reach_id_positions_without_changing_text() {
		let source = "# Title\n\nFirst paragraph.\n\nSecond paragraph.\n";
		let html = markdown_to_html(source, true);
		let mut converter = HtmlToText::new();
		converter.convert(&html, HtmlSourceMode::Markdown);
		let text = converter.take_text();
		let ids = converter.get_id_positions();
		assert_eq!(
			ids.get("pb-block-1"),
			Some(&DocPos::from_raw(text.find("Title").unwrap())),
			"ids: {ids:?} text: {text:?}"
		);
		assert_eq!(
			ids.get("pb-block-3"),
			Some(&DocPos::from_raw(text.find("Second").unwrap())),
			"ids: {ids:?} text: {text:?}"
		);
		assert!(!text.contains("pb-block"), "anchors must not leak into text: {text:?}");
	}

	#[test]
	fn task_list_items_say_whether_they_are_checked() {
		let doc =
			parse_markdown("- [x] Done\n- [X] Also\n- [ ] To *do*\n  1. [ ] Nested\n- Plain [x]\n\n[x] Not a list");
		assert_eq!(
			doc.buffer.content,
			"• [Checked] Done\n• [Checked] Also\n• [Not checked] To do\n1. [Not checked] Nested\n• Plain [x]\n[x] Not a list"
		);
		let items: Vec<_> =
			doc.buffer.markers.iter().filter(|marker| marker.mtype == MarkerType::ListItem).map(|m| &m.text).collect();
		assert_eq!(items[0], "[Checked] Done");
		// Loose lists wrap each item's text in a paragraph.
		assert_eq!(parse_markdown("- [x] One\n\n- [ ] Two").buffer.content, "• [Checked] One\n• [Not checked] Two");
	}

	#[test]
	fn an_exported_task_list_is_still_a_task_list() {
		let doc = parse_markdown(
			"# List\n\n- [x] **Done**\n- [ ] To *do*\n  1. [ ] Nested\n- Plain [x]\n- \\[Checked\\] Typed",
		);
		let exported = render(&doc);
		assert_eq!(
			exported,
			"# List\n\n- [x] **Done**\n\n- [ ] To *do*\n\n  1. [ ] Nested\n\n- Plain [x]\n\n- [Checked] Typed"
		);
		assert_eq!(render(&parse_markdown(&exported)), exported);
		assert!(!doc.id_positions.keys().any(|id| id.starts_with(TASK_STATE)));
	}

	#[test]
	fn front_matter_gives_the_title_and_authors_and_is_not_read_as_text() {
		let document = parse_markdown(
			"---
title: \"Field Notes\"
author:
  - Ann Smith
  - Bob Jones
---

# Chapter

Text.
",
		);
		assert_eq!(document.title, "Field Notes");
		assert_eq!(document.author, "Ann Smith, Bob Jones");
		assert!(document.buffer.content.starts_with("Chapter"), "{:?}", document.buffer.content);
	}

	/// Most READMEs open with a level-one heading naming the project, which beats "README" as a title.
	#[test]
	fn an_opening_level_one_heading_is_the_title_when_there_is_no_front_matter() {
		assert_eq!(
			parse_markdown(
				"# Paperback

A reader.
"
			)
			.title,
			"Paperback"
		);
		assert_eq!(
			parse_markdown(
				"Intro.

# Later
"
			)
			.title,
			"formulas"
		);
		assert_eq!(
			parse_markdown(
				"## Section

Text.
"
			)
			.title,
			"formulas"
		);
	}

	#[test]
	fn front_matter_lists_and_quotes() {
		assert_eq!(front_matter_field("author: [Ann, 'Bob']", "author").as_deref(), Some("Ann, Bob"));
		assert_eq!(
			front_matter_field(
				"subtitle: x
title: ''",
				"title"
			),
			None
		);
		assert_eq!(front_matter("no front matter"), None);
	}
}
