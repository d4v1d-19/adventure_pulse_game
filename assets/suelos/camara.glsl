// La cámara del Corazón: una arteria del tamaño de una catedral.
//
// mood: latido (0..1), si el jefe ya está aquí (0..1), tiempo al revés (0..1), silencio (0..1)
float fold(float x, float k) {
    return 20.0 + 15.0 * soft(vec2(x / 83.0, 3.0 + k)) + 11.0 * abs(sin(x / 37.0 + 3.0 * soft(vec2(x / 120.0, 9.0 + k)))) + 3.0 * soft(vec2(x / 6.0, 21.0 + k));
}
void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    float t = time;
    float X = scroll;
    float H = room.y;
    float beat = mood.x;
    float quiet = mood.w;
    float e = ip.y / H;
    // ── el fondo: bruma de sangre con luz al final ──
    vec2 far = vec2(room.x * 0.80, H * 0.50);
    vec2 v = ip + 0.5 - far;
    float r = length(v * vec2(0.62, 1.0));
    float mist = cloud(vec2((ip.x + X * 0.12) / 88.0 - t * 0.05, ip.y / 44.0)) * 0.6 + cloud(vec2((ip.x + X * 0.2) / 31.0 + 9.0, ip.y / 23.0 + t * 0.06)) * 0.4;
    vec3 c = mix(vec3(0.045, 0.010, 0.050), vec3(0.200, 0.022, 0.066), smoothstep(0.25, 0.80, mist));
    float halo = exp(-r / (H * 0.42));
    c += vec3(0.62, 0.075, 0.120) * halo * (0.55 + 0.55 * beat) * (1.0 - 0.45 * mood.y);
    // ondas: cada latido empuja la niebla
    float wv = fract(r / 170.0 - t * 0.62);
    c += vec3(0.50, 0.060, 0.120) * smoothstep(0.86, 1.0, wv) * (1.0 - smoothstep(0.0, H * 1.5, r)) * 0.32;
    c = floor(c * 22.0 + bayer4(ip)) / 22.0;
    // ── costillas: arcos de músculo que se repiten hasta el fondo ──
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float k = 0.22 + 0.17 * fi;
        float cell = 152.0 + 34.0 * fi;
        float x = ip.x + X * k;
        float id = floor(x / cell);
        float bend = 30.0 * (1.0 - pow(abs(e - 0.5) * 2.0, 2.0)) * (0.6 + 0.2 * fi);
        float m = mod(x, cell) - cell * 0.5 + bend + 5.0 * (soft(vec2(ip.y / 17.0, id + fi * 7.0)) - 0.5);
        float w = (6.0 + 3.6 * fi) * (0.75 + 1.05 * pow(abs(e - 0.5) * 2.0, 2.2)) * (1.0 + 0.05 * beat);
        if (abs(m) < w) {
            float u = m / w;
            float li = 0.74 - 0.60 * u - 0.5 * u * u + 0.42 * (soft(vec2(ip.y / 5.0, u * 3.0 + id * 3.0)) - 0.5);
            float dim = 0.42 + 0.25 * fi;
            vec3 a = mix(vec3(0.095, 0.014, 0.055), vec3(0.46, 0.070, 0.105), clamp(floor(li * 5.0 + bayer4(ip)) / 5.0, 0.0, 1.0)) * dim;
            // por el lomo de cada costilla sube una vena
            float vein = abs(u + 0.22 + 0.16 * sin(ip.y / 11.0 + id));
            float go = fract(ip.y / 74.0 * (mod(id, 2.0) < 0.5 ? 1.0 : -1.0) + t * 0.75 + id * 0.37);
            if (vein < 0.13) a = mix(vec3(0.12, 0.30, 0.52), vec3(0.42, 0.95, 1.0), smoothstep(0.55, 1.0, go)) * (0.32 + 0.34 * fi) * (1.0 - 0.8 * quiet);
            if (abs(u) > 1.0 - 1.2 / w) a *= 0.28;
            c = a;
        }
    }
    // ── glóbulos: discos que ruedan en tres planos ──
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float sz = 34.0 + 25.0 * fi;
        vec2 g = vec2(ip.x + X * (0.34 + 0.30 * fi) + t * (13.0 + 11.0 * fi), ip.y + 6.0 * sin(t * 0.7 + fi * 2.0)) / sz;
        vec2 id = floor(g);
        if (hash(id + 3.0 + fi * 11.0) < 0.70 - 0.05 * fi) continue;
        vec2 f = (fract(g) - 0.32 - 0.36 * vec2(hash(id + 1.0), hash(id + 2.0))) * sz;
        float a = hash(id + 5.0) * 6.28 + t * (0.4 + 0.5 * hash(id + 6.0));
        float tilt = 0.45 + 0.50 * abs(sin(t * 0.6 + hash(id + 7.0) * 9.0));
        f = vec2(f.x * cos(a) - f.y * sin(a), f.x * sin(a) + f.y * cos(a));
        f.y /= tilt;
        float rr = (4.2 + 3.4 * fi) * (0.85 + 0.3 * hash(id + 8.0));
        float l = length(f) / rr;
        if (l < 1.0) {
            // abultado en la orilla, hundido en el centro
            float ring = 1.0 - abs(l - 0.66) * 2.4;
            float li = 0.42 + 0.42 * ring - 0.34 * (f.x * cos(-a) - f.y * sin(-a) + f.y) / rr * 0.6;
            bool mine = hash(id + 9.0) > 0.86;
            vec3 a0 = mine ? mix(vec3(0.03, 0.14, 0.32), vec3(0.42, 0.95, 1.0), clamp(li, 0.0, 1.0)) : mix(vec3(0.17, 0.010, 0.045), vec3(0.94, 0.20, 0.19), clamp(floor(li * 6.0 + bayer4(ip)) / 6.0, 0.0, 1.0));
            a0 = mix(a0, vec3(dot(a0, vec3(0.4, 0.4, 0.2))) * vec3(0.9, 0.30, 0.42), 0.62 * mood.y);
            c = a0 * (0.40 + 0.24 * fi) * (1.0 - 0.45 * mood.y) * (l > 1.0 - 1.1 / rr ? 0.35 : 1.0);
        }
    }
    // ── las paredes ──
    float sq = 1.0 + 0.10 * beat;
    float dT = fold(ip.x + X, 0.0) * sq - ip.y;
    float dB = ip.y - (H - fold(ip.x + X, 50.0) * sq);
    float dw = max(dT, dB);
    if (dw > 0.0) {
        vec2 g = vec2(ip.x + X, dT > dB ? ip.y : ip.y + 97.0);
        float fib = soft(vec2(g.x / 23.0, dw / 3.2)) * 0.6 + soft(vec2(g.x / 9.0, dw / 1.7 + 30.0)) * 0.4;
        float li = 0.80 - 0.017 * dw + (fib - 0.5) * 1.0;
        c = mix(vec3(0.085, 0.012, 0.052), vec3(0.66, 0.120, 0.135), clamp(floor(li * 6.0 + bayer4(ip)) / 6.0, 0.0, 1.0));
        // nervios de luz: el latido corre por la pared
        float nv = abs(dw - 11.0 - 5.0 * sin(g.x / 29.0) - 3.0 * soft(vec2(g.x / 8.0, 70.0)));
        float go = fract(g.x / 230.0 + t * 0.62);
        if (nv < 1.3) c = mix(vec3(0.10, 0.26, 0.46), vec3(0.55, 1.0, 1.0), pow(go, 5.0)) * (1.0 - 0.75 * quiet);
        else if (nv < 5.0) c += vec3(0.05, 0.30, 0.38) * pow(go, 5.0) * (1.0 - nv / 5.0) * (1.0 - quiet);
        // placas de metal que lo mantienen entero
        float cell = floor(g.x / 58.0);
        float mx = mod(g.x, 58.0);
        if (hash(vec2(cell, dT > dB ? 4.0 : 8.0)) > 0.50 && mx > 6.0 && mx < 46.0 && dw > 3.0) {
            float li2 = 0.66 - 0.024 * dw + (mx < 8.0 ? 0.32 : mx > 44.0 ? -0.34 : 0.0) + 0.12 * (hash(floor(g / 2.0)) - 0.5);
            c = mix(vec3(0.085, 0.075, 0.130), vec3(0.46, 0.45, 0.58), clamp(floor(li2 * 6.0 + bayer4(ip)) / 6.0, 0.0, 1.0));
            if ((abs(mx - 11.0) < 1.2 || abs(mx - 41.0) < 1.2) && mod(dw, 9.0) < 2.0) c = vec3(0.78, 0.60, 0.32);
            if (abs(mx - 26.0) < 8.0 && dw > 7.0 && dw < 10.0) c = vec3(1.0, 0.24, 0.24) * (0.35 + 0.65 * beat) * (1.0 - quiet);
        }
        if (dw < 1.5) c = vec3(0.98, 0.42, 0.36) * (0.62 + 0.30 * beat);
        else if (dw < 2.8) c *= 0.5;
    }
    // el silencio lo apaga todo
    float g0 = dot(c, vec3(0.34, 0.52, 0.14));
    c = mix(c, vec3(g0) * vec3(0.55, 0.52, 0.66), quiet * 0.92);
    c *= 1.0 + 0.16 * beat * (1.0 - quiet);
    // con el tiempo al revés, la luz también
    c = mix(c, vec3(c.b * 0.9 + 0.02, c.g * 1.1 + 0.02, c.r), mood.z);
    emis = c;
}
