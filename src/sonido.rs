//! Sonido y música, generados por código al vuelo: no hay ningún archivo de audio.
//!
//! * Efectos: cada uno es una receta corta de osciladores y ruido.
//! * Música: una canción por escenario (más título, jefes y la dimensión del portal), armada con
//!   progresiones de acordes, un motivo melódico y patrones de percusión. Tiene dos capas que
//!   suenan a la vez: la base y la intensa, que sube cuando la partida se complica.
//!
//! Las canciones se componen por partes, unos milisegundos por cuadro, para no frenar el juego.

use crate::grieta::World;
use crate::zonas::Zone;
use quad_snd::{AudioContext, PlaySoundParams, Sound};
use std::f32::consts::TAU;

const RATE: f32 = 22050.0;

// ───────────────────────────── efectos ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Sfx {
    Shoot,
    Laser,
    Lance,
    Missile,
    Zap,
    Hit,
    Boom1,
    Boom2,
    Boom3,
    Graze,
    PulseReady,
    Pulse,
    Hurt,
    ShieldBreak,
    Death,
    Fading,
    Card,
    Choose,
    Fusion,
    Deny,
    Whoosh,
    Warning,
    Victory,
    Power,
    Repair,
    Gem,
    Buy,
    Alarm,
    LanceWarn,
    LanceFire,
    Heal,
    Dock,
    Split,
    Dice,
    Portal,
    Reflect,
    Slam,
    Charge,
    Star,
    Beat,
    Read,
    Grow,
    Dive,
    // la supernova
    Shell,
    Fuse,
    Collapse,
    Nova,
    // el Prisma
    Gather7,
    Flood,
    /// El grito del Fénix.
    Cry,
    /// Una habilidad definitiva.
    Ult,
    // los disparos de tus otras versiones: campanita, cañonazo, llama, campana de trono, papel y
    // neón; y el rugido con el que llega la RAPTORA
    Chime,
    Thump,
    Flame,
    Bell,
    Flick,
    Neon,
    Roar,
    /// El tic, tac de la MINUTERA.
    Tick,
}

const ALL_SFX: [Sfx; 59] = {
    use Sfx::*;
    [
        Shoot,
        Laser,
        Lance,
        Missile,
        Zap,
        Hit,
        Boom1,
        Boom2,
        Boom3,
        Graze,
        PulseReady,
        Pulse,
        Hurt,
        ShieldBreak,
        Death,
        Fading,
        Card,
        Choose,
        Fusion,
        Deny,
        Whoosh,
        Warning,
        Victory,
        Power,
        Repair,
        Gem,
        Buy,
        Alarm,
        LanceWarn,
        LanceFire,
        Heal,
        Dock,
        Split,
        Dice,
        Portal,
        Reflect,
        Slam,
        Charge,
        Star,
        Beat,
        Read,
        Grow,
        Dive,
        Shell,
        Fuse,
        Collapse,
        Nova,
        Gather7,
        Flood,
        Cry,
        Ult,
        Chime,
        Thump,
        Flame,
        Bell,
        Flick,
        Neon,
        Roar,
        Tick,
    ]
};

impl Sfx {
    /// (volumen, segundos mínimos entre dos iguales, variantes)
    fn mix(self) -> (f32, f32, usize) {
        match self {
            Sfx::Shoot => (0.13, 0.075, 3),
            Sfx::Laser => (0.16, 0.11, 1),
            Sfx::Lance => (0.42, 0.2, 1),
            Sfx::Missile => (0.2, 0.1, 2),
            Sfx::Zap => (0.24, 0.09, 3),
            Sfx::Hit => (0.15, 0.05, 3),
            Sfx::Boom1 => (0.34, 0.05, 4),
            Sfx::Boom2 => (0.5, 0.08, 3),
            Sfx::Boom3 => (0.75, 0.2, 2),
            Sfx::Graze => (0.2, 0.06, 3),
            Sfx::Gem => (0.2, 0.045, 8),
            Sfx::Reflect => (0.3, 0.07, 2),
            Sfx::PulseReady | Sfx::Heal | Sfx::Dock => (0.35, 0.25, 1),
            Sfx::Pulse | Sfx::Death | Sfx::Hurt => (0.7, 0.2, 1),
            Sfx::Warning | Sfx::Alarm => (0.4, 0.5, 1),
            Sfx::LanceWarn => (0.26, 0.3, 1),
            Sfx::LanceFire => (0.4, 0.15, 1),
            Sfx::Victory | Sfx::Fusion | Sfx::Portal => (0.55, 0.4, 1),
            Sfx::Slam => (0.55, 0.2, 1),
            Sfx::Beat | Sfx::Dive => (0.7, 0.3, 1),
            Sfx::Read => (0.24, 0.12, 1),
            Sfx::Shell => (0.6, 0.4, 1),
            Sfx::Fuse => (0.46, 0.09, 6),
            Sfx::Collapse => (0.85, 1.0, 1),
            Sfx::Nova => (1.0, 1.0, 1),
            Sfx::Gather7 => (0.6, 1.0, 1),
            Sfx::Flood => (0.62, 0.4, 1),
            Sfx::Cry => (0.62, 1.0, 1),
            Sfx::Ult => (0.85, 1.0, 1),
            Sfx::Chime => (0.12, 0.10, 4),
            Sfx::Thump => (0.24, 0.16, 2),
            Sfx::Flame => (0.15, 0.10, 3),
            Sfx::Bell => (0.22, 0.22, 3),
            Sfx::Flick => (0.15, 0.09, 3),
            Sfx::Neon => (0.11, 0.09, 4),
            Sfx::Tick => (0.15, 0.08, 2),
            Sfx::Roar => (0.9, 1.0, 1),
            _ => (0.42, 0.1, 1),
        }
    }
}

#[derive(Clone, Copy)]
enum Wave {
    /// Cuadrada con ese ciclo de trabajo.
    Sq(f32),
    Tri,
    Saw,
    Sin,
}

fn osc(w: Wave, ph: f32) -> f32 {
    match w {
        Wave::Sq(d) => {
            if ph < d {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Tri => 4.0 * (ph - 0.5).abs() - 1.0,
        Wave::Saw => 2.0 * ph - 1.0,
        Wave::Sin => (ph * TAU).sin(),
    }
}

/// Generador de números propio: el del juego no debe cambiar por culpa del sonido.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }
}

/// Lienzo de audio donde se van sumando sonidos.
struct Tape {
    s: Vec<f32>,
    rng: Rng,
}

impl Tape {
    fn new(secs: f32, seed: u32) -> Tape {
        Tape {
            s: vec![0.0; (secs * RATE) as usize],
            rng: Rng(seed.wrapping_mul(2654435761) | 1),
        }
    }

    /// Tono que va de `f0` a `f1` con ataque corto y caída exponencial.
    fn tone(&mut self, at: f32, dur: f32, f0: f32, f1: f32, w: Wave, vol: f32) -> &mut Self {
        let start = (at * RATE) as usize;
        let n = (dur * RATE) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let Some(o) = self.s.get_mut(start + i) else { break };
            let k = i as f32 / n as f32;
            let f = f0 * (f1 / f0).powf(k);
            ph = (ph + f / RATE).fract();
            let env = (i as f32 / 60.0).min(1.0) * (1.0 - k).powi(2);
            *o += osc(w, ph) * env * vol;
        }
        self
    }

    /// Ruido filtrado: el corte va de `c0` a `c1` Hz.
    fn noise(&mut self, at: f32, dur: f32, c0: f32, c1: f32, vol: f32) -> &mut Self {
        let start = (at * RATE) as usize;
        let n = (dur * RATE) as usize;
        let (mut lp, mut lp2) = (0.0f32, 0.0f32);
        for i in 0..n {
            let x = self.rng.next() * 2.0 - 1.0;
            let Some(o) = self.s.get_mut(start + i) else { break };
            let k = i as f32 / n as f32;
            let c = c0 * (c1 / c0).powf(k);
            let a = 1.0 - (-TAU * c / RATE).exp();
            lp += (x - lp) * a;
            lp2 += (lp - lp2) * a;
            let env = (i as f32 / 30.0).min(1.0) * (1.0 - k).powi(2);
            *o += lp2 * env * vol * 1.6;
        }
        self
    }

    /// Notas seguidas (en semitonos desde La4), una cada `step` segundos.
    fn run(&mut self, at: f32, step: f32, dur: f32, notes: &[i32], w: Wave, vol: f32) -> &mut Self {
        for (i, n) in notes.iter().enumerate() {
            let f = 440.0 * 2f32.powf(*n as f32 / 12.0);
            self.tone(at + i as f32 * step, dur, f, f, w, vol);
        }
        self
    }

    fn wav(&self) -> Vec<u8> {
        wav(&self.s)
    }
}

