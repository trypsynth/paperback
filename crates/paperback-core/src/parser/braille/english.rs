//! Which of the two English braille codes a book is read in. A Braille Ready File doesn't say, and EBAE, which most older American books are in, comes out garbled through the UEB table a reader has by default, as UEB does through the EBAE table.
use braille_kit::{
	Page,
	english::{EnglishCode, code_of},
};

/// The table to read the pages with: the reader's, unless it is one of the English codes' tables and the pages are clearly in the other code, when that code's grade 2 table. A reader who picked another language's table, or computer braille, keeps it.
pub(super) fn table_for(pages: &[Page], chosen: &'static str) -> &'static str {
	let code = match chosen {
		"en-us-g1.ctb" | "en-us-g2.ctb" => EnglishCode::Ebae,
		"en-ueb-g1.ctb" | "en-ueb-g2.ctb" => EnglishCode::Ueb,
		_ => return chosen,
	};
	code_of(pages).filter(|&found| found != code).map_or(chosen, EnglishCode::grade2_table)
}
