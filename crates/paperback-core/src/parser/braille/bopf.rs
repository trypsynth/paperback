//! NLS BARD's braille books: a zip, or a folder, of BRF volumes and a braille package (`.bopf`), an Open eBook 1.0 package that names the book, its braille code and its volumes in order.
//!
//! The code is in `brl:brailleCode` ("EBAE") in older packages and `brl:code` ("ueb") in newer ones, with the grade in `brl:contractionLevel`, and `dc:Format` says it again ("BRF/UEB contracted"). Reading a book with the table its code names matters most for the many older books in EBAE, which UEB, the reader's table by default, garbles.
use std::path::Path;

use anyhow::Result;
use braille_kit::bard::{self, Book};

use super::{Page, back_translate, likeliest_pages, tables, volume_toc};
use crate::{
	document::{BrailleSource, Document, ParserContext},
	parser::{NotThisFormat, Parser, util::path::extract_title_from_path},
};

pub struct BopfParser;

impl Parser for BopfParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		let path = Path::new(&context.file_path);
		let book = if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip")) {
			bard::read_zip(path)
		} else {
			bard::read_folder(path)
		};
		let Book { package, volumes } = match book {
			Ok(book) => book,
			Err(braille_kit::Error::NotBard) => return Err(NotThisFormat("A zip without a braille package").into()),
			Err(error) => {
				return Err(anyhow::Error::new(error).context(format!("Failed to read '{}'", context.file_path)));
			}
		};
		let named = if context.braille_table_fixed { None } else { tables::table_for_code(package.braille_code()) };
		let table = named.unwrap_or(context.braille_table);
		tracing::debug!(path = %context.file_path, table, volumes = volumes.len(), "parsing BARD braille book");
		let (translator, braille_ascii) = tables::back_translator(table)?;
		let context = ParserContext { braille_table: table, ..context.clone() };
		let volumes: Vec<Vec<Page>> =
			volumes.iter().map(|bytes| likeliest_pages(bytes, &braille_ascii, &translator, table)).collect();
		let pages: Vec<Page> = volumes.iter().flatten().cloned().collect();
		let buffer = back_translate(&pages, None, &translator, &context);
		let toc = if volumes.len() > 1 { volume_toc(&volumes, &buffer) } else { Vec::new() };
		let title = Some(package.title)
			.filter(|title| !title.is_empty())
			.unwrap_or_else(|| extract_title_from_path(&context.file_path));
		let mut document = Document::new().with_title(title).with_author(package.author);
		document.set_buffer(buffer);
		document.toc_items = toc;
		document.braille_source = Some(BrailleSource::read_with(table));
		Ok(document)
	}
}

/// The table of the book a lone volume belongs to, named by the braille package beside it that lists it.
pub(super) fn table_beside(volume: &Path) -> Option<&'static str> {
	tables::table_for_code(bard::package_beside(volume)?.braille_code())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::util::test_support::TempDir;

	const EBAE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<package xmlns="http://openebook.org/namespaces/oeb-package/1.0/" xmlns:dc="http://purl.org/dc/elements/1.0/">
<metadata><dc-metadata><dc:Title>Cooking without looking :</dc:Title><dc:Creator role="aut">Tipps, Esther Knudson</dc:Creator><dc:Language>en</dc:Language><dc:Format>BRF/EBAE contracted</dc:Format></dc-metadata>
<x-metadata><meta name="brl:brailleCode" content="EBAE"/><meta name="brl:contractionLevel" content="2"/></x-metadata></metadata>
<manifest><item id="vol1" href="13478v01.brf" media-type="text/brf"/><item id="vol2" href="13478v02.brf" media-type="text/brf"/><item id="bopf" href="13478.bopf" media-type="text/xml"/></manifest>
<spine><itemref idref="vol1"/><itemref idref="vol2"/></spine></package>"#;

	const UEB: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE package PUBLIC "+//ISBN 0-9673008-1-9//DTD OEB 1.0.1 Package//EN" "oebpkg101.dtd">
<package unique-identifier="uid" xmlns="http://openebook.org/namespaces/oeb-package/1.0/">
<metadata><dc-metadata xmlns:dc="http://purl.org/dc/elements/1.0/"><dc:Creator>Kwan, Kevin</dc:Creator><dc:Title>Crazy rich Asians</dc:Title><dc:Language>en</dc:Language><dc:Format>BRF/UEB contracted</dc:Format></dc-metadata>
<x-metadata><meta name="brl:code" content="ueb"></meta><meta name="brl:contractionLevel" content="2"></meta></x-metadata></metadata>
<manifest><item media-type="text/xml" id="bopf" href="26528.bopf"></item><item media-type="text/plain" id="brf01" href="26528v01.brf"></item><item media-type="text/plain" id="brf02" href="26528v02.brf"></item></manifest>
<spine><itemref idref="brf01"></itemref><itemref idref="brf02"></itemref></spine></package>"#;

	fn table(package: &str) -> Option<&'static str> {
		tables::table_for_code(bard::Package::parse(package).expect("a package").braille_code())
	}

	#[test]
	fn reads_an_older_package_naming_ebae() {
		assert_eq!(table(EBAE), Some("en-us-g2.ctb"));
	}

	#[test]
	fn reads_a_newer_package_naming_ueb_with_a_doctype() {
		assert_eq!(table(UEB), Some("en-ueb-g2.ctb"));
	}

	#[test]
	fn takes_the_code_from_the_format_when_no_meta_names_it() {
		assert_eq!(
			table(
				&UEB.replace(
					r#"<meta name="brl:code" content="ueb"></meta><meta name="brl:contractionLevel" content="2"></meta>"#,
					"",
				)
				.replace("UEB contracted", "UEB uncontracted"),
			),
			Some("en-ueb-g1.ctb")
		);
	}

	#[test]
	fn a_lone_volume_takes_the_table_of_the_package_that_lists_it() {
		let dir = TempDir::new("bopf-beside");
		dir.write_str("13478.bopf", EBAE);
		dir.write_str("26528.bopf", UEB);
		let volume = dir.write_str("26528v02.brf", ",HELLO\r\n");
		assert_eq!(table_beside(Path::new(&volume)), Some("en-ueb-g2.ctb"));
		let other = dir.write_str("13478v01.brf", ",HELLO\r\n");
		assert_eq!(table_beside(Path::new(&other)), Some("en-us-g2.ctb"));
		let unlisted = dir.write_str("other.brf", ",HELLO\r\n");
		assert_eq!(table_beside(Path::new(&unlisted)), None);
	}
}
