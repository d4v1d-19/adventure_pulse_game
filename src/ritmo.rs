//! La fluidez: cuántos cuadros por segundo da el aparato en cada lugar.
//!
//! Se lee en la pausa, para saber dónde le está costando a cada teléfono sin tener que adivinar. Y si
//! de plano no alcanza, ahorra donde menos se nota: el fondo se calcula un cuadro sí y uno no (las
//! naves y las balas siguen yendo a todos) y hay menos chispas a la vez. Al llegar a otro lugar se
//! vuelve a probar completo.

/// Cada cuánto se saca la cuenta.
const SPAN: f32 = 3.0;
/// Por debajo de esto ya se nota.
const LOW: f32 = 54.0;

#[derive(Default)]
pub struct Ritmo {
    place: &'static str,
    secs: f32,
    frames: u32,
    /// Lo que falta para empezar a contar: al llegar a un lugar siempre hay un tropiezo.
    wait: f32,
    now: Option<f32>,
    worst: Option<(&'static str, f32)>,
    /// Está ahorrando, y a cuánto iba antes de empezar (mientras no se sepa si sirvió).
    save: bool,
    before: Option<f32>,
    /// Cuentas malas seguidas, y cuántas veces se volvió a probar completo.
    slow: u8,
    tries: u8,
    useless: bool,
    /// Para pruebas: ahorra siempre.
    pub force: bool,
}

impl Ritmo {
    /// Un cuadro más: lo que tardó de verdad, dónde estás y si se está jugando.
    pub fn tick(&mut self, dt: f32, place: &'static str, playing: bool) {
        if !playing || self.place != place {
            if playing && self.save && self.tries < 2 {
                // en otro lugar puede que sí alcance: se prueba completo, y a la primera se vuelve
                (self.save, self.before, self.slow) = (false, None, 1);
                self.tries += 1;
            }
            if playing {
                self.place = place;
            }
            (self.secs, self.frames, self.wait) = (0.0, 0, 1.0);
            return;
        }
        if self.wait > 0.0 {
            self.wait -= dt;
            return;
        }
        // un hueco así no es lentitud: es que saliste de la app un momento
        if dt > 0.4 {
            return;
        }
        self.secs += dt;
        self.frames += 1;
        if self.secs < SPAN {
            return;
        }
        let fps = self.frames as f32 / self.secs;
        (self.secs, self.frames) = (0.0, 0);
        self.now = Some(fps);
        if self.worst.is_none_or(|(_, w)| fps < w) {
            self.worst = Some((place, fps));
        }
        self.decide(fps);
    }

    fn decide(&mut self, fps: f32) {
        if let Some(before) = self.before.take() {
            // ir a 30 no siempre es por carga: así van muchos teléfonos cuando ahorran batería
            if before < 33.0 && fps < before + 3.0 {
                (self.save, self.useless) = (false, true);
            }
        } else if fps >= LOW {
            self.slow = 0;
        } else if !self.save && !self.useless {
            self.slow += 1;
            if self.slow >= 2 {
                (self.save, self.before, self.slow, self.wait) = (true, Some(fps), 0, 0.5);
            }
        }
    }

    /// ¿Hay que ahorrar?
    pub fn saving(&self) -> bool {
        self.save || self.force
    }

    /// Lo que se lee en la pausa.
    pub fn lines(&self) -> Vec<String> {
        let (Some(now), Some((place, low))) = (self.now, self.worst) else {
            return Vec::new();
        };
        let mut v = vec![if self.save {
            format!("VA A {now:.0} CUADROS POR SEGUNDO (CON AHORRO)")
        } else {
            format!("VA A {now:.0} CUADROS POR SEGUNDO")
        }];
        if low < now - 3.0 {
            v.push(format!("DONDE MÁS LE COSTÓ: {place} ({low:.0})"));
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(r: &mut Ritmo, fps: f32, z: &'static str, secs: f32) {
        for _ in 0..(secs * fps) as usize {
            r.tick(1.0 / fps, z, true);
        }
    }

    #[test]
    fn recuerda_el_lugar_mas_pesado() {
        let mut r = Ritmo::default();
        assert!(r.lines().is_empty(), "sin medir no dice nada");
        run(&mut r, 60.0, "ÓXIDO", 6.0);
        assert_eq!(r.lines(), ["VA A 60 CUADROS POR SEGUNDO"]);
        run(&mut r, 55.0, "NEÓPOLIS", 6.0);
        run(&mut r, 60.0, "MAR", 6.0);
        assert_eq!(
            r.lines(),
            ["VA A 60 CUADROS POR SEGUNDO", "DONDE MÁS LE COSTÓ: NEÓPOLIS (55)"]
        );
        assert!(!r.saving());
    }

    #[test]
    fn salir_de_la_app_no_cuenta() {
        let mut r = Ritmo::default();
        run(&mut r, 60.0, "ÓXIDO", 3.0);
        r.tick(9.0, "ÓXIDO", true);
        run(&mut r, 60.0, "ÓXIDO", 5.0);
        assert_eq!(r.lines(), ["VA A 60 CUADROS POR SEGUNDO"]);
    }

    #[test]
    fn ahorra_solo_si_sirve() {
        // se queda corto, ahorra y mejora: sigue ahorrando
        let mut r = Ritmo::default();
        run(&mut r, 44.0, "NEÓPOLIS", 7.5);
        assert!(r.saving());
        run(&mut r, 57.0, "NEÓPOLIS", 6.0);
        assert!(r.saving() && r.lines()[0].ends_with("(CON AHORRO)"));
        // en otro lugar se prueba completo
        run(&mut r, 60.0, "MAR", 9.0);
        assert!(!r.saving());
        // un aparato que va a 30 pase lo que pase: no vale la pena
        let mut r = Ritmo::default();
        run(&mut r, 30.0, "NEÓPOLIS", 30.0);
        assert!(!r.saving());
    }
}
