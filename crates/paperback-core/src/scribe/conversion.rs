//! One document's conversion: the upload, then its pages as Scribe streams them. Uploading starts the conversion, and it is charged: the stream is the whole document, not a preview. A document reopened from the account comes back whole once Scribe has finished it, and the same way as an upload until then.
use std::{collections::BTreeMap, path::Path, time::Duration};

use scribe_client::{ChannelEvent, DocumentChannel, DocumentSource, DocumentSummary, OutputFormat, ScribeError, Stage};
use tokio::time;

use super::{Error, Scribe};
use crate::pdf_engine::Document;

/// Scribe drops a channel now and then, as when it restarts, and the conversion carries on without it.
const RECONNECTS: u32 = 5;

/// What changed since the last [`Conversion::next`].
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
	/// What Scribe is doing, and how far through, from 0 to 1.
	Stage { stage: Stage, progress: f64 },
	/// More pages arrived, and [`Conversion::html`] has them.
	Pages,
	/// The document is locked, or the password given was wrong, so nothing more comes until [`Conversion::unlock`].
	PasswordRequired,
	/// Every page has arrived.
	Complete,
}

pub struct Conversion {
	document_id: String,
	title: String,
	/// By their index in the stream, since a reconnected channel sends them all again.
	chunks: BTreeMap<u64, String>,
	channel: Option<DocumentChannel>,
	reconnects: u32,
	/// Opened from the account rather than uploaded, so Scribe may have all of it ready.
	reopened: bool,
	html: Option<String>,
}

impl Scribe {
	/// Uploads the file at `path`, which starts converting it.
	///
	/// # Errors
	///
	/// [`Error::NotSignedIn`], or what the server said, such as that the account is out of pages.
	pub async fn upload(&self, path: &Path) -> Result<Conversion, Error> {
		let source = DocumentSource::Path(path.to_path_buf());
		let created = self.call(async |client| client.create_document(source, None).await).await?;
		let title = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
		Ok(Conversion::new(created.document_id, title))
	}

	/// The documents in the reader's account, newest first.
	///
	/// # Errors
	///
	/// [`Error::NotSignedIn`], or what the server said.
	pub async fn documents(&self) -> Result<Vec<DocumentSummary>, Error> {
		Ok(self.call(async |client| client.list_documents().await).await?.documents)
	}

	/// Scribe deletes a trashed document for good after 7 days, and the website can recover it until then.
	///
	/// # Errors
	///
	/// [`Error::NotSignedIn`], or what the server said.
	pub async fn trash(&self, document_id: &str) -> Result<(), Error> {
		self.call(async |client| client.trash_document(document_id).await).await
	}
}

impl Conversion {
	fn new(document_id: String, title: String) -> Self {
		Self { document_id, title, chunks: BTreeMap::new(), channel: None, reconnects: 0, reopened: false, html: None }
	}

	/// A document already in the reader's account, whether Scribe has finished it or not.
	#[must_use]
	pub fn reopen(document: &DocumentSummary) -> Self {
		let mut conversion = Self::new(document.id.clone(), document.title.clone().unwrap_or_default());
		// A locked document has nothing to read until its password is given.
		conversion.reopened = !document.is_password_needed;
		conversion
	}

	/// Waits for the next change, reconnecting when the channel drops.
	///
	/// # Errors
	///
	/// [`Error::Failed`] with Scribe's reason when the conversion fails, or what the server said when the channel can't be opened again.
	pub async fn next(&mut self, scribe: &Scribe) -> Result<Update, Error> {
		loop {
			// Asked again after a dropped channel, as the conversion may have finished without it.
			if self.reopened && self.channel.is_none() && self.read(scribe).await? {
				return Ok(Update::Complete);
			}
			let channel = self.channel(scribe).await?;
			match channel.next_event().await {
				Ok(event) => {
					self.reconnects = 0;
					if let Some(update) = self.apply(event)? {
						// The pages streamed before the channel opened may be missing.
						if self.reopened && update == Update::Complete {
							self.read(scribe).await?;
						}
						return Ok(update);
					}
				}
				Err(error @ (ScribeError::WebSocket(_) | ScribeError::ChannelClosed)) => self.dropped(error).await?,
				Err(error) => return Err(error.into()),
			}
		}
	}

	/// Unlocks a password-protected document, which then carries on converting.
	///
	/// # Errors
	///
	/// What the server said. A wrong password comes back from [`Self::next`] as [`Update::PasswordRequired`].
	pub async fn unlock(&mut self, scribe: &Scribe, password: &str) -> Result<(), Error> {
		let channel = self.channel(scribe).await?;
		channel.start_conversion(OutputFormat::HtmlStream, Some(password)).await?;
		Ok(())
	}

