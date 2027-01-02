use std::collections::{HashMap, HashSet};

use bitflags::bitflags;
use scraper::Html;

use super::{
	block_spans::BlockSpans, format_spans::FormatSpans, formula::LinkFormula, line_builder::LineBuilder,
	list_style::ListStyle,
};
use crate::{
	document::DocPos,
	parser::ConverterOutput,
	types::{
		BlockInfo, FormatInfo, FormulaInfo, HeadingInfo, ImageInfo, LinkInfo, ListInfo, ListItemInfo, SeparatorInfo,
		TableInfo,
	},
};

bitflags! {
	#[derive(Default, Clone, Copy)]
	struct ProcessingFlags: u8 {
		const IN_BODY = 1;
		const IN_CODE = 4;
		const IN_LINK = 8;
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlSourceMode {
	NativeHtml,
	Markdown,
}

#[derive(Default)]
pub struct HtmlToText {
	text: LineBuilder,
	id_positions: HashMap<String, DocPos>,
	headings: Vec<HeadingInfo>,
	links: Vec<LinkInfo>,
	images: Vec<ImageInfo>,
	figures: Vec<ImageInfo>,
	tables: Vec<TableInfo>,
	formulas: Vec<FormulaInfo>,
	separators: Vec<SeparatorInfo>,
	lists: Vec<ListInfo>,
	list_items: Vec<ListItemInfo>,
	title: String,
	flags: ProcessingFlags,
	current_link_href: String,
	current_link_text: String,
	/// Placeholder in the link's text, info whose offset is still to be found, and whether it is a figure.
	current_link_images: Vec<(String, ImageInfo, bool)>,
	current_link_formulas: Vec<LinkFormula>,
	list_style_stack: Vec<ListStyle>,
	list_level: i32,
	/// `None` marks an unrecorded list (no direct `<li>`), keeping the stack balanced so list lengths land on the right entries.
	open_lists: Vec<Option<usize>>,
	link_start_pos: DocPos,
	format_spans: FormatSpans,
	blocks: BlockSpans,
	source_mode_markdown: bool,
	/// A config flag, not parse state, so it survives `clear()`.
	render_tables_inline: bool,
	/// The sources of the pictures with an empty `alt` that the format measured as content, see [`image_text::is_decorative`]. Given per document, not parse state, so it survives `clear()`.
	content_images: HashSet<String>,
	/// Given per document too.
	items_have_marks: bool,
}

impl HtmlToText {
	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn with_render_tables_inline(render_tables_inline: bool) -> Self {
		Self { render_tables_inline, ..Self::default() }
	}

	/// Shows the pictures with an empty `alt` whose sources are in `sources`, which the format measured as big enough to be content.
	#[must_use]
	pub fn with_content_images(mut self, sources: HashSet<String>) -> Self {
		self.content_images = sources;
		self
	}

	/// Adds no numbers or bullets to lists whose items have them in their text, as eBraille's do.
	#[must_use]
	pub const fn with_marked_items(mut self, items_have_marks: bool) -> Self {
		self.items_have_marks = items_have_marks;
		self
	}

	pub fn convert(&mut self, html_content: &str, mode: HtmlSourceMode) {
		self.clear();
		self.source_mode_markdown = mode == HtmlSourceMode::Markdown;
		let document = Html::parse_document(html_content);
		let root = document.tree.root();
		self.process_node(root, &document);
		self.text.finalize_current_line();
	}

	#[must_use]
	pub fn get_text(&self) -> &str {
		self.text.get_text()
	}

	/// Moves the text out rather than copying a whole book, leaving the markers to read afterwards.
	pub fn take_text(&mut self) -> String {
		self.text.take_text()
	}

	#[must_use]
	pub fn get_title(&self) -> &str {
		&self.title
	}

	#[must_use]
	pub fn get_headings(&self) -> &[HeadingInfo] {
		&self.headings
	}

	#[must_use]
	pub fn get_links(&self) -> &[LinkInfo] {
		&self.links
	}

	#[must_use]
	pub fn get_tables(&self) -> &[TableInfo] {
		&self.tables
	}

	#[must_use]
	pub fn get_formulas(&self) -> &[FormulaInfo] {
		&self.formulas
	}

	#[must_use]
	pub fn get_separators(&self) -> &[SeparatorInfo] {
		&self.separators
	}

	#[must_use]
	pub fn get_lists(&self) -> &[ListInfo] {
		&self.lists
	}

	#[must_use]
	pub fn get_list_items(&self) -> &[ListItemInfo] {
		&self.list_items
	}

	#[must_use]
	pub const fn get_id_positions(&self) -> &HashMap<String, DocPos> {
		&self.id_positions
	}

	#[must_use]
	pub fn get_bolds(&self) -> &[FormatInfo] {
		self.format_spans.bolds()
	}

	#[must_use]
	pub fn get_italics(&self) -> &[FormatInfo] {
		self.format_spans.italics()
	}

	#[must_use]
	pub fn get_underlines(&self) -> &[FormatInfo] {
		self.format_spans.underlines()
	}

	#[must_use]
	pub fn get_preformatted(&self) -> &[FormatInfo] {
		self.format_spans.preformatted()
	}

	#[must_use]
	pub fn get_code(&self) -> &[FormatInfo] {
		self.format_spans.code()
	}

	#[must_use]
	pub fn get_superscripts(&self) -> &[FormatInfo] {
		self.format_spans.superscripts()
	}

	#[must_use]
	pub fn get_subscripts(&self) -> &[FormatInfo] {
		self.format_spans.subscripts()
	}

	#[must_use]
	pub fn get_blocks(&self) -> &[BlockInfo] {
		self.blocks.spans()
	}

	pub fn clear(&mut self) {
		self.text.clear();
		self.id_positions.clear();
		self.headings.clear();
		self.links.clear();
		self.images.clear();
		self.figures.clear();
		self.tables.clear();
		self.formulas.clear();
		self.separators.clear();
		self.lists.clear();
		self.list_items.clear();
		self.title.clear();
		self.flags = ProcessingFlags::empty();
		self.current_link_href.clear();
		self.current_link_text.clear();
		self.current_link_images.clear();
		self.current_link_formulas.clear();
		self.list_style_stack.clear();
		self.list_level = 0;
		self.open_lists.clear();
		self.link_start_pos = DocPos::ZERO;
		self.format_spans.clear();
		self.blocks.clear();
	}
}

mod process;

impl ConverterOutput for HtmlToText {
	fn get_headings(&self) -> &[HeadingInfo] {
		&self.headings
	}
	fn get_links(&self) -> &[LinkInfo] {
		&self.links
	}
	fn get_images(&self) -> &[ImageInfo] {
		&self.images
	}
	fn get_figures(&self) -> &[ImageInfo] {
		&self.figures
	}
	fn get_tables(&self) -> &[TableInfo] {
		&self.tables
	}
	fn get_formulas(&self) -> &[FormulaInfo] {
		&self.formulas
	}
	fn get_separators(&self) -> &[SeparatorInfo] {
		&self.separators
	}
	fn get_lists(&self) -> &[ListInfo] {
		&self.lists
	}
	fn get_list_items(&self) -> &[ListItemInfo] {
		&self.list_items
	}
	fn get_bolds(&self) -> &[FormatInfo] {
		self.format_spans.bolds()
	}
	fn get_italics(&self) -> &[FormatInfo] {
		self.format_spans.italics()
	}
	fn get_underlines(&self) -> &[FormatInfo] {
		self.format_spans.underlines()
	}
	fn get_preformatted(&self) -> &[FormatInfo] {
		self.format_spans.preformatted()
	}
	fn get_code(&self) -> &[FormatInfo] {
		self.format_spans.code()
	}
	fn get_superscripts(&self) -> &[FormatInfo] {
		self.format_spans.superscripts()
	}
	fn get_subscripts(&self) -> &[FormatInfo] {
		self.format_spans.subscripts()
	}
	fn get_blocks(&self) -> &[BlockInfo] {
		self.blocks.spans()
	}
}

#[cfg(test)]
mod tests;
