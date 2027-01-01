//! El dragón de faroles de Neópolis.
//!
//! Baja al festival con los faroles apagados. Cada farol que rompes se enciende; cuando arden
//! todos, el dragón entero revienta en fuegos artificiales y vuelve a armarse, más corto y más
//! enojado. Tres veces.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{wince, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// Cada cuántos píxeles se guarda por dónde pasó la cabeza.
const STEP: f32 = 3.0;
/// De la cabeza al primer farol, y de un farol al otro.
const NECK: f32 = 30.0;
const GAP: f32 = 24.0;
/// Faroles en cada vuelta.
const LAMPS: [usize; 3] = [12, 10, 8];

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Enter,
    Fly,
    /// Todo encendido: sube y revienta.
    Burn,
    Reform,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Weave,
    /// Deja un reguero de petardos.
    Trail,
    /// Llama a los cohetes del festival.
    Rockets,
    /// Se enrosca alrededor de ti.
    Coil,
    /// Sopla chispas.
    Breath,
    /// Cruza la pantalla de lado a lado.
    Dash,
}

struct Lamp {
    hp: f32,
    hit: f32,
    lit: f32,
}

struct Cracker {
    pos: Vec2,
    fuse: f32,
}

pub struct Dragon {
    /// Por dónde ha pasado la cabeza, lo más nuevo primero.
    path: VecDeque<Vec2>,
    pos: Vec2,
    ang: f32,
    speed: f32,
    lamps: Vec<Lamp>,
    lamp: f32,
    k: f32,
    round: usize,
    state: State,
    st: f32,
    act: Act,
    at: f32,
    turn: u32,
    mouth: f32,
    rage: f32,
    hit: f32,
    aim: Vec2,
    crackers: Vec<Cracker>,
    drop: f32,
    /// Cuántos faroles ya reventaron en la quema.
    popped: usize,
    gone: bool,
    t: f32,
}

fn lamp_hp(round: usize, k: f32) -> f32 {
    [3.7, 4.5, 5.6][round.min(2)] * k
}

fn radius(i: usize, n: usize) -> f32 {
    14.0 - 4.5 * i as f32 / n.max(1) as f32
}

impl Dragon {
    pub fn new(b: Vec2, k: f32) -> Dragon {
        let pos = vec2(b.x + 40.0, b.y * 0.24);
        let path = (0..200).map(|i| pos + vec2(STEP * i as f32, 0.0)).collect();
        let mut d = Dragon {
            path,
            pos,
            ang: PI,
            speed: 150.0,
            lamps: Vec::new(),
            lamp: 1.0,
            k,
            round: 0,
            state: State::Enter,
            st: 0.0,
            act: Act::Weave,
            at: 0.0,
            turn: gen_range(0, 5) as u32,
            mouth: 0.0,
            rage: 0.0,
            hit: 0.0,
            aim: b * 0.5,
            crackers: Vec::new(),
            drop: 0.0,
            popped: 0,
            gone: false,
            t: 0.0,
        };
        d.relight();
        d
    }

    /// El que te debe una: sale por el borde de atrás con todos los faroles encendidos.
    pub fn ally(b: Vec2, right: bool) -> Dragon {
        let mut d = Dragon::new(b, 1.0);
        let back = if right { -1.0 } else { 1.0 };
        d.pos = vec2(if right { -40.0 } else { b.x + 40.0 }, b.y * 0.5);
        d.path = (0..220).map(|i| d.pos + vec2(back * STEP * i as f32, 0.0)).collect();
        d.ang = if right { 0.0 } else { PI };
        d.speed = 380.0;
        d.state = State::Fly;
        d.rage = 1.0;
        d.mouth = 1.0;
        for l in d.lamps.iter_mut() {
            l.hp = 0.0;
            l.lit = 1.0;
        }
        d
    }

    pub fn head(&self) -> Vec2 {
        self.pos
    }

    /// Libre: se le prenden todos los faroles.
    pub fn wake(&mut self) {
        for l in self.lamps.iter_mut() {
            l.hp = 0.0;
            l.lit = 1.0;
        }
    }

