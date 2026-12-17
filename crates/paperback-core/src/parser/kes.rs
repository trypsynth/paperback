//! Kurzweil 1000's books (.kes): an OLE compound file holding each scanned page as a `Page N` storage, whose `RTF Text` stream is the page's recognised text, and a `File Data` value stream with the book's page order, its bookmarks, which nest like a table of contents, the reader's text notes and links, and where reading left off.
//!
//! Worked out from books saved by versions 6 to 14: Kurzweil 1000's own manuals, which ship as `.kes`, a reader's scanned book, and books saved from version 14 after making each of these in it.

use std::{
	collections::{HashMap, HashSet},
	fs,
	io::{Cursor, Read, Seek},
};

use anyhow::{Context, Result};
use cfb::CompoundFile;

use crate::{
	document::{DocLen, DocPos, Document, DocumentBuffer, Marker, MarkerType, ParserContext, TocItem},
	parser::{
		Parser, add_toc_heading_markers, align_toc_to_title_lines, rtf::rtf_to_buffer,
		util::path::extract_title_from_path,
	},
	t,
};

pub struct KesParser;

const VALUE_STREAM_MAGIC: &[u8] = b"KESI Value Stream 1.0\0";
const VT_I4: u16 = 3;
const VT_STRING: u16 = 8;

#[derive(Debug, PartialEq)]
enum Value {
	Int(i64),
	Text(String),
}

/// A `KESI Value Stream`: after its magic, each value is its name (a u16 length counting the nul, then the bytes), a u16 type, then the value: an i32, or for a string a u32 length counting the nul and the bytes.
fn read_values(data: &[u8]) -> HashMap<String, Value> {
	let mut values = HashMap::new();
	let Some(mut rest) = data.strip_prefix(VALUE_STREAM_MAGIC) else { return values };
	let mut take = |count: usize| -> Option<&[u8]> {
		let (taken, remaining) = rest.split_at_checked(count)?;
		rest = remaining;
		Some(taken)
	};
	let u16_at = |bytes: &[u8]| u16::from_le_bytes([bytes[0], bytes[1]]);
	while let Some(name_length) = take(2).map(u16_at) {
		let Some(name) = take(usize::from(name_length)) else { break };
		let name = decode(name);
		let Some(kind) = take(2).map(u16_at) else { break };
		let value = match kind {
			VT_I4 => {
				let Some(bytes) = take(4) else { break };
				Value::Int(i64::from(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])))
			}
			VT_STRING => {
				let Some(length) = take(4).map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
				else {
					break;
				};
				let Some(bytes) = usize::try_from(length).ok().and_then(&mut take) else { break };
				Value::Text(decode(bytes))
			}
			_ => {
				// No sample has shown another type, and its size is unknown, so nothing after it can be read.
				tracing::warn!(kind, name, "unknown kes value type, ignoring the rest of the value stream");
				break;
			}
		};
		values.insert(name, value);
	}
	values
}

/// Kurzweil 1000 is an ANSI Windows program, and writes its strings nul-terminated.
fn decode(bytes: &[u8]) -> String {
	let bytes = bytes.split(|&byte| byte == 0).next().unwrap_or_default();
	encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes).0.into_owned()
}

#[derive(Debug, PartialEq)]
struct Bookmark {
	name: String,
	/// 0 for a top-level entry.
	level: usize,
	/// The id of its page: page id `n` is the `Page n+1` storage.
	page: i64,
	/// Characters into the page's text.
	position: i64,
}

/// Kurzweil 1000's own bookmark for where reading left off, named `* ""` or `*7;1* ""` rather than by the reader.
fn is_reading_place(description: &str) -> bool {
	let description = description.trim();
	description.starts_with('*') && description.ends_with("\"\"")
}

/// A bookmark's description starts with `ESC a <level>` when it nests under the one before it, and versions 9 to 11 also put a BEL before some; neither is part of the name.
fn parse_description(description: &str) -> Option<(String, usize)> {
	let (rest, level) = strip_codes(description);
	if is_reading_place(rest) {
		return None;
	}
	let name = rest.split_whitespace().collect::<Vec<_>>().join(" ");
	(!name.is_empty()).then_some((name, level))
}

