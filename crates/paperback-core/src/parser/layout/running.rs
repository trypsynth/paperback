//! Untagged PDFs give no sign of their running heads, and before this one 269-page book extracted 396 of them as text, which landed mid-sentence once wrapped lines were joined.

use std::collections::{HashMap, HashSet};

use super::line::Line;

/// Two covers a page number on its own line above or below the running head itself.
pub(in crate::parser) const EDGE_LINES: usize = 2;

/// A count rather than a share of the document, because a running head that changes with the chapter appears only on that chapter's pages.
const MIN_PAGES: usize = 4;

pub(in crate::parser) struct PageEdges {
	pub first: Vec<String>,
	pub last: Vec<String>,
}

impl PageEdges {
	/// Into `first` go all of a page's edge lines, since only the count of pages a line opens or closes is used.
	pub(in crate::parser) fn of(lines: &[Line], by_position: bool) -> Self {
		Self {
			first: edge_lines(lines, by_position).into_iter().map(|index| lines[index].text.clone()).collect(),
			last: Vec::new(),
		}
	}

	pub(in crate::parser) fn of_texts(lines: &[String]) -> Self {
		Self {
			first: lines.iter().take(EDGE_LINES).cloned().collect(),
			last: lines.iter().rev().take(EDGE_LINES).cloned().collect(),
		}
	}
}

/// The indexes of the lines at a page's edges: the first and last [`EDGE_LINES`] in reading order and, for a page read by columns,
/// the highest and lowest on it too. Reading by columns can carry a footer set beside the last line of text into the middle of the
/// order, where it was kept as text and read mid-sentence. In drawing order a page's edges are already first and last, and its highest
/// line can be a figure's label, which a bare number would have taken for a page number.
pub(in crate::parser) fn edge_lines(lines: &[Line], by_position: bool) -> Vec<usize> {
	let mut placed: Vec<usize> =
		(0..lines.len()).filter(|&index| lines[index].top.is_finite() && lines[index].bottom.is_finite()).collect();
	placed.sort_by(|&a, &b| lines[b].top.total_cmp(&lines[a].top));
	let highest: Vec<usize> = placed.iter().copied().take(EDGE_LINES).collect();
	placed.sort_by(|&a, &b| lines[a].bottom.total_cmp(&lines[b].bottom));
	let lowest: Vec<usize> = placed.iter().copied().take(EDGE_LINES).collect();
	(0..lines.len())
		.filter(|index| {
			*index < EDGE_LINES
				|| *index + EDGE_LINES >= lines.len()
				|| by_position && (highest.contains(index) || lowest.contains(index))
		})
		.collect()
}

/// Roman numerals are left alone: too many real words are made of their letters.
fn signature(line: &str) -> String {
	let mut out = String::with_capacity(line.len());
	let mut in_digits = false;
	for ch in line.chars() {
		if ch.is_numeric() {
			if !in_digits {
				out.push('#');
				in_digits = true;
			}
		} else {
			out.push(ch);
			in_digits = false;
		}
	}
	out
}

/// A section heading opening a page repeats across chapters like a running head ("1.1 What's the buzz?" opens thirteen chapters of the PDF from #808), but is set larger than the body.
const MAX_BODY_RATIO: f64 = 1.05;

pub(in crate::parser) struct RunningText {
	signatures: HashSet<String>,
	body_font_size: f64,
}

impl RunningText {
	/// Keeps the body font size, since that still tells a heading from body text.
	pub(in crate::parser) fn recognizing_nothing(mut self) -> Self {
		self.signatures.clear();
		self
	}

	pub(in crate::parser) fn contains(&self, line: &str, font_size: f64) -> bool {
		let trimmed = line.trim();
		if trimmed.is_empty() {
			return false;
		}
		if self.body_font_size > 0.0 && font_size > self.body_font_size * MAX_BODY_RATIO {
			return false;
		}
		self.signatures.contains(&signature(trimmed))
	}

	pub(in crate::parser) fn len(&self) -> usize {
		self.signatures.len()
	}
}

pub(in crate::parser) fn detect(pages: &[PageEdges], body_font_size: f64) -> RunningText {
	let signatures =
		edge_counts(pages).into_iter().filter(|(_, count)| *count >= MIN_PAGES).map(|(sig, _)| sig).collect();
	RunningText { signatures, body_font_size }
}

/// A tagged page's edge is a whole block, so at [`MIN_PAGES`] a manual lost the sentence opening seven of its sections and a book the figure placeholder ending a dozen pages; real tagged furniture is on nearly every page.
const MIN_TAGGED_SHARE: f64 = 0.6;

