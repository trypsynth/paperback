//! A screen reader reads headings and list items from `EM_GETPARAFORMAT`, and links from `CFE_LINK` or the Text Object Model's `tomLink` unit.
//! Paragraph formats must not change anything a sighted reader sees.
//! The word and visual line a key moves to are measured the way the control lays out the text.
#[cfg(target_os = "windows")]
use wxdragon::app;

// The included modules' own unit tests compile here too, unused.
#[cfg(target_os = "windows")]
#[expect(dead_code, unused_imports, reason = "the test includes the app's module and uses only part of it")]
#[path = "../src/text_format.rs"]
pub mod text_format;

#[cfg(target_os = "windows")]
#[expect(dead_code, unused_imports, reason = "the test includes the app's module and uses only part of it")]
#[path = "../src/rtf.rs"]
pub mod rtf;

#[cfg(target_os = "windows")]
#[path = "../src/ui/rtf_stream.rs"]
pub mod rtf_stream;

#[cfg(target_os = "windows")]
#[expect(
	unused_imports,
	reason = "the included module's unit tests compile here without the test harness that would run them"
)]
#[path = "../src/ui/readability.rs"]
pub mod readability;

#[cfg(target_os = "windows")]
#[path = "../src/ui/paragraph_format.rs"]
pub mod paragraph_format;

#[cfg(target_os = "windows")]
#[path = "../src/ui/link_format.rs"]
pub mod link_format;

#[cfg(target_os = "windows")]
#[expect(dead_code, reason = "the test includes the app's module and uses only part of it")]
#[path = "../src/text_window.rs"]
pub mod text_window;

#[cfg(target_os = "windows")]
#[path = "../src/ui/reader_ctrl.rs"]
pub mod reader_ctrl;

#[cfg(target_os = "windows")]
#[path = "../src/ui/reader_units.rs"]
pub mod reader_units;

// Where the included modules look for the reader control.
#[cfg(target_os = "windows")]
pub mod ui {
	pub use super::reader_ctrl;
}

#[cfg(not(target_os = "windows"))]
fn main() {}

#[cfg(target_os = "windows")]
mod support {
	use paperback_core::document::DocPos;
	use windows::Win32::{
		Foundation::{HWND, LPARAM, WPARAM},
		UI::{
			Controls::RichEdit::{CHARFORMAT2W, CHARFORMATW, EM_GETCHARFORMAT, SCF_SELECTION},
			WindowsAndMessaging::SendMessageW,
		},
	};
	use wxdragon::prelude::*;

	use crate::{
		rtf::{RtfBase, RtfLook},
		text_window::CtrlPos,
	};

	/// Every char of the test texts is one unit of the control, so positions and units agree.
	pub fn unit(position: DocPos) -> CtrlPos {
		CtrlPos::from_raw(i64::try_from(position.get()).unwrap())
	}

	pub fn hwnd(text_ctrl: TextCtrl) -> HWND {
		HWND(text_ctrl.get_handle())
	}

	#[expect(clippy::cast_possible_truncation, reason = "Win32 struct sizes fit a u32")]
	pub fn characters_at(text_ctrl: TextCtrl, position: i64) -> CHARFORMATW {
		let mut cf = CHARFORMAT2W::default();
		cf.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
		text_ctrl.set_selection(position, position + 1);
		unsafe {
			SendMessageW(
				hwnd(text_ctrl),
				EM_GETCHARFORMAT,
				Some(WPARAM(SCF_SELECTION as usize)),
				Some(LPARAM(&raw mut cf as isize)),
			);
		}
		cf.Base
	}

	pub fn font_info(text_ctrl: TextCtrl) -> RtfBase {
		let font = text_ctrl.get_font().expect("the control has a font");
		RtfBase { face_name: font.get_face_name(), point_size: font.get_point_size(), look: RtfLook::default() }
	}
}

