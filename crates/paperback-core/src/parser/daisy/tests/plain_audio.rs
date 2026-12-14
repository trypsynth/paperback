use std::{
	fs,
	io::{Cursor, Write},
};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::*;
use crate::{
	document::{Document, Marker, MarkerType, ParserContext},
	parser::{Parser, daisy::DaisyParser},
	util::test_support::TempDir,
};

#[test]
fn plain_audio_zip_becomes_one_textless_section_per_file() {
	let zip_bytes = write_zip(&[
		("Track 2.mp3", b"fake-mp3-2"),
		("Track 10.mp3", b"fake-mp3-10"),
		("Track 1.mp3", b"fake-mp3-1"),
		("cover.jpg", b"not-audio"),
	]);
	let dir = TempDir::new("daisy_plain_audio_zip");
	let zip_path = dir.path().join("Some Audiobook.zip");
	fs::write(&zip_path, &zip_bytes).expect("write zip");
	let context = ParserContext::new(zip_path.to_string_lossy().to_string());
	let document = DaisyParser.parse(&context).expect("plain audio zip should parse");
	assert_eq!(document.toc_items.len(), 3, "the non-audio entry must not become a section");
	assert_eq!(
		document.toc_items.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(),
		vec!["Track 1", "Track 2", "Track 10"]
	);
	assert_eq!(
		document.buffer.content, "\n\n\n",
		"the reading area must show one blank line per file, not literal space characters \
		 (a screen reader announces those character by character instead of treating them as blank)"
	);
	assert!(document.audio_only, "read-aloud UIs navigate this by elapsed time, not by text unit");
	// Without SectionBreak markers, Previous/Next Section navigation (bound to [ and ]) finds nothing to jump to.
	let section_markers: Vec<&Marker> =
		document.buffer.markers.iter().filter(|m| m.mtype == MarkerType::SectionBreak).collect();
	assert_eq!(
		section_markers.iter().map(|m| m.position).collect::<Vec<_>>(),
		document.toc_items.iter().map(|item| item.offset).collect::<Vec<_>>()
	);
	// The buffer is nothing but blank lines, so a marker with no text of its own would leave every section announcing nothing.
	assert_eq!(
		section_markers.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(),
		vec!["Track 1", "Track 2", "Track 10"]
	);
	let audio = document.audio.expect("audio timeline should be populated");
	assert_eq!(audio.sources().len(), 3);
	assert_eq!(audio.clips().len(), 3);
	let second_section_offset = document.toc_items[1].offset;
	let clip_index = audio.clip_index_at_position(second_section_offset).expect("section should have a clip");
	assert_eq!(audio.clip(clip_index).unwrap().source, 1);
	assert_eq!(audio.next_source_after(0), Some(1));
	assert_eq!(audio.next_source_after(1), Some(2));
	assert_eq!(audio.next_source_after(2), None);
}

#[test]
fn plain_audio_zip_probes_real_duration_for_a_recognizable_audio_file() {
	let wav_bytes = make_wav(8000, 16_000); // 16,000 samples at 8kHz = 2.000s
	let zip_bytes = write_zip(&[("Track 1.wav", &wav_bytes)]);
	let dir = TempDir::new("daisy_plain_audio_zip_duration");
	let zip_path = dir.path().join("Some Audiobook.zip");
	fs::write(&zip_path, &zip_bytes).expect("write zip");
	let context = ParserContext::new(zip_path.to_string_lossy().to_string());
	let document = DaisyParser.parse(&context).expect("plain audio zip should parse");
	let audio = document.audio.expect("audio timeline should be populated");
	assert_eq!(audio.total_duration_ms(), 2000, "duration should come from the real WAV data, not a placeholder");
}

