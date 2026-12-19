//! MOBI stores links and TOC targets as raw byte offsets into the decoded content rather than element ids, so they are rewritten into real anchors.
use std::{
	collections::{BTreeSet, HashMap},
	fmt::Write as _,
	str,
	sync::LazyLock,
};

use regex::Regex;

use super::{
	pictures::record_bytes,
	varint::{base32_decode, decode_vwi},
};
use crate::document::{DocPos, TocItem};

/// For NCX entries whose `#fp...` reference had no matching fragment id while the NCX was parsed.
pub(super) fn resolve_ncx_offsets(items: &mut [TocItem], id_positions: &HashMap<String, DocPos>) {
	let mut stack: Vec<&mut [TocItem]> = vec![items];
	while let Some(current) = stack.pop() {
		for item in current.iter_mut() {
			if item.offset == DocPos::ZERO && !item.reference.is_empty() {
				let key = if item.reference.starts_with('#') { &item.reference[1..] } else { &item.reference };
				if let Some(&pos) = id_positions.get(key) {
					item.offset = pos;
				}
			}
			if !item.children.is_empty() {
				stack.push(&mut item.children);
			}
		}
	}
}

pub(super) fn build_fragment_offsets(data: &[u8], records: &[usize], mobi_header: &[u8]) -> HashMap<usize, usize> {
	let mut frag_offsets = HashMap::new();
	if mobi_header.len() < 236 {
		return frag_offsets;
	}
	let frag_indx =
		u32::from_be_bytes([mobi_header[232], mobi_header[233], mobi_header[234], mobi_header[235]]) as usize;
	if frag_indx == 0xFFFF_FFFF || frag_indx >= records.len() - 1 {
		return frag_offsets;
	}
	let Some(prim_rec) = record_bytes(data, records, frag_indx) else {
		return frag_offsets;
	};
	if prim_rec.len() < 28 || &prim_rec[0..4] != b"INDX" {
		return frag_offsets;
	}
	let num_data_recs = u32::from_be_bytes([prim_rec[24], prim_rec[25], prim_rec[26], prim_rec[27]]) as usize;
	for i in 1..=num_data_recs {
		if frag_indx + i >= records.len() - 1 {
			break;
		}
		let Some(data_rec) = record_bytes(data, records, frag_indx + i) else {
			continue;
		};
		if data_rec.len() < 28 || &data_rec[0..4] != b"INDX" {
			continue;
		}
		let idxt_offset = u32::from_be_bytes([data_rec[20], data_rec[21], data_rec[22], data_rec[23]]) as usize;
		let num_entries = u32::from_be_bytes([data_rec[24], data_rec[25], data_rec[26], data_rec[27]]) as usize;
		if idxt_offset + 4 > data_rec.len() {
			continue;
		}
		let idxt = &data_rec[idxt_offset..];
		if &idxt[0..4] != b"IDXT" {
			continue;
		}
		for j in 0..num_entries {
			let entry_idx = 4 + j * 2;
			if entry_idx + 2 > idxt.len() {
				break;
			}
			let entry_offset = u16::from_be_bytes([idxt[entry_idx], idxt[entry_idx + 1]]) as usize;
			if entry_offset >= data_rec.len() {
				continue;
			}
			let mut pos = entry_offset;
			let label_len = data_rec[pos] as usize;
			pos += 1;
			if pos + label_len > data_rec.len() {
				continue;
			}
			let Ok(label_str) = str::from_utf8(&data_rec[pos..pos + label_len]) else { continue };
			let Ok(insert_offset) = label_str.parse::<usize>() else { continue };
			pos += label_len;
			if pos >= data_rec.len() {
				continue;
			}
			let control = data_rec[pos];
			pos += 1;
			if (control & 1) != 0 {
				let (_, p) = decode_vwi(data_rec, pos);
				pos = p;
			}
			if (control & 2) != 0 {
				let (_, p) = decode_vwi(data_rec, pos);
				pos = p;
			}
			if (control & 4) != 0 {
				let (fid, _) = decode_vwi(data_rec, pos);
				frag_offsets.insert(fid, insert_offset);
			}
		}
	}
	frag_offsets
}

/// How many characters apart the checkpoints of [`TextPositions`] are, trading memory against the walk from one to a position.
const CHECKPOINT_CHARS: usize = 1024;

/// Where a position in the book's raw bytes, as `filepos` counts, lands in its decoded text. A single-byte code page's accented letters and curly quotes take two or three bytes each in UTF-8, so every link and contents entry after one landed that much early.
pub(super) struct TextPositions {
	/// The byte offset of every [`CHECKPOINT_CHARS`]th character; none when each raw byte is a byte of the text already.
	checkpoints: Option<Vec<usize>>,
}

impl TextPositions {
	pub(super) fn new(text: &str, raw_len: usize) -> Self {
		if text.len() == raw_len || text.chars().count() != raw_len {
			return Self { checkpoints: None };
		}
		Self { checkpoints: Some(text.char_indices().step_by(CHECKPOINT_CHARS).map(|(at, _)| at).collect()) }
	}

