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
use wxdragon::{prelude::*, widgets::textctrl::TextAttr};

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
	let held: Vec<Held> = slice
		.pictures
		.iter()
		.filter_map(|picture| {
			let bytes = session.picture_bytes(&picture.source).ok()?;
			let (width, height) = picture_size(&bytes)?;
			if width < MIN_SIDE || height < MIN_SIDE {
				return None;
			}
			let (width, height) = drawn_size(width, height);
			Some(Held { place: picture.clone(), width, height, bytes: bytes.into() })
		})
		.collect();
	let mut placed = Vec::with_capacity(held.len());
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
		format_paragraph(text_ctrl, paragraph, top, &place);
	}
	tracing::debug!(pictures = placed.len(), ms = started.elapsed().as_millis(), "laid out the pictures");
	#[cfg(target_os = "windows")]
	super::pictures_windows::register(text_ctrl, placed, appended);
	#[cfg(target_os = "macos")]
	super::pictures_macos::register(text_ctrl, placed, appended);
	#[cfg(not(any(target_os = "windows", target_os = "macos")))]
	let _ = (placed, appended);
}

/// Lets go of a reading control's pictures before the control is destroyed.
pub fn forget(text_ctrl: ReaderCtrl) {
	#[cfg(target_os = "macos")]
	super::pictures_macos::forget(text_ctrl);
	#[cfg(not(target_os = "macos"))]
	let _ = text_ctrl;
}

#[cfg_attr(
	target_os = "windows",
	expect(clippy::cast_possible_truncation, reason = "spacing in tenths of a millimetre fits an i32")
)]
/// Holds `height` above the paragraph, hides its placeholders, and makes a description on a line of its own a caption.
fn format_paragraph(text_ctrl: ReaderCtrl, pictures: &[Held], height: f64, place: &impl Fn(DocPos) -> CtrlPos) {
	let first = &pictures[0].place;
	let (paragraph_start, paragraph_end) = (place(first.paragraph_start), place(first.paragraph_end));
	let caption = pictures.iter().find_map(|picture| {
		picture.place.caption.filter(|_| picture.place.is_own_paragraph()).map(|c| (&picture.place, c))
	});
	let base = text_ctrl.get_font();
	if let (Some((_, (caption_start, caption_end))), Some(base)) = (caption, &base)
		&& let Some(font) = Font::new_with_details(
			// A tenth smaller, at least a point smaller.
			(base.get_point_size() - (base.get_point_size() / 10).max(1)).max(1),
			base.get_family().as_i32(),
			FontStyle::Italic.as_i32(),
			base.get_weight().as_i32(),
			false,
			&base.get_face_name(),
		) {
		let mut attr = TextAttr::new();
		attr.set_font(&font);
		// Centred, as wxWidgets numbers its alignments. The Mac's text control would centre the whole view, so there the caption's
		// paragraph style centres it instead.
		#[cfg(not(target_os = "macos"))]
		attr.set_alignment(2);
		text_ctrl.set_style(place(caption_start), place(caption_end), &attr);
	}
	let hidden: Vec<(CtrlPos, CtrlPos)> = pictures
		.iter()
		.flat_map(|picture| {
			let (start, end) = (place(picture.place.start), place(picture.place.end));
			// A description stays: on a line of its own as the caption, and inside a paragraph as part of its text, where it is often
			// the letter a drop cap draws, as in "[Image: M]R. BENNET".
			match picture.place.caption {
				Some((caption_start, caption_end)) => vec![(start, place(caption_start)), (place(caption_end), end)],
				None => vec![(start, end)],
			}
		})
		.collect();
	#[cfg(target_os = "windows")]
	{
		let mut attr = TextAttr::new();
		// About 2.65 tenths of a millimetre to a device-independent pixel, which is 1/96 of an inch.
		attr.set_paragraph_spacing_before((height * 2.6458).round() as i32);
		text_ctrl.set_style(paragraph_start, paragraph_end.max(paragraph_start + 1), &attr);
		if let Some(base) = &base
			&& let Some(tiny) = Font::new_with_details(
				1,
				base.get_family().as_i32(),
				base.get_style().as_i32(),
				base.get_weight().as_i32(),
				false,
				&base.get_face_name(),
			) {
			let mut attr = TextAttr::new();
			attr.set_font(&tiny);
			attr.set_text_colour(text_ctrl.get_background_color());
			for (start, end) in hidden {
				text_ctrl.set_style(start, end, &attr);
			}
		}
	}
	#[cfg(target_os = "macos")]
	{
		// The Mac gives a book's first paragraph no space above it, so there its line is made tall enough to hold the pictures above
		// whatever text it shows, a caption's or none.
		let caption_height = match (caption, &base) {
			(Some(_), Some(base)) => f64::from(base.get_point_size()) * 1.25,
			_ => 0.0,
		};
		super::readability_macos::hold_space_above(
			text_ctrl.widget(),
			paragraph_start.get(),
			paragraph_end.get(),
			height,
			(paragraph_start.get() == 0).then_some(caption_height),
			caption.is_some(),
		);
		for (start, end) in hidden {
			super::readability_macos::hide_text(text_ctrl.widget(), start.get(), end.get());
		}
	}
	#[cfg(not(any(target_os = "windows", target_os = "macos")))]
	let _ = (paragraph_start, paragraph_end, height, hidden);
}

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
