//! Las naves, esculpidas.
//!
//! Cada pieza es un relieve: una función que dice qué tan alto está cada punto, de qué está hecho
//! y cuánta luz propia tiene. De ahí salen los 32 ángulos de cada sprite, siempre con la luz
//! arriba a la izquierda. El sprite no guarda colores sino (tono, material, brillo): los colores
//! de cada nave los pone el shader `HULL_FRAG`, que además la alumbra con las explosiones.

use crate::gfx::*;
use crate::naves::Part;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Un punto del relieve.
#[derive(Clone, Copy)]
pub struct Px {
    /// Altura, en radios de la pieza.
    pub h: f32,
    /// Qué tan claro es el material (1 = metal limpio).
    pub tone: f32,
    /// 0 = casco, 1 = color de adorno.
    pub mix: f32,
    /// Luz propia.
    pub glow: f32,
}

impl Px {
    fn new(h: f32, tone: f32, mix: f32) -> Px {
        Px {
            h,
            tone,
            mix,
            glow: 0.0,
        }
    }
    fn lit(mut self, g: f32) -> Px {
        self.glow = g.clamp(0.0, 1.0);
        self
    }
}

// ───────────────────────────── formas ─────────────────────────────

/// Distancia al borde de un polígono regular (negativa adentro).
fn gon(u: Vec2, n: f32, r: f32, turn: f32) -> f32 {
    let an = PI / n;
    let a = (u.y.atan2(u.x) - turn + an).rem_euclid(2.0 * an) - an;
    u.length() * a.cos() - r * an.cos()
}

fn slab(u: Vec2, c: Vec2, half: Vec2) -> f32 {
    let q = (u - c).abs() - half;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}

/// Canto redondeado: sube desde el borde y se aplana a `w` de distancia.
fn dome(d: f32, w: f32) -> f32 {
    let t = (-d / w).clamp(0.0, 1.0);
    (t * (2.0 - t)).sqrt() * w
}

