use std::{
	fs::File,
	io::{Read, Result as IoResult, Seek},
	sync::Arc,
	time::Duration,
};

use anyhow::{Context, Result, bail};
use opus::MSDecoder;
use rodio::{ChannelCount, Sample, SampleRate, Source, source::SeekError};
use symphonia::{
	core::{
		errors::Error,
		formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
		io::{MediaSourceStream, MediaSourceStreamOptions},
	},
	default::formats::OggReader,
};

/// Opus always decodes at this rate, and counts time in it whatever rate was recorded.
const SAMPLE_RATE: u32 = 48_000;
/// 120 ms, the longest an Opus packet can be.
const MAX_PACKET_FRAMES: usize = 5760;
/// 80 ms, which RFC 7845 asks to be decoded and thrown away before a place sought to, so the decoder settles.
const PRE_ROLL_FRAMES: u64 = 3840;
/// 5.1 seconds, as much as a page of the usual 20 ms packets can hold.
const LAST_PAGE_FRAMES: u64 = 255 * 960;
const OPUS_HEAD: &[u8] = b"OpusHead";

/// Whether `file` is Ogg holding Opus, going by its start rather than its name, since `.ogg` can hold either Opus or Vorbis. Leaves `file` at its start.
pub fn is_ogg_opus(file: &mut File) -> IoResult<bool> {
	const PAGE_HEADER_LEN: usize = 27;
	const MAX_SEGMENTS: usize = 255;
	let mut start = Vec::new();
	file.rewind()?;
	file.by_ref().take((PAGE_HEADER_LEN + MAX_SEGMENTS + OPUS_HEAD.len()) as u64).read_to_end(&mut start)?;
	file.rewind()?;
	let segments = start.get(PAGE_HEADER_LEN - 1).map_or(0, |count| usize::from(*count));
	Ok(start.starts_with(b"OggS")
		&& start.get(PAGE_HEADER_LEN + segments..).is_some_and(|packet| packet.starts_with(OPUS_HEAD)))
}

/// Plays Ogg Opus, which rodio can't: it only decodes what Symphonia does, and Symphonia reads the container but has no Opus decoder.
pub struct OpusSource {
	reader: OggReader,
	track: u32,
	decoder: MSDecoder,
	channels: ChannelCount,
	/// Where the reader's timestamps start.
	stream_start: u64,
	/// The timestamps the audio itself runs between, without the encoder's padding at either end.
	audio_start: u64,
	audio_end: Option<u64>,
	/// The timestamp of the next packet, counted from what was decoded: Symphonia's own are wrong on a last page that starts with the end of a packet.
	position: u64,
	/// Anything decoded from before this timestamp is thrown away.
	play_from: u64,
	decoded: Vec<f32>,
	/// The samples of `decoded` still to be played are those from `next` to `end`.
	next: usize,
	end: usize,
}

impl OpusSource {
	pub fn new(file: File) -> Result<Self> {
		let stream = MediaSourceStream::new(Box::new(file), MediaSourceStreamOptions::default());
		let reader =
			OggReader::try_new(stream, &FormatOptions::default()).context("failed to read the Ogg container")?;
		let track = reader.default_track().context("no audio in the Ogg container")?;
		let params = &track.codec_params;
		let head = OpusHead::parse(params.extra_data.as_deref().unwrap_or_default())?;
		let mut decoder = MSDecoder::new(SAMPLE_RATE, head.streams, head.coupled_streams, &head.mapping)
			.context("failed to start the Opus decoder")?;
		decoder.set_gain(head.gain).context("failed to set the Opus gain")?;
		let channels = u16::try_from(head.mapping.len()).ok().and_then(ChannelCount::new).context("no channels")?;
		let stream_start = params.start_ts;
		let audio_start = stream_start + head.pre_skip;
		let padding = u64::from(params.padding.unwrap_or(0));
		let audio_end = params.n_frames.map(|frames| (stream_start + frames).saturating_sub(padding).max(audio_start));
		Ok(Self {
			track: track.id,
			decoder,
			channels,
			stream_start,
			audio_start,
			audio_end,
			position: stream_start,
			play_from: audio_start,
			decoded: vec![0.0; MAX_PACKET_FRAMES * head.mapping.len()],
			next: 0,
			end: 0,
			reader,
		})
	}