/// The description after its leading codes, and the level they give.
fn strip_codes(description: &str) -> (&str, usize) {
	let mut level = 0;
	let mut rest = description;
	loop {
		// The level is one digit, and the entry's own text can start with digits right after it, as `ESC a 1` then "1.1 Terminology".
		if let Some(after) = rest.strip_prefix("\u{1b}a") {
			let mut chars = after.chars();
			if let Some(digit) = chars.next().and_then(|digit| digit.to_digit(10)) {
				level += digit as usize;
				rest = chars.as_str();
			} else {
				level += 1;
				rest = after;
			}
		} else if let Some(after) = rest.strip_prefix(|c: char| c.is_control()) {
			rest = after;
		} else {
			break;
		}
	}
	(rest, level)
}

/// Where reading left off, as a page id and characters into the page: the start of the sentence the cursor was in. Kurzweil 1000 keeps it as bookmark 0, and appends each move to the end of the value stream, so the last value read, which is the one kept, is the latest.
fn reading_position(values: &HashMap<String, Value>) -> Option<(i64, i64)> {
	let Some(Value::Text(description)) = values.get("Bookmark 0 Description") else { return None };
	// Version 9 gave it a level too, as `ESC a 2` then `* ""`.
	if !is_reading_place(strip_codes(description).0) {
		return None;
	}
	let int = |key: &str| match values.get(key) {
		Some(Value::Int(value)) => Some(*value),
		_ => None,
	};
	let page = int("Bookmark 0 Page Num").filter(|&page| page >= 0)?;
	Some((page, int("Bookmark 0 Position").unwrap_or(0).max(0)))
}

/// Where a position Kurzweil 1000 gives falls in the page's text. It counts the text as Kurzweil shows it, where each line ends in CR LF, two characters to the text's one, and the page starts with the breaks of any empty paragraphs before its first words, which the text trims off as `lead`.
fn page_offset(page: &str, lead: &str, position: usize) -> usize {
	let width = |c: char| if c == '\n' { 2 } else { 1 };
	let mut counted: usize = lead.chars().map(width).sum();
	for (index, c) in page.chars().enumerate() {
		if counted >= position {
			return index;
		}
		counted += width(c);
	}
	page.chars().count()
}

/// The start of the word a position falls in, so reading resumes on a whole word wherever the count lands.
fn word_start(page: &str, position: usize) -> usize {
	let chars: Vec<char> = page.chars().collect();
	let position = position.min(chars.len());
	chars[..position].iter().rposition(|c| c.is_whitespace()).map_or(0, |space| space + 1)
}

fn bookmarks(values: &HashMap<String, Value>) -> Vec<Bookmark> {
	let count = match values.get("Num Bookmarks") {
		Some(Value::Int(count)) => usize::try_from(*count).unwrap_or(0),
		_ => 0,
	};
	let int = |key: String| match values.get(&key) {
		Some(Value::Int(value)) => Some(*value),
		_ => None,
	};
	// Numbered from 1, after Kurzweil's own bookmark 0. One deleted can stay in the value stream past the count, as "Baud Rate: Try 38,400." does in the version 6 guide, so the count is where they stop.
	let mut bookmarks: Vec<Bookmark> = (0..=count.min(100_000))
		.filter_map(|index| {
			let Some(Value::Text(description)) = values.get(&format!("Bookmark {index} Description")) else {
				return None;
			};
			let (name, level) = parse_description(description)?;
			let page = int(format!("Bookmark {index} Page Num"))?;
			let position = int(format!("Bookmark {index} Position")).unwrap_or(0).max(0);
			Some(Bookmark { name, level, page, position })
		})
		.collect();
	// Numbered in the order they were made, which is not the order they come in the book.
	bookmarks.sort_by_key(|bookmark| (bookmark.page, bookmark.position));
	bookmarks
}

