//! The renditions of a book, as EPUB 3 Multiple-Rendition Publications gives them: which there are, and where the places its mapping document links are in the one that is read.

use std::{
	collections::HashMap,
	io::{Read, Seek},
};

use anyhow::{Context, Result};
use roxmltree::{Document as XmlDocument, Node, ParsingOptions};
use zip::ZipArchive;

use super::{
	cfi::{Cfi, MARK, Path, mark},
	href::{resolve_href, split_href},
	package::ManifestItem,
	spine::SpineConversionResult,
};
use crate::{
	document::{DocPos, Rendition, hash},
	util::zip::read_zip_entry_by_name,
};

const NAMESPACE: &str = "http://www.idpf.org/2013/rendition";
const OPS: &str = "http://www.idpf.org/2007/ops";
const PACKAGE_TYPE: &str = "application/oebps-package+xml";

/// What `container.xml` says of a book: its renditions, the default first, and the document that links places in them.
#[derive(Debug)]
pub(crate) struct Container {
	pub(crate) renditions: Vec<Rendition>,
	pub(crate) mapping: Option<String>,
}

pub(crate) fn read_container<R: Read + Seek>(archive: &mut ZipArchive<R>) -> Result<Container> {
	let container = read_zip_entry_by_name(archive, "META-INF/container.xml")
		.context("Failed to read META-INF/container.xml in EPUB")?;
	parse_container(&container)
}

pub(crate) fn parse_container(container: &str) -> Result<Container> {
	let document = parse_xml(container).context("Failed to parse container.xml")?;
	let elements = |name: &'static str| {
		document.descendants().filter(move |node| node.is_element() && node.tag_name().name() == name)
	};
	let (packages, others): (Vec<_>, Vec<_>) = elements("rootfile")
		.partition(|rootfile| rootfile.attribute("media-type").is_none_or(|media_type| media_type == PACKAGE_TYPE));
	let rootfiles = if packages.is_empty() { others } else { packages };
	let renditions = rootfiles
		.into_iter()
		.filter_map(|rootfile| {
			let attribute = |name| rootfile.attribute((NAMESPACE, name)).map(|value| value.trim().to_string());
			Some(Rendition {
				path: rootfile.attribute("full-path")?.to_string(),
				label: attribute("label").unwrap_or_default(),
				language: attribute("language"),
				layout: attribute("layout"),
				access_modes: attribute("accessMode")
					.map(|modes| modes.split_whitespace().map(str::to_string).collect())
					.unwrap_or_default(),
				media: attribute("media"),
			})
		})
		.collect();
	let mapping = elements("link")
		.find(|link| link.attribute("rel").is_some_and(|rel| rel.split_whitespace().any(|rel| rel == "mapping")))
		.and_then(|link| link.attribute("href"))
		.map(|href| split_href(href).0);
	Ok(Container { renditions, mapping })
}

pub(super) fn parse_xml(xml: &str) -> Result<XmlDocument<'_>, roxmltree::Error> {
	XmlDocument::parse_with_options(xml, ParsingOptions { allow_dtd: true, ..ParsingOptions::default() })
}

impl Container {
	/// Names the renditions the container gives no label by the title in their package document.
	pub(super) fn describe<R: Read + Seek>(&mut self, archive: &mut ZipArchive<R>) {
		for rendition in self.renditions.iter_mut().filter(|rendition| rendition.label.is_empty()) {
			let package = read_zip_entry_by_name(archive, &rendition.path).unwrap_or_default();
			let Ok(package) = parse_xml(&package) else { continue };
			let title = package.descendants().find(|node| node.is_element() && node.tag_name().name() == "title");
			rendition.label = title.and_then(|title| title.text()).unwrap_or_default().trim().to_string();
		}
		let labels: Vec<String> = self.renditions.iter().map(|rendition| rendition.label.clone()).collect();
		for rendition in &mut self.renditions {
			if rendition.label.is_empty() {
				rendition.label.clone_from(&rendition.path);
			} else if labels.iter().filter(|label| **label == rendition.label).count() > 1 {
				rendition.label = format!("{} ({})", rendition.label, rendition.path);
			}
		}
	}

	/// The rendition whose package document is `wanted`, or else the default.
	pub(super) fn select(&self, wanted: Option<&str>) -> Option<usize> {
		let asked = self.renditions.iter().position(|rendition| Some(rendition.path.as_str()) == wanted);
		asked.or_else(|| (!self.renditions.is_empty()).then_some(0))
	}
}

