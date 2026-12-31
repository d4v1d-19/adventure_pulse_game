//! Dibujo de las élites, los eventos y los acontecimientos de `acontecimientos.rs`.

use crate::acontecimientos::*;
use crate::dibujo::{dashed, disc, line, ring};
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use crate::mejoras::*;
use crate::naves::*;
use crate::zonas::Zone;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Rayo en zigzag entre dos puntos.
fn bolt(a: Vec2, b: Vec2, seed: u32, w: f32, c: Color) {
    let mut s = seed;
    let mut rnd = || {
        s = s.wrapping_mul(1103515245).wrapping_add(12345);
        ((s >> 16) & 0x7fff) as f32 / 32767.0 - 0.5
    };
    let n = ((a.distance(b) / 9.0) as usize).clamp(2, 24);
    let side = rot(dir_or(b - a, Vec2::X), PI * 0.5);
    let mut prev = a;
    for k in 1..=n {
        let f = k as f32 / n as f32;
        let mut q = a.lerp(b, f);
        if k < n {
            q += side * rnd() * 9.0;
        }
        line(prev, q, w, c);
        prev = q;
    }
}

/// Medio grosor de una rama según su nivel.
const GIRTH: [f32; 6] = [5.2, 4.2, 3.1, 2.2, 1.5, 0.9];

/// Un tramo que se adelgaza de `wa` a `wb` (medios grosores).
fn taper(a: Vec2, b: Vec2, wa: f32, wb: f32, c: Color) {
    let d = dir_or(b - a, Vec2::X);
    band(a, b, vec2(-wa, wa), vec2(-wb, wb), d.perp(), c);
}

/// Una franja a lo largo de un tramo: de `wa.x` a `wa.y` en un extremo y de `wb.x` a `wb.y` en el
/// otro, medidos hacia `n`.
fn band(a: Vec2, b: Vec2, wa: Vec2, wb: Vec2, n: Vec2, c: Color) {
    let (p, q, r, s) = (a + n * wa.x, a + n * wa.y, b + n * wb.x, b + n * wb.y);
    draw_triangle(p, q, r, c);
    draw_triangle(q, r, s, c);
}

/// De qué están hechas las ramas que crecen en cada lugar.
struct Bark {
    /// Contorno, sombra, cuerpo y luz.
    skin: [Color; 4],
    /// Hoja: sombra, cuerpo y nervadura.
    leaf: [Color; 3],
    /// Pétalo oscuro, pétalo claro y centro.
    petal: [Color; 3],
}

impl Bark {
    fn of(z: Zone) -> Bark {
        let (skin, leaf, petal) = match z {
            // madera viva
            Zone::Eden => ([6, 5, 4, 3], [15, 14, 12], [28, 29, 11]),
            // brasas: la corteza deja ver lo que arde adentro
            Zone::Corona | Zone::Rust | Zone::Nova => ([25, 6, 7, 9], [6, 7, 10], [8, 10, 19]),
            // coral frío
            Zone::Sea | Zone::Crystal | Zone::Station => ([25, 24, 16, 17], [24, 16, 18], [17, 18, 19]),
            _ => ([25, 27, 28, 29], [25, 27, 29], [28, 29, 11]),
        };
        Bark {
            skin: skin.map(pal),
            leaf: leaf.map(pal),
            petal: petal.map(pal),
        }
    }