	/// Decodes until there is something to play, or returns `None` at the end.
	fn refill(&mut self) -> Option<()> {
		loop {
			let packet = match self.reader.next_packet() {
				Ok(packet) => packet,
				Err(Error::ResetRequired) => {
					tracing::warn!("another stream follows this Opus one in the same file, which isn't supported");
					return None;
				}
				Err(_) => return None,
			};
			if packet.track_id() != self.track {
				continue;
			}
			let start = self.position;
			if self.audio_end.is_some_and(|end| start >= end) {
				return None;
			}
			// One damaged packet shouldn't end the book.
			let Ok(frames) = self.decoder.decode_float(packet.buf(), &mut self.decoded, false) else {
				self.position += packet.dur();
				continue;
			};
			self.position += frames as u64;
			let sample_at = |timestamp: u64| {
				let frame = usize::try_from(timestamp.saturating_sub(start)).unwrap_or(usize::MAX).min(frames);
				frame * usize::from(self.channels.get())
			};
			self.next = sample_at(self.play_from);
			self.end = sample_at(self.audio_end.unwrap_or(u64::MAX));
			if self.next < self.end {
				return Some(());
			}
		}
	}
}

impl Iterator for OpusSource {
	type Item = Sample;

	fn next(&mut self) -> Option<Sample> {
		if self.next >= self.end {
			self.refill()?;
		}
		let sample = self.decoded[self.next];
		self.next += 1;
		Some(sample)
	}
}

impl Source for OpusSource {
	fn current_span_len(&self) -> Option<usize> {
		None
	}

	fn channels(&self) -> ChannelCount {
		self.channels
	}

	fn sample_rate(&self) -> SampleRate {
		const { SampleRate::new(SAMPLE_RATE).unwrap() }
	}

	fn total_duration(&self) -> Option<Duration> {
		self.audio_end.map(|end| Duration::from_secs_f64((end - self.audio_start) as f64 / f64::from(SAMPLE_RATE)))
	}

	fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
		let frames = position.as_micros() * u128::from(SAMPLE_RATE) / 1_000_000;
		let target = self.audio_start.saturating_add(u64::try_from(frames).unwrap_or(u64::MAX));
		let target = self.audio_end.map_or(target, |end| target.min(end));
		// Near the end, decoding starts ahead of the last page, whose timestamps can't be relied on.
		let before_last_page = self.audio_end.map_or(u64::MAX, |end| end.saturating_sub(LAST_PAGE_FRAMES));
		let ts = target.saturating_sub(PRE_ROLL_FRAMES).min(before_last_page).max(self.stream_start);
		// A seek can come between the samples of one frame, and the next has to be for the channel that was due.
		let channel = self.next % usize::from(self.channels.get());
		let sought = self
			.reader
			.seek(SeekMode::Accurate, SeekTo::TimeStamp { ts, track_id: self.track })
			.map_err(|err| SeekError::Other(Arc::new(err)))?;
		self.decoder.reset_state().map_err(|err| SeekError::Other(Arc::new(err)))?;
		self.position = sought.actual_ts;
		self.play_from = target;
		self.next = 0;
		self.end = 0;
		for _ in 0..channel {
			self.next();
		}
		Ok(())
	}
}

/// What an Ogg Opus stream says about itself in its first packet, described in section 5.1 of RFC 7845.
struct OpusHead {
	pre_skip: u64,
	/// In 1/256 dB, as the decoder takes it.
	gain: i32,
	streams: u8,
	coupled_streams: u8,
	/// Which decoded channel each output channel is.
	mapping: Vec<u8>,
}

impl OpusHead {
	fn parse(packet: &[u8]) -> Result<Self> {
		let Some(&[_, channels, skip_low, skip_high, _, _, _, _, gain_low, gain_high, family, ref table @ ..]) =
			packet.strip_prefix(OPUS_HEAD)
		else {
			bail!("the Opus header is cut short");
		};
		let (streams, coupled_streams, mapping) = match (family, channels, table) {
			(0, 1, _) => (1, 0, vec![0]),
			(0, 2, _) => (1, 1, vec![0, 1]),
			(1, 1..=8, [streams, coupled, mapping @ ..]) if mapping.len() >= usize::from(channels) => {
				(*streams, *coupled, wave_order(channels).iter().map(|index| mapping[*index]).collect())
			}
			_ => bail!("unsupported Opus channel layout: family {family} with {channels} channels"),
		};
		Ok(Self {
			pre_skip: u64::from(u16::from_le_bytes([skip_low, skip_high])),
			gain: i32::from(i16::from_le_bytes([gain_low, gain_high])),
			streams,
			coupled_streams,
			mapping,
		})
	}
}

/// Where each channel is found in Opus's order, which is Vorbis's, going through them in the order WAVE files and rodio use.
fn wave_order(channels: u8) -> &'static [usize] {
	match channels {
		3 => &[0, 2, 1],
		5 => &[0, 2, 1, 3, 4],
		6 => &[0, 2, 1, 5, 3, 4],
		7 => &[0, 2, 1, 6, 5, 3, 4],
		8 => &[0, 2, 1, 7, 5, 6, 3, 4],
		_ => &[0, 1, 2, 3][..usize::from(channels).min(4)],
	}
}

