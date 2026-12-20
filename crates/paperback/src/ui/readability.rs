#[cfg(target_os = "windows")]
use std::ptr::addr_of_mut;
use std::sync::atomic::{AtomicI32, Ordering};

use paperback_core::config::{ConfigManager, ReadabilityFont};
use wxdragon::{prelude::*, widgets::textctrl::TextAttr};

#[cfg(target_os = "linux")]
use super::readability_linux as linux;
#[cfg(target_os = "macos")]
use super::readability_macos as macos;
#[cfg(target_os = "windows")]
use crate::rtf::{RtfAlignment, RtfLook};

pub struct ReadabilityStyle {
	pub rf: ReadabilityFont,
	pub line_spacing: i32,
	pub bg_color: i32,
	pub text_alignment: i32,
	pub letter_spacing: i32,
	pub paragraph_spacing: i32,
}

/// The spacing and alignment settings, which each part of a large book loaded later needs as well.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ParagraphLook {
	pub line_spacing: i32,
	pub paragraph_spacing: i32,
	pub letter_spacing: i32,
	pub alignment: i32,
}

impl ParagraphLook {
	pub const fn of(style: &ReadabilityStyle) -> Self {
		Self {
			line_spacing: style.line_spacing,
			paragraph_spacing: style.paragraph_spacing,
			letter_spacing: style.letter_spacing,
			alignment: style.text_alignment,
		}
	}

	/// The same settings [`apply_readability_format_to_ctrl`] makes, for text loaded as RTF.
	#[cfg(target_os = "windows")]
	pub fn rtf(self) -> RtfLook {
		RtfLook {
			left_indent: twips(MARGIN_TENTHS_MM),
			space_after: twips(paragraph_spacing_tenths_mm(self.paragraph_spacing)),
			letter_spacing: i32::from(letter_spacing_twips(self.letter_spacing)),
			line_spacing: match self.line_spacing {
				1 => 360,
				2 => 480,
				_ => 0,
			},
			alignment: match self.alignment {
				0 => None,
				1 => Some(RtfAlignment::Centre),
				2 => Some(RtfAlignment::Right),
				3 => Some(RtfAlignment::Justified),
				_ => Some(RtfAlignment::Left),
			},
		}
	}
}

/// From tenths of a millimetre, rounded down as wxWidgets does.
#[cfg(target_os = "windows")]
const fn twips(tenths_mm: i32) -> i32 {
	tenths_mm * 1440 / 254
}

#[cfg(target_os = "windows")]
const fn letter_spacing_twips(setting: i32) -> i16 {
	match setting {
		1 => 20,
		2 => 40,
		_ => 0,
	}
}

/// For text just loaded into a control that already has the look, such as the next part of a large book. `SetStyle` keeps the caret and
/// selection where they were, where setting the whole control's format would move them. Windows loads text as RTF, which carries the look.
#[cfg(not(target_os = "windows"))]
pub fn apply_paragraph_look_to_range(text_ctrl: TextCtrl, look: ParagraphLook, start: i64, end: i64) {
	if end <= start {
		return;
	}
	let mut attr = TextAttr::new();
	if look.line_spacing > 0 {
		attr.set_line_spacing(match look.line_spacing {
			1 => 15,
			2 => 20,
			_ => 10,
		});
	}
	attr.set_paragraph_spacing_after(paragraph_spacing_tenths_mm(look.paragraph_spacing));
	if look.alignment > 0 {
		attr.set_alignment(match look.alignment {
			1 => 2,
			2 => 3,
			3 => 4,
			_ => 1,
		});
	}
	text_ctrl.set_style(start, end, &attr);
	#[cfg(target_os = "macos")]
	macos::apply_spacing(
		text_ctrl,
		&macos::Spacing {
			line: Some(look.line_spacing),
			paragraph: Some(look.paragraph_spacing),
			letter: Some(look.letter_spacing),
		},
	);
}

pub fn readability_style(cfg: &ConfigManager) -> ReadabilityStyle {
	ReadabilityStyle {
		rf: cfg.get_readability_font(),
		line_spacing: cfg.get_line_spacing(),
		bg_color: cfg.get_bg_color(),
		text_alignment: cfg.get_text_alignment(),
		letter_spacing: cfg.get_letter_spacing(),
		paragraph_spacing: cfg.get_paragraph_spacing(),
	}
}

