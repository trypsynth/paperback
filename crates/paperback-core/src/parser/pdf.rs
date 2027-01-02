use std::{collections::HashMap, num::NonZeroUsize, panic, slice, thread};

use anyhow::Result;
use rayon::prelude::*;

use crate::{
	document::{DocPos, Document, DocumentBuffer, Marker, MarkerType, PageLayout, ParserContext},
	ocr::image_only_placeholder,
	panics,
	parser::{
		Parser,
		layout::{
			Line, PendingLink, RunningText, page_paragraphs, place_links, resolve_headings,
			running::{self, PageEdges},
			survey_running_text,
		},
		util::path::extract_title_from_path,
	},
	pdf_engine::{Document as PdfDocument, Error as PdfError, Page},
};

mod images;
mod links;
mod metadata;
mod structure;
mod tagged;
mod text;
mod toc;

use images::{
	PAGE_IMAGE_COVERAGE, announced_images, append_image, images_before_each_paragraph, images_by_position,
	page_largest_image_coverage,
};
use links::{collect_annotation_links, collect_web_links};
use metadata::{cleaned_metadata, map_load_error, metadata_title};
use structure::extract_tagged_page_text;
use tagged::{TaggedPage, append_tagged_page, tagged_running_lines, without_lines};
use text::{PageEvidence, WordPages, confirms, extract_text_lines};
use toc::extract_toc;

/// Every page is read before any is assembled, because running headers are only known once every page's edges have been seen.
#[derive(Default)]
struct PageContent {
	/// Its buffer's positions are relative to the page.
	tagged: Option<TaggedPage>,
	lines: Vec<Line>,
	/// Kept apart because a link annotation may sit before a bare URL that pdfium's scanner reported first, so each kind is placed by its own walk.
	web_links: Vec<PendingLink>,
	annotation_links: Vec<PendingLink>,
	image_tops: Vec<f64>,
	image_spans: Vec<(f64, f64)>,
	image_paths: Vec<String>,
	largest_image_coverage: f64,
}

fn read_page(
	page: Result<Page<'_>, PdfError>,
	page_index: usize,
	render_tables_inline: bool,
	layout: PageLayout,
	evidence: &mut PageEvidence,
) -> PageContent {
	let Ok(page) = page else {
		tracing::warn!(page_index, "failed to load pdf page, skipping its text");
		return PageContent::default();
	};
	let text_page = page.text();
	// Taken before the text so a tagged page whose tree names no figure can place its images among its blocks as it writes them.
	let announced = announced_images(&page);
	let mut content = PageContent {
		image_tops: announced.iter().map(|image| image.bounds.top).collect(),
		image_spans: announced.iter().map(|image| (image.bounds.left, image.bounds.right)).collect(),
		image_paths: announced.iter().map(|image| image.id.to_string()).collect(),
		largest_image_coverage: page_largest_image_coverage(&page),
		..Default::default()
	};
	let mut tagged = TaggedPage {
		buffer: DocumentBuffer::new(),
		display_text: String::new(),
		lines_info: Vec::new(),
		toc_items: Vec::new(),
	};
	// Reading by columns is for pages whose tags put them in the wrong order, so they are passed over.
	if !layout.reads_by_columns()
		&& extract_tagged_page_text(
			&page,
			text_page,
			page_index,
			&mut tagged.buffer,
			&mut tagged.display_text,
			&mut tagged.lines_info,
			&mut tagged.toc_items,
			render_tables_inline,
			&content.image_tops,
			&content.image_paths,
			evidence,
		) {
		content.tagged = Some(tagged);
	} else {
		content.lines = extract_text_lines(text_page, evidence, layout.reads_by_columns());
	}
	content.web_links = collect_web_links(text_page);
	content.annotation_links = collect_annotation_links(&page, text_page);
	content
}

/// A scanned sheet is one image over the whole page; half is well clear of a figure sitting among paragraphs.
const SCAN_IMAGE_COVERAGE: f64 = 0.5;

