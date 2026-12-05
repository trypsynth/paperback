//! What macOS tells Paperback about audio: when the default output changes, such as when headphones are unplugged or Bluetooth ones connect.
use std::{ffi::c_void, ptr, ptr::NonNull};

use objc2_core_audio::{
	AudioObjectAddPropertyListener, AudioObjectID, AudioObjectPropertyAddress,
	kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyElementMain, kAudioObjectPropertyScopeGlobal,
	kAudioObjectSystemObject,
};

use crate::audio_player;

/// Called on a Core Audio thread, which mustn't touch the player, so the audio tick is left to move what is playing.
unsafe extern "C-unwind" fn default_output_changed(
	_object: AudioObjectID,
	_count: u32,
	_addresses: NonNull<AudioObjectPropertyAddress>,
	_data: *mut c_void,
) -> i32 {
	audio_player::note_output_change();
	0
}

/// Starts noting when macOS changes the default output, for as long as the program runs.
///
/// A stream stays on the device it was opened on, and when that device goes away Core Audio stops it for good, so without this reading and recordings stay silent until Paperback restarts.
pub fn watch_default_output() {
	let address = AudioObjectPropertyAddress {
		mSelector: kAudioHardwarePropertyDefaultOutputDevice,
		mScope: kAudioObjectPropertyScopeGlobal,
		mElement: kAudioObjectPropertyElementMain,
	};
	#[allow(clippy::cast_sign_loss, reason = "the system object's ID is 1")]
	let system = kAudioObjectSystemObject as AudioObjectID;
	// Core Audio copies the address, and the listener is never removed, so nothing here has to outlive the call.
	let status = unsafe {
		AudioObjectAddPropertyListener(system, NonNull::from(&address), Some(default_output_changed), ptr::null_mut())
	};
	if status != 0 {
		tracing::warn!(status, "audio: couldn't watch for output device changes");
	}
}
