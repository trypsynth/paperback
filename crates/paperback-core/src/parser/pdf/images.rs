//! A tagged page that tags none of its images still gets them, placed by height through [`UnclaimedImages`], since trusting its tree would lose them all: the menu in #857 draws five and declares no figure.
use std::collections::VecDeque;

use crate::{
	document::{DocLen, DocPos, DocumentBuffer, Marker, MarkerType},
	parser::layout::Line,
	pdf_engine::{ObjectKind, Page, PageImage},
	t,
};

/// An undescribed image still gets a line: a reader who cannot see the page has no other way of knowing one is there.
pub(super) fn append_image(
	buffer: &mut DocumentBuffer,
	mtype: MarkerType,
	description: &str,
	page_display_text: &mut String,
	current_lines_info: &mut Vec<(DocPos, String)>,
	reference: &str,
) {
	// TRANSLATORS: Label inserted before a figure or image's description, e.g. "[Figure: a cat sleeping]"
	let label = if mtype == MarkerType::Figure { t("Figure") } else { t("Image") };
	let line = if description.is_empty() { format!("[{label}]") } else { format!("[{label}: {description}]") };
	let offset = buffer.end();
	current_lines_info.push((offset, line.clone()));
	buffer.add_marker(
		Marker::new(mtype, offset)
			.with_text(description.to_string())
			.with_length(DocLen::of(&line))
			.with_reference(reference.to_string()),
	);
	buffer.append(&line);
	buffer.append("\n");
	// Kept in step with the buffer because `place_links` measures its offsets against this, and a line written to one and not the other moves every link on the page.
	page_display_text.push_str(&line);
	page_display_text.push('\n');
}

/// A scanned book with an OCR text layer draws each sheet as one image under its invisible text, and announcing that put an "[Image]" with nothing behind it on every page (#1046).
pub(super) const PAGE_IMAGE_COVERAGE: f64 = 0.9;

/// A page laid out from HTML draws its spacers and hairline rules as images a fraction of a point across.
const MIN_IMAGE_SIDE: f64 = 4.0;

fn is_announced_image(image: &PageImage, page_area: f64) -> bool {
	let (width, height) = (image.bounds.width(), image.bounds.height());
	let covers_page = page_area > 0.0 && width * height / page_area >= PAGE_IMAGE_COVERAGE;
	width >= MIN_IMAGE_SIDE && height >= MIN_IMAGE_SIDE && !covers_page
}

/// The images a reader is told about, top of the page first.
pub(super) fn announced_images(page: &Page) -> Vec<PageImage> {
	let page_area = page.width() * page.height();
	let mut images: Vec<PageImage> = page.images().filter(|image| is_announced_image(image, page_area)).collect();
	images.sort_by(|a, b| b.bounds.top.total_cmp(&a.bounds.top));
	images
}

/// The largest single image, not the images added together: a page tiled with small decorations is not a scan.
pub(super) fn page_largest_image_coverage(page: &Page) -> f64 {
	let page_area = page.width() * page.height();
	if page_area <= 0.0 {
		return 0.0;
	}
	let largest = page
		.objects()
		.filter(|object| object.kind() == ObjectKind::Image)
		.filter_map(|object| object.bounds())
		.map(|bounds| bounds.width() * bounds.height())
		.fold(0.0_f64, f64::max);
	(largest / page_area).min(1.0)
}

pub(super) struct UnclaimedImages {
	images: VecDeque<(f64, String)>,
	page_index: usize,
}

impl UnclaimedImages {
	pub(super) fn new(tops: &[f64], paths: &[String], page_index: usize) -> Self {
		Self { images: tops.iter().copied().zip(paths.iter().cloned()).collect(), page_index }
	}

	pub(super) fn is_empty(&self) -> bool {
		self.images.is_empty()
	}

	pub(super) fn place_above(
		&mut self,
		top: f64,
		buffer: &mut DocumentBuffer,
		page_display_text: &mut String,
		current_lines_info: &mut Vec<(DocPos, String)>,
	) {
		while self.images.front().is_some_and(|(image_top, _)| *image_top > top) {
			if let Some((_, path)) = self.images.pop_front() {
				let reference = format!("pdf:{}:{path}", self.page_index);
				append_image(buffer, MarkerType::Image, "", page_display_text, current_lines_info, &reference);
			}
		}
	}
}

/// One count per paragraph plus a last one for images below them all; both inputs must run down the page from the same edge.
pub(super) fn images_before_each_paragraph(image_tops: &[f64], paragraph_tops: &[f64]) -> Vec<usize> {
	let mut counts = vec![0; paragraph_tops.len() + 1];
	let mut image = 0;
	for (index, paragraph_top) in paragraph_tops.iter().enumerate() {
		while image < image_tops.len() && image_tops[image] > *paragraph_top {
			counts[index] += 1;
			image += 1;
		}
	}
	counts[paragraph_tops.len()] = image_tops.len() - image;
	counts
}

/// For a page read by columns, whose paragraphs don't run down it in order: an image goes before the paragraph holding the first line read under it, a line beside it if there is one. One list per paragraph plus a last one for the rest.
pub(super) fn images_by_position(
	image_tops: &[f64],
	image_spans: &[(f64, f64)],
	lines: &[Line],
	paragraph_starts: &[usize],
) -> Vec<Vec<usize>> {
	let mut placed = vec![Vec::new(); paragraph_starts.len() + 1];
	for (index, (top, (left, right))) in image_tops.iter().zip(image_spans).enumerate() {
		let below = |line: &Line| line.top <= *top;
		let beside = |line: &Line| line.left < *right && line.right > *left;
		let first = lines.iter().position(|line| below(line) && beside(line)).or_else(|| lines.iter().position(below));
		let paragraph = first.map_or(paragraph_starts.len(), |line| {
			paragraph_starts.partition_point(|start| *start <= line).saturating_sub(1)
		});
		placed[paragraph].push(index);
	}
	placed
}

