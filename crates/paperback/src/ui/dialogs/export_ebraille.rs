use std::{cell::RefCell, rc::Rc, sync::Mutex};

use paperback_core::{
	config::ConfigManager,
	export::ebraille::{BookDetail, BookDetails, EbrailleOptions},
	parser::braille::{self, BrailleTable},
};
use patois::t;
use wxdragon::prelude::*;

use super::{
	add_ok_cancel_footer, dialog_padding,
	export_braille::{add_row, add_table_choice},
};

fn message_for(missing: BookDetail) -> String {
	match missing {
		// TRANSLATORS: Error shown when exporting to eBraille without a title for the book
		BookDetail::Title => t("Enter the book's title."),
		// TRANSLATORS: Error shown when exporting to eBraille without an author for the book
		BookDetail::Author => t("Enter the book's author."),
		// TRANSLATORS: Error shown when exporting to eBraille without a copyright date, or with one that isn't a year or a full date
		BookDetail::CopyrightDate => {
			t("Enter the book's copyright date as a year, like 2004, or a date, like 2004-10-31.")
		}
		// TRANSLATORS: Error shown when exporting to eBraille without saying who is making the braille
		BookDetail::Producer => t("Enter who is making the braille, such as your name."),
	}
}

/// Starts from `details`, except for who makes the braille, which is whoever did last. A book in braille whose code is known keeps it, so it isn't `asks_table`.
pub fn show_export_ebraille_dialog(
	parent: &Frame,
	config: &Rc<Mutex<ConfigManager>>,
	asks_table: bool,
	details: &BookDetails,
) -> Option<EbrailleOptions> {
	let (last_table, last_producer) = {
		let config = config.lock().unwrap();
		(config.last_ebraille_table(), config.last_braille_producer())
	};
	// TRANSLATORS: Title of the dialog asking about the book when exporting a document to eBraille, the DAISY Consortium's format for braille books. "eBraille" is its name
	let title = t("Export to eBraille");
	let dialog = Dialog::builder(parent, &title).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = dialog_padding(&dialog);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let tables: Vec<&BrailleTable> = braille::ebraille_tables().collect();
	let table_choice = asks_table.then(|| add_table_choice(dialog, content_sizer, &tables, last_table));
	let field = |label: &str, value: &str| {
		let label = StaticText::builder(&dialog).with_label(label).build();
		let control =
			TextCtrl::builder(&dialog).with_value(value).with_size(dialog.from_dip(Size::new(300, -1))).build();
		add_row(content_sizer, label, &control, padding);
		control
	};
	// TRANSLATORS: Label for the field with the book's title, when exporting a document to eBraille
	let title_field = field(&t("&Title:"), &details.title);
	// TRANSLATORS: Label for the field with the book's author, when exporting a document to eBraille
	let author_field = field(&t("&Author:"), &details.author);
	// TRANSLATORS: Label for the field with the copyright date of the book being exported to eBraille, which is a year or a full date
	let date_field = field(&t("&Copyright year or date:"), &details.copyright_date);
	// TRANSLATORS: Label for the field with the person or organization making the braille, when exporting a document to eBraille
	let producer_field = field(&t("Braille &made by:"), &last_producer);
	// TRANSLATORS: Checkbox in the dialog for exporting to eBraille. Unchecked, the exported file says it holds only part of the book
	let complete = CheckBox::builder(&dialog).with_label(&t("This is the &whole book")).build();
	complete.set_value(details.is_complete);
	content_sizer.add(&complete, 0, SizerFlag::All, padding);
	// Not a stock ID, or a click would close the dialog before what was typed is looked at.
	// TRANSLATORS: Label for the button that continues to the save dialog
	let export_button = Button::builder(&dialog).with_label(&t("Export")).build();
	// TRANSLATORS: Label for the cancellation button
	let cancel_button = Button::builder(&dialog).with_id(ID_CANCEL).with_label(&t("Cancel")).build();
	dialog.set_escape_id(ID_CANCEL);
	export_button.set_default();
	let result = Rc::new(RefCell::new(None));
	let result_for_export = Rc::clone(&result);
	export_button.on_click(move |_| {
		let details = BookDetails {
			title: title_field.get_value(),
			author: author_field.get_value(),
			copyright_date: date_field.get_value(),
			producer: producer_field.get_value(),
			is_complete: complete.get_value(),
		}
		.trimmed();
		if let Some(missing) = details.missing() {
			wx_utils::show_error(&dialog, message_for(missing), &title);
			let field = match missing {
				BookDetail::Title => title_field,
				BookDetail::Author => author_field,
				BookDetail::CopyrightDate => date_field,
				BookDetail::Producer => producer_field,
			};
			field.set_focus();
			field.select_all();
			return;
		}
		*result_for_export.borrow_mut() = Some(details);
		dialog.end_modal(ID_OK);
	});
	add_ok_cancel_footer(content_sizer, export_button, cancel_button);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	match &table_choice {
		Some(choice) => choice.set_focus(),
		None => title_field.set_focus(),
	}
	if dialog.show_modal() != ID_OK {
		return None;
	}
	let details = result.take()?;
	let table = table_choice
		.and_then(|choice| choice.get_selection())
		.and_then(|index| tables.get(index as usize))
		.map_or(last_table, |table| table.file_name());
	let options = EbrailleOptions { table, details };
	config.lock().unwrap().remember_ebraille_options(&options, asks_table);
	Some(options)
}
