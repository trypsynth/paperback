#[cfg(target_os = "macos")]
use std::path::Path;
use std::{
	collections::VecDeque,
	env,
	rc::Rc,
	sync::{
		Mutex,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
	thread,
	time::{Duration, SystemTime},
};

use paperback_core::config::ConfigManager;
use wxdragon::{app, prelude::*};

use super::MainWindow;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use crate::ipc::commands_from_message;
#[cfg(target_os = "linux")]
use crate::linux_integration;
use crate::{
	config_ext::{config_toml_path, get_update_channel, is_waiting_after_refusal},
	ipc::target_for_argument,
	legacy_config::migrate_if_needed,
	problem_report,
	translation_manager::TranslationManager,
};

pub struct PaperbackApp {
	_config: Rc<Mutex<ConfigManager>>,
	_main_window: Rc<MainWindow>,
}

static MAIN_WINDOW_PTR: AtomicUsize = AtomicUsize::new(0);

impl PaperbackApp {
	pub fn new(app: App) -> Self {
		#[cfg(not(target_os = "macos"))]
		let _ = app;
		migrate_if_needed();
		let mut config = ConfigManager::new();
		let _ = config.initialize(config_toml_path());
		{
			let mut translations = TranslationManager::instance().lock().unwrap();
			translations.initialize();
			let preferred_language = config.get_app_string("language", "");
			if !preferred_language.is_empty() {
				translations.set_language(&preferred_language);
			}
		}
		let config = Rc::new(Mutex::new(config));
		let main_window = Rc::new(MainWindow::new(Rc::clone(&config)));
		MAIN_WINDOW_PTR.store(Rc::as_ptr(&main_window) as usize, Ordering::SeqCst);
		set_top_window(main_window.frame());
		#[cfg(any(target_os = "linux", target_os = "windows"))]
		listen_for_other_copies();
		main_window.show();
		#[cfg(target_os = "linux")]
		linux_integration::maybe_run_first_run_setup(main_window.frame(), &config);
		#[cfg(target_os = "macos")]
		app.on_should_terminate(|| {
			tracing::debug!("allowing native macOS termination request");
			true
		});
		#[cfg(target_os = "macos")]
		app.on_reopen_app(|| {
			if let Some(window) = main_window_from_ptr() {
				window.show_from_dock();
			}
		});
		// Finder delivers documents via the odoc Apple Event, not argv, so "Open with" and double-click never reach `open_from_command_line`.
		#[cfg(target_os = "macos")]
		app.on_open_files(|files| {
			if let Some(window) = main_window_from_ptr() {
				window.show_from_dock();
				for file in &files {
					tracing::info!(path = %file, "opening file from macOS open-files event");
					window.open_file(Path::new(file), false);
				}
			}
		});
		open_from_command_line(&main_window);
		let (check_updates, channel) = {
			let cfg = config.lock().unwrap();
			let waiting = is_waiting_after_refusal(&cfg, SystemTime::now());
			if waiting {
				tracing::info!("not checking for updates, since one was refused recently");
			}
			(cfg.get_app_bool("check_for_updates_on_startup", true) && !waiting, get_update_channel(&cfg))
		};
		// Queued so the main window is up and focused before the question takes the focus.
		wx_utils::post_to_ui(move || {
			let Some(window) = main_window_from_ptr() else { return };
			problem_report::offer_after_crash(window.frame());
			// Only once the question is answered: an update accepted over it couldn't quit the app, whose forced end then counted as another crash (#1344).
			if check_updates {
				window.check_for_updates(true, channel);
			}
		});
		Self { _config: config, _main_window: main_window }
	}
}

fn open_from_command_line(main_window: &MainWindow) {
	if let Some(argument) = env::args().nth(1) {
		let target = target_for_argument(&argument);
		tracing::info!(?target, "opening from command line");
		main_window.open_target(target, true);
	}
}

pub fn main_window_from_ptr() -> Option<&'static MainWindow> {
	let ptr = MAIN_WINDOW_PTR.load(Ordering::SeqCst);
	if ptr == 0 {
		return None;
	}
	unsafe { (ptr as *const MainWindow).as_ref() }
}

