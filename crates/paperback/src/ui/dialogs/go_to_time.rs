use live_region::LiveRegion;
use paperback_core::audio::clock::{self, TimeEntryError};
use patois::t;
use wxdragon::prelude::*;

use super::go_to::show_text_dialog;

pub fn show_go_to_time_dialog(parent: &Frame, current_ms: u64, total_ms: u64, live_region: LiveRegion) -> Option<u64> {
	// TRANSLATORS: Title of the Go to Time dialog, which jumps to a time typed in, in an audiobook
	let title = t("Go to Time");
	let current = clock::format_ms(current_ms);
	// TRANSLATORS: Label of the field in the Go to Time dialog. The first {} is the time played so far and the second is the recording's length, both written like 1:02:03
	let label = t("Go to time ({}/{}):").replacen("{}", &current, 1).replacen("{}", &clock::format_ms(total_ms), 1);
	show_text_dialog(parent, &title, &label, &current, false, live_region, move |text| {
		clock::resolve_entry_ms(text, current_ms, total_ms).map_err(|error| match error {
			// TRANSLATORS: Announced when what was typed in the Go to Time dialog is not a time
			TimeEntryError::NotATime => t("Type a time like 1:23:45, 23:45 or 45."),
			// TRANSLATORS: Announced when the time typed in the Go to Time dialog is past the end of the recording, or before its start
			TimeEntryError::OutOfRange => t("Time out of range."),
		})
	})
}
