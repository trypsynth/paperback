#![cfg_attr(not(test), windows_subsystem = "windows")]
#[cfg(any(target_os = "linux", target_os = "windows"))]
use doorbell::Ring;
#[cfg(target_os = "macos")]
use homeport::InstallKind;
use paperback_core::{panics, tls};

patois::embed_domain!();
patois::embed_wx_translations!();

mod audio_file;
mod audio_player;
mod config_ext;
mod ipc;
mod legacy_config;
#[cfg(any(target_os = "windows", test))]
mod link_marks;
mod links;
#[cfg(target_os = "linux")]
mod linux_integration;
#[cfg(target_os = "macos")]
mod macos_audio;
#[cfg(target_os = "macos")]
mod macos_xhe_aac;
mod ocr;
mod opus_source;
mod problem_report;
mod read_aloud;
#[cfg(any(target_os = "windows", test))]
mod rtf;
mod scanning;
#[cfg(any(target_os = "windows", target_os = "macos"))]
mod scribe;
mod shell;
#[cfg(test)]
mod test_locale;
mod text_format;
mod text_window;
mod translation_manager;
mod ui;
mod updater;
#[cfg(target_os = "windows")]
mod windows_audio;
#[cfg(target_os = "windows")]
mod windows_xhe_aac;
mod working_copy;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod xhe_aac;

use std::{env, fs, io};

use logkeeper::Logkeeper;
use paperback_core::version;
use ui::PaperbackApp;
use wxdragon::prelude::{Appearance, set_appearance};

fn main() {
	// Before logging or wxWidgets start, so a second copy hands over its files and exits without touching the running copy's log.
	#[cfg(any(target_os = "linux", target_os = "windows"))]
	let door = match doorbell::ring(ipc::APP_NAME, &ipc::message_from_args(env::args().skip(1))) {
		Ok(Ring::Delivered) => return,
		Ok(Ring::First(door)) => Ok(door),
		Err(e) => Err(e),
	};
	let _log_guard = Logkeeper::new(config_ext::config_dir(), "paperback")
		.with_crates(["paperback", "paperback_core", "ship_shape", "wx_utils"])
		.init(config_ext::log_level_from_disk());
	panics::end_process_unless_caught();
	tracing::info!(version = env!("CARGO_PKG_VERSION"), commit = version::COMMIT_HASH, "starting");
	// The updater's client takes rustls's process-wide provider when there is one, so this gives update checks the same post-quantum key exchange as downloads and Scribe.
	tls::install_default();
	#[cfg(any(target_os = "linux", target_os = "windows"))]
	match door {
		Ok(door) => ui::keep_door(door),
		Err(e) => {
			tracing::warn!(error = %e, "couldn't check for a running copy, so files opened from now on start another");
		}
	}
	problem_report::begin_session();
	cleanup_legacy_files();
	// Under `cargo run` macOS treats the unbundled binary as a Terminal background process with no menu bar; must run before wx initializes.
	#[cfg(target_os = "macos")]
	promote_unbundled_to_regular_app();
	#[cfg(target_os = "windows")]
	pin_rich_edit();
	let _ = wxdragon::main(|app| {
		let _ = set_appearance(Appearance::System);
		let app_state = PaperbackApp::new(app);
		let _ = Box::leak(Box::new(app_state));
	});
	tracing::info!("event loop ended");
	problem_report::end_session();
}

/// wx frees the rich edit library before COM shuts down, so a screen reader's accessibility objects in it crashed the process at exit.
#[cfg(target_os = "windows")]
fn pin_rich_edit() {
	use windows::{Win32::System::LibraryLoader::LoadLibraryW, core::w};
	if let Err(e) = unsafe { LoadLibraryW(w!("msftedit.dll")) } {
		tracing::warn!(error = %e, "could not pin msftedit.dll");
	}
}

#[cfg(target_os = "macos")]
fn promote_unbundled_to_regular_app() {
	use objc2::MainThreadMarker;
	use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
	// When in a bundle, MacOS handles this for us.
	if config_ext::home().kind() == InstallKind::MacBundle {
		return;
	}
	let Some(main_thread) = MainThreadMarker::new() else { return };
	let app = NSApplication::sharedApplication(main_thread);
	app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
	#[expect(deprecated, reason = "its replacement, activate, needs macOS 14")]
	app.activateIgnoringOtherApps(true);
}

fn cleanup_legacy_files() {
	let dir = config_ext::home().exe_dir();
	for name in ["nvdaControllerClient64.dll", "SAAPI64.dll", "pdfium.dll", "libpdfium.so"] {
		let path = dir.join(name);
		if let Err(e) = fs::remove_file(&path)
			&& e.kind() != io::ErrorKind::NotFound
		{
			tracing::warn!(path = %path.display(), error = %e, "failed to remove legacy file");
		}
	}
	if let Err(e) = fs::remove_dir_all(dir.join("langs"))
		&& e.kind() != io::ErrorKind::NotFound
	{
		tracing::warn!(error = %e, "failed to remove legacy langs directory");
	}
}
