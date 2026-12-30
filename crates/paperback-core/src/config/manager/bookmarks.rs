//! The range functions touch only text bookmarks and the `audio_` ones only audio bookmarks, since an audio bookmark shares its position with its whole chapter.

use super::ConfigManager;
use crate::{
	config::settings::{Bookmark, StoredBookmark},
	display::DisplayMap,
	document::{DocPos, RenditionPlace},
};

impl ConfigManager {
	pub fn add_bookmark(&mut self, path: &str, start: DocPos, end: DocPos, note: &str) {
		if !self.initialized {
			return;
		}
		let (start, end) = (self.to_parsed(path, start), self.to_parsed(path, end));
		let doc = self.doc_mut(path);
		if doc.bookmarks.iter().any(|bm| is_text_bookmark_at(bm, start, end)) {
			return;
		}
		doc.bookmarks.push(StoredBookmark { start, end, note: note.to_string(), ..StoredBookmark::default() });
		sort_bookmarks(&mut doc.bookmarks);

		self.dirty = true;
	}

	/// Matched in the shown text, where `start` and `end` came from, since a bookmark on a hidden picture is shown where the picture was and so can't be found by converting them back. `origin` is [`Bookmark::origin`].
	pub fn remove_bookmark(&mut self, path: &str, start: DocPos, end: DocPos, origin: Option<u64>) {
		if !self.initialized {
			return;
		}
		let map = self.display_map(path);
		let doc = self.doc_mut(path);
		if let Some(idx) = doc.bookmarks.iter().position(|bm| is_shown_bookmark_at(bm, &map, start, end, origin)) {
			doc.bookmarks.remove(idx);
		}

		self.dirty = true;
	}

	pub fn toggle_bookmark(&mut self, path: &str, start: DocPos, end: DocPos, note: &str) {
		// One made inside a formula shown another way is kept at the formula's start, so that is where to look for it.
		let kept_at = |position| self.to_shown(path, self.to_parsed(path, position));
		let (start, end) = (kept_at(start), kept_at(end));
		let is_here = |bm: &Bookmark| bm.audio_ms.is_none() && bm.start == start && bm.end == end;
		if let Some(here) = self.get_bookmarks(path).into_iter().find(is_here) {
			self.remove_bookmark(path, start, end, here.origin);
		} else {
			self.add_bookmark(path, start, end, note);
		}
	}

	pub fn update_bookmark_note(&mut self, path: &str, start: DocPos, end: DocPos, origin: Option<u64>, note: &str) {
		if !self.initialized {
			return;
		}
		let map = self.display_map(path);
		let doc = self.doc_mut(path);
		if let Some(bm) = doc.bookmarks.iter_mut().find(|bm| is_shown_bookmark_at(bm, &map, start, end, origin)) {
			bm.note = note.to_string();
		}

		self.dirty = true;
	}

	pub fn get_bookmarks(&self, path: &str) -> Vec<Bookmark> {
		if !self.initialized {
			return Vec::new();
		}
		let doc = self.doc(path);
		doc.map(|d| {
			d.bookmarks
				.iter()
				.map(|bm| Bookmark {
					start: self.to_shown(path, bm.start),
					end: self.to_shown(path, bm.end),
					note: bm.note.clone(),
					audio_ms: bm.audio_ms,
					origin: origin_of(bm),
				})
				.collect()
		})
		.unwrap_or_default()
	}

	pub fn add_audio_bookmark(&mut self, path: &str, position: DocPos, audio_ms: u64, note: &str) {
		if !self.initialized {
			return;
		}
		let position = self.to_parsed(path, position);
		let doc = self.doc_mut(path);
		if doc.bookmarks.iter().any(|bm| bm.audio_ms == Some(audio_ms)) {
			return;
		}
		doc.bookmarks.push(StoredBookmark {
			start: position,
			end: position,
			note: note.to_string(),
			audio_ms: Some(audio_ms),
			..StoredBookmark::default()
		});
		sort_bookmarks(&mut doc.bookmarks);

		self.dirty = true;
	}

	pub fn remove_audio_bookmark(&mut self, path: &str, audio_ms: u64) {
		if !self.initialized {
			return;
		}
		let doc = self.doc_mut(path);
		doc.bookmarks.retain(|bm| bm.audio_ms != Some(audio_ms));

		self.dirty = true;
	}

	pub fn update_audio_bookmark_note(&mut self, path: &str, audio_ms: u64, note: &str) {
		if !self.initialized {
			return;
		}
		let doc = self.doc_mut(path);
		if let Some(bm) = doc.bookmarks.iter_mut().find(|bm| bm.audio_ms == Some(audio_ms)) {
			bm.note = note.to_string();
		}

		self.dirty = true;
	}

