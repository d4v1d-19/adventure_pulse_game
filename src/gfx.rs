//! Motor gráfico compartido: paleta, shaders, render targets, texto, atlas de sprites
//! y partículas. Es el mismo pipeline de Pulso Pixel (luces, sombras, normal maps, bloom).

pub use crate::idioma::{english, full_name, in_english, set_lang, settled, teach, tr, typed, Lang};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

pub use crate::sprites::{Atlas, Coat};

pub const FONT_TTF: &[u8] = include_bytes!("../assets/Silkscreen-Regular.ttf");
pub const MAX_PARTICLES: usize = 60_000;
pub const QUADS_PER_BATCH: usize = 8_000;
/// Líneas verticales objetivo de la resolución virtual.
pub const TARGET_LINES: f32 = 270.0;
/// Borde extra alrededor de la escena para que el temblor de pantalla no muestre vacío.
pub const MARGIN: f32 = 8.0;
pub const MAX_LIGHTS: usize = 16;
pub const MAX_BOXES: usize = 6;
pub const FRAMES: usize = 32;
/// Compilar con `PULSO_DEBUG=1` adelanta eventos y jefes y vuelve invencible al jugador.
pub const DEBUG: bool = option_env!("PULSO_DEBUG").is_some();

/// Paleta Endesga 32.
pub const PAL: [u32; 32] = [
    0xbe4a2f, 0xd77643, 0xead4aa, 0xe4a672, 0xb86f50, 0x733e39, 0x3e2731, 0xa22633, 0xe43b44, 0xf77622, 0xfeae34,
    0xfee761, 0x63c74d, 0x3e8948, 0x265c42, 0x193c3e, 0x124e89, 0x0099db, 0x2ce8f5, 0xffffff, 0xc0cbdc, 0x8b9bb4,
    0x5a6988, 0x3a4466, 0x262b44, 0x181425, 0xff0044, 0x68386c, 0xb55088, 0xf6757a, 0xe8b796, 0xc28569,
];

pub fn pal(i: usize) -> Color {
    let h = PAL[i];
    Color::from_rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255)
}

pub fn pal3(i: usize) -> Vec3 {
    let c = pal(i);
    vec3(c.r, c.g, c.b)
}

/// Rampas de color (de recién nacido a apagado) para partículas y anillos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ramp {
    Fire,
    Cyan,
    Magenta,
    Lime,
    Gold,
    Red,
    Steel,
}

pub const RAMPS: [[usize; 5]; 7] = [
    [19, 11, 9, 8, 7],
    [19, 18, 17, 16, 24],
    [19, 29, 28, 27, 25],
    [19, 11, 12, 13, 14],
    [19, 11, 10, 9, 5],
    [19, 29, 26, 7, 6],
    [19, 20, 21, 22, 23],
];
pub fn ramp_color(r: Ramp, t: f32) -> Color {
    let i = (((1.0 - t) * 5.0) as usize).min(4);
    pal(RAMPS[r as usize][i])
}

pub fn ramp_rgb(r: Ramp) -> Vec3 {
    pal3(RAMPS[r as usize][1])
}

/// Luz puntual que el shader del suelo usa con sombras (hasta 16 a la vez).
#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec2,
    pub z: f32,
    pub radius: f32,
    pub color: Vec3,
    pub intensity: f32,
}

/// Período del desplazamiento del terreno: 32 px × 289 (el módulo del hash del shader).
pub const SCROLL_WRAP: f32 = 32.0 * 289.0;

// ───────────────────────────── utilidades ─────────────────────────────

/// Potencia de exponente entero que cambia: la de fábrica le pide ayuda al sistema, y no todos la dan.
pub fn pow_n(x: f32, n: i32) -> f32 {
    (0..n).fold(1.0, |a, _| a * x)
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

pub fn rand_dir() -> Vec2 {
    Vec2::from_angle(gen_range(0.0, TAU))
}

pub fn dir_or(v: Vec2, fallback: Vec2) -> Vec2 {
    let l = v.length();
    if l > 1e-4 {
        v / l
    } else {
        fallback
    }
}

pub fn rot(v: Vec2, a: f32) -> Vec2 {
    Vec2::from_angle(a).rotate(v)
}

pub fn angle_lerp(a: f32, b: f32, t: f32) -> f32 {
    let mut d = (b - a).rem_euclid(TAU);
    if d > PI {
        d -= TAU;
    }
    a + d * t
}

/// Ángulo -> cuadro de la tira de 32 rotaciones.
pub fn frame_of(angle: f32) -> usize {
    ((angle.rem_euclid(TAU) / TAU * FRAMES as f32).round() as usize) % FRAMES
}

pub fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(if crate::idioma::english() { ',' } else { ' ' });
        }
        out.push(ch);
    }
    out
}

/// Empuja un círculo fuera de las cajas (pilares) y anula la velocidad contra la pared.
pub fn push_out(pos: &mut Vec2, vel: &mut Vec2, r: f32, boxes: &[Rect]) -> bool {
    let mut hit = false;
    for b in boxes {
        let c = vec2(pos.x.clamp(b.x, b.x + b.w), pos.y.clamp(b.y, b.y + b.h));
        let d = *pos - c;
        let d2 = d.length_squared();
        if d2 >= r * r {
            continue;
        }
        hit = true;
        if d2 > 1e-6 {
            let n = d / d2.sqrt();
            *pos = c + n * r;
            let vn = vel.dot(n);
            if vn < 0.0 {
                *vel -= n * vn;
            }
        } else {
            let (l, rr, t, bm) = (pos.x - b.x, b.x + b.w - pos.x, pos.y - b.y, b.y + b.h - pos.y);
            let m = l.min(rr).min(t).min(bm);
            if m == l {
                pos.x = b.x - r;
            } else if m == rr {
                pos.x = b.x + b.w + r;
            } else if m == t {
                pos.y = b.y - r;
            } else {
                pos.y = b.y + b.h + r;
            }
        }
    }
    hit
}

