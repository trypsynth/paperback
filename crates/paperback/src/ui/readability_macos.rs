//! Spacing on macOS, which wxWidgets' Cocoa text control leaves out: its `SetStyle` reads the font, the colours, underlining, and
//! alignment, and nothing else. This sets them on the `NSTextView` itself, across the text it holds and in its typing attributes, so
//! text that goes in later is spaced the same.

use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
	NSKernAttributeName, NSMutableParagraphStyle, NSParagraphStyle, NSParagraphStyleAttributeName, NSScrollView,
	NSTextView,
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
pub fn apply_margins(text_ctrl: TextCtrl, points: f64) {
	if let Some(view) = text_view(text_ctrl) {
		view.setTextContainerInset(NSSize::new(points, points * 0.75));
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
		// Start from the style already in use, so one setting changes without undoing the other, or the alignment.
		let current = typing
			.objectForKey(unsafe { NSParagraphStyleAttributeName })
			.and_then(|style| style.downcast::<NSParagraphStyle>().ok())
			.unwrap_or_else(NSParagraphStyle::defaultParagraphStyle);
		let style: Retained<NSMutableParagraphStyle> = current.mutableCopy();
		style.setAlignment(view.alignment());
		if let Some(line) = spacing.line {
			style.setLineHeightMultiple(line_height_multiple(line));
		}
		if let Some(paragraph) = spacing.paragraph {
			style.setParagraphSpacing(paragraph_spacing_points(paragraph));
		}
		let value: &AnyObject = &style;
		unsafe {
			storage.addAttribute_value_range(NSParagraphStyleAttributeName, value, whole);
			typing.insert(NSParagraphStyleAttributeName, value);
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
