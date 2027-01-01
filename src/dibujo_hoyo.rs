//! Dibujo del agujero negro: el gas del disco, la nave congelada, el reloj de afuera y lo que
//! se lee encima.

use crate::dibujo::{disc, line, ring};
use crate::dibujo_nova::plate;
use crate::flota::{paint_ship, Form};
use crate::gfx::*;
use crate::hoyo::*;
use crate::juego::*;
use crate::nova::Act;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const EMBER: Color = Color::new(1.0, 0.62, 0.26, 1.0);
const PAST: Color = Color::new(0.45, 0.85, 1.0, 1.0);

impl Game {
    pub fn hole_lights(&self, v: &mut Vec<Light>) {
        if !self.in_hole() {
            return;
        }
        let t = self.time;
        let c = self.nova.core;
        match self.nova.act {
            Act::Disk | Act::Edge => {
                let k = 1.0 - 0.8 * self.hole.red;
                for i in 0..3 {
                    let a = -t * 1.1 + i as f32 * TAU / 3.0;
                    v.push(Light {
                        pos: c + Vec2::from_angle(a) * (self.hole.rim + 22.0),
                        z: 24.0,
                        radius: 150.0,
                        color: vec3(1.0, 0.66, 0.34),
                        intensity: 0.85 * k,
                    });
                }
            }
            Act::Out => v.push(Light {
                pos: c,
                z: 40.0,
                radius: 420.0,
                color: vec3(0.85, 0.93, 1.0),
                intensity: 2.4,
            }),
            _ => v.push(Light {
                pos: c,
                z: 36.0,
                radius: 230.0,
                color: vec3(0.70, 0.62, 1.0),
                intensity: 0.8 * self.nova.glow,
            }),
        }
        for k in &self.hole.clumps {
            v.push(Light {
                pos: c + Vec2::from_angle(k.a) * k.r,
                z: 14.0,
                radius: 70.0,
                color: vec3(1.0, 0.72, 0.40),
                intensity: 1.2,
            });
        }
    }

    pub fn draw_hole_ground(&self, atlas: &Atlas) {
        if !self.in_hole() {
            return;
        }
        let t = self.time;
        let c = self.nova.core;
        // grumos: cabeza al blanco y una cola que sigue la órbita
        for k in &self.hole.clumps {
            let born = (k.t / 0.8).min(1.0);
            let s = k.size * born;
            const N: usize = 13;
            for i in (0..N).rev() {
                let f = i as f32 / N as f32;
                let a = k.a + f * 0.95;
                let p = c + Vec2::from_angle(a) * k.r;
                let col = ramp_color(Ramp::Fire, 1.0 - 0.85 * f);
                disc(p, s * (1.0 - 0.75 * f), alpha(col, (0.85 - 0.75 * f) * born));
            }
            let p = c + Vec2::from_angle(k.a) * k.r;
            disc(p, s + 1.0, pal(7));
            disc(p, s, if k.hit > 0.0 { WHITE } else { pal(10) });
            disc(p, s * 0.6, pal(19));
        }
        // (si todavía es la oscura la que está ahí, la dibuja `draw_fallen`)
        let dark = self.run.dark == crate::eclipse::Dark::Falling;
        if let Some(a) = self.hole.relic.filter(|_| !dark) {
            // lo que cae nunca termina de caer: se queda ahí, cada vez más roja
            let r = self.hole.rim + 15.0;
            for i in (0..5).rev() {
                let q = c + Vec2::from_angle(a + 0.13 * i as f32) * (r + 1.5 * i as f32);
                let f = 1.0 - i as f32 / 6.0;
                atlas.draw(
                    self.run.form.hull(),
                    q,
                    a + PI,
                    Color::new(1.0, 0.30, 0.22, if i == 0 { 0.95 } else { 0.22 * f }),
                );
            }
            let q = c + Vec2::from_angle(a) * r;
            let blink = 10.0 + (t * 4.0).sin() * 1.5;
            for s in 0..4 {
                let d = Vec2::from_angle(s as f32 * PI * 0.5 + t);
                line(q + d * blink, q + d * (blink + 4.0), 1.0, pal(11));
            }
            let far = (self.player.distance(q) > 60.0) as i32 as f32;
            ring(q, 16.0 + 26.0 * (1.0 - (t * 0.8).fract()), alpha(pal(10), 0.5 * far));
        }
        match self.nova.act {
            Act::Cross | Act::Inside | Act::Maw if self.boss.is_none() => {
                // el punto
                let g = self.nova.glow;
                disc(c, 15.0, Color::new(0.0, 0.0, 0.0, 0.85 * g));
                let w = if self.hole.back > 0.5 {
                    PAST
                } else {
                    Color::new(1.0, 0.8, 0.95, 1.0)
                };
                for i in 0..3 {
                    let f = (t * 0.8 + i as f32 / 3.0).fract();
                    let f = if self.hole.back > 0.5 { f } else { 1.0 - f };
                    ring(c, 3.0 + 26.0 * f, alpha(w, 0.5 * (1.0 - f) * g));
                }
                disc(c, 2.0, alpha(WHITE, g));
            }
            Act::Out => {
                let k = (self.nova.t / 1.4).min(1.0);
                for i in 0..13 {
                    let a = i as f32 * TAU / 13.0 + t * 0.3;
                    let w = 0.03 + 0.03 * (i % 3) as f32;
                    draw_triangle(
                        c,
                        c + Vec2::from_angle(a - w) * 460.0,
                        c + Vec2::from_angle(a + w) * 460.0,
                        Color::new(0.88, 0.95, 1.0, 0.10 + 0.16 * k),
                    );
                }
                for (r, a) in [(60.0, 0.12), (38.0, 0.25), (20.0, 0.6), (11.0, 1.0)] {
                    disc(c, r * (0.4 + 0.6 * k) + (t * 12.0).sin(), alpha(WHITE, a));
                }
            }
            _ => {}
        }
    }