/// Textura de luz suave para el mapa de luces.
pub fn light_texture() -> Texture2D {
    let n: u16 = 32;
    let mut img = Image::gen_image_color(n, n, Color::new(1.0, 1.0, 1.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let r = (dx * dx + dy * dy).sqrt();
            img.set_pixel(
                x as u32,
                y as u32,
                Color::new(1.0, 1.0, 1.0, (1.0 - r).max(0.0).powi(2)),
            );
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// Texto con la fuente pixel (Silkscreen: 1 unidad de diseño = 1 píxel a 8 px).
///
/// Las letras se rasterizan una sola vez a 8 px en un atlas propio y los tamaños 16, 24 y
/// 32 son ese mismo dibujo ampliado 2, 3 o 4 veces. No se usa `draw_text` de macroquad
/// porque rasteriza según la densidad de la pantalla: con una densidad fraccionaria (un
/// navegador con zoom, o el panel de la app de Claude) las letras salían rotas.
pub struct Txt {
    tex: Texture2D,
    glyphs: std::collections::HashMap<char, Glyph>,
}

#[derive(Clone, Copy)]
struct Glyph {
    src: Rect,
    xmin: f32,
    top: f32,
    adv: f32,
}

impl Txt {
    pub fn new(ttf: &[u8], chars: &[char]) -> Txt {
        let font = fontdue::Font::from_bytes(ttf, fontdue::FontSettings::default()).expect("fuente embebida");
        let rasters: Vec<_> = chars.iter().map(|&c| (c, font.rasterize(c, 8.0))).collect();
        let w: usize = rasters.iter().map(|(_, (m, _))| m.width + 1).sum::<usize>().max(1);
        let h: usize = rasters.iter().map(|(_, (m, _))| m.height).max().unwrap_or(1).max(1);
        let mut img = Image::gen_image_color(w as u16, h as u16, Color::new(1.0, 1.0, 1.0, 0.0));
        let mut glyphs = std::collections::HashMap::new();
        let mut x0 = 0usize;
        for (c, (m, bmp)) in rasters {
            for yy in 0..m.height {
                for xx in 0..m.width {
                    if bmp[yy * m.width + xx] >= 110 {
                        img.set_pixel((x0 + xx) as u32, yy as u32, WHITE);
                    }
                }
            }
            glyphs.insert(
                c,
                Glyph {
                    src: Rect::new(x0 as f32, 0.0, m.width as f32, m.height as f32),
                    xmin: m.xmin as f32,
                    top: (m.height as i32 + m.ymin) as f32,
                    adv: m.advance_width.round(),
                },
            );
            x0 += m.width + 1;
        }
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        Txt { tex, glyphs }
    }

    fn k(size: u16) -> f32 {
        (size as f32 / 8.0).round().max(1.0)
    }

    pub fn draw(&self, s: &str, x: f32, y: f32, size: u16, color: Color) {
        let s = crate::idioma::tr(s);
        let k = Self::k(size);
        let (mut pen, y) = (x.round(), y.round());
        for ch in s.chars() {
            let Some(g) = self.glyphs.get(&ch) else {
                pen += 4.0 * k;
                continue;
            };
            if g.src.w > 0.0 {
                draw_texture_ex(
                    &self.tex,
                    pen + g.xmin * k,
                    y - g.top * k,
                    color,
                    DrawTextureParams {
                        dest_size: Some(vec2(g.src.w * k, g.src.h * k)),
                        source: Some(g.src),
                        ..Default::default()
                    },
                );
            }
            pen += g.adv * k;
        }
    }

    pub fn width(&self, s: &str, size: u16) -> f32 {
        let s = crate::idioma::tr(s);
        let k = Self::k(size);
        s.chars()
            .map(|c| self.glyphs.get(&c).map(|g| g.adv).unwrap_or(4.0) * k)
            .sum()
    }

    pub fn center(&self, s: &str, cx: f32, y: f32, size: u16, color: Color) {
        let w = self.width(s, size);
        self.draw(s, (cx - w * 0.5).round(), y, size, color);
    }
}

// ───────────────────────────── shaders GLSL ─────────────────────────────

pub const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec4 color;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

/// Lo que comparten el suelo y la vista desde el espacio: los colores de las capas de la
/// estrella y el gas de la explosión. Es el mismo dibujo a cualquier escala: por eso la cámara
/// puede salir de la supernova hasta verla entera sin que se note un corte.
macro_rules! star_glsl {
    () => {
        r#"
float nhash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
// ruido suave; en x da la vuelta cada `per` celdas (para los ángulos)
float pnoise(vec2 p, float per) {
    vec2 i = floor(p);
    vec2 f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    float x0 = mod(i.x, per);
    float x1 = mod(i.x + 1.0, per);
    float y0 = mod(i.y, 289.0);
    float y1 = mod(i.y + 1.0, 289.0);
    return mix(mix(nhash(vec2(x0, y0)), nhash(vec2(x1, y0)), f.x), mix(nhash(vec2(x0, y1)), nhash(vec2(x1, y1)), f.x), f.y);
}
// capas de la estrella, de afuera hacia adentro: H, He, C, Ne, O, Si, Fe
void shell(float k, out vec3 a, out vec3 b, out vec3 e) {
    if (k < 0.5) { a = vec3(0.24, 0.045, 0.05); b = vec3(0.40, 0.09, 0.06); e = vec3(1.0, 0.40, 0.12); }
    else if (k < 1.5) { a = vec3(0.27, 0.13, 0.04); b = vec3(0.42, 0.23, 0.06); e = vec3(1.0, 0.80, 0.28); }
    else if (k < 2.5) { a = vec3(0.07, 0.08, 0.11); b = vec3(0.13, 0.15, 0.20); e = vec3(0.60, 0.88, 1.0); }
    else if (k < 3.5) { a = vec3(0.14, 0.03, 0.13); b = vec3(0.23, 0.05, 0.19); e = vec3(1.0, 0.26, 0.62); }
    else if (k < 4.5) { a = vec3(0.02, 0.12, 0.15); b = vec3(0.04, 0.21, 0.20); e = vec3(0.25, 1.0, 0.72); }
    else if (k < 5.5) { a = vec3(0.10, 0.07, 0.22); b = vec3(0.17, 0.12, 0.35); e = vec3(0.62, 0.50, 1.0); }
    else { a = vec3(0.12, 0.12, 0.15); b = vec3(0.25, 0.25, 0.30); e = vec3(0.95, 0.50, 0.28); }
}
// Gas que se expande igual a toda escala. `th` es el ángulo en vueltas, `w` el logaritmo del
// radio menos lo que ya se expandió, `band` cuántas capas hacia adentro y `size` el radio en
// píxeles (cerca del centro el detalle ya no cabe y se vuelve neblina). `wind` es el color de lo
// que sopla el cadáver de la estrella, en el centro.
vec3 gas(float th, float w, float band, float size, vec3 wind, out float ridge, out vec3 bump) {
    float q1 = pnoise(vec2(th * 9.0, w * 2.0), 9.0);
    float q2 = pnoise(vec2(th * 11.0 + 5.0, w * 2.6 + 3.7), 11.0);
    vec2 v = vec2(th * 18.0 + 2.2 * q1, w * 3.1 + 1.9 * q2);
    float n1 = pnoise(v, 18.0);
    float n2 = pnoise(v * 2.0 + 7.3, 36.0);
    float n3 = pnoise(v * 4.0 + 2.1, 72.0);
    float f = n1 * 0.52 + n2 * 0.31 + n3 * 0.17;
    float fit = smoothstep(1.2, 5.0, size / 18.0);
    ridge = (1.0 - smoothstep(0.012, 0.075, abs(f - 0.5))) * fit;
    float knot = smoothstep(0.62, 0.80, n2) * smoothstep(0.55, 0.75, n3) * fit;
    float k = clamp(band + (n1 - 0.5) * 1.3, 0.0, 6.99);
    vec3 a;
    vec3 b;
    vec3 e;
    shell(floor(k), a, b, e);
    if (k >= 6.0) {
        // adentro del todo: el viento de lo que quedó en el centro
        a = wind * wind * 0.13 + vec3(0.012, 0.010, 0.030);
        b = wind * wind * 0.24 + vec3(0.015, 0.015, 0.040);
        e = wind;
    }
    bump = normalize(vec3((n1 - 0.5) * 1.8, (n2 - 0.5) * 1.8, 1.0));
    float haze = smoothstep(0.30, 0.75, mix(0.5, f, fit));
    return mix(a, b, n2) * (0.35 + 0.75 * haze) + e * (0.62 * ridge * (0.35 + 0.65 * n3 + 0.4 * n2) + 0.42 * knot);
}
// Disco de gas alrededor de un agujero negro. `r` va en radios del horizonte y `ph` es el ángulo.
// Adentro gira más rápido que afuera (Kepler): el dibujo se enrollaría sin fin, así que son dos
// copias que se turnan mientras cada una vuelve a empezar.
vec3 disk(float r, float ph, float t, out float dens) {
    float om = 13.0 * pow(r, -1.5);
    float lr = log(r);
    float acc = 0.0;
    for (int i = 0; i < 2; i++) {
        float k = float(i);
        float u = fract(t / 9.0 + k * 0.5);
        float turns = (ph - om * (u - 0.5) * 9.0 - 0.05 * t) / 6.2831853;
        vec2 c = vec2(turns * 5.0, lr * 13.0 + k * 31.7);
        float f = pnoise(c, 5.0) * 0.42 + pnoise(c * vec2(2.0, 2.3) + 3.1, 10.0) * 0.33 + pnoise(c * vec2(5.0, 4.7) + 9.7, 25.0) * 0.25;
        acc += f * (1.0 - abs(2.0 * u - 1.0));
    }
    // carriles claros y oscuros
    float lane = pnoise(vec2(3.0, lr * 17.0), 289.0) * 0.6 + pnoise(vec2(5.0, lr * 41.0), 289.0) * 0.4;
    dens = smoothstep(0.26, 0.74, acc * 0.72 + lane * 0.36);
    float T = pow(3.0 / r, 0.80);
    vec3 c = T > 0.60 ? mix(vec3(1.0, 0.56, 0.18), vec3(1.0, 0.93, 0.76), (T - 0.60) / 0.40)
        : (T > 0.30 ? mix(vec3(0.74, 0.20, 0.07), vec3(1.0, 0.56, 0.18), (T - 0.30) / 0.30)
        : mix(vec3(0.16, 0.05, 0.07), vec3(0.74, 0.20, 0.07), T / 0.30));
    float edge = smoothstep(2.85, 3.35, r);
    return c * (0.10 + 1.25 * dens * dens) * (0.10 + 1.15 * pow(3.0 / r, 1.10)) * edge;
}
"#
    };
}

/// Ruido, tramado y celdas: lo comparten los dos suelos (`FLOOR_FRAG` y el de `alterno.rs`).
#[macro_export]
macro_rules! noise_glsl {
    () => {
        r#"
// Todas las celdas miden 8, 16 o 32 px y el desplazamiento da la vuelta cada 32×289 px:
// así el hash (módulo 289) nunca pierde precisión y el terreno no tiene costuras.
float hash(vec2 p) {
    p = mod(p, 289.0);
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
vec2 hash2(vec2 p) { return vec2(hash(p), hash(p + 17.31)); }
float bayer2(vec2 a) { a = floor(a); return fract(a.x * 0.5 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }

// Voronoi: x = distancia al centro más cercano, y = a la segunda (en unidades de celda).
vec2 vor(vec2 x, out vec2 toc, out vec2 cid) {
    vec2 n = floor(x);
    vec2 f = x - n;
    float d1 = 8.0;
    float d2 = 8.0;
    toc = vec2(0.0);
    cid = n;
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 g = vec2(float(i), float(j));
            vec2 r = g + hash2(n + g) * 0.8 + 0.1 - f;
            float d = dot(r, r);
            if (d < d1) { d2 = d1; d1 = d; toc = r; cid = n + g; }
            else if (d < d2) { d2 = d; }
        }
    }
    return vec2(sqrt(d1), sqrt(d2));
}

"#
    };
}

/// La misma cuenta que `hash` en los shaders, para un punto entero de la rejilla.
fn lattice(x: usize, y: usize) -> f32 {
    let (x, y) = ((x % 289) as f32, (y % 289) as f32);
    let (a, b) = ((x * 123.34).fract(), (y * 456.21).fract());
    let k = a * (a + 45.32) + b * (b + 45.32);
    ((a + k) * (b + k)).fract()
}

/// Una textura de números de 0 a 1: dos por punto, cada uno en 16 bits (`BITS` en los shaders).
fn number_texture(side: usize, mut at: impl FnMut(usize, usize) -> [f32; 2]) -> Texture2D {
    let mut px = Vec::with_capacity(side * side * 4);
    for j in 0..side {
        for i in 0..side {
            for v in at(i, j) {
                let n = (v.clamp(0.0, 1.0) * 65535.0) as u32;
                px.push((n >> 8) as u8);
                px.push(n as u8);
            }
        }
    }
    let t = Texture2D::from_rgba8(side as u16, side as u16, &px);
    t.set_filter(FilterMode::Linear);
    t
}

/// La rejilla de números al azar de los suelos. La última fila y la última columna repiten la primera:
/// así el filtro cierra la vuelta. Leerla cuesta la mitad que sacar otra vez los cuatro vecinos.
pub fn noise_texture() -> Texture2D {
    number_texture(290, |i, j| [lattice(i % 289, j % 289), 0.0])
}

/// Celdas por lado de la nube, y cuántos puntos mide cada una.
const CLOUD_CELLS: usize = 31;
const CLOUD_FINE: usize = 24;

/// Nubes ya hechas: cuatro octavas de ruido en una sola lectura (antes eran dieciséis cuentas por
/// píxel, y un cielo de estos pide hasta siete). Trae dos: la de siempre y otra corrida.
pub fn cloud_texture() -> Texture2D {
    // cada octava cae en otro lado: si las rejillas coinciden, se ven rayas
    const OCTAVES: [(usize, f32, f32, f32); 4] = [
        (1, 0.0, 0.0, 0.50),
        (2, 7.3, 3.9, 0.27),
        (4, 19.6, 11.2, 0.15),
        (8, 41.7, 27.4, 0.08),
    ];
    let grid: Vec<Vec<f32>> = OCTAVES
        .iter()
        .map(|o| {
            let n = CLOUD_CELLS * o.0;
            (0..n * n).map(|k| lattice(k % n, k / n)).collect()
        })
        .collect();
    let cloud = |x: f32, y: f32| -> f32 {
        let mut sum = 0.0;
        for (o, g) in OCTAVES.iter().zip(&grid) {
            let n = CLOUD_CELLS * o.0;
            let (x, y) = (x * o.0 as f32 + o.1, y * o.0 as f32 + o.2);
            let (ix, iy) = (x.floor(), y.floor());
            let ease = |f: f32| f * f * (3.0 - 2.0 * f);
            let (fx, fy) = (ease(x - ix), ease(y - iy));
            let (i, j) = (
                (ix as i32).rem_euclid(n as i32) as usize,
                (iy as i32).rem_euclid(n as i32) as usize,
            );
            let (i1, j1) = ((i + 1) % n, (j + 1) % n);
            let a = g[j * n + i] + (g[j * n + i1] - g[j * n + i]) * fx;
            let b = g[j1 * n + i] + (g[j1 * n + i1] - g[j1 * n + i]) * fx;
            sum += (a + (b - a) * fy) * o.3;
        }
        sum
    };
    let n = CLOUD_CELLS * CLOUD_FINE;
    number_texture(n + 1, |i, j| {
        let (x, y) = ((i % n) as f32 / CLOUD_FINE as f32, (j % n) as f32 / CLOUD_FINE as f32);
        [cloud(x, y), cloud(x + 16.3, y - 5.4)]
    })
}

/// Bloques con altura y luces con sombra: el final de los dos suelos. Deja la luz en `light`.
#[macro_export]
macro_rules! lit_glsl {
    () => {
        r#"
    float height = 0.0;

    // ---- bloques (cajas con altura): compuertas, cristales o escudos térmicos ----
    float inb = -1.0;
    float ao = 1.0;
    for (int j = 0; j < 6; j++) {
        if (float(j) >= nboxes) break;
        vec4 b = boxes[j];
        vec2 lo = b.xy;
        vec2 hi = b.xy + b.zw;
        if (pc.x > lo.x && pc.y > lo.y && pc.x < hi.x && pc.y < hi.y) {
            inb = float(j);
            vec2 lf = ip - lo;
            vec2 sz = b.zw;
            bool rim = lf.x < 1.0 || lf.y < 1.0 || lf.x > sz.x - 2.0 || lf.y > sz.y - 2.0;
            height = BOXH;
            n = vec3(0.0, 0.0, 1.0);
            emis = vec3(0.0);
            if (bstyle < 0.5) {
                alb = vec3(0.40, 0.42, 0.58) * (0.93 + 0.07 * hash(ip));
                if (rim) {
                    alb = vec3(0.07, 0.06, 0.11);
                } else if (lf.y < 2.0) {
                    emis = vec3(0.17, 0.75, 0.85) * 0.7;
                    alb = vec3(0.2, 0.4, 0.5);
                } else if (lf.x < 3.0) {
                    n = vec3(-0.6, 0.0, 0.8);
                } else if (lf.y < 3.0) {
                    n = vec3(0.0, -0.6, 0.8);
                } else if (lf.x > sz.x - 4.0) {
                    n = vec3(0.6, 0.0, 0.8);
                } else if (lf.y > sz.y - 4.0) {
                    n = vec3(0.0, 0.6, 0.8);
                } else if (mod(lf.x + lf.y, 8.0) < 4.0 && lf.y > sz.y * 0.5 - 2.0 && lf.y < sz.y * 0.5 + 2.0) {
                    alb = vec3(0.62, 0.50, 0.15);
                }
            } else if (bstyle < 1.5) {
                vec2 fc = (lf + 0.5) / sz - 0.5;
                n = normalize(vec3(sign(fc.x) * (abs(fc.x) > abs(fc.y) ? 0.7 : 0.0), sign(fc.y) * (abs(fc.y) >= abs(fc.x) ? 0.7 : 0.0), 0.8));
                alb = vec3(0.55, 0.78, 0.92);
                if (rim) { alb = vec3(0.12, 0.2, 0.35); }
                else if (abs(abs(fc.x) - abs(fc.y)) < 0.03) { emis = vec3(0.5, 0.9, 1.0) * 0.45; }
            } else {
                alb = vec3(0.24, 0.24, 0.30) * (0.92 + 0.08 * hash(ip));
                if (rim) { alb = vec3(0.3, 0.1, 0.03); emis = vec3(1.0, 0.45, 0.08) * (0.55 + 0.3 * heat); }
                else if (lf.x < 3.0) { n = vec3(-0.6, 0.0, 0.8); }
                else if (lf.x > sz.x - 4.0) { n = vec3(0.6, 0.0, 0.8); }
                else if (mod(lf.y, 4.0) < 1.0) { alb *= 0.6; }
            }
        } else {
            vec2 dd = max(max(lo - pc, pc - hi), 0.0);
            float d = max(dd.x, dd.y);
            if (d < 3.0) ao = min(ao, 0.45 + 0.18 * d);
        }
    }
    if (inb < 0.0) alb *= ao;

    // ---- luces ----
    vec3 light = ambient * (0.55 + 0.75 * max(dot(n, vec3(-0.42, -0.58, 0.7)), 0.0));
    if (lit > 0.5) {
        for (int i = 0; i < 16; i++) {
            if (float(i) >= nlights) break;
            vec4 L = lpos[i];
            vec4 C = lcol[i];
            vec2 D = L.xy - pc;
            float dist = length(D);
            if (dist >= L.w) continue;
            vec3 ld = normalize(vec3(D, max(L.z - height, 1.0)));
            float diff = max(dot(n, ld), 0.0);
            float att = 1.0 - dist / L.w;
            att *= att;
            float sh = 1.0;
            vec2 Ds = D;
            if (abs(Ds.x) < 0.001) Ds.x = 0.001;
            if (abs(Ds.y) < 0.001) Ds.y = 0.001;
            vec2 inv = 1.0 / Ds;
            for (int j = 0; j < 6; j++) {
                if (float(j) >= nboxes) break;
                if (float(j) == inb) continue;
                vec4 b = boxes[j];
                vec2 t0 = (b.xy - pc) * inv;
                vec2 t1 = (b.xy + b.zw - pc) * inv;
                vec2 tmn = min(t0, t1);
                vec2 tmx = max(t0, t1);
                float tn = max(tmn.x, tmn.y);
                float tf = min(tmx.x, tmx.y);
                if (tn < tf && tf > 0.0 && tn < 1.0) {
                    float hz = mix(height, L.z, max(tn, 0.0));
                    if (hz < BOXH) sh = 0.0;
                }
            }
            light += C.rgb * (C.a * diff * att * sh);
        }
        light += texture2D(LightMap, uv).rgb;
        float lum = max(light.r, max(light.g, light.b));
        float qz = floor(lum * 5.0 + bayer4(floor(gl_FragCoord.xy))) / 5.0;
        light *= qz / max(lum, 0.001);
    } else {
        light = vec3(0.85);
    }
"#
    };
}

/// Suelo + pilares: superficie procedural con normal map, luces dinámicas,
/// sombras proyectadas e iluminación en bandas con dithering Bayer.
pub const FLOOR_FRAG: &str = concat!(
    r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D LightMap;
uniform vec4 area;
uniform float time;
uniform vec4 lpos[16];
uniform vec4 lcol[16];
uniform float nlights;
uniform vec4 boxes[6];
uniform float nboxes;
uniform float lit;
uniform vec3 ambient;
uniform float scroll;
uniform float lift;
uniform vec2 zones;
uniform float zedge;
uniform float bstyle;
uniform float heat;
// interior de las naves: (cuánto se cierran las paredes, fase, brillo, 0) y su color
uniform vec4 cave;
uniform vec3 tint;
// escenarios inventados: forma del patrón y tres colores
uniform vec4 genes;
uniform vec3 wild_a;
uniform vec3 wild_b;
uniform vec3 wild_e;
// supernova: (centro, modo, encogimiento o expansión) y (ángulo de los haces, fuerza, pares, brillo)
uniform vec4 nova;
uniform vec4 nova2;
// agujero negro: los escenarios que cayeron con uno
uniform float past[6];
"#,
    star_glsl!(),
    r#"
const float BOXH = 14.0;

"#,
    noise_glsl!(),
    r#"// ---- 0: Cinturón de Óxido (roca con cráteres) ----
void ter_rust(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 32.0, toc, cid);
    float h = hash(cid);
    alb = mix(vec3(0.33, 0.22, 0.19), vec3(0.25, 0.20, 0.25), hash(floor(q / 8.0)));
    alb *= 0.88 + 0.12 * hash(ip);
    n = vec3(0.0, 0.0, 1.0);
    emis = vec3(0.0);
    float R = 0.16 + 0.22 * h;
    vec2 dir = toc / max(v.x, 0.001);
    if (h > 0.45) {
        if (v.x < R) {
            n = normalize(vec3(dir * (v.x / R) * 1.3, 1.0));
            alb *= 0.8;
        } else if (v.x < R + 0.06) {
            n = normalize(vec3(-dir * 1.1, 1.0));
            alb *= 1.22;
        }
    }
    float ore = hash(floor(q / 4.0) + 3.7);
    if (ore > 0.997) emis = vec3(0.17, 0.7, 0.8) * 0.22;
}

// ---- 1: Nebulosa Coral (membrana orgánica) ----
void ter_coral(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 16.0, toc, cid);
    float h = hash(cid);
    float edge = v.y - v.x;
    alb = mix(vec3(0.34, 0.13, 0.32), vec3(0.22, 0.10, 0.34), h) * (0.92 + 0.08 * hash(ip));
    n = normalize(vec3(-toc * 1.5, 1.0));
    emis = vec3(0.0);
    if (edge < 0.1) {
        alb = vec3(0.11, 0.05, 0.16);
        n = vec3(0.0, 0.0, 1.0);
    } else if (h > 0.9 && v.x < 0.2) {
        emis = vec3(0.45, 0.3, 0.85) * (0.18 + 0.1 * sin(time * 2.0 + h * 25.0));
        alb = vec3(0.4, 0.25, 0.5);
    }
}

// ---- 2: Estación Abandonada (paneles de metal) ----
void ter_station(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 cell = floor(q / 16.0);
    vec2 f = floor(q) - cell * 16.0;
    float h = hash(cell + 7.0);
    alb = mix(vec3(0.15, 0.16, 0.27), vec3(0.22, 0.20, 0.33), h);
    n = vec3(0.0, 0.0, 1.0);
    emis = vec3(0.0);
    if (f.x == 0.0 || f.y == 0.0) {
        alb *= 0.35;
    } else if (f.x == 1.0) {
        n = vec3(-0.6, 0.0, 0.8);
    } else if (f.y == 1.0) {
        n = vec3(0.0, -0.6, 0.8);
    } else if (f.x == 15.0) {
        n = vec3(0.6, 0.0, 0.8);
    } else if (f.y == 15.0) {
        n = vec3(0.0, 0.6, 0.8);
    } else {
        bool rx = f.x == 3.0 || f.x == 4.0 || f.x == 11.0 || f.x == 12.0;
        bool ry = f.y == 3.0 || f.y == 4.0 || f.y == 11.0 || f.y == 12.0;
        if (rx && ry) {
            vec2 o = vec2((f.x == 3.0 || f.x == 11.0) ? -1.0 : 1.0, (f.y == 3.0 || f.y == 11.0) ? -1.0 : 1.0);
            n = normalize(vec3(o * 0.7, 0.75));
            alb = vec3(0.30, 0.31, 0.43);
        } else if (h > 0.74 && f.y >= 6.0 && f.y <= 9.0 && f.x >= 2.0 && f.x <= 13.0) {
            if (mod(f.y, 2.0) == 0.0) { n = vec3(0.0, -0.6, 0.8); alb *= 1.15; } else { alb *= 0.3; }
        } else if (h < 0.035 && f.y >= 6.0 && f.y <= 9.0 && f.x >= 2.0 && f.x <= 13.0) {
            alb = mod(f.x + f.y, 4.0) < 2.0 ? vec3(0.62, 0.50, 0.15) : vec3(0.07, 0.06, 0.09);
        } else if (h > 0.5 && h < 0.535 && f.y == 8.0 && f.x >= 4.0 && f.x <= 11.0) {
            emis = vec3(0.17, 0.9, 0.96) * (0.35 + 0.3 * sin(time * 2.5 + cell.x * 1.7 + cell.y));
            alb = vec3(0.1, 0.3, 0.35);
        }
        alb *= 0.92 + 0.08 * hash(ip);
    }
}

// ---- 3: Mar de Cristal (facetas) ----
void ter_crystal(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 cell = floor(q / 16.0);
    vec2 f = fract(q / 16.0);
    float h = hash(cell);
    float tri = h > 0.5 ? (f.x > f.y ? 1.0 : 0.0) : (f.x + f.y > 1.0 ? 1.0 : 0.0);
    vec2 tid = cell * 2.0 + tri;
    vec2 tilt = hash2(tid + 5.0) - 0.5;
    n = normalize(vec3(tilt * 1.3, 1.0));
    alb = mix(vec3(0.20, 0.28, 0.40), vec3(0.12, 0.17, 0.30), hash(tid));
    emis = vec3(0.0);
    float diag = h > 0.5 ? abs(f.x - f.y) : abs(f.x + f.y - 1.0);
    if (f.x < 0.07 || f.y < 0.07 || diag < 0.06) {
        alb = vec3(0.34, 0.44, 0.58);
        n = vec3(0.0, 0.0, 1.0);
    }
    float glint = fract((q.x + q.y * 0.5) / 288.0 - time * 0.12);
    if (glint < 0.012 && hash(tid + 1.0) > 0.7) emis = vec3(0.5, 0.85, 1.0) * 0.25;
}

// ---- 4: Corona Solar (basalto y lava) ----
void ter_corona(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 32.0, toc, cid);
    float h = hash(cid);
    float edge = v.y - v.x;
    alb = mix(vec3(0.15, 0.11, 0.13), vec3(0.23, 0.15, 0.15), h) * (0.88 + 0.12 * hash(ip));
    n = normalize(vec3(-toc * 0.8, 1.0));
    emis = vec3(0.0);
    float w = 0.03 + 0.04 * hash(floor(q / 16.0));
    if (edge < w) {
        float k = 1.0 - edge / w;
        alb = vec3(0.3, 0.08, 0.02);
        n = vec3(0.0, 0.0, 1.0);
        emis = mix(vec3(0.7, 0.18, 0.03), vec3(1.0, 0.62, 0.2), k) * (0.45 + 0.2 * sin(time * 1.6 + q.x * 0.03 + h * 6.0)) * (1.0 + heat);
    }
}

// ---- 5: Corazón del Pulso (venas que laten) ----
void ter_heart(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 16.0, toc, cid);
    float edge = v.y - v.x;
    alb = mix(vec3(0.10, 0.08, 0.17), vec3(0.15, 0.10, 0.22), hash(cid)) * (0.9 + 0.1 * hash(ip));
    n = normalize(vec3(-toc * 1.1, 1.0));
    emis = vec3(0.0);
    float beat = pow(max(sin(time * 3.2), 0.0), 8.0) + 0.6 * pow(max(sin(time * 3.2 - 0.9), 0.0), 10.0);
    if (edge < 0.07) {
        alb = vec3(0.25, 0.04, 0.15);
        n = vec3(0.0, 0.0, 1.0);
        emis = vec3(0.95, 0.15, 0.55) * (0.18 + 0.45 * beat);
    }
}

