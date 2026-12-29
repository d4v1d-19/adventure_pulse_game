// Restos de algo enorme: una pieza de una nave que alguna vez fue de alguien, medio dormida.
//
// p0: forma (0 domo, 1 púa, 2 blindaje, 3 cañón, 4 hangar, 5 viga), radio, ángulo, semilla
// p1: color del lugar (rgb), largo de la viga
vec3 chapa(float i) { return pick(i, h3(16.,14.,20.), h3(40.,36.,44.), h3(70.,65.,74.), h3(108.,101.,110.), h3(150.,143.,148.), h3(196.,190.,190.), h3(238.,234.,228.)); }

float caja(vec2 q, vec2 h, float r) { vec2 e = abs(q) - h + r; return length(max(e, 0.0)) + min(max(e.x, e.y), 0.0) - r; }

// contorno de cada pieza, en su propio marco
float forma(vec2 q) {
    float k = p0.x; float R = p0.y;
    if (k < 0.5) return length(q) - R;
    if (k < 1.5) {
        float u = clamp((q.x + R) / (2.7 * R), 0.0, 1.0);
        return max(abs(q.y) - R * 0.84 * (1.0 - u) * (0.75 + 0.5 * sin(u * 2.6)) , max(-R - q.x, q.x - 1.7 * R)) * 0.8;
    }
    if (k < 2.5) {
        vec2 a = abs(q);
        return max(max(a.x, a.y) - R, (a.x + a.y) * 0.7071 - R * 1.06);
    }
    if (k < 3.5) {
        float base = length(q) - R * 0.86;
        float gun = caja(q - vec2(R * 0.95, 0.0), vec2(R * 1.05, R * 0.34), 3.0);
        float boca = caja(q - vec2(R * 1.92, 0.0), vec2(R * 0.17, R * 0.46), 3.0);
        return min(base, min(gun, boca));
    }
    if (k < 4.5) return caja(q, vec2(R * 1.05, R * 0.84), R * 0.22);
    return max(abs(q.y) - R, max(-q.x, q.x - p1.w));
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float R = p0.y;
    float an = p0.z;
    float seed = p0.w;
    float k0 = p0.x;
    float t = time;
    vec2 q = rot(p, -an);
    float d = forma(q);
    vec3 lugar = p1.rgb;
    if (d > 0.0) {
        // sombra ancha: está más baja que tú, pero más alta que el suelo
        float s = forma(rot(p - vec2(9.0, 13.0), -an));
        if (s > 0.0) discard;
        gl_FragColor = vec4(0.015, 0.008, 0.03, s > -3.0 ? 0.26 : 0.46);
        return;
    }
    // hacia dónde mira la superficie: el borde se redondea y adentro casi es plana
    vec2 e = vec2(1.0, 0.0);
    vec2 g = vec2(forma(q + e.xy) - d, forma(q + e.yx) - d);
    g = length(g) > 0.01 ? normalize(g) : vec2(0.0);
    float l = length(q);
    float round = k0 < 0.5 ? smoothstep(0.0, 1.0, l / R) : smoothstep(R * 0.55, 0.0, -d);
    vec2 g0 = k0 < 0.5 ? q / max(l, 0.1) : g;
    float lift = 0.0;
    float dark = 0.0;
    // ── cada pieza con sus escalones ──
    vec2 cell; vec2 f; float gap = 0.0;
    if (k0 < 0.5) {
        // anillos y gajos
        float a = atan(q.y, q.x);
        float ring = l / R;
        float band = ring > 0.84 ? 3.0 : ring > 0.60 ? 2.0 : ring > 0.34 ? 1.0 : 0.0;
        float cnt = band > 2.5 ? 22.0 : band > 1.5 ? 14.0 : band > 0.5 ? 9.0 : 1.0;
        float s = (a / 6.2832 + 0.5) * cnt + hash(vec2(band, seed)) * 7.0;
        cell = vec2(floor(s), band);
        float wide = 6.2832 / cnt * l;
        f = vec2(fract(s) * wide, 0.0);
        float edge = min(f.x, wide - f.x);
        float re = band > 2.5 ? min(ring - 0.84, 1.0 - ring) : band > 1.5 ? min(ring - 0.60, 0.84 - ring) : band > 0.5 ? min(ring - 0.34, 0.60 - ring) : 0.34 - ring;
        gap = min(edge, re * R);
        if (band > 2.5) { lift = 0.8; round = 0.55 + (ring - 0.92) * 5.0; }
        else if (band > 1.5) round = 0.42;
        else round = 0.20;
        if (band < 0.5) {
            // el ojo apagado
            float h = l / (R * 0.34);
            float beat = 0.5 + 0.5 * sin(t * 0.7 + seed * 9.0);
            vec3 c = chapa(tint(h > 0.80 ? 3.4 + 2.6 * dot(q / max(l, 0.1), rot(vec2(-0.5, -0.8), -an)) : 0.6, ip));
            if (h < 0.72) c = mix(chapa(0.0), h3(120., 12., 30.), (0.72 - h) * beat);
            if (h < 0.72 && abs(q.y - 0.34 * q.x - 2.0 * sin(q.x * 0.35)) < 0.8) c = chapa(3.0);
            gl_FragColor = vec4(c * (h < 0.72 ? vec3(1.0) : lugar), 1.0);
            return;
        }
    } else {
        // placas en hilera, trabadas
        vec2 sz = k0 > 4.5 ? vec2(16.0, 99.0) : vec2(max(R * 0.44, 13.0), max(R * 0.36, 11.0));
        vec2 w = q + vec2(400.0) + vec2(0.5 * sz.x * mod(floor((q.y + 400.0) / sz.y), 2.0), 0.0);
        cell = floor(w / sz);
        f = w - cell * sz;
        gap = min(min(f.x, sz.x - f.x), min(f.y, sz.y - f.y));
        gap = min(gap, -d - (k0 > 4.5 ? 0.0 : 5.0));
        if (-d < 5.0) lift = 0.7;
    }
    vec3 n = normalize(vec3(g0 * round, 0.72));
    vec2 nw = rot(n.xy, an);
    float k = tone(vec3(nw, n.z), 0.0, ip) * 0.82 + lift + (hash(cell + seed) - 0.5) * 0.9;
    // óxido que escurre hacia abajo, y polvo encima
    float grime = soft(vec2(p.x * 0.16, p.y * 0.045) + seed * 13.0) * 0.6 + soft(p * 0.11 + seed * 5.0) * 0.4;
    vec3 c = chapa(tint(k - (grime > 0.60 ? 0.9 : 0.0), ip));
    if (grime > 0.66) c = mix(c, rust(tint(k + 0.4, ip)), 0.62);
    // uniones, remaches y pestañas
    if (gap < 1.0) c = chapa(tint(k - 2.4, ip));
    else if (gap < 2.0) c = chapa(tint(k + 1.0, ip));
    else if (gap < 4.6 && gap > 3.0 && mod(floor(f.x + f.y * 1.7), 6.0) < 1.5) c = chapa(tint(k + 1.6, ip));
    // placas que ya no están: costillas y, muy adentro, algo tibio
    if (hash(cell + seed * 3.0 + 5.0) < (k0 > 4.5 ? 0.0 : 0.17) && gap > 1.6 + 2.4 * hash(floor(p / 2.0))) {
        vec2 r = floor(q + 200.0);
        float rib = mod(r.x + r.y, 9.0);
        float warm = soft(q * 0.08 + vec2(t * 0.20, seed)) * (0.5 + 0.5 * sin(t * 0.8 + cell.x));
        c = rib < 2.0 ? chapa(tint(1.9 - 0.1 * rib, ip)) : mix(chapa(0.0), h3(150., 34., 26.), clamp(warm * 1.5 - 0.35, 0.0, 0.8));
    }
    if (k0 > 3.5 && k0 < 4.5) {
        // las puertas del hangar
        vec2 b = q - vec2(0.0, 0.0);
        float bay = caja(b, vec2(R * 0.66, R * 0.40), 4.0);
        if (bay < 0.0) c = bay > -2.4 ? h3(170., 124., 42.) * (mod(floor(b.x + b.y + 200.0), 8.0) < 4.0 ? 1.0 : 0.22) : chapa(tint(0.9 - 0.5 * sin(b.x * 0.8), ip)) * 0.6;
    }
    if (k0 > 4.5) {
        // celosía
        float z = abs(mod(q.x + (mod(floor(q.x / 16.0), 2.0) < 1.0 ? q.y : -q.y) * 16.0 / (2.0 * R), 16.0) - 8.0);
        if (z > 1.6 && abs(q.y) < R - 2.6) discard;
        c = chapa(tint(2.4 - 0.16 * rot(q, an).y / max(R, 1.0) * 6.0, ip));
    }
    if (k0 > 0.5 && k0 < 1.5 && q.x > R * 1.05) c = chapa(tint(k + 1.2, ip));
    // luces que todavía parpadean
    vec2 lc = floor(p / 23.0);
    vec2 lf = p - lc * 23.0 - 4.0 - 15.0 * vec2(hash(lc + seed), hash(lc + seed + 7.0));
    if (k0 < 4.5 && hash(lc + 17.0 + seed) > 0.80 && max(abs(lf.x), abs(lf.y)) < 1.6) {
        float on = step(fract(t * (0.35 + 0.5 * hash(lc)) + hash(lc + 3.0)), 0.2);
        gl_FragColor = vec4(mix(chapa(1.0) * lugar, h3(255., 70., 60.), on), 1.0);
        return;
    }
    if (d > -1.3) c = chapa(0.0);
    else if (d > -2.6 && dot(nw, vec2(-0.5, -0.8)) > 0.2) c = chapa(6.0);
    gl_FragColor = vec4(c * lugar, 1.0);
}
