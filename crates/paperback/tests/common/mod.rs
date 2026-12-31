#![expect(dead_code, reason = "each test uses some of the shared helpers")]
use std::{
	env, fs, mem,
	process::{self, ExitStatus},
	thread,
};

use toml::Value;
use uiautomation::patterns::UITextPattern;

pub mod fixture;
pub mod reader;

use std::{
	cell::Cell,
	ffi::OsStr,
	io::{Read, Write},
	net::{TcpListener, TcpStream},
	path::{Path, PathBuf},
	process::{Child, Command},
	sync::{
		Arc, Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::{Duration, Instant},
};

use paperback_core::config::ConfigData;
use uiautomation::{UIAutomation, controls::ControlType, core::UIElement};
use windows::{
	Win32::{
		Foundation::CloseHandle,
		System::{
			Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
			Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
		},
		UI::{
			Accessibility::{
				CUIAutomation8, IUIAutomation5, IUIAutomationElement, IUIAutomationNotificationEventHandler,
				NotificationProcessing, TreeScope_Subtree, UIA_ProcessIdPropertyId,
			},
			Input::KeyboardAndMouse::{
				INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
				KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_DELETE,
				VK_DOWN, VK_END, VK_ESCAPE, VK_F4, VK_F5, VK_F8, VK_HOME, VK_MENU, VK_NEXT, VK_OEM_1, VK_OEM_COMMA,
				VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
			},
		},
	},
	core::w,
};

pub struct App {
	pub child: Child,
	pub pid: u32,
	base: PathBuf,
}

impl App {
	pub fn config_dir(&self) -> PathBuf {
		self.base.join("config")
	}

	pub fn fixture(&self) -> PathBuf {
		self.base.join("fixture").join(fixture::HTML_NAME)
	}

	pub fn logs(&self) -> String {
		fs::read_to_string(self.config_dir().join("paperback.log")).unwrap_or_default()
	}

	/// The returned `App` takes over the temp dir.
	pub fn relaunch(mut self) -> Self {
		assert!(self.child.try_wait().expect("try_wait").is_some(), "relaunch while the app is still running");
		let base = mem::take(&mut self.base);
		let child = spawn(&base.join("config"), None);
		let pid = child.id();
		Self { child, pid, base }
	}

	pub fn wait_exit(&mut self, timeout: Duration) -> ExitStatus {
		let deadline = Instant::now() + timeout;
		loop {
			if let Some(status) = self.child.try_wait().expect("try_wait") {
				return status;
			}
			assert!(Instant::now() < deadline, "app did not exit within {timeout:?}");
			thread::sleep(Duration::from_millis(200));
		}
	}
}

impl Drop for App {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
		if !self.base.as_os_str().is_empty() {
			let _ = fs::remove_dir_all(&self.base);
		}
	}
}

pub fn launch(test_name: &str) -> App {
	launch_with(test_name, |_| {})
}

/// Started with nothing to open, so the window comes up empty.
pub fn launch_without_document(test_name: &str) -> App {
	launch_without_document_with(test_name, |_| {})
}

pub fn launch_without_document_with(test_name: &str, configure: impl FnOnce(&mut ConfigData)) -> App {
	let (base, _) = prepare(test_name, configure);
	let child = spawn(&base.join("config"), None);
	let pid = child.id();
	App { child, pid, base }
}

pub fn launch_with(test_name: &str, configure: impl FnOnce(&mut ConfigData)) -> App {
	let (base, fixture) = prepare(test_name, configure);
	start(base, fixture.as_os_str())
}

pub fn launch_on(
	test_name: &str,
	write: impl FnOnce(&Path) -> PathBuf,
	configure: impl FnOnce(&mut ConfigData),
) -> App {
	let (base, _) = prepare(test_name, configure);
	let document = write(&base.join("fixture"));
	start(base, document.as_os_str())
}

pub fn launch_with_link(test_name: &str, configure: impl FnOnce(&mut ConfigData)) -> (App, FixtureServer) {
	let (base, fixture) = prepare(test_name, configure);
	let server = FixtureServer::start(&fixture);
	(start(base, OsStr::new(&server.link())), server)
}