// ---- 6: Entrañas (el interior de una nave gigante) ----
void ter_inside(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    // tejido de placas; por las juntas corre energía hacia el núcleo, en oleadas
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 32.0, toc, cid);
    float h = hash(cid + 7.0);
    float edge = v.y - v.x;
    alb = mix(vec3(0.15, 0.11, 0.21), vec3(0.23, 0.15, 0.26), h) * (0.9 + 0.1 * hash(ip));
    alb = mix(alb, tint * 0.30, 0.22);
    n = normalize(vec3(-toc * 1.1, 1.0));
    emis = vec3(0.0);
    float wave = fract(q.x / 544.0 - time * 0.42 + h * 0.10);
    float hot = smoothstep(0.78, 0.98, wave);
    if (edge < 0.07) {
        alb *= 0.35;
        n = vec3(0.0, 0.0, 1.0);
        emis = tint * (0.05 + 0.75 * hot);
    } else if (h > 0.9 && v.x < 0.2) {
        // ojos de buey
        emis = tint * (0.30 + 0.5 * hot);
        alb = tint * 0.4;
    } else if (h > 0.9 && v.x < 0.27) {
        alb = vec3(0.07, 0.05, 0.09);
    }
    // tuberías gruesas a lo largo
    float py = mod(q.y - 22.0, 90.0);
    if (py < 15.0) {
        float fy = (py - 7.0) / 7.5;
        float seg = floor(q.x / 34.0);
        float fx = q.x - seg * 34.0;
        float s = hash(vec2(seg, floor(q.y / 90.0) + 3.0));
        n = normalize(vec3(0.0, fy * 1.1, 1.0 - 0.6 * abs(fy)));
        alb = mix(vec3(0.24, 0.20, 0.30), vec3(0.32, 0.23, 0.30), s) * (0.92 + 0.08 * hash(ip));
        emis = vec3(0.0);
        if (py < 1.0 || py > 14.0) { alb *= 0.22; }
        else if (fx < 4.0) { alb *= 1.45; n = normalize(vec3(fx < 2.0 ? -0.7 : 0.6, fy * 0.8, 0.8)); }
        else if (s > 0.55 && abs(fy) < 0.34) {
            float k = fract(q.x / 34.0 - time * 1.7);
            alb = tint * 0.25;
            emis = tint * (k > 0.55 ? 0.95 : 0.18);
        }
    }
    // costillas
    float rx = mod(q.x, 136.0);
    if (rx < 17.0) {
        float fx = (rx - 8.0) / 8.5;
        n = normalize(vec3(fx * 1.2, 0.0, 1.0 - 0.55 * abs(fx)));
        alb = vec3(0.30, 0.25, 0.36) * (0.92 + 0.08 * hash(ip));
        emis = vec3(0.0);
        float ry = mod(q.y, 18.0);
        if (rx < 1.0 || rx > 16.0) alb *= 0.2;
        else if (ry < 1.0) alb *= 0.4;
        else if (abs(rx - 8.0) < 1.5 && ry > 7.0 && ry < 11.0) emis = tint * (0.25 + 0.75 * hot);
    }
}

// ---- 7: escenario inventado (el patrón y los colores salen de los genes) ----
void ter_wild(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    float cell = genes.x;
    vec2 toc; vec2 cid;
    vec2 v = vor(q / cell, toc, cid);
    float h = hash(cid + 11.0);
    float edge = v.y - v.x;
    float kind = genes.y;
    alb = mix(wild_a, wild_b, h) * (0.9 + 0.1 * hash(ip));
    n = vec3(0.0, 0.0, 1.0);
    emis = vec3(0.0);
    float lineK = 0.0;
    if (kind < 0.5) {
        // losas con bisel
        n = normalize(vec3(-toc * 1.2, 1.0));
        lineK = 1.0 - step(genes.z, edge);
    } else if (kind < 1.5) {
        // anillos concéntricos alrededor de cada centro
        float r = fract(v.x * 3.0 - time * 0.12 * step(0.6, h));
        n = normalize(vec3(toc / max(v.x, 0.01) * (r - 0.5) * 1.4, 1.0));
        alb *= r < 0.5 ? 1.12 : 0.8;
        lineK = step(1.0 - genes.z * 1.6, r) * step(0.45, h);
    } else if (kind < 2.5) {
        // dunas: franjas que ondulan
        float w = q.y + sin(q.x * 0.0434819) * 6.0 + sin(q.x * 0.0135881) * 9.0;
        float f = fract(w / (cell * 0.5));
        n = normalize(vec3(0.0, (f - 0.5) * 1.6, 1.0));
        alb = mix(wild_a, wild_b, floor(f * 4.0) / 3.0) * (0.9 + 0.1 * hash(ip));
        lineK = step(1.0 - genes.z, f);
    } else {
        // circuito: cuadros con pistas
        vec2 c = floor(q / 16.0);
        vec2 f = q - c * 16.0;
        float k = hash(c + 5.0);
        alb = mix(wild_a, wild_b, k) * (0.92 + 0.08 * hash(ip));
        bool hor = k > 0.5;
        float along = hor ? f.x : f.y;
        float across = hor ? f.y : f.x;
        if (abs(across - 8.0) < 1.0) lineK = step(0.35, k);
        if (along < 1.0) alb *= 0.6;
        n = normalize(vec3(hor ? 0.0 : (across - 8.0) * 0.05, hor ? (across - 8.0) * 0.05 : 0.0, 1.0));
    }
    if (lineK > 0.5) {
        // la luz pasa por oleadas: casi siempre las líneas están apagadas
        float beat = fract(q.x / 1156.0 + q.y / 540.0 - time * 0.16 + h * 0.22);
        float on = smoothstep(0.62, 0.95, beat) * (1.0 - smoothstep(0.97, 1.0, beat));
        alb = mix(alb * 0.5, wild_e * 0.35, 0.35);
        n = vec3(0.0, 0.0, 1.0);
        emis = wild_e * genes.w * (0.05 + 0.75 * on);
    }
    // mesetas y pozos grandes: rompen el patrón y dan relieve
    vec2 tb; vec2 cb;
    vec2 w = vor(q / 68.0, tb, cb);
    float hb = hash(cb + 29.0);
    float eb = w.y - w.x;
    if (hb > 0.72) {
        float r = eb * 68.0;
        if (r < 1.2) { alb = wild_b * 0.25; emis = vec3(0.0); n = vec3(0.0, 0.0, 1.0); }
        else if (r < 6.0) {
            alb = mix(wild_a, vec3(0.5), 0.12) * 1.25;
            n = normalize(vec3(-tb * 1.9, 0.7));
            emis = vec3(0.0);
        } else if (hb > 0.90) {
            // pozo con luz adentro
            alb = wild_e * 0.22 * (0.8 + 0.2 * hash(ip));
            float rr = fract(w.x * 5.0 - time * 0.35);
            emis = wild_e * genes.w * (0.10 + 0.5 * smoothstep(0.6, 1.0, rr)) * (1.0 - w.x);
        } else {
            alb *= 1.3;
        }
    } else if (hb < 0.10 && w.x < 0.2) {
        // faros sueltos
        alb = w.x < 0.1 ? wild_e * 0.6 : wild_b * 0.3;
        emis = w.x < 0.1 ? wild_e * (0.6 + 0.4 * sin(time * 2.0 + hb * 90.0)) : vec3(0.0);
    }
}

// ---- 8: supernova ----
// Celdas que hierven: los centros se mueven.
vec2 boil(vec2 x, float t, out vec2 toc, out vec2 cid) {
    vec2 n = floor(x);
    vec2 f = x - n;
    float d1 = 8.0;
    float d2 = 8.0;
    toc = vec2(0.0);
    cid = n;
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 g = vec2(float(i), float(j));
            vec2 r = g + 0.5 + 0.38 * sin(t + 6.2831 * hash2(n + g)) - f;
            float d = dot(r, r);
            if (d < d1) { d2 = d1; d1 = d; toc = r; cid = n + g; }
            else if (d < d2) { d2 = d; }
        }
    }
    return vec2(sqrt(d1), sqrt(d2));
}

