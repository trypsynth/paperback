use std::{
	sync::atomic::{AtomicBool, Ordering},
	time::Instant,
};

use paperback_core::{
	document::{DocLen, DocPos},
	session::{DocumentSession, WindowSlice},
};
use wxdragon::{prelude::*, widgets::textctrl::TextAttr};

#[cfg(target_os = "macos")]
use super::link_format_macos::apply_link_marks;
#[cfg(not(target_os = "windows"))]
use super::readability::apply_paragraph_look_to_range;
#[cfg(target_os = "windows")]
use super::reader_ctrl::ctrl_len;
use super::{
	document_manager::DocumentTab,
	pictures,
	readability::{
		ParagraphLook, ReadabilityStyle, apply_bg_color_to_ctrl, apply_foreground_color_to_ctrl, apply_margins,
		apply_readability_format_to_ctrl, build_font_from_readability,
	},
	reader_ctrl::ReaderCtrl,
};
#[cfg(target_os = "windows")]
use super::{
	paragraph_format::apply_paragraph_formats,
	rtf_stream::{append_rtf_into_ctrl, stream_rtf_into_ctrl},
};
#[cfg(target_os = "windows")]
use crate::rtf::{RtfBase, build_rtf, build_rtf_for_whole_control, sanitize_for_rich_edit};
use crate::{
	text_format::{FormatSegment, heading_point_size, merge_formatting_markers},
	text_window::{self, CtrlPos, TextWindow},
};

pub(super) fn fill_text_ctrl(text_ctrl: ReaderCtrl, content: &str) {
	text_ctrl.set_value(content);
}

pub(super) fn load_window_into_ctrl(
	text_ctrl: ReaderCtrl,
	session: &DocumentSession,
	target_pos: DocPos,
	doc_len: DocLen,
	look: ParagraphLook,
) -> (TextWindow, WindowSlice) {
	let slice = if text_window::should_use_whole_document(doc_len) {
		session.get_window(DocPos::ZERO, doc_len.as_pos())
	} else {
		let (raw_start, raw_end) = text_window::target_window_bounds(target_pos, doc_len);
		session.get_window(raw_start, raw_end)
	};
	let window = TextWindow::of(&slice);
	fill_text_ctrl_with_formatting(text_ctrl, &slice, &window, look);
	(window, slice)
}

pub fn reload_window_around(tab: &mut DocumentTab, doc_offset: DocPos, reason: &'static str) {
	let doc_len = tab.session.document_len();
	let (from_start, from_end) = (tab.window.start(), tab.window.end());
	let started = Instant::now();
	#[cfg(target_os = "windows")]
	tab.unmark_links();
	let (window, slice) = load_window_into_ctrl(tab.text_ctrl, &tab.session, doc_offset, doc_len, tab.look.get());
	tab.window = window;
	pictures::show(tab.text_ctrl, &tab.session, &slice, &tab.window, false);
	let elapsed_ms = started.elapsed().as_millis();
	// Moving the loaded start is what can lose a screen reader's place mid Say-All, so every move is logged with the path that caused it.
	if from_start != tab.window.start() {
		tracing::info!(
			reason,
			caret = doc_offset.get(),
			from_start = from_start.get(),
			from_end = from_end.get(),
			to_start = tab.window.start().get(),
			to_end = tab.window.end().get(),
			doc_len = doc_len.get(),
			elapsed_ms,
			"loaded window start moved"
		);
	}
}

/// Returns false if the append did not complete, so the caller rebuilds rather than trusting a control left part-way through a chunk.
pub(super) fn append_slice_to_ctrl(
	text_ctrl: ReaderCtrl,
	session: &DocumentSession,
	slice: &WindowSlice,
	window: &TextWindow,
	look: ParagraphLook,
) -> bool {
	let appended = append_formatted_slice(text_ctrl, slice, window, look);
	if appended {
		pictures::show(text_ctrl, session, slice, window, true);
		#[cfg(target_os = "windows")]
		super::document_manager::mark_links_soon(text_ctrl);
		#[cfg(target_os = "macos")]
		mark_links(text_ctrl, slice, window);
	}
	appended
}

