//! Keeps a document's saved places on their words when its text changes (#1425). Positions count characters, so they hold only in the text they were saved against: its hash says whether an opened document still has that text, and [`Anchor`]s find the places again when it doesn't.

use std::{collections::BTreeSet, iter};

use super::{ConfigManager, bookmarks::sort_bookmarks};
use crate::{
	anchor::{Anchor, find_or_estimate},
	config::settings::{DocumentConfig, SavedPlace, SavedText},
	document::{DocPos, Stretch},
	session::DocumentSession,
};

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

pub(super) fn has_places(doc: &DocumentConfig) -> bool {
	!doc.bookmarks.is_empty() || doc.last_position_origin.is_some() || !places(doc).is_empty()
}

/// The renditions a document's saved places are in, which [`ConfigManager::follow_text_with`] needs it read in when it is opened in another.
#[derive(Clone, Debug, Default)]
pub struct PlacesIn {
	/// `None` for places from before renditions were told apart.
	renditions: Vec<Option<String>>,
	forced_extension: String,
}

impl PlacesIn {
	/// Reads the document in each of them but the one `session` is, which takes about as long as opening it does. Safe on any thread.
	#[must_use]
	pub fn read(&self, session: &DocumentSession) -> Vec<DocumentSession> {
		let mut paths: Vec<&str> =
			self.renditions.iter().filter_map(|path| in_or_usual(path.as_deref(), session)).collect();
		paths.sort_unstable();
		paths.dedup();
		let now = rendition_of(session);
		paths
			.into_iter()
			.filter(|&path| Some(path) != now)
			.filter_map(|path| session.in_rendition(path, &self.forced_extension))
			.collect()
	}
}

fn rendition_of(session: &DocumentSession) -> Option<&str> {
	session.parsed().rendition().map(|rendition| rendition.path.as_str())
}

/// The rendition at `path`, or for places that say none, the one the document used to open in.
fn in_or_usual<'a>(path: Option<&'a str>, session: &'a DocumentSession) -> Option<&'a str> {
	path.or_else(|| session.usual_rendition().map(|usual| usual.path.as_str()))
}

impl ConfigManager {
	/// Ask before a document is opened, for [`Self::follow_text_with`].
	#[must_use]
	pub fn places_in(&self, path: &str) -> PlacesIn {
		let saved = self.doc(path).filter(|doc| has_places(doc)).map(|doc| doc.rendition.clone());
		let key = self.data.path_hashes.get(path);
		let imported = key.and_then(|key| self.imported.get(key)).map(|imported| imported.rendition.clone());
		PlacesIn {
			renditions: saved.into_iter().chain(imported).collect(),
			forced_extension: self.get_document_format(path),
		}
	}

	/// [`Self::follow_text_with`], reading the document in other renditions there and then where that takes it.
	pub fn follow_text(&mut self, path: &str, session: &DocumentSession) {
		let others = self.places_in(path).read(session);
		self.follow_text_with(path, session, &others);
	}

	/// Call with each session the document is opened or read again with, before any of its positions is read or saved. Positions saved in another rendition, one of `others`, move to the same place in this one, and those saved against another text to where their words are.
	pub fn follow_text_with(&mut self, path: &str, session: &DocumentSession, others: &[DocumentSession]) {
		self.set_display_map(path, session.display_map());
		if !self.initialized {
			return;
		}
		let sessions: Vec<&DocumentSession> = iter::once(session).chain(others).collect();
		if let Some(imported) = self.data.path_hashes.get(path).and_then(|key| self.imported.remove(key)) {
			let was = in_or_usual(imported.rendition.as_deref(), session);
			if let Some(theirs) = sessions.iter().find(|session| rendition_of(session) == was) {
				self.bring_places(path, theirs, &sessions);
			}
			self.put_places(path, imported);
		}
		self.bring_places(path, session, &sessions);
		if let Some(doc) = self.doc(path)
			&& let Some(origin) = &doc.last_position_origin
		{
			session.set_origin(doc.last_position, origin);
		}
	}

