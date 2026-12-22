use std::{fs::File, io::ErrorKind, num::NonZero, path::Path, sync::Arc, time::Duration};

use anyhow::{Context, Result, bail};
use fdk_aac_rs::decoder::{DecodeFlags, Decoder};
use rodio::{ChannelCount, SampleRate, Source, source::SeekError};
use symphonia::{
	core::{
		codecs::CODEC_TYPE_AAC,
		errors::Error,
		formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
		io::{MediaSourceStream, MediaSourceStreamOptions},
		units::TimeBase,
	},
	default::formats::IsoMp4Reader,
};

const ESCAPED_OBJECT_TYPE: u8 = 31;
const USAC_OBJECT_TYPE: u8 = 42;
/// Two channels of the longest USAC frame.
const MAX_FRAME_SAMPLES: usize = 2 * 4096;
/// Most frames build on the ones before, so a seek starts this much early to meet one that stands alone. Audible has one every second.
const PREROLL: Duration = Duration::from_secs(2);

/// Plays MP4 files holding xHE-AAC (also called USAC), which Audible uses for its newer books and Symphonia can't decode.
pub struct XheAacSource {
	format: Box<dyn FormatReader>,
	decoder: Decoder,
	config: Box<[u8]>,
	track_id: u32,
	time_base: TimeBase,
	total_duration: Option<Duration>,
	channels: ChannelCount,
	sample_rate: SampleRate,
	pcm: Vec<i16>,
	pcm_len: usize,
	next_sample: usize,
	/// Set until a frame that needs no earlier one arrives.
	awaiting_independent_frame: bool,
	/// Audio before this is decoded but not played.
	play_from: Duration,
}

impl XheAacSource {
	pub fn open(path: &Path) -> Result<Self> {
		let file = File::open(path).with_context(|| format!("failed to open '{}'", path.display()))?;
		let stream = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());
		let format = IsoMp4Reader::try_new(stream, &FormatOptions::default()).context("not an MP4 file")?;
		let track = format
			.tracks()
			.iter()
			.find(|track| {
				track.codec_params.codec == CODEC_TYPE_AAC
					&& track.codec_params.extra_data.as_deref().is_some_and(is_usac)
			})
			.context("no xHE-AAC track")?;
		let params = &track.codec_params;
		let config = params.extra_data.clone().context("no xHE-AAC configuration")?;
		let time_base = params.time_base.context("no time base")?;
		let total_duration = params.n_frames.map(|frames| time_base.calc_time(frames).into());
		let mut source = Self {
			decoder: Decoder::with_config(&config)?,
			config,
			track_id: track.id,
			time_base,
			total_duration,
			format: Box::new(format),
			channels: NonZero::<u16>::MIN,
			sample_rate: NonZero::<u32>::MIN,
			pcm: vec![0; MAX_FRAME_SAMPLES],
			pcm_len: 0,
			next_sample: 0,
			awaiting_independent_frame: true,
			play_from: Duration::ZERO,
		};
		// The channels and sample rate are only certain once a frame is decoded.
		if !source.decode_next()? {
			bail!("no xHE-AAC audio could be decoded");
		}
		Ok(source)
	}

	/// Decodes up to the next frame with something to play. `false` is the end of the file.
	fn decode_next(&mut self) -> Result<bool> {
		loop {
			let packet = match self.format.next_packet() {
				Ok(packet) => packet,
				Err(Error::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => return Ok(false),
				Err(err) => return Err(err.into()),
			};
			if packet.track_id() != self.track_id {
				continue;
			}
			// A USAC frame opens with the bit that says whether it stands alone.
			if self.awaiting_independent_frame && packet.data.first().is_none_or(|byte| byte & 0x80 == 0) {
				continue;
			}
			self.awaiting_independent_frame = false;
			// A damaged frame is skipped, as rodio does for the other formats.
			if self.decoder.fill(&packet.data).is_err() {
				continue;
			}
			let Ok(frame) = self.decoder.decode_frame(&mut self.pcm, DecodeFlags::empty()) else { continue };
			let len = frame.samples().len();
			let info = self.decoder.stream_info();
			let (Some(channels), Some(sample_rate)) = (
				u16::try_from(info.num_channels()).ok().and_then(NonZero::new),
				u32::try_from(info.sample_rate()).ok().and_then(NonZero::new),
			) else {
				continue;
			};
			let start = Duration::from(self.time_base.calc_time(packet.ts()));
			let early_frames =
				self.play_from.saturating_sub(start).as_micros() * u128::from(sample_rate.get()) / 1_000_000;
			let skip = usize::try_from(early_frames).unwrap_or(usize::MAX).saturating_mul(usize::from(channels.get()));
			if skip >= len {
				continue;
			}
			self.channels = channels;
			self.sample_rate = sample_rate;
			self.pcm_len = len;
			self.next_sample = skip;
			return Ok(true);
		}
	}

	fn seek(&mut self, position: Duration) -> Result<()> {
		let time = position.saturating_sub(PREROLL).into();
		self.format.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track_id) })?;
		self.decoder = Decoder::with_config(&self.config)?;
		self.awaiting_independent_frame = true;
		self.play_from = position;
		self.pcm_len = 0;
		self.next_sample = 0;
		self.decode_next()?;
		Ok(())
	}
}

impl Iterator for XheAacSource {
	type Item = f32;

	fn next(&mut self) -> Option<f32> {
		if self.next_sample >= self.pcm_len {
			match self.decode_next() {
				Ok(true) => {}
				Ok(false) => return None,
				Err(err) => {
					tracing::warn!(error = %format!("{err:#}"), "xHE-AAC playback stopped early");
					return None;
				}
			}
		}
		let sample = self.pcm[self.next_sample];
		self.next_sample += 1;
		Some(f32::from(sample) / 32768.0)
	}
}

impl Source for XheAacSource {
	fn current_span_len(&self) -> Option<usize> {
		Some(self.pcm_len)
	}

	fn channels(&self) -> ChannelCount {
		self.channels
	}

	fn sample_rate(&self) -> SampleRate {
		self.sample_rate
	}

	fn total_duration(&self) -> Option<Duration> {
		self.total_duration
	}

	fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
		self.seek(position).map_err(|err| SeekError::Other(Arc::from(err.into_boxed_dyn_error())))
	}
}

/// Reads the audio object type that opens an AAC config: five bits, or six more after an escape.
fn is_usac(config: &[u8]) -> bool {
	matches!(config, [first, second, ..]
		if first >> 3 == ESCAPED_OBJECT_TYPE && 32 + ((first & 0b111) << 3 | second >> 5) == USAC_OBJECT_TYPE)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tells_xhe_aac_from_other_aac() {
		assert!(is_usac(&[0xf9, 0x48, 0x44, 0x22]));
		// AAC-LC, HE-AAC, the escaped ALS type, and nothing at all.
		for config in [&[0x12, 0x10][..], &[0x2b, 0x92, 0x08, 0x00], &[0xf8, 0x80], &[]] {
			assert!(!is_usac(config), "{config:x?}");
		}
	}
}
