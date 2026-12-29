// El dragón de faroles de Neópolis: papel, bambú y fuego.
//
// p0: ángulo (hacia dónde va), boca 0..1, encendido 0..1, furia 0..1
// p1: destello 0..1, parte (0 farol, 1 cabeza, 2 cola), radio, de qué lado va el lomo (±1)
// p2: número del farol, cuánto falta para encenderlo 0..1, patas 0/1
vec3 paper(float i) { return pick(i, h3(24.,8.,26.), h3(58.,14.,40.), h3(104.,22.,46.), h3(156.,34.,46.), h3(208.,58.,50.), h3(242.,104.,66.), h3(255.,176.,110.)); }
vec3 gold(float i) { return pick(i, h3(32.,16.,24.), h3(78.,40.,26.), h3(134.,78.,26.), h3(190.,124.,34.), h3(232.,176.,58.), h3(252.,220.,110.), h3(255.,250.,204.)); }
vec3 jade(float i) { return pick(i, h3(8.,18.,34.), h3(12.,42.,60.), h3(16.,76.,86.), h3(26.,122.,110.), h3(64.,176.,134.), h3(132.,222.,160.), h3(214.,252.,206.)); }
vec3 ivory(float i) { return pick(i, h3(40.,32.,48.), h3(84.,72.,84.), h3(134.,122.,122.), h3(184.,172.,158.), h3(222.,212.,192.), h3(244.,238.,222.), h3(255.,255.,248.)); }
vec3 fire(float k) { return k > 0.86 ? h3(255., 252., 220.) : k > 0.66 ? h3(255., 226., 120.) : k > 0.44 ? h3(255., 168., 56.) : k > 0.24 ? h3(244., 92., 44.) : h3(170., 34., 50.); }

// hacia dónde mira en la escena un relieve que está girado
vec3 CS;
vec3 turned(vec3 n) { return vec3(n.x * CS.x - n.y * CS.z * CS.y, n.x * CS.y + n.y * CS.z * CS.x, n.z); }

