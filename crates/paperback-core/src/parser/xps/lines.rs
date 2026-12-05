use std::mem;

use super::page::{Page, Run, Span};
use crate::parser::{
	layout::{Line, restore_reading_order},
	util::bidi::{contains_rtl, reorder_line},
};

/// How far above the baseline a line's box starts, as a share of its size; the box is one size high, as the paragraph gap ratios expect of a line.
const ASCENT: f64 = 0.8;
/// A word space is about a quarter of the size; below this a gap is only the spacing between two runs of one word.
const MIN_WORD_GAP: f64 = 0.15;
/// `reorder_line` takes anything closer than half a unit for jitter, so a rise this big is what tells it the text is in visual order.
const MIN_CHARACTER_STEP: f64 = 0.6;

#[derive(Debug, Clone, Copy)]
pub(super) struct RunStyle {
	/// Unknown when the file gives no advances and its font can't be read.
	pub span: Option<Span>,
	pub bold: bool,
	pub monospaced: bool,
}

fn is_drawn_mark(run: &Run) -> bool {
	run.text.chars().all(|c| c.is_control() || matches!(c, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..='\u{10FFFD}'))
}

fn extent(run: &Run, style: RunStyle) -> Option<(f64, f64)> {
	style.span.map(|span| (run.x + span.left, run.x + span.right))
}

/// Right-to-left words can be drawn as runs of their own with no space between them, so only the gap shows it. A run next to another only in the markup, such as a full stop drawn at the far end of the line, gets none.
fn gap_space(runs: &[(&Run, RunStyle)], index: usize) -> Option<f64> {
	let (&(before, before_style), &(after, after_style)) = (runs.get(index)?, runs.get(index + 1)?);
	if before.text.ends_with(char::is_whitespace) || after.text.starts_with(char::is_whitespace) {
		return None;
	}
	let (before_left, before_right) = extent(before, before_style)?;
	let (after_left, after_right) = extent(after, after_style)?;
	let (from, to) = if after_left >= before_right { (before_right, after_left) } else { (after_right, before_left) };
	let others = runs.iter().enumerate().filter(|(other, _)| *other != index && *other != index + 1);
	let in_between =
		others.filter_map(|(_, (run, style))| extent(run, *style)).any(|(left, right)| left < to && right > from);
	(to - from > after.size * MIN_WORD_GAP && !in_between).then_some(f64::midpoint(from, to))
}

#[expect(clippy::cast_possible_truncation, reason = "a page coordinate fits an f32")]
fn positioned_characters(runs: &[(&Run, RunStyle)]) -> Vec<(char, f32)> {
	let mut characters = Vec::new();
	for (index, (run, style)) in runs.iter().enumerate() {
		let count = run.text.chars().count() as f64;
		let step = style.span.map_or(MIN_CHARACTER_STEP, |span| (span.width() / count).max(MIN_CHARACTER_STEP));
		let leftward = run.bidi_level % 2 == 1 || style.span.is_some_and(|span| span.leftward);
		// Each character stands at the near edge of its share of the run, in the order the run draws them.
		let start = match style.span {
			Some(span) if leftward => run.x + span.right - step,
			Some(span) => run.x + span.left,
			None => run.x,
		};
		let step = if leftward { -step } else { step };
		characters.extend(run.text.chars().enumerate().map(|(index, c)| (c, step.mul_add(index as f64, start) as f32)));
		characters.extend(gap_space(runs, index).map(|x| (' ', x as f32)));
	}
	characters
}

fn line_text(runs: &[(&Run, RunStyle)]) -> String {
	if contains_rtl(runs.iter().flat_map(|(run, _)| run.text.chars())) {
		return reorder_line(&positioned_characters(runs));
	}
	let mut text = String::new();
	let mut end = None;
	for (run, style) in runs {
		let spaced = text.ends_with(char::is_whitespace) || run.text.starts_with(char::is_whitespace);
		if !spaced && end.is_some_and(|end: f64| run.x - end > run.size * MIN_WORD_GAP) {
			text.push(' ');
		}
		text.push_str(&run.text);
		// Without a width only a gap no run could fill is sure to be one.
		end = Some(run.x + style.span.map_or_else(|| run.text.chars().count() as f64 * run.size, |span| span.right));
	}
	text
}

