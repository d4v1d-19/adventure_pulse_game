// El túnel sin fondo, los aros que suben por él y la boca de la Excavadora, de frente.
//
// p0: centro (x, y), avance de la pared (logaritmo), giro
// p1: cuántos lados (menos de 2.5: redondo), radio de la boca, presencia 0..1, locura de los colores 0..1
// p2: giro de los dientes, boca abierta 0..1, 1 si está atascada, luz al fondo 0..1
// pts[2i]: aro (radio, ángulo del hueco, medio ancho, matiz); pts[2i+1]: (otro hueco, medio ancho, ya pasó, -)
const float TAU = 6.2831853;
vec3 spec(float h) {
    vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    return c * c * (3.0 - 2.0 * c);
}
vec3 ocre(float i) { return pick(i, h3(24.,11.,18.), h3(58.,27.,24.), h3(108.,54.,28.), h3(164.,92.,32.), h3(214.,138.,42.), h3(248.,190.,74.), h3(255.,236.,154.)); }
vec3 brasa(float k) { return k > 0.88 ? h3(255., 252., 224.) : k > 0.68 ? h3(255., 222., 110.) : k > 0.46 ? h3(255., 150., 44.) : k > 0.26 ? h3(232., 72., 36.) : k > 0.12 ? h3(148., 26., 36.) : h3(66., 12., 30.); }
float span(float a) { return mod(a + 3.14159265, TAU) - 3.14159265; }
void main() {
    vec2 ip = floor(uv * size);
    vec2 v = ip + 0.5 - org - p0.xy;
    float r = length(v);
    float a = atan(v.y, v.x);
    float R = p1.y;
    float b = bayer4(ip) - 0.5;
    float t = time;
    // la forma: la misma cuenta que `Tunnel::shape`
    float q = r;
    float an = a - p0.w;
    if (p1.x > 2.5) {
        float st = TAU / p1.x;
        float e = mod(an + st * 0.5, st) - st * 0.5;
        q = r * cos(e) / (1.0 + cos(st * 0.5)) * 2.0;
    }
    vec4 o = vec4(0.0);
    // ───── la pared ─────
    if (p1.z > 0.01) {
        float u = log(max(q, 1.0) / 40.0);
        // torcida: entre más hondo, más girada
        float w = (an + u * 0.35 * p1.w) / TAU;
        float rows = 4.0;
        float y = (u - p0.z) * rows;
        float j = floor(y);
        float cols = 12.0;
        float x = w * cols + 0.5 * mod(j, 2.0);
        float i = mod(floor(x), cols);
        vec2 f = vec2(fract(x), y - j);
        float id = hash(vec2(i + 3.0, mod(j, 64.0) + 7.0));
        float deep = clamp((u + 0.1) / 2.3, 0.0, 1.0);
        // roca tallada: cada bloque con su tono, su bisel, sus golpes de cincel y a veces su grieta
        float bw = TAU / cols * q;
        float bh = q * 0.284;
        vec2 m = f * vec2(bw, bh);
        float ex = min(m.x, bw - m.x);
        float ey = min(m.y, bh - m.y);
        float ed = min(ex, ey);
        float k = 1.9 + 1.5 * deep + (id - 0.5) * 1.5;
        vec2 ch = floor(vec2((m.x + m.y * 0.6) / 3.0, m.y / 7.0));
        float chip = hash(ch + id * 57.0);
        if (chip > 0.90) k += 0.9;
        else if (chip < 0.13) k -= 1.1;
        if (ed < 1.3) k = -0.4;
        else if (m.y < 3.2 || m.x < 2.6) k += 1.0;
        else if (bh - m.y < 3.4 || bw - m.x < 2.8) k -= 1.1;
        // la grieta: un rayo que cruza el bloque
        float zig = abs(fract(f.x * 2.5 + id * 3.0) - 0.5) * 2.0;
        float crack = abs(m.y - bh * (0.36 + 0.28 * zig));
        bool split = id < 0.24 && crack < 1.5 && ex > 3.0;
        if (split) k = 0.0;
        vec3 c = rust(clamp(floor(k + b * 0.6 + 0.5), 0.0, 6.0));
        // de la boca sale calor
        float heat = exp(-max(r - R * 1.3, 0.0) / (R * 0.8));
        c += brasa(0.34) * heat * 0.40 * step(1.3, ed);
        // mineral incrustado que late
        vec2 g = (m - vec2(bw, bh) * 0.5) / max(bh * 0.17, 2.0);
        float gem = abs(g.x) + abs(g.y);
        vec3 s = spec(fract(floor((u - p0.z) * 1.3) * 0.17 + 0.02 * t));
        if (split) c = mix(c, brasa(0.42 + 0.3 * sin(y * 2.1 - t * 4.0)), 0.55 + 0.45 * p1.w);
        // cuando va en serio, cada vuelta del túnel trae su color: bloques oscuros y juntas de neón
        float w1 = smoothstep(0.30, 1.0, p1.w);
        float run = 0.5 + 0.5 * sin((u - p0.z) * 14.0 - 1.0);
        float lum = dot(c, vec3(0.35, 0.45, 0.20));
        c = mix(c, s * (0.10 + 1.25 * lum) + c * 0.22, 0.88 * w1);
        if (ed < 2.4) c = mix(c, s * (0.35 + 0.75 * run), 0.85 * w1);
        if (ed < 1.3) c = mix(c, mix(s, vec3(1.0), 0.55 * run), (0.35 + 0.65 * run) * w1);
        if (id > 0.80 && gem < 1.0) {
            vec3 j = mix(mix(h3(255., 170., 60.), s, w1), vec3(1.0), gem < 0.45 ? 0.75 : 0.10);
            c = j * (0.60 + 0.40 * sin(t * 4.0 + id * 50.0));
            if (gem > 0.80) c *= 0.35;
        }
        // al fondo y en las orillas, más oscuro: lo que importa es lo que vuela
        c *= (0.50 + 0.34 * smoothstep(0.0, 0.8, deep)) * (1.0 - 0.34 * smoothstep(0.62, 1.0, deep));
        // la luz de la salida
        c = mix(c, vec3(1.0, 0.97, 0.86), p2.w * smoothstep(R * 5.0 * p2.w + 1.0, R * 0.4, r) * 0.9);
        // entra de la orilla hacia adentro
        float cover = p1.z * 1.35 - bayer4(floor(ip / 2.0)) * 0.35;
        float edge = clamp(r / (0.5 * length(size)), 0.0, 1.0);
        if (cover > 1.0 - edge * 0.9 || p1.z > 0.98) o = vec4(c, 1.0);
        else if (cover > 0.3) o = vec4(c, 0.5);
    }
    // ───── los aros ─────
    for (int n = 0; n < 14; n++) {
        vec4 h = pts[2 * n];
        if (h.x < 1.0) break;
        vec4 g = pts[2 * n + 1];
        float d = abs(q - h.x);
        float wide = h.x * 0.055;
        if (d > wide + h.x * 0.05 + 3.0) continue;
        float s1 = (h.z - abs(span(an - h.y))) * r;
        float s2 = g.y > 0.0 ? (g.y - abs(span(an - g.x))) * r : -999.0;
        float gap = max(s1, s2);
        float dimmed = g.z > 0.5 ? 0.45 : 1.0;
        vec3 s = spec(h.w);
        if (gap > 0.0) {
            // el hueco: flechas que dicen por aquí
            if (gap < 3.0 && d < wide * 1.25) o = vec4(mix(h3(120., 255., 240.), vec3(1.0), 0.4), dimmed);
            else if (d < wide * 0.35 && fract(gap / 9.0 - t * 1.6) < 0.35) o = vec4(h3(90., 240., 230.), 0.75 * dimmed);
            continue;
        }
        float z = (q - h.x) / wide;
        if (abs(z) < 1.0) {
            // neón por fuera, metal por dentro
            float k = 1.0 - abs(z);
            vec3 c = mix(s * 0.35 + 0.02, s, step(0.30, k));
            if (k < 0.16) c = vec3(0.03, 0.0, 0.05);
            else if (k > 0.62) c = mix(s, vec3(1.0), 0.72);
            float stripe = step(0.5, fract(an / TAU * 36.0 + h.x * 0.004));
            if (k > 0.30 && k < 0.56) c *= 0.72 + 0.28 * stripe;
            o = vec4(mix(o.rgb, c, dimmed), 1.0);
        } else {
            // su resplandor
            float gl = exp(-(abs(z) - 1.0) * 3.4) * 0.45 * dimmed;
            o.rgb += s * gl * step(0.5, o.a);
        }
    }
    // ───── la boca, de frente ─────
    if (R > 2.0 && r < R * 1.42) {
        float m = r / R;
        float ta = an * 0.0 + a + p2.x;
        float op = 0.24 + 0.46 * p2.y;
        float jam = p2.z;
        // corona de engranes, por fuera
        float cog = 1.24 + 0.075 * step(0.5, fract((a - p2.x * 0.5) / TAU * 20.0));
        if (m < cog) {
            vec2 n2 = v / max(r, 1.0);
            float k = 3.4 + 2.2 * dot(n2, normalize(vec2(-0.55, -0.83))) * (m > 1.1 ? 1.0 : -1.0);
            vec3 c = steel(clamp(floor(k + b * 0.8 + 0.5), 1.0, 6.0));
            if (m > cog - 0.03) c = steel(0.0);
            // anillo pintado, con rayas de peligro
            if (m < 1.17 && m > 1.03) {
                float st = step(0.5, fract((a - p2.x * 0.5) / TAU * 28.0 + m * 3.0));
                c = mix(h3(28., 16., 20.), ocre(clamp(floor(k + 0.6), 2.0, 6.0)), st);
            }
            if (abs(m - 1.03) < 0.016 || abs(m - 1.175) < 0.014) c = steel(0.0);
            // tornillos
            float bo = fract((a - p2.x * 0.5) / TAU * 10.0) - 0.5;
            vec2 bq = vec2(bo * TAU / 10.0 * r, r - R * 1.205);
            if (length(bq) < R * 0.026) c = steel(5.0);
            o = vec4(c, 1.0);
        }
        if (m < 1.02) {
            // la garganta al rojo
            float ring = 0.16 + 0.50 * smoothstep(op, 1.02, m) + 0.10 * sin(a * 9.0 + t * 6.0) + b * 0.2;
            vec3 c = brasa(clamp(ring + 0.30 * jam, 0.05, 0.95));
            if (m < op) c = vec3(0.02, 0.0, 0.03);
            // dientes: triángulos que apuntan al centro, en dos filas que giran al revés
            for (int f = 0; f < 2; f++) {
                float fi = float(f);
                float N = 13.0 - 3.0 * fi;
                float s = fract((a + (fi < 0.5 ? -p2.x * 1.3 : p2.x)) / TAU * N + 0.5 * fi) - 0.5;
                float top = 0.97 + 0.07 * fi;
                float tip = op - 0.02 + 0.03 * fi;
                float u = (top - m) / max(top - tip, 0.01);
                float half_ = 0.47 * (1.0 - u * u * 0.35 - u * 0.62);
                if (u > 0.0 && u < 1.0 && abs(s) < half_) {
                    float k = 3.9 - s * 6.0 - u * 1.1 + fi * 0.7;
                    c = steel(clamp(floor(k + b * 0.7 + 0.5), 1.0, 6.0));
                    if (half_ - abs(s) < 0.05) c = steel(0.0);
                    else if (abs(s) < 0.03) c = steel(6.0);
                    if (u > 0.70) c = mix(c, brasa(0.50), 0.6);
                }
            }
            o = vec4(c, 1.0);
        }
        if (p2.z > 0.4 && p2.z < 0.6) o.rgb = mix(o.rgb, vec3(1.0), 0.16);
        else if (jam > 0.9 && m < cog) o.rgb = mix(o.rgb, brasa(0.5), 0.16 + 0.14 * sin(t * 9.0));
    }
    if (o.a < 0.02) discard;
    gl_FragColor = o;
}
