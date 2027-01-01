//! Print translated to six-dot braille, with something readable for the characters a table doesn't know.
use std::collections::{HashMap, HashSet};

use anyhow::{Result, bail};
use braille_kit::cell::{BLANK, is_cell};
use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use icu_properties::{
	CodePointMapData, CodePointSetData,
	props::{DefaultIgnorableCodePoint, GeneralCategory, GeneralCategoryGroup},
};
use louis::{Emphasis, EmphasisSpan, TranslationOptions, Translator};

use crate::{
	document::{Marker, MarkerType},
	parser::braille::{UNKNOWN_CELL, forward_translator, is_eight_dot},
};

/// Dots 1 to 6, for a character there is no braille for.
const FULL_CELL: char = '\u{283f}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spacing {
	/// Runs of spaces are one, as braille has a single space after a sentence.
	Collapsed,
	/// Every space is kept, and a tab is two, which is what sets a table's cells apart.
	Kept,
}

pub(super) struct Transcriber {
	translator: Translator,
	/// What to translate in place of each of the document's characters the table doesn't know, where there is anything better than its full cell.
	stand_ins: HashMap<char, String>,
	unknown_letters: HashSet<char>,
}

/// The class liblouis's tables declare for an emphasis, or `None` for a marker that isn't one.
pub(super) const fn emphasis_class(mtype: MarkerType) -> Option<&'static str> {
	match mtype {
		MarkerType::Bold => Some("bold"),
		MarkerType::Italic => Some("italic"),
		MarkerType::Underline => Some("underline"),
		_ => None,
	}
}

fn is_mark(character: char) -> bool {
	GeneralCategoryGroup::Mark.contains(CodePointMapData::<GeneralCategory>::new().get(character))
}

/// Characters that only say where a line may break, which some tables write as a hyphen in the middle of the word.
const fn is_line_break_hint(character: char) -> bool {
	matches!(character, '\u{ad}' | '\u{200b}' | '\u{2060}' | '\u{feff}')
}

/// The plain character typesetting uses a finer one for.
const fn plain(character: char) -> Option<&'static str> {
	match character {
		'\u{2010}'..='\u{2015}' | '\u{2212}' | '•' | '◦' | '▪' | '●' | '○' | '■' | '□' => Some("-"),
		'‘' | '’' | '‚' | '‛' | '′' | '‹' | '›' => Some("'"),
		'“' | '”' | '„' | '‟' | '″' | '«' | '»' => Some("\""),
		_ => None,
	}
}

impl Transcriber {
	pub(super) fn new(table: &str, content: &str) -> Result<Self> {
		let translator = forward_translator(table)?;
		if is_eight_dot(table, &translator) {
			bail!("The braille table '{table}' is for eight-dot braille, and a BRF file holds only six-dot");
		}
		let composed = ComposingNormalizerBorrowed::new_nfc().normalize(content);
		let characters: HashSet<char> = content.chars().chain(composed.chars()).collect();
		let mut stand_ins = HashMap::new();
		let mut unknown_letters = HashSet::new();
		for character in characters {
			if character.is_whitespace() || is_cell(character) {
				continue;
			}
			match written_as(&translator, character) {
				Written::Itself => {}
				Written::As(stand_in) => {
					stand_ins.insert(character, stand_in);
				}
				Written::Unknown => {
					if character.is_alphabetic() {
						unknown_letters.insert(character);
					}
				}
			}
		}
		Ok(Self { translator, stand_ins, unknown_letters })
	}

	pub(super) fn is_unknown_letter(&self, character: char) -> bool {
		self.unknown_letters.contains(&character)
	}

	/// `text` in braille, a blank cell for each space. Text that is braille already, as a braille book's is, stays as it is.
	pub(super) fn transcribe(&self, text: &str, spacing: Spacing, emphasis: &[Marker]) -> String {
		if text.contains(is_cell) && !text.contains(char::is_alphanumeric) {
			let braille = text.chars().map(|character| if character.is_whitespace() { BLANK } else { character });
			return six_dot(braille);
		}
		let (prepared, places) = self.prepare(text, spacing);
		let emphasis: Emphasis = emphasis
			.iter()
			.filter_map(|marker| {
				let place = |offset: usize| places.get(offset).or_else(|| places.last()).copied().unwrap_or_default();
				let from = marker.position.get();
				Some(EmphasisSpan::new(emphasis_class(marker.mtype)?, place(from)..place(from + marker.length.get())))
			})
			.collect();
		let options = TranslationOptions::default().with_emphasis(emphasis);
		six_dot(self.translator.translate_with_options(&prepared, &options).output().chars())
	}

	/// The text to translate, and where in it each character of `text` went, with one place more for its end.
	fn prepare(&self, text: &str, spacing: Spacing) -> (String, Vec<usize>) {
		let mut prepared = String::with_capacity(text.len());
		let mut len = 0;
		let mut places = Vec::with_capacity(text.len() + 1);
		let mut characters = text.trim_end().chars().peekable();
		let mut cluster = String::new();
		while let Some(character) = characters.next() {
			places.push(len);
			if character.is_whitespace() {
				let spaces = match spacing {
					Spacing::Collapsed if prepared.is_empty() || prepared.ends_with(' ') => "",
					Spacing::Kept if character == '\t' => "  ",
					_ => " ",
				};
				prepared.push_str(spaces);
				len += spaces.len();
				continue;
			}
			cluster.clear();
			cluster.push(character);
			while let Some(mark) = characters.next_if(|&next| is_mark(next)) {
				places.push(len);
				cluster.push(mark);
			}
			// Tables know é as one character, and a book may write it as two.
			let composed = ComposingNormalizerBorrowed::new_nfc().normalize(&cluster);
			for character in composed.chars() {
				let before = prepared.len();
				match self.stand_ins.get(&character) {
					Some(stand_in) => prepared.push_str(stand_in),
					None => prepared.push(character),
				}
				len += prepared[before..].chars().count();
			}
		}
		places.push(len);
		(prepared, places)
	}
}

/// How a character gets into braille.
enum Written {
	Itself,
	As(String),
	/// As a full cell, since the table doesn't know it and nothing can stand in for it.
	Unknown,
}

fn written_as(translator: &Translator, character: char) -> Written {
	if character.is_control() || is_line_break_hint(character) {
		return Written::As(String::new());
	}
	let is_unknown = |text: &str| translator.translate(text).contains(UNKNOWN_CELL);
	if !is_unknown(&character.to_string()) {
		return Written::Itself;
	}
	if is_mark(character) || CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(character) {
		return Written::As(String::new());
	}
	let decomposed =
		DecomposingNormalizerBorrowed::new_nfkd().normalize(character.encode_utf8(&mut [0; 4])).into_owned();
	let without_marks: String = decomposed.chars().filter(|&part| !is_mark(part)).collect();
	[decomposed, without_marks]
		.into_iter()
		.chain(plain(character).map(str::to_owned))
		.find(|text| !text.trim().is_empty() && !is_unknown(text))
		.map_or(Written::Unknown, Written::As)
}

/// The cells a Braille Ready File can hold: dots 7 and 8 are dropped, and anything that isn't braille, which a table can let through, is an unknown character.
fn six_dot(braille: impl Iterator<Item = char>) -> String {
	braille
		.map(|cell| match cell {
			' ' => BLANK,
			cell if is_cell(cell) => char::from_u32(u32::from(cell) & !0xc0).unwrap_or(FULL_CELL),
			_ => FULL_CELL,
		})
		.collect()
}
