use std::{collections::HashMap, path::Path, sync::OnceLock};

pub use paperback_formats::ParserFlags;
use serde::{Deserialize, Serialize};

use crate::{
	audio::AudioTimeline,
	parser::braille::{self, code_for_table},
	util::encoding::TextEncoding,
};

mod blank_lines;
mod buffer;
mod handle;
mod marker;
mod position;
mod rendition;
mod slice;
mod stats;
mod toc;

pub(crate) use blank_lines::move_past;
pub use buffer::{DocumentBuffer, Edit, PartSpan, ReplaceOutcome};
pub use handle::DocumentHandle;
pub(crate) use marker::format_marker_types;
pub use marker::{ContainerSpan, Marker, MarkerType, is_container_marker, is_heading_marker};
pub use position::{ContentBytePos, DocLen, DocPos};
pub(crate) use rendition::hash;
pub use rendition::{Rendition, RenditionPlace, Renditions, Stretch, rendition_beside};
pub use stats::DocumentStats;
pub use toc::TocItem;

#[derive(Debug, Clone)]
pub struct Document {
	pub title: String,
	pub author: String,
	pub buffer: DocumentBuffer,
	pub toc_items: Vec<TocItem>,
	pub id_positions: HashMap<String, DocPos>,
	pub spine_items: Vec<String>,
	pub manifest_items: HashMap<String, String>,
	pub(crate) stats: OnceLock<DocumentStats>,
	pub audio: Option<AudioTimeline>,
	/// The text only anchors audio (a zip of bare narration files), so read-aloud UIs navigate by time, as text units would have nothing to land on.
	pub audio_only: bool,
	/// Where the file says reading left off, as QRead's books keep it; used only until Paperback has a position of its own for the document.
	pub start_position: Option<DocPos>,
	/// Notes the reader made in the program the file comes from, as Kurzweil 1000's books keep them, each on the place it was made; taken into Paperback's own notes the first time the document is opened.
	pub notes: Vec<(DocPos, String)>,
	/// For a file that holds the document more than once, such as an EPUB with several translations.
	pub renditions: Option<Renditions>,
	/// Blank lines are only spacing, as in plain text and RTF, where writers often leave several in a row; the display step thins them out.
	pub(crate) has_loose_blank_lines: bool,
	/// For a file that holds the document in braille, whether it was read as braille or as print.
	pub(crate) braille_source: Option<BrailleSource>,
}

/// The braille a file is written in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct BrailleSource {
	/// The table it was read with, or would be.
	pub(crate) table: Option<&'static str>,
	/// The language, such as `en-Brai-US`, and braille system, such as `UEB grade2`, the file says it is in, as eBraille does.
	pub(crate) named: Option<(String, String)>,
}

impl BrailleSource {
	pub(crate) fn read_with(table: &'static str) -> Self {
		Self { table: Some(table), named: None }
	}

	/// The language and braille code, or `None` when the file doesn't name one and its table has none.
	pub(crate) fn code(&self) -> Option<(String, ebraille::BrailleCode)> {
		let named = self.named.as_ref().and_then(|(language, system)| Some((language.clone(), system.parse().ok()?)));
		named.or_else(|| {
			let code = code_for_table(self.table?)?;
			Some((code.language.clone(), code.system.parse().ok()?))
		})
	}
}

impl Document {
	#[must_use]
	pub fn new() -> Self {
		Self {
			title: String::new(),
			author: String::new(),
			buffer: DocumentBuffer::new(),
			toc_items: Vec::new(),
			id_positions: HashMap::new(),
			spine_items: Vec::new(),
			manifest_items: HashMap::new(),
			stats: OnceLock::new(),
			audio: None,
			audio_only: false,
			start_position: None,
			notes: Vec::new(),
			renditions: None,
			has_loose_blank_lines: false,
			braille_source: None,
		}
	}

	#[must_use]
	pub fn with_title(mut self, title: String) -> Self {
		self.title = title;
		self
	}

