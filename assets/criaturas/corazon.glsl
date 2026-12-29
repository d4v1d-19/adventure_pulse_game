// El Corazón del Pulso, de cerca: músculo, acero y la luz que te robó.
//
// p0: latido 0..1, abierto 0..1, daño 0..1, brillo 0..1
// p1: destello 0..1, radio, coraza cerrada 0..1, cuánto se apagó 0..1
// p2: hacia dónde mira (xy), color de lo que está resistiendo (0 nada, 1..7), y qué tan al fondo está (w: 1 = gigante, detrás de todo;
//     negativo = cuánto se ha deshecho)
vec3 meat(float i) { return pick(i, h3(18.,5.,20.), h3(48.,9.,32.), h3(90.,15.,40.), h3(142.,26.,46.), h3(196.,52.,58.), h3(236.,104.,88.), h3(255.,176.,146.)); }
vec3 plateC(float i) { return pick(i, h3(14.,12.,26.), h3(34.,30.,54.), h3(60.,56.,88.), h3(94.,92.,128.), h3(136.,138.,172.), h3(186.,192.,216.), h3(236.,242.,252.)); }
vec3 brass(float i) { return pick(i, h3(34.,16.,26.), h3(78.,38.,30.), h3(128.,72.,34.), h3(182.,116.,44.), h3(226.,168.,72.), h3(250.,216.,130.), h3(255.,246.,208.)); }
vec3 puls(float k) { return k > 0.86 ? h3(240., 255., 255.) : k > 0.64 ? h3(130., 244., 255.) : k > 0.42 ? h3(46., 196., 240.) : k > 0.22 ? h3(24., 112., 196.) : h3(18., 44., 110.); }
vec3 rageC(float k) { return k > 0.86 ? h3(255., 250., 226.) : k > 0.64 ? h3(255., 196., 150.) : k > 0.42 ? h3(255., 92., 98.) : k > 0.22 ? h3(206., 28., 74.) : h3(104., 10., 56.); }

float sil(vec2 p, float R, out float lobe) {
    // corazón de verdad: dos aurículas arriba, el ventrículo que baja en punta hacia la izquierda
    vec2 a = p / R;
    float d1 = length((a - vec2(-0.30, -0.34)) / vec2(0.62, 0.54)) - 1.0;
    float d2 = length((a - vec2(0.36, -0.30)) / vec2(0.58, 0.60)) - 1.0;
    float d3 = length((a - vec2(-0.02, 0.10)) / vec2(0.88, 0.74)) - 1.0;
    float u = clamp((a.y + 0.05) / 1.12, 0.0, 1.0);
    float cx = 0.05 - 0.26 * u * u;
    float w = 0.86 * pow(max(1.0 - u, 0.0), 0.62);
    float d4 = max((abs(a.x - cx) - w) * 0.9, -a.y - 0.1);
    float k = 0.16;
    float h = clamp(0.5 + 0.5 * (d1 - d3) / k, 0.0, 1.0);
    float d = mix(d1, d3, h) - k * h * (1.0 - h);
    h = clamp(0.5 + 0.5 * (d - d2) / k, 0.0, 1.0);
    d = mix(d, d2, h) - k * h * (1.0 - h);
    h = clamp(0.5 + 0.5 * (d - d4) / k, 0.0, 1.0);
    d = mix(d, d4, h) - k * h * (1.0 - h);
    lobe = d2 < d1 ? 1.0 : 0.0;
    return d * R * 0.62;
}

