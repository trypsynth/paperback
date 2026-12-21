//! For the plain-text load paths (`rtf::build_rtf` writes the same into its markup); screen readers report these through the Text Object Model as headings and list items.
use std::{ffi::c_void, ptr::null_mut};

use paperback_core::{document::DocPos, session::ParagraphFormat};
use windows::{
	Win32::{
		Foundation::{HWND, LPARAM, WPARAM},
		UI::{
			Controls::RichEdit::{
				EM_GETOLEINTERFACE, EM_SETEVENTMASK, IRichEditOle, ITextDocument, ITextRange, tomListBullet,
				tomListNoNumber,
			},
			WindowsAndMessaging::SendMessageW,
		},
	},
	core::{Interface, Result},
};
use wxdragon::prelude::*;

use crate::{text_window::CtrlPos, ui::reader_ctrl::ReaderCtrl};

pub fn apply_paragraph_formats(
	text_ctrl: ReaderCtrl,
	place: impl Fn(DocPos) -> CtrlPos,
	paragraphs: &[ParagraphFormat],
) {
	if paragraphs.is_empty() {
		return;
	}
	change_text_document(text_ctrl, |document| {
		for paragraph in paragraphs {
			if let Err(error) = apply(document, &place, paragraph) {
				tracing::warn!(%error, "could not set a paragraph's heading or list formatting");
			}
		}
	});
}

/// Holds the space given, in points, above each paragraph from the first position to the second.
#[expect(clippy::cast_possible_truncation, reason = "spacing in points fits an f32")]
pub fn space_above(text_ctrl: ReaderCtrl, paragraphs: &[(CtrlPos, CtrlPos, f64)]) {
	change_text_document(text_ctrl, |document| {
		for &(start, end, points) in paragraphs {
			let spaced = unsafe {
				document
					.Range(i32::try_from(start.get()).unwrap_or(i32::MAX), i32::try_from(end.get()).unwrap_or(i32::MAX))
					.and_then(|range| range.GetPara())
					.and_then(|para| para.SetSpaceBefore(points as f32))
			};
			if let Err(error) = spaced {
				tracing::warn!(%error, "could not hold space above a heading");
			}
		}
	});
}

/// Runs `change` on the control's text document with the control made writable.
pub(super) fn change_text_document(text_ctrl: ReaderCtrl, change: impl FnOnce(&ITextDocument)) {
	let Some(document) = text_document(text_ctrl.widget()) else {
		return;
	};
	let editable = text_ctrl.is_editable();
	text_ctrl.freeze();
	// The Text Object Model refuses to change a read-only control; toggling it raises no accessibility event.
	text_ctrl.set_editable(true);
	// RichEdit tells its parent of every change, which with a screen reader running costs several times the change itself, and none of these changes alter the text. Frozen, the document lays out all the changes at once.
	let hwnd = HWND(text_ctrl.widget().get_handle());
	let events = unsafe { SendMessageW(hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(0))) };
	let _ = unsafe { document.Freeze() };
	change(&document);
	let _ = unsafe { document.Unfreeze() };
	unsafe { SendMessageW(hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(events.0))) };
	text_ctrl.set_editable(editable);
	text_ctrl.thaw();
}

pub(super) fn text_range(
	document: &ITextDocument,
	place: &impl Fn(DocPos) -> CtrlPos,
	start: DocPos,
	end: DocPos,
) -> Result<ITextRange> {
	let position = |offset: DocPos| i32::try_from(place(offset).get()).unwrap_or(i32::MAX);
	unsafe { document.Range(position(start), position(end)) }
}

pub(super) fn text_document(text_ctrl: TextCtrl) -> Option<ITextDocument> {
	let hwnd_ptr = text_ctrl.get_handle();
	if hwnd_ptr.is_null() {
		return None;
	}
	let mut ole: *mut c_void = null_mut();
	unsafe {
		SendMessageW(HWND(hwnd_ptr), EM_GETOLEINTERFACE, Some(WPARAM(0)), Some(LPARAM(&raw mut ole as isize)));
	}
	if ole.is_null() {
		return None;
	}
	unsafe { IRichEditOle::from_raw(ole) }.cast().ok()
}

fn apply(document: &ITextDocument, place: &impl Fn(DocPos) -> CtrlPos, paragraph: &ParagraphFormat) -> Result<()> {
	unsafe {
		let para = text_range(document, place, paragraph.start, paragraph.end)?.GetPara()?;
		// Whole format changed and applied in one go, since setting only the style would also apply RichEdit's own heading spacing.
		let format = para.GetDuplicate()?;
		if let Some(level) = paragraph.heading_level {
			format.SetStyle(-(i32::from(level) + 1))?;
		}
		if paragraph.list_item {
			// No bullet drawn, since Paperback's bullets and numbers are already part of the text.
			format.SetListType(tomListBullet.0 | tomListNoNumber.0)?;
		}
		para.SetDuplicate(&format)
	}
}
