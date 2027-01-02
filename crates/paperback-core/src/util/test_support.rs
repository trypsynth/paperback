use std::{
	env,
	fmt::Write as _,
	fs,
	ops::Deref,
	path::{Path, PathBuf},
	process,
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

/// Deleted on drop, so `let _dir = TempDir::new(..)` takes the files with it immediately; bind it to a name.
pub struct TempDir {
	path: PathBuf,
}

impl TempDir {
	/// `label` is in the name so a directory left behind by a killed test can be traced to the test.
	pub fn new(label: &str) -> Self {
		static COUNTER: AtomicU64 = AtomicU64::new(0);
		let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
		let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
		let path = env::temp_dir().join(format!("paperback_test_{label}_{}_{nanos}_{unique}", process::id()));
		fs::create_dir_all(&path).expect("create temp dir");
		Self { path }
	}

	#[must_use]
	pub fn path(&self) -> &Path {
		&self.path
	}

	pub fn write(&self, name: &str, contents: impl AsRef<[u8]>) -> PathBuf {
		let path = self.path.join(name);
		if let Some(parent) = path.parent() {
			fs::create_dir_all(parent).expect("create parent dir");
		}
		fs::write(&path, contents).expect("write temp file");
		path
	}

	pub fn write_str(&self, name: &str, contents: impl AsRef<[u8]>) -> String {
		self.write(name, contents).to_string_lossy().into_owned()
	}

	#[must_use]
	pub fn join_str(&self, name: &str) -> String {
		self.path.join(name).to_string_lossy().into_owned()
	}
}

impl Deref for TempDir {
	type Target = Path;

	fn deref(&self) -> &Path {
		&self.path
	}
}

impl AsRef<Path> for TempDir {
	fn as_ref(&self) -> &Path {
		&self.path
	}
}

impl Drop for TempDir {
	fn drop(&mut self) {
		let _ = fs::remove_dir_all(&self.path);
	}
}

/// A PDF of `objects`, numbered from 1, of which the first is the catalog.
pub fn pdf(objects: &[String]) -> Vec<u8> {
	let mut pdf = String::from("%PDF-1.4\n");
	let mut offsets = Vec::new();
	for (index, object) in objects.iter().enumerate() {
		offsets.push(pdf.len());
		let _ = writeln!(pdf, "{} 0 obj\n{object}\nendobj", index + 1);
	}
	let xref = pdf.len();
	let size = objects.len() + 1;
	let _ = writeln!(pdf, "xref\n0 {size}\n0000000000 65535 f ");
	for offset in offsets {
		let _ = writeln!(pdf, "{offset:010} 00000 n ");
	}
	let _ = writeln!(pdf, "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF");
	pdf.into_bytes()
}

/// The page labels of [`numbered_pdf`], of which the sixth page has none.
pub const PDF_PAGE_LABELS: [&str; 8] = ["i", "ii", "10", "11", "A-1", "", "Index", "A"];

pub fn numbered_pdf() -> Vec<u8> {
	const FIRST_PAGE: usize = 8;
	let pages: Vec<usize> = (FIRST_PAGE..FIRST_PAGE + PDF_PAGE_LABELS.len()).collect();
	let kids = pages.iter().map(|page| format!("{page} 0 R")).collect::<Vec<_>>().join(" ");
	let content = "BT /F1 12 Tf 72 700 Td (Words) Tj ET";
	let mut objects = vec![
		"<< /Type /Catalog /Pages 2 0 R /PageLabels 3 0 R >>".to_string(),
		format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()),
		"<< /Kids [4 0 R 5 0 R] >>".to_string(),
		"<< /Limits [0 2] /Nums [0 << /S /r >> 2 << /S /D /St 10 >>] >>".to_string(),
		"<< /Limits [4 7] /Nums [4 << /S /D /P (A-) >> 5 << >> 6 << /P (Index) >> 7 << /S /A >>] >>".to_string(),
		"<< /Type /Font /Subtype /Type1 /BaseFont /Times-Roman >>".to_string(),
		format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
	];
	objects.extend(pages.iter().map(|_| {
		"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 7 0 R /Resources << /Font << /F1 6 0 R >> >> >>"
			.to_string()
	}));
	pdf(&objects)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn write_creates_the_file_and_returns_its_path() {
		let dir = TempDir::new("selftest");
		let path = dir.write("nested/book.txt", "hello");
		assert!(path.exists());
		assert_eq!(fs::read_to_string(&path).expect("read back"), "hello");
	}

	#[test]
	fn directory_is_removed_on_drop() {
		let path = {
			let dir = TempDir::new("selftest");
			dir.write("book.txt", "hello");
			dir.path().to_path_buf()
		};
		assert!(!path.exists(), "temp dir must not outlive the guard");
	}

	#[test]
	fn each_instance_gets_its_own_directory() {
		let first = TempDir::new("selftest");
		let second = TempDir::new("selftest");
		assert_ne!(first.path(), second.path());
	}
}
