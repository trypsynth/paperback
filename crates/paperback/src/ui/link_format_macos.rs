//! Marks links in the Mac's reading view with Cocoa's link attribute, so `VoiceOver` says "link" on them and lists them in its rotor.
//!
//! The attribute holds a URL only Paperback knows, so Cocoa opens nothing by itself. A click on a link, or `VoiceOver`'s press, goes to
//! the text view's `textView:clickedOnLink:atIndex:`, which wxWidgets turns into a URL event that wxDragon can't bind, so Paperback
//! takes that method over and follows the link there, as Enter does.
use std::{mem::transmute, sync::OnceLock};

use objc2::{
	runtime::{AnyObject, Bool, Imp, Sel},
	sel,
};
use objc2_app_kit::{NSLinkAttributeName, NSTextView};
use objc2_foundation::{NSRange, NSString, NSURL};
use paperback_core::{
	document::{DocPos, MarkerType},
	session::LineMarker,
};

use super::{link_cache_macos::keep_link_lists, readability_macos::reading_view, reader_ctrl::ReaderCtrl};
use crate::text_window::CtrlPos;

/// What every link holds. Only Paperback can follow it, so nothing else opens it.
const LINK_URL: &str = "x-paperback-link:";

pub fn apply_link_marks(text_ctrl: ReaderCtrl, place: impl Fn(DocPos) -> CtrlPos, markers: &[LineMarker]) {
	let Some(view) = reading_view(text_ctrl.widget()) else { return };
	follow_clicked_links(&view);
	keep_link_lists(&view);
	let Some(storage) = (unsafe { view.textStorage() }) else { return };
	let len = storage.length();
	let Some(value) = NSURL::URLWithString(&NSString::from_str(LINK_URL)) else { return };
	let value: &AnyObject = &value;
	storage.beginEditing();
	for link in markers.iter().filter(|marker| marker.mtype == MarkerType::Link) {
		let (Ok(start), Ok(end)) =
			(usize::try_from(place(link.position).get()), usize::try_from(place(link.position + link.length).get()))
		else {
			continue;
		};
		let end = end.min(len);
		if start < end {
			unsafe { storage.addAttribute_value_range(NSLinkAttributeName, value, NSRange::new(start, end - start)) };
		}
	}
	storage.endEditing();
}

type ClickedOnLink = unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject, usize) -> Bool;

/// wxWidgets' own implementation, which every click on a link that isn't Paperback's still goes to.
static WX_CLICKED_ON_LINK: OnceLock<Option<ClickedOnLink>> = OnceLock::new();

/// Swaps the implementation on wxWidgets' text view class rather than moving the view into a subclass, since wxWidgets finds the
/// methods it overrides through the object's class at run time and a subclass sends those lookups round in a loop.
fn follow_clicked_links(view: &NSTextView) {
	let class = view.class();
	WX_CLICKED_ON_LINK.get_or_init(|| {
		let Some(method) = class.instance_method(sel!(textView:clickedOnLink:atIndex:)) else {
			tracing::warn!(class = %class.name().to_string_lossy(), "the reading view has no link click to follow links from");
			return None;
		};
		let ours: ClickedOnLink = clicked_on_link;
		// Both take the selector's arguments, which are the same as on wxWidgets' own implementation.
		let theirs = unsafe { method.set_implementation(transmute::<ClickedOnLink, Imp>(ours)) };
		Some(unsafe { transmute::<Imp, ClickedOnLink>(theirs) })
	});
}

unsafe extern "C-unwind" fn clicked_on_link(
	this: *mut AnyObject,
	cmd: Sel,
	text_view: *mut AnyObject,
	link: *mut AnyObject,
	index: usize,
) -> Bool {
	// Cocoa calls this on the main thread, with the text view and the link's value.
	let ours = unsafe { link.as_ref() }
		.and_then(|link| link.downcast_ref::<NSURL>())
		.and_then(NSURL::absoluteString)
		.is_some_and(|url| url.to_string() == LINK_URL);
	if !ours {
		return WX_CLICKED_ON_LINK
			.get()
			.copied()
			.flatten()
			.map_or(Bool::NO, |theirs| unsafe { theirs(this, cmd, text_view, link, index) });
	}
	if let Some(view) = unsafe { this.as_ref() }.and_then(|this| this.downcast_ref::<NSTextView>()) {
		view.setSelectedRange(NSRange::new(index, 0));
		super::app::when_unlocked(|window| window.document_manager().lock().unwrap().activate_current_link());
	}
	Bool::YES
}
