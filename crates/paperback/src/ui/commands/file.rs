//! Recent-document ids and the All Documents dialog stay in `main_window/menu_file.rs`: they are a generated id range, not a fixed `ActionId`.

use std::path::Path;

use paperback_core::parser::{build_file_filter_string, is_remote_url};
use patois::t;
use wx_utils::show_error;
use wxdragon::{clipboard::Clipboard, prelude::*};

use super::Ctx;
use crate::{
	links,
	ui::{
		dialogs,
		document_manager::DocumentManager,
		main_window::{
			close_active_document_announced, download_again, ensure_parser_ready_for_path, open_links,
			rebuild_menu_bar, resolve_zip_path, update_title_from_manager,
		},
		menu,
		navigation::announce_for_command,
	},
};

pub fn open(ctx: &Ctx) {
	let wildcard = build_file_filter_string();
	// TRANSLATORS: Title of the file picker dialog shown when opening a document
	let dialog_title = t("Open Document");
	let dialog = FileDialog::builder(ctx.frame)
		.with_message(&dialog_title)
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist | FileDialogStyle::Multiple)
		.build();
	if dialog.show_modal() != ID_OK {
		return;
	}
	// Windows hands back a multiple selection in no useful order, often the last file clicked first, so the tabs follow the folder instead.
	let mut paths = dialog.get_paths();
	paths.sort();
	let mut opened_any = false;
	for path in &paths {
		let Some(path) = resolve_zip_path(ctx.frame, Path::new(path), ctx.config, false) else {
			continue;
		};
		// One book that cannot be opened, or whose unknown type the reader declines to pick a reader for, does not stop the rest.
		if ensure_parser_ready_for_path(ctx.frame, &path, ctx.config) && ctx.dm.lock().unwrap().open_file(ctx.dm, &path)
		{
			opened_any = true;
		}
	}
	if !opened_any {
		return;
	}
	let Ok(dm_ref) = ctx.dm.try_lock() else {
		return;
	};
	update_title_from_manager(ctx.frame, &dm_ref);
	dm_ref.focus_document_text();
	drop(dm_ref);
	let menu_bar = menu::create_menu_bar(&ctx.config.lock().unwrap());
	ctx.frame.set_menu_bar(menu_bar);
	menu::update_menu_item_states(ctx.frame, true);
	// A rebuilt menu bar has every item enabled; skipping this left Reopen Last Closed enabled and inert after a fresh-start open.
	let has_reopen = ctx.dm.lock().unwrap().has_recently_closed();
	menu::update_reopen_state(ctx.frame, has_reopen);
}

pub fn open_from_url(ctx: &Ctx) {
	let clipboard = Clipboard::get().get_text().unwrap_or_default();
	let Some(text) = dialogs::show_open_url_dialog(ctx.frame, &links::prefill(&clipboard)) else {
		return;
	};
	let link = text.trim();
	if is_remote_url(link) {
		open_links(ctx.frame, ctx.dm, ctx.config, vec![link.to_string()]);
	} else if !link.is_empty() {
		// TRANSLATORS: Title of the error shown when what was typed into Open from URL is not a web link
		show_error(ctx.frame, links::not_a_link(link), &t("Open from URL"));
	}
}

pub fn scan_document(ctx: &Ctx) {
	crate::ui::scan_session::scan_document(*ctx.frame, ctx.dm, ctx.config, ctx.live_region_label);
}

pub fn save_scan_as(ctx: &Ctx) {
	crate::ui::scan_session::save_scan_as(*ctx.frame, ctx.dm, ctx.live_region_label, ctx.from_keyboard);
}

pub fn close(ctx: &Ctx) {
	let mut dm = ctx.dm.lock().unwrap();
	close_active_document_announced(&mut dm, ctx.live_region_label);
	update_title_from_manager(ctx.frame, &dm);
	let has_docs = dm.tab_count() > 0;
	if has_docs {
		dm.restore_focus();
	} else {
		dm.notebook().set_focus();
	}
	drop(dm);
	menu::update_menu_item_states(ctx.frame, has_docs);
	menu::update_reopen_state(ctx.frame, true);
}

