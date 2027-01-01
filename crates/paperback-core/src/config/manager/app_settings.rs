//! Unknown keys fall through to `AppSettings::extra`, so a front end can add a setting without a schema change.
use toml::Value;

use super::ConfigManager;
use crate::{display::DisplaySettings, document::PageLayout, math::MathForm};

/// What the page layout setting replaced: off kept every line apart.
const OLD_JOIN_KEY: &str = "join_pdf_paragraphs";

impl ConfigManager {
	pub fn get_app_string(&self, key: &str, default_value: &str) -> String {
		if !self.initialized {
			return default_value.to_string();
		}
		let data = &self.data;
		data.app.extra.get(key).and_then(|v| v.as_str()).map_or_else(|| default_value.to_string(), str::to_string)
	}

	pub fn get_app_bool(&self, key: &str, default_value: bool) -> bool {
		if !self.initialized {
			return default_value;
		}
		let data = &self.data;
		match key {
			"restore_previous_documents" => data.app.restore_previous_documents,
			"word_wrap" => data.app.word_wrap,
			"render_tables_inline" => data.app.render_tables_inline,
			"strip_running_text" => data.app.strip_running_text,
			"markdown_dollar_math" => data.app.markdown_dollar_math,
			"navigation_wrap" => data.app.navigation_wrap,
			"find_match_case" => data.app.find_match_case,
			"find_whole_word" => data.app.find_whole_word,
			"find_use_regex" => data.app.find_use_regex,
			"highlight_found_text" => data.app.highlight_found_text,
			_ => data.app.extra.get(key).and_then(Value::as_bool).unwrap_or(default_value),
		}
	}

	pub fn get_app_int(&self, key: &str, default_value: i32) -> i32 {
		if !self.initialized {
			return default_value;
		}
		let data = &self.data;
		let v: i64 = match key {
			"recent_documents_to_show" => data.app.recent_documents_to_show,
			"sleep_timer_duration" => data.app.sleep_timer_duration,
			"reading_speed_wpm" => data.app.reading_speed_wpm,
			// Without these arms `extra` would get a second entry beside the typed field, and the [app] table two keys of one name.
			"line_spacing" => data.app.line_spacing,
			"paragraph_spacing" => data.app.paragraph_spacing,
			"letter_spacing" => data.app.letter_spacing,
			"text_alignment" => data.app.text_alignment,
			_ => {
				return data
					.app
					.extra
					.get(key)
					.and_then(Value::as_integer)
					.and_then(|i| i32::try_from(i).ok())
					.unwrap_or(default_value);
			}
		};
		v.try_into().unwrap_or(default_value)
	}

	/// Drops a key front ends store, such as a setting another one replaced.
	pub fn remove_app_key(&mut self, key: &str) {
		if !self.initialized {
			return;
		}
		if self.data.app.extra.remove(key).is_some() {
			self.dirty = true;
		}
	}

	pub fn set_app_string(&mut self, key: &str, value: &str) {
		if !self.initialized {
			return;
		}
		self.data.app.extra.insert(key.to_string(), Value::String(value.to_string()));
		self.dirty = true;
	}

	pub fn set_app_bool(&mut self, key: &str, value: bool) {
		if !self.initialized {
			return;
		}
		let data = &mut self.data;
		match key {
			"restore_previous_documents" => data.app.restore_previous_documents = value,
			"word_wrap" => data.app.word_wrap = value,
			"render_tables_inline" => data.app.render_tables_inline = value,
			"strip_running_text" => data.app.strip_running_text = value,
			"markdown_dollar_math" => data.app.markdown_dollar_math = value,
			"navigation_wrap" => data.app.navigation_wrap = value,
			"find_match_case" => data.app.find_match_case = value,
			"find_whole_word" => data.app.find_whole_word = value,
			"find_use_regex" => data.app.find_use_regex = value,
			"highlight_found_text" => data.app.highlight_found_text = value,
			_ => {
				data.app.extra.insert(key.to_string(), Value::Boolean(value));
			}
		}
		self.dirty = true;
	}

	#[must_use]
	pub fn get_page_layout(&self) -> PageLayout {
		if !self.initialized {
			return PageLayout::default();
		}
		let data = &self.data;
		data.app.page_layout.unwrap_or_else(|| {
			let joined = data.app.extra.get(OLD_JOIN_KEY).and_then(Value::as_bool).unwrap_or(true);
			if joined { PageLayout::Automatic } else { PageLayout::DrawnLines }
		})
	}

