use std::{env, error::Error, fmt::Write as _, fs, path::Path};

use patois::language_name;
use patois_build::po::PoDocument;
use shipfitter::docs::{Page, Readme, bcp47, convert, markdown_to_html, readmes};

use crate::workspace::{crate_version, project_root};

const TITLE: &str = "Paperback Documentation";
const SITE: &str = "https://paperback.dev";

pub fn write_app_readmes(out_dir: &Path) -> Result<(), Box<dyn Error>> {
	fs::create_dir_all(out_dir)?;
	for readme in readmes(&project_root().join("doc"))? {
		let lang = bcp47(&readme.code);
		convert(
			&readme.path,
			&out_dir.join(readme.html_name()),
			&Page { lang: &lang, title: TITLE, ..Page::default() },
		)?;
	}
	Ok(())
}

/// The manual's list of the file types Paperback opens, as the home page's list, so the two can't disagree.
pub fn site_formats() -> Result<(), Box<dyn Error>> {
	let readme = fs::read_to_string(project_root().join("doc/readme.md"))?;
	let items = format_items(&readme);
	if items.is_empty() {
		return Err("the manual has no list under \"Currently supported file types\"".into());
	}
	let path = project_root().join("web/_includes/formats.liquid");
	let html = items.iter().fold(String::new(), |mut html, item| {
		let _ = writeln!(html, "<li>{item}</li>");
		html
	});
	fs::write(&path, html)?;
	println!("wrote {} formats to {}", items.len(), path.display());
	Ok(())
}

/// Each format's name from the manual's list, without the extensions and the details after it, in alphabetical order.
fn format_items(readme: &str) -> Vec<String> {
	let mut items: Vec<String> = readme
		.lines()
		.skip_while(|line| line.trim() != "## Currently supported file types")
		.skip(1)
		.take_while(|line| !line.starts_with("## "))
		.filter_map(|line| line.strip_prefix("* "))
		.map(|item| {
			let end = [item.find(" ("), item.find(", ")].into_iter().flatten().min().unwrap_or(item.len());
			item[..end].replace('`', "").replace('&', "&amp;").replace('<', "&lt;")
		})
		.collect();
	items.sort_by_key(|item| item.to_lowercase());
	items
}

/// Runs after cobalt has built the rest of the site, writing into it.
pub fn site_docs() -> Result<(), Box<dyn Error>> {
	let out_dir = env::args().nth(2).map_or_else(|| project_root().join("web/_site"), Into::into);
	fs::create_dir_all(&out_dir)?;
	let readmes = readmes(&project_root().join("doc"))?;
	let released =
		version_parts(&crate_version(&project_root(), "paperback")?).ok_or("the workspace version isn't a version")?;
	let head = site_head(&readmes);
	let changelog = without_unreleased(&fs::read_to_string(project_root().join("doc/changelog.md"))?, &released);
	let before_body = "<p><a href=\"/\">&larr; paperback.dev</a></p>\n";
	let page = Page { title: "Paperback Changelog", toc_depth: 2, before_body, ..Page::default() };
	fs::write(out_dir.join("changelog.html"), markdown_to_html(&changelog, &page))?;
	for readme in &readmes {
		let lang = bcp47(&readme.code);
		let page = Page { lang: &lang, title: TITLE, head: &head, before_body, ..Page::default() };
		let markdown = without_unreleased(&fs::read_to_string(&readme.path)?, &released);
		let html = markdown_to_html(&markdown, &page);
		// The page template has no place after the document, so the picker goes in before the body closes.
		let end = html.rfind("</body>").ok_or("the guide page has no </body>")?;
		let html = format!("{}{}{}", &html[..end], language_picker(&readmes, &readme.code), &html[end..]);
		fs::write(out_dir.join(readme.html_name()), html)?;
		println!("built {} from {}", readme.html_name(), readme.path.file_name().unwrap_or_default().to_string_lossy());
	}
	Ok(())
}

/// Leaves out the changelog of any version newer than the workspace's, so master's draft stays off the site until the release bumps the version.
fn without_unreleased(markdown: &str, released: &[u32]) -> String {
	let mut kept = String::with_capacity(markdown.len());
	let mut skipped_level = None;
	for line in markdown.split_inclusive('\n') {
		let level = line.bytes().take_while(|&byte| byte == b'#').count();
		let is_heading = level > 0 && line.as_bytes().get(level) == Some(&b' ');
		if is_heading && skipped_level.is_none_or(|skipped| level <= skipped) {
			let is_unreleased = level > 1 && heading_version(line).is_some_and(|version| version.as_slice() > released);
			skipped_level = is_unreleased.then_some(level);
		}
		if skipped_level.is_none() {
			kept.push_str(line);
		}
	}
	kept
}

