use std::{
	fs::File,
	io::{Read, Result, Seek, SeekFrom},
	ops::Range,
};

const AAC_LC: u8 = 2;
const DEPENDS_ON_CORE_CODER: u8 = 0b10;
/// Far larger than any real sample description, so a corrupt size can't ask for gigabytes.
const MAX_STSD_LEN: u64 = 64 * 1024;

/// Hides a fault in some Audible M4B files that keeps Symphonia from opening them: an AAC config that sets `dependsOnCoreCoder` but leaves out the delay that has to follow it.
pub struct AudioFile {
	file: File,
	position: u64,
	faulty_byte: Option<u64>,
}

impl AudioFile {
	pub fn new(mut file: File) -> Result<Self> {
		// Anything unreadable here is left for the decoder to report.
		let faulty_byte = find_faulty_config_byte(&mut file).ok().flatten();
		file.rewind()?;
		Ok(Self { file, position: 0, faulty_byte })
	}
}

impl Read for AudioFile {
	fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
		let count = self.file.read(buf)?;
		if let Some(index) = self.faulty_byte.and_then(|byte| byte.checked_sub(self.position))
			&& let Some(byte) = usize::try_from(index).ok().and_then(|index| buf[..count].get_mut(index))
		{
			*byte &= !DEPENDS_ON_CORE_CODER;
		}
		self.position += count as u64;
		Ok(count)
	}
}

impl Seek for AudioFile {
	fn seek(&mut self, pos: SeekFrom) -> Result<u64> {
		self.position = self.file.seek(pos)?;
		Ok(self.position)
	}
}

fn find_faulty_config_byte(file: &mut File) -> Result<Option<u64>> {
	let len = file.metadata()?.len();
	let top_level = child_boxes(file, 0..len)?;
	// Other formats have no boxes, or none that start with this one.
	if top_level.first().is_none_or(|(kind, _)| kind != b"ftyp") {
		return Ok(None);
	}
	let mut found = top_level;
	for wanted in [b"moov", b"trak", b"mdia", b"minf", b"stbl"] {
		let mut children = Vec::new();
		for (_, body) in found.into_iter().filter(|(kind, _)| kind == wanted) {
			children.extend(child_boxes(file, body)?);
		}
		found = children;
	}
	for (_, body) in found.into_iter().filter(|(kind, _)| kind == b"stsd") {
		let mut stsd = Vec::new();
		file.seek(SeekFrom::Start(body.start))?;
		file.by_ref().take((body.end - body.start).min(MAX_STSD_LEN)).read_to_end(&mut stsd)?;
		if let Some(index) = faulty_config_index(&stsd) {
			return Ok(Some(body.start + index as u64));
		}
	}
	Ok(None)
}

/// The type and body of each box in `range`, stopping at the first that doesn't fit.
fn child_boxes(file: &mut File, range: Range<u64>) -> Result<Vec<([u8; 4], Range<u64>)>> {
	let mut boxes = Vec::new();
	let mut start = range.start;
	while range.end.saturating_sub(start) >= 8 {
		file.seek(SeekFrom::Start(start))?;
		let mut size = [0; 4];
		let mut kind = [0; 4];
		file.read_exact(&mut size)?;
		file.read_exact(&mut kind)?;
		let (header_len, size) = match u32::from_be_bytes(size) {
			0 => (8, range.end - start),
			1 => {
				let mut size = [0; 8];
				file.read_exact(&mut size)?;
				(16, u64::from_be_bytes(size))
			}
			size => (8, u64::from(size)),
		};
		let Some(end) = start.checked_add(size).filter(|end| size >= header_len && *end <= range.end) else {
			break;
		};
		boxes.push((kind, start + header_len..end));
		start = end;
	}
	Ok(boxes)
}

fn faulty_config_index(stsd: &[u8]) -> Option<usize> {
	let entry = find(stsd, b"mp4a")?;
	let esds = entry + find(&stsd[entry..], b"esds")?;
	// Past the box's type, version and flags.
	let (_, stream) = descriptor(stsd, esds + 8, 0x03)?;
	let flags = *stsd.get(stream + 2)?;
	// The optional fields these flags announce never appear in MP4 files.
	if flags & 0b1110_0000 != 0 {
		return None;
	}
	let (_, decoder) = descriptor(stsd, stream + 3, 0x04)?;
	let (config_len, config) = descriptor(stsd, decoder + 13, 0x05)?;
	// Two bytes end right after the flags, so there's no room for the delay.
	let faulty =
		config_len == 2 && stsd.get(config)? >> 3 == AAC_LC && stsd.get(config + 1)? & DEPENDS_ON_CORE_CODER != 0;
	faulty.then_some(config + 1)
}

/// The length of the MPEG-4 descriptor at `index`, and where its body starts.
fn descriptor(data: &[u8], index: usize, tag: u8) -> Option<(usize, usize)> {
	if *data.get(index)? != tag {
		return None;
	}
	let mut len = 0;
	for offset in 1..=4 {
		let byte = *data.get(index + offset)?;
		len = len << 7 | usize::from(byte & 0x7f);
		if byte & 0x80 == 0 {
			return Some((len, index + offset + 1));
		}
	}
	None
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
	data.windows(needle.len()).position(|window| window == needle)
}

#[cfg(test)]
mod tests {
	use std::path::Path;

	use super::*;

	const FAULTY_BYTE: usize = 1360;

	fn fixture() -> File {
		File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core_coder_flag.m4b")).unwrap()
	}

	#[test]
	fn changes_only_the_faulty_bit_whatever_the_read_size() {
		let mut expected = Vec::new();
		fixture().read_to_end(&mut expected).unwrap();
		assert_eq!(expected[FAULTY_BYTE], 0x12);
		expected[FAULTY_BYTE] = 0x10;
		for read_size in [1, 7, 4096] {
			let mut file = AudioFile::new(fixture()).unwrap();
			let mut actual = Vec::new();
			let mut buf = vec![0; read_size];
			loop {
				let count = file.read(&mut buf).unwrap();
				if count == 0 {
					break;
				}
				actual.extend_from_slice(&buf[..count]);
			}
			assert!(actual == expected, "reading {read_size} bytes at a time");
		}
	}

	#[test]
	fn clears_the_bit_after_a_seek() {
		let mut file = AudioFile::new(fixture()).unwrap();
		file.seek(SeekFrom::Start(FAULTY_BYTE as u64)).unwrap();
		let mut byte = [0];
		file.read_exact(&mut byte).unwrap();
		assert_eq!(byte, [0x10]);
	}

	#[test]
	fn leaves_a_sound_config_alone() {
		let mut stsd = Vec::new();
		stsd.extend_from_slice(b"mp4a....esds\0\0\0\0");
		stsd.extend_from_slice(&[0x03, 22, 0, 1, 0, 0x04, 17]);
		stsd.extend_from_slice(&[0; 13]);
		stsd.extend_from_slice(&[0x05, 2, 0x12, 0x10]);
		assert_eq!(faulty_config_index(&stsd), None);
		*stsd.last_mut().unwrap() = 0x12;
		assert_eq!(faulty_config_index(&stsd), Some(stsd.len() - 1));
	}
}
