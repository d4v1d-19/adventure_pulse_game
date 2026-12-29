//! La pantalla de carga: los dibujos se arman de a uno mientras tu nave empuja la barra.
//!
//! Cada escenario y cada criatura es un shader distinto. Compilarlos todos de golpe dejaría la
//! pantalla en negro; así se ve que algo pasa, y después ningún jefe entra con un tirón.

use crate::gfx::*;
use crate::juego::PLAYER_ID;
use macroquad::prelude::*;

pub struct Meter<'a> {
    pub txt: &'a Txt,
    pub atlas: &'a Atlas,
    pub done: usize,
    pub total: usize,
}

const LINES: [&str; 8] = [
    "COLGANDO ESTRELLAS",
    "LLENANDO EL MAR",
    "ENCENDIENDO SOLES",
    "AFILANDO CRISTALES",
    "SOLTANDO METEORITOS",
    "ESCONDIENDO JEFES",
    "ENSEÑÁNDOLE A LEERTE",
    "AFINANDO LA MÚSICA",
];

impl Meter<'_> {
    /// Un paso más: dibuja la barra y deja que la pantalla respire.
    pub async fn step(&mut self) {
        let k = (self.done as f32 / self.total.max(1) as f32).min(1.0);
        self.done += 1;
        let dpi = screen_dpi_scale();
        let px = ((screen_height() * dpi / 270.0).floor().max(1.0)) / dpi;
        let (vw, vh) = ((screen_width() / px).floor(), (screen_height() / px).floor());
        set_camera(&Camera2D::from_display_rect(Rect::new(0.0, vh, vw, -vh)));
        clear_background(Color::new(0.02, 0.018, 0.05, 1.0));
        for i in 0..90 {
            let h = |a: f32| {
                let v = (i as f32 * 12.9898 + a * 78.233).sin() * 43758.547;
                v - v.floor()
            };
            let x = (h(1.0) * vw - k * (20.0 + 90.0 * h(3.0))).rem_euclid(vw).floor();
            let c = pal([22, 21, 24][i % 3]);
            draw_rectangle(x, (h(2.0) * vh).floor(), 1.0, 1.0, c);
        }
        let w = (vw * 0.46).floor();
        let (x, y) = (((vw - w) * 0.5).floor(), (vh * 0.56).floor());
        let title = "PULSO PIXEL";
        let tw = self.txt.width(title, 24);
        self.txt
            .draw(title, ((vw - tw) * 0.5).floor(), (vh * 0.42).floor(), 24, pal(19));
        draw_rectangle(x - 2.0, y - 2.0, w + 4.0, 7.0, pal(24));
        draw_rectangle(x - 1.0, y - 1.0, w + 2.0, 5.0, pal(25));
        let fill = (w * k).floor();
        draw_rectangle(x, y, fill, 3.0, pal(17));
        draw_rectangle(x, y, fill, 1.0, pal(18));
        self.atlas.draw(PLAYER_ID, vec2(x + fill + 5.0, y + 1.0), 0.0, WHITE);
        let s = LINES[(k * LINES.len() as f32) as usize % LINES.len()];
        let sw = self.txt.width(s, 8);
        self.txt.draw(s, ((vw - sw) * 0.5).floor(), y + 24.0, 8, pal(21));
        set_default_camera();
        next_frame().await;
    }
}
