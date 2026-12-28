#[cfg(any(target_os = "windows", target_os = "linux"))]
use std::cell::RefCell;
use std::{
	cell::Cell,
	path::Path,
	rc::{Rc, Weak},
	sync::Mutex,
	time::SystemTime,
};

use paperback_core::config::ConfigManager;
use patois::t;
use ship_shape::ui::bring_to_front_after_update;
use wx_utils::tray::Visibility;
use wxdragon::{prelude::*, timer::Timer};

#[cfg(target_os = "windows")]
use super::tray;
use super::{
	background, commands, dialogs,
	document_manager::{DocumentManager, DocumentTab, display_title, tab_index_for_key},
	find::{self, FindDialogState},
	help, icon, menu, menu_ids, navigation, sleep_timer, window_geometry,
};
#[cfg(target_os = "macos")]
use crate::macos_audio;
#[cfg(target_os = "windows")]
use crate::windows_audio;
use crate::{
	config_ext::{UpdateChannel, get_update_channel, set_update_refused},
	ipc::Target,
	updater,
};

#[cfg(target_os = "windows")]
mod audio_events;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod ipc;
mod links;
mod menu_edit;
mod menu_events;
mod menu_file;
mod menu_go;
mod menu_tools;
mod menu_view;
mod parser_ready;
mod restore;
mod window_events;
pub use links::{download_again, open_links};
pub(crate) use parser_ready::{ensure_parser_ready_for_path, resolve_zip_path};

#[cfg(any(target_os = "windows", target_os = "linux"))]
mod hotkey;
#[cfg(any(target_os = "windows", target_os = "linux"))]
use hotkey::{HotkeyHandle, re_register_hotkey, start_hotkey_listener};

use crate::ui::navigation::announce;

pub struct MainWindow {
	frame: Frame,
	doc_manager: Rc<Mutex<DocumentManager>>,
	config: Rc<Mutex<ConfigManager>>,
	/// Hides the window and brings it back along with whichever dialog the user was in.
	#[cfg_attr(target_os = "macos", expect(dead_code, reason = "only the IPC code reads it, and macOS has none"))]
	visibility: Rc<Visibility>,
	#[cfg(target_os = "windows")]
	tray: tray::TrayIcon,
	live_region_label: StaticText,
	_find_dialog: Rc<Mutex<Option<FindDialogState>>>,
	#[cfg(any(target_os = "windows", target_os = "linux"))]
	_hotkey_handle: Rc<RefCell<Option<HotkeyHandle>>>,
	/// `Timer`'s `Drop` destroys the `wxTimer`, so recurring timers must live as long as the window.
	_timers: Vec<Rc<Timer<Frame>>>,
}

impl MainWindow {
	/// For background callbacks (e.g. OCR), which can't hold an `Rc` and reach the window via [`crate::ui::app::main_window_from_ptr`].
	pub(crate) fn document_manager(&self) -> &Rc<Mutex<DocumentManager>> {
		&self.doc_manager
	}

	/// True while something up the UI thread's stack, usually a modal dialog, holds the document manager or the config.
	pub(crate) fn locks_held(&self) -> bool {
		self.doc_manager.try_lock().is_err() || self.config.try_lock().is_err()
	}

