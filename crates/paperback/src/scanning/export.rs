//! Save Scan As for something other than Paperback's own archive: a scan's pages as JPEG images or as a PDF of them, to send or print. These hold only the pictures, not the recognized text, so the scan itself stays as it was.

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
	io::Write,
	path::{Path, PathBuf},
};

use pagescan::{output, pdf};
use paperback_core::scan::archive::{self, ScanArchive};
use tempfile::{Builder, NamedTempFile};

/// For a scan made before its resolution was stored, what Paperback scans at unless told otherwise.
const DEFAULT_DPI: u32 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
	/// Paperback's own, a comic book archive, which keeps the text too.
	Archive,
	Jpeg,
	Pdf,
}

impl Format {
	/// In the order the file picker lists them.
	pub const ALL: [Self; 3] = [Self::Archive, Self::Jpeg, Self::Pdf];

	const fn extensions(self) -> &'static [&'static str] {
		match self {
			Self::Archive => &["cbz"],
			Self::Jpeg => &["jpg", "jpeg"],
			Self::Pdf => &["pdf"],
		}
	}

	fn of(path: &Path) -> Option<Self> {
		let extension = path.extension()?;
		Self::ALL
			.into_iter()
			.find(|format| format.extensions().iter().any(|known| extension.eq_ignore_ascii_case(known)))
	}

	/// What to save as, and under which name, given the name typed and the type picked. A JPEG or PDF extension typed by hand wins over the type; `.cbz` doesn't, since GTK leaves the suggested name alone when another type is picked. The extension is added to the name, never put in place of what follows its last dot: "Dr. Smith letter" stays itself.
	#[must_use]
	pub fn choose(typed: &Path, picked: Self) -> (Self, PathBuf) {
		let typed_format = Self::of(typed);
		if let Some(format) = typed_format.filter(|format| *format == picked || *format != Self::Archive) {
			return (format, typed.to_path_buf());
		}
		let extension = picked.extensions()[0];
		if typed_format.is_some() {
			return (picked, typed.with_extension(extension));
		}
		let mut name = typed.file_name().unwrap_or_default().to_os_string();
		name.push(format!(".{extension}"));
		(picked, typed.with_file_name(name))
	}
}

/// The files `pages` pages are saved to: a single page under the name itself, several with their number after it.
#[must_use]
pub fn files(destination: &Path, format: Format, pages: usize) -> Vec<PathBuf> {
	if format != Format::Jpeg || pages <= 1 {
		return vec![destination.to_path_buf()];
	}
	let stem = destination.file_stem().unwrap_or_default().to_string_lossy();
	let extension = destination.extension().unwrap_or_default().to_string_lossy();
	let digits = pages.to_string().len();
	// Padded, so programs that sort by plain name keep the pages in order.
	(1..=pages).map(|page| destination.with_file_name(format!("{stem} {page:0digits$}.{extension}"))).collect()
}

/// Saves the scan at `source` as JPEGs or a PDF, over any files of the same names. `before_page` is told how many pages are done before each one, and stops the saving by returning false; then, or after an error, no file is left half done and none is replaced. Returns whether the pages were saved.
pub fn save(
	source: &Path,
	destination: &Path,
	format: Format,
	before_page: &mut dyn FnMut(usize) -> bool,
) -> anyhow::Result<bool> {
	let scan = ScanArchive::open(source)?;
	let files = files(destination, format, scan.page_count());
	let dir = destination.parent().unwrap_or_else(|| Path::new("."));
	let mut images = Vec::new();
	let mut written = Vec::new();
	let mut done = 0;
	let mut stopped = false;
	let mut document_dpi = None;
	scan.each_page(&mut |png| {
		if !before_page(done) {
			stopped = true;
			return Ok(false);
		}
		let dpi = archive::resolution(&png).unwrap_or(DEFAULT_DPI);
		let jpeg = output::jpeg(&image::load_from_memory(&png)?, dpi)?;
		if format == Format::Pdf {
			document_dpi.get_or_insert(dpi);
			images.push(jpeg);
		} else {
			written.push(write_beside(dir, &jpeg)?);
		}
		done += 1;
		Ok(true)
	})?;
	if stopped {
		return Ok(false);
	}
	if format == Format::Pdf {
		written.push(write_beside(dir, &pdf::from_jpegs(&images, document_dpi.unwrap_or(DEFAULT_DPI))?)?);
	}
	anyhow::ensure!(written.len() == files.len(), "the scan has no pages");
	for (file, path) in written.into_iter().zip(files) {
		file.persist(path)?;
	}
	Ok(true)
}

/// A temporary file in the folder the finished one goes in, so moving it there is one step.
fn write_beside(dir: &Path, data: &[u8]) -> anyhow::Result<NamedTempFile> {
	let mut builder = Builder::new();
	builder.prefix(".scan-").suffix(".tmp");
	// Not private to its owner, as a temporary file otherwise is: it's the reader's own file once it's moved.
	#[cfg(unix)]
	builder.permissions(PermissionsExt::from_mode(0o666));
	let mut file = builder.tempfile_in(dir)?;
	file.write_all(data)?;
	file.as_file().sync_all()?;
	Ok(file)
}

#[cfg(test)]
mod tests {
	use std::fs;

	use image::{DynamicImage, GenericImageView};
	use paperback_core::{document::ParseSettings, session::DocumentSession};

	use super::*;

