//! La mente del Corazón: aprende de ti mientras juegas, con regresión de verdad.
//!
//! Todo sale de una sola herramienta, `Rls`: regresión lineal por mínimos cuadrados
//! *recursivos*. En vez de guardar todas las muestras y resolver el problema entero cada vez,
//! corrige su solución anterior con cada dato nuevo. Cuesta microsegundos y corre en el
//! teléfono, sin internet. Se usa para dos cosas:
//!
//! 1. **Dónde vas a estar.** Diez veces por segundo mira la situación (tu altura, tu
//!    velocidad, de qué lado viene el peligro, dónde hay botín y blancos) y, 0.8 s después, a
//!    dónde te moviste de verdad. Con eso predice tu próxima posición. Las lecturas (la
//!    silueta roja) disparan ahí.
//! 2. **Qué te cuesta.** Cada segundo y medio relaciona lo que había en pantalla (lanceros,
//!    rocas, láseres...) con la presión que sentiste (golpes, roces, balas cerca). Los pesos
//!    dicen qué te aprieta más; el director los usa para elegir qué mandar.
//!
//! Los dos modelos arrancan con lo que se aprendió de un piloto automático (`PRIOR_*`) y se van
//! ajustando a ti. Al terminar la partida se olvida todo.
//!
//! El Corazón solo dice cosas que midió: cada frase de `think` sale de un número real.
//! Hay una `Mente` por piloto: nada aquí supone que solo juega una persona.

use crate::zonas::Ev;
use macroquad::prelude::*;

// ───────────────────────────── la regresión ─────────────────────────────

/// Mínimos cuadrados recursivos: `N` entradas, `M` salidas.
pub struct Rls<const N: usize, const M: usize> {
    pub w: [[f32; N]; M],
    p: [[f32; N]; N],
    /// Cuánto pesa lo viejo frente a lo nuevo (1 = nunca olvida).
    keep: f32,
}

impl<const N: usize, const M: usize> Rls<N, M> {
    /// `doubt` es cuánta desconfianza hay en los pesos iniciales: más alto, aprende más rápido.
    pub fn new(w: [[f32; N]; M], doubt: f32, keep: f32) -> Self {
        let mut p = [[0.0; N]; N];
        for (i, row) in p.iter_mut().enumerate() {
            row[i] = doubt;
        }
        Rls { w, p, keep }
    }

    pub fn predict(&self, x: &[f32; N]) -> [f32; M] {
        std::array::from_fn(|m| dot(&self.w[m], x))
    }

    /// Corrige los pesos con una muestra: entradas `x`, resultado real `y`.
    pub fn learn(&mut self, x: &[f32; N], y: &[f32; M]) {
        let px: [f32; N] = std::array::from_fn(|i| dot(&self.p[i], x));
        let denom = self.keep + dot(x, &px);
        if !denom.is_finite() || denom <= 0.0 {
            return;
        }
        let gain: [f32; N] = std::array::from_fn(|i| px[i] / denom);
        for m in 0..M {
            let err = (y[m] - dot(&self.w[m], x)).clamp(-4.0, 4.0);
            for i in 0..N {
                self.w[m][i] = (self.w[m][i] + gain[i] * err).clamp(-8.0, 8.0);
            }
        }
        let trace: f32 = (0..N).map(|i| self.p[i][i]).sum();
        // si algo no varía durante mucho rato, su incertidumbre no debe crecer sin fin
        let k = if trace > 40.0 { 1.0 } else { self.keep };
        for i in 0..N {
            for j in 0..=i {
                let v = (self.p[i][j] - gain[i] * px[j]) / k;
                self.p[i][j] = v;
                self.p[j][i] = v;
            }
        }
    }
}

fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// ───────────────────────────── qué te cuesta ─────────────────────────────

/// Las cosas que pueden apretarte. Cada una tiene un peso aprendido.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Topic {
    Common,
    Lancer,
    Bomber,
    Sapper,
    Medic,
    Nest,
    Hydra,
    Serpent,
    Fortress,
    Drone,
    Kin,
    Elite,
    Beams,
    Rocks,
    Walls,
    Swarm,
    Curtain,
    Dark,
    Boss,
}

pub const TOPICS: usize = 19;
/// Una entrada más: lo que se siente cuando no hay nada especial.
const F: usize = TOPICS + 1;

