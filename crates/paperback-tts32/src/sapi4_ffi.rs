//! Raw COM interface definitions, GUIDs, structs, and constants for Windows Speech API 4 (SAPI 4).
//!
//! Signatures match SAPI 4's `speech.h` and NVDA's `source/_synthDrivers32/_sapi4.py`.
//! In particular, SAPI 4 passes `SDATA` and `GUID`/`IID` **by value** (not by pointer) in
//! `ITTSEnumW::Select`, `ITTSCentralW::TextData`, `ITTSCentralW::Register`, and `IAudio::PassNotify`.

#![expect(non_snake_case, reason = "COM vtable field names match the SAPI 4 specification")]

use std::{ffi::c_void, ptr};

use windows::Win32::Foundation::FILETIME;
use windows_core::{BOOL, GUID, HRESULT};

pub const SVFN_LEN: usize = 262;
pub const LANG_LEN: usize = 64;

pub const TTSDATAFLAG_TAGGED: u32 = 1;

pub const TTSATTR_MINPITCH: u16 = 0;
pub const TTSATTR_MAXPITCH: u16 = 0xFFFF;
pub const TTSATTR_MINSPEED: u32 = 0;
pub const TTSATTR_MAXSPEED: u32 = 0xFFFF_FFFF;

pub const TTSFEATURE_SPEED: u32 = 4;
pub const TTSFEATURE_PITCH: u32 = 8;

pub const CHARSET_TEXT: i32 = 0;

pub const S_OK: HRESULT = HRESULT(0);
pub const E_NOINTERFACE: HRESULT = HRESULT(0x8000_4002_u32.cast_signed());
pub const E_POINTER: HRESULT = HRESULT(0x8000_4003_u32.cast_signed());
pub const E_INVALIDARG: HRESULT = HRESULT(0x8007_0057_u32.cast_signed());
pub const E_OUTOFMEMORY: HRESULT = HRESULT(0x8007_000E_u32.cast_signed());

pub const AUDERR_NOTENOUGHDATA: HRESULT = HRESULT(0x8004_0201_u32.cast_signed());
pub const AUDERR_WAVEFORMATNOTSUPPORTED: HRESULT = HRESULT(0x8004_0202_u32.cast_signed());
pub const AUDERR_NEEDWAVEFORMAT: HRESULT = HRESULT(0x8004_0302_u32.cast_signed());
pub const AUDERR_INVALIDNOTIFYSINK: HRESULT = HRESULT(0x8004_0319_u32.cast_signed());
pub const AUDERR_ALREADYCLAIMED: HRESULT = HRESULT(0x8004_031D_u32.cast_signed());
pub const AUDERR_NOTCLAIMED: HRESULT = HRESULT(0x8004_031E_u32.cast_signed());
pub const AUDERR_ALREADYSTARTED: HRESULT = HRESULT(0x8004_0320_u32.cast_signed());
pub const AUDERR_WAVEDEVICEBUSY: HRESULT = HRESULT(0x8004_0203_u32.cast_signed());

pub const CLSID_TTS_ENUMERATOR: GUID = GUID::from_u128(0xd67c_0280_c743_11cd_80e5_00aa_003e_4b50);
pub const IID_IUNKNOWN: GUID = GUID::from_u128(0x0000_0000_0000_0000_c000_0000_0000_0046);
pub const IID_ITTS_ENUM_W: GUID = GUID::from_u128(0x6b83_7b20_4a47_101b_931a_00aa_0047_ba4f);
pub const IID_ITTS_ATTRIBUTES_W: GUID = GUID::from_u128(0x1287_a280_4a47_101b_931a_00aa_0047_ba4f);
pub const IID_ITTS_NOTIFY_SINK_W: GUID = GUID::from_u128(0xc0fa_8f40_4a46_101b_931a_00aa_0047_ba4f);
pub const IID_ITTS_BUF_NOTIFY_SINK: GUID = GUID::from_u128(0xe496_3d40_c743_11cd_80e5_00aa_003e_4b50);
pub const IID_IAUDIO: GUID = GUID::from_u128(0xf546_b340_c743_11cd_80e5_00aa_003e_4b50);
pub const IID_IAUDIO_DEST: GUID = GUID::from_u128(0x2ec3_4da0_c743_11cd_80e5_00aa_003e_4b50);
pub const IID_IAUDIO_DEST_NOTIFY_SINK: GUID = GUID::from_u128(0xacb0_8c00_c743_11cd_80e5_00aa_003e_4b50);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageW {
	pub language_id: u16,
	pub sz_dialect: [u16; LANG_LEN],
}

