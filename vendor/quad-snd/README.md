Copia de [quad-snd](https://github.com/not-fl3/quad-snd) 0.2.8 (Fedor Logachev, MIT/Apache-2.0)
con estos cambios para Pulso Pixel:

- Latencia más baja: 3 × 1024 muestras en Mac/iPhone y 2048 en Windows (antes 2 × 4096).
- Si no hay dispositivo de audio, el juego sigue en silencio en vez de cerrarse.
- El mezclador guarda el sonido en mono a su frecuencia original (menos memoria), interpola al
  reproducir, sube y baja los volúmenes sin chasquidos y limita los picos.
- Solo lee WAV PCM de 16 bits, que es lo que genera `src/sonido.rs`. No depende de `audrey`.
- `resume()` para volver a sonar en iPhone después de una llamada o de cambiar de app.
- En Linux no suena (backend vacío).