const ALL_TOPICS: [Topic; TOPICS] = [
    Topic::Common,
    Topic::Lancer,
    Topic::Bomber,
    Topic::Sapper,
    Topic::Medic,
    Topic::Nest,
    Topic::Hydra,
    Topic::Serpent,
    Topic::Fortress,
    Topic::Drone,
    Topic::Kin,
    Topic::Elite,
    Topic::Beams,
    Topic::Rocks,
    Topic::Walls,
    Topic::Swarm,
    Topic::Curtain,
    Topic::Dark,
    Topic::Boss,
];

impl Topic {
    pub fn name(self) -> &'static str {
        match self {
            Topic::Common => "LOS CAZAS",
            Topic::Lancer => "LOS LANCEROS",
            Topic::Bomber => "LOS MORTEROS",
            Topic::Sapper => "LAS MINAS",
            Topic::Medic => "LOS MÉDICOS",
            Topic::Nest => "LOS NIDOS",
            Topic::Hydra => "LAS HIDRAS",
            Topic::Serpent => "LAS SERPIENTES",
            Topic::Fortress => "LAS FORTALEZAS",
            Topic::Drone => "LOS DRONES",
            Topic::Kin => "MI LINAJE",
            Topic::Elite => "LAS ÉLITES",
            Topic::Beams => "LOS LÁSERES",
            Topic::Rocks => "LAS ROCAS",
            Topic::Walls => "LOS MUROS",
            Topic::Swarm => "LOS ENJAMBRES",
            Topic::Curtain => "LAS CORTINAS",
            Topic::Dark => "LA OSCURIDAD",
            Topic::Boss => "LOS JEFES",
        }
    }

    /// A qué familia pertenece un evento.
    pub fn of(e: Ev) -> Option<Topic> {
        Some(match e {
            Ev::Miners | Ev::Lasers | Ev::Resonance | Ev::Flare => Topic::Beams,
            Ev::RockRain | Ev::Collapse | Ev::Comets | Ev::Eruption => Topic::Rocks,
            Ev::Gates | Ev::Press | Ev::Crystals | Ev::Bloom | Ev::Plasma => Topic::Walls,
            Ev::Jellies | Ev::Spores | Ev::Shoal | Ev::Prisms | Ev::Suns => Topic::Swarm,
            Ev::Curtain | Ev::Storm => Topic::Curtain,
            Ev::Blackout => Topic::Dark,
            Ev::Elite | Ev::Nemesis | Ev::Reflection => Topic::Elite,
            Ev::Assembly | Ev::Train => Topic::Fortress,
            Ev::Crossfire | Ev::Ambush | Ev::Sos => Topic::Common,
            _ => return None,
        })
    }
}

// ───────────────────────────── cómo te mueves ─────────────────────────────

/// Segundos hacia adelante que mira la predicción.
pub const HORIZON: f32 = 0.7;
const EYE_STEP: f32 = 0.1;
/// Píxeles por unidad en la salida del modelo.
const UNIT: f32 = 40.0;
pub const EYES: usize = 14;

/// Pesos iniciales, aprendidos del piloto automático (`PULSO_MENTE=1` los vuelve a medir).
const PRIOR_MOVE: [[f32; EYES]; 2] = [
    // Δx
    [
        -0.04, 0.02, -0.92, -0.04, 0.47, 0.0, 0.05, -0.05, 0.06, -0.02, 0.15, 0.05, 0.01, 0.21,
    ],
    // Δy
    [
        -0.01, -0.18, -0.03, 0.48, 0.02, 0.16, 0.09, 0.03, 0.40, 0.02, -0.02, 0.02, -0.07, -0.01,
    ],
];
const PRIOR_PAIN: [[f32; F]; 1] = [[
    0.06, 0.09, 0.03, 0.03, 0.02, 0.02, 0.08, 0.11, 0.04, 0.13, 0.05, 0.07, 0.05, 0.04, 0.04, 0.07, 0.08, 0.03, 0.12,
    0.02,
]];

