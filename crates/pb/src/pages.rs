//! A page is a `PageBreak` marker, the same definition the app uses; `ParserFlags::SUPPORTS_PAGES` is deliberately unset for presentations, so keying off it would make pb disagree with the app.
//! A specification is parsed before the document is read and resolved against its counts after, which is what lets `80-end` work.
use std::ops::{Range, RangeInclusive};

use anyhow::{Result, bail};
use paperback_core::document::{DocLen, DocPos, Document, MarkerType};

#[derive(Debug, Clone)]
pub enum Selection {
	Pages(RangeList),
	Lines(RangeList),
	Percent(PercentSelection),
}

impl Selection {
	pub fn from_flags(pages: Option<&str>, lines: Option<&str>, percent: Option<&str>) -> Result<Option<Self>> {
		if let Some(spec) = pages {
			return RangeList::parse(spec, "--pages", "page", "pages").map(|selection| Some(Self::Pages(selection)));
		}
		if let Some(spec) = lines {
			return RangeList::parse(spec, "--lines", "line", "lines").map(|selection| Some(Self::Lines(selection)));
		}
		if let Some(spec) = percent {
			return PercentSelection::parse(spec).map(|selection| Some(Self::Percent(selection)));
		}
		Ok(None)
	}

	#[must_use]
	pub fn suffix(&self) -> String {
		match self {
			Self::Pages(list) => format!("p{}", list.label()),
			Self::Lines(list) => format!("l{}", list.label()),
			Self::Percent(list) => format!("pct{}", list.label()),
		}
	}

