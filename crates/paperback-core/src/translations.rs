//! The core's own strings on the phones, such as a page's "[Image only…]" line, a chapter's name and the errors. The desktop app loads the catalogs these come from; the phones' apps only load their own, so the mobile build carries the catalogs in the core.

patois::embed_domain!();

/// Translates the core into `language`, a catalog's name such as `hu` or `pt_br`, as the app chose for its own strings; any case or separator, and a language without its region, finds the catalog. An unknown language leaves the core in English.
#[uniffi::export]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI hands strings over by value")]
pub fn set_core_language(language: String) {
	patois::set_default_domain(env!("CARGO_PKG_NAME"));
	patois::set_locale(&language);
}
