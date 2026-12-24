//! Client for the 32-bit `paperback-tts32.exe` helper process hosting SAPI 4 and 32-bit SAPI 5 voices.

use std::{
	env,
	io::{BufReader, BufWriter},
	os::windows::process::CommandExt,
	path::{Path, PathBuf},
	process::{Child, ChildStdin, Command, Stdio},
	sync::{
		Mutex, PoisonError, TryLockError,
		mpsc::{self, Receiver, RecvTimeoutError},
	},
	thread,
	time::Duration,
};

use anyhow::{Context, Error, Result, bail, ensure};
use paperback_core::speech::{AudioChunk, SpeechRequest, Synthesis, Voice, WholeSynthesis, WordBoundary};
pub use paperback_tts32::protocol::EngineKind;
use paperback_tts32::protocol::{AudioPayload, Request, Response, VoiceInfo, read_response, write_request};

/// Windows `CREATE_NO_WINDOW`: prevents a console window from flashing when spawning the helper.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const HELPER_EXE: &str = "paperback-tts32.exe";
/// Voices are listed on the UI thread, so a helper that hangs over it is given up on sooner.
const LIST_TIMEOUT: Duration = Duration::from_secs(10);
/// For one piece of a paragraph. The helper gives up on a stalled SAPI 4 voice by itself well before this.
const SPEAK_TIMEOUT: Duration = Duration::from_secs(60);
/// How much text is sent at a time, in chars. At the slowest rate this is still well under the helper's limit on one answer's audio, and few paragraphs are longer.
const PIECE_CHARS: usize = 1000;

static HELPER: Mutex<Option<HelperProcess>> = Mutex::new(None);
static VOICES: Mutex<VoiceCache> = Mutex::new(VoiceCache::new());

/// The voices each engine listed, or why it couldn't, so a setup that hangs is only waited for once.
struct VoiceCache {
	sapi4: Option<Result<Vec<Voice>, String>>,
	sapi5: Option<Result<Vec<Voice>, String>>,
}

impl VoiceCache {
	const fn new() -> Self {
		Self { sapi4: None, sapi5: None }
	}

	/// What `engine` listed before, or else what `list` returns now.
	fn get(&mut self, engine: EngineKind, list: impl FnOnce() -> Result<Vec<Voice>>) -> Result<Vec<Voice>> {
		let slot = match engine {
			EngineKind::Sapi4 => &mut self.sapi4,
			EngineKind::Sapi5 => &mut self.sapi5,
		};
		slot.get_or_insert_with(|| list().map_err(|error| format!("{error:#}"))).clone().map_err(Error::msg)
	}
}

struct HelperProcess {
	child: Child,
	stdin: BufWriter<ChildStdin>,
	responses: Receiver<Result<Response>>,
	/// The SAPI 4 voice it has loaded, empty for the default one.
	sapi4_voice: Option<String>,
}

impl HelperProcess {
	fn spawn() -> Result<Self> {
		let path = find_helper_exe()?;
		let mut child = Command::new(&path)
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::null())
			.creation_flags(CREATE_NO_WINDOW)
			.spawn()
			.with_context(|| format!("starting speech helper at {}", path.display()))?;
		let stdin = BufWriter::new(child.stdin.take().context("missing helper stdin")?);
		let mut stdout = BufReader::new(child.stdout.take().context("missing helper stdout")?);
		let (sender, responses) = mpsc::channel();
		// A pipe can't be read with a deadline, so a thread reads it, until the helper ends.
		thread::spawn(move || {
			loop {
				let response = read_response(&mut stdout);
				let ended = response.is_err();
				if sender.send(response).is_err() || ended {
					break;
				}
			}
		});
		Ok(Self { child, stdin, responses, sapi4_voice: None })
	}

	fn has_exited(&mut self) -> bool {
		!matches!(self.child.try_wait(), Ok(None))
	}

	/// Whether `request` would make it unload one SAPI 4 voice for another. `ViaVoice` corrupts the heap as it unloads, which soon crashes the helper, so another voice gets a helper of its own instead.
	fn must_unload_for(&self, request: &Request) -> bool {
		matches!(request, Request::Synthesize { engine: EngineKind::Sapi4, voice, .. }
			if self.sapi4_voice.as_ref().is_some_and(|loaded| loaded != voice.as_deref().unwrap_or_default()))
	}

	fn call(&mut self, request: &Request) -> Result<Response> {
		if let Request::Synthesize { engine: EngineKind::Sapi4, voice, .. } = request {
			self.sapi4_voice = Some(voice.clone().unwrap_or_default());
		}
		write_request(&mut self.stdin, request)?;
		let timeout = match request {
			Request::ListVoices(_) => LIST_TIMEOUT,
			Request::Synthesize { .. } => SPEAK_TIMEOUT,
		};
		self.responses.recv_timeout(timeout).map_err(|error| match error {
			RecvTimeoutError::Timeout => anyhow::anyhow!("the speech helper stopped responding"),
			RecvTimeoutError::Disconnected => anyhow::anyhow!("the speech helper has ended"),
		})?
	}
}

