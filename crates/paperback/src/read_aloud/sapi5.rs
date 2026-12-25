//! SAPI 5 voices, such as those of Eloquence, Vocalizer or Mikropuhe.
//!
//! 64-bit voices run in-process; 32-bit voices are listed and spoken through the `paperback-tts32` helper.

use anyhow::Result;
use paperback_core::speech::{SpeechEngine, SpeechRequest, Synthesis, Voice};
use paperback_tts32::sapi5::{list_voices, synthesize};
use patois::t;

use super::{
	ID_PREFIX_32_BIT,
	tts32::{self, EngineKind},
};

/// The current user's voices are registered once, for programs of either bitness, unlike those installed for everyone.
const CURRENT_USER: &str = "HKEY_CURRENT_USER\\";

pub struct Sapi5;

impl SpeechEngine for Sapi5 {
	fn id(&self) -> &'static str {
		"sapi5"
	}

	fn voices(&self) -> Result<Vec<Voice>> {
		let voices_64 = list_voices()?.into_iter().map(tts32::voice).collect();
		let voices_32 = tts32::list_voices(EngineKind::Sapi5).unwrap_or_else(|error| {
			tracing::warn!(%error, "read aloud: couldn't list 32-bit SAPI 5 voices");
			Vec::new()
		});
		Ok(merge(voices_64, voices_32))
	}

	fn synthesize(&self, request: &SpeechRequest) -> Result<Box<dyn Synthesis>> {
		let voice = request.voice.as_deref();
		if let Some(id) = voice.and_then(|id| id.strip_prefix(ID_PREFIX_32_BIT)) {
			let request = SpeechRequest { voice: Some(id.to_owned()), ..request.clone() };
			return tts32::synthesize(EngineKind::Sapi5, &request);
		}
		synthesize(voice, &request.text, request.rate_percent, request.pitch_percent).map(tts32::whole).or_else(
			|error| {
				// The current user's voices are listed whichever bitness they work in.
				tracing::debug!(%error, "read aloud: a SAPI 5 voice failed in this process, so the 32-bit helper tries it");
				tts32::synthesize(EngineKind::Sapi5, request).map_err(|_| error)
			},
		)
	}
}

/// Both versions of each voice, told apart by name, and by a prefix on the 32-bit one's id, since SAPI gives both the same id.
fn merge(voices_64: Vec<Voice>, voices_32: Vec<Voice>) -> Vec<Voice> {
	// TRANSLATORS: The 64-bit version of a voice, in the list of voices on the Audio tab of Settings; %s is the voice's name
	let label_64 = t("%s (64-bit)");
	// TRANSLATORS: The 32-bit version of a voice, in the list of voices on the Audio tab of Settings; %s is the voice's name
	let label_32 = t("%s (32-bit)");
	let is_shared = |voice: &Voice| voice.id.starts_with(CURRENT_USER);
	let voices_64 = voices_64.into_iter().map(|voice| {
		if is_shared(&voice) { voice } else { Voice { name: label_64.replacen("%s", &voice.name, 1), ..voice } }
	});
	let voices_32 = voices_32.into_iter().filter(|voice| !is_shared(voice)).map(|voice| Voice {
		id: format!("{ID_PREFIX_32_BIT}{}", voice.id),
		name: label_32.replacen("%s", &voice.name, 1),
		language: voice.language,
	});
	voices_64.chain(voices_32).collect()
}

#[cfg(test)]
mod tests {
	use std::collections::HashSet;

	use super::*;

	#[test]
	fn both_versions_of_a_voice_are_listed_and_the_current_users_once() {
		let voice = |id: &str, name: &str| Voice { id: id.into(), name: name.into(), language: "fi-FI".into() };
		let mikko = voice(r"HKEY_LOCAL_MACHINE\Tokens\Mikko", "Mikko");
		let own = voice(r"HKEY_CURRENT_USER\Tokens\Own", "Own");
		let merged = merge(vec![mikko.clone(), own.clone()], vec![mikko, own.clone()]);
		assert_eq!(
			merged,
			[
				voice(r"HKEY_LOCAL_MACHINE\Tokens\Mikko", "Mikko (64-bit)"),
				own,
				voice(r"32-bit:HKEY_LOCAL_MACHINE\Tokens\Mikko", "Mikko (32-bit)"),
			]
		);
	}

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
	fn merged_sapi5_voices_are_unique_and_32bit_voices_speak() {
		let engine = Sapi5;
		let voices = engine.voices().expect("listing merged SAPI 5 voices");
		let mut seen = HashSet::new();
		for voice in &voices {
			assert!(seen.insert(voice.id.to_ascii_lowercase()), "duplicate SAPI 5 voice id: {}", voice.id);
		}
		if let Some(voice_32) = voices.iter().find(|voice| voice.id.starts_with(ID_PREFIX_32_BIT)) {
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
