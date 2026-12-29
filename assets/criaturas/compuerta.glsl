// La compuerta de la estación: dos hojas de acero con dientes, un cerrojo redondo y lo que haya
// detrás asomándose por la rendija.
//
// p0: cuánto se separó cada hoja (píxeles), luz de adentro 0..1, foquitos del cerrojo prendidos 0..3,
//     por dónde va la rendija (y)
// p1: alarma 0..1, sacudida del cierre 0..1, 0, 0

vec3 plate(float i) { return pick(i, h3(9.,10.,20.), h3(24.,27.,44.), h3(42.,48.,72.), h3(66.,76.,104.), h3(98.,112.,142.), h3(142.,160.,186.), h3(200.,216.,230.)); }
vec3 inside(float k) { return k > 0.86 ? vec3(1.0, 0.94, 1.0) : k > 0.62 ? h3(255., 150., 236.) : k > 0.40 ? h3(232., 74., 196.) : k > 0.20 ? h3(150., 34., 150.) : h3(74., 18., 92.); }
// los dientes: suben y bajan en escalón
float teeth(float x) { float f = abs(fract(x / 58.0) - 0.5) * 2.0; return clamp((f - 0.5) * 5.0, -1.0, 1.0) * 9.0; }

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5;
    float gap = floor(p0.x);
    float seam = floor(p0.w + teeth(p.x));
    bool up = p.y < seam - gap;
    bool low = p.y >= seam + gap;
    if (!up && !low) discard;
    // la hoja en su propio marco: el dibujo se va con ella
    vec2 q = vec2(p.x, up ? p.y + gap : p.y - gap);
    float away = up ? seam - q.y : q.y - seam;
    float dir = up ? -1.0 : 1.0;
    // la orilla izquierda: un canto grueso con un escalón
    float lead = 13.0 + (mod(q.y, 96.0) < 40.0 ? 4.0 : 0.0);
    if (q.x < 17.0 - lead) {
        // sombra sobre lo de afuera
        gl_FragColor = vec4(0.0, 0.0, 0.03, 0.45);
        return;
    }
    float x = q.x - (17.0 - lead);
    float k = 2.6;
    vec3 c;
    bool stripe = false;
    if (x < lead) {
        // el canto, con franjas de peligro
        float s = mod(floor((q.y + x * 1.0) / 9.0), 2.0);
        stripe = true;
        c = s < 0.5 ? h3(236., 176., 44.) : h3(26., 24., 34.);
        float f = x < 2.0 ? 1.25 : x > lead - 2.0 ? 0.45 : 0.92;
        c *= f;
        if (x < 1.0) c = plate(0.0);
    } else {
        // placas grandes: cada una con su bisel y sus remaches
        vec2 cell = vec2(74.0, 52.0);
        vec2 g = vec2(q.x - 17.0, up ? p0.w - 9.0 - q.y : q.y - p0.w - 9.0);
        float row = floor(g.y / cell.y);
        g.x += mod(row, 2.0) * 31.0;
        vec2 id = floor(g / cell);
        vec2 f = g - id * cell;
        vec2 e = min(f, cell - f);
        float m = min(e.x, e.y);
        k = 2.55 + 0.9 * (hash(id + 3.0) - 0.5);
        // un poco de pulido y de rayones
        k += 0.5 * (soft(vec2(q.x / 23.0, q.y / 4.0)) - 0.5);
        if (hash(floor(vec2(q.x / 9.0, q.y))) > 0.985) k += 0.9;
        bool top = up ? f.y > cell.y - 3.0 : f.y < 3.0;
        if (m < 1.0) k = 0.0;
        else if (m < 3.0) k += (f.x < 3.0 || top) ? 1.5 : -1.2;
        // remaches
        vec2 rv = abs(f - cell * 0.5) - (cell * 0.5 - 7.0);
        float rl = length(rv);
        if (rl < 2.6) k = rl < 1.0 ? 5.2 : rv.y + rv.x < 0.0 ? 4.2 : 1.0;
        // rejilla de aire en algunas
        if (hash(id + 40.0) > 0.70 && e.x > 14.0 && e.y > 14.0) k = mod(f.y, 5.0) < 2.4 ? 0.6 : 3.4;
        // refuerzo que corre a lo largo de los dientes
        if (away < 30.0 && away >= 13.0) k = 3.3 + (away < 15.0 ? 1.4 : away > 28.0 ? -2.0 : 0.0) + (mod(q.x, 29.0) < 3.0 ? -1.4 : 0.0);
        c = plate(tint(k, ip));
        if (away < 13.0) {
            float s = mod(floor((q.x + dir * q.y) / 10.0), 2.0);
            stripe = true;
            c = (s < 0.5 ? h3(236., 176., 44.) : h3(26., 24., 34.)) * (away < 1.6 ? 1.2 : away > 11.0 ? 0.5 : 0.9);
        }
        // ── el cerrojo ──
        vec2 o = vec2(q.x - floor(size.x * 0.46), q.y - p0.w);
        float l = length(o);
        if (l < 58.0) {
            float an = atan(o.y, o.x);
            stripe = false;
            float z = 0.0;
            if (l > 47.0) { z = 3.2 + 1.7 * dot(o / l, vec2(-0.55, -0.8)) * (l > 52.0 ? 1.0 : -1.0); if (l > 56.6) z = 0.0; if (fract(an * 1.9099 + 0.25) < 0.10) z -= 1.4; }
            else if (l > 41.0) { z = 1.0; float s = an * 1.5915; if (fract(s) < 0.45) z = 2.4; }
            else if (l > 20.0) {
                // pétalos: cuñas que se trenzan
                float w = fract(an * 0.95493 + l * 0.018 + 0.1);
                z = 2.3 + 2.2 * (1.0 - w) + (w < 0.05 ? -3.0 : 0.0) + 0.5 * dot(o / l, vec2(-0.5, -0.8));
                if (l > 39.4) z -= 1.0;
            } else z = l > 17.5 ? 4.6 : 0.4;
            c = plate(tint(z, ip));
            if (l < 17.5) {
                // la mirilla
                float s = p0.y * (1.15 - l / 21.0) * (0.86 + 0.14 * sin(time * 9.0));
                c = s > 0.10 ? inside(s) : plate(l < 6.0 ? 1.0 : 0.0);
            }
            // tres foquitos
            for (int i = 0; i < 3; i++) {
                float a = -2.0944 + float(i) * 0.5236;
                vec2 v = o - vec2(cos(a), sin(a)) * 44.0;
                float vl = length(v);
                if (vl < 5.2) c = vl > 3.6 ? plate(0.0) : p0.z > float(i) + 0.5 ? (vl < 1.6 ? vec3(1.0, 0.92, 0.80) : h3(255., 70., 58.)) : h3(58., 22., 34.);
            }
        }
    }
    // más oscuro lejos de la rendija
    c *= 1.0 - 0.45 * smoothstep(60.0, 210.0, away);
    // la alarma: un haz rojo que da vueltas
    float a = p1.x;
    if (a > 0.0) {
        vec2 v = p - vec2(size.x * 0.46, p0.w);
        float an = atan(v.y, v.x);
        float b = pow(max(0.0, cos(an - time * 4.2)), 10.0) + pow(max(0.0, cos(an - time * 4.2 + 3.14159)), 10.0);
        float g = floor((0.16 + 0.95 * b) * a * 5.0 + bayer4(ip)) / 5.0;
        c = c * mix(vec3(1.0), vec3(0.72, 0.50, 0.58), a) + c * vec3(2.4, 0.20, 0.24) * g;
    }
    // lo de adentro se cuela por la rendija
    float leak = p0.y * exp(-away / (3.0 + 16.0 * p0.y));
    if (leak > 0.10 + 0.24 * bayer4(ip)) c = mix(c, inside(leak * (gap > 0.5 ? 0.9 : 1.15)), away < 2.0 ? 1.0 : 0.62);
    if (away < 1.0) c = p0.y > 0.05 ? inside(0.55 + 0.45 * p0.y) : plate(0.0);
    gl_FragColor = vec4(c, 1.0);
}
