//! Decodes xHE-AAC with Audio Toolbox, which has been able to since macOS Catalina.
use std::{ffi::c_void, ptr, ptr::NonNull};

use anyhow::{Context, Result, bail};
use objc2_audio_toolbox::{
	AudioConverterDispose, AudioConverterFillComplexBuffer, AudioConverterNew, AudioConverterRef,
	AudioConverterSetProperty, kAudioConverterDecompressionMagicCookie,
};
use objc2_core_audio_types::{
	AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioStreamPacketDescription,
	kAudioFormatFlagsNativeFloatPacked, kAudioFormatLinearPCM, kAudioFormatMPEGD_USAC,
};
use rodio::{ChannelCount, SampleRate};

use crate::xhe_aac::Config;

/// Twice the longest an xHE-AAC frame can be, so the converter always runs out of input before room.
const MAX_FRAMES: u32 = 8192;
const SAMPLE_BITS: u32 = 32;
/// Has the converter hand over what it has so far, where zero packets without an error would end the stream.
const NO_MORE_INPUT: i32 = i32::from_be_bytes(*b"more");

pub struct FrameDecoder {
	converter: AudioConverterRef,
	channels: ChannelCount,
	sample_rate: SampleRate,
	output: Vec<f32>,
}

// SAFETY: a converter may be used from any thread, one at a time, and only its owner has this one.
unsafe impl Send for FrameDecoder {}

impl FrameDecoder {
	pub fn new(config: &Config) -> Result<Self> {
		let channels = u32::from(config.channels.get());
		let frame_bytes = channels * SAMPLE_BITS / 8;
		let input = AudioStreamBasicDescription {
			mSampleRate: f64::from(config.sample_rate.get()),
			mFormatID: kAudioFormatMPEGD_USAC,
			mFormatFlags: 0,
			mBytesPerPacket: 0,
			mFramesPerPacket: 0,
			mBytesPerFrame: 0,
			mChannelsPerFrame: channels,
			mBitsPerChannel: 0,
			mReserved: 0,
		};
		let output = AudioStreamBasicDescription {
			mFormatID: kAudioFormatLinearPCM,
			mFormatFlags: kAudioFormatFlagsNativeFloatPacked,
			mBytesPerPacket: frame_bytes,
			mFramesPerPacket: 1,
			mBytesPerFrame: frame_bytes,
			mBitsPerChannel: SAMPLE_BITS,
			..input
		};
		let mut converter = ptr::null_mut();
		check("make a decoder", unsafe {
			AudioConverterNew(NonNull::from(&input), NonNull::from(&output), NonNull::from(&mut converter))
		})?;
		let decoder = Self {
			converter,
			channels: config.channels,
			sample_rate: config.sample_rate,
			output: vec![0.0; (MAX_FRAMES * channels) as usize],
		};
		let cookie = elementary_stream_descriptor(&config.bytes)?;
		check("configure the decoder", unsafe {
			AudioConverterSetProperty(
				converter,
				kAudioConverterDecompressionMagicCookie,
				u32::try_from(cookie.len())?,
				NonNull::from(&*cookie).cast(),
			)
		})?;
		Ok(decoder)
	}

	pub const fn channels(&self) -> ChannelCount {
		self.channels
	}

	pub const fn sample_rate(&self) -> SampleRate {
		self.sample_rate
	}

	/// Adds what `packet` decodes to onto `decoded`.
	pub fn decode(&mut self, packet: &[u8], decoded: &mut Vec<f32>) -> Result<()> {
		let mut input = Input {
			packet: Some(packet),
			description: AudioStreamPacketDescription {
				mStartOffset: 0,
				mVariableFramesInPacket: 0,
				mDataByteSize: u32::try_from(packet.len())?,
			},
		};
		let channels = u32::from(self.channels.get());
		let mut frames = MAX_FRAMES;
		let mut output = AudioBufferList {
			mNumberBuffers: 1,
			mBuffers: [AudioBuffer {
				mNumberChannels: channels,
				mDataByteSize: u32::try_from(size_of_val(&*self.output))?,
				mData: self.output.as_mut_ptr().cast(),
			}],
		};
		let status = unsafe {
			AudioConverterFillComplexBuffer(
				self.converter,
				Some(supply_packet),
				(&raw mut input).cast(),
				NonNull::from(&mut frames),
				NonNull::from(&mut output),
				ptr::null_mut(),
			)
		};
		if status != NO_MORE_INPUT {
			check("decode a frame", status)?;
		}
		decoded.extend_from_slice(&self.output[..(frames * channels) as usize]);
		Ok(())
	}
}

impl Drop for FrameDecoder {
	fn drop(&mut self) {
		unsafe { AudioConverterDispose(self.converter) };
	}
}

struct Input<'a> {
	packet: Option<&'a [u8]>,
	description: AudioStreamPacketDescription,
}

/// Gives the converter the one packet in `data`, an [`Input`] that outlives the call that asks for it.
unsafe extern "C-unwind" fn supply_packet(
	_converter: AudioConverterRef,
	packets: NonNull<u32>,
	buffers: NonNull<AudioBufferList>,
	descriptions: *mut *mut AudioStreamPacketDescription,
	data: *mut c_void,
) -> i32 {
	unsafe {
		let input = &mut *data.cast::<Input>();
		let Some(packet) = input.packet.take() else {
			packets.write(0);
			return NO_MORE_INPUT;
		};
		packets.write(1);
		let buffer = &mut (*buffers.as_ptr()).mBuffers[0];
		buffer.mData = packet.as_ptr().cast_mut().cast();
		buffer.mDataByteSize = input.description.mDataByteSize;
		if !descriptions.is_null() {
			*descriptions = &raw mut input.description;
		}
	}
	0
}

/// Wraps an `AudioSpecificConfig` as an MP4 file's `esds` box does, since Audio Toolbox turns it down on its own.
fn elementary_stream_descriptor(config: &[u8]) -> Result<Vec<u8>> {
	const MPEG4_AUDIO: u8 = 0x40;
	const AUDIO_STREAM: u8 = 0x15;
	// No stream number or flags, then the kind of stream, then buffer size and bit rates, which may be left at zero.
	let decoder = [&[MPEG4_AUDIO, AUDIO_STREAM][..], &[0; 11], descriptor(0x05, config)?.as_slice()].concat();
	descriptor(
		0x03,
		&[&[0; 3][..], descriptor(0x04, &decoder)?.as_slice(), descriptor(0x06, &[0x02])?.as_slice()].concat(),
	)
}

fn descriptor(tag: u8, body: &[u8]) -> Result<Vec<u8>> {
	// A length is written seven bits to a byte, and the top bit says another byte follows.
	let high = u8::try_from(body.len() >> 7).ok().filter(|high| *high < 0x80);
	let high = high.context("the xHE-AAC configuration is too long")?;
	let low = u8::try_from(body.len() & 0x7f)?;
	Ok([&[tag, 0x80 | high, low][..], body].concat())
}

fn check(action: &str, status: i32) -> Result<()> {
	if status != 0 {
		bail!("Audio Toolbox couldn't {action} (error {status})");
	}
	Ok(())
}
