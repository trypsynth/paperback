//! The renditions of a document, such as the translations a multilingual book holds, and how a place in one is found in another.

use std::{
	cell::LazyCell,
	cmp::Reverse,
	hash::{DefaultHasher, Hash, Hasher},
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use super::{DocLen, DocPos, Document, is_heading_marker};
use crate::{
	anchor::{Anchor, find_or_estimate, scale},
	reading::{line_bounds, line_of},
};

/// How far past a mapped place a position still goes to it, rather than on the way to the next.
const NEAR: DocLen = DocLen::from_raw(1000);

/// One of the versions of a document its file holds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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

/// The rendition after or before the one at `current` that isn't skipped, going round at the ends.
#[must_use]
pub fn rendition_beside(current: usize, skipped: &[bool], next: bool) -> Option<usize> {
	let count = skipped.len();
	(1..count).map(|step| (current + if next { step } else { count - step }) % count).find(|&index| !skipped[index])
}

/// The renditions a file holds, for one that holds several.
#[derive(Debug, Clone, Default)]
pub struct Renditions {
	/// The default first.
	pub all: Vec<Rendition>,
	/// Which of them the document is.
	pub current: usize,
	/// Which of them is read when none is asked for and nothing is known of the reader.
	pub usual: usize,
	/// Tells the mapping that links `places` from that of another file.
	pub mapping: String,
	/// Where the places its mapping links are in this rendition, in the same order in each; `None` for one it doesn't have. Empty without a mapping.
	pub places: Vec<Option<DocPos>>,
}

/// A stretch of text in the rendition it was chosen in, which is found from there in every other one, and again exactly on the way back.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RenditionPlace {
	rendition: String,
	/// [`Document::text_hash`] of that rendition.
	text: String,
	start: DocPos,
	end: DocPos,
	/// Which of [`Renditions::places`] it is at, under [`Renditions::mapping`].
	#[serde(default, skip_serializing_if = "Option::is_none")]
	mapped: Option<usize>,
	/// Whether it is more than [`NEAR`] past that.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	is_far: bool,
	#[serde(default, skip_serializing_if = "String::is_empty")]
	mapping: String,
}

impl RenditionPlace {
	/// Tells it from another place while the app runs.
	#[must_use]
	pub fn id(&self) -> u64 {
		let mut hasher = DefaultHasher::new();
		self.hash(&mut hasher);
		hasher.finish()
	}
}

/// A stretch of a document's text, and where it was chosen if that was in another rendition.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stretch {
	pub start: DocPos,
	pub end: DocPos,
	pub origin: Option<RenditionPlace>,
}

impl Stretch {
	pub(crate) const fn at(position: DocPos, origin: Option<RenditionPlace>) -> Self {
		Self { start: position, end: position, origin }
	}
}

impl Document {
	/// The rendition this is; `None` for a document that has no others.
	#[must_use]
	pub fn rendition(&self) -> Option<&Rendition> {
		self.renditions.as_ref().and_then(|renditions| renditions.all.get(renditions.current))
	}

	#[must_use]
	pub fn is_other_rendition_of(&self, old: &Self) -> bool {
		matches!((self.rendition(), old.rendition()), (Some(now), Some(was)) if now.path != was.path)
	}

	/// This document with [`Renditions::usual`] the one at `path`, if it has that.
	pub(crate) fn with_usual_rendition(mut self, path: Option<&str>) -> Self {
		if let Some(renditions) = &mut self.renditions
			&& let Some(usual) = renditions.all.iter().position(|rendition| Some(rendition.path.as_str()) == path)
		{
			renditions.usual = usual;
		}
		self
	}

	/// Tells one text from another.
	pub(crate) fn text_hash(&self) -> String {
		hash(&self.buffer.content)
	}

	fn mapped_places(&self) -> &[Option<DocPos>] {
		self.renditions.as_ref().map_or(&[], |renditions| &renditions.places)
	}

	fn mapped_at(&self, index: usize) -> Option<DocPos> {
		self.mapped_places().get(index).copied().flatten()
	}

	fn mapping(&self) -> &str {
		self.renditions.as_ref().map_or("", |renditions| &renditions.mapping)
	}

