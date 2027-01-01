//! The row under a scanned document's text, for adding pages to it while it's read (#1420, #1424). The Scanning window is only there until the first page is.

use patois::t;
use wxdragon::prelude::*;

use super::dialogs::scan::Buttons;

const PADDING: i32 = 6;

#[derive(Clone, Copy)]
pub struct ScanRow {
	pub panel: Panel,
	status: StaticText,
	/// "Scan Next Page" for the flatbed, "Scan More" for the feeder, and with an ellipsis when the scanner has to be chosen first.
	pub next: Button,
	pub rescan: Button,
	pub skip: Button,
	pub stop: Button,
	pub save: Button,
}

/// What the row's first button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
	/// The scan isn't being added to, so its settings come first.
	Choose,
	Page,
	Feed,
}

impl ScanRow {
	pub fn build(parent: Panel) -> Self {
		let panel = Panel::builder(&parent).build();
		let status = StaticText::builder(&panel).build();
		let button = |label: &str| Button::builder(&panel).with_label(label).build();
		let next = button(&next_label(Next::Choose));
		// TRANSLATORS: Button in the Scanning window that scans the last page again
		let rescan = button(&without_mnemonic(&t("&Rescan")));
		// TRANSLATORS: Button in the Scanning window that goes on without scanning the last page again
		let skip = button(&without_mnemonic(&t("S&kip")));
		// TRANSLATORS: Button in the Scanning window that stops the scan in progress
		let stop = button(&without_mnemonic(&t("S&top")));
		// TRANSLATORS: Button that saves a scanned document before closing it
		let save = button(&without_mnemonic(&t("&Save...")));
		let buttons = BoxSizer::builder(Orientation::Horizontal).build();
		for button in [next, rescan, skip, stop, save] {
			buttons.add(&button, 0, SizerFlag::Right, PADDING);
		}
		let content = BoxSizer::builder(Orientation::Vertical).build();
		content.add(&status, 0, SizerFlag::Expand | SizerFlag::Bottom, PADDING);
		content.add_sizer(&buttons, 0, SizerFlag::Expand, 0);
		panel.set_sizer(content, true);
		status.hide();
		Self { panel, status, next, rescan, skip, stop, save }
	}

	/// `unsaved` offers Save, which a scan kept somewhere doesn't need, as its pages go straight into it. The focus moves only from a button that is no longer there.
	pub fn show_buttons(&self, next: Next, buttons: Buttons, unsaved: bool) {
		let focused = self.focused_button();
		let label = next_label(next);
		if self.next.get_label() != label {
			self.next.set_label(&label);
		}
		self.stop.show(buttons.scanning);
		self.next.show(buttons.next());
		self.rescan.show(buttons.rescan());
		self.skip.show(buttons.skip());
		self.save.show(unsaved && !buttons.scanning);
		self.lay_out();
		if focused.is_some_and(|button| !button.is_shown()) {
			self.focus();
		}
	}

	pub fn set_status(&self, message: &str) {
		self.status.set_label(message);
		self.status.wrap(self.panel.get_client_size().width);
		self.status.show(!message.is_empty());
		self.lay_out();
	}

	/// On the button that goes on with the scan.
	pub fn focus(&self) {
		if let Some(button) = [self.stop, self.next, self.rescan].into_iter().find(WxWidget::is_shown) {
			button.set_focus();
		}
	}

	/// macOS presses a button with Space alone, but these take turns under the reader's finger, as the Scanning window's do.
	#[cfg(target_os = "macos")]
	pub fn press_with_return(&self, presses: [(Button, Box<dyn Fn()>); 5]) {
		self.panel.bind_internal(EventType::CHAR_HOOK, move |event| {
			let pressed = matches!(event.get_key_code(), Some(WXK_RETURN | WXK_NUMPAD_ENTER));
			let focused = presses.iter().find(|(button, _)| pressed && button.has_focus());
			event.skip(focused.is_none());
			if let Some((_, press)) = focused {
				press();
			}
		});
	}

	pub fn has_focus(&self) -> bool {
		self.focused_button().is_some()
	}

	pub fn focused_button(&self) -> Option<Button> {
		[self.next, self.rescan, self.skip, self.stop, self.save].into_iter().find(WxWidget::has_focus)
	}

	fn lay_out(&self) {
		self.panel.layout();
		if let Some(parent) = self.panel.get_parent() {
			parent.layout();
		}
	}
}

fn next_label(next: Next) -> String {
	match next {
		// TRANSLATORS: Button under a scanned document that opens the scanner's settings to add pages to it
		Next::Choose => t("Scan More..."),
		// TRANSLATORS: Button in the Scanning window that scans the next page on the flatbed
		Next::Page => without_mnemonic(&t("Scan &Next Page")),
		// TRANSLATORS: Button in the Scanning window that runs the document feeder again for more pages
		Next::Feed => without_mnemonic(&t("Scan &More")),
	}
}

/// In the main window, Alt and a letter belongs to the menus. Chinese and Japanese put theirs in brackets after the label.
fn without_mnemonic(label: &str) -> String {
	let mut plain = label.to_string();
	if let Some(start) = plain.find("(&")
		&& let Some(length) = plain[start..].find(')')
	{
		plain.replace_range(start..=start + length, "");
	}
	plain.replace('&', "")
}

/// The text over the row, if the document has one. Also after the text control has been made again, which puts it last in the tab order.
pub fn arrange(panel: Panel, text: TextCtrl, row: Option<ScanRow>) {
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	sizer.add(&text, 1, SizerFlag::Expand | SizerFlag::All, 0);
	// First, since the sizer it replaces still has the row in it.
	panel.set_sizer(sizer, true);
	if let Some(row) = row {
		sizer.add(&row.panel, 0, SizerFlag::Expand | SizerFlag::All, PADDING);
		text.move_before_in_tab_order(&row.panel);
	}
}

#[cfg(test)]
mod tests {
	use super::without_mnemonic;

	#[test]
	fn a_label_loses_its_letter_for_alt() {
		assert_eq!(without_mnemonic("Scan &Next Page"), "Scan Next Page");
		assert_eq!(without_mnemonic("停止(&T)"), "停止");
		assert_eq!(without_mnemonic("保存(&S)..."), "保存...");
		assert_eq!(without_mnemonic("Stop"), "Stop");
	}
}