/// Translations put the number anywhere in the heading: "Version 1.2", "1.2-es verzió", "バージョン1.2".
fn heading_version(heading: &str) -> Option<Vec<u32>> {
	heading.split(|c: char| !(c.is_ascii_digit() || c == '.')).find_map(version_parts)
}

fn version_parts(text: &str) -> Option<Vec<u32>> {
	let parts: Vec<u32> = text.trim_matches('.').split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
	(parts.len() >= 2).then_some(parts)
}

/// `x-default` is English, which is also where a language with no manual should land.
fn site_head(readmes: &[Readme]) -> String {
	let mut head = String::new();
	for readme in readmes {
		let _ = writeln!(
			head,
			"<link rel=\"alternate\" hreflang=\"{}\" href=\"{SITE}/{}\">",
			bcp47(&readme.code),
			readme.html_name()
		);
	}
	let _ = writeln!(head, "<link rel=\"alternate\" hreflang=\"x-default\" href=\"{SITE}/readme.html\">");
	head.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"color-scheme\" content=\"light dark\">\n<link rel=\"stylesheet\" href=\"/css/site.css\">\n");
	head
}

/// Closed at the foot of the page, as scribeit.io has it, so the list doesn't stand between the reader and the guide. Each name carries its own `lang` so a screen reader says "日本語" in a Japanese voice rather than spelling it out in the page's.
fn language_picker(readmes: &[Readme], current: &str) -> String {
	let label = word_for_language(current);
	let mut bar = format!(
		"<footer class=\"language-picker\">\n<details>\n<summary>{label}</summary>\n<nav aria-label=\"{label}\">\n<ul>\n"
	);
	for readme in readmes {
		let tag = bcp47(&readme.code);
		let name = language_name(&readme.code);
		if readme.code == current {
			let _ = writeln!(bar, "<li><span lang=\"{tag}\" aria-current=\"true\">{name}</span></li>");
		} else {
			let _ = writeln!(
				bar,
				"<li><a href=\"/{}\" lang=\"{tag}\" hreflang=\"{tag}\">{name}</a></li>",
				readme.html_name()
			);
		}
	}
	bar.push_str("</ul>\n</nav>\n</details>\n</footer>\n");
	bar
}

/// "Language" in the page's own language, from the app's translation of it, so the picker is found by someone who can read the page.
fn word_for_language(code: &str) -> String {
	fs::read_to_string(project_root().join("po").join(format!("{code}.po")))
		.ok()
		.and_then(|po| {
			PoDocument::parse(&po).entries.into_iter().find(|entry| entry.msgid == "Language").map(|entry| entry.msgstr)
		})
		.filter(|word| !word.is_empty())
		.unwrap_or_else(|| "Language".to_string())
}

#[cfg(test)]
mod tests {
	use super::{format_items, without_unreleased};

	#[test]
	fn takes_each_formats_name_from_the_manuals_list() {
		let readme = "## Features\n\n* Tabs.\n\n## Currently supported file types\n\nParagraph.\n\n* PDF documents (`.pdf`)\n* Manual pages, both `man` and BSD `mdoc` (`.1`)\n* eBraille books, read in print (`.ebrl`)\n\n## Scanning\n\n* Not a format.\n";
		assert_eq!(format_items(readme), ["eBraille books", "Manual pages", "PDF documents"]);
	}

	const README: &str = "# Paperback\n\n## Changelog\n\n### Version 1.2\n\n#### Added\n* Read aloud.\n\n### Version 1.1\n\n* OCR on Linux.\n";

	#[test]
	fn the_changelog_of_an_unreleased_version_is_left_out() {
		assert_eq!(
			without_unreleased(README, &[1, 1, 0]),
			"# Paperback\n\n## Changelog\n\n### Version 1.1\n\n* OCR on Linux.\n"
		);
	}

	#[test]
	fn an_unreleased_version_in_the_changelogs_own_file_goes_with_its_headings() {
		let changelog = "# Paperback changelog\n\n## Version 1.2\n\n### Added\n* Read aloud.\n\n## Version 1.1\n\n### Added\n* OCR.\n";
		assert_eq!(
			without_unreleased(changelog, &[1, 1, 0]),
			"# Paperback changelog\n\n## Version 1.1\n\n### Added\n* OCR.\n"
		);
	}

	#[test]
	fn a_released_version_shows_however_a_translation_writes_it() {
		assert_eq!(without_unreleased(README, &[1, 2, 0]), README);
		let hungarian = "## Változásnapló\n\n### 1.2-es verzió\n\n* Új.\n\n### 1.1-es verzió\n\n* Régi.\n";
		assert_eq!(without_unreleased(hungarian, &[1, 1, 0]), "## Változásnapló\n\n### 1.1-es verzió\n\n* Régi.\n");
		assert_eq!(without_unreleased("### バージョン1.2\n\n* 新規\n", &[1, 1, 0]), "");
	}
}