fn wav(s: &[f32]) -> Vec<u8> {
    let bytes = s.len() as u32 * 2;
    let rate = RATE as u32;
    let mut v = Vec::with_capacity(44 + s.len() * 2);
    v.extend(b"RIFF");
    v.extend((36 + bytes).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(rate.to_le_bytes());
    v.extend((rate * 2).to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(bytes.to_le_bytes());
    for x in s {
        // curva suave en los picos
        let y = if x.abs() < 0.7 {
            *x
        } else {
            x.signum() * (0.7 + 0.3 * ((x.abs() - 0.7) / 0.3).tanh())
        };
        v.extend(((y * 32000.0) as i16).to_le_bytes());
    }
    v
}

/// La receta de cada efecto. `k` es la variante.
fn cook(fx: Sfx, k: usize) -> Tape {
    use Wave::*;
    let v = k as f32;
    let seed = fx as u32 * 97 + k as u32 * 13 + 5;
    let t = |secs: f32| Tape::new(secs, seed);
    let mut o;
    match fx {
        Sfx::Shoot => {
            o = t(0.09);
            o.tone(0.0, 0.08, 1150.0 + v * 70.0, 330.0, Sq(0.25), 0.55)
                .noise(0.0, 0.03, 6000.0, 2000.0, 0.25);
        }
        Sfx::Chime => {
            // una caja de música que se queda sin cuerda
            let f = 440.0 * 2f32.powf([12.0, 15.0, 19.0, 22.0][k % 4] / 12.0);
            o = t(0.30);
            o.tone(0.0, 0.28, f, f, Sin, 0.5)
                .tone(0.0, 0.10, f * 2.76, f * 2.76, Sin, 0.16)
                .tone(0.0, 0.04, f * 2.0, f, Tri, 0.22);
        }
        Sfx::Thump => {
            o = t(0.30);
            o.noise(0.0, 0.22, 1900.0 - v * 300.0, 150.0, 1.1)
                .tone(0.0, 0.20, 190.0 - v * 22.0, 44.0, Tri, 1.0)
                .noise(0.0, 0.03, 7000.0, 2500.0, 0.5);
        }
        Sfx::Flame => {
            o = t(0.20);
            o.noise(0.0, 0.19, 800.0 + v * 240.0, 2600.0, 0.95)
                .tone(0.0, 0.16, 96.0 + v * 9.0, 68.0, Saw, 0.16);
        }
        Sfx::Bell => {
            // bronce: los armónicos no caen en su lugar
            let f = [196.0, 220.0, 247.0][k % 3];
            o = t(0.62);
            for (m, a, d) in [
                (1.0, 0.42, 0.60),
                (2.0, 0.26, 0.44),
                (2.41, 0.20, 0.36),
                (3.01, 0.14, 0.26),
                (4.52, 0.10, 0.16),
            ] {
                o.tone(0.0, d, f * m, f * m * 0.995, Sin, a);
            }
            o.noise(0.0, 0.03, 5200.0, 1800.0, 0.35);
        }
        Sfx::Flick => {
            o = t(0.11);
            o.noise(0.0, 0.06, 9000.0, 3000.0, 0.8)
                .noise(0.035, 0.07, 3200.0 + v * 700.0, 7600.0, 0.55)
                .tone(0.0, 0.03, 1500.0 + v * 160.0, 700.0, Tri, 0.2);
        }
        Sfx::Neon => {
            let f = 440.0 * 2f32.powf([9.0, 12.0, 16.0, 21.0][k % 4] / 12.0);
            o = t(0.14);
            o.tone(0.0, 0.12, f, f, Sq(0.5), 0.34)
                .tone(0.0, 0.12, f * 1.5, f * 1.5, Sq(0.25), 0.15)
                .tone(0.0, 0.035, f * 3.0, f, Saw, 0.2);
        }
        Sfx::Tick => {
            // tic, tac: un golpecito seco, más alto uno que otro
            let f = if k % 2 == 0 { 2300.0 } else { 1650.0 };
            o = t(0.08);
            o.tone(0.0, 0.016, f, f * 0.8, Sq(0.5), 0.5)
                .noise(0.0, 0.028, 6500.0, 2400.0, 0.55)
                .tone(0.012, 0.055, f * 0.5, f * 0.46, Tri, 0.24);
        }
        Sfx::Roar => {
            o = t(1.5);
            o.tone(0.0, 1.4, 210.0, 62.0, Saw, 0.55)
                .tone(0.0, 1.4, 137.0, 47.0, Sq(0.4), 0.42)
                .tone(0.02, 0.6, 560.0, 170.0, Saw, 0.24)
                .noise(0.0, 1.4, 1700.0, 260.0, 1.2);
        }
        Sfx::Laser => {
            o = t(0.16);
            o.tone(0.0, 0.16, 330.0, 300.0, Saw, 0.4)
                .tone(0.0, 0.16, 664.0, 590.0, Sq(0.3), 0.3);
        }
        Sfx::Lance => {
            o = t(0.42);
            o.tone(0.0, 0.4, 1800.0, 120.0, Saw, 0.5)
                .tone(0.0, 0.4, 905.0, 62.0, Sq(0.5), 0.4)
                .noise(0.0, 0.3, 7000.0, 500.0, 0.5);
        }
        Sfx::Missile => {
            o = t(0.26);
            o.noise(0.0, 0.25, 900.0 + v * 200.0, 5200.0, 0.7)
                .tone(0.0, 0.2, 180.0, 420.0, Tri, 0.4);
        }
        Sfx::Zap => {
            o = t(0.17);
            for i in 0..6 {
                let at = i as f32 * 0.021;
                let f = 700.0 + o.rng.next() * 2600.0;
                o.tone(at, 0.028, f, f * 0.5, Sq(0.2), 0.55);
            }
            o.noise(0.0, 0.12, 8000.0, 3000.0, 0.35);
        }
        Sfx::Hit => {
            o = t(0.05);
            o.noise(0.0, 0.045, 5200.0 + v * 900.0, 1600.0, 0.8)
                .tone(0.0, 0.03, 620.0 + v * 90.0, 300.0, Sq(0.5), 0.3);
        }
        Sfx::Boom1 => {
            o = t(0.28);
            o.noise(0.0, 0.26, 3600.0 - v * 500.0, 260.0, 1.0)
                .tone(0.0, 0.16, 230.0 - v * 18.0, 48.0, Tri, 0.8);
        }
        Sfx::Boom2 => {
            o = t(0.55);
            o.noise(0.0, 0.52, 2600.0 - v * 400.0, 120.0, 1.2)
                .tone(0.0, 0.32, 170.0 - v * 14.0, 34.0, Tri, 1.0)
                .noise(0.05, 0.12, 6000.0, 1500.0, 0.4);
        }
        Sfx::Boom3 => {
            o = t(1.5);
            o.noise(0.0, 1.45, 2200.0, 60.0, 1.4)
                .tone(0.0, 0.8, 130.0, 26.0, Sin, 1.1)
                .noise(0.1, 0.4, 5000.0, 400.0, 0.5)
                .noise(0.28, 0.6, 1400.0, 90.0, 0.8);
        }
        Sfx::Graze => {
            o = t(0.07);
            o.tone(0.0, 0.065, 2100.0 + v * 260.0, 3100.0, Sin, 0.6)
                .noise(0.0, 0.03, 9000.0, 6000.0, 0.2);
        }
        Sfx::PulseReady => {
            o = t(0.5);
            o.run(0.0, 0.07, 0.34, &[3, 7, 10, 15], Tri, 0.5)
                .run(0.0, 0.07, 0.1, &[15, 19, 22, 27], Sq(0.25), 0.12);
        }
        Sfx::Pulse => {
            o = t(1.1);
            o.tone(0.0, 1.0, 60.0, 520.0, Sin, 0.7)
                .tone(0.0, 0.7, 880.0, 90.0, Saw, 0.35)
                .noise(0.0, 1.0, 400.0, 7000.0, 0.8)
                .tone(0.0, 0.5, 110.0, 36.0, Tri, 0.8);
        }
        Sfx::Hurt => {
            o = t(0.6);
            o.tone(0.0, 0.5, 420.0, 60.0, Sq(0.5), 0.6)
                .noise(0.0, 0.45, 4200.0, 200.0, 1.1)
                .tone(0.0, 0.3, 160.0, 40.0, Tri, 0.8);
        }
        Sfx::ShieldBreak => {
            o = t(0.5);
            for i in 0..7 {
                let f = 1200.0 + o.rng.next() * 2600.0;
                o.tone(i as f32 * 0.03, 0.2, f, f * 0.93, Sin, 0.28);
            }
            o.noise(0.0, 0.3, 9000.0, 2500.0, 0.6);
        }
        Sfx::Death => {
            o = t(1.8);
            o.noise(0.0, 1.7, 3000.0, 50.0, 1.5)
                .tone(0.0, 1.4, 500.0, 28.0, Saw, 0.5)
                .tone(0.0, 0.9, 120.0, 24.0, Sin, 1.0);
        }
        Sfx::Fading => {
            // una ventaja está por acabarse
            o = t(0.24);
            o.run(0.0, 0.09, 0.09, &[10, 5], Sq(0.25), 0.35);
        }
        Sfx::Card => {
            o = t(0.5);
            o.run(0.0, 0.05, 0.3, &[0, 4, 7, 12, 16], Tri, 0.4)
                .noise(0.0, 0.12, 2500.0, 8000.0, 0.3);
        }
        Sfx::Choose => {
            o = t(0.45);
            o.run(0.0, 0.08, 0.28, &[7, 12, 19], Sq(0.25), 0.3)
                .run(0.0, 0.08, 0.3, &[-5, 0, 7], Tri, 0.4);
        }
        Sfx::Fusion => {
            o = t(1.3);
            o.run(0.0, 0.075, 0.5, &[-5, 0, 4, 7, 12, 16, 19, 24], Tri, 0.42)
                .run(0.02, 0.075, 0.3, &[7, 12, 16, 19, 24, 28, 31, 36], Sq(0.2), 0.14)
                .tone(0.0, 0.7, 60.0, 240.0, Saw, 0.25)
                .noise(0.55, 0.6, 3000.0, 9000.0, 0.35);
        }
        Sfx::Deny => {
            o = t(0.26);
            o.run(0.0, 0.1, 0.13, &[-14, -19], Sq(0.5), 0.45);
        }
        Sfx::Whoosh => {
            o = t(0.4);
            o.noise(0.0, 0.38, 500.0, 6000.0, 0.9)
                .noise(0.12, 0.26, 5000.0, 700.0, 0.7);
        }
        Sfx::Warning => {
            o = t(1.3);
            for i in 0..3 {
                let at = i as f32 * 0.42;
                o.tone(at, 0.36, 311.0, 311.0, Saw, 0.4)
                    .tone(at, 0.36, 440.0, 440.0, Sq(0.5), 0.3);
            }
        }
        Sfx::Victory => {
            o = t(1.9);
            o.run(0.0, 0.13, 0.4, &[-9, -5, -2, 3, -2, 3, 7, 10], Sq(0.25), 0.24)
                .run(0.0, 0.13, 0.5, &[-21, -17, -14, -9, -14, -9, -5, -2], Tri, 0.45)
                .run(1.04, 0.0, 0.8, &[3, 7, 10, 15], Tri, 0.24);
        }
        Sfx::Power => {
            o = t(0.42);
            o.tone(0.0, 0.3, 280.0, 1300.0, Sq(0.25), 0.35)
                .run(0.12, 0.06, 0.2, &[12, 19, 24], Tri, 0.35);
        }
        Sfx::Repair => {
            o = t(0.6);
            o.run(0.0, 0.09, 0.4, &[-2, 3, 7, 14], Tri, 0.5);
        }
        Sfx::Gem => {
            // sube una nota por cada chispa seguida
            const UP: [i32; 8] = [12, 14, 16, 19, 21, 24, 26, 28];
            o = t(0.14);
            o.run(0.0, 0.03, 0.1, &[UP[k % 8], UP[k % 8] + 12], Tri, 0.4);
        }
        Sfx::Buy => {
            o = t(0.5);
            o.run(0.0, 0.07, 0.3, &[14, 19, 26], Sq(0.3), 0.3)
                .noise(0.0, 0.05, 9000.0, 6000.0, 0.4)
                .noise(0.14, 0.2, 9000.0, 5000.0, 0.3);
        }
        Sfx::Alarm => {
            o = t(0.62);
            for i in 0..2 {
                let at = i as f32 * 0.3;
                o.tone(at, 0.14, 660.0, 660.0, Sq(0.4), 0.35)
                    .tone(at + 0.14, 0.15, 495.0, 495.0, Sq(0.4), 0.35);
            }
        }
        Sfx::LanceWarn => {
            o = t(0.5);
            o.tone(0.0, 0.48, 380.0, 1500.0, Sin, 0.5)
                .tone(0.0, 0.48, 384.0, 1530.0, Tri, 0.4);
        }
        Sfx::LanceFire => {
            o = t(0.4);
            o.tone(0.0, 0.38, 760.0, 95.0, Saw, 0.6)
                .noise(0.0, 0.3, 6000.0, 600.0, 0.7);
        }
        Sfx::Heal => {
            o = t(0.5);
            o.run(0.0, 0.07, 0.3, &[-2, 2, 5, 10], Sin, 0.45);
        }
        Sfx::Dock => {
            o = t(0.25);
            o.tone(0.0, 0.06, 1500.0, 900.0, Sq(0.5), 0.35)
                .tone(0.05, 0.18, 210.0, 90.0, Tri, 0.8)
                .noise(0.04, 0.1, 4000.0, 800.0, 0.6);
        }
        Sfx::Split => {
            o = t(0.5);
            o.tone(0.0, 0.45, 140.0, 700.0, Saw, 0.4)
                .tone(0.0, 0.45, 147.0, 520.0, Sq(0.3), 0.3)
                .noise(0.0, 0.3, 2000.0, 300.0, 0.7);
        }
        Sfx::Dice => {
            o = t(1.4);
            for i in 0..11 {
                let at = 0.03 * i as f32 + 0.008 * (i * i) as f32;
                let f = 500.0 + o.rng.next() * 500.0;
                o.tone(at, 0.05, f, f * 0.7, Sq(0.5), 0.35)
                    .noise(at, 0.03, 5000.0, 2000.0, 0.4);
            }
        }
        Sfx::Portal => {
            o = t(1.2);
            o.tone(0.0, 1.1, 110.0, 1400.0, Sin, 0.5)
                .tone(0.0, 1.1, 113.0, 1360.0, Tri, 0.4)
                .noise(0.0, 1.1, 300.0, 6000.0, 0.7)
                .run(0.55, 0.08, 0.4, &[12, 19, 24, 31], Tri, 0.25);
        }
        Sfx::Reflect => {
            o = t(0.16);
            o.tone(0.0, 0.15, 1560.0 + v * 240.0, 2400.0, Tri, 0.6)
                .tone(0.0, 0.08, 3100.0, 3300.0, Sin, 0.3);
        }
        Sfx::Slam => {
            o = t(0.5);
            o.tone(0.0, 0.35, 120.0, 30.0, Sin, 1.1)
                .noise(0.0, 0.4, 1600.0, 90.0, 1.2)
                .tone(0.0, 0.12, 410.0, 380.0, Sq(0.5), 0.3);
        }
        Sfx::Charge => {
            o = t(0.6);
            o.tone(0.0, 0.58, 90.0, 380.0, Tri, 0.6)
                .noise(0.0, 0.5, 300.0, 2400.0, 0.4);
        }
        Sfx::Beat => {
            // dos golpes, como un corazón
            o = t(0.62);
            o.tone(0.0, 0.2, 92.0, 38.0, Sin, 1.1)
                .tone(0.24, 0.3, 80.0, 32.0, Sin, 0.9)
                .noise(0.0, 0.05, 900.0, 200.0, 0.4);
        }
        Sfx::Read => {
            o = t(0.5);
            o.tone(0.0, 0.45, 1400.0, 520.0, Sin, 0.35)
                .tone(0.0, 0.45, 1412.0, 530.0, Tri, 0.25);
        }
        Sfx::Grow => {
            o = t(0.9);
            o.run(0.0, 0.1, 0.3, &[-17, -14, -10, -5, -2, 2], Tri, 0.45)
                .tone(0.0, 0.8, 55.0, 160.0, Saw, 0.3);
        }
        Sfx::Dive => {
            // caer hacia adentro: baja sin fin (tono de Shepard corto)
            o = t(1.6);
            for k in 0..5 {
                let f = 1600.0 / crate::gfx::pow_n(2.0, k);
                o.tone(0.0, 1.5, f, f * 0.25, Sin, 0.3);
            }
            o.noise(0.0, 1.5, 5000.0, 200.0, 0.7);
        }
        Sfx::Shell => {
            // campana enorme bajo el fuego
            o = t(1.9);
            for (f, v) in [(74.0, 0.5), (111.0, 0.3), (178.0, 0.22), (296.0, 0.12)] {
                o.tone(0.0, 1.8, f, f * 0.985, Sin, v);
            }
            o.noise(0.0, 0.9, 300.0, 3200.0, 0.5)
                .noise(0.0, 0.25, 7000.0, 900.0, 0.35);
        }
        Sfx::Fuse => {
            // dos notas que se vuelven una; cada variante, más aguda
            o = t(0.75);
            let f = 294.0 * 2f32.powf([0.0, 3.0, 5.0, 7.0, 10.0, 12.0][k % 6] / 12.0);
            o.tone(0.0, 0.16, f * 0.75, f, Tri, 0.4)
                .tone(0.0, 0.16, f * 1.34, f, Tri, 0.4)
                .tone(0.12, 0.6, f, f, Sin, 0.5)
                .tone(0.12, 0.5, f * 2.0, f * 2.0, Sin, 0.25)
                .tone(0.12, 0.4, f * 3.0, f * 3.0, Sin, 0.14)
                .noise(0.1, 0.2, 5000.0, 700.0, 0.35);
        }
        Sfx::Collapse => {
            // un estallido al revés: crece y se corta de golpe
            o = t(4.6);
            o.noise(0.0, 4.6, 2600.0, 60.0, 0.9);
            for i in 0..5 {
                let f = 900.0 / crate::gfx::pow_n(2.0, i);
                o.tone(0.0, 4.6, f, f * 0.22, Sin, 0.20);
            }
            o.tone(0.0, 4.4, 58.0, 31.0, Saw, 0.22);
            o.s.reverse();
        }
        Sfx::Nova => {
            o = t(4.2);
            o.noise(0.0, 0.5, 9000.0, 2500.0, 1.0)
                .noise(0.0, 4.1, 3200.0, 45.0, 1.5)
                .noise(0.35, 2.6, 900.0, 120.0, 0.6)
                .tone(0.0, 3.4, 96.0, 24.0, Sin, 0.95)
                .tone(0.0, 1.2, 190.0, 38.0, Tri, 0.5)
                .tone(0.05, 0.9, 1400.0, 90.0, Saw, 0.18);
            for i in 0..9 {
                // réplicas
                let at = 0.5 + 0.33 * i as f32;
                o.noise(at, 0.4, 1500.0, 90.0, 0.4 * (1.0 - i as f32 * 0.09));
            }
            for f in [523.0, 784.0, 1175.0] {
                o.tone(0.1, 3.6, f, f * 0.995, Sin, 0.05);
            }
        }
        Sfx::Gather7 => {
            // siete colores, siete notas: van entrando una por una
            o = t(2.9);
            for (i, n) in [-21, -14, -9, -5, 0, 4, 11].into_iter().enumerate() {
                let f = 440.0 * 2f32.powf(n as f32 / 12.0);
                let at = 0.34 * i as f32;
                o.tone(at, 0.9, f, f, Tri, 0.26)
                    .tone(at, 0.7, f * 2.0, f * 2.0, Sin, 0.12);
            }
            let mut air = t(2.9);
            air.noise(0.0, 2.9, 5200.0, 160.0, 0.8);
            air.s.reverse();
            for (a, b) in o.s.iter_mut().zip(&air.s) {
                *a += b;
            }
        }
        Sfx::Flood => {
            // las siete a la vez, con aire de horno
            o = t(1.7);
            for (i, n) in [-21, -14, -9, -5, 0, 4, 11].into_iter().enumerate() {
                let f = 440.0 * 2f32.powf(n as f32 / 12.0);
                o.tone(0.0, 1.7, f, f * 1.004, Saw, 0.13)
                    .tone(0.0, 1.6, f * 1.006, f, Sq(0.3 + 0.05 * i as f32), 0.06);
            }
            o.noise(0.0, 1.6, 6500.0, 900.0, 0.7)
                .tone(0.0, 0.6, 130.0, 42.0, Sin, 0.7);
        }
        Sfx::Cry => {
            // un chillido que sube y se deja caer, con aleteo
            o = t(1.7);
            o.tone(0.0, 0.17, 880.0, 2500.0, Saw, 0.34)
                .tone(0.14, 1.1, 2500.0, 1080.0, Saw, 0.30)
                .tone(0.14, 1.1, 2536.0, 1112.0, Sq(0.3), 0.16)
                .tone(0.16, 0.9, 5000.0, 2240.0, Tri, 0.12)
                .noise(0.1, 1.0, 7000.0, 2200.0, 0.4);
            for i in 0..3 {
                o.noise(0.34 * i as f32, 0.36, 260.0, 1500.0, 0.9);
            }
        }
        Sfx::Ult => {
            // toma aire, un silencio cortito y el golpe
            o = t(2.2);
            o.noise(0.0, 0.30, 260.0, 7600.0, 0.55)
                .tone(0.0, 0.30, 98.0, 784.0, Saw, 0.30)
                .tone(0.0, 0.30, 147.0, 1176.0, Sq(0.3), 0.14)
                .noise(0.42, 1.2, 9000.0, 300.0, 0.95)
                .tone(0.42, 0.9, 120.0, 34.0, Sin, 0.95);
            for (i, n) in [-29, -17, -10, -5, -1, 2, 7].into_iter().enumerate() {
                let f = 440.0 * 2f32.powf(n as f32 / 12.0);
                o.tone(0.42, 1.7, f, f * 1.003, Saw, 0.17).tone(
                    0.43,
                    1.5,
                    f * 1.007,
                    f,
                    Sq(0.25 + 0.04 * i as f32),
                    0.08,
                );
            }
            o.run(0.50, 0.055, 0.40, &[2, 7, 11, 14, 19, 23, 26], Tri, 0.20);
        }
        Sfx::Star => {
            o = t(0.8);
            o.run(0.0, 0.06, 0.35, &[31, 28, 26, 24, 21, 19, 16], Sin, 0.3);
        }
    }
    o
}

// ───────────────────────────── música ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Title,
    Zone(Zone),
    Boss,
    Pocket,
    /// Dentro de un coloso.
    Inside,
    /// Una realidad alterna.
    World(World),
    /// Escenario inventado: el número es su semilla.
    Wild(u32),
    /// La canción del Corazón con la melodía de tu vuelo (el número distingue una de otra).
    Soul(u32),
    /// Adentro de la explosión.
    Blast,
    /// Adentro del agujero negro. Su segunda capa es la canción al revés: suena cuando el tiempo
    /// regresa.
    Maw,
}

thread_local! {
    /// Alturas (0..9) de la melodía que salió de tu vuelo.
    static MOTIF: std::cell::RefCell<Vec<i32>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn set_motif(m: &[i32]) {
    MOTIF.with(|x| *x.borrow_mut() = m.to_vec());
}

/// Instrumentos de la banda.
#[derive(Clone, Copy, PartialEq)]
enum Inst {
    Bass,
    Sub,
    Pad,
    Arp,
    Bell,
    Lead,
    Kick,
    Snare,
    Hat,
    Clang,
}

struct Note {
    at: u32,
    len: u32,
    f: f32,
    inst: Inst,
    vol: f32,
    /// 0 = base, 1 = intensa.
    stem: usize,
    echo: bool,
}

/// La partitura de cada canción: tonalidad, escala, acordes (grados) y estilo.
struct Sheet {
    bpm: f32,
    /// Tónica en MIDI (alrededor de Do2-Si2).
    root: i32,
    scale: [i32; 7],
    chords: [usize; 8],
    /// Un carácter por semicorchea: `x` toca, `o` octava arriba, `.` silencio.
    bass: &'static str,
    kick: &'static str,
    snare: &'static str,
    hat: &'static str,
    arp: [usize; 8],
    arp_inst: Inst,
    pad: f32,
    seed: u32,
    /// Qué tan movida es la melodía (0..1).
    busy: f32,
}

const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const LYDIAN: [i32; 7] = [0, 2, 4, 6, 7, 9, 11];
const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];

fn sheet(t: Track) -> Sheet {
    match t {
        Track::Title => Sheet {
            bpm: 96.0,
            root: 38,
            scale: MINOR,
            chords: [0, 0, 5, 5, 2, 2, 6, 6],
            bass: "x.....x...x.....",
            kick: "x.......x.......",
            snare: "................",
            hat: "....x.......x...",
            arp: [0, 2, 4, 7, 4, 2, 4, 2],
            arp_inst: Inst::Arp,
            pad: 1.0,
            seed: 11,
            busy: 0.25,
        },
        Track::Zone(Zone::Rust) => Sheet {
            bpm: 112.0,
            root: 40,
            scale: MINOR,
            chords: [0, 0, 5, 6, 0, 0, 3, 4],
            bass: "x..x..x.x..x..o.",
            kick: "x.....x.x.......",
            snare: "....x.......x..x",
            hat: "x.x.x.x.x.x.x.x.",
            arp: [0, 4, 2, 4, 0, 4, 2, 4],
            arp_inst: Inst::Arp,
            pad: 0.7,
            seed: 23,
            busy: 0.45,
        },
        Track::Zone(Zone::Coral) => Sheet {
            bpm: 104.0,
            root: 42,
            scale: DORIAN,
            chords: [0, 3, 0, 3, 2, 6, 3, 4],
            bass: "x.....x.....x...",
            kick: "x.........x.....",
            snare: "........x.......",
            hat: "..x...x...x...x.",
            arp: [0, 2, 4, 6, 7, 6, 4, 2],
            arp_inst: Inst::Bell,
            pad: 1.0,
            seed: 37,
            busy: 0.35,
        },
        Track::Zone(Zone::Station) => Sheet {
            bpm: 126.0,
            root: 36,
            scale: MINOR,
            chords: [0, 0, 5, 5, 3, 3, 6, 4],
            bass: "x.xox.xox.xox.xo",
            kick: "x...x...x...x...",
            snare: "....x.......x...",
            hat: "..x...x...x...xx",
            arp: [0, 7, 4, 7, 2, 7, 4, 7],
            arp_inst: Inst::Arp,
            pad: 0.6,
            seed: 41,
            busy: 0.5,
        },
        Track::Zone(Zone::Crystal) => Sheet {
            bpm: 100.0,
            root: 45,
            scale: LYDIAN,
            chords: [0, 1, 0, 1, 5, 4, 1, 4],
            bass: "x.......x.....x.",
            kick: "x.......x.......",
            snare: "....x.......x...",
            hat: "x..x..x.x..x..x.",
            arp: [0, 2, 4, 7, 9, 7, 4, 2],
            arp_inst: Inst::Bell,
            pad: 1.0,
            seed: 53,
            busy: 0.4,
        },
        Track::Zone(Zone::Corona) => Sheet {
            bpm: 136.0,
            root: 38,
            scale: PHRYGIAN,
            chords: [0, 0, 1, 1, 0, 0, 5, 6],
            bass: "xx.xx.xoxx.xx.xo",
            kick: "x..x..x.x..x..x.",
            snare: "....x.......x.x.",
            hat: "x.x.x.x.x.x.x.x.",
            arp: [0, 2, 4, 2, 7, 4, 2, 4],
            arp_inst: Inst::Arp,
            pad: 0.6,
            seed: 67,
            busy: 0.6,
        },
        Track::Zone(Zone::Heart) | Track::Soul(_) => Sheet {
            bpm: 144.0,
            root: 37,
            scale: MINOR,
            chords: [0, 5, 2, 6, 0, 5, 3, 4],
            bass: "x.xxx.xxx.xxx.xo",
            kick: "x...x...x...x.x.",
            snare: "....x.......x...",
            hat: "x.xxx.xxx.xxx.xx",
            arp: [0, 2, 4, 7, 9, 7, 4, 2],
            arp_inst: Inst::Arp,
            pad: 0.8,
            seed: 79,
            busy: 0.6,
        },
        // una marcha lenta y pesada: a la estrella se le acaba el tiempo
        Track::Zone(Zone::Nova) => Sheet {
            bpm: 88.0,
            root: 33,
            scale: PHRYGIAN,
            chords: [0, 0, 1, 1, 5, 5, 1, 0],
            bass: "x...x...x...x.x.",
            kick: "x.......x.x.....",
            snare: "........x.......",
            hat: "..x.x.x...x.x.x.",
            arp: [0, 4, 7, 4, 9, 7, 4, 2],
            arp_inst: Inst::Bell,
            pad: 1.3,
            seed: 131,
            busy: 0.3,
        },
        Track::Zone(Zone::Hole) => Sheet {
            bpm: 78.0,
            root: 31,
            scale: MINOR,
            chords: [0, 0, 5, 5, 3, 3, 1, 1],
            bass: "x.......x...x...",
            kick: "x.........x.....",
            snare: "................",
            hat: "....x.......x.x.",
            arp: [0, 2, 7, 4, 9, 4, 7, 2],
            arp_inst: Inst::Bell,
            pad: 1.5,
            seed: 167,
            busy: 0.22,
        },
        Track::Maw => Sheet {
            bpm: 116.0,
            root: 34,
            scale: PHRYGIAN,
            chords: [0, 1, 0, 5, 0, 1, 3, 1],
            bass: "x..xx..xx..xx.o.",
            kick: "x...x..xx...x...",
            snare: "....x.......x...",
            hat: "x.x.x.x.x.x.x.xx",
            arp: [0, 1, 4, 7, 8, 7, 4, 1],
            arp_inst: Inst::Bell,
            pad: 1.1,
            seed: 181,
            busy: 0.45,
        },
        Track::Blast => Sheet {
            bpm: 172.0,
            root: 38,
            scale: LYDIAN,
            chords: [0, 4, 5, 1, 0, 4, 5, 3],
            bass: "x.xxx.xxx.xxo.xo",
            kick: "x...x...x...x.x.",
            snare: "....x.......x..x",
            hat: "x.xxx.xxx.xxx.xx",
            arp: [0, 4, 7, 9, 11, 9, 7, 4],
            arp_inst: Inst::Arp,
            pad: 0.9,
            seed: 149,
            busy: 0.5,
        },
        Track::Zone(Zone::Sea) => Sheet {
            bpm: 96.0,
            root: 38,
            scale: DORIAN,
            chords: [0, 0, 3, 3, 5, 4, 3, 4],
            bass: "x.....x...x.....",
            kick: "x.......x.....x.",
            snare: "....x.......x...",
            hat: "..x..x..x..x..x.",
            arp: [0, 4, 7, 9, 7, 4, 2, 4],
            arp_inst: Inst::Bell,
            pad: 1.3,
            seed: 211,
            busy: 0.35,
        },
        Track::Zone(Zone::City) => Sheet {
            bpm: 112.0,
            root: 36,
            scale: MINOR,
            chords: [0, 0, 5, 5, 3, 3, 4, 4],
            bass: "x.xox.xox.xox.xo",
            kick: "x...x...x...x...",
            snare: "....x.......x...",
            hat: "..x...x...x...xx",
            arp: [0, 7, 4, 7, 9, 7, 4, 2],
            arp_inst: Inst::Arp,
            pad: 0.9,
            seed: 223,
            busy: 0.55,
        },
        Track::Zone(Zone::Eden) => Sheet {
            bpm: 90.0,
            root: 41,
            scale: LYDIAN,
            chords: [0, 1, 0, 4, 5, 4, 1, 4],
            bass: "x...x.....x.x...",
            kick: "x.......x.......",
            snare: "....x.......x..x",
            hat: "x..x..x.x..x..x.",
            arp: [0, 2, 4, 7, 11, 7, 4, 2],
            arp_inst: Inst::Bell,
            pad: 1.4,
            seed: 227,
            busy: 0.45,
        },
        Track::World(World::War) => Sheet {
            bpm: 138.0,
            root: 36,
            scale: MINOR,
            chords: [0, 0, 5, 5, 3, 3, 4, 4],
            bass: "x...x...x...x.x.",
            kick: "x...x...x...x...",
            snare: "x.xxx.x.x.xxx.xx",
            hat: "....x.......x...",
            arp: [0, 4, 7, 4, 0, 4, 7, 9],
            arp_inst: Inst::Arp,
            pad: 1.2,
            seed: 229,
            busy: 0.4,
        },
        Track::World(World::Night) => Sheet {
            bpm: 70.0,
            root: 40,
            scale: LYDIAN,
            chords: [0, 0, 4, 4, 1, 1, 5, 4],
            bass: "x...............",
            kick: "................",
            snare: "................",
            hat: "............x...",
            arp: [0, 4, 7, 9, 11, 9, 7, 4],
            arp_inst: Inst::Bell,
            pad: 1.7,
            seed: 233,
            busy: 0.25,
        },
        Track::World(World::Dino) => Sheet {
            bpm: 104.0,
            root: 33,
            scale: PHRYGIAN,
            chords: [0, 0, 0, 1, 0, 0, 5, 1],
            bass: "x..x..x.........",
            kick: "x..x..x.x..x..x.",
            snare: "......x.......x.",
            hat: "x.xxx.xxx.xxx.xx",
            arp: [0, 1, 0, 4, 0, 1, 0, 7],
            arp_inst: Inst::Arp,
            pad: 0.6,
            seed: 239,
            busy: 0.5,
        },
        Track::World(World::Duel) => Sheet {
            // tambores de guerra y metales graves: algo muy grande viene caminando
            bpm: 92.0,
            root: 31,
            scale: PHRYGIAN,
            chords: [0, 0, 1, 1, 0, 0, 5, 1],
            bass: "x..xx...x..xx.x.",
            kick: "x..xx.x.x..xx.xx",
            snare: "....x..x....x.xx",
            hat: "..x...x...x...x.",
            arp: [0, 0, 1, 0, 4, 4, 5, 4],
            arp_inst: Inst::Clang,
            pad: 1.0,
            seed: 954,
            busy: 0.55,
        },
        Track::World(World::Throne) => Sheet {
            bpm: 152.0,
            root: 43,
            scale: MAJOR,
            chords: [0, 4, 5, 3, 0, 4, 3, 4],
            bass: "x.x.x.x.x.x.x.x.",
            kick: "x...x...x...x...",
            snare: "....x.......x.x.",
            hat: "x.x.x.x.x.x.x.x.",
            arp: [0, 2, 4, 7, 9, 7, 4, 2],
            arp_inst: Inst::Arp,
            pad: 0.8,
            seed: 241,
            busy: 0.75,
        },
        Track::World(World::Still | World::Page) => Sheet {
            bpm: 60.0,
            root: 38,
            scale: MINOR,
            chords: [0, 0, 0, 0, 5, 5, 3, 4],
            bass: "x...............",
            kick: "................",
            snare: "................",
            hat: "x...x...x...x...",
            arp: [0, 7, 4, 9, 2, 7, 4, 2],
            arp_inst: Inst::Bell,
            pad: 0.9,
            seed: 251,
            busy: 0.15,
        },
        Track::World(World::Grid) => Sheet {
            bpm: 128.0,
            root: 35,
            scale: MINOR,
            chords: [0, 0, 3, 3, 5, 5, 4, 4],
            bass: "x.xxx.xxx.xxo.xo",
            kick: "x...x...x...x...",
            snare: "....x.......x...",
            hat: "..x...x...x...x.",
            arp: [0, 7, 0, 9, 0, 7, 4, 2],
            arp_inst: Inst::Arp,
            pad: 0.7,
            seed: 257,
            busy: 0.5,
        },
        Track::Wild(seed) => wild_sheet(seed),
        Track::Zone(Zone::Wild) => wild_sheet(1),
        Track::Boss => Sheet {
            bpm: 150.0,
            root: 40,
            scale: PHRYGIAN,
            chords: [0, 0, 1, 0, 5, 5, 1, 4],
            bass: "x.xxx.xxx.xxo.xo",
            kick: "x..xx..xx..xx...",
            snare: "....x.......x..x",
            hat: "x.x.x.x.x.x.x.x.",
            arp: [0, 1, 0, 4, 0, 1, 0, 6],
            arp_inst: Inst::Arp,
            pad: 0.7,
            seed: 97,
            busy: 0.65,
        },
        Track::Inside => Sheet {
            bpm: 132.0,
            root: 36,
            scale: PHRYGIAN,
            chords: [0, 0, 1, 1, 0, 0, 5, 1],
            bass: "x..x..x...x.x...",
            kick: "x.x.....x.x.....",
            snare: "............x...",
            hat: "..x...x...x...x.",
            arp: [0, 7, 1, 7, 4, 7, 1, 7],
            arp_inst: Inst::Bell,
            pad: 1.1,
            seed: 113,
            busy: 0.3,
        },
        Track::Pocket => Sheet {
            bpm: 160.0,
            root: 43,
            scale: MAJOR,
            chords: [0, 4, 5, 3, 0, 4, 3, 4],
            bass: "x..o..x.x..o..x.",
            kick: "x...x...x...x...",
            snare: "....x.......x...",
            hat: "..x...x...x...x.",
            arp: [0, 2, 4, 7, 9, 7, 4, 2],
            arp_inst: Inst::Arp,
            pad: 0.3,
            seed: 101,
            busy: 0.8,
        },
    }
}

/// La partitura de un mundo inventado: tonalidad, acordes y ritmos salen de su semilla.
fn wild_sheet(seed: u32) -> Sheet {
    let mut r = Rng(seed | 1);
    for _ in 0..6 {
        r.next();
    }
    // progresiones que siempre suenan bien; la escala les cambia el color
    const PROG: [[usize; 8]; 5] = [
        [0, 5, 3, 4, 0, 5, 1, 4],
        [0, 3, 0, 4, 5, 3, 1, 4],
        [0, 2, 5, 3, 0, 2, 3, 4],
        [0, 0, 3, 3, 5, 5, 4, 4],
        [0, 4, 5, 3, 0, 4, 3, 3],
    ];
    const BASS: [&str; 4] = [
        "x..x..x.x..x..o.",
        "x.xox.xox.xox.xo",
        "x.....x...x.....",
        "x..o..x.x..o..x.",
    ];
    const KICK: [&str; 3] = ["x...x...x...x...", "x.....x.x.......", "x..x..x.x..x..x."];
    const HAT: [&str; 3] = ["..x...x...x...x.", "x.x.x.x.x.x.x.x.", "x..x..x.x..x..x."];
    const ARPS: [[usize; 8]; 4] = [
        [0, 2, 4, 7, 9, 7, 4, 2],
        [0, 4, 2, 4, 0, 4, 2, 4],
        [0, 7, 4, 7, 2, 7, 4, 7],
        [7, 4, 2, 0, 2, 4, 7, 9],
    ];
    Sheet {
        bpm: 98.0 + r.next() * 44.0,
        root: 36 + r.pick(10) as i32,
        scale: [MINOR, DORIAN, MAJOR, LYDIAN, PHRYGIAN][r.pick(5)],
        chords: PROG[r.pick(5)],
        bass: BASS[r.pick(4)],
        kick: KICK[r.pick(3)],
        snare: "....x.......x...",
        hat: HAT[r.pick(3)],
        arp: ARPS[r.pick(4)],
        arp_inst: if r.next() < 0.45 { Inst::Bell } else { Inst::Arp },
        pad: 0.8,
        seed: seed.wrapping_mul(31) | 1,
        busy: 0.3 + r.next() * 0.35,
    }
}

impl Sheet {
    /// Nota de la escala: `deg` puede pasar de 7 (sube de octava) o ser negativo.
    fn midi(&self, deg: i32, oct: i32) -> f32 {
        let o = deg.div_euclid(7);
        let d = deg.rem_euclid(7) as usize;
        let n = self.root + self.scale[d] + 12 * (o + oct);
        440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
    }

    /// Escribe la canción completa: 16 compases con la forma A A' B A''.
    fn compose(&self, flight: &[i32]) -> (Vec<Note>, usize) {
        let step = (RATE * 60.0 / self.bpm / 4.0).round() as u32;
        let bars = 16u32;
        let total = step * 16 * bars;
        let mut v: Vec<Note> = Vec::new();
        let mut rng = Rng(self.seed.wrapping_mul(747796405) | 1);
        let on = |p: &str, k: usize| p.as_bytes()[k % p.len()];
        // motivo de dos compases: ritmo y contorno que se repite con variaciones
        let mut motif: Vec<(u32, u32, i32)> = Vec::new();
        let mut at = 0u32;
        let mut deg = 4i32;
        while at < 32 {
            let len = if rng.next() < self.busy {
                [2, 2, 3][rng.pick(3)]
            } else {
                [4, 6, 8][rng.pick(3)]
            };
            if rng.next() < 0.82 || at == 0 {
                motif.push((at, len, deg));
            }
            deg += [-2, -1, -1, 1, 1, 2, 3][rng.pick(7)];
            deg = deg.clamp(0, 9);
            at += len;
        }
        if !flight.is_empty() {
            // las notas las pusiste tú; el ritmo lo pone la canción
            motif.clear();
            let mut at = 0;
            for (i, h) in flight.iter().enumerate() {
                let len = [3, 3, 2, 3, 3, 2][i % 6];
                if at + len > 32 {
                    break;
                }
                motif.push((at, len, *h));
                at += len;
            }
        }
        for bar in 0..bars {
            let chord = self.chords[(bar / 2 * 2 % 8 + bar % 2) as usize] as i32;
            let part = bar / 4;
            let b0 = bar * 16;
            // colchón de acordes
            for (i, d) in [0, 2, 4].into_iter().enumerate() {
                // la voz se acomoda para no saltar de octava entre acordes
                let mut deg = chord + d;
                if deg >= 7 {
                    deg -= 7;
                }
                v.push(Note {
                    at: b0 * step,
                    len: step * 16,
                    f: self.midi(deg, 1),
                    inst: Inst::Pad,
                    vol: 0.1 * self.pad * (1.0 - 0.12 * i as f32),
                    stem: 0,
                    echo: false,
                });
            }
            let low = if chord >= 5 { chord - 7 } else { chord };
            for k in 0..16usize {
                let s = (b0 + k as u32) * step;
                match on(self.bass, k) {
                    b'x' | b'o' => {
                        let up = on(self.bass, k) == b'o';
                        v.push(Note {
                            at: s,
                            len: step * 2,
                            f: self.midi(low, up as i32),
                            inst: Inst::Bass,
                            vol: if k % 4 == 0 { 0.34 } else { 0.27 },
                            stem: 0,
                            echo: false,
                        });
                        if k == 0 {
                            v.push(Note {
                                at: s,
                                len: step * 5,
                                f: self.midi(low, 0),
                                inst: Inst::Sub,
                                vol: 0.22,
                                stem: 0,
                                echo: false,
                            });
                        }
                    }
                    _ => {}
                }
                // arpegio en corcheas
                if k % 2 == 0 && (part != 0 || bar >= 2) {
                    let d = self.arp[k / 2] as i32;
                    v.push(Note {
                        at: s,
                        len: step * 3,
                        f: self.midi(chord + d, 2) * if chord + d > 9 { 0.5 } else { 1.0 },
                        inst: self.arp_inst,
                        vol: 0.1,
                        stem: 0,
                        echo: true,
                    });
                }
                // percusión suave en la base, completa en la intensa
                if on(self.kick, k) == b'x' {
                    let soft = k == 0;
                    v.push(Note {
                        at: s,
                        len: step * 3,
                        f: 0.0,
                        inst: Inst::Kick,
                        vol: if soft { 0.4 } else { 0.62 },
                        stem: if soft { 0 } else { 1 },
                        echo: false,
                    });
                    if soft {
                        v.push(Note {
                            at: s,
                            len: step * 3,
                            f: 0.0,
                            inst: Inst::Kick,
                            vol: 0.34,
                            stem: 1,
                            echo: false,
                        });
                    }
                }
                let fill = bar % 4 == 3 && k >= 12;
                if on(self.snare, k) == b'x' || (fill && k % 2 == 1) {
                    v.push(Note {
                        at: s,
                        len: step * 2,
                        f: 0.0,
                        inst: Inst::Snare,
                        vol: if fill { 0.26 } else { 0.4 },
                        stem: 1,
                        echo: false,
                    });
                }
                if on(self.hat, k) == b'x' {
                    v.push(Note {
                        at: s,
                        len: step,
                        f: 0.0,
                        inst: Inst::Hat,
                        vol: if k % 4 == 2 { 0.14 } else { 0.09 },
                        stem: if k % 4 == 2 { 0 } else { 1 },
                        echo: false,
                    });
                }
            }
            if bar % 8 == 0 {
                v.push(Note {
                    at: b0 * step,
                    len: step * 14,
                    f: 0.0,
                    inst: Inst::Clang,
                    vol: 0.2,
                    stem: 1,
                    echo: false,
                });
            }
            // melodía: motivo transportado al acorde; la parte B lo invierte
            if bar % 2 == 0 {
                for &(m, len, d) in &motif {
                    let here = self.chords[((bar + m / 16) % 8) as usize] as i32;
                    let mut deg = match part {
                        2 => 9 - d,
                        3 if m >= 16 => d + 1,
                        _ => d,
                    };
                    // en los tiempos fuertes cae en una nota del acorde
                    if m % 4 == 0 {
                        let rel = (deg - here).rem_euclid(7);
                        deg += match rel {
                            1 => -1,
                            3 => 1,
                            5 => -1,
                            6 => 1,
                            _ => 0,
                        };
                    }
                    let quiet = part == 0 && bar < 2;
                    v.push(Note {
                        at: (b0 + m) * step,
                        len: len * step,
                        f: self.midi(deg, 2),
                        inst: Inst::Lead,
                        vol: if quiet { 0.1 } else { 0.17 },
                        stem: 1,
                        echo: true,
                    });
                }
            }
        }
        // los ecos son notas más suaves tres semicorcheas después
        let mut echoes = Vec::new();
        for n in v.iter().filter(|n| n.echo) {
            for (k, g) in [(3u32, 0.36f32), (6, 0.15)] {
                echoes.push(Note {
                    at: n.at + k * step,
                    len: n.len,
                    f: n.f,
                    inst: n.inst,
                    vol: n.vol * g,
                    stem: n.stem,
                    echo: false,
                });
            }
        }
        v.extend(echoes);
        (v, total as usize)
    }
}

/// Suma una nota al lienzo. Lo que se pasa del final vuelve al principio: el bucle no se corta.
fn play_note(out: &mut [f32], n: &Note, rng: &mut Rng) {
    let total = out.len();
    let tail = match n.inst {
        Inst::Bell => (RATE * 0.9) as u32,
        Inst::Clang => (RATE * 1.2) as u32,
        Inst::Pad => (RATE * 0.25) as u32,
        Inst::Lead => (RATE * 0.05) as u32,
        _ => 0,
    };
    let len = n.len + tail;
    let inc = n.f / RATE;
    let (mut ph, mut ph2) = (0.0f32, 0.31f32);
    let (mut lp, mut lp2, mut hp) = (0.0f32, 0.0f32, 0.0f32);
    let mut i = n.at as usize % total;
    // caídas exponenciales por multiplicación: más barato que llamar a exp en cada muestra
    let decay = |secs: f32| (-1.0 / (secs * RATE)).exp();
    let (mut e1, mut e2) = (1.0f32, 1.0f32);
    let (d1, d2) = match n.inst {
        Inst::Bass => (decay(0.16), decay(0.07)),
        Inst::Sub => (decay(0.35), 1.0),
        Inst::Arp => (decay(0.11), decay(0.05)),
        Inst::Bell => (decay(0.32), decay(0.09)),
        Inst::Kick => (decay(0.09), decay(0.022)),
        Inst::Snare => (decay(0.06), decay(0.03)),
        Inst::Hat => (decay(0.018), 1.0),
        Inst::Clang => (decay(0.4), decay(0.1)),
        _ => (1.0, 1.0),
    };
    for k in 0..len {
        let att = (k as f32 / 50.0).min(1.0);
        // apagado corto al final para que ninguna nota termine en seco
        let rel = ((len - k) as f32 / 90.0).min(1.0);
        let s = match n.inst {
            Inst::Bass => {
                ph = (ph + inc).fract();
                ph2 = (ph2 + inc * 1.004).fract();
                let x = osc(Wave::Saw, ph) * 0.6 + osc(Wave::Sq(0.5), ph2) * 0.4;
                let a = 0.06 + 0.22 * e2;
                lp += (x - lp) * a;
                lp2 += (lp - lp2) * a;
                lp2 * e1 * 1.3
            }
            Inst::Sub => {
                ph = (ph + inc).fract();
                osc(Wave::Sin, ph) * e1
            }
            Inst::Pad => {
                ph = (ph + inc).fract();
                ph2 = (ph2 + inc * 1.006).fract();
                let x = osc(Wave::Saw, ph) + osc(Wave::Saw, ph2);
                lp += (x - lp) * 0.09;
                lp2 += (lp - lp2) * 0.09;
                let up = (k as f32 / (RATE * 0.22)).min(1.0);
                let down = ((len - k) as f32 / (RATE * 0.25)).min(1.0);
                lp2 * up * down
            }
            Inst::Arp => {
                ph = (ph + inc).fract();
                let x = osc(Wave::Sq(0.25), ph);
                lp += (x - lp) * (0.18 + 0.4 * e2);
                lp * e1
            }
            Inst::Bell => {
                ph = (ph + inc).fract();
                ph2 = (ph2 + inc * 3.01).fract();
                osc(Wave::Sin, ph) * e1 + osc(Wave::Sin, ph2) * 0.4 * e2
            }
            Inst::Lead => {
                let t = k as f32 / RATE;
                let vib = 1.0 + 0.005 * (t * 34.0).sin() * (t * 4.0).min(1.0);
                ph = (ph + inc * vib).fract();
                ph2 = (ph2 + inc * 0.5 * vib).fract();
                let x = osc(Wave::Sq(0.42), ph) * 0.7 + osc(Wave::Tri, ph2) * 0.5;
                lp += (x - lp) * 0.32;
                let hold = 1.0 - 0.45 * (k as f32 / len as f32);
                lp * hold * ((len - k) as f32 / 900.0).min(1.0)
            }
            Inst::Kick => {
                ph = (ph + (46.0 + 150.0 * e2) / RATE).fract();
                osc(Wave::Sin, ph) * e1 * 1.3
            }
            Inst::Snare => {
                let x = rng.next() * 2.0 - 1.0;
                hp += (x - hp) * 0.25;
                ph = (ph + 186.0 / RATE).fract();
                (x - hp) * e1 * 0.8 + osc(Wave::Tri, ph) * e2 * 0.7
            }
            Inst::Hat => {
                let x = rng.next() * 2.0 - 1.0;
                hp += (x - hp) * 0.6;
                (x - hp) * e1 * 1.6
            }
            Inst::Clang => {
                let x = rng.next() * 2.0 - 1.0;
                hp += (x - hp) * 0.45;
                (x - hp) * (e1 * 0.8 + e2 * 0.5)
            }
        };
        e1 *= d1;
        e2 *= d2;
        out[i] += s * n.vol * att * rel;
        i += 1;
        if i == total {
            i = 0;
        }
    }
}

/// Una canción a medio componer.
struct Render {
    track: Track,
    notes: Vec<Note>,
    next: usize,
    stems: [Vec<f32>; 2],
    rng: Rng,
}

impl Render {
    fn new(track: Track) -> Render {
        let sh = sheet(track);
        let flight = match track {
            Track::Soul(_) => MOTIF.with(|m| m.borrow().clone()),
            _ => Vec::new(),
        };
        let (notes, total) = sh.compose(&flight);
        Render {
            track,
            notes,
            next: 0,
            stems: [vec![0.0; total], vec![0.0; total]],
            rng: Rng(sh.seed | 1),
        }
    }
    /// Avanza unas cuantas notas. Devuelve true cuando ya está lista.
    fn step(&mut self, n: usize) -> bool {
        for _ in 0..n {
            let Some(note) = self.notes.get(self.next) else { break };
            play_note(&mut self.stems[note.stem], note, &mut self.rng);
            self.next += 1;
        }
        self.next >= self.notes.len()
    }

    /// Iguala el volumen entre canciones (las dos capas con la misma ganancia).
    fn master(&mut self) {
        let [a, b] = &self.stems;
        let sum: f32 = a.iter().zip(b).map(|(x, y)| (x + y) * (x + y)).sum();
        let rms = (sum / a.len().max(1) as f32).sqrt().max(0.001);
        let g = 0.17 / rms;
        for s in self.stems.iter_mut().flatten() {
            *s *= g;
        }
    }
}

struct Song {
    track: Track,
    stems: [Sound; 2],
    playing: bool,
    vol: [f32; 2],
}

// ───────────────────────────── consola ─────────────────────────────

/// Qué suena: todo, solo efectos o nada.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mute {
    All,
    NoMusic,
    Off,
}

