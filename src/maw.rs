//! La singularidad: el jefe del agujero negro.
//!
//! Su vida es su tamaño. Y como en los agujeros negros de verdad, mientras más chica es, más
//! caliente está y más rápido se evapora: empieza grande, roja y lenta, y termina siendo un
//! punto azul que dispara para todos lados. Se cura comiendo, así que hay que quitarle la comida
//! del camino. Las balas que regresan a ella (porque devolviste el tiempo) le hacen daño.

use crate::dibujo::{disc, line, ring};
use crate::gfx::*;
use crate::jefes::{Beam, Ctx, Jefe, Out, Shot, ShotKind};
use crate::nova::Front;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Move {
    /// Traga: jala todo lo que hay alrededor.
    Eat,
    /// Dos chorros por los polos, y luego otros dos atravesados.
    Jets,
    /// Ondas que vienen de afuera y se cierran.
    Waves,
    Rest,
}

pub struct Maw {
    pos: Vec2,
    hp: f32,
    max: f32,
    hit: f32,
    t: f32,
    enter: f32,
    level: u32,
    act: Move,
    act_t: f32,
    turn: usize,
    emit: f32,
    jet: f32,
    gulp: f32,
}

/// Color de un cuerpo según lo caliente que está (0 = rojo oscuro, 1 = azul).
fn heat_color(k: f32) -> Color {
    let stops = [
        (0.0, [0.86, 0.16, 0.08]),
        (0.35, [1.0, 0.48, 0.12]),
        (0.62, [1.0, 0.86, 0.45]),
        (0.82, [1.0, 1.0, 1.0]),
        (1.0, [0.55, 0.80, 1.0]),
    ];
    let k = k.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        let ((a, x), (b, y)) = (w[0], w[1]);
        if k <= b {
            let f = (k - a) / (b - a);
            let m = |i: usize| x[i] + (y[i] - x[i]) * f;
            return Color::new(m(0), m(1), m(2), 1.0);
        }
    }
    WHITE
}

impl Maw {
    pub fn new(hub: Vec2, k: f32) -> Maw {
        let hp = 330.0 * k;
        Maw {
            pos: hub,
            hp,
            max: hp,
            hit: 0.0,
            t: 0.0,
            enter: 0.0,
            level: 0,
            act: Move::Rest,
            act_t: 0.0,
            turn: 0,
            emit: 0.6,
            jet: gen_range(0.0, TAU),
            gulp: 0.0,
        }
    }

    fn frac(&self) -> f32 {
        (self.hp / self.max.max(0.1)).clamp(0.0, 1.0)
    }

    fn heat(&self) -> f32 {
        1.0 - self.frac()
    }

    pub fn radius(&self) -> f32 {
        (8.0 + 26.0 * self.frac().sqrt()) * (self.enter * self.enter * (3.0 - 2.0 * self.enter)).max(0.12)
            + 5.0 * self.gulp
    }

    fn long(&self) -> f32 {
        match self.act {
            Move::Eat => 5.0,
            Move::Jets => 5.4,
            Move::Waves => 4.2,
            Move::Rest => 1.8,
        }
    }

    fn next_move(&mut self) {
        const PLAN: [Move; 6] = [Move::Eat, Move::Rest, Move::Jets, Move::Waves, Move::Eat, Move::Jets];
        self.act = PLAN[self.turn % PLAN.len()];
        self.turn += 1;
        self.act_t = 0.0;
    }
}

