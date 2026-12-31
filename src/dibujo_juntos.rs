//! Cómo se ve la travesía entre dos: lo que cruza de un mundo al otro, el que cayó y lo que se
//! sabe del compañero.

use crate::cruces::*;
use crate::dibujo::{dashed, disc, frame, line, ring};
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use crate::juntos::*;
use crate::mitad::{Mitad, R};
use crate::naves::{atlas_id, Part};
use crate::sprites::{Atlas, Coat};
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

/// Un número fijo entre 0 y 1 para cada semilla.
fn hash(n: i32) -> f32 {
    let x = (n as u32).wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    let x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    ((x ^ (x >> 13)) & 0xffff) as f32 / 65535.0
}

/// Un trozo de muro: placas con remaches, luz arriba a la izquierda y franjas junto al hueco.
fn slab(x: f32, w: f32, y0: f32, y1: f32, edge_down: bool, t: f32, z: f32) {
    if y1 <= y0 {
        return;
    }
    let (x, w, y0, y1) = (x.floor(), w.round(), y0.floor(), y1.floor());
    let h = y1 - y0;
    draw_rectangle(x - 1.0, y0 - 1.0, w + 2.0, h + 2.0, pal(25));
    draw_rectangle(x, y0, w, h, pal(23));
    // cada placa mide lo mismo: se cuentan desde el hueco para que no resbalen
    let tile = (15.0 * z).round();
    let n = (h / tile).ceil() as i32;
    for k in 0..n {
        let (a, b) = if edge_down {
            (y1 - (k + 1) as f32 * tile, y1 - k as f32 * tile)
        } else {
            (y0 + k as f32 * tile, y0 + (k + 1) as f32 * tile)
        };
        let (a, b) = (a.max(y0), b.min(y1));
        let hh = b - a;
        if hh < 3.0 {
            continue;
        }
        let tone = [pal(22), mix(pal(22), pal(23), 0.45), mix(pal(22), pal(21), 0.30)]
            [(hash(k * 7 + edge_down as i32 * 31) * 3.0) as usize % 3];
        draw_rectangle(x + 1.0, a + 1.0, w - 2.0, hh - 2.0, tone);
        draw_rectangle(x + 1.0, a + 1.0, w - 2.0, 1.0, pal(21));
        draw_rectangle(x + 1.0, a + 1.0, 1.0, hh - 2.0, pal(20));
        draw_rectangle(x + w - 3.0, a + 2.0, 2.0, hh - 3.0, pal(23));
        draw_rectangle(x + 1.0, b - 2.0, w - 2.0, 1.0, pal(24));
        for (dx, dy) in [(3.0, 3.0), (w - 5.0, 3.0), (3.0, hh - 5.0), (w - 5.0, hh - 5.0)] {
            if hh > 9.0 {
                draw_rectangle(x + dx, a + dy, 1.0, 1.0, pal(19));
                draw_rectangle(x + dx + 1.0, a + dy + 1.0, 1.0, 1.0, pal(24));
            }
        }
        if k > 0 && k % 3 == 1 && hh > 9.0 {
            // una rendija con luz
            let on = (t * 1.4 + hash(k) * 4.0).fract() < 0.6;
            draw_rectangle(x + w * 0.5 - 3.0, a + hh * 0.5 - 1.0, 6.0, 2.0, pal(25));
            if on {
                draw_rectangle(x + w * 0.5 - 2.0, a + hh * 0.5 - 1.0, 4.0, 1.0, pal(10));
            }
        }
    }
    // la boca del hueco: franjas de peligro y un labio de luz
    let lip = if edge_down { y1 - 6.0 } else { y0 };
    if h > 8.0 {
        draw_rectangle(x, lip, w, 6.0, pal(25));
        let mut k = -6.0;
        while k < w {
            for r in 0..4 {
                let q = x + k + r as f32;
                if q >= x && q < x + w - 1.0 {
                    draw_rectangle(q, lip + 1.0 + r as f32, 3.0f32.min(x + w - q), 1.0, pal(10));
                }
            }
            k += 7.0;
        }
        let glow = 0.75 + 0.25 * (t * 7.0).sin();
        let y = if edge_down { y1 - 1.0 } else { y0 };
        draw_rectangle(x - 1.0, y, w + 2.0, 1.0, mix(pal(10), WHITE, glow * 0.6));
    }
}

/// Una cápsula de escape con su ventanita, centrada en `q`.
fn capsule(q: Vec2, hot: bool, t: f32) {
    let edge = pal(25);
    // el cuerpo, renglón por renglón
    const ROWS: [f32; 15] = [
        4.0, 7.0, 9.0, 10.0, 11.0, 11.0, 12.0, 12.0, 12.0, 11.0, 11.0, 10.0, 9.0, 7.0, 4.0,
    ];
    for (i, w) in ROWS.into_iter().enumerate() {
        let y = q.y - 7.0 + i as f32;
        draw_rectangle(q.x - w * 0.5 - 1.0, y, w + 2.0, 1.0, edge);
    }
    draw_rectangle(q.x - 2.0, q.y - 8.0, 4.0, 1.0, edge);
    draw_rectangle(q.x - 2.0, q.y + 8.0, 4.0, 1.0, edge);
    for (i, w) in ROWS.into_iter().enumerate() {
        let y = q.y - 7.0 + i as f32;
        let c = match i {
            0..=2 => pal(19),
            3..=5 => pal(20),
            9 | 10 => pal(9),
            11 => pal(8),
            12.. => pal(22),
            _ => pal(21),
        };
        draw_rectangle(q.x - w * 0.5, y, w, 1.0, c);
        if (3..12).contains(&i) {
            draw_rectangle(q.x - w * 0.5, y, 2.0, 1.0, mix(c, WHITE, 0.5));
            draw_rectangle(q.x + w * 0.5 - 2.0, y, 2.0, 1.0, mix(c, pal(24), 0.55));
        }
    }
    // la ventana, con él adentro
    draw_rectangle(q.x - 3.0, q.y - 4.0, 6.0, 5.0, edge);
    draw_rectangle(q.x - 2.0, q.y - 3.0, 4.0, 3.0, pal(17));
    draw_rectangle(q.x - 1.0, q.y - 2.0, 2.0, 2.0, pal(10));
    draw_rectangle(q.x - 2.0, q.y - 3.0, 1.0, 1.0, WHITE);
    // la baliza
    if (t * if hot { 8.0 } else { 3.0 }).fract() < 0.5 {
        draw_rectangle(q.x - 1.0, q.y - 10.0, 2.0, 2.0, pal(if hot { 26 } else { 11 }));
        disc(q - vec2(0.0, 9.0), 4.0, alpha(pal(if hot { 26 } else { 11 }), 0.3));
    }
}

/// Una nave de allá, armada con lo poco que llega de ella: el núcleo y unas piezas alrededor.
fn echo(atlas: &Atlas, p: Vec2, s: f32, hue: u8, seed: i32, t: f32) {
    let coat = Coat {
        hull: Color::from_hex(0x9aa3c2),
        trim: pal(RAMPS[hue as usize % RAMPS.len()][1]),
        beat: 0.0,
    };
    let r = (s * 0.36).clamp(4.0, 15.0);
    let arm = (s * 0.27).clamp(3.0, 9.0);
    let n = ((s / 5.0).round() as i32).clamp(2, 8);
    let way = if seed % 2 == 0 { 1.0 } else { -1.0 };
    atlas.begin();
    for k in 0..n {
        let a = t * 0.4 * way + k as f32 * TAU / n as f32 + hash(seed) * TAU;
        let part = [Part::Armor, Part::Turret, Part::Spike][((seed + k) % 3) as usize];
        let q = p + Vec2::from_angle(a) * (r + arm);
        atlas.strut(p, q, &coat);
        atlas.hull(atlas_id(part, arm), q, a, &coat);
    }
    atlas.hull(atlas_id(Part::Core, r), p, 0.0, &coat);
    atlas.end();
}

impl Game {
    // ───────────────────────── luces ─────────────────────────

