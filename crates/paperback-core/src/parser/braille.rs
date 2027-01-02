//! Braille that is ready to emboss, back-translated to print: Braille Ready Files (BRF), and the Portable Embosser Format (PEF) the DAISY Consortium defined.
//!
//! Both hold braille a translator already produced, wrapped to the embosser's line length and page height. The parser joins the wrapped lines back into paragraphs, back-translates each with the reader's braille table through louis-rs, and keeps a marker at the start of every embossed page.
mod bes;
mod bopf;
mod document;
mod english;
mod tables;

use std::{fs, ops::Range, path::Path};

use anyhow::{Context, Result, bail};
use braille_kit::{
	Page,
	ascii::BrailleAscii,
	brf,
	cell::BLANK,
	layout::{self, Layout},
	pef::Pef,
};
use louis::{Emphasis, TranslationOptions, Translator};
use rayon::prelude::*;

pub(crate) use self::{
	document::{back_translate_document, keep_braille_document},
	tables::{UNKNOWN_CELL, forward_translator, is_eight_dot},
};

/// Whether the book at `path` is read with a braille table a reader can choose for it alone: a Braille Ready File, a PEF book, or a BARD book's package.
#[must_use]
pub fn reads_with_a_braille_table(path: &str) -> bool {
	let extension = Path::new(path).extension().and_then(|extension| extension.to_str()).unwrap_or_default();
	["brf", "pef", "bopf"].iter().any(|known| extension.eq_ignore_ascii_case(known))
}
pub use self::{
	bes::BesParser,
	bopf::BopfParser,
	tables::{
		BrailleCode, BrailleTable, DEFAULT_TABLE, back_translator, braille_tables, chosen_six_dot_table, chosen_table,
		code_for_table, ebraille_tables, six_dot_tables, table_for_code, table_name,
	},
};
use crate::{
	document::{BrailleSource, DocLen, DocPos, Document, DocumentBuffer, Marker, MarkerType, ParserContext, TocItem},
	parser::{
		Parser,
		util::{path::extract_title_from_path, xml::read_xml_to_string},
	},
	t,
};

#[cfg(test)]
mod tests;

pub struct BrfParser;

impl Parser for BrfParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, table = context.braille_table, "parsing BRF file");
		let bytes =
			fs::read(&context.file_path).with_context(|| format!("Failed to open BRF file '{}'", context.file_path))?;
		// Programs other than braille translators have used `.brl` too, so one is read only if it looks like braille ASCII.
		if !Path::new(&context.file_path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("brf"))
			&& !brf::is_braille_ascii(&bytes)
		{
			bail!("'{}' isn't braille ASCII", context.file_path);
		}
		// One volume of a BARD book, opened on its own, is read with the table its book's package names.
		let named = if context.braille_table_fixed { None } else { bopf::table_beside(Path::new(&context.file_path)) };
		let chosen = named.unwrap_or(context.braille_table);
		let (translator, braille_ascii) = tables::back_translator(chosen)?;
		let pages = likeliest_pages(&bytes, &braille_ascii, &translator, chosen);
		let table =
			if named.is_some() || context.braille_table_fixed { chosen } else { english::table_for(&pages, chosen) };
		let translator = if table == chosen { translator } else { tables::back_translator(table)?.0 };
		let context = &ParserContext { braille_table: table, ..context.clone() };
		let buffer = back_translate(&pages, None, &translator, context);
		tracing::debug!(path = %context.file_path, table = context.braille_table, pages = pages.len(), "parsed BRF file");
		let mut document = Document::new().with_title(extract_title_from_path(&context.file_path));
		document.set_buffer(buffer);
		document.braille_source = Some(BrailleSource::read_with(table));
		Ok(document)
	}
}

/// The file's pages, read in the braille ASCII it was most likely written in: the table's own, or another its language is written in, as DAISY Pipeline writes Norwegian with.
fn likeliest_pages(bytes: &[u8], braille_ascii: &BrailleAscii, translator: &Translator, table: &str) -> Vec<Page> {
	let reading = brf::read_likeliest(bytes, braille_ascii, &tables::table_language(table), |paragraph| {
		translate_paragraph(translator, paragraph).text
	});
	if let Some(national) = reading.national {
		tracing::debug!(braille_ascii = national.name(), "read in another country's braille ASCII");
	}
	reading.pages
}

pub struct PefParser;

impl Parser for PefParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, table = context.braille_table, "parsing PEF file");
		let xml = read_xml_to_string(&context.file_path)
			.with_context(|| format!("Failed to open PEF file '{}'", context.file_path))?;
		let pef = match Pef::parse(&xml) {
			Ok(pef) => pef,
			Err(braille_kit::Error::NotPef) => bail!("'{}' is not a PEF document", context.file_path),
			Err(error) => return Err(anyhow::Error::new(error).context("Invalid PEF document")),
		};
		let volumes: Vec<Vec<Page>> = pef.volumes.iter().map(|volume| volume.pages().cloned().collect()).collect();
		let pages: Vec<Page> = volumes.iter().flatten().cloned().collect();
		let table = if context.braille_table_fixed {
			context.braille_table
		} else {
			english::table_for(&pages, context.braille_table)
		};
		let context = &ParserContext { braille_table: table, ..context.clone() };
		let (translator, _) = tables::back_translator(table)?;
		let buffer = back_translate(&pages, pef.line_width(), &translator, context);
		tracing::debug!(path = %context.file_path, table = context.braille_table, volumes = volumes.len(), pages = pages.len(), "parsed PEF file");
		let toc = if volumes.len() > 1 { volume_toc(&volumes, &buffer) } else { Vec::new() };
		let title = pef.dublin_core("title").map_or_else(|| extract_title_from_path(&context.file_path), str::to_owned);
		let mut document =
			Document::new().with_title(title).with_author(pef.dublin_core("creator").unwrap_or_default().to_owned());
		document.set_buffer(buffer);
		document.toc_items = toc;
		document.braille_source = Some(BrailleSource::read_with(table));
		Ok(document)
	}
}

