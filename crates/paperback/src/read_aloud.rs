//! Read aloud on the desktop: the speech engine, and core's read-aloud audio played on the output device audio books use.
use std::time::Duration;

use rodio::buffer::SamplesBuffer;

#[cfg(target_os = "macos")]
pub mod avspeech;
#[cfg(windows)]
pub mod onecore;
#[cfg(windows)]
pub mod sapi4;
#[cfg(windows)]
pub mod sapi5;
#[cfg(windows)]
mod tts32;
#[cfg(windows)]
mod wav;

use std::{num::NonZero, rc::Rc, sync::Arc, thread};

use anyhow::Result;
use paperback_core::{
	config::ConfigManager,
	document::DocPos,
	session::DocumentSession,
	speech::{
		AudioChunk, AudioFeed, FeedSample, ReadAloud, ReadAloudSettings, SpeechEngine, SpeechRequest, Synthesis, Voice,
		WholeSynthesis, WordBoundary, choose_voice,
	},
};
use rodio::{ChannelCount, MixerDeviceSink, Player, SampleRate, Source};
use rubato::{Fft, FixedSync, Resampler, audioadapter_buffers::direct};

use crate::audio_player;

/// One step of the rate keys, as a percentage of the engine's range.
pub const RATE_STEP: i32 = 5;
const DEFAULT_PERCENT: i32 = 50;
const MAX_PAUSE_MS: i32 = 1000;
const VOLUME_STEP: f32 = 0.1;
const MAX_VOLUME: f32 = 2.0;

/// What happened in reading since the last tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Followed {
	/// The words that started since the last tick, in order, as their start and end, for the caret to move to the last. A paragraph the engine reports no words in comes as one word.
	Words(Vec<(DocPos, DocPos)>),
	/// The last paragraph has been read.
	End,
}

/// Reads the active document aloud through the system's speech engine.
pub struct Speaker {
	engine: Arc<dyn SpeechEngine>,
	read_aloud: ReadAloud,
	/// Dropping the last handle closes the output device.
	device: Rc<MixerDeviceSink>,
	/// A new one for each start, since clearing a player blocks the UI thread.
	player: Option<Player>,
	/// The settings dialog's sample, apart from reading so it never disturbs where reading is.
	sample: Option<Arc<Player>>,
	paused: bool,
	volume: f32,
	/// The word the caret was last moved to, so it only moves when a new one starts.
	followed: Option<DocPos>,
	/// Where the caret was left, by reading or by the user, so a move of the user's own can be told apart.
	caret: Option<DocPos>,
	/// Where the user moved the caret while reading, until reading starts there.
	moved: Option<DocPos>,
}

impl Speaker {
	/// A speaker using the engine called `engine_id`, or the system's first if there's none by that name.
	///
	/// # Errors
	///
	/// Returns why read aloud can't run here, such as no speech engine on this system yet.
	pub fn new(engine_id: &str) -> Result<Self> {
		let device = audio_player::shared_device()?;
		let engine = resampled(engine_id, &device)?;
		Ok(Self {
			read_aloud: ReadAloud::new(Arc::clone(&engine)),
			engine,
			device,
			player: None,
			sample: None,
			paused: false,
			volume: 1.0,
			followed: None,
			caret: None,
			moved: None,
		})
	}

	/// Starts reading at the word holding `caret`, which is where the caret is, with the book's voice and rate, or the app's. Returns `false` when there's nothing at or after it to read.
	pub fn start(&mut self, session: &DocumentSession, caret: DocPos, config: &ConfigManager, path: &str) -> bool {
		let started = self.start_paused_or_not(session, caret, config, path, false, false);
		self.caret = Some(caret);
		started
	}

	/// Starts reading at `position`. `move_caret` is whether the caret goes to where the first paragraph starts, as it does when skipping, or stays where it is, since reading starts at it.
	fn start_paused_or_not(
		&mut self,
		session: &DocumentSession,
		position: DocPos,
		config: &ConfigManager,
		path: &str,
		paused: bool,
		move_caret: bool,
	) -> bool {
		self.moved = None;
		let settings = self.settings(config, path);
		let Some(feed) = self.read_aloud.start(session, position, settings) else {
			self.player = None;
			return false;
		};
		self.followed = (!move_caret).then(|| feed.starts_at());
		let player = Player::connect_new(self.device.mixer());
		player.set_volume(self.volume);
		player.append(FeedSource(feed));
		if paused {
			player.pause();
		} else {
			player.play();
		}
		self.player = Some(player);
		self.paused = paused;
		true
	}

