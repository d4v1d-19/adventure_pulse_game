//! Ataques inventados: una gramática que se llama a sí misma.
//!
//! Un patrón es una descarga (anillo, abanico, flor, cruz, columna) o una operación sobre otros
//! patrones: repetirlo girando, hacer dos a la vez, encadenarlos o reflejarlo. Como las
//! operaciones se anidan, con cinco descargas y cuatro operaciones salen miles de ataques
//! distintos. Además hay balas semilla: a mitad de camino se parten en un anillo de balas, que
//! también pueden ser semillas.

use crate::jefes::ShotKind;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Ring(u32),
    /// Anillo con una salida cerca de donde estás.
    Gap(u32),
    /// Abanico apuntado a ti: cuántas y cada cuánto ángulo.
    Fan(u32, f32),
    /// Anillo con pétalos: unas balas van más rápido que otras.
    Flower(u32, u32),
    /// Brazos rectos de varias balas.
    Cross(u32, u32),
    /// Columna que avanza, con un hueco.
    Column(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Volley {
    pub form: Form,
    pub kind: ShotKind,
    pub speed: f32,
    /// Generaciones de semillas (0 = bala normal).
    pub seed: u8,
}

#[derive(Clone, Debug)]
pub enum Pat {
    Shoot(Volley),
    Repeat {
        times: u32,
        every: f32,
        turn: f32,
        inner: Box<Pat>,
    },
    Both(Box<Pat>, Box<Pat>),
    Then(Box<Pat>, f32, Box<Pat>),
    Mirror(Box<Pat>),
}

/// Una descarga ya puesta en el tiempo.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub at: f32,
    pub turn: f32,
    pub flip: f32,
    pub v: Volley,
}

/// Bala que hay que crear: posición, velocidad, tipo y semilla.
pub type Spawn = (Vec2, Vec2, ShotKind, u8);

/// Balas en las que se parte una semilla.
pub const SPLIT: u32 = 5;

impl Volley {
    /// Cuántas balas termina soltando, contando las de sus semillas.
    fn cost(&self) -> u32 {
        let n = match self.form {
            Form::Ring(n) | Form::Flower(n, _) => n,
            Form::Gap(n) => n * 4 / 5,
            Form::Fan(n, _) => n,
            Form::Cross(a, l) => a * l,
            Form::Column(n) => n.saturating_sub(3),
        };
        n * (1..=self.seed as u32).fold(1, |t, g| t + SPLIT.pow(g))
    }

    fn random(level: f32) -> Volley {
        let kind = [
            ShotKind::Dot,
            ShotKind::Dot,
            ShotKind::Needle,
            ShotKind::Orb,
            ShotKind::Fire,
        ][gen_range(0, 5)];
        let more = level.min(6.0) as u32;
        let form = match gen_range(0, 6) {
            0 => Form::Ring(gen_range(8, 12 + more)),
            1 => Form::Gap(gen_range(18, 24 + more)),
            2 => Form::Fan(gen_range(2, 4 + more / 2) * 2 - 1, gen_range(0.12, 0.3)),
            3 => {
                let p = gen_range(3, 6);
                Form::Flower(p * gen_range(3, 5), p)
            }
            4 => Form::Cross(gen_range(3, 6), gen_range(2, 4)),
            _ => Form::Column(gen_range(9, 14)),
        };
        // las semillas van en descargas de pocas balas
        let few = matches!(form, Form::Fan(..) | Form::Cross(3, 2) | Form::Cross(4, 2));
        let seed = (few && level > 1.5 && gen_range(0, 3) == 0) as u8
            * if level > 4.0 && gen_range(0, 3) == 0 { 2 } else { 1 };
        let speed = match form {
            Form::Fan(..) => gen_range(74.0, 100.0),
            Form::Column(_) => gen_range(58.0, 74.0),
            _ => gen_range(48.0, 72.0),
        } * if seed > 0 { 0.8 } else { 1.0 };
        Volley {
            form,
            kind: if seed > 0 { ShotKind::Orb } else { kind },
            speed,
            seed,
        }
    }
}

