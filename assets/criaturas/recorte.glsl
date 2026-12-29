// Va al final de cada criatura: si hay una franja puesta, afuera de ella no se dibuja nada, y la
// orilla izquierda se deshace en puntos.
// clip: arriba y abajo en x = 0, pendiente, y 1 si hay que recortar (-1 si va en el espejo)
uniform vec4 clip;
// una orilla derecha: dónde cae (en el cuadro) y de qué lado se dibuja (0: de los dos)
uniform vec2 cut;
// la luz del lugar: tiñe todo menos lo que brilla solo (a = cuánto)
uniform vec4 air;
void main() {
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
    if (air.a > 0.0) {
        vec3 c = gl_FragColor.rgb;
        // la lava, los ojos y los destellos no se apagan
        float own = max(smoothstep(0.50, 0.66, c.r - c.b), smoothstep(0.88, 0.98, min(c.r, min(c.g, c.b))));
        gl_FragColor.rgb = mix(c, c * air.rgb, air.a * (1.0 - own));
    }
}