pub fn close_all(ctx: &Ctx) {
	let mut dm = ctx.dm.lock().unwrap();
	dm.close_all_documents();
	update_title_from_manager(ctx.frame, &dm);
	// A scan the reader chose not to lose stops Close All, and it and the rest stay open.
	let has_docs = dm.tab_count() > 0;
	if has_docs {
		dm.restore_focus();
	} else {
		dm.notebook().set_focus();
	}
	drop(dm);
	menu::update_menu_item_states(ctx.frame, has_docs);
	menu::update_reopen_state(ctx.frame, true);
}

pub fn reopen_last_closed(ctx: &Ctx) {
	let path = ctx.dm.lock().unwrap().pop_recently_closed();
	if let Some(path) = path {
		if let Some(link) = path.to_str().filter(|path| is_remote_url(path)) {
			open_links(ctx.frame, ctx.dm, ctx.config, vec![link.to_string()]);
		} else if !ensure_parser_ready_for_path(ctx.frame, &path, ctx.config) {
			// Put it back: the document was never reopened, so it is still the last closed one.
			ctx.dm.lock().unwrap().push_recently_closed(path);
			return;
		} else if ctx.dm.lock().unwrap().open_file(ctx.dm, &path) {
			let dm_ref = ctx.dm.lock().unwrap();
			update_title_from_manager(ctx.frame, &dm_ref);
			dm_ref.focus_document_text_announced();
			drop(dm_ref);
			let menu_bar = menu::create_menu_bar(&ctx.config.lock().unwrap());
			ctx.frame.set_menu_bar(menu_bar);
			menu::update_menu_item_states(ctx.frame, true);
		}
		let has_reopen = ctx.dm.lock().unwrap().has_recently_closed();
		menu::update_reopen_state(ctx.frame, has_reopen);
	}
}

// `try_lock`, because `reload_tab` can raise a password prompt whose event loop re-enters the menu handlers.
pub fn reload(ctx: &Ctx) {
	let Ok(mut dm) = ctx.dm.try_lock() else {
		return;
	};
	let Some(index) = dm.active_tab_index() else {
		return;
	};
	// A document opened from a link is downloaded again rather than re-read from its copy.
	if let Some(link) =
		dm.active_tab().filter(|tab| tab.working_copy.is_some()).map(|tab| tab.file_path.to_string_lossy().into_owned())
	{
		drop(dm);
		let (frame, label, from_keyboard) = (*ctx.frame, ctx.live_region_label, ctx.from_keyboard);
		download_again(ctx.frame, ctx.dm, link, move |dm| {
			announce_reloaded(&frame, dm, label, from_keyboard);
		});
		return;
	}
	if !dm.reload_tab(index, true) {
		return;
	}
	announce_reloaded(ctx.frame, &dm, ctx.live_region_label, ctx.from_keyboard);
}

fn announce_reloaded(frame: &Frame, dm: &DocumentManager, live_region_label: StaticText, from_keyboard: bool) {
	update_title_from_manager(frame, dm);
	dm.update_status_bar();
	// High, unlike the automatic reload's Medium, since the reader asked; `announce_for_command` adds the delay that lets it land after a closing menu's chain.
	// TRANSLATORS: Announced by screen readers after a document was re-read from disk, either because the reader asked for it with F5 or because its file changed on disk
	announce_for_command(live_region_label, from_keyboard, t("Document reloaded."));
}

pub fn clear_recent_documents(ctx: &Ctx) {
	{
		let cfg = ctx.config.lock().unwrap();
		if !cfg.has_recent_documents() {
			// TRANSLATORS: Announced when clearing the Recent Documents list while it is already empty
			announce_for_command(ctx.live_region_label, ctx.from_keyboard, t("No recent documents."));
			return;
		}
		cfg.clear_recent_documents();
		cfg.flush();
	}
	rebuild_menu_bar(ctx.frame, ctx.dm, ctx.config);
	// TRANSLATORS: Announced after the Recent Documents list has been emptied
	announce_for_command(ctx.live_region_label, ctx.from_keyboard, t("Recent documents cleared."));
}

// Forced, so macOS quits rather than hiding the window, and the close handler saves geometry, the active tab and positions.
pub fn exit(ctx: &Ctx) {
	// A forced close skips the close handler's question about a scan still running, so it's asked here, as the tray's Exit does.
	if !crate::ui::scan_session::confirm_quit(ctx.frame) {
		return;
	}
	ctx.frame.close(true);
	if let Some(app) = wxdragon::app::get_app_instance() {
		app.exit_main_loop();
	}
}