impl Jefe for Maw {
    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        self.pos = c.bounds * 0.5;
        self.hit -= dt;
        self.gulp = (self.gulp - dt * 2.5).max(0.0);
        if self.enter < 1.0 {
            self.enter = (self.enter + dt / 1.8).min(1.0);
            return;
        }
        if dt <= 0.0 {
            // el tiempo está quieto o va hacia atrás
            return;
        }
        let far = c.bounds.length() * 0.5 + 14.0;
        let level = match self.frac() {
            f if f < 0.33 => 2,
            f if f < 0.66 => 1,
            _ => 0,
        };
        if level > self.level {
            self.level = level;
            out.shake = 8.0;
            out.shout = Some(if level == 1 {
                ("SE ENCOGE", "MIENTRAS MÁS CHICA, MÁS CALIENTE", Ramp::Gold)
            } else {
                ("SE EVAPORA", "YA NO SABE CÓMO PARAR", Ramp::Cyan)
            });
            self.act = Move::Rest;
            self.act_t = 0.0;
        }
        // radiación: chispas sueltas, más mientras más chica
        let h = self.heat();
        self.emit -= dt;
        while self.emit <= 0.0 {
            self.emit += (0.46 - 0.33 * h) / c.rate.max(0.5);
            let d = rand_dir();
            out.shots.push(Shot {
                pos: self.pos + d * (self.radius() + 2.0),
                vel: d * (46.0 + 30.0 * h),
                kind: if gen_range(0, 4) == 0 {
                    ShotKind::Orb
                } else {
                    ShotKind::Dot
                },
            });
        }
        self.act_t += dt;
        let t = self.act_t;
        let hit = |at: f32| t >= at && t - dt < at;
        match self.act {
            Move::Eat => {
                out.pull = (t / 0.8).min((self.long() - t) / 0.6).clamp(0.0, 1.0);
                if gen_range(0.0, 1.0) < dt * (3.4 + self.level as f32) && t < 3.8 {
                    let d = rand_dir();
                    let p = self.pos + d * far;
                    out.meteors.push((p, -d * gen_range(62.0, 90.0), gen_range(0, 2) as u8));
                }
            }
            Move::Jets => {
                if hit(0.1) {
                    // nunca salen apuntándote
                    let to = c.player - self.pos;
                    self.jet = to.y.atan2(to.x) + PI * 0.5 + gen_range(-0.5, 0.5);
                }
                let wide = 6.0 + 2.0 * self.level as f32;
                for (at, turn) in [(0.15f32, 0.0f32), (2.6, PI * 0.5)] {
                    if hit(at) {
                        for s in [0.0, PI] {
                            let d = Vec2::from_angle(self.jet + turn + s);
                            out.beams.push(Beam {
                                a: self.pos + d * self.radius() * 0.8,
                                b: self.pos + d * (far + 40.0),
                                warn: 1.15,
                                life: 1.35,
                                width: wide,
                                ramp: Ramp::Magenta,
                                vel: Vec2::ZERO,
                                gene: 0,
                            });
                        }
                    }
                }
                if hit(1.3) || hit(3.75) {
                    out.shake = 5.0;
                }
            }
            Move::Waves => {
                for i in 0..(2 + self.level.min(1)) {
                    if hit(0.3 + 1.25 * i as f32) {
                        let mut f = Front::ring(3, 0.35, -(66.0 + 6.0 * self.level as f32), 0.0, 3);
                        f.r = far;
                        f.spin = [0.24, -0.24][i as usize % 2];
                        out.fronts.push(f);
                    }
                }
            }
            Move::Rest => {}
        }
        if t > self.long() {
            self.next_move();
        }
    }

    fn feed(&mut self, k: f32) {
        self.hp = (self.hp + self.max * 0.011 * k).min(self.max);
        self.gulp = 1.0;
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.enter < 0.6 || self.hp <= 0.0 || p.distance(self.pos) > self.radius() + r {
            return false;
        }
        self.hp -= dmg;
        self.hit = 0.05;
        out.sparks.push((p, Ramp::Magenta));
        if self.hp <= 0.0 {
            for i in 0..6 {
                out.booms
                    .push((self.pos + rand_dir() * 9.0, 9.0 + i as f32, Ramp::Cyan));
            }
            out.gems.push((self.pos, 26));
            out.score += 2500;
        }
        true
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        v.push((self.pos, self.radius()));
    }

    fn hp(&self) -> (f32, f32) {
        (self.hp.max(0.0), self.max)
    }

    fn dead(&self) -> bool {
        self.hp <= 0.0
    }

    fn draw(&self, t: f32, shadow: Option<Color>) {
        if shadow.is_some() {
            return;
        }
        let r = self.radius();
        let h = self.heat();
        let c = heat_color(h);
        let p = self.pos;
        // halo
        for (q, a) in [(2.5, 0.05), (1.9, 0.09), (1.45, 0.16)] {
            disc(p, r * q + (t * 7.0).sin(), alpha(c, a + 0.10 * h));
        }
        // gas que cae en espiral
        let turns = 2.0 + 3.0 * h;
        for arm in 0..5 {
            let a0 = -t * turns + arm as f32 * TAU / 5.0;
            let mut prev = None;
            for i in 0..12 {
                let f = i as f32 / 11.0;
                let q = p + Vec2::from_angle(a0 + f * 2.1) * (r + 3.0 + f * f * (26.0 + 10.0 * h));
                if let Some(o) = prev {
                    line(o, q, 2.0 - f, alpha(c, 0.75 * (1.0 - f)));
                }
                prev = Some(q);
            }
        }
        // la sombra y su anillo
        let struck = self.hit > 0.0;
        disc(p, r + 2.0, if struck { WHITE } else { c });
        ring(p, r + 3.0, alpha(WHITE, 0.6 + 0.4 * (t * 9.0).sin()));
        disc(p, r, BLACK);
        if self.act == Move::Eat && self.enter >= 1.0 {
            // tiene hambre: le salen dientes
            let k = (self.act_t / 0.6).min((self.long() - self.act_t) / 0.5).clamp(0.0, 1.0);
            let n = 11;
            let bite = 0.75 + 0.25 * (t * 11.0).sin();
            for i in 0..n {
                let a = i as f32 * TAU / n as f32 + t * 0.9;
                let w = 0.20;
                let e = r + 1.0;
                let tip = r * (1.0 - 0.55 * k * bite);
                draw_triangle(
                    p + Vec2::from_angle(a - w) * e,
                    p + Vec2::from_angle(a + w) * e,
                    p + Vec2::from_angle(a) * tip,
                    c,
                );
            }
            for i in 0..3 {
                let f = 1.0 - (t * 0.9 + i as f32 / 3.0).fract();
                ring(p, r + 120.0 * f, alpha(c, 0.45 * (1.0 - f) * k));
            }
        }
        // lo que hay al fondo
        let d = 1.0 + 2.0 * h;
        disc(p, d, WHITE);
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        let c = heat_color(self.heat());
        v.push(Light {
            pos: self.pos,
            z: 28.0,
            radius: 230.0 + 60.0 * self.heat(),
            color: vec3(c.r, c.g, c.b),
            intensity: (1.2 + 1.0 * self.heat() + 0.2 * (t * 8.0).sin()) * self.enter,
        });
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        v.push(self.pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_encoge_come_y_se_evapora() {
        macroquad::rand::srand(9);
        let b = vec2(780.0, 360.0);
        let mut m = Maw::new(b * 0.5, 1.0);
        let mut out = Out::default();
        let c = Ctx {
            player: b * vec2(0.3, 0.5),
            bounds: b,
            rate: 1.0,
        };
        let (mut food, mut beams, mut fronts, mut shots) = (0, 0, 0, 0);
        for _ in 0..60 * 60 {
            m.update(1.0 / 60.0, &c, &mut out);
            food += out.meteors.len();
            beams += out.beams.len();
            fronts += out.fronts.len();
            shots += out.shots.len();
            out = Out::default();
        }
        assert!(food > 20 && beams >= 8 && fronts >= 4 && shots > 60);
        // con el tiempo quieto no hace nada
        for _ in 0..200 {
            m.update(0.0, &c, &mut out);
        }
        assert!(out.shots.is_empty() && out.beams.is_empty());
        let big = m.radius();
        m.hit(b * 0.5, 1.0, m.max * 0.5, &mut out);
        let small = m.radius();
        assert!(small < big - 5.0);
        m.feed(5.0);
        assert!(m.hp > m.max * 0.5 && m.hp < m.max);
        m.hit(b * 0.5, 1.0, m.max, &mut out);
        assert!(m.dead());
    }
}
