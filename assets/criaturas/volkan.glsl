// Volkán, la montaña que camina: medio dinosaurio, medio volcán.
//
// p0: cabeza (xy, desde el cuerpo), boca 0..1, furia 0..1
// p1: destello 0..1, aliento 0..1, corazón al aire 0..1, enfriado 0..1
// p2: sus tres placas (1 entera, 0 rota), erupción 0..1
// pts 0 y 1: codo y puño de adelante; 2 y 3: los de atrás; 4..13: cola (x, y, radio)
// pts 0, z: cuánto se levanta sobre las patas de atrás (radianes); w: qué se dibuja (0 todo, 1 sin lo que
// va delante de un cuello agarrado, 2 solo el brazo cercano, 3 solo los dedos de la otra mano)
// pts 1 y 3, z: la mano (0 puño que pisa, 1 garra abierta, 2 agarrando un cuello, 3 la que agarra por
// detrás: de ese cuello solo asoman los dedos); w: hacia dónde apunta, o cómo va el cuello
//
// Se dibuja de adelante hacia atrás: en cuanto algo cubre el píxel, lo de más atrás ya no se calcula.
// `sh` recuerda qué tan cerca quedó lo de adelante, para que su sombra caiga sobre lo que sigue.
uniform sampler2D Skin;

vec3 basalt(float i) { return pick(i, h3(14.,10.,20.), h3(31.,23.,38.), h3(53.,41.,57.), h3(82.,64.,76.), h3(118.,96.,99.), h3(161.,138.,129.), h3(214.,194.,170.)); }
// la misma roca, alumbrada desde abajo por su propia lava
vec3 ember(float i) { return pick(i, h3(16.,9.,18.), h3(38.,16.,26.), h3(68.,24.,30.), h3(106.,37.,32.), h3(152.,60.,36.), h3(204.,98.,44.), h3(246.,160.,74.)); }
vec3 glass(float i) { return pick(i, h3(10.,8.,20.), h3(21.,17.,42.), h3(36.,31.,68.), h3(58.,53.,102.), h3(98.,96.,152.), h3(166.,170.,214.), h3(240.,244.,255.)); }
vec3 moss(float i) { return pick(i, h3(12.,20.,20.), h3(20.,38.,26.), h3(34.,60.,30.), h3(56.,88.,36.), h3(88.,120.,46.), h3(130.,156.,66.), h3(184.,196.,104.)); }
vec3 bone2(float i) { return pick(i, h3(30.,20.,26.), h3(62.,42.,42.), h3(102.,74.,60.), h3(142.,110.,80.), h3(184.,152.,106.), h3(220.,196.,146.), h3(248.,236.,200.)); }
vec3 magma(float k) { return k > 0.92 ? h3(255., 252., 214.) : k > 0.76 ? h3(255., 222., 96.) : k > 0.56 ? h3(255., 154., 40.) : k > 0.36 ? h3(238., 84., 28.) : k > 0.18 ? h3(168., 38., 34.) : h3(96., 20., 34.); }

bool near(vec2 p, vec2 c, float r) { p -= c; return dot(p, p) < r * r; }
// la roca ya tallada (`piel.png`): relieve, distancia a la grieta, número de laja y por dónde va la lava
// cuánto musgo lleva lo que se está dibujando
float WILD = 1.0;
vec4 rock(vec2 q) { return texture2D(Skin, (mod(floor(q), 256.0) + 0.5) / vec2(256.0, 512.0)); }
float relief(vec4 r) { return (r.r - 0.5) * 6.0; }

// La piel de roca. `q` va pegado a cada parte pero nunca gira: así ningún píxel se deforma.
vec3 stone(vec4 r, vec3 n, float d, float ao, float dark, float hot, vec2 ip) {
    float cool = p1.w;
    float fury = p0.w;
    float rel = relief(r);
    float e = r.g * 16.0;
    float l = dot(n, normalize(LIT)) * 0.5 + 0.5;
    float k = 0.55 + l * l * 4.7 - ao * 1.3 - dark;
    k += rel * clamp(0.40 + 0.16 * k, 0.30, 0.95);
    vec3 c = basalt(tint(k, ip));
    float live = 1.0 - smoothstep(0.0, 0.8, cool);
    // lo que mira hacia abajo recibe el resplandor de la lava
    float under = (n.y * 0.75 + 0.25) * (2.3 + 1.1 * fury) * live + rel * 0.55 - ao * 0.8;
    if (under + (bayer4(ip) - 0.5) * 1.3 > k + 0.35) c = ember(tint(under, ip));
    // musgo: lleva millones de años dormido
    float grow = -n.y * 0.95 + (r.b - 0.5) * 0.85 + (r.a - 0.5) * 0.7 + cool * 1.05 - 0.22 * fury + (hash(ip) - 0.5) * 0.10;
    grow = grow * WILD - (1.0 - WILD) * (1.0 - cool);
    if (grow > 0.74 && e > 1.3) {
        // en matas: cada una con su copete claro y su sombra abajo
        vec2 mt = floor(ip / vec2(3.0, 2.0));
        float tuft = hash(mt + vec2(0.0, 7.0));
        c = moss(tint(k * 0.72 + rel * 0.35 + (tuft > 0.72 ? 1.2 : tuft < 0.25 ? -0.8 : 0.0) + (grow > 0.84 ? 0.2 : -1.0), ip));
    }
    // magma: corre por algunas grietas; con la furia, por casi todas
    float open = (1.0 - smoothstep(0.34 + 0.20 * fury, 0.44 + 0.24 * fury, r.a)) * hot * live;
    if (open > 0.05) {
        float run = 0.78 + 0.22 * sin(time * 2.6 + r.a * 26.0 + r.b * 5.0);
        float w = (1.1 + 1.0 * fury) * open;
        if (e < w) c = magma(run * (1.12 - 0.62 * e / w));
        else if (e < w + 1.1) c = h3(128., 32., 30.);
        else if (e < w + 5.0) c = mix(c, ember(clamp(k + 1.6, 1.0, 6.0)), open * step(bayer4(ip), 1.0 - (e - w - 1.1) / 4.0) * 0.75);
    }
    // el filo: oscuro abajo, encendido por el sol a la izquierda
    c = rim(c, n, d);
    if (d > -1.05) c = basalt(0.0);
    return c;
}

// vidrio volcánico: garras, puntas de cuerno, espinas
void shard(vec2 p, vec2 a, vec2 b, float ra, float rb, float far, vec2 ip, inout vec4 o) {
    float d; vec3 n; vec2 st;
    limb(p, a, b, ra, rb, d, n, st);
    if (d > 0.0) return;
    // dos caras y un filo: es piedra partida, no un cilindro
    float k = st.y < -0.12 ? 4.6 : st.y < 0.30 ? 3.0 : 1.7;
    if (abs(st.y + 0.12) < 0.14) k = 6.0;
    k = k - far * 1.5 + (st.x > 0.8 ? 0.8 : 0.0);
    o = vec4(d > -1.0 ? glass(0.0) : glass(clamp(floor(k + bayer4(ip) * 0.5), 1.0, 6.0)), 1.0);
}