/// Room for a page number dressed up as "- 42 -", far short of a page of words.
const MAX_FURNITURE_CHARS: usize = 12;

/// Needs both halves: a page of text can carry a page number, and a full-page figure can carry a caption, which unlike a scan's watermark or running title never repeats.
fn is_scanned_with_only_furniture(page: &PageContent, running: &RunningText) -> bool {
	if page.largest_image_coverage < SCAN_IMAGE_COVERAGE {
		return false;
	}
	let text = if let Some(tagged) = &page.tagged {
		tagged.display_text.clone()
	} else {
		let body = text_without_running_lines(&page.lines, running);
		if body.trim().is_empty() && !page.lines.is_empty() {
			return true;
		}
		body
	};
	looks_like_page_number(&text)
}

/// Only edge lines are checked, the only place [`RunningText::contains`] is meant to be asked about.
fn text_without_running_lines(lines: &[Line], running: &RunningText) -> String {
	let bottom_edge = lines.len().saturating_sub(running::EDGE_LINES);
	lines
		.iter()
		.enumerate()
		.filter(|(index, line)| {
			let at_edge = *index < running::EDGE_LINES || *index >= bottom_edge;
			!(at_edge && running.contains(&line.text, line.size))
		})
		.map(|(_, line)| line.text.as_str())
		.collect::<Vec<_>>()
		.join(" ")
}

/// Letters rule it out, which keeps a figure-with-caption page from being mistaken for a scan.
fn looks_like_page_number(text: &str) -> bool {
	let trimmed = text.split_whitespace().collect::<Vec<_>>().join(" ");
	if trimmed.is_empty() || trimmed.chars().count() > MAX_FURNITURE_CHARS {
		return false;
	}
	let mut has_digit = false;
	for ch in trimmed.chars() {
		if ch.is_ascii_digit() {
			has_digit = true;
		} else if !ch.is_whitespace() && !ch.is_ascii_punctuation() {
			return false;
		}
	}
	has_digit
}

enum UntaggedLine {
	Text(String, bool),
	/// Only the content-stream path: an untagged page has no description to give for an image.
	Image(String),
}

fn untagged_page_lines(page: &PageContent, running_text: &RunningText, layout: PageLayout) -> Vec<UntaggedLine> {
	let (line_infos, paragraphs) = page_paragraphs(page.lines.clone(), running_text, layout);
	let line_tops: Vec<f64> = line_infos.iter().map(|line| line.top).collect();
	// The caller's image-only placeholder is more use on a scanned page than a line for each piece it was scanned into.
	if paragraphs.is_empty() {
		return Vec::new();
	}
	// An untagged page says nothing about where its images belong, so each is placed by where it was drawn.
	let images = if layout.reads_by_columns() {
		let starts: Vec<usize> = paragraphs.iter().map(|(.., line_index)| *line_index).collect();
		images_by_position(&page.image_tops, &page.image_spans, &line_infos, &starts)
	} else {
		let paragraph_tops: Vec<f64> = paragraphs
			.iter()
			.map(|(.., line_index)| line_tops.get(*line_index).copied().unwrap_or(f64::NEG_INFINITY))
			.collect();
		let mut next = 0;
		images_before_each_paragraph(&page.image_tops, &paragraph_tops)
			.into_iter()
			.map(|count| {
				next += count;
				(next - count..next).collect()
			})
			.collect()
	};
	let image = |index: &usize| UntaggedLine::Image(page.image_paths.get(*index).cloned().unwrap_or_default());
	let mut lines = Vec::with_capacity(paragraphs.len());
	for ((text, is_heading, _), before) in paragraphs.iter().zip(&images) {
		lines.extend(before.iter().map(image));
		lines.push(UntaggedLine::Text(text.clone(), *is_heading));
	}
	lines.extend(images[paragraphs.len()].iter().map(image));
	lines
}

