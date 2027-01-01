//! La hidra de Talasa.
//!
//! Cinco cuellos salen del agua y cada cabeza pelea a su manera: una escupe, otra quema, otra
//! muerde, otra sopla burbujas y la última llama a los peces. Como en el mito, si cortas una
//! cabeza salen dos... a menos que quemes el muñón antes de que retoñe. Para eso sirven los
//! barriles que trae la corriente, y tu Pulso.

use crate::criaturas::Pose;
use crate::dibujo::line;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

pub(crate) const LINKS: usize = 10;
/// Con cuántos puntos se dibuja un cuello: el primero y el último solo dicen hacia dónde sigue.
const SPINE: usize = 20;
/// Cuánto tarda un muñón en retoñar.
const REGROW: f32 = 4.2;
/// Más cabezas que esto no caben en la pantalla.
const CROWD: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Neck {
    /// Sale del agua.
    Rise,
    Idle,
    Attack,
    /// Cortado: retoña si nadie lo quema.
    Stump,
    /// Quemado: se hunde.
    Burnt,
}

/// Dos manos apretándole el cuello.
#[derive(Clone, Copy)]
pub(crate) struct Grip {
    /// La de arriba, pegada a la cabeza, y la de abajo.
    pub(crate) high: Vec2,
    pub(crate) low: Vec2,
    /// Qué tanto aprieta cada una (0..1).
    pub(crate) top: f32,
    pub(crate) bottom: f32,
}

pub(crate) struct Head {
    /// Dónde sale del agua, en fracciones de la pantalla.
    pub(crate) base: Vec2,
    pub(crate) home: Vec2,
    pub(crate) pos: Vec2,
    pub(crate) ang: f32,
    pub(crate) jaw: f32,
    pub(crate) open: f32,
    pub(crate) glow: f32,
    pub(crate) hp: f32,
    pub(crate) max: f32,
    pub(crate) hit: f32,
    pub(crate) kind: u8,
    pub(crate) gen: u8,
    pub(crate) phase: f32,
    pub(crate) state: Neck,
    /// Segundos en este estado.
    pub(crate) st: f32,
    pub(crate) aim: Vec2,
    /// Tamaño (las que retoñan son más chicas).
    pub(crate) size: f32,
    /// Qué tan derecho sube el cuello antes de doblarse (0 en su casa, donde se le ve desde arriba).
    pub(crate) rise: f32,
    /// Alguien la tiene agarrada.
    pub(crate) grip: Option<Grip>,
    /// Cuánto tarda su muñón en retoñar.
    pub(crate) regrow: f32,
    /// Era títere y ya no: no pelea, y se le quitó lo podrido.
    free: bool,
}

pub struct Hydra {
    heads: Vec<Head>,
    t: f32,
    k: f32,
    max: f32,
    next: f32,
    last: usize,
    barrel: f32,
    cuts: u32,
    burnt: u32,
    told: bool,
    /// Trae coraza: ni las chicas se quedan cortadas, ni el Pulso las quema.
    iron: bool,
    warned: bool,
    /// Segundos desde que cayó la última cabeza.
    sink: f32,
    /// Lomos: (lugar en fracciones, tamaño, fase).
    humps: [(Vec2, f32, f32); 3],
    /// La mueve el Corazón (`invoca.rs`): ni barriles ni muñones.
    puppet: bool,
    diving: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Head {
    pub(crate) fn new(i: usize, kind: u8, gen: u8, hp: f32) -> Head {
        let base = [
            vec2(0.985, 0.34),
            vec2(0.90, 0.50),
            vec2(0.84, 0.70),
            vec2(0.915, 0.86),
            vec2(0.985, 0.99),
        ][i % 5];
        let home = [
            vec2(0.72, 0.13),
            vec2(0.60, 0.30),
            vec2(0.54, 0.50),
            vec2(0.61, 0.70),
            vec2(0.73, 0.87),
        ][i % 5];
        Head {
            base,
            home,
            pos: Vec2::ZERO,
            ang: 0.0,
            jaw: 0.0,
            open: 0.0,
            glow: 0.0,
            hp,
            max: hp,
            hit: 0.0,
            kind,
            gen,
            phase: gen_range(0.0, TAU),
            state: Neck::Rise,
            st: -0.36 * i as f32,
            aim: Vec2::ZERO,
            size: if gen == 0 { 1.22 } else { 0.92 },
            rise: 0.0,
            grip: None,
            regrow: REGROW,
            free: false,
        }
    }

    pub(crate) fn alive(&self) -> bool {
        matches!(self.state, Neck::Idle | Neck::Attack | Neck::Rise)
    }

    pub(crate) fn mouth(&self) -> Vec2 {
        self.pos + rot(vec2(-34.0, 6.0) * self.size, self.ang)
    }

    /// La nuca: donde el cuello se vuelve cabeza.
    fn nape(&self) -> Vec2 {
        self.pos + rot(vec2(9.0, 1.0) * self.size, self.ang)
    }

    /// Un punto del cuello, del agua (0) a la nuca (1): (x, y, radio). Un poco afuera de esos dos
    /// también contesta: la curva sigue derecho.
    fn along(&self, b: Vec2, t: f32, u: f32) -> Vec3 {
        let p0 = self.base * b;
        let p3 = self.nape();
        // sale hacia arriba y se dobla hacia ti
        let reach = (p0.x - p3.x).max(20.0);
        let tall = self.rise * (p0.y - p3.y).max(0.0);
        let lift = 58.0 + 0.16 * reach + tall;
        let p1 = p0 + vec2(8.0, -lift);
        let p2 = p3
            + rot(
                vec2(0.42 * reach + 16.0 + 26.0 * self.rise, -10.0 - 0.16 * tall),
                self.ang * 0.7,
            );
        let v = 1.0 - u;
        let q = p0 * v * v * v + p1 * 3.0 * v * v * u + p2 * 3.0 * v * u * u + p3 * u * u * u;
        let sway = (t * 2.1 - u * 5.0 + self.phase).sin() * 5.0 * (u * PI).sin();
        let w = 0.35 + 0.53 * self.size;
        let r = (18.5 - 7.0 * u.clamp(0.0, 1.0) + 1.2 * (u * PI).sin()) * w;
        let free = vec3(q.x + sway * 0.4, q.y + sway, r);
        match &self.grip {
            Some(g) => free.lerp(self.held(g, p0, p3, w, u), g.top),
            None => free,
        }
    }

    /// El mismo cuello cuando lo tienen agarrado: sube del agua a la mano de abajo, va tirante
    /// hasta la de arriba, y donde aprietan se adelgaza.
    fn held(&self, g: &Grip, p0: Vec2, p3: Vec2, w: f32, u: f32) -> Vec3 {
        let dir = dir_or(g.high - g.low, vec2(0.0, -1.0));
        let k = g.bottom;
        let mid = (g.low + g.high) * 0.5;
        let pinch = |c: Vec2, r: f32| vec3(c.x, c.y, r * w);
        let under = p0.lerp(g.low, 0.5) + vec2(-14.0, 4.0) - dir * 6.0;
        let keys = [
            pinch(p0 + vec2(6.0, 40.0), 19.0),
            pinch(p0, 18.2),
            pinch(under, 17.4),
            pinch(g.low - dir * 26.0, 16.6),
            pinch(g.low, 16.0 - 3.6 * k),
            pinch(mid + vec2(5.0 * (1.0 - k), 0.0), 15.9),
            pinch(g.high, 11.3),
            pinch(g.high + dir * 30.0, 14.4),
            pinch(p3, 11.4),
            pinch(p3 + (p3 - g.high - dir * 30.0) * 0.8, 11.0),
        ];
        let n = keys.len() - 3;
        let x = u * n as f32;
        let i = (x.floor().max(0.0) as usize).min(n - 1);
        let f = x - i as f32;
        let (a, b, c, d) = (keys[i], keys[i + 1], keys[i + 2], keys[i + 3]);
        // Catmull-Rom: pasa por todos los puntos sin quebrarse
        ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f * f + (b * 3.0 - a - c * 3.0 + d) * f * f * f)
            * 0.5
    }

