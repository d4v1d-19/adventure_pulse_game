//! La sala: donde dos pilotos se encuentran antes de volar.
//!
//! No hay que crear cuarto ni escribir direcciones. Los dos abren esta pantalla y, si están en el
//! mismo WiFi (o en el mismo enlace, en la versión de la página), se ven solos. Si son más de dos,
//! se toca a quién. Si la red no los deja verse, uno le dicta al otro cuatro letras. Y para
//! probar sin nadie más, hay un ensayo.

use crate::dibujo::{disc, frame, line, ring};
use crate::gfx::*;
use crate::juego::*;
use crate::juntos::*;
use crate::red::{Status, Wire, LETTERS};
use crate::sonido::Sfx;
use crate::sprites::Atlas;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// Lo que se puede tocar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    Back,
    Ready,
    /// Probar contra un piloto automático.
    Solo,
    Code,
    Name,
    Who(u32),
    Letter(u8),
    Erase,
}

#[derive(Default)]
pub struct Sala {
    pub t: f32,
    /// Escribiendo el código del otro.
    pub code: Option<String>,
    pub ready: bool,
    /// Pidió ensayar: la otra partida la pone `app.rs`.
    pub rehearse: bool,
    /// Segundos buscando sin encontrar a nadie.
    pub alone: f32,
    /// El código no servía.
    pub wrong: f32,
    /// Destello al encontrarse.
    pub met: f32,
    pub went: bool,
}

impl Game {
    /// El botón de la portada.
    pub fn duo_rect(&self) -> Option<Rect> {
        if self.mode != Mode::Title || self.sala.is_some() {
            return None;
        }
        let (w, h) = (124.0, 20.0);
        let cx = if self.screen.x < 400.0 {
            self.screen.x * 0.5
        } else {
            self.screen.x * 0.70
        };
        Some(Rect::new((cx - w * 0.5).round(), (self.screen.y - 40.0).round(), w, h))
    }

    pub fn open_sala(&mut self) {
        if self.pilot == 0 {
            self.pilot = any_name().max(1);
        }
        let me = crate::red::dice() as u32;
        self.duo = Some(Box::new(Duo::new(Wire::new(crate::red::open(), me, self.pilot))));
        self.sala = Some(Box::default());
        self.snd(Sfx::Portal);
    }

    pub fn close_sala(&mut self) {
        if let Some(mut d) = self.duo.take() {
            d.wire.hang_up();
        }
        self.sala = None;
        self.mode = Mode::Title;
        self.snd(Sfx::Whoosh);
    }

    /// Después de perder: otra vez a la sala, sin colgar.
    pub fn back_to_sala(&mut self) {
        let gone = self
            .duo
            .as_ref()
            .is_none_or(|d| d.wire.peer.as_ref().is_none_or(|p| p.gone));
        self.mode = Mode::Title;
        if gone {
            self.close_sala();
            return;
        }
        if let Some(d) = &mut self.duo {
            d.on = false;
        }
        self.sala = Some(Box::default());
        self.snd(Sfx::Whoosh);
    }

    pub fn update_sala(&mut self, dt: f32) {
        let (Some(s), Some(d)) = (&mut self.sala, &mut self.duo) else {
            return;
        };
        s.t += dt;
        s.wrong = (s.wrong - dt).max(0.0);
        s.met = (s.met - dt).max(0.0);
        let w = &mut d.wire;
        if w.peer.as_ref().is_some_and(|p| p.gone) || w.silence() > 6.0 {
            // se fue: a buscar otra vez
            w.hang_up();
            s.ready = false;
            s.went = false;
            s.alone = 0.0;
        }
        let Some(_) = &w.peer else {
            s.ready = false;
            s.alone += dt;
            // con uno solo a la vista no hay nada que elegir
            if w.want != 0 && !w.found.iter().any(|f| f.id == w.want) {
                w.want = 0;
            }
            if let [one] = &w.found[..] {
                if s.t > 0.7 && (one.want == 0 || one.want == w.me) {
                    w.want = one.id;
                }
            }
            return;
        };
        // (si los dos se llamaban igual, uno cambió de nombre al encontrarse)
        self.pilot = d.wire.name;
        if s.alone > 0.0 {
            s.alone = 0.0;
            s.met = 1.0;
            s.code = None;
            self.sfx.push(Sfx::Star);
        }
        let both = s.ready && d.mate.has(flag::READY) && d.mate.step == Step::Lobby;
        let host = d.wire.peer.as_ref().is_some_and(|p| d.wire.me < p.id);
        if both && host && !s.went {
            s.went = true;
            d.both(Msg::Go);
        }
    }

