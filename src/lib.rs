//! PULSO PIXEL: TRAVESÍA
//!
//! Shooter de desplazamiento en pixel art. Cruzas cinco escenarios en el orden que elijas,
//! cada uno con su terreno, sus eventos y su jefe; luego viene el Corazón del Pulso y la
//! travesía vuelve a empezar más difícil. Cada partida es nueva: nada se guarda.
//!
//! El mismo código corre en Mac/Windows/Linux (`main.rs`), en el navegador (WebAssembly)
//! y en iPhone: para iOS se compila como biblioteca estática y la app de Xcode llama a
//! `pulso_main`.

#![allow(clippy::manual_is_multiple_of, clippy::needless_range_loop)]

mod acontecimientos;
#[macro_use]
mod gfx;
#[macro_use]
mod alterno;
mod app;
mod armas;
mod balanza;
mod balanza_dibujo;
mod bot;
mod camara;
mod carga;
mod cascos;
mod copia;
mod coraza;
mod corazon;
mod criaturas;
mod cruces;
mod definitivas;
mod dentro;
mod deseos;
mod deuda;
mod dibujo;
mod dibujo_dentro;
mod dibujo_extra;
mod dibujo_hoyo;
mod dibujo_juntos;
mod dibujo_mente;
mod dibujo_nova;
mod dinos;
mod dragon;
mod duelo;
mod eclipse;
mod efectos;
mod encuentro;
mod ensayo;
mod entrada;
mod eventos;
mod expediente;
mod fenix;
mod flaqueza;
mod flota;
mod forja;
mod gea;
mod grieta;
mod guerra;
mod guion;
mod hangar;
mod hidra;
mod hoyo;
mod iconos;
mod idioma;
mod invoca;
mod jefes;
mod juego;
mod juntos;
mod linaje;
mod luz;
mod mar;
mod maw;
mod mejoras;
mod mente;
mod mente_juego;
mod mirada;
mod mitad;
mod mundo;
mod naval;
mod naves;
mod nova;
mod patron;
mod pausa;
mod perfil;
mod planetas;
mod poderes;
mod prisma;
mod pulsar;
mod quieto;
mod red;
mod retrato;
mod reverso;
mod ritmo;
mod rompecabezas;
mod sala;
mod sellos;
mod selva;
mod sinfonia;
mod sonido;
mod sprites;
mod suelos;
mod titanes;
mod trampas;
mod trono;
mod tunel;
mod ultimos;
mod urbe;
mod volkan;
mod zonas;

/// Abre la ventana y arranca el juego.
pub fn start() {
    macroquad::Window::from_config(app::window_conf(), app::run());
}

/// Punto de entrada para la app de iOS (lo llama `main.m`).
#[no_mangle]
pub extern "C" fn pulso_main() {
    start();
}

/// La vista de OpenGL ES que creó miniquad. `main.m` la usa para colgar su ventana de la
/// escena de UIKit (desde iOS 27, una app sin escenas no arranca).
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn pulso_ios_view() -> *mut std::ffi::c_void {
    macroquad::miniquad::window::apple_view() as *mut std::ffi::c_void
}

/// El controlador de esa vista, por si hay que crear la ventana de nuevo dentro de la escena.
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn pulso_ios_view_controller() -> *mut std::ffi::c_void {
    macroquad::miniquad::window::apple_view_ctrl() as *mut std::ffi::c_void
}

/// Vuelve a encender el sonido después de una llamada o de cambiar de app (lo llama `main.m`).
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn pulso_audio_resume() {
    quad_snd::resume();
}
