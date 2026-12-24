//! Decodes xHE-AAC with Media Foundation, whose AAC decoder has been able to since Windows 11 22H2. It is set up as Chromium does it, because Microsoft's documentation leaves xHE-AAC out.
use std::{ffi::c_void, mem, mem::ManuallyDrop, ptr, slice};

use anyhow::{Context, Result, bail};
use rodio::{ChannelCount, SampleRate};
use windows::{
	Win32::{
		Media::MediaFoundation::{
			IMFActivate, IMFMediaBuffer, IMFMediaType, IMFSample, IMFTransform, MF_E_TRANSFORM_NEED_MORE_INPUT,
			MF_E_TRANSFORM_STREAM_CHANGE, MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, MF_MT_AAC_PAYLOAD_TYPE,
			MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE,
			MF_MT_SUBTYPE, MF_MT_USER_DATA, MF_VERSION, MFAudioFormat_AAC, MFAudioFormat_Float, MFMediaType_Audio,
			MFSTARTUP_LITE, MFT_CATEGORY_AUDIO_DECODER, MFT_ENUM_FLAG, MFT_ENUM_FLAG_LOCALMFT,
			MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
			MFT_OUTPUT_DATA_BUFFER, MFT_REGISTER_TYPE_INFO,
		},
		System::{
			Com::CoTaskMemFree,
			LibraryLoader::{GetProcAddress, LoadLibraryW},
		},
	},
	core::{GUID, HRESULT, Interface, PCSTR, s, w},
};

use crate::xhe_aac::Config;

const RAW_FRAMES: u8 = 0;
const UNKNOWN_PROFILE: u8 = 0xfe;
/// The samples in most frames. It only has to be plausible, since the decoder's timestamps go unused.
const FRAME_SAMPLES: i64 = 1024;
/// Media Foundation counts time in units of 100 nanoseconds.
const UNITS_PER_SECOND: i64 = 10_000_000;

pub struct FrameDecoder {
	platform: Platform,
	transform: IMFTransform,
	channels: ChannelCount,
	sample_rate: SampleRate,
	frame_duration: i64,
	time: i64,
}

// SAFETY: Media Foundation's objects may be used from any thread, one at a time, and only their owner has these.
#[expect(clippy::non_send_fields_in_send_ty, reason = "the decoder isn't tied to a thread")]
unsafe impl Send for FrameDecoder {}

