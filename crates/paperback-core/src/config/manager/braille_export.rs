//! What the last braille export was made with, for the next one to start from.
use std::ops::RangeInclusive;

use super::ConfigManager;
use crate::{
	export::{
		brf::{BrfOptions, DEFAULT_CELLS_PER_LINE, DEFAULT_LINES_PER_PAGE},
		ebraille::EbrailleOptions,
	},
	parser::braille,
};

const TABLE_KEY: &str = "export_braille_table";
const CELLS_KEY: &str = "export_braille_cells_per_line";
const LINES_KEY: &str = "export_braille_lines_per_page";
const PRODUCER_KEY: &str = "export_ebraille_producer";

/// From narrow pocket displays to the widest embossers.
pub const CELLS_PER_LINE: RangeInclusive<i32> = 10..=100;
pub const LINES_PER_PAGE: RangeInclusive<i32> = 5..=100;

impl ConfigManager {
	/// The choices of the last export, or before there is one, letter-size paper and the table braille books are read with.
	#[must_use]
	pub fn last_brf_options(&self) -> BrfOptions {
		let size = |key, default: usize, range: RangeInclusive<i32>| {
			let (least, most) = range.into_inner();
			let saved = self.get_app_int(key, i32::try_from(default).unwrap_or(most));
			usize::try_from(saved.clamp(least, most)).unwrap_or(default)
		};
		BrfOptions {
			table: self.last_export_table(),
			cells_per_line: size(CELLS_KEY, DEFAULT_CELLS_PER_LINE, CELLS_PER_LINE),
			lines_per_page: size(LINES_KEY, DEFAULT_LINES_PER_PAGE, LINES_PER_PAGE),
		}
	}

	/// The table is only kept when the reader was asked for it, as they aren't for a braille book.
	pub fn remember_brf_options(&mut self, options: &BrfOptions, asked_for_table: bool) {
		if asked_for_table {
			self.set_app_string(TABLE_KEY, options.table);
		}
		// A size too big to save is brought into range when it is read back.
		self.set_app_int(CELLS_KEY, i32::try_from(options.cells_per_line).unwrap_or(i32::MAX));
		self.set_app_int(LINES_KEY, i32::try_from(options.lines_per_page).unwrap_or(i32::MAX));
	}

	/// The table of the last export, if an eBraille book can name its code.
	#[must_use]
	pub fn last_ebraille_table(&self) -> &'static str {
		let last = self.last_export_table();
		if braille::code_for_table(last).is_some() { last } else { braille::DEFAULT_TABLE }
	}

	/// Whoever made the last eBraille book.
	#[must_use]
	pub fn last_braille_producer(&self) -> String {
		self.get_app_string(PRODUCER_KEY, "")
	}

	/// As [`Self::remember_brf_options`].
	pub fn remember_ebraille_options(&mut self, options: &EbrailleOptions, asked_for_table: bool) {
		if asked_for_table {
			self.set_app_string(TABLE_KEY, options.table);
		}
		self.set_app_string(PRODUCER_KEY, &options.details.producer);
	}

	fn last_export_table(&self) -> &'static str {
		let reading_table = self.get_app_string("braille_table", braille::DEFAULT_TABLE);
		braille::chosen_six_dot_table(&self.get_app_string(TABLE_KEY, &reading_table))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::export::ebraille::BookDetails;

	#[test]
	fn the_first_export_starts_from_the_table_books_are_read_with() {
		let mut config = ConfigManager::in_memory();
		assert_eq!(config.last_brf_options(), BrfOptions::default());
		config.set_app_string("braille_table", "de-g2.ctb");
		assert_eq!(config.last_brf_options().table, "de-g2.ctb");
		config.set_app_string("braille_table", "de-de-comp8.ctb");
		assert_eq!(config.last_brf_options().table, braille::DEFAULT_TABLE);
	}

	#[test]
	fn the_next_export_starts_from_the_last_one() {
		let mut config = ConfigManager::in_memory();
		let options = BrfOptions { table: "fr-bfu-g2.ctb", cells_per_line: 32, lines_per_page: 28 };
		config.remember_brf_options(&options, true);
		config.set_app_string("braille_table", "de-g2.ctb");
		assert_eq!(config.last_brf_options(), options);
		assert_eq!(config.last_ebraille_table(), "fr-bfu-g2.ctb");
	}

	#[test]
	fn a_table_nobody_chose_is_not_kept() {
		let mut config = ConfigManager::in_memory();
		config.remember_brf_options(&BrfOptions { cells_per_line: 32, ..BrfOptions::default() }, false);
		config.remember_ebraille_options(&EbrailleOptions::default(), false);
		config.set_app_string("braille_table", "de-g2.ctb");
		let last = config.last_brf_options();
		assert_eq!((last.table, last.cells_per_line), ("de-g2.ctb", 32));
	}

	#[test]
	fn a_size_out_of_range_is_brought_into_it() {
		let mut config = ConfigManager::in_memory();
		config.set_app_int(CELLS_KEY, 3);
		config.set_app_int(LINES_KEY, 4000);
		let options = config.last_brf_options();
		assert_eq!((options.cells_per_line, options.lines_per_page), (10, 100));
	}

	#[test]
	fn a_code_no_book_can_name_gives_way_to_the_default() {
		let mut config = ConfigManager::in_memory();
		let details = BookDetails { producer: "Quiet Press".to_owned(), ..BookDetails::default() };
		config.remember_ebraille_options(&EbrailleOptions { table: "de-g2.ctb", details }, true);
		assert_eq!(config.last_ebraille_table(), "de-g2.ctb");
		assert_eq!(config.last_braille_producer(), "Quiet Press");
		config.remember_brf_options(&BrfOptions { table: "en-chess.ctb", ..BrfOptions::default() }, true);
		assert_eq!(config.last_ebraille_table(), braille::DEFAULT_TABLE);
	}
}
