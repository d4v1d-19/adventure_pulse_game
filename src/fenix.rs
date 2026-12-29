//! El Fénix: alas de fuego mientras te queda la otra vida, y lo que pasa cuando la usas.
//!
//! Al caer, el tiempo se detiene y la nave se vuelve ceniza. De la brasa sale un ave que abre las
//! alas de lado a lado de la pantalla; cuando se deshace, sales volando tú con alas gigantes y por
//! unos segundos lo que tocas arde.

use crate::criaturas::Pose;
use crate::gfx::*;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

/// Cuándo pasa cada cosa, en segundos desde la caída.
const BURST: f32 = 0.95;
const RESUME: f32 = 1.7;
const FADE: f32 = 2.4;
const END: f32 = 3.1;
/// Cuánto dura el vuelo con alas gigantes.
const FLIGHT: f32 = 6.0;

struct Rise {
    t: f32,
    at: Vec2,
    /// Ceniza: (lugar, velocidad, tamaño).
    ash: Vec<(Vec2, Vec2, f32)>,
}

#[derive(Default)]
pub struct Fenix {
    /// Alas puestas, de 0 a 1.
    wings: f32,
    rise: Option<Rise>,
    flight: f32,
    beat: f32,
    flap: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Fenix {
    /// Qué tan rápido corre el mundo mientras renaces.
    pub fn tempo(&self) -> f32 {
        self.rise.as_ref().map_or(1.0, |r| {
            if r.t < RESUME {
                0.0
            } else {
                0.25 + 0.75 * ease(RESUME, END, r.t)
            }
        })
    }

    /// Mientras es ceniza no hay nave.
    pub fn hides(&self) -> bool {
        self.rise.as_ref().is_some_and(|r| r.t < FADE + 0.2)
    }

    pub fn rising(&self) -> bool {
        self.rise.is_some()
    }

    pub fn rescale(&mut self, k: Vec2) {
        if let Some(r) = &mut self.rise {
            r.at *= k;
            for a in r.ash.iter_mut() {
                a.0 *= k;
            }
        }
    }

    /// Largo de cada ala en este momento (0: sin alas).
    fn span(&self) -> f32 {
        if let Some(r) = &self.rise {
            54.0 * ease(FADE + 0.15, END, r.t)
        } else if self.flight > 0.0 {
            30.0 + 24.0 * ease(0.0, 1.2, self.flight)
        } else {
            30.0 * self.wings
        }
    }

    pub fn lights(&self, v: &mut Vec<Light>, p: Vec2, high: f32) {
        let fire = vec3(1.0, 0.52, 0.16);
        if let Some(r) = &self.rise {
            let k = ease(BURST, BURST + 0.2, r.t) * (1.0 - ease(FADE, END, r.t));
            v.push(Light {
                pos: r.at,
                z: 40.0,
                radius: 30.0 + 0.9 * high * k,
                color: fire,
                intensity: 0.5 + 2.2 * k,
            });
        } else if self.span() > 2.0 {
            v.push(Light {
                pos: p,
                z: 18.0,
                radius: 26.0 + 2.2 * self.span(),
                color: fire,
                intensity: if self.flight > 0.0 { 1.3 } else { 0.55 },
            });
        }
    }
}

impl Game {
    /// Se acabó el casco y hay Fénix.
    pub fn rise_up(&mut self) {
        let p = self.player;
        self.run.phoenix = false;
        self.hull = ((self.hull_max + 1) / 2).max(1);
        self.invuln = 0.1;
        self.slowmo = 0.0;
        let ash = (0..70)
            .map(|_| {
                let d = rand_dir();
                (
                    p + d * gen_range(0.0, 7.0),
                    d * gen_range(8.0, 74.0),
                    gen_range(1.0, 2.6),
                )
            })
            .collect();
        self.fenix.rise = Some(Rise { t: 0.0, at: p, ash });
        self.fenix.wings = 0.0;
        self.fenix.flight = 0.0;
        self.parts.burst(p, Ramp::Fire, 26, 120.0, 0.7);
        self.fx.slam();
        self.snd(Sfx::Death);
    }

