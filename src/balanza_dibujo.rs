//! Cómo se ve la balanza: la escena en que pesa lo que te salva, los candados en la orilla y las
//! coronas.

use crate::balanza::*;
use crate::criaturas::Pose;
use crate::dibujo::{disc, frame, line, ring};
use crate::dibujo_mente::wrap;
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Medio brazo de la balanza y lo que cuelgan sus platos (los mismos del shader).
const ARM: f32 = 104.0;
const HANG: f32 = 60.0;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Llega a 1 pasándose un poco, como algo que cuelga.
fn swing(x: f32) -> f32 {
    if x <= 0.0 {
        0.0
    } else {
        1.0 - (-3.4 * x).exp() * (x * 8.5).cos()
    }
}

impl Weighing {
    /// Cuánto ha bajado (0 arriba, fuera de la pantalla; 1 en su lugar).
    fn down(&self) -> f32 {
        let inn = swing(self.t * 1.35);
        inn * (1.0 - ease(self.len() - 0.75, self.len() - 0.05, self.t))
    }

    /// Qué tan inclinada va: primero pesa lo tuyo; cuando se lo quita, se va del otro lado.
    fn tilt(&self) -> f32 {
        let s = self.snap();
        let heavy = -0.30 * swing(self.t - 0.9);
        let light = 0.24 * swing((self.t - s) * 1.3);
        let calm = 0.02 * (self.t * 2.3).sin();
        if self.t < s {
            heavy + calm
        } else {
            heavy * (1.0 - swing((self.t - s) * 1.3).min(1.0)) + light + calm
        }
    }
}

impl Game {
    fn pan_of(&self, w: &Weighing, left: bool) -> Vec2 {
        let c = self.scale_spot(w);
        let x = if left { -ARM } else { ARM };
        let sway = 3.0 * (w.t * 2.1).sin();
        c + rot(vec2(x, 0.0), w.tilt()) + vec2(if left { sway } else { -0.8 * sway }, 2.0 + HANG)
    }

    fn scale_spot(&self, w: &Weighing) -> Vec2 {
        let at = self.scale_at();
        vec2(at.x, -150.0 + (at.y + 150.0) * w.down())
    }