fn prepare(test_name: &str, configure: impl FnOnce(&mut ConfigData)) -> (PathBuf, PathBuf) {
	let base = env::temp_dir().join(format!("paperback-ui-{test_name}-{}", process::id()));
	let _ = fs::remove_dir_all(&base);
	let fixture = fixture::write_html(&base.join("fixture"));
	let config_dir = base.join("config");
	fs::create_dir_all(&config_dir).expect("create config dir");
	let mut config = seeded_config();
	configure(&mut config);
	fs::write(config_dir.join("Paperback.toml"), toml::to_string(&config).expect("serialize config"))
		.expect("write config");
	(base, fixture)
}

fn start(base: PathBuf, argument: &OsStr) -> App {
	let child = spawn(&base.join("config"), Some(argument));
	let pid = child.id();
	App { child, pid, base }
}

pub struct FixtureServer {
	port: u16,
	requests: Arc<AtomicUsize>,
}

impl FixtureServer {
	fn start(fixture: &Path) -> Self {
		let listener = TcpListener::bind("127.0.0.1:0").expect("bind the fixture server");
		let port = listener.local_addr().expect("fixture server address").port();
		let body = fs::read(fixture).expect("read fixture");
		let requests = Arc::new(AtomicUsize::new(0));
		let counted = Arc::clone(&requests);
		thread::spawn(move || {
			for stream in listener.incoming().flatten() {
				let body = body.clone();
				let counted = Arc::clone(&counted);
				thread::spawn(move || serve(stream, &body, &counted));
			}
		});
		Self { port, requests }
	}

	pub fn link(&self) -> String {
		format!("http://127.0.0.1:{}/{}", self.port, fixture::HTML_NAME)
	}

	pub fn requests(&self) -> usize {
		self.requests.load(Ordering::SeqCst)
	}
}

fn serve(mut stream: TcpStream, body: &[u8], requests: &AtomicUsize) {
	let mut request = Vec::new();
	let mut buffer = [0; 1024];
	while !request.windows(4).any(|w| w == b"\r\n\r\n") {
		match stream.read(&mut buffer) {
			Ok(0) | Err(_) => return,
			Ok(n) => request.extend_from_slice(&buffer[..n]),
		}
	}
	requests.fetch_add(1, Ordering::SeqCst);
	let head = format!(
		"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
		body.len()
	);
	let _ = stream.write_all(head.as_bytes());
	let _ = stream.write_all(body);
}

fn seeded_config() -> ConfigData {
	let mut config = ConfigData::default();
	config.app.restore_previous_documents = false;
	config.app.extra.insert("check_for_updates_on_startup".to_string(), Value::Boolean(false));
	config.app.extra.insert("language".to_string(), Value::String("en".to_string()));
	config
}

fn spawn(config_dir: &Path, argument: Option<&OsStr>) -> Child {
	assert_no_running_instance();
	// A cross-built test binary run on another machine is pointed at that machine's copy of the app.
	let exe =
		env::var_os("PAPERBACK_TEST_EXE").map_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_paperback")), PathBuf::from);
	let mut command = Command::new(exe);
	if let Some(argument) = argument {
		command.arg(argument);
	}
	command
		.env("PAPERBACK_CONFIG_DIR", config_dir)
		.env("RUST_LOG", "paperback=debug")
		.spawn()
		.expect("launch paperback")
}

fn assert_no_running_instance() {
	let Ok(mutex) = (unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("paperback_running")) }) else {
		return;
	};
	unsafe {
		let _ = CloseHandle(mutex);
	}
	panic!("close Paperback before running the UI tests");
}

fn automation() -> UIAutomation {
	UIAutomation::new().expect("UI Automation unavailable")
}

pub fn focused(pid: u32) -> Option<(ControlType, String)> {
	let element = automation().get_focused_element().ok()?;
	if element.get_process_id().ok()? != pid {
		return None;
	}
	Some((element.get_control_type().ok()?, element.get_name().ok()?))
}

pub fn is_reader(control_type: ControlType, _name: &str) -> bool {
	control_type == ControlType::Document
}

pub fn wait_for_focus(
	pid: u32,
	timeout: Duration,
	expected: impl Fn(ControlType, &str) -> bool,
) -> (ControlType, String) {
	let deadline = Instant::now() + timeout;
	let mut last = focused(pid);
	loop {
		if let Some((control_type, name)) = last.as_ref()
			&& expected(*control_type, name)
		{
			return (*control_type, name.clone());
		}
		assert!(Instant::now() < deadline, "expected focus not reached within {timeout:?}; focused element: {last:?}");
		thread::sleep(Duration::from_millis(250));
		last = focused(pid);
	}
}

