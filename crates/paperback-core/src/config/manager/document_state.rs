use super::ConfigManager;
use crate::{
	config::settings::{DocumentSpeech, NavigationHistory, NavigationUnit, StoredBookmark},
	document::{DocPos, PageLayout, ReplaceOutcome},
	parser::braille,
	util::encoding::TextEncoding,
};

impl ConfigManager {
	/// Inserting OCR text on page 40 moves every stored position after it, so they would all drift without this. `outcome` is in the parsed text, where the positions are kept.
	pub fn shift_document_positions(&mut self, path: &str, outcome: &ReplaceOutcome) {
		if !self.initialized || outcome.is_empty() {
			return;
		}
		let doc = self.doc_mut(path);
		doc.last_position = outcome.shift(doc.last_position);
		for position in &mut doc.navigation_history {
			*position = outcome.shift(*position);
		}
		if let Some(position) = doc.temporary_bookmark.as_mut() {
			*position = outcome.shift(*position);
		}
		for bookmark in &mut doc.bookmarks {
			bookmark.start = outcome.shift(bookmark.start);
			bookmark.end = outcome.shift(bookmark.end);
		}
		doc.bookmarks.sort_by_key(|bookmark| bookmark.start);
		// Made again for the text as it is now.
		doc.text = None;

		self.dirty = true;
	}

	pub fn set_document_position(&mut self, path: &str, position: DocPos) {
		if !self.initialized || position == self.get_document_position(path) {
			return;
		}
		let position = self.to_parsed(path, position);
		let doc = self.doc_mut(path);
		doc.last_position = position;
		doc.last_position_origin = None;

		self.dirty = true;
	}

	/// `None` leaves the stored value alone, so a document that hasn't started playing can't wipe it.
	pub fn set_document_audio_time(&mut self, path: &str, time_ms: Option<u64>) {
		if !self.initialized {
			return;
		}
		let Some(time_ms) = time_ms else { return };
		self.doc_mut(path).audio_time_ms = Some(time_ms);

		self.dirty = true;
	}

