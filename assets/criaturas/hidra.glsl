// La hidra de Talasa: un cuello con su cabeza, un muñón, o un pedazo del lomo.
//
// p0: ángulo de la cabeza, boca 0..1, aletas abiertas 0..1, brillo 0..1
// p1: destello 0..1, tipo de cabeza 0..4, tamaño, qué se dibuja (0 cuello, 1 muñón, 2 lomo)
// p2: retoño 0..1, quemado 0..1, largo del cuello, espuma donde sale (0 no, 1 sí)
// pts 1..18: del agua a la nuca (x, y, radio, cuánto cuello va); el 0 y el 19 solo dicen hacia dónde
// sigue la curva, para que no se le noten las coyunturas
//
// Las cinco cabezas son de la misma especie, pero cada una tiene su cara: la que escupe agujas lleva
// un abanico de espinas; la que quema, cuernos de carnero; la que muerde, colmillos por fuera; la de
// las burbujas, una linterna en la frente; y la que llama a los peces, una corona de coral.
uniform sampler2D Skin;

vec3 sea(float i) { return pick(i, h3(7.,12.,28.), h3(10.,28.,50.), h3(13.,52.,70.), h3(22.,86.,92.), h3(52.,132.,108.), h3(120.,190.,126.), h3(214.,244.,176.)); }
vec3 pale(float i) { return pick(i, h3(26.,24.,46.), h3(54.,52.,82.), h3(92.,94.,118.), h3(138.,144.,152.), h3(184.,192.,178.), h3(220.,226.,200.), h3(250.,252.,228.)); }
vec3 flesh(float i) { return pick(i, h3(30.,8.,26.), h3(62.,14.,40.), h3(104.,24.,56.), h3(152.,40.,70.), h3(202.,72.,92.), h3(240.,128.,132.), h3(255.,196.,184.)); }
vec3 hue(float k) { return k < 0.5 ? h3(84., 226., 255.) : k < 1.5 ? h3(255., 92., 58.) : k < 2.5 ? h3(255., 206., 74.) : k < 3.5 ? h3(202., 122., 255.) : h3(140., 255., 122.); }
// lo que es del color de cada cabeza: de casi negro a casi blanco
vec3 web(float k, float i) {
    vec3 c = hue(k);
    i = clamp(i, 0.0, 6.0);
    return i < 4.5 ? mix(vec3(0.045, 0.045, 0.12), c * vec3(0.90, 0.84, 0.92), i / 4.5) : mix(c * vec3(0.90, 0.84, 0.92), vec3(1.0, 1.0, 0.94), (i - 4.5) / 2.4);
}
// brillo en escalones: del color de la cabeza al blanco
vec3 burn(float k, float g) { return g > 0.90 ? vec3(1.0, 1.0, 0.94) : g > 0.70 ? mix(hue(k), vec3(1.0), 0.55) : g > 0.46 ? hue(k) : g > 0.24 ? hue(k) * vec3(0.72, 0.60, 0.78) : hue(k) * vec3(0.36, 0.24, 0.44); }

vec4 scales(vec2 q) { return texture2D(Skin, (vec2(mod(floor(q.x), 96.0), 256.0 + mod(floor(q.y), 48.0)) + 0.5) / vec2(256.0, 512.0)); }
float scale1(vec2 q) { return (scales(q).r - 0.5) * 6.0; }
float scale2(vec2 q) { return (texture2D(Skin, (vec2(96.0 + mod(floor(q.x), 64.0), 256.0 + mod(floor(q.y), 48.0)) + 0.5) / vec2(256.0, 512.0)).r - 0.5) * 6.0; }

// el color propio de cada cabeza, en siete tonos
vec3 ownc(float k, float i) {
    if (k < 0.5) return pick(i, h3(7.,14.,42.), h3(12.,36.,80.), h3(18.,68.,118.), h3(30.,114.,160.), h3(66.,170.,200.), h3(140.,222.,230.), h3(228.,252.,250.));
    if (k < 1.5) return pick(i, h3(24.,8.,26.), h3(60.,18.,38.), h3(102.,30.,44.), h3(152.,50.,46.), h3(204.,88.,54.), h3(242.,148.,82.), h3(255.,218.,152.));
    if (k < 2.5) return pick(i, h3(26.,16.,24.), h3(60.,36.,32.), h3(104.,66.,34.), h3(154.,104.,38.), h3(206.,152.,52.), h3(242.,204.,98.), h3(255.,244.,184.));
    if (k < 3.5) return pick(i, h3(18.,10.,42.), h3(42.,22.,76.), h3(76.,40.,116.), h3(116.,66.,160.), h3(166.,108.,206.), h3(212.,164.,238.), h3(246.,226.,255.));
    return pick(i, h3(8.,22.,26.), h3(14.,50.,42.), h3(24.,88.,54.), h3(46.,132.,62.), h3(100.,180.,78.), h3(172.,220.,112.), h3(234.,250.,184.));
}
// la piel: el verde del mar, y hacia la cabeza cada escama va agarrando el color de la suya
vec3 hideof(float kind, float up, float k, vec2 ip) { float i = tint(k, ip); return up > 0.5 ? ownc(kind, i) : sea(i); }
// en la cara casi no hay tramado: a ese tamaño, los puntos sueltos ensucian
float flat1(float t, vec2 ip) { return clamp(floor(t + (bayer4(ip) - 0.5) * 0.26 + 0.5), 1.0, 6.0); }
// hueso, cuerno o coral
vec3 bonec(float kind, float i) { return kind > 3.5 ? pick(i, h3(44.,12.,38.), h3(98.,26.,58.), h3(158.,50.,74.), h3(212.,92.,88.), h3(244.,146.,112.), h3(255.,198.,148.), h3(255.,238.,204.)) : pale(i); }

