//! What Paperback shares with its 32-bit `paperback-tts32` speech helper: the wire protocol, and SAPI 5, which both speak with.

pub mod protocol;
#[cfg(windows)]
pub mod sapi5;