	pub fn apply(&self, doc: &Document) -> Result<Document> {
		let (ranges, empty_message) = match self {
			Self::Pages(list) => (page_ranges(list, doc)?, "no text on the pages asked for"),
			Self::Lines(list) => (line_ranges(list, doc)?, "no text on the lines asked for"),
			Self::Percent(list) => (percent_ranges(list, doc)?, "no text in the percentages asked for"),
		};
		doc.extract_ranges(&ranges).ok_or_else(|| anyhow::anyhow!(empty_message))
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoundRange {
	Fixed(usize, usize),
	ToEnd(usize),
}

impl BoundRange {
	const fn start(&self) -> usize {
		match *self {
			Self::Fixed(start, _) | Self::ToEnd(start) => start,
		}
	}

	const fn end(&self) -> Option<usize> {
		match *self {
			Self::Fixed(_, end) => Some(end),
			Self::ToEnd(_) => None,
		}
	}

	fn last(&self, limit: usize) -> usize {
		self.end().unwrap_or(limit)
	}

	/// `book.p7.md` reads as the page asked for, where `book.p7-7.md` reads as a range typed the long way.
	fn label(&self) -> String {
		match *self {
			Self::Fixed(start, end) if start == end => start.to_string(),
			Self::Fixed(start, end) => format!("{start}-{end}"),
			Self::ToEnd(start) => format!("{start}-end"),
		}
	}

	/// For `8-700` against 417 pages this is 700, not 8, which is there.
	const fn past(&self, limit: usize) -> usize {
		match self.end() {
			Some(end) if end > limit => end,
			_ => self.start(),
		}
	}

	/// A range running past the end is refused, not shortened: `5-10` on five pages is a mistyped end, and five pages back would hide that.
	fn resolve(&self, limit: usize) -> Option<RangeInclusive<usize>> {
		if self.start() > limit || self.last(limit) > limit {
			return None;
		}
		Some(self.start()..=self.last(limit))
	}
}

/// Held as ranges rather than numbers, because `end` can't become a number until the document is parsed.
#[derive(Debug, Clone)]
pub struct RangeList(Vec<BoundRange>);

impl RangeList {
	/// Semicolons work as commas, for a shell that makes commas awkward to type.
	pub fn parse(spec: &str, flag: &str, singular: &str, plural: &str) -> Result<Self> {
		let mut ranges = Vec::new();
		for element in spec.split([',', ';']) {
			let element = element.trim();
			if element.is_empty() {
				bail!("no {singular} given for the empty part of {flag} \"{spec}\"");
			}
			ranges.push(parse_range(element, spec, flag, singular, plural)?);
		}
		Ok(Self(merge(ranges, 1)))
	}

	fn indices(&self, count: usize, singular: &str) -> Result<Vec<usize>> {
		let mut selected: Vec<usize> = self
			.0
			.iter()
			.map(|range| {
				range.resolve(count).ok_or_else(|| {
					anyhow::anyhow!("{singular} {} is past the last {singular} of {count}", range.past(count))
				})
			})
			.collect::<Result<Vec<_>>>()?
			.into_iter()
			.flatten()
			.collect();
		selected.sort_unstable();
		selected.dedup();
		Ok(selected.into_iter().map(|item| item - 1).collect())
	}

	/// Joined with `_` so `1-5;20` isn't `p1-5-20`, which reads as 1 to 520; built from the merged ranges so `5-10,7-12` and `5-12` name the same file.
	#[must_use]
	pub fn label(&self) -> String {
		self.0.iter().map(BoundRange::label).collect::<Vec<_>>().join("_")
	}
}

#[derive(Debug, Clone)]
pub struct PercentSelection(Vec<BoundRange>);

impl PercentSelection {
	pub fn parse(spec: &str) -> Result<Self> {
		let mut ranges = Vec::new();
		for element in spec.split([',', ';']) {
			let element = element.trim();
			if element.is_empty() {
				bail!("no percentage given for the empty part of --percent \"{spec}\"");
			}
			ranges.push(parse_percent_range(element, spec)?);
		}
		Ok(Self(merge(ranges, 0)))
	}

	#[must_use]
	pub fn label(&self) -> String {
		self.0.iter().map(BoundRange::label).collect::<Vec<_>>().join("_")
	}
}

fn parse_range(element: &str, spec: &str, flag: &str, singular: &str, plural: &str) -> Result<BoundRange> {
	let unreadable =
		|| anyhow::anyhow!("cannot read \"{element}\" in {flag} \"{spec}\" as a {singular} number or a range of them");
	let zero = || anyhow::anyhow!("{singular} 0 in {flag} \"{spec}\" does not exist; {plural} are numbered from 1");
	let Some((start, end)) = element.split_once('-') else {
		// `+5` and `05` parse but aren't what anyone meant, so the round-trip check rejects them.
		let value = parse_number(element).ok_or_else(unreadable)?;
		if value == 0 {
			return Err(zero());
		}
		return Ok(BoundRange::Fixed(value, value));
	};
	let (start, end) = (start.trim(), end.trim());
	let start = parse_number(start).ok_or_else(unreadable)?;
	if start == 0 {
		return Err(zero());
	}
	// A capitalised format name elsewhere on the command line makes `End` a likely typing.
	if end.eq_ignore_ascii_case("end") {
		return Ok(BoundRange::ToEnd(start));
	}
	let end = parse_number(end).ok_or_else(unreadable)?;
	if end == 0 {
		return Err(zero());
	}
	if end < start {
		bail!("{flag} \"{spec}\" starts at {singular} {start} but ends at {singular} {end}, which is before it");
	}
	Ok(BoundRange::Fixed(start, end))
}

fn parse_percent_range(element: &str, spec: &str) -> Result<BoundRange> {
	let Some((start, end)) = element.split_once('-') else {
		bail!("use a range such as 25-50 in --percent \"{spec}\"");
	};
	let (start, end) = (start.trim(), end.trim());
	let unreadable = || anyhow::anyhow!("cannot read \"{element}\" in --percent \"{spec}\" as a percentage range");
	let start = parse_percent(start).ok_or_else(unreadable)?;
	if start > 100 {
		bail!("percentage {start} in --percent \"{spec}\" is past 100%");
	}
	if end.eq_ignore_ascii_case("end") {
		return Ok(BoundRange::ToEnd(start));
	}
	let end = parse_percent(end).ok_or_else(unreadable)?;
	if end > 100 {
		bail!("percentage {end} in --percent \"{spec}\" is past 100%");
	}
	if end < start {
		bail!("--percent \"{spec}\" starts at {start}% but ends at {end}%, which is before it");
	}
	Ok(BoundRange::Fixed(start, end))
}

fn parse_percent(text: &str) -> Option<usize> {
	parse_number(text.strip_suffix('%').unwrap_or(text).trim())
}

fn parse_number(text: &str) -> Option<usize> {
	let value = text.parse::<usize>().ok()?;
	(text == value.to_string()).then_some(value)
}

fn merge(ranges: Vec<BoundRange>, gap: usize) -> Vec<BoundRange> {
	let mut sorted = ranges;
	// Which of a `ToEnd` and a `Fixed` at the same start sorts first doesn't matter: the merge keeps the `ToEnd` either way.
	sorted.sort_unstable_by_key(|range| (range.start(), range.end().is_some()));
	let mut merged: Vec<BoundRange> = Vec::new();
	for range in sorted {
		// Saturating, since a reader may write the largest page number there is.
		let merged_into_previous = merged
			.last()
			.is_some_and(|previous| previous.end().is_none_or(|end| range.start() <= end.saturating_add(gap)));
		if !merged_into_previous {
			merged.push(range);
			continue;
		}
		let previous = merged.pop().expect("checked as present just above");
		merged.push(match (previous, range) {
			(BoundRange::ToEnd(_), _) | (_, BoundRange::ToEnd(_)) => BoundRange::ToEnd(previous.start()),
			(BoundRange::Fixed(start, previous_end), BoundRange::Fixed(_, end)) => {
				BoundRange::Fixed(start, previous_end.max(end))
			}
		});
	}
	merged
}

/// Sorted, since a parser may add its markers in any order and page 5 must be the fifth page, not the fifth marker added.
fn page_breaks(doc: &Document) -> Vec<DocPos> {
	let mut positions: Vec<DocPos> = doc
		.buffer
		.markers
		.iter()
		.filter(|marker| marker.mtype == MarkerType::PageBreak)
		.map(|marker| marker.position)
		.collect();
	positions.sort_unstable();
	positions
}

fn page_ranges(selection: &RangeList, doc: &Document) -> Result<Vec<Range<DocPos>>> {
	let breaks = page_breaks(doc);
	if breaks.is_empty() {
		bail!("{}", no_pages_message(doc));
	}
	for range in &selection.0 {
		if range.resolve(breaks.len()).is_none() {
			bail!(
				"page {} is past the last page; {} has {} {}",
				range.past(breaks.len()),
				describe(doc),
				breaks.len(),
				plural(breaks.len(), "page", "pages")
			);
		}
	}
	let selected = selection.indices(breaks.len(), "page")?;
	let total = doc.buffer.end();
	Ok(selected
		.into_iter()
		.map(|page| {
			let start = breaks[page];
			let end = breaks.get(page + 1).copied().unwrap_or(total);
			start..end
		})
		.collect())
}

fn line_ranges(selection: &RangeList, doc: &Document) -> Result<Vec<Range<DocPos>>> {
	let line_count = doc.stats().line_count;
	if line_count == 0 {
		bail!("{} has no lines to select from", describe(doc));
	}
	for range in &selection.0 {
		if range.resolve(line_count).is_none() {
			bail!(
				"line {} is past the last line; {} has {} {}",
				range.past(line_count),
				describe(doc),
				line_count,
				plural(line_count, "line", "lines")
			);
		}
	}
	let selected = selection.indices(line_count, "line")?;
	let newlines = doc.buffer.newline_positions();
	let total = doc.buffer.end();
	Ok(selected
		.into_iter()
		.map(|line| {
			let start = if line == 0 { DocPos::ZERO } else { newlines[line - 1] + DocLen::ONE };
			let end = newlines.get(line).map_or(total, |&pos| pos + DocLen::ONE);
			start..end
		})
		.collect())
}

fn percent_ranges(selection: &PercentSelection, doc: &Document) -> Result<Vec<Range<DocPos>>> {
	let total = doc.buffer.end();
	if total == DocPos::ZERO {
		bail!("{} has no text to select from", describe(doc));
	}
	Ok(selection
		.0
		.iter()
		.map(|range| {
			let start = percent_pos(range.start(), total);
			let end = percent_pos(range.last(100), total);
			start..end
		})
		.collect())
}

fn percent_pos(percent: usize, total: DocPos) -> DocPos {
	let raw = usize::try_from((percent as u128 * total.get() as u128).div_ceil(100)).unwrap_or_else(|_| total.get());
	DocPos::from_raw(raw).min(total)
}

const fn plural<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
	if count == 1 { singular } else { plural }
}

/// This module never sees the file path.
fn describe(doc: &Document) -> String {
	if doc.title.is_empty() { "this document".to_string() } else { format!("\"{}\"", doc.title) }
}

/// Usually an EPUB without a publisher page-list, which the reader can't see from outside, so it says the file was read fine.
fn no_pages_message(doc: &Document) -> String {
	let mut message = format!("{} has no pages to select from", describe(doc));
	if !doc.toc_items.is_empty() {
		message.push_str("; it has a table of contents, but no page numbers");
	}
	message
}

#[cfg(test)]
mod tests {
	use paperback_core::{
		document::{DocumentBuffer, DocumentHandle, Marker, TocItem},
		export::{self, ExportFormat},
	};

