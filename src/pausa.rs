//! Los cuadros de la pausa: qué es lo que más te pega, cuál es tu definitiva y lo que ya dice de
//! ti el expediente del Corazón.

use crate::dibujo::frame;
use crate::dibujo_mente::wrap;
use crate::expediente::ALL_PAGES;
use crate::flota::{paint_ship, Form};
use crate::gfx::*;
use crate::iconos::draw_icon;
use crate::juego::*;
use macroquad::prelude::*;

impl Game {
    /// Cuántas tarjetas caben en cada fila de la pausa, dejando lugar para los cuadros.
    pub fn card_cols(&self) -> usize {
        if self.screen.x < 460.0 {
            11
        } else {
            13
        }
    }

    /// Dónde va cada cuadro, si la pantalla da para tanto.
    fn pause_boxes(&self) -> Option<[Rect; 2]> {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let inset = self.inset();
        let middle = self.card_cols() as f32 * 18.0 + 12.0;
        let w = ((vw - middle) * 0.5 - 8.0 - inset).min(150.0).floor();
        if w < 98.0 {
            return None;
        }
        let y = (vh * 0.24).floor();
        Some([
            Rect::new(8.0 + inset, y, w, 0.0),
            Rect::new(vw - 8.0 - inset - w, y, w, 0.0),
        ])
    }

    pub fn draw_pause_boxes(&self, txt: &Txt, mats: &Mats) {
        self.draw_dossier(txt, mats);
        let Some([l, r]) = self.pause_boxes() else { return };
        self.draw_what_hurts(txt, mats, l);
        let y = self.draw_my_power(txt, mats, r);
        self.draw_my_ship(txt, mats, Rect::new(r.x, y + 5.0, r.w, 0.0));
        gl_use_material(&mats.ui);
    }

