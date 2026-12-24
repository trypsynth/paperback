use std::str;

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE, WINDOWS_1252};

mod choice;
mod language;

pub use choice::TextEncoding;

/// A file doesn't change encoding part-way, so a prefix answers as well as the whole; scanning all of a 60 MB GB18030 book made it open several times slower than in UTF-8 (#886).
const DETECTION_SAMPLE_BYTES: usize = 64 * 1024;

/// A GBK character whose two bytes match, such as 妹 (`C3 C3`), makes a run of four when doubled, so in mostly non-ASCII text a box line has to be longer than that (#1359).
const BOX_DRAWING_RUN_BYTES: usize = 8;

/// Chinese text is mostly non-ASCII, so in mostly ASCII text a short box line, as DOS help screens draw, is still box drawing.
const SHORT_BOX_DRAWING_RUN_BYTES: usize = 4;

#[must_use]
pub fn convert_to_utf8(input: &[u8]) -> String {
	convert_for(input, language::reader_language)
}

/// `language` is only asked for once the text turns out to need guessing.
fn convert_for(input: &[u8], language: impl FnOnce() -> String) -> String {
	if input.len() >= 4 {
		if input[0] == 0xFF && input[1] == 0xFE && input[2] == 0x00 && input[3] == 0x00 {
			return decode_utf32_le(&input[4..]);
		}
		if input[0] == 0x00 && input[1] == 0x00 && input[2] == 0xFE && input[3] == 0xFF {
			return decode_utf32_be(&input[4..]);
		}
	}
	if input.len() >= 3 && input[0] == 0xEF && input[1] == 0xBB && input[2] == 0xBF {
		return String::from_utf8_lossy(&input[3..]).to_string();
	}
	if input.len() >= 2 {
		if input[0] == 0xFF && input[1] == 0xFE {
			let (decoded, _, _) = UTF_16LE.decode(&input[2..]);
			return decoded.to_string();
		}
		if input[0] == 0xFE && input[1] == 0xFF {
			let (decoded, _, _) = UTF_16BE.decode(&input[2..]);
			return decoded.to_string();
		}
	}
	if let Ok(s) = str::from_utf8(input) {
		return s.to_string();
	}
	let sample = sample_of(input);
	if looks_like_utf16(sample) {
		let (decoded, encoding, had_errors) = UTF_16LE.decode(input);
		if !had_errors && encoding == UTF_16LE {
			return decoded.to_string();
		}
		let (decoded, encoding, had_errors) = UTF_16BE.decode(input);
		if !had_errors && encoding == UTF_16BE {
			return decoded.to_string();
		}
	}
	// A short DOS file reads to the detector as a clean CJK encoding, so its box drawing and accents are checked first.
	let is_dos = looks_like_cp437(sample);
	if let Some(encoding) = language::encoding_in(sample, sample.len() == input.len(), is_dos, &language()) {
		return encoding.decode_without_bom_handling(input).0.into_owned();
	}
	if is_dos {
		return decode_cp437(input);
	}
	// Only a multi-byte guess is trusted: their structure makes a clean decode meaningful, while single-byte encodings decode almost anything.
	let mut detector = EncodingDetector::new(Iso2022JpDetection::Allow);
	detector.feed(sample, sample.len() == input.len());
	let detected = detector.guess(None, Utf8Detection::Allow);
	if !detected.is_single_byte() {
		let (decoded, _, had_errors) = detected.decode(input);
		if !had_errors {
			return decoded.to_string();
		}
	}
	if detected.is_single_byte() && detected != WINDOWS_1252 && reads_better_than_western(sample, detected) {
		return detected.decode_without_bom_handling(input).0.into_owned();
	}
	let (decoded, _, _) = WINDOWS_1252.decode(input);
	if decoded.chars().any(|c| !c.is_control() || c.is_whitespace()) {
		return decoded.to_string();
	}
	String::from_utf8_lossy(input).to_string()
}

/// For a format that names no encoding and was usually written in its reader's own code page, such as PalmDOC: the detector's guess is taken even when it's a single-byte encoding, which `convert_to_utf8` needs more evidence for because a text file is more often UTF-8 or Western.
#[must_use]
pub fn decode_guessing_code_page(input: Vec<u8>) -> String {
	let input = match String::from_utf8(input) {
		Ok(text) => return text,
		Err(error) => error.into_bytes(),
	};
	let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
	detector.feed(&input, true);
	detector.guess(None, Utf8Detection::Allow).decode(&input).0.into_owned()
}

