use std::sync::{Arc, Mutex};

// pagescan's own types, beside this module's ones of the same name.
use pagescan::{
	ColorMode as PagescanColorMode, ErrorKind as PagescanErrorKind, ScanError as PagescanError,
	ScanEvent as PagescanEvent, ScanHandle, ScanOptions, SourceChoice, SourceKind,
};

use super::{
	ColorMode, ErrorKind, ScanError, ScanEvent, ScanSettings, ScanSummary, Scanner, ScannerInfo, Source, TIMEOUT,
};

/// The platform's own scanners, through pagescan.
#[derive(Default)]
pub struct SystemScanner {
	current: Arc<Mutex<Current>>,
}

/// The scan started since the last [`Scanner::prepare`], if any, and whether it has been asked to stop. Kept together so a cancel and a start can't miss each other.
#[derive(Default)]
struct Current {
	cancelled: bool,
	handle: Option<ScanHandle>,
}

impl SystemScanner {
	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}
}

impl Scanner for SystemScanner {
	fn list(&self) -> Result<Vec<ScannerInfo>, ScanError> {
		let cameras = pagescan::list_cameras().unwrap_or_else(|error| {
			tracing::warn!(error = %error.message, "could not list cameras");
			Vec::new()
		});
		let mut devices = match pagescan::list_scanners() {
			Ok(devices) => devices,
			Err(error) if cameras.is_empty() => return Err(convert(&error, false)),
			Err(error) => {
				tracing::warn!(error = %error.message, "could not list scanners");
				Vec::new()
			}
		};
		devices.extend(cameras);
		Ok(devices.into_iter().map(info).collect())
	}

	fn start(&self, scanner: &str, settings: ScanSettings, on_event: Box<dyn FnMut(ScanEvent) + Send>) {
		// Shared with pagescan's callback, so a scan pagescan refuses can still report its end.
		let on_event = Arc::new(Mutex::new(on_event));
		let (sink, current) = (Arc::clone(&on_event), Arc::clone(&self.current));
		// Streamed: each page is handed over by value and pagescan keeps none of them.
		let started = pagescan::start_scan(&options(scanner, settings), move |_, event| {
			let event = match event {
				PagescanEvent::Page { image, .. } => ScanEvent::Page(image),
				PagescanEvent::Done(outcome) => {
					let cancelled = current.lock().unwrap().cancelled;
					let error = outcome.error.map(|error| convert(&error, cancelled));
					ScanEvent::Done(ScanSummary { pages: outcome.delivered, error })
				}
				_ => return,
			};
			(sink.lock().unwrap())(event);
		});
		match started {
			Ok(handle) => {
				let mut current = self.current.lock().unwrap();
				// A Stop pressed since `prepare`, before there was a scan to stop.
				if current.cancelled {
					handle.cancel();
				}
				current.handle = Some(handle);
			}
			Err(error) => {
				let error = convert(&error, false);
				(on_event.lock().unwrap())(ScanEvent::Done(ScanSummary { pages: 0, error: Some(error) }));
			}
		}
	}

	fn cancel(&self) {
		let mut current = self.current.lock().unwrap();
		current.cancelled = true;
		if let Some(handle) = &current.handle {
			handle.cancel();
		}
	}

	fn prepare(&self) {
		*self.current.lock().unwrap() = Current::default();
	}

	fn close(&self) {
		pagescan::close_cameras();
	}

	fn events_on_main_thread(&self) -> bool {
		cfg!(target_os = "macos")
	}
}

fn options(scanner: &str, settings: ScanSettings) -> ScanOptions {
	let mut options = ScanOptions::new(scanner);
	options.source = match settings.source {
		Source::Flatbed => SourceChoice::Flatbed,
		Source::Feeder | Source::FeederDuplex => SourceChoice::Feeder,
		Source::Camera => SourceChoice::Auto,
	};
	options.duplex = settings.source == Source::FeederDuplex;
	options.dpi = settings.dpi;
	options.color = match settings.color {
		ColorMode::Gray => PagescanColorMode::Gray,
		ColorMode::Color => PagescanColorMode::Color,
	};
	options.timeout = TIMEOUT;
	options
}