	use super::*;

	/// Enough that no range in these tests runs off the end by accident.
	const PAGES: usize = 200;

	const LAST_PAGE: usize = usize::MAX;

	fn parse_pages(spec: &str) -> Result<RangeList> {
		RangeList::parse(spec, "--pages", "page", "pages")
	}

	fn pages(spec: &str) -> Vec<usize> {
		parse_pages(spec).expect("a valid --pages value").indices(PAGES, "page").expect("the range fits the document")
	}

	fn message(spec: &str) -> String {
		parse_pages(spec).expect_err("the specification cannot be read").to_string()
	}

	fn apply_pages(spec: &str, doc: &Document) -> Result<Document> {
		Selection::Pages(parse_pages(spec).expect("valid")).apply(doc)
	}

	#[test]
	fn a_single_page_selects_that_page() {
		assert_eq!(pages("5"), vec![4]);
		assert_eq!(pages("1"), vec![0]);
	}

	#[test]
	fn a_range_selects_inclusive_of_both_ends() {
		assert_eq!(pages("5-10"), (4..10).collect::<Vec<_>>());
	}

	#[test]
	fn several_ranges_are_all_selected() {
		assert_eq!(pages("5-7,55,92-94"), vec![4, 5, 6, 54, 91, 92, 93]);
	}

