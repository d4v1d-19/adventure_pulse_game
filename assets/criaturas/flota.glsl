// Tus otras versiones, de cerca: la nave que habrías volado en cada realidad. Todas llevan el mismo
// Pulso en el pecho; por eso se sabe que eres tú.
//
// p0: ángulo, píxeles por unidad (en vuelo es 1), cuál, ladeo -1..1
//     (1 la de la noche, 2 la de la guerra, 3 la de los dinosaurios, 4 la del trono, 5 la de papel,
//      6 la de luz, 7 la del reloj)
// p1: destello, daño 0..1, motor 0..1, carga 0..1
// p2: armas afuera 0..1, deshecha 0..1, pintura (0 la suya, 2 reverso, 3 sombra, 4 a tinta: todo en
//     grises menos el Pulso), opacidad
float cap(vec2 p, vec2 a, vec2 b) { vec2 ab = b - a; float t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0); return length(p - a - ab * t); }
float tubo(float y, float w) { float k = y / w; return sqrt(max(1.0 - k * k, 0.0)) * w; }
float hump(float d, float w) { float t = clamp(d / w, 0.0, 1.0); return sqrt(t * (2.0 - t)) * w; }
bool es(float k, float n) { return abs(k - n) < 0.5; }
// grosor de una junta: nunca menos de medio píxel
float fino() { return 0.62 / p0.y; }
// en vuelo mide veinte píxeles: las juntas y los tramados se vuelven ruido, así que se apagan
float cerca(float n) { return mix(1.0, n, smoothstep(1.2, 2.6, p0.y)); }
bool lejos() { return p0.y < 1.7; }

// Materiales: 0 casco, 1 adorno, 2 vidrio, 3 fierro, 4 fuego, 5 el Pulso, 6 tela o piel, 7 crema o hueso.
// Cada nave devuelve la altura en unidades (menor que 0: aquí no hay nave); n: tono, o: luz propia.
float g_m; float g_n; float g_o;
void pon(inout float h, float k, float m, float n, float o) { if (k > h) { h = k; g_m = m; g_n = n; g_o = o; } }
void pulso_en(vec2 q, float x, float r, inout float h, float k) {
    float l = length(q - vec2(x, 0.0));
    if (l > r) return;
    if (l > r * 0.70) pon(h, k + 0.4, 3.0, fract(atan(q.y, q.x - x) * 0.9549 + time * 0.35) < 0.3 ? 0.45 : 0.85, 0.0);
    else { h = max(h, k); g_m = 5.0; g_n = l / r * 1.4; g_o = 1.0; }
}

// ── 1 · la de la noche: una luna creciente que no duerme ──
float luna(vec2 q) {
    float y = abs(q.y); float x = q.x; float h = -1.0; float L = fino();
    float a = 10.2 - length(vec2(x + 1.5, y));
    float b = length(vec2(x - 4.2, y)) - 9.2;
    if (a > 0.0 && b > 0.0) {
        float e = min(a, b);
        float an = atan(y, -x - 1.5);
        float k = 0.8 + hump(e, 2.6) * 0.72;
        float n = 1.0 + 0.10 * (hash(vec2(floor(an * 3.1), floor(b * 0.45))) - 0.5);
        // placas en abanico
        if (abs(fract(an * 3.1) - 0.5) > 0.5 - L * 0.42) n = 0.55;
        if (abs(b - 3.4) < L * 0.7) n = 0.60;
        // cráteres
        for (int i = 0; i < 4; i++) {
            float f = float(i);
            vec2 c = vec2(-1.5, 0.0) + (8.4 - 0.5 * mod(f, 2.0)) * vec2(-cos(0.22 + 0.36 * f), sin(0.22 + 0.36 * f));
            float r = 0.95 - 0.13 * f; float l = length(vec2(x, y) - c);
            if (l < r) { k -= cerca(1.0) * 0.35 * (1.0 - l / r) + 0.1; n *= 0.80; } else if (l < r + 0.28) n *= 1.22;
        }
        pon(h, k, 0.0, cerca(n), 0.0);
        // el filo de adentro, de oro
        if (b < 1.05) pon(h, k + 0.25, 1.0, b > 1.05 - L * 1.3 ? 0.45 : 1.15, p1.w > 0.5 ? 1.0 : 0.0);
        // ventanitas con alguien despierto
        if (abs(b - 2.2) < 0.34 && fract(an * 6.2 + 0.25) < 0.42 && an < 1.35 && !lejos()) { g_m = 4.0; g_n = 1.0; g_o = hash(vec2(floor(an * 6.2 + 0.25), sign(q.y))) > 0.3 ? 1.0 : 0.0; if (g_o < 0.5) { g_m = 3.0; g_n = 0.4; } }
    }
    // una estrella cosida en cada cuerno
    vec2 s = vec2(x + 0.2, y - 8.6); float sr = length(s); float sa = atan(s.y, s.x);
    if (sr < 1.05 + 0.75 * abs(cos(sa * 2.0 + time * 0.0))) pon(h, 2.7 - 0.35 * sr, 1.0, 1.25, sr < 0.5 ? 1.0 : 0.0);
    // cuerpo: una gota con anillos
    float w = x > 1.0 ? 2.35 * pow(max(1.0 - (x - 1.0) / 9.0, 0.0), 0.78) : 2.35 - 0.10 * (1.0 - x);
    if (x > -8.6 && x < 10.0 && y < w) {
        float k = 1.8 + tubo(y, w) * 0.95; float n = 1.08; float m = 0.0;
        if (abs(x + 2.6) < L || abs(x + 5.0) < L || abs(x - 7.3) < L * 1.3) n = 0.42;
        if (x > 7.3) m = 1.0;
        if (x < -6.4) { m = 3.0; n = fract(x * 1.3) < 0.28 ? 0.5 : 0.95; }
        if (y < 0.36 && x < 0.2 && x > -6.4) { k += 0.35; n = 1.18; }
        pon(h, k, m, n, 0.0);
        // los faros: dos ojos con sueño
        vec2 e = (vec2(x, y) - vec2(7.0, 0.62)) / vec2(0.72, 0.46);
        float lid = 0.15 + 0.85 * smoothstep(0.02, 0.10, abs(fract(time * 0.21) - 0.5));
        if (dot(e, e) < 1.0 && !lejos()) { g_m = e.x < -1.0 + 2.0 * (1.0 - lid) + 0.55 ? 0.0 : 4.0; g_n = 0.8; g_o = g_m > 3.0 ? 1.0 : 0.0; }
    }
    // el farol: vidrio cálido con su armazón
    vec2 c = (q - vec2(3.2, 0.0)) / vec2(2.55, 1.50); float l = length(c);
    if (l < 1.0) {
        float k = 3.2 + hump(1.0 - l, 1.0) * 1.7;
        if (l > 0.82) pon(h, k, 1.0, 0.85, 0.0);
        else { pon(h, k, 2.0, 1.0, 0.0); if (abs(x - 1.9) < L || abs(x - 4.5) < L) { g_m = 1.0; g_n = 0.8; } }
    }
    pulso_en(q, -1.7, 1.55, h, 3.2);
    return h;
}