    pub fn duo_lights(&self, v: &mut Vec<Light>) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        let b = self.bounds;
        let warm = vec3(1.0, 0.66, 0.24);
        let mut put = |pos: Vec2, radius: f32, color: Vec3, intensity: f32| {
            v.push(Light {
                pos,
                z: 22.0,
                radius,
                color,
                intensity,
            });
        };
        match &d.dare {
            Some(Running::Gates(g)) if g.wait <= 0.0 && !g.tail && !g.bad => {
                put(vec2((g.x + 0.01) * b.x, g.gap * b.y), 120.0, warm, 1.4);
            }
            Some(Running::Volley(q)) if q.fire > 0.0 => {
                for k in (0..LANES).filter(|k| *k as u8 != q.mine()) {
                    let u = (k as f32 + 0.5) / LANES as f32;
                    let p = if q.tall {
                        vec2(u, 0.5)
                    } else {
                        vec2(0.35 + 0.3 * (k % 2) as f32, u)
                    };
                    put(p * b, 210.0, vec3(0.45, 0.9, 1.0), 1.3 * (q.fire * 3.0).min(1.0));
                }
            }
            Some(Running::Ball(q)) if q.mine && q.wait <= 0.0 => {
                put(q.pos * b, 150.0, warm, 1.9 + 0.4 * (self.time * 13.0).sin());
            }
            Some(Running::Cannon(c)) if c.hunt.t > 1.0 => {
                let y = c.aim * b.y;
                if c.fire > 0.0 {
                    let k = (c.fire * 5.0).min(1.0);
                    for i in 0..5 {
                        put(vec2(b.x * (0.08 + 0.21 * i as f32), y), 230.0, warm, 1.9 * k);
                    }
                } else {
                    let ready = 1.0 - (c.load / LOAD).clamp(0.0, 1.0);
                    put(
                        vec2(34.0 * self.cam.zoom, y),
                        60.0 + 90.0 * ready,
                        warm,
                        0.6 + 1.6 * ready,
                    );
                }
            }
            Some(Running::Dark(_)) => {
                // el otro es la única luz: un foco grande y uno más chico adentro
                let p = d.at * b;
                put(p, 250.0, vec3(1.0, 0.78, 0.46), 2.3);
                put(p, 110.0, vec3(1.0, 0.86, 0.62), 0.7);
            }
            _ => {}
        }
        if let Some(p) = &d.pod {
            let hot = p.air < 3.0;
            put(
                p.pos,
                100.0,
                if hot { vec3(1.0, 0.25, 0.3) } else { warm },
                1.2 + 0.7 * (1.0 - (p.ring * 3.0).min(1.0)),
            );
        }
        if self.duo_vista() {
            put(d.at * b, 95.0, warm, 1.1);
        }
    }

    /// Manchas de luz sobre el suelo.
    pub fn duo_glow(&self, spot: &dyn Fn(Vec2, f32, Color)) -> usize {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return 0;
        };
        let b = self.bounds;
        let mut n = 0;
        match &d.dare {
            Some(Running::Volley(v)) if v.fire > 0.0 => {
                for k in (0..LANES).filter(|k| *k as u8 != v.mine()) {
                    let u = (k as f32 + 0.5) / LANES as f32;
                    for i in 0..9 {
                        let w = i as f32 / 8.0;
                        let p = if v.tall { vec2(u, w) } else { vec2(w, u) };
                        spot(p * b, 46.0, Color::new(0.35, 0.85, 1.0, 0.5));
                        n += 1;
                    }
                }
            }
            Some(Running::Cannon(c)) if c.fire > 0.0 => {
                for i in 0..10 {
                    let p = vec2(b.x * (0.06 + 0.1 * i as f32), c.aim * b.y);
                    spot(p, 60.0, Color::new(1.0, 0.68, 0.2, 0.75));
                    n += 1;
                }
            }
            Some(Running::Dark(_)) => {
                spot(d.at * b, 105.0, Color::new(1.0, 0.72, 0.36, 0.34));
                n += 1;
            }
            Some(Running::Ball(k)) if k.mine && k.wait <= 0.0 => {
                for (i, p) in k.trail.iter().enumerate().step_by(3) {
                    spot(*p, 40.0 - i as f32, Color::new(1.0, 0.65, 0.2, 0.7 - 0.04 * i as f32));
                    n += 1;
                }
            }
            _ => {}
        }
        n
    }

    /// En el mirador vuelan juntos: por un rato están en el mismo cielo.
    pub fn duo_vista(&self) -> bool {
        self.duo
            .as_ref()
            .is_some_and(|d| d.on && d.mate.has(flag::VISTA) && d.mate.has(flag::ALIVE) && self.stands_still())
    }

    // ───────────────────────── debajo de las naves ─────────────────────────

    /// La noche del faro: tapa hasta lo que brilla solo, y deja dos claros. El grande es el del otro.
    pub fn draw_duo_night(&self) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on && d.veil > 0.01) else {
            return;
        };
        let (b, z) = (self.bounds, self.cam.zoom);
        let top = d.veil * self.run.zone.night();
        let (his, mine) = (d.at * b, self.player);
        let r = LAMP * z;
        let soft = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let shut = |p: Vec2| {
            let far = soft((p.distance(his) - r * 0.75) / (r * 1.1));
            let me = soft((p.distance(mine) - 12.0 * z) / (r * 0.85));
            top * far * (0.5 + 0.5 * me)
        };
        const N: Vec2 = vec2(60.0, 34.0);
        let step = (b + 2.0 * MARGIN) / N;
        let row = N.x as u16 + 1;
        for j in 0..N.y as u16 {
            let mut v = Vec::with_capacity(row as usize * 2);
            for k in 0..2 {
                for i in 0..row {
                    let p = vec2(i as f32, (j + k) as f32) * step - MARGIN;
                    let c = Color::new(0.012, 0.010, 0.040, shut(p));
                    v.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c));
                }
            }
            let ix = (0..row - 1).flat_map(|i| [i, i + 1, i + row, i + 1, i + row + 1, i + row]);
            draw_mesh(&Mesh {
                vertices: v,
                indices: ix.collect(),
                texture: None,
            });
        }
    }

    pub fn draw_duo_ground(&self) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        let (b, t, z) = (self.bounds, self.time, self.cam.zoom);
        match &d.dare {
            Some(Running::Gates(g)) if !g.tail => {
                // por dónde va él: la altura a la que se va a abrir la mía
                let x1 = if g.wait > 0.0 { b.x } else { g.x * b.x };
                let y = (g.gap * b.y).floor();
                let mut x = -((t * 26.0) % 12.0);
                while x < x1 {
                    draw_rectangle(x.floor(), y, 6.0, 1.0, alpha(pal(10), 0.55));
                    x += 12.0;
                }
                if g.wait <= 0.0 && !g.bad {
                    let half = g.half * b.y;
                    let (x, w) = (g.x * b.x, WALL * z);
                    let shade = Color::new(0.02, 0.01, 0.05, 0.42);
                    draw_rectangle((x + 6.0).floor(), 0.0, w, (y - half + 8.0).max(0.0), shade);
                    draw_rectangle((x + 6.0).floor(), y + half + 8.0, w, b.y, shade);
                }
            }
            Some(Running::Cannon(c)) if c.hunt.t > 1.7 && c.fire <= 0.0 => {
                // por dónde va a pasar el rayo
                let y = (c.aim * b.y).floor();
                let hot = c.load < 0.9;
                let r = BORE * z;
                if hot {
                    draw_rectangle(
                        0.0,
                        y - r,
                        b.x,
                        r * 2.0,
                        alpha(pal(10), 0.07 + 0.09 * (t * 22.0).sin().abs()),
                    );
                }
                let mut x = (t * 90.0) % 14.0 - 14.0;
                while x < b.x {
                    draw_rectangle(x.floor(), y, 7.0, 1.0, alpha(pal(if hot { 11 } else { 10 }), 0.7));
                    x += 14.0;
                }
            }
            Some(Running::Volley(v)) if v.warning() || v.fire > 0.0 => {
                let long = if v.tall { b.y } else { b.x };
                let size = (if v.tall { b.x } else { b.y }) / LANES as f32;
                let rect = |a: f32, w: f32, from: f32, len: f32, c: Color| {
                    if v.tall {
                        draw_rectangle(a.floor(), from, w, len, c);
                    } else {
                        draw_rectangle(from, a.floor(), len, w, c);
                    }
                };
                if v.fire <= 0.0 {
                    // los de él: rojos los que queman y su color el que lo salva
                    let on = (t * 7.0).fract() < 0.5;
                    for k in 0..LANES {
                        let c = (k as f32 + 0.5) * size;
                        if k as u8 == v.his() {
                            let c0 = k as f32 * size;
                            rect(c0 + 2.0, size - 4.0, 0.0, long, alpha(pal(10), 0.15));
                            let mut s = -((t * 34.0) % 14.0);
                            while s < long {
                                for e in [c0 + 2.0, c0 + size - 3.0] {
                                    rect(e, 1.0, s.max(0.0).floor(), 7.0, alpha(pal(10), 0.85));
                                }
                                s += 14.0;
                            }
                        } else {
                            let mut s = (t * 60.0) % 11.0 - 11.0;
                            while s < long {
                                rect(
                                    c,
                                    1.0,
                                    s.max(0.0).floor(),
                                    5.0,
                                    alpha(pal(26), if on { 0.55 } else { 0.30 }),
                                );
                                s += 11.0;
                            }
                        }
                    }
                }
                if let Some(k) = v.told {
                    // lo que me dijo: ese es el mío
                    let c0 = k as f32 * size;
                    rect(c0 + 1.0, size - 2.0, 0.0, long, alpha(pal(18), 0.16));
                    for e in [c0 + 1.0, c0 + size - 2.0] {
                        rect(e, 1.0, 0.0, long, alpha(pal(18), 0.8));
                    }
                }
            }
            _ => {}
        }
        if let Some(p) = d.pod.as_ref().filter(|p| p.land <= 0.0) {
            let r = CLOSE * z;
            let c = if p.near {
                pal(19)
            } else if p.air < 3.0 {
                pal(26)
            } else {
                pal(10)
            };
            disc(p.pos, r, alpha(c, if p.near { 0.12 } else { 0.06 }));
            let n = 36;
            for k in 0..n {
                let a = k as f32 / n as f32 * TAU + t * 0.5;
                let q = p.pos + Vec2::from_angle(a) * r;
                draw_rectangle(q.x.floor(), q.y.floor(), z.round(), z.round(), alpha(c, 0.9));
            }
            ring(p.pos, 8.0 + p.ring * 46.0 * z, alpha(c, (1.0 - p.ring * 1.6).max(0.0)));
        }
    }

    // ───────────────────────── a la altura de las naves ─────────────────────────

    pub fn draw_duo_things(&self, atlas: &Atlas, mats: &Mats) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        let (b, t, z) = (self.bounds, self.time, self.cam.zoom);
        if let Some(h) = self.half() {
            self.draw_half(h, atlas, mats);
        }
        self.draw_locks();
        // lo que viene del otro lado lleva su color y qué tan caliente está
        for f in self.foes.iter().filter(|f| f.hot > 0 && !f.ship.dead) {
            let p = f.ship.pos - vec2(0.0, f.ship.reach + 6.0);
            let n = f.hot as i32;
            for k in 0..n {
                let x = p.x - (n as f32 * 5.0 - 1.0) * 0.5 + k as f32 * 5.0;
                let y = p.y
                    + if (t * 5.0 + k as f32 * 0.3).fract() < 0.5 {
                        0.0
                    } else {
                        -1.0
                    };
                draw_triangle(
                    vec2(x, y - 2.0),
                    vec2(x + 4.0, y - 2.0),
                    vec2(x + 2.0, y + 2.0),
                    pal(10),
                );
            }
        }
        match &d.dare {
            Some(Running::Gates(g)) if g.wait <= 0.0 && !g.tail && !g.bad => {
                let (x, w) = (g.x * b.x, WALL * z);
                let (y, half) = (g.gap * b.y, g.half * b.y);
                slab(x, w, -4.0, y - half, true, t, z);
                slab(x, w, y + half, b.y + 4.0, false, t, z);
                // en el hueco va él
                for k in 0..5 {
                    let u = (t * 0.9 + k as f32 / 5.0).fract();
                    let q = x + w * u;
                    draw_rectangle(
                        q.floor(),
                        (y - half).floor(),
                        1.0,
                        half * 2.0,
                        alpha(pal(10), 0.22 * (u * PI).sin()),
                    );
                }
                atlas.draw(
                    d.mate_hull(),
                    vec2(x + w * 0.5, y),
                    0.0,
                    Color::new(1.0, 1.0, 1.0, 0.74 + 0.16 * (t * 9.0).sin()),
                );
            }
            Some(Running::Volley(v)) if v.fire > 0.0 => {
                let long = if v.tall { b.y } else { b.x };
                let size = (if v.tall { b.x } else { b.y }) / LANES as f32;
                let open = ((0.62 - v.fire) * 16.0).min(1.0) * (v.fire * 5.0).min(1.0);
                for k in (0..LANES).filter(|k| *k as u8 != v.mine()) {
                    let c = (k as f32 + 0.5) * size;
                    let wob = (t * 60.0 + k as f32 * 2.0).sin() * 1.5;
                    for (w, col) in [
                        (size * 0.98, alpha(pal(16), 0.55)),
                        (size * 0.74 + wob, alpha(pal(17), 0.85)),
                        (size * 0.46 + wob, pal(18)),
                        (size * 0.20, WHITE),
                    ] {
                        let w = (w * open).round().max(1.0);
                        let a = (c - w * 0.5).floor();
                        if v.tall {
                            draw_rectangle(a, -4.0, w, long + 8.0, col);
                        } else {
                            draw_rectangle(-4.0, a, long + 8.0, w, col);
                        }
                    }
                }
            }
            Some(Running::Ball(k)) if k.mine && k.wait <= 0.0 => self.draw_ball(k),
            Some(Running::Cannon(c)) => self.draw_cannon(c, d.at.y),
            Some(Running::Dark(_)) => {
                // él, con su faro (el halo se ve aunque atrás no haya nada que alumbrar)
                let p = d.at * b;
                let r = LAMP * z;
                for k in 0..6 {
                    let u = 1.0 - k as f32 / 6.0;
                    disc(p, r * u, Color::new(1.0, 0.74, 0.38, 0.028 + 0.012 * k as f32));
                }
                for k in 0..40 {
                    let a = k as f32 / 40.0 * TAU + t * 0.25;
                    let q = p + Vec2::from_angle(a) * r;
                    draw_rectangle(q.x.floor(), q.y.floor(), z.round(), z.round(), alpha(pal(11), 0.75));
                }
                for k in 0..14 {
                    // el polvo que se ve en la luz
                    let u = (t * (0.05 + 0.06 * hash(k)) + hash(k * 5 + 2)).fract();
                    let q = p + vec2((hash(k * 3) - 0.5) * 2.0 * r, (u - 0.5) * 2.0 * r);
                    if q.distance(p) < r {
                        draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(pal(19), 0.8));
                    }
                }
                atlas.draw(d.mate_hull(), p, 0.0, Color::new(1.0, 1.0, 1.0, 0.85));
            }
            _ => {}
        }
        if let Some(p) = &d.pod {
            self.draw_pod(p, atlas);
        }
        if self.duo_vista() {
            let p = d.at * b;
            for k in 0..3 {
                disc(
                    p - vec2(9.0 + 5.0 * k as f32, 0.0),
                    3.0 - k as f32 * 0.8,
                    alpha(pal([19, 10, 9][k]), 0.7),
                );
            }
            atlas.draw(d.mate_hull(), p, 0.0, WHITE);
        }
        if d.came > 0.0 {
            // su Pulso, alrededor de ti
            let k = 1.0 - d.came / 1.1;
            for i in 0..3 {
                ring(
                    self.player,
                    12.0 + 50.0 * k + 8.0 * i as f32,
                    alpha(pal([11, 10, 9][i]), 0.8 * (1.0 - k)),
                );
            }
        }
        if d.went > 0.0 {
            // el tuyo, yéndose
            let k = 1.0 - d.went / 0.9;
            let x = self.player.x * (1.0 - k * k * 1.3);
            let p = vec2(x, self.player.y);
            if x > -10.0 {
                disc(p, 6.0, alpha(pal(17), 0.6));
                disc(p, 4.0, pal(18));
                disc(p, 2.0, WHITE);
                line(p, p + vec2(40.0 * (1.0 - k), 0.0), 2.0, alpha(pal(18), 0.6));
            }
        }
    }

    fn draw_ball(&self, k: &Ball) {
        let (b, t, z) = (self.bounds, self.time, self.cam.zoom);
        let p = k.pos * b;
        for (i, q) in k.trail.iter().enumerate().skip(1) {
            let u = 1.0 - i as f32 / 16.0;
            disc(*q, 8.0 * z * u, alpha(pal(if i < 6 { 10 } else { 9 }), 0.34 * u));
        }
        let beat = 1.0 + 0.08 * (t * 14.0).sin() + k.hit * 1.2;
        let r = 9.0 * z * beat;
        disc(p, r + 4.0, alpha(pal(9), 0.30));
        disc(p, r + 1.5, pal(25));
        disc(p, r, pal(9));
        disc(p, r * 0.78, pal(10));
        disc(p - vec2(1.0, 1.0), r * 0.50, pal(11));
        disc(p - vec2(2.0, 2.0), r * 0.24, WHITE);
        // dos arcos que dan vueltas
        for j in 0..2 {
            let a0 = t * 5.0 * if j == 0 { 1.0 } else { -1.3 } + j as f32;
            let mut prev = p + Vec2::from_angle(a0) * (r + 4.0);
            for i in 1..=7 {
                let q = p + Vec2::from_angle(a0 + i as f32 * 0.24) * (r + 4.0 + (i % 2) as f32 * 1.5);
                line(prev, q, 1.0, if i % 3 == 0 { WHITE } else { pal(11) });
                prev = q;
            }
        }
        if k.vel.x < 0.0 {
            // dónde va a pasar
            let y = p.y + k.vel.y * b.y * ((k.pos.x - self.player.x / b.x) / -k.vel.x).clamp(0.0, 0.9);
            dashed(
                p,
                vec2(self.player.x, y.clamp(18.0, b.y - 14.0)),
                4.0,
                -t * 50.0,
                alpha(pal(10), 0.45),
            );
        }
    }

    /// Una cápsula de escape con su ventanita.
    fn draw_pod(&self, p: &Pod, atlas: &Atlas) {
        let t = self.time;
        let hot = p.air < 3.0;
        let mut at = p.pos;
        if p.land > 0.0 {
            // cayendo: viene de arriba, en llamas
            let k = 1.0 - p.land;
            at = p.from.lerp(p.pos, k * k);
            for i in 0..9 {
                let q = p.from.lerp(p.pos, (k - i as f32 * 0.03).max(0.0).powi(2));
                disc(
                    q,
                    9.0 - i as f32,
                    alpha(pal([19, 11, 10, 9, 9, 8, 8, 7, 7][i]), 0.8 - 0.08 * i as f32),
                );
            }
            ring(p.pos, 12.0 + 40.0 * p.land, alpha(pal(10), 0.9));
            ring(p.pos, 4.0, pal(10));
        }
        let q = (at + vec2(0.0, (t * 3.0).sin() * 1.5)).floor();
        capsule(q, hot, t);
        if p.land > 0.0 {
            return;
        }
        // cuánto falta y cuánto aire queda
        let r = 16.0;
        for i in 0..40 {
            let u = i as f32 / 40.0;
            let a = -PI * 0.5 + u * TAU;
            let w = q + Vec2::from_angle(a) * r;
            let c = if u < p.k { pal(18) } else { alpha(pal(24), 0.8) };
            draw_rectangle(w.x.floor() - 1.0, w.y.floor() - 1.0, 2.0, 2.0, c);
        }
        let k = (p.air / p.full).clamp(0.0, 1.0);
        let c = if hot && (t * 8.0).fract() < 0.5 {
            WHITE
        } else {
            pal(if hot { 26 } else { 10 })
        };
        draw_rectangle(q.x - 17.0, q.y + 21.0, 34.0, 4.0, pal(25));
        draw_rectangle(q.x - 16.0, q.y + 22.0, (32.0 * k).round(), 2.0, c);
        let _ = atlas;
    }

    /// El candado del guardián y la llave que anda suelta.
    fn draw_locks(&self) {
        let t = self.time;
        for f in self.foes.iter().filter(|f| f.lock != Lock::None && !f.ship.dead) {
            let (p, r) = (f.ship.pos, f.ship.reach);
            match f.lock {
                Lock::Closed => {
                    // dos cadenas que le dan vueltas
                    for (s, k) in [(1.0f32, 0.0f32), (-1.0, 0.5)] {
                        let n = ((r + 7.0) * TAU / 7.0) as i32;
                        for i in 0..n {
                            let a = t * 0.7 * s + (i as f32 + k) * TAU / n as f32;
                            let q = p + vec2(a.cos() * (r + 7.0), a.sin() * (r + 7.0) * (0.45 + 0.4 * k));
                            let on = i % 2 == 0;
                            draw_rectangle(q.x.floor() - 2.0, q.y.floor() - 1.0, 4.0, 3.0, pal(25));
                            draw_rectangle(q.x.floor() - 1.0, q.y.floor(), 2.0, 1.0, pal(if on { 10 } else { 9 }));
                        }
                    }
                    let q = p + vec2(0.0, (t * 2.0).sin() * 1.5);
                    disc(q, 11.0, alpha(pal(25), 0.75));
                    draw_icon(&iconos::LOCK, q, 2.0, Ramp::Gold, 1.0);
                }
                Lock::Key => {
                    let q = p - vec2(0.0, r + 10.0 + (t * 3.0).sin().abs() * 2.0);
                    draw_icon(&iconos::KEY, q, 1.0, Ramp::Gold, 1.0);
                    for k in 0..3 {
                        let a = t * 3.0 + k as f32 * TAU / 3.0;
                        let w = p + Vec2::from_angle(a) * (r + 5.0);
                        draw_rectangle(w.x.floor(), w.y.floor(), 2.0, 2.0, pal(if k == 0 { 19 } else { 11 }));
                    }
                }
                Lock::Armor => {
                    // tres planchas que le dan vueltas
                    for i in 0..3 {
                        let a0 = t * 0.9 + i as f32 * TAU / 3.0;
                        for (g, c) in [(0.0, pal(25)), (1.0, pal(21)), (2.0, pal(19))] {
                            let n = (r * 0.42 + 4.0) as i32;
                            for j in 0..n {
                                let a = a0 + j as f32 * 1.5 / n as f32;
                                let q = p + Vec2::from_angle(a) * (r + 7.0 - g * 1.2);
                                let w = 4.0 - g;
                                draw_rectangle((q.x - w * 0.5).floor(), (q.y - w * 0.5).floor(), w, w, c);
                            }
                        }
                    }
                }
                // en lo oscuro, a veces, los ojos
                Lock::Shade if f.lit <= 0.0 && (t * 0.55 + hash((r * 13.0) as i32)).fract() < 0.24 => {
                    for s in [-3.0, 3.0] {
                        draw_rectangle((p.x + s).floor(), p.y.floor(), 2.0, 1.0, pal(26));
                    }
                }
                _ => {}
            }
        }
    }

    /// Tu cañón, en su riel, pegado al borde. Lo sube y lo baja él.
    fn draw_cannon(&self, c: &Cannon, his: f32) {
        let (b, t, z) = (self.bounds, self.time, self.cam.zoom);
        let come = (c.hunt.t / 1.2).min(1.0);
        let slide = -46.0 * z * (1.0 - come * come * (3.0 - 2.0 * come));
        let y = (c.aim * b.y).floor();
        let ready = 1.0 - (c.load / LOAD).clamp(0.0, 1.0);
        let hot = if c.fire > 0.0 { 1.0 } else { ready };
        let back = c.kick * 10.0 * z;
        // el riel, con dientes que corren con él
        draw_rectangle(slide, -2.0, 7.0 * z, b.y + 4.0, pal(25));
        draw_rectangle(slide, -2.0, 5.0 * z, b.y + 4.0, pal(23));
        draw_rectangle(slide + 4.0 * z, -2.0, z, b.y + 4.0, pal(21));
        let step = 8.0 * z;
        let mut q = y.rem_euclid(step) - step;
        while q < b.y {
            draw_rectangle(slide + z, q, 2.0 * z, 3.0 * z, pal(24));
            q += step;
        }
        if c.fire > 0.0 {
            // el rayo, de borde a borde
            let k = c.fire / 0.46;
            let open = ((1.0 - k) * 9.0).min(1.0) * (k * 3.5).min(1.0);
            let x0 = slide + 34.0 * z - back;
            for (w, col) in [
                (BORE * 2.7, alpha(pal(8), 0.35)),
                (BORE * 2.15, alpha(pal(9), 0.85)),
                (BORE * 1.55, pal(10)),
                (BORE * 0.95, pal(11)),
                (BORE * 0.45, WHITE),
            ] {
                let w = (w * z * open + (t * 90.0 + w).sin() * 1.6).round().max(1.0);
                draw_rectangle(x0, (y - w * 0.5).floor(), b.x - x0 + 8.0, w, col);
            }
            for i in 0..34 {
                // jirones que se lleva la corriente
                let x = x0 + (hash(i * 7) * b.x + t * (900.0 + 500.0 * hash(i))) % b.x;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let off = side * BORE * z * open * (0.75 + 0.75 * hash(i * 3 + (t * 14.0) as i32));
                let w = 8.0 + 16.0 * hash(i * 11);
                draw_rectangle(
                    x.floor(),
                    (y + off).floor(),
                    w,
                    1.0,
                    pal(if i % 3 == 0 { 19 } else { 11 }),
                );
            }
            disc(vec2(x0, y), BORE * 1.5 * z * open, alpha(pal(10), 0.8));
            disc(vec2(x0, y), BORE * 1.0 * z * open, WHITE);
        }
        // el cuerpo
        let x = slide - back;
        let part = |dx: f32, dy: f32, w: f32, h: f32, c: Color| {
            let (px, py) = ((x + dx * z).floor(), (y + dy * z).floor());
            draw_rectangle(px, py, (w * z).round(), (h * z).round(), c);
        };
        part(0.0, -14.0, 23.0, 28.0, pal(25));
        part(0.0, -13.0, 22.0, 26.0, pal(22));
        part(0.0, -13.0, 22.0, 2.0, pal(20));
        part(0.0, 9.0, 22.0, 4.0, pal(24));
        part(19.0, -11.0, 2.0, 22.0, pal(23));
        // la franja dice de quién es
        part(6.0, -13.0, 4.0, 26.0, pal(9));
        part(6.0, -13.0, 2.0, 26.0, pal(10));
        // tres celdas que se van llenando
        for k in 0..3 {
            let on = ready * 3.2 > k as f32 + 0.6 || c.fire > 0.0;
            let dy = 5.0 - 7.0 * k as f32;
            part(12.0, dy - 1.0, 6.0, 5.0, pal(25));
            part(13.0, dy, 4.0, 3.0, if on { pal(11) } else { pal(23) });
        }
        // el tubo
        part(21.0, -9.0, 14.0, 18.0, pal(25));
        part(22.0, -8.0, 12.0, 16.0, pal(21));
        part(22.0, -7.0, 12.0, 2.0, pal(19));
        part(22.0, 4.0, 12.0, 4.0, pal(23));
        part(26.0, -10.0, 3.0, 20.0, pal(25));
        part(27.0, -9.0, 1.0, 18.0, pal(20));
        part(33.0, -10.0, 5.0, 20.0, pal(25));
        part(34.0, -9.0, 3.0, 18.0, pal(20));
        part(
            35.0,
            -5.0,
            3.0,
            10.0,
            mix(pal(24), if hot > 0.85 { WHITE } else { pal(10) }, hot),
        );
        if hot > 0.5 && c.fire <= 0.0 {
            // la carga se junta en la boca
            let m = vec2(x + 40.0 * z, y);
            for k in 0..8 {
                let u = (t * 2.6 + hash(k)).fract();
                let q = m + Vec2::from_angle(k as f32 * 0.9 - 1.6 + t) * 26.0 * z * (1.0 - u);
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, alpha(pal(11), u));
            }
            disc(m, 5.0 * z * (hot - 0.5) * 2.0, alpha(pal(11), 0.9));
            disc(m, 3.0 * z * (hot - 0.5) * 2.0, WHITE);
        }
        // y a dónde va él ahora
        let to = (his * b.y).floor();
        if (to - y).abs() > 3.0 {
            draw_rectangle(slide + 24.0 * z, to, 8.0, 1.0, alpha(pal(10), 0.8));
        }
    }

    /// Medio núcleo: tu mitad es de metal; la que falta es un reflejo con el color del otro.
    fn draw_half(&self, h: &Mitad, atlas: &Atlas, mats: &Mats) {
        let t = self.time;
        let mate = self.duo.as_ref().map(|d| d.mate).unwrap_or_default();
        let low = h.asleep() || h.out > 0.0;
        let out = h.out > 0.0;
        // al juntarse, la otra mitad entra de lado hasta cerrar
        let join = if h.join > 0.0 {
            (h.join * 1.25).min(1.0).powi(3)
        } else {
            0.0
        };
        let gap = (9.0 + 2.0 * (t * 2.0).sin()) * (1.0 - join);
        let shake = if out || h.join > 0.0 {
            vec2((t * 71.0).sin(), (t * 57.0).cos()) * if h.join > 0.0 { 2.0 } else { 0.8 }
        } else {
            Vec2::ZERO
        };
        let p = h.pos + shake;
        let theme = ramp_color(h.ramp, 0.75);
        let hull = if out {
            Color::from_hex(0x5a5f78)
        } else if h.asleep() {
            Color::from_hex(0x77809c)
        } else {
            Color::from_hex(0xaab6d2)
        };
        let coat = Coat {
            hull,
            trim: if out { pal(23) } else { theme },
            beat: if low { -1.0 } else { 0.0 },
        };
        let id = CORE_FIRST + 1;
        // las placas que todavía giran alrededor de mi mitad
        let spin = (t * if low { 0.25 } else { 0.8 }).sin() * 0.22;
        let open = if out { 0.6 } else { 1.0 };
        let arms: [(f32, Part, f32); 5] = [
            (1.02, Part::Turret, 9.0),
            (0.66, Part::Armor, 13.0),
            (0.0, Part::Lance, 9.0),
            (-0.66, Part::Armor, 13.0),
            (-1.02, Part::Turret, 9.0),
        ];
        for (k, (u, part, r)) in arms.into_iter().enumerate() {
            // de este lado, las mías
            let a = PI + u * 1.35 + spin * if k % 2 == 0 { 1.0 } else { -0.6 };
            let l = (R + r + 3.0) * (0.86 + 0.14 * open) + 1.5 * (t * 3.0 + k as f32).sin();
            let q = p + Vec2::from_angle(a) * l;
            atlas.begin();
            atlas.strut(p + Vec2::from_angle(a) * (R - 6.0), q, &Coat { beat: -1.0, ..coat });
            atlas.hull(atlas_id(part, r), q, a, &coat);
            atlas.end();
            // y del otro, las de él, en su color
            let a2 = PI - a;
            let q2 = p + vec2(gap * 2.0, 0.0) + Vec2::from_angle(a2) * l;
            gl_use_material(&mats.sil);
            let k2 = 0.20 + 0.10 * (t * 5.0 + k as f32).sin() + 0.5 * join;
            atlas.draw(atlas_id(part, r), q2, a2, alpha(pal(10), k2));
            gl_use_default_material();
        }
        atlas.begin();
        atlas.hull_cut(id, p, 0.0, &coat, 0.0, 0.5);
        atlas.end();
        if h.hit > 0.0 {
            gl_use_material(&mats.sil);
            atlas.draw_cut(id, p, 0.0, alpha(WHITE, 0.85), 0.0, 0.5);
            gl_use_default_material();
        }
        // la mitad que falta: líneas de barrido que parpadean, más vivas cuanta más vida le queda
        let q = p + vec2(gap * 2.0, 0.0);
        let left = if mate.has(flag::OUT) {
            0.12
        } else {
            0.25 + 0.45 * mate.boss
        };
        gl_use_material(&mats.sil);
        atlas.draw_cut(id, q, 0.0, alpha(pal(10), left + 0.7 * join), 0.5, 1.0);
        gl_use_default_material();
        let (top, high) = (q.y - R - 1.0, R * 2.0 + 2.0);
        let mut y = (t * 16.0) % 4.0;
        while y < high {
            let w = (R * R - (y - R - 1.0).powi(2)).max(0.0).sqrt();
            draw_rectangle(
                q.x.floor(),
                (top + y).floor(),
                w,
                1.0,
                alpha(pal(11), 0.35 + 0.3 * join),
            );
            y += 4.0;
        }
        // el corte, al rojo
        for k in 0..(R as i32 * 2) / 3 {
            let y = p.y - R + 1.0 + k as f32 * 3.0;
            let j = (hash(k * 13 + (t * 9.0) as i32) - 0.5) * 5.0;
            let c = if out {
                pal(7)
            } else {
                [pal(11), WHITE, pal(10)][(k % 3) as usize]
            };
            draw_rectangle(
                (p.x + j).floor(),
                y.floor(),
                2.0,
                3.0,
                alpha(c, if low { 0.45 } else { 0.95 }),
            );
        }
        if !out {
            // chispas de una mitad a la otra
            for k in 0..3 {
                let s = (t * 11.0) as i32 + k * 17;
                let y = p.y + (hash(s) - 0.5) * R * 1.5;
                let mut a = vec2(p.x, y);
                for i in 1..=4 {
                    let c = vec2(p.x + gap * 2.0 * i as f32 / 4.0, y + (hash(s * 5 + i) - 0.5) * 9.0);
                    line(
                        a,
                        c,
                        1.0,
                        alpha(if k == 0 { WHITE } else { pal(11) }, if low { 0.35 } else { 0.9 }),
                    );
                    a = c;
                }
            }
        }
        if h.asleep() {
            for k in 0..3 {
                let u = (t * 0.45 + k as f32 / 3.0).fract();
                let q = p + vec2(-R * 0.4 - 14.0 * u, -R - 4.0 - 18.0 * u);
                let s = 2.0 + 2.0 * u;
                let c = alpha(pal(20), 1.0 - u);
                draw_rectangle(q.x.floor(), q.y.floor(), s + 1.0, 1.0, c);
                line(q + vec2(s, 1.0), q + vec2(0.0, s), 1.0, c);
                draw_rectangle(q.x.floor(), (q.y + s).floor(), s + 1.0, 1.0, c);
            }
        }
        if out {
            // el reloj de los siete segundos
            let k = (h.out / h.out_full()).clamp(0.0, 1.0);
            let n = 56;
            for i in 0..n {
                let u = i as f32 / n as f32;
                let w = p + vec2(gap, 0.0) + Vec2::from_angle(-PI * 0.5 + u * TAU) * (R + 12.0);
                let on = u < k;
                let c = if on {
                    pal(if h.out < 2.5 && (t * 8.0).fract() < 0.5 { 19 } else { 26 })
                } else {
                    alpha(pal(24), 0.7)
                };
                draw_rectangle(w.x.floor() - 1.0, w.y.floor() - 1.0, 3.0, 3.0, c);
            }
        }
        if h.open > 0.0 && h.open < 1.0 {
            for k in 0..3 {
                ring(p, R + 60.0 * (1.0 - h.open) + 8.0 * k as f32, alpha(theme, h.open));
            }
        }
    }

    // ───────────────────────── textos en su lugar ─────────────────────────

    pub fn draw_duo_labels(&self, txt: &Txt) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        let who = d.name();
        let tag = |s: &str, p: Vec2, c: Color| {
            let w = txt.width(s, 8);
            let x = (p.x - w * 0.5).round();
            txt.draw(s, x + 1.0, p.y.round() + 1.0, 8, pal(25));
            txt.draw(s, x, p.y.round(), 8, c);
        };
        for f in self.foes.iter().filter(|f| !f.ship.dead) {
            let q = self.to_view(f.ship.pos);
            let r = f.ship.reach / self.cam.zoom;
            match f.lock {
                Lock::Key => tag(&format!("LLAVE DE {who}"), q + vec2(0.0, r + 14.0), pal(11)),
                Lock::Closed => tag("CERRADO", q + vec2(0.0, r + 20.0), pal(10)),
                Lock::Armor => tag("BLINDADA", q + vec2(0.0, r + 18.0), pal(20)),
                _ => {}
            }
        }
        if let Some(p) = d.pod.as_ref().filter(|p| p.land <= 0.0) {
            let q = self.to_view(p.pos);
            let s = if p.near { "NO TE ALEJES" } else { "ACÉRCATE" };
            tag(s, q + vec2(0.0, 40.0), pal(if p.near { 18 } else { 10 }));
            tag(who, q - vec2(0.0, 24.0), pal(10));
        }
        if self.duo_vista() {
            tag(who, self.to_view(d.at * self.bounds) - vec2(0.0, 13.0), pal(10));
        }
        if let Some(h) = self.half().filter(|h| h.asleep() && h.t > 1.5) {
            let q = self.to_view(h.pos) + vec2(0.0, (R + 24.0) / self.cam.zoom);
            tag(&format!("DORMIDA: TUS BALAS VAN PARA {who}"), q, pal(18));
        }
        if let Some(h) = self.half().filter(|h| h.out > 0.0) {
            let q = self.to_view(h.pos) - vec2(0.0, (R + 20.0) / self.cam.zoom);
            tag(&format!("{:.0}", h.out.ceil()), q, pal(19));
        }
    }

    // ───────────────────────── la interfaz ─────────────────────────

    /// Botón para dejar de esperar al que se fue.
    pub fn alone_rect(&self) -> Option<Rect> {
        let lost = self.duo_lost_signal() && self.duo.as_ref().is_some_and(|d| d.quiet > 4.0);
        let paused = self.duo_on() && self.mode == Mode::Play && self.paused;
        let (vw, vh) = (self.screen.x, self.screen.y);
        if lost {
            let (x, y) = (vw * 0.5 - 64.0, vh * 0.5 + 24.0);
            Some(Rect::new(x.floor(), y.floor(), 128.0, 20.0))
        } else if paused {
            let x = (vw * 0.5 + 62.0).min(vw - 8.0 - self.inset() - 122.0);
            Some(Rect::new(x.floor(), (vh * 0.14 - 9.0).floor(), 122.0, 15.0))
        } else {
            None
        }
    }

    pub fn draw_duo_hud(&self, atlas: &Atlas, txt: &Txt, mats: &Mats, rx: f32) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let who = d.name();
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            text(s, (x - txt.width(s, size) * 0.5).round(), y, size, c);
        };
        if d.fallen.is_some() {
            return;
        }
        let m = &d.mate;
        let away = m.has(flag::RIFT);
        let down = m.has(flag::DOWN);

        // él, siempre a la vista: cómo va, cuánto Pulso tiene y a qué altura vuela
        let (w, h) = (74.0, 25.0);
        let (x0, y0) = (rx - w, 55.0);
        let call = self.mate_calls();
        let flash = call && (t * 7.0).fract() < 0.5;
        // si debajo pasa algo del reto, el panel se aclara para que se vea
        let clear = |p: Vec2, r: f32| {
            let q = self.to_view(p);
            let c = q.clamp(vec2(x0, y0), vec2(x0 + w, y0 + h));
            ((q.distance(c) - r) / 12.0).clamp(0.0, 1.0)
        };
        let zoom = self.cam.zoom;
        let things = self
            .foes
            .iter()
            .filter(|f| f.lock != Lock::None && !f.ship.dead)
            .map(|f| clear(f.ship.pos, f.ship.reach / zoom + 4.0));
        let marks = m.marks().iter().map(|q| clear(*q * self.bounds, 8.0));
        let see = 0.26 + 0.74 * things.chain(marks).fold(1.0, f32::min);
        draw_rectangle(x0, y0, w, h, Color::new(0.05, 0.04, 0.1, 0.62 * see * see));
        let edge = if flash { WHITE } else { pal(10) };
        draw_rectangle(x0 + w - 2.0, y0, 2.0, h, alpha(edge, see));
        if call {
            frame(
                x0 - 1.0,
                y0 - 1.0,
                w + 2.0,
                h + 2.0,
                1.0,
                if flash { WHITE } else { pal(9) },
            );
        }
        let ghost = if down || !m.has(flag::ALIVE) { 0.35 } else { 1.0 };
        atlas.draw(
            d.mate_hull(),
            vec2(x0 + 14.0, y0 + 12.0),
            0.0,
            Color::new(1.0, 1.0, 1.0, ghost * see),
        );
        text(who, x0 + 27.0, y0 + 9.0, 8, alpha(pal(10), see));
        for i in 0..m.hull_max.min(6) {
            let x = x0 + 27.0 + i as f32 * 7.0;
            let on = i < m.hull && !down;
            let c = if on {
                if m.hull == 1 && (t * 4.0).fract() < 0.5 {
                    pal(8)
                } else {
                    pal(10)
                }
            } else {
                pal(23)
            };
            let c = alpha(c, see);
            draw_triangle(vec2(x + 5.0, y0 + 15.0), vec2(x, y0 + 12.0), vec2(x, y0 + 18.0), c);
        }
        draw_rectangle(x0 + 27.0, y0 + 20.0, 42.0, 2.0, alpha(pal(24), see));
        let k = m.pulse.min(1.0);
        let c = if k >= 1.0 && (t * 3.0).fract() < 0.6 {
            WHITE
        } else {
            pal(18)
        };
        draw_rectangle(x0 + 27.0, y0 + 20.0, (42.0 * k).round(), 2.0, alpha(c, see));
        let state = if down {
            "CAYÓ EN TU MUNDO".to_string()
        } else if away && m.has(flag::LAND) {
            "VIENE LLEGANDO".to_string()
        } else if away {
            "EN OTRA REALIDAD".to_string()
        } else if m.has(flag::PICK) && self.mode == Mode::Play {
            "ELIGE UNA TARJETA".to_string()
        } else if d.edge && m.step < Step::Edge && m.leg == d.leg {
            "YA CASI LLEGA AL JEFE".to_string()
        } else {
            String::new()
        };
        // (mientras haya un cartel, que no se encimen)
        if !state.is_empty() && self.banners.is_empty() {
            text(&state, rx - txt.width(&state, 8), y0 + h + 9.0, 8, pal(21));
        }
        if !down && !away && m.has(flag::ALIVE) && self.mode == Mode::Play {
            let y = self
                .to_view(vec2(0.0, d.at.y * self.bounds.y))
                .y
                .clamp(8.0, vh - 8.0)
                .round();
            for (x, side) in [(0.0, 1.0), (vw, -1.0)] {
                draw_triangle(vec2(x, y - 5.0), vec2(x, y + 5.0), vec2(x + 6.0 * side, y), pal(25));
                draw_triangle(vec2(x, y - 4.0), vec2(x, y + 4.0), vec2(x + 5.0 * side, y), pal(10));
            }
        }
        if self.mode != Mode::Play {
            return;
        }

        // la otra mitad del jefe, debajo de la tuya
        if self.stage == Stage::Boss && m.leg == d.leg && m.step >= Step::Boss && !self.titan_hush() {
            let barw = (vw * 0.3).clamp(100.0, 180.0).round();
            let bx = ((vw - barw) * 0.5).round();
            let rift = self.rift_bar().or_else(|| self.titan_bar().filter(|_| self.unveiled()));
            let by = if rift.as_ref().is_some_and(|r| !r.sub.is_empty()) {
                32.0
            } else {
                21.0
            };
            let k = if m.step == Step::Sealed { 1.0 } else { m.boss };
            draw_rectangle(bx - 1.0, by, barw + 2.0, 4.0, pal(25));
            let c = if m.has(flag::OUT) {
                if (t * 6.0).fract() < 0.5 {
                    WHITE
                } else {
                    pal(26)
                }
            } else {
                pal(9)
            };
            draw_rectangle(bx, by + 1.0, (barw * k).round(), 2.0, c);
            if !m.has(flag::OUT) {
                draw_rectangle(bx, by + 1.0, (barw * k).round(), 1.0, pal(10));
            }
            let s = match m.step {
                Step::Boss => who.to_string(),
                Step::Sealed => format!("LA MITAD DE {who} TE ESPERA"),
                _ if m.has(flag::OUT) => format!("LA DE {who} YA CAYÓ"),
                _ => format!("LA MITAD DE {who}"),
            };
            text_c(&s, vw * 0.5, by + 13.0, 8, pal(10));
        }

        // lo que viene en camino
        for (left, l) in d.inbound.iter().take(2) {
            if *left >= LEAK_WARN {
                continue;
            }
            let y = self.to_view(vec2(0.0, l.y * self.bounds.y)).y.clamp(16.0, vh - 12.0);
            let k = 1.0 - left / LEAK_WARN;
            for i in 0..3 {
                let u = (t * 2.6 + i as f32 / 3.0).fract();
                let x = vw - 4.0 - 26.0 * u;
                let c = alpha(pal(10), (1.0 - u) * (0.4 + 0.6 * k));
                draw_triangle(vec2(x, y - 6.0), vec2(x, y + 6.0), vec2(x - 7.0, y), c);
            }
            let s = format!("SE LE ESCAPÓ A {who}");
            let w = txt.width(&s, 8);
            text(
                &s,
                vw - w - 40.0,
                y + 3.0,
                8,
                pal(if (t * 6.0).fract() < 0.6 { 10 } else { 19 }),
            );
        }
        self.draw_dare_hud(d, atlas, txt, mats, rx);
        if let Some(left) = self.beat_window() {
            // soltó el suyo: hay que alcanzarlo
            let c = if (t * 9.0).fract() < 0.5 { WHITE } else { pal(10) };
            let y = (vh * 0.66).round();
            text_c(&format!("¡{who} YA SOLTÓ! ¡AHORA TÚ!"), vw * 0.5, y, 16, c);
            let bw = 160.0;
            draw_rectangle((vw * 0.5 - bw * 0.5).round() - 1.0, y + 6.0, bw + 2.0, 5.0, pal(25));
            draw_rectangle(
                (vw * 0.5 - bw * 0.5).round(),
                y + 7.0,
                (bw * left / 1.6).round(),
                3.0,
                pal(10),
            );
        }
    }

    fn draw_alone(&self, txt: &Txt, mats: &Mats) {
        let Some(r) = self.alone_rect() else { return };
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.09, 0.07, 0.16, 1.0));
        frame(r.x, r.y, r.w, r.h, 1.0, pal(21));
        gl_use_material(&mats.text_ui);
        txt.center(
            &format!("SEGUIR SIN {}", self.mate_name()),
            r.x + r.w * 0.5 + 1.0,
            r.y + r.h * 0.5 + 3.0,
            8,
            pal(20),
        );
        gl_use_material(&mats.ui);
    }

    /// Encima del menú de pausa: quién la puso, y cómo dejar de esperarlo.
    pub fn draw_duo_pause(&self, txt: &Txt, mats: &Mats) {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        self.draw_alone(txt, mats);
        if d.paused_by {
            let s = format!("{} DETUVO EL JUEGO", d.name());
            let (x, y) = (self.screen.x * 0.5, (self.screen.y * 0.14 + 21.0).round());
            gl_use_material(&mats.text_ui);
            txt.center(&s, x, y, 8, pal(10));
            gl_use_material(&mats.ui);
        }
    }

    /// Los letreros del reto que está pasando.
    fn draw_dare_hud(&self, d: &Duo, atlas: &Atlas, txt: &Txt, mats: &Mats, rx: f32) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let who = d.name();
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x + 1.0, y + 1.0, size, pal(25));
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            text(s, (x - txt.width(s, size) * 0.5).round(), y, size, c);
        };
        match &d.dare {
            Some(Running::Gates(g)) => {
                // cuántas faltan
                let x0 = vw * 0.5 - g.n as f32 * 6.0;
                for k in 0..g.n {
                    let x = (x0 + k as f32 * 12.0).round();
                    let c = if k < g.i { pal(12) } else { pal(22) };
                    let y = vh - 13.0;
                    draw_rectangle(x, y, 7.0, 2.0, c);
                    draw_rectangle(x, y + 6.0, 7.0, 2.0, c);
                    if k == g.i && (t * 4.0).fract() < 0.6 {
                        draw_rectangle(x + 2.0, y + 3.0, 3.0, 2.0, pal(10));
                    }
                }
                if d.mate.gates < d.gates {
                    // él todavía no pasa: su hueco está donde estás tú
                    let c = if (t * 5.0).fract() < 0.6 { pal(11) } else { WHITE };
                    text_c(&format!("¡QUIETO! FALTA {who}"), vw * 0.5, vh * 0.80, 16, c);
                }
            }
            Some(Running::Volley(v)) if v.warning() => {
                let left = (1.0 - v.t / v.warn).clamp(0.0, 1.0);
                let hot = v.warn - v.t < 1.2 && (t * 9.0).fract() < 0.5;
                let clock = if hot { WHITE } else { pal(26) };
                let n = LANES as f32;
                let at = |k: u8, along: f32| -> Vec2 {
                    let u = (k as f32 + 0.5) / n;
                    if v.tall {
                        vec2(vw * u, vh * along)
                    } else {
                        vec2(vw * along, vh * u)
                    }
                };
                // el carril de él, con su nave adentro: es lo que hay que tocar
                let his = v.his();
                let p = at(his, if v.tall { 0.66 } else { 0.64 });
                let told = v.sent == Some(his);
                let s = match v.sent {
                    Some(k) if k == his => format!("YA LE AVISASTE A {who}"),
                    Some(_) => format!("¡ESE NO! EL DE {who} ES ESTE"),
                    None if self.pad.enabled => format!("TOCA AQUÍ: ES EL DE {who}"),
                    None => format!("CLIC AQUÍ: ES EL DE {who}"),
                };
                let w = txt.width(&s, 8) + 32.0;
                let x = p.x.clamp(w * 0.5 + 6.0, vw - w * 0.5 - 6.0).round();
                let (y, c) = (p.y.round(), pal(if told { 12 } else { 10 }));
                let pop = if told { 0.0 } else { ((t * 5.0).sin() * 1.5).round() };
                draw_rectangle(x - w * 0.5, y - 9.0, w, 18.0, Color::new(0.05, 0.04, 0.1, 0.82));
                frame(
                    x - w * 0.5 - pop,
                    y - 9.0 - pop,
                    w + 2.0 * pop,
                    18.0 + 2.0 * pop,
                    1.0,
                    c,
                );
                atlas.draw(d.mate_hull(), vec2(x - w * 0.5 + 13.0, y - 1.0), 0.0, WHITE);
                text(&s, x - w * 0.5 + 25.0, y + 2.0, 8, c);
                draw_rectangle(x - w * 0.5 + 1.0, y + 6.0, ((w - 2.0) * left).round(), 2.0, clock);
                // y el mío, junto a mi nave: qué hago y cuánto me queda
                let me = self.to_view(self.player);
                let mine = Self::lane_at(v.tall, self.player / self.bounds);
                let (s, c) = match v.told {
                    None if (t * 3.0).fract() < 0.6 => ("¿Y EL TUYO?", pal(18)),
                    None => ("¿Y EL TUYO?", WHITE),
                    Some(k) if k == mine => ("AHÍ ES", pal(12)),
                    Some(_) => ("¡MUÉVETE!", if (t * 6.0).fract() < 0.5 { WHITE } else { pal(18) }),
                };
                let x = me.x.clamp(34.0, vw - 34.0).round();
                let y = if me.y > 40.0 { me.y - 17.0 } else { me.y + 26.0 }.round();
                text_c(s, x, y, 8, c);
                draw_rectangle(x - 23.0, y + 3.0, 46.0, 4.0, pal(25));
                draw_rectangle(x - 22.0, y + 4.0, (44.0 * left).round(), 2.0, clock);
                if let Some(k) = v.told {
                    let p = at(k, if v.tall { 0.34 } else { 0.26 });
                    let c = if (t * 5.0).fract() < 0.6 { pal(18) } else { WHITE };
                    if k != mine {
                        text_c("¡AQUÍ!", p.x, p.y + 5.0, 16, c);
                    }
                }
            }
            Some(Running::Ball(k)) => {
                let x0 = vw * 0.5 - k.goal as f32 * 4.0;
                for i in 0..k.goal {
                    let c = if i < k.n { pal(10) } else { pal(23) };
                    disc(vec2(x0 + i as f32 * 8.0 + 3.0, vh - 9.0), 2.5, c);
                }
                if !k.mine {
                    let u = (t * 2.0).fract();
                    draw_triangle(
                        vec2(rx - 8.0 + 6.0 * u, vh * 0.5 - 5.0),
                        vec2(rx - 8.0 + 6.0 * u, vh * 0.5 + 5.0),
                        vec2(rx - 1.0 + 6.0 * u, vh * 0.5),
                        alpha(pal(10), 1.0 - u),
                    );
                    let s = format!("LO TIENE {who}");
                    text(&s, rx - 14.0 - txt.width(&s, 8), vh * 0.5 + 3.0, 8, pal(10));
                }
            }
            Some(Running::Cannon(c)) if c.hunt.t > 1.7 => {
                let me = self.to_view(self.player);
                let r = BORE / self.cam.zoom.max(0.5);
                let mut good = false;
                for m in d.mate.marks() {
                    // las blindadas de él, a la altura a la que me tengo que poner
                    let q = self.to_view(*m * self.bounds).round();
                    let on = (me.y - q.y).abs() < r + 5.0;
                    good |= on;
                    let col = if on { WHITE } else { pal(10) };
                    let k = 11.0 + (t * 6.0).sin().round();
                    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        let w = q + vec2(sx, sy) * k;
                        draw_rectangle(w.x - if sx > 0.0 { 4.0 } else { 0.0 }, w.y, 5.0, 1.0, col);
                        draw_rectangle(w.x, w.y - if sy > 0.0 { 4.0 } else { 0.0 }, 1.0, 5.0, col);
                    }
                    draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, col);
                    let mut x = me.x + 20.0;
                    while x < q.x - 16.0 {
                        draw_rectangle(x.round(), q.y, 3.0, 1.0, alpha(col, 0.45));
                        x += 9.0;
                    }
                }
                // cuánto le falta a su cañón, alrededor de mi nave: lo estoy apuntando yo
                let ready = 1.0 - (c.load / LOAD).clamp(0.0, 1.0);
                for i in 0..24 {
                    let u = i as f32 / 24.0;
                    let q = me + Vec2::from_angle(-PI * 0.5 + u * TAU) * 17.0;
                    let on = u < ready || c.fire > 0.0;
                    let col = if on {
                        if good {
                            WHITE
                        } else {
                            pal(10)
                        }
                    } else {
                        alpha(pal(24), 0.7)
                    };
                    draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, col);
                }
                self.draw_pips(&c.hunt);
                let s = if d.mate.marks().is_empty() {
                    format!("TÚ APUNTAS EL CAÑÓN DE {who}")
                } else if good {
                    "¡AHÍ! AGUANTA ESA ALTURA".to_string()
                } else {
                    format!("PONTE A LA ALTURA DE LAS BLINDADAS DE {who}")
                };
                text_c(&s, vw * 0.5, vh - 15.0, 8, if good { pal(12) } else { pal(10) });
            }
            Some(Running::Dark(k)) if k.hunt.t > 1.5 => {
                let me = self.to_view(self.player);
                let mut good = false;
                for (i, m) in d.mate.marks().iter().enumerate() {
                    // las que él no ve: hay que volar encima
                    let q = self.to_view(*m * self.bounds).round();
                    let on = me.distance(q) < LAMP / self.cam.zoom.max(0.5);
                    good |= on;
                    let col = if on { WHITE } else { pal(10) };
                    let r0 = 6.0 + (t * 5.0 + i as f32).sin().abs();
                    ring(q, r0, col);
                    for j in 0..8 {
                        let dir = Vec2::from_angle(j as f32 * TAU / 8.0 + t * 0.7);
                        line(q + dir * (r0 + 3.0), q + dir * (r0 + 6.0), 1.0, col);
                    }
                    if !on {
                        dashed(me, q, 3.0, -t * 24.0, alpha(pal(10), 0.35));
                    }
                }
                self.draw_pips(&k.hunt);
                let s = if d.mate.marks().is_empty() {
                    format!("TÚ ERES LA LUZ DE {who}")
                } else if good {
                    format!("¡ASÍ! {who} YA LA VE")
                } else {
                    format!("ALÚMBRALE A {who}: VUELA SOBRE LA MARCA")
                };
                text_c(&s, vw * 0.5, vh - 15.0, 8, if good { pal(12) } else { pal(10) });
            }
            Some(Running::Locks(l)) => {
                let s = match (l.key, l.open || l.free) {
                    (false, _) => format!("ROMPE LA LLAVE DE {who}"),
                    (true, false) => format!("AGUANTA: {who} BUSCA TU LLAVE"),
                    (true, true) => "¡TUMBA A TU GUARDIÁN!".to_string(),
                };
                text_c(&s, vw * 0.5, vh - 8.0, 8, pal(10));
            }
            _ => {}
        }
    }

    /// Cuántas de las mías cayeron, cuántas pasaron y cuántas faltan.
    fn draw_pips(&self, h: &Hunt) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let x0 = (vw * 0.5 - h.n as f32 * 5.0).round();
        for k in 0..h.n {
            let c = if k < h.down {
                pal(12)
            } else if k < h.down + h.lost {
                pal(8)
            } else {
                pal(22)
            };
            draw_rectangle(x0 + k as f32 * 10.0, vh - 9.0, 8.0, 5.0, pal(25));
            draw_rectangle(x0 + k as f32 * 10.0 + 1.0, vh - 8.0, 6.0, 3.0, c);
        }
    }

    /// Lo que ve el que cayó: el mundo del otro, por la ventana de su cápsula.
    pub fn draw_scan(&self, atlas: &Atlas, txt: &Txt, mats: &Mats) {
        let Some(d) = &self.duo else { return };
        let Some(f) = &d.fallen else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let who = d.name();
        let k = (f.t / 0.7).min(1.0);
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, (x - txt.width(s, size) * 0.5).round(), y, size, c);
            gl_use_material(&mats.ui);
        };
        // la ventana: abre desde una línea, como un televisor viejo
        let full = Rect::new(
            (vw * 0.09).floor(),
            (vh * 0.14).floor(),
            (vw * 0.82).floor(),
            (vh * 0.66).floor(),
        );
        let open = k * k * (3.0 - 2.0 * k);
        let h = (full.h * open).max(2.0).floor();
        let r = Rect::new(full.x, (full.y + (full.h - h) * 0.5).floor(), full.w, h);
        // afuera, la cabina a oscuras; adentro se ve su mundo
        let dark = Color::new(0.02, 0.022, 0.05, 0.97 * k.sqrt());
        draw_rectangle(0.0, 0.0, vw, r.y, dark);
        draw_rectangle(0.0, r.y + r.h, vw, vh - r.y - r.h, dark);
        draw_rectangle(0.0, r.y, r.x, r.h, dark);
        draw_rectangle(r.x + r.w, r.y, vw - r.x - r.w, r.h, dark);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.02, 0.05, 0.13, 0.42));
        // el marco, de metal, con sus tornillos
        for (g, c) in [
            (5.0, pal(25)),
            (4.0, pal(23)),
            (3.0, pal(22)),
            (2.0, pal(24)),
            (1.0, pal(25)),
        ] {
            frame(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, 1.0, c);
        }
        if open < 1.0 {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.8, 0.95, 1.0, 0.75 * (1.0 - open)));
            return;
        }
        for (x, y) in [(0.0, 0.0), (r.w, 0.0), (0.0, r.h), (r.w, r.h)] {
            let q = vec2(r.x + x, r.y + y) + vec2(if x > 0.0 { 1.0 } else { -4.0 }, if y > 0.0 { 1.0 } else { -4.0 });
            draw_rectangle(q.x - 1.0, q.y - 1.0, 5.0, 5.0, pal(25));
            draw_rectangle(q.x, q.y, 3.0, 3.0, pal(21));
            draw_rectangle(q.x + 1.0, q.y + 1.0, 1.0, 1.0, pal(24));
        }
        let at = |p: Vec2| vec2(r.x + p.x * r.w, r.y + p.y * r.h);
        let inside = |p: Vec2, m: f32| p.x > r.x + m && p.x < r.x + r.w - m && p.y > r.y + m && p.y < r.y + r.h - m;
        let scale = r.w / self.bounds.x.max(1.0);
        for (i, (p, size, hue)) in f.scan.foes.iter().enumerate() {
            let s = *size * 80.0 * scale;
            let p = at(*p);
            if inside(p, s.min(20.0)) {
                echo(atlas, p, s, *hue, i as i32, t);
            }
        }
        gl_use_material(&mats.ui);
        for p in &f.scan.shots {
            let p = at(*p);
            if inside(p, 3.0) {
                draw_rectangle(p.x.floor() - 2.0, p.y.floor() - 2.0, 5.0, 5.0, alpha(pal(26), 0.35));
                draw_rectangle(p.x.floor() - 1.0, p.y.floor() - 1.0, 3.0, 3.0, pal(26));
                draw_rectangle(p.x.floor(), p.y.floor(), 1.0, 1.0, WHITE);
            }
        }
        // él, disparando
        let him = at(d.at).clamp(vec2(r.x + 12.0, r.y + 10.0), vec2(r.x + r.w - 12.0, r.y + r.h - 10.0));
        for i in 0..5 {
            let x = him.x + 12.0 + (t * 300.0 + i as f32 * 46.0) % 230.0;
            if x < r.x + r.w - 6.0 {
                draw_rectangle(x.floor(), him.y.floor(), 6.0, 1.0, alpha(pal(10), 0.9));
                draw_rectangle(x.floor() + 4.0, him.y.floor(), 2.0, 1.0, WHITE);
            }
        }
        for i in 0..3 {
            let c = alpha(pal([19, 10, 9][i]), 0.8 - 0.2 * i as f32);
            disc(him - vec2(9.0 + 4.0 * i as f32, 0.0), 2.5 - i as f32 * 0.7, c);
        }
        atlas.draw(d.mate_hull(), him, 0.0, WHITE);
        ring(him, 14.0 + (t * 4.0).sin(), alpha(pal(10), 0.6));
        let ny = if him.y - r.y > 30.0 { him.y - 17.0 } else { him.y + 24.0 };
        text_c(who, him.x.clamp(r.x + 26.0, r.x + r.w - 26.0), ny, 8, pal(10));
        if let Some((p, air, k)) = d.mate.pod {
            let q = at(p);
            let hot = air < 0.35;
            let c = if hot && (t * 7.0).fract() < 0.5 { WHITE } else { pal(18) };
            dashed(q, him, 3.0, t * 30.0, alpha(pal(18), 0.6));
            ring(q, CLOSE * scale, alpha(c, 0.85));
            disc(q, CLOSE * scale, alpha(c, 0.06));
            capsule(q.floor(), hot, t);
            for i in 0..40 {
                let u = i as f32 / 40.0;
                let w = q + Vec2::from_angle(-PI * 0.5 + u * TAU) * 16.0;
                let c = if u < k { pal(18) } else { alpha(pal(24), 0.8) };
                draw_rectangle(w.x.floor() - 1.0, w.y.floor() - 1.0, 2.0, 2.0, c);
            }
            if f.push.length() > 0.05 {
                // hacia dónde te empujas
                let v = f.push.normalize_or_zero();
                let n = vec2(-v.y, v.x);
                let e = q + v * 24.0;
                draw_triangle(e + v * 7.0, e + n * 5.0, e - n * 5.0, pal(18));
                for i in 0..4 {
                    let s = (t * 5.0 + i as f32 * 0.25).fract();
                    disc(
                        q - v * (12.0 + 14.0 * s),
                        2.0 * (1.0 - s),
                        alpha(WHITE, 0.8 * (1.0 - s)),
                    );
                }
            }
            // el aire
            let bw = (vw * 0.5).round();
            let (bx, by) = ((vw * 0.5 - bw * 0.5).round(), full.y + full.h + 11.0);
            draw_rectangle(bx - 1.0, by - 1.0, bw + 2.0, 6.0, pal(25));
            draw_rectangle(bx, by, (bw * air).round(), 4.0, if hot { pal(26) } else { pal(18) });
            text_c("AIRE", bx - 18.0, by + 6.0, 8, if hot { pal(26) } else { pal(18) });
            let s = if self.pad.enabled {
                format!("ARRASTRA PARA ACERCARTE A {who}")
            } else {
                format!("MUÉVETE PARA ACERCARTE A {who}")
            };
            text_c(
                &s,
                vw * 0.5,
                by + 18.0,
                8,
                pal(if (t * 3.0).fract() < 0.7 { 19 } else { 21 }),
            );
        } else {
            let s = if d.mate.has(flag::RIFT | flag::PICK) {
                format!("{who} VIENE DE OTRA REALIDAD: AGUANTA")
            } else {
                "CAYENDO".to_string()
            };
            text_c(&s, vw * 0.5, full.y + full.h + 20.0, 8, pal(10));
        }
        // barrido y vidrio
        let yy = r.y + (t * 40.0) % (r.h - 2.0);
        draw_rectangle(r.x, yy.floor(), r.w, 2.0, Color::new(0.7, 0.9, 1.0, 0.08));
        let mut y = r.y;
        while y < r.y + r.h {
            draw_rectangle(r.x, y, r.w, 1.0, Color::new(0.0, 0.0, 0.0, 0.20));
            y += 2.0;
        }
        for i in 0..5 {
            let i = i as f32;
            frame(
                r.x + i,
                r.y + i,
                r.w - 2.0 * i,
                r.h - 2.0 * i,
                1.0,
                Color::new(0.0, 0.0, 0.03, 0.5 - 0.1 * i),
            );
        }
        text_c(
            &format!("ESTÁS EN EL MUNDO DE {who}"),
            vw * 0.5,
            full.y - 10.0,
            16,
            pal(10),
        );
    }

    /// Se cortó la línea: encima de todo.
    pub fn draw_lost(&self, txt: &Txt, mats: &Mats) {
        let Some(d) = self.duo.as_ref().filter(|_| self.duo_lost_signal()) else {
            return;
        };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cy = (vh * 0.5).round();
        draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.02, 0.01, 0.05, 0.62));
        gl_use_material(&mats.text_ui);
        txt.center("SE CORTÓ LA SEÑAL", vw * 0.5, cy - 12.0, 16, pal(10));
        let s = format!("ESPERANDO A {}: {:.0} S", d.name(), d.quiet);
        txt.center(&s, vw * 0.5, cy + 4.0, 8, pal(20));
        gl_use_material(&mats.ui);
        if !self.paused {
            self.draw_alone(txt, mats);
        }
    }

    /// Mientras el otro termina de elegir.
    pub fn draw_wait(&self, atlas: &Atlas, txt: &Txt, mats: &Mats) {
        let Some(d) = &self.duo else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let who = d.name();
        let c = vec2(vw * 0.5, vh * 0.44).round();
        // los dos, a la par
        for k in 0..26 {
            let u = (t * 0.55 + hash(k) * 3.0).fract();
            let y = c.y - 34.0 + hash(k * 3 + 1) * 68.0;
            draw_rectangle(
                (c.x + 130.0 - 260.0 * u).floor(),
                y.floor(),
                6.0 + 8.0 * hash(k + 9),
                1.0,
                alpha(pal(22), 0.5),
            );
        }
        for (id, dy, ph, ramp) in [(PLAYER_ID, -19.0, 0.0, [19, 18, 17]), (MATE_ID, 19.0, 1.7, [19, 10, 9])] {
            let p = c + vec2((t * 1.3 + ph).sin() * 9.0, dy + (t * 2.0 + ph).sin() * 3.0);
            for k in 0..3 {
                disc(
                    p - vec2(20.0 + 6.0 * k as f32, 0.0),
                    4.5 - k as f32 * 1.2,
                    alpha(pal(ramp[k]), 0.75 - 0.2 * k as f32),
                );
            }
            atlas.draw_big(id, p, 0.0, 2.0, WHITE);
        }
        gl_use_material(&mats.text_ui);
        txt.center(&format!("ESPERANDO A {who}"), c.x, c.y - 48.0, 16, pal(10));
        let s = match d.mate.step {
            Step::Card => "ESTÁ ELIGIENDO SU TARJETA",
            Step::Gift => "ESTÁ ELIGIENDO LA TUYA",
            Step::Fly | Step::Edge | Step::Boss | Step::Sealed | Step::Half | Step::Clear => "YA CASI LLEGA",
            _ => "YA CASI",
        };
        txt.center(s, c.x, c.y + 48.0, 8, pal(21));
        gl_use_material(&mats.ui);
    }

    /// Al final: lo que hicieron el uno por el otro.
    pub fn draw_tale(&self, txt: &Txt, mats: &Mats, cx: f32, y: f32) -> f32 {
        let Some(d) = &self.duo else { return 0.0 };
        let who = d.name();
        gl_use_material(&mats.text_ui);
        txt.center("LO QUE HICIERON EL UNO POR EL OTRO", cx, y, 8, pal(10));
        let (c0, c1, c2) = (cx + 11.0, cx + 32.0, cx + 70.0);
        txt.center("TÚ", c1, y + 12.0, 8, pal(18));
        txt.center(who, c2, y + 12.0, 8, pal(10));
        let (a, b) = (d.tale, d.theirs);
        let rows = [
            ("RESCATES", a.rescues, b.rescues),
            ("PULSOS PRESTADOS", a.pulses, b.pulses),
            ("FUGAS ATAJADAS", a.caught, b.caught),
            ("PUERTAS CRUZADAS", a.gates, b.gates),
            ("AVISOS BUENOS", a.warned, b.warned),
            ("LLAVES ROTAS", a.keys, b.keys),
        ];
        let mut q = y + 23.0;
        for (s, m, h) in rows {
            txt.draw(s, (c0 - txt.width(s, 8)).round(), q, 8, pal(20));
            for (n, x, best) in [(m, c1, m > h), (h, c2, h > m)] {
                txt.center(&format!("{n}"), x, q, 8, pal(if best { 11 } else { 19 }));
            }
            q += 10.0;
        }
        gl_use_material(&mats.ui);
        q - y
    }
}