/// Lo que se ve en un instante, ya en números chicos.
#[derive(Clone, Copy)]
pub struct Sight {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Hacia dónde empuja el peligro (lejos de las balas) y cuánto hay.
    pub push: Vec2,
    pub danger: f32,
    /// Altura del blanco más a la mano y del botín más cercano, respecto a ti.
    pub aim: f32,
    pub loot: Vec2,
    /// Cuánto te has movido en los últimos 0.4 s.
    pub drift: Vec2,
    pub bounds: Vec2,
}

impl Sight {
    fn features(&self) -> [f32; EYES] {
        let ny = (self.pos.y / self.bounds.y.max(1.0) - 0.5) * 2.0;
        let nx = (self.pos.x / self.bounds.x.max(1.0) - 0.25) * 2.0;
        let d = self.danger.min(1.5);
        [
            1.0,
            ny,
            nx,
            (self.vel.y / 150.0).clamp(-1.5, 1.5),
            (self.vel.x / 150.0).clamp(-1.5, 1.5),
            self.push.y.clamp(-1.5, 1.5),
            self.push.x.clamp(-1.5, 1.5),
            d,
            (self.aim / 60.0).clamp(-1.0, 1.0),
            (self.loot.y / 60.0).clamp(-1.0, 1.0),
            (self.loot.x / 60.0).clamp(-1.0, 1.0),
            d * ny,
            (self.drift.y / 40.0).clamp(-1.5, 1.5),
            (self.drift.x / 40.0).clamp(-1.5, 1.5),
        ]
    }
}

/// Un disparo de LECTURA: cae donde el Corazón cree que vas a estar.
pub struct Read {
    pub pos: Vec2,
    pub from: Vec2,
    pub t: f32,
}

/// Radio del golpe de una lectura.
pub const READ_R: f32 = 13.0;
pub const GRID: (usize, usize) = (6, 4);

pub struct Mente {
    moves: Rls<EYES, 2>,
    pain: Rls<F, 1>,
    past: Vec<([f32; EYES], Vec2)>,
    eye_t: f32,
    last: Option<Sight>,
    /// Error cuadrático medio reciente: el del modelo y el de suponer que no te mueves.
    err: f32,
    err_still: f32,
    pub samples: u32,
    /// Veces que esquivaste hacia arriba y hacia abajo cuando había peligro.
    pub dodge: [u32; 2],
    dodge_from: Option<(f32, f32)>,
    calm: bool,
    pub grid: [f32; GRID.0 * GRID.1],
    // presión
    heat: [f32; F],
    heat_n: f32,
    win_t: f32,
    pressure: f32,
    danger_sum: f32,
    /// Presión reciente suavizada (0 = paseo, 1 = al límite).
    pub tension: f32,
    pub seen: [f32; TOPICS],
    // lecturas
    pub reads: Vec<Read>,
    pub read_t: f32,
    pub hits: u32,
    pub fooled: u32,
    pub shown: u32,
    // hábitos
    pub full_t: f32,
    /// Tu altura cada cierto tiempo: de aquí sale la melodía del final.
    pub contour: Vec<f32>,
    contour_t: f32,
    contour_dt: f32,
    /// Tu vuelo, 15 posiciones por segundo: el último jefe lo repite.
    pub tape: Vec<Vec2>,
    tape_t: f32,
    // voz
    pub voice: Option<Voice>,
    /// Acaba de empezar a hablar.
    pub fresh: bool,
    quiet: f32,
    pub said: Vec<u8>,
}

/// Lo que el Corazón está diciendo.
pub struct Voice {
    pub text: String,
    pub t: f32,
    pub life: f32,
}

impl Mente {
    pub fn new() -> Mente {
        Mente {
            moves: Rls::new(PRIOR_MOVE, 0.12, 0.998),
            pain: Rls::new(PRIOR_PAIN, 0.15, 0.996),
            past: Vec::new(),
            eye_t: 0.0,
            last: None,
            err: 500.0,
            err_still: 500.0,
            samples: 0,
            dodge: [0; 2],
            dodge_from: None,
            calm: true,
            grid: [0.0; GRID.0 * GRID.1],
            heat: [0.0; F],
            heat_n: 0.0,
            win_t: 0.0,
            pressure: 0.0,
            danger_sum: 0.0,
            tension: 0.2,
            seen: [0.0; TOPICS],
            reads: Vec::new(),
            read_t: 14.0,
            hits: 0,
            fooled: 0,
            shown: 0,
            full_t: 0.0,
            contour: Vec::new(),
            contour_t: 0.0,
            contour_dt: 0.9,
            tape: Vec::new(),
            tape_t: 0.0,
            voice: None,
            fresh: false,
            quiet: 12.0,
            said: Vec::new(),
        }
    }