type Waiting = Box<dyn FnOnce(&'static MainWindow) + Send>;

static WAITING: Mutex<VecDeque<Waiting>> = Mutex::new(VecDeque::new());
static RETRY_PENDING: AtomicBool = AtomicBool::new(false);

/// In order, once no modal dialog holds the manager or config: blocking on them from inside its event loop hung the app for good.
pub fn when_unlocked(action: impl FnOnce(&'static MainWindow) + Send + 'static) {
	WAITING.lock().unwrap().push_back(Box::new(action));
	wx_utils::post_to_ui(run_waiting);
}

fn run_waiting() {
	let Some(window) = main_window_from_ptr() else { return };
	loop {
		if window.locks_held() {
			if !RETRY_PENDING.swap(true, Ordering::SeqCst) {
				thread::spawn(|| {
					thread::sleep(Duration::from_millis(250));
					RETRY_PENDING.store(false, Ordering::SeqCst);
					wx_utils::post_to_ui(run_waiting);
				});
			}
			return;
		}
		let Some(action) = WAITING.lock().unwrap().pop_front() else { return };
		action(window);
	}
}

/// The first copy's door, kept from `main`, where the check for a running copy happens before wxWidgets starts, until the main window can take messages.
#[cfg(any(target_os = "linux", target_os = "windows"))]
static DOOR: Mutex<Option<doorbell::Door>> = Mutex::new(None);

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub fn keep_door(door: doorbell::Door) {
	*DOOR.lock().unwrap() = Some(door);
}

/// Copies started while this one runs hand over their files here. Until it's called, their messages wait.
#[cfg(any(target_os = "linux", target_os = "windows"))]
fn listen_for_other_copies() {
	let Some(door) = DOOR.lock().unwrap().take() else { return };
	door.listen(|message| {
		when_unlocked(move |window| {
			for command in commands_from_message(&message) {
				window.handle_ipc_command(command);
			}
		});
	});
}

/// Starts the wait before the next startup check.
pub fn note_update_refused(at: SystemTime) {
	when_unlocked(move |window| window.note_update_refused(at));
}

/// Force-closes so normal persistence and audio cleanup run, which the updater's default `process::exit` would skip, without macOS's hide-on-close veto.
pub fn quit_for_update() {
	// The update has downloaded and its installer waits for this process to end, so these lines say how far quitting got when it stalls (#1344).
	tracing::info!("update ready to install; quitting for it");
	if let Some(window) = main_window_from_ptr() {
		tracing::info!(locks_held = window.locks_held(), "closing for the update");
		window.frame().enable(false);
		window.announce_update_restart();
	}
	// macOS posts live-region announcements on the next run-loop iteration, so the window stays alive briefly without blocking the UI thread.
	thread::spawn(|| {
		thread::sleep(Duration::from_secs(2));
		wx_utils::post_to_ui(|| close_dialogs_then_quit(DIALOG_CLOSE_TRIES));
	});
}

/// How often a dialog is asked to close, a tenth of a second apart, before quitting goes on with it open.
const DIALOG_CLOSE_TRIES: u32 = 30;

/// Closes the dialogs over the main window first, the newest one first. wxWidgets ignores a request to end the main event loop while a dialog runs its own, and closing the window frees the dialog that loop still uses.
fn close_dialogs_then_quit(tries: u32) {
	if tries > 0 && main_window_from_ptr().is_some_and(MainWindow::close_dialog) {
		tracing::info!("closing a dialog for the update");
		thread::spawn(move || {
			thread::sleep(Duration::from_millis(100));
			wx_utils::post_to_ui(move || close_dialogs_then_quit(tries - 1));
		});
		return;
	}
	// The close handler locks the document manager, so closing inside a modal that holds it, like a password prompt the update offer opened over, hung for good.
	when_unlocked(|_| finish_quit_for_update());
}

fn finish_quit_for_update() {
	if let Some(window) = main_window_from_ptr() {
		tracing::info!(locks_held = window.locks_held(), "closing the main window for the update");
		window.frame().close(true);
	}
	tracing::info!("ending the event loop for the update");
	end_event_loop();
}

/// Asks again until the loop ends, since this can run while the loop of a dialog that just closed is still finishing, where wxWidgets ignores the request.
fn end_event_loop() {
	let Some(app) = app::get_app_instance() else { return };
	app.exit_main_loop();
	thread::spawn(|| {
		thread::sleep(Duration::from_millis(100));
		wx_utils::post_to_ui(end_event_loop);
	});
}
