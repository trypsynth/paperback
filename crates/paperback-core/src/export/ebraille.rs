//! A document as an eBraille publication: its braille in headings, paragraphs, lists, and tables that a reading system lays out for the display it is on, with its table of contents, links, and pages.
mod structure;

use std::{
	collections::{HashMap, HashSet},
	iter,
	time::SystemTime,
};

use anyhow::{Context, Result, anyhow, bail};
use braille_kit::cell::is_eight_dot;
use ebraille::{
	BrailleCode, CellType, Document as BrailleDocument, Element, Metadata, Navigation, NavigationItem, Node,
	PublicationBuilder,
};
use rayon::prelude::*;
use sha1::{Digest, Sha1};

use self::structure::{Block, Content, Inline, Page, Structure, Style, Tag, Target};
use super::{
	html,
	transcriber::{Coverage, Spacing, Transcriber},
};
use crate::{
	document::{DocLen, DocPos, DocumentBuffer, DocumentHandle, Marker, MarkerType, TocItem},
	parser::braille::{DEFAULT_TABLE, code_for_table},
};

/// A content document grows to at least this many characters before a chapter starts another, so a dictionary isn't thousands of files.
const SHORTEST_PART: usize = 2_000;
/// Where a part with no chapters in it is cut, since reading systems load a whole content document at once.
const LONGEST_PART: usize = 250_000;

/// What eBraille requires a book to say of itself that a document may not.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookDetails {
	pub title: String,
	pub author: String,
	/// The date of the original's copyright, as [`is_copyright_date`] takes it.
	pub copyright_date: String,
	/// The person or group who made the braille.
	pub producer: String,
	/// Whether the braille holds the whole of the original.
	pub is_complete: bool,
}

/// One of the [`BookDetails`] a book can't be made without.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookDetail {
	Title,
	Author,
	CopyrightDate,
	Producer,
}

impl BookDetails {
	/// As typed, without the spaces around each.
	#[must_use]
	pub fn trimmed(&self) -> Self {
		let trim = |text: &str| text.trim().to_owned();
		Self {
			title: trim(&self.title),
			author: trim(&self.author),
			copyright_date: trim(&self.copyright_date),
			producer: trim(&self.producer),
			is_complete: self.is_complete,
		}
	}