	#[must_use]
	pub fn with_author(mut self, author: String) -> Self {
		self.author = author;
		self
	}

	/// The one way to edit a document's text: everything holding a position into it moves along, the table of contents, the link targets, a recording's clips and the file's own reading position and notes as well as the markers, which are sorted again afterwards.
	pub fn replace_ranges(&mut self, edits: Vec<Edit>) -> ReplaceOutcome {
		let outcome = self.buffer.replace_ranges(edits);
		if outcome.is_empty() {
			return outcome;
		}
		for position in self.id_positions.values_mut() {
			*position = outcome.shift(*position);
		}
		if let Some(audio) = self.audio.as_mut() {
			audio.shift_positions(|position| outcome.shift(position));
		}
		self.start_position = self.start_position.map(|position| outcome.shift(position));
		for (position, _) in &mut self.notes {
			*position = outcome.shift(*position);
		}
		for position in self.renditions.iter_mut().flat_map(|renditions| renditions.places.iter_mut().flatten()) {
			*position = outcome.shift(*position);
		}
		// Left behind, every entry after a recognized page pointed into the text before it.
		let mut toc: Vec<&mut TocItem> = self.toc_items.iter_mut().collect();
		while let Some(item) = toc.pop() {
			item.offset = outcome.shift(item.offset);
			toc.extend(item.children.iter_mut());
		}
		self.buffer.markers.sort_by_key(|m| m.position);
		self.stats.take();
		outcome
	}

	pub fn set_buffer(&mut self, buffer: DocumentBuffer) {
		self.buffer = buffer;
		self.stats.take();
	}

	pub fn set_audio(&mut self, audio: AudioTimeline) {
		self.audio = Some(audio);
		self.stats.take();
	}

	/// Counted on first use rather than at open, since it is a pass over the whole text that only the word count and document info need.
	pub fn stats(&self) -> &DocumentStats {
		self.stats.get_or_init(|| {
			let mut stats = DocumentStats::from_text(&self.buffer.content);
			if let Some(audio) = &self.audio {
				stats.audio_file_count = audio.sources().len();
				stats.audio_total_duration_ms = audio.durations_are_known().then(|| audio.total_duration_ms());
			}
			stats
		})
	}
}

impl Default for Document {
	fn default() -> Self {
		Self::new()
	}
}

/// How a document laid out as pages, such as a PDF, is turned into reading order and paragraphs.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PageLayout {
	/// The document's own tags where it has them, otherwise the order it was drawn in, with wrapped lines joined.
	#[default]
	Automatic,
	/// For tags or a drawing order that jumps around the page: columns are found from where the text sits.
	Columns,
	/// As `Columns`, but every line kept apart, for code listings, poetry and clauses whose line breaks are the content.
	Lines,
	/// As `Automatic`, but every line kept apart: no columns are looked for, so a table whose cells wrap keeps each cell together,
	/// where reading by columns took its lines across the row and mixed the cells.
	DrawnLines,
}

impl PageLayout {
	pub const ALL: [Self; 4] = [Self::Automatic, Self::Columns, Self::Lines, Self::DrawnLines];

	#[must_use]
	pub const fn joins_lines(self) -> bool {
		matches!(self, Self::Automatic | Self::Columns)
	}

	#[must_use]
	pub const fn reads_by_columns(self) -> bool {
		matches!(self, Self::Columns | Self::Lines)
	}