    /// Un tramo con volumen: sombra del lado de abajo, filo de luz y nudos.
    fn limb(&self, a: Vec2, q: Vec2, depth: u32, hit: bool, t: f32) {
        let (w, z) = (GIRTH[depth.min(4) as usize], GIRTH[(depth as usize + 1).min(5)]);
        if hit {
            taper(a, q, w, z, WHITE);
            disc(q, z, WHITE);
            return;
        }
        let d = dir_or(q - a, Vec2::X);
        // hacia dónde queda la luz (arriba a la izquierda)
        let n = if d.perp().dot(vec2(-0.45, -0.9)) >= 0.0 {
            d.perp()
        } else {
            -d.perp()
        };
        taper(a, q, w, z, self.skin[2]);
        disc(q, z, self.skin[2]);
        band(a, q, vec2(-w, -0.25 * w), vec2(-z, -0.25 * z), n, self.skin[1]);
        if w > 1.6 {
            band(
                a,
                q,
                vec2(0.42 * w, 0.86 * w),
                vec2(0.42 * z, 0.86 * z),
                n,
                self.skin[3],
            );
        }
        // nudos y grietas de la corteza, siempre en el mismo lugar de la rama
        let len = q.distance(a);
        let steps = (len / 5.0) as i32;
        for i in 1..steps {
            let u = i as f32 / steps as f32;
            let g = w + (z - w) * u;
            let seed = (i * 7 + depth as i32 * 13) % 5;
            let c = a + d * (len * u + seed as f32 - 2.0);
            if g > 2.0 {
                let c0 = c + n * g * (0.35 - 0.3 * seed as f32 * 0.5);
                draw_rectangle(c0.x.floor(), c0.y.floor(), 2.0, 1.0, self.skin[0]);
                let c1 = c0 - vec2(0.0, 1.0);
                draw_rectangle(c1.x.floor(), c1.y.floor(), 1.0, 1.0, self.skin[3]);
            } else if seed == 2 {
                draw_rectangle(c.x.floor(), c.y.floor(), 1.0, 1.0, self.skin[3]);
            }
        }
        // la savia sube brillando
        let s = (t * 0.55 + depth as f32 * 0.21).fract();
        if w > 2.0 && s < 0.9 {
            let c = (a + (q - a) * s).floor();
            draw_rectangle(c.x, c.y, 2.0, 1.0, self.petal[1]);
        }
    }

    /// Hojas a los lados, que el viento mueve.
    fn leaves(&self, a: Vec2, q: Vec2, depth: u32, grow: f32, t: f32) {
        if depth == 0 || grow < 0.45 {
            return;
        }
        let d = dir_or(q - a, Vec2::X);
        let k = ((grow - 0.45) / 0.4).min(1.0);
        for (i, u) in [0.35f32, 0.72].into_iter().enumerate() {
            let side = if (i as u32 + depth) % 2 == 0 { 1.0 } else { -1.0 };
            let sway = 0.22 * (t * 2.3 + a.x * 0.03 + i as f32 * 1.7).sin();
            let g = rot(d, side * (0.95 + sway));
            let from = a + (q - a) * u + g * GIRTH[(depth as usize).min(4)] * 0.8;
            let l = (8.5 - 0.9 * depth as f32) * k;
            let (mid, tip) = (from + g * l * 0.45, from + g * l);
            // contorno, mitad en sombra y mitad con luz
            taper(from, mid, 0.8, 3.0, self.skin[0]);
            taper(mid, tip + g, 3.0, 0.5, self.skin[0]);
            taper(from, mid, 0.4, 2.1, self.leaf[0]);
            taper(mid, tip, 2.1, 0.3, self.leaf[0]);
            let n = if g.perp().y < 0.0 { g.perp() } else { -g.perp() };
            band(from, mid, vec2(0.0, 0.4), vec2(0.0, 2.1), n, self.leaf[1]);
            band(mid, tip, vec2(0.0, 2.1), vec2(0.0, 0.3), n, self.leaf[1]);
            line(from, mid + g * l * 0.2, 1.0, self.leaf[2]);
        }
    }

    /// Una flor de cinco pétalos en la punta: abre al terminar de crecer y late.
    fn flower(&self, p: Vec2, open: f32, t: f32) {
        let beat = 0.5 + 0.5 * (t * 3.0 + p.x * 0.07).sin();
        let r = (2.0 + 1.1 * open + 0.4 * beat) * open.max(0.4);
        let turn = p.x * 0.05 + 0.18 * (t * 1.3).sin();
        let at = |i: i32, k: f32| p + Vec2::from_angle(turn + i as f32 * TAU / 5.0) * k;
        for i in 0..5 {
            disc(at(i, r * 1.25), r * 0.95 + 1.0, self.skin[0]);
        }
        for i in 0..5 {
            let c = at(i, r * 1.25);
            disc(c, r * 0.95, self.petal[0]);
            // el lado de cada pétalo que mira a la luz
            disc(c + vec2(-0.6, -0.8), r * 0.55, self.petal[1]);
        }
        disc(p, r * 0.62, self.skin[0]);
        disc(p, r * 0.45, self.petal[2]);
        if beat > 0.7 {
            draw_rectangle(p.x.floor(), p.y.floor() - 1.0, 1.0, 1.0, WHITE);
        }
    }
}

