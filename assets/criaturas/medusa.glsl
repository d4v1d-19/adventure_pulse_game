// La Medusa de la Nebulosa Coral: gelatina, luz propia y un ojo que no parpadea.
//
// p0: latido 0..1, ángulo hacia donde mira, brazos vivos 0..1 (0 = desprotegida), escala
// p1: destello 0..1, parte (0 campana, 1 un brazo), vida 0..1, furia 0..1
// Un brazo es un árbol de tramos: p2.x tramos (hasta 10)
// pts i: tramo (de x, de y, a x, a y); pts i+10: (radio, radio, golpe 0..1, punta: 0 no, 1..2 cuánto brilla)
vec3 gel(float i) { return pick(i, h3(26.,7.,46.), h3(62.,14.,82.), h3(110.,26.,118.), h3(168.,46.,146.), h3(224.,86.,168.), h3(255.,150.,196.), h3(255.,224.,234.)); }
vec3 lumo(float k) { return k > 0.86 ? h3(244., 255., 250.) : k > 0.64 ? h3(150., 255., 240.) : k > 0.42 ? h3(64., 206., 230.) : k > 0.22 ? h3(38., 118., 196.) : h3(34., 48., 128.); }
vec3 ira(float k) { return k > 0.86 ? h3(255., 252., 226.) : k > 0.64 ? h3(255., 214., 120.) : k > 0.42 ? h3(255., 120., 86.) : k > 0.22 ? h3(222., 40., 84.) : h3(112., 12., 66.); }

void brazo(vec2 q, float px, vec2 ip) {
    float t = time;
    int n = int(p2.x);
    float d = 1e3; vec3 nn = vec3(0.0, 0.0, 1.0); vec2 st = vec2(0.0); float ao = 0.0;
    float who = 0.0; float hit = 0.0;
    vec4 bulb = vec4(0.0);
    for (int i = 0; i < 10; i++) {
        if (i >= n) break;
        vec4 a = pts[i];
        vec4 b = pts[i + 10];
        float d2; vec3 n2; vec2 s2;
        limb(q, a.xy, a.zw, b.x, b.y, d2, n2, s2);
        if (d2 < d) { st = s2; who = float(i); hit = b.z; }
        if (d > 900.0) { d = d2; nn = n2; } else join(d, nn, ao, d2, n2, 2.2);
        if (b.w > 0.5) {
            float l = length(q - a.zw);
            float r = 2.7 + 0.9 * (b.w - 1.0) + 0.4 * sin(t * 6.0 + who);
            if (l < r + 2.2) bulb = vec4(q - a.zw, r, b.w);
        }
    }
    vec4 o = vec4(0.0);
    if (d < 0.0) {
        float k = tone(nn, ao * 0.5, ip);
        vec3 c = gel(tint(k * 0.92 + 0.1, ip));
        // ventosas de un lado y un nervio de luz que viaja a la punta
        float s = who + st.x;
        if (st.y > 0.32 && fract(st.x * 2.0 + 0.25) < 0.46) c = gel(tint(k + 1.8, ip));
        float run = fract(s * 0.21 - t * 0.55);
        if (abs(st.y + 0.12) < 0.24) c = mix(c, lumo(0.30 + 0.62 * exp(-run * 5.0)), 0.75);
        if (d > -1.0 * px) c = gel(0.0);
        o = vec4(mix(c, vec3(1.0), 0.6 * hit), 1.0);
    } else if (d < 1.6 * px) {
        o = vec4(gel(0.0), 0.55);
    }
    if (bulb.w > 0.5) {
        float l = length(bulb.xy);
        if (l < bulb.z) {
            float k = 1.15 - 0.62 * l / bulb.z - 0.10 * (bulb.x + bulb.y) + 0.3 * (bulb.w - 1.0);
            o = vec4(mix(lumo(k), ira(k), clamp(bulb.w - 1.0, 0.0, 1.0)), 1.0);
        } else if (o.a < 0.5) o = vec4(lumo(0.4), 0.30 * (1.0 - (l - bulb.z) / 2.2));
    }
    if (o.a < 0.02) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), o.a);
}

