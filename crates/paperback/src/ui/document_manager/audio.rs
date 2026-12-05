#[cfg(any(target_os = "windows", target_os = "macos"))]
use std::rc::Rc;

#[cfg(any(target_os = "windows", target_os = "macos"))]
use paperback_core::config::ConfigManager;
#[cfg(target_os = "windows")]
use paperback_core::document::DocLen;
use paperback_core::document::DocPos;
#[cfg(target_os = "windows")]
use wxdragon::prelude::*;

use super::{DocumentManager, DocumentTab};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use crate::audio_player;
use crate::ui::{
	bookmark_sounds::{BookmarkSoundMode, MoveUnit, SoundRule, Unit, remembered_unit, sound_for_move},
	navigation::doc_caret,
};
#[cfg(target_os = "windows")]
use crate::{
	text_window::CtrlPos,
	ui::{bookmark_sounds::sound_for_external_move, reader_units::visual_line_at},
};
#[cfg(target_os = "windows")]
use crate::{ui::reader_units, windows_audio};

/// The word, visual line or paragraph at the caret.
#[cfg(target_os = "windows")]
fn unit_at_caret(tab: &DocumentTab, unit: MoveUnit) -> Option<Unit> {
	let caret = tab.text_ctrl.get_insertion_point();
	let (start, end) = match unit {
		MoveUnit::Character => return None,
		MoveUnit::Word => (caret, reader_units::word_end(tab.text_ctrl, caret)),
		MoveUnit::Line => visual_line_at(tab.text_ctrl, caret)?,
		MoveUnit::Paragraph => {
			let (start, end) = tab.session.line_bounds_at(tab.window.to_doc(caret))?;
			// Up to the next paragraph's start.
			let end = if end < tab.session.document_len().as_pos() { end + DocLen::from_raw(1) } else { end };
			return Some(Unit { start, end });
		}
	};
	Some(Unit { start: tab.window.to_doc(start), end: tab.window.to_doc(end) })
}

/// Playback moving on further than this between two ticks counts as a jump.
const MAX_PLAYED_PER_TICK_MS: u64 = 1500;

/// Only Windows measures the unit a key moves by.
#[cfg(not(target_os = "windows"))]
const fn unit_at_caret(_tab: &DocumentTab, _unit: MoveUnit) -> Option<Unit> {
	None
}

impl DocumentManager {
	pub fn stop_all_audio(&mut self) {
		self.stop_read_aloud();
		for tab in &mut self.tabs {
			if let Some(player) = tab.audio_player.as_mut() {
				player.stop();
			}
		}
	}

	#[cfg(any(target_os = "windows", target_os = "macos"))]
	/// Moves everything playing, recorded or spoken, onto the system's current default output after the system switched it, such as to or from Bluetooth headphones. Each stream stays on the output it was opened on, and goes silent if that goes away.
	pub fn follow_default_audio_device(&mut self, config: &ConfigManager) {
		let device = match audio_player::reopen_shared_device() {
			Ok(device) => device,
			Err(error) => {
				tracing::warn!(%error, "audio: couldn't open the new default output device");
				return;
			}
		};
		for tab in &mut self.tabs {
			if let Some(player) = tab.audio_player.as_mut() {
				player.move_to_device(Rc::clone(&device));
			}
		}
		let Some(speaker) = self.speaker.as_mut() else { return };
		let reading_tab =
			self.speaker_tab.as_ref().and_then(|path| self.tabs.iter().find(|tab| &tab.file_path == path));
		let book = reading_tab.map(|tab| (&tab.session, config, tab.file_path.to_string_lossy().into_owned()));
		let moved = speaker
			.move_to_device(device, book.as_ref().map(|(session, config, path)| (*session, *config, path.as_str())));
		if let Err(error) = moved {
			tracing::warn!(%error, "read aloud: couldn't move to the new default output device");
		}
	}