pub(in crate::parser) fn detect_tagged(pages: &[PageEdges]) -> RunningText {
	#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a share of the page count")]
	let needed = (pages.len() as f64 * MIN_TAGGED_SHARE).ceil() as usize;
	let signatures = edge_counts(pages)
		.into_iter()
		.filter(|(_, count)| *count >= MIN_PAGES && *count >= needed)
		.map(|(sig, _)| sig)
		.collect();
	// No size is needed for a tagged line: the tag that says it is a heading keeps it safe.
	RunningText { signatures, body_font_size: 0.0 }
}

/// A running head changes its page number and perhaps a section number with it; a line changing more numbers than that is a row of a table that opens or closes every page.
const MAX_CHANGING_NUMBERS: usize = 2;

/// Whether a number takes a new value often enough to be data; the format codes in a government printer's footer only switch between a few.
const fn keeps_changing(distinct: usize, lines: usize) -> bool {
	distinct > 2 && distinct * 3 > lines
}

fn numbers(line: &str) -> Vec<String> {
	line.split(|ch: char| !ch.is_numeric()).filter(|number| !number.is_empty()).map(String::from).collect()
}

/// One vote per page, so a page repeating a line at both edges does not carry it on its own.
fn edge_counts(pages: &[PageEdges]) -> HashMap<String, usize> {
	let mut counts: HashMap<String, usize> = HashMap::new();
	let mut values: HashMap<String, (usize, Vec<HashSet<String>>)> = HashMap::new();
	for page in pages {
		let mut seen = HashSet::new();
		for line in page.first.iter().chain(page.last.iter()) {
			let trimmed = line.trim();
			if trimmed.is_empty() {
				continue;
			}
			let signature = signature(trimmed);
			let numbers = numbers(trimmed);
			let (lines, slots) = values.entry(signature.clone()).or_default();
			*lines += 1;
			slots.resize_with(numbers.len(), HashSet::new);
			for (slot, number) in slots.iter_mut().zip(numbers) {
				slot.insert(number);
			}
			if seen.insert(signature.clone()) {
				*counts.entry(signature).or_default() += 1;
			}
		}
	}
	counts.retain(|signature, _| {
		let (lines, slots) = &values[signature];
		slots.iter().filter(|slot| keeps_changing(slot.len(), *lines)).count() <= MAX_CHANGING_NUMBERS
	});
	counts
}

#[cfg(test)]
mod tests {
	use std::collections::HashSet;

	use super::{PageEdges, RunningText, detect, edge_lines, signature};
	use crate::parser::layout::line::Line;

	fn placed(text: &str, top: f64, bottom: f64) -> Line {
		Line {
			text: text.to_string(),
			size: 10.0,
			top,
			bottom,
			left: 72.0,
			right: 500.0,
			monospaced: false,
			bold: false,
		}
	}

	/// Page 420 of the algorithms book: its page number sits beside the last line of text, so reading by columns put it third from last.
	#[test]
	fn a_page_number_beside_the_last_line_is_at_the_edge_when_read_by_columns() {
		let lines = vec![
			placed("The body of the page", 700.0, 690.0),
			placed("goes on down it", 688.0, 678.0),
			placed("420 Appendix B", 44.0, 35.0),
			placed("and nearly ends", 56.0, 46.0),
			placed("is O(n² log n).", 44.0, 34.0),
		];
		assert!(edge_lines(&lines, true).contains(&2));
		assert!(PageEdges::of(&lines, true).first.contains(&"420 Appendix B".to_string()));
		// In drawing order the edges are first and last already, and a figure's label can be the highest line on the page.
		assert!(!edge_lines(&lines, false).contains(&2));
	}

	fn edges(first: &[&str], last: &[&str]) -> PageEdges {
		PageEdges {
			first: first.iter().map(|s| (*s).to_string()).collect(),
			last: last.iter().map(|s| (*s).to_string()).collect(),
		}
	}

	#[test]
	fn signature_blanks_out_the_page_number() {
		assert_eq!(signature("DREAM CAR 17"), signature("DREAM CAR 209"));
		assert_ne!(signature("DREAM CAR 17"), signature("DREAM ON 17"));
	}

