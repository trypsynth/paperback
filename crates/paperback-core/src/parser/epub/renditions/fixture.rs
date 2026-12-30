use std::{fs::File, io::Write};

use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{
	document::{DocPos, ParseSettings},
	session::DocumentSession,
	util::test_support::TempDir,
};

pub(crate) const ENGLISH: &str = "EPUB/en.opf";
pub(crate) const DUTCH: &str = "EPUB/nl.opf";
pub(crate) const GERMAN: &str = "EPUB/de.opf";

const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:rendition="http://www.idpf.org/2013/rendition"><rootfiles>
<rootfile full-path="EPUB/en.opf" media-type="application/oebps-package+xml" rendition:language="en" rendition:label="Mill, English"/>
<rootfile full-path="EPUB/nl.opf" media-type="application/oebps-package+xml" rendition:language="nl" rendition:label="Molen, Nederlands"/>
<rootfile full-path="EPUB/de.opf" media-type="application/oebps-package+xml" rendition:language="de"/>
</rootfiles><links><link rel="mapping" href="EPUB/mapping.xhtml" media-type="application/xhtml+xml"/></links></container>"#;

/// One list per place: the title, the four verses with the second chapter's title before the last.
pub(crate) const MAPPING: &str = r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><meta name="epub.multiple.renditions.version" content="1.0"/></head><body><nav epub:type="resource-map">
<ul><li><a href="en.opf#epubcfi(/6/2!/4/2[title])"/></li><li><a href="nl.opf#epubcfi(/6/2!/4/2[title])"/></li><li><a href="de.opf#epubcfi(/6/2!/4/2)"/></li></ul>
<ul><li><a href="en.opf#epubcfi(/6/2!/4/4[v1])"/></li><li><a href="nl.opf#epubcfi(/6/2!/4/4[v1])"/></li><li><a href="de.opf#epubcfi(/6/2!/4/4/1:0)"/></li></ul>
<ul><li><a href="en.opf#epubcfi(/6/2!/4/6[v2])"/></li><li><a href="nl.opf#epubcfi(/6/2!/4/6[v2-3])"/></li><li><a href="de.opf#epubcfi(/6/2!/4/4/1:17)"/></li></ul>
<ul><li><a href="en.opf#epubcfi(/6/2!/4/10[v3])"/></li><li><a href="nl.opf#epubcfi(/6/2!/4/6[v2-3])"/></li><li><a href="de.opf#epubcfi(/6/2!/4/6)"/></li></ul>
<ul><li><a href="en.opf#epubcfi(/6/4[two]!)"/></li><li><a href="nl/two.xhtml" epub:rendition="nl.opf"/></li><li><a href="de.opf#epubcfi(/6/4)"/></li></ul>
<ul><li><a href="en.opf#epubcfi(/6/4[two]!/4/4[v4])"/></li><li><a href="nl/two.xhtml#v4" epub:rendition="nl.opf"/></li><li><a href="de.opf#epubcfi(/6/4!/4/4)"/></li></ul>
</nav></body></html>"#;

fn package(title: &str, language: &str) -> String {
	format!(
		r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:language>{language}</dc:language></metadata><manifest><item id="one" href="{language}/one.xhtml" media-type="application/xhtml+xml"/><item id="two" href="{language}/two.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref id="one-ref" idref="one"/><itemref id="two" idref="two"/></spine></package>"#
	)
}

fn page(body: &str) -> String {
	format!(r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>-</title></head><body>{body}</body></html>"#)
}

/// A book in three languages: the Dutch joins two verses in one, and the German has no ids.
pub(crate) fn files() -> Vec<(&'static str, String)> {
	vec![
		("META-INF/container.xml", CONTAINER.to_string()),
		("EPUB/mapping.xhtml", MAPPING.to_string()),
		(ENGLISH, package("The Mill", "en")),
		(DUTCH, package("De molen", "nl")),
		(GERMAN, package("Die Mühle", "de")),
		(
			"EPUB/en/one.xhtml",
			page(
				r#"<h1 id="title">The Mill</h1><p id="v1">The mill turns.</p><p id="v2">The miller sings.</p><h2>Weather</h2><p id="v3">Rain falls.</p>"#,
			),
		),
		("EPUB/en/two.xhtml", page(r#"<h1>The River</h1><p id="v4">The river runs.</p>"#)),
		(
			"EPUB/nl/one.xhtml",
			page(
				r#"<h1 id="title">De molen</h1><p id="v1">De molen draait.</p><p id="v2-3">De molenaar zingt en het regent.</p>"#,
			),
		),
		("EPUB/nl/two.xhtml", page(r#"<h1>De rivier</h1><p id="v4">De rivier stroomt.</p>"#)),
		("EPUB/de/one.xhtml", page("<h1>Die Mühle</h1><p>Die Mühle dreht. Der Müller singt.</p><p>Regen fällt.</p>")),
		("EPUB/de/two.xhtml", page("<h1>Der Fluss</h1><p>Der Fluss fließt.</p>")),
	]
}

pub(crate) fn write(dir: &TempDir, files: &[(&str, String)]) -> String {
	let path = dir.join_str("mill.epub");
	let mut zip = ZipWriter::new(File::create(&path).expect("create the book"));
	for (name, content) in files {
		zip.start_file(*name, SimpleFileOptions::default()).expect("start a file");
		zip.write_all(content.as_bytes()).expect("write a file");
	}
	zip.finish().expect("finish the book");
	path
}

pub(crate) fn open(dir: &TempDir, files: &[(&str, String)], rendition: &str) -> DocumentSession {
	let settings = ParseSettings { rendition: Some(rendition.to_string()), ..ParseSettings::default() };
	DocumentSession::new(&write(dir, files), "", "", settings).expect("open the book")
}

/// Where `words` start.
pub(crate) fn on(session: &DocumentSession, words: &str) -> DocPos {
	let content = session.content();
	DocPos::from_raw(content[..content.find(words).expect("the words")].chars().count())
}
