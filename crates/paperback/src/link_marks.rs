//! Which of the loaded links are marked in the reading control: those around the caret.
use std::{mem, ops::Range};

use paperback_core::document::DocPos;

/// How many lines before and after the caret's own have all their links marked. NVDA's Say All reads ten ahead.
const LINES_BEHIND: usize = 1;
const LINES_AHEAD: usize = 15;
/// How many links before and after the caret are marked at least.
const LEAST_BEHIND: usize = 10;
const LEAST_AHEAD: usize = 150;
/// How many of the links in those lines are marked at most, on each side of the caret. With no more than this loaded, all are.
const MOST: usize = 300;
/// How many more are marked on each side whenever the marks move.
const SPARE: usize = 30;

/// The text from the first marked link to the last.
#[derive(Debug, Default)]
pub struct LinkMarks(Range<DocPos>);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MarkChange {
	pub clear: Vec<Range<DocPos>>,
	pub mark: Vec<Range<DocPos>>,
}

impl LinkMarks {
	/// What to change when the caret is at `caret`, if anything. `links` are the loaded links, in order and apart from each other, and `newlines` the ends of the document's lines.
	pub fn follow(&mut self, caret: DocPos, links: &[Range<DocPos>], newlines: &[DocPos]) -> Option<MarkChange> {
		let old = self.0.clone();
		let is_marked = |link: &Range<DocPos>| old.start <= link.start && link.end <= old.end;
		let needed = around(caret, links, newlines);
		if links[needed.clone()].iter().all(is_marked) {
			return None;
		}
		let near = &links[needed.start.saturating_sub(SPARE)..(needed.end + SPARE).min(links.len())];
		self.0 = near.first()?.start..near.last()?.end;
		let clear = [old.start..old.end.min(self.0.start), old.start.max(self.0.end)..old.end];
		Some(MarkChange {
			clear: clear.into_iter().filter(|text| !text.is_empty()).collect(),
			mark: near.iter().filter(|link| !is_marked(link)).cloned().collect(),
		})
	}

	/// Forgets all marks, and gives the text they were in.
	pub fn take(&mut self) -> Range<DocPos> {
		mem::take(&mut self.0)
	}
}

/// Which of `links` have to be marked with the caret at `caret`.
fn around(caret: DocPos, links: &[Range<DocPos>], newlines: &[DocPos]) -> Range<usize> {
	if links.len() <= MOST {
		return 0..links.len();
	}
	let next = links.partition_point(|link| link.end <= caret);
	let line = newlines.partition_point(|&newline| newline < caret);
	let before =
		line.checked_sub(LINES_BEHIND + 1).map_or(0, |line| links.partition_point(|link| link.end <= newlines[line]));
	let after =
		newlines.get(line + LINES_AHEAD).map_or(links.len(), |&end| links.partition_point(|link| link.start < end));
	let start = before.clamp(next.saturating_sub(MOST), next.saturating_sub(LEAST_BEHIND));
	start..after.clamp(next + LEAST_AHEAD, next + MOST).min(links.len())
}

#[cfg(test)]
mod tests {
	use std::collections::BTreeSet;

	use super::*;

	/// How many are marked on each side after a jump, with few links in a line.
	const BEHIND: usize = LEAST_BEHIND + SPARE;
	const AHEAD: usize = LEAST_AHEAD + SPARE;

	/// Links of 4 positions, 10 apart.
	fn links(count: usize) -> Vec<Range<DocPos>> {
		(0..count).map(link).collect()
	}

	fn link(n: usize) -> Range<DocPos> {
		DocPos::from_raw(n * 10)..DocPos::from_raw(n * 10 + 4)
	}

	/// The first link that isn't before `position`.
	fn next_link(position: usize) -> usize {
		(position + 6) / 10
	}

	/// The reading control's marks, by the number of the link.
	struct Control {
		marks: LinkMarks,
		marked: BTreeSet<usize>,
		links_per_line: usize,
		changes: usize,
	}

	impl Default for Control {
		fn default() -> Self {
			Self::with_links_per_line(1)
		}
	}

	impl Control {
		fn with_links_per_line(links_per_line: usize) -> Self {
			Self { marks: LinkMarks::default(), marked: BTreeSet::new(), links_per_line, changes: 0 }
		}

		fn newlines(&self, count: usize) -> Vec<DocPos> {
			(1..=count / self.links_per_line)
				.map(|line| DocPos::from_raw(line * self.links_per_line * 10 - 1))
				.collect()
		}

		fn caret_at(&mut self, position: usize, count: usize) {
			self.caret_in(position, &links(count), &self.newlines(count));
		}

		fn caret_in(&mut self, position: usize, links: &[Range<DocPos>], newlines: &[DocPos]) {
			let Some(change) = self.marks.follow(DocPos::from_raw(position), links, newlines) else { return };
			self.changes += 1;
			for cleared in &change.clear {
				self.marked.retain(|&n| link(n).end <= cleared.start || link(n).start >= cleared.end);
			}
			for mark in &change.mark {
				assert!(self.marked.insert(mark.start.get() / 10), "{mark:?} was already marked");
			}
		}

