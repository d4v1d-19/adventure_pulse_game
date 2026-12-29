//! El segundo suelo: los planetas nuevos y las realidades alternas.
//!
//! Vive en su propio programa para no engordar el otro. Usa la misma luz, los mismos bloques y
//! el mismo tramado, así que todo lo que ya existía se ve igual parado encima. Cuando una
//! realidad entra en la nuestra, solo dibuja su lado del frente (`front`): un borde quebrado que
//! barre la pantalla sin deformar nada.

use crate::gfx::*;
use macroquad::prelude::*;

/// Números de terreno (los del otro suelo llegan al 9).
pub const SEA: f32 = 10.0;
pub const CITY: f32 = 11.0;
pub const EDEN: f32 = 12.0;
pub const WAR: f32 = 13.0;
pub const NIGHT: f32 = 14.0;
pub const DINO: f32 = 15.0;
pub const THRONE: f32 = 16.0;
pub const STILL: f32 = 17.0;
pub const GRID: f32 = 18.0;

/// Lo que hace falta para dibujar un terreno de estos.
#[derive(Clone, Copy)]
pub struct AltLook {
    pub id: f32,
    /// x: posición del frente, y: cuánto se quiebra, z: 0 lo cubre todo, 1 solo a su derecha,
    /// -1 solo a su izquierda, w: brillo del borde.
    pub front: Vec4,
    pub mood: Vec4,
    pub mood2: Vec4,
    pub tint: Vec3,
    pub ambient: Vec3,
}

/// Piezas de los suelos nuevos: los escenarios del principio (`suelos.rs`) las usan también.
#[macro_export]
macro_rules! alt_head_glsl {
    () => {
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
uniform float bstyle;
uniform float heat;
uniform vec3 tint;
uniform float alt;
uniform vec4 front;
uniform vec4 mood;
uniform vec4 mood2;
uniform vec2 room;

const float BOXH = 14.0;
"#
    };
}
#[macro_export]
macro_rules! alt_help_glsl {
    () => {
        r#"
// Los mismos números de `hash`, ya calculados (`noise_texture`), y nubes hechas (`cloud_texture`).
// Cada valor va en dos canales: 16 bits, para que los degradados no salgan en escalones.
uniform sampler2D Noise;
uniform sampler2D Cloud;
const vec2 BITS = vec2(0.99610895, 0.00389105);
// ruido suave: el filtro de la textura mezcla los cuatro vecinos
float soft(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    return dot(texture2D(Noise, (mod(i, 289.0) + f + 0.5) / 290.0).rg, BITS);
}
float cloud(vec2 p) { return dot(texture2D(Cloud, (mod(p, 31.0) * 24.0 + 0.5) / 745.0).rg, BITS); }
// dos nubes distintas de una sola lectura: la segunda está corrida (16.3, -5.4)
vec2 cloud2(vec2 p) {
    vec4 t = texture2D(Cloud, (mod(p, 31.0) * 24.0 + 0.5) / 745.0);
    return vec2(dot(t.rg, BITS), dot(t.ba, BITS));
}
float tri(float x) { return abs(fract(x) - 0.5) * 2.0; }
// escalones con tramado: así los cielos no salen lisos
float steps(float v, float n, vec2 ip) { return floor(v * n + bayer4(ip)) / n; }
float star(vec2 q, float dens, vec2 ip) {
    vec2 c = floor(q / 5.0);
    float h = hash(c);
    vec2 o = floor(q) - c * 5.0;
    if (h < 1.0 - dens) return 0.0;
    vec2 at = floor(vec2(hash(c + 3.0), hash(c + 9.0)) * 4.0);
    if (o.x != at.x || o.y != at.y) return 0.0;
    return 0.35 + 0.65 * (0.5 + 0.5 * sin(time * (1.0 + 3.0 * hash(c + 5.0)) + h * 90.0));
}

"#
    };
}
#[macro_export]
macro_rules! alt_front_glsl {
    () => {
        r#"
void main() {
    vec2 p = area.xy + uv * area.zw;
    vec2 ip = floor(p);
    vec2 pc = ip + 0.5;
    vec2 q = ip + vec2(scroll, -lift);
    // el frente: un borde quebrado que separa los dos mundos
    float rim = 0.0;
    if (abs(front.z) > 0.5) {
        float j = front.y * (tri(pc.y / 41.0 + time * 0.06) - 0.5 + 0.55 * (tri(pc.y / 15.0 + 0.3) - 0.5) + 0.3 * (tri(pc.y / 6.0 + time * 0.2) - 0.5));
        float d = (pc.x - front.x - j) * front.z;
        if (d < 0.0) {
            float g = 1.0 + d / 13.0;
            if (g <= 0.0) discard;
            float k = floor(g * g * 5.0 + bayer4(ip)) / 5.0;
            gl_FragColor = vec4(tint, 0.62 * k * front.w);
            return;
        }
        rim = d < 1.6 ? 1.6 : 0.75 * exp(-d / 9.0);
        rim *= front.w;
    }
    vec3 alb;
    vec3 n;
    vec3 emis;
"#
    };
}
#[macro_export]
macro_rules! alt_tail_glsl {
    () => {
        r#"
    vec3 c = alb * light * 1.5 + emis;
    c += mix(tint, vec3(1.0), clamp(rim - 0.6, 0.0, 1.0)) * rim;
    gl_FragColor = vec4(c, 1.0);
}"#
    };
}