	pub fn new(config: Rc<Mutex<ConfigManager>>) -> Self {
		// TRANSLATORS: Main window title when no document is open
		let app_title = t("Paperback");
		let frame = Frame::builder().with_title(&app_title).build();
		window_geometry::apply_defaults(&frame);
		// On Windows the exe's icon resource covers the taskbar; this is the title bar and Alt+Tab icon, and the only icon elsewhere.
		if let Some(bitmap) = icon::frame_bitmap() {
			frame.set_icon(&bitmap);
		}
		frame.create_status_bar(1, 0, -1, "statusbar");
		// TRANSLATORS: Default status bar text when no document is open
		frame.set_status_text(&t("Ready"), 0);
		let menu_bar = menu::create_menu_bar(&config.lock().unwrap());
		frame.set_menu_bar(menu_bar);
		menu::update_menu_item_states(&frame, false);
		menu::update_reopen_state(&frame, false);
		let panel = Panel::builder(&frame).build();
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		let live_region_label = StaticText::builder(&panel).with_label("").with_size(Size::new(0, 0)).build();
		live_region_label.show(false);
		let _ = live_region::set_live_region(&live_region_label);
		let notebook = Notebook::builder(&panel).with_style(NotebookStyle::Top).build();
		#[cfg(windows)]
		notebook.msw_disable_composited();
		sizer.add(&notebook, 1, SizerFlag::Expand | SizerFlag::All, 0);
		panel.set_sizer(sizer, true);
		// Shared by the frame's char hook, the macOS event monitor and the menu dispatcher so a command can tell a shortcut from a menu click. See `menu_events::bind_key_source`.
		let from_keyboard = Rc::new(Cell::new(false));
		let doc_manager = Rc::new_cyclic(|this| {
			Mutex::new(DocumentManager::new(
				frame,
				notebook,
				Rc::clone(&config),
				live_region_label,
				Rc::clone(&from_keyboard),
				Weak::clone(this),
			))
		});
		let find_dialog = Rc::new(Mutex::new(None));
		#[cfg(target_os = "windows")]
		windows_audio::watch_default_output();
		#[cfg(target_os = "macos")]
		macos_audio::watch_default_output();
		#[cfg(any(target_os = "windows", target_os = "linux"))]
		let hotkey_handle = Rc::new(RefCell::new(start_hotkey_listener(config.lock().unwrap().get_hotkey().as_ref())));
		let timers = Self::bind_menu_events(
			&frame,
			&doc_manager,
			&config,
			&find_dialog,
			live_region_label,
			&from_keyboard,
			#[cfg(any(target_os = "windows", target_os = "linux"))]
			&hotkey_handle,
		);
		menu_events::bind_key_source(&frame, &config, &doc_manager, live_region_label, Rc::clone(&from_keyboard));
		#[cfg(target_os = "macos")]
		{
			super::mac_shortcuts::keep_editing_keys_for_controls(frame);
			let dm = Rc::clone(&doc_manager);
			let dm_for_key = Rc::clone(&doc_manager);
			let dm_for_unavailable = Rc::clone(&doc_manager);
			super::mac_shortcuts::install(
				frame,
				Rc::clone(&config),
				Rc::clone(&from_keyboard),
				move || dm.try_lock().is_ok_and(|dm| dm.active_tab().is_some_and(|tab| tab.text_ctrl.has_focus())),
				move || {
					if let Ok(mut dm) = dm_for_key.try_lock() {
						dm.catch_caret_up();
					}
				},
				move |id| {
					super::availability::unavailable(id, &dm_for_unavailable)
						.map(|missing| super::availability::announce(missing, live_region_label))
						.is_some()
				},
			);
		}
		#[cfg(not(target_os = "windows"))]
		window_events::bind_tab_cycling(&frame, &doc_manager, live_region_label);
		window_events::bind_document_events(frame, &doc_manager, live_region_label);
		let visibility = Rc::new(Visibility::new(frame));
		#[cfg(target_os = "windows")]
		let tray = tray::TrayIcon::default();
		#[cfg(target_os = "windows")]
		tray::bind_tray_events(frame, &visibility, &doc_manager, &config, &tray);
		#[cfg(target_os = "windows")]
		window_events::bind_input_lang_change();
		window_events::bind_teardown(
			frame,
			&doc_manager,
			&config,
			&timers,
			#[cfg(any(target_os = "windows", target_os = "linux"))]
			&hotkey_handle,
		);
		restore::schedule_restore_documents(frame, Rc::clone(&doc_manager), Rc::clone(&config), live_region_label);
		Self {
			frame,
			doc_manager,
			config,
			visibility,
			#[cfg(target_os = "windows")]
			tray,
			live_region_label,
			_find_dialog: find_dialog,
			#[cfg(any(target_os = "windows", target_os = "linux"))]
			_hotkey_handle: hotkey_handle,
			_timers: timers,
		}
	}

