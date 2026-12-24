use std::fs;

use rstest::{fixture, rstest};
use scraper::{Html, Selector};

use super::*;
use crate::{display::DisplaySettings, document::DocLen, math::MathForm, util::test_support::TempDir};

const MATHML: &str = "<math><mi>x</mi><mo>=</mo><mn>1</mn></math>";

const MARKDOWN_SOURCE: &str = "Before $x^2$.\n\n$$\n\\frac{a}{b}\n$$\n\nAfter.";

struct MarkdownSession {
	dir: TempDir,
	session: DocumentSession,
}

impl MarkdownSession {
	fn temp_path(&self) -> &str {
		self.dir.path().to_str().unwrap()
	}
}

#[fixture]
fn markdown(#[default(ParseSettings::default())] settings: ParseSettings) -> MarkdownSession {
	let dir = TempDir::new("markdown-formula-session");
	let path = dir.write_str("formulas.md", MARKDOWN_SOURCE);
	let session = DocumentSession::new(&path, "", "", settings).expect("open Markdown");
	MarkdownSession { dir, session }
}

#[rstest]
fn markdown_formulas_are_navigable(markdown: MarkdownSession) {
	let first = markdown.session.navigate_formula(0.into(), false, true);
	let second = markdown.session.navigate_formula(first.offset, false, true);
	assert_eq!((first.found, first.marker_text.as_str()), (true, "x^2"));
	assert_eq!((second.found, second.marker_text.as_str()), (true, "a/b"));
}

#[rstest]
fn markdown_formula_view_shows_mathml(markdown: MarkdownSession) {
	let first = markdown.session.navigate_formula(0.into(), false, true);
	let formula = markdown.session.get_formula_at_position(first.offset).expect("formula view content");
	assert!(formula.contains("<msup>"), "{formula}");
}

#[rstest]
fn markdown_web_view_renders_formulas_as_mathml(markdown: MarkdownSession) {
	let first = markdown.session.navigate_formula(0.into(), false, true);
	let formula = markdown.session.get_formula_at_position(first.offset).expect("formula view content");
	let target = markdown.session.webview_target_path(first.offset, markdown.temp_path()).expect("Markdown web view");
	let html = Html::parse_document(&fs::read_to_string(target.path).unwrap());
	let math = Selector::parse("math").unwrap();
	let formulas: Vec<_> = html.select(&math).collect();
	assert_eq!(formulas.len(), 2);
	assert_eq!(formulas[0].html(), formula);
	assert_eq!(formulas[1].attr("display"), Some("block"));
}

#[rstest]
fn markdown_web_view_keeps_dollars_when_dollar_math_is_off(
	#[with(ParseSettings { markdown_dollar_math: false, ..ParseSettings::default() })] markdown: MarkdownSession,
) {
	let target = markdown.session.webview_target_path(0.into(), markdown.temp_path()).expect("Markdown web view");
	let html = fs::read_to_string(target.path).unwrap();
	assert!(!html.contains("<math"), "{html}");
	assert!(html.contains("Before $x^2$."), "{html}");
}

#[rstest]
fn markdown_source_view_maps_positions_past_formulas(markdown: MarkdownSession) {
	let content = markdown.session.content();
	let after = content.find("After.").unwrap();
	let position = DocLen::of(&content[..after]).as_pos();
	let view = markdown.session.view_source(position, markdown.temp_path()).expect("Markdown source view");
	assert_eq!(fs::read_to_string(view.path).unwrap(), MARKDOWN_SOURCE);
	assert_eq!(view.caret, MARKDOWN_SOURCE.find("After.").unwrap());
}

fn formula_session() -> DocumentSession {
	let mut buffer = DocumentBuffer::with_content("before\nx = 1 after".to_string());
	buffer.add_marker(
		Marker::new(MarkerType::Formula, 7.into())
			.with_length(5.into())
			.with_text("x = 1".to_string())
			.with_reference(MATHML.to_string()),
	);
	session_from_buffer(buffer)
}

#[test]
fn reference_uses_the_half_open_extent() {
	let session = formula_session();
	assert_eq!(session.get_formula_at_position(7.into()).as_deref(), Some(MATHML));
	assert_eq!(session.get_formula_at_position(11.into()).as_deref(), Some(MATHML));
	assert!(session.get_formula_at_position(12.into()).is_none());
	assert!(session.get_formula_at_position(2.into()).is_none());
}

#[test]
fn the_formula_page_holds_the_mathml_and_fits_a_phone() {
	let session = formula_session();
	let page = session.formula_page(9.into(), false).expect("a formula is there");
	assert!(page.contains(MATHML) && !page.contains("aria-label"), "{page}");
	assert!(page.contains("width=device-width") && page.contains("color-scheme: light dark"), "{page}");
	assert!(session.formula_page(2.into(), false).is_none());
	let named = session.formula_page(9.into(), true).expect("a formula is there");
	assert!(named.contains("<div role=\"img\" aria-label=\"x ") && named.contains(" 1\"><math>"), "{named}");
}