/// A text note the reader made, on the word the cursor was on.
struct TextNote {
	text: String,
	page: i64,
	position: i64,
}

/// Numbered from 1 up to `Num TextNotes`, past which any are deleted ones; 0 is read too, in case a version counts from there. A voice note is a recording, with nothing to read, so only text notes are kept.
fn text_notes(values: &HashMap<String, Value>) -> Vec<TextNote> {
	let int = |key: String| match values.get(&key) {
		Some(Value::Int(value)) => Some(*value),
		_ => None,
	};
	let count = int("Num TextNotes".into()).and_then(|count| usize::try_from(count).ok()).unwrap_or(0);
	(0..=count.min(100_000))
		.filter_map(|index| {
			let Some(Value::Text(text)) = values.get(&format!("TextNote {index} Description")) else { return None };
			let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
			if text.is_empty() {
				return None;
			}
			let page = int(format!("TextNote {index} Page Num"))?;
			let position = int(format!("TextNote {index} Position")).unwrap_or(0).max(0);
			Some(TextNote { text, page, position })
		})
		.collect()
}

/// A place in the book: a page id and characters into the page, counted as Kurzweil 1000 counts.
type Place = (i64, i64);

/// A link the reader made, on the words it was made on (its description), going to the place one of the book's link destinations names (`#name`) or to an address outside the book.
struct Link {
	text: String,
	place: Place,
	target: LinkTarget,
}

enum LinkTarget {
	Inside(String),
	Outside(String),
}

/// Kurzweil 1000 keeps links as `LinkSource N`, where each was made, and `LinkDest N`, where they go, each numbered from 1 and found by name.
fn links(values: &HashMap<String, Value>) -> (Vec<Link>, HashMap<String, Place>) {
	let int = |key: String| match values.get(&key) {
		Some(Value::Int(value)) => Some(*value),
		_ => None,
	};
	let text = |key: String| match values.get(&key) {
		Some(Value::Text(value)) => Some(value.as_str()),
		_ => None,
	};
	let place = |kind: &str, index: usize| {
		Some((int(format!("{kind} {index} Page Num"))?, int(format!("{kind} {index} Position")).unwrap_or(0).max(0)))
	};
	let numbered = |key: &str| {
		let count = int(key.into()).and_then(|count| usize::try_from(count).ok()).unwrap_or(0);
		0..=count.min(100_000)
	};
	let destinations = numbered("Num LinkDests")
		.filter_map(|index| {
			Some((text(format!("LinkDest {index} Description"))?.to_string(), place("LinkDest", index)?))
		})
		.collect();
	let sources = numbered("Num LinkSources")
		.filter_map(|index| {
			let destination = text(format!("LinkSource {index} Destination"))?.trim();
			let target = match destination.strip_prefix('#') {
				Some(name) => LinkTarget::Inside(name.to_string()),
				None => LinkTarget::Outside(web_address(destination)?),
			};
			let text = text(format!("LinkSource {index} Description")).unwrap_or_default();
			Some(Link {
				text: text.split_whitespace().collect::<Vec<_>>().join(" "),
				place: place("LinkSource", index)?,
				target,
			})
		})
		.collect();
	(sources, destinations)
}

/// An address outside the book that a link can open: a web or mail address, given its scheme when it starts at `www.`. Anything else, such as a path to another book, has nowhere to go here.
fn web_address(destination: &str) -> Option<String> {
	let lower = destination.to_ascii_lowercase();
	if ["http://", "https://", "mailto:"].iter().any(|scheme| lower.starts_with(scheme)) {
		Some(destination.to_string())
	} else if lower.starts_with("www.") {
		Some(format!("https://{destination}"))
	} else {
		if !destination.is_empty() {
			tracing::debug!(destination, "kes link goes somewhere outside the book that is not a web address");
		}
		None
	}
}