impl Game {
    // ───────────────────────── luces ─────────────────────────

    pub fn extra_lights(&self, v: &mut Vec<Light>) {
        let t = self.time;
        let b = self.bounds;
        let x = &self.x;
        if x.pocket > 0.0 {
            // la dimensión del portal: focos de colores que dan vueltas
            for k in 0..5 {
                let a = t * 0.9 + k as f32 * TAU / 5.0;
                let h = t * 1.7 + k as f32 * 1.3;
                v.push(Light {
                    pos: vec2(b.x * (0.5 + 0.42 * a.cos()), b.y * (0.5 + 0.4 * (a * 1.3).sin())),
                    z: 30.0,
                    radius: 210.0,
                    color: vec3(
                        0.6 + 0.4 * h.sin(),
                        0.35 + 0.3 * (h + 2.1).sin(),
                        0.8 + 0.2 * (h + 4.2).sin(),
                    ),
                    intensity: 2.6,
                });
            }
        }
        for f in self.foes.iter().filter(|f| f.role == Role::Elite) {
            v.push(Light {
                pos: f.ship.pos,
                z: 24.0,
                radius: 105.0,
                color: vec3(1.0, 0.25, 0.4),
                intensity: 1.2 + 0.3 * (t * 4.0).sin(),
            });
        }
        for c in x.comets.iter().filter(|c| c.warn <= 0.0) {
            v.push(Light {
                pos: c.pos,
                z: 16.0,
                radius: 170.0,
                color: vec3(1.0, 0.6, 0.2),
                intensity: 2.4,
            });
        }
        for s in &x.suns {
            let k = (s.t / SUN_LIFE).min(1.0);
            v.push(Light {
                pos: s.pos,
                z: 14.0,
                radius: 60.0 + 80.0 * k,
                color: vec3(1.0, 0.55 + 0.3 * k, 0.15 + 0.4 * k),
                intensity: 0.9 + 1.4 * k,
            });
        }
        for a in x.plasma.iter().filter(|a| a.grow() > 0.1) {
            v.push(Light {
                pos: vec2(
                    a.x + a.w * 0.5,
                    if a.top { a.h * a.grow() } else { b.y - a.h * a.grow() },
                ),
                z: 18.0,
                radius: 110.0,
                color: vec3(1.0, 0.45, 0.12),
                intensity: 1.5 * a.grow(),
            });
        }
        if let Some(r) = &x.twin {
            v.push(Light {
                pos: r.pos,
                z: 22.0,
                radius: 95.0,
                color: vec3(1.0, 0.35, 0.85),
                intensity: 1.2,
            });
        }
        if let Some(f) = &x.friend {
            v.push(Light {
                pos: f.ship.pos,
                z: 22.0,
                radius: 100.0,
                color: vec3(0.75, 0.95, 1.0),
                intensity: 1.2,
            });
        }
        if let Some(s) = &x.shop {
            v.push(Light {
                pos: s.pos - vec2(40.0, 0.0),
                z: 26.0,
                radius: 150.0,
                color: vec3(1.0, 0.82, 0.4),
                intensity: 0.85,
            });
        }
        if let Some(g) = &x.portal {
            v.push(Light {
                pos: g.pos,
                z: 20.0,
                radius: 130.0,
                color: vec3(0.95, 0.35, 1.0),
                intensity: 1.6 + 0.4 * (t * 5.0).sin(),
            });
        }
        if let Some(d) = &x.dice {
            v.push(Light {
                pos: d.pos,
                z: 22.0,
                radius: 85.0,
                color: vec3(1.0, 0.85, 0.4),
                intensity: 1.2,
            });
        }
        for c in &self.cards {
            v.push(Light {
                pos: c.pos,
                z: 18.0,
                radius: 85.0,
                color: vec3(1.0, 0.8, 0.35),
                intensity: 1.5 + 0.5 * (t * 6.0).sin(),
            });
        }
    }

