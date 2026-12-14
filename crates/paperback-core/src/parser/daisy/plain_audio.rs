use std::{
	cmp::Ordering,
	io::{BufReader, Cursor, Read, Seek},
	iter::Peekable,
	path::Path,
	str::Chars,
};

use lofty::{config::ParseOptions, prelude::*, probe::Probe, properties::FileProperties};
use zip::ZipArchive;

use crate::{
	audio::{AudioLocation, AudioTimelineBuilder},
	document::{DocLen, Document, DocumentBuffer, Marker, MarkerType, TocItem},
	util::zip::{entry_names, open_zip_entry, read_zip_entry_bytes_with_password},
};

const PLAIN_AUDIO_EXTENSIONS: &[&str] =
	&["mp3", "m4a", "m4b", "aac", "ogg", "oga", "opus", "wav", "flac", "wma", "aif", "aiff"];

fn is_plain_audio_entry(name: &str) -> bool {
	Path::new(name)
		.extension()
		.and_then(|ext| ext.to_str())
		.is_some_and(|ext| PLAIN_AUDIO_EXTENSIONS.iter().any(|candidate| candidate.eq_ignore_ascii_case(ext)))
}

/// So "track2" sorts before "track10", the common case of unpadded track numbers that byte-wise sorting gets wrong.
fn natural_cmp(a: &str, b: &str) -> Ordering {
	let mut a = a.chars().peekable();
	let mut b = b.chars().peekable();
	loop {
		return match (a.peek().copied(), b.peek().copied()) {
			(None, None) => Ordering::Equal,
			(None, Some(_)) => Ordering::Less,
			(Some(_), None) => Ordering::Greater,
			(Some(ca), Some(cb)) if ca.is_ascii_digit() && cb.is_ascii_digit() => {
				match take_number(&mut a).cmp(&take_number(&mut b)) {
					Ordering::Equal => continue,
					other => other,
				}
			}
			(Some(ca), Some(cb)) => match ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase()) {
				Ordering::Equal => {
					a.next();
					b.next();
					continue;
				}
				other => other,
			},
		};
	}
}

fn take_number(chars: &mut Peekable<Chars>) -> u64 {
	let mut value: u64 = 0;
	while let Some(c) = chars.peek().copied().filter(char::is_ascii_digit) {
		value = value.saturating_mul(10).saturating_add(u64::from(c as u8 - b'0'));
		chars.next();
	}
	value
}

/// A container and tag probe, no full decode; `None` (WMA, which `lofty` does not know, or a bad entry) gets a placeholder rather than failing the whole document.
/// Whole files are only read where nothing less will do, since a zip of audiobooks can be several gigabytes.
fn probe_duration_ms<R: Read + Seek>(archive: &mut ZipArchive<R>, entry: &str, password: Option<&str>) -> Option<u64> {
	// An entry that isn't compressed can be read from anywhere, like a file.
	if password.is_none()
		&& let Ok(stored) = archive.by_name_seek(entry)
	{
		return properties_of(BufReader::new(stored)).map(|properties| duration_ms(&properties));
	}
	if Path::new(entry).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"))
		&& let Some(ms) = mp3_duration_from_start(archive, entry, password)
	{
		return Some(ms);
	}
	let bytes = read_zip_entry_bytes_with_password(archive, entry, password).ok()?;
	properties_of(Cursor::new(bytes)).map(|properties| duration_ms(&properties))
}

fn properties_of<R: Read + Seek>(reader: R) -> Option<FileProperties> {
	// The tags aren't wanted, and can hold megabytes of cover art.
	let options = ParseOptions::new().read_tags(false);
	Some(Probe::new(reader).options(options).guess_file_type().ok()?.read().ok()?.properties().clone())
}

fn duration_ms(properties: &FileProperties) -> u64 {
	u64::try_from(properties.duration().as_millis()).unwrap_or(u64::MAX)
}