	/// Starts again at the word being read, so a changed rate or voice is heard from there. Paused reading stays paused.
	pub fn restart(&mut self, session: &DocumentSession, config: &ConfigManager, path: &str) {
		let progress = self.read_aloud.progress();
		if let Some(position) = progress.word.or(progress.paragraph) {
			self.start_paused_or_not(session, position, config, path, self.paused, false);
		}
	}

	/// Notices the caret at `caret` somewhere reading didn't leave it, and returns where to read from, which [`Self::read_from_caret`] then does. A move reading hasn't started at yet is returned again.
	pub fn caret_moved_to(&mut self, caret: DocPos) -> Option<DocPos> {
		if !self.is_reading() && self.moved.is_none() {
			return None;
		}
		if self.caret != Some(caret) {
			self.caret = Some(caret);
			self.moved = Some(caret);
		}
		self.moved
	}

	/// Reads on from where the user moved the caret to, paused or not.
	pub fn read_from_caret(
		&mut self,
		session: &DocumentSession,
		caret: DocPos,
		config: &ConfigManager,
		path: &str,
		paused: bool,
	) {
		if !self.start_paused_or_not(session, caret, config, path, paused, false) {
			self.stop();
		}
		self.caret = Some(caret);
	}

	/// Where the user moved the caret while reading, if reading hasn't started there yet.
	#[must_use]
	pub fn pending_move(&self) -> Option<DocPos> {
		self.moved
	}

	/// Records that reading moved the caret to `caret`.
	pub const fn caret_followed(&mut self, caret: DocPos) {
		self.caret = Some(caret);
	}

	/// Speaks `text` with the engine called `engine_id` and this voice, rate and pitch, replacing any sample still playing. The engine reading uses stays as it is.
	///
	/// It's synthesized on a thread of its own, so Settings never waits for it, and since macOS hands its voices' audio over on the UI thread, which waiting would hold up.
	///
	/// # Errors
	///
	/// Returns why the engine couldn't be started. Why it couldn't speak the sample is logged.
	pub fn play_sample(
		&mut self,
		engine_id: &str,
		text: &str,
		voice: Option<String>,
		rate_percent: u8,
		pitch_percent: u8,
	) -> Result<()> {
		let request = SpeechRequest { text: text.to_owned(), voice, rate_percent, pitch_percent };
		let engine =
			if engine_id == self.engine.id() { Arc::clone(&self.engine) } else { resampled(engine_id, &self.device)? };
		let player = Arc::new(Player::connect_new(self.device.mixer()));
		player.set_volume(self.volume);
		// A sample replaced or stopped before it's ready is never played.
		let pending = Arc::downgrade(&player);
		self.sample = Some(player);
		thread::spawn(move || {
			let spoken = (|| -> Result<_> {
				let mut synthesis = engine.synthesize(&request)?;
				let rate = NonZero::new(synthesis.sample_rate()).unwrap_or(NonZero::<u32>::MIN);
				let mut samples = Vec::new();
				while let Some(chunk) = synthesis.next_chunk() {
					samples.extend(chunk?.samples.iter().map(|&sample| f32::from(sample) / 32_768.0));
				}
				Ok((rate, samples))
			})();
			match spoken {
				Ok((rate, samples)) => {
					if let Some(player) = pending.upgrade() {
						player.append(SamplesBuffer::new(NonZero::<u16>::MIN, rate, samples));
					}
				}
				Err(error) => tracing::warn!(%error, "read aloud: couldn't play the sample"),
			}
		});
		Ok(())
	}

	pub fn stop_sample(&mut self) {
		self.sample = None;
	}

