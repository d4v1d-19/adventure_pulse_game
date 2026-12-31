//! Dibujo de los niveles anidados: la pantalla en el núcleo de los colosos, las compuertas, la
//! semilla y las copias de tu nave.

use crate::dentro::*;
use crate::dibujo::{disc, line, ring};
use crate::flota::Form;
use crate::gfx::*;
use crate::juego::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

fn hash(a: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}

/// Dibuja tu nave a cualquier tamaño hasta el normal (el atlas trae cada copia).
pub fn draw_pilot(atlas: &Atlas, form: Form, at: Vec2, ang: f32, scale: f32, c: Color) {
    if scale > 0.87 {
        atlas.draw(form.hull(), at, ang, c);
        return;
    }
    let i = (scale.max(0.01).ln() / 0.74f32.ln()).round() as usize;
    if i > COPIES {
        draw_rectangle(at.x.floor(), at.y.floor(), 1.0, 1.0, c);
    } else {
        atlas.draw(form.copy(i - 1), at, ang, c);
    }
}

impl Game {
    /// La pantalla del núcleo. Cerrado, muestra tu propia partida en vivo (que a su vez tiene
    /// un coloso con una pantalla...). Abierto, es un túnel que te llama.
    pub fn draw_core(&self) {
        let Some(r) = self.core_screen() else { return };
        let Some(f) = self.colossus() else { return };
        let t = self.time;
        let br = self.nest.breach;
        let accent = f.ship.theme.accent;
        // marco
        draw_rectangle(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, pal(25));
        draw_rectangle(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, accent);
        draw_rectangle(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, pal(25));
        if br <= 0.0 {
            if let Some(g) = &self.glass {
                draw_texture_ex(
                    g,
                    r.x,
                    r.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(r.w, r.h)),
                        ..Default::default()
                    },
                );
            }
            // cuanto más roto, más interferencia
            let dmg = 1.0 - (f.ship.root.hp / f.ship.root.max_hp.max(0.1)).clamp(0.0, 1.0);
            let seed = (t * 14.0) as u32;
            for k in 0..(dmg * 9.0) as u32 {
                let y = (r.y + hash(seed + k * 7) * (r.h - 2.0)).floor();
                let x = hash(seed + k * 13 + 3) * r.w * 0.6;
                let w = 4.0 + hash(seed + k * 5 + 9) * (r.w - x - 4.0);
                let c = [pal(19), pal(25), accent][(k % 3) as usize];
                draw_rectangle((r.x + x).floor(), y, w.floor(), 1.0 + (k % 2) as f32, alpha(c, 0.75));
            }
            // una línea de barrido, como en un monitor viejo
            let y = r.y + (t * 0.45).fract() * r.h;
            draw_rectangle(r.x, y.floor(), r.w, 1.0, Color::new(1.0, 1.0, 1.0, 0.14));
            // te sigue con la mirada: un corchete donde estás tú en la pantalla
            let q = r.point() + self.player * (r.w / self.bounds.x);
            if (t * 3.0).fract() < 0.6 {
                for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let p = (q + vec2(sx * 4.0, sy * 3.0)).floor();
                    if r.contains(p) {
                        draw_rectangle(p.x, p.y, 1.0, 1.0, pal(19));
                    }
                }
            }
        } else {
            // túnel: cuadros dentro de cuadros que se alejan
            let c = r.point() + r.size() * 0.5;
            draw_rectangle(r.x, r.y, r.w, r.h, pal(25));
            const N: usize = 8;
            let mut fs: Vec<(f32, usize)> = (0..N).map(|i| ((i as f32 / N as f32 + t * 0.55).fract(), i)).collect();
            fs.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (f, i) in fs {
                let k = (1.0 - f).powf(1.7);
                let (w, h) = ((r.w * k).round(), (r.h * k).round());
                let col = if i % 2 == 0 {
                    ramp_color(Ramp::Cyan, 0.25 + 0.75 * f)
                } else {
                    pal(25)
                };
                draw_rectangle((c.x - w * 0.5).round(), (c.y - h * 0.5).round(), w, h, col);
            }
            draw_rectangle(c.x.floor() - 1.0, c.y.floor() - 1.0, 3.0, 2.0, WHITE);
            // flechas hacia adentro
            for i in 0..3 {
                let f = (t * 1.3 + i as f32 / 3.0).fract();
                let x = r.x - 34.0 + f * 24.0;
                let a = (f * PI).sin();
                for s in [-1.0f32, 1.0] {
                    line(vec2(x, c.y + s * 6.0), vec2(x + 6.0, c.y), 2.0, alpha(pal(18), a));
                }
            }
        }
    }

    /// Remates de las compuertas de energía.
    pub fn draw_valves(&self) {
        for v in &self.nest.valves {
            let (top, bot) = self.cave(v.x);
            let y = v.y();
            let x = v.x.floor();
            for (q, s) in [(y - v.half, -1.0f32), (y + v.half, 1.0)] {
                draw_rectangle(x - 4.0, q.floor() - if s < 0.0 { 4.0 } else { 0.0 }, 9.0, 5.0, pal(25));
                draw_rectangle(x - 3.0, q.floor() - if s < 0.0 { 3.0 } else { -1.0 }, 7.0, 3.0, pal(21));
                draw_rectangle(x - 1.0, q.floor() - if s < 0.0 { 1.0 } else { -1.0 }, 3.0, 1.0, pal(8));
            }
            draw_rectangle(x - 5.0, top.floor() - 3.0, 11.0, 5.0, pal(22));
            draw_rectangle(x - 5.0, bot.floor() - 2.0, 11.0, 5.0, pal(22));
        }
    }

    /// La semilla: una copia diminuta de tu nave, con todas las suyas detrás.
    pub fn draw_seed(&self, atlas: &Atlas) {
        let Some(q) = self.nest.seed else { return };
        let t = self.time;
        for k in 0..4 {
            let f = (t * 0.4 + k as f32 * 0.25).fract();
            ring(q, 6.0 + 34.0 * f, alpha(pal(18), 0.55 * (1.0 - f)));
        }
        disc(q, 15.0 + (t * 3.0).sin(), alpha(pal(17), 0.25));
        for i in 0..COPIES {
            let a = t * 1.1 - i as f32 * 0.55;
            let p = q + vec2(a.cos(), a.sin() * 0.55) * (11.0 + i as f32 * 4.5);
            draw_pilot(
                atlas,
                self.run.form,
                p,
                a + PI * 0.5,
                copy_scale(i),
                alpha(WHITE, 1.0 - i as f32 * 0.1),
            );
        }
        draw_pilot(atlas, self.run.form, q, (t * 0.9).sin() * 0.3, 1.0, WHITE);
    }

    /// Las copias que te siguen, de la más chica a la más grande.
    pub fn draw_copies(&self, atlas: &Atlas, tint: Color) {
        for (i, c) in self.copies.iter().enumerate().rev() {
            draw_pilot(atlas, self.run.form, *c, self.heading(), copy_scale(i), tint);
        }
    }

    pub fn nest_lights(&self, v: &mut Vec<Light>) {
        let t = self.time;
        if let Some(f) = self.colossus() {
            let c = if self.nest.breach > 0.0 {
                vec3(0.4, 0.95, 1.0)
            } else {
                ramp_rgb(f.ship.theme.ramp)
            };
            v.push(Light {
                pos: f.ship.pos,
                z: 30.0,
                radius: 190.0,
                color: c,
                intensity: 1.5 + 0.35 * (t * 2.4).sin(),
            });
        }
        for k in &self.nest.valves {
            v.push(Light {
                pos: vec2(k.x, k.y()),
                z: 12.0,
                radius: 70.0,
                color: vec3(1.0, 0.25, 0.3),
                intensity: 0.9,
            });
        }
        if let Some(q) = self.nest.seed {
            v.push(Light {
                pos: q,
                z: 20.0,
                radius: 150.0,
                color: vec3(0.45, 0.95, 1.0),
                intensity: 1.6 + 0.4 * (t * 2.0).sin(),
            });
        }
    }

    /// Cuántos niveles adentro vas: cuadros dentro de cuadros.
    pub fn draw_depth(&self, x: f32, y: f32) {
        let d = self.nest.depth;
        for i in 0..=DEPTHS {
            let s = 13.0 - i as f32 * 4.0;
            if s < 1.0 {
                break;
            }
            let o = i as f32 * 2.0;
            let c = if i == d {
                pal(19)
            } else if i < d {
                pal(17)
            } else {
                pal(23)
            };
            draw_rectangle(x + o, y + o, s, 1.0, c);
            draw_rectangle(x + o, y + o + s - 1.0, s, 1.0, c);
            draw_rectangle(x + o, y + o, 1.0, s, c);
            draw_rectangle(x + o + s - 1.0, y + o, 1.0, s, c);
        }
        let _ = TAU;
    }
}
