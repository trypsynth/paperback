//! The Audio tab: playing audio books and narration, and the voice that reads aloud.

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use paperback_core::{
	config::{ConfigManager, DocumentSpeech},
	speech::{SpeechRule, Voice},
};
use patois::t;
use wxdragon::prelude::*;

use super::{
	super::link_spin_label, Changed, OPTION_PADDING, labeled_choice, labeled_row,
	speech_dictionary::show_speech_dictionary,
};
use crate::{
	read_aloud::{self, version_64_bit},
	ui::bookmark_sounds::BookmarkSoundMode,
};

/// Indexed by the seek amount choice's selection and also stepped through by `audio::handle_change_seek_amount`, so it must match the choices in the tab.
pub(crate) const AUDIO_SEEK_AMOUNTS_SECONDS: [i32; 9] = [5, 10, 30, 60, 120, 300, 600, 1800, 3600];

const DEFAULT_SEEK_AMOUNT_SECONDS: i32 = 10;

/// The id of the one engine whose voices can be installed in both a 32-bit and a 64-bit version.
const SAPI5: &str = "sapi5";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSettings {
	pub bookmark_sound_mode: BookmarkSoundMode,
	pub sync_caret_to_audio: bool,
	pub audio_seek_amount_seconds: i32,
	pub audio_seek_continues_into_next_file: bool,
	/// `None` where read aloud has no engine yet.
	pub speech: Option<SpeechSettings>,
}

impl AudioSettings {
	/// `book` is the open document, which can keep a voice of its own.
	pub fn load(config: &ConfigManager, book: Option<&str>) -> Self {
		Self {
			bookmark_sound_mode: BookmarkSoundMode::load(config),
			sync_caret_to_audio: config.get_app_bool("sync_caret_to_audio", true),
			audio_seek_amount_seconds: config.get_app_int("audio_seek_amount_seconds", DEFAULT_SEEK_AMOUNT_SECONDS),
			audio_seek_continues_into_next_file: config.get_app_bool("audio_seek_continues_into_next_file", false),
			speech: SpeechSettings::load(config, book),
		}
	}

	pub fn save(&self, config: &mut ConfigManager, book: Option<&str>) {
		self.bookmark_sound_mode.save(config);
		config.set_app_bool("sync_caret_to_audio", self.sync_caret_to_audio);
		config.set_app_int("audio_seek_amount_seconds", self.audio_seek_amount_seconds);
		config.set_app_bool("audio_seek_continues_into_next_file", self.audio_seek_continues_into_next_file);
		if let Some(speech) = &self.speech {
			speech.save(config, book);
		}
	}
}

/// The voice that reads aloud, kept for each engine since each has voices and a range of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechSettings {
	/// The speech engine, such as `onecore`.
	pub engine: String,
	/// A [`Voice::id`], or `None` for the system's default voice.
	pub voice: Option<String>,
	/// From 0 to 100, where 50 is the voice's normal.
	pub rate: i32,
	pub pitch: i32,
	pub paragraph_pause_ms: i32,
	/// Leaves 32-bit SAPI 5 voices out of the list if their 64-bit version is there.
	pub hide_32_bit_duplicates: bool,
	/// Voice, rate and pitch belong to the open book alone, rather than to every book.
	pub this_book_only: bool,
	/// The speech dictionary, which every book and voice share.
	pub rules: Vec<SpeechRule>,
}

impl SpeechSettings {
	fn load(config: &ConfigManager, book: Option<&str>) -> Option<Self> {
		let engines = read_aloud::engines();
		let stored = config.get_app_string("tts_engine", "");
		let engine = engines.iter().find(|(id, _)| *id == stored).or_else(|| engines.first())?.0.to_owned();
		let (voice_key, rate_key, pitch_key) = keys(&engine);
		let own = book.map(|path| config.get_document_speech(path)).unwrap_or_default();
		let app_voice = config.get_app_string(&voice_key, "");
		Some(Self {
			this_book_only: own.voice.is_some() || own.rate_percent.is_some() || own.pitch_percent.is_some(),
			voice: own.voice.clone().or_else(|| Some(app_voice).filter(|voice| !voice.is_empty())),
			rate: own.rate_percent.unwrap_or_else(|| config.get_app_int(&rate_key, 50)),
			pitch: own.pitch_percent.unwrap_or_else(|| config.get_app_int(&pitch_key, 50)),
			paragraph_pause_ms: config.get_app_int("tts_paragraph_pause_ms", 0),
			hide_32_bit_duplicates: config.get_app_bool("tts_hide_32_bit_duplicates", false),
			rules: config.get_speech_rules(),
			engine,
		})
	}

