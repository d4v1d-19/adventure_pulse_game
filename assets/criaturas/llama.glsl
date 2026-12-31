// Un chorro de fuego: une cada llamarada con la siguiente, así que se ve justo donde quema.
// p0: cuántos puntos, hacia dónde sopla (x, y). pts: (x, y, radio, calor); calor negativo = empieza
// otro chorro.
void main() {
    vec2 ip = floor(uv * size);
    float D = 99.0; float hot = 0.0; float R = 1.0;
    vec4 a = pts[0];
    for (int i = 0; i < 27; i++) {
        if (float(i + 1) >= p0.x) break;
        vec4 b = pts[i + 1];
        if (b.w >= 0.0) {
            vec2 ab = b.xy - a.xy;
            float t = clamp(dot(ip - a.xy, ab) / max(dot(ab, ab), 0.01), 0.0, 1.0);
            float r = mix(a.z, b.z, t);
            float d = length(ip - a.xy - ab * t) - r;
            if (d < D) { D = d; R = r; hot = mix(abs(a.w), b.w, t); }
        }
        a = b;
    }
    if (D > 9.0) discard;
    vec2 dir = p0.yz;
    vec2 q = vec2(dot(ip, dir), dot(ip, vec2(-dir.y, dir.x)));
    // la turbulencia corre con el chorro, más rápido que él
    float n = 0.62 * soft(vec2(q.x * 0.115 - time * 21.0, q.y * 0.20)) + 0.38 * soft(vec2(q.x * 0.27 - time * 34.0, q.y * 0.37 + 7.0));
    float e = D - 1.0 - 0.22 * R + (n - 0.40) * (2.6 + 1.10 * R);
    if (e > 0.0) discard;
    float k = clamp(-e / (R + 1.5), 0.0, 1.3) * 1.15 + hot * 1.15 + (n - 0.5) * 0.35 + (bayer4(ip) - 0.5) * 0.30;
    vec4 c = k > 1.95 ? vec4(h3(255., 252., 226.), 1.0)
           : k > 1.55 ? vec4(h3(255., 224., 108.), 1.0)
           : k > 1.12 ? vec4(h3(255., 160., 44.), 1.0)
           : k > 0.72 ? vec4(h3(238., 92., 30.), 1.0)
           : k > 0.42 ? vec4(h3(170., 38., 34.), 0.92)
           : vec4(h3(66., 24., 40.), 0.62);
    // en el mundo de tinta va en negro: allá el rojo es peligro
    c.rgb = mix(c.rgb, vec3(dot(c.rgb, vec3(0.34, 0.50, 0.16)) * 1.1), step(0.5, p0.w));
    gl_FragColor = c;
}
