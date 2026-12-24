use std::{fs::File, io::ErrorKind, path::Path, sync::Arc, time::Duration};

use anyhow::{Context, Result, bail};
use rodio::{ChannelCount, Sample, SampleRate, Source, source::SeekError};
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

#[cfg(target_os = "macos")]
use crate::macos_xhe_aac::FrameDecoder;
#[cfg(target_os = "windows")]
use crate::windows_xhe_aac::FrameDecoder;

const ESCAPED_OBJECT_TYPE: u64 = 31;
const USAC_OBJECT_TYPE: u64 = 42;
/// Most frames build on the ones before, so a seek starts this much early to meet one that stands alone. Audible has one every second.
const PRE_ROLL: Duration = Duration::from_secs(2);

/// Plays MP4 files holding xHE-AAC (also called USAC), which some Audible books are in and Symphonia has no decoder for.
///
/// The system decodes it, but Symphonia still reads the file: Core Audio's own reader turns down some of these books.
pub struct XheAacSource {
	reader: IsoMp4Reader,
	decoder: FrameDecoder,
	config: Config,
	track: u32,
	time_base: TimeBase,
	total_duration: Option<Duration>,
	/// The frames decoded since `decoding_from`, where the decoder was last started. That is `None` until a frame that stands alone arrives.
	decoded_frames: u64,
	decoding_from: Option<Duration>,
	/// Audio before this is decoded but not played.
	play_from: Duration,
	decoded: Vec<f32>,
	next: usize,
}

/// What a decoder has to be told before the first frame.
pub struct Config {
	/// The `AudioSpecificConfig` from the file.
	pub bytes: Box<[u8]>,
	pub channels: ChannelCount,
	pub sample_rate: SampleRate,
}

impl XheAacSource {
	pub fn open(path: &Path) -> Result<Self> {
		let file = File::open(path)?;
		let stream = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());
		let reader = IsoMp4Reader::try_new(stream, &FormatOptions::default()).context("not an MP4 file")?;
		let (track, channels) = reader
			.tracks()
			.iter()
			.filter(|track| track.codec_params.codec == CODEC_TYPE_AAC)
			.find_map(|track| Some((track, usac_channels(track.codec_params.extra_data.as_deref()?)?)))
			.context("no xHE-AAC track")?;
		let params = &track.codec_params;
		let config = Config {
			bytes: params.extra_data.clone().context("no xHE-AAC configuration")?,
			channels,
			sample_rate: params.sample_rate.and_then(SampleRate::new).context("no sample rate")?,
		};
		let time_base = params.time_base.context("no time base")?;
		let mut source = Self {
			track: track.id,
			time_base,
			total_duration: params.n_frames.map(|frames| time_base.calc_time(frames).into()),
			decoder: FrameDecoder::new(&config)?,
			config,
			reader,
			decoded_frames: 0,
			decoding_from: None,
			play_from: Duration::ZERO,
			decoded: Vec::new(),
			next: 0,
		};
		// A decoder can take the configuration and still turn down the audio.
		source.refill()?;
		if source.decoded.is_empty() {
			bail!("no xHE-AAC audio could be decoded");
		}
		Ok(source)
	}

	/// Decodes up to the next stretch with something to play. Nothing in `decoded` afterwards is the end of the file.
	fn refill(&mut self) -> Result<()> {
		loop {
			self.decoded.clear();
			self.next = 0;
			let packet = match self.reader.next_packet() {
				Ok(packet) => packet,
				Err(Error::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => return Ok(()),
				Err(err) => return Err(err.into()),
			};
			if packet.track_id() != self.track {
				continue;
			}
			// A frame opens with the bit that says whether it stands alone.
			if self.decoding_from.is_none() && packet.data.first().is_none_or(|byte| byte & 0x80 == 0) {
				continue;
			}
			let decoding_from = *self.decoding_from.get_or_insert_with(|| self.time_base.calc_time(packet.ts()).into());
			if let Err(err) = self.decoder.decode(&packet.data, &mut self.decoded) {
				// One damaged frame shouldn't end the book.
				tracing::debug!(error = %format!("{err:#}"), "audio: skipped an xHE-AAC frame");
				continue;
			}
			let rate = u128::from(self.sample_rate().get());
			let channels = usize::from(self.channels().get());
			// How much of what has been decoded since the start comes before the place to play from.
			let early = self.play_from.saturating_sub(decoding_from).as_nanos() * rate / 1_000_000_000;
			let early = early.saturating_sub(u128::from(self.decoded_frames));
			self.decoded_frames += (self.decoded.len() / channels) as u64;
			self.next = usize::try_from(early).unwrap_or(usize::MAX).saturating_mul(channels);
			if self.next < self.decoded.len() {
				return Ok(());
			}
		}
	}

	fn seek(&mut self, position: Duration) -> Result<()> {
		let time = position.saturating_sub(PRE_ROLL).into();
		self.reader.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track) })?;
		self.decoder = FrameDecoder::new(&self.config)?;
		self.decoded_frames = 0;
		self.decoding_from = None;
		self.play_from = position;
		self.refill()
	}
}

