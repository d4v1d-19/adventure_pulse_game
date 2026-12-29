// Las entrañas de Gea: la corteza, el manto y el núcleo.
//
// mood: capa (0, 1, 2), alarma 0..1, cortina (0 abierta, 1 tapado; negativa: de luz), segundos adentro
// mood2: dónde está el nervio (xy) y cuánto brilla
float wall(float x, float k) {
    return 15.0 + 15.0 * soft(vec2(x / 61.0, 3.0 + k)) + 10.0 * soft(vec2(x / 23.0, 9.0 + k)) + 4.0 * soft(vec2(x / 7.0, 15.0 + k));
}

// una raíz gruesa que cruza la pantalla
vec4 root(vec2 q, float id, float y0, float amp, float w) {
    float x = q.x;
    float y = y0 + amp * (soft(vec2(x / 150.0, id * 7.0)) - 0.5) * 2.0 + 0.35 * amp * (soft(vec2(x / 47.0, id * 13.0)) - 0.5) * 2.0;
    float ww = w * (0.75 + 0.5 * soft(vec2(x / 36.0, id * 3.0)));
    float v = (q.y - y) / ww;
    return vec4(v, ww, abs(v) < 1.0 ? 1.0 : 0.0, x);
}
vec3 bark(vec4 r, vec2 ip, vec3 lo, vec3 mid, vec3 hi) {
    float v = r.x;
    float li = 0.62 - 0.55 * v + 0.16 * sin(r.w * 0.16 + v * 5.0 + 3.0 * soft(vec2(r.w / 17.0, v * 2.0)));
    float groove = soft(vec2(r.w / 21.0, v * 4.5 + 20.0));
    li -= groove > 0.66 ? 0.26 : 0.0;
    li = floor(li * 6.0 + bayer4(ip)) / 6.0;
    vec3 c = li < 0.5 ? mix(lo, mid, clamp(li * 2.0, 0.0, 1.0)) : mix(mid, hi, clamp(li * 2.0 - 1.0, 0.0, 1.0));
    return abs(v) > 1.0 - 1.3 / r.y ? lo * 0.35 : c;
}
float spiral(vec2 p, float r) {
    // un amonite: espiral con costillas
    float l = length(p);
    if (l > r) return -1.0;
    float a = atan(p.y, p.x);
    float s = log(max(l, 0.6) / r) * 2.4 + a / 6.2832;
    float f = fract(s);
    float rib = abs(fract(a * 2.6 + s * 2.0) - 0.5);
    return f < 0.16 ? 0.0 : 0.45 + 0.55 * (1.0 - abs(f - 0.58) * 2.0) - (rib < 0.12 ? 0.22 : 0.0);
}

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    float L = mood.x;
    float alarm = mood.y;
    vec3 c;
    float t = time;
    float X = scroll;
    vec2 nv = mood2.xy;
    float H = room.y;
    float beat = pow(max(sin(t * 3.4), 0.0), 6.0);
    float top = wall(ip.x + X, 0.0);
    float bot = H - wall(ip.x + X, 40.0) * 1.15;
    if (L < 0.5) {
        // ───── la corteza: raíces, fósiles y hongos que alumbran ─────
        float e = ip.y / H;
        c = mix(vec3(0.030, 0.050, 0.060), vec3(0.070, 0.050, 0.045), e);
        c += vec3(0.020, 0.090, 0.080) * cloud(vec2((ip.x + X * 0.1) / 90.0, ip.y / 60.0));
        // rayos de sol que se cuelan
        float ray = soft(vec2((ip.x + ip.y * 0.62 + X * 0.16) / 26.0, 4.0)) * soft(vec2((ip.x + ip.y * 0.62 + X * 0.16) / 71.0, 8.0));
        c += vec3(0.70, 0.86, 0.46) * smoothstep(0.34, 0.62, ray) * (1.0 - e) * (0.22 + 0.05 * sin(t));
        // columnas del fondo
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            float x = ip.x + X * (0.22 + 0.16 * fi);
            float cell = 118.0 - 26.0 * fi;
            float id = floor(x / cell);
            float m = mod(x, cell) - cell * (0.35 + 0.3 * hash(vec2(id, 3.0 + fi)));
            float w = (13.0 + 13.0 * hash(vec2(id, 6.0 + fi))) * (0.62 + 1.5 * pow(abs(e - 0.5) * 2.0, 2.4)) + 3.0 * soft(vec2(ip.y / 9.0, id));
            if (abs(m) < w) {
                float li = 0.5 - 0.5 * m / w;
                c = mix(vec3(0.030, 0.036, 0.046), vec3(0.090, 0.092, 0.084), floor(li * 4.0 + bayer4(ip)) / 4.0) * (0.75 + 0.5 * fi);
                // hongos de luz en las columnas
                vec2 g = vec2(m, ip.y);
                float hy = floor(ip.y / 26.0);
                vec2 mu = vec2(m - (hash(vec2(id, hy)) - 0.5) * w * 1.3, mod(ip.y, 26.0) - 13.0);
                if (hash(vec2(id + 5.0, hy)) > 0.55 && length(mu * vec2(1.0, 1.7)) < 5.0 && mu.y < 1.5) c = vec3(0.24, 0.92, 0.82) * (0.45 + 0.3 * sin(t * 1.6 + id + hy)) * (0.7 + 0.5 * fi);
            }
        }
        // raíces que cruzan
        for (int i = 0; i < 4; i++) {
            float fi = float(i);
            float k = 0.46 + 0.16 * fi;
            vec4 r = root(vec2(ip.x + X * k, ip.y), fi + 1.0, H * (0.20 + 0.21 * fi), 34.0, 6.5 + 2.2 * fi);
            if (r.z > 0.5) {
                // quedan al fondo, en penumbra: lo que estorba es lo que crece
                float dim = 0.30 + 0.105 * fi;
                c = bark(r, ip, vec3(0.13, 0.075, 0.075) * dim, vec3(0.42, 0.26, 0.18) * dim, vec3(0.78, 0.60, 0.38) * dim);
                // savia que corre hacia el nervio
                float sap = fract((ip.x + X * k) / 190.0 - t * 0.5 + fi * 0.31);
                if (abs(r.x + 0.1) < 0.24 && sap > 0.86) c = mix(c, mix(vec3(0.46, 1.0, 0.55), vec3(1.0, 0.36, 0.24), alarm), (sap - 0.86) * 6.0);
            }
        }
    } else if (L < 1.5) {
        // ───── el manto: roca derretida que hierve ─────
        vec2 u = vec2((ip.x + X * 0.25) / 74.0, ip.y / 58.0);
        vec2 wv = vec2(cloud(u * 1.3 + vec2(0.0, t * 0.10)), cloud(u * 1.3 + vec2(9.0, -t * 0.08)));
        float m = cloud(u + 1.5 * wv + vec2(t * 0.05, -t * 0.09));
        float hot = smoothstep(0.34, 0.76, m) + 0.18 * beat * alarm;
        c = mix(vec3(0.085, 0.016, 0.034), vec3(0.56, 0.115, 0.035), hot);
        c = mix(c, vec3(1.0, 0.46, 0.10), smoothstep(0.62, 0.92, m) * 0.85);
        c = mix(c, vec3(1.0, 0.86, 0.42), smoothstep(0.80, 0.98, m));
        c = floor(c * 14.0 + bayer4(ip)) / 14.0;
        // islas de roca que flotan, en dos planos
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            vec2 g = vec2(ip.x + X * (0.44 + 0.26 * fi), ip.y + 7.0 * sin(t * 0.7 + fi * 2.0));
            vec2 cell = vec2(150.0 - 24.0 * fi, 92.0);
            vec2 id = floor(g / cell);
            vec2 f = mod(g, cell) - cell * (0.34 + 0.32 * vec2(hash(id + fi), hash(id + 4.0 + fi)));
            if (hash(id + 9.0 + fi * 3.0) < 0.36) continue;
            float rx = 22.0 + 20.0 * hash(id + 12.0);
            float prof = sqrt(max(0.0, 1.0 - f.x * f.x / (rx * rx)));
            float up = 5.0 + 4.0 * soft(vec2(g.x / 6.0, id.y));
            float dn = (15.0 + 16.0 * soft(vec2(g.x / 8.0, id.y + 5.0))) * prof;
            if (abs(f.x) < rx && f.y > -up * prof && f.y < dn) {
                float k = (f.y + up * prof) / max(dn + up * prof, 1.0);
                float li = 0.86 - 0.85 * k + 0.3 * (soft(g / 5.0) - 0.5);
                vec3 st = mix(vec3(0.080, 0.045, 0.062), vec3(0.34, 0.235, 0.235), clamp(floor(li * 5.0 + bayer4(ip)) / 5.0, 0.0, 1.0));
                if (k > 0.72) st = mix(st, vec3(1.0, 0.42, 0.10), (k - 0.72) * 2.4);
                float cr = abs(soft(g / 9.0 + 30.0) - 0.5);
                if (cr < 0.035) st = vec3(1.0, 0.56, 0.16) * 0.85;
                c = st * (0.72 + 0.28 * fi);
            }
        }
        // burbujas que suben
        vec2 bg = vec2(ip.x + X * 0.6, ip.y + t * 34.0) / 37.0;
        vec2 bi = floor(bg);
        vec2 bf = (fract(bg) - 0.25 - 0.5 * vec2(hash(bi), hash(bi + 3.0))) * 37.0;
        float br = 2.0 + 4.0 * hash(bi + 6.0);
        if (hash(bi + 8.0) > 0.66 && abs(length(bf) - br) < 0.8) c = vec3(1.0, 0.80, 0.36);
    } else {
        // ───── el núcleo: luz, cristal y geometría ─────
        vec2 v = ip + 0.5 - nv;
        float r = length(v);
        float a = atan(v.y, v.x);
        float gl = exp(-r / (H * 0.62));
        c = mix(vec3(0.050, 0.030, 0.110), vec3(0.62, 0.36, 0.16), gl * 0.86);
        // rayos que giran despacio
        float ry = soft(vec2(a * 7.0 + t * 0.16 + 30.0, 2.0)) * 0.6 + soft(vec2(a * 19.0 - t * 0.22 + 90.0, 6.0)) * 0.4;
        c += vec3(0.95, 0.66, 0.30) * smoothstep(0.50, 0.86, ry) * (0.10 + 0.26 * gl);
        // alrededor de la semilla, un hueco oscuro para que se vea
        c *= 0.42 + 0.58 * smoothstep(26.0, 70.0, r);
        // una malla de triángulos que respira
        vec2 h = (ip + vec2(X * 0.12, 0.0)) / (44.0 + 3.0 * sin(t * 0.8));
        float l1 = abs(fract(h.x) - 0.5);
        float l2 = abs(fract(h.x * 0.5 + h.y * 0.866) - 0.5);
        float l3 = abs(fract(h.x * 0.5 - h.y * 0.866) - 0.5);
        float ln = max(max(l1, l2), l3);
        float run = fract(r / 130.0 - t * 0.55);
        c += vec3(0.42, 0.90, 1.0) * smoothstep(0.476, 0.497, ln) * (0.10 + 0.75 * smoothstep(0.80, 1.0, run)) * (0.4 + gl);
        // anillos de luz que laten
        c += vec3(1.0, 0.86, 0.56) * smoothstep(0.965, 1.0, 1.0 - abs(fract(r / 92.0 - t * 0.34) - 0.5) * 0.4) * 0.16;
        c = floor(c * 16.0 + bayer4(ip)) / 16.0;
        // raíces de luz: todas van a dar a la semilla
        for (int i = 0; i < 7; i++) {
            float fi = float(i);
            float a0 = -3.1416 + fi * 0.8976 + 0.16 * sin(t * 0.3 + fi);
            float da = a - a0 - 0.34 * (soft(vec2(r / 88.0 - t * 0.10, fi * 5.0)) - 0.5) - (5.0 / (r + 20.0)) * (soft(vec2(r / 24.0, fi * 9.0)) - 0.5);
            da = mod(da + 3.1416, 6.2832) - 3.1416;
            float w = 2.0 + 0.040 * r;
            float y = abs(da) * r / w;
            if (y < 1.0 && r > 22.0) {
                float p = fract(r / 62.0 + t * 0.8 + fi * 0.37);
                vec3 rt = mix(vec3(0.40, 0.22, 0.16), vec3(1.0, 0.82, 0.46), floor((1.0 - y) * 4.0 + bayer4(ip)) / 4.0);
                c = mix(c, rt * (1.0 - 0.62 * clamp(r / (H * 1.3), 0.0, 1.0)), 0.86);
                if (p > 0.84 && y < 0.5) c = vec3(1.0, 0.98, 0.84);
            }
        }
        // polvo dorado
        vec2 pg = vec2(ip.x + X * 0.3 + 6.0 * sin(t + ip.y / 19.0), ip.y + t * 8.0) / 21.0;
        vec2 pi_ = floor(pg);
        vec2 pf = abs(fract(pg) - vec2(hash(pi_), hash(pi_ + 5.0))) * 21.0;
        if (max(pf.x, pf.y) < 0.9 && hash(pi_ + 8.0) > 0.5) c = mix(c, vec3(1.0, 0.92, 0.66), 0.6 + 0.4 * sin(t * 4.0 + hash(pi_) * 30.0));
    }

    // ───── techo y piso ─────
    float dT = top - ip.y;
    float dB = ip.y - bot;
    float dw = max(dT, dB);
    if (dw > 0.0) {
        bool up = dT > dB;
        vec2 g = vec2(ip.x + X, up ? ip.y : ip.y + 71.0);
        if (L < 0.5) {
            // tierra en capas, con lo que quedó de antes
            float st = floor((dw + 5.0 * soft(vec2(g.x / 40.0, 60.0))) / 8.0);
            float h = hash(vec2(st, up ? 3.0 : 4.0));
            c = mix(vec3(0.155, 0.090, 0.075), vec3(0.330, 0.205, 0.130), h) * (0.78 + 0.34 * soft(g / 3.0));
            if (mod(dw + 5.0 * soft(vec2(g.x / 40.0, 60.0)), 8.0) < 1.0) c *= 0.55;
            vec2 id = floor(g / vec2(74.0, 30.0));
            vec2 f = mod(g, vec2(74.0, 30.0)) - vec2(20.0 + 34.0 * hash(id), 15.0);
            float k = hash(id + 6.0);
            if (k > 0.52 && dw > 4.0) {
                float am = spiral(f, 9.0 + 4.0 * hash(id + 2.0));
                if (am >= 0.0) c = mix(vec3(0.24, 0.17, 0.15), vec3(0.88, 0.80, 0.62), am);
            } else if (k < 0.20 && dw > 4.0) {
                // un hueso
                float bx = abs(f.x) - 11.0;
                float bone = min(max(bx, abs(f.y) - 2.1), min(length(vec2(bx, f.y - 2.2)), length(vec2(bx, f.y + 2.2))) - 3.1);
                if (bone < 0.0) c = vec3(0.86, 0.80, 0.66) * (f.y < 0.0 ? 1.0 : 0.72);
                else if (bone < 1.1) c *= 0.4;
            }
            if (hash(floor(g / 3.0)) > 0.985) c = vec3(0.30, 0.95, 0.86) * 0.8;
            // musgo en el borde y raicitas que cuelgan
            if (dw < 2.6 + 2.0 * soft(vec2(g.x / 3.0, 5.0))) c = mix(vec3(0.16, 0.36, 0.14), vec3(0.52, 0.76, 0.26), up ? 0.15 : 0.85);
            if (dw < 1.0) c *= up ? 0.35 : 1.15;
        } else if (L < 1.5) {
            float li = 0.62 - 0.022 * dw + 0.5 * (soft(g / 7.0) - 0.5);
            vec2 toc; vec2 cid;
            vec2 v2 = vor(g / 17.0, toc, cid);
            li += (hash(cid) - 0.5) * 0.35 - (v2.y - v2.x < 0.10 ? 0.6 : 0.0);
            c = mix(vec3(0.060, 0.035, 0.055), vec3(0.30, 0.215, 0.225), clamp(floor(li * 5.0 + bayer4(ip)) / 5.0, 0.0, 1.0));
            if (v2.y - v2.x < 0.085 && soft(g / 31.0 + 4.0) > 0.46) c = vec3(1.0, 0.52, 0.14) * (0.75 + 0.25 * sin(t * 3.0 + g.x / 9.0));
            if (dw < 1.6) c = vec3(1.0, 0.50, 0.14) * 0.9;
        } else {
            // agujas de cristal
            float cell = 15.0;
            float id = floor(g.x / cell);
            float fx = mod(g.x, cell) / cell - 0.5;
            float tall = (up ? top : room.y - bot) * (0.55 + 0.55 * hash(vec2(id, up ? 2.0 : 5.0)));
            float edge = (up ? ip.y : room.y - ip.y);
            float tip = tall * (1.0 - abs(fx) * 1.5);
            vec3 k0 = hash(vec2(id, 8.0)) > 0.5 ? vec3(0.34, 0.74, 0.92) : vec3(0.80, 0.52, 0.92);
            if (edge < tip) {
                float face = fx < -0.12 ? 0.95 : fx < 0.18 ? 0.62 : 0.34;
                c = k0 * face * (0.45 + 0.65 * edge / tall) + vec3(1.0, 0.86, 0.6) * 0.30 * edge / tall;
                if (abs(fx + 0.12) < 0.045 || tip - edge < 1.2) c = vec3(0.92, 0.98, 1.0);
            }
        }
    } else if (L < 0.5) {
        // raicitas que cuelgan del techo
        float id = floor((ip.x + X) / 9.0);
        float len = 10.0 + 26.0 * hash(vec2(id, 70.0));
        float hx = mod(ip.x + X, 9.0) - 4.0 - 1.6 * sin((ip.y - top) / 6.0 + t * 1.5 + id);
        if (hash(vec2(id, 71.0)) > 0.45 && ip.y - top < len && abs(hx) < 0.8) c = mix(vec3(0.34, 0.22, 0.15), vec3(0.36, 0.60, 0.24), (ip.y - top) / len);
    }
    // la luz del nervio alumbra la cueva
    float ln2 = length(ip + 0.5 - nv);
    vec3 nc = L < 0.5 ? vec3(0.50, 1.0, 0.50) : L < 1.5 ? vec3(1.0, 0.72, 0.30) : vec3(1.0, 0.90, 0.60);
    float much = L < 1.5 ? 1.0 : 0.22;
    c += much * (nc * c * mood2.z * 1.5 * exp(-ln2 / 80.0) + nc * mood2.z * 0.13 * exp(-ln2 / 60.0));
    c = mix(c, c * vec3(1.25, 0.70, 0.66), alarm * (0.30 + 0.35 * beat));
    // la cortina: negra al entrar, de luz al salir
    float cu = abs(mood.z);
    if (cu > 0.0) {
        vec2 o = ip + 0.5 - room * vec2(0.5, 0.5);
        float far = length(room) * 0.62;
        float ed = length(o) + 9.0 * soft(vec2(atan(o.y, o.x) * 6.0 + 20.0, t * 3.0));
        if (mood.z > 0.0) { if (ed > far * (1.0 - cu)) c = vec3(0.010, 0.0, 0.024); }
        else if (ed < far * cu * 1.15) c = mix(nc * 0.72, vec3(1.0), 0.30 * exp(-ed / 60.0));
    }
    emis = c;
}
