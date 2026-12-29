use crate::mixer::{Mixer, MixerControl};
use crate::PlaySoundParams;
use std::sync::atomic::{AtomicPtr, Ordering};

#[path = "coreaudio/coreaudio.rs"]
mod coreaudio;

// bindgen lost some defines from coreaudio.rs
const _saudio_kAudioFormatLinearPCM: u32 = 1819304813; //'lpcm';
const _saudio_kLinearPCMFormatFlagIsFloat: u32 = 1 << 0;
const _saudio_kAudioFormatFlagIsPacked: u32 = 1 << 3;

use coreaudio::*;

const RATE: u32 = 44100;
const CHANNELS: u32 = 2;
const BUFFER_FRAMES: u32 = 1024;
const BUFFERS: usize = 3;

static QUEUE: AtomicPtr<::std::os::raw::c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Vuelve a arrancar la cola (iOS la detiene con una llamada o al salir de la app).
pub fn resume() {
    let q = QUEUE.load(Ordering::Relaxed);
    if !q.is_null() {
        unsafe {
            AudioQueueStart(q, std::ptr::null_mut());
        }
    }
}

unsafe extern "C" fn callback(
    user_data: *mut ::std::os::raw::c_void,
    queue: _saudio_AudioQueueRef,
    buffer: _saudio_AudioQueueBufferRef,
) {
    let mixer = &mut *(user_data as *mut Mixer);
    let samples = (*buffer).mAudioDataByteSize as usize / 4;
    let buf = std::slice::from_raw_parts_mut((*buffer).mAudioData as *mut f32, samples);
    mixer.fill_audio_buffer(buf);
    AudioQueueEnqueueBuffer(queue, buffer, 0, std::ptr::null_mut());
}

unsafe fn open(mixer: Mixer) {
    let fmt = _saudio_AudioStreamBasicDescription {
        mSampleRate: RATE as f64,
        mFormatID: _saudio_kAudioFormatLinearPCM,
        mFormatFlags: _saudio_kLinearPCMFormatFlagIsFloat | _saudio_kAudioFormatFlagIsPacked,
        mFramesPerPacket: 1,
        mChannelsPerFrame: CHANNELS,
        mBytesPerFrame: 4 * CHANNELS,
        mBytesPerPacket: 4 * CHANNELS,
        mBitsPerChannel: 32,
        mReserved: 0,
    };
    // el mezclador vive lo mismo que el juego
    let mixer = Box::into_raw(Box::new(mixer));
    let mut queue: _saudio_AudioQueueRef = std::ptr::null_mut();
    let res = AudioQueueNewOutput(
        &fmt,
        Some(callback),
        mixer as *mut _,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        &mut queue,
    );
    if res != 0 || queue.is_null() {
        drop(Box::from_raw(mixer));
        return;
    }
    for _ in 0..BUFFERS {
        let mut buf: _saudio_AudioQueueBufferRef = std::ptr::null_mut();
        let size = BUFFER_FRAMES * fmt.mBytesPerFrame;
        if AudioQueueAllocateBuffer(queue, size, &mut buf) != 0 || buf.is_null() {
            return;
        }
        (*buf).mAudioDataByteSize = size;
        std::ptr::write_bytes((*buf).mAudioData as *mut u8, 0, size as usize);
        AudioQueueEnqueueBuffer(queue, buf, 0, std::ptr::null_mut());
    }
    AudioQueueStart(queue, std::ptr::null_mut());
    QUEUE.store(queue, Ordering::Relaxed);
}

pub struct AudioContext {
    ctrl: MixerControl,
}

impl AudioContext {
    pub fn new() -> AudioContext {
        let (mixer, ctrl) = Mixer::new();
        unsafe { open(mixer) };
        AudioContext { ctrl }
    }
}

pub struct Sound {
    id: u32,
}

impl Sound {
    pub fn load(ctx: &AudioContext, data: &[u8]) -> Sound {
        Sound {
            id: ctx.ctrl.load(data),
        }
    }
    pub fn is_loaded(&self) -> bool {
        true
    }
    pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams) {
        ctx.ctrl.play(self.id, params);
    }
    pub fn stop(&self, ctx: &AudioContext) {
        ctx.ctrl.stop_all(self.id);
    }
    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.ctrl.set_volume_all(self.id, volume);
    }
    pub fn delete(&self, ctx: &AudioContext) {
        ctx.ctrl.delete(self.id);
    }
}