	pub fn show(&self) {
		window_geometry::restore(&self.frame, &self.config.lock().unwrap());
		self.frame.show(true);
		let raised = bring_to_front_after_update(&self.frame);
		if ship_shape::relaunched_after_update() {
			tracing::info!(raised, "relaunched after an update");
		}
	}

	#[cfg(target_os = "macos")]
	pub fn show_from_dock(&self) {
		self.frame.show(true);
		self.frame.raise();
		self.doc_manager.lock().unwrap().restore_focus();
	}

	pub(super) fn note_update_refused(&self, at: SystemTime) {
		let mut config = self.config.lock().unwrap();
		set_update_refused(&mut config, at);
		// Paperback may be killed, or its computer shut down, before it would next save.
		config.flush();
	}

	/// Asks the dialog open over the window to close, as Escape would, and returns whether there was one. Only Windows can tell.
	pub fn close_dialog(&self) -> bool {
		self.visibility.close_dialog()
	}

	pub fn check_for_updates(&self, silent: bool, channel: UpdateChannel) {
		updater::run_update_check(&self.frame, silent, channel);
	}

	pub fn open_file(&self, path: &Path, quit_if_picker_closed: bool) -> bool {
		let Some(path) = resolve_zip_path(&self.frame, path, &self.config, quit_if_picker_closed) else {
			return false;
		};
		if !self.ensure_parser_ready(&path) {
			return false;
		}
		self.doc_manager.lock().unwrap().open_file(&self.doc_manager, &path)
	}

	pub fn open_target(&self, target: Target, quit_if_picker_closed: bool) {
		match target {
			Target::File(path) => {
				self.open_file(&path, quit_if_picker_closed);
			}
			Target::Link(link) => open_links(&self.frame, &self.doc_manager, &self.config, vec![link]),
		}
	}

	pub const fn frame(&self) -> &Frame {
		&self.frame
	}

	pub(super) fn announce_update_restart(&self) {
		live_region::announce(self.live_region_label, &t("Installing the update. Paperback will restart."));
	}

	fn ensure_parser_ready(&self, path: &Path) -> bool {
		ensure_parser_ready_for_path(&self.frame, path, &self.config)
	}
}

/// Announces the next tab itself because `close_document`'s `set_selection` fires `on_page_changing` under the manager lock, which suppresses the usual switch announcement.
pub(crate) fn close_active_document_announced(dm: &mut DocumentManager, live_region_label: StaticText) {
	let Some(index) = dm.active_tab_index() else {
		return;
	};
	let next = dm.active_index_after_closing(index).and_then(|i| dm.get_tab(i)).map(display_title);
	// Only once it has closed: closing an unsaved scan asks first, and Cancel leaves the reader where they were.
	if dm.close_document(index, true)
		&& let Some(next) = &next
	{
		announce(live_region_label, next);
	}
}

pub(crate) fn rebuild_menu_bar(
	frame: &Frame,
	doc_manager: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let menu_bar = menu::create_menu_bar(&config.lock().unwrap());
	frame.set_menu_bar(menu_bar);
	let dm_ref = doc_manager.lock().unwrap();
	let has_docs = dm_ref.tab_count() > 0;
	let has_reopen = dm_ref.has_recently_closed();
	drop(dm_ref);
	menu::update_menu_item_states(frame, has_docs);
	menu::update_reopen_state(frame, has_reopen);
}

pub(crate) fn update_title_from_manager(frame: &Frame, dm: &DocumentManager) {
	if let Some(tab) = dm.active_tab() {
		// Document first: the taskbar and Alt+Tab truncate a title's end, so app-first titles make every book look the same.
		// TRANSLATORS: Window title when a document is open; {} is the document title
		let template = t("{} - Paperback");
		frame.set_title(&template.replace("{}", &display_title(tab)));
		#[cfg(target_os = "macos")]
		frame.set_represented_filename(&tab.local_path().to_string_lossy());
	} else {
		// TRANSLATORS: Main window title when no document is open
		frame.set_title(&t("Paperback"));
		#[cfg(target_os = "macos")]
		frame.set_represented_filename("");
	}
	dm.update_status_bar();
}
