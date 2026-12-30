use std::{env, error::Error, fs, path::Path};

use patois_translate::{App, Options, Project};

use crate::{pot, workspace::project_root};

/// Locales listed in `po/human-maintained-locales.txt` are skipped (#638).
pub fn translate() -> Result<(), Box<dyn Error>> {
	let mut options = Options::default();
	for arg in env::args().skip(2) {
		match arg.as_str() {
			"--dry-run" => options.dry_run = true,
			"--repair" => options.repair = true,
			"--repair-copies" => options.repair_copies = true,
			"--retranslate-unreviewed" => options.retranslate_unreviewed = true,
			_ => {
				crate::print_help();
				return Err(format!("Unknown argument for translate: {arg}").into());
			}
		}
	}
	let root = project_root();
	let pot_path = root.join("po/paperback.pot");
	// gen_pot() always writes a fresh POT-Creation-Date, and lists strings in the order the source first uses them, so a new date or a string used from an earlier file would leave every catalog changed with nothing to translate. A dry run must touch nothing.
	let original_pot = fs::read_to_string(&pot_path).ok();
	pot::gen_pot()?;
	if let Some(original) = &original_pot {
		let regenerated = fs::read_to_string(&pot_path)?;
		if options.dry_run || same_entries(original, &regenerated) {
			fs::write(&pot_path, original)?;
		}
	}
	let project = |readme| Project {
		root: &root,
		po_dir: Path::new("po"),
		pot: Path::new("po/paperback.pot"),
		readme: Some(Path::new(readme)),
		app: App {
			name: "Paperback".to_string(),
			description: "a desktop ebook and document reader used heavily with screen readers".to_string(),
			proper_nouns: ["EPUB", "PDF", "DAISY", "HTML", "Markdown"].map(str::to_string).to_vec(),
		},
	};
	let manual = patois_translate::translate(&project("doc/readme.md"), options);
	// The strings were done with the manual, so the changelog's run repairs none of them again. It runs even if the manual came back incomplete.
	let changelog = Options { dry_run: options.dry_run, ..Options::default() };
	patois_translate::translate(&project("doc/changelog.md"), changelog)?;
	manual
}

/// Whether two pots hold the same entries, in any order, with any creation date.
fn same_entries(a: &str, b: &str) -> bool {
	entries(a) == entries(b)
}

fn entries(pot: &str) -> Vec<String> {
	let without_date = pot
		.lines()
		.filter(|line| !line.trim().starts_with("\"POT-Creation-Date:"))
		.map(str::trim_end)
		.collect::<Vec<_>>()
		.join("\n");
	let mut entries: Vec<String> =
		without_date.split("\n\n").map(|entry| entry.trim().to_string()).filter(|entry| !entry.is_empty()).collect();
	entries.sort_unstable();
	entries
}

#[cfg(test)]
mod tests {
	use super::*;

	const POT: &str = "msgid \"\"\nmsgstr \"\"\n\"POT-Creation-Date: 2026-12-05 10:21-0700\\n\"\n\n#. TRANSLATORS: First\nmsgid \"One\"\nmsgstr \"\"\n\n#. TRANSLATORS: Second\nmsgid \"Two\"\nmsgstr \"\"\n";

	#[test]
	fn a_new_date_or_order_is_no_change() {
		let moved = POT.replace("2026-12-05 10:21-0700", "2026-12-09 21:26+0000").replace(
			"#. TRANSLATORS: First\nmsgid \"One\"\nmsgstr \"\"\n\n#. TRANSLATORS: Second\nmsgid \"Two\"\nmsgstr \"\"\n",
			"#. TRANSLATORS: Second\nmsgid \"Two\"\nmsgstr \"\"\n\n#. TRANSLATORS: First\nmsgid \"One\"\nmsgstr \"\"\n",
		);
		assert_ne!(moved, POT);
		assert!(same_entries(POT, &moved));
	}

	#[test]
	fn a_new_string_or_comment_is_a_change() {
		assert!(!same_entries(POT, &format!("{POT}\nmsgid \"Three\"\nmsgstr \"\"\n")));
		assert!(!same_entries(POT, &POT.replace("TRANSLATORS: Second", "TRANSLATORS: The second")));
	}
}