    // ───────────────────────── interfaz ─────────────────────────

    pub fn draw_hole_bar(&self, txt: &Txt, mats: &Mats, cx: f32, barw: f32) {
        let x0 = (cx - barw * 0.5).round();
        plate(x0 - 7.0, 0.0, barw + 14.0, 18.0);
        let n = &self.nova;
        let (name, k, c) = match n.act {
            Act::Disk => ("DISCO DE ACRECIÓN", n.t / DISK_LEN, EMBER),
            Act::Edge => ("HORIZONTE DE SUCESOS", 1.0, pal(8)),
            Act::Cross => ("", 0.0, WHITE),
            Act::Out => ("AGUJERO BLANCO", 1.0, WHITE),
            _ => ("ADENTRO", n.t / INSIDE_LEN, PAST),
        };
        gl_use_material(&mats.text_ui);
        txt.center(name, cx, 10.0, 8, c);
        gl_use_material(&mats.ui);
        draw_rectangle(x0, 13.0, barw, 2.0, pal(24));
        let w = (barw * k.clamp(0.0, 1.0)).round();
        draw_rectangle(x0, 13.0, w, 2.0, c);
        if n.act == Act::Inside {
            // aquí el avance también puede ir para atrás
            draw_rectangle(x0 + w - 1.0, 11.0, 2.0, 6.0, WHITE);
        }
        draw_rectangle((x0 + barw - 2.0).floor(), 11.0, 3.0, 6.0, pal(8));
    }