#[cfg(target_os = "windows")]
mod paragraph_styles {
	use paperback_core::{document::DocPos, session::ParagraphFormat};
	use windows::Win32::{
		Foundation::{LPARAM, WPARAM},
		UI::{
			Controls::RichEdit::{CHARFORMATW, EM_GETPARAFORMAT, PARAFORMAT2, PFN_BULLET, PFNS_NONUMBER},
			WindowsAndMessaging::SendMessageW,
		},
	};
	use wxdragon::prelude::*;

	use crate::{
		paragraph_format::apply_paragraph_formats,
		readability::{ParagraphLook, apply_readability_format_to_ctrl},
		rtf::{RtfBase, build_rtf, build_rtf_for_whole_control},
		rtf_stream::{append_rtf_into_ctrl, stream_rtf_into_ctrl},
		support::{characters_at, font_info, hwnd, unit},
		text_format::heading_space,
		ui::reader_ctrl::ReaderCtrl,
	};

	const CONTENT: &str = "Intro\nTitle\n• one\n• two\nBody";
	const INTRO: i64 = 0;
	const TITLE: i64 = 6;
	const LIST: [i64; 2] = [12, 18];
	const BODY: i64 = 24;

	const FORMATS: [ParagraphFormat; 2] = [
		ParagraphFormat {
			start: DocPos::from_raw(6),
			end: DocPos::from_raw(12),
			heading_level: Some(2),
			list_item: false,
		},
		ParagraphFormat {
			start: DocPos::from_raw(12),
			end: DocPos::from_raw(24),
			heading_level: None,
			list_item: true,
		},
	];

	#[expect(clippy::cast_possible_truncation, reason = "Win32 struct sizes fit a u32")]
	fn paragraph_at(text_ctrl: TextCtrl, position: i64) -> PARAFORMAT2 {
		let mut pf = PARAFORMAT2::default();
		pf.Base.cbSize = size_of::<PARAFORMAT2>() as u32;
		text_ctrl.set_selection(position, position);
		unsafe {
			SendMessageW(hwnd(text_ctrl), EM_GETPARAFORMAT, Some(WPARAM(0)), Some(LPARAM(&raw mut pf as isize)));
		}
		pf
	}

	type Layout = (i32, i32, i32, i32, i32, i32);

	fn layout(pf: &PARAFORMAT2) -> Layout {
		(
			pf.dySpaceBefore,
			pf.dySpaceAfter,
			pf.dyLineSpacing,
			pf.Base.dxStartIndent,
			pf.Base.dxOffset,
			pf.Base.dxRightIndent,
		)
	}

	fn is_list_item(pf: &PARAFORMAT2) -> bool {
		pf.Base.wNumbering == PFN_BULLET && (pf.wNumberingStyle.0 & PFNS_NONUMBER.0) != 0
	}

	fn appearance(text_ctrl: TextCtrl) -> Vec<(CHARFORMATW, Layout)> {
		(0..text_ctrl.get_last_position())
			.map(|position| (characters_at(text_ctrl, position), layout(&paragraph_at(text_ctrl, position))))
			.collect()
	}

	fn assert_formatted(text_ctrl: TextCtrl, path: &str) {
		assert_eq!(paragraph_at(text_ctrl, TITLE).sStyle, -3, "{path}: the title is a level 2 heading");
		for plain in [INTRO, BODY] {
			assert_eq!(paragraph_at(text_ctrl, plain).sStyle, -1, "{path}: {plain} keeps the normal style");
			assert!(!is_list_item(&paragraph_at(text_ctrl, plain)), "{path}: {plain} is not in a list");
		}
		assert!(!is_list_item(&paragraph_at(text_ctrl, TITLE)), "{path}: the title is not in a list");
		for item in LIST {
			assert!(is_list_item(&paragraph_at(text_ctrl, item)), "{path}: {item} is a list item without a marker");
		}
	}

	fn assert_looks_unchanged(text_ctrl: TextCtrl, unformatted: &[(CHARFORMATW, Layout)], path: &str) {
		for (position, (now, before)) in appearance(text_ctrl).iter().zip(unformatted).enumerate() {
			assert_eq!(now, before, "{path}: position {position} looks as it does without paragraph formats");
		}
	}

