// Un mundo de papel: hojas recortadas, una encima de otra, cada una con su sombra.
// p0.x: cuánto ha corrido.
float monte(float x, float k) {
    return (7.0 + 3.0 * k) * sin(x * 0.019 + k * 2.1) + 4.5 * sin(x * 0.047 + k * 4.0) + 2.0 * abs(fract(x / (17.0 - 2.0 * k)) - 0.5);
}
float nube(vec2 d) {
    // tres círculos y una base recta
    float a = min(min(length(d) - 11.0, length(d - vec2(13.0, 4.0)) - 8.0), length(d + vec2(13.0, -4.0)) - 7.0);
    return d.y > 8.0 ? 9.0 : a;
}
void main() {
    vec2 ip = floor(uv * size);
    float s = p0.x;
    vec3 c = mix(h3(176., 208., 232.), h3(244., 236., 214.), clamp(ip.y / size.y * 1.35, 0.0, 1.0));
    // hoja de cuaderno: renglones y margen
    if (mod(ip.y, 13.0) < 1.0) c = mix(c, h3(120., 164., 214.), 0.45);
    float mx = mod(ip.x + s * 0.06, 190.0);
    if (mx < 1.0) c = mix(c, h3(226., 96., 104.), 0.55);
    // el sol y su sombra
    vec2 so = vec2(size.x * 0.70, size.y * 0.24);
    float a = atan(ip.y - so.y, ip.x - so.x);
    float R = 21.0 + 5.0 * step(0.5, fract(a * 1.9099 + time * 0.06));
    if (length(ip - so - vec2(3.0, 5.0)) < R) c *= 0.80;
    float l = length(ip - so);
    if (l < R) c = l < 17.0 ? h3(255., 196., 92.) : h3(248., 146., 74.);
    if (abs(l - 17.0) < 0.8) c = h3(255., 230., 160.);
    // nubes colgadas de un hilo
    for (int i = 0; i < 3; i++) {
        float k = float(i);
        vec2 at = vec2(mod(60.0 + 118.0 * k - s * (0.10 + 0.05 * k), size.x + 80.0) - 40.0, size.y * (0.15 + 0.11 * k) + 2.0 * sin(time * 0.9 + k * 2.0));
        if (abs(ip.x - at.x) < 0.6 && ip.y < at.y) c = mix(c, h3(110., 120., 150.), 0.5);
        if (nube(ip - at - vec2(2.0, 4.0)) < 0.0) c *= 0.84;
        float n = nube(ip - at);
        if (n < 0.0) c = n > -1.4 ? vec3(1.0) : h3(246., 248., 250.);
    }
    // lomas: la luz viene de arriba, así que cada una le hace sombra a la de atrás
    for (int i = 0; i < 4; i++) {
        float k = float(i);
        float x = ip.x + s * (0.16 + 0.22 * k) + k * 211.0;
        float top = size.y * (0.48 + 0.125 * k) + monte(x, k);
        float d = ip.y - top;
        if (d < 0.0 && d > -6.0) c *= 0.74 + 0.26 * (-d / 6.0);
        // pinitos doblados en triángulo
        float cell = floor(x / 23.0); float tx = (fract(x / 23.0) - 0.5) * 23.0;
        float tall = hash(vec2(cell, k + 3.0)) > 0.42 && k > 0.5 ? 11.0 + 9.0 * hash(vec2(cell, k)) : 0.0;
        float base = size.y * (0.48 + 0.125 * k) + monte((cell + 0.5) * 23.0, k) + 3.0;
        float up = base - ip.y;
        vec3 hill = k < 0.5 ? h3(150., 190., 206.) : k < 1.5 ? h3(112., 176., 160.) : k < 2.5 ? h3(238., 160., 112.) : h3(96., 122., 170.);
        if (up > 0.0 && up < tall && abs(tx) < (tall - up) * 0.42) c = hill * (tx < 0.0 ? 1.12 : 0.80);
        if (d >= 0.0) {
            c = hill * (0.97 + 0.05 * hash(ip) + 0.05 * bayer4(ip));
            if (d < 1.0) c = mix(c, vec3(1.0), 0.6);
            // un doblez cada tanto
            float f = fract(x / 71.0 + d * 0.004);
            if (f < 0.014) c *= 0.86; else if (f < 0.03) c *= 1.08;
        }
    }
    gl_FragColor = vec4(min(c, vec3(1.0)), 1.0);
}
