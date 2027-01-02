//! Realidad 65 000 000: el meteorito falló.
//!
//! Los dinosaurios tuvieron sesenta y cinco millones de años más y los aprovecharon: hay
//! escuadrones de pterodáctilos, triceratops con cohetes y un tiranosaurio blindado al que tus
//! balas no le hacen nada. Lo único que puede con él es lo que tenía que haberlo matado. El
//! meteorito sigue ahí, dando vueltas: hay que empujárselo a tiros.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::Phase;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::volkan::Volkan;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

struct Ptero {
    pos: Vec2,
    vel: Vec2,
    hp: f32,
    t: f32,
    hit: f32,
    /// 0 planea, 1 apunta, 2 cae en picada.
    mode: u8,
    left: f32,
    home: Vec2,
}

struct Trike {
    pos: Vec2,
    warn: f32,
    hp: f32,
    hit: f32,
    t: f32,
}

struct Rex {
    pos: Vec2,
    t: f32,
    /// Lo que está haciendo y cuánto lleva.
    act: Act,
    at: f32,
    turn: u32,
    /// La cabeza, respecto al cuerpo.
    head: Vec2,
    aim: f32,
    jaw: f32,
    hit: f32,
    laser: f32,
    /// Brillo de los ojos y la garganta.
    glow: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Idle,
    Bite,
    Roar,
    Eyes,
    Stomp,
}

struct Rock {
    pos: Vec2,
    vel: Vec2,
    ang: f32,
    hit: f32,
    t: f32,
}

struct Bone {
    pos: Vec2,
    vel: Vec2,
    ang: f32,
    spin: f32,
    kind: u8,
    t: f32,
}

#[derive(Default)]
pub struct Dino {
    pteros: Vec<Ptero>,
    trikes: Vec<Trike>,
    rex: Option<Rex>,
    rock: Option<Rock>,
    bones: Vec<Bone>,
    next: f32,
    wave: u32,
    /// Segundos desde el impacto.
    end: f32,
    crater: Vec2,
    /// Lo que despertó el golpe.
    pub volkan: Option<Box<Volkan>>,
}

/// ¿Ya terminó la realidad?
#[derive(PartialEq)]
pub enum DinoEnd {
    Going,
    Done,
}

/// Lo que tarda el rey en llegar, en cuatro pasos.
const WALK: f32 = 2.4;
pub const ROCK_R: f32 = 33.0;
/// Dónde tiene el ojo, desde la quijada.
const EYE: Vec2 = vec2(-24.5, -19.5);

impl Dino {
    pub fn rescale(&mut self, k: Vec2) {
        for p in self.pteros.iter_mut() {
            p.pos *= k;
            p.home *= k;
        }
        for p in self.trikes.iter_mut() {
            p.pos *= k;
        }
        if let Some(r) = &mut self.rex {
            r.pos *= k;
        }
        if let Some(r) = &mut self.rock {
            r.pos *= k;
        }
        for p in self.bones.iter_mut() {
            p.pos *= k;
        }
        self.crater *= k;
        if let Some(v) = &mut self.volkan {
            v.rescale(k);
        }
    }

    pub fn debug_end(&mut self) {
        if let Some(v) = &mut self.volkan {
            v.debug_end();
        }
        if self.rex.is_none() && self.volkan.is_none() {
            self.end = 2.7;
        }
        if let Some(r) = &mut self.rex {
            r.t = r.t.max(6.9);
        }
        if let Some(m) = &mut self.rock {
            m.vel.x = 150.0;
        }
    }

    /// ¿Ya está el rey en escena?
    pub fn king(&self) -> bool {
        self.rex.is_some()
    }
}

impl Rex {
    fn skull(&self) -> Vec2 {
        self.pos + self.head
    }

    fn bodies(&self) -> Vec<(Vec2, f32)> {
        let h = self.skull();
        let chin = rot(vec2(-36.0, 8.0) * 1.17, -0.62 * self.jaw);
        vec![
            (h + vec2(-10.0, -13.0), 21.0),
            (h + vec2(-44.0, -12.0), 17.0),
            (h + vec2(2.0, 3.0) + chin, 10.0),
            (self.pos + vec2(-12.0, 2.0), 40.0),
            (self.pos + vec2(40.0, 6.0), 36.0),
            ((self.pos + vec2(-26.0, -16.0) + h) * 0.5 + vec2(3.0, -8.0), 24.0),
        ]
    }
}

impl Game {
    pub fn start_dino(&mut self) {
        self.rift.dino = Dino {
            next: 0.8,
            ..Default::default()
        };
    }

