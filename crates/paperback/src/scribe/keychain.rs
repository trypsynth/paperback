//! The Scribe sign-in in the macOS Keychain, as a generic password that only this user's login keychain holds.

use paperback_core::scribe::TokenStore;
use security_framework::passwords::{delete_generic_password, get_generic_password, set_generic_password};

const SERVICE: &str = "Paperback";
const ACCOUNT: &str = "Scribe";

/// `errSecItemNotFound`: nothing is kept yet, or it was cleared, which isn't worth a warning.
const NOT_FOUND: i32 = -25300;

pub struct KeychainStore {
	service: &'static str,
}

impl KeychainStore {
	pub const fn new() -> Self {
		Self { service: SERVICE }
	}
}

impl TokenStore for KeychainStore {
	fn load(&self) -> Option<String> {
		match get_generic_password(self.service, ACCOUNT) {
			Ok(token) => String::from_utf8(token).ok(),
			Err(error) => {
				if error.code() != NOT_FOUND {
					tracing::warn!(%error, "couldn't read the Scribe sign-in from the Keychain");
				}
				None
			}
		}
	}

	fn save(&self, refresh_token: &str) {
		// Replaces the item when there is one already, as the server replaces the token.
		if let Err(error) = set_generic_password(self.service, ACCOUNT, refresh_token.as_bytes()) {
			tracing::warn!(%error, "couldn't keep the Scribe sign-in in the Keychain");
		}
	}

	fn clear(&self) {
		if let Err(error) = delete_generic_password(self.service, ACCOUNT)
			&& error.code() != NOT_FOUND
		{
			tracing::warn!(%error, "couldn't remove the Scribe sign-in from the Keychain");
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Writes to the login keychain, under a name of its own that it removes again, so it runs only when asked: `cargo test -p paperback keychain -- --ignored`.
	#[test]
	#[ignore = "uses the real login keychain"]
	fn a_sign_in_is_kept_replaced_and_cleared() {
		let store = KeychainStore { service: "Paperback test" };
		store.clear();
		assert_eq!(store.load(), None);
		store.save("first");
		assert_eq!(store.load().as_deref(), Some("first"));
		store.save("second");
		assert_eq!(store.load().as_deref(), Some("second"), "the server's new token replaces the old one");
		store.clear();
		assert_eq!(store.load(), None);
	}
}
