use std::{
	fmt::{self, Display, Formatter},
	fs,
	path::PathBuf,
	str::FromStr,
	sync::OnceLock,
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use homeport::Homeport;
use logkeeper::Level;
use paperback_core::config::ConfigManager;
use toml::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UpdateChannel {
	#[default]
	Stable,
	Dev,
}

impl Display for UpdateChannel {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		match self {
			Self::Stable => write!(f, "stable"),
			Self::Dev => write!(f, "dev"),
		}
	}
}

impl FromStr for UpdateChannel {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_lowercase().as_str() {
			"stable" => Ok(Self::Stable),
			"dev" => Ok(Self::Dev),
			_ => Err(()),
		}
	}
}

pub fn get_update_channel(config: &ConfigManager) -> UpdateChannel {
	config.get_app_string("update_channel", "stable").parse().unwrap_or_default()
}

pub fn set_update_channel(config: &mut ConfigManager, channel: UpdateChannel) {
	if channel != get_update_channel(config) {
		// What the other channel offers is a different question from the one that got a no.
		config.remove_app_key(UPDATE_REFUSED_AT);
	}
	config.set_app_string("update_channel", &channel.to_string());
}

/// When the last update was refused, in seconds since 1970. A string, since an `i32` of them ends in 2038.
const UPDATE_REFUSED_AT: &str = "update_refused_at";

/// The choices for how long to wait before offering an update again after one is refused, in hours. 0 asks at the next start.
pub const UPDATE_WAITS: [i32; 4] = [0, 1, 12, 24];

const DEFAULT_UPDATE_WAIT: i32 = 12;

pub fn get_update_wait(config: &ConfigManager) -> i32 {
	let hours = config.get_app_int("update_wait_hours", DEFAULT_UPDATE_WAIT);
	if UPDATE_WAITS.contains(&hours) { hours } else { DEFAULT_UPDATE_WAIT }
}

pub fn set_update_wait(config: &mut ConfigManager, hours: i32) {
	config.set_app_int("update_wait_hours", hours);
}

pub fn set_update_refused(config: &mut ConfigManager, at: SystemTime) {
	let seconds = at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
	config.set_app_string(UPDATE_REFUSED_AT, &seconds.to_string());
}

/// Whether an update was refused too recently to offer one again at startup. Never so if the clock has since been set back, which could otherwise hide updates for years.
pub fn is_waiting_after_refusal(config: &ConfigManager, now: SystemTime) -> bool {
	let Ok(refused) = config.get_app_string(UPDATE_REFUSED_AT, "").parse() else { return false };
	let wait = Duration::from_hours(u64::try_from(get_update_wait(config)).unwrap_or_default());
	UNIX_EPOCH
		.checked_add(Duration::from_secs(refused))
		.and_then(|refused| now.duration_since(refused).ok())
		.is_some_and(|since| since < wait)
}

/// Debug is what every log was written at before the level could be chosen, so an existing config with no level keeps it.
pub const DEFAULT_LOG_LEVEL: Level = Level::Debug;

fn parse_log_level(name: &str) -> Level {
	name.parse().unwrap_or(DEFAULT_LOG_LEVEL)
}

pub fn get_log_level(config: &ConfigManager) -> Level {
	parse_log_level(&config.get_app_string("log_level", DEFAULT_LOG_LEVEL.as_str()))
}

pub fn set_log_level(config: &mut ConfigManager, level: Level) {
	config.set_app_string("log_level", &level.to_string());
}

/// Read without a [`ConfigManager`], since initializing one writes a fresh config when the file is missing or unreadable, too early at startup.
pub fn log_level_from_disk() -> Level {
	let text = fs::read_to_string(config_toml_path()).unwrap_or_default();
	let table = text.parse::<toml::Table>().unwrap_or_default();
	let level = table.get("app").and_then(|app| app.get("log_level")).and_then(Value::as_str);
	level.map_or(DEFAULT_LOG_LEVEL, parse_log_level)
}

/// How Paperback was installed, which decides where its settings live: beside a portable copy, or in the user's config folder for an install, an app bundle or an `AppImage`.
pub fn home() -> &'static Homeport {
	static HOME: OnceLock<Homeport> = OnceLock::new();
	HOME.get_or_init(|| Homeport::new("Paperback").with_config_override("PAPERBACK_CONFIG_DIR"))
}

pub fn config_dir() -> PathBuf {
	home().create_config_dir().unwrap_or_else(|_| home().config_dir())
}

pub fn config_toml_path() -> PathBuf {
	config_dir().join("Paperback.toml")
}

#[cfg(test)]
mod tests {
	use logkeeper::Level;

	use super::*;

	fn config() -> (tempfile::TempDir, ConfigManager) {
		let dir = tempfile::tempdir().unwrap();
		let mut config = ConfigManager::new();
		assert!(config.initialize(dir.path().join("Paperback.toml")));
		(dir, config)
	}

	#[test]
	fn a_refused_update_is_not_offered_again_until_the_wait_is_over() {
		let (_dir, mut config) = config();
		let refused = UNIX_EPOCH + Duration::from_hours(500_000);
		let after =
			|config: &ConfigManager, minutes| is_waiting_after_refusal(config, refused + Duration::from_mins(minutes));
		assert!(!after(&config, 0), "nothing was refused");
		set_update_refused(&mut config, refused);
		assert!(after(&config, 0));
		assert!(after(&config, 12 * 60 - 1));
		assert!(!after(&config, 12 * 60));
		set_update_wait(&mut config, 1);
		assert!(after(&config, 59));
		assert!(!after(&config, 60));
		set_update_wait(&mut config, 0);
		assert!(!after(&config, 0));
		set_update_wait(&mut config, 5);
		assert!(after(&config, 11 * 60), "a wait that isn't offered is the default");
		assert!(!is_waiting_after_refusal(&config, refused - Duration::from_secs(1)), "the clock was set back");
	}

	#[test]
	fn changing_the_update_channel_ends_the_wait() {
		let (_dir, mut config) = config();
		let now = SystemTime::now();
		set_update_refused(&mut config, now);
		set_update_channel(&mut config, UpdateChannel::Stable);
		assert!(is_waiting_after_refusal(&config, now));
		set_update_channel(&mut config, UpdateChannel::Dev);
		assert!(!is_waiting_after_refusal(&config, now));
	}

	#[test]
	fn a_missing_or_unknown_log_level_is_debug() {
		assert_eq!(parse_log_level("loud"), Level::Debug);
		assert_eq!(parse_log_level("Warn"), Level::Warn);
	}
}