	#[cfg(any(target_os = "windows", target_os = "macos"))]
	/// Carries on speaking on `device` after the system's output changed, from the word being read, and still paused if it was. `book` is the open document being read, which is needed to carry on.
	///
	/// # Errors
	///
	/// Returns why the engine couldn't be set up for the new device, in which case nothing has changed.
	pub fn move_to_device(
		&mut self,
		device: Rc<MixerDeviceSink>,
		book: Option<(&DocumentSession, &ConfigManager, &str)>,
	) -> Result<()> {
		// Resampled to the device's own rate, which a different output can differ in.
		let engine = resampled(self.engine.id(), &device)?;
		let resume = if self.is_reading() {
			let progress = self.read_aloud.progress();
			progress.word.or(progress.paragraph).map(|position| (position, self.paused))
		} else {
			None
		};
		let caret = self.caret;
		self.stop();
		self.sample = None;
		self.device = device;
		self.read_aloud = ReadAloud::new(Arc::clone(&engine));
		self.engine = engine;
		if let (Some((position, paused)), Some((session, config, path))) = (resume, book) {
			self.start_paused_or_not(session, position, config, path, paused, false);
			self.caret = caret;
		}
		Ok(())
	}

	/// Moves to the paragraph before or after the one playing. Returns `false` at either end of the document.
	pub fn skip(&mut self, session: &DocumentSession, forward: bool, config: &ConfigManager, path: &str) -> bool {
		let Some(target) = self.read_aloud.neighbour(session, forward) else { return false };
		self.start_paused_or_not(session, target, config, path, false, true)
	}

	/// Whether reading has started and not stopped or reached the end, paused or not.
	#[must_use]
	pub fn is_reading(&self) -> bool {
		self.player.is_some() && !self.read_aloud.progress().finished
	}

	#[must_use]
	pub const fn is_paused(&self) -> bool {
		self.paused
	}

	pub fn pause(&mut self) {
		if let Some(player) = &self.player {
			player.pause();
			self.paused = true;
		}
	}

	pub fn resume(&mut self) {
		if let Some(player) = &self.player {
			player.play();
			self.paused = false;
		}
	}

	pub fn stop(&mut self) {
		self.read_aloud.stop();
		self.player = None;
		self.paused = false;
		self.followed = None;
		self.caret = None;
		self.moved = None;
	}

	/// Prepares the paragraphs ahead, and returns what the caret should follow: the words that have just started, or the end, once. Call it on every tick for the document being read. Nothing is followed while the user is moving the caret.
	pub fn pump(&mut self, session: &DocumentSession) -> Option<Followed> {
		self.player.as_ref()?;
		self.read_aloud.refill(session);
		for error in self.read_aloud.take_errors() {
			tracing::warn!(%error, "read aloud: a paragraph couldn't be spoken, so it was skipped");
		}
		let mut words = self.read_aloud.take_started_words();
		if self.moved.is_some() {
			return None;
		}
		if self.read_aloud.progress().finished {
			self.player = None;
			return Some(Followed::End);
		}
		// The caret follows each word, so pausing and moving it goes on from the word being read rather than from where its paragraph starts.
		let mut followed = self.followed;
		words.retain(|&(start, _)| {
			let new = followed != Some(start);
			followed = Some(start);
			new
		});
		self.followed = followed;
		(!words.is_empty()).then_some(Followed::Words(words))
	}

	/// Returns the new volume, and whether it was already at its limit.
	pub fn change_volume(&mut self, increase: bool) -> (f32, bool) {
		let before = self.volume;
		let step = if increase { VOLUME_STEP } else { -VOLUME_STEP };
		self.volume = ((self.volume + step) * 10.0).round().clamp(1.0, MAX_VOLUME * 10.0) / 10.0;
		if let Some(player) = &self.player {
			player.set_volume(self.volume);
		}
		(self.volume, (self.volume - before).abs() < f32::EPSILON)
	}

	/// Switches to the engine called `id`, stopping any reading.
	///
	/// # Errors
	///
	/// Returns why that engine couldn't be started.
	pub fn set_engine(&mut self, id: &str) -> Result<()> {
		if self.engine.id() == id {
			return Ok(());
		}
		let engine = resampled(id, &self.device)?;
		self.stop();
		self.read_aloud = ReadAloud::new(Arc::clone(&engine));
		self.engine = engine;
		Ok(())
	}

	/// The key the app's rate is kept under, one per engine, since each engine's range differs.
	#[must_use]
	pub fn rate_key(&self) -> String {
		format!("tts_rate_{}", self.engine.id())
	}

