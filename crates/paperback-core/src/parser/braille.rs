//! Braille that is ready to emboss, back-translated to print: Braille Ready Files (BRF), and the Portable Embosser Format (PEF) the DAISY Consortium defined.
//!
//! Both hold braille a translator already produced, wrapped to the embosser's line length and page height. The parser joins the wrapped lines back into paragraphs, back-translates each with the reader's braille table through louis-rs, and keeps a marker at the start of every embossed page.
mod bes;
mod bopf;
mod document;
mod tables;

use std::{fs, path::Path};

use anyhow::{Context, Result, bail};
use braille_kit::{Page, ascii::BrailleAscii, brf, cell::BLANK, layout::Layout, pef::Pef};
use louis::{TranslationOptions, Translator};
use rayon::prelude::*;

pub(crate) use self::document::{back_translate_document, keep_braille_document};
pub use self::{
	bes::BesParser,
	bopf::BopfParser,
	tables::{
		BrailleCode, BrailleTable, DEFAULT_TABLE, back_translator, braille_tables, chosen_table, table_for_code,
		table_name,
	},
};
use crate::{
	document::{DocLen, Document, DocumentBuffer, Marker, MarkerType, ParserContext, TocItem},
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
		let mut bytes =
			fs::read(&context.file_path).with_context(|| format!("Failed to open BRF file '{}'", context.file_path))?;
		// DOS programs ended a file with Ctrl+Z, and CP/M ones padded its last record with them.
		if let Some(end) = bytes.iter().position(|&byte| byte == 0x1a) {
			bytes.truncate(end);
		}
		// Programs other than braille translators have used `.brl` too, so one is read only if it looks like braille ASCII.
		if !Path::new(&context.file_path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("brf"))
			&& !looks_like_braille_ascii(&bytes)
		{
			bail!("'{}' isn't braille ASCII", context.file_path);
		}
		// One volume of a BARD book, opened on its own, is read with the table its book's package names.
		let table = bopf::table_beside(Path::new(&context.file_path)).unwrap_or(context.braille_table);
		let context = &ParserContext { braille_table: table, ..context.clone() };
		let (translator, braille_ascii) = tables::back_translator(table)?;
		let pages = likeliest_pages(&bytes, &braille_ascii, &translator, table);
		let buffer = back_translate(&pages, &translator, context);
		tracing::debug!(path = %context.file_path, pages = pages.len(), "parsed BRF file");
		let mut document = Document::new().with_title(extract_title_from_path(&context.file_path));
		document.set_buffer(buffer);
		Ok(document)
	}
}

/// Whether `bytes` could be braille ASCII: text, with no control characters but those that end lines and pages, and tabs. Bytes past ASCII are let through, as some countries' braille ASCII uses them.
fn looks_like_braille_ascii(bytes: &[u8]) -> bool {
	let controls =
		bytes.iter().filter(|&&byte| byte < 0x20 && !matches!(byte, b'\t' | b'\n' | b'\x0c' | b'\r')).count();
	!bytes.is_empty() && !bytes.contains(&0) && controls * 100 <= bytes.len()
}

/// The file's pages, read in the braille ASCII it was most likely written in: the table's own, or another its language is written in, as DAISY Pipeline writes Norwegian with.
fn likeliest_pages(bytes: &[u8], braille_ascii: &BrailleAscii, translator: &Translator, table: &str) -> Vec<Page> {
	let reading = brf::read_likeliest(bytes, braille_ascii, &tables::table_language(table), |paragraph| {
		translate_paragraph(translator, paragraph).0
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
		let (translator, _) = tables::back_translator(context.braille_table)?;
		let buffer = back_translate(&pages, &translator, context);
		tracing::debug!(path = %context.file_path, volumes = volumes.len(), pages = pages.len(), "parsed PEF file");
		let toc = if volumes.len() > 1 { volume_toc(&volumes, &buffer) } else { Vec::new() };
		let title = pef.dublin_core("title").map_or_else(|| extract_title_from_path(&context.file_path), str::to_owned);
		let mut document =
			Document::new().with_title(title).with_author(pef.dublin_core("creator").unwrap_or_default().to_owned());
		document.set_buffer(buffer);
		document.toc_items = toc;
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

/// The pages as print, a paragraph to a line, with a marker where each page begins.
fn back_translate(pages: &[Page], translator: &Translator, context: &ParserContext) -> DocumentBuffer {
	let layout = Layout::of(pages, context.strip_running_text);
	print_buffer(&layout, |paragraph| {
		if context.keep_braille { as_braille(paragraph) } else { translate_paragraph(translator, paragraph) }
	})
}

/// The layout's paragraphs, each as `translate` gives it, a paragraph to a line, with a marker where each page begins. `translate` returns the paragraph's text and, for each of its cells, where that cell's text begins.
fn print_buffer(layout: &Layout, translate: impl Fn(&str) -> (String, Vec<usize>) + Sync) -> DocumentBuffer {
	let translated: Vec<(String, Vec<usize>)> =
		layout.paragraphs.par_iter().map(|paragraph| translate(paragraph)).collect();
	let mut buffer = DocumentBuffer::new();
	let mut paragraph_starts = Vec::with_capacity(translated.len());
	for (text, _) in &translated {
		paragraph_starts.push(buffer.end());
		buffer.append(text);
		buffer.append("\n");
	}
	for (index, start) in layout.page_starts.iter().enumerate() {
		let position = match *start {
			Some((paragraph, cell)) => {
				let (text, positions) = &translated[paragraph];
				let offset = positions.get(cell).copied().unwrap_or_else(|| text.chars().count());
				paragraph_starts[paragraph] + DocLen::from_raw(offset)
			}
			None => buffer.end(),
		};
		buffer.add_marker(Marker::new(MarkerType::PageBreak, position).with_text(format!("Page {}", index + 1)));
	}
	for &heading in &layout.headings {
		let marker = Marker::new(MarkerType::Heading1, paragraph_starts[heading]);
		buffer.add_marker(marker.with_level(1).with_text(translated[heading].0.clone()));
	}
	buffer
}

/// The paragraph as its cells, with each blank cell a space so the text wraps and moves by word as print does; a braille display shows a space as a blank cell.
fn as_braille(paragraph: &str) -> (String, Vec<usize>) {
	let text: String = paragraph.chars().map(|cell| if cell == BLANK { ' ' } else { cell }).collect();
	let positions = (0..text.chars().count()).collect();
	(text, positions)
}

/// The paragraph's print, and for each of its cells where that cell's print begins.
fn translate_paragraph(translator: &Translator, paragraph: &str) -> (String, Vec<usize>) {
	let result = translator.translate_with_options(paragraph, &TranslationOptions::default());
	(result.output().to_owned(), result.output_positions().to_vec())
}