    /// La cabeza y cada farol.
    pub fn spots(&self) -> Vec<Vec2> {
        let mut v = vec![self.pos + Vec2::from_angle(self.ang) * 10.0];
        v.extend((0..self.lamps.len()).map(|i| self.lantern(i).0));
        v
    }

    fn relight(&mut self) {
        self.lamp = lamp_hp(self.round, self.k);
        self.lamps = (0..LAMPS[self.round.min(2)])
            .map(|_| Lamp {
                hp: self.lamp,
                hit: 0.0,
                lit: 0.0,
            })
            .collect();
    }

    pub fn rescale(&mut self, k: Vec2) {
        for p in self.path.iter_mut() {
            *p *= k;
        }
        for c in self.crackers.iter_mut() {
            c.pos *= k;
        }
        self.pos *= k;
        self.aim *= k;
    }

    /// Para pruebas: enciende todos los faroles.
    pub fn debug_end(&mut self) {
        for l in self.lamps.iter_mut() {
            l.hp = 0.0;
        }
    }

    /// Todavía rodea la ciudad a oscuras.
    pub fn debut(&self) -> bool {
        self.state == State::Enter
    }

    pub fn dead(&self) -> bool {
        self.gone
    }

    /// Un punto del cuerpo a `s` píxeles de la cabeza, y hacia dónde va ahí.
    fn body(&self, s: f32) -> (Vec2, f32) {
        let at = |s: f32| {
            let u = (s / STEP).clamp(0.0, self.path.len() as f32 - 1.001);
            let i = u as usize;
            self.path[i].lerp(self.path[i + 1], u - i as f32)
        };
        let p = at(s);
        let d = at((s - 7.0).max(0.0)) - at(s + 7.0);
        (p, dir_or(d, Vec2::NEG_X).to_angle())
    }

    fn lantern(&self, i: usize) -> (Vec2, f32) {
        self.body(NECK + GAP * i as f32)
    }

    pub fn bar(&self) -> (f32, String) {
        let left: f32 = self.lamps.iter().map(|l| l.hp.max(0.0)).sum();
        let mut later = 0.0;
        let mut all = 0.0;
        for (r, n) in LAMPS.iter().enumerate() {
            let v = *n as f32 * lamp_hp(r, self.k);
            all += v;
            if r > self.round {
                later += v;
            }
        }
        let left = if self.state == State::Burn { 0.0 } else { left };
        let dark = self.lamps.iter().filter(|l| l.hp > 0.0).count();
        let sub = match self.state {
            State::Fly if dark == 1 => "FALTA 1 FAROL POR ENCENDER".to_string(),
            State::Fly => format!("FALTAN {dark} FAROLES POR ENCENDER"),
            _ => String::new(),
        };
        ((left + later) / all, sub)
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        if self.state == State::Fly {
            v.extend(
                (0..self.lamps.len())
                    .filter(|&i| self.lamps[i].hp > 0.0)
                    .map(|i| self.lantern(i).0),
            );
        }
    }

    pub fn touch(&self, p: Vec2) -> Option<Blow> {
        // mientras llega, solo pasa por tu lado
        if self.state == State::Enter || self.state == State::Burn && self.st > 1.0 {
            return None;
        }
        let head = self.pos + Vec2::from_angle(self.ang) * 10.0;
        let n = self.lamps.len();
        (head.distance(p) < 15.0 + hitbox()
            || (0..n).any(|i| self.lantern(i).0.distance(p) < radius(i, n) * 0.84 + hitbox()))
        .then_some(Blow::Crash)
    }

