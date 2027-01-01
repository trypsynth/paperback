use std::{
	env,
	fmt::Write as _,
	fs,
	path::{Path, PathBuf},
};

use shipfitter::docs::{Page, bcp47, markdown_to_html, readmes};

use crate::{manual::with_own_anchors, paths};

pub fn build() {
	let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_default());
	let doc_dir = paths::workspace_dir().join("doc");
	println!("cargo:rerun-if-changed={}", doc_dir.display());
	// Nothing reads the readmes from the install directory, so a build without them would ship a Help menu that does nothing.
	let readmes =
		readmes(&doc_dir).unwrap_or_else(|e| panic!("couldn't list the readmes in {}: {e}", doc_dir.display()));
	let mut code = String::from("pub fn readme_for_lang(lang: &str) -> Option<&'static [u8]> {\n    match lang {\n");
	let render = |path: &Path, page: &Page| {
		let markdown = fs::read_to_string(path).unwrap_or_else(|e| panic!("couldn't read {}: {e}", path.display()));
		markdown_to_html(&markdown, page)
	};
	let english = render(&doc_dir.join("readme.md"), &Page::default());
	for readme in &readmes {
		// So a screen reader reads a translated manual in that language's voice.
		let lang = bcp47(&readme.code);
		let page = Page { lang: &lang, title: "Paperback Documentation", ..Page::default() };
		// Stored as it is, since the installer and the portable archive compress the whole binary, and do it better than one page at a time.
		let html = readme.html_name();
		fs::write(out_dir.join(&html), with_own_anchors(render(&readme.path, &page), &english))
			.unwrap_or_else(|e| panic!("couldn't write {html}: {e}"));
		let _ = writeln!(
			code,
			"        {:?} => Some(include_bytes!(concat!(env!(\"OUT_DIR\"), {:?}))),",
			readme.code,
			format!("/{html}")
		);
	}
	code.push_str("        _ => None,\n    }\n}\n");
	let _ = fs::write(out_dir.join("lang_readmes.rs"), code);
}