    pub fn extra_glow(&self, spot: &dyn Fn(Vec2, f32, Color)) -> usize {
        let x = &self.x;
        let mut n = 0;
        for m in &x.mines {
            let k = if m.fuse > 0.0 { 0.9 } else { 0.4 };
            spot(m.pos, 16.0, Color::new(1.0, 0.2, 0.2, k));
            n += 1;
        }
        for f in &x.fish {
            spot(f.pos, 16.0, Color::new(0.2, 0.8, 1.0, 0.55));
            n += 1;
        }
        for a in x.plasma.iter().filter(|a| a.grow() > 0.1) {
            for p in a.points(self.bounds, false).iter().step_by(2) {
                spot(*p, 24.0, Color::new(1.0, 0.45, 0.1, 0.6));
                n += 1;
            }
        }
        for s in &x.stars {
            spot(s.pos, 30.0, Color::new(1.0, 0.9, 0.5, 0.9));
            n += 1;
        }
        for z in &self.zaps {
            spot(z.b, 22.0, Color::new(0.4, 0.9, 1.0, 0.7));
            n += 1;
        }
        if self.temp(Boost::Laser) && self.alive {
            let mut guns = vec![(self.player, self.aim)];
            if self.temp(Boost::Twin) {
                guns.push((self.twin_pos(), self.twin_aim()));
            }
            let area = Rect::new(-10.0, -10.0, self.bounds.x + 20.0, self.bounds.y + 20.0);
            for (g, a) in guns {
                let d = Vec2::from_angle(a);
                let mut p = g + d * 10.0;
                while area.contains(p) {
                    spot(p, 20.0, Color::new(0.5, 1.0, 0.4, 0.55));
                    p += d * 22.0;
                    n += 1;
                }
            }
        }
        n
    }

    // ───────────────────────── debajo de las naves ─────────────────────────

    pub fn draw_extra_ground(&self) {
        let t = self.time;
        let b = self.bounds;
        let x = &self.x;
        // rieles del tren
        if let Some((y, k)) = x.rails.filter(|_| x.pocket <= 0.0) {
            let w = b.x * k;
            let off = self.scroll % 9.0;
            let mut px = -off;
            while px < w {
                draw_rectangle(px.floor(), (y - 8.0).floor(), 3.0, 16.0, alpha(pal(6), 0.8));
                px += 9.0;
            }
            for d in [-6.0, 5.0] {
                draw_rectangle(0.0, (y + d).floor(), w, 1.0, pal(21));
                draw_rectangle(0.0, (y + d).floor() + 1.0, w, 1.0, pal(23));
            }
        }
        // aviso de los cometas
        for c in x.comets.iter().filter(|c| c.warn > 0.0) {
            if (c.warn * 9.0).fract() < 0.6 {
                let d = dir_or(c.vel, Vec2::NEG_X);
                let side = rot(d, PI * 0.5) * 11.0;
                let far = c.pos + d * (b.x + 260.0);
                dashed(c.pos + side, far + side, 6.0, t * 60.0, pal(9));
                dashed(c.pos - side, far - side, 6.0, t * 60.0, pal(9));
                line(c.pos, far, 1.0, alpha(pal(8), 0.5));
            }
        }
        // arcos de plasma por salir
        for a in x.plasma.iter().filter(|a| a.t < PLASMA_WARN) {
            if (a.t * 9.0).fract() < 0.6 {
                let pts = a.points(b, true);
                for (i, w) in pts.windows(2).enumerate() {
                    if i % 2 == 0 {
                        line(w[0], w[1], 1.0, pal(9));
                    }
                }
            }
        }
        // carril del mercader
        if let Some(s) = &x.shop {
            if s.open() {
                for i in 0..s.items.len() {
                    if s.items[i].sold {
                        continue;
                    }
                    let p = s.item_pos(i, b);
                    line(
                        p + vec2(12.0, 0.0),
                        vec2(s.pos.x - 14.0, s.pos.y),
                        1.0,
                        alpha(pal(10), 0.35),
                    );
                }
            }
        }
    }

    // ───────────────────────── a la altura de las naves ─────────────────────────

