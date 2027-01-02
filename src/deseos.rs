//! Realidad 11:11: la noche de los deseos.
//!
//! Un lago, montañas y una lluvia de estrellas. Las grandes queman a quien se les cruce (a ti y
//! a los demás) y avisan con un destello antes de caer; las chiquitas son chispas. De vez en
//! cuando pasa una dorada: si la alcanzas, pides un deseo. Todas dejan una brasa flotando en el
//! agua, y al final las brasas suben y dibujan algo en el cielo.

use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::flota::Form;
use crate::gfx::*;
use crate::grieta::World;
use crate::iconos::{self, draw_icon, Icon};
use crate::juego::*;
use crate::mejoras::Boost;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

/// Dónde está la orilla (fracción de la altura).
pub const SHORE: f32 = 0.66;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Spark,
    Big,
    Gold,
}

struct Falling {
    pos: Vec2,
    vel: Vec2,
    kind: Kind,
    /// Segundos de aviso antes de caer.
    warn: f32,
    /// Altura del agua donde se apaga.
    floor: f32,
    t: f32,
}

struct Splash {
    pos: Vec2,
    t: f32,
    big: bool,
}

struct Ember {
    from: Vec2,
    pos: Vec2,
}

#[derive(Default)]
pub struct Night {
    stars: Vec<Falling>,
    splashes: Vec<Splash>,
    embers: Vec<Ember>,
    next: f32,
    phrase: u32,
    golds: u32,
    /// Los tres deseos, mientras eliges: (segundos que quedan, centro). Y cuántos son esta vez:
    /// en su realidad, si todavía no te la ganas, hay un cuarto.
    wish: Option<(f32, Vec2)>,
    wishes: usize,
    pub granted: u32,
    /// Amanecer (0..1).
    pub dawn: f32,
    end: f32,
}

/// La constelación del final: tu nave, en fracción de pantalla, y qué puntos se unen.
const SHAPE: [(f32, f32); 11] = [
    (0.66, 0.30),
    (0.555, 0.215),
    (0.45, 0.13),
    (0.36, 0.06),
    (0.43, 0.215),
    (0.465, 0.30),
    (0.43, 0.385),
    (0.36, 0.54),
    (0.45, 0.47),
    (0.555, 0.385),
    (0.54, 0.30),
];
const LINKS: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 8),
    (8, 9),
    (9, 0),
    (5, 10),
    (10, 0),
];

/// Los deseos: qué dice y qué dibuja.
const WISHES: [(&str, &Icon, Ramp); 3] = [
    ("FUERZA", &iconos::SWORD, Ramp::Fire),
    ("VIDA", &iconos::CROSS, Ramp::Lime),
    ("FORTUNA", &iconos::COIN, Ramp::Gold),
];

impl Night {
    pub fn rescale(&mut self, k: Vec2) {
        for s in self.stars.iter_mut() {
            s.pos *= k;
            s.floor *= k.y;
        }
        for s in self.splashes.iter_mut() {
            s.pos *= k;
        }
        for s in self.embers.iter_mut() {
            s.from *= k;
            s.pos *= k;
        }
        if let Some((_, c)) = &mut self.wish {
            *c *= k;
        }
    }
}

impl Night {
    /// Distancia de `p` a la estrella grande que le va a pasar más cerca de aquí a `t` segundos.
    pub fn gap(&self, p: Vec2, t: f32) -> f32 {
        self.stars
            .iter()
            .filter(|s| s.kind == Kind::Big)
            .map(|s| {
                let a = s.pos + s.vel * (t - s.warn).max(0.0);
                let z = s.pos + s.vel * (t + 0.22 - s.warn).max(0.0);
                seg_dist(p, a, z) - 6.0
            })
            .fold(f32::MAX, f32::min)
    }

    /// La dorada, si ya viene cayendo; o el deseo que quede más cerca.
    pub fn prize(&self, p: Vec2) -> Option<Vec2> {
        if let Some((_, c)) = self.wish {
            return (0..self.wishes)
                .map(|i| wish_at(c, i))
                .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        }
        let s = self.stars.iter().find(|s| s.kind == Kind::Gold && s.warn <= 0.0)?;
        Some(s.pos + s.vel * 0.35)
    }
}

