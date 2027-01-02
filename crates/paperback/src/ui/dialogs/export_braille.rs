use std::{rc::Rc, sync::Mutex};

use paperback_core::{
	config::ConfigManager,
	export::brf::{BrfOptions, DEFAULT_CELLS_PER_LINE, DEFAULT_LINES_PER_PAGE},
	parser::braille::{self, BrailleTable},
};
use patois::t;
use wxdragon::prelude::*;

use super::{add_ok_cancel_footer, bind_enter_confirms, build_ok_cancel_buttons, dialog_padding, link_spin_label};

const TABLE_KEY: &str = "export_braille_table";
const CELLS_KEY: &str = "export_braille_cells_per_line";
const LINES_KEY: &str = "export_braille_lines_per_page";

/// From narrow pocket displays to the widest embossers.
const CELLS_PER_LINE: (i32, i32) = (10, 100);
const LINES_PER_PAGE: (i32, i32) = (5, 100);

/// The table of the last export, or before there is one, the table braille books are read with.
pub(super) fn last_table(config: &ConfigManager) -> &'static str {
	let reading_table = config.get_app_string("braille_table", braille::DEFAULT_TABLE);
	braille::chosen_six_dot_table(&config.get_app_string(TABLE_KEY, &reading_table))
}

pub(super) fn remember_table(config: &mut ConfigManager, table: &str) {
	config.set_app_string(TABLE_KEY, table);
}

/// The choices last made here, or before there are any, letter-size paper.
fn last_options(config: &ConfigManager) -> BrfOptions {
	let size = |key, default: usize, (least, most): (i32, i32)| {
		let default = i32::try_from(default).unwrap_or(most);
		usize::try_from(config.get_app_int(key, default).clamp(least, most)).unwrap_or_default()
	};
	BrfOptions {
		table: last_table(config),
		cells_per_line: size(CELLS_KEY, DEFAULT_CELLS_PER_LINE, CELLS_PER_LINE),
		lines_per_page: size(LINES_KEY, DEFAULT_LINES_PER_PAGE, LINES_PER_PAGE),
	}
}

fn remember(config: &mut ConfigManager, options: &BrfOptions) {
	remember_table(config, options.table);
	config.set_app_int(CELLS_KEY, i32::try_from(options.cells_per_line).unwrap_or(CELLS_PER_LINE.1));
	config.set_app_int(LINES_KEY, i32::try_from(options.lines_per_page).unwrap_or(LINES_PER_PAGE.1));
}

/// A book already in braille keeps it, so it isn't `asks_table`.
pub fn show_export_braille_dialog(
	parent: &Frame,
	config: &Rc<Mutex<ConfigManager>>,
	asks_table: bool,
) -> Option<BrfOptions> {
	let last = last_options(&config.lock().unwrap());
	// TRANSLATORS: Title of the dialog asking for the braille code and page size when exporting a document to braille
	let dialog = Dialog::builder(parent, &t("Export to Braille")).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = dialog_padding(&dialog);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let tables: Vec<&BrailleTable> = braille::six_dot_tables().collect();
	let table_choice = asks_table.then(|| add_table_choice(dialog, content_sizer, &tables, last.table));
	let spin = |label: &str, (least, most): (i32, i32), value: usize| {
		let label = StaticText::builder(&dialog).with_label(label).build();
		let control = SpinCtrl::builder(&dialog)
			.with_range(least, most)
			.with_style(SpinCtrlStyle::Default | SpinCtrlStyle::ProcessEnter)
			.build();
		control.set_value(i32::try_from(value).unwrap_or(most));
		link_spin_label(control, label);
		bind_enter_confirms(&dialog, control);
		add_row(content_sizer, label, &control, padding);
		control
	};
	// TRANSLATORS: Label for how many braille cells fit on a line of the page or the braille display, when exporting a document to braille
	let cells = spin(&t("&Cells per line:"), CELLS_PER_LINE, last.cells_per_line);
	// TRANSLATORS: Label for how many lines of braille fit on a page, when exporting a document to braille
	let lines = spin(&t("&Lines per page:"), LINES_PER_PAGE, last.lines_per_page);
	// TRANSLATORS: Label for the button that continues to the save dialog
	let (ok_button, cancel_button) = build_ok_cancel_buttons(&dialog, &t("Export"));
	add_ok_cancel_footer(content_sizer, ok_button, cancel_button);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	match &table_choice {
		Some(choice) => choice.set_focus(),
		None => cells.set_focus(),
	}
	if dialog.show_modal() != ID_OK {
		return None;
	}
	let size = |control: SpinCtrl, (least, most): (i32, i32)| {
		usize::try_from(control.value().clamp(least, most)).unwrap_or_default()
	};
	let options = BrfOptions {
		table: table_choice
			.and_then(|choice| choice.get_selection())
			.and_then(|index| tables.get(index as usize))
			.map_or(last.table, |table| table.file_name()),
		cells_per_line: size(cells, CELLS_PER_LINE),
		lines_per_page: size(lines, LINES_PER_PAGE),
	};
	remember(&mut config.lock().unwrap(), &options);
	Some(options)
}