// una de sus placas: vidrio volcánico con lava detrás; rota, es un boquete
void plate(vec2 p, vec2 c, float r, float whole, vec2 ip, inout vec4 o) {
    vec2 q = p - c;
    if (dot(q, q) > (r + 7.0) * (r + 7.0)) return;
    float a = atan(q.y, q.x);
    float an = 1.0472;
    float f = mod(a + 0.3 + an * 0.5, an) - an * 0.5;
    float d = length(q) * cos(f) - r * 0.87;
    float hot = 1.0 - smoothstep(0.0, 0.8, p1.w);
    if (d > 5.0) return;
    if (whole <= 0.0) {
        // boquete con lava que hierve
        float e = length(q) - r * (0.80 + 0.22 * hash(vec2(floor(a * 3.0), c.x)));
        if (e < 0.0) {
            float b = soft(q / 6.0 + vec2(0.0, time * 1.4)) * 0.6 + 0.65 * (-e / r) + 0.10;
            // y cuando se enfría, una laguna
            vec3 pool = q.y < -r * 0.30 ? basalt(1.0) : hash(vec2(floor(q.y / 2.0), floor(q.x / 7.0 + time))) > 0.86 ? h3(190., 236., 226.) : mix(h3(34., 110., 132.), h3(70., 168., 160.), clamp(-q.y / r + 0.3, 0.0, 1.0));
            o = vec4(mix(pool, magma(b), hot), 1.0);
        } else if (e < 3.0) o = vec4(mix(basalt(1.0), h3(196., 60., 30.), 0.7 * hot), 1.0);
        return;
    }
    // el engaste: un aro de basalto con remaches de piedra
    if (d > 0.0) {
        float k = d > 3.9 ? 0.0 : dot(q, vec2(-0.55, -0.80)) > 0.0 ? (d > 2.6 ? 6.0 : 4.0) : (d > 2.6 ? 3.0 : 1.0);
        if (d < 1.0) k = 0.0;
        o = vec4(basalt(k), 1.0);
        return;
    }
    // facetas del vidrio
    float sec = floor((a + 0.3 + an * 0.5) / an);
    float lit = dot(vec2(cos(sec * an - 0.3), sin(sec * an - 0.3)), vec2(-0.55, -0.80));
    float k = 2.6 + 2.4 * lit;
    if (d > -1.6 && lit > 0.0) k += 1.6;
    bool table = d < -r * 0.40;
    if (table) k = 3.0 + (q.y + q.x * 0.5 < -3.0 ? 1.0 : 0.0) - (q.y > r * 0.24 ? 1.0 : 0.0);
    if (!table && d < -r * 0.40 + 1.2) k = lit > 0.0 ? 2.0 : 5.0;
    vec3 v = glass(tint(k, ip));
    vec2 gl = q - vec2(-0.30, -0.34) * r;
    if (abs(gl.x + gl.y) < 1.6 && abs(gl.x - gl.y) < 8.0) v = glass(6.0);
    // grietas conforme se rompe
    float e = rock(q * 1.7 + c + 40.0).g * 16.0;
    float pulse = 0.72 + 0.28 * sin(time * 4.0 + c.x);
    if (e < 0.4 + 4.5 * (1.0 - whole)) v = mix(basalt(1.0), magma(min((0.55 + 0.5 * (1.0 - whole)) * pulse + 0.2, 0.90)), hot);
    else if (table) v = mix(v, h3(255., 130., 50.), 0.30 * pulse * hot);
    o = vec4(v, 1.0);
}

vec2 mid2(vec2 a, vec2 b) { return floor((a + b) * 0.5); }