	/// Reads the whole document, or gives `false` while Scribe is still converting it or can't be reached, which opening the channel tries again.
	async fn read(&mut self, scribe: &Scribe) -> Result<bool, Error> {
		let id = self.document_id.clone();
		match scribe.call(async |client| client.reading_view(&id).await).await {
			Ok(html) => {
				self.html = Some(html);
				Ok(true)
			}
			Err(Error::Scribe(ScribeError::ConversionNotComplete { .. } | ScribeError::Http(_))) => Ok(false),
			Err(error) => Err(error),
		}
	}

	async fn channel(&mut self, scribe: &Scribe) -> Result<&mut DocumentChannel, Error> {
		while self.channel.is_none() {
			let id = self.document_id.clone();
			match scribe.call(async |client| client.open_document_channel(&id).await).await {
				Ok(channel) => self.channel = Some(channel),
				Err(Error::Scribe(error @ (ScribeError::WebSocket(_) | ScribeError::Http(_)))) => {
					self.dropped(error).await?;
				}
				Err(error) => return Err(error),
			}
		}
		Ok(self.channel.as_mut().expect("the channel was just opened"))
	}

	/// Waits longer after each drop in a row, and gives up after [`RECONNECTS`].
	async fn dropped(&mut self, error: ScribeError) -> Result<(), Error> {
		self.channel = None;
		if self.reconnects == RECONNECTS {
			return Err(error.into());
		}
		tracing::warn!(%error, reconnects = self.reconnects, "lost the Scribe conversion channel");
		time::sleep(Duration::from_secs(1 << self.reconnects)).await;
		self.reconnects += 1;
		Ok(())
	}

	fn apply(&mut self, event: ChannelEvent) -> Result<Option<Update>, Error> {
		Ok(match event {
			ChannelEvent::Status { format: OutputFormat::HtmlStream, stage: Stage::Complete, .. }
			| ChannelEvent::ConversionComplete { format: OutputFormat::HtmlStream, .. } => Some(Update::Complete),
			ChannelEvent::Status { format: OutputFormat::HtmlStream, stage, progress, .. } => {
				Some(Update::Stage { stage, progress })
			}
			ChannelEvent::Chunk { index, content } => {
				// Servers from before chunks had an index send each once, in order.
				let index = index.unwrap_or_else(|| self.chunks.last_key_value().map_or(0, |(last, _)| last + 1));
				self.chunks.insert(index, content).is_none().then_some(Update::Pages)
			}
			ChannelEvent::PasswordRequired => Some(Update::PasswordRequired),
			ChannelEvent::Error { reason, .. } if reason == "invalid_password" => Some(Update::PasswordRequired),
			ChannelEvent::Error { message, .. } => return Err(Error::Failed(message)),
			_ => None,
		})
	}

	#[must_use]
	pub fn has_pages(&self) -> bool {
		!self.chunks.is_empty() || self.html.is_some()
	}

	/// How many pages have streamed in, with those that streamed before the document was opened again. Scribe sends a PDF a page at a time, but other documents in pieces of its own choosing.
	#[must_use]
	pub fn pages_arrived(&self) -> usize {
		let last = self.chunks.last_key_value().filter(|_| self.reopened);
		last.and_then(|(&last, _)| usize::try_from(last + 1).ok()).unwrap_or(self.chunks.len())
	}

	/// The pages so far as one page of HTML. The chunks are fragments of its body, as Scribe's own reading view joins them.
	#[must_use]
	pub fn html(&self) -> String {
		if let Some(html) = &self.html {
			return html.clone();
		}
		let body: String = self.chunks.values().map(String::as_str).collect();
		page(&self.title, &body)
	}

	#[must_use]
	pub fn title(&self) -> &str {
		&self.title
	}
}

/// How many of the reader's pages converting `path` takes, where Paperback can tell before uploading, as Scribe counts them: a PDF's pages, or one for an image of one page. Scribe counts other files, such as Word documents or a TIFF of many pages, once it lays them out.
#[must_use]
pub fn pages_to_convert(path: &Path) -> Option<usize> {
	let extension = path.extension()?.to_str()?.to_ascii_lowercase();
	match extension.as_str() {
		"pdf" => Document::open(path, None).ok().map(|document| document.page_count()),
		"jpg" | "jpeg" | "gif" | "png" | "bmp" | "pcx" | "jp2" | "jpx" | "jpf" | "j2k" | "j2c" | "jpc" => Some(1),
		_ => None,
	}
}

/// A page of HTML titled `title` with `message` as its one paragraph, to show before any pages arrive.
#[must_use]
pub fn status_page(title: &str, message: &str) -> String {
	page(title, &format!("<h1>{}</h1><p>{}</p>", escape(title), escape(message)))
}

fn page(title: &str, body: &str) -> String {
	format!(
		"<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{}</title></head><body>{body}</body></html>",
		escape(title)
	)
}

