//! Para medir (solo en pruebas): cuánto tarda cada paso del cuadro y cuántas llamadas de dibujo
//! hace. `PULSO_PERFIL=1` lo prende; cada 60 cuadros escribe un renglón por paso.

use crate::gfx::DEBUG;
use macroquad::miniquad::{date, gl};
use macroquad::prelude::*;
use macroquad::PULSO_STATS as STATS;
use std::sync::atomic::Ordering::Relaxed;

#[derive(Default)]
struct Paso {
    name: &'static str,
    cpu: f64,
    gpu: f64,
    calls: u32,
    verts: u32,
    why: [u32; 6],
    /// El peor cuadro de los que se promediaron.
    top: f64,
}

pub struct Perfil {
    on: bool,
    at: f64,
    list: Vec<Paso>,
    frames: u32,
}

impl Perfil {
    pub fn new() -> Self {
        Perfil {
            on: DEBUG && std::env::var("PULSO_PERFIL").is_ok(),
            at: 0.0,
            list: vec![],
            frames: 0,
        }
    }

    /// Empieza el cuadro (lo anterior no cuenta).
    pub fn start(&mut self) {
        if self.on {
            for s in &STATS {
                s.store(0, Relaxed);
            }
            self.at = date::now();
        }
    }

    /// Aquí termina el paso `name`: manda lo pendiente a la tarjeta y espera a que lo acabe.
    pub fn mark(&mut self, name: &'static str) {
        if !self.on {
            return;
        }
        let a = date::now();
        unsafe {
            macroquad::window::get_internal_gl().flush();
            gl::glFinish();
        }
        let b = date::now();
        let i = match self.list.iter().position(|p| p.name == name) {
            Some(i) => i,
            None => {
                self.list.push(Paso {
                    name,
                    ..Default::default()
                });
                self.list.len() - 1
            }
        };
        let p = &mut self.list[i];
        p.cpu += a - self.at;
        p.gpu += b - a;
        p.top = p.top.max(b - self.at);
        p.calls += STATS[1].swap(0, Relaxed);
        p.verts += STATS[2].swap(0, Relaxed);
        for k in 0..6 {
            p.why[k] += STATS[3 + k].swap(0, Relaxed);
        }
        self.at = date::now();
    }

    pub fn end(&mut self, place: &str) {
        if !self.on {
            return;
        }
        self.frames += 1;
        if self.frames < 60 {
            return;
        }
        let n = self.frames as f64;
        let ms = |v: f64| v * 1000.0 / n;
        for p in &self.list {
            let k = |v: u32| v as f64 / n;
            eprintln!(
                "PERFIL {place} | {:<9} cpu {:6.2} gpu {:7.2} llamadas {:6.1} vertices {:7.0} | tope {:.1} textura {:.1} programa {:.1} destino {:.1} recorte {:.1} modelo {:.1} otra {:.1}",
                p.name, ms(p.cpu), ms(p.gpu), k(p.calls), k(p.verts), p.top * 1000.0,
                k(p.why[0]), k(p.why[1]), k(p.why[2]), k(p.why[3]), k(p.why[4]), k(p.why[5]),
            );
        }
        self.list.clear();
        self.frames = 0;
    }
}

impl crate::juego::Game {
    /// Dónde está y cuánto hay en pantalla (para el renglón de la medida).
    pub fn where_am_i(&self) -> String {
        if !DEBUG {
            return String::new();
        }
        let evs: Vec<String> = self.events.iter().map(|e| format!("{:?}", e.kind)).collect();
        format!(
            "{:?}/{:?} t={:.0} naves={} balas={} suyas={} partes={} luces={}/{:.0} cajas={} zoom={:.2} [{}]",
            self.run.zone,
            self.stage,
            self.stage_t,
            self.foes.len(),
            self.bullets.len(),
            self.ebullets.len(),
            self.parts.list.len(),
            self.shader_lights().len(),
            self.shader_lights().iter().map(|l| l.radius).fold(0.0, f32::max),
            self.blocks.len(),
            self.cam.zoom,
            evs.join("+"),
        )
    }
}
