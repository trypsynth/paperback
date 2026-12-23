use std::{collections::BTreeMap, fs::File, io::BufReader};

use anyhow::{Context, Result, bail};
use lofty::{
	config::ParseOptions,
	file::{FileType, TaggedFile},
	flac::FlacFile,
	id3::v2::{ChapterFrame, Frame},
	mpeg::MpegFile,
	ogg::{OpusFile, VorbisFile, tag::VorbisComments},
	prelude::*,
	probe::Probe,
};

use crate::{
	audio::{AudioLocation, AudioTimelineBuilder},
	document::{DocLen, Document, DocumentBuffer, Marker, MarkerType, ParserContext, TocItem},
	parser::{
		Parser,
		util::{
			chapters::{NormalizedChapter, RawChapter, normalize_chapters},
			path::extract_title_from_path,
		},
	},
};

pub struct Mp3Parser;

impl Parser for Mp3Parser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		parse_audio_file(context, read_id3v2_chapters)
	}
}

/// A lone audio file of another kind, such as FLAC or Ogg Vorbis, read as an MP3 is but with chapters only where its tags are Vorbis comments.
pub struct AudioParser;

impl Parser for AudioParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		parse_audio_file(context, read_vorbis_comment_chapters)
	}
}

fn parse_audio_file(
	context: &ParserContext,
	chapters: impl FnOnce(&str, FileType) -> Vec<RawChapter>,
) -> Result<Document> {
	// By content, since `lofty` goes by the extension and doesn't know some, such as `.oga`.
	let tagged_file = Probe::open(&context.file_path)
		.and_then(|probe| probe.guess_file_type().map_err(Into::into))
		.and_then(Probe::read)
		.with_context(|| format!("failed to read audio metadata from {}", context.file_path))?;
	let duration_ms =
		u64::try_from(tagged_file.properties().duration().as_millis()).context("audio duration is too large")?;
	if duration_ms == 0 {
		bail!("audio file has no positive duration");
	}
	let (title, author) = document_metadata(&tagged_file, &context.file_path);
	let chapters = normalize_chapters(&chapters(&context.file_path, tagged_file.file_type()), duration_ms, &title);
	Ok(build_document(&context.file_path, title, author, duration_ms, &chapters))
}

fn document_metadata(tagged_file: &TaggedFile, file_path: &str) -> (String, String) {
	let fallback_title = extract_title_from_path(file_path);
	let tag = tagged_file.primary_tag().or_else(|| tagged_file.first_tag());
	let title = tag
		.and_then(Accessor::title)
		.map(|title| title.trim().to_string())
		.filter(|title| !title.is_empty())
		.unwrap_or(fallback_title);
	let author = tag.and_then(Accessor::artist).map(|artist| artist.trim().to_string()).unwrap_or_default();
	(title, author)
}

/// Read through `MpegFile` because the generic `Tag` API drops `CHAP` frames.
fn read_id3v2_chapters(file_path: &str, _: FileType) -> Vec<RawChapter> {
	let Ok(file) = File::open(file_path) else { return Vec::new() };
	let mut reader = BufReader::new(file);
	let Ok(mpeg_file) = MpegFile::read_from(&mut reader, ParseOptions::new()) else { return Vec::new() };
	let Some(id3v2) = mpeg_file.id3v2() else { return Vec::new() };
	id3v2
		.iter()
		.filter_map(|frame| match frame {
			Frame::Chapter(chapter) => Some(chapter),
			_ => None,
		})
		.map(|chapter| RawChapter { start_ms: u64::from(chapter.times.start), title: chapter_title(chapter) })
		.collect()
}

/// Read through each format's own type, for the same reason as MP3's: the generic `Tag` API drops comments it has no name for.
fn read_vorbis_comment_chapters(file_path: &str, file_type: FileType) -> Vec<RawChapter> {
	let Ok(file) = File::open(file_path) else { return Vec::new() };
	let mut reader = BufReader::new(file);
	let options = ParseOptions::new().read_properties(false).read_cover_art(false);
	let chapters = |comments: &VorbisComments| vorbis_comment_chapters(comments.items());
	match file_type {
		FileType::Opus => OpusFile::read_from(&mut reader, options).ok().map(|file| chapters(file.vorbis_comments())),
		FileType::Vorbis => {
			VorbisFile::read_from(&mut reader, options).ok().map(|file| chapters(file.vorbis_comments()))
		}
		FileType::Flac => {
			FlacFile::read_from(&mut reader, options).ok().and_then(|file| file.vorbis_comments().map(chapters))
		}
		_ => None,
	}
	.unwrap_or_default()
}

