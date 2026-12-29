// Lo que crece en Gea: enredaderas con espinas, el nervio de cada capa y la semilla del mundo.
//
// p0: qué es (0 enredadera, 1 nervio, 2 semilla), cuánto ha crecido 0..1, estación o capa, brillo
// p1: destello 0..1, radio, vida que le queda 0..1, enojo 0..1
// pts 0..11: por dónde va la enredadera (x, y, radio)
vec3 mixS(float s, vec3 a, vec3 b, vec3 c) { return s < 1.0 ? mix(a, b, s) : mix(b, c, clamp(s - 1.0, 0.0, 1.0)); }
vec3 vine(float s, float i) {
    // 3: una arteria
    if (s > 2.5) return pick(i, h3(18.,5.,20.), h3(56.,9.,34.), h3(104.,16.,42.), h3(160.,30.,50.), h3(212.,60.,62.), h3(246.,118.,98.), h3(255.,196.,164.));
    vec3 a = pick(i, h3(10.,16.,24.), h3(14.,38.,38.), h3(22.,66.,44.), h3(40.,102.,48.), h3(82.,146.,58.), h3(142.,190.,82.), h3(212.,232.,138.));
    vec3 b = pick(i, h3(24.,12.,20.), h3(58.,24.,30.), h3(100.,42.,32.), h3(150.,74.,34.), h3(200.,116.,44.), h3(236.,170.,74.), h3(255.,224.,146.));
    vec3 c = pick(i, h3(14.,18.,44.), h3(32.,52.,96.), h3(58.,96.,150.), h3(98.,150.,196.), h3(150.,200.,228.), h3(206.,236.,248.), h3(255.,255.,255.));
    return mixS(s, a, b, c);
}
vec3 flesh(float i) { return pick(i, h3(24.,8.,30.), h3(60.,16.,48.), h3(108.,28.,62.), h3(162.,48.,72.), h3(212.,86.,88.), h3(246.,142.,118.), h3(255.,208.,176.)); }
vec3 gold(float i) { return pick(i, h3(40.,18.,26.), h3(92.,46.,28.), h3(150.,88.,30.), h3(208.,138.,40.), h3(246.,190.,72.), h3(255.,230.,136.), h3(255.,255.,222.)); }

