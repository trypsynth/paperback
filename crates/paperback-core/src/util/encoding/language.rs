//! The reader's language as a hint to which single-byte encoding a text is in, since those can't be told apart by their bytes alone (#1340).

use std::{collections::HashSet, ops::RangeInclusive};

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, IBM866, WINDOWS_1252};
use patois::LanguageManager;

/// One letter Windows-1252 lacks can be another language's: a lone `ñ` reads as the Polish `ń`.
const LETTERS_NEEDED: usize = 2;

/// With this many letters to go by, the detector knows another script by itself, while the hint still turns Greek into Cyrillic.
const LETTERS_NEEDING_NO_HINT: usize = 100;

#[derive(PartialEq, Eq)]
enum Letters {
	/// The letters a language written in the Latin alphabet adds to it, in lower case.
	Latin(&'static str),
	Script(RangeInclusive<char>),
}

struct Language {
	codes: &'static [&'static str],
	/// The detector weighs its guess by the top-level domain a page came from, which stands for the language here.
	domain: &'static [u8],
	letters: Letters,
}

const CYRILLIC: Letters = Letters::Script('\u{400}'..='\u{4FF}');

/// Serbian and Bosnian are written in both alphabets.
static LANGUAGES: &[Language] = &[
	Language { codes: &["pl"], domain: b"pl", letters: Letters::Latin("ąćęłńóśźż") },
	Language { codes: &["cs"], domain: b"cz", letters: Letters::Latin("áčďéěíňóřšťúůýž") },
	Language { codes: &["sk"], domain: b"sk", letters: Letters::Latin("áäčďéíĺľňóôŕšťúýž") },
	Language { codes: &["hu"], domain: b"hu", letters: Letters::Latin("áéíóöőúüű") },
	Language { codes: &["ro"], domain: b"ro", letters: Letters::Latin("ăâîşţșț") },
	Language { codes: &["sl", "hr", "bs", "sr"], domain: b"hr", letters: Letters::Latin("čćđšž") },
	Language { codes: &["ru"], domain: b"ru", letters: CYRILLIC },
	Language { codes: &["uk"], domain: b"ua", letters: CYRILLIC },
	Language { codes: &["be"], domain: b"by", letters: CYRILLIC },
	Language { codes: &["bg"], domain: b"bg", letters: CYRILLIC },
	Language { codes: &["mk"], domain: b"mk", letters: CYRILLIC },
	Language { codes: &["sr", "bs"], domain: b"rs", letters: CYRILLIC },
	Language { codes: &["el"], domain: b"gr", letters: Letters::Script('\u{370}'..='\u{3FF}') },
	Language { codes: &["tr"], domain: b"tr", letters: Letters::Latin("çğıİöşüâîû") },
	Language { codes: &["lt"], domain: b"lt", letters: Letters::Latin("ąčęėįšųūž") },
	Language { codes: &["lv"], domain: b"lv", letters: Letters::Latin("āčēģīķļņšūž") },
	Language { codes: &["he"], domain: b"il", letters: Letters::Script('\u{590}'..='\u{5FF}') },
	Language { codes: &["ar", "fa"], domain: b"sa", letters: Letters::Script('\u{600}'..='\u{6FF}') },
	Language { codes: &["th"], domain: b"th", letters: Letters::Script('\u{E00}'..='\u{E7F}') },
];

/// The app's language, or the system's where the app is in English, which is also what it falls back to for a language it isn't translated into, such as Slovak.
pub(super) fn reader_language() -> String {
	let language = patois::locale();
	if primary(&language) == "en" { LanguageManager::system_language() } else { language }
}

fn primary(language: &str) -> String {
	language.split(['-', '_', '.']).next().unwrap_or_default().to_ascii_lowercase()
}

/// The single-byte encoding `sample` reads as `language` in, if any. Only a hint, so a long text in another script is read in that, and any other text `language`'s letters wouldn't spell is left to be detected without it.
pub(super) fn encoding_in(sample: &[u8], is_whole: bool, is_dos: bool, language: &str) -> Option<&'static Encoding> {
	let code = primary(language);
	let mut languages = LANGUAGES.iter().filter(|language| language.codes.contains(&code.as_str()));
	let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
	detector.feed(sample, is_whole);
	let unhinted = detector.guess(None, Utf8Detection::Deny);
	let unhinted_text = unhinted.decode_without_bom_handling(sample).0;
	let script = LANGUAGES.iter().map(|language| &language.letters).find(|letters| letters.fill(&unhinted_text));
	// Box drawing reads as line upon line of Cyrillic letters.
	if !is_dos && script.is_some_and(|script| languages.clone().all(|language| language.letters != *script)) {
		return Some(unhinted);
	}
	languages.find_map(|language| {
		// Code page 866 draws its boxes with the same bytes as 437, which the detector takes for letters of another encoding.
		let encoding = if is_dos { IBM866 } else { detector.guess(Some(language.domain), Utf8Detection::Deny) };
		let usable = encoding.is_single_byte()
			&& encoding != WINDOWS_1252
			&& language.letters.spell(&encoding.decode_without_bom_handling(sample).0);
		usable.then_some(encoding)
	})
}

