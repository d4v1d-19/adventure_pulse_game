// La bahía: una ciudad entera a la orilla del mar, de noche y con tormenta. Aquí pelean dos
// gigantes y nadie les preguntó a los vecinos.
//
// mood: luz de la ciudad (0..1), relámpago (0..1), amanecer (0..1), tormenta (0..1)
// mood2: a dónde apuntan los reflectores (xy), qué tan rota va la ciudad (0..1), reflectores (0..1)
vec3 pane(float h) {
    // el color de cada ventana
    return h < 0.62 ? vec3(1.00, 0.74, 0.38) : h < 0.80 ? vec3(1.00, 0.90, 0.66) : h < 0.92 ? vec3(0.52, 0.86, 1.00) : vec3(1.00, 0.48, 0.66);
}
vec3 neon(float h) {
    return h < 0.25 ? vec3(1.0, 0.22, 0.46) : h < 0.5 ? vec3(0.16, 0.90, 1.0) : h < 0.72 ? vec3(1.0, 0.66, 0.16) : vec3(0.52, 0.36, 1.0);
}
// un edificio: qué tan alto llega en esta columna, y qué le pasó
void block(float x, float C, float k, float tall, float wreck, out float id, out vec2 f, out float h, out float gone) {
    id = floor(x / C);
    float r = hash(vec2(id, k));
    float w = C * (0.80 + 0.20 * hash(vec2(id, k + 3.0)));
    f = vec2(x - id * C, w);
    float full = tall * (0.34 + 0.66 * r * r + 0.10 * hash(vec2(id, k + 5.0)));
    gone = smoothstep(0.0, 0.10, wreck * 1.12 - 0.10 - hash(vec2(id, k + 9.0)));
    float jag = 5.0 * soft(vec2(x / 3.1, id + k)) + 9.0 * soft(vec2(x / 9.0, id * 3.0 + k));
    h = mix(full, full * (0.26 + 0.30 * hash(vec2(id, k + 11.0))) + jag, gone);
    if (f.x > w) h = 0.0;
}
void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.03);
    n = vec3(0.0, 0.0, 1.0);
    float W = room.x;
    float H = room.y;
    float S = H / 486.0;
    float t = time;
    float X = scroll;
    float power = mood.x;
    float bolt = mood.y;
    float dawn = mood.z;
    float storm = mood.w;
    float wreck = mood2.z;
    float hz = floor(H * 0.715);
    float e = clamp(ip.y / hz, 0.0, 1.0);
    float up = hz - ip.y;
    vec2 pc = ip + 0.5;
    vec3 c;
    float seed = floor(t * 1.9);

    if (up > 0.0) {
        // ── el cielo ──
        vec3 night = mix(vec3(0.016, 0.020, 0.062), vec3(0.078, 0.060, 0.150), pow(e, 1.4));
        night += vec3(0.42, 0.17, 0.13) * pow(e, 5.0) * (0.25 + 0.75 * power);
        night += vec3(0.60, 0.16, 0.04) * pow(e, 6.0) * wreck;
        vec3 day = mix(vec3(0.17, 0.27, 0.56), vec3(0.93, 0.47, 0.42), smoothstep(0.10, 0.74, e));
        day = mix(day, vec3(1.0, 0.82, 0.46), smoothstep(0.66, 1.0, e));
        c = mix(night, day, dawn);
        if (e < 0.55 && dawn < 0.7) c += vec3(0.8, 0.86, 1.0) * star(ip + 300.0, 0.05, ip) * (1.0 - 0.8 * storm) * (1.0 - dawn);
        // la luna, enorme, detrás de las nubes
        vec2 m = pc - vec2(W * 0.545, H * (0.235 + 0.30 * dawn));
        float mr = length(m) / (39.0 * S);
        float moon = 1.0 - dawn;
        if (mr < 1.0) {
            float z = sqrt(1.0 - mr * mr);
            float mare = smoothstep(0.46, 0.60, cloud(m / (21.0 * S) + 5.0));
            float li = 0.72 + 0.34 * z - 0.24 * mare - 0.10 * step(0.72, soft(m / (4.4 * S) + 11.0));
            c = mix(c, vec3(0.93, 0.94, 0.86) * floor(li * 7.0 + bayer4(ip)) / 7.0, moon);
        }
        c += vec3(0.24, 0.27, 0.42) * exp(-max(mr - 1.0, 0.0) * 1.5) * step(1.0, mr) * moon * 0.75;
        // el sol que sale al final
        vec2 so = pc - vec2(W * 0.545, hz - 26.0 * S * dawn + 40.0 * S * (1.0 - dawn));
        float sr = length(so) / (33.0 * S);
        if (dawn > 0.02) {
            float ra = atan(so.y, so.x);
            c += vec3(0.80, 0.42, 0.16) * dawn * exp(-max(sr - 1.0, 0.0) * 0.55) * (0.30 + 0.26 * step(0.5, fract(ra * 3.8197 + t * 0.03)));
            if (sr < 1.0) c = mix(c, vec3(1.0, 0.95, 0.72), smoothstep(0.0, 0.2, dawn));
        }
        // nubes de tormenta: por abajo las pinta la ciudad y por arriba la luna
        vec2 cu = vec2((ip.x + X * 0.03) / (118.0 * S) - t * 0.045, ip.y / (47.0 * S));
        float puff = cloud(cu + 0.35 * vec2(soft(cu * 2.0 + t * 0.04), soft(cu * 2.0 + 9.0)));
        float roll = cloud(cu * 2.3 + vec2(-t * 0.05, puff * 1.3));
        float dens = puff * 0.66 + roll * 0.44 - 0.09 * e;
        float cover = smoothstep(0.62 - 0.20 * storm, 0.80 - 0.19 * storm, dens);
        vec3 fluff = mix(vec3(0.030, 0.033, 0.078), vec3(0.125, 0.125, 0.225), smoothstep(0.40, 0.80, roll));
        fluff += vec3(0.33, 0.35, 0.47) * exp(-mr * 0.62) * smoothstep(0.36, 0.62, roll) * moon;
        fluff += vec3(0.42, 0.15, 0.12) * pow(e, 2.6) * (0.35 + 0.65 * power) * roll;
        fluff = mix(fluff, mix(vec3(0.50, 0.32, 0.50), vec3(1.0, 0.68, 0.48), smoothstep(0.38, 0.72, roll)) * (0.72 + 0.4 * e), dawn);
        // el relámpago las prende desde adentro
        float bx = W * (0.18 + 0.64 * hash(vec2(seed, 2.0)));
        float zig = bx + 34.0 * S * (soft(vec2(ip.y / (24.0 * S), seed)) - 0.5) + 10.0 * S * (hash(vec2(floor(ip.y / (6.0 * S)), seed)) - 0.5);
        float bl = abs(pc.x - zig);
        fluff += vec3(0.50, 0.50, 0.86) * bolt * exp(-abs(pc.x - bx) / (150.0 * S)) * (0.25 + 0.95 * roll);
        c = mix(c, fluff, cover * (0.93 - 0.35 * dawn));
        c += vec3(0.10, 0.10, 0.19) * bolt;
        if (bolt > 0.03) {
            float fork = bx + (ip.y - H * 0.24) * 0.72 + 22.0 * S * (soft(vec2(ip.y / (13.0 * S), seed + 5.0)) - 0.5);
            if (bl < 1.3 || (abs(pc.x - fork) < 0.9 && ip.y > H * 0.24 && ip.y < H * 0.47)) c = mix(vec3(0.62, 0.62, 1.0), vec3(1.0), bolt);
        }
        // ── reflectores: buscan en el cielo ──
        if (mood2.w > 0.01) {
            for (int i = 0; i < 4; i++) {
                float fi = float(i);
                vec2 o = vec2(W * (0.335 + 0.105 * fi), hz - 6.0 * S);
                vec2 to = mood2.xy + vec2(46.0 * sin(t * 0.7 + fi * 2.1), 30.0 * cos(t * 0.9 + fi * 1.7)) * S;
                vec2 d = normalize(to - o);
                vec2 v = pc - o;
                float s = dot(v, d);
                float y = abs(d.x * v.y - d.y * v.x);
                float wd = 2.0 * S + s * 0.050;
                if (s > 0.0 && y < wd) c += vec3(0.60, 0.72, 0.86) * mood2.w * (1.0 - 0.55 * y / wd) * 0.36 * exp(-s / (300.0 * S)) * (0.78 + 0.3 * soft(pc / (17.0 * S) - t * 0.4));
            }
        }
        c = floor(c * 26.0 + bayer4(ip)) / 26.0;

        // ── los cerros, con sus antenas ──
        float rx = ip.x + X * 0.05;
        float hill = S * (34.0 + 46.0 * soft(vec2(rx / (131.0 * S), 3.0)) + 17.0 * soft(vec2(rx / (37.0 * S), 8.0)) + 5.0 * soft(vec2(rx / (9.0 * S), 5.0)));
        if (up < hill) c = mix(mix(vec3(0.034, 0.034, 0.082), vec3(0.42, 0.28, 0.42), dawn), c, 0.10 + 0.25 * (1.0 - up / hill)) + vec3(0.10, 0.10, 0.18) * bolt;
        float mast = mod(rx, 190.0 * S) - 95.0 * S;
        if (abs(mast) < 0.8 && up < hill + 21.0 * S) c = mix(vec3(0.05, 0.05, 0.10), vec3(0.45, 0.32, 0.42), dawn);
        if (abs(mast) < 1.5 && abs(up - hill - 21.0 * S) < 1.6) c = vec3(1.0, 0.16, 0.20) * (0.25 + 0.75 * step(0.5, fract(t * 0.6 + floor(rx / (190.0 * S)) * 0.37)));

        // ── la ciudad: tres filas, con el centro más alto ──
        float mid = (pc.x / W - 0.53) / 0.27;
        float env = 0.34 + 0.66 * exp(-mid * mid);
        for (int i = 0; i < 3; i++) {
            float fi = float(i);
            float x = ip.x + X * (0.08 + 0.05 * fi) + 1000.0;
            float C = floor((i == 0 ? 17.0 : i == 1 ? 27.0 : 41.0) * S);
            float tall = S * (i == 0 ? 205.0 : i == 1 ? 158.0 : 104.0) * env;
            float id;
            vec2 f;
            float h;
            float gone;
            block(x, C, 20.0 * fi, tall, wreck * (0.35 + 0.33 * fi), id, f, h, gone);
            float r = hash(vec2(id, 20.0 * fi + 13.0));
            // remates: escalón, aguja o tanque de agua
            float cx = f.x - f.y * 0.5;
            float top = h;
            if (gone < 0.05 && h > 0.0) {
                if (r > 0.66) top += (abs(cx) < f.y * 0.28 ? 9.0 * S : 0.0) + (abs(cx) < f.y * 0.13 ? 9.0 * S : 0.0);
                else if (r > 0.42) top += abs(cx) < 0.8 ? 17.0 * S : 0.0;
                else if (r > 0.24) top += abs(cx - f.y * 0.18) < 3.0 * S ? 6.0 * S : 0.0;
            }
            // humo de los que se quebraron
            if (i > 0 && gone > 0.4) {
                float a = up - h;
                float lean = a * 0.36 + 9.0 * S * (soft(vec2(a / (24.0 * S) - t * 0.9, id)) - 0.5);
                float wd = 6.0 * S + a * 0.20;
                float pl = 1.0 - abs(cx - lean) / wd;
                if (a > 0.0 && a < 150.0 * S && pl > 0.0) {
                    float sm = soft(vec2(cx / (7.0 * S), a / (9.0 * S) - t * 2.2)) * 0.6 + 0.4 * soft(vec2(cx / (3.0 * S), a / (4.0 * S) - t * 3.6));
                    float k = pl * 1.5 + sm - 0.75 - a / (170.0 * S);
                    if (k > 0.0) c = mix(c, mix(mix(vec3(0.95, 0.40, 0.10), vec3(0.085, 0.072, 0.105), smoothstep(0.0, 24.0 * S, a)), vec3(0.34, 0.25, 0.33), dawn), clamp(k * 1.7, 0.0, 0.80) * (1.0 - 0.55 * dawn));
                }
            }
            if (up < top && f.x <= f.y) {
                float lit3 = 0.20 + 0.16 * fi;
                vec3 wall = mix(vec3(0.060, 0.060, 0.128), vec3(0.030, 0.030, 0.066), fi * 0.5) * (0.80 + 0.40 * r);
                wall = mix(wall, mix(vec3(0.56, 0.38, 0.47), vec3(0.24, 0.17, 0.29), fi * 0.5), dawn * 0.9);
                // la luna les pega en una orilla
                if (f.x < 1.0 + fi) wall += vec3(0.10, 0.12, 0.20) * (0.6 + 0.4 * fi) + vec3(0.40, 0.20, 0.10) * dawn;
                if (f.x > f.y - 2.0) wall *= 0.62;
                if (top - up < 1.0) wall += vec3(0.12, 0.13, 0.22);
                wall += vec3(0.30, 0.30, 0.48) * bolt * (0.30 + 0.22 * fi);
                // ventanas: se van apagando por cuadras
                vec2 g = i == 0 ? vec2(3.0, 4.0) : i == 1 ? vec2(4.0, 5.0) : vec2(5.0, 6.0);
                vec2 wn = floor(vec2(f.x - 2.0, up) / g);
                vec2 wf = vec2(f.x - 2.0, up) - wn * g;
                float wh = hash(wn + vec2(id * 7.0, 31.0 * fi + 3.0));
                float grid = step(hash(vec2(floor(id / 2.0), fi + 41.0)) * 0.96, power - 0.02);
                bool in_w = wf.x >= 1.0 && wf.x < g.x - 0.5 && wf.y >= 1.0 && wf.y < g.y - 1.5 && up < h - 2.0 && f.x > 2.0 && f.x < f.y - 2.0;
                if (in_w) {
                    float on = step(0.50 + 0.12 * fi, wh) * grid * (1.0 - gone);
                    float flick = wh > 0.97 ? step(0.4, fract(t * 3.0 + wh * 50.0)) : 1.0;
                    wall = mix(wall * 0.62, pane(fract(wh * 7.7)) * (0.44 + lit3), on * flick * (1.0 - 0.55 * dawn));
                    if (dawn > 0.1 && on < 0.5) wall += vec3(0.30, 0.20, 0.16) * dawn * step(0.55, wh);
                }
                // letreros
                if (i == 2 && r > 0.36 && gone < 0.1) {
                    float nx = f.x - f.y + 9.0 * S;
                    float ny = (h - up) / (6.0 * S);
                    if (nx > 0.0 && nx < 4.0 * S && ny > 1.6 && ny < 6.6) {
                        float buzz = grid * (0.75 + 0.25 * step(0.2, fract(sin(floor(t * 8.0) + id * 9.0) * 437.5)));
                        wall = fract(ny) < 0.74 && hash(vec2(floor(ny), id) + floor(nx / 2.0)) > 0.22 ? neon(hash(vec2(id, 77.0))) * buzz + 0.04 : vec3(0.02);
                    }
                }
                // el borde quebrado, todavía ardiendo
                if (gone > 0.3) {
                    float hot = soft(vec2(x / 3.4, up / 6.0 - t * 3.4)) * 0.65 + 0.35 * soft(vec2(x / 1.7, up / 3.0 - t * 5.0));
                    float a = h - up;
                    float live = 1.0 - dawn;
                    float tongue = 11.0 * S * hot * hot + 1.0;
                    if (a < tongue && hot > 0.34) wall = mix(wall, (hot > 0.66 ? vec3(1.0, 0.86, 0.42) : hot > 0.50 ? vec3(1.0, 0.52, 0.14) : vec3(0.80, 0.20, 0.07)), live);
                    else if (hot > 0.60) wall += vec3(0.70, 0.20, 0.04) * (hot - 0.55) * 2.2 * exp(-a / (26.0 * S)) * live;
                    else wall *= 0.72;
                    if (a < 0.0) wall = c;
                }
                c = wall;
                alb = wall * 0.5 + 0.045 + 0.035 * fi;
                // balizas
                if (r > 0.42 && r <= 0.66 && abs(cx) < 1.6 && top - up < 2.6) c = vec3(1.0, 0.18, 0.20) * (0.3 + 0.7 * step(0.55, fract(t * 0.8 + r * 9.0)));
            }
        }
        // ── el puente ──
        float bxp = ip.x + X * 0.24 + 40.0 * S;
        float span = 262.0 * S;
        float u = mod(bxp, span) / span;
        float cell = floor(bxp / span);
        float deck = 17.0 * S;
        // el tramo por el que salió ella ya no está
        float cut = smoothstep(0.10, 0.30, wreck) * step(W * 0.64, pc.x);
        float drop = cut * (22.0 * S * smoothstep(0.64, 0.76, pc.x / W) + 3.0 * S * soft(vec2(ip.x / 9.0, 4.0)));
        float gone2 = cut * step(0.70, pc.x / W);
        vec3 iron = mix(vec3(0.115, 0.055, 0.085), vec3(0.50, 0.22, 0.24), dawn) + vec3(0.24, 0.24, 0.36) * bolt;
        if (gone2 < 0.5) {
            float du = min(u, 1.0 - u);
            if (du < 0.018 && up < 86.0 * S) {
                c = iron * (u < 0.5 ? 0.85 : 1.25);
                if (fract(up / (15.0 * S)) < 0.16) c *= 1.35;
                if (up > 83.0 * S) c = vec3(1.0, 0.20, 0.22) * (0.35 + 0.65 * step(0.5, fract(t * 0.7 + cell * 0.5)));
                alb = vec3(0.10, 0.06, 0.08);
            }
            float sag = deck + 5.0 * S + 62.0 * S * pow(abs(u - 0.5) * 2.0, 2.0);
            float cable = up + drop * 1.6;
            if (abs(cable - sag) < 0.9) c = iron * 1.6;
            else if (cable < sag && cable > deck && mod(floor(bxp), floor(9.0 * S)) < 1.0) c = mix(c, iron * 1.2, 0.72);
            // focos de los cables
            if (abs(cable - sag) < 1.4 && mod(floor(bxp), floor(18.0 * S)) < 2.0) c = vec3(1.0, 0.86, 0.56) * (0.25 + 0.75 * power);
        }
        float dy = up - deck + drop;
        if (dy < 0.0 && dy > -5.0 * S && gone2 < 0.5) {
            c = dy > -1.2 ? iron * 1.9 : iron * (fract(bxp / (7.0 * S)) < 0.2 ? 0.5 : 0.9);
            alb = vec3(0.10, 0.06, 0.08);
        }
        if (dy >= 0.0 && dy < 2.0 && gone2 < 0.5 && cut < 0.5) {
            // los carros que alcanzan a irse
            float go = floor((bxp + t * 46.0 * S) / (13.0 * S));
            float at = bxp + t * 46.0 * S - go * 13.0 * S;
            if (hash(vec2(go, 6.0)) > 0.42 && at < 2.6) c = vec3(1.0, 0.24, 0.22);
            float go2 = floor((bxp - t * 34.0 * S) / (19.0 * S));
            if (hash(vec2(go2, 16.0)) > 0.52 && bxp - t * 34.0 * S - go2 * 19.0 * S < 2.0) c = vec3(1.0, 0.95, 0.80);
        }
        // el malecón
        if (up < 5.0 * S) {
            c = mix(vec3(0.055, 0.050, 0.085), vec3(0.36, 0.25, 0.32), dawn) * (up > 5.0 * S - 1.0 ? 1.9 : fract((ip.x + X * 0.24) / (12.0 * S)) < 0.1 ? 0.6 : 1.0);
            if (up > 3.0 * S && fract((ip.x + X * 0.24) / (24.0 * S)) < 0.09) c = vec3(1.0, 0.84, 0.50) * (0.2 + 0.8 * power);
        }
        emis = c;
    } else {
        // ── el mar: devuelve las luces, hechas tiras ──
        float v = clamp(-up / (H - hz), 0.0, 1.0);
        float rip = soft(vec2((ip.x + X * 0.4) / (9.0 + 34.0 * v), ip.y / (1.5 + 3.6 * v) - t * (1.3 + 0.8 * v)));
        float rip2 = soft(vec2((ip.x + X * 0.4) / (23.0 + 70.0 * v) + 40.0 + t * 0.25, ip.y / (3.0 + 8.0 * v) - t * 0.9));
        float wob = (rip - 0.5) * (5.0 + 26.0 * v) * S;
        float xx = pc.x + wob;
        c = mix(vec3(0.026, 0.036, 0.086), vec3(0.012, 0.030, 0.062), v);
        c = mix(c, mix(vec3(0.72, 0.42, 0.38), vec3(0.17, 0.19, 0.36), smoothstep(0.0, 0.85, v)), dawn * 0.9);
        // luces de la ciudad
        float mid = (pc.x / W - 0.53) / 0.27;
        float env = 0.34 + 0.66 * exp(-mid * mid);
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float cw = (i == 0 ? 7.0 : 17.0) * S;
            float k = floor((xx + X * 0.13) / cw);
            float h = hash(vec2(k, 53.0 + fi));
            float on = step(0.46, h) * step(hash(vec2(floor(k / 5.0), 41.0)) * 0.96, power - 0.02);
            float len = (0.25 + 0.75 * hash(vec2(k, 57.0 + fi))) * env;
            float a = on * (1.0 - smoothstep(len * 0.4, len, v)) * step(0.40, rip) * (i == 0 ? 0.42 : 0.62);
            vec3 col = i == 0 ? pane(fract(h * 9.0)) : neon(fract(h * 13.0));
            c += col * a * (1.0 - 0.7 * dawn);
        }
        // incendios
        float fx = (xx + X * 0.18) / (41.0 * S);
        float fk = floor(fx);
        float fw = 1.0 - smoothstep(0.12, 0.46, abs(fx - fk - 0.5));
        c += vec3(1.0, 0.34, 0.08) * (1.0 - dawn) * step(hash(vec2(fk, 29.0)) + 0.1, wreck) * (1.0 - smoothstep(0.05, 0.62, v)) * step(0.50, rip) * fw * 0.52;
        // el camino de la luna (o del sol)
        float path = abs(pc.x - W * 0.545 + wob * 0.6) / ((14.0 + 46.0 * v) * S);
        vec3 glint = mix(vec3(0.72, 0.76, 0.84), vec3(1.0, 0.76, 0.42), dawn);
        c += glint * (1.0 - smoothstep(0.35, 1.0, path)) * smoothstep(0.47, 0.60, rip) * (0.50 - 0.08 * dawn) * (1.0 - 0.30 * storm);
        // crestas
        float crest = smoothstep(0.70, 0.80, rip * 0.55 + rip2 * 0.55);
        c += mix(vec3(0.07, 0.13, 0.19), vec3(0.55, 0.34, 0.30), dawn) * crest * (0.35 + 0.9 * v);
        c += vec3(0.14, 0.15, 0.26) * bolt * (0.4 + rip);
        if (-up < 1.5) c += vec3(0.10, 0.12, 0.17) + vec3(0.4, 0.25, 0.15) * dawn;
        c = floor(c * 20.0 + bayer4(ip)) / 20.0;
        alb = vec3(0.10, 0.13, 0.17) * (0.35 + 0.9 * rip);
        n = normalize(vec3((rip - 0.5) * 0.9, (rip2 - 0.5) * 1.2, 1.0));
        emis = c;
    }
    // ── la lluvia ──
    if (storm > 0.02) {
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float sx = (ip.x + ip.y * (0.20 + 0.05 * fi)) / (5.0 + 3.0 * fi);
            float col = floor(sx);
            float sy = ip.y / (58.0 + 24.0 * fi) - t * (7.5 + 2.5 * fi) + hash(vec2(col, fi)) * 9.0;
            float cell = floor(sy);
            if (fract(sx) < 0.22 && hash(vec2(col, cell + 9.0 * fi)) < 0.30 * storm && fract(sy) > 0.72) emis += vec3(0.17, 0.20, 0.30) * (0.55 + 0.45 * fi + bolt);
        }
    }
}
