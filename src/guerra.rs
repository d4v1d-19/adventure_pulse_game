//! Realidad 1914: aquí la guerra nunca paró.
//!
//! Dos flotas se están matando y tú caes en medio. Nadie te conoce: la primera flota a la que
//! le hagas daño se vuelve tu enemiga y la otra pelea por ti (sus balas ya no te tocan, sus
//! cazas te cubren). Cuando la batalla se inclina, llega la nave insignia enemiga. Hay que
//! arrancarle los generadores, abrirle el núcleo y quitarse de en medio, porque lo que sigue
//! viene de tu lado y la parte en dos.

use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::flota::Form;
use crate::gfx::*;
use crate::grieta::Phase;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::naval::*;
use crate::naves::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// Una nave capital del fondo (posición en fracción de pantalla).
struct Cruiser {
    at: Vec2,
    v: f32,
    side: usize,
    hull: usize,
    fire: f32,
    /// Segundos desde que la partieron (0 = entera).
    sink: f32,
    hits: u32,
}

/// Un disparo entre naves lejanas.
struct Volley {
    a: Vec2,
    b: Vec2,
    side: usize,
    t: f32,
}

struct Gun {
    off: Vec2,
    hp: f32,
    max: f32,
    cd: f32,
    hit: f32,
    /// Generador: sostiene el escudo del núcleo.
    gen: bool,
}

pub struct Flagship {
    pub pos: Vec2,
    pub side: usize,
    guns: Vec<Gun>,
    core: f32,
    max: f32,
    hit: f32,
    t: f32,
    /// Segundos para el cañón de la proa.
    lance: f32,
    /// Segundos desde que cayó el núcleo (negativo = todavía pelea).
    doom: f32,
    pops: f32,
    /// Segundos para la próxima ráfaga de tu flota sobre lo que le falte.
    focus: f32,
}

/// Segundos con la insignia enfrente tras los que tu flota concentra el fuego, y cada cuánto tira.
const FOCUS_AT: f32 = 40.0;
const FOCUS_EVERY: f32 = 0.6;
/// Lo que le quita cada bala de los tuyos (a la insignia del primer escenario).
const CHIP: f32 = 0.35;

/// Cuánto avisa el rayo aliado y cuánto dura.
/// Lo que tarda en salir del salto la nave insignia.
const JUMP: f32 = 0.75;
const AIM: f32 = 2.3;
const FIRE: f32 = 1.5;
const LANE: f32 = 34.0;

#[derive(Default)]
pub struct War {
    /// Quién pelea por ti: 0 nadie, 1 la azul, 2 la roja.
    pub ally: u8,
    hurt: [f32; 2],
    hulls: Vec<Rc<Hull>>,
    back: Vec<Cruiser>,
    volleys: Vec<Volley>,
    /// Resplandores lejanos: dónde y cuánto les queda.
    glow: Vec<(Vec2, f32)>,
    squad: f32,
    turn: u32,
    kills: u32,
    pub flag: Option<Flagship>,
    /// La insignia aliada, que se asoma para el tiro final (0..1).
    savior: f32,
    done: bool,
    /// Ya se partió la nave que se ve al llegar.
    shown: bool,
}

impl War {
    pub fn debug_end(&mut self) {
        match &mut self.flag {
            Some(f) => f.core = 0.0,
            None => self.kills = 99,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        if let Some(f) = &mut self.flag {
            f.pos *= k;
        }
    }

    /// Lo que necesita el fondo: el resplandor más fuerte y cuánto se asoma el planeta.
    pub fn mood(&self, b: Vec2) -> Vec4 {
        let top = self.glow.iter().max_by(|a, c| a.1.total_cmp(&c.1));
        let (p, k) = top.map_or((Vec2::ZERO, 0.0), |g| (g.0 * b, g.1));
        vec4(p.x, p.y, k * 0.85, -0.10)
    }
}

fn livery(side: usize) -> Theme {
    let ramp = [Ramp::Cyan, Ramp::Red][side];
    Theme {
        ramp,
        hull: pal([21, 31][side]),
        accent: pal(RAMPS[ramp as usize][1]),
    }
}

const NAMES: [&str; 2] = ["LA FLOTA AZUL", "LA FLOTA ROJA"];

impl Game {
    pub fn start_war(&mut self) {
        let seed = self.run.seed ^ (self.rift.count * 7919);
        let mut w = War {
            squad: 0.6,
            ..Default::default()
        };
        for (i, (len, side)) in [(96, 0), (134, 0), (102, 1), (140, 1), (290, 0), (300, 1)]
            .into_iter()
            .enumerate()
        {
            w.hulls.push(Rc::new(hull(len, seed.wrapping_add(i as u32 * 97), side)));
        }
        for (x, y, side, h) in [
            (0.12, 0.17, 0, 1),
            (0.36, 0.34, 0, 0),
            (-0.10, 0.42, 0, 0),
            (0.90, 0.62, 1, 3),
            (0.66, 0.78, 1, 2),
            (1.12, 0.36, 1, 2),
        ] {
            w.back.push(Cruiser {
                at: vec2(x, y),
                v: gen_range(0.006, 0.012) * if side == 0 { 1.0 } else { -1.0 },
                side,
                hull: h,
                fire: gen_range(0.3, 2.5),
                sink: 0.0,
                hits: 0,
            });
        }
        self.rift.war = w;
    }