/// How much of a page a link covers from its start: its words when they are there, which they are unless the page changed after, and otherwise the word it starts on.
fn link_len(page: &str, at: usize, text: &str) -> usize {
	let rest: String = page.chars().skip(at).collect();
	let squeezed = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
	let words = text.split_whitespace().count();
	let covered: usize = rest
		.split_inclusive(char::is_whitespace)
		.scan(0, |seen, piece| {
			let counts = !piece.trim().is_empty();
			if *seen >= words.max(1) && counts {
				return None;
			}
			*seen += usize::from(counts);
			Some(piece.chars().count())
		})
		.sum();
	let span: String = rest.chars().take(covered).collect();
	if words > 0 && squeezed(&span).eq_ignore_ascii_case(&squeezed(text)) {
		span.trim_end().chars().count()
	} else {
		rest.chars().take_while(|c| !c.is_whitespace()).count()
	}
}

/// Notes go after the text, as other formats' notes and comments do, each a link back to the word it was made on.
fn write_notes(buffer: &mut DocumentBuffer, id_positions: &mut HashMap<String, DocPos>, notes: Vec<(DocPos, String)>) {
	if notes.is_empty() {
		return;
	}
	if !buffer.is_empty() {
		buffer.append("\n");
	}
	// TRANSLATORS: Heading over the footnotes and endnotes of a document, written after its text
	let heading = t("Notes");
	let heading_offset = buffer.end();
	buffer.append(&heading);
	buffer.append("\n");
	buffer.add_marker(Marker::new(MarkerType::Heading1, heading_offset).with_text(heading).with_level(1));
	for (index, (position, text)) in notes.into_iter().enumerate() {
		let key = format!("note-{}", index + 1);
		id_positions.insert(key.clone(), position);
		let offset = buffer.end();
		buffer.append(&text);
		buffer.append("\n");
		buffer.add_marker(Marker::new(MarkerType::Link, offset).with_text(text).with_reference(format!("#{key}")));
	}
}

/// Each bookmark goes under the nearest one before it of a lower level, so a level that skips one still lands somewhere.
fn toc_items(bookmarks: &[(Bookmark, DocPos)]) -> Vec<TocItem> {
	let mut roots: Vec<TocItem> = Vec::new();
	let mut open: Vec<(usize, Vec<usize>)> = Vec::new();
	for (bookmark, position) in bookmarks {
		while open.last().is_some_and(|(level, _)| *level >= bookmark.level) {
			open.pop();
		}
		let item = TocItem::new(bookmark.name.clone(), String::new(), *position);
		let path = open.last().map(|(_, path)| path.clone()).unwrap_or_default();
		let mut siblings = &mut roots;
		for &index in &path {
			siblings = &mut siblings[index].children;
		}
		siblings.push(item);
		let mut own_path = path;
		own_path.push(siblings.len() - 1);
		open.push((bookmark.level, own_path));
	}
	roots
}

fn read_stream<F: Read + Seek>(compound: &mut CompoundFile<F>, path: &str) -> Option<Vec<u8>> {
	let mut stream = compound.open_stream(path).ok()?;
	let mut data = Vec::new();
	stream.read_to_end(&mut data).ok()?;
	Some(data)
}

/// Kurzweil 1000 writes control words of its own in capitals, such as `\ATXnt100000 T\ATXnt0 able` around a drop cap. RTF's control words are lowercase, and the lexer drops a capitalised one along with the text up to the next backslash, the "Table" of "Table of Contents" there; lowercased, it's an unknown word like any other and the text stays.
fn lowercase_control_words(rtf: &mut [u8]) {
	let mut index = 0;
	while index < rtf.len() {
		if rtf[index] != b'\\' {
			index += 1;
			continue;
		}
		let Some(&next) = rtf.get(index + 1) else { break };
		if next == b'\\' {
			index += 2;
			continue;
		}
		let name_end = rtf[index + 1..]
			.iter()
			.position(|byte| !byte.is_ascii_alphabetic())
			.map_or(rtf.len(), |end| index + 1 + end);
		if next.is_ascii_uppercase() {
			rtf[index + 1..name_end].make_ascii_lowercase();
		}
		index = name_end.max(index + 2);
	}
}

