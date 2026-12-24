//! Binary length-prefixed framing over stdin/stdout between Paperback and the 32-bit speech helper.
//!
//! Each frame is:
//! - `u32` little-endian payload length (including the tag byte, excluding these 4 length bytes)
//! - `u8` message tag
//! - tag-specific payload bytes

use std::io::{ErrorKind, Read, Write};

use anyhow::{Context, Result, bail, ensure};

/// Hard upper bound on a single IPC frame (64 MiB) so corrupt input or a runaway engine cannot exhaust memory.
pub const MAX_FRAME_LEN: usize = 64 * 1024 * 1024;
/// Maximum raw PCM bytes accepted from a single SAPI 4 paragraph (~15 minutes at 22.05 kHz 16-bit mono). Paperback sends a long paragraph in pieces, so none comes near it.
pub const MAX_AUDIO_BYTES: usize = 40 * 1024 * 1024;

const TAG_LIST_VOICES: u8 = 0x01;
const TAG_SYNTHESIZE: u8 = 0x02;

const TAG_VOICES: u8 = 0x81;
const TAG_AUDIO: u8 = 0x82;
const TAG_ERROR: u8 = 0x83;

/// Which speech API inside the 32-bit helper handles a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EngineKind {
	Sapi4 = 0,
	Sapi5 = 1,
}

impl EngineKind {
	fn from_byte(byte: u8) -> Result<Self> {
		match byte {
			0 => Ok(Self::Sapi4),
			1 => Ok(Self::Sapi5),
			other => bail!("unknown speech engine id {other}"),
		}
	}
}

/// Metadata for an installed voice reported by the helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceInfo {
	pub id: String,
	pub name: String,
	pub language: String,
}

/// A word boundary inside an [`AudioPayload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpokenWord {
	pub sample: u32,
	/// Character offset inside the requested text.
	pub text_offset: u32,
	/// Length in characters inside the requested text.
	pub text_len: u32,
}

/// Synthesized mono 16-bit PCM audio plus word boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioPayload {
	pub sample_rate: u32,
	pub words: Vec<SpokenWord>,
	pub samples: Vec<i16>,
}

/// Request sent from Paperback to the helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
	ListVoices(EngineKind),
	Synthesize { engine: EngineKind, voice: Option<String>, text: String, rate_percent: u8, pitch_percent: u8 },
}

/// Response sent from the helper back to Paperback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
	Voices(Vec<VoiceInfo>),
	Audio(AudioPayload),
	Error(String),
}

/// Writes a request frame and flushes `writer`.
pub fn write_request(writer: &mut impl Write, request: &Request) -> Result<()> {
	let mut buf = Vec::new();
	let tag = match request {
		Request::ListVoices(engine) => {
			buf.push(*engine as u8);
			TAG_LIST_VOICES
		}
		Request::Synthesize { engine, voice, text, rate_percent, pitch_percent } => {
			buf.push(*engine as u8);
			buf.push(*rate_percent);
			buf.push(*pitch_percent);
			write_opt_string(&mut buf, voice.as_deref())?;
			write_string(&mut buf, text)?;
			TAG_SYNTHESIZE
		}
	};
	write_frame(writer, tag, &buf)
}

/// Reads the next request frame, returning `Ok(None)` on clean EOF at a frame boundary.
pub fn read_request(reader: &mut impl Read) -> Result<Option<Request>> {
	let Some((tag, body)) = read_frame(reader)? else {
		return Ok(None);
	};
	let mut cursor = body.as_slice();
	let request = match tag {
		TAG_LIST_VOICES => {
			let engine = EngineKind::from_byte(read_u8(&mut cursor)?)?;
			ensure_empty(cursor)?;
			Request::ListVoices(engine)
		}
		TAG_SYNTHESIZE => {
			let engine = EngineKind::from_byte(read_u8(&mut cursor)?)?;
			let rate_percent = read_u8(&mut cursor)?;
			let pitch_percent = read_u8(&mut cursor)?;
			let voice = read_opt_string(&mut cursor)?;
			let text = read_string(&mut cursor)?;
			ensure_empty(cursor)?;
			Request::Synthesize { engine, voice, text, rate_percent, pitch_percent }
		}
		other => bail!("unknown request frame tag 0x{other:02x}"),
	};
	Ok(Some(request))
}