    pub fn update_dino(&mut self, dt: f32) {
        let b = self.bounds;
        let t = self.rift.t;
        let player = self.player;
        let bs = self.bspeed();
        let hard = self.run.toughness();
        let mut d = std::mem::take(&mut self.rift.dino);

        // ── lo que llega ──
        d.next -= dt;
        if d.next <= 0.0 && d.end <= 0.0 {
            d.wave += 1;
            let king = d.rex.is_some();
            d.next = if king { 7.5 } else { 3.1 };
            if d.wave % 3 == 0 && !king {
                for k in 0..2 {
                    d.trikes.push(Trike {
                        pos: vec2(
                            b.x + 40.0,
                            if k == 0 {
                                player.y.clamp(34.0, b.y - 40.0)
                            } else {
                                (b.y - player.y).clamp(34.0, b.y - 40.0)
                            },
                        ),
                        warn: 1.25 + 0.7 * k as f32,
                        hp: 16.0 * hard,
                        hit: 0.0,
                        t: 0.0,
                    });
                }
                self.snd(Sfx::Alarm);
            } else {
                let n = if king { 2 } else { 4 + (d.wave / 3) as usize };
                for k in 0..n.min(6) {
                    let s = (k as f32 - (n as f32 - 1.0) * 0.5) * 30.0;
                    d.pteros.push(Ptero {
                        pos: vec2(b.x + 24.0 + s.abs() * 0.8, b.y * 0.40 + s),
                        vel: Vec2::ZERO,
                        hp: 3.2 * hard,
                        t: gen_range(0.0, 1.0),
                        hit: 0.0,
                        mode: 0,
                        left: 1.4 + 0.55 * k as f32,
                        home: vec2(
                            b.x * gen_range(0.62, 0.86),
                            (b.y * 0.40 + s * 1.3).clamp(30.0, b.y * 0.72),
                        ),
                    });
                }
            }
        }

        // ── pterodáctilos ──
        let mut shots = Vec::new();
        for p in d.pteros.iter_mut() {
            p.t += dt;
            p.hit -= dt;
            p.left -= dt;
            match p.mode {
                0 => {
                    let goal = p.home + vec2((p.t * 1.1).sin() * 12.0, (p.t * 1.7).sin() * 10.0);
                    p.vel = (goal - p.pos) * 1.9;
                    if p.left <= 0.0 {
                        p.mode = 1;
                        p.left = 0.55;
                        shots.push((p.pos, dir_or(player - p.pos, Vec2::NEG_X) * 66.0, ShotKind::Fire));
                    }
                }
                1 => {
                    p.vel = vec2(26.0, -20.0);
                    if p.left <= 0.0 {
                        p.mode = 2;
                        p.vel = dir_or(player - p.pos, Vec2::NEG_X) * 196.0;
                    }
                }
                _ => {}
            }
            p.pos += p.vel * dt;
        }
        d.pteros
            .retain(|p| p.pos.x > -30.0 && p.pos.y < b.y + 40.0 && p.pos.y > -60.0);
        for (p, v, k) in shots {
            self.enemy_shot(p, v * bs, k);
        }

        // ── triceratops ──
        for r in d.trikes.iter_mut() {
            r.t += dt;
            r.hit -= dt;
            if r.warn > 0.0 {
                r.warn -= dt;
                if r.warn <= 0.0 {
                    self.shake = self.shake.max(3.0);
                    self.snd(Sfx::Dive);
                }
            } else {
                r.pos.x -= 285.0 * dt;
                self.hazards.push(Hazard {
                    a: r.pos + vec2(-20.0, 0.0),
                    b: r.pos + vec2(16.0, 0.0),
                    r: 13.0,
                    trap: Trap::Horn,
                    blow: Blow::Crash,
                    dmg: 9.0,
                });
            }
        }
        d.trikes.retain(|r| r.pos.x > -60.0);
        self.lanes = d
            .trikes
            .iter()
            .filter(|r| r.warn > 0.0)
            .map(|r| (r.pos.y, 30.0))
            .collect();

        // ── el rey ──
        if d.rex.is_none() && t > 10.0 && d.end <= 0.0 {
            d.rex = Some(Rex {
                pos: vec2(b.x + 130.0, b.y * 0.55),
                t: 0.0,
                act: Act::Idle,
                at: 0.0,
                turn: 0,
                head: vec2(-66.0, -40.0),
                aim: b.y * 0.5,
                jaw: 0.0,
                hit: 0.0,
                laser: 0.0,
                glow: 0.0,
            });
            self.banner("EL SUELO ESTÁ TEMBLANDO", "SON PASOS", Ramp::Red);
            self.note("dinos: llega el rey");
            self.snd(Sfx::Warning);
            self.cam.goal = 1.3;
        }
        if let Some(r) = &mut d.rex {
            self.move_rex(r, dt);
        }

        // ── el meteorito ──
        let arrive = d.rex.as_ref().is_some_and(|r| r.t > 7.0);
        if d.rock.is_none() && arrive && d.end <= 0.0 {
            d.rock = Some(Rock {
                // entra por donde no estás
                pos: vec2(-ROCK_R, if player.y > b.y * 0.5 { b.y * 0.26 } else { b.y * 0.72 }),
                vel: vec2(58.0, 0.0),
                ang: 0.0,
                hit: 0.0,
                t: 0.0,
            });
            self.banner("¡EL METEORITO!", "EMPÚJASELO A TIROS", Ramp::Gold);
            self.note("dinos: el meteorito");
            self.run.mind.say("ESE NO DEBÍA ESTAR AHÍ.");
            self.snd(Sfx::Star);
        }
        let mut impact = None;
        if let Some(m) = &mut d.rock {
            m.t += dt;
            m.hit -= dt;
            m.pos += m.vel * dt;
            m.ang += (0.3 + m.vel.x * 0.006) * dt;
            // el espacio lo frena; si lo dejas solo, regresa a donde lo puedas empujar
            let rest = if m.pos.x < b.x * 0.26 { 26.0 } else { 0.0 };
            m.vel.x += (rest - m.vel.x) * (1.0 - (-0.62 * dt).exp());
            m.vel.y += ((b.y * 0.5 - m.pos.y) * 0.6 - m.vel.y) * (1.0 - (-0.8 * dt).exp());
            if let Some(r) = &d.rex {
                // el rey no se deja: su rugido lo devuelve
                // (pero no para siempre: pasado un rato ya no lo alcanza a frenar)
                if r.act == Act::Roar && r.at > 0.3 && m.t < 40.0 {
                    m.vel.x -= 82.0 * dt;
                }
            }
            // no te hace daño: te aparta, y si lo empujas con la nave también avanza
            let gap = player - m.pos;
            let near = ROCK_R + 5.0;
            if self.alive && gap.length() < near {
                let out = dir_or(gap, Vec2::NEG_X);
                self.player = (m.pos + out * near).clamp(vec2(8.0, 14.0), b - vec2(8.0, 6.0));
                // (solo se empuja hacia el rey: parado delante no lo frenas, que así se quedaba
                // atorado minutos enteros)
                m.vel.x += (-out.x * 90.0 * dt).max(0.0);
                m.vel.y -= out.y * 30.0 * dt;
            }
            // y te tapa: las balas se quedan en la roca
            let c = m.pos;
            self.ebullets.retain(|e| e.pos.distance(c) > ROCK_R + 1.0);
            if m.t > 27.0 {
                // si se hace eterno, el universo ayuda: cada vez con más ganas
                m.vel.x += (60.0 + 14.0 * (m.t - 27.0)) * dt;
            }
            if m.pos.x < ROCK_R * 0.6 && m.vel.x < 0.0 {
                m.vel.x = 20.0;
            }
            let fast = (m.vel.x / 90.0).clamp(0.0, 1.0);
            if gen_range(0.0, 1.0) < dt * (10.0 + 60.0 * fast) {
                let q = m.pos + vec2(-ROCK_R * 0.7, gen_range(-0.7, 0.7) * ROCK_R);
                self.parts.spark(
                    q,
                    vec2(-m.vel.x * 0.6 - 20.0, gen_range(-12.0, 12.0)),
                    0.7,
                    1.5,
                    Ramp::Fire,
                    2,
                    true,
                );
            }
            if let Some(r) = &d.rex {
                let touch = r.bodies().iter().any(|(c, q)| c.distance(m.pos) < q + ROCK_R * 0.86);
                if touch && m.vel.x > 14.0 {
                    impact = Some((m.pos + vec2(ROCK_R * 0.6, 0.0), r.pos));
                }
            }
            // el meteorito también aplasta a los demás
            let p = m.pos;
            for q in d.pteros.iter_mut() {
                if q.pos.distance(p) < ROCK_R + 6.0 {
                    q.hp = 0.0;
                }
            }
        }
        if let Some((p, body)) = impact {
            self.note("dinos: le pegó el meteorito");
            d.rock = None;
            d.rex = None;
            d.end = 0.01;
            d.crater = body;
            self.beams.clear();
            self.ebullets.clear();
            self.flash = 0.8;
            self.slowmo = self.slowmo.max(1.5);
            self.shake = 18.0;
            self.push_wave(p, 4.0, 460.0);
            self.push_wave(body, 3.0, 300.0);
            self.fx.boss_down(body);
            self.snd(Sfx::Nova);
            for k in 0..26 {
                let q = body + rand_dir() * gen_range(0.0, 78.0);
                self.boom(
                    q,
                    7.0 + (k % 7) as f32,
                    if k % 3 == 0 { Ramp::Gold } else { Ramp::Fire },
                );
            }
            for k in 0..22 {
                d.bones.push(Bone {
                    pos: body + rand_dir() * gen_range(0.0, 50.0),
                    vel: vec2(gen_range(-120.0, 110.0), -gen_range(40.0, 190.0)),
                    ang: gen_range(0.0, TAU),
                    spin: gen_range(-7.0, 7.0),
                    kind: if k == 0 { 2 } else { (k % 2) as u8 },
                    t: 0.0,
                });
            }
            for q in d.pteros.iter_mut() {
                q.mode = 2;
                q.vel = vec2(gen_range(90.0, 150.0), -gen_range(60.0, 130.0));
            }
            d.trikes.clear();
            self.banner(
                "ESTA VEZ NO FALLÓ",
                "SESENTA Y CINCO MILLONES DE AÑOS TARDE",
                Ramp::Gold,
            );
            self.spawn_gems(body, 40);
            self.log(crate::retrato::Mark::Boss);
            self.cam.goal = 1.45;
        }

        // ── muertos y huesos ──
        let mut dead = Vec::new();
        d.pteros.retain(|p| {
            if p.hp <= 0.0 {
                dead.push(p.pos);
            }
            p.hp > 0.0
        });
        d.trikes.retain(|p| {
            if p.hp <= 0.0 {
                dead.push(p.pos);
            }
            p.hp > 0.0
        });
        for p in dead {
            self.meet_meal(p);
            self.boom(p, 7.0, Ramp::Lime);
            self.spawn_gems(p, 3);
            self.add_score(180, p, false);
            self.run.ships += 1;
            for k in 0..3 {
                d.bones.push(Bone {
                    pos: p,
                    vel: vec2(gen_range(-60.0, 60.0), -gen_range(20.0, 90.0)),
                    ang: gen_range(0.0, TAU),
                    spin: gen_range(-8.0, 8.0),
                    kind: (k % 2) as u8,
                    t: 0.0,
                });
            }
        }
        for q in d.bones.iter_mut() {
            q.t += dt;
            q.vel.y += 130.0 * dt;
            q.pos += q.vel * dt;
            q.ang += q.spin * dt;
        }
        d.bones.retain(|q| q.pos.y < b.y + 30.0);
        if d.end > 0.0 {
            d.end += dt;
            if d.end < 2.2 && gen_range(0.0, 1.0) < dt * 14.0 {
                let c = d.crater + rand_dir() * gen_range(0.0, 60.0);
                self.boom(c, gen_range(4.0, 9.0), Ramp::Fire);
            }
        }
        // el golpe despertó algo
        if d.end > 2.6 && d.volkan.is_none() {
            d.volkan = Some(Box::new(Volkan::new(b, hard)));
            self.cam.goal = 1.62;
            self.cam.rate = 0.8;
        }
        let mut done = false;
        if let Some(mut v) = d.volkan.take() {
            done = self.update_volkan(&mut v, dt) == DinoEnd::Done;
            if done {
                self.earn_ult(crate::definitivas::Ult::Lava);
            }
            d.volkan = Some(v);
        }
        self.rift.dino = d;
        if done {
            self.close_rift(true);
        }
    }

