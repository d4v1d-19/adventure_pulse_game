//! El retrato de una partida: un árbol que crece con lo que pasó en tu vuelo.
//!
//! El tronco sigue de verdad tus subidas y bajadas. Cada tarjeta es una rama (más ramificada
//! cuanto más rara), cada golpe una cicatriz, cada élite una flor de oro, cada jefe un nudo del
//! color de su escenario y el polvo de alrededor son tus roces. Si entraste a un coloso, de esa
//! rama cuelga una copia chiquita del árbol completo hasta ese momento, con sus propias copias
//! adentro. No hay dos iguales.

use crate::flota::Form;
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use crate::mejoras::*;
use crate::zonas::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Cosas que dejan marca.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Zone(Zone),
    Card(Upgrade),
    Hit,
    Elite,
    Boss,
    Colossus,
    /// Seguiste en otra de tus versiones.
    Ship(Form),
    /// Pasaste una prueba del Corazón.
    Crown,
}

#[derive(Clone, Copy)]
pub struct Seg {
    pub a: Vec2,
    pub b: Vec2,
    pub w: f32,
    pub c: Color,
    /// En qué momento del crecimiento aparece (0..1).
    pub at: f32,
}

#[derive(Default)]
pub struct Portrait {
    pub segs: Vec<Seg>,
    /// Hojas, flores y nudos: posición, radio, color, momento.
    pub dots: Vec<(Vec2, f32, Color, f32)>,
    pub tip: Vec2,
    /// Las naves que dejaste, posadas donde las cambiaste, y en la que terminaste.
    pub ships: Vec<(Vec2, f32, Form, f32)>,
    pub form: Form,
    /// Las coronas que te ganaste, colgadas de su rama.
    pub crowns: Vec<(Vec2, f32)>,
}

struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

const STEPS: usize = 72;