impl Mute {
    pub fn next(self) -> Mute {
        match self {
            Mute::All => Mute::NoMusic,
            Mute::NoMusic => Mute::Off,
            Mute::Off => Mute::All,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Mute::All => "SONIDO: TODO",
            Mute::NoMusic => "SONIDO: SIN MÚSICA",
            Mute::Off => "SONIDO: APAGADO",
        }
    }
}

pub struct Audio {
    ctx: AudioContext,
    fx: Vec<Vec<Sound>>,
    last: Vec<f64>,
    turn: usize,
    gem_k: usize,
    render: Option<Render>,
    songs: Vec<Song>,
    want: Track,
    /// Para grabar: lo que sonó en este cuadro.
    pub tape: Vec<String>,
}

/// Volumen general de la música frente a los efectos.
const MUSIC: f32 = 0.55;

impl Audio {
    pub fn new() -> Audio {
        let ctx = AudioContext::new();
        Audio {
            ctx,
            fx: Vec::new(),
            last: vec![-1.0; ALL_SFX.len()],
            turn: 0,
            gem_k: 0,
            render: None,
            songs: Vec::new(),
            want: Track::Title,
            tape: Vec::new(),
        }
    }

    pub fn play(&mut self, fx: Sfx, now: f64, mute: Mute) {
        let i = fx as usize;
        if mute == Mute::Off || i >= self.fx.len() {
            return;
        }
        let (vol, gap, n) = fx.mix();
        if now - self.last[i] < gap as f64 {
            return;
        }
        let k = if fx == Sfx::Gem {
            self.gem_k = if now - self.last[i] < 0.45 {
                (self.gem_k + 1).min(n - 1)
            } else {
                0
            };
            self.gem_k
        } else {
            self.turn = self.turn.wrapping_mul(5).wrapping_add(3);
            (self.turn >> 2) % n
        };
        self.last[i] = now;
        if crate::gfx::DEBUG {
            self.tape.push(format!("F {fx:?} {k} {vol}"));
        }
        let s = &self.fx[i][k];
        if s.is_loaded() {
            s.play(
                &self.ctx,
                PlaySoundParams {
                    looped: false,
                    volume: vol,
                },
            );
        }
    }

