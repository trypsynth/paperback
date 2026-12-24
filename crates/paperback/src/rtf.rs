//! `RichEdit` parses text starting with `{\rtf` in one shot, far cheaper than one `SetStyle` call per span on documents with thousands of them.

use std::{borrow::Cow, fmt::Write as _};

use paperback_core::{document::DocPos, session::ParagraphFormat};

use crate::text_format::{FormatSegment, heading_point_size, heading_space};

/// `RichEdit` silently drops U+FFF9..=U+FFFF (found by sweeping the whole BMP through `EM_STREAMIN`), shifting every offset after them; a space is what `wxTextCtrl::SetValue` substitutes.
/// U+FFFD from malformed input is the common one: it used to fail the round-trip check on every load and fall back to per-span `SetStyle`, taking seconds.
///
/// With a variation selector anywhere in the text, such as the U+FE0F in many emoji, `RichEdit` can lay all of it out about ten times slower, and on some launches drops the line break before a character that has one, moving every later offset (#1456). A word joiner is as invisible and does neither.
#[must_use]
pub fn sanitize_for_rich_edit(content: &str) -> Cow<'_, str> {
	let replacement = |ch| match ch {
		'\u{FE00}'..='\u{FE0F}' => Some('\u{2060}'),
		ch if is_discarded_by_rich_edit(ch) => Some(' '),
		_ => None,
	};
	if content.chars().any(|ch| replacement(ch).is_some()) {
		Cow::Owned(content.chars().map(|ch| replacement(ch).unwrap_or(ch)).collect())
	} else {
		Cow::Borrowed(content)
	}
}

const fn is_discarded_by_rich_edit(ch: char) -> bool {
	matches!(ch, '\u{FFF9}'..='\u{FFFF}')
}

/// What the whole text is set in.
pub struct RtfBase {
	pub face_name: String,
	/// Same units as `wxdragon::widgets::font::Font::get_point_size()`.
	pub point_size: i32,
	pub look: RtfLook,
}

/// The reader's spacing and alignment settings. Setting them after the text is in lays the whole text out a second time, which is slow in a big book (#1456).
#[derive(Default, Clone, Copy)]
pub struct RtfLook {
	/// The indents and spacings are in twips.
	pub left_indent: i32,
	pub space_after: i32,
	pub letter_spacing: i32,
	/// In 240ths of a line, where zero leaves the spacing at its default.
	pub line_spacing: i32,
	pub alignment: Option<RtfAlignment>,
}

#[derive(Clone, Copy)]
pub enum RtfAlignment {
	Left,
	Centre,
	Right,
	Justified,
}

impl RtfLook {
	/// The control words that follow every `\pard`, which takes these settings back to their defaults.
	fn paragraph_words(&self) -> String {
		let mut words = String::new();
		if self.left_indent != 0 {
			let _ = write!(words, "\\li{}", self.left_indent);
		}
		if self.space_after != 0 {
			let _ = write!(words, "\\sa{}", self.space_after);
		}
		if self.line_spacing != 0 {
			let _ = write!(words, "\\sl{}\\slmult1", self.line_spacing);
		}
		words.push_str(match self.alignment {
			None => "",
			Some(RtfAlignment::Left) => "\\ql",
			Some(RtfAlignment::Centre) => "\\qc",
			Some(RtfAlignment::Right) => "\\qr",
			Some(RtfAlignment::Justified) => "\\qj",
		});
		words
	}
}

#[derive(Default, Clone, Copy, PartialEq)]
struct ActiveStyle {
	bold: bool,
	italic: bool,
	underline: bool,
	heading: Option<u8>,
}

/// `RichEdit` maps only these names to its built-in heading styles, which a screen reader sees through the Text Object Model; they carry no formatting.
const STYLESHEET: &str = "{\\stylesheet{\\s0 Normal;}{\\s1 heading 1;}{\\s2 heading 2;}{\\s3 heading 3;}{\\s4 heading 4;}{\\s5 heading 5;}{\\s6 heading 6;}}\n";

/// Encoded as `RichEdit`'s own writer does a list item with no drawn bullet, since Paperback's bullets are already in the text.
const LIST_ITEM_WITHOUT_MARKER: &str = "{\\*\\pn\\pnlvlcont\\pnindent0{\\pntxtb\\'B7}}";

