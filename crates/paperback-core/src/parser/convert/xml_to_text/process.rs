use std::collections::HashSet;

use roxmltree::{Node, NodeType};

use super::XmlToText;
use crate::{
	document::{DocLen, DocPos},
	parser::{
		convert::{
			block_elements::is_block_element,
			format_spans::FormatKind,
			formula::{LinkFormula, formula_text, is_xml_formula, place_in_collapsed, xml_formula_fragment},
			image_text,
			layout_table::is_layout_table,
			line_builder::LineBuilder,
			list_style::ListStyle,
			table_text::table_render_bundle,
		},
		util::xml::collect_element_text,
	},
	types::{
		FormulaInfo, HeadingInfo, ImageInfo, LinkInfo, ListInfo, ListItemInfo, PageBreakInfo, SeparatorInfo, TableInfo,
	},
	util::text::{collapse_whitespace, format_list_item, remove_soft_hyphens, trim_string},
};

enum Step<'a, 'input> {
	Visit(Node<'a, 'input>),
	Close(&'a str),
}

impl XmlToText {
	/// Walked with a stack of what's left rather than by recursion, since a deeply nested document overflowed the main thread's stack on Windows.
	pub(super) fn process_node(&mut self, root: Node<'_, '_>) {
		let mut pending = vec![Step::Visit(root)];
		while let Some(step) = pending.pop() {
			let node = match step {
				Step::Visit(node) => node,
				Step::Close(tag_name) => {
					self.handle_element_closing_xml(tag_name);
					continue;
				}
			};
			match node.node_type() {
				NodeType::Element => {
					let tag_name = node.tag_name().name();
					if Self::is_ignored_element(tag_name) {
						continue;
					}
					if let Some(target) = self.position_watch
						&& self.in_body
						&& self.text.get_current_text_position() <= target
					{
						self.watched_byte_offset = Some(node.range().start);
					}
					let skip_children = self.handle_element_opening_xml(tag_name, node);
					self.handle_heading_xml(tag_name, node);
					pending.push(Step::Close(tag_name));
					if !skip_children {
						pending.extend(node.children().rev().map(Step::Visit));
					}
				}
				NodeType::Text => self.process_text_node(node),
				_ => pending.extend(node.children().rev().map(Step::Visit)),
			}
		}
	}

	/// Headings, list items, tables and `<hr>` finalize the line while opening, moving the position past where the id was first captured.
	fn resync_id_position(&mut self, node: Node<'_, '_>, position: DocPos) {
		if self.in_body
			&& let Some(id) = node.attribute("id").or_else(|| node.attribute("name"))
		{
			self.id_positions.insert(id.to_string(), position);
		}
	}

	/// `<a>` and `<table>` don't recurse, so without this a DAISY SMIL `<par>` anchored to a child (a narrated `<em>` inside a link) loses its audio clip.
	/// Every id gets the container's start, since the skipped subtree's text is emitted as one run.
	fn record_descendant_ids(&mut self, node: Node<'_, '_>, position: DocPos) {
		if !self.in_body {
			return;
		}
		for descendant in node.descendants().skip(1) {
			if descendant.is_element()
				&& let Some(id) = descendant.attribute("id").or_else(|| descendant.attribute("name"))
			{
				self.id_positions.entry(id.to_string()).or_insert(position);
			}
		}
	}

