//! Services > Scribe > Convert Document: uploads a document to Scribe for Documents, and reads what comes back in a tab that fills in as the pages arrive. Paperback keeps no file of it: the tab reads a temporary copy, and the conversion stays in the reader's Scribe account.
#![expect(
	clippy::future_not_send,
	reason = "these run on the UI thread, which owns the windows and the document manager"
)]

use std::{
	fs,
	path::{Path, PathBuf},
	rc::Rc,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use live_region::{Priority, announce_with_priority};
use paperback_core::scribe::{Conversion, DocumentSummary, Error, Stage, Update, pages_to_convert, status_page};
use patois::{nt, t};
use wx_utils::{
	show_error,
	tasks::{background, background_blocking, spawn_for},
};
use wxdragon::prelude::*;

use super::{
	app,
	dialogs::{Chosen, show_scribe_documents},
	document_manager::{DocumentManager, prompt_for_password},
	main_window::update_title_from_manager,
	menu, scribe_saving,
};
use crate::{scribe, working_copy::WorkingCopy};

/// Reloading as each page lands would keep interrupting the reader.
const RELOAD_INTERVAL: Duration = Duration::from_secs(5);

fn title() -> String {
	// TRANSLATORS: Title of messages about converting a document with Scribe for Documents, Pneuma Solutions' conversion service
	t("Convert with Scribe")
}

/// Converts the open document, or one the reader chooses when none is open, once they confirm what it costs.
pub fn convert_with_scribe(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>, live_region: StaticText) {
	if !scribe::shared().is_signed_in() {
		// TRANSLATORS: Shown by Services > Scribe > Convert Document before the reader has signed in
		show_error(frame, t("Sign in to Scribe first, on the Scribe tab of Settings."), &title());
		return;
	}
	let open = dm.lock().unwrap().active_tab().map(|tab| tab.file_path.clone()).filter(|path| path.is_file());
	let (frame, dm) = (*frame, Rc::clone(dm));
	spawn_for(&frame, async move {
		let Some(mut source) = open.clone().or_else(|| choose(frame, None)) else { return };
		loop {
			let (answer, pages) = confirm(frame, &source).await;
			match answer {
				ID_YES => {
					let replacing = (open.as_deref() == Some(source.as_path())).then(|| source.clone());
					let name = source.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
					return start(frame, dm, live_region, Source::Upload { path: source, pages }, name, replacing)
						.await;
				}
				ID_NO => match choose(frame, source.parent()) {
					Some(chosen) => source = chosen,
					None => return,
				},
				_ => return,
			}
		}
	});
}

/// Yes converts `path`, No chooses another file, and Cancel does neither. Also how many pages will come back, where that is known.
async fn confirm(frame: Frame, path: &Path) -> (i32, Option<usize>) {
	let scribe = scribe::shared();
	let left = background(async move { scribe.pages_remaining().await });
	let counted = path.to_path_buf();
	let pages = background_blocking(move || pages_to_convert(&counted)).await;
	let left = left.await.ok();
	let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
	// TRANSLATORS: Asked by Services > Scribe > Convert Document. %s is the document's file name.
	let question = t("Convert %s with Scribe?").replacen("%s", &name, 1);
	let dialog = MessageDialog::builder(&frame, &format!("{question}\n\n{}", cost(pages, left)), &title())
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion)
		.build();
	// TRANSLATORS: Buttons of the question whether to convert a document with Scribe
	dialog.set_yes_no_labels(&t("&Convert"), &t("C&hoose Another File..."));
	(dialog.show_modal(), pages.filter(|&pages| !is_preview(pages, left)))
}

/// Scribe converts only the first pages of a document longer than the pages `left`.
fn is_preview(pages: usize, left: Option<i64>) -> bool {
	left.is_some_and(|left| i64::try_from(pages).unwrap_or(i64::MAX) > left)
}