	fn settings(&self, config: &ConfigManager, path: &str) -> ReadAloudSettings {
		let book = config.get_document_speech(path);
		let engine = self.engine.id();
		let app_voice = config.get_app_string(&format!("tts_voice_{engine}"), "");
		let voices = self.engine.voices().unwrap_or_else(|error| {
			tracing::warn!(%error, "read aloud: couldn't list voices, so the engine's default speaks");
			Vec::new()
		});
		let voice =
			choose_voice(&voices, &[book.voice.as_deref(), Some(app_voice.as_str()).filter(|v| !v.is_empty())], None)
				.cloned();
		let percent = |own: Option<i32>, key: &str| {
			let value = own.unwrap_or_else(|| config.get_app_int(&format!("{key}_{engine}"), DEFAULT_PERCENT));
			u8::try_from(value.clamp(0, 100)).unwrap_or(50)
		};
		ReadAloudSettings {
			voice,
			rate_percent: percent(book.rate_percent, "tts_rate"),
			pitch_percent: percent(book.pitch_percent, "tts_pitch"),
			rules: config.get_speech_rules(),
			paragraph_pause_ms: u32::try_from(config.get_app_int("tts_paragraph_pause_ms", 0).clamp(0, MAX_PAUSE_MS))
				.unwrap_or(0),
		}
	}
}

/// The speech engines this system has, as `(id, name)`, the first being the default.
#[cfg(windows)]
#[must_use]
pub fn engines() -> &'static [(&'static str, &'static str)] {
	const ALL: &[(&str, &str)] = &[("onecore", "OneCore"), ("sapi5", "SAPI 5"), ("sapi4", "SAPI 4")];
	if sapi4::is_installed() { ALL } else { &ALL[..2] }
}

/// The speech engines this system has, as `(id, name)`, the first being the default.
#[cfg(not(windows))]
#[must_use]
pub const fn engines() -> &'static [(&'static str, &'static str)] {
	#[cfg(target_os = "macos")]
	return &[("avspeech", "macOS")];
	#[cfg(not(target_os = "macos"))]
	return &[];
}

/// Starts the id of a SAPI 5 voice's 32-bit version. The rest is SAPI's own id, which the 64-bit version has too.
const ID_PREFIX_32_BIT: &str = "32-bit:";

/// The voice in `voices` that is the 64-bit version of the 32-bit one called `id`.
#[must_use]
pub fn version_64_bit<'a>(voices: &'a [Voice], id: &str) -> Option<&'a Voice> {
	let id = id.strip_prefix(ID_PREFIX_32_BIT)?;
	voices.iter().find(|voice| voice.id.eq_ignore_ascii_case(id))
}

/// Lists the 32-bit voices afresh the next time they're asked for, rather than remembering them, so ones installed since are found.
#[cfg(windows)]
pub fn forget_voices() {
	tts32::forget_voices();
}

/// The voices of the engine called `id`, without opening an output device for it, so Settings can list them before anything speaks.
///
/// # Errors
///
/// Returns why the engine couldn't list its voices.
pub fn voices(id: &str) -> Result<Vec<Voice>> {
	engine(id)?.voices()
}

/// The engine called `id`, or the system's first if there's none by that name.
#[cfg(windows)]
#[expect(clippy::unnecessary_wraps, reason = "other systems have no engine yet, so callers handle failure")]
fn engine(id: &str) -> Result<Arc<dyn SpeechEngine>> {
	Ok(match id {
		"sapi5" => Arc::new(sapi5::Sapi5),
		"sapi4" if sapi4::is_installed() => Arc::new(sapi4::Sapi4),
		_ => Arc::new(onecore::OneCore),
	})
}

