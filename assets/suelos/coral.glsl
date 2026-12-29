// Nebulosa Coral: una nube viva. Se enrosca, tiene relámpagos por dentro, le crecen corales que
// respiran y pasan animales del tamaño de una ciudad.
vec2 curl(vec2 p) { return cloud2(p + vec2(3.1, 7.7)) - 0.5; }

// Una medusa enorme y lejana. Devuelve color (xyz) y cuánto tapa (w).
vec4 jelly(vec2 p, vec2 c, float R, float seed, vec3 a, vec3 b) {
    vec2 v = (p - c) / R;
    if (abs(v.x) > 1.4 || v.y < -1.2 || v.y > 3.4) return vec4(0.0);
    float beat = sin(time * 1.1 + seed);
    float open = 1.0 + 0.13 * beat;
    vec4 o = vec4(0.0);
    // tentáculos
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float x0 = (fi - 3.0) * 0.23 * open;
        float len = 2.0 + 0.9 * hash(vec2(fi, seed));
        float u = (v.y - 0.15) / len;
        if (u < 0.0 || u > 1.0) continue;
        float x = x0 * (1.0 - 0.35 * u) + 0.20 * u * sin(v.y * 3.2 - time * 1.7 + fi * 1.3 + seed) + 0.10 * u * beat;
        float w = (mod(fi, 2.0) < 0.5 ? 0.060 : 0.035) * (1.0 - 0.75 * u);
        float k = abs(v.x - x);
        if (k < w) o = vec4(mix(a, b, u) * (0.9 - 0.45 * u), 0.62 * (1.0 - u * 0.7));
        else if (k < w + 0.035) o = max(o, vec4(b * 0.35, 0.25 * (1.0 - u)));
    }
    // la campana
    vec2 e = vec2(v.x / open, (v.y - 0.10 * beat) / (v.y < 0.0 ? 0.92 - 0.06 * beat : 0.34));
    float r = length(e);
    float hem = 0.06 * abs(sin(v.x * 9.0 / open));
    if (r < 1.0 - (v.y > 0.0 ? hem : 0.0)) {
        float rim = smoothstep(0.62, 1.0, r);
        float rib = abs(fract(v.x / open * 3.4 / sqrt(max(1.05 - e.y * e.y, 0.1)) + 0.5) - 0.5);
        vec3 g = mix(b * 0.42, a, rim) + a * 0.45 * smoothstep(0.10, 0.0, rib) * (1.0 - rim);
        // el corazón que le brilla adentro
        float core = length(vec2(v.x * 1.4, v.y + 0.28));
        g += vec3(1.0, 0.75, 0.65) * exp(-core * core * 16.0) * (0.45 + 0.25 * beat);
        g += a * 0.6 * smoothstep(0.16, 0.05, length(v - vec2(-0.38, -0.52)));
        o = vec4(g, 0.62 + 0.30 * rim);
    }
    return o;
}

