use std::{
	collections::HashMap,
	fs,
	fs::File,
	io::{BufReader, Read, Seek},
	path::Path,
};

use anyhow::{Context, Result};
use roxmltree::{Document as XmlDocument, NodeType, ParsingOptions};
use zip::ZipArchive;

use crate::{
	document::{Document, Marker, MarkerType, ParserContext, Renditions},
	parser::{
		NotThisFormat, Parser, add_toc_heading_markers, align_toc_to_title_lines, drm_protected,
		ebraille::EbrailleParser,
		util::{path::extract_title_from_path, toc::build_toc_from_buffer},
	},
	t,
	util::{
		package as unpacked,
		zip::{entry_names, read_zip_entry_by_name},
	},
};

mod cfi;
mod drm;
mod href;
mod package;
mod pages;
mod renditions;
mod spine;
mod toc;

use package::{ManifestItem, parse_package};
use pages::build_epub_pages;
use renditions::Mapping;
#[cfg(test)]
pub(crate) use renditions::fixture;
pub(crate) use renditions::{Container, parse_container, read_container};
use spine::{PageOptions, convert_spine_items};
use toc::build_epub_toc;

pub struct EpubParser;

impl Parser for EpubParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		let path = Path::new(&context.file_path);
		if !unpacked::is_package_document(path) {
			return parse_epub(context);
		}
		// An unpacked EPUB, opened by its package document, is read from a zip of it; a DAISY or eBraille book's package is left to its own parser.
		let opf = String::from_utf8_lossy(&fs::read(path)?).into_owned();
		if unpacked::is_daisy_package(&opf) || unpacked::is_braille_package(&opf) {
			return Err(NotThisFormat("A DAISY or eBraille package").into());
		}
		let copy = unpacked::zip_copy(path, "epub", &unpacked::cache_root())?;
		let opened = path.strip_prefix(&copy.root).map(|path| path.to_string_lossy().replace('\\', "/")).ok();
		let rendition = context.rendition.clone().or_else(|| opened.clone());
		let package = rendition.as_ref().and_then(|rendition| fs::read_to_string(copy.root.join(rendition)).ok());
		let zipped = ParserContext { file_path: copy.zip.to_string_lossy().into_owned(), rendition, ..context.clone() };
		let parser: &dyn Parser =
			if package.is_some_and(|package| unpacked::is_braille_package(&package)) { &EbrailleParser } else { self };
		let mut document = parser.parse(&zipped)?.with_usual_rendition(opened.as_deref());
		unpacked::point_images_at(&mut document, &copy.root);
		Ok(document)
	}
}

/// A zip of web pages, as newspapers for blind readers come: each page is read in the order the zip holds them, as a book's spine would be, so each page's own links and contents go where they should. The zip's order is the publisher's, as names need not sort the main paper ahead of its supplements.
pub(crate) fn parse_html_zip(context: &ParserContext) -> Result<Document> {
	let file =
		File::open(&context.file_path).with_context(|| format!("Failed to open ZIP file '{}'", context.file_path))?;
	let archive = ZipArchive::new(BufReader::new(file))
		.with_context(|| format!("Failed to read ZIP archive '{}'", context.file_path))?;
	let pages: Vec<String> = entry_names(&archive)
		.filter(|name| {
			let lower = name.to_ascii_lowercase();
			[".html", ".htm", ".xhtml"].iter().any(|extension| lower.ends_with(extension))
		})
		.map(String::from)
		.collect();
	if pages.is_empty() {
		return Err(NotThisFormat("A zip with no web pages").into());
	}
	let manifest: HashMap<String, ManifestItem> = pages
		.iter()
		.map(|path| {
			let item = ManifestItem {
				id: path.clone(),
				path: path.clone(),
				media_type: "application/xhtml+xml".to_string(),
				properties: Vec::new(),
			};
			(path.clone(), item)
		})
		.collect();
	let conversion = convert_spine_items(
		&context.file_path,
		&archive.metadata(),
		&manifest,
		&pages,
		&HashMap::new(),
		PageOptions { render_tables_inline: context.render_tables_inline, items_have_marks: false },
	);
	if conversion.sections.is_empty() {
		// TRANSLATORS: Error shown when a ZIP file contains no readable Word document content
		anyhow::bail!(t("No readable content found in the ZIP archive"));
	}
	let toc_items = build_toc_from_buffer(&conversion.buffer);
	let mut document = Document::new().with_title(extract_title_from_path(&context.file_path));
	document.set_buffer(conversion.buffer);
	document.id_positions = conversion.id_positions;
	document.manifest_items = manifest.into_values().map(|item| (item.id, item.path)).collect();
	document.spine_items = pages;
	document.toc_items = toc_items;
	tracing::debug!(path = %context.file_path, pages = document.spine_items.len(), "parsed zip of web pages");
	Ok(document)
}

