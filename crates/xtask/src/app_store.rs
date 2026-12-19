//! The App Store listing's screenshots, sent through the App Store Connect API, so a set goes up in one command rather than through the website's drag and drop, and a translated listing's sets can follow from folders of their own.

use std::{
	collections::BTreeMap,
	error::Error,
	fmt::Write as _,
	fs,
	path::{Path, PathBuf},
	thread,
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use aws_lc_rs::{
	rand::SystemRandom,
	signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair},
};
use base64::{
	Engine,
	engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use md5::{Digest, Md5};
use serde_json::{Value, json};
use ureq::{Agent, http::Request};

use crate::{ios::api_credentials, workspace::project_root};

const API: &str = "https://api.appstoreconnect.apple.com";
const BUNDLE_ID: &str = "dev.paperback.ios";
const SOURCE: &str = "en-US";
const SCREENSHOTS: &str = "ios/store_assets/screenshots";
/// The folders `ios/Scripts/capture-screenshots.sh` writes, and the display each fills when the listing has no screenshots of that size to go by. Any other folder in screenshots/ is an App Store locale's, holding these same folders.
const DEVICE_FOLDERS: [(&str, &str); 2] = [("iphone-6.5", "APP_IPHONE_65"), ("ipad-13", "APP_IPAD_PRO_3GEN_129")];
/// The states in which a version's listing can still change.
const EDITABLE: [&str; 6] = [
	"PREPARE_FOR_SUBMISSION",
	"DEVELOPER_REJECTED",
	"REJECTED",
	"METADATA_REJECTED",
	"INVALID_BINARY",
	"WAITING_FOR_REVIEW_BY_DEVELOPER",
];
/// Seconds to wait before each try again: App Store Connect now and then refuses a token it took a moment before, and has bad minutes.
const RETRY_WAITS: [u64; 3] = [5, 15, 45];

pub struct ScreenshotOptions {
	pub version: Option<String>,
	pub locales: Vec<String>,
	pub dry_run: bool,
}

pub fn upload_screenshots(options: &ScreenshotOptions) -> Result<(), Box<dyn Error>> {
	let root = project_root();
	let captured = captured(&root.join(SCREENSHOTS))?;
	let locales: Vec<&String> =
		if options.locales.is_empty() { captured.keys().collect() } else { options.locales.iter().collect() };
	let version = match &options.version {
		Some(version) => version.clone(),
		None => marketing_version(&root)?,
	};
	let mut api = Api::new()?;
	let apps = api.all("/v1/apps", &[("filter[bundleId]", BUNDLE_ID)])?;
	let app =
		apps.first().and_then(|app| app["id"].as_str()).ok_or("this API key sees no app with Paperback's bundle ID")?;
	let versions = api.all(
		&format!("/v1/apps/{app}/appStoreVersions"),
		&[("filter[versionString]", version.as_str()), ("filter[platform]", "IOS")],
	)?;
	let found = versions.first().ok_or_else(|| format!("App Store Connect has no iOS version {version}"))?;
	let state = found["attributes"]["appVersionState"]
		.as_str()
		.or_else(|| found["attributes"]["appStoreState"].as_str())
		.unwrap_or("");
	if !EDITABLE.contains(&state) {
		return Err(
			format!("{version} is {state}, and its screenshots can only change while it's being prepared").into()
		);
	}
	let version_id = found["id"].as_str().ok_or("a version without an id")?;
	let listings: BTreeMap<String, String> = api
		.all(&format!("/v1/appStoreVersions/{version_id}/appStoreVersionLocalizations"), &[])?
		.iter()
		.filter_map(|row| Some((row["attributes"]["locale"].as_str()?.to_string(), row["id"].as_str()?.to_string())))
		.collect();
	let types = display_types(&mut api, listings.get(SOURCE))?;
	let mut failed = 0;
	for locale in locales {
		let Some(by_size) = captured.get(locale) else {
			println!("{locale}: no screenshots for it in {SCREENSHOTS}");
			continue;
		};
		let Some(listing) = listings.get(locale) else {
			println!("error: {version} has no {locale} listing to put screenshots in");
			failed += 1;
			continue;
		};
		let sets = screenshot_sets(&mut api, listing)?;
		for ((width, height), (folder, paths)) in by_size {
			let fallback = DEVICE_FOLDERS.iter().find(|(name, _)| name == folder).map(|(_, kind)| (*kind).to_string());
			let Some(kind) = types.get(&(*width, *height)).cloned().or(fallback) else {
				println!("error: {locale}: no display takes {width}x{height} screenshots");
				failed += 1;
				continue;
			};
			let existing = sets.get(&kind);
			let mut what = format!("{locale} {kind}: {} screenshots", paths.len());
			if let Some((_, shots)) = existing.filter(|(_, shots)| !shots.is_empty()) {
				let _ = write!(what, ", replacing {}", shots.len());
			}
			if options.dry_run {
				println!("would upload {what}");
				continue;
			}
			match replace_set(&mut api, listing, &kind, existing, paths) {
				Ok(()) => println!("uploaded {what}"),
				Err(error) => {
					println!("error: {what}: {error}");
					failed += 1;
				}
			}
		}
	}
	if failed > 0 {
		return Err(format!("{failed} screenshot sets didn't go up").into());
	}
	if !options.dry_run {
		println!("App Store Connect processes the screenshots for a few minutes before the version page shows them.");
	}
	Ok(())
}

/// Each locale's screenshots by size, with the folder they came from, in file name order: 01 first. The English ones sit in the device folders themselves.
type Captured = BTreeMap<String, BTreeMap<(u32, u32), (String, Vec<PathBuf>)>>;

fn captured(dir: &Path) -> Result<Captured, Box<dyn Error>> {
	let mut out = Captured::new();
	if !dir.is_dir() {
		return Ok(out);
	}
	for entry in fs::read_dir(dir)? {
		let path = entry?.path();
		let Some(name) = path.file_name().and_then(|name| name.to_str()).map(str::to_string) else { continue };
		if !path.is_dir() {
			continue;
		}
		if DEVICE_FOLDERS.iter().any(|(folder, _)| *folder == name) {
			add_device_folder(&mut out, SOURCE, &name, &path)?;
			continue;
		}
		for device in fs::read_dir(&path)? {
			let device = device?.path();
			let Some(folder) = device.file_name().and_then(|name| name.to_str()).map(str::to_string) else { continue };
			if device.is_dir() {
				add_device_folder(&mut out, &name, &folder, &device)?;
			}
		}
	}
	Ok(out)
}

fn add_device_folder(out: &mut Captured, locale: &str, folder: &str, dir: &Path) -> Result<(), Box<dyn Error>> {
	let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
		.filter_map(|entry| entry.ok().map(|entry| entry.path()))
		.filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("png")))
		.collect();
	paths.sort();
	for path in paths {
		let size = png_size(&path)?;
		out.entry(locale.to_string())
			.or_default()
			.entry(size)
			.or_insert_with(|| (folder.to_string(), Vec::new()))
			.1
			.push(path);
	}
	Ok(())
}