    pub fn update_fenix(&mut self, dt: f32) {
        let mut f = std::mem::take(&mut self.fenix);
        f.beat += dt;
        let goal = if self.run.phoenix && self.alive { 1.0 } else { 0.0 };
        if goal > 0.0 && f.wings < 0.02 {
            // se encienden
            self.parts.ring(self.player, Ramp::Fire, 26, 90.0, 0.5);
        }
        f.wings += (goal - f.wings) * (1.0 - (-3.0 * dt).exp());
        // aletea más fuerte cuando sube o baja
        let effort = (self.pvel.length() / 150.0).min(1.0);
        let rate = if f.flight > 0.0 { 9.0 } else { 4.4 + 3.4 * effort };
        f.flap = (f.beat * rate).sin() * (0.55 + 0.35 * effort);
        if let Some(mut r) = f.rise.take() {
            if self.step_rise(&mut r, dt) {
                f.flight = FLIGHT;
            } else {
                f.rise = Some(r);
            }
        } else if f.flight > 0.0 {
            f.flight -= dt;
            self.burn_flight(&f, dt);
        }
        // brasas que se caen de las plumas
        let span = f.span();
        if span > 3.0 && self.alive && gen_range(0.0, 1.0) < dt * (6.0 + span * if f.flight > 0.0 { 1.4 } else { 0.35 })
        {
            let s = if gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
            let q = self.player + self.ahead(vec2(-4.0, s * span * gen_range(0.35, 0.95)));
            let v = self.ahead(vec2(-gen_range(30.0, 80.0), gen_range(-12.0, 12.0)));
            self.parts.spark(q, v, 0.6, 1.4, Ramp::Fire, 1, true);
        }
        self.fenix = f;
    }

    /// Un paso del renacer; dice si ya terminó.
    fn step_rise(&mut self, r: &mut Rise, dt: f32) -> bool {
        let was = r.t;
        r.t += dt;
        let t = r.t;
        let mark = |s: f32| was < s && t >= s;
        self.player = r.at;
        self.invuln = 0.1;
        for a in r.ash.iter_mut() {
            a.1 *= (-2.2 * dt).exp();
            a.1.y += 16.0 * dt;
            a.0 += a.1 * dt;
        }
        for s in [0.16f32, 0.58] {
            if mark(s) {
                self.snd(Sfx::Beat);
            }
        }
        if t > 0.35 && t < BURST {
            // la brasa se traga lo que queda de fuego
            for _ in 0..2 {
                let d = rand_dir() * gen_range(30.0, 90.0);
                self.parts.spark(r.at + d, -d * 2.6, 0.34, 0.0, Ramp::Fire, 1, true);
            }
        }
        if mark(BURST) {
            self.pulse_ring = Some((r.at, 0.0, 900.0));
            self.flash = self.flash.max(0.55);
            self.shake = self.shake.max(14.0);
            self.push_wave(r.at, 4.2, 460.0);
            self.fx.phase(r.at);
            for (n, v) in [(60, 260.0), (50, 170.0), (40, 90.0)] {
                self.parts.burst(r.at, Ramp::Fire, n, v, 1.2);
            }
            for k in 0..3 {
                self.ring_fx(
                    r.at,
                    220.0 + 90.0 * k as f32,
                    0.9,
                    [Ramp::Gold, Ramp::Fire, Ramp::Red][k],
                );
            }
            self.flash_light(r.at, vec3(1.0, 0.62, 0.24), 420.0, 3.0, 1.2);
            self.snd(Sfx::Nova);
            self.snd(Sfx::Cry);
        }
        if mark(BURST + 0.35) {
            self.banner("RENACES", "EL FÉNIX TE DIO SU VIDA", Ramp::Fire);
        }
        if t > BURST && t < FADE {
            // las alas sacuden brasas por toda la pantalla
            let b = self.bounds;
            for _ in 0..3 {
                let s = if gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
                let q = r.at + vec2(gen_range(-60.0, 40.0), s * gen_range(0.05, 0.58) * b.y);
                self.parts.spark(
                    q,
                    vec2(-gen_range(40.0, 170.0), gen_range(-50.0, 50.0)),
                    gen_range(0.5, 1.1),
                    1.0,
                    Ramp::Fire,
                    gen_range(1, 3) as u8,
                    true,
                );
            }
        }
        if mark(FADE) {
            self.snd(Sfx::Whoosh);
        }
        if t > FADE {
            // y vuelven a ti
            for _ in 0..3 {
                let a = gen_range(0.0, TAU);
                let d = Vec2::from_angle(a) * gen_range(40.0, 130.0);
                self.parts.spark(r.at + d, -d * 2.0, 0.45, 0.0, Ramp::Gold, 1, true);
            }
        }
        if t >= END {
            self.parts.ring(r.at, Ramp::Fire, 50, 150.0, 0.6);
            return true;
        }
        false
    }

