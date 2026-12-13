use std::mem;

use rayon::prelude::*;

use crate::util::text::is_space_like;

#[derive(Debug, Clone, Default)]
pub struct DocumentStats {
	pub word_count: usize,
	pub line_count: usize,
	pub char_count: usize,
	pub char_count_no_whitespace: usize,
	pub audio_file_count: usize,
	/// `None` when any file's length is unknown, since its placeholder length would make the total hours too long.
	pub audio_total_duration_ms: Option<u64>,
}

#[derive(Default)]
struct ChunkStats {
	char_count: usize,
	char_count_no_whitespace: usize,
	newline_count: usize,
	word_count: usize,
}

/// Chinese and Japanese put no spaces between words, so each Han character or kana counts as a word, as word processors count them. Korean uses spaces. Thai, Lao and Khmer don't, but their letters aren't words, and finding the words takes a dictionary.
fn is_word_by_itself(c: char) -> bool {
	matches!(
		u32::from(c),
		0x3005..=0x3007 // the repeat mark 々, and 〇
			| 0x3040..=0x30FF // Hiragana, Katakana
			| 0x31F0..=0x31FF // Katakana phonetic extensions
			| 0x3400..=0x4DBF // CJK extension A
			| 0x4E00..=0x9FFF // CJK unified ideographs
			| 0xF900..=0xFAFF // CJK compatibility ideographs
			| 0xFF66..=0xFF9F // halfwidth Katakana
			| 0x20000..=0x323AF // CJK extensions B to I
	) && c.is_alphanumeric()
}

/// Chinese and Japanese punctuation, which parts words without a space beside it, as in 。 and ，.
const fn is_cjk_punctuation(c: char) -> bool {
	matches!(c, '\u{3001}'..='\u{3004}' | '\u{3008}'..='\u{3020}' | '\u{30FB}' | '\u{FF01}'..='\u{FF0F}' | '\u{FF1A}'..='\u{FF20}' | '\u{FF3B}'..='\u{FF40}' | '\u{FF5B}'..='\u{FF65}')
}

/// The words in the text between two spaces. Text with no Chinese or Japanese in it is one word, whatever it holds.
#[derive(Default)]
struct Token {
	started: bool,
	words: usize,
	/// Whether the letters or digits being read are already counted, as `2026` is in 2026年.
	in_run: bool,
	has_cjk: bool,
}

impl Token {
	fn push(&mut self, c: char) {
		self.started = true;
		if c.is_ascii() {
			if !self.in_run && c.is_ascii_alphanumeric() {
				self.in_run = true;
				self.words += 1;
			}
		} else if is_word_by_itself(c) {
			self.has_cjk = true;
			self.in_run = false;
			self.words += 1;
		} else if is_cjk_punctuation(c) {
			self.has_cjk = true;
			self.in_run = false;
		} else if !self.in_run && c.is_alphanumeric() {
			self.in_run = true;
			self.words += 1;
		}
	}

	/// Punctuation standing alone between spaces counts as a word, in any language.
	fn finish(&mut self) -> usize {
		let token = mem::take(self);
		if token.has_cjk { token.words.max(1) } else { usize::from(token.started) }
	}
}

fn count_chunk(text: &str) -> ChunkStats {
	let mut stats = ChunkStats::default();
	let mut token = Token::default();
	for c in text.chars() {
		stats.char_count += 1;
		if !is_space_like(c) {
			stats.char_count_no_whitespace += 1;
		}
		if c == '\n' {
			stats.newline_count += 1;
		}
		if c.is_whitespace() {
			stats.word_count += token.finish();
		} else {
			token.push(c);
		}
	}
	stats.word_count += token.finish();
	stats
}

/// Each chunk but the last ends at whitespace, so no word is split between two.
fn split_into_chunks(text: &str, target_chunks: usize) -> Vec<&str> {
	if text.is_empty() || target_chunks <= 1 {
		return vec![text];
	}
	let chunk_len = text.len().div_ceil(target_chunks).max(1);
	let mut chunks = Vec::with_capacity(target_chunks);
	let mut start = 0;
	while start < text.len() {
		let wanted = text.ceil_char_boundary(start + chunk_len);
		let end = text[wanted..].find(char::is_whitespace).map_or(text.len(), |offset| wanted + offset);
		chunks.push(&text[start..end]);
		start = end;
	}
	chunks
}

impl DocumentStats {
	#[must_use]
	pub fn from_text(text: &str) -> Self {
		Self::from_text_with_chunk_count(text, rayon::current_num_threads())
	}