	/// Moves the places to the rendition `session` is from the one of `sessions` they were saved in, and to their words in its text.
	fn bring_places(&mut self, path: &str, session: &DocumentSession, sessions: &[&DocumentSession]) {
		let now = rendition_of(session);
		let saved = self.doc(path).and_then(|doc| doc.rendition.clone());
		if saved.as_deref() != now {
			let was = in_or_usual(saved.as_deref(), session).filter(|&was| Some(was) != now);
			if let Some(old) = was.and_then(|was| sessions.iter().find(|old| rendition_of(old) == Some(was))) {
				self.find_places_again(path, old);
				self.follow_rendition(path, old, session);
			}
			self.doc_mut(path).rendition = now.map(str::to_string);
			self.dirty = true;
		}
		self.find_places_again(path, session);
	}

	/// Moves the places saved against another text to where their words are.
	fn find_places_again(&mut self, path: &str, session: &DocumentSession) {
		let document = session.parsed();
		let Some(saved) = self.doc(path).and_then(|doc| doc.text.as_ref()) else { return };
		if saved.hash == document.text_hash() {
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

	/// [`Self::follow_text`] for a document that is read again, while `old`, the session it had so far, is still at hand. Call once the position in `old` is saved.
	pub fn follow_session(&mut self, path: &str, old: &DocumentSession, session: &DocumentSession) {
		self.anchor_places(path, old);
		self.follow_rendition(path, old, session);
		self.follow_text(path, session);
	}

	/// Moves the places saved from `old` to this rendition. A bookmark keeps where it was made, and is there again in that rendition.
	fn follow_rendition(&mut self, path: &str, old: &DocumentSession, session: &DocumentSession) {
		let document = session.parsed();
		let saved = self.doc(path).and_then(|doc| doc.rendition.as_deref());
		if !self.initialized
			|| !document.is_other_rendition_of(old.parsed())
			|| in_or_usual(saved, session) != rendition_of(old)
		{
			return;
		}
		let doc = self.doc_mut(path);
		let place = |position: DocPos| Stretch::at(position, None);
		let stretches = iter::once(Stretch::at(doc.last_position, doc.last_position_origin.take()))
			.chain(doc.temporary_bookmark.map(place))
			.chain(doc.navigation_history.iter().copied().map(place))
			.chain(doc.bookmarks.iter().map(|bookmark| Stretch {
				start: bookmark.start,
				end: bookmark.end,
				origin: bookmark.origin.clone(),
			}))
			.collect();
		let mut moved = document.from_rendition(old.parsed(), stretches).into_iter();
		if let Some(moved) = moved.next() {
			(doc.last_position, doc.last_position_origin) = (moved.start, moved.origin);
		}
		let positions = doc.temporary_bookmark.as_mut().into_iter().chain(doc.navigation_history.iter_mut());
		for (position, moved) in positions.zip(&mut moved) {
			*position = moved.start;
		}
		for (bookmark, moved) in doc.bookmarks.iter_mut().zip(moved) {
			(bookmark.start, bookmark.end, bookmark.origin) = (moved.start, moved.end, moved.origin);
		}
		sort_bookmarks(&mut doc.bookmarks);
		// A time in the other rendition's recording.
		doc.audio_time_ms = None;
		doc.text = None;
		doc.rendition = document.rendition().map(|rendition| rendition.path.clone());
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
			hash: doc.text.as_ref().map_or_else(|| document.text_hash(), |text| text.hash.clone()),
			len: document.buffer.len(),
			places: places.into_iter().map(anchor).collect(),
		};
		self.doc_mut(path).text = Some(text);
		self.dirty = true;
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;
	use crate::{
		document::ParseSettings,
		parser::epub::fixture::{DUTCH, ENGLISH, GERMAN, files, on, open, write},
		reader_core::{bookmark_navigate, bookmark_note_at_position},
		util::test_support::TempDir,
	};

	fn ranges(config: &ConfigManager) -> Vec<(DocPos, DocPos)> {
		config.get_bookmarks("mill").iter().map(|bookmark| (bookmark.start, bookmark.end)).collect()
	}

	/// With the old session at hand or without, as when the book is opened in the other rendition.
	#[rstest]
	#[case::switched(true)]
	#[case::opened(false)]
	fn saved_places_go_to_the_same_place_in_another_rendition_and_back(#[case] switched: bool) {
		let dir = TempDir::new("places-renditions");
		let [english, dutch, german] = [ENGLISH, DUTCH, GERMAN].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		config.set_document_position("mill", on(&english, "river runs"));
		config.set_navigation_history("mill", &[on(&english, "turns")], 0);
		config.set_temporary_bookmark("mill", Some(on(&english, "sings")), None);
		config.set_document_audio_time("mill", Some(4000));
		config.add_bookmark("mill", on(&english, "Rain"), on(&english, " falls"), "rain");
		for (from, to, rendition, rain) in
			[(&english, &dutch, DUTCH, "De molenaar"), (&dutch, &german, GERMAN, "Regen")]
		{
			if switched {
				config.follow_session("mill", from, to);
			} else {
				config.anchor_places("mill", from);
				config.follow_text("mill", to);
			}
			assert_eq!(config.doc("mill").unwrap().rendition.as_deref(), Some(rendition));
			assert_eq!(config.get_document_audio_time("mill"), None);
			assert_eq!(ranges(&config), [(on(to, rain), on(to, rain))]);
		}
		assert_eq!(config.get_document_position("mill"), on(&german, "Der Fluss fließt"));
		assert_eq!(config.get_navigation_history("mill").positions, [on(&german, "Die Mühle dreht")]);
		assert_eq!(config.get_temporary_bookmark("mill"), Some((on(&german, "Der Müller"), None)));
		config.follow_text("mill", &english);
		assert_eq!(config.get_document_position("mill"), on(&english, "river runs"));
		assert_eq!(ranges(&config), [(on(&english, "Rain"), on(&english, " falls"))]);
		assert_eq!(config.get_bookmarks("mill")[0].note, "rain");
	}

	/// The config of a reader who was at `words` in `english` and went on in `dutch`.
	fn gone_on(english: &DocumentSession, words: &str, dutch: &DocumentSession) -> ConfigManager {
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", english);
		config.set_document_position("mill", on(english, words));
		config.follow_text("mill", dutch);
		config
	}

	/// Closing the book saves the position again, moved or not.
	#[rstest]
	#[case::left_alone("falls", "De molenaar", "De molenaar", "falls")]
	#[case::left_alone_at_the_start("Mill", "De molen", "De molen", "Mill")]
	#[case::moved("falls", "De molenaar", "De molen draait", "The mill turns")]
	fn the_reading_position_goes_back_where_it_was_unless_it_moved(
		#[case] from: &str,
		#[case] to: &str,
		#[case] left_at: &str,
		#[case] back_at: &str,
	) {
		let dir = TempDir::new("places-position");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = gone_on(&english, from, &dutch);
		assert_eq!(config.get_document_position("mill"), on(&dutch, to));
		assert_eq!(english.place_from(&dutch, on(&dutch, to)), Some(on(&english, from)));
		config.set_document_position("mill", on(&dutch, left_at));
		config.follow_text("mill", &english);
		assert_eq!(config.get_document_position("mill"), on(&english, back_at));
	}

	#[rstest]
	#[case("falls")]
	#[case::from_the_start("Mill")]
	fn the_reading_position_goes_back_where_it_was_on_another_device(#[case] words: &str) {
		let dir = TempDir::new("places-device");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let file = dir.join_str("mill.paperback");
		gone_on(&english, words, &dutch).export_document_settings("mill", &file);
		let mut config = ConfigManager::in_memory();
		config.import_settings_from_file("mill", &file);
		config.follow_text("mill", &english);
		assert_eq!(config.get_document_position("mill"), on(&english, words));
	}

	#[test]
	fn an_imported_reading_position_goes_back_where_it_was_in_a_book_that_was_switched() {
		let dir = TempDir::new("places-switched");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let file = dir.join_str("mill.paperback");
		gone_on(&english, "falls", &open(&dir, &files(), DUTCH)).export_document_settings("mill", &file);
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &dutch);
		assert_eq!(dutch.place_from(&english, on(&english, "runs")), Some(on(&dutch, "De rivier stroomt")));
		config.import_settings_from_file("mill", &file);
		config.follow_text("mill", &dutch);
		let back = english.place_from(&dutch, config.get_document_position("mill"));
		assert_eq!(back, Some(on(&english, "falls")));
	}

	#[test]
	fn places_that_say_no_rendition_are_in_the_default() {
		let dir = TempDir::new("places-default");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.add_bookmark("mill", on(&english, "river runs"), on(&english, "river runs"), "");
		config.follow_text("mill", &dutch);
		assert_eq!(ranges(&config), [(on(&dutch, "De rivier stroomt"), on(&dutch, "De rivier stroomt"))]);
	}

	#[test]
	fn places_that_say_no_rendition_are_in_the_print_of_a_braille_book() {
		let dir = TempDir::new("places-braille");
		let mut files = files();
		files[0].1 = files[0].1.replace(r#"rendition:language="en""#, r#"rendition:accessMode="tactile""#);
		let print = DocumentSession::new(&write(&dir, &files), "", "ebrl", ParseSettings::default()).unwrap();
		let mut config = ConfigManager::in_memory();
		config.set_document_format("mill", "ebrl");
		config.add_bookmark("mill", on(&print, "zingt"), on(&print, "zingt"), "");
		config.follow_text("mill", &print);
		assert_eq!(ranges(&config), [(on(&print, "zingt"), on(&print, "zingt"))]);
	}

	#[test]
	fn places_follow_their_words_before_they_go_to_another_rendition() {
		let dir = TempDir::new("places-both");
		let english = open(&dir, &files(), ENGLISH);
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		config.add_bookmark("mill", on(&english, "Rain"), on(&english, " falls"), "");
		config.anchor_places("mill", &english);
		let mut changed = files();
		changed[5].1 = changed[5].1.replace("<h1", &format!("<p>{}</p><h1", "Added later. ".repeat(20)));
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &changed, rendition));
		config.follow_text("mill", &dutch);
		assert_eq!(ranges(&config), [(on(&dutch, "De molenaar"), on(&dutch, "De molenaar"))]);
		config.follow_text("mill", &english);
		assert_eq!(ranges(&config), [(on(&english, "Rain"), on(&english, " falls"))]);
	}

