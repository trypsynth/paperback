use std::{
	fs::{self, File},
	io::BufReader,
	path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use base64::{
	Engine, alphabet,
	engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use libchm::ChmFile;
use zip::ZipArchive;

use super::DocumentSession;
use crate::{
	document::{DocPos, MarkerType},
	parser::{cbz, fb2, ipf, is_data_uri, is_external_url, mobi, qch, util::path::join_local},
	pdf_engine::Document,
	t,
	util::{
		rar,
		text::url_decode,
		zip::{read_zip_entry_bytes, read_zip_entry_bytes_with_password},
	},
};

/// Books write base64 with and without padding, and with line breaks, and none of it is worth refusing a picture over.
const LENIENT_BASE64: GeneralPurpose = GeneralPurpose::new(
	&alphabet::STANDARD,
	GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

impl DocumentSession {
	#[must_use]
	pub fn image_file_name_at(&self, position: DocPos) -> Option<String> {
		self.image_source_at(position).map(|source| image_file_name(&source))
	}

	pub fn save_image(&self, position: DocPos, output_path: &str) -> Result<()> {
		let bytes = self.image_bytes_at(position)?;
		fs::write(output_path, bytes).with_context(|| format!("failed to write '{output_path}'"))
	}

	/// Saving a picture and reading the text off one both go through here, so they agree about which picture the caret is on.
	pub fn image_bytes_at(&self, position: DocPos) -> Result<Vec<u8>> {
		let source = self.image_source_at(position).context("no image at this position")?;
		self.image_bytes(&source)
	}

	/// A described image covers its placeholder text; a picture page carries no length and covers its whole line.
	fn image_source_at(&self, position: DocPos) -> Option<String> {
		let pos = position.min(self.handle.document().buffer.end());
		let (line_start, line_end) = self.line_bounds_at(pos)?;
		let markers = &self.handle.document().buffer.markers;
		[MarkerType::Image, MarkerType::Figure]
			.into_iter()
			.filter_map(|mtype| markers.get(self.handle.current_marker_index(pos, mtype)?))
			.filter(|marker| {
				if marker.length.is_zero() {
					marker.position >= line_start && marker.position <= line_end
				} else {
					pos < marker.position + marker.length
				}
			})
			.filter(|marker| !marker.reference.is_empty() && !is_external_url(&marker.reference))
			.max_by_key(|marker| marker.position)
			.map(|marker| marker.reference.clone())
	}

	/// A picture's bytes by the source a [`super::PicturePlace`] names.
	pub fn picture_bytes(&self, source: &str) -> Result<Vec<u8>> {
		self.image_bytes(source)
	}

	/// The bytes of several pictures, in order, opening a PDF or a zipped book once rather than once a picture.
	pub fn pictures_bytes(&self, sources: &[&str]) -> Vec<Result<Vec<u8>>> {
		if sources.iter().any(|source| source.starts_with("pdf:"))
			&& let Ok(document) = self.open_pdf()
		{
			return sources
				.iter()
				.map(
					|source| {
						if source.starts_with("pdf:") {
							pdf_picture(&document, source)
						} else {
							self.image_bytes(source)
						}
					},
				)
				.collect();
		}
		let extension = Path::new(&self.file_path).extension().map(|ext| ext.to_string_lossy().to_ascii_lowercase());
		let zipped = matches!(extension.as_deref(), Some("epub" | "ebrl" | "cbz" | "cbr" | "rar"));
		let archive = zipped
			.then(|| {
				let file = File::open(rar::as_zip(Path::new(&self.file_path)).ok()?).ok()?;
				ZipArchive::new(BufReader::new(file)).ok()
			})
			.flatten();
		let Some(mut archive) = archive else {
			return sources.iter().map(|source| self.image_bytes(source)).collect();
		};
		sources
			.iter()
			.map(
				|source| {
					if is_data_uri(source) {
						decode_data_uri(source)
					} else {
						read_zip_entry_bytes(&mut archive, source)
					}
				},
			)
			.collect()
	}

	fn open_pdf(&self) -> Result<Document> {
		let password = (!self.password.is_empty()).then_some(self.password.as_str());
		Ok(Document::open(&self.file_path, password)?)
	}

	fn image_bytes(&self, source: &str) -> Result<Vec<u8>> {
		if is_data_uri(source) {
			return decode_data_uri(source);
		}
		// A MOBI book's picture is a record of the file, which its parser named by number.
		if let Some(record) = source.strip_prefix("mobi-record:") {
			let index: usize =
				record.split('.').next().unwrap_or_default().parse().context("malformed mobi picture reference")?;
			let data = fs::read(&self.file_path)?;
			let offsets = mobi::pictures::record_offsets(&data);
			return mobi::pictures::record_bytes(&data, &offsets, index)
				.map(<[u8]>::to_vec)
				.context("the book has no such picture");
		}
		if source.starts_with(ipf::PICTURE_PREFIX) {
			return ipf::picture_bytes(&self.file_path, source);
		}
		// A PDF names pictures by where their objects sit, so the reference, not the extension, says which reader they need.
		if source.starts_with("pdf:") {
			return pdf_picture(&self.open_pdf()?, source);
		}
		let extension = Path::new(&self.file_path).extension().map(|ext| ext.to_string_lossy().to_ascii_lowercase());
		match extension.as_deref() {
			// A real RAR, comic or not, was read from the zip copy of it, which holds no password.
			Some("epub" | "ebrl" | "cbz" | "cbr" | "rar") => {
				let mut archive =
					ZipArchive::new(BufReader::new(File::open(rar::as_zip(Path::new(&self.file_path))?)?))?;
				read_zip_entry_bytes(&mut archive, source)
			}
			Some("chm") => {
				let mut chm = ChmFile::open(&self.file_path)?;
				let entry = chm.find(source)?;
				Ok(chm.read(&entry)?)
			}
			Some("qch") => qch::file_bytes(&self.file_path, source),
			Some("fb2") => Ok(LENIENT_BASE64.decode(strip_whitespace(&fb2::binary_data(&self.file_path, source)?))?),
			// A zipped DAISY book, whatever its name: its parser has already pointed each picture at its entry, and the archive may need the book's password.
			_ if cbz::is_zip(&self.file_path) => {
				let mut archive = ZipArchive::new(BufReader::new(File::open(&self.file_path)?))?;
				let password = (!self.password.is_empty()).then_some(self.password.as_str());
				read_zip_entry_bytes_with_password(&mut archive, source, password)
			}
			_ => {
				let path = local_image_path(&self.file_path, source).context("the picture is on another computer")?;
				fs::read(&path).with_context(|| format!("failed to read '{}'", path.display()))
			}
		}
	}
}

/// Resolved relative to the document, as a browser would, or `None` for a network share the document isn't on.
fn local_image_path(document_path: &str, source: &str) -> Option<PathBuf> {
	let source = source.split(['#', '?']).next().unwrap_or_default();
	let source = url_decode(source);
	let source = source.strip_prefix("file:///").or_else(|| source.strip_prefix("file://")).unwrap_or(&source);
	join_local(Path::new(document_path).parent().unwrap_or_else(|| Path::new("")), source)
}

fn pdf_picture(document: &Document, source: &str) -> Result<Vec<u8>> {
	let (page_index, path) = parse_pdf_image_reference(source)?;
	let page = document.page(page_index)?;
	path.parse().ok().and_then(|id| page.image_png(id)).context("the picture could not be read from the pdf")
}

/// The parser writes these as `pdf:<page>:<path>`.
fn parse_pdf_image_reference(source: &str) -> Result<(usize, String)> {
	let mut parts = source.splitn(3, ':');
	let bad = || anyhow::anyhow!("malformed pdf image reference");
	let page = parts.nth(1).and_then(|text| text.parse().ok()).ok_or_else(bad)?;
	let path = parts.next().filter(|path| !path.is_empty()).ok_or_else(bad)?;
	Ok((page, path.to_string()))
}

fn decode_data_uri(uri: &str) -> Result<Vec<u8>> {
	let (header, data) = uri.split_once(',').context("malformed data URI")?;
	if header.to_ascii_lowercase().ends_with(";base64") {
		Ok(LENIENT_BASE64.decode(strip_whitespace(data))?)
	} else {
		Ok(percent_encoding::percent_decode_str(data).collect())
	}
}

fn strip_whitespace(text: &str) -> String {
	text.chars().filter(|c| !c.is_ascii_whitespace()).collect()
}

fn image_file_name(source: &str) -> String {
	// TRANSLATORS: File name stem offered when saving a picture that has no file name of its own
	let fallback = t("image");
	if source.starts_with("pdf:") {
		return pdf_image_file_name(source, &fallback);
	}
	if let Some(record) = source.strip_prefix("mobi-record:") {
		return format!("{fallback} {record}");
	}
	if let Some(offset) = source.strip_prefix(ipf::PICTURE_PREFIX) {
		return format!("{fallback} {offset}.bmp");
	}
	if is_data_uri(source) {
		let media_type = source[5..].split([';', ',']).next().unwrap_or_default().to_ascii_lowercase();
		let subtype = media_type.strip_prefix("image/").unwrap_or_default().split('+').next().unwrap_or_default();
		return match subtype {
			"" => fallback,
			"jpeg" => format!("{fallback}.jpg"),
			subtype => format!("{fallback}.{subtype}"),
		};
	}
	let path = source.split(['#', '?']).next().unwrap_or_default();
	let path = if path.is_empty() { source.trim_start_matches('#') } else { path };
	let name = url_decode(path.rsplit(['/', '\\']).next().unwrap_or_default());
	if name.is_empty() { fallback } else { name }
}

/// Named by page and content-stream path, so a second picture from the same book does not land on the first.
fn pdf_image_file_name(source: &str, fallback: &str) -> String {
	let Some((page, path)) = source.strip_prefix("pdf:").and_then(|rest| rest.split_once(':')) else {
		return format!("{fallback}.png");
	};
	let page = page.parse::<u32>().map_or(0, |page| page + 1);
	format!("{fallback} {page} {}.png", path.replace('/', "-"))
}

#[cfg(test)]
mod tests {
	use std::path::Path;

	use rstest::rstest;

	use super::{decode_data_uri, image_file_name, local_image_path};

	#[rstest]
	#[case("OEBPS/Images/cover.jpg", "cover.jpg")]
	#[case("/images/my%20map.gif", "my map.gif")]
	#[case("pics/plate.png?v=2#top", "plate.png")]
	#[case("#cover.jpg", "cover.jpg")]
	#[case("data:image/png;base64,AAAA", "image.png")]
	#[case("data:image/jpeg;base64,AAAA", "image.jpg")]
	#[case("data:image/svg+xml,%3Csvg%3E", "image.svg")]
	#[case("data:;base64,AAAA", "image")]
	#[case("pdf:2:0/1", "image 3 0-1.png")]
	#[case("mobi-record:57.jpg", "image 57.jpg")]
	fn a_picture_is_offered_under_its_own_name(#[case] source: &str, #[case] expected: &str) {
		assert_eq!(image_file_name(source), expected);
	}

	#[test]
	fn an_inline_picture_decodes_from_base64_however_it_is_wrapped() {
		assert_eq!(decode_data_uri("data:image/png;base64,aGVs\nbG8").unwrap(), b"hello");
	}

	#[test]
	fn an_inline_picture_without_base64_is_percent_decoded() {
		assert_eq!(decode_data_uri("data:image/svg+xml,%3Csvg%2F%3E").unwrap(), b"<svg/>");
	}

	#[test]
	fn a_local_picture_resolves_against_the_document_folder() {
		let path = local_image_path("/books/guide/index.html", "img/fig%201.png#x");
		assert_eq!(path, Some(Path::new("/books/guide").join("img/fig 1.png")));
	}

	#[cfg(windows)]
	#[rstest]
	#[case("//host/share/a.png")]
	#[case("%5C%5Chost%5Cshare%5Ca.png")]
	#[case("file://///host/share/a.png")]
	fn a_picture_on_a_share_the_document_names_is_refused(#[case] source: &str) {
		assert_eq!(local_image_path(r"C:\books\page.html", source), None);
	}
}
