//! The window hotkey on Linux, grabbed from the X server, with the same interface as `wx_utils::global_hotkeys` has on Windows.
//!
//! Under Wayland nothing is registered: it gives an app no way to take a key from the others, and an X grab there only sees keys while an X window has focus.

use std::{
	env, process,
	sync::Arc,
	thread::{self, JoinHandle},
};

use paperback_core::config::KeyChord;
use x11rb::{
	COPY_DEPTH_FROM_PARENT,
	connection::Connection,
	cookie::{Cookie, VoidCookie},
	protocol::{
		Event,
		xproto::{
			AtomEnum, ClientMessageEvent, ConnectionExt, CreateWindowAux, EventMask, Grab, GrabMode, Keycode, ModMask,
			PropMode, Window, WindowClass,
		},
	},
	rust_connection::RustConnection,
	wrapper::ConnectionExt as _,
};

use super::InFront;

const KEYSYM_NUM_LOCK: u32 = 0xff7f;
const KEYSYMS_ALT: [u32; 2] = [0xffe9, 0xffea];
const KEYSYMS_SUPER: [u32; 2] = [0xffeb, 0xffec];

/// Registered hotkeys. Dropping it stops the hotkey thread and gives every chord back.
pub struct GlobalHotkeys {
	connection: Arc<RustConnection>,
	/// An unmapped window of this connection's own, which a message to stops the hotkey thread.
	wake: Window,
	thread: Option<JoinHandle<()>>,
}

struct Grabbed<T> {
	keycode: Keycode,
	modifiers: u16,
	value: T,
}

impl GlobalHotkeys {
	/// Grabs each chord in `bindings` from the X server, calling `on_hotkey` on the hotkey thread with its value when it's pressed. Returns the handle, or `None` when nothing could be grabbed, and the chords that couldn't be, nearly always because another program holds them.
	pub fn register<T: Clone + Send + 'static>(
		bindings: Vec<(KeyChord, T)>,
		on_hotkey: impl Fn(T) + Send + 'static,
	) -> (Option<Self>, Vec<KeyChord>) {
		if is_wayland() {
			tracing::info!("Wayland has no global hotkeys");
			return (None, bindings.into_iter().map(|(chord, _)| chord).collect());
		}
		let Ok((connection, screen)) = RustConnection::connect(None) else {
			tracing::warn!("could not connect to the X server for the window hotkey");
			return (None, bindings.into_iter().map(|(chord, _)| chord).collect());
		};
		let root = connection.setup().roots[screen].root;
		let (Some(keyboard), Some(wake)) = (Keyboard::read(&connection), create_wake_window(&connection, root)) else {
			return (None, bindings.into_iter().map(|(chord, _)| chord).collect());
		};
		let mut grabbed = Vec::new();
		let mut failed = Vec::new();
		for (chord, value) in bindings {
			match grab(&connection, root, &keyboard, &chord) {
				Some((keycode, modifiers)) => grabbed.push(Grabbed { keycode, modifiers, value }),
				None => failed.push(chord),
			}
		}
		if grabbed.is_empty() {
			return (None, failed);
		}
		let connection = Arc::new(connection);
		let thread_connection = Arc::clone(&connection);
		let significant = keyboard.significant_modifiers();
		let thread = thread::spawn(move || {
			while let Ok(event) = thread_connection.wait_for_event() {
				match event {
					Event::KeyPress(press) => {
						if let Some(hotkey) = grabbed.iter().find(|hotkey| {
							hotkey.keycode == press.detail && u16::from(press.state) & significant == hotkey.modifiers
						}) {
							on_hotkey(hotkey.value.clone());
						}
					}
					Event::ClientMessage(message) if message.window == wake => break,
					_ => {}
				}
			}
			// Released and waited for here, rather than left to the connection closing, so registering again straight after finds the chords free.
			let _ = thread_connection.ungrab_key(Grab::ANY, root, ModMask::ANY);
			let _ = thread_connection.get_input_focus().map(Cookie::reply);
		});
		(Some(Self { connection, wake, thread: Some(thread) }), failed)
	}
}

