//! What happens to one scanned page between the scanner and the document: the blank check, OCR with a retry in the other orientations, and the checks for a page that isn't lined up. The OCR engine is passed in, so tests run these with a stand-in.

use std::borrow::Cow;

use image::imageops::FilterType;
use paperback_core::{
	ocr::RecognizedLine,
	scan::check::{self, Turn},
};

use crate::{
	ocr::{self, OcrError},
	scanning::scanner::DynamicImage,
};

/// Lines read, and the size of the image they were read from, which their word boxes are measured in.
pub type Reading = (Vec<RecognizedLine>, u32, u32);

#[derive(Debug, Default)]
pub struct ReadPage {
	pub lines: Vec<RecognizedLine>,
	/// Words, or characters in scripts written without spaces.
	pub amount: check::TextAmount,
	/// Text that looks like text, which bleed-through from the other side and specks don't make.
	pub plausible: usize,
	pub turn: Option<Turn>,
	/// The page turned right way up, to replace the scanned one.
	pub turned: Option<DynamicImage>,
	pub little_text: bool,
	pub cut_off: bool,
	pub error: Option<OcrError>,
}

#[must_use]
pub fn is_blank(page: &DynamicImage) -> bool {
	check::is_blank(check::ink_share(page))
}

/// How a run treats each page it's handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// A blank page is asked about: it's probably the wrong side up.
	Flatbed,
	/// One side of each sheet, every page kept; a blank one is said to look blank, since it may be the wrong side up.
	Feeder,
	/// One side of each sheet, leaving out blank pages (opt-in): a page with no ink, or whose only ink is show-through from the other side. A page with ink that OCR can't read (a photo, handwriting, another script) is kept.
	FeederSkip,
	/// Both sides of each sheet, leaving out the blank sides the same way, so a one-sided stack, face up or face down, comes out as its printed pages (opt-in).
	BothSidesSmart,
	/// Both sides of each sheet, every one kept: the default for two-sided scanning.
	BothSidesAll,
	/// A document camera's picture, treated as a flatbed page once it's brightened.
	Camera,
}

/// Fewer plausible words than this and a side reads as having no text: a page number, a speck, or show-through from the printed side.
const SIDE_TEXT_WORDS: usize = 3;

/// Whether OCR found real text on a side. With no OCR engine the ink is all there is to go on.
#[must_use]
pub fn side_has_text(read: &ReadPage, page: &DynamicImage) -> bool {
	if read.error.is_some() { !is_blank(page) } else { read.plausible >= SIDE_TEXT_WORDS }
}

/// For skipping blank sides: a side with ink is kept unless that ink is show-through, so a page OCR can't read (a photo, a signature, handwriting, a table of figures, a script the OCR language doesn't cover) isn't lost. Show-through is the other side's print seen from behind, mirrored, so it reads as text only when the side is flipped over.
#[must_use]
pub fn is_blank_side(read: &ReadPage, page: &DynamicImage, recognize: &mut Recognize<'_>) -> bool {
	if is_blank(page) {
		return true;
	}
	if side_has_text(read, page) || read.error.is_some() {
		return false;
	}
	reads_mirrored(page, recognize)
}

type Recognize<'a> = dyn FnMut(&DynamicImage) -> Result<Reading, OcrError> + 'a;

/// Whether the side reads as text once mirrored, the right way up or upside down (a sheet face down in the feeder shows its print through upside down as well).
fn reads_mirrored(page: &DynamicImage, recognize: &mut Recognize<'_>) -> bool {
	[page.fliph(), page.flipv()]
		.iter()
		.any(|flipped| recognize(flipped).is_ok_and(|(lines, ..)| check::plausible_text(&lines) >= SIDE_TEXT_WORDS))
}

/// Whether the OCR engine reads a page upside down by itself. Apple's Vision does; Windows' OCR and Tesseract read an upside-down page as nonsense instead, with plenty of it looking like words.
const ENGINE_TURNS_PAGES: bool = cfg!(target_os = "macos");