// Adentro de la estrella, antes de estallar: capas alrededor de un centro. `nova.w` es cuánto se
// encogió (1 = nada): al colapsar, toda la cebolla pasa por la pantalla.
void ter_star(vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 s = ip + 0.5 - nova.xy;
    float K = nova.w;
    vec2 q = s * K;
    if (K < 1.001) q = floor(s);
    float r = length(s) * K;
    float th = atan(s.y, -s.x);
    float amp = min(1.0, r / 600.0);
    float rr = r + amp * (6.0 * sin(th * 37.0 + time * 1.7) + 4.0 * sin(th * 83.0 - time * 2.6));
    // en qué capa cae y dónde está su piso
    float k = 6.0;
    float lo = 0.0;
    if (rr > 2376.0) { k = -1.0; lo = 2376.0; }
    else if (rr > 1728.0) { k = 0.0; lo = 1728.0; }
    else if (rr > 1224.0) { k = 1.0; lo = 1224.0; }
    else if (rr > 828.0) { k = 2.0; lo = 828.0; }
    else if (rr > 540.0) { k = 3.0; lo = 540.0; }
    else if (rr > 306.0) { k = 4.0; lo = 306.0; }
    else if (rr > 108.0) { k = 5.0; lo = 108.0; }
    float fine = 1.0 - smoothstep(1.7, 4.5, K);
    vec3 a;
    vec3 b;
    vec3 e;
    n = vec3(0.0, 0.0, 1.0);
    emis = vec3(0.0);
    float grain = 0.9 + 0.1 * hash(ip);
    if (k < -0.5) {
        // afuera: el espacio, con el resplandor de la superficie
        shell(0.0, a, b, e);
        alb = vec3(0.03, 0.025, 0.05);
        vec2 c = floor(ip / 3.0);
        float st = hash(c + 71.0);
        if (st > 0.992 && mod(ip.x, 3.0) < 1.0 && mod(ip.y, 3.0) < 1.0) emis = vec3(0.6, 0.66, 0.85) * (st - 0.99) * 90.0;
    } else {
        shell(k, a, b, e);
        alb = mix(a, b, 0.5);
        if (fine > 0.01) {
            vec2 toc; vec2 cid;
            if (k < 0.5) {
                // plasma que hierve: el mismo fuego que se ve desde el espacio
                vec2 m = q / 74.0;
                float s1 = pnoise(m + vec2(3.0, time * 0.11), 289.0);
                float s2 = pnoise(m * 1.6 + vec2(7.0, -time * 0.14), 289.0);
                vec2 d = vec2(s1, s2) * 1.7;
                float f = pnoise(m * 2.0 + d, 289.0) * 0.52 + pnoise(m * 4.3 + d * 1.6 + 3.0, 289.0) * 0.30 + pnoise(m * 9.0 + d * 2.2, 289.0) * 0.18;
                float lev = floor(f * 13.0 + 0.6 * bayer4(ip)) / 13.0;
                alb = mix(a * 0.8, b, smoothstep(0.30, 0.60, lev)) * grain;
                n = normalize(vec3((s1 - 0.5) * 1.5, (s2 - 0.5) * 1.5, 1.0));
                emis = e * (0.02 + 0.05 * smoothstep(0.40, 0.55, lev) + 0.36 * smoothstep(0.56, 0.72, lev));
            } else if (k < 1.5) {
                // la estrella respira: ondas que salen del centro
                vec2 v = boil(q / 27.0, time * 1.1, toc, cid);
                float h = hash(cid + 3.0);
                float g = smoothstep(0.0, 0.4, v.y - v.x);
                alb = mix(a, b, h) * (0.5 + 0.6 * g) * grain;
                n = normalize(vec3(-toc * 1.1, 1.0));
                float wv = sin(r * 0.075 - time * 4.2);
                emis = e * (0.02 + 0.10 * g + 0.22 * g * smoothstep(0.55, 1.0, wv));
            } else if (k < 2.5) {
                // grafito: hexágonos, y algún diamante
                vec2 hx = q / 17.0;
                const vec2 H = vec2(1.0, 1.7320508);
                vec2 ha = mod(hx, H) - H * 0.5;
                vec2 hb = mod(hx - H * 0.5, H) - H * 0.5;
                vec2 gv = dot(ha, ha) < dot(hb, hb) ? ha : hb;
                vec2 id = floor((hx - gv) * 2.0 + 0.5);
                float h = hash(id);
                vec2 ag = abs(gv);
                float hd = max(ag.x, dot(ag, vec2(0.5, 0.8660254)));
                alb = mix(a, b, h) * grain;
                n = normalize(vec3(gv * 1.3, 1.0));
                float run = fract(h * 5.0 + time * 0.22 - r / 700.0);
                if (hd > 0.43) { alb *= 0.45; emis = e * 0.05; n = vec3(0.0, 0.0, 1.0); }
                else if (h > 0.955) {
                    float fc = atan(gv.y, gv.x) * 0.9549;
                    alb = mix(b, e, 0.25 + 0.5 * hash(vec2(floor(fc), 3.0)));
                    emis = e * 0.22 * step(0.82, hash(vec2(floor(fc), floor(time * 2.0 + h * 90.0))));
                } else if (run > 0.86) emis = vec3(1.0, 0.55, 0.25) * 0.28 * (1.0 - hd * 1.6);
            } else if (k < 3.5) {
                // tubos de neón que serpentean
                float f = pnoise(q / 47.0 + vec2(time * 0.10, 0.0), 289.0) * 0.68 + pnoise(q / 23.0 + 9.0, 289.0) * 0.32;
                float c = abs(fract(f * 3.6 + time * 0.05) - 0.5);
                float which = hash(vec2(floor(f * 3.6 + time * 0.05), 5.0));
                vec3 tube = which > 0.6 ? vec3(0.35, 0.72, 1.0) : e;
                float flick = step(0.06, hash(vec2(floor(time * 9.0), which * 70.0)));
                alb = mix(a, b, f) * grain;
                if (c < 0.035) emis = mix(tube, vec3(1.0), 0.45) * 0.62 * flick;
                else if (c < 0.10) emis = tube * 0.34 * flick;
                else emis = tube * 0.10 * smoothstep(0.30, 0.10, c) * flick;
            } else if (k < 4.5) {
                // cortinas de aurora
                float sway = 2.4 * pnoise(vec2(q.y / 71.0, time * 0.35), 289.0);
                float band = pnoise(vec2(q.x / 34.0 + sway, 3.0), 289.0);
                float ray = pnoise(vec2(q.x / 6.0 + sway * 5.0, q.y / 120.0 + time * 0.4), 289.0);
                alb = mix(a, b, band) * grain;
                emis = e * (0.03 + 0.50 * band * band * band * (0.25 + 0.9 * ray));
            } else if (k < 5.5) {
                // oblea: pistas por las que todo corre hacia el centro
                vec2 c = floor(q / 16.0);
                vec2 f = q - c * 16.0;
                float h = hash(c + 5.0);
                alb = mix(a, b, h) * grain;
                bool hor = h > 0.32;
                float across = hor ? f.y : f.x;
                if (f.x < 1.0 || f.y < 1.0) alb *= 0.55;
                if (abs(across - 8.0) < 1.0) {
                    float on = fract((hor ? q.x : q.y) / 96.0 - time * 1.3 + h);
                    alb = e * 0.3;
                    emis = e * (0.10 + 0.75 * smoothstep(0.72, 0.98, on));
                } else if (h > 0.8 && max(abs(f.x - 8.0), abs(f.y - 8.0)) < 4.0) {
                    alb = b * 1.5;
                    emis = e * 0.16 * step(0.5, fract(time * 3.0 + h * 20.0));
                }
            } else {
                // hierro: láminas que se cruzan, como en un meteorito. No brilla.
                alb = a;
                float l1 = floor(q.y / 5.0);
                float l2 = floor(dot(q, vec2(0.866, 0.5)) / 6.0);
                float l3 = floor(dot(q, vec2(0.866, -0.5)) / 4.0);
                if (hash(vec2(l1, 1.0)) > 0.58) { alb = mix(a, b, 0.75); n = vec3(0.0, -0.35, 0.93); }
                if (hash(vec2(l2, 2.0)) > 0.66) { alb = mix(a, b, 0.45); n = vec3(-0.4, -0.2, 0.89); }
                if (hash(vec2(l3, 3.0)) > 0.72) { alb = b; n = vec3(0.35, 0.25, 0.90); }
                alb *= grain;
                float ash = hash(floor(q / 3.0) + 40.0);
                if (ash > 0.994) emis = e * 0.5 * (0.5 + 0.5 * sin(time * 2.0 + ash * 900.0));
            }
        }
        vec3 flat_ = mix(a, b, 0.6) * 1.1;
        alb = mix(flat_, alb, fine);
        emis = mix(e * 0.16, emis, fine);
    }
    // el frente: donde una capa prende a la siguiente
    float up = (rr - lo) / K;
    if (k < 5.5) {
        vec3 a2; vec3 b2; vec3 e2;
        shell(k + 1.0, a2, b2, e2);
        if (k > 4.5) e2 = vec3(1.0, 0.72, 0.45);
        float h = 38.0;
        if (up < h) {
            float x = up / h;
            float t = pnoise(vec2(th * lo / 10.0, up / 12.0 - time * 3.0), 100000.0) * 0.65 + pnoise(vec2(th * lo / 4.5, up / 6.0 - time * 5.0), 100000.0) * 0.35;
            float f = smoothstep(x * 0.85, x * 0.85 + 0.30, t) * (1.0 - x);
            emis += e2 * mix(0.35 * (1.0 - x) * (1.0 - x), 0.85 * f, fine);
        }
        if (up < 2.0) emis = mix(e2, vec3(1.0), 0.6);
    }
    alb *= 0.25 + 0.75 * nova2.w;
    emis *= nova2.w;
}

// Adentro de la explosión: todo sale del centro.
void ter_blast(vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 s = ip + 0.5 - nova.xy;
    float r = length(s) + 0.5;
    float th = atan(s.y, s.x) / 6.2831853;
    float w = log(r) - nova.w;
    n = vec3(0.0, 0.0, 1.0);
    vec2 sc = floor(ip / 3.0);
    float st = hash(sc + 71.0);
    vec3 star = (st > 0.990 && mod(ip.x, 3.0) < 1.0 && mod(ip.y, 3.0) < 1.0) ? vec3(0.62, 0.70, 0.95) * (0.35 + 0.65 * hash(sc)) : vec3(0.0);
    if (w > 0.0) {
        float d = r * (1.0 - exp(-w));
        alb = vec3(0.05, 0.04, 0.07);
        emis = star * 0.7;
        if (d < 3.0) emis = vec3(1.0);
        else if (d < 44.0) {
            float x = 1.0 - d / 44.0;
            emis += vec3(1.0, 0.55, 0.22) * x * x * 0.9;
        }
        return;
    }
    float ridge;
    vec3 col = gas(th, w, -w / 1.75, r, tint, ridge, n);
    alb = col * 0.42 + 0.025;
    emis = col * 0.40 * nova2.w;
    // de cerca al frente todo es luz
    emis += vec3(1.0, 0.72, 0.42) * smoothstep(-0.5, 0.0, w) * 0.8;
    // el faro alumbra el gas por donde pasa
    if (nova2.y > 0.01) {
        float a = (atan(s.y, s.x) - nova2.x) * nova2.z;
        float cone = 1.0 - smoothstep(0.0, 0.34, abs(sin(a)));
        emis += (col * 1.25 + tint * 0.10) * cone * cone * nova2.y;
    }
    emis += mix(tint, vec3(1.0), 0.3) * exp(-r / 15.0) * nova2.w;
    if (ridge < 0.1) emis += star * 0.55 * (1.0 - nova2.y);
    float l = max(emis.r, max(emis.g, emis.b));
    float ql = floor(l * 8.0 + bayer4(ip)) / 8.0;
    emis *= mix(1.0, ql / max(l, 0.02), 0.85);
}

void land(float z, vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    if (z < 0.5) ter_rust(q, ip, alb, n, emis);
    else if (z < 1.5) ter_coral(q, ip, alb, n, emis);
    else if (z < 2.5) ter_station(q, ip, alb, n, emis);
    else if (z < 3.5) ter_crystal(q, ip, alb, n, emis);
    else if (z < 4.5) ter_corona(q, ip, alb, n, emis);
    else if (z < 5.5) ter_heart(q, ip, alb, n, emis);
    else if (z < 6.5) ter_inside(q, ip, alb, n, emis);
    else ter_wild(q, ip, alb, n, emis);
}

// ---- 9: agujero negro ----
// Afuera: el disco visto desde arriba. `nova2.x` es el radio de la sombra en píxeles.
void ter_disk(vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 s = ip + 0.5 - nova.xy;
    float r = length(s);
    float rs = nova2.x / 2.6;
    float b = r / rs;
    n = vec3(0.0, 0.0, 1.0);
    alb = vec3(0.0);
    emis = vec3(0.0);
    if (b < 2.6) return;
    vec2 sc = floor(ip / 3.0);
    float st = hash(sc + 71.0);
    float dens;
    // la luz que pasa cerca se dobla: lo que se ve en `b` está un poco más adentro
    float rd = b - 0.9;
    vec3 col = disk(rd, atan(-s.y, s.x), nova.w, dens);
    float glow = nova2.w;
    alb = col * 0.50 + vec3(0.030, 0.022, 0.035);
    emis = col * 0.40 * glow;
    n = normalize(vec3((dens - 0.5) * 0.9, 0.25 * (dens - 0.5), 1.0));
    if (st > 0.990 && dens < 0.25 && rd > 12.0 && mod(ip.x, 3.0) < 1.0 && mod(ip.y, 3.0) < 1.0) emis += vec3(0.6, 0.66, 0.9) * 0.6;
    // esfera de fotones: luz que dio la vuelta antes de llegar
    float px = r - nova2.x;
    if (px < 1.6) emis = vec3(1.0, 0.93, 0.78);
    else emis += vec3(1.0, 0.62, 0.28) * 0.55 * exp(-px / 3.5);
    // corrido al rojo cuando te acercas al borde
    float red = nova2.y;
    vec3 far = vec3(dot(emis, vec3(0.5, 0.4, 0.3)), 0.0, 0.0) * vec3(1.0, 0.1, 0.05);
    emis = mix(emis, far * 0.9 + emis * vec3(0.5, 0.12, 0.08), red);
    float l = max(emis.r, max(emis.g, emis.b));
    float ql = floor(l * 9.0 + bayer4(ip)) / 9.0;
    emis *= mix(1.0, ql / max(l, 0.02), 0.8);
}

// Adentro: un embudo forrado con todos los escenarios, que cae hacia un punto.
void ter_maw(vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 s = ip + 0.5 - nova.xy;
    float r = length(s) + 0.5;
    float lr = log(r);
    float f = fract(atan(s.y, s.x) / 6.2831853 + 0.055 * lr + time * 0.006) * 6.0;
    float sec = floor(f);
    float v = f - sec;
    float z = 0.0;
    for (int i = 0; i < 6; i++) {
        if (abs(float(i) - sec) < 0.5) z = past[i];
    }
    // proporción exacta: lo de adentro es igual a lo de afuera, solo más chico
    vec2 q = floor(vec2(lr * 122.0 + nova.w, v * 128.0 + sec * 160.0));
    land(z, q, ip, alb, n, emis);
    emis *= 1.25;
    // costuras entre un lugar y otro
    float e = min(v, 1.0 - v) * r * 1.0472;
    if (e < 1.2) emis = mix(vec3(0.75, 0.85, 1.0), vec3(1.0, 0.35, 0.45), nova2.z) * 0.75;
    else if (e < 7.0) emis += mix(vec3(0.35, 0.45, 0.9), vec3(0.9, 0.2, 0.4), nova2.z) * 0.30 * (1.0 - e / 7.0);
    // anillos de luz que caen
    float ring = fract((lr * 122.0 + nova.w) / 170.0);
    emis += vec3(0.5, 0.6, 1.0) * 0.16 * smoothstep(0.94, 1.0, ring);
    float k = smoothstep(6.0, 105.0, r);
    alb *= k;
    emis *= (0.15 + 0.85 * k) * nova2.w;
    alb *= 0.2 + 0.8 * nova2.w;
}

void terrain(float z, vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    if (z < 7.5) land(z, q, ip, alb, n, emis);
    else if (z < 8.5) {
        if (nova.z < 0.5) ter_star(ip, alb, n, emis);
        else ter_blast(ip, alb, n, emis);
    } else if (nova.z < 0.5) ter_disk(ip, alb, n, emis);
    else ter_maw(ip, alb, n, emis);
}

// Cuánto entra la pared en esta columna. Las frecuencias caben enteras en la vuelta del
// desplazamiento (9248 px): no hay saltos. `cave_wall` en dentro.rs hace la misma cuenta.
float wall(float x, float ph) {
    float k = 6.2831853 / 9248.0;
    return 0.5 + 0.26 * sin(x * k * 31.0 + ph) + 0.15 * sin(x * k * 69.0 + ph * 1.7) + 0.09 * sin(x * k * 161.0 + ph * 2.3);
}

void main() {
    vec2 p = area.xy + uv * area.zw;
    vec2 ip = floor(p);
    vec2 pc = ip + 0.5;
    vec2 q = ip + vec2(scroll, -lift);

    vec3 alb;
    vec3 n;
    vec3 emis;
    float zone = pc.x >= zedge ? zones.y : zones.x;
    terrain(zone, q, ip, alb, n, emis);
    float shut = 1.0;
    if (cave.x > 0.5) {
        // paredes de carne y metal arriba y abajo
        float top = floor(wall(q.x, cave.y) * cave.x);
        float bot = floor(wall(q.x + 2311.0, cave.y + 2.0) * cave.x);
        float H = area.w - 16.0;
        float dt = top - pc.y;
        float db = pc.y - (H - bot);
        float d = max(dt, db);
        if (d > 0.0) {
            float s = dt > db ? 1.0 : -1.0;
            vec2 cell = floor(vec2(q.x, pc.y) / 8.0);
            alb = mix(vec3(0.21, 0.15, 0.26), vec3(0.30, 0.20, 0.32), hash(cell)) * (0.88 + 0.12 * hash(ip));
            alb = mix(alb, tint * 0.4, 0.2);
            n = normalize(vec3(0.0, s * (d < 9.0 ? 1.0 - d * 0.09 : 0.15), 0.8));
            emis = vec3(0.0);
            // capas, como un corte de carne y metal
            float lay = mod(d, 11.0);
            if (d < 1.5) { emis = tint * (0.7 + cave.z); }
            else if (d < 3.0) { alb *= 0.3; }
            else if (lay < 1.0) { alb *= 0.45; }
            else if (mod(q.x + floor(d / 11.0) * 17.0, 34.0) < 2.0) { alb *= 0.5; }
            else if (hash(cell + 9.0) > 0.965) { emis = tint * 0.55 * step(0.5, fract(time * 0.8 + hash(cell))); }
        } else if (d > -9.0) {
            shut = 0.45 + 0.55 * (-d / 9.0);
        }
    }
    alb *= shut;
    // borde de la transición entre escenarios: una franja de luz
    if (abs(pc.x - zedge) < 1.0) emis += vec3(0.6, 0.9, 1.0) * 0.5;
"#,
    lit_glsl!(),
    r#"    gl_FragColor = vec4(alb * light * 1.5 + emis, 1.0);
}"#
);

/// Textura × color (partículas, luces, sprites, interfaz).
pub const TEX_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = texture2D(Texture, uv) * color;
}"#;

/// Silueta de un solo color (sombras proyectadas y destello al recibir un disparo).
pub const SIL_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(color.rgb, texture2D(Texture, uv).a * color.a);
}"#;

