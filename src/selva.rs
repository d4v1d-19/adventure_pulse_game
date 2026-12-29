//! Edén: el planeta respira, revienta en géiseres, muerde y a veces te acompaña.

use crate::dibujo::{disc, line, ring};
use crate::dinos::poly;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::mejoras::Boost;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::urbe::firework;
use crate::zonas::Ev;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

pub struct Geyser {
    pub pos: Vec2,
    pub warn: f32,
    pub life: f32,
    pub r: f32,
}

const JET: f32 = 0.95;

struct Moth {
    pos: Vec2,
    vel: Vec2,
    paint: usize,
    seed: f32,
    /// Su lugar en el dibujo que forman.
    spot: Vec2,
}

struct Plant {
    base: Vec2,
    top: bool,
    head: Vec2,
    rest: Vec2,
    open: f32,
    /// 0 espera, 1 avisa, 2 muerde, 3 mastica.
    act: u8,
    t: f32,
    goal: Vec2,
    hp: f32,
    hit: f32,
    seed: f32,
}

#[derive(Default)]
pub struct Selva {
    pub geysers: Vec<Geyser>,
    moths: Vec<Moth>,
    /// Segundos desde que llegaron las mariposas.
    moth_t: f32,
    plants: Vec<Plant>,
    /// Respiración: -1 sopla, 1 jala.
    pub breath: f32,
    breathing: bool,
    turn: u32,
    /// Después de vencer a Gea se queda dormida en el cielo hasta que te vas.
    pub asleep: Option<crate::alterno::AltLook>,
}

impl Selva {
    pub fn rescale(&mut self, k: Vec2) {
        for g in self.geysers.iter_mut() {
            g.pos *= k;
        }
        for m in self.moths.iter_mut() {
            m.pos *= k;
        }
        for p in self.plants.iter_mut() {
            p.base *= k;
            p.head *= k;
            p.rest *= k;
            p.goal *= k;
        }
    }

    pub fn breathing(&self) -> bool {
        self.breathing
    }
}

impl Game {
    pub fn start_eden(&mut self, kind: Ev) {
        let b = self.bounds;
        self.land.eden.turn = gen_range(0, 4);
        match kind {
            Ev::Butterflies => {
                let shape = [1u8, 2, 7][gen_range(0, 3)];
                let spots = firework(shape, 0.0);
                let e = &mut self.land.eden;
                e.moth_t = 0.0;
                e.moths.clear();
                for k in 0..46 {
                    let a = gen_range(0.0, TAU);
                    let s = spots[k % spots.len()] * if k < spots.len() { 1.0 } else { 0.55 };
                    e.moths.push(Moth {
                        pos: b * 0.5 + Vec2::from_angle(a) * b.x * gen_range(0.56, 0.75),
                        vel: Vec2::ZERO,
                        paint: k % 5,
                        seed: gen_range(0.0, 60.0),
                        spot: s * b.y * 0.27,
                    });
                }
                self.snd(Sfx::Star);
            }
            Ev::Breath => self.land.eden.breathing = true,
            _ => {}
        }
    }