	/// Whether the document at `path` is of a format read off laid-out pages, the only ones a page layout changes.
	#[must_use]
	pub fn applies_to(path: &str) -> bool {
		let extension = Path::new(path).extension().and_then(|extension| extension.to_str()).unwrap_or_default();
		[&paperback_formats::PDF, &paperback_formats::XPS]
			.iter()
			.any(|format| format.extensions.iter().any(|known| extension.eq_ignore_ascii_case(known)))
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseSettings {
	pub render_tables_inline: bool,
	pub page_layout: PageLayout,
	pub strip_running_text: bool,
	pub markdown_dollar_math: bool,
	/// The liblouis table Braille Ready Files and PEF books are back-translated with, one of [`crate::parser::braille::braille_tables`].
	pub braille_table: &'static str,
	/// The reader chose `braille_table` for this book, so neither the book's own word on its code nor how its braille looks changes it.
	pub braille_table_fixed: bool,
	/// Braille books keep their braille, as Unicode braille, for a reader on a braille display, whose screen reader would otherwise translate the print back into braille.
	pub keep_braille: bool,
	/// What the reader said this text document is in; `None` detects it.
	pub encoding: Option<TextEncoding>,
	/// Which of the document's renditions to read, by [`Rendition::path`]; `None`, or one it doesn't have or that can't be read, has one selected for `rendition_language`.
	pub rendition: Option<String>,
	/// The reader's, as a language tag or locale name.
	pub rendition_language: Option<String>,
}

impl Default for ParseSettings {
	fn default() -> Self {
		Self {
			render_tables_inline: true,
			page_layout: PageLayout::Automatic,
			strip_running_text: true,
			markdown_dollar_math: true,
			braille_table: braille::DEFAULT_TABLE,
			braille_table_fixed: false,
			keep_braille: false,
			encoding: None,
			rendition: None,
			rendition_language: None,
		}
	}
}

#[derive(Debug, Clone)]
pub struct ParserContext {
	pub file_path: String,
	pub password: Option<String>,
	pub forced_extension: Option<String>,
	pub render_tables_inline: bool,
	pub page_layout: PageLayout,
	/// A judgement, not a fact: a line repeating on four or more pages can be the tail of a sentence that falls at a page break.
	pub strip_running_text: bool,
	/// Off is for dollars that are not math, such as `$HOME/bin:$PATH` in a README, since Markdown can't say which the writer meant.
	pub markdown_dollar_math: bool,
	/// Still read when `keep_braille` is on, since it says which braille ASCII a BRF is written in.
	pub braille_table: &'static str,
	pub braille_table_fixed: bool,
	pub keep_braille: bool,
	pub encoding: Option<TextEncoding>,
	pub rendition: Option<String>,
	pub rendition_language: Option<String>,
}

impl ParserContext {
	#[must_use]
	pub fn new(file_path: String) -> Self {
		Self {
			file_path,
			password: None,
			forced_extension: None,
			render_tables_inline: true,
			page_layout: PageLayout::Automatic,
			strip_running_text: true,
			markdown_dollar_math: true,
			braille_table: braille::DEFAULT_TABLE,
			braille_table_fixed: false,
			keep_braille: false,
			encoding: None,
			rendition: None,
			rendition_language: None,
		}
	}

	#[must_use]
	pub fn with_password(mut self, password: String) -> Self {
		self.password = Some(password);
		self
	}

	#[must_use]
	pub const fn with_strip_running_text(mut self, strip: bool) -> Self {
		self.strip_running_text = strip;
		self
	}

	#[must_use]
	pub fn with_forced_extension(mut self, extension: String) -> Self {
		self.forced_extension = Some(extension);
		self
	}

	#[must_use]
	pub const fn with_render_tables_inline(mut self, value: bool) -> Self {
		self.render_tables_inline = value;
		self
	}

	#[must_use]
	pub const fn with_page_layout(mut self, layout: PageLayout) -> Self {
		self.page_layout = layout;
		self
	}

	#[must_use]
	pub const fn with_braille_table(mut self, table: &'static str) -> Self {
		self.braille_table = table;
		self
	}

	/// The table given is the reader's choice for this book, so it is kept whatever the book says or looks to be in.
	#[must_use]
	pub const fn with_braille_table_fixed(mut self, fixed: bool) -> Self {
		self.braille_table_fixed = fixed;
		self
	}

	#[must_use]
	pub const fn with_keep_braille(mut self, keep: bool) -> Self {
		self.keep_braille = keep;
		self
	}

	#[must_use]
	pub const fn with_encoding(mut self, encoding: Option<TextEncoding>) -> Self {
		self.encoding = encoding;
		self
	}

	#[must_use]
	pub fn with_parse_settings(mut self, settings: ParseSettings) -> Self {
		self.render_tables_inline = settings.render_tables_inline;
		self.page_layout = settings.page_layout;
		self.strip_running_text = settings.strip_running_text;
		self.markdown_dollar_math = settings.markdown_dollar_math;
		self.braille_table = settings.braille_table;
		self.braille_table_fixed = settings.braille_table_fixed;
		self.keep_braille = settings.keep_braille;
		self.encoding = settings.encoding;
		self.rendition = settings.rendition;
		self.rendition_language = settings.rendition_language;
		self
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::audio::{AudioLocation, AudioTimelineBuilder};

	#[test]
	fn document_stats_uses_buffer_content() {
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("one two".to_string()));
		assert_eq!(doc.stats().word_count, 2);
		assert_eq!(doc.stats().line_count, 1);
		assert_eq!(doc.stats().audio_file_count, 0);
		assert_eq!(doc.stats().audio_total_duration_ms, None);
	}

	#[test]
	fn document_stats_folds_in_audio_file_count_and_duration() {
		let mut builder = AudioTimelineBuilder::new();
		let source0 = builder.add_source(AudioLocation::File("a.mp3".to_string()), Some(2000));
		let source1 = builder.add_source(AudioLocation::File("b.mp3".to_string()), Some(3000));
		builder.add_clip(source0, 0, 2000, 0.into(), 1.into());
		builder.add_clip(source1, 0, 3000, 1.into(), 2.into());
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("a b".to_string()));
		doc.set_audio(builder.build());
		assert_eq!(doc.stats().audio_file_count, 2);
		assert_eq!(doc.stats().audio_total_duration_ms, Some(5000));
	}

	#[test]
	fn document_stats_has_no_audio_duration_when_a_file_length_is_unknown() {
		let mut builder = AudioTimelineBuilder::new();
		let source0 = builder.add_source(AudioLocation::File("a.mp3".to_string()), Some(2000));
		let source1 = builder.add_source(AudioLocation::File("b.mp3".to_string()), None);
		builder.add_clip(source0, 0, 2000, 0.into(), 1.into());
		builder.add_clip(source1, 0, 3000, 1.into(), 2.into());
		let mut doc = Document::new();
		doc.set_buffer(DocumentBuffer::with_content("a b".to_string()));
		doc.set_audio(builder.build());
		assert_eq!(doc.stats().audio_file_count, 2);
		assert_eq!(doc.stats().audio_total_duration_ms, None);
	}

	#[test]
	fn parser_context_builder_sets_optional_fields() {
		let context = ParserContext::new("book.epub".to_string())
			.with_password("secret".to_string())
			.with_forced_extension("txt".to_string());
		assert_eq!(context.file_path, "book.epub");
		assert_eq!(context.password.as_deref(), Some("secret"));
		assert_eq!(context.forced_extension.as_deref(), Some("txt"));
	}

	#[test]
	fn a_page_layout_applies_only_to_documents_laid_out_as_pages() {
		assert!(PageLayout::applies_to("/books/Pattern.PDF"));
		assert!(PageLayout::applies_to("report.oxps"));
		assert!(!PageLayout::applies_to("novel.epub"));
		assert!(!PageLayout::applies_to("no extension"));
	}

	#[test]
	fn parse_settings_reach_the_parser_context() {
		let settings = ParseSettings { strip_running_text: false, ..ParseSettings::default() };
		let context = ParserContext::new("book.pdf".to_string()).with_parse_settings(settings);
		assert!(!context.strip_running_text);
		assert!(context.render_tables_inline);
		assert_eq!(context.page_layout, PageLayout::Automatic);
		assert!(context.markdown_dollar_math);
	}
}
