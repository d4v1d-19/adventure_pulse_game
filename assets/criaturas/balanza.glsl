// La balanza del Corazón: cuelga del cielo, y quien pesa es su ojo.
//
// p0: inclinación, latido 0..1, enojo del ojo 0..1, cuánto parpadea 0..1
// p1: hacia dónde mira (x, y), brillo del plato izquierdo 0..1, vaivén de los platos
// p2: largo de la cadena de arriba, apagado 0..1
const float L = 104.0;
const float HANG = 60.0;
vec3 meat(float i) { return pick(i, h3(18.,5.,20.), h3(48.,9.,32.), h3(90.,15.,40.), h3(142.,26.,46.), h3(196.,52.,58.), h3(236.,104.,88.), h3(255.,176.,146.)); }
vec3 brass(float i) { return pick(i, h3(26.,14.,26.), h3(70.,34.,32.), h3(122.,68.,34.), h3(176.,112.,44.), h3(222.,164.,70.), h3(248.,214.,128.), h3(255.,246.,208.)); }
vec3 puls(float k) { return k > 0.86 ? h3(240., 255., 255.) : k > 0.64 ? h3(130., 244., 255.) : k > 0.42 ? h3(46., 196., 240.) : k > 0.22 ? h3(24., 112., 196.) : h3(18., 44., 110.); }
vec3 rageC(float k) { return k > 0.86 ? h3(255., 250., 226.) : k > 0.64 ? h3(255., 196., 150.) : k > 0.42 ? h3(255., 92., 98.) : k > 0.22 ? h3(206., 28., 74.) : h3(104., 10., 56.); }

