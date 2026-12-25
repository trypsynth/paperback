#![cfg(target_os = "windows")]

mod common;

use std::time::Duration;

use windows::{
	Win32::{
		Foundation::{HWND, LPARAM, WPARAM},
		UI::{
			Input::KeyboardAndMouse::{GetKeyboardLayout, HKL, KLF_NOTELLSHELL, LoadKeyboardLayoutW},
			WindowsAndMessaging::{
				FindWindowExW, GetMenu, GetMenuItemCount, GetMenuStringW, GetSubMenu, GetWindowThreadProcessId, HMENU,
				MF_BYPOSITION, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
			},
		},
	},
	core::{HSTRING, PCWSTR, w},
};

/// The app's window called `title`, or its first with a menu bar.
fn window(pid: u32, title: Option<&str>) -> Option<HWND> {
	let title = title.map(HSTRING::from);
	let name = title.as_ref().map_or(PCWSTR::null(), |title| PCWSTR(title.as_ptr()));
	let mut after = None;
	while let Ok(hwnd) = unsafe { FindWindowExW(None, after, PCWSTR::null(), name) } {
		let mut owner = 0;
		unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut owner)) };
		if owner == pid && (title.is_some() || !unsafe { GetMenu(hwnd) }.is_invalid()) {
			return Some(hwnd);
		}
		after = Some(hwnd);
	}
	None
}

fn labels(menu: HMENU, found: &mut Vec<String>) {
	for index in 0..unsafe { GetMenuItemCount(Some(menu)) } {
		let mut text = [0; 256];
		let length = unsafe { GetMenuStringW(menu, index.cast_unsigned(), Some(&mut text), MF_BYPOSITION) };
		found.push(String::from_utf16_lossy(&text[..usize::try_from(length).unwrap_or(0)]));
		let submenu = unsafe { GetSubMenu(menu, index) };
		if !submenu.is_invalid() {
			labels(submenu, found);
		}
	}
}

fn wait_for_shortcut(pid: u32, shortcut: &str) {
	let menus = || {
		let mut found = Vec::new();
		if let Some(hwnd) = window(pid, None) {
			labels(unsafe { GetMenu(hwnd) }, &mut found);
		}
		found
	};
	common::wait_until(
		Duration::from_secs(10),
		|| menus().iter().any(|label| label.trim_end_matches('\u{a0}').ends_with(&format!("\t{shortcut}"))),
		|| {
			let thread = window(pid, None).map_or(0, |hwnd| unsafe { GetWindowThreadProcessId(hwnd, None) });
			let layout = unsafe { GetKeyboardLayout(thread) };
			let volume: Vec<_> = menus().into_iter().filter(|label| label.contains("Volume")).collect();
			format!("no menu item with {shortcut} while the app's layout is {layout:?}: {volume:?}")
		},
	);
}

/// As Windows does when the reader picks another layout.
fn switch_layout(hwnd: HWND, layout: HKL) {
	unsafe { PostMessageW(Some(hwnd), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(layout.0 as isize)) }.unwrap();
}

/// The key a US keyboard labels `'` is `Ä` on a German one (#1544).
#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn menus_name_shortcuts_after_the_layout_in_use() {
	let us = unsafe { LoadKeyboardLayoutW(w!("00000409"), KLF_NOTELLSHELL) }.unwrap();
	let german = unsafe { LoadKeyboardLayoutW(w!("00000407"), KLF_NOTELLSHELL) }.unwrap();
	let app = common::launch("menus-follow-layout");
	common::wait_for_reader_focus(app.pid);
	wait_for_shortcut(app.pid, "Ctrl+'");
	switch_layout(window(app.pid, None).unwrap(), german);
	wait_for_shortcut(app.pid, "Ctrl+Ä");
	common::press_ctrl_punctuation(',');
	assert!(common::window_appears(app.pid, "Settings", Duration::from_secs(10)), "Ctrl+, did not open Settings");
	switch_layout(window(app.pid, Some("Settings")).unwrap(), us);
	common::escape();
	wait_for_shortcut(app.pid, "Ctrl+'");
}