// ── 2 · la de la guerra: tela, madera y parches ──
float guerra(vec2 q) {
    float yy = q.y; float y = abs(yy); float x = q.x; float h = -1.0; float L = fino();
    float t = time;
    // ala de abajo, en sombra
    vec2 d = abs(vec2(x + 2.9, y)) - vec2(1.95, 10.4);
    float e = -max(max(d.x, d.y), (d.x + d.y + 0.9) * 0.7071);
    if (e > 0.0) {
        float k = 0.5 + hump(e, 0.9) * 0.6; float n = 0.80;
        if (abs(fract(y / 2.05) - 0.5) > 0.5 - L * 0.5) n = 0.52;
        pon(h, k, y > 6.9 && y < 8.5 ? 7.0 : 0.0, y > 6.9 && y < 8.5 ? 0.78 : cerca(n) * (lejos() ? 0.78 : 1.0), 0.0);
        if (x < -4.0) g_n *= 0.8;
    }
    // las toberas que le pusieron después
    float ty = abs(y - 3.7);
    if (x > -7.4 && x < -4.6 && ty < 1.05) { pon(h, 0.9 + tubo(ty, 1.05), 3.0, fract(x * 1.2) < 0.26 ? 0.5 : 0.95, 0.0); if (x < -6.9) { g_m = 4.0; g_o = ty < 0.75 ? 1.0 : 0.0; } }
    // tirantes y montantes
    if (!lejos() && min(cap(vec2(x, y), vec2(-2.2, 3.0), vec2(2.6, 9.0)), cap(vec2(x, y), vec2(-2.2, 9.0), vec2(2.6, 3.0))) < max(0.12, L * 0.6)) pon(h, 2.0, 3.0, 1.1, 0.0);
    for (int i = 0; i < 2; i++) { float sy = 3.2 + 5.9 * float(i); if (cap(vec2(x, y), vec2(-2.6, sy), vec2(2.4, sy)) < 0.34) pon(h, 2.2, 7.0, 0.8, 0.0); }
    // fuselaje: costillas bajo la lona
    float w = x < -1.0 ? 2.3 + 0.115 * (x + 1.0) : 2.3;
    if (x > -10.2 && x < 6.6 && y < w) {
        float r = fract(x / 1.55);
        float n = 1.05 - 0.14 * abs(r - 0.5) * 2.0;
        if (r < L * 0.9) n = 0.60;
        pon(h, 1.7 + tubo(y, w) * 0.92, 0.0, cerca(n), 0.0);
        if (x < -6.2 && x > -7.6) { g_m = 7.0; g_n = 1.0; }
        if (abs(y - w * 0.62) < L * 0.6 && x < -2.6 && !lejos()) g_n = 0.55;
    }
    // cola
    if (x < -8.4 && x > -12.0) {
        float ct = 4.9 - 0.36 * max(0.0, -x - 9.6) * max(0.0, -x - 9.6);
        if (y < ct && x > -11.8 + 0.09 * y * y) { pon(h, 1.3 + hump(ct - y, 0.7) * 0.4, y > 3.0 ? 7.0 : 0.0, abs(fract(y / 1.5) - 0.5) > 0.5 - L * 0.6 ? 0.6 : 1.0, 0.0); }
        if (y < 0.34 && x < -8.4) pon(h, 3.6, 1.0, 1.1, 0.0);
    }
    // motor de estrella
    if (x > 6.0 && x < 9.7) {
        float mw = 3.15 - 0.9 * smoothstep(8.6, 9.7, x);
        if (y < mw) {
            float f = fract(y * 0.72 + 0.1);
            pon(h, 2.1 + tubo(y, mw) * 0.85, x > 8.7 ? 1.0 : 3.0, x > 8.7 ? 1.05 : cerca(f < 0.30 ? 0.42 : (fract(x * 2.2) < 0.35 ? 0.75 : 1.08)), 0.0);
        }
    }
    // hélice
    float spin = 6.4 * abs(sin(t * 23.0));
    if (abs(x - 10.35) < 0.42 && y < 6.4) {
        if (y < spin) pon(h, 2.0, y > spin - 1.5 ? 7.0 : 3.0, 1.1, 0.0);
        else if (abs(x - 10.35) < 0.24 && fract(y * 0.8 + t * 9.0) < 0.5) pon(h, 0.4, 3.0, 0.9, 0.0);
    }
    if (length((q - vec2(10.4, 0.0)) / vec2(1.7, 0.95)) < 1.0) pon(h, 3.4, 1.0, 1.2, 0.0);
    // ala de arriba
    d = abs(vec2(x - 3.4, y)) - vec2(2.35, 12.7);
    e = -max(max(d.x, d.y), (d.x + d.y + 1.3) * 0.7071);
    if (e > 0.0) {
        float rib = fract(y / 2.1);
        float k = 3.4 + hump(e, 1.1) * 0.75 - 0.28 * sin(rib * 3.1416);
        float n = 1.08; float m = 0.0;
        if (rib < L * 0.55 || rib > 1.0 - L * 0.55) n = 0.66;
        if (abs(x - 4.7) < L * 0.6) n = 0.72;
        if (y > 8.3 && y < 10.2) { m = 7.0; n = abs(y - 9.25) > 0.95 - L * 1.1 ? 0.6 : 1.05; }
        n = cerca(n);
        if (lejos()) k = 3.4 + hump(e, 1.1) * 0.75;
        pon(h, k, m, n, 0.0);
        if (!lejos()) {
        // un parche cosido de un lado, y agujeros viejos del otro
        vec2 z = vec2(x - 3.0, yy + 5.6); z = rot(z, 0.28); vec2 az = abs(z);
        if (max(az.x, az.y) < 1.15) { g_m = 7.0; g_n = 0.86; if (max(az.x, az.y) > 0.90 && fract((z.x + z.y) * 1.3) < 0.5) g_n = 0.45; }
        for (int i = 0; i < 3; i++) { vec2 bh = vec2(2.2 + 1.0 * float(i), 4.6 + 1.1 * float(i) - 0.5 * float(i * i)); float r = length(vec2(x, yy) - bh); if (r < 0.34) { g_m = 3.0; g_n = 0.2; } else if (r < 0.62) g_n *= 0.70; }
        // la escarapela: un corazón en su disco
        vec2 f = vec2(x - 3.4, y - 6.5 - 0.0); float r2 = length(f);
        if (r2 < 1.55 && yy > 0.0) { g_m = 7.0; g_n = r2 > 1.55 - L * 1.4 ? 0.5 : 1.1; vec2 c = f / 0.92; c = vec2(c.y, c.x + 0.12); float hh = c.x * c.x + (c.y - 0.75 * sqrt(abs(c.x))) * (c.y - 0.75 * sqrt(abs(c.x))); if (hh < 0.62) { g_m = 5.0; g_n = 0.7; g_o = 0.0; } }
        }
    }
    // la cabina, el piloto con sus gafas y la bufanda
    vec2 c = (q - vec2(-1.7, 0.0)) / vec2(2.0, 1.55); float l = length(c);
    if (l < 1.0) pon(h, 3.0 + (l > 0.78 ? 0.7 : 0.0), 3.0, l > 0.78 ? 0.9 : 0.25, 0.0);
    float hd = length((q - vec2(-1.9, 0.0)) / vec2(0.92, 0.86));
    if (hd < 1.0) { pon(h, 4.2 + hump(1.0 - hd, 1.0), 7.0, 0.72, 0.0); if (x > -1.55 && y < 0.62) { g_m = 2.0; g_n = 1.0; } }
    float sy = 0.42 * sin(x * 1.1 + t * 11.0) * clamp((-2.6 - x) * 0.4, 0.0, 1.0);
    if (x < -2.5 && x > -7.4 && abs(yy - sy) < 0.52 - 0.05 * (-2.5 - x)) pon(h, 4.4, 1.0, 1.0 + 0.3 * sin(x * 1.1 + t * 11.0 + 1.5), 0.0);
    // las ametralladoras: se adelantan al abrirse
    float gx = 6.4 + 2.6 * p2.x;
    if (abs(y - 1.35) < 0.46 && x > 0.4 && x < gx) pon(h, 5.0 + tubo(y - 1.35, 0.46), 3.0, x > gx - 0.7 ? 1.3 : (x > gx - 3.4 && fract(x * 1.5) < 0.34 ? 0.35 : 0.95), 0.0);
    pulso_en(q, -4.9, 1.15, h, 3.6);
    return h;
}

