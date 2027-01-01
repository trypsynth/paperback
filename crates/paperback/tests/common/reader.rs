//! The reading control's text, read from another process through the Text Object Model, as NVDA reads it.
use std::{
	ffi::c_void,
	ptr::null_mut,
	thread,
	time::{Duration, Instant},
};

use windows::{
	Win32::UI::{
		Accessibility::AccessibleObjectFromWindow,
		Controls::RichEdit::{ITextDocument, ITextRange, tomLink, tomParagraph},
		WindowsAndMessaging::OBJID_NATIVEOM,
	},
	core::Interface,
};

use super::automation;

pub struct Reader(ITextDocument);

pub struct Line {
	pub start: i32,
	pub text: String,
}

impl Reader {
	/// The control that has the focus.
	pub fn focused() -> Self {
		let element = automation().get_focused_element().expect("a focused element");
		let window = element.get_native_window_handle().expect("its window").into();
		let mut object: *mut c_void = null_mut();
		let id = u32::from_ne_bytes(OBJID_NATIVEOM.0.to_ne_bytes());
		unsafe { AccessibleObjectFromWindow(window, id, &ITextDocument::IID, &raw mut object) }
			.expect("a text document");
		Self(unsafe { ITextDocument::from_raw(object) })
	}

	fn range(&self, position: i32) -> ITextRange {
		unsafe { self.0.Range(position, position) }.expect("a range in the text")
	}

	pub fn caret(&self) -> i32 {
		unsafe { self.0.GetSelection().and_then(|selection| selection.GetStart()) }.expect("the caret")
	}

	/// The end of the text that is loaded.
	pub fn end(&self) -> i32 {
		unsafe { self.0.Range(0, i32::MAX).and_then(|text| text.GetEnd()) }.expect("the end")
	}

	pub fn move_caret(&self, position: i32) {
		unsafe { self.range(position).Select() }.expect("move the caret");
	}

	/// Waits for the caret to leave `from`, and says how long that took.
	pub fn wait_for_move(&self, from: i32) -> Duration {
		let started = Instant::now();
		while self.caret() == from {
			assert!(started.elapsed() < Duration::from_secs(60), "the caret stayed at {from}");
			thread::sleep(Duration::from_millis(1));
		}
		started.elapsed()
	}

	/// The paragraph around `position`.
	pub fn line(&self, position: i32) -> Line {
		let range = self.range(position);
		unsafe {
			range.Expand(tomParagraph.0).expect("expand to the paragraph");
			let text = String::from_utf16_lossy(&range.GetText().expect("its text"));
			Line { start: range.GetStart().expect("its start"), text: text.trim_end().to_owned() }
		}
	}

	/// NVDA's check: expands from a position to the link around it.
	pub fn says_link(&self, position: i32) -> bool {
		unsafe { self.range(position).Expand(tomLink.0) }.expect("expand to a link") > 0
	}
}
