//! Talasa: marejadas, remolinos, peces voladores y una ballena.

use crate::criaturas::Pose;
use crate::dibujo::disc;
use crate::dinos::poly;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::zonas::Ev;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Una ola de lado a lado con un hueco.
struct Swell {
    x: f32,
    gap: f32,
    drift: f32,
    phase: f32,
    t: f32,
}

const HOLE: f32 = 31.0;

impl Swell {
    fn front(&self, y: f32) -> f32 {
        self.x + 20.0 * (y * 0.024 + self.phase).sin() + 7.0 * (y * 0.071 + self.phase * 2.0 + self.t * 2.0).sin()
    }
    fn mid(&self) -> f32 {
        self.gap + self.drift * (self.t * 0.9).sin()
    }
    /// Altura de la ola en `y` (0 en el hueco, 1 lejos de él).
    fn tall(&self, y: f32) -> f32 {
        (((y - self.mid()).abs() - HOLE) / 12.0).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy)]
struct Fly {
    a: Vec2,
    b: Vec2,
    /// Negativo: el aro que avisa. Después, 0..1 del salto.
    t: f32,
    dur: f32,
    hop: u8,
    tint: usize,
}

impl Fly {
    fn at(&self) -> Vec2 {
        let u = self.t.clamp(0.0, 1.0);
        self.a.lerp(self.b, u) - vec2(0.0, 15.0 * 4.0 * u * (1.0 - u))
    }
}

pub struct Whale {
    pub pos: Vec2,
    t: f32,
    mouth: f32,
    /// Cuánto le has disparado.
    hurt: f32,
    angry: bool,
    spout: f32,
    fed: u32,
    y0: f32,
}

/// Segundos que pasa por debajo antes de salir.
const DEEP: f32 = 3.2;
const LONG: f32 = 118.0;

#[derive(Default)]
pub struct Mar {
    swells: Vec<Swell>,
    fish: Vec<Fly>,
    /// Remolino: centro, fuerza y segundos.
    pub vortex: Option<(Vec2, f32, f32)>,
    pub whale: Option<Whale>,
    foam: Vec<(Vec2, f32, f32)>,
    turn: u32,
}

impl Mar {
    pub fn rescale(&mut self, k: Vec2) {
        for s in self.swells.iter_mut() {
            s.x *= k.x;
            s.gap *= k.y;
        }
        for f in self.fish.iter_mut() {
            f.a *= k;
            f.b *= k;
        }
        for f in self.foam.iter_mut() {
            f.0 *= k;
        }
        if let Some((c, _, _)) = &mut self.vortex {
            *c *= k;
        }
        if let Some(w) = &mut self.whale {
            w.pos *= k;
            w.y0 *= k.y;
        }
    }
}

impl Game {
    pub fn start_sea(&mut self, kind: Ev) {
        let b = self.bounds;
        self.land.sea.turn = gen_range(0, 4);
        match kind {
            Ev::Vortex => self.land.sea.vortex = Some((b * vec2(0.62, 0.5), 0.0, 0.0)),
            Ev::Whale => {
                let y = if self.player.y > b.y * 0.5 { 0.34 } else { 0.66 } * b.y;
                self.land.sea.whale = Some(Whale {
                    pos: vec2(-LONG, y),
                    t: 0.0,
                    mouth: 0.0,
                    hurt: 0.0,
                    angry: false,
                    spout: 2.2,
                    fed: 0,
                    y0: y,
                });
                self.snd(Sfx::Grow);
            }
            _ => {}
        }
    }

