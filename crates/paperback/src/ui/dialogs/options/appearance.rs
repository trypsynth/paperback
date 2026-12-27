//! The Appearance tab: how text looks.

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use paperback_core::config::{ConfigManager, ReadabilityFont};
use patois::t;
use wxdragon::prelude::*;

use super::{
	Changed, OPTION_PADDING,
	font::{color_description, font_description, show_font_picker},
	labeled_choice, labeled_row,
};
use crate::ui::{
	dialogs::link_spin_label,
	readability::{LINE_LENGTH_RANGE, PAPER, stored_colour},
};

/// What a line length starts at when it is first turned on: about what a printed book's line holds.
const DEFAULT_LINE_LENGTH: i32 = 70;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppearanceSettings {
	pub word_wrap: bool,
	/// About how many characters a wrapped line may hold, or 0 for lines as wide as the window.
	pub line_length: i32,
	pub readability_font: ReadabilityFont,
	/// A packed RGB colour, or negative for the system's.
	pub bg_color: i32,
	pub line_spacing: i32,
	pub paragraph_spacing: i32,
	pub letter_spacing: i32,
	pub text_alignment: i32,
}

impl AppearanceSettings {
	pub fn load(config: &ConfigManager) -> Self {
		Self {
			word_wrap: config.get_app_bool("word_wrap", false),
			line_length: config.get_app_int("max_line_length", 0),
			readability_font: config.get_readability_font(),
			bg_color: config.get_bg_color(),
			line_spacing: config.get_line_spacing(),
			paragraph_spacing: config.get_paragraph_spacing(),
			letter_spacing: config.get_letter_spacing(),
			text_alignment: config.get_text_alignment(),
		}
	}

	pub fn save(&self, config: &mut ConfigManager) {
		config.set_app_bool("word_wrap", self.word_wrap);
		config.set_app_int("max_line_length", self.line_length);
		config.set_readability_font(&self.readability_font);
		config.set_bg_color(self.bg_color);
		config.set_line_spacing(self.line_spacing);
		config.set_paragraph_spacing(self.paragraph_spacing);
		config.set_letter_spacing(self.letter_spacing);
		config.set_text_alignment(self.text_alignment);
	}
}

pub(super) struct AppearanceTab {
	word_wrap: CheckBox,
	limit_line_length: CheckBox,
	line_length: SpinCtrl,
	line_length_label: StaticText,
	font: Rc<RefCell<ReadabilityFont>>,
	font_preview: StaticText,
	bg_color: Rc<Cell<i32>>,
	bg_preview: StaticText,
	line_spacing: Choice,
	paragraph_spacing: Choice,
	letter_spacing: Choice,
	text_alignment: Choice,
}