/// Texto con bordes binarios: nada de antialiasing en una fuente pixel.
pub const TEXT_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() {
    float a = step(0.5, texture2D(Texture, uv).a) * color.a;
    gl_FragColor = vec4(color.rgb, a);
}"#;

/// Reduce la imagen a la paleta de 32 colores con dithering Bayer 4x4.
pub const QUANT_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec3 pal[32];
uniform vec2 res;
uniform float on;
// tinta: el cuadro en negativo, con el rojo intacto
uniform float ink;
float bayer2(vec2 a) { a = floor(a); return fract(a.x * 0.5 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }
void main() {
    vec3 c = texture2D(Texture, uv).rgb;
    if (on > 0.5) {
        c = clamp(c + (bayer4(floor(uv * res)) - 0.5) * 0.06, 0.0, 1.0);
        float best = 100.0;
        vec3 pick = c;
        for (int i = 0; i < 32; i++) {
            vec3 e = pal[i] - c;
            float d = dot(e * e, vec3(0.3, 0.55, 0.15));
            if (d < best) { best = d; pick = pal[i]; }
        }
        c = pick;
    }
    if (ink > 0.01) {
        float l = max(dot(c, vec3(0.34, 0.50, 0.16)), max(c.r, max(c.g, c.b)) * 0.72);
        l = clamp(l * 1.25, 0.0, 1.0);
        l = floor(l * 7.0 + bayer4(floor(uv * res))) / 7.0;
        vec3 k = mix(vec3(0.93, 0.89, 0.80), vec3(0.09, 0.08, 0.12), smoothstep(0.0, 0.92, l));
        float red = smoothstep(0.07, 0.20, c.r - max(c.g, c.b * 0.62));
        k = mix(k, mix(vec3(0.88, 0.62, 0.54), vec3(0.78, 0.05, 0.10), smoothstep(0.08, 0.42, l)), red);
        c = mix(c, k, ink);
    }
    gl_FragColor = vec4(c, 1.0);
}"#;

pub const BRIGHT_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 texel;
uniform float threshold;
void main() {
    vec3 c = texture2D(Texture, uv + texel * vec2(-0.5, -0.5)).rgb
           + texture2D(Texture, uv + texel * vec2( 0.5, -0.5)).rgb
           + texture2D(Texture, uv + texel * vec2(-0.5,  0.5)).rgb
           + texture2D(Texture, uv + texel * vec2( 0.5,  0.5)).rgb;
    c *= 0.25;
    float l = max(c.r, max(c.g, c.b));
    c *= smoothstep(threshold, threshold + 0.35, l);
    gl_FragColor = vec4(c, 1.0);
}"#;

pub const BLUR_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 dir;
void main() {
    vec3 c = texture2D(Texture, uv).rgb * 0.2270270270;
    c += texture2D(Texture, uv + dir * 1.3846153846).rgb * 0.3162162162;
    c += texture2D(Texture, uv - dir * 1.3846153846).rgb * 0.3162162162;
    c += texture2D(Texture, uv + dir * 3.2307692308).rgb * 0.0702702703;
    c += texture2D(Texture, uv - dir * 3.2307692308).rgb * 0.0702702703;
    gl_FragColor = vec4(c, 1.0);
}"#;

/// Los efectos de pantalla completa (`efectos.rs`): ondas de choque, lentes, grietas, estelas.
///
/// Corre a la resolución del juego, no a la de la pantalla (en un teléfono son dieciséis veces menos
/// píxeles), y solo en los cuadros donde de verdad pasa algo. `px` es cuántos píxeles de la escena
/// mide un píxel virtual.
pub const COMP_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform sampler2D Bloom;
uniform sampler2D Echo;
uniform vec2 vres;
uniform float margin;
uniform float px;
uniform vec2 shake;
uniform vec4 waves[8];
uniform vec4 wells[4];
uniform float bloom;
uniform float warp;
uniform float shade;
uniform float time;
// glitch, prisma, caleidoscopio, remolino
uniform vec4 fx;
// onda en negativo: centro, radio, ancho
uniform vec4 neg;
// estela, acercamiento, giro de color, giro
uniform vec4 feed;
// centro de los efectos, grietas y su semilla
uniform vec4 focus;
uniform float hue;
uniform float rush;
// el rompecabezas del Núcleo definitivo: columnas, filas, cuánto se separan
uniform vec4 grid;
// por pieza: dónde se ve y de dónde sale (píxeles); giro, tamaño, calor y borrado; y sus orillas
uniform vec4 tile[8];
uniform vec4 tspin[8];
uniform vec4 tside[8];
// la boca de la Excavadora definitiva: centro, radio, cuántas veces cabe la pantalla en ella
uniform vec4 maw;
uniform float dive;

vec3 wheel(float h) {
    vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    return c * c * (3.0 - 2.0 * c);
}
float hash(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
vec2 hash2(vec2 p) { return vec2(hash(p), hash(p + 37.7)); }

vec3 spin(vec3 c, float a) {
    // gira el color alrededor del gris
    float s = sin(a * 6.2832);
    float k = cos(a * 6.2832);
    vec3 g = vec3(0.57735);
    return c * k + cross(g, c) * s + g * dot(g, c) * (1.0 - k);
}

void main() {
    vec2 vp = uv * vres;
    vec2 q = vp + shake;
    vec2 lo = vec2(0.0);
    vec2 half_ = vec2(1.0);
    vec4 ti = vec4(0.0);
    vec4 sd = vec4(0.0);
    bool mine = true;
    if (grid.x > 0.5) {
        // cada pieza muestra otro lugar del mundo
        half_ = vres / grid.xy * 0.5;
        vec2 src = vec2(-1.0);
        bool got = false;
        for (int i = 0; i < 8; i++) {
            if (float(i) >= grid.x * grid.y) break;
            vec2 d = q - tile[i].xy;
            float s = sin(-tspin[i].x);
            float c = cos(-tspin[i].x);
            d = vec2(d.x * c - d.y * s, d.x * s + d.y * c) / tspin[i].y;
            if (abs(d.x) < half_.x && abs(d.y) < half_.y) {
                lo = d;
                ti = tspin[i];
                sd = tside[i];
                src = tile[i].zw + d;
                mine = abs(float(i) - grid.w) < 0.5;
                got = true;
            }
        }
        if (!got) {
            // detrás de la pantalla no hay nada: ceros y unos
            vec2 g = floor(vp / (5.0 * px));
            float on = step(0.86, hash(g + floor(time * 5.0 + hash(g.xx) * 9.0)));
            gl_FragColor = vec4(vec3(0.01, 0.02, 0.05) + vec3(0.05, 0.30, 0.42) * on * 0.6, 1.0);
            return;
        }
        q = src;
    }
    bool inner = false;
    if (maw.z > 0.5) {
        // adentro de la boca cabe la pantalla entera, y adentro de esa, otra vez
        vec2 d = (q - maw.xy) * pow(maw.w, -dive);
        if (length(d) < maw.z) {
            inner = true;
            d *= maw.w;
        }
        q = maw.xy + d;
    }
    vec3 add = vec3(0.0);
    float dim = 1.0;
    if (focus.z > 0.01) {
        // vidrio roto: cada trozo muestra un lugar un poco distinto
        vec2 g = uv * vec2(vres.x / vres.y, 1.0) * 4.2 + focus.w;
        vec2 n = floor(g);
        vec2 f = g - n;
        float d1 = 8.0;
        float d2 = 8.0;
        vec2 cid = n;
        for (int j = -1; j <= 1; j++) {
            for (int i = -1; i <= 1; i++) {
                vec2 o = vec2(float(i), float(j));
                vec2 r = o + hash2(n + o) * 0.95 - f;
                float d = dot(r, r);
                if (d < d1) { d2 = d1; d1 = d; cid = n + o; }
                else if (d < d2) { d2 = d; }
            }
        }
        float edge = sqrt(d2) - sqrt(d1);
        vec2 h = hash2(cid + 5.0) - 0.5;
        q += h * focus.z * 34.0 * px;
        dim -= focus.z * 0.35 * hash(cid);
        if (edge < 0.012 + 0.03 * focus.z) add += vec3(0.7, 0.9, 1.0) * focus.z * 0.8;
        else if (edge < 0.05) dim -= 0.25 * focus.z;
    }
    if (fx.x > 0.01) {
        float tick = floor(time * 22.0);
        float row = floor(vp.y / (7.0 * px));
        float big = floor(vp.y / (31.0 * px));
        if (hash(vec2(row, tick)) < fx.x * 0.4) q.x += (hash(vec2(tick, row)) - 0.5) * 64.0 * px * fx.x;
        if (hash(vec2(big, tick + 9.0)) < fx.x * 0.3) q.x += (hash(vec2(tick, big)) - 0.5) * 120.0 * px * fx.x;
    }
    if (fx.z > 0.01) {
        vec2 d = q - focus.xy;
        float r = length(d);
        float sect = 1.0472;
        float a = abs(mod(atan(d.y, d.x) + time * 0.25, sect) - sect * 0.5);
        q = mix(q, focus.xy + vec2(cos(a), sin(a)) * r, smoothstep(0.0, 1.0, fx.z));
    }
    if (abs(fx.w) > 0.01) {
        vec2 d = q - focus.xy;
        float a = fx.w * exp(-length(d) / (95.0 * px));
        float s = sin(a);
        float c = cos(a);
        q = focus.xy + vec2(d.x * c - d.y * s, d.x * s + d.y * c);
    }
    for (int i = 0; i < 8; i++) {
        vec4 w = waves[i];
        if (w.w > 0.001) {
            vec2 d = q - w.xy;
            float dist = length(d) + 0.001;
            float k = (dist - w.z) / (12.0 * px);
            q -= d / dist * exp(-k * k) * w.w * 6.0 * px;
        }
    }
    float hole = 0.0;
    for (int i = 0; i < 4; i++) {
        vec4 g = wells[i];
        if (g.z > 0.001) {
            vec2 d = q - g.xy;
            float dist = length(d) + 0.001;
            float e = 15.0 * g.z;
            q -= d / dist * (e * e / dist) * exp(-dist / (55.0 * px));
            hole = max(hole, 1.0 - step(6.5 * g.z, dist));
        }
    }
    vec2 tsz = vres + 2.0 * margin;
    vec2 far = q / vres;
    q = clamp(q, vec2(1.0 - margin), vres + margin - 1.0);
    vec2 cellp = floor(q) + 0.5 + margin;
    vec2 away = (uv - 0.5) * 2.0;
    vec2 ab = away * fx.y * px;
    vec3 col;
    col.r = texture2D(Texture, (cellp + ab) / tsz).r;
    col.g = texture2D(Texture, cellp / tsz).g;
    col.b = texture2D(Texture, (cellp - ab) / tsz).b;
    if (inner) {
        // lo que se sale del cuadro son rayas que siguen hacia afuera
        vec2 c = maw.xy / vres;
        vec2 f = (far - c) / (0.5 - 3.0 * px / vres);
        float m = max(1.0, max(abs(f.x), abs(f.y)));
        col = texture2D(Echo, clamp(c + (far - c) / m, 0.002, 0.998)).rgb * (1.0 - 0.55 * (1.0 - 1.0 / (m * m)));
    }
    if (rush > 0.01) {
        // estirón: promedia hacia el centro
        vec2 d = (q - focus.xy) * rush * 0.09;
        vec3 acc = col;
        for (int i = 1; i < 6; i++) {
            acc += texture2D(Texture, (floor(q - d * float(i)) + 0.5 + margin) / tsz).rgb;
        }
        col = mix(col, max(col, acc / 6.0 * 1.25), min(1.0, rush * 1.6));
    }
    col *= (1.0 - hole) * dim;
    if (!inner) col += texture2D(Bloom, (q + margin) / tsz).rgb * bloom;
    if (feed.x > 0.01) {
        // el cuadro anterior, un poco más grande, girado y con otro color
        vec2 u = (uv - focus.xy / vres) * (1.0 - feed.y);
        float s = sin(feed.w);
        float c = cos(feed.w);
        u = vec2(u.x * c - u.y * s, u.x * s + u.y * c) + focus.xy / vres;
        vec3 old = texture2D(Echo, clamp(u, 0.001, 0.999)).rgb;
        old = max(spin(old, feed.z), 0.0);
        col = max(col, old * feed.x - 0.012);
    }
    if (neg.w > 0.5) {
        float d = length(vp - neg.xy) - neg.z;
        if (d < 0.0 && d > -neg.w) {
            float k = 1.0 + d / neg.w;
            col = mix(col, (vec3(1.0) - col.gbr) * vec3(0.85, 0.7, 1.0), k);
        }
        if (abs(d) < 1.5 * px) col = vec3(1.0);
    }
    if (abs(hue) > 0.002) col = max(spin(col, hue), 0.0);
    col += add;
    if (grid.x > 0.5) {
        vec2 e = half_ - abs(lo);
        float m = min(e.x, e.y);
        float k = e.x < e.y ? (lo.x < 0.0 ? sd.x : sd.y) : (lo.y < 0.0 ? sd.z : sd.w);
        // tu pieza se ve encendida; las demás, un poco menos
        col *= mine ? 1.06 : 0.70;
        // lo que se va a borrar: rayas que corren y una cuenta que sube desde abajo
        if (ti.z > 0.0) {
            float h = step(fract((lo.x + lo.y) / (11.0 * px) - time * 1.5), 0.24);
            col = mix(col, vec3(1.0, 0.10, 0.18), (0.10 + 0.30 * ti.z) * h);
            float y = lo.y / half_.y * 0.5 + 0.5;
            if (y > 1.0 - ti.z) col = mix(col, vec3(1.0, 0.08, 0.16), 0.16 + 0.14 * ti.z);
            if (abs(y - 1.0 + ti.z) * half_.y * 2.0 < 1.1 * px) col = vec3(1.0, 0.72, 0.60);
        }
        if (ti.w > 0.0) {
            vec2 bl = floor(lo / (4.0 * px));
            float n = hash(bl + floor(time * 24.0));
            vec3 z = n > 0.62 ? vec3(0.90, 0.97, 1.0) : n > 0.34 ? vec3(0.06, 0.20, 0.72) : vec3(0.0);
            col = mix(col, z, smoothstep(0.0, 0.45, ti.w));
        }
        // por la orilla celeste se sale; por la roja, no
        float w = 2.0 * px;
        if (k > 7.5 && k < 8.5 && m < 15.0 * px) {
            float along = e.x < e.y ? lo.y : lo.x;
            float ch = m + abs(mod(along, 16.0 * px) - 8.0 * px);
            if (fract(ch / (8.0 * px) + time * 2.2) < 0.34) col = mix(col, vec3(0.35, 1.0, 0.96), 0.72);
        }
        if (m < w * 2.0) {
            vec3 c = k > 8.5 ? vec3(0.14, 0.16, 0.26)
                : k > 7.5 ? mix(vec3(0.30, 1.0, 0.96), vec3(1.0), 0.5 + 0.5 * sin(time * 9.0))
                : k > 6.5 ? vec3(1.0, 0.16, 0.24) : wheel(k);
            col = m < w ? c : mix(col, c * 0.5, 0.55);
        }
    }
    float g = dot(col, vec3(0.3, 0.5, 0.2));
    col = mix(col, g * vec3(0.55, 0.9, 1.35), warp * 0.6);
    vec2 c = uv - 0.5;
    col *= 1.0 - dot(c, c) * 0.55 * shade;
    gl_FragColor = vec4(col, 1.0);
}"#;

/// Lo último: agranda el cuadro con píxeles nítidos y le pone el resplandor, la interfaz, las líneas
/// de la pantalla y la viñeta. Es lo único que corre una vez por cada píxel real (tres millones en un
/// teléfono), así que hace lo mínimo.
pub const SHOW_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform sampler2D Bloom;
uniform sampler2D UI;
// lo que se ve de la textura (xy), su margen (z), y lo que mide completa
uniform vec3 view;
uniform vec2 full;
uniform vec2 shift;
// de la pantalla al resplandor: desde dónde (xy) y cuánto (zw)
uniform vec4 halo;
uniform vec2 cells;
uniform float scale;
uniform float flash;
uniform float bloom;
uniform float warp;
uniform float ink;
void main() {
    vec3 col = texture2D(Texture, (floor(uv * view.xy + shift) + 0.5 + view.z) / full).rgb;
    col += texture2D(Bloom, halo.xy + uv * halo.zw).rgb * bloom;
    vec2 vp = uv * cells;
    vec4 ui = texture2D(UI, (floor(vp) + 0.5) / cells);
    if (ink > 0.5) {
        // sobre papel, la interfaz también va en tinta
        vec3 t = ui.rgb / max(ui.a, 0.02);
        float l = max(t.r, max(t.g, t.b));
        vec3 k = mix(vec3(0.93, 0.89, 0.80), vec3(0.10, 0.09, 0.14), smoothstep(0.12, 0.60, l));
        k = mix(k, vec3(0.74, 0.08, 0.12), smoothstep(0.25, 0.45, t.r - max(t.g * 1.25, t.b)));
        ui.rgb = k * ui.a;
    }
    col = col * (1.0 - ui.a) + ui.rgb;
    if (scale >= 3.0 && fract(vp.y) > 1.0 - 1.0 / scale) col *= 0.88;
    if (warp > 0.001) col = mix(col, dot(col, vec3(0.3, 0.5, 0.2)) * vec3(0.55, 0.9, 1.35), warp * 0.6);
    vec2 c = uv - 0.5;
    gl_FragColor = vec4(col * (1.0 - dot(c, c) * 0.55) + flash * vec3(0.55, 0.5, 0.6), 1.0);
}"#;

/// Los escenarios vistos desde el espacio. La cámara puede acercarse mil veces sin que se note
/// el truco: el detalle es ruido por octavas y siempre se usan las que tocan a esa distancia.
pub const VISTA_FRAG: &str = concat!(
    r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 res;
uniform float time;
uniform float look;
// punto fijo en la pantalla (xy) y en el cuerpo (zw)
uniform vec4 pin;
uniform float mag;
uniform vec3 ca;
uniform vec3 cb;
uniform vec3 ce;
// nebulosa: cuánto se expandió
uniform float neb;
// agujero negro: radio del horizonte en píxeles, inclinación, masa y brillo
uniform vec4 hole;
"#,
    star_glsl!(),
    r#"
float hash(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
// ruido con las octavas que tocan a esta distancia
float deep(vec2 w, float lod) {
    float b = floor(lod);
    float f = lod - b;
    float s = 0.0;
    float t = 0.0;
    for (int i = 0; i < 5; i++) {
        float k = float(i);
        float a = i == 0 ? 1.0 - f : (i == 4 ? f * 0.5 : 1.0 - 0.13 * k);
        float o = b + k;
        s += noise(w * exp2(o) * 2.2 + o * 7.3) * a;
        t += a;
    }
    return s / t;
}
float bayer2(vec2 a) { a = floor(a); return fract(a.x * 0.5 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }
// placas dentro de placas: la misma cuadrícula a la escala que toque
float grid(vec2 w, float lod, float look) {
    float b = floor(lod);
    float f = lod - b;
    float s = 1.0;
    for (int i = 0; i < 4; i++) {
        float k = float(i);
        float a = i == 0 ? 1.0 - f : (i == 3 ? f : 1.0);
        vec2 g = w * exp2(b + k) * 1.7;
        if (look > 2.5) g = vec2(g.x + g.y * 0.6, g.y - g.x * 0.6);
        vec2 c = floor(g);
        vec2 e = min(g - c, 1.0 - g + c);
        float h = hash(c + k * 17.0);
        s *= mix(1.0, 0.72 + 0.5 * h, a * 0.6);
        if (min(e.x, e.y) < 0.022) s *= mix(1.0, look > 2.5 ? 1.5 : 0.45, a);
    }
    return s;
}

// Un agujero negro con la luz doblada de verdad: cada píxel es un rayo que se sigue paso a paso
// por el espacio curvo (Schwarzschild). La cúpula, el anillo de fotones, la sombra y el lado más
// brillante no están dibujados: salen solos.
vec3 black_hole(vec2 p) {
    vec2 q = (p - pin.xy) / hole.x;
    float ci = cos(hole.y);
    float si = sin(hole.y);
    float roll = 0.09 * si;
    q = vec2(q.x * cos(roll) - q.y * sin(roll), q.x * sin(roll) + q.y * cos(roll));
    vec3 fwd = vec3(0.0, -ci, si);
    vec3 up = vec3(0.0, si, ci);
    vec3 pos = vec3(q.x, 0.0, 0.0) - up * q.y - fwd * 36.0;
    vec3 v = fwd;
    vec3 h = cross(pos, v);
    float h2 = dot(h, h);
    vec3 col = vec3(0.0);
    float see = 1.0;
    bool fell = false;
    for (int i = 0; i < 110; i++) {
        float r = length(pos);
        float dt = clamp((r - 0.9) * 0.16, 0.035, 2.2);
        v += -1.5 * hole.z * h2 * pos / (r * r * r * r * r) * dt;
        vec3 nx = pos + v * dt;
        if (pos.y * nx.y < 0.0) {
            vec3 c = mix(pos, nx, pos.y / (pos.y - nx.y));
            float rc = length(c.xz);
            if (rc > 2.85 && rc < 44.0) {
                float dens;
                vec3 g = disk(rc, atan(c.z, c.x), time, dens);
                // el lado que viene hacia ti brilla más
                float beta = min(0.60, sqrt(0.5 / max(rc - 1.0, 0.6)));
                float mu = dot(vec3(-c.z, 0.0, c.x) / rc, -normalize(v));
                float dop = sqrt(1.0 - beta * beta) / (1.0 - beta * mu);
                float a = clamp(0.25 + 0.75 * dens, 0.0, 0.94) * smoothstep(44.0, 10.0, rc) * smoothstep(2.85, 3.3, rc);
                col += see * g * mix(1.0, dop * dop * dop, hole.z) * 1.35;
                see *= 1.0 - a;
            }
        }
        pos = nx;
        if (hole.z > 0.3 && length(pos) < 1.04) {
            fell = true;
            break;
        }
        if (r > 37.0 && dot(pos, v) > 0.0) break;
    }
    if (!fell) {
        // estrellas, también dobladas
        vec3 d = normalize(v);
        vec2 sky = vec2(atan(d.x, d.z), d.y * 1.6) * 62.0;
        vec2 sc = floor(sky);
        float sh = hash(sc + 200.0);
        vec2 o = abs(sky - sc - 0.5);
        col += see * vec3(0.010, 0.010, 0.026);
        if (sh > 0.93 && max(o.x, o.y) < 0.17) col += see * vec3(0.75, 0.82, 1.0) * (0.25 + 0.75 * hash(sc + 3.0));
    }
    return col * hole.w;
}

void main() {
    vec2 p = floor(uv * res) + 0.5;
    if (look > 11.5) {
        vec3 c = black_hole(p);
        float l = max(c.r, max(c.g, c.b));
        float ql = floor(l * 14.0 + bayer4(p)) / 14.0;
        gl_FragColor = vec4(c * mix(1.0, ql / max(l, 0.02), 0.6), 1.0);
        return;
    }
    float R = res.y * 0.36;
    vec2 w = pin.zw + (p - pin.xy) / (R * mag);
    float lod = log2(mag);
    float d = length(w);
    float an = atan(w.y, w.x);
    // cielo
    vec2 sky = (p - pin.xy) / pow(mag, 0.35) + 400.0;
    vec2 sc = floor(sky / 5.0);
    float sh = hash(sc);
    vec3 col = vec3(0.012, 0.010, 0.030) + cb * 0.10 * noise(sky / 70.0) * noise(sky / 33.0 + 9.0);
    if (sh > 0.975) {
        vec2 o = abs(sky - (sc + 0.5) * 5.0);
        float tw = 0.5 + 0.5 * sin(time * (1.0 + 4.0 * hash(sc + 3.0)) + sh * 90.0);
        if (max(o.x, o.y) < 0.8 / pow(mag, 0.1)) col += vec3(0.7, 0.8, 1.0) * (0.35 + 0.65 * tw);
    }
    float n = deep(w + 3.0, lod);
    float edge = 1.0;
    if (look < -2.5) edge = 1.0 + 0.012 * sin(time * 1.4) + 0.006 * sin(an * 6.0 + time);
    else if (look < -0.5) edge = 1.0;
    else if (look < 0.5) edge = 0.93 + 0.13 * noise(vec2(an * 2.4 + 9.0, 1.0)) - 0.05 * noise(vec2(an * 9.0, 4.0));
    else if (look > 0.5 && look < 1.5) edge = 0.95 + 0.05 * sin(an * 9.0 + time * 0.6 + 2.0 * sin(an * 3.0));
    else if (look > 2.5 && look < 3.5) { float s = 0.8976; edge = 0.93 / cos(mod(an + 0.3, s) - s * 0.5) * 0.98; }
    else if (look > 4.5 && look < 5.5) edge = 0.95 + 0.05 * sin(time * 6.0) + 0.05 * sin(an * 4.0 + time) ;
    else if (look > 9.5) edge = 1.20 + (0.028 * sin(an * 3.0 + time * 0.35) + 0.020 * sin(an * 7.0 - time * 0.5) + 0.010 * sin(an * 13.0 + time * 0.9)) / (1.0 + 3.0 * (mag - 1.0));
    vec3 L = normalize(vec3(-0.55, -0.6, 0.55));
    if (look > 10.5) {
        // la nebulosa que quedó
        float lw = log(max(d, 0.00002));
        float ridge;
        vec3 bump;
        float rim = 1.28 + 0.10 * sin(an * 2.0 + 1.0) + 0.05 * sin(an * 5.0) + 0.16 * (pnoise(vec2(an / 6.2831853 * 12.0, 2.0), 12.0) - 0.5);
        vec3 g = gas(an / 6.2831853, lw + neb, (log(rim) - lw) / 0.40, d * R * mag, ca, ridge, bump);
        float in_ = smoothstep(rim, rim * 0.72, d);
        float far = 1.0 - smoothstep(1.0, 7.0, lod);
        col = mix(col, col * 0.4 + g * mix(0.62, 0.75 + 0.5 * ridge, far), in_);
        col += ca * (0.050 / (d + 0.09)) * in_ * far;
        float da = abs(d - rim * 0.93);
        col += vec3(1.0, 0.42, 0.20) * 0.20 * (1.0 - smoothstep(0.0, 0.08, da)) * (0.4 + 0.6 * ridge);
    } else if (look > 9.5) {
        // supergigante roja con una tajada menos: se ven las capas. La tajada mira hacia donde
        // caes (o hacia el otro lado, en la portada).
        float af = atan(w.y, fract(look) > 0.1 ? w.x : -w.x);
        float cut = min(af + 0.62, 0.50 - af);
        if (d < edge && cut > 0.0) {
            float e = d / edge;
            float k = e > 0.80 ? 0.0 : (e > 0.63 ? 1.0 : (e > 0.49 ? 2.0 : (e > 0.37 ? 3.0 : (e > 0.26 ? 4.0 : (e > 0.14 ? 5.0 : 6.0)))));
            float hi = k < 0.5 ? 1.0 : (k < 1.5 ? 0.80 : (k < 2.5 ? 0.63 : (k < 3.5 ? 0.49 : (k < 4.5 ? 0.37 : (k < 5.5 ? 0.26 : 0.14)))));
            vec3 a; vec3 b; vec3 c;
            shell(k, a, b, c);
            float m = mix(noise(vec2(af * 26.0 + k * 9.0, e * 30.0 - time * 0.6)), deep(w * 1.4 + k * 5.0, lod), smoothstep(0.5, 3.0, lod));
            col = mix(a, b, m) * 1.7 + c * (0.12 + 0.20 * m);
            float dl = (hi - e) * 1.2 * R * mag;
            if (dl < 1.8 && k > 0.5) col = mix(c, vec3(1.0), 0.45);
            else if (dl < 26.0 && lod > 1.0) col += c * (1.0 - dl / 26.0) * 0.25;
            if (k > 5.5) col = mix(vec3(0.16, 0.16, 0.20), vec3(0.42, 0.42, 0.50), step(0.5, m)) + vec3(1.0, 0.7, 0.4) * smoothstep(0.10, 0.14, e) * 0.5;
            // sombra de la tajada en las paredes del corte
            col *= 0.45 + 0.55 * smoothstep(0.0, 0.16, cut * d);
        } else if (d < edge) {
            float e = d / edge;
            float z = sqrt(max(0.0, 1.0 - e * e));
            float cell = deep(w * 0.8 + vec2(time * 0.012, 5.0), lod);
            vec3 base = mix(cb, ca, smoothstep(0.30, 0.66, cell));
            base += ce * smoothstep(0.60, 0.74, cell) * 0.75;
            base += ce * 0.35 * smoothstep(0.58, 0.70, deep(w * 2.3 + 31.0, lod));
            float near = smoothstep(2.0, 6.0, lod);
            col = base * mix(0.22 + 0.95 * pow(z, 0.7), 0.8, near);
            // el filo del corte
            if (abs(cut) * d * R * mag < 1.3 && lod < 3.0) col = vec3(1.0, 0.78, 0.45);
        } else {
            float g = d - edge;
            float ray = noise(vec2(cos(an) * 5.0 + 9.0, sin(an) * 5.0 + time * 0.2));
            col += ce * (0.42 + 0.5 * ray) / (1.0 + g * 8.0 * pow(mag, 0.9));
            if (g * R * mag < 2.0 && lod > 1.0) col = vec3(1.0, 0.85, 0.6);
        }
    } else if (look > 1.5 && look < 2.5) {
        // mundo anillo: una estación alrededor de una luna muerta
        float moon = 0.42;
        if (d < moon) {
            float z = sqrt(max(0.0, 1.0 - d * d / (moon * moon)));
            float li = max(dot(vec3(w / moon, z), L), 0.0);
            col = mix(cb, ca, n) * (0.10 + 0.9 * li);
        }
        if (d > 0.74 && d < 1.0) {
            float seg = floor(an * 57.2958 / 6.0);
            float band = (d - 0.74) / 0.26;
            float li = 0.35 + 0.65 * max(0.0, dot(normalize(vec3(w, 0.4)), L));
            col = mix(cb, ca, 0.35 + 0.65 * n) * li * grid(vec2(an * 0.87, d), lod, look);
            if (band < 0.06 || band > 0.94) col *= 1.7;
            if (fract(an * 57.2958 / 6.0) < 0.06) col *= 0.4;
            float win = hash(floor(vec2(an * 180.0, band * 14.0)));
            if (win > 0.86) col += ce * (0.35 + 0.4 * sin(time * 1.3 + win * 80.0)) * (1.0 - smoothstep(3.0, 7.0, lod) * 0.6);
        } else if (d > moon && d < 0.74) {
            float sp = abs(mod(an + time * 0.02, 1.5708) - 0.7854);
            if (sp * d < 0.018) col = ca * 0.5;
        }
        if (d > 1.0) col += ce * 0.10 / (1.0 + 60.0 * (d - 1.0));
    } else if (look < -0.5 && d < edge) {
        // los planetas con aire: mar, ciudad y selva
        float e = d / edge;
        float z = sqrt(max(0.0, 1.0 - e * e));
        vec3 nn = normalize(vec3(w, z));
        float li = max(dot(nn, L), 0.0);
        float near = smoothstep(2.0, 6.0, lod);
        vec2 m = w + vec2(time * 0.004, 0.0);
        float land = deep(m * 1.1 + 50.0, lod);
        vec3 base;
        float glow = 0.0;
        if (look > -1.5) {
            base = mix(cb, ca, smoothstep(0.34, 0.62, land));
            base += vec3(0.10, 0.22, 0.24) * smoothstep(0.60, 0.70, land);
            if (land > 0.72) base = mix(vec3(0.62, 0.54, 0.34), vec3(0.16, 0.40, 0.20), smoothstep(0.73, 0.78, land));
            // el sol en el agua
            float sp = pow(max(dot(nn, normalize(L + vec3(0.0, 0.0, 1.0))), 0.0), 60.0);
            base += vec3(1.0, 0.95, 0.80) * sp * 1.3 * (1.0 - near);
        } else if (look > -2.5) {
            base = mix(cb, ca, land);
            // las luces siguen la forma de las calles a cualquier distancia
            float b = floor(lod);
            float f = lod - b;
            float dens = smoothstep(0.40, 0.66, land);
            for (int i = 0; i < 4; i++) {
                float k = float(i);
                float a = i == 0 ? 1.0 - f : (i == 3 ? f : 1.0);
                vec2 g = m * exp2(b + k) * 5.0 + k * 9.0;
                vec2 c = abs(fract(g) - 0.5);
                float road = max(c.x, c.y);
                float dot_ = hash(floor(g * 7.0));
                glow += a * dens * (step(0.465, road) * step(0.35, dot_) * 0.9 + step(0.93, dot_) * 0.55);
            }
        } else {
            base = mix(cb, ca, smoothstep(0.46, 0.52, land));
            base = mix(base, vec3(0.42, 0.52, 0.16), smoothstep(0.60, 0.72, land));
            float v = abs(deep(m * 1.9 + 80.0, lod) - 0.5);
            glow = smoothstep(0.030, 0.0, v) * (0.30 + 0.30 * sin(time * 1.4 + d * 7.0)) * smoothstep(0.44, 0.52, land);
        }
        // nubes, con su sombra
        float c1 = deep(vec2(m.x * 1.2 + time * 0.010, m.y * 1.9) + 90.0, lod);
        float cover = smoothstep(0.54, 0.68, c1) * (look < -1.5 && look > -2.5 ? 0.25 : 0.85) * (1.0 - 0.7 * near);
        base = mix(base, vec3(0.86, 0.90, 0.98), cover);
        float dark = look < -1.5 && look > -2.5 ? 0.45 : 1.0;
        col = base * mix(0.05 + 1.05 * li * dark, 0.72, near);
        col += ce * glow * (1.0 - cover) * mix(1.0 - 0.45 * li, 0.9, near);
        col += (look > -1.5 ? vec3(0.35, 0.65, 1.0) : (look > -2.5 ? vec3(0.75, 0.35, 0.95) : vec3(0.35, 0.95, 0.75))) * pow(1.0 - z, 3.0) * 0.75 * (0.25 + li) * (1.0 - near);
    } else if (d < edge) {
        float e = d / edge;
        float z = sqrt(max(0.0, 1.0 - e * e));
        vec3 nn = normalize(vec3(w, z));
        float li = max(dot(nn, L), 0.0);
        vec3 base = mix(cb, ca, smoothstep(0.25, 0.75, n));
        if (look < 0.5) {
            // roca: cráteres
            float cr = deep(w * 1.7 + 20.0, lod);
            base *= 0.55 + 0.9 * smoothstep(0.42, 0.5, cr);
        } else if (look < 1.5) {
            // piel viva con vetas de luz
            float v = abs(deep(w * 1.3 + 40.0, lod) - 0.5);
            base += ce * smoothstep(0.035, 0.0, v) * (0.5 + 0.5 * sin(time * 2.0 + d * 9.0));
        } else if (look < 3.5) {
            // gema: caras planas
            float s = 0.8976;
            float face = floor((an + 0.3) / s) + 7.0 * step(0.5, e * cos(mod(an + 0.3, s) - s * 0.5));
            li = 0.15 + 0.85 * hash(vec2(face, 3.0));
            base = mix(cb, ca, li) + ce * 0.35 * smoothstep(0.65, 0.75, n);
        } else if (look < 4.5) {
            // sol
            float bo = deep(w * 1.5 + time * 0.03, lod);
            base = mix(cb, ca, smoothstep(0.3, 0.6, bo)) + ce * smoothstep(0.56, 0.75, bo);
            li = 1.15;
        } else if (look < 5.5) {
            // el Corazón: venas que laten
            float v = abs(deep(w * 1.6 + 11.0, lod) - 0.5);
            float beat = pow(0.5 + 0.5 * sin(time * 6.0 - d * 5.0), 3.0);
            base = mix(cb, ca, n) + ce * smoothstep(0.05, 0.0, v) * (0.35 + 1.0 * beat);
            li = max(li, 0.35);
        } else {
            float k = look - 6.0;
            float m = k < 0.5 ? step(0.5, n) : (k < 1.5 ? step(0.5, fract(d * 7.0 + n)) : (k < 2.5 ? step(0.5, fract(w.y * 6.0 + n * 1.2)) : step(0.5, fract(n * 5.0))));
            base = mix(cb, ca, m) + ce * smoothstep(0.62, 0.7, n) * 0.6;
        }
        // de cerca aparecen las juntas de las placas o de los cristales
        if (look > 1.5 && look < 3.5) base *= grid(w, lod, look);
        // de cerca, el borde de la noche deja de notarse
        float near = smoothstep(2.0, 6.0, lod);
        col = base * mix(0.06 + 1.05 * li, 0.75, near);
        col += ce * pow(1.0 - z, 4.0) * 0.55 * (1.0 - near);
    } else {
        float g = d - edge;
        col += ce * (look > 3.5 && look < 5.5 ? 0.55 : 0.22) / (1.0 + g * (look > 3.5 && look < 4.5 ? 9.0 : 34.0));
        if (look > 3.5 && look < 4.5) {
            // corona solar
            float ray = noise(vec2(an * 7.0, time * 0.25)) * noise(vec2(an * 17.0, 3.0 - time * 0.2));
            col += ce * ray * 1.5 / (1.0 + g * 5.0);
        }
        if (look < -1.5 && look > -2.5) {
            // satélites y tránsito en órbita
            for (int i = 0; i < 3; i++) {
                float k = float(i);
                float tilt = 0.5 + k * 0.7;
                vec2 b = vec2(w.x * cos(tilt) + w.y * sin(tilt), (w.y * cos(tilt) - w.x * sin(tilt)) * 3.0);
                float r = abs(length(b) - 1.42 - 0.13 * k);
                float s = fract(atan(b.y, b.x) * 6.0 + time * (0.3 + 0.1 * k));
                if (r < 0.016 && s < 0.16) col += vec3(0.6, 0.85, 1.0) * 0.9;
            }
        }
        if (look < 0.5 && look > -0.5) {
            // cinturón de escombros
            vec2 b = vec2(w.x * 0.94 - w.y * 0.34, (w.y * 0.94 + w.x * 0.34) * 3.6);
            float r = length(b);
            if (r > 1.35 && r < 2.1 && hash(floor(vec2(atan(b.y, b.x) * 60.0, r * 26.0))) > 0.62) col = mix(cb, ca, hash(floor(b * 30.0))) * 0.9;
        }
    }
    if (look > 5.8 && look < 9.5) {
        // los mundos inventados llevan anillos
        vec2 b = vec2(w.x * 0.90 + w.y * 0.43, (w.y * 0.90 - w.x * 0.43) * 3.4);
        float r = length(b);
        bool front = b.y > 0.0 || d > edge;
        if (r > 1.3 && r < 2.0 && front && lod < 4.0) {
            float s = hash(vec2(floor(r * 22.0), 2.0));
            col = mix(col, mix(ca, ce, s) * 0.8, 0.25 + 0.6 * s);
        }
    }
    float lum = floor(dot(col, vec3(0.33)) * 14.0 + bayer4(p) * 0.8) / 14.0;
    col = mix(col, col * (lum + 0.03) / (dot(col, vec3(0.33)) + 0.03), 0.6);
    gl_FragColor = vec4(col, 1.0);
}"#
);

/// Un cuadro con los bordes desvanecidos: así el terreno de verdad aparece sin marco dentro
/// del que se ve desde el espacio.
const FEATHER_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform float edge;
// lo que mide un píxel de la pantalla en la foto: al achicarla se promedia, para que no
// aparezcan rayas
uniform vec2 cell;
void main() {
    vec2 e = min(uv, 1.0 - uv);
    float a = smoothstep(0.0, max(edge, 0.001), min(e.x, e.y));
    vec3 c = vec3(0.0);
    for (int y = 0; y < 3; y++) {
        for (int x = 0; x < 3; x++) {
            c += texture2D(Texture, uv + (vec2(float(x), float(y)) - 1.0) * 0.334 * cell).rgb;
        }
    }
    gl_FragColor = vec4(c / 9.0, a * color.a);
}"#;

/// Una pantalla entera dentro de un círculo, como en una bola de vidrio. Al crecer hasta tapar
/// todo, se endereza y es la pantalla tal cual.
const ORB_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
// qué trozo de la foto se ve: centro (xy) y alcance (zw)
uniform vec4 orb;
// color del borde y cuánto se nota
uniform vec4 edge;
// qué tan derecho se ve (0 = como en una gota) y cuánto mide un píxel
uniform vec2 shape;
void main() {
    vec2 d = uv * 2.0 - 1.0;
    float r = length(d);
    if (r > 1.0) discard;
    float bulge = mix(0.55 + 0.45 * r * r, 1.0, shape.x);
    vec2 q = orb.xy + d * bulge * orb.zw;
    vec3 c = (q.x > 0.0 && q.x < 1.0 && q.y > 0.0 && q.y < 1.0) ? texture2D(Texture, q).rgb : vec3(0.0);
    float rim = smoothstep(1.0 - shape.y * 2.0, 1.0, r) + 0.25 * smoothstep(1.0 - shape.y * 9.0, 1.0, r);
    c = mix(c, edge.rgb, clamp(rim, 0.0, 1.0) * edge.a);
    gl_FragColor = vec4(c, 1.0) * color;
}"#;

/// Achica un cuadro completo promediando: así la pantalla de un núcleo no parpadea.
const SHRINK_FRAG: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 cell;
void main() {
    vec3 c = vec3(0.0);
    vec3 top = vec3(0.0);
    for (int y = 0; y < 4; y++) {
        for (int x = 0; x < 4; x++) {
            vec3 s = texture2D(Texture, uv + (vec2(float(x), float(y)) - 1.5) * 0.25 * cell).rgb;
            c += s;
            top = max(top, s);
        }
    }
    // un poco del punto más brillante, para que las balas no desaparezcan
    gl_FragColor = vec4(mix(c / 16.0, top, 0.35) * 1.15, 1.0);
}"#;

pub struct Mats {
    pub floor: Material,
    /// El segundo suelo (`alterno.rs`).
    pub alt: Material,
    /// Los escenarios del principio (`suelos.rs`).
    pub places: Vec<Material>,
    pub add: Material,
    pub sil: Material,
    pub text_scene: Material,
    pub text_ui: Material,
    pub ui: Material,
    pub quant: Material,
    pub bright: Material,
    pub blur: Material,
    pub comp: Material,
    pub show: Material,
    pub vista: Material,
    pub shrink: Material,
    pub copy: Material,
    pub feather: Material,
    pub orb: Material,
    /// Capa ya multiplicada por su alfa (la interfaz sobre un zoom).
    pub over: Material,
    pub beasts: crate::criaturas::Beasts,
    /// Ruido y nubes de los suelos. Los materiales solo recuerdan su número: si nadie las guarda, se
    /// borran.
    pub noise: [Texture2D; 2],
}

pub fn make_material(frag: &str, uniforms: Vec<UniformDesc>, textures: &[&str], pipeline: PipelineParams) -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: VERT,
            fragment: frag,
        },
        MaterialParams {
            uniforms,
            textures: textures.iter().map(|s| s.to_string()).collect(),
            pipeline_params: pipeline,
        },
    )
    .inspect(warm)
    .unwrap_or_else(|e| panic!("error compilando shader: {e:?}"))
}

/// Estrena un material mientras se ve la barra de carga. Muchos drivers no terminan de compilar un
/// shader hasta que dibuja por primera vez: si eso pasa cuando entra un jefe, la pantalla se traba.
fn warm(m: &Material) {
    thread_local! {
        static SPOT: RenderTarget = make_rt(4, 4, FilterMode::Nearest);
    }
    SPOT.with(|rt| {
        set_camera(&rt_camera(rt, Rect::new(0.0, 0.0, 4.0, 4.0)));
        gl_use_material(m);
        draw_rectangle(1.0, 1.0, 1.0, 1.0, WHITE);
        gl_use_default_material();
        set_default_camera();
    });
}

impl Mats {
    /// Los compila de a uno, para que la barra de carga avance.
    pub async fn load(meter: &mut crate::carga::Meter<'_>) -> Self {
        use UniformType::*;
        let alpha_blend = PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        };
        // en la capa de interfaz el alfa se acumula bien para componerla encima después
        let ui_blend = PipelineParams {
            color_blend: alpha_blend.color_blend,
            alpha_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::One,
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        };
        let additive = PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::One,
            )),
            ..Default::default()
        };
        macro_rules! go {
            ($e:expr) => {{
                meter.step().await;
                $e
            }};
        }
        let mats = Mats {
            noise: [noise_texture(), cloud_texture()],
            floor: go!(make_material(
                FLOOR_FRAG,
                vec![
                    UniformDesc::new("area", Float4),
                    UniformDesc::new("time", Float1),
                    UniformDesc::new("lpos", Float4).array(MAX_LIGHTS),
                    UniformDesc::new("lcol", Float4).array(MAX_LIGHTS),
                    UniformDesc::new("nlights", Float1),
                    UniformDesc::new("boxes", Float4).array(MAX_BOXES),
                    UniformDesc::new("nboxes", Float1),
                    UniformDesc::new("lit", Float1),
                    UniformDesc::new("ambient", Float3),
                    UniformDesc::new("scroll", Float1),
                    UniformDesc::new("lift", Float1),
                    UniformDesc::new("zones", Float2),
                    UniformDesc::new("zedge", Float1),
                    UniformDesc::new("bstyle", Float1),
                    UniformDesc::new("heat", Float1),
                    UniformDesc::new("cave", Float4),
                    UniformDesc::new("tint", Float3),
                    UniformDesc::new("genes", Float4),
                    UniformDesc::new("wild_a", Float3),
                    UniformDesc::new("wild_b", Float3),
                    UniformDesc::new("wild_e", Float3),
                    UniformDesc::new("nova", Float4),
                    UniformDesc::new("nova2", Float4),
                    UniformDesc::new("past", Float1).array(6),
                ],
                &["LightMap"],
                PipelineParams::default(),
            )),
            alt: go!(crate::alterno::alt_material(PipelineParams {
                color_blend: alpha_blend.color_blend,
                ..Default::default()
            })),
            places: crate::suelos::ground_materials(
                PipelineParams {
                    color_blend: alpha_blend.color_blend,
                    ..Default::default()
                },
                meter,
            )
            .await,
            beasts: crate::criaturas::Beasts::load(
                PipelineParams {
                    color_blend: alpha_blend.color_blend,
                    ..Default::default()
                },
                meter,
            )
            .await,
            add: go!(make_material(TEX_FRAG, vec![], &[], additive)),
            sil: go!(make_material(SIL_FRAG, vec![], &[], alpha_blend)),
            text_scene: go!(make_material(TEXT_FRAG, vec![], &[], alpha_blend)),
            text_ui: go!(make_material(TEXT_FRAG, vec![], &[], ui_blend)),
            ui: go!(make_material(TEX_FRAG, vec![], &[], ui_blend)),
            quant: go!(make_material(
                QUANT_FRAG,
                vec![
                    UniformDesc::new("pal", Float3).array(32),
                    UniformDesc::new("res", Float2),
                    UniformDesc::new("on", Float1),
                    UniformDesc::new("ink", Float1),
                ],
                &[],
                PipelineParams::default(),
            )),
            bright: go!(make_material(
                BRIGHT_FRAG,
                vec![UniformDesc::new("texel", Float2), UniformDesc::new("threshold", Float1)],
                &[],
                PipelineParams::default(),
            )),
            blur: go!(make_material(
                BLUR_FRAG,
                vec![UniformDesc::new("dir", Float2)],
                &[],
                PipelineParams::default(),
            )),
            comp: go!(make_material(
                COMP_FRAG,
                vec![
                    UniformDesc::new("vres", Float2),
                    UniformDesc::new("margin", Float1),
                    UniformDesc::new("shake", Float2),
                    UniformDesc::new("waves", Float4).array(8),
                    UniformDesc::new("wells", Float4).array(4),
                    UniformDesc::new("bloom", Float1),
                    UniformDesc::new("warp", Float1),
                    UniformDesc::new("shade", Float1),
                    UniformDesc::new("px", Float1),
                    UniformDesc::new("time", Float1),
                    UniformDesc::new("fx", Float4),
                    UniformDesc::new("neg", Float4),
                    UniformDesc::new("feed", Float4),
                    UniformDesc::new("focus", Float4),
                    UniformDesc::new("hue", Float1),
                    UniformDesc::new("rush", Float1),
                    UniformDesc::new("grid", Float4),
                    UniformDesc::new("tile", Float4).array(crate::rompecabezas::TILES),
                    UniformDesc::new("tspin", Float4).array(crate::rompecabezas::TILES),
                    UniformDesc::new("tside", Float4).array(crate::rompecabezas::TILES),
                    UniformDesc::new("maw", Float4),
                    UniformDesc::new("dive", Float1),
                ],
                &["Bloom", "Echo"],
                PipelineParams::default(),
            )),
            show: go!(make_material(
                SHOW_FRAG,
                vec![
                    UniformDesc::new("view", Float3),
                    UniformDesc::new("full", Float2),
                    UniformDesc::new("shift", Float2),
                    UniformDesc::new("halo", Float4),
                    UniformDesc::new("cells", Float2),
                    UniformDesc::new("scale", Float1),
                    UniformDesc::new("flash", Float1),
                    UniformDesc::new("bloom", Float1),
                    UniformDesc::new("warp", Float1),
                    UniformDesc::new("ink", Float1),
                ],
                &["Bloom", "UI"],
                PipelineParams::default(),
            )),
            vista: go!(make_material(
                VISTA_FRAG,
                vec![
                    UniformDesc::new("res", Float2),
                    UniformDesc::new("time", Float1),
                    UniformDesc::new("look", Float1),
                    UniformDesc::new("pin", Float4),
                    UniformDesc::new("mag", Float1),
                    UniformDesc::new("ca", Float3),
                    UniformDesc::new("cb", Float3),
                    UniformDesc::new("ce", Float3),
                    UniformDesc::new("neb", Float1),
                    UniformDesc::new("hole", Float4),
                ],
                &[],
                PipelineParams::default(),
            )),
            shrink: go!(make_material(
                SHRINK_FRAG,
                vec![UniformDesc::new("cell", Float2)],
                &[],
                PipelineParams::default(),
            )),
            copy: go!(make_material(TEX_FRAG, vec![], &[], PipelineParams::default())),
            feather: go!(make_material(
                FEATHER_FRAG,
                vec![UniformDesc::new("edge", Float1), UniformDesc::new("cell", Float2)],
                &[],
                PipelineParams {
                    color_blend: alpha_blend.color_blend,
                    ..Default::default()
                },
            )),
            orb: go!(make_material(
                ORB_FRAG,
                vec![
                    UniformDesc::new("orb", Float4),
                    UniformDesc::new("edge", Float4),
                    UniformDesc::new("shape", Float2),
                ],
                &[],
                PipelineParams {
                    color_blend: alpha_blend.color_blend,
                    ..Default::default()
                },
            )),
            over: go!(make_material(
                TEX_FRAG,
                vec![],
                &[],
                PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
            )),
        };
        for m in std::iter::once(&mats.alt).chain(&mats.places) {
            m.set_texture("Noise", mats.noise[0].clone());
            m.set_texture("Cloud", mats.noise[1].clone());
        }
        mats
    }
}