    /// Con alas gigantes no te pasa nada, y lo que tocas arde.
    fn burn_flight(&mut self, f: &Fenix, dt: f32) {
        self.invuln = self.invuln.max(0.1);
        let p = self.player;
        let before = f.flight + dt;
        if (before / 0.09).floor() > (f.flight / 0.09).floor() {
            let reach = f.span() * 0.8;
            for i in (0..self.foes.len()).rev() {
                let q = self.foes[i].ship.pos;
                if !self.foes[i].ship.dead && q.distance(p) < reach + self.foes[i].ship.reach {
                    let at = q + dir_or(p - q, Vec2::X) * (q.distance(p) - reach * 0.5).clamp(0.0, 30.0);
                    self.foe_hit(i, at, 3.2, self.ahead(vec2(60.0, 0.0)));
                    self.parts.burst(at, Ramp::Fire, 4, 90.0, 0.3);
                }
            }
            self.hit_at(p + self.ahead(vec2(16.0, 0.0)), 12.0, 3.2, self.ahead(vec2(60.0, 0.0)));
            // plumas
            for s in [-1.0f32, 1.0] {
                let d = self.ahead(Vec2::from_angle(s * gen_range(0.10, 0.62)));
                let q = p + self.ahead(vec2(2.0, s * f.span() * 0.5));
                let mut b = Bullet::new(q, d * 250.0, 0.9, 0.8 * self.run.damage);
                b.tint = 2;
                self.bullets.push(b);
            }
        }
    }

    /// Las alas de tu nave: van debajo de las balas, para no taparlas.
    pub fn draw_wings(&self, mats: &Mats) {
        let f = &self.fenix;
        let span = f.span() * self.ship_scale();
        if span < 3.0 || !self.alive {
            return;
        }
        let half = (span * 1.35).ceil();
        let mut q = Pose::new(Vec2::splat(half * 2.0), Vec2::splat(half), self.time + 3.0);
        let big = f.flight > 0.0 || f.rise.is_some();
        q.p[0] = vec4(self.heading(), f.flap, span, 0.0);
        let left = if f.flight > 0.0 {
            1.0 - ease(0.0, 0.8, f.flight)
        } else {
            0.0
        };
        q.p[1] = vec4(1.0, left * 0.9, 0.0, if big { 0.96 } else { 0.86 });
        mats.beasts
            .draw(&mats.beasts.fenix, self.player - self.ahead(vec2(3.0, 0.0)), &q);
    }

    /// La ceniza, la brasa y el ave.
    pub fn draw_rise(&self, mats: &Mats) {
        let Some(r) = &self.fenix.rise else { return };
        let b = self.bounds;
        let t = r.t;
        let shade = 0.80 * ease(0.0, 0.40, t) * (1.0 - ease(BURST, BURST + 0.55, t));
        if shade > 0.01 {
            draw_rectangle(-4.0, -4.0, b.x + 8.0, b.y + 8.0, Color::new(0.03, 0.01, 0.05, shade));
        }
        let left = 1.0 - ease(0.5, BURST, t);
        for (i, (q, _, s)) in r.ash.iter().enumerate() {
            let k = left * (0.5 + 0.5 * (i as f32 * 1.7).sin().abs());
            if k > 0.05 {
                let c = if i % 5 == 0 { pal(9) } else { pal([21, 22, 23][i % 3]) };
                draw_rectangle(q.x.floor(), q.y.floor(), s.floor(), s.floor(), alpha(c, k));
            }
        }
        if t < BURST {
            // la brasa late y se junta en un punto
            let k = ease(0.1, 0.5, t);
            let w = (1.0 + (t * 14.0).sin() * 0.25) * (3.4 - 2.2 * ease(0.62, BURST, t)) * k;
            let p = r.at.floor();
            for (r0, c) in [(3.4, pal(7)), (2.2, pal(8)), (1.4, pal(9)), (0.8, pal(11))] {
                crate::dibujo::disc(p, (w * r0).max(0.5), alpha(c, 0.35 + 0.5 * k));
            }
            draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
            return;
        }
        // las alas llegan a las dos orillas, con un poco de rebote
        let u = ((t - BURST) / 0.5).min(1.0);
        let grow = 1.0 - (1.0 - u).powi(3) * (1.0 + 1.6 * u);
        let span = (0.60 * b.y * grow).max(8.0);
        // primero se queda ahí, enorme; después cruza la pantalla y se va
        let dash = (t - FADE + 0.55).max(0.0);
        let at = r.at + self.ahead(vec2(40.0 * (t - BURST) + 820.0 * dash * dash, 0.0));
        let size = vec2(span * 2.6, span * 2.5).ceil();
        let org = vec2(span * 1.55, span * 1.25).ceil();
        let mut q = Pose::new(size, org, t * 1.4 + 2.0);
        let flap = ((t - BURST) * 4.4 + 0.4).cos() * (1.0 - 0.4 * ease(BURST, FADE, t));
        q.p[0] = vec4(self.heading(), flap, span, 1.0);
        q.p[1] = vec4(
            ease(0.0, 0.7, u),
            0.75 * ease(FADE, END, t),
            (1.0 - (t - BURST) * 4.0).clamp(0.0, 1.0),
            0.94,
        );
        if self.heading().cos() < 0.0 {
            q.org = vec2(size.x - org.x, org.y);
        }
        mats.beasts.draw(&mats.beasts.fenix, at, &q);
    }
}