pub const ALT_FRAG: &str = concat!(
    alt_head_glsl!(),
    noise_glsl!(),
    alt_help_glsl!(),
    r#"
// ---- 10: Talasa (mar abierto) ----
void ter_sea(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    float k = 6.2831853 / 9248.0;
    vec2 g = vec2(0.0);
    float h = 0.0;
    float a;
    // las olas no van en fila: se tuercen con la corriente
    vec2 q0 = q;
    q.y += (soft(q0 / 74.0 + vec2(0.0, time * 0.04)) - 0.5) * 74.0 + (soft(q0 / 31.0 + 9.0) - 0.5) * 22.0;
    a = k * 96.0 * q.x + 0.041 * q.y + 1.1 * time;
    h += sin(a) * 0.34; g += vec2(k * 96.0, 0.041) * cos(a) * 0.34;
    a = k * 151.0 * q.x - 0.067 * q.y + 1.5 * time;
    h += sin(a) * 0.24; g += vec2(k * 151.0, -0.067) * cos(a) * 0.24;
    a = k * 233.0 * q.x + 0.118 * q.y - 1.9 * time;
    h += sin(a) * 0.17; g += vec2(k * 233.0, 0.118) * cos(a) * 0.17;
    a = -k * 397.0 * q.x + 0.193 * q.y + 2.3 * time;
    h += sin(a) * 0.13; g += vec2(-k * 397.0, 0.193) * cos(a) * 0.13;
    q = q0;
    float r = soft(q / 16.0 + vec2(0.0, time * 0.25));
    float s = clamp(h * 0.5 + 0.5 + (r - 0.5) * 0.5, 0.0, 1.0);
    s = steps(s, 6.0, ip);
    alb = mix(vec3(0.035, 0.10, 0.24), vec3(0.05, 0.26, 0.42), smoothstep(0.1, 0.65, s));
    alb = mix(alb, vec3(0.16, 0.50, 0.60), smoothstep(0.66, 0.95, s));
    n = normalize(vec3(-g * 30.0, 1.0));
    emis = vec3(0.0);
    // espuma en las crestas
    float crest = h + (r - 0.5) * 0.6;
    if (crest > 0.62 && soft(q / 4.0 + time * 0.7) > 0.52) { alb = vec3(0.72, 0.84, 0.90); n = vec3(0.0, 0.0, 1.0); }
    // la luna, hecha pedazos en el agua
    if (n.x * -0.42 + n.y * -0.58 + n.z * 0.7 > 0.955 && hash(floor(q / 2.0) + floor(time * 5.0)) > 0.90) emis = vec3(0.45, 0.70, 0.95) * 0.55;
    // arrecifes
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 32.0, toc, cid);
    float b = hash(cid + 5.0);
    if (b > 0.955) {
        float R = 0.20 + 0.18 * hash(cid + 2.0) + 0.05 * sin(atan(toc.y, toc.x) * 5.0 + b * 40.0);
        float shore = R + 0.05 + 0.03 * sin(time * 1.7 + b * 60.0);
        if (v.x < R * 0.62) {
            alb = mix(vec3(0.12, 0.34, 0.20), vec3(0.18, 0.44, 0.22), hash(floor(q / 3.0)));
            n = normalize(vec3(toc / max(v.x, 0.01) * -0.5, 1.0));
        } else if (v.x < R) {
            alb = vec3(0.62, 0.52, 0.34) * (0.9 + 0.1 * hash(ip));
            n = normalize(vec3(toc / max(v.x, 0.01) * -0.8, 1.0));
        } else if (v.x < shore) { alb = vec3(0.80, 0.90, 0.92); n = vec3(0.0, 0.0, 1.0); }
        else if (v.x < shore + 0.10) { alb = mix(alb, vec3(0.20, 0.62, 0.62), 0.6); }
    }
    // remolino: gira y se hunde
    if (mood.z > 0.01) {
        vec2 d = ip - mood.xy;
        float l = length(d);
        float R = 46.0 * mood.z;
        if (l < R) {
            float e = l / R;
            float w = fract(atan(d.y, d.x) / 6.2831853 * 3.0 + log(max(e, 0.02)) * 1.1 - time * 0.9);
            vec3 c = mix(vec3(0.01, 0.03, 0.09), vec3(0.06, 0.30, 0.46), e);
            alb = w < 0.22 ? mix(c, vec3(0.75, 0.88, 0.92), 0.75 * e) : c;
            n = normalize(vec3(d / max(l, 1.0) * 1.2, 1.0));
            emis = vec3(0.0);
        }
    }
}