	/// The text bookmark a reader is on when reading `start..end`, such as the paragraph being read aloud: one made mid-paragraph, or as a range on desktop, still counts. An empty range matches only a bookmark at `start`.
	pub fn text_bookmark_in(&self, path: &str, start: DocPos, end: DocPos) -> Option<Bookmark> {
		self.get_bookmarks(path)
			.into_iter()
			.find(|bm| bm.audio_ms.is_none() && (bm.start == start || (start <= bm.start && bm.start < end)))
	}

	/// Playback moves on between key presses, so a second toggle never lands on the millisecond the first one set.
	pub fn audio_bookmark_near(&self, path: &str, audio_ms: u64, within_ms: u64) -> Option<Bookmark> {
		self.get_bookmarks(path)
			.into_iter()
			.filter_map(|bm| bm.audio_ms.map(|ms| (ms.abs_diff(audio_ms), bm)))
			.filter(|(distance, _)| *distance <= within_ms)
			.min_by_key(|(distance, _)| *distance)
			.map(|(_, bm)| bm)
	}
}

fn is_text_bookmark_at(bookmark: &StoredBookmark, start: DocPos, end: DocPos) -> bool {
	bookmark.audio_ms.is_none() && bookmark.start == start && bookmark.end == end
}

fn is_shown_bookmark_at(
	bookmark: &StoredBookmark,
	map: &DisplayMap,
	start: DocPos,
	end: DocPos,
	origin: Option<u64>,
) -> bool {
	bookmark.audio_ms.is_none()
		&& map.to_shown(bookmark.start) == start
		&& map.to_shown(bookmark.end) == end
		&& origin_of(bookmark) == origin
}

fn origin_of(bookmark: &StoredBookmark) -> Option<u64> {
	bookmark.origin.as_ref().map(RenditionPlace::id)
}