/// What converting takes of the reader's pages, from the document's `pages` where Paperback can count them and the pages `left` where Scribe said.
pub(super) fn cost(pages: Option<usize>, left: Option<i64>) -> String {
	// TRANSLATORS: Part of the question whether to convert a document with Scribe. %d is how many pages the reader can still convert. Plural form is chosen by that number.
	let have = |left: i64| {
		nt("You have %d page left.", "You have %d pages left.", left.unsigned_abs()).replacen(
			"%d",
			&left.to_string(),
			1,
		)
	};
	match (pages, left) {
		(Some(pages), Some(left)) if is_preview(pages, Some(left)) => [
			// TRANSLATORS: Part of the question whether to convert a document with Scribe, when the reader has fewer pages left than it takes. %d is how many pages converting it all takes. Plural form is chosen by that number.
			nt("Converting it all takes %d page.", "Converting it all takes %d pages.", pages as u64).replacen(
				"%d",
				&pages.to_string(),
				1,
			),
			have(left),
			// TRANSLATORS: Part of the question whether to convert a document with Scribe, after saying the reader has too few pages left for all of it
			t("Scribe will convert only a free preview of its first pages."),
		]
		.join(" "),
		(Some(pages), left) => {
			// TRANSLATORS: Part of the question whether to convert a document with Scribe. %d is how many of the reader's pages converting it uses. Plural form is chosen by that number.
			let uses = nt("Converting it uses %d page.", "Converting it uses %d pages.", pages as u64).replacen(
				"%d",
				&pages.to_string(),
				1,
			);
			match left {
				Some(left) => format!("{uses} {}", have(left)),
				None => uses,
			}
		}
		// TRANSLATORS: Part of the question whether to convert a document with Scribe, when Paperback can't count its pages, as for a Word document
		(None, Some(left)) => format!(
			"{} {}",
			t("Scribe counts its pages as it lays the document out, and uses one of yours for each."),
			have(left)
		),
		// TRANSLATORS: Part of the question whether to convert a document with Scribe, when neither its pages nor the reader's pages left are known
		(None, None) => t("Converting uses one of your Scribe pages for each page of the document."),
	}
}

fn choose(frame: Frame, folder: Option<&Path>) -> Option<PathBuf> {
	// TRANSLATORS: Title of the file picker for the document to convert with Scribe
	let mut picker = FileDialog::builder(&frame)
		.with_message(&t("Choose a Document to Convert with Scribe"))
		.with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist);
	if let Some(folder) = folder {
		picker = picker.with_default_dir(&folder.to_string_lossy());
	}
	let picker = picker.build();
	(picker.show_modal() == ID_OK).then(|| picker.get_path()).flatten().map(PathBuf::from)
}

/// Services > Scribe > My Documents: the documents in the reader's account, to open one again, save it to a file or move it to the trash.
pub fn my_documents(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>, live_region: StaticText) {
	if !scribe::shared().is_signed_in() {
		show_error(frame, t("Sign in to Scribe first, on the Scribe tab of Settings."), &title());
		return;
	}
	let (frame, dm) = (*frame, Rc::clone(dm));
	spawn_for(&frame, async move {
		let scribe = scribe::shared();
		let documents = match background(async move { scribe.documents().await }).await {
			Ok(documents) => documents,
			Err(error) => return show_error(&frame, describe(&error), &title()),
		};
		match show_scribe_documents(&frame, documents, live_region) {
			Some(Chosen::Open(document)) => {
				let name = title_of(&document);
				let source = Source::Reopen {
					conversion: Box::new(Conversion::reopen(&document)),
					pages: document.page_count.and_then(|pages| usize::try_from(pages).ok()),
				};
				start(frame, dm, live_region, source, name, None).await;
			}
			Some(Chosen::Save(document, destination)) => {
				let name = title_of(&document);
				scribe_saving::save(frame, document, name, destination).await;
			}
			None => {}
		}
	});
}

/// What a tab reads from: a file to upload, or a document already in the reader's account.
enum Source {
	Upload {
		path: PathBuf,
		pages: Option<usize>,
	},
	Reopen {
		/// Boxed, as a conversion is far larger than a path.
		conversion: Box<Conversion>,
		pages: Option<usize>,
	},
}