#[test]
fn plain_audio_zip_falls_back_to_placeholder_duration_when_probing_fails() {
	let zip_bytes = write_zip(&[("Track 1.mp3", b"not-really-an-mp3")]);
	let dir = TempDir::new("daisy_plain_audio_zip_no_duration");
	let zip_path = dir.path().join("Some Audiobook.zip");
	fs::write(&zip_path, &zip_bytes).expect("write zip");
	let context = ParserContext::new(zip_path.to_string_lossy().to_string());
	let document = DaisyParser.parse(&context).expect("plain audio zip should parse");
	let audio = document.audio.expect("audio timeline should be populated");
	assert_eq!(
		audio.total_duration_ms(),
		24 * 60 * 60 * 1000,
		"unparseable audio should fall back to the 24h placeholder duration"
	);
}

#[test]
fn the_metadata_files_a_mac_adds_to_a_zip_are_not_tracks() {
	let wav_bytes = make_wav(8000, 16_000);
	let zip_bytes = write_zip(&[
		("Book/Track 1.wav", &wav_bytes),
		("__MACOSX/Book/._Track 1.wav", b"metadata"),
		("Book/Track 2.wav", &wav_bytes),
		("Book/._Track 2.wav", b"metadata"),
	]);
	let document = parse_zip("mac_metadata", &zip_bytes);
	assert_eq!(document.toc_items.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["Track 1", "Track 2"]);
	let audio = document.audio.expect("audio timeline should be populated");
	assert!(audio.durations_are_known(), "a metadata file has no length, which left the book's unknown");
	assert_eq!(audio.total_duration_ms(), 4000);
}

/// 10,000 frames of 128 kilobits per second, about 4 MB, with `tag` bytes of cover art in front and optionally a header that says there are `frames`.
fn make_mp3(tag: usize, frames: Option<u32>) -> Vec<u8> {
	let mut frame = vec![0; 417];
	frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
	let mut mp3 = Vec::new();
	if tag > 0 {
		mp3.extend(b"ID3\x04\x00\x00");
		mp3.extend([21, 14, 7, 0].map(|shift| u8::try_from((tag >> shift) & 0x7F).unwrap()));
		mp3.resize(mp3.len() + tag, 0);
	}
	if let Some(frames) = frames {
		let mut first = frame.clone();
		first[36..40].copy_from_slice(b"Xing");
		first[43] = 3;
		first[44..48].copy_from_slice(&frames.to_be_bytes());
		first[48..52].copy_from_slice(&4_170_000_u32.to_be_bytes());
		mp3.extend(first);
	}
	mp3.extend(frame.repeat(10_000));
	mp3
}

#[test]
fn an_mp3_in_a_zip_has_the_same_length_compressed_or_not() {
	let frame_ms = 1152.0 / 44.1;
	let by_bitrate = 10_000.0 * 417.0 * 8.0 / 128.0;
	for (tag, frames, expected) in [
		(0, None, by_bitrate),
		(300_000, None, by_bitrate),
		(0, Some(25_000), 25_000.0 * frame_ms),
		(300_000, Some(25_000), 25_000.0 * frame_ms),
	] {
		for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
			let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
			zip.start_file("Track 1.mp3", SimpleFileOptions::default().compression_method(method)).unwrap();
			zip.write_all(&make_mp3(tag, frames)).unwrap();
			let audio = parse_zip("mp3_length", &zip.finish().unwrap().into_inner()).audio.unwrap();
			#[expect(clippy::cast_precision_loss, reason = "far below the limit")]
			let off = (audio.total_duration_ms() as f64 - expected).abs();
			assert!(off < 100.0, "{tag} {frames:?} {method:?}: {off} ms off");
		}
	}
}

fn parse_zip(name: &str, zip_bytes: &[u8]) -> Document {
	let dir = TempDir::new(name);
	let zip_path = dir.path().join("Some Audiobook.zip");
	fs::write(&zip_path, zip_bytes).expect("write zip");
	DaisyParser.parse(&ParserContext::new(zip_path.to_string_lossy().to_string())).expect("the zip should parse")
}
