// Corona Solar: volar a ras del sol. La superficie hierve, le nacen manchas y de la orilla salen
// arcos de fuego por los que corre el plasma.
vec3 fire(float t) {
    vec3 a = vec3(0.050, 0.010, 0.030);
    vec3 b = vec3(0.34, 0.045, 0.035);
    vec3 c = vec3(0.78, 0.17, 0.035);
    vec3 d = vec3(1.0, 0.50, 0.09);
    vec3 e = vec3(1.0, 0.88, 0.48);
    return t < 0.25 ? mix(a, b, t * 4.0) : t < 0.5 ? mix(b, c, t * 4.0 - 1.0) : t < 0.75 ? mix(c, d, t * 4.0 - 2.0) : mix(d, e, clamp(t * 4.0 - 3.0, 0.0, 1.0));
}

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    vec2 p = ip + 0.5;
    // la orilla del sol, casi recta de tan grande
    float hz = room.y * 0.60 + (p.x - room.x * 0.5) * (p.x - room.x * 0.5) / (room.x * 5.2);
    hz += 2.5 * (soft(vec2((p.x + scroll * 0.4) / 9.0, time * 0.9)) - 0.5) + 6.0 * (soft(vec2((p.x + scroll * 0.4) / 41.0, time * 0.25)) - 0.5);
    float up = hz - p.y;
    vec3 c;
    if (up > 0.0) {
        // ── el cielo: corona en rayos ──
        vec2 s = ip + vec2(scroll * 0.02, 0.0);
        float a = (p.x - room.x * 0.5) / (up + room.x * 0.9);
        float ray = soft(vec2(a * 34.0 + 9.0, time * 0.08)) * 0.6 + soft(vec2(a * 90.0 + 3.0, time * 0.15 + 5.0)) * 0.4;
        float g = exp(-up / (26.0 + 74.0 * ray * ray));
        c = vec3(0.022, 0.010, 0.034) + vec3(0.10, 0.02, 0.05) * smoothstep(0.35, 0.8, cloud(s / 90.0));
        c += fire(clamp(g * 0.66, 0.0, 1.0)) * smoothstep(0.02, 0.34, g);
        c = floor(c * 19.0 + bayer4(ip)) / 19.0;
        c += vec3(1.0, 0.86, 0.74) * star(s + 800.0, 0.05, ip) * (1.0 - smoothstep(0.05, 0.3, g));
    } else {
        // ── la superficie: celdas que hierven, en perspectiva ──
        float dep = -up / (room.y - hz + 1.0);
        float persp = 1.0 / (0.16 + dep * 0.95);
        vec2 g = vec2((p.x - room.x * 0.5) * persp * 0.030 + scroll * 0.020, persp * 3.4);
        vec2 wob = vec2(soft(g * 1.3 + vec2(time * 0.23, 0.0)), soft(g * 1.3 + vec2(7.0, time * 0.19))) - 0.5;
        vec2 toc; vec2 cid;
        vec2 v = vor(g + wob * 0.9, toc, cid);
        float cell = v.y - v.x;
        float boil = 0.5 + 0.5 * sin(time * (0.8 + 0.9 * hash(cid)) + hash(cid + 4.0) * 40.0);
        float t = 0.24 + 0.42 * smoothstep(0.0, 0.42, cell) * (0.60 + 0.40 * boil) - 0.10 * smoothstep(0.45, 0.0, v.x) * boil;
        // corrientes grandes
        float cur = cloud(g * 0.42 + vec2(time * 0.030, -time * 0.018));
        t += (cur - 0.5) * 0.52;
        // manchas: sombra con pelos alrededor
        float spot = smoothstep(0.69, 0.77, soft(g * 0.23 + vec2(11.0, 3.0)) * 0.72 + 0.28 * soft(g * 0.9));
        t = mix(t, 0.10 + 0.22 * smoothstep(0.0, 0.3, cell), spot);
        // y fáculas: gotas blancas que corren
        float hot = smoothstep(0.80, 0.90, soft(g * 1.7 + vec2(-time * 0.35, 20.0)) * 0.55 + cur * 0.55);
        t += hot * 0.34;
        t *= 0.82 + 0.18 * exp(up / 40.0);
        t = clamp(t, 0.02, 0.98);
        c = floor(fire(t) * 17.0 + bayer4(ip)) / 17.0 * 0.82;
        c += vec3(1.0, 0.55, 0.16) * 0.42 * exp(up / 5.0);
    }
    // ── los arcos ──
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        float span = room.x + 420.0;
        float cx = room.x + 210.0 - mod(scroll * (0.40 + 0.03 * fi) + fi * span * 0.27 + 60.0, span);
        float w = 44.0 + 40.0 * hash(vec2(fi, 3.0));
        float grow = 0.72 + 0.28 * sin(time * (0.31 + 0.07 * fi) + fi * 2.0);
        float hgt = room.y * (0.22 + 0.24 * hash(vec2(fi, 8.0))) * grow;
        float base = room.y * 0.60 + (cx - room.x * 0.5) * (cx - room.x * 0.5) / (room.x * 5.2);
        vec2 v = vec2((p.x - cx) / w, (base + 6.0 - p.y) / hgt);
        if (v.y < -0.05 || v.y > 1.35 || abs(v.x) > 1.5) continue;
        // óvalo inclinado; el grosor respira y tiene hebras
        v.x += 0.22 * v.y * sin(fi * 3.0 + time * 0.2);
        float r = length(vec2(v.x, v.y * 1.02));
        float a = atan(v.y, v.x);
        // un manojo de hebras, cada una con su propio plasma corriendo
        float k = 0.0;
        for (int j = 0; j < 5; j++) {
            float fj = float(j);
            float rs = 0.74 + 0.066 * fj + 0.020 * sin(a * 3.0 + time * (0.7 + 0.1 * fj) + fj * 2.0 + fi) + 0.010 * sin(a * 7.0 - time * 1.9 + fj);
            float ds = abs(r - rs);
            float flow = 0.5 + 0.5 * sin(a * (7.0 + 2.0 * fj) - time * (3.4 + 0.7 * fj) * (mod(fj, 2.0) < 0.5 ? 1.0 : -1.0) + fj * 1.7);
            float wd = (0.016 + 0.022 * flow) * (44.0 / w + 0.35);
            k += smoothstep(wd, wd * 0.35, ds) * (0.34 + 0.66 * flow * flow) + 0.10 * exp(-ds * 26.0);
        }
        k += 0.10 * smoothstep(1.02, 0.70, r) * smoothstep(0.35, 0.72, r);
        k *= smoothstep(-0.05, 0.12, v.y);
        if (k > 0.05) {
            float e = floor(clamp(k, 0.0, 1.0) * 9.0 + bayer4(ip)) / 9.0;
            c = max(c, fire(clamp(0.18 + e * 0.80, 0.0, 1.0)) * (0.30 + 0.72 * e));
        }
    }
    // ── lengüetas en la orilla ──
    float tg = soft(vec2((p.x + scroll * 0.4) / 5.0, time * 1.7)) * soft(vec2((p.x + scroll * 0.4) / 23.0, time * 0.7 + 4.0));
    if (up > 0.0 && up < 34.0 * tg * tg * 2.6) c = max(c, fire(0.86 - 0.60 * up / max(34.0 * tg * tg * 2.6, 1.0)) * 0.86);
    // ── brasas ──
    vec2 pl = vec2(ip.x + scroll * 0.8 + 5.0 * sin(time * 1.3 + ip.y * 0.08), ip.y + time * 34.0);
    vec2 id = floor(pl / 30.0);
    vec2 o = pl - id * 30.0 - 3.0 - 24.0 * vec2(hash(id + 2.0), hash(id + 6.0));
    float ph = hash(id + 13.0);
    if (ph > 0.58) {
        float l = length(o);
        c += vec3(1.0, 0.62, 0.22) * (l < 0.9 ? 0.85 : 0.16 * exp(-l / 2.0)) * (0.45 + 0.55 * sin(time * 7.0 + ph * 70.0));
    }
    emis = c;
}