    /// Una vez por cuadro. `soon` es la canción que viene después (se compone mientras tanto),
    /// `heat` (0..1) la intensidad y `duck` baja la música en pausa.
    pub fn update(&mut self, dt: f32, want: Track, soon: Option<Track>, heat: f32, duck: f32, mute: Mute) {
        // los efectos se cocinan en los primeros cuadros
        if self.fx.len() < ALL_SFX.len() {
            for _ in 0..3 {
                if let Some(&fx) = ALL_SFX.get(self.fx.len()) {
                    let n = fx.mix().2;
                    let v = (0..n).map(|k| Sound::load(&self.ctx, &cook(fx, k).wav())).collect();
                    self.fx.push(v);
                }
            }
            return;
        }
        self.want = want;
        let missing = [Some(want), soon]
            .into_iter()
            .flatten()
            .find(|t| !self.songs.iter().any(|s| s.track == *t));
        if let Some(next) = missing {
            if self.render.as_ref().is_none_or(|r| r.track != next) {
                self.render = Some(Render::new(next));
            }
            let r = self.render.as_mut().unwrap();
            let t0 = macroquad::miniquad::date::now();
            let mut done = false;
            while !done && macroquad::miniquad::date::now() - t0 < 0.004 {
                done = r.step(6);
            }
            if done {
                let mut r = self.render.take().unwrap();
                r.master();
                if r.track == Track::Maw {
                    // una capa hacia adelante y otra hacia atrás
                    let all: Vec<f32> = r.stems[0].iter().zip(&r.stems[1]).map(|(a, b)| a + b).collect();
                    r.stems[1] = all.iter().rev().copied().collect();
                    r.stems[0] = all;
                }
                let stems = [
                    Sound::load(&self.ctx, &wav(&r.stems[0])),
                    Sound::load(&self.ctx, &wav(&r.stems[1])),
                ];
                // solo se guardan las dos últimas canciones: la memoria del teléfono es limitada
                while self.songs.len() >= 3 {
                    let i = self.songs.iter().position(|s| s.vol[0] <= 0.001).unwrap_or(0);
                    let s = self.songs.remove(i);
                    s.stems[0].delete(&self.ctx);
                    s.stems[1].delete(&self.ctx);
                }
                self.songs.push(Song {
                    track: r.track,
                    stems,
                    playing: false,
                    vol: [0.0; 2],
                });
            }
        }
        let on = if mute == Mute::All { MUSIC * duck } else { 0.0 };
        let ready = self
            .songs
            .iter()
            .any(|s| s.track == want && s.stems.iter().all(|x| x.is_loaded()));
        for s in self.songs.iter_mut() {
            let mine = s.track == want;
            if mine && ready && !s.playing && on > 0.0 {
                for x in &s.stems {
                    x.play(
                        &self.ctx,
                        PlaySoundParams {
                            looped: true,
                            volume: 0.0,
                        },
                    );
                }
                s.playing = true;
                if crate::gfx::DEBUG {
                    self.tape.push(format!("P {:?}", s.track));
                }
            }
            if !s.playing {
                continue;
            }
            // la canción anterior sigue sonando bajito hasta que la nueva esté lista
            let level = if mine {
                on
            } else if ready {
                0.0
            } else {
                on * 0.7
            };
            let flip = s.track == Track::Maw;
            let goal = if flip && mine {
                [level * (1.0 - heat), level * heat]
            } else {
                [level, level * (0.12 + 0.88 * heat)]
            };
            for k in 0..2 {
                let rate = match goal[k] > s.vol[k] {
                    _ if flip && mine => 12.0,
                    true => 1.6,
                    false => 2.2,
                };
                s.vol[k] += (goal[k] - s.vol[k]) * (1.0 - (-rate * dt).exp());
                s.stems[k].set_volume(&self.ctx, s.vol[k]);
            }
            if crate::gfx::DEBUG {
                self.tape
                    .push(format!("V {:?} {:.4} {:.4}", s.track, s.vol[0], s.vol[1]));
            }
            if !mine && s.vol[0].max(s.vol[1]) < 0.004 {
                for x in &s.stems {
                    x.stop(&self.ctx);
                }
                s.playing = false;
                s.vol = [0.0; 2];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRACKS: [Track; 30] = [
        Track::Title,
        Track::Zone(Zone::Rust),
        Track::Zone(Zone::Coral),
        Track::Zone(Zone::Station),
        Track::Zone(Zone::Crystal),
        Track::Zone(Zone::Corona),
        Track::Zone(Zone::Heart),
        Track::Zone(Zone::Nova),
        Track::Zone(Zone::Hole),
        Track::Zone(Zone::Sea),
        Track::Zone(Zone::City),
        Track::Zone(Zone::Eden),
        Track::World(World::War),
        Track::World(World::Night),
        Track::World(World::Dino),
        Track::World(World::Throne),
        Track::World(World::Still),
        Track::World(World::Grid),
        Track::World(World::Duel),
        Track::Blast,
        Track::Maw,
        Track::Boss,
        Track::Pocket,
        Track::Inside,
        Track::Soul(7),
        Track::Wild(11),
        Track::Wild(987_654_321),
        Track::Wild(3_000_000_017),
        Track::Wild(42),
        Track::Wild(1_234),
    ];

    /// Con PULSO_WAV=carpeta deja todo el audio en archivos para escucharlo o medirlo.
    #[test]
    fn todo_suena_sin_saturar() {
        let dir = std::env::var("PULSO_WAV").ok();
        for fx in ALL_SFX {
            for k in 0..fx.mix().2 {
                let t = cook(fx, k);
                let peak = t.s.iter().fold(0.0f32, |a, b| a.max(b.abs()));
                assert!(peak > 0.05 && peak.is_finite(), "{fx:?} {peak}");
                if let Some(d) = &dir {
                    std::fs::write(format!("{d}/fx_{fx:?}_{k}.wav"), t.wav()).unwrap();
                }
            }
        }
        set_motif(&[0, 3, 5, 9, 7, 4, 2, 6, 8, 9, 5, 1]);
        for tr in TRACKS {
            let mut r = Render::new(tr);
            while !r.step(500) {}
            r.master();
            let mix: Vec<f32> = r.stems[0].iter().zip(&r.stems[1]).map(|(a, b)| a + b).collect();
            let peak = mix.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            let rms = (mix.iter().map(|x| x * x).sum::<f32>() / mix.len() as f32).sqrt();
            assert!(peak < 1.7 && (rms - 0.17).abs() < 0.01, "{tr:?} {peak} {rms}");
            if let Some(d) = &dir {
                let name = format!("{tr:?}").replace(['(', ')'], "_");
                println!("{name}: pico {peak:.2} rms {rms:.3} {:.1}s", mix.len() as f32 / RATE);
                std::fs::write(format!("{d}/song_{name}_mix.wav"), wav(&mix)).unwrap();
                std::fs::write(format!("{d}/song_{name}_base.wav"), wav(&r.stems[0])).unwrap();
                std::fs::write(format!("{d}/song_{name}_int.wav"), wav(&r.stems[1])).unwrap();
            }
        }
    }
}