fn finish_line(runs: &[(&Run, RunStyle)], height: f64) -> Line {
	let main = runs.iter().map(|(run, _)| *run).max_by_key(|run| run.text.chars().count());
	let (size, baseline) = main.map_or((0.0, 0.0), |run| (run.size, run.y));
	let top = size.mul_add(ASCENT, height - baseline);
	let printed = runs.iter().filter(|(run, _)| !run.text.trim().is_empty());
	// Without a width a character is taken as half its size across, about what a proportional face averages.
	let (left, right) = printed
		.clone()
		.map(|(run, style)| {
			extent(run, *style)
				.unwrap_or_else(|| (run.x, (run.text.chars().count() as f64 * run.size).mul_add(0.5, run.x)))
		})
		.fold((f64::INFINITY, f64::NEG_INFINITY), |(left, right), (start, end)| {
			(left.min(start.min(end)), right.max(start.max(end)))
		});
	let mut visible = printed.map(|(_, style)| style);
	Line {
		text: line_text(runs),
		size,
		top,
		bottom: top - size,
		left,
		right,
		monospaced: visible.clone().all(|style| style.monospaced),
		bold: visible.all(|style| style.bold),
	}
}

/// Nothing marks where a line ends and a run can stop anywhere, even mid-word, so only the baseline tells. `styles` go with the page's runs, one each.
pub(super) fn page_lines(page: &Page, styles: &[RunStyle]) -> Vec<Line> {
	let mut lines = Vec::new();
	let mut current: Vec<(&Run, RunStyle)> = Vec::new();
	for (run, style) in page.runs.iter().zip(styles).filter(|(run, _)| !is_drawn_mark(run)) {
		let moved = |(last, _): &(&Run, RunStyle)| (last.y - run.y).abs() > last.size.max(run.size) / 2.0;
		if current.last().is_some_and(moved) {
			lines.push(finish_line(&mem::take(&mut current), page.height));
		}
		current.push((run, *style));
	}
	if !current.is_empty() {
		lines.push(finish_line(&current, page.height));
	}
	restore_reading_order(lines)
}

#[cfg(test)]
mod tests {
	use super::*;

	const HEIGHT: f64 = 1000.0;

	fn run(text: &str, x: f64, y: f64) -> Run {
		Run { text: text.to_string(), x, y, size: 12.0, ..Run::default() }
	}

	/// Every character six units wide.
	fn measured(run: &Run) -> RunStyle {
		let width = run.text.chars().count() as f64 * 6.0;
		RunStyle { span: Some(Span { left: 0.0, right: width, leftward: false }), bold: false, monospaced: false }
	}

	fn unknown(_: &Run) -> RunStyle {
		RunStyle { span: None, bold: false, monospaced: false }
	}

	fn lines_with(runs: Vec<Run>, style_of: impl Fn(&Run) -> RunStyle) -> Vec<Line> {
		let styles: Vec<RunStyle> = runs.iter().map(style_of).collect();
		page_lines(&Page { height: HEIGHT, runs, ..Page::default() }, &styles)
	}

	#[test]
	fn with_no_width_a_small_gap_is_not_taken_for_a_space() {
		let lines = lines_with(vec![run("whethe", 0.0, 100.0), run("r", 36.0, 100.0)], unknown);
		assert_eq!(lines[0].text, "whether");
	}

	#[test]
	fn with_no_width_right_to_left_runs_keep_together() {
		let runs = vec![
			run("\u{05DD}\u{05D5}\u{05DC}\u{05E9}", 40.0, 100.0),
			run(" ", 36.0, 100.0),
			run("\u{05DD}\u{05DC}\u{05D5}\u{05E2}", 10.0, 100.0),
		];
		let lines = lines_with(runs, unknown);
		assert_eq!(lines[0].text, "\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}");
	}