    pub fn draw_extra(&self, atlas: &Atlas) {
        let t = self.time;
        let b = self.bounds;
        let x = &self.x;

        let bark = Bark::of(self.run.zone);
        for c in &x.corals {
            let Some(r) = &c.root else { continue };
            // primero todo el contorno, para que las uniones no se vean cosidas
            r.walk(c.base, c.ang, 0, &mut |a, q, d, _| {
                let (w, z) = (GIRTH[d.min(4) as usize], GIRTH[(d as usize + 1).min(5)]);
                taper(a, q, w + 1.2, z + 1.2, bark.skin[0]);
                disc(q, z + 1.2, bark.skin[0]);
            });
            r.walk(c.base, c.ang, 0, &mut |a, q, d, tw| bark.limb(a, q, d, tw.hit > 0.0, t));
            r.walk(c.base, c.ang, 0, &mut |a, q, d, tw| {
                bark.leaves(a, q, d, tw.grow, t);
                if tw.kids.is_empty() && tw.grow > 0.8 {
                    bark.flower(q, ((tw.grow - 0.8) * 5.0).min(1.0), t);
                }
            });
        }

        for m in &x.mines {
            let armed = m.fuse > 0.0 && (t * 18.0).fract() < 0.5;
            let p = m.pos.floor();
            for k in 0..4 {
                let q = p + Vec2::from_angle(m.t * 1.4 + k as f32 * PI * 0.5) * 6.0;
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, pal(20));
            }
            disc(p, 5.0, pal(25));
            disc(p, 4.0, if armed { WHITE } else { pal(21) });
            disc(p, 2.5, pal(24));
            let c = if armed || (t * 2.4 + m.t).fract() < 0.3 {
                pal(8)
            } else {
                pal(7)
            };
            draw_rectangle(p.x - 1.0, p.y - 1.0, 2.0, 2.0, c);
            if m.fuse > 0.0 {
                ring(m.pos, 23.0, alpha(pal(8), if armed { 0.8 } else { 0.35 }));
            }
        }

        for f in &x.fish {
            let d = dir_or(f.vel, Vec2::NEG_X);
            let side = rot(d, PI * 0.5);
            let p = f.pos;
            let wag = (t * 16.0 + p.x * 0.2).sin() * 2.0;
            line(p - d * 6.0 + side * wag, p, 3.0, pal(25));
            line(p - d * 6.0 + side * wag, p, 1.0, pal(18));
            draw_rectangle(p.x.floor() - 3.0, p.y.floor() - 2.0, 7.0, 5.0, pal(25));
            draw_rectangle(p.x.floor() - 2.0, p.y.floor() - 1.0, 5.0, 3.0, pal(18));
            draw_rectangle(p.x.floor() - 2.0, p.y.floor() - 1.0, 5.0, 1.0, pal(19));
            let e = (p + d * 2.0).floor();
            draw_rectangle(e.x, e.y, 1.0, 1.0, pal(8));
        }

        for s in &x.suns {
            let r = s.radius();
            let k = (s.t / SUN_LIFE).min(1.0);
            let hot = k > 0.78 && (t * 14.0).fract() < 0.5;
            let n = 9;
            for i in 0..n {
                let a = t * 1.3 + i as f32 * TAU / n as f32;
                let l = r + 3.0 + (t * 9.0 + i as f32 * 2.0).sin() * 2.0;
                let c = s.pos + Vec2::from_angle(a) * l;
                let e = rot(Vec2::from_angle(a), PI * 0.5) * 2.0;
                let m = s.pos + Vec2::from_angle(a) * r * 0.8;
                draw_triangle(m - e, m + e, c, pal(9));
            }
            disc(s.pos, r + 1.0, pal(7));
            disc(s.pos, r, if s.hit > 0.0 || hot { WHITE } else { pal(9) });
            if s.hit <= 0.0 && !hot {
                disc(s.pos, r * 0.72, pal(10));
                disc(s.pos - vec2(r * 0.15, r * 0.15), r * 0.4, pal(11));
            }
        }

        for c in x.comets.iter().filter(|c| c.warn <= 0.0) {
            let d = dir_or(c.vel, Vec2::NEG_X);
            let side = rot(d, PI * 0.5);
            for (l, w, col) in [(104.0, 12.0, pal(7)), (72.0, 9.0, pal(9)), (44.0, 6.0, pal(10))] {
                let fl = l + (t * 40.0).sin() * 5.0;
                draw_triangle(c.pos + side * w, c.pos - side * w, c.pos - d * fl, col);
            }
            atlas.begin();
            let coat = Coat {
                hull: pal(9),
                trim: pal(11),
                beat: 0.0,
            };
            atlas.hull(METEOR_FIRST + 6, c.pos, t * 7.0, &coat);
            atlas.end();
        }