	fn save(&self, config: &mut ConfigManager, book: Option<&str>) {
		let (voice_key, rate_key, pitch_key) = keys(&self.engine);
		config.set_app_string("tts_engine", &self.engine);
		config.set_app_int("tts_paragraph_pause_ms", self.paragraph_pause_ms);
		config.set_app_bool("tts_hide_32_bit_duplicates", self.hide_32_bit_duplicates);
		config.set_speech_rules(self.rules.clone());
		if let Some(path) = book
			&& self.this_book_only
		{
			let own = DocumentSpeech {
				voice: self.voice.clone(),
				rate_percent: Some(self.rate),
				pitch_percent: Some(self.pitch),
			};
			config.set_document_speech(path, &own);
			return;
		}
		config.set_app_string(&voice_key, self.voice.as_deref().unwrap_or_default());
		config.set_app_int(&rate_key, self.rate);
		config.set_app_int(&pitch_key, self.pitch);
		// Unchecking the box hands the book back to the app's settings.
		if let Some(path) = book {
			config.set_document_speech(path, &DocumentSpeech::default());
		}
	}
}

fn keys(engine: &str) -> (String, String, String) {
	(format!("tts_voice_{engine}"), format!("tts_rate_{engine}"), format!("tts_pitch_{engine}"))
}

/// Speaks a sample with the engine, voice, rate and pitch given.
pub type PlaySample = Rc<dyn Fn(&str, Option<String>, i32, i32)>;

pub(super) struct AudioTab {
	bookmark_sound_mode: Choice,
	sync_caret_to_audio: CheckBox,
	seek_amount: Choice,
	seek_continues_into_next_file: CheckBox,
	speech: Option<SpeechSection>,
}

