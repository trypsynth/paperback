use std::{ops::RangeInclusive, rc::Rc, sync::Mutex};

use paperback_core::{
	config::{CELLS_PER_LINE, ConfigManager, LINES_PER_PAGE},
	export::brf::BrfOptions,
	parser::braille::{self, BrailleTable},
};
use patois::t;
use wxdragon::prelude::*;

use super::{add_ok_cancel_footer, bind_enter_confirms, build_ok_cancel_buttons, dialog_padding, link_spin_label};

/// A book already in braille keeps it, so it isn't `asks_table`.
pub fn show_export_braille_dialog(
	parent: &Frame,
	config: &Rc<Mutex<ConfigManager>>,
	asks_table: bool,
) -> Option<BrfOptions> {
	let last = config.lock().unwrap().last_brf_options();
	// TRANSLATORS: Title of the dialog asking for the braille code and page size when exporting a document to braille
	let dialog = Dialog::builder(parent, &t("Export to Braille")).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = dialog_padding(&dialog);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let tables: Vec<&BrailleTable> = braille::six_dot_tables().collect();
	let table_choice = asks_table.then(|| add_table_choice(dialog, content_sizer, &tables, last.table));
	let spin = |label: &str, range: RangeInclusive<i32>, value: usize| {
		let (least, most) = range.into_inner();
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
	let size = |control: SpinCtrl, range: RangeInclusive<i32>| {
		let (least, most) = range.into_inner();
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
	config.lock().unwrap().remember_brf_options(&options, asks_table);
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
