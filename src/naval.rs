//! Naves capitales, dibujadas píxel por píxel al empezar la guerra: un casco simétrico con
//! cubiertas a distintas alturas, planchas, torretas y ventanas encendidas. Cada una es distinta.

use crate::dibujo::{disc, line};
use macroquad::prelude::*;

/// Generador propio: con la misma semilla sale la misma nave.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 100_000) as f32 / 100_000.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    fn int(&mut self, a: usize, b: usize) -> usize {
        a + (self.next() * (b - a) as f32) as usize
    }
}

pub struct Hull {
    pub body: Texture2D,
    /// Ventanas, luces y motores: se dibujan sin sombra.
    pub glow: Texture2D,
    pub size: Vec2,
    /// Medio ancho del casco en cada columna.
    pub prof: Vec<f32>,
    /// Puestos para torretas, desde el centro. La proa mira hacia +x.
    pub posts: Vec<Vec2>,
}

fn hex(c: u32) -> Color {
    Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}

/// Paletas de cada flota: del hueco más hondo a la cubierta más alta, ventanas y motores.
const TONES: [[u32; 6]; 2] = [
    [0x141a30, 0x25304f, 0x3b4c74, 0x5a7099, 0x8398bd, 0xc3d2e8],
    [0x1c0d17, 0x3a1623, 0x5f2532, 0x87393f, 0xb5604f, 0xe5a06c],
];
const LAMPS: [[u32; 3]; 2] = [[0xffe9a8, 0x6ff0ff, 0x2ce8f5], [0xffb45a, 0xff5a3c, 0xff7a22]];

/// `fleet`: 0 azul (afilada), 1 roja (dientes y púas).
pub fn hull(len: usize, seed: u32, fleet: usize) -> Hull {
    let mut r = Rng(seed.wrapping_mul(2_654_435_761) | 1);
    for _ in 0..5 {
        r.next();
    }
    let l = len as f32;
    let wide = l * r.range(0.13, 0.17) * if fleet == 0 { 1.0 } else { 1.12 };
    // el perfil: afinado en la proa, con escalones y alas
    let mut prof = vec![0.0f32; len];
    let mut step = 0.0;
    let mut left = 0;
    for (x, p) in prof.iter_mut().enumerate() {
        let t = x as f32 / l;
        if left == 0 {
            left = r.int(6, 15);
            step = r.range(-0.16, 0.12);
        }
        left -= 1;
        let mid = 0.62 + 0.38 * (std::f32::consts::PI * (t * 1.3).min(1.0)).sin();
        let nose = ((1.0 - t) / 0.34).min(1.0).powf(if fleet == 0 { 0.85 } else { 0.55 });
        *p = wide * (mid + step) * nose;
    }
    for _ in 0..2 {
        // un par de alas
        let c = r.range(0.14, 0.52) * l;
        let w = r.range(0.06, 0.12) * l;
        let out = wide * r.range(0.45, 0.95);
        for (x, p) in prof.iter_mut().enumerate() {
            let d = (x as f32 - c) / w;
            if d.abs() < 1.0 {
                let k = if fleet == 0 {
                    (1.0 - d).min(1.0) * 0.5 + 0.5
                } else {
                    1.0 - d.abs()
                };
                if d > -1.0 {
                    *p += out * k.max(0.0) * if d < -0.8 { 0.6 } else { 1.0 };
                }
            }
        }
    }
    if fleet == 1 {
        for (x, p) in prof.iter_mut().enumerate() {
            let t = x as f32 / l;
            if t > 0.55 && (x / 5).is_multiple_of(2) {
                *p += 2.0;
            }
        }
    }
    let half = prof.iter().cloned().fold(0.0, f32::max).ceil() as usize + 3;
    let (w, h) = (len + 6, half * 2 + 1);
    let at = |x: usize, y: usize| y * w + x;
    // alturas: 0 vacío, 1 casco, y las cubiertas encima
    let mut lv = vec![0u8; w * h];
    let decks = [(0.05, 0.86, 0.68), (0.12, 0.70, 0.42), (0.18, 0.50, 0.22)];
    for x in 0..len {
        let t = x as f32 / l;
        for y in 0..h {
            let d = (y as f32 - half as f32).abs();
            if d > prof[x] {
                continue;
            }
            let mut v = 1;
            for (k, (a, b, f)) in decks.iter().enumerate() {
                if t > *a && t < *b && d < wide * f {
                    v = k as u8 + 2;
                }
            }
            lv[at(x + 3, y)] = v;
        }
    }
    // salas, torres y zanjas, siempre en espejo
    let rooms = len / 9;
    for k in 0..rooms {
        let x0 = r.int(4, len.saturating_sub(20).max(6));
        let (rw, rh) = (r.int(4, 15), r.int(2, 7));
        let top = prof[x0].max(3.0) as usize;
        let y0 = r.int(0, top);
        let up = k % 4 != 0;
        for x in x0..(x0 + rw).min(len) {
            for dy in 0..rh {
                for s in [-1i32, 1] {
                    let y = half as i32 + s * (y0 + dy) as i32;
                    if y < 0 || y >= h as i32 {
                        continue;
                    }
                    let c = &mut lv[at(x + 3, y as usize)];
                    if *c > 0 {
                        *c = if up { (*c + 1).min(5) } else { (*c - 1).max(1) };
                    }
                }
            }
        }
    }
    let mut body = Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let mut glow = Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let tone = &TONES[fleet];
    let lamp = &LAMPS[fleet];
    let get = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            0
        } else {
            lv[at(x as usize, y as usize)]
        }
    };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let v = get(x, y);
            if v == 0 {
                let near = (-1..=1).any(|j| (-1..=1).any(|i| get(x + i, y + j) > 0));
                if near {
                    body.set_pixel(x as u32, y as u32, hex(0x0a0812));
                }
                continue;
            }
            // cada plancha tiene su tono; las juntas van más oscuras
            let my = (y - half as i32).unsigned_abs();
            let (px, py) = (x as u32 / 7, my / 5);
            let n = (px
                .wrapping_mul(73)
                .wrapping_add(py.wrapping_mul(151))
                .wrapping_add(seed)
                % 7) as f32
                / 7.0;
            let mut k = v as f32 - 0.1 + 0.5 * (n - 0.5);
            if (x as u32).is_multiple_of(7) || my % 5 == 4 {
                k -= 0.45;
            }
            // la luz viene de arriba a la izquierda
            let (up, lf) = (get(x, y - 1), get(x - 1, y));
            let (dn, rt) = (get(x, y + 1), get(x + 1, y));
            if up < v || lf < v {
                k += 0.9;
            } else if dn < v || rt < v {
                k -= 0.7;
            } else if up > v || lf > v {
                k -= 0.9;
            }
            let i = k.clamp(0.0, 4.99);
            let (a, b) = (hex(tone[i as usize]), hex(tone[i as usize + 1]));
            let f = i.fract();
            let c = Color::new(a.r + (b.r - a.r) * f, a.g + (b.g - a.g) * f, a.b + (b.b - a.b) * f, 1.0);
            body.set_pixel(x as u32, y as u32, c);
            // ventanas en los bordes de las cubiertas
            let rim = v >= 2 && (get(x, y - 2) < v || get(x, y + 2) < v) && !(up < v || dn < v);
            if rim && x % 3 != 0 && r.next() < 0.55 {
                glow.set_pixel(x as u32, y as u32, hex(lamp[(r.next() < 0.12) as usize]));
            }
        }
    }
    // motores en la popa y luces de posición
    for k in 0..3 {
        let y0 = (wide * [0.0, 0.42, 0.75][k]) as i32;
        for s in [-1i32, 1] {
            for dy in -2..=2i32 {
                let y = half as i32 + s * y0 + dy;
                for x in 0..3 {
                    if y >= 0 && y < h as i32 {
                        glow.set_pixel(x, y as u32, hex(if x > 1 { 0xffffff } else { lamp[2] }));
                    }
                }
            }
        }
    }
    let mut posts = Vec::new();
    for t in [0.24, 0.42, 0.60, 0.76] {
        let x = t * l;
        let y = prof[x as usize] * 0.62;
        for s in [-1.0f32, 1.0] {
            posts.push(vec2(x - l * 0.5, s * y));
        }
    }
    let tex = |i: &Image| {
        let t = Texture2D::from_image(i);
        t.set_filter(FilterMode::Nearest);
        t
    };
    Hull {
        body: tex(&body),
        glow: tex(&glow),
        size: vec2(w as f32, h as f32),
        prof,
        posts,
    }
}