fn wish_at(c: Vec2, i: usize) -> Vec2 {
    // el cuarto, que solo sale en su realidad, va del otro lado
    let a = if i < 3 {
        -0.9 + i as f32 * 0.9
    } else {
        std::f32::consts::PI
    };
    c + Vec2::from_angle(a) * 58.0
}

/// El cuarto deseo: que la que vive ahí se venga contigo.
const COMPANY: (&str, &Icon, Ramp) = ("COMPAÑÍA", &iconos::NESTED, Ramp::Magenta);

fn wish_look(i: usize) -> (&'static str, &'static Icon, Ramp) {
    WISHES.get(i).copied().unwrap_or(COMPANY)
}

impl Game {
    pub fn start_night(&mut self) {
        self.rift.night = Night {
            next: 0.4,
            ..Default::default()
        };
    }

    fn drop_star(&mut self, x: f32, kind: Kind, warn: f32, slope: f32) {
        let b = self.bounds;
        let speed = match kind {
            Kind::Spark => gen_range(170.0, 260.0),
            Kind::Big => 215.0,
            Kind::Gold => 118.0,
        };
        let d = vec2(-slope, 1.0).normalize();
        self.rift.night.stars.push(Falling {
            pos: vec2(x, -14.0),
            vel: d * speed,
            kind,
            warn,
            floor: b.y * gen_range(SHORE + 0.05, 0.95),
            t: 0.0,
        });
    }

    // ───────────────────────── lluvia de estrellas en cualquier lado ─────────────────────────

    pub fn start_shower(&mut self) {
        self.rift.night = Night::default();
        self.dark_goal = self.base_dark().max(0.42);
    }

    pub fn tick_shower(&mut self, t: f32, ready: bool) -> Option<f32> {
        let b = self.bounds;
        if gen_range(0.0, 1.0) < 0.16 && t < 12.5 {
            self.drop_star(gen_range(b.x * 0.2, b.x * 1.5), Kind::Spark, 0.0, 0.85);
            self.pass_through();
        }
        if !ready || t > 11.4 {
            return None;
        }
        let n = &mut self.rift.night;
        n.phrase += 1;
        let p = n.phrase;
        let me = self.player;
        let many = 3 + (self.run.deep() * 0.5) as usize;
        match p % 3 {
            // en fila hacia ti
            0 => {
                for k in 0..many {
                    let x = me.x + me.y * 0.8 + (k as f32 - 1.0) * 58.0;
                    self.drop_star(x, Kind::Big, 0.95 + 0.18 * k as f32, 0.8);
                    self.pass_through();
                }
            }
            // un telón con un hueco
            1 => {
                let hole = gen_range(1, 6);
                for k in 0..8 {
                    if k != hole && k != hole + 1 {
                        self.drop_star(b.x * (0.12 + 0.17 * k as f32), Kind::Big, 1.15, 0.75);
                        self.pass_through();
                    }
                }
            }
            _ => {
                for _ in 0..many + 1 {
                    let x = gen_range(b.x * 0.25, b.x * 1.35);
                    self.drop_star(x, Kind::Big, gen_range(0.85, 1.7), gen_range(0.6, 1.0));
                    self.pass_through();
                }
            }
        }
        if t > 6.0 && self.rift.night.golds == 0 {
            self.rift.night.golds = 1;
            self.drop_star(b.x * gen_range(0.95, 1.2), Kind::Gold, 0.9, 1.5);
            self.pass_through();
            self.snd(Sfx::Star);
        }
        Some(1.55)
    }

    /// Aquí no hay lago: la última estrella sigue de largo.
    fn pass_through(&mut self) {
        let far = self.bounds.y + 40.0;
        if let Some(s) = self.rift.night.stars.last_mut() {
            s.floor = far;
        }
    }

