use anyhow::Result;
use braille_kit::cell::is_cell;

use super::{DocumentError, DocumentSession};
use crate::{
	config::ConfigManager,
	document::ParseSettings,
	export::{
		brf::{self, Brf, BrfOptions},
		ebraille::{self, BookDetail, BookDetails, Ebraille, EbrailleOptions},
	},
	parser::braille::{chosen_six_dot_table, ebraille_tables, six_dot_tables},
};

impl DocumentSession {
	/// Whether the file holds the document in braille, which [`Self::to_brf`] keeps, so that its table goes unused.
	#[must_use]
	pub fn is_from_braille(&self) -> bool {
		self.parsed().braille_source.is_some()
	}

	/// The document as a Braille Ready File. A braille book is read again in its own braille, which translating its print back could only make worse.
	///
	/// # Errors
	///
	/// Returns an error if a braille book can't be read again, or [`brf::render`] can't write with the table.
	pub fn to_brf(&self, forced_extension: &str, options: &BrfOptions) -> Result<Brf> {
		if !self.is_from_braille() || self.shows_braille() {
			return brf::render(&self.handle, options);
		}
		brf::render(&self.in_braille(forced_extension)?.handle, options)
	}

	/// Whether the file holds the document in braille whose code is known, which [`Self::to_ebraille`] keeps, so that its table goes unused.
	#[must_use]
	pub fn has_braille_code(&self) -> bool {
		self.parsed().braille_source.as_ref().is_some_and(|source| source.code().is_some())
	}

	/// The document as an eBraille publication. A braille book is read again in its own braille, as for [`Self::to_brf`].
	///
	/// # Errors
	///
	/// Returns an error if a braille book can't be read again, or [`ebraille::render`] can't write the publication.
	pub fn to_ebraille(&self, forced_extension: &str, options: &EbrailleOptions) -> Result<Ebraille> {
		if !self.is_from_braille() || self.shows_braille() {
			return ebraille::render(&self.handle, options);
		}
		ebraille::render(&self.in_braille(forced_extension)?.handle, options)
	}

	fn shows_braille(&self) -> bool {
		self.parse_settings.keep_braille && self.parsed().buffer.content.contains(is_cell)
	}

	fn in_braille(&self, forced_extension: &str) -> Result<Self> {
		let read = |rendition: Option<String>| {
			let settings = ParseSettings { keep_braille: true, rendition, ..self.parse_settings.clone() };
			let mut session =
				Self::new(&self.file_path, &self.password, forced_extension, settings).map_err(anyhow::Error::msg)?;
			session.set_display_settings(self.display.settings.clone());
			anyhow::Ok(session)
		};
		let session = read(self.parse_settings.rendition.clone())?;
		// The version the reader chose can be the print beside the braille.
		if self.parse_settings.rendition.is_some() && !session.shows_braille() { read(None) } else { Ok(session) }
	}
}

/// The kinds of braille file the phones export.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrailleFormat {
	Brf,
	Ebraille,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleTableFfi {
	pub file_name: String,
	pub label: String,
}

/// What a phone's export screen asks. Each format takes the choices that are its own and leaves the rest.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleExportChoices {
	pub table: String,
	pub cells_per_line: u32,
	pub lines_per_page: u32,
	pub details: BookDetails,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrailleExport {
	pub bytes: Vec<u8>,
	/// Whether the table has no braille for so much of the document that it is likely for another language.
	pub is_wrong_table: bool,
}

impl BrailleExportChoices {
	fn brf_options(&self) -> BrfOptions {
		let size = |number: u32| usize::try_from(number).unwrap_or(usize::MAX);
		BrfOptions {
			table: chosen_six_dot_table(&self.table),
			cells_per_line: size(self.cells_per_line),
			lines_per_page: size(self.lines_per_page),
		}
	}

	fn ebraille_options(&self) -> EbrailleOptions {
		EbrailleOptions { table: chosen_six_dot_table(&self.table), details: self.details.trimmed() }
	}
}

/// The tables a reader can export in `format` with, sorted by name.
#[cfg_attr(feature = "uniffi", uniffi::export)]
#[must_use]
pub fn braille_export_tables(format: BrailleFormat) -> Vec<BrailleTableFfi> {
	let tables: Vec<_> = match format {
		BrailleFormat::Brf => six_dot_tables().collect(),
		BrailleFormat::Ebraille => ebraille_tables().collect(),
	};
	tables
		.into_iter()
		.map(|table| BrailleTableFfi { file_name: table.file_name().to_owned(), label: table.label() })
		.collect()
}

/// The first detail a reader still has to give, or correct, before an eBraille book can be made.
#[cfg_attr(feature = "uniffi", uniffi::export)]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands records over by value")]
pub fn missing_book_detail(details: BookDetails) -> Option<BookDetail> {
	details.trimmed().missing()
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl DocumentSession {
	/// Whether the reader chooses the table, which a book already in braille may not need.
	#[must_use]
	pub fn asks_for_braille_table(&self, format: BrailleFormat) -> bool {
		match format {
			BrailleFormat::Brf => !self.is_from_braille(),
			BrailleFormat::Ebraille => !self.has_braille_code(),
		}
	}

	/// Takes as long as reading the document does, so it is called off the main thread.
	///
	/// # Errors
	///
	/// As [`Self::to_brf`] and [`Self::to_ebraille`].
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands records over by value")]
	pub fn export_braille_ffi(
		&self,
		format: BrailleFormat,
		choices: BrailleExportChoices,
	) -> Result<BrailleExport, DocumentError> {
		// The phones only open documents by their own extensions.
		let rendered = match format {
			BrailleFormat::Brf => {
				self.to_brf("", &choices.brf_options()).map(|brf| (brf.text.into_bytes(), brf.coverage))
			}
			BrailleFormat::Ebraille => {
				self.to_ebraille("", &choices.ebraille_options()).map(|ebraille| (ebraille.bytes, ebraille.coverage))
			}
		};
		match rendered {
			Ok((bytes, coverage)) => Ok(BrailleExport { bytes, is_wrong_table: coverage.is_wrong_table() }),
			Err(error) => {
				let error = format!("{error:#}");
				tracing::error!(?format, error, "failed to translate document to braille");
				Err(DocumentError::ParseError(error))
			}
		}
	}
}

impl ConfigManager {
	/// Where a phone's export screen starts for `session`: what was chosen last, and what the document says of itself.
	pub(crate) fn braille_export_choices(
		&self,
		format: BrailleFormat,
		session: &DocumentSession,
	) -> BrailleExportChoices {
		let brf = self.last_brf_options();
		let table = match format {
			BrailleFormat::Brf => brf.table,
			BrailleFormat::Ebraille => self.last_ebraille_table(),
		};
		let size = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
		BrailleExportChoices {
			table: table.to_owned(),
			cells_per_line: size(brf.cells_per_line),
			lines_per_page: size(brf.lines_per_page),
			details: BookDetails {
				title: session.title(),
				author: session.author(),
				producer: self.last_braille_producer(),
				is_complete: true,
				..BookDetails::default()
			},
		}
	}

	pub(crate) fn remember_braille_export(
		&mut self,
		format: BrailleFormat,
		choices: &BrailleExportChoices,
		asked_for_table: bool,
	) {
		match format {
			BrailleFormat::Brf => self.remember_brf_options(&choices.brf_options(), asked_for_table),
			BrailleFormat::Ebraille => self.remember_ebraille_options(&choices.ebraille_options(), asked_for_table),
		}
	}
}