    pub fn tick_eden(&mut self, kind: Ev, t: f32, ready: bool, dt: f32) -> Option<f32> {
        let b = self.bounds;
        let p = self.player;
        match kind {
            Ev::Breath => {
                let was = self.land.eden.breath;
                // sopla (hacia la izquierda), pausa, jala (hacia la derecha), pausa
                let k = (t * TAU / 5.4).sin();
                let k = k.signum() * k.abs().powf(0.6) * (t / 1.0).min(1.0) * ((14.0 - t) / 0.8).clamp(0.0, 1.0);
                self.land.eden.breath = -k;
                self.wind = vec2(-k * 122.0, (t * 1.3).sin() * 12.0);
                if (was <= 0.0) != (-k <= 0.0) {
                    self.snd(Sfx::Whoosh);
                    self.shake = self.shake.max(2.0);
                }
                for _ in 0..(dt * 80.0 * k.abs()).ceil() as usize {
                    let q = vec2(gen_range(0.0, b.x), gen_range(0.0, b.y));
                    self.parts
                        .spark(q, self.wind * 1.3, 0.6, 0.0, Ramp::Lime, 1, gen_range(0, 4) == 0);
                }
                if ready && t > 0.6 && t < 12.0 {
                    let bs = self.bspeed();
                    if k > 0.25 {
                        // al soplar, trae polen
                        let gap = b.y * (0.5 + 0.34 * (t * 1.1).sin());
                        for i in 0..11 {
                            let y = b.y * (i as f32 + 0.5) / 11.0;
                            if (y - gap).abs() > 25.0 {
                                self.enemy_shot(
                                    vec2(b.x + 8.0 + 10.0 * (i % 3) as f32, y),
                                    vec2(-34.0 * bs, gen_range(-5.0, 5.0)),
                                    ShotKind::Orb,
                                );
                            }
                        }
                        return Some(1.15);
                    } else if k < -0.25 {
                        // y al jalar, regresa lo que ya había pasado
                        for i in 0..5 {
                            let y = b.y * (i as f32 + 0.5) / 5.0 + gen_range(-14.0, 14.0);
                            self.enemy_shot(vec2(-6.0, y), vec2(22.0 * bs, 0.0), ShotKind::Orb);
                        }
                        return Some(1.25);
                    }
                }
                None
            }
            Ev::Geysers if ready && t < 11.0 => {
                let e = &mut self.land.eden;
                e.turn += 1;
                let mut add = |q: Vec2, wait: f32, r: f32| {
                    e.geysers.push(Geyser {
                        pos: q.clamp(vec2(6.0, 14.0), b + vec2(60.0, -8.0)),
                        warn: wait,
                        life: JET,
                        r,
                    });
                };
                match e.turn % 4 {
                    // te persiguen
                    0 => {
                        for k in 0..6 {
                            add(
                                p + vec2(26.0 * k as f32 - 10.0, 18.0 * (k as f32 * 1.7).sin()),
                                0.95 + 0.24 * k as f32,
                                17.0,
                            );
                        }
                    }
                    // una flor que se abre
                    1 => {
                        let c = vec2(b.x * 0.52, b.y * 0.5);
                        add(c, 0.95, 24.0);
                        for k in 0..6 {
                            add(c + Vec2::from_angle(k as f32 * TAU / 6.0) * 58.0, 1.35, 18.0);
                        }
                        for k in 0..9 {
                            add(c + Vec2::from_angle(0.3 + k as f32 * TAU / 9.0) * 108.0, 1.75, 16.0);
                        }
                    }
                    // columnas con un paso
                    2 => {
                        let gap = gen_range(0, 4);
                        for i in 0..3 {
                            for j in 0..5 {
                                if j != gap && j != gap + 1 {
                                    add(
                                        vec2(p.x + 20.0 + 74.0 * i as f32, b.y * (0.1 + 0.2 * j as f32)),
                                        1.05 + 0.34 * i as f32,
                                        18.0,
                                    );
                                }
                            }
                        }
                    }
                    // uno enorme
                    _ => {
                        add(p + vec2(8.0, 0.0), 1.25, 44.0);
                        for k in 0..4 {
                            add(p + Vec2::from_angle(0.8 + k as f32 * PI * 0.5) * 92.0, 1.7, 17.0);
                        }
                    }
                }
                Some(2.45)
            }
            Ev::Flytraps if ready && t < 11.0 && self.land.eden.plants.len() < 7 => {
                let e = &mut self.land.eden;
                e.turn += 1;
                let top = e.turn % 2 == 0;
                let base = vec2(b.x + 20.0, if top { -6.0 } else { b.y + 6.0 });
                let up = if top { 1.0 } else { -1.0 };
                let head = base + vec2(-12.0, up * gen_range(46.0, 92.0));
                e.plants.push(Plant {
                    base,
                    top,
                    head,
                    rest: head - base,
                    open: 0.7,
                    act: 0,
                    t: gen_range(0.0, 1.0),
                    goal: head,
                    hp: 9.0 * self.run.toughness(),
                    hit: 0.0,
                    seed: gen_range(0.0, 9.0),
                });
                Some(1.55)
            }
            _ => None,
        }
    }

