//! Realidad 0: el tiempo camina contigo.
//!
//! Tinta sobre papel. Aquí nada avanza si tú no avanzas: las balas se quedan colgadas en el
//! aire hasta que mueves el dedo. El reloj del fondo corre igual, solo cuando te mueves. Hay
//! que hacerlo dar la vuelta completa atravesando lo que haya enfrente.

use crate::dibujo::line;
use crate::gfx::*;
use crate::grieta::{Phase, World};
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Segundos de tiempo de verdad que hay que caminar.
const TURN: f32 = 23.0;

#[derive(Default)]
pub struct Still {
    /// Qué tan rápido corre todo (0 = quieto).
    pub k: f32,
    /// Tiempo caminado.
    pub walked: f32,
    next: f32,
    wall: u32,
    end: f32,
    tick: f32,
    /// Segundos sin moverte.
    idle: f32,
    /// Cuánto llevas sin moverte de verdad (se gasta al moverte).
    stuck: f32,
    taught: bool,
}

impl Still {
    /// Ángulos de las agujas: hora y minutero.
    pub fn hands(&self) -> (f32, f32) {
        let u = (self.walked / TURN).min(1.0);
        (-PI * 0.5 - (1.0 - u) * TAU / 12.0, -PI * 0.5 + u * TAU)
    }

    pub fn progress(&self) -> f32 {
        (self.walked / TURN).min(1.0)
    }
}

impl Game {
    pub fn start_still(&mut self) {
        self.rift.still = Still {
            k: 1.0,
            next: 0.5,
            ..Default::default()
        };
    }

    /// Cuánto camina el tiempo: lo que te mueves, y casi nada si te quedas quieto.
    pub fn rift_tempo(&mut self, real_dt: f32) -> f32 {
        if !self.rift.is(World::Still) || self.rift.still.end > 0.0 {
            return 1.0;
        }
        let moved = self.orden.arrastre.length() / real_dt.max(0.004);
        let keys = if self.orden.dir != Vec2::ZERO { 150.0 } else { 0.0 };
        let s = &mut self.rift.still;
        // si te quedas parado mucho rato, el reloj pierde la paciencia
        let low = 0.025 + 0.4 * ((s.stuck - 7.0) / 8.0).clamp(0.0, 1.0);
        let want = (moved.max(keys) / 105.0).clamp(low, 1.12);
        let want = self.duo_still_clock(want);
        let s = &mut self.rift.still;
        s.stuck = if want > 0.45 {
            (s.stuck - real_dt * 4.0).max(0.0)
        } else {
            s.stuck + real_dt
        };
        // arranca de golpe y frena suave: así un toque corto también cuenta
        let rate = if want > s.k { 22.0 } else { 9.0 };
        s.k += (want - s.k) * (1.0 - (-rate * real_dt).exp());
        s.idle = if want < 0.2 { s.idle + real_dt } else { 0.0 };
        s.k
    }

    pub fn update_still(&mut self, dt: f32, _pdt: f32) {
        let b = self.bounds;
        let bs = self.bspeed();
        let level = self.run.tier();
        let mut s = std::mem::take(&mut self.rift.still);
        s.walked += dt;
        s.next -= dt;
        s.tick -= dt;
        if s.tick <= 0.0 && s.end <= 0.0 {
            s.tick = 1.0;
            self.snd(Sfx::Dock);
        }
        if s.idle > 0.7 && !s.taught {
            s.taught = true;
            self.float_text(self.player + vec2(0.0, -16.0), "MIRA: TODO SE DETUVO", Ramp::Red);
        }
        if s.next <= 0.0 && s.walked < TURN - 2.0 && s.end <= 0.0 {
            s.wall += 1;
            let w = s.wall;
            s.next = 2.05;
            match w % 5 {
                // un muro con una puerta que sube y baja
                1 | 3 => {
                    let gap = b.y * (0.5 + 0.32 * (w as f32 * 1.9).sin());
                    let mut y = 8.0;
                    let mut i = 0;
                    while y < b.y {
                        if (y - gap).abs() > 17.0 {
                            let x = b.x + 6.0 + 18.0 * (y * 0.045 + w as f32).sin();
                            self.enemy_shot(vec2(x, y), vec2(-88.0 * bs, 0.0), ShotKind::Orb);
                        }
                        y += 11.0;
                        i += 1;
                    }
                    let _ = i;
                }
                // flores que se abren
                2 => {
                    for (fx, fy) in [(0.72, 0.28), (0.86, 0.70)] {
                        let c = b * vec2(fx, fy);
                        for k in 0..22 {
                            let a = k as f32 * TAU / 22.0;
                            let v = 44.0 + 22.0 * (a * 5.0).cos();
                            self.enemy_shot(c, Vec2::from_angle(a) * v * bs, ShotKind::Dot);
                        }
                    }
                }
                // agujas que te apuntan de todos lados
                4 => {
                    for k in 0..10 {
                        let a = k as f32 * TAU / 10.0 + 0.3;
                        let p = self.player + Vec2::from_angle(a) * 118.0;
                        let p = p.clamp(vec2(4.0, 16.0), b - 4.0);
                        let d = dir_or(self.player - p, Vec2::NEG_X);
                        self.enemy_shot(p, d * 40.0 * bs, ShotKind::Needle);
                    }
                }
                _ => {
                    let beats = crate::patron::invent(level, 1.0);
                    self.play(
                        beats,
                        crate::forja::Muzzle::At(vec2(b.x * 0.84, b.y * gen_range(0.3, 0.7))),
                    );
                }
            }
            if w % 3 == 0 && self.foes.len() < 5 {
                self.spawn_formation(if w % 2 == 0 { Formation::Pincer } else { Formation::Vee }, false);
            }
        }
        if s.walked >= TURN && s.end <= 0.0 {
            // las doce: todo lo que colgaba se vuelve polvo
            s.end = 0.01;
            let all: Vec<Vec2> = self.ebullets.iter().map(|e| e.pos).collect();
            for (i, p) in all.iter().enumerate() {
                self.parts.burst(*p, Ramp::Steel, 3, 60.0, 0.6);
                if i % 5 == 0 {
                    self.spawn_gems(*p, 1);
                }
            }
            self.ebullets.clear();
            self.banner("LAS DOCE EN PUNTO", "EL TIEMPO TE DEBE UNA", Ramp::Red);
            self.snd(Sfx::Fusion);
            self.shake = 6.0;
            self.fx.phase(b * vec2(0.6, 0.44));
            self.push_wave(b * vec2(0.6, 0.44), 3.0, 380.0);
        }
        if s.end > 0.0 {
            s.end += dt;
        }
        // las balas del jugador también esperan
        let done = s.end > 2.6;
        self.rift.still = s;
        if done {
            self.close_rift(true);
        }
    }

    /// Por dónde van a pasar las balas cuando te muevas.
    pub fn draw_still_paths(&self) {
        let k = if self.flota.walk > 0.0 {
            // (con el Pulso de la MINUTERA pasa lo mismo en cualquier lado)
            1.0 - self.flota.walk_k.min(1.0)
        } else if self.rift.world == Some(World::Still) && matches!(self.rift.phase, Phase::In) {
            1.0 - self.rift.still.k.min(1.0)
        } else {
            return;
        };
        if k < 0.1 {
            return;
        }
        for e in &self.ebullets {
            line(e.pos, e.pos + e.vel * 0.34, 1.0, Color::new(0.75, 0.12, 0.12, 0.55 * k));
        }
    }
}
