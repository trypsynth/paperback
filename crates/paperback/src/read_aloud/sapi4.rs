//! SAPI 4 voices, such as Microsoft Sam, Mary and Mike, `TruVoice`, and IBM `ViaVoice`, hosted by the 32-bit `paperback-tts32` helper.

use anyhow::Result;
use paperback_core::speech::{SpeechEngine, SpeechRequest, Synthesis, Voice};
use windows::{
	Win32::System::Registry::{HKEY, HKEY_CLASSES_ROOT, KEY_READ, KEY_WOW64_32KEY, RegCloseKey, RegOpenKeyExW},
	core::w,
};

use super::tts32::{self, EngineKind};

pub struct Sapi4;

/// Whether the SAPI 4 runtime is there. Windows doesn't come with it, so without it SAPI 4 isn't offered, rather than reading a whole book in silence.
pub fn is_installed() -> bool {
	let mut key = HKEY::default();
	// The runtime's list of voices, which only 32-bit programs see registered.
	let enumerator = w!("CLSID\\{D67C0280-C743-11CD-80E5-00AA003E4B50}\\InprocServer32");
	unsafe {
		let found =
			RegOpenKeyExW(HKEY_CLASSES_ROOT, enumerator, None, KEY_READ | KEY_WOW64_32KEY, &raw mut key).is_ok();
		if found {
			let _ = RegCloseKey(key);
		}
		found
	}
}

impl SpeechEngine for Sapi4 {
	fn id(&self) -> &'static str {
		"sapi4"
	}

	fn voices(&self) -> Result<Vec<Voice>> {
		tts32::list_voices(EngineKind::Sapi4)
	}

	fn synthesize(&self, request: &SpeechRequest) -> Result<Box<dyn Synthesis>> {
		tts32::synthesize(EngineKind::Sapi4, request)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Exercises SAPI 4 synthesis through the 32-bit helper when at least one SAPI 4 voice is installed.
	#[test]
	fn sapi4_speaks_a_paragraph_with_monotonic_words() {
		let engine = Sapi4;
		let Ok(voices) = engine.voices() else { return };
		let Some(voice) = voices.first() else { return };
		let request = SpeechRequest {
			text: "Hello there, wide world.".into(),
			voice: Some(voice.id.clone()),
			rate_percent: 50,
			pitch_percent: 50,
		};
		let mut synthesis = engine.synthesize(&request).unwrap();
		let chunk = synthesis.next_chunk().unwrap().unwrap();
		assert!(
			chunk.samples.len() > usize::try_from(synthesis.sample_rate()).unwrap() / 2,
			"under half a second from {}",
			voice.name
		);
		assert!(chunk.words.windows(2).all(|pair| pair[0].sample <= pair[1].sample), "{:?}", chunk.words);
	}

	/// `TruVoice` and `ViaVoice` don't stamp words with where they are, so without correcting for it several words start at once, in `ViaVoice`'s case from the second paragraph on.
	#[test]
	fn words_start_one_after_another() {
		let engine = Sapi4;
		let Ok(voices) = engine.voices() else { return };
		for name in ["TruVoice", "Microsoft", "ViaVoice"] {
			let Some(voice) = voices.iter().find(|voice| voice.name.contains(name)) else { continue };
			let request = SpeechRequest {
				text: "Hello there, wide world.".into(),
				voice: Some(voice.id.clone()),
				rate_percent: 50,
				pitch_percent: 50,
			};
			for paragraph in 1..=2 {
				let mut synthesis = engine.synthesize(&request).unwrap();
				let chunk = synthesis.next_chunk().unwrap().unwrap();
				let words = chunk.words;
				let offsets: Vec<usize> = words.iter().map(|word| word.text_offset).collect();
				assert_eq!(offsets, [0, 6, 13, 18], "{}", voice.name);
				assert!(words.windows(2).all(|pair| pair[0].sample < pair[1].sample), "{}: {words:?}", voice.name);
				let last = words[3].sample;
				assert!(last > chunk.samples.len() / 2, "{} paragraph {paragraph}: {words:?}", voice.name);
			}
		}
	}
}