    fn move_rex(&mut self, r: &mut Rex, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        r.t += dt;
        r.at += dt;
        r.hit -= dt;
        r.laser -= dt;
        let home = vec2(b.x * 0.80, b.y * 0.54 + (r.t * 0.8).sin() * 9.0);
        if r.t < WALK {
            // llega a pisotones: cada paso se siente antes de verlo
            let step = WALK / 4.0;
            let n = (r.t / step).floor();
            let u = ((r.t / step).fract() / 0.55).min(1.0);
            let k = (n + u * u * (3.0 - 2.0 * u)) / 4.0;
            let from = b.x + 130.0;
            r.pos = vec2(from + (home.x - from) * k, home.y - 9.0 * (u * PI).sin());
            if n > ((r.t - dt) / step).floor() || r.t - dt <= 0.0 {
                self.snd(Sfx::Slam);
                self.snd(Sfx::Boom3);
                self.shake = self.shake.max(7.0 + 3.0 * n);
                self.stomp(vec2(r.pos.x.min(b.x - 20.0), b.y - 6.0), 60.0);
                self.push_wave(vec2(r.pos.x.min(b.x), b.y * 0.96), 1.0 + 0.3 * n, 340.0);
            }
        } else {
            if r.t - dt < WALK {
                // y ruge
                r.act = Act::Roar;
                r.at = 0.0;
                self.announce("TIRANOSAURIO REY", "TUS BALAS NO LE HACEN NADA", Ramp::Red);
                self.snd(Sfx::Collapse);
                self.snd(Sfx::Nova);
                self.shake = self.shake.max(14.0);
                self.slowmo = self.slowmo.max(0.4);
                self.push_wave(r.skull(), 3.0, 430.0);
                self.ring_fx(r.skull(), 320.0, 0.7, Ramp::Red);
            }
            r.pos += (home - r.pos) * (1.0 - (-1.1 * dt).exp());
        }
        let here = r.pos.x < b.x * 0.9;
        let rest = vec2(-66.0 + 5.0 * (r.t * 1.3).sin(), -40.0 + 7.0 * (r.t * 0.9).cos());
        let mut goal = rest;
        let mut jaw = 0.10 + 0.05 * (r.t * 2.0).sin();
        let mut quick = 3.0;
        match r.act {
            Act::Idle => {
                r.aim += (player.y - r.aim) * (1.0 - (-2.0 * dt).exp());
                if r.at > 1.25 && here {
                    let next = [Act::Roar, Act::Bite, Act::Eyes, Act::Bite, Act::Stomp];
                    r.act = next[r.turn as usize % next.len()];
                    r.turn += 1;
                    r.at = 0.0;
                    match r.act {
                        Act::Bite => {
                            r.aim = player.y;
                            self.snd(Sfx::Charge);
                        }
                        Act::Roar => {
                            self.snd(Sfx::Collapse);
                            self.shake = self.shake.max(9.0);
                        }
                        Act::Eyes => self.snd(Sfx::LanceWarn),
                        _ => {}
                    }
                }
            }
            Act::Bite => {
                let y = (r.aim - r.pos.y).clamp(-b.y * 0.42, b.y * 0.36);
                if r.at < 0.95 {
                    // toma impulso con la boca abierta
                    goal = vec2(-40.0, y);
                    jaw = 1.0;
                    quick = 4.0;
                    if r.at < 0.5 {
                        r.aim += (player.y - r.aim) * (1.0 - (-4.0 * dt).exp());
                    }
                    self.lanes.push((r.pos.y + y, 38.0));
                } else if r.at < 1.45 {
                    goal = vec2(-b.x * 0.50, y);
                    jaw = if r.at < 1.22 { 1.0 } else { 0.0 };
                    quick = 13.0;
                    if r.at - dt < 1.22 && r.at >= 1.22 {
                        self.snd(Sfx::Slam);
                        self.shake = self.shake.max(7.0);
                        let p = r.skull() + vec2(-60.0, 4.0);
                        self.push_wave(p, 1.6, 300.0);
                        for k in 0..7 {
                            let a = PI + (k as f32 - 3.0) * 0.34;
                            self.enemy_shot(p, Vec2::from_angle(a) * 58.0 * bs, ShotKind::Rock);
                        }
                    }
                } else {
                    quick = 2.6;
                    if r.at > 2.2 {
                        r.act = Act::Idle;
                        r.at = 0.0;
                    }
                }
            }
            Act::Roar => {
                goal = rest + vec2(-6.0, -14.0);
                jaw = 1.0;
                quick = 7.0;
                self.shake = self.shake.max(3.5);
                // el rugido empuja todo, también al meteorito
                self.player.x = (self.player.x - 26.0 * dt).max(8.0);
                for k in 0..3 {
                    let at = 0.35 + 0.42 * k as f32;
                    if r.at >= at && r.at - dt < at {
                        let p = r.skull() + vec2(-46.0, 0.0);
                        let gap = (player - p).to_angle() + [0.32, -0.30, 0.0][k];
                        for i in 0..19 {
                            let a = PI - 1.25 + i as f32 * 0.139;
                            let off = (a - gap + PI).rem_euclid(TAU) - PI;
                            if off.abs() > 0.15 {
                                self.enemy_shot(p, Vec2::from_angle(a) * 72.0 * bs, ShotKind::Dot);
                            }
                        }
                        self.ring_fx(p, 170.0, 0.6, Ramp::Fire);
                    }
                }
                if r.at > 1.7 {
                    r.act = Act::Idle;
                    r.at = 0.0;
                }
            }
            Act::Eyes => {
                goal = rest + vec2(-14.0, (player.y - r.pos.y) * 0.25);
                r.laser = 0.2;
                if r.at >= 0.25 && r.at - dt < 0.25 {
                    let eye = r.skull() + EYE;
                    let down = player.y > b.y * 0.5;
                    for k in 0..2 {
                        let s = if (k == 0) == down { 1.0 } else { -1.0 };
                        let y = b.y * 0.5 + s * b.y * (0.52 - 0.02 * k as f32);
                        self.beams.push(Beam {
                            a: eye,
                            b: vec2(-10.0, y),
                            warn: 1.05 + 0.55 * k as f32,
                            life: 1.7,
                            width: 4.0,
                            ramp: Ramp::Red,
                            vel: vec2(0.0, 0.0),
                            gene: 0,
                        });
                    }
                }
                // los haces salen de sus ojos y se cierran sobre ti
                let eye = r.skull() + EYE;
                for bm in self.beams.iter_mut() {
                    bm.a = eye;
                    if bm.active() {
                        let mid = b.y * 0.5;
                        bm.b.y += (mid - bm.b.y).signum() * b.y * 0.23 * dt;
                    }
                }
                if r.at > 3.3 {
                    r.act = Act::Idle;
                    r.at = 0.0;
                }
            }
            Act::Stomp => {
                goal = rest + vec2(8.0, -20.0);
                if r.at < 0.6 {
                    r.pos.y -= 90.0 * dt;
                } else if r.at - dt < 0.6 {
                    self.shake = 11.0;
                    self.snd(Sfx::Slam);
                    for k in 0..7 {
                        let x = b.x * (0.10 + 0.11 * k as f32) + gen_range(-10.0, 10.0);
                        self.meteors.push(crate::eventos::Meteor::new(
                            vec2(x + 40.0, -14.0 - 26.0 * (k * 3 % 7) as f32),
                            vec2(-22.0, gen_range(74.0, 100.0)),
                            1 + (k % 2) as u8,
                        ));
                    }
                }
                if r.at > 1.9 {
                    r.act = Act::Idle;
                    r.at = 0.0;
                }
            }
        }
        let fire = match r.act {
            Act::Eyes => 1.0,
            Act::Roar => 0.85,
            Act::Bite if r.at < 1.22 => 0.55,
            _ => 0.0,
        };
        r.glow += (fire - r.glow) * (1.0 - (-7.0 * dt).exp());
        r.head += (goal - r.head) * (1.0 - (-quick * dt).exp());
        r.jaw += (jaw - r.jaw) * (1.0 - (-14.0 * dt).exp());
    }