/// An MP3's length from its first frames, where an encoder that varies the bitrate writes how many frames follow. Without that, the bitrate and the file's size give it, which is how `lofty` works it out from a whole file.
fn mp3_duration_from_start<R: Read + Seek>(
	archive: &mut ZipArchive<R>,
	entry: &str,
	password: Option<&str>,
) -> Option<u64> {
	const FRAMES: u64 = 64 * 1024;
	const ID3_HEADER: u64 = 10;
	/// More than the longest frame.
	const FRAME_MS: u64 = 150;
	let mut file = open_zip_entry(archive, entry, password).ok()?;
	let size = file.size();
	let mut start = Vec::new();
	file.by_ref().take(ID3_HEADER).read_to_end(&mut start).ok()?;
	let tag = match start.as_slice() {
		// Seven bits in each byte.
		[b'I', b'D', b'3', _, _, _, length @ ..] => {
			ID3_HEADER + length.iter().fold(0, |length, byte| (length << 7) | u64::from(byte & 0x7F))
		}
		_ => 0,
	};
	file.take(tag + FRAMES).read_to_end(&mut start).ok()?;
	let read = u64::try_from(start.len()).ok()?;
	let properties = properties_of(Cursor::new(start))?;
	let found = duration_ms(&properties);
	if read >= size {
		return Some(found);
	}
	let bitrate = u64::from(properties.audio_bitrate().filter(|bitrate| *bitrate > 0)?);
	// Kilobits per second, so this is in milliseconds.
	let at_bitrate = |bytes: u64| bytes * 8 / bitrate;
	// No longer than what was read means that it was worked out from that alone. The last frame, cut short by the end of it, counts in full.
	Some(if found > at_bitrate(read) + FRAME_MS { found } else { at_bitrate(size.saturating_sub(tag)) })
}

/// Marked `audio_only` because there is no text spine for a reading unit to step through, so read-aloud UIs navigate it by elapsed time instead.
/// A placeholder duration still works because each source has only one clip; a seek past its end then resolves against the file's real length, which only a prepared decoder knows.
pub(super) fn build_plain_audio_zip_document<R: Read + Seek>(
	archive: &mut ZipArchive<R>,
	archive_path: &str,
	title: String,
	author: String,
	password: Option<&str>,
) -> Option<Document> {
	const PLACEHOLDER_CLIP_DURATION_MS: u64 = 24 * 60 * 60 * 1000;
	let mut entries: Vec<String> =
		entry_names(archive).filter(|name| is_plain_audio_entry(name)).map(String::from).collect();
	if entries.is_empty() {
		return None;
	}
	entries.sort_by(|a, b| natural_cmp(a, b));
	let mut buffer = DocumentBuffer::new();
	let mut toc_items = Vec::with_capacity(entries.len());
	let mut audio_builder = AudioTimelineBuilder::new();
	for entry in &entries {
		let name =
			Path::new(entry).file_stem().map_or_else(|| entry.clone(), |stem| stem.to_string_lossy().to_string());
		let position = buffer.end();
		// A newline, not a space: screen readers announce a run of spaces character by character, once per file, while a blank line navigates like any other.
		buffer.append("\n");
		// Without the name, section navigation would announce nothing: `fill_marker_text_if_empty` falls back to the enclosing line, which here is always empty.
		buffer.add_marker(Marker::new(MarkerType::SectionBreak, position).with_text(name.clone()));
		let probed_ms = probe_duration_ms(archive, entry, password);
		let clip_duration_ms = probed_ms.unwrap_or(PLACEHOLDER_CLIP_DURATION_MS);
		let source = audio_builder.add_source(
			AudioLocation::ZipEntry {
				archive: archive_path.to_string(),
				entry: entry.clone(),
				password: password.map(str::to_string),
			},
			probed_ms,
		);
		audio_builder.add_clip(source, 0, clip_duration_ms, position, position + DocLen::ONE);
		toc_items.push(TocItem::new(name, entry.clone(), position));
	}
	let audio = audio_builder.build();
	Some(Document { title, author, buffer, toc_items, audio: Some(audio), audio_only: true, ..Document::default() })
}
