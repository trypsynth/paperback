//! The renditions of a document, such as the translations a multilingual book holds.

use super::{DocPos, Document};

/// One of the versions of a document its file holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rendition {
	/// The package document in the file, which tells the renditions apart.
	pub path: String,
	/// What a reader chooses it by; no two in a file are the same.
	pub label: String,
	pub language: Option<String>,
	/// `reflowable` or `pre-paginated`.
	pub layout: Option<String>,
	/// How its content comes across: `auditory`, `tactile`, `textual` or `visual`.
	pub access_modes: Vec<String>,
	/// The media query it is meant for.
	pub media: Option<String>,
}

/// The renditions a file holds, for one that holds several.
#[derive(Debug, Clone, Default)]
pub struct Renditions {
	/// The default first.
	pub all: Vec<Rendition>,
	/// Which of them the document is.
	pub current: usize,
	/// Where the places its mapping links are in this rendition, in the same order in each; `None` for one it doesn't have. Empty without a mapping.
	pub places: Vec<Option<DocPos>>,
}

impl Document {
	/// The rendition this is; `None` for a document that has no others.
	#[must_use]
	pub fn rendition(&self) -> Option<&Rendition> {
		self.renditions.as_ref().and_then(|renditions| renditions.all.get(renditions.current))
	}
}
