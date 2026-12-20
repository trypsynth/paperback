use super::ConfigManager;
use crate::speech::SpeechRule;

impl ConfigManager {
	/// The speech dictionary, in the order its rules apply.
	#[must_use]
	pub fn get_speech_rules(&self) -> Vec<SpeechRule> {
		if !self.initialized {
			return Vec::new();
		}
		self.data.speech_rules.clone()
	}

	pub fn set_speech_rules(&mut self, rules: Vec<SpeechRule>) {
		if !self.initialized {
			return;
		}
		self.data.speech_rules = rules;
		self.dirty = true;
	}
}
