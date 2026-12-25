use std::{env, error::Error, path::Path, process::Command};
#[cfg(windows)]
use std::{fs, path::PathBuf};

#[cfg(windows)]
use shipfitter::package::{self, Zip};

use crate::workspace::{QUICK_PROFILE, QUICK_RUSTC, project_root, quick_build};

pub fn release() -> Result<(), Box<dyn Error>> {
	// One package per invocation: built together, Cargo leaks wxdragon-sys's library paths into pb, whose comctl32 imports then fail with "entry point not found" without paperback.exe's manifest.
	#[cfg(target_os = "macos")]
	return build_mac_dmg(&project_root());
	#[cfg(not(target_os = "macos"))]
	{
		for package in ["paperback", "pb"] {
			build(&project_root(), package, None)?;
		}
		let target_dir = project_root().join("target/release");
		let exe_name = if cfg!(windows) { "paperback.exe" } else { "paperback" };
		let pb_exe_name = if cfg!(windows) { "pb.exe" } else { "pb" };
		let exe_path = target_dir.join(exe_name);
		let pb_exe_path = target_dir.join(pb_exe_name);
		if !exe_path.exists() {
			return Err("Executable not found".into());
		}
		println!("Packaging binary...");
		#[cfg(windows)]
		{
			let helper_path = build_tts32_helper(&project_root(), &target_dir)?;
			build_zip_package(&target_dir, &exe_path, &pb_exe_path, &helper_path)?;
			package::inno_setup(&target_dir.join("paperback.iss"))?;
		}
		#[cfg(not(windows))]
		{
			build_linux_packages(&target_dir, &exe_path, &pb_exe_path)?;
		}
		Ok(())
	}
}

fn build(root: &Path, package: &str, target: Option<&str>) -> Result<(), Box<dyn Error>> {
	let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
	let mut command = Command::new(cargo);
	command.current_dir(root);
	if quick_build() {
		command.args(["rustc", "--release", "-p", package, "--bin", package]).args(QUICK_PROFILE);
	} else {
		command.args(["build", "--release", "-p", package]);
	}
	if let Some(target) = target {
		command.args(["--target", target]);
	}
	if quick_build() {
		command.args(QUICK_RUSTC);
	}
	run(&mut command)
}

/// Universal, so Intel Macs get the single `paperback.dmg` the updater and website look for.
#[cfg(target_os = "macos")]
fn build_mac_dmg(root: &Path) -> Result<(), Box<dyn Error>> {
	use std::fs;

	use shipfitter::macos::{dmg, sign};

	const TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
	// One package per invocation, for the reason given in `release`.
	for target in TARGETS {
		for package in ["paperback", "pb"] {
			build(root, package, Some(target))?;
		}
	}
	let slices = TARGETS.map(|target| root.join("target").join(target).join("release"));
	let target_dir = root.join("target/release");
	let bundle = target_dir.join("Paperback.app");
	if bundle.exists() {
		fs::remove_dir_all(&bundle)?;
	}
	fs::create_dir_all(&target_dir)?;
	// build.rs lays out the bundle before the binaries are linked, so they're merged in now.
	run(Command::new("ditto").arg(slices[0].join("Paperback.app")).arg(&bundle))?;
	let macos_dir = bundle.join("Contents/MacOS");
	for name in ["paperback", "pb"] {
		let inputs = slices.each_ref().map(|dir| dir.join(name));
		if !inputs.iter().all(|input| input.exists()) {
			return Err(format!("{name} not found for every architecture after build").into());
		}
		run(Command::new("lipo").arg("-create").args(&inputs).arg("-output").arg(macos_dir.join(name)))?;
	}
	println!("Built app: {}", bundle.display());
	sign(&bundle, &[])?;
	let dmg_path = target_dir.join("paperback.dmg");
	dmg(&bundle, &dmg_path)?;
	println!("Created DMG: {}", dmg_path.display());
	Ok(())
}

fn run(command: &mut Command) -> Result<(), Box<dyn Error>> {
	if command.status()?.success() { Ok(()) } else { Err(format!("{command:?} failed").into()) }
}

#[cfg(windows)]
fn build_tts32_helper(root: &Path, target_dir: &Path) -> Result<PathBuf, Box<dyn Error>> {
	let dest = target_dir.join("paperback-tts32.exe");
	let built = root.join("target/i686-pc-windows-msvc/release/paperback-tts32.exe");
	build(root, "paperback-tts32", Some("i686-pc-windows-msvc"))?;
	if !built.exists() {
		return Err("paperback-tts32.exe not found after build".into());
	}
	fs::copy(&built, &dest)?;
	Ok(dest)
}

#[cfg(windows)]
fn build_zip_package(
	target_dir: &Path,
	exe_path: &Path,
	pb_exe_path: &Path,
	helper_path: &Path,
) -> Result<(), Box<dyn Error>> {
	let package_path = target_dir.join("paperback.zip");
	let mut zip = Zip::create(&package_path)?;
	zip.file(exe_path, "paperback.exe")?;
	if pb_exe_path.exists() {
		zip.file(pb_exe_path, "pb.exe")?;
	} else {
		println!("Warning: pb binary not found, skipping.");
	}
	zip.file(helper_path, "paperback-tts32.exe")?;
	zip.finish()?;
	println!("Created zip: {}", package_path.display());
	Ok(())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn build_linux_packages(target_dir: &Path, exe_path: &Path, pb_exe_path: &Path) -> Result<(), Box<dyn Error>> {
	use shipfitter::package::{AppImage, TarGz};

	let mut binaries = vec![exe_path];
	if pb_exe_path.exists() {
		binaries.push(pb_exe_path);
	} else {
		println!("Warning: pb binary not found, skipping.");
	}
	let package_path = target_dir.join("paperback.tar.gz");
	let mut tarball = TarGz::create(&package_path)?;
	for binary in &binaries {
		tarball.file(binary, &binary.file_name().unwrap().to_string_lossy())?;
	}
	tarball.finish()?;
	println!("Created tar.gz: {}", package_path.display());
	// `linux_integration.rs` copies the desktop file and icon from the AppDir root into the user's own directories.
	let root = project_root();
	let appimage = AppImage {
		binaries: &binaries,
		desktop_file: &root.join("paperback.desktop"),
		icon: &root.join("crates/paperback/assets/paperback.png"),
		// The runtime sets ARGV0 to the invoked name, so the ~/.local/bin/pb symlink from the setup dialog runs the CLI.
		app_run: Some(
			r#"#!/bin/sh
HERE="$(dirname "$(readlink -f "${0}")")"
case "$(basename "${ARGV0:-$0}")" in
	pb) exec "${HERE}/usr/bin/pb" "$@" ;;
	*) exec "${HERE}/usr/bin/paperback" "$@" ;;
esac
"#,
		),
	};
	let output_path = target_dir.join("paperback.AppImage");
	if appimage.build(&output_path)? {
		println!("Created AppImage: {}", output_path.display());
	}
	Ok(())
}