    /// La escena, en el mundo: todo se oscurece y la balanza cuelga del cielo.
    pub fn draw_weighing(&self, mats: &Mats) {
        let Some(w) = &self.balanza.scene else { return };
        let b = self.bounds;
        let (t, s) = (w.t, w.snap());
        let k = ease(0.0, 0.6, t) * (1.0 - ease(w.len() - 0.7, w.len(), t));
        draw_rectangle(
            -60.0,
            -60.0,
            b.x + 120.0,
            b.y + 120.0,
            Color::new(0.03, 0.0, 0.05, 0.62 * k),
        );
        let c = self.scale_spot(w);
        // la luz que cae sobre ella
        for i in 0..5 {
            let f = 1.0 - i as f32 * 0.16;
            let (x0, x1) = (18.0 * f, 190.0 * f);
            draw_triangle(
                vec2(c.x - x0, -20.0),
                vec2(c.x + x1, b.y + 20.0),
                vec2(c.x - x1, b.y + 20.0),
                Color::new(1.0, 0.30, 0.42, 0.030 * k),
            );
            draw_triangle(
                vec2(c.x - x0, -20.0),
                vec2(c.x + x0, -20.0),
                vec2(c.x + x1, b.y + 20.0),
                Color::new(1.0, 0.30, 0.42, 0.030 * k),
            );
        }
        let size = vec2(2.0 * ARM + 90.0, 360.0);
        let org = vec2(size.x * 0.5, 235.0);
        let look = dir_or(self.player - c, Vec2::NEG_X);
        let anger = ease(s - 1.6, s - 1.1, t);
        // parpadea una vez, despacio, antes de hablar
        let blink = (1.0 - ((t - 1.6).abs() / 0.16)).clamp(0.0, 1.0);
        let mut q = Pose::new(size, org.floor(), t);
        q.p[0] = vec4(
            w.tilt(),
            0.5 + 0.5 * (t * 6.0).sin(),
            anger,
            blink.max(1.0 - ease(0.5, 0.9, t)),
        );
        let glow = ease(0.7, 1.4, t) * (1.0 - ease(s, s + 0.25, t));
        q.p[1] = vec4(look.x, look.y, glow, 3.0 * (t * 2.1).sin());
        q.p[2] = vec4(c.y + 30.0, 0.0, 0.0, 0.0);
        mats.beasts.draw(&mats.beasts.scale, c, &q);
        // ── lo tuyo, volando hasta el plato ──
        let pan = self.pan_of(w, true);
        let n = w.picks.len();
        for (i, (g, _)) in w.picks.iter().enumerate() {
            let f = ease(0.55 + 0.16 * i as f32, 1.25 + 0.16 * i as f32, t);
            let seat = pan + vec2((i as f32 - (n as f32 - 1.0) * 0.5) * 21.0, -11.0);
            let hud = self.lock_spot_world(i);
            let away = ease(s + 0.75, s + 1.5, t);
            let mut p = self.player.lerp(seat, f);
            p.y -= 46.0 * (f * PI).sin();
            p = p.lerp(hud, away);
            p.y -= 20.0 * (away * PI).sin();
            let p = p.round();
            if f <= 0.0 {
                continue;
            }
            let col = ramp_color(g.ramp(), 0.8);
            let big = if f < 1.0 { 1.0 + f } else { 2.0 - 0.9 * away };
            disc(p, 8.0 * big, alpha(col, 0.20));
            draw_rectangle(p.x - 6.5 * big, p.y - 6.5 * big, 13.0 * big, 13.0 * big, pal(25));
            frame(p.x - 6.5 * big, p.y - 6.5 * big, 13.0 * big, 13.0 * big, 1.0, col);
            draw_icon(g.icon(), p, big, if t < s { g.ramp() } else { Ramp::Steel }, 1.0);
            if t >= s {
                // el candado le cae encima
                let fall = ease(s, s + 0.12, t);
                let y = p.y - 60.0 * (1.0 - fall);
                chains(p, 7.0 * big, fall);
                draw_icon(&iconos::LOCK, vec2(p.x, y + 1.0), big, Ramp::Red, 1.0);
            }
        }
        if t > s && t < s + 0.5 {
            let f = (t - s) / 0.5;
            ring(pan, 20.0 + 190.0 * f, alpha(pal(8), 1.0 - f));
            ring(pan, 12.0 + 150.0 * f, alpha(WHITE, 1.0 - f));
        }
    }

    /// Dónde queda el candado `i` en la orilla, pero en el mundo.
    fn lock_spot_world(&self, i: usize) -> Vec2 {
        let i = i + self
            .balanza
            .locks
            .len()
            .saturating_sub(self.balanza.scene.as_ref().map_or(0, |w| w.picks.len()));
        let q = self.lock_row(i);
        let p = vec2(q.x + q.w - 8.0, q.y + 8.0);
        self.bounds * 0.5 + (p - self.screen * 0.5) * self.cam.zoom
    }

