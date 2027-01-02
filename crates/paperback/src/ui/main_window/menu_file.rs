use std::{
	fs,
	path::{Path, PathBuf},
	rc::Rc,
	sync::Mutex,
};

use live_region::LiveRegion;
use paperback_core::{
	config::ConfigManager,
	export::{
		Coverage, ExportFormat,
		annotations::{AnnotationFormat, render_annotations},
		ebraille::BookDetails,
		render,
	},
	parser::is_remote_url,
	types::BookmarkFilterType,
};
use patois::t;
use wxdragon::prelude::*;

use super::{
	DocumentManager, DocumentTab, dialogs, ensure_parser_ready_for_path, menu, menu_ids, open_links, resolve_zip_path,
	update_title_from_manager,
};
use crate::ui::{
	document_manager::display_title,
	navigation::{announce_for_command, set_caret_to_doc_offset},
};

pub(super) fn handle_fallback(
	id: i32,
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	live_region: LiveRegion,
	from_keyboard: bool,
) {
	if (menu_ids::RECENT_DOCUMENT_BASE..=menu_ids::RECENT_DOCUMENT_MAX).contains(&id) {
		let doc_index = id - menu_ids::RECENT_DOCUMENT_BASE;
		let recent_docs = {
			let config_guard = config.lock().unwrap();
			menu::recent_documents_for_menu(&config_guard)
		};
		if let Ok(doc_index) = usize::try_from(doc_index)
			&& let Some(path) = recent_docs.get(doc_index)
		{
			if is_remote_url(path) {
				open_links(frame, dm, config, vec![path.clone()]);
				return;
			}
			let path = Path::new(path);
			if !ensure_parser_ready_for_path(frame, path, config) {
				return;
			}
			dm.lock().unwrap().open_file(dm, path);
		}
	} else if id == menu_ids::SHOW_ALL_DOCUMENTS {
		handle_show_all_documents(frame, dm, config, live_region, from_keyboard);
	}
}

fn handle_show_all_documents(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
	live_region: LiveRegion,
	from_keyboard: bool,
) {
	let has_documents = {
		let config_guard = config.lock().unwrap();
		!config_guard.get_all_documents().is_empty()
	};
	if !has_documents {
		// TRANSLATORS: Announced when opening "All Documents" while the recent-documents list is empty
		announce_for_command(live_region, from_keyboard, t("No recent documents."));
		return;
	}
	let open_paths = dm.lock().unwrap().open_paths();
	let config_for_dialog = Rc::clone(config);
	let result = dialogs::show_all_documents_dialog(frame, &config_for_dialog, open_paths);
	{
		let mut dm_ref = dm.lock().unwrap();
		for path_str in &result.paths_to_close {
			let path = Path::new(path_str);
			if let Some(index) = dm_ref.find_tab_by_path(path) {
				dm_ref.close_document(index, false);
			}
		}
		if !result.paths_to_close.is_empty() {
			update_title_from_manager(frame, &dm_ref);
			dm_ref.restore_focus();
		}
	}
	let (links, files): (Vec<String>, Vec<String>) = result.open.into_iter().partition(|path| is_remote_url(path));
	for path in &files {
		let Some(path) = resolve_zip_path(frame, Path::new(path), config, false) else {
			continue;
		};
		// One book that cannot be opened, or whose unknown type the reader declines to pick a reader for, does not stop the rest.
		if ensure_parser_ready_for_path(frame, &path, config) {
			dm.lock().unwrap().open_file(dm, &path);
		}
	}
	let menu_bar = menu::create_menu_bar(&config.lock().unwrap());
	frame.set_menu_bar(menu_bar);
	let dm_ref = dm.lock().unwrap();
	let has_docs = dm_ref.tab_count() > 0;
	let has_reopen = dm_ref.has_recently_closed();
	drop(dm_ref);
	menu::update_menu_item_states(frame, has_docs);
	menu::update_reopen_state(frame, has_reopen);
	if !links.is_empty() {
		open_links(frame, dm, config, links);
	}
}

pub(super) fn handle_export_to_plain_text(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	export_document_as(
		frame,
		tab,
		ExportFormat::Text,
		"txt",
		// TRANSLATORS: File filter shown in the "Export to plain text" save dialog
		&t("Plain text files (*.txt)|*.txt|All files (*.*)|*.*"),
		// TRANSLATORS: Title of the file save dialog when exporting a document to plain text
		&t("Export document to plain text"),
	);
}