// ───────────────────────────── render targets ─────────────────────────────

/// Texturas de la escena, a la resolución normal o al doble (cuando la cámara se aleja).
pub struct Layers {
    pub light: RenderTarget,
    pub scene: RenderTarget,
    pub quant: RenderTarget,
    pub b1: RenderTarget,
    pub b2: RenderTarget,
}

impl Layers {
    fn new(vw: u32, vh: u32, k: u32) -> Self {
        let (sw, sh) = ((vw + 2 * MARGIN as u32) * k, (vh + 2 * MARGIN as u32) * k);
        Layers {
            light: make_rt(sw / k, sh / k, FilterMode::Linear),
            scene: make_rt(sw, sh, FilterMode::Linear),
            quant: make_rt(sw, sh, FilterMode::Nearest),
            b1: make_rt(sw / 2 / k, sh / 2 / k, FilterMode::Linear),
            b2: make_rt(sw / 2 / k, sh / 2 / k, FilterMode::Linear),
        }
    }
}

pub struct Targets {
    pub vw: u32,
    pub vh: u32,
    /// [normal, al doble de resolución].
    pub layers: [Layers; 2],
    pub ui: RenderTarget,
    /// Lo que se vio en los últimos dos cuadros (se turnan): las estelas y las pantallas que
    /// hay dentro del juego salen de aquí.
    pub echo: [RenderTarget; 2],
    /// El cuadro con los efectos de pantalla ya puestos: a la resolución del juego y al doble.
    pub mix: [RenderTarget; 2],
    /// El suelo, a un píxel por píxel del mundo: con la cámara lejos no hace falta calcularlo al
    /// doble de resolución como lo demás.
    pub ground: RenderTarget,
    /// Lo mismo, del tamaño del núcleo de un coloso.
    pub mini: RenderTarget,
    /// Fotos de cada nivel, para el zoom continuo entre uno y otro.
    pub shots: [RenderTarget; SHOTS],
}

