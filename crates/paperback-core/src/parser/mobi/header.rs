use std::collections::HashMap;

use anyhow::Result;

use crate::{parser::drm_protected, t};

/// `rec0` is an owned copy, at most a few KB, so this does not borrow the file's raw bytes.
pub(super) struct MobiHeader {
	pub rec0: Vec<u8>,
	pub record_offsets: Vec<usize>,
	pub header_offset: usize,
	pub header_length: usize,
	pub text_encoding: u32,
	pub compression: u16,
	pub first_content_record: usize,
	pub last_content_record: usize,
	pub extra_data_flags: u32,
	pub fdst_html_end: Option<usize>,
	pub document_title: String,
	pub is_kf8: bool,
	/// Plain text rather than HTML.
	pub is_palmdoc: bool,
}

impl MobiHeader {
	pub fn mobi_header(&self) -> &[u8] {
		&self.rec0[self.header_offset..]
	}
}

pub(super) fn parse_header(data: &[u8], title_bytes: &[u8]) -> Result<MobiHeader> {
	let num_records = u16::from_be_bytes([data[76], data[77]]) as usize;
	let mut record_offsets = Vec::new();
	for i in 0..num_records {
		let start = 78 + i * 8;
		if start + 4 > data.len() {
			tracing::warn!(record_index = i, "mobi record offset table is truncated");
			// TRANSLATORS: Error shown when a MOBI file's record offset table is truncated/corrupt
			anyhow::bail!(t("Invalid record offsets"));
		}
		let offset = u32::from_be_bytes([data[start], data[start + 1], data[start + 2], data[start + 3]]) as usize;
		record_offsets.push(offset);
	}
	if record_offsets.is_empty() {
		tracing::warn!("mobi file has no records");
		// TRANSLATORS: Error shown when a MOBI file has no records
		anyhow::bail!(t("No records found"));
	}
	let rec0_offset = record_offsets[0];
	let rec1_offset = if record_offsets.len() > 1 { record_offsets[1] } else { data.len() };
	if rec1_offset <= rec0_offset || rec1_offset > data.len() {
		tracing::warn!(rec0_offset, rec1_offset, "mobi record 0 has an invalid offset range");
		// TRANSLATORS: Error shown when a MOBI file's first record has an invalid offset range
		anyhow::bail!(t("Invalid Record 0 offsets"));
	}
	let rec0 = data[rec0_offset..rec1_offset].to_vec();
	if rec0.len() < 16 {
		tracing::warn!(len = rec0.len(), "mobi record 0 is too small to be valid");
		// TRANSLATORS: Error shown when a MOBI file's first record is too small to be valid
		anyhow::bail!(t("Invalid Record 0"));
	}
	let compression = u16::from_be_bytes([rec0[0], rec0[1]]);
	tracing::debug!(compression, "detected mobi compression mode");
	// PalmDOC, which Mobipocket grew out of, stops after record 0's first 16 bytes: no MOBI header follows, and its text is plain rather than HTML.
	if data.get(60..68) == Some(b"TEXtREAd".as_slice()) && rec0.get(16..20) != Some(b"MOBI".as_slice()) {
		return palmdoc_header(rec0, record_offsets, compression, title_bytes);
	}
	let mobi_header_offset = 16;
	if mobi_header_offset + 16 > rec0.len() {
		tracing::warn!("mobi record 0 is missing the mobi header");
		// TRANSLATORS: Error shown when a MOBI file is missing its MOBI header
		anyhow::bail!(t("No MOBI header"));
	}
	if &rec0[mobi_header_offset..mobi_header_offset + 4] != b"MOBI" {
		tracing::warn!("mobi header signature does not match the expected identifier");
		// TRANSLATORS: Error shown when a MOBI file's header signature doesn't match the expected "MOBI" identifier
		anyhow::bail!(t("Invalid MOBI identifier"));
	}
	// Record 0's bytes 12 and 13 say how the text is encrypted: 1 and 2 are Mobipocket's DRM, which Kindle books bought from Amazon use. PalmDOC keeps a reading position there instead, so this is only read once the MOBI header is found.
	let encryption = u16::from_be_bytes([rec0[12], rec0[13]]);
	if encryption != 0 {
		tracing::warn!(encryption, "mobi book is encrypted with DRM");
		return Err(drm_protected());
	}
	let header_length = u32::from_be_bytes([
		rec0[mobi_header_offset + 4],
		rec0[mobi_header_offset + 5],
		rec0[mobi_header_offset + 6],
		rec0[mobi_header_offset + 7],
	]) as usize;
	let text_encoding = u32::from_be_bytes([
		rec0[mobi_header_offset + 12],
		rec0[mobi_header_offset + 13],
		rec0[mobi_header_offset + 14],
		rec0[mobi_header_offset + 15],
	]);
	let (name_offset, name_length) = if header_length >= 76 && mobi_header_offset + 76 <= rec0.len() {
		let name_offset = u32::from_be_bytes([
			rec0[mobi_header_offset + 68],
			rec0[mobi_header_offset + 69],
			rec0[mobi_header_offset + 70],
			rec0[mobi_header_offset + 71],
		]) as usize;
		let name_length = u32::from_be_bytes([
			rec0[mobi_header_offset + 72],
			rec0[mobi_header_offset + 73],
			rec0[mobi_header_offset + 74],
			rec0[mobi_header_offset + 75],
		]) as usize;
		(name_offset, name_length)
	} else {
		(0, 0)
	};
	let first_content_record = 1;
	let mut last_content_record = num_records.saturating_sub(1);
	if rec0.len() >= 10 {
		let text_record_count = u16::from_be_bytes([rec0[8], rec0[9]]) as usize;
		if text_record_count > 0 {
			last_content_record = text_record_count;
		}
	}
	if last_content_record >= num_records || first_content_record > last_content_record {
		tracing::warn!(first_content_record, last_content_record, num_records, "mobi content record range is invalid");
		// TRANSLATORS: Error shown when a MOBI file's content record range is invalid
		anyhow::bail!(t("Invalid content record range"));
	}
	let mut document_title = if name_offset > 0
		&& name_length > 0
		&& name_offset.checked_add(name_length).is_some_and(|end| end <= rec0.len())
	{
		tracing::debug!("using exth name offset for document title");
		String::from_utf8_lossy(&rec0[name_offset..name_offset + name_length]).into_owned()
	} else {
		tracing::debug!("using raw header title field for document title");
		String::from_utf8_lossy(title_bytes).into_owned()
	};
	document_title = document_title.replace('\0', "").trim().replace('_', " ");
	let mut extra_data_flags = 0u32;
	// The trailing-data flags are a fixed 2-byte field at record-0 offset 0xF2 in every MOBI version, 226 bytes into the MOBI header, which starts at offset 16.
	if rec0.len() >= mobi_header_offset + 228 {
		let mobi_header = &rec0[mobi_header_offset..];
		extra_data_flags = u32::from(u16::from_be_bytes([mobi_header[226], mobi_header[227]]));
		if extra_data_flags == 0xFFFF_FFFF {
			extra_data_flags = 0;
		}
	}
	let mut fdst_html_end = None;
	if rec0.len() >= mobi_header_offset + 180 {
		let mobi_header = &rec0[mobi_header_offset..];
		let fdst_idx =
			u32::from_be_bytes([mobi_header[176], mobi_header[177], mobi_header[178], mobi_header[179]]) as usize;
		if fdst_idx != 0xFFFF_FFFF && fdst_idx < num_records {
			let start = record_offsets[fdst_idx];
			let end = if fdst_idx + 1 < num_records { record_offsets[fdst_idx + 1] } else { data.len() };
			if start < end && end <= data.len() {
				let fdst_rec = &data[start..end];
				if fdst_rec.starts_with(b"FDST") && fdst_rec.len() >= 20 {
					let html_flow_end =
						u32::from_be_bytes([fdst_rec[16], fdst_rec[17], fdst_rec[18], fdst_rec[19]]) as usize;
					fdst_html_end = Some(html_flow_end);
				} else {
					tracing::debug!("fdst record does not start with fdst signature, skipping html end truncation");
				}
			} else {
				tracing::debug!("fdst record offset is out of range, skipping html end truncation");
			}
		} else if fdst_idx != 0xFFFF_FFFF {
			tracing::debug!(fdst_idx, num_records, "fdst index is out of range, skipping html end truncation");
		}
	}
	let is_kf8 = {
		let mobi_header = &rec0[mobi_header_offset..];
		let mobi_version = if mobi_header.len() >= 24 {
			u32::from_be_bytes([mobi_header[20], mobi_header[21], mobi_header[22], mobi_header[23]])
		} else {
			0
		};
		mobi_version == 8
	};
	tracing::debug!(is_kf8, "detected mobi format version");
	Ok(MobiHeader {
		rec0,
		record_offsets,
		header_offset: mobi_header_offset,
		header_length,
		text_encoding,
		compression,
		first_content_record,
		last_content_record,
		extra_data_flags,
		fdst_html_end,
		document_title,
		is_kf8,
		is_palmdoc: false,
	})
}

