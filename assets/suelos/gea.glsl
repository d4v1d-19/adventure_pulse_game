// Gea: el planeta entero, despierto. Cada vez que le abres una capa cambia de estación.
//
// mood: centro (xy), radio y párpado (0 cerrado, 1 abierto; de 1 a 2 la pupila se traga la pantalla)
// mood2: hacia dónde mira (xy), estación (0 verano, 1 otoño, 2 invierno, 3 primavera) y enojo
// tint: el mirador (0..1: se ve de lejos, con su sol), cuánta aurora hay y qué tan alto va el sol
vec3 pickS(float s, vec3 a, vec3 b, vec3 c, vec3 d) {
    return s < 1.0 ? mix(a, b, s) : s < 2.0 ? mix(b, c, s - 1.0) : mix(c, d, clamp(s - 2.0, 0.0, 1.0));
}
// altura del terreno en la esfera
float relief(vec2 u) { return soft(u * 2.6 + 11.0) * 0.52 + soft(u * 6.1 + 5.0) * 0.27 + soft(u * 14.0 + 31.0) * 0.14 + soft(u * 31.0) * 0.07; }

void ground(vec2 q, vec2 ip, out vec3 alb, out vec3 n, out vec3 emis) {
    alb = vec3(0.0);
    n = vec3(0.0, 0.0, 1.0);
    float S = mood2.z;
    float mad = mood2.w;
    float R = mood.z;
    // ── el espacio ──
    vec2 s = ip + vec2(scroll * 0.03, 0.0);
    float neb = cloud(s / 92.0 + vec2(0.0, 0.3 * cloud(s / 41.0)));
    vec3 c = mix(vec3(0.012, 0.012, 0.040), pickS(S, vec3(0.03, 0.16, 0.17), vec3(0.20, 0.08, 0.07), vec3(0.08, 0.11, 0.24), vec3(0.20, 0.08, 0.20)), smoothstep(0.42, 0.80, neb));
    c = floor(c * 24.0 + bayer4(ip)) / 24.0;
    c += vec3(0.85, 0.92, 1.0) * star(s + 100.0, 0.075, ip);
    vec2 w = (ip + 0.5 - mood.xy) / R;
    float d = length(w);
    float a = atan(w.y, w.x);
    float vista = tint.x;
    float au = tint.y;
    // de dónde viene la luz, en la pantalla
    vec2 sdir = vec2(-0.80, -0.59);
    float dawn = 0.0;
    if (vista > 0.01) {
        // amanece: el sol asoma por detrás del planeta y sube
        vec2 sp = sdir * (0.86 + 0.62 * tint.z);
        vec2 sv = w - sp;
        float sd = length(sv);
        float sa = atan(sv.y, sv.x);
        float core = 0.105;
        float rays = pow(max(cos(sa * 4.0 + 0.4), 0.0), 34.0) * exp(-sd / 1.15) + 0.6 * pow(max(cos(sa * 9.0 - 0.7 + time * 0.05), 0.0), 60.0) * exp(-sd / 0.62);
        float glow = 0.70 * exp(-sd / 0.16) + 0.30 * exp(-sd / 0.55) + 0.55 * rays;
        vec3 sun = mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.96, 0.82), smoothstep(0.30, 0.0, sd));
        c += sun * glow * vista;
        if (sd < core) c = mix(c, vec3(1.0, 0.98, 0.90), vista);
        // dos reflejos del lente, del otro lado
        float g1 = length(w + sp * 0.55) - 0.11;
        float g2 = length(w + sp * 1.05) - 0.19;
        if (abs(g1) < 0.012 || abs(g2) < 0.010) c += vec3(0.55, 0.75, 1.0) * 0.16 * vista;
        if (g1 < 0.0) c += vec3(1.0, 0.7, 0.5) * 0.05 * vista;
        c = floor(c * 20.0 + bayer4(ip)) / 20.0;
        dawn = vista * smoothstep(0.75, 0.0, sd - 0.55);
    }
    vec3 air = mix(pickS(S, vec3(0.22, 0.86, 0.72), vec3(1.0, 0.62, 0.28), vec3(0.62, 0.86, 1.0), vec3(1.0, 0.62, 0.80)), vec3(1.0, 0.24, 0.16), mad * 0.65);
    // el anillo de pedazos que le has arrancado, la mitad de atrás
    vec2 b = vec2(w.x * 0.96 - w.y * 0.28, (w.y * 0.96 + w.x * 0.28) * 3.4);
    float rr = length(b);
    float ring = 0.0;
    vec3 rock = vec3(0.0);
    if (S > 0.4 && S < 2.9 && rr > 1.40 && rr < 1.52 + 0.17 * S) {
        vec2 g = vec2(atan(b.y, b.x) * 27.0 - time * 1.1, rr * 27.0);
        vec2 cg = floor(g);
        vec2 f = fract(g) - 0.2 - 0.6 * vec2(hash(cg), hash(cg + 7.0));
        float sz = 0.10 + 0.26 * hash(cg + 13.0);
        if (hash(cg + 21.0) > 0.52 && length(f) < sz) {
            ring = 1.0;
            float li = 0.45 - 1.6 * (f.x + f.y);
            rock = mix(vec3(0.10, 0.09, 0.10), pickS(S, vec3(0.5), vec3(0.66, 0.46, 0.30), vec3(0.72, 0.80, 0.90), vec3(0.7)), clamp(li, 0.0, 1.0));
        }
    }
    if (ring > 0.5 && b.y < 0.0) c = rock;
    if (d < 1.0) {
        float z = sqrt(1.0 - d * d);
        vec3 nn = vec3(w, z);
        vec3 L = normalize(vec3(-0.62, -0.46, 0.60));
        float spin = time * 0.022;
        vec2 u = vec2(atan(nn.x, nn.z) / 1.5708 + spin, asin(clamp(nn.y, -1.0, 1.0)) / 1.5708);
        u += 0.16 * (vec2(soft(u * 4.3 + 21.0), soft(u * 4.3 + 57.0)) - 0.5);
        float h = relief(u);
        // pendiente: montañas con su sombra
        float e2 = 0.012;
        vec2 gr = vec2(relief(u + vec2(e2, 0.0)) - h, relief(u + vec2(0.0, e2)) - h) / e2;
        float sea = 0.475;
        vec3 g;
        float land = step(sea, h);
        vec3 bump = normalize(nn + vec3(-gr * 0.26 * land, 0.0));
        float li = max(dot(bump, L), 0.0);
        if (h < sea) {
            float deep = clamp((sea - h) * 9.0, 0.0, 1.0);
            g = mix(pickS(S, vec3(0.10, 0.52, 0.62), vec3(0.16, 0.40, 0.48), vec3(0.62, 0.80, 0.90), vec3(0.24, 0.62, 0.76)), pickS(S, vec3(0.02, 0.14, 0.32), vec3(0.04, 0.12, 0.24), vec3(0.24, 0.42, 0.62), vec3(0.05, 0.20, 0.46)), deep);
            float glint = pow(max(dot(reflect(-L, nn), vec3(0.0, 0.0, 1.0)), 0.0), 26.0);
            g += vec3(1.0, 0.94, 0.80) * glint * 0.7 * step(0.35, soft(u * 60.0 + time * 0.4));
        } else {
            float k = (h - sea) / (1.0 - sea);
            float wood = soft(u * 44.0 + 9.0);
            vec3 low = pickS(S, vec3(0.20, 0.52, 0.18), vec3(0.78, 0.38, 0.10), vec3(0.78, 0.86, 0.92), vec3(0.42, 0.74, 0.34));
            vec3 high = pickS(S, vec3(0.44, 0.56, 0.22), vec3(0.62, 0.22, 0.12), vec3(0.94, 0.97, 1.0), vec3(1.0, 0.56, 0.74));
            g = mix(low, high, smoothstep(0.10, 0.36, k));
            g *= wood > 0.55 ? 0.72 : 1.0;
            if (k > 0.42 + 0.12 * step(2.5, S)) g = mix(vec3(0.42, 0.38, 0.38), vec3(0.95, 0.96, 1.0), smoothstep(0.46, 0.56, k));
            if (h - sea < 0.012) g = pickS(S, vec3(0.86, 0.80, 0.54), vec3(0.80, 0.62, 0.38), vec3(0.96, 0.98, 1.0), vec3(0.96, 0.86, 0.66));
        }
        // nubes en espiral, con su sombra
        vec2 cu = u * vec2(3.2, 6.2) + vec2(time * 0.03, 0.0);
        float cl = cloud(cu + 0.9 * vec2(cloud(cu * 0.8 + 4.0), cloud(cu * 0.8 + 9.0)));
        float sh = cloud(cu + 0.9 * vec2(cloud(cu * 0.8 + 4.0), cloud(cu * 0.8 + 9.0)) + vec2(0.10, 0.10));
        g *= 1.0 - 0.45 * smoothstep(0.56, 0.72, sh);
        g = mix(g, vec3(0.92, 0.95, 1.0), smoothstep(0.57, 0.74, cl) * 0.92);
        // grietas por donde se le ve el fuego de adentro
        float cr = abs(cloud(u * 3.3 + 40.0) - 0.5);
        float wide = 0.004 + 0.010 * S * step(S, 2.5) + 0.016 * mad;
        float glow = smoothstep(wide, 0.0, cr) * (0.35 + 0.65 * mad);
        g = mix(g, vec3(1.0, 0.52, 0.16) * (0.9 + 0.3 * sin(time * 4.0 + a * 6.0)), glow);
        // la nieve ya es blanca: con menos luz le alcanza
        g *= 0.09 + (1.18 - 0.36 * smoothstep(1.2, 1.9, S) * (1.0 - smoothstep(2.2, 2.8, S))) * li;
        g = mix(g, vec3(1.0, 0.45, 0.14), glow * 0.55);
        // ── el ojo ──
        float open = clamp(mood.w, 0.0, 1.0);
        float dil = clamp(mood.w - 1.0, 0.0, 1.0);
        float half_ = 0.66;
        float arc = max(0.0, 1.0 - w.x * w.x / (half_ * half_));
        // cerrado, el párpado cae en una curva
        vec2 e = vec2(w.x, w.y - 0.15 * arc * (1.0 - open));
        float up = 0.47 * arc * open * (1.0 - 0.22 * mad * smoothstep(-0.5, 0.5, -e.x));
        float dn = 0.33 * arc * open;
        bool inside = e.y > -up && e.y < dn && arc > 0.0;
        // pestañas: bosques de árboles gigantes en la orilla de arriba
        float rim = 0.016 + 0.040 * smoothstep(0.0, 0.35, open);
        if (!inside && arc > 0.0 && e.y > -up - 0.24 && e.y < dn + rim) {
            float t = e.x / half_;
            float lash = fract(t * 11.0 + 0.5);
            float tall = (0.10 + 0.07 * hash(vec2(floor(t * 11.0 + 0.5), 3.0))) * sqrt(arc) * (0.35 + 0.65 * open);
            float lean = t * 0.30;
            float ax = abs(lash - 0.5 + (e.y + up) * lean * 6.0) * 2.0;
            float hy = (-up - e.y) / tall;
            if (e.y < -up + 0.01 && hy > 0.0 && hy < 1.0 && ax < 0.62 * (1.0 - hy)) {
                vec3 tr = pickS(S, vec3(0.06, 0.28, 0.16), vec3(0.62, 0.18, 0.07), vec3(0.62, 0.74, 0.84), vec3(0.94, 0.44, 0.62));
                g = tr * (ax < 0.2 ? 1.5 : 0.8) * (0.35 + 0.9 * li + 0.25 * (1.0 - hy));
            } else if ((e.y < -up && e.y > -up - rim) || (e.y > dn && e.y < dn + rim)) {
                // el borde del párpado: cordillera
                float k = e.y < 0.0 ? (-up - e.y) / rim : (e.y - dn) / rim;
                float rg = soft(vec2(e.x * 38.0, k * 2.0));
                g = pickS(S, vec3(0.30, 0.38, 0.20), vec3(0.52, 0.28, 0.16), vec3(0.74, 0.80, 0.88), vec3(0.60, 0.52, 0.40)) * (0.45 + 0.9 * rg) * (e.y < 0.0 ? 1.15 - 0.5 * k : 0.55 + 0.4 * k) * (0.4 + 0.8 * li);
            }
            if (open < 0.05 && abs(e.y) < 0.013) g = vec3(0.04, 0.04, 0.06);
        }
        if (inside) {
            // globo: océano lechoso con ríos de sangre verde
            float ey = clamp(1.0 - dot(e, e) * 1.15, 0.0, 1.0);
            vec3 white = mix(vec3(0.42, 0.52, 0.58), vec3(0.95, 0.97, 0.93), sqrt(ey));
            vec2 i = e - mood2.xy * vec2(0.20, 0.11);
            float r = length(i);
            float ia = atan(i.y, i.x);
            float vein = abs(soft(vec2(ia * 7.0 + 20.0, r * 6.0 + 1.4 * soft(vec2(ia * 20.0 + 60.0, r * 13.0)))) - 0.5);
            white = mix(white, mix(vec3(0.32, 0.74, 0.62), vec3(0.84, 0.14, 0.14), clamp(0.25 + mad, 0.0, 1.0)), smoothstep(0.055, 0.0, vein) * smoothstep(0.26, 0.62, r) * (0.55 + 0.45 * mad));
            vec3 o = white;
            float ir = 0.285;
            if (r < ir) {
                // iris: un huracán visto desde arriba
                float swirl = ia * 3.0 + 9.0 * log(max(r, 0.02)) - time * 1.3;
                float arm = 0.5 + 0.5 * sin(swirl);
                float fib = soft(vec2(ia * 21.0 + 70.0, r * 9.0)) * 0.6 + soft(vec2(ia * 47.0 + 150.0, r * 20.0)) * 0.4;
                vec3 deep = mix(pickS(S, vec3(0.02, 0.26, 0.24), vec3(0.34, 0.10, 0.02), vec3(0.06, 0.20, 0.44), vec3(0.42, 0.08, 0.28)), vec3(0.36, 0.02, 0.03), mad * 0.7);
                vec3 lite = mix(pickS(S, vec3(0.22, 1.0, 0.70), vec3(1.0, 0.72, 0.20), vec3(0.74, 0.96, 1.0), vec3(1.0, 0.74, 0.86)), vec3(1.0, 0.44, 0.14), mad * 0.7);
                float k = 0.18 + 0.55 * fib + 0.40 * arm * smoothstep(0.08, 0.24, r) - 0.55 * smoothstep(ir * 0.80, ir, r);
                o = mix(deep, lite, clamp(k, 0.0, 1.0));
                float pr = mix(0.120, 0.082, open * (1.0 - mad)) + 0.006 * sin(time * 2.4);
                float slit = length(vec2(i.x * (1.0 + 1.5 * mad), i.y * (1.0 - 0.28 * mad)));
                if (slit < pr + 0.016) o = lite * 0.22;
                if (slit < pr) {
                    // adentro hay estrellas
                    o = vec3(0.010, 0.0, 0.026) + vec3(0.7, 0.9, 1.0) * star(ip * 1.0 + vec2(time * 3.0, 0.0), 0.10, ip) * 0.8;
                }
            }
            // la sombra del párpado y el brillo del sol
            o *= 0.42 + 0.58 * smoothstep(0.0, 0.17, e.y + up);
            o *= 0.55 + 0.62 * max(dot(nn, L), 0.0);
            if (length((i - vec2(-0.105, -0.115)) * vec2(1.0, 1.25)) < 0.040 || length(i - vec2(0.085, 0.085)) < 0.017) o = vec3(1.0);
            if (min(e.y + up, dn - e.y) < 0.014) o *= 0.35;
            // una lágrima en la orilla cuando ya no pelea
            if (S > 2.6 && dn - e.y < 0.05 && e.y > 0.0) o = mix(o, vec3(0.75, 0.95, 1.0), 0.6);
            g = o;
        }
        if (au > 0.01) {
            // aurora: cortinas que bailan sobre el polo
            float lat = -w.y;
            float band = smoothstep(0.46, 0.70, lat) * (1.0 - smoothstep(0.84, 0.99, lat));
            float fold = soft(vec2(w.x * 7.0 + time * 0.30, lat * 3.0));
            float ray = 0.5 + 0.5 * sin(w.x * 52.0 + fold * 9.0 + time * 1.6);
            vec3 ac = mix(vec3(0.22, 1.0, 0.55), vec3(0.86, 0.36, 1.0), smoothstep(0.50, 0.92, lat + 0.18 * fold));
            g += ac * au * band * (0.30 + 0.70 * ray) * 0.85;
        }
        // atmósfera
        float fres = pow(1.0 - z, 3.2);
        g += air * fres * (0.25 + 0.9 * max(dot(nn, L) + 0.25, 0.0));
        // el borde por donde sale el sol se enciende
        g += vec3(1.0, 0.86, 0.62) * dawn * pow(1.0 - z, 5.0) * max(dot(normalize(w + 0.0001), sdir) + 0.2, 0.0) * 1.6;
        c = floor(g * 17.0 + bayer4(ip) * 0.92) / 17.0;
        if (ring > 0.5 && b.y >= 0.0) c = rock;
        // al dilatarse, la pupila se traga todo: un túnel
        if (dil > 0.0) d = d;
    } else {
        float gl = (d - 1.0) * R;
        float side = 0.35 + 0.75 * max(dot(normalize(w), vec2(-0.80, -0.59)) + 0.35, 0.0);
        c += air * side * (0.62 * exp(-gl / 5.0) + 0.24 * exp(-gl / 26.0)) * (1.0 + 0.8 * dawn);
        if (au > 0.01) {
            // las cortinas suben hacia el espacio
            float up = -w.y / d;
            float hh = d - 1.0;
            // (del lado del sol no se ven: ahí manda el sol)
            float away = smoothstep(-0.62, -0.10, w.x / d);
            float wave = soft(vec2(a * 5.0 + time * 0.12, time * 0.21));
            float band = smoothstep(0.30, 0.74, up) * away * exp(-hh * (3.0 + 2.6 * wave));
            float ray = 0.5 + 0.5 * sin(a * 46.0 + time * 1.3 + 5.0 * wave);
            ray *= 0.55 + 0.45 * sin(a * 13.0 - time * 0.7);
            vec3 ac = mix(vec3(0.22, 1.0, 0.55), vec3(0.86, 0.36, 1.0), clamp(hh * 2.6 + 0.25 * wave, 0.0, 1.0));
            c += ac * au * band * (0.22 + 0.78 * ray) * 1.25;
            c = floor(c * 20.0 + bayer4(ip)) / 20.0;
        }
        if (ring > 0.5 && b.y >= 0.0) c = rock;
    }
    float dl = clamp(mood.w - 1.0, 0.0, 1.0);
    if (dl > 0.0) {
        vec2 i = ip + 0.5 - mood.xy - mood2.xy * vec2(0.20, 0.11) * R;
        float r = length(i);
        float far = length(room);
        float pr = R * 0.10 + far * 1.25 * dl * dl;
        if (r < pr) {
            float ia = atan(i.y, i.x);
            float dep = 34.0 / max(r, 1.0) * 8.0;
            float tun = fract(dep * 0.30 + time * 1.4 - dl * 2.0);
            float ray = soft(vec2(ia * 12.0 + 40.0, dep * 0.6 + time * 2.0));
            vec3 t = vec3(0.012, 0.0, 0.030);
            t += air * 0.55 * smoothstep(0.62, 0.95, ray) * smoothstep(0.0, 70.0, r);
            t += air * 0.35 * smoothstep(0.90, 1.0, tun) * smoothstep(8.0, 90.0, r);
            t += vec3(1.0) * star(i * (1.0 + 0.3 * dl) + 300.0, 0.06, ip) * 0.8;
            if (pr - r < 7.0) t = mix(air, vec3(1.0), 0.35) * (0.45 + 0.55 * step(pr - r, 3.0));
            c = floor(t * 14.0 + bayer4(ip)) / 14.0;
        }
    }
    // ── lo que trae el viento de cada estación ──
    if (dl < 0.2) for (int k = 0; k < 2; k++) {
        float fk = float(k);
        vec2 g = vec2(ip.x + time * (20.0 + 14.0 * fk) + 9.0 * sin(ip.y / 23.0 + time * 1.4 + fk), ip.y - time * (15.0 + 12.0 * fk) - 4.0 * sin(time * 1.7 + ip.x / 40.0)) / (31.0 + 13.0 * fk);
        vec2 cg = floor(g);
        if (hash(cg + 5.0) > 0.60 - 0.12 * S) continue;
        vec2 f = (fract(g) - 0.15 - 0.7 * vec2(hash(cg + 1.0), hash(cg + 2.0))) * (31.0 + 13.0 * fk);
        float turn = time * (1.0 + hash(cg)) + hash(cg + 9.0) * 6.0;
        vec2 m = vec2(f.x * cos(turn) - f.y * sin(turn), f.x * sin(turn) + f.y * cos(turn));
        float sz = 1.0 + 0.7 * fk;
        vec3 col = pickS(S, vec3(0.70, 0.95, 0.45), mix(vec3(1.0, 0.50, 0.14), vec3(0.86, 0.20, 0.14), hash(cg + 3.0)), vec3(1.0), mix(vec3(1.0, 0.66, 0.80), vec3(1.0, 0.94, 0.96), hash(cg + 3.0)));
        float shape = S > 1.5 && S < 2.5 ? length(f) - sz * 0.8 : abs(m.x) / (1.9 * sz) + abs(m.y) / (0.95 * sz) - 1.0;
        if (shape < 0.0) c = col * (0.72 + 0.28 * step(0.0, m.y));
    }
    emis = c;
}