#[cfg(test)]
mod tests {
	use std::path::{Path, PathBuf};

	use rstest::rstest;

	use super::*;

	fn fixture(name: &str) -> PathBuf {
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../paperback-core/tests/fixtures/audio").join(name)
	}

	fn open() -> OpusSource {
		OpusSource::new(File::open(fixture("chapters.opus")).unwrap()).unwrap()
	}

	/// How many times the sound crosses zero upwards, which is its pitch over a second.
	fn cycles(samples: &[f32]) -> usize {
		samples.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
	}

	#[test]
	fn plays_exactly_what_was_recorded() {
		let source = open();
		assert_eq!((source.channels().get(), source.sample_rate().get()), (1, 48_000));
		assert_eq!(source.total_duration(), Some(Duration::from_millis(2500)));
		let samples: Vec<f32> = source.collect();
		assert_eq!(samples.len(), 120_000);
		assert!((295..=305).contains(&cycles(&samples[..48_000])));
		assert!((895..=905).contains(&cycles(&samples[60_000..108_000])));
	}

	#[rstest]
	#[case("chapters.opus", 0)]
	#[case("chapters.opus", 30)]
	#[case("chapters.opus", 990)]
	#[case("chapters.opus", 1500)]
	#[case("chapters.opus", 2400)]
	#[case("split_packet.opus", 1200)]
	#[case("split_packet.opus", 1400)]
	fn seeks_to_the_exact_sample(#[case] name: &str, #[case] millis: u64) {
		let open = || OpusSource::new(File::open(fixture(name)).unwrap()).unwrap();
		let whole: Vec<f32> = open().collect();
		let mut source = open();
		source.by_ref().take(70_000).for_each(drop);
		source.try_seek(Duration::from_millis(millis)).unwrap();
		let sought: Vec<f32> = source.collect();
		let expected = &whole[usize::try_from(millis * 48).unwrap()..];
		assert_eq!(sought.len(), expected.len());
		// A decoder started partway through settles close to the original rather than on it, so this looks for the shift that fits best.
		const REACH: usize = 20;
		let mismatch = |shift: usize| -> f32 {
			sought[REACH..sought.len() - REACH].iter().zip(&expected[shift..]).map(|(a, b)| (a - b).powi(2)).sum()
		};
		let best = (0..=REACH * 2).min_by(|a, b| mismatch(*a).total_cmp(&mismatch(*b)));
		assert_eq!(best, Some(REACH), "the sound after a seek is shifted");
	}

	/// The fixture is 1.5 seconds of noise whose last page starts with the end of a packet, which Symphonia takes for a 0.9 second one.
	#[test]
	fn plays_to_the_end_when_a_packet_spans_the_last_two_pages() {
		let source = OpusSource::new(File::open(fixture("split_packet.opus")).unwrap()).unwrap();
		assert_eq!(source.total_duration(), Some(Duration::from_millis(1500)));
		assert_eq!(source.count(), 72_000);
	}

	#[test]
	fn seeking_past_the_end_ends_it_and_seeking_back_plays_again() {
		let mut source = open();
		source.try_seek(Duration::from_hours(1)).unwrap();
		assert_eq!(source.next(), None);
		source.try_seek(Duration::from_secs(2)).unwrap();
		assert_eq!(source.count(), 24_000);
	}

	#[rstest]
	#[case("chapters.opus", true)]
	#[case("chapters.ogg", false)]
	#[case("chapters.flac", false)]
	fn tells_opus_from_other_audio(#[case] name: &str, #[case] expected: bool) {
		assert_eq!(is_ogg_opus(&mut File::open(fixture(name)).unwrap()).unwrap(), expected);
	}

	#[test]
	fn reads_the_gain_and_a_surround_layout() {
		let mut packet = b"OpusHead\x01\x06\x38\x01\x80\xbb\x00\x00\x00\xff\x01\x04\x02".to_vec();
		packet.extend([0, 4, 1, 2, 3, 5]);
		let head = OpusHead::parse(&packet).unwrap();
		assert_eq!((head.pre_skip, head.gain, head.streams, head.coupled_streams), (312, -256, 4, 2));
		// Left, right, centre, LFE, then the surrounds.
		assert_eq!(head.mapping, [0, 1, 4, 5, 2, 3]);
		assert!(OpusHead::parse(&packet[..packet.len() - 1]).is_err(), "a layout missing a channel");
		assert!(OpusHead::parse(b"OpusHead\x01").is_err());
	}
}
