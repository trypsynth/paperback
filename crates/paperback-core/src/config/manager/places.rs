//! Keeps a document's saved places on their words when its text changes (#1425). Positions count characters, so they hold only in the text they were saved against: its hash says whether an opened document still has that text, and [`Anchor`]s find the places again when it doesn't.

use std::collections::BTreeSet;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha1::{Digest, Sha1};

use super::{ConfigManager, bookmarks::sort_bookmarks};
use crate::{
	anchor::{Anchor, find_or_estimate},
	config::settings::{DocumentConfig, SavedPlace, SavedText},
	document::{DocPos, Document},
	session::DocumentSession,
};

fn hash_of(document: &Document) -> String {
	URL_SAFE_NO_PAD.encode(&Sha1::digest(document.buffer.content.as_bytes())[..12])
}

/// Every position saved for a document but its start, which is where it is in any text.
fn places(doc: &DocumentConfig) -> BTreeSet<DocPos> {
	doc.bookmarks
		.iter()
		.flat_map(|bookmark| [bookmark.start, bookmark.end])
		.chain(doc.navigation_history.iter().copied())
		.chain(doc.temporary_bookmark)
		.chain([doc.last_position])
		.filter(|&position| position > DocPos::ZERO)
		.collect()
}

impl ConfigManager {
	/// Call with each session the document is opened or read again with, before any of its positions is read or saved. Positions saved against another text move to where their words are in this one.
	pub fn follow_text(&mut self, path: &str, session: &DocumentSession) {
		self.set_display_map(path, session.display_map());
		if !self.initialized {
			return;
		}
		let document = session.parsed();
		let Some(saved) = self.doc(path).and_then(|doc| doc.text.as_ref()) else { return };
		if saved.hash == hash_of(document) {
			return;
		}
		let doc = self.doc_mut(path);
		let Some(saved) = doc.text.take() else { return };
		let anchored: Vec<(DocPos, &Anchor)> = saved.places.iter().map(|place| (place.at, &place.anchor)).collect();
		let landings = find_or_estimate(&anchored, saved.len, document);
		// A position saved without an anchor, as by a run that ended early, is left as it is.
		let landing = |position: DocPos| {
			anchored.binary_search_by_key(&position, |(at, _)| *at).ok().map(|index| landings[index])
		};
		let moved = |position: DocPos| landing(position).map_or(position, |landing| landing.start);
		doc.last_position = moved(doc.last_position);
		doc.temporary_bookmark = doc.temporary_bookmark.map(moved);
		for position in &mut doc.navigation_history {
			*position = moved(*position);
		}
		for bookmark in &mut doc.bookmarks {
			let end = landing(bookmark.end).map_or(bookmark.end, |landing| landing.end);
			let is_range = bookmark.end > bookmark.start;
			bookmark.start = moved(bookmark.start);
			bookmark.end = if is_range { end.max(bookmark.start) } else { bookmark.start };
		}
		sort_bookmarks(&mut doc.bookmarks);
		tracing::info!(
			path,
			places = anchored.len(),
			"the document's text changed, so its saved places were found again"
		);
		self.dirty = true;
		self.anchor_places(path, session);
	}

