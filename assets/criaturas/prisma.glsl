// Cristales tallados: el Prisma, sus pedazos y los muros.
//
// Cada uno es un sólido de caras planas que gira de verdad. Por cada píxel se busca por qué cara
// entra la mirada y por cuál sale; lo de atrás se ve torcido y en otro color, como en un vidrio.
//
// p0: giro (x, y, z) y forma (0 el grande, 1 un pedazo, 2 un muro)
// p1: radio, matiz (0..1), carga 0..1, calor 0..1
// p2: destello 0..1, grietas 0..1, estiramiento a lo alto, vida del muro 0..1 (o presencia)
vec3 spec(float h) {
    // el arcoíris de siete franjas, sin lodos entre una y otra
    vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    c = c * c * (3.0 - 2.0 * c);
    return mix(c, vec3(dot(c, vec3(0.30, 0.59, 0.11))), 0.10);
}
vec3 ice(float i) { return pick(i, h3(10.,12.,38.), h3(22.,36.,84.), h3(34.,72.,140.), h3(58.,122.,196.), h3(104.,178.,232.), h3(170.,224.,250.), h3(240.,252.,255.)); }

mat3 turn(vec3 a) {
    float cx = cos(a.x), sx = sin(a.x), cy = cos(a.y), sy = sin(a.y), cz = cos(a.z), sz = sin(a.z);
    return mat3(cz, sz, 0.0, -sz, cz, 0.0, 0.0, 0.0, 1.0) * mat3(1.0, 0.0, 0.0, 0.0, cx, sx, 0.0, -sx, cx) * mat3(cy, 0.0, -sy, 0.0, 1.0, 0.0, sy, 0.0, cy);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float R = p1.x;
    float kind = p0.w;
    vec2 q = p / R;
    q.y /= p2.z;
    mat3 M = turn(p0.xyz);
    // caras: la mirada entra por la más cercana de las que miran hacia acá y sale por la otra
    float zf = 9.0, zf2 = 9.0, zb = -9.0, zb2 = -9.0;
    float idf = 0.0, idb = 0.0;
    vec3 nf = vec3(0.0, 0.0, 1.0), nb = vec3(0.0, 0.0, -1.0);
    float sides = kind < 0.5 ? 7.0 : kind < 1.5 ? 5.0 : 6.0;
    for (int i = 0; i < 21; i++) {
        float fi = float(i);
        float ring = floor(fi / 7.0);
        float k = fi - ring * 7.0;
        if (k >= sides) continue;
        float a = (k + 0.5 * mod(ring, 2.0)) * 6.28318 / sides;
        vec3 n;
        float h;
        if (kind < 0.5) {
            // corona, cintura y pabellón, como una joya parada de punta
            float e = ring < 0.5 ? 0.74 : ring < 1.5 ? 0.0 : -0.62;
            n = normalize(vec3(cos(a) * (1.0 - abs(e) * 0.42), e, sin(a) * (1.0 - abs(e) * 0.42)));
            h = ring < 0.5 ? 0.80 : ring < 1.5 ? 0.86 : 0.78;
        } else if (kind < 1.5) {
            float e = ring < 0.5 ? 0.86 : ring < 1.5 ? 0.0 : -0.86;
            n = normalize(vec3(cos(a), e, sin(a)));
            h = ring < 0.5 ? 0.66 : ring < 1.5 ? 0.80 : 0.66;
        } else {
            // columna: lados rectos y punta tallada
            float e = ring < 0.5 ? 0.0 : ring < 1.5 ? 0.50 : -0.50;
            n = normalize(vec3(cos(a), e, sin(a)));
            h = ring < 0.5 ? 0.42 + 0.05 * hash(vec2(k, 3.0)) : 0.78 + 0.14 * hash(vec2(k, ring));
        }
        n = M * n;
        if (abs(n.z) < 0.0015) n.z = 0.0015;
        float z = (h - dot(n.xy, q)) / n.z;
        if (n.z > 0.0) {
            if (z < zf) { zf2 = zf; zf = z; nf = n; idf = fi; }
            else if (z < zf2) zf2 = z;
        } else {
            if (z > zb) { zb2 = zb; zb = z; nb = n; idb = fi; }
            else if (z > zb2) zb2 = z;
        }
    }
    float thick = zf - zb;
    if (thick <= 0.0) discard;
    float px = 1.0 / R;
    float charge = p1.z;
    float heat = p1.w;
    vec3 L = normalize(LIT);
    float lam = dot(nf, L);
    float rnd = hash(vec2(idf, 5.0));
    // por fuera: cada cara con un solo tono y un barrido de luz
    float tone1 = 2.35 + 3.3 * lam + 1.5 * (rnd - 0.5) + 1.1 * dot(q, vec2(-0.4, -0.6));
    // por dentro: la cara de atrás, torcida por el vidrio
    vec3 e = nf * 0.42;
    vec2 qi = q - e.xy * (0.30 + 0.25 * min(thick, 1.6));
    float zi = -9.0;
    float idi = 0.0;
    vec3 ni = nb;
    float zi2 = -9.0;
    for (int i = 0; i < 21; i++) {
        float fi = float(i);
        float ring = floor(fi / 7.0);
        float k = fi - ring * 7.0;
        if (k >= sides) continue;
        float a = (k + 0.5 * mod(ring, 2.0)) * 6.28318 / sides;
        float el = kind < 0.5 ? (ring < 0.5 ? 0.74 : ring < 1.5 ? 0.0 : -0.62) : kind < 1.5 ? (ring < 0.5 ? 0.86 : ring < 1.5 ? 0.0 : -0.86) : (ring < 0.5 ? 0.0 : ring < 1.5 ? 0.50 : -0.50);
        vec3 n = M * normalize(vec3(cos(a), el, sin(a)));
        if (n.z > -0.02) continue;
        float z = (0.74 - dot(n.xy, qi)) / n.z;
        if (z > zi) { zi2 = zi; zi = z; ni = n; idi = fi; }
        else if (z > zi2) zi2 = z;
    }
    float back = 1.7 + 3.0 * dot(ni, vec3(0.5, 0.62, -0.6)) + 2.2 * (hash(vec2(idi, 11.0)) - 0.5);
    float k = mix(tone1, back + 0.9, 0.46);
    vec3 c = ice(tint(k, ip));
    // la luz se parte: cada cara tira hacia un color
    // (los muros casi no varían: su color tiene que leerse de un vistazo)
    float vary = kind > 1.5 ? 0.22 : 1.0;
    float hue = p1.y + vary * (0.16 * nf.x + 0.12 * nf.y + 0.20 * (hash(vec2(idi, 23.0)) - (kind > 1.5 ? 0.5 : 0.0))) + 0.05 * t * (kind < 0.5 ? 1.0 : 0.0);
    vec3 sp = spec(hue);
    float lum = dot(c, vec3(0.30, 0.59, 0.11));
    float col = kind < 0.5 ? 0.42 + 0.30 * charge : kind < 1.5 ? 0.42 : 0.62;
    c = mix(c, sp * (0.12 + 1.25 * lum) + 0.10 * lum, col);
    // las aristas de atrás se adivinan; las de adelante brillan
    if (zi - zi2 < 0.050 + px) c += 0.10 + 0.16 * spec(hue + 0.18);
    // un destello que recorre las caras
    float gl = fract(dot(q, vec2(0.55, 0.40)) + 0.27 * idf - t * 0.23);
    if (gl < 0.055 && lam > -0.25) c += 0.34;
    // el corazón de luz: junta los siete colores antes de soltarlos
    float l = length(q * vec2(1.0, p2.z > 1.0 ? 0.6 : 1.0) - 0.10 * nf.xy);
    c *= kind < 1.5 ? 0.74 + 0.10 * charge : 0.80;
    if (kind < 1.5) {
        float ang = atan(q.y, q.x);
        float pulse = 0.5 + 0.5 * sin(t * (4.0 + 9.0 * charge));
        float core = (0.30 + 0.24 * charge + 0.05 * pulse) * (kind < 0.5 ? 1.0 : 0.8);
        float g = 1.0 - l / core;
        if (g > 0.0) {
            vec3 w = spec(ang / 6.28318 + t * (0.15 + 0.6 * charge) + l * 0.7);
            float s = step(bayer4(ip), g * (1.6 + 1.2 * charge));
            c = mix(c, mix(w * 0.86, vec3(1.0), clamp(g * 1.7 * charge + 0.20 * charge - 0.16, 0.0, 1.0)), s * (0.50 + 0.50 * charge));
        }
        // vetas que van hacia adentro mientras carga
        float vein = fract(ang * 1.114 * 3.0 + 0.4 * soft(vec2(ang * 4.0, l * 6.0 - t * 5.0)));
        if (charge > 0.02 && vein < 0.13 * charge && l > core * 0.7) c = mix(c, spec(ang / 6.28318 * 2.0 - t * 0.5) * 1.1 + 0.15, 0.85);
    }
    float edge = zf2 - zf;
    float ew = (0.004 + 1.45 * px) * (0.45 + 0.75 * abs(nf.z));
    if (edge < ew) c = mix(ice(6.0), mix(sp, vec3(1.0), 0.6), 0.45) * (0.56 + 0.32 * clamp(lam + 0.6, 0.0, 1.0));
    // calor: después del disparo queda al rojo
    if (heat > 0.0) {
        float f = heat * (0.92 - 0.78 * l + 0.60 * (soft(q * 3.4 + vec2(t * 0.7, -t * 1.3)) - 0.5)) + (bayer4(ip) - 0.5) * 0.10;
        vec3 hot = f > 0.86 ? h3(255., 246., 206.) : f > 0.66 ? h3(255., 206., 96.) : f > 0.46 ? h3(255., 134., 50.) : f > 0.26 ? h3(222., 58., 58.) : h3(120., 24., 70.);
        c = mix(c, hot * (0.42 + 0.95 * lum), clamp(heat * 1.3, 0.0, 1.0) * smoothstep(0.02, 0.30, f));
    }
    // grietas
    if (p2.y > 0.0) {
        float cr = abs(soft(q * 3.1 + 40.0) - 0.5) + 0.55 * abs(soft(q * 8.0 + 11.0) - 0.5);
        if (cr < 0.070 * p2.y) c = mix(vec3(1.0), spec(cr * 6.0 + t * 0.3), 0.30);
        else if (cr < 0.110 * p2.y) c *= 0.45;
    }
    // el muro alumbrado: la cara que mira al reflector se funde
    if (kind > 1.5) {
        float melt = charge * smoothstep(-0.10, 0.42, q.x + 0.10 * (soft(vec2(q.y * 9.0, t * 3.0)) - 0.5));
        c = mix(c, mix(sp, vec3(1.0), 0.55), step(bayer4(ip), melt * 1.3) * 0.88);
    }
    // contorno
    if (thick < 0.16 + 2.6 * px && thick < 0.9) c = mix(ice(0.0), sp * 0.25, 0.35);
    gl_FragColor = vec4(mix(c, vec3(1.0), p2.x), 1.0);
}