    /// Distancia de `p` a donde estará el dragón dentro de `t` segundos si sigue como va: el
    /// cuerpo pasa por donde pasó la cabeza. Solo lo usa el piloto de pruebas.
    pub fn gap(&self, p: Vec2, t: f32) -> f32 {
        if self.state == State::Burn && self.st > 1.0 {
            return f32::MAX;
        }
        let ahead = self.speed * t;
        let nose = |s: f32| self.pos + Vec2::from_angle(self.ang) * (10.0 + s);
        let n = self.lamps.len();
        let body = (0..n).map(|i| {
            let s = NECK + GAP * i as f32 - ahead;
            let q = if s < 0.0 { nose(-s - 10.0) } else { self.body(s).0 };
            q.distance(p) - radius(i, n) * 0.84
        });
        body.fold(seg_dist(p, nose(0.0), nose(ahead)) - 15.0, f32::min)
    }

    pub fn lights(&self, v: &mut Vec<Light>) {
        let warm = vec3(1.0, 0.56, 0.20);
        for i in 0..self.lamps.len() {
            if self.lamps[i].hp <= 0.0 && i % 2 == 0 {
                v.push(Light {
                    pos: self.lantern(i).0,
                    z: 16.0,
                    radius: 78.0,
                    color: warm,
                    intensity: 0.7,
                });
            }
        }
        v.push(Light {
            pos: self.pos,
            z: 18.0,
            radius: 80.0 + 70.0 * self.mouth,
            color: warm,
            intensity: 0.5 + 1.1 * self.mouth,
        });
    }
}

/// La cabeza y sus primeros faroles, para las cartas: llena el recuadro.
pub fn portrait(r: Rect, t: f32, mats: &Mats) {
    let k = |s: f32| r.size() * vec2(0.64, 0.50) + vec2(-s, (9.0 * (s / 34.0 - t * 2.4).sin()) * (s / 40.0).min(1.0));
    for i in (0..5).rev() {
        let at = k(NECK + GAP * i as f32);
        if at.x < -16.0 {
            continue;
        }
        let d = k(NECK + GAP * i as f32 - 4.0) - k(NECK + GAP * i as f32 + 4.0);
        let mut q = Pose::new(r.size(), at, t);
        q.p[0] = vec4(d.to_angle(), 0.0, 1.0, 1.0);
        q.p[1] = vec4(0.0, 0.0, radius(i, 10), 1.0);
        q.p[2] = vec4(i as f32, 0.0, (i == 2) as u8 as f32, 0.0);
        mats.beasts.draw(&mats.beasts.dragon, r.point() + at, &q);
    }
    let at = k(0.0);
    let mut q = Pose::new(r.size(), at, t);
    q.p[0] = vec4(0.10 * (t * 2.4).cos(), 0.6 + 0.4 * (t * 3.0).sin(), 0.0, 1.0);
    q.p[1] = vec4(0.0, 1.0, 14.0, 1.0);
    mats.beasts.draw(&mats.beasts.dragon, r.point() + at, &q);
}