// La mano. Cerrada es un puño con nudillos que hace de pata; abierta, una garra de cuatro dedos.
void hand(vec2 p, vec2 h, float open, float aim, float far, vec2 ip, inout vec4 o, inout float sh) {
    vec2 q = p - h;
    if (dot(q, q) > 92.0 * 92.0) return;
    float d; vec3 n; vec2 st; float ao = 0.0; float d2; vec3 n2; vec2 s2;
    vec4 r = rock(q + 80.0 + far * 60.0);
    float jag = relief(r) * 0.35;
    if (open < 0.5) {
        if (q.y > 28.5) return;
        // uñas de vidrio, por delante de todo
        for (int i = 0; i < 4; i++) {
            float fi = float(i);
            vec2 a = vec2(-31.0 + 15.0 * fi, 17.0 + (i == 0 ? -1.0 : 1.5));
            shard(q, a, a + vec2(-10.0, 11.0), 6.2, 0.8, far, ip, o);
        }
        if (o.a > 0.5) { sh = -1.0; return; }
        // nudillos: cuatro peñascos en fila
        for (int i = 0; i < 4; i++) {
            float fi = float(i);
            vec2 a = vec2(-25.0 + 15.5 * fi, 9.0 + (i == 0 ? 2.0 : 0.0));
            limb(q, a, a + vec2(1.0, 11.0), 11.0, 10.0, d, n, st);
            d += jag;
            if (d < 0.0) { o = vec4(stone(r, n, d, 0.0, far * 1.3, 0.5, ip), 1.0); sh = min(sh, d); return; }
            ao = max(ao, 1.0 - d / 5.0);
        }
        limb(q, vec2(-10.0, -10.0), vec2(14.0, 4.0), 27.0, 24.0, d, n, st);
        d += jag;
        if (d < 0.0) { o = vec4(stone(r, n, d, clamp(ao, 0.0, 1.0) * 0.8, far * 1.3, 0.9, ip), 1.0); sh = min(sh, d); }
        return;
    }
    // abierta: se arma en su propio marco y se gira
    float ca = cos(aim); float sa = sin(aim);
    vec2 g = vec2(q.x * ca + q.y * sa, -q.x * sa + q.y * ca);
    float bd = 1e4;
    if (open > 2.5 && pts[0].w < 1.5) {
        // por detrás del cuello solo se ve la palma
        limb(q, vec2(0.0, -20.0), vec2(0.0, 20.0), 25.0, 24.0, d, n, st);
        d += jag;
        if (d < 0.0) { o = vec4(stone(r, n, d, 0.5, far, 1.0, ip), 1.0); sh = min(sh, d); }
        return;
    }
    if (open > 1.5) {
        // agarrando: x corre a lo largo del cuello (hacia la cabeza) y va de su lado (-) al otro
        bool back = open > 2.5;
        g.y = -g.y;
        // el pulgar aprieta del lado de la cabeza
        limb(g, vec2(35.0, -26.0), vec2(37.0, 3.0), 11.0, 8.5, d, n, st);
        shard(g, vec2(37.0, 4.0), vec2(35.0, 17.0), 6.0, 0.8, far, ip, o);
        if (o.a > 0.5) { sh = -1.0; return; }
        d += jag;
        if (d < 0.0 && !back) {
            n = vec3(n.x * ca + n.y * sa, n.x * sa - n.y * ca, n.z);
            o = vec4(stone(r, n, d, 0.0, far, 0.5, ip), 1.0); sh = min(sh, d); return;
        }
        bd = d;
        for (int i = 0; i < 4; i++) {
            float x = 22.0 - 15.5 * float(i);
            float tight = 1.2 * sin(time * 9.0 + float(i) * 1.7);
            if (back) {
                // los dedos dan la vuelta y clavan las uñas de frente
                shard(g, vec2(x, -2.0 + tight), vec2(x - 2.0, -17.0 + tight), 5.6, 0.7, 0.0, ip, o);
                if (o.a > 0.5) { sh = -1.0; return; }
                limb(g, vec2(x, 21.0), vec2(x, 2.0 + tight), 9.0, 7.6, d, n, st);
            } else {
                // dos falanges cruzan el cuello y se pierden del otro lado
                limb(g, vec2(x, 2.0), vec2(x, 17.0 + tight), 9.2, 8.0, d, n, st);
                limb(g, vec2(x, -20.0), vec2(x, 1.0), 10.6, 9.4, d2, n2, s2);
                if (d2 < d) { d = d2; n = n2; bd = min(bd, abs(g.y - 2.0)); }
            }
            d += jag * 0.7;
            if (d < 0.0) {
                n = vec3(n.x * ca + n.y * sa, n.x * sa - n.y * ca, n.z);
                // al dar la vuelta se oscurece
                float turn = back ? smoothstep(12.0, 26.0, g.y) : smoothstep(10.0, 24.0, g.y);
                float fold = back ? 0.0 : clamp(1.0 - abs(g.y - 2.5) / 2.2, 0.0, 1.0);
                o = vec4(stone(rock(q + 80.0 + 31.0 * float(i)), n, d, max(fold, clamp(1.0 - bd / 3.0, 0.0, 1.0)), far + turn * 1.6 - 0.3, 0.7, ip), 1.0);
                sh = min(sh, d);
                return;
            }
            bd = min(bd, d);
        }
        if (back) return;
        // el dorso
        limb(g, vec2(-20.0, -34.0), vec2(20.0, -32.0), 20.0, 19.0, d, n, st);
        d += jag;
        if (d < 0.0) {
            n = vec3(n.x * ca + n.y * sa, n.x * sa - n.y * ca, n.z);
            o = vec4(stone(r, n, d, clamp(1.0 - bd / 7.0, 0.0, 1.0), far, 1.0, ip), 1.0);
            sh = min(sh, d);
        }
        return;
    }
    // cuatro dedos y un pulgar, de adelante hacia atrás
    for (int i = 0; i < 5; i++) {
        float fi = float(i);
        bool th = i == 4;
        vec2 a = th ? vec2(6.0, 24.0) : vec2(-15.0 - 3.0 * (fi - 1.5) * (fi - 1.5) * -0.6, -22.0 + 14.5 * fi);
        vec2 b = a + (th ? vec2(-17.0, 13.0) : vec2(-22.0, (fi - 1.5) * 5.5)) * open;
        vec2 c = b + (th ? vec2(-15.0, 0.0) : vec2(-14.0, 7.0 - (fi - 1.5) * 1.5)) * open;
        vec2 t2 = c + normalize(c - b + vec2(0.0, 6.0)) * 15.0;
        shard(g, c, t2, 6.4, 0.7, far, ip, o);
        if (o.a > 0.5) { sh = -1.0; return; }
        limb(g, a, b, 10.5, 9.0, d, n, st);
        limb(g, b, c, 9.6, 7.4, d2, n2, s2);
        // la coyuntura se marca
        ao = 0.0;
        join(d, n, ao, d2, n2, 2.0);
        d += jag;
        if (d < 0.0) {
            n = vec3(n.x * ca - n.y * sa, n.x * sa + n.y * ca, n.z);
            o = vec4(stone(r, n, d, clamp(1.0 - bd / 4.0, 0.0, 1.0) * 0.9, far * 1.3, 0.6, ip), 1.0);
            sh = min(sh, d);
            return;
        }
        bd = min(bd, d);
    }
    limb(g, vec2(-8.0, -6.0), vec2(8.0, 4.0), 25.0, 24.0, d, n, st);
    d += jag;
    if (d < 0.0) {
        n = vec3(n.x * ca - n.y * sa, n.x * sa + n.y * ca, n.z);
        o = vec4(stone(r, n, d, clamp(1.0 - bd / 6.0, 0.0, 1.0), far * 1.3, 1.0, ip), 1.0);
        sh = min(sh, d);
    }
}

// brazo: hombro de peñasco, codo y antebrazo con púas
void fore(vec2 p, vec2 s, vec2 e, vec4 h, float far, vec2 ip, inout vec4 o, inout float sh) {
    if (!near(p, (s + h.xy) * 0.5, distance(s, h.xy) * 0.5 + 92.0)) return;
    hand(p, h.xy, h.z, h.w, far, ip, o, sh);
    if (o.a > 0.5) return;
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    vec2 dir = normalize(h.xy - e);
    vec2 side = vec2(dir.y, -dir.x);
    if (side.x < 0.0) side = -side;
    // antebrazo
    vec2 wr = h.xy - dir * 14.0;
    if (h.z > 1.5) wr = h.xy + vec2(-sin(h.w), cos(h.w)) * 40.0;
    vec4 r = rock(p - floor(h.xy) + far * 90.0);
    float jag = relief(r) * 0.45;
    limb(p, e, wr, 32.0, 25.0, d, n, st);
    d += jag;
    float hs = clamp(1.0 - sh / 9.0, 0.0, 1.0) * step(0.0, sh);
    if (d < 0.0) { o = vec4(stone(r, n, d, hs, far * 1.3 + 0.2, 1.0 - 0.3 * far, ip), 1.0); sh = min(sh, d); return; }
    // púas detrás del antebrazo
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        vec2 a = mix(e, wr, 0.02 + 0.32 * fi) + side * 22.0;
        shard(p, a, a + side * (24.0 - 4.0 * fi) - dir * 15.0, 9.0, 0.8, far, ip, o);
        if (o.a > 0.5) { sh = min(sh, -1.0); return; }
    }
    sh = min(sh, d);
    // la hombrera: tres lajas encimadas; cada una le hace sombra a la de abajo
    r = rock(p - floor(s) + 150.0 + far * 70.0);
    jag = relief(r) * 0.5;
    float over = 0.0;
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        vec2 c = s + vec2(2.0 - 2.0 * fi, -20.0 + 14.0 * fi);
        vec2 v = (p - c) / vec2(46.0 - 4.0 * fi, 30.0);
        float l = length(v);
        d2 = (l - 1.0) * 29.0 + jag;
        if (d2 < 0.0) {
            n2 = normalize(vec3(v.x * 0.95, v.y * 0.9 - 0.28, sqrt(max(0.06, 1.0 - l * l))));
            o = vec4(stone(rock(p - floor(c) + 150.0 + 37.0 * fi + far * 70.0), n2, d2, over, far * 1.3 - 0.35 + 0.30 * fi, 0.8, ip), 1.0);
            sh = min(sh, d2);
            return;
        }
        over = clamp(1.0 - d2 / 7.0, 0.0, 1.0);
    }
    // y el brazo que asoma debajo
    vec2 m = mid2(s, e);
    r = rock(p - m + 30.0 + far * 40.0);
    limb(p, s, e, 44.0, 31.0, d2, n2, s2);
    d2 += relief(r) * 0.45;
    if (d2 < 0.0) { o = vec4(stone(r, n2, d2, clamp(1.0 - d / 10.0, 0.0, 1.0), far * 1.3 + 0.5, 1.0 - 0.3 * far, ip), 1.0); }
    sh = min(sh, d2);
}