    pub fn dino_hit(&mut self, p: Vec2, r: f32, dmg: f32, vel: Vec2) -> bool {
        if let Some(mut v) = self.rift.dino.volkan.take() {
            let hit = self.volkan_hit(&mut v, p, r, dmg);
            self.rift.dino.volkan = Some(v);
            if hit {
                return true;
            }
        }
        let d = &mut self.rift.dino;
        if let Some(m) = &mut d.rock {
            if m.pos.distance(p) < ROCK_R * 0.95 + r {
                let push = dir_or(vel, Vec2::X);
                m.vel += vec2(push.x, push.y * 0.3) * 2.6 * (0.6 + 0.4 * dmg / self.run.damage.max(0.5));
                m.vel.x = m.vel.x.min(150.0);
                m.hit = 0.05;
                self.parts.burst(p, Ramp::Fire, 2, 50.0, 0.2);
                self.snd(Sfx::Hit);
                return true;
            }
        }
        for q in d.pteros.iter_mut() {
            if q.pos.distance(p) < 9.0 + r {
                q.hp -= dmg;
                q.hit = 0.06;
                return true;
            }
        }
        for q in d.trikes.iter_mut() {
            if q.warn <= 0.0 && (q.pos + vec2(4.0, 0.0)).distance(p) < 18.0 + r {
                q.hp -= dmg;
                q.hit = 0.06;
                return true;
            }
        }
        if let Some(x) = &mut d.rex {
            if x.bodies().iter().any(|(c, q)| c.distance(p) < q + r) {
                x.hit = 0.05;
                self.parts.burst(p, Ramp::Steel, 3, 70.0, 0.25);
                if gen_range(0, 12) == 0 {
                    self.snd(Sfx::Reflect);
                }
                return true;
            }
        }
        false
    }