// una púa curva en dos tramos
void spike(vec2 p, vec2 a, vec2 b, vec2 c, float r, float kind, float dark, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2;
    limb(p, a, b, r, r * 0.66, d, n, st);
    limb(p, b, c, r * 0.66, 0.3, d2, n2, s2);
    float along = st.x * 0.5;
    if (d2 < d) { d = d2; n = n2; along = 0.5 + s2.x * 0.5; }
    if (d > 0.0) return;
    float k = tone(n, 0.0, ip) + 0.9 - dark + 0.8 * along - (fract(along * 5.0) < 0.22 ? 1.2 : 0.0);
    o = vec4(d > -0.85 ? sea(0.0) : bonec(kind, clamp(floor(k + 0.5), 1.0, 6.0)), 1.0);
}

// aleta en abanico detrás de la quijada: varillas y membrana
void fan(vec2 p, vec2 c, float kind, float open, float a0, float a1, float R0, float rays, float dark, vec2 ip, inout vec4 o) {
    vec2 q = p - c;
    float l = length(q);
    if (l > R0 * 1.25 || l < 2.0) return;
    float a = atan(-q.y, q.x);
    float u = (a - a0) / (a1 - a0);
    if (u < -0.03 || u > 1.03) return;
    float f = abs(fract(u * rays) - 0.5) * 2.0;
    // la membrana cuelga entre varilla y varilla
    float R = R0 * (0.80 + 0.20 * f * f) * (0.80 + 0.20 * sin(clamp(u, 0.0, 1.0) * 3.14));
    if (l > R + (f > 0.86 ? 3.0 : 0.0)) return;
    vec3 k;
    if (f > 0.86) k = l > R + 1.8 ? sea(0.0) : bonec(kind, 4.0 - dark - 1.2 * u);
    else if (l > R - 1.1) k = sea(0.0);
    else {
        float t = 1.0 + 4.2 * pow(l / R, 1.6) - 0.9 * u - dark + (f < 0.12 ? 0.6 : 0.0);
        if (hash(floor(vec2(l / 3.0, u * rays * 2.0))) > 0.86) t -= 1.3;
        k = web(kind, tint(t, ip));
    }
    o = vec4(k, 1.0);
}

void hump(vec2 p, float t, vec2 ip, inout vec4 o) {
    // ───── el lomo: jorobas que asoman ─────
    vec2 r = vec2(p1.z, p1.z * 0.50);
    vec2 q = p / r;
    float e = length(q);
    float x = p.x / r.x;
    // la vela del espinazo
    float top = -sqrt(max(0.0, 1.0 - x * x)) * r.y;
    float f = fract(p.x / 13.0 + 0.5 - 0.02 * (top - p.y));
    float fr = abs(f * 2.0 - 1.0);
    float hgt = (23.0 + 7.0 * sin(p.x * 0.13)) * sqrt(max(0.0, 1.0 - x * x)) * (0.70 + 0.30 * fr * fr);
    float up = top - p.y;
    bool bone = fr > 0.80;
    if (abs(x) < 0.97 && up > -3.0 && up < hgt + (bone ? 3.0 : 0.0)) {
        float g = up / max(hgt, 0.1);
        vec3 c = bone ? pale(tint(4.4 - 2.4 * (1.0 - g), ip)) : web(4.0, tint(0.8 + 3.6 * g * g, ip)) * vec3(0.72, 0.95, 0.90);
        if (up > hgt - 1.1 && !bone) c = sea(0.0);
        o = vec4(c, 1.0);
    }
    if (e < 1.0 && p.y < 2.0) {
        vec3 n = normalize(vec3(q * vec2(0.8, 1.0), sqrt(max(0.04, 1.0 - e * e))));
        float k = tone(n, 0.0, ip) * 0.92;
        k += scale1(vec2(p.y * 1.5 + 0.006 * p.x * p.x + 200.0, p.x + 300.0)) * (k > 1.4 ? 0.62 : 0.30);
        vec3 c = sea(tint(k, ip));
        float spot = length(vec2(fract(p.x / 21.0) - 0.5, (p.y + r.y * 0.36 - 0.004 * p.x * p.x) / 21.0));
        if (spot < 0.14) c = burn(0.0, 0.45 + 0.45 * sin(t * 2.0 + p.x * 0.06));
        if ((1.0 - e) * r.y < 1.2) c = sea(0.0);
        o = vec4(c, 1.0);
    }
    // el agua que lo rodea
    float edge = r.x * 1.12 + 5.0 * sin(p.y * 0.4 + t * 3.0);
    if (abs(p.x) < edge && p.y > -3.0 && p.y < 9.0) {
        float fo = soft(vec2(p.x / 6.0 + t * 1.6, p.y / 2.4 - t));
        float th = 0.30 + 0.05 * p.y;
        if (fo > th) o = vec4(fo > th + 0.30 ? h3(214., 244., 246.) : h3(124., 196., 220.), 1.0);
        else if (p.y < 5.0) o = vec4(h3(18., 58., 104.), 1.0);
    }
}