/// Text from an ANSI-era format. A few symbol-font bytes (checkboxes, bullets) in Western text read to the detector as a CJK encoding, which then swallows the letter after each, so text that is almost all ASCII is taken as Windows-1252.
#[must_use]
pub fn decode_ansi(input: &[u8]) -> String {
	let high = input.iter().filter(|&&byte| byte >= 0x80).count();
	if high * 20 < input.len() { WINDOWS_1252.decode(input).0.into_owned() } else { convert_to_utf8(input) }
}

/// The HTML specification's prescan length for `<meta charset>`.
const HTML_PRESCAN_BYTES: usize = 1024;

/// The XML declaration has to come first, so anything past the first line is not one.
const XML_DECLARATION_SCAN_BYTES: usize = 200;

#[must_use]
pub fn xml_declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
	let head = String::from_utf8_lossy(&bytes[..bytes.len().min(XML_DECLARATION_SCAN_BYTES)]);
	let declaration = head.split_once("?>")?.0;
	let after_key = declaration.split_once("encoding")?.1;
	let quoted = after_key.trim_start().strip_prefix('=')?.trim_start();
	let quote = quoted.chars().next().filter(|c| *c == '"' || *c == '\'')?;
	let label = quoted[1..].split(quote).next()?;
	Encoding::for_label(label.as_bytes())
}

#[must_use]
pub fn html_declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
	if let Some(encoding) = xml_declared_encoding(bytes) {
		return Some(encoding);
	}
	let head = String::from_utf8_lossy(&bytes[..bytes.len().min(HTML_PRESCAN_BYTES)]).to_ascii_lowercase();
	let value = head.split("charset").skip(1).find_map(|rest| rest.trim_start().strip_prefix('='))?;
	let value = value.trim_start().trim_start_matches(['"', '\'']);
	let label = value.split(|c: char| c.is_ascii_whitespace() || matches!(c, '"' | '\'' | ';' | '>' | '/')).next()?;
	let encoding = Encoding::for_label(label.as_bytes())?;
	// A file readable far enough to find the declaration is not UTF-16, so the specification reads such a claim as UTF-8.
	Some(if encoding == UTF_16LE || encoding == UTF_16BE { UTF_8 } else { encoding })
}

/// A UTF-8 claim on bytes that are not UTF-8 is ignored, as old editors stamped it on whatever they saved.
#[must_use]
pub fn decode_html(bytes: &[u8], fallback: Option<&'static Encoding>) -> String {
	let has_bom =
		bytes.starts_with(&[0xEF, 0xBB, 0xBF]) || bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]);
	if has_bom {
		return convert_to_utf8(bytes);
	}
	if let Ok(text) = str::from_utf8(bytes) {
		return text.to_owned();
	}
	let declared = html_declared_encoding(bytes).filter(|encoding| *encoding != UTF_8);
	if let Some(declared) = declared {
		let (text, had_errors) = declared.decode_without_bom_handling(bytes);
		if !had_errors {
			return text.into_owned();
		}
		// Japanese help authors label Shift-JIS pages ISO-2022-JP, which a wrong label turns into replacement characters.
		if let Some(fallback) = fallback {
			let (text, had_errors) = fallback.decode_without_bom_handling(bytes);
			if !had_errors {
				return text.into_owned();
			}
		}
		return text.into_owned();
	}
	fallback
		.map_or_else(|| convert_to_utf8(bytes), |encoding| encoding.decode_without_bom_handling(bytes).0.into_owned())
}

