//! SAPI 4 synthesis host running on a dedicated STA thread with a Win32 message loop.
//!
//! Incorporates the compatibility safeguards documented by NVDA's `sapi4` driver:
//! - Dedicated STA thread with message queue created prior to `CoInitializeEx`.
//! - All COM calls and releases happen on that thread; deferred `IAudioDestNotifySink` callbacks
//!   run outside engine call stacks and window procedures to avoid `RPC_E_CANTCALLOUT_INEXTERNALCALL`.
//! - Only one `ITTSCentralW` instance exists at a time; the previous voice is fully unregistered
//!   and released before selecting another.
//! - Premature `Release()` protection on sink and audio objects for buggy third-party DLLs.
//! - Clamped rate/pitch probing (`max_speed.saturating_sub(1)` for `ViaVoice` / `vvtts`).
//! - Raw in-memory `IAudio` + `IAudioDest` implementation with PCM normalization to 16-bit mono.

use std::{
	cell::RefCell,
	collections::VecDeque,
	ffi::c_void,
	mem::{self, offset_of},
	ptr,
	rc::Rc,
	slice,
	sync::{
		atomic::{AtomicBool, AtomicU32, Ordering},
		mpsc::{self, Receiver, Sender},
	},
	thread::{self, JoinHandle},
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail};
use paperback_tts32::protocol::{AudioPayload, MAX_AUDIO_BYTES, SpokenWord, VoiceInfo};
use windows::Win32::{
	Foundation::{FILETIME, LPARAM, WPARAM},
	Globalization::LCIDToLocaleName,
	System::{
		Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, CoUninitialize},
		Threading::GetCurrentThreadId,
	},
	UI::WindowsAndMessaging::{
		DispatchMessageW, MSG, PM_NOREMOVE, PM_REMOVE, PeekMessageW, PostThreadMessageW, TranslateMessage, WM_NULL,
		WM_QUIT,
	},
};
use windows_core::{BOOL, GUID, HRESULT, IUnknown, Interface};

use crate::sapi4_ffi::{
	AUDERR_ALREADYCLAIMED, AUDERR_ALREADYSTARTED, AUDERR_INVALIDNOTIFYSINK, AUDERR_NEEDWAVEFORMAT, AUDERR_NOTCLAIMED,
	AUDERR_NOTENOUGHDATA, AUDERR_WAVEDEVICEBUSY, AUDERR_WAVEFORMATNOTSUPPORTED, CHARSET_TEXT, CLSID_TTS_ENUMERATOR,
	E_INVALIDARG, E_NOINTERFACE, E_OUTOFMEMORY, E_POINTER, IAudioDestNotifySinkVtbl, IAudioDestVtbl, IAudioVtbl,
	IID_IAUDIO, IID_IAUDIO_DEST, IID_IAUDIO_DEST_NOTIFY_SINK, IID_ITTS_ATTRIBUTES_W, IID_ITTS_BUF_NOTIFY_SINK,
	IID_ITTS_ENUM_W, IID_ITTS_NOTIFY_SINK_W, IID_IUNKNOWN, ITTSAttributesWVtbl, ITTSBufNotifySinkVtbl,
	ITTSCentralWVtbl, ITTSEnumWVtbl, ITTSNotifySinkWVtbl, IUnknownHeader, IUnknownVtbl, S_OK, SData, TTSATTR_MAXPITCH,
	TTSATTR_MAXSPEED, TTSATTR_MINPITCH, TTSATTR_MINSPEED, TTSDATAFLAG_TAGGED, TTSFEATURE_PITCH, TTSFEATURE_SPEED,
	TtsModeInfoW, com_add_ref, com_query_interface, com_release, format_guid, wide_buf_to_string,
};

/// SAPI 4 requires the audio destination to advertise at least 2 seconds of buffer space.
const BUFFER_LENGTH_SECONDS: u32 = 2;
/// How long synthesis may go without any new audio or callbacks before aborting a stuck engine.
const IDLE_TIMEOUT: Duration = Duration::from_secs(15);
/// Grace period after `TextDataDone` if an engine never explicitly calls `UnClaim`.
const DONE_SETTLE_TIMEOUT: Duration = Duration::from_millis(120);
/// Grace period after the audio stops if an engine omits `TextDataDone`. Long, since an engine may also stop between sentences.
const STOP_SETTLE_TIMEOUT: Duration = Duration::from_secs(1);
/// Default fallback sample rate for empty paragraphs.
const DEFAULT_SAMPLE_RATE: u32 = 22_050;
/// Windows epoch offset relative to Unix epoch (seconds between 1601-01-01 and 1970-01-01).
const WINDOWS_EPOCH_OFFSET_SECS: u64 = 11_644_473_600;

enum Command {
	ListVoices {
		reply: Sender<Result<Vec<VoiceInfo>>>,
	},
	Synthesize {
		voice: Option<String>,
		text: String,
		rate_percent: u8,
		pitch_percent: u8,
		reply: Sender<Result<AudioPayload>>,
	},
	Shutdown,
}

/// Handle to the dedicated STA thread hosting SAPI 4 COM objects.
pub struct Sapi4Host {
	commands: Sender<Command>,
	thread_id: u32,
	join: Option<JoinHandle<()>>,
}

impl Sapi4Host {
	pub fn start() -> Result<Self> {
		let (commands, rx) = mpsc::channel();
		let (ready_tx, ready_rx) = mpsc::channel();
		let join = thread::Builder::new()
			.name("paperback-sapi4".into())
			.spawn(move || com_thread_main(&rx, &ready_tx))
			.context("spawning SAPI 4 COM thread")?;
		let thread_id = ready_rx.recv().context("SAPI 4 COM thread failed to start")??;
		Ok(Self { commands, thread_id, join: Some(join) })
	}

	pub fn list_voices(&self) -> Result<Vec<VoiceInfo>> {
		let (reply, rx) = mpsc::channel();
		self.send(Command::ListVoices { reply })?;
		rx.recv().context("SAPI 4 COM thread terminated")?
	}

	pub fn synthesize(
		&self,
		voice: Option<String>,
		text: String,
		rate_percent: u8,
		pitch_percent: u8,
	) -> Result<AudioPayload> {
		let (reply, rx) = mpsc::channel();
		self.send(Command::Synthesize { voice, text, rate_percent, pitch_percent, reply })?;
		rx.recv().context("SAPI 4 COM thread terminated")?
	}

	fn send(&self, cmd: Command) -> Result<()> {
		self.commands.send(cmd).context("SAPI 4 COM thread is no longer running")?;
		unsafe {
			let _ = PostThreadMessageW(self.thread_id, WM_NULL, WPARAM(0), LPARAM(0));
		}
		Ok(())
	}
}

impl Drop for Sapi4Host {
	fn drop(&mut self) {
		let _ = self.commands.send(Command::Shutdown);
		unsafe {
			let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
		}
		if let Some(join) = self.join.take() {
			let _ = join.join();
		}
	}
}

