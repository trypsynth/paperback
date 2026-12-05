//! The TLS crypto behind downloads and Scribe: aws-lc-rs, which prefers a post-quantum key exchange (X25519MLKEM768) with servers that offer one, so traffic recorded now can't be decrypted later by a quantum computer.

use std::sync::Arc;

use rustls::crypto::{CryptoProvider, aws_lc_rs};

/// The provider every Paperback TLS connection uses.
#[must_use]
pub fn provider() -> Arc<CryptoProvider> {
	Arc::new(aws_lc_rs::default_provider())
}

/// Makes `provider` rustls's process-wide default, for clients that take it rather than one passed in, as Scribe's do. Already set is fine: it's this same provider.
pub fn install_default() {
	let _ = aws_lc_rs::default_provider().install_default();
}

#[cfg(test)]
mod tests {
	use rustls::NamedGroup;

	use super::*;

	#[test]
	fn the_post_quantum_key_exchange_is_offered_first() {
		let groups: Vec<NamedGroup> = provider().kx_groups.iter().map(|group| group.name()).collect();
		assert_eq!(groups.first(), Some(&NamedGroup::X25519MLKEM768), "{groups:?}");
	}
}