	#[test]
	fn a_survey_asked_to_recognise_nothing_takes_nothing_out() {
		let mut survey = RunningText { signatures: HashSet::new(), body_font_size: BODY };
		survey.signatures.insert("RUNNING HEADER".to_string());
		assert!(survey.contains("RUNNING HEADER", BODY));
		let none = survey.recognizing_nothing();
		assert!(!none.contains("RUNNING HEADER", BODY));
		assert!((none.body_font_size - BODY).abs() < f64::EPSILON, "the body size has to survive");
	}

	const BODY: f64 = 11.0;

	/// The book in #813's follow-up: the book's title on versos, the chapter's on rectos, and a typesetter's slug at each foot.
	#[test]
	fn detect_finds_running_heads_and_footers() {
		let pages: Vec<PageEdges> = (1..=10)
			.map(|n| {
				let head = if n % 2 == 0 { "Carjacked".to_string() } else { format!("DREAM CAR {n}") };
				edges(&[&head], &[&format!("01 lutz-fernandez text:03 wasik ch1 11/9/09 11:21 AM Page {n}")])
			})
			.collect();
		let running = detect(&pages, BODY);
		assert_eq!(running.len(), 3, "the two running heads and the footer");
		assert!(running.contains("Carjacked", BODY));
		assert!(running.contains("DREAM CAR 17", BODY));
		assert!(running.contains("01 lutz-fernandez text:03 wasik ch1 11/9/09 11:21 AM Page 204", BODY));
		assert!(!running.contains("On a hot, muggy August afternoon during the summer of", BODY));
	}

	#[test]
	fn detect_finds_a_bare_page_number() {
		let pages: Vec<PageEdges> = (1..=10).map(|n| edges(&[], &[&n.to_string()])).collect();
		let running = detect(&pages, BODY);
		assert!(running.contains("204", BODY));
		assert!(!running.contains("Chapter 204", BODY));
	}

	/// The income limits in govdocs-437217, whose rows sit at the top of every page and were taken out as running heads.
	#[test]
	fn a_table_row_at_the_edge_of_every_page_is_not_furniture() {
		let pages: Vec<PageEdges> = (1..=10)
			.map(|n| {
				let row = format!("VERY LOW INCOME {} {} {}", 15000 + n, 17000 + n, 20000 + n);
				edges(&[&row], &[&format!("Chapter {} Section 4, 09/02/2008 Page {n}", n / 4)])
			})
			.collect();
		let running = detect(&pages, BODY);
		assert!(!running.contains("VERY LOW INCOME 15001 17001 20001", BODY));
		assert!(running.contains("Chapter 1 Section 4, 09/02/2008 Page 7", BODY), "a chapter and a page number change");
	}

	/// The footer in govdocs-593069 changes three numbers, but two of them only switch between a few values.
	#[test]
	fn a_footer_whose_format_codes_vary_is_still_furniture() {
		let pages: Vec<PageEdges> = (1..=20)
			.map(|n| {
				edges(&[], &[&format!("VerDate Jun 28, 2005 Frm {n:05} Fmt {} Sfmt {}", 6633 - n % 3, 6621 - n % 3)])
			})
			.collect();
		assert!(detect(&pages, BODY).contains("VerDate Jun 28, 2005 Frm 00007 Fmt 6633 Sfmt 6621", BODY));
	}

	#[test]
	fn detect_finds_a_head_that_runs_for_one_chapter_only() {
		let mut pages: Vec<PageEdges> = (1..=40).map(|n| edges(&[&format!("EARLY CHAPTER {n}")], &[])).collect();
		pages.extend((41..=45).map(|n| edges(&[&format!("A LATE SHORT CHAPTER {n}")], &[])));
		let running = detect(&pages, BODY);
		assert!(running.contains("A LATE SHORT CHAPTER 41", BODY));
	}

	#[test]
	fn detect_leaves_a_line_that_barely_recurs_alone() {
		let pages: Vec<PageEdges> = (1..=20)
			.map(
				|n| if n <= 2 { edges(&["A repeated opening"], &[]) } else { edges(&[&format!("Body line {n}")], &[]) },
			)
			.collect();
		let running = detect(&pages, BODY);
		assert!(!running.contains("A repeated opening", BODY));
	}

	#[test]
	fn a_heading_that_repeats_every_chapter_is_not_furniture() {
		let pages: Vec<PageEdges> = (1..=13).map(|n| edges(&[&format!("{n}.1 What's the buzz?")], &[])).collect();
		let running = detect(&pages, BODY);
		assert!(running.contains("1.1 What's the buzz?", BODY), "it does look like a running head");
		assert!(!running.contains("1.1 What's the buzz?", BODY * 1.2), "but a heading's size saves it");
	}
}
