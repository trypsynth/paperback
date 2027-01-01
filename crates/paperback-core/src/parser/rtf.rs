use std::fs;

use anyhow::{Context, Result};
use rtf_parser::lexer::Lexer;

use crate::{
	document::{Document, DocumentBuffer, ParserContext},
	parser::{Parser, text::TextParser, util::path::extract_title_from_path},
	t,
	util::text::normalize_line_endings,
};

mod encoding;
mod escapes;
mod info;
mod tokens;

use encoding::{extract_codepage, extract_font_table};
use escapes::{escape_raw_bytes, normalize_escapes, normalize_wrapped_space_lines};
use tokens::extract_content_and_lead;

/// Plain text named `.rtf` is common in scanned and scene-released book collections, and the lexer's "Invalid last char" error makes it look corrupt rather than misnamed.
pub(super) fn looks_like_rtf(bytes: &[u8]) -> bool {
	let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
	let start = bytes.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(bytes.len());
	bytes[start..].starts_with(br"{\rtf")
}

/// An RTF document's text, formatting and page breaks, and what its info group names.
pub(super) struct RtfText {
	pub buffer: DocumentBuffer,
	pub title: Option<String>,
	pub author: Option<String>,
	/// The whitespace trimmed off the start of the text, such as the breaks of empty paragraphs before the first words.
	pub lead: String,
}

pub(super) fn rtf_to_buffer(bytes: &[u8]) -> Result<RtfText> {
	let content_str = escape_raw_bytes(bytes);
	// Some RTF files have garbage at the end
	let content_str = content_str.trim_end_matches(|c: char| c == '\0' || c.is_whitespace());
	let content_str = normalize_wrapped_space_lines(content_str);
	let encoding = extract_codepage(&content_str);
	tracing::debug!(encoding = %encoding.name(), "resolved rtf document encoding");
	let font_table = extract_font_table(&content_str, encoding);
	let content_str = normalize_escapes(&content_str, encoding, &font_table);
	// A bare \r (classic Mac) must become \n rather than vanish: dropping it from `\<CR>}`, a paragraph break before a closing brace, leaves the escaped brace `\}`.
	let content_str = normalize_line_endings(content_str);
	let tokens = Lexer::scan(&content_str).map_err(|e| {
		// TRANSLATORS: Error shown when an RTF document's tokens fail to parse; {} is the underlying lexer error
		anyhow::anyhow!(t("Failed to parse RTF document: {}").replace("{}", &e.to_string()))
	})?;
	let (buffer, lead) = extract_content_and_lead(&tokens);
	let (title, author) = info::title_and_author(&content_str);
	Ok(RtfText { buffer, title, author, lead })
}

pub struct RtfParser;

impl Parser for RtfParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing rtf document");
		let bytes =
			fs::read(&context.file_path).with_context(|| format!("Failed to open RTF file '{}'", context.file_path))?;
		if !looks_like_rtf(&bytes) {
			tracing::debug!(path = %context.file_path, "rtf file has no rtf header, routing to the text parser");
			return TextParser.parse(context);
		}
		let RtfText { buffer, title, author, .. } = rtf_to_buffer(&bytes).inspect_err(|e| {
			tracing::warn!(path = %context.file_path, error = %e, "failed to scan rtf document tokens");
		})?;
		let title = title.unwrap_or_else(|| extract_title_from_path(&context.file_path));
		let mut doc = Document::new().with_title(title).with_author(author.unwrap_or_default());
		doc.set_buffer(buffer);
		doc.has_loose_blank_lines = true;
		tracing::debug!(path = %context.file_path, "parsed rtf document successfully");
		Ok(doc)
	}
}

#[cfg(test)]
mod tests {
	use std::io::Write as _;

	use super::{looks_like_rtf, rtf_to_buffer};
	use crate::{
		display::{self, DisplaySettings},
		document::{DocPos, Document, MarkerType, ParserContext},
		parser::{Parser, rtf::RtfParser},
	};

	fn parse_rtf(rtf: &[u8]) -> Document {
		let mut file = tempfile::Builder::new().suffix(".rtf").tempfile().unwrap();
		file.write_all(rtf).unwrap();
		RtfParser.parse(&ParserContext::new(file.path().to_string_lossy().into_owned())).unwrap()
	}

	fn shown(rtf: &[u8], remove_blank_lines: bool) -> Document {
		let settings = DisplaySettings { remove_blank_lines, ..DisplaySettings::default() };
		display::build(&parse_rtf(rtf), &settings).expect("the document has blank lines to take out").0
	}

	#[test]
	fn rtf_is_recognised_past_a_bom_or_whitespace() {
		assert!(looks_like_rtf(br"{\rtf1\ansi hello}"));
		assert!(looks_like_rtf(b"\xEF\xBB\xBF{\\rtf1 x}"), "a byte order mark before the brace");
		assert!(looks_like_rtf(b"  \r\n{\\rtf1 x}"), "leading whitespace");
	}

	#[test]
	fn a_file_with_no_rtf_header_is_not_rtf() {
		assert!(!looks_like_rtf(b"JOB: A Comedy of Justice\r\nRobert A. Heinlein\r\n"));
		assert!(!looks_like_rtf(b""));
		assert!(!looks_like_rtf(b"   \r\n\t  "), "whitespace all the way to the end");
	}

	#[test]
	fn a_leading_brace_without_the_control_word_is_not_rtf() {
		assert!(!looks_like_rtf(br#"{"title": "not rtf"}"#));
		assert!(!looks_like_rtf(b"{"));
	}

	#[test]
	fn the_write_binary_magic_is_not_rtf() {
		assert!(!looks_like_rtf(b"\x31\xBE\x00\x00"));
	}

	#[test]
	fn thinning_blank_lines_keeps_formatting_on_its_words() {
		let rtf = br"{\rtf1\ansi\pard First paragraph.\par \par Second {\i paragraph.}\par \i0 \par \par  \par {\b Answers}\par \par {\b \par Third.}}";
		for (remove, content) in [
			(false, "First paragraph.\n\nSecond paragraph.\n\nAnswers\n\nThird."),
			(true, "First paragraph.\nSecond paragraph.\nAnswers\nThird."),
		] {
			let document = shown(rtf, remove);
			assert_eq!(document.buffer.content, content);
			let text_for = |kind| {
				document
					.buffer
					.markers
					.iter()
					.filter(|marker| marker.mtype == kind)
					.map(|marker| document.buffer.text(marker.position..marker.position + marker.length).trim())
					.collect::<Vec<_>>()
			};
			assert_eq!(text_for(MarkerType::Italic), ["paragraph."]);
			assert_eq!(text_for(MarkerType::Bold), ["Answers", "Third."]);
		}
	}

	#[test]
	fn page_break_on_a_removed_blank_line_lands_on_the_next_paragraph() {
		let document = shown(br"{\rtf1\ansi\pard First.\par \par \page \par Second.}", true);
		assert_eq!(document.buffer.content, "First.\nSecond.");
		let mut page_breaks: Vec<_> = document
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::PageBreak)
			.map(|marker| marker.position)
			.collect();
		page_breaks.sort();
		let second = DocPos::from_raw(document.buffer.content.find("Second.").unwrap());
		assert_eq!(page_breaks, [DocPos::ZERO, second]);
	}

	#[test]
	fn rtf_to_buffer_keeps_blank_lines_for_callers_that_count_them() {
		let rtf = br"{\rtf1\ansi\pard First.\par \par Second.}";
		assert_eq!(rtf_to_buffer(rtf).unwrap().buffer.content, "First.\n\nSecond.");
	}
}
