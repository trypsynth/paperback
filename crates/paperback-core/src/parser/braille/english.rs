//! Which of the two English braille codes a book is in. A Braille Ready File doesn't say, and EBAE, which most older American books are in, comes out garbled through the UEB table a reader has by default, as UEB does through the EBAE table.
use braille_kit::{Page, cell::north_american_ascii};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EnglishCode {
	Ebae,
	Ueb,
}

/// The code the pages are in, from signs only one of the two uses, or `None` when they don't say clearly, as a short note or a book in another language doesn't.
///
/// EBAE's signs are contractions UEB dropped: "to", "into" and "by" joined to the next word, "com" at the start of a word, and "ble" after a letter, which in UEB starts a number there. EBAE's parentheses open with the same cell. UEB's are its round brackets, capital passages and grade 1 passages, which EBAE doesn't have. Each code's books carry dozens of their own signs and next to none of the other's.
pub(super) fn english_code(pages: &[Page]) -> Option<EnglishCode> {
	let (mut ebae, mut ueb) = (0_usize, 0_usize);
	for line in pages.iter().flatten() {
		let ascii: String = line.chars().map(|cell| north_american_ascii(cell).unwrap_or(' ')).collect();
		ueb += ["\"<", "\">", ",,,", ";;;"].iter().map(|sign| ascii.matches(sign).count()).sum::<usize>();
		ebae += ascii.split(' ').map(ebae_signs).sum::<usize>();
	}
	if ebae >= 10 && ebae >= 8 * (ueb + 1) {
		Some(EnglishCode::Ebae)
	} else if ueb >= 5 && ueb >= 8 * (ebae + 1) {
		Some(EnglishCode::Ueb)
	} else {
		None
	}
}

fn ebae_signs(word: &str) -> usize {
	let cells: Vec<char> = word.chars().collect();
	let is_letter = |at: usize| cells.get(at).is_some_and(char::is_ascii_alphabetic);
	// A word goes on with a letter or a contraction such as "the", which these cells stand for.
	let goes_on = |at: usize| is_letter(at) || cells.get(at).is_some_and(|cell| "!&=()*%?$]\\[+/".contains(*cell));
	let joined = match cells.as_slice() {
		['6' | '0' | '-' | '7', ..] => goes_on(1),
		['9', '6', ..] => goes_on(2),
		_ => false,
	};
	// A number sign after a letter starts a number in either code when digits, a decimal point or a comma follow it.
	let ble = (1..cells.len())
		.filter(|&at| {
			cells[at] == '#'
				&& is_letter(at - 1)
				&& !cells.get(at + 1).is_some_and(|next| "ABCDEFGHIJ41".contains(*next))
		})
		.count();
	usize::from(joined) + ble
}

/// The table to read the pages with: the reader's, unless it is one of the English codes' tables and the pages are clearly in the other code, when that code's grade 2 table. A reader who picked another language's table, or computer braille, keeps it.
pub(super) fn table_for(pages: &[Page], chosen: &'static str) -> &'static str {
	let code = match chosen {
		"en-us-g1.ctb" | "en-us-g2.ctb" => EnglishCode::Ebae,
		"en-ueb-g1.ctb" | "en-ueb-g2.ctb" => EnglishCode::Ueb,
		_ => return chosen,
	};
	match english_code(pages) {
		Some(EnglishCode::Ebae) if code == EnglishCode::Ueb => "en-us-g2.ctb",
		Some(EnglishCode::Ueb) if code == EnglishCode::Ebae => "en-ueb-g2.ctb",
		_ => chosen,
	}
}