	#[test]
	fn places_imported_from_another_rendition_leave_the_readers_own_in_place() {
		let dir = TempDir::new("places-imported");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let file = dir.join_str("mill.paperback");
		let mut other = ConfigManager::in_memory();
		other.follow_text("mill", &dutch);
		other.set_document_position("mill", on(&dutch, "De rivier stroomt"));
		other.anchor_places("mill", &dutch);
		other.export_document_settings("mill", &file);
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		config.set_document_position("mill", on(&english, "sings"));
		config.add_bookmark("mill", on(&english, "Rain"), on(&english, " falls"), "");
		config.anchor_places("mill", &english);
		config.import_settings_from_file("mill", &file);
		config.follow_text("mill", &english);
		assert_eq!(config.get_document_position("mill"), on(&english, "The river runs"));
		assert_eq!(ranges(&config), [(on(&english, "Rain"), on(&english, " falls"))]);
	}

	#[test]
	fn places_go_to_another_rendition_without_the_file_when_it_was_read_before() {
		let dir = TempDir::new("places-read");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		config.add_bookmark("mill", on(&english, "Rain"), on(&english, "Rain"), "");
		let others = config.places_in("mill").read(&dutch);
		assert_eq!(others.iter().map(rendition_of).collect::<Vec<_>>(), [Some(ENGLISH)]);
		drop(dir);
		config.follow_text_with("mill", &dutch, &others);
		assert_eq!(ranges(&config), [(on(&dutch, "De molenaar"), on(&dutch, "De molenaar"))]);
		assert!(config.places_in("mill").read(&dutch).is_empty());
		assert!(config.places_in("other").read(&dutch).is_empty());
	}

