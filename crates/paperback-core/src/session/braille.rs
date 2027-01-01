use anyhow::Result;
use braille_kit::cell::is_cell;

use super::DocumentSession;
use crate::{
	document::ParseSettings,
	export::brf::{self, Brf, BrfOptions},
};

impl DocumentSession {
	/// Whether the file holds the document in braille, which [`Self::to_brf`] keeps, so that its table goes unused.
	#[must_use]
	pub fn is_from_braille(&self) -> bool {
		self.parsed().is_from_braille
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