	#[test]
	fn spaces_around_the_parts_are_forgiven() {
		assert_eq!(pages(" 5 - 10 , 55 "), vec![4, 5, 6, 7, 8, 9, 54]);
	}

	#[test]
	fn a_semicolon_separates_parts_as_well_as_a_comma() {
		assert_eq!(pages("5;18-22;38"), vec![4, 17, 18, 19, 20, 21, 37]);
		assert_eq!(pages("5-10;55"), vec![4, 5, 6, 7, 8, 9, 54]);
		assert_eq!(pages("5,10;55"), vec![4, 9, 54]);
	}

	#[test]
	fn a_semicolon_is_not_a_way_to_sneak_past_a_rejection() {
		assert!(message("5-10;22-18").contains("starts at page 22"), "{}", message("5-10;22-18"));
		assert!(message("5-10;").contains("5-10;"), "{}", message("5-10;"));
		assert!(message("5;;10").contains("5;;10"), "{}", message("5;;10"));
	}

	#[test]
	fn ranges_are_ordered_by_page_however_they_were_typed() {
		assert_eq!(pages("92-94,5-7,55"), vec![4, 5, 6, 54, 91, 92, 93]);
	}

	#[test]
	fn the_largest_page_number_does_not_wrap_around_when_ranges_are_merged() {
		let selection = parse_pages(&format!("1-{LAST_PAGE},2")).expect("a valid --pages value");
		assert_eq!(selection.0, vec![BoundRange::Fixed(1, LAST_PAGE)]);
	}

	#[test]
	fn overlapping_ranges_are_merged_rather_than_repeated() {
		assert_eq!(pages("5-10,8-12"), (4..12).collect::<Vec<_>>());
	}

	#[test]
	fn touching_ranges_are_merged_too() {
		assert_eq!(pages("5-10,11-12"), (4..12).collect::<Vec<_>>());
	}

	#[test]
	fn a_repeated_page_is_selected_once() {
		assert_eq!(pages("7,7,7"), vec![6]);
	}

	#[test]
	fn a_range_to_end_runs_through_to_the_last_page() {
		assert_eq!(pages("80-end"), (79..PAGES).collect::<Vec<_>>());
	}