// ---- 11: Neópolis (una ciudad de noche, desde arriba) ----
void ter_city(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 B = vec2(68.0, 56.0);
    vec2 cell = floor(q / B);
    vec2 f = floor(q - cell * B);
    cell.x = mod(cell.x, 136.0);
    n = vec3(0.0, 0.0, 1.0);
    emis = vec3(0.0);
    // el apagón avanza por sectores
    float on = step(hash(floor(cell / 2.0) + 77.0), mood.x);
    bool ax = f.x < 12.0;
    bool ay = f.y < 12.0;
    if (ax || ay) {
        alb = vec3(0.075, 0.07, 0.125);
        if (ax && ay) {
            if (mod(f.x, 3.0) < 1.0 && (f.y < 2.0 || f.y > 9.0)) alb = vec3(0.24, 0.23, 0.30);
        } else {
            // calle a lo largo (x) o a lo ancho (y): dos carriles con tránsito
            float along = ay ? q.x : q.y;
            float across = ay ? f.y : f.x;
            float who = ay ? cell.y : cell.x + 40.0;
            if (across < 1.0 || across > 10.0) alb = vec3(0.17, 0.16, 0.24);
            else {
                float lane = step(6.0, across);
                float u = along + (lane * 2.0 - 1.0) * time * (38.0 + 30.0 * hash(vec2(who, lane)));
                float s = floor(u / 17.0);
                float x = u - s * 17.0;
                float c = abs(across - (lane < 0.5 ? 3.0 : 8.0));
                if (hash(vec2(mod(s, 272.0), who * 3.0 + lane)) > 0.45 && x < 6.0 && c < 1.5) {
                    bool head = lane < 0.5 ? x < 1.5 : x > 4.5;
                    bool tail = lane < 0.5 ? x > 4.5 : x < 1.5;
                    alb = vec3(0.10, 0.10, 0.18);
                    if (head) emis = vec3(1.0, 0.88, 0.62) * 0.95;
                    else if (tail) emis = vec3(1.0, 0.10, 0.18) * 0.85;
                } else if (across == 6.0 && mod(along, 9.0) < 4.0) alb = vec3(0.30, 0.26, 0.18);
            }
        }
        emis *= 0.35 + 0.65 * on;
        return;
    }
    vec2 g = f - 12.0;
    vec2 lot = floor(g / vec2(28.0, 22.0));
    vec2 l = g - lot * vec2(28.0, 22.0);
    vec2 id = cell * 2.0 + lot;
    float h = hash(id + 0.5);
    float h2 = hash(id + 31.0);
    float tall = floor(3.0 + h * 8.0);
    if (h2 > 0.945) {
        // una plaza
        alb = mix(vec3(0.05, 0.17, 0.12), vec3(0.08, 0.23, 0.13), hash(floor(q / 3.0)));
        vec2 t = mod(l, 9.0) - 4.0;
        if (dot(t, t) < 7.0) { alb = vec3(0.12, 0.34, 0.18); n = normalize(vec3(-t * 0.3, 1.0)); }
        else if (mod(l.x, 9.0) < 1.0 && mod(l.y, 9.0) < 1.0) emis = vec3(1.0, 0.8, 0.45) * on;
        return;
    }
    if (l.x < 1.0 || l.x > 26.0 || l.y > 20.0) { alb = vec3(0.035, 0.03, 0.07); return; }
    float roof = 21.0 - tall;
    if (l.y >= roof) {
        // fachada: se ven los pisos con gente despierta
        alb = vec3(0.085, 0.08, 0.15);
        vec2 w = floor(vec2(l.x - 1.0, l.y - roof) / vec2(3.0, 2.0));
        float a = hash(w * 1.7 + id * 3.0);
        if (mod(l.x - 1.0, 3.0) < 2.0 && mod(l.y - roof, 2.0) >= 1.0 && a > 0.42)
            emis = (a > 0.86 ? vec3(0.35, 0.85, 1.0) : vec3(1.0, 0.72, 0.34)) * (0.25 + 0.55 * a) * on;
        return;
    }
    alb = mix(vec3(0.17, 0.15, 0.27), vec3(0.27, 0.20, 0.35), h) * (0.94 + 0.06 * hash(ip));
    if (l.y < 1.0) n = vec3(0.0, -0.6, 0.8);
    else if (l.x < 2.0) n = vec3(-0.6, 0.0, 0.8);
    else if (l.x > 25.0) n = vec3(0.6, 0.0, 0.8);
    vec2 c = l - vec2(13.5, floor(roof * 0.5));
    if (h2 > 0.84) {
        float d = length(c);
        if (d > 4.5 && d < 5.7) { alb = vec3(0.6, 0.5, 0.15); emis = vec3(1.0, 0.7, 0.15) * 0.5 * on * step(0.3, fract(time * 0.8 + h)); }
        else if (abs(c.x) < 3.0 && abs(c.y) < 3.0 && (abs(c.x) > 1.5 || abs(c.y) < 1.0)) alb = vec3(0.55, 0.55, 0.62);
    } else if (h2 > 0.62) {
        // letrero de neón en el borde del techo
        float e = max(abs(c.x) - 10.0, abs(c.y) - floor(roof * 0.5) + 3.0);
        vec3 neon = h < 0.33 ? vec3(1.0, 0.18, 0.62) : (h < 0.66 ? vec3(0.15, 0.85, 1.0) : vec3(1.0, 0.62, 0.12));
        float buzz = hash(vec2(floor(time * 9.0), id.x + id.y * 7.0)) > 0.06 ? 1.0 : 0.25;
        if (e > -1.0 && e < 0.5) emis = neon * 0.95 * on * buzz;
        else if (e < 4.0) emis = neon * 0.10 * on * buzz;
    } else if (h2 > 0.30) {
        vec2 m = mod(l + h * 9.0, vec2(9.0, 7.0));
        if (m.x < 4.0 && m.y < 3.0 && l.x > 3.0 && l.x < 23.0 && l.y > 2.0 && l.y < roof - 2.0) {
            alb *= m.y < 1.0 ? 1.7 : 1.25;
            if (m.x < 1.0) n = vec3(-0.5, 0.0, 0.86);
        }
    }
}