	fn scan(dir: &Path, pages: u32) -> PathBuf {
		let mut archive = ScanArchive::create(&dir.join("scans"), "Scan").unwrap();
		archive.set_resolution(200);
		for page in 1..=pages {
			archive.append_page(&DynamicImage::new_luma8(100 * page, 220)).unwrap();
		}
		archive.path().to_path_buf()
	}

	fn names(dir: &Path) -> Vec<String> {
		let mut names: Vec<String> = fs::read_dir(dir)
			.unwrap()
			.map(|entry| entry.unwrap())
			.filter(|entry| entry.path().is_file())
			.map(|entry| entry.file_name().to_string_lossy().into_owned())
			.collect();
		names.sort();
		names
	}

	#[test]
	fn one_page_is_one_image_under_the_name_itself() {
		let dir = tempfile::tempdir().unwrap();
		let source = scan(dir.path(), 1);
		assert!(save(&source, &dir.path().join("Receipt.jpg"), Format::Jpeg, &mut |_| true).unwrap());
		assert_eq!(names(dir.path()), ["Receipt.jpg"]);
		let jpeg = fs::read(dir.path().join("Receipt.jpg")).unwrap();
		assert_eq!(image::load_from_memory(&jpeg).unwrap().dimensions(), (100, 220));
		assert_eq!(&jpeg[6..11], b"JFIF\0");
		assert_eq!(&jpeg[13..18], [1, 0, 200, 0, 200], "200 dots per inch each way");
	}

	#[test]
	fn several_pages_are_numbered_images_in_order() {
		let dir = tempfile::tempdir().unwrap();
		let source = scan(dir.path(), 11);
		let before = fs::read(&source).unwrap();
		let mut progress = Vec::new();
		let saved = save(&source, &dir.path().join("Dr. Smith.JPG"), Format::Jpeg, &mut |done| {
			progress.push(done);
			true
		});
		assert!(saved.unwrap());
		assert_eq!(progress, (0..11).collect::<Vec<_>>());
		let names = names(dir.path());
		assert_eq!(names.len(), 11);
		assert_eq!((names[0].as_str(), names[10].as_str()), ("Dr. Smith 01.JPG", "Dr. Smith 11.JPG"));
		assert_eq!(image::open(dir.path().join(&names[10])).unwrap().width(), 1100);
		assert_eq!(fs::read(&source).unwrap(), before, "the scan is left as it was");
	}

	#[test]
	fn a_pdf_holds_every_page_at_its_size_on_paper() {
		let dir = tempfile::tempdir().unwrap();
		let source = scan(dir.path(), 3);
		let path = dir.path().join("Letter.pdf");
		assert!(save(&source, &path, Format::Pdf, &mut |_| true).unwrap());
		assert_eq!(names(dir.path()), ["Letter.pdf"]);
		let pdf = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
		assert!(pdf.contains("/MediaBox [0 0 36.0000 79.2000]"), "100 by 220 pixels at 200 DPI");
		let session = DocumentSession::new(&path.to_string_lossy(), "", "", ParseSettings::default()).unwrap();
		assert_eq!(session.page_count(), 3);
	}

	#[test]
	fn stopping_or_failing_leaves_the_folder_as_it_was() {
		let dir = tempfile::tempdir().unwrap();
		let source = scan(dir.path(), 3);
		let kept = dir.path().join("Scan 1.jpg");
		fs::write(&kept, "an older file").unwrap();
		for format in [Format::Jpeg, Format::Pdf] {
			assert!(!save(&source, &dir.path().join("Scan.jpg"), format, &mut |done| done < 2).unwrap());
			assert_eq!(names(dir.path()), ["Scan 1.jpg"]);
		}
		assert!(save(&dir.path().join("gone.cbz"), &dir.path().join("Scan.jpg"), Format::Jpeg, &mut |_| true).is_err());
		assert_eq!(fs::read(&kept).unwrap(), b"an older file");
	}

	#[test]
	fn the_name_and_the_type_picked_decide_the_format() {
		let chosen = |name: &str, picked: Format| {
			let (format, path) = Format::choose(&Path::new("/saved").join(name), picked);
			assert_eq!(path.parent(), Some(Path::new("/saved")));
			(format, path.file_name().unwrap().to_string_lossy().into_owned())
		};
		let archive = |name: &str| (Format::Archive, name.to_string());
		assert_eq!(chosen("Dr. Smith letter", Format::Archive), archive("Dr. Smith letter.cbz"));
		assert_eq!(chosen("Report v1.2", Format::Archive), archive("Report v1.2.cbz"));
		assert_eq!(chosen("Bank letter.CBZ", Format::Archive), archive("Bank letter.CBZ"));
		assert_eq!(chosen("notes.txt", Format::Archive), archive("notes.txt.cbz"));
		assert_eq!(chosen("Receipt v1.2", Format::Jpeg), (Format::Jpeg, "Receipt v1.2.jpg".into()));
		assert_eq!(chosen("Receipt.jpeg", Format::Jpeg), (Format::Jpeg, "Receipt.jpeg".into()));
		// The suggested name, left alone when another type was picked.
		assert_eq!(chosen("Scan.cbz", Format::Pdf), (Format::Pdf, "Scan.pdf".into()));
		// An extension typed by hand.
		assert_eq!(chosen("Receipt.pdf", Format::Archive), (Format::Pdf, "Receipt.pdf".into()));
		assert_eq!(chosen("Receipt.jpg", Format::Pdf), (Format::Jpeg, "Receipt.jpg".into()));
	}
}