#[cfg(test)]
mod tests {
	use super::{UnclaimedImages, append_image, images_before_each_paragraph, images_by_position};
	use crate::{
		document::{DocumentBuffer, MarkerType},
		parser::layout::Line,
	};

	#[test]
	fn an_image_read_by_columns_goes_before_the_first_line_under_it_in_its_column() {
		let line = |left: f64, right: f64, top: f64| Line {
			text: String::from("text"),
			size: 10.0,
			top,
			bottom: top - 10.0,
			left,
			right,
			monospaced: false,
			bold: false,
		};
		let lines = [line(300.0, 550.0, 700.0), line(50.0, 280.0, 500.0), line(300.0, 550.0, 650.0)];
		let placed = images_by_position(&[680.0, 20.0], &[(50.0, 280.0), (300.0, 550.0)], &lines, &[0, 1, 2]);
		assert_eq!(placed, [vec![], vec![0], vec![], vec![1]]);
	}

	#[test]
	fn a_described_figure_is_written_as_a_line_of_its_own() {
		let mut buffer = DocumentBuffer::new();
		let mut page_text = String::new();
		let mut lines_info = Vec::new();
		append_image(&mut buffer, MarkerType::Figure, "a cat sleeping", &mut page_text, &mut lines_info, "pdf:2:0/1");
		assert_eq!(buffer.content, "[Figure: a cat sleeping]\n");
		assert_eq!(page_text, buffer.content, "the display text has to mirror the buffer for link placement");
		assert_eq!(lines_info.len(), 1);
		let marker = buffer.markers.iter().find(|m| m.mtype == MarkerType::Figure).expect("Figure marker");
		assert_eq!(marker.position, 0);
		assert_eq!(marker.text, "a cat sleeping", "the marker keeps the description on its own");
		assert_eq!(marker.length, "[Figure: a cat sleeping]".len());
		assert_eq!(marker.reference, "pdf:2:0/1", "the marker names where the picture sits so it can be saved");
	}

	#[test]
	fn an_undescribed_image_still_gets_a_line() {
		let mut buffer = DocumentBuffer::new();
		let mut page_text = String::new();
		let mut lines_info = Vec::new();
		append_image(&mut buffer, MarkerType::Image, "", &mut page_text, &mut lines_info, "");
		assert_eq!(buffer.content, "[Image]\n");
		assert!(buffer.markers.iter().any(|m| m.mtype == MarkerType::Image));
	}

	/// Y grows up the page.
	#[test]
	fn images_land_between_the_paragraphs_they_were_drawn_between() {
		assert_eq!(images_before_each_paragraph(&[600.0, 400.0], &[700.0, 500.0, 300.0]), vec![0, 1, 1, 0]);
	}

	#[test]
	fn images_outside_the_text_go_at_the_ends() {
		assert_eq!(images_before_each_paragraph(&[800.0, 100.0], &[700.0, 500.0]), vec![1, 0, 1]);
	}

	#[test]
	fn no_image_is_dropped() {
		let counts = images_before_each_paragraph(&[200.0, 150.0, 100.0], &[700.0]);
		assert_eq!(counts.iter().sum::<usize>(), 3);
	}

	#[test]
	fn a_page_with_no_paragraphs_holds_every_image_back() {
		assert_eq!(images_before_each_paragraph(&[500.0], &[]), vec![1]);
	}

	#[test]
	fn unclaimed_images_go_in_front_of_the_first_block_below_each() {
		let mut images =
			UnclaimedImages::new(&[700.0, 500.0, 100.0], &["0".to_string(), "1".to_string(), "2".to_string()], 0);
		let mut buffer = DocumentBuffer::new();
		let mut page_text = String::new();
		let mut lines_info = Vec::new();
		let mut place = |top: f64, images: &mut UnclaimedImages, buffer: &mut DocumentBuffer| {
			images.place_above(top, buffer, &mut page_text, &mut lines_info);
		};
		place(600.0, &mut images, &mut buffer);
		assert_eq!(buffer.content.matches("[Image]").count(), 1);
		place(300.0, &mut images, &mut buffer);
		assert_eq!(buffer.content.matches("[Image]").count(), 2);
		assert!(!images.is_empty(), "the one at 100 is below both blocks");
		place(f64::NEG_INFINITY, &mut images, &mut buffer);
		assert_eq!(buffer.content.matches("[Image]").count(), 3);
		assert!(images.is_empty());
		assert_eq!(lines_info.len(), 3, "one line per image");
		assert_eq!(buffer.markers.iter().filter(|m| m.mtype == MarkerType::Image).count(), 3);
	}

	#[test]
	fn a_page_whose_tree_claims_its_figures_places_nothing() {
		let mut images = UnclaimedImages::new(&[], &[], 0);
		let mut buffer = DocumentBuffer::new();
		let mut page_text = String::new();
		let mut lines_info = Vec::new();
		assert!(images.is_empty());
		images.place_above(f64::NEG_INFINITY, &mut buffer, &mut page_text, &mut lines_info);
		assert_eq!(buffer.content, "");
		assert!(lines_info.is_empty());
	}
}