/// Written into the fill rather than set on the text afterwards: every change after it makes `RichEdit` update each range a screen reader holds, which with NVDA running made each window reload slower than the last (#1529).
#[expect(clippy::cast_possible_truncation, reason = "a heading's space in twips is small")]
fn space_before_twips(point_size: i32, level: u8) -> i32 {
	(f64::from(point_size.max(1)) * heading_space(level) * 20.0).round() as i32
}

/// Both slices are walked with one forward cursor, so they must be sorted and non-overlapping or entries shadow each other instead of combining.
#[must_use]
pub fn build_rtf(content: &str, segments: &[FormatSegment], paragraphs: &[ParagraphFormat], font: &RtfBase) -> String {
	let mut out = String::with_capacity(content.len() + segments.len() * 12 + 256);
	out.push_str("{\\rtf1\\ansi\\ansicpg1252\\deff0{\\fonttbl{\\f0 ");
	escape_font_name(&font.face_name, &mut out);
	out.push_str(";}}\n");
	out.push_str(STYLESHEET);
	// RTF font size is in half-points.
	let half_points = |level: Option<u8>| {
		let base = font.point_size.max(1);
		2 * level.map_or(base, |level| heading_point_size(base, level))
	};
	let look = font.look.paragraph_words();
	let _ = write!(out, "\\uc1\\pard{look}\\f0\\fs");
	out.push_str(&half_points(None).to_string());
	out.push_str("\\b0\\i0\\ulnone");
	if font.look.letter_spacing != 0 {
		let _ = write!(out, "\\expndtw{}", font.look.letter_spacing);
	}
	out.push('\n');
	let mut seg_idx = 0;
	let mut current = ActiveStyle::default();
	let mut paragraph_idx = 0;
	// Paragraph properties carry over each `\par` until the next `\pard`, so they're only written where they change.
	let mut current_paragraph = (None, false);
	let mut at_paragraph_start = true;
	for (position, ch) in (0..).map(DocPos::from_raw).zip(content.chars()) {
		if at_paragraph_start {
			while paragraph_idx < paragraphs.len() && paragraphs[paragraph_idx].end <= position {
				paragraph_idx += 1;
			}
			let paragraph = paragraphs
				.get(paragraph_idx)
				.filter(|p| p.start <= position)
				.map_or((None, false), |p| (p.heading_level, p.list_item));
			if paragraph != current_paragraph {
				let (heading_level, list_item) = paragraph;
				out.push_str("\\pard");
				out.push_str(&look);
				if let Some(level) = heading_level {
					let _ = write!(out, "\\s{level}\\sb{}", space_before_twips(font.point_size, level));
				}
				if list_item {
					out.push_str(LIST_ITEM_WITHOUT_MARKER);
				} else {
					out.push(' ');
				}
				current_paragraph = paragraph;
			}
		}
		at_paragraph_start = ch == '\n';
		while seg_idx < segments.len() && segments[seg_idx].end <= position {
			seg_idx += 1;
		}
		let active = segments.get(seg_idx).filter(|s| s.start <= position && position < s.end);
		// A heading is drawn in bold whether or not the book marks it so.
		let style = active.map_or_else(ActiveStyle::default, |s| ActiveStyle {
			bold: s.bold || s.heading.is_some(),
			italic: s.italic,
			underline: s.underline,
			heading: s.heading,
		});
		if style != current {
			if style.heading != current.heading {
				let _ = write!(out, "\\fs{}", half_points(style.heading));
			}
			if style.bold != current.bold {
				out.push_str(if style.bold { "\\b" } else { "\\b0" });
			}
			if style.italic != current.italic {
				out.push_str(if style.italic { "\\i" } else { "\\i0" });
			}
			if style.underline != current.underline {
				out.push_str(if style.underline { "\\ul" } else { "\\ulnone" });
			}
			out.push(' ');
			current = style;
		}
		append_escaped_char(ch, &mut out);
	}
	out.push('}');
	out
}