/// Sección de un tubo de media anchura `w`.
fn tube(y: f32, w: f32) -> f32 {
    (1.0 - (y / w).powi(2)).max(0.0).sqrt() * w
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn noise(p: Vec2, seed: f32) -> f32 {
    let h = |x: f32, y: f32| {
        let v = (x * 127.1 + y * 311.7 + seed * 74.7).sin() * 43758.547;
        v - v.floor()
    };
    let (i, f) = (p.floor(), p - p.floor());
    let s = f * f * (vec2(3.0, 3.0) - 2.0 * f);
    let a = h(i.x, i.y) + (h(i.x + 1.0, i.y) - h(i.x, i.y)) * s.x;
    let b = h(i.x, i.y + 1.0) + (h(i.x + 1.0, i.y + 1.0) - h(i.x, i.y + 1.0)) * s.x;
    a + (b - a) * s.y
}

// ───────────────────────────── piezas ─────────────────────────────

/// El relieve de una pieza de radio `r` (en píxeles) en el punto `u` (en radios, +x hacia afuera).
pub fn sculpt(p: Part, r: f32, u: Vec2) -> Option<Px> {
    // el grosor de una línea de un píxel, y cuánto detalle cabe
    let line = 1.0 / r;
    let fine = r >= 5.5;
    match p {
        Part::Core => core(r, u, line, fine),
        Part::Armor => {
            let d = gon(u, 8.0, 1.0, PI / 8.0);
            if d > 0.0 {
                return None;
            }
            let mut px = Px::new(dome(d, 0.24), 0.80, 0.0);
            // placa de encima, con su junta y una franja del color de la nave
            let q = gon(u, 4.0, 0.72, PI / 4.0);
            if q < 0.0 {
                px = Px::new(0.24 + dome(q, 0.10), 0.98, 0.0);
                // un galón que señala hacia afuera
                if fine && (u.x + u.y.abs() * 0.9 - 0.26).abs() < line * 0.55 + 0.07 {
                    px.mix = 1.0;
                }
            } else if q < line * 1.1 {
                px.tone = 0.34;
            } else if fine {
                // remaches en los cantos
                let a = (u.y.atan2(u.x)).rem_euclid(FRAC_PI_2) - FRAC_PI_2 * 0.5;
                let s = Vec2::from_angle(a) * u.length();
                if s.distance(vec2(0.0, 0.0) + Vec2::X * 0.74) < line * 0.8 {
                    px.tone = 1.25;
                    px.h += 0.08;
                }
            }
            Some(px)
        }
        Part::Turret => {
            let cap = u.length();
            if cap < 0.50 {
                let px = Px::new(0.46 + dome(cap - 0.50, 0.42), 1.0, 1.0);
                // la mirilla
                if (u.x - 0.24).abs() < line * 0.55 + 0.05 && u.y.abs() < 0.26 {
                    return Some(px.lit(1.0));
                }
                return Some(px);
            }
            let d = gon(u, 8.0, 0.86, PI / 8.0);
            let muzzle = u.x > 1.36 && u.x < 1.74;
            let w = if muzzle { 0.36 } else { 0.25 };
            if u.x > 0.3 && u.x < 1.74 && u.y.abs() < w {
                let mut px = Px::new(0.30 + tube(u.y, w), if muzzle { 0.72 } else { 0.55 }, 0.0);
                if (u.x - 1.05).abs() < line * 0.6 {
                    px.tone = 0.28;
                }
                if u.x > 1.74 - line * 1.2 && u.y.abs() < 0.2 {
                    px = px.lit(0.75);
                }
                if d > 0.0 || u.x > 0.62 {
                    return Some(px);
                }
            }
            if d > 0.0 {
                return None;
            }
            let ringy = (cap - 0.56).abs() < line * 0.6;
            Some(Px::new(0.10 + dome(d, 0.26), if ringy { 0.36 } else { 0.86 }, 0.0))
        }
        Part::Shield => {
            let d = gon(u, 4.0, 1.12, 0.0);
            if d > 0.0 {
                return None;
            }
            let lens = gon(u, 4.0, 0.70, 0.0);
            if lens < 0.0 {
                let k = 1.0 - (u.length() / 0.70);
                return Some(Px::new(0.16 + dome(lens, 0.42), 1.0, 1.0).lit(0.42 + 0.62 * k));
            }
            Some(Px::new(dome(d, 0.2), if lens < line { 0.4 } else { 0.95 }, 0.0))
        }
        Part::Thruster => {
            let w = 0.52 + 0.42 * ((u.x + 0.78) / 1.72);
            if u.x < -0.78 || u.x > 0.94 || u.y.abs() > w {
                return None;
            }
            // la boca del escape, con el fuego adentro
            let hole = w - 0.22;
            if u.x > 0.40 && u.y.abs() < hole {
                let k = 1.0 - u.y.abs() / hole;
                return Some(Px::new(0.05, 0.4, 1.0).lit(0.38 + 0.8 * k * step(0.95, 0.45, u.x)));
            }
            let mut px = Px::new(tube(u.y, w) * 0.9, 0.82, 0.0);
            if (u.x - 0.30).abs() < line * 0.6 || (u.x + 0.36).abs() < line * 0.55 {
                px.tone = 0.34;
            } else if u.x > -0.20 && u.x < 0.14 {
                px.mix = 1.0;
            }
            Some(px)
        }
        Part::Hangar => {
            let d = gon(u, 8.0, 1.0, PI / 8.0);
            if d > 0.0 {
                return None;
            }
            let bay = slab(u, vec2(0.08, 0.0), vec2(0.60, 0.36));
            if bay < 0.0 {
                // la bodega: oscura, con balizas que marcan la salida
                let edge = u.y.abs() > 0.36 - line * 1.1;
                let beat = ((u.x + 1.0) / 0.26).fract() < 0.45;
                let px = Px::new(0.0, 0.16, 1.0);
                if edge && beat {
                    return Some(px.lit(0.95));
                }
                if u.x > 0.50 {
                    return Some(px.lit(0.30));
                }
                return Some(px);
            }
            if bay < line {
                return Some(Px::new(0.32, 1.1, 1.0));
            }
            Some(Px::new(dome(d, 0.26), 0.86, 0.0))
        }
        Part::Spike => {
            let k = (u.x + 0.62) / 2.10;
            if !(0.0..=1.0).contains(&k) {
                return None;
            }
            let w = 0.80 * (1.0 - k).powf(0.86);
            if u.y.abs() > w {
                return None;
            }
            // un filo por el medio y la punta teñida
            let h = (1.0 - u.y.abs() / w.max(0.01)) * w * 0.95;
            let mut px = Px::new(h, 1.05, step(0.42, 0.95, k));
            if k < 0.17 {
                px = Px::new(tube(u.y, w), 0.5, 0.0);
            }
            Some(px)
        }
        Part::Lance => {
            // dos rieles con la descarga en medio
            let rail = u.x > 0.1 && u.x < 1.80;
            if rail && u.y.abs() < 0.13 {
                let pulse = 0.55 + 0.45 * ((u.x * 5.0).sin() * 0.5 + 0.5);
                return Some(Px::new(0.02, 0.5, 1.0).lit(pulse));
            }
            if rail && u.y.abs() < 0.40 - 0.10 * u.x.max(0.0) / 1.8 {
                let mut px = Px::new(0.24 + tube(u.y.abs() - 0.26, 0.16), 0.80, 0.0);
                if ((u.x - 0.45) / 0.42).fract().abs() < 0.24 && fine {
                    px.mix = 1.0;
                }
                return Some(px);
            }
            let d = gon(u - vec2(-0.12, 0.0), 6.0, 0.86, 0.0);
            if d > 0.0 {
                return None;
            }
            let c = (u - vec2(-0.16, 0.0)).length();
            if c < 0.34 {
                return Some(Px::new(0.34 + dome(c - 0.34, 0.3), 1.0, 1.0).lit(0.30 + 0.8 * (1.0 - c / 0.34)));
            }
            Some(Px::new(dome(d, 0.26), if c < 0.34 + line { 0.4 } else { 0.88 }, 0.0))
        }
        Part::Mortar => {
            let d = gon(u - vec2(-0.12, 0.0), 8.0, 0.90, PI / 8.0);
            let w = 0.60 + if u.x > 1.04 { 0.10 } else { 0.0 };
            if u.x > 0.0 && u.x < 1.36 && u.y.abs() < w {
                // la boca es ancha y se ve la bomba adentro
                if u.x > 1.10 && u.y.abs() < 0.38 {
                    return Some(Px::new(0.0, 0.2, 1.0).lit(0.65 * (1.0 - u.y.abs() / 0.38) + 0.2));
                }
                let mut px = Px::new(0.22 + tube(u.y, w), 0.66, 0.0);
                if u.x > 1.04 {
                    px.mix = 1.0;
                    px.tone = 0.95;
                } else if (u.x - 0.96).abs() < line * 0.7 || (fine && (u.x - 0.42).abs() < line * 0.6) {
                    px.tone = 0.3;
                }
                if d > 0.0 || u.x > 0.30 {
                    return Some(px);
                }
            }
            if d > 0.0 {
                return None;
            }
            let q = (u - vec2(-0.20, 0.0)).length();
            let mut px = Px::new(0.06 + dome(d, 0.3), 0.90, 0.0);
            if q < 0.30 {
                px = Px::new(0.36 + dome(q - 0.30, 0.2), 0.95, 1.0);
            } else if q < 0.30 + line * 1.1 || (fine && (q - 0.62).abs() < line * 0.5) {
                px.tone = 0.36;
            }
            Some(px)
        }
        Part::Mender => {
            let d = gon(u, 8.0, 1.0, PI / 8.0);
            if d > 0.0 {
                return None;
            }
            let cross = slab(u, Vec2::ZERO, vec2(0.66, 0.22)).min(slab(u, Vec2::ZERO, vec2(0.22, 0.66)));
            if cross < 0.0 {
                return Some(Px::new(0.20 + dome(cross, 0.16), 1.0, 1.0).lit(0.55 + 0.45 * (1.0 - u.length())));
            }
            Some(Px::new(dome(d, 0.24), if cross < line { 0.26 } else { 0.62 }, 0.0))
        }
        Part::Layer => {
            let d = gon(u, 6.0, 1.04, PI / 6.0);
            if d > 0.0 {
                return None;
            }
            // tres silos con su mina
            for k in 0..3 {
                let c = Vec2::from_angle(k as f32 * TAU / 3.0) * 0.46;
                let q = (u - c).length();
                if q < 0.19 {
                    return Some(Px::new(0.12 + dome(q - 0.19, 0.19), 1.0, 1.0).lit(1.0 - q * 2.2));
                }
                if q < 0.19 + line * 1.1 {
                    return Some(Px::new(0.0, 0.18, 0.0));
                }
            }
            Some(Px::new(dome(d, 0.24), 0.86, if u.length() < 0.2 { 1.0 } else { 0.0 }))
        }
        Part::Cargo => {
            let d = slab(u, Vec2::ZERO, vec2(0.94, 0.82));
            if d > 0.0 {
                return None;
            }
            let lock = u.length();
            if lock < 0.20 {
                return Some(Px::new(0.36, 1.0, 1.0).lit(1.0));
            }
            let strap = u.x.abs() < 0.2 || u.y.abs() < 0.17;
            let mut px = if strap {
                Px::new(0.24 + dome(d, 0.1), 0.50, 0.0)
            } else {
                Px::new(0.12 + dome(d, 0.16), 0.95, 1.0)
            };
            // tablas del cajón
            if !strap && fine && ((u.y.abs() - 0.48) / line).abs() < 0.6 {
                px.tone = 0.5;
            }
            Some(px)
        }
    }
}

/// El núcleo: un anillo blindado alrededor de un reactor.
fn core(r: f32, u: Vec2, line: f32, fine: bool) -> Option<Px> {
    let d = gon(u, 6.0, 1.0, 0.0);
    if d > 0.0 {
        return None;
    }
    let l = u.length();
    let big = r > 16.0;
    let (eye, well) = if big { (0.0, 0.60) } else { (0.42, 0.60) };
    if l < eye {
        let k = 1.0 - l / eye;
        return Some(Px::new(0.10 + dome(l - eye, eye), 1.0, 1.0).lit(0.58 + 0.85 * k));
    }
    if l < well {
        // el foso, con aspas que giran la vista hacia el centro
        let a = (u.y.atan2(u.x) / TAU * 12.0).rem_euclid(1.0);
        let lamp = fine && l > well - line * 1.4 && a < 0.35;
        let px = Px::new(-0.05, 0.22, 1.0);
        return Some(if lamp { px.lit(0.7) } else { px });
    }
    let mut px = Px::new(dome(d, 0.22) + 0.06, 0.88, 0.0);
    // juntas en las esquinas y una franja de color por lado
    let an = PI / 3.0;
    let a = u.y.atan2(u.x).rem_euclid(an);
    let near = a.min(an - a) * l;
    if near < line * 0.62 {
        px.tone = 0.30;
    } else if (l - well) < line {
        px = Px::new(0.24, 1.15, 0.0);
    } else {
        let mid = (a - an * 0.5).abs() * l;
        if mid < 0.24 && d > -0.26 && d < -0.26 + (line * 1.6).max(0.10) {
            px.mix = 1.0;
            px.tone = 1.0;
        }
        if big {
            // en los colosos cada lado lleva tuberías, rejillas y ventanas
            let k = (mid / 0.055).fract();
            if d < -0.13 && d > -0.18 && mid < 0.36 {
                px.tone = if k < 0.4 { 0.30 } else { 0.95 };
            }
            if (d + 0.075).abs() < line * 0.7 && k < 0.45 && mid > 0.06 {
                px = px.lit(0.85);
                px.mix = 1.0;
            }
            if (d + 0.105).abs() < line * 0.5 {
                px.tone = 0.4;
            }
        }
    }
    Some(px)
}

/// Una roca: bola abollada, con cráteres y, si le toca, una veta que brilla.
pub fn rock(r: f32, seed: u32, u: Vec2) -> Option<Px> {
    let s = seed as f32;
    let l = u.length();
    let a = u.y.atan2(u.x);
    let e = Vec2::from_angle(a) * 1.6 + vec2(s * 3.1, s * 1.7);
    let edge = 0.74 + 0.27 * noise(e, s) + 0.06 * (a * 5.0 + s).sin();
    if l > edge {
        return None;
    }
    let k = l / edge;
    let mut h = (1.0 - k * k).sqrt() * 0.62;
    // facetas grandes y grano chico
    let q = u * 2.6 + vec2(s * 5.3, s * 2.9);
    let lump = noise(q, s + 3.0);
    h += (lump - 0.5) * 0.34 + (noise(q * 2.7, s + 9.0) - 0.5) * 0.12;
    let mut px = Px::new(h, 0.70 + 0.34 * noise(q * 1.4, s + 5.0), 0.0);
    let n = if r > 8.0 { 5 } else { 2 };
    for i in 0..n {
        let f = i as f32 + s * 1.3;
        let c = Vec2::from_angle(f * 2.4) * (0.18 + 0.50 * noise(vec2(f * 3.7, 1.0), s));
        let cr = (0.10 + 0.17 * noise(vec2(f * 1.9, 7.0), s)).max(1.3 / r);
        let q = (u - c).length() / cr;
        if q < 1.0 {
            px.h -= (1.0 - q * q) * cr * 0.95;
            px.tone *= 0.72;
        } else if q < 1.28 {
            px.h += cr * 0.22;
            px.tone *= 1.12;
        }
    }
    // la veta: donde el ruido cruza por la mitad
    if seed % 2 == 1 && r > 4.0 {
        let v = (noise(u * 2.4 + vec2(s * 1.1, 4.0), s + 21.0) - 0.5).abs();
        let w = 0.012 + 0.34 / r;
        if v < w && k < 0.86 {
            px.mix = 1.0;
            px.h -= 0.06;
            px = px.lit(0.75 * (1.0 - v / w) + 0.15);
        }
    }
    Some(px)
}

// ───────────────────────────── tu nave ─────────────────────────────

/// Los materiales de tu nave: blanco, cian, vidrio, acero, fuego y el Pulso.
const PAINTS: [[u32; 6]; 6] = [
    [0x232a52, 0x4a5a8c, 0x8596be, 0xc3d0e6, 0xeef4fb, 0xffffff],
    [0x0c2f63, 0x14558f, 0x1f86c4, 0x35bfe6, 0x7deef7, 0xe6ffff],
    [0x101a47, 0x17327a, 0x2360b8, 0x3fa4ea, 0x9fe4ff, 0xffffff],
    [0x15162c, 0x272a48, 0x434866, 0x6a7090, 0x9aa1bb, 0xdfe5f0],
    [0x7a1f1c, 0xc2401c, 0xf0761c, 0xffab35, 0xffe07a, 0xffffff],
    [0x7a1233, 0xb81d47, 0xe83a5f, 0xff7a86, 0xffc2b8, 0xffffff],
];

/// Las mismas pinturas en la nave del otro: naranja de día, celeste de noche.
const MATE_PAINTS: [[u32; 6]; 6] = [
    [0x4a2418, 0x8a4a2a, 0xc98550, 0xeccb9c, 0xfbefdc, 0xffffff],
    [0x6a2410, 0xb04a16, 0xe8811c, 0xffb03a, 0xffdc82, 0xffffff],
    [0x102c47, 0x17507a, 0x2388b8, 0x3fc4ea, 0x9ff0ff, 0xffffff],
    [0x2c1a18, 0x4a3029, 0x6b4c3f, 0x94705c, 0xbf9c84, 0xf0e2d4],
    [0x103a7a, 0x1c70c2, 0x1cb0f0, 0x5fdcff, 0xb8f4ff, 0xffffff],
    [0x0c4f63, 0x14808f, 0x1fbcc4, 0x6ae6e6, 0xc2f7f7, 0xffffff],
];

/// Lado del sprite de tu nave.
pub const HERO: usize = 23;

/// Altura, tono y pintura de tu nave en el punto `q` (píxeles, la nariz hacia +x).
fn hero(q: Vec2) -> Option<(f32, f32, usize, bool)> {
    let y = q.y.abs();
    // la cabina, con su marco oscuro
    let c = ((q - vec2(3.0, 0.0)) / vec2(2.5, 1.3)).length();
    if c < 1.0 {
        return Some((2.9 + dome(c - 1.0, 1.0) * 1.5, 1.05, 2, false));
    }
    // el Pulso, latiendo detrás del piloto
    let p = (q - vec2(-1.8, 0.0)).length();
    if p < 1.1 {
        return Some((2.6, 1.0, 5, true));
    }
    // fuselaje: una aguja
    let w = if q.x > 0.5 {
        2.5 * (1.0 - ((q.x - 0.5) / 9.6).clamp(0.0, 1.0)).powf(0.72)
    } else {
        2.5
    };
    if q.x > -4.6 && q.x < 10.1 && y < w {
        let paint = if q.x > 7.4 { 1 } else { 0 };
        let ring = p < 1.9 || c < 1.3;
        return Some((1.5 + tube(y, w), if ring { 0.62 } else { 1.08 }, paint, false));
    }
    // toberas
    if q.x > -6.6 && q.x <= -4.6 && (y - 1.35).abs() < 1.15 {
        if q.x < -5.5 {
            return Some((1.0, 1.0, 4, true));
        }
        return Some((1.2 + tube(y - 1.35, 1.15), 0.8, 3, false));
    }
    // alas en flecha, un poco caídas: la de arriba queda más clara que la de abajo
    let front = 4.4 - (y - 1.6) * 1.32;
    let back = -3.2 - (y - 1.6) * 0.56;
    if y < 8.6 && q.x < front && q.x > back {
        let lead = (front - q.x) / 1.66;
        let h = 1.5 - 0.17 * y;
        if y > 3.0 && lead > 1.1 && lead < 2.5 {
            return Some((h, 1.12, 1, false));
        }
        if q.x - back < 1.1 {
            return Some((h - 0.3, 0.70, 3, false));
        }
        return Some((h, if y < 3.3 { 0.80 } else { 1.12 }, 0, false));
    }
    None
}

// ───────────────────────────── horneado ─────────────────────────────

/// Qué dibujar en una fila del atlas.
pub enum Art {
    Part(Part, f32),
    Rock(f32, u32),
    /// Tu nave a esta escala, ya con colores.
    Hero(f32),
    /// La del otro, en la travesía entre dos.
    Mate(f32),
    /// Una de tus otras versiones (1 a 6), a esta escala.
    Form(usize, f32),
}

const BAYER: [f32; 16] = [
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
];

/// Dibuja un ángulo de un sprite en `img`, con la esquina en `at`.
fn bake(img: &mut Image, art: &Art, size: usize, frame: usize, at: (usize, usize)) {
    let a = frame as f32 / FRAMES as f32 * TAU;
    let half = size as f32 / 2.0;
    let mut put = |x: usize, y: usize, c: [f32; 4]| {
        img.set_pixel((at.0 + x) as u32, (at.1 + y) as u32, Color::new(c[0], c[1], c[2], c[3]));
    };
    // el relieve entero, para sacar de los vecinos hacia dónde mira cada punto
    let mut cells: Vec<Option<(Px, usize, bool)>> = vec![None; size * size];
    let k = match art {
        Art::Part(_, r) | Art::Rock(r, _) => *r,
        Art::Hero(k) | Art::Mate(k) | Art::Form(_, k) => *k,
    };
    // las naves traen sus colores; las piezas se pintan después
    let own_paint: Option<(&[[u32; 6]; 6], [f32; 3])> = match art {
        Art::Hero(_) => Some((&PAINTS, [0.050, 0.055, 0.125])),
        Art::Mate(_) => Some((&MATE_PAINTS, [0.110, 0.050, 0.055])),
        Art::Form(w, _) => Some((&crate::cascos::PAINTS[*w - 1], crate::cascos::EDGE[*w - 1])),
        _ => None,
    };
    for y in 0..size {
        for x in 0..size {
            let q = rot(vec2(x as f32 + 0.5 - half, y as f32 + 0.5 - half), -a) / k;
            cells[y * size + x] = match art {
                Art::Part(p, r) => sculpt(*p, *r, q).map(|p| (p, 0, false)),
                Art::Rock(r, s) => rock(*r, *s, q).map(|p| (p, 0, false)),
                Art::Hero(_) | Art::Mate(_) | Art::Form(..) => match art {
                    Art::Form(w, _) => crate::cascos::hull(*w, q),
                    _ => hero(q),
                }
                .map(|(h, tone, paint, own)| {
                    (
                        Px {
                            h,
                            tone,
                            mix: 0.0,
                            glow: 0.0,
                        },
                        paint,
                        own,
                    )
                }),
            };
        }
    }
    let get = |x: i32, y: i32| {
        if x < 0 || y < 0 || x as usize >= size || y as usize >= size {
            None
        } else {
            cells[y as usize * size + x as usize]
        }
    };
    let light = vec3(-0.50, -0.68, 0.54);
    for y in 0..size {
        for x in 0..size {
            let (xi, yi) = (x as i32, y as i32);
            let Some((px, paint, own)) = get(xi, yi) else {
                let near = (-1..=1).any(|dy| (-1..=1).any(|dx| get(xi + dx, yi + dy).is_some()));
                if near {
                    let [r, g, b] = own_paint.map_or([0.0; 3], |p| p.1);
                    put(x, y, [r, g, b, 1.0]);
                }
                continue;
            };
            let h = |dx: i32, dy: i32| match get(xi + dx, yi + dy) {
                Some((p, ..)) => p.h * k,
                None => (px.h * k - 1.6).min(0.0),
            };
            let n = vec3(h(-1, 0) - h(1, 0), h(0, -1) - h(0, 1), 1.7).normalize();
            let dif = n.dot(light).max(0.0);
            let spec = (2.0 * n.dot(light) * n.z - light.z).max(0.0).powi(9);
            let grain = if size > 21 {
                (BAYER[(y % 4) * 4 + x % 4] / 16.0 - 0.47) * 0.10
            } else {
                0.0
            };
            let v = px.tone * (0.16 + 0.86 * dif) + spec * 0.42 * px.tone.min(1.0) + grain;
            match own_paint {
                Some((paints, _)) => {
                    let i = if own { 4 } else { ((v * 5.2) as usize).clamp(0, 5) };
                    let c = paints[paint][i];
                    put(
                        x,
                        y,
                        [
                            (c >> 16 & 255) as f32 / 255.0,
                            (c >> 8 & 255) as f32 / 255.0,
                            (c & 255) as f32 / 255.0,
                            1.0,
                        ],
                    );
                }
                None => {
                    // siete tonos, del más hondo al destello
                    let tone = (v * 7.0).round().clamp(1.0, 7.0) / 7.0;
                    put(x, y, [tone, px.mix, px.glow, 1.0]);
                }
            }
        }
    }
}

/// Una fila: el lado del cuadro, la primera casilla, cuántas caben por línea y dónde empieza.
#[derive(Clone, Copy)]
struct Row {
    size: usize,
    first: usize,
    cols: usize,
    top: usize,
}

/// Todas las piezas en una sola textura: así cientos de módulos se dibujan en muy pocas llamadas
/// a la GPU.
pub struct Atlas {
    pub tex: Texture2D,
    rows: Vec<Row>,
    paint: Material,
}

/// Ancho del atlas, y las tiras para las vigas entre piezas (abajo del todo).
const WIDE: usize = 2048;
const STRUT: usize = 5;

impl Atlas {
    fn layout(arts: &[(Art, usize)]) -> (Vec<Row>, usize) {
        let mut sizes: Vec<usize> = arts.iter().map(|a| a.1).collect();
        sizes.sort_unstable();
        sizes.dedup();
        let mut rows = vec![
            Row {
                size: 0,
                first: 0,
                cols: 1,
                top: 0
            };
            arts.len()
        ];
        let mut top = STRUT + 1;
        for s in sizes {
            let cols = WIDE / s;
            let mut first = 0;
            for (i, _) in arts.iter().enumerate().filter(|(_, a)| a.1 == s) {
                rows[i] = Row {
                    size: s,
                    first,
                    cols,
                    top,
                };
                first += FRAMES;
            }
            top += first.div_ceil(cols) * s;
        }
        (rows, top)
    }

    pub fn image(arts: &[(Art, usize)]) -> (Image, usize) {
        let (rows, high) = Self::layout(arts);
        let mut img = Image::gen_image_color(WIDE as u16, high as u16, Color::new(0.0, 0.0, 0.0, 0.0));
        // la viga: contorno, luz, medio, sombra, contorno
        for x in 0..32 {
            for (y, tone) in [0.0, 0.74, 0.5, 0.3, 0.0].into_iter().enumerate() {
                img.set_pixel(x, y as u32, Color::new(tone, 0.0, 0.0, 1.0));
            }
        }
        for ((art, size), row) in arts.iter().zip(&rows) {
            for f in 0..FRAMES {
                let i = row.first + f;
                bake(
                    &mut img,
                    art,
                    *size,
                    f,
                    (i % row.cols * size, row.top + i / row.cols * size),
                );
            }
        }
        (img, high)
    }

    pub fn build(arts: &[(Art, usize)]) -> Atlas {
        let (img, _) = Self::image(arts);
        let (rows, _) = Self::layout(arts);
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        let over = BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        );
        let paint = load_material(
            ShaderSource::Glsl {
                vertex: HULL_VERT,
                fragment: HULL_FRAG,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("area", UniformType::Float4),
                    UniformDesc::new("time", UniformType::Float1),
                    UniformDesc::new("lit", UniformType::Float1),
                ],
                textures: vec!["LightMap".to_string()],
                pipeline_params: PipelineParams {
                    color_blend: Some(over),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
            },
        )
        .unwrap_or_else(|e| panic!("error compilando el shader de las naves: {e:?}"));
        Atlas { tex, rows, paint }
    }

    /// La luz con la que se van a ver las naves de este cuadro (sin mapa: la interfaz).
    pub fn light(&self, map: Option<(&Texture2D, Rect)>, time: f32) {
        self.paint.set_uniform("time", time);
        self.paint.set_uniform("lit", if map.is_some() { 1.0f32 } else { 0.0 });
        if let Some((tex, a)) = map {
            self.paint.set_texture("LightMap", tex.clone());
            self.paint.set_uniform("area", vec4(a.x, a.y, a.w, a.h));
        }
    }

    /// Entre `begin` y `end` se dibujan piezas pintadas (`hull`, `strut`, `Ship::draw`).
    pub fn begin(&self) {
        gl_use_material(&self.paint);
    }

    pub fn end(&self) {
        gl_use_default_material();
    }

    fn cell(&self, id: usize, angle: f32) -> Rect {
        let r = self.rows[id];
        let i = r.first + frame_of(angle);
        Rect::new(
            (i % r.cols * r.size) as f32,
            (r.top + i / r.cols * r.size) as f32,
            r.size as f32,
            r.size as f32,
        )
    }

    /// El mismo dibujo, con los píxeles más grandes.
    pub fn draw_big(&self, id: usize, pos: Vec2, angle: f32, k: f32, color: Color) {
        let c = self.cell(id, angle);
        let w = (c.w * k).round();
        draw_texture_ex(
            &self.tex,
            (pos.x - w * 0.5).floor(),
            (pos.y - w * 0.5).floor(),
            color,
            DrawTextureParams {
                source: Some(c),
                dest_size: Some(Vec2::splat(w)),
                ..Default::default()
            },
        );
    }

    /// Tal como está en el atlas: tu nave, o la silueta de cualquier pieza.
    pub fn draw(&self, id: usize, pos: Vec2, angle: f32, color: Color) {
        let c = self.cell(id, angle);
        let h = (c.w / 2.0).floor();
        draw_texture_ex(
            &self.tex,
            pos.x.floor() - h,
            pos.y.floor() - h,
            color,
            DrawTextureParams {
                source: Some(c),
                ..Default::default()
            },
        );
    }

    fn quad(&self, p: [Vec2; 4], uv: Rect, coat: &Coat) {
        let (w, h) = (self.tex.width(), self.tex.height());
        let (u0, v0, u1, v1) = (uv.x / w, uv.y / h, (uv.x + uv.w) / w, (uv.y + uv.h) / h);
        let c: [u8; 4] = coat.hull.into();
        let n = vec4(coat.trim.r, coat.trim.g, coat.trim.b, coat.beat);
        let v = |p: Vec2, u: f32, v: f32| Vertex {
            position: vec3(p.x, p.y, 0.0),
            uv: vec2(u, v),
            color: c,
            normal: n,
        };
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(Some(&self.tex));
        gl.draw_mode(DrawMode::Triangles);
        gl.geometry(
            &[v(p[0], u0, v0), v(p[1], u1, v0), v(p[2], u1, v1), v(p[3], u0, v1)],
            &[0, 1, 2, 0, 2, 3],
        );
    }

    /// Una pieza con los colores de su nave (entre `begin` y `end`).
    pub fn hull(&self, id: usize, pos: Vec2, angle: f32, coat: &Coat) {
        let c = self.cell(id, angle);
        let h = (c.w / 2.0).floor();
        let a = pos.floor() - h;
        let b = a + c.w;
        self.quad([a, vec2(b.x, a.y), b, vec2(a.x, b.y)], c, coat);
    }

    /// Solo una tajada del sprite, de `from` a `to` (partes de su ancho).
    pub fn hull_cut(&self, id: usize, pos: Vec2, angle: f32, coat: &Coat, from: f32, to: f32) {
        let c = self.cell(id, angle);
        let (x0, x1) = ((c.w * from).round(), (c.w * to).round());
        let a = pos.floor() - (c.w / 2.0).floor();
        let (l, r) = (a.x + x0, a.x + x1);
        let uv = Rect::new(c.x + x0, c.y, x1 - x0, c.h);
        self.quad(
            [vec2(l, a.y), vec2(r, a.y), vec2(r, a.y + c.h), vec2(l, a.y + c.h)],
            uv,
            coat,
        );
    }

    /// La misma tajada, en silueta.
    pub fn draw_cut(&self, id: usize, pos: Vec2, angle: f32, color: Color, from: f32, to: f32) {
        let c = self.cell(id, angle);
        let (x0, x1) = ((c.w * from).round(), (c.w * to).round());
        let a = pos.floor() - (c.w / 2.0).floor();
        draw_texture_ex(
            &self.tex,
            a.x + x0,
            a.y,
            color,
            DrawTextureParams {
                source: Some(Rect::new(c.x + x0, c.y, x1 - x0, c.h)),
                ..Default::default()
            },
        );
    }

    /// La viga que une dos piezas, con la luz del lado de arriba.
    pub fn strut(&self, a: Vec2, b: Vec2, coat: &Coat) {
        let d = (b - a).normalize_or_zero();
        let mut n = vec2(-d.y, d.x);
        if n.dot(vec2(0.5, 0.7)) < 0.0 {
            n = -n;
        }
        let w = n * STRUT as f32 * 0.5;
        self.quad(
            [a - w, b - w, b + w, a + w],
            Rect::new(1.0, 0.0, 30.0, STRUT as f32),
            coat,
        );
    }
}