pub fn reader_text(pid: u32) -> Option<String> {
	let element = automation().get_focused_element().ok()?;
	if element.get_process_id().ok()? != pid || element.get_control_type().ok()? != ControlType::Document {
		return None;
	}
	element.get_pattern::<UITextPattern>().ok()?.get_document_range().ok()?.get_text(-1).ok()
}

pub fn wait_for_reader_focus(pid: u32) {
	wait_for_focus(pid, Duration::from_secs(30), is_reader);
	thread::sleep(Duration::from_secs(1));
	wait_for_focus(pid, Duration::from_secs(10), is_reader);
}

pub fn main_window(pid: u32) -> UIElement {
	let automation = automation();
	let root = automation.get_root_element().expect("desktop root");
	automation
		.create_matcher()
		.from(root)
		.depth(2)
		.filter_fn(Box::new(move |e: &UIElement| Ok(e.get_process_id()? == pid)))
		.control_type(ControlType::Window)
		.timeout(10_000)
		.find_first()
		.expect("app window")
}

pub fn window_appears(pid: u32, title: &str, timeout: Duration) -> bool {
	let automation = automation();
	let root = automation.get_root_element().expect("desktop root");
	let title = title.to_string();
	automation
		.create_matcher()
		.from(root)
		.depth(3)
		.filter_fn(Box::new(move |e: &UIElement| Ok(e.get_process_id()? == pid && e.get_name()? == title)))
		.control_type(ControlType::Window)
		.timeout(u64::try_from(timeout.as_millis()).expect("timeout"))
		.find_first()
		.is_ok()
}

pub fn wait_for_title(pid: u32, expected: &str) {
	let window = main_window(pid);
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let title = window.get_name().unwrap_or_default();
		if title == expected {
			return;
		}
		assert!(Instant::now() < deadline, "title stayed at {title:?}, expected {expected:?}");
		thread::sleep(Duration::from_millis(250));
	}
}

pub fn status_text(pid: u32) -> String {
	let automation = automation();
	let status_bar = automation
		.create_matcher()
		.from(main_window(pid))
		.depth(3)
		.control_type(ControlType::StatusBar)
		.timeout(10_000)
		.find_first()
		.expect("status bar");
	automation
		.create_matcher()
		.from(status_bar)
		.depth(2)
		.control_type(ControlType::Text)
		.timeout(5_000)
		.find_first()
		.expect("status bar pane")
		.get_name()
		.unwrap_or_default()
}

pub fn wait_for_status_prefix(pid: u32, prefix: &str) -> String {
	let deadline = Instant::now() + Duration::from_secs(10);
	loop {
		let text = status_text(pid);
		if text.starts_with(prefix) {
			return text;
		}
		assert!(Instant::now() < deadline, "status bar stayed at {text:?}, expected it to start with {prefix:?}");
		thread::sleep(Duration::from_millis(250));
	}
}

pub fn arrow_down() {
	send_key(VK_DOWN, KEYEVENTF_EXTENDEDKEY);
}

pub fn arrow_up() {
	send_key(VK_UP, KEYEVENTF_EXTENDEDKEY);
}

pub fn page_down() {
	send_key(VK_NEXT, KEYEVENTF_EXTENDEDKEY);
}

pub fn ctrl_home() {
	chord_with(&[VK_CONTROL], VK_HOME, KEYEVENTF_EXTENDEDKEY);
}

pub fn ctrl_end() {
	chord_with(&[VK_CONTROL], VK_END, KEYEVENTF_EXTENDEDKEY);
}

/// The repeated key-downs of a held arrow, and the key-up when it's let go.
pub fn hold_arrow_down(repeats: usize) {
	for _ in 0..repeats {
		send_inputs(&[key_input(VK_DOWN, KEYEVENTF_EXTENDEDKEY)]);
		thread::sleep(Duration::from_millis(30));
	}
	send_inputs(&[key_input(VK_DOWN, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP)]);
}

pub fn press(key: char) {
	send_key(letter(key), KEYBD_EVENT_FLAGS(0));
}

pub fn press_shifted(key: char) {
	let inputs = [
		key_input(VK_SHIFT, KEYBD_EVENT_FLAGS(0)),
		key_input(letter(key), KEYBD_EVENT_FLAGS(0)),
		key_input(letter(key), KEYEVENTF_KEYUP),
		key_input(VK_SHIFT, KEYEVENTF_KEYUP),
	];
	send_inputs(&inputs);
}