fn escape(text: &str) -> String {
	text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
	use std::{env, fs, process};

	use super::*;

	fn chunk(index: Option<u64>, content: &str) -> ChannelEvent {
		ChannelEvent::Chunk { index, content: content.to_string() }
	}

	#[test]
	fn pages_sent_again_after_a_reconnect_are_kept_once_in_order() {
		let mut conversion = Conversion::new("id".to_string(), "Book".to_string());
		assert_eq!(conversion.apply(chunk(Some(1), "<p>two</p>")).unwrap(), Some(Update::Pages));
		assert_eq!(conversion.apply(chunk(Some(0), "<p>one</p>")).unwrap(), Some(Update::Pages));
		assert_eq!(conversion.apply(chunk(Some(0), "<p>one</p>")).unwrap(), None);
		assert_eq!(conversion.pages_arrived(), 2);
		assert!(conversion.html().contains("<body><p>one</p><p>two</p></body>"), "{}", conversion.html());
	}

	#[test]
	fn pages_that_streamed_before_a_document_was_opened_again_count_as_arrived() {
		let mut conversion = Conversion::new("id".to_string(), "Book".to_string());
		conversion.reopened = true;
		assert_eq!(conversion.pages_arrived(), 0);
		conversion.apply(chunk(Some(7), "<p>eight</p>")).unwrap();
		assert_eq!(conversion.pages_arrived(), 8);
	}

	#[test]
	fn pages_without_an_index_follow_each_other() {
		let mut conversion = Conversion::new("id".to_string(), "Book".to_string());
		conversion.apply(chunk(None, "a")).unwrap();
		conversion.apply(chunk(None, "b")).unwrap();
		assert!(conversion.html().contains("<body>ab</body>"));
	}

	#[test]
	fn only_the_streamed_format_reports_progress() {
		let mut conversion = Conversion::new("id".to_string(), "Book".to_string());
		let epub = ChannelEvent::Status {
			format: OutputFormat::Epub,
			stage: Stage::Convert,
			progress: 0.5,
			estimated_time_remaining: None,
		};
		assert_eq!(conversion.apply(epub).unwrap(), None);
		let stream = ChannelEvent::Status {
			format: OutputFormat::HtmlStream,
			stage: Stage::Convert,
			progress: 0.5,
			estimated_time_remaining: None,
		};
		assert_eq!(conversion.apply(stream).unwrap(), Some(Update::Stage { stage: Stage::Convert, progress: 0.5 }));
		let done = ChannelEvent::ConversionComplete { format: OutputFormat::HtmlStream, output_id: "o".to_string() };
		assert_eq!(conversion.apply(done).unwrap(), Some(Update::Complete));
	}

	#[test]
	fn a_wrong_password_asks_again_and_a_failure_gives_scribes_reason() {
		let mut conversion = Conversion::new("id".to_string(), "Book".to_string());
		let wrong = ChannelEvent::Error { reason: "invalid_password".to_string(), message: None };
		assert_eq!(conversion.apply(wrong).unwrap(), Some(Update::PasswordRequired));
		let failed =
			ChannelEvent::Error { reason: "failed".to_string(), message: Some("The file is damaged.".to_string()) };
		assert!(
			matches!(conversion.apply(failed), Err(Error::Failed(Some(message))) if message == "The file is damaged.")
		);
	}

	fn two_page_pdf() -> Vec<u8> {
		use std::fmt::Write;
		let objects = [
			"<< /Type /Catalog /Pages 2 0 R >>",
			"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
			"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>",
			"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>",
		];
		let mut pdf = String::from("%PDF-1.4\n");
		let mut offsets = Vec::new();
		for (index, object) in objects.iter().enumerate() {
			offsets.push(pdf.len());
			write!(pdf, "{} 0 obj\n{object}\nendobj\n", index + 1).unwrap();
		}
		let (xref, size) = (pdf.len(), objects.len() + 1);
		write!(pdf, "xref\n0 {size}\n0000000000 65535 f \n").unwrap();
		for offset in offsets {
			writeln!(pdf, "{offset:010} 00000 n ").unwrap();
		}
		write!(pdf, "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").unwrap();
		pdf.into_bytes()
	}

	#[test]
	fn a_pdf_costs_its_pages_and_an_image_one() {
		let pdf = env::temp_dir().join(format!("paperback-scribe-pages-{}.PDF", process::id()));
		fs::write(&pdf, two_page_pdf()).unwrap();
		let pages = pages_to_convert(&pdf);
		let _ = fs::remove_file(&pdf);
		assert_eq!(pages, Some(2));
		assert_eq!(pages_to_convert(Path::new("scan.jpeg")), Some(1));
	}

	#[test]
	fn what_scribe_lays_out_itself_has_no_count_yet() {
		assert_eq!(pages_to_convert(Path::new("Report.docx")), None);
		assert_eq!(pages_to_convert(Path::new("Fax.tiff")), None);
		assert_eq!(pages_to_convert(Path::new("Missing.pdf")), None);
	}

	#[test]
	fn the_status_page_escapes_the_title() {
		let page = status_page("Tom & Jerry", "Uploading...");
		assert!(page.contains("<title>Tom &amp; Jerry</title>") && page.contains("<p>Uploading...</p>"), "{page}");
	}
}