	#[test]
	fn a_fixed_range_and_one_to_end_merge_into_the_longer() {
		assert_eq!(pages("9-10,8-end"), (7..PAGES).collect::<Vec<_>>());
		assert_eq!(pages("8-end,9-10"), (7..PAGES).collect::<Vec<_>>());
	}

	#[test]
	fn end_is_read_in_any_case() {
		assert!(parse_pages("80-END").is_ok());
		assert!(parse_pages("80-End").is_ok());
	}

	#[test]
	fn a_reversed_range_says_which_way_round_it_is() {
		let message = message("10-5");
		assert!(message.contains("starts at page 10"), "{message}");
		assert!(message.contains("ends at page 5"), "{message}");
	}

	#[test]
	fn page_zero_is_refused_rather_than_resolved_to_nothing() {
		assert!(message("0").contains("numbered from 1"), "{}", message("0"));
		assert!(message("0-5").contains("numbered from 1"), "{}", message("0-5"));
		assert!(message("5-0").contains("numbered from 1"), "{}", message("5-0"));
	}

	#[test]
	fn an_empty_element_names_the_specification_it_came_from() {
		assert!(message("5-10,,55").contains("5-10,,55"), "{}", message("5-10,,55"));
	}

	#[test]
	fn text_that_is_not_a_range_is_refused() {
		for spec in ["five", "5-x", "5-", "-10", "5..10", "5 10", "+5", "007"] {
			assert!(parse_pages(spec).is_err(), "{spec} was accepted");
		}
	}

	#[test]
	fn a_rejection_quotes_the_part_that_was_wrong() {
		assert!(message("5-10,banana").contains("banana"), "{}", message("5-10,banana"));
	}

	/// The shape every paginated parser produces: a labelled break at the head of each page.
	fn document_of_pages(page_count: usize, label: &str) -> Document {
		let mut buffer = DocumentBuffer::new();
		for page in 0..page_count {
			let position = buffer.end();
			buffer.add_marker(Marker::new(MarkerType::PageBreak, position).with_text(format!("{label} {}", page + 1)));
			buffer.append(&format!("page{} text\n", page + 1));
		}
		let mut doc = Document::new().with_title("Test".to_string());
		doc.set_buffer(buffer);
		doc
	}

	fn extract_document(spec: &str, doc: &Document) -> Document {
		apply_pages(spec, doc).expect("the selection can be satisfied")
	}

	fn extract(spec: &str, doc: &Document) -> String {
		extract_document(spec, doc).buffer.content
	}

	#[test]
	fn a_single_page_comes_back_on_its_own() {
		let doc = document_of_pages(5, "Page");
		assert_eq!(extract("3", &doc), "page3 text\n");
	}

	#[test]
	fn a_range_of_pages_comes_back_in_order() {
		let doc = document_of_pages(5, "Page");
		assert_eq!(extract("2-4", &doc), "page2 text\npage3 text\npage4 text\n");
	}

	#[test]
	fn pages_that_are_not_adjacent_are_separated() {
		let doc = document_of_pages(6, "Page");
		assert_eq!(extract("1,4", &doc), "page1 text\n\npage4 text\n");
	}

	#[test]
	fn a_range_reaching_the_last_page_includes_it() {
		let doc = document_of_pages(4, "Page");
		assert_eq!(extract("3-end", &doc), "page3 text\npage4 text\n");
	}

	#[test]
	fn the_final_page_is_reachable_by_number() {
		let doc = document_of_pages(4, "Page");
		assert_eq!(extract("4", &doc), "page4 text\n");
	}

	/// The app pages presentations by slide, and pb has to agree with it.
	#[test]
	fn slides_are_pages_too() {
		let doc = document_of_pages(3, "Slide");
		assert_eq!(extract("2", &doc), "page2 text\n");
	}

	#[test]
	fn a_range_past_the_end_says_how_many_pages_there_are() {
		let doc = document_of_pages(4, "Page");
		let message = apply_pages("9-end", &doc).expect_err("page 9 does not exist").to_string();
		assert!(message.contains('9'), "{message}");
		assert!(message.contains("4 pages"), "{message}");
	}

