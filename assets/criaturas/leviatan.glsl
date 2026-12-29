// El Leviatán de la Corona Solar: obsidiana por fuera, sol por dentro.
//
// p0: parte (0 cuerpo, 1 cabeza, 2 brasa), cuántos nudos, ángulo de la cabeza, escala
// p1: destello 0..1, aliento 0..1 (cuánto fuego junta), -, -
// pts: nudos del cuerpo (x, y, radio, daño 0..8 + golpe * 0.5)
vec3 obs(float i) { return pick(i, h3(9.,5.,16.), h3(22.,12.,30.), h3(38.,20.,42.), h3(60.,31.,54.), h3(94.,50.,62.), h3(146.,84.,78.), h3(222.,156.,116.)); }
vec3 sol(float k) { return k > 0.90 ? h3(255., 255., 236.) : k > 0.70 ? h3(255., 236., 140.) : k > 0.48 ? h3(255., 176., 52.) : k > 0.28 ? h3(250., 96., 34.) : k > 0.12 ? h3(188., 34., 38.) : h3(92., 14., 40.); }

// lengua de fuego: nace en `a`, va hacia `dir`
void lengua(vec2 p, vec2 a, vec2 dir, float len, float w, float ph, vec2 ip, inout vec4 o) {
    vec2 v = p - a;
    float s = dot(v, dir) / len;
    if (s < 0.0 || s > 1.0) return;
    float y = dir.x * v.y - dir.y * v.x + w * 0.8 * s * sin(s * 5.0 - time * 11.0 + ph);
    float h = w * (1.0 - s) * (0.7 + 0.6 * sin(min(s * 3.0 + 0.5, 3.14)));
    float k = 1.0 - abs(y) / max(h, 0.4);
    if (k <= 0.0) return;
    o = vec4(sol(clamp(k * 0.75 + (1.0 - s) * 0.42 - 0.12 + (bayer4(ip) - 0.5) * 0.2, 0.0, 1.0)), 1.0);
}

