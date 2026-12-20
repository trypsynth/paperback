use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result};
use encoding_rs::Encoding;
use libchm::ChmFile;
use scraper::{ElementRef, Html, Selector};

use super::{
	encoding::{encoding_for_lcid, reinterpret_latin1},
	href::normalize_path,
};
use crate::{
	document::{DocPos, TocItem},
	util::encoding::decode_html,
};

/// Where an entry whose page the book doesn't have points: past the end, as no position in the book is.
const UNRESOLVED: DocPos = DocPos::from_raw(usize::MAX);

pub(super) struct SystemInfo {
	pub title: Option<String>,
	pub encoding: Option<&'static Encoding>,
}

pub(super) fn parse_system_file(chm: &mut ChmFile) -> SystemInfo {
	let Some(content) = chm.find("/#SYSTEM").and_then(|e| chm.read(&e)).ok().filter(|content| content.len() >= 4)
	else {
		return SystemInfo { title: None, encoding: None };
	};
	let read_le16 = |data: &[u8], offset: usize| -> u16 { u16::from_le_bytes([data[offset], data[offset + 1]]) };
	let mut title_bytes: Option<&[u8]> = None;
	let mut lcid = None;
	let mut index = 4;
	while index + 4 <= content.len() {
		let code = read_le16(&content, index);
		let length = read_le16(&content, index + 2) as usize;
		if index + 4 + length > content.len() {
			break;
		}
		let data = &content[index + 4..index + 4 + length];
		match code {
			3 if title_bytes.is_none() => title_bytes = Some(data.strip_suffix(&[0]).unwrap_or(data)),
			4 if data.len() >= 4 => lcid = Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]])),
			_ => {}
		}
		index += 4 + length;
	}
	let encoding = lcid.and_then(encoding_for_lcid);
	tracing::debug!(lcid = ?lcid, encoding = ?encoding.map(Encoding::name), "read chm language");
	let title = title_bytes.map(|bytes| decode_html(bytes, encoding)).filter(|title| !title.trim().is_empty());
	SystemInfo { title, encoding }
}

pub(super) fn parse_hhc_file(
	chm: &mut ChmFile,
	hhc_path: &str,
	encoding: Option<&'static Encoding>,
) -> Result<Vec<TocItem>> {
	let content_bytes = chm
		.find(hhc_path)
		.and_then(|e| chm.read(&e))
		.with_context(|| format!("Failed to read .hhc file: {hhc_path}"))?;
	if content_bytes.is_empty() {
		tracing::debug!(path = %hhc_path, "hhc file is empty, table of contents will be empty");
		return Ok(Vec::new());
	}
	let content = decode_html(&content_bytes, encoding);
	let document = Html::parse_document(&content);
	let body_selector = Selector::parse("body").unwrap();
	let Some(body) = document.select(&body_selector).next() else {
		tracing::debug!(path = %hhc_path, "hhc file has no body element, table of contents will be empty");
		return Ok(Vec::new());
	};
	let mut toc_items = Vec::new();
	parse_hhc_node(body, &mut toc_items, 0);
	if let Some(encoding) = encoding {
		reinterpret_latin1_names(&mut toc_items, encoding);
	}
	Ok(toc_items)
}

fn reinterpret_latin1_names(items: &mut [TocItem], encoding: &'static Encoding) {
	for item in items {
		if let Some(name) = reinterpret_latin1(&item.name, encoding) {
			item.name = name;
		}
		reinterpret_latin1_names(&mut item.children, encoding);
	}
}

/// Real contents go a handful of levels deep; a crafted file going thousands deep overflowed the stack here, and again wherever a contents tree is walked or dropped.
const MAX_HHC_DEPTH: usize = 64;