	/// Indexing page 10 of a five-page document once panicked.
	#[test]
	fn a_range_running_off_the_end_is_refused_rather_than_truncated() {
		let doc = document_of_pages(5, "Page");
		for spec in ["5-10", "4-10", "3-99"] {
			let message = apply_pages(spec, &doc).expect_err("the range runs off the end").to_string();
			assert!(message.contains("5 pages"), "{spec}: {message}");
		}
	}

	/// `8-700` on 417 pages was once refused as "page 8 is past the last page".
	#[test]
	fn the_error_names_the_page_that_is_missing_rather_than_the_one_that_is_not() {
		let doc = document_of_pages(417, "Page");
		let message = apply_pages("8-700", &doc).expect_err("page 700 does not exist").to_string();
		assert!(message.contains("700"), "{message}");
		assert!(!message.contains("page 8 is past"), "{message}");
		assert!(message.contains("417 pages"), "{message}");
		let message = apply_pages("900-end", &doc).expect_err("page 900 does not exist").to_string();
		assert!(message.contains("900"), "{message}");
	}

	#[test]
	fn a_range_ending_exactly_on_the_last_page_is_fine() {
		let doc = document_of_pages(5, "Page");
		assert_eq!(extract("3-5", &doc), "page3 text\npage4 text\npage5 text\n");
	}

	#[test]
	fn a_document_with_no_pages_says_so() {
		let mut doc = Document::new().with_title("A Book".to_string());
		doc.set_buffer(DocumentBuffer::with_content("chapter one\nchapter two\n".to_string()));
		doc.toc_items = vec![TocItem::new("One".to_string(), String::new(), DocPos::ZERO)];
		let message = apply_pages("1-2", &doc).expect_err("there are no pages").to_string();
		assert!(message.contains("no pages"), "{message}");
		assert!(message.contains("table of contents"), "{message}");
	}

	#[test]
	fn the_extract_reports_the_counts_of_the_extract() {
		let doc = document_of_pages(6, "Page");
		let out = extract_document("2-3", &doc);
		assert_eq!(out.buffer.content, "page2 text\npage3 text\n");
		assert_eq!(out.stats().line_count, 2, "the extract counted lines from the whole document");
	}

	/// An emoji is one char but four bytes, so treating positions as bytes only works for ASCII.
	#[test]
	fn an_emoji_on_a_page_does_not_shift_the_pages_after_it() {
		let mut buffer = DocumentBuffer::new();
		for page in 1..=3 {
			let position = buffer.end();
			buffer.add_marker(Marker::new(MarkerType::PageBreak, position).with_text(format!("Page {page}")));
			buffer.append(&format!("\u{1F600} page{page} text\n"));
		}
		let mut doc = Document::new().with_title("Test".to_string());
		doc.set_buffer(buffer);
		let out = extract_document("2-3", &doc);
		assert_eq!(out.buffer.content, "\u{1F600} page2 text\n\u{1F600} page3 text\n");
		let heads: Vec<DocPos> = out
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::PageBreak)
			.map(|marker| marker.position)
			.collect();
		assert_eq!(heads, vec![DocPos::ZERO, DocLen::of("\u{1F600} page2 text\n").as_pos()]);
	}

	#[test]
	fn a_marker_starting_on_a_discarded_page_covers_only_the_kept_text() {
		let mut buffer = DocumentBuffer::new();
		buffer.add_marker(Marker::new(MarkerType::PageBreak, DocPos::ZERO).with_text("Page 1".to_string()));
		buffer.append("bold across\n");
		let cut = buffer.end();
		buffer.add_marker(Marker::new(MarkerType::PageBreak, cut).with_text("Page 2".to_string()));
		buffer.append("the rest\n");
		buffer.add_marker(Marker {
			mtype: MarkerType::Bold,
			position: DocPos::ZERO,
			length: cut.from_start() + DocLen::from_raw(4),
			..Marker::new(MarkerType::Bold, DocPos::ZERO)
		});
		let mut doc = Document::new().with_title("Test".to_string());
		doc.set_buffer(buffer);
		let out = extract_document("2", &doc);
		assert_eq!(out.buffer.content, "the rest\n");
		let bold: Vec<(DocPos, DocLen)> = out
			.buffer
			.markers
			.iter()
			.filter(|marker| marker.mtype == MarkerType::Bold)
			.map(|marker| (marker.position, marker.length))
			.collect();
		assert_eq!(bold, [(DocPos::ZERO, DocLen::from_raw(4))]);
	}