/// Chapters as `FFmpeg`, yt-dlp and most taggers write them: `CHAPTER001=00:01:30.000` for the time and `CHAPTER001NAME=Title` for the title.
fn vorbis_comment_chapters<'a>(comments: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<RawChapter> {
	let mut chapters: BTreeMap<String, (Option<u64>, String)> = BTreeMap::new();
	for (key, value) in comments {
		let key = key.to_ascii_uppercase();
		let Some(rest) = key.strip_prefix("CHAPTER") else { continue };
		let (number, field) = rest.split_at(rest.bytes().take_while(u8::is_ascii_digit).count());
		if number.is_empty() {
			continue;
		}
		match field {
			"" => chapters.entry(number.to_string()).or_default().0 = chapter_time_ms(value),
			"NAME" => chapters.entry(number.to_string()).or_default().1 = value.to_string(),
			_ => {}
		}
	}
	chapters.into_values().filter_map(|(start_ms, title)| Some(RawChapter { start_ms: start_ms?, title })).collect()
}

/// `HH:MM:SS.mmm`, with the hours and the fraction optional.
fn chapter_time_ms(time: &str) -> Option<u64> {
	let time = time.trim();
	let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
	let mut parts = clock.rsplit(':').map(|part| part.parse::<u64>().ok());
	let seconds = parts.next()??;
	let minutes = parts.next()??;
	let hours = parts.next().unwrap_or(Some(0))?;
	if parts.next().is_some() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}
	let millis = format!("{fraction:0<3}")[..3].parse::<u64>().ok()?;
	let seconds = hours.checked_mul(60)?.checked_add(minutes)?.checked_mul(60)?.checked_add(seconds)?;
	seconds.checked_mul(1000)?.checked_add(millis)
}

fn chapter_title(chapter: &ChapterFrame<'_>) -> String {
	chapter
		.children
		.iter()
		.find_map(|frame| match frame {
			Frame::Text(text) if frame.id().as_str() == "TIT2" => Some(text.value.trim().to_string()),
			_ => None,
		})
		.unwrap_or_default()
}