fn parse_hhc_node(node: ElementRef, items: &mut Vec<TocItem>, depth: usize) {
	if depth > MAX_HHC_DEPTH {
		return;
	}
	let param_selector = Selector::parse("param").unwrap();
	let children: Vec<_> = node.children().collect();
	let mut consumed_indices = HashSet::new();
	for (index, child) in children.iter().enumerate() {
		if consumed_indices.contains(&index) {
			continue;
		}
		let Some(child_element) = child.value().as_element() else {
			continue;
		};
		let Some(child_ref) = ElementRef::wrap(*child) else {
			continue;
		};
		match child_element.name() {
			"ul" => {
				parse_hhc_node(child_ref, items, depth + 1);
			}
			"li" => {
				let mut name = String::new();
				let mut local = String::new();
				for obj_child in child_ref.children() {
					if let Some(obj_element) = obj_child.value().as_element()
						&& obj_element.name() == "object"
						&& let Some(object_ref) = ElementRef::wrap(obj_child)
					{
						for param in object_ref.select(&param_selector) {
							let param_name = param.value().attr("name").unwrap_or("").to_lowercase();
							let param_value = param.value().attr("value").unwrap_or("");
							match param_name.as_str() {
								"name" => name = param_value.to_string(),
								"local" => local = param_value.to_string(),
								_ => {}
							}
						}
					}
				}
				if !name.is_empty() {
					let mut item = TocItem::new(name, local, UNRESOLVED);
					let mut found_child_ul = false;
					for nested_child in child_ref.children() {
						if let Some(nested_element) = nested_child.value().as_element()
							&& nested_element.name() == "ul"
							&& let Some(nested_ref) = ElementRef::wrap(nested_child)
						{
							parse_hhc_node(nested_ref, &mut item.children, depth + 1);
							found_child_ul = true;
						}
					}
					// Some CHMs, such as nvgt.chm, nest a topic's children in a sibling UL rather than a child one.
					if !found_child_ul {
						let mut next_element = None;
						for (next_idx, child) in children.iter().enumerate().skip(index + 1) {
							if let Some(next_el) = child.value().as_element() {
								if next_el.name() == "ul" {
									next_element = Some((next_idx, *child));
									break;
								} else if next_el.name() == "li" {
									break;
								}
							}
						}
						if let Some((ul_index, sibling_node)) = next_element
							&& let Some(sibling_ref) = ElementRef::wrap(sibling_node)
						{
							parse_hhc_node(sibling_ref, &mut item.children, depth + 1);
							consumed_indices.insert(ul_index); // Mark as consumed
						}
					}
					items.push(item);
				}
			}
			_ => {}
		}
	}
}

pub(super) fn build_ordered_file_list(html_files: &[String], toc_items: &[TocItem]) -> Vec<String> {
	if toc_items.is_empty() {
		return html_files.to_vec();
	}
	let mut ordered = Vec::new();
	let mut seen = HashSet::new();
	let mut path_map = HashMap::new();
	for file in html_files {
		let normalized = normalize_path(file);
		path_map.insert(normalized, file.clone());
	}
	let mut toc_files = Vec::new();
	collect_toc_files(toc_items, &mut toc_files);
	for toc_file in toc_files {
		let normalized = normalize_path(toc_file);
		if let Some(actual_path) = path_map.get(&normalized)
			&& seen.insert(normalized)
		{
			ordered.push(actual_path.clone());
		}
	}
	for file in html_files {
		let normalized = normalize_path(file);
		if !seen.contains(&normalized) {
			ordered.push(file.clone());
		}
	}
	ordered
}

/// Duplicates are left in; the caller drops them as it normalizes.
fn collect_toc_files<'a>(items: &'a [TocItem], files: &mut Vec<&'a str>) {
	for item in items {
		let file_path = item.reference.split_once('#').map_or(item.reference.as_str(), |(path, _)| path);
		if !file_path.is_empty() {
			files.push(file_path);
		}
		collect_toc_files(&item.children, files);
	}
}

pub(super) fn calculate_toc_offsets(
	items: &mut [TocItem],
	file_positions: &HashMap<String, DocPos>,
	id_positions: &HashMap<String, DocPos>,
) {
	for item in items {
		if !item.reference.is_empty() {
			item.offset = calculate_offset_from_reference(&item.reference, file_positions, id_positions);
		}
		calculate_toc_offsets(&mut item.children, file_positions, id_positions);
	}
}

fn calculate_offset_from_reference(
	reference: &str,
	file_positions: &HashMap<String, DocPos>,
	id_positions: &HashMap<String, DocPos>,
) -> DocPos {
	let (file_path, fragment) =
		reference.find('#').map_or((reference, None), |pos| (&reference[..pos], Some(&reference[pos + 1..])));
	let normalized_path = normalize_path(file_path);
	if let Some(fragment_id) = fragment {
		let id_key = format!("{normalized_path}#{fragment_id}");
		if let Some(&offset) = id_positions.get(&id_key) {
			return offset;
		}
	}
	file_positions.get(&normalized_path).copied().unwrap_or(UNRESOLVED)
}

#[cfg(test)]
mod tests {
	use scraper::{Html, Selector};

	use super::{MAX_HHC_DEPTH, parse_hhc_node};

	fn entry(name: &str) -> String {
		format!(
			r#"<li><object type="text/sitemap"><param name="Name" value="{name}"><param name="Local" value="{name}.htm"></object>"#
		)
	}

	#[test]
	fn contents_nested_past_the_limit_stop_there() {
		let depth = 10_000;
		let html = format!("<html><body>{}</body></html>", format!("<ul>{}", entry("Level")).repeat(depth));
		let document = Html::parse_document(&html);
		let body = document.select(&Selector::parse("body").unwrap()).next().unwrap();
		let mut items = Vec::new();
		parse_hhc_node(body, &mut items, 0);
		let mut levels = 0;
		let mut level = &items;
		while let Some(item) = level.first() {
			levels += 1;
			level = &item.children;
		}
		assert!(levels > 0 && levels <= MAX_HHC_DEPTH + 1, "{levels} levels");
	}
}
