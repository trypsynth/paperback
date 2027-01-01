//! A scanned document grows while it's open, so after each page its tab is re-read rather than reopened. The re-read is parsed off the UI thread ([`parse_scan`]), since its cost grows with the scan, and only installed here.

use std::{path::Path, rc::Rc, sync::Mutex};

use paperback_core::{
	config::ConfigManager, display::DisplaySettings, document::ParseSettings, session::DocumentSession,
};

use super::{
	DocumentManager,
	reload::{install_grown, parse_settings, parse_with_text},
};
use crate::ui::{readability::readability_style, scan_row::ScanRow};

/// The settings a scan is parsed and shown with, read on the UI thread. A scan's page layout is kept under its own path, as any document's is.
#[must_use]
pub fn scan_parse_settings(config: &ConfigManager, path: &Path) -> (ParseSettings, DisplaySettings) {
	(parse_settings(config, &path.to_string_lossy()), config.display_settings())
}

/// Safe on any thread: the scan's pages and the text stored with them.
pub fn parse_scan(
	path: &Path,
	(settings, display): (ParseSettings, DisplaySettings),
) -> Result<DocumentSession, String> {
	parse_with_text(path, "", "", settings, display)
}

impl DocumentManager {
	/// Opens the scan; false if it couldn't be. Done on the UI thread, once, for the first page.
	pub fn open_scan(&mut self, self_rc: &Rc<Mutex<Self>>, path: &Path) -> bool {
		match self.find_tab_by_path(path) {
			Some(_) => true,
			None => self.open_file_now(self_rc, path),
		}
	}

	pub fn scan_row(&self, path: &Path) -> Option<ScanRow> {
		self.find_tab_by_path(path).and_then(|index| self.tabs[index].scan_row)
	}

	/// Puts a scan parsed by [`parse_scan`] in its tab; false if the tab has been closed meanwhile.
	pub fn show_parsed_scan(&mut self, path: &Path, session: DocumentSession) -> bool {
		let Some(index) = self.find_tab_by_path(path) else { return false };
		let style = readability_style(&self.config.lock().unwrap());
		let tab = &self.tabs[index];
		let unchanged = session.handle().document().buffer.content == tab.session.handle().document().buffer.content;
		if !unchanged {
			self.follow_session(index, &session);
			install_grown(&mut self.tabs[index], session, &style);
			if let Some(reading) = self.tabs[index].reading.as_mut() {
				reading.outdated = true;
			}
		}
		true
	}
}
