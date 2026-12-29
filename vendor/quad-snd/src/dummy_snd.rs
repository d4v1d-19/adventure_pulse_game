use crate::PlaySoundParams;

pub struct AudioContext;

pub fn resume() {}

impl AudioContext {
    pub fn new() -> AudioContext {
        AudioContext
    }
}

pub struct Sound;

impl Sound {
    pub fn load(_ctx: &AudioContext, _data: &[u8]) -> Sound {
        Sound
    }
    pub fn is_loaded(&self) -> bool {
        true
    }
    pub fn play(&self, _ctx: &AudioContext, _params: PlaySoundParams) {}
    pub fn stop(&self, _ctx: &AudioContext) {}
    pub fn set_volume(&self, _ctx: &AudioContext, _volume: f32) {}
    pub fn delete(&self, _ctx: &AudioContext) {}
}