pub(super) fn add_table_choice(dialog: Dialog, sizer: BoxSizer, tables: &[&BrailleTable], selected: &str) -> Choice {
	// TRANSLATORS: Label for the dropdown choosing the braille code, such as Unified English Braille, that a document is exported in
	let label = StaticText::builder(&dialog).with_label(&t("&Braille code:")).build();
	let choice = Choice::builder(&dialog).build();
	choice.freeze();
	for table in tables {
		choice.append(&table.label());
	}
	choice.thaw();
	let selected = tables.iter().position(|table| table.file_name() == selected).unwrap_or_default();
	choice.set_selection(u32::try_from(selected).unwrap_or_default());
	add_row(sizer, label, &choice, dialog_padding(&dialog));
	choice
}

pub(super) fn add_row(sizer: BoxSizer, label: StaticText, control: &impl WxWidget, padding: i32) {
	let row = BoxSizer::builder(Orientation::Horizontal).build();
	row.add(&label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 5);
	row.add(control, 1, SizerFlag::Expand, 0);
	sizer.add_sizer(&row, 0, SizerFlag::Expand | SizerFlag::All, padding);
}

/// Whether to export with a table that has no braille for much of the document.
pub fn confirm_wrong_table(parent: &Frame, title: &str) -> bool {
	// TRANSLATORS: Question asked when the braille code chosen for exporting a document has no braille for many of its letters, as when an English code is chosen for a Russian book. No goes back to choose another code.
	let message = t(
		"This braille code has no braille for many of the letters in this document, so they would be exported as full cells. It may be for another language. Export anyway?",
	);
	let dialog = MessageDialog::builder(parent, &message, title)
		.with_style(
			MessageDialogStyle::YesNo
				| MessageDialogStyle::NoDefault
				| MessageDialogStyle::IconWarning
				| MessageDialogStyle::Centre,
		)
		.build();
	dialog.show_modal() == ID_YES
}

#[cfg(test)]
mod tests {
	use super::*;

	fn config() -> (tempfile::TempDir, ConfigManager) {
		let dir = tempfile::tempdir().unwrap();
		let mut config = ConfigManager::new();
		assert!(config.initialize(dir.path().join("Paperback.toml")));
		(dir, config)
	}

	#[test]
	fn the_first_export_starts_from_the_table_books_are_read_with() {
		let (_dir, mut config) = config();
		assert_eq!(last_options(&config), BrfOptions::default());
		config.set_app_string("braille_table", "de-g2.ctb");
		assert_eq!(last_options(&config).table, "de-g2.ctb");
		config.set_app_string("braille_table", "de-de-comp8.ctb");
		assert_eq!(last_options(&config).table, braille::DEFAULT_TABLE);
	}

	#[test]
	fn the_next_export_starts_from_the_last_one() {
		let (_dir, mut config) = config();
		let options = BrfOptions { table: "fr-bfu-g2.ctb", cells_per_line: 32, lines_per_page: 28 };
		remember(&mut config, &options);
		config.set_app_string("braille_table", "de-g2.ctb");
		assert_eq!(last_options(&config), options);
	}

	#[test]
	fn a_size_out_of_range_is_brought_into_it() {
		let (_dir, mut config) = config();
		config.set_app_int(CELLS_KEY, -4);
		config.set_app_int(LINES_KEY, 5000);
		let options = last_options(&config);
		assert_eq!((options.cells_per_line, options.lines_per_page), (10, 100));
	}
}