/// Each volume's entry starts at its first page, which is where the page markers say it does.
fn volume_toc(volumes: &[Vec<Page>], buffer: &DocumentBuffer) -> Vec<TocItem> {
	let page_starts: Vec<_> = buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::PageBreak)
		.map(|marker| marker.position)
		.collect();
	let mut first_page = 0;
	let mut toc = Vec::new();
	for (index, pages) in volumes.iter().enumerate() {
		if let Some(&offset) = page_starts.get(first_page) {
			// TRANSLATORS: A table of contents entry for one volume of a braille book; {} is the volume's number
			toc.push(TocItem::new(t("Volume {}").replace("{}", &(index + 1).to_string()), String::new(), offset));
		}
		first_page += pages.len();
	}
	toc
}

/// The pages as print, a paragraph to a line, with a marker where each page begins. `line_width` is the cells a line holds when the file says, as a PEF does, and is otherwise measured from the lines.
fn back_translate(
	pages: &[Page],
	line_width: Option<usize>,
	translator: &Translator,
	context: &ParserContext,
) -> DocumentBuffer {
	let options = layout::Options::new().strip_running_heads(context.strip_running_text);
	let layout = Layout::with(pages, line_width.map_or(options, |width| options.line_width(width)));
	print_buffer(&layout, |paragraph| {
		if context.keep_braille { as_braille(paragraph) } else { translate_paragraph(translator, paragraph) }
	})
}

/// The layout's paragraphs, each as `translate` gives it, a paragraph to a line, with a marker where each page begins and over what the braille emphasizes.
fn print_buffer(layout: &Layout, translate: impl Fn(&str) -> Print + Sync) -> DocumentBuffer {
	let translated: Vec<Print> = layout.paragraphs.par_iter().map(|paragraph| translate(paragraph)).collect();
	let mut buffer = DocumentBuffer::new();
	let mut paragraph_starts = Vec::with_capacity(translated.len());
	for print in &translated {
		paragraph_starts.push(buffer.end());
		buffer.append(&print.text);
		buffer.append("\n");
	}
	for (index, start) in layout.page_starts.iter().enumerate() {
		let position = match *start {
			Some((paragraph, cell)) => {
				let print = &translated[paragraph];
				let offset = print.positions.get(cell).copied().unwrap_or_else(|| print.text.chars().count());
				paragraph_starts[paragraph] + DocLen::from_raw(offset)
			}
			None => buffer.end(),
		};
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position).with_text(format!("Page {}", index + 1)));
	}
	for &heading in &layout.headings {
		let marker = Marker::new(MarkerType::Heading1, paragraph_starts[heading]);
		buffer.add_marker(marker.with_level(1).with_text(translated[heading].text.clone()));
	}
	for (print, &start) in translated.iter().zip(&paragraph_starts) {
		for marker in print.emphasis_markers(start) {
			buffer.add_marker(marker);
		}
	}
	buffer
}

/// A stretch of braille as print.
#[derive(Debug, Default)]
pub(crate) struct Print {
	/// The print.
	text: String,
	/// For each cell of the braille, where its print begins in `text`.
	positions: Vec<usize>,
	/// The characters of `text` the braille's indicators make bold, italic, or underlined, as `Bold`, `Italic`, and `Underline` markers mark them.
	emphasis: Vec<(MarkerType, Range<usize>)>,
}

impl Print {
	/// A marker over each stretch of emphasis, for the print placed at `start` in a document.
	fn emphasis_markers(&self, start: DocPos) -> impl Iterator<Item = Marker> + '_ {
		self.emphasis.iter().map(move |(kind, range)| {
			Marker::new(*kind, start + DocLen::from_raw(range.start)).with_length(DocLen::from_raw(range.len()))
		})
	}
}

/// The paragraph as its cells, with each blank cell a space so the text wraps and moves by word as print does; a braille display shows a space as a blank cell. The emphasis indicators stay in the braille, so nothing is marked.
fn as_braille(paragraph: &str) -> Print {
	let text: String = paragraph.chars().map(|cell| if cell == BLANK { ' ' } else { cell }).collect();
	let positions = (0..text.chars().count()).collect();
	Print { text, positions, emphasis: Vec::new() }
}

/// The paragraph's print, where each of its cells' print begins, and what its braille emphasizes.
fn translate_paragraph(translator: &Translator, paragraph: &str) -> Print {
	let result = translator.translate_with_options(paragraph, &TranslationOptions::default());
	Print {
		text: result.output().to_owned(),
		positions: result.output_positions().to_vec(),
		emphasis: result.emphasis().map(emphasis).unwrap_or_default(),
	}
}

/// The stretches of print a back-translation emphasizes that Paperback can show. Tables name their emphasis classes, and nearly all of them call these three `bold`, `italic`, and `underline`. The rest, such as UEB's script and transcriber-defined typeforms, have no print equivalent, so they are left out.
fn emphasis(emphasis: &Emphasis) -> Vec<(MarkerType, Range<usize>)> {
	emphasis
		.spans()
		.iter()
		.filter_map(|span| {
			let kind = match span.class() {
				"bold" => MarkerType::Bold,
				"italic" => MarkerType::Italic,
				"underline" => MarkerType::Underline,
				_ => return None,
			};
			Some((kind, span.range()))
		})
		.collect()
}