/// Code page 437 from 0x80 up; the bytes below it are ASCII.
const CP437_HIGH: &str = "\u{C7}\u{FC}\u{E9}\u{E2}\u{E4}\u{E0}\u{E5}\u{E7}\u{EA}\u{EB}\u{E8}\u{EF}\u{EE}\u{EC}\u{C4}\u{C5}\u{C9}\u{E6}\u{C6}\u{F4}\u{F6}\u{F2}\u{FB}\u{F9}\u{FF}\u{D6}\u{DC}\u{A2}\u{A3}\u{A5}\u{20A7}\u{192}\u{E1}\u{ED}\u{F3}\u{FA}\u{F1}\u{D1}\u{AA}\u{BA}\u{BF}\u{2310}\u{AC}\u{BD}\u{BC}\u{A1}\u{AB}\u{BB}\u{2591}\u{2592}\u{2593}\u{2502}\u{2524}\u{2561}\u{2562}\u{2556}\u{2555}\u{2563}\u{2551}\u{2557}\u{255D}\u{255C}\u{255B}\u{2510}\u{2514}\u{2534}\u{252C}\u{251C}\u{2500}\u{253C}\u{255E}\u{255F}\u{255A}\u{2554}\u{2569}\u{2566}\u{2560}\u{2550}\u{256C}\u{2567}\u{2568}\u{2564}\u{2565}\u{2559}\u{2558}\u{2552}\u{2553}\u{256B}\u{256A}\u{2518}\u{250C}\u{2588}\u{2584}\u{258C}\u{2590}\u{2580}\u{3B1}\u{DF}\u{393}\u{3C0}\u{3A3}\u{3C3}\u{B5}\u{3C4}\u{3A6}\u{398}\u{3A9}\u{3B4}\u{221E}\u{3C6}\u{3B5}\u{2229}\u{2261}\u{B1}\u{2265}\u{2264}\u{2320}\u{2321}\u{F7}\u{2248}\u{B0}\u{2219}\u{B7}\u{221A}\u{207F}\u{B2}\u{25A0}\u{A0}";

/// `encoding_rs` follows the web, which has no code page 437.
#[must_use]
fn decode_cp437(bytes: &[u8]) -> String {
	let high: Vec<char> = CP437_HIGH.chars().collect();
	bytes.iter().map(|&byte| if byte < 0x80 { char::from(byte) } else { high[usize::from(byte) - 0x80] }).collect()
}

/// DOS text gives itself away by a line of box drawing, which is one byte repeated, or by accented letters in a range Windows code pages keep for punctuation. A double-byte script fills that range too, but it is mostly non-ASCII and rarely repeats a byte.
#[must_use]
fn looks_like_cp437(bytes: &[u8]) -> bool {
	if str::from_utf8(bytes).is_ok() {
		return false;
	}
	let non_ascii = bytes.iter().filter(|byte| !byte.is_ascii()).count();
	let run_bytes = if non_ascii * 2 < bytes.len() { SHORT_BOX_DRAWING_RUN_BYTES } else { BOX_DRAWING_RUN_BYTES };
	let box_drawing_run = bytes
		.windows(run_bytes)
		.any(|run| matches!(run[0], 0xB0..=0xDF | 0xF9 | 0xFA | 0xFE) && run.iter().all(|&byte| byte == run[0]));
	if box_drawing_run {
		return true;
	}
	non_ascii * 100 < bytes.len() * 15
		&& bytes.windows(3).any(|around| {
			around[0].is_ascii_alphabetic()
				&& around[2].is_ascii_alphabetic()
				&& matches!(around[1], 0x81..=0x84 | 0x86..=0x8F)
		})
}

/// Takes ownership so UTF-8 becomes the text without a copy, which for a whole text file would cost as much memory again.
#[must_use]
pub fn convert_owned_to_utf8(mut bytes: Vec<u8>) -> String {
	let bom = bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
	if bom {
		bytes.drain(..3);
	}
	match String::from_utf8(bytes) {
		Ok(text) => text,
		Err(error) if bom => String::from_utf8_lossy(error.as_bytes()).into_owned(),
		Err(error) => convert_to_utf8(error.as_bytes()),
	}
}

fn decode_utf32_le(input: &[u8]) -> String {
	input
		.as_chunks::<4>()
		.0
		.iter()
		.filter_map(|chunk| {
			let code_point = u32::from_le_bytes(*chunk);
			char::from_u32(code_point)
		})
		.collect()
}

fn decode_utf32_be(input: &[u8]) -> String {
	input
		.as_chunks::<4>()
		.0
		.iter()
		.filter_map(|chunk| {
			let code_point = u32::from_be_bytes(*chunk);
			char::from_u32(code_point)
		})
		.collect()
}

/// The detector must not be told a cut sample is the end of input, or it reads the cut character as malformed and rules out the right encoding (#907).
fn sample_of(input: &[u8]) -> &[u8] {
	&input[..input.len().min(DETECTION_SAMPLE_BYTES)]
}

