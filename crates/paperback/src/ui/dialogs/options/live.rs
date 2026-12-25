//! Settings on macOS: the platform's own window, with a toolbar of pages, which stays open and applies each change as it's made, as Mac apps' settings do (#1517).
//!
//! macOS builds each page the first time it's shown and keeps it while the window is closed. Settings can change elsewhere while the window is open, such as word wrap from the View menu, so each page shows the settings again whenever the window comes to the front. A change saves only its own page, over the settings as they are then.

use std::{
	cell::{Cell, OnceCell, RefCell},
	mem,
	rc::{Rc, Weak},
};

use patois::t;
use wxdragon::{event::WindowEventData, prelude::*, timer::Timer};

use super::{
	Changed, OptionsDialogResult, PlaySample, Settle, advanced::AdvancedTab, advanced_label, appearance::AppearanceTab,
	appearance_label, audio::AudioTab, audio_label, documents::DocumentsTab, documents_label, general::GeneralTab,
	general_label, reading::ReadingTab, reading_label, scribe::ScribeTab, scribe_label,
};
use crate::{read_aloud, ui::dialogs::dialog_padding};

/// How long an option has to stop changing, as a slider being dragged does, before the change applies.
const SETTLE_MS: i32 = 400;

/// What the window needs from the app.
pub struct LiveContext {
	/// The main window, which outlives Settings, for messages about a change that failed.
	pub frame: Frame,
	/// The settings as they are now, for the document open now, and whether one is open; `None` while something else holds the config.
	pub load: Rc<dyn Fn() -> Option<(OptionsDialogResult, bool)>>,
	/// Saves `settings` and applies whatever differs from the config, for the document open now.
	pub apply: Rc<dyn Fn(&OptionsDialogResult)>,
	pub play_sample: PlaySample,
	/// Called as the window closes.
	pub closed: Rc<dyn Fn()>,
}

/// The Settings window. Keep it as long as the app runs: closing the window only hides it, so it opens again as it was left.
pub struct SettingsWindow {
	editor: PreferencesEditor,
	state: Rc<State>,
}

impl SettingsWindow {
	pub fn new(context: LiveContext) -> Self {
		// TRANSLATORS: Title of the Settings dialog
		let editor = PreferencesEditor::new(&t("Settings"));
		let state = Rc::new(State {
			context,
			pages: RefCell::default(),
			waiting: RefCell::default(),
			window: RefCell::default(),
			in_front: Cell::new(false),
		});
		let has_speech = !read_aloud::engines().is_empty();
		add_page(&editor, &state, general_label(), "gearshape", GeneralTab::new);
		add_page(&editor, &state, reading_label(), "book", ReadingTab::new);
		let play_sample = Rc::clone(&state.context.play_sample);
		add_page(&editor, &state, audio_label(), "speaker.wave.2", move |panel, padding, changed| {
			AudioTab::new(panel, padding, has_speech, Rc::clone(&play_sample), changed)
		});
		add_page(&editor, &state, appearance_label(), "textformat", AppearanceTab::new);
		add_page(&editor, &state, documents_label(), "doc.text", DocumentsTab::new);
		add_page(&editor, &state, scribe_label(), "doc.viewfinder", ScribeTab::new);
		add_page(&editor, &state, advanced_label(), "gearshape.2", AdvancedTab::new);
		Self { editor, state }
	}

	/// Shows the window, or brings it to the front.
	pub fn show(&self, parent: &Frame) {
		self.editor.show(parent);
	}

	pub fn dismiss(&self) {
		self.editor.dismiss();
	}

	/// Closes the window if it's the one in front, and returns whether it was. File > Close comes to the main window whichever window is in front, and in Settings, Command+W closes Settings, not the document behind it.
	pub fn close_if_in_front(&self) -> bool {
		let window = self.state.window.borrow().as_ref().map(|(window, _)| *window);
		match window {
			Some(window) if self.state.in_front.get() => {
				window.close(false);
				true
			}
			_ => false,
		}
	}
}

/// A page of the window.
trait Page {
	/// Shows the settings as they are now. `has_book` is whether a document is open, whose voice the Audio page can keep to it.
	fn show(&self, settings: &OptionsDialogResult, has_book: bool);
	/// Saves and applies what the page holds.
	fn apply(&self, context: &LiveContext);
}

/// Saves one page's part of the settings over the settings as they are, so a change on one page leaves the rest as they were changed elsewhere.
fn apply_part(context: &LiveContext, write: impl FnOnce(&mut OptionsDialogResult)) {
	let Some((mut settings, _)) = (context.load)() else { return };
	write(&mut settings);
	(context.apply)(&settings);
}

impl Page for GeneralTab {
	fn show(&self, settings: &OptionsDialogResult, _: bool) {
		self.show(&settings.general);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.general = self.values());
	}
}

impl Page for ReadingTab {
	fn show(&self, settings: &OptionsDialogResult, _: bool) {
		self.show(&settings.reading);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.reading = self.values());
	}
}

impl Page for AudioTab {
	fn show(&self, settings: &OptionsDialogResult, has_book: bool) {
		self.show(&settings.audio, has_book);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.audio = self.values());
	}
}

impl Page for AppearanceTab {
	fn show(&self, settings: &OptionsDialogResult, _: bool) {
		self.show(&settings.appearance);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.appearance = self.values());
	}
}

impl Page for DocumentsTab {
	fn show(&self, settings: &OptionsDialogResult, _: bool) {
		self.show(&settings.documents);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.documents = self.values());
	}
}

impl Page for AdvancedTab {
	fn show(&self, settings: &OptionsDialogResult, _: bool) {
		self.show(settings.advanced);
	}