    /// Lo que dice, letra por letra.
    pub fn draw_weighing_words(&self, txt: &Txt, mats: &Mats) {
        let Some(w) = &self.balanza.scene else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let out = 1.0 - ease(w.len() - 0.6, w.len() - 0.1, w.t);
        let bar = (vh * 0.07 * ease(0.0, 0.5, w.t) * out).round();
        draw_rectangle(0.0, 0.0, vw, bar, pal(25));
        draw_rectangle(0.0, vh - bar, vw, bar, pal(25));
        // el último renglón que ya empezó; el del candado entra de golpe
        let Some((i, (at, s))) = w.words.iter().enumerate().rev().find(|(_, (at, _))| w.t >= *at) else {
            return;
        };
        let slam = i + 1 == w.words.len();
        let age = w.t - at;
        let full = settled(tr(s).to_string());
        // el de golpe va en grande, si cabe
        let big = two_rows(txt, &full, 32, vw - 26.0);
        let fits = slam && big.iter().all(|r| txt.width(r, 32) <= vw - 26.0);
        let (size, rows): (u16, _) = if fits {
            (32, big)
        } else {
            (16, two_rows(txt, &full, 16, vw - 26.0))
        };
        let n = if slam { usize::MAX } else { (age * 26.0) as usize };
        let step = size as f32 + 5.0;
        let y0 = vh * 0.93 - 9.0 - step * (rows.len() as f32 - 1.0);
        let mut left = n;
        let shake = if slam { (1.0 - age * 3.0).max(0.0) * 5.0 } else { 0.0 };
        gl_use_material(&mats.text_ui);
        for (k, r) in rows.iter().enumerate() {
            let j = (rand_dir() * shake).round();
            let x = ((vw - txt.width(r, size)) * 0.5).round() + j.x;
            let y = (y0 + step * k as f32).round() + j.y;
            let shown: String = r.chars().take(left).collect();
            left = left.saturating_sub(r.chars().count());
            let shown = settled(shown);
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 2.0)] {
                txt.draw(&shown, x + dx, y + dy, size, alpha(pal(25), out));
            }
            let c = if slam { pal(8) } else { WHITE };
            txt.draw(&shown, x, y, size, alpha(c, out));
        }
        gl_use_material(&mats.ui);
    }

    /// El renglón del candado `i`: icono a la orilla, y a su izquierda lo que pide.
    fn lock_row(&self, i: usize) -> Rect {
        let rx = self.screen.x - 6.0 - self.inset();
        let y = if self.duo_on() { 118.0 } else { 58.0 };
        Rect::new(rx - 78.0, y + 20.0 * i as f32, 78.0, 16.0)
    }

    /// Los candados puestos, y cuánto falta para abrir cada uno.
    pub fn draw_padlocks(&self, txt: &Txt, mats: &Mats) {
        let scene = self.balanza.scene.as_ref();
        // mientras vuelan hacia acá, todavía no están
        let fresh = scene.filter(|w| w.t < w.snap() + 1.5).map_or(0, |w| w.picks.len());
        let n = self.balanza.locks.len();
        for (i, l) in self.balanza.locks.iter().enumerate() {
            if i + fresh >= n && scene.is_some_and(|w| w.t >= w.snap()) {
                continue;
            }
            let q = self.lock_row(i);
            let box_ = vec2(q.x + q.w - 16.0, q.y);
            let hot = l.glow > 0.0;
            let c = if hot { pal(10) } else { pal(8) };
            let k = (l.done / l.need.max(0.1)).clamp(0.0, 1.0);
            let s = l.test.label(l.done, l.need);
            let w = txt.width(&s, 8);
            draw_rectangle(
                box_.x - w - 8.0,
                q.y,
                w + 24.0,
                16.0,
                Color::new(0.05, 0.03, 0.08, 0.66),
            );
            draw_rectangle(box_.x, box_.y, 16.0, 16.0, pal(25));
            draw_icon(l.guard.icon(), box_ + vec2(7.5, 7.5), 1.0, l.guard.ramp(), 0.62);
            frame(box_.x, box_.y, 16.0, 16.0, 1.0, c);
            // un candado chico, en la esquina
            let p = box_ + vec2(10.0, 9.0);
            draw_rectangle(p.x - 1.0, p.y + 2.0, 8.0, 6.0, pal(25));
            draw_rectangle(p.x + 0.5, p.y - 1.0, 5.0, 4.0, pal(25));
            draw_rectangle(p.x + 1.0, p.y, 1.0, 3.0, pal(20));
            draw_rectangle(p.x + 4.0, p.y, 1.0, 3.0, pal(20));
            draw_rectangle(p.x + 1.0, p.y - 1.0, 4.0, 1.0, pal(20));
            draw_rectangle(p.x, p.y + 3.0, 6.0, 4.0, c);
            draw_rectangle(p.x + 2.5, p.y + 4.0, 1.0, 2.0, pal(25));
            gl_use_material(&mats.text_ui);
            txt.draw(
                &s,
                (box_.x - w - 4.0).round(),
                q.y + 8.0,
                8,
                if hot { WHITE } else { pal(20) },
            );
            gl_use_material(&mats.ui);
            draw_rectangle(box_.x - w - 4.0, q.y + 11.0, w, 3.0, pal(24));
            draw_rectangle(
                box_.x - w - 4.0,
                q.y + 11.0,
                (w * k).round(),
                3.0,
                if hot { WHITE } else { pal(10) },
            );
        }
    }

    /// Las coronas, junto a los puntos.
    pub fn draw_crowns(&self, txt: &Txt, mats: &Mats, x: f32, y: f32) {
        let b = &self.balanza;
        if b.crowns == 0 {
            return;
        }
        let pop = (b.shine / 2.4).clamp(0.0, 1.0);
        let at = vec2(x + 5.0, y - 3.0 - (pop * PI).sin() * 3.0);
        if pop > 0.0 {
            for k in 0..8 {
                let a = self.time * 2.0 + k as f32 * TAU / 8.0;
                let q = at + Vec2::from_angle(a) * (7.0 + 6.0 * pop);
                draw_rectangle(q.x.round(), q.y.round(), 2.0, 2.0, pal(11));
            }
        }
        draw_icon(&iconos::CROWN, at, 1.0, Ramp::Gold, 1.0);
        if b.crowns > 1 {
            gl_use_material(&mats.text_ui);
            txt.draw(&format!("X{}", b.crowns), x + 12.0, y, 8, pal(10));
            gl_use_material(&mats.ui);
        }
    }

    /// En la pausa: lo que más te ha salvado. Dice dónde termina.
    pub fn draw_what_saves(&self, txt: &Txt, mats: &Mats, r: Rect, limit: f32) -> f32 {
        let v = self.what_saves();
        let rows = (((limit - r.y - 20.0) / 10.0).floor().max(0.0) as usize)
            .min(v.len())
            .min(4);
        if rows == 0 {
            return r.y;
        }
        let h = 18.0 + 10.0 * rows as f32;
        self.sheet(txt, mats, r, h, "LO QUE TE SALVA", pal(12));
        let most = v[0].1.max(1) as f32;
        for (i, (g, n)) in v.into_iter().take(rows).enumerate() {
            let y = r.y + 23.0 + 10.0 * i as f32;
            let shut = self.barred(g);
            let c = if shut { pal(8) } else { ramp_color(g.ramp(), 0.7) };
            let num = format!("{n}");
            let nw = txt.width(&num, 8);
            let name = wrap(txt, g.name(self.run.form), r.w - 34.0 - nw);
            gl_use_material(&mats.text_ui);
            if let Some(s) = name.first() {
                txt.draw(s, r.x + 18.0, y, 8, if shut { pal(8) } else { pal(20) });
            }
            txt.draw(&num, r.x + r.w - 6.0 - nw, y, 8, c);
            gl_use_material(&mats.ui);
            let icon = if shut { &iconos::LOCK } else { g.icon() };
            draw_icon(
                icon,
                vec2(r.x + 11.0, y - 3.0),
                1.0,
                if shut { Ramp::Red } else { g.ramp() },
                1.0,
            );
            let full = r.w - 24.0;
            draw_rectangle(
                r.x + 18.0,
                y + 2.0,
                (full * n as f32 / most).round().max(1.0),
                1.0,
                alpha(c, 0.55),
            );
        }
        r.y + h
    }
}