		fn marked(&self) -> (usize, usize) {
			let (first, last) = (*self.marked.first().unwrap(), *self.marked.last().unwrap());
			assert_eq!(self.marked.len(), last - first + 1, "the marked links are next to each other");
			(first, last)
		}

		/// Moves the caret one position at a time to the end and back. `needed` gives the first and last link that have to be marked at a position.
		fn read_through(&mut self, count: usize, needed: impl Fn(usize) -> (usize, usize)) {
			let (links, newlines) = (links(count), self.newlines(count));
			for position in (0..count * 10).chain((0..count * 10).rev()) {
				self.caret_in(position, &links, &newlines);
				let ((first, last), (from, to)) = (self.marked(), needed(position));
				assert!(
					first <= from && last >= to.min(count - 1),
					"{first}..={last} at {position}, needed {from}..={to}"
				);
				assert!(self.marked.len() <= 2 * (MOST + SPARE));
			}
			assert!(self.changes <= 2 * (count / SPARE + 1), "{} changes", self.changes);
		}
	}

	#[test]
	fn all_links_of_a_document_with_few_are_marked_once() {
		let mut control = Control::default();
		for position in [0, 1500, 2999, 0] {
			control.caret_at(position, MOST);
			assert_eq!(control.marked(), (0, MOST - 1));
		}
		assert_eq!(control.changes, 1);
	}

	#[test]
	fn a_document_that_grows_past_a_few_links_keeps_only_those_around_the_caret_marked() {
		let mut control = Control::default();
		control.caret_at(0, MOST);
		control.caret_at(0, 5000);
		assert_eq!(control.marked(), (0, MOST - 1));
		control.caret_at(2000, 5000);
		assert_eq!(control.marked(), (200 - BEHIND, 200 + AHEAD - 1));
	}

	#[test]
	fn a_document_without_links_changes_nothing() {
		let mut control = Control::default();
		control.caret_at(0, 0);
		control.caret_at(100, 0);
		assert_eq!(control.changes, 0);
	}

	#[test]
	fn a_jump_marks_the_links_around_it_and_clears_the_rest() {
		let mut control = Control::default();
		control.caret_at(0, 5000);
		assert_eq!(control.marked(), (0, AHEAD - 1));
		control.caret_at(20_000, 5000);
		assert_eq!(control.marked(), (2000 - BEHIND, 2000 + AHEAD - 1));
		control.caret_at(49_999, 5000);
		assert_eq!(control.marked(), (5000 - BEHIND, 4999));
	}

	#[test]
	fn the_link_the_caret_is_in_counts_as_ahead() {
		let mut control = Control::default();
		control.caret_at(20_003, 5000);
		assert_eq!(control.marked(), (2000 - BEHIND, 2000 + AHEAD - 1));
		let mut control = Control::default();
		control.caret_at(20_004, 5000);
		assert_eq!(control.marked(), (2001 - BEHIND, 2001 + AHEAD - 1));
	}

	#[test]
	fn reading_on_keeps_enough_links_marked_both_ways_in_few_changes() {
		Control::default().read_through(2000, |position| {
			let next = next_link(position);
			(next.saturating_sub(LEAST_BEHIND), next + LEAST_AHEAD - 1)
		});
	}

	#[test]
	fn the_lines_around_the_caret_have_all_their_links_marked() {
		let per_line = 15;
		Control::with_links_per_line(per_line).read_through(4000, |position| {
			let line = position / (per_line * 10);
			(line.saturating_sub(LINES_BEHIND) * per_line, (line + 1 + LINES_AHEAD) * per_line - 1)
		});
	}

	#[test]
	fn a_line_with_too_many_links_has_the_nearest_ones_marked() {
		Control::with_links_per_line(4000).read_through(4000, |position| {
			let next = next_link(position);
			(next.saturating_sub(MOST), next + MOST - 1)
		});
	}

	#[test]
	fn links_added_after_the_last_marked_one_are_marked() {
		let mut control = Control::default();
		control.caret_at(0, 50);
		assert_eq!(control.marked(), (0, 49));
		control.caret_at(0, 5000);
		assert_eq!(control.marked(), (0, AHEAD - 1));
	}

	#[test]
	fn a_link_that_was_cut_off_is_marked_again_whole() {
		let mut marks = LinkMarks::default();
		let cut = DocPos::from_raw(10)..DocPos::from_raw(12);
		marks.follow(DocPos::ZERO, &[link(0), cut], &[]);
		let change = marks.follow(DocPos::ZERO, &links(2), &[]).unwrap();
		assert_eq!(change, MarkChange { clear: vec![], mark: vec![link(1)] });
	}

	#[test]
	fn after_taking_the_marks_everything_is_marked_anew() {
		let mut control = Control::default();
		control.caret_at(20_000, 5000);
		assert_eq!(control.marks.take(), link(2000 - BEHIND).start..link(2000 + AHEAD - 1).end);
		control.marked.clear();
		control.caret_at(20_000, 5000);
		assert_eq!(control.marked(), (2000 - BEHIND, 2000 + AHEAD - 1));
	}
}