    // ───────────────────────── botones ─────────────────────────

    /// El recuadro de la sala.
    fn sala_panel(&self) -> Rect {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let w = (vw - 2.0 * self.inset() - 16.0).min(372.0).floor();
        let h = 186.0f32.min(vh - 12.0);
        Rect::new(((vw - w) * 0.5).floor(), ((vh - h) * 0.5).floor(), w, h)
    }

    /// Qué hay y dónde: lo usan el dibujo y los toques.
    pub fn sala_hits(&self) -> Vec<(Hit, Rect)> {
        let (Some(s), Some(d)) = (&self.sala, &self.duo) else {
            return Vec::new();
        };
        let r = self.sala_panel();
        let mut v = Vec::new();
        let by = r.y + r.h - 26.0;
        let back = Rect::new(r.x + 10.0, by, 64.0, 18.0);
        if s.code.is_some() {
            let (cw, ch) = (24.0, 22.0);
            let x0 = (r.x + r.w * 0.5 - cw * 4.0).floor();
            for k in 0..16u8 {
                let (cx, cy) = ((k % 8) as f32, (k / 8) as f32);
                v.push((
                    Hit::Letter(k),
                    Rect::new(x0 + cx * cw, r.y + 98.0 + cy * ch, cw - 3.0, ch - 3.0),
                ));
            }
            v.push((Hit::Erase, Rect::new(r.x + r.w - 74.0, by, 64.0, 18.0)));
            v.push((Hit::Back, back));
            return v;
        }
        v.push((Hit::Back, back));
        v.push((Hit::Name, self.bay(false)));
        if d.wire.peer.is_some() {
            let w = 140.0;
            v.push((
                Hit::Ready,
                Rect::new((r.x + (r.w - w) * 0.5).floor(), by - 4.0, w, 22.0),
            ));
            return v;
        }
        if d.wire.found.len() > 1 {
            // más de uno: que elija
            let b = self.bay(true);
            for (i, f) in d.wire.found.iter().take(4).enumerate() {
                v.push((
                    Hit::Who(f.id),
                    Rect::new(b.x + 3.0, b.y + 3.0 + i as f32 * 17.0, b.w - 6.0, 15.0),
                ));
            }
        }
        let native = !cfg!(target_arch = "wasm32");
        let w = 96.0;
        v.push((Hit::Solo, Rect::new(r.x + r.w - 10.0 - w, by, w, 18.0)));
        if native && d.wire.status() == Status::Open {
            v.push((Hit::Code, Rect::new(r.x + r.w - 14.0 - 2.0 * w, by, w, 18.0)));
        }
        v
    }

    /// Los dos muelles: el mío a la izquierda y el de él a la derecha.
    fn bay(&self, mate: bool) -> Rect {
        let r = self.sala_panel();
        let w = (r.w * 0.36).floor();
        let x = if mate { r.x + r.w - 12.0 - w } else { r.x + 12.0 };
        Rect::new(x, r.y + 44.0, w, 74.0)
    }

    pub fn sala_tap(&mut self, p: Vec2) {
        let pad = if self.pad.enabled { 2.0 } else { 0.0 };
        let grow = |r: Rect| Rect::new(r.x - pad, r.y - pad, r.w + 2.0 * pad, r.h + 2.0 * pad);
        let hit = self
            .sala_hits()
            .into_iter()
            .rev()
            .find(|(_, r)| grow(*r).contains(p))
            .map(|(h, _)| h);
        if let Some(h) = hit {
            self.sala_do(h);
        }
    }