	fn handle_element_opening_xml(&mut self, tag_name: &str, node: Node<'_, '_>) -> bool {
		let mut skip_children = false;
		if is_block_element(tag_name) {
			self.blocks.drop_break_at(self.text.get_current_text_position());
		}
		if self.in_body {
			self.blocks.open(tag_name, self.text.get_current_text_position());
		}
		// Before the tag handling below, which (notably for `<a>`) can push this element's text and shift the position past its start.
		if self.in_body
			&& let Some(id) = node.attribute("id").or_else(|| node.attribute("name"))
		{
			self.id_positions.insert(id.to_string(), self.text.get_current_text_position());
		}
		// A table laying out the page is read as the blocks in its cells, which the usual handling below does.
		if Self::tag_is(tag_name, "table") && !is_layout_table(node) {
			self.handle_table_xml(node);
			return true;
		}
		if is_xml_formula(node) {
			if self.in_body {
				self.handle_formula_xml(node);
			}
			return true;
		}
		if Self::tag_is(tag_name, "hr") && self.in_body {
			self.text.finalize_current_line();
			let offset = self.text.get_current_text_position();
			self.resync_id_position(node, offset);
			let line = LineBuilder::separator_line();
			self.text.push_str(line);
			self.text.finalize_current_line();
			self.separators.push(SeparatorInfo { offset, length: DocLen::of(line) });
			return true;
		}
		if Self::tag_is(tag_name, "pagenum") {
			let text = collapse_whitespace(&collect_element_text(node)).trim().to_string();
			self.page_breaks.push(PageBreakInfo { offset: self.text.get_current_text_position(), text });
			return true;
		}
		if Self::tag_is(tag_name, "section") {
			self.section_offsets.push(self.text.get_current_text_position());
		}
		if Self::tag_is(tag_name, "a") {
			let mut raw_link_text = String::new();
			let mut link_images = Vec::new();
			let mut link_formulas = Vec::new();
			Self::collect_link_content(
				node,
				&mut raw_link_text,
				&mut link_images,
				&mut link_formulas,
				&self.content_images,
			);
			let link_text = raw_link_text.trim();
			let trimmed_lead = raw_link_text.len() - raw_link_text.trim_start().len();
			if !link_text.is_empty() {
				let href = node.attribute("href").unwrap_or("").to_string();
				let processed_link_text = collapse_whitespace(link_text);
				let link_offset = self.text.get_current_text_position();
				// Found in the finished text, since collapsing its whitespace can move them.
				let mut searched = 0;
				for (image_text, mut info, is_figure) in link_images {
					let Some(found) = processed_link_text[searched..].find(&image_text) else { continue };
					let start = searched + found;
					info.offset = link_offset + DocLen::of(&processed_link_text[..start]);
					searched = start + image_text.len();
					self.push_image(info, is_figure);
				}
				for formula in link_formulas {
					let raw_start = formula.raw_start.saturating_sub(trimmed_lead);
					let Some(start) = place_in_collapsed(link_text, raw_start, &processed_link_text, &formula.text)
					else {
						continue;
					};
					let offset = link_offset + DocLen::of(&processed_link_text[..start]);
					// Recorded before the link's own ids, which only fill ids not yet placed.
					for id in formula.ids {
						self.id_positions.insert(id, offset);
					}
					let length = DocLen::of(&formula.text);
					self.formulas.push(FormulaInfo { offset, text: formula.text, mathml: formula.mathml, length });
				}
				self.text.push_str(&processed_link_text);
				self.links.push(LinkInfo { offset: link_offset, text: processed_link_text, reference: href });
				self.record_descendant_ids(node, link_offset);
				skip_children = true;
			}
		} else if Self::tag_is(tag_name, "body")
			|| Self::tag_is(tag_name, "book")
			|| Self::tag_is(tag_name, "frontmatter")
			|| Self::tag_is(tag_name, "bodymatter")
			|| Self::tag_is(tag_name, "rearmatter")
		{
			self.in_body = true;
		} else if Self::tag_is(tag_name, "pre") {
			self.text.finalize_current_line();
			self.format_spans.open(&FormatKind::Preformatted, self.text.get_current_text_position());
			self.text.start_preserve_whitespace();
		} else if Self::tag_is(tag_name, "code") {
			// Code inside a <pre> is already marked by it.
			if !self.text.is_preserving_whitespace() {
				self.format_spans.open(&FormatKind::Code, self.text.get_current_text_position());
			}
			self.text.start_preserve_whitespace();
		} else if Self::tag_is(tag_name, "br") {
			let ends_text = !self.text.current_line().trim().is_empty();
			self.text.finalize_current_line();
			if !ends_text {
				// Two in a row leave a gap, which reads as a new paragraph.
				self.blocks.drop_break_at(self.text.get_current_text_position());
			} else if self.in_body {
				self.blocks.line_break(self.text.get_current_text_position());
			}
		} else if Self::tag_is(tag_name, "li") {
			self.handle_list_item_xml(node);
		} else if Self::tag_is(tag_name, "ul") || Self::tag_is(tag_name, "ol") || Self::tag_is(tag_name, "list") {
			self.handle_list_start_xml(tag_name, node);
		} else if Self::tag_is(tag_name, "b") || Self::tag_is(tag_name, "strong") {
			self.format_spans.open(&FormatKind::Bold, self.text.get_current_text_position());
		} else if Self::tag_is(tag_name, "i") || Self::tag_is(tag_name, "em") {
			self.format_spans.open(&FormatKind::Italic, self.text.get_current_text_position());
		} else if Self::tag_is(tag_name, "u") {
			self.format_spans.open(&FormatKind::Underline, self.text.get_current_text_position());
		} else if Self::tag_is(tag_name, "sup") {
			self.format_spans.open(&FormatKind::Superscript, self.text.get_current_text_position());
		} else if Self::tag_is(tag_name, "sub") {
			self.format_spans.open(&FormatKind::Subscript, self.text.get_current_text_position());
		}
		if self.in_body
			&& let Some((image_text, mut info, is_figure)) = Self::described_image(node, &self.content_images)
		{
			info.offset = self.text.get_current_text_position();
			self.text.push_str(&image_text);
			self.push_image(info, is_figure);
		}
		skip_children
	}

