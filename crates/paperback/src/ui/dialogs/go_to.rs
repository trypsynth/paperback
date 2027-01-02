use std::{cell::Cell, rc::Rc};

use live_region::LiveRegion;
use patois::t;
use wxdragon::prelude::*;

use crate::ui::navigation::announce;

pub(super) struct NumberEntry {
	pub ctrl: TextCtrl,
	current: i32,
	min: i32,
	max: i32,
	result: Rc<Cell<Option<i32>>>,
}

impl NumberEntry {
	/// A text field rather than a spin control, since out-of-range values must be rejected rather than clamped and `+n`/`-n` has no spinner equivalent.
	pub fn new(dialog: Dialog, current: i32, min: i32, max: i32) -> Self {
		let ctrl =
			TextCtrl::builder(&dialog).with_value(&current.to_string()).with_style(TextCtrlStyle::ProcessEnter).build();
		restrict_to_number_input(ctrl);
		Self { ctrl, current, min, max, result: Rc::new(Cell::new(None)) }
	}

	pub fn resolve(&self) -> Option<i32> {
		resolve_number(&self.ctrl.get_value(), self.current, self.min, self.max)
	}

	pub fn result(&self) -> Option<i32> {
		self.result.get()
	}

	pub fn focus(&self) {
		self.ctrl.set_focus();
		self.ctrl.select_all();
	}

	pub fn submit(&self, dialog: Dialog, live_region: LiveRegion, out_of_range: &str) {
		let Some(value) = self.resolve() else {
			announce(live_region, out_of_range);
			self.focus();
			return;
		};
		self.result.set(Some(value));
		dialog.end_modal(ID_OK);
	}
}

pub(super) struct NumberPrompt<'a> {
	pub title: &'a str,
	pub label: &'a str,
	pub out_of_range: &'a str,
	pub current: i32,
	pub min: i32,
	pub max: i32,
}

pub(super) fn show_number_dialog(parent: &Frame, prompt: &NumberPrompt, live_region: LiveRegion) -> Option<i32> {
	let NumberPrompt { title, label, current, min, max, .. } = *prompt;
	let out_of_range = prompt.out_of_range.to_string();
	show_text_dialog(parent, title, label, &current.to_string(), true, live_region, move |text| {
		resolve_number(text, current, min, max).ok_or_else(|| out_of_range.clone())
	})
}

/// `numbers_only` keeps other keys out of the field. `resolve` gives the destination, or else what to announce while the dialog stays open.
pub(super) fn show_text_dialog<T: Copy + 'static>(
	parent: &Frame,
	title: &str,
	label: &str,
	value: &str,
	numbers_only: bool,
	live_region: LiveRegion,
	resolve: impl Fn(&str) -> Result<T, String> + 'static,
) -> Option<T> {
	let dialog = Dialog::builder(parent, title).build();
	let _destroy = super::DestroyOnDrop(dialog);
	let padding = super::dialog_padding(&dialog);
	let label = StaticText::builder(&dialog).with_label(label).build();
	let entry = TextCtrl::builder(&dialog).with_value(value).with_style(TextCtrlStyle::ProcessEnter).build();
	if numbers_only {
		restrict_to_number_input(entry);
	}
	let entry_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	entry_sizer.add(&label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 5);
	entry_sizer.add(&entry, 1, SizerFlag::Expand, 0);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();
	content_sizer.add_sizer(&entry_sizer, 0, SizerFlag::Expand | SizerFlag::All, padding);
	let result = Rc::new(Cell::new(None));
	let result_for_submit = Rc::clone(&result);
	add_go_cancel_footer(dialog, content_sizer, entry, move || match resolve(&entry.get_value()) {
		Ok(target) => {
			result_for_submit.set(Some(target));
			dialog.end_modal(ID_OK);
		}
		Err(message) => {
			announce(live_region, message);
			entry.set_focus();
			entry.select_all();
		}
	});
	dialog.set_sizer_and_fit(content_sizer, true);
	dialog.centre();
	entry.set_focus();
	entry.select_all();
	if dialog.show_modal() == ID_OK { result.get() } else { None }
}