impl Letters {
	fn contains(&self, letter: char) -> bool {
		match self {
			Self::Latin(letters) => {
				letters.contains(letter) || letter.to_lowercase().all(|lower| letters.contains(lower))
			}
			// Thai no longer uses this letter, but Chinese punctuation read as Thai is full of it.
			Self::Script(range) => range.contains(&letter) && letter != '\u{E03}',
		}
	}

	/// Whether `text` is plainly in this script, however it was detected.
	fn fill(&self, text: &str) -> bool {
		matches!(self, Self::Script(_))
			&& text.chars().filter(|&letter| self.contains(letter)).nth(LETTERS_NEEDING_NO_HINT - 1).is_some()
			&& self.spell(text)
	}

	fn spell(&self, text: &str) -> bool {
		let chars: Vec<char> = text.chars().collect();
		let (mut fits, mut misfits) = (0usize, 0usize);
		let mut telling = HashSet::new();
		for (index, &letter) in chars.iter().enumerate().filter(|(_, letter)| !letter.is_ascii()) {
			let before = index.checked_sub(1).map(|before| chars[before]).filter(|before| before.is_alphabetic());
			let after = chars.get(index + 1).copied().filter(|after| after.is_alphabetic());
			let neighbours = [before, after];
			// Chinese read as Cyrillic or Greek has capitals in the middle of its words.
			let is_stray_capital = letter.is_uppercase() && before.is_some_and(char::is_lowercase);
			if self.contains(letter) && !is_stray_capital {
				let fits_here = match self {
					// French and Italian have words that are one accented letter, which these languages hardly do.
					Self::Latin(_) => neighbours.iter().any(Option::is_some),
					Self::Script(_) => !neighbours.iter().flatten().any(char::is_ascii),
				};
				if fits_here {
					fits += 1;
					// A legal `§§` is a doubled letter in the Cyrillic and Thai encodings, not a word.
					if !in_windows_1252(letter) && neighbours.iter().flatten().any(|other| *other != letter) {
						telling.insert(letter);
					}
				} else {
					misfits += 1;
				}
			} else if letter.is_alphabetic()
				|| letter.is_control()
				|| letter == char::REPLACEMENT_CHARACTER
				|| (neighbours.iter().all(Option::is_some) && !is_word_punctuation(letter))
			{
				misfits += 1;
			}
		}
		telling.len() >= LETTERS_NEEDED && misfits * 10 <= fits
	}
}

fn in_windows_1252(letter: char) -> bool {
	letter <= '\u{FF}' || matches!(letter, 'Œ' | 'œ' | 'Š' | 'š' | 'Ÿ' | 'Ž' | 'ž' | 'ƒ')
}

const fn is_word_punctuation(symbol: char) -> bool {
	matches!(symbol, '\u{2019}' | '\u{2018}' | '\u{2013}' | '\u{2014}' | '\u{2026}' | '\u{A0}' | '\u{AD}')
}

#[cfg(test)]
mod tests {
	use encoding_rs::{
		BIG5, EUC_JP, EUC_KR, GBK, ISO_8859_2, KOI8_R, SHIFT_JIS, WINDOWS_1250, WINDOWS_1251, WINDOWS_1253,
		WINDOWS_1254, WINDOWS_1255,
	};
	use rstest::rstest;

	use super::{super::convert_for, *};

	fn read(encoding: &'static Encoding, text: &str, language: &str) -> String {
		let (bytes, _, had_errors) = encoding.encode(text);
		assert!(!had_errors, "the text must be representable in {}", encoding.name());
		convert_for(&bytes, || language.to_string())
	}

	#[rstest]
	#[case(WINDOWS_1250, "Dzień dobry, proszę pana.", "pl")]
	#[case(ISO_8859_2, "Zażółć gęślą jaźń. Pchnąć w tę łódź jeża lub ośm skrzyń fig.", "pl_PL")]
	#[case(WINDOWS_1250, "Příliš žluťoučký kůň úpěl ďábelské ódy.", "cs")]
	#[case(WINDOWS_1250, "Vŕba pri ceste, ľahký vánok a ťažký deň.", "sk-SK")]
	#[case(WINDOWS_1250, "Árvíztűrő tükörfúrógép, és a hűtő mögött.", "hu")]
	#[case(WINDOWS_1251, "Привет, мир! Это обычный текст.", "ru")]
	#[case(KOI8_R, "Привет, мир! Это обычный текст на русском языке.", "ru")]
	#[case(IBM866, "Привет, мир! Это обычный текст на русском языке.", "ru")]
	#[case(WINDOWS_1251, "Їжак і ґава жили у лісі, де росли гриби.", "uk")]
	#[case(WINDOWS_1251, "Ово је обичан текст на српском језику.", "sr")]
	#[case(WINDOWS_1250, "Đak je pročitao knjigu, a kuća je mirna. Ćevapčići za večeru.", "sr")]
	#[case(WINDOWS_1253, "Καλημέρα σας, αυτό είναι ένα κείμενο.", "el")]
	#[case(WINDOWS_1254, "Işık ılık süt iç, yağmur yağıyor, şimşek çakıyor.", "tr")]
	fn a_text_in_the_readers_language_is_read_in_its_encoding(
		#[case] encoding: &'static Encoding,
		#[case] text: &str,
		#[case] language: &str,
	) {
		assert_eq!(read(encoding, text, language), text);
	}