void neck(float d, vec3 n, float side, float along, float rad, float u, vec2 ip, inout vec4 o) {
    float open = p0.z;
    float glow = p0.w;
    float kind = p1.y;
    float s = p1.z;
    float t = time;
    float own = 1.25 * smoothstep(0.30, 1.0, u);
    if (d > 0.0) {
        if (side < 0.55 || u < 0.012 || u > 0.988) return;
        // la aleta del lomo: espinas que se echan para atrás y membrana festoneada
        float f = fract((along + d * 0.75) / 12.5);
        float fr = abs(f * 2.0 - 1.0);
        float hgt = (8.0 + 12.0 * sin(clamp(u, 0.0, 1.0) * 3.0)) * s * (0.66 + 0.34 * fr * fr) * (0.80 + 0.38 * open);
        bool bone = fr > 0.80;
        if (d > hgt + (bone ? 2.6 : 0.0)) return;
        float g = d / hgt;
        vec3 c;
        if (bone) c = d > hgt + 1.6 ? sea(0.0) : fr > 0.92 ? bonec(kind, 5.0 - 2.0 * (1.0 - g)) : bonec(kind, 3.0 - 1.5 * (1.0 - g));
        else {
            float k = 0.7 + 4.0 * g * g + glow * 1.2 * g + (fr < 0.10 ? 0.5 : 0.0);
            if (hash(floor(vec2((along + d * 0.75) / 5.0, d / 3.0))) > 0.84) k -= 1.0;
            c = hgt - d < 1.1 ? sea(0.0) : web(kind, tint(k, ip));
        }
        o = vec4(c, 1.0);
        return;
    }
    float k = tone(n, 0.0, ip) * 1.06 - 0.15;
    vec3 c;
    // la panza: placas que abrazan el cuello
    float belly = -0.34;
    if (side < belly) {
        float w = (side - belly) / (1.0 + belly);
        float f = fract((along - 3.4 * w * w) / 7.0);
        k += 0.8 - (f < 0.15 ? 2.0 : f < 0.32 ? -0.9 : 0.4 * f);
        if (side > belly - 0.10) k -= 1.4;
        c = pale(tint(k, ip));
    } else {
        float ar = asin(clamp(side, -1.0, 1.0)) * rad * 1.15;
        vec4 sc = scales(vec2(along + 400.0, ar + 480.0));
        float rel = (sc.r - 0.5) * 6.0;
        k += rel * (k > 3.6 ? 0.75 : k > 1.6 ? 0.62 : 0.32);
        // manchas anchas, como de tigre
        float band = sin(along * 0.115 + 1.4 * sin(side * 2.2 + along * 0.02));
        if (band > 0.45 && side > 0.05) { k -= 0.8; own += 0.45; }
        // la hilera de escudos junto a la aleta
        if (side > 0.74) {
            float f = fract(along / 9.0);
            k = 3.6 + (f < 0.16 ? -2.8 : f < 0.45 ? 1.2 : 0.0) - 5.0 * max(side - 0.90, 0.0);
            own *= 0.6;
        }
        c = hideof(kind, step(sc.b, own), k, ip);
        // brillo de mojado
        if (n.x * -0.46 + n.y * -0.70 + n.z * 0.55 > 0.955 && rel > 0.4) c = mix(c, vec3(0.92, 1.0, 0.98), 0.8);
        // luces a lo largo: corren hacia la boca cuando va a atacar
        float m = (fract(along / 15.0) - 0.5) * 15.0;
        float l = length(vec2(m, (side + 0.10) * rad));
        float wave = 0.40 + 0.26 * sin(t * 2.0 + along * 0.05) + glow * (0.45 + 0.6 * sin(along * 0.09 - t * 15.0));
        if (l < 3.0 * s) c = l > 2.1 * s ? sea(0.0) : burn(kind, clamp(wave + (l < 1.1 * s ? 0.34 : 0.0), 0.12, 1.0));
    }
    if (d > -1.05) c = sea(0.0);
    o = vec4(c, 1.0);
}

float lipline(float x) { return 4.6 + 1.5 * sin(x * 0.13 + 0.4) + 1.2 * smoothstep(-28.0, -40.0, x); }