    // ───────────────────────── mirar y aprender ─────────────────────────

    /// Un vistazo por cuadro. `topics` dice cuánto hay de cada cosa en pantalla.
    pub fn watch(&mut self, dt: f32, s: Sight, topics: &[f32; TOPICS], full_pulse: bool) {
        self.eye_t += dt;
        self.win_t += dt;
        self.contour_t += dt;
        self.tape_t += dt;
        self.full_t = if full_pulse { self.full_t + dt } else { 0.0 };
        if self.tape_t >= 1.0 / 15.0 {
            self.tape_t = 0.0;
            if self.tape.len() >= 15 * 40 {
                self.tape.remove(0);
            }
            self.tape.push(s.pos / s.bounds.max(Vec2::ONE));
        }
        if self.contour_t >= self.contour_dt {
            self.contour_t = 0.0;
            if self.contour.len() >= 256 {
                // partida larga: se queda uno de cada dos puntos y se sigue más despacio
                let mut k = 0;
                self.contour.retain(|_| {
                    k += 1;
                    k % 2 == 0
                });
                self.contour_dt *= 2.0;
            }
            self.contour.push(1.0 - s.pos.y / s.bounds.y.max(1.0));
        }
        let mut s = s;
        if let Some((_, q)) = self.past.iter().rev().nth(3) {
            s.drift = s.pos - *q;
        }
        while self.eye_t >= EYE_STEP {
            self.eye_t -= EYE_STEP;
            self.look(&s);
        }
        self.last = Some(s);

        for (i, v) in topics.iter().enumerate() {
            self.heat[i] += v * dt;
            self.seen[i] += v * dt;
        }
        self.heat[TOPICS] += dt;
        self.heat_n += dt;
        self.danger_sum += s.danger.min(1.5) * dt;
        if self.win_t >= 1.5 {
            let n = self.heat_n.max(0.01);
            let x: [f32; F] = std::array::from_fn(|i| self.heat[i] / n);
            let y = (self.pressure + 0.45 * self.danger_sum / n).min(2.0);
            self.pain.learn(&x, &[y]);
            if crate::gfx::DEBUG && std::env::var("PULSO_MENTE").is_ok() {
                let v: Vec<String> = x.iter().map(|v| format!("{v:.3}")).collect();
                println!("PRESION {y:.3} {}", v.join(" "));
            }
            self.tension += (y.min(1.4) - self.tension) * 0.35;
            self.heat = [0.0; F];
            self.heat_n = 0.0;
            self.win_t = 0.0;
            self.pressure = 0.0;
            self.danger_sum = 0.0;
        }
        self.quiet -= dt;
    }

    fn look(&mut self, s: &Sight) {
        let x = s.features();
        // ¿qué pasó con lo que vi hace 0.8 s?
        let lag = (HORIZON / EYE_STEP).round() as usize;
        self.past.push((x, s.pos));
        if self.past.len() > lag {
            let (x0, p0) = self.past.remove(0);
            let real = s.pos - p0;
            let y = [real.x / UNIT, real.y / UNIT];
            let guess = self.moves.predict(&x0);
            let e = (guess[0] - y[0]).powi(2) + (guess[1] - y[1]).powi(2);
            let e0 = y[0] * y[0] + y[1] * y[1];
            self.err += (e.min(16.0) * UNIT * UNIT - self.err) * 0.006;
            self.err_still += (e0.min(16.0) * UNIT * UNIT - self.err_still) * 0.006;
            self.samples += 1;
            if crate::gfx::DEBUG && std::env::var("PULSO_MENTE").is_ok() {
                let v: Vec<String> = x0.iter().map(|v| format!("{v:.3}")).collect();
                println!("VUELO {:.4} {:.4} {}", y[0], y[1], v.join(" "));
            }
            self.moves.learn(&x0, &y);
        }
        // hacia dónde esquivas: se compara tu altura antes y después de un susto
        match self.dodge_from {
            // solo cuenta el susto: el momento en que aparece el peligro
            None if s.danger > 0.45 && self.calm && self.past.len() >= lag => {
                self.calm = false;
                self.dodge_from = Some((s.pos.y, 0.0));
            }
            // descanso después de contar una: volver a tu sitio no es esquivar
            Some((y0, t)) if t < 0.0 => {
                self.dodge_from = if t + EYE_STEP >= 0.0 {
                    None
                } else {
                    Some((y0, t + EYE_STEP))
                };
            }
            Some((y0, t)) => {
                let t = t + EYE_STEP;
                let d = s.pos.y - y0;
                if d.abs() > 14.0 {
                    self.dodge[(d > 0.0) as usize] += 1;
                    self.dodge_from = Some((s.pos.y, -1.0));
                } else if t > 0.8 {
                    self.dodge_from = None;
                } else {
                    self.dodge_from = Some((y0, t));
                }
            }
            _ => {}
        }
        if s.danger < 0.25 {
            self.calm = true;
        }
        let gx = ((s.pos.x / s.bounds.x * GRID.0 as f32) as usize).min(GRID.0 - 1);
        let gy = ((s.pos.y / s.bounds.y * GRID.1 as f32) as usize).min(GRID.1 - 1);
        self.grid[gy * GRID.0 + gx] += EYE_STEP;
    }

