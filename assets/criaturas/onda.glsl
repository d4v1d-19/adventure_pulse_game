// Una onda de choque: un frente de fuego que crece, con filamentos y una estela que se enfría.
//
// p0: radio, grosor, matiz (0 fuego, 1 azul, 2 violeta, 3 sangre), fuerza 0..1
// p1: la puerta: hacia dónde queda y medio ángulo (0 si no tiene)
vec3 llama(float k, float m) {
    if (m < 0.5) return k > 0.86 ? h3(255., 252., 226.) : k > 0.68 ? h3(255., 224., 110.) : k > 0.48 ? h3(255., 150., 44.) : k > 0.28 ? h3(226., 62., 42.) : h3(120., 18., 62.);
    if (m < 1.5) return k > 0.86 ? h3(240., 255., 255.) : k > 0.68 ? h3(150., 244., 255.) : k > 0.48 ? h3(56., 190., 246.) : k > 0.28 ? h3(36., 98., 206.) : h3(24., 34., 110.);
    if (m > 2.5) return k > 0.86 ? h3(255., 240., 232.) : k > 0.68 ? h3(255., 150., 140.) : k > 0.48 ? h3(240., 60., 76.) : k > 0.28 ? h3(160., 18., 58.) : h3(74., 8., 46.);
    return k > 0.86 ? h3(255., 244., 255.) : k > 0.68 ? h3(244., 172., 255.) : k > 0.48 ? h3(190., 96., 246.) : k > 0.28 ? h3(112., 44., 190.) : h3(48., 18., 100.);
}
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float r = length(p);
    float a = atan(p.y, p.x);
    float R = p0.x;
    float w = p0.y;
    float door = 99.0;
    if (p1.y > 0.0) {
        // la puerta: un hueco limpio con el marco encendido
        door = (abs(mod(a - p1.x + 3.14159, 6.28318) - 3.14159) - p1.y) * r;
        if (door < 0.0) discard;
    }
    // el frente no es un círculo perfecto: hierve
    vec2 c = vec2(cos(a), sin(a));
    float n = soft(c * 5.0 + vec2(t * 1.3, 9.0)) * 0.5 + soft(c * 13.0 + vec2(3.0, t * 2.4)) * 0.32 + soft(c * 34.0 - t * 3.0) * 0.18;
    float d = r - R - (n - 0.5) * w * 1.1;
    float b = bayer4(ip) - 0.5;
    float k = -1.0;
    if (d < 0.0 && d > -w * 4.2) {
        // por dentro: la estela, en hebras que apuntan al centro
        float u = -d / (w * 4.2);
        float s = soft(vec2(a * 22.0 + 60.0, r / 26.0 - t * 5.0)) * 0.6 + soft(vec2(a * 61.0 + 190.0, r / 14.0 - t * 9.0)) * 0.4;
        k = (1.0 - u) * (1.0 - u) * 0.95 + (s - 0.55) * 0.95 * (1.0 - 0.5 * u);
        if (d > -w * 0.55) k = max(k, 0.80 + 0.22 * n);
    } else if (d >= 0.0 && d < w * 0.9) {
        // por fuera: lenguas
        float s = soft(vec2(a * 30.0 + 60.0, t * 7.0)) * 0.6 + soft(vec2(a * 83.0 + 200.0, t * 11.0)) * 0.4;
        k = s * 1.15 - d / (w * 0.9) * 1.2;
    }
    k *= p0.w;
    if (door < 3.0 && abs(d) < w * 1.5) { gl_FragColor = vec4(door < 1.5 ? vec3(1.0) : h3(120., 255., 220.), 1.0); return; }
    k += b * 0.08;
    if (k < 0.12) discard;
    gl_FragColor = vec4(llama(k, p0.z), k > 0.28 ? 0.92 : 0.55);
}