	pub fn set_page_layout(&mut self, layout: PageLayout) {
		if !self.initialized {
			return;
		}
		let data = &mut self.data;
		data.app.page_layout = Some(layout);
		data.app.extra.remove(OLD_JOIN_KEY);
		self.dirty = true;
	}

	#[must_use]
	pub fn get_math_form(&self) -> MathForm {
		MathForm::from_key(&self.get_app_string("math_form", ""))
	}

	pub fn set_math_form(&mut self, form: MathForm) {
		self.set_app_string("math_form", form.key());
	}

	/// How every document is shown, with formulas in words in the app's language.
	#[must_use]
	pub fn display_settings(&self) -> DisplaySettings {
		let math_form = self.get_math_form();
		DisplaySettings {
			hide_images: self.get_app_bool("hide_images", false),
			math_form,
			math_language: if math_form == MathForm::Words { patois::locale() } else { String::new() },
			remove_blank_lines: self.get_app_bool("remove_blank_lines", false),
		}
	}

	pub fn set_app_int(&mut self, key: &str, value: i32) {
		if !self.initialized {
			return;
		}
		let data = &mut self.data;
		match key {
			"recent_documents_to_show" => data.app.recent_documents_to_show = i64::from(value),
			"sleep_timer_duration" => data.app.sleep_timer_duration = i64::from(value),
			"reading_speed_wpm" => data.app.reading_speed_wpm = i64::from(value),
			"line_spacing" => data.app.line_spacing = i64::from(value),
			"paragraph_spacing" => data.app.paragraph_spacing = i64::from(value),
			"letter_spacing" => data.app.letter_spacing = i64::from(value),
			"text_alignment" => data.app.text_alignment = i64::from(value),
			_ => {
				data.app.extra.insert(key.to_string(), Value::Integer(i64::from(value)));
			}
		}
		self.dirty = true;
		if key == "recent_documents_to_show" {
			self.trim_recent_documents();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn page_layout_round_trips() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		assert_eq!(config.get_page_layout(), PageLayout::Automatic);
		config.set_page_layout(PageLayout::Columns);
		assert_eq!(config.get_page_layout(), PageLayout::Columns);
	}

	#[test]
	fn turning_off_joined_paragraphs_carries_over_as_keeping_every_line_as_drawn() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		config.set_app_bool(OLD_JOIN_KEY, false);
		assert_eq!(config.get_page_layout(), PageLayout::DrawnLines);
		config.set_page_layout(PageLayout::Automatic);
		assert!(config.get_app_bool(OLD_JOIN_KEY, true), "the old key goes once the new one is set");
	}

	#[test]
	fn an_app_key_can_be_removed() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		config.set_app_bool("an_old_key", false);
		config.remove_app_key("an_old_key");
		assert!(config.get_app_bool("an_old_key", true), "the key is gone");
		assert!(!config.data.app.extra.contains_key("an_old_key"));
	}

	#[test]
	fn strip_running_text_round_trips() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		assert!(config.get_app_bool("strip_running_text", true));
		config.set_app_bool("strip_running_text", false);
		assert!(!config.get_app_bool("strip_running_text", true));
	}

	#[test]
	fn markdown_dollar_math_round_trips() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		assert!(config.get_app_bool("markdown_dollar_math", true));
		config.set_app_bool("markdown_dollar_math", false);
		assert!(!config.get_app_bool("markdown_dollar_math", true));
	}

	#[test]
	fn highlight_found_text_round_trips() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		assert!(config.get_app_bool("highlight_found_text", true));
		config.set_app_bool("highlight_found_text", false);
		assert!(!config.get_app_bool("highlight_found_text", true));
	}

	#[test]
	fn render_tables_inline_round_trips() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		assert!(config.get_app_bool("render_tables_inline", true));
		config.set_app_bool("render_tables_inline", false);
		assert!(!config.get_app_bool("render_tables_inline", true));
		config.set_app_bool("render_tables_inline", true);
		assert!(config.get_app_bool("render_tables_inline", true));
	}

	#[test]
	fn readability_ints_use_their_typed_fields() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		for key in ["line_spacing", "paragraph_spacing", "letter_spacing", "text_alignment"] {
			config.set_app_int(key, 2);
			assert_eq!(config.get_app_int(key, 0), 2, "{key} did not round trip");
			assert!(!config.data.app.extra.contains_key(key), "{key} leaked into extra");
		}
	}
}
