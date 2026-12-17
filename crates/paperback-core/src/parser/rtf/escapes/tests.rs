use std::collections::HashMap;

use rstest::rstest;

use super::{escape_raw_bytes, hex_digit, normalize_escapes, normalize_wrapped_space_lines, parse_hex_pair};
use crate::parser::rtf::encoding::extract_font_table;

#[rstest]
#[case(b'0', Some(0))]
#[case(b'9', Some(9))]
#[case(b'a', Some(10))]
#[case(b'f', Some(15))]
#[case(b'A', Some(10))]
#[case(b'F', Some(15))]
#[case(b'g', None)]
#[case(b'/', None)]
fn hex_digit_classifies_ascii_hex(#[case] input: u8, #[case] expected: Option<u8>) {
	assert_eq!(hex_digit(input), expected);
}

#[rstest]
#[case(b'4', b'1', Some(0x41))]
#[case(b'e', b'9', Some(0xE9))]
#[case(b'E', b'9', Some(0xE9))]
#[case(b'Z', b'9', None)]
#[case(b'1', b'X', None)]
fn parse_hex_pair_parses_and_rejects_invalid(#[case] h1: u8, #[case] h2: u8, #[case] expected: Option<u8>) {
	assert_eq!(parse_hex_pair(h1, h2), expected);
}

#[test]
fn normalize_escapes_decodes_non_structural_escapes() {
	let input = "Don\\'27t say Caf\\'e9";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "Don't say Café");
}

#[test]
fn normalize_escapes_keeps_ascii_escape_sequences() {
	let input = "Escaped brace: \\'7b and slash: \\'5c";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, input);
}

#[test]
fn normalize_escapes_ignores_invalid_hex_sequences() {
	let input = "Broken: \\'zz and mixed: \\'G1";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, input);
}
#[test]
fn normalize_escapes_keeps_u_fallback_hex_sequences() {
	let input = "Ju\\u237\\'edzo";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "Ju\\u237 zo");
}

#[test]
fn normalize_escapes_maps_nonbreaking_space_and_hyphen_symbols() {
	let input = "A\\~B C\\_D E\\-F";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "A B C-D E-F");
}

#[test]
fn normalize_escapes_drops_question_mark_unicode_fallback() {
	// Word writes the fallback with no delimiter, so the `?` terminates the digits.
	let input = "Majesty\\u8217?s First";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "Majesty\\u8217 s First");
}

#[test]
fn normalize_escapes_keeps_question_mark_that_follows_a_delimiter() {
	// The space already delimits the control word, so the `?` is real text and only one space comes back.
	let input = "vraiment\\u8230 ? Non";
	let output = normalize_escapes(input, encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "vraiment\\u8230 ? Non");
}