/// Go gets a non-stock ID so a click cannot end the modal before `submit` has had a chance to reject the entry.
pub(super) fn add_go_cancel_footer(
	dialog: Dialog,
	content_sizer: BoxSizer,
	entry: TextCtrl,
	submit: impl Fn() + 'static,
) {
	let padding = super::dialog_padding(&dialog);
	let submit = Rc::new(submit);
	// TRANSLATORS: Label for the button that jumps to the entered position (a line, page, or percentage, depending on the dialog)
	let go_button = Button::builder(&dialog).with_label(&t("Go")).build();
	// TRANSLATORS: Label for the cancellation button
	let cancel_button = Button::builder(&dialog).with_id(ID_CANCEL).with_label(&t("Cancel")).build();
	dialog.set_escape_id(ID_CANCEL);
	go_button.set_default();
	let submit_for_enter = Rc::clone(&submit);
	entry.bind_internal(EventType::TEXT_ENTER, move |event| {
		event.skip(false);
		submit_for_enter();
	});
	go_button.on_click(move |_| submit());
	let button_sizer = StdDialogButtonSizerBuilder::new().build();
	button_sizer.set_affirmative_button(&go_button);
	button_sizer.set_cancel_button(&cancel_button);
	button_sizer.realize();
	content_sizer.add_sizer(&button_sizer, 0, SizerFlag::Expand | SizerFlag::All, padding);
}

pub(super) fn resolve_number(text: &str, current: i32, min: i32, max: i32) -> Option<i32> {
	let trimmed = text.trim();
	if trimmed.is_empty() {
		return None;
	}
	let (sign, digits) = match trimmed.as_bytes()[0] {
		b'+' | b'-' => (trimmed.as_bytes()[0], &trimmed[1..]),
		_ => (0, trimmed),
	};
	let amount = digits.parse::<i64>().ok()?;
	let current = i64::from(current);
	let resolved = match sign {
		b'+' => current.checked_add(amount)?,
		b'-' => current.checked_sub(amount)?,
		_ => amount,
	};
	if (i64::from(min)..=i64::from(max)).contains(&resolved) { i32::try_from(resolved).ok() } else { None }
}

/// Non-printable keys pass so navigation and shortcuts keep working; characters outside Latin-1 report no key code and slip through, but submit still rejects them.
fn restrict_to_number_input(ctrl: TextCtrl) {
	ctrl.bind_internal(EventType::CHAR, move |event| {
		let key = event.get_key_code().unwrap_or(0);
		let allowed = event.control_down()
			|| event.cmd_down()
			|| key < i32::from(b' ')
			|| key == WXK_DELETE
			|| key >= WXK_START
			|| (i32::from(b'0')..=i32::from(b'9')).contains(&key)
			|| key == i32::from(b'+')
			|| key == i32::from(b'-');
		event.skip(allowed);
	});
}

#[cfg(test)]
mod tests {
	use super::resolve_number;

	#[test]
	fn absolute_values_resolve_and_reject_out_of_range() {
		assert_eq!(resolve_number("5", 10, 1, 100), Some(5));
		assert_eq!(resolve_number(" 42 ", 10, 1, 100), Some(42));
		assert_eq!(resolve_number("0", 10, 1, 100), None);
		assert_eq!(resolve_number("0", 40, 0, 100), Some(0));
		assert_eq!(resolve_number("100", 40, 0, 100), Some(100));
		assert_eq!(resolve_number("101", 10, 1, 100), None);
		assert_eq!(resolve_number("99999999999", 10, 1, 100), None);
	}

	#[test]
	fn relative_offsets_resolve_from_the_current_value() {
		assert_eq!(resolve_number("+5", 10, 1, 100), Some(15));
		assert_eq!(resolve_number("-3", 10, 1, 100), Some(7));
		assert_eq!(resolve_number("+0", 10, 1, 100), Some(10));
		assert_eq!(resolve_number("-0", 10, 1, 100), Some(10));
	}

	#[test]
	fn relative_offsets_out_of_range_are_rejected() {
		assert_eq!(resolve_number("-20", 10, 1, 100), None);
		assert_eq!(resolve_number("+100", 10, 1, 100), None);
		assert_eq!(resolve_number("-60", 45, 0, 100), None);
	}

	#[test]
	fn garbage_is_rejected() {
		assert_eq!(resolve_number("", 10, 1, 100), None);
		assert_eq!(resolve_number("   ", 10, 1, 100), None);
		assert_eq!(resolve_number("abc", 10, 1, 100), None);
		assert_eq!(resolve_number("5+3", 10, 1, 100), None);
		assert_eq!(resolve_number("+", 10, 1, 100), None);
		assert_eq!(resolve_number("-", 10, 1, 100), None);
	}
}