/// `replacing` is the open document whose tab the conversion takes, as for a document of scanned pages nobody wants two tabs of; closing it there lets Reopen Last Closed bring the original back.
async fn start(
	frame: Frame,
	dm: Rc<Mutex<DocumentManager>>,
	live_region: StaticText,
	source: Source,
	name: String,
	replacing: Option<PathBuf>,
) {
	// TRANSLATORS: Tab title of a document from Scribe for Documents. %s is the document's name.
	let tab_title = t("%s (Scribe)").replacen("%s", &name, 1);
	let first = match &source {
		// TRANSLATORS: Shown in a document's tab while it uploads to Scribe for converting
		Source::Upload { .. } => t("Uploading to Scribe..."),
		// TRANSLATORS: Shown in a document's tab while Paperback opens it again from the reader's Scribe account
		Source::Reopen { .. } => t("Opening from Scribe..."),
	};
	let uploading = status_page(&name, &first);
	let copy = WorkingCopy::new(&format!("{}.html", file_name(&name)))
		.and_then(|copy| fs::write(copy.path(), uploading).map(|()| copy));
	let copy = match copy {
		Ok(copy) => copy,
		Err(error) => {
			tracing::warn!(%error, "couldn't make a copy for the Scribe conversion");
			// TRANSLATORS: Shown when Paperback can't make the temporary file a Scribe conversion is read from. %s is the reason.
			let message = t("Paperback couldn't make a temporary copy to read the conversion from: %s").replacen(
				"%s",
				&error.to_string(),
				1,
			);
			show_error(&frame, message, &title());
			return;
		}
	};
	let output = copy.path().to_path_buf();
	let at = replacing.and_then(|original| dm.lock().unwrap().find_tab_by_path(&original));
	// Closing a scan asks whether to keep it, and Cancel leaves the original open, where opening the conversion too would give the two tabs this was meant to avoid.
	if let Some(index) = at
		&& !dm.lock().unwrap().close_document(index, true)
	{
		return;
	}
	if !dm.lock().unwrap().open_untracked_copy(&dm, copy, &tab_title, at) {
		return;
	}
	let has_reopen = {
		let dm_ref = dm.lock().unwrap();
		update_title_from_manager(&frame, &dm_ref);
		dm_ref.focus_document_text();
		dm_ref.has_recently_closed()
	};
	menu::update_menu_item_states(&frame, true);
	menu::update_reopen_state(&frame, has_reopen);
	convert(frame, dm, live_region, source, output, name).await;
}

/// A Scribe title, such as "Q3: Sales/Costs", made fit to name the temporary copy.
pub(super) fn file_name(name: &str) -> String {
	let name: String =
		name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
	let name = name.trim().trim_end_matches('.');
	if name.is_empty() { "Scribe".to_string() } else { name.to_string() }
}

pub(super) fn title_of(document: &DocumentSummary) -> String {
	// TRANSLATORS: Name of a document in the reader's Scribe account that has no title yet
	document.title.clone().filter(|title| !title.trim().is_empty()).unwrap_or_else(|| t("Untitled"))
}