    pub fn tick_sea(&mut self, kind: Ev, t: f32, ready: bool, dt: f32) -> Option<f32> {
        let b = self.bounds;
        let p = self.player;
        match kind {
            Ev::Swell if ready && t < 11.0 => {
                let s = &mut self.land.sea;
                s.turn += 1;
                let up = s.turn % 2 == 0;
                s.swells.push(Swell {
                    x: b.x + 40.0,
                    gap: b.y
                        * if up {
                            gen_range(0.24, 0.42)
                        } else {
                            gen_range(0.58, 0.76)
                        },
                    drift: if s.turn % 3 == 0 { 26.0 } else { 6.0 },
                    phase: gen_range(0.0, TAU),
                    t: 0.0,
                });
                self.snd(Sfx::Whoosh);
                Some(3.1)
            }
            Ev::Vortex => {
                if let Some((c, k, age)) = &mut self.land.sea.vortex {
                    *age += dt;
                    *k = (*age / 2.4).min(1.0) * ((14.0 - *age) / 1.6).clamp(0.0, 1.0);
                    let (c, _) = (*c, *k);
                    if ready && t > 1.0 && t < 9.5 {
                        // el agua trae lo que se ha tragado
                        let a = gen_range(0.0, TAU);
                        let q = c + Vec2::from_angle(a) * b.y * 0.52;
                        if gen_range(0, 3) > 0 && self.x.tanks.len() < 3 {
                            self.drop_tank(q);
                        } else {
                            self.spawn_gems(q, 7);
                        }
                        return Some(2.3);
                    }
                }
                None
            }
            Ev::Flyfish if ready && t < 11.5 => {
                let s = &mut self.land.sea;
                s.turn += 1;
                let tint = [18usize, 28, 10, 12][s.turn as usize % 4];
                let mut add = |a: Vec2, z: Vec2, wait: f32, dur: f32, hop: u8| {
                    s.fish.push(Fly {
                        a,
                        b: z,
                        t: -wait,
                        dur,
                        hop,
                        tint,
                    });
                };
                match s.turn % 4 {
                    // un abanico desde abajo a la derecha
                    0 => {
                        let o = vec2(b.x * 0.86, b.y - 12.0);
                        for k in 0..8 {
                            let a = PI + 0.16 + 0.15 * k as f32;
                            let z = o + Vec2::from_angle(a) * b.x * 0.62;
                            add(o + vec2(-7.0 * k as f32, 0.0), z, 0.85 + 0.09 * k as f32, 1.25, 0);
                        }
                    }
                    // dos filas que se cruzan
                    1 => {
                        for k in 0..6 {
                            let x = b.x * (0.22 + 0.12 * k as f32);
                            add(
                                vec2(x, 20.0),
                                vec2(x - 60.0, b.y - 18.0),
                                0.85 + 0.13 * k as f32,
                                1.3,
                                0,
                            );
                            add(
                                vec2(x - 20.0, b.y - 14.0),
                                vec2(x - 80.0, 24.0),
                                1.0 + 0.13 * k as f32,
                                1.3,
                                0,
                            );
                        }
                    }
                    // un anillo que se cierra sobre ti, con una salida
                    2 => {
                        let out = gen_range(0, 11);
                        for k in 0..11 {
                            if k == out || k == (out + 1) % 11 {
                                continue;
                            }
                            let d = Vec2::from_angle(k as f32 * TAU / 11.0);
                            add(p + d * 112.0, p - d * 34.0, 0.95, 1.15, 0);
                        }
                    }
                    // en fila, de salto en salto
                    _ => {
                        for k in 0..5 {
                            let y = b.y * (0.16 + 0.17 * k as f32);
                            let a = vec2(b.x + 6.0, y);
                            add(a, a - vec2(88.0, 0.0), 0.7 + 0.24 * k as f32, 0.72, 6);
                        }
                    }
                }
                Some(2.5)
            }
            _ => None,
        }
    }

    /// La hidra llama a los peces: saltan desde los dos lados hacia donde estás.
    pub fn call_fish(&mut self, n: usize) {
        let (b, p) = (self.bounds, self.player);
        let s = &mut self.land.sea;
        s.turn += 1;
        let tint = [18usize, 28, 10, 12][s.turn as usize % 4];
        for k in 0..n {
            let u = k as f32 / n.max(2) as f32;
            let up = k % 2 == 0;
            let x = p.x + (u - 0.45) * b.x * 0.42;
            let (y0, y1) = if up { (16.0, b.y - 16.0) } else { (b.y - 14.0, 20.0) };
            s.fish.push(Fly {
                a: vec2(x + 30.0, y0),
                b: vec2(x - 30.0, y1),
                t: -0.8 - 0.16 * k as f32,
                dur: 1.3,
                hop: 0,
                tint,
            });
        }
    }