    /// La cámara cambió de tamaño: las posiciones recordadas también.
    pub fn rescale(&mut self, k: Vec2) {
        for r in self.reads.iter_mut() {
            r.pos *= k;
            r.from *= k;
        }
        for (_, p) in self.past.iter_mut() {
            *p *= k;
        }
    }

    /// Lo que se vio antes de un salto (entrar a otra nave, cambiar de escenario) ya no sirve.
    pub fn blink(&mut self) {
        self.past.clear();
        self.dodge_from = None;
        self.reads.clear();
    }

    /// Algo te apretó: un golpe (1), un roce (0.06), soltar el Pulso (0.3)...
    pub fn feel(&mut self, k: f32) {
        self.pressure += k;
    }

    // ───────────────────────── lo que sabe ─────────────────────────

    /// Dónde cree que vas a estar dentro de `t` segundos.
    pub fn foresee(&self, t: f32) -> Option<Vec2> {
        let s = self.last.as_ref()?;
        let g = self.moves.predict(&s.features());
        let k = (t / HORIZON).min(1.7);
        let d = vec2(g[0], g[1]) * UNIT * k;
        let d = d.clamp_length_max(130.0 * t.max(0.1));
        Some((s.pos + d).clamp(vec2(8.0, 14.0), s.bounds - vec2(8.0, 6.0)))
    }

    /// Qué tan bien te lee (0..1): cuánto mejora frente a suponer que te quedas quieto.
    pub fn reading(&self) -> f32 {
        let trust = (self.samples as f32 / 220.0).min(1.0);
        ((1.0 - (self.err + 20.0) / (self.err_still + 20.0)) * trust).clamp(0.0, 0.99)
    }

    pub fn weight(&self, t: Topic) -> f32 {
        self.pain.w[0][t as usize]
    }

    /// Lo que más te aprieta de lo que ya enfrentaste de verdad.
    pub fn worst(&self) -> Option<Topic> {
        self.ranking().first().map(|x| x.0)
    }

    /// De mayor a menor presión, solo lo que viste al menos unos segundos.
    pub fn ranking(&self) -> Vec<(Topic, f32)> {
        let mut v: Vec<(Topic, f32)> = ALL_TOPICS
            .iter()
            .filter(|t| !matches!(t, Topic::Boss | Topic::Kin) && self.seen[**t as usize] > 4.0)
            .map(|t| (*t, self.weight(*t)))
            .collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }

    /// La celda de la pantalla donde pasas más tiempo, y qué parte del total es.
    pub fn haunt(&self) -> (Vec2, f32) {
        let total: f32 = self.grid.iter().sum();
        let (i, v) = self
            .grid
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap_or((0, &0.0));
        let c = vec2(
            ((i % GRID.0) as f32 + 0.5) / GRID.0 as f32,
            ((i / GRID.0) as f32 + 0.5) / GRID.1 as f32,
        );
        (c, v / total.max(0.1))
    }