/// The places the mapping document links in one rendition, before its pages are read.
#[derive(Default)]
pub(super) struct Mapping {
	/// Tells it from the mapping of another file.
	pub(super) id: String,
	/// A page, or `page#id`.
	links: Vec<Option<String>>,
	/// The pages that got ids for places without one.
	pub(super) pages: HashMap<String, String>,
}

impl Mapping {
	/// `package` is the package document of the rendition at `path`.
	pub(super) fn read<R: Read + Seek>(
		archive: &mut ZipArchive<R>,
		container: &Container,
		path: &str,
		package: Node<'_, '_>,
		manifest: &HashMap<String, ManifestItem>,
	) -> Self {
		let Some(mapping_path) = &container.mapping else { return Self::default() };
		let mapping = read_zip_entry_by_name(archive, mapping_path).unwrap_or_default();
		let document = match parse_xml(&mapping) {
			Ok(document) => document,
			Err(error) => {
				tracing::warn!(%error, "the mapping document of an epub could not be read");
				return Self::default();
			}
		};
		let mut resolved: HashMap<&str, String> = HashMap::new();
		let mut items: HashMap<String, Option<String>> = HashMap::new();
		let item_of = |cfi: &Path| {
			let element = cfi.element(package);
			// An assertion can hold the id of the manifest item, in place of that of the `itemref`.
			let id = element.attribute("idref").or_else(|| element.attribute("id"))?;
			manifest.get(id).map(|item| item.path.clone())
		};
		let lists = document
			.descendants()
			.filter(|node| {
				node.attribute((OPS, "type"))
					.is_some_and(|kind| kind.split_whitespace().any(|kind| kind == "resource-map"))
			})
			.flat_map(|nav| nav.children().filter(|node| node.tag_name().name() == "ul"));
		let mut links = Vec::new();
		let mut paths: HashMap<String, Vec<(usize, Path)>> = HashMap::new();
		for (index, list) in lists.enumerate() {
			let link = list.descendants().filter(|node| node.tag_name().name() == "a").find_map(|link| {
				let href = link.attribute("href")?;
				let rendition = link.attribute((OPS, "rendition"));
				let page = href.split('#').next()?;
				let package = rendition.unwrap_or(page);
				if resolved.entry(package).or_insert_with(|| resolve_href(mapping_path, package)) != path {
					return None;
				}
				let (page, fragment) = split_href(href);
				let is_cfi = fragment.as_deref().is_some_and(|fragment| fragment.starts_with("epubcfi("));
				if rendition.is_some() && !is_cfi {
					let page = resolve_href(mapping_path, &page);
					return Some((fragment.map_or_else(|| page.clone(), |id| format!("{page}#{id}")), None));
				}
				let fragment = fragment?;
				let cfi = Cfi::parse(&fragment)?;
				let step = fragment.split('!').next()?;
				let page = match items.get(step) {
					Some(page) => page.clone(),
					None => items.entry(step.to_string()).or_insert_with(|| item_of(&cfi.package)).clone(),
				}?;
				Some(match cfi.content {
					Some(content) => match content.id() {
						Some(id) => (format!("{page}#{id}"), None),
						None => (page, Some(content)),
					},
					None => (page, None),
				})
			});
			links.push(link.map(|(page, path)| {
				if let Some(path) = path {
					paths.entry(page.clone()).or_default().push((index, path));
				}
				page
			}));
		}
		let mut pages = HashMap::new();
		for (page, places) in paths {
			let Ok(content) = read_zip_entry_by_name(archive, &page) else { continue };
			let (indexes, paths): (Vec<usize>, Vec<Path>) = places.into_iter().unzip();
			let Some((content, ids)) = mark(&content, &paths) else { continue };
			for (index, id) in indexes.into_iter().zip(ids) {
				links[index] = Some(format!("{page}#{id}"));
			}
			pages.insert(page, content);
		}
		Self { id: hash(&mapping), links, pages }
	}

	/// Where each place is in the text; the start of its page for one whose id isn't there.
	pub(super) fn places(&self, conversion: &mut SpineConversionResult) -> Vec<Option<DocPos>> {
		let starts: HashMap<&str, DocPos> =
			conversion.sections.iter().rev().map(|section| (section.path.as_str(), section.start)).collect();
		let places = self
			.links
			.iter()
			.map(|link| {
				let link = link.as_deref()?;
				let page = link.split_once('#').map_or(link, |(page, _)| page);
				conversion.id_positions.get(link).or_else(|| starts.get(page)).copied()
			})
			.collect();
		if !self.pages.is_empty() {
			conversion.id_positions.retain(|id, _| !id.rsplit('#').next().unwrap_or_default().starts_with(MARK));
		}
		places
	}
}

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
