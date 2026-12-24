//! 32-bit speech helper executable speaking SAPI 4 and 32-bit SAPI 5 voices over stdin/stdout.

#[cfg(windows)]
mod sapi4;
#[cfg(windows)]
mod sapi4_ffi;

use std::process::ExitCode;
#[cfg(windows)]
use std::{
	fs::File,
	io::{self, BufWriter},
	process,
	sync::mpsc,
	thread,
};

#[cfg(windows)]
use paperback_tts32::{
	protocol::{EngineKind, Request, Response, read_request, write_response},
	sapi5,
};

#[cfg(windows)]
fn isolate_ipc_stdout() -> anyhow::Result<File> {
	use std::os::windows::io::{FromRawHandle, OwnedHandle};

	use windows::Win32::{
		Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, INVALID_HANDLE_VALUE},
		Storage::FileSystem::{
			CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE,
			OPEN_EXISTING,
		},
		System::{
			Console::{GetStdHandle, STD_OUTPUT_HANDLE, SetStdHandle},
			Threading::GetCurrentProcess,
		},
	};
	use windows_core::w;

	unsafe extern "C" {
		fn _open(path: *const i8, oflag: i32, pmode: i32) -> i32;
		fn _dup2(fd1: i32, fd2: i32) -> i32;
		fn _close(fd: i32) -> i32;
	}
	const O_WRONLY: i32 = 0x0001;

	unsafe {
		let orig = GetStdHandle(STD_OUTPUT_HANDLE)?;
		let mut dup = HANDLE::default();
		let proc_handle = GetCurrentProcess();
		DuplicateHandle(proc_handle, orig, proc_handle, &raw mut dup, 0, false, DUPLICATE_SAME_ACCESS)?;
		// Redirect Win32 STD_OUTPUT_HANDLE and CRT fd 1 to NUL so noisy DLLs cannot corrupt IPC frames.
		let nul = CreateFileW(
			w!("NUL"),
			FILE_GENERIC_WRITE.0,
			FILE_SHARE_READ | FILE_SHARE_WRITE,
			None,
			OPEN_EXISTING,
			FILE_FLAGS_AND_ATTRIBUTES::default(),
			None,
		)?;
		if nul != INVALID_HANDLE_VALUE {
			let _ = SetStdHandle(STD_OUTPUT_HANDLE, nul);
		}
		let nul_fd = _open(c"NUL".as_ptr(), O_WRONLY, 0);
		if nul_fd >= 0 {
			let _ = _dup2(nul_fd, 1);
			let _ = _close(nul_fd);
		}
		Ok(File::from(OwnedHandle::from_raw_handle(dup.0)))
	}
}

#[cfg(windows)]
fn suppress_error_dialogs() {
	use windows::Win32::System::Diagnostics::Debug::{
		SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode,
	};

	// Ensure a crashing or missing-DLL synthesizer terminates immediately rather than stalling behind a modal dialog.
	unsafe {
		SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
	}
}

/// Ends the process at once when Paperback closes its end of the pipe, even while a voice is speaking or hung, so a helper never outlives it or keeps this file locked during an update.
#[cfg(windows)]
fn exit_with_paperback() -> ! {
	use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

	// Not `process::exit`, which runs the voices' own DLL cleanup while they're in use on another thread.
	let _ = unsafe { TerminateProcess(GetCurrentProcess(), 0) };
	process::abort()
}

#[cfg(windows)]
fn respond(request: Request, sapi4_host: &mut Option<sapi4::Sapi4Host>) -> anyhow::Result<Response> {
	Ok(match request {
		Request::ListVoices(EngineKind::Sapi4) => Response::Voices(sapi4(sapi4_host)?.list_voices()?),
		Request::ListVoices(EngineKind::Sapi5) => Response::Voices(sapi5::list_voices()?),
		Request::Synthesize { engine: EngineKind::Sapi4, voice, text, rate_percent, pitch_percent } => {
			Response::Audio(sapi4(sapi4_host)?.synthesize(voice, text, rate_percent, pitch_percent)?)
		}
		Request::Synthesize { engine: EngineKind::Sapi5, voice, text, rate_percent, pitch_percent } => {
			Response::Audio(sapi5::synthesize(voice.as_deref(), &text, rate_percent, pitch_percent)?)
		}
	})
}

/// The SAPI 4 host, started when it's first needed.
#[cfg(windows)]
fn sapi4(host: &mut Option<sapi4::Sapi4Host>) -> anyhow::Result<&sapi4::Sapi4Host> {
	if host.is_none() {
		*host = Some(sapi4::Sapi4Host::start()?);
	}
	Ok(host.as_ref().expect("initialized above"))
}

#[cfg(windows)]
fn run() -> anyhow::Result<()> {
	suppress_error_dialogs();
	let mut ipc_out = BufWriter::new(isolate_ipc_stdout()?);
	let (sender, requests) = mpsc::channel();
	thread::spawn(move || {
		let mut stdin = io::stdin().lock();
		loop {
			let request = match read_request(&mut stdin) {
				Ok(Some(request)) => request,
				Ok(None) => exit_with_paperback(),
				Err(error) => {
					eprintln!("paperback-tts32: {error:#}");
					exit_with_paperback()
				}
			};
			if sender.send(request).is_err() {
				break;
			}
		}
	});
	let mut sapi4_host = None;
	for request in requests {
		let response = respond(request, &mut sapi4_host).unwrap_or_else(|error| Response::Error(format!("{error:#}")));
		write_response(&mut ipc_out, &response)?;
	}
	Ok(())
}

#[cfg(not(windows))]
fn run() -> anyhow::Result<()> {
	anyhow::bail!("paperback-tts32 is only supported on Windows")
}

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("paperback-tts32: {error:#}");
			ExitCode::FAILURE
		}
	}
}
