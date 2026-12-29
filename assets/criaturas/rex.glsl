// El tiranosaurio rey, con casco y turbinas.
//
// p0: cabeza (xy, desde el cuerpo), boca 0..1 y brillo de ojos y garganta 0..1
// p1: destello de golpe 0..1 y balanceo de las patas
// un bracito con su pistola
void arm(vec2 p, float t, float far, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    float sw = 2.0 * sin(t * 3.1 + far * 2.0);
    vec2 el = vec2(-47.0, 25.0 + sw);
    vec2 ha = vec2(-60.0, 17.0 + sw * 1.4);
    // la pistola
    vec2 g = rot(p - ha, 0.05 * sw);
    bool barrel = g.x > -17.0 && g.x < 3.0 && g.y > -5.0 && g.y < 0.0;
    bool grip = g.x > -3.0 && g.x < 3.0 && g.y > -1.0 && g.y < 6.0;
    if (barrel || grip) {
        float k = g.y < -3.2 ? 5.0 : g.y < -1.6 ? 3.0 : 2.0;
        if (mod(g.x, 4.0) < 1.0 && g.x < -5.0) k -= 1.0;
        if (g.x < -15.8) k = 1.0;
        vec3 c = steel(clamp(k - far * 1.2, 0.0, 6.0));
        if (grip && !barrel) c = rust(3.0 - far);
        if (g.x > -17.0 && g.x < -15.0 && abs(g.y + 2.5) < 1.0) c = h3(255., 120., 60.);
        o = vec4(c, 1.0);
    }
    limb(p, vec2(-34.0, 12.0), el, 8.0, 5.4, d, n, st);
    limb(p, el, ha, 5.4, 3.6, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    if (d < 0.0) {
        float k = tone(n, ao, ip) - far * 1.5;
        k += skin(p + 90.0, k);
        float bd = sin(p.x * 0.42 - p.y * 0.20);
        vec3 c = rim(bd > 0.45 ? rust(tint(k * 0.88, ip)) : hide(tint(k, ip)), n, d);
        if (d > -1.05) c = hide(0.0);
        o = vec4(c, 1.0);
    }
    for (int i = 0; i < 2; i++) {
        vec2 a = ha + vec2(-2.0, -1.5 + 3.4 * float(i));
        limb(p, a, a + vec2(-6.0, 2.0), 2.0, 0.5, d, n, st);
        if (d < 0.0) o = vec4(d > -0.8 ? h3(24., 18., 20.) : belly(5.0 - far), 1.0);
    }
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    vec2 head = p0.xy;
    float jaw = p0.z;
    float glow = p0.w;
    float t = time;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float ao; float d2; vec3 n2; vec2 s2;
    float br = sin(t * 2.2);

    jet(rot(p - vec2(64.0, -38.0), -0.05), 17.0, 8.5, t + 0.3, 1.0, ip, o);
    arm(p - vec2(15.0, -4.0), t + 1.0, 1.0, ip, o);
    // ───── patas, cola, cuerpo y cuello ─────
    for (int k = 0; k < 2; k++) {
        float near = float(k);
        if (k == 1) {
            // ───── cola, cuerpo y cuello (entre una pata y la otra) ─────
            ao = 0.0;
            vec2 a = vec2(58.0, 6.0);
            vec2 q = vec2(0.0);
            d = 1e4; n = vec3(0.0, 0.0, 1.0);
            float ang = 0.10;
            float rr = 34.0;
            vec2 from = vec2(48.0, 4.0);
            float run = 0.0;
            float dt = 1e4; vec3 nt = n; vec2 qt = vec2(0.0);
            for (int i = 0; i < 6; i++) {
                ang += 0.16 * sin(t * 1.7 - float(i) * 0.75) - 0.07;
                vec2 to = from + vec2(cos(ang), sin(ang)) * 27.0;
                float r2 = rr * 0.735;
                limb(p, from, to, rr, r2, d2, n2, s2);
                if (d2 < dt) { dt = d2; nt = n2; qt = vec2(run + s2.x * 27.0, s2.y); }
                from = to; rr = r2; run += 27.0;
            }
            d = dt; n = nt; q = vec2(qt.x + 60.0, qt.y * 22.0);
            float back = -qt.y;
            limb(p, vec2(-14.0, 2.0 - br), vec2(50.0, 4.0), 41.0 + br, 36.0, d2, n2, s2);
            if (d2 < d) { q = p; back = -s2.y; }
           
            join(d, n, ao, d2, n2, 20.0);
            float bd = d;
            // cuello
            vec2 s0 = vec2(-26.0, -16.0);
            vec2 s3 = head + vec2(4.0, -9.0);
            vec2 mid = (s0 + s3) * 0.5 + vec2(6.0, -13.0);
            float dn = 1e4; vec3 nn = n; vec2 qn = vec2(0.0);
            vec2 pa = s0;
            for (int i = 1; i <= 5; i++) {
                float u = float(i) / 5.0;
                vec2 pb = mix(mix(s0, mid, u), mix(mid, s3, u), u);
                float u0 = u - 0.2;
                limb(p, pa, pb, mix(33.0, 18.5, u0), mix(33.0, 18.5, u), d2, n2, s2);
                if (d2 < dn) { dn = d2; nn = n2; qn = vec2(u0 + s2.x * 0.2, s2.y); }
                pa = pb;
            }
            float len = distance(s0, mid) + distance(mid, s3);
            bool neck = dn < d - 3.0;
            if (dn < d) { q = vec2(-qn.x * len, -qn.y * 24.0); back = qn.y; }
            join(d, n, ao, dn, nn, 16.0);
            // plumas de la nuca, de atrás hacia adelante
            for (int i = 0; i < 8; i++) {
                float u = 0.10 + 0.118 * float(i);
                vec2 c0 = mix(mix(s0, mid, u), mix(mid, s3, u), u);
                vec2 tg = normalize(mix(mid - s0, s3 - mid, u));
                vec2 up = vec2(-tg.y, tg.x);
                if (up.y > 0.0) up = -up;
                float r = mix(33.0, 18.5, u);
                vec2 c1 = c0 + up * (r - 3.0) - tg * 2.0;
                float lg = 13.0 + 6.0 * sin(u * 3.1) + 2.0 * sin(t * 2.6 + u * 9.0);
                vec2 c2 = c1 + up * lg * 0.80 - tg * lg * 0.95;
                limb(p, c1, c2, 5.0, 0.8, d2, n2, s2);
                if (d2 < 0.0) {
                    float k = tone(n2, 0.0, ip) * 0.8 + 0.4;
                    vec3 c = s2.x > 0.70 ? h3(232., 158., 60.) : s2.x > 0.46 ? rust(tint(k + 1.2, ip)) : rust(tint(k - 0.6, ip));
                    if (abs(s2.y) < 0.16) c *= 0.72;
                    o = vec4(d2 > -0.95 ? rust(0.0) : c, 1.0);
                }
            }
            // y púas cortas en el lomo y la cola
            if (d > 0.0 && back > 0.25 && dn > bd && p.x > -8.0) {
                float w = 10.0;
                float x = (q.x * 0.7 + 20.0) / -w + d * 0.055;
                float f = fract(x);
                float hgt = mix(8.0, 3.0, clamp((q.x + 20.0) / 190.0, 0.0, 1.0)) * (0.65 + 0.5 * hash(vec2(floor(x), 3.0))) * smoothstep(0.25, 0.55, back);
                float e = hgt * (1.0 - abs(f * 2.0 - 1.0));
                if (d < e) {
                    float u = d / hgt;
                    float k2 = u > 0.6 ? 5.0 : u > 0.34 ? 3.6 : 2.2;
                    if (f > 0.55) k2 -= 1.0;
                    o = vec4(e - d < 1.0 ? rust(0.0) : rust(tint(k2, ip)), 1.0);
                }
            }
            if (d < 0.0) {
                float tn = tone(n, ao, ip);
                // manchas de óxido en el lomo, panza clara abajo
                // la panza sigue el contorno: garganta, pecho, vientre y cola
                vec2 du = normalize(vec2(mix(-0.95, -0.06, smoothstep(-46.0, 14.0, p.x)), 0.75));
                float under = dot(n.xy, du) * 1.06;
                float band = sin(q.x * 0.21 + 2.2 * soft(q / 13.0)) + 0.35 * sin(q.x * 0.093 + 1.0);
                bool dark = band > 0.42 && back > 0.02 + 0.25 * hash(floor(ip / 2.0));
                float along2 = dot(p, vec2(du.y, -du.x));
                bool pale = under > 0.60 + 0.07 * sin(along2 * 0.34) - 0.16 * smoothstep(70.0, 130.0, p.x);
                vec3 c;
                if (pale) {
                    float fold = fract((along2 + under * 5.0) / 6.0);
                    c = belly(tint(tn + 1.5 - (fold < 0.2 ? 1.4 : 0.0) + (fold > 0.2 && fold < 0.4 ? 0.5 : 0.0), ip));
                } else {
                    tn += skin(q, tn);
                    // arrugas del cuello
                    if (dn < bd && under > -0.15) { float w = sin(qn.x * len * 0.62 - under * 2.4); if (w > 0.80) tn -= 1.2; else if (w > 0.55) tn += 0.4; }
                    c = dark ? rust(tint(tn * 0.88, ip)) : hide(tint(tn, ip));
                }
                // el arnés: dos correas con costura y hebilla
                for (int i = 0; i < 2; i++) {
                    float cx = i == 0 ? 8.0 : 36.0;
                    float e = p.x - cx - 5.0 * back * back + (i == 0 ? 0.10 : -0.05) * p.y;
                    if (abs(e) < 4.6 && dn > bd - 1.0 && p.x > -20.0) {
                        float k = tone(n, 0.0, ip) * 0.8;
                        c = abs(e) > 3.5 ? rust(0.0) : pick(tint(k, ip), h3(20.,14.,18.), h3(38.,26.,26.), h3(62.,42.,34.), h3(90.,62.,44.), h3(122.,88.,58.), h3(156.,120.,80.), h3(196.,164.,116.));
                        if (abs(abs(e) - 2.4) < 0.5 && mod(ip.y, 4.0) < 2.0) c = h3(214., 182., 122.);
                        float by = p.y - (i == 0 ? 14.0 : -14.0);
                        if (abs(by) < 6.0) { c = steel(abs(by) > 4.8 || abs(e) > 3.8 ? 0.0 : by < -2.6 || e < -2.4 ? 6.0 : abs(by) < 2.0 && abs(e) < 1.6 ? 1.0 : 4.0); }
                    }
                }
                c = rim(c, n, d);
                if (d > -1.05) c = n.y < -0.2 ? hide(1.0) : hide(0.0);
                o = vec4(c, 1.0);
            }
        }
        // ───── una pata ─────
        vec2 off = mix(vec2(-24.0, -3.0), vec2(0.0), near);
        float sw = 0.13 * sin(t * 1.9 + near * 2.4) + p1.y;
        vec2 l = rot(p - off - vec2(56.0, 14.0), -sw);
        ao = 0.0;
        limb(l, vec2(0.0, 0.0), vec2(7.0, 26.0), 24.0, 14.0, d, n, st);
        vec2 lq = l;
        limb(l, vec2(8.0, 28.0), vec2(26.0, 46.0), 12.0, 7.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 7.0);
        limb(l, vec2(26.0, 46.0), vec2(8.0, 62.0), 7.0, 5.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 4.0);
        float claw = 0.0;
        for (int i = 0; i < 3; i++) {
            float fi = float(i);
            vec2 c0 = vec2(8.0, 62.0);
            vec2 c1 = c0 + vec2(-13.0 + 6.0 * fi, 4.0 + 3.0 * fi);
            limb(l, c0, c1, 4.6, 3.2, d2, n2, s2);
            join(d, n, ao, d2, n2, 2.0);
            limb(l, c1 + vec2(-1.0, 1.0), c1 + vec2(-7.0, 5.0), 2.4, 0.4, d2, n2, s2);
            if (d2 < 0.0 && d > -1.0) { claw = 1.0; d = min(d, d2); n = n2; }
        }
        if (d < 0.0) {
            float tn = tone(n, ao, ip) - (1.0 - near) * 1.5;
            vec3 c;
            if (claw > 0.5) c = belly(tint(tn + 1.6, ip));
            else {
                tn += skin(lq + 40.0, tn);
                float band = sin(lq.y * 0.30 + lq.x * 0.10 + 1.6 * soft(lq / 9.0));
                c = band > 0.55 && lq.x > -8.0 ? rust(tint(tn * 0.88, ip)) : hide(tint(tn, ip));
                c = rim(c, n, d);
            }
            if (d > -1.05) c = hide(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── cabeza ─────
    jet(rot(p - vec2(30.0, -44.0), -0.05), 19.0, 9.5, t, 0.0, ip, o);
    arm(p, t, 0.0, ip, o);
    const float HS = 1.17;
    const float E1 = 0.90;
    vec2 h = (p - head) / HS;
    vec2 q = rot(h - vec2(2.0, 3.0), jaw * 0.62);
    float lip = 1.5 + 1.6 * sin(h.x * 0.13 + 0.6) + 2.5 * smoothstep(-16.0, 0.0, h.x);
    // adentro de la boca: carne al fondo, y si brilla, lo que trae en la garganta
    float gape = jaw * 0.62;
    if (gape > 0.02 && h.y > lip - 2.0 && q.y < 3.0 && h.x < 4.0) {
        float back = mix(-60.0, -33.0, smoothstep(0.12, 0.42, jaw)) + 7.0 * cos(atan(h.y - 3.0, -h.x + 2.0) / gape * 3.14159);
        if (h.x > back) {
            float u = (h.x - back) / 34.0;
            float ray = fract(atan(h.y - 3.0, 2.0 - h.x) * 9.0);
            float k = (3.6 - 3.2 * u - (ray < 0.25 ? 0.9 : 0.0)) * smoothstep(0.06, 0.40, jaw);
            vec3 m = pick(clamp(floor(k + (bayer4(ip) - 0.5) * 0.7 + 0.5), 0.0, 6.0), h3(20.,6.,12.), h3(48.,12.,22.), h3(92.,22.,34.), h3(142.,40.,50.), h3(186.,72.,76.), h3(214.,112.,104.), h3(240.,170.,150.));
            float gl = glow * (1.25 - u);
            if (gl > 0.0) {
                float e = gl * (0.75 + 0.25 * sin(t * 21.0)) + (bayer4(ip) - 0.5) * 0.25;
                if (e > 0.95) m = h3(255., 246., 200.); else if (e > 0.70) m = h3(255., 200., 84.); else if (e > 0.42) m = h3(250., 122., 34.); else if (e > 0.2) m = mix(m, h3(190., 52., 24.), 0.7);
            }
            if (h.x - back < 1.2) m = h3(20., 6., 12.);
            o = vec4(m, 1.0);
        }
    }
    // lengua
    if (gape > 0.17) {
        float wag = 2.0 * sin(t * 3.0);
        limb(q, vec2(-8.0, 3.0), vec2(-28.0, 1.0 - wag * 0.4), 4.5, 4.0, d, n, st);
        limb(q, vec2(-28.0, 1.0 - wag * 0.4), vec2(-45.0, -1.5 - wag), 4.0, 2.4, d2, n2, s2);
        ao = 0.0;
        join(d, n, ao, d2, n2, 3.0);
        if (d < 0.0) {
            float k = tone(n, ao, ip) + 0.6;
            o = vec4(d > -E1 ? h3(60., 14., 28.) : pick(tint(k, ip), h3(60.,14.,28.), h3(96.,26.,40.), h3(142.,44.,56.), h3(186.,72.,80.), h3(214.,104.,104.), h3(236.,146.,138.), h3(250.,196.,182.)), 1.0);
        }
    }
    // dientes de abajo
    {
        float x = (-q.x - 9.0) / 5.3;
        float i = floor(x);
        float f = fract(x) - 0.5;
        float len = 6.0 + 3.6 * hash(vec2(i, 4.0)) - 0.12 * i;
        float v = (2.2 - q.y) / len;
        if (i >= 0.0 && i < 9.0 && v > 0.0 && abs(f + 0.12 * v) < 0.50 * (1.0 - v)) {
            o = vec4(belly(f < -0.05 ? 5.0 : v > 0.55 ? 4.0 : 3.0), 1.0);
        }
    }
    // mandíbula
    ao = 0.0;
    limb(q, vec2(1.0, 5.0), vec2(-28.0, 8.5), 13.0, 9.6, d, n, st);
    vec2 jq = q;
    limb(q, vec2(-28.0, 8.5), vec2(-56.0, 6.0), 9.6, 7.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 5.0);
    limb(q, vec2(-53.0, 11.0), vec2(-58.0, 10.0), 5.0, 4.2, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    d = max(d, 1.2 - q.y);
    if (d < 0.0) {
        float k = tone(n, ao, ip) + skin(jq + 70.0, 3.0) * 0.8 - 0.4;
        vec3 c;
        float v = q.y - 1.2;
        if (v < 1.6) c = rust(tint(3.0 + 1.4 * n.x * -1.0, ip));
        else if (q.y > 11.0 + 1.6 * sin(q.x * 0.22)) c = belly(tint(k + 1.5, ip));
        else c = hide(tint(k, ip));
        c = rim(c, n, d);
        if (d > -E1) c = hide(0.0);
        o = vec4(c, 1.0);
    }
    // cráneo
    ao = 0.0;
    limb(h, vec2(5.0, -11.0), vec2(-24.0, -13.0), 19.5, 16.0, d, n, st);
    limb(h, vec2(-24.0, -13.0), vec2(-58.0, -9.0), 16.0, 12.2, d2, n2, s2);
    join(d, n, ao, d2, n2, 5.0);
    limb(h, vec2(-46.0, -21.5), vec2(-57.0, -18.5), 4.4, 3.8, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    // la ceja: un hueso que le hace sombra al ojo
    limb(h, vec2(-9.0, -26.5), vec2(-31.0, -24.5), 5.6, 3.4, d2, n2, s2);
    join(d, n, ao, d2, n2, 2.2);
    limb(h, vec2(1.0, -1.0), vec2(-14.0, -3.0), 12.0, 8.5, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.5);
    float keep = d;
    d = max(d, h.y - lip);
    if (d < 0.0) {
        float k = tone(n, ao, ip) + skin(h + 30.0, 3.0);
        // surcos: del ojo al hocico y bajo el pómulo
        float s1 = abs(h.y + 8.0 - 3.0 * sin((h.x + 26.0) * 0.11));
        if (h.x < -28.0 && h.x > -56.0 && s1 < 1.0) k -= 1.5;
        else if (h.x < -28.0 && h.x > -56.0 && h.y + 8.0 - 3.0 * sin((h.x + 26.0) * 0.11) < 0.0 && s1 < 2.4) k += 0.8;
        float band = sin(h.x * 0.24 + 2.0 * soft(h / 11.0) + 1.2);
        bool dark = band > 0.35 && h.y < -11.0 - 0.05 * h.x;
        vec3 c = dark ? rust(tint(k * 0.9, ip)) : hide(tint(k, ip));
        if (h.y > lip - 2.4) c = h.y > lip - 1.2 ? rust(1.0) : rust(tint(3.4 - 1.2 * n.x, ip));
        // cuenca del ojo: la ceja la corta en diagonal
        vec2 e = rot(h - vec2(-21.0, -16.6), -0.10);
        float brow = -2.3 - 0.36 * e.x;
        float so = length(e / vec2(9.6, 5.6));
        if (so < 1.0 && e.y > brow - 1.6) c = hide(so > 0.82 && e.y > 0.0 ? 2.0 : 1.0);
        if (so < 1.18 && so > 0.98 && e.y > 1.0) c = hide(5.0);
        if (e.x > -11.0 && e.x < 11.0 && e.y < brow - 1.5 && e.y > brow - 4.4) c = hide(e.y < brow - 3.0 ? 5.0 : 3.0);
        if (e.x > -11.0 && e.x < 11.0 && e.y < brow - 0.2 && e.y > brow - 1.5) c = hide(0.0);
        // fosa nasal
        vec2 z = h - vec2(-63.0, -13.0);
        float no = length(z / vec2(3.2, 1.9));
        if (no < 1.0) c = hide(0.0); else if (no < 1.7 && z.y < 0.0) c = hide(5.0);
        c = rim(c, n, d);
        if (d > -E1 && h.y < lip - 1.05) c = hide(0.0);
        o = vec4(c, 1.0);
        // casco de guerra
        float dh; vec3 nh; vec2 sh; float ah = 0.0;
        limb(h, vec2(12.0, -14.0), vec2(-6.0, -25.0), 16.0, 8.0, dh, nh, sh);
        limb(h, vec2(4.0, -6.0), vec2(5.0, 1.0), 6.5, 4.5, d2, n2, s2);
        join(dh, nh, ah, d2, n2, 4.0);
        if (dh < 0.0) {
            float hk = tone(nh, ah, ip) + 0.2;
            c = steel(tint(hk, ip));
            if (dh > -4.4 && dh < -3.2) c = steel(tint(hk - 1.6, ip));
            vec2 rv = mod(h + vec2(1.0, 2.0), vec2(9.0, 8.0)) - 4.0;
            if (length(rv) < 1.3 && dh < -5.0) c = steel(rv.y < 0.0 ? 6.0 : 2.0);
            if (abs(h.x * 0.55 + h.y + 14.0) < 1.8 && h.y < -8.0) c = pick(tint(hk, ip), h3(60.,24.,10.), h3(90.,40.,14.), h3(140.,72.,18.), h3(190.,110.,24.), h3(226.,150.,38.), h3(250.,196.,70.), h3(255.,232.,140.));
            if (dh > -E1 || d > -E1) c = steel(0.0);
            o = vec4(c, 1.0);
        }
        // el ojo
        float al = length(vec2(e.x / 6.2, (e.y - 0.3) / 3.4));
        if (al < 1.0 && e.y > brow) {
            vec3 a = mix(h3(255., 176., 40.), h3(255., 60., 40.), glow);
            vec3 b = mix(h3(196., 92., 20.), h3(190., 10., 24.), glow);
            c = e.y < -0.6 ? b : a;
            if (abs(e.x + 0.6) < 0.9) c = mix(h3(14., 8., 12.), h3(255., 250., 220.), step(0.5, glow));
            if (e.x > 1.2 && e.x < 2.7 && e.y < 0.2 && e.y > -1.3) c = h3(255., 250., 226.);
            o = vec4(c, 1.0);
        }
    }
    // antena
    limb(h, vec2(9.0, -28.0), vec2(16.0 + sin(t * 9.0), -46.0), 0.9, 0.6, d, n, st);
    if (d < 0.25) o = vec4(steel(4.0), 1.0);
    d = length(h - vec2(16.0 + sin(t * 9.0), -47.0));
    if (d < 2.4) o = vec4(fract(t * 1.5) < 0.5 ? h3(255., 70., 70.) : h3(120., 20., 34.), 1.0);
    // dientes de arriba, encima de la mandíbula
    {
        float x = (-h.x - 11.0) / 5.6;
        float i = floor(x);
        float f = fract(x) - 0.5;
        float len = 5.0 + 4.6 * hash(vec2(i, 9.0)) - (i > 7.0 ? 2.0 : 0.0);
        float v = (h.y - lip) / len;
        if (i >= 0.0 && i < 10.0 && v > 0.0 && v < 1.0 && abs(f - 0.14 * v) < 0.48 * (1.0 - v)) {
            o = vec4(belly(f < -0.06 ? 6.0 : v > 0.5 ? 5.0 : 4.0), 1.0);
        } else if (i >= 0.0 && i < 10.0 && v > 0.0 && v < 1.0 && abs(f - 0.14 * v) < 0.48 * (1.0 - v) + 0.2 && keep < 6.0 && jaw < 0.25) {
            o = vec4(h3(20., 10., 14.), 1.0);
        }
    }
    if (p1.x > 0.0 && o.a > 0.0) o.rgb = mix(o.rgb, vec3(1.0), p1.x);
    gl_FragColor = o;
}