// ---- 12: Edén (un planeta que respira) ----
void ter_eden(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 toc; vec2 cid;
    vec2 v = vor(q / 32.0, toc, cid);
    float h = hash(cid);
    float edge = v.y - v.x;
    float a = atan(toc.y, toc.x);
    float air = mood.x;
    alb = mix(vec3(0.07, 0.25, 0.20), vec3(0.17, 0.36, 0.14), h) * (0.92 + 0.08 * hash(ip));
    n = normalize(vec3(-toc * (0.9 + 0.5 * air), 1.0));
    emis = vec3(0.0);
    // nervaduras de la hoja
    float vein = abs(sin(a * 3.0 + h * 6.0 + v.x * 2.5));
    if (vein < 0.13 && v.x > 0.06) { alb = mix(alb, vec3(0.38, 0.62, 0.26), 0.55); n = vec3(0.0, 0.0, 1.0); }
    if (edge < 0.085) {
        alb = vec3(0.02, 0.07, 0.09);
        n = vec3(0.0, 0.0, 1.0);
        float run = 0.5 + 0.5 * sin(q.x * 0.0163044 + q.y * 0.05 - time * 1.8);
        emis = vec3(0.08, 0.75, 0.62) * (0.10 + 0.55 * air * run);
    } else if (h > 0.84) {
        // flores del tamaño de una nave
        float petals = 0.16 + 0.085 * abs(cos(a * 2.5 + h * 9.0)) + 0.03 * air;
        if (v.x < 0.065) { alb = vec3(0.7, 0.5, 0.1); emis = vec3(1.0, 0.75, 0.25) * (0.35 + 0.45 * air); }
        else if (v.x < petals) {
            alb = h > 0.93 ? vec3(0.80, 0.28, 0.48) : vec3(0.52, 0.30, 0.78);
            n = normalize(vec3(toc * 2.4, 1.0));
            emis = alb * 0.10 * air;
        }
    }
    vec2 d = floor(q / 3.0);
    if (hash(d + 11.0) > 0.9935) emis += vec3(0.75, 1.0, 0.45) * (0.15 + 0.65 * air * (0.5 + 0.5 * sin(time * 2.0 + hash(d) * 40.0)));
}

// ---- 13: el campo de batalla ----
void ter_war(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.03);
    n = vec3(0.0, 0.0, 1.0);
    vec2 s = vec2(ip.x + scroll * 0.12, ip.y);
    float w = cloud(s / 76.0 + vec2(time * 0.01, 3.0));
    float w2 = cloud(s / 41.0 + 23.0);
    vec3 neb = mix(vec3(0.05, 0.03, 0.12), vec3(0.42, 0.11, 0.15), smoothstep(0.42, 0.78, w));
    neb = mix(neb, vec3(0.92, 0.42, 0.16), smoothstep(0.70, 0.90, w * 0.65 + w2 * 0.45));
    neb *= 0.55 + 0.6 * w2;
    // las explosiones lejanas alumbran el gas
    vec2 f = ip - mood.xy;
    neb += vec3(1.0, 0.72, 0.42) * mood.z * exp(-dot(f, f) / 5200.0) * (0.35 + 0.9 * w);
    emis = neb;
    emis = floor(emis * 11.0 + bayer4(ip)) / 11.0;
    emis += vec3(0.8, 0.88, 1.0) * star(s + 900.0, 0.045, ip) * (1.0 - smoothstep(0.45, 0.8, w));
    // el planeta por el que pelean
    vec2 c = vec2(room.x * 0.42, room.y * (1.0 + mood.w) + room.x * 1.05);
    float R = room.x * 1.10;
    float d = length(ip - c) - R;
    if (d < 0.0) {
        vec2 u = (ip - c) / R;
        float land = cloud(vec2(u.x * 9.0 + scroll * 0.004, u.y * 9.0));
        vec3 g = land > 0.52 ? vec3(0.10, 0.13, 0.10) : vec3(0.04, 0.07, 0.16);
        g *= 0.35 + 0.65 * smoothstep(-70.0, 0.0, d);
        // ciudades encendidas: unas con luces, otras ardiendo
        float fire = soft(vec2(u.x * 46.0 + scroll * 0.02, u.y * 46.0));
        vec2 k = floor(vec2(u.x * R + scroll * 0.0009 * R, u.y * R) / 2.0);
        float h = hash(k);
        if (land > 0.52 && h > 1.32 - 0.62 * fire) g += mix(vec3(1.0, 0.72, 0.36), vec3(1.0, 0.34, 0.08), step(0.72, fire)) * (0.55 + 0.35 * sin(time * 4.0 + h * 400.0));
        g += vec3(0.30, 0.55, 1.0) * 0.55 * smoothstep(-13.0, 0.0, d);
        emis = floor(g * 12.0 + bayer4(ip)) / 12.0;
    } else emis += vec3(0.28, 0.52, 1.0) * 0.45 * exp(-d / 9.0);
}