	/// Described images contribute their placeholders, so a link made of a picture is still a link.
	fn collect_link_content(
		node: Node<'_, '_>,
		text: &mut String,
		images: &mut Vec<(String, ImageInfo, bool)>,
		formulas: &mut Vec<LinkFormula>,
		content_images: &HashSet<String>,
	) {
		let mut pending: Vec<Node<'_, '_>> = node.children().rev().collect();
		while let Some(child) = pending.pop() {
			if let Some(child_text) = child.text().filter(|_| child.is_text()) {
				text.push_str(child_text);
			} else if is_xml_formula(child) {
				// Read as the formula it is, rather than as the bare text of its MathML elements.
				let mathml = xml_formula_fragment(child);
				if let Some(rendered) =
					formula_text(&mathml, child.attribute("alttext"), || collect_element_text(child))
				{
					let ids = child
						.descendants()
						.filter(Node::is_element)
						.filter_map(|node| node.attribute("id").or_else(|| node.attribute("name")).map(str::to_string))
						.collect();
					formulas.push(LinkFormula { raw_start: text.len(), text: rendered.clone(), mathml, ids });
					text.push_str(&rendered);
				}
			} else if let Some((image_text, info, is_figure)) = Self::described_image(child, content_images) {
				text.push_str(&image_text);
				images.push((image_text, info, is_figure));
			} else if child.is_element() && Self::tag_is(child.tag_name().name(), "br") {
				// A link is one run of text, so without this the words either side of the break would join.
				text.push(' ');
			} else {
				pending.extend(child.children().rev());
			}
		}
	}

	fn described_image(node: Node<'_, '_>, content_images: &HashSet<String>) -> Option<(String, ImageInfo, bool)> {
		if !node.is_element() {
			return None;
		}
		let tag_name = node.tag_name().name();
		let is_figure = Self::tag_is(tag_name, "figure");
		if !is_figure && !Self::tag_is(tag_name, "img") && !Self::tag_is(tag_name, "image") {
			return None;
		}
		let attribute = |name: &str| node.attribute(name).map(str::to_string);
		let mut description = image_text::description(&attribute);
		if description.is_empty() && is_figure {
			for child in node.children() {
				if child.is_element() && Self::tag_is(child.tag_name().name(), "figcaption") {
					description = collapse_whitespace(&collect_element_text(child));
					break;
				}
			}
		}
		// A figure with no caption says nothing itself: the picture inside it is announced instead.
		let source = Self::image_source(node);
		if description.is_empty() && (is_figure || image_text::is_decorative(&attribute, &source, content_images)) {
			return None;
		}
		let image_text = image_text::placeholder(is_figure, &description);
		let info = ImageInfo { offset: DocPos::ZERO, alt_text: description, length: DocLen::of(&image_text), source };
		Some((image_text, info, is_figure))
	}

	fn push_image(&mut self, info: ImageInfo, is_figure: bool) {
		if is_figure {
			self.figures.push(info);
		} else {
			self.images.push(info);
		}
	}

	fn handle_formula_xml(&mut self, node: Node<'_, '_>) {
		let mathml = xml_formula_fragment(node);
		let Some(rendered) = formula_text(&mathml, node.attribute("alttext"), || collect_element_text(node)) else {
			return;
		};
		let block = node.attribute("display") == Some("block");
		if block {
			self.text.finalize_current_line();
		}
		let offset = self.text.get_current_text_position();
		self.resync_id_position(node, offset);
		self.record_descendant_ids(node, offset);
		let length = DocLen::of(&rendered);
		self.text.push_str(&rendered);
		if block {
			self.text.finalize_current_line();
		}
		self.formulas.push(FormulaInfo { offset, text: rendered, mathml, length });
	}