    /// El expediente, abajo: las ocho páginas con lo que ya midió de ti.
    fn draw_dossier(&self, txt: &Txt, mats: &Mats) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let f = &self.run.file;
        let titles = ALL_PAGES.iter().map(|p| txt.width(p.title(), 8)).fold(0.0, f32::max);
        let label = titles + 20.0;
        let w = (vw - 2.0 * self.inset() - 16.0).min(2.0 * (label + 172.0)).floor();
        let h = 61.0;
        let r = Rect::new(((vw - w) * 0.5).floor(), vh - h - 4.0, w, h);
        let head = format!("EXPEDIENTE {:.0}% · CON 100% SE ABRE EL CORAZÓN", f.share() * 100.0);
        let head = if f.full() {
            "EXPEDIENTE COMPLETO: YA TE CONOCE"
        } else {
            &head
        };
        self.sheet(txt, mats, r, h, head, pal(8));
        let half = (w * 0.5).floor();
        for (i, p) in ALL_PAGES.into_iter().enumerate() {
            let x = r.x + 6.0 + (i / 4) as f32 * half;
            let y = r.y + 24.0 + (i % 4) as f32 * 11.0;
            let done = f.has(p);
            let k = f.fill[p as usize].min(1.0);
            // cerrada: el cuadro lleno. Si no, se va llenando de abajo hacia arriba
            draw_rectangle(x, y - 6.0, 5.0, 7.0, if done { pal(8) } else { pal(24) });
            if !done {
                let tall = (7.0 * k).floor();
                draw_rectangle(x, y + 1.0 - tall, 5.0, tall, pal(27));
            }
            let datum = if k > 0.12 || done {
                self.run.datum(p)
            } else {
                "TODAVÍA NADA".into()
            };
            gl_use_material(&mats.text_ui);
            txt.draw(p.title(), x + 9.0, y, 8, if done { pal(29) } else { pal(22) });
            // si la pantalla es angosta, el dato se corta antes de pisar la otra columna
            let room = half - label - 4.0;
            let mut n = settled(datum.clone()).chars().count();
            while n > 4 && txt.width(&typed(&datum, n), 8) > room {
                n -= 1;
            }
            txt.draw(
                &typed(&datum, n),
                (x + label).round(),
                y,
                8,
                if done { WHITE } else { pal(21) },
            );
            gl_use_material(&mats.ui);
        }
    }

    fn sheet(&self, txt: &Txt, mats: &Mats, r: Rect, h: f32, title: &str, c: Color) {
        gl_use_material(&mats.ui);
        draw_rectangle(r.x, r.y, r.w, h, Color::new(0.05, 0.04, 0.1, 0.9));
        frame(r.x, r.y, r.w, h, 1.0, pal(22));
        draw_rectangle(r.x, r.y, r.w, 2.0, c);
        gl_use_material(&mats.text_ui);
        txt.draw(title, r.x + 6.0, r.y + 12.0, 8, c);
        gl_use_material(&mats.ui);
    }

    /// De qué fueron tus golpes, de más a menos, y con qué se está ensañando el Corazón.
    fn draw_what_hurts(&self, txt: &Txt, mats: &Mats, r: Rect) {
        let w = &self.run.weak;
        let top: Vec<_> = w.ranking().into_iter().take(4).collect();
        let tail = if w.focus.is_some() {
            27.0
        } else if w.tamed.is_empty() {
            0.0
        } else {
            25.0
        };
        let h = 20.0 + 15.0 * top.len().max(1) as f32 + tail;
        self.sheet(txt, mats, r, h, "LO QUE TE PEGA", pal(8));
        let put = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), 8, c);
            gl_use_material(&mats.ui);
        };
        let mut y = r.y + 25.0;
        if top.is_empty() {
            put("NADA, TODAVÍA", r.x + 6.0, y, pal(20));
            y += 15.0;
        }
        let most = top.first().map_or(1, |x| x.1).max(1) as f32;
        for (b, n) in &top {
            draw_icon(b.icon(), vec2(r.x + 11.0, y - 2.5), 1.0, b.ramp(), 1.0);
            let hot = w.focus == Some(*b);
            put(b.short(), r.x + 19.0, y, if hot { pal(11) } else { pal(19) });
            let s = format!("{n}");
            put(&s, r.x + r.w - 6.0 - txt.width(&s, 8), y, pal(20));
            let full = r.w - 25.0;
            draw_rectangle(r.x + 19.0, y + 2.0, full, 2.0, pal(24));
            draw_rectangle(
                r.x + 19.0,
                y + 2.0,
                (full * *n as f32 / most).round(),
                2.0,
                ramp_color(b.ramp(), 0.6),
            );
            y += 15.0;
        }
        if let Some(b) = w.focus {
            put("SE ENSAÑA AHÍ", r.x + 6.0, y + 1.0, pal(8));
            // cuánto te falta aguantar para dominarlo
            draw_icon(b.icon(), vec2(r.x + 11.0, y + 9.5), 1.0, b.ramp(), 1.0);
            for k in 0..5 {
                let on = (w.lesson * 5.0 - k as f32).clamp(0.0, 1.0);
                let q = vec2(r.x + 19.0 + k as f32 * 8.0, y + 7.0);
                draw_rectangle(q.x, q.y, 7.0, 5.0, pal(24));
                draw_rectangle(q.x, q.y, (7.0 * on).round(), 5.0, pal(10));
            }
        } else if !w.tamed.is_empty() {
            put("YA DOMINASTE", r.x + 6.0, y + 1.0, pal(12));
            for (k, b) in w.tamed.iter().take(8).enumerate() {
                let q = vec2(r.x + 11.0 + k as f32 * 12.0, y + 9.5);
                draw_icon(b.icon(), q, 1.0, b.ramp(), 1.0);
            }
        }
    }

    /// Tu definitiva: qué hace, de qué nivel es y cuánto le falta. Devuelve dónde termina.
    fn draw_my_power(&self, txt: &Txt, mats: &Mats, r: Rect) -> f32 {
        let put = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), 8, c);
            gl_use_material(&mats.ui);
        };
        let Some(u) = self.run.ult else {
            let rows = wrap(txt, "VENCE A UN JEFE PARA QUEDARTE CON SU PODER", r.w - 12.0);
            let h = 21.0 + 10.0 * rows.len() as f32;
            self.sheet(txt, mats, r, h, "TU DEFINITIVA", pal(18));
            for (i, s) in rows.iter().enumerate() {
                put(s, r.x + 6.0, r.y + 25.0 + 10.0 * i as f32, pal(20));
            }
            return r.y + h;
        };
        let c = ramp_color(u.ramp(), 0.7);
        let name = wrap(txt, u.name(), r.w - 32.0);
        let desc = settled(u.desc().map(|d| tr(d).to_string()).join(" "));
        let desc = wrap(txt, &desc, r.w - 12.0);
        let top = 10.0 * name.len().max(2) as f32;
        let h = 20.0 + top + 10.0 * desc.len() as f32 + 25.0;
        self.sheet(txt, mats, r, h, "TU DEFINITIVA", c);
        draw_icon(u.icon(), vec2(r.x + 15.0, r.y + 27.0), 1.0, u.ramp(), 1.0);
        for (i, s) in name.iter().enumerate() {
            put(s, r.x + 27.0, r.y + 25.0 + 10.0 * i as f32, WHITE);
        }
        let mut y = r.y + 27.0 + top;
        for s in &desc {
            put(s, r.x + 6.0, y, pal(20));
            y += 10.0;
        }
        for k in 0..crate::definitivas::TOP {
            let q = vec2(r.x + 6.0 + k as f32 * 8.0, y - 4.0);
            let on = k < self.run.ult_lv;
            draw_rectangle(q.x, q.y, 6.0, 4.0, if on { c } else { pal(24) });
        }
        let s = if self.run.ult_charge >= 1.0 {
            "LISTA".to_string()
        } else {
            format!("{:.0}%", self.run.ult_charge * 100.0)
        };
        put(&s, r.x + r.w - 6.0 - txt.width(&s, 8), y + 1.0, c);
        let full = r.w - 12.0;
        draw_rectangle(r.x + 6.0, y + 5.0, full, 3.0, pal(24));
        draw_rectangle(
            r.x + 6.0,
            y + 5.0,
            (full * self.run.ult_charge.clamp(0.0, 1.0)).round(),
            3.0,
            c,
        );
        r.y + h
    }

    /// En cuál de tus versiones vas: su dibujo y su ventaja.
    fn draw_my_ship(&self, txt: &Txt, mats: &Mats, r: Rect) {
        let f = self.run.form;
        if f == Form::Own && self.run.swaps == 0 {
            return;
        }
        let rows = wrap(txt, f.perk(), r.w - 52.0);
        let h = (20.0 + 9.0 * rows.len() as f32).max(47.0);
        // abajo va el expediente
        if r.y + h > self.screen.y - 69.0 {
            return;
        }
        self.sheet(txt, mats, r, h, f.name(), f.coat());
        let at = vec2(r.x + 25.0, r.y + 16.0 + (h - 16.0) * 0.5);
        let look = vec4(0.0, 0.0, 0.4, 0.3);
        paint_ship(
            &mats.beasts,
            f,
            at,
            0.0,
            1.35 * f.size().min(1.0),
            0.0,
            look,
            vec4(0.6, 0.0, 0.0, 1.0),
            self.time,
        );
        gl_use_material(&mats.text_ui);
        for (i, s) in rows.iter().enumerate() {
            txt.draw(s, r.x + 48.0, (r.y + 23.0 + 9.0 * i as f32).round(), 8, pal(12));
        }
        gl_use_material(&mats.ui);
    }
}
