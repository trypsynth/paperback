use patois::t;
use wxdragon::prelude::*;

use super::{
	MainWindow, dialogs,
	hotkey::{self, InFront},
};
use crate::ipc::IpcCommand;

impl MainWindow {
	pub fn handle_ipc_command(&self, command: IpcCommand) {
		tracing::info!(command = ?command, "received IPC command");
		let mut web_view_dialog = None;
		dialogs::ACTIVE_WEB_VIEW.with(|v| {
			web_view_dialog = v.get();
		});
		if let Some(parent_dialog) = web_view_dialog {
			wx_utils::show_warning(
				&parent_dialog,
				// TRANSLATORS: Message shown when the user tries to perform an action while a help/documentation Web View window is open
				t("Paperback cannot perform any actions while Web View is open."),
				// TRANSLATORS: Title of a warning dialog
				&t("Warning"),
			);
			return;
		}
		match command {
			IpcCommand::Activate => {
				self.activate_from_ipc();
			}
			IpcCommand::ToggleVisibility => {
				self.toggle_visibility();
			}
			IpcCommand::Open(target) => {
				self.activate_from_ipc();
				self.open_target(target, false);
				self.frame.raise();
				self.doc_manager.lock().unwrap().focus_document_text();
			}
		}
	}

	fn toggle_visibility(&self) {
		match hotkey::in_front(&self.visibility) {
			// Left up, so choosing a file or changing settings isn't cut off halfway.
			#[cfg(target_os = "linux")]
			InFront::FileChooser => {}
			#[cfg(target_os = "linux")]
			InFront::Paperback if dialogs::is_settings_open() => {}
			InFront::Paperback if self.frame.is_shown() => {
				// With a dialog open the two are hidden together; otherwise the window is minimized,
				// which "Minimize to system tray" can take on to the tray.
				if self.visibility.has_dialog() {
					self.visibility.hide();
				} else {
					self.frame.iconize(true);
				}
			}
			_ => self.activate_from_ipc(),
		}
	}

	fn activate_from_ipc(&self) {
		self.visibility.come_forward();
		#[cfg(target_os = "linux")]
		hotkey::bring_app_forward();
		self.frame.request_user_attention(UserAttentionFlag::Info);
		// Off Windows `has_dialog` can't see a modal, and the hotkey can come inside one holding the manager, where locking it hung the app; the dialog keeps the focus then anyway.
		if !self.visibility.has_dialog()
			&& let Ok(dm) = self.doc_manager.try_lock()
		{
			dm.restore_focus();
		}
		// Back from the tray, the icon goes until Paperback is minimized there again.
		#[cfg(target_os = "windows")]
		if let Some(icon) = self.tray.borrow().as_ref() {
			icon.hide();
		}
	}
}