        for a in &x.plasma {
            let g = a.grow();
            if g <= 0.02 {
                continue;
            }
            let pts = a.points(b, false);
            for (w, c) in [(7.0, pal(7)), (5.0, pal(9)), (3.0, pal(10)), (1.0, WHITE)] {
                for q in pts.windows(2) {
                    line(q[0], q[1], w, c);
                }
            }
        }

        if let Some(f) = &x.friend {
            let look = Look {
                theme: f.ship.theme,
                mode: Paint::Normal,
                shadow: BLACK,
                time: t,
                fade: if f.hit > 0.0 { 0.5 } else { 1.0 },
            };
            atlas.begin();
            f.ship.draw(atlas, &look);
            atlas.end();
            let (p, w) = (f.ship.pos, 30.0);
            let y = (p.y - f.ship.reach - 9.0).floor();
            draw_rectangle((p.x - w * 0.5).floor() - 1.0, y - 1.0, w + 2.0, 4.0, pal(25));
            draw_rectangle((p.x - w * 0.5).floor(), y, (w * f.hp / f.max).round(), 2.0, pal(18));
            ring(p, f.ship.reach + 4.0 + (t * 4.0).sin(), alpha(pal(18), 0.5));
        }

        if let Some(s) = &x.shop {
            // nave mercante: casco dorado con toldo a rayas
            let p = s.pos.floor();
            draw_rectangle(p.x - 13.0, p.y - 17.0, 40.0, 35.0, pal(25));
            draw_rectangle(p.x - 12.0, p.y - 16.0, 38.0, 33.0, pal(5));
            draw_rectangle(p.x - 12.0, p.y - 16.0, 38.0, 3.0, pal(3));
            draw_rectangle(p.x - 12.0, p.y + 13.0, 38.0, 4.0, pal(6));
            for k in 0..6 {
                let y = p.y - 16.0 + k as f32 * 5.5;
                draw_rectangle(p.x - 17.0, y, 6.0, 5.5, if k % 2 == 0 { pal(10) } else { pal(19) });
            }
            draw_rectangle(p.x - 4.0, p.y - 9.0, 22.0, 18.0, pal(25));
            draw_rectangle(p.x - 3.0, p.y - 8.0, 20.0, 16.0, pal(16));
            draw_icon(&iconos::COIN, s.pos + vec2(7.0, 0.0), 1.0, Ramp::Gold, 1.0);
            let fl = 5.0 + (t * 24.0).sin().abs() * 5.0;
            for d in [-10.0, 6.0] {
                draw_rectangle(p.x + 26.0, p.y + d, fl, 4.0, pal(9));
                draw_rectangle(p.x + 26.0, p.y + d + 1.0, fl * 0.5, 2.0, pal(11));
            }
            if s.t > 1.0 {
                for (i, it) in s.items.iter().enumerate() {
                    if it.sold {
                        continue;
                    }
                    let q = s.item_pos(i, b) + vec2(0.0, (t * 2.6 + i as f32).sin() * 1.5);
                    let can = self.run.sparks >= it.price;
                    let (icon, ramp) = match it.ware {
                        Ware::Card => (&iconos::CARD, Ramp::Gold),
                        Ware::Repair => (Boost::Repair.icon(), Boost::Repair.ramp()),
                        Ware::Temp(k) => (k.icon(), k.ramp()),
                    };
                    let e = if can { ramp_color(ramp, 0.75) } else { pal(22) };
                    draw_rectangle(q.x.floor() - 9.0, q.y.floor() - 9.0, 19.0, 19.0, pal(25));
                    draw_rectangle(q.x.floor() - 8.0, q.y.floor() - 8.0, 17.0, 17.0, e);
                    draw_rectangle(q.x.floor() - 7.0, q.y.floor() - 7.0, 15.0, 15.0, pal(24));
                    draw_icon(icon, q.floor() + 0.5, 1.0, ramp, if can { 1.0 } else { 0.45 });
                }
            }
        }

