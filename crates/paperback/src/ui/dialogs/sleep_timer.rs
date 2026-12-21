use patois::t;
use wxdragon::prelude::*;

use super::{add_ok_cancel_footer, bind_enter_confirms, build_ok_cancel_buttons, dialog_padding, link_spin_label};

pub fn show_sleep_timer_dialog(parent: &Frame, initial_duration: i32) -> Option<i32> {
	// TRANSLATORS: Title of the Sleep Timer dialog
	let dialog = Dialog::builder(parent, &t("Sleep Timer")).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = dialog_padding(&dialog);
	// TRANSLATORS: Label for the input field where users enter the number of minutes for the sleep timer.
	let label = StaticText::builder(&dialog).with_label(&t("&Minutes:")).build();
	let input_ctrl = SpinCtrl::builder(&dialog)
		.with_range(1, 999)
		.with_style(SpinCtrlStyle::Default | SpinCtrlStyle::ProcessEnter)
		.build();
	input_ctrl.set_value(initial_duration.clamp(1, 999));
	link_spin_label(input_ctrl, label);
	bind_enter_confirms(&dialog, input_ctrl);
	let input_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	input_sizer.add(&label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 5);
	input_sizer.add(&input_ctrl, 1, SizerFlag::Expand, 0);
	// TRANSLATORS: Button to confirm and start the sleep timer with the custom minutes entered
	let (ok_button, cancel_button) = build_ok_cancel_buttons(&dialog, &t("Start"));
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	content_sizer.add_sizer(&input_sizer, 0, SizerFlag::Expand | SizerFlag::All, padding);
	add_ok_cancel_footer(content_sizer, ok_button, cancel_button);
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	input_ctrl.set_focus();
	if dialog.show_modal() == ID_OK { Some(input_ctrl.value()) } else { None }
}