fn com_thread_main(commands: &Receiver<Command>, ready: &Sender<Result<u32>>) {
	let init = unsafe {
		let mut msg = MSG::default();
		// Create the Win32 message queue before initializing COM.
		let _ = PeekMessageW(&raw mut msg, None, 0, 0, PM_NOREMOVE);
		CoInitializeEx(None, COINIT_APARTMENTTHREADED)
	};
	if init.is_err() {
		let _ = ready.send(Err(anyhow!("CoInitializeEx(STA) failed: {init:?}")));
		return;
	}
	let thread_id = unsafe { GetCurrentThreadId() };
	if ready.send(Ok(thread_id)).is_err() {
		unsafe { CoUninitialize() };
		return;
	}

	let mut runtime = Sapi4Runtime::new();
	let mut quit = false;
	while !quit {
		let mut msg = MSG::default();
		unsafe {
			while PeekMessageW(&raw mut msg, None, 0, 0, PM_REMOVE).as_bool() {
				if msg.message == WM_QUIT {
					quit = true;
					break;
				}
				let _ = TranslateMessage(&raw const msg);
				DispatchMessageW(&raw const msg);
			}
		}
		if quit {
			break;
		}
		// Wait briefly for a command, so messages are still pumped while idle. Commands run outside window procedures to avoid RPC_E_CANTCALLOUT_INEXTERNALCALL.
		match commands.recv_timeout(Duration::from_millis(20)) {
			Ok(Command::ListVoices { reply }) => {
				let _ = reply.send(runtime.list_voices());
			}
			Ok(Command::Synthesize { voice, text, rate_percent, pitch_percent, reply }) => {
				let _ = reply.send(runtime.synthesize(voice.as_deref(), &text, rate_percent, pitch_percent));
			}
			Ok(Command::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
			Err(mpsc::RecvTimeoutError::Timeout) => {}
		}
	}

	drop(runtime);
	unsafe { CoUninitialize() };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioState {
	Invalid,
	Unclaimed,
	Claimed,
	Started,
	Unclaiming,
	Reclaiming,
}

#[derive(Clone, Copy, Debug)]
struct WaveFormat {
	channels: u16,
	sample_rate: u32,
	avg_bytes_per_sec: u32,
	block_align: u16,
	bits_per_sample: u16,
	raw_18: [u8; 18],
}

impl WaveFormat {
	fn parse(sdata: SData) -> Result<Self, HRESULT> {
		if sdata.p_data.is_null() || sdata.dw_size < 18 {
			return Err(E_INVALIDARG);
		}
		let raw: [u8; 18] = unsafe {
			let slice = slice::from_raw_parts(sdata.p_data.cast::<u8>(), 18);
			slice.try_into().map_err(|_| E_INVALIDARG)?
		};
		let format_tag = u16::from_le_bytes([raw[0], raw[1]]);
		let channels = u16::from_le_bytes([raw[2], raw[3]]);
		let sample_rate = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
		let avg_bytes_per_sec = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
		let block_align = u16::from_le_bytes([raw[12], raw[13]]);
		let bits_per_sample = u16::from_le_bytes([raw[14], raw[15]]);
		if format_tag != 1
			|| channels == 0
			|| sample_rate == 0
			|| !matches!(bits_per_sample, 8 | 16 | 24 | 32)
			|| block_align == 0
		{
			return Err(AUDERR_WAVEFORMATNOTSUPPORTED);
		}
		let avg_bytes_per_sec = avg_bytes_per_sec.max(sample_rate.saturating_mul(u32::from(block_align)));
		Ok(Self { channels, sample_rate, avg_bytes_per_sec, block_align, bits_per_sample, raw_18: raw })
	}
}

enum DeferredNotify {
	AudioStart,
	AudioStop(u16),
	FreeSpace(u32),
	BookMark(u32),
}

struct AudioShared {
	state: AudioState,
	format: Option<WaveFormat>,
	level: u32,
	notify_sink: *mut c_void,
	written_bytes: u64,
	played_bytes: u64,
	start_bytes: u64,
	start_time: SystemTime,
	pcm: Vec<u8>,
	bookmarks: VecDeque<(u64, u32)>,
	deferred: VecDeque<DeferredNotify>,
	free_space_dirty: bool,
	last_activity: Instant,
	/// A bookmark is being handed to the engine, so `played_bytes` is exactly where it is.
	in_bookmark: bool,
}

impl AudioShared {
	fn new() -> Self {
		Self {
			state: AudioState::Invalid,
			format: None,
			level: 0xFFFF_FFFF,
			notify_sink: ptr::null_mut(),
			written_bytes: 0,
			played_bytes: 0,
			start_bytes: 0,
			start_time: SystemTime::now(),
			pcm: Vec::new(),
			bookmarks: VecDeque::new(),
			deferred: VecDeque::new(),
			free_space_dirty: false,
			last_activity: Instant::now(),
			in_bookmark: false,
		}
	}

	fn free_bytes(&self) -> u32 {
		let Some(fmt) = self.format else { return 0 };
		let min_buf = u64::from(fmt.avg_bytes_per_sec).saturating_mul(u64::from(BUFFER_LENGTH_SECONDS));
		let remaining = MAX_AUDIO_BYTES.saturating_sub(self.pcm.len()) as u64;
		u32::try_from(min_buf.min(remaining)).unwrap_or(u32::MAX)
	}

	fn queue_notify(&mut self, notify: DeferredNotify) {
		self.deferred.push_back(notify);
	}
}

/// Replaces the engine's notification sink. The old one is released with nothing borrowed, since its `Release` may call back into `IAudio`.
unsafe fn replace_notify_sink(state: &RefCell<AudioShared>, sink: *mut c_void) {
	let old = mem::replace(&mut state.borrow_mut().notify_sink, sink);
	unsafe { com_release(old) };
}

struct SynthesisEvents {
	text_data_done: bool,
	/// Raw `(timestamp_bytes, text_byte_offset)` pairs from `ITTSBufNotifySink::WordPosition`.
	words: Vec<(u64, u32)>,
	last_activity: Instant,
	audio_stopped: bool,
}

impl SynthesisEvents {
	fn new() -> Self {
		Self { text_data_done: false, words: Vec::new(), last_activity: Instant::now(), audio_stopped: false }
	}

	fn reset(&mut self) {
		self.text_data_done = false;
		self.words.clear();
		self.last_activity = Instant::now();
		self.audio_stopped = false;
	}
}

#[repr(C)]
struct AudioDestSub {
	vtbl: *const IAudioDestVtbl,
}

#[repr(C)]
struct AudioDestCom {
	audio_vtbl: *const IAudioVtbl,
	audio_dest_sub: AudioDestSub,
	refcount: AtomicU32,
	allow_delete: AtomicBool,
	state: Rc<RefCell<AudioShared>>,
}

impl AudioDestCom {
	fn new(state: Rc<RefCell<AudioShared>>) -> *mut Self {
		Box::into_raw(Box::new(Self {
			audio_vtbl: &raw const AUDIO_VTBL,
			audio_dest_sub: AudioDestSub { vtbl: &raw const AUDIO_DEST_VTBL },
			refcount: AtomicU32::new(1),
			allow_delete: AtomicBool::new(false),
			state,
		}))
	}

	unsafe fn from_audio(this: *mut c_void) -> &'static Self {
		unsafe { &*this.cast::<Self>() }
	}

	unsafe fn from_audio_dest(this: *mut c_void) -> &'static Self {
		let base = unsafe { this.cast::<u8>().byte_sub(offset_of!(Self, audio_dest_sub)) };
		#[expect(
			clippy::cast_ptr_alignment,
			reason = "base was computed by subtracting offset_of!(Self, audio_dest_sub) from a valid AudioDestSub pointer"
		)]
		unsafe {
			&*base.cast::<Self>()
		}
	}

	fn add_ref(&self) -> u32 {
		self.refcount.fetch_add(1, Ordering::Relaxed) + 1
	}

	unsafe fn release(this: *mut Self) -> u32 {
		let obj = unsafe { &*this };
		let current = obj.refcount.load(Ordering::Acquire);
		if current <= 1 && !obj.allow_delete.load(Ordering::Acquire) {
			// Guard against buggy SAPI 4 engines that over-call Release().
			return 1;
		}
		let prev = obj.refcount.fetch_sub(1, Ordering::AcqRel);
		if prev == 1 {
			unsafe {
				replace_notify_sink(&obj.state, ptr::null_mut());
				drop(Box::from_raw(this));
			}
			0
		} else {
			prev - 1
		}
	}

	unsafe fn query_interface(this: *mut Self, iid: *const GUID, out: *mut *mut c_void) -> windows_core::HRESULT {
		if out.is_null() {
			return E_POINTER;
		}
		unsafe { *out = ptr::null_mut() };
		if iid.is_null() {
			return E_INVALIDARG;
		}
		let iid = unsafe { *iid };
		if iid == IID_IUNKNOWN || iid == IID_IAUDIO {
			unsafe {
				(*this).add_ref();
				*out = this.cast();
			}
			S_OK
		} else if iid == IID_IAUDIO_DEST {
			unsafe {
				(*this).add_ref();
				*out = ptr::addr_of_mut!((*this).audio_dest_sub).cast();
			}
			S_OK
		} else {
			E_NOINTERFACE
		}
	}

	unsafe fn terminate(this: *mut Self) {
		unsafe {
			replace_notify_sink(&(*this).state, ptr::null_mut());
			(*this).allow_delete.store(true, Ordering::Release);
			let _ = Self::release(this);
		}
	}
}

