//! Formulas as text. Every formula is parsed to `AsciiMath`, which is what saved positions count in; the display step and read aloud make the other forms from the `MathML` its marker keeps.
//!
//! `MathCAT`'s state is per thread, so it is initialized lazily, including on rayon's workers.
use std::{
	cell::{Cell, RefCell},
	collections::HashMap,
	panic,
	sync::{LazyLock, Mutex, Once, OnceLock},
};

use crate::util::text::collapse_whitespace;

const MAX_CACHE_BYTES: usize = 32 * 1024 * 1024;

/// What a document's formulas are shown as.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum MathForm {
	#[default]
	AsciiMath,
	Words,
	Nemeth,
	Ueb,
}

impl MathForm {
	pub const ALL: [Self; 4] = [Self::AsciiMath, Self::Words, Self::Nemeth, Self::Ueb];

	/// How the config keeps it.
	#[must_use]
	pub const fn key(self) -> &'static str {
		match self {
			Self::AsciiMath => "asciimath",
			Self::Words => "words",
			Self::Nemeth => "nemeth",
			Self::Ueb => "ueb",
		}
	}

	/// The default for a key this version doesn't know.
	#[must_use]
	pub fn from_key(key: &str) -> Self {
		Self::ALL.into_iter().find(|form| form.key() == key).unwrap_or_default()
	}

	const fn braille_code(self) -> &'static str {
		match self {
			Self::AsciiMath | Self::Words => "ASCIIMath",
			Self::Nemeth => "Nemeth",
			Self::Ueb => "UEB",
		}
	}
}

/// A form, with the language `MathCAT` says it in, which only words have.
type Style = (MathForm, String);

#[derive(Default)]
struct Cache {
	styles: HashMap<Style, HashMap<String, Option<String>>>,
	bytes: usize,
}

// Share repeated expressions across sections without retaining an unbounded history of books.
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));

thread_local! {
	/// The style this thread's `MathCAT` is set to; `None` before it is initialized, or where that failed.
	static STYLE: RefCell<Option<Style>> = const { RefCell::new(None) };
	static IN_MATHCAT: Cell<bool> = const { Cell::new(false) };
}

/// `MathCAT` catches its own panics, but replaces the app's panic hook with one that says nothing, so every later crash went unrecorded. This puts the app's back, which hears of any panic that isn't `MathCAT`'s.
fn keep_panic_hook() {
	static KEEP: Once = Once::new();
	KEEP.call_once(|| {
		let ours = panic::take_hook();
		libmathcat::init_panic_handler();
		drop(panic::take_hook());
		panic::set_hook(Box::new(move |info| {
			if IN_MATHCAT.try_with(Cell::get).unwrap_or(false) {
				tracing::debug!(%info, "MathCAT panicked on an expression");
			} else {
				ours(info);
			}
		}));
	});
}

fn in_mathcat<T>(work: impl FnOnce() -> T) -> T {
	keep_panic_hook();
	IN_MATHCAT.set(true);
	let result = work();
	IN_MATHCAT.set(false);
	result
}

/// Sets this thread's `MathCAT` up for `style`; false when it can't be.
fn set_style(style: &Style) -> bool {
	STYLE.with_borrow_mut(|current| {
		if current.as_ref() == Some(style) {
			return true;
		}
		let is_new = current.take().is_none();
		let result = in_mathcat(|| {
			if is_new {
				// The rules live in the binary's embedded zip vfs, not on disk, but MathCAT still requires a rules dir.
				libmathcat::set_rules_dir("Rules")?;
				// Otherwise MathCAT re-reads its preference files on every call, resetting the ones set below.
				libmathcat::set_preference("CheckRuleFiles", "None")?;
			}
			libmathcat::set_preference("Language", if style.1.is_empty() { "en" } else { &style.1 })?;
			// ASCIIMath is a text notation, despite being exposed through MathCAT's braille API.
			libmathcat::set_preference("BrailleCode", style.0.braille_code())
		});
		if let Err(error) = result {
			tracing::warn!(%error, ?style, "failed to set MathCAT up");
			return false;
		}
		*current = Some(style.clone());
		true
	})
}

/// `None` where `MathCAT` can't write `mathml` that way, or it comes out empty.
fn render(mathml: &str, form: MathForm, language: &str) -> Option<String> {
	let style = (form, language.to_string());
	// Whitespace isn't collapsed in the key because it can be significant inside mtext and attribute values.
	if let Some(hit) = CACHE.lock().unwrap().styles.get(&style).and_then(|cached| cached.get(mathml)) {
		return hit.clone();
	}
	if !set_style(&style) {
		return None;
	}
	// Convert outside the lock so independent EPUB sections remain parallel.
	let result = in_mathcat(|| {
		libmathcat::set_mathml(mathml)?;
		if form == MathForm::Words { libmathcat::get_spoken_text() } else { libmathcat::get_braille("") }
	});
	let rendered = match result {
		Ok(text) => normalized_text(&text),
		Err(error) => {
			tracing::debug!(%error, "MathCAT rejected an expression; using alternative text");
			None
		}
	};
	let bytes = mathml.len() + rendered.as_ref().map_or(0, String::len);
	if bytes <= MAX_CACHE_BYTES {
		let mut cache = CACHE.lock().unwrap();
		if cache.bytes + bytes > MAX_CACHE_BYTES {
			// TODO: move to an LRU cache instead of wiping completely.
			*cache = Cache::default();
		}
		if cache.styles.entry(style).or_default().insert(mathml.to_string(), rendered.clone()).is_none() {
			cache.bytes += bytes;
		}
	}
	rendered
}