impl Hull {
    /// ¿El punto (desde el centro, proa hacia +x) cae en el casco?
    pub fn inside(&self, q: Vec2) -> bool {
        let x = q.x + self.prof.len() as f32 * 0.5;
        x >= 0.0 && (x as usize) < self.prof.len() && q.y.abs() < self.prof[x as usize]
    }

    /// Dibuja un tramo del casco (`cut` va de popa a proa, 0..1) con la proa hacia `dir` (±1).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, at: Vec2, dir: f32, cut: (f32, f32), ang: f32, tint: Color, lamps: f32) {
        let s = self.size;
        let (a, b) = ((cut.0 * s.x).floor(), (cut.1 * s.x).floor());
        let w = b - a;
        if w < 1.0 {
            return;
        }
        // el centro del tramo, visto desde el centro de la nave
        let mid = ((a + b) * 0.5 - s.x * 0.5) * dir;
        let c = at + vec2(mid, 0.0);
        let src = Rect::new(a, 0.0, w, s.y);
        for (t, col) in [
            (&self.body, tint),
            (
                &self.glow,
                Color::new(lamps.min(1.0), lamps.min(1.0), lamps.min(1.0), tint.a),
            ),
        ] {
            draw_texture_ex(
                t,
                (c.x - w * 0.5).floor(),
                (c.y - s.y * 0.5).floor(),
                col,
                DrawTextureParams {
                    source: Some(src),
                    flip_x: dir < 0.0,
                    rotation: ang,
                    ..Default::default()
                },
            );
        }
    }
}

/// Una torreta de nave capital, con el cañón hacia `aim`.
pub fn draw_turret(p: Vec2, aim: f32, fleet: usize, hit: bool, big: bool) {
    let r = if big { 7.0 } else { 5.0 };
    let tone = &TONES[fleet];
    let d = Vec2::from_angle(aim);
    let side = vec2(-d.y, d.x) * 2.0;
    disc(p + vec2(1.0, 2.0), r + 1.0, Color::new(0.0, 0.0, 0.0, 0.5));
    disc(p, r + 1.0, hex(0x0a0812));
    disc(p, r, if hit { WHITE } else { hex(tone[3]) });
    disc(p - vec2(1.0, 1.0), r * 0.6, if hit { WHITE } else { hex(tone[4]) });
    for s in [-1.0f32, 1.0] {
        let o = p + side * 0.7 * s;
        line(o, o + d * (r + 5.0), 3.0, hex(0x0a0812));
        line(o, o + d * (r + 4.0), 1.0, if hit { WHITE } else { hex(tone[5]) });
    }
}
