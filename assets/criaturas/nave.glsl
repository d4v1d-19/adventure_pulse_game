// Tu nave de cerca: placas, remaches, toberas, la cabina y el Pulso latiendo. Y su reverso: alas
// hacia adelante, garras y un ojo donde iba el piloto.
//
// p0: ángulo, píxeles por unidad (tu nave normal es 1), forma (0 tuya, 1 reverso), ladeo -1..1
// p1: destello, daño 0..1, motor 0..1, carga 0..1
// p2: armas afuera 0..1, deshecha 0..1, pintura (0 la tuya, 1 dorada, 2 reverso, 3 sombra, 4 de los
//     dinosaurios, 5 de papel, 6 ECLIPSE: la que cayó al agujero negro), opacidad
float cap(vec2 p, vec2 a, vec2 b) { vec2 ab = b - a; float t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0); return length(p - a - ab * t); }
float tubo(float y, float w) { float k = y / w; return sqrt(max(1.0 - k * k, 0.0)) * w; }
float hump(float d, float w) { float t = clamp(d / w, 0.0, 1.0); return sqrt(t * (2.0 - t)) * w; }

// Altura en unidades (menor que 0: aquí no hay nave). m: material, n: tono, o: luz propia.
float alto(vec2 q, out float m, out float n, out float o) {
    float y = abs(q.y);
    float x = q.x;
    float h = -1.0;
    m = 0.0; n = 1.0; o = 0.0;
    float L = 0.62 / p0.y;
    float open = p2.x;
    float t = time;
    bool rev = p0.z > 0.5;
    // ── toberas ──
    float er = 1.25 + 0.10 * (-5.0 - x);
    float ey = abs(y - 1.62);
    if (x < -4.2 && x > -7.6 && ey < er) {
        h = 0.9 + tubo(ey, er); m = 3.0;
        n = fract(x * 1.15) < 0.26 ? 0.55 : 0.92;
        if (x < -7.0) { m = 4.0; o = ey < er * 0.72 ? 1.0 : 0.0; n = 0.8; h = 0.8; }
    }
    // ── alas ──
    float front; float back; float tip;
    if (!rev) { front = 4.7 - (y - 1.6) * 1.06; back = -3.9 - (y - 1.6) * 0.40; tip = 9.0; }
    else { front = 0.9 + (y - 1.6) * 0.74; back = -5.0 + (y - 1.6) * 0.86 + 0.55 * abs(fract(y * 0.62) - 0.5); tip = 8.9; }
    if (y < tip && x < front && x > back) {
        float lead = (front - x) * (rev ? 0.80 : 0.61);
        float e = min(min(lead, (x - back) * 0.85), tip - y);
        float w = 1.75 - 0.155 * y + hump(e, 0.55) * 0.75;
        h = max(h, w); m = 0.0; o = 0.0;
        // placas: cada una con su tono y su junta
        vec2 g = vec2(lead / 1.42, (y - 1.6) / 1.75);
        g.x += 0.5 * mod(floor(g.y), 2.0);
        vec2 f = fract(g);
        n = 1.04 + 0.16 * (hash(floor(g) + 3.0) - 0.5);
        if (f.x * 1.42 < L * 1.5 || f.y * 1.75 < L * 1.5) n = 0.52;
        else if (p0.y > 3.0 && abs(f.x - 0.16) < 0.06 && abs(fract(f.y * 3.0) - 0.5) < 0.16) n = 1.35;
        if (y > 3.3 && lead > 1.0 && lead < 2.1) { m = 1.0; n = 1.10; if (lead < 1.0 + L * 1.4 || lead > 2.1 - L * 1.4) n = 0.45; }
        if (lead < 0.40) { m = 1.0; n = 1.25; o = p1.w > 0.5 ? 1.0 : 0.0; }
        if (x - back < 1.45 && y > 2.6) {
            m = 3.0; n = 0.92; h -= 0.18;
            if (x - back > 1.45 - L * 1.5) { n = 0.30; }
            if (fract(y / 1.75 + 0.1) < 0.07) n = 0.34;
        }
        if (rev && fract(g.y * 0.5 + 0.12 * sin(lead * 2.0)) < 0.055 && lead > 0.5) { m = 5.0; o = 1.0; n = 1.0; }
    }
    if (rev) {
        // garras en la punta
        vec2 a = vec2(1.6, 8.5);
        vec2 b = vec2(6.0 + 2.6 * open, 9.4 - 0.5 * open);
        vec2 c = vec2(10.4 + 2.0 * open, 7.2 - 1.2 * open);
        vec2 p = vec2(x, y);
        float u = clamp((x - a.x) / (b.x - a.x), 0.0, 1.0);
        float d1 = cap(p, a, b); float r1 = mix(1.15, 0.80, u);
        float v = clamp((x - b.x) / (c.x - b.x), 0.0, 1.0);
        float d2 = cap(p, b, c); float r2 = mix(0.80, 0.06, v);
        if (d1 < r1) { h = max(h, 1.0 + tubo(d1, r1)); m = 0.0; n = 1.05; o = 0.0; }
        if (d2 < r2) { h = max(h, 1.0 + tubo(d2, r2)); m = v > 0.55 ? 1.0 : 0.0; n = 1.15; o = 0.0; }
    } else {
        // cañones de punta de ala
        float d = cap(vec2(x, y), vec2(-6.0, 9.0), vec2(-1.6, 9.0));
        if (d < 0.72) { h = max(h, 1.2 + tubo(d, 0.72)); m = 0.0; n = fract(x * 0.8) < 0.16 ? 0.5 : 1.0; o = 0.0; if (x < -5.7) { m = 4.0; o = 1.0; } }
        float gx = 1.0 + 2.8 * open;
        if (abs(y - 9.0) < 0.30 && x > -1.5 && x < gx) { h = max(h, 1.0 + tubo(y - 9.0, 0.30)); m = x > gx - 0.7 ? 1.0 : 3.0; n = 1.0; o = 0.0; }
    }
    // ── cañones de en medio: salen al abrirse ──
    float cy = 5.3;
    float cx = (rev ? 3.2 : 1.8) + 3.4 * open;
    if (abs(y - cy) < 0.46 && x < cx && x > -1.6) {
        float k = 2.0 + tubo(y - cy, 0.46);
        if (k > h) { h = k; m = x > cx - 0.9 ? 1.0 : 3.0; n = fract(x * 0.9 - cx * 0.9) < 0.22 ? 0.5 : 1.05; o = x > cx - 0.5 && p1.w > 0.5 ? 1.0 : 0.0; }
    }
    // ── hombros: las tomas de aire ──
    float sx = rev ? 1.6 : 2.4;
    vec2 s = abs(vec2(x - (sx - 3.2), y - 3.05)) - vec2(3.2, 1.0);
    float sd = max(s.x, s.y);
    sd = max(sd, (x - sx) * 0.75 + (y - 3.05) * 0.55);
    if (sd < 0.0) {
        float k = 2.15 + hump(-sd, 0.45) * 0.8;
        if (k > h) {
            h = k; m = 0.0; o = 0.0; n = 1.0;
            if (x > sx - 1.25 + 0.3 * (y - 3.05)) { m = 3.0; n = 0.24 + 0.25 * step(0.5, fract(y * 2.2)); h -= 0.4; }
            else if (abs(fract((x + 0.3) / 1.6) - 0.5) < 0.05 + L * 0.2) n = 0.5;
            if (abs(y - 3.05) < 0.22 && x < sx - 2.0) { m = 1.0; n = 1.0; }
        }
    }
    // ── fuselaje: una aguja ──
    float len = rev ? 9.4 : 10.8;
    float w = x > 0.5 ? 2.45 * pow(max(1.0 - (x - 0.5) / (len - 0.3), 0.0), 0.70) : 2.45 - 0.06 * (0.5 - x);
    if (x > -5.0 && x < len + 0.2 && y < w) {
        float k = 1.95 + tubo(y, w) * 0.92;
        if (y < 0.42 && x < 0.9) k += 0.35;
        if (k > h) {
            h = k; o = 0.0;
            m = x > 7.3 ? 1.0 : 0.0; n = 1.08;
            if (abs(x - 7.3) < L * 1.3 || abs(x - 6.2) < L || abs(x + 3.9) < L * 1.2 || abs(x - 0.35) < L) n = 0.42;
            if (x > 5.0 && x < 6.0 && y > 0.5 && y < 0.95) { m = 3.0; n = 0.4; }
            if (x < -4.3) { m = 3.0; n = 0.8; }
            if (rev && y < 0.30 && x > 5.4) { m = 5.0; o = 1.0; }
        }
    }
    // ── timones ──
    float fy = 3.35 + 0.16 * (-3.0 - x);
    float fw = 0.26;
    if (x < -2.4 && x > -7.2 + 0.4 * abs(y - fy) && abs(y - fy) < fw + 0.10 * (-2.4 - x) * 0.5) {
        float k = 3.4 - 0.10 * (x + 2.4) * 0.6 + tubo(y - fy, 0.6) * 0.5;
        if (k > h) { h = k; m = x < -5.9 ? 1.0 : 0.0; n = 1.15; o = 0.0; }
    }
    if (rev) {
        // espinas en el lomo
        for (int i = 0; i < 3; i++) {
            float bx = -4.2 + 1.7 * float(i);
            float u = (x - bx + 1.6) / 1.9;
            if (u > 0.0 && u < 1.0 && y < 0.62 * u) { float k = 3.6 + 0.9 * u; if (k > h) { h = k; m = 1.0; n = 1.1; o = 0.0; } }
        }
    }
    // ── la cabina, o el ojo ──
    vec2 cv = (q - vec2(3.1, 0.0)) / vec2(rev ? 2.5 : 2.75, rev ? 1.25 : 1.40);
    float c = length(cv);
    if (c < 1.0) {
        h = 3.3 + hump(1.0 - c, 1.0) * 1.5;
        o = 0.0;
        if (c > 0.84) { m = 3.0; n = 0.62; }
        else if (rev) { m = 6.0; n = 1.0; }
        else {
            m = 2.0; n = 0.95;
            if (abs(x - 1.75) < L * 1.1 || abs(x - 4.3) < L * 1.1) { m = 3.0; n = 0.7; }
        }
    }
    // ── el Pulso ──
    float r = length(q - vec2(-1.8, 0.0));
    if (r < 1.75) {
        h = 3.0 + (r > 1.2 ? 0.45 : 0.0);
        if (r > 1.2) { m = 3.0; n = 0.85; o = 0.0; if (fract(atan(q.y, q.x + 1.8) * 0.9549 + t * 0.35) < 0.3) n = 0.45; }
        else { m = 5.0; o = 1.0; n = r; }
    }
    return h;
}
vec3 six(float i, vec3 a, vec3 b, vec3 c, vec3 d, vec3 e, vec3 f) { return i < 0.5 ? a : i < 1.5 ? b : i < 2.5 ? c : i < 3.5 ? d : i < 4.5 ? e : f; }
bool es(float k, float n) { return abs(k - n) < 0.5; }
// el gas de un agujero negro, del borde a lo más caliente
vec3 brasa(float i) { return six(i, h3(74., 20., 74.), h3(160., 46., 72.), h3(238., 110., 58.), h3(255., 184., 92.), h3(255., 232., 170.), h3(255., 254., 240.)); }
vec3 casco(float i, float k) {
    if (es(k, 6.0)) return six(i, h3(5., 3., 12.), h3(13., 9., 27.), h3(26., 18., 47.), h3(47., 34., 76.), h3(88., 66., 122.), h3(186., 150., 196.));
    if (es(k, 4.0)) return six(i, h3(24., 46., 30.), h3(44., 84., 46.), h3(86., 134., 62.), h3(150., 190., 96.), h3(214., 232., 150.), h3(250., 255., 220.));
    if (es(k, 5.0)) return six(i, h3(120., 120., 132.), h3(190., 188., 186.), h3(232., 228., 216.), h3(248., 244., 232.), h3(255., 252., 244.), vec3(1.0));
    if (es(k, 2.0)) return six(i, h3(12., 7., 20.), h3(34., 17., 44.), h3(62., 28., 66.), h3(98., 42., 82.), h3(146., 68., 104.), h3(214., 132., 146.));
    return six(i, h3(35., 42., 82.), h3(74., 90., 140.), h3(133., 150., 190.), h3(195., 208., 230.), h3(238., 244., 251.), vec3(1.0));
}
vec3 adorno(float i, float k) {
    if (es(k, 6.0)) return brasa(i);
    if (es(k, 3.0)) return six(i, h3(40., 20., 90.), h3(78., 40., 150.), h3(130., 74., 214.), h3(178., 122., 250.), h3(222., 184., 255.), vec3(1.0));
    if (es(k, 4.0)) return six(i, h3(90., 36., 12.), h3(150., 66., 18.), h3(216., 112., 30.), h3(255., 164., 60.), h3(255., 214., 130.), vec3(1.0));
    if (es(k, 5.0)) return six(i, h3(24., 26., 40.), h3(36., 40., 56.), h3(54., 58., 78.), h3(76., 82., 102.), h3(110., 116., 136.), h3(200., 204., 214.));
    if (es(k, 2.0)) return six(i, h3(64., 0., 26.), h3(130., 10., 44.), h3(206., 30., 72.), h3(255., 74., 104.), h3(255., 158., 168.), vec3(1.0));
    if (es(k, 1.0)) return six(i, h3(86., 44., 10.), h3(150., 86., 18.), h3(216., 146., 28.), h3(255., 200., 62.), h3(255., 238., 154.), vec3(1.0));
    return six(i, h3(12., 47., 99.), h3(20., 85., 143.), h3(31., 134., 196.), h3(53., 191., 230.), h3(125., 238., 247.), h3(230., 255., 255.));
}
vec3 fierro(float i, float k) {
    if (es(k, 2.0) || es(k, 6.0)) return six(i, h3(10., 7., 16.), h3(24., 18., 34.), h3(44., 34., 58.), h3(72., 58., 88.), h3(110., 94., 126.), h3(180., 164., 190.));
    return six(i, h3(21., 22., 44.), h3(39., 42., 72.), h3(67., 72., 102.), h3(106., 112., 144.), h3(154., 161., 187.), h3(223., 229., 240.));
}
vec3 fuego(float i, float k) {
    if (es(k, 6.0)) return brasa(i);
    if (es(k, 2.0) || es(k, 3.0)) return six(i, h3(70., 10., 90.), h3(140., 26., 156.), h3(214., 62., 216.), h3(255., 120., 236.), h3(255., 196., 255.), vec3(1.0));
    return six(i, h3(122., 31., 28.), h3(194., 64., 28.), h3(240., 118., 28.), h3(255., 171., 53.), h3(255., 224., 122.), vec3(1.0));
}
vec3 pulso(float i) { return six(i, h3(122., 18., 51.), h3(184., 29., 71.), h3(232., 58., 95.), h3(255., 122., 134.), h3(255., 194., 184.), vec3(1.0)); }
// El disco de ECLIPSE, inclinado: `side` 1 es la mitad que pasa por delante.
vec4 disco(vec2 q, float side, float b, float t) {
    if (q.y * side < -0.2) return vec4(0.0);
    vec2 e = vec2(q.x + 1.8, q.y / 0.30);
    float er = length(e);
    float wide = 2.6 + 0.9 * p2.x;
    float d = (er - 11.6) / wide;
    if (d < 0.0 || d > 1.0) return vec4(0.0);
    float ea = atan(e.y, e.x);
    float s = soft(vec2(ea * 5.0 + 40.0 - t * 5.2, d * 3.0)) * 0.6 + soft(vec2(ea * 14.0 + 90.0 - t * 8.0, d * 6.0)) * 0.4;
    float k = (1.0 - d) * 0.72 + (s - 0.42) * 1.05 + 0.24 * cos(ea + 0.4) + b * 0.22 + 0.25 * p1.w;
    if (k < 0.22) return vec4(0.0);
    return vec4(brasa(clamp(floor(k * 5.2), 0.0, 5.0)), k > 0.42 ? 1.0 : 0.72);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float K = p0.y;
    float co = cos(p0.x); float si = sin(p0.x);
    // de la pantalla a la nave
    vec2 ex = vec2(co, -si) / K; vec2 ey = vec2(si, co) / K;
    vec2 q = p.x * ex + p.y * ey;
    q.y *= 1.0 + 0.10 * p0.w * sign(q.y);
    float b = bayer4(ip) - 0.5;
    float kind = p2.z;
    float m; float n; float o; float a1; float a2; float a3;
    float h = alto(q, m, n, o);
    float hl = alto(q - ex, a1, a2, a3); float hr = alto(q + ex, a1, a2, a3);
    float hu = alto(q - ey, a1, a2, a3); float hd = alto(q + ey, a1, a2, a3);
    vec4 c = vec4(0.0);
    // ── fuego de los motores ──
    float power = p1.z;
    if (h < 0.0 && q.x < -6.6) {
        float yy = abs(abs(q.y) - 1.62);
        float F = (3.0 + 11.0 * power) * (0.90 + 0.10 * sin(t * 43.0 + sign(q.y)) + 0.07 * sin(t * 71.0));
        // lo que cae se estira
        if (es(kind, 6.0)) F *= 1.35;
        float u = (-7.4 - q.x) / F;
        if (u < 1.0) {
            float w = 1.28 * pow(max(1.0 - max(u, 0.0), 0.0), 0.60) * (0.92 + 0.14 * sin(q.x * 3.1 + t * 60.0));
            float v = yy / max(w, 0.05);
            if (v < 1.0) {
                // diamantes de choque
                float k = (1.0 - v) * 1.05 + (1.0 - u) * 0.72 + 0.24 * sin(q.x * 2.6 + t * 9.0) * (1.0 - v) + b * 0.28;
                c = vec4(fuego(clamp(floor(k * 3.6), 0.0, 5.0), kind), k > 0.45 ? 1.0 : 0.75);
            }
        }
    }
    if (h < 0.0) {
        if (max(max(hl, hr), max(hu, hd)) >= 0.0) {
            vec3 e = es(kind, 2.0) ? h3(8., 3., 14.) : es(kind, 5.0) ? h3(20., 20., 34.) : h3(13., 14., 32.);
            c = vec4(mix(e, adorno(4.0, kind), p1.w * 0.85), 1.0);
            if (es(kind, 6.0)) {
                // la luz le da la vuelta a la orilla y no puede entrar
                float an = atan(q.y, q.x + 1.8);
                float w = 0.5 + 0.5 * cos(an - t * 2.1) + 0.22 * cos(an * 3.0 + t * 1.3);
                c.rgb = brasa(clamp(floor(0.6 + 4.6 * w + b * 0.8), 0.0, 5.0));
            }
        }
    } else {
        float g = h * K;
        vec3 nn = normalize(vec3((hl < 0.0 ? min(g - 1.6, 0.0) : hl * K) - (hr < 0.0 ? min(g - 1.6, 0.0) : hr * K), (hu < 0.0 ? min(g - 1.6, 0.0) : hu * K) - (hd < 0.0 ? min(g - 1.6, 0.0) : hd * K), 1.9));
        vec3 l = vec3(-0.50, -0.68, 0.54);
        float dif = max(dot(nn, l), 0.0);
        float spec = pow(max(2.0 * dot(nn, l) * nn.z - l.z, 0.0), 9.0);
        float v = n * (0.17 + 0.90 * dif) + spec * 0.42 * min(n, 1.0);
        float i = clamp(floor(v * 5.0 + b * 0.75 + 0.05), 0.0, 5.0);
        vec3 col = m < 0.5 ? casco(i, kind) : m < 1.5 ? adorno(i, kind) : m < 3.5 ? fierro(i, kind) : fuego(i, kind);
        if (m > 1.5 && m < 2.5) {
            // vidrio: el cielo se refleja en diagonal y adentro se adivina el piloto
            float d = q.x * 0.8 + q.y * 1.5;
            col = mix(h3(14., 24., 66.), h3(46., 128., 206.), clamp(dif * 1.1 + b * 0.18, 0.0, 1.0));
            float hd1 = length((q - vec2(2.75, 0.0)) / vec2(0.72, 0.62));
            if (hd1 < 1.0) col = hd1 > 0.72 ? h3(20., 26., 56.) : q.x > 2.9 ? h3(255., 200., 90.) : h3(214., 224., 240.);
            if (abs(d - 3.3) < 0.24 || abs(d - 4.1) < 0.10) col = mix(col, vec3(1.0), 0.78);
        }
        if (m > 5.5) {
            // el ojo: te sigue y a veces parpadea
            vec2 e = (q - vec2(3.1, 0.0)) / vec2(2.1, 1.05);
            float lid = 1.0 - smoothstep(0.0, 0.06, abs(fract(t * 0.23) - 0.5) - 0.02);
            float ii = length((q - vec2(3.4, 0.0)) / vec2(1.05, 0.98));
            col = h3(44., 4., 22.);
            if (ii < 1.0) col = ii > 0.80 ? h3(150., 12., 40.) : mix(h3(255., 214., 110.), h3(255., 66., 60.), clamp(ii * 1.2 + b * 0.3, 0.0, 1.0));
            if (abs(q.y) < 0.86 - 0.5 * abs(q.x - 3.4) && abs(q.x - 3.4) < 0.24) col = h3(8., 0., 8.);
            if (length(q - vec2(2.95, -0.42)) < 0.22) col = vec3(1.0);
            if (es(kind, 6.0)) {
                float an = atan(q.y, q.x - 3.4);
                col = ii < 0.62 ? h3(2., 1., 6.) : ii < 1.05 ? brasa(3.0 + step(0.0, sin(an * 2.0 - t * 5.0)) + step(0.9, 1.0 - ii + 0.24)) : casco(1.0, kind);
            } else if (abs(e.y) > 1.0 - lid) col = casco(2.0, kind);
        }
        if (o > 0.5) {
            if (m > 4.5) {
                float beat = 0.5 + 0.5 * sin(t * 6.0);
                float an = atan(q.y, q.x + 1.8);
                float k = 1.0 - n * 0.62 + 0.22 * beat + 0.16 * sin(an * 3.0 + t * 5.0);
                col = pulso(clamp(floor(k * 5.4 + b * 0.5), 1.0, 5.0));
                if (p0.z > 0.5 && n > 0.99) col = pulso(3.0 + step(0.4, beat));
                if (es(kind, 6.0)) {
                    float hole = length(q - vec2(-1.8, 0.0));
                    if (hole < 1.25) col = hole < 0.80 ? h3(2., 1., 6.) : brasa(4.0 + step(0.0, sin(an + t * 4.0)));
                    else col = brasa(2.0 + floor(2.4 * soft(q * 1.4 + vec2(t * 3.0, 0.0))));
                }
            } else if (m > 3.5) col = fuego(3.0 + step(0.0, sin(t * 50.0)), kind);
            else col = mix(adorno(4.0, kind), vec3(1.0), 0.4 + 0.4 * sin(t * 20.0));
        }
        // golpes: grietas con brasa
        if (p1.y > 0.0) {
            vec2 gq = q * 0.55 + 20.0;
            float cr = abs(soft(gq * 1.6) - soft(gq * 1.6 + 7.3));
            float where1 = soft(q * 0.33 + 3.0);
            if (where1 < p1.y * 0.95) {
                if (cr < 0.05) col = fuego(2.0 + floor(2.9 * soft(q * 2.0 + t * 1.6)), kind);
                else if (cr < 0.12) col = col * 0.35;
                else if (where1 < p1.y * 0.6) col = mix(col, vec3(dot(col, vec3(0.3, 0.5, 0.2))) * 0.45, 0.6);
            }
        }
        c = vec4(col, 1.0);
    }
    if (es(kind, 6.0)) {
        vec4 far = disco(q, -1.0, b, t);
        vec4 near = disco(q, 1.0, b, t);
        if (c.a < 0.05 && far.a > 0.0) c = far;
        if (near.a > 0.0) c = near;
    }
    // una sombra: solo la orilla tiene color
    if (es(kind, 3.0) && h >= 0.0) c.rgb = o > 0.5 ? c.rgb : h3(6., 4., 14.);
    // se arma o se deshace por cuadritos
    if (p2.y > 0.0) {
        float d = hash(floor(q * 1.3) + 11.0) * 0.6 + 0.4 * hash(floor(q * 3.1));
        if (d < p2.y) discard;
        if (d < p2.y + 0.10 && c.a > 0.0) c.rgb = mix(adorno(4.0, kind), vec3(1.0), 0.5);
    }
    if (c.a < 0.05) discard;
    gl_FragColor = vec4(mix(c.rgb, vec3(1.0), p1.x), c.a * p2.w);
}