	/// The first detail still to be given, or given as something it can't be, or `None` when a book can be made.
	#[must_use]
	pub fn missing(&self) -> Option<BookDetail> {
		if self.title.is_empty() {
			Some(BookDetail::Title)
		} else if self.author.is_empty() {
			Some(BookDetail::Author)
		} else if !is_copyright_date(&self.copyright_date) {
			Some(BookDetail::CopyrightDate)
		} else if self.producer.is_empty() {
			Some(BookDetail::Producer)
		} else {
			None
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EbrailleOptions {
	/// One of [`crate::parser::braille::ebraille_tables`]. A braille book whose code is known keeps its own.
	pub table: &'static str,
	pub details: BookDetails,
}

impl Default for EbrailleOptions {
	fn default() -> Self {
		Self { table: DEFAULT_TABLE, details: BookDetails::default() }
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ebraille {
	/// The `.ebrl` file.
	pub bytes: Vec<u8>,
	pub coverage: Coverage,
}

/// Whether text is a year, a month of one, or a day of one: `2004`, `2004-10`, or `2004-10-31`.
#[must_use]
pub fn is_copyright_date(text: &str) -> bool {
	let number = |part: &str, digits: usize| {
		(part.len() == digits && part.bytes().all(|byte| byte.is_ascii_digit())).then(|| part.parse::<u32>().ok())?
	};
	let mut parts = text.split('-');
	let Some(year) = parts.next().and_then(|year| number(year, 4)).filter(|&year| year > 0) else { return false };
	let Some(month) = parts.next() else { return true };
	let Some(month) = number(month, 2) else { return false };
	let is_leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
	let days = match month {
		2 => 28 + u32::from(is_leap),
		4 | 6 | 9 | 11 => 30,
		1..=12 => 31,
		_ => return false,
	};
	let Some(day) = parts.next() else { return true };
	number(day, 2).is_some_and(|day| (1..=days).contains(&day)) && parts.next().is_none()
}

/// The document as an eBraille publication, which is checked against the specification before it is given back.
///
/// # Errors
///
/// Returns an error if the table can't be read, writes eight-dot braille, or has no name as a braille code, if the document has no text, or if the details leave out something eBraille requires.
pub fn render(doc: &DocumentHandle, options: &EbrailleOptions) -> Result<Ebraille> {
	let document = doc.document();
	let own = document.braille_source.as_ref();
	let (table, language, code) =
		if let Some((table, (language, code))) = own.and_then(|source| Some((source.table, source.code()?))) {
			(table.unwrap_or(options.table), language, code)
		} else {
			let (language, code) = named_code(options.table)?;
			(options.table, language, code)
		};
	let toc = contents(&document.toc_items);
	let names: String = toc.iter().map(|item| item.name).chain([options.details.title.as_str()]).collect();
	let transcriber = Transcriber::new(table, &format!("{}{names}", document.buffer.content))?;
	let coverage = transcriber.coverage(&document.buffer.content);
	let anchors: Vec<DocPos> = toc.iter().map(|item| item.offset).collect();
	let structure = structure::read(&html::render_structure(doc, &anchors));
	if structure.blocks.is_empty() {
		bail!("The document has no text to put in braille");
	}
	let book = Book::new(&structure, &transcriber, &toc);
	let metadata = metadata(&options.details, &language, code);
	let has_print_pages = own.is_none() && has_pages(&document.buffer);
	let metadata = if has_print_pages { metadata.with_page_source(line(&options.details.title)) } else { metadata };
	// Only a braille book keeps its dots 7 and 8, and the publication can't tell how common they are.
	let has_eight_dots = own.is_some() && document.buffer.content.contains(is_eight_dot);
	let metadata = if has_eight_dots { metadata.with_cell_type(CellType::SixAndEight) } else { metadata };
	let bytes = book.write(metadata, &options.details.title)?;
	Ok(Ebraille { bytes, coverage })
}

fn named_code(table: &str) -> Result<(String, BrailleCode)> {
	let code = code_for_table(table).with_context(|| format!("The braille table '{table}' has no name as a code"))?;
	Ok((code.language.clone(), code.system.parse()?))
}

fn has_pages(buffer: &DocumentBuffer) -> bool {
	buffer.markers.iter().any(|marker| marker.mtype == MarkerType::PageBreak)
}

/// Text as metadata holds it, which is one line without control characters.
fn line(text: &str) -> String {
	let text: String = text.chars().map(|character| if character.is_control() { ' ' } else { character }).collect();
	text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn metadata(details: &BookDetails, language: &str, code: BrailleCode) -> Metadata {
	let known = [&details.title, &details.author, &details.copyright_date, &details.producer].map(|text| line(text));
	let identifier = identifier(known.iter().map(String::as_str).chain([language, &code.to_string()]));
	let [title, author, copyright_date, producer] = known;
	let metadata = Metadata::new()
		.with_title(title)
		.with_creator(author)
		.with_identifier(identifier)
		.with_language(language)
		.with_braille_code(code)
		.with_complete(details.is_complete)
		.with_producer(producer)
		.with_copyright_date(copyright_date)
		.with_modified_time(SystemTime::now());
	let today = metadata.values("dcterms:modified").next().and_then(|time| time.get(..10)).map(str::to_owned);
	metadata.with_date(today.unwrap_or_default())
}

/// A name-based UUID, which is the same when a corrected book is exported again.
fn identifier<'a>(parts: impl Iterator<Item = &'a str>) -> String {
	let mut hash = Sha1::new();
	for part in iter::once("paperback ebraille").chain(parts) {
		hash.update(part.as_bytes());
		hash.update([0]);
	}
	let digest = hash.finalize();
	let mut bytes = [0; 16];
	bytes.copy_from_slice(&digest[..16]);
	bytes[6] = bytes[6] & 0x0f | 0x50;
	bytes[8] = bytes[8] & 0x3f | 0x80;
	let hex = format!("{:032x}", u128::from_be_bytes(bytes));
	format!("urn:uuid:{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
}

/// An entry of the table of contents and how deep it is, in reading order.
struct Entry<'a> {
	name: &'a str,
	offset: DocPos,
	depth: usize,
}

fn contents(items: &[TocItem]) -> Vec<Entry<'_>> {
	fn add<'a>(items: &'a [TocItem], depth: usize, entries: &mut Vec<Entry<'a>>) {
		for item in items {
			let is_named = !item.name.trim().is_empty();
			if is_named {
				entries.push(Entry { name: &item.name, offset: item.offset, depth });
			}
			add(&item.children, depth + usize::from(is_named), entries);
		}
	}
	let mut entries = Vec::new();
	add(items, 0, &mut entries);
	entries
}

fn nest(
	items: &mut iter::Peekable<impl Iterator<Item = (usize, NavigationItem)>>,
	depth: usize,
) -> Vec<NavigationItem> {
	let mut nested = Vec::new();
	while let Some((_, item)) = items.next_if(|(item_depth, _)| *item_depth >= depth) {
		nested.push(item.with_children(nest(items, depth + 1)));
	}
	nested
}

struct Book<'a> {
	structure: &'a Structure,
	transcriber: &'a Transcriber,
	toc: &'a [Entry<'a>],
	/// The numbers of the blocks links can lead to.
	numbers: Vec<usize>,
	/// The blocks of each content document.
	parts: Vec<&'a [Block]>,
}

impl<'a> Book<'a> {
	fn new(structure: &'a Structure, transcriber: &'a Transcriber, toc: &'a [Entry<'a>]) -> Self {
		let numbers = structure.numbers();
		let chapters: HashSet<usize> = if toc.is_empty() {
			let level = |block: &Block| if let Tag::Heading(level) = block.tag { Some(level) } else { None };
			let highest = structure.blocks.iter().filter_map(level).min();
			let is_chapter = |block: &&Block| level(block).is_some() && level(block) == highest;
			structure.blocks.iter().filter(is_chapter).map(|block| block.number).collect()
		} else {
			toc.iter()
				.filter(|entry| entry.depth == 0)
				.filter_map(|entry| structure.target(&html::anchor_id(entry.offset), &numbers))
				.collect()
		};
		let parts = split(&structure.blocks, &chapters);
		Self { structure, transcriber, toc, numbers, parts }
	}