    pub fn update_stars(&mut self, dt: f32) {
        let n = &self.rift.night;
        if !n.stars.is_empty() || n.wish.is_some() {
            self.star_fall(dt);
        }
    }

    /// Las que ya vienen cayendo: queman, se recogen o conceden.
    fn star_fall(&mut self, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        // en su realidad, si la que vive ahí todavía no va contigo, se puede pedir de deseo
        let company = self.rift.is(World::Night) && self.meets_in(World::Night).is_some();
        let mut n = std::mem::take(&mut self.rift.night);
        let mut fell = Vec::new();
        let mut caught = None;
        n.stars.retain_mut(|s| {
            if s.warn > 0.0 {
                s.warn -= dt;
                return true;
            }
            s.t += dt;
            s.pos += s.vel * dt;
            let r = match s.kind {
                Kind::Spark => 2.0,
                Kind::Big => 7.0,
                Kind::Gold => 11.0,
            };
            let near = s.pos.distance(player);
            if s.kind == Kind::Spark && near < 15.0 {
                fell.push((s.pos, 2));
                return false;
            }
            if s.kind == Kind::Gold && near < r + 13.0 && n.wish.is_none() {
                caught = Some(s.pos);
                return false;
            }
            if s.pos.y >= s.floor {
                if s.kind != Kind::Spark {
                    fell.push((s.pos, 1));
                } else {
                    fell.push((s.pos, 0));
                }
                return false;
            }
            s.pos.x > -30.0
        });
        for (p, k) in fell {
            if k != 2 && p.y > b.y {
                continue;
            }
            if k == 2 {
                self.spawn_gems(p, 2);
                self.parts.burst(p, Ramp::Gold, 8, 60.0, 0.4);
                self.charge_pulse(0.02);
                continue;
            }
            n.splashes.push(Splash {
                pos: p,
                t: 0.0,
                big: k == 1,
            });
            if k == 1 {
                self.flash_light(p, vec3(0.7, 0.8, 1.0), 130.0, 2.4, 0.5);
                self.shake = self.shake.max(1.6);
                self.snd(Sfx::Boom1);
                if n.embers.len() < 40 {
                    n.embers.push(Ember { from: p, pos: p });
                }
            }
        }
        for s in n.stars.iter().filter(|s| s.kind == Kind::Big && s.warn <= 0.0) {
            let tail = s.pos - s.vel * 0.05;
            self.hazards.push(Hazard {
                a: tail,
                b: s.pos,
                r: 5.5,
                trap: Trap::Star,
                blow: Blow::Rock,
                dmg: 8.0,
            });
        }
        for s in n.splashes.iter_mut() {
            s.t += dt;
        }
        n.splashes.retain(|s| s.t < 1.6);

        // el deseo
        if let Some(p) = caught {
            n.wish = Some((7.0, p.clamp(vec2(70.0, 80.0), b - vec2(80.0, 80.0))));
            n.wishes = 3 + company as usize;
            n.granted += 1;
            self.slowmo = self.slowmo.max(1.0);
            self.flash = 0.5;
            self.push_wave(p, 2.4, 380.0);
            self.parts.ring(p, Ramp::Gold, 60, 170.0, 0.9);
            self.banner("PIDE UN DESEO", "VUELA HACIA EL QUE QUIERAS", Ramp::Gold);
            self.snd(Sfx::Fusion);
            self.invuln = self.invuln.max(2.0);
        }
        if let Some((left, c)) = &mut n.wish {
            *left -= dt;
            let c = *c;
            let pick = (0..n.wishes).find(|i| wish_at(c, *i).distance(player) < 15.0);
            if let Some(i) = pick {
                let p = wish_at(c, i);
                match i {
                    // la que vive aquí baja del cielo y se va contigo
                    3 => self.earn_form(Form::Night, p),
                    0 => self.drop_card(p),
                    1 => {
                        let s = if self.raise_hull() {
                            "+1 CASCO"
                        } else {
                            "CASCO REPARADO"
                        };
                        self.float_text(p + vec2(0.0, -12.0), s, Ramp::Lime);
                        self.snd(Sfx::Repair);
                    }
                    _ => {
                        for k in 0..5 {
                            self.spawn_gems(p + Vec2::from_angle(k as f32 * 1.26) * 16.0, 14);
                        }
                        self.drop_pickup(p, Boost::random());
                    }
                }
                self.snd(Sfx::Choose);
                self.parts.ring(p, wish_look(i).2, 40, 130.0, 0.6);
                n.wish = None;
            } else if *left <= 0.0 {
                n.wish = None;
            }
        }

        self.rift.night = n;
    }

