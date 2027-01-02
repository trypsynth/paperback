use live_region::LiveRegion;
use paperback_core::session::PageNumbers;
use patois::t;
use wxdragon::prelude::*;

use super::go_to::{NumberPrompt, resolve_number, show_number_dialog, show_text_dialog};

/// The chosen page, counted from 1. `current_page` is 0 ahead of the first page.
pub fn show_go_to_page_dialog(
	parent: &Frame,
	current_page: i32,
	numbers: &PageNumbers,
	live_region: LiveRegion,
) -> Option<i32> {
	// TRANSLATORS: Title of the Go to page dialog, and the label of its field where the text has no page number
	let title = t("Go to page");
	let current = numbers.get(current_page).unwrap_or_default();
	let label = if current.is_empty() {
		title.clone()
	} else {
		// TRANSLATORS: Label/prompt template for the page selection dialog. The %d placeholders represent the current and the last page number, which can be Roman numerals like xii
		let template = t("Go to page (%d/%d):");
		template.replacen("%d", current, 1).replacen("%d", numbers.last().unwrap_or_default(), 1)
	};
	if numbers.are_the_books() {
		let pages = numbers.clone();
		return show_text_dialog(parent, &title, &label, current, false, live_region, move |text| {
			// TRANSLATORS: Announced when the book has no page with the number entered in the Go to page dialog
			resolve_page(text, &pages, current_page).ok_or_else(|| t("No page with that number."))
		});
	}
	// TRANSLATORS: Announced when the entered page number is outside the document's range
	let out_of_range = t("Page out of range.");
	let prompt = NumberPrompt {
		title: &title,
		label: &label,
		out_of_range: &out_of_range,
		current: current_page,
		min: 1,
		max: numbers.count(),
	};
	show_number_dialog(parent, &prompt, live_region)
}

/// A page's number, or `+n` or `-n` to move by that many pages.
fn resolve_page(text: &str, numbers: &PageNumbers, current: i32) -> Option<i32> {
	numbers.find(text, current).or_else(|| {
		let moves = text.trim_start().starts_with(['+', '-']);
		if moves { resolve_number(text, current, 1, numbers.count()) } else { None }
	})
}

#[cfg(test)]
mod tests {
	use paperback_core::session::PageNumbers;

	use super::resolve_page;

	fn numbers() -> PageNumbers {
		PageNumbers::from_book(["", "xi", "xii", "1", "3"].map(str::to_string).to_vec())
	}

	#[test]
	fn a_page_is_found_by_the_books_own_number() {
		assert_eq!(resolve_page("xii", &numbers(), 1), Some(3));
		assert_eq!(resolve_page(" 3 ", &numbers(), 1), Some(5));
		assert_eq!(resolve_page("2", &numbers(), 1), None, "the book has no page 2");
		assert_eq!(resolve_page("", &numbers(), 1), None, "the page without a number isn't found by nothing");
	}

	#[test]
	fn a_signed_number_moves_by_pages() {
		assert_eq!(resolve_page("+2", &numbers(), 2), Some(4));
		assert_eq!(resolve_page("-1", &numbers(), 4), Some(3));
		assert_eq!(resolve_page("+9", &numbers(), 4), None);
	}
}