impl Portrait {
    /// `flight` son tus alturas durante la partida (0..1) y `log` lo que fue pasando.
    pub fn grow(flight: &[f32], log: &[(f32, Mark)], time: f32, grazes: u32, seed: u32) -> Portrait {
        let mut r = Dice(seed | 1);
        let mut t = Portrait::default();
        let time = time.max(1.0);
        let mean = flight.iter().sum::<f32>() / flight.len().max(1) as f32;
        let at = |i: usize| {
            if flight.is_empty() {
                return 0.0;
            }
            let x = i as f32 / STEPS as f32 * (flight.len() - 1) as f32;
            let (k, f) = (x as usize, x.fract());
            let a = flight[k];
            let b = flight[(k + 1).min(flight.len() - 1)];
            a + (b - a) * f - mean
        };
        let zone_at = |k: f32| {
            log.iter()
                .filter(|(s, _)| *s <= k * time + 0.5)
                .filter_map(|(_, m)| match m {
                    Mark::Zone(z) => Some(*z),
                    _ => None,
                })
                .next_back()
        };
        // tronco
        let mut trunk = vec![(Vec2::ZERO, -PI * 0.5)];
        for i in 0..STEPS {
            let (p, _) = trunk[i];
            let a = -PI * 0.5 + (at(i) * 2.4).clamp(-1.1, 1.1);
            trunk.push((p + Vec2::from_angle(a) / STEPS as f32, a));
        }
        let mut side = if r.next() < 0.5 { 1.0f32 } else { -1.0 };
        let mut next = 0;
        for i in 0..STEPS {
            let k = i as f32 / STEPS as f32;
            let c = zone_at(k).map_or(pal(21), |z| ramp_color(z.ramp(), 0.72));
            t.segs.push(Seg {
                a: trunk[i].0,
                b: trunk[i + 1].0,
                w: 4.0 - 2.6 * k,
                c,
                at: k * 0.85,
            });
            while next < log.len() && log[next].0 / time <= (i + 1) as f32 / STEPS as f32 {
                let m = log[next].1;
                next += 1;
                let (p, a) = trunk[i + 1];
                side = -side;
                let out = a + side * (0.85 + 0.25 * r.next());
                let born = k * 0.85;
                match m {
                    Mark::Zone(_) => {}
                    Mark::Ship(f) => {
                        // la que dejaste se queda posada en una ramita
                        let q = p + Vec2::from_angle(out) * 0.085;
                        t.segs.push(Seg {
                            a: p,
                            b: q,
                            w: 1.0,
                            c: pal(21),
                            at: born,
                        });
                        t.ships.push((q + vec2(0.0, -0.012), out, t.form, born));
                        t.form = f;
                    }
                    Mark::Card(u) => {
                        let deep = match u.rarity() {
                            Rarity::Common => 1,
                            Rarity::Rare => 2,
                            Rarity::Epic | Rarity::Pact => 3,
                            Rarity::Fusion => 4,
                        };
                        let len = 0.15 * (1.0 - 0.35 * k) + 0.012 * deep as f32;
                        t.twig(p, out, len, deep, ramp_color(u.ramp(), 0.72), born, &mut r);
                    }
                    Mark::Hit => {
                        let d = Vec2::from_angle(out);
                        let q = p + d * 0.05;
                        let e = q + rot(d, 0.9 * side) * 0.035;
                        for (a, b) in [(p, q), (q, e)] {
                            t.segs.push(Seg {
                                a,
                                b,
                                w: 2.0,
                                c: pal(8),
                                at: born,
                            });
                        }
                        t.dots.push((p, 2.0, pal(26), born));
                    }
                    Mark::Elite => {
                        let q = p + Vec2::from_angle(out) * 0.07;
                        t.segs.push(Seg {
                            a: p,
                            b: q,
                            w: 1.0,
                            c: pal(10),
                            at: born,
                        });
                        for j in 0..7 {
                            let d = Vec2::from_angle(j as f32 * TAU / 7.0);
                            t.segs.push(Seg {
                                a: q,
                                b: q + d * 0.028,
                                w: 1.0,
                                c: pal(10),
                                at: born + 0.02,
                            });
                        }
                        t.dots.push((q, 1.5, pal(19), born + 0.02));
                    }
                    Mark::Boss => {
                        t.dots.push((p, 4.0, pal(25), born));
                        t.dots.push((p, 3.0, c, born));
                        t.dots.push((p, 1.0, pal(19), born));
                    }
                    Mark::Colossus => t.fruit(p, out, side, born),
                    Mark::Crown => {
                        let q = p + Vec2::from_angle(out) * 0.095;
                        t.segs.push(Seg {
                            a: p,
                            b: q,
                            w: 1.0,
                            c: pal(10),
                            at: born,
                        });
                        t.crowns.push((q, born + 0.03));
                    }
                }
            }
        }
        t.tip = trunk[STEPS].0;
        // polvo: tus roces
        for _ in 0..(grazes / 5).min(170) {
            let i = (r.next() * STEPS as f32) as usize;
            let (p, _) = trunk[i.min(STEPS)];
            let d = r.next().sqrt() * 0.34;
            let q = p + Vec2::from_angle(r.next() * TAU) * d;
            let c = if r.next() < 0.2 { pal(29) } else { pal(17) };
            t.dots
                .push((q, 0.5, alpha(c, 0.75 - d), i as f32 / STEPS as f32 * 0.85 + 0.05));
        }
        t
    }

    #[allow(clippy::too_many_arguments)]
    fn twig(&mut self, p: Vec2, a: f32, len: f32, deep: u32, c: Color, at: f32, r: &mut Dice) {
        let q = p + Vec2::from_angle(a) * len;
        self.segs.push(Seg {
            a: p,
            b: q,
            w: if deep > 2 { 2.0 } else { 1.0 },
            c,
            at,
        });
        if deep == 0 {
            self.dots.push((q, 1.5, c, at + 0.05));
            self.dots.push((q, 0.5, pal(19), at + 0.06));
            return;
        }
        for s in [-1.0f32, 1.0] {
            let b = a + s * (0.38 + 0.3 * r.next());
            self.twig(q, b, len * (0.62 + 0.12 * r.next()), deep - 1, c, at + 0.035, r);
        }
    }

    /// El árbol entero, en chiquito, colgando de su propia rama.
    fn fruit(&mut self, p: Vec2, out: f32, side: f32, at: f32) {
        let q = p + Vec2::from_angle(out) * 0.1;
        let (k, turn) = (0.34, side * 0.95);
        let put = |v: Vec2| q + rot(v, turn) * k;
        let segs: Vec<Seg> = self
            .segs
            .iter()
            .map(|s| Seg {
                a: put(s.a),
                b: put(s.b),
                w: (s.w * 0.5).max(1.0),
                c: s.c,
                at: at + 0.05 + s.at * 0.3,
            })
            .collect();
        let dots: Vec<_> = self
            .dots
            .iter()
            .map(|(v, r, c, s)| (put(*v), (r * 0.6).max(0.5), *c, at + 0.05 + s * 0.3))
            .collect();
        self.segs.push(Seg {
            a: p,
            b: q,
            w: 1.0,
            c: pal(18),
            at,
        });
        self.segs.extend(segs);
        self.dots.extend(dots);
    }