unsafe extern "system" fn audio_qi(
	this: *mut c_void,
	iid: *const GUID,
	out: *mut *mut c_void,
) -> windows_core::HRESULT {
	unsafe { AudioDestCom::query_interface(this.cast(), iid, out) }
}
unsafe extern "system" fn audio_add_ref(this: *mut c_void) -> u32 {
	unsafe { AudioDestCom::from_audio(this).add_ref() }
}
unsafe extern "system" fn audio_release(this: *mut c_void) -> u32 {
	unsafe { AudioDestCom::release(this.cast()) }
}

unsafe extern "system" fn dest_qi(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> windows_core::HRESULT {
	let base = unsafe { this.cast::<u8>().byte_sub(offset_of!(AudioDestCom, audio_dest_sub)) };
	unsafe { AudioDestCom::query_interface(base.cast(), iid, out) }
}
unsafe extern "system" fn dest_add_ref(this: *mut c_void) -> u32 {
	unsafe { AudioDestCom::from_audio_dest(this).add_ref() }
}
unsafe extern "system" fn dest_release(this: *mut c_void) -> u32 {
	let base = unsafe { this.cast::<u8>().byte_sub(offset_of!(AudioDestCom, audio_dest_sub)) };
	unsafe { AudioDestCom::release(base.cast()) }
}

unsafe extern "system" fn audio_flush(this: *mut c_void) -> windows_core::HRESULT {
	let obj = unsafe { AudioDestCom::from_audio(this) };
	let mut st = obj.state.borrow_mut();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	let flushed_marks: Vec<u32> = st.bookmarks.drain(..).map(|(_, id)| id).collect();
	for id in flushed_marks {
		st.queue_notify(DeferredNotify::BookMark(id));
	}
	// Do not clear `st.pcm` here: engines such as Microsoft Sam call Flush() after UnClaim() as
	// part of normal post-speech cleanup. `Sapi4Runtime::synthesize` clears `st.pcm` before each request.
	st.played_bytes = st.written_bytes;
	st.free_space_dirty = false;
	st.last_activity = Instant::now();
	S_OK
}

unsafe extern "system" fn audio_level_get(this: *mut c_void, level: *mut u32) -> windows_core::HRESULT {
	if level.is_null() {
		return E_POINTER;
	}
	let st = unsafe { AudioDestCom::from_audio(this) }.state.borrow();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	unsafe { *level = st.level };
	S_OK
}

unsafe extern "system" fn audio_level_set(this: *mut c_void, level: u32) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	st.level = level;
	S_OK
}

unsafe extern "system" fn audio_pass_notify(
	this: *mut c_void,
	notify: *mut c_void,
	iid: GUID,
) -> windows_core::HRESULT {
	if iid != IID_IAUDIO_DEST_NOTIFY_SINK {
		return AUDERR_INVALIDNOTIFYSINK;
	}
	unsafe {
		com_add_ref(notify);
		replace_notify_sink(&AudioDestCom::from_audio(this).state, notify);
	}
	S_OK
}

unsafe extern "system" fn audio_posn_get(this: *mut c_void, pos: *mut u64) -> windows_core::HRESULT {
	if pos.is_null() {
		return E_POINTER;
	}
	let st = unsafe { AudioDestCom::from_audio(this) }.state.borrow();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	unsafe { *pos = st.played_bytes };
	S_OK
}

unsafe extern "system" fn audio_claim(this: *mut c_void) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	match st.state {
		AudioState::Invalid => AUDERR_NEEDWAVEFORMAT,
		AudioState::Unclaiming => {
			st.state = AudioState::Reclaiming;
			st.last_activity = Instant::now();
			S_OK
		}
		AudioState::Unclaimed => {
			st.state = AudioState::Claimed;
			st.last_activity = Instant::now();
			if !st.notify_sink.is_null() {
				st.queue_notify(DeferredNotify::AudioStart);
			}
			S_OK
		}
		AudioState::Claimed | AudioState::Started | AudioState::Reclaiming => AUDERR_ALREADYCLAIMED,
	}
}

unsafe extern "system" fn audio_unclaim(this: *mut c_void) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	match st.state {
		AudioState::Invalid => AUDERR_NEEDWAVEFORMAT,
		AudioState::Claimed => {
			st.state = AudioState::Unclaimed;
			st.last_activity = Instant::now();
			if !st.notify_sink.is_null() {
				st.queue_notify(DeferredNotify::AudioStop(0));
			}
			S_OK
		}
		AudioState::Started | AudioState::Reclaiming => {
			st.state = AudioState::Unclaiming;
			st.last_activity = Instant::now();
			S_OK
		}
		AudioState::Unclaimed | AudioState::Unclaiming => AUDERR_NOTCLAIMED,
	}
}

unsafe extern "system" fn audio_start(this: *mut c_void) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	match st.state {
		AudioState::Invalid => AUDERR_NEEDWAVEFORMAT,
		AudioState::Started => AUDERR_ALREADYSTARTED,
		AudioState::Claimed | AudioState::Reclaiming => {
			st.start_time = SystemTime::now();
			st.start_bytes = st.played_bytes;
			st.state = AudioState::Started;
			st.last_activity = Instant::now();
			S_OK
		}
		AudioState::Unclaimed | AudioState::Unclaiming => AUDERR_NOTCLAIMED,
	}
}

unsafe extern "system" fn audio_stop(this: *mut c_void) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	match st.state {
		AudioState::Invalid => AUDERR_NEEDWAVEFORMAT,
		AudioState::Started => {
			st.state = AudioState::Claimed;
			st.last_activity = Instant::now();
			S_OK
		}
		AudioState::Unclaiming | AudioState::Reclaiming | AudioState::Claimed | AudioState::Unclaimed => S_OK,
	}
}

unsafe extern "system" fn audio_total_get(this: *mut c_void, total: *mut u64) -> windows_core::HRESULT {
	if total.is_null() {
		return E_POINTER;
	}
	let st = unsafe { AudioDestCom::from_audio(this) }.state.borrow();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	unsafe { *total = st.written_bytes };
	S_OK
}

unsafe extern "system" fn audio_to_file_time(
	this: *mut c_void,
	qword: *const u64,
	ft: *mut FILETIME,
) -> windows_core::HRESULT {
	if qword.is_null() || ft.is_null() {
		return E_INVALIDARG;
	}
	let st = unsafe { AudioDestCom::from_audio(this) }.state.borrow();
	let Some(fmt) = st.format else {
		return AUDERR_NEEDWAVEFORMAT;
	};
	let unix_ticks = st.start_time.duration_since(UNIX_EPOCH).map_or(0, |d| {
		d.as_secs()
			.saturating_add(WINDOWS_EPOCH_OFFSET_SECS)
			.saturating_mul(10_000_000)
			.saturating_add(u64::from(d.subsec_nanos()) / 100)
	});
	let delta_bytes = unsafe { *qword }.saturating_sub(st.start_bytes);
	let delta_ticks = delta_bytes.saturating_mul(10_000_000) / u64::from(fmt.avg_bytes_per_sec.max(1));
	let ticks = unix_ticks.saturating_add(delta_ticks);
	unsafe {
		*ft = FILETIME {
			dwLowDateTime: u32::try_from(ticks & 0xFFFF_FFFF).unwrap_or(0),
			dwHighDateTime: u32::try_from(ticks >> 32).unwrap_or(0),
		};
	}
	S_OK
}

