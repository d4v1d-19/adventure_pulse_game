//! Copia recortada de quad-snd (ver README.md).

#![allow(warnings)]

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "coreaudio_snd.rs"]
mod snd;

#[cfg(target_os = "windows")]
#[path = "wasapi_snd.rs"]
mod snd;

#[cfg(target_arch = "wasm32")]
#[path = "web_snd.rs"]
mod snd;

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_arch = "wasm32"
)))]
#[path = "dummy_snd.rs"]
mod snd;

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
mod mixer;

pub use snd::{resume, AudioContext, Sound};

pub struct PlaySoundParams {
    pub looped: bool,
    pub volume: f32,
}
