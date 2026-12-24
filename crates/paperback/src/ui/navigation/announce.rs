use std::mem;

use live_region::Priority;
use patois::t;
use wxdragon::prelude::*;

use super::MarkerNavTarget;
use crate::ui::once;

pub(super) enum NavFoundFormat {
	TextOnly,
	TextWithLevel,
	PageFormat,
	LinkFormat,
	ImageFormat,
}

pub(super) struct NavAnnouncements {
	pub(super) not_supported: String,
	pub(super) not_found_next: String,
	pub(super) not_found_prev: String,
	pub(super) format: NavFoundFormat,
}

pub(super) fn nav_announcements(target: MarkerNavTarget, level_filter: i32) -> NavAnnouncements {
	match target {
		MarkerNavTarget::Section => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no sections to navigate
			not_supported: t("No sections."),
			// TRANSLATORS: Announced when there is no next section from the current position
			not_found_next: t("No next section."),
			// TRANSLATORS: Announced when there is no previous section from the current position
			not_found_prev: t("No previous section."),
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::Heading(level) => {
			if level_filter > 0 {
				// TRANSLATORS: Announced when the document has no headings at the given level; %d is the heading level number
				let no_headings = t("No headings at level %d.");
				// TRANSLATORS: Announced when there is no next heading at the given level; %d is the heading level number
				let no_next = t("No next heading at level %d.");
				// TRANSLATORS: Announced when there is no previous heading at the given level; %d is the heading level number
				let no_prev = t("No previous heading at level %d.");
				NavAnnouncements {
					not_supported: no_headings.replacen("%d", &level.to_string(), 1),
					not_found_next: no_next.replacen("%d", &level.to_string(), 1),
					not_found_prev: no_prev.replacen("%d", &level.to_string(), 1),
					format: NavFoundFormat::TextWithLevel,
				}
			} else {
				NavAnnouncements {
					// TRANSLATORS: Announced when the document has no headings at all (no level filter applied)
					not_supported: t("No headings."),
					// TRANSLATORS: Announced when there is no next heading (no level filter applied)
					not_found_next: t("No next heading."),
					// TRANSLATORS: Announced when there is no previous heading (no level filter applied)
					not_found_prev: t("No previous heading."),
					format: NavFoundFormat::TextWithLevel,
				}
			}
		}
		MarkerNavTarget::Page => NavAnnouncements {
			// TRANSLATORS: Announced when "Go to Page" is used on a document that has no page numbers
			not_supported: t("No pages."),
			// TRANSLATORS: Announced when there is no next page from the current position
			not_found_next: t("No next page."),
			// TRANSLATORS: Announced when there is no previous page from the current position
			not_found_prev: t("No previous page."),
			format: NavFoundFormat::PageFormat,
		},
		MarkerNavTarget::Link => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no links to navigate
			not_supported: t("No links."),
			// TRANSLATORS: Announced when there is no next link from the current position
			not_found_next: t("No next link."),
			// TRANSLATORS: Announced when there is no previous link from the current position
			not_found_prev: t("No previous link."),
			format: NavFoundFormat::LinkFormat,
		},
		MarkerNavTarget::List => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no lists to navigate
			not_supported: t("No lists."),
			// TRANSLATORS: Announced when there is no next list from the current position
			not_found_next: t("No next list."),
			// TRANSLATORS: Announced when there is no previous list from the current position
			not_found_prev: t("No previous list."),
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::ListItem => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no list items to navigate
			not_supported: t("No list items."),
			// TRANSLATORS: Announced when there is no next list item from the current position
			not_found_next: t("No next list item."),
			// TRANSLATORS: Announced when there is no previous list item from the current position
			not_found_prev: t("No previous list item."),
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::Table => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no tables to navigate
			not_supported: t("No tables."),
			// TRANSLATORS: Announced when there is no next table from the current position
			not_found_next: t("No next table."),
			// TRANSLATORS: Announced when there is no previous table from the current position
			not_found_prev: t("No previous table."),
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::Formula => NavAnnouncements {
			// TRANSLATORS: Announcement when formula navigation is unavailable because the document has no formulas
			not_supported: t("No formulas."),
			// TRANSLATORS: Announcement when there is no next formula to navigate to
			not_found_next: t("No next formula."),
			// TRANSLATORS: Announcement when there is no previous formula to navigate to
			not_found_prev: t("No previous formula."),
			// The marker text is the formula's AsciiMath rendering; announce it as-is.
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::Separator => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no separators to navigate
			not_supported: t("No separators."),
			// TRANSLATORS: Announced when there is no next separator from the current position
			not_found_next: t("No next separator."),
			// TRANSLATORS: Announced when there is no previous separator from the current position
			not_found_prev: t("No previous separator."),
			format: NavFoundFormat::TextOnly,
		},
		MarkerNavTarget::Image => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no images to navigate
			not_supported: t("No images."),
			// TRANSLATORS: Announced when there is no next image from the current position
			not_found_next: t("No next image."),
			// TRANSLATORS: Announced when there is no previous image from the current position
			not_found_prev: t("No previous image."),
			format: NavFoundFormat::ImageFormat,
		},
		MarkerNavTarget::Figure => NavAnnouncements {
			// TRANSLATORS: Announced when the document has no figures to navigate
			not_supported: t("No figures."),
			// TRANSLATORS: Announced when there is no next figure from the current position
			not_found_next: t("No next figure."),
			// TRANSLATORS: Announced when there is no previous figure from the current position
			not_found_prev: t("No previous figure."),
			format: NavFoundFormat::ImageFormat,
		},
	}
}

