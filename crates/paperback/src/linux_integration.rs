//! First-launch stand-in for the installer's Tasks page, since AppImages have no install step; a `.deb` or `.rpm` ships its own desktop file and associations instead.
use std::{
	env,
	ffi::OsStr,
	fs, io,
	os::unix::{
		ffi::OsStrExt,
		fs::{PermissionsExt, symlink},
	},
	path::PathBuf,
	process,
	process::Command,
	sync::Mutex,
};

use paperback_core::config::ConfigManager;
use paperback_formats::{EPUB, PDF};
use patois::t;
use wxdragon::prelude::Frame;

use crate::{
	problem_report,
	ui::{ChoiceAction, SetupChoice, show_linux_setup_dialog},
};

/// Left unset on Cancel, so declining offers setup again next launch rather than skipping it for good.
const SETUP_DONE_KEY: &str = "linux_file_associations_setup_done";

const DESKTOP_FILE_ID: &str = "paperback.desktop";

/// `.opf` has no registered media type; mime packages are additive, so this can't conflict with anything else claiming it.
const DAISY_OPF_MIME_INFO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
	<mime-type type="application/x-daisy-opf">
		<comment>DAISY Open Packaging Format</comment>
		<glob pattern="*.opf"/>
	</mime-type>
</mime-info>
"#;

/// `.qch` has no registered media type either. A Qt help file is an SQLite database, which shared-mime-info sniffs as `application/vnd.sqlite3`, so the glob is weighted to win over the magic.
const QCH_MIME_INFO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
	<mime-type type="application/x-qt-qch">
		<comment>Qt Compressed Help</comment>
		<sub-class-of type="application/vnd.sqlite3"/>
		<glob pattern="*.qch" weight="60"/>
	</mime-type>
</mime-info>
"#;

/// The same goes for `.qrd`, another SQLite database.
const QRD_MIME_INFO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
	<mime-type type="application/x-qread">
		<comment>QRead book</comment>
		<sub-class-of type="application/vnd.sqlite3"/>
		<glob pattern="*.qrd" weight="60"/>
	</mime-type>
</mime-info>
"#;

/// The other formats nothing on Linux has a type for. `.pef` is also a Pentax camera's raw photo, and `.inf` is most often a Windows setup file, so those two are told apart by what is in them.
const BOOKS_MIME_INFO: &str = include_str!("../assets/linux-mime-types.xml");

pub fn maybe_run_first_run_setup(parent: &Frame, config: &Mutex<ConfigManager>) {
	let Ok(appimage_path) = env::var("APPIMAGE") else { return };
	if config.lock().unwrap().get_app_bool(SETUP_DONE_KEY, false) {
		return;
	}
	let choices = setup_choices();
	// Cancel quits rather than dropping the user into a main window they never asked to open.
	let Some(selections) = show_linux_setup_dialog(parent, &choices) else {
		problem_report::end_session();
		process::exit(0);
	};
	if let Err(err) = apply_selections(&appimage_path, &choices, &selections) {
		tracing::warn!(error = %err, "failed to set up Linux desktop integration");
	}
	config.lock().unwrap().set_app_bool(SETUP_DONE_KEY, true);
}

/// The Windows installer's boxes, with the same ones ticked. It has one more, for a Start Menu shortcut, but here the applications menu entry is also what lists Paperback in "Open with", so it is always installed.
fn setup_choices() -> Vec<SetupChoice> {
	vec![
		SetupChoice {
			// TRANSLATORS: Checkbox in the Linux setup dialog for a Paperback shortcut on the desktop
			label: t("Create a desktop shortcut"),
			action: ChoiceAction::DesktopShortcut,
			default_checked: true,
		},
		SetupChoice {
			// TRANSLATORS: Checkbox in the Linux setup dialog: EPUB books open in Paperback when opened from the file manager
			label: t("Make Paperback the default app for EPUB books (*.epub)"),
			action: ChoiceAction::MakeDefault(EPUB.mime_types),
			default_checked: EPUB.installer.default_checked,
		},
		SetupChoice {
			// TRANSLATORS: Checkbox in the Linux setup dialog: PDF files open in Paperback when opened from the file manager
			label: t("Make Paperback the default app for PDF files (*.pdf)"),
			action: ChoiceAction::MakeDefault(PDF.mime_types),
			default_checked: PDF.installer.default_checked,
		},
		SetupChoice {
			// TRANSLATORS: Checkbox label in the Linux setup dialog, offering to make the `pb`
			// command-line tool (Paperback's headless document-to-text/HTML converter) runnable
			// from a shell. Mirrors the Windows installer's "Add Paperback directory to PATH" task.
			label: t("Add the pb command-line tool to PATH"),
			action: ChoiceAction::AddPbToPath,
			default_checked: false,
		},
	]
}

/// Everything Paperback opens, which the desktop entry lists for "Open with" whatever is ticked; listing a type takes nothing over. `.zip`, which several formats open, has no format of its own to name it.
fn open_with_mime_types() -> Vec<&'static str> {
	let mut mime_types: Vec<&str> =
		paperback_formats::ALL.iter().flat_map(|format| format.mime_types.iter().copied()).collect();
	mime_types.push("application/zip");
	mime_types
}