// pata de atrás: muslo, canilla y pie con tres dedos
void hind(vec2 p, vec2 hip, float far, vec2 ip, inout vec4 o, inout float sh) {
    if (p.x < hip.x - 82.0 || p.x > hip.x + 82.0 || p.y < hip.y - 72.0) return;
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2;
    vec2 ft = vec2(hip.x - 6.0, 134.0);
    vec2 kn = vec2(hip.x - 28.0, hip.y + 44.0);
    vec2 q = p - ft;
    if (q.y > 16.5) return;
    for (int i = 0; i < 3; i++) {
        vec2 a = vec2(-30.0 + 17.0 * float(i), 8.0);
        shard(q, a, a + vec2(-11.0, 8.0), 6.5, 0.8, far, ip, o);
        if (o.a > 0.5) { sh = min(sh, -1.0); return; }
    }
    vec4 r = rock(q + 190.0 + far * 50.0);
    float jag = relief(r) * 0.4;
    float ao = 0.0;
    for (int i = 0; i < 3; i++) {
        vec2 a = vec2(-24.0 + 17.0 * float(i), 5.0);
        limb(q, a, a + vec2(2.0, 5.0), 11.5, 10.0, d, n, st);
        d += jag;
        if (d < 0.0) { o = vec4(stone(r, n, d, 0.0, far * 1.3 + 0.2, 0.4, ip), 1.0); sh = min(sh, d); return; }
        ao = max(ao, 1.0 - d / 5.0);
    }
    limb(p, kn + vec2(4.0, 6.0), ft + vec2(6.0, 0.0), 31.0, 24.0, d, n, st);
    d += jag;
    if (d < 0.0) { o = vec4(stone(r, n, d, clamp(ao, 0.0, 1.0), far * 1.3 + 0.3, 1.0, ip), 1.0); sh = min(sh, d); return; }
    // el muslo es una laja enorme
    r = rock(p - floor(hip) + 15.0 + far * 100.0);
    limb(p, hip, kn, 54.0, 39.0, d2, n2, s2);
    d2 += relief(r) * 0.5;
    if (d2 < 0.0) o = vec4(stone(r, n2, d2, clamp(1.0 - d / 9.0, 0.0, 1.0), far * 1.3, 0.8 - 0.3 * far, ip), 1.0);
    sh = min(sh, min(d, d2));
}

// un cuerno en tres tramos, con surcos y punta de vidrio
void horn(vec2 p, vec2 b, float s, float far, vec2 ip, inout vec4 o) {
    if (p.x > b.x + 18.0 || p.x < b.x - 108.0 || p.y > b.y + 18.0 || p.y < b.y - 62.0) return;
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0;
    vec2 a = b + vec2(-22.0, -32.0) * s;
    vec2 c = b + vec2(-60.0, -44.0) * s;
    vec2 e = b + vec2(-99.0, -28.0) * s;
    limb(p, b, a, 14.0 * s, 11.0 * s, d, n, st);
    float along = st.x * 0.33;
    limb(p, a, c, 11.0 * s, 7.0 * s, d2, n2, s2);
    if (d2 < d) { along = 0.33 + s2.x * 0.33; st = s2; }
    join(d, n, ao, d2, n2, 3.0);
    limb(p, c, e, 7.0 * s, 0.7, d2, n2, s2);
    if (d2 < d) { along = 0.66 + s2.x * 0.34; st = s2; }
    join(d, n, ao, d2, n2, 2.0);
    if (d < 0.0) {
        float k = tone(n, 0.0, ip) * 1.02 + 0.5 - far * 1.7;
        float ring = fract(along * 13.0 + 0.10 * st.y);
        k += ring < 0.20 ? -1.7 : ring < 0.38 ? 0.8 : 0.0;
        vec3 v = along > 0.74 ? glass(tint(k + 0.5, ip)) : bone2(tint(k, ip));
        if (along > 0.70 && along < 0.74) v = basalt(1.0);
        if (d > -1.05) v = basalt(0.0);
        o = vec4(rim(v, n, d), 1.0);
    }
}

// ¿de qué lado de la recta a→b cae p? (positivo: adentro, para polígonos en el sentido del reloj)
float cut2(vec2 p, vec2 a, vec2 b) { vec2 u = b - a; return (u.x * (p.y - a.y) - u.y * (p.x - a.x)) / length(u); }

// la línea del labio: se levanta en una mueca
float lip(float x) { return 17.0 + 2.6 * sin(x * 0.085 + 0.6) - 3.0 * smoothstep(-6.0, 14.0, x); }