    /// Una escuadrilla. Las que pelean por ti salen de tu lado de la pantalla.
    fn war_squad(&mut self, side: usize, n: usize) {
        let b = self.bounds;
        let mine = self.rift.war.ally == side as u8 + 1;
        let tier = (self.run.tier() * 0.75).max(1.0);
        let y0 = if self.rift.war.ally == 0 {
            [0.24, 0.76][side]
        } else {
            gen_range(0.2, 0.8)
        };
        for i in 0..n {
            let k = i as f32 - (n as f32 - 1.0) * 0.5;
            let (root, _) = generate(tier, false);
            let y = (b.y * y0 + k * 30.0).clamp(24.0, b.y - 16.0);
            let x = if mine {
                -20.0 - 14.0 * i as f32
            } else {
                b.x + 20.0 + 14.0 * i as f32
            };
            let mut s = Ship::new(root, Class::Common, livery(side), vec2(x, y));
            s.spawn = 0.0;
            s.ang = if mine { 0.0 } else { PI };
            scale_hp(&mut s.root, 1.1 * self.run.edge());
            let at = if mine {
                vec2(b.x * gen_range(0.24, 0.46), y)
            } else {
                vec2(b.x * gen_range(0.60, 0.88), y)
            };
            let mut f = Foe::new(
                s,
                Path::Post {
                    at,
                    stay: gen_range(8.0, 11.0),
                    exit: if mine { vec2(120.0, 0.0) } else { vec2(-70.0, 0.0) },
                    spin: 0.0,
                },
                Role::Grunt,
            );
            f.team = side as u8 + 1;
            self.foes.push(f);
        }
    }

    /// Le hiciste daño a alguien: ya no hay vuelta atrás.
    pub fn war_hurt(&mut self, team: u8, dmg: f32) {
        let w = &mut self.rift.war;
        if team == 0 || w.ally != 0 {
            return;
        }
        let i = team as usize - 1;
        w.hurt[i] += dmg;
        if w.hurt[i] > 7.0 {
            self.choose_side(2 - i as u8);
        }
    }

    fn choose_side(&mut self, ally: u8) {
        self.rift.war.ally = ally;
        let (a, e) = (ally as usize - 1, 2 - ally as usize);
        self.banner(
            format!("{} PELEA POR TI", NAMES[a]),
            format!("{} TE QUIERE MUERTO", NAMES[e]),
            livery(a).ramp,
        );
        self.ebullets.retain(|x| x.team != ally);
        self.snd(Sfx::Power);
        self.shake = self.shake.max(3.0);
        self.rift.war.squad = 0.8;
        for f in self.foes.iter_mut().filter(|f| f.team == ally) {
            self.rings.push(RingFx {
                pos: f.ship.pos,
                r: 4.0,
                speed: 60.0,
                life: 0.5,
                max: 0.5,
                ramp: livery(a).ramp,
            });
            f.fire = 0.4;
        }
    }

    pub fn update_war(&mut self, dt: f32) {
        let t = self.rift.t;
        // al llegar, mientras miras, la batalla de lejos sigue a su paso (y se nota)
        let look = self.gaze.as_ref().map(|g| (g.t, g.k()));
        match look {
            Some((at, k)) => {
                self.war_background(dt * (1.0 + 3.4 * k));
                let w = &mut self.rift.war;
                if at > 2.3 && !w.shown {
                    // una de las grandes se parte delante de ti
                    w.shown = true;
                    let c = &mut w.back[3];
                    c.sink = 0.01;
                    let p = c.at;
                    for _ in 0..5 {
                        let q = p + vec2(gen_range(-0.09, 0.09), gen_range(-0.03, 0.03));
                        w.glow.push((q, gen_range(0.9, 1.6)));
                    }
                    self.shake = self.shake.max(5.0);
                    self.flash = self.flash.max(0.12);
                    self.snd(Sfx::Collapse);
                }
            }
            None => self.war_background(dt),
        }
        let w = &mut self.rift.war;
        if w.ally == 0 && t > 17.0 {
            // no te decidiste: decide el que menos te debe
            let i = if w.hurt[0] >= w.hurt[1] { 0 } else { 1 };
            self.choose_side(2 - i as u8);
        }
        let w = &mut self.rift.war;
        let calm = w.flag.is_some();
        w.squad -= dt;
        if w.squad <= 0.0 && !w.done {
            w.turn += 1;
            w.squad = if calm { 4.6 } else { 2.5 };
            let side = match w.ally {
                0 => w.turn as usize % 2,
                a => {
                    // tres de cada cinco son contra ti
                    let mine = a as usize - 1;
                    if w.turn % 5 < 2 {
                        mine
                    } else {
                        1 - mine
                    }
                }
            };
            let count = self.foes.iter().filter(|f| f.team == side as u8 + 1).count();
            let max = if calm { 3 } else { 6 };
            if count < max {
                self.war_squad(side, if calm { 2 } else { 3 });
            }
        }
        let w = &self.rift.war;
        if w.flag.is_none() && !w.done && w.ally != 0 && (t > 25.0 || w.kills >= 9 && t > 12.0) {
            self.launch_flagship();
        }
        self.update_flagship(dt);
    }

