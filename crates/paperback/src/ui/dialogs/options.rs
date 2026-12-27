//! Settings. Each tab lives in its own module, with the settings it edits and how they load and save.
//!
//! On macOS Settings is the platform's own window ([`SettingsWindow`]), which stays open and applies each change as it's made. Elsewhere it's a dialog with OK and Cancel.

#[cfg(target_os = "linux")]
use std::cell::Cell;
use std::rc::Rc;

use paperback_core::config::ConfigManager;
use patois::t;
#[cfg(target_os = "windows")]
use wxdragon::accessible::AccRole;
use wxdragon::prelude::*;

#[cfg(not(target_os = "macos"))]
use super::{add_ok_cancel_footer, build_ok_cancel_buttons, dialog_padding};

mod advanced;
mod appearance;
mod audio;
mod documents;
mod font;
mod general;
#[cfg(target_os = "macos")]
mod live;
mod reading;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod scribe;
mod speech_dictionary;

#[cfg(target_os = "linux")]
thread_local! {
	static OPEN: Cell<bool> = const { Cell::new(false) };
}

/// Whether Settings is open, a dialog it opened included, so the window hotkey can leave it up.
#[cfg(target_os = "linux")]
pub fn is_settings_open() -> bool {
	OPEN.get()
}

pub use advanced::AdvancedSettings;
pub use appearance::AppearanceSettings;
pub(crate) use audio::AUDIO_SEEK_AMOUNTS_SECONDS;
pub use audio::{AudioSettings, PlaySample};
pub use documents::DocumentSettings;
pub use general::GeneralSettings;
#[cfg(target_os = "macos")]
pub use live::{LiveContext, SettingsWindow};
pub use reading::ReadingSettings;

/// Space around each option, inside its tab.
const OPTION_PADDING: i32 = 5;

/// Everything the Settings dialog edits, by tab.
#[derive(Clone, Debug)]
pub struct OptionsDialogResult {
	pub general: GeneralSettings,
	pub reading: ReadingSettings,
	pub audio: AudioSettings,
	pub appearance: AppearanceSettings,
	pub documents: DocumentSettings,
	pub advanced: AdvancedSettings,
}

impl OptionsDialogResult {
	/// `book` is the open document, which can keep a voice of its own.
	pub fn load(config: &ConfigManager, book: Option<&str>) -> Self {
		Self {
			general: GeneralSettings::load(config),
			reading: ReadingSettings::load(config),
			audio: AudioSettings::load(config, book),
			appearance: AppearanceSettings::load(config),
			documents: DocumentSettings::load(config),
			advanced: AdvancedSettings::load(config),
		}
	}

	pub fn save(&self, config: &mut ConfigManager, book: Option<&str>) {
		self.general.save(config);
		self.reading.save(config);
		self.audio.save(config, book);
		self.appearance.save(config);
		self.documents.save(config);
		self.advanced.save(config);
	}
}

/// How soon a change is applied, where Settings applies each change as it's made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settle {
	/// Straight away, as for a check box or a list.
	Now,
	/// Once the option stops changing for a moment, as for a slider being dragged or a number being typed, so each step doesn't restart reading or rewrite the config.
	Soon,
}

/// What a tab tells as its options change. Settings with OK and Cancel ignores it.
#[derive(Clone)]
pub(super) struct Changed {
	changed: Option<Rc<dyn Fn(Settle)>>,
	/// Only the Scribe tab grows, and Linux has none.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	resized: Option<Rc<dyn Fn()>>,
}

impl Changed {
	#[cfg(not(target_os = "macos"))]
	fn ignored() -> Self {
		Self {
			changed: None,
			#[cfg(target_os = "windows")]
			resized: None,
		}
	}

	/// Whether each change is applied as it's made, rather than on OK.
	fn applies_each_change(&self) -> bool {
		self.changed.is_some()
	}

	/// Something changed that isn't a control's own value, such as a font picked in a dialog.
	fn now(&self) {
		if let Some(changed) = &self.changed {
			changed(Settle::Now);
		}
	}

	/// The tab's contents grew or shrank, as the Scribe tab's do once the account loads.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	fn resized(&self) {
		if let Some(resized) = &self.resized {
			resized();
		}
	}

	fn tell(&self, settle: Settle) -> impl Fn() + 'static {
		let changed = self.changed.clone();
		move || {
			if let Some(changed) = &changed {
				changed(settle);
			}
		}
	}

	fn check_box(&self, check: CheckBox) {
		let tell = self.tell(Settle::Now);
		check.on_toggled(move |_| tell());
	}

	fn choice(&self, choice: Choice) {
		let tell = self.tell(Settle::Now);
		choice.on_selection_changed(move |_| tell());
	}

	fn spin(&self, spin: SpinCtrl) {
		let tell = self.tell(Settle::Soon);
		spin.on_value_changed(move |_| tell());
	}

	fn slider(&self, slider: Slider) {
		let tell = self.tell(Settle::Soon);
		slider.on_slider(move |_| tell());
	}
}

/// What Settings needs from the app besides the config.
#[cfg(not(target_os = "macos"))]
pub struct OptionsContext {
	/// The open document, whose own voice the Audio tab can set.
	pub book: Option<String>,
	pub play_sample: PlaySample,
}