    /// El cuello entero, del agua a la nuca: (x, y, radio).
    pub(crate) fn chain(&self, b: Vec2, t: f32) -> [Vec3; LINKS] {
        std::array::from_fn(|i| self.along(b, t, i as f32 / (LINKS - 1) as f32))
    }

    /// Cómo está parada, para dibujarla, y dónde cae la esquina de su cuadro. `foam`: el agua hace
    /// espuma donde sale (si no hay mar de adelante que la tape).
    pub(crate) fn pose(&self, b: Vec2, t: f32, foam: bool) -> (Vec2, Pose) {
        let spine: [Vec3; SPINE] = std::array::from_fn(|i| self.along(b, t, (i as f32 - 1.0) / (SPINE - 3) as f32));
        let stump = matches!(self.state, Neck::Stump | Neck::Burnt);
        let pad = if stump { 40.0 } else { 58.0 } * self.size + 8.0;
        let (mut lo, mut hi) = (self.pos - pad, self.pos + pad);
        for c in &spine[1..SPINE - 1] {
            lo = lo.min(c.truncate() - c.z - 28.0);
            hi = hi.max(c.truncate() + c.z + 28.0);
        }
        // lo que quede afuera de la pantalla no se dibuja
        let (lo, hi) = (lo.max(Vec2::splat(-4.0)).floor(), hi.min(b + 4.0).ceil());
        let mut p = Pose::new((hi - lo).max(Vec2::ONE), Vec2::ZERO, t + self.phase);
        p.p[0] = vec4(self.ang, self.jaw, self.open, self.glow);
        // el destello parpadea: con fuego continuo se le iría el color
        let flash = if self.hit > 0.0 && (t * 15.0).fract() < 0.4 {
            0.16
        } else {
            0.0
        };
        p.p[1] = vec4(flash, self.kind as f32, self.size, stump as u8 as f32);
        let grow = if self.state == Neck::Stump {
            ease(0.5, self.regrow, self.st)
        } else {
            0.0
        };
        let burnt = (self.state == Neck::Burnt) as u8 as f32;
        p.p[2] = vec4(grow, burnt, spine_pts(&mut p, &spine, lo), foam as u8 as f32);
        (lo, p)
    }
}

/// Mete los puntos de un cuello en su pose; devuelve lo que mide.
fn spine_pts(p: &mut Pose, spine: &[Vec3; SPINE], lo: Vec2) -> f32 {
    let mut run = 0.0;
    for i in 0..SPINE {
        let c = spine[i];
        if i > 1 && i < SPINE - 1 {
            run += c.truncate().distance(spine[i - 1].truncate());
        }
        p.pts[i] = vec4(c.x - lo.x, c.y - lo.y, c.z, run);
    }
    run
}

impl Hydra {
    pub fn new(k: f32) -> Hydra {
        let hp = 19.0 * k;
        // el orden de las cabezas cambia en cada partida
        let mut kinds = [0u8, 1, 2, 3, 4];
        for i in (1..5).rev() {
            kinds.swap(i, gen_range(0, i + 1));
        }
        Hydra {
            heads: (0..5).map(|i| Head::new(i, kinds[i], 0, hp)).collect(),
            t: 0.0,
            k,
            max: hp * 5.0,
            next: 3.6,
            last: 9,
            barrel: 5.0,
            cuts: 0,
            burnt: 0,
            told: false,
            iron: false,
            warned: false,
            sink: 0.0,
            humps: [
                (vec2(0.955, 0.20), 62.0, 0.0),
                (vec2(0.76, 0.60), 40.0, 1.9),
                (vec2(0.80, 0.93), 50.0, 3.6),
            ],
            puppet: false,
            diving: 0.0,
        }
    }

    pub fn puppet(&mut self) {
        self.puppet = true;
        self.next = 4.4;
    }

    /// Se va al fondo, entera.
    pub fn dive(&mut self) {
        self.diving = self.diving.max(0.01);
        for n in self.heads.iter_mut() {
            n.free = true;
            n.state = Neck::Idle;
            n.home = n.base + vec2(0.05, 0.34);
        }
    }

    /// Le cortaron la arteria a esa cabeza.
    pub fn let_go(&mut self, i: usize) {
        if let Some(n) = self.heads.get_mut(i) {
            n.free = true;
            n.state = Neck::Idle;
            n.st = 0.0;
        }
    }

    /// Detrás de la nuca, por encima del cuello.
    pub fn nape_of(&self, i: usize, b: Vec2) -> Option<Vec2> {
        let n = self.heads.get(i)?;
        let c = n.along(b, self.t, 0.80);
        Some(vec2(c.x, c.y - c.z - 5.0))
    }

