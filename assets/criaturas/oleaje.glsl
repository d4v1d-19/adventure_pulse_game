// El mar de adelante: tapa los pies de los gigantes y se quiebra contra ellos.
//
// p0: alto de la primera ola, marejada (0..1), amanecer (0..1), relámpago (0..1)
// p1: dónde pega la luz de la lava y con qué fuerza (x, fuerza), lo mismo para el vapor (x, fuerza)
// pts: cuerpos metidos en el agua (x, ancho, cuánta agua levantan) y marejadas (x, ancho, -, alto)
vec3 sea(float i, float dawn) {
    vec3 a = pick(i, h3(5., 9., 24.), h3(9., 20., 42.), h3(14., 36., 62.), h3(24., 60., 86.), h3(48., 98., 118.), h3(110., 160., 170.), h3(214., 238., 238.));
    vec3 b = pick(i, h3(36., 30., 70.), h3(62., 48., 98.), h3(102., 70., 122.), h3(158., 100., 134.), h3(222., 146., 134.), h3(250., 200., 158.), h3(255., 244., 220.));
    return mix(a, b, dawn);
}
void main() {
    vec2 ip = floor(uv * size);
    // el cuadro puede empezar más allá: la cuenta va en el mundo
    float wx = ip.x - org.x;
    float t = time;
    float swell = p0.y;
    vec4 o = vec4(0.0);
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        float sp = 9.0 + 13.0 * fi;
        float x = wx + t * sp * (i == 1 || i == 3 ? -0.6 : 1.0) + 90.0 * fi;
        float L = 58.0 + 24.0 * fi;
        // la ola: panza ancha y cresta afilada
        float ph = x / L;
        float hump = pow(0.5 + 0.5 * sin(ph * 6.2832 + 1.6 * soft(vec2(ph * 0.7, fi + t * 0.10))), 1.7) * (0.45 + 0.85 * soft(vec2(ph * 0.61, 7.0 + fi * 3.0 + t * 0.2)));
        float amp = (4.0 + 2.6 * fi) * (0.7 + 0.9 * swell);
        float y0 = p0.x + (size.y - p0.x) * (0.05 + 0.25 * fi) - amp * hump - 1.8 * soft(vec2(x / 9.0, t * 1.4 + fi));
        // contra los cuerpos se levanta
        float push = 0.0;
        float wall = 0.0;
        float face = 0.0;
        for (int j = 0; j < 10; j++) {
            vec4 b = pts[j];
            if (b.y < 1.0) continue;
            if (b.w > 0.0) {
                // una marejada: el frente cae casi derecho, la cresta se rompe y el lomo baja largo
                float sh = 13.0 * (soft(vec2(ip.y / 17.0 - t * 3.0, fi * 5.0)) - 0.5) + 10.0 * fi * (hash(vec2(fi, 3.0)) - 0.35);
                float u = (wx + 0.5 - b.x + sh) / b.y;
                float top = b.w * (1.0 - 0.10 * soft(vec2(wx / 7.0, t * 6.0 + fi * 4.0)) - 0.05 * soft(vec2(wx / 3.0, t * 9.0)));
                float w = top * (u < 0.0 ? 1.0 - smoothstep(0.0, 0.30, -u) : exp(-u * u * (1.5 - 0.22 * fi)));
                if (w > wall) { wall = w; face = 1.0 - smoothstep(0.0, 0.42, abs(u)); }
                continue;
            }
            float u = (wx + 0.5 - b.x) / b.y;
            if (i < 2) push = max(push, b.z * (1.0 - smoothstep(0.75, 1.35, abs(u))));
        }
        y0 -= wall * (i == 0 ? 1.0 : i == 1 ? 0.66 : i == 2 ? 0.34 : 0.14);
        if (i < 2) {
            y0 -= push * (4.0 + 4.0 * soft(vec2(wx / 5.0, t * 5.0 + fi * 9.0))) * (i == 0 ? 1.0 : 0.5);
        }
        float d = ip.y - y0;
        if (d < 0.0) continue;
        float k = 2.7 - 0.36 * fi + 1.5 * hump * exp(-d / 9.0) - d * 0.030;
        k += (soft(vec2(x / 17.0, d / 3.0 - t * 0.8)) - 0.5) * 2.1;
        k += p0.w * 1.2 * hump;
        if (d < 1.1) k = 4.6 + 1.2 * hump;
        // espuma: en la cresta y alrededor de lo que está parado ahí
        float fo = soft(vec2(x / 4.3, d / 1.8 - t * 1.6)) * 0.62 + 0.38 * soft(vec2(x / 1.9, d / 1.1 + t * 2.4));
        float where = hump * exp(-d / (2.6 + 1.6 * fi)) * (0.35 + 0.65 * swell) + min(push, 1.0) * exp(-d / (8.0 + 1.5 * push)) * 1.15;
        if (wall > 4.0) {
            // la cresta es pura espuma, y por la cara bajan vetas
            float veil = soft(vec2(wx / 3.2, d / 21.0 - t * 5.0)) * 0.6 + 0.4 * soft(vec2(wx / 1.6, d / 9.0 - t * 8.0));
            where = max(where, exp(-d / (11.0 + 0.24 * wall * face)) * 1.45 * (i == 0 ? 1.0 : 0.8));
            k = mix(k, 1.4 + 4.2 * veil * exp(-d / (34.0 + 0.6 * wall)) + 1.4 * face * (1.0 - 0.5 * min(d / (wall + 1.0), 1.0)), 0.8 * min(wall / 40.0, 1.0));
        }
        if (fo * 0.62 + where * 0.62 > 0.88) k = fo > 0.55 ? 6.0 : 5.0;
        vec3 c = sea(tint(k, ip), p0.z);
        // reflejos de la lava y del vapor
        float glint = smoothstep(0.50, 0.66, soft(vec2(x / 11.0, d / 2.2 - t * 2.0)));
        float hot = p1.y * exp(-abs(wx - p1.x) / 130.0) * glint * exp(-fi * 0.25);
        float cold = p1.w * exp(-abs(wx - p1.z) / 130.0) * glint * exp(-fi * 0.25);
        c = mix(c, h3(255., 138., 44.), clamp(hot * 0.75, 0.0, 0.85));
        c = mix(c, h3(150., 236., 255.), clamp(cold * 0.60, 0.0, 0.75));
        o = vec4(c, 1.0);
    }
    if (o.a < 0.5) discard;
    gl_FragColor = o;
}