    pub fn update_eden(&mut self, dt: f32) {
        let b = self.bounds;
        let scroll = self.scroll_speed;
        let player = self.player;
        if self.land.eden.breathing && !self.events.iter().any(|e| e.kind == Ev::Breath) {
            self.land.eden.breathing = false;
            self.land.eden.breath = 0.0;
        }
        let mut e = std::mem::take(&mut self.land.eden);

        // ── géiseres ──
        for g in e.geysers.iter_mut() {
            g.pos.x -= scroll * dt;
            if g.warn > 0.0 {
                g.warn -= dt;
                if gen_range(0.0, 1.0) < dt * 18.0 {
                    let q = g.pos + rand_dir() * gen_range(0.0, g.r);
                    self.parts.spark(q, vec2(0.0, -14.0), 0.4, 0.5, Ramp::Cyan, 1, true);
                }
                if g.warn <= 0.0 {
                    self.shake = self.shake.max(if g.r > 30.0 { 6.0 } else { 2.0 });
                    self.snd(if g.r > 30.0 { Sfx::Boom3 } else { Sfx::Boom1 });
                    self.parts.burst(g.pos, Ramp::Cyan, 20, 60.0 + 3.0 * g.r, 0.7);
                }
            } else {
                g.life -= dt;
                let q = g.pos;
                if g.life > 0.12 {
                    self.hazards.push(Hazard {
                        a: q,
                        b: q,
                        r: g.r * 0.86,
                        trap: Trap::Geyser,
                        blow: Blow::Fire,
                        dmg: 7.0,
                    });
                }
                for _ in 0..(dt * 60.0).ceil() as usize {
                    self.parts.spark(
                        q + rand_dir() * gen_range(0.0, g.r * 0.6),
                        rand_dir() * gen_range(20.0, 80.0),
                        0.5,
                        1.8,
                        if gen_range(0, 3) == 0 { Ramp::Steel } else { Ramp::Cyan },
                        1,
                        false,
                    );
                }
            }
        }
        e.geysers.retain(|g| g.life > 0.0 && g.pos.x > -60.0);

        // ── mariposas ──
        if !e.moths.is_empty() {
            e.moth_t += dt;
            let t = e.moth_t;
            let c = b * vec2(0.52, 0.48);
            for (i, m) in e.moths.iter_mut().enumerate() {
                let w = m.seed + t * 2.3;
                let goal = if t < 3.6 {
                    // llegan y dibujan algo
                    c + m.spot + vec2(w.sin(), (w * 1.3).cos()) * 2.5
                } else if t < 14.5 {
                    // te rodean
                    let r = 15.0 + 13.0 * (0.5 + 0.5 * (m.seed * 3.0 + t).sin());
                    let a = t * (1.5 + 0.04 * (i % 9) as f32) + m.seed * 5.0;
                    player + vec2(a.cos() * r, a.sin() * r * 0.92)
                } else {
                    m.pos + vec2(60.0, -70.0 + 60.0 * (w * 0.7).sin())
                };
                let pull = if t < 3.6 { 7.0 } else { 11.0 };
                let v = (goal - m.pos) * pull * 0.6;
                m.vel += (v.clamp_length_max(260.0) - m.vel) * (1.0 - (-pull * dt).exp());
                m.pos += (m.vel + vec2((w * 5.0).sin(), (w * 6.1).cos()) * 12.0) * dt;
            }
            if t > 3.6 && t < 14.5 {
                // cada una para una bala
                let moths = &mut e.moths;
                let mut saved = Vec::new();
                self.ebullets.retain(|x| {
                    if x.pos.distance_squared(player) > 34.0 * 34.0 {
                        return true;
                    }
                    match moths.iter().position(|m| m.pos.distance_squared(x.pos) < 49.0) {
                        Some(i) => {
                            moths.swap_remove(i);
                            saved.push(x.pos);
                            false
                        }
                        None => true,
                    }
                });
                for q in saved {
                    self.parts.burst(q, Ramp::Magenta, 7, 60.0, 0.5);
                    self.spawn_gems(q, 1);
                }
            }
            if t > 3.6 && t - dt <= 3.6 {
                self.float_text(player - vec2(0.0, 20.0), "TE ELIGIERON", Ramp::Magenta);
                self.snd(Sfx::Power);
            }
            if t > 17.0 {
                e.moths.clear();
            }
        }

        // ── plantas carnívoras ──
        let mut snaps = Vec::new();
        for k in e.plants.iter_mut() {
            k.t += dt;
            k.hit -= dt;
            k.base.x -= scroll * dt;
            let home = k.base + k.rest;
            let sway = vec2((k.t * 1.4 + k.seed).sin() * 7.0, (k.t * 1.1 + k.seed).cos() * 4.0);
            // lo que tenga más cerca, seas tú o ellos
            let near = |q: Vec2| {
                let mut best = (player, player.distance(q));
                for f in self.foes.iter().filter(|f| f.ship.boss.is_none() && !f.ship.dead) {
                    let d = f.ship.pos.distance(q);
                    if d < best.1 {
                        best = (f.ship.pos, d);
                    }
                }
                best
            };
            match k.act {
                0 => {
                    k.head += (home + sway - k.head) * (1.0 - (-5.0 * dt).exp());
                    k.open += (0.62 + 0.12 * (k.t * 2.0).sin() - k.open) * (1.0 - (-6.0 * dt).exp());
                    let (q, d) = near(k.head);
                    if d < 72.0 && k.t > 0.6 && k.head.x < b.x - 6.0 {
                        k.act = 1;
                        k.t = 0.0;
                        k.goal = q;
                        self.snd(Sfx::LanceWarn);
                    }
                }
                1 => {
                    // se echa para atrás con la boca abierta
                    let back = dir_or(home - k.goal, vec2(0.0, if k.top { -1.0 } else { 1.0 })) * 13.0;
                    k.head += (home + back - k.head) * (1.0 - (-9.0 * dt).exp());
                    k.open += (1.25 - k.open) * (1.0 - (-12.0 * dt).exp());
                    if k.t > 0.52 {
                        k.act = 2;
                        k.t = 0.0;
                        let d = k.goal - home;
                        k.goal = home + d.clamp_length_max(84.0);
                    }
                }
                2 => {
                    k.head += (k.goal - k.head) * (1.0 - (-24.0 * dt).exp());
                    if k.t > 0.13 {
                        if k.open > 0.1 {
                            snaps.push(k.head);
                        }
                        k.open = 0.0;
                        self.hazards.push(Hazard {
                            a: k.head,
                            b: k.head,
                            r: 11.0,
                            trap: Trap::Bite,
                            blow: Blow::Crash,
                            dmg: 15.0,
                        });
                    }
                    if k.t > 0.24 {
                        k.act = 3;
                        k.t = 0.0;
                    }
                }
                _ => {
                    k.head += (home + sway - k.head) * (1.0 - (-3.0 * dt).exp());
                    k.open = 0.10 + 0.08 * (k.t * 16.0).sin();
                    if k.t > 1.35 {
                        k.act = 0;
                        k.t = 0.0;
                    }
                }
            }
        }
        for q in snaps {
            self.snd(Sfx::Dock);
            self.shake = self.shake.max(2.0);
            self.parts.burst(q, Ramp::Lime, 10, 80.0, 0.3);
        }
        let mut fell = Vec::new();
        e.plants.retain(|k| {
            if k.hp <= 0.0 {
                fell.push(k.head);
            }
            k.hp > 0.0 && k.base.x > -60.0
        });
        self.land.eden = e;
        for q in fell {
            self.boom(q, 7.0, Ramp::Lime);
            self.spawn_gems(q, 8);
            self.add_score(350, q, true);
            if gen_range(0, 5) == 0 {
                self.drop_pickup(q, Boost::random());
            }
        }
    }