// ── 3 · la de los dinosaurios: una fiera con montura ──
float fiera(vec2 q) {
    float yy = q.y; float x = q.x; float L = fino(); float t = time; float h = -1.0;
    // aletea: las puntas van y vienen
    float ya = abs(yy); float beat = sin(t * 5.2);
    x -= beat * 0.95 * smoothstep(2.5, 13.0, ya) * smoothstep(2.5, 13.0, ya) * 1.5;
    float y = ya * (1.0 + 0.035 * beat);
    if (y > 1.8 && y < 13.8) {
        float f = y < 7.2 ? 2.6 + (y - 1.8) * 0.62 : 5.95 - (y - 7.2) * 1.62;
        float nn = (y - 1.8) / 3.93; float b = -7.4 + 2.6 * sin(3.1416 * fract(nn)) + 0.10 * y;
        if (x > b && x < f) {
            float lead = (f - x) * (y < 7.2 ? 0.85 : 0.53);
            float u = (x - b) / max(f - b, 0.1);
            float bone = min(min(cap(vec2(x, y), vec2(4.4, 7.0), vec2(-7.0, 5.75)), cap(vec2(x, y), vec2(4.4, 7.0), vec2(-6.6, 9.65))), cap(vec2(x, y), vec2(4.2, 7.2), vec2(-3.4, 13.6)));
            // piel tirante entre los dedos, con venas y luz que la cruza
            float vein = abs(soft(vec2(x * 0.9 + 4.0, y * 1.1)) - 0.5);
            float n = 0.66 + 0.42 * (1.0 - u) + 0.10 * soft(vec2(x, y) * 2.3);
            if (vein < 0.035 && !lejos()) n *= 0.74;
            pon(h, 0.7 + 0.5 * min(bone, 1.4) * 0.35, 6.0, n, 0.0);
            if (x - b < 0.36) g_n *= 0.62;
            if (bone < 0.40 && (!lejos() || y > 8.0)) pon(h, 1.35 + tubo(bone, 0.40) * 0.7, 0.0, 0.92, 0.0);
            if (lead < 1.35) pon(h, 1.8 + tubo(lead - 0.62, 0.78) - 0.05 * y, 0.0, cerca(abs(fract(y * 0.8 + lead) - 0.5) < 0.10 ? 0.72 : 1.10), 0.0);
        }
    }
    x = q.x; y = ya;
    // garras de la muñeca
    vec2 wr = vec2(x - beat * 0.35, y);
    for (int i = 0; i < 3; i++) { float k = float(i); vec2 a = vec2(5.2, 7.0 + 0.55 * k); vec2 b = a + vec2(2.9 - 0.5 * k, 0.35 + 0.5 * k); float u = clamp((wr.x - a.x) / (b.x - a.x), 0.0, 1.0); float r = 0.46 * (1.0 - 0.8 * u); float d = cap(wr, a, b); if (d < r) pon(h, 2.2 + tubo(d, r), 7.0, 1.15, 0.0); }
    // cola con punta de lanza: ondea
    if (x < -5.5 && x > -15.4) {
        float s = 0.9 * sin(x * 0.45 + t * 3.0) * smoothstep(-6.0, -14.0, x); float v = abs(yy - s);
        float w = 0.55 + 0.17 * (x + 14.6);
        if (x < -11.4) w = max(w, 2.3 * (1.0 - abs(x + 12.9) / 2.2));
        if (v < w) { pon(h, 1.4 + tubo(v, w) * 0.7, x < -11.2 ? 6.0 : 0.0, x < -11.2 ? 1.05 : (fract(x * 0.8) < 0.24 ? 0.70 : 1.0), 0.0); if (v < L * 0.8 && x < -11.2) g_n = 0.6; }
    }
    // cuerpo con escamas
    float w = 3.15 * sqrt(max(1.0 - (x - 0.0) * (x - 0.0) / 72.0, 0.0));
    if (y < w) {
        vec2 g = vec2(x / 1.05 + 0.5 * mod(floor(y / 0.72), 2.0), y / 0.72); vec2 f = fract(g) - vec2(0.5, 0.5);
        float n = 1.02 + 0.16 * (hash(floor(g) + 9.0) - 0.5);
        if (f.x < -0.5 + 0.28 + abs(f.y) * 0.5) n *= 0.66;
        pon(h, 2.0 + tubo(y, w) * 0.95, 0.0, cerca(n), 0.0);
    }
    // cuello y cabeza
    float open = 0.35 * p2.x + 0.65 * p1.w;
    if (x > 5.0 && x < 14.8) {
        float hw = x > 7.4 ? 2.55 * pow(max(1.0 - (x - 7.4) / 7.3, 0.0), 0.86) : 1.75 + 0.33 * (x - 5.0);
        float jaw = x > 9.6 ? open * (x - 9.6) * 0.30 : 0.0;
        if (y < hw + jaw) {
            if (y < jaw) pon(h, 1.0, 4.0, 1.0, 1.0);
            else {
                float v = y - jaw;
                pon(h, 2.7 + tubo(v, max(hw, 0.2)) * 0.9, x > 10.0 ? 7.0 : 0.0, 1.10, 0.0);
                if (x > 10.0 && x < 10.0 + L * 1.6) g_n = 0.5;
                if (abs(x - 11.6) < 0.32 && abs(v - 0.42) < 0.17) g_n = 0.25;
                if (x < 10.0 && fract(x * 0.9 + v * 0.5) < 0.20 && !lejos()) g_n = 0.74;
            }
        }
        // dientes que asoman
        if (jaw > 0.12 && y > jaw - 0.42 && y < jaw + 0.05 && fract(x * 1.5) < 0.5) pon(h, 3.0, 7.0, 1.25, 0.0);
    }
    // cresta: una vela que le crece hacia atrás
    float cw = 0.40 + 0.42 * smoothstep(-0.6, 5.0, x) * (1.0 - smoothstep(6.4, 8.8, x));
    if (x > -0.9 && x < 9.0 && y < cw) { float r = fract(x * 0.62 + y * 0.5); pon(h, 4.5 + 0.6 * (1.0 - r), 6.0, r < 0.16 ? 0.62 : 1.16, 0.0); }
    // el ojo
    vec2 ey = (vec2(x, y) - vec2(8.1, 1.62)) / vec2(1.25, 0.86); float el = length(ey);
    if (el < 1.0) { pon(h, 4.8, el > 0.78 ? 3.0 : 4.0, el > 0.78 ? 0.35 : 1.0, el > 0.78 ? 0.0 : 1.0); if (abs(ey.x - 0.1) < 0.24 && el < 0.72) { g_m = 3.0; g_n = 0.12; g_o = 0.0; } }
    // la montura: placa de fierro con el Pulso y dos cañones
    vec2 sd = abs(vec2(x + 2.2, y)) - vec2(2.5, 2.35); float se = -max(max(sd.x, sd.y), (sd.x + sd.y + 0.9) * 0.7071);
    if (se > 0.0) { float n = se < L * 1.2 ? 0.5 : 0.95; vec2 rv = abs(vec2(abs(x + 2.2) - 1.75, y - 1.6)); if (length(rv) < 0.34) n = 1.5; pon(h, 4.7 + hump(se, 0.6) * 0.5, 3.0, n, 0.0); }
    float gx = 1.6 + 2.2 * p2.x;
    if (abs(y - 2.75) < 0.52 && x > -4.2 && x < gx) pon(h, 4.6 + tubo(y - 2.75, 0.52), 3.0, x > gx - 0.8 ? 1.3 : (fract(x * 0.8) < 0.2 ? 0.5 : 0.95), 0.0);
    pulso_en(q, -2.2, 1.45, h, 5.6);
    return h;
}

