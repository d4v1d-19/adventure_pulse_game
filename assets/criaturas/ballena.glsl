// La ballena de Talasa, vista desde arriba. Nada hacia la derecha.
//
// p0: qué tan afuera está (0 = sombra bajo el agua, 1 = afuera), boca 0..1, enojo 0..1, media longitud
// p1: golpe 0..1, soplido 0..1
vec3 azul(float i) { return pick(i, h3(8.,13.,34.), h3(15.,27.,60.), h3(24.,45.,88.), h3(37.,68.,120.), h3(66.,106.,158.), h3(120.,166.,202.), h3(212.,238.,246.)); }
vec3 vivo(float k) { return mix(k > 0.8 ? h3(236., 255., 250.) : k > 0.5 ? h3(110., 244., 240.) : k > 0.25 ? h3(40., 160., 214.) : h3(28., 78., 150.),
                                k > 0.8 ? h3(255., 244., 220.) : k > 0.5 ? h3(255., 130., 96.) : k > 0.25 ? h3(214., 40., 62.) : h3(110., 14., 48.), p0.z); }

float lomo(float u, float t) {
    float b = (1.0 - u) * 0.5;
    return sin(t * 1.5) * 9.0 * b * b + 5.0 * sin(t * 1.5 - (1.0 - u) * 1.6) * b;
}
float ancho(float u) {
    float head = sqrt(max(0.0, 1.0 - pow(clamp((u - 0.30) / 0.70, 0.0, 1.0), 2.4)));
    float tail = pow(clamp((u + 1.02) / 1.3, 0.0, 1.0), 0.75);
    return 27.0 * head * tail + 2.0 * clamp((1.0 - u) * 9.0, 0.0, 1.0);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float L = p0.w;
    float up = p0.x;
    float m = p0.y;
    float u = clamp(p.x / L, -1.0, 1.0);
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    // distancia aproximada a todo el cuerpo, para la espuma
    float near = 1e3;
    float ay;

    // ───── la cola, que bate ─────
    {
        vec2 e = p - vec2(-0.98 * L, lomo(-0.98, t));
        float beat = 0.72 + 0.28 * cos(t * 1.5 - 3.0);
        ay = abs(e.y);
        float w = 37.0;
        float a = ay / w;
        float front = 9.0 - 25.0 * beat * pow(a, 0.8) - 6.0 * a * a;
        float back = -13.0 * beat - 9.0 * beat * sin(a * 3.0) - 5.0 * beat * a * a + 5.0 * exp(-ay * 0.35);
        float in1 = max(max(e.x - front, back - e.x), ay - w);
        near = min(near, in1);
        if (in1 < 0.0) {
            float f = (e.x - back) / max(front - back, 1.0);
            float k = 1.5 + 1.8 * f - 0.045 * e.y + 0.8 * beat;
            vec3 c = azul(tint(k, ip));
            // nervaduras
            if (abs(fract(a * 6.0 + f * 0.5) - 0.5) < 0.07) c = azul(tint(k - 1.0, ip));
            if (in1 > -1.1) c = f > 0.6 ? azul(5.0) : azul(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── aletas ─────
    for (int i = 0; i < 2; i++) {
        float s = i == 0 ? -1.0 : 1.0;
        vec2 a = vec2(0.42 * L, lomo(0.42, t) + s * ancho(0.42) * 0.72);
        float row = 0.25 * sin(t * 1.1 + s);
        vec2 dir = rot(normalize(vec2(-0.62, s * 0.78)), row * s);
        vec2 mid = a + dir * 27.0;
        vec2 tip = mid + rot(dir, -s * 0.42) * 25.0;
        limb(p, a, mid, 9.5, 8.0, d, n, st);
        limb(p, mid, tip, 8.0, 2.0, d2, n2, s2);
        ao = 0.0;
        join(d, n, ao, d2, n2, 3.0);
        near = min(near, d);
        if (d < 0.0) {
            float k = tone(vec3(n.xy * 0.75, n.z), 0.0, ip) * 0.86;
            vec3 c = azul(tint(k, ip));
            // el borde de adelante, con nudos blancos
            float q = d < d2 + 0.01 ? st.x : 1.0 + s2.x;
            if (dot(n.xy, vec2(0.9, 0.0)) > 0.35 && fract(q * 5.0) < 0.35) c = azul(6.0);
            if (d > -1.1) c = azul(0.0);
            o = vec4(c, 1.0);
        }
    }

    // ───── la boca abierta: se traga el cardumen ─────
    if (m > 0.18) {
        vec2 h = p - vec2(0.70 * L, lomo(0.8, t));
        float open = 9.0 + 19.0 * m;
        float reach = 0.30 * L + 15.0 * m;
        float v = h.y / (open * (0.72 + 0.28 * clamp(h.x / reach, 0.0, 1.0)));
        if (h.x > -4.0 && h.x < reach * sqrt(max(0.0, 1.0 - v * v * 0.8)) && abs(v) < 1.0) {
            float k = 1.0 - h.x / reach;
            vec3 c = k > 0.62 ? h3(38., 6., 30.) : k > 0.36 ? h3(92., 20., 52.) : h3(156., 48., 72.);
            // las barbas
            if (abs(v) > 0.60 && mod(floor(h.x), 3.0) < 2.0) c = abs(v) > 0.8 ? h3(226., 214., 190.) : h3(176., 156., 140.);
            o = vec4(c, 1.0);
            near = min(near, -2.0);
        }
        for (int i = 0; i < 2; i++) {
            float s = i == 0 ? -1.0 : 1.0;
            vec2 a = vec2(-8.0, s * 15.0);
            vec2 b = vec2(reach * 0.34, s * open * 0.98);
            vec2 c0 = vec2(reach * 0.74, s * open * 0.86);
            vec2 e = vec2(reach + 3.0, s * open * 0.34);
            limb(h, a, b, 8.6, 6.8, d, n, st);
            limb(h, b, c0, 6.8, 5.4, d2, n2, s2);
            ao = 0.0;
            join(d, n, ao, d2, n2, 4.0);
            limb(h, c0, e, 5.4, 3.0, d2, n2, s2);
            join(d, n, ao, d2, n2, 4.0);
            near = min(near, d);
            if (d < 0.0) {
                float k = tone(n, 0.0, ip);
                vec3 c = azul(tint(k, ip));
                if (dot(n.xy, vec2(0.0, -s)) > 0.5) c = h3(214., 206., 196.);
                if (d > -1.1) c = azul(0.0);
                o = vec4(c, 1.0);
            }
        }
    }

    // ───── el cuerpo ─────
    float cut = m > 0.18 ? 0.84 - 0.09 * m : 1.0;
    float y0 = lomo(u, t);
    float w = ancho(u);
    float v = (p.y - y0) / w;
    float body = max(abs(p.y - y0) - w, max(p.x - L * cut, -L - p.x));
    near = min(near, body);
    if (body < 0.0) {
        n = normalize(vec3(u > 0.6 ? (u - 0.6) * 1.6 : (u + 0.2) * 0.22, v, sqrt(max(0.03, 1.0 - v * v))));
        float k = tone(n, 0.0, ip);
        // luz del agua que resbala por el lomo
        vec2 q = vec2(p.x, p.y - y0);
        float ca = abs(soft(q * 0.075 + vec2(t * 0.5, 0.0)) - soft(q * 0.075 + vec2(17.0 - t * 0.4, 9.0)));
        if (ca < 0.055 && abs(v) < 0.82) k += 1.2;
        float o1 = soft(q * vec2(0.05, 0.12) + 40.0);
        vec3 c = azul(tint(k * 0.90 + (o1 - 0.5) * 1.2, ip));
        // quilla y pliegues
        if (abs(v) < 0.055 && u < 0.35) c = azul(tint(k + 0.9, ip));
        if (u > 0.05 && u < 0.86 && abs(abs(v) - 0.80) < 0.045) c = azul(tint(k - 1.3, ip));
        if (u > 0.05 && u < 0.80 && abs(abs(v) - 0.90) < 0.035) c = azul(tint(k - 1.0, ip));
        // cicatrices de otras peleas
        vec2 g = floor(q / vec2(30.0, 12.0));
        vec2 f = q - g * vec2(30.0, 12.0);
        if (hash(g + 3.0) > 0.66 && abs(f.y - 6.0 - (f.x - 12.0) * 0.35 * (hash(g) - 0.5)) < 0.6 && f.x > 4.0 && f.x < 21.0) c = azul(tint(k + 1.7, ip));
        // bálanos en la cabeza y el lomo
        vec2 bg = floor(q / 5.0);
        vec2 bf = q - bg * 5.0 - 1.4 - 2.2 * vec2(hash(bg + 9.0), hash(bg + 4.0));
        float dens = (u > 0.52 ? 0.34 : 0.0) + (abs(u + 0.30) < 0.10 && abs(v) < 0.4 ? 0.30 : 0.0);
        if (hash(bg + 31.0) < dens) {
            float l = length(bf);
            if (l < 1.9) c = l < 0.8 ? azul(1.0) : (bf.y < 0.0 ? h3(236., 232., 214.) : h3(158., 160., 158.));
        }
        // aleta del lomo
        vec2 af = q - vec2(-0.34 * L, 0.0);
        if (abs(af.y) < 2.6 * (1.0 - clamp((af.x + 10.0) / 22.0, 0.0, 1.0)) + 0.4 && af.x > -10.0 && af.x < 12.0) c = af.y < 0.0 ? azul(5.0) : azul(1.0);
        // espiráculos
        vec2 es = vec2(p.x - 0.50 * L, abs(p.y - y0) - 2.6);
        if (length(es / vec2(4.4, 1.6)) < 1.0) c = azul(0.0);
        else if (length(es / vec2(6.0, 2.9)) < 1.0) c = azul(5.0);
        // una hilera de luces a cada lado: late de la cabeza a la cola
        float cell = floor(p.x / 9.0);
        vec2 lf = vec2(p.x - (cell + 0.5) * 9.0, abs(p.y - y0) - w * 0.62);
        if (u < 0.66 && u > -0.86 && length(lf) < 1.9) c = length(lf) < 1.2 ? vivo(0.24 + 0.76 * pow(0.5 + 0.5 * sin(t * 3.4 + cell * 0.55), 2.0)) : azul(1.0);
        // el ojo
        vec2 oj = vec2(p.x - 0.68 * L, abs(p.y - y0) - w * 0.88);
        if (length(oj) < 2.5) c = length(oj) < 1.5 ? mix(h3(255., 240., 190.), h3(255., 60., 40.), p0.z) : azul(0.0);
        if (body > -1.1) c = azul(v < 0.0 ? 1.0 : 0.0);
        o = vec4(c, 1.0);
    }

    o.rgb = mix(o.rgb, vec3(1.0), p1.x * step(0.5, o.a));
    // ───── sombra, agua encima y espuma en la orilla ─────
    if (o.a > 0.5) {
        vec3 deep = h3(4., 14., 40.);
        float veil = 1.0 - up;
        // al salir, el agua le escurre por partes
        float wet = soft(p * 0.16 + vec2(t * 0.7, 3.0));
        float cover = clamp(veil * 1.6 - wet * 0.6, 0.0, 1.0);
        o.rgb = mix(o.rgb, deep, cover);
        o.a = mix(1.0, 0.58, cover);
    } else if (up > 0.02 && near < 7.0 * up) {
        float z = soft(p * 0.42 + vec2(t * 2.0, -t)) * 0.7 + 0.3 * hash(ip);
        float edge = 1.0 - near / (7.0 * up);
        if (z < edge * 0.95) o = vec4(edge > 0.62 ? h3(236., 252., 255.) : h3(134., 214., 244.), 0.92 * up);
        else if (edge > 0.15) o = vec4(h3(6., 22., 60.), 0.40 * up);
    }
    if (o.a < 0.02) discard;
    gl_FragColor = o;
}