    /// Las redondas que ocupa.
    pub fn body(&self, b: Vec2, v: &mut Vec<(Vec2, f32)>) {
        for n in self.heads.iter().filter(|n| n.state != Neck::Rise || n.st > 0.9) {
            v.push((n.pos, 17.0 * n.size));
            v.push((n.mouth(), 11.0 * n.size));
            v.extend(n.chain(b, self.t)[2..].iter().map(|c| (c.truncate(), c.z)));
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        for h in self.heads.iter_mut() {
            h.pos *= k;
            h.aim *= k;
        }
    }

    /// Para pruebas: quema todas las cabezas.
    pub fn debug_end(&mut self) {
        for n in self.heads.iter_mut().filter(|n| n.state != Neck::Burnt) {
            n.state = Neck::Burnt;
            n.st = 0.0;
        }
    }

    pub fn dead(&self) -> bool {
        self.sink > 2.6
    }

    /// Para pruebas: cómo va cada cabeza.
    pub fn debug(&self, b: Vec2) -> String {
        self.heads
            .iter()
            .map(|n| {
                let q = n.pos / b;
                format!(
                    "[{} g{} {:?} {:.0} ({:.2},{:.2})]",
                    n.kind, n.gen, n.state, n.hp, q.x, q.y
                )
            })
            .collect()
    }

    fn left(&self) -> usize {
        self.heads.iter().filter(|h| h.alive()).count()
    }

    pub fn bar(&self) -> (f32, String) {
        let hp: f32 = self
            .heads
            .iter()
            .map(|h| match h.state {
                Neck::Stump => h.max * 0.45,
                Neck::Burnt => 0.0,
                _ => h.hp.max(0.0),
            })
            .sum();
        let n = self.left();
        let sub = if self.heads.iter().any(|h| h.state == Neck::Stump) {
            if self.iron {
                "¡QUEMA EL MUÑÓN! BARRIL O VOLKÁN"
            } else {
                "¡QUEMA EL MUÑÓN! BARRIL O PULSO"
            }
            .to_string()
        } else if n == 1 {
            "LE QUEDA 1 CABEZA".to_string()
        } else {
            format!("LE QUEDAN {n} CABEZAS")
        };
        (hp / self.max, if self.t < 2.0 { String::new() } else { sub })
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.heads.iter().filter(|h| h.alive() && h.st > 0.6).map(|h| h.pos));
    }

    pub fn touch(&self, p: Vec2, b: Vec2) -> Option<Blow> {
        self.heads
            .iter()
            .filter(|h| h.state != Neck::Burnt && (h.state != Neck::Rise || h.st > 0.9))
            .any(|h| {
                let bite = h.state != Neck::Stump
                    && (h.pos.distance(p) < 13.0 * h.size + hitbox()
                        || h.mouth().distance(p) < 8.0 * h.size + hitbox());
                bite || h
                    .chain(b, self.t)
                    .iter()
                    .any(|c| c.truncate().distance(p) < c.z * 0.8 + hitbox())
            })
            .then_some(Blow::Crash)
    }

    pub fn lights(&self, v: &mut Vec<Light>) {
        for h in self.heads.iter().filter(|h| h.alive()) {
            v.push(Light {
                pos: h.mouth(),
                z: 16.0,
                radius: 60.0 + 80.0 * h.glow,
                color: hue(h.kind),
                intensity: 0.35 + 1.5 * h.glow,
            });
        }
    }
}

/// Qué cabeza sale ahora: una de las que menos haya, para que siempre sean distintas.
pub(crate) fn fresh_kind(have: &[u8]) -> u8 {
    let count = |k: u8| have.iter().filter(|x| **x == k).count();
    let least = (0..5).map(count).min().unwrap_or(0);
    let rare: Vec<u8> = (0..5).filter(|k| count(*k) == least).collect();
    rare[gen_range(0, rare.len())]
}

pub(crate) fn hue(kind: u8) -> Vec3 {
    [
        vec3(0.33, 0.89, 1.0),
        vec3(1.0, 0.36, 0.23),
        vec3(1.0, 0.84, 0.29),
        vec3(0.79, 0.48, 1.0),
        vec3(0.55, 1.0, 0.48),
    ][kind as usize % 5]
}