        if let Some(g) = &x.portal {
            let p = g.pos;
            for k in (0..6).rev() {
                let r = 4.0 + k as f32 * 2.6 + (t * 6.0 + k as f32).sin();
                let c = [pal(19), pal(29), pal(28), pal(27), pal(16), pal(25)][k];
                disc(p, r, c);
            }
            for k in 0..10 {
                let a = -t * 3.0 + k as f32 * TAU / 10.0;
                let r = 20.0 + (t * 3.0 + k as f32 * 1.3).sin() * 3.0;
                let q = p + Vec2::from_angle(a) * r;
                draw_rectangle(
                    q.x.floor(),
                    q.y.floor(),
                    2.0,
                    2.0,
                    pal(if k % 2 == 0 { 28 } else { 18 }),
                );
            }
        }

        if let Some(d) = &x.dice {
            draw_die(d, t);
        }

        for s in &x.stars {
            let c = s.pos.floor();
            for k in 0..4 {
                let a = t * 8.0 + k as f32 * PI * 0.5;
                line(c, c + Vec2::from_angle(a) * 6.0, 1.0, pal(11));
            }
            draw_rectangle(c.x - 1.0, c.y - 1.0, 3.0, 3.0, WHITE);
        }

        for c in &self.cards {
            let p = (c.pos + vec2(0.0, (c.t * 3.0).sin() * 2.0)).floor();
            // gira como una moneda
            let w = ((c.t * 2.6).cos().abs() * 13.0).max(2.0).floor();
            for k in 0..8 {
                let a = t * 1.5 + k as f32 * TAU / 8.0;
                let q = p + Vec2::from_angle(a) * (15.0 + (t * 5.0 + k as f32).sin() * 2.0);
                draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, pal(11));
            }
            draw_rectangle((p.x - w * 0.5).floor() - 1.0, p.y - 10.0, w + 2.0, 19.0, pal(25));
            draw_rectangle((p.x - w * 0.5).floor(), p.y - 9.0, w, 17.0, pal(10));
            if w > 7.0 {
                draw_rectangle((p.x - w * 0.5).floor() + 1.0, p.y - 8.0, w - 2.0, 15.0, pal(7));
                draw_icon(&iconos::NOVA, p + vec2(0.0, -0.5), 1.0, Ramp::Gold, 1.0);
            }
        }

        // reflejo
        if let Some(r) = &x.twin {
            let c = if r.hit > 0.0 {
                WHITE
            } else {
                Color::new(1.0, 0.45, 0.85, 1.0)
            };
            atlas.draw(self.run.form.hull(), r.pos, PI - self.bank, c);
            let p = r.pos.floor();
            draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, pal(25));
            draw_rectangle(p.x, p.y, 1.0, 1.0, pal(18));
            let w = 22.0;
            draw_rectangle(p.x - w * 0.5, p.y - 14.0, w, 2.0, pal(24));
            draw_rectangle(
                p.x - w * 0.5,
                p.y - 14.0,
                (w * r.hp / r.max).round().max(0.0),
                2.0,
                pal(28),
            );
        }
    }

    // ───────────────────────── tus ventajas a la vista ─────────────────────────

    pub fn draw_temps(&self, atlas: &Atlas) {
        let t = self.time;
        let p = self.player;
        let b = self.bounds;
        let mut guns = vec![(p, self.aim)];
        if self.temp(Boost::Twin) {
            let q = self.twin_pos();
            let k = 0.75 + 0.2 * (t * 8.0).sin();
            let hull = self.run.form.hull();
            atlas.draw(hull, q, self.twin_aim() - self.bank, Color::new(1.0, 0.6, 0.95, k));
            if (t * 6.0).fract() < 0.5 {
                dashed(p + vec2(0.0, 9.0), q, 2.0, t * 20.0, alpha(pal(28), 0.35));
            }
            guns.push((q, self.twin_aim()));
        }
        if self.temp(Boost::Laser) {
            for (g, to) in &guns {
                let d = Vec2::from_angle(*to);
                let a = *g + d * 9.0;
                let far = match self.glass() {
                    Some(x) => x - a.x,
                    None if self.aim == 0.0 => b.x + 8.0 - a.x,
                    _ => b.length(),
                };
                let e = a + d * far;
                let w = 3.0 + (t * 50.0).sin().abs() * 2.0;
                line(a, e, w + 2.0, alpha(pal(13), 0.7));
                line(a, e, w, pal(12));
                line(a, e, 1.0, WHITE);
                disc(a, 3.0 + (t * 40.0).sin().abs(), pal(11));
            }
        }
        if self.temp(Boost::Mirror) {
            // arco frente a la nave
            for k in 0..9 {
                let a = -1.2 + 2.4 * k as f32 / 8.0;
                let q = p + Vec2::from_angle(self.aim + a) * (13.0 + (t * 9.0).sin() * 0.6);
                let c = if (t * 12.0 + k as f32 * 0.5).fract() < 0.4 {
                    WHITE
                } else {
                    pal(18)
                };
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, c);
            }
        }
        if self.temp(Boost::Storm) {
            for k in 0..3 {
                let a = t * 7.0 + k as f32 * TAU / 3.0;
                let q = p + Vec2::from_angle(a) * 9.0;
                draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, pal(19));
            }
        }
        if self.temp(Boost::Magnet) {
            let r = 26.0 - (t * 30.0) % 18.0;
            ring(p, r, alpha(pal(10), 0.35));
        }
        for z in &self.zaps {
            let k = z.life / 0.16;
            let seed = z.seed.wrapping_add((t * 40.0) as u32);
            bolt(z.a, z.b, seed, 3.0, alpha(pal(17), 0.6 * k));
            bolt(z.a, z.b, seed, 1.0, alpha(WHITE, k));
        }
    }

    /// Nombre y rasgos sobre la élite.
    pub fn draw_elite_mark(&self) {
        let t = self.time;
        let Some(f) = self.elite_foe() else { return };
        let (p, r) = (f.ship.pos, f.ship.reach + 6.0);
        // corona de púas que gira
        for k in 0..6 {
            let a = -t * 1.3 + k as f32 * TAU / 6.0;
            let d = Vec2::from_angle(a);
            let s = rot(d, PI * 0.5) * 2.0;
            draw_triangle(p + d * r - s, p + d * r + s, p + d * (r + 5.0), pal(26));
        }
        if f.has(Affix::Vortex) {
            let k = 1.0 - (t * 0.8).fract();
            ring(p, r + 60.0 * k, alpha(pal(28), 0.6 * (1.0 - k)));
        }
        if f.has(Affix::Armored) {
            ring(p, r - 1.0, pal(21));
        }
    }
}