	/// The RTF holds space above a heading itself (#1529), so the title differs from plain text in that alone.
	#[expect(clippy::cast_possible_truncation, reason = "a heading's space in twips is small")]
	fn assert_looks_unchanged_but_for_heading_space(
		text_ctrl: TextCtrl,
		unformatted: &[(CHARFORMATW, Layout)],
		path: &str,
	) {
		let space = (f64::from(font_info(text_ctrl).point_size) * heading_space(2) * 20.0).round() as i32;
		assert!(space > 0, "{path}: a heading holds space above itself");
		let title = TITLE..LIST[0];
		for (position, (now, &(format, layout))) in (0..).zip(appearance(text_ctrl).iter().zip(unformatted)) {
			let expected = if title.contains(&position) {
				(space, layout.1, layout.2, layout.3, layout.4, layout.5)
			} else {
				layout
			};
			assert_eq!(
				*now,
				(format, expected),
				"{path}: position {position} looks as it does without paragraph formats"
			);
		}
	}

	/// Line spacing in twentieths of a line: the formatting pass stores one and a half and double as rules of their own, and RTF as a multiple.
	fn line_spacing(pf: &PARAFORMAT2) -> i32 {
		match pf.bLineSpacingRule {
			0 => 20,
			1 => 30,
			2 => 40,
			_ => pf.dyLineSpacing,
		}
	}

	/// The indent, space after, line spacing, alignment, style and list of the paragraph at `position`.
	fn look_at(text_ctrl: TextCtrl, position: i64) -> (i32, i32, i32, u16, i16, bool) {
		let pf = paragraph_at(text_ctrl, position);
		let alignment = pf.Base.wAlignment.0;
		(pf.Base.dxStartIndent, pf.dySpaceAfter, line_spacing(&pf), alignment, pf.sStyle, is_list_item(&pf))
	}

	/// The look goes into the RTF instead of on afterwards (#1456), so it has to come out as the formatting pass would have it.
	fn assert_rtf_carries_the_look(text_ctrl: TextCtrl, look: ParagraphLook) {
		let load = |base: &RtfBase| {
			assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf_for_whole_control(CONTENT, &[], &FORMATS, base)));
		};
		let looks = || [INTRO, TITLE, LIST[0], LIST[1], BODY].map(|position| look_at(text_ctrl, position));
		load(&font_info(text_ctrl));
		apply_readability_format_to_ctrl(
			text_ctrl,
			look.line_spacing,
			look.paragraph_spacing,
			look.letter_spacing,
			look.alignment,
		);
		let passed = looks();
		load(&RtfBase { look: look.rtf(), ..font_info(text_ctrl) });
		assert_eq!(text_ctrl.get_value(), CONTENT, "{look:?}: the text is untouched");
		assert_eq!(looks(), passed, "{look:?}: loaded as RTF against formatted afterwards");
	}

	pub fn run(text_ctrl: TextCtrl) {
		for setting in 0..=3 {
			assert_rtf_carries_the_look(
				text_ctrl,
				ParagraphLook {
					line_spacing: setting.min(2),
					paragraph_spacing: setting.min(2),
					letter_spacing: setting.min(2),
					alignment: setting,
				},
			);
		}
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf(CONTENT, &[], &[], &font_info(text_ctrl))));
		text_ctrl.set_value(CONTENT);
		let unformatted = appearance(text_ctrl);
		apply_paragraph_formats(ReaderCtrl::new(text_ctrl), unit, &FORMATS);
		assert_eq!(text_ctrl.get_value(), CONTENT, "plain: the text is untouched");
		assert_formatted(text_ctrl, "plain");
		assert_looks_unchanged(text_ctrl, &unformatted, "plain");
		assert!(!text_ctrl.is_editable(), "plain: the control is read-only again");
		apply_readability_format_to_ctrl(text_ctrl, 1, 1, 0, 1);
		assert_eq!(paragraph_at(text_ctrl, TITLE).sStyle, -3, "readability: the heading style survives");
		assert!(is_list_item(&paragraph_at(text_ctrl, LIST[0])), "readability: the list format survives");
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf(CONTENT, &[], &[], &font_info(text_ctrl))));
		let unformatted = appearance(text_ctrl);
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf(CONTENT, &[], &FORMATS, &font_info(text_ctrl))));
		assert_eq!(text_ctrl.get_value(), CONTENT, "rtf: the text is untouched");
		assert_formatted(text_ctrl, "rtf");
		assert_looks_unchanged_but_for_heading_space(text_ctrl, &unformatted, "rtf");
		// An appended chunk's formats are local to the chunk, as a window extension's are.
		let heading = [ParagraphFormat {
			start: DocPos::ZERO,
			end: DocPos::from_raw(6),
			heading_level: Some(1),
			list_item: false,
		}];
		let font = font_info(text_ctrl);
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf_for_whole_control("Intro\n", &[], &[], &font)));
		assert!(append_rtf_into_ctrl(text_ctrl, &build_rtf("Title\nBody", &[], &heading, &font)));
		assert_appended_heading(text_ctrl, "rtf append");
		text_ctrl.set_value("Intro\n");
		let base = text_ctrl.get_last_position();
		text_ctrl.append_text("Title\nBody");
		apply_paragraph_formats(ReaderCtrl::new(text_ctrl), |offset| unit(offset) + base, &heading);
		assert_appended_heading(text_ctrl, "plain append");
	}

	fn assert_appended_heading(text_ctrl: TextCtrl, path: &str) {
		let text = text_ctrl.get_value();
		assert_eq!(text, "Intro\nTitle\nBody", "{path}: the chunk lands on its own paragraphs");
		for (paragraph, style) in [("Intro", -1), ("Title", -2), ("Body", -1)] {
			let position = i64::try_from(text.find(paragraph).unwrap()).unwrap();
			assert_eq!(paragraph_at(text_ctrl, position).sStyle, style, "{path}: {paragraph} has style {style}");
		}
	}
}

