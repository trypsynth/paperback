//! The Documents tab: how a file is read. Changing any of these reads open documents again.

use paperback_core::{config::ConfigManager, document::PageLayout, math::MathForm, parser::braille};
use patois::t;
use wxdragon::prelude::*;

use super::{Changed, OPTION_PADDING, labeled_row};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentSettings {
	pub render_tables_inline: bool,
	pub page_layout: PageLayout,
	pub strip_running_text: bool,
	pub markdown_dollar_math: bool,
	pub braille_table: &'static str,
	pub keep_braille: bool,
	pub math_form: MathForm,
	pub hide_images: bool,
	pub remove_blank_lines: bool,
	pub mark_links: bool,
}

impl DocumentSettings {
	/// Whether going from `self` to `other` needs open documents read again, rather than only shown again, as the way math is shown, hiding images, removing blank lines and marking links do.
	pub fn reads_differently(&self, other: &Self) -> bool {
		let shown_as_other = Self {
			math_form: other.math_form,
			hide_images: other.hide_images,
			remove_blank_lines: other.remove_blank_lines,
			mark_links: other.mark_links,
			..self.clone()
		};
		shown_as_other != *other
	}

	pub fn load(config: &ConfigManager) -> Self {
		Self {
			render_tables_inline: config.get_app_bool("render_tables_inline", true),
			page_layout: config.get_page_layout(),
			strip_running_text: config.get_app_bool("strip_running_text", true),
			markdown_dollar_math: config.get_app_bool("markdown_dollar_math", true),
			braille_table: braille::chosen_table(&config.get_app_string("braille_table", braille::DEFAULT_TABLE)),
			keep_braille: config.get_app_bool("keep_braille", false),
			math_form: config.get_math_form(),
			hide_images: config.get_app_bool("hide_images", false),
			remove_blank_lines: config.get_app_bool("remove_blank_lines", false),
			mark_links: config.get_app_bool("mark_links", true),
		}
	}

	pub fn save(&self, config: &mut ConfigManager) {
		config.set_app_bool("render_tables_inline", self.render_tables_inline);
		config.set_page_layout(self.page_layout);
		config.set_app_bool("strip_running_text", self.strip_running_text);
		config.set_app_bool("markdown_dollar_math", self.markdown_dollar_math);
		config.set_app_string("braille_table", self.braille_table);
		config.set_app_bool("keep_braille", self.keep_braille);
		config.set_math_form(self.math_form);
		config.set_app_bool("hide_images", self.hide_images);
		config.set_app_bool("remove_blank_lines", self.remove_blank_lines);
		config.set_app_bool("mark_links", self.mark_links);
	}
}

fn layout_label(layout: PageLayout) -> String {
	match layout {
		// TRANSLATORS: Page layout choice in the Documents tab of Settings: PDF and XPS pages are read in the order the document gives, from its tags where it has them, with wrapped lines joined into paragraphs
		PageLayout::Automatic => t("Automatic"),
		// TRANSLATORS: Page layout choice in the Documents tab of Settings: the document's own reading order is ignored and the columns of each page are found from where the text sits, then read one after the other. It suits documents whose text is read out of order, such as two-column layouts
		PageLayout::Columns => t("By columns, ignoring the document's own order"),
		// TRANSLATORS: Page layout choice in the Documents tab of Settings: like reading by columns, but every line is kept apart instead of joined into paragraphs, which suits code, poetry and lists of clauses whose line breaks are the content
		PageLayout::Lines => t("By columns, keeping every line apart"),
		// TRANSLATORS: Page layout choice in the Documents tab of Settings: PDF and XPS pages are read in the order the document gives, like Automatic, but every line is kept apart instead of joined into paragraphs. No columns are looked for, so a table whose cells wrap over several lines keeps each cell together
		PageLayout::DrawnLines => t("In the document's own order, keeping every line apart"),
	}
}

fn form_label(form: MathForm) -> String {
	match form {
		// TRANSLATORS: Choice in the dropdown "Show math as:": formulas are written in AsciiMath, a plain text notation, such as x^2 + 1/2. AsciiMath is a name; don't translate it
		MathForm::AsciiMath => t("AsciiMath"),
		// TRANSLATORS: Choice in the dropdown "Show math as:": formulas are written out in words, such as "x squared plus one half"
		MathForm::Words => t("Plain words"),
		// TRANSLATORS: Choice in the dropdown "Show math as:": formulas are written in Nemeth Code, the braille code for math used mainly in the United States, in Unicode braille
		MathForm::Nemeth => t("Nemeth braille"),
		// TRANSLATORS: Choice in the dropdown "Show math as:": formulas are written in Unified English Braille, in Unicode braille
		MathForm::Ueb => t("Unified English Braille"),
	}
}

