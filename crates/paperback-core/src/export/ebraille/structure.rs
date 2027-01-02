//! What a document is made of, read from the HTML it renders as, which has already untangled the spans and blocks that cross in it.
use std::{collections::HashMap, mem, slice};

use ego_tree::NodeRef;
use scraper::{Html, Node, Selector, node::Element};

use crate::{
	export::{brf::is_rule, html::PAGE_ROLE},
	parser::is_external_url,
};

/// Elements that are blocks of their own, or hold them.
#[rustfmt::skip]
const BLOCKS: [&str; 34] = [
	"address", "article", "aside", "blockquote", "center", "dd", "details", "div", "dl", "dt", "fieldset", "figcaption",
	"figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr", "li", "main", "menu", "nav", "ol",
	"p", "pre", "section", "summary", "table", "ul",
];

/// Blocks that are more than their text or the blocks in them.
const WITH_MEANING: [&str; 10] = ["aside", "blockquote", "dl", "figure", "li", "menu", "ol", "pre", "table", "ul"];

const UNREAD: [&str; 5] = ["head", "script", "style", "template", "title"];

#[derive(Debug)]
pub(super) struct Block {
	pub(super) tag: Tag,
	/// Blocks are numbered in reading order, for links to lead to.
	pub(super) number: usize,
	pub(super) content: Vec<Content>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Tag {
	Paragraph,
	Heading(u8),
	/// An element that needs nothing said about it but its name.
	Plain(&'static str),
	Cell {
		/// The `scope` of a heading.
		heading: Option<&'static str>,
		/// `colspan` and `rowspan`, where the cell has more than one.
		spans: Vec<(&'static str, u16)>,
	},
	Preformatted,
	Rule,
	/// A page that starts between blocks.
	Page(Page),
}

#[derive(Debug)]
pub(super) enum Content {
	Block(Block),
	Inline(Inline),
}

#[derive(Debug)]
pub(super) enum Inline {
	Text(String),
	Break,
	Page(Page),
	Styled(Style, Vec<Self>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Page {
	pub(super) name: String,
	/// How many pages start before it.
	pub(super) index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Style {
	Bold,
	Italic,
	Underline,
	Link(Target),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Target {
	/// The `id` of an anchor.
	Anchor(String),
	Web(String),
}

#[derive(Debug, Default)]
pub(super) struct Structure {
	pub(super) blocks: Vec<Block>,
	/// The number of the block each anchor is in or before, by `id`.
	pub(super) anchors: HashMap<String, usize>,
}

pub(super) fn read(html: &str) -> Structure {
	let document = Html::parse_document(html);
	let mut reader = Reader::default();
	let body = Selector::parse("body").ok().and_then(|selector| document.select(&selector).next());
	let content = body.map(|body| reader.flow(*body, None)).unwrap_or_default();
	let blocks = content.into_iter().filter_map(|content| match content {
		Content::Block(block) => Some(block),
		Content::Inline(_) => None,
	});
	Structure { blocks: blocks.collect(), anchors: reader.anchors }
}

impl Structure {
	/// The number of the block that the anchor `id` leads to. One whose block had nothing in it leads to the next.
	pub(super) fn target(&self, id: &str, numbers: &[usize]) -> Option<usize> {
		let number = *self.anchors.get(id)?;
		numbers.get(numbers.partition_point(|&known| known < number)).or_else(|| numbers.last()).copied()
	}

	/// The numbers of the blocks there are, in order.
	pub(super) fn numbers(&self) -> Vec<usize> {
		fn add(block: &Block, numbers: &mut Vec<usize>) {
			if !matches!(block.tag, Tag::Page(_)) {
				numbers.push(block.number);
			}
			for content in &block.content {
				if let Content::Block(block) = content {
					add(block, numbers);
				}
			}
		}
		let mut numbers = Vec::new();
		for block in &self.blocks {
			add(block, &mut numbers);
		}
		numbers.sort_unstable();
		numbers
	}
}

fn is_blank(content: &[Inline]) -> bool {
	content.iter().all(|inline| match inline {
		Inline::Text(text) => text.trim().is_empty(),
		Inline::Break => true,
		Inline::Page(_) => false,
		Inline::Styled(_, inner) => is_blank(inner),
	})
}

fn text_of(content: &[Inline]) -> String {
	content
		.iter()
		.map(|inline| match inline {
			Inline::Text(text) => text.clone(),
			Inline::Break => "\n".to_owned(),
			Inline::Page(_) => String::new(),
			Inline::Styled(_, inner) => text_of(inner),
		})
		.collect()
}

/// The pages in content that has no text, or the content back.
fn only_pages(content: Vec<Inline>) -> Result<Vec<Page>, Vec<Inline>> {
	fn take(content: Vec<Inline>, pages: &mut Vec<Page>) {
		for inline in content {
			match inline {
				Inline::Page(page) => pages.push(page),
				Inline::Styled(_, inner) => take(inner, pages),
				Inline::Text(_) | Inline::Break => {}
			}
		}
	}
	if !text_of(&content).trim().is_empty() {
		return Err(content);
	}
	let mut pages = Vec::new();
	take(content, &mut pages);
	Ok(pages)
}

fn is_empty(content: &[Content]) -> bool {
	content.iter().all(|content| match content {
		Content::Block(_) => false,
		Content::Inline(inline) => is_blank(slice::from_ref(inline)),
	})
}

/// Whether anything in the element is a block, so that it isn't part of a line of text, whatever it is itself.
fn holds_blocks(node: NodeRef<Node>) -> bool {
	node.descendants().skip(1).any(|node| node.value().as_element().is_some_and(|element| is_block(element.name())))
}

fn is_block(name: &str) -> bool {
	BLOCKS.contains(&name)
}

#[derive(Default)]
struct Reader {
	anchors: HashMap<String, usize>,
	blocks: usize,
	pages: usize,
	/// The number of the last list made for items that had none around them, as a page cut out of a list has.
	loose_list: Option<usize>,
}

impl Reader {
	const fn next_number(&mut self) -> usize {
		let number = self.blocks;
		self.blocks += 1;
		number
	}

	/// What is in an element that holds blocks. Its loose text gets paragraphs of its own, unless the element is a block `owner` that holds text, such as a list item.
	fn flow(&mut self, node: NodeRef<Node>, owner: Option<usize>) -> Vec<Content> {
		let mut content = Vec::new();
		let mut loose = Vec::new();
		self.flow_into(node, owner, &mut content, &mut loose);
		self.end_loose(owner, &mut content, &mut loose);
		content
	}

	fn flow_into(
		&mut self,
		node: NodeRef<Node>,
		owner: Option<usize>,
		content: &mut Vec<Content>,
		loose: &mut Vec<Inline>,
	) {
		for child in node.children() {
			let Some(element) = child.value().as_element() else {
				self.inline(child, owner.unwrap_or(self.blocks), false, loose);
				continue;
			};
			let name = element.name();
			if is_block(name) {
				self.end_loose(owner, content, loose);
				self.block(child, element, owner, content);
			} else if holds_blocks(child) {
				// Such as a link around a heading, which would be a block in a line of text.
				self.flow_into(child, owner, content, loose);
			} else {
				self.inline(child, owner.unwrap_or(self.blocks), false, loose);
			}
		}
	}

	fn end_loose(&mut self, owner: Option<usize>, content: &mut Vec<Content>, loose: &mut Vec<Inline>) {
		let loose = mem::take(loose);
		if is_blank(&loose) {
			return;
		}
		if owner.is_some() {
			content.extend(loose.into_iter().map(Content::Inline));
		} else {
			let number = self.next_number();
			self.push_text(Tag::Paragraph, number, loose, content);
		}
	}

	/// Adds a block that is a line of text, if there is any.
	fn push_text(&mut self, tag: Tag, number: usize, mut inline: Vec<Inline>, content: &mut Vec<Content>) {
		if let Tag::Heading(_) = tag {
			inline = without_whole_emphasis(inline);
		}
		match only_pages(inline) {
			Ok(pages) => {
				for page in pages {
					let number = self.next_number();
					content.push(Content::Block(Block { tag: Tag::Page(page), number, content: Vec::new() }));
				}
			}
			Err(inline) => {
				let is_rule = tag == Tag::Paragraph && is_rule(&text_of(&inline));
				let (tag, inline) = if is_rule { (Tag::Rule, Vec::new()) } else { (tag, inline) };
				let inline = inline.into_iter().map(Content::Inline).collect();
				content.push(Content::Block(Block { tag, number, content: inline }));
			}
		}
	}

	fn block(&mut self, node: NodeRef<Node>, element: &Element, owner: Option<usize>, content: &mut Vec<Content>) {
		let name = element.name();
		let heading = heading_level(name);
		if heading.is_none() && !WITH_MEANING.contains(&name) && holds_blocks(node) {
			let inner = self.flow(node, owner);
			content.extend(inner);
			return;
		}
		let number = self.next_number();
		let push = |tag: Tag, inner: Vec<Content>, content: &mut Vec<Content>| {
			if !is_empty(&inner) {
				content.push(Content::Block(Block { tag, number, content: inner }));
			}
		};
		match name {
			"hr" => content.push(Content::Block(Block { tag: Tag::Rule, number, content: Vec::new() })),
			"blockquote" | "aside" => {
				let inner = self.flow(node, None);
				push(Tag::Plain(if name == "aside" { "aside" } else { "blockquote" }), inner, content);
			}
			"ul" | "ol" | "menu" => {
				let items = self.list(node, number);
				push(Tag::Plain(if name == "ol" { "ol" } else { "ul" }), items, content);
			}
			"li" => {
				let item = self.flow(node, Some(number));
				if is_empty(&item) {
					return;
				}
				let item = Content::Block(Block { tag: Tag::Plain("li"), number: self.next_number(), content: item });
				match content.last_mut() {
					Some(Content::Block(list)) if Some(list.number) == self.loose_list => list.content.push(item),
					_ => {
						self.loose_list = Some(number);
						content.push(Content::Block(Block { tag: Tag::Plain("ul"), number, content: vec![item] }));
					}
				}
			}
			"table" => {
				let rows = self.table(node);
				push(Tag::Plain("table"), rows, content);
			}
			"dl" => {
				let parts = self.parts(node, &["dt", "dd"]);
				if is_glossary(&parts) {
					push(Tag::Plain("dl"), parts, content);
				} else {
					content.extend(parts.into_iter().map(without_part));
				}
			}
			"figure" => {
				let parts = self.parts(node, &["figcaption"]);
				let captions: Vec<usize> = (0..parts.len()).filter(|&at| is_part(&parts[at], "figcaption")).collect();
				if captions.is_empty() || captions == [0] || captions == [parts.len() - 1] {
					push(Tag::Plain("figure"), parts, content);
				} else {
					content.extend(parts.into_iter().map(without_part));
				}
			}
			"pre" => {
				let mut inline = Vec::new();
				self.inline_children(node, number, false, &mut inline);
				self.push_text(Tag::Preformatted, number, inline, content);
			}
			_ => {
				let mut inline = Vec::new();
				self.inline_children(node, number, false, &mut inline);
				self.push_text(heading.map_or(Tag::Paragraph, Tag::Heading), number, inline, content);
			}
		}
	}

	/// What is in a glossary or figure: its parts of these names, and anything else there as blocks.
	fn parts(&mut self, node: NodeRef<Node>, names: &[&'static str]) -> Vec<Content> {
		let mut content = Vec::new();
		let mut loose = Vec::new();
		for child in node.children() {
			let name = child.value().as_element().map(Element::name);
			if let Some(part) = names.iter().find(|part| name == Some(**part)) {
				self.end_loose(None, &mut content, &mut loose);
				let number = self.next_number();
				let inner = self.flow(child, Some(number));
				if !is_empty(&inner) {
					content.push(Content::Block(Block { tag: Tag::Plain(part), number, content: inner }));
				}
			} else if let Some(element) = child.value().as_element().filter(|element| is_block(element.name())) {
				self.end_loose(None, &mut content, &mut loose);
				self.block(child, element, None, &mut content);
			} else {
				self.inline(child, self.blocks, false, &mut loose);
			}
		}
		self.end_loose(None, &mut content, &mut loose);
		content
	}

	/// The items of a list, which holds nothing else: what is between them goes in the next one, and a list right after one goes in it.
	fn list(&mut self, node: NodeRef<Node>, number: usize) -> Vec<Content> {
		let mut items: Vec<Block> = Vec::new();
		let mut between = Vec::new();
		for child in node.children() {
			let Some(element) = child.value().as_element() else {
				self.inline(child, number, false, &mut between);
				continue;
			};
			if !is_block(element.name()) && !holds_blocks(child) {
				self.inline(child, self.blocks, false, &mut between);
				continue;
			}
			let is_list = ["ul", "ol", "menu"].contains(&element.name());
			let number = self.next_number();
			let inner = if is_list || element.name() != "li" {
				let mut inner = Vec::new();
				self.block(child, element, Some(number), &mut inner);
				inner
			} else {
				self.flow(child, Some(number))
			};
			if is_empty(&inner) {
				continue;
			}
			if is_list && let Some(last) = items.last_mut() {
				last.content.extend(inner);
				continue;
			}
			let mut content: Vec<Content> = Vec::new();
			if !is_blank(&between) {
				content.extend(mem::take(&mut between).into_iter().map(Content::Inline));
			}
			content.extend(inner);
			items.push(Block { tag: Tag::Plain("li"), number, content });
		}
		if !is_blank(&between) {
			let between = between.into_iter().map(Content::Inline);
			match items.last_mut() {
				Some(last) => last.content.extend(between),
				None => {
					items.push(Block { tag: Tag::Plain("li"), number: self.next_number(), content: between.collect() });
				}
			}
		}
		items.into_iter().map(Content::Block).collect()
	}

	/// The caption and rows of a table, or nothing when it has no text.
	fn table(&mut self, node: NodeRef<Node>) -> Vec<Content> {
		let mut content = Vec::new();
		let mut rows = Vec::new();
		for child in node.children() {
			match child.value().as_element().map(Element::name) {
				Some("caption") if content.is_empty() => {
					let number = self.next_number();
					let inner = self.flow(child, Some(number));
					if !is_empty(&inner) {
						content.push(Content::Block(Block { tag: Tag::Plain("caption"), number, content: inner }));
					}
				}
				Some("thead" | "tbody" | "tfoot") => {
					rows.extend(child.children().filter(|row| is_named(*row, "tr")));
				}
				Some("tr") => rows.push(child),
				_ => {}
			}
		}
		for (index, row) in rows.into_iter().enumerate() {
			let row_number = self.next_number();
			let mut cells = Vec::new();
			for cell in row.children() {
				let Some(element) = cell.value().as_element().filter(|cell| ["td", "th"].contains(&cell.name())) else {
					continue;
				};
				let number = self.next_number();
				let inner = self.flow(cell, Some(number));
				let heading = (element.name() == "th").then(|| match element.attr("scope") {
					Some("row" | "rowgroup") => "row",
					Some("col" | "colgroup") => "col",
					_ if index == 0 => "col",
					_ => "row",
				});
				let span = |name: &'static str| {
					let count = element.attr(name)?.trim().parse().ok()?;
					(2..=1000).contains(&count).then_some((name, count))
				};
				let spans = ["colspan", "rowspan"].into_iter().filter_map(span).collect();
				cells.push(Content::Block(Block { tag: Tag::Cell { heading, spans }, number, content: inner }));
			}
			if !cells.is_empty() {
				content.push(Content::Block(Block { tag: Tag::Plain("tr"), number: row_number, content: cells }));
			}
		}
		let has_text = |node: NodeRef<Node>| node.value().as_text().is_some_and(|text| !text.trim().is_empty());
		if node.descendants().any(has_text) { content } else { Vec::new() }
	}

	fn inline_children(&mut self, node: NodeRef<Node>, number: usize, in_link: bool, out: &mut Vec<Inline>) {
		for child in node.children() {
			self.inline(child, number, in_link, out);
		}
	}

	/// Part of a line of text, whose anchors lead to the block `number`.
	fn inline(&mut self, node: NodeRef<Node>, number: usize, in_link: bool, out: &mut Vec<Inline>) {
		let element = match node.value() {
			Node::Text(text) => {
				out.push(Inline::Text(text.to_string()));
				return;
			}
			Node::Element(element) => element,
			_ => return,
		};
		if let Some(id) = element.id() {
			self.anchors.entry(id.to_owned()).or_insert(number);
		}
		let style = match element.name() {
			name if UNREAD.contains(&name) => return,
			"br" => {
				out.push(Inline::Break);
				return;
			}
			"span" if element.attr("role") == Some(PAGE_ROLE) => {
				let name = element.attr("title").unwrap_or_default().to_owned();
				out.push(Inline::Page(Page { name, index: self.pages }));
				self.pages += 1;
				return;
			}
			"b" | "strong" => Some(Style::Bold),
			"i" | "em" => Some(Style::Italic),
			"u" => Some(Style::Underline),
			"a" if !in_link => element.attr("href").and_then(target).map(Style::Link),
			_ => None,
		};
		let in_link = in_link || matches!(style, Some(Style::Link(_)));
		let is_block = is_block(element.name());
		if is_block && !is_blank(out) {
			out.push(Inline::Break);
		}
		match style {
			Some(style) => {
				let mut inner = Vec::new();
				self.inline_children(node, number, in_link, &mut inner);
				out.push(Inline::Styled(style, inner));
			}
			None => self.inline_children(node, number, in_link, out),
		}
	}
}

fn target(href: &str) -> Option<Target> {
	let href = href.trim();
	if let Some(id) = href.strip_prefix('#') {
		return Some(Target::Anchor(id.to_owned()));
	}
	is_external_url(href).then(|| Target::Web(href.to_owned()))
}

fn heading_level(name: &str) -> Option<u8> {
	name.strip_prefix('h')?.parse().ok()
}

fn is_named(node: NodeRef<Node>, name: &str) -> bool {
	node.value().as_element().is_some_and(|element| element.name() == name)
}

fn is_part(content: &Content, name: &'static str) -> bool {
	matches!(content, Content::Block(block) if block.tag == Tag::Plain(name))
}

/// Whether terms and definitions alternate from a term to a definition, as they have to in a glossary.
fn is_glossary(parts: &[Content]) -> bool {
	let is_term = |part: &Content| is_part(part, "dt");
	parts.iter().all(|part| is_term(part) || is_part(part, "dd"))
		&& parts.first().is_some_and(is_term)
		&& !parts.last().is_some_and(is_term)
}

/// A term, definition, or caption that can't be one where it is, as a plain block.
fn without_part(content: Content) -> Content {
	match content {
		Content::Block(block) if matches!(block.tag, Tag::Plain("dt" | "dd" | "figcaption")) => {
			Content::Block(Block { tag: Tag::Plain("div"), ..block })
		}
		content => content,
	}
}

/// A heading is set apart already, so braille leaves out bold or italic over all of it.
fn without_whole_emphasis(mut content: Vec<Inline>) -> Vec<Inline> {
	loop {
		let text = |inline: &Inline| !is_blank(slice::from_ref(inline));
		let mut parts = content.iter().filter(|inline| text(inline));
		let (first, second) = (parts.next(), parts.next());
		if second.is_some() || !matches!(first, Some(Inline::Styled(Style::Bold | Style::Italic | Style::Underline, _)))
		{
			return content;
		}
		content = content
			.into_iter()
			.flat_map(|inline| match inline {
				Inline::Styled(Style::Bold | Style::Italic | Style::Underline, inner) => inner,
				inline => vec![inline],
			})
			.collect();
	}
}