/// macOS has the one engine.
#[cfg(target_os = "macos")]
#[expect(clippy::unnecessary_wraps, reason = "other systems have no engine yet, so callers handle failure")]
fn engine(_id: &str) -> Result<Arc<dyn SpeechEngine>> {
	Ok(Arc::new(avspeech::AvSpeech))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn engine(_id: &str) -> Result<Arc<dyn SpeechEngine>> {
	anyhow::bail!("there's no speech engine for this system yet")
}

fn resampled(id: &str, device: &MixerDeviceSink) -> Result<Arc<dyn SpeechEngine>> {
	Ok(Arc::new(Resampled { engine: engine(id)?, rate: device.config().sample_rate().get() }))
}

/// rodio would bring an engine's rate, often 16 or 24 kHz, up to the device's by straight-line interpolation, which gives speech a harsh edge, so each paragraph is resampled properly here, on read aloud's worker thread, to the device's own rate.
struct Resampled {
	engine: Arc<dyn SpeechEngine>,
	rate: u32,
}

impl SpeechEngine for Resampled {
	fn id(&self) -> &str {
		self.engine.id()
	}

	fn voices(&self) -> Result<Vec<Voice>> {
		self.engine.voices()
	}

	fn synthesize(&self, request: &SpeechRequest) -> Result<Box<dyn Synthesis>> {
		let mut synthesis = self.engine.synthesize(request)?;
		let from = synthesis.sample_rate();
		if from == self.rate {
			return Ok(synthesis);
		}
		let (mut samples, mut words) = (Vec::new(), Vec::new());
		while let Some(chunk) = synthesis.next_chunk() {
			let chunk = chunk?;
			words.extend(chunk.words.iter().map(|word| WordBoundary { sample: samples.len() + word.sample, ..*word }));
			samples.extend_from_slice(&chunk.samples);
		}
		for word in &mut words {
			word.sample = rescale(word.sample, from, self.rate);
		}
		let samples = resample(&samples, from, self.rate)?;
		Ok(Box::new(WholeSynthesis::new(self.rate, AudioChunk { samples, words })))
	}
}

fn rescale(sample: usize, from: u32, to: u32) -> usize {
	let scaled = u128::try_from(sample).unwrap_or(u128::MAX) * u128::from(to) / u128::from(from.max(1));
	usize::try_from(scaled).unwrap_or(usize::MAX)
}

#[expect(clippy::cast_possible_truncation, reason = "clamped to i16's range first")]
fn resample(samples: &[i16], from: u32, to: u32) -> Result<Vec<i16>> {
	if samples.is_empty() {
		return Ok(Vec::new());
	}
	let input: Vec<f32> = samples.iter().map(|&sample| f32::from(sample) / 32_768.0).collect();
	let mut resampler = Fft::<f32>::new(usize::try_from(from)?, usize::try_from(to)?, 1024, 1, FixedSync::Input)?;
	let output = resampler.process_all(&direct::InterleavedSlice::new(&input, 1, input.len())?, input.len(), None)?;
	Ok(output
		.take_data()
		.into_iter()
		.map(|sample| (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16)
		.collect())
}

/// Core's read-aloud audio as a rodio source.
struct FeedSource(AudioFeed);

impl Iterator for FeedSource {
	type Item = rodio::Sample;

	fn next(&mut self) -> Option<Self::Item> {
		match self.0.next_sample() {
			FeedSample::Sample(sample) => Some(f32::from(sample) / 32_768.0),
			// The next paragraph is still being synthesized; ending here would end reading.
			FeedSample::Waiting => Some(0.0),
			FeedSample::Done => None,
		}
	}
}

impl Source for FeedSource {
	/// A paragraph at a time, since the rate could differ from one to the next; one sample at a time while waiting, so a paragraph that arrives is played at its own rate.
	fn current_span_len(&self) -> Option<usize> {
		Some(self.0.samples_left_in_paragraph().max(1))
	}

	fn channels(&self) -> ChannelCount {
		NonZero::<u16>::MIN
	}

	fn sample_rate(&self) -> SampleRate {
		NonZero::new(self.0.sample_rate()).unwrap_or(NonZero::<u32>::MIN)
	}

	fn total_duration(&self) -> Option<Duration> {
		None
	}
}

#[cfg(test)]
mod tests {
	use std::f32::consts::TAU;

	use super::*;

	#[test]
	#[expect(clippy::cast_possible_truncation, reason = "a test tone well inside i16's range")]
	fn speech_is_resampled_to_the_devices_rate() {
		// A tenth of a second of a 440 Hz tone at 16 kHz.
		let tone: Vec<i16> =
			(0..1600).map(|n| (f32::sin(n as f32 * 440.0 * TAU / 16_000.0) * 10_000.0) as i16).collect();
		let resampled = resample(&tone, 16_000, 48_000).unwrap();
		assert!((4790..=4810).contains(&resampled.len()), "{} samples", resampled.len());
		let peak = resampled.iter().map(|sample| sample.unsigned_abs()).max().unwrap();
		assert!((9_000..=11_000).contains(&peak), "peak {peak}");
	}

	#[test]
	fn word_positions_are_rescaled_with_the_audio() {
		assert_eq!(rescale(16_000, 16_000, 48_000), 48_000);
		assert_eq!(rescale(100, 24_000, 44_100), 183);
	}
}
