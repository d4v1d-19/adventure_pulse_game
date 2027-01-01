//! Dibujo de la supernova: las ondas, los núcleos, el centro y lo que se lee encima.

use crate::dibujo::{disc, line, ring};
use crate::gfx::*;
use crate::grieta::World;
use crate::juego::*;
use crate::nova::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * k,
        a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k,
        a.a + (b.a - a.a) * k,
    )
}

fn hash(a: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}

const HOT: Color = Color::new(0.62, 0.84, 1.0, 1.0);

/// Fondo oscuro para lo que se lee en las esquinas.
pub fn plate(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color::new(0.03, 0.02, 0.07, 0.50));
}

impl Game {
    // ───────────────────────── luces ─────────────────────────

    pub fn nova_lights(&self, v: &mut Vec<Light>) {
        if !self.in_nova() {
            return;
        }
        let n = &self.nova;
        let t = self.time;
        let b = self.bounds;
        match n.act {
            Act::Shells | Act::Iron => {
                // el resplandor de lo que viene
                let k = (n.shell + 1).clamp(0, SHELLS as i32 - 1) as usize;
                let near = 1.0 - ((n.core.x - b.x) / 1200.0).clamp(0.0, 0.75);
                v.push(Light {
                    pos: vec2(n.core.x.min(b.x + 30.0), n.core.y),
                    z: 34.0,
                    radius: 330.0,
                    color: SHELL[k].glow,
                    intensity: (0.9 * near + 0.12 * (t * 3.0).sin()) * n.glow,
                });
            }
            Act::Fall => v.push(Light {
                pos: n.core,
                z: 24.0,
                radius: 260.0 + 160.0 * n.pull,
                color: vec3(1.0, 0.82, 0.62),
                intensity: 1.2 + 2.0 * n.pull,
            }),
            Act::Blast | Act::Orbit | Act::Husk => v.push(Light {
                pos: n.core,
                z: 34.0,
                radius: 330.0,
                color: vec3(0.70, 0.86, 1.0),
                intensity: 1.3 * n.glow + 0.15 * (t * 11.0).sin(),
            }),
            Act::Dusk => v.push(Light {
                pos: n.core,
                z: 40.0,
                radius: 360.0,
                color: vec3(0.55, 0.72, 1.0),
                intensity: 0.9,
            }),
            _ => {}
        }
        for k in &n.nuclei {
            v.push(Light {
                pos: k.pos,
                z: 14.0,
                radius: 44.0 + 6.0 * k.kind as f32,
                color: SHELL[k.kind].glow,
                intensity: 0.9,
            });
        }
    }

    pub fn nova_glow(&self, spot: &dyn Fn(Vec2, f32, Color)) -> usize {
        let mut n = 0;
        let c = self.nova.core;
        for f in &self.nova.fronts {
            let g = SHELL[f.tone].glow;
            self.along(f, 26.0, &mut |p, _| {
                spot(p, 30.0, Color::new(g.x, g.y, g.z, 0.5));
                n += 1;
            });
        }
        let _ = c;
        n
    }

    /// Recorre la parte encendida y visible de una onda: (punto, el siguiente).
    fn along(&self, f: &Front, step: f32, go: &mut dyn FnMut(Vec2, Vec2)) {
        let c = self.nova.core;
        let b = self.bounds;
        let da = (step / f.r.max(1.0)).clamp(0.003, 0.4);
        let (from, to) = if self.nova.round() {
            (-PI, PI)
        } else {
            // desde adentro de la estrella solo se ve el lado izquierdo
            let h = ((b.y * 0.5 + 40.0) / f.r.max(1.0)).min(1.0).asin();
            (PI - h, PI + h)
        };
        let mut a = from;
        while a < to {
            let z = (a + da).min(to);
            if !f.open((a + z) * 0.5) {
                let p = c + Vec2::from_angle(a) * f.r;
                let q = c + Vec2::from_angle(z) * f.r;
                let m = (p + q) * 0.5;
                if m.x > -20.0 && m.x < b.x + 20.0 && m.y > -20.0 && m.y < b.y + 20.0 {
                    go(p, q);
                }
            }
            a = z;
        }
    }

    // ───────────────────────── debajo de las naves ─────────────────────────

