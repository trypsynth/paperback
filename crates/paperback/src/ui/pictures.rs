//! Pictures drawn into the reading view. A picture's placeholder, such as "[Image: a cat]", stays in the text as it always was, so
//! a screen reader reads the same text and no position in the book moves. Its paragraph holds space above it, as tall as the
//! picture, and the picture is drawn into that space. The placeholder is hidden, apart from a description on a line of its own,
//! which is left as a small centred caption under the picture.
//!
//! Windows paints the pictures after the control paints its text, and the Mac places an image view in the text view for each one.
//! Linux keeps the placeholder text for now.

use std::{rc::Rc, time::Instant};

use paperback_core::{
	document::DocPos,
	ocr::picture_size,
	session::{DocumentSession, PicturePlace, WindowSlice},
};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use wxdragon::prelude::*;
#[cfg(target_os = "macos")]
use wxdragon::widgets::textctrl::TextAttr;

use crate::{
	text_window::{CtrlPos, TextWindow},
	ui::reader_ctrl::ReaderCtrl,
};

/// The largest a picture is drawn, in device-independent pixels; a smaller one is drawn at its own size.
const MAX_WIDTH: f64 = 560.0;
const MAX_HEIGHT: f64 = 480.0;
/// Space above each picture, between it and the text before.
const GAP: f64 = 10.0;
/// Smaller than this either way, a picture is a rule or a spacer, and its placeholder is left as it is.
const MIN_SIDE: u32 = 8;

/// One picture, placed in the space its paragraph holds above it.
#[cfg_attr(
	not(any(target_os = "windows", target_os = "macos")),
	expect(dead_code, reason = "Linux doesn't draw pictures yet")
)]
pub struct Placed {
	/// The first character of the paragraph the picture is drawn above.
	pub paragraph: CtrlPos,
	/// From the top of the space the paragraph holds, in device-independent pixels.
	pub top: f64,
	pub width: f64,
	pub height: f64,
	pub bytes: Rc<[u8]>,
}

/// The pictures above one paragraph.
struct Held {
	place: PicturePlace,
	width: f64,
	height: f64,
	bytes: Rc<[u8]>,
}

/// The size a picture of `width` by `height` pixels is drawn at, in device-independent pixels.
fn drawn_size(width: u32, height: u32) -> (f64, f64) {
	let (width, height) = (f64::from(width), f64::from(height));
	let scale = (MAX_WIDTH / width).min(MAX_HEIGHT / height).min(1.0);
	((width * scale).round(), (height * scale).round())
}

/// Draws the pictures in `slice`, which was just loaded into `text_ctrl`: all of its text, or with `appended`, the end of it.
pub fn show(
	text_ctrl: ReaderCtrl,
	session: &DocumentSession,
	slice: &WindowSlice,
	window: &TextWindow,
	appended: bool,
) {
	if !cfg!(any(target_os = "windows", target_os = "macos")) {
		return;
	}
	let started = Instant::now();
	let place = |offset: DocPos| window.to_local(slice.start + offset.from_start());
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	space_above_headings(text_ctrl, slice, &place);
	let sources: Vec<&str> = slice.pictures.iter().map(|picture| picture.source.as_str()).collect();
	let held: Vec<Held> = slice
		.pictures
		.iter()
		.zip(session.pictures_bytes(&sources))
		.filter_map(|(picture, bytes)| {
			let bytes = bytes.ok()?;
			let (width, height) = picture_size(&bytes)?;
			if width < MIN_SIDE || height < MIN_SIDE {
				return None;
			}
			let (width, height) = drawn_size(width, height);
			Some(Held { place: picture.clone(), width, height, bytes: bytes.into() })
		})
		.collect();
	let mut placed = Vec::with_capacity(held.len());
	let mut formats = Vec::new();
	for paragraph in held.chunk_by(|a, b| a.place.paragraph_start == b.place.paragraph_start) {
		let first = &paragraph[0].place;
		let mut top = 0.0;
		for picture in paragraph {
			top += GAP;
			placed.push(Placed {
				paragraph: place(first.paragraph_start),
				top,
				width: picture.width,
				height: picture.height,
				bytes: Rc::clone(&picture.bytes),
			});
			top += picture.height;
		}
		formats.push(formatting(paragraph, top, &place));
	}
	apply_formatting(text_ctrl, &formats);
	tracing::debug!(pictures = placed.len(), ms = started.elapsed().as_millis(), "laid out the pictures");
	#[cfg(target_os = "windows")]
	super::pictures_windows::register(text_ctrl, placed, appended);
	#[cfg(target_os = "macos")]
	super::pictures_macos::register(text_ctrl, placed, appended);
	#[cfg(not(any(target_os = "windows", target_os = "macos")))]
	let _ = (placed, appended);
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
/// How much space a heading of this level holds above itself, as a share of the text's point size: a chapter title stands well clear of the text before it, and a minor heading less so.
fn heading_space(level: u8) -> f64 {
	match level {
		1 => 1.5,
		2 => 1.25,
		3 => 1.0,
		_ => 0.75,
	}
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
/// Headings were drawn only larger and bold, which a sighted reader could take for a line of the text. This goes with the pictures because both hold space above a paragraph, and setting the spacing or alignment of the whole text takes that space back, after which both are laid out again.
fn space_above_headings(text_ctrl: ReaderCtrl, slice: &WindowSlice, place: &impl Fn(DocPos) -> CtrlPos) {
	let base = f64::from(text_ctrl.get_font().map_or(12, |font| font.get_point_size()));
	let headings: Vec<(CtrlPos, CtrlPos, f64)> = slice
		.paragraphs
		.iter()
		.filter_map(|paragraph| {
			Some((place(paragraph.start), place(paragraph.end), base * heading_space(paragraph.heading_level?)))
		})
		.collect();
	if headings.is_empty() {
		return;
	}
	#[cfg(target_os = "windows")]
	super::paragraph_format::space_above(text_ctrl, &headings);
	#[cfg(target_os = "macos")]
	for &(start, end, points) in &headings {
		super::readability_macos::hold_space_above(text_ctrl.widget(), start.get(), end.get(), points, None, false);
	}
}

/// Lets go of a reading control's pictures before the control is destroyed.
pub fn forget(text_ctrl: ReaderCtrl) {
	#[cfg(target_os = "macos")]
	super::pictures_macos::forget(text_ctrl);
	#[cfg(not(target_os = "macos"))]
	let _ = text_ctrl;
}

/// What a paragraph with pictures above it needs from the text: positions in the control.
#[cfg_attr(
	not(any(target_os = "windows", target_os = "macos")),
	expect(dead_code, reason = "Linux doesn't draw pictures yet")
)]
pub struct Formatting {
	pub paragraph_start: CtrlPos,
	pub paragraph_end: CtrlPos,
	/// The space it holds above itself, in device-independent pixels.
	pub height: f64,
	/// A description on a line of its own, drawn as a small centred caption.
	pub caption: Option<(CtrlPos, CtrlPos)>,
	/// The placeholder text that is kept but not drawn.
	pub hidden: Vec<(CtrlPos, CtrlPos)>,
}