	fn apply(&self, context: &LiveContext) {
		apply_part(context, |settings| settings.advanced = self.values());
	}
}

/// The Scribe page keeps the account's settings, which it loads from Scribe itself.
impl Page for ScribeTab {
	fn show(&self, _: &OptionsDialogResult, _: bool) {}

	fn apply(&self, context: &LiveContext) {
		self.save(context.frame);
	}
}

struct State {
	context: LiveContext,
	/// The pages built so far.
	pages: RefCell<Vec<Rc<dyn Page>>>,
	/// Pages with a change waiting for an option to settle.
	waiting: RefCell<Vec<Rc<dyn Page>>>,
	/// The window, once it has its first page, with the timer that applies waiting changes.
	window: RefCell<Option<(Window, Timer<Window>)>>,
	in_front: Cell<bool>,
}

impl State {
	/// Called as each page is built in `window`; the first time, it starts following the window.
	fn attach(self: &Rc<Self>, window: Window) {
		if self.window.borrow().is_some() {
			return;
		}
		let timer = Timer::new(&window);
		let state = Rc::downgrade(self);
		timer.on_tick(move |_| {
			if let Some(state) = state.upgrade() {
				state.apply_waiting();
			}
		});
		*self.window.borrow_mut() = Some((window, timer));
		let state = Rc::downgrade(self);
		window.on_activate(move |event| {
			let Some(state) = state.upgrade() else { return };
			state.apply_waiting();
			let active = matches!(&event, WindowEventData::Activate(activate) if activate.is_active());
			state.in_front.set(active);
			if active {
				state.refresh();
			}
		});
		let state = Rc::downgrade(self);
		window.on_close(move |event| {
			if let Some(state) = state.upgrade() {
				state.apply_waiting();
				(state.context.closed)();
			}
			// wxWidgets' own handler hides the window.
			event.skip(true);
		});
	}

	fn changed(&self, page: Rc<dyn Page>, settle: Settle) {
		match settle {
			Settle::Now => {
				self.waiting.borrow_mut().retain(|waiting| !Rc::ptr_eq(waiting, &page));
				page.apply(&self.context);
			}
			Settle::Soon => {
				{
					let mut waiting = self.waiting.borrow_mut();
					if !waiting.iter().any(|waiting| Rc::ptr_eq(waiting, &page)) {
						waiting.push(page);
					}
				}
				if let Some((_, timer)) = self.window.borrow().as_ref() {
					timer.stop();
					timer.start(SETTLE_MS, true);
				}
			}
		}
	}

	/// Applies the changes waiting to settle, as the timer runs out or before anything could show the settings again.
	fn apply_waiting(&self) {
		if let Some((_, timer)) = self.window.borrow().as_ref() {
			timer.stop();
		}
		let waiting = mem::take(&mut *self.waiting.borrow_mut());
		for page in waiting {
			page.apply(&self.context);
		}
	}

	/// Shows the settings as they are now on every page built.
	fn refresh(&self) {
		let Some((settings, has_book)) = (self.context.load)() else { return };
		let pages = self.pages.borrow().clone();
		for page in pages {
			page.show(&settings, has_book);
		}
	}
}

/// Adds a page, which `build` makes from its panel, the space to leave around options and what to tell as they change.
fn add_page<P: Page + 'static>(
	editor: &PreferencesEditor,
	state: &Rc<State>,
	name: String,
	symbol: &str,
	build: impl Fn(Panel, i32, &Changed) -> P + 'static,
) {
	let icon = BitmapBundle::from_system_symbol(symbol);
	let state = Rc::clone(state);
	editor.add_page(&name.clone(), icon.as_ref(), move |window: Window| {
		state.attach(window);
		let outer = Panel::builder(&window).build();
		let panel = Panel::builder(&outer).build();
		panel.set_accessibility_label(&name);
		let padding = dialog_padding(&outer);
		let slot: Rc<OnceCell<Weak<dyn Page>>> = Rc::default();
		let changed = changed_on(&state, &slot, outer, window);
		let page: Rc<dyn Page> = Rc::new(build(panel, padding, &changed));
		if let Some((settings, has_book)) = (state.context.load)() {
			page.show(&settings, has_book);
		}
		let _ = slot.set(Rc::downgrade(&page));
		state.pages.borrow_mut().push(page);
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add(&panel, 1, SizerFlag::Expand | SizerFlag::All, padding);
		outer.set_sizer_and_fit(sizer, true);
		outer
	});
}

/// What a page in `outer` tells as it changes: the page in `slot`, set once it's built, applies its settings.
fn changed_on(state: &Rc<State>, slot: &Rc<OnceCell<Weak<dyn Page>>>, outer: Panel, window: Window) -> Changed {
	let (state, built, slot) = (Rc::downgrade(state), Rc::clone(slot), Rc::clone(slot));
	let changed = move |settle| {
		let (Some(state), Some(page)) = (state.upgrade(), slot.get().and_then(Weak::upgrade)) else { return };
		state.changed(page, settle);
	};
	// macOS sizes the window to a page as it's shown, so a page that grows while shown, as Scribe's does once the account loads, sizes it again, no narrower than it was.
	let resized = move || {
		if built.get().is_none() || !outer.is_shown() {
			return;
		}
		outer.layout();
		let best = outer.get_best_size();
		let width = best.width.max(window.get_client_size().width);
		outer.set_size(Size::new(width, best.height));
		window.set_client_size(outer.get_size());
	};
	Changed { changed: Some(Rc::new(changed)), resized: Some(Rc::new(resized)) }
}
