// Triceratops con cohetes: embiste en línea recta.
//
// p0: destello de golpe
vec3 ocre(float i) { return pick(i, h3(14.,10.,16.), h3(34.,24.,30.), h3(62.,42.,40.), h3(98.,68.,52.), h3(138.,100.,66.), h3(178.,138.,88.), h3(214.,182.,126.)); }

void leg(vec2 p, vec2 hip, float ph, float far, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    float a = 0.62 * sin(ph);
    vec2 k1 = hip + rot(vec2(0.0, 11.0), a);
    vec2 k2 = k1 + rot(vec2(0.0, 10.0), a * 0.5 + 0.55 * max(0.0, cos(ph)));
    limb(p, hip, k1, 8.5, 6.0, d, n, st);
    limb(p, k1, k2, 6.0, 5.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    if (d < 0.0) {
        float k = tone(n, ao, ip) - far * 1.6;
        k += skin(p + 50.0, k) * 0.8;
        vec3 c = ocre(tint(k, ip));
        if (length(p - k2 - vec2(-2.0, 2.0)) < 5.6 && p.y > k2.y + 1.0 && fract(p.x / 3.0) > 0.35) c = belly(5.0 - far * 2.0);
        if (d > -1.0) c = ocre(0.0);
        o = vec4(c, 1.0);
    }
}
void horn(vec2 p, vec2 a, vec2 b, float r, float far, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st;
    vec2 m = (a + b) * 0.5 + vec2(1.0, 3.5);
    limb(p, a, m, r, r * 0.66, d, n, st);
    float d2; vec3 n2; vec2 s2; float ao = 0.0;
    limb(p, m, b, r * 0.66, 0.4, d2, n2, s2);
    float u = d2 < d ? 0.5 + 0.5 * s2.x : 0.5 * st.x;
    join(d, n, ao, d2, n2, 1.0);
    if (d < 0.0) {
        float k = tone(n, 0.0, ip) + 0.8 - far * 1.4;
        vec3 c = belly(tint(k - (fract(u * 7.0) < 0.22 && u < 0.6 ? 1.2 : 0.0), ip));
        if (u > 0.82) c = steel(tint(k, ip));
        if (d > -0.95) c = belly(0.0);
        o = vec4(c, 1.0);
    }
}

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    p.y -= sin(time * 26.0) * 0.9;
    vec4 o = vec4(0.0);
    float d; vec3 n; vec2 st; float ao = 0.0; float d2; vec3 n2; vec2 s2;
    float g = time * 17.0;
    jet(rot(p - vec2(26.0, -17.0), -0.04), 13.0, 6.0, time + 0.4, 1.0, ip, o);
    leg(p, vec2(-2.0, 13.0), g + 2.4, 1.0, ip, o);
    leg(p, vec2(33.0, 13.0), g + 0.6, 1.0, ip, o);
    horn(p, vec2(-24.0, -5.0), vec2(-56.0, -13.0), 4.2, 1.0, ip, o);
    // cola y cuerpo
    limb(p, vec2(40.0, 4.0), vec2(68.0, 9.0 + 2.0 * sin(time * 9.0)), 11.0, 1.6, d, n, st);
    limb(p, vec2(-4.0, 1.0), vec2(28.0, 2.0), 20.0, 18.5, d2, n2, s2);
    vec2 q = d2 < d ? p : p;
    join(d, n, ao, d2, n2, 9.0);
    if (d < 0.0) {
        float k = tone(n, ao, ip);
        k += skin(q + 50.0, k);
        float under = dot(n.xy, vec2(-0.05, 1.0));
        float band = sin(p.x * 0.27 + 2.0 * soft(p / 9.0));
        vec3 c;
        if (under > 0.60) c = belly(tint(k + 1.2 - (fract(p.x / 6.0) < 0.2 ? 1.2 : 0.0), ip));
        else c = band > 0.45 && under < 0.05 ? rust(tint(k * 0.88, ip)) : ocre(tint(k, ip));
        // cincha del cohete
        if (abs(p.x - 16.0 + 0.04 * p.y * p.y * 0.3) < 3.4) c = pick(tint(k * 0.8, ip), h3(20.,14.,18.), h3(38.,26.,26.), h3(62.,42.,34.), h3(90.,62.,44.), h3(122.,88.,58.), h3(156.,120.,80.), h3(196.,164.,116.));
        c = rim(c, n, d);
        if (d > -1.05) c = ocre(0.0);
        o = vec4(c, 1.0);
    }
    leg(p, vec2(-8.0, 14.0), g, 0.0, ip, o);
    leg(p, vec2(28.0, 14.0), g + 3.1, 0.0, ip, o);
    jet(rot(p - vec2(16.0, -11.0), -0.03), 14.0, 7.0, time, 0.0, ip, o);
    // gola: un escudo de hueso con ojos pintados
    vec2 f = rot(p - vec2(-15.0, -5.0), 0.20);
    float a = atan(f.y, f.x);
    float R = 25.0 + 2.0 * abs(sin(a * 6.0));
    float l = length(f * vec2(1.22, 1.0));
    d = l - R;
    if (d < 0.0) {
        float u = l / R;
        n = vec3(f / R * 0.7, sqrt(max(0.0, 1.0 - 0.6 * u * u)));
        float k = tone(n, 0.0, ip) + 0.2 - (u > 0.55 ? 0.0 : 1.2);
        vec3 c = u > 0.80 ? belly(tint(k + 0.4, ip)) : rust(tint(k, ip));
        float sp = abs(fract(a * 1.115) - 0.5);
        float e = length(vec2(sp * 5.6 * u * R / 4.0, (u - 0.60) * R));
        if (u < 0.80 && e < 4.6) c = e < 2.2 ? h3(20., 14., 24.) : h3(214., 146., 52.);
        if (u > 0.76 && u < 0.80) c = rust(1.0);
        c = rim(c, n, d);
        if (d > -1.05) c = ocre(0.0);
        o = vec4(c, 1.0);
    }
    // cabeza
    ao = 0.0;
    limb(p, vec2(-18.0, 4.0), vec2(-38.0, 9.0), 13.0, 8.5, d, n, st);
    limb(p, vec2(-38.0, 9.0), vec2(-50.0, 15.0), 7.5, 2.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 4.0);
    limb(p, vec2(-14.0, 9.0), vec2(-26.0, 12.0), 8.0, 6.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 3.0);
    if (d < 0.0) {
        float k = tone(n, ao, ip);
        k += skin(p + 80.0, k);
        vec3 c = ocre(tint(k, ip));
        if (p.x < -42.0) c = belly(tint(k - 0.4, ip));
        float lip = p.y - 13.0 - 0.10 * (p.x + 40.0) - 1.6 * sin((p.x + 20.0) * 0.16);
        if (abs(lip) < 0.7 && p.x < -18.0) c = ocre(0.0);
        if (length((p - vec2(-41.0, 6.0)) / vec2(2.4, 1.5)) < 1.0) c = ocre(0.0);
        // ojo
        vec2 e = p - vec2(-26.0, 3.0);
        if (length(e / vec2(4.6, 3.2)) < 1.0) c = ocre(1.0);
        if (length(e / vec2(3.1, 2.1)) < 1.0 && e.y > -0.9 - 0.3 * e.x) c = abs(e.x + 0.3) < 0.7 ? h3(14., 8., 12.) : h3(255., 120., 40.);
        c = rim(c, n, d);
        if (d > -1.05) c = ocre(0.0);
        o = vec4(c, 1.0);
    }
    horn(p, vec2(-39.0, 2.0), vec2(-48.0, -10.0), 4.0, 0.0, ip, o);
    horn(p, vec2(-24.0, -3.0), vec2(-62.0, -9.0), 5.0, 0.0, ip, o);
    if (p0.x > 0.0 && o.a > 0.0) o.rgb = mix(o.rgb, vec3(1.0), p0.x);
    gl_FragColor = o;
}
