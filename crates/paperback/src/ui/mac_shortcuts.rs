//! Run app shortcuts before Cocoa selects their menu items and `VoiceOver` reads their labels.

use std::{cell::Cell, mem, ptr, ptr::NonNull, rc::Rc, sync::Mutex};

use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::Sel, sel};
use objc2_app_kit::{NSApplication, NSButton, NSEvent, NSEventMask, NSEventModifierFlags, NSText, NSView, NSWindow};
use paperback_core::config::{ActionId, ConfigManager, KeyChord};
use wx_keymap::key_chord::{Modifiers, wx};
use wxdragon::prelude::*;

use crate::ui::menu_ids;

// NSEventModifierFlags, from AppKit.
const SHIFT: usize = 1 << 17;
const CONTROL: usize = 1 << 18;
const OPTION: usize = 1 << 19;
const COMMAND: usize = 1 << 20;

fn wx_key_code(character: u16) -> Option<i32> {
	match character {
		0x03 | 0x0d => Some(WXK_RETURN),
		0x7f => Some(WXK_BACK),
		0xf700 => Some(WXK_UP),
		0xf701 => Some(WXK_DOWN),
		0xf702 => Some(WXK_LEFT),
		0xf703 => Some(WXK_RIGHT),
		0xf704..=0xf71b => Some(i32::from(character - 0xf704) + WXK_F1),
		0xf728 => Some(WXK_DELETE),
		0xf729 => Some(WXK_HOME),
		0xf72b => Some(WXK_END),
		0xf72c => Some(WXK_PAGEUP),
		0xf72d => Some(WXK_PAGEDOWN),
		_ => {
			let character = char::from_u32(u32::from(character))?;
			character.is_ascii().then(|| character.to_ascii_uppercase() as i32)
		}
	}
}

/// The event is a key event, as the monitor only asks for key downs.
fn event_key(event: &NSEvent) -> Option<(usize, i32)> {
	let modifiers = event.modifierFlags().0;
	let characters = event.charactersIgnoringModifiers()?;
	if characters.length() == 1 {
		let character = characters.characterAtIndex(0);
		// Preserve AppKit's special codes; applying modifiers turns some into control characters.
		if character == 0x7f || (0xf700..=0xf8ff).contains(&character) {
			return Some((modifiers, wx_key_code(character)?));
		}
	}
	// Remove Shift as well, so Shift+/ matches the base '/' key and a separate Shift flag.
	let characters = event.charactersByApplyingModifiers(NSEventModifierFlags(0))?;
	if characters.length() != 1 {
		return None;
	}
	Some((modifiers, wx_key_code(characters.characterAtIndex(0))?))
}

// Plain Ctrl in the config means Command on macOS and RawCtrl means physical Control; test both so VoiceOver's Control+Option commands pass through unless that exact chord was assigned.
fn chord_matches(chord: KeyChord, key: i32, modifiers: usize) -> bool {
	let held = Modifiers::NONE
		.with(Modifiers::CTRL, modifiers & COMMAND != 0)
		.with(Modifiers::RAW_CTRL, modifiers & CONTROL != 0)
		.with(Modifiers::ALT, modifiers & OPTION != 0)
		.with(Modifiers::SHIFT, modifiers & SHIFT != 0);
	wx::key_from_code(key).is_some_and(|key| chord.matches(key, held))
}

