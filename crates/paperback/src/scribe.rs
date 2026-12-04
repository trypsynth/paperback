//! Scribe for Documents in the desktop app: one sign-in for the whole app, kept in the system's own store for secrets: Credential Manager on Windows, the Keychain on macOS.

use std::sync::{Arc, LazyLock};

use paperback_core::scribe::{Scribe, TokenStore};

use crate::translation_manager::TranslationManager;

#[cfg(target_os = "windows")]
mod credential_manager;
#[cfg(target_os = "macos")]
mod keychain;

static SCRIBE: LazyLock<Arc<Scribe>> = LazyLock::new(|| {
	let language = TranslationManager::instance().lock().unwrap().current_language().replace('_', "-");
	Arc::new(Scribe::new(store(), &language))
});

pub fn shared() -> Arc<Scribe> {
	Arc::clone(&SCRIBE)
}

#[cfg(target_os = "windows")]
fn store() -> Box<dyn TokenStore> {
	Box::new(credential_manager::CredentialStore)
}

#[cfg(target_os = "macos")]
fn store() -> Box<dyn TokenStore> {
	Box::new(keychain::KeychainStore::new())
}
