//! Windows paints each picture after the reading control has painted its text, into the space its paragraph holds above it. `RichEdit`
//! also draws outside its paint message, as it scrolls and as the selection changes, so the pictures are painted again after each
//! message that can do that. Each is decoded the first time it comes on screen.

use std::{cell::RefCell, collections::HashMap, ffi::c_void};

use paperback_core::{
	ocr::decode_image,
	reading::{is_ink_on_transparent, lighten_ink},
};
use windows::{
	Win32::{
		Foundation::{HWND, LPARAM, LRESULT, POINTL, RECT, WPARAM},
		Graphics::Gdi::{
			BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetDC, HALFTONE, InvalidateRect, ReleaseDC, SRCCOPY,
			SetStretchBltMode, StretchDIBits,
		},
		UI::{
			Controls::{
				EM_LINESCROLL, EM_POSFROMCHAR, EM_SCROLL, EM_SCROLLCARET, EM_SETSEL,
				RichEdit::{EM_EXSETSEL, ITextDocument, tomAlignCenter, tomTrue},
			},
			Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
			WindowsAndMessaging::{
				GetClientRect, SendMessageW, WM_CHAR, WM_HSCROLL, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS, WM_LBUTTONDBLCLK,
				WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY, WM_PAINT, WM_SETFOCUS,
				WM_SIZE, WM_TIMER, WM_VSCROLL,
			},
		},
	},
	core::Result,
};
use wxdragon::prelude::*;

use super::{
	paragraph_format::change_text_document,
	pictures::{Formatting, Placed, caption_point_size},
	readability::MARGIN_DIP,
	reader_ctrl::ReaderCtrl,
};
use crate::text_window::CtrlPos;

const SUBCLASS_ID: usize = 0x5049_4354;
/// The left mouse button, in a mouse message's key flags.
const MK_LBUTTON: usize = 1;

struct Bitmap {
	width: i32,
	height: i32,
	bgr: Vec<u8>,
}

struct Picture {
	placed: Placed,
	bitmap: Decoded,
}

enum Decoded {
	NotYet,
	Ready(Bitmap),
	Failed,
}

struct Shown {
	pictures: Vec<Picture>,
	/// Pixels to a device-independent pixel.
	scale: f64,
	/// What a transparent part of a picture is drawn over.
	background: [u8; 3],
}

thread_local! {
	/// Keyed by the control's window handle.
	static SHOWN: RefCell<HashMap<usize, Shown>> = RefCell::new(HashMap::new());
}

pub fn register(text_ctrl: ReaderCtrl, placed: Vec<Placed>, appended: bool) {
	let handle = text_ctrl.widget().get_handle();
	if handle.is_null() {
		return;
	}
	let hwnd = HWND(handle);
	let key = handle.addr();
	let scale = f64::from(text_ctrl.from_dip(Size::new(1000, 1000)).width) / 1000.0;
	let background = text_ctrl.get_background_color();
	let background = [background.r, background.g, background.b];
	let new = SHOWN.with_borrow_mut(|shown| {
		let new = !shown.contains_key(&key);
		let entry = shown.entry(key).or_insert_with(|| Shown { pictures: Vec::new(), scale, background });
		entry.scale = scale;
		entry.background = background;
		if !appended {
			entry.pictures.clear();
		}
		entry.pictures.extend(placed.into_iter().map(|placed| Picture { placed, bitmap: Decoded::NotYet }));
		new
	});
	if new {
		unsafe {
			let _ = SetWindowSubclass(hwnd, Some(paint_proc), SUBCLASS_ID, 0);
		}
	}
	unsafe {
		let _ = InvalidateRect(Some(hwnd), None, false);
	}
}

