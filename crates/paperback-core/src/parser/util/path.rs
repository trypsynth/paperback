use std::path::{Component, Path, PathBuf, Prefix};

/// Inputs are native local paths, so on unix a backslash is an ordinary filename character.
#[must_use]
pub fn extract_title_from_path(path: &str) -> String {
	let trimmed = path.trim();
	if trimmed.is_empty() {
		return "Untitled".to_string();
	}
	if trimmed.ends_with('/') || (cfg!(windows) && trimmed.ends_with('\\')) {
		return "Untitled".to_string();
	}
	Path::new(trimmed).file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled").to_string()
}

/// Plain string splitting rather than [`std::path::Path`], which treats `\` as a separator on Windows and would resolve archive hrefs differently per platform.
/// Case-folding and URL-decoding are left to the caller, since CHM paths are case-insensitive and EPUB paths aren't.
#[must_use]
pub fn resolve_relative_path(base_dir: &str, path: &str) -> String {
	let mut parts: Vec<&str> =
		if path.starts_with('/') { Vec::new() } else { base_dir.split('/').filter(|s| !s.is_empty()).collect() };
	for part in path.split('/') {
		match part {
			".." => {
				parts.pop();
			}
			"." | "" => {}
			p => parts.push(p),
		}
	}
	parts.join("/")
}

/// Where `reference`, as a document writes it, leads from the folder `base`, or `None` for a network share or device that `base` isn't on. Windows offers the user's sign-in to any server a path names, so a document mustn't choose one.
#[must_use]
pub fn join_local(base: &Path, reference: impl AsRef<Path>) -> Option<PathBuf> {
	let joined = base.join(reference);
	let is_local = match prefix(&joined) {
		None | Some(Prefix::Disk(_) | Prefix::VerbatimDisk(_)) => true,
		other => other == prefix(base),
	};
	is_local.then_some(joined)
}

fn prefix(path: &Path) -> Option<Prefix<'_>> {
	match path.components().next()? {
		Component::Prefix(prefix) => Some(prefix.kind()),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	#[rstest]
	#[case("foo.txt", "foo")]
	#[case("/home/quin/books/worm.epub", "worm")]
	#[case("/path/with/trailing/slash/", "Untitled")]
	#[case("  spaced.txt  ", "spaced")]
	#[case("", "Untitled")]
	#[case("README", "README")]
	#[case("/var/log/system", "system")]
	#[case("   ", "Untitled")]
	#[case(" /tmp/dir/ ", "Untitled")]
	#[case("archive.tar.gz", "archive.tar")]
	fn extracts_title_from_path(#[case] input: &str, #[case] expected: &str) {
		assert_eq!(extract_title_from_path(input), expected);
	}

	#[cfg(windows)]
	#[rstest]
	#[case("C:\\Users\\Quin\\Desktop\\file.log", "file")]
	#[case("C:\\path\\with\\trailing\\slash\\", "Untitled")]
	fn extracts_title_from_windows_path(#[case] input: &str, #[case] expected: &str) {
		assert_eq!(extract_title_from_path(input), expected);
	}

	#[cfg(windows)]
	#[rstest]
	#[case(r"C:\books", "img/a.png", Some(r"C:\books\img/a.png"))]
	#[case(r"C:\books", "../a.png", Some(r"C:\books\../a.png"))]
	#[case(r"C:\books", r"D:\a.png", Some(r"D:\a.png"))]
	#[case(r"C:\books", "//host/share/a.png", None)]
	#[case(r"C:\books", r"\\host\share\a.png", None)]
	#[case(r"C:\books", r"\/host\share/a.png", None)]
	#[case(r"C:\books", r"\\?\UNC\host\share\a.png", None)]
	#[case(r"C:\books", r"\\?\GLOBALROOT\Device\Mup\host\share\a.png", None)]
	#[case(r"C:\books", r"\\.\pipe\a", None)]
	#[case(r"\\nas\books\one", "img/a.png", Some(r"\\nas\books\one\img/a.png"))]
	#[case(r"\\nas\books\one", "//nas/books/one/a.png", Some("//nas/books/one/a.png"))]
	#[case(r"\\nas\books\one", r"\\host\share\a.png", None)]
	fn a_reference_only_reaches_the_share_its_document_is_on(
		#[case] base: &str,
		#[case] reference: &str,
		#[case] expected: Option<&str>,
	) {
		assert_eq!(join_local(Path::new(base), reference).as_deref(), expected.map(Path::new));
	}

	#[cfg(not(windows))]
	#[rstest]
	#[case("weird\\name.txt", "weird\\name")]
	#[case("trailing\\", "trailing\\")]
	fn backslash_is_a_filename_character_on_unix(#[case] input: &str, #[case] expected: &str) {
		assert_eq!(extract_title_from_path(input), expected);
	}

	#[rstest]
	#[case("OEBPS", "chapter1.xhtml", "OEBPS/chapter1.xhtml")]
	#[case("OEBPS/text", "../images/cover.png", "OEBPS/images/cover.png")]
	#[case("OEBPS", "/OEBPS/toc.ncx", "OEBPS/toc.ncx")]
	#[case("OEBPS/text", "./chapter2.xhtml", "OEBPS/text/chapter2.xhtml")]
	#[case("", "chapter1.xhtml", "chapter1.xhtml")]
	#[case("OEBPS/deep/nested", "../../chapter1.xhtml", "OEBPS/chapter1.xhtml")]
	#[case("OEBPS", "../../../escape.xhtml", "escape.xhtml")]
	fn resolves_relative_paths(#[case] base_dir: &str, #[case] path: &str, #[case] expected: &str) {
		assert_eq!(resolve_relative_path(base_dir, path), expected);
	}
}