pub(super) struct DocumentsTab {
	render_tables_inline: CheckBox,
	page_layout: Choice,
	strip_running_text: CheckBox,
	markdown_dollar_math: CheckBox,
	braille_table: Choice,
	keep_braille: CheckBox,
	math_form: Choice,
	hide_images: CheckBox,
	remove_blank_lines: CheckBox,
	mark_links: CheckBox,
}

impl DocumentsTab {
	pub(super) fn new(panel: Panel, padding: i32, changed: &Changed) -> Self {
		let note_text = if changed.applies_each_change() {
			// TRANSLATORS: Note at the top of the Documents page of Settings on macOS, whose options change how a file is read, and where each change applies as it's made
			t("Changing these reads your open documents again.")
		} else {
			// TRANSLATORS: Note at the top of the Documents tab of Settings, whose options change how a file is read
			t("Changing these reads your open documents again when you press OK.")
		};
		let note = StaticText::builder(&panel).with_label(&note_text).build();
		// A screen reader skips text that can't take focus, but reads a property page's description as focus moves into it, as NVDA's own settings panels do.
		panel.set_accessibility_description(&note_text);
		let render_tables_inline =
			// TRANSLATORS: Option to render tables inline rather than showing a placeholder link
			CheckBox::builder(&panel).with_label(&t("Render tables &inline")).build();
		// TRANSLATORS: Label for the dropdown choosing how the pages of PDF and XPS documents are put in reading order and paragraphs, for every document not given a page layout of its own in the View menu
		let page_layout_label_text = t("Page &layout of PDF and XPS documents:");
		let page_layout_label = StaticText::builder(&panel).with_label(&page_layout_label_text).build();
		let page_layout = Choice::builder(&panel).build();
		for layout in PageLayout::ALL {
			page_layout.append(&layout_label(layout));
		}
		let strip_running_text = CheckBox::builder(&panel)
			// TRANSLATORS: Option to take the headers and footers a document repeats on every page out of the text, in documents laid out as pages, such as PDFs. Turning it off keeps them, which suits a document whose page-edge lines are content.
			.with_label(&t("Remove repeated page &headers and footers"))
			.build();
		let markdown_dollar_math = CheckBox::builder(&panel)
			// TRANSLATORS: Option to read text between dollar signs in Markdown documents, such as $x^2$, as a math formula. Turning it off keeps the dollar signs as plain text, which suits documents that use them for other things, such as shell variables or prices.
			.with_label(&t("Read text between dollar signs as &math in Markdown"))
			.build();
		// TRANSLATORS: Label for the dropdown choosing the braille code that Braille Ready Files (BRF) and PEF books are written in, so Paperback can turn their braille back into print
		let braille_table_label_text = t("&Braille code of BRF and PEF books:");
		let braille_table_label = StaticText::builder(&panel).with_label(&braille_table_label_text).build();
		let braille_table = Choice::builder(&panel).build();
		// Frozen because on Windows each append resizes the drop-down, which made Settings take two seconds to open with 322 tables; thawing resizes it once.
		braille_table.freeze();
		for table in braille::braille_tables() {
			braille_table.append(&table.label());
		}
		braille_table.thaw();
		let keep_braille = CheckBox::builder(&panel)
			// TRANSLATORS: Option to show BRF, PEF, eBraille and BARD braille books as their braille, in Unicode braille, instead of turning them into print. It suits reading on a braille display, where the screen reader would otherwise turn the print back into braille; speech reads the cells as braille patterns. The braille code above still says which braille the books are written in.
			.with_label(&t("&Keep braille books in braille, for reading on a braille display"))
			.build();
		// TRANSLATORS: Label for the dropdown choosing how the math formulas in documents are written in the text
		let math_form_label_text = t("Show ma&th as:");
		let math_form_label = StaticText::builder(&panel).with_label(&math_form_label_text).build();
		let math_form = Choice::builder(&panel).build();
		for form in MathForm::ALL {
			math_form.append(&form_label(form));
		}
		let hide_images = CheckBox::builder(&panel)
			// TRANSLATORS: Option to leave the pictures and figures of a document, and their descriptions, out of the text, so reading and the G key don't stop at them. Scanned pages and comic pages keep theirs, since there the picture is the page. Bookmarks stay where they are either way.
			.with_label(&t("Hide im&ages and figures"))
			.build();
		let remove_blank_lines = CheckBox::builder(&panel)
			// TRANSLATORS: Option to leave every blank line out of plain text and RTF documents. With it off, several blank lines in a row are shown as one. Bookmarks stay where they are either way. TXT and RTF are file formats; don't translate them
			.with_label(&t("Remove blank lines from T&XT and RTF documents"))
			.build();
		let mark_links = CheckBox::builder(&panel)
			// TRANSLATORS: Option (Windows and macOS only), on by default, to mark the links in a document's text as links, which makes screen readers say "link" on them while reading. Turning it off reads them as ordinary text; they can still be moved between, listed and followed.
			.with_label(&t("Mark li&nks in the text"))
			.build();
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add(&note, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&render_tables_inline, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(page_layout_label, &page_layout, padding), 0, SizerFlag::All, OPTION_PADDING);
		for check in [&strip_running_text, &markdown_dollar_math] {
			sizer.add(check, 0, SizerFlag::All, OPTION_PADDING);
		}
		sizer.add_sizer(&labeled_row(braille_table_label, &braille_table, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&keep_braille, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(math_form_label, &math_form, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&hide_images, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&remove_blank_lines, 0, SizerFlag::All, OPTION_PADDING);
		// Linux's reading control has no link marking.
		if cfg!(any(target_os = "windows", target_os = "macos")) {
			sizer.add(&mark_links, 0, SizerFlag::All, OPTION_PADDING);
		} else {
			mark_links.show(false);
		}
		panel.set_sizer(sizer, true);
		for check in [
			render_tables_inline,
			strip_running_text,
			markdown_dollar_math,
			keep_braille,
			hide_images,
			remove_blank_lines,
			mark_links,
		] {
			changed.check_box(check);
		}
		for choice in [page_layout, braille_table, math_form] {
			changed.choice(choice);
		}
		Self {
			render_tables_inline,
			page_layout,
			strip_running_text,
			markdown_dollar_math,
			braille_table,
			keep_braille,
			math_form,
			hide_images,
			remove_blank_lines,
			mark_links,
		}
	}

	pub(super) fn show(&self, settings: &DocumentSettings) {
		self.render_tables_inline.set_value(settings.render_tables_inline);
		let layout_index =
			PageLayout::ALL.iter().position(|layout| *layout == settings.page_layout).unwrap_or_default();
		self.page_layout.set_selection(u32::try_from(layout_index).unwrap_or_default());
		self.strip_running_text.set_value(settings.strip_running_text);
		self.markdown_dollar_math.set_value(settings.markdown_dollar_math);
		let table_index = braille::braille_tables()
			.iter()
			.position(|table| table.file_name() == settings.braille_table)
			.unwrap_or_default();
		self.braille_table.set_selection(u32::try_from(table_index).unwrap_or_default());
		self.keep_braille.set_value(settings.keep_braille);
		let form_index = MathForm::ALL.iter().position(|form| *form == settings.math_form).unwrap_or_default();
		self.math_form.set_selection(u32::try_from(form_index).unwrap_or_default());
		self.hide_images.set_value(settings.hide_images);
		self.remove_blank_lines.set_value(settings.remove_blank_lines);
		self.mark_links.set_value(settings.mark_links);
	}

	pub(super) fn values(&self) -> DocumentSettings {
		DocumentSettings {
			render_tables_inline: self.render_tables_inline.is_checked(),
			page_layout: self
				.page_layout
				.get_selection()
				.and_then(|index| PageLayout::ALL.get(index as usize).copied())
				.unwrap_or_default(),
			strip_running_text: self.strip_running_text.is_checked(),
			markdown_dollar_math: self.markdown_dollar_math.is_checked(),
			braille_table: self
				.braille_table
				.get_selection()
				.and_then(|index| braille::braille_tables().get(index as usize))
				.map_or(braille::DEFAULT_TABLE, |table| table.file_name()),
			keep_braille: self.keep_braille.is_checked(),
			math_form: self
				.math_form
				.get_selection()
				.and_then(|index| MathForm::ALL.get(index as usize).copied())
				.unwrap_or_default(),
			hide_images: self.hide_images.is_checked(),
			remove_blank_lines: self.remove_blank_lines.is_checked(),
			mark_links: self.mark_links.is_checked(),
		}
	}
}