// ── 4 · la del trono: aquí el jefe eres tú ──
float trono(vec2 q) {
    float yy = q.y; float y = abs(yy); float x = q.x; float h = -1.0; float L = fino(); float t = time;
    float r = length(q);
    // la capa: terciopelo con vuelo y fleco de oro
    if (x < -4.0 && x > -16.4) {
        float cw = 9.0 + 0.16 * (x + 6.0) + 0.35 * sin(x * 0.7 + t * 3.0);
        float end = -14.4 + 0.8 * abs(sin(yy * 1.05 + 0.6)) + 0.9 * sin(yy * 0.35 + t * 2.4);
        if (y < cw && x > end) {
            float fold = sin(yy * 1.45 + 0.5 * sin(x * 0.4 + t * 2.0));
            pon(h, 0.9 + 0.5 * fold, 6.0, 0.92 + 0.22 * fold, 0.0);
            if (x < end + 1.15) { g_m = 1.0; g_n = fract(yy * 1.2) < 0.3 ? 0.5 : 1.05; }
            else if (x < end + 1.15 + L * 1.4) g_n *= 0.5;
            if (cw - y < 0.6) { g_m = 1.0; g_n = 0.95; }
            // coronitas bordadas
            vec2 g = vec2(x / 3.0, yy / 3.0 + 0.5 * mod(floor(x / 3.0), 2.0)); vec2 f = (fract(g) - 0.5) * 3.0;
            if (!lejos() && x > end + 1.8 && f.x > -0.5 && f.x < 0.10 + 0.42 * abs(fract(f.y * 1.1 + 0.5) - 0.5) * 2.0 && abs(f.y) < 0.7) { g_m = 1.0; g_n = 1.0; }
        }
    }
    // brazos y hombreras con cañón
    if (x > -4.6 && x < 1.6 && y > 6.0 && y < 9.4) pon(h, 1.4, 3.0, fract(x * 0.7) < 0.2 ? 0.45 : 0.85, 0.0);
    float gx = 7.6 + 2.8 * p2.x;
    if (x > 1.4 && x < gx && abs(y - 11.0) < 1.35) { float v = y - 11.0; float bw = x > gx - 1.5 ? 1.35 : 1.0; if (abs(v) < bw) pon(h, 1.6 + tubo(v, bw), x > gx - 1.5 ? 1.0 : 3.0, x > gx - 0.35 ? 0.35 : (fract(x * 0.8 - gx * 0.8) < 0.2 ? 0.5 : 1.0), 0.0); }
    vec2 p = (vec2(x + 1.6, y - 11.0)) / vec2(4.6, 3.0); float c = length(p);
    if (c < 1.0) {
        pon(h, 2.0 + hump(1.0 - c, 0.7) * 3.0, c > 0.80 ? 1.0 : 0.0, c > 0.80 ? 1.1 : (abs(fract(atan(p.y, p.x) * 1.273) - 0.5) > 0.5 - L * 0.5 ? 0.5 : 0.98), 0.0);
        if (abs(c - 0.80) < L * 0.35) g_n = 0.45;
        if (length(p * vec2(4.6, 3.0)) < 0.95) { g_m = 5.0; g_n = 0.7; g_o = 1.0; h += 0.3; }
    }
    if (x > -8.6 && x < -5.2 && abs(y - 11.0) < 1.35) { pon(h, 1.2 + tubo(y - 11.0, 1.35), 3.0, 0.8, 0.0); if (x < -8.0) { g_m = 4.0; g_o = 1.0; } }
    // cuerpo de ocho lados
    float o = max(max(abs(x), y), (abs(x) + y) * 0.7071);
    if (o < 7.7) {
        float k = 2.2 + hump(7.7 - o, 2.4) * 0.8;
        float an = atan(yy, x);
        float n = 1.0 + 0.12 * (hash(vec2(floor(an * 1.2732 + 0.5), 4.0)) - 0.5);
        if (abs(fract(an * 1.2732) - 0.5) > 0.5 - L * 0.55 / max(r * 0.2, 0.6)) n = 0.5;
        pon(h, k, o > 6.6 ? 1.0 : 0.0, o > 6.6 ? cerca(o < 6.6 + L * 1.3 ? 0.45 : 1.1) : cerca(n), 0.0);
        // remaches
        if (abs(r - 5.95) < 0.30 && abs(fract(an * 2.5465) - 0.5) < 0.12 && !lejos()) { g_m = 1.0; g_n = 1.35; }
        // el engrane que gira
        float tooth = step(0.5, fract(an * 1.9099 + t * 0.22));
        if (r < 4.6 + 0.62 * tooth && r > 3.2) { h = k + 0.7; g_m = 1.0; g_n = r > 4.6 + 0.62 * tooth - L * 1.3 ? 0.5 : 1.0; }
    }
    // la corona: cinco puntas, cada una con su perla
    for (int i = 0; i < 3; i++) {
        float f = float(i); float a = 0.50 * f - 0.01 * f * f; float l = 14.6 - 1.0 * f - 0.3 * f * f + 1.2 * p2.x;
        float ca = cos(a); float sa = sin(a); float u = x * ca + y * sa; float v = abs(-x * sa + y * ca);
        float sw = 2.25 * (1.0 - (u - 5.8) / (l - 5.2));
        if (u > 5.8 && u < l && v < sw) { pon(h, 2.7 + tubo(v, sw) * 0.75, 1.0, v < L * 0.7 ? 1.35 : 1.0, 0.0); if (sw - v < 0.30) g_n = 0.7; }
        float pr = length(vec2(u - l + 0.6, v)); float br = i == 0 ? 1.45 : 1.15;
        if (pr < br) pon(h, 3.2 + hump(br - pr, br) * 1.0, i == 1 ? 0.0 : 5.0, i == 1 ? 1.2 : pr / br, i == 1 ? 0.0 : 1.0);
        // y joyas en la base
        vec2 jw = vec2(u - 8.0, v); if (abs(jw.x) + jw.y * 1.2 < 0.62 && !lejos()) { g_m = i == 1 ? 5.0 : 2.0; g_n = 0.9; g_o = i == 1 ? 1.0 : 0.0; h += 0.2; }
    }
    // el Pulso, con pupila: te está mirando
    if (r < 3.2) {
        if (r > 2.55) { h = 5.4; g_m = 1.0; g_n = r > 3.2 - L ? 0.5 : 1.15; g_o = 0.0; }
        else { h = 5.0 + 0.4 * sqrt(max(1.0 - r * r / 6.5, 0.0)); g_m = 5.0; g_n = r / 2.0; g_o = 1.0;
            if (abs(yy) < 0.52 - 0.22 * abs(x) && abs(x) < 1.8) { g_m = 3.0; g_n = 0.1; g_o = 0.0; } }
    }
    return h;
}