pub fn apply_line_spacing_to_ctrl(text_ctrl: TextCtrl, line_spacing: i32) {
	let mut attr = TextAttr::new();
	attr.set_line_spacing(match line_spacing {
		1 => 15,
		2 => 20,
		_ => 10,
	});
	text_ctrl.set_style(0, text_ctrl.get_last_position(), &attr);
	#[cfg(target_os = "macos")]
	macos::apply_spacing(text_ctrl, &macos::Spacing { line: Some(line_spacing), ..Default::default() });
	#[cfg(target_os = "linux")]
	linux::apply_spacing(
		text_ctrl,
		linux::Spacing { line: Some(line_spacing_pixels(text_ctrl, line_spacing)), paragraph: None },
	);
}

/// The system's own text is sized for menus and labels, too small to read a book in, so the default reading font is the system font a
/// little larger.
#[cfg(target_os = "windows")]
const DEFAULT_READING_POINT_SIZE: i32 = 12;
#[cfg(target_os = "macos")]
const DEFAULT_READING_POINT_SIZE: i32 = 15;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const DEFAULT_READING_POINT_SIZE: i32 = 12;

fn default_reading_font() -> Option<Font> {
	let mut font = SystemSettings::get_font(SystemFont::DefaultGuiFont)?;
	font.set_point_size(DEFAULT_READING_POINT_SIZE.max(font.get_point_size()));
	Some(font)
}

pub fn build_font_from_readability(rf: &ReadabilityFont) -> Option<Font> {
	if rf.is_default() {
		return default_reading_font();
	}
	let point_size = if rf.point_size > 0 { rf.point_size } else { 10 };
	let mut font = Font::new_with_details(
		point_size,
		FontFamily::Default.as_i32(),
		rf.style,
		rf.weight,
		rf.underlined,
		&rf.face_name,
	)?;
	if rf.strikethrough {
		font.set_strikethrough(true);
	}
	if rf.encoding != 0 {
		font.set_encoding(rf.encoding);
	}
	Some(font)
}

/// The default colour is stored as a negative number.
pub fn stored_colour(color: i32) -> Option<Colour> {
	let [_, r, g, b] = color.to_be_bytes();
	(color >= 0).then(|| Colour::rgb(r, g, b))
}

/// The background setting for a page the colour of paper, as the iOS and Android apps offer: warm off-white under dark text, and a warm near-black under light text, as a dark system draws it.
pub const PAPER: i32 = -2;
const PAPER_LIGHT: (u8, u8, u8) = (0xFB, 0xF8, 0xF3);
const PAPER_DARK: (u8, u8, u8) = (0x17, 0x15, 0x13);

/// The colour a page of this background setting is drawn under text of `text`'s colour, or `None` for the system's. Paper goes by the text rather than by whether the system is dark, so the text always reads on it, whether or not the control follows the system.
fn page_colour(color: i32, text: Colour) -> Option<Colour> {
	if color == PAPER {
		let light_text = u32::from(text.r) * 299 + u32::from(text.g) * 587 + u32::from(text.b) * 114 >= 128_000;
		let (r, g, b) = if light_text { PAPER_DARK } else { PAPER_LIGHT };
		return Some(Colour::rgb(r, g, b));
	}
	stored_colour(color)
}

pub fn apply_foreground_color_to_ctrl(text_ctrl: TextCtrl, color: i32) {
	if let Some(colour) = stored_colour(color) {
		text_ctrl.set_foreground_color(colour);
	}
}

pub fn apply_bg_color_to_ctrl(text_ctrl: TextCtrl, color: i32) {
	if let Some(colour) = page_colour(color, text_ctrl.get_foreground_color()) {
		text_ctrl.set_background_color(colour);
	}
}

pub fn apply_text_alignment_to_ctrl(text_ctrl: TextCtrl, alignment: i32) {
	let mut attr = TextAttr::new();
	attr.set_alignment(match alignment {
		1 => 2,
		2 => 3,
		3 => 4,
		_ => 1,
	});
	text_ctrl.set_style(0, text_ctrl.get_last_position(), &attr);
}