/// The book in the rendition the context asks for, for one that holds several, such as eBraille's braille and print, or in the one that suits the reader. The default takes the place of one that suits but can't be read.
pub(crate) fn parse_epub(context: &ParserContext) -> Result<Document> {
	tracing::debug!(path = %context.file_path, "parsing epub");
	let file =
		File::open(&context.file_path).with_context(|| format!("Failed to open EPUB file '{}'", context.file_path))?;
	let mut archive = ZipArchive::new(BufReader::new(file))
		.with_context(|| format!("Failed to read EPUB as zip '{}'", context.file_path))?;
	if drm::chapters_are_encrypted(&mut archive) {
		tracing::warn!(path = %context.file_path, "epub is encrypted with DRM");
		return Err(drm_protected());
	}
	let mut container = read_container(&mut archive)?;
	if container.renditions.len() > 1 {
		container.describe(&mut archive);
	}
	let rendition = context.rendition.as_deref();
	let current = container
		.select(rendition, context.rendition_language.as_deref())
		// TRANSLATORS: Error shown when an EPUB's container.xml is missing its rootfile reference
		.ok_or_else(|| anyhow::anyhow!(t("rootfile not found in container.xml")))?;
	match parse_rendition(context, &mut archive, &container, current) {
		Err(error) if current > 0 && rendition != Some(&container.renditions[current].path) => {
			tracing::warn!(path = %context.file_path, %error, "the rendition selected could not be read; reading the default");
			parse_rendition(context, &mut archive, &container, 0)
		}
		parsed => parsed,
	}
}

fn parse_rendition<R: Read + Seek>(
	context: &ParserContext,
	archive: &mut ZipArchive<R>,
	container: &Container,
	current: usize,
) -> Result<Document> {
	let container_path = container.renditions[current].path.clone();
	let opf_content = read_zip_entry_by_name(archive, &container_path)?;
	let opf_dir = container_path.rfind('/').map_or(String::new(), |i| container_path[..i].to_string());
	let opf_doc =
		XmlDocument::parse_with_options(&opf_content, ParsingOptions { allow_dtd: true, ..ParsingOptions::default() })
			.context("Failed to parse OPF document")?;
	let package_node = opf_doc
		.descendants()
		.find(|n| n.node_type() == NodeType::Element && n.tag_name().name() == "package")
		// TRANSLATORS: Error shown when an EPUB's OPF document has no <package> element
		.ok_or_else(|| anyhow::anyhow!(t("OPF package element missing")))?;
	let (manifest, spine, nav_path, ncx_path, metadata) = parse_package(package_node, &opf_dir);
	let mapping = Mapping::read(archive, container, &container_path, package_node, &manifest);
	let mut conversion = convert_spine_items(
		&context.file_path,
		&archive.metadata(),
		&manifest,
		&spine,
		&mapping.pages,
		PageOptions {
			render_tables_inline: context.render_tables_inline,
			items_have_marks: unpacked::is_braille_package(&opf_content),
		},
	);
	if conversion.sections.is_empty() {
		let reason = if conversion.conversion_errors.is_empty() {
			// TRANSLATORS: Reason given when an EPUB has no spine items that could be read
			t("no readable spine items")
		} else {
			// TRANSLATORS: Reason given when EPUB spine items failed to convert; {} is a comma-separated list of underlying errors
			t("failed to convert spine items: {}").replace("{}", &conversion.conversion_errors.join(", "))
		};
		tracing::warn!(path = %context.file_path, reason = %reason, "epub has no readable content");
		// TRANSLATORS: Error shown when an EPUB has no readable content; {} is the specific reason (see the two messages above)
		anyhow::bail!(t("EPUB has no readable content ({})").replace("{}", &reason));
	}
	let places = mapping.places(&mut conversion);
	let title = metadata
		.title
		.filter(|t| !t.trim().is_empty())
		.unwrap_or_else(|| {
			let fallback = extract_title_from_path(&context.file_path);
			tracing::debug!(path = %context.file_path, title = %fallback, "epub metadata title missing, using filename derived title");
			fallback
		});
	let author = metadata.author.unwrap_or_default();
	let mut toc_items = build_epub_toc(
		archive,
		nav_path.as_deref(),
		ncx_path.as_deref(),
		&conversion.sections,
		&conversion.id_positions,
	);
	let page_items = build_epub_pages(
		archive,
		nav_path.as_deref(),
		ncx_path.as_deref(),
		&conversion.sections,
		&conversion.id_positions,
	);
	let section_count = conversion.sections.len();
	let toc_count = toc_items.len();
	let page_count = page_items.len();
	for page in page_items {
		conversion.buffer.add_marker(Marker::new(MarkerType::PageBreak, page.offset).with_text(page.name));
	}
	let manifest_items: HashMap<String, String> =
		manifest.values().map(|item| (item.id.clone(), item.path.clone())).collect();
	align_toc_to_title_lines(&conversion.buffer, &mut toc_items);
	add_toc_heading_markers(&mut conversion.buffer, &toc_items);
	let mut document = Document::new().with_title(title).with_author(author);
	document.set_buffer(conversion.buffer);
	document.id_positions = conversion.id_positions;
	document.spine_items = spine;
	document.manifest_items = manifest_items;
	document.toc_items = toc_items;
	if container.renditions.len() > 1 {
		let all = container.renditions.clone();
		document.renditions = Some(Renditions { all, current, usual: 0, mapping: mapping.id, places });
	}
	tracing::debug!(
		path = %context.file_path,
		sections = section_count,
		toc_items = toc_count,
		page_items = page_count,
		"epub parsed successfully"
	);
	Ok(document)
}
