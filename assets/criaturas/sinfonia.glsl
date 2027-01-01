// La Sinfonía: lo que suena en cada punto cuando varias voces cantan a la vez.
//
// Cada voz suelta ondas redondas. Se suman como se suman de verdad: con su fase. Donde quedan juntas,
// la luz quema; donde se cancelan, hay silencio. Lo que se ve es exactamente lo que quema.
//
// p0: número de onda, por dónde van las crestas, qué tan fuerte suena 0..1, desde dónde quema
// p1: cuántas voces, aviso 0..1, giro de color, 1 si es la última
// pts i: voz (x, y, qué tanto canta 0..1, fase)
// de la violeta a la dorada: todo lo que quema es tibio, y casi nunca blanco
vec3 calor(float h, float k) {
    vec3 a = h < 0.33 ? mix(h3(138., 26., 196.), h3(238., 30., 138.), h * 3.0)
        : h < 0.66 ? mix(h3(238., 30., 138.), h3(255., 92., 52.), (h - 0.33) * 3.0)
        : mix(h3(255., 92., 52.), h3(138., 26., 196.), (h - 0.66) * 3.0);
    return k < 0.30 ? a * 0.30 : k < 0.46 ? a * 0.46 : k < 0.62 ? a * 0.64 : k < 0.80 ? a * 0.84
        : k < 0.94 ? mix(a, h3(255., 196., 120.), 0.34) : mix(a, h3(255., 232., 178.), 0.80);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    vec2 s = vec2(0.0);
    vec2 sx = vec2(0.0);
    vec2 sy = vec2(0.0);
    float all = 0.0;
    float near = 1e4;
    for (int i = 0; i < 5; i++) {
        if (float(i) >= p1.x) break;
        vec4 v = pts[i];
        if (v.z < 0.01) continue;
        vec2 o = p - v.xy;
        float d = max(length(o), 0.5);
        float a = p0.x * d + v.w;
        vec2 e = vec2(cos(a), sin(a)) * v.z;
        s += e;
        // hacia dónde crece: con eso la orilla sale pareja
        vec2 g = vec2(-e.y, e.x) * p0.x / d;
        sx += g * o.x;
        sy += g * o.y;
        all += v.z;
        near = min(near, d);
    }
    if (all < 0.05) discard;
    float e = length(s) / all;
    float ph = atan(s.y, s.x);
    float edge = p0.w;
    float crest = 0.5 + 0.5 * cos(ph - p0.y);
    float b = bayer4(ip) - 0.5;
    float over = e - edge;
    // a cuántos píxeles queda la orilla
    float far = over * all / max(length(vec2(dot(s, sx), dot(s, sy))) / max(length(s), 0.02), 0.002);
    if (p0.z < 0.02) {
        // ── el aviso: por dónde va a quemar, en rayas; los silencios, limpios ──
        float a = p1.y;
        if (abs(far) < 1.3) { gl_FragColor = vec4(h3(140., 246., 255.), (0.45 + 0.45 * a) * step(0.35, fract((p.x - p.y) / 7.0 + time * 1.3))); return; }
        if (over < 0.0) { gl_FragColor = vec4(0.01, 0.04, 0.10, 0.34 * a); return; }
        float ring = smoothstep(0.55, 1.0, crest);
        float h = fract((p.x + p.y) / 8.0 - time * 1.8);
        vec3 c = calor(fract(ph / 6.2832 + p1.z), 0.55);
        float k = (h < 0.30 ? 0.62 : 0.14) + 0.32 * ring;
        gl_FragColor = vec4(c, k * a * (0.45 + 0.55 * smoothstep(0.0, 0.5, over)));
        return;
    }
    float on = p0.z;
    if (over > 0.0) {
        // ── donde se suman: cada ola trae tres crestas, y la de en medio corta ──
        float loud = smoothstep(edge, 1.0, e);
        float fine = 0.5 + 0.5 * cos((ph - p0.y) * 3.0);
        float k = 0.20 + 0.30 * loud + 0.30 * crest * (0.4 + 0.6 * loud) + 0.10 * fine + b * 0.15;
        if (crest > 0.982) k = 0.98;
        else if (fine > 0.93 && crest > 0.35) k += 0.20;
        float h = fract(ph / 6.2832 + p1.z + 0.12 * sin(near / 70.0 - time * 1.6));
        vec3 c = calor(h, k);
        if (far < 2.2) c = mix(h3(255., 120., 200.), h3(255., 226., 244.), 0.5 + 0.5 * crest);
        gl_FragColor = vec4(c, on * 0.95);
        return;
    }
    // ── donde se callan: agua honda, y las mismas ondas, sin fuerza ──
    vec3 c = mix(h3(4., 8., 30.), h3(8., 26., 62.), 0.5 + 0.5 * sin(near / 46.0 - time * 1.2));
    float thin = step(0.955, crest);
    c = mix(c, h3(38., 128., 170.), thin * 0.75);
    vec2 g = floor(p / 15.0);
    vec2 f = fract(p / 15.0) * 15.0 - 2.0 - 11.0 * vec2(hash(g + 3.0), hash(g + 8.0));
    float tw = 0.5 + 0.5 * sin(time * 3.0 + hash(g) * 40.0);
    if (hash(g + 21.0) > 0.66 && abs(f.x) + abs(f.y) < 1.2) c = mix(c, h3(150., 255., 240.), tw);
    if (far > -2.0) c = h3(70., 214., 240.);
    gl_FragColor = vec4(c, on * 0.86);
}