/// `recognize` reads one image; it's called again for each other orientation tried.
pub fn read(page: &DynamicImage, recognize: &mut dyn FnMut(&DynamicImage) -> Result<Reading, OcrError>) -> ReadPage {
	read_with(page, recognize, !ENGINE_TURNS_PAGES)
}

/// With `try_upside_down`, the page is always read upside down as well, since a page of text read upside down comes back as plenty of word-shaped nonsense ("puo", "aq", "pauom"), far more than [`check::worth_turning`] lets through; which way wins is still up to [`check::best_turn`]. All four ways are tried only when the page as scanned reads poorly.
fn read_with(
	page: &DynamicImage,
	recognize: &mut dyn FnMut(&DynamicImage) -> Result<Reading, OcrError>,
	try_upside_down: bool,
) -> ReadPage {
	let (mut lines, mut width, mut height) = match recognize(page) {
		Ok(reading) => reading,
		Err(error) => return ReadPage { error: Some(error), ..ReadPage::default() },
	};
	let mut result = ReadPage::default();
	let upright = check::plausible_text(&lines);
	let turns: &[Turn] = if check::worth_turning(upright) {
		&Turn::OTHERS
	} else if try_upside_down {
		&[Turn::Half]
	} else {
		&[]
	};
	if !turns.is_empty() {
		let mut tried = vec![(Turn::None, upright)];
		let mut best: Option<(Turn, DynamicImage, Reading)> = None;
		for &turn in turns {
			let turned = turn.apply(page);
			let Ok(reading) = recognize(&turned) else { continue };
			let words = check::plausible_text(&reading.0);
			let beats_best = tried.iter().skip(1).all(|(_, other)| words > *other);
			tried.push((turn, words));
			if beats_best {
				best = Some((turn, turned, reading));
			}
			// Clearly readable now, so the remaining turns would only cost time.
			if check::reads_clearly(words) {
				break;
			}
		}
		if let Some((turn, turned, reading)) = best.filter(|(turn, ..)| check::best_turn(&tried) == *turn) {
			(lines, width, height) = reading;
			result.turn = Some(turn);
			result.turned = Some(turned);
		}
	}
	result.amount = check::text_amount(&lines);
	result.plausible = check::plausible_text(&lines);
	result.little_text = check::little_text(result.amount);
	result.cut_off = check::cut_off_edges(&lines, width, height).any();
	result.lines = lines;
	result
}

/// A camera's picture is dim and gray: stretched to black and white, a PEARL page went from about 30% of its words read to almost 90%.
#[must_use]
pub fn brighten(page: &DynamicImage) -> DynamicImage {
	let gray = page.to_luma8();
	let mut counts = [0_usize; 256];
	for pixel in gray.pixels() {
		counts[usize::from(pixel.0[0])] += 1;
	}
	// The darkest and lightest half percent are specks and glare.
	let cut = gray.pixels().len() / 200;
	let level = |from_light: bool| {
		let mut seen = 0;
		(0..256).map(|step| if from_light { 255 - step } else { step }).find(|&level| {
			seen += counts[level];
			seen > cut
		})
	};
	let (Some(low), Some(high)) = (level(false), level(true)) else { return page.clone() };
	// Too little contrast to be a page: stretching it would only blow up noise.
	if high < low + 32 {
		return page.clone();
	}
	let table: Vec<u8> = (0..256)
		.map(|level: usize| u8::try_from(level.saturating_sub(low) * 255 / (high - low)).unwrap_or(u8::MAX))
		.collect();
	if let DynamicImage::ImageLuma8(image) = page {
		let mut image = image.clone();
		image.pixels_mut().for_each(|pixel| pixel.0[0] = table[usize::from(pixel.0[0])]);
		return DynamicImage::ImageLuma8(image);
	}
	let mut image = page.to_rgb8();
	image.pixels_mut().for_each(|pixel| pixel.0 = pixel.0.map(|value| table[usize::from(value)]));
	DynamicImage::ImageRgb8(image)
}

