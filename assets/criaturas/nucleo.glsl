// El Núcleo de la Estación Abandonada: un ojo de máquina dentro de tres anillos de blindaje.
//
// p0: hacia dónde mira (x, y), alarma 0..1, escala
// p1: golpe al ojo 0..1, vida del ojo 0..1, abertura del iris 0..1, destello general
// p2: giro de cada anillo (de adentro hacia afuera) y giro del armazón
// pts 0..10: vida de cada pieza (0..1, más 2 si le acaban de pegar): 10, 14 y 18 piezas seguidas
vec3 cian(float k) { return k > 0.86 ? h3(240., 255., 255.) : k > 0.64 ? h3(140., 246., 255.) : k > 0.42 ? h3(48., 196., 236.) : k > 0.22 ? h3(22., 108., 178.) : h3(14., 42., 92.); }
vec3 rojo(float k) { return k > 0.86 ? h3(255., 246., 224.) : k > 0.64 ? h3(255., 186., 130.) : k > 0.42 ? h3(255., 82., 82.) : k > 0.22 ? h3(196., 24., 66.) : h3(84., 8., 44.); }
vec3 luz(float k) { return mix(cian(k), rojo(k), p0.z); }

float pieza(float id) {
    float c = floor(id / 4.0);
    float m = id - c * 4.0;
    for (int i = 0; i < 11; i++) {
        if (abs(float(i) - c) < 0.5) {
            vec4 v = pts[i];
            return m < 0.5 ? v.x : m < 1.5 ? v.y : m < 2.5 ? v.z : v.w;
        }
    }
    return 0.0;
}