/// Tagged lines are only taken out here, so `strip` has to be honoured here rather than by ignoring the returned survey.
fn strip_tagged_running_text(pages: &mut [PageContent], strip: bool, layout: PageLayout) -> RunningText {
	let untagged = pages.iter().filter(|page| page.tagged.is_none()).map(|page| page.lines.as_slice());
	let running_text = survey_running_text(untagged, strip, layout.reads_by_columns());
	// Most tagged PDFs mark running headers as artifacts, but some tag them as ordinary paragraphs.
	let tagged_edges: Vec<PageEdges> = pages
		.iter()
		.filter_map(|page| page.tagged.as_ref())
		.map(|tagged| {
			let lines: Vec<String> = tagged.lines_info.iter().map(|(_, text)| text.clone()).collect();
			PageEdges::of_texts(&lines)
		})
		.collect();
	let tagged_running = running::detect_tagged(&tagged_edges);
	tracing::debug!(
		tagged_running_text_count = tagged_running.len(),
		tagged_page_count = tagged_edges.len(),
		"surveyed tagged pages for running headers and footers"
	);
	if strip {
		for page in pages.iter_mut() {
			if let Some(tagged) = page.tagged.take() {
				let doomed = tagged_running_lines(&tagged, &tagged_running);
				page.tagged = Some(without_lines(tagged, &doomed));
			}
		}
	}
	running_text
}

fn load_document(context: &ParserContext) -> Result<PdfDocument> {
	PdfDocument::open(&context.file_path, context.password.as_deref()).map_err(|err| {
		let mapped = map_load_error(err);
		tracing::warn!(path = %context.file_path, error = %mapped, "failed to load pdf document");
		mapped
	})
}

/// Runs of neighbouring pages, so the pages a thread judges hyphens by lie close to the ones it reads.
const RUN_LENGTH: usize = 16;

/// Each thread keeps one page cache so a book's fonts are read once per thread, and reads runs in order so [`PageEvidence`] judges almost every hyphen from its own pages; the few it misjudges are read again against every page.
fn read_pages(
	document: &PdfDocument,
	page_count: usize,
	render_tables_inline: bool,
	layout: PageLayout,
) -> Vec<PageContent> {
	let runs = page_count.div_ceil(RUN_LENGTH);
	let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get).clamp(1, runs.max(1));
	let (read, words): (Vec<_>, Vec<_>) = thread::scope(|scope| {
		#[expect(clippy::needless_collect, reason = "every thread has to be started before the first one is waited on")]
		let handles: Vec<_> = (0..threads)
			.map(|thread| {
				scope.spawn(move || {
					panics::passed_on(|| {
						let cache = document.page_cache();
						let mut words = WordPages::default();
						let mut pages = Vec::new();
						for run in (thread..runs).step_by(threads) {
							let start = run * RUN_LENGTH;
							for index in start..(start + RUN_LENGTH).min(page_count) {
								let mut evidence = PageEvidence::new(index, slice::from_ref(&words));
								let content = read_page(
									document.page_with(index, &cache),
									index,
									render_tables_inline,
									layout,
									&mut evidence,
								);
								let (own, judgements) = evidence.finish();
								words.add(index, own);
								pages.push((index, content, judgements));
							}
						}
						(pages, words)
					})
				})
			})
			.collect();
		handles.into_iter().map(|handle| handle.join().unwrap_or_else(|panic| panic::resume_unwind(panic))).unzip()
	});
	let mut read: Vec<_> = read.into_iter().flatten().collect();
	read.sort_unstable_by_key(|(index, ..)| *index);
	let misjudged: Vec<usize> = read
		.iter()
		.filter(|(index, _, judgements)| !confirms(judgements, *index, &words))
		.map(|(index, ..)| *index)
		.collect();
	tracing::debug!(misjudged = misjudged.len(), "pdf pages read again for their hyphens");
	let reread: Vec<PageContent> = misjudged
		.par_iter()
		.map_init(
			|| document.page_cache(),
			|cache, &index| {
				read_page(
					document.page_with(index, cache),
					index,
					render_tables_inline,
					layout,
					&mut PageEvidence::new(index, &words),
				)
			},
		)
		.collect();
	let mut pages: Vec<PageContent> = read.into_iter().map(|(_, content, _)| content).collect();
	for (index, content) in misjudged.into_iter().zip(reread) {
		pages[index] = content;
	}
	pages
}

