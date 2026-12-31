//! The versions a book holds, such as translations of the same text: one to read, and which to pass over on the way to the next or previous one.

use std::{cell::Cell, rc::Rc};

use paperback_core::document::Rendition;
use patois::t;
use wx_utils::form::Form;
use wxdragon::prelude::*;

use super::{add_ok_cancel_footer, build_ok_cancel_buttons};
use crate::ui::once;

const READY_CHECK_MS: i32 = 50;

/// `current` is selected at first. `read` starts reading the version chosen, and the dialog stays open until `is_ready`. Returns by version whether to pass over it, or `None` if cancelled.
pub fn show_versions_dialog(
	parent: &Frame,
	versions: &[Rendition],
	current: usize,
	passed_over: &[bool],
	read: impl Fn(usize) + 'static,
	is_ready: impl Fn() -> bool + 'static,
) -> Option<Vec<bool>> {
	// TRANSLATORS: Title of the dialog listing the versions a book holds, such as translations of the same text
	let dialog = Dialog::builder(parent, &t("Versions")).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let form = Form::new(dialog);
	// TRANSLATORS: Label for the list of versions a book holds, such as translations of the same text. Those checked are the ones Next Version and Previous Version go through.
	let label = t("&Versions of this document:");
	let list = form.labeled_above(&label, true, |parent| CheckListBox::builder(parent).build());
	#[cfg(target_os = "macos")]
	list.set_accessibility_label(label.replace('&', "").trim_end_matches(':').trim());
	for (index, (version, passed_over)) in (0..).zip(versions.iter().zip(passed_over)) {
		list.append(&version.label);
		list.check(index, !passed_over);
	}
	list.set_selection(u32::try_from(current).unwrap_or_default(), true);
	// TRANSLATORS: Button in the Versions dialog that continues reading in the selected version
	let (ok_button, cancel_button) = build_ok_cancel_buttons(&dialog, &t("&Read"));
	add_ok_cancel_footer(form.sizer(), ok_button, cancel_button);
	let is_any_checked = move || (0..list.get_count()).any(|index| list.is_checked(index));
	ok_button.enable(is_any_checked());
	list.on_toggled(move |_| ok_button.enable(is_any_checked()));
	let waiting = Rc::new(Cell::new(false));
	let is_ready: Rc<dyn Fn() -> bool> = Rc::new(is_ready);
	let choose = {
		let waiting = Rc::clone(&waiting);
		Rc::new(move || {
			if !is_any_checked() {
				return;
			}
			if let Some(version) = list.get_selection() {
				read(version as usize);
			}
			if !waiting.replace(true) {
				close_when_ready(dialog, Rc::clone(&waiting), Rc::clone(&is_ready));
			}
		})
	};
	let choose_on_double_click = Rc::clone(&choose);
	list.on_double_clicked(move |_| choose_on_double_click());
	ok_button.on_click(move |event| {
		// Handled here, so the dialog doesn't close by itself.
		event.event.skip(false);
		choose();
	});
	dialog.set_sizer_and_fit(form.sizer(), true);
	dialog.centre();
	list.set_focus();
	let result = dialog.show_modal();
	waiting.set(false);
	(result == ID_OK).then(|| (0..).zip(versions).map(|(index, _)| !list.is_checked(index)).collect())
}

/// Closes the dialog as with OK once `is_ready`, unless it has stopped `waiting` by then.
fn close_when_ready(dialog: Dialog, waiting: Rc<Cell<bool>>, is_ready: Rc<dyn Fn() -> bool>) {
	if !waiting.get() {
		return;
	}
	if is_ready() {
		waiting.set(false);
		dialog.end_modal(ID_OK);
	} else {
		once::after(&dialog, READY_CHECK_MS, move || close_when_ready(dialog, waiting, is_ready));
	}
}