/// A camera's picture is small for the page in it: doubled, a PEARL page read 93% of its words rather than 88%.
pub fn enlarged(page: &DynamicImage) -> Cow<'_, DynamicImage> {
	const ENLARGE_BELOW: u32 = 2000;
	if page.width().max(page.height()) >= ENLARGE_BELOW {
		return Cow::Borrowed(page);
	}
	Cow::Owned(page.resize_exact(page.width() * 2, page.height() * 2, FilterType::Lanczos3))
}

/// A camera has no resolution of its own; taking its picture's long side as a letter page's 11 inches makes exported pages about the size of the paper.
#[must_use]
pub fn camera_dpi(page: &DynamicImage) -> u32 {
	(page.width().max(page.height()) / 11).max(1)
}

/// The app's own OCR engine, given the page shrunk to what the engine takes.
pub fn recognize_with_engine(page: &DynamicImage) -> Result<Reading, OcrError> {
	let max = ocr::max_image_dimension();
	let image: Cow<'_, DynamicImage> = if max > 0 && page.width().max(page.height()) > max {
		Cow::Owned(page.thumbnail(max, max))
	} else {
		Cow::Borrowed(page)
	};
	let rgba = image.to_rgba8();
	let (width, height) = rgba.dimensions();
	Ok((ocr::recognize_lines(rgba.as_raw(), width, height)?, width, height))
}

#[cfg(test)]
mod tests {
	use image::{GrayImage, Luma};
	use paperback_core::ocr::RecognizedWord;

	use super::*;

	/// A page whose top-left pixel is dark only when it's right way up; the stand-in engine reads a paragraph then, and scraps otherwise.
	fn page_turned(turn: Turn) -> DynamicImage {
		let mut image = GrayImage::from_pixel(40, 60, Luma([255]));
		image.put_pixel(0, 0, Luma([0]));
		let upright = DynamicImage::ImageLuma8(image);
		// Undo the turn that would put it right, so applying `turn` restores it.
		match turn {
			Turn::None => upright,
			Turn::Half => upright.rotate180(),
			Turn::Quarter => upright.rotate270(),
			Turn::ThreeQuarters => upright.rotate90(),
		}
	}

	fn words(text: &str, width: f32) -> Vec<RecognizedLine> {
		text.split(". ")
			.enumerate()
			.map(|(row, line)| RecognizedLine {
				text: line.to_string(),
				words: line
					.split(' ')
					.enumerate()
					.map(|(i, word)| RecognizedWord {
						text: word.to_string(),
						x: (i as f32).mul_add(3.0, 2.0),
						y: (row as f32).mul_add(4.0, 5.0),
						width: width.min(2.5),
						height: 2.0,
					})
					.collect(),
			})
			.collect()
	}

	const PARAGRAPH: &str = "The committee met on Tuesday to review the proposal. Members agreed that the plan should move forward after small changes. A final vote will be held next month once the budget is ready. Everyone thanked the staff for preparing the report so quickly";