impl Game {
    pub fn update_dragon(&mut self, d: &mut Dragon, dt: f32) {
        let b = self.bounds;
        d.t += dt;
        d.st += dt;
        d.hit -= dt;
        for l in d.lamps.iter_mut() {
            l.hit -= dt;
            let goal = if l.hp <= 0.0 { 1.0 } else { 0.0 };
            l.lit += (goal - l.lit) * (1.0 - (-9.0 * dt).exp());
        }
        let mut mouth = 0.12 + 0.10 * (d.t * 2.0).sin();
        match d.state {
            State::Enter => {
                // rodea la ciudad a oscuras con los faroles detrás, y ruge de frente
                let way = [
                    (0.00, vec2(0.62, 0.12), 380.0),
                    (0.50, vec2(0.12, 0.56), 430.0),
                    (1.10, vec2(0.34, 0.92), 400.0),
                    (1.55, vec2(0.80, 0.62), 360.0),
                    (2.00, vec2(0.46, 0.40), 190.0),
                ];
                let (_, goal, speed) = way.iter().rev().find(|w| d.st >= w.0).copied().unwrap_or(way[0]);
                mouth = if d.st > 2.0 { 1.0 } else { 0.35 };
                self.steer(d, goal * b, speed, 7.0, dt);
                if d.st > 3.1 {
                    d.state = State::Fly;
                    d.st = 0.0;
                    d.act = Act::Weave;
                    d.at = 0.0;
                }
            }
            State::Fly => mouth = self.fly_dragon(d, dt).max(mouth),
            State::Burn => {
                // sube en espiral mientras se consume
                let c = vec2(b.x * 0.62, b.y * 0.46);
                let a = d.st * 2.6 + 0.6;
                let goal = c + Vec2::from_angle(a) * vec2(b.x * 0.17, b.y * 0.28);
                self.steer(d, goal, 210.0, 5.0, dt);
                mouth = 1.0;
                d.rage = 1.0;
                let n = d.lamps.len();
                let from = 1.1;
                let gap = 0.13;
                let due = (((d.st - from) / gap).floor().max(0.0) as usize).min(n);
                while d.popped < due {
                    // de la cola a la cabeza
                    let i = n - 1 - d.popped;
                    let p = d.lantern(i).0;
                    self.show(
                        p,
                        (i + d.round * 3) as u8,
                        [Ramp::Gold, Ramp::Red, Ramp::Cyan, Ramp::Magenta][i % 4],
                    );
                    d.popped += 1;
                }
                if d.popped >= n && d.st > from + gap * n as f32 + 0.35 {
                    let p = d.pos;
                    self.show(p, 0, Ramp::Gold);
                    self.show(p, 2, Ramp::Red);
                    self.shake = 14.0;
                    self.slowmo = self.slowmo.max(0.4);
                    self.push_wave(p, 3.0, 400.0);
                    self.spawn_gems(p, 22);
                    d.round += 1;
                    d.popped = 0;
                    d.st = 0.0;
                    if d.round >= 3 {
                        d.gone = true;
                        d.lamps.clear();
                    } else {
                        d.state = State::Reform;
                        d.relight();
                        self.drop_cycle(p);
                        self.banner(
                            if d.round == 1 {
                                "SE VUELVE A ARMAR"
                            } else {
                                "LA ÚLTIMA MECHA"
                            },
                            if d.round == 1 {
                                "MÁS CORTO Y MÁS RÁPIDO"
                            } else {
                                "ENCIÉNDELO UNA VEZ MÁS"
                            },
                            Ramp::Gold,
                        );
                    }
                }
            }
            State::Reform => {
                mouth = 0.8;
                let goal = vec2(b.x * 0.74, b.y * 0.32);
                self.steer(d, goal, 160.0, 3.4, dt);
                if d.st > 1.7 {
                    d.state = State::Fly;
                    d.st = 0.0;
                    d.act = Act::Weave;
                    d.at = 0.0;
                }
            }
        }
        d.mouth += (mouth - d.mouth) * (1.0 - (-10.0 * dt).exp());
        let calm = 0.18 + 0.25 * d.round as f32;
        d.rage += (calm - d.rage) * (1.0 - (-1.5 * dt).exp());

        // ── petardos ──
        let mut pops = Vec::new();
        for c in d.crackers.iter_mut() {
            c.fuse -= dt;
            if gen_range(0.0, 1.0) < dt * 26.0 {
                self.parts.spark(
                    c.pos + vec2(3.0, -5.0),
                    rand_dir() * 26.0,
                    0.25,
                    1.0,
                    Ramp::Gold,
                    1,
                    true,
                );
            }
            if c.fuse <= 0.0 {
                pops.push(c.pos);
            }
        }
        d.crackers.retain(|c| c.fuse > 0.0);
        for p in pops {
            self.boom(p, 5.0, Ramp::Red);
            self.parts.burst(p, Ramp::Gold, 14, 110.0, 0.4);
            self.hazards.push(Hazard {
                a: p,
                b: p,
                r: 17.0,
                trap: Trap::Show,
                blow: Blow::Fire,
                dmg: 8.0,
            });
        }
        // chispas de los faroles encendidos
        let n = d.lamps.len();
        for i in 0..n {
            if d.lamps[i].hp <= 0.0 && gen_range(0.0, 1.0) < dt * 3.0 {
                let p = d.lantern(i).0;
                self.parts.spark(
                    p,
                    vec2(gen_range(-12.0, 12.0), -gen_range(8.0, 30.0)),
                    0.9,
                    0.7,
                    Ramp::Fire,
                    1,
                    true,
                );
            }
        }
    }

