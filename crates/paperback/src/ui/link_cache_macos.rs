//! Keeps the list of a text view's accessibility children, which are its links, as `AppKit` would otherwise walk the
//! entire view on every request from VoiceOver.
//!
//! VO issues a rapid wave of these, even when just focusing a field with many links, making this O(n^2).
//!
//! Code that changes the text doesn't need to know about this. The list is held by the text storage and dropped on an automatically-fired edit notification.
use std::{
	ffi::c_void,
	mem::transmute,
	ptr::{self, NonNull},
	sync::Once,
};

use block2::RcBlock;
use objc2::{
	ClassType,
	ffi::{OBJC_ASSOCIATION_RETAIN, class_addMethod, objc_getAssociatedObject, objc_setAssociatedObject},
	msg_send,
	rc::Retained,
	runtime::{AnyClass, AnyObject, Imp, Sel},
	sel,
};
use objc2_app_kit::{NSTextStorage, NSTextStorageDidProcessEditingNotification, NSTextView};
use objc2_foundation::{NSArray, NSNotification, NSNotificationCenter, NSTimer};

/// Provides a unique key to store the list under (its address in memory). Otherwise unused.
static LIST_KEY: u8 = 0;

// There's a ref cycle going text view -> text storage -> our list -> link -> text view.
// We can't make the list weak as it has a single owner; we can't make link->text weak as it's an AppKit object.
// We therefore free the list when unused for too long. Manual frees would work too, but they're easier to forget.
const LIST_LIFETIME_SECONDS: f64 = 1.0;

type AccessibilityChildren = unsafe extern "C-unwind" fn(&NSTextView, Sel) -> *mut NSArray;

/// Makes every text view of `view`'s class,  (that of WX widgets), keep its list.
///
/// The method goes on wxWidgets' class for the reason [`super::link_format_macos`] gives for not using a subclass.
pub fn keep_link_lists(view: &NSTextView) {
	static INSTALL: Once = Once::new();
	INSTALL.call_once(|| {
		let ours: AccessibilityChildren = accessibility_children;
		let class = ptr::from_ref::<AnyClass>(view.class()).cast_mut();
		// The types say that it returns an object and takes the view and the selector, as `accessibilityChildren` does.
		let added = unsafe {
			class_addMethod(
				class,
				sel!(accessibilityChildren),
				transmute::<AccessibilityChildren, Imp>(ours),
				c"@@:".as_ptr(),
			)
		};
		assert!(
			added.as_bool(),
			"wxWidgets' text view now has its own accessibilityChildren, which this would have to call"
		);
		let edited = RcBlock::new(|notification: NonNull<NSNotification>| {
			if let Some(storage) = unsafe { notification.as_ref() }.object() {
				hold_list(&storage, None);
			}
		});
		// For every storage, so that none can hold a list without being watched. It stays for as long as Paperback runs.
		let _observer = unsafe {
			NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
				Some(NSTextStorageDidProcessEditingNotification),
				None,
				None,
				&edited,
			)
		};
	});
}

unsafe extern "C-unwind" fn accessibility_children(view: &NSTextView, _cmd: Sel) -> *mut NSArray {
	let make = || -> Option<Retained<NSArray>> {
		unsafe { msg_send![super(view, NSTextView::class()), accessibilityChildren] }
	};
	let list = match unsafe { view.textStorage() } {
		Some(storage) => held_list(&storage).or_else(|| {
			let list = make()?;
			hold_list(&storage, Some(&list));
			let expire = RcBlock::new(move |_: NonNull<NSTimer>| hold_list(&storage, None));
			unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(LIST_LIFETIME_SECONDS, false, &expire) };
			Some(list)
		}),
		None => make(), // Skip this for views which don't have an associated storage.
	};
	list.map_or(ptr::null_mut(), Retained::autorelease_return)
}

fn held_list(storage: &NSTextStorage) -> Option<Retained<NSArray>> {
	// Only `hold_list` uses the key, and always with an array.
	unsafe {
		let list = objc_getAssociatedObject(ptr::from_ref(storage).cast(), (&raw const LIST_KEY).cast::<c_void>());
		Retained::retain(list.cast_mut().cast::<NSArray>())
	}
}

fn hold_list(storage: &AnyObject, list: Option<&NSArray>) {
	let list = list.map_or(ptr::null_mut(), |list| ptr::from_ref(list).cast_mut().cast::<AnyObject>());
	unsafe {
		objc_setAssociatedObject(
			ptr::from_ref(storage).cast_mut(),
			(&raw const LIST_KEY).cast::<c_void>(),
			list,
			OBJC_ASSOCIATION_RETAIN,
		);
	}
}