unsafe extern "system" fn paint_proc(
	hwnd: HWND,
	message: u32,
	wparam: WPARAM,
	lparam: LPARAM,
	id: usize,
	_data: usize,
) -> LRESULT {
	if draws(message, wparam) {
		let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
		paint(hwnd);
		return result;
	}
	if message == WM_NCDESTROY {
		SHOWN.with_borrow_mut(|shown| shown.remove(&hwnd.0.addr()));
		unsafe {
			let _ = RemoveWindowSubclass(hwnd, Some(paint_proc), id);
		}
	}
	unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// Messages after which `RichEdit` may have drawn over a picture.
fn draws(message: u32, wparam: WPARAM) -> bool {
	match message {
		WM_PAINT | WM_VSCROLL | WM_HSCROLL | WM_MOUSEWHEEL | WM_KEYDOWN | WM_KEYUP | WM_CHAR | WM_LBUTTONDOWN
		| WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_SIZE | WM_TIMER | WM_SETFOCUS | WM_KILLFOCUS | EM_SETSEL
		| EM_EXSETSEL | EM_SCROLL | EM_SCROLLCARET | EM_LINESCROLL => true,
		// Only while dragging out a selection.
		WM_MOUSEMOVE => wparam.0 & MK_LBUTTON != 0,
		_ => false,
	}
}

#[expect(clippy::cast_possible_truncation, reason = "sizes on screen fit an i32")]
fn pixels(dip: f64, scale: f64) -> i32 {
	(dip * scale).round() as i32
}

fn paint(hwnd: HWND) {
	let mut client = RECT::default();
	if unsafe { GetClientRect(hwnd, &raw mut client) }.is_err() {
		return;
	}
	SHOWN.with_borrow_mut(|shown| {
		let Some(entry) = shown.get_mut(&hwnd.0.addr()) else { return };
		if entry.pictures.is_empty() {
			return;
		}
		let (scale, background) = (entry.scale, entry.background);
		let hdc = unsafe { GetDC(Some(hwnd)) };
		unsafe { SetStretchBltMode(hdc, HALFTONE) };
		// The window's width, not a line length's narrower column: a picture shrunk to fit that would still hold its full height above its paragraph.
		let available = (client.right - pixels(2.0 * f64::from(MARGIN_DIP), scale)).max(1);
		for picture in &mut entry.pictures {
			let Ok(index) = isize::try_from(picture.placed.paragraph.get()) else { continue };
			let mut point = POINTL::default();
			unsafe {
				SendMessageW(hwnd, EM_POSFROMCHAR, Some(WPARAM((&raw mut point).addr())), Some(LPARAM(index)));
			}
			let (mut width, mut height) = (pixels(picture.placed.width, scale), pixels(picture.placed.height, scale));
			if width > available {
				height = height * available / width.max(1);
				width = available;
			}
			// `RichEdit` gives a paragraph's position as the top of the space it holds above itself.
			let top = point.y + pixels(picture.placed.top, scale);
			if top > client.bottom || top + height < 0 {
				continue;
			}
			if matches!(picture.bitmap, Decoded::NotYet) {
				picture.bitmap =
					decode(&picture.placed.bytes, width, height, background).map_or(Decoded::Failed, Decoded::Ready);
			}
			let Decoded::Ready(bitmap) = &picture.bitmap else { continue };
			let info = BITMAPINFO {
				bmiHeader: BITMAPINFOHEADER {
					biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
					biWidth: bitmap.width,
					// Negative, for rows from the top down.
					biHeight: -bitmap.height,
					biPlanes: 1,
					biBitCount: 24,
					biCompression: BI_RGB.0,
					..Default::default()
				},
				..Default::default()
			};
			unsafe {
				StretchDIBits(
					hdc,
					(client.right - width) / 2,
					top,
					width,
					height,
					0,
					0,
					bitmap.width,
					bitmap.height,
					Some(bitmap.bgr.as_ptr().cast::<c_void>()),
					&raw const info,
					DIB_RGB_COLORS,
					SRCCOPY,
				);
			}
		}
		unsafe { ReleaseDC(Some(hwnd), hdc) };
	});
}

/// Decoded at about the size it is drawn, with transparency laid over the background, in the rows of 24-bit pixels, padded to four
/// bytes, that a device-independent bitmap takes. Dark ink on a transparent ground is drawn light on a dark page, where it would vanish.
fn decode(bytes: &[u8], width: i32, height: i32, background: [u8; 3]) -> Option<Bitmap> {
	let longest = u32::try_from(width.max(height)).ok()?;
	let mut page = decode_image(bytes, longest).ok()?;
	if is_dark(background) && is_ink_on_transparent(&page.rgba) {
		lighten_ink(&mut page.rgba);
	}
	let (w, h) = (usize::try_from(page.width).ok()?, usize::try_from(page.height).ok()?);
	let stride = (w * 3).next_multiple_of(4);
	let mut bgr = vec![0; stride * h];
	for (y, row) in page.rgba.chunks_exact(w * 4).enumerate() {
		for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
			let alpha = u32::from(pixel[3]);
			let over = |channel: u8, under: u8| {
				u8::try_from((u32::from(channel) * alpha + u32::from(under) * (255 - alpha)) / 255).unwrap_or(u8::MAX)
			};
			let at = y * stride + x * 3;
			bgr[at] = over(pixel[2], background[2]);
			bgr[at + 1] = over(pixel[1], background[1]);
			bgr[at + 2] = over(pixel[0], background[0]);
		}
	}
	Some(Bitmap { width: i32::try_from(w).ok()?, height: i32::try_from(h).ok()?, bgr })
}