// ── 5 · la de papel: una grulla hecha con una hoja de cuaderno ──
float grulla(vec2 q) {
    float yy = q.y; float x = q.x; float L = fino(); float h = -1.0; float t = time;
    float flap = 0.5 + 0.5 * sin(t * 6.0); float y = abs(yy) * (1.0 + 0.16 * flap); float up = yy < 0.0 ? 1.0 : 0.0;
    float side = mix(0.86, 1.0, up);
    // alas: dos caras y un doblez
    if (y > 0.4 && y < 11.8) {
        float u = (y - 0.4) / 11.4;
        float f = 4.7 - 7.6 * u - 1.0 * sin(3.1416 * u); float b = -5.0 + 1.6 * u; float m = b + (f - b) * 0.52;
        if (x > b && x < f) {
            bool front = x > m;
            // cada cara es plana: la luz le cae toda igual
            float k = front ? 2.4 - 0.10 * y + (x - m) * -0.20 : 2.4 - 0.10 * y + (x - m) * 0.34;
            float ray = (x + 0.6) / max(y + 1.6, 0.1);
            float n = (front ? (ray > 0.62 ? 1.16 : 1.02) : (ray < -0.52 ? 0.66 : 0.82)) * side * (1.0 - 0.10 * flap);
            pon(h, k, 0.0, n, 0.0);
            // renglones, y el margen rojo
            float row = abs(fract(y / 1.32) - 0.5);
            if (row > 0.5 - L * 0.42 && y > 1.6 && !lejos()) { g_m = 1.0; g_n = 0.95 * side; }
            if (up > 0.5 && abs(x - (m + 0.9)) < L * 0.7 && front && u < 0.72) { g_m = 5.0; g_n = 0.9; g_o = 0.0; }
            if (lejos()) { } else if (abs(x - m) < L * 0.8 || abs(ray - 0.62) * (y + 1.6) < L * 0.7 && front || abs(ray + 0.52) * (y + 1.6) < L * 0.7 && !front) { g_m = 3.0; g_n = front ? 1.0 : 0.74; }
            // alguien dibujó una estrella con lápiz
            vec2 s = vec2(x + 1.9, yy - 5.0); float a = atan(s.y, s.x) + 0.3; float sr = length(s) * (1.0 + 0.42 * cos(a * 5.0));
            if (abs(sr - 1.15) < L * 0.7 && up < 0.5 && !lejos()) { g_m = 3.0; g_n = 0.45; }
        }
    }
    // cola: un pico doblado por el lomo
    if (x < -2.2 && x > -11.4) { float w = 2.15 * (1.0 - (-2.2 - x) / 9.2); if (abs(yy) < w) pon(h, 2.5 - abs(yy) * 0.55, 0.0, mix(0.72, 1.10, up), 0.0); }
    // cuello
    if (x > 2.0 && x < 10.4) { float w = 2.15 * (1.0 - (x - 2.0) / 9.0) + 0.05; if (abs(yy) < w) pon(h, 3.0 - abs(yy) * 0.6, 0.0, mix(0.74, 1.16, up), 0.0); }
    // la cabeza, doblada hacia un lado
    vec2 hd = q - vec2(9.6, -0.3); hd = rot(hd, -0.95); if (hd.x > -0.8 && hd.x < 3.2 && abs(hd.y) < 0.95 * (1.0 - hd.x / 3.3)) pon(h, 3.4 - abs(hd.y) * 0.5, hd.x > 1.5 ? 5.0 : 0.0, hd.y < 0.0 ? 1.1 : 0.82, 0.0);
    // el lomo: un rombo de cuatro caras
    float bd = abs(x) / 5.0 + abs(yy) / 2.7;
    if (bd < 1.0) { pon(h, 4.2 - 2.6 * bd, 0.0, (x > 0.0 ? 1.10 : 0.94) * mix(0.84, 1.08, up), 0.0); if (abs(yy) < L * 0.7 || abs(x) < L * 0.7) { g_m = 3.0; g_n = 1.05; } }
    // el Pulso: un sello de tinta roja
    float r = length(q - vec2(-1.7, 0.0));
    if (r < 1.45) { if (r > 1.45 - max(0.26, L)) { g_m = 5.0; g_n = 0.8; g_o = 0.0; } else if (r < 0.92) { g_m = 5.0; g_n = r; g_o = 1.0; } }
    return h;
}

