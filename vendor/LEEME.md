# Bibliotecas modificadas

Las dos son de Fedor Logachev, con licencia MIT o Apache 2.0, a elegir.

**`macroquad/`** es [macroquad](https://github.com/not-fl3/macroquad) 0.4.16 con dos cambios, los dos
en `src/quad_gl.rs`:

- Caben 128 shaders en vez de 32: cada escenario y cada criatura trae el suyo.
- Los vértices de cada tanda se mandan a la tarjeta de una sola vez, a un búfer de su tamaño que nadie
  haya usado en varios cuadros. El original tenía un búfer del tamaño máximo por cada llamada de dibujo
  y lo reescribía en cada tanda.

**`quad-snd/`** es [quad-snd](https://github.com/not-fl3/quad-snd) 0.2.8, recortada y con menos
latencia. Los cambios están en su [README](quad-snd/README.md).