void main() {
    vec2 ip = floor(uv * size);
    float K = p0.w;
    vec2 q = (ip + 0.5 - org) / K;
    float px = 1.0 / K;
    float t = time;
    float l = length(q);
    float an = atan(q.y, q.x);
    vec4 o = vec4(0.0);

    // ───── el armazón, atrás: tres garras y sus vigas ─────
    {
        float a = mod(an - p2.w + 0.55, 2.0944) - 1.0472;
        float w = a * l;
        // vigas
        if (abs(w) < 2.6 && l > 12.0 && l < 52.0) {
            float k = 2.0 - 0.7 * w + (mod(floor(l), 7.0) < 1.0 ? -1.2 : 0.0);
            vec3 c = steel(tint(k * 0.72, ip));
            if (abs(abs(w) - 2.6) < px) c = steel(0.0);
            else if (abs(w) < 0.7 && mod(floor(l * 0.5 - t * 9.0), 9.0) < 2.0) c = luz(0.5);
            o = vec4(c, 1.0);
        }
        // garras
        float r = 53.5 + 3.2 * smoothstep(0.62, 0.2, abs(a));
        float h = 4.4 - 2.4 * smoothstep(0.30, 0.70, abs(a));
        float d = abs(l - r) - h;
        if (abs(a) < 0.72 && d < 0.0) {
            vec2 rad = q / l;
            float k = 2.7 + (l - r) / h * dot(rad, vec2(-0.5, -0.85)) * 2.2 + dot(rad, vec2(-0.4, -0.7)) * 0.9;
            vec3 c = steel(tint(k * 0.86, ip));
            float s = a * r;
            if (abs(mod(s + 40.0, 9.0) - 4.5) < 0.6) c = steel(tint(k * 0.86 - 1.6, ip));
            if (abs(a) < 0.16 && l < r) c = mod(floor(s * 0.6 + 20.0), 2.0) < 1.0 ? h3(236., 178., 62.) : steel(0.0);
            // luces de posición
            if (length(vec2(abs(s) - 21.0, l - r)) < 1.5) c = fract(t * 1.2 + (a > 0.0 ? 0.5 : 0.0)) < 0.3 ? rojo(0.9) : rojo(0.25);
            if (d > -px || abs(a) > 0.72 - 0.02) c = steel(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── el campo: hilos de luz del ojo a los anillos ─────
    if (l > 11.0 && l < 47.0 && o.a < 0.5) {
        float ray = abs(fract(an / 6.2832 * 12.0 + t * 0.05) - 0.5);
        float wave = fract(l / 11.0 - t * 1.1);
        float k = 0.0;
        if (ray > 0.485) k = 0.22 + 0.25 * step(wave, 0.3);
        if (wave < 0.10) k = max(k, 0.20 * (1.0 - l / 47.0) + 0.08);
        if (k > 0.0) o = vec4(luz(0.55), k);
    }

    // ───── los tres anillos ─────
    for (int i = 0; i < 3; i++) {
        float R = i == 0 ? 22.0 : i == 1 ? 33.0 : 44.0;
        float N = i == 0 ? 10.0 : i == 1 ? 14.0 : 18.0;
        float base = i == 0 ? 0.0 : i == 1 ? 10.0 : 24.0;
        float spin = i == 0 ? p2.x : i == 1 ? p2.y : p2.z;
        float w = l - R;
        if (abs(w) > 4.4) continue;
        float a = mod(an - spin, 6.2832) / 6.2832 * N;
        float id = min(floor(a), N - 1.0);
        float f = a - id;
        float v = pieza(base + id);
        float hit = step(2.0, v);
        v -= 2.0 * hit;
        if (v <= 0.0) {
            // el riel desnudo, con corriente
            if (abs(w) < 0.9) {
                float m = mod(a * 3.0 + t * 6.0, 6.0);
                o = vec4(m < 0.9 ? luz(0.75) : steel(abs(w) < 0.4 ? 2.0 : 0.0), 1.0);
            }
            continue;
        }
        float side = min(f, 1.0 - f) * 6.2832 / N * R;
        float d = max(abs(w) - 3.7, 0.95 - side);
        // esquinas cortadas
        d = max(d, abs(w) - 3.7 + max(0.0, 2.4 - side) * 0.8);
        if (d > 0.0) continue;
        vec2 rad = q / l;
        float lit = dot(rad, vec2(-0.50, -0.80));
        float k = 2.9 + lit * 1.3 + (w / 3.7) * lit * 1.6 + (w > 2.2 ? 0.5 : 0.0);
        vec3 c = steel(tint(k, ip));
        // cada anillo con su pintura
        if (i == 1 && abs(w + 0.2) < 1.3) c = mix(c, h3(70., 84., 150.), 0.45);
        if (i == 2 && mod(id, 3.0) < 1.0 && abs(w + 0.4) < 1.7) c = mod(floor((f * 6.2832 / N * R - w) * 0.7 + 20.0), 2.0) < 1.0 ? h3(232., 172., 60.) : steel(1.0);
        // tornillos y junta
        if (abs(side - 2.6) < 0.75 && abs(w + 1.8) < 0.75) c = steel(tint(k + 1.8, ip));
        if (abs(f - 0.5) * 6.2832 / N * R < 0.45 && w < 1.0) c = steel(tint(k - 1.7, ip));
        // el filo de luz: baja con el daño y al final se pone rojo
        if (w > 1.5 && w < 2.8 && side > 2.0) {
            float on = 0.62 + 0.25 * sin(t * 5.0 - id * 0.8 + float(i));
            c = v < 0.45 ? (fract(t * 7.0 + id * 0.3) < 0.6 ? rojo(0.7) : rojo(0.2)) : luz(on);
        }
        if (v < 0.6) {
            float cr = abs(w - 1.8 * sin(f * 17.0 + id * 3.0));
            if (cr < 0.42) c = steel(0.0);
        }
        if (d > -px) c = steel(0.0);
        o = vec4(mix(c, vec3(1.0), 0.7 * hit), 1.0);
    }

    // ───── el ojo ─────
    if (l < 14.6) {
        float th = fract(an / 6.2832 * 14.0 + t * 0.10);
        float edge = 13.2 + (th < 0.5 ? 1.2 : 0.0);
        if (l < edge) {
            vec2 rad = q / max(l, 0.1);
            float k = 3.0 + dot(rad, vec2(-0.5, -0.8)) * 2.6 * (l > 12.0 ? 1.0 : -0.9);
            vec3 c = steel(tint(k, ip));
            if (l > edge - px) c = steel(0.0);
            float R = 11.0;
            if (l < R) {
                float z = sqrt(1.0 - l * l / (R * R));
                vec2 c0 = p0.xy * 2.9;
                vec2 e = q - c0;
                float r = length(e);
                // esfera de vidrio oscuro
                float dark = 1.0 + 1.4 * z + dot(rad, vec2(-0.4, -0.7)) * 0.8;
                c = pick(tint(dark, ip), h3(6.,8.,18.), h3(12.,18.,36.), h3(22.,32.,60.), h3(38.,56.,92.), h3(64.,90.,132.), h3(110.,140.,180.), h3(200.,220.,240.));
                // circuitos
                float seg = fract(atan(e.y, e.x) / 6.2832 * 24.0 + t * 0.04);
                if (r > 7.4 && seg < 0.16 && r < 10.0) c = luz(0.34);
                if (r < 7.3) {
                    float ia = atan(e.y, e.x);
                    float fib = soft(vec2(ia * 5.0 + 20.0, r * 0.7 - t * 1.4));
                    float g = 1.06 - r / 7.3 * 0.72 + (fib - 0.5) * 0.55;
                    c = luz(g);
                    if (r > 6.5) c = luz(0.12);
                    // hojas del iris
                    float ap = 1.6 + 4.6 * p1.z;
                    for (int i = 0; i < 6; i++) {
                        float ba = float(i) * 1.0472 + 1.2 * p1.z + 0.3;
                        vec2 bd = vec2(cos(ba), sin(ba));
                        float off = dot(e, bd);
                        if (off > ap) {
                            c = steel(tint(3.0 + 1.6 * dot(bd, vec2(-0.5, -0.75)), ip));
                            if (off - ap < 0.55) c = steel(6.0);
                        }
                    }
                    if (r < 1.7) c = h3(4., 4., 14.);
                    if (r > 7.3 - px) c = steel(0.0);
                }
                if (length(q - vec2(-4.4, -5.0)) < 1.7) c = vec3(1.0);
                if (length(q - vec2(-6.2, -2.3)) < 0.8) c = h3(200., 226., 246.);
                if (l > R - px) c = steel(0.0);
                // roto: rajas en el vidrio
                if (p1.y < 0.5) {
                    float cr = abs(q.y - 0.5 * q.x - 3.0 * sin(q.x * 0.8) * 0.6);
                    if (cr < 0.4 && l > 3.0) c = vec3(0.9, 0.96, 1.0);
                }
            }
            o = vec4(mix(c, vec3(1.0), 0.6 * p1.x), 1.0);
        }
    }
    if (o.a < 0.02) discard;
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.w), o.a);
}
