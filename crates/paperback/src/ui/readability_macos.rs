//! Spacing on macOS, which wxWidgets' Cocoa text control leaves out: its `SetStyle` reads the font, the colours, underlining, and
//! alignment, and nothing else. This sets them on the `NSTextView` itself, across the text it holds and in its typing attributes, so
//! text that goes in later is spaced the same.

use std::ptr;

use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
	NSColor, NSFont, NSFontAttributeName, NSForegroundColorAttributeName, NSKernAttributeName, NSMutableParagraphStyle,
	NSParagraphStyle, NSParagraphStyleAttributeName, NSScrollView, NSTextAlignment, NSTextStorage, NSTextView,
};
use objc2_foundation::{NSMutableCopying, NSNumber, NSRange, NSSize};
use wxdragon::prelude::*;

/// The spacing settings to change; `None` leaves that one as it is.
#[derive(Default)]
pub struct Spacing {
	pub line: Option<i32>,
	pub paragraph: Option<i32>,
	pub letter: Option<i32>,
}

fn text_view(text_ctrl: TextCtrl) -> Option<Retained<NSTextView>> {
	let scroll_view = text_ctrl.get_handle().cast::<NSScrollView>();
	if scroll_view.is_null() {
		return None;
	}
	// wxWidgets' text control is an NSScrollView around an NSTextView, and this runs on the UI thread.
	unsafe { &*scroll_view }.documentView()?.downcast::<NSTextView>().ok()
}

/// The same amounts as on Windows: line spacing as a multiple of the line, paragraph spacing in tenths of a millimetre, which wxWidgets
/// uses there, and letter spacing in twips. Cocoa takes points for both of the last two.
fn line_height_multiple(setting: i32) -> f64 {
	match setting {
		1 => 1.5,
		2 => 2.0,
		_ => 1.0,
	}
}

fn paragraph_spacing_points(setting: i32) -> f64 {
	f64::from(super::readability::paragraph_spacing_tenths_mm(setting)) / 10.0 / 25.4 * 72.0
}

/// Cocoa's points are the same size as the device-independent pixels the other systems take.
pub fn apply_margins(text_ctrl: TextCtrl, side: f64, top: f64) {
	if let Some(view) = text_view(text_ctrl) {
		let inset = NSSize::new(side, top);
		// Setting it lays the whole text out again, even unchanged.
		if view.textContainerInset() != inset {
			view.setTextContainerInset(inset);
		}
	}
}

fn letter_spacing_points(setting: i32) -> f64 {
	match setting {
		1 => 1.0,
		2 => 2.0,
		_ => 0.0,
	}
}

pub fn apply_spacing(text_ctrl: TextCtrl, spacing: &Spacing) {
	let Some(view) = text_view(text_ctrl) else {
		return;
	};
	let Some(storage) = (unsafe { view.textStorage() }) else {
		return;
	};
	let typing = view.typingAttributes().mutableCopy();
	let whole = NSRange::new(0, storage.length());
	storage.beginEditing();
	if spacing.line.is_some() || spacing.paragraph.is_some() {
		// Each run keeps the rest of its own style, such as the space a picture holds above its paragraph or a centred caption.
		let adjusted = |style: &NSParagraphStyle| {
			let style: Retained<NSMutableParagraphStyle> = style.mutableCopy();
			if let Some(line) = spacing.line {
				style.setLineHeightMultiple(line_height_multiple(line));
			}
			if let Some(paragraph) = spacing.paragraph {
				style.setParagraphSpacing(paragraph_spacing_points(paragraph));
			}
			style
		};
		let plain = || {
			let style: Retained<NSMutableParagraphStyle> = NSParagraphStyle::defaultParagraphStyle().mutableCopy();
			style.setAlignment(view.alignment());
			style
		};
		let typing_style = typing
			.objectForKey(unsafe { NSParagraphStyleAttributeName })
			.and_then(|style| style.downcast::<NSParagraphStyle>().ok())
			.map_or_else(|| adjusted(&plain()), |style| adjusted(&style));
		let value: &AnyObject = &typing_style;
		unsafe { typing.insert(NSParagraphStyleAttributeName, value) };
		let mut index = 0;
		while index < whole.length {
			let mut run = NSRange::new(index, 0);
			let existing =
				unsafe { storage.attribute_atIndex_effectiveRange(NSParagraphStyleAttributeName, index, &raw mut run) }
					.and_then(|style| style.downcast::<NSParagraphStyle>().ok());
			let style = existing.map_or_else(|| adjusted(&plain()), |style| adjusted(&style));
			let value: &AnyObject = &style;
			unsafe { storage.addAttribute_value_range(NSParagraphStyleAttributeName, value, run) };
			index = run.location + run.length.max(1);
		}
	}
	if let Some(letter) = spacing.letter {
		let points = letter_spacing_points(letter);
		unsafe {
			if points == 0.0 {
				storage.removeAttribute_range(NSKernAttributeName, whole);
				typing.removeObjectForKey(NSKernAttributeName);
			} else {
				let kern = NSNumber::new_f64(points);
				let value: &AnyObject = &kern;
				storage.addAttribute_value_range(NSKernAttributeName, value, whole);
				typing.insert(NSKernAttributeName, value);
			}
		}
	}
	storage.endEditing();
	unsafe { view.setTypingAttributes(&typing) };
}