void skull(vec2 h, float jaw, float fury, float breath, float cool, vec2 ip, inout vec4 o, inout float sh) {
    float d; vec3 n; vec2 st; float d2; vec3 n2; vec2 s2; float ao = 0.0; float t = time;
    float live = 1.0 - smoothstep(0.0, 0.8, cool);
    // dos cuernos cortos sobre la nariz
    for (int i = 0; i < 2; i++) {
        float fi = float(i);
        vec2 a = vec2(-55.0 + 17.0 * fi, -9.0 - 5.0 * fi);
        limb(h, a, a + vec2(-15.0 + 7.0 * fi, -25.0 + 10.0 * fi), 9.5 - 2.5 * fi, 0.8, d2, n2, s2);
        if (d2 < 0.0) {
            float k = tone(n2, 0.0, ip) + 0.4 + (fract(s2.x * (5.0 - 2.0 * fi)) < 0.25 ? -1.6 : 0.0);
            o = vec4(d2 > -1.05 ? basalt(0.0) : rim(s2.x > 0.6 ? glass(tint(k + 0.4, ip)) : bone2(tint(k, ip)), n2, d2), 1.0);
            return;
        }
    }
    vec4 r = rock(h + 300.0);
    // la ceja: una laja que baja hacia la nariz y le hace sombra al ojo
    float b1 = min(min(cut2(h, vec2(-50.0, -9.0), vec2(-40.0, -19.0)), cut2(h, vec2(-40.0, -19.0), vec2(0.0, -37.0))),
        min(cut2(h, vec2(0.0, -37.0), vec2(14.0, -25.0)), min(cut2(h, vec2(14.0, -25.0), vec2(-16.0, -11.5)), cut2(h, vec2(-16.0, -11.5), vec2(-50.0, -9.0)))));
    b1 += relief(r) * 0.12;
    if (b1 > 0.0) {
        float top = cut2(h, vec2(-46.0, -14.0), vec2(6.0, -31.0));
        float k = top < 0.0 ? 5.2 : 2.9;
        if (abs(top) < 0.7) k = 6.0;
        k += relief(r) * 0.40;
        vec3 c = basalt(tint(k, ip));
        if (r.g * 16.0 < 0.8 + fury && r.a < 0.45 && live > 0.4) c = magma(0.62);
        o = vec4(b1 < 1.05 ? basalt(0.0) : c, 1.0);
        return;
    }
    // el ojo: una brasa al fondo de una cueva, con el párpado en diagonal
    vec2 e = h - vec2(-24.0, -5.0);
    float roof = e.y + 3.4 + 0.34 * e.x;
    float sill = 5.6 - e.y - 0.022 * e.x * e.x - 0.10 * e.x;
    float eye = min(roof, sill);
    if (eye > -2.6 && abs(e.x) < 17.0) {
        vec3 c = basalt(0.0);
        if (cool < 0.45) {
            if (eye > 0.6 && abs(e.x) < 14.0) {
                float g = 1.0 - abs(e.x + 1.0) / 15.0;
                c = magma(0.36 + 0.66 * g + 0.07 * sin(t * 3.0));
                if (abs(e.x + 2.0 - 0.18 * e.y) < 1.1) c = h3(40., 6., 14.);
            } else if (eye > -1.0) c = h3(122., 30., 30.);
        }
        o = vec4(c, 1.0);
        return;
    }
    // colmillos de arriba, por fuera del labio
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float big = i == 5 ? 1.0 : i == 3 ? 0.45 : 0.0;
        float x = -10.0 - 8.4 * fi;
        vec2 a = vec2(x, lip(x) - 1.5);
        limb(h, a, a + vec2(-1.5 - 2.5 * big, 7.5 + 12.0 * big), 3.9 + 1.8 * big, 0.4, d2, n2, s2);
        if (d2 < 0.0) {
            // la luz les pega de la izquierda
            float k = s2.y > 0.15 ? 6.0 : s2.y > -0.45 ? 5.0 : 3.0;
            o = vec4(d2 > -0.95 ? basalt(0.0) : bone2(k), 1.0);
            return;
        }
    }
    // cráneo, hocico y pómulo
    limb(h, vec2(12.0, -4.0), vec2(-26.0, -1.0), 33.0, 25.0, d, n, st);
    limb(h, vec2(-26.0, -1.0), vec2(-62.0, 3.0), 25.0, 16.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 7.0);
    d += relief(r) * 0.32;
    float ly = lip(h.x);
    if (d < 0.0 && h.y < ly) {
        // el hocico tiene lomo: una cara mira al cielo y la otra al frente
        float edge = h.y + 7.0 + 0.16 * h.x;
        if (h.x < -16.0) n = normalize(mix(n, edge < 0.0 ? vec3(-0.30, -0.95, 0.35) : vec3(-0.30, 0.10, 0.75), 0.60 * smoothstep(-16.0, -30.0, h.x)));
        // el pómulo es otra peña
        vec2 ck = (h - vec2(6.0, 7.0)) / vec2(19.0, 13.0);
        float cl = length(ck);
        float fold = 0.0;
        if (cl < 1.0) n = normalize(vec3(ck * vec2(0.8, 0.9) - vec2(0.0, 0.25), sqrt(max(0.1, 1.0 - cl * cl))));
        else fold = clamp(1.0 - (cl - 1.0) * 5.0, 0.0, 1.0) * step(0.0, ck.y + 0.3);
        // sombra que tira la ceja, y la del labio
        float drop = h.x < 8.0 && h.x > -50.0 ? clamp(1.0 - (h.y + 8.0 + 0.30 * h.x + 4.0) / 9.0, 0.0, 1.0) : 0.0;
        vec3 c = stone(r, n, d, max(ao, fold), drop * 1.7 + smoothstep(ly - 7.0, ly, h.y) * 0.8, 0.75, ip);
        if (h.y > ly - 1.1) c = basalt(0.0); else if (h.y > ly - 2.3) c = basalt(h.x < -8.0 ? 5.0 : 3.0);
        // surcos del gruñido
        for (int i = 0; i < 3; i++) {
            float x = h.x + 34.0 + 7.0 * float(i) + 0.55 * (h.y - 8.0);
            if (abs(x) < 0.8 && h.y > 3.0 + 1.5 * float(i) && h.y < ly - 4.0) c = basalt(1.0); else if (abs(x + 1.6) < 0.8 && h.y > 3.0 + 1.5 * float(i) && h.y < ly - 4.0) c = basalt(5.0);
        }
        // nariz que echa humo
        vec2 z = h - vec2(-68.0, 0.5);
        if (length(z / vec2(5.0, 3.0)) < 1.0) c = mix(basalt(0.0), magma(0.52), max(breath, fury * 0.6) * live);
        o = vec4(c, 1.0);
        sh = min(sh, d);
        return;
    }
    // ── la quijada ──
    vec2 j = rot(h - vec2(14.0, 14.0), 0.55 * jaw);
    for (int i = 0; i < 6; i++) {
        float fi = float(i);
        float big = i == 5 ? 1.0 : i == 2 ? 0.6 : 0.0;
        // con la boca cerrada, los chicos quedan detrás del labio
        if (big < 0.5 && jaw < 0.22) continue;
        vec2 a = vec2(-14.0 - 9.4 * fi, 3.0);
        limb(j, a, a + vec2(-3.0, -7.0 - 13.0 * big), 3.6 + 2.2 * big, 0.6, d2, n2, s2);
        if (d2 < 0.0) {
            float k = s2.y < 0.1 ? 3.4 : 5.4;
            o = vec4(d2 > -0.95 ? basalt(0.0) : bone2(clamp(floor(k), 1.0, 6.0)), 1.0);
            return;
        }
    }
    ao = 0.0;
    limb(j, vec2(0.0, 10.0), vec2(-34.0, 15.0), 21.0, 16.0, d, n, st);
    limb(j, vec2(-34.0, 15.0), vec2(-58.0, 11.0), 16.0, 12.0, d2, n2, s2);
    join(d, n, ao, d2, n2, 4.0);
    vec4 rj = rock(j + 420.0);
    d += relief(rj) * 0.32;
    float gum = -0.5 + 1.6 * sin(j.x * 0.11);
    if (d < 0.0 && j.y > gum) {
        float under = clamp(1.0 - (h.y - ly) / 8.0, 0.0, 1.0) * step(jaw, 0.35);
        vec3 c = stone(rj, n, d, max(ao * 0.5, under), 0.30, 0.7, ip);
        if (j.y < gum + 1.2) c = basalt(0.0); else if (j.y < gum + 2.6) c = basalt(5.0);
        o = vec4(c, 1.0);
        sh = min(sh, d);
        return;
    }
    // barbas de piedra
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        vec2 a = vec2(-14.0 - 13.0 * fi, 27.0 - 2.0 * fi);
        shard(j, a, a + vec2(5.0, 15.0 - 2.4 * fi), 6.5, 0.8, 0.5, ip, o);
        if (o.a > 0.5) return;
    }
    // la garganta
    if (jaw > 0.05) {
        vec2 m = h - vec2(-20.0, 18.0 + 10.0 * jaw);
        float l = length(m / vec2(44.0, 5.0 + 19.0 * jaw));
        if (l < 1.0 && m.x > -46.0 + 4.0 * hash(vec2(floor(m.y / 3.0), floor(t * 12.0)))) {
            float hot = max(breath, 0.35 * fury + 0.25) * (1.0 - cool);
            float g = hot * (1.25 - l) + 0.22 * hot * (soft(m / 5.0 + vec2(t * 5.0, 0.0)) - 0.5);
            vec3 c = g > 0.24 ? magma(g) : mix(h3(28., 8., 18.), h3(92., 22., 34.), step(bayer4(ip), 1.2 - l));
            o = vec4(c, 1.0);
        }
    }
}

