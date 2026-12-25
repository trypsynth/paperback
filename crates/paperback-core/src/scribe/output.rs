//! A document in a format to keep, such as EPUB. Scribe makes each the first time it's asked for, and keeps it for the next.
use std::time::Duration;

use scribe_client::{ChannelEvent, OutputFormat, ScribeError, Stage};
use tokio::time;

use super::{Error, Scribe};

/// Scribe makes one format at a time, and says nothing of another's end on a channel that didn't ask for it.
const POLL_INTERVAL: Duration = Duration::from_secs(3);
/// How long Scribe gets to come back after dropping a channel.
const RECONNECT_WAIT: Duration = Duration::from_secs(2);

/// How far a document has got on its way to the reader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Making {
	/// What Scribe is doing, and how far through, from 0 to 1.
	Converting { stage: Stage, progress: f64 },
	/// Bytes so far, of the total where the server says.
	Downloading { done: u64, total: Option<u64> },
}

impl Scribe {
	/// The document as `format`, converted first where Scribe hasn't yet. That uses the reader's pages only for a document converted as a preview so far. Giving up on it leaves Scribe converting, and the next call takes up from there.
	///
	/// # Errors
	///
	/// [`Error::Failed`] with Scribe's reason when the conversion fails, or what the server said.
	pub async fn output(
		&self,
		document_id: &str,
		format: OutputFormat,
		report: impl Fn(Making) + Send + Sync,
	) -> Result<Vec<u8>, Error> {
		let mut converted = false;
		loop {
			let download = self
				.call(async |client| {
					client
						.download_output_with_progress(document_id, format, |done, total| {
							report(Making::Downloading { done, total });
						})
						.await
				})
				.await;
			match download {
				Err(Error::Scribe(ScribeError::ConversionNotComplete { .. } | ScribeError::NotFound { .. }))
					if !converted =>
				{
					converted = self.convert_to(document_id, format, &report).await?;
				}
				download => return Ok(download?.data),
			}
		}
	}

	/// Gives `false` when `format` may still need asking for: another was being made, or the channel dropped.
	async fn convert_to(
		&self,
		document_id: &str,
		format: OutputFormat,
		report: &(impl Fn(Making) + Send + Sync),
	) -> Result<bool, Error> {
		let mut channel = self.call(async |client| client.open_document_channel(document_id).await).await?;
		match channel.start_conversion(format, None).await {
			Ok(_) => {}
			Err(ScribeError::ConversionInProgress { .. }) => {
				drop(channel);
				self.wait_until_idle(document_id, report).await?;
				return Ok(false);
			}
			Err(error) => return Err(error.into()),
		}
		loop {
			match channel.next_event().await {
				Ok(
					ChannelEvent::ConversionComplete { format: done, .. }
					| ChannelEvent::Status { format: done, stage: Stage::Complete, .. },
				) => {
					if done == format {
						return Ok(true);
					}
				}
				// Other formats too, as Scribe makes HTML of the document before any of them.
				Ok(ChannelEvent::Status { stage, progress, .. }) => report(Making::Converting { stage, progress }),
				Ok(ChannelEvent::Error { message, .. }) => return Err(Error::Failed(message)),
				Ok(_) => {}
				Err(error @ (ScribeError::WebSocket(_) | ScribeError::ChannelClosed)) => {
					tracing::warn!(%error, "lost the Scribe channel while waiting for a format");
					time::sleep(RECONNECT_WAIT).await;
					return Ok(false);
				}
				Err(error) => return Err(error.into()),
			}
		}
	}

	async fn wait_until_idle(&self, document_id: &str, report: &(impl Fn(Making) + Send + Sync)) -> Result<(), Error> {
		loop {
			let outputs = self.call(async |client| client.list_outputs(document_id).await).await?.outputs;
			let Some(running) = outputs.iter().find(|output| !output.is_preview && !output.stage.is_complete()) else {
				return Ok(());
			};
			report(Making::Converting { stage: running.stage, progress: running.progress });
			time::sleep(POLL_INTERVAL).await;
		}
	}
}