/// Dos cadenas cruzadas sobre un icono.
fn chains(c: Vec2, r: f32, k: f32) {
    for s in [-1.0f32, 1.0] {
        let (a, b) = (c + vec2(-r, -r * s), c + vec2(r, r * s));
        let b = a.lerp(b, k.clamp(0.0, 1.0));
        line(a, b, 2.0, pal(25));
        let n = (r * 2.0 / 2.6) as i32;
        for i in 0..n {
            let f = i as f32 / n as f32;
            if f > k {
                break;
            }
            let q = a.lerp(b, f);
            draw_rectangle(
                q.x.round(),
                q.y.round(),
                1.0,
                1.0,
                if i % 2 == 0 { pal(20) } else { pal(22) },
            );
        }
    }
}

/// Si no cabe en un renglón, se parte por el espacio más cercano a la mitad.
fn two_rows(txt: &Txt, s: &str, size: u16, room: f32) -> Vec<String> {
    let whole = settled(s.to_string());
    if txt.width(&whole, size) <= room {
        return vec![whole];
    }
    let mid = s.len() / 2;
    let cut = s
        .match_indices(' ')
        .map(|(i, _)| i)
        .min_by_key(|i| i.abs_diff(mid))
        .unwrap_or(mid);
    let (a, b) = s.split_at(cut);
    vec![settled(a.trim().to_string()), settled(b.trim().to_string())]
}