impl FrameDecoder {
	pub fn new(config: &Config) -> Result<Self> {
		let platform = Platform::load()?;
		let transform = platform.aac_decoder()?;
		let input = platform.media_type()?;
		// The end of a HEAACWAVEINFO, after its WAVEFORMATEX: payload type, profile, structure type and reserved space.
		let user_data = [&[RAW_FRAMES, 0, UNKNOWN_PROFILE, 0, 0, 0, 0, 0, 0, 0, 0, 0], &*config.bytes].concat();
		unsafe {
			input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
			input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
			input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, config.channels.get().into())?;
			input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, config.sample_rate.get())?;
			input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 1)?;
			input.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, RAW_FRAMES.into())?;
			input.SetUINT32(&MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, UNKNOWN_PROFILE.into())?;
			input.SetBlob(&MF_MT_USER_DATA, &user_data)?;
			transform.SetInputType(0, &input, 0).context("Windows can't decode xHE-AAC")?;
		}
		let mut decoder = Self {
			platform,
			transform,
			channels: config.channels,
			sample_rate: config.sample_rate,
			frame_duration: FRAME_SAMPLES * UNITS_PER_SECOND / i64::from(config.sample_rate.get()),
			time: 0,
		};
		decoder.choose_output()?;
		unsafe { decoder.transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0) }?;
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
		let (sample, buffer) = self.platform.sample(u32::try_from(packet.len())?)?;
		unsafe {
			let mut data = ptr::null_mut();
			buffer.Lock(&raw mut data, None, None)?;
			ptr::copy_nonoverlapping(packet.as_ptr(), data, packet.len());
			buffer.Unlock()?;
			buffer.SetCurrentLength(u32::try_from(packet.len())?)?;
			sample.SetSampleTime(self.time)?;
			sample.SetSampleDuration(self.frame_duration)?;
			self.time += self.frame_duration;
			self.transform.ProcessInput(0, &sample, 0)?;
		}
		while self.take_output(decoded)? {}
		Ok(())
	}

	/// Adds the next decoded stretch onto `decoded`. `false` means the decoder needs another packet first.
	fn take_output(&mut self, decoded: &mut Vec<f32>) -> Result<bool> {
		let size = unsafe { self.transform.GetOutputStreamInfo(0) }?.cbSize;
		let (sample, buffer) = self.platform.sample(size)?;
		let mut output = [MFT_OUTPUT_DATA_BUFFER { pSample: ManuallyDrop::new(Some(sample)), ..Default::default() }];
		let mut status = 0;
		let result = unsafe { self.transform.ProcessOutput(0, &mut output, &raw mut status) };
		let [output] = output;
		drop(ManuallyDrop::into_inner(output.pSample));
		drop(ManuallyDrop::into_inner(output.pEvents));
		match result {
			Ok(()) => {}
			Err(err) if err.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(false),
			Err(err) if err.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
				self.choose_output()?;
				return Ok(true);
			}
			Err(err) => return Err(err.into()),
		}
		unsafe {
			let (mut data, mut len) = (ptr::null_mut(), 0);
			buffer.Lock(&raw mut data, None, Some(&raw mut len))?;
			let (samples, _) = slice::from_raw_parts(data, len as usize).as_chunks();
			decoded.extend(samples.iter().map(|sample| f32::from_le_bytes(*sample)));
			buffer.Unlock()?;
		}
		Ok(true)
	}

	/// Asks for floats, and notes the channels and sample rate they come in.
	fn choose_output(&mut self) -> Result<()> {
		for index in 0.. {
			unsafe {
				let format =
					self.transform.GetOutputAvailableType(0, index).context("the decoder doesn't offer floats")?;
				if format.GetGUID(&MF_MT_SUBTYPE)? != MFAudioFormat_Float {
					continue;
				}
				self.transform.SetOutputType(0, &format, 0)?;
				let channels = u16::try_from(format.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?)?;
				self.channels = ChannelCount::new(channels).context("no channels")?;
				let sample_rate = format.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?;
				self.sample_rate = SampleRate::new(sample_rate).context("no sample rate")?;
				return Ok(());
			}
		}
		bail!("the decoder doesn't offer floats")
	}
}

/// What Windows gives for a function looked up by name, before it is cast to what it really is.
type Function = unsafe extern "system" fn() -> isize;
type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type EnumTransforms = unsafe extern "system" fn(
	GUID,
	MFT_ENUM_FLAG,
	*const MFT_REGISTER_TYPE_INFO,
	*const MFT_REGISTER_TYPE_INFO,
	*mut *mut Option<IMFActivate>,
	*mut u32,
) -> HRESULT;
type Create = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;
type CreateBuffer = unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT;

/// Media Foundation's functions, looked up when they're needed because the N editions of Windows come without it, and Paperback wouldn't start there if it were linked to it.
struct Platform {
	enum_transforms: EnumTransforms,
	create_media_type: Create,
	create_sample: Create,
	create_buffer: CreateBuffer,
}