/// Stops watching once the tab is closed, since the copy it writes goes with the tab; the conversion carries on in the reader's account. Its announcements wait behind what the screen reader is saying, as they matter less than the reading they would cut off.
async fn convert(
	frame: Frame,
	dm: Rc<Mutex<DocumentManager>>,
	live_region: StaticText,
	source: Source,
	output: PathBuf,
	name: String,
) {
	let scribe = scribe::shared();
	let (mut conversion, pages, is_paged) = match source {
		Source::Upload { path, pages } => {
			let is_paged =
				pages.is_some() || path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
			let scribe = Arc::clone(&scribe);
			match background(async move { scribe.upload(&path).await }).await {
				Ok(conversion) => (conversion, pages, is_paged),
				Err(error) => return failed(&frame, &dm, &output, &name, &error, false),
			}
		}
		Source::Reopen { conversion, pages } => (*conversion, pages, pages.is_some()),
	};
	let mut shown = String::new();
	let mut reloaded: Option<Instant> = None;
	loop {
		let shared = Arc::clone(&scribe);
		let (returned, update) = background(async move {
			let update = conversion.next(&shared).await;
			(conversion, update)
		})
		.await;
		conversion = returned;
		if dm.try_lock().is_ok_and(|dm| dm.find_tab_by_path(&output).is_none()) {
			return;
		}
		match update {
			Ok(Update::Stage { stage, progress }) if !conversion.has_pages() => {
				let message = stage_message(stage, progress);
				if message != shown {
					write_and_reload(&dm, &output, &status_page(&name, &message));
					shown = message;
				}
			}
			Ok(Update::Stage { .. }) => {}
			Ok(Update::Pages) => {
				// Scribe gives no progress for pages it streams.
				if is_paged {
					show_activity(&dm, &output, Some(pages_message(conversion.pages_arrived(), pages)));
				}
				if reloaded.is_none_or(|reloaded| reloaded.elapsed() >= RELOAD_INTERVAL) {
					write_and_reload(&dm, &output, &conversion.html());
					if reloaded.is_none() {
						// TRANSLATORS: Announced when the first pages of a document converting with Scribe can be read
						announce_with_priority(
							live_region,
							&t("Ready for reading. More pages are on the way."),
							Priority::Low,
						);
					}
					reloaded = Some(Instant::now());
				}
			}
			Ok(Update::PasswordRequired) => {
				let Some(password) = prompt_for_password(&frame) else {
					// TRANSLATORS: Shown in a document's tab when it needs a password to convert with Scribe and none was given
					write_and_reload(
						&dm,
						&output,
						&status_page(&name, &t("This document needs a password to convert.")),
					);
					return;
				};
				let shared = Arc::clone(&scribe);
				let (returned, unlocked) = background(async move {
					let unlocked = conversion.unlock(&shared, &password).await;
					(conversion, unlocked)
				})
				.await;
				conversion = returned;
				if let Err(error) = unlocked {
					return failed(&frame, &dm, &output, &name, &error, conversion.has_pages());
				}
			}
			Ok(Update::Complete) => {
				show_activity(&dm, &output, None);
				write_and_reload(&dm, &output, &conversion.html());
				// TRANSLATORS: Announced when every page of a document converting with Scribe has arrived. %s is the document's name.
				announce_with_priority(live_region, &t("%s is ready.").replacen("%s", &name, 1), Priority::Low);
				return;
			}
			Err(error) => return failed(&frame, &dm, &output, &name, &error, conversion.has_pages()),
		}
	}
}

pub(super) fn stage_message(stage: Stage, progress: f64) -> String {
	#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0 to 100 first")]
	let percent = ((progress * 100.0).round().clamp(0.0, 100.0) as u32).to_string();
	match stage {
		// TRANSLATORS: Shown in a document's tab while Scribe has it queued to convert
		Stage::Queue => t("Waiting in line at Scribe..."),
		// TRANSLATORS: Shown in a document's tab as Scribe starts converting it
		Stage::Start | Stage::Complete => t("Scribe is starting the conversion..."),
		// TRANSLATORS: Shown in a document's tab while Scribe converts it. %s is how far through it is, as a percentage.
		Stage::Convert => t("Converting: %s%").replacen("%s", &percent, 1),
		// TRANSLATORS: Shown in a document's tab while Scribe describes its images. %s is how far through it is, as a percentage.
		Stage::AddImageDescriptions => t("Describing images: %s%").replacen("%s", &percent, 1),
	}
}

/// How far a conversion is from the pages that have arrived. `pages` is how many there will be, unknown for a preview or a PDF with a password.
fn pages_message(arrived: usize, pages: Option<usize>) -> String {
	match pages {
		Some(pages) => stage_message(Stage::Convert, arrived as f64 / pages.max(1) as f64),
		// TRANSLATORS: Shown in the status bar while Scribe converts a document whose number of pages Paperback doesn't know. %d is how many have been converted. Plural form is chosen by that number.
		None => nt("Converting: %d page so far", "Converting: %d pages so far", arrived as u64).replacen(
			"%d",
			&arrived.to_string(),
			1,
		),
	}
}