pub const SHOTS: usize = 5;

pub fn make_rt(w: u32, h: u32, filter: FilterMode) -> RenderTarget {
    let rt = render_target(w.max(1), h.max(1));
    rt.texture.set_filter(filter);
    rt
}

impl Targets {
    pub fn new(vw: u32, vh: u32) -> Self {
        Targets {
            vw,
            vh,
            layers: [Layers::new(vw, vh, 1), Layers::new(vw, vh, 2)],
            ui: make_rt(vw, vh, FilterMode::Nearest),
            echo: std::array::from_fn(|_| make_rt(vw, vh, FilterMode::Nearest)),
            mix: std::array::from_fn(|i| make_rt(vw * (i as u32 + 1), vh * (i as u32 + 1), FilterMode::Nearest)),
            ground: {
                // al girar se ve hasta la diagonal
                let m = 4 * MARGIN as u32 + 4;
                let side = (vw as f32).hypot(vh as f32).ceil() as u32 + m;
                make_rt(2 * vw + m, (2 * vh + m).max(side), FilterMode::Nearest)
            },
            mini: make_rt(60, 60 * vh / vw, FilterMode::Nearest),
            shots: std::array::from_fn(|_| make_rt(vw, vh, FilterMode::Nearest)),
        }
    }
}

/// Cámara para un render target: `area` en coordenadas del mundo, "y hacia abajo".
pub fn rt_camera(rt: &RenderTarget, area: Rect) -> Camera2D {
    Camera2D {
        zoom: vec2(2.0 / area.w, 2.0 / area.h),
        target: vec2(area.x + area.w * 0.5, area.y + area.h * 0.5),
        render_target: Some(rt.clone()),
        ..Default::default()
    }
}