pub struct PdfParser;

impl Parser for PdfParser {
	fn parse(&self, context: &ParserContext) -> Result<Document> {
		tracing::debug!(path = %context.file_path, "parsing pdf document");
		let render_tables_inline = context.render_tables_inline;
		let document = load_document(context)?;
		let mut buffer = DocumentBuffer::new();
		let mut page_offsets = Vec::new();
		let mut id_positions = HashMap::new();
		let mut page_lines_info: Vec<Vec<(DocPos, String)>> = Vec::new();
		let page_count = document.page_count();
		let mut any_tags_processed = false;
		let mut flat_toc_items = Vec::new();
		let mut has_any_text = false;
		let mut has_any_images = false;
		let mut detected_heading_positions: Vec<(DocPos, String)> = Vec::new();
		let mut pages = read_pages(&document, page_count, render_tables_inline, context.page_layout);
		let running_text = strip_tagged_running_text(&mut pages, context.strip_running_text, context.page_layout);
		// Laying out an untagged page is what putting the document together spends its time on, and it needs only the page and the survey, so every page is laid out at once.
		let untagged: Vec<Vec<UntaggedLine>> = pages
			.par_iter()
			.map(|page| {
				if page.tagged.is_none() {
					untagged_page_lines(page, &running_text, context.page_layout)
				} else {
					Vec::new()
				}
			})
			.collect();
		let pages = pages.into_iter().enumerate().zip(untagged).zip(document.page_labels());
		for (((page_index, page), untagged), label) in pages {
			let marker_position = buffer.end();
			page_offsets.push(marker_position);
			id_positions.insert(format!("page_{page_index}"), marker_position);
			buffer.add_marker(
				Marker::new(MarkerType::PageBreak, marker_position)
					.with_text(format!("Page {}", page_index + 1))
					.with_reference(label),
			);
			let page_start_offset = buffer.end();
			let mut page_display_text = String::new();
			let mut current_lines_info = Vec::new();
			// Without this a scanned book with burned-in page numbers reads as "[Image]" and a bare number on every page, with no way to OCR the words.
			if is_scanned_with_only_furniture(&page, &running_text) {
				has_any_images = true;
				let placeholder_position = buffer.end();
				buffer.add_marker(Marker::new(MarkerType::ImageOnlyPage, placeholder_position));
				buffer.append(&image_only_placeholder());
				buffer.append("\n");
				page_lines_info.push(current_lines_info);
				continue;
			}
			if let Some(tagged) = page.tagged {
				any_tags_processed = true;
				has_any_text = true;
				append_tagged_page(&mut buffer, tagged.buffer, page_start_offset);
				page_display_text = tagged.display_text;
				current_lines_info = tagged
					.lines_info
					.into_iter()
					.map(|(pos, text)| (pos + page_start_offset.from_start(), text))
					.collect();
				flat_toc_items.extend(tagged.toc_items.into_iter().map(|(level, mut item)| {
					item.offset += page_start_offset.from_start();
					(level, item)
				}));
			} else {
				for line in untagged {
					match line {
						UntaggedLine::Image(path) => {
							let reference = format!("pdf:{page_index}:{path}");
							append_image(
								&mut buffer,
								MarkerType::Image,
								"",
								&mut page_display_text,
								&mut current_lines_info,
								&reference,
							);
						}
						UntaggedLine::Text(text, is_heading) => {
							has_any_text = true;
							let current_offset = buffer.end();
							if is_heading {
								detected_heading_positions.push((current_offset, text.clone()));
							}
							current_lines_info.push((current_offset, text.clone()));
							buffer.append(&text);
							buffer.append("\n");
							page_display_text.push_str(&text);
							page_display_text.push('\n');
						}
					}
				}
			}
			// A page-sized scan is left out of `image_tops` so it isn't announced, but a page that is nothing else still needs its OCR placeholder.
			let page_has_image = !page.image_tops.is_empty() || page.largest_image_coverage >= PAGE_IMAGE_COVERAGE;
			if page_has_image {
				has_any_images = true;
			}
			// The OCR flow matches on the marker, not the text, so changing the UI language cannot strand a placeholder.
			let page_has_text = buffer.end() > page_start_offset;
			if !page_has_text && page_has_image {
				let placeholder_position = buffer.end();
				buffer.add_marker(Marker::new(MarkerType::ImageOnlyPage, placeholder_position));
				buffer.append(&image_only_placeholder());
				buffer.append("\n");
			}
			place_links(&page.web_links, page_start_offset, &page_display_text, &mut buffer);
			place_links(&page.annotation_links, page_start_offset, &page_display_text, &mut buffer);
			page_lines_info.push(current_lines_info);
		}
		let title = metadata_title(&document).unwrap_or_else(|| extract_title_from_path(&context.file_path));
		let author = cleaned_metadata(document.metadata().author).unwrap_or_default();
		let mut toc_items = extract_toc(&document, &page_offsets, &page_lines_info);
		let toc_source = if !toc_items.is_empty() {
			"bookmarks"
		} else if any_tags_processed {
			if flat_toc_items.is_empty() { "none" } else { "structure tree" }
		} else if !detected_heading_positions.is_empty() {
			"font-size detected headings"
		} else {
			"none"
		};
		resolve_headings(&mut buffer, &mut toc_items, flat_toc_items, detected_heading_positions, any_tags_processed);
		tracing::debug!(toc_source, toc_item_count = toc_items.len(), "resolved pdf toc source");
		let mut doc = Document::new();
		doc.set_buffer(buffer);
		doc.title = title;
		doc.author = author;
		doc.toc_items = toc_items;
		doc.id_positions = id_positions;
		tracing::debug!(
			path = %context.file_path,
			page_count,
			tagged_extraction_used = any_tags_processed,
			images_only = (!has_any_text && has_any_images),
			toc_source,
			"finished parsing pdf document"
		);
		Ok(doc)
	}
}