pub(super) fn format_nav_found_message(
	ann: &NavAnnouncements,
	context_text: &str,
	context_index: i32,
	wrapped: bool,
	next: bool,
) -> String {
	let wrap_prefix =
		// TRANSLATORS: Prefix announced when navigation wraps around past the end/start of the document; the trailing space is significant
		if wrapped { if next { t("Wrapping to start. ") } else { t("Wrapping to end. ") } } else { String::new() };
	match ann.format {
		NavFoundFormat::TextOnly => format!("{wrap_prefix}{context_text}"),
		NavFoundFormat::TextWithLevel => {
			// TRANSLATORS: Announcement when landing on a heading; %s is the heading text, %d is the heading level number
			let template = t("%s Heading level %d");
			let message = template.replacen("%s", context_text, 1).replacen("%d", &context_index.to_string(), 1);
			format!("{wrap_prefix}{message}")
		}
		NavFoundFormat::PageFormat => {
			let message = page_announcement(context_index + 1, context_text);
			format!("{wrap_prefix}{message}")
		}
		NavFoundFormat::LinkFormat => {
			// TRANSLATORS: Suffix appended after a link's text when announcing navigation to a link; the leading space is significant
			let message = format!("{context_text}{}", t(" link"));
			format!("{wrap_prefix}{message}")
		}
		NavFoundFormat::ImageFormat => {
			let message = context_text.to_string();
			format!("{wrap_prefix}{message}")
		}
	}
}

/// Shared by page navigation and the Go to page dialog so both read the same.
pub fn page_announcement(page: i32, content: &str) -> String {
	let page_text = page.to_string();
	if content.is_empty() {
		// TRANSLATORS: Announcement when landing on a page with no extractable text; %d is the page number
		t("Page %d").replacen("%d", &page_text, 1)
	} else {
		// TRANSLATORS: Announcement when landing on a page; %d is the page number, %s is the page text
		t("Page %d: %s").replacen("%d", &page_text, 1).replacen("%s", content, 1)
	}
}

const MAX_ANNOUNCEMENT_CHARS: usize = 512;

/// Must land just after NVDA starts the focus-return chain, or the chain reads over it; found by binary search on Find (60ms left a sliver of the chain, 10ms sometimes let all of it through).
const FOCUS_CHAIN_INTERRUPT_DELAY_MS: i32 = 30;

/// A closing menu's focus chain (title, tab strip, book) starts later than a dialog's; at 30ms the message was cut off part-way.
const MENU_FOCUS_CHAIN_INTERRUPT_DELAY_MS: i32 = 100;

/// Delayed because the focus chain after a closing menu or dialog reads over an immediate message (Play from the menu read the title instead of "no audio").
pub fn announce(live_region_label: StaticText, message: impl AsRef<str>) {
	announce_after(live_region_label, message, FOCUS_CHAIN_INTERRUPT_DELAY_MS);
}

/// A shortcut never moves focus off the book, so only a menu click needs the wait; both raise the same event, hence `from_keyboard`.
pub fn announce_for_command(live_region_label: StaticText, from_keyboard: bool, message: impl AsRef<str>) {
	if from_keyboard {
		live_region::announce(live_region_label, message.as_ref());
	} else {
		announce_after(live_region_label, message, MENU_FOCUS_CHAIN_INTERRUPT_DELAY_MS);
	}
}

