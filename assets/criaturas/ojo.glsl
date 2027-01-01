// El ojo que el Corazón abre en el cielo para sacar lo que llama: dos párpados de carne, una orilla
// al rojo y, adentro, un remolino de estrellas que no es de aquí.
//
// p0: abierto 0..1, latido, pupila 0..1, resplandor
// p1: medio ancho, destello
vec3 lid(float i) { return pick(i, h3(14.,4.,18.), h3(44.,8.,32.), h3(86.,14.,42.), h3(138.,26.,50.), h3(196.,54.,62.), h3(240.,112.,92.), h3(255.,196.,158.)); }
vec3 deep(float i) { return pick(i, h3(4.,2.,12.), h3(16.,6.,34.), h3(38.,10.,64.), h3(84.,18.,92.), h3(158.,34.,104.), h3(238.,92.,110.), h3(255.,206.,170.)); }

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float W = p1.x;
    float open = p0.x;
    float t = time;
    vec4 o = vec4(0.0);
    float x = p.x / W;
    // la rendija tiembla un poco
    float jag = 1.0 + 0.05 * sin(p.x * 0.21 + t * 3.0) + 0.04 * sin(p.x * 0.47 - t * 5.0);
    float arc = max(1.0 - x * x, 0.0);
    float H = max(W * (0.02 + 0.60 * open), 1.0);
    float half_ = H * pow(arc, 0.72) * jag;
    float d = abs(p.y) - half_;                 // < 0: adentro
    float thick = (4.0 + 9.0 * open) * pow(max(1.16 - abs(x), 0.0), 0.5);
    if (abs(x) < 1.0 && d < 0.0) {
        // ── adentro ──
        vec2 q = vec2(p.x / W, p.y / max(H, 4.0));
        float r = length(q * vec2(1.0, 0.92));
        float a = atan(q.y, q.x);
        float l = log(max(r, 0.02));
        float arm = soft(vec2(a * 1.9099 + l * 3.4 + 40.0 - t * 1.3, l * 2.6 + t * 1.7));
        // que no se note la costura del ángulo
        float arm2 = soft(vec2((a + 6.2832) * 1.9099 + l * 3.4 + 40.0 - t * 1.3, l * 2.6 + t * 1.7));
        arm = mix(arm2, arm, smoothstep(-3.1416, -2.6, a));
        float k = 1.0 + 4.6 * smoothstep(0.30, 0.80, arm) * smoothstep(0.05, 0.75, r) + 0.9 * p0.y;
        vec3 c = deep(clamp(floor(k + (bayer4(ip) - 0.5) * 1.1), 0.0, 6.0));
        // estrellas que se van hacia adentro
        vec2 g = vec2(floor(a * 7.0), floor(l * 7.0 + t * 5.0 + hash(vec2(floor(a * 7.0), 4.0)) * 9.0));
        if (hash(g) > 0.90 && r > 0.16) c = hash(g + 3.0) > 0.5 ? vec3(1.0) : h3(255., 190., 150.);
        // la pupila: una rendija negra con la orilla encendida
        float pw = 0.05 + 0.34 * p0.z;
        float pd = length(vec2(q.x / pw, q.y / 0.86)) - 1.0;
        if (pd < 0.0) c = pd > -0.16 ? deep(6.0) : vec3(0.008, 0.0, 0.02);
        else if (pd < 0.35) c = mix(deep(5.0), c, smoothstep(0.0, 0.35, pd + (bayer4(ip) - 0.5) * 0.2));
        // la sombra del párpado de arriba
        if (p.y < 0.0 && d > -6.0 * open - 1.0) c *= 0.55;
        if (d > -1.6) c = h3(255., 226., 180.);
        o = vec4(mix(c, vec3(1.0), p1.y), 1.0);
    } else if (abs(x) < 1.14 && d < thick) {
        // ── los párpados ──
        float u = d / max(thick, 1.0);
        vec3 n = vec3(0.0, sign(p.y) * (u * 1.5 - 0.5), 0.0);
        n.z = sqrt(max(1.0 - n.y * n.y, 0.0));
        float k = tone(n, 0.0, ip);
        float v = abs(soft(vec2(p.x * 0.10 + 20.0, d * 0.28 + sign(p.y) * 9.0)) - 0.5);
        k += v < 0.05 ? 1.7 : v < 0.10 ? -0.9 : 0.0;
        vec3 c = lid(tint(k, ip));
        if (v < 0.03) c = mix(c, h3(255., 120., 84.), 0.5 + 0.5 * sin(p.x * 0.16 - t * 8.0));
        if (d < 1.5) c = h3(255., 128., 84.);
        if (u > 0.86) c = lid(0.0);
        o = vec4(mix(c, vec3(1.0), p1.y), 1.0);
    } else {
        // ── pestañas y resplandor ──
        float cell = 13.0;
        float id = floor(p.x / cell);
        float f = (fract(p.x / cell) - 0.5) * cell;
        float s = sign(p.y);
        float e = d - thick;
        float len = (7.0 + 8.0 * hash(vec2(id, s + 3.0))) * open * pow(arc, 0.4);
        float lean = f - e * 0.45 * x;
        if (abs(x) < 0.98 && e > -0.5 && e < len && abs(lean) < 2.4 * (1.0 - e / max(len, 0.1))) {
            o = vec4(abs(lean) < 0.8 ? lid(3.0) : lid(0.0), 1.0);
        } else {
            float g = exp(-max(e, 0.0) / (9.0 + 16.0 * p0.w)) * smoothstep(1.5, 0.9, abs(x)) * (0.35 + 0.65 * open);
            float ray = 0.65 + 0.35 * sin(atan(p.y, p.x) * 23.0 + 2.0 * sin(t * 1.7));
            float q = g * ray * (0.55 + 0.45 * p0.y);
            if (q > 0.10 + 0.55 * bayer4(ip)) o = vec4(mix(h3(120., 14., 44.), h3(255., 84., 74.), q), 1.0);
        }
    }
    if (o.a < 0.5) discard;
    gl_FragColor = o;
}