	/// Where stretches of `old`, this document in another rendition, are in this one: at the place the mapping links, or by their words without a mapping that both have.
	#[must_use]
	pub fn from_rendition(&self, old: &Self, stretches: Vec<Stretch>) -> Vec<Stretch> {
		let (Some(now), Some(was)) = (self.rendition(), old.rendition()) else { return stretches };
		let is_mapped = self.mapping() == old.mapping()
			&& [self, old].iter().all(|document| document.mapped_places().iter().any(Option::is_some));
		let (text, old_text) = (LazyCell::new(|| self.text_hash()), LazyCell::new(|| old.text_hash()));
		let by_words = if is_mapped { Vec::new() } else { self.find_words(old, &stretches) };
		stretches
			.into_iter()
			.enumerate()
			.map(|(index, stretch)| {
				let Stretch { start, end, origin } = stretch;
				let origin = origin.unwrap_or_else(|| {
					let mapped = old.mapped_place(start, |_| true);
					let at = mapped.and_then(|index| old.mapped_at(index)).unwrap_or_default();
					RenditionPlace {
						rendition: was.path.clone(),
						text: old_text.clone(),
						start,
						end,
						mapped,
						is_far: start.since(at) > NEAR,
						mapping: old.mapping().to_string(),
					}
				});
				let is_back = origin.rendition == now.path;
				if is_back && origin.text == *text {
					return Stretch { start: origin.start, end: origin.end, origin: None };
				}
				if !is_mapped {
					let (start, end) = by_words[index];
					return Stretch { start, end, origin: (!is_back).then_some(origin) };
				}
				let linked =
					origin.mapped.filter(|_| origin.mapping == self.mapping()).and_then(|index| self.mapped_at(index));
				let start = match linked {
					Some(linked) if !origin.is_far => linked,
					_ => self.mapped_position(old, start).max(linked.unwrap_or_default()),
				};
				Stretch { start, end: start, origin: (!is_back).then_some(origin) }
			})
			.collect()
	}

	fn find_words(&self, old: &Self, stretches: &[Stretch]) -> Vec<(DocPos, DocPos)> {
		let positions: Vec<DocPos> = stretches.iter().flat_map(|stretch| [stretch.start, stretch.end]).collect();
		let anchors: Vec<Anchor> = positions.iter().map(|position| Anchor::at(old, *position)).collect();
		let places: Vec<(DocPos, &Anchor)> = positions.into_iter().zip(&anchors).collect();
		let landings = find_or_estimate(&places, old.buffer.len(), self);
		let ranges = places.as_chunks::<2>().0.iter().zip(landings.as_chunks::<2>().0);
		ranges
			.map(|(was, now)| {
				let start = if was[0].0 == DocPos::ZERO { DocPos::ZERO } else { now[0].start };
				(start, if was[1].0 > was[0].0 { now[1].end.max(start) } else { start })
			})
			.collect()
	}

	/// Where `position` in `old` is by the places mapped in both: at the last one before it, or when that is far back, at the start of the paragraph nearest to as far on the way from there to the next.
	fn mapped_position(&self, old: &Self, position: DocPos) -> DocPos {
		let in_both = |index: usize| old.mapped_at(index).zip(self.mapped_at(index));
		let last = old.mapped_place(position, |index| self.mapped_at(index).is_some());
		let (was, now) = last.and_then(in_both).unwrap_or_default();
		let passed = position.since(was);
		if passed <= NEAR {
			return now;
		}
		let (next_was, next_now) = (0..self.mapped_places().len())
			.filter_map(in_both)
			.filter(|&(there, here)| there > position && here > now)
			.fold((old.buffer.end(), self.buffer.end()), |(was, now), (there, here)| (was.min(there), now.min(here)));
		let further = scale(passed.get(), next_was.since(was).get(), next_now.since(now).get());
		let estimate = now + DocLen::from_raw(further);
		let (start, end) = line_bounds(&self.buffer, line_of(&self.buffer, estimate));
		let next = end + DocLen::ONE;
		let (back, ahead) = (estimate.since(start), next.since(estimate));
		if start <= now {
			now
		} else if next < next_now && ahead < back {
			next
		} else {
			start
		}
	}

	/// The last mapped place at or before `position`. A heading with no place of its own belongs to what follows it.
	fn mapped_place(&self, position: DocPos, usable: impl Fn(usize) -> bool) -> Option<usize> {
		let places = || {
			let places = self.mapped_places().iter().enumerate();
			places.filter_map(|(index, place)| Some((index, (*place)?))).filter(|&(index, _)| usable(index))
		};
		let before = places().filter(|&(_, at)| at <= position).max_by_key(|&(index, at)| (at, Reverse(index)));
		let after_heading = self.headings_at(position).and_then(|(heading, text)| {
			let missing = before.is_none_or(|(_, at)| at < heading);
			places().filter(|&(_, at)| missing && heading <= at && at <= text).min_by_key(|&(index, at)| (at, index))
		});
		after_heading.or(before).map(|(index, _)| index)
	}

