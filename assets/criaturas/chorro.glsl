// Un chorro de lava, de un punto a otro.
//
// p0: de dónde a dónde (respecto al centro); p1: ancho, qué tan deshecha va la punta (0..1), brillo,
// de qué es (0 lava, 1 agua hirviendo)
vec3 vapor(float k) { return k > 0.92 ? h3(255., 255., 255.) : k > 0.74 ? h3(196., 250., 255.) : k > 0.52 ? h3(98., 214., 250.) : k > 0.30 ? h3(40., 138., 220.) : h3(28., 66., 150.); }
vec3 magma(float k) {
    if (p1.w > 0.5) return vapor(k);
    return k > 0.92 ? h3(255., 250., 206.) : k > 0.74 ? h3(255., 214., 86.) : k > 0.52 ? h3(255., 142., 36.) : k > 0.30 ? h3(226., 70., 28.) : h3(138., 28., 34.); }
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    vec2 d = p0.zw - p0.xy;
    float len = max(length(d), 1.0);
    vec2 u = d / len;
    vec2 v = p - p0.xy;
    float s = dot(v, u);
    float y = u.x * v.y - u.y * v.x;
    float w = p1.x;
    float t = time;
    // corre hacia la punta y se retuerce
    float run = s - t * 340.0;
    y += 3.2 * (soft(vec2(run / 38.0, 3.0)) - 0.5) + 2.0 * (soft(vec2(run / 13.0, 9.0)) - 0.5);
    float edge = 0.80 + 0.34 * soft(vec2(run / 16.0, y > 0.0 ? 20.0 : 40.0)) + 0.16 * (soft(vec2(run / 5.0, y > 0.0 ? 60.0 : 80.0)) - 0.5);
    float tip = clamp((len - s) / (w * 1.8), 0.0, 1.0);
    float bw = w * edge * mix(1.0, sqrt(tip), p1.y) * clamp(0.45 + (s + 6.0) / (w * 2.0), 0.0, 1.0);
    float k = 1.0 - abs(y) / max(bw, 0.1);
    vec4 o = vec4(0.0);
    if (s > -6.0 && s < len && k > 0.0) {
        // vetas largas: la lava lleva costras
        float vein = soft(vec2(run / 30.0, y / 2.6)) * 0.55 + soft(vec2(run / 9.0, y / 1.5 + 7.0)) * 0.30;
        float g = 0.18 + 0.95 * pow(k, 0.72) + (vein - 0.42) * 0.62 + (bayer4(ip) - 0.5) * 0.10;
        o = vec4(magma(g * p1.z), 1.0);
        if (k < 0.10) o.rgb = p1.w > 0.5 ? h3(18., 44., 112.) : h3(110., 22., 32.);
        // costras oscuras que se lleva la corriente
        float crust = soft(vec2(run / 11.0, y / 4.0 + 30.0));
        if (crust > 0.80 && k < 0.75) o.rgb = p1.w > 0.5 ? h3(226., 252., 255.) : h3(92., 24., 32.);
    } else if (s > 0.0 && s < len + w) {
        // gotas sueltas alrededor
        vec2 g = vec2((s - t * 210.0) / 13.0, y / 7.0);
        vec2 c = floor(g);
        vec2 f = (fract(g) - 0.2 - 0.6 * vec2(hash(c), hash(c + 7.0))) * vec2(13.0, 7.0);
        if (hash(c + 13.0) > 0.72 && length(f) < 1.5 && abs(y) < w * 2.1) o = vec4(magma(0.35 + 0.5 * hash(c + 21.0)), 1.0);
    }
    if (o.a < 0.5) discard;
    gl_FragColor = o;
}