	fn in_text(&self, text: &str, raw: usize) -> usize {
		let Some(checkpoints) = &self.checkpoints else { return raw };
		let Some(&from) = checkpoints.get(raw / CHECKPOINT_CHARS) else { return text.len() };
		text[from..].char_indices().nth(raw % CHECKPOINT_CHARS).map_or(text.len(), |(at, _)| from + at)
	}
}

pub(super) fn rewrite_internal_links(
	html: &str,
	positions: &TextPositions,
	frag_offsets: &HashMap<usize, usize>,
	extra_targets: &BTreeSet<usize>,
) -> String {
	static RE_LINKS: LazyLock<regex::Regex> = LazyLock::new(|| {
		Regex::new(r#"(?i)<a\b[^>]*?(?:filepos\s*=\s*['"]?(\d+)|href\s*=\s*['"]?kindle:pos:(?:fid:([0-9A-Va-v]+):)?off:([0-9A-Va-v]+))[^>]*>"#).unwrap()
	});
	let mut links: Vec<(usize, usize, usize)> = Vec::new();
	let mut targets = extra_targets.clone();
	for cap in RE_LINKS.captures_iter(html) {
		let m = cap.get(0).unwrap();
		let mut filepos = None;
		if let Some(fpos) = cap.get(1) {
			filepos = fpos.as_str().parse::<usize>().ok();
		} else if let Some(off) = cap.get(3) {
			let off_val = base32_decode(off.as_str());
			if let Some(fid) = cap.get(2) {
				let f_idx = base32_decode(fid.as_str());
				if let Some(&base_offset) = frag_offsets.get(&f_idx) {
					filepos = Some(base_offset + off_val);
				}
			} else {
				filepos = Some(off_val);
			}
		}
		if let Some(filepos) = filepos
			&& positions.in_text(html, filepos) < html.len()
		{
			links.push((m.start(), m.end(), filepos));
			targets.insert(filepos);
		}
	}
	if links.is_empty() && targets.is_empty() {
		return html.to_string();
	}
	// Inserts (kind 0) at targets and replaces (kind 1) at links; at equal positions inserts sort first so the anchor lands before the link tag.
	let mut events: Vec<(usize, u8, usize, usize)> = Vec::new();
	for &target in &targets {
		events.push((positions.in_text(html, target), 0, 0, target));
	}
	for (start, end, filepos) in &links {
		events.push((*start, 1, *end, *filepos));
	}
	events.sort_unstable_by_key(|&(pos, kind, _, _)| (pos, kind));
	let mut result = String::with_capacity(html.len() + targets.len() * 30);
	let mut pos = 0usize;
	for (event_pos, kind, end, filepos) in events {
		let mut actual_pos = snap_to_char_boundary(html, event_pos);
		if kind == 0 {
			actual_pos = snap_past_open_tag(html, actual_pos);
		}
		if actual_pos < pos {
			continue;
		}
		result.push_str(&html[pos..actual_pos]);
		if kind == 0 {
			let _ = write!(result, "<a id=\"fp{filepos:010}\"></a>");
			pos = actual_pos;
		} else {
			let _ = write!(result, "<a href=\"#fp{filepos:010}\">");
			pos = end;
		}
	}
	result.push_str(&html[pos..]);
	result
}

fn snap_to_char_boundary(s: &str, pos: usize) -> usize {
	let mut p = pos.min(s.len());
	while p > 0 && !s.is_char_boundary(p) {
		p -= 1;
	}
	p
}

fn snap_past_open_tag(html: &str, pos: usize) -> usize {
	let bytes = &html.as_bytes()[pos..];
	let next_gt = bytes.iter().position(|&b| b == b'>');
	let next_lt = bytes.iter().position(|&b| b == b'<');
	match (next_gt, next_lt) {
		(Some(gt), Some(lt)) if gt < lt => return pos + gt + 1,
		(Some(gt), None) => return pos + gt + 1,
		(Some(0), _) | (None, Some(0)) => {
			if let Some(end) = bytes.iter().position(|&b| b == b'>') {
				return pos + end + 1;
			}
		}
		_ => {}
	}
	pos
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A record offset past the end of the file, or before the record it follows, is corruption to skip rather than slice.
	#[test]
	fn a_fragment_index_with_bad_record_offsets_is_ignored() {
		let mut mobi_header = vec![0u8; 236];
		mobi_header[232..236].copy_from_slice(&1u32.to_be_bytes());
		let data = vec![0u8; 60];
		assert!(build_fragment_offsets(&data, &[0, 100, 120], &mobi_header).is_empty());
		assert!(build_fragment_offsets(&data, &[0, 50, 10], &mobi_header).is_empty());
	}

	#[test]
	fn a_filepos_counts_bytes_of_the_raw_text_not_the_decoded_one() {
		let before = [b"<a filepos=0000000045>go</a><p>".as_slice(), &[0xE9; 10], b"</p>"].concat();
		assert_eq!(before.len(), 45);
		let raw = [before, b"<p>Two</p>".to_vec()].concat();
		let html = encoding_rs::WINDOWS_1252.decode(&raw).0.into_owned();
		let rewritten =
			rewrite_internal_links(&html, &TextPositions::new(&html, raw.len()), &HashMap::new(), &BTreeSet::new());
		assert!(rewritten.ends_with("</p><a id=\"fp0000000045\"></a><p>Two</p>"), "{rewritten}");
	}
}