impl Drop for GlobalHotkeys {
	fn drop(&mut self) {
		let message = ClientMessageEvent::new(32, self.wake, AtomEnum::NONE, [0_u32; 5]);
		// With no event mask the server sends it to the window's creator, which is this connection.
		let _ = self.connection.send_event(false, self.wake, EventMask::NO_EVENT, message);
		let _ = self.connection.flush();
		if let Some(thread) = self.thread.take() {
			let _ = thread.join();
		}
	}
}

/// What the window in front is, asked of the window manager, since GTK can only say which window has focus once a key has reached it.
pub fn in_front() -> InFront {
	let Ok((connection, screen)) = RustConnection::connect(None) else { return InFront::Elsewhere };
	let root = connection.setup().roots[screen].root;
	let Some(window) = active_window(&connection, root) else { return InFront::Elsewhere };
	if window_pid(&connection, window) != Some(process::id()) {
		InFront::Elsewhere
	} else if window_role(&connection, window).as_deref() == Some(b"GtkFileChooserDialog") {
		InFront::FileChooser
	} else {
		InFront::Paperback
	}
}

/// Asks the window manager to activate Paperback's topmost window, a dialog over the main window included. GTK's own raise carries no time, which Marco replaces with the time of the last event it handled, often older than the user's last key, and then ignores the request as out of date.
pub fn bring_app_forward() {
	let Ok((connection, screen)) = RustConnection::connect(None) else { return };
	let root = connection.setup().roots[screen].root;
	let Some(window) = topmost_app_window(&connection, root) else { return };
	let Some(active_window) = atom(&connection, b"_NET_ACTIVE_WINDOW") else { return };
	let Some(time) = server_time(&connection, root) else { return };
	const SOURCE_PAGER: u32 = 2;
	let message = ClientMessageEvent::new(32, window, active_window, [SOURCE_PAGER, time, 0, 0, 0]);
	let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
	let _ = connection.send_event(false, root, mask, message);
	// Waited for, since the server can drop what a connection closing straight after a flush still had queued.
	let _ = connection.get_input_focus().map(Cookie::reply);
}

/// The X server's time now, which only an event carries: here, the one for changing a property on a window made for the purpose.
fn server_time(connection: &RustConnection, root: Window) -> Option<u32> {
	let window = connection.generate_id().ok()?;
	let aux = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
	connection
		.create_window(COPY_DEPTH_FROM_PARENT, window, root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &aux)
		.ok()?;
	connection.change_property8(PropMode::APPEND, window, AtomEnum::WM_NAME, AtomEnum::STRING, &[]).ok()?;
	connection.flush().ok()?;
	let time = loop {
		if let Event::PropertyNotify(notify) = connection.wait_for_event().ok()?
			&& notify.window == window
		{
			break notify.time;
		}
	};
	let _ = connection.destroy_window(window);
	Some(time)
}

fn topmost_app_window(connection: &RustConnection, root: Window) -> Option<Window> {
	let stacking = atom(connection, b"_NET_CLIENT_LIST_STACKING")?;
	let reply = connection.get_property(false, root, stacking, AtomEnum::WINDOW, 0, u32::MAX).ok()?.reply().ok()?;
	// The list runs from the bottom of the stack to the top.
	reply.value32()?.filter(|&window| window_pid(connection, window) == Some(process::id())).last()
}

fn atom(connection: &RustConnection, name: &[u8]) -> Option<u32> {
	Some(connection.intern_atom(true, name).ok()?.reply().ok()?.atom).filter(|&atom| atom != 0)
}