	fn stand_in(calls: &mut usize) -> impl FnMut(&DynamicImage) -> Result<Reading, OcrError> + '_ {
		move |image| {
			*calls += 1;
			let readable = image.to_luma8().get_pixel(0, 0).0[0] == 0;
			let text = if readable { PARAGRAPH } else { "' . ~ l1 ," };
			Ok((words(text, 2.0), image.width(), image.height()))
		}
	}

	/// What Windows' OCR read from a page of a novel scanned upside down: word-shaped nonsense, much of which counts as plausible.
	const READ_UPSIDE_DOWN: &str = "dn SDM uns aaogaq ewo puo. u06aq JOM put op 04 paaa6D gue ur suoq uo 4uads. aq ptnoM Kauow noq4 PDOJ uoto s60qpuos o punq. pauom euos euop aq ptnoqs epuap asnoqtooq nouno. puo dö4saoop paddD1 MON paq oaa UöAöU poq. pws uöLB UöAö paqsom ö6püq ö d0ds suamsau vapto pool o aeqWöLJöJ plnoo KpoqoN. upanqo puwaq w SIOLJWD PöAOLJ poq pauuo 014M. puo aepun öJöM sppu uamot udv JO puo es öUOLJ";

	/// Like [`stand_in`], but with a full page of text, which read the wrong way up comes back as plenty of word-shaped nonsense, as Windows' OCR and Tesseract give: on the real page, 86 plausible words against 155 the right way up.
	fn nonsense_upside_down(calls: &mut usize) -> impl FnMut(&DynamicImage) -> Result<Reading, OcrError> + '_ {
		let page = [PARAGRAPH; 4].join(". ");
		move |image| {
			*calls += 1;
			let readable = image.to_luma8().get_pixel(0, 0).0[0] == 0;
			let text = if readable { page.as_str() } else { READ_UPSIDE_DOWN };
			Ok((words(text, 2.0), image.width(), image.height()))
		}
	}

	#[test]
	fn upside_down_nonsense_is_more_than_enough_to_skip_turning() {
		// Why an engine that can't read a page upside down has to try it anyway.
		assert!(!check::worth_turning(check::plausible_text(&words(READ_UPSIDE_DOWN, 2.0))));
	}

	#[test]
	fn a_page_read_upside_down_as_nonsense_is_turned() {
		let mut calls = 0;
		let read = read_with(&page_turned(Turn::Half), &mut nonsense_upside_down(&mut calls), true);
		assert_eq!(calls, 2);
		assert_eq!(read.turn, Some(Turn::Half));
		assert!(read.turned.is_some());
		assert!(read.lines[0].text.starts_with("The committee"));
	}

	#[test]
	fn an_upright_page_is_also_read_upside_down_and_kept_as_it_is() {
		let mut calls = 0;
		let read = read_with(&page_turned(Turn::None), &mut nonsense_upside_down(&mut calls), true);
		assert_eq!(calls, 2);
		assert_eq!(read.turn, None);
		assert!(read.turned.is_none());
		assert!(read.lines[0].text.starts_with("The committee"));
	}

	#[test]
	fn an_engine_that_turns_pages_itself_reads_an_upright_page_once() {
		let mut calls = 0;
		let read = read_with(&page_turned(Turn::None), &mut stand_in(&mut calls), false);
		assert_eq!(calls, 1);
		assert_eq!(read.turn, None);
		assert!(read.turned.is_none());
		assert!(read.amount.words > 30);
		assert!(!read.little_text);
	}

	#[test]
	fn an_upside_down_page_is_turned_and_read_the_right_way() {
		let mut calls = 0;
		let read = read(&page_turned(Turn::Half), &mut stand_in(&mut calls));
		assert_eq!(read.turn, Some(Turn::Half));
		assert_eq!(read.turned.as_ref().map(|page| (page.width(), page.height())), Some((40, 60)));
		assert!(read.amount.words > 30);
		// Upside down is tried first, and reads clearly, so sideways is never tried.
		assert_eq!(calls, 2);
	}

	#[test]
	fn an_upside_down_page_of_chinese_is_turned_too() {
		// The engine gives each character as its own word, as Windows OCR and Tesseract do.
		let mut engine = |image: &DynamicImage| {
			let text = if image.to_luma8().get_pixel(0, 0).0[0] == 0 {
				"委员会星期二开会审查了这项提案成员们同意在小的修改之后推进这个计划"
			} else {
				"' ~ 1l"
			};
			let spaced = text.chars().map(String::from).collect::<Vec<_>>().join(" ");
			Ok((vec![RecognizedLine { text: spaced, words: vec![] }], image.width(), image.height()))
		};
		let read = read(&page_turned(Turn::Half), &mut engine);
		assert_eq!(read.turn, Some(Turn::Half));
		assert!(read.amount.in_characters());
		assert!(read.amount.characters > 30);
		assert!(!read.little_text);
	}

	#[test]
	fn a_page_reading_as_well_two_ways_is_still_turned() {
		// Read badly as scanned, then the same middling text (well short of clearly read) upside down and sideways.
		let mut calls = 0;
		let mut engine = |image: &DynamicImage| {
			calls += 1;
			let text = if calls == 1 {
				"' . ~ l1 ,"
			} else {
				"Members agreed that the plan should move forward after small changes"
			};
			Ok((words(text, 2.0), image.width(), image.height()))
		};
		let read = read(&page_turned(Turn::None), &mut engine);
		assert_eq!(read.turn, Some(Turn::Half), "the first of the equal turns, as tried");
		assert!(read.turned.is_some());
	}

	#[test]
	fn a_sideways_page_is_turned_a_quarter() {
		let mut calls = 0;
		let read = read(&page_turned(Turn::Quarter), &mut stand_in(&mut calls));
		assert_eq!(read.turn, Some(Turn::Quarter));
		assert_eq!(read.turned.unwrap().height(), 60);
	}

	#[test]
	fn a_page_that_reads_badly_every_way_keeps_its_orientation_and_says_little_text() {
		let mut calls = 0;
		let mut engine = |image: &DynamicImage| {
			calls += 1;
			Ok((words("Figure 3", 2.0), image.width(), image.height()))
		};
		let read = read(&page_turned(Turn::None), &mut engine);
		assert_eq!(calls, 4);
		assert_eq!(read.turn, None);
		assert!(read.little_text);
	}

	#[test]
	fn text_against_the_edge_is_flagged() {
		let mut engine = |image: &DynamicImage| {
			let mut lines = words(PARAGRAPH, 2.0);
			lines[0].words[0].x = 0.0;
			Ok((lines, image.width(), image.height()))
		};
		assert!(read(&page_turned(Turn::None), &mut engine).cut_off);
	}

	#[test]
	fn an_engine_failure_is_kept_rather_than_read_as_no_text() {
		let mut engine = |_: &DynamicImage| Err(OcrError::Unavailable);
		let read = read(&page_turned(Turn::None), &mut engine);
		assert!(matches!(read.error, Some(OcrError::Unavailable)));
		assert_eq!(read.amount.units(), 0);
	}

	#[test]
	fn a_side_with_only_scraps_or_a_page_number_has_no_text() {
		let page = page_turned(Turn::None);
		let mut scraps = |image: &DynamicImage| Ok((words("' 12 ~ l1", 2.0), image.width(), image.height()));
		assert!(!side_has_text(&read(&page, &mut scraps), &page));
		let mut calls = 0;
		assert!(side_has_text(&read(&page, &mut stand_in(&mut calls)), &page));
	}

	#[test]
	fn a_face_down_back_side_reads_once_turned_over() {
		let page = page_turned(Turn::Half);
		let mut calls = 0;
		let read = read(&page, &mut stand_in(&mut calls));
		assert!(side_has_text(&read, &page));
		assert_eq!(read.turn, Some(Turn::Half));
	}

	/// Ink that reads only when mirrored: the other side's print, seen through the paper. The marker is two pixels at the top right, which only a mirror (not a turn) brings to the top left in the same order.
	fn mirrored_print(marked: bool) -> DynamicImage {
		let mut image = GrayImage::from_pixel(850, 1100, Luma([240]));
		for y in (100..1000).step_by(30) {
			for x in 100..750 {
				for dy in 0..10 {
					image.put_pixel(x, y + dy, Luma([20]));
				}
			}
		}
		if marked {
			image.put_pixel(849, 0, Luma([0]));
			image.put_pixel(848, 0, Luma([100]));
		}
		DynamicImage::ImageLuma8(image)
	}

	/// Reads a paragraph only when the two-pixel marker is at the top left.
	#[expect(clippy::unnecessary_wraps, reason = "stands in for the OCR engine, which can fail")]
	fn mirror_aware(image: &DynamicImage) -> Result<Reading, OcrError> {
		let gray = image.to_luma8();
		let readable = gray.get_pixel(0, 0).0[0] == 0 && gray.get_pixel(1, 0).0[0] == 100;
		let text = if readable { PARAGRAPH } else { "' . ~ l1 ," };
		Ok((words(text, 2.0), image.width(), image.height()))
	}

	#[test]
	fn show_through_is_a_blank_side_but_a_page_ocr_cannot_read_is_not() {
		let mut engine = mirror_aware;
		let page = mirrored_print(true);
		let read = read(&page, &mut engine);
		assert_eq!(read.turn, None, "no turn reads it");
		assert!(!side_has_text(&read, &page));
		assert!(is_blank_side(&read, &page, &mut engine), "mirrored, it reads: show-through");
		// The same ink that reads as nothing any way: a photo, handwriting or another script, kept.
		let photo = mirrored_print(false);
		let read = super::read(&photo, &mut engine);
		assert!(!is_blank_side(&read, &photo, &mut engine));
		let blank = DynamicImage::ImageLuma8(GrayImage::from_pixel(850, 1100, Luma([240])));
		assert!(is_blank_side(&ReadPage::default(), &blank, &mut engine));
	}

	#[test]
	fn without_an_ocr_engine_a_side_is_judged_by_its_ink() {
		let mut engine = |_: &DynamicImage| Err(OcrError::Unavailable);
		let blank = DynamicImage::ImageLuma8(GrayImage::from_pixel(850, 1100, Luma([240])));
		assert!(!side_has_text(&read(&blank, &mut engine), &blank));
	}

	#[test]
	fn blank_paper_is_blank_and_a_printed_page_is_not() {
		assert!(is_blank(&DynamicImage::ImageLuma8(GrayImage::from_pixel(850, 1100, Luma([240])))));
		let mut printed = GrayImage::from_pixel(850, 1100, Luma([240]));
		for y in (100..1000).step_by(30) {
			for x in 100..750 {
				for dy in 0..10 {
					printed.put_pixel(x, y + dy, Luma([20]));
				}
			}
		}
		assert!(!is_blank(&DynamicImage::ImageLuma8(printed)));
	}

	#[test]
	fn a_dim_camera_page_is_stretched_to_black_and_white() {
		let mut dim = GrayImage::from_pixel(100, 100, Luma([150]));
		for x in 10..90 {
			dim.put_pixel(x, 50, Luma([60]));
		}
		let DynamicImage::ImageLuma8(bright) = brighten(&DynamicImage::ImageLuma8(dim)) else { panic!("not gray") };
		assert_eq!((bright.get_pixel(0, 0).0[0], bright.get_pixel(50, 50).0[0]), (255, 0));
		let flat = DynamicImage::ImageLuma8(GrayImage::from_pixel(10, 10, Luma([30])));
		assert_eq!(brighten(&flat), flat, "a dark picture with no page in it is left alone");
	}

	#[test]
	fn a_small_picture_is_doubled_for_ocr_and_a_large_one_is_not() {
		let small = DynamicImage::ImageLuma8(GrayImage::new(960, 1280));
		assert_eq!((enlarged(&small).width(), enlarged(&small).height()), (1920, 2560));
		let large = DynamicImage::ImageLuma8(GrayImage::new(2550, 3300));
		assert!(matches!(enlarged(&large), Cow::Borrowed(_)));
		assert_eq!(camera_dpi(&small), 116);
	}
}