	fn lines_of(runs: Vec<Run>) -> Vec<Line> {
		lines_with(runs, measured)
	}

	fn texts(runs: Vec<Run>) -> Vec<String> {
		lines_of(runs).into_iter().map(|line| line.text).collect()
	}

	#[test]
	fn runs_on_one_baseline_make_one_line_even_when_split_mid_word() {
		assert_eq!(texts(vec![run("whethe", 0.0, 100.0), run("r each line", 36.0, 100.0)]), ["whether each line"]);
	}

	#[test]
	fn a_new_baseline_opens_a_new_line() {
		assert_eq!(texts(vec![run("One", 0.0, 100.0), run("Two", 0.0, 118.0)]), ["One", "Two"]);
	}

	#[test]
	fn a_raised_run_stays_on_its_line() {
		assert_eq!(texts(vec![run("Footnote", 0.0, 100.0), run("1", 48.0, 96.0)]), ["Footnote1"]);
	}

	#[test]
	fn a_visible_gap_becomes_a_space() {
		assert_eq!(texts(vec![run("Cell one", 73.0, 100.0), run("Cell two", 409.0, 100.0)]), ["Cell one Cell two"]);
	}

	#[test]
	fn a_gap_beside_a_space_the_file_has_adds_none() {
		assert_eq!(texts(vec![run("Cell one ", 73.0, 100.0), run("Cell two", 409.0, 100.0)]), ["Cell one Cell two"]);
	}

	#[test]
	fn drawn_bullets_are_left_out() {
		let runs = vec![run("\u{9F}", 90.0, 100.0), run("\u{F0B7}", 90.0, 118.0), run("Item", 110.0, 118.0)];
		assert_eq!(texts(runs), ["Item"]);
	}

	#[test]
	fn a_number_stays_with_its_item() {
		assert_eq!(
			texts(vec![run("1.", 94.0, 100.0), run(" ", 107.0, 100.0), run("First", 118.0, 100.0)]),
			["1. First"]
		);
	}

	#[test]
	fn printed_hebrew_comes_back_in_logical_order() {
		let runs = vec![
			run("\u{05DD}\u{05D5}\u{05DC}\u{05E9}", 667.0, 100.0),
			run(" ", 662.0, 100.0),
			run("\u{05DD}\u{05DC}\u{05D5}\u{05E2}", 633.0, 100.0),
		];
		assert_eq!(texts(runs), ["\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}"]);
	}

	#[test]
	fn right_to_left_text_already_in_logical_order_is_left_alone() {
		let text = "\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}";
		let runs = vec![Run { bidi_level: 1, ..run(text, 672.0, 100.0) }];
		assert_eq!(texts(runs), [text]);
	}

	fn drawn_texts(runs: Vec<(Run, Span)>) -> Vec<String> {
		let (runs, spans): (Vec<Run>, Vec<Span>) = runs.into_iter().unzip();
		let styles: Vec<RunStyle> =
			spans.into_iter().map(|span| RunStyle { span: Some(span), bold: false, monospaced: false }).collect();
		page_lines(&Page { height: HEIGHT, runs, ..Page::default() }, &styles)
			.into_iter()
			.map(|line| line.text)
			.collect()
	}

	const fn leftward(left: f64, right: f64) -> Span {
		Span { left, right, leftward: true }
	}

	/// As printing from .NET draws them: each word in reading order, from an origin near its right edge leftward.
	#[test]
	fn right_to_left_words_drawn_leftward_keep_their_letters_in_order() {
		let runs = vec![
			(run("\u{05E9}\u{05DC}\u{05D5}\u{05DD}", 221.44, 100.0), leftward(-22.0, 10.4)),
			(run(" ", 196.0, 100.0), Span { left: 0.0, right: 3.5, leftward: false }),
			(run("\u{05E2}\u{05D5}\u{05DC}\u{05DD}", 186.88, 100.0), leftward(-22.0, 9.1)),
		];
		assert_eq!(drawn_texts(runs), ["\u{05E9}\u{05DC}\u{05D5}\u{05DD} \u{05E2}\u{05D5}\u{05DC}\u{05DD}"]);
	}