	#[must_use]
	pub fn get_document_audio_time(&self, path: &str) -> Option<u64> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| d.audio_time_ms)
	}

	#[must_use]
	pub fn get_document_position(&self, path: &str) -> DocPos {
		if !self.initialized {
			return DocPos::ZERO;
		}
		let doc = self.doc(path);
		self.to_shown(path, doc.map_or(DocPos::ZERO, |d| d.last_position))
	}

	/// The file's own idea of where reading left off, taken the first time only and only if Paperback hasn't moved from the start, so Paperback's position wins after that.
	pub fn seed_document_position(&mut self, path: &str, position: DocPos) {
		if !self.initialized {
			return;
		}
		let position = self.to_parsed(path, position);
		let entry = self.doc_mut(path);
		if entry.start_position_used {
			return;
		}
		entry.start_position_used = true;
		if entry.last_position == DocPos::ZERO {
			entry.last_position = position;
			entry.last_position_origin = None;
		}

		self.dirty = true;
	}

	/// The file's own notes, as bookmarks with notes, taken the first time only, so one the reader deletes isn't brought back. They are positions in the text as parsed, as the document gives them, which is how bookmarks are kept.
	pub fn seed_document_notes(&mut self, path: &str, notes: &[(DocPos, String)]) {
		if !self.initialized || notes.is_empty() {
			return;
		}
		let entry = self.doc_mut(path);
		if entry.notes_used {
			return;
		}
		entry.notes_used = true;
		for (position, note) in notes {
			if let Some(bookmark) = entry
				.bookmarks
				.iter_mut()
				.find(|bm| bm.audio_ms.is_none() && bm.start == *position && bm.end == *position)
			{
				// The reader's own note there stays first.
				if !bookmark.note.contains(note.as_str()) {
					bookmark.note =
						if bookmark.note.is_empty() { note.clone() } else { format!("{}\n{note}", bookmark.note) };
				}
				continue;
			}
			entry.bookmarks.push(StoredBookmark {
				start: *position,
				end: *position,
				note: note.clone(),
				..StoredBookmark::default()
			});
		}
		entry.bookmarks.sort_by_key(|bm| (bm.start, bm.audio_ms));

		self.dirty = true;
	}

	#[must_use]
	pub fn get_validated_document_position(&self, path: &str, max_position: DocPos) -> Option<DocPos> {
		let saved = self.get_document_position(path);
		(saved > DocPos::ZERO && saved <= max_position).then_some(saved)
	}

	pub fn set_temporary_bookmark(&mut self, path: &str, position: Option<DocPos>, audio_ms: Option<u64>) {
		if !self.initialized {
			return;
		}
		let position = position.map(|position| self.to_parsed(path, position));
		let doc = self.doc_mut(path);
		doc.temporary_bookmark = position;
		doc.temporary_bookmark_audio_ms = position.and(audio_ms);

		self.dirty = true;
	}

	#[must_use]
	pub fn get_temporary_bookmark(&self, path: &str) -> Option<(DocPos, Option<u64>)> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| Some((self.to_shown(path, d.temporary_bookmark?), d.temporary_bookmark_audio_ms)))
	}

	pub fn set_navigation_history(&mut self, path: &str, history: &[DocPos], history_index: usize) {
		if !self.initialized {
			return;
		}
		let history = history.iter().map(|position| self.to_parsed(path, *position)).collect();
		let doc = self.doc_mut(path);
		doc.navigation_history = history;
		doc.navigation_history_index = history_index;

		self.dirty = true;
	}

	pub fn get_navigation_history(&self, path: &str) -> NavigationHistory {
		let mut nav = NavigationHistory::default();
		if !self.initialized {
			return nav;
		}
		let doc = self.doc(path);
		if let Some(doc) = doc {
			nav.positions = doc.navigation_history.iter().map(|position| self.to_shown(path, *position)).collect();
			nav.index = doc.navigation_history_index;
		}
		nav
	}

	pub fn set_document_format(&mut self, path: &str, format: &str) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).format = format.to_string();

		self.dirty = true;
	}

	pub fn get_document_format(&self, path: &str) -> String {
		if !self.initialized {
			return String::new();
		}
		let doc = self.doc(path);
		doc.map(|d| d.format.clone()).unwrap_or_default()
	}

	pub fn set_document_speech(&mut self, path: &str, speech: &DocumentSpeech) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).speech = speech.clone();

		self.dirty = true;
	}

	#[must_use]
	pub fn get_document_speech(&self, path: &str) -> DocumentSpeech {
		if !self.initialized {
			return DocumentSpeech::default();
		}
		let doc = self.doc(path);
		doc.map(|d| d.speech.clone()).unwrap_or_default()
	}

	pub fn set_document_navigation_unit(&mut self, path: &str, unit: Option<NavigationUnit>) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).navigation_unit = unit;

		self.dirty = true;
	}

	#[must_use]
	pub fn get_document_navigation_unit(&self, path: &str) -> Option<NavigationUnit> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| d.navigation_unit)
	}

	/// `None` hands the document back to the app's page layout.
	pub fn set_document_page_layout(&mut self, path: &str, layout: Option<PageLayout>) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).page_layout = layout;

		self.dirty = true;
	}

	#[must_use]
	pub fn get_document_page_layout(&self, path: &str) -> Option<PageLayout> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| d.page_layout)
	}

	/// The document's own page layout, or the app's where it has none.
	#[must_use]
	pub fn page_layout_for(&self, path: &str) -> PageLayout {
		self.get_document_page_layout(path).unwrap_or_else(|| self.get_page_layout())
	}

	/// `None` hands the braille book back to the app's table.
	pub fn set_document_braille_table(&mut self, path: &str, table: Option<&str>) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).braille_table = table.map(str::to_owned);
		self.dirty = true;
	}

	/// The braille book's own table, `None` when it has none or the one it had is gone, as after an update drops it.
	#[must_use]
	pub fn get_document_braille_table(&self, path: &str) -> Option<&'static str> {
		if !self.initialized {
			return None;
		}
		self.doc(path).and_then(|d| d.braille_table.as_deref().and_then(braille::table_name))
	}

	/// `None` goes back to detecting the encoding.
	pub fn set_document_encoding(&mut self, path: &str, encoding: Option<TextEncoding>) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).encoding = encoding.map(|encoding| encoding.name().to_owned());
		self.dirty = true;
	}

	#[must_use]
	pub fn get_document_encoding(&self, path: &str) -> Option<TextEncoding> {
		if !self.initialized {
			return None;
		}
		self.doc(path).and_then(|d| d.encoding.as_deref().and_then(TextEncoding::for_name))
	}

	/// Remembers the rendition the reader chose, to read the document in from now on.
	pub fn choose_rendition(&mut self, path: &str, rendition: &str) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).chosen_rendition = Some(rendition.to_string());
		self.dirty = true;
	}

	#[must_use]
	pub fn chosen_rendition(&self, path: &str) -> Option<String> {
		if !self.initialized {
			return None;
		}
		self.doc(path).and_then(|d| d.chosen_rendition.clone())
	}

	pub fn pass_over_renditions(&mut self, path: &str, renditions: Vec<String>) {
		if !self.initialized || self.passed_over_renditions(path) == renditions {
			return;
		}
		self.doc_mut(path).passed_over_renditions = renditions;
		self.dirty = true;
	}

	/// The renditions the reader passes over on the way to the next or previous one.
	#[must_use]
	pub fn passed_over_renditions(&self, path: &str) -> &[String] {
		if !self.initialized {
			return &[];
		}
		self.doc(path).map_or(&[], |d| &d.passed_over_renditions)
	}

	pub fn set_document_password(&mut self, path: &str, password: &str) {
		if !self.initialized {
			return;
		}
		self.doc_mut(path).password = password.to_string();

		self.dirty = true;
	}

	pub fn get_document_password(&self, path: &str) -> String {
		if !self.initialized {
			return String::new();
		}
		let doc = self.doc(path);
		doc.map(|d| d.password.clone()).unwrap_or_default()
	}

	pub fn set_document_download(&mut self, path: &str, name: &str, size: u64) {
		if !self.initialized {
			return;
		}
		let entry = self.doc_mut(path);
		entry.download_size = Some(size);
		entry.download_name = Some(name.to_string());

		self.dirty = true;
	}

	pub fn get_document_download_name(&self, path: &str) -> Option<String> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| d.download_name.clone())
	}

	pub fn get_document_download_size(&self, path: &str) -> Option<u64> {
		if !self.initialized {
			return None;
		}
		let doc = self.doc(path);
		doc.and_then(|d| d.download_size)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{config::settings::DocumentConfig, session::SegmentTypeFfi, util::test_support::TempDir};

	#[test]
	fn a_documents_own_start_position_is_taken_once_and_never_over_paperbacks() {
		let mut config = ConfigManager::in_memory();
		config.add_recent_document("new.qrd");
		config.seed_document_position("new.qrd", 40.into());
		assert_eq!(config.get_document_position("new.qrd"), 40);
		config.set_document_position("new.qrd", DocPos::ZERO);
		config.seed_document_position("new.qrd", 40.into());
		assert_eq!(config.get_document_position("new.qrd"), 0, "back at the top is where the reader left it");
		config.set_document_position("read.qrd", 7.into());
		config.seed_document_position("read.qrd", 40.into());
		assert_eq!(config.get_document_position("read.qrd"), 7);
	}

	#[test]
	fn a_documents_own_notes_become_notes_once_and_stay_deleted() {
		let mut config = ConfigManager::in_memory();
		config.add_bookmark("book.kes", 5.into(), 5.into(), "mine");
		let notes = [(30.into(), "second".to_string()), (5.into(), "first".to_string())];
		config.seed_document_notes("book.kes", &notes);
		let kept: Vec<(DocPos, String)> =
			config.get_bookmarks("book.kes").into_iter().map(|bm| (bm.start, bm.note)).collect();
		assert_eq!(kept, [(5.into(), "mine\nfirst".to_string()), (30.into(), "second".to_string())]);
		config.remove_bookmark("book.kes", 30.into(), 30.into(), None);
		config.seed_document_notes("book.kes", &notes);
		assert_eq!(config.get_bookmarks("book.kes").len(), 1, "a deleted note stays deleted");
	}

	#[test]
	fn the_renditions_to_pass_over_are_kept_for_each_document() {
		let dir = TempDir::new("passed-over-renditions");
		let path = dir.path().join("Paperback.toml");
		let mut config = ConfigManager::new();
		assert!(config.initialize(path.clone()));
		config.pass_over_renditions("book.epub", vec!["EPUB/en.opf".to_string()]);
		config.flush();
		let mut config = ConfigManager::new();
		assert!(config.initialize(path));
		assert_eq!(config.passed_over_renditions("book.epub"), ["EPUB/en.opf"]);
		assert!(config.passed_over_renditions("other.epub").is_empty());
		config.pass_over_renditions("book.epub", Vec::new());
		assert!(config.passed_over_renditions("book.epub").is_empty());
	}

	#[test]
	fn the_download_size_is_kept_for_each_link() {
		let mut config = ConfigManager::in_memory();
		assert_eq!(config.get_document_download_size("https://example.org/a.epub"), None);
		config.set_document_download("https://example.org/a.epub", "a.epub", 1_500_000);
		config.set_document_download("https://example.org/a.epub", "a.epub", 1_600_000);
		assert_eq!(config.get_document_download_size("https://example.org/a.epub"), Some(1_600_000));
		assert_eq!(config.get_document_download_size("https://example.org/b.epub"), None);
	}

	#[test]
	fn the_download_name_is_kept_for_each_link() {
		let mut config = ConfigManager::in_memory();
		assert_eq!(config.get_document_download_name("https://example.org/get?id=1"), None);
		config.set_document_download("https://example.org/get?id=1", "Old.epub", 10);
		config.set_document_download("https://example.org/get?id=1", "Moby Dick.epub", 10);
		assert_eq!(
			config.get_document_download_name("https://example.org/get?id=1").as_deref(),
			Some("Moby Dick.epub")
		);
		assert_eq!(config.get_document_download_name("https://example.org/get?id=2"), None);
	}

	#[test]
	fn each_document_keeps_its_own_navigation_unit() {
		let mut config = ConfigManager::in_memory();
		let heading = NavigationUnit::Segment { segment_type: SegmentTypeFfi::Heading };
		assert_eq!(config.get_document_navigation_unit("a.epub"), None);
		config.set_document_navigation_unit("a.epub", Some(heading));
		config.set_document_navigation_unit("b.mp3", Some(NavigationUnit::Seconds { seconds: 30 }));
		assert_eq!(config.get_document_navigation_unit("a.epub"), Some(heading));
		assert_eq!(config.get_document_navigation_unit("b.mp3"), Some(NavigationUnit::Seconds { seconds: 30 }));
		config.set_document_navigation_unit("a.epub", None);
		assert_eq!(config.get_document_navigation_unit("a.epub"), None);
	}

	#[test]
	fn a_document_page_layout_overrides_the_app_one_until_cleared() {
		let mut config = ConfigManager::in_memory();
		config.set_page_layout(PageLayout::Lines);
		config.set_document_page_layout("pattern.pdf", Some(PageLayout::Columns));
		assert_eq!(config.page_layout_for("pattern.pdf"), PageLayout::Columns);
		assert_eq!(config.page_layout_for("novel.pdf"), PageLayout::Lines);
		config.set_document_page_layout("pattern.pdf", None);
		assert_eq!(config.page_layout_for("pattern.pdf"), PageLayout::Lines);
		let document = DocumentConfig { page_layout: Some(PageLayout::Columns), ..Default::default() };
		let json = serde_json::to_string(&document).expect("serialize");
		assert!(json.contains(r#""page_layout":"columns""#), "{json}");
	}

	#[test]
	fn a_braille_book_keeps_its_own_table_until_cleared() {
		let mut config = ConfigManager::in_memory();
		config.set_document_braille_table("old.brf", Some("en-us-g2.ctb"));
		assert_eq!(config.get_document_braille_table("old.brf"), Some("en-us-g2.ctb"));
		assert_eq!(config.get_document_braille_table("new.brf"), None);
		config.set_document_braille_table("old.brf", None);
		assert_eq!(config.get_document_braille_table("old.brf"), None);
		config.set_document_braille_table("old.brf", Some("no-such-table.ctb"));
		assert_eq!(config.get_document_braille_table("old.brf"), None);
	}

	#[test]
	fn a_document_keeps_the_encoding_chosen_for_it_until_cleared() {
		let mut config = ConfigManager::in_memory();
		let polish = TextEncoding::for_name("windows-1250");
		config.set_document_encoding("old.txt", polish);
		assert_eq!(config.get_document_encoding("old.txt"), polish);
		assert_eq!(config.get_document_encoding("new.txt"), None);
		config.set_document_encoding("old.txt", None);
		assert_eq!(config.get_document_encoding("old.txt"), None);
	}

	#[test]
	fn a_navigation_unit_survives_a_save() {
		let unit = NavigationUnit::Segment { segment_type: SegmentTypeFfi::ListItem };
		let document = DocumentConfig { navigation_unit: Some(unit), ..Default::default() };
		let json = serde_json::to_string(&document).expect("serialize");
		assert!(json.contains(r#""navigation_unit":{"segment":{"segment_type":"list_item"}}"#), "{json}");
		let back: DocumentConfig = serde_json::from_str(&json).expect("deserialize");
		assert_eq!(back.navigation_unit, Some(unit));
	}

	#[test]
	fn temporary_bookmark_set_get_overwrite_clear() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		let path = "book.epub";
		assert_eq!(config.get_temporary_bookmark(path), None);
		config.set_temporary_bookmark(path, Some(42_000.into()), None);
		assert_eq!(config.get_temporary_bookmark(path), Some((42_000.into(), None)));
		config.set_temporary_bookmark(path, Some(43_000.into()), Some(90_500));
		assert_eq!(config.get_temporary_bookmark(path), Some((43_000.into(), Some(90_500))));
		config.set_temporary_bookmark(path, None, Some(1));
		assert_eq!(config.get_temporary_bookmark(path), None);
	}

	#[test]
	fn audio_time_set_get_and_overwrite() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		let path = "book.zip";
		assert_eq!(config.get_document_audio_time(path), None);
		config.set_document_audio_time(path, Some(24_739_688));
		assert_eq!(config.get_document_audio_time(path), Some(24_739_688));
		config.set_document_audio_time(path, Some(24_800_000));
		assert_eq!(config.get_document_audio_time(path), Some(24_800_000));
	}

	#[test]
	fn audio_time_none_does_not_clear_a_stored_value() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		let path = "book.zip";
		config.set_document_audio_time(path, Some(5_000));
		config.set_document_audio_time(path, None);
		assert_eq!(config.get_document_audio_time(path), Some(5_000));
	}
}
