//! EPUB Canonical Fragment Identifiers, the links the mapping document of a book with several renditions is made of.

use std::{collections::BTreeMap, iter::Peekable, str::Chars};

use roxmltree::Node;

use super::renditions::parse_xml;

/// The start of the ids [`mark`] gives.
pub(super) const MARK: &str = "pb-cfi-";

/// A place in a book: the way through its package document to an item of the spine, and from there through a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Cfi {
	pub(super) package: Path,
	pub(super) content: Option<Path>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Path {
	steps: Vec<Step>,
	/// Characters into the text the steps lead to, counted in UTF-16.
	offset: Option<usize>,
}

/// An even number leads to an element, an odd one to the text before, between or after elements.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
	number: usize,
	id: Option<String>,
}

impl Cfi {
	/// `None` for a fragment that is no CFI. A range gives the place where it starts.
	pub(super) fn parse(fragment: &str) -> Option<Self> {
		let mut chars = fragment.strip_prefix("epubcfi(")?.strip_suffix(')')?.chars().peekable();
		if chars.peek() != Some(&'/') {
			return None;
		}
		let mut paths = vec![Path::default()];
		let mut in_range = false;
		while let Some(c) = chars.next() {
			let path = paths.last_mut()?;
			match c {
				'/' => path.steps.push(Step { number: number(&mut chars)?, id: None }),
				':' => path.offset = Some(number(&mut chars)?),
				'[' => {
					let id = assertion(&mut chars)?;
					if path.offset.is_none()
						&& let Some(step) = path.steps.last_mut()
					{
						step.id = Some(id);
					}
				}
				'!' => paths.push(Path::default()),
				',' if !in_range => in_range = true,
				// The end of a range, or a time or a point in a picture.
				',' | '~' | '@' => break,
				_ => return None,
			}
		}
		let mut paths = paths.into_iter();
		Some(Self { package: paths.next()?, content: paths.next().filter(|path| !path.steps.is_empty()) })
	}
}

fn number(chars: &mut Peekable<Chars<'_>>) -> Option<usize> {
	let mut digits = String::new();
	while let Some(digit) = chars.next_if(char::is_ascii_digit) {
		digits.push(digit);
	}
	digits.parse().ok()
}

/// The first value between brackets, read up to the closing one.
fn assertion(chars: &mut Peekable<Chars<'_>>) -> Option<String> {
	let (mut value, mut ended) = (String::new(), false);
	while let Some(c) = chars.next() {
		match c {
			']' => return Some(value),
			',' | ';' => ended = true,
			_ => {
				let c = if c == '^' { chars.next()? } else { c };
				if !ended {
					value.push(c);
				}
			}
		}
	}
	None
}

impl Path {
	/// The id of the element the path ends in, where it gives that.
	pub(super) fn id(&self) -> Option<&str> {
		self.steps.last().and_then(|step| step.id.as_deref()).filter(|_| self.offset.is_none())
	}

	/// The element the path leads to or whose text it leads into, or the last one on the way there.
	pub(super) fn element<'a, 'input>(&self, root: Node<'a, 'input>) -> Node<'a, 'input> {
		let mut element = root;
		for step in &self.steps {
			let child = (step.number / 2)
				.checked_sub(1)
				.filter(|_| step.number.is_multiple_of(2))
				.and_then(|index| element.children().filter(Node::is_element).nth(index));
			let next = match step.id.as_deref() {
				// The id wins from the number, which an edit of the page can have put out.
				Some(id) if child.and_then(|child| child.attribute("id")) != Some(id) => {
					root.descendants().find(|node| node.attribute("id") == Some(id)).or(child)
				}
				_ => child,
			};
			let Some(next) = next else { break };
			element = next;
		}
		element
	}

	/// Where the path leads inside the text of `element`, as a byte of `page`; `None` for the element itself, or for text that isn't written there but comes from an entity.
	fn byte_in_text(&self, element: Node<'_, '_>, page: &str) -> Option<usize> {
		let chunk = self.steps.last().map(|step| step.number).filter(|number| !number.is_multiple_of(2))?;
		let mut elements_left = chunk / 2;
		let texts = element.children().filter(|child| {
			elements_left = elements_left.wrapping_sub(usize::from(child.is_element()));
			elements_left == 0 && child.is_text()
		});
		let mut left = self.offset.unwrap_or_default();
		let mut end = None;
		for text in texts {
			let range = text.range();
			if !element.range().contains(&range.start) {
				return None;
			}
			let source = &page[range.clone()];
			if source.starts_with("<![CDATA[") {
				return Some(range.start);
			}
			let mut chars = source.char_indices();
			while let Some((at, c)) = chars.next() {
				if left == 0 {
					return Some(range.start + at);
				}
				if c == '&' {
					chars.by_ref().find(|&(_, c)| c == ';');
				}
				left = left.saturating_sub(c.len_utf16());
			}
			end = Some(range.end);
		}
		end
	}
}