	#[rstest]
	#[case(WINDOWS_1252, "Registration of Orator is £15.00 Sterling for UK and Eire, © 1992.")]
	#[case(WINDOWS_1252, "It’s a “quoted” word—and that’s all, naïve café.")]
	#[case(WINDOWS_1252, "Un élève très doué est arrivé à la forêt, où il fut bientôt fêté.")]
	#[case(WINDOWS_1252, "El niño comió en el jardín con la señora Núñez.")]
	#[case(WINDOWS_1252, "La città è più bella, però perché così no? È già lunedì, e può darsi.")]
	#[case(WINDOWS_1252, "Die schöne Müllerin fährt über die Straße.")]
	#[case(WINDOWS_1252, "Smørrebrød og æbleskiver på Åland.")]
	// Two fractions, which are letters in the Cyrillic and Thai encodings.
	#[case(WINDOWS_1252, "Please send me the disk size I have ticked: 5¼\" 360K or 3½\" 720K.")]
	// Doubled signs, which are doubled letters in Thai.
	#[case(WINDOWS_1252, "It’s under 47 U.S.C. §§ 154(i) and 309 – see the Commission’s Order, ¶¶ 3 and 7.")]
	#[case(WINDOWS_1252, "A ação não é só informação, é também coração e opiniões.")]
	#[case(GBK, "你好，世界。这是一个测试。")]
	#[case(SHIFT_JIS, "こんにちは世界。これはテストです。")]
	#[case(GBK, "这是一本很长的中文电子书，用来确认取样检测之后的文字仍然正确。她的妹妹在学校里读书。")]
	#[case(BIG5, "你好，世界。這是一個測試。")]
	#[case(EUC_KR, "안녕하세요. 이것은 한국어로 된 간단한 시험 문서입니다.")]
	#[case(EUC_JP, "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。")]
	fn a_text_in_another_language_is_read_as_it_was_without_the_hint(
		#[case] encoding: &'static Encoding,
		#[case] text: &str,
		#[values(
			"pl", "cs", "sk", "hu", "ro", "hr", "ru", "uk", "sr", "el", "tr", "lt", "lv", "he", "ar", "th", "de", "en"
		)]
		language: &str,
	) {
		assert_eq!(read(encoding, text, language), text);
	}

	#[rstest]
	#[case(
		WINDOWS_1255,
		"בראשית ברא אלהים את השמים ואת הארץ. והארץ היתה תהו ובהו וחשך על פני תהום ורוח אלהים מרחפת על פני המים. ויאמר אלהים יהי אור ויהי אור. וירא אלהים את האור כי טוב."
	)]
	#[case(
		WINDOWS_1253,
		"Όλοι οι άνθρωποι γεννιούνται ελεύθεροι και ίσοι στην αξιοπρέπεια και τα δικαιώματα. Είναι προικισμένοι με λογική και συνείδηση, και οφείλουν να συμπεριφέρονται μεταξύ τους με πνεύμα αδελφοσύνης."
	)]
	#[case(
		KOI8_R,
		"Все люди рождаются свободными и равными в своем достоинстве и правах. Они наделены разумом и совестью и должны поступать в отношении друг друга в духе братства."
	)]
	fn a_long_text_is_read_in_its_own_script_whatever_the_reader_reads(
		#[case] encoding: &'static Encoding,
		#[case] text: &str,
		#[values("en", "ru", "sr", "el", "he", "ar", "th", "pl", "tr")] language: &str,
	) {
		assert_eq!(read(encoding, text, language), text);
	}

	#[test]
	fn russian_dos_text_with_box_drawing_is_not_taken_for_western_dos_text() {
		let text = "╔════════╗\r\nПривет, это справка программы.";
		let bytes = [
			b"\xC9\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xBB\r\n".as_slice(),
			&IBM866.encode(&text[text.find('П').unwrap()..]).0,
		]
		.concat();
		assert_eq!(convert_for(&bytes, || "ru".to_string()), text);
	}

	#[test]
	fn western_dos_text_is_still_read_as_such_for_a_russian_reader() {
		let bytes = b"\xC9\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xCD\xBB\r\nHilfetext f\x81r FILEMAN";
		assert!(convert_for(bytes, || "ru".to_string()).ends_with("für FILEMAN"));
	}

	#[test]
	fn much_box_drawing_is_not_taken_for_a_long_text_in_another_script() {
		let bytes = [b"\xC9".as_slice(), &[0xCD; 60], b"T S", &[0xCD; 60], b"\xBB\r\n\xBA Menu \xBA"].concat();
		assert!(convert_for(&bytes, || "en".to_string()).ends_with("╗\r\n║ Menu ║"));
	}
}