    pub fn update_sea(&mut self, dt: f32) {
        let b = self.bounds;
        let scroll = self.scroll_speed;
        let mut sea = std::mem::take(&mut self.land.sea);
        for f in sea.foam.iter_mut() {
            f.1 += dt;
            f.0.x -= scroll * dt;
        }
        sea.foam.retain(|f| f.1 < f.2);

        // ── olas ──
        for s in sea.swells.iter_mut() {
            s.t += dt;
            s.x -= (62.0 + scroll) * dt;
            // lo que alcanza, se lo lleva: balas de quien sea, chispas y todo
            let was = self.ebullets.len();
            self.ebullets.retain(|e| {
                let d = e.pos.x - s.front(e.pos.y);
                !(s.tall(e.pos.y) > 0.5 && (0.0..16.0).contains(&d))
            });
            if self.ebullets.len() < was {
                self.snd(Sfx::Gem);
            }
            for g in self.gems.iter_mut() {
                let d = g.pos.x - s.front(g.pos.y);
                if s.tall(g.pos.y) > 0.5 && (-6.0..10.0).contains(&d) {
                    g.vel.x = -(80.0 + scroll);
                }
            }
            let mut y = -6.0;
            while y < b.y + 6.0 {
                let y1 = y + 11.0;
                if s.tall(y) > 0.6 && s.tall(y1) > 0.6 {
                    self.hazards.push(Hazard {
                        a: vec2(s.front(y) + 7.0, y),
                        b: vec2(s.front(y1) + 7.0, y1),
                        r: 6.0,
                        trap: Trap::Wave,
                        blow: Blow::Wall,
                        dmg: 6.0,
                    });
                }
                y = y1;
            }
            for _ in 0..(dt * 130.0).ceil() as usize {
                let y = gen_range(0.0, b.y);
                if s.tall(y) > 0.3 {
                    self.parts.spark(
                        vec2(s.front(y), y),
                        vec2(-gen_range(30.0, 90.0), gen_range(-25.0, 25.0)),
                        gen_range(0.2, 0.5),
                        1.6,
                        Ramp::Steel,
                        if gen_range(0, 4) == 0 { 2 } else { 1 },
                        false,
                    );
                }
            }
        }
        sea.swells.retain(|s| s.x > -60.0);

        // ── remolino ──
        if let Some((c, k, age)) = sea.vortex {
            let far = b.y * 0.98;
            let drag = |p: Vec2| {
                let d = c - p;
                let l = d.length().max(6.0);
                let f = (1.0 - l / far).max(0.0) * k;
                (rot(d / l, -PI * 0.5) * 78.0 + d / l * 40.0) * f
            };
            if self.alive {
                self.player += drag(self.player) * dt;
            }
            for f in self.foes.iter_mut().filter(|f| f.ship.boss.is_none()) {
                f.ship.pos += drag(f.ship.pos) * 0.8 * dt;
            }
            for e in self.ebullets.iter_mut() {
                e.vel += drag(e.pos) * 0.9 * dt;
            }
            for g in self.gems.iter_mut() {
                g.pos += drag(g.pos) * 1.1 * dt;
            }
            for g in self.x.tanks.iter_mut() {
                g.pos += (drag(g.pos) * 1.25 + vec2(scroll * 0.35 + 14.0, 0.0) * k) * dt;
                g.ang += 1.5 * k * dt;
            }
            if k > 0.5 {
                self.hazards.push(Hazard {
                    a: c,
                    b: c,
                    r: 13.0,
                    trap: Trap::Pit,
                    blow: Blow::Crash,
                    dmg: 40.0,
                });
            }
            for _ in 0..(dt * 90.0 * k).ceil() as usize {
                let a = gen_range(0.0, TAU);
                let r = gen_range(0.18, 0.95) * far;
                let q = c + Vec2::from_angle(a) * r;
                self.parts
                    .spark(q, drag(q) * 1.7, 0.6, 0.2, Ramp::Cyan, 1, gen_range(0, 5) == 0);
            }
            if age > 14.2 {
                sea.vortex = None;
            }
        }

        // ── peces voladores ──
        let mut splash = Vec::new();
        let mut again = Vec::new();
        sea.fish.retain_mut(|f| {
            f.a.x -= scroll * 0.4 * dt;
            f.b.x -= scroll * 0.4 * dt;
            if f.t < 0.0 {
                f.t += dt;
                if f.t >= 0.0 {
                    splash.push(f.a);
                }
                return true;
            }
            f.t += dt / f.dur;
            if f.t >= 1.0 {
                splash.push(f.b);
                if f.hop > 0 && f.b.x > -20.0 {
                    again.push(Fly {
                        a: f.b,
                        b: f.b + (f.b - f.a),
                        t: -0.10,
                        dur: f.dur,
                        hop: f.hop - 1,
                        tint: f.tint,
                    });
                }
                return false;
            }
            true
        });
        sea.fish.extend(again);
        for f in sea.fish.iter().filter(|f| f.t >= 0.0) {
            let p = f.at();
            self.hazards.push(Hazard {
                a: p,
                b: p,
                r: 3.5,
                trap: Trap::Fish,
                blow: Blow::Swarm,
                dmg: 3.0,
            });
        }
        for p in splash {
            sea.foam.push((p, 0.0, 0.7));
            self.parts.burst(p, Ramp::Steel, 5, 60.0, 0.3);
        }

        // ── la ballena ──
        if let Some(mut w) = sea.whale.take() {
            if self.move_whale(&mut w, &mut sea.foam, dt) {
                sea.whale = Some(w);
            }
        }
        self.land.sea = sea;
    }