/// Los colores con los que se pinta una pieza.
#[derive(Clone, Copy)]
pub struct Coat {
    pub hull: Color,
    pub trim: Color,
    /// Desfase del parpadeo de sus luces (negativo: apagadas).
    pub beat: f32,
}

pub const HULL_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec4 color;
varying highp vec2 uv;
varying mediump vec4 trim;
varying highp vec2 at;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
    trim = normal;
    at = position.xy;
}"#;

/// Pone los colores: sombras hacia el violeta, luces hacia el blanco, y encima el resplandor de
/// lo que esté explotando cerca (el mismo mapa de luz del suelo).
pub const HULL_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
varying mediump vec4 trim;
varying highp vec2 at;
uniform sampler2D Texture;
uniform sampler2D LightMap;
uniform vec4 area;
uniform float time;
uniform float lit;
void main() {
    vec4 t = texture2D(Texture, uv);
    if (t.a < 0.5) discard;
    vec3 base = mix(color.rgb, trim.rgb, t.g);
    vec3 deep = base * base * 0.30 + vec3(0.035, 0.020, 0.075);
    vec3 c = mix(deep, base, smoothstep(0.10, 0.74, t.r));
    c = mix(c, vec3(1.0, 0.985, 0.95), smoothstep(0.74, 1.05, t.r) * 0.85);
    if (t.r < 0.05) c = vec3(0.042, 0.032, 0.080);
    if (lit > 0.5 && t.r > 0.05) {
        vec3 l = texture2D(LightMap, (at - area.xy) / area.zw).rgb;
        c += (base * 0.75 + 0.12) * min(l, vec3(1.6)) * (0.10 + 0.55 * t.r);
    }
    if (t.b > 0.02 && trim.a >= 0.0) {
        float pulse = 0.80 + 0.20 * sin(time * 5.0 + trim.a * 6.283);
        float g = t.b * pulse;
        vec3 hot = mix(trim.rgb * 0.55, trim.rgb, smoothstep(0.05, 0.55, g));
        hot = mix(hot, vec3(1.0, 1.0, 0.97), smoothstep(0.62, 1.0, g) * 0.92);
        c = hot;
    }
    gl_FragColor = vec4(c, color.a);
}"#;