	fn write(&self, metadata: Metadata, title: &str) -> Result<Vec<u8>> {
		let targets = self.targets();
		let target_numbers = targets.values().map(|(number, _)| *number).collect();
		let targets = targets.into_iter().map(|(id, (_, address))| (id, address)).collect();
		let writer = Writer { transcriber: self.transcriber, targets: &targets, target_numbers };
		let title: String =
			writer.transcriber.transcribe_in_parts(title, Spacing::Collapsed, &[]).cells.iter().collect();
		let mut book = PublicationBuilder::new(metadata);
		for (index, blocks) in self.parts.iter().enumerate() {
			let elements: Vec<Element> = blocks.par_iter().map(|block| writer.block(block)).collect();
			let mut document = BrailleDocument::new(part_path(index)).with_all(elements);
			if !blocks.iter().any(|block| matches!(block.tag, Tag::Heading(_))) {
				document = document.with_title(title.as_str());
			}
			book.add_document(document)?;
		}
		if !self.toc.is_empty() {
			let navigation = self.navigation(&writer, book.navigation());
			book.set_navigation(navigation);
		}
		book.to_bytes().map_err(|error| anyhow!(error))
	}

	/// The number of the block each anchor leads to, and its address: the path of its document and its `id`.
	fn targets(&self) -> HashMap<&'a str, (usize, String)> {
		let target = |id: &'a String| {
			let number = self.structure.target(id, &self.numbers)?;
			// A part begins with its pages, which have no numbers of their own among the others.
			let part = self.parts.partition_point(|part| part.first().is_some_and(|block| block.number <= number));
			Some((id.as_str(), (number, format!("{}#{}", part_path(part.checked_sub(1)?), block_id(number)))))
		};
		self.structure.anchors.keys().filter_map(target).collect()
	}

	fn navigation(&self, writer: &Writer, mut navigation: Navigation) -> Navigation {
		let items = self.toc.iter().filter_map(|entry| {
			let target = writer.targets.get(html::anchor_id(entry.offset).as_str())?;
			let label: String =
				self.transcriber.transcribe_in_parts(entry.name, Spacing::Collapsed, &[]).cells.iter().collect();
			let label = label.trim();
			(!label.is_empty()).then(|| (entry.depth, NavigationItem::new(label).with_target(target)))
		});
		let contents = nest(&mut items.collect::<Vec<_>>().into_iter().peekable(), 0);
		if !contents.is_empty() {
			navigation.contents = contents;
		}
		navigation
	}
}

fn part_path(index: usize) -> String {
	format!("ebraille/part-{}.html", index + 1)
}

