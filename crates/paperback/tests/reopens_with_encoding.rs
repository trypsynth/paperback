#![cfg(target_os = "windows")]

mod common;

use std::{fs, thread, time::Duration};

use paperback_core::util::encoding::TextEncoding;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Goes through View > Reopen with Encoding by keyboard to the item `down` places below the first, Detect Automatically.
fn choose_encoding(down: usize) {
	common::alt('V');
	thread::sleep(Duration::from_millis(500));
	common::press('E');
	thread::sleep(Duration::from_millis(500));
	for _ in 0..down {
		common::arrow_down();
		thread::sleep(Duration::from_millis(50));
	}
	common::enter();
}

fn wait_for_text(pid: u32, expected: &str) {
	let shown = || common::reader_text(pid).unwrap_or_default();
	common::wait_until(TIMEOUT, || shown().contains(expected), || format!("the text is {:?}", shown()));
}

#[test]
#[ignore = "drives the real GUI via UI Automation; needs an interactive desktop"]
fn a_misread_text_file_is_read_in_the_encoding_chosen_and_stays_in_it() {
	let mut app = common::launch_on(
		"reopens-with-encoding",
		|dir| {
			let path = dir.join("polish.txt");
			// One accented letter is too little to tell Polish from Spanish by.
			fs::write(&path, b"Dzie\xF1 dobry").expect("write the text file");
			path
		},
		|config| config.app.restore_previous_documents = true,
	);
	common::wait_for_reader_focus(app.pid);
	wait_for_text(app.pid, "Dzieñ dobry");
	let polish = TextEncoding::ALL.iter().position(|encoding| encoding.name() == "windows-1250").unwrap();
	choose_encoding(polish + 1);
	wait_for_text(app.pid, "Dzień dobry");
	common::alt_f4();
	assert!(app.wait_exit(TIMEOUT).success());
	let app = app.relaunch();
	common::wait_for_reader_focus(app.pid);
	wait_for_text(app.pid, "Dzień dobry");
	choose_encoding(0);
	wait_for_text(app.pid, "Dzieñ dobry");
}
