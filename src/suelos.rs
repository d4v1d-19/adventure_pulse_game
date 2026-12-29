//! Los cinco escenarios del principio.
//!
//! Antes eran un suelo visto desde arriba. Ahora cada uno es un lugar: un gigante con anillos, una
//! nube viva, una estación que gira sola, un mar de cristal bajo la aurora y la orilla del sol.
//! Cada lugar es un archivo en `assets/suelos/` con una función `ground`; el borde de las grietas,
//! los bloques y las luces son los mismos del segundo suelo (`alterno.rs`).

use crate::carga::Meter;
use crate::gfx::*;
use crate::zonas::Zone;
use macroquad::miniquad::PipelineParams;
use macroquad::prelude::*;

/// Número del primero; siguen en el orden de `Zone`.
pub const FIRST: f32 = 20.0;
/// La bahía donde pelean los titanes (`duelo.rs`).
pub const BAY: f32 = FIRST + 8.0;

macro_rules! place {
    ($file:literal) => {
        concat!(
            alt_head_glsl!(),
            noise_glsl!(),
            alt_help_glsl!(),
            include_str!(concat!("../assets/suelos/", $file, ".glsl")),
            alt_front_glsl!(),
            "    ground(q, ip, alb, n, emis);\n",
            lit_glsl!(),
            alt_tail_glsl!()
        )
    };
}

/// Qué número tiene este escenario, si es de aquí.
pub fn ground_id(z: Zone) -> Option<f32> {
    Some(match z {
        Zone::Rust => FIRST,
        Zone::Coral => FIRST + 1.0,
        Zone::Station => FIRST + 2.0,
        Zone::Crystal => FIRST + 3.0,
        Zone::Corona => FIRST + 4.0,
        Zone::Heart => FIRST + 7.0,
        _ => return None,
    })
}

pub async fn ground_materials(blend: PipelineParams, meter: &mut Meter<'_>) -> Vec<Material> {
    let mut all = Vec::new();
    for src in [
        place!("oxido"),
        place!("coral"),
        place!("estacion"),
        place!("cristal"),
        place!("corona"),
        place!("gea"),
        place!("entranas"),
        place!("camara"),
        place!("costa"),
    ] {
        meter.step().await;
        all.push(make_material(
            src,
            crate::alterno::alt_uniforms(),
            &["LightMap", "Noise", "Cloud"],
            blend,
        ));
    }
    all
}
