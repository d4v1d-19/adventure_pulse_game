//! Lo que queda de una estrella: el jefe de la supernova.
//!
//! Está clavado en el centro y tú le das vueltas. Hay tres cadáveres posibles:
//!
//! * **El púlsar**: dos rayos opuestos que giran como un faro. Hay que volar en círculos por
//!   delante de ellos, o cruzar cuando parpadean.
//! * **La magnetar**: cuatro rayos lentos y un campo magnético con lazos de plasma. Entre un
//!   lazo y otro hay sitio para tu nave.
//! * **Las gemelas**: dos estrellas de neutrones que giran una alrededor de la otra, cada vez
//!   más cerca. Si las dejas muy heridas se funden, y de ahí sale el oro.
//!
//! Todas tienen una costra de placas que hay que romper, y con cada tercio de vida giran más
//! rápido.

use crate::dibujo::{disc, line, ring};
use crate::gfx::*;
use crate::jefes::{Beam, Ctx, Jefe, Out, Shot, ShotKind};
use crate::nova::{turn, Front};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Husk {
    Pulsar,
    Magnetar,
    Twins,
}

impl Husk {
    pub fn any() -> Husk {
        [Husk::Pulsar, Husk::Magnetar, Husk::Twins][gen_range(0, 3)]
    }
    /// Color de lo que sopla alrededor.
    pub fn wind(self) -> Vec3 {
        match self {
            Husk::Pulsar => vec3(0.42, 0.70, 1.0),
            Husk::Magnetar => vec3(0.80, 0.42, 1.0),
            Husk::Twins => vec3(0.36, 0.95, 0.80),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Husk::Pulsar => "EL PÚLSAR",
            Husk::Magnetar => "LA MAGNETAR",
            Husk::Twins => "LAS GEMELAS",
        }
    }
}

const PLATES: usize = 7;
/// Media placa, en radianes.
const HALF: f32 = 0.35;

struct Star {
    pos: Vec2,
    r: f32,
    hp: f32,
    max: f32,
    hit: f32,
    plates: [f32; PLATES],
    plate_hit: [f32; PLATES],
    plate_max: f32,
    /// Giro de la costra.
    crust: f32,
}