// llamita de papel: punta afilada que ondea
void flame(vec2 p, vec2 a, vec2 dir, float len, float w, float ph, vec3 c0, vec3 c1, vec2 ip, inout vec4 o) {
    vec2 v = p - a;
    float s = dot(v, dir);
    float y = dir.x * v.y - dir.y * v.x;
    if (s < -2.0 || s > len) return;
    float u = clamp(s / len, 0.0, 1.0);
    y += w * 0.9 * u * sin(u * 4.0 - time * 7.0 + ph);
    float hw = w * (1.0 - u) * (0.55 + 0.75 * sin(min(u * 2.6 + 0.5, 3.14)));
    if (abs(y) > hw) return;
    vec3 c = mix(c0, c1, clamp(u * 1.3 + (bayer4(ip) - 0.5) * 0.4, 0.0, 1.0));
    if (abs(y) < 0.7 && u < 0.7) c = mix(c, vec3(1.0), 0.25);
    if (hw - abs(y) < 0.95) c = c0 * 0.35;
    o = vec4(c, 1.0);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float an = p0.x;
    float mouth = p0.y;
    float lit = p0.z;
    float rage = p0.w;
    float mode = p1.y;
    float R = p1.z;
    float up = p1.w;
    float id = p2.x;
    float t = time;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    // x hacia adelante, y hacia la panza
    float ca = cos(an); float sa = sin(an);
    vec2 q = vec2(p.x * ca + p.y * sa, (-p.x * sa + p.y * ca) * up);
    CS = vec3(ca, sa, up);
    float beat = 0.86 + 0.14 * sin(t * 9.0 + id * 1.7);

    if (mode < 0.5) {
        // ───── un farol ─────
        // aletas de papel en el lomo
        flame(q, vec2(-1.0, -R * 0.80), normalize(vec2(-0.75, -1.0)), R * 1.05, R * 0.42, id, gold(2.0), gold(5.0), ip, o);
        flame(q, vec2(R * 0.5, -R * 0.74), normalize(vec2(-0.75, -1.0)), R * 0.78, R * 0.34, id + 1.0, jade(2.0), jade(5.0), ip, o);
        // la seda que lo une con el siguiente
        if (abs(q.x) < R * 1.55 && abs(q.y) < R * 0.52) {
            float k = 3.4 - 2.6 * (q.y / (R * 0.52)) - (mod(floor(q.x / 3.0), 2.0) < 1.0 ? 1.0 : 0.0);
            o = vec4(abs(q.y) > R * 0.52 - 1.1 ? paper(0.0) : jade(tint(k, ip)), 1.0);
        }
        // patas con garras
        if (p2.z > 0.5) {
            for (int i = 0; i < 2; i++) {
                float fi = float(i);
                float sw = 3.0 * sin(t * 6.0 + id + fi * 2.4);
                vec2 a = vec2(-2.0 + 5.0 * fi, R * 0.7);
                vec2 b = a + vec2(-5.0 + sw, R * 0.62);
                vec2 c = b + vec2(6.0 + sw * 0.6, R * 0.30);
                limb(q, a, b, 4.6, 3.4, d, n, st);
                limb(q, b, c, 3.4, 2.4, d2, n2, s2);
                join(d, n, ao, d2, n2, 2.0);
                if (d < 0.0) o = vec4(d > -1.0 ? paper(0.0) : jade(tint(tone(turned(n), 0.0, ip) - fi * 0.8, ip)), 1.0);
                for (int j = 0; j < 3; j++) {
                    float a2 = -0.5 + 0.6 * float(j);
                    limb(q, c, c + vec2(cos(a2), sin(a2) + 0.4) * 5.0, 1.5, 0.3, d2, n2, s2);
                    if (d2 < 0.0) o = vec4(gold(5.0 - fi), 1.0);
                }
            }
        }
        // la bola de papel, con sus costillas de bambú
        vec2 e = q / vec2(R * 0.92, R);
        float l = length(e);
        if (l < 1.0) {
            float z = sqrt(max(0.0, 1.0 - l * l));
            // la luz es de la escena, no del farol: se deshace el giro
            vec2 w = vec2(q.x * ca - q.y * up * sa, q.x * sa + q.y * up * ca) / R;
            n = normalize(vec3(w, z + 0.05));
            float k = tone(n, 0.0, ip);
            // costillas: meridianos
            float rib = abs(fract((asin(clamp(e.x / max(sqrt(1.0 - e.y * e.y), 0.05), -1.0, 1.0)) / 3.1416 + 0.5) * 6.0) - 0.5);
            bool bone = rib > 0.40;
            vec3 dark = paper(tint(k * 0.72 - (bone ? 1.0 : 0.0), ip));
            float g = (1.0 - l * 0.72) * 1.12 * beat + (soft(q / 3.5 + vec2(t * 1.6, id)) - 0.5) * 0.30 - (bone ? 0.20 : 0.0);
            vec3 glowc = fire(clamp(g, 0.0, 1.0));
            // un dibujo pintado: nube en espiral
            float sw = length(q - vec2(0.0, 0.6)) - 1.4 * atan(q.y - 0.6, q.x);
            bool ink = R > 9.0 && abs(mod(sw, 8.8) - 4.4) < 0.75 && length(q) < R * 0.55;
            if (ink) { dark = gold(tint(k * 0.7, ip)); glowc = mix(glowc, h3(190., 40., 30.), 0.75); }
            // al irse encendiendo, la luz sube desde abajo
            float fill = 1.0 - 2.0 * p2.y;
            float have = max(lit, step(-fill, -(-e.y)) * 0.0);
            vec3 c = mix(dark, glowc, have);
            if (lit < 0.5 && p2.y < 0.999 && w.y > 1.0 - 2.0 * (1.0 - p2.y)) c = mix(dark, fire(0.30 + 0.35 * (1.0 - l)), 0.8);
            // tapas doradas
            if (abs(e.x) > 0.74) c = gold(tint(k + 0.5 + lit * 1.2, ip));
            if ((1.0 - l) * R < 1.15) c = lit > 0.5 ? h3(120., 22., 34.) : paper(0.0);
            o = vec4(c, 1.0);
        }
        // el fleco cuelga siempre hacia abajo
        vec2 f = p - vec2(0.0, R * 0.86);
        float ln = R * 0.85;
        float sway = 2.2 * sin(t * 4.0 + id) * f.y / ln;
        if (f.y > 0.0 && f.y < ln && abs(f.x - sway) < 2.6 && p2.z < 0.5) {
            vec3 c = f.y < 3.0 ? gold(5.0) : mod(floor(f.x - sway + 9.0), 2.0) < 1.0 ? paper(4.0) : paper(3.0);
            o = vec4(c, 1.0);
        }
    } else if (mode < 1.5) {
        // ───── la cabeza ─────
        vec2 h = q;
        // melena
        for (int i = 0; i < 9; i++) {
            float fi = float(i);
            float a = 2.05 + 0.27 * fi;
            vec2 dir = vec2(cos(a), sin(a));
            vec2 a0 = vec2(-7.0, -1.0) + dir * 11.0;
            float odd = mod(fi, 2.0);
            flame(h, a0, normalize(dir + vec2(-0.55, 0.0)), 24.0 + 5.0 * odd + 5.0 * rage, 6.6, fi * 1.3,
                odd > 0.5 ? paper(3.0) : gold(3.0), odd > 0.5 ? h3(255., 120., 60.) : gold(6.0), ip, o);
        }
        // cuernos de ciervo
        for (int i = 0; i < 2; i++) {
            float fi = 1.0 - float(i);
            vec2 a = vec2(-1.0 - 6.0 * fi, -13.0 + 1.5 * fi);
            vec2 b = a + vec2(-9.0, -11.0);
            vec2 c = b + vec2(-10.0, -5.0);
            limb(h, a, b, 3.1, 2.4, d, n, st);
            limb(h, b, c, 2.4, 0.8, d2, n2, s2);
            join(d, n, ao, d2, n2, 1.0);
            limb(h, b, b + vec2(4.0, -8.0), 2.0, 0.6, d2, n2, s2);
            join(d, n, ao, d2, n2, 1.0);
            if (d < 0.0) o = vec4(d > -0.9 ? gold(0.0) : gold(tint(tone(turned(n), 0.0, ip) + 0.9 - 1.4 * fi, ip)), 1.0);
        }
        // boca por dentro, con el fuego
        float ja = 0.60 * mouth + 0.06;
        vec2 j = h - vec2(1.0, 6.0);
        j = vec2(j.x * cos(ja) + j.y * sin(ja), -j.x * sin(ja) + j.y * cos(ja));
        {
            vec2 m = h - vec2(15.0, 6.0 + 6.0 * mouth);
            float l = length(m / vec2(17.0, 3.0 + 10.0 * mouth));
            if (l < 1.0) o = vec4(mix(h3(74., 10., 34.), fire(1.0 - 0.7 * l + 0.2 * soft(m / 4.0 - vec2(t * 6.0, 0.0))), mouth * max(rage, 0.35)), 1.0);
        }
        // quijada con barba
        for (int i = 0; i < 4; i++) flame(j, vec2(4.0 + 6.0 * float(i), 8.0), normalize(vec2(-0.7, 1.0)), 15.0 - float(i), 4.2, float(i), gold(2.0), gold(6.0), ip, o);
        limb(j, vec2(-3.0, 4.0), vec2(26.0, 3.5), 7.6, 4.6, d, n, st);
        if (d < 0.0) {
            float k = tone(turned(n), 0.0, ip);
            vec3 c = j.y < 1.2 ? jade(tint(k, ip)) : paper(tint(k * 0.86 + 0.4 + lit, ip));
            o = vec4(d > -1.0 ? paper(0.0) : c, 1.0);
        }
        for (int i = 0; i < 6; i++) {
            vec2 a = vec2(5.0 + 4.2 * float(i), 0.6);
            float u = (a.y - j.y) / (i == 5 ? 6.5 : 4.0);
            if (u > 0.0 && u < 1.0 && abs(j.x - a.x) < 1.9 * (1.0 - u)) o = vec4(ivory(j.x < a.x ? 6.0 : 4.0), 1.0);
        }
        // cráneo y hocico de máscara
        ao = 0.0;
        limb(h, vec2(-8.0, -2.0), vec2(6.0, -3.0), 15.0, 13.0, d, n, st);
        limb(h, vec2(8.0, -1.0), vec2(26.0, -1.5), 9.0, 8.4, d2, n2, s2);
        join(d, n, ao, d2, n2, 5.0);
        limb(h, vec2(27.0, -6.0), vec2(31.0, -4.5), 6.0, 5.4, d2, n2, s2);
        join(d, n, ao, d2, n2, 2.0);
        if (d < 0.0 && h.y < 6.6) {
            float k = tone(turned(n), ao, ip) + lit * 0.5;
            vec3 c = paper(tint(k * 0.94, ip));
            // placas pintadas
            if (h.x > 9.0 && h.x < 25.0 && abs(h.y + 1.0) < 1.3) c = gold(tint(k + 0.6, ip));
            if (h.y > 3.8) c = gold(tint(k + 1.0, ip));
            float ck = length(h - vec2(-10.0, 2.0));
            if (abs(ck - 6.4) < 0.9 || ck < 2.2) c = jade(tint(k + 0.8, ip));
            // nariz
            if (length(h - vec2(32.0, -5.5)) < 1.8) c = paper(0.0);
            // el ojo, enorme
            vec2 e = h - vec2(6.5, -7.0);
            float el = length(e);
            if (el < 7.2) c = gold(tint(k + 1.2, ip));
            if (el < 5.9) c = ivory(tint(4.4 - 0.4 * e.y * up, ip));
            if (el < 3.7) c = mix(h3(20., 150., 150.), h3(255., 70., 40.), rage);
            if (length(e - vec2(0.9, 0.3)) < 1.8) c = h3(16., 8., 20.);
            if (length(e - vec2(-0.6, -1.4 * up)) < 1.1) c = vec3(1.0);
            // la ceja, de papel verde
            float br = e.y + 5.4 + 0.42 * (e.x - 1.0) * (0.4 + rage);
            if (abs(br) < 1.9 && abs(e.x) < 8.0) c = jade(br < 0.0 ? 5.0 : 3.0);
            if (d > -1.05) c = paper(0.0);
            o = vec4(c, 1.0);
        }
        for (int i = 0; i < 5; i++) {
            vec2 a = vec2(9.0 + 4.6 * float(i), 5.6);
            float u = (h.y - a.y) / (i == 4 ? 8.0 : 4.4);
            if (u > 0.0 && u < 1.0 && abs(h.x - a.x) < 2.0 * (1.0 - u)) o = vec4(ivory(h.x < a.x ? 6.0 : 4.0), 1.0);
        }
        // bigotes larguísimos
        for (int i = 0; i < 2; i++) {
            float fi = float(i);
            vec2 a = vec2(28.0, 0.5 + 2.0 * fi);
            float s = (a.x - h.x) / (46.0 - 8.0 * fi);
            if (s > 0.0 && s < 1.0) {
                float y = a.y - 9.0 * s + (6.0 + 9.0 * s) * sin(s * 5.0 - t * 5.0 + fi * 1.4) * s;
                if (abs(h.y - y) < 1.5 * (1.0 - s) + 0.45) o = vec4(mix(gold(6.0), h3(255., 110., 60.), s), 1.0);
            }
        }
    } else {
        // ───── la cola: abanico de llamas de papel ─────
        for (int i = 0; i < 7; i++) {
            float fi = float(i);
            float a = 3.1416 + (fi - 3.0) * 0.27;
            float odd = mod(fi, 2.0);
            flame(q, vec2(2.0, 0.0), vec2(cos(a), sin(a)), R * (3.4 - 0.36 * abs(fi - 3.0)), R * 0.52, fi, odd > 0.5 ? paper(3.0) : gold(3.0), odd > 0.5 ? h3(255., 130., 70.) : gold(6.0), ip, o);
        }
        float l = length(q);
        if (l < R * 0.8) o = vec4(l > R * 0.8 - 1.1 ? paper(0.0) : mix(gold(tint(3.6 - 2.0 * q.y / R, ip)), fire(0.9 - l / R), lit), 1.0);
    }
    if (o.a < 0.5) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