impl Platform {
	fn load() -> Result<Self> {
		unsafe {
			let library = LoadLibraryW(w!("mfplat.dll")).context("Media Foundation isn't installed")?;
			let find = |name: PCSTR| GetProcAddress(library, name).context("Media Foundation is missing a function");
			let startup = mem::transmute::<Function, Startup>(find(s!("MFStartup"))?);
			// Counted, and never shut down, as a book can stay open for as long as Paperback does.
			startup(MF_VERSION, MFSTARTUP_LITE).ok()?;
			Ok(Self {
				enum_transforms: mem::transmute::<Function, EnumTransforms>(find(s!("MFTEnumEx"))?),
				create_media_type: mem::transmute::<Function, Create>(find(s!("MFCreateMediaType"))?),
				create_sample: mem::transmute::<Function, Create>(find(s!("MFCreateSample"))?),
				create_buffer: mem::transmute::<Function, CreateBuffer>(find(s!("MFCreateMemoryBuffer"))?),
			})
		}
	}

	fn aac_decoder(&self) -> Result<IMFTransform> {
		let aac = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Audio, guidSubtype: MFAudioFormat_AAC };
		let flags = MFT_ENUM_FLAG(MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_LOCALMFT.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
		let (mut found, mut count) = (ptr::null_mut(), 0);
		unsafe {
			(self.enum_transforms)(
				MFT_CATEGORY_AUDIO_DECODER,
				flags,
				&raw const aac,
				ptr::null(),
				&raw mut found,
				&raw mut count,
			)
			.ok()?;
			// Every one is taken, so that each is released, and then the array they came in is freed.
			let decoders: Vec<_> = (0..count as usize).filter_map(|index| found.add(index).read()).collect();
			CoTaskMemFree(Some(found.cast_const().cast()));
			Ok(decoders.first().context("Windows has no AAC decoder")?.ActivateObject()?)
		}
	}

	fn media_type(&self) -> Result<IMFMediaType> {
		let mut created = ptr::null_mut();
		unsafe {
			(self.create_media_type)(&raw mut created).ok()?;
			Ok(IMFMediaType::from_raw(created))
		}
	}

	/// A sample with one buffer of `size` bytes in it, and that buffer.
	fn sample(&self, size: u32) -> Result<(IMFSample, IMFMediaBuffer)> {
		let (mut sample, mut buffer) = (ptr::null_mut(), ptr::null_mut());
		unsafe {
			(self.create_sample)(&raw mut sample).ok()?;
			let sample = IMFSample::from_raw(sample);
			(self.create_buffer)(size, &raw mut buffer).ok()?;
			let buffer = IMFMediaBuffer::from_raw(buffer);
			sample.AddBuffer(&buffer)?;
			Ok((sample, buffer))
		}
	}
}

#[cfg(test)]
mod tests {
	use std::{fs::File, path::Path};

	use symphonia::{
		core::{
			formats::{FormatOptions, FormatReader},
			io::{MediaSourceStream, MediaSourceStreamOptions},
		},
		default::formats::IsoMp4Reader,
	};

	use super::*;

	/// The same decoder takes AAC-LC, which every version of Windows can play, so this covers all but the codec itself.
	#[test]
	fn decodes_frames_of_aac() {
		let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/core_coder_flag.m4b");
		let stream = MediaSourceStream::new(Box::new(File::open(path).unwrap()), MediaSourceStreamOptions::default());
		let mut reader = IsoMp4Reader::try_new(stream, &FormatOptions::default()).unwrap();
		let track = reader.default_track().unwrap();
		let (track_id, sample_rate) = (track.id, track.codec_params.sample_rate.unwrap());
		// AAC-LC at 44.1 kHz in stereo, without the fixture's fault.
		let config = Config {
			bytes: Box::new([0x12, 0x10]),
			channels: ChannelCount::new(2).unwrap(),
			sample_rate: SampleRate::new(sample_rate).unwrap(),
		};
		let mut decoder = FrameDecoder::new(&config).unwrap();
		let mut samples = Vec::new();
		while let Ok(packet) = reader.next_packet() {
			if packet.track_id() == track_id {
				decoder.decode(&packet.data, &mut samples).unwrap();
			}
		}
		assert!(samples.iter().any(|sample| sample.abs() > 0.01), "decodes to sound rather than silence");
	}
}
