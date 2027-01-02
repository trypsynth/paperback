use std::{
	collections::HashMap,
	io::{Read, Seek},
};

use braille_kit::cell::is_cell;
use roxmltree::{Document as XmlDocument, Node, NodeType, ParsingOptions};
use zip::ZipArchive;

use super::{
	spine::SectionMeta,
	toc::{convert_navpoint, parse_nav_item, parse_nav_list},
};
use crate::{
	document::{DocPos, TocItem},
	util::zip::read_zip_entry_by_name,
};

pub(super) fn build_epub_pages<R: Read + Seek>(
	archive: &mut ZipArchive<R>,
	nav_path: Option<&str>,
	ncx_path: Option<&str>,
	sections: &[SectionMeta],
	id_positions: &HashMap<String, DocPos>,
) -> Vec<TocItem> {
	let (items, source) = if let Some(nav_path) = nav_path {
		if let Some(items) = build_pages_from_nav_document(archive, nav_path, sections, id_positions) {
			(items, "nav")
		} else if let Some(items) = ncx_path.and_then(|p| build_pages_from_ncx(archive, p, sections, id_positions)) {
			(items, "ncx")
		} else {
			(Vec::new(), "none")
		}
	} else if let Some(ncx) = ncx_path {
		match build_pages_from_ncx(archive, ncx, sections, id_positions) {
			Some(items) => (items, "ncx"),
			None => (Vec::new(), "none"),
		}
	} else {
		(Vec::new(), "none")
	};
	tracing::debug!(source, items = items.len(), "epub page list built");
	items
}

fn build_pages_from_nav_document<R: Read + Seek>(
	archive: &mut ZipArchive<R>,
	nav_path: &str,
	sections: &[SectionMeta],
	id_positions: &HashMap<String, DocPos>,
) -> Option<Vec<TocItem>> {
	let nav_content = read_zip_entry_by_name(archive, nav_path).ok()?;
	let nav_doc =
		XmlDocument::parse_with_options(&nav_content, ParsingOptions { allow_dtd: true, ..ParsingOptions::default() })
			.ok()?;
	let nav_node = nav_doc.descendants().find(|node| {
		if node.node_type() != NodeType::Element || node.tag_name().name() != "nav" {
			return false;
		}
		node.attributes().any(|attr| {
			let attr_name = attr.name();
			let matches_name = attr_name.eq_ignore_ascii_case("epub:type")
				|| attr_name.eq_ignore_ascii_case("type")
				|| attr_name.eq_ignore_ascii_case("role");
			matches_name
				&& attr
					.value()
					.split_ascii_whitespace()
					.any(|part| part.eq_ignore_ascii_case("page-list") || part.eq_ignore_ascii_case("doc-pagelist"))
		})
	});
	let nav_node = nav_node?;
	let page = |node: Node| {
		let mut item = parse_nav_item(node, nav_path, sections, id_positions)?;
		if item.name.chars().any(is_cell)
			&& let Some(number) = print_number(node)
		{
			item.name = number;
		}
		Some(item)
	};
	let mut items = Vec::new();
	for child in nav_node.children() {
		match child.tag_name().name() {
			"ol" | "ul" => {
				items.extend(child.children().filter(|node| node.tag_name().name() == "li").filter_map(page));
			}
			"li" => items.extend(page(child)),
			_ => {}
		}
	}
	if items.is_empty() {
		items = parse_nav_list(nav_node, nav_path, sections, id_positions);
	}
	if items.is_empty() { None } else { Some(items) }
}

/// The number that an eBraille page list gives in `title` beside the one in braille.
fn print_number(item: Node) -> Option<String> {
	let mut links = item.descendants().filter(|node| node.tag_name().name() == "a");
	let number = links.find_map(|link| link.attribute("title"))?.trim();
	(!number.is_empty()).then(|| number.to_string())
}

fn build_pages_from_ncx<R: Read + Seek>(
	archive: &mut ZipArchive<R>,
	ncx_path: &str,
	sections: &[SectionMeta],
	id_positions: &HashMap<String, DocPos>,
) -> Option<Vec<TocItem>> {
	let ncx_content = read_zip_entry_by_name(archive, ncx_path).ok()?;
	let ncx_doc =
		XmlDocument::parse_with_options(&ncx_content, ParsingOptions { allow_dtd: true, ..ParsingOptions::default() })
			.ok()?;
	let page_list =
		ncx_doc.descendants().find(|n| n.node_type() == NodeType::Element && n.tag_name().name() == "pageList")?;
	let mut items = Vec::new();
	for page_target in page_list.children() {
		if page_target.node_type() == NodeType::Element
			&& page_target.tag_name().name() == "pageTarget"
			&& let Some(item) = convert_navpoint(page_target, sections, id_positions, ncx_path)
		{
			items.push(item);
		}
	}
	if items.is_empty() { None } else { Some(items) }
}

#[cfg(test)]
mod tests {
	use crate::{
		document::{MarkerType, ParserContext},
		parser::{
			Parser,
			epub::{EpubParser, fixture},
		},
		util::test_support::TempDir,
	};

	const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="EPUB/mill.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
	const PACKAGE: &str = r#"<package version="3.0" xmlns="http://www.idpf.org/2007/opf"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>The Mill</dc:title></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="ncx" href="mill.ncx" media-type="application/x-dtbncx+xml"/><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="one"/></spine></package>"#;
	const CHAPTER: &str = r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>-</title></head><body><p>Cover.</p><p id="p10">The mill turns.</p><p id="p12">The miller sings.</p></body></html>"#;
	const NAV: &str = r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>-</title></head><body><nav epub:type="page-list"><ol><li><a href="one.xhtml#p10">10</a></li><li><a href="one.xhtml#p12"> 12 </a></li></ol></nav></body></html>"#;
	const NAV_WITHOUT_PAGES: &str =
		r#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>-</title></head><body><p>-</p></body></html>"#;
	const NCX: &str = r#"<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/"><pageList><pageTarget><navLabel><text>10</text></navLabel><content src="one.xhtml#p10"/></pageTarget><pageTarget><navLabel><text>
12</text></navLabel><content src="one.xhtml#p12"/></pageTarget></pageList></ncx>"#;

	fn numbers(nav: &str) -> Vec<String> {
		let dir = TempDir::new("epub-pages");
		let files = [
			("META-INF/container.xml", CONTAINER),
			("EPUB/mill.opf", PACKAGE),
			("EPUB/nav.xhtml", nav),
			("EPUB/mill.ncx", NCX),
			("EPUB/one.xhtml", CHAPTER),
		];
		let book = fixture::write(&dir, &files.map(|(name, content)| (name, content.to_string())));
		let document = EpubParser.parse(&ParserContext::new(book)).expect("read the book");
		let pages = document.buffer.markers.iter().filter(|marker| marker.mtype == MarkerType::PageBreak);
		pages.map(|marker| marker.reference.clone()).collect()
	}

	#[test]
	fn pages_keep_the_numbers_of_the_page_list() {
		assert_eq!(numbers(NAV), ["10", "12"]);
		assert_eq!(numbers(NAV_WITHOUT_PAGES), ["10", "12"], "from the NCX");
	}
}