fn storage_range(storage: &NSTextStorage, start: i64, end: i64) -> Option<NSRange> {
	let start = usize::try_from(start).ok()?;
	let end = usize::try_from(end).ok()?.min(storage.length());
	(start < end).then(|| NSRange::new(start, end - start))
}

/// Holds `points` of space above the paragraph from `start` to `end`, for a picture drawn there, and centres it if `centred`. For
/// the first paragraph, which gets no space above it, `first_line_text` is the height of the text on its line, and the line is made
/// that much taller than `points`.
pub fn hold_space_above(
	text_ctrl: TextCtrl,
	start: i64,
	end: i64,
	points: f64,
	first_line_text: Option<f64>,
	centred: bool,
) {
	let Some(view) = text_view(text_ctrl) else { return };
	let Some(storage) = (unsafe { view.textStorage() }) else { return };
	// An empty paragraph still has its line break to carry the style.
	let Some(range) = storage_range(&storage, start, end.max(start + 1)) else { return };
	let existing = unsafe {
		storage.attribute_atIndex_effectiveRange(NSParagraphStyleAttributeName, range.location, ptr::null_mut())
	}
	.and_then(|style| style.downcast::<NSParagraphStyle>().ok())
	.unwrap_or_else(NSParagraphStyle::defaultParagraphStyle);
	let style: Retained<NSMutableParagraphStyle> = existing.mutableCopy();
	match first_line_text {
		Some(text) => style.setMinimumLineHeight(points + text),
		None => style.setParagraphSpacingBefore(points),
	}
	if centred {
		style.setAlignment(NSTextAlignment::Center);
	}
	let value: &AnyObject = &style;
	unsafe { storage.addAttribute_value_range(NSParagraphStyleAttributeName, value, range) };
}

/// Leaves text in place, for a screen reader and for copying, but draws nothing for it and gives it almost no width.
pub fn hide_text(text_ctrl: TextCtrl, start: i64, end: i64) {
	let Some(view) = text_view(text_ctrl) else { return };
	let Some(storage) = (unsafe { view.textStorage() }) else { return };
	let Some(range) = storage_range(&storage, start, end) else { return };
	let clear = NSColor::clearColor();
	// So small that the hidden text takes no width a reader could see, which at a whole point left a gap before a paragraph's first word.
	let tiny = NSFont::systemFontOfSize(0.01);
	let (clear, tiny): (&AnyObject, &AnyObject) = (&clear, &tiny);
	storage.beginEditing();
	unsafe {
		storage.addAttribute_value_range(NSForegroundColorAttributeName, clear, range);
		storage.addAttribute_value_range(NSFontAttributeName, tiny, range);
	}
	storage.endEditing();
}

pub fn reading_view(text_ctrl: TextCtrl) -> Option<Retained<NSTextView>> {
	text_view(text_ctrl)
}
