//! Los jefes que viven dentro de la partida: la hidra de Talasa, el dragón de faroles de Neópolis,
//! Gea, el Prisma definitivo y el Corazón.
//!
//! A diferencia de los jefes de `jefes.rs`, estos viven dentro de la partida: pueden soltar
//! tanques, llamar peces, lanzar cohetes, abrir su propio cuerpo para que entres... Cada uno está
//! en su archivo; aquí solo se reparte lo que pasa.

use crate::corazon::Corazon;
use crate::dragon::Dragon;
use crate::flaqueza::Blow;
use crate::gea::Gea;
use crate::gfx::*;
use crate::grieta::RiftBar;
use crate::hidra::Hydra;
use crate::juego::*;
use crate::prisma::Prisma;
use crate::ultimos::{Body, Phase, Ultimo};
use crate::zonas::Zone;
use macroquad::prelude::*;

/// Segundos de tu propio fuego que suman las cinco primeras cabezas de la Hidra.
const HYDRA_SECS: f32 = 20.0;
/// Y los que suman todos los faroles del dragón.
const DRAGON_SECS: f32 = 18.0;

pub enum Titan {
    Hydra(Hydra),
    Dragon(Dragon),
    Gea(Gea),
    Prism(Prisma),
    Heart(Box<Corazon>),
    /// Uno de los definitivos (`ultimos.rs`).
    Last(Box<Ultimo>),
}

impl Titan {
    pub fn rescale(&mut self, k: Vec2) {
        match self {
            Titan::Hydra(h) => h.rescale(k),
            Titan::Dragon(d) => d.rescale(k),
            Titan::Gea(g) => g.rescale(k),
            Titan::Prism(p) => p.rescale(k),
            Titan::Heart(h) => h.rescale(k),
            Titan::Last(u) => u.rescale(k),
        }
    }

    pub fn dead(&self) -> bool {
        match self {
            Titan::Hydra(h) => h.dead(),
            Titan::Dragon(d) => d.dead(),
            Titan::Gea(g) => g.dead(),
            Titan::Prism(p) => p.dead(),
            Titan::Heart(h) => h.dead(),
            Titan::Last(u) => u.gone,
        }
    }

    /// No muere: te reconoce, o vuelve a dormirse.
    pub fn peaceful(&self) -> bool {
        matches!(self, Titan::Prism(_) | Titan::Gea(_) | Titan::Heart(_))
    }

    /// Para pruebas: salta a lo que sigue.
    pub fn debug_end(&mut self) -> bool {
        match self {
            Titan::Gea(g) => g.debug_end(),
            Titan::Hydra(h) => h.debug_end(),
            Titan::Dragon(d) => d.debug_end(),
            Titan::Prism(p) => p.debug_end(),
            // su cuerpo se tumba como el de cualquier nave
            Titan::Heart(h) if h.step == crate::corazon::Step::Guard => return false,
            Titan::Heart(h) => h.debug_end(),
            // el de siempre se tumba como cualquiera
            Titan::Last(u) if u.stage == Phase::Old => return false,
            Titan::Last(u) => u.debug_end(),
        }
        true
    }

    /// Cuánto se abre la cámara para que quepa.
    pub fn zoom(z: Zone) -> f32 {
        match z {
            Zone::Sea => 1.42,
            Zone::City | Zone::Crystal => 1.36,
            _ => 1.30,
        }
    }
}

impl Game {
    pub fn raise_titan(&mut self, z: Zone, k: f32) {
        let b = self.bounds;
        // (si el Corazón va atrasado en leerte, aguantan más: `read_hold`)
        let pace = self.run.arms.pace() * self.read_hold();
        let k = k * (1.0 + 0.5 * (self.read_hold() - 1.0));
        self.titan = Some(Box::new(match z {
            // medidos con el piloto: así alcanzan a enseñar todo lo que saben hacer. Con un mazo
            // fuerte cuenta lo que pegas de verdad, para que no caigan en fila
            Zone::Sea => Titan::Hydra(Hydra::new((k * 1.4).max(pace * HYDRA_SECS / 95.0))),
            Zone::City => Titan::Dragon(Dragon::new(b, (k * 1.35).max(pace * DRAGON_SECS / 134.0))),
            Zone::Crystal => Titan::Prism(Prisma::new(b, k)),
            _ => Titan::Gea(Gea::new(k, self.run.cleared == 0 && self.run.lap == 0)),
        }));
    }