pub(super) fn handle_export_to_html(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	export_document_as(
		frame,
		tab,
		ExportFormat::Html,
		"html",
		// TRANSLATORS: File filter shown in the "Export to HTML" save dialog
		&t("HTML files (*.html)|*.html|All files (*.*)|*.*"),
		// TRANSLATORS: Title of the file save dialog when exporting a document to HTML
		&t("Export document to HTML"),
	);
}

pub(super) fn handle_export_to_markdown(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	export_document_as(
		frame,
		tab,
		ExportFormat::Markdown,
		"md",
		// TRANSLATORS: File filter shown in the "Export to Markdown" save dialog
		&t("Markdown files (*.md)|*.md|All files (*.*)|*.*"),
		// TRANSLATORS: Title of the file save dialog when exporting a document to Markdown
		&t("Export document to Markdown"),
	);
}

pub(super) fn handle_export_to_braille(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let Some(is_from_braille) = with_active_tab(dm, |tab| tab.session.is_from_braille()) else {
		return;
	};
	let target = BrailleFile {
		// TRANSLATORS: Title of the dialogs for exporting a document to braille
		name: t("Export to Braille"),
		// TRANSLATORS: Title of the file save dialog when exporting a document to braille
		message: t("Export document to braille"),
		// TRANSLATORS: File filter shown in the "Export to braille" save dialog
		wildcard: t("Braille Ready Files (*.brf)|*.brf|All files (*.*)|*.*"),
		extension: "brf",
	};
	export_in_braille(
		frame,
		dm,
		config,
		&target,
		|| dialogs::show_export_braille_dialog(frame, config, !is_from_braille),
		|tab, extension, options| {
			tab.session.to_brf(extension, options).map(|brf| (brf.text.into_bytes(), brf.coverage))
		},
	);
}

pub(super) fn handle_export_to_ebraille(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let Some((asks_table, mut details)) = with_active_tab(dm, |tab| {
		let (title, author) = (tab.session.title(), tab.session.author());
		(!tab.session.has_braille_code(), BookDetails { title, author, is_complete: true, ..BookDetails::default() })
	}) else {
		return;
	};
	let target = BrailleFile {
		// TRANSLATORS: Title of the dialogs for exporting a document to eBraille
		name: t("Export to eBraille"),
		// TRANSLATORS: Title of the file save dialog when exporting a document to eBraille
		message: t("Export document to eBraille"),
		// TRANSLATORS: File filter shown in the "Export to eBraille" save dialog
		wildcard: t("eBraille books (*.ebrl)|*.ebrl|All files (*.*)|*.*"),
		extension: "ebrl",
	};
	export_in_braille(
		frame,
		dm,
		config,
		&target,
		|| {
			let options = dialogs::show_export_ebraille_dialog(frame, config, asks_table, &details)?;
			// What was typed is still there when the reader goes back to choose another code.
			details.clone_from(&options.details);
			Some(options)
		},
		|tab, extension, options| {
			tab.session.to_ebraille(extension, options).map(|ebraille| (ebraille.bytes, ebraille.coverage))
		},
	);
}

fn with_active_tab<T>(dm: &Mutex<DocumentManager>, read: impl FnOnce(&DocumentTab) -> T) -> Option<T> {
	let dm = dm.try_lock().ok()?;
	dm.active_tab().map(read)
}

/// A kind of braille file, in the words of the dialogs for saving one.
struct BrailleFile {
	name: String,
	message: String,
	wildcard: String,
	extension: &'static str,
}