// ---- 14: la noche de los deseos (un lago bajo las estrellas) ----
vec3 night_sky(vec2 p, float hz, vec2 ip) {
    float e = clamp(p.y / hz, 0.0, 1.0);
    float dawn = mood.x;
    vec3 c = mix(vec3(0.018, 0.022, 0.075), vec3(0.09, 0.09, 0.24), e * e);
    c = mix(c, mix(vec3(0.16, 0.14, 0.42), vec3(1.0, 0.52, 0.40), pow(e, 1.6)), dawn);
    // la Vía Láctea
    vec2 s = vec2(p.x + scroll * 0.05, p.y);
    float band = abs(s.y - 0.42 * hz - (p.x - room.x * 0.5) * 0.24) / 34.0;
    float dust = cloud(s / 29.0 + 5.0);
    c += (vec3(0.24, 0.20, 0.46) * exp(-band * band) * (0.35 + 1.1 * dust) + vec3(0.32, 0.22, 0.30) * exp(-band * band * 5.0) * dust) * (1.0 - dawn);
    c = floor(c * 17.0 + bayer4(ip)) / 17.0;
    float dens = 0.05 + 0.20 * exp(-band * band * 1.5);
    c += vec3(0.80, 0.88, 1.0) * star(s + 400.0, dens, ip) * (1.0 - 0.85 * dawn);
    return c;
}
float ridge(float x, float a, float b) {
    float k = 6.2831853 / 9248.0;
    return a * (0.5 + 0.28 * sin(x * k * 61.0 + b) + 0.17 * sin(x * k * 143.0 + b * 2.0) + 0.10 * tri(x / 34.0 + b) + 0.05 * tri(x / 17.0));
}
void ter_night(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.05);
    n = vec3(0.0, 0.0, 1.0);
    float hz = floor(room.y * mood.y);
    bool lake = ip.y >= hz;
    // en el agua se ve lo mismo, al revés y movido por las ondas
    float dy = ip.y - hz;
    vec2 p = ip;
    if (lake) {
        float w = sin(ip.y * 0.9 + time * 2.0) * (0.6 + dy * 0.05) + sin(ip.y * 0.37 - time * 1.3 + ip.x * 0.03) * (0.4 + dy * 0.03);
        p = vec2(ip.x + floor(w + 0.5), hz - 1.0 - dy * 0.92);
    }
    vec3 c = night_sky(p, hz, ip);
    float up = hz - p.y;
    float m1 = ridge(p.x + scroll * 0.10, hz * 0.42, 1.0);
    float m2 = ridge(p.x + scroll * 0.22 + 700.0, hz * 0.26, 4.0);
    float dawn = mood.x;
    if (up < m2) {
        // pinos en la orilla
        c = mix(vec3(0.020, 0.022, 0.060), vec3(0.16, 0.08, 0.18), dawn);
        if (up > m2 - 1.5) c *= 1.6;
    } else if (up < m1) {
        c = mix(vec3(0.045, 0.045, 0.115), vec3(0.34, 0.17, 0.32), dawn);
        // nieve en las cumbres
        if (up > m1 - 4.0 * hash(vec2(floor(p.x / 3.0), 2.0)) && m1 > hz * 0.27) c = mix(vec3(0.26, 0.29, 0.46), vec3(1.0, 0.70, 0.62), dawn);
    }
    float trees = 5.0 + 7.0 * hash(vec2(floor((p.x + scroll * 0.4) / 6.0), 8.0));
    float tx = abs(mod(p.x + scroll * 0.4, 6.0) - 3.0) / 3.0;
    if (up < trees * (1.0 - tx) && up >= 0.0) c = vec3(0.012, 0.014, 0.038) + vec3(0.06, 0.02, 0.05) * dawn;
    if (lake) {
        c *= vec3(0.62, 0.70, 0.86);
        c += vec3(0.02, 0.03, 0.06);
        float gl = hash(vec2(floor((ip.x + time * 6.0) / 5.0), ip.y));
        if (gl > 0.975 && mod(ip.y, 2.0) < 1.0) c += vec3(0.10, 0.13, 0.22);
        // las estrellas caídas alumbran el agua desde abajo
        alb = vec3(0.10, 0.13, 0.22);
        n = normalize(vec3(0.25 * sin(ip.x * 0.3 + time * 2.0), 0.35 * sin(ip.y * 0.8 + time * 3.0), 1.0));
        if (dy < 1.0) c = vec3(0.20, 0.24, 0.42) + vec3(0.6, 0.3, 0.2) * dawn;
    }
    emis = c;
}