// eslabones: uno de frente, uno de canto
void chain(vec2 p, vec2 a, vec2 b, float s, inout vec4 o) {
    vec2 d = b - a;
    float n = length(d);
    d /= max(n, 0.01);
    float u = dot(p - a, d);
    float v = abs(d.x * (p.y - a.y) - d.y * (p.x - a.x));
    if (u < 0.0 || u > n || v > 3.4 * s) return;
    float c = u / (5.2 * s);
    float f = fract(c) - 0.5;
    if (mod(floor(c), 2.0) < 0.5) {
        float e = length(vec2(f * 2.3, v / (2.9 * s)));
        if (e < 1.12 && e > 0.50) o = vec4(e > 0.94 ? brass(0.0) : brass(f < 0.0 ? 5.0 : 3.0), 1.0);
    } else if (v < 1.35 * s) o = vec4(v > 0.9 * s ? brass(0.0) : brass(4.0), 1.0);
}
void thread(vec2 p, vec2 a, vec2 b, inout vec4 o) {
    vec2 d = b - a;
    float n = length(d);
    d /= max(n, 0.01);
    float u = dot(p - a, d);
    float v = abs(d.x * (p.y - a.y) - d.y * (p.x - a.x));
    if (u > 0.0 && u < n && v < 1.0) o = vec4(fract(u / 3.0) < 0.5 ? brass(5.0) : brass(2.0), 1.0);
}
void pan(vec2 q, float glow, vec2 ip, inout vec4 o) {
    // el plato: una media luna honda con la orilla clara
    float e = length(vec2(q.x / 29.0, q.y / 13.0));
    if (q.y > -1.5 && q.y < 1.2 && abs(q.x) < 30.0) { o = vec4(q.y < 0.0 ? brass(6.0) : brass(3.0), 1.0); return; }
    if (q.y > 0.0 && e < 1.0) {
        float k = 4.4 - q.x / 12.0 - q.y / 4.2 + (bayer4(ip) - 0.5) * 0.8;
        if (abs(q.y - 5.0) < 0.8) k -= 1.6;
        if (e > 0.93) k = 0.0;
        o = vec4(brass(clamp(floor(k + 0.5), 0.0, 6.0)), 1.0);
        return;
    }
    float h = length(vec2(q.x / 30.0, (q.y + 8.0) / 20.0));
    if (q.y < 0.0 && h < 1.0 && glow > 0.0) o = mix(o, vec4(1.0, 0.92, 0.66, 1.0), (1.0 - h) * 0.42 * glow);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float a = p0.x;
    vec4 o = vec4(0.0);
    vec2 l = rot(vec2(-L, 0.0), a) + vec2(0.0, 2.0);
    vec2 r = rot(vec2(L, 0.0), a) + vec2(0.0, 2.0);
    // ── la cadena de la que cuelga ──
    chain(p, vec2(0.0, -p2.x), vec2(0.0, -20.0), 1.35, o);
    // ── los platos ──
    vec2 pl = l + vec2(p1.w, HANG);
    vec2 pr = r + vec2(-p1.w * 0.8, HANG);
    for (int i = 0; i < 3; i++) {
        float s = (float(i) - 1.0) * 27.0;
        thread(p, l, pl + vec2(s, 0.0), o);
        thread(p, r, pr + vec2(s, 0.0), o);
    }
    // su corazón, en el derecho: no pesa nada, y late
    vec2 h = (p - pr - vec2(0.0, -10.0)) / (11.5 * (1.0 + 0.10 * p0.y));
    float lobes = min(length(h - vec2(-0.42, -0.30)) - 0.56, length(h - vec2(0.42, -0.30)) - 0.56);
    float tip = max(abs(h.x) * 0.86 + h.y * 0.62 - 0.66, -h.y - 0.30);
    float hd = min(lobes, tip);
    if (hd < 0.0) {
        float k = 3.6 - 1.5 * (h.x + h.y) + (bayer4(ip) - 0.5) * 0.9;
        vec3 c = meat(clamp(floor(k + 0.5), 1.0, 6.0));
        if (length(h - vec2(-0.46, -0.48)) < 0.16) c = meat(6.0);
        float vein = abs(h.x * 0.8 + 0.22 * sin(h.y * 6.0 + 1.0));
        if (vein < 0.07 && h.y > -0.2) c = mix(puls(0.7), rageC(0.7), p0.z);
        if (hd > -0.12) c = meat(0.0);
        o = vec4(c, 1.0);
    }
    pan(p - pl, p1.z, ip, o);
    pan(p - pr, 0.0, ip, o);
    // ── los brazos ──
    vec2 q = rot(p, -a);
    float x = abs(q.x);
    if (x < L + 2.0 && x > 12.0) {
        float u = x / L;
        float y0 = -7.5 * sin(u * 3.1416) + 1.5 * sin(u * 9.4248);
        float w = 4.6 - 2.5 * u;
        float v = (q.y - y0) / w;
        if (abs(v) < 1.0) {
            float k = 4.2 - v * 2.4 + 0.5 * sin(x * 0.5) + (bayer4(ip) - 0.5) * 0.7;
            vec3 c = brass(clamp(floor(k + 0.5), 1.0, 6.0));
            if (abs(v) > 0.76) c = brass(0.0);
            else if (abs(fract(x / 26.0) - 0.5) < 0.04) c = brass(1.0);
            o = vec4(c, 1.0);
        }
    }
    // los ganchos de las puntas
    for (int i = 0; i < 2; i++) {
        vec2 c = i == 0 ? l : r;
        float d = length(p - c);
        if (d < 6.4 && d > 2.6) o = vec4(d > 5.5 || d < 3.3 ? brass(0.0) : brass(4.6 - (p.y - c.y) * 0.4), 1.0);
    }
    // ── el fiel: su ojo ──
    float d = length(p);
    if (d < 22.5) {
        float k = 4.0 - dot(p, vec2(0.45, 0.85)) * 0.16;
        vec3 c = brass(clamp(floor(k + (bayer4(ip) - 0.5) * 0.7 + 0.5), 1.0, 6.0));
        float an = atan(p.y, p.x);
        if (d > 21.0) c = brass(0.0);
        else if (d > 17.2 && fract(an / 6.2832 * 12.0 + 0.5) < 0.16) c = brass(0.0);
        if (d < 17.0) {
            c = brass(0.0);
            if (d < 15.6) {
                // carne alrededor, y el iris
                c = meat(clamp(floor(3.4 - p.y * 0.13 + 0.6 * sin(an * 11.0) + 0.5), 1.0, 5.0));
                vec2 e = p - p1.xy * 3.6;
                float i2 = length(e);
                if (i2 < 10.6) {
                    float g = 1.05 - 0.072 * i2 + 0.10 * sin(atan(e.y, e.x) * 14.0) + 0.10 * p0.y;
                    c = mix(puls(g), rageC(g), p0.z);
                    if (i2 > 9.6) c = vec3(0.04, 0.02, 0.08);
                    // la pupila se cierra cuando se enoja
                    float w = mix(4.6, 1.9, p0.z);
                    if (length(vec2(e.x / w, e.y / 6.4)) < 1.0) c = vec3(0.03, 0.01, 0.06);
                    if (length(e - vec2(-3.2, -3.6)) < 1.8) c = vec3(1.0);
                }
                // párpados
                float lid = 15.6 * (1.0 - p0.w);
                if (abs(p.y) > lid) c = meat(abs(p.y) < lid + 1.4 ? 5.0 : 2.0);
            }
        }
        o = vec4(c, 1.0);
    }
    // el remate de arriba
    vec2 c = p - vec2(0.0, -24.0);
    if (abs(c.x) + abs(c.y) * 1.25 < 7.0) o = vec4(abs(c.x) + abs(c.y) * 1.25 > 5.6 ? brass(0.0) : brass(4.0 - c.x * 0.4), 1.0);
    if (o.a < 0.02) discard;
    gl_FragColor = vec4(o.rgb * (1.0 - 0.7 * p2.y), o.a);
}
