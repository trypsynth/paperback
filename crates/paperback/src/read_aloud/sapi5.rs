//! SAPI 5 voices, such as those of Eloquence, Vocalizer or Mikropuhe.
//!
//! 64-bit voices run in-process; 32-bit-only voices are listed and spoken through the `paperback-tts32` helper.

use std::collections::HashSet;

use anyhow::Result;
use paperback_core::speech::{SpeechEngine, SpeechRequest, Synthesis, Voice};
use paperback_tts32::sapi5::{has_voice, list_voices, synthesize};

use super::tts32::{self, EngineKind};

pub struct Sapi5;

impl SpeechEngine for Sapi5 {
	fn id(&self) -> &'static str {
		"sapi5"
	}

	fn voices(&self) -> Result<Vec<Voice>> {
		let mut voices: Vec<Voice> = list_voices()?.into_iter().map(tts32::voice).collect();
		let mut seen: HashSet<String> = voices.iter().map(|voice| voice.id.to_ascii_lowercase()).collect();
		match tts32::list_voices(EngineKind::Sapi5) {
			Ok(voices_32) => {
				voices.extend(voices_32.into_iter().filter(|voice| seen.insert(voice.id.to_ascii_lowercase())));
			}
			Err(error) => tracing::warn!(%error, "read aloud: couldn't list 32-bit SAPI 5 voices"),
		}
		Ok(voices)
	}

	fn synthesize(&self, request: &SpeechRequest) -> Result<Box<dyn Synthesis>> {
		let voice = request.voice.as_deref();
		if voice.is_some_and(|id| !has_voice(id)) {
			return tts32::synthesize(EngineKind::Sapi5, request);
		}
		synthesize(voice, &request.text, request.rate_percent, request.pitch_percent).map(tts32::whole).or_else(
			|error| {
				// A voice can be listed for both and only work in one, since the current user's voices aren't kept apart.
				tracing::debug!(%error, "read aloud: a SAPI 5 voice failed in this process, so the 32-bit helper tries it");
				tts32::synthesize(EngineKind::Sapi5, request).map_err(|_| error)
			},
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Uses a Microsoft voice, since some others never send word boundaries and the default can be one of them. Needs a 64-bit Microsoft SAPI voice, which a build server may not have.
	#[test]
	fn a_paragraph_is_spoken_with_its_words_in_place() {
		let engine = Sapi5;
		let voices = engine.voices().expect("listing voices");
		let Some(voice) = voices.iter().find(|voice| voice.name.starts_with("Microsoft")) else {
			return;
		};
		let text = "Hello there, wide world.";
		for pitch in [50, 80] {
			let request = SpeechRequest {
				text: text.into(),
				voice: Some(voice.id.clone()),
				rate_percent: 50,
				pitch_percent: pitch,
			};
			let mut synthesis = engine.synthesize(&request).unwrap();
			let chunk = synthesis.next_chunk().unwrap().unwrap();
			assert!(
				chunk.samples.len() > usize::try_from(synthesis.sample_rate()).unwrap() / 2,
				"under half a second at pitch {pitch}"
			);
			let offsets: Vec<usize> = chunk.words.iter().map(|word| word.text_offset).collect();
			assert_eq!(offsets, [0, 6, 13, 18], "{} at pitch {pitch}: {:?}", voice.name, chunk.words);
		}
	}

	#[test]
	fn merged_sapi5_voices_are_unique_and_32bit_only_voices_speak() {
		let engine = Sapi5;
		let voices = engine.voices().expect("listing merged SAPI 5 voices");
		let mut seen = HashSet::new();
		for voice in &voices {
			assert!(seen.insert(voice.id.to_ascii_lowercase()), "duplicate SAPI 5 voice id: {}", voice.id);
		}
		if let Some(voice_32) = voices.iter().find(|voice| !has_voice(&voice.id)) {
			let request = SpeechRequest {
				text: "Hello from 32-bit SAPI 5.".into(),
				voice: Some(voice_32.id.clone()),
				rate_percent: 50,
				pitch_percent: 50,
			};
			let mut synthesis = engine.synthesize(&request).unwrap();
			let chunk = synthesis.next_chunk().unwrap().unwrap();
			assert!(!chunk.samples.is_empty(), "empty audio from 32-bit voice {}", voice_32.name);
		}
	}
}