impl Pat {
    fn grow(depth: u32, level: f32) -> Pat {
        if depth == 0 {
            return Pat::Shoot(Volley::random(level));
        }
        let sub = || Box::new(Pat::grow(depth - 1, level));
        match gen_range(0, 10) {
            0..=4 => Pat::Repeat {
                times: gen_range(2, 7),
                every: gen_range(0.16, 0.62),
                turn: gen_range(0.06, 0.5) * [-1.0, 1.0][gen_range(0, 2)],
                inner: sub(),
            },
            5 => Pat::Both(sub(), sub()),
            6 | 7 => Pat::Then(sub(), gen_range(0.3, 0.9), sub()),
            _ => Pat::Mirror(sub()),
        }
    }

    pub fn cost(&self) -> u32 {
        match self {
            Pat::Shoot(v) => v.cost(),
            Pat::Repeat { times, inner, .. } => times * inner.cost(),
            Pat::Both(a, b) | Pat::Then(a, _, b) => a.cost() + b.cost(),
            Pat::Mirror(a) => 2 * a.cost(),
        }
    }

    pub fn length(&self) -> f32 {
        match self {
            Pat::Shoot(_) => 0.0,
            Pat::Repeat {
                times, every, inner, ..
            } => (*times - 1) as f32 * every + inner.length(),
            Pat::Both(a, b) => a.length().max(b.length()),
            Pat::Then(a, w, b) => a.length() + w + b.length(),
            Pat::Mirror(a) => a.length(),
        }
    }

    fn unroll(&self, at: f32, turn: f32, flip: f32, out: &mut Vec<Beat>) {
        match self {
            Pat::Shoot(v) => out.push(Beat { at, turn, flip, v: *v }),
            Pat::Repeat {
                times,
                every,
                turn: t,
                inner,
            } => {
                for k in 0..*times {
                    inner.unroll(at + k as f32 * every, turn + k as f32 * t * flip, flip, out);
                }
            }
            Pat::Both(a, b) => {
                a.unroll(at, turn, flip, out);
                b.unroll(at, turn, flip, out);
            }
            Pat::Then(a, w, b) => {
                a.unroll(at, turn, flip, out);
                b.unroll(at + a.length() + w, turn, flip, out);
            }
            Pat::Mirror(a) => {
                a.unroll(at, turn + 0.2, flip, out);
                a.unroll(at, -turn - 0.2, -flip, out);
            }
        }
    }
}

/// Inventa un ataque. `level` sube con la travesía; `share` reparte las balas entre varios
/// tiradores. Se descartan los que saldrían aburridos, eternos o imposibles.
pub fn invent(level: f32, share: f32) -> Vec<Beat> {
    let cap = ((34.0 + 11.0 * level).min(120.0) * share) as u32;
    let low = (cap / 3).max(5);
    let mut best: Option<Pat> = None;
    for _ in 0..80 {
        let depth = gen_range(1, if level > 2.0 { 4 } else { 3 });
        let p = Pat::grow(depth, level);
        let (c, l) = (p.cost(), p.length());
        if (low..=cap).contains(&c) && l < 4.2 {
            best = Some(p);
            break;
        }
    }
    let p = best.unwrap_or(Pat::Repeat {
        times: 3,
        every: 0.45,
        turn: 0.2,
        inner: Box::new(Pat::Shoot(Volley {
            form: Form::Fan(3, 0.2),
            kind: ShotKind::Needle,
            speed: 84.0,
            seed: 0,
        })),
    });
    let mut v = Vec::new();
    p.unroll(0.0, gen_range(0.0, TAU), 1.0, &mut v);
    v.sort_by(|a, b| a.at.total_cmp(&b.at));
    v
}

