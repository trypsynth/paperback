use std::time::{self, SystemTime};

use paperback_core::session::StatusInfo;
use patois::t;

use super::sleep_timer;

pub fn format_status_text(info: &StatusInfo) -> String {
	// TRANSLATORS: Status bar label for the current line number, e.g. "Line 5, Character 120, Progress 45%"
	let line_label = t("Line");
	// TRANSLATORS: Status bar label for the current character offset within the line
	let char_label = t("Character");
	// TRANSLATORS: Status bar label for how far through the document the reader has got, e.g. "Line 5, Character 120, Progress 45%"
	let progress_label = t("Progress");
	format!(
		"{} {}, {} {}, {} {}%",
		line_label, info.line_number, char_label, info.character_number, progress_label, info.percentage
	)
}

pub fn calculate_sleep_timer_remaining(start_ms: i64, duration_minutes: i32) -> i32 {
	let now = SystemTime::now()
		.duration_since(time::UNIX_EPOCH)
		.ok()
		.and_then(|d| i64::try_from(d.as_millis()).ok())
		.unwrap_or(0);
	let elapsed_ms = now - start_ms;
	let duration_ms = i64::from(duration_minutes) * 60 * 1000;
	let remaining_ms = duration_ms - elapsed_ms;
	if remaining_ms < 0 { 0 } else { i32::try_from(remaining_ms / 1000).unwrap_or(i32::MAX) }
}

pub fn format_sleep_timer_status(base_status: &str, remaining_seconds: i32) -> String {
	let minutes = remaining_seconds / 60;
	let seconds = remaining_seconds % 60;
	// TRANSLATORS: Status bar label prefixed before the remaining sleep timer countdown, e.g. "Sleep timer: 04:32"
	let sleep_label = t("Sleep timer");
	format!("{base_status} | {sleep_label}: {minutes:02}:{seconds:02}")
}

pub fn with_activity(status_text: String, activity: Option<&str>) -> String {
	match activity {
		Some(activity) => format!("{status_text} | {activity}"),
		None => status_text,
	}
}

pub fn with_sleep_timer(status_text: String) -> String {
	let start_ms = sleep_timer::start_ms();
	if start_ms <= 0 {
		return status_text;
	}
	let remaining = calculate_sleep_timer_remaining(start_ms, sleep_timer::duration_minutes());
	if remaining > 0 { format_sleep_timer_status(&status_text, remaining) } else { status_text }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn what_a_document_is_busy_with_follows_the_place_in_it() {
		assert_eq!(with_activity("Line 5".to_string(), Some("Converting: 40%")), "Line 5 | Converting: 40%");
		assert_eq!(with_activity("Line 5".to_string(), None), "Line 5");
	}
}
