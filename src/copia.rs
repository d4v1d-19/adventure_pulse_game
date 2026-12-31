//! Tu definitiva, en manos de tu reverso.
//!
//! Son las mismas diez de `definitivas.rs`, pero al revés: avisan antes, se pueden esquivar y le
//! pegan a una sola nave. La tuya.

use crate::corazon::Ripple;
use crate::criaturas::Pose;
use crate::definitivas::{draw_vines, grow_vine, Ult, Vine};
use crate::dibujo::{dashed, disc, line, ring};
use crate::dragon::Dragon;
use crate::flaqueza::Blow;
use crate::flota::{paint_ship, Form, FORMS};
use crate::gfx::*;
use crate::hidra::Pack;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::volkan::Friend;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

struct Ghost {
    form: Form,
    pos: Vec2,
    slot: Vec2,
    fire: f32,
}

enum Data {
    Plain,
    Heads(Box<Pack>),
    Dragon(Box<Dragon>),
    Lava(Box<Friend>),
    Vines(Vec<Vine>),
    Rings(Vec<Ripple>),
    Hole(Vec2, f32),
    /// Agujas detenidas alrededor de ti: (dónde, hacia dónde).
    Frost(Vec<(Vec2, Vec2)>),
    Army(Vec<Ghost>),
}

pub struct Copia {
    pub ult: Ult,
    t: f32,
    len: f32,
    /// Hacia dónde apunta, si apunta.
    face: f32,
    data: Data,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lo que avisa el reflector antes de quemar, y qué tan abierto es.
const GLARE_WARN: f32 = 1.2;
const GLARE_HALF: f32 = 0.15;
/// Momentos en que se detiene el tiempo.
const FROST: [f32; 2] = [0.7, 3.5];
/// Lo que quedas detenido, y cuándo se sueltan las agujas.
const HOLD: f32 = 0.85;
const LOOSE: f32 = 1.25;

impl Copia {
    pub fn rescale(&mut self, k: Vec2) {
        match &mut self.data {
            Data::Heads(h) => h.rescale(k),
            Data::Dragon(d) => d.rescale(k),
            Data::Lava(v) => v.rescale(k),
            Data::Vines(v) => v.iter_mut().for_each(|x| x.rescale(k)),
            Data::Rings(v) => {
                for r in v.iter_mut() {
                    r.c *= k;
                    r.r *= k.x;
                }
            }
            Data::Hole(c, _) => *c *= k,
            Data::Frost(v) => v.iter_mut().for_each(|x| x.0 *= k),
            Data::Army(v) => v.iter_mut().for_each(|x| x.pos *= k),
            Data::Plain => {}
        }
    }

    /// Cuánto crece él, si lo que copió fue la NAVE COLOSAL.
    pub fn grow(&self) -> f32 {
        if self.ult == Ult::Giant {
            1.0 + 0.75 * ease(0.2, 0.9, self.t) * ease(0.0, 0.6, self.len - self.t)
        } else {
            1.0
        }
    }

    fn burning(&self) -> bool {
        self.ult == Ult::Glare && self.t > GLARE_WARN && self.len - self.t > 0.25
    }