    /// Avanza la cabeza hacia `goal` girando a lo más `turn` radianes por segundo.
    fn steer(&self, d: &mut Dragon, goal: Vec2, speed: f32, turn: f32, dt: f32) {
        let want = dir_or(goal - d.pos, Vec2::from_angle(d.ang)).to_angle();
        let off = (want - d.ang + PI).rem_euclid(TAU) - PI;
        d.ang += off.clamp(-turn * dt, turn * dt);
        // ondea al volar, como una cometa
        d.speed += (speed - d.speed) * (1.0 - (-3.0 * dt).exp());
        let dir = Vec2::from_angle(d.ang + 0.42 * (d.t * 5.2).sin());
        self.crawl(d, d.pos + dir * d.speed * dt);
    }

    /// El dragón que pelea por ti va hacia `goal`.
    pub fn lead_dragon(&self, d: &mut Dragon, goal: Vec2, speed: f32, dt: f32) {
        d.t += dt;
        d.mouth = 0.6 + 0.4 * (d.t * 9.0).sin();
        self.steer(d, goal, speed, 5.4, dt);
    }

    /// Mueve la cabeza a `to` y anota el camino para el cuerpo.
    fn crawl(&self, d: &mut Dragon, to: Vec2) {
        d.pos = to;
        let mut guard = 0;
        while d.path[0].distance(to) > STEP && guard < 60 {
            let p = d.path[0] + dir_or(to - d.path[0], Vec2::NEG_X) * STEP;
            d.path.push_front(p);
            guard += 1;
        }
        d.path.truncate(220);
    }

