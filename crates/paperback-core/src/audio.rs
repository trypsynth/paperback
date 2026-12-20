//! Each coordinate is authoritative for its own axis: playback always resolves from `time_ms`, text navigation always from `position`.

pub mod clock;

use crate::document::DocPos;

/// Paths are final, not relative: the timeline is rebuilt on every open, so nothing needs to stay portable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioLocation {
	File(String),
	ZipEntry { archive: String, entry: String, password: Option<String> },
}

/// Interned because players seek on an open decoder while consecutive clips share a source, and open a new one when it changes.
#[derive(Debug, Clone)]
pub struct AudioSource {
	pub location: AudioLocation,
	pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioClip {
	pub source: usize,
	pub clip_begin_ms: u64,
	pub clip_end_ms: u64,
	pub start: DocPos,
	pub end: DocPos,
}

impl AudioClip {
	#[must_use]
	pub const fn duration_ms(&self) -> u64 {
		self.clip_end_ms.saturating_sub(self.clip_begin_ms)
	}
}

/// `time_ms` is elapsed from the document start, not an offset into one source, so it stays meaningful when several clips share a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimelinePoint {
	pub position: DocPos,
	pub time_ms: u64,
}

impl TimelinePoint {
	#[must_use]
	pub const fn new(position: DocPos, time_ms: u64) -> Self {
		Self { position, time_ms }
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackCursor {
	pub clip: usize,
	pub seek_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct AudioTimeline {
	sources: Vec<AudioSource>,
	clips: Vec<AudioClip>,
	/// Parallel to `clips`.
	elapsed_ms: Vec<u64>,
	total_duration_ms: u64,
}

impl AudioTimeline {
	/// Clips anchor the text they narrate, so an edit to the text moves them as it moves everything else.
	pub(crate) fn shift_positions(&mut self, shift: impl Fn(DocPos) -> DocPos) {
		for clip in &mut self.clips {
			clip.start = shift(clip.start);
			clip.end = shift(clip.end);
		}
	}

	#[must_use]
	pub fn sources(&self) -> &[AudioSource] {
		&self.sources
	}

	#[must_use]
	pub fn source(&self, index: usize) -> Option<&AudioSource> {
		self.sources.get(index)
	}

	#[must_use]
	pub fn clips(&self) -> &[AudioClip] {
		&self.clips
	}

	#[must_use]
	pub fn clip(&self, index: usize) -> Option<&AudioClip> {
		self.clips.get(index)
	}

	#[must_use]
	pub const fn total_duration_ms(&self) -> u64 {
		self.total_duration_ms
	}

	#[must_use]
	pub const fn is_empty(&self) -> bool {
		self.clips.is_empty()
	}

	#[must_use]
	pub fn clip_start_ms(&self, index: usize) -> Option<u64> {
		self.elapsed_ms.get(index).copied()
	}

	#[must_use]
	pub fn cursor_at_elapsed(&self, elapsed_ms: u64) -> Option<PlaybackCursor> {
		if self.clips.is_empty() {
			return None;
		}
		let index = self.elapsed_ms.partition_point(|start| *start <= elapsed_ms).saturating_sub(1);
		let clip = &self.clips[index];
		let into_clip = (elapsed_ms - self.elapsed_ms[index]).min(clip.duration_ms());
		Some(PlaybackCursor { clip: index, seek_ms: clip.clip_begin_ms + into_clip })
	}

	#[must_use]
	pub fn resolve(&self, point: TimelinePoint) -> Option<PlaybackCursor> {
		self.cursor_at_elapsed(point.time_ms)
	}

	/// Where several clips share a text anchor, this is the first of them.
	#[must_use]
	pub fn clip_index_at_position(&self, position: DocPos) -> Option<usize> {
		let searched = self.clips.partition_point(|clip| clip.start <= position);
		let mut found: Option<usize> = None;
		// Keep walking back through the matched start's group to reach its earliest clip.
		for index in (0..searched).rev() {
			let clip = &self.clips[index];
			if found.is_some_and(|best| self.clips[best].start != clip.start) {
				break;
			}
			if position < clip.end {
				found = Some(index);
			}
		}
		found
	}

	#[must_use]
	pub fn point_for_position(&self, position: DocPos) -> Option<TimelinePoint> {
		let index = self.clip_index_at_position(position)?;
		Some(TimelinePoint::new(self.clips[index].start, self.elapsed_ms[index]))
	}

	#[must_use]
	pub fn elapsed_for_source_position(&self, source: usize, raw_ms: u64) -> Option<u64> {
		let mut nearest_preceding: Option<u64> = None;
		for (index, clip) in self.clips.iter().enumerate() {
			if clip.source != source || clip.clip_begin_ms > raw_ms {
				continue;
			}
			if raw_ms < clip.clip_end_ms {
				return Some(self.elapsed_ms[index] + (raw_ms - clip.clip_begin_ms));
			}
			let end_elapsed = self.elapsed_ms[index] + clip.duration_ms();
			nearest_preceding = Some(nearest_preceding.map_or(end_elapsed, |best| best.max(end_elapsed)));
		}
		nearest_preceding
	}

	/// An unprobed file gets a placeholder length far longer than any recording, so progress as a fraction of the whole is meaningless unless this holds.
	#[must_use]
	pub fn durations_are_known(&self) -> bool {
		!self.sources.is_empty() && self.sources.iter().all(|source| source.duration_ms.is_some())
	}

	/// Prefer this to a character percentage for audio, whose text spine may be only a few chapter headings.
	#[must_use]
	pub fn progress(&self, point: TimelinePoint) -> f64 {
		if self.total_duration_ms == 0 {
			return 0.0;
		}
		(point.time_ms.min(self.total_duration_ms) as f64) / (self.total_duration_ms as f64)
	}

	#[must_use]
	pub fn next_source_after(&self, current: usize) -> Option<usize> {
		let last_end_ms = self
			.clips
			.iter()
			.enumerate()
			.filter(|(_, clip)| clip.source == current)
			.filter_map(|(index, clip)| Some(self.clip_start_ms(index)? + clip.duration_ms()))
			.max()?;
		self.clips
			.iter()
			.enumerate()
			.filter(|(index, clip)| {
				clip.source != current && self.clip_start_ms(*index).is_some_and(|start| start >= last_end_ms)
			})
			.min_by_key(|(index, _)| self.clip_start_ms(*index).unwrap_or(u64::MAX))
			.map(|(_, clip)| clip.source)
	}

	#[must_use]
	pub fn previous_source_before(&self, current: usize) -> Option<usize> {
		let first_start_ms = self
			.clips
			.iter()
			.enumerate()
			.filter(|(_, clip)| clip.source == current)
			.filter_map(|(index, _)| self.clip_start_ms(index))
			.min()?;
		self.clips
			.iter()
			.enumerate()
			.filter(|(index, clip)| {
				clip.source != current && self.clip_start_ms(*index).is_some_and(|start| start < first_start_ms)
			})
			.max_by_key(|(index, _)| self.clip_start_ms(*index).unwrap_or(0))
			.map(|(_, clip)| clip.source)
	}
}

#[derive(Debug, Clone, Default)]
pub struct AudioTimelineBuilder {
	sources: Vec<AudioSource>,
	clips: Vec<AudioClip>,
}

impl AudioTimelineBuilder {
	#[must_use]
	pub const fn new() -> Self {
		Self { sources: Vec::new(), clips: Vec::new() }
	}

	pub fn add_source(&mut self, location: AudioLocation, duration_ms: Option<u64>) -> usize {
		self.sources.push(AudioSource { location, duration_ms });
		self.sources.len() - 1
	}

	pub fn add_clip(&mut self, source: usize, clip_begin_ms: u64, clip_end_ms: u64, start: DocPos, end: DocPos) {
		self.clips.push(AudioClip { source, clip_begin_ms, clip_end_ms, start, end });
	}

	/// Bad clips are dropped, not rejected: authored SMIL is routinely ragged and one bad `<par>` should not cost the reader the whole book.
	#[must_use]
	pub fn build(self) -> AudioTimeline {
		let source_count = self.sources.len();
		let mut clips: Vec<AudioClip> = self
			.clips
			.into_iter()
			.filter(|clip| clip.source < source_count && clip.clip_end_ms > clip.clip_begin_ms)
			.collect();
		clips.sort_by_key(|clip| (clip.start, clip.clip_begin_ms));
		let mut elapsed_ms = Vec::with_capacity(clips.len());
		let mut total_duration_ms = 0;
		for clip in &clips {
			elapsed_ms.push(total_duration_ms);
			total_duration_ms += clip.duration_ms();
		}
		AudioTimeline { sources: self.sources, clips, elapsed_ms, total_duration_ms }
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The DAISY shape: one source, a clip per sentence.
	fn narrated_timeline() -> AudioTimeline {
		let mut builder = AudioTimelineBuilder::new();
		let source = builder.add_source(AudioLocation::File("chapter1.mp3".to_string()), Some(9000));
		builder.add_clip(source, 0, 2000, 0.into(), 40.into());
		builder.add_clip(source, 2000, 5000, 40.into(), 95.into());
		builder.add_clip(source, 5000, 9000, 95.into(), 160.into());
		builder.build()
	}

	/// The audiobook shape: one chapter heading narrated by two files sharing its anchor.
	fn audiobook_timeline() -> AudioTimeline {
		let mut builder = AudioTimelineBuilder::new();
		let part1 = builder.add_source(AudioLocation::File("part1.mp3".to_string()), Some(600_000));
		let part2 = builder.add_source(AudioLocation::File("part2.mp3".to_string()), Some(300_000));
		builder.add_clip(part1, 0, 600_000, 12.into(), 30.into());
		builder.add_clip(part2, 0, 300_000, 12.into(), 30.into());
		builder.build()
	}

	#[test]
	fn build_sorts_clips_and_accumulates_elapsed_time() {
		let mut builder = AudioTimelineBuilder::new();
		let source = builder.add_source(AudioLocation::File("a.mp3".to_string()), None);
		builder.add_clip(source, 2000, 5000, 40.into(), 95.into());
		builder.add_clip(source, 0, 2000, 0.into(), 40.into());
		let timeline = builder.build();
		assert_eq!(timeline.clips().iter().map(|c| c.start).collect::<Vec<_>>(), vec![0, 40]);
		assert_eq!(timeline.clip_start_ms(0), Some(0));
		assert_eq!(timeline.clip_start_ms(1), Some(2000));
		assert_eq!(timeline.total_duration_ms(), 5000);
	}

	#[test]
	fn build_drops_degenerate_and_dangling_clips() {
		let mut builder = AudioTimelineBuilder::new();
		let source = builder.add_source(AudioLocation::File("a.mp3".to_string()), None);
		builder.add_clip(source, 0, 1000, 0.into(), 10.into());
		builder.add_clip(source, 500, 500, 10.into(), 20.into());
		builder.add_clip(source + 1, 0, 1000, 20.into(), 30.into());
		let timeline = builder.build();
		assert_eq!(timeline.clips().len(), 1);
		assert_eq!(timeline.total_duration_ms(), 1000);
	}

	#[test]
	fn cursor_at_elapsed_seeks_within_the_containing_clip() {
		let timeline = narrated_timeline();
		let cursor = timeline.cursor_at_elapsed(3500).unwrap();
		assert_eq!(cursor, PlaybackCursor { clip: 1, seek_ms: 3500 });
	}

	#[test]
	fn cursor_at_elapsed_offsets_from_the_clip_begin_not_the_file_start() {
		let timeline = audiobook_timeline();
		let cursor = timeline.cursor_at_elapsed(700_000).unwrap();
		assert_eq!(cursor, PlaybackCursor { clip: 1, seek_ms: 100_000 });
	}

	#[test]
	fn cursor_at_elapsed_clamps_past_the_end() {
		let timeline = narrated_timeline();
		let cursor = timeline.cursor_at_elapsed(u64::MAX).unwrap();
		assert_eq!(cursor, PlaybackCursor { clip: 2, seek_ms: 9000 });
	}

	#[test]
	fn cursor_at_elapsed_is_none_when_there_is_no_audio() {
		assert!(AudioTimeline::default().cursor_at_elapsed(0).is_none());
	}

	#[test]
	fn clip_index_at_position_is_start_inclusive_end_exclusive() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.clip_index_at_position(40.into()), Some(1));
		assert_eq!(timeline.clip_index_at_position(94.into()), Some(1));
		assert_eq!(timeline.clip_index_at_position(95.into()), Some(2));
		assert_eq!(timeline.clip_index_at_position(160.into()), None);
	}

	#[test]
	fn clip_index_at_position_returns_the_first_clip_sharing_an_anchor() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.clip_index_at_position(20.into()), Some(0));
	}