	fn handle_table_xml(&mut self, node: Node<'_, '_>) {
		self.text.finalize_current_line();
		let table_xml = node.document().input_text()[node.range()].to_string();
		let start_offset = self.text.get_current_text_position();
		self.resync_id_position(node, start_offset);
		self.record_descendant_ids(node, start_offset);
		// Lines are pushed verbatim so tab separators and empty cells survive whitespace collapsing.
		let render = table_render_bundle(&table_xml, self.render_tables_inline);
		for line in render.lines {
			self.text.push_finalized_line(&line);
		}
		// Over the table's start, which every id inside it was given above.
		for (id, offset) in render.ids {
			self.id_positions.insert(id, start_offset + offset);
		}
		for formula in render.formulas {
			let offset = start_offset + formula.offset;
			// Over the table's start and its cells.
			for id in formula.ids {
				self.id_positions.insert(id, offset);
			}
			let length = DocLen::of(&formula.text);
			self.formulas.push(FormulaInfo { offset, text: formula.text, mathml: formula.mathml, length });
		}
		let table_caption = render.caption;
		let length = render.length;
		self.tables.push(TableInfo { offset: start_offset, text: table_caption, html_content: table_xml, length });
	}

	fn handle_list_item_xml(&mut self, node: Node<'_, '_>) {
		self.text.finalize_current_line();
		self.resync_id_position(node, self.text.get_current_text_position());
		let li_text = collect_element_text(node);
		let offset = self.text.get_current_text_position();
		let mut number = None;
		let indent = usize::try_from(self.list_level).unwrap_or(0) * 2;
		self.text.push_str(&" ".repeat(indent));
		let bullet = if self.items_have_marks {
			String::new()
		} else if let Some(style) = self.list_style_stack.last_mut() {
			if style.ordered {
				let item_text = format_list_item(style.item_number, &style.list_type);
				number = Some(style.item_number);
				style.item_number += 1;
				format!("{item_text}. ")
			} else {
				format!("{} ", Self::get_bullet_for_level(self.list_level))
			}
		} else {
			format!("{} ", Self::get_bullet_for_level(self.list_level))
		};
		self.text.push_str(&bullet);
		let prefix_length = self.text.get_current_text_position().since(offset);
		self.list_items.push(ListItemInfo { offset, level: self.list_level, text: li_text, prefix_length, number });
	}

	fn handle_list_start_xml(&mut self, tag_name: &str, node: Node<'_, '_>) {
		self.list_level += 1;
		let style = ListStyle::new(Self::tag_is(tag_name, "ol"), node.attribute("start"), node.attribute("type"));
		let opening_tag = style.opening_tag();
		self.list_style_stack.push(style);
		let mut item_count = 0;
		for child in node.children() {
			if child.node_type() == NodeType::Element && child.tag_name().name().eq_ignore_ascii_case("li") {
				item_count += 1;
			}
		}
		if item_count > 0 {
			self.text.finalize_current_line();
			let offset = self.text.get_current_text_position();
			self.resync_id_position(node, offset);
			self.open_lists.push(Some(self.lists.len()));
			self.lists.push(ListInfo { offset, item_count, length: DocLen::ZERO, opening_tag });
		} else {
			self.open_lists.push(None);
		}
	}

	fn handle_heading_xml(&mut self, tag_name: &str, node: Node<'_, '_>) {
		if self.in_body {
			let mut chars = tag_name.chars();
			if let (Some(h), Some(level_char)) = (chars.next(), chars.next())
				&& h.eq_ignore_ascii_case(&'h')
				&& level_char.is_ascii_digit()
			{
				let level = level_char as u8 - b'0';
				if (1..=6).contains(&level) {
					self.text.finalize_current_line();
					let heading_offset = self.text.get_current_text_position();
					self.resync_id_position(node, heading_offset);
					let text = collect_element_text(node);
					if !text.is_empty() {
						let normalized = trim_string(&collapse_whitespace(&text));
						if !normalized.is_empty() {
							self.headings.push(HeadingInfo {
								offset: heading_offset,
								level: i32::from(level),
								text: normalized,
							});
						}
					}
				}
			}
		}
	}