    pub fn draw_nova_ground(&self) {
        if self.in_hole() {
            self.draw_fronts();
        }
        if !self.in_nova() {
            return;
        }
        let n = &self.nova;
        let t = self.time;
        let c = n.core;
        match n.act {
            Act::Fall => {
                let u = (n.t / FALL_TIME).min(1.0);
                // anillos que se cierran
                for i in 0..5 {
                    let f = (t * (0.5 + 1.1 * u) + i as f32 / 5.0).fract();
                    ring(c, 8.0 + 230.0 * (1.0 - f), alpha(pal(29), 0.35 * f * u));
                }
                if u > 0.55 {
                    let r = 3.0 + 9.0 * (1.0 - u);
                    disc(c, r * 2.4, Color::new(1.0, 0.8, 0.6, 0.25));
                    disc(c, r, WHITE);
                }
            }
            Act::Dark => {
                // lo único que hay
                let k = (n.t * 9.0).sin().abs();
                line(
                    c - vec2(9.0 + 5.0 * k, 0.0),
                    c + vec2(9.0 + 5.0 * k, 0.0),
                    1.0,
                    alpha(HOT, 0.5),
                );
                line(
                    c - vec2(0.0, 5.0 + 3.0 * k),
                    c + vec2(0.0, 5.0 + 3.0 * k),
                    1.0,
                    alpha(HOT, 0.5),
                );
                draw_rectangle(c.x.floor() - 1.0, c.y.floor() - 1.0, 3.0, 3.0, WHITE);
            }
            Act::Blast | Act::Orbit | Act::Husk if self.boss.is_none() => {
                let k = if n.act == Act::Blast {
                    (1.0 - n.t / 2.9).max(0.0)
                } else {
                    0.0
                };
                // rayos de luz que giran
                let count = 11;
                for i in 0..count {
                    let a = i as f32 * TAU / count as f32 + t * 0.21 + 0.5 * hash(i);
                    let w = 0.035 + 0.05 * hash(i + 30);
                    let l = 420.0 * (0.4 + 0.6 * hash(i + 60));
                    let f = 0.05 + 0.24 * k;
                    draw_triangle(
                        c,
                        c + Vec2::from_angle(a - w) * l,
                        c + Vec2::from_angle(a + w) * l,
                        Color::new(0.85, 0.93, 1.0, f),
                    );
                }
                let r = 9.0 + 26.0 * k * k + (t * 13.0).sin();
                for (q, a) in [(2.6, 0.07), (1.8, 0.13), (1.3, 0.3)] {
                    disc(c, r * q, alpha(HOT, a));
                }
                disc(c, r, pal(20));
                disc(c, r * 0.7, WHITE);
                let l = r * 3.0;
                line(c - vec2(l, 0.0), c + vec2(l, 0.0), 1.0, alpha(WHITE, 0.5));
                line(c - vec2(0.0, l * 0.7), c + vec2(0.0, l * 0.7), 1.0, alpha(WHITE, 0.4));
            }
            Act::Dusk => {
                let h = n.hole;
                if h > 0.05 {
                    // agujero negro con su disco
                    for i in 0..26 {
                        let a = i as f32 * TAU / 26.0 + t * (3.0 + (i % 3) as f32);
                        let r = (11.0 + 7.0 * hash(i)) * h;
                        let d = Vec2::from_angle(a);
                        let p = c + vec2(d.x, d.y * 0.5) * r;
                        let col = [pal(10), pal(29), pal(18)][(i % 3) as usize];
                        draw_rectangle(p.x.floor(), p.y.floor(), 2.0, 2.0, col);
                    }
                    ring(c, 8.5 * h, pal(19));
                    disc(c, 7.5 * h, BLACK);
                } else if n.t > 2.6 {
                    let k = (1.0 - (n.t - 2.6) / 2.5).clamp(0.12, 1.0);
                    disc(c, 14.0 * k, alpha(HOT, 0.3));
                    disc(c, 2.0 + 5.0 * k, alpha(WHITE, 0.8));
                }
            }
            _ => {}
        }
        self.draw_fronts();
    }

