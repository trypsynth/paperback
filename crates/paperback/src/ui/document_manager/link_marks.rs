//! Keeps the links around the caret marked in the reading control, which is what makes a screen reader say "link" on them.
use std::{ops::Range, rc::Rc, sync::Mutex, time::Instant};

use paperback_core::document::DocPos;
use wxdragon::{event::EventType, prelude::*};

use super::{DocumentManager, DocumentTab};
use crate::{
	text_window::CtrlPos,
	ui::{
		app::when_unlocked, link_format::change_link_marks, menu_ids, reader_ctrl::ReaderCtrl, text_render::marks_links,
	},
};

/// Marks the links around the caret once the current message has been handled, before the next one.
pub fn mark_links_soon(text_ctrl: ReaderCtrl) {
	text_ctrl.widget().post_menu_command(menu_ids::MARK_LINKS);
}

/// Handles what [`mark_links_soon`] sends to `text_ctrl`.
pub fn bind_link_marking(text_ctrl: ReaderCtrl, manager: &Rc<Mutex<DocumentManager>>) {
	let manager = Rc::clone(manager);
	text_ctrl.bind_internal(EventType::MENU, move |event| {
		let is_ours = event.get_id() == menu_ids::MARK_LINKS;
		event.skip(!is_ours);
		if !is_ours {
			return;
		}
		if let Ok(mut manager) = manager.try_lock() {
			manager.mark_links();
		} else {
			when_unlocked(|window| window.document_manager().lock().unwrap().mark_links());
		}
	});
}

impl DocumentManager {
	fn mark_links(&mut self) {
		if marks_links() {
			self.tabs.iter_mut().for_each(DocumentTab::mark_links);
		}
	}
}

impl DocumentTab {
	fn mark_links(&mut self) {
		let caret = self.window.to_doc(self.text_ctrl.get_insertion_point());
		let links = self.session.links_in(self.window.start(), self.window.end());
		let newlines = self.session.handle().document().buffer.newline_positions();
		let Some(change) = self.link_marks.follow(caret, &links, newlines) else { return };
		let started = Instant::now();
		change_link_marks(self.text_ctrl, &self.in_ctrl(&change.clear), &self.in_ctrl(&change.mark));
		tracing::debug!(
			marked = change.mark.len(),
			ms = started.elapsed().as_millis(),
			"moved the link marks along with the caret"
		);
	}

	/// Takes the marks off all links, for before the text is replaced.
	pub fn unmark_links(&mut self) {
		let marked = self.link_marks.take();
		if !marked.is_empty() {
			change_link_marks(self.text_ctrl, &self.in_ctrl(&[marked]), &[]);
		}
	}

	fn in_ctrl(&self, ranges: &[Range<DocPos>]) -> Vec<Range<CtrlPos>> {
		ranges.iter().map(|range| self.window.to_local(range.start)..self.window.to_local(range.end)).collect()
	}
}
