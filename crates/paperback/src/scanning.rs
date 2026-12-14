//! File > Scan document, apart from its windows: the scanners, which scanner and settings were used last, what to do with each scanned page, and what to tell the reader about it. The dialog and the run itself are in `ui::scan_session`.

pub mod export;
pub mod messages;
pub mod pages;
pub mod remembered;
pub mod scanner;
pub mod store;