void main() {
    vec2 ip = floor(uv * size);
    float K = p0.w;
    vec2 q = (ip + 0.5 - org) / K;
    float px = 1.0 / K;
    if (p1.y > 0.5) { brazo(q, px, ip); return; }
    float t = time;
    float beat = p0.x;
    float bare = 1.0 - clamp(p0.z * 3.0, 0.0, 1.0);
    float rage = p1.w;
    vec4 o = vec4(0.0);
    // se encoge a lo largo y se abre a lo ancho con cada latido
    float W = 21.5 * (1.0 + 0.10 * beat);
    float L = 25.0 * (1.0 - 0.09 * beat);
    const float X0 = -7.0;

    // ───── cintas de la boca, colgando detrás de los brazos ─────
    for (int i = 0; i < 5; i++) {
        float fi = float(i) - 2.0;
        float s = (X0 - q.x) / (34.0 + 5.0 * sin(fi * 2.3));
        if (s < 0.0 || s > 1.0) continue;
        float y = fi * 6.0 * (1.0 - 0.25 * s) + (2.0 + 7.0 * s) * sin(s * 6.5 - t * 2.6 + fi * 1.9);
        float w = (3.6 - 2.6 * s) * (0.75 + 0.35 * sin(q.x * 1.3 + t * 3.0 + fi));
        float v = (q.y - y) / max(w, 0.5);
        if (abs(v) < 1.0) {
            vec3 c = gel(tint(3.9 - 1.5 * v - 1.6 * s, ip));
            if (abs(v) < 0.25) c = mix(c, lumo(0.7 - 0.5 * s), 0.6);
            o = vec4(c, 0.86 - 0.45 * s);
        }
    }

    // ───── la campana ─────
    float u = (q.x - X0) / L;
    float h = u >= 0.0 ? W * pow(max(1.0 - pow(min(u, 1.0), 2.15), 0.0), 0.56) : W;
    // el faldón: ondas que salen de la orilla
    float lip = 6.5 + 2.4 * abs(sin(q.y * 0.42 + t * 1.7)) + 1.2 * sin(q.y * 0.9 - t * 2.3);
    bool dome = u >= 0.0 && u < 1.0 && abs(q.y) < h;
    bool skirt = q.x < X0 + 0.5 && q.x > X0 - lip && abs(q.y) < W - 0.45 * (X0 - q.x);
    if (skirt) {
        float s = (X0 - q.x) / lip;
        float f = sin(q.y * 0.84 + t * 1.7);
        vec3 c = gel(tint(3.2 + 1.3 * f - 0.6 * s, ip));
        float a = 0.90 - 0.42 * s;
        if (s > 1.0 - 1.4 / lip) { c = gel(6.0); a = 0.95; }
        o = vec4(mix(o.rgb, c, o.a > 0.0 ? a : 1.0), max(o.a, a));
    }
    if (dome) {
        float v = q.y / h;
        vec3 n = normalize(vec3(u * u * 1.05 - 0.10, v * 0.96, sqrt(max(0.02, 1.0 - v * v)) * 0.95));
        float k = tone(n, 0.0, ip);
        float edge = min(h - abs(q.y), (1.0 - u) * L);
        vec3 c = gel(tint(k * 0.86 + 0.25, ip));
        float a = 0.93;
        // manchas de luz en la piel
        vec2 g = vec2(u * 6.0, asin(clamp(v, -1.0, 1.0)) * 4.0);
        vec2 gi = floor(g);
        float gd = length(fract(g) - 0.3 - 0.4 * vec2(hash(gi + 3.0), hash(gi + 11.0)));
        if (gd < 0.20 && hash(gi) > 0.35) c = mix(gel(6.0), lumo(0.8), 0.5 + 0.5 * sin(t * 3.0 + hash(gi) * 20.0));
        // canales que van de la punta a la orilla
        float ca = abs(fract((asin(clamp(v, -1.0, 1.0)) / 3.1416 + 0.5) * 9.0) - 0.5);
        if (ca < 0.06 && u < 0.86) c = gel(tint(k * 0.86 + 1.7, ip));
        // por adentro es casi transparente
        vec2 e = (q - vec2(3.4, 0.0)) / vec2(12.6, 14.6 + 1.5 * beat);
        float il = length(e);
        if (il < 1.0) {
            c = mix(h3(38., 8., 66.), h3(116., 26., 118.), clamp(il * il + (bayer4(ip) - 0.5) * 0.35, 0.0, 1.0));
            c = mix(c, mix(lumo(0.3), ira(0.2), bare), 0.35 * (1.0 - il) * (0.7 + 0.3 * beat));
            a = 0.97;
            // cuatro órganos en herradura que se encienden por turno
            for (int i = 0; i < 4; i++) {
                float fi = float(i);
                vec2 oc = vec2(9.5 - 3.4 * abs(fi - 1.5), (fi - 1.5) * 6.6);
                vec2 w = q - oc;
                float l = length(w);
                float on = 0.42 + 0.46 * pow(0.5 + 0.5 * sin(t * 3.2 - fi * 1.3), 3.0) + 0.2 * rage;
                if (abs(l - 2.7) < 1.0 && w.x > -2.0) c = mix(lumo(on), ira(on), max(rage, bare * 0.6));
            }
        }
        // brillo húmedo
        if (length((q - vec2(6.0, -W * 0.60)) / vec2(5.4, 1.7)) < 1.0) c = mix(c, vec3(1.0), 0.72);
        if (length((q - vec2(13.0, -W * 0.40)) / vec2(1.8, 1.0)) < 1.0) c = mix(c, vec3(1.0), 0.6);
        if (edge < 1.0 * px) { c = gel(0.0); a = 1.0; }
        else if (edge < 2.2) c = gel(tint(k * 0.7 + 2.0, ip));
        o = vec4(c, a);
    }
    // la orilla: un collar de luces que se persiguen
    if (abs(q.x - X0) < 1.7 && abs(q.y) < W - 0.8) {
        float b = abs(q.x - X0) < 1.0 ? 1.0 : 0.0;
        o = vec4(gel(1.0 + 2.0 * b), 1.0);
        float m = q.y / 4.3;
        float f = fract(m) - 0.5;
        if (length(vec2((q.x - X0), f * 4.3)) < 1.5) {
            float on = 0.35 + 0.65 * pow(0.5 + 0.5 * sin(floor(m) * 0.9 - t * 6.0), 2.0);
            o.rgb = mix(lumo(on), ira(on), rage);
        }
    }
    // ───── el ojo: el corazón de la criatura ─────
    vec2 e = q - vec2(-0.6, 0.0);
    float l = length(e);
    float R = 6.6 + 0.6 * beat + 1.0 * bare;
    if (l < R + 1.4) {
        vec2 lk = vec2(cos(p0.y), sin(p0.y));
        vec3 c = gel(0.0);
        if (l < R) {
            float k = 1.02 - 0.66 * l / R + (soft(vec2(atan(e.y, e.x) * 3.0, l * 0.6 - t * 1.6)) - 0.5) * 0.5 + 0.16 * beat;
            c = mix(lumo(k), ira(k), max(bare, rage * 0.6));
            vec2 z = rot(e - lk * 1.5, -p0.y);
            // pupila de cabra, atravesada
            if (length(z / vec2(1.5, 3.7)) < 1.0) c = h3(18., 4., 34.);
            if (length(e - vec2(-2.0, -2.4)) < 1.2) c = vec3(1.0);
            // con brazos vivos, un párpado de gelatina lo protege
            if (bare < 0.5 && l > R - 1.5) c = gel(4.0);
        }
        o = vec4(c, 1.0);
    }
    if (o.a < 0.02) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), o.a);
}