// Corales al fondo: columnas que se ramifican, con pólipos encendidos.
float reef(float x, float seed) {
    return 0.50 * soft(vec2(x / 52.0 + seed, 3.0 + seed)) + 0.30 * soft(vec2(x / 19.0 + seed * 3.0, 8.0)) + 0.20 * soft(vec2(x / 7.0, seed));
}

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    vec2 s = ip + vec2(scroll * 0.05, 0.0);
    // ── la nube: se enrosca sobre sí misma ──
    vec2 u = s / 120.0;
    vec2 k1 = curl(u + vec2(time * 0.012, 0.0));
    vec2 k2 = curl(u * 1.9 + k1 * 2.4 + vec2(0.0, -time * 0.018));
    float a = cloud(u * 1.5 + k2 * 1.9 + vec2(time * 0.010, 4.0));
    float b = cloud(u * 3.1 + k1 * 2.6 - k2 * 1.2 + 20.0);
    float thick = smoothstep(0.30, 0.78, a);
    vec3 c = mix(vec3(0.016, 0.016, 0.055), vec3(0.150, 0.045, 0.200), smoothstep(0.25, 0.60, a));
    c = mix(c, vec3(0.52, 0.105, 0.330), smoothstep(0.50, 0.76, a * 0.75 + b * 0.30));
    c = mix(c, vec3(0.95, 0.42, 0.42), smoothstep(0.70, 0.92, a * 0.62 + b * 0.50));
    // por los huecos se ve lo frío de atrás
    float cold = smoothstep(0.56, 0.30, a) * cloud(u * 2.2 + 50.0);
    c += vec3(0.02, 0.20, 0.27) * cold * 1.1;
    // filamentos: las orillas donde se dobla
    float fil = smoothstep(0.055, 0.0, abs(b - 0.5 - 0.12 * (a - 0.5)));
    c += mix(vec3(0.55, 0.20, 0.75), vec3(1.0, 0.55, 0.55), a) * fil * thick * 0.30;
    // ── relámpagos adentro ──
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float rate = 0.31 + 0.07 * fi;
        float tk = floor(time * rate + fi * 0.37);
        float ph = fract(time * rate + fi * 0.37);
        vec2 at = vec2(hash(vec2(tk, 3.0 + fi * 5.0)), hash(vec2(tk, 9.0 + fi * 5.0))) * room;
        float on = exp(-ph * 9.0) * step(0.30, fract(sin(floor(time * 24.0) * 12.9 + fi) * 437.5)) + 0.5 * exp(-ph * 14.0);
        vec2 v = ip - at;
        float glow = exp(-dot(v, v) / 3400.0);
        c += vec3(0.75, 0.55, 1.0) * on * glow * (0.20 + 1.5 * thick * b);
        // el rayo mismo, enredado en la nube
        float y = v.y + 9.0 * (soft(vec2(v.x / 9.0, tk + fi)) - 0.5) + 22.0 * (soft(vec2(v.x / 31.0, tk + 7.0)) - 0.5);
        if (abs(v.x) < 46.0 && abs(y) < 1.1) c += vec3(0.95, 0.85, 1.0) * on * (1.0 - abs(v.x) / 46.0);
    }
    c = floor(c * 19.0 + bayer4(ip)) / 19.0;
    c += vec3(0.85, 0.90, 1.0) * star(s + 700.0, 0.06, ip) * smoothstep(0.55, 0.30, a);
    // ── animales de paso ──
    float w = room.x + 360.0;
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float x = room.x + 180.0 - mod(time * (5.0 + 3.0 * fi) + scroll * (0.07 + 0.05 * fi) + fi * 260.0 + 90.0, w);
        float R = room.y * (0.17 + 0.05 * fi);
        vec2 at = vec2(x, room.y * (0.26 + 0.19 * mod(fi * 1.7, 2.0)) + 10.0 * sin(time * 0.6 + fi * 2.0) - 4.0 * sin(time * 1.1 + fi * 2.1));
        vec4 j = jelly(ip + 0.5, at, R, fi * 2.1, i == 1 ? vec3(0.30, 0.78, 0.88) : vec3(0.98, 0.48, 0.66), i == 1 ? vec3(0.16, 0.30, 0.66) : vec3(0.46, 0.16, 0.56));
        float dim = 0.50 + 0.16 * fi;
        c = mix(c, floor(j.xyz * dim * 15.0 + bayer4(ip)) / 15.0, j.w * (0.72 + 0.09 * fi));
    }
    // ── arrecifes: el de atrás en sombra, el de adelante encendido ──
    float up = room.y - ip.y;
    for (int i = 0; i < 2; i++) {
        float fi = float(i);
        float x = ip.x + scroll * (0.22 + 0.30 * fi) + 900.0 * fi;
        float sway = (1.5 + 2.0 * fi) * sin(time * 0.9 + x * 0.02);
        for (int side = 0; side < 2; side++) {
            float y = side == 0 ? up : ip.y + 12.0;
            if (y > room.y * 0.60) continue;
            float hgt = (room.y * (0.32 - 0.06 * fi)) * pow(reef(x + sway * y * 0.05, 4.0 + fi * 9.0 + float(side) * 21.0), 2.2) * 2.1 - (side == 0 ? 0.0 : 12.0);
            // ramas: dedos que salen de la masa
            float fx = x + sway * y * 0.05;
            float cell = floor(fx / 9.0);
            float f = abs(fract(fx / 9.0) - 0.5) * 9.0;
            float finger = hgt + 13.0 * hash(vec2(cell, 5.0 + fi)) * step(0.35, hash(vec2(cell, 17.0 + fi)));
            bool body = y < hgt;
            bool arm = y < finger && f < 2.3 - 0.8 * (y - hgt) / 13.0;
            if (body || arm) {
                float t = y / max(finger, 1.0);
                vec3 g = i == 0 ? mix(vec3(0.045, 0.012, 0.085), vec3(0.16, 0.035, 0.19), t) : mix(vec3(0.030, 0.008, 0.055), vec3(0.24, 0.045, 0.20), t * t);
                if (body && hgt - y < 1.6) g += vec3(0.40, 0.10, 0.26) * (0.4 + 0.5 * fi);
                if (arm && !body && f > 1.0) g += vec3(0.22, 0.05, 0.16);
                // pólipos
                if (arm && finger - y < 2.4) {
                    float pu = 0.45 + 0.55 * sin(time * 2.3 + cell * 1.9);
                    g = mix(vec3(0.55, 0.20, 0.42), mix(vec3(1.0, 0.62, 0.52), vec3(0.45, 0.95, 0.90), step(0.7, hash(vec2(cell, 2.0)))), 0.35 + 0.65 * pu) * (0.5 + 0.45 * fi);
                }
                float dot2 = hash(floor(vec2(fx, y) / 2.0) + 40.0 * fi);
                if (body && dot2 > 0.975) g += vec3(0.95, 0.45, 0.60) * (0.25 + 0.45 * sin(time * 1.7 + dot2 * 900.0) * sin(time * 1.7 + dot2 * 900.0)) * (0.5 + 0.5 * fi);
                c = floor(g * 20.0 + bayer4(ip)) / 20.0;
            }
        }
    }
    // ── plancton que sube ──
    vec2 pl = vec2(ip.x + scroll * 0.55 + 7.0 * sin(time * 0.8 + ip.y * 0.05), ip.y + time * 9.0);
    vec2 id = floor(pl / 22.0);
    vec2 o = pl - id * 22.0 - 3.0 - 16.0 * vec2(hash(id + 2.0), hash(id + 6.0));
    float ph = hash(id + 13.0);
    if (ph > 0.60) {
        float l = length(o);
        float g = 0.5 + 0.5 * sin(time * 2.4 + ph * 60.0);
        vec3 t = ph > 0.86 ? vec3(0.45, 1.0, 0.92) : vec3(1.0, 0.66, 0.78);
        c += t * (l < 0.9 ? 0.75 * g : 0.10 * g * exp(-l / 2.6));
    }
    emis = c;
}