#[cfg(target_os = "windows")]
#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_possible_wrap,
	reason = "Win32 struct sizes and caret offsets fit the message parameters"
)]
pub fn apply_letter_spacing_to_ctrl(text_ctrl: TextCtrl, spacing: i32) {
	use windows::Win32::{
		Foundation::{HWND, LPARAM, WPARAM},
		UI::{
			Controls::RichEdit::{CFM_SPACING, CHARFORMAT2W},
			WindowsAndMessaging::SendMessageW,
		},
	};
	const EM_GETSEL: u32 = 176;
	const EM_SETSEL: u32 = 177;
	const EM_SETCHARFORMAT: u32 = 1092;
	const SCF_ALL: u32 = 4;
	let hwnd_ptr = text_ctrl.get_handle();
	if hwnd_ptr.is_null() {
		return;
	}
	let hwnd = HWND(hwnd_ptr);
	unsafe {
		let mut caret: u32 = 0;
		SendMessageW(hwnd, EM_GETSEL, Some(WPARAM(addr_of_mut!(caret) as usize)), None);
		SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1_isize)));
		let mut cf = CHARFORMAT2W::default();
		cf.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
		cf.Base.dwMask = CFM_SPACING;
		cf.sSpacing = letter_spacing_twips(spacing);
		SendMessageW(hwnd, EM_SETCHARFORMAT, Some(WPARAM(SCF_ALL as usize)), Some(LPARAM(&raw const cf as isize)));
		SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(caret as usize)), Some(LPARAM(caret as isize)));
	}
}