	fn from_text_with_chunk_count(text: &str, target_chunks: usize) -> Self {
		let chunks = split_into_chunks(text, target_chunks);
		let counted: Vec<ChunkStats> = chunks.into_par_iter().map(count_chunk).collect();
		let char_count = counted.iter().map(|chunk| chunk.char_count).sum();
		let char_count_no_whitespace = counted.iter().map(|chunk| chunk.char_count_no_whitespace).sum();
		let newline_count: usize = counted.iter().map(|chunk| chunk.newline_count).sum();
		let word_count = counted.iter().map(|chunk| chunk.word_count).sum();
		let line_count = if text.is_empty() {
			0
		} else if text.ends_with('\n') {
			newline_count
		} else {
			newline_count + 1
		};
		Self { word_count, line_count, char_count, char_count_no_whitespace, ..Self::default() }
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	#[test]
	fn document_stats_counts_words_lines_and_chars() {
		let stats = DocumentStats::from_text("a b\nc");
		assert_eq!(stats.word_count, 3);
		assert_eq!(stats.line_count, 2);
		assert_eq!(stats.char_count, 5);
		assert_eq!(stats.char_count_no_whitespace, 3);
	}

	#[rstest]
	#[case::chinese("这是一本书。你好，世界！", 9)]
	#[case::japanese("これは本です。", 6)]
	#[case::katakana_with_a_dot("ルイ・ブライユ", 6)]
	#[case::a_repeat_mark("時々", 2)]
	#[case::figures_and_latin_letters("2026年，我用Paperback看书", 7)]
	#[case::quotes_shared_with_english("他说：“你好……”", 4)]
	#[case::full_width_space("第一章　开始", 5)]
	#[case::beside_english("the word 本 means book", 5)]
	#[case::korean_uses_spaces("나는 책을 읽는다", 3)]
	#[case::english_punctuation("Let's read—well - try 3.14 e-books.", 6)]
	fn chinese_and_japanese_count_by_the_character(#[case] text: &str, #[case] words: usize) {
		for target_chunks in [1, 2, 3, 7, 64] {
			assert_eq!(DocumentStats::from_text_with_chunk_count(text, target_chunks).word_count, words, "{text}");
		}
	}

	fn naive_stats(text: &str) -> (usize, usize, usize, usize) {
		let char_count = text.chars().count();
		let line_count = text.lines().count();
		let word_count = text.split_whitespace().count();
		let char_count_no_whitespace = text.chars().filter(|c| !is_space_like(*c)).count();
		(word_count, line_count, char_count, char_count_no_whitespace)
	}

	#[rstest]
	#[case("")]
	#[case(" ")]
	#[case("a")]
	#[case("hello world")]
	#[case("a b\nc")]
	#[case("word-boundary straddles the chunk split here on purpose across many words")]
	#[case("   leading and trailing whitespace   ")]
	#[case("line1\nline2\nline3\n")]
	#[case("line1\nline2\nline3")]
	#[case("no newlines at all just words words words")]
	#[case("münchhausen café naïve emoji 🎉🎉 straddling")]
	#[case("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")]
	#[case("x x x x x x x x x x x x x x x x word y y y y y y y y y y y y y y y y")]
	fn from_text_with_chunk_count_matches_naive_single_pass_for_any_chunk_count(#[case] text: &str) {
		let (word_count, line_count, char_count, char_count_no_whitespace) = naive_stats(text);
		for target_chunks in [1, 2, 3, 4, 7, 16, 64] {
			let stats = DocumentStats::from_text_with_chunk_count(text, target_chunks);
			assert_eq!(
				stats.word_count, word_count,
				"word_count mismatch at target_chunks={target_chunks} for {text:?}"
			);
			assert_eq!(
				stats.line_count, line_count,
				"line_count mismatch at target_chunks={target_chunks} for {text:?}"
			);
			assert_eq!(
				stats.char_count, char_count,
				"char_count mismatch at target_chunks={target_chunks} for {text:?}"
			);
			assert_eq!(
				stats.char_count_no_whitespace, char_count_no_whitespace,
				"char_count_no_whitespace mismatch at target_chunks={target_chunks} for {text:?}"
			);
		}
	}

	#[test]
	fn split_into_chunks_never_splits_mid_char_and_preserves_content() {
		let text = "münchhausen café naïve 日本語 emoji 🎉🎉 straddling boundaries on purpose";
		for target_chunks in [1, 2, 3, 5, 8, 32] {
			let chunks = split_into_chunks(text, target_chunks);
			assert_eq!(chunks.concat(), text);
			for chunk in &chunks {
				assert!(text.contains(chunk));
			}
		}
	}
}
