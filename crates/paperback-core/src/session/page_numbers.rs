use super::DocumentSession;
use crate::document::{DocPos, MarkerType};

/// What a document's pages are called: the numbers the book gives them, which need not be figures, or else a count from 1.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageNumbers {
	/// One per page, empty for a page the book gives no number.
	numbers: Vec<String>,
	from_book: bool,
}

impl PageNumbers {
	/// `numbers` has one per page; when all are empty, the pages are counted.
	#[must_use]
	pub fn from_book(numbers: Vec<String>) -> Self {
		if numbers.iter().all(String::is_empty) {
			return Self { numbers: (1..=numbers.len()).map(|page| page.to_string()).collect(), from_book: false };
		}
		Self { numbers, from_book: true }
	}

	#[must_use]
	pub const fn are_the_books(&self) -> bool {
		self.from_book
	}

	#[must_use]
	pub fn count(&self) -> i32 {
		i32::try_from(self.numbers.len()).unwrap_or(i32::MAX)
	}

	/// `page` is 1-based, and 0 for the text ahead of the first page, which belongs to page 1 only in a count.
	#[must_use]
	pub fn get(&self, page: i32) -> Option<&str> {
		let page = if self.from_book { page } else { page.max(1) };
		let index = usize::try_from(page.checked_sub(1)?).ok()?;
		self.numbers.get(index).map(String::as_str).filter(|number| !number.is_empty())
	}

	#[must_use]
	pub fn last(&self) -> Option<&str> {
		self.numbers.iter().rev().map(String::as_str).find(|number| !number.is_empty())
	}

	/// The 1-based page called `number`: the first after the page `current`, or else the first from the start. Case counts only when it tells two pages apart.
	#[must_use]
	pub fn find(&self, number: &str, current: i32) -> Option<i32> {
		let number = number.trim();
		if number.is_empty() {
			return None;
		}
		let next = usize::try_from(current).unwrap_or(0).min(self.numbers.len());
		let pages = || (next..self.numbers.len()).chain(0..next);
		let lower = number.to_lowercase();
		let index = pages()
			.find(|&index| self.numbers[index] == number)
			.or_else(|| pages().find(|&index| self.numbers[index].to_lowercase() == lower))?;
		i32::try_from(index + 1).ok()
	}
}

impl DocumentSession {
	#[must_use]
	pub fn page_numbers(&self) -> PageNumbers {
		let markers = &self.handle.document().buffer.markers;
		let pages = markers.iter().filter(|marker| marker.mtype == MarkerType::PageBreak);
		PageNumbers::from_book(pages.map(|marker| marker.reference.clone()).collect())
	}

	#[must_use]
	pub fn page_number_at(&self, position: DocPos) -> Option<String> {
		self.page_numbers().get(self.current_page(position)).map(str::to_string)
	}
}