    pub fn update_titan(&mut self, dt: f32) {
        let Some(mut t) = self.titan.take() else { return };
        // si te toca al principio de la vuelta, se mueve con más calma
        let calm = if matches!(*t, Titan::Heart(_) | Titan::Prism(_) | Titan::Last(_)) {
            1.0
        } else {
            (0.76 + 0.08 * self.run.climb()).min(1.0)
        };
        let dt = dt * calm * (1.0 + 0.15 * self.frenzy());
        self.lanes.clear();
        match &mut *t {
            Titan::Hydra(h) => self.update_hydra(h, dt),
            Titan::Dragon(d) => self.update_dragon(d, dt),
            Titan::Gea(g) => self.update_gea(g, dt),
            Titan::Prism(p) => self.update_prisma(p, dt),
            Titan::Heart(h) => self.update_heart(h, dt),
            Titan::Last(u) => self.update_last(u, dt),
        }
        self.titan_lanes = std::mem::take(&mut self.lanes);
        self.titan = Some(t);
    }

    /// ¿La bala se quedó en él?
    pub fn titan_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        if self.debut() {
            return false;
        }
        let Some(mut t) = self.titan.take() else {
            return false;
        };
        // el Corazón lleva su propia cuenta del cansancio, cámara por cámara
        let dmg = if matches!(*t, Titan::Heart(_)) {
            dmg
        } else {
            dmg * self.fatigue()
        };
        let hit = match &mut *t {
            Titan::Hydra(h) => self.hydra_hit(h, p, r, dmg),
            Titan::Dragon(d) => self.dragon_hit(d, p, r, dmg),
            Titan::Gea(g) => self.gea_hit(g, p, r, dmg),
            Titan::Prism(z) => self.prisma_hit(z, p, r, dmg),
            Titan::Heart(h) => self.heart_hit(h, p, r, dmg),
            Titan::Last(u) => self.last_hit(u, p, r, dmg),
        };
        self.titan = Some(t);
        hit
    }

    pub fn titan_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        if self.debut() {
            return;
        }
        let Some(mut t) = self.titan.take() else { return };
        match &mut *t {
            Titan::Hydra(h) => self.hydra_pulse(h, c, r0, r1),
            Titan::Dragon(d) => self.dragon_pulse(d, c, r0, r1),
            Titan::Gea(g) => self.gea_pulse(g, c, r0, r1),
            Titan::Prism(p) => self.prisma_pulse(p, c, r0, r1),
            Titan::Heart(h) => self.heart_pulse(h, c, r0, r1),
            Titan::Last(u) => self.last_pulse(u, c, r0, r1),
        }
        self.titan = Some(t);
    }

    /// Reventó un tanque en `p`.
    pub fn titan_blast(&mut self, p: Vec2, r: f32) {
        if self.rift.is(crate::grieta::World::Duel) {
            self.duel_blast(p, r);
        }
        if self.debut() {
            return;
        }
        let Some(mut t) = self.titan.take() else { return };
        match &mut *t {
            Titan::Hydra(h) => self.hydra_blast(h, p, r),
            Titan::Dragon(d) => {
                self.dragon_hit(d, p, r * 0.6, 9.0);
            }
            Titan::Gea(g) => {
                self.gea_hit(g, p, r * 0.6, 9.0);
            }
            Titan::Prism(z) => {
                self.prisma_hit(z, p, r * 0.6, 9.0);
            }
            Titan::Heart(h) => {
                let dmg = 0.8 * self.run.arms.rate();
                self.heart_hit(h, p, r * 0.6, dmg);
            }
            Titan::Last(u) => {
                let dmg = 0.8 * self.run.arms.rate();
                self.last_hit(u, p, r * 0.6, dmg);
            }
        }
        self.titan = Some(t);
    }

    /// Quien pelea al frente: el jefe, o al que llamó el Corazón.
    pub fn front(&self) -> Option<&Titan> {
        match self.titan.as_deref() {
            Some(Titan::Heart(h)) if h.called.is_some() => h.called.as_ref().and_then(|c| c.titan.as_deref()),
            t => t,
        }
    }

    /// El Prisma, si anda en la pelea.
    pub fn prism(&self) -> Option<&Prisma> {
        match self.front() {
            Some(Titan::Prism(z)) => Some(z),
            _ => None,
        }
    }

    pub fn titan_touch(&self, p: Vec2) -> Option<Blow> {
        match self.titan.as_deref()? {
            Titan::Hydra(h) => h.touch(p, self.bounds),
            Titan::Dragon(d) => d.touch(p),
            Titan::Gea(g) => g.touch(p, self.bounds),
            Titan::Prism(z) => z.touch(p),
            Titan::Heart(h) => h.touch(p, self.bounds),
            Titan::Last(u) => u.touch(p, self.bounds),
        }
    }

    /// Qué tan lejos está `p` del cuerpo del titán dentro de `t` segundos (para el piloto).
    pub fn titan_gap(&self, p: Vec2, t: f32) -> f32 {
        if let Some(Titan::Dragon(d)) = self.front() {
            return d.gap(p, t);
        }
        if self.titan.is_none() {
            return f32::MAX;
        }
        if self.last_boss().is_some() {
            // su campo lo mide `risk`
            return f32::MAX;
        }
        if self.titan_touch(p).is_some() {
            return 0.0;
        }
        let near = (0..8).any(|k| {
            let q = p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 8.0) * 9.0;
            self.titan_touch(q).is_some()
        });
        if near {
            7.0
        } else {
            f32::MAX
        }
    }

    pub fn titan_targets(&self, v: &mut Vec<Vec2>) {
        match self.titan.as_deref() {
            Some(Titan::Hydra(h)) => h.targets(v),
            Some(Titan::Dragon(d)) => d.targets(v),
            Some(Titan::Gea(g)) => g.targets(v, self.bounds),
            Some(Titan::Prism(p)) => p.targets(v),
            Some(Titan::Heart(h)) => h.targets(v, self.bounds),
            Some(Titan::Last(u)) => u.targets(v),
            None => {}
        }
    }

    pub fn titan_bar(&self) -> Option<RiftBar> {
        let (fill, sub) = match self.titan.as_deref()? {
            Titan::Heart(h) => return self.heart_bar(h),
            Titan::Last(u) => return Some(self.last_bar(u)),
            Titan::Hydra(h) => h.bar(),
            Titan::Dragon(d) => d.bar(),
            Titan::Gea(g) => g.bar(),
            Titan::Prism(p) => p.bar(),
        };
        let name = match self.titan.as_deref() {
            Some(Titan::Prism(p)) if p.whole() => "PRISMA DEFINITIVO",
            _ => self.run.boss.name,
        };
        Some(RiftBar {
            name,
            ramp: Ramp::Magenta,
            fill: Some(fill),
            sub,
            ally: None,
        })
    }

    fn heart_bar(&self, h: &Corazon) -> Option<RiftBar> {
        if let Some(b) = self.called_bar(h) {
            return Some(b);
        }
        let (name, fill, sub) = h.bar();
        // mientras es un cuerpo, cuenta lo que le queda de cuerpo
        let (fill, sub) = match self.final_foe() {
            Some(f) if h.step == crate::corazon::Step::Guard => {
                let s = &f.ship;
                let k = s.stats.count as f32 / s.max_count.max(1) as f32;
                let sub = if h.guard_shut() {
                    "ARRÁNCALE EL CUERPO"
                } else {
                    "¡AL NÚCLEO!"
                };
                (Some(k), sub.to_string())
            }
            _ => (fill, sub),
        };
        Some(RiftBar {
            name,
            ramp: Ramp::Red,
            fill,
            sub,
            ally: None,
        })
    }

    pub fn draw_titan(&self, atlas: &Atlas, mats: &Mats) {
        if let Some(t) = self.titan.as_deref() {
            self.draw_one(t, atlas, mats);
        }
    }

    pub fn draw_one(&self, t: &Titan, atlas: &Atlas, mats: &Mats) {
        match t {
            Titan::Hydra(h) => self.draw_hydra(h, mats),
            Titan::Dragon(d) => self.draw_dragon(d, mats),
            Titan::Gea(g) => self.draw_gea(g, atlas, mats),
            Titan::Prism(p) => self.draw_prisma(p, mats),
            // él va detrás de las naves (`draw_heart_back`); lo que trajo, enfrente
            Titan::Heart(h) => self.draw_called(h, atlas, mats),
            Titan::Last(u) => match &u.body {
                Body::Choir(c) => self.draw_choir(u, c, mats),
                Body::Puzzle(c) => self.draw_puzzle_body(u, c, mats),
                // el túnel también va detrás de todo
                _ => {}
            },
        }
    }

    /// Cuánto tapa el blanco del último rayo.
    pub fn titan_white(&self) -> f32 {
        match self.titan.as_deref() {
            Some(Titan::Prism(p)) => p.white(),
            _ => 0.0,
        }
    }

    /// Escena de película: dos franjas y las palabras, letra por letra.
    pub fn draw_words(&self, txt: &Txt, mats: &Mats) {
        let (wide, words) = match self.titan.as_deref() {
            Some(Titan::Prism(p)) => (1.0 - p.white(), p.words()),
            Some(Titan::Gea(g)) => (g.far(), g.words()),
            Some(Titan::Heart(h)) => return self.draw_file(h, txt, mats),
            _ => return,
        };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let bar = (vh * 0.075 * wide).round();
        draw_rectangle(0.0, 0.0, vw, bar, pal(25));
        draw_rectangle(0.0, vh - bar, vw, bar, pal(25));
        let Some((rows, age, k)) = words else { return };
        // en pantallas angostas la letra baja un tamaño
        let size = if rows.iter().any(|r| txt.width(r, 16) > vw - 24.0) {
            8
        } else {
            16
        };
        let step = size as f32 + 7.0;
        let y0 = (vh * 0.80 - step).round();
        let mut left = (age * 21.0) as usize;
        gl_use_material(&mats.text_ui);
        for (i, r) in rows.iter().enumerate() {
            let x = ((vw - txt.width(r, size)) * 0.5).round();
            let y = y0 + step * i as f32;
            let s = typed(r, left);
            left = left.saturating_sub(tr(r).chars().count());
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 2.0)] {
                txt.draw(&s, x + dx, y + dy, size, alpha(pal(25), k));
            }
            txt.draw(&s, x, y, size, alpha(WHITE, k));
        }
        gl_use_material(&mats.ui);
    }

    /// El tamaño con el que se dibuja tu nave (en los colosos y en la pupila de Gea se encoge).
    pub fn ship_scale(&self) -> f32 {
        let k = match self.titan.as_deref() {
            Some(Titan::Gea(g)) => g.shrink(),
            _ => 1.0,
        };
        self.nest.scale() * k
    }

    /// El Corazón va detrás de todo lo demás: su cuerpo pelea delante de él.
    pub fn draw_heart_back(&self, mats: &Mats) {
        if let Some(Titan::Heart(h)) = self.titan.as_deref() {
            self.draw_heart(h, mats);
            self.draw_door(h, mats);
        }
        if let Some(u) = self.last_boss() {
            if let Body::Tunnel(c) = &u.body {
                self.draw_tunnel(u, c, mats);
            }
        }
    }

    pub fn heart(&self) -> Option<&Corazon> {
        match self.titan.as_deref() {
            Some(Titan::Heart(h)) => Some(h),
            _ => None,
        }
    }

    /// Dónde está el vidrio, mientras hay espejo.
    pub fn glass(&self) -> Option<f32> {
        self.heart().and_then(|h| h.mirror.as_ref()).map(|m| m.x)
    }

    /// ¿Se está presentando (o volviendo a levantarse)? Mientras tanto nadie le pega.
    pub fn titan_debut(&self) -> bool {
        match self.titan.as_deref() {
            Some(Titan::Prism(p)) => p.debut(),
            Some(Titan::Gea(g)) => g.debut(),
            Some(Titan::Dragon(d)) => d.debut(),
            Some(Titan::Last(u)) => u.debut(),
            _ => false,
        }
    }

    /// Una escena tranquila: nadie dispara y no hay marcador.
    pub fn titan_hush(&self) -> bool {
        match self.titan.as_deref() {
            Some(Titan::Prism(p)) => p.hush(),
            Some(Titan::Gea(g)) => g.hush(),
            Some(Titan::Heart(h)) => h.hush(),
            Some(Titan::Last(u)) => u.hush(),
            _ => false,
        }
    }

    /// Cuánta luz del lugar queda (el Prisma se la guarda antes de disparar).
    pub fn titan_dim(&self) -> f32 {
        match self.front() {
            Some(Titan::Prism(p)) => p.dim(),
            Some(Titan::Last(u)) => u.dim(),
            _ => 1.0,
        }
    }

    pub fn last_boss(&self) -> Option<&Ultimo> {
        match self.front() {
            Some(Titan::Last(u)) => Some(u),
            _ => None,
        }
    }

    pub fn titan_lights(&self, v: &mut Vec<Light>) {
        match self.titan.as_deref() {
            Some(Titan::Hydra(h)) => h.lights(v),
            Some(Titan::Dragon(d)) => d.lights(v),
            Some(Titan::Gea(g)) => g.lights(v, self.bounds),
            Some(Titan::Prism(p)) => p.lights(v, self.bounds),
            Some(Titan::Heart(h)) => h.lights(v, self.bounds),
            Some(Titan::Last(u)) => u.lights(v, self.bounds),
            None => {}
        }
    }
}