fn build_document(
	file_path: &str,
	title: String,
	author: String,
	duration_ms: u64,
	chapters: &[NormalizedChapter],
) -> Document {
	let mut buffer = DocumentBuffer::new();
	let mut toc_items = Vec::with_capacity(chapters.len());
	let mut audio_builder = AudioTimelineBuilder::new();
	let source = audio_builder.add_source(AudioLocation::File(file_path.to_string()), Some(duration_ms));
	for chapter in chapters {
		let position = buffer.end();
		buffer.append("\n");
		buffer.add_marker(Marker::new(MarkerType::SectionBreak, position).with_text(chapter.title.clone()));
		audio_builder.add_clip(source, chapter.start_ms, chapter.end_ms, position, position + DocLen::ONE);
		toc_items.push(TocItem::new(chapter.title.clone(), chapter.start_ms.to_string(), position));
	}

	Document {
		title,
		author,
		buffer,
		toc_items,
		audio: Some(audio_builder.build()),
		audio_only: true,
		..Document::default()
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;
	use crate::parser::parse_document;

	#[test]
	fn builds_a_single_full_length_section_when_chapterless() {
		let chapters = normalize_chapters(&[], 10_000, "Book");
		let document = build_document("book.mp3", "Book".to_string(), "Author".to_string(), 10_000, &chapters);
		let audio = document.audio.as_ref().expect("audio timeline");
		assert_eq!(document.title, "Book");
		assert_eq!(document.author, "Author");
		assert_eq!(document.buffer.content, "\n");
		assert_eq!(document.toc_items.len(), 1);
		assert_eq!(document.toc_items[0].name, "Book");
		assert!(document.audio_only);
		assert_eq!(audio.sources().len(), 1);
		assert_eq!(audio.clips().len(), 1);
		assert_eq!(audio.clips()[0].clip_end_ms, 10_000);
		assert_eq!(audio.total_duration_ms(), 10_000);
		assert_eq!(audio.source(0).map(|source| &source.location), Some(&AudioLocation::File("book.mp3".to_string())));
	}

	#[test]
	fn builds_multiple_sections_from_chapters() {
		let raw = vec![
			RawChapter { start_ms: 0, title: "One".to_string() },
			RawChapter { start_ms: 4000, title: "Two".to_string() },
		];
		let chapters = normalize_chapters(&raw, 10_000, "Book");
		let document = build_document("book.mp3", "Book".to_string(), "Author".to_string(), 10_000, &chapters);
		let audio = document.audio.as_ref().expect("audio timeline");
		assert_eq!(document.toc_items.len(), 2);
		assert_eq!(document.toc_items[0].name, "One");
		assert_eq!(document.toc_items[1].offset, 1);
		assert_eq!(audio.sources().len(), 1);
		assert_eq!(audio.clips().len(), 2);
		assert_eq!(audio.clips()[0].clip_end_ms, 4000);
		assert_eq!(audio.clips()[1].clip_begin_ms, 4000);
		assert_eq!(audio.total_duration_ms(), 10_000);
	}

	/// Builds the frame in memory, so the test needs no chaptered MP3 fixture.
	#[test]
	fn chapter_title_reads_the_embedded_tit2_child_frame() {
		use lofty::{
			TextEncoding,
			id3::v2::{ChapterFrame, FrameId, FrameList, TextInformationFrame},
		};

		let title_frame = TextInformationFrame::new(FrameId::new("TIT2").unwrap(), TextEncoding::UTF8, "Introduction");
		let mut children = FrameList::new();
		children.insert(Frame::Text(title_frame));
		let titled = ChapterFrame::new("chp0", 0..5000, u32::MAX..u32::MAX, children);
		assert_eq!(chapter_title(&titled), "Introduction");

		let untitled = ChapterFrame::new("chp1", 5000..10_000, u32::MAX..u32::MAX, FrameList::new());
		assert_eq!(chapter_title(&untitled), "");
	}

	#[rstest]
	#[case("opus")]
	#[case("ogg")]
	#[case("flac")]
	fn reads_the_chapters_in_a_files_vorbis_comments(#[case] extension: &str) {
		let path = format!("{}/tests/fixtures/audio/chapters.{extension}", env!("CARGO_MANIFEST_DIR"));
		let document = parse_document(&ParserContext::new(path)).unwrap();
		assert_eq!(document.title, "Chaptered Book");
		assert_eq!(document.author, "An Author");
		let names: Vec<_> = document.toc_items.iter().map(|item| item.name.as_str()).collect();
		assert_eq!(names, ["One", "Two"]);
		let clips = document.audio.as_ref().expect("audio timeline").clips();
		assert_eq!((clips[0].clip_begin_ms, clips[0].clip_end_ms, clips[1].clip_begin_ms), (0, 1000, 1000));
		assert!((2495..2515).contains(&clips[1].clip_end_ms), "the last chapter runs to the end of the file");
	}

	#[test]
	fn pairs_chapter_times_with_names_whatever_their_case_and_order() {
		let chapters = vorbis_comment_chapters([
			("chapter002name", "Two=2"),
			("CHAPTER001", "00:00:01.5"),
			("CHAPTER002", "01:02:03.250"),
			("CHAPTER002URL", "https://example.com"),
			("CHAPTER003NAME", "No time"),
			("CHAPTER004", "nonsense"),
			("CHAPTER", "00:00:09.000"),
			("CHAPTERS", "00:00:09.000"),
			("TITLE", "Book"),
		]);
		let found: Vec<_> = chapters.iter().map(|chapter| (chapter.start_ms, chapter.title.as_str())).collect();
		assert_eq!(found, [(1500, ""), (3_723_250, "Two=2")]);
	}

	#[rstest]
	#[case("00:00:00.000", Some(0))]
	#[case("100:00:00", Some(360_000_000))]
	#[case("00:00:01.123456", Some(1123))]
	#[case("01:30", Some(90_000))]
	#[case("", None)]
	#[case("00:-1:00", None)]
	#[case("00:00:NaN", None)]
	#[case("1:2:3:4", None)]
	#[case("99999999999999999999:00:00", None)]
	fn reads_chapter_times(#[case] time: &str, #[case] expected: Option<u64>) {
		assert_eq!(chapter_time_ms(time), expected);
	}
}