/// The detector takes a pound sign or a copyright sign in Western text for Central European, so its single-byte guess is only taken when Windows-1252 would leave symbols inside words, as `Za¿ó³æ` for Polish (#1338).
fn reads_better_than_western(sample: &[u8], encoding: &'static Encoding) -> bool {
	let western = symbols_inside_words(&WINDOWS_1252.decode_without_bom_handling(sample).0);
	western >= 3 && western > symbols_inside_words(&encoding.decode_without_bom_handling(sample).0) * 2
}

fn symbols_inside_words(text: &str) -> usize {
	let chars: Vec<char> = text.chars().collect();
	chars
		.windows(3)
		.filter(|around| {
			!around[1].is_ascii()
				&& !around[1].is_alphabetic()
				&& around[0].is_alphabetic()
				&& around[2].is_alphabetic()
		})
		.count()
}

fn looks_like_utf16(input: &[u8]) -> bool {
	if input.len() < 2 {
		return false;
	}
	let mut even_nulls = 0usize;
	let mut odd_nulls = 0usize;
	for (idx, byte) in input.iter().enumerate() {
		if *byte == 0 {
			if idx % 2 == 0 {
				even_nulls += 1;
			} else {
				odd_nulls += 1;
			}
		}
	}
	let total_nulls = even_nulls + odd_nulls;
	if total_nulls == 0 {
		return false;
	}
	let pairs = input.len() / 2;
	total_nulls >= pairs
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	#[test]
	fn code_page_437_covers_its_whole_upper_half() {
		assert_eq!(CP437_HIGH.chars().count(), 128);
		assert_eq!(decode_cp437(b"Hi \xC9\xCD\xBB \x81\xFF"), "Hi \u{2554}\u{2550}\u{2557} \u{FC}\u{A0}");
	}

	#[rstest]
	#[case(b"\xC9\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xBB Help", true)]
	#[case(b"\xC9\xCD\xCD\xCD\xCD\xBB\r\nPress any key to go on.", true)]
	// GBK for 她的妹妹, whose 妹妹 is one byte four times.
	#[case(b"\xCB\xFD\xB5\xC4\xC3\xC3\xC3\xC3", false)]
	#[case(b"f\x81r die Hilfe", true)]
	// Windows-1252 French, with its accents above the punctuation range.
	#[case(b"Le caf\xE9 est pr\xEAt.", false)]
	// A curly apostrophe and a dash between letters are Windows-1252, not accents.
	#[case(b"don\x92t wait\x97now", false)]
	// Shift-JIS, whose lead bytes share the accent range, in text that is mostly non-ASCII.
	#[case(b"a\x83Ab\x83Ac\x83Ad\x82\xA0\x82\xA2\x82\xA4", false)]
	#[case(b"plain ASCII", false)]
	#[case("caf\u{E9} in UTF-8".as_bytes(), false)]
	fn cp437_is_told_from_other_encodings(#[case] bytes: &[u8], #[case] expected: bool) {
		assert_eq!(looks_like_cp437(bytes), expected);
	}

	const MISLABELED: &[u8] = b"<meta charset=ISO-2022-JP><p>\x83\x43\x83\x93</p>";

	#[test]
	fn a_declared_encoding_that_does_not_fit_gives_way_to_the_fallback() {
		assert!(decode_html(MISLABELED, Some(encoding_rs::SHIFT_JIS)).contains("\u{30A4}\u{30F3}"));
	}

	#[test]
	fn a_declared_encoding_that_fits_beats_the_fallback() {
		let html = b"<meta charset=windows-1251><p>\xCF\xF0\xE8</p>";
		assert!(decode_html(html, Some(encoding_rs::SHIFT_JIS)).contains("\u{041F}\u{0440}\u{0438}"));
	}

	#[rstest]
	#[case(b"\xEF\xBB\xBFHello", "Hello")]
	#[case(b"Hello World", "Hello World")]
	#[case(b"\xFF\xFEH\x00e\x00l\x00l\x00o\x00", "Hello")]
	#[case(b"\xFE\xFF\x00H\x00e\x00l\x00l\x00o", "Hello")]
	#[case(b"\xFF\xFE\x00\x00H\x00\x00\x00i\x00\x00\x00", "Hi")]
	#[case(b"\x00\x00\xFE\xFF\x00\x00\x00H\x00\x00\x00i", "Hi")]
	#[case(b"", "")]
	fn test_convert_to_utf8_known_inputs(#[case] input: &[u8], #[case] expected: &str) {
		assert_eq!(convert_to_utf8(input), expected);
	}

	#[rstest]
	#[case(b"\xEF\xBB\xBFHello")]
	#[case(b"\xEF\xBB\xBFbad \xFF byte")]
	#[case(b"Hello World")]
	#[case(b"caf\xE9")]
	#[case(b"\xFF\xFEH\x00e\x00l\x00l\x00o\x00")]
	#[case(b"\x00\x00\xFE\xFF\x00\x00\x00H\x00\x00\x00i")]
	#[case(b"\xC4\xE3\xBA\xC3\xA3\xAC\xCA\xC0\xBD\xE7")]
	#[case(b"")]
	fn owned_bytes_decode_as_borrowed_ones_do(#[case] input: &[u8]) {
		assert_eq!(convert_owned_to_utf8(input.to_vec()), convert_to_utf8(input));
	}

	/// #886: detection reads only a prefix, so text past it must still come out whole and correct.
	#[test]
	fn a_book_longer_than_the_detection_sample_still_decodes_whole() {
		let paragraph = "这是一本很长的中文电子书，用来确认取样检测之后的文字仍然正确。
";
		let repeats = (DETECTION_SAMPLE_BYTES / paragraph.len()) * 4;
		let text: String = paragraph.repeat(repeats);
		let (encoded, _, had_errors) = encoding_rs::GB18030.encode(&text);
		assert!(!had_errors, "the fixture itself must be representable in GB18030");
		assert!(encoded.len() > DETECTION_SAMPLE_BYTES * 2, "the fixture must outrun the sample");
		assert_eq!(convert_to_utf8(&encoded), text);
	}

	/// #907: a sample cut mid-character made the detector rule out GBK and fall back to Windows-1252.
	#[test]
	fn a_sample_ending_mid_character_still_detects_gbk() {
		let text = format!("a{}", "这是一本很长的中文电子书用来确认取样检测".repeat(DETECTION_SAMPLE_BYTES / 20));
		let (encoded, _, had_errors) = encoding_rs::GBK.encode(&text);
		assert!(!had_errors, "the fixture itself must be representable in GBK");
		assert!(encoded[DETECTION_SAMPLE_BYTES - 1] >= 0x81, "the sample must end on a lead byte");
		assert_eq!(convert_to_utf8(&encoded), text);
	}

	/// #632: GBK text fell through to the Windows-1252 fallback and came out as mojibake.
	#[test]
	fn detects_gbk_encoded_chinese_text() {
		let original = "你好，世界。这是一个测试。";
		let (encoded, _, had_errors) = encoding_rs::GBK.encode(original);
		assert!(!had_errors, "test setup: GBK must be able to encode this sample");
		assert_eq!(convert_to_utf8(&encoded), original);
	}

	#[test]
	fn detects_big5_encoded_chinese_text() {
		let original = "你好，世界。這是一個測試。";
		let (encoded, _, had_errors) = encoding_rs::BIG5.encode(original);
		assert!(!had_errors, "test setup: Big5 must be able to encode this sample");
		assert_eq!(convert_to_utf8(&encoded), original);
	}

	#[test]
	fn detects_shift_jis_encoded_japanese_text() {
		let original = "こんにちは世界。これはテストです。";
		let (encoded, _, had_errors) = encoding_rs::SHIFT_JIS.encode(original);
		assert!(!had_errors, "test setup: Shift_JIS must be able to encode this sample");
		assert_eq!(convert_to_utf8(&encoded), original);
	}

	#[rstest]
	#[case(b"<meta charset=\"windows-1251\">", Some("windows-1251"))]
	#[case(b"<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=Windows-1251\">", Some("windows-1251"))]
	#[case(b"<meta charset=gb2312>", Some("GBK"))]
	#[case(b"<meta charset='shift_jis'/>", Some("Shift_JIS"))]
	#[case(b"<meta charset=\"utf-16\">", Some("UTF-8"))]
	#[case(b"<meta charset=\"klingon\">", None)]
	#[case(b"<p>no declaration</p>", None)]
	#[case(b"<?xml version=\"1.0\" encoding=\"windows-1250\"?><html>", Some("windows-1250"))]
	fn reads_the_charset_an_html_file_declares(#[case] input: &[u8], #[case] expected: Option<&str>) {
		assert_eq!(html_declared_encoding(input).map(Encoding::name), expected);
	}

	#[test]
	fn test_windows1252() {
		let input = b"caf\xE9";
		assert_eq!(convert_to_utf8(input), "café");
	}

	#[test]
	fn test_iso_8859_1() {
		let input = b"Test\xA0String";
		let result = convert_to_utf8(input);
		assert!(result.contains("Test"));
		assert!(result.contains("String"));
	}

	#[test]
	fn test_utf16le_without_bom_when_pattern_matches() {
		let input = b"H\x00i\x00";
		assert_eq!(convert_to_utf8(input), "H\0i\0");
	}

	#[test]
	fn test_utf32le_ignores_incomplete_trailing_bytes() {
		let input = b"\xFF\xFE\x00\x00A\x00\x00\x00\x99";
		assert_eq!(convert_to_utf8(input), "A");
	}

	#[test]
	fn test_decode_utf32_le_skips_invalid_code_points() {
		let input = [0x00, 0xD8, 0x00, 0x00, 0x41, 0x00, 0x00, 0x00];
		assert_eq!(decode_utf32_le(&input), "A");
	}

	#[test]
	fn test_decode_utf32_be_ignores_incomplete_chunks() {
		let input = [0x00, 0x00, 0x00, 0x41, 0x99];
		assert_eq!(decode_utf32_be(&input), "A");
	}

	#[rstest]
	#[case(b"H\x00i\x00", true)]
	#[case(b"\x00H\x00i", true)]
	#[case(b"Hello", false)]
	#[case(b"", false)]
	fn test_looks_like_utf16_heuristic(#[case] input: &[u8], #[case] expected: bool) {
		assert_eq!(looks_like_utf16(input), expected);
	}

	#[test]
	fn test_convert_to_utf8_falls_back_to_lossy_when_no_viable_decode() {
		let input = b"\x81\x8D";
		assert_eq!(convert_to_utf8(input), "\u{FFFD}\u{FFFD}");
	}

	#[rstest]
	#[case(
		encoding_rs::WINDOWS_1250,
		"Zażółć gęślą jaźń.\nPchnąć w tę łódź jeża lub ośm skrzyń fig.\nĆma i źrebak żują świeżą trawę.\n"
	)]
	#[case(WINDOWS_1252, "Registration of Orator is £15.00 Sterling for UK and Eire, © 1992.")]
	#[case(WINDOWS_1252, "Smørrebrød og æbleskiver på Åland.")]
	#[case(WINDOWS_1252, "It’s a “quoted” word, and that’s all.")]
	fn a_text_file_in_a_single_byte_code_page_is_read_in_it(#[case] encoding: &'static Encoding, #[case] text: &str) {
		assert_eq!(convert_to_utf8(&encoding.encode(text).0), text);
	}

	#[test]
	fn a_dos_text_file_is_read_as_code_page_437() {
		assert_eq!(
			convert_to_utf8(b"\xC9\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xBB\r\nHilfetext f\x81r FILEMAN"),
			"\u{2554}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}\u{2557}\r\nHilfetext f\u{FC}r FILEMAN"
		);
	}

	#[test]
	fn a_gbk_text_file_with_a_doubled_character_is_read_as_gbk() {
		let text = "她的妹妹在学校里读书，每天放学以后都会回家帮妈妈做饭。";
		assert_eq!(convert_to_utf8(&encoding_rs::GBK.encode(text).0), text);
	}

	#[test]
	fn a_book_in_a_national_code_page_is_read_in_it() {
		let (russian, _, _) =
			encoding_rs::WINDOWS_1251.encode("Индийская философия. Глава третья, переход к упанишадам.");
		assert_eq!(
			decode_guessing_code_page(russian.into_owned()),
			"Индийская философия. Глава третья, переход к упанишадам."
		);
		let (western, _, _) = WINDOWS_1252.encode("Índice na Obra, e a História das Lendas.");
		assert_eq!(decode_guessing_code_page(western.into_owned()), "Índice na Obra, e a História das Lendas.");
		assert_eq!(decode_guessing_code_page("already UTF-8: ü".as_bytes().to_vec()), "already UTF-8: ü");
	}
}