    pub fn update_night(&mut self, dt: f32) {
        let b = self.bounds;
        let t = self.rift.t;
        let player = self.player;
        // las chiquitas caen siempre, sin prisa
        if gen_range(0.0, 1.0) < dt * if t < 34.0 { 2.6 } else { 0.8 } {
            self.drop_star(gen_range(b.x * 0.15, b.x * 1.5), Kind::Spark, 0.0, 0.85);
        }
        let n = &mut self.rift.night;
        n.next -= dt;
        if n.next <= 0.0 && t > 2.4 && t < 32.0 {
            n.phrase += 1;
            let p = n.phrase;
            let storm = t > 24.0;
            n.next = if storm { 0.24 } else { 2.3 };
            if storm {
                // el cielo entero: queda un pasillo que se va moviendo
                let gap = (t * 0.9).sin() * 0.30 + 0.40;
                for k in 0..3 {
                    let u = (p as f32 * 0.381966 + k as f32 / 3.0).fract();
                    if (u - gap).abs() > 0.105 {
                        // la que cae en `u` a tu altura salió más a la derecha
                        let x = b.x * u + player.y * 0.9 + 10.0;
                        self.drop_star(x, Kind::Big, 0.62, 0.9);
                    }
                }
            } else {
                match p % 4 {
                    // una fila que se te viene encima
                    1 => {
                        for k in 0..5 {
                            let x = player.x + player.y * 0.8 + (k as f32 - 1.5) * 62.0;
                            self.drop_star(x, Kind::Big, 0.95 + 0.17 * k as f32, 0.8);
                        }
                    }
                    // de dos en dos, con hueco en medio
                    2 => {
                        for k in 0..3 {
                            for s in [-1.0, 1.0] {
                                let x = player.x + player.y * 0.7 + s * (26.0 + 14.0 * k as f32) + 34.0 * k as f32;
                                self.drop_star(x, Kind::Big, 0.9 + 0.42 * k as f32, 0.7);
                            }
                        }
                    }
                    // cortina con un agujero
                    3 => {
                        let hole = gen_range(1, 6);
                        for k in 0..8 {
                            if k != hole && k != hole + 1 {
                                self.drop_star(b.x * (0.12 + 0.17 * k as f32), Kind::Big, 1.1, 0.75);
                            }
                        }
                    }
                    _ => {
                        for _ in 0..4 {
                            let x = gen_range(b.x * 0.25, b.x * 1.35);
                            self.drop_star(x, Kind::Big, gen_range(0.8, 1.7), gen_range(0.6, 1.0));
                        }
                    }
                }
                if p % 3 == 2 && self.foes.len() < 6 {
                    // no están solos: a ellos también les caen
                    self.spawn_formation(Formation::Vee, false);
                }
            }
        }
        let n = &mut self.rift.night;
        let due = [7.0, 17.0, 30.0];
        if (n.golds as usize) < 3 && t > due[n.golds as usize] {
            n.golds += 1;
            let x = b.x * gen_range(0.95, 1.2);
            self.drop_star(x, Kind::Gold, 0.9, 1.5);
            if let Some(s) = self.rift.night.stars.last_mut() {
                s.floor = b.y * (SHORE + 0.12);
            }
            self.snd(Sfx::Star);
        }

        self.star_fall(dt);
        let mut n = std::mem::take(&mut self.rift.night);
        // el final: las brasas suben, forman la figura y amanece
        if t > 34.5 {
            n.end += dt;
            let k = ((n.end - 0.6) / 2.6).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            while n.embers.len() < SHAPE.len() {
                let p = vec2(b.x * gen_range(0.2, 0.9), b.y * gen_range(SHORE + 0.05, 0.95));
                n.embers.push(Ember { from: p, pos: p });
            }
            for (i, e) in n.embers.iter_mut().enumerate() {
                if let Some(&(x, y)) = SHAPE.get(i) {
                    let to = vec2(x * b.x, 18.0 + y * b.y);
                    let arc = vec2(0.0, -30.0 * (k * std::f32::consts::PI).sin());
                    e.pos = e.from.lerp(to, k) + arc;
                }
            }
            if n.end - dt < 4.0 && n.end >= 4.0 {
                self.banner("ERES TÚ", "ALGUIEN AQUÍ TE PUSO EN EL CIELO", Ramp::Gold);
                self.snd(Sfx::Star);
                self.fx.phase(b * vec2(0.5, 0.35));
            }
            n.dawn = ((n.end - 4.6) / 3.6).clamp(0.0, 1.0);
        }
        let done = n.end > 8.6;
        let got = n.granted > 0;
        self.rift.night = n;
        if done {
            self.close_rift(!got);
        }
    }

