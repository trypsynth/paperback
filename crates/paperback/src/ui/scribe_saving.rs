//! Save As in Services > Scribe > My Documents: a document from the reader's Scribe account in a format to keep, which Scribe makes and Paperback downloads.
#![expect(clippy::future_not_send, reason = "it runs on the UI thread, which owns the windows")]

use std::{
	fs,
	path::{Path, PathBuf},
	sync::mpsc::{self, RecvTimeoutError},
	time::Duration,
};

use paperback_core::scribe::{DocumentSummary, Error, Making, OutputFormat};
use patois::t;
use wx_tasks::background;
use wx_utils::{
	confirm,
	progress::{Ended, Progress, run_without_estimate},
	show_error,
};
use wxdragon::prelude::*;

use super::{
	app,
	scribe_conversion::{cost, describe, file_name, stage_message},
};
use crate::scribe;

/// Soon enough that the window seems to close at once on Cancel.
const CANCEL_POLL: Duration = Duration::from_millis(100);

/// In the order the picker lists them.
const FORMATS: [(OutputFormat, &str); 8] = [
	(OutputFormat::Epub, "epub"),
	(OutputFormat::Docx, "docx"),
	(OutputFormat::Pdf, "pdf"),
	(OutputFormat::OfflineHtml, "html"),
	(OutputFormat::Brf, "brf"),
	(OutputFormat::Daisy, "zip"),
	(OutputFormat::Mp3, "mp3"),
	(OutputFormat::Mobi, "mobi"),
];

/// A format and a file to save a document in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
	format: OutputFormat,
	path: PathBuf,
}

fn title() -> String {
	// TRANSLATORS: Title of the file picker, and of the messages after it, for saving a document from the reader's Scribe for Documents account
	t("Save Scribe Document As")
}

pub fn choose_destination(parent: &dyn WxWidget, name: &str) -> Option<Destination> {
	// In the order of `FORMATS`.
	let wildcard = [
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.epub) and the |*.epub after it as they are
		t("EPUB books (*.epub)|*.epub"),
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.docx) and the |*.docx after it as they are
		t("Word documents (*.docx)|*.docx"),
		t("PDF documents (*.pdf)|*.pdf"),
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.html) and the |*.html after it as they are
		t("Web pages (*.html)|*.html"),
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.brf) and the |*.brf after it as they are
		t("Braille files (*.brf)|*.brf"),
		// TRANSLATORS: File type in the picker for saving a Scribe document, a DAISY talking book in a zip file; keep the (*.zip) and the |*.zip after it as they are
		t("DAISY talking books (*.zip)|*.zip"),
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.mp3) and the |*.mp3 after it as they are
		t("MP3 audio (*.mp3)|*.mp3"),
		// TRANSLATORS: File type in the picker for saving a Scribe document; keep the (*.mobi) and the |*.mobi after it as they are
		t("MOBI books (*.mobi)|*.mobi"),
	]
	.join("|");
	let dialog = FileDialog::builder(parent)
		.with_message(&title())
		.with_default_file(&format!("{}.{}", file_name(name), FORMATS[0].1))
		.with_wildcard(&wildcard)
		.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
		.build();
	if dialog.show_modal() != ID_OK {
		return None;
	}
	let typed = PathBuf::from(dialog.get_path()?);
	let destination = destination(&typed, usize::try_from(dialog.get_filter_index()).unwrap_or(0));
	// The picker asked about overwriting the name as typed; a name it never saw gets asked about here.
	if destination.path != typed && destination.path.exists() {
		let name = destination.path.file_name().unwrap_or_default().to_string_lossy();
		if !confirm(parent, t("%s already exists. Replace it?").replacen("%s", &name, 1), &title()) {
			return None;
		}
	}
	Some(destination)
}