#[cfg(target_os = "windows")]
mod link_marks {
	use std::{ops::Range, slice::from_ref};

	use windows::Win32::{
		Foundation::{LPARAM, WPARAM},
		UI::{
			Controls::{
				EM_CANUNDO,
				RichEdit::{CFE_LINK, EM_GETPARAFORMAT, PARAFORMAT2, tomLink, tomStart},
			},
			WindowsAndMessaging::SendMessageW,
		},
	};
	use wxdragon::prelude::*;

	use crate::{
		link_format::change_link_marks,
		paragraph_format::text_document,
		readability::{ParagraphLook, apply_readability_format_to_ctrl},
		rtf::{RtfBase, build_rtf, build_rtf_for_whole_control},
		rtf_stream::{append_rtf_into_ctrl, stream_rtf_into_ctrl},
		support::{characters_at, font_info, hwnd},
		text_window::CtrlPos,
		ui::reader_ctrl::ReaderCtrl,
	};

	const CONTENT: &str = "Intro link Body\nMore text";
	const LINK: Range<i64> = 6..10;
	const SELECTION: (i64, i64) = (2, 3);

	fn char_format_says_link(text_ctrl: TextCtrl, position: i64) -> bool {
		characters_at(text_ctrl, position).dwEffects.0 & CFE_LINK.0 != 0
	}

	/// NVDA's check: collapse to the start, then expand to the link around it.
	fn tom_says_link(text_ctrl: TextCtrl, position: i64) -> bool {
		let document = text_document(text_ctrl).expect("the control has a text document");
		let position = i32::try_from(position).unwrap();
		unsafe {
			let range = document.Range(position, position + 1).expect("a range in the text");
			range.Collapse(tomStart.0).expect("collapse to the start");
			range.Expand(tomLink.0).expect("expand to a link") > 0
		}
	}

