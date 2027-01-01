//! Efectos de pantalla completa y escombros. Aquí solo se decide cuánto hay de cada uno; quien
//! los dibuja es el shader de composición (`COMP_FRAG` en gfx.rs).

use crate::gfx::*;
use crate::juego::*;
use crate::naves::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

/// Todo va de 0 a 1 salvo que se diga otra cosa.
#[derive(Default)]
pub struct Fx {
    /// Franjas corridas, como una señal rota.
    pub glitch: f32,
    /// Separación de colores hacia los bordes (píxeles).
    pub prism: f32,
    pub kaleido: f32,
    /// Remolino (radianes en el centro).
    pub swirl: f32,
    /// Cuánto queda del cuadro anterior: estelas.
    pub trail: f32,
    /// Vidrio roto.
    pub crack: f32,
    /// Estirón hacia el centro, como un salto.
    pub rush: f32,
    /// Giro de todos los colores (vueltas).
    pub hue: f32,
    /// Onda en negativo: centro, radio y velocidad.
    pub neg: Option<(Vec2, f32, f32)>,
    /// Centro del remolino, el caleidoscopio y el estirón (mundo).
    pub focus: Vec2,
    /// Para quien prefiere menos movimiento.
    pub soft: bool,
    /// Semilla de las grietas de ahora.
    pub shatter: f32,
}

impl Fx {
    pub fn hurt(&mut self) {
        self.glitch = 1.0;
        self.prism = 5.0;
    }
    pub fn pulse(&mut self, p: Vec2) {
        self.focus = p;
        self.swirl = 1.5;
        self.trail = 0.9;
        self.rush = 0.5;
        self.neg = Some((p, 0.0, 520.0));
    }
    pub fn phase(&mut self, p: Vec2) {
        self.focus = p;
        self.glitch = self.glitch.max(0.7);
        self.prism = 6.0;
        self.swirl = -0.9;
        self.trail = self.trail.max(0.8);
    }
    pub fn boss_down(&mut self, p: Vec2) {
        self.focus = p;
        self.neg = Some((p, 0.0, 430.0));
        self.trail = 0.93;
        self.prism = 8.0;
        self.kaleido = 0.85;
        self.rush = 0.8;
    }
    pub fn slam(&mut self) {
        self.crack = 1.0;
        self.shatter = gen_range(0.0, 90.0);
        self.glitch = 1.0;
        self.prism = 9.0;
        self.trail = 0.85;
    }

    pub fn update(&mut self, dt: f32) {
        let fall = |v: &mut f32, k: f32| {
            *v *= (-k * dt).exp();
            if v.abs() < 0.01 {
                *v = 0.0;
            }
        };
        fall(&mut self.glitch, 3.4);
        fall(&mut self.prism, 2.6);
        fall(&mut self.kaleido, 1.5);
        fall(&mut self.swirl, 1.9);
        fall(&mut self.trail, 1.1);
        fall(&mut self.crack, 0.8);
        fall(&mut self.rush, 2.2);
        if let Some((_, r, v)) = &mut self.neg {
            *r += *v * dt;
            if *r > 900.0 {
                self.neg = None;
            }
        }
    }
}

/// Pieza de nave que sale volando.
pub struct Debris {
    pub pos: Vec2,
    vel: Vec2,
    ang: f32,
    spin: f32,
    id: usize,
    coat: Coat,
    ramp: Ramp,
    life: f32,
    max: f32,
}

impl Game {
    pub fn throw_debris(&mut self, d: &Detonation) {
        if self.debris.len() > 70 {
            return;
        }
        let coat = Coat {
            hull: pal(21),
            trim: pal(RAMPS[d.ramp as usize][1]),
            beat: -1.0,
        };
        let n = if d.r > 10.0 { 3 } else { 1 };
        for _ in 0..n {
            let life = gen_range(0.8, 1.7);
            self.debris.push(Debris {
                pos: d.pos,
                vel: rand_dir() * gen_range(40.0, 150.0) + vec2(-20.0, 0.0),
                ang: gen_range(0.0, TAU),
                spin: gen_range(-14.0, 14.0),
                id: atlas_id(d.part, d.r.min(9.0)),
                coat,
                ramp: d.ramp,
                life,
                max: life,
            });
        }
    }

    pub fn update_debris(&mut self, dt: f32) {
        for d in self.debris.iter_mut() {
            d.life -= dt;
            d.pos += d.vel * dt;
            d.vel *= 1.0 / (1.0 + 0.9 * dt);
            d.ang += d.spin * dt;
            if gen_range(0.0, 1.0) < dt * 34.0 {
                self.parts
                    .spark(d.pos, d.vel * 0.12, gen_range(0.2, 0.5), 1.6, d.ramp, 1, d.life > 0.5);
            }
        }
        self.debris.retain(|d| d.life > 0.0);
    }

    pub fn draw_debris(&self, atlas: &Atlas, shadow: Option<Color>) {
        if self.debris.is_empty() {
            return;
        }
        if shadow.is_none() {
            atlas.begin();
        }
        for d in &self.debris {
            let k = (d.life / d.max).min(1.0);
            // al final parpadean y desaparecen
            if k < 0.3 && (self.time * 22.0).fract() < 0.4 {
                continue;
            }
            match shadow {
                // vuelan alto: la sombra queda lejos
                Some(c) => atlas.draw(d.id, d.pos + vec2(5.0, 9.0) * (0.4 + k), d.ang, c),
                None => atlas.hull(d.id, d.pos, d.ang, &d.coat),
            }
        }
        if shadow.is_none() {
            atlas.end();
        }
    }

    /// Efectos que dependen de lo que está pasando, no de un golpe puntual.
    pub fn mood_fx(&mut self) {
        let t = self.time;
        let fever = self.mult.saturating_sub(3) as f32 / 5.0;
        let visited = self.visited();
        let past = self.heart().is_some_and(|h| match &h.called {
            Some(c) => c.faded(),
            None => h.memory().is_some_and(|(_, edge)| edge < 0.35),
        });
        let fx = &mut self.fx;
        if self.x.pocket > 0.0 {
            // la dimensión de bolsillo es un caleidoscopio que respira
            fx.focus = self.bounds * 0.5;
            fx.kaleido = fx.kaleido.max(0.3 + 0.3 * (t * 1.1).sin());
            fx.trail = fx.trail.max(0.78);
        }
        if self.x.time_k() < 0.7 {
            fx.trail = fx.trail.max(0.82);
            fx.prism = fx.prism.max(2.0);
        }
        if fever > 0.0 {
            // con la racha alta, todo empieza a dejar estela
            fx.trail = fx.trail.max(0.45 + 0.35 * fever);
        }
        // y si dura, los colores se van corriendo
        let goal = if past {
            // un recuerdo se ve con los colores al revés
            0.5
        } else if fever >= 0.6 {
            (t * 0.12).sin() * 0.1 * fever
        } else {
            0.0
        };
        let quick = if past {
            0.06
        } else if visited {
            0.16
        } else {
            0.03
        };
        fx.hue += (goal - fx.hue) * quick;
        if self.nest.breach > 0.0 && self.nest.shrink <= 0.0 {
            if let Some(p) = self.foes.iter().find(|f| f.role == Role::Colossus).map(|f| f.ship.pos) {
                fx.focus = p;
                fx.swirl = fx.swirl.max(0.35 + 0.15 * (t * 4.0).sin());
            }
        }
    }
}