	/// Moves what is playing to the new output once the system has switched it. An Options dialog open holds the config for as long as it is, and locking it from here would freeze the window, so the move waits until the config is free.
	#[cfg(any(target_os = "windows", target_os = "macos"))]
	fn follow_output_change(&mut self) {
		if !audio_player::take_output_change() {
			return;
		}
		let config = Rc::clone(&self.config);
		let Ok(config) = config.try_lock() else {
			audio_player::note_output_change();
			return;
		};
		self.follow_default_audio_device(&config);
	}

	/// Remembers the caret's position without a sound, keeping the remembered unit while the caret is on it, and forgets the clip synced audio last followed.
	pub(crate) fn forget_bookmark_sound_position(&self) {
		self.last_followed_clip.set(None);
		let Some(tab) = self.active_tab() else {
			return;
		};
		let caret = doc_caret(tab);
		self.last_sound_unit.set(Some(remembered_unit(self.last_sound_unit.get(), None, caret)));
		self.last_sound_position.set(Some(caret));
	}

	/// Sounds a bookmark after a key moved the caret by `unit`. Other keys, and a key that left the caret where it was, only note the caret's position.
	pub(crate) fn sound_key_move(&self, unit: Option<MoveUnit>) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		let caret = doc_caret(tab);
		let Some(unit) = unit.filter(|_| self.last_sound_position.get() != Some(caret)) else {
			self.forget_bookmark_sound_position();
			return;
		};
		// A line or paragraph move sounds only by its unit.
		let before = match unit {
			MoveUnit::Character | MoveUnit::Word => self.last_sound_position.get().unwrap_or(caret),
			MoveUnit::Line | MoveUnit::Paragraph => caret,
		};
		self.sound_move(sound_for_move, before, caret, |tab| unit_at_caret(tab, unit));
	}

	pub(crate) fn check_bookmark_sounds(&self) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		let caret = doc_caret(tab);
		self.sound_move(sound_for_move, self.last_sound_position.get().unwrap_or(caret), caret, |_| None);
	}

	/// Sounds a caret move another process, such as a screen reader, made in the reader control whose window handle is `hwnd`, by the visual line `after` is on. A move in a control other than the active tab's stays silent.
	#[cfg(target_os = "windows")]
	pub(crate) fn sound_external_move(&self, hwnd: usize, before: CtrlPos, after: CtrlPos) {
		let Some(tab) = self.active_tab().filter(|tab| tab.text_ctrl.widget().get_handle().addr() == hwnd) else {
			return;
		};
		self.sound_move(sound_for_external_move, tab.window.to_doc(before), tab.window.to_doc(after), |tab| {
			let (start, end) = visual_line_at(tab.text_ctrl, after)?;
			Some(Unit { start: tab.window.to_doc(start), end: tab.window.to_doc(end) })
		});
	}

	/// Sounds the caret's move from `before` to `after` by the setting and `rule`. Under the unit setting, `unit_of` measures the unit moved to; without a unit, the move sounds the bookmarks it entered.
	pub(super) fn sound_move(
		&self,
		rule: SoundRule,
		before: DocPos,
		after: DocPos,
		unit_of: impl FnOnce(&DocumentTab) -> Option<Unit>,
	) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		// Only measured when the setting uses it, since measuring asks the reading control.
		let measure =
			self.config.try_lock().is_ok_and(|config| BookmarkSoundMode::load(&config) == BookmarkSoundMode::InUnit);
		self.sound_moves(rule, before, [(after, if measure { unit_of(tab) } else { None })]);
	}

	/// Sounds a run of caret moves starting from `before` by `rule`, each to a position and the unit it moved to, reading the setting and the bookmarks once for all of them, as read aloud and synced audio pass several words or clips a tick.
	pub(super) fn sound_moves(
		&self,
		rule: SoundRule,
		mut before: DocPos,
		moves: impl IntoIterator<Item = (DocPos, Option<Unit>)>,
	) {
		let Some(tab) = self.active_tab() else {
			return;
		};
		let loaded = self.config.try_lock().ok().map(|config| {
			let mode = BookmarkSoundMode::load(&config);
			let bookmarks = if mode == BookmarkSoundMode::Never {
				Vec::new()
			} else {
				config.get_bookmarks(&tab.file_path.to_string_lossy())
			};
			(mode, bookmarks)
		});
		for (after, unit) in moves {
			self.last_sound_position.set(Some(after));
			let previous = self.last_sound_unit.get();
			match &loaded {
				None => self.last_sound_unit.set(Some(remembered_unit(previous, None, after))),
				Some((BookmarkSoundMode::Never, _)) => self.last_sound_unit.set(None),
				Some((mode, bookmarks)) => {
					let unit = unit.filter(|_| *mode == BookmarkSoundMode::InUnit);
					let (sound, remembered) = rule(bookmarks, previous, before, after, unit);
					self.last_sound_unit.set(Some(remembered));
					if let Some(sound) = sound {
						sound.play();
					}
				}
			}
			before = after;
		}
	}

	pub fn pump_audio(&mut self) {
		#[cfg(target_os = "windows")]
		windows_audio::publish_playback_state(self.frame.get_handle(), self.media_playback_state());
		#[cfg(any(target_os = "windows", target_os = "macos"))]
		self.follow_output_change();
		// `try_lock` because a dialog opened with the config locked pumps messages, and a blocking lock on this tick would then deadlock the UI thread.
		let sync_enabled = self.config.try_lock().ok().map(|config| config.get_app_bool("sync_caret_to_audio", true));
		let last_followed = self.last_followed_clip.get();
		let Some(tab) = self.active_tab_mut() else {
			return;
		};
		let Some(player) = tab.audio_player.as_mut() else {
			return;
		};
		// rodio has no "finished" callback, so this tick also advances to the next file, whether or not sync is on or the lock was free.
		player.pump();
		if sync_enabled != Some(true) || !player.is_playing() {
			return;
		}
		let Some(elapsed) = player.elapsed_ms() else {
			tracing::warn!("sync caret to audio: playing but no elapsed position available");
			return;
		};
		let Some(cursor) = player.timeline().cursor_at_elapsed(elapsed) else {
			tracing::warn!(elapsed, "sync caret to audio: no clip covers the current elapsed time");
			return;
		};
		let timeline = player.timeline();
		let clip_unit = |index| timeline.clip(index).map(|clip| Unit { start: clip.start, end: clip.end });
		let Some(clip) = clip_unit(cursor.clip) else {
			tracing::warn!(clip_index = cursor.clip, "sync caret to audio: cursor names a clip that doesn't exist");
			return;
		};
		// The clips played through since the last tick, before the one playing.
		let passed: Vec<Unit> = last_followed
			.filter(|&(index, at)| index < cursor.clip && at <= elapsed && elapsed - at <= MAX_PLAYED_PER_TICK_MS)
			.map(|(index, _)| (index + 1..cursor.clip).filter_map(clip_unit).collect())
			.unwrap_or_default();
		let position = clip.start;
		// TODO(windowing): sets the caret directly rather than through a window-aware jump, so a target outside the loaded window is clamped instead of reloading.
		let current = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
		let moved = position != current;
		if moved {
			let local = tab.window.to_local(position);
			tab.text_ctrl.set_insertion_point(local);
			tab.text_ctrl.show_position(local);
		}
		self.last_followed_clip.set(Some((cursor.clip, elapsed)));
		self.sound_moves(
			sound_for_move,
			current,
			passed.into_iter().chain(moved.then_some(clip)).map(|unit| (unit.start, Some(unit))),
		);
	}

	pub fn pause_inactive_audio(&mut self) {
		let active = self.active_tab_index();
		if self.speaker_tab.is_some() && active.map(|index| &self.tabs[index].file_path) != self.speaker_tab.as_ref() {
			self.stop_read_aloud();
		}
		for (index, tab) in self.tabs.iter_mut().enumerate() {
			if Some(index) != active
				&& let Some(player) = tab.audio_player.as_mut()
				&& player.is_playing()
			{
				player.pause();
			}
		}
	}

	pub fn reset_sound_line(&self) {
		self.last_sound_position.set(None);
		self.last_sound_unit.set(None);
		self.last_followed_clip.set(None);
		self.last_audio_seek_position.set(None);
	}
}
