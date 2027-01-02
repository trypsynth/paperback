use std::{mem, path::Path, sync::Mutex};

use crate::{
	anchor::{self, Anchor},
	audio::AudioTimeline,
	display::{self, DisplayMap, DisplaySettings},
	document::{
		self, DocLen, DocPos, Document, DocumentHandle, Edit, MarkerType, ParseSettings, ParserContext, ParserFlags,
		Rendition, RenditionPlace, ReplaceOutcome, Stretch, rendition_beside,
	},
	parser,
	reader_core::record_history_position,
	types::{self as ffi},
};
#[cfg(feature = "uniffi")]
use crate::{document::PageLayout, util::encoding::TextEncoding};

mod audio;
mod chapter;
mod export;
mod find_all;
mod images;
mod links;
mod navigation;
mod page_numbers;
mod reading_step;
mod search;
mod selection;
mod stats;
mod window;

pub use find_all::{FindAllLine, FindSpan};
pub use page_numbers::PageNumbers;
pub use selection::{ExpandOutcome, IncrementalSelection, LineBoundsFn, ReduceOutcome, SelectionStep, SelectionUnit};
pub use window::{ParagraphFormat, PicturePlace, WHOLE_DOCUMENT_LEN, WINDOW_LEN, WindowSlice};

const MAX_HISTORY_LEN: usize = 10;
const HISTORY_DISTANCE_THRESHOLD: DocLen = DocLen::from_raw(300);
// Past one seek keypress (10 s by default) but short enough to catch a jump to the next track.
const AUDIO_HISTORY_DISTANCE_THRESHOLD_MS: u64 = 30_000;

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchOptionsFfi {
	pub match_case: bool,
	pub whole_word: bool,
	pub regex: bool,
	pub forward: bool,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchResultFfi {
	pub found: bool,
	pub wrapped: bool,
	pub position: DocPos,
}

#[derive(Debug, Clone)]
pub struct WebviewTarget {
	pub path: String,
	pub fragment: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SourceView {
	pub path: String,
	/// A position in the source, which opens as a document of its own, not in this document.
	pub caret: DocPos,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct StatusInfo {
	pub line_number: i64,
	pub character_number: i64,
	pub percentage: i32,
}

#[derive(Debug, Clone)]
pub struct NavigationResult {
	pub found: bool,
	pub wrapped: bool,
	pub offset: DocPos,
	pub marker_text: String,
	pub marker_level: i32,
	pub marker_index: i32,
	pub not_supported: bool,
}

impl NavigationResult {
	const fn not_found() -> Self {
		Self {
			found: false,
			wrapped: false,
			offset: DocPos::ZERO,
			marker_text: String::new(),
			marker_level: 0,
			marker_index: -1,
			not_supported: false,
		}
	}

	const fn not_supported() -> Self {
		Self {
			found: false,
			wrapped: false,
			offset: DocPos::ZERO,
			marker_text: String::new(),
			marker_level: 0,
			marker_index: -1,
			not_supported: true,
		}
	}

	fn from_nav_result(result: &ffi::NavResult) -> Self {
		Self {
			found: result.found,
			wrapped: result.wrapped,
			offset: result.offset,
			marker_text: result.marker_text.clone(),
			marker_level: result.marker_level,
			marker_index: -1,
			not_supported: false,
		}
	}
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct LinkActivationResult {
	pub found: bool,
	pub action: LinkAction,
	pub offset: DocPos,
	pub url: String,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkAction {
	Internal,
	External,
	#[default]
	NotFound,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentTypeFfi {
	Paragraph,
	Line,
	Heading,
	Link,
	Section,
	Page,
	List,
	ListItem,
	Table,
	Separator,
	Image,
	Figure,
	Formula,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy)]
pub enum SegmentDirectionFfi {
	Current,
	Next,
	Previous,
}

/// Check `found`, not blank `text`: a plain-audio DAISY section is found but its text is a placeholder space.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct TextSegmentFfi {
	pub text: String,
	pub start_pos: DocPos,
	pub end_pos: DocPos,
	pub found: bool,
}

/// What the mobile reading bar steps by; stepping by time is a seek on the app's own audio player.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone)]
pub enum StepUnitFfi {
	Segment {
		segment_type: SegmentTypeFfi,
	},
	/// `options.forward` is ignored: the step's direction decides it.
	Find {
		query: String,
		options: SearchOptionsFfi,
	},
}

/// `text` is never blank when `found`: a segment with no text of its own reads as its section's title.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingStepFfi {
	pub found: bool,
	pub position: DocPos,
	pub text: String,
}

/// Empty where there is no such paragraph.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadingAheadFfi {
	pub next: String,
	pub after_next: String,
	pub previous: String,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioClipFfi {
	pub found: bool,
	pub source: i32,
	pub clip_begin_ms: i64,
	pub clip_end_ms: i64,
	pub start: DocPos,
	pub end: DocPos,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioCursorFfi {
	pub found: bool,
	pub clip_index: i32,
	pub seek_ms: i64,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioPointFfi {
	pub found: bool,
	pub position: DocPos,
	pub time_ms: i64,
}

/// How far through a chapter the reader is. A chapter is measured by time or by words, never both: `words_left` is negative when it is by time, and `elapsed_ms` and `total_ms` are when it is by words.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChapterProgressFfi {
	pub found: bool,
	pub title: String,
	pub percent: i32,
	pub words_left: i64,
	pub elapsed_ms: i64,
	pub total_ms: i64,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Error), uniffi(flat_error))]
#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
	#[error("Parse error: {0}")]
	ParseError(String),
}

impl From<String> for DocumentError {
	fn from(s: String) -> Self {
		Self::ParseError(s)
	}
}

impl LinkActivationResult {
	const fn not_found() -> Self {
		Self { found: false, action: LinkAction::NotFound, offset: DocPos::ZERO, url: String::new() }
	}
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct DocumentSession {
	handle: DocumentHandle,
	file_path: String,
	history: Vec<DocPos>,
	history_index: usize,
	parser_flags: ParserFlags,
	/// Kept so views that re-render the source parse it the same way.
	parse_settings: ParseSettings,
	/// Kept so a second read of the file (the picture behind an image line) gets past the same lock.
	password: String,
	/// `handle` holds the text as shown; this keeps the parsed text behind it while a display setting makes them differ.
	display: Display,
	/// The reader's place as taken over from another rendition.
	followed: Mutex<Option<Stretch>>,
}

#[derive(Debug, Default)]
pub(crate) struct Display {
	settings: DisplaySettings,
	parsed: Option<Document>,
	map: DisplayMap,
}

/// An edit's effect on the shown text, for the caret and anything else on screen, and on the parsed text, for saved positions.
#[derive(Debug, Clone)]
pub struct TextEdit {
	pub shown: ReplaceOutcome,
	pub parsed: ReplaceOutcome,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct TocEntry {
	pub title: String,
	pub position: DocPos,
	pub level: i32,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct LineMarker {
	pub mtype: MarkerType,
	pub position: DocPos,
	pub text: String,
	pub reference: String,
	pub level: i32,
	pub length: DocLen,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct DocumentStatsFfi {
	pub word_count: i64,
	pub line_count: i64,
	pub char_count: i64,
	pub char_count_no_whitespace: i64,
	pub audio_file_count: i64,
	/// `-1` when there is no audio or any file's length is unknown.
	pub audio_total_duration_ms: i64,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct HeadingTreeItemFfi {
	pub offset: DocPos,
	pub text: String,
	pub parent_index: i32,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct HeadingTreeFfi {
	pub items: Vec<HeadingTreeItemFfi>,
	pub closest_index: i32,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct LinkListItemFfi {
	pub offset: DocPos,
	pub text: String,
}

#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone)]
pub struct LinkListFfi {
	pub items: Vec<LinkListItemFfi>,
	pub closest_index: i32,
}

// uniffi::export reads attributes literally and does not see through cfg_attr, so the whole block is behind the feature.
#[cfg(feature = "uniffi")]
#[uniffi::export]
impl DocumentSession {
	// `language` is the reader's, as a language tag.
	#[uniffi::constructor(name = "new_ffi", default(encoding = None, language = None, rendition = None))]
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
	pub fn new_ffi(
		file_path: String,
		password: String,
		forced_extension: String,
		render_tables_inline: bool,
		page_layout: PageLayout,
		encoding: Option<String>,
		display: DisplaySettings,
		language: Option<String>,
		rendition: Option<String>,
	) -> Result<Self, DocumentError> {
		// The mobile front ends have reader-facing switches only for these, so they take the other defaults.
		let settings = ParseSettings {
			render_tables_inline,
			page_layout,
			encoding: encoding.as_deref().and_then(TextEncoding::for_name),
			rendition,
			rendition_language: language,
			..ParseSettings::default()
		};
		let mut session =
			Self::new(&file_path, &password, &forced_extension, settings).map_err(DocumentError::ParseError)?;
		// A session can't be changed once the apps hold it, so a new display setting reads the book again, and a place carries over through `to_parsed` on the old session and `to_shown` on the new.
		session.set_display_settings(display);
		Ok(session)
	}
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl DocumentSession {
	#[must_use]
	pub fn title(&self) -> String {
		self.handle.document().title.clone()
	}

	#[must_use]
	pub fn author(&self) -> String {
		self.handle.document().author.clone()
	}

	/// Whether the reader can say what encoding the document is in. A zip of pages can hold several, so it is left to detection.
	#[must_use]
	pub fn takes_text_encoding(&self) -> bool {
		let zipped = Path::new(&self.file_path)
			.extension()
			.is_some_and(|extension| ["zip", "htmlz"].iter().any(|zip| extension.eq_ignore_ascii_case(zip)));
		self.parser_flags.contains(ParserFlags::SUPPORTS_TEXT_ENCODING) && !zipped
	}

	/// The language the document's rendition was selected for, to read it again in the same one.
	#[must_use]
	pub fn language(&self) -> Option<String> {
		self.parse_settings.rendition_language.clone()
	}

	/// The renditions the document can be read in; none when it has only this one.
	#[must_use]
	pub fn renditions_ffi(&self) -> Vec<Rendition> {
		self.renditions().to_vec()
	}

	/// The one of [`Self::renditions_ffi`] this is.
	#[must_use]
	pub fn rendition_ffi(&self) -> Option<Rendition> {
		self.parsed().rendition().cloned()
	}

	/// The rendition after or before the one at `from` that isn't at one of `skipped`, going round at the ends.
	#[must_use]
	#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
	pub fn rendition_beside(&self, from: String, skipped: Vec<String>, forward: bool) -> Option<Rendition> {
		let all = self.renditions();
		let current = all.iter().position(|rendition| rendition.path == from)?;
		let skipped: Vec<bool> = all.iter().map(|rendition| skipped.contains(&rendition.path)).collect();
		rendition_beside(current, &skipped, forward).map(|index| all[index].clone())
	}

	#[must_use]
	pub fn start_position(&self) -> Option<DocPos> {
		self.handle.document().start_position
	}

	#[must_use]
	pub fn content(&self) -> String {
		self.handle.document().buffer.content.clone()
	}

	/// Where a position in the text as shown is in the text as parsed, which display settings never change.
	#[must_use]
	pub fn to_parsed(&self, shown: DocPos) -> DocPos {
		self.display.map.to_parsed(shown)
	}

	#[must_use]
	pub fn to_shown(&self, parsed: DocPos) -> DocPos {
		self.display.map.to_shown(parsed)
	}

	/// Where the reader's `position` in `old`, the same document read before, is in this session; none when the words there are gone. In another rendition it is where [`Self::follow_rendition`] goes on. The start stays the start, whatever is added before its words.
	#[must_use]
	pub fn place_from(&self, old: &Self, position: DocPos) -> Option<DocPos> {
		if let Some((_, place)) = self.place_in_rendition(old, position) {
			return Some(place);
		}
		if position == DocPos::ZERO { Some(position) } else { self.places_from(old, &[position])[0] }
	}
}

impl DocumentSession {
	pub fn new(
		file_path: &str,
		password: &str,
		forced_extension: &str,
		settings: ParseSettings,
	) -> Result<Self, String> {
		let mut context = ParserContext::new(file_path.to_string());
		if !password.is_empty() {
			context = context.with_password(password.to_string());
		}
		if !forced_extension.is_empty() {
			context = context.with_forced_extension(forced_extension.to_string());
		}
		context = context.with_parse_settings(settings.clone());
		let parser_flags = parser::get_parser_flags_for_context(&context);
		let doc = parser::parse_document(&context).map_err(|e| e.to_string())?;
		let mut session = Self {
			handle: DocumentHandle::default(),
			file_path: file_path.to_string(),
			history: Vec::new(),
			history_index: 0,
			parser_flags,
			parse_settings: settings,
			password: password.to_string(),
			display: Display::default(),
			followed: Mutex::default(),
		};
		// Even the default settings can show a document differently from how it was read, as they do several blank lines in a row.
		session.show(doc);
		Ok(session)
	}

	/// Shows the parsed text again under `settings` without reading the file; Back's history moves with it. Positions held elsewhere go through [`Self::to_parsed`] before and [`Self::to_shown`] after.
	pub fn set_display_settings(&mut self, settings: DisplaySettings) {
		if settings == self.display.settings {
			return;
		}
		let history: Vec<DocPos> = self.history.iter().map(|position| self.to_parsed(*position)).collect();
		let parsed = match self.display.parsed.take() {
			Some(parsed) => parsed,
			None => mem::take(&mut self.handle).into_document(),
		};
		self.display.settings = settings;
		self.show(parsed);
		self.history = history.into_iter().map(|position| self.to_shown(position)).collect();
	}

	fn show(&mut self, parsed: Document) {
		if let Some((shown, map)) = display::build(&parsed, &self.display.settings) {
			self.handle = DocumentHandle::new(shown);
			self.display.parsed = Some(parsed);
			self.display.map = map;
		} else {
			self.handle = DocumentHandle::new(parsed);
			self.display.map = DisplayMap::default();
		}
	}

	#[must_use]
	pub const fn display_settings(&self) -> &DisplaySettings {
		&self.display.settings
	}

	/// What saved positions convert through; [`crate::config::ConfigManager::set_display_map`] takes it.
	#[must_use]
	pub const fn display_map(&self) -> &DisplayMap {
		&self.display.map
	}

	/// The file's own notes, in the text as parsed; [`crate::config::ConfigManager::seed_document_notes`] takes them.
	#[must_use]
	pub fn document_notes(&self) -> &[(DocPos, String)] {
		&self.parsed().notes
	}

	#[must_use]
	pub const fn parse_settings(&self) -> &ParseSettings {
		&self.parse_settings
	}

	/// The document as read, before any display setting.
	#[must_use]
	pub fn parsed(&self) -> &Document {
		self.display.parsed.as_ref().unwrap_or_else(|| self.handle.document())
	}

	/// Where `positions` in `old`'s text as shown are in this session's, as when a document is read again; `None` for one whose words are gone.
	#[must_use]
	pub fn places_from(&self, old: &Self, positions: &[DocPos]) -> Vec<Option<DocPos>> {
		// Only the display settings differ, so every place has an exact counterpart, even in text that repeats or a picture now hidden.
		if self.parsed().buffer.content == old.parsed().buffer.content {
			return positions.iter().map(|position| Some(self.to_shown(old.to_parsed(*position)))).collect();
		}
		let (was, now) = (old.handle.document(), self.handle.document());
		let anchors: Vec<Anchor> = positions.iter().map(|position| Anchor::at(was, *position)).collect();
		let places: Vec<(DocPos, &Anchor)> = positions.iter().copied().zip(&anchors).collect();
		anchor::find(&places, was.buffer.len(), now).into_iter().map(|landing| Some(landing?.start)).collect()
	}

	/// The renditions the document can be read in, the default first; none when it has only this one.
	#[must_use]
	pub fn renditions(&self) -> &[Rendition] {
		self.parsed().renditions.as_ref().map_or(&[], |renditions| &renditions.all)
	}

	/// The one of [`Self::renditions`] that is read when none is asked for and nothing is known of the reader.
	#[must_use]
	pub fn usual_rendition(&self) -> Option<&Rendition> {
		self.parsed().renditions.as_ref().and_then(|renditions| renditions.all.get(renditions.usual))
	}

	/// The document read again from its file in the rendition at `path`, with default display settings; `None` when it has none there that can be read.
	#[must_use]
	pub fn in_rendition(&self, path: &str, forced_extension: &str) -> Option<Self> {
		self.renditions().iter().find(|rendition| rendition.path == path)?;
		let settings = ParseSettings { rendition: Some(path.to_string()), ..self.parse_settings.clone() };
		let session = Self::new(&self.file_path, &self.password, forced_extension, settings);
		session
			.inspect_err(|error| tracing::warn!(path, %error, "a rendition could not be read"))
			.ok()
			.filter(|session| session.is_in_rendition(path))
	}

	/// Whether this is the rendition at `path`.
	#[must_use]
	pub fn is_in_rendition(&self, path: &str) -> bool {
		self.parsed().rendition().is_some_and(|rendition| rendition.path == path)
	}

	/// Goes on where the reader was in `old`, this document in another rendition: returns where `caret` is now, and takes Back's history along. A caret still where it was put on coming from yet another rendition goes on from its place there. `None` when `old` isn't another rendition.
	pub fn follow_rendition(&mut self, old: &Self, caret: DocPos) -> Option<DocPos> {
		let (history, caret) = self.place_in_rendition(old, caret)?;
		self.set_history(&history, old.history_index);
		Some(caret)
	}

	/// Has a caret at `position` in the parsed text go back to `origin`.
	pub(crate) fn set_origin(&self, position: DocPos, origin: &RenditionPlace) {
		*self.followed.lock().unwrap() = Some(Stretch::at(position, Some(origin.clone())));
	}

	/// Where the history of `old` and `caret` in it are in this other rendition of it, keeping where the caret came from.
	fn place_in_rendition(&self, old: &Self, caret: DocPos) -> Option<(Vec<DocPos>, DocPos)> {
		let (now, was) = (self.parsed(), old.parsed());
		if !now.is_other_rendition_of(was) {
			return None;
		}
		let caret = old.to_parsed(caret);
		let still_there = |stretch: &Stretch| old.to_parsed(old.to_shown(stretch.start)) == caret;
		let origin = old.followed.lock().unwrap().clone().filter(still_there).and_then(|stretch| stretch.origin);
		let mut stretches: Vec<Stretch> =
			old.history.iter().map(|position| Stretch::at(old.to_parsed(*position), None)).collect();
		stretches.push(Stretch::at(caret, origin));
		let mut moved = now.from_rendition(was, stretches);
		let followed = moved.pop()?;
		let history = moved.iter().map(|stretch| self.to_shown(stretch.start)).collect();
		let caret = self.to_shown(followed.start);
		*self.followed.lock().unwrap() = Some(followed);
		Some((history, caret))
	}

	#[must_use]
	pub const fn handle(&self) -> &DocumentHandle {
		&self.handle
	}

	#[must_use]
	pub fn nearest_pos(&self, raw: i64) -> DocPos {
		self.handle.document().buffer.nearest_pos(raw)
	}

	/// Returns how many positions longer the shown document got, negative when shorter.
	pub fn replace_range(&mut self, start: DocPos, end: DocPos, text: &str) -> i64 {
		let doc_end = self.handle.document().buffer.end();
		self.replace_ranges(vec![Edit { start: start.min(doc_end), end: end.min(doc_end), text: text.to_string() }])
			.shown
			.total_delta
	}

	/// `edits` are in the shown text. The parsed text behind it takes them too, with the shown text built from it again, so the two can't drift. Back and Forward would otherwise land where the text used to be.
	fn replace_ranges(&mut self, edits: Vec<Edit>) -> TextEdit {
		let Some(mut parsed) = self.display.parsed.take() else {
			let outcome = self.handle.replace_ranges(edits);
			for position in &mut self.history {
				*position = outcome.shift(*position);
			}
			return TextEdit { shown: outcome.clone(), parsed: outcome };
		};
		let history: Vec<DocPos> = self.history.iter().map(|position| self.to_parsed(*position)).collect();
		let parsed_edits: Vec<Edit> = edits
			.iter()
			.map(|edit| Edit {
				start: self.display.map.to_parsed_start(edit.start),
				end: self.display.map.to_parsed(edit.end),
				text: edit.text.clone(),
			})
			.collect();
		let shown = self.handle.replace_ranges(edits);
		let outcome = parsed.replace_ranges(parsed_edits);
		self.show(parsed);
		self.history = history.into_iter().map(|position| self.to_shown(outcome.shift(position))).collect();
		TextEdit { shown, parsed: outcome }
	}

	/// Pages are 1-based; [`Self::replace_image_only_pages`] consumes the markers, so a recognized page never comes back.
	#[must_use]
	pub fn image_only_pages(&self) -> Vec<(i32, DocPos)> {
		self.handle
			.document()
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::ImageOnlyPage)
			.map(|marker| (self.current_page(marker.position), marker.position))
			.collect()
	}

	/// Matches anywhere on the placeholder line, so Enter works wherever the caret is on it.
	#[must_use]
	pub fn image_only_page_at(&self, position: DocPos) -> Option<DocPos> {
		let (start, end) = self.line_bounds_at(position)?;
		self.handle
			.document()
			.buffer
			.markers
			.iter()
			.find(|marker| {
				marker.mtype == MarkerType::ImageOnlyPage && marker.position >= start && marker.position <= end
			})
			.map(|marker| marker.position)
	}

	pub fn replace_image_only_pages(&mut self, pages: &[(DocPos, String)]) -> TextEdit {
		let edits: Vec<Edit> = pages
			.iter()
			.filter(|(offset, _)| self.image_only_page_at(*offset).is_some())
			.filter_map(|(offset, text)| {
				let (start, end) = self.line_bounds_at(*offset)?;
				Some(Edit { start, end, text: text.clone() })
			})
			.collect();
		self.replace_ranges(edits)
	}

	/// Unlike [`Self::line_bounds_at`] the span includes the trailing newline, so a replacement must put one back or the next page's `PageBreak` no longer starts a line.
	/// Starting on the page-break marker is what keeps the marker alive across a replace.
	#[must_use]
	pub fn page_text_bounds(&self, page: i32) -> Option<(DocPos, DocPos)> {
		let index = usize::try_from(page.checked_sub(1)?).ok()?;
		let offsets = self.page_offsets();
		let start = *offsets.get(index)?;
		let end = offsets.get(index + 1).copied().unwrap_or_else(|| self.handle.document().buffer.end());
		Some((start, end.max(start)))
	}

	/// Keyed by 1-based page, not offset, because each applied page moves every offset after it; spans are re-resolved from live markers.
	/// Re-OCR of a text page drops the markers inside it, since markers pointing into replaced text would be worse than none.
	pub fn replace_ocr_pages(&mut self, pages: &[(i32, String)]) -> TextEdit {
		let edits: Vec<Edit> = pages
			.iter()
			.filter_map(|(page, text)| {
				let (start, end) = self.page_text_bounds(*page)?;
				if let Some(placeholder) = self.image_only_page_at(start) {
					// `line_bounds_at` stops before the newline, so the text goes in without one.
					let (line_start, line_end) = self.line_bounds_at(placeholder)?;
					return Some(Edit { start: line_start, end: line_end, text: text.clone() });
				}
				// The page span includes its newline, so the replacement must carry one.
				let text = if text.ends_with('\n') { text.clone() } else { format!("{text}\n") };
				let doc_end = self.handle.document().buffer.end();
				Some(Edit { start: start.min(doc_end), end: end.min(doc_end), text })
			})
			.collect();
		self.replace_ranges(edits)
	}

	#[must_use]
	pub fn audio(&self) -> Option<&AudioTimeline> {
		self.handle.document().audio.as_ref()
	}

	#[must_use]
	pub fn file_path(&self) -> &str {
		&self.file_path
	}

	#[must_use]
	pub fn stats(&self) -> &document::DocumentStats {
		self.handle.document().stats()
	}

	#[must_use]
	pub fn get_history(&self) -> (&[DocPos], usize) {
		(&self.history, self.history_index)
	}

	pub fn set_history(&mut self, positions: &[DocPos], index: usize) {
		self.history = positions.to_vec();
		self.history_index = index.min(self.history.len().saturating_sub(1));
	}

	/// A short jump records nothing, since a spot inside the paragraph being read is not worth returning to.
	/// A plain audio bundle has one placeholder character per file, so audio distance counts too.
	pub fn record_jump(&mut self, from: DocPos, to: DocPos) {
		let text_distance_worth_recording = to.since(from).max(from.since(to)) >= HISTORY_DISTANCE_THRESHOLD;
		let audio_distance_worth_recording =
			self.audio_distance_ms(from, to).is_some_and(|ms| ms >= AUDIO_HISTORY_DISTANCE_THRESHOLD_MS);
		if text_distance_worth_recording || audio_distance_worth_recording {
			record_history_position(&mut self.history, &mut self.history_index, from, MAX_HISTORY_LEN);
		}
	}

	fn audio_distance_ms(&self, from: DocPos, to: DocPos) -> Option<u64> {
		let audio = self.audio()?;
		let from_ms = audio.point_for_position(from)?.time_ms;
		let to_ms = audio.point_for_position(to)?.time_ms;
		Some(from_ms.abs_diff(to_ms))
	}
}

#[cfg(test)]
mod tests;

#[cfg(test)]
impl DocumentSession {
	/// A session over plain `text`, for tests outside this module.
	pub(crate) fn from_text(text: &str) -> Self {
		Self::from_buffer(document::DocumentBuffer::with_content(text.to_string()))
	}

	pub(crate) fn from_buffer(buffer: document::DocumentBuffer) -> Self {
		tests::session_from_buffer(buffer)
	}
}
