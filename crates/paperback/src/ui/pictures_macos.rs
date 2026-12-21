//! The Mac's pictures are image views inside the reading text view, so they scroll with the text. Each is made the first time its
//! paragraph comes near the screen and placed again whenever the view scrolls or changes size, since the text may have rewrapped.
//! VoiceOver is told to skip them; it reads the placeholder in the text instead.

use std::{
	cell::RefCell,
	collections::HashMap,
	ptr::{self, NonNull},
};

use block2::RcBlock;
use objc2::{AnyThread, MainThreadMarker, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{
	NSAccessibility, NSImage, NSImageScaling, NSImageView, NSTextView, NSViewBoundsDidChangeNotification,
	NSViewFrameDidChangeNotification,
};
use objc2_foundation::{NSData, NSNotification, NSNotificationCenter, NSObjectProtocol, NSPoint, NSRect, NSSize};
use paperback_core::reading::lightened_for_dark_page;
use wxdragon::prelude::*;

use super::{pictures::Placed, readability::MARGIN_DIP, readability_macos::reading_view, reader_ctrl::ReaderCtrl};

struct Picture {
	placed: Placed,
	view: Option<Retained<NSImageView>>,
}

struct Shown {
	text_view: Retained<NSTextView>,
	pictures: Vec<Picture>,
	/// The page is dark, so dark ink on a transparent ground is drawn light.
	dark: bool,
	_observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
}

thread_local! {
	/// Keyed by the text view's address.
	static SHOWN: RefCell<HashMap<usize, Shown>> = RefCell::new(HashMap::new());
	/// Text views asked to be placed while a placement was going, keyed like `SHOWN`.
	static PENDING: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

const MAX_REPLACEMENTS: usize = 4;

fn key(text_view: &NSTextView) -> usize {
	ptr::from_ref(text_view).addr()
}

pub fn register(text_ctrl: ReaderCtrl, placed: Vec<Placed>, appended: bool) {
	let Some(text_view) = reading_view(text_ctrl.widget()) else { return };
	let key = key(&text_view);
	let page = text_ctrl.get_background_color();
	let dark = u32::from(page.r) * 299 + u32::from(page.g) * 587 + u32::from(page.b) * 114 < 128_000;
	SHOWN.with_borrow_mut(|shown| {
		let entry = shown.entry(key).or_insert_with(|| Shown {
			_observers: observe(&text_view, key),
			text_view: text_view.clone(),
			pictures: Vec::new(),
			dark,
		});
		entry.dark = dark;
		if !appended {
			for picture in entry.pictures.drain(..) {
				if let Some(view) = picture.view {
					view.removeFromSuperview();
				}
			}
		}
		entry.pictures.extend(placed.into_iter().map(|placed| Picture { placed, view: None }));
	});
	place(key);
}

/// Places the pictures again when the view scrolls or changes size.
fn observe(text_view: &NSTextView, key: usize) -> Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>> {
	let center = NSNotificationCenter::defaultCenter();
	let block = RcBlock::new(move |_: NonNull<NSNotification>| place(key));
	let mut observers = Vec::new();
	text_view.setPostsFrameChangedNotifications(true);
	observers.push(unsafe {
		center.addObserverForName_object_queue_usingBlock(
			Some(NSViewFrameDidChangeNotification),
			Some(text_view),
			None,
			&block,
		)
	});
	if let Some(clip) = unsafe { text_view.superview() } {
		clip.setPostsBoundsChangedNotifications(true);
		observers.push(unsafe {
			center.addObserverForName_object_queue_usingBlock(
				Some(NSViewBoundsDidChangeNotification),
				Some(&clip),
				None,
				&block,
			)
		});
	}
	observers
}

fn image_view(bytes: &[u8], dark: bool, mtm: MainThreadMarker) -> Option<Retained<NSImageView>> {
	let lightened = dark.then(|| lightened_for_dark_page(bytes)).flatten();
	let data = NSData::with_bytes(lightened.as_deref().unwrap_or(bytes));
	let image = NSImage::initWithData(NSImage::alloc(), &data)?;
	let view = NSImageView::imageViewWithImage(&image, mtm);
	view.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
	view.setAccessibilityElement(false);
	Some(view)
}

/// Places every picture whose paragraph is on the screen or within a screen of it, and hides the rest, which may have been left
/// where their text used to be.
///
/// Asking the layout manager where the text is lays it out first, which can resize the text view and post its frame-change
/// notification while a placement is still going: an audiobook whose only content is its cover does (#1459). That placement
/// measured the screen before the text moved, so the nested call is queued and run once it finishes, not dropped.
fn place(key: usize) {
	let Some(mtm) = MainThreadMarker::new() else { return };
	let started = SHOWN.with(|cell| {
		let Ok(mut shown) = cell.try_borrow_mut() else { return false };
		place_now(&mut shown, key, mtm);
		true
	});
	if !started {
		PENDING.with_borrow_mut(|pending| {
			if !pending.contains(&key) {
				pending.push(key);
			}
		});
		return;
	}
	// Bounded, in case placing keeps resizing the view and asking to be placed again.
	for _ in 0..MAX_REPLACEMENTS {
		let Some(next) = PENDING.with_borrow_mut(|pending| (!pending.is_empty()).then(|| pending.remove(0))) else {
			return;
		};
		SHOWN.with_borrow_mut(|shown| place_now(shown, next, mtm));
	}
	PENDING.with_borrow_mut(Vec::clear);
}

fn place_now(shown: &mut HashMap<usize, Shown>, key: usize, mtm: MainThreadMarker) {
	let Some(entry) = shown.get_mut(&key) else { return };
	let text_view = &entry.text_view;
	let dark = entry.dark;
	let (Some(layout), Some(container)) = (unsafe { text_view.layoutManager() }, unsafe { text_view.textContainer() })
	else {
		return;
	};
	let inset = text_view.textContainerInset();
	let visible = text_view.visibleRect();
	let near = NSRect::new(
		NSPoint::new(0.0, (visible.origin.y - visible.size.height - inset.height).max(0.0)),
		NSSize::new(visible.size.width.max(1.0), visible.size.height * 3.0),
	);
	let glyphs = layout.glyphRangeForBoundingRect_inTextContainer(near, &container);
	let chars = unsafe { layout.characterRangeForGlyphRange_actualGlyphRange(glyphs, ptr::null_mut()) };
	let width = text_view.bounds().size.width;
	// The view's width, not a line length's narrower column: a picture shrunk to fit that would still hold its full height above its paragraph.
	let available = 2.0f64.mul_add(-f64::from(MARGIN_DIP), width).max(1.0);
	for picture in &mut entry.pictures {
		let Ok(index) = usize::try_from(picture.placed.paragraph.get()) else { continue };
		if index < chars.location || index >= chars.location + chars.length.max(1) {
			if let Some(view) = &picture.view {
				view.setHidden(true);
			}
			continue;
		}
		if picture.view.is_none() {
			picture.view = image_view(&picture.placed.bytes, dark, mtm);
			if let Some(view) = &picture.view {
				text_view.addSubview(view);
			}
		}
		let Some(view) = &picture.view else { continue };
		let glyph = layout.glyphIndexForCharacterAtIndex(index);
		let line = unsafe { layout.lineFragmentRectForGlyphAtIndex_effectiveRange(glyph, ptr::null_mut()) };
		let scale = (available / picture.placed.width).min(1.0);
		let (w, h) = (picture.placed.width * scale, picture.placed.height * scale);
		// The text view is flipped, so y grows downward, and a line's fragment starts with the space its paragraph holds above it.
		let frame = NSRect::new(
			NSPoint::new(((width - w) / 2.0).round(), (line.origin.y + inset.height + picture.placed.top).round()),
			NSSize::new(w, h),
		);
		view.setFrame(frame);
		view.setHidden(false);
	}
}

/// Lets go of a reading view's pictures before the view is destroyed.
pub fn forget(text_ctrl: ReaderCtrl) {
	let Some(text_view) = reading_view(text_ctrl.widget()) else { return };
	if let Some(entry) = SHOWN.with_borrow_mut(|shown| shown.remove(&key(&text_view))) {
		for picture in entry.pictures {
			if let Some(view) = picture.view {
				view.removeFromSuperview();
			}
		}
	}
}
