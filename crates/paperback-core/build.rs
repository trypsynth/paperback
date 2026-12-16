use std::{env, fs, path::Path};

use shipfitter::build;

fn main() {
	build::embed_commit_info("PAPERBACK");
	// The phones have no catalog loader of their own for the core, so the mobile build bakes the catalogs into it, as the desktop app bakes them into itself.
	if env::var_os("CARGO_FEATURE_UNIFFI").is_some() {
		compile_translations();
	}
}

/// Compiles `po/*.po` into `locale/`, which `embed_domain!` in `translations.rs` reads. A build without gettext's `msgfmt` would otherwise ship every phone in English without a word, so it stops here instead.
fn compile_translations() {
	let po_dir = Path::new("../../po");
	let locale_dir = Path::new("locale");
	patois_build::compile_translations(po_dir, locale_dir);
	let missing: Vec<String> = fs::read_dir(po_dir)
		.expect("read po")
		.filter_map(|entry| {
			let path = entry.ok()?.path();
			let lang = path.file_stem()?.to_str()?.to_owned();
			let compiled = locale_dir.join(&lang).join("LC_MESSAGES").join("paperback-core.mo");
			(path.extension()? == "po" && !compiled.is_file()).then_some(lang)
		})
		.collect();
	assert!(
		missing.is_empty(),
		"the core's translations for {} could not be compiled: install gettext, whose msgfmt compiles them",
		missing.join(", ")
	);
}