    fn draw_fronts(&self) {
        let t = self.time;
        let c = self.nova.core;
        for f in &self.nova.fronts {
            let g = glow(f.tone);
            let dark = mix(g, Color::new(0.10, 0.02, 0.05, 1.0), 0.72);
            // la cola: calor que queda por donde pasó
            let way = if f.v > 0.0 { 1.0 } else { -1.0 };
            self.along(f, 9.0, &mut |p, q| {
                let k = way * (9.0 + 5.0 * hash((p.x * 0.7 + p.y * 1.3 + t * 23.0) as i32 as u32));
                let (dp, dq) = (dir_or(c - p, Vec2::X) * k, dir_or(c - q, Vec2::X) * k);
                draw_triangle(p, q, q + dq, alpha(g, 0.20));
                draw_triangle(p, q + dq, p + dp, alpha(g, 0.20));
            });
            self.along(f, 7.0, &mut |p, q| line(p, q, 7.0, dark));
            self.along(f, 7.0, &mut |p, q| line(p, q, 5.0, g));
            self.along(f, 7.0, &mut |p, q| line(p, q, 2.0, WHITE));
            // por aquí se pasa
            for (a, h) in &f.gaps {
                for s in [-1.0f32, 1.0] {
                    let q = c + Vec2::from_angle(a + s * h) * f.r;
                    disc(q, 5.0, dark);
                    disc(q, 3.5, WHITE);
                }
                let d = Vec2::from_angle(*a);
                let side = rot(d, PI * 0.5) * 5.0;
                for i in 0..3 {
                    let k = (t * 1.4 + i as f32 / 3.0).fract();
                    let q = c + d * (f.r + way * (14.0 - 30.0 * k));
                    let col = alpha(WHITE, 0.75 * (k * PI).sin());
                    line(q + side + d * 4.0 * way, q, 1.0, col);
                    line(q - side + d * 4.0 * way, q, 1.0, col);
                }
            }
        }
    }

    // ───────────────────────── a la altura de las naves ─────────────────────────