    /// El lado hacia donde esquivas casi siempre: (hacia abajo, proporción).
    pub fn lean(&self) -> Option<(bool, f32)> {
        let [up, down] = self.dodge;
        let n = up + down;
        if n < 10 {
            return None;
        }
        let k = up.max(down) as f32 / n as f32;
        (k >= 0.6).then_some((down > up, k))
    }

    /// Cuánta presión quiere el director ahora: olas de tensión y descanso. Afloja si estás por
    /// caer y aprieta si vas sobrado.
    pub fn target(&self, time: f32, hull: i32, hull_max: i32, depth: f32) -> f32 {
        let wave = 0.5 + 0.5 * (time * 0.24).sin();
        let base = 0.22 + 0.05 * depth + 0.34 * wave;
        if hull <= 1 && hull_max > 1 {
            base * 0.6
        } else {
            base
        }
    }

    /// Qué tan buena idea es mandar algo de este tipo ahora (alrededor de 1).
    pub fn fit(&self, t: Topic, target: f32) -> f32 {
        let want = (target - self.tension * 0.6).max(0.02);
        let k = (self.weight(t).max(0.0) * 1.6 - want) / 0.22;
        0.35 + 1.5 * (-k * k).exp()
    }

    /// Tu vuelo convertido en melodía: `n` alturas de 0 a 9 que siguen la forma de tus
    /// movimientos (se reparte por rangos, así usa todas las notas aunque te muevas poco).
    pub fn melody(&self, n: usize) -> Option<Vec<i32>> {
        if self.contour.len() < n * 2 {
            return None;
        }
        // el tramo más movido
        let c = &self.contour;
        let span = |i: usize| (i..i + n - 1).map(|k| (c[k + 1] - c[k]).abs()).sum::<f32>();
        let best = (0..=c.len() - n).max_by(|a, b| span(*a).total_cmp(&span(*b)))?;
        let part = &c[best..best + n];
        let lo = part.iter().cloned().fold(f32::MAX, f32::min);
        let hi = part.iter().cloned().fold(f32::MIN, f32::max);
        Some(
            part.iter()
                .map(|v| ((v - lo) / (hi - lo).max(0.02) * 9.0).round() as i32)
                .collect(),
        )
    }

    // ───────────────────────── la voz ─────────────────────────

    /// El reloj de la voz: corre aunque el mundo esté detenido.
    pub fn speak(&mut self, dt: f32) {
        if let Some(v) = &mut self.voice {
            v.t += dt;
            if v.t > v.life {
                self.voice = None;
            }
        }
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.fresh = true;
        let text = text.into();
        let life = 2.6 + crate::idioma::tr(&text).chars().count() as f32 * 0.055;
        self.voice = Some(Voice { text, t: 0.0, life });
        self.quiet = 11.0;
    }

    /// Dice algo solo si lleva rato callado y no lo había dicho.
    pub fn say_once(&mut self, id: u8, text: impl Into<String>) -> bool {
        if self.said.contains(&id) || self.quiet > 0.0 || self.voice.is_some() {
            return false;
        }
        self.said.push(id);
        self.say(text);
        true
    }