// ---- 15: el meteorito falló ----
void ter_dino(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.03);
    n = vec3(0.0, 0.0, 1.0);
    float hz = room.y * 0.80;
    float e = clamp(ip.y / hz, 0.0, 1.0);
    vec3 c = mix(vec3(0.17, 0.06, 0.20), vec3(0.86, 0.32, 0.14), pow(e, 1.5));
    c = mix(c, vec3(1.0, 0.66, 0.26), smoothstep(0.72, 1.0, e) * 0.8);
    c = floor(c * 13.0 + bayer4(ip)) / 13.0;
    // el sol, partido por franjas
    vec2 s = ip - vec2(room.x * 0.60, hz * 0.70);
    float d = length(s);
    if (d < 46.0 && !(s.y > 0.0 && mod(s.y, 7.0) < s.y * 0.13)) c = mix(vec3(1.0, 0.82, 0.40), vec3(1.0, 0.42, 0.20), clamp(s.y / 80.0 + 0.5, 0.0, 1.0));
    float cl = cloud(vec2((ip.x + scroll * 0.06) / 60.0, ip.y / 15.0 + 9.0));
    if (cl > 0.60 && e < 0.85) c = mix(c, vec3(0.42, 0.13, 0.22), 0.55);
    float up = hz - ip.y;
    // volcanes con la boca encendida
    float vx = mod(ip.x + scroll * 0.08 + 120.0, 272.0) - 136.0;
    float cone = 64.0 - abs(vx) * 0.62 - 3.0 * hash(vec2(floor(vx / 4.0), 3.0));
    if (cone > 52.0) cone = 52.0;
    if (up < cone) {
        c = vec3(0.20, 0.07, 0.15) + 0.05 * step(vx, 0.0);
        float lava = abs(vx + 5.0 * sin(up * 0.22) + 2.0 * sin(up * 0.6));
        if (lava < 1.6 && up > 12.0) c = vec3(1.0, 0.45, 0.10) * (0.75 + 0.25 * sin(up * 0.5 + time * 5.0));
        if (up > 50.0) c = vec3(1.0, 0.70, 0.25);
    } else if (abs(vx + sin(up * 0.08 + time * 0.3) * (up - 50.0) * 0.12) < (up - 48.0) * 0.17 + 5.0 * soft(vec2(ip.x / 8.0, up / 8.0 - time * 0.9)) - 1.0 && up > 52.0 && up < 122.0) {
        c = mix(vec3(0.30, 0.10, 0.17), c, clamp((up - 52.0) / 70.0, 0.0, 1.0));
        if (up < 66.0 && soft(vec2(ip.x / 4.0, up / 5.0 - time * 2.0)) > 0.55) c = vec3(1.0, 0.50, 0.15);
    }
    float h1 = ridge(ip.x + scroll * 0.22, 30.0, 2.0);
    if (up < h1) c = vec3(0.150, 0.055, 0.115);
    // selva: dos filas de helechos
    float x2 = ip.x + scroll * 0.45;
    float fern = 13.0 + 11.0 * hash(vec2(floor(x2 / 17.0), 4.0));
    float fx = mod(x2, 17.0) - 8.0;
    float leaf = fern - fx * fx * 0.30 + 3.0 * tri(fx * 0.5 + up * 0.25);
    if (up < leaf) c = vec3(0.085, 0.050, 0.085) + vec3(0.05, 0.02, 0.01) * step(leaf - 1.5, up);
    float x3 = ip.x + scroll;
    float gy = room.y - ip.y;
    float f3 = 9.0 + 10.0 * hash(vec2(floor(x3 / 16.0), 7.0));
    float gx = mod(x3, 16.0) - 8.0;
    float l3 = f3 - gx * gx * 0.22 + 2.5 * tri(gx * 0.5 + gy * 0.3 + time * 0.3);
    if (gy < l3) { c = vec3(0.030, 0.022, 0.045); alb = vec3(0.14, 0.20, 0.12); if (gy > l3 - 1.5) c += vec3(0.10, 0.05, 0.02); }
    // con la montaña despierta: ceniza que tapa el sol, relámpagos adentro y brasas que caen
    float ash = mood.x;
    if (ash > 0.001) {
        bool sky = up > max(h1, leaf);
        if (sky) {
            vec2 a0 = vec2((ip.x - mood.z) / 105.0, ip.y / 46.0);
            float far = length(a0 * vec2(0.42, 0.62) + vec2(0.0, 0.2));
            float puff = cloud(a0 * 1.1 + vec2(time * 0.10 + far, -time * 0.06)) * 0.62 + soft(ip / 13.0 + vec2(time * 0.8, -time * 0.5)) * 0.22;
            float roll = cloud(a0 * 2.3 + vec2(time * 0.16, time * 0.05) + puff);
            float k = clamp(puff * 0.75 + roll * 0.55 - 0.12, 0.0, 1.0);
            vec3 soot = mix(vec3(0.055, 0.030, 0.060), vec3(0.235, 0.115, 0.125), k);
            // el fuego de abajo le alumbra la panza a las nubes
            soot += vec3(0.62, 0.17, 0.05) * pow(e, 3.0) * (0.35 + 0.65 * k);
            soot += vec3(0.85, 0.26, 0.07) * smoothstep(1.05, 0.0, far) * k * (0.20 + 0.55 * mood.w);
            // relámpago volcánico
            float hit = mood.y;
            if (hit > 0.02) {
                float seed = floor(time * 1.7);
                float bx = mood.z + (hash(vec2(seed, 2.0)) - 0.62) * room.x * 0.7;
                float zig = bx + 26.0 * (soft(vec2(ip.y / 19.0, seed)) - 0.5) + 9.0 * (hash(vec2(floor(ip.y / 5.0), seed)) - 0.5);
                float l = abs(ip.x - zig);
                if (l < 1.2 && e < 0.86) soot = mix(vec3(0.75, 0.62, 1.0), vec3(1.0), hit);
                else soot += vec3(0.42, 0.30, 0.62) * hit * exp(-l / 60.0) * (0.35 + k);
            }
            float thick = clamp(ash * 1.5 - (1.0 - e) * 0.4 + (k - 0.5) * 0.5, 0.0, 1.0);
            c = mix(c, floor(soot * 22.0 + bayer4(ip)) / 22.0, thick * 0.94);
        } else c *= mix(1.0, 0.72, ash);
        // brasas y copos de ceniza
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            vec2 g = vec2(ip.x + time * (26.0 + 18.0 * fi) + 5.0 * sin(ip.y / 17.0 + time), ip.y - time * (24.0 + 15.0 * fi)) / (23.0 + 9.0 * fi);
            vec2 cl2 = floor(g);
            vec2 pt = vec2(hash(cl2 + 3.0 + fi), hash(cl2 + 11.0 + fi));
            vec2 df = abs(fract(g) - pt) * (23.0 + 9.0 * fi);
            if (max(df.x, df.y) < 0.9 && hash(cl2 + 29.0) < 0.55 * ash) c = hash(cl2 + 41.0) > 0.55 ? vec3(1.0, 0.52, 0.16) * (0.6 + 0.4 * sin(time * 9.0 + pt.x * 30.0)) : vec3(0.42, 0.35, 0.38);
        }
    }
    emis = c;
}

