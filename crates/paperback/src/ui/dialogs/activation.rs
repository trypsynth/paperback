use objc2_app_kit::NSButton;
use wxdragon::prelude::*;

/// Cocoa data views can swallow keypad Enter before the default button, and wxWidgets may report keypad Enter as Return depending on the keyboard layout.
pub(super) fn bind_enter_button(dialog: Dialog, button: Button) {
	bind_enter(dialog, move || {
		if !button.is_enabled() {
			return false;
		}
		// wxWidgets owns this live NSButton and we are on the UI thread; a native click lets the OK handler resolve the selection before closing.
		unsafe {
			let native_button = &*button.get_handle().cast::<NSButton>();
			native_button.performClick(None);
		}
		true
	});
}

/// Runs `action` on Return or keypad Enter, for a dialog with no default button to click. `action` returns whether it used the key.
pub(super) fn bind_enter(dialog: Dialog, action: impl Fn() -> bool + 'static) {
	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		let is_enter = matches!(event.get_key_code(), Some(WXK_RETURN | WXK_NUMPAD_ENTER));
		if is_enter && !event.control_down() && !event.alt_down() && action() {
			event.skip(false);
		} else {
			event.skip(true);
		}
	});
}

/// wxWidgets only closes a dialog on Escape or Command-period by clicking a visible Cancel button, so a dialog without one needs this. Its close button already ends it with `ID_CANCEL`.
pub(super) fn bind_escape_closes(dialog: Dialog) {
	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		let key = event.get_key_code();
		if key == Some(WXK_ESCAPE) || (key == Some(i32::from(b'.')) && event.cmd_down()) {
			event.skip(false);
			dialog.end_modal(ID_CANCEL);
		} else {
			event.skip(true);
		}
	});
}
