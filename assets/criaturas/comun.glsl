#version 100
// Taller de criaturas: lo que comparten todas.
//
// Cada una se dibuja completa en un solo cuadro, píxel por píxel: tubos redondos que se unen entre
// sí, una luz de arriba a la izquierda, rampas de siete tonos y tramado. Como todo sale de una
// cuenta, se mueven sin que ningún píxel se deforme.
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
varying lowp vec4 color;
// el mismo `uv`, que lo podrido corre de lugar por rebanadas (ver `recorte.glsl`)
vec2 here;
// tamaño del cuadro (en píxeles del mundo) y dónde cae el cuerpo adentro
uniform vec2 size;
uniform vec2 org;
uniform float time;
// lo que cada criatura necesite
uniform vec4 p0;
uniform vec4 p1;
uniform vec4 p2;
// cadenas: tentáculos, colas... (x, y, radio, dato)
uniform vec4 pts[28];

float bayer2(vec2 a) { a = floor(a); return fract(a.x * 0.5 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float soft(vec2 p) { vec2 i = floor(p); vec2 f = p - i; f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), f.x), f.y); }
vec2 rot(vec2 v, float a) { float c = cos(a); float s = sin(a); return vec2(v.x * c - v.y * s, v.x * s + v.y * c); }

vec3 h3(float r, float g, float b) { return vec3(r, g, b) / 255.0; }
vec3 pick(float i, vec3 a, vec3 b, vec3 c, vec3 d, vec3 e, vec3 f, vec3 g) {
    return i < 0.5 ? a : i < 1.5 ? b : i < 2.5 ? c : i < 3.5 ? d : i < 4.5 ? e : i < 5.5 ? f : g;
}
vec3 hide(float i) { return pick(i, h3(9.,13.,18.), h3(15.,30.,34.), h3(21.,49.,46.), h3(31.,73.,55.), h3(53.,103.,62.), h3(90.,132.,70.), h3(144.,170.,94.)); }
vec3 rust(float i) { return pick(i, h3(14.,9.,15.), h3(32.,16.,24.), h3(56.,25.,30.), h3(88.,38.,33.), h3(126.,60.,38.), h3(170.,96.,50.), h3(218.,152.,82.)); }
vec3 belly(float i) { return pick(i, h3(24.,18.,20.), h3(56.,40.,38.), h3(94.,70.,54.), h3(126.,101.,72.), h3(158.,133.,93.), h3(186.,164.,119.), h3(212.,196.,150.)); }
vec3 steel(float i) { return pick(i, h3(12.,14.,22.), h3(28.,34.,48.), h3(48.,58.,78.), h3(76.,90.,114.), h3(106.,123.,148.), h3(142.,160.,184.), h3(186.,200.,214.)); }

const vec3 LIT = vec3(-0.46, -0.70, 0.55);

