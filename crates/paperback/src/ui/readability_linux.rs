//! Margins and spacing on GTK. wxWidgets' GTK text control takes a left indent from a style and leaves out the right indent and the line and paragraph spacing, so these are set on the GTK text view itself. They hold for the whole view, including text added later.

use std::{ffi::c_void, ptr::NonNull};

use wxdragon::prelude::*;

// GTK 3, which wxWidgets already links.
unsafe extern "C" {
	fn gtk_bin_get_child(bin: *mut c_void) -> *mut c_void;
	fn gtk_text_view_set_left_margin(view: *mut c_void, pixels: i32);
	fn gtk_text_view_set_right_margin(view: *mut c_void, pixels: i32);
	fn gtk_text_view_set_top_margin(view: *mut c_void, pixels: i32);
	fn gtk_text_view_set_bottom_margin(view: *mut c_void, pixels: i32);
	fn gtk_text_view_get_pixels_inside_wrap(view: *mut c_void) -> i32;
	fn gtk_text_view_set_pixels_inside_wrap(view: *mut c_void, pixels: i32);
	fn gtk_text_view_get_pixels_below_lines(view: *mut c_void) -> i32;
	fn gtk_text_view_set_pixels_below_lines(view: *mut c_void, pixels: i32);
}

/// wxWidgets' multi-line text control is a `GtkScrolledWindow` around the text view.
fn text_view(text_ctrl: TextCtrl) -> Option<NonNull<c_void>> {
	let scrolled = NonNull::new(text_ctrl.get_handle())?;
	NonNull::new(unsafe { gtk_bin_get_child(scrolled.as_ptr()) })
}

pub fn apply_margins(text_ctrl: TextCtrl, pixels: i32) {
	let Some(view) = text_view(text_ctrl) else { return };
	let view = view.as_ptr();
	unsafe {
		gtk_text_view_set_left_margin(view, pixels);
		gtk_text_view_set_right_margin(view, pixels);
		gtk_text_view_set_top_margin(view, pixels);
		gtk_text_view_set_bottom_margin(view, pixels);
	}
}

/// Space added to the text, in pixels.
#[derive(Clone, Copy)]
pub struct Spacing {
	/// Between a paragraph's lines. GTK has no line height to set, only space to add.
	pub line: Option<i32>,
	/// After each paragraph, on top of the space its lines have.
	pub paragraph: Option<i32>,
}

pub fn apply_spacing(text_ctrl: TextCtrl, spacing: Spacing) {
	let Some(view) = text_view(text_ctrl) else { return };
	let view = view.as_ptr();
	unsafe {
		let old_line = gtk_text_view_get_pixels_inside_wrap(view);
		let old_paragraph = gtk_text_view_get_pixels_below_lines(view) - old_line;
		let line = spacing.line.unwrap_or(old_line);
		gtk_text_view_set_pixels_inside_wrap(view, line);
		gtk_text_view_set_pixels_below_lines(view, line + spacing.paragraph.unwrap_or(old_paragraph));
	}
}