/// Asks how with `ask`, until the reader cancels or is content with the code, and saves what `render` makes of the document.
fn export_in_braille<O>(
	frame: &Frame,
	dm: &Mutex<DocumentManager>,
	config: &Mutex<ConfigManager>,
	target: &BrailleFile,
	mut ask: impl FnMut() -> Option<O>,
	render: impl Fn(&DocumentTab, &str, &O) -> anyhow::Result<(Vec<u8>, Coverage)>,
) {
	let Some((path, stem)) = with_active_tab(dm, |tab| (tab.file_path.clone(), export_stem(tab))) else {
		return;
	};
	let bytes = loop {
		let Some(options) = ask() else {
			return;
		};
		let rendered = {
			let Ok(dm_ref) = dm.try_lock() else {
				return;
			};
			// Another document can have opened in front while the dialog was up.
			let Some(tab) = dm_ref.find_tab_by_path(&path).and_then(|index| dm_ref.get_tab(index)) else {
				return;
			};
			let forced_extension = config.lock().unwrap().get_document_format(&path.to_string_lossy());
			let _busy = BusyCursor::new(None);
			render(tab, &forced_extension, &options)
		};
		match rendered {
			Ok((_, coverage)) if coverage.is_wrong_table() && !dialogs::confirm_wrong_table(frame, &target.name) => {}
			Ok((bytes, _)) => break bytes,
			Err(error) => {
				tracing::error!(path = %path.display(), format = target.extension, error = format!("{error:#}"), "failed to translate document to braille");
				show_export_failed(frame);
				return;
			}
		}
	};
	let dialog = FileDialog::builder(frame)
		.with_message(&target.message)
		.with_default_file(&format!("{stem}.{}", target.extension))
		.with_wildcard(&target.wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() == ID_OK
		&& let Some(path) = dialog.get_path()
		&& let Err(error) = fs::write(&path, bytes)
	{
		tracing::error!(path = %path, %error, "failed to export document to braille");
		show_export_failed(frame);
	}
}

pub(super) fn handle_export_selection(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	// TRANSLATORS: Title of the file save dialog and info dialog when exporting selected text
	let caption = t("Export selection");
	let Ok(dm_ref) = dm.try_lock() else {
		return;
	};
	let Some(tab) = dm_ref.active_tab() else {
		return;
	};
	let Some(extract) = tab.selection_range().and_then(|range| tab.session.extract_range(range)) else {
		drop(dm_ref);
		// TRANSLATORS: Info dialog shown when Export Selection is chosen with no text selected
		wx_utils::show_info(frame, t("Select some text to export first."), &caption);
		return;
	};
	// TRANSLATORS: Fallback file name stem used when the document's path has no file stem
	let default_name = tab.local_path().file_stem().map_or_else(|| t("document"), |s| s.to_string_lossy().to_string());
	drop(dm_ref);
	// TRANSLATORS: File filter shown in the "Export selection" save dialog
	let wildcard = t("Plain text files (*.txt)|*.txt|HTML files (*.html)|*.html|Markdown files (*.md)|*.md");
	let dialog = FileDialog::builder(frame)
		.with_message(&caption)
		.with_default_file(&format!("{default_name}-selection.txt"))
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() != ID_OK {
		return;
	}
	let Some(path) = dialog.get_path() else {
		return;
	};
	let typed = PathBuf::from(path);
	let (format, path) = selection_export_target(&typed, dialog.get_filter_index());
	if path != typed && path.exists() {
		let name = path.file_name().unwrap_or_default().to_string_lossy();
		if !wx_utils::confirm(frame, t("%s already exists. Replace it?").replacen("%s", &name, 1), &caption) {
			return;
		}
	}
	if let Err(e) = fs::write(&path, render(&extract, format).as_bytes()) {
		tracing::error!(path = %path.display(), error = %e, format = ?format, "failed to export selection");
		let dialog =
			// TRANSLATORS: Error dialog shown when exporting the selected text to a file fails
			MessageDialog::builder(frame, &t("Failed to export selection."), &t("Error"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError | MessageDialogStyle::Centre)
				.build();
		dialog.show_modal();
	}
}

fn selection_export_target(typed: &Path, filter_index: i32) -> (ExportFormat, PathBuf) {
	let (picked, picked_extension) = match filter_index {
		1 => (ExportFormat::Html, "html"),
		2 => (ExportFormat::Markdown, "md"),
		_ => (ExportFormat::Text, "txt"),
	};
	let extension = typed.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
	match extension.as_deref() {
		Some("html" | "htm") => (ExportFormat::Html, typed.to_path_buf()),
		Some("md" | "markdown") => (ExportFormat::Markdown, typed.to_path_buf()),
		Some("txt") => (picked, typed.with_extension(picked_extension)),
		_ => {
			let mut name = typed.file_name().unwrap_or_default().to_os_string();
			name.push(format!(".{picked_extension}"));
			(picked, typed.with_file_name(name))
		}
	}
}

pub(super) fn handle_export_document_data(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let Some((file_path, default_name)) = dm.try_lock().ok().and_then(|dm_ref| {
		dm_ref.active_tab().map(|tab| {
			let default_name =
				// TRANSLATORS: Fallback file name stem used when the document's path has no file stem
				tab.local_path().file_stem().map_or_else(|| t("document"), |s| s.to_string_lossy().to_string());
			if tab.track {
				config.lock().unwrap().anchor_places(&tab.file_path.to_string_lossy(), &tab.session);
			}
			(tab.file_path.clone(), default_name)
		})
	}) else {
		return;
	};
	let default_file = format!("{default_name}.paperback");
	// TRANSLATORS: File filter shown in the export/import notes-and-bookmarks (.paperback) dialogs
	let wildcard = t("Paperback files (*.paperback)|*.paperback");
	let dialog = FileDialog::builder(frame)
		// TRANSLATORS: Title of the file save dialog when exporting a document's notes and bookmarks
		.with_message(&t("Export notes and bookmarks"))
		.with_default_file(&default_file)
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() == ID_OK
		&& let Some(path) = dialog.get_path()
	{
		config.lock().unwrap().export_document_settings(&file_path.to_string_lossy(), &path);
		tracing::info!(doc = %file_path.display(), export = %path, "document data exported");
		wx_utils::show_info(
			frame,
			// TRANSLATORS: Success message shown after exporting a document's notes and bookmarks
			t("Notes and bookmarks exported successfully."),
			// TRANSLATORS: Title of the export-succeeded dialog
			&t("Export Successful"),
		);
	}
}

pub(super) fn handle_export_notes_and_bookmarks(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let Some(choice) = dialogs::show_export_annotations_dialog(frame, config) else {
		return;
	};
	let (title, stem, entries) = {
		let Ok(dm_ref) = dm.try_lock() else {
			return;
		};
		let Some(tab) = dm_ref.active_tab() else {
			return;
		};
		// TRANSLATORS: Fallback file name stem used when the document's path has no file stem
		let stem = tab.local_path().file_stem().map_or_else(|| t("document"), |s| s.to_string_lossy().to_string());
		// Bookmarks are kept under the link for a document opened from one, not under its downloaded copy.
		let entries =
			tab.session.annotation_entries(&config.lock().unwrap(), &tab.file_path.to_string_lossy(), choice.filter);
		(display_title(tab), stem, entries)
	};
	// TRANSLATORS: Title of the dialog asking what to include when exporting notes and bookmarks as text or HTML
	let caption = t("Export notes and bookmarks");
	if entries.is_empty() {
		let message = if choice.filter == BookmarkFilterType::NotesOnly { t("No notes.") } else { t("No bookmarks.") };
		wx_utils::show_info(frame, message, &caption);
		return;
	}
	// TRANSLATORS: File filter shown in the "Export notes and bookmarks" save dialog
	let wildcard = t("Text files (*.txt)|*.txt|HTML files (*.html)|*.html");
	let dialog = FileDialog::builder(frame)
		.with_message(&caption)
		.with_default_file(&format!("{stem}.txt"))
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() != ID_OK {
		return;
	}
	let Some(path) = dialog.get_path() else {
		return;
	};
	// GTK leaves the typed name alone when the HTML filter is picked, so the filter counts as well as the extension.
	let extension = Path::new(&path).extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
	let format = if matches!(extension.as_deref(), Some("html" | "htm")) || dialog.get_filter_index() == 1 {
		AnnotationFormat::Html
	} else {
		AnnotationFormat::Text
	};
	if let Err(e) = fs::write(&path, render_annotations(&title, &entries, choice.options, format)) {
		tracing::error!(path = %path, error = %e, "failed to export notes and bookmarks");
		// TRANSLATORS: Error dialog shown when exporting notes and bookmarks as text or HTML fails
		MessageDialog::builder(frame, &t("Failed to export notes and bookmarks."), &t("Error"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError | MessageDialogStyle::Centre)
			.build()
			.show_modal();
		return;
	}
	// TRANSLATORS: Success message shown after exporting a document's notes and bookmarks
	MessageDialog::builder(frame, &t("Notes and bookmarks exported successfully."), &t("Export Successful"))
		.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation | MessageDialogStyle::Centre)
		.build()
		.show_modal();
}

pub(super) fn handle_import_document_data(
	frame: &Frame,
	dm: &Rc<Mutex<DocumentManager>>,
	config: &Rc<Mutex<ConfigManager>>,
) {
	let Some(file_path) = dm.try_lock().ok().and_then(|dm_ref| dm_ref.active_tab().map(|tab| tab.file_path.clone()))
	else {
		return;
	};
	// TRANSLATORS: File filter shown in the export/import notes-and-bookmarks (.paperback) dialogs
	let wildcard = t("Paperback files (*.paperback)|*.paperback");
	let dialog = FileDialog::builder(frame)
		// TRANSLATORS: Title of the file open dialog when importing a document's notes and bookmarks
		.with_message(&t("Import notes and bookmarks"))
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
		.build();
	if dialog.show_modal() == ID_OK
		&& let Some(path) = dialog.get_path()
	{
		let path_str = file_path.to_string_lossy();
		config.lock().unwrap().import_settings_from_file(&path_str, &path);
		tracing::info!(doc = %file_path.display(), import = %path, "document data imported");
		// A file opened from another copy of Paperback while the dialog was open can have become the active tab.
		if let Ok(mut dm_ref) = dm.try_lock()
			&& let Some(tab) = dm_ref.active_tab_mut().filter(|tab| tab.file_path == file_path)
		{
			let position = {
				let mut config = config.lock().unwrap();
				if tab.track {
					config.follow_text(&path_str, &tab.session);
				}
				config.get_validated_document_position(&path_str, tab.session.document_len().as_pos())
			};
			if let Some(position) = position {
				set_caret_to_doc_offset(tab, position);
			}
		}
		let dialog = MessageDialog::builder(
			frame,
			// TRANSLATORS: Success message shown after importing a document's notes and bookmarks
			&t("Notes and bookmarks imported successfully."),
			// TRANSLATORS: Title of the import-succeeded dialog
			&t("Import Successful"),
		)
		.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation | MessageDialogStyle::Centre)
		.build();
		dialog.show_modal();
		if let Ok(mut dm_ref) = dm.try_lock()
			&& dm_ref.active_tab().is_some_and(|tab| tab.file_path == file_path)
		{
			dm_ref.read_chosen_version();
		}
	}
}

pub(super) fn handle_save_image(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>) {
	let Some((file_path, position, file_name)) = dm.try_lock().ok().and_then(|dm_ref| {
		let tab = dm_ref.active_tab()?;
		let position = tab.window.to_doc(tab.text_ctrl.get_insertion_point());
		Some((tab.file_path.clone(), position, tab.session.image_file_name_at(position)?))
	}) else {
		return;
	};
	let dialog = FileDialog::builder(frame)
		// TRANSLATORS: Title of the file save dialog when saving a picture from the document
		.with_message(&t("Save image"))
		.with_default_file(&file_name)
		// TRANSLATORS: File filter shown in the "Save image" dialog
		.with_wildcard(&t("All files (*.*)|*.*"))
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() != ID_OK {
		return;
	}
	let Some(path) = dialog.get_path() else {
		return;
	};
	// A file opened from another copy of Paperback while the dialog was open can have become the active tab.
	let saved = dm.try_lock().ok().and_then(|dm_ref| {
		dm_ref.active_tab().filter(|tab| tab.file_path == file_path).map(|tab| tab.session.save_image(position, &path))
	});
	if let Some(Err(e)) = saved {
		tracing::error!(path = %path, error = %e, "failed to save image");
		let dialog =
			// TRANSLATORS: Error dialog shown when saving a picture from the document fails
			MessageDialog::builder(frame, &t("Failed to save image."), &t("Error"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError | MessageDialogStyle::Centre)
				.build();
		dialog.show_modal();
	}
}

fn export_document_as(
	frame: &Frame,
	tab: &DocumentTab,
	format: ExportFormat,
	extension: &str,
	wildcard: &str,
	dialog_title: &str,
) {
	let default_file = format!("{}.{extension}", export_stem(tab));
	let dialog = FileDialog::builder(frame)
		.with_message(dialog_title)
		.with_default_file(&default_file)
		.with_wildcard(wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() == ID_OK
		&& let Some(path) = dialog.get_path()
		&& let Err(e) = tab.session.export_as(&path, format)
	{
		tracing::error!(path = %path, error = %e, format = ?format, "failed to export document");
		show_export_failed(frame);
	}
}

fn export_stem(tab: &DocumentTab) -> String {
	// TRANSLATORS: Fallback file name stem used when the document's path has no file stem
	tab.local_path().file_stem().map_or_else(|| t("document"), |s| s.to_string_lossy().to_string())
}

fn show_export_failed(frame: &Frame) {
	// TRANSLATORS: Error dialog shown when exporting a document to another format fails
	MessageDialog::builder(frame, &t("Failed to export document."), &t("Error"))
		.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError | MessageDialogStyle::Centre)
		.build()
		.show_modal();
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn selection_export_follows_the_extension_and_the_picked_filter() {
		for (typed, filter, format, saved) in [
			("a.html", 0, ExportFormat::Html, "a.html"),
			("a.HTM", 2, ExportFormat::Html, "a.HTM"),
			("a.markdown", 0, ExportFormat::Markdown, "a.markdown"),
			("a.txt", 0, ExportFormat::Text, "a.txt"),
			("a.txt", 1, ExportFormat::Html, "a.html"),
			("a.txt", 2, ExportFormat::Markdown, "a.md"),
			("vol. 1", 1, ExportFormat::Html, "vol. 1.html"),
			("a", 0, ExportFormat::Text, "a.txt"),
		] {
			assert_eq!(selection_export_target(Path::new(typed), filter), (format, PathBuf::from(saved)), "{typed}");
		}
	}
}