	/// For a position on a heading, where that starts and where the text after it and any headings below it does.
	fn headings_at(&self, position: DocPos) -> Option<(DocPos, DocPos)> {
		let line = |index: usize| line_bounds(&self.buffer, index);
		let is_heading = |(start, end): (DocPos, DocPos)| {
			let markers = &self.buffer.markers;
			markers[markers.partition_point(|marker| marker.position < start)..]
				.iter()
				.take_while(|marker| marker.position <= end)
				.any(|marker| is_heading_marker(marker.mtype))
		};
		let first = line_of(&self.buffer, position);
		if !is_heading(line(first)) {
			return None;
		}
		let text = (first + 1..=self.buffer.newline_positions().len())
			.map(line)
			.find(|&(start, end)| !self.buffer.text(start..end).trim().is_empty() && !is_heading((start, end)));
		Some((line(first).0, text.map_or_else(|| self.buffer.end(), |(start, _)| start)))
	}
}

/// Tells one text from another.
pub(crate) fn hash(text: &str) -> String {
	URL_SAFE_NO_PAD.encode(&Sha1::digest(text.as_bytes())[..12])
}

#[cfg(test)]
mod tests {
	use rstest::{fixture, rstest};

	use super::*;
	use crate::{
		parser::epub::fixture::{DUTCH, ENGLISH, GERMAN, files, on, open},
		session::DocumentSession,
		util::test_support::TempDir,
	};

	#[rstest]
	#[case::on(0, [false; 3], true, Some(1))]
	#[case::round_to_the_first(2, [false; 3], true, Some(0))]
	#[case::back(2, [false; 3], false, Some(1))]
	#[case::round_to_the_last(0, [false; 3], false, Some(2))]
	#[case::past_one(0, [false, true, false], true, Some(2))]
	#[case::back_past_one(0, [false, false, true], false, Some(1))]
	#[case::none_left(1, [true, false, true], true, None)]
	fn stepping_goes_round_the_renditions_that_are_not_skipped(
		#[case] current: usize,
		#[case] skipped: [bool; 3],
		#[case] next: bool,
		#[case] expected: Option<usize>,
	) {
		assert_eq!(rendition_beside(current, &skipped, next), expected);
	}

	struct Mill {
		english: DocumentSession,
		dutch: DocumentSession,
		german: DocumentSession,
	}

	fn read(files: &[(&str, String)]) -> Mill {
		let dir = TempDir::new("rendition-places");
		let [english, dutch, german] = [ENGLISH, DUTCH, GERMAN].map(|rendition| open(&dir, files, rendition));
		Mill { english, dutch, german }
	}

	#[fixture]
	fn mill() -> Mill {
		read(&files())
	}

	fn stretch(session: &DocumentSession, words: &str) -> Stretch {
		let start = on(session, words);
		Stretch { start, end: start + DocLen::of(words), origin: None }
	}

	fn carry(from: &DocumentSession, to: &DocumentSession, stretch: Stretch) -> Stretch {
		to.parsed().from_rendition(from.parsed(), vec![stretch]).pop().unwrap()
	}

	#[rstest]
	#[case("turns", "De molen draait.")]
	#[case("The miller", "De molenaar")]
	#[case("falls", "De molenaar")]
	#[case("River", "De rivier")]
	#[case("runs", "De rivier stroomt.")]
	fn a_place_goes_to_what_the_mapping_links(mill: Mill, #[case] from: &str, #[case] to: &str) {
		let carried = carry(&mill.english, &mill.dutch, stretch(&mill.english, from));
		assert_eq!((carried.start, carried.end), (on(&mill.dutch, to), on(&mill.dutch, to)));
	}

	/// The Dutch joins the two verses, so it alone can't tell them apart.
	#[rstest]
	fn a_place_goes_on_to_a_third_rendition_from_where_it_was_chosen(mill: Mill) {
		let dutch = carry(&mill.english, &mill.dutch, stretch(&mill.english, "falls"));
		let german = carry(&mill.dutch, &mill.german, dutch);
		assert_eq!(german.start, on(&mill.german, "Regen fällt."));
		assert_eq!(carry(&mill.german, &mill.english, german), stretch(&mill.english, "falls"));
	}

	#[rstest]
	fn a_heading_that_is_not_mapped_belongs_to_the_text_below_it(mill: Mill) {
		let carried = carry(&mill.english, &mill.german, stretch(&mill.english, "Weather"));
		assert_eq!(carried.start, on(&mill.german, "Regen fällt."));
	}