fn png_size(path: &Path) -> Result<(u32, u32), Box<dyn Error>> {
	let bytes = fs::read(path)?;
	if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
		return Err(format!("{} isn't a PNG", path.display()).into());
	}
	let read = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
	Ok((read(16), read(20)))
}

fn marketing_version(root: &Path) -> Result<String, Box<dyn Error>> {
	let project = fs::read_to_string(root.join("ios/Paperback.xcodeproj/project.pbxproj"))?;
	project
		.lines()
		.find_map(|line| line.trim().strip_prefix("MARKETING_VERSION = ")?.strip_suffix(';').map(str::to_string))
		.ok_or_else(|| "no MARKETING_VERSION in the Xcode project".into())
}

/// A listing's screenshot sets by display type: the set's id and its screenshots.
type Sets = BTreeMap<String, (String, Vec<Value>)>;

fn screenshot_sets(api: &mut Api, listing: &str) -> Result<Sets, Box<dyn Error>> {
	let mut sets = Sets::new();
	for row in api.all(&format!("/v1/appStoreVersionLocalizations/{listing}/appScreenshotSets"), &[])? {
		let (Some(id), Some(kind)) = (row["id"].as_str(), row["attributes"]["screenshotDisplayType"].as_str()) else {
			continue;
		};
		let shots = api.all(&format!("/v1/appScreenshotSets/{id}/appScreenshots"), &[])?;
		sets.insert(kind.to_string(), (id.to_string(), shots));
	}
	Ok(sets)
}

/// Which display each size of screenshot goes in: whichever the English listing already keeps that size in, so it's not a guess.
fn display_types(api: &mut Api, english: Option<&String>) -> Result<BTreeMap<(u32, u32), String>, Box<dyn Error>> {
	let mut types = BTreeMap::new();
	let Some(english) = english else { return Ok(types) };
	for (kind, (_, shots)) in screenshot_sets(api, english)? {
		for shot in shots {
			let asset = &shot["attributes"]["imageAsset"];
			if let (Some(width), Some(height)) = (asset["width"].as_u64(), asset["height"].as_u64()) {
				types.insert((u32::try_from(width)?, u32::try_from(height)?), kind.clone());
			}
		}
	}
	Ok(types)
}

