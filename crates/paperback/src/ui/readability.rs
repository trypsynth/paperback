#[cfg(target_os = "windows")]
use std::ptr::addr_of_mut;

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

pub fn apply_foreground_color_to_ctrl(text_ctrl: TextCtrl, color: i32) {
	if let Some(colour) = stored_colour(color) {
		text_ctrl.set_foreground_color(colour);
	}
}

pub fn apply_bg_color_to_ctrl(text_ctrl: TextCtrl, color: i32) {
	if let Some(colour) = stored_colour(color) {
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
const MARGIN_DIP: i32 = 16;

/// Keeps the text off the window's edges. A new font can reset the margins on Windows, so this goes on after every change of font.
pub fn apply_margins(text_ctrl: TextCtrl) {
	#[cfg(target_os = "windows")]
	{
		use windows::Win32::{
			Foundation::{HWND, LPARAM, WPARAM},
			UI::WindowsAndMessaging::SendMessageW,
		};
		const EM_SETMARGINS: u32 = 0xD3;
		const EC_LEFTMARGIN: usize = 1;
		const EC_RIGHTMARGIN: usize = 2;
		let hwnd_ptr = text_ctrl.get_handle();
		if hwnd_ptr.is_null() {
			return;
		}
		let pixels = text_ctrl.from_dip(Size::new(MARGIN_DIP, MARGIN_DIP)).width.clamp(0, 0x7FFF) as isize;
		// The left margin is a paragraph indent, set with the text, since `RichEdit` will draw no line into a control margin.
		unsafe {
			SendMessageW(
				HWND(hwnd_ptr),
				EM_SETMARGINS,
				Some(WPARAM(EC_LEFTMARGIN | EC_RIGHTMARGIN)),
				Some(LPARAM(pixels << 16)),
			);
		}
	}
	#[cfg(target_os = "macos")]
	macos::apply_margins(text_ctrl, f64::from(MARGIN_DIP));
	#[cfg(target_os = "linux")]
	linux::apply_margins(text_ctrl, MARGIN_DIP);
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
const MARGIN_TENTHS_MM: i32 = 42;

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