    fn fly_dragon(&mut self, d: &mut Dragon, dt: f32) -> f32 {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let quick = 1.0 + 0.16 * d.round as f32;
        d.at += dt;
        let at = d.at;
        let mark = |x: f32| at >= x && at - dt < x;
        let mut mouth = 0.0;
        let done = |d: &mut Dragon| {
            d.act = Act::Weave;
            d.at = 0.0;
        };
        match d.act {
            Act::Weave => {
                // un ocho acostado del lado derecho
                let a = d.t * 0.95 * quick;
                let goal = vec2(b.x * (0.66 + 0.24 * (a * 0.5).sin()), b.y * (0.50 + 0.38 * a.sin()));
                self.steer(d, goal, 128.0 * quick, 3.6, dt);
                if at > 2.5 / quick {
                    const SCRIPT: [Act; 5] = [Act::Rockets, Act::Coil, Act::Trail, Act::Breath, Act::Dash];
                    let fav = match self.run.weak.worst() {
                        Some(Blow::Crash | Blow::Wall) if d.turn % 3 == 2 => Some(Act::Dash),
                        Some(Blow::Fire | Blow::Bolt) if d.turn % 3 == 2 => Some(Act::Trail),
                        Some(Blow::Shot | Blow::Read) if d.turn % 3 == 2 => Some(Act::Breath),
                        _ => None,
                    };
                    d.act = fav.unwrap_or(SCRIPT[d.turn as usize % SCRIPT.len()]);
                    d.turn += 1;
                    d.at = 0.0;
                    d.aim = player;
                    match d.act {
                        Act::Coil | Act::Trail => self.snd(Sfx::Whoosh),
                        Act::Breath => self.snd(Sfx::Charge),
                        Act::Dash => self.snd(Sfx::Dive),
                        _ => {}
                    }
                }
            }
            Act::Trail => {
                // baja, pasa por tu lado y vuelve a subir
                let way = [
                    vec2(0.62, 0.12),
                    vec2(0.20, 0.30),
                    vec2(0.12, 0.62),
                    vec2(0.40, 0.88),
                    vec2(0.80, 0.70),
                ];
                let i = ((at / (0.78 / quick)) as usize).min(way.len() - 1);
                self.steer(d, way[i] * b, 235.0 * quick, 5.4, dt);
                d.drop -= dt;
                if d.drop <= 0.0 && at > 0.4 && at < 3.6 / quick {
                    d.drop = 0.13;
                    d.crackers.push(Cracker { pos: d.pos, fuse: 1.15 });
                }
                if at > 3.9 / quick {
                    done(d);
                }
            }
            Act::Rockets => {
                let goal = vec2(b.x * 0.80, b.y * (0.5 + 0.36 * (d.t * 2.2).sin()));
                self.steer(d, goal, 130.0, 3.6, dt);
                mouth = 0.7;
                let count = 4 + d.round as i32;
                for k in 0..count {
                    if mark(0.3 + 0.36 * k as f32) {
                        let to = if k == 0 {
                            player + vec2(30.0, -20.0)
                        } else {
                            vec2(
                                b.x * (0.16 + 0.5 * ((k * 5 % 7) as f32 / 6.0)),
                                b.y * (0.18 + 0.56 * ((k * 3 % 5) as f32 / 4.0)),
                            )
                        };
                        let ramp = [Ramp::Red, Ramp::Gold, Ramp::Cyan, Ramp::Magenta, Ramp::Lime][k as usize % 5];
                        self.launch(to, gen_range(0, 8) as u8, ramp);
                    }
                }
                if at > 0.8 + 0.36 * count as f32 {
                    done(d);
                }
            }
            Act::Coil => {
                // gira a tu alrededor y va cerrando: hay que salir por donde no llega el cuerpo
                if at < 0.7 {
                    d.aim += (player - d.aim) * (1.0 - (-3.0 * dt).exp());
                }
                let c = d.aim.clamp(vec2(96.0, 84.0), b - vec2(96.0, 84.0));
                let k = (at / 3.8).clamp(0.0, 1.0);
                let r = 112.0 - 46.0 * k;
                let now = (d.pos - c).to_angle();
                let near = (d.pos - c).length();
                let lead = now + 0.62;
                let ahead = c + Vec2::from_angle(lead) * (r + (near - r).max(0.0) * 0.4);
                self.steer(d, ahead, 262.0 * quick, 8.5, dt);
                if at > 3.9 {
                    done(d);
                }
            }
            Act::Breath => {
                let goal = vec2(b.x * 0.74, player.y * 0.6 + b.y * 0.2);
                if at < 0.8 {
                    self.steer(d, goal, 150.0, 5.0, dt);
                } else {
                    // se queda flotando y te mira
                    let want = dir_or(player - d.pos, Vec2::NEG_X).to_angle();
                    let off = (want - d.ang + PI).rem_euclid(TAU) - PI;
                    d.ang += off.clamp(-2.6 * dt, 2.6 * dt);
                    let drift = d.pos + Vec2::from_angle(d.ang) * 20.0 * dt;
                    self.crawl(d, drift);
                }
                mouth = 1.0;
                d.rage = d.rage.max(0.8);
                if at > 1.15 && at < 2.75 {
                    let gap = 0.052;
                    if (at / gap).floor() != ((at - dt) / gap).floor() {
                        let m = d.pos + Vec2::from_angle(d.ang) * 32.0;
                        let a = d.ang + 0.46 * ((at - 1.15) * 7.2).sin() + gen_range(-0.05, 0.05);
                        let ramp = [Ramp::Fire, Ramp::Gold, Ramp::Red][gen_range(0, 3)];
                        self.enemy_shot(
                            m,
                            Vec2::from_angle(a) * gen_range(118.0, 150.0) * bs,
                            ShotKind::Ember(ramp),
                        );
                        if let Some(e) = self.ebullets.last_mut() {
                            e.life = 2.2;
                        }
                    }
                }
                if at > 3.1 {
                    done(d);
                }
            }
            Act::Dash => {
                // dos pasadas: la segunda vuelve por la espalda
                let first = at < 2.1;
                let u = if first { at } else { at - 2.1 };
                if u < 0.85 {
                    if u < 0.4 {
                        d.aim.y += (player.y - d.aim.y) * (1.0 - (-7.0 * dt).exp());
                    }
                    self.lanes.push((d.aim.y, 34.0));
                    let side = if first { b.x + 46.0 } else { -46.0 };
                    if first {
                        self.steer(d, vec2(side, d.aim.y), 260.0, 7.0, dt);
                    } else {
                        // termina de salir por la izquierda y se acomoda en su carril
                        let y = d.pos.y + (d.aim.y - d.pos.y) * (1.0 - (-5.0 * dt).exp());
                        let x = (d.pos.x - 300.0 * dt).max(-150.0);
                        self.crawl(d, vec2(x, y));
                        d.ang = 0.0;
                    }
                } else {
                    if u - dt < 0.85 {
                        self.snd(Sfx::Whoosh);
                        self.shake = self.shake.max(5.0);
                    }
                    let dir = if first { -1.0 } else { 1.0 };
                    d.ang = if first { PI } else { 0.0 };
                    let y = d.pos.y + (d.aim.y - d.pos.y) * (1.0 - (-14.0 * dt).exp());
                    self.crawl(d, vec2(d.pos.x + dir * 560.0 * dt, y));
                    mouth = 1.0;
                }
                if at > 4.6 {
                    done(d);
                }
            }
        }
        mouth
    }

