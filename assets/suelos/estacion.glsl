// Estación Abandonada: un anillo del tamaño de una ciudad que sigue girando solo sobre un planeta
// dormido. Tiene ventanas que fallan, grúas, chispas y una aurora allá abajo.
float box2(vec2 p, vec2 b) { vec2 d = abs(p) - b; return max(d.x, d.y); }

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    vec2 s = ip + vec2(scroll * 0.02, 0.0);
    vec3 c = vec3(0.010, 0.012, 0.034);
    c += vec3(0.05, 0.05, 0.14) * smoothstep(0.40, 0.85, cloud(s / 110.0));
    c = floor(c * 26.0 + bayer4(ip)) / 26.0;
    c += vec3(0.85, 0.92, 1.0) * star(s + 200.0, 0.085, ip);
    // ── el planeta dormido ──
    vec2 pc = vec2(room.x * 0.36, room.y * 1.86);
    float R = room.y * 1.28;
    vec2 w = (ip + 0.5 - pc) / R;
    float d = length(w);
    float an = atan(w.x, -w.y);
    if (d < 1.0) {
        float z = sqrt(1.0 - d * d);
        vec2 u = vec2(an * 1.9 + time * 0.006 + scroll * 0.0005, (1.0 - d) * 6.0);
        float land = cloud(vec2(u.x * 5.0 + 3.0, u.y * 2.2));
        vec3 g = land > 0.52 ? vec3(0.030, 0.045, 0.060) : vec3(0.012, 0.030, 0.075);
        // nubes
        float cl = smoothstep(0.52, 0.78, cloud(vec2(u.x * 9.0 + time * 0.02, u.y * 5.0 + 30.0)));
        g = mix(g, vec3(0.11, 0.14, 0.23), cl * 0.75);
        // ciudades que siguen prendidas
        vec2 k = floor(vec2(u.x * 190.0, u.y * 30.0));
        float h = hash(k);
        float town = soft(vec2(u.x * 16.0, u.y * 5.0 + 8.0));
        if (land > 0.52 && h > 1.30 - 0.60 * town) g += vec3(1.0, 0.76, 0.40) * (0.35 + 0.55 * step(0.12, fract(time * 0.23 + h * 60.0))) * (1.0 - 0.7 * cl);
        // tormentas
        float tk = floor(time * 2.3);
        vec2 lb = vec2(hash(vec2(tk, 4.0)) * 1.4 - 0.7, hash(vec2(tk, 7.0)) * 0.7);
        g += vec3(0.55, 0.70, 1.0) * cl * 0.7 * exp(-dot(vec2(an, u.y * 0.3) - lb, vec2(an, u.y * 0.3) - lb) * 90.0) * step(0.45, fract(time * 17.0));
        g += vec3(0.20, 0.50, 1.0) * 0.62 * smoothstep(0.045, 0.0, 1.0 - d);
        c = floor(g * 17.0 + bayer4(ip)) / 17.0;
    } else {
        float up = (d - 1.0) * R;
        c += vec3(0.16, 0.42, 1.0) * 0.50 * exp(-up / 9.0);
        // aurora: cortinas que se mecen sobre la orilla
        float cur = soft(vec2(an * 7.0 + time * 0.07, 5.0)) * 0.7 + soft(vec2(an * 19.0 - time * 0.11, 9.0)) * 0.3;
        float on = smoothstep(0.42, 0.72, cur);
        float ray = soft(vec2(an * 170.0 + time * 0.9, 2.0)) * 0.7 + 0.3 * soft(vec2(an * 60.0 - time * 0.5, 7.0));
        float tall = 12.0 + 58.0 * cur * ray;
        float k = up / tall;
        vec3 au = mix(vec3(0.12, 1.0, 0.58), vec3(0.42, 0.24, 0.98), smoothstep(0.20, 0.95, k));
        c += floor(on * max(1.0 - k, 0.0) * smoothstep(0.0, 4.0, up) * (0.35 + 0.65 * ray) * 7.0 + bayer4(ip)) / 7.0 * au * 0.62;
    }
    // ── el anillo: una rueda acostada que da vueltas ──
    vec2 oc = vec2(room.x * 0.64, room.y * 0.36);
    vec2 e = ip + 0.5 - oc;
    e = vec2(e.x * 0.985 - e.y * 0.17, e.y * 0.985 + e.x * 0.17);
    float rx = room.x * 0.44;
    float sq = 0.30;
    float spin = time * 0.085;
    // rayos y eje, primero los de atrás
    for (int i = 0; i < 6; i++) {
        float a = spin + float(i) * 1.0472;
        vec2 t = vec2(cos(a) * rx, sin(a) * rx * sq);
        float u = clamp(dot(e, t) / dot(t, t), 0.0, 1.0);
        vec2 v = e - t * u;
        float wd = 2.6 + 1.2 * sin(a);
        if (length(v) < wd) {
            float lit2 = v.y < -0.5 ? 1.0 : v.y < 1.0 ? 0.62 : 0.34;
            c = vec3(0.23, 0.26, 0.40) * lit2 * (0.75 + 0.35 * sin(a)) * (fract(u * rx / 7.0) < 0.2 ? 0.6 : 1.0);
            if (abs(v.y) < 0.6 && fract(u * rx / 5.0) < 0.4 && hash(vec2(floor(u * rx / 5.0), float(i))) > 0.55) c = vec3(1.0, 0.80, 0.45) * 0.75;
        }
    }
    // el eje
    vec2 hb = e / vec2(1.0, 0.82);
    float hr = length(hb);
    if (hr < 25.0) {
        float z = sqrt(1.0 - hr * hr / 625.0);
        float li = clamp(dot(vec3(hb / 25.0, z), normalize(vec3(-0.5, -0.7, 0.6))), 0.0, 1.0);
        c = vec3(0.30, 0.33, 0.47) * (0.16 + 0.95 * li);
        if (fract((e.y + 25.0) / 6.0) < 0.17) c *= 0.6;
        float pa = atan(e.y, e.x) + spin * 2.0;
        if (hr > 13.0 && hr < 16.0 && fract(pa * 2.546) < 0.5) c = vec3(0.30, 0.85, 1.0) * (0.45 + 0.35 * sin(time * 2.0));
        if (hr < 6.0) c = vec3(1.0, 0.36, 0.26) * (0.45 + 0.45 * step(0.5, fract(time * 0.7)));
        if (hr > 23.6) c *= 0.45;
        c = floor(c * 15.0 + bayer4(ip)) / 15.0;
    }
    // la rueda: dos bordes (atrás y adelante) con pisos, ventanas y soportes
    float re = length(vec2(e.x, e.y / sq));
    float ra = atan(e.y / sq, e.x);
    float front2 = step(0.0, e.y);
    float thick = mix(9.0, 17.0, 0.5 + 0.5 * sin(ra));
    float yb = (re - rx) * mix(sq, 1.0, abs(cos(ra)));
    if (abs(yb) < thick) {
        float y = yb / thick;
        float along = (ra - spin) * rx;
        float shade = 0.28 + 0.52 * (1.0 - (y + 1.0) * 0.5) + 0.16 * (0.5 + 0.5 * sin(ra));
        vec3 g = vec3(0.32, 0.36, 0.52) * shade;
        float pn = fract(along / 18.0);
        if (pn < 0.07) g *= 0.55; else if (pn < 0.13) g *= 1.25;
        if (abs(y) < 0.06 || abs(y - 0.62) < 0.05) g *= 0.55;
        // tramos rotos: se ve el esqueleto
        float gone = step(0.80, soft(vec2(along / 58.0, 7.0)));
        if (gone > 0.5 && abs(y) < 0.72) g = fract((along + y * 20.0) / 11.0) < 0.22 || fract((along - y * 20.0) / 11.0) < 0.22 ? vec3(0.16, 0.17, 0.26) : c * 0.6;
        else {
            // ventanas: unas prendidas, otras fallando y otras apagadas
            vec2 wn = vec2(floor(along / 4.0), floor((y + 1.0) * 4.0));
            vec2 wf = vec2(fract(along / 4.0), fract((y + 1.0) * 4.0));
            float h = hash(wn + 7.0);
            if (wf.x < 0.55 && wf.y > 0.30 && wf.y < 0.72 && wn.y != 0.0 && wn.y != 7.0 && h > 0.52) {
                float fail = h > 0.93 ? step(0.45, fract(sin(floor(time * 9.0) + h * 50.0) * 43758.5)) : 1.0;
                g = mix(vec3(1.0, 0.78, 0.42), vec3(0.45, 0.88, 1.0), step(0.84, h)) * (0.62 + 0.25 * front2) * fail + g * (1.0 - fail);
            }
        }
        if (abs(y) > 0.90) g *= 0.4;
        // balizas rojas
        if (fract(along / 96.0) < 0.02 && y < -0.78) g = vec3(1.0, 0.20, 0.22) * (0.3 + 0.7 * step(0.6, fract(time * 0.9 + floor(along / 96.0) * 0.3)));
        c = floor(g * 17.0 + bayer4(ip)) / 17.0;
    }
    // ── chispas que se escapan de los cables rotos ──
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        float per = 1.7 + 0.6 * fi;
        float tk = floor(time / per + fi * 0.3);
        float ph = fract(time / per + fi * 0.3) * per;
        float sa = hash(vec2(tk, fi + 3.0)) * 6.28318;
        vec2 o = oc + vec2(cos(sa) * rx, sin(sa) * rx * sq);
        vec2 near = ip + 0.5 - o;
        if (ph >= 1.0 || abs(near.x) > 44.0 || near.y < -52.0 || near.y > 54.0) continue;
        for (int j = 0; j < 5; j++) {
            float fj = float(j);
            vec2 v = vec2(hash(vec2(tk + fj, fi)) - 0.5, hash(vec2(tk, fj + fi * 9.0)) - 0.75) * 62.0;
            vec2 p = o + v * ph + vec2(0.0, 34.0) * ph * ph;
            vec2 k = ip + 0.5 - p;
            if (abs(k.x) < 1.0 && abs(k.y) < 1.0 && ph < 1.0) c = mix(vec3(1.0, 0.95, 0.70), vec3(1.0, 0.45, 0.12), ph);
        }
        c += vec3(0.55, 0.75, 1.0) * exp(-length(ip - o) / 7.0) * exp(-ph * 12.0) * 0.8;
    }
    emis = c;
    // ── la viga por la que vas: a esa sí le pega tu luz ──
    float edge = ip.y < room.y * 0.5 ? ip.y : room.y - 1.0 - ip.y;
    float x = q.x + (ip.y < room.y * 0.5 ? 40.0 : 0.0);
    float beam = 15.0;
    float bay = floor(x / 32.0);
    float bx = x - bay * 32.0;
    float hb2 = hash(vec2(mod(bay, 289.0), ip.y < room.y * 0.5 ? 3.0 : 8.0));
    if (hb2 < 0.80) {
        bool rail = edge < 5.0 || (edge > beam - 3.0 && edge < beam);
        float di = abs(edge - 5.0 - (beam - 8.0) * abs(bx / 16.0 - 1.0));
        bool cross3 = edge >= 5.0 && edge < beam - 3.0 && di < 1.6;
        bool post = edge < beam && (bx < 3.0);
        if (rail || cross3 || post) {
            alb = vec3(0.34, 0.36, 0.50) * (0.86 + 0.14 * hash(floor(vec2(x, edge) / 3.0)));
            n = edge < 1.5 || (edge > beam - 1.5) ? vec3(0.0, ip.y < room.y * 0.5 ? 0.6 : -0.6, 0.8) : vec3(0.0, 0.0, 1.0);
            if (cross3 && di > 0.9) alb *= 0.6;
            if (mod(bx, 8.0) < 1.2 && edge > 1.5 && edge < 3.0) alb *= 1.5;
            emis = vec3(0.0);
            // franja de peligro y lámpara
            if (hb2 > 0.60 && edge > beam - 3.0) alb = mod(floor((x + edge) / 4.0), 2.0) < 1.0 ? vec3(0.85, 0.60, 0.12) : vec3(0.07, 0.06, 0.09);
            if (hb2 < 0.20 && bx < 3.0 && edge > beam - 3.0) emis = vec3(1.0, 0.22, 0.22) * (0.25 + 0.75 * step(0.55, fract(time * 0.8 + hb2 * 9.0)));
        } else if (edge < beam) emis = c * 0.55;
    }
}
