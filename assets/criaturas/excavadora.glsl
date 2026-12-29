// La Excavadora del Cinturón de Óxido: una mina que aprendió a volar.
//
// Todo está en unidades de la pelea y el taladro apunta a la izquierda.
// p0: ángulo de las torretas, calor del taladro 0..1, giro del taladro, escala
// p1: destello general, vida del taladro 0..1 (0 = roto), golpe al taladro 0..1, empuje de los motores 0..1
// p2: vida del núcleo 0..1, golpe al núcleo 0..1
// pts 0..3: placas (x, y, vida 0..1, golpe 0..1); pts 4..5: torretas (igual)
vec3 ocre(float i) { return pick(i, h3(24.,11.,18.), h3(58.,27.,24.), h3(108.,54.,28.), h3(164.,92.,32.), h3(214.,138.,42.), h3(248.,190.,74.), h3(255.,236.,154.)); }
vec3 brasa(float k) { return k > 0.88 ? h3(255., 252., 224.) : k > 0.68 ? h3(255., 222., 110.) : k > 0.46 ? h3(255., 150., 44.) : k > 0.26 ? h3(232., 72., 36.) : k > 0.12 ? h3(148., 26., 36.) : h3(66., 12., 30.); }

float boxd(vec2 q, vec2 h, float r) { vec2 e = abs(q) - h + r; return length(max(e, 0.0)) + min(max(e.x, e.y), 0.0) - r; }

// acero o pintura con bisel: `d` negativo hacia adentro
float bevel(vec2 q, float d, float w) {
    // de dónde viene la orilla más cercana
    vec2 g = vec2(sign(q.x) * step(abs(q.y), abs(q.x)), sign(q.y) * step(abs(q.x), abs(q.y)));
    return d > -w ? dot(g, vec2(-0.5, -0.8)) * 1.5 : 0.0;
}

void engranaje(vec2 q, float r, float a, vec2 ip, inout vec4 o) {
    float l = length(q);
    float an = atan(q.y, q.x) + a;
    float teeth = step(0.5, fract(an / 6.2832 * 9.0)) * 1.7;
    if (l < r + teeth) {
        float k = 3.0 - 2.4 * (q.y + q.x * 0.6) / r;
        vec3 c = steel(tint(k, ip));
        if (l < r * 0.62) c = steel(tint(k - 1.6, ip));
        if (l < r * 0.36) c = steel(tint(k + 1.0, ip));
        if (l < r * 0.16) c = steel(0.0);
        if (l > r + teeth - 1.0) c = steel(0.0);
        o = vec4(c, 1.0);
    }
}

void humo(vec2 q, float t, float seed, vec2 ip, inout vec4 o) {
    for (int i = 0; i < 5; i++) {
        float u = fract(t * 0.42 + float(i) * 0.2 + seed);
        vec2 c = vec2(34.0 * u + 3.0 * sin(u * 9.0 + seed * 7.0), -22.0 * u - 6.0 * u * u);
        float r = 2.2 + 6.4 * u;
        float l = length(q - c) + (soft(q * 0.45 + seed * 31.0 - vec2(t * 1.5, 0.0)) - 0.5) * 3.4;
        if (l < r * (1.0 - 0.75 * u * u) && bayer4(ip) > u * 1.15 - 0.22) {
            float k = 1.6 - 1.5 * (q.y - c.y) / r - 0.9 * u;
            vec3 a = k > 2.2 ? h3(126., 92., 92.) : k > 1.4 ? h3(92., 62., 72.) : k > 0.6 ? h3(62., 40., 54.) : h3(40., 25., 40.);
            if (u < 0.22 && l < r * 0.6) a = brasa(0.9 - u * 2.6);
            o = vec4(a, 1.0);
        }
    }
}