    /// Dibuja el árbol dentro de `area`. `k` es cuánto ha crecido (0..1).
    pub fn draw(&self, atlas: &Atlas, area: Rect, k: f32, t: f32) {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for s in &self.segs {
            for p in [s.a, s.b] {
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if self.segs.is_empty() {
            return;
        }
        let size = (hi - lo).max(Vec2::splat(0.05));
        let z = ((area.w - 14.0) / size.x).min((area.h - 44.0) / size.y);
        let mid = vec2(area.x + area.w * 0.5, area.y + area.h - 10.0);
        let c = vec2((lo.x + hi.x) * 0.5, hi.y);
        // se mece apenas, como si respirara
        let put = |p: Vec2| {
            let q = (p - c) * z;
            (mid + vec2(q.x + (t * 0.9 + q.y * 0.02).sin() * q.y * -0.012, q.y)).floor() + 0.5
        };
        for (p, r, col, at) in self.dots.iter().filter(|d| d.1 < 1.0) {
            if *at < k {
                let q = put(*p);
                let tw = if ((t * 2.0 + p.x * 40.0).sin()) > 0.6 { 1.0 } else { 0.7 };
                draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(*col, col.a * tw));
                let _ = r;
            }
        }
        for s in &self.segs {
            let g = ((k - s.at) / 0.05).clamp(0.0, 1.0);
            if g > 0.0 {
                let (a, b) = (put(s.a), put(s.b));
                let b = a.lerp(b, g);
                draw_line(a.x, a.y, b.x, b.y, s.w, s.c);
            }
        }
        for (p, r, col, at) in self.dots.iter().filter(|d| d.1 >= 1.0) {
            if *at < k {
                let q = put(*p).floor();
                let r = r.round();
                draw_rectangle(q.x - r + 1.0, q.y - r, 2.0 * r - 1.0, 2.0 * r + 1.0, *col);
                draw_rectangle(q.x - r, q.y - r + 1.0, 2.0 * r + 1.0, 2.0 * r - 1.0, *col);
            }
        }
        for (q, a, f, at) in &self.ships {
            if *at < k {
                crate::dibujo_dentro::draw_pilot(atlas, *f, put(*q), *a, 0.55, WHITE);
            }
        }
        for (q, at) in &self.crowns {
            if *at < k {
                draw_icon(&iconos::CROWN, put(*q), 1.0, Ramp::Gold, 1.0);
            }
        }
        // en la raíz, el punto blanco; en la punta, donde quedó tu nave
        let q = put(Vec2::ZERO).floor();
        draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, pal(26));
        draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
        if k > 0.86 {
            let q = put(self.tip) - vec2(0.0, 9.0);
            crate::dibujo_dentro::draw_pilot(atlas, self.form, q, -PI * 0.5, 0.74, WHITE);
        }
    }
}

impl Game {
    pub fn log(&mut self, m: Mark) {
        if self.run.log.len() < 400 {
            self.run.log.push((self.run.time, m));
        }
    }

    pub fn make_portrait(&mut self) {
        let r = &self.run;
        self.portrait = Some(Portrait::grow(&r.mind.contour, &r.log, r.time, r.grazes, r.seed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_arbol_se_contiene_a_si_mismo() {
        let flight: Vec<f32> = (0..200).map(|i| 0.5 + 0.4 * (i as f32 * 0.21).sin()).collect();
        let mut log = vec![(0.0, Mark::Zone(Zone::Rust)), (1.0, Mark::Card(Upgrade::Cannon))];
        let one = Portrait::grow(&flight, &log, 300.0, 40, 5).segs.len();
        log.push((250.0, Mark::Colossus));
        let two = Portrait::grow(&flight, &log, 300.0, 40, 5).segs.len();
        // la copia trae casi todo el árbol que había hasta ese momento
        assert!(two > one + one / 2, "{one} {two}");
        for i in 0..6 {
            log.push((260.0 + i as f32 * 5.0, Mark::Colossus));
        }
        let many = Portrait::grow(&flight, &log, 300.0, 40, 5);
        assert!(many.segs.iter().all(|s| s.a.is_finite() && s.b.is_finite()));
    }
}