/// Writes a response frame and flushes `writer`. Audio too long for a frame is reported as an error instead, so the helper carries on.
pub fn write_response(writer: &mut impl Write, response: &Response) -> Result<()> {
	let mut buf = Vec::new();
	let tag = match response {
		Response::Voices(voices) => {
			let count = u32::try_from(voices.len()).context("too many voices")?;
			buf.extend_from_slice(&count.to_le_bytes());
			for voice in voices {
				write_string(&mut buf, &voice.id)?;
				write_string(&mut buf, &voice.name)?;
				write_string(&mut buf, &voice.language)?;
			}
			TAG_VOICES
		}
		Response::Audio(audio) => {
			buf.extend_from_slice(&audio.sample_rate.to_le_bytes());
			let word_count = u32::try_from(audio.words.len()).context("too many word boundaries")?;
			buf.extend_from_slice(&word_count.to_le_bytes());
			for word in &audio.words {
				buf.extend_from_slice(&word.sample.to_le_bytes());
				buf.extend_from_slice(&word.text_offset.to_le_bytes());
				buf.extend_from_slice(&word.text_len.to_le_bytes());
			}
			let byte_len = u32::try_from(audio.samples.len().checked_mul(2).context("audio too large")?)
				.context("audio too large")?;
			buf.extend_from_slice(&byte_len.to_le_bytes());
			buf.reserve(audio.samples.len() * 2);
			for sample in &audio.samples {
				buf.extend_from_slice(&sample.to_le_bytes());
			}
			TAG_AUDIO
		}
		Response::Error(message) => {
			write_string(&mut buf, message)?;
			TAG_ERROR
		}
	};
	if buf.len() >= MAX_FRAME_LEN {
		return write_response(writer, &Response::Error("the speech is too long to send".into()));
	}
	write_frame(writer, tag, &buf)
}

/// Reads the next response frame from the helper.
pub fn read_response(reader: &mut impl Read) -> Result<Response> {
	let (tag, body) = read_frame(reader)?.context("speech helper exited unexpectedly")?;
	let mut cursor = body.as_slice();
	let response = match tag {
		TAG_VOICES => {
			let count = read_u32(&mut cursor)? as usize;
			ensure!(count <= 10_000, "invalid voice count {count}");
			let mut voices = Vec::with_capacity(count);
			for _ in 0..count {
				voices.push(VoiceInfo {
					id: read_string(&mut cursor)?,
					name: read_string(&mut cursor)?,
					language: read_string(&mut cursor)?,
				});
			}
			ensure_empty(cursor)?;
			Response::Voices(voices)
		}
		TAG_AUDIO => {
			let sample_rate = read_u32(&mut cursor)?;
			let word_count = read_u32(&mut cursor)? as usize;
			ensure!(word_count <= cursor.len() / 12, "invalid word boundary count {word_count}");
			let mut words = Vec::with_capacity(word_count);
			for _ in 0..word_count {
				words.push(SpokenWord {
					sample: read_u32(&mut cursor)?,
					text_offset: read_u32(&mut cursor)?,
					text_len: read_u32(&mut cursor)?,
				});
			}
			let byte_len = read_u32(&mut cursor)? as usize;
			ensure!(byte_len.is_multiple_of(2) && byte_len == cursor.len(), "invalid PCM byte length {byte_len}");
			let samples = cursor.as_chunks::<2>().0.iter().map(|&pair| i16::from_le_bytes(pair)).collect();
			Response::Audio(AudioPayload { sample_rate, words, samples })
		}
		TAG_ERROR => {
			let message = read_string(&mut cursor)?;
			ensure_empty(cursor)?;
			Response::Error(message)
		}
		other => bail!("unknown response frame tag 0x{other:02x}"),
	};
	Ok(response)
}

fn write_frame(writer: &mut impl Write, tag: u8, payload: &[u8]) -> Result<()> {
	let frame_len = payload.len().checked_add(1).context("frame too large")?;
	ensure!(frame_len <= MAX_FRAME_LEN, "frame length {frame_len} exceeds limit");
	let len_u32 = u32::try_from(frame_len).context("frame too large")?;
	writer.write_all(&len_u32.to_le_bytes())?;
	writer.write_all(&[tag])?;
	writer.write_all(payload)?;
	writer.flush()?;
	Ok(())
}

fn read_frame(reader: &mut impl Read) -> Result<Option<(u8, Vec<u8>)>> {
	let mut len_buf = [0u8; 4];
	if !read_exact_or_eof(reader, &mut len_buf)? {
		return Ok(None);
	}
	let frame_len = u32::from_le_bytes(len_buf) as usize;
	ensure!((1..=MAX_FRAME_LEN).contains(&frame_len), "invalid frame length {frame_len}");
	let mut tag = [0u8; 1];
	reader.read_exact(&mut tag).context("truncated frame tag")?;
	let mut buf = vec![0u8; frame_len - 1];
	if !buf.is_empty() {
		reader.read_exact(&mut buf).context("truncated frame payload")?;
	}
	Ok(Some((tag[0], buf)))
}

fn read_exact_or_eof(reader: &mut impl Read, buf: &mut [u8]) -> Result<bool> {
	let mut filled = 0;
	while filled < buf.len() {
		match reader.read(&mut buf[filled..]) {
			Ok(0) if filled == 0 => return Ok(false),
			Ok(0) => bail!("truncated frame header"),
			Ok(n) => filled += n,
			Err(error) if error.kind() == ErrorKind::Interrupted => {}
			Err(error) => return Err(error.into()),
		}
	}
	Ok(true)
}