	/// Checks every position in the text, so nothing but `links` is marked.
	fn assert_marked(text_ctrl: TextCtrl, links: &[Range<i64>], path: &str) {
		for position in 0..text_ctrl.get_last_position() {
			let is_link = links.iter().any(|link| link.contains(&position));
			assert_eq!(char_format_says_link(text_ctrl, position), is_link, "{path}: EM_GETCHARFORMAT at {position}");
			assert_eq!(tom_says_link(text_ctrl, position), is_link, "{path}: tomLink at {position}");
		}
	}

	fn change(text_ctrl: TextCtrl, clear: &[Range<i64>], mark: &[Range<i64>], path: &str) {
		let places = |ranges: &[Range<i64>]| -> Vec<Range<CtrlPos>> {
			ranges.iter().map(|range| CtrlPos::from_raw(range.start)..CtrlPos::from_raw(range.end)).collect()
		};
		let can_undo = || unsafe { SendMessageW(hwnd(text_ctrl), EM_CANUNDO, None, None) }.0 != 0;
		let (text, could_undo) = (text_ctrl.get_value(), can_undo());
		text_ctrl.set_selection(SELECTION.0, SELECTION.1);
		change_link_marks(ReaderCtrl::new(text_ctrl), &places(clear), &places(mark));
		assert_eq!(text_ctrl.get_value(), text, "{path}: the text is untouched");
		assert_eq!(text_ctrl.get_selection(), SELECTION, "{path}: the selection is untouched");
		assert!(!text_ctrl.is_editable(), "{path}: the control is read-only again");
		assert_eq!(can_undo(), could_undo, "{path}: undo is untouched");
	}

	fn several_at_once(text_ctrl: TextCtrl, font: &RtfBase) {
		let fill = || {
			assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf_for_whole_control(CONTENT, &[], &[], font)));
		};
		let links = [0..5, 6..10, 11..13, 13..15, 21..25];
		fill();
		change(text_ctrl, &[], &links, "several");
		assert_marked(text_ctrl, &links, "several");
		change(text_ctrl, &[0..5, 13..15], from_ref(&(16..20)), "moved");
		assert_marked(text_ctrl, &[6..10, 11..13, 16..20, 21..25], "moved");
		change(text_ctrl, from_ref(&(6..25)), &[], "cleared");
		assert_marked(text_ctrl, &[], "cleared");
		change(text_ctrl, &[], &[LINK], "before a refill");
		fill();
		assert_marked(text_ctrl, &[], "refilled");
	}

	pub fn run(text_ctrl: TextCtrl) {
		text_ctrl.set_value(CONTENT);
		change(text_ctrl, &[], &[LINK], "plain");
		assert_marked(text_ctrl, &[LINK], "plain");
		apply_readability_format_to_ctrl(text_ctrl, 1, 1, 1, 1);
		assert_marked(text_ctrl, &[LINK], "readability");
		let font = font_info(text_ctrl);
		several_at_once(text_ctrl, &font);
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf_for_whole_control("Intro\n", &[], &[], &font)));
		assert_eq!(space_after(text_ctrl, 0), 0, "rtf append: the window starts without the look");
		let base = text_ctrl.get_last_position();
		assert!(append_rtf_into_ctrl(text_ctrl, &build_rtf("Text link Body", &[], &[], &font)));
		assert_eq!(text_ctrl.get_value(), "Intro\nText link Body", "rtf append: the chunk lands after the text");
		let appended = base + 5..base + 9;
		change(text_ctrl, &[], from_ref(&appended), "rtf append");
		assert_marked(text_ctrl, from_ref(&appended), "rtf append");
		let look = ParagraphLook::default().rtf();
		let font = RtfBase { look, ..font };
		assert!(stream_rtf_into_ctrl(text_ctrl, &build_rtf_for_whole_control("Intro\n", &[], &[], &font)));
		assert!(append_rtf_into_ctrl(text_ctrl, &build_rtf("Text link Body\nMore text\n", &[], &[], &font)));
		change(text_ctrl, &[], &[appended], "look");
		for position in [0, base, base + 5, base + 15] {
			assert_eq!(space_after(text_ctrl, position), look.space_after, "look: still there at {position}");
		}
	}

	#[expect(clippy::cast_possible_truncation, reason = "Win32 struct sizes fit a u32")]
	fn space_after(text_ctrl: TextCtrl, position: i64) -> i32 {
		let mut pf = PARAFORMAT2::default();
		pf.Base.cbSize = size_of::<PARAFORMAT2>() as u32;
		text_ctrl.set_selection(position, position);
		unsafe {
			SendMessageW(hwnd(text_ctrl), EM_GETPARAFORMAT, Some(WPARAM(0)), Some(LPARAM(&raw mut pf as isize)));
		}
		pf.dySpaceAfter
	}
}