impl Star {
    fn new(r: f32, hp: f32, plate: f32) -> Star {
        Star {
            pos: Vec2::ZERO,
            r,
            hp,
            max: hp,
            hit: 0.0,
            plates: [plate; PLATES],
            plate_hit: [0.0; PLATES],
            plate_max: plate,
            crust: gen_range(0.0, TAU),
        }
    }
    fn shell(&self) -> f32 {
        self.r + 7.0
    }
    fn angle(&self, i: usize) -> f32 {
        self.crust + i as f32 * TAU / PLATES as f32
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Move {
    /// Los rayos barren.
    Lamp,
    /// Tiembla la corteza: ondas con huecos.
    Quake,
    /// Brazos de balas en espiral.
    Wind,
    /// Lazos de campo magnético.
    Loops,
}

pub struct Pulsar {
    kind: Husk,
    stars: Vec<Star>,
    t: f32,
    enter: f32,
    /// Ángulo y velocidad del giro.
    ang: f32,
    w: f32,
    dir: f32,
    /// Tercio de vida en el que va (0, 1, 2).
    level: u32,
    plan: Vec<Move>,
    turn: usize,
    act: Move,
    act_t: f32,
    emit: f32,
    arm: f32,
    /// Tamaño del lazo mayor (0 = no hay).
    field: f32,
    max: f32,
    /// Segundos desde que las gemelas empezaron a fundirse.
    merge: f32,
    rest: f32,
}

impl Pulsar {
    pub fn new(kind: Husk, hub: Vec2, k: f32) -> Pulsar {
        let mut stars = match kind {
            Husk::Twins => (0..2).map(|_| Star::new(10.0, 120.0 * k, 6.5 * k)).collect(),
            Husk::Magnetar => vec![Star::new(14.0, 270.0 * k, 11.0 * k)],
            Husk::Pulsar => vec![Star::new(12.0, 215.0 * k, 9.0 * k)],
        };
        for s in stars.iter_mut() {
            s.pos = hub;
        }
        let max = stars.iter().map(|s: &Star| s.hp + s.plate_max * PLATES as f32).sum();
        let plan = match kind {
            Husk::Pulsar => vec![Move::Lamp, Move::Wind, Move::Lamp, Move::Quake],
            Husk::Magnetar => vec![Move::Loops, Move::Lamp, Move::Quake, Move::Loops, Move::Wind],
            Husk::Twins => vec![Move::Lamp, Move::Quake, Move::Lamp, Move::Wind],
        };
        Pulsar {
            kind,
            stars,
            t: 0.0,
            enter: 0.0,
            ang: gen_range(0.0, TAU),
            w: 0.0,
            dir: if gen_range(0, 2) == 0 { 1.0 } else { -1.0 },
            level: 0,
            act: plan[0],
            plan,
            turn: 0,
            act_t: 0.0,
            emit: 0.0,
            arm: 0.0,
            field: 0.0,
            max,
            merge: 0.0,
            rest: 0.0,
        }
    }

    fn long(&self, m: Move) -> f32 {
        match m {
            Move::Lamp => 9.4,
            Move::Quake => 3.4 + self.level as f32 * 0.9,
            Move::Wind => 4.6,
            Move::Loops => 6.4,
        }
    }

    /// Rayos que salen de cada estrella: (origen, ángulo).
    fn beams(&self) -> Vec<(Vec2, f32)> {
        match self.kind {
            Husk::Twins if self.stars.len() == 2 => {
                let (a, b) = (self.stars[0].pos, self.stars[1].pos);
                let d = dir_or(a - b, Vec2::from_angle(self.ang));
                let g = d.y.atan2(d.x);
                vec![(a, g), (b, g + PI)]
            }
            _ => {
                let n = if self.kind == Husk::Magnetar { 4 } else { 2 };
                let p = self.stars.first().map_or(Vec2::ZERO, |s| s.pos);
                (0..n).map(|i| (p, self.ang + i as f32 * TAU / n as f32)).collect()
            }
        }
    }

    /// ¿Están prendidos los rayos? None = apagados, Some(true) = aviso.
    fn lamp(&self) -> Option<bool> {
        if self.act != Move::Lamp {
            return None;
        }
        match self.act_t {
            // el parpadeo del medio es para cruzar al otro lado
            x if x < 0.2 => None,
            x if x < 1.3 => Some(true),
            x if x < 4.8 => Some(false),
            x if x < 5.4 => None,
            x if x < 6.0 => Some(true),
            x if x < 9.2 => Some(false),
            _ => None,
        }
    }

    /// Punto de una línea de campo: `l` es hasta dónde llega y `f` el ángulo desde el eje.
    fn dipole(l: f32, f: f32, axis: f32) -> Vec2 {
        let s = f.sin();
        Vec2::from_angle(axis + f) * l * s * s
    }

    /// Las cuentas de plasma que corren por los lazos.
    fn beads(&self) -> Vec<Vec2> {
        if self.field < 34.0 {
            return Vec::new();
        }
        let c = self.stars[0].pos;
        let mut v = Vec::new();
        let shells: &[f32] = if self.kind == Husk::Magnetar {
            &[1.0, 0.6]
        } else {
            &[1.0]
        };
        for (i, k) in shells.iter().enumerate() {
            let l = self.field * k;
            let n = (l / 11.0) as usize + 2;
            let go = if i == 0 { 1.0 } else { -1.0 };
            let run = (self.t * 0.16 * go).rem_euclid(1.0);
            for side in [1.0f32, -1.0] {
                for j in 0..n {
                    let f = ((j as f32 + run) / n as f32) * PI;
                    let p = Self::dipole(l, f * side, self.ang);
                    if p.length() > self.stars[0].r + 13.0 {
                        v.push(c + p);
                    }
                }
            }
        }
        v
    }

    fn total(&self) -> f32 {
        self.stars.iter().map(|s| s.hp.max(0.0)).sum()
    }

    fn whole(&self) -> f32 {
        self.stars.iter().map(|s| s.max).sum()
    }

    fn next_move(&mut self) {
        self.turn += 1;
        self.act = self.plan[self.turn % self.plan.len()];
        self.act_t = 0.0;
        self.emit = 0.0;
        if self.act == Move::Lamp && self.level > 0 {
            // a veces cambia de sentido
            if gen_range(0, 2) == 0 {
                self.dir = -self.dir;
            }
        }
    }
}

impl Jefe for Pulsar {
    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        let hub = c.bounds * 0.5;
        for s in self.stars.iter_mut() {
            s.hit -= dt;
            for h in s.plate_hit.iter_mut() {
                *h -= dt;
            }
        }
        if self.enter < 1.0 {
            // se arma en el centro: la costra llega de afuera
            self.enter = (self.enter + dt / 1.9).min(1.0);
        }
        // giro
        let fast = 1.0 + 0.28 * self.level as f32 + 0.25 * (c.rate - 0.8).clamp(0.0, 1.2);
        let base = match self.kind {
            Husk::Pulsar => 0.58,
            Husk::Magnetar => 0.27,
            Husk::Twins => 0.50,
        };
        let want = self.dir
            * base
            * fast
            * match self.act {
                Move::Loops => 0.7,
                Move::Wind | Move::Quake => 0.45,
                Move::Lamp => 1.0,
            };
        self.w += (want - self.w) * (1.0 - (-2.4 * dt).exp());
        if self.merge > 0.0 {
            self.w = self.dir * (2.0 + self.merge * 5.0);
        }
        self.ang += self.w * dt;
        // dónde está cada una
        let shake = if self.act == Move::Quake {
            rand_dir() * 1.6
        } else {
            Vec2::ZERO
        };
        if self.stars.len() == 2 {
            let near = self.total() / self.whole().max(0.1);
            let mut d = 23.0 + 14.0 * near;
            if self.merge > 0.0 {
                self.merge += dt;
                d *= (1.0 - self.merge / 1.7).max(0.0);
            }
            for (i, s) in self.stars.iter_mut().enumerate() {
                let q = Vec2::from_angle(self.ang + i as f32 * PI) * d;
                s.pos = hub + q * self.enter + shake;
            }
        } else if let Some(s) = self.stars.first_mut() {
            s.pos += (hub - s.pos) * (1.0 - (-3.0 * dt).exp());
            s.pos += shake;
        }
        for (i, s) in self.stars.iter_mut().enumerate() {
            s.crust -= self.w * (0.9 + 0.3 * i as f32) * dt;
        }
        out.sweep = self.w;
        if self.enter < 1.0 {
            return;
        }
        if self.stars.is_empty() {
            return;
        }

        // las gemelas se funden
        if self.merge > 1.7 && self.stars.len() == 2 {
            let hp = self.total() * 1.2;
            let mut one = Star::new(15.0, hp.max(1.0), self.stars[0].plate_max * 1.2);
            one.pos = hub;
            self.stars = vec![one];
            self.merge = 0.0;
            self.level = 2;
            self.rest = 1.2;
            self.act = Move::Quake;
            self.act_t = 0.0;
            out.shout = Some(("KILONOVA", "ASÍ TAMBIÉN NACE EL ORO", Ramp::Gold));
            out.gems.push((hub, 34));
            out.shake = 14.0;
            for i in 0..5 {
                out.booms
                    .push((hub + rand_dir() * gen_range(4.0, 26.0), 9.0 + i as f32, Ramp::Gold));
            }
            out.fronts.push(Front::ring(3, 0.42, 88.0, 0.0, 1));
        }
        if self.kind == Husk::Twins && self.stars.len() == 2 && self.merge <= 0.0 && self.total() < self.whole() * 0.42
        {
            self.merge = 0.001;
            out.shout = Some(("SE ESTÁN FUNDIENDO", "¡ALÉJATE!", Ramp::Red));
        }
        if self.merge > 0.0 {
            out.shake = 2.0 + self.merge * 3.0;
            return;
        }

        // con cada tercio de vida, más rápido y con costra nueva
        let frac = self.total() / self.whole().max(0.1);
        let level = if frac < 0.33 {
            2
        } else if frac < 0.66 {
            1
        } else {
            0
        };
        if level > self.level {
            self.level = level;
            for s in self.stars.iter_mut() {
                s.plates = [s.plate_max; PLATES];
                out.booms.push((s.pos, 8.0, Ramp::Cyan));
            }
            out.shake = 8.0;
            out.shout = Some(if level == 1 {
                ("SE ACELERA", "LE CRECIÓ OTRA COSTRA", Ramp::Cyan)
            } else {
                ("GIRA SIN CONTROL", "YA CASI", Ramp::Red)
            });
            self.rest = 1.0;
            self.next_move();
        }
        if self.rest > 0.0 {
            self.rest -= dt;
            self.field *= (1.0 - 4.0 * dt).max(0.0);
            return;
        }

        self.act_t += dt;
        let t = self.act_t;
        let hit = |at: f32| t >= at && t - dt < at;
        let lvl = self.level;
        if self.act == Move::Loops {
            let k = (t / 1.8).min((self.long(Move::Loops) - t) / 1.2).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let top = c.bounds.y * if self.kind == Husk::Magnetar { 0.45 } else { 0.40 };
            self.field = k * (top - 14.0 + 14.0 * (t * 1.6).sin());
        } else {
            self.field *= (1.0 - 4.0 * dt).max(0.0);
        }
        match self.act {
            Move::Lamp => {
                if let Some(warning) = self.lamp() {
                    let wide = 3.0 + lvl as f32;
                    for (p, a) in self.beams() {
                        let d = Vec2::from_angle(a);
                        let r = self.stars[0].r + 1.0;
                        let len = c.bounds.length() * 0.6;
                        out.beams.push(Beam::now(
                            p + d * r,
                            p + d * len,
                            if warning { 1.0 } else { wide },
                            if lvl >= 2 { Ramp::Red } else { Ramp::Magenta },
                            warning,
                        ));
                    }
                    let pairs = if self.kind == Husk::Magnetar { 2.0 } else { 1.0 };
                    let a = self.beams()[0].1;
                    out.lamp = Some((a, if warning { 0.22 } else { 0.85 }, pairs));
                }
                // entre rayo y rayo, algo que esquivar
                self.emit -= dt;
                if self.emit <= 0.0 && t > 1.6 {
                    self.emit = (1.5 - 0.25 * lvl as f32) / c.rate;
                    let s = &self.stars[self.turn % self.stars.len()];
                    let to = dir_or(c.player - s.pos, Vec2::X);
                    for i in 0..(2 + lvl) {
                        let g = (i as f32 - (1 + lvl) as f32 * 0.5) * 0.22;
                        out.shots.push(Shot {
                            pos: s.pos + to * s.r,
                            vel: rot(to, g) * 72.0,
                            kind: ShotKind::Needle,
                        });
                    }
                }
            }
            Move::Quake => {
                out.shake = out.shake.max(2.5);
                for i in 0..=lvl {
                    if hit(0.7 + 0.95 * i as f32) {
                        let spin = [0.0, 0.2, -0.2][gen_range(0, 3)] * lvl as f32 * 0.6;
                        let half = 0.36 - 0.02 * lvl as f32;
                        out.fronts
                            .push(Front::ring(3, half, 74.0 + 8.0 * lvl as f32, spin, 6 - i as usize));
                        out.shake = 7.0;
                        for s in &self.stars {
                            out.booms.push((s.pos + rand_dir() * s.r, 4.0, Ramp::Steel));
                        }
                    }
                }
            }
            Move::Wind => {
                self.emit -= dt;
                while self.emit <= 0.0 {
                    self.emit += (0.15 - 0.02 * lvl as f32) / c.rate.max(0.5);
                    self.arm += 0.20 * self.dir;
                    let n = 2 + lvl.min(1);
                    for i in 0..n {
                        let d = Vec2::from_angle(self.arm + i as f32 * TAU / n as f32);
                        let s = &self.stars[i as usize % self.stars.len()];
                        out.shots.push(Shot {
                            pos: s.pos + d * (s.r + 2.0),
                            vel: d * 58.0,
                            kind: if i == 0 { ShotKind::Orb } else { ShotKind::Dot },
                        });
                    }
                }
            }
            Move::Loops => {
                self.emit -= dt;
                if self.emit <= 0.0 && t > 1.8 {
                    self.emit = 1.2 / c.rate;
                    // de los polos salen chorros
                    for k in [0.0, PI] {
                        let d = Vec2::from_angle(self.ang + k);
                        for j in 0..2 {
                            out.shots.push(Shot {
                                pos: self.stars[0].pos + d * 16.0,
                                vel: rot(d, gen_range(-0.10, 0.10)) * (76.0 + 14.0 * j as f32),
                                kind: ShotKind::Fire,
                            });
                        }
                    }
                }
            }
        }
        if t > self.long(self.act) {
            self.next_move();
        }
        // la que queda sola se come a la otra
        if let Some(i) = self.stars.iter().position(|s| s.hp <= 0.0) {
            if self.stars.len() > 1 {
                let gone = self.stars.remove(i);
                for k in 0..4 {
                    out.booms
                        .push((gone.pos + rand_dir() * 8.0, 7.0 + k as f32, Ramp::Cyan));
                }
                out.gems.push((gone.pos, 14));
                out.shake = 9.0;
                let s = &mut self.stars[0];
                s.r = 13.0;
                s.hp += s.max * 0.25;
                s.max = s.max.max(s.hp);
                s.plates = [s.plate_max; PLATES];
                self.kind = Husk::Pulsar;
                out.shout = Some(("SE COMIÓ A SU HERMANA", "AHORA GIRA MÁS RÁPIDO", Ramp::Red));
                self.rest = 1.0;
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.enter < 0.6 {
            return false;
        }
        for s in self.stars.iter_mut().filter(|s| s.hp > 0.0) {
            let d = p - s.pos;
            let l = d.length();
            if l < s.r + r {
                s.hp -= dmg;
                s.hit = 0.05;
                out.sparks.push((p, Ramp::Cyan));
                if s.hp <= 0.0 {
                    out.booms.push((s.pos, 16.0, Ramp::Cyan));
                    out.gems.push((s.pos, 12));
                    out.score += 1500;
                }
                return true;
            }
            if (l - s.shell()).abs() < 3.0 + r {
                let a = d.y.atan2(d.x);
                for i in 0..PLATES {
                    if s.plates[i] > 0.0 && turn(s.angle(i), a).abs() < HALF {
                        s.plates[i] -= dmg;
                        s.plate_hit[i] = 0.05;
                        out.sparks.push((p, Ramp::Steel));
                        if s.plates[i] <= 0.0 {
                            out.booms.push((p, 5.0, Ramp::Steel));
                            out.gems.push((p, 2));
                            out.score += 150;
                        }
                        return true;
                    }
                }
            }
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        for s in &self.stars {
            v.push((s.pos, s.r));
            if self.enter >= 1.0 {
                for i in (0..PLATES).filter(|i| s.plates[*i] > 0.0) {
                    v.push((s.pos + Vec2::from_angle(s.angle(i)) * s.shell(), 3.5));
                }
            }
        }
        v.extend(self.beads().into_iter().map(|p| (p, 2.0)));
    }

    fn hp(&self) -> (f32, f32) {
        let s = self
            .stars
            .iter()
            .map(|s| s.hp.max(0.0) + s.plates.iter().map(|h| h.max(0.0)).sum::<f32>())
            .sum::<f32>();
        (s, self.max.max(s))
    }

    fn dead(&self) -> bool {
        self.stars.iter().all(|s| s.hp <= 0.0)
    }

    fn draw(&self, t: f32, shadow: Option<Color>) {
        if shadow.is_some() {
            return;
        }
        let k = self.enter;
        // líneas de campo: siempre se ven un poco
        if let Some(s) = self.stars.first().filter(|_| self.stars.len() == 1) {
            let hot = self.field > 34.0;
            let rest = [44.0, 72.0, 108.0];
            let shells: Vec<f32> = if hot {
                vec![self.field, self.field * 0.6]
            } else {
                rest.iter().map(|l| l * k).collect()
            };
            for (i, l) in shells.into_iter().enumerate() {
                let c = if hot {
                    alpha(pal(if self.kind == Husk::Magnetar { 28 } else { 18 }), 0.55)
                } else {
                    alpha(pal(17), 0.20 - 0.04 * i as f32)
                };
                for side in [1.0f32, -1.0] {
                    let mut prev = s.pos;
                    for j in 1..=18 {
                        let q = s.pos + Self::dipole(l, j as f32 / 18.0 * PI * side, self.ang);
                        line(prev, q, 1.0, c);
                        prev = q;
                    }
                }
            }
        }
        for p in self.beads() {
            disc(p, 4.0, alpha(pal(27), 0.8));
            disc(p, 3.0, pal(if self.kind == Husk::Magnetar { 28 } else { 17 }));
            draw_rectangle(p.x.floor(), p.y.floor(), 1.0, 1.0, WHITE);
        }
        // las gemelas se tienen agarradas
        if self.stars.len() == 2 {
            let (a, b) = (self.stars[0].pos, self.stars[1].pos);
            for i in 0..9 {
                let f = (i as f32 / 9.0 + t * 0.7).fract();
                let bow = rot(b - a, PI * 0.5) * 0.32 * (f * PI).sin();
                let q = a.lerp(b, f) + bow;
                let w = b.lerp(a, f) - bow;
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, pal(10));
                draw_rectangle(w.x.floor(), w.y.floor(), 2.0, 2.0, pal(18));
            }
        }
        // conos de luz de los rayos
        if let Some(warning) = self.lamp() {
            let a0 = if warning { 0.05 } else { 0.13 };
            for (p, a) in self.beams() {
                for (w, f) in [(0.20f32, 0.5), (0.10, 1.0)] {
                    let far = 460.0;
                    let q = p + Vec2::from_angle(a - w) * far;
                    let z = p + Vec2::from_angle(a + w) * far;
                    draw_triangle(p, q, z, Color::new(0.55, 0.85, 1.0, a0 * f));
                }
            }
        }
        for s in &self.stars {
            let p = s.pos;
            let beat = (t * (6.0 + 5.0 * self.level as f32)).sin();
            for (q, a) in [(2.7, 0.05), (2.0, 0.08), (1.5, 0.14)] {
                disc(p, s.r * q * k + beat, Color::new(0.45, 0.75, 1.0, a));
            }
            let body = if s.hit > 0.0 { WHITE } else { pal(20) };
            disc(p, (s.r + 1.0) * k, pal(16));
            disc(p, s.r * k, body);
            if s.hit <= 0.0 && k > 0.6 {
                // franjas que delatan lo rápido que gira
                for i in 0..4 {
                    let f = (self.ang * 1.6 + i as f32 * TAU / 4.0).rem_euclid(TAU);
                    if f < PI {
                        let x = (f - PI * 0.5).sin() * s.r * 0.86;
                        let h = (s.r * s.r - x * x).max(0.0).sqrt() * 0.82;
                        let d = Vec2::from_angle(self.ang);
                        let side = rot(d, PI * 0.5);
                        line(
                            p + side * x - d * h,
                            p + side * x + d * h,
                            2.0,
                            pal(if i % 2 == 0 { 18 } else { 21 }),
                        );
                    }
                }
                disc(p, s.r * 0.42, WHITE);
                // por la corteza rota se ve la luz
                let f = s.hp / s.max.max(0.1);
                for i in 0..((1.0 - f) * 7.0) as usize {
                    let a = i as f32 * 2.4;
                    let q = p + Vec2::from_angle(a) * s.r * 0.9;
                    let m = p + Vec2::from_angle(a + 0.5) * s.r * 0.45;
                    line(q, m, 1.0, pal(if beat > 0.0 { 26 } else { 29 }));
                }
            }
            // polos
            let d = Vec2::from_angle(self.ang);
            for q in [p + d * s.r * k, p - d * s.r * k] {
                draw_rectangle(q.x.floor() - 1.0, q.y.floor() - 1.0, 3.0, 3.0, pal(19));
            }
            // costra
            let come = (1.0 - k) * 90.0;
            for i in 0..PLATES {
                if s.plates[i] <= 0.0 {
                    continue;
                }
                let a = s.angle(i);
                let r = s.shell() + come;
                let col = if s.plate_hit[i] > 0.0 {
                    WHITE
                } else if s.plates[i] < s.plate_max * 0.45 {
                    pal(22)
                } else {
                    pal(21)
                };
                let at = |b: f32, r: f32| p + Vec2::from_angle(b) * r;
                const N: usize = 4;
                for j in 0..N {
                    let b0 = a - HALF + 2.0 * HALF * j as f32 / N as f32;
                    let b1 = a - HALF + 2.0 * HALF * (j + 1) as f32 / N as f32;
                    draw_triangle(at(b0, r - 3.0), at(b0, r + 3.0), at(b1, r + 3.0), col);
                    draw_triangle(at(b0, r - 3.0), at(b1, r + 3.0), at(b1, r - 3.0), col);
                    line(at(b0, r + 3.0), at(b1, r + 3.0), 1.0, pal(19));
                    line(at(b0, r - 3.0), at(b1, r - 3.0), 1.0, pal(23));
                }
            }
            // destello en cruz
            let l = s.r * (2.6 + 0.5 * beat) * k;
            for (d, w) in [(Vec2::X, 1.0), (Vec2::Y, 1.0)] {
                line(p - d * l * w, p + d * l * w, 1.0, Color::new(0.8, 0.95, 1.0, 0.45));
            }
        }
        if self.act == Move::Quake && self.enter >= 1.0 && self.act_t < 0.7 {
            let f = self.act_t / 0.7;
            for s in &self.stars {
                ring(s.pos, s.r + 60.0 * (1.0 - f), alpha(WHITE, 0.3 + 0.5 * f));
            }
        }
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        for s in &self.stars {
            v.push(Light {
                pos: s.pos,
                z: 30.0,
                radius: 270.0,
                color: vec3(0.55, 0.82, 1.0),
                intensity: (1.7 + 0.35 * (t * 9.0).sin()) * self.enter,
            });
        }
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.stars.iter().map(|s| s.pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada cadáver pelea dos minutos sin romperse y se puede matar.
    #[test]
    fn los_cadaveres_pelean_y_mueren() {
        macroquad::rand::srand(5);
        let b = vec2(780.0, 360.0);
        for kind in [Husk::Pulsar, Husk::Magnetar, Husk::Twins] {
            let mut p = Pulsar::new(kind, b * 0.5, 1.0);
            let mut out = Out::default();
            let c = Ctx {
                player: b * vec2(0.3, 0.5),
                bounds: b,
                rate: 1.2,
            };
            let (mut lit, mut fronts, mut shots, mut beads) = (0, 0, 0, 0);
            for _ in 0..7200 {
                p.update(1.0 / 60.0, &c, &mut out);
                lit += out.beams.iter().filter(|b| b.active()).count();
                fronts += out.fronts.len();
                shots += out.shots.len();
                beads += p.beads().len();
                assert!(p.beads().iter().all(|q| q.is_finite() && q.distance(b * 0.5) < 200.0));
                out = Out::default();
            }
            assert!(lit > 500 && fronts > 3 && shots > 50, "{kind:?} {lit} {fronts} {shots}");
            assert!(kind != Husk::Magnetar || beads > 1000);
            let mut n = 0;
            while !p.dead() && n < 60 * 120 {
                n += 1;
                p.update(1.0 / 60.0, &c, &mut out);
                // dispara desde la izquierda, como si estuvieras ahí
                let mut q = b * vec2(0.3, 0.5);
                while q.x < b.x * 0.5 + 20.0 {
                    if p.hit(q, 1.0, 0.25, &mut out) {
                        break;
                    }
                    q.x += 3.0;
                }
            }
            assert!(p.dead(), "{kind:?} sigue vivo: {:?}", p.hp());
        }
    }
}
