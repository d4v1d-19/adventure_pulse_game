use crate::PlaySoundParams;

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::Arc;

const OUT_RATE: f64 = 44100.0;

pub struct Pcm {
    /// Muestras mono.
    data: Vec<f32>,
    /// Muestras de origen por cada muestra de salida.
    step: f64,
}

enum AudioMessage {
    AddSound(u32, Pcm),
    Play(u32, bool, f32),
    StopAll(u32),
    SetVolumeAll(u32, f32),
    Delete(u32),
}

struct Voice {
    sound_id: u32,
    pos: f64,
    pcm: Arc<Pcm>,
    looped: bool,
    volume: f32,
    /// Volumen que suena ahora mismo: persigue a `volume` para no dar chasquidos.
    now: f32,
}

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Arc<Pcm>>,
    voices: Vec<Voice>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
}

impl MixerControl {
    pub fn load(&self, data: &[u8]) -> u32 {
        let id = self.sound_id.get();
        self.sound_id.set(id + 1);
        if let Some(pcm) = parse_wav(data) {
            self.send(AudioMessage::AddSound(id, pcm));
        }
        id
    }
    pub fn play(&self, sound_id: u32, p: PlaySoundParams) {
        self.send(AudioMessage::Play(sound_id, p.looped, p.volume));
    }
    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }
    pub fn set_volume_all(&self, sound_id: u32, volume: f32) {
        self.send(AudioMessage::SetVolumeAll(sound_id, volume));
    }
    pub fn delete(&self, sound_id: u32) {
        self.send(AudioMessage::Delete(sound_id));
    }
    fn send(&self, message: AudioMessage) {
        // si no hay dispositivo, nadie escucha del otro lado: el juego sigue en silencio
        let _ = self.tx.send(message);
    }
}

impl Mixer {
    pub fn new() -> (Mixer, MixerControl) {
        let (tx, rx) = mpsc::channel();
        (
            Mixer {
                rx,
                sounds: HashMap::new(),
                voices: Vec::new(),
            },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
            },
        )
    }

    /// Llena `buffer` (estéreo intercalado a 44.1 kHz).
    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32]) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, pcm) => {
                    self.sounds.insert(id, Arc::new(pcm));
                }
                AudioMessage::Play(sound_id, looped, volume) => {
                    if let Some(pcm) = self.sounds.get(&sound_id) {
                        self.voices.push(Voice {
                            sound_id,
                            pos: 0.0,
                            pcm: pcm.clone(),
                            looped,
                            volume,
                            now: volume,
                        });
                    }
                }
                AudioMessage::StopAll(id) => self.voices.retain(|v| v.sound_id != id),
                AudioMessage::SetVolumeAll(id, volume) => {
                    for v in self.voices.iter_mut().filter(|v| v.sound_id == id) {
                        v.volume = volume;
                    }
                }
                AudioMessage::Delete(id) => {
                    self.voices.retain(|v| v.sound_id != id);
                    self.sounds.remove(&id);
                }
            }
        }

        for s in buffer.iter_mut() {
            *s = 0.0;
        }
        self.voices.retain_mut(|v| {
            let data = &v.pcm.data;
            let n = data.len();
            if n < 2 {
                return false;
            }
            for frame in buffer.chunks_exact_mut(2) {
                if v.pos >= n as f64 {
                    if !v.looped {
                        return false;
                    }
                    v.pos -= n as f64;
                }
                let i = v.pos as usize;
                let f = (v.pos - i as f64) as f32;
                let a = data[i];
                let b = if i + 1 < n {
                    data[i + 1]
                } else if v.looped {
                    data[0]
                } else {
                    0.0
                };
                v.now += (v.volume - v.now) * 0.002;
                let s = (a + (b - a) * f) * v.now;
                frame[0] += s;
                frame[1] += s;
                v.pos += v.pcm.step;
            }
            true
        });
        // limita los picos con una curva suave
        for s in buffer.iter_mut() {
            let x = *s;
            *s = if x.abs() < 0.6 {
                x
            } else {
                x.signum() * (0.6 + 0.4 * ((x.abs() - 0.6) / 0.4).tanh())
            };
        }
    }
}

/// WAV PCM de 16 bits, mono o estéreo.
fn parse_wav(b: &[u8]) -> Option<Pcm> {
    let u16_at = |i: usize| Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]));
    let u32_at = |i: usize| {
        Some(u32::from_le_bytes([
            *b.get(i)?,
            *b.get(i + 1)?,
            *b.get(i + 2)?,
            *b.get(i + 3)?,
        ]))
    };
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut ch, mut rate) = (1usize, 22050u32);
    let mut i = 12;
    while i + 8 <= b.len() {
        let len = u32_at(i + 4)? as usize;
        let body = i + 8;
        match b.get(i..i + 4)? {
            b"fmt " => {
                ch = u16_at(body + 2)?.max(1) as usize;
                rate = u32_at(body + 4)?;
                if u16_at(body + 14)? != 16 {
                    return None;
                }
            }
            b"data" => {
                let end = (body + len).min(b.len());
                let data = b[body..end]
                    .chunks_exact(2 * ch)
                    .map(|f| {
                        let mut s = 0.0;
                        for c in f.chunks_exact(2) {
                            s += i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0;
                        }
                        s / ch as f32
                    })
                    .collect();
                return Some(Pcm {
                    data,
                    step: rate as f64 / OUT_RATE,
                });
            }
            _ => {}
        }
        i = body + len + (len & 1);
    }
    None
}
