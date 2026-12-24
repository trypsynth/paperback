use objc2_app_kit::{NSCell, NSScrollView, NSTableView};
use wxdragon::prelude::*;

/// wxWidgets makes every `DataViewTreeCtrl` entry editable, so VoiceOver called them edit text and let you change or delete their titles.
pub(super) fn make_read_only(tree: DataViewTreeCtrl) {
	let scroll_view = tree.get_handle().cast::<NSScrollView>();
	if scroll_view.is_null() {
		return;
	}
	// wxWidgets owns the live scroll view and we are on the UI thread.
	let Some(document) = (unsafe { &*scroll_view }).documentView() else { return };
	let Ok(table) = document.downcast::<NSTableView>() else { return };
	for column in table.tableColumns() {
		column.setEditable(false);
		// VoiceOver goes by the cell, which wxWidgets makes editable separately.
		if let Ok(cell) = column.dataCell().downcast::<NSCell>() {
			cell.setEditable(false);
		}
	}
}
