use std::{
	fs::{self, File},
	path::{Path, PathBuf},
};

use zip::{ZipWriter, write::SimpleFileOptions};

pub const HTML_NAME: &str = "ui-test.html";
pub const TITLE: &str = "UI test book";
pub const H1: &str = "Paperback UI test";
pub const H2_FIRST: &str = "Introduction";
pub const H2_LAST: &str = "Conclusion";

pub fn write_html(dir: &Path) -> PathBuf {
	fs::create_dir_all(dir).expect("create fixture dir");
	let path = dir.join(HTML_NAME);
	let html = format!(
		"<!DOCTYPE html>\n<html><head><title>{TITLE}</title></head><body>\n\
		<p>This book exists for the UI tests.</p>\n\
		<h1>{H1}</h1>\n\
		<p>The first chapter follows.</p>\n\
		<h2>{H2_FIRST}</h2>\n\
		<p>Some introductory text with <a href=\"https://example.com\">a link</a>.</p>\n\
		<ul><li>First item</li><li>Second item</li></ul>\n\
		<h2>{H2_LAST}</h2>\n\
		<p>The last words of the book.</p>\n\
		</body></html>\n"
	);
	fs::write(&path, html).expect("write fixture");
	path
}

pub const COMIC_NAME: &str = "ui-test.cbz";
pub const COMIC_WORDS: &str = "quick brown fox";

pub fn write_comic(dir: &Path) -> PathBuf {
	use std::io::Write as _;
	fs::create_dir_all(dir).expect("create fixture dir");
	let path = dir.join(COMIC_NAME);
	let mut zip = ZipWriter::new(File::create(&path).expect("create comic"));
	zip.start_file("001.png", SimpleFileOptions::default()).expect("start page");
	zip.write_all(include_bytes!("ocr-sample.png")).expect("write page");
	zip.finish().expect("finish comic");
	path
}

pub const VERSIONS_NAME: &str = "ui-test-versions.epub";
pub const ENGLISH_TITLE: &str = "The Mill";
pub const DUTCH_TITLE: &str = "De molen";

const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:rendition="http://www.idpf.org/2013/rendition"><rootfiles>
<rootfile full-path="en.opf" media-type="application/oebps-package+xml" rendition:language="en" rendition:label="English"/>
<rootfile full-path="nl.opf" media-type="application/oebps-package+xml" rendition:language="nl" rendition:label="Nederlands"/>
<rootfile full-path="missing.opf" media-type="application/oebps-package+xml" rendition:language="de" rendition:label="Deutsch"/>
</rootfiles></container>"#;

/// A book in English, in a Dutch long enough to take a while to read, and in a German whose package document is missing.
pub fn write_versions(dir: &Path) -> PathBuf {
	use std::io::Write as _;
	fs::create_dir_all(dir).expect("create fixture dir");
	let path = dir.join(VERSIONS_NAME);
	let package = |title: &str, language: &str| {
		format!(
			r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:language>{language}</dc:language></metadata><manifest><item id="page" href="{language}.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="page"/></spine></package>"#
		)
	};
	let page = |title: &str, text: &str| {
		format!(
			r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>-</title></head><body><h1>{title}</h1>{text}</body></html>"#
		)
	};
	let files = [
		("META-INF/container.xml", CONTAINER.to_string()),
		("en.opf", package(ENGLISH_TITLE, "en")),
		("en.xhtml", page(ENGLISH_TITLE, "<p>The mill turns.</p>")),
		("nl.opf", package(DUTCH_TITLE, "nl")),
		("nl.xhtml", page(DUTCH_TITLE, &"<p>De molen draait.</p>".repeat(200_000))),
	];
	let mut zip = ZipWriter::new(File::create(&path).expect("create the book"));
	for (name, content) in files {
		zip.start_file(name, SimpleFileOptions::default()).expect("start a file");
		zip.write_all(content.as_bytes()).expect("write a file");
	}
	zip.finish().expect("finish the book");
	path
}

pub const LINK_LINE: &str = "A paragraph with a link to the top.";
pub const LINK_TEXT: &str = "a link";

/// A heading, `count` paragraphs with a link in each, and another heading.
pub fn write_links(dir: &Path, count: usize) -> PathBuf {
	fs::create_dir_all(dir).expect("create fixture dir");
	let path = dir.join("ui-test-links.html");
	let line = LINK_LINE.replace(LINK_TEXT, &format!("<a href=\"#top\">{LINK_TEXT}</a>"));
	let paragraphs = format!("<p>{line}</p>\n").repeat(count);
	let html = format!(
		"<!DOCTYPE html>\n<html><head><title>{TITLE}</title></head><body>\n<h1 id=\"top\">{H1}</h1>\n{paragraphs}<h2>{H2_LAST}</h2>\n</body></html>\n"
	);
	fs::write(&path, html).expect("write fixture");
	path
}