	fn handle_element_closing_xml(&mut self, tag_name: &str) {
		let is_pre = Self::tag_is(tag_name, "pre");
		if is_pre {
			self.text.finalize_current_line();
			self.text.stop_preserve_whitespace();
			self.format_spans.close(&FormatKind::Preformatted, self.text.get_current_text_position());
		} else {
			if is_block_element(tag_name) {
				self.text.finalize_current_line();
			}
			if Self::tag_is(tag_name, "code") {
				self.text.stop_preserve_whitespace();
				// After stopping, since the line will be collapsed and the position has to count it that way.
				if !self.text.is_preserving_whitespace() {
					self.format_spans.close(&FormatKind::Code, self.text.get_current_text_position());
				}
			} else if Self::tag_is(tag_name, "b") || Self::tag_is(tag_name, "strong") {
				self.format_spans.close(&FormatKind::Bold, self.text.get_current_text_position());
			} else if Self::tag_is(tag_name, "i") || Self::tag_is(tag_name, "em") {
				self.format_spans.close(&FormatKind::Italic, self.text.get_current_text_position());
			} else if Self::tag_is(tag_name, "u") {
				self.format_spans.close(&FormatKind::Underline, self.text.get_current_text_position());
			} else if Self::tag_is(tag_name, "sup") {
				self.format_spans.close(&FormatKind::Superscript, self.text.get_current_text_position());
			} else if Self::tag_is(tag_name, "sub") {
				self.format_spans.close(&FormatKind::Subscript, self.text.get_current_text_position());
			}
		}
		if Self::tag_is(tag_name, "ul") || Self::tag_is(tag_name, "ol") || Self::tag_is(tag_name, "list") {
			self.list_level = (self.list_level - 1).max(0);
			self.list_style_stack.pop();
			if let Some(open) = self.open_lists.pop().flatten() {
				self.text.finalize_current_line();
				let offset = self.lists[open].offset;
				self.lists[open].length = self.text.get_current_text_position().since(offset);
			}
		}
		if is_block_element(tag_name) || Self::tag_is(tag_name, "body") {
			self.blocks.drop_break_at(self.text.get_current_text_position());
		}
		self.blocks.close(tag_name, self.text.get_current_text_position());
	}

	fn process_text_node(&mut self, node: Node<'_, '_>) {
		if !self.in_body {
			return;
		}
		if let Some(text) = node.text() {
			if text.is_empty() {
				return;
			}
			let processed_text = remove_soft_hyphens(text.to_string());
			if self.text.is_preserving_whitespace() {
				self.text.push_str(&processed_text);
			} else {
				let mut collapsed = collapse_whitespace(&processed_text);
				if self.text.current_line().is_empty() {
					collapsed = collapsed.trim_start().to_string();
				} else if self.text.current_line().ends_with(' ') && collapsed.starts_with(' ') {
					collapsed.remove(0);
				}
				if !collapsed.is_empty() {
					self.text.push_str(&collapsed);
				}
			}
		}
	}

	fn is_ignored_element(tag_name: &str) -> bool {
		["script", "style", "noscript", "iframe", "object", "embed"].iter().any(|t| Self::tag_is(tag_name, t))
	}

	/// SVG and FB2 put `href` in the `xlink` namespace, so the attribute is matched by local name.
	fn image_source(node: Node<'_, '_>) -> String {
		node.descendants()
			.filter(Node::is_element)
			.find_map(|descendant| {
				let tag_name = descendant.tag_name().name();
				let wanted = if Self::tag_is(tag_name, "img") {
					"src"
				} else if Self::tag_is(tag_name, "image") {
					"href"
				} else {
					return None;
				};
				descendant.attributes().find(|attribute| attribute.name() == wanted).map(|attribute| attribute.value())
			})
			.map(|source| source.trim().to_string())
			.unwrap_or_default()
	}

	const fn tag_is(tag_name: &str, expected: &str) -> bool {
		tag_name.eq_ignore_ascii_case(expected)
	}

	const fn get_bullet_for_level(level: i32) -> &'static str {
		match level {
			1 => "\u{2022}",
			2 => "\u{25E6}",
			_ => "-",
		}
	}
}