	/// The line `שלום עולם, זו שורה בעברית.` as printing from .NET draws it, spans measured from its offsets at 11 points. Each word is a run with no space beside it, and the full stop is drawn at the far right.
	#[test]
	fn right_to_left_words_drawn_apart_get_the_spaces_between_them() {
		let printed = |text: &str, x: f64, left: f64, right: f64| {
			(Run { size: 14.67, ..run(text, x, 100.0) }, Span { left, right, leftward: left < 0.0 })
		};
		let runs = vec![
			printed("\u{05E9}\u{05DC}\u{05D5}\u{05DD}", 221.44, -22.0, 10.42),
			printed("\u{05E2}\u{05D5}\u{05DC}\u{05DD}", 186.88, -22.0, 9.1),
			printed(", ", 160.8, -3.52, 3.67),
			printed("\u{05D6}\u{05D5}", 151.84, -4.99, 5.87),
			printed("\u{05E9}\u{05D5}\u{05E8}\u{05D4}", 133.44, -21.71, 10.42),
			printed("\u{05D1}\u{05E2}\u{05D1}\u{05E8}\u{05D9}\u{05EA}", 99.68, -39.46, 8.66),
			printed(".", 231.2, 0.0, 3.67),
		];
		assert_eq!(drawn_texts(runs), ["שלום עולם, זו שורה בעברית."]);
	}

	#[test]
	fn lines_measure_downward_as_pdf_lines_do() {
		let lines = lines_of(vec![run("One", 0.0, 100.0), run("Two", 0.0, 118.0)]);
		assert!(lines[0].top > lines[0].bottom);
		assert!((lines[0].top - lines[0].bottom - 12.0).abs() < 0.001);
		assert!(lines[0].bottom > lines[1].top);
	}

	#[test]
	fn a_line_takes_the_size_of_most_of_its_text() {
		let runs = vec![Run { size: 30.0, ..run("A", 0.0, 100.0) }, run("ll the rest of it", 20.0, 100.0)];
		assert_eq!(lines_of(runs)[0].size, 12.0);
	}

	#[test]
	fn a_line_is_bold_or_monospaced_only_if_all_of_it_is() {
		let style = |run: &Run| RunStyle { bold: run.text == "bold", monospaced: run.text == "code", ..measured(run) };
		let mixed = lines_with(vec![run("bold", 0.0, 100.0), run(" plain", 24.0, 100.0)], style);
		assert!(!mixed[0].bold);
		let bold = lines_with(vec![run("bold", 0.0, 100.0), run(" ", 24.0, 100.0)], style);
		assert!(bold[0].bold);
		let code = lines_with(vec![run("code", 0.0, 100.0)], style);
		assert!(code[0].monospaced);
	}

	#[test]
	fn a_page_drawn_lower_half_first_reads_from_the_top() {
		let runs = vec![
			run("Lower", 0.0, 700.0),
			run("Lower still", 0.0, 720.0),
			run("Upper", 0.0, 100.0),
			run("Upper still", 0.0, 120.0),
		];
		assert_eq!(texts(runs), ["Upper", "Upper still", "Lower", "Lower still"]);
	}

	#[test]
	fn columns_drawn_one_after_the_other_stay_in_that_order() {
		let runs = vec![
			run("Left one", 94.0, 226.0),
			run("Left two", 94.0, 249.0),
			run("Right one", 420.0, 226.0),
			run("Right two", 420.0, 249.0),
		];
		assert_eq!(texts(runs), ["Left one", "Left two", "Right one", "Right two"]);
	}
}