impl Game {
    pub fn update_hydra(&mut self, h: &mut Hydra, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let rage = 1.0 + 0.13 * h.cuts.min(6) as f32;
        h.t += dt;
        if h.diving > 0.0 {
            h.diving += dt;
        }
        h.iron = self.armored() && !h.puppet;
        if h.heads.is_empty() {
            self.drown_hydra(h, dt);
            return;
        }
        // ── de quién es el turno ──
        h.next -= dt * rage;
        if h.next <= 0.0 {
            let idle: Vec<usize> = (0..h.heads.len())
                .filter(|&i| h.heads[i].state == Neck::Idle && !h.heads[i].free && i != h.last)
                .collect();
            let idle = if idle.is_empty() {
                (0..h.heads.len())
                    .filter(|&i| h.heads[i].state == Neck::Idle && !h.heads[i].free)
                    .collect()
            } else {
                idle
            };
            if !idle.is_empty() {
                // de cada tres turnos, uno es para la cabeza que más te cuesta
                let fav = match self.run.weak.worst() {
                    Some(Blow::Beam | Blow::Bolt | Blow::Fire) => 1,
                    Some(Blow::Crash | Blow::Wall) => 2,
                    Some(Blow::Swarm | Blow::Rock | Blow::Mine) => 4,
                    Some(Blow::Read) => 0,
                    _ => 9,
                };
                let pick = idle
                    .iter()
                    .copied()
                    .find(|&i| h.heads[i].kind == fav && gen_range(0, 3) == 0)
                    .unwrap_or(idle[gen_range(0, idle.len())]);
                let n = &mut h.heads[pick];
                n.state = Neck::Attack;
                n.st = 0.0;
                n.aim = player;
                h.last = pick;
                self.snd(if n.kind == 1 { Sfx::LanceWarn } else { Sfx::Charge });
            }
            h.next = gen_range(1.15, 1.7) * if h.left() <= 2 { 0.72 } else { 1.0 };
        }
        // el fuego de Volkán quema todos los muñones a la vez
        if self.volkan_burns() {
            let all: Vec<usize> = (0..h.heads.len())
                .filter(|&i| h.heads[i].state == Neck::Stump)
                .collect();
            for i in all {
                self.burn_stump(h, i);
            }
        }
        // ── barriles: siempre hay con qué quemar, pero con la coraza puesta llegan menos ──
        h.barrel -= dt * if self.armored() { 0.6 } else { 1.0 };
        let stump = h
            .heads
            .iter()
            .filter(|n| n.state == Neck::Stump)
            .map(|n| n.pos.y)
            .next();
        if h.barrel <= 0.0 && self.x.tanks.len() < 3 && !h.puppet {
            h.barrel = if stump.is_some() { 3.0 } else { 7.5 };
            let y = stump.unwrap_or_else(|| gen_range(0.2, 0.8) * b.y);
            self.drop_tank(vec2(b.x + 10.0, y.clamp(24.0, b.y - 20.0)));
        }

        let mut grown = Vec::new();
        // las últimas ya no cuidan su lugar: te buscan a tu altura
        let few = h.left() <= 2;
        for i in 0..h.heads.len() {
            let n = &mut h.heads[i];
            n.st += dt;
            n.hit -= dt;
            let mut goal = n.home * b
                + vec2(
                    9.0 * (h.t * 1.15 + n.phase).sin(),
                    11.0 * (h.t * 0.85 + n.phase * 1.7).cos(),
                );
            let look = {
                let d = n.pos - player;
                // el hocico mira a la izquierda: el ángulo se mide desde ahí
                d.y.atan2(d.x.abs().max(30.0)).clamp(-0.75, 0.75)
            };
            let (mut jaw, mut open, mut glow) = (0.10 + 0.08 * (h.t * 1.7 + n.phase).sin(), 0.12, 0.0f32);
            let mut quick = 2.4;
            let st = n.st;
            let mark = |x: f32| st >= x && st - dt < x;
            match n.state {
                Neck::Rise => {
                    if st <= 0.0 {
                        n.pos = n.base * b + vec2(0.0, 6.0);
                        continue;
                    }
                    if mark(0.02) {
                        self.snd(Sfx::Whoosh);
                        self.shake = self.shake.max(5.0);
                        self.shake = self.shake.max(8.0);
                        self.snd(Sfx::Slam);
                        self.parts.burst(n.base * b, Ramp::Cyan, 40, 150.0, 0.8);
                        self.push_wave(n.base * b, 1.4, 260.0);
                        // la columna de agua que levanta al salir
                        for _ in 0..26 {
                            self.parts.spark(
                                n.base * b + vec2(gen_range(-22.0, 18.0), gen_range(-6.0, 6.0)),
                                vec2(gen_range(-90.0, 40.0), -gen_range(50.0, 210.0)),
                                1.0,
                                1.1,
                                Ramp::Cyan,
                                2,
                                false,
                            );
                        }
                    }
                    quick = 2.8;
                    open = 1.0;
                    jaw = 0.9;
                    if st > 1.5 {
                        n.state = Neck::Idle;
                        n.st = 0.0;
                    }
                }
                Neck::Idle => {
                    if few {
                        goal.y += (player.y.clamp(30.0, b.y - 30.0) - goal.y) * 0.6;
                    }
                }
                Neck::Attack => {
                    let wind = [0.55, 0.95, 0.90, 0.70, 0.65][n.kind as usize % 5];
                    open = 1.0;
                    glow = ease(0.0, wind, st);
                    jaw = 0.35 + 0.65 * glow;
                    let m = n.mouth();
                    let gen = if n.gen == 0 { 1.0 } else { 0.7 };
                    match n.kind {
                        // chorro de agujas que serpentea
                        0 => {
                            goal += vec2(22.0 * (1.0 - glow), 0.0);
                            let gap = 0.105 / gen;
                            if st > wind && st < wind + 1.25 && (st / gap).floor() != ((st - dt) / gap).floor() {
                                let a = (player - m).to_angle() + 0.30 * ((st - wind) * 6.0).sin();
                                for s in [-0.07f32, 0.07] {
                                    self.enemy_shot(m, Vec2::from_angle(a + s) * 128.0 * bs, ShotKind::Needle);
                                }
                                self.snd(Sfx::Graze);
                            }
                            if st > wind + 1.6 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // haz de vapor que barre
                        1 => {
                            let k = ((st - wind) / 1.5).clamp(0.0, 1.0);
                            if st < wind * 0.55 {
                                n.aim = player;
                            }
                            let d = dir_or(n.aim - m, Vec2::NEG_X);
                            let turn = if n.aim.y > n.pos.y { -1.0 } else { 1.0 };
                            let a = d.to_angle() + turn * (0.30 - 0.62 * k);
                            let end = m + Vec2::from_angle(a) * 900.0;
                            if st < wind {
                                self.beams.push(Beam::now(m, end, 5.0 * gen, Ramp::Red, true));
                            } else if st < wind + 1.5 {
                                if mark(wind + 0.001) {
                                    self.snd(Sfx::LanceFire);
                                }
                                self.shake = self.shake.max(2.5);
                                self.beams.push(Beam::now(m, end, 5.0 * gen, Ramp::Red, false));
                            }
                            if st > wind + 1.9 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // mordida: se estira de lado a lado
                        2 => {
                            if st < wind {
                                if st < wind * 0.5 {
                                    n.aim = player;
                                }
                                goal = vec2(n.home.x * b.x + 36.0, n.aim.y);
                                quick = 5.0;
                                self.lanes.push((n.aim.y, 40.0 * gen));
                            } else if st < wind + 0.55 {
                                goal = vec2(b.x * 0.07 + 30.0, n.aim.y);
                                quick = 9.0;
                                jaw = if st < wind + 0.34 { 1.0 } else { 0.0 };
                                if mark(wind + 0.34) {
                                    self.snd(Sfx::Slam);
                                    self.shake = self.shake.max(6.0);
                                    self.push_wave(m, 1.3, 260.0);
                                    for k in 0..6 {
                                        let a = k as f32 * TAU / 6.0 + 0.3;
                                        self.enemy_shot(m, Vec2::from_angle(a) * 70.0 * bs, ShotKind::Orb);
                                    }
                                }
                            } else {
                                quick = 1.7;
                                jaw = 0.2;
                                open = 0.3;
                                glow = 0.0;
                                if st > wind + 1.9 {
                                    n.state = Neck::Idle;
                                    n.st = 0.0;
                                }
                            }
                        }
                        // burbujas: anillos lentos con salida
                        3 => {
                            for k in 0..3 {
                                if mark(wind + 0.42 * k as f32) {
                                    let gap = (player - m).to_angle() + [0.5, -0.5, 0.0][k];
                                    let count = if n.gen == 0 { 15 } else { 10 };
                                    for i in 0..count {
                                        let a = i as f32 * TAU / count as f32 + 0.2 * k as f32;
                                        let off = (a - gap + PI).rem_euclid(TAU) - PI;
                                        if off.abs() > 0.34 {
                                            self.enemy_shot(m, Vec2::from_angle(a) * 52.0 * bs, ShotKind::Orb);
                                        }
                                    }
                                    self.ring_fx(m, 120.0, 0.5, Ramp::Magenta);
                                    self.snd(Sfx::Split);
                                }
                            }
                            if st > wind + 1.7 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // llama a los peces
                        _ => {
                            goal.y -= 26.0 * glow;
                            if mark(wind) {
                                self.snd(Sfx::Collapse);
                                self.shake = self.shake.max(4.0);
                                self.ring_fx(m, 240.0, 0.6, Ramp::Lime);
                                self.call_fish(if n.gen == 0 { 7 } else { 4 });
                            }
                            if st > wind + 1.4 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                    }
                }
                Neck::Stump => {
                    // el muñón se sacude y se encoge
                    let back = (n.home * b).lerp(n.base * b, 0.34) + vec2(0.0, -12.0);
                    goal = back + vec2((h.t * 9.0 + n.phase).sin() * 4.0, (h.t * 11.0).cos() * 5.0);
                    quick = 3.0;
                    if gen_range(0.0, 1.0) < dt * 16.0 {
                        self.parts.spark(
                            n.pos,
                            vec2(gen_range(-50.0, 0.0), gen_range(-30.0, 40.0)),
                            0.7,
                            1.4,
                            Ramp::Magenta,
                            2,
                            true,
                        );
                    }
                    if st > REGROW {
                        grown.push(i);
                    }
                }
                Neck::Burnt => {
                    goal = n.base * b + vec2(0.0, 16.0);
                    quick = 1.1 + st;
                    if gen_range(0.0, 1.0) < dt * 26.0 {
                        let c = if gen_range(0, 3) == 0 { Ramp::Fire } else { Ramp::Steel };
                        self.parts.spark(
                            n.pos,
                            vec2(gen_range(-14.0, 14.0), -gen_range(16.0, 50.0)),
                            0.9,
                            1.0,
                            c,
                            2,
                            false,
                        );
                    }
                }
            }
            if h.t > 2.35 && h.t < 3.15 && n.alive() {
                // recién salidas, rugen todas a la vez
                (jaw, open, glow) = (1.0, 1.0, 0.55);
                goal.x -= 18.0;
                quick = 6.0;
            }
            n.pos += (goal - n.pos) * (1.0 - (-quick * dt).exp());
            let face = if n.alive() { look } else { 0.2 * (h.t * 3.0).sin() };
            n.ang += (face - n.ang) * (1.0 - (-5.0 * dt).exp());
            n.jaw += (jaw - n.jaw) * (1.0 - (-13.0 * dt).exp());
            n.open += (open - n.open) * (1.0 - (-7.0 * dt).exp());
            n.glow += (glow - n.glow) * (1.0 - (-10.0 * dt).exp());
        }
        // ── retoños ──
        for i in grown.into_iter().rev() {
            let old = h.heads.remove(i);
            // de una chica sale otra, no dos
            let most = if old.gen > 0 { 1 } else { 2 };
            let room = CROWD.saturating_sub(h.heads.len()).clamp(1, most);
            let c = old.pos;
            self.boom(c, 8.0, Ramp::Magenta);
            self.push_wave(c, 1.8, 300.0);
            self.snd(Sfx::Split);
            for s in 0..room {
                let side = if room == 1 { 0.0 } else { s as f32 * 2.0 - 1.0 };
                let have: Vec<u8> = h.heads.iter().filter(|n| n.alive()).map(|n| n.kind).collect();
                let mut n = Head::new(0, fresh_kind(&have), old.gen + 1, 8.0 * h.k);
                n.base = old.base + vec2(0.022 * side, 0.02 * side);
                n.home = (old.home + vec2(0.03 * side.abs(), 0.085 * side)).clamp(vec2(0.42, 0.10), vec2(0.80, 0.92));
                n.pos = c + vec2(0.0, 6.0 * side);
                n.state = Neck::Idle;
                n.st = 0.7;
                h.heads.push(n);
            }
            self.banner(
                if room == 2 {
                    "¡LE SALIERON DOS!"
                } else {
                    "¡LE VOLVIÓ A SALIR!"
                },
                "QUEMA EL MUÑÓN ANTES DE QUE RETOÑE",
                Ramp::Lime,
            );
            self.run.mind.say("ME ENCANTA CUANDO HACE ESO.");
        }
        // las quemadas terminan de hundirse
        let was = h.heads.len();
        h.heads.retain(|n| !(n.state == Neck::Burnt && n.st > 1.7));
        if h.heads.len() < was {
            self.snd(Sfx::Whoosh);
        }
        if h.heads.is_empty() {
            self.ebullets.clear();
            self.beams.clear();
            self.lanes.clear();
            self.slowmo = self.slowmo.max(0.9);
            self.snd(Sfx::Collapse);
        }
    }

    /// Sin cabezas, el cuerpo se va al fondo.
    fn drown_hydra(&mut self, h: &mut Hydra, dt: f32) {
        let b = self.bounds;
        h.sink += dt;
        self.shake = self.shake.max(4.0);
        if gen_range(0.0, 1.0) < dt * 14.0 {
            let (c, r, _) = h.humps[gen_range(0, 3)];
            let q = c * b + vec2(gen_range(-r, r), gen_range(-r * 0.4, 4.0));
            self.boom(
                q,
                gen_range(4.0, 9.0),
                if gen_range(0, 2) == 0 { Ramp::Cyan } else { Ramp::Lime },
            );
        }
    }

    fn cut_head(&mut self, h: &mut Hydra, i: usize) {
        let n = &mut h.heads[i];
        let c = n.pos;
        let small = n.gen > 0 && !h.iron;
        n.state = if small { Neck::Burnt } else { Neck::Stump };
        n.st = 0.0;
        n.hp = 0.0;
        n.glow = 0.0;
        h.cuts += 1;
        self.boom(c, 10.0, Ramp::Magenta);
        self.parts.burst(c, Ramp::Magenta, 40, 170.0, 0.8);
        self.push_wave(c, 2.0, 340.0);
        self.shake = self.shake.max(9.0);
        self.slowmo = self.slowmo.max(0.25);
        self.spawn_gems(c, if small { 7 } else { 14 });
        self.add_score(if small { 900 } else { 2200 }, c, true);
        self.run.modules += 1;
        if small {
            h.burnt += 1;
            return;
        }
        h.barrel = h.barrel.min(0.3);
        if !h.told {
            h.told = true;
            self.banner(
                "CORTASTE UNA CABEZA",
                if h.iron {
                    "QUEMA EL MUÑÓN O SALDRÁN DOS: BARRIL O VOLKÁN"
                } else {
                    "QUEMA EL MUÑÓN O SALDRÁN DOS: BARRIL O PULSO"
                },
                Ramp::Gold,
            );
        }
    }

    fn burn_stump(&mut self, h: &mut Hydra, i: usize) {
        let n = &mut h.heads[i];
        n.state = Neck::Burnt;
        n.st = 0.0;
        let c = n.pos;
        h.burnt += 1;
        self.boom(c, 9.0, Ramp::Fire);
        self.parts.burst(c, Ramp::Fire, 36, 130.0, 0.9);
        self.float_text(c, "¡QUEMADO!", Ramp::Gold);
        self.add_score(1500, c, true);
        self.snd(Sfx::Fuse);
        if h.burnt == 1 || h.burnt == 4 {
            self.drop_cycle(c);
        }
    }

    pub fn hydra_hit(&mut self, h: &mut Hydra, p: Vec2, r: f32, dmg: f32) -> bool {
        let b = self.bounds;
        let t = h.t;
        let mut cut = None;
        let mut hit = false;
        let last = self.armored() && h.heads.len() == 1;
        for (i, n) in h.heads.iter_mut().enumerate() {
            if n.state == Neck::Burnt || (n.state == Neck::Rise && n.st < 0.7) {
                continue;
            }
            let skull = n.pos.distance(p) < 17.0 * n.size + r || n.mouth().distance(p) < 12.0 * n.size + r;
            let neck = !skull
                && n.chain(b, t)[2..]
                    .iter()
                    .any(|c| c.truncate().distance(p) < c.z + 1.0 + r);
            if !skull && !neck {
                continue;
            }
            hit = true;
            if n.state == Neck::Stump {
                self.parts.burst(p, Ramp::Magenta, 2, 60.0, 0.2);
                break;
            }
            // estirada para morder queda más blanda
            let soft = if n.state == Neck::Attack && n.kind == 2 && n.st > 1.4 {
                1.6
            } else {
                1.0
            };
            n.hp -= dmg * soft * if skull { 1.0 } else { 0.4 };
            n.hit = 0.05;
            if last && n.hp < n.max * 0.12 {
                // la última es inmortal: solo el fuego la acaba
                n.hp = n.max * 0.12;
                n.hit = 0.0;
                self.parts.burst(p, Ramp::Steel, 2, 90.0, 0.2);
                if !std::mem::replace(&mut h.warned, true) {
                    self.banner("LA ÚLTIMA ES INMORTAL", "SOLO EL FUEGO LA ACABA", Ramp::Lime);
                }
                break;
            }
            self.parts
                .burst(p, if skull { Ramp::Lime } else { Ramp::Cyan }, 2, 70.0, 0.25);
            if n.hp <= 0.0 {
                cut = Some(i);
            }
            break;
        }
        if let Some(i) = cut {
            self.cut_head(h, i);
        }
        hit
    }

    pub fn hydra_pulse(&mut self, h: &mut Hydra, c: Vec2, r0: f32, r1: f32) {
        let mut cut = Vec::new();
        for i in 0..h.heads.len() {
            let n = &mut h.heads[i];
            let l = n.pos.distance(c);
            if l < r0 || l >= r1 {
                continue;
            }
            match n.state {
                Neck::Stump if !h.iron => self.burn_stump(h, i),
                Neck::Idle | Neck::Attack => {
                    n.hp -= 9.0;
                    n.hit = 0.1;
                    if n.hp <= 0.0 {
                        cut.push(i);
                    }
                }
                _ => {}
            }
        }
        for i in cut {
            self.cut_head(h, i);
        }
    }

    pub fn hydra_blast(&mut self, h: &mut Hydra, p: Vec2, r: f32) {
        let b = self.bounds;
        for i in 0..h.heads.len() {
            let n = &mut h.heads[i];
            let near = n.pos.distance(p) < r + 34.0
                || n.chain(b, h.t)[4..].iter().any(|c| c.truncate().distance(p) < r + 12.0);
            if !near {
                continue;
            }
            match n.state {
                Neck::Stump => self.burn_stump(h, i),
                Neck::Idle | Neck::Attack => {
                    n.hp -= 9.0;
                    n.hit = 0.12;
                    if n.hp <= 0.0 {
                        self.cut_head(h, i);
                        // la misma explosión que la corta la quema
                        if h.heads[i].state == Neck::Stump {
                            self.burn_stump(h, i);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn draw_hydra(&self, h: &Hydra, mats: &Mats) {
        let b = self.bounds;
        let up = ease(0.0, 1.6, h.t) * (1.0 - ease(0.4, 2.4, h.sink)) * (1.0 - ease(0.2, 1.4, h.diving));
        for (i, (c, r, ph)) in h.humps.iter().enumerate() {
            // suben y bajan, como si nadara en su sitio
            let bob = 0.5 + 0.5 * (h.t * 0.8 + ph).sin();
            let k = up * (0.72 + 0.28 * bob);
            if k < 0.08 {
                continue;
            }
            let size = vec2(r * 2.0 + 24.0, r * 0.5 + 44.0);
            let at = *c * b + vec2(0.0, (1.0 - k) * r * 0.42);
            let mut p = Pose::new(size, vec2(size.x * 0.5, size.y - 12.0), h.t + i as f32 * 3.0);
            p.p[1].z = r * k;
            p.p[1].w = 2.0;
            mats.beasts.draw(&mats.beasts.hydra, at, &p);
        }
        self.draw_necks(h.heads.iter(), h.t, true, mats);
    }

    pub(crate) fn draw_necks<'a>(&self, heads: impl Iterator<Item = &'a Head>, t: f32, foam: bool, mats: &Mats) {
        let b = self.bounds;
        // los de abajo tapan a los de arriba
        let mut order: Vec<&Head> = heads.collect();
        order.sort_by(|a, z| a.base.y.total_cmp(&z.base.y));
        for n in order {
            if n.state == Neck::Rise && n.st <= 0.0 {
                continue;
            }
            let (lo, p) = n.pose(b, t, foam);
            let sick = mats.beasts.sick.get();
            if n.free {
                // a esta ya se le quitó
                mats.beasts.sick.set(Vec4::ZERO);
            }
            mats.beasts.draw(&mats.beasts.hydra, lo, &p);
            mats.beasts.sick.set(sick);
        }
    }
}

// ───────────────────────────── de tu lado ─────────────────────────────

/// Tres cabezas que salen del borde a pelear por ti: el poder que deja la hidra.
///
/// Viven en un espejo: se mueven como las de siempre, que miran a la izquierda, y al dibujarlas se
/// voltean hacia donde apunta tu nave.
pub struct Pack {
    heads: Vec<Head>,
    t: f32,
    /// Los chorros de este cuadro, ya en el mundo.
    rays: Vec<(Vec2, Vec2)>,
    /// Miran a la derecha (van en el espejo).
    right: bool,
    /// Pelean contra ti: avisan más y te buscan más despacio.
    foe: bool,
}

/// Una cabeza de cerca, para las cartas: llena el recuadro.
pub fn portrait(r: Rect, t: f32, mats: &Mats) {
    let k = r.h / 64.0;
    let size = 1.25 * k;
    let ang = 0.10 * (t * 0.9).sin();
    let c = r.size() * vec2(0.44, 0.50) + vec2(0.0, 2.0 * (t * 1.5).sin());
    let nape = c + rot(vec2(9.0, 1.0) * size, ang);
    let base = vec2(r.w + 26.0 * k, r.h + 18.0 * k);
    let bend = nape + rot(vec2(0.5 * (base.x - nape.x), -16.0 * k), ang);
    let mut p = Pose::new(r.size(), Vec2::ZERO, t);
    p.p[0] = vec4(ang, 0.60 + 0.35 * (t * 1.3).sin(), 1.0, 0.5 + 0.4 * (t * 1.3).sin());
    p.p[1] = vec4(0.0, 4.0, size, 0.0);
    let spine: [Vec3; SPINE] = std::array::from_fn(|i| {
        let u = (i as f32 - 1.0) / (SPINE - 3) as f32;
        let v = 1.0 - u;
        let q = base * v * v + bend * 2.0 * v * u + nape * u * u;
        let w = (18.5 - 7.0 * u.clamp(0.0, 1.0) + 1.2 * (u * PI).sin()) * (0.35 + 0.53 * size);
        vec3(q.x, q.y + 3.0 * (t * 2.0 - 5.0 * u).sin() * (u * PI).sin(), w)
    });
    p.p[2].z = spine_pts(&mut p, &spine, Vec2::ZERO);
    mats.beasts.mirror(&mats.beasts.hydra, r.point(), &p, r.x * 2.0 + r.w);
}

impl Pack {
    pub fn new(right: bool, foe: bool) -> Pack {
        let heads = (0..3)
            .map(|i| {
                let mut n = Head::new(i, [1u8, 2, 0][i], 0, 1.0);
                n.base = [vec2(1.04, 0.42), vec2(1.06, 0.76), vec2(0.99, 1.08)][i];
                n.home = [vec2(0.79, 0.15), vec2(0.90, 0.50), vec2(0.75, 0.86)][i];
                n.size = [1.0, 1.22, 1.0][i];
                n.st = -0.12 * i as f32;
                n
            })
            .collect();
        Pack {
            heads,
            t: 0.0,
            rays: Vec::new(),
            right,
            foe,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        for h in self.heads.iter_mut() {
            h.pos *= k;
            h.aim *= k;
        }
        self.rays.clear();
    }
}

impl Game {
    /// `dps`: lo que reparten entre las tres; `beat`: toca pegar (diez veces por segundo).
    pub fn update_pack(&mut self, h: &mut Pack, dt: f32, left: f32, dps: f32, beat: bool) {
        let b = self.bounds;
        let bs = self.bspeed();
        let (turn, foe) = (h.right, h.foe);
        let flip = move |p: Vec2| if turn { vec2(b.x - p.x, p.y) } else { p };
        h.t += dt;
        h.rays.clear();
        let t = h.t;
        let prey: Vec<Vec2> = if foe {
            vec![flip(self.player)]
        } else {
            self.missile_targets().into_iter().map(flip).collect()
        };
        // lo que tarda cada una en avisar
        let (steam, bite) = if foe { (0.95, 0.85) } else { (0.32, 0.20) };
        for i in 0..h.heads.len() {
            let n = &mut h.heads[i];
            n.st += dt;
            let st = n.st;
            if st <= 0.0 {
                n.pos = n.base * b;
                continue;
            }
            let mark = |x: f32| st >= x && st - dt < x;
            let near = prey
                .iter()
                .min_by(|p, q| p.distance_squared(n.pos).total_cmp(&q.distance_squared(n.pos)))
                .copied();
            let mut goal = n.home * b + vec2(7.0 * (t * 1.6 + n.phase).sin(), 9.0 * (t * 1.2 + n.phase * 1.7).cos());
            let (mut jaw, mut glow, mut quick) = (0.16, 0.0f32, 3.4);
            let mouth = n.mouth();
            if n.state == Neck::Rise {
                if mark(0.02) {
                    let q = flip(n.base * b);
                    self.snd(Sfx::Whoosh);
                    self.shake = self.shake.max(6.0);
                    self.parts.burst(q, Ramp::Lime, 40, 190.0, 0.8);
                    self.push_wave(q, 1.6, 300.0);
                }
                jaw = 1.0;
                quick = 6.0;
                if st > 0.6 {
                    n.state = Neck::Idle;
                    n.st = 0.0;
                }
            } else if left < 0.8 {
                // se van por donde vinieron
                goal = n.base * b + vec2(46.0, 0.0);
                quick = 4.4;
            } else if n.state == Neck::Idle {
                if let Some(q) = near.filter(|_| st > if foe { 0.7 } else { 0.10 }) {
                    n.state = Neck::Attack;
                    n.st = 0.0;
                    n.aim = q;
                }
            } else {
                match n.kind {
                    // vapor: un chorro que persigue
                    1 => {
                        glow = ease(0.0, steam, st);
                        jaw = 0.4 + 0.6 * glow;
                        if let Some(q) = near {
                            if foe {
                                n.aim += (q - n.aim).clamp_length_max(62.0 * dt);
                            } else {
                                n.aim += (q - n.aim) * (1.0 - (-6.0 * dt).exp());
                            }
                        }
                        if foe && st < steam {
                            let d = dir_or(n.aim - mouth, Vec2::NEG_X);
                            self.beams
                                .push(Beam::now(flip(mouth), flip(mouth + d * 900.0), 4.0, Ramp::Red, true));
                        }
                        if mark(steam) {
                            self.snd(Sfx::LanceFire);
                        }
                        if st > steam && st < 2.2 {
                            let d = dir_or(n.aim - mouth, Vec2::NEG_X);
                            let (a, z) = (flip(mouth), flip(mouth + d * 900.0));
                            h.rays.push((a, z));
                            if foe {
                                self.hazards.push(Hazard {
                                    a,
                                    b: z,
                                    r: 6.0,
                                    trap: Trap::Laser,
                                    blow: Blow::Beam,
                                    dmg: 1.0,
                                });
                            } else if beat {
                                self.scorch(dps * 0.05, &|q| seg_dist(q, a, z) < 13.0);
                                self.erase_shots(Ramp::Cyan, &|q| seg_dist(q, a, z) < 9.0);
                            }
                            self.shake = self.shake.max(2.0);
                        }
                        if st > 2.4 {
                            n.state = Neck::Idle;
                            n.st = 0.0;
                        }
                    }
                    // mordida: se estira hasta su presa y la parte
                    2 => {
                        if st < bite {
                            if let Some(q) = near.filter(|_| st < bite - 0.28 || !foe) {
                                n.aim = q;
                            }
                            goal += vec2(24.0, 0.0);
                            quick = 9.0;
                            jaw = 1.0;
                            glow = 1.0;
                            if foe {
                                self.lanes.push((n.aim.y, 34.0));
                            }
                        } else if st < bite + 0.42 {
                            goal = n.aim + vec2(30.0, 0.0);
                            quick = if foe { 11.0 } else { 15.0 };
                            jaw = if st < bite + 0.26 { 1.0 } else { 0.0 };
                            glow = 1.0;
                            if foe {
                                let q = flip(mouth);
                                self.hazards.push(Hazard {
                                    a: q,
                                    b: flip(n.pos),
                                    r: 10.0,
                                    trap: Trap::Rock,
                                    blow: Blow::Crash,
                                    dmg: 2.0,
                                });
                            }
                            if foe && mark(bite + 0.26) {
                                self.snd(Sfx::Slam);
                                self.shake = self.shake.max(6.0);
                                self.shot_ring(flip(mouth), 7, 66.0, ShotKind::Orb);
                            }
                            if !foe && mark(bite + 0.26) {
                                let m = flip(mouth);
                                self.snd(Sfx::Slam);
                                self.shake = self.shake.max(7.0);
                                self.push_wave(m, 1.8, 320.0);
                                self.parts.burst(m, Ramp::Gold, 26, 170.0, 0.5);
                                self.scorch(dps * 0.42, &|q| q.distance(m) < 40.0);
                                self.erase_shots(Ramp::Gold, &|q| q.distance(m) < 54.0);
                            }
                        } else {
                            quick = 5.0;
                            if st > bite + 0.8 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                    }
                    // ráfaga de agujas
                    _ => {
                        glow = ease(0.0, 0.2, st);
                        jaw = 0.3 + 0.7 * glow;
                        if let Some(q) = near {
                            n.aim = q;
                        }
                        let gap = if foe { 0.15 } else { 0.085 };
                        let from = if foe { 0.7 } else { 0.22 };
                        if st > from && st < 1.5 && (st / gap).floor() != ((st - dt) / gap).floor() {
                            let a = flip(mouth);
                            let d = dir_or(flip(n.aim) - a, self.ahead(Vec2::X));
                            if foe {
                                let d = rot(d, 0.30 * (st * 6.0).sin());
                                self.enemy_shot(a, d * 128.0 * bs, ShotKind::Needle);
                            } else {
                                let d = rot(d, 0.10 * (st * 11.0).sin());
                                let mut s = Bullet::new(a, d * 360.0, 1.7, dps * gap * 0.42);
                                s.tint = 6;
                                s.pierce = 1;
                                self.bullets.push(s);
                            }
                            self.snd(Sfx::Graze);
                        }
                        if st > 1.7 {
                            n.state = Neck::Idle;
                            n.st = 0.0;
                        }
                    }
                }
            }
            let look = {
                let d = n.pos
                    - if n.state == Neck::Attack {
                        n.aim
                    } else {
                        vec2(0.0, n.pos.y)
                    };
                d.y.atan2(d.x.abs().max(30.0)).clamp(-0.8, 0.8)
            };
            n.pos += (goal - n.pos) * (1.0 - (-quick * dt).exp());
            n.ang += (look - n.ang) * (1.0 - (-8.0 * dt).exp());
            n.jaw += (jaw - n.jaw) * (1.0 - (-18.0 * dt).exp());
            n.open += (1.0 - n.open) * (1.0 - (-7.0 * dt).exp());
            n.glow += (glow - n.glow) * (1.0 - (-14.0 * dt).exp());
        }
    }

    pub fn draw_pack(&self, h: &Pack, mats: &Mats) {
        let b = self.bounds;
        let turn = h.right;
        let t = h.t;
        for (a, z) in &h.rays {
            // vapor a presión: tres capas que tiemblan
            let w = 1.0 + 0.12 * (t * 60.0).sin();
            line(*a, *z, 13.0 * w, alpha(pal(7), 0.75));
            line(*a, *z, 9.0 * w, pal(8));
            line(*a, *z, 5.0, pal(10));
            line(*a, *z, 2.0, WHITE);
            let d = dir_or(*z - *a, Vec2::X);
            let side = vec2(-d.y, d.x);
            for k in 0..26 {
                let u = (k as f32 * 0.618 + t * 2.6).fract();
                let q = *a + d * (u * b.x) + side * (7.0 * (k as f32 * 2.4 + t * 13.0).sin());
                draw_rectangle(q.x.floor(), q.y.floor(), 3.0, 2.0, alpha(pal(19), 0.8 * (1.0 - u)));
            }
        }
        for n in &h.heads {
            if n.st <= 0.0 && n.state == Neck::Rise {
                continue;
            }
            let (lo, p) = n.pose(b, t, false);
            if turn {
                mats.beasts.mirror(&mats.beasts.hydra, lo, &p, b.x);
            } else {
                mats.beasts.draw(&mats.beasts.hydra, lo, &p);
            }
        }
    }
}