impl Drop for HelperProcess {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

/// The voices of `engine` in the 32-bit helper, listed once and remembered, even if listing fails, until [`forget_voices`]. Reading asks for them on the UI thread whenever it starts or skips.
pub fn list_voices(engine: EngineKind) -> Result<Vec<Voice>> {
	VOICES.lock().unwrap_or_else(PoisonError::into_inner).get(engine, || list_voices_now(engine))
}

/// Lists the voices afresh the next time they're asked for, so ones installed since are found.
pub fn forget_voices() {
	*VOICES.lock().unwrap_or_else(PoisonError::into_inner) = VoiceCache::new();
}

/// While the helper is busy speaking, a helper of its own lists them rather than keeping the window waiting.
fn list_voices_now(engine: EngineKind) -> Result<Vec<Voice>> {
	let request = Request::ListVoices(engine);
	let response = match HELPER.try_lock() {
		Ok(mut helper) => call(&mut helper, &request),
		Err(TryLockError::Poisoned(poisoned)) => call(&mut poisoned.into_inner(), &request),
		Err(TryLockError::WouldBlock) => HelperProcess::spawn()?.call(&request),
	}?;
	match response {
		Response::Voices(voices) => Ok(voices.into_iter().map(voice).collect()),
		Response::Error(message) => bail!("{message}"),
		Response::Audio(_) => bail!("unexpected audio response to voice list request"),
	}
}

/// Synthesizes `request` using `engine` in the 32-bit helper.
pub fn synthesize(engine: EngineKind, request: &SpeechRequest) -> Result<Box<dyn Synthesis>> {
	let mut spoken = AudioPayload { sample_rate: 0, words: Vec::new(), samples: Vec::new() };
	for (offset, text) in pieces(&request.text) {
		let request = Request::Synthesize {
			engine,
			voice: request.voice.clone(),
			text: text.to_owned(),
			rate_percent: request.rate_percent,
			pitch_percent: request.pitch_percent,
		};
		let response = call(&mut HELPER.lock().unwrap_or_else(PoisonError::into_inner), &request)?;
		match response {
			Response::Audio(audio) => append(&mut spoken, audio, offset)?,
			Response::Error(message) => bail!("{message}"),
			Response::Voices(_) => bail!("unexpected voice list response to synthesize request"),
		}
	}
	Ok(whole(spoken))
}

pub fn voice(voice: VoiceInfo) -> Voice {
	Voice { id: voice.id, name: voice.name, language: voice.language }
}

pub fn whole(audio: AudioPayload) -> Box<dyn Synthesis> {
	let words = audio
		.words
		.into_iter()
		.map(|word| WordBoundary {
			sample: word.sample as usize,
			text_offset: word.text_offset as usize,
			text_len: word.text_len as usize,
		})
		.collect();
	Box::new(WholeSynthesis::new(audio.sample_rate, AudioChunk { samples: audio.samples, words }))
}

/// Adds the audio of the piece of text that starts at the char `offset` to what's been spoken before it.
fn append(spoken: &mut AudioPayload, piece: AudioPayload, offset: usize) -> Result<()> {
	// A piece with nothing to say may not know the voice's rate.
	if spoken.samples.is_empty() {
		spoken.sample_rate = piece.sample_rate;
	} else if piece.samples.is_empty() {
		return Ok(());
	}
	ensure!(spoken.sample_rate == piece.sample_rate, "the voice changed its sample rate within a paragraph");
	let (start, offset) = (u32::try_from(spoken.samples.len())?, u32::try_from(offset)?);
	spoken.words.extend(piece.words.into_iter().map(|mut word| {
		word.sample = word.sample.saturating_add(start);
		word.text_offset = word.text_offset.saturating_add(offset);
		word
	}));
	spoken.samples.extend(piece.samples);
	Ok(())
}

/// `text` in pieces of at most [`PIECE_CHARS`], each with the char it starts at. They end after a sentence if one ends in time, else after a word.
fn pieces(text: &str) -> Vec<(usize, &str)> {
	let mut pieces = Vec::new();
	let (mut rest, mut offset) = (text, 0);
	while let Some((limit, _)) = rest.char_indices().nth(PIECE_CHARS) {
		let (mut sentence, mut word, mut previous) = (None, None, ' ');
		for (at, c) in rest[..limit].char_indices() {
			let end = at + c.len_utf8();
			if c.is_whitespace() {
				word = Some(end);
				if matches!(previous, '.' | '!' | '?' | '\u{2026}') {
					sentence = word;
				}
			} else if matches!(c, '\u{3002}' | '\u{ff01}' | '\u{ff1f}') {
				// Chinese and Japanese sentences end without a space.
				sentence = Some(end);
			}
			previous = c;
		}
		let (piece, after) = rest.split_at(sentence.or(word).unwrap_or(limit));
		pieces.push((offset, piece));
		offset += piece.chars().count();
		rest = after;
	}
	pieces.push((offset, rest));
	pieces
}

/// Sends `request` to the helper in `slot`, starting one if there's none, if it has ended since it was last used, such as when a synthesizer crashed it, or if it has another SAPI 4 voice loaded.
fn call(slot: &mut Option<HelperProcess>, request: &Request) -> Result<Response> {
	if slot.as_mut().is_some_and(|helper| helper.has_exited() || helper.must_unload_for(request)) {
		*slot = None;
	}
	let helper = match slot {
		Some(helper) => helper,
		None => slot.insert(HelperProcess::spawn()?),
	};
	let response = helper.call(request);
	if response.is_err() {
		// It crashed or hung, so the next call starts another.
		*slot = None;
	}
	response
}

/// Locates `paperback-tts32.exe` next to the running binary, or in the cargo `target/i686-pc-windows-msvc` directory during development.
fn find_helper_exe() -> Result<PathBuf> {
	let exe = env::current_exe().context("locating Paperback executable")?;
	let dir = exe.parent().context("Paperback executable has no parent directory")?;
	// Building the whole workspace leaves a 64-bit helper next to Paperback, which can't load 32-bit voices, so in development the 32-bit build comes first.
	if let Some(dev_path) = dev_helper_path(dir) {
		return Ok(dev_path);
	}
	let alongside = dir.join(HELPER_EXE);
	if alongside.is_file() {
		return Ok(alongside);
	}
	bail!("{} was not found next to {}", HELPER_EXE, exe.display())
}

fn dev_helper_path(exe_dir: &Path) -> Option<PathBuf> {
	let target_dir = exe_dir.ancestors().find(|path| path.file_name().is_some_and(|name| name == "target"))?;
	let is_release = exe_dir.ancestors().any(|path| path.file_name().is_some_and(|name| name == "release"));
	let profiles = if is_release { ["release", "debug"] } else { ["debug", "release"] };
	profiles
		.into_iter()
		.map(|profile| target_dir.join("i686-pc-windows-msvc").join(profile).join(HELPER_EXE))
		.find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
	use paperback_tts32::protocol::SpokenWord;

	use super::*;

	#[test]
	fn a_paragraph_of_usual_length_goes_whole() {
		assert_eq!(pieces("One. Two."), [(0, "One. Two.")]);
		assert_eq!(pieces(""), [(0, "")]);
	}

	#[test]
	fn long_text_is_split_after_sentences_or_words_and_nothing_is_lost() {
		let sentences = "Caf\u{e9} number one is open. ".repeat(200);
		let words = "word ".repeat(1000);
		let unbroken = "\u{1F600}".repeat(2500);
		let japanese = "\u{672c}\u{3092}\u{8aad}\u{3080}\u{3002}".repeat(500);
		for text in [&sentences, &words, &unbroken, &japanese] {
			let pieces = pieces(text);
			assert!(pieces.len() > 1);
			assert_eq!(pieces.iter().map(|(_, piece)| *piece).collect::<String>(), *text);
			let mut expected = 0;
			for (offset, piece) in pieces {
				assert_eq!(offset, expected);
				expected += piece.chars().count();
				assert!(piece.chars().count() <= PIECE_CHARS);
			}
		}
		assert!(pieces(&sentences)[0].1.ends_with("open. "));
		assert!(pieces(&words)[0].1.ends_with("word "));
		assert!(pieces(&japanese)[0].1.ends_with('\u{3002}'));
	}

	#[test]
	fn pieces_of_audio_are_joined_with_their_words_moved_along() {
		let piece = |rate, samples: usize| AudioPayload {
			sample_rate: rate,
			words: (samples > 0).then_some(SpokenWord { sample: 1, text_offset: 2, text_len: 3 }).into_iter().collect(),
			samples: vec![7; samples],
		};
		let mut spoken = piece(0, 0);
		append(&mut spoken, piece(22_050, 0), 0).unwrap();
		append(&mut spoken, piece(8000, 10), 100).unwrap();
		append(&mut spoken, piece(22_050, 0), 150).unwrap();
		append(&mut spoken, piece(8000, 5), 200).unwrap();
		assert_eq!((spoken.sample_rate, spoken.samples.len()), (8000, 15));
		assert_eq!(
			spoken.words.iter().map(|word| (word.sample, word.text_offset)).collect::<Vec<_>>(),
			[(1, 102), (11, 202)]
		);
		assert!(append(&mut spoken, piece(11_025, 5), 300).is_err());
	}

	#[test]
	fn voices_are_listed_once_for_each_engine_even_if_that_fails() {
		let mut cache = VoiceCache::new();
		let sam = Voice { id: "sam".into(), name: "Sam".into(), language: "en-US".into() };
		assert_eq!(cache.get(EngineKind::Sapi4, || Ok(vec![sam.clone()])).unwrap(), vec![sam.clone()]);
		assert_eq!(cache.get(EngineKind::Sapi4, || panic!("listed again")).unwrap(), vec![sam]);
		assert!(cache.get(EngineKind::Sapi5, || bail!("it hung")).is_err());
		let error = cache.get(EngineKind::Sapi5, || panic!("tried again")).unwrap_err();
		assert_eq!(error.to_string(), "it hung");
	}

	/// Needs the 32-bit helper to have been built, which a plain `cargo test` doesn't do.
	#[test]
	fn a_helper_that_died_is_replaced() {
		if find_helper_exe().is_err() {
			return;
		}
		let request = Request::ListVoices(EngineKind::Sapi5);
		let mut slot = None;
		call(&mut slot, &request).unwrap();
		let first = slot.as_mut().unwrap();
		let id = first.child.id();
		first.child.kill().unwrap();
		first.child.wait().unwrap();
		call(&mut slot, &request).unwrap();
		assert_ne!(slot.as_ref().unwrap().child.id(), id);
	}

	/// Needs the 32-bit helper to have been built, which a plain `cargo test` doesn't do.
	#[test]
	fn another_sapi4_voice_gets_another_helper() {
		if find_helper_exe().is_err() {
			return;
		}
		// Voices that aren't installed, so nothing is spoken.
		let speak = |engine, voice: &str| Request::Synthesize {
			engine,
			voice: Some(voice.into()),
			text: "Hi.".into(),
			rate_percent: 50,
			pitch_percent: 50,
		};
		let mut slot = None;
		let mut helper_for = |request| {
			call(&mut slot, &request).unwrap();
			slot.as_ref().unwrap().child.id()
		};
		let first = helper_for(speak(EngineKind::Sapi4, "one"));
		assert_eq!(helper_for(speak(EngineKind::Sapi4, "one")), first);
		assert_eq!(helper_for(speak(EngineKind::Sapi5, "other")), first);
		assert_eq!(helper_for(Request::ListVoices(EngineKind::Sapi4)), first);
		assert_ne!(helper_for(speak(EngineKind::Sapi4, "two")), first);
	}

	/// Needs the 32-bit helper to have been built, which a plain `cargo test` doesn't do.
	#[test]
	fn voices_are_listed_while_the_helper_is_busy() {
		if find_helper_exe().is_err() {
			return;
		}
		let busy = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
		let (sender, listed) = mpsc::channel();
		thread::spawn(move || sender.send(list_voices_now(EngineKind::Sapi5).is_ok()));
		assert_eq!(listed.recv_timeout(LIST_TIMEOUT), Ok(true));
		drop(busy);
	}
}