    /// Los de lejos: se mueven, se disparan y a veces una se parte.
    fn war_background(&mut self, dt: f32) {
        let w = &mut self.rift.war;
        for g in w.glow.iter_mut() {
            g.1 -= dt * 2.6;
        }
        w.glow.retain(|g| g.1 > 0.0);
        for v in w.volleys.iter_mut() {
            v.t += dt;
        }
        // lo que llega, estalla
        let landed: Vec<Vec2> = w.volleys.iter().filter(|v| v.t >= 0.60).map(|v| v.b).collect();
        for p in landed {
            w.glow.push((p, gen_range(0.4, 0.7)));
        }
        w.volleys.retain(|v| v.t < 0.60);
        let spots: Vec<(usize, Vec2, bool)> = w.back.iter().map(|c| (c.side, c.at, c.sink > 0.0)).collect();
        let mut shots = Vec::new();
        for (i, c) in w.back.iter_mut().enumerate() {
            c.at.x += c.v * dt;
            if c.sink > 0.0 {
                c.sink += dt;
                c.at.y += dt * 0.012;
                if gen_range(0.0, 1.0) < dt * 7.0 && c.sink < 4.0 {
                    let p = c.at + vec2(gen_range(-0.10, 0.10), gen_range(-0.03, 0.03));
                    w.glow.push((p, gen_range(0.3, 0.8)));
                }
                if c.sink > 7.0 {
                    // llega otra a ocupar su lugar
                    c.sink = 0.0;
                    c.hits = 0;
                    c.at = vec2(if c.side == 0 { -0.24 } else { 1.24 }, gen_range(0.15, 0.85));
                    c.v = 0.05 * if c.side == 0 { 1.0 } else { -1.0 };
                }
                continue;
            }
            c.v *= 1.0 - 0.25 * dt;
            c.v = c.v.abs().max(0.004) * if c.side == 0 { 1.0 } else { -1.0 };
            c.fire -= dt;
            if c.fire <= 0.0 {
                c.fire = gen_range(0.9, 2.6);
                let foes: Vec<usize> = (0..spots.len())
                    .filter(|&k| k != i && spots[k].0 != c.side && !spots[k].2)
                    .collect();
                if !foes.is_empty() {
                    let k = foes[gen_range(0, foes.len())];
                    shots.push((i, k));
                }
            }
        }
        for (i, k) in shots {
            let jit = vec2(gen_range(-0.05, 0.05), gen_range(-0.02, 0.02));
            let (a, z) = (w.back[i].at, w.back[k].at + jit);
            w.volleys.push(Volley {
                a,
                b: z,
                side: w.back[i].side,
                t: 0.0,
            });
            w.back[k].hits += 1;
            if w.back[k].hits > 9 && gen_range(0, 4) == 0 {
                w.back[k].sink = 0.01;
                w.glow.push((z, 1.4));
            }
        }
    }

    // ───────────────────────── la nave insignia ─────────────────────────