#[test]
fn missing_reference_does_not_activate() {
	let mut buffer = DocumentBuffer::with_content("x".to_string());
	buffer.add_marker(Marker::new(MarkerType::Formula, 0.into()).with_length(1.into()));
	assert!(session_from_buffer(buffer).get_formula_at_position(0.into()).is_none());
}

#[test]
fn navigation_finds_formulas_and_wraps() {
	let session = formula_session();
	let result = session.navigate_formula(0.into(), false, true);
	assert!(result.found);
	assert_eq!(result.offset, 7);
	assert_eq!(result.marker_text, "x = 1");
	assert!(!session.navigate_formula(0.into(), false, false).found);
	assert_eq!(session.navigate_formula(12.into(), false, false).offset, 7);
	let wrapped = session.navigate_formula(12.into(), true, true);
	assert!(wrapped.found && wrapped.wrapped);
	assert_eq!(wrapped.offset, 7);
}

#[test]
fn supported_only_when_formulas_are_present() {
	assert!(formula_session().get_supported_segment_types_ffi().iter().any(|t| matches!(t, SegmentTypeFfi::Formula)));
	let without_formulas = sample_session(ParserFlags::NONE);
	assert!(without_formulas.navigate_formula(0.into(), false, true).not_supported);
	assert!(!without_formulas.get_supported_segment_types_ffi().iter().any(|t| matches!(t, SegmentTypeFfi::Formula)));
}

#[test]
fn text_segment_navigates_formulas() {
	let segment = formula_session().get_text_segment(0.into(), SegmentTypeFfi::Formula, SegmentDirectionFfi::Next);
	assert!(segment.found);
	assert_eq!(segment.start_pos, 7);
	assert_eq!(segment.end_pos, 12);
	assert_eq!(segment.text, "x = 1");
}

#[rstest]
fn a_place_survives_math_being_shown_another_way(mut markdown: MarkdownSession) {
	let after = |session: &DocumentSession| DocLen::of(session.content().split("After").next().unwrap()).as_pos();
	let parsed = after(&markdown.session);
	let words =
		DisplaySettings { math_form: MathForm::Words, math_language: "en".to_string(), ..DisplaySettings::default() };
	markdown.session.set_display_settings(words);
	assert!(markdown.session.content().starts_with("Before x squared."), "{}", markdown.session.content());
	assert_eq!(markdown.session.to_shown(parsed), after(&markdown.session));
	assert_eq!(markdown.session.navigate_formula(0.into(), false, true).marker_text, "x squared");
	let view = markdown.session.get_formula_at_position(10.into()).expect("the formula view");
	assert!(view.contains("<msup>"), "{view}");
	markdown.session.set_display_settings(DisplaySettings::default());
	assert_eq!(after(&markdown.session), parsed);
}

#[rstest]
#[case(MathForm::AsciiMath)]
#[case(MathForm::Nemeth)]
fn a_formula_is_spoken_in_words_whatever_it_is_shown_as(mut markdown: MarkdownSession, #[case] form: MathForm) {
	markdown.session.set_display_settings(DisplaySettings { math_form: form, ..DisplaySettings::default() });
	let session = &markdown.session;
	let spoken = |step: ReadingStepFfi| session.spoken_text(step.position, step.text, "en-US".to_string());
	let step = |unit, direction| session.reading_step(0.into(), unit, direction);
	let by = |segment_type| StepUnitFfi::Segment { segment_type };
	let paragraph = step(by(SegmentTypeFfi::Paragraph), SegmentDirectionFfi::Current);
	assert!(!paragraph.text.contains("squared"), "{}", paragraph.text);
	assert_eq!(spoken(paragraph), "Before x squared.");
	assert_eq!(spoken(step(by(SegmentTypeFfi::Formula), SegmentDirectionFfi::Next)), "x squared");
	// A match past the paragraph's start is read with the whole paragraph.
	let find = StepUnitFfi::Find {
		query: "fore".to_string(),
		options: SearchOptionsFfi { forward: true, match_case: false, whole_word: false, regex: false },
	};
	let found = step(find, SegmentDirectionFfi::Current);
	assert_eq!(found.position, 2);
	assert_eq!(spoken(found), "Before x squared.");
	let after = session.reading_step(0.into(), by(SegmentTypeFfi::Paragraph), SegmentDirectionFfi::Next);
	assert_eq!(session.reading_ahead(after.position, "en".to_string()).previous, "Before x squared.");
	assert_eq!(session.spoken_text(0.into(), "Not here.".to_string(), "en".to_string()), "Not here.");
}