/// La misma cuenta del shader, para ver los sprites sin abrir el juego.
#[cfg(test)]
pub fn shade(t: Color, coat: &Coat) -> Color {
    let s = |a: f32, b: f32, x: f32| step(a, b, x);
    let v = |c: Color| vec3(c.r, c.g, c.b);
    let base = v(coat.hull).lerp(v(coat.trim), t.g);
    let deep = base * base * 0.30 + vec3(0.035, 0.020, 0.075);
    let mut c = deep.lerp(base, s(0.10, 0.74, t.r));
    c = c.lerp(vec3(1.0, 0.985, 0.95), s(0.74, 1.05, t.r) * 0.85);
    if t.r < 0.05 {
        c = vec3(0.042, 0.032, 0.080);
    }
    if t.b > 0.02 {
        let g = t.b * 0.95;
        let trim = v(coat.trim);
        let hot = (trim * 0.55).lerp(trim, s(0.05, 0.55, g));
        c = hot.lerp(vec3(1.0, 1.0, 0.97), s(0.62, 1.0, g) * 0.92);
    }
    Color::new(c.x, c.y, c.z, t.a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::naves::{PARTS, SIZES};

    /// Hoja de contactos: `cargo test --release hoja -- --ignored`.
    #[test]
    #[ignore]
    fn hoja() {
        let tints: [(usize, usize); 6] = [(20, 18), (2, 10), (30, 8), (21, 12), (3, 28), (20, 26)];
        let angs = [0usize, 3, 9, 20];
        let (cw, ch) = (56usize, 56usize);
        let mut img = Image::gen_image_color(
            (cw * PARTS.len()) as u16,
            (ch * (SIZES.len() + 4)) as u16,
            Color::new(0.10, 0.09, 0.17, 1.0),
        );
        let mut stamp = |art: &Art, size: usize, f: usize, c: (usize, usize), coat: Option<Coat>| {
            let mut one = Image::gen_image_color(size as u16, size as u16, Color::new(0.0, 0.0, 0.0, 0.0));
            bake(&mut one, art, size, f, (0, 0));
            for y in 0..size {
                for x in 0..size {
                    let p = one.get_pixel(x as u32, y as u32);
                    if p.a > 0.5 {
                        let q = coat.map(|k| shade(p, &k)).unwrap_or(p);
                        img.set_pixel(
                            (c.0 + cw / 2 + x - size / 2) as u32,
                            (c.1 + ch / 2 + y - size / 2) as u32,
                            q,
                        );
                    }
                }
            }
        };
        for (i, p) in PARTS.into_iter().enumerate() {
            for (j, (r, size)) in SIZES.into_iter().enumerate() {
                let (h, t) = tints[(i + j) % 6];
                let coat = Coat {
                    hull: pal(h),
                    trim: pal(t),
                    beat: 0.0,
                };
                stamp(&Art::Part(p, r), size, angs[(i + j) % 4], (i * cw, j * ch), Some(coat));
            }
        }
        let y0 = SIZES.len() * ch;
        for i in 0..10 {
            let r = crate::eventos::METEOR_R[i / 2];
            let coat = Coat {
                hull: pal([4, 3][i % 2]),
                trim: pal([9, 18][i / 2 % 2]),
                beat: 0.0,
            };
            stamp(
                &Art::Rock(r, (i / 2 * 7 + i % 2 * 3 + 1) as u32),
                (r * 2.0 + 5.0) as usize | 1,
                i * 3,
                (i * cw, y0),
                Some(coat),
            );
        }
        for f in 0..12 {
            stamp(&Art::Hero(1.0), 23, f * 8 / 3, (f * cw, y0 + ch), None);
        }
        for f in 0..6 {
            stamp(
                &Art::Hero(crate::gfx::pow_n(0.74, f as i32)),
                23,
                0,
                (f * cw, y0 + 2 * ch),
                None,
            );
        }
        img.export_png("/tmp/shots/hoja.png");
    }
}