    /// Devuelve `false` cuando ya se fue.
    fn move_whale(&mut self, w: &mut Whale, foam: &mut Vec<(Vec2, f32, f32)>, dt: f32) -> bool {
        let b = self.bounds;
        let was = w.t;
        w.t += dt;
        let up = w.t > DEEP;
        let speed = if !up {
            (b.x * 0.52 + LONG) / DEEP
        } else if w.angry {
            74.0
        } else {
            8.0
        };
        w.pos.x += speed * dt;
        w.pos.y = w.y0 + 9.0 * (w.t * 0.7).sin();
        if was <= DEEP && up {
            // sale: todo lo que estaba encima se entera
            self.shake = self.shake.max(9.0);
            self.snd(Sfx::Boom3);
            self.push_wave(w.pos, 3.0, 330.0);
            for k in 0..14 {
                let a = k as f32 * TAU / 14.0;
                let q = w.pos + vec2(a.cos() * LONG * 0.9, a.sin() * 46.0);
                foam.push((q, 0.0, 1.3));
                self.parts.burst(q, Ramp::Steel, 12, 130.0, 0.8);
            }
            self.ebullets.clear();
        }
        if !up {
            return true;
        }
        let head = w.pos + vec2(LONG * 0.92, 0.0);
        // se come lo que tenga enfrente
        let mut near = 1.0e9f32;
        let mut meal = Vec::new();
        for (i, f) in self.foes.iter_mut().enumerate() {
            if f.ship.dead || f.ship.boss.is_some() || !matches!(f.role, Role::Grunt | Role::Drone) {
                continue;
            }
            let d = head - f.ship.pos;
            let l = d.length();
            if d.x < 26.0 && l < 118.0 {
                near = near.min(l);
                f.ship.pos += d / l.max(1.0) * (150.0 - l) * 0.95 * dt;
                if l < 24.0 {
                    meal.push(i);
                }
            }
        }
        let want = if near < 118.0 { 1.0 } else { 0.12 };
        w.mouth += (want - w.mouth) * (1.0 - (-7.0 * dt).exp());
        for i in meal {
            self.foes[i].ship.dead = true;
            self.traps.now = Some(Trap::Fish);
            self.foe_killed(i);
            self.traps.now = None;
            w.fed += 1;
            w.mouth = 0.0;
            w.spout = w.spout.min(0.25);
            self.snd(Sfx::Dock);
        }
        // el chorro: limpia las balas y, si comió, escupe el botín
        w.spout -= dt;
        let hole = w.pos + vec2(LONG * 0.46, 0.0);
        if w.spout <= 0.0 && !w.angry {
            w.spout = 2.4;
            let mut gone = Vec::new();
            self.ebullets.retain(|e| {
                let out = e.pos.distance(hole) < 74.0;
                if out {
                    gone.push(e.pos);
                }
                !out
            });
            for q in gone {
                self.spawn_gems(q, 1);
            }
            for _ in 0..60 {
                self.parts.spark(
                    hole,
                    rand_dir() * gen_range(30.0, 190.0),
                    gen_range(0.4, 1.0),
                    2.0,
                    Ramp::Cyan,
                    if gen_range(0, 3) == 0 { 2 } else { 1 },
                    gen_range(0, 4) == 0,
                );
            }
            self.ring_fx(hole, 150.0, 0.5, Ramp::Cyan);
            if w.fed > 0 {
                self.spawn_gems(hole, 6 * w.fed);
                self.float_text(hole - vec2(0.0, 16.0), "PROVECHO", Ramp::Cyan);
                w.fed = 0;
            }
            self.snd(Sfx::Whoosh);
        }
        if w.hurt > 14.0 && !w.angry {
            w.angry = true;
            self.banner("LA HICISTE ENOJAR", "ELLA NO TE HABÍA HECHO NADA", Ramp::Red);
            self.shake = self.shake.max(7.0);
            self.snd(Sfx::Slam);
            let tail = w.pos - vec2(LONG, 0.0);
            self.push_wave(tail, 3.0, 340.0);
            let bs = self.bspeed();
            for r in 0..2 {
                for k in 0..22 {
                    let a = k as f32 * TAU / 22.0 + r as f32 * 0.14;
                    self.enemy_shot(tail, Vec2::from_angle(a) * (62.0 + 22.0 * r as f32) * bs, ShotKind::Orb);
                }
            }
        }
        if w.t > 15.0 {
            // se sumerge y se va
            w.pos.x += 60.0 * dt;
        }
        w.pos.x < b.x + LONG * 1.4
    }

