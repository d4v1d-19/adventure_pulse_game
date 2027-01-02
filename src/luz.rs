//! Realidad 1982: un mundo hecho de luz.
//!
//! Aquí nadie inventó las balas. Tu nave deja una estela que dura un par de segundos y, cuando
//! la cierras, lo que quedó adentro se borra. Se juega dibujando con el dedo.

use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Segundos que dura la estela.
const LIFE: f32 = 2.7;
/// Cuántos hay que encerrar.
pub const QUOTA: u32 = 26;
const SPAN: f32 = 44.0;

struct Bug {
    pos: Vec2,
    vel: Vec2,
    kind: u8,
    t: f32,
    left: f32,
    /// Vueltas que aguanta.
    hp: u8,
    fire: f32,
    ang: f32,
}

struct Loop {
    pts: Vec<Vec2>,
    t: f32,
    n: usize,
}

#[derive(Default)]
pub struct Grid {
    trail: Vec<(Vec2, f32)>,
    loops: Vec<Loop>,
    bugs: Vec<Bug>,
    pub caught: u32,
    next: f32,
    wave: u32,
    best: usize,
    end: f32,
}

impl Grid {
    /// Distancia de `p` al bicho que estará más cerca dentro de `t` segundos.
    pub fn gap(&self, p: Vec2, t: f32) -> f32 {
        self.bugs
            .iter()
            .map(|q| (q.pos + q.vel * t).distance(p) - if q.kind == 2 { 10.0 } else { 6.0 })
            .fold(f32::MAX, f32::min)
    }

    /// Hacia dónde volar para darle la vuelta al bicho más cercano.
    pub fn orbit(&self, p: Vec2) -> Option<Vec2> {
        let q = self
            .bugs
            .iter()
            .filter(|q| q.pos.x > 30.0 && q.t > 0.8)
            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))?;
        let d = p - q.pos;
        Some(q.pos + Vec2::from_angle(d.y.atan2(d.x) + 0.9) * 27.0)
    }

    pub fn rescale(&mut self, k: Vec2) {
        for p in self.trail.iter_mut() {
            p.0 *= k;
        }
        for l in self.loops.iter_mut() {
            for p in l.pts.iter_mut() {
                *p *= k;
            }
        }
        for b in self.bugs.iter_mut() {
            b.pos *= k;
        }
    }

    pub fn left(&self, t: f32) -> f32 {
        (SPAN - t).max(0.0)
    }
}

fn crosses(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let s = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    let (u, v) = (s(a, b, c), s(a, b, d));
    let (w, z) = (s(c, d, a), s(c, d, b));
    u * v < 0.0 && w * z < 0.0
}

pub fn within(p: Vec2, poly: &[Vec2]) -> bool {
    let mut on = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            on = !on;
        }
        j = i;
    }
    on
}

fn area(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    (0..n).map(|i| poly[i].perp_dot(poly[(i + 1) % n])).sum::<f32>().abs() * 0.5
}

impl Game {
    pub fn start_grid(&mut self) {
        self.rift.grid = Grid {
            next: 0.6,
            ..Default::default()
        };
    }

