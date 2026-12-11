use patois::t;
use wxdragon::prelude::*;

use super::{add_ok_cancel_footer, build_ok_cancel_buttons, dialog_padding};

pub enum ChoiceAction {
	DesktopShortcut,
	MakeDefault(&'static [&'static str]),
	AddPbToPath,
}

pub struct SetupChoice {
	pub label: String,
	pub action: ChoiceAction,
	pub default_checked: bool,
}

pub fn show_linux_setup_dialog(parent: &Frame, choices: &[SetupChoice]) -> Option<Vec<bool>> {
	// TRANSLATORS: Title of the one-time dialog offering to set Paperback up, shown the first time it's run from an AppImage
	let title = t("Set Up Paperback");
	let dialog = Dialog::builder(parent, &title).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = dialog_padding(&dialog);
	// TRANSLATORS: Explains the checkbox list below in the Linux setup dialog
	let intro_text = t("Choose how to set up Paperback:");
	let intro = StaticText::builder(&dialog).with_label(&intro_text).build();
	let list = CheckListBox::builder(&dialog).with_size(Size::new(520, 160)).build();
	for choice in choices {
		list.append(&choice.label);
	}
	for (index, choice) in choices.iter().enumerate() {
		list.check(u32::try_from(index).unwrap_or(u32::MAX), choice.default_checked);
	}
	// TRANSLATORS: Confirms the choices in the Linux setup dialog and applies them
	let (ok_button, cancel_button) = build_ok_cancel_buttons(&dialog, &t("Set Up"));
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	content_sizer.add(&intro, 0, SizerFlag::All, padding / 2);
	content_sizer.add(&list, 1, SizerFlag::Expand | SizerFlag::All, padding / 2);
	add_ok_cancel_footer(content_sizer, ok_button, cancel_button);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	list.set_focus();
	if dialog.show_modal() != ID_OK {
		return None;
	}
	Some((0..choices.len()).map(|index| list.is_checked(u32::try_from(index).unwrap_or(u32::MAX))).collect())
}
