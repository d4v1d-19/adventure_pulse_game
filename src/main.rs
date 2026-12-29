// En Windows, sin ventana de consola detrás del juego.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    pulso_travesia::start();
}