#[cfg(target_os = "macos")]
pub fn apply_letter_spacing_to_ctrl(text_ctrl: TextCtrl, spacing: i32) {
	macos::apply_spacing(text_ctrl, &macos::Spacing { letter: Some(spacing), ..Default::default() });
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn apply_letter_spacing_to_ctrl(_text_ctrl: TextCtrl, _spacing: i32) {}

/// The space after each paragraph, in the tenths of a millimetre wxWidgets takes. Even Normal leaves a small gap, about a third of a
/// line, so paragraphs don't run together into one block.
pub const fn paragraph_spacing_tenths_mm(setting: i32) -> i32 {
	match setting {
		1 => 50,
		2 => 90,
		_ => 25,
	}
}

/// Space between the text and the edges of the window, in device-independent pixels.
pub const MARGIN_DIP: i32 = 24;

/// About how many characters a line may hold, or 0 for lines as wide as the window. Lines are only that short with word wrap on, so this is 0 without it.
static LINE_LENGTH: AtomicI32 = AtomicI32::new(0);

/// The longest line the Appearance settings allow, and the shortest.
pub const LINE_LENGTH_RANGE: (i32, i32) = (20, 200);

pub fn set_line_length(characters: i32, word_wrap: bool) {
	LINE_LENGTH.store(if word_wrap { characters.max(0) } else { 0 }, Ordering::Relaxed);
}

/// Whether lines are kept shorter than the window, so the margins follow its width.
pub fn line_length_set() -> bool {
	LINE_LENGTH.load(Ordering::Relaxed) > 0
}

/// Ordinary English text, letters and spaces in about the proportions a book has them.
const SAMPLE_LINE: &str = "The quick brown fox jumps over the lazy dog, and then it went on its way home again.";

/// The space on each side of the text, in pixels: the margin, or with a line length set, as much more as leaves a column that many average characters wide in the middle of the window (#1478).
fn side_margin(text_ctrl: TextCtrl) -> i32 {
	let margin = text_ctrl.from_dip(Size::new(MARGIN_DIP, MARGIN_DIP)).width;
	let characters = LINE_LENGTH.load(Ordering::Relaxed);
	if characters <= 0 {
		return margin;
	}
	// The system's average character width is closer to a capital's, and made lines nearly half as long again as asked; a sentence of ordinary text measures what a reader counts.
	let sample = text_ctrl.get_text_extent(SAMPLE_LINE).width.max(1);
	let column = i64::from(characters) * i64::from(sample) / i64::try_from(SAMPLE_LINE.chars().count()).unwrap_or(1);
	let width = i64::from(text_ctrl.get_client_size().width);
	margin.max(i32::try_from((width - column) / 2).unwrap_or(0))
}

/// Keeps the text off the window's edges, and with a line length set, in a column in the middle. A new font can reset the margins on Windows, so this goes on after every change of font, and on every resize while a line length is set.
pub fn apply_margins(text_ctrl: TextCtrl) {
	let side = side_margin(text_ctrl);
	#[cfg(target_os = "windows")]
	{
		use windows::Win32::{
			Foundation::{HWND, LPARAM, WPARAM},
			UI::WindowsAndMessaging::SendMessageW,
		};
		const EM_SETMARGINS: u32 = 0xD3;
		const EM_GETMARGINS: u32 = 0xD4;
		const EC_LEFTMARGIN: usize = 1;
		const EC_RIGHTMARGIN: usize = 2;
		let hwnd_ptr = text_ctrl.get_handle();
		if hwnd_ptr.is_null() {
			return;
		}
		let margin = text_ctrl.from_dip(Size::new(MARGIN_DIP, MARGIN_DIP)).width;
		let right = side.clamp(0, 0x7FFF) as isize;
		// The margin itself on the left is a paragraph indent, set with the text, since `RichEdit` will draw no line into a control margin; only the space that centres the column is a control margin there.
		let left = (side - margin).clamp(0, 0x7FFF) as isize;
		let margins = (right << 16) | left;
		let hwnd = HWND(hwnd_ptr);
		// Setting them lays the whole text out again, even unchanged.
		if unsafe { SendMessageW(hwnd, EM_GETMARGINS, None, None) }.0 == margins {
			return;
		}
		unsafe {
			SendMessageW(hwnd, EM_SETMARGINS, Some(WPARAM(EC_LEFTMARGIN | EC_RIGHTMARGIN)), Some(LPARAM(margins)));
		}
	}
	#[cfg(target_os = "macos")]
	macos::apply_margins(text_ctrl, f64::from(side), f64::from(MARGIN_DIP) * 0.75);
	#[cfg(target_os = "linux")]
	linux::apply_margins(text_ctrl, side, MARGIN_DIP);
}

/// The space GTK adds between lines for a line spacing setting, as a share of the font's line height.
#[cfg(target_os = "linux")]
fn line_spacing_pixels(text_ctrl: TextCtrl, setting: i32) -> i32 {
	let height = text_ctrl.get_char_height();
	match setting {
		1 => height / 2,
		2 => height,
		_ => 0,
	}
}

/// [`paragraph_spacing_tenths_mm`] in pixels, at 96 to the inch.
#[cfg(target_os = "linux")]
const fn paragraph_spacing_pixels(setting: i32) -> i32 {
	paragraph_spacing_tenths_mm(setting) * 96 / 254
}

/// [`MARGIN_DIP`], at about 2.65 tenths of a millimetre to a device-independent pixel.
#[cfg(target_os = "windows")]
const MARGIN_TENTHS_MM: i32 = 64;

pub fn apply_paragraph_spacing_to_ctrl(text_ctrl: TextCtrl, spacing: i32) {
	let mut attr = TextAttr::new();
	attr.set_paragraph_spacing_after(paragraph_spacing_tenths_mm(spacing));
	text_ctrl.set_style(0, text_ctrl.get_last_position(), &attr);
	#[cfg(target_os = "macos")]
	macos::apply_spacing(text_ctrl, &macos::Spacing { paragraph: Some(spacing), ..Default::default() });
	#[cfg(target_os = "linux")]
	linux::apply_spacing(text_ctrl, linux::Spacing { line: None, paragraph: Some(paragraph_spacing_pixels(spacing)) });
}

#[cfg_attr(
	target_os = "windows",
	expect(
		clippy::cast_possible_truncation,
		clippy::cast_possible_wrap,
		reason = "Win32 struct sizes and caret offsets fit the message parameters"
	)
)]
pub fn apply_readability_format_to_ctrl(
	text_ctrl: TextCtrl,
	line_spacing: i32,
	para_spacing: i32,
	letter_spacing: i32,
	alignment: i32,
) {
	#[cfg(target_os = "macos")]
	macos::apply_spacing(
		text_ctrl,
		&macos::Spacing { line: Some(line_spacing), paragraph: Some(para_spacing), letter: Some(letter_spacing) },
	);
	#[cfg(target_os = "linux")]
	linux::apply_spacing(
		text_ctrl,
		linux::Spacing {
			line: Some(line_spacing_pixels(text_ctrl, line_spacing)),
			paragraph: Some(paragraph_spacing_pixels(para_spacing)),
		},
	);
	#[cfg(not(any(target_os = "windows", target_os = "macos")))]
	let _ = letter_spacing;
	#[cfg(target_os = "windows")]
	let windows_data = {
		use windows::Win32::{
			Foundation::{HWND, LPARAM, WPARAM},
			UI::WindowsAndMessaging::SendMessageW,
		};
		const EM_GETSEL: u32 = 176;
		const EM_SETSEL: u32 = 177;
		const WM_SETREDRAW: u32 = 11;
		let hwnd_ptr = text_ctrl.get_handle();
		if hwnd_ptr.is_null() {
			None
		} else {
			let hwnd = HWND(hwnd_ptr);
			let mut caret: u32 = 0;
			unsafe {
				SendMessageW(hwnd, EM_GETSEL, Some(WPARAM(addr_of_mut!(caret) as usize)), None);
				SendMessageW(hwnd, WM_SETREDRAW, Some(WPARAM(0)), None);
				SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1_isize)));
			}
			Some((hwnd, caret))
		}
	};
	let mut attr = TextAttr::new();
	if line_spacing > 0 {
		attr.set_line_spacing(match line_spacing {
			1 => 15,
			2 => 20,
			_ => 10,
		});
	}
	attr.set_paragraph_spacing_after(paragraph_spacing_tenths_mm(para_spacing));
	// Windows takes its left margin as an indent too, so that a paragraph opening with hidden text can draw its first line back
	// over the width that text still takes.
	#[cfg(target_os = "windows")]
	attr.set_left_indent(MARGIN_TENTHS_MM, 0);
	if alignment > 0 {
		attr.set_alignment(match alignment {
			1 => 2,
			2 => 3,
			3 => 4,
			_ => 1,
		});
	}
	text_ctrl.set_style(0, text_ctrl.get_last_position(), &attr);
	#[cfg(target_os = "windows")]
	if let Some((hwnd, caret)) = windows_data {
		unsafe {
			use windows::Win32::{
				Foundation::{LPARAM, RECT, WPARAM},
				Graphics::Gdi::InvalidateRect,
				UI::{
					Controls::RichEdit::{CFM_SPACING, CHARFORMAT2W},
					WindowsAndMessaging::SendMessageW,
				},
			};
			const EM_SETSEL: u32 = 177;
			const EM_SETCHARFORMAT: u32 = 1092;
			const SCF_ALL: u32 = 4;
			const WM_SETREDRAW: u32 = 11;
			if letter_spacing != 0 {
				let mut cf = CHARFORMAT2W::default();
				cf.Base.cbSize = size_of::<CHARFORMAT2W>() as u32;
				cf.Base.dwMask = CFM_SPACING;
				cf.sSpacing = letter_spacing_twips(letter_spacing);
				SendMessageW(
					hwnd,
					EM_SETCHARFORMAT,
					Some(WPARAM(SCF_ALL as usize)),
					Some(LPARAM(&raw const cf as isize)),
				);
			}
			SendMessageW(hwnd, EM_SETSEL, Some(WPARAM(caret as usize)), Some(LPARAM(caret as isize)));
			SendMessageW(hwnd, WM_SETREDRAW, Some(WPARAM(1)), None);
			let _ = InvalidateRect(Some(hwnd), None::<*const RECT>, true);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn paper_is_light_under_dark_text_and_dark_under_light_text() {
		let colour = |color, text| page_colour(color, text).map(|c: Colour| (c.r, c.g, c.b));
		assert_eq!(colour(PAPER, Colour::rgb(0, 0, 0)), Some(PAPER_LIGHT));
		assert_eq!(colour(PAPER, Colour::rgb(0xF0, 0xF0, 0xF0)), Some(PAPER_DARK));
		assert_eq!(colour(-1, Colour::rgb(0, 0, 0)), None);
		assert_eq!(colour(0x20_30_40, Colour::rgb(0, 0, 0)), Some((0x20, 0x30, 0x40)));
	}
}