/// `page` with an id wherever one of `paths` leads and none is, and the id at each path; `None` when the page isn't well-formed XML.
pub(super) fn mark(page: &str, paths: &[Path]) -> Option<(String, Vec<String>)> {
	let document = parse_xml(page).ok()?;
	let root = document.root_element();
	let is_written = |element: &Node| root.range().contains(&element.range().start);
	// By the byte each goes at: which path it is for, and whether that leads into text.
	let mut marks: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
	let ids = paths
		.iter()
		.enumerate()
		.map(|(index, path)| {
			let element = path.element(root).ancestors().find(is_written).unwrap_or(root);
			let in_text = path.byte_in_text(element, page);
			if in_text.is_none()
				&& let Some(id) = element.attribute("id")
			{
				return id.to_string();
			}
			let byte = in_text.unwrap_or_else(|| {
				let start = element.range().start;
				let name = page[start..].find(|c: char| c.is_whitespace() || matches!(c, '/' | '>'));
				start + name.unwrap_or_default()
			});
			let (index, _) = marks.entry(byte).or_insert_with(|| (index, in_text.is_some()));
			format!("{MARK}{index}")
		})
		.collect();
	let mut marked = String::with_capacity(page.len());
	let mut written = 0;
	for (byte, (index, in_text)) in marks {
		let (before, after) = if in_text { ("<span", "/>") } else { ("", "") };
		marked.extend([&page[written..byte], before, &format!(r#" id="{MARK}{index}""#), after]);
		written = byte;
	}
	marked.push_str(&page[written..]);
	Some((marked, ids))
}

#[cfg(test)]
mod tests {
	use roxmltree::Document as XmlDocument;
	use rstest::rstest;

	use super::*;

	const PAGE: &str = r#"<html><head/><body><h1 id="top">One</h1><p class="a">Salt &amp; pepper <b>and</b> oil</p><p/><p id="last">End</p></body></html>"#;

	fn content(cfi: &str) -> Path {
		Cfi::parse(cfi).expect("a cfi").content.expect("a place in a page")
	}

	/// `PAGE` with a mark where `cfi` leads, and the id there.
	fn marked(cfi: &str) -> (String, String) {
		let (page, mut ids) = mark(PAGE, &[content(cfi)]).unwrap();
		(page, ids.remove(0))
	}

	#[rstest]
	#[case("epubcfi(/6/4[two]!/4/2)", "two", 1)]
	#[case("epubcfi(/6/2)", "one", 0)]
	#[case("epubcfi(/6/2[two]!)", "two", 1)]
	fn the_first_part_leads_to_an_itemref(#[case] cfi: &str, #[case] id: &str, #[case] index: usize) {
		let package = XmlDocument::parse(
			r#"<package><metadata/><manifest/><spine><itemref id="one" idref="a"/><itemref id="two" idref="b"/></spine></package>"#,
		)
		.unwrap();
		let itemref = Cfi::parse(cfi).unwrap().package.element(package.root_element());
		assert_eq!(itemref.attribute("id"), Some(id));
		assert_eq!(itemref.attribute("idref"), Some(["a", "b"][index]));
	}

	#[rstest]
	#[case("epubcfi(/6/2!/4/2)", "top")]
	#[case("epubcfi(/6/2!/4/8)", "last")]
	#[case("epubcfi(/6/2!/4/2[last])", "last")]
	fn an_element_with_an_id_needs_no_mark(#[case] cfi: &str, #[case] id: &str) {
		assert_eq!(marked(cfi), (PAGE.to_string(), id.to_string()));
	}

	#[rstest]
	#[case("epubcfi(/6/2!/4/4)", r#"<p id="pb-cfi-0" class="a">Salt"#)]
	#[case("epubcfi(/6/2!/4/6)", r#"<p id="pb-cfi-0"/>"#)]
	#[case("epubcfi(/6/2!/4/4/2)", r#"<b id="pb-cfi-0">and</b>"#)]
	#[case("epubcfi(/6/2!/4/4/1:7)", r#"Salt &amp; <span id="pb-cfi-0"/>pepper"#)]
	#[case("epubcfi(/6/2!/4/4/3:1)", r#"</b> <span id="pb-cfi-0"/>oil"#)]
	#[case("epubcfi(/6/2!/4/4,/1:7,/3:2)", r#"Salt &amp; <span id="pb-cfi-0"/>pepper"#)]
	#[case("epubcfi(/6/2!/4/4/1:7[Salt,pep^]per])", r#"Salt &amp; <span id="pb-cfi-0"/>pepper"#)]
	fn any_other_place_gets_a_mark(#[case] cfi: &str, #[case] expected: &str) {
		let (page, id) = marked(cfi);
		assert!(page.contains(expected), "{page}");
		assert_eq!(id, "pb-cfi-0");
		XmlDocument::parse(&page).expect("still well formed");
	}

	#[rstest]
	#[case::text("Mill", "epubcfi(/6/2!/4/2/1:2)")]
	#[case::element("<b>Mill</b>", "epubcfi(/6/2!/4/2/2)")]
	fn a_place_in_an_entity_is_the_element_around_it(#[case] entity: &str, #[case] cfi: &str) {
		let page = format!(
			r#"<!DOCTYPE html [<!ENTITY mill "{entity}">]><html><head/><body><p>&mill; and wheel</p></body></html>"#
		);
		let (page, ids) = mark(&page, &[content(cfi)]).unwrap();
		assert!(page.contains(r#"<p id="pb-cfi-0">&mill;"#), "{page}");
		assert_eq!(ids, ["pb-cfi-0"]);
	}

	#[test]
	fn two_places_in_one_page_get_a_mark_each() {
		let (page, ids) = mark(PAGE, &[content("epubcfi(/6/2!/4/4/1:7)"), content("epubcfi(/6/2!/4/4)")]).unwrap();
		assert!(page.contains(r#"<p id="pb-cfi-1" class="a">Salt &amp; <span id="pb-cfi-0"/>pepper"#), "{page}");
		assert_eq!(ids, ["pb-cfi-0", "pb-cfi-1"]);
	}

	#[rstest]
	#[case("title")]
	#[case("epubcfi(6/4)")]
	#[case("epubcfi(/6/x)")]
	#[case("epubcfi(/6/4")]
	#[case("epubcfi(/6/4[two)")]
	fn what_is_no_cfi_is_refused(#[case] fragment: &str) {
		assert!(Cfi::parse(fragment).is_none());
	}
}