/// Whether a page of this colour is dark, by its luminance.
fn is_dark([r, g, b]: [u8; 3]) -> bool {
	u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 < 128_000
}

/// Sets every paragraph's formatting through the Text Object Model with the document frozen, so `RichEdit` lays the book out once
/// rather than once a change, which took most of a minute for a book with a hundred and sixty pictures.
pub fn format(text_ctrl: ReaderCtrl, paragraphs: &[Formatting]) {
	if paragraphs.is_empty() {
		return;
	}
	let base_size = text_ctrl.get_font().map_or(12, |font| font.get_point_size());
	let background = text_ctrl.get_background_color();
	// A COLORREF is 0x00BBGGRR.
	let hidden_colour = i32::from(background.r) | (i32::from(background.g) << 8) | (i32::from(background.b) << 16);
	// A point is 4/3 of a device-independent pixel.
	let pixel_points = 0.75 / (f64::from(text_ctrl.from_dip(Size::new(1000, 1000)).width) / 1000.0).max(0.1);
	change_text_document(text_ctrl, |document| {
		for paragraph in paragraphs {
			if let Err(error) = format_one(document, paragraph, base_size, hidden_colour) {
				tracing::warn!(%error, "could not format a paragraph with a picture");
			}
		}
	});
	// Windows draws each character at least a pixel wide however small its font, and draws no letter spacing, so hidden text that
	// opens a paragraph still indents its first line. That line is drawn as much further left as the hidden text came out wide.
	let hwnd = HWND(text_ctrl.widget().get_handle());
	let indents: Vec<(&Formatting, f64)> = paragraphs
		.iter()
		.filter(|paragraph| paragraph.caption.is_none())
		.filter_map(|paragraph| {
			let &(start, end) = paragraph.hidden.iter().find(|(start, _)| *start == paragraph.paragraph_start)?;
			let width = x_of(hwnd, end)? - x_of(hwnd, start)?;
			(width > 0).then_some((paragraph, f64::from(width) * pixel_points))
		})
		.collect();
	if indents.is_empty() {
		return;
	}
	change_text_document(text_ctrl, |document| {
		for (paragraph, points) in &indents {
			if let Err(error) = pull_first_line_back(document, paragraph, *points) {
				tracing::warn!(%error, "could not pull back a paragraph's first line");
			}
		}
	});
}

/// Where a character is drawn across the control, in pixels.
fn x_of(hwnd: HWND, position: CtrlPos) -> Option<i32> {
	let index = isize::try_from(position.get()).ok()?;
	let mut point = POINTL::default();
	unsafe {
		SendMessageW(hwnd, EM_POSFROMCHAR, Some(WPARAM((&raw mut point).addr())), Some(LPARAM(index)));
	}
	Some(point.x)
}

#[expect(clippy::cast_possible_truncation, reason = "an indent in points fits an f32")]
fn pull_first_line_back(document: &ITextDocument, paragraph: &Formatting, points: f64) -> Result<()> {
	let start = i32::try_from(paragraph.paragraph_start.get()).unwrap_or(i32::MAX);
	let end = i32::try_from(paragraph.paragraph_end.get()).unwrap_or(i32::MAX).max(start + 1);
	unsafe {
		let para = document.Range(start, end)?.GetPara()?;
		// Set, not subtracted, so laying the pictures out again can't pull a line back twice.
		para.SetIndents(-points as f32, para.GetLeftIndent()?, para.GetRightIndent()?)
	}
}

#[expect(clippy::cast_possible_truncation, reason = "spacing and point sizes fit an f32")]
fn format_one(document: &ITextDocument, paragraph: &Formatting, base_size: i32, hidden_colour: i32) -> Result<()> {
	let range = |start: CtrlPos, end: CtrlPos| unsafe {
		document.Range(i32::try_from(start.get()).unwrap_or(i32::MAX), i32::try_from(end.get()).unwrap_or(i32::MAX))
	};
	unsafe {
		let para =
			range(paragraph.paragraph_start, paragraph.paragraph_end.max(paragraph.paragraph_start + 1))?.GetPara()?;
		// Points, at three quarters of a device-independent pixel.
		para.SetSpaceBefore((paragraph.height * 0.75) as f32)?;
		if let Some((start, end)) = paragraph.caption {
			para.SetAlignment(tomAlignCenter.0)?;
			let font = range(start, end)?.GetFont()?;
			font.SetItalic(tomTrue.0)?;
			font.SetSize(f64::from(caption_point_size(base_size)) as f32)?;
		}
		for &(start, end) in &paragraph.hidden {
			let font = range(start, end)?.GetFont()?;
			font.SetSize(1.0)?;
			font.SetForeColor(hidden_colour)?;
		}
	}
	Ok(())
}
