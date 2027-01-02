//! Un momento para mirar.
//!
//! Hay cosas que pasan demasiado rápido para verlas: la llegada a otra realidad, o la nave que
//! sigue cayendo en el borde del agujero negro. Mientras dura una mirada el mundo casi se detiene,
//! nadie dispara y nada te toca; se apaga el marcador, bajan las franjas de cine y abajo se escribe
//! lo que estás viendo. Después, todo sigue donde iba.

use crate::dibujo::{disc, line, ring};
use crate::eclipse::Dark;
use crate::flota::{paint_ship, Form};
use crate::gfx::*;
use crate::grieta::{Phase, World};
use crate::idioma::{tr, typed};
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;

/// Lo que dura la llegada a otra realidad, y la mirada a la nave que cayó (nunca más de 8 s).
const ARRIVAL: f32 = 5.6;
const FALLEN: f32 = 6.8;
/// Cuánto más lejos se pone la cámara al llegar.
const FAR: f32 = 1.42;
/// Cuánto acerca la lupa.
const CLOSE: f32 = 3.0;
/// Los hilos que la detienen, como se ven de cerca.
const THREADS: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sight {
    /// Acabas de cruzar una grieta: primero se ve dónde estás.
    Arrival(World),
    /// La nave congelada en el borde del agujero negro: qué le pasó.
    Fallen,
}

pub struct Gaze {
    pub what: Sight,
    pub t: f32,
    len: f32,
    /// Renglones: en qué segundo empieza cada uno y si va en letra grande.
    rows: Vec<(f32, String, bool)>,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Gaze {
    /// Qué tan metida está la escena (0..1): entra y sale suave.
    pub fn k(&self) -> f32 {
        ease(0.0, 0.45, self.t) * (1.0 - ease(self.len - 0.5, self.len, self.t))
    }
}

impl Game {
    pub fn gazing(&self) -> bool {
        self.gaze.is_some()
    }

    /// A qué paso va el mundo mientras miras.
    pub fn gaze_tempo(&self) -> f32 {
        match &self.gaze {
            Some(g) => {
                let slow = match g.what {
                    Sight::Arrival(_) => 0.30,
                    Sight::Fallen => 0.07,
                };
                1.0 - (1.0 - slow) * g.k()
            }
            None => 1.0,
        }
    }

    pub fn begin_gaze(&mut self, what: Sight) {
        if self.duo_on() || self.gaze.is_some() {
            // entre dos, los relojes de los dos mundos tienen que ir juntos
            return;
        }
        let (len, rows) = match what {
            Sight::Arrival(w) => {
                let (name, what) = w.title();
                let mut rows = vec![(0.35, name.to_string(), true), (1.0, what.to_string(), false)];
                if !self.rescuing() {
                    rows.push((2.6, w.rule().to_string(), false));
                }
                let mut len = ARRIVAL;
                if self.meets_in(w).is_some() {
                    // aquí vive una de tus otras versiones, y se puede ir contigo: un renglón más, y
                    // un momento más para leerlo
                    rows.push((3.9, crate::encuentro::arrival_hint(w).to_string(), false));
                    len += 1.3;
                }
                (len, rows)
            }
            Sight::Fallen => {
                let rows = if self.run.lap == 0 {
                    vec![
                        (0.7, "ERES TÚ: OTRO TÚ, QUE LLEGÓ HASTA AQUÍ ANTES.", false),
                        (2.5, "CAYÓ. Y EN ESTE BORDE EL TIEMPO CASI NO PASA:", false),
                        (4.3, "PARA ELLA, TODAVÍA ESTÁ CAYENDO.", false),
                    ]
                } else {
                    vec![
                        (0.7, "OTRA VEZ ELLA. OTRA VEZ AQUÍ.", false),
                        (2.5, "EN ESTE BORDE EL TIEMPO CASI NO PASA:", false),
                        (4.3, "TODAVÍA TE ESTÁ ESPERANDO.", false),
                    ]
                };
                (
                    FALLEN,
                    rows.into_iter().map(|(t, s, b)| (t, s.to_string(), b)).collect(),
                )
            }
        };
        self.gaze = Some(Gaze {
            what,
            t: 0.0,
            len,
            rows,
        });
        self.banners.clear();
        self.tip = None;
        self.ebullets.retain(|e| e.pos.distance(self.player) > 50.0);
        if what == Sight::Fallen {
            self.snd(Sfx::Star);
        }
        self.note(&format!("mirada {what:?}"));
    }