fn write_and_reload(dm: &Rc<Mutex<DocumentManager>>, output: &Path, html: &str) {
	if let Err(error) = fs::write(output, html) {
		tracing::warn!(%error, path = %output.display(), "couldn't write the Scribe conversion");
		return;
	}
	with_tab(dm, output, DocumentManager::refresh_tab);
}

fn show_activity(dm: &Rc<Mutex<DocumentManager>>, output: &Path, activity: Option<String>) {
	with_tab(dm, output, move |dm, index| dm.set_activity(index, activity));
}

/// A modal dialog's opener may hold the lock; `action` then waits for it, since after the last update nothing else would catch the tab up.
fn with_tab(
	dm: &Rc<Mutex<DocumentManager>>,
	output: &Path,
	action: impl FnOnce(&mut DocumentManager, usize) + Send + 'static,
) {
	let Ok(mut dm) = dm.try_lock() else {
		let output = output.to_path_buf();
		app::when_unlocked(move |window| {
			let mut dm = window.document_manager().lock().unwrap();
			if let Some(index) = dm.find_tab_by_path(&output) {
				action(&mut dm, index);
			}
		});
		return;
	};
	if let Some(index) = dm.find_tab_by_path(output) {
		action(&mut dm, index);
	}
}

/// The pages that arrived stay in the file, and the tab says what went wrong only when there are none.
fn failed(frame: &Frame, dm: &Rc<Mutex<DocumentManager>>, output: &Path, name: &str, error: &Error, has_pages: bool) {
	let reason = describe(error);
	tracing::warn!(%error, "the Scribe conversion failed");
	show_activity(dm, output, None);
	if !has_pages {
		write_and_reload(dm, output, &status_page(name, &reason));
	}
	show_error(frame, reason, &title());
}

pub(crate) fn describe(error: &Error) -> String {
	match error {
		// TRANSLATORS: Shown when Scribe finds the reader signed out
		Error::NotSignedIn => t("Sign in to Scribe again, on the Scribe tab of Settings."),
		// TRANSLATORS: Shown when a Scribe conversion fails and Scribe gives no reason
		Error::Failed(None) => t("Scribe couldn't convert the document."),
		other => other.to_string(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_cost_says_what_converting_uses_and_what_is_left() {
		assert_eq!(cost(Some(12), Some(340)), "Converting it uses 12 pages. You have 340 pages left.");
		assert_eq!(cost(Some(1), None), "Converting it uses 1 page.");
	}

	#[test]
	fn a_document_longer_than_the_pages_left_gets_a_preview() {
		let cost = cost(Some(30), Some(5));
		assert!(cost.starts_with("Converting it all takes 30 pages. You have 5 pages left."), "{cost}");
		assert!(cost.contains("preview"), "{cost}");
		assert!(is_preview(30, Some(5)));
		assert!(!is_preview(5, Some(5)) && !is_preview(5, None));
	}

	#[test]
	fn pages_that_arrive_say_how_far_a_conversion_is() {
		assert_eq!(pages_message(3, Some(12)), "Converting: 25%");
		assert_eq!(pages_message(1, None), "Converting: 1 page so far");
		assert_eq!(pages_message(2, None), "Converting: 2 pages so far");
	}

	#[test]
	fn a_title_names_the_copy_without_characters_windows_refuses() {
		assert_eq!(file_name("Q3: Sales/Costs?"), "Q3_ Sales_Costs_");
		assert_eq!(file_name(" notes. "), "notes");
		assert_eq!(file_name("..."), "Scribe");
	}

	#[test]
	fn a_document_paperback_cant_count_leaves_it_to_scribe() {
		assert!(cost(None, Some(1)).ends_with("You have 1 page left."));
	}
}