    pub fn risk(&self, p: Vec2, at: Vec2) -> f32 {
        match &self.data {
            Data::Rings(v) => v.iter().filter(|r| r.hits(p)).count() as f32 * 6.0,
            Data::Hole(c, r) => (1.0 - (p.distance(*c) - r) / 60.0).clamp(0.0, 1.0) * 6.0,
            _ if self.ult == Ult::Glare => {
                let v = rot(p - at, -self.face);
                let off = v.y.atan2(v.x).abs();
                (1.0 - (off - GLARE_HALF) / 0.12).clamp(0.0, 1.0) * 6.0
            }
            _ => 0.0,
        }
    }
}

impl Game {
    pub fn copy_ult(&mut self, u: Ult, at: Vec2, side: f32) -> Copia {
        let b = self.bounds;
        let p = self.player;
        // `right`: mira hacia la derecha, porque está detrás de ti
        let right = side < 0.0;
        let data = match u {
            Ult::Hydra => Data::Heads(Box::new(Pack::new(right, true))),
            Ult::Dragon => Data::Dragon(Box::new(Dragon::ally(b, right))),
            Ult::Lava => Data::Lava(Box::new(Friend::new(b, right, true))),
            Ult::Thorns => {
                let n = 7;
                Data::Vines(
                    (0..n)
                        .map(|i| {
                            let up = i % 2 == 0;
                            // del lado donde estás tú, alternando techo y suelo
                            let u = (i as f32 + 0.5) / n as f32;
                            let x = if right { 1.0 - 0.56 * u } else { 0.56 * u } * b.x;
                            let from = vec2(x, if up { -12.0 } else { b.y + 12.0 });
                            let deep = gen_range(0.54, 0.68);
                            let to = vec2(x + gen_range(-14.0, 14.0), b.y * if up { deep } else { 1.0 - deep });
                            Vine::new(from, to, 0.95 + 0.34 * i as f32)
                        })
                        .collect(),
                )
            }
            Ult::Nova => Data::Rings(Vec::new()),
            Ult::Hole => Data::Hole(b * vec2(0.5 - 0.06 * side, 0.5), 0.0),
            Ult::Still => Data::Frost(Vec::new()),
            Ult::Army => Data::Army(
                [(30.0, -0.36), (30.0, 0.36), (64.0, -0.20), (64.0, 0.20)]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (x, y))| Ghost {
                        // cuatro de las que no traes tú
                        form: FORMS
                            .into_iter()
                            .filter(|f| *f != self.run.form && *f != Form::Own)
                            .nth(i)
                            .unwrap_or(Form::Own),
                        pos: at,
                        slot: vec2(x, y),
                        fire: 1.1 + 0.34 * i as f32,
                    })
                    .collect(),
            ),
            Ult::Glare | Ult::Giant => Data::Plain,
        };
        let len = match u {
            Ult::Glare => 5.4,
            Ult::Hydra => 7.5,
            Ult::Dragon => 6.5,
            Ult::Lava => 6.0,
            Ult::Thorns => 6.4,
            Ult::Nova => 4.6,
            Ult::Hole => 5.6,
            Ult::Still => 6.2,
            Ult::Army => 6.4,
            Ult::Giant => 6.4,
        };
        // el mismo corte que el tuyo, con su cara
        self.cut_foe = Some(u);
        self.cut = crate::definitivas::CUT;
        self.snd(Sfx::Ult);
        self.shake = self.shake.max(7.0);
        self.push_wave(at, 3.0, 420.0);
        self.note(&format!("reverso copia {u:?}"));
        let to = (p - at).to_angle();
        Copia {
            ult: u,
            t: 0.0,
            len,
            face: to + [0.55, -0.55][gen_range(0, 2)],
            data,
        }
    }

    /// Un cuadro de la copia. `at`: dónde está él. Devuelve si sigue.
    pub fn run_copy(&mut self, c: &mut Copia, at: Vec2, side: f32, dt: f32) -> bool {
        let was = c.t;
        c.t += dt;
        let t = c.t;
        let b = self.bounds;
        let p = self.player;
        let bs = self.bspeed();
        let left = c.len - t;
        let mark = |x: f32| t >= x && was < x;
        let every = |gap: f32| (t / gap).floor() > (was / gap).floor();
        let burns = c.burning();
        let ahead = vec2(-side, 0.0);
        match (&mut c.data, c.ult) {
            (_, Ult::Glare) => {
                let want = (p - at).to_angle();
                let off = (want - c.face + PI).rem_euclid(TAU) - PI;
                let v = if burns { 0.27 } else { 0.10 };
                c.face += off.clamp(-v * dt, v * dt);
                if mark(GLARE_WARN) {
                    self.snd(Sfx::Flood);
                    self.flash = self.flash.max(0.3);
                }
                if burns {
                    self.shake = self.shake.max(3.0);
                    if off.abs() < GLARE_HALF {
                        self.hurt_by(Blow::Beam);
                    }
                    let (f, src) = (c.face, at);
                    self.bullets
                        .retain(|x| (rot(x.pos - src, -f)).to_angle().abs() > GLARE_HALF);
                }
            }
            (Data::Heads(h), _) => {
                let beat = every(0.1);
                self.update_pack(h, dt, left, 0.0, beat);
            }
            (Data::Dragon(d), _) => {
                // baja y sube por tu lado, y regresa
                let u = t / c.len;
                let go = if u < 0.5 {
                    1.06 - 1.12 * u / 0.5
                } else {
                    -0.06 + 1.3 * (u - 0.5) / 0.5
                };
                let x = if side > 0.0 { go } else { 1.0 - go } * b.x;
                let goal = vec2(x, b.y * (0.5 + 0.38 * (t * 1.9).sin()));
                self.lead_dragon(d, goal, 250.0, dt);
                for s in d.spots() {
                    self.hazards.push(Hazard {
                        a: s,
                        b: s,
                        r: 10.0,
                        trap: Trap::Rock,
                        blow: Blow::Crash,
                        dmg: 2.0,
                    });
                }
                if every(0.9) {
                    let q = d.spots()[0];
                    self.show(q, gen_range(0, 6) as u8, [Ramp::Red, Ramp::Magenta][gen_range(0, 2)]);
                    self.shot_ring(q, 8, 56.0, ShotKind::Dot);
                }
            }
            (Data::Lava(v), _) => {
                if let Some((a, z)) = self.back_you_up(v, dt, left, Some(p)) {
                    self.hazards.push(Hazard {
                        a,
                        b: z,
                        r: 17.0,
                        trap: Trap::Plasma,
                        blow: Blow::Fire,
                        dmg: 3.0,
                    });
                    self.shake = self.shake.max(3.0);
                }
            }
            (Data::Vines(v), _) => {
                for x in v.iter_mut() {
                    x.wait -= dt;
                    let on = x.wait <= 0.0 && left > 0.7;
                    if x.wait <= 0.0 && x.wait + dt > 0.0 {
                        self.snd(Sfx::Whoosh);
                    }
                    x.grown += ((if on { 1.0 } else { 0.0 }) - x.grown).clamp(-2.6 * dt, 5.0 * dt);
                    grow_vine(x, self.time);
                    let n = (x.pts.len() as f32 * x.grown) as usize;
                    for w in x.pts[..n].windows(2) {
                        self.hazards.push(Hazard {
                            a: w[0].truncate(),
                            b: w[1].truncate(),
                            r: 5.5,
                            trap: Trap::Plasma,
                            blow: Blow::Crash,
                            dmg: 1.5,
                        });
                    }
                }
            }
            (Data::Rings(v), _) => {
                for k in 0..3 {
                    if mark(0.7 + 0.95 * k as f32) {
                        let a = (p - at).to_angle();
                        let gap = v
                            .last()
                            .map_or(a + 0.25, |r| r.gap + if k % 2 == 0 { 0.26 } else { -0.26 });
                        v.push(Ripple {
                            c: at,
                            r: 12.0,
                            v: 178.0 * bs.powf(0.6),
                            gap,
                            half: 0.21,
                            hue: 0.0,
                        });
                        self.snd(Sfx::Shell);
                        self.push_wave(at, 3.0, 420.0);
                        self.shake = self.shake.max(8.0);
                    }
                }
                for r in v.iter_mut() {
                    r.r += r.v * dt;
                }
                if v.iter().any(|r| r.hits(p)) {
                    self.hurt_by(Blow::Fire);
                }
            }
            (Data::Hole(q, r), _) => {
                let on = ease(0.5, 1.2, t) * ease(0.0, 0.4, left);
                *r = 21.0 * on;
                let (q, r) = (*q, *r);
                let d = q - p;
                let l = d.length().max(20.0);
                // jala fuerte, pero si te alejas te vas
                self.player += d / l * (6800.0 / (l + 26.0)).min(98.0) * on * dt;
                self.bullets.retain_mut(|x| {
                    let d = q - x.pos;
                    let l = d.length().max(6.0);
                    x.vel += d / l * (46000.0 / (l + 40.0)) * on * dt;
                    l > r + 2.0
                });
                if on > 0.4 {
                    self.hazards.push(Hazard {
                        a: q,
                        b: q,
                        r: r + 3.0,
                        trap: Trap::Pit,
                        blow: Blow::Crash,
                        dmg: 4.0,
                    });
                }
                if on > 0.5 && every(0.62) {
                    // lo que se tragó lo escupe girando
                    for k in 0..5 {
                        let a = t * 1.9 + k as f32 * TAU / 5.0;
                        let d = Vec2::from_angle(a);
                        self.enemy_shot(q + d * (r + 8.0), d * 74.0 * bs, ShotKind::Orb);
                    }
                }
            }
            (Data::Frost(v), _) => {
                for at0 in FROST {
                    if mark(at0) {
                        self.held = HOLD;
                        self.invuln = self.invuln.max(HOLD + 0.05);
                        self.snd(Sfx::Collapse);
                        self.flash = self.flash.max(0.25);
                        // un corro de agujas con una salida
                        let gap = gen_range(0.0, TAU);
                        let n = 26;
                        *v = (0..n)
                            .map(|k| k as f32 * TAU / n as f32)
                            .filter(|a| ((a - gap + PI).rem_euclid(TAU) - PI).abs() > 0.55)
                            .map(|a| {
                                let d = Vec2::from_angle(a);
                                (p + d * gen_range(74.0, 92.0), -d)
                            })
                            .collect();
                    }
                    if mark(at0 + LOOSE) {
                        self.snd(Sfx::LanceFire);
                        for (q, d) in std::mem::take(v) {
                            self.enemy_shot(q, d * 92.0 * bs, ShotKind::Needle);
                        }
                    }
                }
            }
            (Data::Army(v), _) => {
                for (i, x) in v.iter_mut().enumerate() {
                    let goal = vec2(at.x + side * (x.slot.x - 30.0), b.y * (0.5 + x.slot.y))
                        + vec2(0.0, 9.0 * (t * 1.6 + i as f32).sin());
                    x.pos += (goal - x.pos) * (1.0 - (-5.0 * dt).exp());
                    x.fire -= dt;
                    if x.fire <= 0.0 && left > 0.8 {
                        x.fire = 1.36;
                        let d = dir_or(p - x.pos, ahead);
                        for k in 0..3 {
                            self.enemy_shot(
                                x.pos + ahead * 14.0,
                                rot(d, (k as f32 - 1.0) * 0.16) * 112.0 * bs,
                                ShotKind::Needle,
                            );
                        }
                        self.snd(Sfx::Shoot);
                    }
                }
            }
            (_, Ult::Giant) if t > 1.0 && left > 0.8 && every(0.62) => {
                // cuatro cañonazos en fila: por en medio cabes
                let g = 3.3 * 1.75;
                for o in [-13.0f32, -7.0, 7.0, 13.0] {
                    let q = at + vec2(-side * 40.0, o * g);
                    self.enemy_shot(q, ahead * 158.0 * bs, ShotKind::Shell);
                    self.parts.burst(q, Ramp::Magenta, 8, 120.0, 0.25);
                }
                self.snd(Sfx::Lance);
                self.shake = self.shake.max(3.0);
            }
            _ => {}
        }
        t < c.len
    }

    pub fn draw_copy(&self, c: &Copia, at: Vec2, side: f32, mats: &Mats) {
        let b = self.bounds;
        let time = self.time;
        let big = &mats.beasts;
        let left = c.len - c.t;
        match &c.data {
            Data::Heads(h) => self.draw_pack(h, mats),
            Data::Dragon(d) => self.draw_dragon(d, mats),
            Data::Lava(v) => self.draw_backup(v, mats),
            Data::Vines(v) => {
                for x in v.iter().filter(|x| x.wait > 0.0) {
                    if (time * 12.0).fract() < 0.6 {
                        dashed(x.from, x.to, 4.0, time * 40.0, alpha(pal(12), 0.75));
                    }
                    ring(x.to, 6.0 + 12.0 * x.wait.min(1.0), alpha(pal(12), 0.8));
                }
                draw_vines(v, 1.0, time, mats);
            }
            Data::Rings(v) => {
                for r in v.iter().filter(|r| r.r < b.length()) {
                    r.draw(b, time, mats);
                }
                if c.t < 0.7 {
                    ring(at, 90.0 * (1.0 - c.t / 0.7) + 12.0, pal(9));
                }
            }
            Data::Hole(q, r) => {
                let half = vec2(r * 3.6, r * 3.0).ceil() + 6.0;
                let mut z = Pose::new(half * 2.0, half, time);
                z.p[0] = vec4(r.max(1.0), 0.22, 0.45, 1.0);
                big.draw(&big.pit, *q, &z);
                for k in 0..3 {
                    let f = (time * 0.9 + k as f32 / 3.0).fract();
                    ring(*q, 26.0 + 110.0 * (1.0 - f), alpha(pal(28), 0.5 * f));
                }
            }
            Data::Frost(v) => {
                let cold = FROST
                    .iter()
                    .map(|x| ease(x - 0.25, *x, c.t) * (1.0 - ease(x + LOOSE - 0.1, x + LOOSE + 0.3, c.t)))
                    .fold(0.0, f32::max);
                if cold > 0.02 {
                    draw_rectangle(
                        -4.0,
                        -4.0,
                        b.x + 8.0,
                        b.y + 8.0,
                        Color::new(0.30, 0.04, 0.14, 0.34 * cold),
                    );
                    let p = self.player;
                    for k in 0..48 {
                        let d = Vec2::from_angle(k as f32 / 48.0 * TAU);
                        let l = if k % 4 == 0 { 8.0 } else { 3.0 };
                        line(p + d * (106.0 - l), p + d * 106.0, 1.0, alpha(pal(29), 0.6 * cold));
                    }
                }
                for (q, d) in v {
                    dashed(*q, *q + *d * 40.0, 3.0, 0.0, alpha(pal(29), 0.35));
                    line(*q - *d * 7.0, *q + *d * 3.0, 3.0, pal(26));
                    line(*q - *d * 6.0, *q + *d * 2.0, 1.0, WHITE);
                }
            }
            Data::Army(v) => {
                for (i, x) in v.iter().enumerate() {
                    let g = 1.7 * x.form.size();
                    let fade = (1.0 - ease(0.1, 0.7, c.t)).max(1.0 - ease(0.0, 0.5, left));
                    let state = vec4(0.4 + 0.6 * (1.0 - x.fire).clamp(0.0, 1.0), fade, 2.0, 1.0);
                    let ang = if side > 0.0 { PI } else { 0.0 };
                    let look = vec4(0.0, 0.0, 0.5, 0.0);
                    paint_ship(big, x.form, x.pos, ang, g, 0.0, look, state, time + i as f32);
                }
            }
            Data::Plain if c.ult == Ult::Glare => {
                let on = ease(0.0, 0.2, c.t - GLARE_WARN) * ease(0.05, 0.3, left);
                let warn = if c.t < GLARE_WARN { c.t / GLARE_WARN } else { 0.0 };
                let mut q = Pose::new(b.ceil() + 2.0, Vec2::ZERO, time);
                let src = at + Vec2::from_angle(c.face) * 24.0;
                let half = GLARE_HALF * if warn > 0.0 { 1.0 } else { on.max(0.05) };
                q.p[0] = vec4(src.x, src.y, half, 1.0);
                q.p[1] = vec4(-1.0, 0.0, warn, time * 0.09);
                q.p[2] = vec4(0.0, PI - c.face, 1.0, 0.0);
                big.draw(&big.glare, Vec2::ZERO, &q);
                disc(src, 6.0 + 2.0 * (time * 40.0).sin(), WHITE);
            }
            Data::Plain => {}
        }
    }
}