fn palmdoc_header(
	rec0: Vec<u8>,
	record_offsets: Vec<usize>,
	compression: u16,
	title_bytes: &[u8],
) -> Result<MobiHeader> {
	let text_record_count = usize::from(u16::from_be_bytes([rec0[8], rec0[9]]));
	if text_record_count == 0 || text_record_count >= record_offsets.len() {
		tracing::warn!(text_record_count, records = record_offsets.len(), "palmdoc text record count is invalid");
		anyhow::bail!(t("Invalid content record range"));
	}
	let document_title = String::from_utf8_lossy(title_bytes).replace('\0', "").trim().replace('_', " ");
	// Whatever follows the 16 bytes in some of these files isn't a MOBI header, so none is offered to the readers that look in one.
	let header_offset = rec0.len();
	Ok(MobiHeader {
		rec0,
		record_offsets,
		header_offset,
		header_length: 0,
		text_encoding: 1252,
		compression,
		first_content_record: 1,
		last_content_record: text_record_count,
		extra_data_flags: 0,
		fdst_html_end: None,
		document_title,
		is_kf8: false,
		is_palmdoc: true,
	})
}

pub(super) fn parse_exth(header: &MobiHeader) -> (HashMap<u32, Vec<u8>>, Option<String>, Option<String>) {
	let mut exth_map = HashMap::new();
	let mut author = None;
	let mut title = None;
	let rec0 = &header.rec0;
	// Lengths come from the file, and on 32-bit Android a sum of them can wrap past a bounds check.
	let exth_offset = header.header_offset.saturating_add(header.header_length);
	if rec0.len() >= 12 && exth_offset <= rec0.len() - 12 && &rec0[exth_offset..exth_offset + 4] == b"EXTH" {
		let exth_num_records = u32::from_be_bytes([
			rec0[exth_offset + 8],
			rec0[exth_offset + 9],
			rec0[exth_offset + 10],
			rec0[exth_offset + 11],
		]) as usize;
		let mut p = exth_offset + 12;
		for _ in 0..exth_num_records {
			if p + 8 > rec0.len() {
				break;
			}
			let rec_type = u32::from_be_bytes([rec0[p], rec0[p + 1], rec0[p + 2], rec0[p + 3]]);
			let rec_len = u32::from_be_bytes([rec0[p + 4], rec0[p + 5], rec0[p + 6], rec0[p + 7]]) as usize;
			// The length counts the 8-byte record header, so a smaller one would slice backwards.
			if rec_len < 8 || rec_len > rec0.len() - p {
				break;
			}
			exth_map.insert(rec_type, rec0[p + 8..p + rec_len].to_vec());
			if rec_type == 100 {
				let exth_author = String::from_utf8_lossy(&rec0[p + 8..p + rec_len]).into_owned();
				if !exth_author.trim().is_empty() {
					author = Some(exth_author);
				}
			} else if rec_type == 503 {
				let exth_title = String::from_utf8_lossy(&rec0[p + 8..p + rec_len]).into_owned();
				if !exth_title.trim().is_empty() {
					title = Some(exth_title);
				}
			}
			p += rec_len;
		}
	}
	(exth_map, author, title)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_exth_record_shorter_than_its_header_ends_the_list() {
		let mut rec0 = vec![0u8; 16 + 104];
		rec0.extend_from_slice(b"EXTH");
		rec0.extend_from_slice(&[0, 0, 0, 40, 0, 0, 0, 2]);
		rec0.extend_from_slice(&[0, 0, 0, 100, 0, 0, 0, 3]);
		rec0.extend_from_slice(&[0; 16]);
		let header = MobiHeader {
			rec0,
			record_offsets: vec![0],
			header_offset: 16,
			header_length: 104,
			text_encoding: 65001,
			compression: 1,
			first_content_record: 1,
			last_content_record: 1,
			extra_data_flags: 0,
			fdst_html_end: None,
			document_title: String::new(),
			is_kf8: false,
			is_palmdoc: false,
		};
		let (exth, author, _) = parse_exth(&header);
		assert!(exth.is_empty());
		assert_eq!(author, None);
	}
}