pub fn alt_f4() {
	let inputs = [
		key_input(VK_MENU, KEYBD_EVENT_FLAGS(0)),
		key_input(VK_F4, KEYBD_EVENT_FLAGS(0)),
		key_input(VK_F4, KEYEVENTF_KEYUP),
		key_input(VK_MENU, KEYEVENTF_KEYUP),
	];
	send_inputs(&inputs);
}

pub fn press_ctrl(key: char) {
	chord(&[VK_CONTROL], letter(key));
}

pub fn press_ctrl_shift(key: char) {
	chord(&[VK_CONTROL, VK_SHIFT], letter(key));
}

/// The key that types `key` on a US layout.
pub fn press_ctrl_punctuation(key: char) {
	let vk = match key {
		',' => VK_OEM_COMMA,
		';' => VK_OEM_1,
		_ => panic!("no key for {key:?}"),
	};
	chord(&[VK_CONTROL], vk);
}

pub fn ctrl_f4() {
	chord(&[VK_CONTROL], VK_F4);
}

pub fn ctrl_f8() {
	chord(&[VK_CONTROL], VK_F8);
}

pub fn ctrl_tab() {
	chord(&[VK_CONTROL], VK_TAB);
}

pub fn delete_key() {
	send_key(VK_DELETE, KEYBD_EVENT_FLAGS(0));
}

pub fn enter() {
	send_key(VK_RETURN, KEYBD_EVENT_FLAGS(0));
}

pub fn alt(key: char) {
	chord(&[VK_MENU], letter(key));
}

pub fn escape() {
	send_key(VK_ESCAPE, KEYBD_EVENT_FLAGS(0));
}

pub fn f5() {
	send_key(VK_F5, KEYBD_EVENT_FLAGS(0));
}

/// Sent as characters, so it works whatever the keyboard layout.
pub fn type_text(text: &str) {
	let inputs: Vec<INPUT> = text
		.encode_utf16()
		.flat_map(|unit| {
			[unicode_input(unit, KEYEVENTF_UNICODE), unicode_input(unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]
		})
		.collect();
	send_inputs(&inputs);
}

fn chord(modifiers: &[VIRTUAL_KEY], key: VIRTUAL_KEY) {
	chord_with(modifiers, key, KEYBD_EVENT_FLAGS(0));
}

/// `flags` is `KEYEVENTF_EXTENDEDKEY` for the keys that are also on the number pad, which are other keys to the app.
fn chord_with(modifiers: &[VIRTUAL_KEY], key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) {
	let down = KEYBD_EVENT_FLAGS(0);
	let inputs: Vec<INPUT> = modifiers
		.iter()
		.map(|&modifier| key_input(modifier, down))
		.chain([key_input(key, flags), key_input(key, flags | KEYEVENTF_KEYUP)])
		.chain(modifiers.iter().rev().map(|&modifier| key_input(modifier, KEYEVENTF_KEYUP)))
		.collect();
	send_inputs(&inputs);
}

const fn unicode_input(unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
	INPUT {
		r#type: INPUT_KEYBOARD,
		Anonymous: INPUT_0 {
			ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 },
		},
	}
}

/// Letters and digits are their own virtual-key codes.
fn letter(key: char) -> VIRTUAL_KEY {
	assert!(key.is_ascii_uppercase() || key.is_ascii_digit(), "not a letter or digit key: {key:?}");
	VIRTUAL_KEY(key as u16)
}

fn send_key(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) {
	send_inputs(&[key_input(key, flags), key_input(key, flags | KEYEVENTF_KEYUP)]);
}

fn send_inputs(inputs: &[INPUT]) {
	let size = i32::try_from(mem::size_of::<INPUT>()).expect("INPUT size");
	let sent = unsafe { SendInput(inputs, size) };
	assert_eq!(sent as usize, inputs.len(), "SendInput rejected the key events");
}

fn key_input(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
	let scan = u16::try_from(unsafe { MapVirtualKeyW(u32::from(key.0), MAPVK_VK_TO_VSC) }).expect("scan code");
	INPUT {
		r#type: INPUT_KEYBOARD,
		Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
	}
}

type Received = Arc<Mutex<Vec<(String, NotificationProcessing)>>>;

/// UI Automation notification events are what screen readers hear.
pub struct Notifications {
	automation: IUIAutomation5,
	root: IUIAutomationElement,
	handler: IUIAutomationNotificationEventHandler,
	received: Received,
	consumed: Cell<usize>,
}