impl AppearanceTab {
	pub(super) fn new(panel: Panel, padding: i32, changed: &Changed) -> Self {
		// TRANSLATORS: Option to toggle word wrapping of text
		let word_wrap = CheckBox::builder(&panel).with_label(&t("&Word wrap")).build();
		let limit_line_length =
			// TRANSLATORS: Option to keep wrapped lines to about a set number of characters, in a column in the middle of the window, rather than as wide as the window
			CheckBox::builder(&panel).with_label(&t("Li&mit line length")).build();
		let line_length_label =
			// TRANSLATORS: Label for the number of characters a line may hold when Limit line length is on
			StaticText::builder(&panel).with_label(&t("C&haracters per line:")).build();
		let (shortest, longest) = LINE_LENGTH_RANGE;
		let line_length = SpinCtrl::builder(&panel).with_range(shortest, longest).build();
		link_spin_label(line_length, line_length_label);
		// TRANSLATORS: Label/header for the Font options section
		let font_box = StaticBox::builder(&panel).with_label(&t("Font")).build();
		let font_sizer = StaticBoxSizerBuilder::new_with_box(&font_box, Orientation::Vertical).build();
		let font_preview = StaticText::builder(&font_box).with_label("").build();
		// TRANSLATORS: Button label to pick a font
		let choose_font = Button::builder(&font_box).with_label(&t("Choose &Font...")).build();
		// TRANSLATORS: Button label to restore font settings to default values
		let reset_font = Button::builder(&font_box).with_label(&t("&Reset to Default Font")).build();
		font_sizer.add(&font_preview, 0, SizerFlag::All, OPTION_PADDING);
		font_sizer.add(&choose_font, 0, SizerFlag::All, OPTION_PADDING);
		font_sizer.add(&reset_font, 0, SizerFlag::All, OPTION_PADDING);
		// TRANSLATORS: Label/header for the Background Color options section
		let bg_box = StaticBox::builder(&panel).with_label(&t("Background Color")).build();
		let bg_sizer = StaticBoxSizerBuilder::new_with_box(&bg_box, Orientation::Vertical).build();
		let bg_preview = StaticText::builder(&bg_box).with_label("").build();
		// TRANSLATORS: Button label to pick a background color
		let choose_bg = Button::builder(&bg_box).with_label(&t("Choose &Background Color...")).build();
		// TRANSLATORS: Button label to restore background color to default values
		let reset_bg = Button::builder(&bg_box).with_label(&t("Reset to &Default Background")).build();
		// TRANSLATORS: Button that sets the background to the color of paper: warm off-white, or warm near-black when the system is dark
		let paper_bg = Button::builder(&bg_box).with_label(&t("&Use Paper Color")).build();
		bg_sizer.add(&bg_preview, 0, SizerFlag::All, OPTION_PADDING);
		bg_sizer.add(&choose_bg, 0, SizerFlag::All, OPTION_PADDING);
		bg_sizer.add(&reset_bg, 0, SizerFlag::All, OPTION_PADDING);
		bg_sizer.add(&paper_bg, 0, SizerFlag::All, OPTION_PADDING);
		// TRANSLATORS: Label for the line spacing dropdown
		let (line_spacing_label, line_spacing) = labeled_choice(
			panel,
			&t("&Line spacing:"),
			&[
				// TRANSLATORS: Default spacing option (as opposed to relaxed/wide), shown in the line, paragraph, and letter spacing dropdowns
				t("Normal"),
				// TRANSLATORS: 1.5x line spacing option
				t("1.5×"),
				// TRANSLATORS: Double line spacing option
				t("Double"),
			],
		);
		// TRANSLATORS: Label for the paragraph spacing dropdown
		let (paragraph_spacing_label, paragraph_spacing) = labeled_choice(
			panel,
			&t("&Paragraph spacing:"),
			&[
				// TRANSLATORS: Default spacing option (as opposed to relaxed/wide), shown in the line, paragraph, and letter spacing dropdowns
				t("Normal"),
				// TRANSLATORS: Relaxed paragraph spacing option
				t("Relaxed"),
				// TRANSLATORS: Wide spacing option, shown in the paragraph and letter spacing dropdowns
				t("Wide"),
			],
		);
		// TRANSLATORS: Label for the letter spacing dropdown
		let (letter_spacing_label, letter_spacing) = labeled_choice(
			panel,
			&t("L&etter spacing:"),
			&[
				// TRANSLATORS: Default spacing option (as opposed to relaxed/wide), shown in the line, paragraph, and letter spacing dropdowns
				t("Normal"),
				// TRANSLATORS: Wide spacing option, shown in the paragraph and letter spacing dropdowns
				t("Wide"),
				// TRANSLATORS: Very Wide letter spacing option
				t("Very Wide"),
			],
		);
		// TRANSLATORS: Label for the text alignment dropdown
		let (text_alignment_label, text_alignment) = labeled_choice(
			panel,
			&t("Text &alignment:"),
			&[
				// TRANSLATORS: Left text alignment option
				t("Left"),
				// TRANSLATORS: Center text alignment option
				t("Center"),
				// TRANSLATORS: Right text alignment option
				t("Right"),
				// TRANSLATORS: Justified text alignment option
				t("Justify"),
			],
		);
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add(&word_wrap, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&limit_line_length, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(line_length_label, &line_length, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&font_sizer, 0, SizerFlag::Expand | SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&bg_sizer, 0, SizerFlag::Expand | SizerFlag::All, OPTION_PADDING);
		for (label, choice) in [
			(line_spacing_label, line_spacing),
			(paragraph_spacing_label, paragraph_spacing),
			(letter_spacing_label, letter_spacing),
			(text_alignment_label, text_alignment),
		] {
			sizer.add_sizer(&labeled_row(label, &choice, padding), 0, SizerFlag::All, OPTION_PADDING);
		}
		panel.set_sizer(sizer, true);
		word_wrap.on_toggled(move |_| enable_line_length(word_wrap, limit_line_length, line_length, line_length_label));
		limit_line_length
			.on_toggled(move |_| enable_line_length(word_wrap, limit_line_length, line_length, line_length_label));
		for check in [word_wrap, limit_line_length] {
			changed.check_box(check);
		}
		changed.spin(line_length);
		for choice in [line_spacing, paragraph_spacing, letter_spacing, text_alignment] {
			changed.choice(choice);
		}
		let font = Rc::new(RefCell::new(ReadabilityFont::default()));
		let bg_color = Rc::new(Cell::new(-1));
		let (font_state, font_changed) = (Rc::clone(&font), changed.clone());
		choose_font.on_click(move |_| {
			let current = font_state.borrow().clone();
			if let Some(selected) = show_font_picker(panel, &current) {
				font_preview.set_label(&font_description(&selected));
				*font_state.borrow_mut() = selected;
				font_changed.now();
			}
		});
		let (font_state, font_changed) = (Rc::clone(&font), changed.clone());
		reset_font.on_click(move |_| {
			let default_font = ReadabilityFont::default();
			font_preview.set_label(&font_description(&default_font));
			*font_state.borrow_mut() = default_font;
			font_changed.now();
		});
		let (bg_state, bg_changed) = (Rc::clone(&bg_color), changed.clone());
		choose_bg.on_click(move |_| {
			// TRANSLATORS: Title of the system dialog for picking a background color
			let mut picker = ColourDialog::builder(&panel).with_title(&t("Choose a color"));
			if let Some(colour) = stored_colour(bg_state.get()) {
				picker = picker.with_initial_colour(colour);
			}
			let picker = picker.build();
			if picker.show_modal() == ID_OK
				&& let Some(c) = picker.get_colour()
			{
				let packed = (i32::from(c.r) << 16) | (i32::from(c.g) << 8) | i32::from(c.b);
				bg_state.set(packed);
				bg_preview.set_label(&color_description(packed));
				bg_changed.now();
			}
		});
		for (button, colour) in [(reset_bg, -1), (paper_bg, PAPER)] {
			let (bg_state, bg_changed) = (Rc::clone(&bg_color), changed.clone());
			button.on_click(move |_| {
				bg_state.set(colour);
				bg_preview.set_label(&color_description(colour));
				bg_changed.now();
			});
		}
		Self {
			word_wrap,
			limit_line_length,
			line_length,
			line_length_label,
			font,
			font_preview,
			bg_color,
			bg_preview,
			line_spacing,
			paragraph_spacing,
			letter_spacing,
			text_alignment,
		}
	}

	pub(super) fn show(&self, settings: &AppearanceSettings) {
		self.word_wrap.set_value(settings.word_wrap);
		self.limit_line_length.set_value(settings.line_length > 0);
		self.line_length.set_value(if settings.line_length > 0 { settings.line_length } else { DEFAULT_LINE_LENGTH });
		enable_line_length(self.word_wrap, self.limit_line_length, self.line_length, self.line_length_label);
		self.line_spacing.set_selection(settings.line_spacing.clamp(0, 2).unsigned_abs());
		self.paragraph_spacing.set_selection(settings.paragraph_spacing.clamp(0, 2).unsigned_abs());
		self.letter_spacing.set_selection(settings.letter_spacing.clamp(0, 2).unsigned_abs());
		self.text_alignment.set_selection(settings.text_alignment.clamp(0, 3).unsigned_abs());
		self.font_preview.set_label(&font_description(&settings.readability_font));
		self.bg_preview.set_label(&color_description(settings.bg_color));
		self.font.borrow_mut().clone_from(&settings.readability_font);
		self.bg_color.set(settings.bg_color);
	}

	pub(super) fn values(&self) -> AppearanceSettings {
		let selection = |choice: &Choice| choice.get_selection().and_then(|i| i32::try_from(i).ok()).unwrap_or(0);
		AppearanceSettings {
			word_wrap: self.word_wrap.is_checked(),
			line_length: if self.limit_line_length.is_checked() { self.line_length.value() } else { 0 },
			readability_font: self.font.borrow().clone(),
			bg_color: self.bg_color.get(),
			line_spacing: selection(&self.line_spacing),
			paragraph_spacing: selection(&self.paragraph_spacing),
			letter_spacing: selection(&self.letter_spacing),
			text_alignment: selection(&self.text_alignment),
		}
	}
}

/// Lines only wrap short with word wrap on, and the number only counts with the limit on.
fn enable_line_length(word_wrap: CheckBox, limit_line_length: CheckBox, line_length: SpinCtrl, label: StaticText) {
	limit_line_length.enable(word_wrap.is_checked());
	line_length.enable(word_wrap.is_checked() && limit_line_length.is_checked());
	label.enable(word_wrap.is_checked() && limit_line_length.is_checked());
}