#[cfg(test)]
mod tests {
	use super::{
		Line, PageContent, PageEdges, PdfParser, TaggedPage, is_scanned_with_only_furniture, looks_like_page_number,
		running::detect,
	};
	use crate::{
		document::{DocumentBuffer, MarkerType, ParserContext},
		parser::Parser,
		util::test_support::{PDF_PAGE_LABELS, TempDir, numbered_pdf},
	};

	const BODY: f64 = 10.0;

	fn line(text: &str) -> Line {
		Line {
			text: text.to_string(),
			size: BODY,
			top: 0.0,
			bottom: 0.0,
			left: 0.0,
			right: 0.0,
			monospaced: false,
			bold: false,
		}
	}

	fn page(coverage: f64, lines: &[&str]) -> PageContent {
		PageContent {
			largest_image_coverage: coverage,
			lines: lines.iter().map(|text| line(text)).collect(),
			..Default::default()
		}
	}

	fn running(pages: &[PageContent]) -> super::RunningText {
		let edges: Vec<PageEdges> = pages.iter().map(|page| PageEdges::of(&page.lines, false)).collect();
		detect(&edges, BODY)
	}

	/// The text keeps the page's number in the file.
	#[test]
	fn pages_keep_the_documents_own_numbers() {
		let dir = TempDir::new("pdf-pages");
		let path = dir.write_str("mill.pdf", numbered_pdf());
		let document = PdfParser.parse(&ParserContext::new(path)).expect("read the document");
		let pages: Vec<_> =
			document.buffer.markers.iter().filter(|marker| marker.mtype == MarkerType::PageBreak).collect();
		assert_eq!(pages.iter().map(|page| page.reference.as_str()).collect::<Vec<_>>(), PDF_PAGE_LABELS);
		assert_eq!((pages[0].text.as_str(), pages[7].text.as_str()), ("Page 1", "Page 8"));
	}