/// Kurzweil 1000 writes the root entry's mini stream length as the bytes in use, where the format wants it rounded up to the 64-byte mini sector, as Windows' own reader takes it. The `cfb` crate refuses such a file, so the length is rounded up; a sector is a whole number of mini sectors, so no read passes what the file allocated.
fn round_up_mini_stream_length(bytes: &mut [u8]) -> Option<()> {
	let u32_at = |bytes: &[u8], at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
	let sector_shift = u16::from_le_bytes(bytes.get(0x1E..0x20)?.try_into().ok()?);
	if !matches!(sector_shift, 9 | 12) {
		return None;
	}
	let sector_len = 1usize << sector_shift;
	let first_directory_sector = usize::try_from(u32_at(bytes, 0x30)?).ok()?;
	// The header fills sector -1, and the root is the first directory entry; its length is at 0x78, of which version 3 files use the low 32 bits.
	let length_at = first_directory_sector.checked_add(1)?.checked_mul(sector_len)?.checked_add(0x78)?;
	let length = u32_at(bytes, length_at)?;
	let rounded = length.checked_next_multiple_of(64)?;
	bytes.get_mut(length_at..length_at + 4)?.copy_from_slice(&rounded.to_le_bytes());
	Some(())
}

fn open_book(path: &str) -> Result<CompoundFile<Cursor<Vec<u8>>>> {
	let mut bytes = fs::read(path).with_context(|| format!("Failed to open KES file '{path}'"))?;
	match CompoundFile::open(Cursor::new(bytes.clone())) {
		Ok(compound) => Ok(compound),
		Err(error) => {
			tracing::debug!(path, error = %error, "kes compound file refused, retrying with its mini stream length rounded up");
			round_up_mini_stream_length(&mut bytes).ok_or(error).and_then(|()| CompoundFile::open(Cursor::new(bytes)))
		}
	}
	.with_context(|| format!("Not a Kurzweil 1000 book: '{path}'"))
}

/// The book's pages in reading order, as page ids and storage names. Each section lists its pages' ids, in the order they are read, which is not their order by id once pages are moved or inserted after scanning; a page no section lists goes after the rest, so no text is lost.
fn page_order(values: &HashMap<String, Value>, storages: &HashMap<u64, String>) -> Vec<(u64, String)> {
	let sections = match values.get("Main Section Count") {
		Some(Value::Int(count)) => usize::try_from(*count).unwrap_or(1).clamp(1, 10_000),
		_ => 1,
	};
	let mut seen = HashSet::new();
	let mut order = Vec::with_capacity(storages.len());
	for section in 0..sections {
		let Some(Value::Text(pages)) = values.get(&format!("Section {section} Pages")) else { continue };
		for id in pages.split(';').filter_map(|id| id.trim().parse::<u64>().ok()) {
			if let Some(name) = storages.get(&id)
				&& seen.insert(id)
			{
				order.push((id, name.clone()));
			}
		}
	}
	let mut rest: Vec<_> =
		storages.iter().filter(|(id, _)| !seen.contains(id)).map(|(id, name)| (*id, name.clone())).collect();
	rest.sort_unstable();
	order.extend(rest);
	order
}

/// A page's text, from its RTF or, failing that, its plain text, and the whitespace trimmed off its start; a page that was only a picture has neither.
fn page_text<F: Read + Seek>(compound: &mut CompoundFile<F>, page: &str) -> (DocumentBuffer, String) {
	if let Some(mut rtf) = read_stream(compound, &format!("/{page}/RTF Text")) {
		lowercase_control_words(&mut rtf);
		match rtf_to_buffer(&rtf) {
			// An empty or blank RTF stream reads without error and has nothing to say, where the plain text may still have the page.
			Ok(text) if !text.buffer.content.is_empty() => return (text.buffer, text.lead),
			Ok(_) => tracing::debug!(page, "kes page rtf has no text, trying its plain text"),
			Err(error) => tracing::warn!(page, error = %error, "unreadable kes page rtf, trying its plain text"),
		}
	}
	read_stream(compound, &format!("/{page}/ASCII Text"))
		.map(|text| {
			let text = decode(&text).replace("\r\n", "\n");
			let lead = text[..text.len() - text.trim_start().len()].to_string();
			(DocumentBuffer::with_content(text.trim().to_string()), lead)
		})
		.unwrap_or_default()
}