fn block_id(number: usize) -> String {
	format!("place-{number}")
}

/// The blocks in content documents, each starting with a chapter and the pages right before it.
fn split<'a>(blocks: &'a [Block], chapters: &HashSet<usize>) -> Vec<&'a [Block]> {
	let mut parts = Vec::new();
	let (mut start, mut length, mut pages_from) = (0, 0, 0);
	for (index, block) in blocks.iter().enumerate() {
		if matches!(block.tag, Tag::Page(_)) {
			continue;
		}
		let is_due = (chapters.contains(&block.number) && length >= SHORTEST_PART) || length >= LONGEST_PART;
		if is_due && pages_from > start {
			parts.push(&blocks[start..pages_from]);
			(start, length) = (pages_from, 0);
		}
		length += length_of(&block.content);
		pages_from = index + 1;
	}
	if start < blocks.len() {
		parts.push(&blocks[start..]);
	}
	parts
}

fn length_of(content: &[Content]) -> usize {
	fn of_inline(inline: &Inline) -> usize {
		match inline {
			Inline::Text(text) => text.len(),
			Inline::Break | Inline::Page(_) => 1,
			Inline::Styled(_, inner) => inner.iter().map(of_inline).sum(),
		}
	}
	content
		.iter()
		.map(|content| match content {
			Content::Block(block) => length_of(&block.content),
			Content::Inline(inline) => of_inline(inline),
		})
		.sum()
}

struct Writer<'a> {
	transcriber: &'a Transcriber,
	/// The address of the block each anchor leads to, by the anchor's `id`.
	targets: &'a HashMap<&'a str, String>,
	/// The blocks something leads to, which need an `id`.
	target_numbers: HashSet<usize>,
}