    pub fn update_gaze(&mut self, real_dt: f32) {
        let Some(g) = &mut self.gaze else { return };
        if self.mode != Mode::Play || !self.alive {
            self.gaze = None;
            return;
        }
        if self.paused {
            return;
        }
        let was = g.t;
        g.t += real_dt;
        let (t, len, what) = (g.t, g.len, g.what);
        let starts: Vec<f32> = g.rows.iter().map(|r| r.0).collect();
        self.invuln = self.invuln.max(0.3);
        if starts.iter().any(|s| was < *s && t >= *s) {
            self.snd(Sfx::Card);
        }
        if let Sight::Arrival(w) = what {
            // primero de lejos; al final la cámara vuelve a donde se juega
            let near = t > len - 1.1 || self.rift.inside() != Some(w);
            self.cam.goal = if near { w.zoom() } else { (w.zoom() * FAR).min(2.15) };
            self.cam.rate = if near { 1.5 } else { 0.8 };
        }
        if t < len {
            return;
        }
        self.gaze = None;
        let p = self.player;
        self.ebullets.retain(|e| e.pos.distance(p) > 64.0);
        self.invuln = self.invuln.max(1.2);
        match what {
            Sight::Arrival(w) => {
                if self.rift.phase == Phase::In && !self.rescuing() {
                    self.tip = Some((w.title().1.to_string(), w.rule().to_string(), 6.0));
                }
            }
            Sight::Fallen => {
                if self.run.dark == Dark::Falling {
                    self.tip = Some((
                        "TU NAVE, CONGELADA EN EL BORDE".into(),
                        "QUÉDATE A SU LADO HASTA SACARLA".into(),
                        8.0,
                    ));
                }
            }
        }
    }

    /// La lupa: dónde va en la pantalla, su radio, qué punto de la pantalla agranda y cuánto.
    pub fn loupe(&self) -> Option<(Vec2, f32, Vec2, f32)> {
        let g = self.gaze.as_ref().filter(|g| g.what == Sight::Fallen)?;
        let (q, _) = self.fallen_at()?;
        let focus = self.to_view(q);
        let (vw, vh) = (self.screen.x, self.screen.y);
        let grow = ease(0.1, 0.6, g.t) * (1.0 - ease(g.len - 0.55, g.len - 0.1, g.t));
        let r = (vh * 0.29).min(84.0) * grow;
        if r < 2.0 {
            return None;
        }
        // del lado contrario al de la nave, para no taparla
        let side = if focus.x > vw * 0.5 { 0.27 } else { 0.73 };
        let home = vec2((vw * side).round(), (vh * 0.42).round());
        Some((focus.lerp(home, grow), r, focus, CLOSE))
    }

    /// Lo que se ve dentro de la lupa: la nave, de cerca y nítida, con el disco pasando por detrás
    /// y los hilos que todavía la detienen.
    fn draw_closeup(&self, at: Vec2, r: f32, age: f32, mats: &Mats) {
        let Some((_, a)) = self.fallen_at() else { return };
        let u = self.hole.tug;
        disc(at, r, Color::new(0.020, 0.008, 0.036, 1.0));
        // el disco del agujero: arcos alrededor de un centro que queda fuera de la lupa
        let inward = -Vec2::from_angle(a);
        let core = at + inward * r * 2.15;
        let base = a;
        for i in 0..16 {
            let k = i as f32;
            let rr = r * (1.20 + 0.125 * k);
            let hot = (0.95 - 0.052 * k + 0.05 * (age * 1.3 + k * 1.7).sin()).clamp(0.08, 0.97);
            let col = ramp_color(Ramp::Fire, hot);
            const N: usize = 44;
            let mut prev: Option<Vec2> = None;
            for j in 0..=N {
                let th = base - 0.60 + 1.20 * j as f32 / N as f32;
                let p = core + Vec2::from_angle(th) * rr;
                let inside = p.distance(at) < r - 1.5;
                // el gas casi no avanza: se ve a rayas, quieto
                let streak = ((th * (26.0 + 3.0 * k) + k * 2.3 - age * 0.05).sin() + 0.35).clamp(0.0, 1.0);
                let see = (0.92 - 0.045 * k) * (0.40 + 0.60 * streak);
                if let (Some(q), true) = (prev, inside) {
                    line(q, p, if i < 7 { 2.0 } else { 1.0 }, alpha(col, see));
                }
                prev = inside.then_some(p);
            }
        }
        // los hilos que la detienen salen del borde
        let g = r / 23.0;
        let side = Vec2::from_angle(a + std::f32::consts::FRAC_PI_2);
        let ship = at - inward * r * 0.10;
        // una sombra la separa del brillo del disco
        for (rr, al) in [(0.44, 0.30), (0.36, 0.40), (0.28, 0.50)] {
            disc(ship, r * rr, Color::new(0.012, 0.0, 0.03, al));
        }
        for i in (0..THREADS).filter(|i| u * (THREADS as f32) < *i as f32 + 1.0) {
            let s = i as f32 - (THREADS as f32 - 1.0) * 0.5;
            let from = at + (inward * 0.96 + side * s * 0.13).normalize() * (r - 2.0);
            let to = ship + side * s * 4.4 * g;
            let mut p = from;
            for n in 1..=10 {
                let f = n as f32 / 10.0;
                let wob = 1.6 * (age * 9.0 + i as f32 * 1.9 + f * 5.0).sin() * (f * std::f32::consts::PI).sin();
                let z = from.lerp(to, f) + side * wob;
                line(p, z, 1.0, if (n + i) % 3 == 0 { WHITE } else { pal(10) });
                p = z;
            }
        }
        // ella: cae de cabeza, casi quieta
        let ang = a + std::f32::consts::PI + 0.05 * (age * 2.3).sin();
        let look = vec4(0.12 * u, 0.0, 0.15 + 0.85 * u, 0.4 + 0.6 * u);
        let state = vec4(
            0.4 + 0.6 * u,
            0.20 * (1.0 - u) * (0.7 + 0.3 * (age * 5.0).sin()),
            0.0,
            1.0,
        );
        paint_ship(&mats.beasts, Form::Eclipse, ship.floor(), ang, g, 0.0, look, state, age);
        gl_use_material(&mats.ui);
    }