void main() {
    vec2 ip = floor(uv * size);
    float K = p0.w;
    vec2 q = (ip + 0.5 - org) / K;
    float px = 1.0 / K;
    float t = time;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    float heat = p0.y;
    float spin = p0.z;

    // ───── chimeneas y humo, detrás de todo ─────
    for (int i = 0; i < 2; i++) {
        float fi = float(i);
        vec2 a = vec2(31.0 + 7.5 * fi, -11.0);
        vec2 b = a + vec2(3.2, -17.0 + 5.0 * fi);
        humo(q - b - vec2(0.0, -1.0), t, 0.31 * fi, ip, o);
        limb(q, a, b, 3.4, 3.0, d, n, st);
        if (d < 0.0) {
            float k = tone(n, 0.0, ip) - 0.4;
            vec3 c = rust(tint(k, ip));
            if (st.x > 0.82) c = steel(tint(k + 0.4, ip));
            if (abs(st.x - 0.55) < 0.05) c = ocre(tint(k + 0.8, ip));
            if (d > -1.0 * px) c = rust(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── motores ─────
    for (int i = 0; i < 2; i++) {
        float s = i == 0 ? -1.0 : 1.0;
        vec2 e = q - vec2(45.0, 8.6 * s);
        float F = 15.0 + 15.0 * p1.w + 3.5 * sin(t * 43.0 + s) + 2.5 * sin(t * 29.0);
        float u = e.x / F;
        if (u > 0.0 && u < 1.0) {
            float hw = 6.0 * pow(1.0 - u, 0.6) * (0.90 + 0.14 * sin(e.x * 1.1 - t * 62.0));
            float v = abs(e.y) / max(hw, 0.4);
            if (v < 1.0) o = vec4(brasa(clamp((1.0 - v) * 0.85 + (1.0 - u) * 0.42 + (bayer4(ip) - 0.5) * 0.22, 0.0, 1.0)), 1.0);
        }
        limb(q, vec2(33.0, 8.6 * s), vec2(43.5, 8.6 * s), 6.0, 7.4, d, n, st);
        if (d < 0.0 && q.x < 46.0) {
            float k = tone(n, 0.0, ip) - 0.3;
            vec3 c = steel(tint(k, ip));
            if (abs(q.x - 37.0) < 0.7) c = steel(tint(k - 1.6, ip));
            if (q.x > 42.0) c = rust(tint(k + 1.2, ip));
            if (q.x > 44.6) c = brasa(0.5 + 0.2 * sin(t * 30.0));
            if (d > -1.0 * px) c = steel(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── orugas arriba y abajo ─────
    {
        float ay = abs(q.y);
        float b = boxd(vec2(q.x - 11.0, ay - 18.2), vec2(23.0, 4.4), 4.0);
        if (b < 0.0) {
            float m = q.x * (q.y < 0.0 ? 1.0 : -1.0) + t * 9.0;
            float f = fract(m / 4.2);
            float k = 2.0 + (f < 0.18 ? -1.6 : f > 0.8 ? 1.3 : 0.0) - 0.22 * (q.y + 18.0 * sign(-q.y));
            vec3 c = steel(tint(k - 0.5, ip));
            if (b > -1.0 * px) c = steel(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── el casco ─────
    limb(q, vec2(1.0, 0.0), vec2(28.0, 0.0), 16.6, 14.6, d, n, st);
    d = max(d, -(q.x + 9.0));
    if (d < 0.0) {
        float k = tone(n, 0.0, ip) + 0.15;
        // manchas de óxido y chorreados
        float dirt = soft(q * vec2(0.30, 0.12) + 9.0) * 0.6 + soft(q * 0.75 + 31.0) * 0.4;
        vec3 c = dirt > 0.60 ? rust(tint(k, ip)) : ocre(tint(k * 0.92 - 0.25, ip));
        // paneles y remaches
        float lx = min(abs(q.x - 1.0), min(abs(q.x - 13.0), abs(q.x - 25.0)));
        float ly = abs(abs(q.y) - 8.6);
        if (lx < 0.55 * px + 0.2 || (ly < 0.5 && q.x > 1.0)) c = ocre(tint(k - 1.9, ip));
        else if (lx < 1.5) { if (mod(floor(q.y), 4.0) < 1.0) c = ocre(tint(k + 1.6, ip)); }
        // franja de peligro
        if (abs(q.y - 0.6) < 4.2 && q.x > 14.0 && q.x < 24.0) {
            float w = mod(floor(q.x + q.y + 40.0), 6.0);
            c = w < 3.0 ? ocre(tint(k + 1.1, ip)) : steel(tint(k * 0.35, ip));
        }
        // la caldera: rejilla con el metal fundido adentro
        vec2 g = q - vec2(7.0, 1.2);
        float gb = boxd(g, vec2(4.9, 5.6), 1.6);
        if (gb < 0.0) {
            float hot = 0.42 + 0.5 * soft(g * 0.34 + vec2(t * 0.8, -t * 1.3)) + 0.10 * sin(t * 3.0) - 0.035 * g.y;
            c = brasa(hot);
            if (mod(floor(g.x + 20.0), 3.0) < 1.0) c = steel(tint(1.8 - 0.2 * g.y, ip));
            if (gb > -1.1) c = steel(tint(3.4 - 0.5 * g.y, ip));
        }
        // ventanas de la cabina
        vec2 w = q - vec2(28.5, -6.2);
        if (abs(w.y) < 2.1 && abs(w.x) < 7.2) {
            float cell = floor((w.x + 7.2) / 3.6);
            float inx = fract((w.x + 7.2) / 3.6);
            c = steel(1.0);
            if (inx > 0.16 && inx < 0.9 && abs(w.y) < 1.5) c = hash(vec2(cell, floor(t * 0.7 + cell * 0.37))) > 0.24 ? (w.y < -0.2 ? h3(255., 244., 190.) : h3(255., 200., 92.)) : h3(92., 60., 52.);
        }
        // faros
        if (length(q - vec2(29.0, 6.0)) < 2.2) c = length(q - vec2(28.6, 5.6)) < 1.0 ? vec3(1.0) : h3(255., 214., 120.);
        if (d > -1.0 * px) c = rust(0.0);
        o = vec4(c, 1.0);
    }

    // ───── placas: blindaje, o el hueco con su engrane ─────
    for (int i = 0; i < 4; i++) {
        vec4 b = pts[i];
        vec2 e = q - b.xy;
        if (abs(e.x) > 12.0 || abs(e.y) > 10.0) continue;
        if (b.z <= 0.0) {
            float hole = boxd(e, vec2(8.4, 5.6), 2.0) + (hash(floor(q / 1.6)) - 0.5) * 2.2;
            if (hole < 0.0) {
                float f = 0.24 + 0.34 * soft(q * 0.5 + vec2(0.0, -t * 2.0)) + 0.08 * sin(t * 11.0 + float(i));
                o = vec4(hole > -1.1 ? steel(0.0) : brasa(f), 1.0);
                engranaje(e, 4.2, t * (mod(float(i), 2.0) < 1.0 ? 2.4 : -2.4), ip, o);
            }
        } else {
            float bx = boxd(e, vec2(9.0, 6.6), 2.2);
            if (bx < 0.0) {
                float k = 3.3 - 0.20 * e.y - 0.05 * e.x + bevel(e / vec2(9.0, 6.6), bx, 1.9);
                vec3 c = steel(tint(k, ip));
                // la mitad pintada, con su raya
                float r2 = e.x + e.y * 0.5;
                if (r2 > 2.0 && bx < -1.8) c = mod(floor(e.x - e.y + 40.0), 5.0) < 2.5 ? ocre(tint(k + 0.9, ip)) : steel(tint(1.2, ip));
                // tornillos
                vec2 z = vec2(abs(e.x) - 6.0, abs(e.y) - 3.7);
                if (dot(z, z) < 1.7) c = z.x + z.y < 0.0 ? steel(6.0) : steel(1.0);
                // grietas al rojo cuando está por caerse
                if (b.z < 0.62) {
                    float cr = abs(e.y - 2.6 * sin(e.x * 0.7 + float(i)) - 1.3 * sin(e.x * 1.9)) ;
                    if (cr < 0.75 * (1.0 - b.z) + 0.25) c = brasa(0.95 - b.z * 0.8 + 0.15 * sin(t * 9.0));
                }
                if (bx > -1.0 * px) c = steel(0.0);
                o = vec4(mix(c, vec3(1.0), 0.65 * b.w), 1.0);
            }
        }
    }

    // ───── el collar ─────
    if (q.x > -10.5 && q.x < -4.0 && abs(q.y) < 14.8) {
        float v = q.y / 14.8;
        float k = tone(vec3(0.0, v, sqrt(1.0 - v * v)), 0.0, ip);
        float th = fract(asin(v) * 2.4 + spin * 0.7);
        vec3 c = steel(tint(k + (th < 0.42 ? 0.6 : -1.3), ip));
        if (q.x > -5.6) c = ocre(tint(k, ip));
        if (q.x < -10.5 + px || abs(q.y) > 14.8 - px) c = steel(0.0);
        o = vec4(c, 1.0);
    }

    if (p1.y > 0.0) {
        // ───── el taladro ─────
        float u = (q.x + 42.0) / 32.5;
        if (u > 0.0 && u < 1.0) {
            float hw = 13.8 * pow(u, 0.86);
            float v0 = clamp(q.y / hw, -1.0, 1.0);
            // la rosca: una hélice que avanza al girar
            float f = fract(u * 5.2 - v0 * 0.62 + spin);
            float e = hw + (f < 0.45 ? 1.5 : -0.2) * min(1.0, u * 4.0);
            if (abs(q.y) < e) {
                float v = q.y / e;
                float k = tone(normalize(vec3(-0.30, v, sqrt(max(0.0, 1.0 - v * v)))), 0.0, ip) + 0.3;
                k += f < 0.14 ? 1.7 : f < 0.45 ? 0.5 : f < 0.62 ? -2.4 : -0.7;
                vec3 c = steel(tint(k, ip));
                // se calienta desde la punta
                float h = heat * 1.35 - u * 0.95 + (f < 0.45 ? 0.16 : -0.10) + (1.0 - p1.y) * 0.18 * (1.0 - u);
                if (h > 0.08) c = mix(c, brasa(clamp(h, 0.0, 1.0)), clamp(h * 1.6, 0.0, 0.92));
                if (abs(q.y) > e - px) c = heat > 0.6 && u < 0.5 ? h3(90., 14., 24.) : steel(0.0);
                o = vec4(mix(c, vec3(1.0), 0.6 * p1.z), 1.0);
            }
        }
        // chispas en la punta cuando va a embestir
        if (heat > 0.05) {
            for (int i = 0; i < 6; i++) {
                float s = fract(t * 2.7 + float(i) * 0.171);
                float a = 3.14 + (hash(vec2(float(i), floor(t * 2.7 + float(i) * 0.171))) - 0.5) * 2.6;
                vec2 c = vec2(-41.0, 0.0) + vec2(cos(a), sin(a)) * s * 22.0 * heat;
                if (max(abs(q.x - c.x), abs(q.y - c.y)) < 0.9) o = vec4(brasa(1.0 - s * 0.7), 1.0);
            }
        }
    } else {
        // ───── el núcleo al aire ─────
        vec2 e = q - vec2(-10.0, 0.0);
        float l = length(e);
        float R = 9.4 + 0.9 * sin(t * 8.0);
        // lo que quedó del collar: dientes rotos
        float an = atan(e.y, e.x);
        float jag = 12.5 + 3.5 * hash(vec2(floor(an * 3.2), 4.0));
        if (l < jag && l > R - 1.0) o = vec4(l > jag - 1.2 ? steel(0.0) : steel(tint(2.6 - 0.16 * e.y, ip)), 1.0);
        if (l < R) {
            float z = sqrt(1.0 - l * l / (R * R));
            float sw = soft(vec2(an * 1.6 + l * 0.22 - t * 1.6, l * 0.4 - t * 2.6));
            float k = 0.30 + 0.52 * z + (sw - 0.5) * 0.55;
            vec3 c = brasa(k);
            if (sw > 0.66 && z > 0.25) c = h3(255., 84., 128.);
            if (l > R - 1.0) c = h3(96., 14., 40.);
            // rayos que se escapan
            o = vec4(mix(c, vec3(1.0), 0.6 * p2.y), 1.0);
        }
        for (int i = 0; i < 3; i++) {
            float a = 2.1 * float(i) + floor(t * 9.0) * 1.7;
            vec2 v = rot(e, -a);
            float w = 1.7 * (soft(vec2(v.x * 0.5, floor(t * 18.0) + float(i) * 9.0)) - 0.5) * 3.2;
            if (v.x > R - 1.0 && v.x < R + 8.0 && abs(v.y - w) < 0.6) o = vec4(h3(255., 226., 190.), 1.0);
        }
    }

    // ───── torretas ─────
    for (int i = 4; i < 6; i++) {
        vec4 b = pts[i];
        if (b.z <= 0.0) continue;
        vec2 e = q - b.xy;
        vec2 dir = vec2(cos(p0.x), sin(p0.x));
        for (int j = 0; j < 2; j++) {
            vec2 off = vec2(-dir.y, dir.x) * (j == 0 ? -1.7 : 1.7);
            limb(e, off + dir * 3.0, off + dir * 11.0, 1.7, 1.4, d, n, st);
            if (d < 0.0) o = vec4(d > -0.8 ? steel(0.0) : steel(tint(tone(n, 0.0, ip) + (st.x > 0.82 ? 1.5 : 0.0), ip)), 1.0);
        }
        float l = length(e);
        if (l < 6.2) {
            vec3 m = normalize(vec3(e / 6.2, sqrt(max(0.02, 1.0 - dot(e, e) / 38.5))));
            float k = tone(m, 0.0, ip);
            vec3 c = rust(tint(k + 0.7, ip));
            if (abs(l - 4.4) < 0.5) c = steel(tint(k - 0.6, ip));
            if (length(e - dir * 1.4) < 2.2) c = h3(255., 74., 60.);
            if (length(e - dir * 1.8 + 0.4) < 1.0) c = h3(255., 220., 190.);
            if (l > 6.2 - px) c = steel(0.0);
            o = vec4(mix(c, vec3(1.0), 0.65 * b.w), 1.0);
        }
    }

    if (o.a < 0.5) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
