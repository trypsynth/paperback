use std::{cell::RefCell, rc::Rc};

use paperback_core::config::KeyChord;
#[cfg(target_os = "windows")]
use patchboard::Hotkeys;
use wx_utils::tray::Visibility;

#[cfg(target_os = "linux")]
use self::x11::GlobalHotkeys;
#[cfg(target_os = "linux")]
pub(super) use self::x11::bring_app_forward;
use crate::ipc::IpcCommand;

#[cfg(target_os = "linux")]
mod x11;

#[cfg(target_os = "windows")]
pub(super) type HotkeyHandle = Hotkeys<()>;
#[cfg(target_os = "linux")]
pub(super) type HotkeyHandle = GlobalHotkeys;

/// `None` when there is no hotkey or it couldn't be registered, nearly always because another program holds it.
pub(super) fn start_hotkey_listener(hotkey: Option<KeyChord>) -> Option<HotkeyHandle> {
	register(hotkey?, || {
		// The hotkey thread mustn't touch the window, so the toggle is handed to the UI thread.
		wx_tasks::post_to_ui(|| {
			if let Some(window) = super::super::app::main_window_from_ptr() {
				window.handle_ipc_command(IpcCommand::ToggleVisibility);
			}
		});
	})
}

#[cfg(target_os = "windows")]
fn register(hotkey: KeyChord, on_press: impl Fn() + Send + 'static) -> Option<HotkeyHandle> {
	let hotkeys = Hotkeys::new(move |&()| on_press());
	match hotkeys.register(hotkey, ()) {
		Ok(()) => Some(hotkeys),
		Err(error) => {
			tracing::warn!(%hotkey, %error, "the window hotkey could not be registered");
			None
		}
	}
}

#[cfg(target_os = "linux")]
fn register(hotkey: KeyChord, on_press: impl Fn() + Send + 'static) -> Option<HotkeyHandle> {
	let handle = GlobalHotkeys::register(hotkey, on_press);
	if handle.is_none() {
		tracing::warn!(%hotkey, "the window hotkey could not be registered");
	}
	handle
}

pub(super) fn re_register_hotkey(hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>, hotkey: Option<KeyChord>) {
	// Released before registering again, or the new registration would find the chord still taken.
	drop(hotkey_handle.borrow_mut().take());
	*hotkey_handle.borrow_mut() = start_hotkey_listener(hotkey);
}

/// What the window in front is, which decides what the hotkey does.
pub(super) enum InFront {
	Elsewhere,
	/// The main window, or a dialog of Paperback's own over it.
	Paperback,
	/// GTK's dialog for choosing a file to open or save to.
	#[cfg(target_os = "linux")]
	FileChooser,
}

#[cfg(target_os = "windows")]
pub(super) fn in_front(visibility: &Visibility) -> InFront {
	if visibility.is_active() { InFront::Paperback } else { InFront::Elsewhere }
}

#[cfg(target_os = "linux")]
pub(super) fn in_front(_visibility: &Visibility) -> InFront {
	x11::in_front()
}