    /// El reloj de afuera y hacia dónde va el tiempo.
    pub fn draw_hole_hud(&self, txt: &Txt, mats: &Mats, lx: f32) {
        if !self.in_hole() || self.paused || self.mode != Mode::Play || self.cine >= 0.3 {
            return;
        }
        let n = &self.nova;
        let h = &self.hole;
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let text = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), 8, c);
            gl_use_material(&mats.ui);
        };
        if !matches!(n.act, Act::Cross | Act::Out) || n.t > 3.0 {
            // en una pantalla angosta, un consejo largo llega hasta aquí: el reloj le hace lugar
            let wide = |(a, b, _): &(String, String, f32)| txt.width(a, 8).max(txt.width(b, 8)) + 12.0;
            let tight = self.tip.as_ref().is_some_and(|q| (vw - wide(q)) * 0.5 < lx + 78.0);
            let y = vh - if tight { 48.0 } else { 33.0 };
            // aquí no cabe todo
            let s = span(h.years).replace(" DE AÑOS", "");
            let x = lx + 28.0;
            plate(lx - 2.0, y - 14.0, 36.0 + txt.width(&s, 8).max(38.0), 28.0);
            text("AFUERA", x, y - 1.0, pal(21));
            text(&s, x, y + 9.0, if self.hole_deep() { PAST } else { EMBER });
            if !self.hole_deep() {
                // un reloj que corre más mientras más cerca estés
                let c = vec2(lx + 14.0, y);
                ring(c, 10.0, pal(20));
                let k = 1.0 - dilation(h.rim, self.player.distance(n.core));
                let a = t * (2.0 + 40.0 * k * k);
                line(c, c + Vec2::from_angle(a) * 8.0, 1.0, WHITE);
                line(c, c + Vec2::from_angle(a / 12.0) * 5.0, 1.0, EMBER);
            }
        }
        if matches!(n.act, Act::Inside | Act::Maw) && n.t > 0.3 {
            let cx = (vw * 0.5).round();
            let y = vh - 12.0;
            let back = h.tempo < -0.05;
            let c = if back { PAST } else { alpha(pal(28), 0.85) };
            let s = if back {
                "EL TIEMPO REGRESA"
            } else if h.tempo < 0.35 {
                "EL TIEMPO CASI NO PASA"
            } else {
                "EL TIEMPO AVANZA"
            };
            let w = txt.width(s, 8);
            // solo si no hay otra cosa escrita ahí
            if self.tip.is_none() && self.events.is_empty() {
                plate(cx - w * 0.5 - 24.0, y - 9.0, w + 48.0, 13.0);
                text(s, cx - w * 0.5, y, c);
            }
            let dir = if back { -1.0 } else { 1.0 };
            for i in 0..3 {
                let f = (t * h.tempo.abs().max(0.2) * 1.6 + i as f32 / 3.0).fract();
                let x = cx + dir * (w * 0.5 + 6.0 + 14.0 * f);
                let a = alpha(c, (f * PI).sin());
                if self.tip.is_none() {
                    draw_triangle(vec2(x, y - 6.0), vec2(x, y), vec2(x + dir * 5.0, y - 3.0), a);
                }
            }
        }
    }

    /// Cuánto tiempo pasó mientras no estabas.
    pub fn draw_return(&self, txt: &Txt, mats: &Mats, k: f32) {
        let a = ((k - 0.42) / 0.08).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        // la cuenta corre hasta el total
        let f = ((k - 0.42) / 0.30).clamp(0.0, 1.0);
        let years = self.hole.years * f64::from(f * f * (3.0 - 2.0 * f));
        let s = span(years.max(0.003));
        let y = (vh * 0.80).round();
        gl_use_material(&mats.text_ui);
        txt.center("AFUERA PASARON", cx, y - 15.0, 8, alpha(pal(21), a));
        let size = if txt.width(&s, 24) < vw * 0.8 { 24 } else { 16 };
        txt.center(&s, cx + 1.0, y + 7.0, size, alpha(pal(25), a));
        txt.center(&s, cx, y + 5.0, size, alpha(pal(19), a));
        txt.center("PARA TI FUE UN MOMENTO", cx, y + 19.0, 8, alpha(PAST, a));
        gl_use_material(&mats.ui);
    }

    /// Una muestra en la tarjeta de la ruta: un agujerito que gira.
    pub fn draw_hole_card(&self, txt: &Txt, mats: &Mats, r: Rect) {
        let t = self.time;
        let lost = self.run.dark == crate::eclipse::Dark::Falling;
        let s = if lost && (t * 0.33).fract() < 0.5 {
            "ALGO TUYO SIGUE AHÍ"
        } else {
            "AFUERA PASAN LOS AÑOS"
        };
        let rows = if r.w < 110.0 {
            crate::dibujo_mente::wrap(txt, s, r.w - 8.0)
        } else {
            vec![settled(tr(s).to_string())]
        };
        let c = vec2((r.x + r.w * 0.5).round(), r.y + r.h - 12.0 - 9.0 * rows.len() as f32);
        // la parte de atrás del disco se ve por encima, doblada
        for (k, i, a) in [(10.0, 7, 0.9), (9.0, 9, 1.0), (8.0, 10, 1.0), (7.0, 19, 1.0)] {
            ring(c, k, alpha(pal(i), a));
        }
        disc(c, 6.0, BLACK);
        // y la de adelante, de canto: del lado que se acerca brilla más
        const W: i32 = 27;
        for i in -W..=W {
            let x = i as f32;
            let k = 1.0 - x.abs() / (W as f32 + 1.0);
            let h = (0.6 + 3.2 * k * k).round();
            let flow = (x * 0.9 + t * 9.0).sin() * 0.12;
            let hot = k * 0.75 + if i < 0 { 0.28 } else { 0.0 } + flow;
            draw_rectangle(
                c.x + x,
                (c.y + 2.0 - h * 0.5).floor(),
                1.0,
                h,
                ramp_color(Ramp::Fire, hot.clamp(0.05, 0.98)),
            );
        }
        // la que cayó sigue ahí
        if lost {
            let q = c + vec2(-15.0, -10.0);
            let look = vec4(0.0, 0.0, 0.2, 0.0);
            paint_ship(
                &mats.beasts,
                Form::Eclipse,
                q,
                0.5,
                0.62,
                0.0,
                look,
                vec4(0.2, 0.0, 0.0, 1.0),
                t,
            );
        }
        gl_use_material(&mats.text_ui);
        let col = if (t * 2.5).fract() < 0.65 { pal(11) } else { pal(10) };
        for (i, l) in rows.iter().rev().enumerate() {
            txt.center(l, c.x, r.y + r.h - 4.0 - 9.0 * i as f32, 8, col);
        }
        gl_use_material(&mats.ui);
    }
}
