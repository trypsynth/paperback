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
