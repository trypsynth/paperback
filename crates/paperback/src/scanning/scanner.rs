//! Scanners for File > Scan document: list them with their sources, and scan pages as images.
//!
//! A thin layer over [pagescan](https://github.com/PneumaSolutions/pagescan), which talks to each platform's own scanning system: WIA on Windows (2.0, with a 1.0 fallback), ImageCaptureCore on macOS, and SANE on Linux, loaded at run time. Paperback only sees [`Scanner`], so the scan session's tests run against a fake scanner as well as the real thing.
#[cfg(test)]
use std::sync::mpsc;
use std::{
	error,
	fmt::{self, Display, Formatter},
	time::Duration,
};

pub use image::DynamicImage;

#[cfg(test)]
pub mod fake;
mod system;

pub use system::SystemScanner;

/// What the reader picks in the dialog. Duplex is a source of its own there, since that is how a feeder's two-sided mode reads out loud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
	Flatbed,
	Feeder,
	FeederDuplex,
	/// A document camera: each scan is one picture of the page under it.
	Camera,
}

impl Source {
	#[must_use]
	pub const fn is_feeder(self) -> bool {
		matches!(self, Self::Feeder | Self::FeederDuplex)
	}

	/// The name settings are stored under, which must not change.
	#[must_use]
	pub const fn key(self) -> &'static str {
		match self {
			Self::Flatbed => "flatbed",
			Self::Feeder => "feeder",
			Self::FeederDuplex => "feeder_duplex",
			Self::Camera => "camera",
		}
	}

	#[must_use]
	pub fn from_key(key: &str) -> Option<Self> {
		[Self::Flatbed, Self::Feeder, Self::FeederDuplex, Self::Camera].into_iter().find(|source| source.key() == key)
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
	/// The default: OCR reads gray as well as color, at a third of the size.
	#[default]
	Gray,
	Color,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannerInfo {
	pub id: String,
	pub name: String,
	/// In the order the dialog offers them; empty when `problem` says why.
	pub sources: Vec<Source>,
	/// Why the scanner's sources could not be read, as the scanner library worded it.
	pub problem: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanSettings {
	pub source: Source,
	pub dpi: u32,
	pub color: ColorMode,
}

impl Default for ScanSettings {
	/// 300 DPI is what OCR engines are tuned for; lower starts dropping small type.
	fn default() -> Self {
		Self { source: Source::Flatbed, dpi: 300, color: ColorMode::Gray }
	}
}

/// Offered in the dialog. Every scanner does 300; the others depend on the scanner, which says so when asked for one it lacks.
pub const RESOLUTIONS: [u32; 5] = [150, 200, 300, 400, 600];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
	/// Linux only: SANE is not installed, which is not the same as having no scanner.
	SaneMissing,
	Cancelled,
	/// No scanner has the ID asked for. A USB scanner without a serial number gets an ID that names its port, so it changes when the scanner is plugged in elsewhere.
	NotFound,
	Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
	pub kind: ErrorKind,
	/// A complete sentence from the scanner library, in English; the app shows it after a translated lead-in.
	pub message: String,
}

impl Display for ScanError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(&self.message)
	}
}

impl error::Error for ScanError {}

/// How a scan ended. Pages already handed to `on_page` are kept whatever happened, so a jam on page five still leaves four.
#[derive(Debug, Default)]
pub struct ScanSummary {
	pub pages: usize,
	pub error: Option<ScanError>,
}

/// What a scan started with [`Scanner::start`] reports: each page as soon as it is scanned, in order, then one `Done`.
#[derive(Debug)]
pub enum ScanEvent {
	Page(DynamicImage),
	/// The last event of every scan, also of one that could not start.
	Done(ScanSummary),
}

pub trait Scanner: Send + Sync {
	fn list(&self) -> Result<Vec<ScannerInfo>, ScanError>;

	/// Starts a scan and returns at once; `on_event` gets the pages and then exactly one [`ScanEvent::Done`]. A scan that cannot start reports so through `Done`, which may then come before this returns. Where `on_event` runs is up to the scanner: see [`Self::events_on_main_thread`].
	fn start(&self, scanner: &str, settings: ScanSettings, on_event: Box<dyn FnMut(ScanEvent) + Send>);

	/// Stops a running scan at the next point the scanner allows. Safe from any thread. A cancel made after [`Self::prepare`] reaches the next scan even if it comes before that scan has started.
	fn cancel(&self);

	/// Called before a scan is started: forgets a cancel meant for an earlier scan.
	fn prepare(&self) {}

	/// The scanning window closed, so a camera kept running for the next page can stop.
	fn close(&self) {}

	/// macOS's ImageCaptureCore drives a scan from the main thread's run loop, so there `on_event` runs on the main thread and must not block; elsewhere it runs on a thread of the scan's own, where waiting makes the scanner wait.
	fn events_on_main_thread(&self) -> bool {
		false
	}
}

/// Starts a scan and waits for it, for tests.
#[cfg(test)]
pub fn scan_blocking(
	scanner: &dyn Scanner,
	id: &str,
	settings: ScanSettings,
	on_page: &mut dyn FnMut(DynamicImage),
) -> ScanSummary {
	let (events, received) = mpsc::channel();
	scanner.start(
		id,
		settings,
		Box::new(move |event| {
			let _ = events.send(event);
		}),
	);
	for event in received {
		match event {
			ScanEvent::Page(page) => on_page(page),
			ScanEvent::Done(summary) => return summary,
		}
	}
	panic!("the scanner ended without saying it was done");
}

/// How long a driver may go without delivering anything before the scan ends; time Paperback spends on a page doesn't count. pagescan gives up on a silent driver about 30 seconds after this, keeping the pages so far, and Paperback's own watchdog ends the run if even that doesn't happen.
pub const TIMEOUT: Duration = Duration::from_mins(15);
