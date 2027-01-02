use std::{collections::HashMap, path::PathBuf};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use homeport::{Loaded, Store};
use sha1::{Digest, Sha1};

use super::{
	ActionId, KeyChord,
	settings::{ConfigData, DocumentConfig},
};
use crate::{display::DisplayMap, document::DocPos};

mod app_settings;
mod bookmarks;
mod braille_export;
mod document_list;
mod document_state;
mod documents;
mod find;
mod keybindings;
mod places;
mod readability;
mod sidecar;
mod speech;

pub use braille_export::{CELLS_PER_LINE, LINES_PER_PAGE};
pub use document_list::{
	compute_document_hash, document_missing, document_name, filter_document_list, get_sorted_document_list,
};
pub use places::PlacesIn;
use sidecar::SidecarData;

pub struct ConfigManager {
	data: ConfigData,
	/// None when there's nowhere to save, so settings changed in this run stay in memory.
	store: Option<Store>,
	dirty: bool,
	initialized: bool,
	// Parsed once per change, as every keystroke looks a chord up here.
	shortcut_chords: Vec<(ActionId, KeyChord)>,
	/// Positions are kept in a document's parsed text, so a display setting such as hiding images never moves them; an open document shown differently converts through its map here, and nowhere else (#1425).
	display_maps: HashMap<String, DisplayMap>,
	/// Places imported in another rendition than the document's own are in, by its key, until it is read.
	imported: HashMap<String, SidecarData>,
}

impl Default for ConfigManager {
	fn default() -> Self {
		Self::new()
	}
}

impl ConfigManager {
	#[must_use]
	pub fn new() -> Self {
		Self {
			data: ConfigData::default(),
			store: None,
			dirty: false,
			initialized: false,
			shortcut_chords: super::ShortcutsConfig::default().chords(),
			display_maps: HashMap::new(),
			imported: HashMap::new(),
		}
	}

	#[cfg(test)]
	pub(crate) fn in_memory() -> Self {
		let mut manager = Self::new();
		manager.initialized = true;
		manager
	}

	/// False when the file is there but this run won't write it, so its bookmarks and positions survive for the next one.
	pub fn initialize(&mut self, config_path: PathBuf) -> bool {
		let store = Store::new(config_path);
		let (data, needs_save) = match store.load(|text| toml::from_str::<ConfigData>(text)) {
			Loaded::Loaded(data) => (data, false),
			Loaded::Missing => (ConfigData::default(), true),
			// Bookmarks and positions for every book live in this file, so it is kept for recovery rather than written over.
			Loaded::SetAside { error, path } => {
				tracing::warn!(%error, aside = %path.display(), "config could not be read; starting from defaults");
				(ConfigData::default(), true)
			}
			// Locked by antivirus or a sync client, say: the file may be fine, so it is neither moved aside nor written over with defaults.
			Loaded::Unreadable(error) => {
				tracing::warn!(%error, path = %store.path().display(), "config could not be read; running on defaults without saving");
				self.start(None, ConfigData::default());
				return false;
			}
		};
		self.start(Some(store), data);
		if needs_save {
			self.dirty = true;
			self.flush();
		}
		true
	}

	fn start(&mut self, store: Option<Store>, data: ConfigData) {
		self.store = store;
		self.initialized = true;
		self.shortcut_chords = data.app.shortcuts.chords();
		self.data = data;
	}

	pub fn associate_uri_with_local_file(&mut self, uri: &str, local_path: &str) {
		self.data.path_hashes.insert(uri.to_string(), content_key(local_path));
		self.dirty = true;
	}

	pub fn get_doc_key(&mut self, path: &str) -> String {
		if let Some(key) = self.data.path_hashes.get(path) {
			return key.clone();
		}
		let new_key = content_key(path);
		let data = &mut self.data;
		if !data.documents.contains_key(&new_key)
			&& let Some(doc) = data.documents.remove(&path_key(path))
		{
			data.documents.insert(new_key.clone(), doc);
		}
		data.path_hashes.insert(path.to_string(), new_key.clone());
		self.dirty = true;
		new_key
	}

	// Reading doesn't remember the key or move a document off its old key, so a getter can take &self; get_doc_key does both on the next write.
	fn doc(&self, path: &str) -> Option<&DocumentConfig> {
		let documents = &self.data.documents;
		match self.data.path_hashes.get(path) {
			Some(key) => documents.get(key),
			None => documents.get(&content_key(path)).or_else(|| documents.get(&path_key(path))),
		}
	}