/// `RichEdit` stores nothing for a replacing stream's last paragraph mark, so a window ending in one loaded a unit short and appended text ran into its last paragraph.
#[must_use]
pub fn build_rtf_for_whole_control(
	content: &str,
	segments: &[FormatSegment],
	paragraphs: &[ParagraphFormat],
	font: &RtfBase,
) -> String {
	let mut rtf = build_rtf(content, segments, paragraphs, font);
	if content.ends_with('\n') {
		// Before the closing brace.
		rtf.insert_str(rtf.len() - 1, "\\par");
	}
	rtf
}

fn escape_font_name(name: &str, out: &mut String) {
	for ch in name.chars() {
		match ch {
			'\\' => out.push_str("\\\\"),
			'{' => out.push_str("\\{"),
			'}' => out.push_str("\\}"),
			';' => out.push(','),
			c => out.push(c),
		}
	}
}

fn append_escaped_char(ch: char, out: &mut String) {
	match ch {
		'\\' => out.push_str("\\\\"),
		'{' => out.push_str("\\{"),
		'}' => out.push_str("\\}"),
		// The \n of a \r\n pair emits the paragraph break.
		'\r' => {}
		'\n' => out.push_str("\\par\n"),
		'\t' => out.push_str("\\tab "),
		c if (0x20..=0x7e).contains(&(c as u32)) => out.push(c),
		c => {
			let mut buf = [0u16; 2];
			for unit in c.encode_utf16(&mut buf) {
				// RTF \u takes a signed 16-bit value.
				let signed = if *unit > 0x7fff { i32::from(*unit) - 0x1_0000 } else { i32::from(*unit) };
				// \uc1 in the header promises one fallback character per \u; \'3f rather than a literal ? keeps it delimited from adjacent text.
				let _ = write!(out, "\\u{signed}\\'3f");
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use std::{env, fs, process};

	use paperback_core::{
		document::{DocLen, Document, ParserContext},
		parser::{Parser, rtf::RtfParser},
	};

	use super::*;

	fn font() -> RtfBase {
		RtfBase { face_name: "Segoe UI".to_string(), point_size: 10, look: RtfLook::default() }
	}

	fn parse_back(rtf: &str, test: &str) -> Document {
		let path = env::temp_dir().join(format!("{test}_{}.rtf", process::id()));
		fs::write(&path, rtf).expect("write temp RTF file");
		let parse_result = RtfParser.parse(&ParserContext::new(path.to_string_lossy().into_owned()));
		let _ = fs::remove_file(&path);
		parse_result.expect("generated RTF should parse back cleanly")
	}

	fn seg(start: usize, end: usize, bold: bool, italic: bool, underline: bool) -> FormatSegment {
		FormatSegment {
			start: DocPos::from_raw(start),
			end: DocPos::from_raw(end),
			bold,
			italic,
			underline,
			heading: None,
		}
	}

	#[test]
	fn sanitize_borrows_when_there_is_nothing_to_replace() {
		let content = "ordinary text with é, ←, 😀 and a BOM \u{FEFF}";
		assert!(matches!(sanitize_for_rich_edit(content), Cow::Borrowed(_)));
	}

	#[test]
	fn sanitize_replaces_the_characters_rich_edit_discards() {
		let content = "Before: r\u{FFFD}sum\u{FFFD}";
		assert_eq!(sanitize_for_rich_edit(content), "Before: r sum ");
	}

	#[test]
	fn sanitize_replaces_variation_selectors_and_keeps_what_they_follow() {
		assert_eq!(
			sanitize_for_rich_edit("Intro\n⚙\u{FE0F} ≨\u{FE00} 👩\u{200D}💻"),
			"Intro\n⚙\u{2060} ≨\u{2060} 👩\u{200D}💻"
		);
	}

	#[test]
	fn sanitize_is_width_preserving_across_the_whole_discarded_range() {
		for cp in 0xFFF9..=0xFFFFu32 {
			let ch = char::from_u32(cp).expect("valid scalar value");
			let content = format!("a{ch}b");
			let sanitized = sanitize_for_rich_edit(&content);
			assert_eq!(sanitized, "a b", "U+{cp:04X} should become a space");
			assert_eq!(DocLen::of(&sanitized), DocLen::of(&content), "U+{cp:04X} changed width");
		}
	}

	#[test]
	fn sanitize_leaves_the_neighbouring_specials_alone() {
		// The sweep that found the range showed `RichEdit` stores these faithfully.
		let content = "a\u{FFF8}b\u{FFF0}c";
		assert!(matches!(sanitize_for_rich_edit(content), Cow::Borrowed(_)));
	}

	#[test]
	fn plain_text_has_no_style_toggles() {
		let rtf = build_rtf("hello", &[], &[], &font());
		assert!(!rtf.contains("\\b "));
		assert!(!rtf.contains("\\i "));
		assert!(rtf.contains("hello"));
		assert!(rtf.starts_with("{\\rtf1"));
		assert!(rtf.ends_with('}'));
	}

	#[test]
	fn escapes_backslash_and_braces() {
		let rtf = build_rtf("a\\b{c}d", &[], &[], &font());
		assert!(rtf.contains("a\\\\b\\{c\\}d"));
	}

	#[test]
	fn newline_becomes_par_and_tab_becomes_tab_control_word() {
		let rtf = build_rtf("a\nb\tc", &[], &[], &font());
		assert!(rtf.contains("a\\par\nb\\tab c"));
	}

	#[test]
	fn crlf_emits_a_single_par() {
		let rtf = build_rtf("a\r\nb", &[], &[], &font());
		assert!(rtf.contains("a\\par\nb"));
		assert!(!rtf.contains("\\par\n\\par"));
	}

	#[test]
	fn bmp_non_ascii_char_is_unicode_escaped() {
		let rtf = build_rtf("caf\u{e9}", &[], &[], &font());
		assert!(rtf.contains("\\u233\\'3f"));
	}

	#[test]
	fn astral_char_emits_two_surrogate_escapes() {
		// Outside the BMP, so a surrogate pair.
		let rtf = build_rtf("\u{1f600}", &[], &[], &font());
		assert!(rtf.contains("\\u-10179\\'3f\\u-8704\\'3f"));
	}

	#[test]
	fn single_bold_segment_toggles_on_and_off() {
		let rtf = build_rtf("plain bold plain", &[seg(6, 10, true, false, false)], &[], &font());
		let bold_on = rtf.find("\\b ").unwrap();
		let bold_off = rtf.find("\\b0 ").unwrap();
		assert!(bold_on < bold_off);
		assert!(rtf.contains("plain "));
		assert!(rtf.contains("bold"));
	}

	#[test]
	fn adjacent_segments_with_different_combined_styles_both_apply() {
		let text = "bold italic both";
		let segments = [seg(0, 5, true, false, false), seg(5, 17, true, true, false)];
		let rtf = build_rtf(text, &segments, &[], &font());
		let bold_on = rtf.find("\\b ").unwrap();
		let italic_on = rtf.find("\\i ").unwrap();
		assert!(bold_on < italic_on);
		assert!(!rtf.contains("\\b0 "));
	}

	#[test]
	fn rtf_for_the_whole_control_writes_one_more_paragraph_mark_after_a_trailing_one() {
		let rtf = build_rtf_for_whole_control("Intro\n", &[], &[], &font());
		assert!(rtf.ends_with("Intro\\par\n\\par}"));
	}

	#[test]
	fn rtf_for_the_whole_control_adds_nothing_to_text_without_a_trailing_paragraph_mark() {
		assert_eq!(build_rtf_for_whole_control("Intro", &[], &[], &font()), build_rtf("Intro", &[], &[], &font()));
	}

	#[test]
	fn no_formatting_segments_means_no_style_changes_emitted() {
		let rtf = build_rtf("nothing special", &[], &[], &font());
		assert_eq!(rtf.matches("\\b").count(), 1); // just the header's \b0
		assert_eq!(rtf.matches("\\i").count(), 1); // just the header's \i0
	}

	fn paragraph(start: usize, end: usize, heading_level: Option<u8>, list_item: bool) -> ParagraphFormat {
		ParagraphFormat { start: DocPos::from_raw(start), end: DocPos::from_raw(end), heading_level, list_item }
	}

	#[test]
	fn stylesheet_names_the_built_in_heading_styles() {
		let rtf = build_rtf("x", &[], &[], &font());
		assert!(rtf.contains("{\\stylesheet{\\s0 Normal;}"));
		for level in 1..=6 {
			assert!(rtf.contains(&format!("{{\\s{level} heading {level};}}")), "heading {level}");
		}
	}

	#[test]
	fn heading_paragraph_gets_its_style_and_the_next_paragraph_resets() {
		let rtf = build_rtf("Intro\nTitle\nBody", &[], &[paragraph(6, 12, Some(2), false)], &font());
		assert!(rtf.contains("Intro\\par\n\\pard\\s2\\sb250 Title\\par\n\\pard Body"));
	}

	#[test]
	fn the_look_follows_every_paragraph_reset() {
		for (alignment, word) in [
			(RtfAlignment::Left, "ql"),
			(RtfAlignment::Centre, "qc"),
			(RtfAlignment::Right, "qr"),
			(RtfAlignment::Justified, "qj"),
		] {
			let look = RtfLook {
				left_indent: 238,
				space_after: 141,
				letter_spacing: 20,
				line_spacing: 360,
				alignment: Some(alignment),
			};
			let base = RtfBase { look, ..font() };
			let rtf = build_rtf("Intro\nTitle\nBody", &[], &[paragraph(6, 12, Some(2), false)], &base);
			assert_eq!(rtf.matches("\\pard").count(), 3);
			assert_eq!(rtf.matches(&format!("\\pard\\li238\\sa141\\sl360\\slmult1\\{word}")).count(), 3);
			assert_eq!(rtf.matches("\\expndtw20").count(), 1);
		}
	}

	#[test]
	fn list_run_emits_the_list_group_once_and_resets_after() {
		let rtf = build_rtf("Intro\n• a\n• b\nAfter", &[], &[paragraph(6, 14, None, true)], &font());
		assert!(rtf.contains(
			"Intro\\par\n\\pard{\\*\\pn\\pnlvlcont\\pnindent0{\\pntxtb\\'B7}}\\u8226\\'3f a\\par\n\\u8226\\'3f b\\par\n\\pard After"
		));
		assert_eq!(rtf.matches("\\pnlvlcont").count(), 1);
	}

	#[test]
	fn paragraph_formats_and_character_toggles_combine() {
		let rtf = build_rtf(
			"Bold title\nBody",
			&[seg(0, 4, true, false, false)],
			&[paragraph(0, 11, Some(1), false)],
			&font(),
		);
		assert!(rtf.contains("\\pard\\s1\\sb300 \\b Bold\\b0  title\\par\n\\pard Body"));
	}

	/// Paragraph formatting must never add or drop text: every offset into the control depends on it.
	#[test]
	fn paragraph_formats_round_trip_through_paperback_cores_own_rtf_parser() {
		let text = "Title\n• a\n• b\nBody";
		let paragraphs = [paragraph(0, 6, Some(1), false), paragraph(6, 14, None, true)];
		let rtf = build_rtf(text, &[], &paragraphs, &font());
		assert_eq!(parse_back(&rtf, "rtf_paragraph_roundtrip_test").buffer.content, text);
	}

	/// Not the real fast path, which is native `RichEdit`, but it catches escaping bugs without hand-checking raw RTF.
	#[test]
	fn round_trips_through_paperback_cores_own_rtf_parser() {
		use paperback_core::document::MarkerType;
		let text = "plain bold plain italic plain underline plain both plain";
		let idx = |needle: &str| text.find(needle).unwrap();
		let seg_for = |needle: &str, bold: bool, italic: bool, underline: bool| {
			let start = idx(needle);
			let end = start + needle.chars().count();
			seg(start, end, bold, italic, underline)
		};
		let segments = [
			seg_for("bold", true, false, false),
			seg_for("italic", false, true, false),
			seg_for("underline", false, false, true),
			seg_for("both", true, true, false),
		];
		let doc = parse_back(&build_rtf(text, &segments, &[], &font()), "rtf_write_roundtrip_test");
		assert_eq!(doc.buffer.content, text);
		let span_text_for = |mtype: MarkerType| {
			doc.buffer
				.markers
				.iter()
				.filter(|m| m.mtype == mtype)
				.map(|m| doc.buffer.text(m.position..m.position + m.length).to_string())
				.collect::<Vec<_>>()
		};
		assert_eq!(span_text_for(MarkerType::Bold), vec!["bold".to_string(), "both".to_string()]);
		assert_eq!(span_text_for(MarkerType::Italic), vec!["italic".to_string(), "both".to_string()]);
		assert_eq!(span_text_for(MarkerType::Underline), vec!["underline".to_string()]);
	}
}