    /// Fuego artificial de adorno: no le pega a nadie.
    pub fn show(&mut self, p: Vec2, shape: u8, ramp: Ramp) {
        let turn = gen_range(-0.5, 0.5);
        for d in crate::urbe::firework(shape, turn) {
            for k in 0..4 {
                let u = 0.42 + 0.26 * k as f32;
                self.parts
                    .spark(p, d * 170.0 * u, 1.1, 1.4, ramp, 1 + (k == 3) as u8, true);
            }
        }
        self.boom(p, 7.0, ramp);
        self.flash_light(p, ramp_rgb(ramp), 240.0, 2.4, 0.6);
        self.shake = self.shake.max(4.0);
    }

    fn light_lamp(&mut self, d: &mut Dragon, i: usize) {
        let p = d.lantern(i).0;
        self.boom(p, 5.0, Ramp::Gold);
        self.parts.burst(p, Ramp::Fire, 18, 110.0, 0.6);
        self.flash_light(p, vec3(1.0, 0.7, 0.3), 120.0, 1.6, 0.4);
        self.snd(Sfx::Fuse);
        self.add_score(600, p, true);
        self.spawn_gems(p, 4);
        self.run.modules += 1;
        if d.lamps.iter().all(|l| l.hp <= 0.0) {
            d.state = State::Burn;
            d.st = 0.0;
            d.popped = 0;
            d.crackers.clear();
            self.ebullets.clear();
            self.lanes.clear();
            self.banner("¡ARDE ENTERO!", "MIRA EL CIELO", Ramp::Gold);
            self.snd(Sfx::Nova);
            self.fx.phase(d.pos);
        }
    }

    pub fn dragon_hit(&mut self, d: &mut Dragon, p: Vec2, r: f32, dmg: f32) -> bool {
        if d.state != State::Fly {
            return false;
        }
        let n = d.lamps.len();
        for i in 0..n {
            // las balas atraviesan los que ya arden
            if d.lamps[i].hp <= 0.0 || d.lantern(i).0.distance(p) > radius(i, n) + r + 1.0 {
                continue;
            }
            d.lamps[i].hp -= dmg;
            d.lamps[i].hit = 0.05;
            self.parts.burst(p, Ramp::Gold, 2, 70.0, 0.25);
            if d.lamps[i].hp <= 0.0 {
                self.light_lamp(d, i);
            }
            return true;
        }
        let head = d.pos + Vec2::from_angle(d.ang) * 8.0;
        if head.distance(p) < 18.0 + r {
            // la máscara es dura: casi todo rebota, algo le llega al siguiente farol
            d.hit = 0.04;
            self.parts.burst(p, Ramp::Red, 2, 80.0, 0.2);
            if let Some(i) = d.lamps.iter().position(|l| l.hp > 0.0) {
                d.lamps[i].hp -= dmg * 0.35;
                if d.lamps[i].hp <= 0.0 {
                    self.light_lamp(d, i);
                }
            }
            return true;
        }
        false
    }