#[cfg(target_os = "windows")]
mod units {
	use wxdragon::prelude::*;

	use crate::{
		reader_ctrl::ReaderCtrl,
		reader_units::{visual_line_at, word_end},
		text_window::CtrlPos,
	};

	fn pos(raw: i64) -> CtrlPos {
		CtrlPos::from_raw(raw)
	}

	fn words(text_ctrl: ReaderCtrl) {
		text_ctrl.set_value("One two  three\nfour");
		assert_eq!(word_end(text_ctrl, pos(0)), pos(4), "the first word runs to the next word's start");
		assert_eq!(word_end(text_ctrl, pos(4)), pos(9), "a word takes the spaces after it");
		assert_eq!(word_end(text_ctrl, pos(5)), pos(9), "from inside a word, to the next word's start");
	}

	fn lines(text_ctrl: ReaderCtrl) {
		text_ctrl.set_value("Short line\nNext");
		assert_eq!(visual_line_at(text_ctrl, pos(3)), Some((pos(0), pos(11))), "a line up to the next line's start");
		assert_eq!(visual_line_at(text_ctrl, pos(10)), Some((pos(0), pos(11))), "its line break");
		assert_eq!(visual_line_at(text_ctrl, pos(13)), Some((pos(11), pos(15))), "the last line");
		let paragraph = "word ".repeat(200);
		let paragraph_end = i64::try_from(paragraph.len()).unwrap();
		text_ctrl.set_value(&paragraph);
		let first = visual_line_at(text_ctrl, pos(0)).expect("the first line");
		assert_eq!(first.0, pos(0), "the first visual line starts the paragraph");
		assert!(first.1 < pos(paragraph_end), "the paragraph wraps: {first:?}");
		let second = visual_line_at(text_ctrl, first.1).expect("the second line");
		assert_eq!(second.0, first.1, "the second visual line starts where the first ends");
		assert!(second.1 > second.0, "the second visual line holds text: {second:?}");
		assert_eq!(visual_line_at(text_ctrl, second.0 + 2), Some(second), "inside the second line");
	}

	pub fn run(text_ctrl: TextCtrl) {
		let text_ctrl = ReaderCtrl::new(text_ctrl);
		words(text_ctrl);
		lines(text_ctrl);
	}
}

// wxWidgets runs its windows on the main thread; Rust's default test harness uses worker threads.
#[cfg(target_os = "windows")]
fn main() {
	use std::{cell::Cell, rc::Rc};

	use wxdragon::prelude::*;
	let passed = Rc::new(Cell::new(false));
	let passed_for_app = Rc::clone(&passed);
	wxdragon::main(move |_| {
		let frame =
			Frame::builder().with_title("Paperback reader format checks").with_size(Size::new(400, 400)).build();
		let panel = Panel::builder(&frame).build();
		let text_ctrl = TextCtrl::builder(&panel)
			.with_size(Size::new(380, 350))
			.with_style(
				TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::Rich2 | TextCtrlStyle::WordWrap,
			)
			.build();
		paragraph_styles::run(text_ctrl);
		link_marks::run(text_ctrl);
		units::run(text_ctrl);
		passed_for_app.set(true);
		frame.close(true);
		wxdragon::call_after(Box::new(|| app::get_app_instance().unwrap().exit_main_loop()));
	})
	.unwrap();
	assert!(passed.get(), "reader format checks did not complete");
	println!("Passed real RichEdit reader format checks");
}
