use std::{
	collections::HashMap,
	ffi::OsString,
	fs, io,
	path::{Path, PathBuf},
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha1::{Digest, Sha1};

use super::{
	ActionId, KeyChord,
	settings::{ConfigData, DocumentConfig},
};
use crate::{display::DisplayMap, document::DocPos};

mod app_settings;
mod bookmarks;
mod document_list;
mod document_state;
mod documents;
mod find;
mod keybindings;
mod places;
mod readability;
mod sidecar;
mod speech;

pub use document_list::{
	compute_document_hash, document_missing, document_name, filter_document_list, get_sorted_document_list,
};
pub use places::PlacesIn;
use sidecar::SidecarData;

pub struct ConfigManager {
	data: ConfigData,
	config_path: PathBuf,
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
			config_path: PathBuf::new(),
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
		let parsed = match fs::read_to_string(&config_path) {
			Ok(s) => Some(toml::from_str::<ConfigData>(&s).map_err(|e| e.to_string())),
			Err(e) if e.kind() == io::ErrorKind::NotFound => None,
			Err(e) if e.kind() == io::ErrorKind::InvalidData => Some(Err(e.to_string())),
			Err(e) => {
				// Locked by antivirus or a sync client, say: the file may be fine, so it is neither moved aside nor written over with defaults.
				tracing::warn!(error = %e, path = %config_path.display(), "config could not be read; running on defaults without saving");
				self.start_without_saving();
				return false;
			}
		};
		let (data, needs_save) = match parsed {
			None => (ConfigData::default(), true),
			Some(Ok(d)) => (d, false),
			Some(Err(e)) => {
				// Bookmarks and positions for every book live in this file, so it is kept for recovery rather than written over.
				let aside = sibling(&config_path, ".bad");
				tracing::warn!(error = %e, aside = %aside.display(), "config could not be read; starting from defaults");
				if let Err(error) = fs::rename(&config_path, &aside) {
					tracing::warn!(%error, "config could not be moved aside; running on defaults without saving");
					self.start_without_saving();
					return false;
				}
				(ConfigData::default(), true)
			}
		};
		self.config_path = config_path;
		self.initialized = true;
		self.shortcut_chords = data.app.shortcuts.chords();
		self.data = data;
		if needs_save {
			self.dirty = true;
			self.flush();
		}
		true
	}

	/// With no path `flush` has nowhere to write, so settings changed in this run stay in memory.
	fn start_without_saving(&mut self) {
		self.config_path = PathBuf::new();
		self.initialized = true;
		self.data = ConfigData::default();
		self.shortcut_chords = self.data.app.shortcuts.chords();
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
		if !self.initialized || !self.dirty || self.config_path.as_os_str().is_empty() {
			return;
		}
		let Ok(s) = toml::to_string_pretty(&self.data) else {
			return;
		};
		// A crash mid-write would otherwise leave a truncated file, which the next launch can't parse.
		let tmp = sibling(&self.config_path, ".tmp");
		match fs::write(&tmp, s).and_then(|()| fs::rename(&tmp, &self.config_path)) {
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

fn sibling(path: &Path, suffix: &str) -> PathBuf {
	let mut name = OsString::from(path.as_os_str());
	name.push(suffix);
	PathBuf::from(name)
}

#[cfg(test)]
mod tests {
	use std::{env, process};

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
		assert_eq!(fs::read_to_string(sibling(&path, ".bad")).unwrap(), "not = [valid");
		assert!(toml::from_str::<ConfigData>(&fs::read_to_string(&path).unwrap()).is_ok());
		assert!(!sibling(&path, ".tmp").exists());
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
		assert!(!sibling(&path, ".bad").exists());
		assert!(!sibling(&path, ".tmp").exists());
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
