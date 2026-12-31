use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use super::{ConfigManager, places::has_places};
use crate::{
	config::settings::{DocumentSpeech, SavedText, StoredBookmark},
	document::{DocPos, RenditionPlace},
};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub(super) struct SidecarData {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	last_position: Option<DocPos>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	last_position_origin: Option<RenditionPlace>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	format: Option<String>,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	bookmarks: Vec<StoredBookmark>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	temporary_bookmark: Option<DocPos>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	temporary_bookmark_audio_ms: Option<u64>,
	#[serde(default, skip_serializing_if = "DocumentSpeech::is_empty")]
	speech: DocumentSpeech,
	/// Which rendition the places are in, unless that is the default.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(super) rendition: Option<String>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	chosen_rendition: Option<String>,
	/// So the places are found in a copy of the document that reads differently, on another device or in another version.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	text: Option<SavedText>,
}

impl ConfigManager {
	pub fn import_document_settings(&mut self, path: &str) {
		let import_path = Path::new(path).with_extension("paperback");
		if let Some(import_path_str) = import_path.to_str()
			&& import_path.exists()
		{
			self.import_settings_from_file(path, import_path_str);
		}
	}

	pub fn import_settings_from_file(&mut self, doc_path: &str, import_path: &str) {
		if !self.initialized || !Path::new(import_path).exists() {
			return;
		}
		let Ok(content) = fs::read_to_string(import_path) else { return };
		let Ok(sidecar) = toml::from_str::<SidecarData>(&content) else { return };
		if let Some(format) = &sidecar.format {
			self.set_document_format(doc_path, format);
		}
		if let Some(rendition) = &sidecar.chosen_rendition {
			self.choose_rendition(doc_path, rendition);
		}
		if !sidecar.speech.is_empty() {
			self.set_document_speech(doc_path, &sidecar.speech);
		}
		if self.doc(doc_path).is_some_and(|doc| has_places(doc) && doc.rendition != sidecar.rendition) {
			let key = self.get_doc_key(doc_path);
			self.imported.insert(key, sidecar);
		} else {
			self.put_places(doc_path, sidecar);
		}
	}

	/// Puts the places of `sidecar` in the place of the document's own, which are in the same rendition.
	pub(super) fn put_places(&mut self, doc_path: &str, sidecar: SidecarData) {
		// A sidecar's positions are in the parsed text, as the config keeps them, so they go in as they are rather than through an open document's display map.
		if let Some(position) = sidecar.last_position {
			let doc = self.doc_mut(doc_path);
			(doc.last_position, doc.last_position_origin) = (position, sidecar.last_position_origin);
		}
		self.doc_mut(doc_path).rendition = sidecar.rendition;
		self.dirty = true;
		if let Some(position) = sidecar.temporary_bookmark {
			let doc = self.doc_mut(doc_path);
			doc.temporary_bookmark = Some(position);
			doc.temporary_bookmark_audio_ms = sidecar.temporary_bookmark_audio_ms;
			self.dirty = true;
		}
		if !sidecar.bookmarks.is_empty() {
			self.doc_mut(doc_path).bookmarks = sidecar.bookmarks;
			self.dirty = true;
		}
		// The document's own history keeps its place, having no anchor in the sidecar.
		if let Some(text) = sidecar.text {
			self.doc_mut(doc_path).text = Some(text);
			self.dirty = true;
		}
	}

	pub fn export_document_settings(&self, doc_path: &str, export_path: &str) {
		if !self.initialized {
			return;
		}
		let doc = self.doc(doc_path);
		let sidecar = SidecarData {
			last_position: doc
				.filter(|d| d.last_position > DocPos::ZERO || d.last_position_origin.is_some())
				.map(|d| d.last_position),
			last_position_origin: doc.and_then(|d| d.last_position_origin.clone()),
			format: doc.and_then(|d| if d.format.is_empty() { None } else { Some(d.format.clone()) }),
			bookmarks: doc.map(|d| d.bookmarks.clone()).unwrap_or_default(),
			temporary_bookmark: doc.and_then(|d| d.temporary_bookmark),
			temporary_bookmark_audio_ms: doc.and_then(|d| d.temporary_bookmark_audio_ms),
			speech: doc.map(|d| d.speech.clone()).unwrap_or_default(),
			rendition: doc.and_then(|d| d.rendition.clone()),
			chosen_rendition: doc.and_then(|d| d.chosen_rendition.clone()),
			text: doc.and_then(|d| d.text.clone()),
		};
		if let Ok(s) = toml::to_string_pretty(&sidecar) {
			let _ = fs::write(export_path, s);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::util::test_support::TempDir;

	fn config() -> ConfigManager {
		let mut config = ConfigManager::new();
		config.initialized = true;
		config
	}

	#[test]
	fn the_rendition_the_places_are_in_travels_with_them() {
		let dir = TempDir::new("sidecar-rendition");
		let file = dir.join_str("book.paperback");
		let mut from = config();
		from.doc_mut("book.epub").rendition = Some("EPUB/nl.opf".to_string());
		from.export_document_settings("book.epub", &file);
		let mut to = config();
		to.import_settings_from_file("book.epub", &file);
		assert_eq!(to.doc("book.epub").unwrap().rendition.as_deref(), Some("EPUB/nl.opf"));
		assert_eq!(to.chosen_rendition("book.epub"), None);
		from.choose_rendition("book.epub", "EPUB/nl.opf");
		from.export_document_settings("book.epub", &file);
		to.import_settings_from_file("book.epub", &file);
		assert_eq!(to.chosen_rendition("book.epub").as_deref(), Some("EPUB/nl.opf"));
		from.doc_mut("book.epub").rendition = None;
		from.export_document_settings("book.epub", &file);
		to.import_settings_from_file("book.epub", &file);
		assert_eq!(to.doc("book.epub").unwrap().rendition, None);
	}

	#[test]
	fn a_documents_own_speech_travels_in_its_exported_settings() {
		let dir = TempDir::new("sidecar-speech");
		let file = dir.join_str("book.paperback");
		let speech = DocumentSpeech { voice: Some("voice".into()), rate_percent: Some(40), pitch_percent: Some(70) };
		let mut from = config();
		from.set_document_speech("book.epub", &speech);
		from.export_document_settings("book.epub", &file);
		let mut to = config();
		to.import_settings_from_file("book.epub", &file);
		assert_eq!(to.get_document_speech("book.epub"), speech);
	}
}