fn window_pid(connection: &RustConnection, window: Window) -> Option<u32> {
	let pid = atom(connection, b"_NET_WM_PID")?;
	connection.get_property(false, window, pid, AtomEnum::CARDINAL, 0, 1).ok()?.reply().ok()?.value32()?.next()
}

fn active_window(connection: &RustConnection, root: Window) -> Option<Window> {
	let active_window = atom(connection, b"_NET_ACTIVE_WINDOW")?;
	let reply = connection.get_property(false, root, active_window, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?;
	reply.value32()?.next()
}

fn window_role(connection: &RustConnection, window: Window) -> Option<Vec<u8>> {
	let role = atom(connection, b"WM_WINDOW_ROLE")?;
	Some(connection.get_property(false, window, role, AtomEnum::STRING, 0, 64).ok()?.reply().ok()?.value)
}

fn is_wayland() -> bool {
	env::var_os("WAYLAND_DISPLAY").is_some() || env::var("XDG_SESSION_TYPE").is_ok_and(|session| session == "wayland")
}

fn create_wake_window(connection: &RustConnection, root: Window) -> Option<Window> {
	let wake = connection.generate_id().ok()?;
	let (depth, class, aux) = (COPY_DEPTH_FROM_PARENT, WindowClass::INPUT_ONLY, CreateWindowAux::new());
	connection.create_window(depth, wake, root, 0, 0, 1, 1, 0, class, 0, &aux).ok()?.check().ok()?;
	Some(wake)
}

/// Grabs `chord` whatever the state of Caps Lock and Num Lock, which the server counts as modifiers too. Returns the key and modifiers a press of it comes with.
fn grab(connection: &RustConnection, root: Window, keyboard: &Keyboard, chord: &KeyChord) -> Option<(Keycode, u16)> {
	let keycode = keyboard.keycode(keysym(&chord.key)?)?;
	let mut modifiers = 0;
	if chord.ctrl || chord.raw_ctrl {
		modifiers |= u16::from(ModMask::CONTROL);
	}
	if chord.shift {
		modifiers |= u16::from(ModMask::SHIFT);
	}
	if chord.alt {
		modifiers |= keyboard.alt;
	}
	if chord.win {
		modifiers |= keyboard.super_key;
	}
	let lock = u16::from(ModMask::LOCK);
	let num_lock = keyboard.num_lock;
	for (done, extra) in [0, lock, num_lock, lock | num_lock].into_iter().enumerate() {
		let result = connection
			.grab_key(false, root, ModMask::from(modifiers | extra), keycode, GrabMode::ASYNC, GrabMode::ASYNC)
			.map(VoidCookie::check);
		if !matches!(result, Ok(Ok(()))) {
			for extra in [0, lock, num_lock, lock | num_lock].into_iter().take(done) {
				let _ = connection.ungrab_key(keycode, root, ModMask::from(modifiers | extra));
			}
			return None;
		}
	}
	Some((keycode, modifiers))
}

/// `None` for a key name no keysym stands for.
fn keysym(name: &str) -> Option<u32> {
	let named = match name {
		"Enter" => 0xff0d,
		"Tab" => 0xff09,
		"Space" => 0x20,
		"Backspace" => 0xff08,
		"Delete" => 0xffff,
		"Escape" => 0xff1b,
		"Home" => 0xff50,
		"End" => 0xff57,
		"PageUp" => 0xff55,
		"PageDown" => 0xff56,
		"Left" => 0xff51,
		"Up" => 0xff52,
		"Right" => 0xff53,
		"Down" => 0xff54,
		_ => 0,
	};
	if named != 0 {
		return Some(named);
	}
	if let Some(digits) = name.strip_prefix('F')
		&& let Ok(number) = digits.parse::<u32>()
		&& (1..=24).contains(&number)
	{
		return Some(0xffbe + number - 1);
	}
	let mut chars = name.chars();
	let ch = chars.next().filter(|_| chars.next().is_none())?.to_lowercase().next()?;
	// Latin-1 keysyms are the characters' own code points; every other character's is offset into the Unicode range.
	let code = u32::from(ch);
	Some(if code < 0x100 { code } else { 0x0100_0000 | code })
}

/// The keyboard's layout and which modifier bits Alt, Super and Num Lock are on, which vary between setups.
struct Keyboard {
	min_keycode: Keycode,
	keysyms_per_keycode: usize,
	keysyms: Vec<u32>,
	alt: u16,
	super_key: u16,
	num_lock: u16,
}

impl Keyboard {
	fn read(connection: &RustConnection) -> Option<Self> {
		let setup = connection.setup();
		let (min_keycode, max_keycode) = (setup.min_keycode, setup.max_keycode);
		let mapping = connection.get_keyboard_mapping(min_keycode, max_keycode - min_keycode + 1).ok()?.reply().ok()?;
		let modifier_mapping = connection.get_modifier_mapping().ok()?.reply().ok()?;
		let mut keyboard = Self {
			min_keycode,
			keysyms_per_keycode: usize::from(mapping.keysyms_per_keycode),
			keysyms: mapping.keysyms,
			alt: u16::from(ModMask::M1),
			super_key: u16::from(ModMask::M4),
			num_lock: u16::from(ModMask::M2),
		};
		let per_modifier = usize::from(modifier_mapping.keycodes_per_modifier());
		let bit_for = |wanted: &[u32]| {
			modifier_mapping.keycodes.chunks(per_modifier.max(1)).position(|keycodes| {
				keycodes.iter().any(|&keycode| keycode != 0 && wanted.iter().any(|&sym| keyboard.has(keycode, sym)))
			})
		};
		let (alt, super_key, num_lock) = (bit_for(&KEYSYMS_ALT), bit_for(&KEYSYMS_SUPER), bit_for(&[KEYSYM_NUM_LOCK]));
		let Self { alt: alt_mask, super_key: super_mask, num_lock: num_lock_mask, .. } = &mut keyboard;
		for (bit, field) in [(alt, alt_mask), (super_key, super_mask), (num_lock, num_lock_mask)] {
			if let Some(bit) = bit {
				*field = 1 << bit;
			}
		}
		Some(keyboard)
	}

	fn keysyms_of(&self, keycode: Keycode) -> &[u32] {
		let start = usize::from(keycode.saturating_sub(self.min_keycode)) * self.keysyms_per_keycode;
		self.keysyms.get(start..start + self.keysyms_per_keycode).unwrap_or_default()
	}

	fn has(&self, keycode: Keycode, keysym: u32) -> bool {
		keycode >= self.min_keycode && self.keysyms_of(keycode).contains(&keysym)
	}

	fn keycode(&self, keysym: u32) -> Option<Keycode> {
		let count = self.keysyms.len() / self.keysyms_per_keycode.max(1);
		(0..count)
			.filter_map(|offset| u8::try_from(offset).ok())
			.map(|offset| self.min_keycode + offset)
			.find(|&keycode| self.has(keycode, keysym))
	}

	/// The modifiers a chord can be made of, leaving out the locks.
	fn significant_modifiers(&self) -> u16 {
		u16::from(ModMask::CONTROL) | u16::from(ModMask::SHIFT) | self.alt | self.super_key
	}
}

#[cfg(test)]
mod tests {
	use super::keysym;

	#[test]
	fn a_key_name_becomes_its_keysym() {
		assert_eq!(keysym("Enter"), Some(0xff0d));
		assert_eq!(keysym("F1"), Some(0xffbe));
		assert_eq!(keysym("F24"), Some(0xffd5));
		assert_eq!(keysym("F25"), None);
		assert_eq!(keysym("P"), Some(u32::from('p')));
		assert_eq!(keysym("ж"), Some(0x0100_0000 | u32::from('ж')));
		assert_eq!(keysym("PrintScreen"), None);
	}
}