unsafe extern "system" fn audio_wave_format_get(this: *mut c_void, out: *mut SData) -> windows_core::HRESULT {
	if out.is_null() {
		return E_POINTER;
	}
	let st = unsafe { AudioDestCom::from_audio(this) }.state.borrow();
	let Some(fmt) = st.format else {
		return AUDERR_NEEDWAVEFORMAT;
	};
	let ptr = unsafe { CoTaskMemAlloc(fmt.raw_18.len()) };
	if ptr.is_null() {
		return E_OUTOFMEMORY;
	}
	unsafe {
		ptr::copy_nonoverlapping(fmt.raw_18.as_ptr(), ptr.cast::<u8>(), fmt.raw_18.len());
		*out = SData { p_data: ptr, dw_size: u32::try_from(fmt.raw_18.len()).unwrap_or(18) };
	}
	S_OK
}

unsafe extern "system" fn audio_wave_format_set(this: *mut c_void, sdata: SData) -> windows_core::HRESULT {
	let fmt = match WaveFormat::parse(sdata) {
		Ok(fmt) => fmt,
		Err(hr) => return hr,
	};
	let mut st = unsafe { AudioDestCom::from_audio(this) }.state.borrow_mut();
	if st.state != AudioState::Invalid {
		return if st.format.is_some_and(|existing| existing.raw_18 == fmt.raw_18) {
			S_OK
		} else {
			AUDERR_WAVEDEVICEBUSY
		};
	}
	st.format = Some(fmt);
	st.state = AudioState::Unclaimed;
	S_OK
}

unsafe extern "system" fn dest_free_space(this: *mut c_void, bytes: *mut u32, eof: *mut BOOL) -> windows_core::HRESULT {
	if bytes.is_null() || eof.is_null() {
		return E_POINTER;
	}
	let st = unsafe { AudioDestCom::from_audio_dest(this) }.state.borrow();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	unsafe {
		*bytes = st.free_bytes();
		*eof = BOOL(0);
	}
	S_OK
}

unsafe extern "system" fn dest_data_set(this: *mut c_void, buffer: *const c_void, size: u32) -> windows_core::HRESULT {
	if buffer.is_null() && size > 0 {
		return E_INVALIDARG;
	}
	let mut st = unsafe { AudioDestCom::from_audio_dest(this) }.state.borrow_mut();
	match st.state {
		AudioState::Invalid => return AUDERR_NEEDWAVEFORMAT,
		AudioState::Unclaimed | AudioState::Unclaiming => return AUDERR_NOTCLAIMED,
		AudioState::Claimed | AudioState::Started | AudioState::Reclaiming => {}
	}
	let len = size as usize;
	if st.pcm.len().saturating_add(len) > MAX_AUDIO_BYTES {
		return AUDERR_NOTENOUGHDATA;
	}
	if len > 0 {
		let bytes = unsafe { slice::from_raw_parts(buffer.cast::<u8>(), len) };
		st.pcm.extend_from_slice(bytes);
		st.written_bytes = st.written_bytes.saturating_add(u64::from(size));
		st.free_space_dirty = true;
	}
	st.last_activity = Instant::now();
	S_OK
}

unsafe extern "system" fn dest_bookmark(this: *mut c_void, mark_id: u32) -> windows_core::HRESULT {
	let mut st = unsafe { AudioDestCom::from_audio_dest(this) }.state.borrow_mut();
	if st.state == AudioState::Invalid {
		return AUDERR_NEEDWAVEFORMAT;
	}
	let pos = st.written_bytes;
	st.bookmarks.push_back((pos, mark_id));
	st.last_activity = Instant::now();
	S_OK
}

static AUDIO_VTBL: IAudioVtbl = IAudioVtbl {
	base: IUnknownVtbl { QueryInterface: audio_qi, AddRef: audio_add_ref, Release: audio_release },
	Flush: audio_flush,
	LevelGet: audio_level_get,
	LevelSet: audio_level_set,
	PassNotify: audio_pass_notify,
	PosnGet: audio_posn_get,
	Claim: audio_claim,
	UnClaim: audio_unclaim,
	Start: audio_start,
	Stop: audio_stop,
	TotalGet: audio_total_get,
	ToFileTime: audio_to_file_time,
	WaveFormatGet: audio_wave_format_get,
	WaveFormatSet: audio_wave_format_set,
};

static AUDIO_DEST_VTBL: IAudioDestVtbl = IAudioDestVtbl {
	base: IUnknownVtbl { QueryInterface: dest_qi, AddRef: dest_add_ref, Release: dest_release },
	FreeSpace: dest_free_space,
	DataSet: dest_data_set,
	BookMark: dest_bookmark,
};

#[repr(C)]
struct NotifySinkCom {
	vtbl: *const ITTSNotifySinkWVtbl,
	refcount: AtomicU32,
	allow_delete: AtomicBool,
	events: Rc<RefCell<SynthesisEvents>>,
}

impl NotifySinkCom {
	fn new(events: Rc<RefCell<SynthesisEvents>>) -> *mut Self {
		Box::into_raw(Box::new(Self {
			vtbl: &raw const NOTIFY_SINK_VTBL,
			refcount: AtomicU32::new(1),
			allow_delete: AtomicBool::new(false),
			events,
		}))
	}

	unsafe fn terminate(this: *mut Self) {
		unsafe {
			(*this).allow_delete.store(true, Ordering::Release);
			let _ = notify_release(this.cast());
		}
	}
}

unsafe extern "system" fn notify_qi(
	this: *mut c_void,
	iid: *const GUID,
	out: *mut *mut c_void,
) -> windows_core::HRESULT {
	if out.is_null() {
		return E_POINTER;
	}
	unsafe { *out = ptr::null_mut() };
	if iid.is_null() {
		return E_INVALIDARG;
	}
	let iid = unsafe { *iid };
	if iid == IID_IUNKNOWN || iid == IID_ITTS_NOTIFY_SINK_W {
		unsafe {
			notify_add_ref(this);
			*out = this;
		}
		S_OK
	} else {
		E_NOINTERFACE
	}
}
unsafe extern "system" fn notify_add_ref(this: *mut c_void) -> u32 {
	unsafe { &*this.cast::<NotifySinkCom>() }.refcount.fetch_add(1, Ordering::Relaxed) + 1
}
unsafe extern "system" fn notify_release(this: *mut c_void) -> u32 {
	let obj = unsafe { &*this.cast::<NotifySinkCom>() };
	if obj.refcount.load(Ordering::Acquire) <= 1 && !obj.allow_delete.load(Ordering::Acquire) {
		return 1;
	}
	let prev = obj.refcount.fetch_sub(1, Ordering::AcqRel);
	if prev == 1 {
		unsafe { drop(Box::from_raw(this.cast::<NotifySinkCom>())) };
		0
	} else {
		prev - 1
	}
}
unsafe extern "system" fn notify_attrib_changed(_this: *mut c_void, _attrib: u32) -> windows_core::HRESULT {
	S_OK
}
unsafe extern "system" fn notify_audio_start(this: *mut c_void, _timestamp: u64) -> windows_core::HRESULT {
	let mut ev = unsafe { &*this.cast::<NotifySinkCom>() }.events.borrow_mut();
	// Audio that starts again after a pause hasn't stopped for good.
	ev.audio_stopped = false;
	ev.last_activity = Instant::now();
	S_OK
}
unsafe extern "system" fn notify_audio_stop(this: *mut c_void, _timestamp: u64) -> windows_core::HRESULT {
	let mut ev = unsafe { &*this.cast::<NotifySinkCom>() }.events.borrow_mut();
	ev.audio_stopped = true;
	ev.last_activity = Instant::now();
	S_OK
}
unsafe extern "system" fn notify_visual(
	_this: *mut c_void,
	_timestamp: u64,
	_phoneme: u16,
	_engine_phoneme: u16,
	_hints: u32,
	_mouth: *const c_void,
) -> windows_core::HRESULT {
	S_OK
}

