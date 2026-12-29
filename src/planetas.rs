//! Talasa, Neópolis y Edén: lo que pasa en los tres planetas nuevos.
//!
//! Cada planeta tiene su archivo (`mar.rs`, `urbe.rs` y `selva.rs`). Aquí está lo que tienen en
//! común: dónde se enganchan al juego y la lluvia de estrellas, que puede caer en cualquier lado.

use crate::gfx::*;
use crate::juego::*;
use crate::mar::Mar;
use crate::selva::Selva;
use crate::urbe::Urbe;
use crate::zonas::*;
use macroquad::prelude::*;

#[derive(Default)]
pub struct Land {
    pub sea: Mar,
    pub city: Urbe,
    pub eden: Selva,
    /// Cuánto amaneció el Mar de Cristal, y dónde quedó su sol (en fracciones de pantalla).
    pub shine: f32,
    pub sun: Vec2,
}

impl Land {
    pub fn rescale(&mut self, k: Vec2) {
        self.sea.rescale(k);
        self.city.rescale(k);
        self.eden.rescale(k);
    }
}

impl Game {
    pub fn start_land(&mut self, kind: Ev) {
        match kind {
            Ev::Swell | Ev::Vortex | Ev::Whale | Ev::Flyfish => self.start_sea(kind),
            Ev::Traffic | Ev::Spots | Ev::Festival | Ev::Wanted => self.start_city(kind),
            Ev::Breath | Ev::Geysers | Ev::Butterflies | Ev::Flytraps => self.start_eden(kind),
            Ev::Shower => self.start_shower(),
            _ => {}
        }
    }

    /// Mientras dura el acontecimiento. Devuelve cada cuánto volver a llamar.
    pub fn tick_land(&mut self, kind: Ev, t: f32, ready: bool, dt: f32) -> Option<f32> {
        match kind {
            Ev::Swell | Ev::Vortex | Ev::Whale | Ev::Flyfish => self.tick_sea(kind, t, ready, dt),
            Ev::Traffic | Ev::Spots | Ev::Festival | Ev::Wanted => self.tick_city(kind, t, ready, dt),
            Ev::Breath | Ev::Geysers | Ev::Butterflies | Ev::Flytraps => self.tick_eden(kind, t, ready, dt),
            Ev::Shower => self.tick_shower(t, ready),
            _ => None,
        }
    }

    pub fn end_land(&mut self, kind: Ev) {
        match kind {
            Ev::Spots | Ev::Shower => self.dark_goal = self.base_dark(),
            Ev::Breath => self.wind = Vec2::ZERO,
            _ => {}
        }
    }

    /// Lo que ya anda suelto se mueve aunque el acontecimiento haya terminado.
    pub fn update_land(&mut self, dt: f32) {
        self.update_sea(dt);
        self.update_city(dt);
        self.update_eden(dt);
        if !self.rift.on() {
            self.update_stars(dt);
        }
    }

    pub fn land_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        self.sea_hit(p, r, dmg) || self.city_hit(p, r, dmg) || self.eden_hit(p, r, dmg)
    }

    pub fn land_targets(&self, v: &mut Vec<Vec2>) {
        self.sea_targets(v);
        self.city_targets(v);
        self.eden_targets(v);
    }

    pub fn land_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        self.sea_pulse(c, r0, r1);
        self.city_pulse(c, r0, r1);
        self.eden_pulse(c, r0, r1);
    }

    pub fn draw_land_ground(&self, mats: &Mats) {
        self.draw_sea_ground(mats);
        self.draw_city_ground();
        self.draw_eden_ground();
    }

    pub fn draw_land(&self) {
        self.draw_sea();
        self.draw_city();
        self.draw_eden();
        if self.rift.inside().is_none() {
            self.draw_stars();
        }
    }

    pub fn land_lights(&self, v: &mut Vec<Light>) {
        self.sea_lights(v);
        self.city_lights(v);
        self.eden_lights(v);
        if !self.rift.on() {
            self.night_lights(v);
        }
    }
}