    pub fn sala_do(&mut self, h: Hit) {
        let (Some(s), Some(d)) = (&mut self.sala, &mut self.duo) else {
            return;
        };
        match h {
            Hit::Back if s.code.is_some() => {
                s.code = None;
                self.snd(Sfx::Whoosh);
            }
            Hit::Back => self.close_sala(),
            Hit::Ready => {
                s.ready = !s.ready;
                self.snd(if self.sala.as_ref().is_some_and(|s| s.ready) {
                    Sfx::Power
                } else {
                    Sfx::Deny
                });
            }
            Hit::Solo => {
                s.rehearse = true;
                self.snd(Sfx::Choose);
            }
            Hit::Code => {
                s.code = Some(String::new());
                self.snd(Sfx::Choose);
            }
            Hit::Name => {
                // con la línea ya hecha, el nombre se queda
                if d.wire.peer.is_none() {
                    self.pilot = any_name().max(1);
                    d.wire.name = self.pilot;
                    self.snd(Sfx::Card);
                }
            }
            Hit::Who(id) => {
                d.wire.want = id;
                self.snd(Sfx::Choose);
            }
            Hit::Erase => {
                if let Some(c) = &mut s.code {
                    c.pop();
                }
                self.snd(Sfx::Deny);
            }
            Hit::Letter(k) => {
                let Some(c) = &mut s.code else { return };
                if c.chars().count() < 4 {
                    c.push(LETTERS[k as usize % 16]);
                }
                if c.chars().count() == 4 {
                    if d.wire.dial(c) {
                        s.code = None;
                        s.alone = 0.01;
                        self.snd(Sfx::Power);
                        return;
                    }
                    s.wrong = 1.2;
                    c.clear();
                    self.snd(Sfx::Deny);
                    return;
                }
                self.snd(Sfx::Read);
            }
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_duo_button(&self, atlas: &Atlas, txt: &Txt, mats: &Mats) {
        let Some(r) = self.duo_rect() else { return };
        let t = self.time;
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.05, 0.04, 0.1, 0.88));
        // la mitad de cada quien
        let half = (r.w * 0.5).floor();
        for (x, w, c) in [(r.x, half, pal(18)), (r.x + half, r.w - half, pal(10))] {
            draw_rectangle(x, r.y, w, 1.0, c);
            draw_rectangle(x, r.y + r.h - 1.0, w, 1.0, c);
        }
        draw_rectangle(r.x, r.y, 1.0, r.h, pal(18));
        draw_rectangle(r.x + r.w - 1.0, r.y, 1.0, r.h, pal(10));
        let y = r.y + r.h * 0.5 + 0.5;
        let k = (t * 2.0).sin();
        atlas.draw(PLAYER_ID, vec2(r.x + 14.0 + k, y), 0.0, WHITE);
        atlas.draw(MATE_ID, vec2(r.x + r.w - 14.0 - k, y), std::f32::consts::PI, WHITE);
        gl_use_material(&mats.text_ui);
        txt.center("ENTRE DOS", r.x + r.w * 0.5 + 1.0, r.y + 13.0, 8, pal(19));
        gl_use_material(&mats.ui);
    }