// ── 6 · la de luz: puras líneas ──
float flecha(vec2 q) {
    float y = abs(q.y); float x = q.x;
    float a = max(max(-4.6 - x, y - 2.6), (x - 10.6 + y * 1.5) * 0.5547);
    float b = max(max(-6.6 - x, y - 5.6), (x - 9.3 + y) * 0.7071);
    float c = max(max(-8.6 - x, y - 9.2), max((x - 7.2 + y) * 0.7071, 5.6 - y));
    return min(min(a, b), c);
}
float luz(vec2 q) {
    float d = flecha(q); float L = fino(); float h = -1.0; float t = time; float y = abs(q.y); float x = q.x;
    if (d > 0.0) return h;
    h = 1.2; g_m = 0.0; g_n = 0.9; g_o = 0.0;
    // rejilla que corre hacia atrás
    float gx = abs(fract((x + t * 3.0) / 1.9) - 0.5); float gy = abs(fract(y / 1.9 + 0.5) - 0.5);
    if (min(0.5 - gx, 0.5 - gy) * 1.9 < L * 0.7 && !lejos()) { g_n = 1.5; }
    float w = max(0.34, L * 1.05);
    // circuitos por dentro
    float e2 = abs(d + 1.5); if (e2 < w * 0.55 && !lejos()) { g_m = 1.0; g_n = 0.42; g_o = 1.0; h = 1.5; }
    if (d > -w) {
        // el borde, con pulsos que lo recorren
        float run = fract((x * 0.9 + y * 0.6) / 15.0 + t * 0.55); g_m = 1.0; g_o = 1.0; h = 1.8; g_n = run > 0.82 ? 1.0 : 0.72;
    }
    // la cabina: una rendija
    if (abs(x - 5.0) < 0.75 && y < 1.75 - 0.5 * (x - 5.0)) { g_m = 5.0; g_n = 0.55; g_o = 1.0; h = 2.0; }
    // el Pulso: un rombo de alambre que gira
    vec2 c = q - vec2(-0.6, 0.0); float ca = abs(cos(t * 1.6));
    float dm = abs(c.x) + abs(c.y) * 1.0; if (dm < 2.2) {
        h = 2.0; g_m = 0.0; g_n = 0.5; g_o = 0.0;
        float in1 = abs(c.x) + abs(c.y) / max(ca, 0.12);
        if (abs(dm - 2.0) < w * 0.8 || abs(in1 - 2.0) < w * 0.9 || abs(c.y) < w * 0.35) { g_m = 5.0; g_n = 0.4; g_o = 1.0; }
        if (dm < 0.75) { g_m = 5.0; g_n = 0.0; g_o = 1.0; }
    }
    // cañones
    float gx2 = 1.8 + 2.6 * p2.x; if (abs(y - 7.4) < w * 0.8 && x < gx2 && x > -5.0) { g_m = 5.0; g_n = 0.5; g_o = 1.0; h = 2.0; }
    return h;
}

// ── 7 · la del reloj: allá el tiempo solo camina si ella vuela ──
float reloj(vec2 q) {
    float y = abs(q.y); float x = q.x; float h = -1.0; float L = fino();
    vec2 c = q - vec2(-1.5, 0.0); float l = length(c); float an = atan(c.y, c.x);
    // dos engranes que asoman por los lados y giran, uno contra el otro
    vec2 g = vec2(x + 4.6, y - 6.3); float gl = length(g); float ga = atan(g.y, g.x) + time * 1.1;
    float gr = 2.02 + 0.44 * step(0.5, fract(ga * 1.2732));
    if (gl < gr) {
        float n = gl < 0.62 ? 0.42 : gl < 1.45 ? 1.12 : 0.84;
        if (!lejos() && gl > 0.62 && gl < 1.45 && abs(fract(ga * 0.6366) - 0.5) < 0.11) n = 0.5;
        pon(h, 0.9 + 0.5 * step(gl, 1.45), 1.0, n, 0.0);
    }
    // toberas pegadas a la caja
    float ty = abs(y - 3.7);
    if (x > -8.3 && x < -5.0 && ty < 1.05) { pon(h, 0.9 + tubo(ty, 1.05), 3.0, fract(x * 1.2) < 0.26 ? 0.5 : 0.95, 0.0); if (x < -7.7) { g_m = 4.0; g_o = ty < 0.75 ? 1.0 : 0.0; } }
    // la corona para darle cuerda, y su argolla
    if (x < -7.2 && x > -9.5 && y < 1.55) pon(h, 1.4 + tubo(y, 1.55) * 0.8, 3.0, fract(y * 1.9 + 0.2) < 0.32 ? 0.5 : 1.0, 0.0);
    float rg = length(vec2(x + 10.8, y));
    if (rg < 1.95 && rg > 1.0) pon(h, 1.1 + hump(min(1.95 - rg, rg - 1.0), 0.45), 1.0, 1.12, 0.0);
    // la aguja grande es la proa: acero pavonado, con un rombo calado cerca de la punta
    if (x > 3.4 && x < 12.8) {
        float w = x < 7.6 ? 0.95 : x < 9.8 ? 0.95 + (x - 7.6) * 0.78 : 2.67 * (1.0 - (x - 9.8) / 3.0);
        if (y < w) {
            float k = 1.9 + tubo(y, max(w, 0.3)) * 0.9; float n = 1.10;
            if (y < max(0.16, L * 0.5) && x < 7.9) n = 1.34;
            if (abs(x - 9.7) / 1.25 + y / 0.85 < 1.0) { k = 1.15; n = 0.38; }
            pon(h, k, 0.0, n, 0.0);
        }
    }
    // la caja: un aro de latón con dientes finos
    float rim = 6.12 + 0.56 * step(0.5, fract(an * 3.8197));
    if (l < rim) {
        float n = l > 5.7 ? 0.84 : 1.22;
        if (abs(l - 5.7) < L * 0.7) n = 0.5;
        pon(h, 2.0 + hump(rim - l, 1.3), 1.0, cerca(n) * (lejos() ? 1.08 : 1.0), 0.0);
    }
    // la carátula
    if (l < 4.9) {
        float n = 1.06; float m = 7.0;
        float tk = abs(fract(an * 1.9099 + 0.5) - 0.5) * l * 0.5236;
        float qt = abs(fract(an * 0.6366 + 0.5) - 0.5) * l * 1.5708;
        if (!lejos() && l > 3.95 && l < 4.5 && tk < max(0.15, L * 0.5)) { m = 3.0; n = 0.5; }
        if (l > 3.3 && l < 4.5 && qt < 0.30) { m = 3.0; n = 0.45; }
        if (abs(l - 4.72) < L * 0.8) { m = 3.0; n = 0.62; }
        pon(h, 3.0 + hump(4.9 - l, 4.9) * 0.16, m, n, 0.0);
        // la de las horas se quedó en la hora en que allá se detuvo todo
        if (cap(c, vec2(0.0), vec2(-1.75, -2.5)) < 0.44) pon(h, 3.45, 3.0, 0.52, 0.0);
        // la aguja grande sigue hasta el eje
        if (c.x > 0.0 && y < 0.60) pon(h, 3.6, 0.0, y < max(0.16, L * 0.5) ? 1.34 : 1.10, 0.0);
        // el segundero da un paso cada segundo
        float sa = floor(time) * 0.10472 + 0.9;
        vec2 sd = vec2(cos(sa), sin(sa));
        if (!lejos() && cap(c, -sd * 1.1, sd * 4.1) < max(0.13, L * 0.5)) pon(h, 3.75, 6.0, 1.1, 0.0);
    }
    pulso_en(q, -1.5, 1.32, h, 3.9);
    return h;
}

float alto(vec2 q, out float m, out float n, out float o) {
    g_m = 0.0; g_n = 1.0; g_o = 0.0;
    float k = p0.z; float h;
    if (k < 1.5) h = luna(q); else if (k < 2.5) h = guerra(q); else if (k < 3.5) h = fiera(q); else if (k < 4.5) h = trono(q); else if (k < 5.5) h = grulla(q); else if (k < 6.5) h = luz(q); else h = reloj(q);
    m = g_m; n = g_n; o = g_o;
    return h;
}

