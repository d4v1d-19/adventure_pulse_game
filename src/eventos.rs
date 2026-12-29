//! Rocas y piezas sueltas que usan los eventos.
//!
//! Los meteoros son recursivos: uno grande se parte en pedazos que a su vez se pueden partir,
//! y el Pulso los pulveriza todos de una vez (`pulverize`). La roca del derrumbe tiene cinco
//! niveles: hasta 3 + 9 + 27 + 81 pedazos.

use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

// ───────────────────────────── meteoros ─────────────────────────────

pub struct Meteor {
    pub pos: Vec2,
    pub vel: Vec2,
    pub level: u8,
    pub ang: f32,
    pub spin: f32,
    pub hp: f32,
    pub variant: usize,
    pub hit: f32,
}

/// Radios por nivel: del polvo (0) a la roca del derrumbe (4).
pub const METEOR_R: [f32; 5] = [3.0, 5.5, 9.0, 15.0, 24.0];

impl Meteor {
    pub fn new(pos: Vec2, vel: Vec2, level: u8) -> Meteor {
        Meteor {
            pos,
            vel,
            level,
            ang: gen_range(0.0, TAU),
            spin: gen_range(-2.0, 2.0),
            hp: [1.0, 3.0, 6.0, 16.0, 40.0][level as usize],
            variant: gen_range(0, 2),
            hit: 0.0,
        }
    }

    pub fn radius(&self) -> f32 {
        METEOR_R[self.level as usize]
    }

    /// Fila del atlas: 2 variantes por tamaño, después de las piezas y la nave del jugador.
    pub fn atlas_id(&self, first: usize) -> usize {
        first + self.level as usize * 2 + self.variant
    }

    /// Se parte en 2 o 3 pedazos del tamaño siguiente.
    pub fn shatter(&self, out: &mut Vec<Meteor>) {
        if self.level == 0 {
            return;
        }
        let n = gen_range(2, 4);
        let a0 = gen_range(0.0, TAU);
        for k in 0..n {
            let d = Vec2::from_angle(a0 + k as f32 * TAU / n as f32);
            let child = Meteor::new(
                self.pos + d * self.radius() * 0.5,
                self.vel * 0.6 + d * gen_range(25.0, 50.0),
                self.level - 1,
            );
            out.push(child);
        }
    }

    /// El Pulso lo deshace hasta el polvo: se parte y cada pedazo se vuelve a pulverizar.
    pub fn pulverize(&self, dust: &mut Vec<(Vec2, u8)>) {
        dust.push((self.pos, self.level));
        let mut pieces = Vec::new();
        self.shatter(&mut pieces);
        for p in &pieces {
            p.pulverize(dust);
        }
    }
}

// ───────────────────────────── piezas de eventos ─────────────────────────────

/// Agujero negro pasajero de la tormenta gravitacional.
pub struct Hole {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max: f32,
}

impl Hole {
    /// Fuerza: crece al aparecer y se apaga al final.
    pub fn strength(&self) -> f32 {
        let age = self.max - self.life;
        (age / 1.2).min(1.0).min(self.life / 1.2).max(0.0)
    }
}

/// Cápsula de suministros: si la rompes suelta boosters.
pub struct Capsule {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub hit: f32,
    pub t: f32,
}