fn draw_die(d: &Dice, t: f32) {
    let shake = if d.rolling > 0.0 { rand_dir() * 1.5 } else { Vec2::ZERO };
    let p = (d.pos + shake + vec2(0.0, (t * 2.0).sin() * 2.0)).floor();
    let s = 10.0;
    draw_rectangle(p.x - s - 1.0, p.y - s - 1.0, s * 2.0 + 3.0, s * 2.0 + 5.0, pal(25));
    draw_rectangle(
        p.x - s,
        p.y - s,
        s * 2.0 + 1.0,
        s * 2.0 + 1.0,
        if d.hit > 0.0 { pal(11) } else { pal(10) },
    );
    draw_rectangle(p.x - s, p.y - s, s * 2.0 + 1.0, 2.0, pal(11));
    draw_rectangle(p.x - s, p.y + s + 1.0, s * 2.0 + 1.0, 2.0, pal(5));
    let dots: &[(f32, f32)] = match d.face {
        1 => &[(0.0, 0.0)],
        2 => &[(-1.0, -1.0), (1.0, 1.0)],
        3 => &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)],
        4 => &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)],
        5 => &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
        _ => &[
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ],
    };
    let c = pal(if d.done { 26 } else { 24 });
    for (x, y) in dots {
        draw_rectangle(p.x + x * 5.0 - 1.0, p.y + y * 5.0 - 1.0, 3.0, 3.0, c);
    }
    if d.hp > 0.0 {
        // cuánto falta para que ruede
        let w = 21.0 * (d.hp / 9.0).clamp(0.0, 1.0);
        draw_rectangle(p.x - 10.0, p.y + 15.0, 21.0, 2.0, pal(24));
        draw_rectangle(p.x - 10.0, p.y + 15.0, w.round(), 2.0, pal(10));
    }
}