    /// Lo que se ve en lugar del marcador mientras dura.
    pub fn draw_gaze(&self, txt: &Txt, mats: &Mats) {
        let Some(g) = &self.gaze else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let k = g.k();
        let bar = (vh * 0.075 * k).round();
        draw_rectangle(0.0, 0.0, vw, bar, pal(25));
        draw_rectangle(0.0, vh - bar, vw, bar, pal(25));
        if let Some((at, r, focus, mag)) = self.loupe() {
            // de dónde sale lo que se ve en la lupa
            let small = r / mag;
            let c = alpha(pal(10), 0.85 * k);
            ring(focus, small, c);
            let d = at - focus;
            let l = d.length();
            if l > r + small + 2.0 {
                let u = d / l;
                let n = vec2(-u.y, u.x);
                line(focus + n * small, at + n * r, 1.0, alpha(c, 0.55 * k));
                line(focus - n * small, at - n * r, 1.0, alpha(c, 0.55 * k));
            }
            self.draw_closeup(at, r, g.t, mats);
            ring(at, r + 1.0, c);
            ring(at, r + 2.0, alpha(pal(25), 0.8 * k));
        }
        // los renglones, escritos letra por letra y centrados abajo
        let wide = |s: &str, size: u16| txt.width(s, size);
        let rows: Vec<&(f32, String, bool)> = g.rows.iter().filter(|r| g.t >= r.0).collect();
        let fade = 1.0 - ease(g.len - 0.6, g.len - 0.1, g.t);
        let mut y = (vh * 0.80).round() - 11.0 * (g.rows.len() as f32 - 2.0).max(0.0);
        gl_use_material(&mats.text_ui);
        for (i, (at, s, big)) in g.rows.iter().enumerate() {
            let size: u16 = if *big && wide(s, 16) <= vw - 20.0 { 16 } else { 8 };
            let step = if size == 16 { 19.0 } else { 11.0 };
            if rows.len() > i {
                let n = ((g.t - at) * 30.0) as usize;
                let shown = typed(s, n);
                let x = ((vw - wide(s, size)) * 0.5).round();
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 2.0)] {
                    txt.draw(&shown, x + dx, y + dy, size, alpha(pal(25), fade));
                }
                let done = n >= tr(s).chars().count();
                let c = match (big, i) {
                    (true, _) => pal(10),
                    (_, 2) if done => pal(19),
                    _ => WHITE,
                };
                txt.draw(&shown, x, y, size, alpha(c, fade));
            }
            y += step;
        }
        gl_use_material(&mats.ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La mirada a la nave caída no pasa de ocho segundos, y todo lo que dice alcanza a leerse.
    #[test]
    fn las_miradas_son_cortas() {
        assert!(FALLEN <= 8.0 && ARRIVAL <= 6.0);
        let g = Gaze {
            what: Sight::Fallen,
            t: 0.0,
            len: FALLEN,
            rows: Vec::new(),
        };
        assert_eq!(g.k(), 0.0);
        let mid = Gaze { t: FALLEN * 0.5, ..g };
        assert!(mid.k() > 0.99);
    }
}