	/// The reported case: a scanned magazine with the same advert stamped on every page.
	#[test]
	fn a_scan_whose_only_text_repeats_on_every_page_is_a_scan() {
		let pages: Vec<_> = (0..6).map(|_| page(0.95, &["Crowdfunded 190+ magazines, WeChat jiage8117"])).collect();
		assert!(is_scanned_with_only_furniture(&pages[0], &running(&pages)));
	}

	/// Fills `lines_info` because the tagged survey reads it and `without_lines` rebuilds from it; without it the page would never be stripped and the test would pass for the wrong reason.
	fn tagged_page(blocks: &[&str]) -> PageContent {
		let mut tagged = TaggedPage {
			buffer: DocumentBuffer::new(),
			display_text: String::new(),
			lines_info: Vec::new(),
			toc_items: Vec::new(),
		};
		for block in blocks {
			let position = tagged.buffer.end();
			tagged.lines_info.push((position, (*block).to_string()));
			tagged.buffer.append(block);
			tagged.buffer.append("\n");
		}
		tagged.display_text = tagged.buffer.content.clone();
		PageContent { tagged: Some(tagged), ..Default::default() }
	}

	fn tagged_texts(pages: &[PageContent]) -> Vec<String> {
		pages.iter().map(|page| page.tagged.as_ref().map_or(String::new(), |t| t.buffer.content.clone())).collect()
	}

	/// Tagged lines are removed inside the survey, so a flag applied only to its answer would still lose them.
	#[test]
	fn turning_the_strip_off_keeps_the_repeated_lines_of_a_tagged_page() {
		let make = || {
			(0..6)
				.map(|page| {
					// The survey won't empty a page whose every line repeats, and it blanks digit runs, so each body differs in letters.
					let body = format!("words unique to the {} page", char::from(b'a' + u8::try_from(page).unwrap()));
					tagged_page(&["BOOK TITLE", body.as_str(), "a closing line", "and one after that"])
				})
				.collect::<Vec<_>>()
		};
		let mut stripped = make();
		super::strip_tagged_running_text(&mut stripped, true, super::PageLayout::Automatic);
		let kept = tagged_texts(&stripped);
		assert!(
			kept.iter().all(|text| !text.contains("BOOK TITLE")),
			"the survey should have taken the repeated line out: {kept:?}"
		);

		let mut untouched = make();
		super::strip_tagged_running_text(&mut untouched, false, super::PageLayout::Automatic);
		assert!(
			tagged_texts(&untouched).iter().all(|text| text.contains("BOOK TITLE")),
			"a document converted as it is should keep every line"
		);
	}

	#[test]
	fn a_full_page_figure_with_its_own_caption_is_not_a_scan() {
		let mut pages: Vec<_> = (0..6).map(|_| page(0.95, &["Crowdfunded 190+ magazines, WeChat jiage8117"])).collect();
		pages[0] = page(0.95, &["Figure 3. The river delta at dawn.", "Crowdfunded 190+ magazines, WeChat jiage8117"]);
		assert!(!is_scanned_with_only_furniture(&pages[0], &running(&pages)));
	}

	#[test]
	fn repeated_text_on_a_page_without_a_large_image_is_not_a_scan() {
		let pages: Vec<_> = (0..6).map(|_| page(0.1, &["Crowdfunded 190+ magazines, WeChat jiage8117"])).collect();
		assert!(!is_scanned_with_only_furniture(&pages[0], &running(&pages)));
	}

	#[test]
	fn a_page_number_is_recognised_as_furniture() {
		assert!(looks_like_page_number("42"));
		assert!(looks_like_page_number("  42  "));
		assert!(looks_like_page_number("- 42 -"));
		assert!(looks_like_page_number("[12]"));
	}

	#[test]
	fn text_with_letters_is_not_furniture() {
		assert!(!looks_like_page_number("Page 3"));
		assert!(!looks_like_page_number("Chapter One"));
		assert!(!looks_like_page_number("iv"));
		assert!(!looks_like_page_number(""));
		assert!(!looks_like_page_number("- -"));
		assert!(!looks_like_page_number("1234567890123"));
	}
}