#[test]
fn normalize_escapes_honours_uc_zero_and_multi_character_fallback() {
	let no_fallback = normalize_escapes("\\uc0 a\\u8217?b", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(no_fallback, "\\uc0 a\\u8217 ?b");
	let two_chars = normalize_escapes("\\uc2 a\\u8217??b", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(two_chars, "\\uc2 a\\u8217 b");
}

#[test]
fn normalize_escapes_preserves_negative_unicode_parameters() {
	let output = normalize_escapes("a\\u-3891?b", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "a\\u-3891 b");
}

#[test]
fn normalize_escapes_promotes_literal_tabs_to_control_words() {
	let output = normalize_escapes("{\t\nFor Mum", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "{\\tab \nFor Mum");
}

#[test]
fn normalize_wrapped_space_lines_preserves_inter_word_space_on_its_own_line() {
	let input = "The older man was\r\n \r\nwordless";
	assert_eq!(normalize_wrapped_space_lines(input), "The older man was wordless");
}

/// Issue #799: a Cocoa writer ends a paragraph with a backslash, a line break and a blank line; dropping the breaks made the lexer read an escaped backslash and put `\f0` in the text.
#[test]
fn normalize_wrapped_space_lines_keeps_a_break_that_carries_no_space() {
	let input = "\\cf0 A\\\n\n\\f0\\b B";
	assert_eq!(normalize_wrapped_space_lines(input), input);
}

/// Kurzweil 1000 wraps a line between a word and the space before the next word's group; the lexer dropped that space as a blank slice of its own, reading "Modelof".
#[test]
fn normalize_wrapped_space_lines_keeps_a_space_wrapped_before_a_group() {
	let input = "Model\r\n {\\*\\kesr 885,784}of Behavior,\r\n {x}Syracuse";
	assert_eq!(normalize_wrapped_space_lines(input), "Model {\\*\\kesr 885,784}of Behavior, {x}Syracuse");
	assert_eq!(normalize_wrapped_space_lines("ab\n \\par"), "ab \\par");
}

#[test]
fn normalize_wrapped_space_lines_leaves_a_space_after_a_control_word_or_brace() {
	for input in ["\\fs20\r\n {x}", "\\'e9\r\n\r\n{x}", "}\r\n {x}", "a \r\n {x}"] {
		assert_eq!(normalize_wrapped_space_lines(input), input);
	}
	assert_eq!(normalize_wrapped_space_lines("\\'e9\r\n {x}"), "\\'e9 {x}", "a hex escape is text");
	assert_eq!(normalize_wrapped_space_lines("\\\\b0\r\n {x}"), "\\\\b0 {x}", "after an escaped backslash it's text");
}

#[test]
fn normalize_wrapped_space_lines_keeps_breaks_around_a_brace() {
	let input = "was\r\n \r\n{wordless";
	assert_eq!(normalize_wrapped_space_lines(input), input);
}

/// Issue #799: with `\uc0` the delimiting space was written as well as the emitted one, reading "środa" out as "ś roda".
#[test]
fn normalize_escapes_drops_the_delimiter_after_a_unicode_escape() {
	let output = normalize_escapes("\\uc0 26 (\\u347 roda)", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "\\uc0 26 (\\u347 roda)");
}

#[test]
fn normalize_escapes_keeps_a_second_space_after_a_unicode_escape() {
	let output = normalize_escapes("\\uc0 a\\u347  b", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "\\uc0 a\\u347  b");
}

#[test]
fn normalize_escapes_uses_font_charset_for_encoding() {
	// \f2 switches to charset 238 (Windows-1250); \'c6 = Ć in that encoding, Æ in 1252.
	let rtf = r"{\rtf1\ansi\ansicpg1252{\fonttbl{\f1\fcharset0 Arial;}{\f2\fcharset238 CE;}}\pard\f2 \'c6ao}";
	let default_enc = encoding_rs::WINDOWS_1252;
	let font_table = super::super::encoding::extract_font_table(rtf, default_enc);
	let out = normalize_escapes(rtf, default_enc, &font_table);
	assert!(out.contains('Ć'), "expected Ć (Windows-1250 0xC6), got: {out}");
	assert!(!out.contains('Æ'), "should not contain Æ (Windows-1252 0xC6)");
}

#[test]
fn normalize_escapes_keeps_a_control_word_terminated_after_replacing_an_escape() {
	let output = normalize_escapes(r"{\leveltext\'01-;}", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, "{\\leveltext \u{1}-;}");
	let output = normalize_escapes(r"\pard\'e9t\'e9", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, r"\pard été");
	// Text that only looks like a control word, after an escaped backslash, gets no space.
	let output = normalize_escapes(r"C:\\dir\'e9", encoding_rs::WINDOWS_1252, &HashMap::new());
	assert_eq!(output, r"C:\'5cdiré");
}

#[test]
fn escape_raw_bytes_turns_codepage_bytes_into_escapes() {
	assert_eq!(escape_raw_bytes(b"do \x93my thing.\x94"), r"do \'93my thing.\'94");
}

#[test]
fn escape_raw_bytes_leaves_utf8_alone() {
	assert_eq!(escape_raw_bytes("Café “x”".as_bytes()), "Café “x”");
}

#[test]
fn raw_codepage_quotes_decode_like_escaped_ones() {
	let escaped = escape_raw_bytes(b"\\par\x93Hi.\x94");
	assert_eq!(normalize_escapes(&escaped, encoding_rs::WINDOWS_1252, &HashMap::new()), "\\par “Hi.”");
}

#[test]
fn normalize_escapes_keeps_utf8_text_intact() {
	assert_eq!(normalize_escapes("Café “x”", encoding_rs::WINDOWS_1252, &HashMap::new()), "Café “x”");
}

#[test]
fn normalize_wrapped_space_lines_keeps_utf8_text_intact() {
	assert_eq!(normalize_wrapped_space_lines("naïve\n \nCafé"), "naïve Café");
}

#[test]
fn a_japanese_font_decodes_its_double_byte_escapes_together() {
	let rtf = r"{\rtf1\ansi\ansicpg1252{\fonttbl{\f0\fcharset128 MS UI Gothic;}{\f1\fcharset0 Arial;}}\f0\'83\'6f\'83\'43\'83\'69\'83\'8a\f1 Binary}";
	let encoding = encoding_rs::WINDOWS_1252;
	let output = normalize_escapes(rtf, encoding, &extract_font_table(rtf, encoding));
	assert!(output.contains("バイナリ") && output.contains("Binary"), "{output}");
}
