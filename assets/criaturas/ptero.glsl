// Pterodáctilo de escuadrón, con gorro de aviador.
//
// p0: aleteo (-1 arriba, 1 abajo), alas plegadas 0..1, destello de golpe y color
vec3 clay(float i) { return pick(i, h3(14.,9.,15.), h3(38.,20.,28.), h3(70.,34.,38.), h3(108.,54.,48.), h3(148.,82.,60.), h3(186.,120.,80.), h3(220.,170.,118.)); }
vec3 skinw(float i) { return pick(i, h3(18.,9.,20.), h3(46.,18.,40.), h3(82.,30.,56.), h3(124.,44.,66.), h3(168.,66.,74.), h3(206.,104.,84.), h3(236.,160.,108.)); }

float cross2(vec2 a, vec2 b) { return a.x * b.y - a.y * b.x; }
// distancia (con signo, negativa adentro) a un triángulo
float tri3(vec2 p, vec2 a, vec2 b, vec2 c) {
    vec2 e0 = b - a; vec2 e1 = c - b; vec2 e2 = a - c;
    vec2 v0 = p - a; vec2 v1 = p - b; vec2 v2 = p - c;
    vec2 q0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
    vec2 q1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
    vec2 q2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
    float s = sign(cross2(e0, e2));
    vec2 d = min(min(vec2(dot(q0, q0), s * cross2(v0, e0)), vec2(dot(q1, q1), s * cross2(v1, e1))), vec2(dot(q2, q2), s * cross2(v2, e2)));
    return -sqrt(d.x) * sign(d.y);
}
void wing(vec2 p, vec2 sh, vec2 hip, float f, float fold, float far, vec2 ip, inout vec4 o) {
    // la muñeca sube y baja; la punta llega tarde
    vec2 w = sh + mix(vec2(1.0 + 5.0 * (1.0 - abs(f)), -25.0 + 42.0 * (0.5 + 0.5 * f)), vec2(10.0, -4.0), fold);
    vec2 tip = w + mix(vec2(37.0, -13.0 + 24.0 * f), vec2(30.0, 6.0), fold);
    float d = min(tri3(p, sh, w, hip), tri3(p, w, tip, hip));
    // el borde de atrás, en ondas
    vec2 m = (tip + hip) * 0.5;
    vec2 out2 = normalize(vec2(-(tip - hip).y, (tip - hip).x));
    if (dot(out2, w - m) > 0.0) out2 = -out2;
    vec2 g = p - hip;
    float l = distance(tip, hip);
    float s = dot(g, (tip - hip) / l) / l;
    float bite = dot(g, out2) + 2.2 + 3.4 * abs(sin(s * 9.42));
    d = max(d, bite);
    if (d < 0.0) {
        // venas que salen de la muñeca
        float an = atan(p.y - w.y, p.x - w.x);
        float vein = abs(fract(an * 2.6 + 0.2) - 0.5);
        float k = 4.4 - 0.050 * length(p - sh) - 1.6 * far + 1.2 * (0.5 - vein) * 2.0 - 1.0;
        if (vein < 0.07) k -= 1.4;
        vec3 c = skinw(tint(k, ip));
        if (d > -1.0) c = skinw(0.0);
        o = vec4(c, 1.0);
    }
    vec3 n; vec2 st; float d2; vec3 n2; float ao = 0.0;
    limb(p, sh, w, 3.0, 2.2, d, n, st);
    limb(p, w, tip, 2.2, 0.6, d2, n2, st);
    join(d, n, ao, d2, n2, 1.0);
    if (d < 0.0) o = vec4(d > -0.8 ? clay(0.0) : clay(tint(tone(n, ao, ip) - far * 1.5, ip)), 1.0);
    limb(p, w + vec2(-1.0, 0.0), w + vec2(-5.0, -2.0), 1.3, 0.4, d, n, st);
    if (d < 0.0) o = vec4(belly(4.0 - far), 1.0);
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    if (p1.x != 0.0) p = rot(p, -p1.x);
    float f = p0.x;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float ao = 0.0; float d2; vec3 n2; vec2 s2;
    wing(p - vec2(4.0, -2.0), vec2(0.0, -2.0), vec2(16.0, 1.5), f, p0.y, 1.0, ip, o);
    // cresta
    limb(p, vec2(-14.0, -8.0), vec2(1.0, -17.0), 3.6, 0.8, d, n, st);
    if (d < 0.0) o = vec4(d > -0.9 ? rust(0.0) : (st.x > 0.45 && st.x < 0.68 ? h3(224., 150., 58.) : rust(tint(tone(n, 0.0, ip), ip))), 1.0);
    // cola, cuerpo, cuello y cabeza
    limb(p, vec2(16.0, 2.0), vec2(25.0, 4.0 - 2.0 * f), 2.4, 0.8, d, n, st);
    limb(p, vec2(-3.0, 0.0), vec2(15.0, 2.0), 6.6, 3.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 2.0);
    limb(p, vec2(-5.0, -1.0), vec2(-13.0, -6.0), 4.2, 3.2, d2, n2, s2);
    join(d, n, ao, d2, n2, 2.5);
    limb(p, vec2(-13.0, -6.5), vec2(-20.0, -5.5), 4.8, 3.6, d2, n2, s2);
    join(d, n, ao, d2, n2, 1.6);
    if (d < 0.0) {
        float k = tone(n, ao, ip);
        k += skin(p + 60.0, k) * 0.8;
        vec3 c = dot(n.xy, vec2(-0.2, 0.98)) > 0.55 ? belly(tint(k + 1.4, ip)) : clay(tint(k, ip));
        c = rim(c, n, d);
        if (d > -0.95) c = clay(0.0);
        o = vec4(c, 1.0);
    }
    // pico: arriba y abajo
    float open = 1.2 + 1.2 * p0.y;
    limb(p, vec2(-20.0, -4.0 + open), vec2(-35.0, 0.0 + open * 2.0), 2.0, 0.5, d, n, st);
    if (d < 0.0) o = vec4(d > -0.8 ? rust(0.0) : h3(190., 104., 34.), 1.0);
    limb(p, vec2(-20.0, -6.0), vec2(-39.0, -1.0), 3.2, 0.6, d, n, st);
    if (d < 0.0) {
        float k = tone(n, 0.0, ip);
        o = vec4(d > -0.8 ? rust(0.0) : pick(tint(k, ip), h3(80.,34.,16.), h3(120.,54.,18.), h3(168.,80.,24.), h3(206.,112.,34.), h3(230.,146.,50.), h3(246.,184.,82.), h3(252.,222.,140.)), 1.0);
    }
    // gorro de cuero, goggles y ojo
    limb(p, vec2(-11.0, -9.6), vec2(-17.0, -9.6), 3.0, 2.4, d, n, st);
    if (d < 0.0 || (p.x > -13.0 && p.x < -9.6 && p.y > -10.0 && p.y < -3.0)) {
        float k = d < 0.0 ? tone(n, 0.0, ip) * 0.8 : 2.0;
        o = vec4(d > -0.8 && d < 0.0 ? rust(0.0) : pick(tint(k, ip), h3(20.,14.,18.), h3(38.,26.,26.), h3(62.,42.,34.), h3(90.,62.,44.), h3(122.,88.,58.), h3(156.,120.,80.), h3(196.,164.,116.)), 1.0);
    }
    float e = length(p - vec2(-16.6, -7.0));
    if (e < 2.9) o = vec4(e > 1.9 ? steel(p.y < -7.0 ? 6.0 : 3.0) : (p.x < -16.4 && p.y < -7.0 ? h3(255., 236., 180.) : h3(236., 130., 36.)), 1.0);
    // patas recogidas
    for (int i = 0; i < 2; i++) {
        vec2 a = vec2(12.0 + 3.0 * float(i), 4.0);
        limb(p, a, a + vec2(9.0, 4.0 - 1.5 * f), 1.8, 0.8, d, n, st);
        if (d < 0.0) o = vec4(d > -0.7 ? clay(0.0) : clay(3.0 - float(i)), 1.0);
    }
    wing(p, vec2(0.0, -2.0), vec2(16.0, 1.5), f, p0.y, 0.0, ip, o);
    if (p0.z > 0.0 && o.a > 0.0) o.rgb = mix(o.rgb, vec3(1.0), p0.z);
    gl_FragColor = o;
}