/// Pasada de post-proceso. Los uniforms se fijan después de `set_camera`, porque ese cambio
/// vacía el lote anterior y restaura los uniforms que ese lote tenía guardados.
pub fn pass(src: &Texture2D, dst: &RenderTarget, mat: &Material, uniforms: impl Fn(&Material)) {
    let (w, h) = (dst.texture.width(), dst.texture.height());
    set_camera(&rt_camera(dst, Rect::new(0.0, 0.0, w, h)));
    uniforms(mat);
    gl_use_material(mat);
    draw_texture_ex(
        src,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
    gl_use_default_material();
}

pub fn blur(a: &RenderTarget, b: &RenderTarget, mat: &Material) {
    let (w, h) = (a.texture.width(), a.texture.height());
    for spread in [1.0f32, 2.0] {
        pass(&a.texture, b, mat, |m| m.set_uniform("dir", vec2(spread / w, 0.0)));
        pass(&b.texture, a, mat, |m| m.set_uniform("dir", vec2(0.0, spread / h)));
    }
}

// ───────────────────────────── partículas ─────────────────────────────

#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub drag: f32,
    pub ramp: Ramp,
    pub size: u8,
    pub glow: bool,
}

pub struct Particles {
    pub list: Vec<Particle>,
    /// Cuántas caben ahora.
    pub cap: usize,
    pub mesh: Mesh,
    pub glow_mesh: Mesh,
    pub table: [[Color; 5]; 7],
}

impl Particles {
    pub fn new(light_tex: Texture2D) -> Self {
        let mut table = [[WHITE; 5]; 7];
        for (r, row) in table.iter_mut().enumerate() {
            for (i, c) in row.iter_mut().enumerate() {
                *c = pal(RAMPS[r][i]);
            }
        }
        let mk = |tex| Mesh {
            vertices: Vec::with_capacity(QUADS_PER_BATCH * 4),
            indices: Vec::with_capacity(QUADS_PER_BATCH * 6),
            texture: tex,
        };
        Particles {
            list: Vec::with_capacity(MAX_PARTICLES),
            cap: MAX_PARTICLES,
            mesh: mk(None),
            glow_mesh: mk(Some(light_tex)),
            table,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spark(&mut self, pos: Vec2, vel: Vec2, life: f32, drag: f32, ramp: Ramp, size: u8, glow: bool) {
        if self.list.len() < self.cap {
            self.list.push(Particle {
                pos,
                vel,
                life,
                max_life: life,
                drag,
                ramp,
                size,
                glow,
            });
        }
    }

    pub fn burst(&mut self, pos: Vec2, ramp: Ramp, n: usize, speed: f32, life: f32) {
        for i in 0..n {
            let s = speed * gen_range(0.08f32, 1.0).sqrt();
            let l = life * gen_range(0.45, 1.0);
            let size = if gen_range(0, 6) == 0 { 2 } else { 1 };
            self.spark(pos, rand_dir() * s, l, gen_range(1.4, 3.0), ramp, size, i % 3 == 0);
        }
    }

    pub fn ring(&mut self, pos: Vec2, ramp: Ramp, n: usize, speed: f32, life: f32) {
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            self.spark(pos, Vec2::from_angle(a) * speed, life, 1.6, ramp, 1, i % 2 == 0);
        }
    }

    pub fn update(&mut self, dt: f32, bounds: Vec2, wells: &[(Vec2, f32)], boxes: &[Rect]) {
        let mut i = 0;
        while i < self.list.len() {
            let p = &mut self.list[i];
            p.life -= dt;
            if p.life <= 0.0 {
                self.list.swap_remove(i);
                continue;
            }
            for &(wp, ws) in wells {
                let d = wp - p.pos;
                let d2 = d.length_squared();
                if d2 < 16.0 {
                    p.life = p.life.min(0.05);
                }
                let d2c = d2.max(45.0);
                p.vel += d * (ws * 1.5e5 / (d2c * d2c.sqrt()) * dt);
            }
            p.vel *= 1.0 / (1.0 + p.drag * dt);
            p.pos += p.vel * dt;
            if p.pos.x < 0.0 {
                p.pos.x = 0.0;
                p.vel.x = p.vel.x.abs() * 0.5;
            } else if p.pos.x > bounds.x {
                p.pos.x = bounds.x;
                p.vel.x = -p.vel.x.abs() * 0.5;
            }
            if p.pos.y < 0.0 {
                p.pos.y = 0.0;
                p.vel.y = p.vel.y.abs() * 0.5;
            } else if p.pos.y > bounds.y {
                p.pos.y = bounds.y;
                p.vel.y = -p.vel.y.abs() * 0.5;
            }
            // rebote contra los pilares
            for b in boxes {
                if b.contains(p.pos) {
                    let (l, r, t, bm) = (p.pos.x - b.x, b.x + b.w - p.pos.x, p.pos.y - b.y, b.y + b.h - p.pos.y);
                    let m = l.min(r).min(t).min(bm);
                    if m == l {
                        p.pos.x = b.x - 0.01;
                        p.vel.x = -p.vel.x.abs() * 0.5;
                    } else if m == r {
                        p.pos.x = b.x + b.w + 0.01;
                        p.vel.x = p.vel.x.abs() * 0.5;
                    } else if m == t {
                        p.pos.y = b.y - 0.01;
                        p.vel.y = -p.vel.y.abs() * 0.5;
                    } else {
                        p.pos.y = b.y + b.h + 0.01;
                        p.vel.y = p.vel.y.abs() * 0.5;
                    }
                }
            }
            i += 1;
        }
    }

    /// Píxeles de 1x1 o 2x2 alineados a la cuadrícula, color según la edad.
    pub fn draw(&mut self) {
        let Particles { list, mesh, table, .. } = self;
        for chunk in list.chunks(QUADS_PER_BATCH) {
            mesh.vertices.clear();
            mesh.indices.clear();
            for (k, p) in chunk.iter().enumerate() {
                let t = p.life / p.max_life;
                let c = table[p.ramp as usize][(((1.0 - t) * 5.0) as usize).min(4)];
                let (x, y, s) = (p.pos.x.floor(), p.pos.y.floor(), p.size as f32);
                let b = (k * 4) as u16;
                mesh.vertices.push(Vertex::new(x, y, 0.0, 0.0, 0.0, c));
                mesh.vertices.push(Vertex::new(x + s, y, 0.0, 1.0, 0.0, c));
                mesh.vertices.push(Vertex::new(x + s, y + s, 0.0, 1.0, 1.0, c));
                mesh.vertices.push(Vertex::new(x, y + s, 0.0, 0.0, 1.0, c));
                mesh.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            draw_mesh(mesh);
        }
    }

    /// Cada chispa marcada como luminosa es además una luz pequeña en el mapa de luces.
    pub fn draw_glow(&mut self) -> usize {
        let Particles {
            list, glow_mesh, table, ..
        } = self;
        let mut count = 0;
        glow_mesh.vertices.clear();
        glow_mesh.indices.clear();
        for p in list.iter().filter(|p| p.glow) {
            if glow_mesh.vertices.len() >= QUADS_PER_BATCH * 4 {
                draw_mesh(glow_mesh);
                glow_mesh.vertices.clear();
                glow_mesh.indices.clear();
            }
            let t = p.life / p.max_life;
            let base = table[p.ramp as usize][1];
            let c = Color::new(base.r, base.g, base.b, 0.15 * t);
            let r = 6.0;
            let b = glow_mesh.vertices.len() as u16;
            let (x, y) = (p.pos.x, p.pos.y);
            glow_mesh.vertices.push(Vertex::new(x - r, y - r, 0.0, 0.0, 0.0, c));
            glow_mesh.vertices.push(Vertex::new(x + r, y - r, 0.0, 1.0, 0.0, c));
            glow_mesh.vertices.push(Vertex::new(x + r, y + r, 0.0, 1.0, 1.0, c));
            glow_mesh.vertices.push(Vertex::new(x - r, y + r, 0.0, 0.0, 1.0, c));
            glow_mesh.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            count += 1;
        }
        if !glow_mesh.vertices.is_empty() {
            draw_mesh(glow_mesh);
        }
        count
    }
}

// ───────────────────────────── atlas de sprites ─────────────────────────────