// seis tonos a partir de tres
vec3 r3(float i, vec3 a, vec3 b, vec3 c) { return i < 0.5 ? a * 0.52 : i < 1.5 ? a : i < 2.5 ? mix(a, b, 0.55) : i < 3.5 ? b : i < 4.5 ? mix(b, c, 0.58) : c; }
vec3 pinta(float m, float i, float k) {
    if (es(p2.z, 2.0)) {
        // su reverso: noche y sangre
        if (es(m, 1.0) || es(m, 2.0)) return r3(i, h3(130., 10., 44.), h3(255., 74., 104.), h3(255., 226., 226.));
        if (es(m, 3.0)) return r3(i, h3(24., 18., 34.), h3(72., 58., 88.), h3(180., 164., 190.));
        if (es(m, 6.0)) return r3(i, h3(74., 8., 40.), h3(168., 28., 70.), h3(255., 150., 150.));
        if (es(m, 7.0)) return r3(i, h3(84., 60., 88.), h3(170., 140., 164.), h3(250., 226., 232.));
        return r3(i, h3(34., 17., 44.), h3(98., 42., 82.), h3(214., 132., 146.));
    }
    if (k < 1.5) {
        if (es(m, 1.0)) return r3(i, h3(128., 78., 20.), h3(255., 204., 88.), h3(255., 252., 226.));
        if (es(m, 3.0)) return r3(i, h3(28., 24., 66.), h3(88., 78., 150.), h3(212., 206., 246.));
        return r3(i, h3(38., 30., 98.), h3(122., 111., 210.), h3(240., 236., 255.));
    }
    if (k < 2.5) {
        if (es(m, 1.0)) return r3(i, h3(96., 60., 16.), h3(228., 174., 66.), h3(255., 244., 196.));
        if (es(m, 3.0)) return r3(i, h3(38., 34., 42.), h3(122., 114., 118.), h3(236., 228., 218.));
        if (es(m, 7.0)) return r3(i, h3(132., 108., 70.), h3(232., 214., 164.), h3(255., 252., 238.));
        return r3(i, h3(94., 24., 28.), h3(200., 84., 60.), h3(255., 214., 176.));
    }
    if (k < 3.5) {
        if (es(m, 3.0)) return r3(i, h3(34., 40., 44.), h3(108., 118., 120.), h3(224., 232., 228.));
        if (es(m, 6.0)) return r3(i, h3(112., 30., 16.), h3(232., 112., 42.), h3(255., 218., 146.));
        if (es(m, 7.0)) return r3(i, h3(112., 94., 66.), h3(216., 200., 162.), h3(255., 253., 238.));
        return r3(i, h3(22., 58., 36.), h3(90., 156., 72.), h3(228., 250., 172.));
    }
    if (k < 4.5) {
        if (es(m, 1.0)) return r3(i, h3(108., 58., 14.), h3(242., 186., 58.), h3(255., 250., 204.));
        if (es(m, 3.0)) return r3(i, h3(36., 30., 40.), h3(104., 92., 104.), h3(228., 216., 214.));
        if (es(m, 6.0)) return r3(i, h3(90., 12., 32.), h3(206., 42., 66.), h3(255., 172., 156.));
        return r3(i, h3(38., 22., 60.), h3(106., 78., 142.), h3(234., 212., 248.));
    }
    if (k < 5.5) {
        if (es(m, 1.0)) return r3(i, h3(70., 118., 184.), h3(134., 180., 228.), h3(206., 228., 248.));
        if (es(m, 3.0)) return r3(i, h3(70., 78., 104.), h3(158., 168., 188.), h3(236., 240., 244.));
        return r3(i, h3(124., 136., 164.), h3(230., 231., 230.), h3(255., 255., 252.));
    }
    if (k < 6.5) {
        if (es(m, 1.0)) return r3(i, h3(10., 90., 128.), h3(40., 226., 250.), h3(228., 255., 255.));
        return r3(i, h3(8., 14., 32.), h3(20., 38., 74.), h3(64., 122., 170.));
    }
    // la del reloj: latón, fierro, la aguja roja del segundero, carátula crema y acero pavonado
    if (es(m, 1.0)) return r3(i, h3(104., 62., 14.), h3(226., 168., 60.), h3(255., 246., 200.));
    if (es(m, 3.0)) return r3(i, h3(24., 22., 32.), h3(88., 84., 100.), h3(218., 212., 222.));
    if (es(m, 6.0)) return r3(i, h3(112., 18., 24.), h3(220., 54., 50.), h3(255., 176., 156.));
    if (es(m, 7.0)) return r3(i, h3(122., 106., 82.), h3(228., 216., 188.), h3(255., 253., 240.));
    return r3(i, h3(12., 26., 54.), h3(42., 98., 154.), h3(176., 224., 246.));
}
vec3 lumbre(float i, float k) {
    if (es(p2.z, 2.0) || es(p2.z, 3.0)) return r3(i, h3(140., 26., 156.), h3(255., 120., 236.), vec3(1.0));
    if (k < 1.5 || k > 6.5) return r3(i, h3(150., 86., 30.), h3(255., 214., 110.), h3(255., 253., 230.));
    if (k > 5.5) return r3(i, h3(130., 20., 150.), h3(255., 90., 226.), vec3(1.0));
    return r3(i, h3(194., 58., 28.), h3(255., 171., 53.), h3(255., 250., 216.));
}
vec3 pulso(float i, float k) {
    if (es(k, 6.0) && !es(p2.z, 2.0)) return r3(i, h3(130., 20., 150.), h3(255., 90., 226.), vec3(1.0));
    return r3(i, h3(150., 22., 60.), h3(250., 92., 110.), h3(255., 244., 236.));
}

