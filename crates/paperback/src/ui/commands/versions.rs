use std::{cell::Cell, rc::Rc};

use patois::t;

use super::Ctx;
use crate::ui::{dialogs::show_versions_dialog, document_manager::TextHold, navigation::announce_for_command};

pub fn choose(ctx: &Ctx) {
	let open = {
		let dm = ctx.dm.lock().unwrap();
		dm.active_versions().zip(dm.active_tab().map(|tab| tab.file_path.clone())).map(|((versions, current), path)| {
			let passed_over = dm.passed_over_versions(&path, &versions);
			(versions, current, path, passed_over)
		})
	};
	let Some((versions, current, path, passed_over)) = open else {
		announce_none(ctx);
		return;
	};
	// Until the reader chooses a version.
	let hold = Rc::new(Cell::new(Some(TextHold::new())));
	let read = {
		let (dm, hold, path, versions) = (Rc::clone(ctx.dm), Rc::clone(&hold), path.clone(), versions.clone());
		move |version: usize| {
			hold.take();
			let mut dm = dm.lock().unwrap();
			// A file opened from another copy of Paperback while the dialog was open can have become the active tab.
			if dm.active_tab().is_some_and(|tab| tab.file_path == path) {
				dm.read_listed_version(&versions[version].path);
			}
		}
	};
	let is_ready = {
		let (dm, path) = (Rc::clone(ctx.dm), path.clone());
		move || dm.try_lock().is_ok_and(|dm| !dm.is_version_wanted(&path))
	};
	let passed_over = show_versions_dialog(ctx.frame, &versions, current, &passed_over, read, is_ready);
	let was_chosen = hold.take().is_none();
	let mut dm = ctx.dm.lock().unwrap();
	if let Some(passed_over) = passed_over {
		dm.pass_over_versions(&path, &versions, &passed_over);
	} else if was_chosen {
		dm.keep_version(&path);
	}
	dm.restore_focus();
}

pub fn next(ctx: &Ctx) {
	step(ctx, true);
}

pub fn previous(ctx: &Ctx) {
	step(ctx, false);
}

fn step(ctx: &Ctx, next: bool) {
	if !ctx.dm.lock().unwrap().step_version(next, ctx.from_keyboard) {
		announce_none(ctx);
	}
}

fn announce_none(ctx: &Ctx) {
	// TRANSLATORS: Announced when the reader asks for another version of a document that has only one, or only one that can be read
	announce_for_command(ctx.live_region_label, ctx.from_keyboard, t("No other versions."));
}