void main() {
    vec2 ip = floor(uv * size);
    float K = p0.w;
    vec2 q = (ip + 0.5 - org) / K;
    float px = 1.0 / K;
    float t = time;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;

    if (p0.x < 0.5) {
        // ───── el cuerpo ─────
        int m = int(p0.y);
        d = 1e3; n = vec3(0.0, 0.0, 1.0); st = vec2(0.0);
        float who = 0.0; vec4 mark = vec4(0.0);
        vec2 tail = vec2(0.0); vec2 back = vec2(1.0, 0.0); float tr = 3.0;
        float thorn = 0.0;
        for (int i = 0; i < 27; i++) {
            if (i + 1 >= m) break;
            vec4 a = pts[i]; vec4 b = pts[i + 1];
            limb(q, a.xy, b.xy, a.z, b.z, d2, n2, s2);
            if (d2 < d) { st = s2; who = float(i); mark = s2.x < 0.5 ? a : b; }
            if (d > 900.0) { d = d2; n = n2; } else join(d, n, ao, d2, n2, 1.4);
            // púas de los dos lados, peinadas hacia atrás
            vec2 f = normalize(a.xy - b.xy);
            vec2 v = q - b.xy;
            float ax = dot(v, f); float ay = abs(f.x * v.y - f.y * v.x);
            float len = (i - (i / 2) * 2 == 0) ? 6.6 : 4.0;
            float s = (ay - b.z * 0.7) / len;
            if (s > 0.0 && s < 1.0) {
                float y = ax + 1.0 + 5.2 * s;
                if (abs(y) < 3.1 * (1.0 - s) + 0.35) thorn = max(thorn, 0.25 + s);
            }
            tail = b.xy; back = -f; tr = b.z;
        }
        // la cola: un penacho de llamas
        for (int i = 0; i < 5; i++) {
            float fi = float(i) - 2.0;
            lengua(q, tail, rot(back, fi * 0.34), tr * (5.6 - 0.8 * abs(fi)), tr * 0.62, fi * 2.0, ip, o);
        }
        if (thorn > 0.0) o = vec4(thorn > 1.02 ? sol(0.72) : thorn > 0.86 ? sol(0.40) : obs(tint(thorn * 3.6 + 1.2, ip)), 1.0);
        if (d < 0.0) {
            float s = who + st.x + 0.5;
            float f = fract(s);
            float k = tone(n, 0.0, ip);
            // placas de piedra negra montadas una sobre otra
            float r = max(mark.z, 1.0);
            float arc = f + 0.10 * st.y * st.y;
            vec3 c = obs(tint(k * 0.92 + (arc > 0.80 ? 0.9 : 0.0), ip));
            float dmg = floor(mark.w) / 8.0;
            float hit = fract(mark.w) * 2.0;
            // el fuego de adentro sale entre placa y placa, y corre de la cabeza a la cola
            float run = 0.5 + 0.5 * sin(s * 0.9 - t * 6.0);
            float gap = 0.16 + 0.30 * dmg;
            if (arc < gap) c = sol(0.42 + 0.34 * run + 0.25 * dmg);
            else if (arc < gap + 0.10) c = sol(0.16);
            // la cresta
            if (abs(st.y) < 0.20 && arc > 0.24 && arc < 0.78) c = arc < 0.5 ? sol(0.55 + 0.3 * run) : obs(5.0);
            if (abs(abs(st.y) - 0.62) < 0.13 && arc > 0.42 && arc < 0.66) c = sol(0.36 + 0.3 * run);
            if (d > -1.0 * px) c = obs(0.0);
            o = vec4(mix(c, vec3(1.0), 0.65 * hit), 1.0);
        }
    } else if (p0.x < 1.5) {
        // ───── la cabeza, vista desde arriba: mira hacia +x ─────
        vec2 h = rot(q, -p0.z);
        vec2 g = vec2(h.x, abs(h.y));
        float breath = p1.y;
        // la luz viene de la escena, no de la cabeza
        // melena de fuego
        for (int i = 0; i < 7; i++) {
            float fi = float(i) - 3.0;
            float a = 3.1416 + fi * 0.34;
            vec2 dir = vec2(cos(a), sin(a));
            lengua(h, vec2(-3.0, 0.0) + dir * 5.0, dir, 13.0 + 3.0 * cos(fi) + 3.0 * breath, 3.4, fi * 1.7, ip, o);
        }
        // cuernos grandes hacia atrás
        limb(g, vec2(-1.0, 6.0), vec2(-9.0, 12.6), 3.1, 2.3, d, n, st);
        limb(g, vec2(-9.0, 12.6), vec2(-19.0, 13.0), 2.3, 0.6, d2, n2, s2);
        ao = 0.0;
        join(d, n, ao, d2, n2, 1.2);
        if (d < 0.0) {
            vec3 w = vec3(rot(vec2(n.x, n.y * sign(h.y)), p0.z), n.z);
            float k = tone(w, 0.0, ip);
            vec3 c = obs(tint(k + 1.0, ip));
            if (mod(floor(g.x * 0.8 + 40.0), 3.0) < 1.0) c = obs(tint(k - 0.4, ip));
            if (g.x < -15.5) c = sol(0.7);
            if (d > -1.0 * px) c = obs(0.0);
            o = vec4(c, 1.0);
        }
        // el fuego que junta en la boca
        if (breath > 0.02) {
            float l = length((h - vec2(13.0, 0.0)) / vec2(1.0, 0.9));
            float R = 2.0 + 6.5 * breath + 0.8 * sin(t * 26.0);
            if (l < R) o = vec4(sol(1.1 - 0.8 * l / R + (soft(h * 0.6 - vec2(t * 7.0, 0.0)) - 0.5) * 0.5), 1.0);
        }
        // mandíbulas: dos garras que se abren
        float ja = 0.12 + 0.42 * breath;
        vec2 j = rot(g - vec2(3.0, 4.4), -ja);
        limb(j, vec2(0.0, 0.0), vec2(9.5, 1.6), 3.2, 2.3, d, n, st);
        limb(j, vec2(9.5, 1.6), vec2(14.0, -2.2), 2.3, 0.5, d2, n2, s2);
        ao = 0.0;
        join(d, n, ao, d2, n2, 1.0);
        if (d < 0.0) {
            vec3 w = vec3(rot(vec2(n.x, n.y * sign(h.y)), p0.z), n.z);
            float k = tone(w, ao, ip);
            vec3 c = obs(tint(k + 0.5, ip));
            if (j.x > 11.0) c = h3(255., 236., 200.);
            if (abs(j.x - 5.0) < 0.6) c = sol(0.45);
            if (d > -1.0 * px) c = obs(0.0);
            o = vec4(c, 1.0);
        }
        // cráneo
        limb(h, vec2(-3.5, 0.0), vec2(6.5, 0.0), 7.9, 4.9, d, n, st);
        if (d < 0.0) {
            vec3 w = vec3(rot(n.xy, p0.z), n.z);
            float k = tone(w, 0.0, ip);
            vec3 c = obs(tint(k * 0.95 + 0.3, ip));
            // placas y grietas encendidas
            float pl = abs(g.y - 2.2 - 0.18 * (h.x + 6.0));
            if (pl < 0.55 && h.x < 4.0) c = sol(0.40 + 0.25 * sin(t * 6.0 + h.x));
            if (g.y < 1.1 && h.x < 7.0) c = mod(floor(h.x * 0.55 + 20.0), 2.0) < 1.0 ? obs(5.0) : obs(tint(k + 1.2, ip));
            // ojos en diagonal
            vec2 e = rot(g - vec2(3.6, 4.0), -0.42);
            if (length(e / vec2(3.2, 1.75)) < 1.0) c = obs(0.0);
            if (length(e / vec2(2.5, 1.15)) < 1.0) c = e.x > 0.2 && abs(e.y) < 0.5 ? h3(120., 12., 24.) : h3(255., 250., 196.);
            // nariz
            if (length(g - vec2(9.6, 1.5)) < 0.8) c = sol(0.6);
            if (d > -1.0 * px) c = obs(0.0);
            o = vec4(c, 1.0);
        }
    } else {
        // ───── una brasa: lo que queda cuando ya no hay cuerpo ─────
        vec2 h = rot(q, -p0.z);
        for (int i = 0; i < 6; i++) {
            float fi = float(i) - 2.5;
            float a = 3.1416 + fi * 0.40;
            vec2 dir = vec2(cos(a), sin(a));
            lengua(h, dir * 2.2, dir, 10.0 + 2.0 * cos(fi) + 2.0 * sin(t * 13.0 + fi), 2.9, fi * 2.1, ip, o);
        }
        float l = length(h);
        float R = 4.7 + 0.35 * sin(t * 17.0);
        if (l < R) {
            float k = 1.12 - 0.72 * l / R + (soft(h * 0.8 - vec2(t * 5.0, 0.0)) - 0.5) * 0.6;
            vec3 c = sol(k);
            vec2 g = vec2(h.x, abs(h.y));
            // costra partida con dos ojos
            if (soft(h * 0.9 + 17.0) > 0.60 && l > 2.0) c = obs(2.0);
            if (length(g - vec2(1.8, 1.9)) < 1.25) c = obs(0.0);
            if (length(g - vec2(2.1, 1.9)) < 0.6) c = vec3(1.0);
            if (l > R - 0.9) c = sol(0.14);
            o = vec4(c, 1.0);
        }
    }
    if (o.a < 0.5) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