impl Writer<'_> {
	fn block(&self, block: &Block) -> Element {
		let mut spacing = Spacing::Collapsed;
		let element = match &block.tag {
			Tag::Paragraph => Element::new("p"),
			Tag::Heading(level) => Element::new(format!("h{level}")),
			Tag::Plain(name) => Element::new(*name),
			Tag::Cell { heading, spans } => {
				let cell = Element::new(if heading.is_some() { "th" } else { "td" });
				let cell = heading.iter().fold(cell, |cell, scope| cell.with_attribute("scope", *scope));
				spans.iter().fold(cell, |cell, (name, count)| cell.with_attribute(*name, count.to_string()))
			}
			Tag::Preformatted => {
				spacing = Spacing::Kept;
				Element::new("pre")
			}
			Tag::Rule => Element::new("hr"),
			Tag::Page(page) => return Element::block().with(self.page(page, true)),
		};
		let element =
			if self.target_numbers.contains(&block.number) { element.with_id(block_id(block.number)) } else { element };
		element.with_all(self.content(&block.content, spacing))
	}

	fn content(&self, content: &[Content], spacing: Spacing) -> Vec<Node> {
		content
			.chunk_by(|a, b| matches!((a, b), (Content::Inline(_), Content::Inline(_))))
			.flat_map(|run| {
				if let [Content::Block(block)] = run {
					return vec![self.block(block).into()];
				}
				let inline = run.iter().filter_map(|content| match content {
					Content::Inline(inline) => Some(inline),
					Content::Block(_) => None,
				});
				self.line(&inline.collect::<Vec<_>>(), spacing)
			})
			.collect()
	}

	/// A line of text, translated whole, since how a word is written in braille depends on those around it, and then cut into its parts.
	fn line(&self, inline: &[&Inline], spacing: Spacing) -> Vec<Node> {
		let mut line = Line { spacing, ..Line::default() };
		for inline in inline {
			line.add(inline);
		}
		let mut start = 0;
		for text in line.text.split('\n') {
			let end = start + text.chars().count();
			let emphasis: Vec<Marker> = line
				.emphasis
				.iter()
				.filter(|(_, from, until)| *from < end && *until > start)
				.map(|&(mtype, from, until)| {
					let from = from.max(start);
					Marker::new(mtype, DocPos::from_raw(from - start))
						.with_length(DocLen::from_raw(until.min(end) - from))
				})
				.collect();
			let braille = self.transcriber.transcribe_in_parts(text, spacing, &emphasis);
			let before = line.cells.len();
			line.cells.extend(braille.cells);
			let places = braille.places.iter().copied().map(|place| before + place);
			// Spaces at the end have no places, being left out.
			line.places.extend(places.chain(iter::repeat(line.cells.len())).take(end - start + 1));
			line.cells.push('\n');
			start = end + 1;
		}
		line.cells.pop();
		let mut at = 0;
		inline.iter().flat_map(|inline| self.part(inline, &line, &mut at)).collect()
	}

	fn part(&self, inline: &Inline, line: &Line, at: &mut usize) -> Vec<Node> {
		match inline {
			Inline::Text(text) => {
				let start = *at;
				*at += text.chars().count();
				let cells: String = line.cells[line.places[start]..line.places[*at]].iter().collect();
				if cells.is_empty() { Vec::new() } else { vec![cells.into()] }
			}
			Inline::Break => {
				*at += 1;
				vec![Element::line_break().into()]
			}
			Inline::Page(page) => {
				let is_space = |place: Option<usize>| {
					place.and_then(|place| line.text.chars().nth(place)).is_none_or(char::is_whitespace)
				};
				let (after_space, before_space) = (is_space(at.checked_sub(1)), is_space(Some(*at)));
				if !after_space && !before_space {
					// A word goes over the page, and a number in the middle of it would make two.
					return vec![self.page(page, false).into()];
				}
				let space = |is_there: bool| if is_there { Vec::new() } else { vec![Node::from(" ")] };
				[space(after_space), vec![self.page(page, true).into()], space(before_space)].concat()
			}
			Inline::Styled(style, inner) => {
				let inner: Vec<Node> = inner.iter().flat_map(|inline| self.part(inline, line, at)).collect();
				let element = match style {
					_ if inner.is_empty() => return inner,
					Style::Bold => Element::new("strong"),
					Style::Italic => Element::new("em"),
					Style::Underline => Element::new("em").with_class("underline"),
					Style::Link(Target::Web(address)) => Element::new("a").with_attribute("href", address),
					Style::Link(Target::Anchor(id)) => match self.targets.get(id.as_str()) {
						Some(target) => Element::link(target, inner[0].clone()).with_all(inner[1..].to_vec()),
						None => return inner,
					},
				};
				let element =
					if matches!(style, Style::Link(Target::Anchor(_))) { element } else { element.with_all(inner) };
				vec![element.into()]
			}
		}
	}

	/// The place a page starts, with its number to be read, or only as a label.
	fn page(&self, page: &Page, is_read: bool) -> Element {
		let number = page_number(page);
		let braille: String =
			self.transcriber.transcribe_in_parts(&number, Spacing::Collapsed, &[]).cells.iter().collect();
		let id = format!("page-{}", page.index + 1);
		if is_read {
			Element::page_break(id, braille, number)
		} else {
			Element::page_break(id, "", number).with_attribute("aria-label", braille)
		}
	}
}

/// The page's number, from a name such as "Page 12" or "xii".
fn page_number(page: &Page) -> String {
	let name = page.name.trim();
	let number = ["Page ", "Slide "].iter().find_map(|word| name.strip_prefix(word)).unwrap_or(name).trim();
	if number.is_empty() { (page.index + 1).to_string() } else { number.to_owned() }
}

#[derive(Default)]
struct Line {
	spacing: Spacing,
	/// The print, with a line feed for each break.
	text: String,
	length: usize,
	emphasis: Vec<(MarkerType, usize, usize)>,
	cells: Vec<char>,
	/// Where the cells of each character of the text begin, and where they end.
	places: Vec<usize>,
}

impl Line {
	fn add(&mut self, inline: &Inline) {
		match inline {
			Inline::Text(text) => {
				self.length += text.chars().count();
				// Only text set out in lines means its line feeds.
				let is_kept = self.spacing == Spacing::Kept;
				self.text
					.extend(text.chars().map(|character| if character == '\n' && !is_kept { ' ' } else { character }));
			}
			Inline::Break => {
				self.text.push('\n');
				self.length += 1;
			}
			Inline::Page(_) => {}
			Inline::Styled(style, inner) => {
				let start = self.length;
				for inline in inner {
					self.add(inline);
				}
				let mtype = match style {
					Style::Bold => MarkerType::Bold,
					Style::Italic => MarkerType::Italic,
					Style::Underline => MarkerType::Underline,
					Style::Link(_) => return,
				};
				self.emphasis.push((mtype, start, self.length));
			}
		}
	}
}

#[cfg(test)]
mod tests;