	#[test]
	fn bookmarks_that_come_together_in_another_rendition_are_told_apart() {
		let dir = TempDir::new("places-together");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		for (words, note) in [("sings", "miller"), ("falls", "rain"), ("Rain", "")] {
			config.add_bookmark("mill", on(&english, words), on(&english, words), note);
		}
		config.follow_text("mill", &dutch);
		let notes = |config: &ConfigManager| -> Vec<String> {
			config.get_bookmarks("mill").into_iter().map(|bookmark| bookmark.note).collect()
		};
		let [_, plain, rain] = config.get_bookmarks("mill").try_into().unwrap();
		assert_eq!((plain.start, rain.start), (on(&dutch, "De molenaar"), on(&dutch, "De molenaar")));
		let next = bookmark_navigate(&config, "mill", DocPos::ZERO, false, true, false);
		assert_eq!((next.start, next.note.as_str()), (rain.start, "miller, rain"));
		assert_eq!(bookmark_note_at_position(&config, "mill", rain.start), "miller\nrain");
		config.update_bookmark_note("mill", rain.start, rain.end, rain.origin, "wet");
		assert_eq!(notes(&config), ["miller", "", "wet"]);
		config.remove_bookmark("mill", plain.start, plain.end, plain.origin);
		assert_eq!(notes(&config), ["miller", "wet"]);
		config.toggle_bookmark("mill", rain.start, rain.end, "");
		assert_eq!(notes(&config), ["wet"]);
	}