pub fn announce_text_for_command(live_region_label: StaticText, from_keyboard: bool, text: &str) {
	let chunks = announcement_chunks(text);
	let speak = move || {
		for (index, chunk) in chunks.iter().enumerate() {
			let priority = if index == 0 { Priority::High } else { Priority::Low };
			live_region::announce_with_priority(live_region_label, chunk, priority);
		}
	};
	if from_keyboard {
		speak();
	} else {
		once::after(&live_region_label, MENU_FOCUS_CHAIN_INTERRUPT_DELAY_MS, speak);
	}
}

fn announcement_chunks(text: &str) -> Vec<String> {
	let mut chunks = Vec::new();
	let mut current = String::new();
	let mut current_len = 0;
	let mut sentence_end = None;
	for word in text.split_whitespace() {
		let chars: Vec<char> = word.chars().collect();
		for piece in chars.chunks(MAX_ANNOUNCEMENT_CHARS) {
			while current_len > 0 && current_len + 1 + piece.len() > MAX_ANNOUNCEMENT_CHARS {
				let rest = sentence_end.take().map_or_else(String::new, |end| current.split_off(end));
				chunks.push(mem::replace(&mut current, rest.trim_start().to_string()));
				current_len = current.chars().count();
			}
			if current_len > 0 {
				current.push(' ');
				current_len += 1;
			}
			current.extend(piece);
			current_len += piece.len();
		}
		if word.ends_with(['.', '!', '?', '\u{3002}', '\u{0964}', '\u{06D4}', '\u{061F}']) {
			sentence_end = Some(current.len());
		}
	}
	if !current.is_empty() {
		chunks.push(current);
	}
	chunks
}

/// The screen reader reports a selection change itself, so even a shortcut waits, cutting that report off instead of leaving "selected" trailing the message.
pub fn announce_for_selection_command(live_region_label: StaticText, from_keyboard: bool, message: impl AsRef<str>) {
	announce_waiting_for_command(live_region_label, from_keyboard, message);
}

/// For a result that can come back while the menu that asked for it is still closing, as a fast OCR does; after a shortcut it waits only as `announce` does.
pub fn announce_waiting_for_command(live_region_label: StaticText, from_keyboard: bool, message: impl AsRef<str>) {
	let delay_ms = if from_keyboard { FOCUS_CHAIN_INTERRUPT_DELAY_MS } else { MENU_FOCUS_CHAIN_INTERRUPT_DELAY_MS };
	announce_after(live_region_label, message, delay_ms);
}

// The timer hangs off the live region, not the frame, so handlers without the window can announce.
fn announce_after(live_region_label: StaticText, message: impl AsRef<str>, delay_ms: i32) {
	let announce = message.as_ref().to_string();
	once::after(&live_region_label, delay_ms, move || live_region::announce(live_region_label, &announce));
}

#[cfg(test)]
mod tests {
	use super::{MAX_ANNOUNCEMENT_CHARS, announcement_chunks};

	#[test]
	fn a_short_text_is_one_announcement() {
		assert_eq!(announcement_chunks("Hello\n  world."), ["Hello world."]);
		assert!(announcement_chunks(" \n").is_empty());
	}

	#[test]
	fn a_long_text_is_split_without_losing_words() {
		let text = format!("Short. {}", "नमस्ते words without an end ".repeat(100));
		let chunks = announcement_chunks(&text);
		assert!(chunks.len() > 1);
		assert!(chunks.iter().all(|chunk| chunk.chars().count() <= MAX_ANNOUNCEMENT_CHARS));
		assert_eq!(chunks.join(" "), text.trim_end());
	}

	#[test]
	fn a_long_text_is_split_after_a_sentence() {
		let text = "This sentence is about forty chars long. ".repeat(40);
		assert!(announcement_chunks(&text).iter().all(|chunk| chunk.ends_with("long.")));
	}

	#[test]
	fn a_word_longer_than_an_announcement_is_split() {
		let text = "x".repeat(MAX_ANNOUNCEMENT_CHARS * 2 + 1);
		let lengths: Vec<usize> = announcement_chunks(&text).iter().map(String::len).collect();
		assert_eq!(lengths, [MAX_ANNOUNCEMENT_CHARS, MAX_ANNOUNCEMENT_CHARS, 1]);
	}
}