    fn launch_flagship(&mut self) {
        let b = self.bounds;
        let w = &mut self.rift.war;
        let side = 2 - w.ally as usize;
        let h = w.hulls[4 + side].clone();
        let grit = (0.62 + 0.24 * self.run.climb()) * self.run.edge();
        // la de papel le saca menos a algo tan grande: que no se vuelva eterno
        let grit = if self.run.form == Form::Paper {
            grit * 0.75
        } else {
            grit
        };
        let guns: Vec<Gun> = h
            .posts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let gen = i / 2 == 1;
                let hp = if gen { 17.0 } else { 9.0 } * grit;
                Gun {
                    off: vec2(-p.x, p.y),
                    hp,
                    max: hp,
                    cd: 1.0 + 0.35 * i as f32,
                    hit: 0.0,
                    gen,
                }
            })
            .collect();
        w.flag = Some(Flagship {
            pos: vec2(b.x + h.size.x * 0.6, b.y * 0.5),
            side,
            guns,
            core: 46.0 * grit,
            max: 46.0 * grit,
            hit: 0.0,
            t: 0.0,
            lance: 5.0,
            doom: -1.0,
            pops: 0.0,
            focus: 0.0,
        });
        self.snd(Sfx::Warning);
        self.snd(Sfx::Charge);
        self.shake = self.shake.max(6.0);
        self.cam.goal = 1.42;
        self.cam.rate = 0.6;
    }

    fn update_flagship(&mut self, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let Some(mut f) = self.rift.war.flag.take() else { return };
        let hull = self.rift.war.hulls[4 + f.side].clone();
        f.t += dt;
        f.hit = (f.hit - dt).max(0.0);
        let here = f.pos.x < b.x * 0.80;
        if f.doom < 0.0 {
            let goal = vec2(
                b.x * 0.735,
                b.y * 0.5 + (player.y - b.y * 0.5) * 0.30 + (f.t * 0.5).sin() * b.y * 0.06,
            );
            if f.t < JUMP {
                // sale de un salto: primero la raya de luz
                for _ in 0..5 {
                    let y = goal.y + gen_range(-0.5, 0.5) * hull.size.y * (f.t / JUMP);
                    self.parts.spark(
                        vec2(b.x + 6.0, y),
                        vec2(-gen_range(500.0, 1100.0), 0.0),
                        gen_range(0.25, 0.6),
                        0.6,
                        if gen_range(0, 3) == 0 { Ramp::Red } else { Ramp::Cyan },
                        2,
                        true,
                    );
                }
                self.shake = self.shake.max(3.0 + 6.0 * f.t / JUMP);
            } else {
                if f.t - dt < JUMP {
                    f.pos = vec2(b.x + hull.size.x * 0.52, goal.y);
                    self.announce("LA NAVE INSIGNIA", "ROMPE SUS DOS GENERADORES", Ramp::Red);
                    self.flash = self.flash.max(0.55);
                    self.shake = self.shake.max(17.0);
                    self.slowmo = self.slowmo.max(0.35);
                    self.push_wave(vec2(b.x * 0.92, goal.y), 3.4, 460.0);
                    self.snd(Sfx::Nova);
                    self.snd(Sfx::Slam);
                }
                // entra a toda velocidad y frena en seco
                let brake = if f.t < JUMP + 0.9 { 5.0f32 } else { 0.9 };
                f.pos += (goal - f.pos) * (1.0 - (-brake * dt).exp());
            }
            for g in f.guns.iter_mut() {
                g.hit = (g.hit - dt).max(0.0);
                if g.hp <= 0.0 || !here {
                    continue;
                }
                g.cd -= dt;
                if g.cd <= 0.0 {
                    let p = f.pos + g.off;
                    if g.gen {
                        g.cd = 4.4;
                        let a0 = gen_range(0.0, TAU);
                        for k in 0..9 {
                            let d = Vec2::from_angle(a0 + k as f32 * TAU / 9.0);
                            self.enemy_shot(p + d * 6.0, d * 44.0 * bs, ShotKind::Orb);
                        }
                    } else {
                        g.cd = 2.7;
                        let d = dir_or(player - p, Vec2::NEG_X);
                        for a in [-0.11, 0.11] {
                            self.enemy_shot(p + d * 9.0, rot(d, a) * 74.0 * bs, ShotKind::Dot);
                        }
                    }
                }
            }
            // el cañón de la proa
            f.lance -= dt;
            if f.lance <= 0.0 && here {
                f.lance = 6.6;
                let nose = f.pos + vec2(-hull.size.x * 0.5, 0.0);
                for (k, dy) in [0.0f32, -13.0, 13.0].into_iter().enumerate() {
                    self.beams.push(Beam {
                        a: nose + vec2(20.0, dy * 0.4),
                        b: vec2(-10.0, nose.y + dy * 2.2),
                        warn: 1.35 + 0.18 * k as f32,
                        life: 0.7,
                        width: if k == 0 { 6.0 } else { 3.0 },
                        ramp: livery(f.side).ramp,
                        vel: Vec2::ZERO,
                        gene: 0,
                    });
                }
                self.snd(Sfx::LanceWarn);
            }
            // los tuyos también le pegan
            let ally = self.rift.war.ally;
            // Si la batalla se alarga, tu flota concentra el fuego en lo que le falte: primero los
            // generadores, después el núcleo. Qué tan rápido cae lo decides tú; que no sea eterno,
            // ellos.
            let late = f.t > FOCUS_AT;
            if late && here && ally != 0 {
                f.focus -= dt;
                if f.focus <= 0.0 {
                    f.focus = FOCUS_EVERY;
                    let at = f
                        .guns
                        .iter()
                        .find(|g| g.gen && g.hp > 0.0)
                        .map(|g| f.pos + g.off)
                        .unwrap_or_else(|| core_at(&f, &hull));
                    for k in 0..2 {
                        let from = vec2(-8.0 - 16.0 * k as f32, at.y + gen_range(-28.0, 28.0));
                        let v = dir_or(at - from, Vec2::X) * 330.0;
                        self.team_shot(from, v, ShotKind::Dot, ally);
                    }
                }
            }
            let mut chip = 0.0;
            self.ebullets.retain(|e| {
                let hit = e.team == ally && ally != 0 && hull.inside(vec2(-(e.pos.x - f.pos.x), e.pos.y - f.pos.y));
                if hit {
                    chip += CHIP;
                }
                !hit
            });
            if chip > 0.0 {
                // (a una insignia más dura le pegan igual de fuerte en proporción)
                let chip = chip * (f.max / 46.0 / 0.62).max(1.0);
                let n = f.guns.iter().filter(|g| g.hp > 0.0).count();
                let pick = if late {
                    f.guns.iter().position(|g| g.gen && g.hp > 0.0)
                } else {
                    None
                }
                .or_else(|| {
                    let k = gen_range(0, n.max(1));
                    f.guns
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| g.hp > 0.0)
                        .nth(k)
                        .map(|(i, _)| i)
                });
                if let Some(i) = pick {
                    let g = &mut f.guns[i];
                    g.hp -= chip;
                    g.hit = 0.06;
                    if g.hp <= 0.0 {
                        let (q, gen) = (f.pos + g.off, g.gen);
                        let open = gen && !f.guns.iter().any(|g| g.gen && g.hp > 0.0);
                        self.war_gun_fell(q, gen, open, f.pos);
                    }
                } else if !f.guns.iter().any(|g| g.gen && g.hp > 0.0) {
                    // ya sin escudo (y sin cañones), todo le llega al núcleo
                    f.core -= chip * if f.t > 70.0 { 1.2 } else { 0.5 };
                    f.hit = 0.06;
                }
                // ya sin escudo, lo de tu flota también le llega al núcleo: la batalla no se queda
                // esperándote para siempre
                if pick.is_some() && !f.guns.iter().any(|g| g.gen && g.hp > 0.0) {
                    f.core -= chip * if f.t > 70.0 { 1.2 } else { 0.5 };
                }
            }
            if f.core <= 0.0 {
                f.doom = 0.0;
                self.rift.war.done = true;
                self.beams.clear();
                self.ebullets.clear();
                self.banner(
                    "¡QUÍTATE DE LA LÍNEA!",
                    "LO QUE SIGUE NO DISTINGUE",
                    livery(1 - f.side).ramp,
                );
                self.snd(Sfx::Fuse);
                self.slowmo = self.slowmo.max(0.5);
                self.shake = self.shake.max(9.0);
            }
        } else {
            let was = f.doom;
            f.doom += dt;
            self.rift.war.savior = (self.rift.war.savior + dt / 1.4).min(1.0);
            f.pops -= dt;
            let cut = AIM + 0.45;
            if f.pops <= 0.0 && f.doom < AIM + FIRE + 4.0 {
                f.pops = if f.doom < AIM { 0.22 } else { 0.07 };
                let q = vec2(gen_range(-0.46, 0.46) * hull.size.x, gen_range(-0.2, 0.2) * hull.size.y);
                let p = f.pos + q + self.halves(&f, q.x > 0.0);
                self.boom(
                    p,
                    gen_range(5.0, 11.0),
                    if gen_range(0, 3) == 0 { Ramp::Gold } else { Ramp::Fire },
                );
            }
            if f.doom < AIM {
                self.lanes = vec![(f.pos.y, LANE)];
            } else if was < AIM {
                self.lanes.clear();
                self.flash = 0.8;
                self.shake = 16.0;
                self.snd(Sfx::Nova);
                self.push_wave(vec2(0.0, f.pos.y), 3.0, 500.0);
                self.cam.goal = 1.62;
                self.cam.rate = 0.7;
            }
            let firing = f.doom > AIM && f.doom < AIM + FIRE;
            if firing {
                self.shake = self.shake.max(6.0);
                let y = f.pos.y;
                if (player.y - y).abs() < LANE * 0.5 {
                    self.hurt_by(Blow::Beam);
                }
                self.ebullets.retain(|e| (e.pos.y - y).abs() > LANE * 0.5);
                for q in self.foes.iter_mut() {
                    if (q.ship.pos.y - y).abs() < LANE * 0.5 + 6.0 {
                        q.ship.dead = true;
                    }
                }
            }
            if was < cut && f.doom >= cut {
                self.fx.boss_down(f.pos);
                for k in 0..14 {
                    let q = vec2(gen_range(-0.4, 0.4) * hull.size.x, gen_range(-14.0, 14.0));
                    self.boom(f.pos + q, 9.0 + k as f32 * 0.6, Ramp::Gold);
                }
                self.log(crate::retrato::Mark::Boss);
                let a = self.rift.war.ally as usize - 1;
                self.banner(format!("GANÓ {}", NAMES[a]), "AQUÍ TE VAN A RECORDAR", livery(a).ramp);
                self.snd(Sfx::Victory);
                for q in self.foes.iter_mut() {
                    q.path = Path::Leave {
                        vel: vec2(if q.team as usize == a + 1 { 130.0 } else { -110.0 }, 0.0),
                    };
                }
            }
            if f.doom > AIM + FIRE + 4.2 {
                self.rift.war.flag = Some(f);
                self.close_rift(true);
                return;
            }
        }
        self.rift.war.flag = Some(f);
    }

    /// Cuánto se ha separado cada mitad.
    fn halves(&self, f: &Flagship, stern: bool) -> Vec2 {
        let k = (f.doom - AIM - 0.45).max(0.0);
        let k = k * (1.0 + 0.25 * k);
        if stern {
            vec2(9.0, 6.0) * k
        } else {
            vec2(-11.0, -7.0) * k
        }
    }

    pub fn war_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(mut f) = self.rift.war.flag.take() else {
            return false;
        };
        let hull = self.rift.war.hulls[4 + f.side].clone();
        let mut hit = false;
        if f.doom < 0.0 {
            let mut fell = None;
            for g in f.guns.iter_mut().filter(|g| g.hp > 0.0) {
                if (f.pos + g.off).distance(p) < if g.gen { 9.0 } else { 7.0 } + r {
                    g.hp -= dmg;
                    g.hit = 0.06;
                    hit = true;
                    if g.hp <= 0.0 {
                        fell = Some((f.pos + g.off, g.gen));
                    }
                    break;
                }
            }
            if let Some((q, gen)) = fell {
                let open = gen && !f.guns.iter().any(|g| g.gen && g.hp > 0.0);
                self.war_gun_fell(q, gen, open, f.pos);
            }
            if !hit {
                let shield = f.guns.iter().any(|g| g.gen && g.hp > 0.0);
                let c = core_at(&f, &hull);
                if c.distance(p) < 15.0 + r {
                    hit = true;
                    if !shield {
                        f.core -= dmg;
                    }
                    f.hit = 0.06;
                }
            }
            // las balas vuelan por encima de la cubierta: el casco solo se traga las que ya
            // pasaron de largo
            let past = p.x > f.pos.x + hull.size.x * 0.12;
            if !hit && past && hull.inside(vec2(-(p.x - f.pos.x), p.y - f.pos.y)) {
                hit = true;
                self.parts.burst(p, Ramp::Steel, 2, 40.0, 0.2);
            }
        }
        self.rift.war.flag = Some(f);
        hit
    }

    /// Se rompió un cañón o un generador de la insignia (en `q`); con `open`, era el último
    /// generador y el núcleo queda al aire.
    fn war_gun_fell(&mut self, q: Vec2, gen: bool, open: bool, ship: Vec2) {
        self.boom(q, if gen { 12.0 } else { 8.0 }, Ramp::Fire);
        self.spawn_gems(q, 5);
        self.shake = self.shake.max(4.0);
        self.add_score(400, q, false);
        if open {
            self.banner("SIN ESCUDO", "EL NÚCLEO ESTÁ AL AIRE", Ramp::Gold);
            self.snd(Sfx::ShieldBreak);
            self.push_wave(ship, 2.4, 380.0);
            self.shake = self.shake.max(7.0);
        }
    }

    pub fn war_touch(&self, p: Vec2) -> Option<Blow> {
        let f = self.rift.war.flag.as_ref()?;
        let h = &self.rift.war.hulls[4 + f.side];
        (f.doom < AIM && h.inside(vec2(-(p.x - f.pos.x), p.y - f.pos.y))).then_some(Blow::Crash)
    }

    pub fn war_targets(&self, v: &mut Vec<Vec2>) {
        let Some(f) = &self.rift.war.flag else { return };
        if f.doom >= 0.0 {
            return;
        }
        let shield = f.guns.iter().any(|g| g.gen && g.hp > 0.0);
        v.extend(f.guns.iter().filter(|g| g.hp > 0.0).map(|g| f.pos + g.off));
        if !shield {
            v.push(core_at(f, &self.rift.war.hulls[4 + f.side]));
        }
    }

    pub fn war_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let Some(f) = &self.rift.war.flag else { return };
        let mut at: Vec<Vec2> = f.guns.iter().filter(|g| g.hp > 0.0).map(|g| f.pos + g.off).collect();
        at.push(core_at(f, &self.rift.war.hulls[4 + f.side]));
        for q in at {
            let d = q.distance(c);
            if d >= r0 && d < r1 {
                self.war_hit(q, 1.0, 14.0);
            }
        }
    }

    /// Cayó un caza de alguna flota.
    pub fn war_kill(&mut self, team: u8) {
        let w = &mut self.rift.war;
        if team != 0 && team != w.ally {
            w.kills += 1;
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_war_back(&self) {
        let b = self.bounds;
        let w = &self.rift.war;
        let t = self.time;
        for c in &w.back {
            let p = c.at * b;
            if !self.rift_side(p.x) {
                continue;
            }
            let h = &w.hulls[c.hull];
            let dir = if c.side == 0 { 1.0 } else { -1.0 };
            if c.sink > 0.0 {
                let a = (1.0 - (c.sink - 4.5) / 2.5).clamp(0.0, 1.0);
                let tint = Color::new(0.46, 0.36, 0.46, a);
                let k = c.sink * 3.0;
                h.draw(
                    p + vec2(-k, k * 0.4),
                    dir,
                    (0.0, 0.48),
                    0.03 * c.sink * dir,
                    tint,
                    0.25 * a,
                );
                h.draw(
                    p + vec2(k, k * 0.8),
                    dir,
                    (0.48, 1.0),
                    -0.04 * c.sink * dir,
                    tint,
                    0.25 * a,
                );
            } else {
                h.draw(p, dir, (0.0, 1.0), 0.0, Color::new(0.40, 0.44, 0.60, 1.0), 0.62);
            }
        }
        for v in &w.volleys {
            let (a, z) = (v.a * b, v.b * b);
            if !self.rift_side(a.x.min(z.x)) || !self.rift_side(a.x.max(z.x)) {
                continue;
            }
            // andanadas: tres pares de trazos cortos, uno detrás del otro
            let d = dir_or(z - a, Vec2::X);
            let len = a.distance(z);
            let up = rot(d, PI * 0.5) * 2.0;
            let c = pal([17, 8][v.side]);
            for k in 0..3 {
                let u = (v.t - 0.09 * k as f32) / 0.42;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let q = a + d * len * u;
                for s in [-1.0f32, 1.0] {
                    line(q - d * 9.0 + up * s, q + up * s, 1.0, c);
                    line(q - d * 3.0 + up * s, q + up * s, 1.0, pal([19, 11][v.side]));
                }
            }
        }
        for (p, k) in &w.glow {
            let q = *p * b;
            if self.rift_side(q.x) {
                disc(q, 2.0 + 5.0 * k, alpha(pal(9), 0.45 * k.min(1.0)));
                disc(q, 1.0 + 2.5 * k, alpha(pal(11), 0.9 * k.min(1.0)));
            }
        }
        let _ = t;
    }

    pub fn draw_war(&self) {
        let b = self.bounds;
        let w = &self.rift.war;
        let t = self.time;
        // la insignia de tu flota se asoma para el tiro final
        if w.savior > 0.0 && self.rift.phase != Phase::Close {
            let a = w.ally as usize - 1;
            let h = &w.hulls[4 + a];
            let y = w.flag.as_ref().map_or(b.y * 0.5, |f| f.pos.y);
            let k = 1.0 - (1.0 - w.savior).powi(3);
            let p = vec2(-h.size.x * 0.62 + k * h.size.x * 0.42, y);
            h.draw(
                p + vec2(6.0, 12.0),
                1.0,
                (0.0, 1.0),
                0.0,
                Color::new(0.0, 0.0, 0.0, 0.4),
                0.0,
            );
            h.draw(p, 1.0, (0.0, 1.0), 0.0, WHITE, 1.0);
        }
        let Some(f) = &w.flag else { return };
        let h = &w.hulls[4 + f.side];
        if f.doom < AIM + 0.45 {
            let q = f.pos + if f.doom >= 0.0 { rand_dir() * 1.5 } else { Vec2::ZERO };
            h.draw(
                q + vec2(8.0, 14.0),
                -1.0,
                (0.0, 1.0),
                0.0,
                Color::new(0.0, 0.0, 0.0, 0.45),
                0.0,
            );
            h.draw(q, -1.0, (0.0, 1.0), 0.0, WHITE, 1.0);
            for g in &f.guns {
                let p = q + g.off;
                if g.hp <= 0.0 {
                    disc(p, 5.0, pal(25));
                    disc(
                        p + vec2(1.0, 0.0),
                        3.0,
                        if (t * 7.0 + p.x).fract() < 0.4 { pal(9) } else { pal(7) },
                    );
                    continue;
                }
                if g.gen {
                    let r = 8.0 + (t * 5.0 + p.y).sin();
                    disc(p, 9.0, pal(25));
                    disc(p, 7.0, if g.hit > 0.0 { WHITE } else { pal(22) });
                    disc(p, 4.0, if (t * 6.0).fract() < 0.5 { pal(18) } else { pal(19) });
                    ring(p, r, alpha(pal(18), 0.7));
                    let k = g.hp / g.max;
                    draw_rectangle(p.x.floor() - 7.0, p.y.floor() - 13.0, 15.0, 2.0, pal(25));
                    draw_rectangle(p.x.floor() - 7.0, p.y.floor() - 13.0, (15.0 * k).round(), 2.0, pal(18));
                } else {
                    let aim = (self.player - p).to_angle();
                    draw_turret(p, aim, f.side, g.hit > 0.0, false);
                }
            }
            // el núcleo, en el puente
            let c = core_at(f, h) + (q - f.pos);
            let shield = f.guns.iter().any(|g| g.gen && g.hp > 0.0);
            let beat = 1.0 + 0.12 * (t * 9.0).sin();
            disc(c, 13.0, pal(25));
            disc(c, 11.0 * beat, if f.hit > 0.0 && !shield { WHITE } else { pal(7) });
            disc(c, 7.5 * beat, pal(9));
            disc(c, 4.0 * beat, pal(11));
            if shield {
                for k in 0..2 {
                    ring(
                        c,
                        16.0 + 2.0 * k as f32 + (t * 4.0).sin(),
                        alpha(pal(18), 0.8 - 0.3 * k as f32),
                    );
                }
                for g in f.guns.iter().filter(|g| g.gen && g.hp > 0.0) {
                    crate::dibujo::dashed(q + g.off, c, 3.0, -t * 40.0, alpha(pal(18), 0.7));
                }
            } else {
                let r = 17.0 + 3.0 * (t * 8.0).sin();
                ring(c, r, alpha(pal(10), 0.8));
            }
        } else {
            let (s, p) = (self.halves(f, true), self.halves(f, false));
            let k = f.doom - AIM - 0.45;
            let hot = (1.0 - k * 0.16).max(0.3);
            let tint = Color::new(hot, hot * 0.8, hot * 0.8, 1.0);
            h.draw(f.pos + s, -1.0, (0.0, 0.52), 0.05 * k, tint, 0.8 - 0.2 * k);
            h.draw(f.pos + p, -1.0, (0.52, 1.0), -0.06 * k, tint, 0.8 - 0.2 * k);
        }
        // el rayo
        if f.doom > AIM && f.doom < AIM + FIRE {
            let k = ((f.doom - AIM) * 9.0).min(1.0) * ((AIM + FIRE - f.doom) * 4.0).min(1.0);
            let y = f.pos.y;
            let a = w.ally as usize - 1;
            let c = ramp_color(livery(a).ramp, 0.8);
            for (r, col) in [
                (LANE * 0.62, alpha(c, 0.30)),
                (LANE * 0.48, alpha(c, 0.65)),
                (LANE * 0.32, alpha(ramp_color(livery(a).ramp, 1.0), 0.9)),
                (LANE * 0.17, WHITE),
            ] {
                let r = r * k * (1.0 + 0.08 * (t * 60.0).sin());
                draw_rectangle(-10.0, (y - r).floor(), b.x + 20.0, (r * 2.0).ceil(), col);
            }
            for i in 0..26 {
                let u = ((i * 37 % 101) as f32 / 101.0 + t * 3.0).fract();
                let dy = ((i * 53 % 97) as f32 / 97.0 - 0.5) * LANE * 1.2;
                draw_rectangle((u * b.x).floor(), (y + dy).floor(), 9.0, 1.0, WHITE);
            }
        }
    }

    pub fn war_lights(&self, v: &mut Vec<Light>) {
        let Some(f) = &self.rift.war.flag else { return };
        v.push(Light {
            pos: core_at(f, &self.rift.war.hulls[4 + f.side]),
            z: 20.0,
            radius: 120.0,
            color: vec3(1.0, 0.5, 0.2),
            intensity: 1.2,
        });
    }

    /// Lo que le queda a la nave insignia (para la barra).
    pub fn war_bar(&self) -> Option<(f32, f32)> {
        let f = self.rift.war.flag.as_ref().filter(|f| f.doom < 0.0)?;
        let g: f32 = f.guns.iter().filter(|g| g.gen).map(|g| g.hp.max(0.0)).sum();
        let m: f32 = f.guns.iter().filter(|g| g.gen).map(|g| g.max).sum();
        Some((g + f.core.max(0.0), m + f.max))
    }
}

/// El núcleo va en el puente, un poco hacia la popa.
fn core_at(f: &Flagship, h: &Hull) -> Vec2 {
    f.pos + vec2(h.size.x * 0.02, 0.0)
}
