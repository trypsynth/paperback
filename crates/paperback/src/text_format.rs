use paperback_core::{
	document::DocPos,
	session::{LineMarker, ParagraphFormat},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FormatSegment {
	pub start: DocPos,
	pub end: DocPos,
	pub bold: bool,
	pub italic: bool,
	pub underline: bool,
	/// The level of the heading this text is in, which is drawn larger and in bold.
	pub heading: Option<u8>,
}

impl FormatSegment {
	const fn is_plain(&self) -> bool {
		!(self.bold || self.italic || self.underline) && self.heading.is_none()
	}
}

/// How much larger than the text around it a heading of this level is drawn.
#[must_use]
pub fn heading_scale(level: u8) -> f64 {
	match level {
		1 => 1.6,
		2 => 1.4,
		3 => 1.25,
		_ => 1.1,
	}
}

/// A heading's point size, for text of `base` points around it.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "point sizes are small")]
pub fn heading_point_size(base: i32, level: u8) -> i32 {
	(f64::from(base) * heading_scale(level)).round() as i32
}

#[cfg(any(target_os = "windows", target_os = "macos", test))]
/// How much space a heading of this level holds above itself, as a share of the text's point size: a chapter title stands well clear of the text before it, and a minor heading less so.
#[must_use]
pub const fn heading_space(level: u8) -> f64 {
	match level {
		1 => 1.5,
		2 => 1.25,
		3 => 1.0,
		_ => 0.75,
	}
}

/// wxMSW's `wxTextCtrl::SetStyle` rewrites the whole font for a range (unset fields become Arial 10pt), so overlapping markers applied one at a time reset the face and clobber each other.
/// A sweep over +1/-1 events, because rescanning every marker at every boundary took seconds on books with tens of thousands of spans.
/// Headings come from `paragraphs`, so a heading's text is drawn larger whatever styling runs through it.
pub fn merge_formatting_markers(markers: &[LineMarker], paragraphs: &[ParagraphFormat]) -> Vec<FormatSegment> {
	use paperback_core::document::MarkerType;
	#[derive(Clone, Copy)]
	struct Event {
		position: DocPos,
		delta: i32,
		style_idx: usize,
	}
	let mut events: Vec<Event> = Vec::new();
	for m in markers {
		if m.length.is_zero() {
			continue;
		}
		let style_idx = match m.mtype {
			MarkerType::Bold => 0,
			MarkerType::Italic => 1,
			MarkerType::Underline => 2,
			_ => continue,
		};
		events.push(Event { position: m.position, delta: 1, style_idx });
		events.push(Event { position: m.position + m.length, delta: -1, style_idx });
	}
	// Slots 3 to 8 hold heading levels 1 to 6.
	for paragraph in paragraphs {
		let Some(level) = paragraph.heading_level.filter(|level| (1..=6).contains(level)) else { continue };
		let style_idx = 2 + usize::from(level);
		events.push(Event { position: paragraph.start, delta: 1, style_idx });
		events.push(Event { position: paragraph.end, delta: -1, style_idx });
	}
	events.sort_unstable_by_key(|e| e.position);
	let mut active = [0i32; 9];
	let mut segments: Vec<FormatSegment> = Vec::new();
	let mut open: Option<FormatSegment> = None;
	let mut idx = 0;
	while idx < events.len() {
		let position = events[idx].position;
		while idx < events.len() && events[idx].position == position {
			active[events[idx].style_idx] += events[idx].delta;
			idx += 1;
		}
		let (bold, italic, underline) = (active[0] > 0, active[1] > 0, active[2] > 0);
		// Headings don't nest, but if two ever overlapped the higher level wins.
		let heading = (1..=6u8).find(|&level| active[2 + usize::from(level)] > 0);
		let style = FormatSegment { start: position, end: position, bold, italic, underline, heading };
		let same_style = open.is_some_and(|seg| {
			seg.bold == bold && seg.italic == italic && seg.underline == underline && seg.heading == heading
		});
		if same_style {
			open.as_mut().expect("same_style implies open is Some").end = position;
		} else {
			if let Some(mut seg) = open.take() {
				seg.end = position;
				if !seg.is_plain() {
					segments.push(seg);
				}
			}
			if !style.is_plain() {
				open = Some(style);
			}
		}
	}
	if let Some(seg) = open
		&& !seg.is_plain()
	{
		segments.push(seg);
	}
	segments
}

#[cfg(test)]
mod tests {
	use paperback_core::{
		document::{DocLen, DocPos, MarkerType},
		session::{LineMarker, ParagraphFormat},
	};

	use super::{FormatSegment, heading_point_size, merge_formatting_markers};

	fn marker(mtype: MarkerType, position: usize, length: usize) -> LineMarker {
		LineMarker {
			mtype,
			position: DocPos::from_raw(position),
			text: String::new(),
			reference: String::new(),
			level: 0,
			length: DocLen::from_raw(length),
		}
	}

	#[test]
	fn no_markers_yields_no_segments() {
		assert_eq!(merge_formatting_markers(&[], &[]), Vec::new());
	}

	#[test]
	fn zero_length_markers_are_ignored() {
		let markers = [marker(MarkerType::Bold, 5, 0)];
		assert_eq!(merge_formatting_markers(&markers, &[]), Vec::new());
	}

	#[test]
	fn non_format_markers_are_ignored() {
		let markers = [marker(MarkerType::Heading1, 0, 10), marker(MarkerType::Link, 2, 3)];
		assert_eq!(merge_formatting_markers(&markers, &[]), Vec::new());
	}

	#[test]
	fn single_bold_marker_produces_one_segment() {
		let markers = [marker(MarkerType::Bold, 0, 4)];
		assert_eq!(
			merge_formatting_markers(&markers, &[]),
			vec![FormatSegment {
				start: DocPos::from_raw(0),
				end: DocPos::from_raw(4),
				bold: true,
				italic: false,
				underline: false,
				heading: None
			}]
		);
	}

	#[test]
	fn overlapping_bold_and_italic_keep_both_on_the_intersection() {
		let markers = [marker(MarkerType::Bold, 0, 10), marker(MarkerType::Italic, 4, 3)];
		assert_eq!(
			merge_formatting_markers(&markers, &[]),
			vec![
				FormatSegment {
					start: DocPos::from_raw(0),
					end: DocPos::from_raw(4),
					bold: true,
					italic: false,
					underline: false,
					heading: None
				},
				FormatSegment {
					start: DocPos::from_raw(4),
					end: DocPos::from_raw(7),
					bold: true,
					italic: true,
					underline: false,
					heading: None
				},
				FormatSegment {
					start: DocPos::from_raw(7),
					end: DocPos::from_raw(10),
					bold: true,
					italic: false,
					underline: false,
					heading: None
				},
			]
		);
	}

	#[test]
	fn adjacent_identical_segments_are_coalesced() {
		let markers = [marker(MarkerType::Bold, 0, 4), marker(MarkerType::Bold, 4, 4)];
		assert_eq!(
			merge_formatting_markers(&markers, &[]),
			vec![FormatSegment {
				start: DocPos::from_raw(0),
				end: DocPos::from_raw(8),
				bold: true,
				italic: false,
				underline: false,
				heading: None
			}]
		);
	}

	#[test]
	fn all_three_styles_can_stack() {
		let markers =
			[marker(MarkerType::Bold, 0, 6), marker(MarkerType::Italic, 0, 6), marker(MarkerType::Underline, 0, 6)];
		assert_eq!(
			merge_formatting_markers(&markers, &[]),
			vec![FormatSegment {
				start: DocPos::from_raw(0),
				end: DocPos::from_raw(6),
				bold: true,
				italic: true,
				underline: true,
				heading: None
			}]
		);
	}

	fn heading(start: usize, end: usize, level: u8) -> ParagraphFormat {
		ParagraphFormat {
			start: DocPos::from_raw(start),
			end: DocPos::from_raw(end),
			heading_level: Some(level),
			list_item: false,
		}
	}

	#[test]
	fn a_heading_is_one_segment_of_its_own() {
		assert_eq!(
			merge_formatting_markers(&[], &[heading(5, 15, 2)]),
			vec![FormatSegment {
				start: DocPos::from_raw(5),
				end: DocPos::from_raw(15),
				bold: false,
				italic: false,
				underline: false,
				heading: Some(2)
			}]
		);
	}

	#[test]
	fn italics_in_a_heading_keep_the_heading() {
		let markers = [marker(MarkerType::Italic, 8, 3)];
		let segments = merge_formatting_markers(&markers, &[heading(5, 15, 1)]);
		let spans: Vec<_> = segments.iter().map(|s| (s.start.get(), s.end.get(), s.italic, s.heading)).collect();
		assert_eq!(spans, vec![(5, 8, false, Some(1)), (8, 11, true, Some(1)), (11, 15, false, Some(1))]);
	}

	#[test]
	fn list_items_are_not_headings() {
		let item =
			ParagraphFormat { start: DocPos::ZERO, end: DocPos::from_raw(4), heading_level: None, list_item: true };
		assert_eq!(merge_formatting_markers(&[], &[item]), Vec::new());
	}

	#[test]
	fn a_first_level_heading_is_much_larger_than_a_sixth() {
		assert_eq!(heading_point_size(12, 1), 19);
		assert_eq!(heading_point_size(12, 6), 13);
	}
}
