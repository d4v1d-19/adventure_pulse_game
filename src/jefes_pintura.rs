//! Los jefes de siempre, dibujados píxel por píxel.
//!
//! Aquí solo se les dice cómo están parados: cada uno tiene su lienzo en `assets/criaturas/`.

use super::*;
use crate::criaturas::{Beasts, Pose};

/// Un golpe se ve como un parpadeo: con fuego continuo no se queda en blanco.
pub fn wince(hit: f32, t: f32) -> f32 {
    if hit > 0.0 && (t * 21.0).fract() < 0.5 {
        1.0
    } else {
        0.0
    }
}

fn frac(n: &Node) -> f32 {
    (n.hp / n.max.max(0.01)).clamp(0.0, 1.0)
}

impl Excavadora {
    pub(super) fn on_canvas(&self, t: f32, o: Vec2, k: f32, big: &Beasts) {
        let (left, up) = (70.0, 66.0);
        let size = (vec2(left + 84.0, up + 33.0) * k).ceil();
        let mut q = Pose::new(size, (vec2(left, up) * k).floor(), self.t);
        let push = match self.drive {
            Drive::Charge => 1.0,
            _ if self.enter < 1.0 => 0.8,
            Drive::Warn => 0.45,
            _ => 0.12,
        };
        q.p[0] = vec4(self.aim, self.heat, self.spin, k);
        q.p[1] = vec4(0.0, frac(&self.drill), wince(self.drill.hit, t), push);
        q.p[2] = vec4(frac(&self.core), wince(self.core.hit, t), 0.0, 0.0);
        for (i, n) in self.plates.iter().chain(self.turrets.iter()).enumerate() {
            q.pts[i] = vec4(n.off.x, n.off.y, frac(n), wince(n.hit, t));
        }
        big.draw(&big.digger, self.pos * k + o, &q);
    }
}

/// Grueso de un brazo según qué tan lejos está de la campana.
const ARM: [f32; 6] = [3.9, 3.4, 2.9, 2.4, 1.9, 1.4];
const ARM_LINKS: usize = 10;