// ---- 16: el salón del jefe ----
void ter_throne(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    vec2 cell = floor(q / 16.0);
    vec2 f = floor(q) - cell * 16.0;
    float h = hash(cell + 3.0);
    emis = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    alb = mix(vec3(0.17, 0.14, 0.22), vec3(0.24, 0.19, 0.28), mod(cell.x + cell.y, 2.0)) * (0.85 + 0.2 * h);
    if (f.x < 1.0 || f.y < 1.0) alb *= 0.4;
    else if (f.x < 2.0) n = vec3(-0.5, 0.0, 0.86);
    else if (f.y < 2.0) n = vec3(0.0, -0.5, 0.86);
    // grietas en el mármol
    float gr = abs(soft(q / 27.0 + 3.0) - 0.5) + 0.25 * (soft(q / 5.0) - 0.5) * 0.1;
    if (gr < 0.014 && soft(q / 71.0 + 40.0) > 0.55) alb *= 0.40;
    // lo que quedó de los héroes de antes
    if (h > 0.955) {
        vec2 z = f - 8.0;
        if (hash(cell + 8.0) > 0.5) z = z.yx;
        if (z.x > -5.0 && abs(z.y) < (6.0 - z.x) * 0.45 && !(z.x < -2.0 && abs(z.y) < 1.5)) {
            alb = mix(vec3(0.10, 0.13, 0.17), vec3(0.20, 0.25, 0.30), step(z.y, 0.0));
            n = vec3(0.0, z.y > 0.0 ? 0.5 : -0.5, 0.86);
        }
    }
    float mid = abs(ip.y - floor(room.y * 0.5));
    if (mid < 30.0) {
        alb = mix(vec3(0.42, 0.05, 0.10), vec3(0.52, 0.08, 0.12), step(0.5, fract((q.x + q.y) / 4.0))) * (0.92 + 0.08 * hash(ip));
        n = vec3(0.0, 0.0, 1.0);
        if (mid > 25.0 && mid < 28.0) alb = vec3(0.80, 0.55, 0.18);
        vec2 r = vec2(mod(q.x, 68.0) - 34.0, ip.y - floor(room.y * 0.5));
        float d = abs(r.x) + abs(r.y);
        if (d < 15.0 && d > 12.0) alb = vec3(0.80, 0.55, 0.18);
        else if (d < 5.0) alb = vec3(0.80, 0.55, 0.18);
    }
    // antorchas
    vec2 t = vec2(mod(q.x, 136.0) - 68.0, min(abs(ip.y - 16.0), abs(ip.y - room.y + 16.0)));
    float fl = 0.8 + 0.2 * sin(time * 13.0 + floor(q.x / 136.0) * 2.0) + 0.1 * sin(time * 29.0);
    float dt = length(t);
    if (dt < 3.0) emis = vec3(1.0, 0.75, 0.35) * fl;
    else emis += vec3(1.0, 0.42, 0.12) * 0.34 * fl * exp(-dt / 17.0);
}