fn apply_selections(appimage_path: &str, choices: &[SetupChoice], selections: &[bool]) -> io::Result<()> {
	let apps_dir = local_share_dir("applications")?;
	fs::create_dir_all(&apps_dir)?;
	let icon_name = install_icon().unwrap_or_else(|_| "paperback".to_string());
	let entry = desktop_entry(appimage_path, &icon_name, &open_with_mime_types());
	fs::write(apps_dir.join(DESKTOP_FILE_ID), &entry)?;
	install_mime_info();
	run_best_effort("update-desktop-database", &[&apps_dir.to_string_lossy()]);
	for (choice, _) in choices.iter().zip(selections).filter(|(_, checked)| **checked) {
		match choice.action {
			ChoiceAction::DesktopShortcut => {
				if let Err(err) = add_desktop_shortcut(&entry) {
					tracing::debug!(error = %err, "failed to create the desktop shortcut");
				}
			}
			ChoiceAction::MakeDefault(mime_types) => {
				for mime in mime_types {
					run_best_effort("xdg-mime", &["default", DESKTOP_FILE_ID, mime]);
				}
			}
			ChoiceAction::AddPbToPath => add_pb_to_local_bin(appimage_path),
		}
	}
	Ok(())
}

/// File managers only launch a desktop entry on the desktop that is executable, and GNOME's also wants it marked as trusted.
fn add_desktop_shortcut(entry: &str) -> io::Result<()> {
	let path = desktop_dir()?.join(DESKTOP_FILE_ID);
	fs::write(&path, entry)?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
	run_best_effort("gio", &["set", &path.to_string_lossy(), "metadata::trusted", "true"]);
	Ok(())
}

/// The desktop folder is named in the user's language, which `xdg-user-dir` knows.
fn desktop_dir() -> io::Result<PathBuf> {
	let home = PathBuf::from(env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is not set"))?);
	let named = Command::new("xdg-user-dir")
		.arg("DESKTOP")
		.output()
		.ok()
		.filter(|output| output.status.success())
		.map(|output| PathBuf::from(OsStr::from_bytes(output.stdout.trim_ascii_end())))
		.filter(|dir| !dir.as_os_str().is_empty());
	let dir = named.unwrap_or_else(|| home.join("Desktop"));
	// `xdg-user-dir` answers the home folder when there is no desktop folder.
	if dir == home || !dir.is_dir() {
		return Err(io::Error::other("there is no desktop folder"));
	}
	Ok(dir)
}

/// Links to the AppImage, not the `usr/bin/pb` inside its mount that vanishes on exit; `AppRun` dispatches on `$ARGV0`, so running the link as `pb` runs the CLI.
fn add_pb_to_local_bin(appimage_path: &str) {
	let Ok(bin_dir) = local_bin_dir() else { return };
	if fs::create_dir_all(&bin_dir).is_err() {
		return;
	}
	let link_path = bin_dir.join("pb");
	let _ = fs::remove_file(&link_path);
	if let Err(err) = symlink(appimage_path, &link_path) {
		tracing::debug!(error = %err, "failed to symlink pb into ~/.local/bin");
	}
}

fn local_bin_dir() -> io::Result<PathBuf> {
	let home = env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is not set"))?;
	Ok(PathBuf::from(home).join(".local/bin"))
}

fn desktop_entry(appimage_path: &str, icon_name: &str, mime_types: &[&str]) -> String {
	let mime_types = mime_types.join(";");
	format!(
		"[Desktop Entry]\n\
		 Type=Application\n\
		 Name=Paperback\n\
		 GenericName=Document Reader\n\
		 Comment=Lightweight, fast, and accessible ebook and document reader\n\
		 Exec=\"{appimage_path}\" %f\n\
		 Icon={icon_name}\n\
		 Terminal=false\n\
		 Categories=Office;Viewer;GTK;\n\
		 StartupNotify=true\n\
		 MimeType={mime_types};\n"
	)
}

/// So the desktop entry still has an icon once the AppImage is no longer mounted.
fn install_icon() -> io::Result<String> {
	let icons_dir = local_share_dir("icons/hicolor/512x512/apps")?;
	fs::create_dir_all(&icons_dir)?;
	if let Ok(appdir) = env::var("APPDIR") {
		let src = PathBuf::from(appdir).join("paperback.png");
		if src.is_file() {
			fs::copy(&src, icons_dir.join("paperback.png"))?;
		}
	}
	Ok("paperback".to_string())
}

fn install_mime_info() {
	let Ok(mime_packages_dir) = local_share_dir("mime/packages") else { return };
	if fs::create_dir_all(&mime_packages_dir).is_err() {
		return;
	}
	let packages = [
		("paperback-daisy.xml", DAISY_OPF_MIME_INFO),
		("paperback-qch.xml", QCH_MIME_INFO),
		("paperback-qrd.xml", QRD_MIME_INFO),
		("paperback-books.xml", BOOKS_MIME_INFO),
	];
	if packages.iter().any(|(name, info)| fs::write(mime_packages_dir.join(name), info).is_err()) {
		return;
	}
	if let Ok(mime_home) = local_share_dir("mime") {
		run_best_effort("update-mime-database", &[&mime_home.to_string_lossy()]);
	}
}

fn local_share_dir(sub: &str) -> io::Result<PathBuf> {
	if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
		return Ok(PathBuf::from(data_home).join(sub));
	}
	let home = env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is not set"))?;
	Ok(PathBuf::from(home).join(".local/share").join(sub))
}

fn run_best_effort(program: &str, args: &[&str]) {
	if let Err(err) = Command::new(program).args(args).status() {
		tracing::debug!(program, error = %err, "optional Linux desktop-integration command failed to run");
	}
}
