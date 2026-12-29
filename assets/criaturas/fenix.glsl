// El fénix, visto desde arriba: volando hacia la derecha, con las alas a los dos lados.
//
// En chico son las alas de fuego de tu nave; en grande, el ave completa que sale cuando renaces.
//
// p0: hacia dónde vuela, aleteo (-1..1), largo de cada ala, cuerpo (0 solo alas, 1 ave entera)
// p1: cuánto se abrió (0..1), cuánto se deshizo (0..1), destello, opacidad
vec3 fuego(float k) {
    return k > 0.93 ? h3(255., 254., 236.) : k > 0.80 ? h3(255., 240., 158.) : k > 0.66 ? h3(255., 206., 74.) : k > 0.52 ? h3(255., 152., 40.) : k > 0.38 ? h3(248., 96., 34.) : k > 0.24 ? h3(208., 44., 44.) : k > 0.11 ? h3(140., 20., 58.) : h3(74., 10., 52.);
}
// el hueso del ala: hombro, codo, muñeca y punta (u va de 0 a 1)
vec2 ala(float u, float flap, float open) {
    vec2 S = vec2(0.05, 0.035);
    vec2 E = S + open * vec2(0.15 - 0.04 * flap, 0.23);
    vec2 W = E + open * vec2(0.03 - 0.07 * flap, 0.25 - 0.02 * abs(flap));
    vec2 T = W + open * vec2(-0.25 - 0.12 * flap - 0.25 * (1.0 - open), 0.33 - 0.04 * abs(flap));
    return u < 0.3 ? mix(S, E, u / 0.3) : u < 0.6 ? mix(E, W, (u - 0.3) / 0.3) : mix(W, T, (u - 0.6) / 0.4);
}
float seg(vec2 p, vec2 a, vec2 b, out float t) {
    vec2 ab = b - a;
    t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - ab * t);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p0w = ip + 0.5 - org;
    vec2 p = rot(p0w, -p0.x);
    float R = p0.z;
    float t = time;
    float flap = p0.y;
    float open = p1.x;
    float px = 1.0 / R;
    float side = p.y < 0.0 ? 7.0 : 0.0;
    vec2 q = vec2(p.x, abs(p.y)) / R;
    // el fuego tiembla más mientras más lejos está del cuerpo
    float far = length(q);
    float w1 = soft(vec2(q.x * 5.0 + t * 6.0, q.y * 5.0 + side)) - 0.5;
    float w2 = soft(vec2(q.x * 13.0 + t * 13.0, q.y * 11.0 + side + 20.0)) - 0.5;
    q += vec2(0.10 * w1 + 0.05 * w2, 0.05 * w2) * smoothstep(0.05, 0.9, far) * min(1.0, 0.45 + R / 90.0);
    float heat = -1.0;
    // ── el ala ──
    // plumas: las de adentro cuelgan hacia atrás; las de la mano se abren como dedos
    bool big = R > 60.0;
    float N = big ? 15.0 : 7.0;
    float best = 9.0;
    float bu = 0.0;
    float bl = 0.0;
    float bi = 0.0;
    for (int i = 0; i < 15; i++) {
        if (float(i) >= N) break;
        float fi = (float(i) + 0.6) / N;
        vec2 base = ala(fi, flap, open);
        float an = mix(0.04, 1.02, smoothstep(0.42, 1.0, fi)) + 0.10 * flap + 0.05 * sin(t * 4.0 + fi * 9.0);
        vec2 d = vec2(-cos(an), sin(an));
        vec2 v = q - base;
        float s = dot(v, d);
        float hand = exp(-pow((fi - 0.80) / 0.20, 2.0));
        float len = open * (mix(0.24, 0.36, smoothstep(0.0, 0.4, fi)) + 0.27 * hand) * (big ? 1.0 : 1.12);
        float k = s / max(len, 0.001);
        if (k < -0.12 || k > 1.0) continue;
        // se curvan hacia atrás
        float c = (d.x * v.y - d.y * v.x) - 0.10 * len * k * k * (0.4 + hand);
        float wd = (big ? 0.040 : 0.075) * (0.75 + 0.45 * hand) * pow(max(0.0, 1.0 - k * k), 0.6) + 0.35 * px;
        float m = abs(c) / wd;
        if (m < 1.0 && m * 0.7 + k * 0.5 < best) { best = m * 0.7 + k * 0.5; bu = k; bl = m; bi = float(i); }
    }
    if (best < 5.0) {
        heat = 0.76 - 0.60 * bu - 0.14 * bl * bl + 0.18 * w1;
        if (big) {
            if (bl < 0.20) heat += 0.13;
            else if (bl > 0.78) heat -= 0.20;
            // barbas
            heat += 0.05 * sin(bu * 46.0 + bl * 5.0);
        }
    }
    // las coberteras: una segunda fila, corta, pegada al hueso
    float tt;
    float dm = 9.0;
    float u = 0.0;
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float a0 = fi < 0.5 ? 0.0 : fi < 1.5 ? 0.3 : 0.6;
        float b0 = fi < 0.5 ? 0.3 : fi < 1.5 ? 0.6 : 1.0;
        float dd = seg(q, ala(a0, flap, open), ala(b0 - 0.0001, flap, open), tt);
        if (dd < dm) { dm = dd; u = mix(a0, b0, tt); }
    }
    vec2 bone = ala(u, flap, open);
    float arm = mix(0.052, 0.014, u) * (0.5 + 0.5 * open) + 0.6 * px;
    float cov = arm * 2.6 * (0.80 + 0.20 * abs(sin(u * (big ? 46.0 : 22.0))));
    if (q.x < bone.x && dm < cov) heat = max(heat, 0.84 - 0.32 * dm / cov + 0.05 * sin(u * 92.0));
    if (dm < arm) heat = max(heat, 0.96 - 0.30 * dm / arm);
    else if (dm < arm * 1.7 + 0.6 * px && q.x > bone.x) heat = max(heat, 0.46 - 0.34 * (dm - arm) / arm + w2 * 0.2);
    // ── el cuerpo ──
    if (p0.w > 0.0) {
        float b = p0.w;
        vec2 r = p / R;
        r += vec2(0.03 * w1, 0.02 * w2) * smoothstep(0.2, -0.5, r.x);
        // tronco y cuello
        float bw = 0.082 * pow(max(0.0, 1.0 - pow(abs((r.x - 0.02) / 0.31), 2.0)), 0.8);
        float body = abs(r.y) / max(bw, 0.001);
        if (body < 1.0 && bw > 0.01) heat = max(heat, 0.93 - 0.42 * body * body + 0.10 * w2);
        float cy = 0.018 * sin(t * 4.0);
        float nk = (r.x - 0.20) / 0.26;
        if (nk > 0.0 && nk < 1.0 && abs(r.y - cy * nk) < 0.050 - 0.016 * nk) heat = max(heat, 0.96 - 0.3 * abs(r.y - cy * nk) / 0.05);
        // cabeza afilada, pico y una cresta larga de llamas
        vec2 h = r - vec2(0.46, cy);
        for (int i = -1; i <= 1; i++) {
            float fi = float(i);
            vec2 d = normalize(vec2(-1.0, 0.34 * fi));
            vec2 v = h - vec2(0.0, 0.018 * fi);
            float s = dot(v, d);
            float L = i == 0 ? 0.30 : 0.23;
            float c = abs(d.x * v.y - d.y * v.x + 0.022 * s / L * sin(s * 26.0 - t * 12.0 + fi));
            if (s > 0.0 && s < L && c < 0.020 * (1.0 - s / L) + 0.4 * px) heat = max(heat, 0.94 - 0.62 * s / L);
        }
        float hx = (h.x + 0.055) / 0.150;
        float hw = 0.040 * pow(max(0.0, 1.0 - hx), 0.55) * smoothstep(0.0, 0.25, hx);
        if (hx > 0.0 && hx < 1.0 && abs(h.y) < hw) heat = max(heat, 1.0 - 0.30 * abs(h.y) / hw);
        if (h.x > 0.048 && hx < 1.0 && abs(h.y) < hw) heat = 0.34 + 0.16 * (1.0 - abs(h.y) / hw);
        // los ojos: dos brasas al rojo
        vec2 ey = rot(vec2(h.x - 0.008, abs(h.y) - 0.020), 0.35);
        if (abs(ey.x) < 0.017 && abs(ey.y) < 0.006 + 0.3 * px) heat = 0.10;
        // la cola: cinco cintas que ondulan, cada una con su ojo
        for (int i = -2; i <= 2; i++) {
            float fi = float(i);
            float x = -r.x - 0.10;
            float L = (1.16 - 0.17 * abs(fi)) * b;
            if (x < 0.0 || x > L) continue;
            float k = x / L;
            float mid = fi * (0.012 + 0.26 * k * k) + 0.055 * k * sin(k * 7.0 - t * 5.0 + fi * 1.3);
            float c = abs(r.y - mid);
            float wd = 0.026 * (1.0 - 0.66 * k) * smoothstep(-0.05, 0.12, k) + 0.010;
            float eye = length(vec2(x - L * 0.93, r.y - mid) / vec2(0.055, 0.042));
            if (eye < 1.0) heat = max(heat, eye < 0.38 ? 0.16 : eye < 0.68 ? 1.0 : 0.62);
            else if (c < wd) heat = max(heat, 0.92 - 0.62 * k - 0.22 * c / wd + 0.12 * w2);
            else if (k > 0.22 && c < wd * (1.6 + 1.6 * k) && fract(x * 17.0 + 0.6 * c / wd) < 0.45) heat = max(heat, 0.66 - 0.50 * k - 0.08 * c / wd);
        }
    }
    if (heat < 0.0) discard;
    // se deshace en brasas
    float gone = p1.y;
    if (gone > 0.0) {
        float n = soft(p / 7.0 + vec2(t * 3.0, 0.0)) * 0.6 + hash(floor(p / 2.0)) * 0.4;
        if (n < gone * 1.25 - 0.1 * (1.0 - far)) discard;
        if (n < gone * 1.25 + 0.10) heat = max(heat, 0.85);
    }
    heat += (bayer4(ip) - 0.5) * 0.10;
    vec3 c = fuego(heat) * (big ? 0.90 : 1.0);
    float a = p1.w;
    // las puntas se vuelven transparentes, como fuego de verdad
    if (heat < 0.30) a *= 0.62;
    else if (heat < 0.18) a *= 0.35;
    gl_FragColor = vec4(mix(c, vec3(1.0), p1.z), a);
}