    pub fn draw_sala(&self, atlas: &Atlas, txt: &Txt, mats: &Mats) {
        let (Some(s), Some(d)) = (&self.sala, &self.duo) else {
            return;
        };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time;
        let r = self.sala_panel();
        let cx = (r.x + r.w * 0.5).round();
        let text = |q: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(q, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |q: &str, x: f32, y: f32, size: u16, c: Color| {
            text(q, (x - txt.width(q, size) * 0.5).round(), y, size, c);
        };
        draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.02, 0.01, 0.05, 0.45));
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.045, 0.035, 0.095, 0.94));
        let half = (r.w * 0.5).floor();
        for y in [r.y, r.y + r.h - 1.0] {
            draw_rectangle(r.x, y, half, 1.0, pal(17));
            draw_rectangle(r.x + half, y, r.w - half, 1.0, pal(9));
        }
        draw_rectangle(r.x, r.y, 1.0, r.h, pal(17));
        draw_rectangle(r.x + r.w - 1.0, r.y, 1.0, r.h, pal(9));
        let button = |b: Rect, label: &str, c: Color, on: bool| {
            draw_rectangle(
                b.x,
                b.y,
                b.w,
                b.h,
                if on {
                    alpha(c, 0.30)
                } else {
                    Color::new(0.09, 0.07, 0.16, 1.0)
                },
            );
            frame(b.x, b.y, b.w, b.h, 1.0, c);
            text_c(
                label,
                b.x + b.w * 0.5 + 1.0,
                b.y + b.h * 0.5 + 3.0,
                8,
                if on { pal(19) } else { c },
            );
        };

        if let Some(code) = &s.code {
            text_c("CÓDIGO DEL OTRO", cx, r.y + 24.0, 16, pal(19));
            let mine = d.wire.code().unwrap_or_default();
            text_c(
                "ESCRIBE LAS CUATRO LETRAS QUE SALEN EN SU PANTALLA",
                cx,
                r.y + 37.0,
                8,
                pal(21),
            );
            let shake = if s.wrong > 0.0 {
                ((s.wrong * 40.0).sin() * 3.0).round()
            } else {
                0.0
            };
            for k in 0..4 {
                let x = cx - 62.0 + k as f32 * 32.0 + shake;
                draw_rectangle(x, r.y + 46.0, 28.0, 30.0, pal(25));
                let here = code.chars().count() == k;
                let c = if s.wrong > 0.0 {
                    pal(8)
                } else if here && (t * 2.5).fract() < 0.6 {
                    pal(10)
                } else {
                    pal(22)
                };
                frame(x, r.y + 46.0, 28.0, 30.0, 1.0, c);
                if let Some(ch) = code.chars().nth(k) {
                    text_c(&crate::idioma::settled(ch), x + 15.0, r.y + 69.0, 16, pal(10));
                }
            }
            gl_use_material(&mats.text_ui);
            txt.center("EL TUYO ES", cx - 22.0, r.y + 90.0, 8, pal(21));
            txt.draw(&crate::idioma::settled(mine), cx + 16.0, r.y + 90.0, 8, pal(18));
            gl_use_material(&mats.ui);
            for (h, b) in self.sala_hits() {
                match h {
                    Hit::Letter(k) => {
                        let l = crate::idioma::settled(LETTERS[k as usize]);
                        button(b, &l, pal(20), false);
                    }
                    Hit::Erase => button(b, "BORRAR", pal(21), false),
                    Hit::Back => button(b, "VOLVER", pal(21), false),
                    _ => {}
                }
            }
            return;
        }

        text_c("TRAVESÍA ENTRE DOS", cx, r.y + 22.0, 16, pal(19));
        let peer = d.wire.peer.as_ref();
        let alone = peer.is_none() && d.wire.status() == Status::Alone;
        let (say, c) = self.sala_status(s, d);
        for (i, l) in crate::dibujo_mente::wrap(txt, say, r.w - 20.0)
            .iter()
            .take(2)
            .enumerate()
        {
            text_c(l, cx, r.y + 35.0 + i as f32 * 9.0, 8, c);
        }

        // los muelles
        let (a, b) = (self.bay(false), self.bay(true));
        let mate_ready = d.mate.has(flag::READY) && peer.is_some();
        for (q, c, on) in [(a, pal(18), s.ready), (b, pal(10), mate_ready)] {
            draw_rectangle(q.x, q.y, q.w, q.h, Color::new(0.02, 0.02, 0.06, 0.95));
            // el piso de la pista, en perspectiva
            for k in 0..5 {
                let u = ((t * 0.35 + k as f32 / 5.0).fract()).powi(2);
                let y = q.y + q.h * (0.55 + 0.45 * u);
                draw_rectangle(q.x + 1.0, y.floor(), q.w - 2.0, 1.0, alpha(c, 0.10 + 0.18 * u));
            }
            frame(q.x, q.y, q.w, q.h, 1.0, alpha(c, if on { 1.0 } else { 0.55 }));
        }
        let bob = (t * 2.2).sin() * 2.0;
        let at = vec2((a.x + a.w * 0.5).round(), a.y + 32.0 + bob);
        for k in 0..3 {
            disc(
                at + vec2(-16.0 - k as f32 * 5.0, 0.0),
                4.0 - k as f32,
                alpha(pal([19, 18, 17][k]), 0.7 - 0.2 * k as f32),
            );
        }
        atlas.draw_big(PLAYER_ID, at, 0.0, 2.0, WHITE);
        text_c(&pilot_tag(d.wire.name), at.x, a.y + a.h - 6.0, 8, pal(18));
        text("TÚ", a.x + 4.0, a.y + 10.0, 8, alpha(pal(18), 0.8));

        let to = vec2((b.x + b.w * 0.5).round(), b.y + 32.0 - bob);
        if let Some(p) = peer {
            for k in 0..3 {
                disc(
                    to + vec2(16.0 + k as f32 * 5.0, 0.0),
                    4.0 - k as f32,
                    alpha(pal([19, 10, 9][k]), 0.7 - 0.2 * k as f32),
                );
            }
            atlas.draw_big(MATE_ID, to, std::f32::consts::PI, 2.0, WHITE);
            if s.met > 0.0 {
                for k in 0..3 {
                    ring(
                        to,
                        14.0 + (1.0 - s.met) * (40.0 + 14.0 * k as f32),
                        alpha(pal(10), s.met),
                    );
                }
            }
            text_c(&pilot_tag(p.name), to.x, b.y + b.h - 6.0, 8, pal(10));
        } else if d.wire.found.len() > 1 {
            for (h, q) in self.sala_hits() {
                let Hit::Who(id) = h else { continue };
                let Some(f) = d.wire.found.iter().find(|f| f.id == id) else {
                    continue;
                };
                let mine = d.wire.want == id;
                button(q, &pilot_tag(f.name), if mine { pal(10) } else { pal(20) }, mine);
                if f.want == d.wire.me {
                    // quiere contigo
                    draw_rectangle(
                        q.x + 3.0,
                        q.y + 6.0,
                        3.0,
                        3.0,
                        if (t * 3.0).fract() < 0.5 { pal(12) } else { pal(13) },
                    );
                }
            }
        } else if alone {
            // aquí no hay a quién buscar: el robot ya está en su muelle, con el motor apagado
            atlas.draw_big(MATE_ID, to, std::f32::consts::PI, 2.0, Color::new(1.0, 1.0, 1.0, 0.8));
            text_c("ROBOT", to.x, b.y + b.h - 6.0, 8, alpha(pal(10), 0.8));
        } else {
            // un radar que da vueltas
            let c0 = vec2(to.x, b.y + 34.0);
            for k in 1..4 {
                ring(c0, k as f32 * 9.0, alpha(pal(9), 0.35));
            }
            let a0 = t * 2.4;
            for k in 0..14 {
                let q = c0 + Vec2::from_angle(a0 - k as f32 * 0.07) * 27.0;
                line(c0, q, 1.0, alpha(pal(10), 0.7 - k as f32 * 0.05));
            }
            for k in 0..3 {
                let seed = k as f32 * 2.1 + (t * 0.21 + k as f32 * 0.33).floor() * 1.7;
                let p = c0 + Vec2::from_angle(seed) * (9.0 + 7.0 * k as f32);
                let since = (a0 - seed).rem_euclid(TAU) / TAU;
                draw_rectangle(
                    p.x.floor(),
                    p.y.floor(),
                    2.0,
                    2.0,
                    alpha(pal(11), (1.0 - since).powi(3)),
                );
            }
            text_c(
                "BUSCANDO",
                to.x,
                b.y + b.h - 6.0,
                8,
                alpha(pal(10), 0.6 + 0.4 * (t * 4.0).sin()),
            );
        }

        // la línea entre los dos
        let (l0, l1) = (a.x + a.w + 4.0, b.x - 4.0);
        let y = (a.y + 34.0).round();
        let linked = peer.is_some();
        let n = ((l1 - l0) / 6.0) as i32;
        for k in 0..n {
            let u = k as f32 / n.max(1) as f32;
            let wave = if linked {
                ((u * 7.0 - t * 6.0).sin() * 3.0).round()
            } else {
                0.0
            };
            let lit = linked || ((t * 3.0 + u * 4.0).fract() < 0.25);
            let c = if u < 0.5 { pal(18) } else { pal(10) };
            draw_rectangle(
                l0 + k as f32 * 6.0,
                y + wave,
                3.0,
                1.0,
                alpha(c, if lit { 0.95 } else { 0.18 }),
            );
        }
        if linked {
            let ms = (d.wire.trip() * 1000.0).round().max(1.0);
            let c = match ms {
                m if m < 80.0 => pal(12),
                m if m < 180.0 => pal(10),
                _ => pal(8),
            };
            text_c(&format!("{ms:.0} MS"), (l0 + l1) * 0.5, y + 16.0, 8, c);
        }
        for (q, on, who) in [(a, s.ready, 18), (b, mate_ready, 10)] {
            if linked {
                let label = if on { "¡LISTO!" } else { "ESPERA" };
                text_c(
                    label,
                    q.x + q.w * 0.5,
                    q.y + q.h + 12.0,
                    8,
                    if on { pal(12) } else { alpha(pal(who), 0.6) },
                );
            }
        }
        if !linked {
            if let Some(code) = d.wire.code() {
                gl_use_material(&mats.text_ui);
                let w = txt.width("TU CÓDIGO", 8) + 8.0 + txt.width(&code, 8);
                let x = (cx - w * 0.5).round();
                txt.draw("TU CÓDIGO", x, a.y + a.h + 16.0, 8, pal(22));
                txt.draw(
                    &crate::idioma::settled(code),
                    x + txt.width("TU CÓDIGO", 8) + 8.0,
                    a.y + a.h + 16.0,
                    8,
                    pal(20),
                );
                gl_use_material(&mats.ui);
            }
        }
        for (h, q) in self.sala_hits() {
            match h {
                Hit::Back => button(q, "VOLVER", pal(21), false),
                Hit::Solo => {
                    let beat = alone && (t * 3.0).fract() < 0.6;
                    button(q, "CON UN ROBOT", if beat { pal(12) } else { pal(28) }, false);
                }
                Hit::Code => button(q, "CON CÓDIGO", pal(20), false),
                Hit::Ready => {
                    let beat = (t * 3.0).fract() < 0.6;
                    button(
                        q,
                        if s.ready { "ESPERANDO AL OTRO" } else { "¡VAMOS!" },
                        if s.ready || beat { pal(12) } else { pal(13) },
                        s.ready,
                    );
                }
                _ => {}
            }
        }
    }

    /// Qué está pasando, en una línea.
    fn sala_status(&self, s: &Sala, d: &Duo) -> (&'static str, Color) {
        let web = cfg!(target_arch = "wasm32");
        if d.wire.peer.is_some() {
            return ("LA LÍNEA ESTÁ ABIERTA", pal(12));
        }
        if d.wire.stranger && d.wire.found.is_empty() {
            return ("HAY ALGUIEN CON OTRA VERSIÓN DEL JUEGO: TIENEN QUE SER IGUALES", pal(8));
        }
        match d.wire.status() {
            Status::Opening => ("ABRIENDO LA LÍNEA", pal(21)),
            Status::Alone => ("AQUÍ VUELAS CON UN ROBOT. CON OTRA PERSONA, EN LAS APPS", pal(10)),
            Status::Unavailable if web => (
                "AQUÍ NO HAY LÍNEA: ABRE EL JUEGO DENTRO DE CLAUDE, CON TU CUENTA",
                pal(8),
            ),
            Status::Unavailable => ("NO PUDE ABRIR LA LÍNEA: CIERRA LA OTRA COPIA DEL JUEGO", pal(8)),
            Status::NoNet => ("NO HAY RED: CONÉCTATE A UN WIFI", pal(8)),
            Status::Denied => (
                "FALTA UN PERMISO: AJUSTES, PRIVACIDAD, RED LOCAL, PULSO TRAVESÍA",
                pal(8),
            ),
            Status::Open if d.wire.found.len() > 1 => ("TOCA CON QUIÉN QUIERES VOLAR", pal(10)),
            Status::Open if web => ("ABRE ESTE MISMO ENLACE EN EL OTRO APARATO Y ENTRA AQUÍ", pal(21)),
            Status::Open if s.alone > 16.0 => (
                "¿NO SE VEN? DÍCTENSE EL CÓDIGO. EN REDES DE INVITADOS NO SE PUEDE",
                pal(10),
            ),
            Status::Open => ("QUE EL OTRO ABRA ESTA MISMA PANTALLA, EN EL MISMO WIFI", pal(21)),
        }
    }
}