    pub fn eden_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        for k in self.land.eden.plants.iter_mut() {
            if k.head.distance(p) < 10.0 + r {
                k.hp -= dmg;
                k.hit = 0.06;
                return true;
            }
        }
        false
    }

    pub fn eden_targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.land.eden.plants.iter().map(|k| k.head));
    }

    pub fn eden_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        for k in self.land.eden.plants.iter_mut() {
            if (r0..r1).contains(&k.head.distance(c)) {
                k.hp -= 12.0;
                k.hit = 0.1;
            }
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_eden_ground(&self) {
        let t = self.time;
        for g in &self.land.eden.geysers {
            let p = g.pos;
            if g.warn > 0.0 {
                let k = 1.0 - (g.warn / 1.2).clamp(0.0, 1.0);
                disc(p, g.r * (0.35 + 0.65 * k), Color::new(0.05, 0.35, 0.40, 0.55));
                if (t * 11.0).fract() < 0.7 {
                    ring(p, g.r, alpha(pal(18), 0.9));
                }
                ring(p, g.r * k, alpha(pal(19), 0.8));
                for i in 0..5 {
                    let a = i as f32 * 1.26 + t * 2.0;
                    let q = p + Vec2::from_angle(a) * g.r * 0.5 * k;
                    disc(
                        q,
                        1.0 + 1.5 * (t * 9.0 + i as f32 * 2.0).sin().abs(),
                        alpha(pal(19), 0.8),
                    );
                }
            }
        }
    }

    pub fn draw_eden(&self) {
        let t = self.time;
        let e = &self.land.eden;
        for g in e.geysers.iter().filter(|g| g.warn <= 0.0) {
            // el chorro visto desde arriba: viene hacia ti
            let u = 1.0 - g.life / JET;
            let grow = (u * 7.0).min(1.0) * (g.life / 0.18).min(1.0);
            let p = g.pos;
            disc(p + vec2(3.0, 5.0), g.r * grow, Color::new(0.0, 0.05, 0.08, 0.35));
            disc(p, g.r * grow, pal(16));
            disc(p, g.r * 0.84 * grow, pal(17));
            disc(p, g.r * 0.62 * grow, pal(18));
            disc(p, g.r * 0.38 * grow, pal(19));
            let n = (g.r * 0.9) as usize;
            for i in 0..n {
                let a = i as f32 * TAU / n as f32 + (i % 3) as f32 * 0.1;
                let s = ((t * 3.4 + i as f32 * 0.37).fract() * 0.75 + 0.3) * g.r * grow;
                let d = Vec2::from_angle(a);
                line(
                    p + d * s,
                    p + d * (s + 4.0),
                    1.0,
                    if i % 2 == 0 { WHITE } else { pal(19) },
                );
            }
        }
        for k in &e.plants {
            draw_plant(k, t);
        }
        for m in &e.moths {
            draw_moth(m, t);
        }
    }

    pub fn eden_lights(&self, v: &mut Vec<Light>) {
        for g in self.land.eden.geysers.iter().filter(|g| g.warn <= 0.0).take(5) {
            v.push(Light {
                pos: g.pos,
                z: 20.0,
                radius: 40.0 + g.r * 2.4,
                color: vec3(0.4, 0.95, 1.0),
                intensity: 1.3,
            });
        }
        if self.land.eden.moths.len() > 8 {
            let c = self.land.eden.moths.iter().map(|m| m.pos).sum::<Vec2>() / self.land.eden.moths.len() as f32;
            v.push(Light {
                pos: c,
                z: 24.0,
                radius: 120.0,
                color: vec3(1.0, 0.6, 0.95),
                intensity: 0.9,
            });
        }
    }
}