void pipe(vec2 p, vec2 a, vec2 b, vec2 c, float r0, float r1, float kind, float beat, float t, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    limb(p, a, b, r0, mix(r0, r1, 0.5), d, n, st);
    limb(p, b, c, mix(r0, r1, 0.5), r1, d2, n2, s2);
    float u = d < d2 ? st.x * 0.5 : 0.5 + s2.x * 0.5;
    float side = d < d2 ? st.y : s2.y;
    join(d, n, ao, d2, n2, 3.0);
    // la sangre que empuja: un bulto que viaja
    float bulge = 1.8 * exp(-pow((fract(u - t * 0.9) - 0.5) * 7.0, 2.0)) * (0.4 + beat);
    if (d - bulge < 0.0) {
        float k = tone(n, ao, ip);
        vec3 c0 = kind < 0.5 ? meat(tint(k * 0.94, ip)) : plateC(tint(k, ip));
        float ring = fract(u * distance(a, c) / 21.0);
        if (kind > 0.5 && ring < 0.22) c0 = brass(tint(k + 0.5, ip));
        else if (kind < 0.5 && ring < 0.10) c0 = meat(tint(k - 0.9, ip));
        if (abs(side + 0.15) < 0.10 && kind < 0.5) c0 = mix(c0, meat(6.0), 0.5);
        if (d - bulge > -1.05) c0 = meat(0.0);
        o = vec4(c0, 1.0);
    }
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float beat = p0.x;
    float open = p0.y;
    float hurt = p0.z;
    float glow = p0.w;
    float R = p1.y * (1.0 + 0.065 * beat);
    float shell = p1.z;
    float dead = p1.w;
    vec4 o = vec4(0.0);

    // ───── tubos de atrás: se pierden hacia los bordes ─────
    pipe(p, vec2(0.34, -0.62) * R, vec2(0.86, -1.20) * R, vec2(4.2, -1.44) * R, R * 0.22, R * 0.18, 1.0, beat, t, ip, o);
    pipe(p, vec2(0.62, 0.10) * R, vec2(1.22, 0.32) * R, vec2(4.2, 0.12) * R, R * 0.19, R * 0.16, 0.0, beat, t + 0.3, ip, o);
    pipe(p, vec2(0.30, 0.52) * R, vec2(0.82, 1.02) * R, vec2(4.2, 1.30) * R, R * 0.16, R * 0.14, 1.0, beat, t + 0.6, ip, o);
    // la aorta: sale por arriba y da la vuelta
    pipe(p, vec2(0.06, -0.62) * R, vec2(-0.16, -1.22) * R, vec2(0.50, -3.4) * R, R * 0.25, R * 0.21, 0.0, beat, t + 0.15, ip, o);
    pipe(p, vec2(-0.42, -0.66) * R, vec2(-0.66, -1.06) * R, vec2(-0.42, -3.4) * R, R * 0.13, R * 0.11, 1.0, beat, t + 0.45, ip, o);

    float lobe;
    float d = sil(p, R, lobe);
    if (d < 0.0) {
        float e = 1.4;
        float l2;
        vec2 gr = vec2(sil(p + vec2(e, 0.0), R, l2) - sil(p - vec2(e, 0.0), R, l2), sil(p + vec2(0.0, e), R, l2) - sil(p - vec2(0.0, e), R, l2)) / (2.0 * e);
        float dep = clamp(-d / (R * 0.40), 0.0, 1.0);
        vec3 n = normalize(vec3(gr * (1.0 - dep) * 1.25, 0.24 + dep));
        float k = tone(n, 0.0, ip);
        // fibras del músculo: bajan en espiral hacia la punta
        vec2 a = p / R;
        float tw = atan(a.y + 1.5, a.x + 0.15) * 9.0 + a.y * 2.6;
        float fib = soft(vec2(tw * 2.6, a.y * 2.2 + 9.0)) * 0.6 + soft(vec2(tw * 7.0, a.y * 4.0 + 30.0)) * 0.4;
        k += (fib - 0.5) * 2.5;
        vec3 c = meat(tint(k * 0.95 + 0.3 * beat, ip));
        // grasa y tendones en los surcos
        float gro = abs(a.x + 0.05 - 0.30 * a.y + 0.10 * sin(a.y * 7.0));
        if (gro < 0.050 && a.y < 0.60 && a.y > -0.5) c = pick(tint(k + 1.1, ip), h3(60.,30.,40.), h3(110.,66.,58.), h3(160.,110.,80.), h3(204.,158.,110.), h3(234.,200.,146.), h3(250.,228.,186.), h3(255.,248.,222.));
        // venas: por ellas corre lo que te quitó
        float v1 = abs(soft(a * 3.4 + vec2(3.0, 9.0 + 0.8 * soft(a * 7.0))) - 0.5);
        float v2 = abs(soft(a * 6.7 + vec2(23.0, 5.0)) - 0.5);
        float run = 0.40 + 0.60 * soft(vec2(length(a) * 7.0 - t * 3.4, 4.0));
        if ((v1 < 0.030 || (v2 < 0.022 && v1 < 0.16)) && a.y < 0.66) c = mix(mix(meat(1.0), puls(run * (0.55 + 0.45 * beat)), 1.0 - 0.85 * dead), rageC(run), clamp(glow * 0.9, 0.0, 1.0) * (1.0 - dead));
        // grietas del daño
        float cr = abs(soft(a * 4.6 + 51.0) - 0.5) + 0.35 * abs(soft(a * 11.0 + 17.0) - 0.5);
        if (cr < 0.075 * hurt) c = mix(rageC(0.55 + 0.45 * sin(t * 6.0 + a.x * 9.0)), meat(0.0), dead);
        // remaches y placas de bronce que lo mantienen armado
        float pa = atan(a.y - 0.05, a.x);
        float pr = length(a - vec2(0.0, 0.05));
        float seg = fract(pa / 6.2832 * 10.0 + 0.04);
        float bandR = 0.62 + 0.02 * sin(pa * 5.0);
        if (abs(pr - bandR) < 0.060 && seg < 0.80) {
            float u = (pr - bandR) / 0.060;
            c = brass(tint(k * 0.8 + 1.0 - 1.4 * u * sign(a.y + 0.2), ip));
            if (abs(u) > 0.80) c = brass(0.0);
            vec2 rv = vec2((seg - 0.40) * 0.62 * pr * 6.2832 / 10.0 / 0.62, pr - bandR);
            if (length(vec2((seg - 0.12) * 0.4, u * 0.05)) < 0.018 || length(vec2((seg - 0.68) * 0.4, u * 0.05)) < 0.018) c = brass(6.0);
        }
        if (d > -1.15) c = meat(0.0);
        c = mix(c, vec3(dot(c, vec3(0.30, 0.55, 0.15))) * vec3(0.80, 0.78, 0.92), dead * 0.86);
        o = vec4(c, 1.0);

        // ───── la válvula: su ojo ─────
        vec2 q = p - vec2(-0.12, 0.02) * R;
        float l = length(q) / (R * 0.40);
        float an = atan(q.y, q.x);
        if (l < 1.16) {
            // marco de acero con dientes
            float gear = step(0.5, fract(an / 6.2832 * 14.0 + t * 0.06));
            vec3 f = plateC(tint(3.4 - 2.6 * dot(q / (R * 0.46), vec2(0.45, 0.78)) - (l > 1.06 ? 1.0 : 0.0), ip));
            if (l > 1.04 && gear < 0.5) f = plateC(0.0);
            if (l < 1.0) {
                // adentro
                vec2 lk = p2.xy * R * 0.10;
                float r = length(q - lk) / (R * 0.40);
                float ia = atan(q.y - lk.y, q.x - lk.x);
                float swirl = soft(vec2(ia * 5.0 + 20.0 + r * 3.0 - t * 1.2, r * 7.0 - t * 2.0));
                float kk = 1.10 - r * 1.05 + (swirl - 0.5) * 0.60 + 0.24 * beat;
                vec3 core = mix(puls(kk), rageC(kk), clamp(glow, 0.0, 1.0));
                core = mix(core, vec3(0.10, 0.08, 0.14), dead);
                if (r < 0.20 + 0.05 * beat) core = mix(mix(h3(6., 10., 34.), h3(40., 0., 22.), glow), vec3(0.05), dead);
                if (length(q - lk - vec2(-0.10, -0.12) * R) < R * 0.036) core = vec3(1.0) * (1.0 - 0.8 * dead);
                f = core;
                // el iris: ocho hojas de metal que giran al abrir
                float blade = 0.0;
                float ap = open * 0.98;
                for (int i = 0; i < 8; i++) {
                    float ba = float(i) * 0.7854 + 1.35 * open + 0.2;
                    vec2 bd = vec2(cos(ba), sin(ba));
                    float off = dot(q / (R * 0.40), bd);
                    if (off > ap) {
                        float li = 3.0 + 1.9 * dot(bd, vec2(-0.5, -0.75)) + 0.7 * (off - ap);
                        f = plateC(tint(li, ip));
                        if (off - ap < 0.045) f = plateC(6.0);
                        blade = 1.0;
                    }
                }
                if (l > 0.93) f = plateC(0.0);
            }
            f = mix(f, vec3(dot(f, vec3(0.30, 0.55, 0.15))) * 0.8, dead * 0.7);
            o = vec4(f, 1.0);
        }
        // ───── la coraza: escamas que se cierran sobre lo que más usas ─────
        if (shell > 0.01 && l > 1.16) {
            vec2 h = a * 7.6;
            float row = floor(h.y / 0.86);
            float hx = h.x + 0.5 * mod(row, 2.0);
            vec2 id = vec2(floor(hx), row);
            vec2 f = vec2(fract(hx) - 0.5, fract(h.y / 0.86) - 0.5);
            float hex = max(abs(f.x), abs(f.x) * 0.5 + abs(f.y) * 0.80);
            float on = smoothstep(0.0, 0.25, shell * 1.25 - hash(id + 7.0));
            if (hex < 0.46 * on && d < -2.0) {
                float w = p2.z;
                vec3 hc = w < 1.5 ? h3(255., 214., 96.) : w < 2.5 ? h3(255., 130., 60.) : w < 3.5 ? h3(130., 255., 110.) : w < 4.5 ? h3(110., 226., 255.) : w < 5.5 ? h3(190., 140., 255.) : h3(255., 110., 150.);
                float li = 3.2 - 2.4 * (f.x * 0.7 + f.y) + (hash(id) - 0.5) * 1.2;
                vec3 c2 = mix(plateC(tint(li, ip)), hc, 0.30 + 0.12 * sin(t * 5.0 + id.x));
                if (hex > 0.40 * on) c2 = hex > 0.44 * on ? plateC(0.0) : hc;
                o = vec4(c2, 1.0);
            }
        }
    }
    if (o.a < 0.5) discard;
    if (d >= 0.0) o.rgb = mix(o.rgb, vec3(dot(o.rgb, vec3(0.30, 0.55, 0.15))) * vec3(0.80, 0.78, 0.92), dead * 0.86);
    // se deshace de abajo hacia arriba, con la orilla encendida
    if (p2.w < -0.001) {
        float alto = clamp((1.25 - p.y / R) / 2.6, 0.0, 1.0);
        float queda = alto * 0.72 + 0.28 * hash(floor(ip / 2.0)) + p2.w * 1.06;
        if (queda < 0.0) discard;
        if (queda < 0.035) o.rgb = h3(214., 236., 255.);
        else if (queda < 0.075) o.rgb = h3(96., 110., 160.);
    }
    // al fondo: menos contraste y casi a oscuras; solo el ojo sigue vivo
    if (p2.w > 0.001) {
        float ojo = 1.0 - smoothstep(0.38, 0.52, length(p - vec2(-0.12, 0.02) * R) / R);
        vec3 lejos = o.rgb * vec3(0.21, 0.14, 0.20) + vec3(0.032, 0.003, 0.018);
        o.rgb = mix(o.rgb, mix(lejos, o.rgb * vec3(0.44, 0.34, 0.42), ojo), p2.w);
    }
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.x), 1.0);
}