	/// Keeps the words around every place saved so far, for [`Self::follow_text`] to find them by. Call with the session they were saved from, before it goes and whenever the config is written.
	pub fn anchor_places(&mut self, path: &str, session: &DocumentSession) {
		if !self.initialized {
			return;
		}
		let Some(doc) = self.doc(path) else { return };
		let places = places(doc);
		let kept = doc.text.as_ref().map_or(&[][..], |text| &text.places);
		if places.iter().eq(kept.iter().map(|place| &place.at)) {
			return;
		}
		let document = session.parsed();
		let anchor = |at: DocPos| {
			let index = kept.binary_search_by_key(&at, |place| place.at).ok();
			SavedPlace {
				at,
				anchor: index.map_or_else(|| Anchor::at(document, at), |index| kept[index].anchor.clone()),
			}
		};
		let text = SavedText {
			hash: doc.text.as_ref().map_or_else(|| hash_of(document), |text| text.hash.clone()),
			len: document.buffer.len(),
			places: places.into_iter().map(anchor).collect(),
		};
		self.doc_mut(path).text = Some(text);
		self.dirty = true;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const OLD: &str = "One day the mouse ran up the clock and the clock struck one, and down it came again.\n\nThe second verse is about a sheep, a wool sack and three people who each want some of it.\n";

	fn at(text: &str, words: &str) -> DocPos {
		DocPos::from_raw(text.find(words).unwrap())
	}

	fn saved() -> ConfigManager {
		let mut config = ConfigManager::in_memory();
		let session = DocumentSession::from_text(OLD);
		config.follow_text("book", &session);
		config.set_document_position("book", at(OLD, "sheep"));
		config.set_navigation_history("book", &[at(OLD, "clock and")], 0);
		config.set_temporary_bookmark("book", Some(at(OLD, "struck")), None);
		config.add_bookmark("book", at(OLD, "wool sack"), at(OLD, " and three"), "wool");
		config.add_bookmark("book", at(OLD, "down it"), at(OLD, "down it"), "");
		config.anchor_places("book", &session);
		config
	}

	#[test]
	fn every_saved_place_follows_its_words_into_a_changed_text() {
		let mut config = saved();
		let new = format!("A new first line.\n{}", OLD.replace("\n\n", "\n"));
		config.follow_text("book", &DocumentSession::from_text(&new));
		assert_eq!(config.get_document_position("book"), at(&new, "sheep"));
		assert_eq!(config.get_navigation_history("book").positions, [at(&new, "clock and")]);
		assert_eq!(config.get_temporary_bookmark("book"), Some((at(&new, "struck"), None)));
		let ranges: Vec<(DocPos, DocPos)> =
			config.get_bookmarks("book").iter().map(|bookmark| (bookmark.start, bookmark.end)).collect();
		let down = at(&new, "down it");
		assert_eq!(ranges, [(down, down), (at(&new, "wool sack"), at(&new, " and three"))]);
	}

	#[test]
	fn places_go_there_and_back() {
		let mut config = saved();
		config.follow_text("book", &DocumentSession::from_text(&format!("Added.\n{OLD}")));
		config.follow_text("book", &DocumentSession::from_text(OLD));
		assert_eq!(config.get_document_position("book"), at(OLD, "sheep"));
	}

	#[test]
	fn the_same_text_moves_nothing() {
		let mut config = saved();
		config.dirty = false;
		let session = DocumentSession::from_text(OLD);
		config.follow_text("book", &session);
		config.anchor_places("book", &session);
		assert!(!config.dirty);
		assert_eq!(config.get_document_position("book"), at(OLD, "sheep"));
	}

	#[test]
	fn a_place_saved_before_anchors_stays_where_it_is() {
		let mut config = ConfigManager::in_memory();
		config.set_document_position("book", 7.into());
		config.follow_text("book", &DocumentSession::from_text(OLD));
		assert_eq!(config.get_document_position("book"), 7);
	}

	#[test]
	fn a_document_nothing_is_saved_for_gets_no_entry() {
		let mut config = ConfigManager::in_memory();
		let session = DocumentSession::from_text(OLD);
		config.follow_text("book", &session);
		config.anchor_places("book", &session);
		assert!(config.data.documents.is_empty());
	}

	#[test]
	fn places_no_longer_saved_are_let_go() {
		let mut config = saved();
		let session = DocumentSession::from_text(OLD);
		config.set_document_position("book", 3.into());
		config.anchor_places("book", &session);
		let kept = &config.doc("book").unwrap().text.as_ref().unwrap().places;
		assert!(kept.iter().any(|place| place.at == 3));
		assert!(kept.iter().all(|place| place.at != at(OLD, "sheep")));
	}

	#[test]
	fn anchors_survive_the_config_file() {
		let config = saved();
		let text = toml::to_string_pretty(&config.data).unwrap();
		let mut loaded = ConfigManager::in_memory();
		loaded.data = toml::from_str(&text).unwrap();
		let new = format!("Added.\n{OLD}");
		loaded.follow_text("book", &DocumentSession::from_text(&new));
		assert_eq!(loaded.get_document_position("book"), at(&new, "sheep"));
	}
}