impl Iterator for XheAacSource {
	type Item = Sample;

	fn next(&mut self) -> Option<Sample> {
		if self.next >= self.decoded.len()
			&& let Err(err) = self.refill()
		{
			tracing::warn!(error = %format!("{err:#}"), "audio: xHE-AAC playback stopped early");
		}
		let sample = *self.decoded.get(self.next)?;
		self.next += 1;
		Some(sample)
	}
}

impl Source for XheAacSource {
	fn current_span_len(&self) -> Option<usize> {
		None
	}

	fn channels(&self) -> ChannelCount {
		self.decoder.channels()
	}

	fn sample_rate(&self) -> SampleRate {
		self.decoder.sample_rate()
	}

	fn total_duration(&self) -> Option<Duration> {
		self.total_duration
	}

	fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
		self.seek(position).map_err(|err| SeekError::Other(Arc::from(err.into_boxed_dyn_error())))
	}
}

/// The channels an `AudioSpecificConfig` announces, or `None` if it isn't for xHE-AAC.
fn usac_channels(config: &[u8]) -> Option<ChannelCount> {
	const EXPLICIT_SAMPLE_RATE: u64 = 15;
	let mut start = [0; 8];
	let len = config.len().min(start.len());
	start[..len].copy_from_slice(&config[..len]);
	let mut bits = u64::from_be_bytes(start);
	let mut take = |count: u32| {
		let value = bits >> (u64::BITS - count);
		bits <<= count;
		value
	};
	if take(5) != ESCAPED_OBJECT_TYPE || 32 + take(6) != USAC_OBJECT_TYPE {
		return None;
	}
	if take(4) == EXPLICIT_SAMPLE_RATE {
		take(24);
	}
	// xHE-AAC is only ever mono or stereo.
	u16::try_from(take(4)).ok().filter(|channels| *channels <= 2).and_then(ChannelCount::new)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tells_xhe_aac_and_its_channels_from_other_aac() {
		let channels = |config: &[u8]| usac_channels(config).map(ChannelCount::get);
		assert_eq!(channels(&[0xf9, 0x48, 0x44, 0x22]), Some(2));
		assert_eq!(channels(&[0xf9, 0x48, 0x24, 0x22]), Some(1));
		// The sample rate spelled out, as 44100 in 24 bits.
		assert_eq!(channels(&[0xf9, 0x5e, 0x01, 0x58, 0x88, 0x40]), Some(2));
		// AAC-LC, HE-AAC, ALS, which is escaped too, and nothing at all.
		for config in [&[0x12, 0x10][..], &[0x2b, 0x92, 0x08, 0x00], &[0xf8, 0x88, 0x40], &[]] {
			assert_eq!(channels(config), None, "{config:x?}");
		}
	}
}