    /// Busca algo cierto que decirte. Devuelve la contramedida que se gana, si hay.
    pub fn think(&mut self, run_t: f32, grazes: u32) -> Option<Counter> {
        if self.quiet > 0.0 || self.voice.is_some() {
            return None;
        }
        if run_t > 16.0 && self.say_once(0, "TE ESTOY MIRANDO.") {
            return None;
        }
        if let Some((down, k)) = self.lean() {
            let side = if down { "ABAJO" } else { "ARRIBA" };
            let pct = (k * 100.0).round() as i32;
            if self.say_once(
                1,
                format!("EL {pct}% DE LAS VECES ESQUIVAS HACIA {side}. YA CERRÉ ESE LADO."),
            ) {
                return Some(Counter::Close(down));
            }
        }
        let (c, k) = self.haunt();
        if run_t > 70.0 && k > 0.2 && self.say_once(2, "SIEMPRE VUELVES AL MISMO RINCÓN. TE DEJÉ ALGO AHÍ.") {
            return Some(Counter::Trap(c));
        }
        if self.samples > 900 && self.reading() > 0.3 {
            let pct = (self.reading() * 100.0).round() as i32;
            if self.say_once(
                3,
                format!("YA ADIVINO EL {pct}% DE TUS GIROS. MÍRATE: ESA SILUETA ERES TÚ EN UN MOMENTO."),
            ) {
                return Some(Counter::Volley);
            }
        }
        if run_t > 60.0 {
            if let Some(t) = self.worst() {
                if self.say_once(4, format!("{} TE CUESTAN. VOY A MANDAR MÁS.", t.name())) {
                    return Some(Counter::More(t));
                }
            }
        }
        if run_t > 90.0 {
            let rate = grazes as f32 / run_t * 60.0;
            if rate > 25.0 && self.say_once(5, format!("{grazes} ROCES. TE GUSTA EL FILO.")) {
                return None;
            }
            if rate < 5.0 && self.say_once(6, "LES TIENES MIEDO A LAS BALAS. ELLAS LO NOTAN.") {
                return None;
            }
        }
        if self.full_t > 22.0 && self.say_once(7, "GUARDAS EL PULSO COMO SI FUERA A ALCANZARTE.") {
            return None;
        }
        if self.fooled >= 5
            && self.fooled > self.hits * 3
            && self.say_once(8, "CAMBIASTE. ME GUSTA. TENGO QUE EMPEZAR DE NUEVO.")
        {
            return None;
        }
        None
    }
}

/// Lo que el Corazón hace con lo que aprendió.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Counter {
    /// Cierra el lado hacia donde esquivas (true = abajo).
    Close(bool),
    /// Minas en tu rincón favorito (en fracción de pantalla).
    Trap(Vec2),
    /// Varias lecturas seguidas.
    Volley,
    /// Más de lo que te cuesta.
    More(Topic),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un jugador inventado con una costumbre fija: el modelo tiene que descubrirla.
    #[test]
    fn descubre_una_costumbre() {
        let mut m = Mente::new();
        let b = vec2(480.0, 270.0);
        let mut pos = vec2(100.0, 135.0);
        let mut seed = 7u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.0
        };
        let mut goal = 135.0;
        let mut danger = 0.0;
        for k in 0..(60 * 90) {
            if k % 90 == 0 {
                // cuando hay peligro huye hacia arriba; si no, vuelve al centro
                danger = if rnd() < 0.5 { 1.0 } else { 0.0 };
                goal = if danger > 0.0 {
                    50.0 + rnd() * 20.0
                } else {
                    140.0 + rnd() * 30.0
                };
            }
            let v = ((goal - pos.y) * 4.0).clamp(-140.0, 140.0);
            pos.y += v / 60.0;
            let s = Sight {
                pos,
                vel: vec2(0.0, v),
                push: Vec2::ZERO,
                danger,
                aim: 0.0,
                loot: Vec2::ZERO,
                drift: Vec2::ZERO,
                bounds: b,
            };
            m.watch(1.0 / 60.0, s, &[0.0; TOPICS], false);
        }
        assert!(m.reading() > 0.35, "lectura {}", m.reading());
        let (down, k) = m.lean().expect("debería notar el lado");
        assert!(!down || k < 0.75, "{down} {k}");
        assert!(m.melody(12).is_some());
    }

    /// La presión se le atribuye a la causa correcta aunque aparezca mezclada con otras.
    #[test]
    fn sabe_que_te_cuesta() {
        let mut m = Mente::new();
        for k in 0..400 {
            let lancers = (k % 3 == 0) as u32 as f32;
            let rocks = (k % 2 == 0) as u32 as f32;
            let mut x = [0.0; TOPICS];
            x[Topic::Lancer as usize] = lancers;
            x[Topic::Rocks as usize] = rocks;
            x[Topic::Common as usize] = 1.0;
            m.feel(0.9 * lancers + 0.05 * rocks);
            let s = Sight {
                pos: vec2(100.0, 100.0),
                vel: Vec2::ZERO,
                push: Vec2::ZERO,
                danger: 0.0,
                aim: 0.0,
                loot: Vec2::ZERO,
                drift: Vec2::ZERO,
                bounds: vec2(480.0, 270.0),
            };
            m.watch(1.51, s, &x, false);
        }
        assert_eq!(m.worst(), Some(Topic::Lancer));
        assert!(m.weight(Topic::Lancer) > 0.6 && m.weight(Topic::Rocks) < 0.25);
    }
}