impl AudioTab {
	/// `has_speech` is whether read aloud has an engine, which gives the tab its Read Aloud group.
	pub(super) fn new(
		panel: Panel,
		padding: i32,
		has_speech: bool,
		play_sample: PlaySample,
		changed: &Changed,
	) -> Self {
		// In the order of `BookmarkSoundMode::to_config`.
		let mut bookmark_sound_choices = vec![
			// TRANSLATORS: Bookmark sounds option: no sound effects play for bookmarks and notes
			t("Never"),
			// TRANSLATORS: Bookmark sounds option: a sound plays when the caret moves onto a bookmark or note
			t("When the caret is on a bookmark"),
		];
		if cfg!(target_os = "windows") {
			// TRANSLATORS: Bookmark sounds option: a sound plays when the word, line or paragraph the caret moves to holds a bookmark or note
			bookmark_sound_choices.push(t("When the word, line or paragraph you move to has a bookmark"));
		}
		// TRANSLATORS: Label for the dropdown choosing when sound effects play for bookmarks and notes
		let (bookmark_sound_label, bookmark_sound_mode) =
			labeled_choice(panel, &t("Bookmark and note &sounds:"), &bookmark_sound_choices);
		let sync_caret_to_audio =
			// TRANSLATORS: Option to move the reading caret to follow along with audio narration as it plays
			CheckBox::builder(&panel).with_label(&t("&Sync caret to audio playback")).build();
		// TRANSLATORS: Label for the audio seek amount dropdown, used when skipping audio narration backward/forward
		let seek_amount_label_text = t("&Audio seek amount:");
		let seek_amount_label = StaticText::builder(&panel).with_label(&seek_amount_label_text).build();
		let seek_amount = Choice::builder(&panel).build();
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("5 seconds"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("10 seconds"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("30 seconds"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("1 minute"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("2 minutes"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("5 minutes"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("10 minutes"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("30 minutes"));
		// TRANSLATORS: Audio seek amount option, shown in the audio seek amount dropdown
		seek_amount.append(&t("1 hour"));
		let seek_continues_into_next_file =
			// TRANSLATORS: Option controlling whether seeking audio narration past the end of a chapter's file continues into the next chapter, or stops at the end of the current one
			CheckBox::builder(&panel).with_label(&t("Seeking &past the end of a chapter continues into the next")).build();
		let sizer = BoxSizer::builder(Orientation::Vertical).build();
		sizer.add_sizer(
			&labeled_row(bookmark_sound_label, &bookmark_sound_mode, padding),
			0,
			SizerFlag::All,
			OPTION_PADDING,
		);
		sizer.add(&sync_caret_to_audio, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(seek_amount_label, &seek_amount, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&seek_continues_into_next_file, 0, SizerFlag::All, OPTION_PADDING);
		let speech = has_speech.then(|| {
			let (section, section_sizer) = SpeechSection::new(panel, padding, play_sample, changed);
			sizer.add_sizer(&section_sizer, 0, SizerFlag::Expand | SizerFlag::All, OPTION_PADDING);
			section
		});
		panel.set_sizer(sizer, true);
		changed.choice(bookmark_sound_mode);
		changed.choice(seek_amount);
		changed.check_box(sync_caret_to_audio);
		changed.check_box(seek_continues_into_next_file);
		Self { bookmark_sound_mode, sync_caret_to_audio, seek_amount, seek_continues_into_next_file, speech }
	}

	/// `has_book` enables keeping the voice to the open book.
	pub(super) fn show(&self, settings: &AudioSettings, has_book: bool) {
		self.bookmark_sound_mode.set_selection(u32::try_from(settings.bookmark_sound_mode.to_config()).unwrap_or(1));
		self.sync_caret_to_audio.set_value(settings.sync_caret_to_audio);
		let seek_index = AUDIO_SEEK_AMOUNTS_SECONDS
			.iter()
			.position(|&seconds| seconds == settings.audio_seek_amount_seconds)
			.or_else(|| AUDIO_SEEK_AMOUNTS_SECONDS.iter().position(|&seconds| seconds == DEFAULT_SEEK_AMOUNT_SECONDS))
			.unwrap_or(1);
		self.seek_amount.set_selection(u32::try_from(seek_index).unwrap_or(1));
		self.seek_continues_into_next_file.set_value(settings.audio_seek_continues_into_next_file);
		if let (Some(section), Some(speech)) = (&self.speech, &settings.speech) {
			section.show(speech, has_book);
		}
	}

	pub(super) fn values(&self) -> AudioSettings {
		AudioSettings {
			bookmark_sound_mode: self
				.bookmark_sound_mode
				.get_selection()
				.and_then(|index| BookmarkSoundMode::from_config(i32::try_from(index).ok()?))
				.unwrap_or(BookmarkSoundMode::OnBookmark),
			sync_caret_to_audio: self.sync_caret_to_audio.is_checked(),
			audio_seek_amount_seconds: self
				.seek_amount
				.get_selection()
				.and_then(|index| AUDIO_SEEK_AMOUNTS_SECONDS.get(index as usize).copied())
				.unwrap_or(DEFAULT_SEEK_AMOUNT_SECONDS),
			audio_seek_continues_into_next_file: self.seek_continues_into_next_file.is_checked(),
			speech: self.speech.as_ref().map(SpeechSection::values),
		}
	}
}

/// The Read Aloud box: engine, voice, rate, pitch and pause, and a sample of them.
struct SpeechSection {
	engine: Choice,
	voice: Choice,
	/// The ids of the voices listed after "System default", in that order.
	voice_ids: Rc<RefCell<Vec<String>>>,
	hide_32_bit_duplicates: CheckBox,
	rate: Slider,
	pitch: Slider,
	pause: SpinCtrl,
	this_book_only: CheckBox,
	has_book: Rc<Cell<bool>>,
	rules: Rc<RefCell<Vec<SpeechRule>>>,
	/// The engine whose voices are listed, and whether 32-bit duplicates were left out, so showing the same settings again needn't ask the engine for its voices.
	listed: Rc<RefCell<Option<(String, bool)>>>,
}

impl SpeechSection {
	fn new(panel: Panel, padding: i32, play_sample: PlaySample, changed: &Changed) -> (Self, StaticBoxSizer) {
		// TRANSLATORS: Label of the group of read aloud settings on the Audio tab of Settings: engine, voice, rate, pitch and pauses
		let group = StaticBox::builder(&panel).with_label(&t("Read Aloud")).build();
		let sizer = StaticBoxSizerBuilder::new_with_box(&group, Orientation::Vertical).build();
		// TRANSLATORS: Label of the list of speech engines, such as OneCore or SAPI 5, on the Audio tab of Settings
		let engine_label_text = t("&Engine:");
		let engine_label = StaticText::builder(&group).with_label(&engine_label_text).build();
		let engine = Choice::builder(&group).build();
		for (_, name) in read_aloud::engines() {
			engine.append(name);
		}
		// TRANSLATORS: Label of the list of voices on the Audio tab of Settings
		let voice_label_text = t("&Voice:");
		let voice_label = StaticText::builder(&group).with_label(&voice_label_text).build();
		let voice = Choice::builder(&group).build();
		// Opening Settings is when voices installed since are looked for.
		#[cfg(windows)]
		read_aloud::forget_voices();
		let voice_ids = Rc::new(RefCell::new(Vec::new()));
		let hide_32_bit_duplicates = CheckBox::builder(&group)
			// TRANSLATORS: Check box on the Audio tab of Settings that leaves the 32-bit version of a SAPI 5 voice out of the list of voices when its 64-bit version is installed too
			.with_label(&t("&Hide 32-bit voices that also have a 64-bit version"))
			.build();
		// Only Windows has voices of two kinds.
		hide_32_bit_duplicates.show(cfg!(windows));
		// TRANSLATORS: Label of the speech rate slider on the Audio tab of Settings
		let rate_label = StaticText::builder(&group).with_label(&t("&Rate:")).build();
		let rate = slider(&group);
		// TRANSLATORS: Label of the speech pitch slider on the Audio tab of Settings
		let pitch_label = StaticText::builder(&group).with_label(&t("Pi&tch:")).build();
		let pitch = slider(&group);
		// TRANSLATORS: Label of the silence added after each paragraph read aloud, in milliseconds
		let pause_label =
			StaticText::builder(&group).with_label(&t("Pause after each para&graph (milliseconds):")).build();
		let pause = SpinCtrl::builder(&group).with_range(0, 1000).build();
		link_spin_label(pause, pause_label);
		// TRANSLATORS: Check box on the Audio tab of Settings that keeps the voice, rate and pitch to the open book
		let this_book_only =
			CheckBox::builder(&group).with_label(&t("Use this voice, rate and pitch for this &book only")).build();
		// TRANSLATORS: Button on the Audio tab of Settings that speaks a sample with the chosen voice, rate and pitch
		let sample = Button::builder(&group).with_label(&t("Play Sa&mple")).build();
		// TRANSLATORS: Button on the Audio tab of Settings that opens the speech dictionary, which changes how words are read aloud
		let dictionary = Button::builder(&group).with_label(&t("Speech &Dictionary...")).build();
		sizer.add_sizer(&labeled_row(engine_label, &engine, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(voice_label, &voice, padding), 0, SizerFlag::All, OPTION_PADDING);
		if cfg!(windows) {
			sizer.add(&hide_32_bit_duplicates, 0, SizerFlag::All, OPTION_PADDING);
		}
		sizer.add_sizer(&labeled_row(rate_label, &rate, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(pitch_label, &pitch, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add_sizer(&labeled_row(pause_label, &pause, padding), 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&this_book_only, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&sample, 0, SizerFlag::All, OPTION_PADDING);
		sizer.add(&dictionary, 0, SizerFlag::All, OPTION_PADDING);
		let rules = Rc::new(RefCell::new(Vec::new()));
		let listed = Rc::new(RefCell::new(None));
		let section = Self {
			engine,
			voice,
			voice_ids,
			hide_32_bit_duplicates,
			rate,
			pitch,
			pause,
			this_book_only,
			has_book: Rc::default(),
			rules: Rc::clone(&rules),
			listed: Rc::clone(&listed),
		};
		let dictionary_changed = changed.clone();
		dictionary.on_click(move |_| {
			let edited = show_speech_dictionary(&panel, &rules.borrow(), &voices(&chosen_engine(engine)));
			if let Some(edited) = edited {
				*rules.borrow_mut() = edited;
				dictionary_changed.now();
			}
			dictionary.set_focus();
		});
		let (reload_ids, reload_listed, engine_changed) =
			(Rc::clone(&section.voice_ids), Rc::clone(&listed), changed.clone());
		// Each engine has voices of its own, so changing it lists them, starting from the system's default.
		engine.on_selection_changed(move |_| {
			let id = chosen_engine(engine);
			let hide = hide_32_bit_duplicates.is_checked();
			hide_32_bit_duplicates.enable(id == SAPI5);
			*reload_ids.borrow_mut() = fill_voices(voice, voices(&id), None, hide);
			*reload_listed.borrow_mut() = Some((id, hide));
			// After the voices, which the change reads.
			engine_changed.now();
		});
		let (filtered_ids, filtered_listed, filter_changed) =
			(Rc::clone(&section.voice_ids), Rc::clone(&listed), changed.clone());
		hide_32_bit_duplicates.on_toggled(move |_| {
			let chosen = chosen_voice(voice, &filtered_ids.borrow());
			let (id, hide) = (chosen_engine(engine), hide_32_bit_duplicates.is_checked());
			*filtered_ids.borrow_mut() = fill_voices(voice, voices(&id), chosen.as_deref(), hide);
			*filtered_listed.borrow_mut() = Some((id, hide));
			filter_changed.now();
		});
		changed.choice(voice);
		changed.slider(rate);
		changed.slider(pitch);
		changed.spin(pause);
		changed.check_box(this_book_only);
		let sample_ids = Rc::clone(&section.voice_ids);
		sample.on_click(move |_| {
			let chosen = chosen_voice(voice, &sample_ids.borrow());
			play_sample(&chosen_engine(engine), chosen, rate.get_value(), pitch.get_value());
		});
		(section, sizer)
	}

	fn show(&self, settings: &SpeechSettings, has_book: bool) {
		let engine_index = read_aloud::engines().iter().position(|(id, _)| *id == settings.engine).unwrap_or(0);
		self.engine.set_selection(u32::try_from(engine_index).unwrap_or(0));
		self.hide_32_bit_duplicates.set_value(settings.hide_32_bit_duplicates);
		self.hide_32_bit_duplicates.enable(settings.engine == SAPI5);
		let listing = (settings.engine.clone(), settings.hide_32_bit_duplicates);
		if self.listed.borrow().as_ref() == Some(&listing) {
			select_voice(self.voice, &self.voice_ids.borrow(), settings.voice.as_deref());
		} else {
			*self.voice_ids.borrow_mut() = fill_voices(
				self.voice,
				voices(&settings.engine),
				settings.voice.as_deref(),
				settings.hide_32_bit_duplicates,
			);
			*self.listed.borrow_mut() = Some(listing);
		}
		self.rate.set_value(settings.rate.clamp(0, 100));
		self.pitch.set_value(settings.pitch.clamp(0, 100));
		self.pause.set_value(settings.paragraph_pause_ms.clamp(0, 1000));
		self.this_book_only.set_value(has_book && settings.this_book_only);
		self.this_book_only.enable(has_book);
		self.has_book.set(has_book);
		self.rules.borrow_mut().clone_from(&settings.rules);
	}

	fn values(&self) -> SpeechSettings {
		SpeechSettings {
			engine: chosen_engine(self.engine),
			voice: chosen_voice(self.voice, &self.voice_ids.borrow()),
			rate: self.rate.get_value(),
			pitch: self.pitch.get_value(),
			paragraph_pause_ms: self.pause.value(),
			hide_32_bit_duplicates: self.hide_32_bit_duplicates.is_checked(),
			this_book_only: self.has_book.get() && self.this_book_only.is_checked(),
			rules: self.rules.borrow().clone(),
		}
	}
}

/// Up and Page Up raise the value, which a native Windows slider would lower (#1273).
fn slider(parent: &dyn WxWidget) -> Slider {
	Slider::builder(parent).with_value(50).with_min_value(0).with_max_value(100).with_natural_keys(true).build()
}

fn chosen_engine(engine: Choice) -> String {
	let index = usize::try_from(engine.get_selection().unwrap_or(0)).unwrap_or(0);
	read_aloud::engines().get(index).map_or_else(String::new, |(id, _)| (*id).to_owned())
}

/// The voice picked, or `None` for "System default", which comes first.
fn chosen_voice(voice: Choice, voice_ids: &[String]) -> Option<String> {
	let index = usize::try_from(voice.get_selection().unwrap_or(0)).unwrap_or(0);
	index.checked_sub(1).and_then(|index| voice_ids.get(index).cloned())
}

/// The voices of `engine`, or none if it can't list them.
fn voices(engine: &str) -> Vec<Voice> {
	read_aloud::voices(engine).unwrap_or_else(|error| {
		tracing::warn!(%error, engine, "read aloud: couldn't list voices");
		Vec::new()
	})
}

/// Lists "System default" then `voices` by language, without 32-bit duplicates if `hide_32_bit_duplicates`, selects `selected` if it's among them, and returns the voice ids in the order listed after "System default".
fn fill_voices(
	choice: Choice,
	mut voices: Vec<Voice>,
	selected: Option<&str>,
	hide_32_bit_duplicates: bool,
) -> Vec<String> {
	let mut selected = selected.map(str::to_owned);
	if hide_32_bit_duplicates {
		selected = selected.map(|id| version_64_bit(&voices, &id).map_or(id, |voice| voice.id.clone()));
		voices = without_32_bit_duplicates(&voices);
	}
	voices.sort_by_cached_key(|voice| (language_label(&voice.language), voice.name.clone()));
	choice.clear();
	// TRANSLATORS: First choice in the voice list on the Audio tab of Settings, which leaves the choice of voice to the system
	choice.append(&t("System default"));
	for voice in &voices {
		choice.append(&format!("{}, {}", voice.name, language_label(&voice.language)));
	}
	let ids = voices.into_iter().map(|voice| voice.id).collect::<Vec<_>>();
	select_voice(choice, &ids, selected.as_deref());
	ids
}

/// Selects the voice `selected` among `voice_ids`, the ids listed after "System default", or "System default" if it isn't there.
fn select_voice(choice: Choice, voice_ids: &[String], selected: Option<&str>) {
	let index = selected.and_then(|id| voice_ids.iter().position(|voice| voice == id)).map_or(0, |index| index + 1);
	choice.set_selection(u32::try_from(index).unwrap_or(0));
}

fn without_32_bit_duplicates(voices: &[Voice]) -> Vec<Voice> {
	voices.iter().filter(|voice| version_64_bit(voices, &voice.id).is_none()).cloned().collect()
}

/// A voice's language as people know it, with its tag after it, since one language can have voices for several countries.
pub(super) fn language_label(tag: &str) -> String {
	let base = tag.split(['-', '_']).next().unwrap_or(tag);
	format!("{} ({tag})", patois::language_name(base))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_32_bit_voices_with_a_64_bit_version_are_hidden() {
		let voices = ["hklm/Mikko", "32-bit:HKLM/Mikko", "32-bit:HKLM/Old"].map(|id| Voice {
			id: id.into(),
			name: id.into(),
			language: "fi-FI".into(),
		});
		assert_eq!(version_64_bit(&voices, "32-bit:HKLM/Mikko"), Some(&voices[0]));
		assert_eq!(version_64_bit(&voices, "hklm/Mikko"), None);
		assert_eq!(without_32_bit_duplicates(&voices), [voices[0].clone(), voices[2].clone()]);
	}
}