pub(crate) fn normalized_text(text: &str) -> Option<String> {
	let text = collapse_whitespace(text).trim().to_string();
	(!text.is_empty()).then_some(text)
}

pub(crate) fn ascii_math(mathml: &str) -> Option<String> {
	render(mathml, MathForm::AsciiMath, "")
}

/// `mathml` as text to read. `language` is what words are written in, English where `MathCAT` has no words in it.
pub(crate) fn shown(mathml: &str, form: MathForm, language: &str) -> Option<String> {
	if form != MathForm::Words {
		return render(mathml, form, "");
	}
	let language = spoken_language(language).unwrap_or("en");
	let words = render(mathml, form, language)?;
	// Its spelling of the letter a, so that a synthesizer doesn't say it as the article.
	Some(if language.starts_with("en") && words.contains("eigh") {
		words
			.split(' ')
			.map(|word| {
				word.strip_prefix("eigh")
					.filter(|rest| !rest.starts_with(char::is_alphabetic))
					.map_or_else(|| word.to_string(), |rest| format!("a{rest}"))
			})
			.collect::<Vec<_>>()
			.join(" ")
	} else {
		words
	})
}

/// `mathml` as a voice of `language` says it, or `None` where `MathCAT` has no words in that language.
pub(crate) fn spoken(mathml: &str, language: &str) -> Option<String> {
	render(mathml, MathForm::Words, spoken_language(language)?)
}

/// `MathCAT`'s name for `language`, a tag such as `pt-BR` or `pt_br`: its own regional words if there are any, or the language's.
fn spoken_language(language: &str) -> Option<&'static str> {
	static LANGUAGES: OnceLock<Vec<String>> = OnceLock::new();
	let languages = LANGUAGES.get_or_init(|| {
		set_style(&(MathForm::AsciiMath, String::new()));
		in_mathcat(libmathcat::get_supported_languages).unwrap_or_default()
	});
	let tag = language.to_lowercase().replace('_', "-");
	let primary = match tag.split('-').next().unwrap_or_default() {
		// Norwegian written without saying which, which in books is nearly always Bokmål.
		"no" => "nb",
		primary => primary,
	};
	languages
		.iter()
		.find(|known| **known == tag)
		.or_else(|| languages.iter().find(|known| *known == primary))
		.map(String::as_str)
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	const HALF_A: &str = "<math><mfrac><mi>a</mi><mn>2</mn></mfrac><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup></math>";

	#[test]
	fn a_formula_is_written_in_each_form() {
		assert_eq!(shown(HALF_A, MathForm::AsciiMath, "en").as_deref(), Some("a/2+x^2"));
		assert_eq!(shown(HALF_A, MathForm::Words, "en").as_deref(), Some("a over 2 plus x squared"));
		let (nemeth, ueb) =
			(shown(HALF_A, MathForm::Nemeth, "en").unwrap(), shown(HALF_A, MathForm::Ueb, "en").unwrap());
		assert!(nemeth.chars().chain(ueb.chars()).all(|c| ('\u{2800}'..='\u{28ff}').contains(&c)), "{nemeth} {ueb}");
		assert_ne!(nemeth, ueb);
		// The thread's MathCAT was left set to UEB.
		assert_eq!(ascii_math("<math><mi>y</mi><mo>=</mo><mn>1</mn></math>").as_deref(), Some("y = 1"));
	}

	#[test]
	fn a_voice_is_given_the_letter_a_as_a_sound() {
		assert_eq!(spoken(HALF_A, "en-US").as_deref(), Some("eigh over 2 plus x squared"));
	}

	#[rstest]
	#[case("en_US", Some("en"))]
	#[case("en-GB", Some("en-gb"))]
	#[case("pt_br", Some("pt"))]
	#[case("zh_CN", Some("zh-cn"))]
	#[case("no", Some("nb"))]
	#[case("cs", None)]
	#[case("", None)]
	fn a_language_finds_its_words(#[case] tag: &str, #[case] expected: Option<&str>) {
		assert_eq!(spoken_language(tag), expected);
	}

	#[test]
	fn words_are_in_the_language_asked_for_or_english() {
		let plus = "<math><mi>x</mi><mo>+</mo><mn>1</mn></math>";
		assert_eq!(shown(plus, MathForm::Words, "cs"), shown(plus, MathForm::Words, "en"));
		assert_ne!(shown(HALF_A, MathForm::Words, "de"), shown(HALF_A, MathForm::Words, "en"));
		assert_eq!(spoken(plus, "cs"), None);
	}

	#[test]
	fn a_key_comes_back_as_its_form() {
		assert!(MathForm::ALL.into_iter().all(|form| MathForm::from_key(form.key()) == form));
		assert_eq!(MathForm::from_key("from a later version"), MathForm::AsciiMath);
	}
}
