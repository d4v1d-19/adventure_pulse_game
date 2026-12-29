//! Escenarios inventados: el Corazón arma uno con lo que aprendió de ti.
//!
//! Un mundo es un puñado de genes: el patrón del suelo, tres colores, un nombre hecho con una
//! gramática corta, cinco eventos y un jefe quimera (dos jefes en un solo cuerpo). Los eventos
//! no salen al azar: se eligen los que más presión te dieron. Hasta la música se compone con
//! la misma semilla.

use crate::gfx::*;
use crate::mente::{Mente, Topic};
use crate::patron::keep;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::cell::Cell;

#[derive(Clone, Copy)]
pub struct World {
    pub name: &'static str,
    pub blurb: [&'static str; 2],
    /// Tamaño de celda, patrón, grosor de las líneas y brillo.
    pub genes: [f32; 4],
    pub a: Vec3,
    pub b: Vec3,
    pub e: Vec3,
    pub events: [Ev; 5],
    pub bosses: (Zone, Zone),
    pub boss_name: &'static str,
    pub ramp: Ramp,
    pub scroll: f32,
    pub seed: u32,
}

const BLANK: World = World {
    name: "MUNDO SIN NOMBRE",
    blurb: ["NADIE HA ESTADO", "AQUÍ ANTES"],
    genes: [32.0, 0.0, 0.08, 0.8],
    a: vec3(0.2, 0.2, 0.3),
    b: vec3(0.12, 0.12, 0.2),
    e: vec3(0.3, 0.9, 1.0),
    events: [Ev::Lasers, Ev::Comets, Ev::Shoal, Ev::Curtain, Ev::Suns],
    bosses: (Zone::Crystal, Zone::Coral),
    boss_name: "LA QUIMERA",
    ramp: Ramp::Cyan,
    scroll: 36.0,
    seed: 1,
};

thread_local! {
    static WORLD: Cell<World> = const { Cell::new(BLANK) };
}

/// El que inventaron en el aparato del otro.
pub fn set(w: World) {
    WORLD.with(|c| c.set(w));
}

/// El mundo inventado de esta partida.
pub fn world() -> World {
    WORLD.with(|w| w.get())
}

fn hsv(h: f32, s: f32, v: f32) -> Vec3 {
    let f = |n: f32| {
        let k = (n + h.rem_euclid(1.0) * 6.0) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    vec3(f(5.0), f(3.0), f(1.0))
}

/// Las dos mitades de un jefe quimera se llaman como las dos mitades de sus nombres.
pub fn chimera_name(a: Zone, b: Zone) -> &'static str {
    let mix = |x: &str, y: &str| -> String {
        let last = |s: &str| -> Vec<char> { s.split(' ').next_back().unwrap_or("X").chars().collect() };
        let (cx, cy) = (last(x), last(y));
        cx[..cx.len().div_ceil(2)].iter().chain(&cy[cy.len() / 2..]).collect()
    };
    let (x, y) = (a.boss_name(), b.boss_name());
    let es = keep(format!("QUIMERA {}", mix(x, y)));
    teach(es, format!("CHIMERA {}", mix(&in_english(x), &in_english(y))))
}

/// Inventa un mundo nuevo a partir de lo que más te aprieta.
pub fn invent(mind: &Mente) {
    const PLACES: [&str; 12] = [
        "JARDÍN",
        "OCÉANO",
        "DESIERTO",
        "ARCHIVO",
        "CEMENTERIO",
        "TEATRO",
        "LABERINTO",
        "ARRECIFE",
        "MERCADO",
        "OBSERVATORIO",
        "INVERNADERO",
        "SANTUARIO",
    ];
    const STUFF: [&str; 12] = [
        "VIDRIO",
        "SAL",
        "ECOS",
        "ESPEJOS",
        "CENIZA",
        "RELOJES",
        "TINTA",
        "SUSURROS",
        "MAGNETOS",
        "NIEVE ROJA",
        "LUZ MUERTA",
        "HUESOS",
    ];
    // hay acontecimientos que pasan en más de un escenario: aquí, una vez cada uno
    let mut own: Vec<Ev> = Vec::new();
    for e in ZONES.iter().flat_map(|z| z.events()) {
        if !own.contains(&e) {
            own.push(e);
        }
    }
    // cada evento vale lo que te cuesta su familia, con un poco de azar para que varíe
    let score = |e: &Ev| {
        let t = Topic::of(*e);
        t.map_or(0.0, |t| mind.weight(t)) + gen_range(0.0, 0.05)
    };
    let mut scored: Vec<(f32, Ev)> = own.drain(..).map(|e| (score(&e), e)).collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut events: Vec<Ev> = Vec::new();
    for (_, e) in &scored {
        let same = events.iter().filter(|x| Topic::of(**x) == Topic::of(*e)).count();
        if same < 2 && events.len() < 5 {
            events.push(*e);
        }
    }
    let mut names: Vec<&'static str> = Vec::new();
    for t in events.iter().filter_map(|e| Topic::of(*e)) {
        if !names.contains(&t.name()) {
            names.push(t.name());
        }
    }
    // sin fondos amarillentos: en penumbra se ven sucios
    let h: f32 = (gen_range(0.0, 0.84) + 0.24f32).rem_euclid(1.0);
    let glow: f32 = h + gen_range(0.38, 0.62);
    let ramps = [
        (0.06, Ramp::Fire),
        (0.13, Ramp::Gold),
        (0.32, Ramp::Lime),
        (0.52, Ramp::Cyan),
        (0.86, Ramp::Magenta),
        (0.97, Ramp::Red),
    ];
    let g = glow.rem_euclid(1.0);
    let ramp = ramps
        .iter()
        .min_by(|a, b| {
            let d = |x: f32| (x - g).abs().min(1.0 - (x - g).abs());
            d(a.0).total_cmp(&d(b.0))
        })
        .unwrap()
        .1;
    let i = gen_range(0, OLD.len());
    let j = (i + gen_range(1, OLD.len())) % OLD.len();
    let bosses = (OLD[i], OLD[j]);
    let place = PLACES[gen_range(0, PLACES.len())];
    let stuff = STUFF[gen_range(0, STUFF.len())];
    let kind = gen_range(0, 4) as f32;
    WORLD.with(|w| {
        w.set(World {
            name: keep(format!("{place} DE {stuff}")),
            blurb: [
                keep(format!("{} Y", names.first().unwrap_or(&"LO PEOR"))),
                names.get(1).copied().unwrap_or("ALGO MÁS"),
            ],
            genes: [
                [16.0, 32.0][gen_range(0, 2)],
                kind,
                gen_range(0.06, 0.13),
                gen_range(0.6, 1.0),
            ],
            a: hsv(h, gen_range(0.35, 0.6), 0.34),
            b: hsv(h + gen_range(-0.12, 0.12), gen_range(0.4, 0.65), 0.22),
            e: hsv(glow, 0.72, 1.0),
            events: std::array::from_fn(|k| events.get(k).copied().unwrap_or(BLANK.events[k])),
            bosses,
            boss_name: chimera_name(bosses.0, bosses.1),
            ramp,
            scroll: gen_range(28.0, 44.0),
            seed: gen_range(1, u32::MAX),
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_mundos_son_distintos_y_validos() {
        macroquad::rand::srand(3);
        let m = Mente::new();
        let mut names = std::collections::HashSet::new();
        for _ in 0..60 {
            invent(&m);
            let w = world();
            names.insert(w.name);
            assert!(w.bosses.0 != w.bosses.1);
            for (i, e) in w.events.iter().enumerate() {
                assert!(!w.events[..i].contains(e), "evento repetido");
            }
            assert!(w.a.max_element() <= 1.0 && w.e.min_element() >= 0.0);
        }
        assert!(names.len() > 30, "{} nombres", names.len());
    }
}
