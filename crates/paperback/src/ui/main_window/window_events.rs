#[cfg(any(target_os = "windows", target_os = "linux"))]
use std::cell::RefCell;
use std::{rc::Rc, sync::Mutex};

use paperback_core::config::ConfigManager;
#[cfg(target_os = "macos")]
use wxdragon::utils;
use wxdragon::{prelude::*, timer::Timer};

#[cfg(any(target_os = "windows", target_os = "linux"))]
use super::HotkeyHandle;
use super::{
	DocumentManager, close_active_document_announced, display_title, menu, tab_index_for_key,
	update_title_from_manager, window_geometry,
};
#[cfg(not(target_os = "windows"))]
use crate::ui::availability;
use crate::{
	problem_report,
	ui::{navigation::announce, scan_session},
};

pub(super) fn bind_document_events(
	frame: Frame,
	doc_manager: &Rc<Mutex<DocumentManager>>,
	live_region_label: StaticText,
) {
	let notebook = *doc_manager.lock().unwrap().notebook();
	let dm = Rc::clone(doc_manager);
	notebook.on_page_changing(move |event| {
		let Ok(dm_ref) = dm.try_lock() else {
			return;
		};
		if !dm_ref.notebook().has_focus()
			&& let Some(new_index) = event.get_selection()
			&& let Ok(new_index) = usize::try_from(new_index)
			&& let Some(tab) = dm_ref.get_tab(new_index)
		{
			announce(live_region_label, display_title(tab));
		}
	});
	let dm = Rc::clone(doc_manager);
	notebook.on_page_changed(move |_event| {
		let Ok(mut dm_ref) = dm.try_lock() else {
			return;
		};
		dm_ref.finish_page_change(true);
	});
	let dm_for_activate = Rc::clone(doc_manager);
	frame.on_activate(move |event| {
		event.skip(true);
		if let WindowEventData::Activate(activate) = &event {
			if activate.is_active() {
				// The read-only RichEdit emits no focus event on reactivation, so screen readers would say "pane"; fire the MSAA focus event ourselves.
				#[cfg(target_os = "windows")]
				if let Ok(dm) = dm_for_activate.try_lock() {
					dm.restore_focus();
					dm.announce_focus();
				}
			} else {
				// So reactivation returns to the tab strip if that had focus, rather than always forcing the text.
				#[cfg(target_os = "windows")]
				if let Ok(dm) = dm_for_activate.try_lock() {
					dm.record_focus_target();
				}
			}
		}
		if let WindowEventData::Activate(activate) = &event
			&& activate.is_active()
			&& let Ok(mut dm_ref) = dm_for_activate.try_lock()
			&& let Some(index) = dm_ref.active_tab_index()
		{
			dm_ref.reload_tab_if_changed(index);
		}
	});
	// Coming back from Win+D can restore the window in front with focus on nothing and no activation event to put it back, so screen readers hear only the title.
	#[cfg(target_os = "windows")]
	{
		use windows::Win32::{
			Foundation::HWND,
			UI::{Input::KeyboardAndMouse::GetFocus, WindowsAndMessaging::GetForegroundWindow},
		};
		let dm = Rc::clone(doc_manager);
		frame.on_size(move |event| {
			event.skip(true);
			let hwnd = HWND(frame.get_handle());
			let focus = unsafe { GetFocus() };
			if !frame.is_iconized()
				&& unsafe { GetForegroundWindow() } == hwnd
				&& (focus.is_invalid() || focus == hwnd)
				&& let Ok(dm) = dm.try_lock()
			{
				dm.restore_focus();
				dm.announce_focus();
			}
		});
	}
	let dm = Rc::clone(doc_manager);
	let frame_copy = frame;
	notebook.on_key_down(move |event| {
		if let WindowEventData::Keyboard(key_event) = &event
			&& let Some(key) = key_event.get_key_code()
		{
			// `switch_to_tab` announces itself: the page-changing handler stays quiet when the notebook has focus, and this call holds its lock.
			if let Some(index) =
				tab_index_for_key(key, key_event.control_down(), key_event.alt_down(), key_event.shift_down())
				&& let Ok(mut dm) = dm.try_lock()
			{
				key_event.event.skip(false);
				dm.switch_to_tab(index);
				return;
			}
			if key == WXK_DELETE || key == WXK_NUMPAD_DELETE {
				let mut dm = dm.lock().unwrap();
				close_active_document_announced(&mut dm, live_region_label);
				update_title_from_manager(&frame_copy, &dm);
				let has_docs = dm.tab_count() > 0;
				let has_reopen = dm.has_recently_closed();
				if has_docs {
					dm.restore_focus();
				} else {
					dm.notebook().set_focus();
				}
				drop(dm);
				menu::update_menu_item_states(&frame_copy, has_docs);
				menu::update_reopen_state(&frame_copy, has_reopen);
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});
}

pub(super) fn bind_teardown(
	frame: Frame,
	doc_manager: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	timers: &[Rc<Timer<Frame>>],
	#[cfg(any(target_os = "windows", target_os = "linux"))] hotkey_handle: &Rc<RefCell<Option<HotkeyHandle>>>,
) {
	let dm_for_close = Rc::clone(doc_manager);
	let config_for_close = Rc::clone(config);
	let timers_for_close = timers.to_vec();
	#[cfg(any(target_os = "windows", target_os = "linux"))]
	let hotkey_for_close = Rc::clone(hotkey_handle);
	frame.on_close(move |event| {
		// Blocking on a lock held further up the stack hangs here for good, so the log says whether that's what happened.
		tracing::info!(
			documents_busy = dm_for_close.try_lock().is_err(),
			config_busy = config_for_close.try_lock().is_err(),
			"closing the main window"
		);
		// Pages still being read into a scan would be lost; the ones already added are kept either way. Not on macOS, where a close that can be vetoed only hides the window and the scan goes on.
		#[cfg(not(target_os = "macos"))]
		if let WindowEventData::General(ref ev) = event
			&& ev.can_veto()
			&& !scan_session::confirm_quit(&frame)
		{
			ev.veto();
			return;
		}
		let mut dm = dm_for_close.lock().unwrap();
		{
			let mut cfg = config_for_close.lock().unwrap();
			// Geometry has to be read while the window is still on screen.
			window_geometry::save(&frame, &mut cfg);
			if let Some(tab) = dm.active_tab() {
				cfg.set_app_string("active_document", &tab.file_path.to_string_lossy());
			}
			// Hidden before the bookkeeping below so the window doesn't feel slow to close.
			frame.show(false);
			cfg.flush();
		}
		tracing::info!(documents = dm.tab_count(), "saving reading positions");
		dm.save_all_positions();
		tracing::info!("stopping audio");
		// Audio stops and focus leaves the per-tab controls (hidden audio control included) before the frame tears its children down.
		dm.stop_all_audio();
		frame.set_focus();
		#[cfg(target_os = "macos")]
		if let WindowEventData::General(ref ev) = event
			&& ev.can_veto()
		{
			drop(dm);
			ev.veto();
			frame.show(false);
			return;
		}
		// Only once really quitting: on macOS the window is only hidden above, and its documents stay open.
		scan_session::stop_for_quit();
		tracing::info!("removing working copies");
		dm.remove_working_copies();
		// Here rather than only after the event loop, since Windows may end the process once it has closed the window at shutdown.
		problem_report::end_session();
		// Dropping the registration gives the chord back to the system.
		#[cfg(any(target_os = "windows", target_os = "linux"))]
		drop(hotkey_for_close.borrow_mut().take());
		// A tick during teardown reaches a destroyed handler, an access violation; stopped only past the macOS veto, or they'd stay stopped when the window came back.
		for timer in &timers_for_close {
			timer.stop();
		}
		tracing::info!("main window closed");
		event.skip(true);
	});
}

/// The Windows tab control handles Ctrl+Tab itself; macOS and GTK don't. On the char hook so it works from the book and tab strip before Tab moves focus.
#[cfg(not(target_os = "windows"))]
pub(super) fn bind_tab_cycling(frame: &Frame, doc_manager: &Rc<Mutex<DocumentManager>>, live_region_label: StaticText) {
	let dm = Rc::clone(doc_manager);
	frame.bind_internal(EventType::CHAR_HOOK, move |event| {
		// wxWidgets reports Command as Control on macOS, so the physical Control key is read directly.
		#[cfg(target_os = "macos")]
		let control = utils::get_key_state(WXK_RAW_CONTROL) && !event.control_down();
		#[cfg(not(target_os = "macos"))]
		let control = event.control_down();
		if event.get_key_code() != Some(WXK_TAB) || !control || event.alt_down() {
			return;
		}
		// Ahead of the lock below, since this key never reaches `menu_events::bind_key_source`: the handler bound last runs first, and this one spends the key.
		if let Some(missing) = availability::missing_document(&dm) {
			availability::announce(missing, live_region_label);
			event.skip(false);
			return;
		}
		let Ok(mut dm) = dm.try_lock() else { return };
		event.skip(false);
		dm.cycle_tab(!event.shift_down());
	});
}

/// Rebuilds the menu bar once the keyboard layout is another, as its shortcuts are named after the layout's keys. Windows tells only the control with the focus, so this watches the messages of every window on the UI thread.
#[cfg(target_os = "windows")]
pub(super) fn bind_input_lang_change() {
	use std::sync::atomic::{AtomicIsize, Ordering};

	use windows::Win32::{
		Foundation::{LPARAM, LRESULT, WPARAM},
		System::Threading::GetCurrentThreadId,
		UI::{
			Input::KeyboardAndMouse::GetKeyboardLayout,
			WindowsAndMessaging::{
				CWPSTRUCT, CallNextHookEx, HC_ACTION, SetWindowsHookExW, WH_CALLWNDPROC, WM_ACTIVATE,
				WM_INPUTLANGCHANGE,
			},
		},
	};

	use crate::ui::app;
	static MENU_LAYOUT: AtomicIsize = AtomicIsize::new(0);
	fn layout() -> isize {
		unsafe { GetKeyboardLayout(0) }.0 as isize
	}
	unsafe extern "system" fn watch(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
		if code == HC_ACTION.cast_signed() {
			let message = unsafe { (*(lparam.0 as *const CWPSTRUCT)).message };
			// A layout switched in another program can be in use here before any control has the focus to be told.
			if matches!(message, WM_INPUTLANGCHANGE | WM_ACTIVATE) {
				let layout = layout();
				if MENU_LAYOUT.swap(layout, Ordering::Relaxed) != layout {
					app::when_unlocked(|window| {
						if window.frame().is_valid() {
							super::rebuild_menu_bar(window.frame(), window.document_manager(), &window.config);
						}
					});
				}
			}
		}
		unsafe { CallNextHookEx(None, code, wparam, lparam) }
	}
	MENU_LAYOUT.store(layout(), Ordering::Relaxed);
	// Windows takes the hook away when the thread ends.
	if let Err(error) = unsafe { SetWindowsHookExW(WH_CALLWNDPROC, Some(watch), None, GetCurrentThreadId()) } {
		tracing::warn!(%error, "the menus won't follow the keyboard layout");
	}
}