void face(vec2 h, vec2 ip, inout vec4 o) {
    float jaw = p0.y;
    float open = p0.z;
    float glow = p0.w;
    float kind = p1.y;
    float s = p1.z;
    float t = time;
    float px = 1.0 / s;
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    vec4 b = vec4(0.0);   // lo de atrás de la cabeza

    // ── de adelante hacia atrás: primero lo que va sobre la cara ──
    // la linterna de la que sopla burbujas
    if (kind > 2.5 && kind < 3.5) {
        vec2 a = vec2(-6.0, -13.0);
        vec2 z = vec2(-36.0 + 1.5 * sin(t * 1.9), -25.0 + 2.5 * sin(t * 2.6));
        vec2 m = vec2(-16.0, -34.0);
        vec2 pa = a;
        float best = 1e4;
        for (int i = 1; i <= 6; i++) {
            float u = float(i) / 6.0;
            vec2 pb = mix(mix(a, m, u), mix(m, z, u), u);
            limb(h, pa, pb, 1.7, 1.5, d, n, st);
            best = min(best, d);
            pa = pb;
        }
        float l = length(h - z);
        if (l < 5.6) { o = vec4(l > 5.6 - px ? sea(0.0) : burn(kind, 1.02 - l * 0.11 + 0.18 * glow + 0.06 * sin(t * 7.0)), 1.0); return; }
        if (best < 0.0) { o = vec4(best > -0.7 ? sea(0.0) : web(kind, 3.6), 1.0); return; }
        if (l < 11.0 + 5.0 * glow && bayer4(ip) > l / (13.0 + 5.0 * glow)) b = vec4(hue(kind) * 0.55, 1.0);
    }
    // cuernos de carnero de la que quema
    if (kind > 0.5 && kind < 1.5) {
        vec2 q = h - vec2(13.0, -9.0);
        float l = length(q / vec2(1.0, 0.92));
        float a = atan(q.y, q.x);
        float sp = 11.5 - 1.9 * (a + 3.14) * 0.62;
        float w = 4.6 - 0.42 * (a + 3.14);
        float e = abs(l - sp) - w;
        if (e < 0.0 && a < 2.5) {
            float y = (l - sp) / w;
            float k = 3.6 - 1.8 * y * sign(-q.y + 2.0) + (fract(a * 2.6) < 0.24 ? -1.9 : 0.5);
            o = vec4(e > -px ? sea(0.0) : pale(clamp(floor(k), 1.0, 6.0)), 1.0);
            return;
        }
        spike(h, vec2(2.0, -11.0), vec2(8.0, -21.0), vec2(20.0, -28.0), 4.0, kind, 0.0, ip, o);
        if (o.a > 0.5) return;
    }
    // el ojo, al fondo y con la ceja encima
    vec2 e = h - vec2(-10.0, -2.6);
    float roof = e.y + 1.1 + 0.30 * e.x;
    float sill = 2.7 - e.y - 0.045 * e.x * e.x - 0.12 * e.x;
    float eye = min(roof, sill);
    if (kind > 2.5 && kind < 3.5) eye = min(4.4 - length(e - vec2(0.5, 0.2)), roof + 2.4);
    if (eye > -px * 1.5 && abs(e.x) < 8.0) {
        vec3 c = sea(0.0);
        if (eye > 0.0) {
            c = burn(kind, 0.98 - abs(e.x + 0.6) * 0.10 + 0.3 * glow);
            if (abs(e.x + 1.0 - 0.15 * e.y) < 0.8) c = vec3(0.05, 0.02, 0.09);
        }
        o = vec4(c, 1.0);
        return;
    }
    // colmillos de abajo que se salen, en la que muerde
    float ja = 0.62 * jaw;
    vec2 j = h - vec2(6.0, 4.0);
    j = vec2(j.x * cos(ja) - j.y * sin(ja), j.x * sin(ja) + j.y * cos(ja));
    if (kind > 1.5 && kind < 2.5) {
        spike(j, vec2(-28.0, 6.0), vec2(-31.0, -4.0), vec2(-29.0, -13.0), 2.9, kind, 0.0, ip, o);
        if (o.a < 0.5) spike(j, vec2(-36.0, 6.0), vec2(-40.0, -2.0), vec2(-39.0, -9.0), 2.5, kind, 0.0, ip, o);
        if (o.a > 0.5) return;
    }
    // colmillos de arriba
    for (int i = 0; i < 8; i++) {
        float fi = float(i);
        float big = i == 5 ? 1.0 : i == 2 ? 0.7 : i == 7 ? 0.35 : 0.0;
        float x = -9.0 - 4.3 * fi;
        float y0 = min(lipline(x), 4.2 + 1.4 * smoothstep(-41.0, -29.0, x)) - 1.0;
        float q = (h.y - y0) / (4.0 + 6.5 * big);
        float w = 1.7 + 0.9 * big;
        if (q > 0.0 && q < 1.0) {
            float dx = h.x - x + q * (1.2 + 1.5 * big);
            if (abs(dx) < w * (1.0 - q)) { o = vec4(pale(dx < 0.0 ? 6.0 : 4.0), 1.0); return; }
        }
    }
    // ── cráneo, hocico y nariz ──
    ao = 0.0;
    float bulk = kind > 1.5 && kind < 2.5 ? 1.0 : 0.0;
    limb(h, vec2(9.0, -1.0), vec2(-9.0, -3.0), 13.0, 10.5 + bulk, d, n, st);
    limb(h, vec2(-9.0, -3.0), vec2(-29.0, -1.0), 9.6 + bulk, 6.2 + bulk, d2, n2, s2);
    join(d, n, ao, d2, n2, 5.0);
    limb(h, vec2(-29.0, -1.0), vec2(-41.0, -0.6), 6.2 + bulk, 4.6 + bulk, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    limb(h, vec2(-38.0, -4.0), vec2(-40.5, -3.6), 3.4, 2.8, d2, n2, s2);
    join(d, n, ao, d2, n2, 2.0);
    float ly = lipline(h.x);
    if (d < 0.0 && h.y < ly) {
        // dos planos: el lomo del hocico mira al cielo y el cachete al frente
        float ridge = h.y + 6.6 + 0.10 * h.x + 0.9 * sin(h.x * 0.22);
        if (h.x < 2.0) n = normalize(mix(n, ridge < 0.0 ? vec3(-0.35, -0.92, 0.30) : vec3(-0.30, 0.02, 0.80), 0.55));
        // el músculo de la quijada
        vec2 ck = (h - vec2(7.5, 0.5)) / vec2(10.0, 8.5);
        float cl = length(ck);
        if (cl < 1.0) n = normalize(vec3(ck * vec2(0.85, 0.95) - vec2(0.10, 0.25), sqrt(max(0.1, 1.0 - cl * cl))));
        else if (cl < 1.22 && ck.y > -0.5 && ck.x < 0.2) ao = 0.9;
        float k = tone(n, ao, ip) * 0.98 - 0.35;
        k += scale2(h * (h.x > -14.0 ? 1.0 : 1.35) + 130.0) * (k > 1.8 && k < 4.6 ? 0.36 : 0.16);
        // sombra de la ceja
        // la ceja: un filo de hueso que sale de la frente y se clava hacia la nariz
        float bw = h.y + 7.4 + 0.30 * (h.x + 10.0);
        float bl = clamp((h.x + 20.0) / 8.0, 0.0, 1.0) * clamp((9.0 - h.x) / 8.0, 0.0, 1.0);
        if (abs(bw) < 3.0 * bl) k = bw < -1.2 * bl ? 5.4 : bw < 1.2 * bl ? 4.2 : 2.6;
        else if (bw > 0.0 && bw < 4.6 * bl) k -= 2.2;
        // surco del hocico
        float ray = h.y + 0.6 + 0.10 * h.x + 1.1 * sin(h.x * 0.26);
        if (h.x < -16.0 && abs(ray) < 0.7) k -= 1.5; else if (h.x < -16.0 && abs(ray - 1.4) < 0.7) k += 0.9;
        vec3 c = ownc(kind, flat1(k, ip));
        // el labio
        float to = ly - h.y;
        if (to < px) c = sea(0.0); else if (to < px * 3.0) c = pale(flat1(k * 0.7 + 1.9, ip));
        // agallas
        for (int i = 0; i < 3; i++) {
            float x = h.x - 12.0 - 3.6 * float(i) + 0.09 * (h.y - 1.0) * (h.y - 1.0);
            if (abs(x) < 0.8 && h.y > -5.0 + float(i) && h.y < 6.0 - float(i)) c = glow > 0.15 ? burn(kind, 0.35 + 0.6 * glow) : sea(1.0);
        }
        vec2 z = h - vec2(-40.0, -4.2);
        if (length(z / vec2(1.9, 1.2)) < 1.0) c = sea(0.0);
        if (d > -px) c = sea(0.0);
        o = vec4(c, 1.0);
        return;
    }
    // ── quijada ──
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float big = i == 6 ? 1.0 : i == 3 ? 0.5 : 0.0;
        if (big < 0.4 && jaw < 0.18) continue;
        vec2 a = vec2(-11.0 - 4.4 * fi, 2.2 + 0.2 * fi);
        float q = (a.y - j.y) / (4.2 + 4.0 * big);
        if (q > 0.0 && q < 1.0 && abs(j.x - a.x + q) < (1.7 + 0.5 * big) * (1.0 - q)) { o = vec4(pale(j.x < a.x ? 5.0 : 3.0), 1.0); return; }
    }
    ao = 0.0;
    limb(j, vec2(-1.0, 4.5), vec2(-22.0, 6.6), 8.2 + bulk * 2.0, 5.6 + bulk * 2.0, d, n, st);
    limb(j, vec2(-22.0, 6.6), vec2(-39.0, 5.6), 5.6 + bulk * 2.0, 3.4 + bulk * 1.6, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    float gum = 1.2 + 0.6 * sin(j.x * 0.25);
    if (d < 0.0 && j.y > gum) {
        float k = tone(n, ao, ip) + 0.3;
        // con la boca cerrada, la de arriba le hace sombra
        if (jaw < 0.35 && h.y < ly + 4.0) k -= 1.6;
        vec3 c;
        if (j.y > 8.4 + 0.10 * j.x + 0.5 * sin(j.x * 0.4)) { float f = fract(j.x / 5.5); c = pale(flat1(k + 0.8 - (f < 0.2 ? 1.8 : f < 0.42 ? -0.6 : 0.0), ip)); }
        else c = ownc(kind, flat1(k + scale2(j * 1.2 + 40.0) * 0.30, ip));
        if (j.y < gum + px * 1.6) c = flesh(4.0);
        if (d > -px) c = sea(0.0);
        o = vec4(c, 1.0);
        return;
    }
    // barbas de pez que ondean
    for (int i = 0; i < 2; i++) {
        float fi = float(i);
        vec2 m = j - vec2(-31.0 + 9.0 * fi, 9.5);
        float l = 16.0 - 3.0 * fi;
        if (m.y > 0.0 && m.y < l && abs(m.x - m.y * 0.35 - 2.6 * sin(m.y * 0.32 - t * 5.0 + fi)) < 1.15 - 0.045 * m.y) { o = vec4(web(kind, 5.0 - m.y * 0.22), 1.0); return; }
    }
    // ── por dentro de la boca ──
    if (jaw > 0.04) {
        // la lengua, partida en dos
        vec2 g = j - vec2(-12.0, 1.0);
        float ty = -1.5 * sin(clamp(-g.x / 24.0, 0.0, 1.0) * 3.0) - 1.6 * jaw + 1.2 * sin(t * 9.0 + g.x * 0.2) * smoothstep(-10.0, -26.0, g.x);
        float fork = g.x < -20.0 ? 1.3 * (-20.0 - g.x) / 6.0 : 0.0;
        if (glow < 0.5 && g.x < 6.0 && g.x > -27.0 && jaw > 0.25 && min(abs(g.y - ty - fork), abs(g.y - ty + fork)) < (g.x < -20.0 ? 0.8 : 1.7)) { o = vec4(flesh(g.y < ty ? 5.0 : 3.0), 1.0); return; }
        vec2 m = h - vec2(-13.0, 6.0 + 9.0 * jaw);
        float l = length(m / vec2(23.0, 2.5 + 11.0 * jaw));
        if (l < 1.0 && m.x > -19.0) {
            // la garganta; cuando carga, una bola de luz con chispas
            vec3 c = flesh(clamp(floor(2.6 - 2.4 * l + (bayer4(ip) - 0.5) * 0.8), 0.0, 3.0));
            float bl = length(m - vec2(-2.0, 0.0)) / (3.0 + 10.0 * glow * (0.4 + 0.6 * jaw));
            float g2 = glow * (1.25 - bl * 0.62) + (hash(floor(ip / 2.0) + floor(t * 18.0)) > 0.90 ? 0.2 * glow : 0.0);
            if (g2 > 0.22) c = burn(kind, g2);
            o = vec4(c, 1.0);
            return;
        }
    }

    // ── y lo que le sale por detrás ──
    if (kind < 0.5) {
        // abanico de espinas largas
        for (int i = 0; i < 6; i++) {
            float fi = float(i);
            float a = 0.30 - 0.34 * fi - 0.16 * open * (fi - 1.5);
            vec2 dir = vec2(cos(a), sin(a));
            vec2 c0 = vec2(8.0, -3.0) + dir * 9.0;
            float len = 25.0 + 7.0 * sin(fi * 1.4 + 0.8);
            spike(h, c0, c0 + dir * len * 0.55, c0 + dir * len + vec2(4.0, 2.0), 2.3, kind, 0.4, ip, o);
            if (o.a > 0.5) return;
        }
        fan(h, vec2(8.0, -3.0), kind, open, -0.42 - 0.2 * open, 1.72, 25.0 + 4.0 * open, 6.0, 0.3, ip, o);
    } else if (kind < 1.5) {
        fan(h, vec2(11.0, 2.0), kind, open, mix(-0.10, -0.75, open), mix(0.55, 0.62, open), mix(18.0, 28.0, open), 4.0, 0.2, ip, o);
    } else if (kind < 2.5) {
        // placas de armadura en la nuca
        for (int i = 0; i < 4; i++) {
            float fi = float(i);
            vec2 a = vec2(1.0 + 7.5 * fi, -10.5 + 1.8 * fi);
            spike(h, a, a + vec2(5.5, -7.0), a + vec2(13.0, -11.0 - 1.5 * open), 5.2 - 0.5 * fi, kind, 0.25 * fi, ip, o);
            if (o.a > 0.5) return;
        }
        fan(h, vec2(12.0, 3.0), kind, open, mix(-0.20, -0.80, open), mix(0.35, 0.45, open), mix(16.0, 24.0, open), 3.0, 0.4, ip, o);
    } else if (kind < 3.5) {
        // velos: tres aletas blandas, una sobre otra
        for (int i = 0; i < 3; i++) {
            float fi = float(i);
            float sw = 0.12 * sin(t * 2.2 - fi);
            fan(h, vec2(8.0 + 2.0 * fi, -4.0 + 3.0 * fi), kind, open, -0.70 + 0.50 * (2.0 - fi) + sw, 0.10 + 0.62 * (2.0 - fi) + sw, 26.0 + 5.0 * open - 2.0 * fi, 3.0, 0.35 * fi, ip, o);
            if (o.a > 0.5) return;
        }
    } else {
        // corona de coral
        for (int i = 0; i < 4; i++) {
            float fi = float(i);
            vec2 a = vec2(-3.0 + 6.0 * fi, -11.0 + 1.6 * fi);
            float tall = 17.0 + 8.0 * sin(fi * 1.3 + 0.7);
            vec2 m = a + vec2(3.0 + 1.6 * fi, -tall * 0.55);
            vec2 z = a + vec2(5.0 + 4.2 * fi, -tall);
            limb(h, a, m, 2.9, 2.3, d, n, st);
            limb(h, m, z, 2.3, 1.7, d2, n2, s2);
            if (d2 < d) { d = d2; n = n2; }
            limb(h, m, m + vec2(-5.0 + 1.5 * fi, -6.5), 1.9, 1.4, d2, n2, s2);
            if (d2 < d) { d = d2; n = n2; }
            if (d < 0.0) { o = vec4(d > -px ? sea(0.0) : bonec(kind, clamp(floor(tone(n, 0.0, ip) + 1.2), 1.0, 6.0)), 1.0); return; }
        }
        fan(h, vec2(11.0, 0.0), kind, open, mix(-0.35, -0.95, open), mix(0.75, 1.15, open), mix(22.0, 34.0, open), 6.0, 0.0, ip, o);
    }
    if (o.a < 0.5) o = b;
}

void stump(vec2 m, vec2 p, float t, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st;
    float kind = p1.y;
    float burnt = p2.y;
    float g = p2.x * (1.0 - burnt);
    // dos crías que asoman: primero un bulto, luego un hocico, y al final abren los ojos
    for (int i = 0; i < 2; i++) {
        if (g < 0.03) continue;
        float sg = i == 0 ? -1.0 : 1.0;
        float k = 0.55 + 0.75 * g;
        float wob = 0.8 * sin(t * 11.0 + float(i) * 2.0);
        vec2 c0 = vec2(-1.0 - 13.0 * g, sg * (4.5 + 8.5 * g) + wob);
        vec2 e = rot(m - c0, -sg * 0.30 * g) / k;
        // ojo: una raya cerrada, y al final abierto
        vec2 y = e - vec2(-1.5, -1.6);
        if (abs(y.x) < 2.8 && abs(y.y - 0.10 * y.x * y.x * (g > 0.78 ? -1.0 : 1.0)) < (g > 0.78 ? 1.3 : 0.5)) { o = vec4(g > 0.78 && abs(y.x) > 0.5 ? burn(kind, 0.95) : sea(0.0), 1.0); return; }
        float d2; vec3 n2; vec2 s2; float ao = 0.0;
        limb(e, vec2(3.0, -0.5), vec2(-3.0, -0.5), 7.6, 6.4, d, n, st);
        limb(e, vec2(-3.0, 0.2), vec2(-10.5, 1.0), 5.6, 4.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 2.5);
        if (d < 0.0) {
            float tn = tone(n, ao, ip) + 0.2 + scale2(e * 1.2 + 30.0) * 0.22;
            vec3 c = ownc(kind, flat1(tn, ip));
            float lp = e.y - 2.6 + 0.12 * e.x;
            if (e.x < 0.5 && abs(lp) < 0.5) c = sea(0.0); else if (e.x < 0.5 && lp > 0.0) c = pale(tint(tn + 0.8, ip));
            if (length(e - vec2(-12.0, -0.6)) < 0.8) c = sea(0.0);
            if (d > -1.0 / k) c = sea(0.0);
            o = vec4(c, 1.0);
            return;
        }
        limb(m, vec2(3.0, sg * 3.0), c0, 7.5 * k, 6.0 * k, d, n, st);
        if (d < 0.0) { o = vec4(d > -0.9 ? sea(0.0) : flesh(clamp(floor(tone(n, 0.0, ip) + 0.6 - (fract(st.x * 3.0) < 0.3 ? 1.0 : 0.0)), 1.0, 5.0)), 1.0); return; }
    }
    // la carne: anillos, con el hueso al centro
    vec2 q = m / vec2(7.0, 12.5);
    float l = length(q) + 0.05 * sin(atan(q.y, q.x) * 9.0);
    if (l < 1.10) {
        vec3 c = flesh(l < 0.62 ? (fract(l * 4.2) > 0.6 ? 5.0 : 3.0) : l < 0.92 ? 4.0 : 2.0);
        if (l < 0.40) c = pale(l < 0.17 ? 2.0 : m.y < 0.0 ? 6.0 : 4.0);
        // quemado: costra y brasas
        if (burnt > 0.5) {
            float em = hash(floor(p / 2.0));
            c = em > 0.80 ? mix(h3(255., 120., 40.), h3(255., 214., 110.), step(0.0, sin(t * 8.0 + p.x))) : em > 0.4 ? h3(40., 30., 38.) : h3(20., 15., 24.);
        }
        if (l > 1.0) c = sea(0.0);
        o = vec4(c, 1.0);
        return;
    }
    // gotas
    if (burnt < 0.5) for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float f = fract(t * 1.3 + fi * 0.37);
        vec2 z = p - (pts[18].xy + vec2(-4.0 + 5.0 * fi, 8.0 + 26.0 * f * f));
        if (abs(z.x) < 1.1 && abs(z.y) < 1.8) o = vec4(flesh(5.0 - 3.0 * f), 1.0);
    }
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float s = p1.z;
    float mode = p1.w;
    float t = time;
    vec4 o = vec4(0.0);
    if (mode > 1.5) {
        hump(p, t, ip, o);
        if (o.a < 0.5) discard;
        gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
        return;
    }

    // el tramo de cuello que queda más cerca: una sola cuenta barata por tramo
    vec4 A = pts[1];
    vec4 B = pts[2];
    vec2 before = pts[0].xy;
    vec2 after = pts[3].xy;
    float best = 1e9;
    for (int i = 0; i < 17; i++) {
        vec4 a = pts[i + 1];
        vec4 b = pts[i + 2];
        vec2 ab = b.xy - a.xy;
        vec2 v = p - a.xy;
        v -= ab * clamp(dot(v, ab) / max(dot(ab, ab), 0.001), 0.0, 1.0);
        float q = dot(v, v);
        if (q < best) { best = q; A = a; B = b; before = pts[i].xy; after = pts[i + 3].xy; }
    }
    vec2 head = pts[18].xy;
    vec2 h = p - head;
    float reach = mode < 0.5 ? 60.0 * s : 34.0 * s;
    bool close = dot(h, h) < reach * reach;
    vec2 b = p - pts[1].xy;
    float br = pts[1].z;
    bool wet = p2.w > 0.5 && abs(b.x) < br * 2.6 && abs(b.y) < br * 1.2;
    // casi todo el cuadro es aire
    float far = 27.0 * s + max(A.z, B.z);
    if (!close && !wet && best > far * far) discard;
    // dónde cae sobre la curva: entre las dos perpendiculares de sus puntas
    vec2 ta = normalize(B.xy - before);
    vec2 tb = normalize(after - A.xy);
    float fa = dot(p - A.xy, ta);
    float fb = dot(p - B.xy, tb);
    float at = clamp(fa / max(fa - fb, 0.001), 0.0, 1.0);
    float rad = mix(A.z, B.z, at);
    vec2 v = p - mix(A.xy, B.xy, at);
    float d = length(v) - rad;

    // ───── la espuma donde sale del agua ─────
    if (wet) {
        vec2 rr = vec2(br * 1.75, br * 0.72);
        float el = length(b / rr);
        float fo = soft(vec2(atan(b.y, b.x) * 5.0, el * 6.0 - t * 2.2)) + 0.25 * soft(p / 2.5 + t);
        bool front = b.y > -2.0;
        if (el < 1.0 && front) o = vec4(fo > 0.68 ? h3(222., 248., 248.) : fo > 0.46 ? h3(120., 196., 220.) : fo > 0.34 ? h3(48., 118., 164.) : h3(16., 54., 98.), 1.0);
        else if (el < 1.34 && el > 0.86 && fo > 0.52 && front) o = vec4(fo > 0.72 ? h3(222., 248., 248.) : h3(110., 186., 214.), 1.0);
    }
    // ───── cabeza o muñón ─────
    if (o.a < 0.5 && close) {
        float ca = cos(p0.x);
        float sa = sin(p0.x);
        h = vec2(h.x * ca + h.y * sa, -h.x * sa + h.y * ca) / s;
        // la luz viene siempre del mismo lado aunque la cabeza gire
        if (mode < 0.5) face(h, ip, o);
        else stump(h, p, t, ip, o);
    }
    // ───── cuello ─────
    if (o.a < 0.5) {
        vec2 dir = normalize(mix(ta, tb, at));
        // hacia el lomo es positivo
        float side = (dir.x * v.y - dir.y * v.x) / rad;
        vec2 q = v / rad;
        float along = mix(A.w, B.w, at);
        neck(d, vec3(q, sqrt(1.0 - min(dot(q, q), 0.98))), side, along, rad, along / max(p2.z, 1.0), ip, o);
    }
    // el resto del charco, por detrás
    if (o.a < 0.5 && wet) {
        vec2 rr = vec2(br * 1.75, br * 0.72);
        float el = length(b / rr);
        float fo = soft(vec2(atan(b.y, b.x) * 5.0, el * 6.0 - t * 2.2)) + 0.25 * soft(p / 2.5 + t);
        if (el < 1.34 && el > 0.86 && fo > 0.52) o = vec4(fo > 0.72 ? h3(214., 244., 246.) : h3(110., 186., 214.), 1.0);
    }
    if (o.a < 0.5) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