    pub fn night_hit(&mut self, p: Vec2, r: f32) -> bool {
        // a las chiquitas también les puedes dar
        let n = &mut self.rift.night;
        let i = n
            .stars
            .iter()
            .position(|s| s.kind == Kind::Spark && s.pos.distance(p) < 4.0 + r);
        if let Some(i) = i {
            let q = n.stars.swap_remove(i).pos;
            self.spawn_gems(q, 1);
            self.parts.burst(q, Ramp::Gold, 6, 60.0, 0.3);
        }
        i.is_some()
    }

    pub fn night_touch(&self, _p: Vec2) -> Option<Blow> {
        None
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_night_back(&self) {
        let b = self.bounds;
        let n = &self.rift.night;
        let t = self.time;
        let shore = (b.y * SHORE).floor();
        // al fondo cae el cielo entero (estas no tocan a nadie)
        let rain = (self.rift.t / 6.0).min(1.0) * (1.0 - n.dawn);
        for i in 0..22 {
            let len = 1.1 + 0.13 * (i * 7 % 11) as f32;
            let u = t / len + i as f32 * 0.618;
            let (turn, k) = (u.floor(), u.fract() * len / 0.62);
            let h = |s: f32| {
                ((turn * 12.9898 + i as f32 * 78.233 + s).sin() * 43758.547)
                    .fract()
                    .abs()
            };
            if k >= 1.0 || h(3.0) > 0.35 + 0.65 * rain {
                continue;
            }
            let a = vec2(b.x * (0.1 + 1.1 * h(1.0)), shore * 0.62 * h(2.0));
            let q = a + vec2(-0.76, 0.52) * (150.0 * k);
            if q.y > shore - 6.0 || !self.rift_side(q.x) {
                continue;
            }
            let fade = (1.0 - k) * (k * 8.0).min(1.0);
            let d = vec2(0.82, -0.57);
            line(q, q + d * 26.0, 1.0, alpha(pal(21), 0.45 * fade));
            line(q, q + d * 9.0, 1.0, alpha(WHITE, 0.8 * fade));
        }
        let mirror = |p: Vec2| {
            let w = ((p.y * 0.9 + t * 3.0).sin() * 1.5).round();
            vec2(p.x + w, shore + (shore - p.y) * 0.92)
        };
        // el reflejo de lo que cae
        for s in n.stars.iter().filter(|s| s.warn <= 0.0 && s.pos.y < shore) {
            if !self.rift_side(s.pos.x) {
                continue;
            }
            let (c, w) = match s.kind {
                Kind::Spark => (pal(21), 1.0),
                Kind::Big => (pal(18), 3.0),
                Kind::Gold => (pal(10), 4.0),
            };
            let tail = s.pos - s.vel * if s.kind == Kind::Spark { 0.06 } else { 0.22 };
            line(mirror(tail), mirror(s.pos), w, alpha(c, 0.28));
        }
        for s in &n.splashes {
            if !self.rift_side(s.pos.x) {
                continue;
            }
            let k = s.t / 1.6;
            let r = if s.big { 34.0 } else { 9.0 };
            for j in 0..if s.big { 3 } else { 1 } {
                let q = (k * 1.5 - j as f32 * 0.22).clamp(0.0, 1.0);
                if q > 0.0 && q < 1.0 {
                    flat_ring(s.pos, r * q, alpha(pal(20), 0.7 * (1.0 - q)));
                }
            }
            if s.big && s.t < 0.5 {
                // columna de luz al tocar el agua
                let a = 1.0 - s.t / 0.5;
                let h = 70.0 * (s.t / 0.12).min(1.0);
                draw_rectangle(s.pos.x.floor() - 3.0, s.pos.y - h, 7.0, h, alpha(pal(18), 0.30 * a));
                draw_rectangle(s.pos.x.floor() - 1.0, s.pos.y - h, 3.0, h, alpha(WHITE, 0.6 * a));
            }
        }
        // tu reflejo en el agua
        if self.alive && self.player.y < shore - 2.0 && self.rift_side(self.player.x) {
            let q = mirror(self.player);
            draw_triangle(
                q + vec2(8.0, 0.0),
                q + vec2(-6.0, -5.0),
                q + vec2(-6.0, 5.0),
                Color::new(0.35, 0.8, 0.95, 0.22),
            );
        }
        for (i, e) in n.embers.iter().enumerate() {
            if !self.rift_side(e.pos.x) {
                continue;
            }
            let bob = if n.end > 0.0 {
                0.0
            } else {
                (t * 1.6 + i as f32).sin() * 1.5
            };
            let p = (e.pos + vec2(0.0, bob)).floor();
            let on = i < SHAPE.len();
            let a = if on { 1.0 } else { (1.0 - n.end * 0.5).max(0.0) };
            disc(p, 3.0, alpha(pal(10), 0.35 * a));
            draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, alpha(pal(11), a));
            draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, alpha(pal(11), a));
            if on && n.end > 3.2 {
                let r = 4.0 + 1.5 * (t * 4.0 + i as f32).sin();
                line(p - vec2(r, 0.0), p + vec2(r, 0.0), 1.0, alpha(WHITE, 0.8));
                line(p - vec2(0.0, r), p + vec2(0.0, r), 1.0, alpha(WHITE, 0.8));
            }
        }
        // las líneas aparecen una por una
        let drawn = ((n.end - 3.2) * 9.0).max(0.0);
        for (i, (a, z)) in LINKS.into_iter().enumerate() {
            let k = (drawn - i as f32).clamp(0.0, 1.0);
            if k > 0.0 {
                let (p, q) = (n.embers[a].pos, n.embers[z].pos);
                line(p, p.lerp(q, k), 1.0, alpha(pal(20), 0.75));
            }
        }
    }

    pub fn draw_night(&self) {
        self.draw_stars();
    }

    pub fn draw_stars(&self) {
        let n = &self.rift.night;
        let t = self.time;
        let here = self.rift.inside().is_none();
        for s in &n.stars {
            if s.warn > 0.0 {
                if s.kind == Kind::Spark || !(here || self.rift_side(s.pos.x.min(self.bounds.x - 1.0))) {
                    continue;
                }
                // el destello que avisa y por dónde va a pasar
                let d = dir_or(s.vel, Vec2::Y);
                let c = if s.kind == Kind::Gold { pal(10) } else { pal(18) };
                let a = (1.0 - s.warn).clamp(0.15, 1.0);
                let end = s.pos + d * ((s.floor - s.pos.y) / d.y);
                crate::dibujo::dashed(s.pos, end, 4.0, t * 90.0, alpha(c, 0.42 * a));
                let q = s.pos + d * 22.0;
                let r = 5.0 + 4.0 * (t * 22.0).sin().abs();
                line(q - vec2(r, 0.0), q + vec2(r, 0.0), 1.0, WHITE);
                line(q - vec2(0.0, r), q + vec2(0.0, r), 1.0, WHITE);
                continue;
            }
            if !here && !self.rift_side(s.pos.x) {
                continue;
            }
            let d = dir_or(s.vel, Vec2::Y);
            match s.kind {
                Kind::Spark => {
                    line(s.pos - d * 13.0, s.pos, 1.0, alpha(pal(20), 0.55));
                    draw_rectangle(s.pos.x.floor(), s.pos.y.floor(), 2.0, 2.0, WHITE);
                }
                Kind::Big | Kind::Gold => {
                    let gold = s.kind == Kind::Gold;
                    let (c0, c1, c2) = if gold {
                        (pal(9), pal(10), pal(11))
                    } else {
                        (pal(16), pal(17), pal(18))
                    };
                    let len = if gold { 96.0 } else { 74.0 };
                    let long = (s.t * s.vel.length()).min(len);
                    line(s.pos - d * long, s.pos, 3.0, alpha(c0, 0.35));
                    line(s.pos - d * long * 0.7, s.pos, 5.0, alpha(c1, 0.40));
                    line(s.pos - d * long * 0.4, s.pos, 5.0, alpha(c2, 0.75));
                    line(s.pos - d * long * 0.2, s.pos, 3.0, WHITE);
                    let r = if gold { 7.0 } else { 5.0 };
                    disc(s.pos, r, c2);
                    disc(s.pos, r - 2.0, WHITE);
                    let x = r + 4.0 + 2.0 * (t * 30.0).sin();
                    line(s.pos - vec2(x, 0.0), s.pos + vec2(x, 0.0), 1.0, c2);
                    line(s.pos - vec2(0.0, x), s.pos + vec2(0.0, x), 1.0, c2);
                    if gold {
                        ring(s.pos, 13.0 + 2.0 * (t * 9.0).sin(), alpha(pal(11), 0.8));
                    }
                }
            }
        }
        if let Some((left, c)) = n.wish {
            for i in 0..n.wishes {
                let (_, icon, ramp) = wish_look(i);
                let p = wish_at(c, i).floor();
                let r = 12.0 + (t * 5.0 + i as f32).sin();
                if left < 2.0 && (t * 8.0).fract() < 0.4 {
                    continue;
                }
                disc(p, r + 1.0, pal(25));
                ring(p, r, ramp_color(ramp, 0.9));
                draw_icon(icon, p + 0.5, 1.0, ramp, 1.0);
            }
        }
    }

    /// Los nombres de los deseos (en la capa de textos).
    pub fn draw_night_labels(&self, txt: &Txt) {
        let Some((_, c)) = self.rift.night.wish else { return };
        for i in 0..self.rift.night.wishes {
            let (name, _, ramp) = wish_look(i);
            let q = self.to_view(wish_at(c, i));
            let x = (q.x - txt.width(name, 8) * 0.5).round();
            txt.draw(name, x + 1.0, q.y + 23.0, 8, pal(25));
            txt.draw(name, x, q.y + 22.0, 8, ramp_color(ramp, 0.95));
        }
    }

    pub fn night_lights(&self, v: &mut Vec<Light>) {
        for s in self.rift.night.stars.iter().filter(|s| s.warn <= 0.0) {
            let (r, c, k) = match s.kind {
                Kind::Spark => continue,
                Kind::Big => (95.0, vec3(0.55, 0.8, 1.0), 1.5),
                Kind::Gold => (130.0, vec3(1.0, 0.8, 0.35), 1.8),
            };
            v.push(Light {
                pos: s.pos,
                z: 16.0,
                radius: r,
                color: c,
                intensity: k,
            });
        }
    }
}

/// Un anillo acostado sobre el agua.
fn flat_ring(p: Vec2, r: f32, c: Color) {
    let n = (r * 2.0).clamp(10.0, 46.0) as usize;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        draw_rectangle(
            (p.x + a.cos() * r).floor(),
            (p.y + a.sin() * r * 0.32).floor(),
            2.0,
            1.0,
            c,
        );
    }
}