    pub fn dragon_pulse(&mut self, d: &mut Dragon, c: Vec2, r0: f32, r1: f32) {
        if d.state != State::Fly {
            return;
        }
        for i in 0..d.lamps.len() {
            let l = d.lantern(i).0.distance(c);
            if d.lamps[i].hp > 0.0 && l >= r0 && l < r1 {
                d.lamps[i].hp -= 5.0;
                d.lamps[i].hit = 0.1;
                if d.lamps[i].hp <= 0.0 {
                    self.light_lamp(d, i);
                    if d.state != State::Fly {
                        return;
                    }
                }
            }
        }
    }

    pub fn draw_dragon(&self, d: &Dragon, mats: &Mats) {
        let t = self.time;
        for c in &d.crackers {
            // un cartucho rojo con la mecha prendida; cuando le falta poco, avisa
            let p = c.pos.floor();
            if c.fuse < 0.45 {
                ring(p, 17.0, alpha(pal(8), 0.5 + 0.4 * (t * 40.0).sin()));
            }
            draw_rectangle(p.x - 3.0, p.y - 5.0, 6.0, 10.0, pal(25));
            draw_rectangle(p.x - 2.0, p.y - 4.0, 4.0, 8.0, pal(7));
            draw_rectangle(p.x - 2.0, p.y - 4.0, 1.0, 8.0, pal(8));
            draw_rectangle(p.x - 2.0, p.y - 1.0, 4.0, 2.0, pal(10));
            line(p + vec2(0.0, -5.0), p + vec2(3.0, -8.0), 1.0, pal(2));
            disc(
                p + vec2(3.0, -8.0),
                1.0,
                if (t * 20.0).fract() < 0.5 { WHITE } else { pal(10) },
            );
        }
        let n = d.lamps.len();
        let burning = d.state == State::Burn;
        let left = if burning { n.saturating_sub(d.popped) } else { n };
        let grow = if d.state == State::Reform {
            (d.st / 1.4).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let show = (left as f32 * grow).ceil() as usize;
        let side = |a: f32| if a.cos() >= 0.0 { 1.0 } else { -1.0 };
        if show == n && n > 0 {
            let (p, a) = d.body(NECK + GAP * n as f32 - 5.0);
            let mut q = Pose::new(vec2(92.0, 92.0), vec2(46.0, 46.0), d.t);
            q.p[0] = vec4(a, 0.0, d.lamps[n - 1].lit, 0.0);
            q.p[1] = vec4(0.0, 2.0, 10.0, side(a));
            mats.beasts.draw(&mats.beasts.dragon, p, &q);
        }
        for i in (0..show).rev() {
            let l = &d.lamps[i];
            let (p, a) = d.lantern(i);
            let mut q = Pose::new(vec2(72.0, 72.0), vec2(36.0, 36.0), d.t);
            q.p[0] = vec4(a, 0.0, l.lit, d.rage);
            q.p[1] = vec4(0.40 * wince(l.hit, d.t), 0.0, radius(i, n), side(a));
            q.p[2] = vec4(
                i as f32,
                (l.hp / d.lamp).clamp(0.0, 1.0),
                (i == 2 || i == 7) as u8 as f32,
                0.0,
            );
            mats.beasts.draw(&mats.beasts.dragon, p, &q);
        }
        let mut q = Pose::new(vec2(128.0, 128.0), vec2(64.0, 64.0), d.t);
        q.p[0] = vec4(d.ang, d.mouth, burning as u8 as f32, d.rage);
        q.p[1] = vec4(0.14 * wince(d.hit, d.t), 1.0, 14.0, side(d.ang));
        mats.beasts.draw(&mats.beasts.dragon, d.pos, &q);
    }
}