    pub fn dino_touch(&self, p: Vec2) -> Option<Blow> {
        let d = &self.rift.dino;
        let bird = d.pteros.iter().any(|q| q.pos.distance(p) < 7.0 + hitbox());
        let king = d
            .rex
            .as_ref()
            .is_some_and(|x| x.bodies().iter().any(|(c, q)| c.distance(p) < q * 0.86 + hitbox()));
        if let Some(v) = &d.volkan {
            return self.volkan_touch(v, p);
        }
        (bird || king).then_some(Blow::Crash)
    }

    pub fn dino_targets(&self, v: &mut Vec<Vec2>) {
        let d = &self.rift.dino;
        v.extend(d.pteros.iter().map(|q| q.pos));
        if let Some(m) = &d.rock {
            v.push(m.pos);
        }
        if let Some(k) = &d.volkan {
            self.volkan_targets(k, v);
        }
    }

    pub fn dino_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        if let Some(mut v) = self.rift.dino.volkan.take() {
            self.volkan_pulse(&mut v, c, r0, r1);
            self.rift.dino.volkan = Some(v);
        }
        let d = &mut self.rift.dino;
        for q in d.pteros.iter_mut() {
            let l = q.pos.distance(c);
            if l >= r0 && l < r1 {
                q.hp -= 14.0;
            }
        }
        for q in d.trikes.iter_mut() {
            let l = q.pos.distance(c);
            if l >= r0 && l < r1 {
                q.hp -= 20.0;
            }
        }
        if let Some(m) = &mut d.rock {
            let l = m.pos.distance(c);
            if l >= r0 && l < r1 {
                m.vel.x += if m.pos.x > c.x { 55.0 } else { -20.0 };
            }
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_dino_back(&self) {
        // el meteorito, chiquito y lejos, desde el principio: el que falló
        let b = self.bounds;
        let d = &self.rift.dino;
        if d.rock.is_none() && d.end <= 0.0 {
            let p = vec2(b.x * 0.16 + self.rift.t * 1.6, b.y * 0.15 + self.rift.t * 0.5);
            if self.rift_side(p.x) {
                line(p - vec2(26.0, 9.0), p, 2.0, alpha(pal(9), 0.45));
                line(p - vec2(14.0, 5.0), p, 3.0, alpha(pal(10), 0.6));
                disc(p, 3.0, pal(4));
                disc(p + vec2(1.0, 0.5), 1.5, pal(10));
            }
        }
    }

    pub fn draw_dino(&self, atlas: &Atlas, mats: &Mats) {
        let d = &self.rift.dino;
        let t = self.time;
        if let Some(v) = &d.volkan {
            self.draw_volkan(v, mats);
        }
        if let Some(r) = &d.rex {
            draw_rex(r, t, mats);
        }
        for q in &d.trikes {
            if q.warn <= 0.0 {
                draw_trike(q, mats);
            }
        }
        for q in d.pteros.iter().filter(|q| self.rift_side(q.pos.x)) {
            draw_ptero(q, mats);
        }
        if let Some(m) = &d.rock {
            // la roca más grande del juego
            let fast = (m.vel.x / 100.0).clamp(0.0, 1.0);
            for k in 0..5 {
                let u = k as f32 / 5.0;
                let p = m.pos - vec2(ROCK_R * (0.3 + 1.5 * u * (0.3 + fast)), 0.0);
                disc(
                    p,
                    ROCK_R * (1.05 - 0.7 * u),
                    alpha(pal([10, 9, 8, 7, 7][k]), 0.30 * (0.3 + fast)),
                );
            }
            let coat = Coat {
                hull: if m.hit > 0.0 { WHITE } else { Color::from_hex(0xa87a5e) },
                trim: pal(9),
                beat: 0.0,
            };
            atlas.begin();
            atlas.hull(COMET_ID, m.pos, m.ang, &coat);
            atlas.end();
            ring(m.pos, ROCK_R + 5.0 + 2.0 * (t * 6.0).sin(), alpha(pal(10), 0.55));
            if m.vel.x < 40.0 && (t * 2.0).fract() < 0.6 {
                // hacia dónde hay que empujarlo
                for k in 0..3 {
                    let p = m.pos + vec2(ROCK_R + 14.0 + k as f32 * 9.0, 0.0);
                    draw_triangle(p + vec2(6.0, 0.0), p + vec2(0.0, -5.0), p + vec2(0.0, 5.0), pal(10));
                }
            }
        }
        for q in &d.bones {
            draw_bone(q);
        }
        if d.end > 0.0 && d.end < 3.0 && self.rift.phase == Phase::In {
            // el hongo de humo
            let k = d.end / 3.0;
            for i in 0..14 {
                let a = i as f32 * 0.449;
                let r = 24.0 + 90.0 * k;
                let p = d.crater + vec2(a.cos() * r, a.sin() * r * 0.6 - 30.0 * k);
                disc(
                    p,
                    16.0 * (1.0 - k) + 4.0,
                    alpha(pal(if i % 2 == 0 { 7 } else { 5 }), 0.5 * (1.0 - k)),
                );
            }
        }
    }

    pub fn dino_lights(&self, v: &mut Vec<Light>) {
        if let Some(k) = &self.rift.dino.volkan {
            self.volkan_lights(k, v);
        }
        if let Some(m) = &self.rift.dino.rock {
            v.push(Light {
                pos: m.pos,
                z: 20.0,
                radius: 130.0,
                color: vec3(1.0, 0.55, 0.2),
                intensity: 1.4,
            });
        }
    }
}

/// Polígono convexo relleno, con su contorno oscuro.
pub fn poly(pts: &[Vec2], c: Color, rim: Option<Color>) {
    for i in 1..pts.len() - 1 {
        draw_triangle(pts[0], pts[i], pts[i + 1], c);
    }
    if let Some(o) = rim {
        for i in 0..pts.len() {
            line(pts[i], pts[(i + 1) % pts.len()], 1.0, o);
        }
    }
}

fn draw_bone(q: &Bone) {
    let d = Vec2::from_angle(q.ang);
    let c = pal(2);
    if q.kind == 2 {
        // la calavera del rey
        disc(q.pos, 9.0, pal(25));
        disc(q.pos, 8.0, c);
        disc(q.pos + d * 7.0, 5.0, c);
        disc(q.pos + rot(d, -1.0) * 4.0, 2.0, pal(25));
        return;
    }
    let l = if q.kind == 0 { 6.0 } else { 4.0 };
    line(q.pos - d * l, q.pos + d * l, 4.0, pal(25));
    line(q.pos - d * l, q.pos + d * l, 2.0, c);
    for s in [-1.0f32, 1.0] {
        for e in [-1.0f32, 1.0] {
            disc(q.pos + d * l * s + rot(d, PI * 0.5) * e * 1.6, 1.8, c);
        }
    }
}

fn draw_ptero(q: &Ptero, mats: &Mats) {
    let dive = q.mode == 2;
    let mut p = Pose::new(vec2(106.0, 104.0), vec2(46.0, 60.0), q.t);
    // cada quien aletea a su ritmo; al apuntar, planea con las alas arriba
    let flap = if q.mode == 1 { -0.8 } else { (q.t * 8.0).sin() };
    let hit = if q.hit > 0.0 { 0.6 } else { 0.0 };
    p.p[0] = vec4(flap, dive as u8 as f32, hit, 0.0);
    if dive {
        // mira hacia donde cae
        p.p[1].x = (q.vel.to_angle() - PI + PI).rem_euclid(TAU) - PI;
    }
    mats.beasts.draw(&mats.beasts.ptero, q.pos, &p);
}

fn draw_trike(q: &Trike, mats: &Mats) {
    let mut p = Pose::new(vec2(166.0, 86.0), vec2(66.0, 44.0), q.t);
    p.p[0].x = if q.hit > 0.0 { 0.6 } else { 0.0 };
    mats.beasts.draw(&mats.beasts.trike, q.pos, &p);
}

fn draw_rex(r: &Rex, t: f32, mats: &Mats) {
    let h = r.head.round();
    // el cuadro crece con el cuello, para que quepa la mordida
    let org = vec2((94.0 - h.x).max(160.0), (86.0 - h.y).max(126.0)).floor();
    let size = vec2(org.x + 240.0, org.y + (h.y + 86.0).max(104.0)).floor();
    let mut p = Pose::new(size, org, t);
    p.p[0] = vec4(h.x, h.y, r.jaw, r.glow);
    p.p[1].x = if r.hit > 0.0 { 0.22 } else { 0.0 };
    mats.beasts.draw(&mats.beasts.rex, r.pos, &p);
}
