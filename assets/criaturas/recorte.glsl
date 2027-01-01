// Va al final de cada criatura: si hay una franja puesta, afuera de ella no se dibuja nada, y la
// orilla izquierda se deshace en puntos.
// clip: arriba y abajo en x = 0, pendiente, y 1 si hay que recortar (-1 si va en el espejo)
uniform vec4 clip;
// una orilla derecha: dónde cae (en el cuadro) y de qué lado se dibuja (0: de los dos)
uniform vec2 cut;
// la luz del lugar: tiñe todo menos lo que brilla solo (a = cuánto)
uniform vec4 air;
// lo podrido: cuánto lo tiene tomado (0..1), el latido que lo mueve, su dibujo y cuánto se sacude
uniform vec4 sick;

// del negro al rojo sangre
vec3 rotten(float i) { return pick(i, h3(6.,3.,13.), h3(21.,8.,30.), h3(40.,13.,45.), h3(68.,18.,55.), h3(112.,28.,62.), h3(184.,58.,76.), h3(255.,168.,120.)); }

void main() {
    here = uv;
    vec2 q0 = floor(uv * size);
    if (sick.w > 0.0) {
        // se descompone por renglones
        float n = hash(vec2(floor(q0.y / 5.0) + sick.z, floor(time * 11.0)));
        if (n < 0.16 * sick.w) here.x += floor((hash(vec2(n * 91.0, 3.0)) - 0.5) * 26.0 * sick.w) / size.x;
    }
    if (cut.y != 0.0 && (uv.x * size.x - cut.x) * cut.y < 0.0) discard;
    if (abs(clip.w) > 1.5) {
        // una lupa: solo lo que cae adentro del círculo
        if (distance(uv * size, clip.xy) > clip.z) discard;
    } else if (abs(clip.w) > 0.5) {
        vec2 q = uv * size;
        if (q.y < clip.x + clip.z * q.x || q.y > clip.y + clip.z * q.x) discard;
        if (bayer4(floor(q)) * 54.0 + 2.0 > (clip.w > 0.0 ? q.x : size.x - q.x)) discard;
    }
    figura();
    if (sick.x > 0.0) {
        vec2 q = floor(here * size) - org;
        // entra y sale a manchas, no de golpe
        float patch = soft(q * 0.045 + sick.z) * 0.72 + soft(q * 0.16 + sick.z * 1.7) * 0.28;
        float in_ = sick.x * 1.25 - 0.12 - patch;
        if (in_ > 0.0) {
            vec3 c = gl_FragColor.rgb;
            float l = dot(c, vec3(0.32, 0.55, 0.13));
            vec3 s = rotten(clamp(floor(l * 5.2 + (bayer4(q0) - 0.5) * 0.8 + 0.35), 0.0, 5.0));
            // las venas: por ellas corre cada latido, de la nuca a la boca
            float v = abs(soft(q * 0.060 + 31.0 + sick.z) + 0.45 * soft(q * 0.15 + 7.0) - 0.72);
            float run = 0.5 + 0.5 * sin(0.075 * (q.x - 0.4 * q.y) + time * 6.5);
            if (v < 0.034) s = mix(h3(176., 14., 44.), h3(255., 164., 104.), clamp(run * run * 0.8 + 0.6 * sick.y, 0.0, 1.0));
            else if (v < 0.070) s = s * 0.45 + h3(40., 2., 10.);
            // lo que brilla solo se le queda en rojo blanco
            float own = smoothstep(0.80, 0.95, l);
            s = mix(s, h3(255., 214., 190.), own);
            // la orilla de la mancha hierve
            if (in_ < 0.045) s = mix(h3(255., 92., 70.), h3(255., 220., 150.), bayer4(q0));
            gl_FragColor.rgb = s;
        }
    }
    if (air.a > 0.0) {
        vec3 c = gl_FragColor.rgb;
        // la lava, los ojos y los destellos no se apagan
        float own = max(smoothstep(0.50, 0.66, c.r - c.b), smoothstep(0.88, 0.98, min(c.r, min(c.g, c.b))));
        gl_FragColor.rgb = mix(c, c * air.rgb, air.a * (1.0 - own));
    }
}