// ---- 17: tinta (se dibuja en negativo: lo oscuro es papel) ----
void ter_still(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    float grain = 0.025 * hash(ip);
    float v = grain;
    // montañas lavadas, una detrás de otra
    float up = room.y - ip.y;
    for (int i = 0; i < 3; i++) {
        float k = float(i);
        float m = ridge(ip.x + scroll * (0.10 + 0.14 * k) + k * 900.0, room.y * (0.62 - 0.17 * k), k * 2.7 + 1.0);
        if (up < m) v = mix(0.13 + 0.09 * k, 0.03 + 0.03 * k, clamp((m - up) / (30.0 + 12.0 * k), 0.0, 1.0)) + grain;
    }
    // el reloj: un trazo de pincel y dos agujas que solo caminan contigo
    vec2 c = ip - vec2(room.x * 0.60, room.y * 0.44);
    float r = length(c);
    float a = atan(c.y, c.x);
    float R = room.y * 0.34;
    float brush = 3.6 + 2.4 * sin(a * 1.0 + 0.6) + 1.6 * soft(vec2(a * 7.0 + 30.0, 2.0));
    if (abs(r - R) < brush && soft(vec2(a * 22.0 + 60.0, r * 0.5)) > 0.20) v = max(v, 0.34);
    float tick = abs(mod(a, 0.5235988) - 0.2617994);
    if (r > R - 13.0 && r < R - 8.0 && tick * r < 1.2) v = max(v, 0.30);
    vec2 h1 = vec2(cos(mood.x), sin(mood.x));
    vec2 h2 = vec2(cos(mood.y), sin(mood.y));
    float s1 = dot(c, h1);
    float s2 = dot(c, h2);
    if (s1 > -6.0 && s1 < R * 0.80 && abs(c.x * h1.y - c.y * h1.x) < 1.6) v = max(v, 0.46);
    if (s2 > -6.0 && s2 < R * 0.52 && abs(c.x * h2.y - c.y * h2.x) < 2.4) v = max(v, 0.46);
    if (r < 4.0) v = 0.5;
    emis = vec3(v);
}

// ---- 18: mundo de luz ----
void ter_grid(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.012, 0.014, 0.035);
    n = vec3(0.0, 0.0, 1.0);
    vec2 cell = floor(q / 17.0);
    vec2 f = floor(q) - cell * 17.0;
    emis = vec3(0.0);
    bool lx = f.x < 1.0;
    bool ly = f.y < 1.0;
    float far = 0.5 + 0.5 * sin(q.x * 0.0054353 + q.y * 0.011 - time * 0.7);
    vec3 c = mix(vec3(0.05, 0.42, 0.72), vec3(0.62, 0.10, 0.62), far);
    if (lx || ly) {
        emis = c * 0.20;
        // paquetes de datos que corren por las líneas
        float who = lx ? cell.x : cell.y + 300.0;
        float along = lx ? q.y : q.x;
        float sp = 60.0 + 90.0 * hash(vec2(who, 4.0));
        float dir = hash(vec2(who, 6.0)) > 0.5 ? 1.0 : -1.0;
        float u = fract(along / 272.0 * 1.0 + dir * time * sp / 272.0 + hash(vec2(who, 9.0)));
        if (hash(vec2(who, 2.0)) > 0.55) emis += c * 2.2 * smoothstep(0.90, 1.0, dir > 0.0 ? 1.0 - u : u);
    }
    if (lx && ly) emis = c * 0.9;
    float h = hash(cell + 13.0);
    if (h > 0.965 && f.x > 3.0 && f.x < 14.0 && f.y > 3.0 && f.y < 14.0) {
        bool ring = f.x < 5.0 || f.x > 12.0 || f.y < 5.0 || f.y > 12.0;
        emis = c * (ring ? 0.5 : 0.08 + 0.10 * sin(time * 3.0 + h * 90.0));
    }
}

"#,
    alt_front_glsl!(),
    r#"
    if (alt < 10.5) ter_sea(q, ip, alb, n, emis);
    else if (alt < 11.5) ter_city(q, ip, alb, n, emis);
    else if (alt < 12.5) ter_eden(q, ip, alb, n, emis);
    else if (alt < 13.5) ter_war(q, ip, alb, n, emis);
    else if (alt < 14.5) ter_night(q, ip, alb, n, emis);
    else if (alt < 15.5) ter_dino(q, ip, alb, n, emis);
    else if (alt < 16.5) ter_throne(q, ip, alb, n, emis);
    else if (alt < 17.5) ter_still(q, ip, alb, n, emis);
    else ter_grid(q, ip, alb, n, emis);
"#,
    lit_glsl!(),
    alt_tail_glsl!()
);

pub fn alt_uniforms() -> Vec<UniformDesc> {
    use UniformType::*;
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
        UniformDesc::new("bstyle", Float1),
        UniformDesc::new("heat", Float1),
        UniformDesc::new("tint", Float3),
        UniformDesc::new("alt", Float1),
        UniformDesc::new("front", Float4),
        UniformDesc::new("mood", Float4),
        UniformDesc::new("mood2", Float4),
        UniformDesc::new("room", Float2),
    ]
}

/// El material de este suelo (el alfa deja que el borde del frente alumbre el otro mundo).
pub fn alt_material(blend: PipelineParams) -> Material {
    make_material(ALT_FRAG, alt_uniforms(), &["LightMap", "Noise", "Cloud"], blend)
}