	#[test]
	fn clip_index_at_position_is_none_in_a_gap() {
		let mut builder = AudioTimelineBuilder::new();
		let source = builder.add_source(AudioLocation::File("a.mp3".to_string()), None);
		builder.add_clip(source, 0, 1000, 0.into(), 10.into());
		builder.add_clip(source, 1000, 2000, 50.into(), 60.into());
		let timeline = builder.build();
		assert!(timeline.clip_index_at_position(30.into()).is_none());
	}

	#[test]
	fn point_for_position_anchors_to_the_start_of_its_clip() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.point_for_position(60.into()), Some(TimelinePoint::new(40.into(), 2000)));
	}

	#[test]
	fn a_point_round_trips_from_text_to_audio_and_back() {
		let timeline = narrated_timeline();
		let point = timeline.point_for_position(100.into()).unwrap();
		let cursor = timeline.resolve(point).unwrap();
		assert_eq!(timeline.clip(cursor.clip).unwrap().start, point.position);
	}

	#[test]
	fn elapsed_for_source_position_maps_raw_file_position_back_to_document_time() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.elapsed_for_source_position(0, 0), Some(0));
		assert_eq!(timeline.elapsed_for_source_position(0, 3500), Some(3500));
		assert_eq!(timeline.elapsed_for_source_position(0, 7000), Some(7000));
	}

	#[test]
	fn elapsed_for_source_position_falls_back_to_nearest_preceding_clip_in_a_gap() {
		let mut builder = AudioTimelineBuilder::new();
		let source = builder.add_source(AudioLocation::File("a.mp3".to_string()), None);
		builder.add_clip(source, 0, 1000, 0.into(), 10.into());
		builder.add_clip(source, 2000, 3000, 10.into(), 20.into());
		let timeline = builder.build();
		assert_eq!(timeline.elapsed_for_source_position(0, 1500), Some(1000));
	}

	#[test]
	fn elapsed_for_source_position_is_none_for_an_unknown_source() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.elapsed_for_source_position(9, 0), None);
	}

	#[test]
	fn elapsed_for_source_position_distinguishes_sources_sharing_a_text_anchor() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.elapsed_for_source_position(1, 50_000), Some(650_000));
	}

	#[test]
	fn next_source_after_finds_the_source_that_continues_the_narration() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.next_source_after(0), Some(1));
	}

	#[test]
	fn next_source_after_is_none_for_the_last_source() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.next_source_after(1), None);
	}

	#[test]
	fn next_source_after_is_none_for_an_unknown_source() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.next_source_after(9), None);
	}

	#[test]
	fn previous_source_before_finds_the_source_the_narration_came_from() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.previous_source_before(1), Some(0));
	}

	#[test]
	fn previous_source_before_is_none_for_the_first_source() {
		let timeline = audiobook_timeline();
		assert_eq!(timeline.previous_source_before(0), None);
	}

	#[test]
	fn previous_source_before_is_none_for_an_unknown_source() {
		let timeline = narrated_timeline();
		assert_eq!(timeline.previous_source_before(9), None);
	}

	#[test]
	fn progress_measures_time_not_text() {
		let timeline = audiobook_timeline();
		assert!((timeline.progress(TimelinePoint::new(12.into(), 450_000)) - 0.5).abs() < f64::EPSILON);
		assert!((timeline.progress(TimelinePoint::new(12.into(), u64::MAX)) - 1.0).abs() < f64::EPSILON);
		assert!((AudioTimeline::default().progress(TimelinePoint::default())).abs() < f64::EPSILON);
	}
}
