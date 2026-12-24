//! Checks that the Mac's kept list of links always matches the one `NSTextView` would make afresh, however the text is changed.

#[cfg(target_os = "macos")]
#[path = "../src/ui/link_cache_macos.rs"]
pub mod link_cache_macos;

#[cfg(target_os = "macos")]
use std::{cell::Cell, rc::Rc};

#[cfg(target_os = "macos")]
use objc2::{ClassType, msg_send, rc::Retained, runtime::AnyObject};
#[cfg(target_os = "macos")]
use objc2_app_kit::{
	NSAccessibility, NSImage, NSImageView, NSLinkAttributeName, NSScrollView, NSTextStorage, NSTextView,
};
#[cfg(target_os = "macos")]
use objc2_foundation::{
	MainThreadMarker, NSArray, NSDate, NSMutableAttributedString, NSRange, NSRect, NSRunLoop, NSSize, NSString, NSURL,
};
#[cfg(target_os = "macos")]
use wxdragon::{app, prelude::*, widgets::textctrl::TextAttr};

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn text_view(text_ctrl: TextCtrl) -> Retained<NSTextView> {
	unsafe { &*text_ctrl.get_handle().cast::<NSScrollView>() }.documentView().unwrap().downcast().unwrap()
}

/// What a screen reader gets, from the kept list if there is one.
#[cfg(target_os = "macos")]
fn kept(view: &NSTextView) -> Retained<NSArray> {
	view.accessibilityChildren().unwrap()
}

/// What `NSTextView` itself makes, past the method that keeps the list.
#[cfg(target_os = "macos")]
fn fresh(view: &NSTextView) -> Retained<NSArray> {
	unsafe { msg_send![super(view, NSTextView::class()), accessibilityChildren] }
}

#[cfg(target_os = "macos")]
fn same_list(a: &NSArray, b: &NSArray) -> bool {
	a.count() == b.count() && a.iter().zip(b.iter()).all(|(a, b)| Retained::as_ptr(&a) == Retained::as_ptr(&b))
}

/// A link's frame comes from its place in the text, so a list left over from before an edit shows here even if it has as many links.
#[cfg(target_os = "macos")]
fn frames(links: &NSArray) -> Vec<NSRect> {
	links.iter().map(|link| unsafe { msg_send![&*link, accessibilityFrame] }).collect()
}

#[cfg(target_os = "macos")]
fn add_link(storage: &NSTextStorage, start: usize, len: usize) {
	let url = NSURL::URLWithString(&NSString::from_str("x-test:")).unwrap();
	let url: &AnyObject = &url;
	unsafe { storage.addAttribute_value_range(NSLinkAttributeName, url, NSRange::new(start, len)) };
}

// AppKit must initialize on the main thread, so this target uses its own test harness.
#[cfg(target_os = "macos")]
fn main() {
	let passed = Rc::new(Cell::new(false));
	let passed_for_app = Rc::clone(&passed);
	wxdragon::main(move |_| {
		let frame = Frame::builder().with_title("Paperback link checks").with_size(Size::new(400, 400)).build();
		let panel = Panel::builder(&frame).build();
		let text_ctrl = TextCtrl::builder(&panel)
			.with_size(Size::new(380, 350))
			.with_style(
				TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::Rich2 | TextCtrlStyle::WordWrap,
			)
			.build();
		let view = text_view(text_ctrl);
		link_cache_macos::keep_link_lists(&view);
		let storage = || unsafe { view.textStorage() }.unwrap();
		let text = "Some words with a link among them.\n".repeat(40);
		// Each starts with a list already kept, which is what an edit could leave out of date.
		let check = |name: &str, links: usize, change: &dyn Fn()| {
			assert!(same_list(&kept(&view), &kept(&view)), "before {name}, the list is made again for every question");
			change();
			let (kept, fresh) = (kept(&view), fresh(&view));
			assert_eq!(fresh.count(), links, "{name}: links in the text");
			assert_eq!(frames(&kept), frames(&fresh), "{name}: the kept list is out of date");
		};

		// The ways Paperback's shared code changes the text, none of which knows about the list.
		text_ctrl.set_value(&text);
		check("marking links", 2, &|| {
			add_link(&storage(), 40, 5);
			add_link(&storage(), 400, 5);
		});
		check("set_style", 2, &|| {
			let mut attr = TextAttr::new();
			attr.set_font(&Font::new_with_details(30, FontFamily::Default.as_i32(), 90, 700, false, "").unwrap());
			text_ctrl.set_style(0, 20, &attr);
		});
		check("append_text", 2, &|| text_ctrl.append_text("More text.\n"));
		check("marking an appended link", 3, &|| add_link(&storage(), text.len(), 4));
		check("set_value", 0, &|| text_ctrl.set_value(&format!("New. {text}")));

		check("marking links in one edit", 2, &|| {
			let storage = storage();
			storage.beginEditing();
			add_link(&storage, 40, 5);
			add_link(&storage, 400, 5);
			storage.endEditing();
		});
		check("moving links along", 2, &|| {
			storage().replaceCharactersInRange_withString(
				NSRange::new(0, 0),
				&NSString::from_str("Text put in before both. "),
			);
		});
		check("removing a link", 1, &|| {
			storage().removeAttribute_range(unsafe { NSLinkAttributeName }, NSRange::new(0, 100));
		});

		// These change no text, so the storage says nothing.
		check("resizing", 1, &|| view.setFrameSize(NSSize::new(200.0, 2000.0)));
		check("adding a picture", 1, &|| {
			let picture = NSImageView::imageViewWithImage(&NSImage::new(), MainThreadMarker::new().unwrap());
			picture.setAccessibilityElement(false);
			view.addSubview(&picture);
		});
		check("replacing the storage", 2, &|| {
			let storage = NSTextStorage::new();
			storage.setAttributedString(&NSMutableAttributedString::from_nsstring(&NSString::from_str(&text)));
			add_link(&storage, 10, 5);
			add_link(&storage, 80, 5);
			unsafe { view.layoutManager().unwrap().replaceTextStorage(&storage) };
		});

		// A list that never went would keep a closed document in memory, since its links hold on to the text view.
		let before = kept(&view);
		NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(1.5));
		assert!(!same_list(&before, &kept(&view)), "the kept list was not let go");

		passed_for_app.set(true);
		frame.close(true);
		wxdragon::call_after(Box::new(|| app::get_app_instance().unwrap().exit_main_loop()));
	})
	.unwrap();
	assert!(passed.get(), "link list checks did not complete");
	println!("Passed real wxWidgets/macOS link list checks");
}