/// `initial` is loaded by the caller, so the config needn't stay locked while Settings is open.
#[cfg(not(target_os = "macos"))]
pub fn show_options_dialog(
	parent: &Frame,
	initial: &OptionsDialogResult,
	context: OptionsContext,
) -> Option<OptionsDialogResult> {
	// TRANSLATORS: Title of the Settings dialog
	let dialog = Dialog::builder(parent, &t("Settings")).build();
	let padding = dialog_padding(&dialog);
	let notebook = Notebook::builder(&dialog).with_style(NotebookStyle::Top).build();
	let page = || Panel::builder(&notebook).build();
	let (general_panel, reading_panel, audio_panel) = (page(), page(), page());
	let (appearance_panel, documents_panel, advanced_panel) = (page(), page(), page());
	let ignored = Changed::ignored();
	let general = general::GeneralTab::new(general_panel, padding, &ignored);
	general.show(&initial.general);
	let reading = reading::ReadingTab::new(reading_panel, padding, &ignored);
	reading.show(&initial.reading);
	let audio =
		audio::AudioTab::new(audio_panel, padding, initial.audio.speech.is_some(), context.play_sample, &ignored);
	audio.show(&initial.audio, context.book.is_some());
	let appearance = appearance::AppearanceTab::new(appearance_panel, padding, &ignored);
	appearance.show(&initial.appearance);
	let documents = documents::DocumentsTab::new(documents_panel, padding, &ignored);
	documents.show(&initial.documents);
	let advanced = advanced::AdvancedTab::new(advanced_panel, padding, &ignored);
	advanced.show(initial.advanced);
	#[cfg(target_os = "windows")]
	let scribe_panel = page();
	#[cfg(target_os = "windows")]
	let scribe = scribe::ScribeTab::new(scribe_panel, padding, &ignored);
	let mut tabs = vec![
		(general_panel, general_label()),
		(reading_panel, reading_label()),
		(audio_panel, audio_label()),
		(appearance_panel, appearance_label()),
		(documents_panel, documents_label()),
	];
	#[cfg(target_os = "windows")]
	tabs.push((scribe_panel, scribe_label()));
	tabs.push((advanced_panel, advanced_label()));
	for (index, (panel, label)) in tabs.iter().enumerate() {
		panel.set_accessibility_label(label);
		#[cfg(target_os = "windows")]
		panel.set_accessibility_role(AccRole::PropertyPage);
		notebook.add_page(panel, label, index == 0, None);
	}
	// TRANSLATORS: Label for the confirmation button
	let (ok_button, cancel_button) = build_ok_cancel_buttons(&dialog, &t("OK"));
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	content_sizer.add(&notebook, 1, SizerFlag::Expand | SizerFlag::All, padding);
	add_ok_cancel_footer(content_sizer, ok_button, cancel_button);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	#[cfg(target_os = "linux")]
	OPEN.set(true);
	let accepted = dialog.show_modal() == ID_OK;
	#[cfg(target_os = "linux")]
	OPEN.set(false);
	let result = accepted.then(|| OptionsDialogResult {
		general: general.values(),
		reading: reading.values(),
		audio: audio.values(),
		appearance: appearance.values(),
		documents: documents.values(),
		advanced: advanced.values(),
	});
	#[cfg(target_os = "windows")]
	if result.is_some() {
		scribe.save(*parent);
	}
	dialog.destroy();
	result
}

fn general_label() -> String {
	// TRANSLATORS: Tab label for the General options panel
	t("General")
}

fn reading_label() -> String {
	// TRANSLATORS: Tab label for the Reading options panel, about moving through and searching a document
	t("Reading")
}

fn audio_label() -> String {
	// TRANSLATORS: Tab label for the Settings panel about playing audio books and narration
	t("Audio")
}

fn appearance_label() -> String {
	// TRANSLATORS: Tab label for the Settings panel about how text looks: font, color, spacing and alignment
	t("Appearance")
}

fn documents_label() -> String {
	// TRANSLATORS: Tab label for the Settings panel about how a file is read, such as whether tables are shown inline
	t("Documents")
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn scribe_label() -> String {
	// TRANSLATORS: Tab label for the Settings panel for signing in to Scribe for Documents, Pneuma Solutions' document conversion service
	t("Scribe")
}

fn advanced_label() -> String {
	// TRANSLATORS: Tab label for the Settings panel with options most people never need, such as the update channel and log level
	t("Advanced")
}

/// A label and a dropdown of `options`, created in that order so the label names the dropdown.
fn labeled_choice(panel: Panel, label_text: &str, options: &[String]) -> (StaticText, Choice) {
	let label = StaticText::builder(&panel).with_label(label_text).build();
	let choice = Choice::builder(&panel).build();
	for option in options {
		choice.append(option);
	}
	(label, choice)
}

/// A label and the control it names, side by side.
fn labeled_row(label: StaticText, control: &impl WxWidget, padding: i32) -> BoxSizer {
	let row = BoxSizer::builder(Orientation::Horizontal).build();
	row.add(&label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, padding);
	row.add(control, 0, SizerFlag::AlignCenterVertical, 0);
	row
}