impl Default for LanguageW {
	fn default() -> Self {
		Self { language_id: 0, sz_dialect: [0; LANG_LEN] }
	}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TtsModeInfoW {
	pub g_engine: GUID,
	pub sz_mfg_name: [u16; SVFN_LEN],
	pub sz_product_name: [u16; SVFN_LEN],
	pub g_mode_id: GUID,
	pub sz_mode_name: [u16; SVFN_LEN],
	pub language: LanguageW,
	pub sz_speaker: [u16; SVFN_LEN],
	pub sz_style: [u16; SVFN_LEN],
	pub w_gender: u16,
	pub w_age: u16,
	pub dw_features: u32,
	pub dw_interfaces: u32,
	pub dw_engine_features: u32,
}

impl Default for TtsModeInfoW {
	fn default() -> Self {
		Self {
			g_engine: GUID::zeroed(),
			sz_mfg_name: [0; SVFN_LEN],
			sz_product_name: [0; SVFN_LEN],
			g_mode_id: GUID::zeroed(),
			sz_mode_name: [0; SVFN_LEN],
			language: LanguageW::default(),
			sz_speaker: [0; SVFN_LEN],
			sz_style: [0; SVFN_LEN],
			w_gender: 0,
			w_age: 0,
			dw_features: 0,
			dw_interfaces: 0,
			dw_engine_features: 0,
		}
	}
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SData {
	pub p_data: *mut c_void,
	pub dw_size: u32,
}

#[repr(C)]
pub struct IUnknownHeader<V> {
	pub vtbl: *const V,
}

#[repr(C)]
pub struct IUnknownVtbl {
	pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
	pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
	pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
pub struct ITTSEnumWVtbl {
	pub base: IUnknownVtbl,
	pub Next: unsafe extern "system" fn(*mut c_void, u32, *mut TtsModeInfoW, *mut u32) -> HRESULT,
	pub Skip: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
	pub Reset: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub Clone: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
	pub Select: unsafe extern "system" fn(*mut c_void, GUID, *mut *mut c_void, *mut c_void) -> HRESULT,
}

#[repr(C)]
pub struct ITTSCentralWVtbl {
	pub base: IUnknownVtbl,
	pub Inject: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
	pub ModeGet: unsafe extern "system" fn(*mut c_void, *mut TtsModeInfoW) -> HRESULT,
	pub Phoneme: unsafe extern "system" fn(*mut c_void, i32, u32, SData, *mut SData) -> HRESULT,
	pub PosnGet: unsafe extern "system" fn(*mut c_void, *mut u64) -> HRESULT,
	pub TextData: unsafe extern "system" fn(*mut c_void, i32, u32, SData, *mut c_void, GUID) -> HRESULT,
	pub ToFileTime: unsafe extern "system" fn(*mut c_void, *mut u64, *mut FILETIME) -> HRESULT,
	pub AudioPause: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub AudioResume: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub AudioReset: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub Register: unsafe extern "system" fn(*mut c_void, *mut c_void, GUID, *mut u32) -> HRESULT,
	pub UnRegister: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
}

#[repr(C)]
pub struct ITTSAttributesWVtbl {
	pub base: IUnknownVtbl,
	pub PitchGet: unsafe extern "system" fn(*mut c_void, *mut u16) -> HRESULT,
	pub PitchSet: unsafe extern "system" fn(*mut c_void, u16) -> HRESULT,
	pub RealTimeGet: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
	pub RealTimeSet: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
	pub SpeedGet: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
	pub SpeedSet: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
	pub VolumeGet: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
	pub VolumeSet: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
}

#[repr(C)]
pub struct ITTSNotifySinkWVtbl {
	pub base: IUnknownVtbl,
	pub AttribChanged: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
	pub AudioStart: unsafe extern "system" fn(*mut c_void, u64) -> HRESULT,
	pub AudioStop: unsafe extern "system" fn(*mut c_void, u64) -> HRESULT,
	pub Visual: unsafe extern "system" fn(*mut c_void, u64, u16, u16, u32, *const c_void) -> HRESULT,
}

#[repr(C)]
pub struct ITTSBufNotifySinkVtbl {
	pub base: IUnknownVtbl,
	pub TextDataDone: unsafe extern "system" fn(*mut c_void, u64, u32) -> HRESULT,
	pub TextDataStarted: unsafe extern "system" fn(*mut c_void, u64) -> HRESULT,
	pub BookMark: unsafe extern "system" fn(*mut c_void, u64, u32) -> HRESULT,
	pub WordPosition: unsafe extern "system" fn(*mut c_void, u64, u32) -> HRESULT,
}

#[repr(C)]
pub struct IAudioVtbl {
	pub base: IUnknownVtbl,
	pub Flush: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub LevelGet: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
	pub LevelSet: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
	pub PassNotify: unsafe extern "system" fn(*mut c_void, *mut c_void, GUID) -> HRESULT,
	pub PosnGet: unsafe extern "system" fn(*mut c_void, *mut u64) -> HRESULT,
	pub Claim: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub UnClaim: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub Start: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub Stop: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub TotalGet: unsafe extern "system" fn(*mut c_void, *mut u64) -> HRESULT,
	pub ToFileTime: unsafe extern "system" fn(*mut c_void, *const u64, *mut FILETIME) -> HRESULT,
	pub WaveFormatGet: unsafe extern "system" fn(*mut c_void, *mut SData) -> HRESULT,
	pub WaveFormatSet: unsafe extern "system" fn(*mut c_void, SData) -> HRESULT,
}

#[repr(C)]
pub struct IAudioDestVtbl {
	pub base: IUnknownVtbl,
	pub FreeSpace: unsafe extern "system" fn(*mut c_void, *mut u32, *mut BOOL) -> HRESULT,
	pub DataSet: unsafe extern "system" fn(*mut c_void, *const c_void, u32) -> HRESULT,
	pub BookMark: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
}

#[repr(C)]
pub struct IAudioDestNotifySinkVtbl {
	pub base: IUnknownVtbl,
	pub AudioStop: unsafe extern "system" fn(*mut c_void, u16) -> HRESULT,
	pub AudioStart: unsafe extern "system" fn(*mut c_void) -> HRESULT,
	pub FreeSpace: unsafe extern "system" fn(*mut c_void, u32, BOOL) -> HRESULT,
	pub BookMark: unsafe extern "system" fn(*mut c_void, u32, BOOL) -> HRESULT,
}

/// Calls `IUnknown::Release` on a raw COM interface pointer if non-null.
pub unsafe fn com_release(ptr: *mut c_void) {
	if !ptr.is_null() {
		unsafe {
			let header = ptr.cast::<IUnknownHeader<IUnknownVtbl>>();
			((*(*header).vtbl).Release)(ptr);
		}
	}
}

/// Calls `IUnknown::AddRef` on a raw COM interface pointer if non-null.
pub unsafe fn com_add_ref(ptr: *mut c_void) {
	if !ptr.is_null() {
		unsafe {
			let header = ptr.cast::<IUnknownHeader<IUnknownVtbl>>();
			((*(*header).vtbl).AddRef)(ptr);
		}
	}
}

/// Calls `IUnknown::QueryInterface` on a raw COM interface pointer.
pub unsafe fn com_query_interface(ptr: *mut c_void, iid: &GUID) -> Result<*mut c_void, HRESULT> {
	let mut out: *mut c_void = ptr::null_mut();
	let hr = unsafe {
		let header = ptr.cast::<IUnknownHeader<IUnknownVtbl>>();
		((*(*header).vtbl).QueryInterface)(ptr, iid, &raw mut out)
	};
	if hr.is_ok() && !out.is_null() { Ok(out) } else { Err(hr) }
}

/// Formats a GUID as the registry-style `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` string.
pub fn format_guid(guid: &GUID) -> String {
	format!("{guid:?}")
}

/// Reads a null-terminated UTF-16 string from a fixed-size SAPI 4 buffer.
pub fn wide_buf_to_string(buf: &[u16]) -> String {
	let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
	String::from_utf16_lossy(&buf[..end])
}

#[cfg(test)]
mod tests {
	use std::mem::{offset_of, size_of};

