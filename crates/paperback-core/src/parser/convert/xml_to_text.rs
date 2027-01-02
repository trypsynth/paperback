use std::collections::{HashMap, HashSet};

use roxmltree::{Document, ParsingOptions};

use super::{block_spans::BlockSpans, format_spans::FormatSpans, line_builder::LineBuilder, list_style::ListStyle};
use crate::{
	document::DocPos,
	parser::ConverterOutput,
	types::{
		BlockInfo, FormatInfo, FormulaInfo, HeadingInfo, ImageInfo, LinkInfo, ListInfo, ListItemInfo, PageBreakInfo,
		SeparatorInfo, TableInfo,
	},
};

#[derive(Default)]
pub struct XmlToText {
	text: LineBuilder,
	id_positions: HashMap<String, DocPos>,
	headings: Vec<HeadingInfo>,
	links: Vec<LinkInfo>,
	images: Vec<ImageInfo>,
	figures: Vec<ImageInfo>,
	tables: Vec<TableInfo>,
	formulas: Vec<FormulaInfo>,
	separators: Vec<SeparatorInfo>,
	page_breaks: Vec<PageBreakInfo>,
	lists: Vec<ListInfo>,
	list_items: Vec<ListItemInfo>,
	section_offsets: Vec<DocPos>,
	position_watch: Option<DocPos>,
	watched_byte_offset: Option<usize>,
	in_body: bool,
	list_level: i32,
	list_style_stack: Vec<ListStyle>,
	/// `None` marks an unrecorded list (no direct `<li>`), keeping the stack balanced so list lengths land on the right entries.
	open_lists: Vec<Option<usize>>,
	format_spans: FormatSpans,
	blocks: BlockSpans,
	/// A config flag, not parse state, so it survives `clear()`.
	render_tables_inline: bool,
	/// The sources of the pictures with an empty `alt` that the format measured as content, see [`image_text::is_decorative`]. Given per document, not parse state, so it survives `clear()`.
	content_images: HashSet<String>,
	/// Given per document too.
	items_have_marks: bool,
}

impl XmlToText {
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

	pub fn convert(&mut self, xml_content: &str) -> bool {
		match self.try_convert(xml_content) {
			Ok(()) => true,
			Err(e) => {
				tracing::warn!(error = %e, "failed to parse xml document");
				false
			}
		}
	}

	/// For a caller that has a fallback for malformed content and reports that itself.
	///
	/// # Errors
	///
	/// Returns the parse error when `xml_content` is not well-formed XML.
	pub fn try_convert(&mut self, xml_content: &str) -> Result<(), roxmltree::Error> {
		self.clear();
		let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
		let doc = Document::parse_with_options(xml_content, options)?;
		for child in doc.root().children() {
			self.process_node(child);
		}
		self.text.finalize_current_line();
		self.blocks.drop_break_at(self.text.get_current_text_position());
		tracing::debug!(bytes = xml_content.len(), chars = %self.text.get_current_text_position(), "converted xml document to text");
		Ok(())
	}

	#[must_use]
	pub fn get_text(&self) -> &str {
		self.text.get_text()
	}

	/// Moves the text out rather than copying a whole book, leaving the markers to read afterwards.
	pub fn take_text(&mut self) -> String {
		self.text.take_text()
	}

	pub fn find_anchor_byte_offset(&mut self, xml_content: &str, target_position: DocPos) -> Option<usize> {
		self.position_watch = Some(target_position);
		self.watched_byte_offset = None;
		let converted = self.convert(xml_content);
		self.position_watch = None;
		let result = self.watched_byte_offset.take();
		if converted { result } else { None }
	}

	#[must_use]
	pub const fn get_id_positions(&self) -> &HashMap<String, DocPos> {
		&self.id_positions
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
	pub fn get_images(&self) -> &[ImageInfo] {
		&self.images
	}

	#[must_use]
	pub fn get_page_breaks(&self) -> &[PageBreakInfo] {
		&self.page_breaks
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
	pub fn get_section_offsets(&self) -> &[DocPos] {
		&self.section_offsets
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
		self.page_breaks.clear();
		self.lists.clear();
		self.list_items.clear();
		self.section_offsets.clear();
		self.in_body = false;
		self.list_level = 0;
		self.list_style_stack.clear();
		self.open_lists.clear();
		self.format_spans.clear();
		self.blocks.clear();
	}
}

mod process;

#[must_use]
pub fn inject_anchor_at_position(xml_content: &str, target_position: DocPos, anchor_id: &str) -> Option<String> {
	let byte_offset = XmlToText::new().find_anchor_byte_offset(xml_content, target_position)?;
	let mut result = xml_content.to_string();
	result.insert_str(byte_offset, &format!("<span id=\"{anchor_id}\"></span>"));
	Some(result)
}

impl ConverterOutput for XmlToText {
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