#[cfg(target_os = "windows")]
fn append_formatted_slice(
	text_ctrl: ReaderCtrl,
	slice: &WindowSlice,
	_window: &TextWindow,
	look: ParagraphLook,
) -> bool {
	let Some(base) = rtf_base(text_ctrl, look) else {
		return false;
	};
	let segments = merge_formatting_markers(&slice.markers, &slice.paragraphs);
	let rtf = build_rtf(&sanitize_for_rich_edit(&slice.text), &segments, &slice.paragraphs, &base);
	let appended = append_rtf_into_ctrl(text_ctrl.widget(), &rtf);
	if !appended {
		tracing::warn!("RTF append did not complete");
	}
	appended
}

#[cfg(not(target_os = "windows"))]
fn append_formatted_slice(
	text_ctrl: ReaderCtrl,
	slice: &WindowSlice,
	window: &TextWindow,
	look: ParagraphLook,
) -> bool {
	let content = slice.text.as_str();
	let segments = merge_formatting_markers(&slice.markers, &slice.paragraphs);
	// wxWidgets leaves the caret at the end of what it appended, where the timer that called this sees it at the loaded end and appends again, until a forward read lands on the book's last line.
	let (sel_start, sel_end) = text_ctrl.get_selection();
	let base = text_ctrl.get_last_position();
	text_ctrl.append_text(content);
	text_ctrl.set_selection(sel_start, sel_end);
	if text_ctrl.get_last_position() <= base {
		return false;
	}
	let place = |offset: DocPos| window.to_local(slice.start + offset.from_start());
	apply_formatting_markers_to_ctrl_from_segments(text_ctrl, &segments, place);
	apply_paragraph_look_to_range(text_ctrl.widget(), look, base.get(), text_ctrl.get_last_position().get());
	true
}

#[cfg(target_os = "windows")]
fn rtf_base(text_ctrl: ReaderCtrl, look: ParagraphLook) -> Option<RtfBase> {
	let font = text_ctrl.get_font()?;
	Some(RtfBase { face_name: font.get_face_name(), point_size: font.get_point_size(), look: look.rtf() })
}

/// Whether links in the text are marked, which is what makes a screen reader say "link" on them. Unmarked ones are still found, listed and followed.
static MARK_LINKS: AtomicBool = AtomicBool::new(true);