	/// A table marker past the end of the extract made the HTML renderer skip every remaining character.
	#[test]
	fn a_table_from_a_discarded_page_does_not_blank_the_extract() {
		let mut buffer = DocumentBuffer::new();
		buffer.add_marker(Marker::new(MarkerType::PageBreak, DocPos::ZERO).with_text("Page 1".to_string()));
		buffer.append("a\tb\nc\td\n");
		let table_length = DocLen::of("a\tb\nc\td\n");
		buffer.add_marker(
			Marker::new(MarkerType::Table, DocPos::ZERO)
				.with_reference("a\tb\nc\td".to_string())
				.with_length(table_length),
		);
		let cut = buffer.end();
		buffer.add_marker(Marker::new(MarkerType::PageBreak, cut).with_text("Page 2".to_string()));
		buffer.append("kept text\n");
		let mut doc = Document::new().with_title("Test".to_string());
		doc.set_buffer(buffer);
		let out = extract_document("2", &doc);
		assert_eq!(out.buffer.content, "kept text\n");
		let html = export::render(&DocumentHandle::new(out), ExportFormat::Html).into_owned();
		assert!(html.contains("kept text"), "the extract lost its text: {html}");
	}

	#[test]
	fn no_position_in_the_extract_points_outside_it() {
		let doc = document_of_pages(5, "Page");
		for spec in ["1", "2-3", "1,3,5", "4-end", "1-end"] {
			let out = extract_document(spec, &doc);
			let total = out.buffer.end();
			for marker in &out.buffer.markers {
				assert!(marker.position <= total, "{spec}: {marker:?} starts past the end of {total}");
				assert!(marker.position + marker.length <= total, "{spec}: {marker:?} runs past the end of {total}");
			}
			for item in &out.toc_items {
				assert!(item.offset <= total, "{spec}: {item:?} points past the end of {total}");
			}
		}
	}

	#[test]
	fn every_page_is_the_whole_document() {
		let doc = document_of_pages(3, "Page");
		assert_eq!(extract("1-end", &doc), doc.buffer.content);
	}

	#[test]
	fn a_document_with_one_page_can_still_be_taken_whole() {
		let doc = document_of_pages(1, "Page");
		assert_eq!(extract("1", &doc), "page1 text\n");
		assert_eq!(extract("1-end", &doc), "page1 text\n");
	}

	#[test]
	fn lines_select_single_ranges_and_gaps() {
		let mut doc = Document::new().with_title("Lines".to_string());
		doc.set_buffer(DocumentBuffer::with_content("one\ntwo\nthree\nfour\n".to_string()));
		let select = |spec: &str| Selection::from_flags(None, Some(spec), None).unwrap().unwrap().apply(&doc).unwrap();
		assert_eq!(select("2").buffer.content, "two\n");
		assert_eq!(select("2-3").buffer.content, "two\nthree\n");
		assert_eq!(select("1,4").buffer.content, "one\n\nfour\n");
		assert_eq!(select("3-end").buffer.content, "three\nfour\n");
		assert!(Selection::from_flags(None, Some("5"), None).unwrap().unwrap().apply(&doc).is_err());
	}

	#[test]
	fn percent_selects_and_partitions_cleanly() {
		let mut doc = Document::new().with_title("Pct".to_string());
		doc.set_buffer(DocumentBuffer::with_content("0123456789".to_string()));
		let select = |spec: &str| Selection::from_flags(None, None, Some(spec)).unwrap().unwrap().apply(&doc).unwrap();
		assert_eq!(select("0-50").buffer.content, "01234");
		assert_eq!(select("50-end").buffer.content, "56789");
		assert_eq!(select("0%-20%,80%-100%").buffer.content, "01\n89");
		assert!(Selection::from_flags(None, None, Some("50")).is_err());
		assert!(Selection::from_flags(None, None, Some("50-101")).is_err());
		assert!(Selection::from_flags(None, None, Some("80-20")).is_err());
		assert!(Selection::from_flags(None, None, Some("50-50")).unwrap().unwrap().apply(&doc).is_err());
	}
}