static NOTIFY_SINK_VTBL: ITTSNotifySinkWVtbl = ITTSNotifySinkWVtbl {
	base: IUnknownVtbl { QueryInterface: notify_qi, AddRef: notify_add_ref, Release: notify_release },
	AttribChanged: notify_attrib_changed,
	AudioStart: notify_audio_start,
	AudioStop: notify_audio_stop,
	Visual: notify_visual,
};

#[repr(C)]
struct BufNotifySinkCom {
	vtbl: *const ITTSBufNotifySinkVtbl,
	refcount: AtomicU32,
	allow_delete: AtomicBool,
	events: Rc<RefCell<SynthesisEvents>>,
	audio: Rc<RefCell<AudioShared>>,
}

impl BufNotifySinkCom {
	fn new(events: Rc<RefCell<SynthesisEvents>>, audio: Rc<RefCell<AudioShared>>) -> *mut Self {
		Box::into_raw(Box::new(Self {
			vtbl: &raw const BUF_NOTIFY_SINK_VTBL,
			refcount: AtomicU32::new(1),
			allow_delete: AtomicBool::new(false),
			events,
			audio,
		}))
	}

	unsafe fn terminate(this: *mut Self) {
		unsafe {
			(*this).allow_delete.store(true, Ordering::Release);
			let _ = buf_release(this.cast());
		}
	}
}

