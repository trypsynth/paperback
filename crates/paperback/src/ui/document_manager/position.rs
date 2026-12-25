use paperback_core::document::DocPos;
use patois::t;
use wx_utils::format_duration_ms;

use super::{DocumentManager, DocumentTab};
use crate::ui::{
	bookmarks,
	navigation::{self, announce_for_command, move_to_offset_and_record_history, persist_navigation_history},
	status,
};

impl DocumentManager {
	pub fn image_file_name_at_caret(&self) -> Option<String> {
		let tab = self.active_tab()?;
		tab.session.image_file_name_at(tab.window.to_doc(tab.text_ctrl.get_insertion_point()))
	}

	pub fn link_at_caret(&self) -> bool {
		self.active_tab()
			.is_some_and(|tab| tab.session.is_on_link(tab.window.to_doc(tab.text_ctrl.get_insertion_point())))
	}

	/// Where the user is in the active document: the word being read while read aloud leaves the caret behind it for `VoiceOver`, else the caret. Code asking where the user is should ask this rather than the caret.
	pub fn reading_position(&self) -> Option<DocPos> {
		let tab = self.active_tab()?;
		let reading = self.caret_behind.filter(|_| self.speaker_tab.as_ref() == Some(&tab.file_path));
		Some(reading.unwrap_or_else(|| tab.reading_caret()))
	}

	pub fn update_status_bar(&self) {
		let status_text = match self.active_tab().zip(self.reading_position()) {
			Some((tab, position)) => {
				let mut info = tab.session.get_status_info(position);
				if let Some(percent) = navigation::audio_percent(tab) {
					info.percentage = percent;
				}
				status::with_activity(status::format_status_text(&info), tab.activity.as_deref())
			}
			// TRANSLATORS: Default status bar text when no document is open
			None => t("Ready"),
		};
		self.frame.set_status_text(&status::with_sleep_timer(status_text), 0);
	}

	#[cfg(any(target_os = "windows", target_os = "macos"))]
	pub fn set_activity(&mut self, index: usize, activity: Option<String>) {
		if let Some(tab) = self.tabs.get_mut(index) {
			tab.activity = activity;
			self.update_status_bar();
		}
	}

	pub fn announce_current_percent(&self, from_keyboard: bool) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		let position = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
		let percent = navigation::reading_percent(tab, position);
		let page = page_at(tab, position);
		let mut message = position_announcement(percent, page);
		if let Some(time) = navigation::audio_elapsed_ms(tab).and_then(|ms| tab.session.audio_time_announcement(ms)) {
			message = format!("{message}, {time}");
		}
		announce_for_command(self.live_region_label, from_keyboard, message);
	}

	pub fn set_temporary_bookmark(&self, from_keyboard: bool) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		let position = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
		let path_str = tab.file_path.to_string_lossy().to_string();
		let mut config = self.config.lock().unwrap();
		config.set_temporary_bookmark(&path_str, Some(position), bookmarks::audio_bookmark_time(tab));
		config.flush();
		drop(config);
		// TRANSLATORS: Announced after setting a temporary bookmark at the current position
		announce_for_command(self.live_region_label, from_keyboard, t("Temporary bookmark set."));
	}

	pub fn jump_to_temporary_bookmark(&mut self, from_keyboard: bool) {
		let path_str = {
			let Some(tab) = self.active_tab() else {
				return;
			};
			tab.file_path.to_string_lossy().to_string()
		};
		let position = {
			let config = self.config.lock().unwrap();
			config.get_temporary_bookmark(&path_str)
		};
		let Some((position, audio_ms)) = position else {
			// TRANSLATORS: Announced when jumping to a temporary bookmark but none has been set
			announce_for_command(self.live_region_label, from_keyboard, t("No temporary bookmark."));
			return;
		};
		let (message, track, update) = {
			let tab = self.active_tab_mut().unwrap();
			let position = position.min(tab.session.document_len().as_pos());
			let line_text = tab.session.get_line_text(position);
			let message = if line_text.trim().is_empty() {
				// TRANSLATORS: Fallback announcement when jumping to a temporary bookmark on a blank line
				t("Temporary bookmark.")
			} else {
				line_text
			};
			let update = move_to_offset_and_record_history(tab, position);
			let message = match audio_ms {
				Some(ms) => {
					bookmarks::seek_to_audio_bookmark(tab, ms);
					format_duration_ms(ms)
				}
				None => message,
			};
			(message, tab.track, update)
		};
		announce_for_command(self.live_region_label, from_keyboard, message);
		persist_navigation_history(&self.config, track.then_some(&update));
	}
}

fn page_at(tab: &DocumentTab, position: DocPos) -> Option<i32> {
	if tab.session.page_count() == 0 {
		return None;
	}
	// `current_page` answers 0 ahead of the first marker (RTF, DAISY, an EPUB's cover pages), which is no page to say; clamped like Go to Page, though the real fix belongs in `current_page`.
	Some(tab.session.current_page(position).max(1))
}

pub(super) fn position_announcement(percent: i32, page: Option<i32>) -> String {
	let Some(page) = page else {
		return format!("{percent}%");
	};
	// TRANSLATORS: Announced by the shortcut that reports the reading position. %s is how far through the document the reader is, e.g. "15%"; %d is the page number.
	t("%s, page %d").replacen("%d", &page.to_string(), 1).replacen("%s", &format!("{percent}%"), 1)
}