	use super::*;

	#[test]
	fn struct_layouts_match_sapi4_abi() {
		assert_eq!(size_of::<LanguageW>(), 130);
		assert_eq!(offset_of!(TtsModeInfoW, g_engine), 0);
		assert_eq!(offset_of!(TtsModeInfoW, sz_mfg_name), 16);
		assert_eq!(offset_of!(TtsModeInfoW, sz_product_name), 540);
		assert_eq!(offset_of!(TtsModeInfoW, g_mode_id), 1064);
		assert_eq!(offset_of!(TtsModeInfoW, sz_mode_name), 1080);
		assert_eq!(offset_of!(TtsModeInfoW, language), 1604);
		assert_eq!(offset_of!(TtsModeInfoW, sz_speaker), 1734);
		assert_eq!(offset_of!(TtsModeInfoW, sz_style), 2258);
		assert_eq!(offset_of!(TtsModeInfoW, w_gender), 2782);
		assert_eq!(offset_of!(TtsModeInfoW, w_age), 2784);
		assert_eq!(offset_of!(TtsModeInfoW, dw_features), 2788);
		assert_eq!(offset_of!(TtsModeInfoW, dw_interfaces), 2792);
		assert_eq!(offset_of!(TtsModeInfoW, dw_engine_features), 2796);
		assert_eq!(size_of::<TtsModeInfoW>(), 2800);
		assert_eq!(size_of::<SData>(), 2 * size_of::<usize>());
	}
}
