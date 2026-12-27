//! Marks links with `RichEdit`'s link effect.
use std::ops::Range;

use windows::{
	Win32::UI::Controls::RichEdit::{CFE_LINK, CFM_LINK, ITextDocument, ITextRange2, tomResume, tomSuspend},
	core::{Interface, Result},
};

use super::paragraph_format::change_text_document;
use crate::{text_window::CtrlPos, ui::reader_ctrl::ReaderCtrl};

/// Marks each of `mark` as a link, then takes the marks off the links in `clear`, which must be other text.
pub fn change_link_marks(text_ctrl: ReaderCtrl, clear: &[Range<CtrlPos>], mark: &[Range<CtrlPos>]) {
	change_text_document(text_ctrl, |document| {
		let _ = unsafe { document.Undo(tomSuspend.0) };
		for (ranges, effect) in [(mark, CFE_LINK.0.cast_signed()), (clear, 0)] {
			if let Err(error) = set_link_effect(document, ranges, effect) {
				tracing::warn!(%error, "could not change the link marks");
			}
		}
		let _ = unsafe { document.Undo(tomResume.0) };
	});
}

/// Sets the effect on all of `ranges` in one format change.
fn set_link_effect(document: &ITextDocument, ranges: &[Range<CtrlPos>], effect: i32) -> Result<()> {
	let Some((first, others)) = ranges.split_first() else { return Ok(()) };
	let all: ITextRange2 = unsafe { document.Range(to_i32(first.start), to_i32(first.end)) }?.cast()?;
	for range in others {
		unsafe { all.AddSubrange(to_i32(range.start), to_i32(range.end), 0) }?;
	}
	unsafe { all.GetFont2()?.SetEffects(effect, CFM_LINK.0.cast_signed()) }
}

fn to_i32(position: CtrlPos) -> i32 {
	i32::try_from(position.get()).unwrap_or(i32::MAX)
}
