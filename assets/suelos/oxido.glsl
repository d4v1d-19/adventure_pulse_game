// Cinturón de Óxido: el borde de un gigante con anillos. Todo gira: las bandas, la mancha, los
// anillos y cada roca.
vec2 turn(vec2 v, float a) { float c = cos(a); float s = sin(a); return vec2(v.x * c - v.y * s, v.x * s + v.y * c); }
vec3 gas(float t) {
    vec3 a = vec3(0.075, 0.025, 0.060);
    vec3 b = vec3(0.30, 0.085, 0.085);
    vec3 c = vec3(0.58, 0.235, 0.115);
    vec3 d = vec3(0.77, 0.49, 0.27);
    vec3 e = vec3(0.90, 0.75, 0.55);
    return t < 0.25 ? mix(a, b, t * 4.0) : t < 0.5 ? mix(b, c, t * 4.0 - 1.0) : t < 0.75 ? mix(c, d, t * 4.0 - 2.0) : mix(d, e, t * 4.0 - 3.0);
}

// Una capa de rocas: cada celda tiene la suya, gira a su ritmo y trae cráteres. Devuelve el tono
// (x), la normal (yz) y si hay roca (w).
vec4 rocks(vec2 p, float cell, float dens, float seed, float big) {
    vec2 id = floor(p / cell);
    float h = hash(id + seed);
    if (h > dens) return vec4(0.0);
    float h2 = hash(id + seed + 31.0);
    float h3 = hash(id + seed + 57.0);
    float R = cell * big * (0.35 + 0.65 * h2 * h2);
    vec2 c = (id + 0.5) * cell + (vec2(h3, hash(id + seed + 83.0)) - 0.5) * (cell - 2.3 * R);
    vec2 v = floor(p) + 0.5 - c;
    float l = length(v);
    if (l > R * 1.25) return vec4(0.0);
    float spin = time * (0.16 + 0.35 * h3) * (h2 > 0.5 ? 1.0 : -1.0) + h * 40.0;
    float a = atan(v.y, v.x) - spin;
    float edge = R * (0.92 + 0.12 * sin(a * 2.0 + h * 30.0) + 0.08 * sin(a * 3.0 + h2 * 20.0) + 0.05 * sin(a * 7.0 + h3 * 9.0));
    if (l > edge) return vec4(0.0);
    vec2 u = v / edge;
    float tone = 0.62;
    // caras planas: la roca está picada, no es una bola
    float face = floor(a * 1.45) / 1.45 + 0.35;
    vec2 m = mix(u, vec2(cos(face + spin), sin(face + spin)) * (0.35 + 0.65 * length(u)), 0.62);
    tone *= 0.86 + 0.28 * hash(vec2(floor(a * 1.45), floor(l / edge * 2.2)) + id);
    vec2 g = turn(v, -spin) / edge;
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        vec2 k = vec2(hash(id + seed + fi * 7.0 + 3.0), hash(id + seed + fi * 11.0 + 5.0)) * 1.3 - 0.65;
        float kr = 0.16 + 0.16 * hash(id + fi + seed);
        float kd = length(g - k) / kr;
        if (kd < 1.0) { tone *= 0.66; m -= turn((g - k) / kr, spin) * 0.6; }
        else if (kd < 1.35) tone *= 1.12;
    }
    if (l > edge - 1.2) tone *= 0.35;
    return vec4(tone * (0.92 + 0.12 * hash(floor(g * edge / 2.0) + seed)), m, 1.0);
}

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    vec2 s = ip + vec2(scroll * 0.03, 0.0);
    vec3 sun = normalize(vec3(-0.62, -0.52, 0.58));
    // ── el cielo, con polvo de óxido ──
    vec3 c = vec3(0.016, 0.012, 0.032);
    float neb = cloud(s / 96.0 + vec2(0.0, time * 0.006));
    float neb2 = cloud(s / 47.0 + vec2(40.0, -time * 0.004));
    c += vec3(0.20, 0.060, 0.070) * smoothstep(0.44, 0.86, neb) * (0.5 + 0.9 * neb2);
    c += vec3(0.05, 0.03, 0.10) * smoothstep(0.50, 0.80, neb2);
    c = floor(c * 26.0 + bayer4(ip)) / 26.0;
    c += vec3(0.95, 0.86, 0.78) * star(s + 300.0, 0.06, ip) * (1.0 - smoothstep(0.55, 0.8, neb));
    // ── el gigante ──
    vec2 at = vec2(room.x * 0.70, room.y * 0.80);
    float R = room.y * 0.60;
    vec2 w = turn((ip + 0.5 - at) / R, 0.36);
    float d = length(w);
    vec2 ls = turn(sun.xy, 0.36);
    if (d < 1.0) {
        float z = sqrt(1.0 - d * d);
        vec3 P = vec3(w.x, w.y * 0.99 - z * 0.13, w.y * 0.13 + z * 0.99);
        float lon = atan(P.x, P.z) + time * 0.030;
        float lat = P.y;
        float go = lon * 3.0;
        float t1 = cloud(vec2(go * 1.5 + 9.0, lat * 11.0 + 20.0 + time * 0.05));
        float t2 = cloud(vec2(go * 4.2 + 30.0 + t1 * 2.4 - time * 0.12, lat * 30.0 + 11.0 + t1 * 4.0));
        float tone = 0.50 + 0.27 * sin(lat * 21.0 + (t1 - 0.5) * 7.0) + 0.40 * (t2 - 0.5);
        tone = mix(tone, 0.26, smoothstep(0.70, 0.95, abs(lat)));
        // la gran mancha: un remolino que no para
        vec2 sp = vec2(mod(lon - 0.9 + 3.14159, 6.28318) - 3.14159, lat - 0.02) / vec2(0.40, 0.165);
        float sr = length(sp);
        if (sr < 1.35) {
            float an = atan(sp.y, sp.x) + 5.5 * (1.0 - sr) - time * 0.7;
            float eye = 0.56 + 0.20 * sin(an * 2.0 + sr * 15.0) + 0.30 * (t2 - 0.5);
            tone = mix(eye, tone, smoothstep(0.92, 1.3, sr));
            if (sr < 0.95) tone = mix(tone, tone * 0.55 + 0.12, 0.55);
        }
        vec3 g = gas(clamp(tone, 0.0, 1.0));
        float li = dot(vec3(w, z), normalize(vec3(ls, sun.z)));
        float day = smoothstep(-0.10, 0.75, li);
        // la sombra del anillo cruza el planeta
        float sh = length(vec2(w.x + 0.10, (w.y + 0.13) / 0.215));
        float shade = smoothstep(1.30, 1.40, sh) * smoothstep(2.62, 2.45, sh) * step(0.0, w.y + 0.13) * (0.6 + 0.4 * soft(vec2(sh * 30.0, 2.0)));
        day *= 1.0 - 0.62 * shade;
        g *= 0.05 + 0.86 * day;
        // relámpagos del lado de la noche
        float tk = floor(time * 1.6);
        vec2 bolt = vec2(0.28 + 0.55 * hash(vec2(tk, 3.0)), -0.1 + 0.7 * hash(vec2(tk, 8.0)));
        float fl = exp(-dot(w - bolt, w - bolt) * 60.0) * step(0.55, hash(vec2(tk, 1.0))) * step(0.4, fract(time * 11.0)) * (1.0 - fract(time * 1.6));
        g += vec3(0.75, 0.62, 1.0) * fl * (0.4 + t2) * (1.0 - day);
        g += vec3(1.0, 0.50, 0.26) * pow(1.0 - z, 3.0) * (0.10 + 0.55 * day);
        c = floor(g * 15.0 + bayer4(ip)) / 15.0;
    } else {
        c += vec3(0.95, 0.42, 0.20) * 0.24 * exp(-(d - 1.0) * 16.0) * smoothstep(-0.9, 0.6, dot(normalize(w), ls));
    }
    // ── los anillos: por atrás y por delante ──
    vec2 e = vec2(w.x, w.y / 0.215);
    float r = length(e);
    if (r > 1.28 && r < 2.70 && (w.y > 0.0 || d > 1.0)) {
        float k = (r - 1.28) / 1.42;
        float fine = soft(vec2(k * 74.0, 5.0)) * 0.6 + soft(vec2(k * 21.0, 9.0)) * 0.6;
        float a = smoothstep(0.0, 0.04, k) * smoothstep(1.0, 0.86, k) * smoothstep(0.22, 0.62, fine);
        a *= 1.0 - 0.92 * smoothstep(0.030, 0.012, abs(k - 0.56));
        // las piedritas que lo forman, dando vueltas
        float an = atan(e.y, e.x) + time * 0.10 / (0.6 + k);
        float grit = hash(floor(vec2(an * 150.0, k * 90.0)));
        vec3 g = mix(vec3(0.34, 0.17, 0.14), vec3(1.0, 0.82, 0.60), fine * 0.9) * (0.72 + 0.5 * grit);
        if (grit > 0.985) g = vec3(1.0, 0.92, 0.78);
        // la sombra del planeta sobre el anillo
        vec2 away = -normalize(ls);
        float side = dot(w, away);
        float off = abs(dot(w, vec2(-away.y, away.x)));
        float dark = smoothstep(1.04, 0.92, off) * step(0.0, side);
        g *= (d < 1.0 ? 0.80 : 0.62) * (1.0 - 0.86 * dark);
        c = mix(c, floor(g * 14.0 + bayer4(ip)) / 14.0, step(bayer4(ip) * 0.9, a));
    }
    // ── el cinturón, a tres distancias ──
    vec4 f = rocks(ip + vec2(scroll * 0.10, 0.0), 30.0, 0.55, 3.0, 0.30);
    if (f.w > 0.5) {
        float li = max(dot(normalize(vec3(f.yz, 0.6)), sun), 0.0);
        c = floor(vec3(0.30, 0.17, 0.17) * f.x * (0.22 + 0.95 * li) * 16.0 + bayer4(ip)) / 16.0;
    }
    f = rocks(ip + vec2(scroll * 0.24, 17.0), 74.0, 0.50, 11.0, 0.30);
    if (f.w > 0.5) {
        float li = max(dot(normalize(vec3(f.yz, 0.6)), sun), 0.0);
        c = floor(vec3(0.46, 0.25, 0.20) * f.x * (0.20 + 1.0 * li) * 15.0 + bayer4(ip)) / 15.0;
    }
    // luces de las minas: cada tantas rocas hay alguien trabajando
    vec2 mp = ip + vec2(scroll * 0.24, 17.0);
    vec2 mi = floor(mp / 74.0);
    if (hash(mi + 11.0) < 0.50 && hash(mi + 140.0) > 0.55) {
        vec2 mv = mp - (mi + 0.5) * 74.0 - (vec2(hash(mi + 68.0), hash(mi + 94.0)) - 0.5) * 30.0;
        float on = step(0.5, fract(time * 0.8 + hash(mi) * 7.0));
        float md = length(mv);
        c += vec3(1.0, 0.55, 0.18) * on * (md < 1.2 ? 1.0 : 0.30 * exp(-md / 5.0));
    }
    // ── el polvo que cruza rápido ──
    float dust = cloud(vec2((ip.x + scroll * 0.62) / 118.0, ip.y / 24.0 + 6.0));
    float dv = smoothstep(0.56, 0.86, dust);
    c = mix(c, vec3(0.30, 0.135, 0.085), floor(dv * 5.0 + bayer4(ip)) / 5.0 * 0.42);
    emis = c;
    // ── y las que pasan cerca, arriba y abajo: a esas sí les pega tu luz ──
    float edge = abs(ip.y / room.y - 0.5) * 2.0;
    if (edge > 0.52) {
        f = rocks(q + vec2(0.0, 40.0), 124.0, 0.80, 23.0, 0.36);
        if (f.w > 0.5) {
            alb = vec3(0.52, 0.30, 0.22) * f.x;
            n = normalize(vec3(f.yz, 0.55));
            emis = vec3(1.0, 0.52, 0.24) * 0.16 * f.x * max(dot(n, sun), 0.0);
        }
    }
}
