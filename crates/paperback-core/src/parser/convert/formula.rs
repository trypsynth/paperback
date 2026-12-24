use roxmltree::Node;
use scraper::node::Element;

use crate::{
	math::{ascii_math, normalized_text},
	util::{
		html::{escape, escape_attr},
		text::collapse_whitespace,
	},
};

const MATHML_NAMESPACE: &str = "http://www.w3.org/1998/Math/MathML";

pub(super) fn is_xml_formula(node: Node<'_, '_>) -> bool {
	node.is_element()
		&& node.tag_name().name() == "math"
		&& matches!(node.tag_name().namespace(), None | Some(MATHML_NAMESPACE))
}

pub(super) fn is_dom_formula(element: &Element) -> bool {
	// HTML parsing gives bare <math> the MathML namespace even without xmlns, and checking it excludes same-named elements in other contexts such as SVG.
	element.name() == "math" && &*element.name.ns == MATHML_NAMESPACE
}

/// A formula inside a link, whose place in the text isn't known until the link's text is finished.
pub(super) struct LinkFormula {
	/// Where it starts in the link's text before its whitespace is collapsed.
	pub(super) raw_start: usize,
	pub(super) text: String,
	pub(super) mathml: String,
	/// The ids inside it, which should lead to the formula rather than to the start of the link.
	pub(super) ids: Vec<String>,
}

/// Where `needle` starts in `collapsed`, the collapsed form of `raw`, given that it started at `raw_start` in `raw`. Searching from about there, rather than from the start, keeps an identical word earlier in the link from being taken for it.
pub(super) fn place_in_collapsed(raw: &str, raw_start: usize, collapsed: &str, needle: &str) -> Option<usize> {
	let prefix = collapse_whitespace(raw.get(..raw_start)?);
	// Collapsing the prefix alone can leave one more space than the whole text has there.
	let mut earliest = prefix.len().saturating_sub(1).min(collapsed.len());
	while !collapsed.is_char_boundary(earliest) {
		earliest -= 1;
	}
	collapsed[earliest..].find(needle).map(|found| earliest + found)
}

/// An empty expression with no fallback emits neither text nor a marker.
pub(super) fn formula_text(
	mathml: &str,
	alttext: Option<&str>,
	text_content: impl FnOnce() -> String,
) -> Option<String> {
	ascii_math(mathml).or_else(|| alttext.and_then(normalized_text)).or_else(|| normalized_text(&text_content()))
}

/// Re-serializes MathML without namespace prefixes: MathCAT's prefix handling is incomplete, formula view needs them gone, and roxmltree has no serializer.
pub(super) fn xml_formula_fragment(node: Node<'_, '_>) -> String {
	let mut output = String::new();
	serialize_mathml(node, &mut output);
	output
}

fn serialize_mathml(node: Node<'_, '_>, output: &mut String) {
	if node.is_text() {
		output.push_str(&escape(node.text().unwrap_or("")));
		return;
	}
	// Foreign subtrees and namespaced attributes are dropped rather than having their local names reinterpreted as MathML.
	if !node.is_element() || !matches!(node.tag_name().namespace(), None | Some(MATHML_NAMESPACE)) {
		return;
	}
	let name = node.tag_name().name();
	output.push('<');
	output.push_str(name);
	if name == "math" {
		output.push_str(" xmlns=\"");
		output.push_str(MATHML_NAMESPACE);
		output.push('"');
	}
	for attr in node.attributes() {
		let prefix = match attr.namespace() {
			None => "",
			Some("http://www.w3.org/XML/1998/namespace") => "xml:",
			Some(_) => continue,
		};
		output.push(' ');
		output.push_str(prefix);
		output.push_str(attr.name());
		output.push_str("=\"");
		output.push_str(&escape_attr(attr.value()).replace('<', "&lt;"));
		output.push('"');
	}
	output.push('>');
	for child in node.children() {
		serialize_mathml(child, output);
	}
	output.push_str("</");
	output.push_str(name);
	output.push('>');
}

#[cfg(test)]
mod tests;