fn info(device: pagescan::Device) -> ScannerInfo {
	let mut sources = Vec::new();
	if device.sources.iter().any(|source| source.kind == SourceKind::Flatbed) {
		sources.push(Source::Flatbed);
	}
	if device.sources.iter().any(|source| source.kind == SourceKind::Feeder) {
		sources.push(Source::Feeder);
	}
	if device.sources.iter().any(|source| source.kind == SourceKind::Feeder && source.duplex) {
		sources.push(Source::FeederDuplex);
	}
	if device.sources.iter().any(|source| source.kind == SourceKind::Camera) {
		sources.push(Source::Camera);
	}
	ScannerInfo { id: device.id, name: device.name, sources, problem: device.error }
}

/// `cancelled` says Paperback asked the scan to stop, so whatever error it ended with is taken as that stop: a driver may report its own error for a scan cut short.
fn convert(error: &PagescanError, cancelled: bool) -> ScanError {
	let kind = match error.kind {
		PagescanErrorKind::SaneMissing => ErrorKind::SaneMissing,
		PagescanErrorKind::Cancelled => ErrorKind::Cancelled,
		_ if cancelled => ErrorKind::Cancelled,
		PagescanErrorKind::NotFound => ErrorKind::NotFound,
		// An empty or jammed feeder, among others, is told in pagescan's own message.
		_ => ErrorKind::Other,
	};
	ScanError { kind, message: error.message.clone() }
}

#[cfg(test)]
mod tests {
	use pagescan::{Device, Source as PagescanSource};

	use super::*;

	fn device(sources: &[(SourceKind, bool)]) -> Device {
		Device::new(
			"id",
			"Scanner",
			sources.iter().map(|(kind, duplex)| PagescanSource::new("x", *kind, *duplex)).collect(),
		)
	}

	#[test]
	fn a_two_sided_feeder_offers_both_feeder_choices() {
		let info = info(device(&[(SourceKind::Flatbed, false), (SourceKind::Feeder, true)]));
		assert_eq!(info.sources, vec![Source::Flatbed, Source::Feeder, Source::FeederDuplex]);
	}

	#[test]
	fn a_camera_offers_itself_and_scans_from_its_own_source() {
		assert_eq!(info(device(&[(SourceKind::Camera, false)])).sources, vec![Source::Camera]);
		let options = options("camera:x", ScanSettings { source: Source::Camera, ..ScanSettings::default() });
		assert_eq!((options.source, options.duplex), (SourceChoice::Auto, false));
	}

	#[test]
	fn a_flatbed_only_scanner_offers_only_the_flatbed() {
		assert_eq!(info(device(&[(SourceKind::Flatbed, false)])).sources, vec![Source::Flatbed]);
	}

	#[test]
	fn settings_become_pagescan_options() {
		let settings = ScanSettings { source: Source::FeederDuplex, dpi: 200, color: ColorMode::Gray };
		let options = options("dev", settings);
		assert_eq!(options.device, "dev");
		assert_eq!(options.source, SourceChoice::Feeder);
		assert!(options.duplex);
		assert_eq!(options.dpi, 200);
		assert_eq!(options.color, PagescanColorMode::Gray);
		let flatbed = options_for(Source::Flatbed);
		assert_eq!(flatbed.source, SourceChoice::Flatbed);
		assert!(!flatbed.duplex);
	}

	fn options_for(source: Source) -> ScanOptions {
		options("dev", ScanSettings { source, ..ScanSettings::default() })
	}