fn write_string(buf: &mut Vec<u8>, value: &str) -> Result<()> {
	let len = u32::try_from(value.len()).context("string too long")?;
	buf.extend_from_slice(&len.to_le_bytes());
	buf.extend_from_slice(value.as_bytes());
	Ok(())
}

fn write_opt_string(buf: &mut Vec<u8>, value: Option<&str>) -> Result<()> {
	if let Some(s) = value {
		buf.push(1);
		write_string(buf, s)
	} else {
		buf.push(0);
		Ok(())
	}
}

fn read_u8(cursor: &mut &[u8]) -> Result<u8> {
	let (&byte, rest) = cursor.split_first().context("truncated frame")?;
	*cursor = rest;
	Ok(byte)
}

fn read_u32(cursor: &mut &[u8]) -> Result<u32> {
	ensure!(cursor.len() >= 4, "truncated frame");
	let (head, rest) = cursor.split_at(4);
	*cursor = rest;
	Ok(u32::from_le_bytes(head.try_into().expect("four bytes")))
}

fn read_string(cursor: &mut &[u8]) -> Result<String> {
	let len = read_u32(cursor)? as usize;
	ensure!(len <= cursor.len(), "truncated string");
	let (head, rest) = cursor.split_at(len);
	*cursor = rest;
	String::from_utf8(head.to_vec()).context("invalid UTF-8 in frame")
}

fn read_opt_string(cursor: &mut &[u8]) -> Result<Option<String>> {
	match read_u8(cursor)? {
		0 => Ok(None),
		1 => read_string(cursor).map(Some),
		other => bail!("invalid option tag {other}"),
	}
}

fn ensure_empty(cursor: &[u8]) -> Result<()> {
	if cursor.is_empty() { Ok(()) } else { bail!("{} trailing bytes in frame", cursor.len()) }
}

#[cfg(test)]
mod tests {
	use std::io::Cursor;

	use super::*;

	#[test]
	fn requests_round_trip() {
		let requests = [
			Request::ListVoices(EngineKind::Sapi4),
			Request::ListVoices(EngineKind::Sapi5),
			Request::Synthesize {
				engine: EngineKind::Sapi4,
				voice: Some("{GUID}".into()),
				text: "Hello, world! 😀".into(),
				rate_percent: 65,
				pitch_percent: 40,
			},
			Request::Synthesize {
				engine: EngineKind::Sapi5,
				voice: None,
				text: String::new(),
				rate_percent: 50,
				pitch_percent: 50,
			},
		];
		for req in requests {
			let mut bytes = Vec::new();
			write_request(&mut bytes, &req).unwrap();
			let decoded = read_request(&mut Cursor::new(bytes)).unwrap().unwrap();
			assert_eq!(decoded, req);
		}
	}

	#[test]
	fn responses_round_trip() {
		let responses = [
			Response::Voices(vec![VoiceInfo {
				id: "id".into(),
				name: "Microsoft Sam".into(),
				language: "en-US".into(),
			}]),
			Response::Audio(AudioPayload {
				sample_rate: 22_050,
				words: vec![SpokenWord { sample: 0, text_offset: 0, text_len: 5 }],
				samples: vec![0, 123, -456, i16::MAX, i16::MIN],
			}),
			Response::Error("boom".into()),
		];
		for resp in responses {
			let mut bytes = Vec::new();
			write_response(&mut bytes, &resp).unwrap();
			let decoded = read_response(&mut Cursor::new(bytes)).unwrap();
			assert_eq!(decoded, resp);
		}
	}

	#[test]
	fn audio_too_long_for_a_frame_is_an_error_response() {
		let samples = vec![0; MAX_FRAME_LEN / 2];
		let mut bytes = Vec::new();
		let audio = AudioPayload { sample_rate: 22_050, words: Vec::new(), samples };
		write_response(&mut bytes, &Response::Audio(audio)).unwrap();
		assert!(matches!(read_response(&mut Cursor::new(bytes)).unwrap(), Response::Error(_)));
	}

	#[test]
	fn clean_eof_returns_none_and_truncation_errors() {
		assert_eq!(read_request(&mut Cursor::new([])).unwrap(), None);
		assert!(read_request(&mut Cursor::new([1, 2])).is_err());
		assert!(read_response(&mut Cursor::new([])).is_err());
		assert!(read_frame(&mut Cursor::new(u32::MAX.to_le_bytes())).is_err());
		assert!(read_frame(&mut Cursor::new(0u32.to_le_bytes())).is_err());
	}

	#[test]
	fn trailing_bytes_are_rejected() {
		let mut bytes = Vec::new();
		write_frame(&mut bytes, TAG_LIST_VOICES, &[0, 0xFF]).unwrap();
		assert!(read_request(&mut Cursor::new(bytes)).is_err());
	}
}