const WINGS: [(usize, usize); 5] = [(28, 29), (18, 19), (9, 11), (12, 11), (26, 29)];

fn draw_moth(m: &Moth, t: f32) {
    let p = m.pos.floor();
    let (a, b) = WINGS[m.paint];
    // las alas se cierran y se abren
    let f = (t * 13.0 + m.seed).sin();
    let w = 1.0 + 3.0 * f.abs();
    draw_rectangle(p.x - w, p.y - 2.0, w, 2.0, pal(a));
    draw_rectangle(p.x + 1.0, p.y - 2.0, w, 2.0, pal(a));
    draw_rectangle(p.x - w * 0.7, p.y, w * 0.7, 2.0, pal(b));
    draw_rectangle(p.x + 1.0, p.y, w * 0.7, 2.0, pal(b));
    draw_rectangle(p.x, p.y - 2.0, 1.0, 4.0, pal(25));
}

fn draw_plant(k: &Plant, t: f32) {
    let lit = k.hit > 0.0;
    let o = Some(pal(25));
    let green = |c: Color| if lit { WHITE } else { c };
    let up = if k.top { 1.0 } else { -1.0 };
    // tallo: una curva de la raíz a la cabeza
    let mid = (k.base + k.head) * 0.5 + vec2(16.0, up * 6.0);
    let at = |u: f32| k.base * (1.0 - u) * (1.0 - u) + mid * 2.0 * u * (1.0 - u) + k.head * u * u;
    let n = 12;
    for (w, c) in [(7.0f32, pal(25)), (5.0, pal(14)), (2.0, pal(13))] {
        for i in 0..n {
            line(at(i as f32 / n as f32), at((i + 1) as f32 / n as f32), w, green(c));
        }
    }
    for i in [3usize, 6, 9] {
        let u = i as f32 / n as f32;
        let q = at(u);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        poly(
            &[
                q,
                q + vec2(9.0 * s, -4.0),
                q + vec2(15.0 * s, 1.0),
                q + vec2(8.0 * s, 4.0),
            ],
            green(pal(13)),
            o,
        );
    }
    // mira hacia donde va a morder
    let look = if k.act == 0 || k.act == 3 {
        vec2(-0.8, up * 0.6)
    } else {
        dir_or(k.goal - (k.base + k.rest), vec2(-1.0, 0.0))
    };
    let a = look.to_angle();
    let p = k.head + if k.act == 1 { rand_dir() * 1.0 } else { Vec2::ZERO };
    let gape = k.open * 0.62;
    for s in [-1.0f32, 1.0] {
        let j = |x: f32, y: f32| p + rot(rot(vec2(x, y * s), gape * s), a);
        // dientes
        for i in 0..5 {
            let x = 1.0 + 3.4 * i as f32;
            poly(&[j(x, 1.0), j(x + 1.0, -5.0), j(x + 2.4, 1.0)], pal(2), None);
        }
        poly(
            &[j(-5.0, 0.0), j(-3.0, 8.0), j(6.0, 11.0), j(15.0, 7.0), j(19.0, 0.5)],
            green(pal(13)),
            o,
        );
        poly(
            &[j(-3.0, 0.5), j(1.0, 5.0), j(8.0, 6.5), j(14.0, 3.5), j(17.0, 0.5)],
            green(pal(28)),
            None,
        );
        poly(
            &[j(0.0, 0.5), j(5.0, 3.5), j(11.0, 2.5), j(13.0, 0.5)],
            green(pal(27)),
            None,
        );
        for i in 0..3 {
            let q = j(2.0 + 5.0 * i as f32, 9.0).floor();
            draw_rectangle(q.x, q.y, 1.0, 1.0, pal(11));
        }
    }
    if k.act == 1 && (t * 16.0).fract() < 0.6 {
        // por dónde va a pasar la mordida
        crate::dibujo::dashed(p, k.goal, 3.0, t * 60.0, pal(26));
        ring(k.goal, 11.0, pal(26));
    }
}