impl Notifications {
	pub fn listen(pid: u32) -> Self {
		unsafe {
			let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
			let automation: IUIAutomation5 =
				CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).expect("IUIAutomation5 unavailable");
			let root = automation.GetRootElement().expect("desktop root");
			// The handler reads the sender's process ID from this cache.
			let cache = automation.CreateCacheRequest().expect("cache request");
			cache.AddProperty(UIA_ProcessIdPropertyId).expect("cache the process ID");
			let received = Received::default();
			let handler: IUIAutomationNotificationEventHandler =
				collector::Collector { pid: i32::try_from(pid).expect("pid"), received: Arc::clone(&received) }.into();
			automation
				.AddNotificationEventHandler(&root, TreeScope_Subtree, &cache, &handler)
				.expect("register the notification handler");
			Self { automation, root, handler, received, consumed: Cell::new(0) }
		}
	}

	/// Only notifications after the one the previous call matched count.
	pub fn wait_for(&self, text: &str, processing: NotificationProcessing) {
		let deadline = Instant::now() + Duration::from_secs(10);
		loop {
			let received = self.received.lock().expect("notification log").clone();
			let unread = &received[self.consumed.get()..];
			if let Some(index) = unread.iter().position(|(t, p)| t == text && *p == processing) {
				self.consumed.set(self.consumed.get() + index + 1);
				return;
			}
			assert!(Instant::now() < deadline, "no notification {text:?} with {processing:?}; unread: {unread:?}");
			thread::sleep(Duration::from_millis(100));
		}
	}
}

impl Notifications {
	/// How many times `text` has been announced since the last call that matched something, after giving a late duplicate `settle` to arrive.
	pub fn count_after(&self, text: &str, settle: Duration) -> usize {
		thread::sleep(settle);
		let received = self.received.lock().expect("notification log").clone();
		received[self.consumed.get()..].iter().filter(|(t, _)| t == text).count()
	}

	/// The first unread notification starting with `prefix`, however it is to be spoken; for text that depends on what was scanned.
	pub fn wait_for_prefix(&self, prefix: &str, timeout: Duration) -> String {
		let deadline = Instant::now() + timeout;
		loop {
			let received = self.received.lock().expect("notification log").clone();
			let unread = &received[self.consumed.get()..];
			if let Some(index) = unread.iter().position(|(t, _)| t.starts_with(prefix)) {
				self.consumed.set(self.consumed.get() + index + 1);
				return unread[index].0.clone();
			}
			assert!(Instant::now() < deadline, "no notification starting {prefix:?}; unread: {unread:?}");
			thread::sleep(Duration::from_millis(200));
		}
	}
}

impl Drop for Notifications {
	fn drop(&mut self) {
		unsafe {
			let _ = self.automation.RemoveNotificationEventHandler(&self.root, &self.handler);
		}
	}
}

mod collector {
	#![expect(clippy::pedantic, reason = "the implement macro generates code the pedantic lints flag")]
	use windows::{
		Win32::UI::Accessibility::{
			IUIAutomationElement, IUIAutomationNotificationEventHandler, IUIAutomationNotificationEventHandler_Impl,
			NotificationKind, NotificationProcessing,
		},
		core::{BSTR, Ref, Result, implement},
	};

	use super::Received;

	#[implement(IUIAutomationNotificationEventHandler)]
	pub(super) struct Collector {
		pub(super) pid: i32,
		pub(super) received: Received,
	}

	impl IUIAutomationNotificationEventHandler_Impl for Collector_Impl {
		fn HandleNotificationEvent(
			&self,
			sender: Ref<IUIAutomationElement>,
			_kind: NotificationKind,
			processing: NotificationProcessing,
			display: &BSTR,
			_activity: &BSTR,
		) -> Result<()> {
			let from_app =
				sender.as_ref().is_some_and(|sender| unsafe { sender.CachedProcessId() }.is_ok_and(|p| p == self.pid));
			if from_app {
				self.received.lock().expect("notification log").push((display.display().to_string(), processing));
			}
			Ok(())
		}
	}
}

pub fn wait_until(timeout: Duration, mut condition: impl FnMut() -> bool, describe: impl Fn() -> String) {
	let deadline = Instant::now() + timeout;
	loop {
		if condition() {
			return;
		}
		assert!(Instant::now() < deadline, "not reached within {timeout:?}: {}", describe());
		thread::sleep(Duration::from_millis(250));
	}
}