	pub fn flush(&mut self) {
		if !self.initialized || !self.dirty {
			return;
		}
		let Some(store) = &self.store else {
			return;
		};
		let Ok(s) = toml::to_string_pretty(&self.data) else {
			return;
		};
		match store.save(&s) {
			Ok(()) => self.dirty = false,
			Err(e) => tracing::warn!(error = %e, "could not save config"),
		}
	}

	/// Every position the config hands out or takes for `path` goes through `map` while the document is open as shown with it; an empty map, as a closed document's, stops that.
	pub fn set_display_map(&mut self, path: &str, map: &DisplayMap) {
		if map.is_identity() {
			self.display_maps.remove(path);
		} else {
			self.display_maps.insert(path.to_string(), map.clone());
		}
	}

	fn display_map(&self, path: &str) -> DisplayMap {
		self.display_maps.get(path).cloned().unwrap_or_default()
	}

	fn to_shown(&self, path: &str, parsed: DocPos) -> DocPos {
		self.display_maps.get(path).map_or(parsed, |map| map.to_shown(parsed))
	}

	fn to_parsed(&self, path: &str, shown: DocPos) -> DocPos {
		self.display_maps.get(path).map_or(shown, |map| map.to_parsed(shown))
	}

	fn doc_mut(&mut self, path: &str) -> &mut DocumentConfig {
		let key = self.get_doc_key(path);
		let entry = self.data.documents.entry(key).or_default();
		if entry.path.is_empty() {
			entry.path = path.to_string();
		}
		entry
	}
}

impl Drop for ConfigManager {
	fn drop(&mut self) {
		if !self.initialized {
			return;
		}
		self.flush();
	}
}

fn content_key(path: &str) -> String {
	format!("doc_{}", URL_SAFE_NO_PAD.encode(compute_document_hash(path)))
}

// Documents were once keyed by their path alone.
fn path_key(path: &str) -> String {
	format!("doc_{}", URL_SAFE_NO_PAD.encode(Sha1::digest(path.as_bytes())))
}

#[cfg(test)]
mod tests {
	use std::{env, fs, process};

	use super::*;

	#[test]
	fn an_unparseable_config_is_kept_aside_not_overwritten() {
		let dir = env::temp_dir().join(format!("paperback-config-aside-{}", process::id()));
		let _ = fs::remove_dir_all(&dir);
		fs::create_dir_all(&dir).unwrap();
		let path = dir.join("paperback.toml");
		fs::write(&path, "not = [valid").unwrap();
		let mut config = ConfigManager::new();
		config.initialize(path.clone());
		assert_eq!(fs::read_to_string(dir.join("paperback.toml.bad")).unwrap(), "not = [valid");
		assert!(toml::from_str::<ConfigData>(&fs::read_to_string(&path).unwrap()).is_ok());
		drop(config);
		let _ = fs::remove_dir_all(&dir);
	}

	#[test]
	fn an_unreadable_config_is_left_alone_and_never_saved() {
		let dir = env::temp_dir().join(format!("paperback-config-unreadable-{}", process::id()));
		let _ = fs::remove_dir_all(&dir);
		let path = dir.join("paperback.toml");
		fs::create_dir_all(&path).unwrap();
		let mut config = ConfigManager::new();
		assert!(!config.initialize(path.clone()));
		config.set_app_bool("word_wrap", false);
		config.flush();
		assert!(path.is_dir());
		assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "nothing was written or moved beside it");
		drop(config);
		let _ = fs::remove_dir_all(&dir);
	}

	#[test]
	fn doc_key_is_stable_and_prefixed() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		let a = config.get_doc_key("C:\\books\\a.epub");
		let b = config.get_doc_key("C:\\books\\a.epub");
		assert_eq!(a, b);
		assert!(a.starts_with("doc_"));
		assert!(!a.contains('/'));
	}

	#[test]
	fn doc_key_differs_for_different_inputs() {
		let mut config = ConfigManager::new();
		config.initialized = true;
		let a = config.get_doc_key("book-a.epub");
		let b = config.get_doc_key("book-b.epub");
		assert_ne!(a, b);
	}
}