/// Enough of a bookmark's name to find it by; the rest of a long one is likelier to differ from the page through a recognition error.
const SNAP_CHARS: usize = 24;

/// Where in its page, in characters, a bookmark points. Its stored position, once counted as Kurzweil counts, is the start of the sentence it was made in, which need not be where its name is, and goes stale when the page is edited after the bookmark is made: in one manual three bookmarks share a position hundreds of characters from all three headings. The page itself is reliable, so it goes to the place on the page its name is nearest the position, ignoring spacing and case, and failing that to the start of the line its position is in.
fn locate(page: &str, name: &str, position: usize) -> usize {
	let chars: Vec<char> = page.chars().collect();
	let position = position.min(chars.len());
	let squeeze = |text: &mut dyn Iterator<Item = (usize, char)>| -> Vec<(usize, char)> {
		text.filter(|(_, c)| !c.is_whitespace()).flat_map(|(at, c)| c.to_lowercase().map(move |c| (at, c))).collect()
	};
	let squeezed_page = squeeze(&mut chars.iter().copied().enumerate());
	let wanted: Vec<char> =
		squeeze(&mut name.chars().enumerate()).into_iter().map(|(_, c)| c).take(SNAP_CHARS).collect();
	if !wanted.is_empty() {
		let found = squeezed_page
			.windows(wanted.len())
			.filter(|window| window.iter().map(|(_, c)| *c).eq(wanted.iter().copied()))
			.map(|window| window[0].0)
			.min_by_key(|&at| at.abs_diff(position));
		if let Some(at) = found {
			return at;
		}
	}
	chars[..position].iter().rposition(|&c| c == '\n').map_or(0, |newline| newline + 1)
}