fn formatting(pictures: &[Held], height: f64, place: &impl Fn(DocPos) -> CtrlPos) -> Formatting {
	let first = &pictures[0].place;
	let caption = pictures
		.iter()
		.find_map(|picture| picture.place.caption.filter(|_| picture.place.is_own_paragraph()))
		.map(|(start, end)| (place(start), place(end)));
	let hidden = pictures
		.iter()
		.flat_map(|picture| {
			let (start, end) = (place(picture.place.start), place(picture.place.hidden_end));
			// A description stays: on a line of its own as the caption, and inside a paragraph as part of its text, where it is often
			// the letter a drop cap draws, as in "[Image: M]R. BENNET".
			match picture.place.caption {
				Some((caption_start, caption_end)) => vec![(start, place(caption_start)), (place(caption_end), end)],
				None => vec![(start, end)],
			}
		})
		.collect();
	Formatting {
		paragraph_start: place(first.paragraph_start),
		paragraph_end: place(first.paragraph_end),
		height,
		caption,
		hidden,
	}
}

/// A caption's size: a tenth smaller than the text, and at least a point smaller.
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub fn caption_point_size(base: i32) -> i32 {
	(base - (base / 10).max(1)).max(1)
}

#[cfg(target_os = "macos")]
fn apply_formatting(text_ctrl: ReaderCtrl, paragraphs: &[Formatting]) {
	let base = text_ctrl.get_font();
	for paragraph in paragraphs {
		if let (Some((caption_start, caption_end)), Some(base)) = (paragraph.caption, &base)
			&& let Some(font) = Font::new_with_details(
				caption_point_size(base.get_point_size()),
				base.get_family().as_i32(),
				FontStyle::Italic.as_i32(),
				base.get_weight().as_i32(),
				false,
				&base.get_face_name(),
			) {
			let mut attr = TextAttr::new();
			attr.set_font(&font);
			text_ctrl.set_style(caption_start, caption_end, &attr);
		}
		// The Mac gives a book's first paragraph no space above it, so there its line is made tall enough to hold the pictures above
		// whatever text it shows, a caption's or none.
		let caption_height = match (paragraph.caption, &base) {
			(Some(_), Some(base)) => f64::from(base.get_point_size()) * 1.25,
			_ => 0.0,
		};
		super::readability_macos::hold_space_above(
			text_ctrl.widget(),
			paragraph.paragraph_start.get(),
			paragraph.paragraph_end.get(),
			paragraph.height,
			(paragraph.paragraph_start.get() == 0).then_some(caption_height),
			paragraph.caption.is_some(),
		);
		for &(start, end) in &paragraph.hidden {
			super::readability_macos::hide_text(text_ctrl.widget(), start.get(), end.get());
		}
	}
}

#[cfg(target_os = "windows")]
fn apply_formatting(text_ctrl: ReaderCtrl, paragraphs: &[Formatting]) {
	super::pictures_windows::format(text_ctrl, paragraphs);
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn apply_formatting(_text_ctrl: ReaderCtrl, _paragraphs: &[Formatting]) {}

#[cfg(test)]
mod tests {
	use super::drawn_size;

	#[test]
	fn a_small_picture_keeps_its_size_and_a_large_one_fits() {
		assert_eq!(drawn_size(200, 100), (200.0, 100.0));
		assert_eq!(drawn_size(1120, 600), (560.0, 300.0));
		assert_eq!(drawn_size(600, 1920), (150.0, 480.0));
	}
}