// lo que arde detrás: (dónde sale, qué tan ancho)
float llama(vec2 q, float k, out float u) {
    u = 2.0; float y = abs(q.y); vec3 e;
    if (k < 1.5) e = vec3(-8.4, 0.0, 1.5); else if (k < 2.5) e = vec3(-7.3, 3.7, 0.95); else if (k < 3.5) return 2.0;
    else if (k < 4.5) e = vec3(-8.5, 11.0, 1.4); else if (k < 5.5) return 2.0; else if (k < 6.5) e = vec3(-8.5, 7.4, 0.9); else e = vec3(-8.2, 3.7, 0.92);
    float F = (3.0 + 10.0 * p1.z) * (0.90 + 0.10 * sin(time * 43.0 + sign(q.y)) + 0.07 * sin(time * 71.0));
    u = (e.x - q.x) / F;
    if (u < 0.0 || u > 1.0) return 2.0;
    float w = e.z * pow(max(1.0 - u, 0.0), 0.60) * (0.92 + 0.14 * sin(q.x * 3.1 + time * 60.0));
    return abs(y - e.y) / max(w, 0.05);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time; float K = p0.y; float k = p0.z;
    float co = cos(p0.x); float si = sin(p0.x);
    vec2 ex = vec2(co, -si) / K; vec2 ey = vec2(si, co) / K;
    vec2 q = p.x * ex + p.y * ey;
    q.y *= 1.0 + 0.10 * p0.w * sign(q.y);
    float b = bayer4(ip) - 0.5;
    float m; float n; float o; float a1; float a2; float a3;
    float h = alto(q, m, n, o);
    float hl = alto(q - ex, a1, a2, a3); float hr = alto(q + ex, a1, a2, a3);
    float hu = alto(q - ey, a1, a2, a3); float hd = alto(q + ey, a1, a2, a3);
    vec4 c = vec4(0.0);
    bool shade = es(p2.z, 3.0);
    if (h < 0.0) {
        float u; float v = llama(q, k, u);
        if (v < 1.0) {
            float g = (1.0 - v) * 1.05 + (1.0 - u) * 0.72 + 0.24 * sin(q.x * 2.6 + t * 9.0) * (1.0 - v) + b * 0.28;
            c = vec4(lumbre(clamp(floor(g * 3.6), 0.0, 5.0), k), g > 0.45 ? 1.0 : 0.75);
        }
        if (k < 1.5) {
            // polvo de estrellas que se le va cayendo
            vec2 g = vec2(q.x + t * 16.0, q.y); vec2 cell = floor(g / 1.7); vec2 f = fract(g / 1.7) - 0.5;
            float far = clamp((-9.0 - q.x) / 9.0, 0.0, 1.0);
            float big = 0.44 * (1.0 - far) + 0.06;
            if (q.x < -9.4 && far < 0.98 && hash(cell) > 0.72 && abs(q.y) < 7.0 && (abs(f.x) + abs(f.y) < big * 0.55 || min(abs(f.x), abs(f.y)) < fino() * 0.30 && max(abs(f.x), abs(f.y)) < big)) c = vec4(lumbre(2.0 + 3.0 * hash(cell + 5.0), k), 1.0);
        }
        if (es(k, 6.0)) {
            // el resplandor de las líneas
            float d = flecha(q); float g = exp(-d * 0.95) * 0.62 + b * 0.16;
            if (d < 4.2 && g > 0.10) c = mix(vec4(pinta(1.0, 3.0, k), floor(g * 5.0 + 0.5) / 5.0), c, c.a);
        } else if (max(max(hl, hr), max(hu, hd)) >= 0.0) {
            vec3 e = es(p2.z, 2.0) ? h3(8., 3., 14.) : k < 1.5 ? h3(12., 9., 34.) : k < 2.5 ? h3(26., 9., 14.) : k < 3.5 ? h3(8., 18., 14.) : k < 4.5 ? h3(12., 5., 18.) : k < 6.5 ? h3(52., 58., 84.) : h3(10., 10., 24.);
            c = vec4(mix(e, pinta(1.0, 4.0, k), p1.w * 0.85), 1.0);
        }
    } else {
        float g = h * K;
        vec3 nn = normalize(vec3((hl < 0.0 ? min(g - 1.6, 0.0) : hl * K) - (hr < 0.0 ? min(g - 1.6, 0.0) : hr * K), (hu < 0.0 ? min(g - 1.6, 0.0) : hu * K) - (hd < 0.0 ? min(g - 1.6, 0.0) : hd * K), 1.9));
        vec3 l = vec3(-0.50, -0.68, 0.54);
        float dif = max(dot(nn, l), 0.0);
        float spec = pow(max(2.0 * dot(nn, l) * nn.z - l.z, 0.0), 9.0);
        float gloss = m > 5.5 || k > 4.5 && k < 5.5 ? 0.10 : 0.42;
        float v = n * (0.17 + 0.90 * dif) + spec * gloss * min(n, 1.0);
        float i = clamp(floor(v * 5.0 + b * 0.75 + 0.05), 0.0, 5.0);
        vec3 col = pinta(m, i, k);
        if (es(m, 2.0)) {
            // vidrio: en la de la noche es un farol; en las demás refleja el cielo
            if (k < 1.5 && !es(p2.z, 2.0)) {
                float wick = length((q - vec2(3.2 + 0.12 * sin(t * 13.0), 0.10 * sin(t * 17.0))) / vec2(1.5, 0.95));
                col = lumbre(clamp(floor(5.6 - wick * 2.6 + b * 0.8), 1.0, 5.0), k);
            } else col = mix(h3(24., 44., 74.), h3(120., 206., 236.), clamp(dif * 1.1 + b * 0.18, 0.0, 1.0));
            if (abs(q.x * 0.8 + q.y * 1.5 - 1.8) < 0.20) col = mix(col, vec3(1.0), 0.75);
        }
        if (o > 0.5) {
            float beat = 0.5 + 0.5 * sin(t * 6.0);
            if (es(m, 5.0)) {
                float s = 1.0 - n * 0.62 + 0.20 * beat;
                col = pulso(clamp(floor(s * 5.4 + b * 0.5), 1.0, 5.0), k);
            } else if (es(m, 4.0)) col = lumbre(3.0 + step(0.0, sin(t * 50.0 + q.y * 3.0)), k);
            else if (es(k, 6.0)) col = pinta(1.0, clamp(floor(n * 5.2 + b * 0.4), 0.0, 5.0), k);
            else col = mix(pinta(1.0, 4.0, k), vec3(1.0), 0.4 + 0.4 * sin(t * 20.0));
        } else if (es(m, 5.0)) col = pulso(clamp(floor(i * n), 0.0, 5.0), k);
        // golpes: grietas con brasa
        if (p1.y > 0.0) {
            vec2 gq = q * 0.55 + 20.0; float cr = abs(soft(gq * 1.6) - soft(gq * 1.6 + 7.3)); float at = soft(q * 0.33 + 3.0);
            if (at < p1.y * 0.95) {
                if (cr < 0.05) col = lumbre(2.0 + floor(2.9 * soft(q * 2.0 + t * 1.6)), k);
                else if (cr < 0.12) col *= 0.35;
                else if (at < p1.y * 0.6) col = mix(col, vec3(dot(col, vec3(0.3, 0.5, 0.2))) * 0.45, 0.6);
            }
        }
        c = vec4(col, 1.0);
    }
    if (shade && h >= 0.0) c.rgb = o > 0.5 ? c.rgb : h3(6., 4., 14.);
    // en el mundo de tinta el rojo es peligro: ella va en grises, y solo el Pulso conserva su color
    if (es(p2.z, 4.0) && !(h >= 0.0 && es(m, 5.0))) c.rgb = vec3(dot(c.rgb, vec3(0.30, 0.52, 0.18)));
    // se arma o se deshace por cuadritos
    if (p2.y > 0.0) {
        float d = hash(floor(q * 1.3) + 11.0) * 0.6 + 0.4 * hash(floor(q * 3.1));
        if (d < p2.y) discard;
        if (d < p2.y + 0.10 && c.a > 0.0) c.rgb = mix(pinta(1.0, 4.0, k), vec3(1.0), 0.5);
    }
    if (c.a < 0.05) discard;
    gl_FragColor = vec4(mix(c.rgb, vec3(1.0), p1.x), c.a * p2.w);
}