/// Replaced rather than added to, so running it again leaves the same set there, not two.
fn replace_set(
	api: &mut Api,
	listing: &str,
	kind: &str,
	existing: Option<&(String, Vec<Value>)>,
	paths: &[PathBuf],
) -> Result<(), Box<dyn Error>> {
	let set_id = if let Some((id, shots)) = existing {
		for shot in shots {
			if let Some(shot) = shot["id"].as_str() {
				api.request("DELETE", &format!("/v1/appScreenshots/{shot}"), None)?;
			}
		}
		id.clone()
	} else {
		let made = api.request(
			"POST",
			"/v1/appScreenshotSets",
			Some(&json!({"data": {
				"type": "appScreenshotSets",
				"attributes": {"screenshotDisplayType": kind},
				"relationships": {"appStoreVersionLocalization": {"data": {"type": "appStoreVersionLocalizations", "id": listing}}}
			}})),
		)?;
		made["data"]["id"].as_str().ok_or("App Store Connect made a set without an id")?.to_string()
	};
	let mut ids = Vec::new();
	for path in paths {
		ids.push(upload(api, &set_id, path)?);
	}
	let order: Vec<Value> = ids.iter().map(|id| json!({"type": "appScreenshots", "id": id})).collect();
	api.request(
		"PATCH",
		&format!("/v1/appScreenshotSets/{set_id}/relationships/appScreenshots"),
		Some(&json!({"data": order})),
	)?;
	Ok(())
}

/// Reserves the screenshot, sends its bytes where App Store Connect says, then says it's done, with a checksum to prove the bytes arrived whole.
fn upload(api: &mut Api, set_id: &str, path: &Path) -> Result<String, Box<dyn Error>> {
	let data = fs::read(path)?;
	let name = path.file_name().and_then(|name| name.to_str()).ok_or("a screenshot without a file name")?;
	let reserved = api.request(
		"POST",
		"/v1/appScreenshots",
		Some(&json!({"data": {
			"type": "appScreenshots",
			"attributes": {"fileName": name, "fileSize": data.len()},
			"relationships": {"appScreenshotSet": {"data": {"type": "appScreenshotSets", "id": set_id}}}
		}})),
	)?;
	let id =
		reserved["data"]["id"].as_str().ok_or("App Store Connect reserved a screenshot without an id")?.to_string();
	for op in reserved["data"]["attributes"]["uploadOperations"].as_array().ok_or("no upload operations")? {
		let offset = usize::try_from(op["offset"].as_u64().ok_or("an upload operation without an offset")?)?;
		let length = usize::try_from(op["length"].as_u64().ok_or("an upload operation without a length")?)?;
		let part = data.get(offset..offset + length).ok_or("an upload operation past the file's end")?;
		let mut request = Request::builder()
			.method(op["method"].as_str().unwrap_or("PUT"))
			.uri(op["url"].as_str().ok_or("an upload operation without a URL")?);
		for header in op["requestHeaders"].as_array().into_iter().flatten() {
			if let (Some(name), Some(value)) = (header["name"].as_str(), header["value"].as_str()) {
				request = request.header(name, value);
			}
		}
		let response = api.agent.run(request.body(part)?)?;
		if !response.status().is_success() {
			return Err(format!("sending {name} failed: {}", response.status()).into());
		}
	}
	let checksum = Md5::digest(&data).iter().fold(String::new(), |mut hex, byte| {
		let _ = write!(hex, "{byte:02x}");
		hex
	});
	api.request(
		"PATCH",
		&format!("/v1/appScreenshots/{id}"),
		Some(&json!({"data": {
			"type": "appScreenshots",
			"id": id,
			"attributes": {"uploaded": true, "sourceFileChecksum": checksum}
		}})),
	)?;
	Ok(id)
}

struct Api {
	agent: Agent,
	key: EcdsaKeyPair,
	key_id: String,
	issuer_id: String,
	token: Option<(String, Instant)>,
}