    pub fn draw_nuclei(&self) {
        let t = self.time;
        // la fuerza que los junta se ve
        let list = &self.nova.nuclei;
        for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                let (p, q) = (&list[i], &list[j]);
                let d = p.pos.distance(q.pos);
                if p.kind == q.kind && p.kind < AU && d < 110.0 {
                    let g = glow(p.kind);
                    let k = 1.0 - d / 110.0;
                    let n = 7;
                    for s in 0..n {
                        let f = (s as f32 / n as f32 + t * 0.9).fract();
                        let w = ((f * PI * 3.0 + t * 9.0).sin() * 3.0) * (f * PI).sin();
                        let m = p.pos.lerp(q.pos, f) + rot(dir_or(q.pos - p.pos, Vec2::X), PI * 0.5) * w;
                        draw_rectangle(m.x.floor(), m.y.floor(), 1.0, 1.0, alpha(g, 0.3 + 0.7 * k));
                    }
                }
            }
        }
        for k in list {
            let r = size(k.kind) * (k.t / 0.25).min(1.0);
            let g = glow(k.kind);
            let p = k.pos;
            let iron = k.kind == 6;
            disc(p + vec2(3.0, 5.0), r, Color::new(0.03, 0.02, 0.06, 0.45));
            if k.kind == AU || k.card {
                for i in 0..8 {
                    let a = t * 0.8 + i as f32 * TAU / 8.0;
                    let l = r + 5.0 + (t * 5.0 + i as f32).sin() * 2.0;
                    line(
                        p + Vec2::from_angle(a) * (r + 2.0),
                        p + Vec2::from_angle(a) * l,
                        1.0,
                        pal(11),
                    );
                }
            } else {
                disc(p, r + 4.0 + (t * 6.0 + p.x * 0.1).sin(), alpha(g, 0.16));
            }
            let body = if k.hit > 0.0 {
                WHITE
            } else if iron {
                pal(22)
            } else {
                // herido, se le ve la luz de adentro
                let worn = 1.0 - (k.hp / k.max.max(0.1)).clamp(0.0, 1.0);
                mix(g, Color::new(0.05, 0.02, 0.08, 1.0), 0.45 - 0.35 * worn)
            };
            disc(p, r + 1.0, pal(25));
            disc(p, r, body);
            if k.hit <= 0.0 {
                let top = if iron { pal(21) } else { mix(g, WHITE, 0.15) };
                disc(p - vec2(r * 0.22, r * 0.26), r * 0.62, top);
                disc(p + vec2(0.0, r * 0.05), r * 0.62, body);
            }
            // electrones
            for i in 0..(k.kind + 1).min(5) {
                let a = t * (3.4 - 0.3 * i as f32) + i as f32 * 1.3;
                let tilt = i as f32 * 0.7;
                let q = p + rot(vec2(a.cos() * (r + 4.0), a.sin() * (r + 4.0) * 0.42), tilt);
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, if iron { pal(21) } else { WHITE });
            }
        }
    }

    /// El símbolo de cada núcleo. Va con los textos de la escena: siempre derecho.
    pub fn draw_nova_labels(&self, txt: &Txt) {
        if !self.in_nova() || self.nest.zoom.is_some() {
            return;
        }
        for k in self.nova.nuclei.iter().filter(|k| k.t > 0.2) {
            let s = SHELL[k.kind].sym;
            let q = self.to_view(k.pos);
            let x = (q.x - txt.width(s, 8) * 0.5 + 0.5).round();
            let y = (q.y + 3.0).round();
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                txt.draw(s, x + dx, y + dy, 8, alpha(pal(25), 0.9));
            }
            txt.draw(s, x, y, 8, if k.hit > 0.0 { pal(25) } else { WHITE });
        }
    }

    // ───────────────────────── interfaz ─────────────────────────

    /// Los puntos y el casco también se tienen que leer sobre la explosión.
    pub fn draw_nova_plates(&self, lx: f32, rx: f32) {
        // sobre papel no hace falta: el fondo ya es liso
        if self.rift.inside() == Some(World::Still) || self.mode == Mode::Title {
            return;
        }
        let own = self.run.form == crate::flota::Form::Own;
        plate(
            lx - 6.0,
            0.0,
            if own { 118.0 } else { 132.0 },
            if own { 48.0 } else { 60.0 },
        );
        let w = 12.0 + 11.0 * self.hull_max.max(3) as f32;
        plate(rx - w, 0.0, w + 6.0, 31.0);
    }

    /// En vez de la barra de avance: la cebolla que te falta por cruzar.
    pub fn draw_nova_bar(&self, txt: &Txt, mats: &Mats, cx: f32, barw: f32) {
        let n = &self.nova;
        let t = self.time;
        let text_c = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, (x - txt.width(s, 8) * 0.5).round(), y, 8, c);
            gl_use_material(&mats.ui);
        };
        let x0 = (cx - barw * 0.5).round();
        // aquí todo brilla: hace falta un fondo para leer
        let tall = if n.round() { 18.0 } else { 27.0 };
        draw_rectangle(x0 - 7.0, 0.0, barw + 14.0, tall, Color::new(0.03, 0.02, 0.07, 0.62));
        if n.round() {
            let s = if n.act == Act::Dusk {
                "LO QUE QUEDÓ"
            } else {
                "DENTRO DE LA SUPERNOVA"
            };
            text_c(s, cx, 10.0, HOT);
            let k = match n.act {
                Act::Blast => 0.0,
                Act::Orbit => (n.t / n.orbit_len.max(1.0)).min(1.0),
                _ => 1.0,
            };
            draw_rectangle(x0, 13.0, barw, 2.0, pal(24));
            draw_rectangle(x0, 13.0, (barw * k).round(), 2.0, HOT);
            draw_rectangle((x0 + barw - 2.0).floor(), 11.0, 3.0, 6.0, pal(8));
            return;
        }
        let k = n.shell.max(0) as usize;
        let name = if matches!(n.act, Act::Fall | Act::Dark) {
            "COLAPSO"
        } else {
            SHELL[k].name
        };
        text_c(name, cx, 10.0, glow(k));
        let all: f32 = SHELL[..SHELLS].iter().map(|s| s.secs).sum();
        let mut x = x0;
        for (i, s) in SHELL[..SHELLS].iter().enumerate() {
            let w = barw * s.secs / all;
            let c = glow(i);
            let on = i as i32 >= n.shell && !matches!(n.act, Act::Fall | Act::Dark);
            let here = i as i32 == n.shell;
            draw_rectangle(
                x.round(),
                13.0,
                (w - 1.0).max(1.0).round(),
                3.0,
                alpha(c, if on { 0.38 } else { 0.12 }),
            );
            if here && on {
                let f = (n.t / s.secs).clamp(0.0, 1.0);
                draw_rectangle(
                    (x + w * f).round(),
                    13.0,
                    ((w - 1.0) * (1.0 - f)).max(1.0).round(),
                    3.0,
                    c,
                );
                draw_rectangle((x + w * f).round() - 1.0, 11.0, 2.0, 7.0, WHITE);
            }
            if w > txt.width(s.sym, 8) + 1.0 {
                let lit = here && (t * 3.0).fract() < 0.6;
                text_c(
                    s.sym,
                    x + w * 0.5,
                    25.0,
                    if lit {
                        WHITE
                    } else {
                        alpha(c, if on { 0.8 } else { 0.25 })
                    },
                );
            }
            x += w;
        }
    }

    /// La ficha del elemento, el reloj del colapso y el letrero gigante.
    pub fn draw_nova_hud(&self, txt: &Txt, mats: &Mats) {
        if !self.in_nova() || self.paused || self.mode != Mode::Play {
            return;
        }
        let n = &self.nova;
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            text(s, x - txt.width(s, size) * 0.5, y, size, c);
        };
        if n.tile > 0.0 && n.shell >= 0 {
            let s = &SHELL[n.shell as usize];
            let c = glow(n.shell as usize);
            if let Some((i, bn)) = self.banners.iter().enumerate().find(|(_, b)| b.title == s.name) {
                // como una casilla de la tabla periódica, junto a su nombre
                let a = (n.tile / 0.4).min((4.4 - n.tile) / 0.2).clamp(0.0, 1.0);
                let talk = if self.run.mind.voice.is_some() { 20.0 } else { 0.0 };
                let y = (vh * 0.3).round() + talk + i as f32 * 32.0;
                let half = txt.width(&bn.title, 16).max(txt.width(&bn.sub, 8)) * 0.5;
                let (x, y) = ((cx - half - 44.0).round(), y - 19.0);
                draw_rectangle(x - 1.0, y - 1.0, 36.0, 38.0, alpha(pal(25), a));
                draw_rectangle(x, y, 34.0, 36.0, alpha(c, a));
                draw_rectangle(x + 1.0, y + 1.0, 32.0, 34.0, Color::new(0.06, 0.03, 0.09, 0.93 * a));
                text(&format!("{}", s.number), x + 3.0, y + 10.0, 8, alpha(pal(20), a));
                text_c(s.sym, x + 18.0, y + 27.0, 16, alpha(c, a));
                let w = 28.0 * (n.tile / 4.4);
                draw_rectangle(x + 3.0, y + 31.0, w.round(), 1.0, alpha(c, a));
            }
        }
        if matches!(n.act, Act::Fall | Act::Dark) {
            let u = if n.act == Act::Dark {
                1.0
            } else {
                (n.t / FALL_TIME).min(1.0)
            };
            let s = format!("{:.3} S", FALL_REAL * u);
            let y = (vh * 0.5 + 40.0).round();
            text_c(&s, cx, y, 16, if n.act == Act::Dark { WHITE } else { pal(29) });
            if n.act == Act::Fall {
                text_c(
                    "UN CUARTO DE SEGUNDO, EN CÁMARA LENTA",
                    cx,
                    y + 11.0,
                    8,
                    alpha(pal(20), 0.8),
                );
            }
        }
        if n.title > 0.0 && n.act == Act::Blast && n.t > 0.25 {
            let k = ((n.t - 0.25) / 0.35).min(1.0);
            let a = (n.title / 0.5).min(1.0) * k;
            let s = "SUPERNOVA";
            let size = if txt.width(s, 48) < vw * 0.9 { 48 } else { 32 };
            let y = (vh * 0.5 + 12.0).round();
            let spread = (1.0 - k) * 10.0 + 1.0;
            // los colores llegan separados y se juntan
            text_c(s, cx - spread * 2.0, y, size, Color::new(1.0, 0.2, 0.3, 0.8 * a));
            text_c(s, cx + spread * 2.0, y, size, Color::new(0.2, 0.8, 1.0, 0.8 * a));
            text_c(s, cx, y + 2.0, size, alpha(pal(25), a));
            text_c(s, cx, y, size, alpha(WHITE, a));
            text_c("BRILLA MÁS QUE TODA SU GALAXIA", cx, y + 14.0, 8, alpha(pal(11), a));
        }
    }

    /// Mientras la cámara sale: el nombre de lo que quedó.
    pub fn draw_depart(&self, txt: &Txt, mats: &Mats, k: f32) {
        let a = ((k - 0.62) / 0.1).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        gl_use_material(&mats.text_ui);
        let shown = ((k - 0.62) * 90.0) as usize;
        let s = typed(&format!("REMANENTE {:04X}", self.run.seed & 0xffff), shown);
        let y = (vh * 0.86).round();
        txt.center(&s, cx + 1.0, y + 1.0, 16, alpha(pal(25), a));
        txt.center(&s, cx, y, 16, alpha(pal(19), a));
        txt.center("ESTA NEBULOSA LA HICISTE TÚ", cx, y + 12.0, 8, alpha(pal(18), a));
        gl_use_material(&mats.ui);
    }

    /// Una ruta que todavía no se abre: se ve algo a lo lejos, y un candado.
    pub fn draw_locked_card(&self, txt: &Txt, mats: &Mats, r: Rect, left: usize) {
        let t = self.time;
        let mid = (r.x + r.w * 0.5).round();
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.02, 0.06, 0.92));
        for (x, y, w, h) in [
            (r.x, r.y, r.w, 1.0),
            (r.x, r.y + r.h - 1.0, r.w, 1.0),
            (r.x, r.y, 1.0, r.h),
            (r.x + r.w - 1.0, r.y, 1.0, r.h),
        ] {
            draw_rectangle(x, y, w, h, pal(23));
        }
        // algo que titila muy lejos
        let c = vec2(mid, (r.y + r.h * 0.42).round());
        let k = 0.5 + 0.5 * (t * 1.7).sin();
        for (q, a) in [(17.0, 0.07), (12.0, 0.10), (8.0, 0.16)] {
            disc(c, q + 2.0 * k, alpha(pal(9), a));
        }
        for i in 0..4 {
            let d = Vec2::from_angle(i as f32 * PI * 0.5 + t * 0.2);
            line(
                c + d * 9.0,
                c + d * (15.0 + 5.0 * k),
                1.0,
                alpha(pal(10), 0.35 + 0.3 * k),
            );
        }
        // el candado
        let (x, y) = (mid - 6.0, c.y - 2.0);
        for (dx, dy, w, h) in [(2.0, -6.0, 8.0, 2.0), (2.0, -5.0, 2.0, 6.0), (8.0, -5.0, 2.0, 6.0)] {
            draw_rectangle(x + dx, y + dy, w, h, pal(20));
        }
        draw_rectangle(x, y, 12.0, 9.0, pal(22));
        draw_rectangle(x, y, 12.0, 1.0, pal(21));
        draw_rectangle(x + 5.0, y + 3.0, 2.0, 4.0, pal(25));
        gl_use_material(&mats.text_ui);
        txt.center("ALGO BRILLA A LO LEJOS", mid, r.y + 16.0, 8, pal(21));
        let more = match left {
            1 => "VENCE 1 ESCENARIO MÁS".to_string(),
            n => format!("VENCE {n} ESCENARIOS"),
        };
        txt.center("PARA QUE SE ABRA", mid, r.y + r.h - 25.0, 8, pal(22));
        txt.center(&more, mid, r.y + r.h - 14.0, 8, pal(10));
        gl_use_material(&mats.ui);
    }

    /// Lo que le queda por quemar a la estrella, en la tarjeta de la ruta.
    pub fn draw_nova_card(&self, txt: &Txt, mats: &Mats, r: Rect) {
        let late = self.run.visited.len().min(4);
        let t = self.time;
        let w = ((r.w - 16.0) / SHELLS as f32).floor();
        let x0 = (r.x + (r.w - w * SHELLS as f32) * 0.5).round();
        let y = r.y + r.h - 19.0;
        for k in 0..SHELLS {
            let c = glow(k);
            let x = x0 + k as f32 * w;
            let on = k >= late;
            let now = k == late && (t * 3.0).fract() < 0.6;
            draw_rectangle(x, y, w - 1.0, 5.0, if on { alpha(c, 0.85) } else { pal(24) });
            if now {
                draw_rectangle(x, y - 1.0, w - 1.0, 7.0, WHITE);
            }
        }
        gl_use_material(&mats.text_ui);
        let s = format!("LE QUEDA {}", SHELL[late].name);
        let s = if txt.width(&s, 8) > r.w - 6.0 {
            SHELL[late].name.to_string()
        } else {
            s
        };
        let c = if (t * 2.5).fract() < 0.65 { pal(11) } else { pal(10) };
        txt.center(&s, (r.x + r.w * 0.5).round(), r.y + r.h - 5.0, 8, c);
        gl_use_material(&mats.ui);
    }
}
