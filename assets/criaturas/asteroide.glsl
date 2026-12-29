// Un asteroide del tamaño de una montaña que se raja y revienta en pedazos: algo venía adentro.
//
// p0: radio, grietas 0..1, 0 entero o 1 un solo pedazo, giro
// p1: hacia dónde empuja lo de adentro (x, y), qué tan al rojo siguen los cortes 0..1, qué pedazo
// p2: del pedazo: su centro cuando era parte del asteroide (x, y), tamaño, 0
uniform sampler2D Skin;

vec3 crust(float i) { return pick(i, h3(20.,12.,20.), h3(46.,27.,32.), h3(80.,47.,42.), h3(118.,69.,49.), h3(158.,99.,62.), h3(202.,144.,94.), h3(240.,198.,146.)); }
vec3 inner(float k) { return k > 0.90 ? h3(255., 252., 214.) : k > 0.72 ? h3(255., 222., 96.) : k > 0.50 ? h3(255., 154., 40.) : k > 0.30 ? h3(238., 84., 28.) : k > 0.14 ? h3(168., 38., 34.) : h3(96., 20., 34.); }
vec4 rock(vec2 q) { return texture2D(Skin, (mod(floor(q), 256.0) + 0.5) / vec2(256.0, 512.0)); }

// dónde queda el centro de cada pedazo: cuatro en medio y nueve alrededor
vec2 site(float f) {
    bool mid = f < 3.5;
    float a = mid ? f * 1.5708 + 0.5 : f * 0.6981 + 0.45 * (hash(vec2(f, 3.0)) - 0.5);
    return vec2(cos(a), sin(a)) * (mid ? 0.24 + 0.08 * hash(vec2(f, 5.0)) : 0.70 + 0.12 * hash(vec2(f, 8.0)));
}
// los cortes no van derechos
vec2 warp(vec2 q) { return q + 0.13 * (vec2(soft(q * 5.0 + 3.0), soft(q * 5.0 + 40.0)) - 0.5) + 0.05 * (vec2(soft(q * 15.0), soft(q * 15.0 + 9.0)) - 0.5); }
float rimof(vec2 q) { float a = atan(q.y, q.x); return 1.0 + 0.055 * sin(a * 3.0 + 1.0) + 0.045 * sin(a * 7.0) + 0.025 * sin(a * 13.0 + 2.0); }

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float R = p0.x;
    bool whole = p0.z < 0.5;
    vec2 q = vec2(0.0);
    float mine = -1.0;
    float side = 1e4;
    float thick = 0.0;
    if (whole) {
        q = rot(p, -p0.w) / R;
        if (dot(q, q) > 1.4) discard;
        vec2 w = warp(q);
        float a = 1e4;
        float b = 1e4;
        for (int i = 0; i < 13; i++) {
            float l = distance(w, site(float(i)));
            if (l < a) { b = a; a = l; mine = float(i); } else if (l < b) b = l;
        }
        side = (b - a) * R * 0.5;
    } else {
        mine = p1.w;
        float k = p2.z;
        // cada pedazo tiene grueso: si no es su cara, puede ser su canto
        bool found = false;
        for (int s = 0; s < 3; s++) {
            q = rot(p - vec2(2.6, 5.4) * float(s) * k, -p0.w) / (R * k) + p2.xy;
            if (length(q) > rimof(q)) continue;
            vec2 m = warp(q);
            float a = 1e4;
            float b = 1e4;
            for (int j = 0; j < 13; j++) {
                float l = distance(m, site(float(j)));
                if (abs(float(j) - mine) < 0.5) a = l; else b = min(b, l);
            }
            if (b < a) continue;
            side = (b - a) * R * 0.5 * k;
            thick = float(s);
            found = true;
            break;
        }
        if (!found) discard;
    }
    vec4 r = rock(q * R + 90.0);
    float rel = (r.r - 0.5) * 6.0;
    float edge = rimof(q);
    float l = length(q) / edge;
    float d = (l - 1.0) * R + (whole ? rel * 0.5 : 0.0);
    if (d > 0.0) discard;
    float heat = p1.z;
    if (thick > 0.5) {
        // el canto: roca viva, todavía al rojo
        float k = heat * (1.15 - 0.30 * thick) - 0.25 * (r.r - 0.5);
        gl_FragColor = vec4(k > 0.20 ? inner(k * 0.85) : crust(thick < 1.5 ? 1.0 : 0.0), 1.0);
        return;
    }
    // la bola, con sus lomas y sus cráteres
    vec3 n = vec3(q / edge * 0.96, sqrt(max(0.05, 1.0 - l * l)));
    float ao = 0.0;
    for (int i = 0; i < 6; i++) {
        float f = float(i);
        vec2 c = vec2(hash(vec2(f, 21.0)) - 0.5, hash(vec2(f, 33.0)) - 0.5) * 1.35;
        float cr = 0.10 + 0.13 * hash(vec2(f, 47.0));
        vec2 m = (q - c) / cr;
        float ml = length(m);
        if (ml < 1.35) {
            // el borde se levanta y el fondo se hunde
            n.xy -= m * (ml < 0.82 ? 1.0 : -0.9 * (1.0 - (ml - 0.82) / 0.53)) * 0.62;
            if (ml < 0.82) ao += 0.50 * (1.0 - ml * 0.6);
        }
    }
    n = normalize(n);
    // la luz no gira con él
    n = vec3(rot(n.xy, p0.w), n.z);
    float lt = dot(n, normalize(LIT)) * 0.5 + 0.5;
    float k = 0.8 + lt * lt * 4.7 - ao + rel * clamp(0.36 + 0.14 * lt, 0.3, 0.9);
    vec3 c = crust(tint(k, ip));
    float e = r.g * 16.0;
    // vetas de metal
    if (r.b > 0.84 && e > 1.5) c = steel(tint(k * 0.9 + 0.2, ip));
    if (whole) {
        // ── las grietas: empiezan de donde empujan ──
        float g = p0.y;
        float push = 0.5 + 0.5 * dot(normalize(q + 0.001), p1.xy);
        float hot = clamp(g * 1.7 - 0.75 * (1.0 - push) - 0.20 * hash(vec2(mine, 60.0)), 0.0, 1.0);
        if (hot > 0.02) {
            float wide = 0.8 + 3.6 * g * g * hot;
            float beat = 0.80 + 0.20 * sin(time * 21.0 + q.x * 9.0);
            if (side < wide) c = inner((1.10 - 0.62 * side / wide) * beat * (0.50 + 0.55 * hot));
            else if (side < wide + 1.4) c = crust(0.0);
            else if (side < wide + 8.0 * hot && bayer4(ip) < 0.75 * (1.0 - (side - wide) / (8.0 * hot))) c = mix(c, inner(0.40), 0.65);
            // también se enciende por las grietas chicas
            if (e < 1.6 * hot && r.a < 0.5 * hot) c = inner(0.36 + 0.4 * beat * hot);
        }
    } else {
        // roto: la orilla sigue al rojo y se va apagando
        if (side < 1.3) c = heat > 0.25 ? inner(0.95 * heat) : crust(5.0);
        else if (side < 8.0 && heat * (1.0 - side / 8.0) > 0.22 + 0.5 * bayer4(ip)) c = inner(heat * (1.0 - side / 9.0));
    }
    if (d > -1.3) c = crust(0.0);
    gl_FragColor = vec4(c, 1.0);
}