	#[test]
	fn a_bookmark_is_where_it_was_made_after_the_other_rendition_changed() {
		let dir = TempDir::new("places-changed");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.follow_text("mill", &english);
		config.add_bookmark("mill", on(&english, "Rain"), on(&english, " falls"), "");
		config.follow_text("mill", &dutch);
		config.anchor_places("mill", &dutch);
		let mut changed = files();
		changed[7].1 = changed[7].1.replace("De molen draait.", "De oude molen draait langzaam rond.");
		config.follow_text("mill", &open(&dir, &changed, DUTCH));
		config.follow_text("mill", &open(&dir, &changed, ENGLISH));
		assert_eq!(ranges(&config), [(on(&english, "Rain"), on(&english, " falls"))]);
	}

	#[test]
	fn places_chosen_in_another_rendition_survive_the_config_file() {
		let dir = TempDir::new("places-file");
		let [english, dutch] = [ENGLISH, DUTCH].map(|rendition| open(&dir, &files(), rendition));
		let mut config = ConfigManager::in_memory();
		config.add_bookmark("mill", on(&english, "falls"), on(&english, "falls"), "");
		config.set_document_position("mill", on(&english, "runs"));
		config.follow_text("mill", &dutch);
		let text = toml::to_string_pretty(&config.data).unwrap();
		let mut loaded = ConfigManager::in_memory();
		loaded.data = toml::from_str(&text).unwrap();
		loaded.follow_text("mill", &english);
		assert_eq!(ranges(&loaded), [(on(&english, "falls"), on(&english, "falls"))]);
		assert_eq!(loaded.get_document_position("mill"), on(&english, "runs"));
	}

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
