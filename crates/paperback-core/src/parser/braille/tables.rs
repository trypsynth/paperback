//! The liblouis tables built into the binary, and the translators built from them.
mod not_six_dot;

use anyhow::{Context, Result};
pub use braille_kit::{BrailleCode, Table as BrailleTable, TableCode};
use braille_kit::{Tables, ascii::BrailleAscii, cell::is_eight_dot as is_eight_dot_cell};
use louis::{Direction, TableProvider, Translator};

use self::not_six_dot::NOT_SIX_DOT;

/// The commonest code in Braille Ready Files, which a reader who has not picked a table most likely has.
pub const DEFAULT_TABLE: &str = "en-ueb-g2.ctb";

fn tables() -> &'static Tables {
	Tables::embedded()
}

/// The tables a reader can choose, sorted by name: whole tables, not the `.cti` and `.uti` pieces they include or the display tables.
#[must_use]
pub fn braille_tables() -> &'static [BrailleTable] {
	tables().translation_tables()
}

/// Those of [`braille_tables`] a Braille Ready File can be written with.
pub fn six_dot_tables() -> impl Iterator<Item = &'static BrailleTable> {
	braille_tables().iter().filter(|table| !NOT_SIX_DOT.contains(&table.file_name()))
}

/// Those of [`six_dot_tables`] an eBraille book can name the code of.
pub fn ebraille_tables() -> impl Iterator<Item = &'static BrailleTable> {
	six_dot_tables().filter(|table| code_for_table(table.file_name()).is_some())
}

/// The braille code the table `name` writes, as eBraille names it, or `None` for one that isn't for books, such as chess.
#[must_use]
pub fn code_for_table(name: &str) -> Option<&'static TableCode> {
	tables().code_for_table(name)
}

/// [`chosen_table`] for writing a Braille Ready File: the default, too, when the table picked can't write one.
#[must_use]
pub fn chosen_six_dot_table(setting: &str) -> &'static str {
	let table = chosen_table(setting);
	if NOT_SIX_DOT.contains(&table) { DEFAULT_TABLE } else { table }
}

/// The table for a braille code a book names, or `None` when no table matches.
#[must_use]
pub fn table_for_code(code: BrailleCode) -> Option<&'static str> {
	tables().table_for_code(code)
}

/// The table a reader picked, read from its saved setting, or the default when the setting names no table Paperback has, as after an update drops one.
#[must_use]
pub fn chosen_table(setting: &str) -> &'static str {
	table_name(renamed(setting)).unwrap_or(DEFAULT_TABLE)
}

/// Where liblouis has folded a table into another, the one that took it over, so a reader who picked the old one keeps their language.
fn renamed(name: &str) -> &str {
	match name {
		// liblouis 3.40 merged it into the grade 1 table.
		"es.tbl" => "es-g1.ctb",
		name => name,
	}
}

/// The table named `name`, as a `'static` name, or `None` when there is no such table.
#[must_use]
pub fn table_name(name: &str) -> Option<&'static str> {
	tables().table(name).map(BrailleTable::file_name)
}

/// The language of a table, without its region, from its metadata, or from its name when it has none, as `es-g1.ctb` doesn't.
pub(super) fn table_language(name: &str) -> String {
	tables().language(name)
}

/// A back-translator for the table `name`, and the cell each character of its braille ASCII stands for.
///
/// # Errors
///
/// Returns an error if there is no such table, or louis-rs cannot compile it.
pub fn back_translator(name: &str) -> Result<(Translator, BrailleAscii)> {
	let tables = tables();
	let translator = Translator::with_provider(&[name], Direction::Backward, tables)
		.with_context(|| format!("Braille table '{name}' could not be read"))?;
	Ok((translator, tables.braille_ascii(name)?))
}

/// What [`forward_translator`] writes a character its table doesn't know as: all eight dots, which in six-dot braille is a full cell. The full cell itself is a letter in many languages, such as é in French.
pub(crate) const UNKNOWN_CELL: char = '\u{28ff}';

/// Paperback's tables, with one more that says how to write an unknown character, which liblouis otherwise spells out as a hex code in the middle of the text.
struct TablesWithUnknownCell;

impl TablesWithUnknownCell {
	const NAME: &str = "paperback-unknown-cell";
}

impl TableProvider for TablesWithUnknownCell {
	fn table(&self, name: &str) -> Option<String> {
		if name == Self::NAME { Some("undefined 12345678\n".to_string()) } else { TableProvider::table(tables(), name) }
	}
}

/// A translator from print to braille for the table `name`.
///
/// # Errors
///
/// Returns an error if there is no such table, or louis-rs cannot compile it.
pub(crate) fn forward_translator(name: &str) -> Result<Translator> {
	Translator::with_provider(&[name, TablesWithUnknownCell::NAME], Direction::Forward, &TablesWithUnknownCell)
		.with_context(|| format!("Braille table '{name}' could not be read"))
}

/// Whether the table `name`, which `translator` was built from, is for eight-dot braille, which no Braille Ready File can hold.
pub(crate) fn is_eight_dot(name: &str, translator: &Translator) -> bool {
	let metadata = |key| tables().table(name).and_then(|table| table.get(key));
	let says_eight = metadata("dots") == Some("8");
	// The metadata alone misleads both ways: many computer braille tables have none, and some literary ones say 8 for the sake of a few signs. A literary table that says nothing can still write foreign letters with eight dots.
	let is_literary = metadata("type") == Some("literary");
	if says_eight == is_literary {
		translator
			.translate("abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789")
			.contains(|cell| cell != UNKNOWN_CELL && is_eight_dot_cell(cell))
	} else {
		says_eight
	}
}

#[cfg(test)]
mod tests {
	use rayon::prelude::*;

	use super::*;

	#[test]
	fn six_dot_tables_are_those_a_braille_ready_file_can_be_written_with() {
		let writes_six_dots = |table: &BrailleTable| {
			let name = table.file_name();
			forward_translator(name).is_ok_and(|translator| !is_eight_dot(name, &translator))
		};
		let tables = braille_tables();
		let found: Vec<&str> =
			tables.par_iter().filter(|table| !writes_six_dots(table)).map(BrailleTable::file_name).collect();
		for name in &found {
			assert!(
				NOT_SIX_DOT.contains(name),
				"{name} can't write a Braille Ready File, so it belongs in NOT_SIX_DOT"
			);
		}
		for name in NOT_SIX_DOT {
			assert!(
				found.contains(name),
				"{name} can write a Braille Ready File, or is gone, so it leaves NOT_SIX_DOT"
			);
		}
	}

	#[test]
	fn a_table_that_cannot_write_a_braille_ready_file_gives_way_to_the_default() {
		assert_eq!(chosen_six_dot_table("de-g2.ctb"), "de-g2.ctb");
		assert_eq!(chosen_six_dot_table("en-us-comp8.ctb"), DEFAULT_TABLE);
		assert_eq!(chosen_six_dot_table("no-such-table.ctb"), DEFAULT_TABLE);
	}
}