pub fn install(
	frame: Frame,
	config: Rc<Mutex<ConfigManager>>,
	from_keyboard: Rc<Cell<bool>>,
	reader_has_focus: impl Fn() -> bool + 'static,
	before_key: impl Fn() + 'static,
	announce_unavailable: impl Fn(i32) -> bool + 'static,
) {
	let Some(main_thread) = MainThreadMarker::new() else { return };
	let monitor = RcBlock::new(move |event_ptr: NonNull<NSEvent>| -> *mut NSEvent {
		let unchanged = event_ptr.as_ptr();
		if !frame.is_valid() || !frame.is_enabled() {
			return unchanged;
		}
		// AppKit lends the event for the duration of this UI-thread callback, and wxWidgets owns the frame's view while it's valid.
		let (event, view) = unsafe { (event_ptr.as_ref(), &*frame.get_handle().cast::<NSView>()) };
		let address = |window: Option<Retained<NSWindow>>| window.map(|window| Retained::as_ptr(&window));
		let window = address(view.window());
		// Child controls belong to the frame's NSWindow too. Dialogs and other windows do not.
		if window.is_none()
			|| window != address(event.window(main_thread))
			|| NSApplication::sharedApplication(main_thread).modalWindow().is_some()
		{
			return unchanged;
		}
		// Read aloud leaves the caret behind for VoiceOver, and the key acts from where reading is.
		before_key();
		let Some((modifiers, key)) = event_key(event) else { return unchanged };
		let action =
			config.try_lock().ok().and_then(|cfg| cfg.find_shortcut(|chord| chord_matches(chord, key, modifiers)));
		// Cocoa drops the key for a disabled item without a word, so a command that can't run says why here, once, and the key is spent.
		if let Some(action) = action
			&& announce_unavailable(menu_ids::action_to_menu_id(action))
		{
			return ptr::null_mut();
		}
		// Percentage announcements have no menu item and already run in the reader's key handler.
		if action == Some(ActionId::AnnouncePercent) {
			return unchanged;
		}
		let command_only = modifiers & (COMMAND | CONTROL | OPTION | SHIFT) == COMMAND;
		// Command+C and Command+A are the native Edit menu's, and with no document there is nothing to copy or select. Never when the key lands in a field being edited, which the Edit menu serves as it always has.
		if action.is_none()
			&& command_only
			&& (key == 'C' as i32 || key == 'A' as i32)
			&& !editing_text(event, main_thread)
			&& announce_unavailable(if key == 'C' as i32 { menu_ids::COPY } else { menu_ids::SELECT_ALL })
		{
			return ptr::null_mut();
		}
		let copy_key = key == 'C' as i32 && command_only;
		let id = if let Some(action) = action {
			if action == ActionId::Options { menu_ids::PREFERENCES } else { menu_ids::action_to_menu_id(action) }
		} else if copy_key && reader_has_focus() {
			// Copy is a stock wx command outside ActionId; catch it before Cocoa reads "Copy" so the app announces the character count instead.
			menu_ids::COPY
		} else {
			return unchanged;
		};
		let item = frame.get_menu_bar().and_then(|bar| bar.find_item(id));
		if !item.is_some_and(|item| item.is_enabled()) {
			return unchanged;
		}
		// Synchronous dispatch keeps the keyboard mark from leaking to a later menu click.
		from_keyboard.set(true);
		// wx callbacks default to Skip(true), so this can return false even after our dispatcher ran; the matched command must still consume the native key.
		frame.process_menu_command(id);
		from_keyboard.set(false);
		ptr::null_mut()
	});
	// The handler only runs on the main thread, where AppKit delivers local events.
	let Some(token) =
		(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &monitor) })
	else {
		return;
	};
	let frame_handle = frame.handle_ptr();
	frame.bind_internal(EventType::DESTROY, move |event| {
		// Destroy events bubble from children too: closing a tab must not remove this monitor. The raw pointer, since `get_event_object` gives a window being deleted a null one.
		if event.event_object_ptr() == frame_handle {
			// The token is the one adding the monitor returned.
			unsafe { NSEvent::removeMonitor(&token) };
		}
		event.skip(true);
	});
}

/// Whether the key went to a field being edited; the reader is a read-only text view, so it is not one.
fn editing_text(event: &NSEvent, main_thread: MainThreadMarker) -> bool {
	event
		.window(main_thread)
		.and_then(|window| window.firstResponder())
		.is_some_and(|responder| responder.downcast_ref::<NSText>().is_some_and(NSText::isEditable))
}

/// The action a standard editing shortcut sends to the focused control: Command+A, C, V or X, in lowercase as `AppKit` spells a button's key equivalent.
fn editing_action(key: &str) -> Option<Sel> {
	match key {
		"a" => Some(sel!(selectAll:)),
		"c" => Some(sel!(copy:)),
		"v" => Some(sel!(paste:)),
		"x" => Some(sel!(cut:)),
		_ => None,
	}
}

fn has_button_for(view: &NSView, key: &str) -> bool {
	view.subviews().iter().any(|subview| {
		subview.downcast_ref::<NSButton>().is_some_and(|button| {
			button.isEnabled()
				&& button.keyEquivalent().to_string() == key
				&& button.keyEquivalentModifierMask().0 & COMMAND != 0
		}) || has_button_for(&subview, key)
	})
}