/// The type picked decides, unless the name typed ends in another's extension. The name offered ends in the first one's, which some pickers keep when another type is picked.
fn destination(typed: &Path, picked: usize) -> Destination {
	let (format, extension) = FORMATS.get(picked).copied().unwrap_or(FORMATS[0]);
	let ending = typed.extension().map(|ending| ending.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
	let named = FORMATS.iter().position(|(_, extension)| *extension == ending);
	match named {
		Some(0) if picked != 0 => Destination { format, path: typed.with_extension(extension) },
		Some(named) => Destination { format: FORMATS[named].0, path: typed.to_path_buf() },
		None => {
			let mut name = typed.as_os_str().to_owned();
			name.push(".");
			name.push(extension);
			Destination { format, path: PathBuf::from(name) }
		}
	}
}

/// Scribe converts a document once for the reader's pages, whatever formats it's then saved in, and a preview for none.
fn uses_pages(document: &DocumentSummary) -> bool {
	!document.outputs.iter().any(|output| !output.is_preview)
}

/// Saves the document, then offers to open the file, which keeps a place and bookmarks as the account's copy can't.
pub async fn save(frame: Frame, document: DocumentSummary, name: String, destination: Destination) {
	if uses_pages(&document) {
		let scribe = scribe::shared();
		let left = background(async move { scribe.pages_remaining().await }).await.ok();
		let pages = document.page_count.and_then(|pages| usize::try_from(pages).ok());
		let question = t("Convert %s with Scribe?").replacen("%s", &name, 1);
		if !confirm(&frame, format!("{question}\n\n{}", cost(pages, left)), &title()) {
			return;
		}
	}
	let Destination { format, path } = destination;
	let saving = path.clone();
	run_without_estimate(
		&frame,
		&title(),
		&t("Connecting..."),
		move |progress| write(document.id, format, &saving, progress),
		move |outcome, ended| match outcome {
			Some(Ok(())) if ended == Ended::Completed => {
				let file = path.file_name().unwrap_or_default().to_string_lossy();
				// TRANSLATORS: Asked once a document from the reader's Scribe account is saved to a file. %s is the file's name.
				let question = t("Saved %s. Open it now?").replacen("%s", &file, 1);
				if confirm(&frame, question, &title()) {
					app::when_unlocked(move |window| {
						window.open_file(&path, false);
					});
				}
			}
			Some(Err(reason)) if ended == Ended::Completed => show_error(&frame, reason, &title()),
			_ => {}
		},
	);
}

/// What the network task tells the thread behind the progress window.
enum News {
	Making(Making),
	Done(Result<Vec<u8>, Error>),
}

/// `None` when the reader cancels, which leaves Scribe converting for the next time.
fn write(document_id: String, format: OutputFormat, path: &Path, progress: &Progress) -> Option<Result<(), String>> {
	let (sender, news) = mpsc::channel();
	let making = sender.clone();
	// Dropped on Cancel, which stops it.
	let _task = background(async move {
		let output = scribe::shared()
			.output(&document_id, format, move |step| {
				let _ = making.send(News::Making(step));
			})
			.await;
		let _ = sender.send(News::Done(output));
	});
	let file = path.file_name().unwrap_or_default().to_string_lossy();
	let output = loop {
		if progress.is_cancelled() {
			return None;
		}
		match news.recv_timeout(CANCEL_POLL) {
			Ok(News::Making(Making::Converting { stage, progress: done })) => {
				progress.set(0, None);
				progress.set_message(&stage_message(stage, done));
			}
			Ok(News::Making(Making::Downloading { done, total })) => {
				progress.set(done, total);
				progress.set_message(&t("Downloading %s").replacen("%s", &file, 1));
			}
			Ok(News::Done(output)) => break output,
			Err(RecvTimeoutError::Timeout) => {}
			Err(RecvTimeoutError::Disconnected) => return None,
		}
	};
	Some(output.map_err(|error| describe(&error)).and_then(|data| {
		fs::write(path, data).map_err(|error| {
			tracing::error!(path = %path.display(), %error, "failed to save a Scribe document");
			// TRANSLATORS: Shown when a document from the reader's Scribe account can't be written to the file chosen for it. %s is the reason.
			t("Paperback couldn't save the document: %s").replacen("%s", &error.to_string(), 1)
		})
	}))
}

#[cfg(test)]
mod tests {
	use rstest::rstest;

	use super::*;

	#[rstest]
	#[case::as_offered("Book.epub", 0, OutputFormat::Epub, "Book.epub")]
	#[case::another_type_picked("Book.epub", 4, OutputFormat::Brf, "Book.brf")]
	#[case::another_ending_typed("Book.PDF", 0, OutputFormat::Pdf, "Book.PDF")]
	#[case::no_ending("Book", 1, OutputFormat::Docx, "Book.docx")]
	#[case::a_dot_in_the_name("Vol. 2", 5, OutputFormat::Daisy, "Vol. 2.zip")]
	#[case::no_type_picked("Book", usize::MAX, OutputFormat::Epub, "Book.epub")]
	fn the_file_ends_as_its_format_does(
		#[case] typed: &str,
		#[case] picked: usize,
		#[case] format: OutputFormat,
		#[case] path: &str,
	) {
		assert_eq!(destination(Path::new(typed), picked), Destination { format, path: PathBuf::from(path) });
	}
}
