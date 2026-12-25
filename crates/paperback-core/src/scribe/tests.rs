use std::{
	io::{Read, Write},
	net::TcpStream,
	sync::{Arc, Mutex},
	thread::{self, JoinHandle},
};

use rustls::crypto::CryptoProvider;

use super::*;

#[derive(Clone, Default)]
struct MemoryStore(Arc<Mutex<Option<String>>>);

impl TokenStore for MemoryStore {
	fn load(&self) -> Option<String> {
		self.0.lock().unwrap().clone()
	}

	fn save(&self, refresh_token: &str) {
		*self.0.lock().unwrap() = Some(refresh_token.to_string());
	}

	fn clear(&self) {
		*self.0.lock().unwrap() = None;
	}
}

/// Nothing listens on port 1, so a call that reaches the network fails at once.
fn offline(store: &MemoryStore) -> Scribe {
	Scribe::with_base_url(Box::new(store.clone()), "en", Url::parse("http://127.0.0.1:1").unwrap())
}

/// A signed-in Scribe whose server answers each API path as `answer` says, with a status and a body.
fn served(answer: impl Fn(&str) -> (u16, String) + Send + 'static) -> Scribe {
	served_with_channel(answer, |_| unreachable!("no channel is opened"))
}

/// As [`served`], with a document channel that answers a request to convert as `convert` says: its reply, then the events that follow.
fn served_with_channel(
	answer: impl Fn(&str) -> (u16, String) + Send + 'static,
	convert: impl Fn(&str) -> (Value, Vec<(&'static str, Value)>) + Send + 'static,
) -> Scribe {
	let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
	let url = Url::parse(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
	thread::spawn(move || {
		for stream in listener.incoming() {
			let mut stream = stream.unwrap();
			let mut request = Vec::new();
			let mut buffer = [0; 1024];
			let start = stream.peek(&mut buffer).unwrap();
			if buffer[..start].starts_with(b"GET /socket/") {
				channel(stream, &convert);
				continue;
			}
			while !request.windows(4).any(|end| end == b"\r\n\r\n") {
				match stream.read(&mut buffer) {
					Ok(read) if read > 0 => request.extend_from_slice(&buffer[..read]),
					_ => break,
				}
			}
			let request = String::from_utf8_lossy(&request).into_owned();
			let path = request.split(' ').nth(1).unwrap_or_default();
			let (status, body) = if path.starts_with("/api/") {
				answer(path)
			} else {
				(200, r#"{"access_token": "a", "refresh_token": "r", "expires_in": 3600}"#.to_string())
			};
			let _ = write!(
				stream,
				"HTTP/1.1 {status} Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
				body.len()
			);
		}
	});
	let store = MemoryStore::default();
	store.save("saved");
	Scribe::with_base_url(Box::new(store), "en", url)
}

fn channel(stream: TcpStream, convert: &impl Fn(&str) -> (Value, Vec<(&'static str, Value)>)) {
	let mut socket = tungstenite::accept(stream).unwrap();
	while let Ok(tungstenite::Message::Text(text)) = socket.read() {
		let (join, id, topic, event, payload): (Value, Value, String, String, Value) =
			serde_json::from_str(&text).unwrap();
		let (reply, events) = match event.as_str() {
			"start_conversion" => convert(payload["format"].as_str().unwrap()),
			_ => (serde_json::json!({"status": "ok", "response": {}}), Vec::new()),
		};
		let mut send = |id: Value, event: &str, payload: Value| {
			socket.send(serde_json::json!([join, id, topic, event, payload]).to_string().into()).unwrap();
		};
		send(id, "phx_reply", reply);
		for (event, payload) in events {
			send(Value::Null, event, payload);
		}
	}
}

fn document(is_password_needed: bool) -> DocumentSummary {
	serde_json::from_value(serde_json::json!({
		"id": "doc", "title": "Book", "page_count": 2, "inserted_at": "2026-11-27T03:53:52Z",
		"is_password_needed": is_password_needed, "outputs": []
	}))
	.unwrap()
}

fn error(code: &str) -> String {
	serde_json::json!({"error": {"code": code, "message": format!("The server says {code}.")}}).to_string()
}

fn redirect(query: &str) -> Url {
	Url::parse(&format!("http://127.0.0.1:5000/oauth/scribe?{query}")).unwrap()
}

#[test]
fn a_saved_sign_in_is_restored() {
	let store = MemoryStore::default();
	assert!(!offline(&store).is_signed_in());
	store.save("refresh");
	assert!(offline(&store).is_signed_in());
}

#[test]
fn the_sign_in_page_asks_for_paperback_with_a_challenge_and_state() {
	let scribe = offline(&MemoryStore::default());
	let sign_in = scribe.begin_sign_in("http://127.0.0.1:5000/oauth/scribe");
	let page = sign_in.url.to_string();
	assert!(page.contains(CLIENT_ID), "{page}");
	assert!(page.contains("code_challenge"), "{page}");
	assert!(page.contains(sign_in.pkce.state()), "{page}");
}

#[tokio::test]
async fn an_answer_to_another_sign_in_is_refused() {
	let scribe = offline(&MemoryStore::default());
	let sign_in = scribe.begin_sign_in("http://127.0.0.1:5000/oauth/scribe");
	let result = scribe.finish_sign_in(sign_in, &redirect("code=abc&state=someone-elses")).await;
	assert!(matches!(result, Err(Error::WrongState)), "{result:?}");
}

#[tokio::test]
async fn a_sign_in_turned_down_in_the_browser_is_cancelled() {
	let scribe = offline(&MemoryStore::default());
	let sign_in = scribe.begin_sign_in("http://127.0.0.1:5000/oauth/scribe");
	let state = sign_in.pkce.state().to_string();
	let result = scribe.finish_sign_in(sign_in, &redirect(&format!("error=access_denied&state={state}"))).await;
	assert!(matches!(result, Err(Error::Cancelled)), "{result:?}");
	assert!(!scribe.is_signed_in());
}

#[tokio::test]
async fn an_answer_without_a_code_is_refused() {
	let scribe = offline(&MemoryStore::default());
	let sign_in = scribe.begin_sign_in("http://127.0.0.1:5000/oauth/scribe");
	let state = sign_in.pkce.state().to_string();
	let result = scribe.finish_sign_in(sign_in, &redirect(&format!("state={state}"))).await;
	assert!(matches!(result, Err(Error::NoCode)), "{result:?}");
}

#[tokio::test]
async fn a_call_before_signing_in_says_so_without_reaching_the_server() {
	let scribe = offline(&MemoryStore::default());
	assert!(matches!(scribe.account().await, Err(Error::NotSignedIn)));
}

#[tokio::test]
async fn signing_out_forgets_the_sign_in_even_when_the_server_cant_be_reached() {
	let store = MemoryStore::default();
	store.save("refresh");
	let scribe = offline(&store);
	scribe.sign_out().await;
	assert!(!scribe.is_signed_in());
	assert_eq!(store.load(), None);
}

/// wx-utils' `background` runs them on a Tokio thread, which needs `Send` futures.
#[test]
fn the_calls_can_run_on_another_thread() {
	fn sendable<T: Send>(_: &T) {}
	let scribe = offline(&MemoryStore::default());
	let sign_in = scribe.begin_sign_in("http://127.0.0.1:5000/oauth/scribe");
	let answer = redirect("code=abc");
	sendable(&scribe.finish_sign_in(sign_in, &answer));
	sendable(&scribe.account());
	sendable(&scribe.update_settings(SettingsUpdate::default()));
	sendable(&scribe.sign_out());
}

/// reqwest and tokio-tungstenite build their TLS configuration without naming a provider, which panics until one is installed.
#[test]
fn a_tls_connection_can_be_configured_without_naming_a_provider() {
	let _scribe = offline(&MemoryStore::default());
	assert!(CryptoProvider::get_default().is_some(), "no TLS provider is installed");
}

/// Sends `target` to `uri`'s port as the browser would, and gives back the response.
fn visit(uri: &str, target: &str) -> String {
	let port = Url::parse(uri).unwrap().port().unwrap();
	let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
	write!(stream, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").unwrap();
	let mut response = String::new();
	stream.read_to_string(&mut response).unwrap();
	response
}

fn wait_in_background(loopback: Loopback) -> JoinHandle<Option<Url>> {
	thread::spawn(move || loopback.wait(&AtomicBool::new(false), Duration::from_secs(10), "de", "Fertig & zurück"))
}

#[test]
fn the_browser_coming_back_ends_the_wait() {
	let loopback = Loopback::bind().unwrap();
	let uri = loopback.redirect_uri();
	assert!(uri.starts_with("http://127.0.0.1:") && uri.ends_with("/oauth/scribe"), "{uri}");
	let waiting = wait_in_background(loopback);
	let response = visit(&uri, "/oauth/scribe?code=abc&state=xyz");
	assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
	assert!(response.contains("\r\n\r\n<!DOCTYPE html>"), "the headers end with a blank line: {response}");
	assert!(response.contains(r#"lang="de""#) && response.contains("Fertig &amp; zurück"), "{response}");
	let redirect = waiting.join().unwrap().unwrap();
	assert_eq!(redirect.query(), Some("code=abc&state=xyz"));
}

#[test]
fn other_requests_are_turned_away_while_waiting() {
	let loopback = Loopback::bind().unwrap();
	let uri = loopback.redirect_uri();
	let waiting = wait_in_background(loopback);
	assert!(visit(&uri, "/favicon.ico").starts_with("HTTP/1.1 404"));
	visit(&uri, "/oauth/scribe?code=abc");
	assert!(waiting.join().unwrap().is_some());
}

#[test]
fn a_request_that_arrives_in_pieces_is_read_whole() {
	let loopback = Loopback::bind().unwrap();
	let port = Url::parse(&loopback.redirect_uri()).unwrap().port().unwrap();
	let waiting = wait_in_background(loopback);
	let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
	stream.write_all(b"GET ").unwrap();
	thread::sleep(Duration::from_millis(200));
	write!(stream, "/oauth/scribe?code=abc HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").unwrap();
	let mut response = String::new();
	stream.read_to_string(&mut response).unwrap();
	assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
	assert!(waiting.join().unwrap().is_some());
}

#[test]
fn a_cancelled_or_timed_out_wait_gives_nothing() {
	assert!(Loopback::bind().unwrap().wait(&AtomicBool::new(true), Duration::from_secs(10), "en", "").is_none());
	assert!(Loopback::bind().unwrap().wait(&AtomicBool::new(false), Duration::ZERO, "en", "").is_none());
}

fn settings(language: &str, dialects: &serde_json::Value, voices: &serde_json::Value) -> Settings {
	serde_json::from_value(serde_json::json!({
		"language": language, "dialects": dialects, "voices": voices, "tts_gender": "", "tts_rate": 1.0,
		"braille_translation_table": "en-us-g2.ctb", "braille_cells_per_line": 40, "braille_split_into_pages": true,
		"braille_lines_per_page": 25, "large_print": false, "add_image_descriptions": true, "math": false,
		"notify_when_complete": false
	}))
	.unwrap()
}

#[test]
fn the_voice_comes_from_the_dialect_chosen_for_the_language() {
	let choice = VoiceChoice::from_settings(&settings(
		"en",
		&serde_json::json!({"en": "en-GB", "fr": "fr-CA"}),
		&serde_json::json!({"en-GB": "en-GB-RyanNeural", "en-US": "en-US-AriaNeural"}),
	));
	assert_eq!(choice.dialect(), Some("en-GB"));
	assert_eq!(choice.voice(), Some("en-GB-RyanNeural"));
}

#[test]
fn going_back_to_a_language_finds_its_dialect_and_voice() {
	let mut choice = VoiceChoice::from_settings(&settings("en", &serde_json::json!({}), &serde_json::json!({})));
	choice.set_dialect(Some("en-GB".to_string()));
	choice.set_voice(Some("en-GB-RyanNeural".to_string()));
	choice.language = Some("fr".to_string());
	assert_eq!(choice.dialect(), None);
	choice.language = Some("en".to_string());
	assert_eq!(choice.voice(), Some("en-GB-RyanNeural"));
}

#[test]
fn automatic_is_sent_as_an_empty_language_and_no_dialect() {
	let mut choice =
		VoiceChoice::from_settings(&settings("en", &serde_json::json!("{\"en\": \"en-GB\"}"), &serde_json::json!({})));
	assert_eq!(choice.dialect(), Some("en-GB"), "a string of JSON is read too");
	choice.set_dialect(None);
	choice.language = None;
	let mut update = SettingsUpdate::default();
	choice.apply_to(&mut update);
	assert_eq!(update.language.as_deref(), Some(""));
	assert_eq!(update.dialects, Some(serde_json::json!({})));
}

#[test]
fn a_language_without_dialects_offers_none() {
	let catalog = Catalog::default();
	assert!(catalog.dialects_of(Some("xx")).is_empty());
	assert!(catalog.voices_of(None).is_empty());
}

#[tokio::test]
async fn a_finished_document_is_reopened_in_one_request() {
	let scribe = served(|path| match path {
		"/api/documents/doc/reading_view" => (200, "<html><body><p>All of it</p></body></html>".to_string()),
		_ => (500, error("unexpected")),
	});
	let mut conversion = Conversion::reopen(&document(false));
	assert_eq!(conversion.next(&scribe).await.unwrap(), Update::Complete);
	assert!(conversion.has_pages());
	assert!(conversion.html().contains("All of it"), "{}", conversion.html());
}

#[tokio::test]
async fn a_document_scribe_no_longer_has_gives_its_reason() {
	let scribe = served(|_| (404, error("not_found")));
	let error = Conversion::reopen(&document(false)).next(&scribe).await.unwrap_err();
	assert_eq!(error.to_string(), "The server says not_found.");
}

const EPUB_DOWNLOAD: &str = "/api/documents/doc/outputs/epub/download";

#[tokio::test]
async fn a_format_scribe_has_is_only_downloaded() {
	let scribe =
		served(|path| if path == EPUB_DOWNLOAD { (200, "book".to_string()) } else { (500, error("unexpected")) });
	assert_eq!(scribe.output("doc", OutputFormat::Epub, |_| {}).await.unwrap(), b"book");
}

#[tokio::test]
async fn a_format_scribe_has_not_made_is_converted_first() {
	let made = Arc::new(AtomicBool::new(false));
	let make = Arc::clone(&made);
	let scribe = served_with_channel(
		move |_| if made.load(Ordering::SeqCst) { (200, "book".to_string()) } else { (404, error("not_found")) },
		move |format| {
			make.store(true, Ordering::SeqCst);
			let status = |format: &str, stage: &str, progress: f64| {
				("status", serde_json::json!({"format": format, "stage": stage, "progress": progress}))
			};
			let events = vec![
				status("html", "convert", 0.5),
				status("html", "complete", 1.0),
				status(format, "convert", 0.25),
				("conversion_complete", serde_json::json!({"format": format, "output_id": "o"})),
			];
			(serde_json::json!({"status": "ok", "response": {"output_id": "o"}}), events)
		},
	);
	let steps = Mutex::new(Vec::new());
	let book = scribe.output("doc", OutputFormat::Epub, |step| steps.lock().unwrap().push(step)).await.unwrap();
	assert_eq!(book, b"book");
	let steps = steps.into_inner().unwrap();
	assert_eq!(steps[0], Making::Converting { stage: Stage::Convert, progress: 0.5 });
	assert_eq!(steps[1], Making::Converting { stage: Stage::Convert, progress: 0.25 });
	assert_eq!(steps.last(), Some(&Making::Downloading { done: 4, total: Some(4) }));
}

#[tokio::test]
async fn a_format_waits_for_the_one_being_made() {
	let asked = Arc::new(Mutex::new(0));
	let asking = Arc::clone(&asked);
	let scribe = served_with_channel(
		move |path| match path {
			EPUB_DOWNLOAD if *asked.lock().unwrap() == 2 => (200, "book".to_string()),
			"/api/documents/doc/outputs" => (200, r#"{"outputs": [], "is_password_needed": false}"#.to_string()),
			_ => (409, error("conversion_not_complete")),
		},
		move |format| {
			*asking.lock().unwrap() += 1;
			if *asking.lock().unwrap() == 1 {
				let busy = serde_json::json!({"status": "error", "response": {"reason": "conversion_in_progress"}});
				return (busy, Vec::new());
			}
			let done = ("conversion_complete", serde_json::json!({"format": format, "output_id": "o"}));
			(serde_json::json!({"status": "ok", "response": {"output_id": "o"}}), vec![done])
		},
	);
	assert_eq!(scribe.output("doc", OutputFormat::Epub, |_| {}).await.unwrap(), b"book");
}

#[tokio::test]
async fn a_format_that_needs_more_pages_gives_scribes_reason() {
	let scribe = served_with_channel(
		|_| (404, error("not_found")),
		|_| {
			let refused = serde_json::json!({"reason": "needs_purchase", "message": "Buy more pages."});
			(serde_json::json!({"status": "error", "response": refused}), Vec::new())
		},
	);
	let error = scribe.output("doc", OutputFormat::Epub, |_| {}).await.unwrap_err();
	assert_eq!(error.to_string(), "Buy more pages.");
}