    pub fn update_grid(&mut self, dt: f32) {
        let b = self.bounds;
        let t = self.rift.t;
        let me = self.player;
        let slide = self.scroll_speed * dt;
        let bs = self.bspeed();
        let mut g = std::mem::take(&mut self.rift.grid);
        self.bullets.clear();
        self.missiles.clear();

        // ── la estela se queda pegada al suelo ──
        for (p, a) in g.trail.iter_mut() {
            p.x -= slide;
            *a += dt;
        }
        g.trail.retain(|x| x.1 < LIFE);
        let last = g.trail.last().map(|x| x.0);
        if last.is_none_or(|p| p.distance(me) > 3.0) {
            g.trail.push((me, 0.0));
        }
        let n = g.trail.len();
        let mut closed = None;
        if n > 14 {
            let (a, z) = (g.trail[n - 2].0, me);
            for i in 0..n - 12 {
                let (c, d) = (g.trail[i].0, g.trail[i + 1].0);
                // también vale quedar casi tocando
                if crosses(a, z, c, d) || seg_dist(z, c, d) < 6.0 {
                    closed = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = closed {
            let pts: Vec<Vec2> = g.trail[i..].iter().map(|x| x.0).collect();
            if area(&pts) > 420.0 {
                self.meet_loop(&pts);
                let mut n = 0;
                let mut fell = Vec::new();
                g.bugs.retain_mut(|q| {
                    if !within(q.pos, &pts) {
                        return true;
                    }
                    q.hp -= 1;
                    if q.hp > 0 {
                        q.t = 0.0;
                        return true;
                    }
                    n += 1;
                    fell.push((q.pos, q.kind));
                    false
                });
                self.ebullets.retain(|e| !within(e.pos, &pts));
                for (k, (p, kind)) in fell.iter().enumerate() {
                    self.boom(
                        *p,
                        5.0 + *kind as f32 * 2.0,
                        if k % 2 == 0 { Ramp::Cyan } else { Ramp::Magenta },
                    );
                    self.spawn_gems(*p, 2 + n as u32);
                    self.add_score(200 * n as u64, *p, false);
                }
                self.run.ships += n as u32;
                g.caught += n as u32;
                let c = pts.iter().copied().sum::<Vec2>() / pts.len() as f32;
                if n > 1 {
                    self.float_text(c, format!("¡{n} DE UN TRAZO!"), Ramp::Gold);
                    self.charge_pulse(0.06 * n as f32);
                    self.shake = self.shake.max(1.5 + n as f32);
                }
                if n >= 5 && g.best < 5 {
                    // el primero grande se paga aparte
                    self.drop_cycle(c);
                    self.banner("¡QUÉ TRAZO!", "CINCO O MÁS DE UNA VEZ", Ramp::Gold);
                }
                g.best = g.best.max(n);
                self.snd(if n > 0 { Sfx::Power } else { Sfx::Dock });
                self.flash_light(c, vec3(0.3, 0.9, 1.0), 160.0, 1.6, 0.4);
                g.loops.push(Loop { pts, t: 0.0, n });
                g.trail.clear();
                g.trail.push((me, 0.0));
            }
        }
        for l in g.loops.iter_mut() {
            l.t += dt;
            for p in l.pts.iter_mut() {
                p.x -= slide;
            }
        }
        g.loops.retain(|l| l.t < 0.75);

        // ── los bichos ──
        g.next -= dt;
        if g.next <= 0.0 && t < SPAN - 3.0 && g.end <= 0.0 {
            g.wave += 1;
            g.next = 2.5;
            let n = 4 + (g.wave / 3).min(4) as usize;
            let side = g.wave % 3;
            let c = match side {
                0 => vec2(b.x * gen_range(0.4, 0.9), -12.0),
                1 => vec2(b.x + 12.0, b.y * gen_range(0.25, 0.75)),
                _ => vec2(b.x * gen_range(0.4, 0.9), b.y + 12.0),
            };
            let kind = if g.wave % 4 == 0 { 1 } else { 0 };
            for k in 0..n {
                let off = Vec2::from_angle(k as f32 * 2.4) * (6.0 + 5.0 * k as f32);
                g.bugs.push(Bug {
                    pos: c + off,
                    vel: dir_or(b * vec2(0.55, 0.5) - c, Vec2::NEG_X) * 46.0,
                    kind,
                    t: 0.0,
                    left: gen_range(0.6, 1.6),
                    hp: 1,
                    fire: gen_range(1.5, 4.0),
                    ang: gen_range(0.0, TAU),
                });
            }
            if g.wave % 5 == 4 {
                g.bugs.push(Bug {
                    pos: vec2(b.x + 16.0, b.y * gen_range(0.3, 0.7)),
                    vel: vec2(-34.0, 0.0),
                    kind: 2,
                    t: 0.0,
                    left: 1.0,
                    hp: 2,
                    fire: 1.2,
                    ang: 0.0,
                });
            }
        }
        let mut shots = Vec::new();
        for q in g.bugs.iter_mut() {
            q.t += dt;
            q.left -= dt;
            q.fire -= dt;
            q.ang += dt * if q.kind == 2 { 1.0 } else { 3.0 };
            if q.left <= 0.0 {
                q.left = gen_range(0.5, 1.3);
                let to = dir_or(me - q.pos, Vec2::NEG_X);
                q.vel = match q.kind {
                    // derivan hacia ti, a su manera
                    0 => rot(to, gen_range(-1.1, 1.1)) * gen_range(26.0, 46.0),
                    // solo saben doblar en ángulo recto
                    1 => {
                        let v = if (to.x.abs() > to.y.abs()) != (gen_range(0, 3) == 0) {
                            vec2(to.x.signum(), 0.0)
                        } else {
                            vec2(0.0, to.y.signum())
                        };
                        v * 74.0
                    }
                    _ => to * 20.0,
                };
            }
            q.pos += q.vel * dt - vec2(slide * 0.35, 0.0);
            q.pos = q.pos.clamp(vec2(-20.0, -16.0), b + 18.0);
            let on = q.pos.x > 10.0 && q.pos.x < b.x - 6.0 && q.pos.y > 10.0 && q.pos.y < b.y - 6.0;
            if q.fire <= 0.0 && on {
                q.fire = gen_range(3.4, 5.5) - if q.kind == 2 { 1.6 } else { 0.0 };
                let d = dir_or(me - q.pos, Vec2::NEG_X);
                if q.kind == 2 {
                    for k in 0..8 {
                        shots.push((q.pos, Vec2::from_angle(k as f32 * TAU / 8.0 + q.ang) * 42.0));
                    }
                } else {
                    shots.push((q.pos, d * 52.0));
                }
            }
        }
        for (p, v) in shots {
            self.enemy_shot(p, v * bs, ShotKind::Dot);
        }
        // que no se amontonen
        for i in 0..g.bugs.len() {
            for j in i + 1..g.bugs.len() {
                let d = g.bugs[i].pos - g.bugs[j].pos;
                let l = d.length();
                if l < 13.0 {
                    let p = dir_or(d, Vec2::Y) * (13.0 - l) * 0.5;
                    g.bugs[i].pos += p;
                    g.bugs[j].pos -= p;
                }
            }
        }
        let touch = g
            .bugs
            .iter()
            .any(|q| q.t > 0.4 && q.pos.distance(me) < if q.kind == 2 { 10.0 } else { 6.0 } + hitbox());

        // ── final ──
        if g.end <= 0.0 && (g.caught >= QUOTA || t > SPAN) {
            g.end = 0.01;
            let won = g.caught >= QUOTA;
            for q in std::mem::take(&mut g.bugs) {
                self.boom(q.pos, 5.0, Ramp::Cyan);
            }
            self.ebullets.clear();
            self.banner(
                if won {
                    "SISTEMA LIMPIO"
                } else {
                    "SE ACABÓ LA CORRIENTE"
                },
                format!("ENCERRASTE {}", g.caught),
                Ramp::Cyan,
            );
            self.snd(if won { Sfx::Victory } else { Sfx::Fading });
        }
        if g.end > 0.0 {
            g.end += dt;
        }
        let (done, won) = (g.end > 2.4, g.caught >= QUOTA);
        self.rift.grid = g;
        if touch {
            self.hurt_by(Blow::Swarm);
        }
        if done {
            self.close_rift(won);
        }
    }

    pub fn grid_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let g = &mut self.rift.grid;
        let mut fell = Vec::new();
        g.bugs.retain(|q| {
            let hit = (r0..r1).contains(&q.pos.distance(c)) && c.distance(q.pos) < 120.0;
            if hit {
                fell.push(q.pos);
            }
            !hit
        });
        g.caught += fell.len() as u32;
        for p in fell {
            self.boom(p, 5.0, Ramp::Cyan);
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_grid_back(&self) {
        for l in &self.rift.grid.loops {
            // el trazo se llena de luz, renglón por renglón
            let a = (1.0 - l.t / 0.75).powi(2);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for p in &l.pts {
                lo = lo.min(p.y);
                hi = hi.max(p.y);
            }
            let c = if l.n > 0 { pal(18) } else { pal(17) };
            let mut y = lo.floor();
            while y < hi {
                let mut xs: Vec<f32> = Vec::new();
                let mut j = l.pts.len() - 1;
                for i in 0..l.pts.len() {
                    let (p, q) = (l.pts[i], l.pts[j]);
                    if (p.y > y) != (q.y > y) {
                        xs.push(p.x + (y - p.y) / (q.y - p.y) * (q.x - p.x));
                    }
                    j = i;
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                let solid = (y as i32).rem_euclid(3) == 0;
                for w in xs.chunks(2).filter(|w| w.len() == 2) {
                    draw_rectangle(
                        w[0].floor(),
                        y,
                        (w[1] - w[0]).max(1.0),
                        1.0,
                        alpha(c, a * if solid { 0.75 } else { 0.30 }),
                    );
                }
                y += 1.0;
            }
            for i in 0..l.pts.len() {
                line(l.pts[i], l.pts[(i + 1) % l.pts.len()], 3.0, alpha(WHITE, a));
            }
        }
    }

    pub fn draw_grid(&self) {
        let g = &self.rift.grid;
        let t = self.time;
        for w in g.trail.windows(2) {
            let k = 1.0 - w[0].1 / LIFE;
            let c = if k > 0.5 { pal(18) } else { pal(28) };
            line(w[0].0, w[1].0, 5.0, alpha(c, 0.30 * k));
            line(w[0].0, w[1].0, 3.0, alpha(c, 0.85 * k));
            if k > 0.35 {
                line(w[0].0, w[1].0, 1.0, alpha(WHITE, k));
            }
        }
        for q in &g.bugs {
            if !self.rift_side(q.pos.x) {
                continue;
            }
            let p = q.pos;
            let (n, r, c) = match q.kind {
                0 => (3, 6.5, pal(26)),
                1 => (4, 7.5, pal(10)),
                _ => (6, 11.0, pal(28)),
            };
            let pts: Vec<Vec2> = (0..n)
                .map(|i| p + Vec2::from_angle(q.ang + i as f32 * TAU / n as f32) * r)
                .collect();
            for i in 0..n {
                draw_triangle(p, pts[i], pts[(i + 1) % n], alpha(c, 0.22));
            }
            for i in 0..n {
                line(pts[i], pts[(i + 1) % n], 3.0, alpha(c, 0.45));
                line(pts[i], pts[(i + 1) % n], 1.0, WHITE);
            }
            if q.kind == 2 {
                ring(p, 6.0 + (t * 6.0).sin(), c);
                if q.hp > 1 {
                    ring(p, 15.0, alpha(c, 0.7));
                }
            }
            draw_rectangle(p.x.floor(), p.y.floor(), 1.0, 1.0, WHITE);
        }
        let p = self.player;
        disc(p, 11.0, alpha(pal(18), 0.18 + 0.08 * (t * 12.0).sin()));
        if self.rift.t < 6.0 && g.caught == 0 {
            // una mano que enseña: una vuelta punteada alrededor de los primeros
            let c = g.bugs.iter().map(|q| q.pos).sum::<Vec2>() / g.bugs.len().max(1) as f32;
            if !g.bugs.is_empty() {
                let k = (self.rift.t * 0.6).fract();
                for i in 0..30 {
                    let u = i as f32 / 30.0;
                    if u < k {
                        let q = c + Vec2::from_angle(PI + u * TAU) * 40.0;
                        draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, alpha(WHITE, 0.7));
                    }
                }
            }
        }
    }

    pub fn grid_lights(&self, v: &mut Vec<Light>) {
        if let Some(l) = self.rift.grid.loops.last() {
            let c = l.pts.iter().copied().sum::<Vec2>() / l.pts.len() as f32;
            v.push(Light {
                pos: c,
                z: 20.0,
                radius: 150.0,
                color: vec3(0.3, 0.9, 1.0),
                intensity: 1.6 * (1.0 - l.t / 0.75),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_trazo_encierra_lo_que_tiene_adentro() {
        let sq = [vec2(0.0, 0.0), vec2(40.0, 0.0), vec2(40.0, 40.0), vec2(0.0, 40.0)];
        assert!(within(vec2(20.0, 20.0), &sq) && !within(vec2(60.0, 20.0), &sq));
        assert!((area(&sq) - 1600.0).abs() < 0.1);
        assert!(crosses(
            vec2(0.0, 0.0),
            vec2(10.0, 10.0),
            vec2(0.0, 10.0),
            vec2(10.0, 0.0)
        ));
        assert!(!crosses(vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(5.0, 5.0), vec2(9.0, 0.0)));
    }
}