void leaf(vec2 p, vec2 a, vec2 dir, float len, float w, float s, vec2 ip, inout vec4 o) {
    vec2 v = p - a;
    float x = dot(v, dir);
    float y = dir.x * v.y - dir.y * v.x;
    if (x < 0.0 || x > len) return;
    float u = x / len;
    float hw = w * sin(pow(u, 0.7) * 3.1416);
    if (abs(y) > hw) return;
    float k = y < 0.0 ? 4.6 : 3.0;
    if (abs(y) < 0.6) k += 1.0;
    else if (fract(u * 5.0 - abs(y) * 0.12) < 0.22) k -= 0.8;
    vec3 c = vine(s, tint(k, ip));
    if (hw - abs(y) < 0.9) c = vine(s, 1.0);
    o = vec4(c, 1.0);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float grow = p0.y;
    float S = p0.z;
    float glow = p0.w;
    float t = time;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    if (p0.x < 0.5) {
        // ───── enredadera ─────
        float total = 0.0;
        for (int i = 0; i < 11; i++) total += distance(pts[i].xy, pts[i + 1].xy);
        float tip = total * grow;
        d = 1e4; n = vec3(0.0, 0.0, 1.0);
        float run = 0.0; float along = 0.0; float side = 0.0; float rad = 4.0;
        for (int i = 0; i < 11; i++) {
            vec2 a = pts[i].xy; vec2 b = pts[i + 1].xy;
            float len = max(distance(a, b), 0.01);
            if (run < tip) {
                float part = clamp((tip - run) / len, 0.02, 1.0);
                vec2 e = mix(a, b, part);
                // se adelgaza hacia donde va creciendo
                float ra = pts[i].z * clamp((tip - run) / 26.0, 0.25, 1.0);
                float rb = pts[i + 1].z * clamp((tip - run - len * part) / 26.0, 0.12, 1.0);
                limb(p, a, e, ra, rb, d2, n2, s2);
                if (d2 < d) { d = d2; n = n2; along = run + s2.x * len * part; side = s2.y; rad = mix(ra, rb, s2.x); }
                // hojas a los lados, de a una por tramo
                vec2 dir = normalize(b - a);
                float sg = mod(float(i), 2.0) < 0.5 ? 1.0 : -1.0;
                vec2 nn = vec2(-dir.y, dir.x) * sg;
                float fresh = clamp((tip - run - len * 0.5) / 22.0, 0.0, 1.0);
                if (fresh > 0.05) leaf(p, mix(a, b, 0.5) + nn * pts[i].z * 0.6, normalize(nn + dir * 0.55 + 0.12 * vec2(sin(t * 2.0 + float(i)), cos(t * 1.7 + float(i)))), 17.0 * fresh, 5.0 * fresh, S, ip, o);
            }
            run += len;
        }
        // espinas
        float cell = 11.0;
        float f = fract(along / cell) - 0.5;
        float sg = mod(floor(along / cell), 2.0) < 0.5 ? 1.0 : -1.0;
        if (d > -1.0 && side * sg > 0.7 && along < tip - 6.0) {
            float h = 6.5 * (1.0 - abs(f + d * 0.030) * 4.6);
            if (d < h) o = vec4(d > h - 1.1 ? vine(S, 0.0) : mix(vine(S, 6.0), h3(255., 90., 110.), 0.35), 1.0);
        }
        if (d < 0.0) {
            float k = tone(n, 0.0, ip);
            // fibras torcidas
            float tw = fract(along / 9.0 + side * 0.45);
            k += tw < 0.18 ? -1.3 : tw < 0.36 ? 0.7 : 0.0;
            vec3 c = vine(S, tint(k, ip));
            float sap = fract(along / 70.0 - t * 1.1);
            if (sap > 0.86 && abs(side) < 0.4) c = mix(c, vine(S, 6.0), 0.8 * glow);
            if (d > -1.0) c = vine(S, 0.0);
            o = vec4(c, 1.0);
        }
    } else if (p0.x < 1.5) {
        // ───── el nervio: un bulbo que late, agarrado con raíces ─────
        float R = p1.y;
        float beat = pow(max(sin(t * 3.6), 0.0), 6.0);
        float hp = p1.z;
        for (int i = 0; i < 9; i++) {
            float fi = float(i);
            float a = -1.35 + 0.34 * fi + 0.10 * sin(t * 1.3 + fi * 1.9);
            vec2 dir = vec2(cos(a), sin(a));
            vec2 a0 = dir * R * 0.70;
            vec2 b0 = a0 + rot(dir, 0.35 * sin(t * 1.1 + fi)) * R * 0.75;
            vec2 c0 = b0 + rot(dir, 0.55 * sin(t * 1.1 + fi + 0.9)) * R * 0.75;
            limb(p, a0, b0, R * 0.20, R * 0.13, d, n, st);
            limb(p, b0, c0, R * 0.13, R * 0.03, d2, n2, s2);
            join(d, n, ao, d2, n2, 2.0);
            if (d < 0.0) o = vec4(d > -1.0 ? vine(S, 0.0) : vine(S, tint(tone(n, 0.0, ip) - 0.4 + (fract((st.x + s2.x) * 4.0) < 0.2 ? -1.0 : 0.0), ip)), 1.0);
        }
        float a = atan(p.y, p.x);
        float l = length(p);
        float rr = R * (0.92 + 0.05 * beat + 0.045 * sin(a * 5.0 + t) + 0.03 * sin(a * 11.0 - t * 1.4));
        if (l < rr) {
            float z = sqrt(max(0.0, 1.0 - l * l / (rr * rr)));
            n = normalize(vec3(p / rr, z + 0.02));
            float k = tone(n, 0.0, ip);
            // venas
            float v = abs(soft(vec2(a * 4.0 + 20.0, l / 5.0 - t * 0.5)) - 0.5);
            vec3 c = flesh(tint(k * 0.94 + (v < 0.06 ? 1.6 : 0.0), ip));
            // corteza que se le va cayendo
            vec2 g = vec2(a * 6.0 + 30.0, l / 7.0);
            float plate = soft(g * 1.7 + 3.0);
            if (plate < 0.24 + 0.46 * hp && l > R * 0.50) {
                float e = 0.24 + 0.46 * hp - plate;
                c = vine(S, tint(k * 0.9 + (e < 0.05 ? 1.0 : 0.0) + (soft(p / 2.6) - 0.5) * 1.6, ip));
                if (e < 0.025) c = vine(S, 0.0);
            }
            // el nudo de luz
            float er = R * (0.40 + 0.05 * beat);
            if (l < er) {
                float g2 = 1.0 - l / er;
                vec3 hot = mix(mixS(S, h3(110., 255., 130.), h3(255., 170., 50.), h3(255., 236., 150.)), h3(255., 70., 60.), p1.w * 0.7);
                float w = soft(vec2(a * 5.0 + 40.0, l / 3.0 - t * 2.6));
                c = mix(hot * 0.42, hot, clamp(g2 * 1.5 + (w - 0.5) * 0.7, 0.0, 1.0));
                if (g2 + (w - 0.5) * 0.35 + 0.22 * glow > 0.62) c = mix(hot, vec3(1.0), 0.72);
                if (er - l < 1.4) c = flesh(0.0);
            }
            if (rr - l < 1.2) c = flesh(0.0);
            o = vec4(c, 1.0);
        }
    } else {
        // ───── la semilla del mundo ─────
        float R = p1.y;
        float puls = 0.5 + 0.5 * sin(t * 3.0);
        float l = length(p);
        float a = atan(p.y, p.x);
        // corona de rayos
        float ray = abs(fract(a / 6.2832 * 12.0 + t * 0.10) - 0.5) * 2.0;
        float rl = R * (1.75 + 0.55 * ray * ray + 0.16 * puls);
        if (l < rl && l > R * 1.20 && ray > 0.55 && bayer4(ip) < 1.25 - (l - R * 1.2) / (rl - R * 1.2)) o = vec4(gold(5.0), 1.0);
        // brote con dos hojas
        float gr = grow;
        limb(p, vec2(0.0, -R * 0.8), vec2(1.5 * sin(t * 1.4), -R * (0.8 + 1.0 * gr)), 1.9, 1.3, d, n, st);
        if (d < 0.0) o = vec4(d > -0.8 ? vine(0.0, 1.0) : vine(0.0, 5.0), 1.0);
        vec2 tp = vec2(1.5 * sin(t * 1.4), -R * (0.8 + 0.95 * gr));
        leaf(p, tp, normalize(vec2(-1.0, -0.62 + 0.1 * sin(t * 1.9))), R * 1.05 * gr, R * 0.34, 0.0, ip, o);
        leaf(p, tp, normalize(vec2(1.0, -0.72 + 0.1 * cos(t * 1.7))), R * 0.95 * gr, R * 0.32, 0.0, ip, o);
        // la semilla: una gota dorada con el mundo dibujado
        vec2 q = p / vec2(R * 0.84, R);
        q.x *= 1.0 + 0.34 * clamp(-q.y, 0.0, 1.0);
        float e = length(q);
        if (e < 1.0) {
            n = normalize(vec3(q, sqrt(max(0.0, 1.0 - e * e)) + 0.03));
            float k = tone(n, 0.0, ip) + 0.7;
            float land = soft(vec2(q.x / max(n.z, 0.3) * 2.6 + t * 0.35, q.y * 3.0 + 9.0));
            vec3 c = land > 0.52 ? vine(0.0, tint(k * 0.92, ip)) : gold(tint(k, ip));
            float cr = abs(soft(p / 6.0 + 30.0) - 0.5);
            if (cr < 0.05) c = mix(c, vec3(1.0, 1.0, 0.9), 0.4 + 0.5 * puls);
            if ((1.0 - e) * R < 1.15) c = gold(0.0);
            o = vec4(c, 1.0);
        }
    }
    if (o.a < 0.5) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
