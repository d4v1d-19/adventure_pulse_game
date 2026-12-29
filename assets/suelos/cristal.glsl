// Mar de Cristal: un mar congelado que refleja la aurora. Le crecen agujas por donde corre luz, y
// cuando una se carga, le avisa a la de al lado.
//
// mood: cuánto amaneció (0..1), dónde está el sol (x, y) y cuánto brilla. Amanece cuando el Prisma
// encuentra un rival digno.
vec3 arco(float h) {
    vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    return c * c * (3.0 - 2.0 * c);
}
vec3 dawn(vec2 p, float hz) {
    float e = clamp(p.y / hz, 0.0, 1.0);
    vec3 c = mix(vec3(0.16, 0.34, 0.74), vec3(0.42, 0.70, 0.93), smoothstep(0.0, 0.62, e));
    c = mix(c, vec3(0.97, 0.74, 0.66), smoothstep(0.52, 1.0, e) * 0.88);
    // nubes largas y finas, con la panza dorada
    float x = p.x + scroll * 0.05 + time * 1.5;
    float cl = soft(vec2(x / 86.0, p.y / 9.0)) * 0.55 + soft(vec2(x / 31.0 + 7.0, p.y / 4.0)) * 0.32 + soft(vec2(x / 11.0, p.y / 2.0 + 30.0)) * 0.13;
    float k = smoothstep(0.52, 0.76, cl) * (0.35 + 0.65 * e);
    float under = soft(vec2(x / 86.0, (p.y + 4.0) / 9.0)) * 0.55 + soft(vec2(x / 31.0 + 7.0, (p.y + 4.0) / 4.0)) * 0.32 + 0.06;
    c = mix(c, mix(vec3(0.98, 0.90, 0.92), vec3(1.0, 0.80, 0.55), smoothstep(0.02, -0.10, under - cl)), k * 0.72);
    vec2 v = p - mood.yz;
    float r = length(v);
    float a = atan(v.y, v.x);
    float ray = soft(vec2(a * 6.0 + time * 0.10 + 40.0, 3.0)) * 0.6 + soft(vec2(a * 17.0 - time * 0.16 + 90.0, 9.0)) * 0.4;
    c += vec3(1.0, 0.90, 0.66) * mood.w * (0.42 * exp(-r / 34.0) + 0.34 * smoothstep(0.42, 0.80, ray) * exp(-r / 190.0));
    // un arcoíris completo alrededor del sol
    float h = (r - room.y * 0.36) / (room.y * 0.050);
    if (abs(h) < 1.0) c += arco(0.40 - 0.40 * h) * 0.30 * (1.0 - h * h) * mood.w;
    float h2 = (r - room.y * 0.49) / (room.y * 0.034);
    if (abs(h2) < 1.0) c += arco(0.40 + 0.40 * h2) * 0.13 * (1.0 - h2 * h2) * mood.w;
    return c * 0.98;
}
vec3 night(vec2 p, float hz, vec2 ip) {
    float e = clamp(p.y / hz, 0.0, 1.0);
    vec3 c = mix(vec3(0.010, 0.014, 0.050), vec3(0.040, 0.090, 0.190), e * e);
    // auroras: tres cortinas a distintas alturas
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float x = p.x + scroll * (0.03 + 0.02 * fi) + 400.0 * fi;
        float fold = 26.0 * sin(x / 62.0 + time * (0.22 + 0.05 * fi) + fi * 2.0) + 13.0 * sin(x / 23.0 - time * 0.31 + fi) + 34.0 * (soft(vec2(x / 88.0, time * 0.05 + fi * 4.0)) - 0.5);
        float base = hz * (0.46 + 0.16 * fi) + fold;
        float up = base - p.y;
        if (up > hz * 0.69 || up < hz * -0.07) continue;
        float bend = 0.55 + 0.45 * sin(x / 62.0 + time * (0.22 + 0.05 * fi) + fi * 2.0 + 1.2);
        float ray = soft(vec2(x / 3.2 + fold * 0.10, 3.0 + fi)) * 0.55 + soft(vec2(x / 11.0 - time * 0.4, 9.0 + fi)) * 0.45;
        float tall = hz * (0.34 + 0.34 * ray);
        float k = up / tall;
        if (k > 0.0 && k < 1.0) {
            vec3 a = i == 0 ? mix(vec3(0.20, 1.0, 0.72), vec3(0.30, 0.30, 1.0), k) : i == 1 ? mix(vec3(0.20, 0.82, 1.0), vec3(0.72, 0.25, 0.98), k) : mix(vec3(0.42, 1.0, 0.55), vec3(0.12, 0.55, 0.95), k);
            c += a * (1.0 - k) * (1.0 - k) * (0.24 + 0.80 * ray) * bend * (0.74 - 0.13 * fi);
        } else if (k <= 0.0 && k > -0.10) c += (i == 1 ? vec3(0.20, 0.82, 1.0) : vec3(0.25, 0.95, 0.72)) * pow(1.0 + k / 0.10, 2.0) * 0.46 * bend * (0.5 + 0.5 * ray);
    }
    return c;
}
vec3 sky2(vec2 p, float hz, vec2 ip) {
    if (mood.x < 0.001) return night(p, hz, ip);
    vec3 d = dawn(p, hz);
    // las auroras quedan como velos
    d += night(p, hz, ip) * vec3(0.30, 0.22, 0.26) * (1.0 - 0.6 * mood.x);
    return mood.x > 0.999 ? d : mix(night(p, hz, ip), d, mood.x);
}
// Una aguja de cristal: punta arriba, tres caras. Devuelve cara (x), altura 0..1 (y), borde (z) y
// si está (w).
vec4 spire(float x, float up, float cell, float seed, float tallest) {
    vec4 o = vec4(0.0);
    for (int j = -1; j <= 1; j++) {
        float id = floor(x / cell) + float(j);
        float h = hash(vec2(id, seed));
        if (h < 0.32) continue;
        float h2 = hash(vec2(id, seed + 7.0));
        float H = tallest * (0.25 + 0.75 * h2 * h);
        // crecen despacio y vuelven a empezar
        H *= 0.90 + 0.10 * sin(time * 0.35 + h * 30.0);
        float lean = (hash(vec2(id, seed + 3.0)) - 0.5) * 0.55;
        float cx = (id + 0.2 + 0.6 * hash(vec2(id, seed + 5.0))) * cell + lean * up;
        float w = cell * (0.17 + 0.20 * h2);
        float v = x - cx;
        float t = up / H;
        float lim = w * min(1.0, (1.0 - t) * 3.4) * (1.0 - 0.22 * t);
        if (t < 1.0 && abs(v) < lim) {
            float f = v / lim;
            float face = f < -0.28 ? 1.0 : f < 0.42 ? 2.0 : 3.0;
            float rim = min(abs(f + 0.28), abs(f - 0.42)) * lim;
            rim = min(rim, lim - abs(v));
            if (o.w < 0.5 || t < o.y) o = vec4(face, t, rim, 1.0 + id * 0.001);
        }
    }
    return o;
}

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    float hz = floor(room.y * 0.57);
    vec2 p = ip + 0.5;
    vec3 c;
    bool water = ip.y >= hz;
    float depth = (ip.y - hz) / (room.y - hz);
    vec2 sp = p;
    float glint = 0.0;
    if (water) {
        // el reflejo, cortado en placas
        float persp = 1.0 / (0.10 + depth);
        vec2 g = vec2((p.x - room.x * 0.5) * persp * 0.045 + scroll * 0.020, persp * 2.6);
        vec2 toc; vec2 cid;
        vec2 v = vor(g, toc, cid);
        float crack = v.y - v.x;
        float tilt = hash(cid + 3.0) - 0.5;
        sp = vec2(p.x + tilt * 46.0 * (0.2 + depth), hz - (p.y - hz) * (0.98 + 0.30 * tilt));
        glint = smoothstep(0.075, 0.0, crack);
        // y pulsos de luz que corren por las juntas
        float run = fract(time * 0.16 + hash(cid + 9.0) * 0.12 - length(g - vec2(scroll * 0.020, 4.0)) * 0.085);
        glint *= 0.20 + 1.1 * smoothstep(0.90, 0.99, run) * step(run, 0.995) + 0.5 * smoothstep(0.75, 0.9, run) * step(run, 0.9);
    }
    c = sky2(vec2(sp.x, max(sp.y, 0.0)), hz, ip);
    if (!water) {
        vec2 st = ip + vec2(scroll * 0.02, 0.0);
        c = floor(c * 19.0 + bayer4(ip)) / 19.0;
        c += vec3(0.85, 0.94, 1.0) * star(st + 500.0, 0.10, ip) * (1.0 - ip.y / hz) * (1.0 - 0.8 * mood.x);
        // dos lunas de hielo
        vec2 m = (p - vec2(room.x * 0.80, room.y * 0.17)) / 17.0;
        float ml = length(m);
        if (ml < 1.0) c = mix(mix(vec3(0.10, 0.16, 0.30), vec3(0.50, 0.70, 0.92), mood.x), vec3(0.72, 0.86, 0.96), clamp(dot(vec3(m, sqrt(1.0 - ml * ml)), normalize(vec3(-0.7, -0.4, 0.5))), 0.0, 1.0)) * (0.80 + 0.25 * soft(m * 5.0 + 9.0));
        else c += vec3(0.30, 0.55, 0.85) * 0.14 * exp(-(ml - 1.0) * 4.0);
        m = (p - vec2(room.x * 0.71, room.y * 0.27)) / 6.0;
        ml = length(m);
        if (ml < 1.0) c = mix(mix(vec3(0.16, 0.12, 0.30), vec3(0.62, 0.66, 0.90), mood.x), vec3(0.88, 0.76, 0.92), clamp(dot(vec3(m, sqrt(1.0 - ml * ml)), normalize(vec3(-0.7, -0.4, 0.5))), 0.0, 1.0));
    } else {
        vec3 day = mix(c * 0.92, mix(vec3(0.62, 0.80, 0.94), vec3(0.20, 0.62, 0.80), smoothstep(0.0, 0.55, depth)), 0.52 - 0.14 * depth);
        c = c * (0.58 + 0.10 * depth) + vec3(0.010, 0.035, 0.075);
        c = mix(c, day, mood.x);
        c += mix(vec3(0.35, 0.90, 1.0), vec3(1.0, 0.86, 0.52), mood.x) * glint * (0.30 + 0.55 * depth);
        // el camino de luz que deja el sol sobre el hielo
        if (mood.x > 0.0) {
            float way = 1.0 - abs(p.x - mood.y + 7.0 * sin(p.y * 0.7 + time)) / (10.0 + 70.0 * depth);
            float sp2 = hash(floor(vec2((p.x + scroll * (0.2 + depth)) / 3.0, p.y / 2.0)) + floor(time * 5.0));
            if (way > 0.0 && sp2 > 0.80 - 0.25 * way) c = mix(c, vec3(1.0, 0.95, 0.80), 0.62 * way * mood.x * mood.w);
        }
        c = floor(c * 17.0 + bayer4(ip)) / 17.0;
        if (ip.y - hz < 1.0) c += vec3(0.25, 0.60, 0.70) * 0.6;
    }
    // ── tres filas de agujas, cada una con su reflejo ──
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float base = hz + (fi < 0.5 ? 1.0 : fi < 1.5 ? room.y * 0.085 : room.y * 0.25);
        float x = p.x + scroll * (0.10 + 0.13 * fi) + fi * 700.0;
        float cell = 30.0 + 26.0 * fi;
        float tall = room.y * (0.20 + 0.10 * fi);
        float up = base - p.y;
        float mir = up < 0.0 ? 1.0 : 0.0;
        if (mir > 0.5) { up = -up * 1.05; x += 2.0 * sin(p.y * 0.8 + time * 1.6); }
        if (up > tall) continue;
        vec4 k = spire(x, up, cell, 3.0 + fi * 5.0, tall);
        if (k.w > 0.5) {
            float id = fract(k.w * 0.5) * 2000.0;
            vec3 g = k.x < 1.5 ? vec3(0.34, 0.66, 0.88) : k.x < 2.5 ? vec3(0.14, 0.34, 0.62) : vec3(0.055, 0.13, 0.34);
            float kind = hash(vec2(floor(x / cell) + 0.0, 21.0 + fi));
            // de día son joyas
            vec3 gd = k.x < 1.5 ? vec3(0.90, 0.99, 1.0) : k.x < 2.5 ? vec3(0.48, 0.80, 0.96) : vec3(0.24, 0.52, 0.86);
            float jewel = hash(vec2(floor(x / cell), 31.0 + fi));
            if (jewel > 0.72) gd = k.x < 1.5 ? vec3(1.0, 0.90, 0.95) : k.x < 2.5 ? vec3(0.96, 0.56, 0.78) : vec3(0.72, 0.30, 0.64);
            else if (jewel > 0.46) gd = k.x < 1.5 ? vec3(0.92, 1.0, 0.94) : k.x < 2.5 ? vec3(0.42, 0.88, 0.76) : vec3(0.16, 0.60, 0.62);
            else if (jewel > 0.32) gd = k.x < 1.5 ? vec3(1.0, 0.97, 0.84) : k.x < 2.5 ? vec3(0.99, 0.78, 0.44) : vec3(0.86, 0.50, 0.32);
            if (kind > 0.66) g = g.zxy * vec3(0.92, 0.80, 1.05) + vec3(0.05, 0.0, 0.04);
            g = mix(g, gd * 0.92, mood.x);
            g *= mix(0.42, 0.72, mood.x) + mix(0.60, 0.34, mood.x) * k.y;
            // lo de atrás se ve torcido a través de las caras
            g = mix(g, sky2(vec2(p.x + (k.x - 2.0) * 34.0, hz * (0.25 + 0.5 * k.y)), hz, ip), 0.42);
            // la carga que sube por adentro
            float ch = fract(time * 0.24 - x / 460.0 + fi * 0.3);
            float pu = exp(-abs(k.y - ch * 1.6) * 13.0);
            g += mix(vec3(0.25, 0.95, 1.0), vec3(0.85, 0.45, 1.0), hash(vec2(floor(x / cell), 9.0))) * pu * (k.x > 1.5 && k.x < 2.5 ? 0.85 : 0.40);
            if (k.z < 0.9) g += vec3(0.45, 0.72, 0.85) * (0.25 + 0.5 * k.y);
            g *= mix(0.46 + 0.20 * fi, 0.86 + 0.06 * fi, mood.x);
            // lo lejano se pierde en la luz
            g = mix(g, vec3(0.92, 0.84, 0.86), mood.x * (0.34 - 0.17 * fi));
            float hide2 = mir > 0.5 ? 0.42 * (1.0 - k.y) : 1.0;
            c = mix(c, floor(g * 17.0 + bayer4(ip)) / 17.0, hide2);
        }
    }
    // ── polvo de hielo ──
    vec2 pl = vec2(ip.x + scroll * 0.7, ip.y - time * 7.0 + 5.0 * sin(time + ip.x * 0.03));
    vec2 id = floor(pl / 26.0);
    vec2 o = pl - id * 26.0 - 3.0 - 20.0 * vec2(hash(id + 2.0), hash(id + 6.0));
    float ph = hash(id + 13.0);
    if (ph > 0.62 && abs(o.x) + abs(o.y) < 1.1) c += vec3(0.75, 0.95, 1.0) * (0.25 + 0.65 * pow(0.5 + 0.5 * sin(time * 3.0 + ph * 80.0), 4.0));
    // destellos de cuatro puntas en los filos
    if (mood.x > 0.0) {
        vec2 s0 = vec2(ip.x + scroll * 0.30, ip.y);
        vec2 si = floor(s0 / 46.0);
        vec2 sf = s0 - si * 46.0 - 8.0 - 30.0 * vec2(hash(si + 4.0), hash(si + 8.0));
        float tw = pow(max(0.0, sin(time * 1.3 + hash(si + 12.0) * 40.0)), 12.0);
        float arm = 6.0 * tw;
        if (hash(si + 16.0) > 0.45 && ((abs(sf.y) < 0.6 && abs(sf.x) < arm) || (abs(sf.x) < 0.6 && abs(sf.y) < arm))) c = mix(c, vec3(1.0), 0.9 * mood.x);
    }
    emis = c;
}
