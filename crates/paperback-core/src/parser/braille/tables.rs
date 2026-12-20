//! The liblouis tables `braille-kit` packs into the binary, and the back-translators built from them.
use anyhow::{Context, Result};
pub use braille_kit::{BrailleCode, Table as BrailleTable};
use braille_kit::{Tables, ascii::BrailleAscii};
use louis::{Direction, Translator};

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
	let source = tables.inlined_source(name).with_context(|| format!("Braille table '{name}' could not be read"))?;
	let translator = Translator::from_table_source(&source, Direction::Backward)
		.map_err(|error| anyhow::anyhow!("Braille table '{name}' could not be read: {error}"))?;
	Ok((translator, tables.braille_ascii(name)?))
}