impl Api {
	fn new() -> Result<Self, Box<dyn Error>> {
		let (key_id, issuer_id, key_path) = api_credentials()?;
		let pem = fs::read_to_string(&key_path)?;
		let body: String = pem.lines().filter(|line| !line.starts_with("-----")).collect();
		let key = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &STANDARD.decode(body.trim())?)
			.map_err(|_| format!("{} isn't an App Store Connect key", key_path.display()))?;
		let agent = Agent::config_builder().http_status_as_error(false).build().into();
		Ok(Self { agent, key, key_id, issuer_id, token: None })
	}

	/// Each token lasts 15 minutes, and an upload can take longer, so a fresh one is made every 10.
	fn token(&mut self) -> Result<String, Box<dyn Error>> {
		if let Some((token, made)) = &self.token
			&& made.elapsed() < Duration::from_secs(600)
		{
			return Ok(token.clone());
		}
		let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
		let header = URL_SAFE_NO_PAD.encode(json!({"alg": "ES256", "kid": self.key_id, "typ": "JWT"}).to_string());
		// Issued a minute ago: a clock a little ahead of Apple's makes a token issued now one from the future, which Apple refuses.
		let claims = URL_SAFE_NO_PAD.encode(
			json!({"iss": self.issuer_id, "iat": now - 60, "exp": now + 840, "aud": "appstoreconnect-v1"}).to_string(),
		);
		let signed = format!("{header}.{claims}");
		let signature =
			self.key.sign(&SystemRandom::new(), signed.as_bytes()).map_err(|_| "couldn't sign the API token")?;
		let token = format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature.as_ref()));
		self.token = Some((token.clone(), Instant::now()));
		Ok(token)
	}

	fn request(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Box<dyn Error>> {
		let url = if path.starts_with("http") { path.to_string() } else { format!("{API}{path}") };
		for wait in RETRY_WAITS.iter().copied().map(Some).chain([None]) {
			let request = Request::builder()
				.method(method)
				.uri(&url)
				.header("Authorization", format!("Bearer {}", self.token()?))
				.header("Content-Type", "application/json");
			let mut response = match &body {
				Some(body) => self.agent.run(request.body(body.to_string())?)?,
				None => self.agent.run(request.body(())?)?,
			};
			let status = response.status().as_u16();
			let text = response.body_mut().read_to_string()?;
			if response.status().is_success() {
				return Ok(if text.is_empty() { Value::Null } else { serde_json::from_str(&text)? });
			}
			if let Some(wait) = wait
				&& (status == 401 || status == 429 || status >= 500)
			{
				println!("  App Store Connect said {status}; trying again in {wait} s");
				self.token = None;
				thread::sleep(Duration::from_secs(wait));
				continue;
			}
			let detail = serde_json::from_str::<Value>(&text)
				.ok()
				.and_then(|value| {
					let errors = value["errors"].as_array()?;
					Some(
						errors
							.iter()
							.filter_map(|error| error["detail"].as_str().or_else(|| error["title"].as_str()))
							.collect::<Vec<_>>()
							.join("; "),
					)
				})
				.unwrap_or_else(|| text.chars().take(400).collect());
			let hint = if status == 403 { " (the API key needs the App Manager or Admin role)" } else { "" };
			return Err(format!("{method} {path}: {status} {detail}{hint}").into());
		}
		unreachable!("the last wait is None, which returns")
	}

	/// Every page of a list, following Apple's own links rather than asking for a larger page than it allows.
	fn all(&mut self, path: &str, params: &[(&str, &str)]) -> Result<Vec<Value>, Box<dyn Error>> {
		let query: Vec<String> =
			params.iter().map(|(name, value)| format!("{}={}", encode(name), encode(value))).collect();
		let mut next = Some(if query.is_empty() { path.to_string() } else { format!("{path}?{}", query.join("&")) });
		let mut out = Vec::new();
		while let Some(url) = next.take() {
			let page = self.request("GET", &url, None)?;
			out.extend(page["data"].as_array().cloned().unwrap_or_default());
			next = page["links"]["next"].as_str().map(str::to_string);
		}
		Ok(out)
	}
}

fn encode(text: &str) -> String {
	text.bytes()
		.map(|byte| match byte {
			b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
			_ => format!("%{byte:02X}"),
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use std::{env, fs, process};

	use super::{SOURCE, captured, encode};

	fn png(width: u32, height: u32) -> Vec<u8> {
		let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
		bytes.extend(width.to_be_bytes());
		bytes.extend(height.to_be_bytes());
		bytes
	}

	#[test]
	fn the_english_set_is_the_device_folders_and_a_locale_has_its_own() {
		let dir = env::temp_dir().join(format!("xtask-screenshots-{}", process::id()));
		let _ = fs::remove_dir_all(&dir);
		for (folder, name) in
			[("iphone-6.5", "02-read.png"), ("iphone-6.5", "01-listen.png"), ("de-DE/iphone-6.5", "01-listen.png")]
		{
			fs::create_dir_all(dir.join(folder)).unwrap();
			fs::write(dir.join(folder).join(name), png(1284, 2778)).unwrap();
		}
		fs::write(dir.join("iphone-6.5/notes.txt"), "not a screenshot").unwrap();
		let found = captured(&dir).unwrap();
		let english = &found[SOURCE][&(1284, 2778)];
		assert_eq!(english.0, "iphone-6.5");
		let names: Vec<_> = english.1.iter().map(|path| path.file_name().unwrap().to_str().unwrap()).collect();
		assert_eq!(names, ["01-listen.png", "02-read.png"]);
		assert_eq!(found["de-DE"][&(1284, 2778)].1.len(), 1);
		fs::remove_dir_all(&dir).unwrap();
	}

	#[test]
	fn query_values_are_percent_encoded() {
		assert_eq!(encode("filter[bundleId]"), "filter%5BbundleId%5D");
		assert_eq!(encode("dev.paperback.ios"), "dev.paperback.ios");
	}
}