	#[test]
	fn a_heading_far_above_the_next_place_belongs_to_the_place_before_it() {
		let mut files = files();
		files[5].1 = files[5].1.replace("Weather</h2>", "Weather</h2><p>It changes.</p>");
		let mill = read(&files);
		let carried = carry(&mill.english, &mill.german, stretch(&mill.english, "Weather"));
		assert_eq!(carried.start, on(&mill.german, "Der Müller"));
	}

	#[test]
	fn a_place_the_other_rendition_lacks_goes_to_the_one_before_it() {
		let mut files = files();
		files[1].1 = files[1].1.replace(r#"<li><a href="nl.opf#epubcfi(/6/2!/4/6[v2-3])"/></li>"#, "");
		let mill = read(&files);
		let carried = carry(&mill.english, &mill.dutch, stretch(&mill.english, "falls"));
		assert_eq!(carried.start, on(&mill.dutch, "De molen draait."));
	}

	#[test]
	fn a_place_before_the_first_that_is_mapped_goes_to_the_start() {
		let mut files = files();
		files[1].1 =
			files[1].1.replacen("<ul>", "<ul hidden=\"\"><li/></ul><!--", 1).replacen("</ul>\n<ul>", "-->\n<ul>", 1);
		files[5].1 = files[5].1.replace(r#"<h1 id="title">The Mill</h1>"#, "<p>The Mill</p>");
		let mill = read(&files);
		assert_eq!(carry(&mill.english, &mill.dutch, stretch(&mill.english, "Mill")).start, DocPos::ZERO);
	}

	/// The book with a hundred paragraphs that aren't mapped at the end of `chapters`.
	fn with_hours(chapters: &[usize]) -> Vec<(&'static str, String)> {
		let mut files = files();
		let texts =
			[(5, "At hour N it turned."), (7, "Om uur N draaide hij nog steeds."), (9, "In Stunde N drehte sie.")];
		for (page, text) in texts {
			let hours: Vec<String> = (1..=100).map(|hour| text.replace('N', &hour.to_string())).collect();
			for chapter in chapters {
				let page = &mut files[page + chapter].1;
				*page = page.replace("</body>", &format!("<p>{}</p></body>", hours.join("</p><p>")));
			}
		}
		files
	}

	#[rstest]
	#[case::near(0, "hour 40", "De molenaar")]
	#[case::far(0, "hour 70", "Om uur 70")]
	#[case::far_past_the_last(1, "hour 70", "Om uur 70")]
	fn a_place_far_past_the_last_that_is_mapped_goes_as_far_on_the_way_to_the_next(
		#[case] chapter: usize,
		#[case] from: &str,
		#[case] to: &str,
	) {
		let mill = read(&with_hours(&[chapter]));
		let carried = carry(&mill.english, &mill.dutch, stretch(&mill.english, from));
		assert_eq!((carried.start, carried.end), (on(&mill.dutch, to), on(&mill.dutch, to)));
	}

	/// What is next in the English is a note at the end of the Dutch.
	#[test]
	fn a_far_place_stays_before_the_next_that_is_mapped_in_a_rendition_with_another_order() {
		let mut files = with_hours(&[0, 1]);
		files[1].1 = files[1].1.replace("nl/two.xhtml\" epub", "nl/two.xhtml#note\" epub");
		files[8].1 = files[8].1.replace("</body>", "<p id=\"note\">Een noot.</p></body>");
		let mill = read(&files);
		let carried = carry(&mill.english, &mill.dutch, stretch(&mill.english, "hour 70"));
		assert_eq!(carried.start, on(&mill.dutch, "Om uur 70"));
	}

	#[test]
	fn a_far_place_goes_on_to_the_same_passage_from_a_rendition_that_joins_it_with_another() {
		let mut files = files();
		files[5].1 = files[5].1.replace("Rain falls.", &format!("{}It ends.", "Rain falls. ".repeat(150)));
		let mill = read(&files);
		let dutch = carry(&mill.english, &mill.dutch, stretch(&mill.english, "ends"));
		assert_eq!(dutch.start, on(&mill.dutch, "De molenaar"));
		assert_eq!(carry(&mill.dutch, &mill.german, dutch).start, on(&mill.german, "Regen fällt."));
	}

	#[rstest]
	#[case::in_the_paragraph_that_is_mapped("", "De molen draait")]
	#[case::in_the_last_paragraph_before_the_next("</p><p>Eindelijk draaide hij.", "Eindelijk")]
	fn a_place_at_the_end_of_a_long_text_stays_before_the_next_that_is_mapped(#[case] end: &str, #[case] to: &str) {
		let mut files = files();
		files[5].1 =
			files[5].1.replace("The mill turns.", &format!("{}It turns at last.", "The mill turns. ".repeat(150)));
		files[7].1 = files[7].1.replace("De molen draait.", &format!("{}{end}", "De molen draait. ".repeat(150)));
		let mill = read(&files);
		let carried = carry(&mill.english, &mill.dutch, stretch(&mill.english, "last."));
		assert_eq!(carried.start, on(&mill.dutch, to));
	}

	#[test]
	fn a_place_far_past_the_last_that_is_mapped_goes_on_to_a_third_rendition() {
		let mill = read(&with_hours(&[0]));
		let dutch = carry(&mill.english, &mill.dutch, stretch(&mill.english, "hour 70"));
		let german = carry(&mill.dutch, &mill.german, dutch);
		assert_eq!(german.start, on(&mill.german, "In Stunde 70"));
		assert_eq!(carry(&mill.german, &mill.english, german), stretch(&mill.english, "hour 70"));
	}

	#[test]
	fn without_a_mapping_a_place_goes_to_its_words() {
		let mut files = files();
		files.remove(1);
		let text = "A long enough sentence about the wheel of the mill, which was painted green in spring.";
		for page in [4, 6] {
			files[page].1 = files[page]
				.1
				.replace("<h1 id=\"title\">", &format!("<p>{}</p><h1>", "Preface. ".repeat(page)))
				.replace("</body>", &format!("<p>{text}</p></body>"));
		}
		let mill = read(&files);
		let painted = stretch(&mill.english, "painted");
		let carried = carry(&mill.english, &mill.dutch, painted.clone());
		assert_eq!((carried.start, carried.end), (on(&mill.dutch, "painted"), on(&mill.dutch, " green")));
		assert_eq!(carry(&mill.dutch, &mill.english, carried), painted);
	}

	/// `files` with a mapping that no longer links the titles.
	fn mapped_anew(mut files: Vec<(&'static str, String)>) -> Vec<(&'static str, String)> {
		let first = files[1].1.find("<ul>").unwrap()..files[1].1.find("</ul>").unwrap() + "</ul>".len();
		files[1].1.replace_range(first, "");
		files
	}

	#[test]
	fn a_place_goes_to_its_words_in_a_file_with_another_mapping() {
		let mut files = files();
		for page in [5, 7] {
			let text = "A long enough sentence about the wheel of the mill, which was painted green in spring.";
			files[page].1 = files[page].1.replace("</body>", &format!("<p>{text}</p></body>"));
		}
		let (mill, replaced) = (read(&files), read(&mapped_anew(files)));
		let carried = carry(&mill.english, &replaced.dutch, stretch(&mill.english, "painted"));
		assert_eq!((carried.start, carried.end), (on(&replaced.dutch, "painted"), on(&replaced.dutch, " green")));
	}

	#[rstest]
	fn a_place_chosen_under_another_mapping_goes_on_from_where_it_is(mill: Mill) {
		let dutch = carry(&mill.english, &mill.dutch, stretch(&mill.english, "falls"));
		let replaced = read(&mapped_anew(files()));
		let german = carry(&replaced.dutch, &replaced.german, dutch);
		assert_eq!(german.start, on(&replaced.german, "Der Müller"));
	}

	#[test]
	fn a_rendition_the_mapping_leaves_out_is_left_and_entered_by_its_words() {
		let mut files = files();
		files[1].1 = files[1].1.replace("de.opf", "gone.opf");
		let mill = read(&files);
		let river = stretch(&mill.german, "fließt");
		let english = carry(&mill.german, &mill.english, river.clone());
		assert!(english.start > on(&mill.english, "Weather"), "{english:?}");
		assert_eq!(carry(&mill.english, &mill.german, english), river);
	}

	#[test]
	fn a_place_whose_own_text_has_changed_goes_to_what_the_mapping_links() {
		let mill = read(&files());
		let dutch = carry(&mill.english, &mill.dutch, stretch(&mill.english, "sings"));
		let mut files = files();
		files[5].1 = files[5].1.replace("The mill turns.", "The old mill turns slowly.");
		let changed = read(&files);
		let english = carry(&mill.dutch, &changed.english, dutch);
		let miller = on(&changed.english, "The miller sings.");
		assert_eq!((english.start, english.end), (miller, miller));
	}
}