pub fn set_link_marking(on: bool) {
	MARK_LINKS.store(on, Ordering::Relaxed);
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub(super) fn marks_links() -> bool {
	MARK_LINKS.load(Ordering::Relaxed)
}

#[cfg(target_os = "macos")]
fn mark_links(text_ctrl: ReaderCtrl, slice: &WindowSlice, window: &TextWindow) {
	if !marks_links() {
		return;
	}
	let started = Instant::now();
	apply_link_marks(text_ctrl, |offset: DocPos| window.to_local(slice.start + offset.from_start()), &slice.markers);
	tracing::debug!(links_ms = started.elapsed().as_millis(), "marked links in the reading control");
}

/// The font goes on before the fill, which reads it back for the RTF font table.
pub(super) fn style_and_fill(
	text_ctrl: ReaderCtrl,
	session: &DocumentSession,
	slice: &WindowSlice,
	window: &TextWindow,
	style: &ReadabilityStyle,
) {
	if let Some(font) = build_font_from_readability(&style.rf) {
		text_ctrl.set_font(&font);
	}
	apply_margins(text_ctrl.widget());
	apply_foreground_color_to_ctrl(text_ctrl.widget(), style.rf.color);
	apply_bg_color_to_ctrl(text_ctrl.widget(), style.bg_color);
	fill_text_ctrl_with_formatting(text_ctrl, slice, window, ParagraphLook::of(style));
	pictures::show(text_ctrl, session, slice, window, false);
}

fn fill_text_ctrl_with_formatting(
	text_ctrl: ReaderCtrl,
	slice: &WindowSlice,
	window: &TextWindow,
	look: ParagraphLook,
) {
	fill_formatted(text_ctrl, slice, window, look);
	#[cfg(target_os = "windows")]
	super::document_manager::mark_links_soon(text_ctrl);
	#[cfg(target_os = "macos")]
	mark_links(text_ctrl, slice, window);
}

fn fill_formatted(text_ctrl: ReaderCtrl, slice: &WindowSlice, window: &TextWindow, look: ParagraphLook) {
	let content = slice.text.as_str();
	let segments = merge_formatting_markers(&slice.markers, &slice.paragraphs);
	// Setting the look or any formatting on text already in the control costs far more than writing it into RTF (#920, #1211, #1456).
	#[cfg(target_os = "windows")]
	if let Some(base) = rtf_base(text_ctrl, look) {
		let started = Instant::now();
		// RichEdit does not always store exactly what it is handed, so everything below compares against this rather than `content`.
		let expected = sanitize_for_rich_edit(content);
		let rtf = build_rtf_for_whole_control(&expected, &segments, &slice.paragraphs, &base);
		if stream_rtf_into_ctrl(text_ctrl.widget(), &rtf) {
			if text_ctrl.get_value() == *expected {
				tracing::debug!(
					chars = content.len(),
					paragraphs = slice.paragraphs.len(),
					spans = segments.len(),
					rtf_ms = started.elapsed().as_millis(),
					"filled the reading control through RTF"
				);
				return;
			}
			// RichEdit makes same-width substitutions of its own (U+2028 to a vertical tab, U+FDD0..=U+FDEF to spaces) that are only cosmetic; a length change would break every offset, and unparsed RTF stored as text is always far longer.
			let expected_len = ctrl_len(&expected);
			let stored_len = text_ctrl.get_last_position();
			if stored_len == expected_len {
				tracing::debug!(
					expected_len = expected_len.get(),
					"RTF round-trip was substituted but not resized; keeping it"
				);
				return;
			}
			tracing::warn!(
				stored_len = stored_len.get(),
				expected_len = expected_len.get(),
				"RTF fast path changed the content's length; falling back"
			);
		} else {
			tracing::warn!("RTF stream-in did not complete; falling back");
		}
	}
	let started = Instant::now();
	let apply_look = || {
		apply_readability_format_to_ctrl(
			text_ctrl.widget(),
			look.line_spacing,
			look.paragraph_spacing,
			look.letter_spacing,
			look.alignment,
		);
	};
	// On Windows the text takes the look of the emptied control, which saves laying it all out again.
	#[cfg(target_os = "windows")]
	{
		fill_text_ctrl(text_ctrl, "");
		apply_look();
	}
	#[cfg(target_os = "windows")]
	let content = &sanitize_for_rich_edit(content);
	fill_text_ctrl(text_ctrl, content);
	let fill_ms = started.elapsed().as_millis();
	let place = |offset: DocPos| window.to_local(slice.start + offset.from_start());
	let started = Instant::now();
	#[cfg(target_os = "windows")]
	apply_paragraph_formats(text_ctrl, place, &slice.paragraphs);
	let paragraphs_ms = started.elapsed().as_millis();
	let started = Instant::now();
	apply_formatting_markers_to_ctrl_from_segments(text_ctrl, &segments, place);
	#[cfg(not(target_os = "windows"))]
	apply_look();
	let spans_ms = started.elapsed().as_millis();
	tracing::debug!(
		chars = slice.text.len(),
		paragraphs = slice.paragraphs.len(),
		spans = segments.len(),
		fill_ms,
		paragraphs_ms,
		spans_ms,
		"filled the reading control"
	);
}

fn apply_formatting_markers_to_ctrl_from_segments(
	text_ctrl: ReaderCtrl,
	segments: &[FormatSegment],
	place: impl Fn(DocPos) -> CtrlPos,
) {
	if segments.is_empty() {
		return;
	}
	let base_font = text_ctrl.get_font();
	text_ctrl.freeze();
	for seg in segments {
		let mut attr = TextAttr::new();
		let bold = seg.bold || seg.heading.is_some();
		if let Some(base) = &base_font {
			let style = if seg.italic { FontStyle::Italic } else { base.get_style() };
			let weight = if bold { FontWeight::Bold } else { base.get_weight() };
			let underlined = seg.underline || base.is_underlined();
			let base_size = base.get_point_size();
			let point_size = seg.heading.map_or(base_size, |level| heading_point_size(base_size, level));
			if let Some(mut font) = Font::new_with_details(
				point_size,
				base.get_family().as_i32(),
				style.as_i32(),
				weight.as_i32(),
				underlined,
				&base.get_face_name(),
			) {
				if base.is_strikethrough() {
					font.set_strikethrough(true);
				}
				let encoding = base.get_encoding();
				if encoding != 0 {
					font.set_encoding(encoding);
				}
				attr.set_font(&font);
			}
		} else {
			if bold {
				attr.set_font_weight(FontWeight::Bold);
			}
			if seg.italic {
				attr.set_font_style(FontStyle::Italic);
			}
			if seg.underline {
				attr.set_font_underlined(true);
			}
		}
		text_ctrl.set_style(place(seg.start), place(seg.end), &attr);
	}
	text_ctrl.thaw();
}
