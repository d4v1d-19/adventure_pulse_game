// Un agujero negro de bolsillo: la sombra, el anillo de luz y el disco que gira, con la mitad de
// atrás doblada por encima.
//
// p0: radio de la sombra, giro del disco, inclinación (0..1), fuerza 0..1
// p1: cuánto se comió 0..1, destello 0..1, en rojo 0..1 (el de tu reverso)
vec3 gas(float k) { return k > 0.90 ? h3(255., 254., 240.) : k > 0.74 ? h3(255., 232., 170.) : k > 0.56 ? h3(255., 184., 92.) : k > 0.38 ? h3(238., 110., 58.) : k > 0.22 ? h3(160., 46., 72.) : h3(74., 20., 74.); }
void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float t = time;
    float R = p0.x;
    vec2 q = rot(p, -p0.y) / R;
    float r = length(q);
    float tilt = mix(0.16, 0.42, p0.z);
    float b = bayer4(ip) - 0.5;
    vec4 o = vec4(0.0);
    // halo que se estira hacia adentro
    float an = atan(q.y, q.x);
    float sp = soft(vec2(an * 3.0 + 20.0 + 2.6 * log(max(r, 0.2)) + t * 1.3, 4.0)) * soft(vec2(an * 9.0 + 70.0 + 5.0 * log(max(r, 0.2)) + t * 2.6, 9.0));
    float halo = sp * 1.9 * exp(-(r - 1.0) * 0.85) * p0.w;
    if (r > 1.0 && halo + b * 0.2 > 0.30) o = vec4(mix(h3(86., 34., 132.), h3(190., 110., 220.), clamp(halo * 1.2 - 0.3, 0.0, 1.0)), 0.62);
    // el disco: por detrás se ve doblado, como un arco por encima y otro por debajo
    float back = length(vec2(q.x, q.y));
    float arc = abs(back - (1.36 + 0.10 * sin(an)));
    if (arc < 0.17) {
        float s = soft(vec2(an * 8.0 + 30.0 - t * 5.0, back * 9.0));
        float k = (1.0 - arc / 0.17) * 0.72 + s * 0.42 + 0.20 * cos(an + 0.4);
        if (k > 0.18) o = vec4(gas(k + b * 0.1), 1.0);
    }
    if (r < 1.0) o = vec4(h3(4., 2., 10.), 1.0);
    // el anillo de fotones
    if (abs(r - 1.06) < 0.045 + 0.7 / R) o = vec4(gas(0.86 + 0.14 * sin(an * 2.0 + t)), 1.0);
    // la mitad de adelante cruza por el frente
    vec2 e = vec2(q.x, q.y / tilt);
    float er = length(e);
    if (er > 1.20 && er < 3.05 && (q.y > -0.02 || er > 1.75 || r > 1.12)) {
        float ea = atan(e.y, e.x);
        float s = soft(vec2(ea * 5.0 + 40.0 - t * 4.4 / er, er * 7.0)) * 0.6 + soft(vec2(ea * 13.0 + 90.0 - t * 7.0 / er, er * 17.0)) * 0.4;
        float k = (1.0 - (er - 1.20) / 1.85) * 0.86 + (s - 0.5) * 0.70 + 0.22 * cos(ea + 0.3);
        // por detrás de la sombra no se ve
        if (!(q.y < 0.0 && r < 1.10) && k > 0.16) o = vec4(gas(k + b * 0.1), k > 0.34 ? 1.0 : 0.7);
    }
    if (o.a < 0.05) discard;
    if (p1.z > 0.0) {
        float l = dot(o.rgb, vec3(0.34, 0.50, 0.16));
        o.rgb = mix(o.rgb, mix(vec3(0.30, 0.0, 0.10), vec3(1.0, 0.24, 0.34), clamp(l * 1.5, 0.0, 1.0)) + vec3(max(l - 0.72, 0.0) * 2.4), p1.z * step(0.04, l));
    }
    gl_FragColor = vec4(mix(o.rgb, vec3(1.0), p1.y), o.a * p0.w);
}