impl Beat {
    pub fn fire(&self, pos: Vec2, player: Vec2, out: &mut Vec<Spawn>) {
        let to = player - pos;
        let aim = to.y.atan2(to.x);
        let (s, kind, seed) = (self.v.speed, self.v.kind, self.v.seed);
        let mut put = |p: Vec2, a: f32, k: f32| out.push((p, Vec2::from_angle(a) * s * k, kind, seed));
        match self.v.form {
            Form::Ring(n) => {
                for k in 0..n {
                    put(pos, self.turn + k as f32 * TAU / n as f32, 1.0);
                }
            }
            Form::Gap(n) => {
                // la salida se mueve con el giro del patrón, siempre a tu alcance
                let hole = aim + (self.turn * 2.0).sin() * 0.7;
                for k in 0..n {
                    let a = k as f32 * TAU / n as f32;
                    let d = (a - hole + PI).rem_euclid(TAU) - PI;
                    if d.abs() > 0.34 {
                        put(pos, a, 1.0);
                    }
                }
            }
            Form::Fan(n, w) => {
                for k in 0..n {
                    let o = k as f32 - (n - 1) as f32 * 0.5;
                    put(pos, aim + o * w + (self.turn * 3.0).sin() * 0.16 * self.flip, 1.0);
                }
            }
            Form::Flower(n, p) => {
                for k in 0..n {
                    let a = k as f32 * TAU / n as f32;
                    put(pos, a + self.turn, 0.78 + 0.26 * (a * p as f32).cos());
                }
            }
            Form::Cross(arms, len) => {
                for k in 0..arms {
                    for j in 0..len {
                        put(pos, self.turn + k as f32 * TAU / arms as f32, 0.72 + 0.2 * j as f32);
                    }
                }
            }
            Form::Column(n) => {
                let skip = ((self.turn.sin() * 0.5 + 0.5) * (n - 3) as f32) as u32;
                for k in 0..n {
                    if k >= skip && k < skip + 3 {
                        continue;
                    }
                    let o = k as f32 - (n - 1) as f32 * 0.5;
                    let p = pos + vec2(0.0, o * 13.0);
                    put(p, if to.x < 0.0 { PI } else { 0.0 }, 1.0);
                }
            }
        }
    }
}

/// Las crías de una bala semilla.
pub fn sprout(pos: Vec2, vel: Vec2, seed: u8, out: &mut Vec<Spawn>) {
    let a0 = vel.y.atan2(vel.x);
    let kind = if seed > 1 { ShotKind::Orb } else { ShotKind::Dot };
    for k in 0..SPLIT {
        let a = a0 + PI / SPLIT as f32 + k as f32 * TAU / SPLIT as f32;
        out.push((pos, Vec2::from_angle(a) * 52.0, kind, seed - 1));
    }
}

/// Texto que vive lo que dure el juego (unas pocas palabras por partida).
pub fn keep(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_ataques_son_variados_y_justos() {
        macroquad::rand::srand(17);
        let mut kinds = std::collections::HashSet::new();
        for i in 0..600 {
            let level = (i % 12) as f32 * 0.6;
            let v = invent(level, 1.0);
            assert!(!v.is_empty() && v.last().unwrap().at < 5.0);
            let mut n = 0;
            for b in &v {
                let mut out = Vec::new();
                b.fire(vec2(300.0, 130.0), vec2(80.0, 120.0), &mut out);
                assert!(out.iter().all(|s| s.1.is_finite() && s.1.length() < 130.0));
                n += out.len();
            }
            assert!((3..=130).contains(&n), "{n} balas");
            kinds.insert(format!(
                "{:?}{:?}",
                v.iter().map(|b| b.v.form).collect::<Vec<_>>(),
                v.len()
            ));
        }
        assert!(kinds.len() > 400, "solo {} ataques distintos", kinds.len());
    }
}