// al levantarse, todo lo de adelante gira sobre la cadera; las patas de atrás y la cola se quedan
const vec2 HIP = vec2(140.0, 70.0);

void main() {
    vec2 ip = floor(uv * size);
    vec2 p = ip + 0.5 - org;
    float rear = pts[0].z;
    float only = pts[0].w;
    vec2 w = p;
    vec2 head = p0.xy;
    float jaw = p0.z;
    float fury = p0.w;
    float breath = p1.y;
    float bare = p1.z;
    float cool = p1.w;
    float t = time;
    vec4 o = vec4(0.0);
    float sh = 1e4;
    float br = floor(3.0 * sin(t * 1.3) * (1.0 - cool) + 0.5);
    float hot = 1.0 - smoothstep(0.0, 0.7, cool);

    // ───── lo de más adelante: el brazo cercano ─────
    if (only > 2.5) hand(p, pts[3].xy, pts[3].z, pts[3].w, 0.35, ip, o, sh);
    else if (only < 0.5 || only > 1.5) fore(p, HIP + rot(vec2(-80.0, 24.0 - br) - HIP, rear), pts[0].xy, pts[1], 0.0, ip, o, sh);
    if (only > 1.5) {
        if (o.a < 0.5) discard;
        gl_FragColor = vec4(mix(o.rgb, vec3(1.0, 0.95, 0.86), p1.x), 1.0);
        return;
    }

    // ───── la cabeza ─────
    vec2 h = p - head;
    if (o.a < 0.5 && dot(h, h) < 118.0 * 118.0) {
        WILD = 0.0;
        horn(h, vec2(-8.0, -25.0), 1.0, 0.0, ip, o);
        if (o.a < 0.5) skull(h, jaw, fury, breath, cool, ip, o, sh);
        if (o.a < 0.5) horn(h, vec2(8.0, -28.0), 0.92, 1.0, ip, o);
        // golilla de lajas
        if (o.a < 0.5) {
            float d2; vec3 n2; vec2 s2;
            for (int i = 0; i < 6; i++) {
                float fi = float(i);
                float a = 0.10 - 0.44 * fi;
                vec2 dir = vec2(cos(a), sin(a));
                vec2 c0 = vec2(20.0, 0.0) + dir * 26.0;
                float len = 30.0 + 10.0 * hash(vec2(fi, 40.0));
                limb(h, c0, c0 + dir * len, 14.0, 3.0, d2, n2, s2);
                if (d2 < 0.0) {
                    // cada una es una punta de flecha: una cara de luz y otra de sombra
                    float k = s2.y * dir.x > 0.0 ? 1.9 : 3.9;
                    k += dot(dir, vec2(-0.4, -0.6)) + relief(rock(h + 60.0 * fi)) * 0.35;
                    if (abs(s2.y) < 0.09) k += 1.2;
                    vec3 c = s2.x > 0.58 ? glass(tint(k + 0.8, ip)) : basalt(tint(k, ip));
                    if (abs(s2.x - 0.56) < 0.03) c = basalt(1.0);
                    o = vec4(d2 > -1.1 ? basalt(0.0) : rim(c, n2, d2), 1.0);
                    break;
                }
            }
        }
    }

    WILD = 1.0;

    // ───── el muslo de adelante ─────
    if (o.a < 0.5) hind(p, vec2(128.0, 62.0), 0.0, ip, o, sh);

    // ───── cuerpo ─────
    if (rear != 0.0) p = HIP + rot(w - HIP, -rear);
    vec2 neck = rear != 0.0 ? HIP + rot(head + vec2(32.0, 6.0) - HIP, -rear) : head + vec2(32.0, 6.0);
    if (o.a < 0.5) {
        // dormido, la selva tapa las placas
        float seen = 1.0 - smoothstep(0.55, 0.95, cool);
        if (p2.x <= 0.0 || seen > hash(ip + 3.0)) plate(p, vec2(-88.0, -34.0 - br), 23.0, p2.x, ip, o);
        if (p2.y <= 0.0 || seen > hash(ip + 5.0)) plate(p, vec2(34.0, -62.0 - br), 27.0, p2.y, ip, o);
        if (p2.z <= 0.0 || seen > hash(ip + 7.0)) plate(p, vec2(142.0, 8.0 - br), 23.0, p2.z, ip, o);
    }
    if (o.a < 0.5) {
        float d; vec3 n; vec2 st; float ao = 0.0; float d2; vec3 n2; vec2 s2;
        vec4 r = rock(p + 512.0);
        float jag = relief(r) * 0.6;
        limb(p, vec2(-58.0, 8.0 - br), vec2(40.0, -6.0 - br), 80.0, 95.0, d, n, st);
        limb(p, vec2(40.0, -6.0 - br), vec2(140.0, 38.0), 95.0, 70.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 24.0);
        // la joroba de los hombros
        limb(p, vec2(-60.0, -46.0 - br), vec2(-20.0, -62.0 - br), 54.0, 46.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 20.0);
        // el cuello
        limb(p, vec2(-84.0, -8.0 - br), neck, 62.0, 40.0, d2, n2, s2);
        join(d, n, ao, d2, n2, 16.0);
        ao *= 0.6;
        // ── su espalda es un volcán ──
        vec2 vm = p - vec2(38.0, -212.0 - br);
        float hw = 27.0 + 0.36 * vm.y + 0.0005 * vm.y * vm.y;
        float u = vm.x / max(hw, 1.0);
        // contrafuertes: la ladera baja en costillas
        float ph = u * 7.5 + 0.9 * sin(vm.y * 0.045) + 0.5 * sin(vm.y * 0.11 + 2.0);
        float lip = 2.0 * sin(vm.x * 0.45) + 5.0 * (hash(vec2(floor(vm.x / 5.0), 1.0)) - 0.5);
        float hill = max((abs(vm.x) - hw - 3.0 * sin(vm.y * 0.23) * step(20.0, vm.y)) * 0.80, lip - vm.y);
        if (vm.y < 170.0) {
            vec3 nn = normalize(vec3(clamp(u, -1.0, 1.0) * 0.75 + 0.62 * cos(ph) * smoothstep(0.0, 60.0, vm.y), -0.30, 0.75));
            float a2 = 0.0;
            join(d, n, a2, hill, nn, 24.0);
            if (vm.y < 6.0) d = hill;
        }
        d += jag;
        if (d < 0.0) {
            // la sombra de lo que va adelante
            float veil = clamp(1.0 - sh / 14.0, 0.0, 1.0) * step(0.0, sh);
            float deep = smoothstep(26.0, 104.0, p.y) * 1.3;
            // la luz no gira con él
            if (rear != 0.0) n = vec3(rot(n.xy, rear), n.z);
            vec3 c = stone(r, n, d, max(ao, veil), deep, 1.0, ip);
            if (vm.y < 150.0) {
                // capas de ceniza y de lava vieja
                float band = fract((vm.y + 5.0 * sin(vm.x * 0.09) + 3.0 * sin(vm.x * 0.31)) / 26.0);
                if (band < 0.07 && d < -3.0 && vm.y > 12.0) c = mix(c, basalt(1.0), 0.75);
                // ríos que bajan del cráter, por los surcos
                for (int i = 0; i < 4; i++) {
                    float fi = float(i);
                    float x = (-0.62 + 0.42 * fi) * min(hw, 74.0) + 6.0 * sin(vm.y * 0.07 + fi * 2.0) + 2.0 * sin(vm.y * 0.27 + fi);
                    float len = 58.0 + 62.0 * hash(vec2(fi, 31.0)) + 46.0 * p2.w + 26.0 * fury;
                    float wd = (4.0 + 2.6 * p2.w) * (1.0 - vm.y / len) + 0.5;
                    float l = abs(vm.x - x);
                    if (vm.y > lip && vm.y < len && hot > 0.1) {
                        if (l < wd) c = magma((1.0 - 0.52 * l / wd) * (0.72 + 0.34 * soft(vec2(fi * 9.0, vm.y / 7.0 - t * 2.4))) * hot + 0.05);
                        else if (l < wd + 1.2) c = mix(c, h3(84., 20., 28.), hot);
                        else if (l < wd + 5.0) c = mix(c, ember(4.0), hot * 0.55 * step(bayer4(ip), 1.0 - (l - wd) / 5.0));
                    }
                }
                // el cráter, visto un poco desde arriba
                vec2 cr = vm - vec2(0.0, 3.5);
                float ring = length(cr / vec2(23.0, 5.5));
                if (ring < 1.0) {
                    float g = 0.74 + 0.30 * soft(vec2(vm.x / 5.0 + t, vm.y / 2.0 - t * 1.5)) + (vm.y > 4.0 ? 0.10 : -0.18);
                    c = mix(vm.y > 3.0 ? h3(44., 120., 138.) : basalt(1.0), magma(g), hot);
                } else if (vm.y < 13.0 && ring < 1.45 && vm.y > 3.0) c = mix(c, basalt(5.0), 0.7);
            }
            // ── el pecho se abre: el corazón es una bola de magma ──
            if (bare > 0.01) {
                vec2 m = p - vec2(-14.0, 34.0 - br);
                float l = length(m);
                if (l < 50.0) {
                    float a = atan(m.y, m.x);
                    float rr = 36.0 * bare * (0.90 + 0.12 * sin(a * 7.0) + 0.10 * hash(vec2(floor(a * 4.0), 3.0)));
                    float beat = pow(max(sin(t * 5.2), 0.0), 5.0);
                    float hr = 20.0 * bare + 3.5 * beat;
                    if (l < rr + 3.0) {
                        c = basalt(m.y > 4.0 && hash(vec2(floor(a * 6.0), 9.0)) > 0.35 && l > rr + 1.4 ? 5.0 : 0.0);
                        if (l < rr) {
                            c = mix(h3(46., 12., 24.), h3(104., 22., 30.), step(bayer4(ip), 1.3 - l / rr));
                            // costillas de vidrio alrededor
                            float rib = abs(fract(a * 1.75 + 0.2) - 0.5);
                            if (rib < 0.13 && l > hr + 4.0) c = glass(rib < 0.05 ? 5.0 : 3.0);
                            float vein = abs(sin(a * 5.0 + sin(l * 0.3) * 1.2 + t));
                            if (vein < 0.20 && l < hr + 9.0) c = magma(0.45 + 0.3 * beat);
                        }
                        if (l < hr) {
                            vec3 nn = vec3(m / hr, sqrt(max(0.0, 1.0 - dot(m, m) / (hr * hr))));
                            float k = 0.42 + 0.42 * dot(nn, normalize(LIT)) + 0.26 * soft(m / 6.0 + vec2(0.0, t)) + 0.22 * beat;
                            c = magma(k * (1.0 - 0.8 * cool));
                        } else if (l < hr + 1.3) c = h3(90., 16., 24.);
                    } else if (l < rr + 9.0) c = mix(c, ember(4.0), 0.6 * hot * step(bayer4(ip), 0.6));
                }
            }
            o = vec4(c, 1.0);
        }
    }

    // ───── columnas de basalto, como tubos de órgano ─────
    if (o.a < 0.5 && p.y < 40.0 && p.x > -160.0 && p.x < 216.0) {
        float at = floor((p.x + 146.0) / 14.6);
        // la de adelante primero: van en dos filas
        for (int k = 0; k < 4; k++) {
            float fi = at + (k == 0 ? 0.0 : k == 1 ? 1.0 : k == 2 ? -1.0 : 0.5);
            float cx = -146.0 + 14.6 * fi + 3.0 * hash(vec2(fi, 2.0));
            float line = cx < 44.0 ? -72.0 - 0.42 * (cx + 74.0) : -122.0 + 0.92 * (cx - 44.0);
            // en manojos: suben y bajan por escalones
            float top = line - 18.0 - 46.0 * abs(sin(fi * 0.74 + 0.6)) - 12.0 * hash(vec2(fi, 5.0)) + (cx < -96.0 ? (-96.0 - cx) * 0.7 : 0.0);
            if (k == 3) top -= 9.0;
            float w = 8.4 + 1.5 * hash(vec2(fi, 8.0));
            vec2 m = p - vec2(floor(cx), floor(top - br * 0.6));
            if (abs(m.x) > w || m.y < 0.0 || m.y > 130.0) continue;
            // tapa hexagonal, y tres caras hacia abajo
            float cap = 5.0 - 5.0 * abs(m.x) / w * 0.55;
            float face = m.x < -w * 0.40 ? 4.5 : m.x < w * 0.36 ? 3.0 : 1.5;
            face -= m.y * 0.018 + (k == 3 ? 1.2 : 0.0);
            vec3 c;
            if (m.y < cap) { face = 5.6 - (m.x > w * 0.45 ? 1.0 : 0.0) - (k == 3 ? 1.0 : 0.0); }
            else {
                float jo = mod(m.y + 13.0 * hash(vec2(fi, 11.0)), 21.0);
                if (jo < 1.2) face -= 1.9; else if (jo < 2.4) face += 0.8;
                face += (hash(vec2(fi, floor(m.y / 21.0) + 20.0)) - 0.5) * 0.9;
                if (abs(m.x + w * 0.40) < 0.6) face += 1.0;
            }
            c = basalt(tint(face, ip));
            if (m.y < 5.0 + 11.0 * soft(vec2(p.x / 4.0, fi)) && hash(vec2(fi, 14.0)) > 0.42 - 0.5 * cool) c = moss(tint(face + 0.2, ip));
            float gl = smoothstep(90.0, 20.0, abs(cx - 40.0)) * (0.35 + p2.w) * (1.0 - cool);
            if ((cx < 38.0 ? m.x > w * 0.36 : m.x < -w * 0.40) && m.y > cap) c = mix(c, ember(4.0), 0.55 * gl);
            if (abs(m.x) > w - 1.1 || m.y < 1.0) c = basalt(0.0);
            o = vec4(c, 1.0);
            break;
        }
    }

    // ───── lo de atrás ─────
    vec2 tree = p;
    p = w;
    if (o.a < 0.5) hind(p, vec2(170.0, 56.0), 1.0, ip, o, sh);
    if (o.a < 0.5) fore(p, HIP + rot(vec2(-40.0, 26.0) - HIP, rear), pts[2].xy, pts[3], 1.0, ip, o, sh);

    // ───── la cola, con su mazo de vidrio ─────
    if (o.a < 0.5 && p.x > 120.0) {
        vec2 m = p - pts[13].xy;
        float r = pts[13].z;
        if (dot(m, m) < 48.0 * 48.0) {
            float l = length(m);
            for (int i = 0; i < 5; i++) {
                // las de adelante
                float a = -2.5 + 1.15 * float(i);
                vec2 dir = vec2(cos(a), sin(a));
                shard(m, dir * r * 0.10, dir * r * (0.72 + 0.35 * hash(vec2(float(i), 71.0))), r * 0.24, 0.6, 0.0, ip, o);
            }
            if (o.a < 0.5 && l < r * 0.72) {
                vec3 nn = normalize(vec3(m / (r * 0.72), sqrt(max(0.05, 1.0 - l * l / (r * r * 0.52)))));
                o = vec4(stone(rock(m + 220.0), nn, (l - r * 0.72), 0.0, 0.2, 1.6, ip), 1.0);
            }
            if (o.a < 0.5) for (int i = 0; i < 11; i++) {
                float a = 0.571 * float(i) + 0.30 * sin(float(i) * 2.4);
                float len = r * (1.15 + 0.62 * hash(vec2(float(i), 73.0)));
                vec2 dir = vec2(cos(a), sin(a));
                shard(m, dir * r * 0.50, dir * len, r * 0.26, 0.6, 0.35, ip, o);
                if (o.a > 0.5) break;
            }
        }
        if (o.a < 0.5) {
            float d = 1e4; vec3 n = vec3(0.0, 0.0, 1.0); float d2; vec3 n2; vec2 s2; vec2 at = vec2(0.0); float top = 0.0;
            for (int i = 4; i < 12; i++) {
                vec4 a = pts[i]; vec4 b = pts[i + 1];
                if (!near(p, (a.xy + b.xy) * 0.5, a.z + 30.0)) continue;
                limb(p, a.xy, b.xy, a.z, b.z, d2, n2, s2);
                if (d2 < d) { d = d2; n = n2; at = floor(a.xy); top = s2.y; }
                // una hilera de púas por el lomo
                vec2 dir = normalize(b.xy - a.xy);
                vec2 up = vec2(dir.y, -dir.x);
                vec2 c0 = a.xy + up * (a.z - 5.0);
                shard(p, c0, c0 + up * 15.0 + dir * 9.0, 7.0, 0.8, 0.3, ip, o);
            }
            vec4 r = rock(p - at + 340.0);
            d += relief(r) * 0.45;
            if (d < 0.0) o = vec4(stone(r, n, d, clamp(1.0 - sh / 14.0, 0.0, 1.0) * step(0.0, sh), 0.3, 0.8, ip), 1.0);
        }
    }

    // ───── cuando se enfría, le crece la selva ─────
    if (cool > 0.35 && o.a < 0.5) {
        float g = smoothstep(0.35, 1.0, cool);
        p = tree;
        for (int i = 0; i < 13; i++) {
            float fi = float(i);
            float x = -120.0 + 23.0 * fi + 6.0 * hash(vec2(fi, 60.0));
            float base = -92.0 - 34.0 * hash(vec2(floor((x + 138.0) / 15.0), 5.0)) * 0.5 - 46.0 * exp(-pow((x - 34.0) / 78.0, 2.0)) + 0.34 * max(x - 70.0, 0.0) + 0.30 * max(-60.0 - x, 0.0);
            float hg = (22.0 + 16.0 * hash(vec2(fi, 63.0))) * g;
            vec2 m = p - vec2(x + 2.0 * sin(t + fi) * (base - p.y) / 40.0, base);
            if (abs(m.x) < 1.2 && m.y < 26.0 && m.y > -hg) o = vec4(h3(58., 38., 34.), 1.0);
            vec2 c = m - vec2(0.0, -hg);
            float lf = length(c / vec2(9.0 + 4.0 * hash(vec2(fi, 66.0)), 7.0)) + 0.35 * (soft(p / 2.5) - 0.5);
            if (lf < g) o = vec4(moss(tint(3.4 - c.y * 0.24 - c.x * 0.10, ip)), 1.0);
        }
    }

    if (o.a < 0.5) discard;
    o.rgb = mix(o.rgb, vec3(1.0, 0.95, 0.86), p1.x);
    gl_FragColor = vec4(o.rgb, 1.0);
}
