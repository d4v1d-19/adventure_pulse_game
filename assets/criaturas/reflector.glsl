// El reflector del Prisma: un abanico de luz de lado a lado de la pantalla, con la sombra que deja
// cada muro. Lo que se ve es exactamente lo que quema.
//
// p0: fuente (x, y), medio ángulo del abanico, encendido 0..1
// p1: matiz (menor que 0: los siete colores), cuántos muros, aviso 0..1 (todavía no quema), giro
// p2: radio del resplandor alrededor de la fuente, giro del abanico, 1 si es la tuya
// pts[2i]: muro (x, y, medio ancho, medio alto); pts[2i+1]: matiz, presencia 0..1, deja pasar 0..1
vec3 spec(float h) {
    vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    c = c * c * (3.0 - 2.0 * c);
    return mix(c, vec3(dot(c, vec3(0.30, 0.59, 0.11))), 0.08);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    // p2.y: cuánto se gira el abanico (0 apunta a la izquierda, como el del Prisma)
    vec2 v = rot(p - p0.xy, p2.y);
    float r = length(v);
    float ang = atan(v.y, -v.x);
    float A = p0.z;
    float on = p0.w;
    bool inside = abs(ang) < A || r < p2.x;
    // ── sombras ──
    float shade = 0.0;
    float rim = 99.0;
    float pass = 0.0;
    float phue = 0.0;
    float gone = 0.0;
    for (int i = 0; i < 7; i++) {
        if (float(i) >= p1.y) break;
        vec4 w = pts[2 * i];
        vec4 g = pts[2 * i + 1];
        if (g.y < 0.05) continue;
        // la luz se abre al pasar: por delante, una proa redonda; por detrás, un pasillo
        vec2 u = w.xy - p0.xy;
        float L = max(length(u), 1.0);
        u /= L;
        vec2 e = p - w.xy;
        float a1 = dot(e, u);
        float c1 = u.x * e.y - u.y * e.x;
        float s = a1 > 0.0 ? abs(c1) - w.w * (1.0 + a1 / L) : length(vec2(a1 * 2.2, c1)) - w.w;
        if (a1 < 0.0) s /= 1.7;
        if (s < 0.0) {
            if (g.z > 0.5) { pass = 1.0; phue = g.x; }
            else { shade = 1.0; gone = max(gone, 1.0 - g.y); }
        }
        if (g.z < 0.5 && s > -0.5) rim = min(rim, s + 0.5);
    }
    float b = bayer4(ip) - 0.5;
    // ── el aviso: por dónde va a pasar y dónde habrá sombra ──
    if (p1.z > 0.0) {
        float a = p1.z;
        if (abs(ang) >= A) discard;
        vec3 w = p1.x < 0.0 ? spec(ang / 2.4 + 0.5) : spec(p1.x);
        if (rim < 0.8) { gl_FragColor = vec4(mix(vec3(0.55, 1.0, 1.0), vec3(1.0), 0.4), 0.35 + 0.55 * a); return; }
        if (shade > 0.5) {
            // aquí no llega: limpio y un poco más oscuro
            gl_FragColor = vec4(0.02, 0.05, 0.12, 0.30 * a + 0.05);
            return;
        }
        float h = fract((p.x + p.y) / 9.0 - t * 1.6);
        float far = 0.5 + 0.5 * sin(r / 26.0 + t * (6.0 + 8.0 * a));
        if (h > 0.24 + 0.10 * far) discard;
        gl_FragColor = vec4(w, (0.10 + 0.32 * a) * (0.55 + 0.45 * far));
        return;
    }
    if (!inside) discard;
    // ── la luz ──
    float band = ang / (p2.z > 0.5 ? 2.5 * A : 2.45) + 0.5 + p1.w;
    float hue = p1.x < 0.0 ? band * 1.25 + 0.012 * sin(r / 30.0 - t * 5.0) : p1.x + 0.045 * sin(band * 26.0 + t);
    // siete franjas con su orilla, no un degradado
    float cut = band * 8.75;
    if (p1.x < 0.0) hue = (floor(cut) + 0.5 + 0.55 * (smoothstep(0.30, 0.70, fract(cut)) - 0.5)) / 7.0;
    vec3 col = spec(hue);
    // hilos que corren hacia afuera
    float s1 = soft(vec2(ang * 34.0, r / 150.0 - t * 2.2));
    float s2 = soft(vec2(ang * 96.0 + 40.0, r / 210.0 - t * 3.6));
    float wave = 0.5 + 0.5 * sin(r / 21.0 - t * 15.0 + 2.0 * s1);
    float k = 0.40 + 0.34 * s1 + 0.26 * s2 + 0.08 * wave + 0.50 * exp(-r / 64.0) - 0.12 * smoothstep(0.35, 0.5, abs(fract(cut) - 0.5)) * step(p1.x, 0.0) + b * 0.10;
    vec3 c = k > 1.02 ? vec3(1.0) : k > 0.88 ? mix(col, vec3(1.0), 0.50) * 0.94 : k > 0.70 ? mix(col, vec3(1.0), 0.16) * 0.88 : k > 0.52 ? col * 0.80 : col * 0.58 + vec3(0.02, 0.0, 0.06);
    // p2.z: es la tuya, y deja ver lo que se está quemando
    float a = on * (0.80 + 0.16 * step(0.68, k)) * (1.0 - 0.30 * p2.z);
    // la orilla del abanico
    float edge = (A - abs(ang)) * r;
    if (edge < 2.2 && r > p2.x) { c = mix(col, vec3(1.0), 0.75); a = on; }
    if (shade > 0.5) {
        // adentro de la sombra: azul hondo, polvo que brilla, y si el muro se acaba se cuela la luz
        float m = soft(vec2(p.x / 26.0 + t * 0.8, p.y / 15.0 - t * 0.3));
        c = vec3(0.020, 0.030, 0.085) + col * (0.045 + 0.09 * m);
        a = on * 0.74;
        vec2 g = floor(p / 13.0 + vec2(t * 1.1, 0.0));
        vec2 f = fract(p / 13.0 + vec2(t * 1.1, 0.0)) * 13.0 - 2.0 - 9.0 * vec2(hash(g), hash(g + 9.0));
        if (hash(g + 21.0) > 0.70 && abs(f.x) + abs(f.y) < 1.0) { c = mix(col, vec3(1.0), 0.5); }
        float leak = soft(vec2(ang * 70.0, t * 1.5));
        if (gone > 0.45 && leak > 1.35 - 0.75 * gone) { c = col * 0.8; a = on * 0.6; }
    } else if (pass > 0.5) {
        // vidrio del mismo color: la luz sigue de largo, más pareja
        c = mix(spec(phue), vec3(1.0), 0.18 + 0.20 * step(0.55, s1));
        a = on * 0.90;
    }
    // la luz se amontona donde choca y se dobla: un borde blanco que tiembla
    if (shade < 0.5) {
        float wob = 1.6 * soft(vec2(r / 17.0 - t * 14.0, 3.0 + floor(rim * 0.2)));
        float q = rim - wob;
        if (q < 2.4) { c = vec3(1.0); a = on; }
        else if (q < 5.0) { c = mix(col, vec3(1.0), 0.60); a = on; }
        else if (q < 9.0) { c = mix(c, mix(col, vec3(1.0), 0.40), 0.55); }
    }
    gl_FragColor = vec4(c, a);
}