impl Medusa {
    pub(super) fn on_canvas(&self, t: f32, o: Vec2, k: f32, big: &Beasts) {
        for (i, (a, tent)) in self.roots.iter().enumerate() {
            let mut links: Vec<(Vec4, Vec4)> = Vec::with_capacity(ARM_LINKS);
            let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
            tent.walk(
                self.root_start(*a),
                *a,
                self.t,
                0,
                i as f32 * 1.3,
                &mut |tn, s, e, d| {
                    if links.len() >= ARM_LINKS || tn.grow < 0.05 {
                        return;
                    }
                    lo = lo.min(s.min(e));
                    hi = hi.max(s.max(e));
                    let d = d.min(4) as usize;
                    let tip = if tn.kids.is_empty() {
                        1.0 + (1.0 - tn.cd / 0.8).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    links.push((
                        vec4(s.x, s.y, e.x, e.y),
                        vec4(ARM[d], ARM[d + 1], wince(tn.hit, t), tip),
                    ));
                },
            );
            if links.is_empty() {
                continue;
            }
            let at = ((lo - 8.0) * k + o).floor();
            let size = ((hi - lo + 16.0) * k).ceil() + 2.0;
            let mut q = Pose::new(size, Vec2::ZERO, self.t);
            q.p[0] = vec4(0.0, 0.0, 1.0, k);
            q.p[1] = vec4(0.0, 1.0, 1.0, 0.0);
            q.p[2] = vec4(links.len() as f32, 0.0, 0.0, 0.0);
            // al cuadro, sin perder la fracción de píxel
            let z = (at - o) / k;
            for (j, (a, b)) in links.into_iter().enumerate() {
                q.pts[j] = a - vec4(z.x, z.y, z.x, z.y);
                q.pts[j + ARM_LINKS] = b;
            }
            big.draw(&big.jelly, at, &q);
        }
        let (left, up) = (56.0, 27.0);
        let size = (vec2(left + 24.0, up * 2.0) * k).ceil();
        let mut q = Pose::new(size, (vec2(left, up) * k).floor(), self.t);
        let life = frac(&self.bell);
        // se contrae justo antes de soltar su anillo
        let squeeze = (1.0 - self.ring_t / 0.5).clamp(0.0, 1.0);
        let beat = (0.5 + 0.5 * (self.t * 3.0).sin()).max(squeeze);
        q.p[0] = vec4(beat, self.look, self.roots.len() as f32 / ROOT_ANGLES.len() as f32, k);
        q.p[1] = vec4(
            0.22 * wince(self.bell.hit, t),
            0.0,
            life,
            ((0.42 - life) / 0.12).clamp(0.0, 1.0),
        );
        big.draw(&big.jelly, self.pos * k + o, &q);
    }
}

impl Nucleo {
    pub(super) fn on_canvas(&self, t: f32, o: Vec2, k: f32, big: &Beasts) {
        let r = (61.0 * k).ceil();
        let mut q = Pose::new(Vec2::splat(r * 2.0), Vec2::splat(r), self.t);
        let life = frac(&self.core);
        let red = ((0.46 - life) / 0.10).clamp(0.0, 1.0);
        // el iris se cierra un poco antes de cada ráfaga
        let open = 0.72 - 0.4 * (1.0 - self.burst_t / 0.45).clamp(0.0, 1.0) + 0.2 * red;
        q.p[0] = vec4(self.look.x, self.look.y, red, k);
        q.p[1] = vec4(wince(self.core.hit, t), life, open, 0.0);
        q.p[2] = vec4(
            self.rings[0].rot.rem_euclid(TAU),
            self.rings[1].rot.rem_euclid(TAU),
            self.rings[2].rot.rem_euclid(TAU),
            (self.t * 0.13).rem_euclid(TAU),
        );
        let mut i = 0;
        for rg in &self.rings {
            for (h, w) in rg.segs.iter().zip(rg.hit.iter()) {
                let v = (h / rg.max).clamp(0.0, 1.0);
                q.pts[i / 4][i % 4] = if v > 0.0 { v + 2.0 * wince(*w, t) } else { 0.0 };
                i += 1;
            }
        }
        big.draw(&big.eye, self.pos * k + o, &q);
    }
}

impl Leviatan {
    pub(super) fn on_canvas(&self, t: f32, o: Vec2, k: f32, big: &Beasts) {
        for sn in &self.snakes {
            if sn.segs.is_empty() {
                continue;
            }
            let turn = sn.dir.to_angle();
            if sn.ember {
                for (i, s) in sn.segs.iter().enumerate() {
                    let r = (20.0 * k).ceil();
                    let mut q = Pose::new(Vec2::splat(r * 2.0), Vec2::splat(r), self.t + i as f32);
                    let a = if i == 0 {
                        turn
                    } else {
                        dir_or(sn.segs[i - 1].pos - s.pos, sn.dir).to_angle()
                    };
                    q.p[0] = vec4(2.0, 0.0, a, k);
                    q.p[1] = vec4(0.6 * wince(s.hit, t), 0.0, 0.0, 0.0);
                    big.draw(&big.serpent, s.pos * k + o, &q);
                }
                continue;
            }
            let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
            for s in &sn.segs {
                lo = lo.min(s.pos);
                hi = hi.max(s.pos);
            }
            let n = sn.segs.len().min(crate::criaturas::LINKS);
            if n > 1 {
                let at = ((lo - 26.0) * k + o).floor();
                let size = ((hi - lo + 52.0) * k).ceil() + 2.0;
                let mut q = Pose::new(size, Vec2::ZERO, self.t);
                q.p[0] = vec4(0.0, n as f32, 0.0, k);
                let z = (at - o) / k;
                for (i, s) in sn.segs.iter().take(n).enumerate() {
                    let r = if i == 0 { 6.0 } else { sn.radius(i) };
                    let hurt = ((1.0 - s.hp / s.max.max(0.01)) * 8.0).clamp(0.0, 7.0).floor();
                    let p = s.pos - z;
                    q.pts[i] = vec4(p.x, p.y, r, hurt + 0.49 * wince(s.hit, t));
                }
                big.draw(&big.serpent, at, &q);
            }
            let head = &sn.segs[0];
            let r = (28.0 * k).ceil();
            let mut q = Pose::new(Vec2::splat(r * 2.0), Vec2::splat(r), self.t);
            q.p[0] = vec4(1.0, 0.0, turn, k);
            let breath = (1.0 - sn.breath / 0.8).clamp(0.0, 1.0);
            q.p[1] = vec4(0.5 * wince(head.hit, t), breath, 0.0, 0.0);
            big.draw(&big.serpent, head.pos * k + o, &q);
        }
    }
}

/// Un leviatán que no pelea: solo pasa. `path` va de la cabeza a la cola, ya en el mundo.
pub fn draw_serpent(big: &Beasts, path: &[Vec2], k: f32, t: f32, breath: f32) {
    let n = path.len().min(crate::criaturas::LINKS);
    if n < 3 {
        return;
    }
    let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
    for p in &path[..n] {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let at = (lo - 26.0 * k).floor();
    let size = (hi - lo + 52.0 * k).ceil() + 2.0;
    let mut q = Pose::new(size, Vec2::ZERO, t);
    q.p[0] = vec4(0.0, n as f32, 0.0, k);
    for (i, p) in path[..n].iter().enumerate() {
        let r = if i == 0 { 6.4 } else { 7.2 - 4.6 * i as f32 / n as f32 };
        let p = (*p - at) / k;
        q.pts[i] = vec4(p.x, p.y, r, 0.0);
    }
    big.draw(&big.serpent, at, &q);
    let r = (28.0 * k).ceil();
    let mut q = Pose::new(Vec2::splat(r * 2.0), Vec2::splat(r), t);
    q.p[0] = vec4(1.0, 0.0, (path[0] - path[2]).to_angle(), k);
    q.p[1] = vec4(0.0, breath, 0.0, 0.0);
    big.draw(&big.serpent, path[0], &q);
}
