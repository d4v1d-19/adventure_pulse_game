// Donde la lava choca con el agua hirviendo: ninguna de las dos quiere ceder.
//
// p0: radio, fuerza 0..1, inclinación del choque, destello 0..1
vec3 lava(float k) { return k > 0.88 ? h3(255., 252., 220.) : k > 0.70 ? h3(255., 216., 92.) : k > 0.50 ? h3(255., 142., 38.) : k > 0.30 ? h3(224., 66., 30.) : h3(124., 24., 40.); }
vec3 vapor(float k) { return k > 0.88 ? h3(250., 255., 255.) : k > 0.70 ? h3(180., 246., 255.) : k > 0.50 ? h3(86., 204., 250.) : k > 0.30 ? h3(40., 122., 214.) : h3(26., 52., 130.); }
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = rot(ip + 0.5 - org, -p0.z);
    float t = time;
    float R = p0.x;
    float r = length(p);
    float a = atan(p.y, p.x);
    // lo que choca de frente se escapa por los lados: dos abanicos, arriba y abajo
    float side = abs(sin(a));
    vec2 c = vec2(cos(a), sin(a));
    float hair = soft(vec2(a * 17.0 + 60.0, r / 13.0 - t * 9.0)) * 0.55 + soft(vec2(a * 43.0 + 160.0, r / 7.0 - t * 15.0)) * 0.45;
    float reach = R * (0.72 + 0.20 * hair) + R * 1.55 * pow(side, 5.0) * (0.35 + 0.95 * hair) * p0.y;
    float u = r / reach;
    float k = 1.25 - u + (hair - 0.5) * 0.62 * smoothstep(0.1, 0.8, u);
    // el corazón del choque: blanco y temblando
    float core = R * (0.42 + 0.06 * sin(t * 47.0) + 0.04 * sin(t * 71.0));
    if (r < core) k = 1.2 - 0.25 * r / core;
    k += (bayer4(ip) - 0.5) * 0.10;
    // gotas que salen volando
    if (k < 0.24) {
        vec2 g = vec2(a * 9.0 + 40.0, r / 11.0 - t * 7.0);
        vec2 id = floor(g);
        vec2 f = (fract(g) - 0.25 - 0.5 * vec2(hash(id), hash(id + 9.0))) * vec2(r / 9.0, 11.0);
        if (hash(id + 17.0) > 0.66 && length(f) < 1.6 && r < R * 2.7 * (0.45 + 0.75 * side)) k = 0.42 + 0.4 * hash(id + 3.0);
    }
    if (k < 0.24) discard;
    float mix2 = p.x + 7.0 * (soft(vec2(p.y / 9.0, t * 4.0)) - 0.5) * 2.0;
    vec3 o = mix2 < 0.0 ? lava(k) : vapor(k);
    // la costura entre los dos
    if (abs(mix2) < 1.6 && r > core * 0.8) o = h3(255., 255., 255.);
    gl_FragColor = vec4(mix(o, vec3(1.0), p0.w), 1.0);
}