unsafe extern "system" fn buf_qi(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> windows_core::HRESULT {
	if out.is_null() {
		return E_POINTER;
	}
	unsafe { *out = ptr::null_mut() };
	if iid.is_null() {
		return E_INVALIDARG;
	}
	let iid = unsafe { *iid };
	if iid == IID_IUNKNOWN || iid == IID_ITTS_BUF_NOTIFY_SINK {
		unsafe {
			buf_add_ref(this);
			*out = this;
		}
		S_OK
	} else {
		E_NOINTERFACE
	}
}
unsafe extern "system" fn buf_add_ref(this: *mut c_void) -> u32 {
	unsafe { &*this.cast::<BufNotifySinkCom>() }.refcount.fetch_add(1, Ordering::Relaxed) + 1
}
unsafe extern "system" fn buf_release(this: *mut c_void) -> u32 {
	let obj = unsafe { &*this.cast::<BufNotifySinkCom>() };
	if obj.refcount.load(Ordering::Acquire) <= 1 && !obj.allow_delete.load(Ordering::Acquire) {
		return 1;
	}
	let prev = obj.refcount.fetch_sub(1, Ordering::AcqRel);
	if prev == 1 {
		unsafe { drop(Box::from_raw(this.cast::<BufNotifySinkCom>())) };
		0
	} else {
		prev - 1
	}
}
unsafe extern "system" fn buf_text_data_done(this: *mut c_void, _timestamp: u64, _flags: u32) -> windows_core::HRESULT {
	let mut ev = unsafe { &*this.cast::<BufNotifySinkCom>() }.events.borrow_mut();
	ev.text_data_done = true;
	ev.last_activity = Instant::now();
	S_OK
}
unsafe extern "system" fn buf_text_data_started(this: *mut c_void, _timestamp: u64) -> windows_core::HRESULT {
	let mut ev = unsafe { &*this.cast::<BufNotifySinkCom>() }.events.borrow_mut();
	ev.last_activity = Instant::now();
	S_OK
}
unsafe extern "system" fn buf_bookmark(this: *mut c_void, _timestamp: u64, _mark: u32) -> windows_core::HRESULT {
	let mut ev = unsafe { &*this.cast::<BufNotifySinkCom>() }.events.borrow_mut();
	ev.last_activity = Instant::now();
	S_OK
}
unsafe extern "system" fn buf_word_position(
	this: *mut c_void,
	timestamp: u64,
	byte_offset: u32,
) -> windows_core::HRESULT {
	let sink = unsafe { &*this.cast::<BufNotifySinkCom>() };
	let timestamp = {
		let st = sink.audio.borrow();
		word_timestamp(timestamp, st.in_bookmark.then_some(st.played_bytes))
	};
	let mut ev = sink.events.borrow_mut();
	ev.words.push((timestamp, byte_offset));
	ev.last_activity = Instant::now();
	S_OK
}

/// Engines report a word while they handle the bookmark that marks where it is, and that position is the only one to rely on: `TruVoice` stamps words with everything written so far, up to two seconds ahead, and `ViaVoice` with a count of samples at 22 kHz but of bytes at 8 kHz.
fn word_timestamp(timestamp: u64, bookmark: Option<u64>) -> u64 {
	bookmark.unwrap_or(timestamp)
}

static BUF_NOTIFY_SINK_VTBL: ITTSBufNotifySinkVtbl = ITTSBufNotifySinkVtbl {
	base: IUnknownVtbl { QueryInterface: buf_qi, AddRef: buf_add_ref, Release: buf_release },
	TextDataDone: buf_text_data_done,
	TextDataStarted: buf_text_data_started,
	BookMark: buf_bookmark,
	WordPosition: buf_word_position,
};

struct ActiveVoice {
	mode_id: GUID,
	central: *mut c_void,
	attrs: *mut c_void,
	audio_obj: *mut AudioDestCom,
	audio_state: Rc<RefCell<AudioShared>>,
	notify_sink: *mut NotifySinkCom,
	buf_sink: *mut BufNotifySinkCom,
	events: Rc<RefCell<SynthesisEvents>>,
	sink_reg_key: u32,
	speed_range: Option<(u32, u32, u32)>, // (min, default, max)
	pitch_range: Option<(u16, u16, u16)>, // (min, default, max)
}

impl Drop for ActiveVoice {
	fn drop(&mut self) {
		unsafe {
			if !self.central.is_null() {
				let central_vtbl = (*self.central.cast::<IUnknownHeader<ITTSCentralWVtbl>>()).vtbl;
				let _ = ((*central_vtbl).AudioReset)(self.central);
				if self.sink_reg_key != 0 {
					let _ = ((*central_vtbl).UnRegister)(self.central, self.sink_reg_key);
				}
			}
			com_release(self.attrs);
			com_release(self.central);
			if !self.audio_obj.is_null() {
				AudioDestCom::terminate(self.audio_obj);
			}
			if !self.notify_sink.is_null() {
				NotifySinkCom::terminate(self.notify_sink);
			}
			if !self.buf_sink.is_null() {
				BufNotifySinkCom::terminate(self.buf_sink);
			}
		}
	}
}

struct Sapi4Runtime {
	enumerator: *mut c_void,
	modes: Vec<TtsModeInfoW>,
	active: Option<ActiveVoice>,
}

impl Sapi4Runtime {
	fn new() -> Self {
		Self { enumerator: ptr::null_mut(), modes: Vec::new(), active: None }
	}

	fn ensure_enumerator(&mut self) -> Result<()> {
		if !self.enumerator.is_null() {
			return Ok(());
		}
		let unknown: IUnknown = unsafe { CoCreateInstance(&CLSID_TTS_ENUMERATOR, None, CLSCTX_ALL) }
			.context("creating SAPI 4 TTS enumerator (is the SAPI 4 runtime installed?)")?;
		let raw = Interface::as_raw(&unknown);
		let enum_ptr = unsafe { com_query_interface(raw, &IID_ITTS_ENUM_W) }
			.map_err(|hr| anyhow!("querying ITTSEnumW failed: {hr:?}"))?;
		self.enumerator = enum_ptr;
		Ok(())
	}

	fn list_modes(&mut self) -> Result<Vec<TtsModeInfoW>> {
		self.ensure_enumerator()?;
		let vtbl = unsafe { (*self.enumerator.cast::<IUnknownHeader<ITTSEnumWVtbl>>()).vtbl };
		let hr = unsafe { ((*vtbl).Reset)(self.enumerator) };
		if hr.is_err() {
			bail!("ITTSEnumW::Reset failed: {hr:?}");
		}
		let mut modes = Vec::new();
		loop {
			let mut mode = TtsModeInfoW::default();
			let mut fetched = 0u32;
			let hr = unsafe { ((*vtbl).Next)(self.enumerator, 1, &raw mut mode, &raw mut fetched) };
			if hr.is_err() || fetched == 0 {
				break;
			}
			modes.push(mode);
		}
		self.modes.clone_from(&modes);
		Ok(modes)
	}

	fn list_voices(&mut self) -> Result<Vec<VoiceInfo>> {
		let modes = self.list_modes()?;
		Ok(modes
			.into_iter()
			.map(|mode| {
				let id = format_guid(&mode.g_mode_id);
				let mode_name = wide_buf_to_string(&mode.sz_mode_name);
				let product = wide_buf_to_string(&mode.sz_product_name);
				let name = if product.is_empty() || mode_name.contains(&product) {
					mode_name
				} else {
					format!("{mode_name} - {product}")
				};
				let language = lcid_to_locale_tag(u32::from(mode.language.language_id));
				VoiceInfo { id, name, language }
			})
			.collect())
	}

	fn ensure_voice(&mut self, requested_id: Option<&str>) -> Result<&mut ActiveVoice> {
		if self.modes.is_empty() {
			self.list_modes()?;
		}
		let mode = match requested_id {
			Some(id) => self
				.modes
				.iter()
				.find(|m| format_guid(&m.g_mode_id).eq_ignore_ascii_case(id))
				.copied()
				.with_context(|| format!("SAPI 4 voice {id} is not installed"))?,
			None => *self.modes.first().context("no SAPI 4 voices are installed")?,
		};
		if self.active.as_ref().is_some_and(|a| a.mode_id == mode.g_mode_id) {
			return Ok(self.active.as_mut().expect("checked above"));
		}

		// Release the previous ITTSCentralW completely before selecting a new voice.
		self.active = None;
		self.ensure_enumerator()?;

		let audio_state = Rc::new(RefCell::new(AudioShared::new()));
		let audio_obj = AudioDestCom::new(Rc::clone(&audio_state));
		let events = Rc::new(RefCell::new(SynthesisEvents::new()));
		let notify_sink = NotifySinkCom::new(Rc::clone(&events));
		let buf_sink = BufNotifySinkCom::new(Rc::clone(&events), Rc::clone(&audio_state));

		let mut central: *mut c_void = ptr::null_mut();
		let enum_vtbl = unsafe { (*self.enumerator.cast::<IUnknownHeader<ITTSEnumWVtbl>>()).vtbl };
		let hr = unsafe { ((*enum_vtbl).Select)(self.enumerator, mode.g_mode_id, &raw mut central, audio_obj.cast()) };
		if hr.is_err() || central.is_null() {
			unsafe {
				AudioDestCom::terminate(audio_obj);
				NotifySinkCom::terminate(notify_sink);
				BufNotifySinkCom::terminate(buf_sink);
			}
			bail!("ITTSEnumW::Select failed for {}: {hr:?}", wide_buf_to_string(&mode.sz_mode_name));
		}

		let mut sink_reg_key = 0u32;
		let central_vtbl = unsafe { (*central.cast::<IUnknownHeader<ITTSCentralWVtbl>>()).vtbl };
		let _ = unsafe {
			((*central_vtbl).Register)(central, notify_sink.cast(), IID_ITTS_NOTIFY_SINK_W, &raw mut sink_reg_key)
		};

		let attrs = unsafe { com_query_interface(central, &IID_ITTS_ATTRIBUTES_W) }.unwrap_or(ptr::null_mut());
		let speed_range = probe_speed_range(attrs, mode.dw_features);
		let pitch_range = probe_pitch_range(attrs, mode.dw_features);

		self.active = Some(ActiveVoice {
			mode_id: mode.g_mode_id,
			central,
			attrs,
			audio_obj,
			audio_state,
			notify_sink,
			buf_sink,
			events,
			sink_reg_key,
			speed_range,
			pitch_range,
		});
		Ok(self.active.as_mut().expect("just inserted"))
	}

	fn synthesize(
		&mut self,
		voice_id: Option<&str>,
		text: &str,
		rate_percent: u8,
		pitch_percent: u8,
	) -> Result<AudioPayload> {
		if text.trim().is_empty() {
			return Ok(AudioPayload { sample_rate: DEFAULT_SAMPLE_RATE, words: Vec::new(), samples: Vec::new() });
		}
		let voice = self.ensure_voice(voice_id)?;
		apply_rate_and_pitch(voice, rate_percent, pitch_percent);

		let escaped = EscapedText::new(text);
		let mut wide: Vec<u16> = escaped.text.encode_utf16().collect();
		wide.push(0);
		let sdata = SData {
			p_data: wide.as_mut_ptr().cast(),
			dw_size: u32::try_from(wide.len().saturating_mul(2)).context("text too long for SAPI 4")?,
		};

		let start_written = {
			let mut st = voice.audio_state.borrow_mut();
			st.pcm.clear();
			st.last_activity = Instant::now();
			st.written_bytes
		};
		voice.events.borrow_mut().reset();

		let central_vtbl = unsafe { (*voice.central.cast::<IUnknownHeader<ITTSCentralWVtbl>>()).vtbl };
		let hr = unsafe {
			((*central_vtbl).TextData)(
				voice.central,
				CHARSET_TEXT,
				TTSDATAFLAG_TAGGED,
				sdata,
				voice.buf_sink.cast(),
				IID_ITTS_BUF_NOTIFY_SINK,
			)
		};
		if hr.is_err() {
			let _ = unsafe { ((*central_vtbl).AudioReset)(voice.central) };
			bail!("ITTSCentralW::TextData failed: {hr:?}");
		}

		let wait_result = wait_for_completion(voice);
		// Ensure the engine is reset cleanly if it timed out or stayed claimed.
		let needs_reset = wait_result.is_err() || voice.audio_state.borrow().state != AudioState::Unclaimed;
		if needs_reset {
			let _ = unsafe { ((*central_vtbl).AudioReset)(voice.central) };
			drain_messages_and_notifications(&voice.audio_state);
		}
		let stalled = wait_result.is_err() || voice.audio_state.borrow().state != AudioState::Unclaimed;
		let (format, pcm) = {
			let mut st = voice.audio_state.borrow_mut();
			(st.format, mem::take(&mut st.pcm))
		};
		let raw_words = mem::take(&mut voice.events.borrow_mut().words);
		if stalled {
			// An engine that stalled, or that still holds the audio, would refuse the next paragraph too, so it's loaded afresh.
			self.active = None;
		}
		wait_result?;

		let Some(fmt) = format else {
			return Ok(AudioPayload { sample_rate: DEFAULT_SAMPLE_RATE, words: Vec::new(), samples: Vec::new() });
		};
		let samples = pcm_to_mono_i16(&pcm, fmt.channels, fmt.bits_per_sample);
		let words = map_words(text, &escaped, &raw_words, start_written, fmt.block_align, samples.len());
		Ok(AudioPayload { sample_rate: fmt.sample_rate, words, samples })
	}
}

impl Drop for Sapi4Runtime {
	fn drop(&mut self) {
		self.active = None;
		unsafe { com_release(self.enumerator) };
		self.enumerator = ptr::null_mut();
	}
}

fn wait_for_completion(voice: &ActiveVoice) -> Result<()> {
	loop {
		drain_messages_and_notifications(&voice.audio_state);
		let (state, audio_last, has_pcm) = {
			let st = voice.audio_state.borrow();
			(st.state, st.last_activity, !st.pcm.is_empty())
		};
		let (text_done, audio_stopped, ev_last) = {
			let ev = voice.events.borrow();
			(ev.text_data_done, ev.audio_stopped, ev.last_activity)
		};
		let last_activity = audio_last.max(ev_last);

		if text_done && has_pcm && (audio_stopped || state == AudioState::Unclaimed) {
			return Ok(());
		}
		if text_done && last_activity.elapsed() >= DONE_SETTLE_TIMEOUT {
			return Ok(());
		}
		if audio_stopped && has_pcm && last_activity.elapsed() >= STOP_SETTLE_TIMEOUT {
			return Ok(());
		}
		if last_activity.elapsed() >= IDLE_TIMEOUT {
			bail!("SAPI 4 synthesizer timed out waiting for audio completion");
		}
		thread::sleep(Duration::from_millis(2));
	}
}

/// Pumps Win32 messages and then dispatches deferred `IAudioDestNotifySink` callbacks outside any `WndProc`.
fn drain_messages_and_notifications(audio_state: &Rc<RefCell<AudioShared>>) {
	let mut msg = MSG::default();
	unsafe {
		while PeekMessageW(&raw mut msg, None, 0, 0, PM_REMOVE).as_bool() {
			let _ = TranslateMessage(&raw const msg);
			DispatchMessageW(&raw const msg);
		}
	}

	loop {
		// Dispatch one notification step at a time so `played_bytes` matches each bookmark's exact
		// byte position when engines query `IAudio::PosnGet()` inside `BookMark` / `WordPosition`.
		let next_notify: Option<DeferredNotify> = {
			let mut st = audio_state.borrow_mut();
			if let Some(notify) = st.deferred.pop_front() {
				Some(notify)
			} else if matches!(st.state, AudioState::Started | AudioState::Unclaiming | AudioState::Reclaiming) {
				if let Some((byte_pos, mark_id)) = st.bookmarks.pop_front() {
					st.played_bytes = st.played_bytes.max(byte_pos);
					Some(DeferredNotify::BookMark(mark_id))
				} else if st.played_bytes < st.written_bytes {
					st.played_bytes = st.written_bytes;
					continue;
				} else if st.free_space_dirty {
					st.free_space_dirty = false;
					Some(DeferredNotify::FreeSpace(st.free_bytes()))
				} else if st.state == AudioState::Unclaiming {
					st.state = AudioState::Unclaimed;
					Some(DeferredNotify::AudioStop(0))
				} else if st.state == AudioState::Reclaiming {
					st.state = AudioState::Claimed;
					continue;
				} else {
					None
				}
			} else {
				None
			}
		};

		let Some(notify) = next_notify else {
			break;
		};

		// Keep the notify sink alive across each callback without holding the RefCell borrow.
		let sink = {
			let st = audio_state.borrow();
			let ptr = st.notify_sink;
			if ptr.is_null() {
				continue;
			}
			unsafe { com_add_ref(ptr) };
			ptr
		};
		let sink_vtbl = unsafe { (*sink.cast::<IUnknownHeader<IAudioDestNotifySinkVtbl>>()).vtbl };
		unsafe {
			match notify {
				DeferredNotify::AudioStart => {
					let _ = ((*sink_vtbl).AudioStart)(sink);
				}
				DeferredNotify::AudioStop(reason) => {
					let _ = ((*sink_vtbl).AudioStop)(sink, reason);
				}
				DeferredNotify::FreeSpace(free) => {
					let _ = ((*sink_vtbl).FreeSpace)(sink, free, BOOL(0));
				}
				DeferredNotify::BookMark(id) => {
					audio_state.borrow_mut().in_bookmark = true;
					let _ = ((*sink_vtbl).BookMark)(sink, id, BOOL(0));
					audio_state.borrow_mut().in_bookmark = false;
				}
			}
		}
		unsafe { com_release(sink) };
	}
}

fn probe_speed_range(attrs: *mut c_void, features: u32) -> Option<(u32, u32, u32)> {
	if attrs.is_null() || (features & TTSFEATURE_SPEED) == 0 {
		return None;
	}
	let vtbl = unsafe { (*attrs.cast::<IUnknownHeader<ITTSAttributesWVtbl>>()).vtbl };
	let (mut default_val, mut min_val, mut max_val) = (0u32, 0u32, 0u32);
	unsafe {
		if ((*vtbl).SpeedGet)(attrs, &raw mut default_val).is_err() {
			return None;
		}
		if ((*vtbl).SpeedSet)(attrs, TTSATTR_MINSPEED).is_err() || ((*vtbl).SpeedGet)(attrs, &raw mut min_val).is_err()
		{
			let _ = ((*vtbl).SpeedSet)(attrs, default_val);
			return None;
		}
		if ((*vtbl).SpeedSet)(attrs, TTSATTR_MAXSPEED).is_err() || ((*vtbl).SpeedGet)(attrs, &raw mut max_val).is_err()
		{
			let _ = ((*vtbl).SpeedSet)(attrs, default_val);
			return None;
		}
		// IBM ViaVoice (vvtts) dislikes the exact maximum speed value.
		let safe_max = max_val.saturating_sub(1);
		let _ = ((*vtbl).SpeedSet)(attrs, default_val.clamp(min_val, safe_max.max(min_val)));
		(safe_max > min_val).then_some((min_val, default_val.clamp(min_val, safe_max), safe_max))
	}
}

fn probe_pitch_range(attrs: *mut c_void, features: u32) -> Option<(u16, u16, u16)> {
	if attrs.is_null() || (features & TTSFEATURE_PITCH) == 0 {
		return None;
	}
	let vtbl = unsafe { (*attrs.cast::<IUnknownHeader<ITTSAttributesWVtbl>>()).vtbl };
	let (mut default_val, mut min_val, mut max_val) = (0u16, 0u16, 0u16);
	unsafe {
		if ((*vtbl).PitchGet)(attrs, &raw mut default_val).is_err() {
			return None;
		}
		if ((*vtbl).PitchSet)(attrs, TTSATTR_MINPITCH).is_err() || ((*vtbl).PitchGet)(attrs, &raw mut min_val).is_err()
		{
			let _ = ((*vtbl).PitchSet)(attrs, default_val);
			return None;
		}
		if ((*vtbl).PitchSet)(attrs, TTSATTR_MAXPITCH).is_err() || ((*vtbl).PitchGet)(attrs, &raw mut max_val).is_err()
		{
			let _ = ((*vtbl).PitchSet)(attrs, default_val);
			return None;
		}
		let _ = ((*vtbl).PitchSet)(attrs, default_val.clamp(min_val, max_val));
		(max_val > min_val).then_some((min_val, default_val.clamp(min_val, max_val), max_val))
	}
}

fn apply_rate_and_pitch(voice: &ActiveVoice, rate_percent: u8, pitch_percent: u8) {
	if voice.attrs.is_null() {
		return;
	}
	let vtbl = unsafe { (*voice.attrs.cast::<IUnknownHeader<ITTSAttributesWVtbl>>()).vtbl };
	if let Some((min, default, max)) = voice.speed_range {
		let value = scale_percent_u32(rate_percent, min, default, max);
		let _ = unsafe { ((*vtbl).SpeedSet)(voice.attrs, value) };
	}
	if let Some((min, default, max)) = voice.pitch_range {
		let value = u16::try_from(scale_percent_u32(pitch_percent, u32::from(min), u32::from(default), u32::from(max)))
			.unwrap_or(default);
		let _ = unsafe { ((*vtbl).PitchSet)(voice.attrs, value) };
	}
}

/// Scales 0..=100 so that 50 maps exactly to the voice's default, 0 to `min`, and 100 to `max`.
fn scale_percent_u32(percent: u8, min: u32, default: u32, max: u32) -> u32 {
	let p = u64::from(percent.min(100));
	let (min, default, max) = (u64::from(min), u64::from(default), u64::from(max));
	let value = if p <= 50 {
		min + (default.saturating_sub(min) * p) / 50
	} else {
		default + (max.saturating_sub(default) * (p - 50)) / 50
	};
	u32::try_from(value.clamp(min, max)).unwrap_or_else(|_| u32::try_from(default).unwrap_or(0))
}

/// Text escaped for `TTSDATAFLAG_TAGGED`, mapping escaped UTF-16 positions back to original char indices.
struct EscapedText {
	text: String,
	/// For each char in original text, its start offset in `text` in UTF-16 code units.
	starts: Vec<usize>,
}

impl EscapedText {
	fn new(original: &str) -> Self {
		let mut text = String::with_capacity(original.len());
		let mut starts = Vec::with_capacity(original.chars().count());
		let mut utf16 = 0usize;
		for c in original.chars() {
			starts.push(utf16);
			if c == '\\' {
				text.push_str("\\\\");
				utf16 += 2;
			} else if c == '\0' {
				// Engines take a NUL as the end of the text.
				text.push(' ');
				utf16 += 1;
			} else {
				text.push(c);
				utf16 += c.len_utf16();
			}
		}
		Self { text, starts }
	}

	fn to_original_char(&self, escaped_utf16: usize) -> usize {
		self.starts.partition_point(|&s| s <= escaped_utf16).saturating_sub(1)
	}
}

fn map_words(
	original: &str,
	escaped: &EscapedText,
	raw_words: &[(u64, u32)],
	start_written: u64,
	block_align: u16,
	total_samples: usize,
) -> Vec<SpokenWord> {
	let chars: Vec<char> = original.chars().collect();
	let frame_bytes = u64::from(block_align.max(1));
	let mut words = Vec::with_capacity(raw_words.len());
	for &(timestamp, byte_offset) in raw_words {
		let rel_bytes = timestamp.saturating_sub(start_written);
		let sample = usize::try_from(rel_bytes / frame_bytes).unwrap_or(total_samples).min(total_samples);
		let escaped_utf16 = (byte_offset / 2) as usize;
		let text_offset = escaped.to_original_char(escaped_utf16);
		let text_len = chars[text_offset..].iter().take_while(|c| !c.is_whitespace()).count();
		if text_len == 0 {
			// Microsoft's voices report a word for the backslash a tag would end with, and place it on the space after.
			continue;
		}
		words.push(SpokenWord {
			sample: u32::try_from(sample).unwrap_or(u32::MAX),
			text_offset: u32::try_from(text_offset).unwrap_or(0),
			text_len: u32::try_from(text_len).unwrap_or(0),
		});
	}
	words.sort_by_key(|w| (w.sample, w.text_offset));
	words
}

/// Converts interleaved PCM (8/16/24/32-bit, any channel count) to mono 16-bit signed PCM.
fn pcm_to_mono_i16(bytes: &[u8], channels: u16, bits_per_sample: u16) -> Vec<i16> {
	let ch = usize::from(channels.max(1));
	let sample_bytes = usize::from((bits_per_sample / 8).max(1));
	let frame_bytes = ch * sample_bytes;
	let mut out = Vec::with_capacity(bytes.len() / frame_bytes);
	for frame in bytes.chunks_exact(frame_bytes) {
		let mut sum = 0i64;
		for sample in frame.chunks_exact(sample_bytes) {
			let val: i32 = match bits_per_sample {
				8 => (i32::from(sample[0]) - 128) << 8,
				16 => i32::from(i16::from_le_bytes([sample[0], sample[1]])),
				24 => {
					let raw = i32::from_le_bytes([sample[0], sample[1], sample[2], 0]);
					let signed = if (raw & 0x0080_0000) != 0 { raw | !0x00FF_FFFF } else { raw };
					signed >> 8
				}
				32 => i32::from_le_bytes([sample[0], sample[1], sample[2], sample[3]]) >> 16,
				_ => 0,
			};
			sum += i64::from(val);
		}
		let mono = (sum / i64::try_from(ch).unwrap_or(1)).clamp(i64::from(i16::MIN), i64::from(i16::MAX));
		#[expect(clippy::cast_possible_truncation, reason = "clamped to i16 range")]
		out.push(mono as i16);
	}
	out
}

fn lcid_to_locale_tag(lcid: u32) -> String {
	if lcid == 0 {
		return String::new();
	}
	let mut name = [0u16; 85];
	let len = unsafe { LCIDToLocaleName(lcid, Some(&mut name), 0) };
	usize::try_from(len)
		.ok()
		.filter(|&len| len > 1)
		.map(|len| String::from_utf16_lossy(&name[..len - 1]))
		.unwrap_or_default()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn percent_scaling_anchors_min_default_max() {
		assert_eq!(scale_percent_u32(0, 50, 150, 400), 50);
		assert_eq!(scale_percent_u32(50, 50, 150, 400), 150);
		assert_eq!(scale_percent_u32(100, 50, 150, 400), 400);
		assert_eq!(scale_percent_u32(25, 50, 150, 400), 100);
		assert_eq!(scale_percent_u32(75, 50, 150, 400), 275);
	}

	#[test]
	fn escaping_backslashes_maps_word_positions_back() {
		let original = r"C:\dir\file word";
		let escaped = EscapedText::new(original);
		assert_eq!(escaped.text, r"C:\\dir\\file word");
		let word_pos = escaped.text.find("word").unwrap();
		assert_eq!(escaped.to_original_char(word_pos), original.find("word").unwrap());
	}

	#[test]
	fn a_nul_does_not_end_the_text() {
		let escaped = EscapedText::new("one\0two");
		assert_eq!(escaped.text, "one two");
		assert_eq!(escaped.to_original_char(4), 4);
	}

	#[test]
	fn words_with_nothing_in_them_are_left_out() {
		let original = "one two";
		let words = map_words(original, &EscapedText::new(original), &[(0, 0), (4, 6), (8, 8)], 0, 2, 10);
		assert_eq!(
			words.iter().map(|w| (w.sample, w.text_offset, w.text_len)).collect::<Vec<_>>(),
			[(0, 0, 3), (4, 4, 3)]
		);
	}

	#[test]
	fn a_word_is_placed_at_its_bookmark_whatever_the_engine_says() {
		assert_eq!(word_timestamp(21_120, Some(8140)), 8140, "TruVoice, in all bytes written");
		assert_eq!(word_timestamp(7128, Some(14_256)), 14_256, "ViaVoice, in samples");
		assert_eq!(word_timestamp(7128, None), 7128, "outside a bookmark");
	}

	#[test]
	fn pcm_formats_convert_to_mono_i16() {
		assert_eq!(pcm_to_mono_i16(&[128, 255, 0], 1, 8), vec![0, 32_512, -32_768]);
		assert_eq!(pcm_to_mono_i16(&[100, 0, 44, 1, 246, 255, 226, 255], 2, 16), vec![200, -20]);
	}
}