/// wxWidgets turns a button's access key into a Command shortcut on macOS, and `AppKit` offers a key to a window's buttons before its focused control. So Command+A in Find pressed "Find &All", and Command+C in All Documents asked to clear the list, instead of selecting or copying in the focused field or list. In any window but the main one, a standard editing shortcut that a button would take goes to the focused control instead.
pub fn keep_editing_keys_for_controls(frame: Frame) {
	let Some(main_thread) = MainThreadMarker::new() else { return };
	let monitor = RcBlock::new(move |event_ptr: NonNull<NSEvent>| -> *mut NSEvent {
		let unchanged = event_ptr.as_ptr();
		// AppKit lends the event for the duration of this UI-thread callback.
		let event = unsafe { event_ptr.as_ref() };
		if event.modifierFlags().0 & (COMMAND | CONTROL | OPTION | SHIFT) != COMMAND {
			return unchanged;
		}
		let Some(key) = event.charactersIgnoringModifiers().map(|characters| characters.to_string().to_lowercase())
		else {
			return unchanged;
		};
		let Some(action) = editing_action(&key) else { return unchanged };
		let Some(window) = event.window(main_thread) else { return unchanged };
		// The main window's own shortcuts run its menu commands, which announce what they did.
		if frame.is_valid() {
			// wxWidgets owns the frame's view while it's valid.
			let view = unsafe { &*frame.get_handle().cast::<NSView>() };
			if view.window().is_some_and(|frame_window| Retained::as_ptr(&frame_window) == Retained::as_ptr(&window)) {
				return unchanged;
			}
		}
		if !window.contentView().is_some_and(|content| has_button_for(&content, &key)) {
			return unchanged;
		}
		// A nil target sends the action to the key window's first responder, the focused field or list. A control that can't do it, such as Copy in a list, lets the key do nothing rather than press the button.
		unsafe { NSApplication::sharedApplication(main_thread).sendAction_to_from(action, None, None) };
		ptr::null_mut()
	});
	// The handler only runs on the main thread, where AppKit delivers local events. It lasts as long as the app, so the token is never needed to remove it.
	let token = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &monitor) };
	mem::forget(token);
}

#[cfg(test)]
mod tests {
	use paperback_core::config::ShortcutsConfig;

	use super::*;

	fn shortcut_action(shortcuts: &ShortcutsConfig, key: i32, modifiers: usize) -> Option<ActionId> {
		shortcuts
			.chords()
			.into_iter()
			.find(|&(_, chord)| chord_matches(chord, key, modifiers))
			.map(|(action, _)| action)
	}

	#[test]
	fn native_shortcuts_match_command_control_and_shift_separately() {
		let shortcuts = ShortcutsConfig::default();
		assert_eq!(shortcut_action(&shortcuts, 'G' as i32, COMMAND), Some(ActionId::FindNext));
		assert_eq!(shortcut_action(&shortcuts, 'G' as i32, COMMAND | SHIFT), Some(ActionId::FindPrevious));
		assert_eq!(shortcut_action(&shortcuts, 'G' as i32, CONTROL), None);
		assert_eq!(shortcut_action(&shortcuts, 'H' as i32, 0), Some(ActionId::NextHeading));
		assert_eq!(shortcut_action(&shortcuts, 'H' as i32, SHIFT), Some(ActionId::PreviousHeading));
		assert_eq!(shortcut_action(&shortcuts, 'H' as i32, CONTROL | OPTION), None);
		assert_eq!(shortcut_action(&shortcuts, WXK_SPACE, CONTROL), Some(ActionId::PlayPauseAudio));
		assert_eq!(shortcut_action(&shortcuts, WXK_SPACE, COMMAND), None);
		assert_eq!(shortcut_action(&shortcuts, 'F' as i32, CONTROL | COMMAND), Some(ActionId::ToggleFullScreen));
		assert_eq!(shortcut_action(&shortcuts, 'F' as i32, COMMAND), Some(ActionId::Find));
	}

	#[test]
	fn only_the_standard_editing_keys_are_kept_for_controls() {
		assert_eq!(editing_action("a"), Some(sel!(selectAll:)));
		assert_eq!(editing_action("c"), Some(sel!(copy:)));
		assert_eq!(editing_action("v"), Some(sel!(paste:)));
		assert_eq!(editing_action("x"), Some(sel!(cut:)));
		assert_eq!(editing_action("d"), None, "Command+D and other access keys still press their buttons");
	}

	#[test]
	fn native_shortcuts_follow_custom_bindings_and_unbound_actions() {
		let mut shortcuts = ShortcutsConfig::default();
		shortcuts.set_chord(ActionId::NextHeading, None);
		assert_eq!(shortcut_action(&shortcuts, 'H' as i32, 0), None);
		shortcuts.set_chord(ActionId::NextHeading, Some(KeyChord::new("/").ctrl().shift()));
		assert_eq!(shortcut_action(&shortcuts, '/' as i32, COMMAND | SHIFT), Some(ActionId::NextHeading));
		assert_eq!(shortcut_action(&shortcuts, '/' as i32, COMMAND), None);
	}
}