impl Parser for KesParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing kes document");
		let mut compound = open_book(&context.file_path)?;
		let values = read_stream(&mut compound, "/File Data").map(|data| read_values(&data)).unwrap_or_default();
		let storages: HashMap<u64, String> = compound
			.read_root_storage()
			.filter(cfb::Entry::is_storage)
			.filter_map(|entry| {
				let number: u64 = entry.name().strip_prefix("Page ")?.trim().parse().ok()?;
				Some((number.checked_sub(1)?, entry.name().to_string()))
			})
			.collect();
		// A new document Kurzweil 1000 saved before anything was scanned into it has its values and no pages.
		anyhow::ensure!(
			!storages.is_empty() || !values.is_empty(),
			"Not a Kurzweil 1000 book, as it has neither pages nor book data: '{}'",
			context.file_path
		);
		let pages = page_order(&values, &storages);
		let mut buffer = DocumentBuffer::new();
		// Each page's start, text and trimmed lead, by page id, which is what a bookmark names its page by.
		let mut page_texts: HashMap<u64, (DocPos, String, String)> = HashMap::with_capacity(pages.len());
		for (index, (id, name)) in pages.iter().enumerate() {
			// Every page after the first gets its own line, even after a page of only a picture, so each page marker has a place of its own.
			if index > 0 {
				buffer.append("\n");
			}
			let start = buffer.end();
			buffer.add_marker(Marker::new(MarkerType::PageBreak, start).with_text(format!("Page {}", index + 1)));
			let (page, lead) = page_text(&mut compound, name);
			buffer.append(&page.content);
			let page_end = page.end();
			// A marker the RTF reader left in the whitespace it trimmed off the end would land on the next page.
			for marker in page
				.markers
				.into_iter()
				.filter(|marker| marker.mtype != MarkerType::PageBreak && marker.position <= page_end)
			{
				// A span closed after the page's trailing whitespace, which the RTF reader trims, would run on into the next page.
				let length = marker.length.min(page_end.since(marker.position.min(page_end)));
				buffer.add_marker(
					Marker::new(marker.mtype, start + marker.position.from_start())
						.with_text(marker.text)
						.with_reference(marker.reference)
						.with_length(length)
						.with_level(marker.level),
				);
			}
			page_texts.insert(*id, (start, page.content, lead));
		}
		let page_text = |id: i64| u64::try_from(id).ok().and_then(|id| page_texts.get(&id));
		let mut bookmarks: Vec<(Bookmark, DocPos)> = bookmarks(&values)
			.into_iter()
			.filter_map(|bookmark| {
				// A bookmark on a page since deleted has nowhere to go.
				let Some((start, text, lead)) = page_text(bookmark.page) else {
					tracing::debug!(name = bookmark.name, page = bookmark.page, "kes bookmark is on a missing page");
					return None;
				};
				let offset = page_offset(text, lead, usize::try_from(bookmark.position).unwrap_or(0));
				let position = *start + DocLen::from_raw(locate(text, &bookmark.name, offset));
				Some((bookmark, position))
			})
			.collect();
		// Pages moved after scanning put bookmarks out of order by page id; stable, so two at one place keep theirs.
		bookmarks.sort_by_key(|(_, position)| *position);
		let mut toc = toc_items(&bookmarks);
		// Scanned pages carry no headings of their own, so the bookmarks give heading navigation too.
		align_toc_to_title_lines(&buffer, &mut toc);
		add_toc_heading_markers(&mut buffer, &toc);
		let at_word = |page: i64, offset: i64| {
			let (start, text, lead) = page_text(page)?;
			let offset = page_offset(text, lead, usize::try_from(offset).unwrap_or(0));
			Some(*start + DocLen::from_raw(word_start(text, offset)))
		};
		let start_position =
			reading_position(&values).and_then(|(page, offset)| at_word(page, offset)).filter(|&at| at > DocPos::ZERO);
		let mut notes: Vec<(DocPos, String)> = text_notes(&values)
			.into_iter()
			.filter_map(|note| Some((at_word(note.page, note.position)?, note.text)))
			.collect();
		notes.sort_by_key(|(position, _)| *position);
		let mut id_positions = HashMap::new();
		let (links, destinations) = links(&values);
		let at_place = |(page, offset): Place| {
			let (start, text, lead) = page_text(page)?;
			let offset = page_offset(text, lead, usize::try_from(offset).unwrap_or(0));
			Some((*start + DocLen::from_raw(offset), text, offset))
		};
		for (name, place) in destinations {
			if let Some((position, _, _)) = at_place(place) {
				id_positions.insert(format!("link-{name}"), position);
			}
		}
		for link in links {
			let reference = match link.target {
				LinkTarget::Inside(name) if id_positions.contains_key(&format!("link-{name}")) => {
					format!("#link-{name}")
				}
				LinkTarget::Inside(name) => {
					tracing::debug!(name, "kes link goes to a destination the book no longer has");
					continue;
				}
				LinkTarget::Outside(address) => address,
			};
			let Some((position, text, offset)) = at_place(link.place) else { continue };
			let length = link_len(text, offset, &link.text);
			if length == 0 {
				continue;
			}
			let covered: String = text.chars().skip(offset).take(length).collect();
			buffer.add_marker(
				Marker::new(MarkerType::Link, position)
					.with_text(covered)
					.with_reference(reference)
					.with_length(DocLen::from_raw(length)),
			);
		}
		write_notes(&mut buffer, &mut id_positions, notes);
		let mut document = Document::new().with_title(extract_title_from_path(&context.file_path));
		document.toc_items = toc;
		document.start_position = start_position;
		document.id_positions = id_positions;
		document.set_buffer(buffer);
		tracing::debug!(path = %context.file_path, pages = pages.len(), "parsed kes document successfully");
		Ok(document)
	}
}

#[cfg(test)]
mod tests;
