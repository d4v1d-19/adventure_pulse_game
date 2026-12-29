//! El ensayo: la travesía entre dos, sin otro jugador.
//!
//! Del otro lado hay una partida de verdad, completa, que corre en la misma máquina con un piloto
//! automático a los mandos y se comunica por la misma línea. Sirve para aprender el modo sin
//! molestar a nadie, y es también la forma de probar que las dos partidas se entienden.

use crate::bot::Pilot;
use crate::juego::*;
use crate::juntos::{any_name, Duo};
use crate::red::{pair, Wire};
use crate::sala::Sala;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

pub struct Ensayo {
    pub game: Box<Game>,
    pub pilot: Pilot,
}

impl Ensayo {
    /// Conecta la partida `me` (que está en la sala) con un compañero automático.
    pub fn join(me: &mut Game, light: Texture2D) -> Option<Ensayo> {
        let old = me.duo.take()?;
        let name = old.wire.name;
        drop(old);
        // un WiFi normal: para que se sienta como va a ser
        let (a, b) = pair(0.012, 0.014, 0.01);
        me.duo = Some(Box::new(Duo::new(Wire::new(Box::new(a), gen_range(1, u32::MAX), name))));
        let mut game = Box::new(Game::new(light));
        let mut other = any_name().max(1);
        while crate::juntos::pilot_name(other) == crate::juntos::pilot_name(name) {
            other = any_name().max(1);
        }
        game.pilot = other;
        game.duo = Some(Box::new(Duo::new(Wire::new(
            Box::new(b),
            gen_range(1, u32::MAX),
            other,
        ))));
        game.sala = Some(Box::new(Sala {
            ready: true,
            ..Default::default()
        }));
        Some(Ensayo {
            game,
            pilot: Pilot::default(),
        })
    }

    pub fn update(&mut self, screen: Vec2, dt: f32) {
        let g = &mut self.game;
        g.fit_view(screen);
        g.pad.enabled = false;
        if let Some(s) = g.sala.as_mut().filter(|s| s.t > 0.8) {
            // siempre está listo
            s.ready = true;
        }
        if g.mode == Mode::Over && g.over_t > 2.0 {
            g.back_to_sala();
        }
        // de él no se oye nada: suena en su mundo
        g.fly(&mut self.pilot, 7);
        g.update(dt);
        g.sfx.clear();
        // sus viajes piden una foto de la pantalla que aquí nadie dibuja
        if g.nest.snap.take().is_some() {
            g.nest.taken = true;
        }
    }
}