    pub fn sea_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let sea = &mut self.land.sea;
        if let Some(i) = sea.fish.iter().position(|f| f.t >= 0.0 && f.at().distance(p) < 5.0 + r) {
            let q = sea.fish.swap_remove(i).at();
            self.parts.burst(q, Ramp::Cyan, 8, 80.0, 0.35);
            self.snd(Sfx::Boom1);
            self.spawn_gems(q, 2);
            self.add_score(60, q, false);
            return true;
        }
        if let Some(w) = sea.whale.as_mut().filter(|w| w.t > DEEP && !w.angry) {
            // solo cuenta si le das de lleno en el lomo
            let d = p - w.pos;
            let half = 25.0 * (1.0 - (d.x / LONG).powi(2)).max(0.0).sqrt();
            if d.x.abs() < LONG && d.y.abs() < half * 0.55 {
                w.hurt += dmg.min(3.0);
                self.parts.burst(p, Ramp::Steel, 2, 40.0, 0.2);
                return true;
            }
        }
        false
    }

    pub fn sea_targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.land.sea.fish.iter().filter(|f| f.t >= 0.0).map(|f| f.at()));
    }

    pub fn sea_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let mut fell = Vec::new();
        self.land.sea.fish.retain(|f| {
            let hit = f.t >= 0.0 && (r0..r1).contains(&f.at().distance(c));
            if hit {
                fell.push(f.at());
            }
            !hit
        });
        for p in fell {
            self.spawn_gems(p, 2);
        }
        // el Pulso le abre un hueco a la ola
        for s in self.land.sea.swells.iter_mut() {
            if (s.front(c.y) - c.x).abs() < r1 {
                s.gap += (c.y - s.gap) * 0.25;
            }
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_sea_ground(&self, mats: &Mats) {
        let sea = &self.land.sea;
        let b = self.bounds;
        for (p, t, max) in &sea.foam {
            let k = t / max;
            oval(*p, 4.0 + 20.0 * k, alpha(pal(20), 0.8 * (1.0 - k)));
            if k > 0.2 {
                oval(*p, 14.0 * k, alpha(pal(18), 0.6 * (1.0 - k)));
            }
        }
        if let Some(w) = &sea.whale {
            draw_whale(w, self.time, mats);
        }
        for s in &sea.swells {
            // de la cresta hacia atrás: espuma, agua clara, agua honda y el valle
            let mut y = 0.0;
            while y < b.y {
                let h = s.tall(y);
                let x = s.front(y).floor();
                if h > 0.0 {
                    let w = |a: f32| (a * h).ceil();
                    let bump = ((y * 0.9 + s.t * 9.0).sin() * 1.5).round();
                    draw_rectangle(x + w(30.0), y, w(16.0), 2.0, Color::new(0.02, 0.05, 0.14, 0.45));
                    draw_rectangle(x + w(17.0), y, w(14.0), 2.0, pal(16));
                    draw_rectangle(x + w(9.0), y, w(9.0), 2.0, pal(17));
                    draw_rectangle(x + w(3.0), y, w(6.0), 2.0, pal(18));
                    draw_rectangle(x - 1.0 + bump, y, w(4.0) + 1.0, 2.0, pal(19));
                    if ((y * 0.37 + s.t * 3.0).sin() * 0.5 + 0.5) > 0.72 {
                        draw_rectangle(x + w(11.0), y, w(3.0), 2.0, pal(20));
                    }
                } else if ((y + s.t * 30.0) % 8.0) < 2.0 {
                    // el paso: agua baja que te dice por dónde
                    draw_rectangle(x + 2.0, y, 12.0, 1.0, alpha(pal(18), 0.5));
                }
                y += 2.0;
            }
            let m = s.mid();
            for sg in [-1.0f32, 1.0] {
                let q = vec2(s.front(m + sg * HOLE), m + sg * HOLE);
                disc(q + vec2(5.0, 0.0), 5.0, pal(19));
                disc(q + vec2(8.0, 0.0), 3.0, pal(18));
            }
        }
    }

    pub fn draw_sea(&self) {
        let t = self.time;
        for f in &self.land.sea.fish {
            let c = pal(f.tint);
            if f.t < 0.0 {
                // el aro del que va a salir y la curva del salto
                let k = (1.0 + f.t).clamp(0.0, 1.0);
                oval(f.a, 5.0 + 2.0 * (t * 10.0).sin(), alpha(c, 0.9));
                for i in 1..12 {
                    let u = i as f32 / 12.0;
                    let q = f.a.lerp(f.b, u) - vec2(0.0, 15.0 * 4.0 * u * (1.0 - u));
                    if (i as f32 + t * 9.0) % 2.0 < 1.0 {
                        draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(c, 0.75 * k));
                    }
                }
                continue;
            }
            let p = f.at();
            let g = f.a.lerp(f.b, f.t.min(1.0));
            oval(g, 4.0, Color::new(0.0, 0.0, 0.0, 0.4));
            let ahead = Fly { t: f.t + 0.04, ..*f }.at();
            let d = dir_or(ahead - p, Vec2::NEG_X);
            let n = rot(d, PI * 0.5);
            let flap = (t * 34.0 + f.a.y).sin() * 3.0;
            poly(&[p + d * 7.0, p + n * 2.6, p - d * 6.0, p - n * 2.6], c, Some(pal(25)));
            poly(&[p - d * 5.0, p - d * 10.0 + n * 3.5, p - d * 10.0 - n * 3.5], c, None);
            for s in [-1.0f32, 1.0] {
                poly(
                    &[
                        p + d * 2.0,
                        p - d * 4.0 + n * s * (8.0 + flap),
                        p - d * 3.0 + n * s * 2.0,
                    ],
                    alpha(pal(19), 0.85),
                    None,
                );
            }
            draw_rectangle((p + d * 4.0).x.floor(), (p + d * 4.0).y.floor(), 1.0, 1.0, pal(25));
        }
    }

    pub fn sea_lights(&self, v: &mut Vec<Light>) {
        if let Some(w) = self.land.sea.whale.as_ref().filter(|w| w.t > DEEP) {
            v.push(Light {
                pos: w.pos + vec2(30.0, 0.0),
                z: 30.0,
                radius: 130.0,
                color: vec3(0.4, 0.8, 1.0),
                intensity: 0.8,
            });
        }
    }
}

/// Un óvalo acostado, dibujado a puntos.
pub fn oval(p: Vec2, r: f32, c: Color) {
    let n = (r * 2.2).clamp(8.0, 48.0) as usize;
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU;
        draw_rectangle(
            (p.x + a.cos() * r).floor(),
            (p.y + a.sin() * r * 0.55).floor(),
            2.0,
            1.0,
            c,
        );
    }
}

/// La ballena vista desde arriba: primero es una sombra y después es ella.
fn draw_whale(w: &Whale, t: f32, mats: &Mats) {
    let up = ((w.t - DEEP) / 0.7).clamp(0.0, 1.0);
    let sink = ((w.t - 15.0) / 2.5).clamp(0.0, 1.0);
    let half = vec2(LONG + 46.0, 78.0);
    let mut q = Pose::new(half * 2.0, half, t);
    q.p[0] = vec4(up * (1.0 - sink), w.mouth, w.angry as u8 as f32, LONG);
    let sore = w.angry && w.hurt > 0.0 && (t * 20.0).fract() < 0.4;
    q.p[1] = vec4(if sore { 0.12 } else { 0.0 }, w.spout, 0.0, 0.0);
    mats.beasts.draw(&mats.beasts.whale, w.pos, &q);
}