	#[test]
	fn missing_sane_keeps_its_kind_and_a_cancel_is_recognized() {
		let missing = PagescanError::new("no sane").with_kind(PagescanErrorKind::SaneMissing);
		assert_eq!(convert(&missing, false).kind, ErrorKind::SaneMissing);
		let stopped = PagescanError::new("The scan was cancelled.").with_kind(PagescanErrorKind::Cancelled);
		assert_eq!(convert(&stopped, false).kind, ErrorKind::Cancelled);
		let after_stop = PagescanError::new("The device is busy.");
		assert_eq!(convert(&after_stop, true).kind, ErrorKind::Cancelled);
		assert_eq!(convert(&after_stop, false).kind, ErrorKind::Other);
		let jammed = PagescanError::new("Paper jam.").with_kind(PagescanErrorKind::FeederJam);
		assert_eq!(convert(&jammed, false).kind, ErrorKind::Other);
		let moved = PagescanError::new("The scanner was not found.").with_kind(PagescanErrorKind::NotFound);
		assert_eq!(convert(&moved, false).kind, ErrorKind::NotFound);
		assert_eq!(convert(&moved, true).kind, ErrorKind::Cancelled);
	}
}

/// These run only with `PAPERBACK_SANE_TEST=1` on Linux, with SANE installed and `SANE_CONFIG_DIR` pointing at a `dll.conf` that lists `test`, as the Linux CI job sets up. SANE's test scanner has a flatbed and a 10-sheet feeder.
#[cfg(all(test, target_os = "linux"))]
mod sane_test_backend {
	use std::{env, sync::PoisonError};

	use super::*;
	use crate::scanning::scanner::{DynamicImage, scan_blocking};

	/// Held by each test that scans, since pagescan refuses a scan while another one runs.
	static SCANNING: Mutex<()> = Mutex::new(());

	fn enabled() -> bool {
		env::var_os("PAPERBACK_SANE_TEST").is_some()
	}

	fn settings(source: Source) -> ScanSettings {
		ScanSettings { source, dpi: 150, color: ColorMode::Gray }
	}

	#[test]
	fn the_test_scanner_is_listed_with_its_flatbed_and_feeder() {
		if !enabled() {
			return;
		}
		let scanners = SystemScanner::new().list().unwrap();
		let test = scanners.iter().find(|info| info.id == "test:0").expect("SANE's test scanner is listed");
		assert_eq!(test.sources, vec![Source::Flatbed, Source::Feeder]);
	}

	#[test]
	fn a_flatbed_scan_gives_one_gray_page_and_a_feeder_scan_every_sheet() {
		if !enabled() {
			return;
		}
		let _turn = SCANNING.lock().unwrap_or_else(PoisonError::into_inner);
		let scanner = SystemScanner::new();
		let mut widths = Vec::new();
		let summary =
			scan_blocking(&scanner, "test:0", settings(Source::Flatbed), &mut |page| widths.push(page.width()));
		assert!(summary.error.is_none(), "{:?}", summary.error);
		assert_eq!(summary.pages, 1);
		assert_eq!(widths.len(), 1);
		let mut pages = 0;
		let summary = scan_blocking(&scanner, "test:0", settings(Source::Feeder), &mut |page| {
			assert!(matches!(page, DynamicImage::ImageLuma8(_)));
			pages += 1;
		});
		assert!(summary.error.is_none(), "{:?}", summary.error);
		assert_eq!((summary.pages, pages), (10, 10));
	}

	#[test]
	fn a_stop_pressed_before_the_scan_starts_reaches_it() {
		if !enabled() {
			return;
		}
		let _turn = SCANNING.lock().unwrap_or_else(PoisonError::into_inner);
		let scanner = SystemScanner::new();
		scanner.prepare();
		scanner.cancel();
		let summary = scan_blocking(&scanner, "test:0", settings(Source::Feeder), &mut |_| {});
		assert_eq!(summary.error.map(|error| error.kind), Some(ErrorKind::Cancelled));
		assert!(summary.pages < 10, "the whole feeder was scanned after a Stop");
		scanner.prepare();
		let summary = scan_blocking(&scanner, "test:0", settings(Source::Flatbed), &mut |_| {});
		assert!(summary.error.is_none(), "a Stop meant for the last scan reached this one: {:?}", summary.error);
	}
}