pub(super) fn sort_bookmarks(bookmarks: &mut [StoredBookmark]) {
	bookmarks.sort_by_key(|bm| (bm.start, bm.audio_ms));
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{
		display::{self, DisplaySettings},
		document::{Document, DocumentBuffer, Marker, MarkerType},
		math::MathForm,
	};

	fn config() -> ConfigManager {
		let mut config = ConfigManager::new();
		config.initialized = true;
		config
	}

	/// "One.\n[Image: a cat]\nTwo.\n" shown with its picture hidden as "One.\nTwo.\n".
	fn hidden_picture() -> DisplayMap {
		let mut buffer = DocumentBuffer::with_content("One.\n[Image: a cat]\nTwo.\n".to_string());
		buffer.add_marker(Marker::new(MarkerType::Image, 5.into()).with_length(14.into()));
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		display::build(&doc, &DisplaySettings { hide_images: true, ..DisplaySettings::default() }).unwrap().1
	}

	/// Amir's case on #1357: turning pictures off and on again must leave every bookmark on the words it was made on.
	#[test]
	fn a_bookmark_stays_on_its_words_whether_pictures_are_shown_or_not() {
		let mut config = config();
		config.add_bookmark("book", 20.into(), 24.into(), "two");
		config.set_display_map("book", &hidden_picture());
		let shown = &config.get_bookmarks("book")[0];
		assert_eq!((shown.start, shown.end), (5.into(), 9.into()));
		config.add_bookmark("book", 0.into(), 4.into(), "one");
		config.set_display_map("book", &DisplayMap::default());
		let starts: Vec<DocPos> = config.get_bookmarks("book").iter().map(|bm| bm.start).collect();
		assert_eq!(starts, [DocPos::from(0), DocPos::from(20)]);
	}

	#[test]
	fn a_bookmark_on_a_hidden_picture_can_still_be_removed() {
		let mut config = config();
		config.add_bookmark("book", 7.into(), 7.into(), "");
		config.set_display_map("book", &hidden_picture());
		let shown = config.get_bookmarks("book")[0].clone();
		assert_eq!(shown.start, DocPos::from(5));
		config.remove_bookmark("book", shown.start, shown.end, None);
		assert!(config.get_bookmarks("book").is_empty());
	}

	#[test]
	fn a_bookmark_made_inside_a_formula_in_words_is_removed_from_the_same_place() {
		let mut buffer = DocumentBuffer::with_content("If x^2 is y.".to_string());
		let mathml = "<math><msup><mi>x</mi><mn>2</mn></msup></math>".to_string();
		buffer.add_marker(Marker::new(MarkerType::Formula, 3.into()).with_reference(mathml).with_length(3.into()));
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		let settings = DisplaySettings { math_form: MathForm::Words, ..DisplaySettings::default() };
		let mut config = config();
		config.set_display_map("book", &display::build(&doc, &settings).unwrap().1);
		config.toggle_bookmark("book", 9.into(), 9.into(), "");
		assert_eq!(config.get_bookmarks("book")[0].start, DocPos::from(3));
		config.toggle_bookmark("book", 9.into(), 9.into(), "");
		assert!(config.get_bookmarks("book").is_empty());
	}

	#[test]
	fn the_reading_position_and_history_are_kept_in_the_parsed_text() {
		let mut config = config();
		config.set_display_map("book", &hidden_picture());
		config.set_document_position("book", 5.into());
		config.set_navigation_history("book", &[7.into()], 0);
		config.set_display_map("book", &DisplayMap::default());
		assert_eq!(config.get_document_position("book"), DocPos::from(20));
		assert_eq!(config.get_navigation_history("book").positions, [DocPos::from(22)]);
	}

	/// The reported case: every bookmark in a chapterless MP3 is at position 0, so the second removed the first.
	#[test]
	fn two_audio_bookmarks_in_one_chapter_are_both_kept() {
		let mut config = config();
		config.add_audio_bookmark("book.mp3", 0.into(), 10_000, "");
		config.add_audio_bookmark("book.mp3", 0.into(), 60_000, "");
		let times: Vec<_> = config.get_bookmarks("book.mp3").iter().map(|bm| bm.audio_ms).collect();
		assert_eq!(vec![Some(10_000), Some(60_000)], times);
	}

	#[test]
	fn bookmarks_of_a_path_never_keyed_before_are_empty() {
		assert!(config().get_bookmarks("unseen.epub").is_empty());
	}

	#[test]
	fn a_bookmark_a_moment_away_is_found_but_one_further_off_is_not() {
		let mut config = config();
		config.add_audio_bookmark("book.mp3", 0.into(), 10_000, "");
		assert_eq!(Some(10_000), config.audio_bookmark_near("book.mp3", 10_400, 1000).and_then(|bm| bm.audio_ms));
		assert!(config.audio_bookmark_near("book.mp3", 12_000, 1000).is_none());
	}

	#[test]
	fn text_and_audio_bookmarks_at_one_position_stay_separate() {
		let mut config = config();
		config.add_bookmark("book.mp3", 0.into(), 0.into(), "text");
		config.add_audio_bookmark("book.mp3", 0.into(), 5000, "audio");
		config.remove_bookmark("book.mp3", 0.into(), 0.into(), None);
		let left = config.get_bookmarks("book.mp3");
		assert_eq!(1, left.len());
		assert_eq!(Some(5000), left[0].audio_ms);
		config.update_audio_bookmark_note("book.mp3", 5000, "edited");
		assert_eq!("edited", config.get_bookmarks("book.mp3")[0].note);
		config.remove_audio_bookmark("book.mp3", 5000);
		assert!(config.get_bookmarks("book.mp3").is_empty());
	}

	#[test]
	fn a_bookmark_anywhere_in_the_paragraph_is_found_but_not_one_past_it() {
		let mut config = config();
		config.add_bookmark("book.epub", 15.into(), 15.into(), "mid");
		config.add_bookmark("book.epub", 30.into(), 30.into(), "");
		assert_eq!("mid", config.text_bookmark_in("book.epub", 10.into(), 30.into()).unwrap().note);
		assert!(config.text_bookmark_in("book.epub", 0.into(), 10.into()).is_none());
		assert!(config.text_bookmark_in("book.epub", 30.into(), 30.into()).is_some());
	}

	#[test]
	fn an_audio_bookmark_is_not_a_text_bookmark_in_range() {
		let mut config = config();
		config.add_audio_bookmark("book.mp3", 0.into(), 5000, "");
		assert!(config.text_bookmark_in("book.mp3", 0.into(), 10.into()).is_none());
	}

	/// Older builds must read a text bookmark written now, and vice versa.
	#[test]
	fn a_text_bookmark_serializes_exactly_as_it_did_before() {
		let stored = StoredBookmark { start: 3.into(), end: 7.into(), ..StoredBookmark::default() };
		let written = toml::to_string(&stored).unwrap();
		assert!(!written.contains("audio_ms") && !written.contains("origin"));
		let read: StoredBookmark = toml::from_str("start = 3\nend = 7\n").unwrap();
		assert_eq!(None, read.audio_ms);
	}
}