// una pieza redonda entre dos puntos
void limb(vec2 p, vec2 a, vec2 b, float ra, float rb, out float d, out vec3 n, out vec2 st) {
    vec2 ab = b - a;
    float t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    float r = mix(ra, rb, t);
    vec2 v = p - a - ab * t;
    float l = length(v);
    d = l - r;
    vec2 q = v / r;
    float m = min(dot(q, q), 0.98);
    n = vec3(q, sqrt(1.0 - m));
    vec2 dir = normalize(ab);
    st = vec2(t, (dir.x * v.y - dir.y * v.x) / r);
}
void join(inout float d, inout vec3 n, inout float ao, float d2, vec3 n2, float k) {
    float h = clamp(0.5 + 0.5 * (d - d2) / k, 0.0, 1.0);
    float s = h * (1.0 - h);
    d = mix(d, d2, h) - k * s;
    n = normalize(mix(n, n2, h));
    if (min(d2, d) < 2.0) ao = max(ao, 4.0 * s);
}
float tone(vec3 n, float ao, vec2 ip) {
    float l = dot(n, normalize(LIT)) * 0.5 + 0.5;
    return l * l * 6.4 - ao * 0.9;
}
float tint(float t, vec2 ip) { return clamp(floor(t + (bayer4(ip) - 0.5) * 0.62 + 0.5), 1.0, 6.0); }
// el sol, bajo y a la izquierda, dibuja la orilla
vec3 rim(vec3 c, vec3 n, float d) {
    float s = dot(n.xy, vec2(-0.86, 0.42));
    if (s > 0.46 && d > -2.2) return mix(c, h3(255., 150., 64.), d > -1.2 ? 0.92 : 0.45);
    return c;
}
// piel: escamas chicas, costras grandes y arrugas
float skin(vec2 q, float t) {
    vec2 c = vec2(floor(q.x / 4.0 + 0.5 * mod(floor(q.y / 3.0), 2.0)), floor(q.y / 3.0));
    vec2 f = vec2(q.x / 4.0 + 0.5 * mod(c.y, 2.0), q.y / 3.0) - c;
    float o = 0.0;
    if (t > 1.6 && t < 4.6 && hash(c + 7.0) > 0.42) {
        if (f.y > 0.66 && f.x > 0.25) o -= 0.75;
        else if (f.y < 0.34 && f.x > 0.25 && f.x < 0.75) o += 0.55;
    }
    vec2 g = floor(q / 9.0);
    vec2 w = q - g * 9.0 - 2.0 - 5.0 * vec2(hash(g + 1.0), hash(g + 5.0));
    if (hash(g + 21.0) > 0.58) {
        float l = length(w);
        if (l < 2.1) o = w.y < 0.0 ? 1.5 : 0.4;
        else if (l < 3.2 && w.y > 0.0) o = -1.7;
    }
    return o;
}
// una turbina: x a lo largo, y a lo ancho
void jet(vec2 q, float L, float R, float t, float far, vec2 ip, inout vec4 o) {
    float w = R + (q.x > L - 6.0 ? (q.x - L + 6.0) * 0.28 : 0.0) - (q.x < -L + 5.0 ? (-L + 5.0 - q.x) * 0.42 : 0.0);
    if (q.x > L - 1.0) {
        float F = 25.0 + 7.0 * sin(t * 41.0) + 5.0 * sin(t * 27.0 + 1.0);
        float u = (q.x - L) / F;
        if (u < 1.0) {
            float fw = (R + 0.5) * pow(max(1.0 - u, 0.0), 0.62) * (0.90 + 0.16 * sin(q.x * 0.9 - t * 60.0));
            float v = abs(q.y) / max(fw, 0.5);
            if (v < 1.0) {
                float k = (1.0 - v) * 1.25 + (1.0 - u) * 0.75 + (bayer4(ip) - 0.5) * 0.28;
                vec3 c = k > 1.35 ? h3(255., 250., 214.) : k > 1.02 ? h3(255., 214., 92.) : k > 0.66 ? h3(252., 134., 38.) : h3(196., 50., 34.);
                o = vec4(c, 1.0);
            }
        }
    }
    if (abs(q.x) < L && abs(q.y) < w) {
        float y = q.y / w;
        vec3 n = vec3(0.0, y, sqrt(max(0.0, 1.0 - y * y)));
        float k = tone(n, 0.0, ip) - far * 1.4;
        float m = q.x + L;
        if (abs(m - 10.0) < 0.6 || abs(m - 2.0 * L + 7.0) < 0.6) k -= 1.8;
        else if (abs(m - 11.0) < 0.6 || abs(m - 2.0 * L + 6.0) < 0.6) k += 0.7;
        if (abs(q.x) < 3.0 && abs(q.y + 1.5) < 2.2) k = abs(q.x) < 2.0 && abs(q.y + 1.5) < 1.2 ? 1.0 : k - 1.0;
        vec3 c = steel(tint(k, ip));
        if (q.x > L - 6.0) c = mix(c, rust(tint(k + 0.6, ip)), 0.75);
        if (abs(m - 14.0) < 1.6) c = pick(tint(k, ip), h3(60.,24.,10.), h3(90.,40.,14.), h3(140.,72.,18.), h3(190.,110.,24.), h3(226.,150.,38.), h3(250.,196.,70.), h3(255.,232.,140.));
        if (m < 3.0) c = m < 1.4 ? steel(5.0) : steel(1.0 + mod(floor(q.y * 0.5 + t * 30.0), 2.0));
        if (w - abs(q.y) < 1.05 || L - abs(q.x) < 1.05) c = steel(0.0);
        o = vec4(c, 1.0);
    }
}
