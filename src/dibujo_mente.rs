//! Dibujo de lo que el Corazón sabe: tu silueta futura, sus lecturas, su voz y los cruces del
//! linaje.

use crate::dibujo::{dashed, line, ring};
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use crate::linaje::Genome;
use crate::mente::*;
use crate::naves::*;
use crate::zonas::Zone;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Parte un texto en renglones que quepan en `w`.
pub fn wrap(txt: &Txt, s: &str, w: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in tr(s).split(' ') {
        match out.last_mut() {
            Some(l) if txt.width(&settled(format!("{l} {word}")), 8) <= w => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out.into_iter().map(settled).collect()
}

/// Pone el avance de acople de cada nivel según el tiempo: la nave se arma ante tus ojos.
fn assemble(m: &mut Module, depth: u32, t: f32) {
    for (i, c) in m.children.iter_mut().enumerate() {
        c.dock = ((t - depth as f32 * 0.32 - i as f32 * 0.05) / 0.7).clamp(-1.0, 1.0);
        assemble(c, depth + 1, t);
    }
}

/// Aumento con el que cabe una nave en la pantalla del linaje (entero: así no se deforma).
fn zoom_of(root: &Module) -> f32 {
    if root.reach(Vec2::ZERO, 0.0) <= 37.0 {
        2.0
    } else {
        1.0
    }
}

/// Una nave de cerca, al doble de tamaño si cabe.
fn draw_ship(atlas: &Atlas, root: &Module, theme: Theme, at: Vec2, ang: f32, t: f32) {
    let m = Mat4::from_translation(vec3(at.x.floor(), at.y.floor(), 0.0))
        * Mat4::from_scale(vec3(zoom_of(root), zoom_of(root), 1.0));
    unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
    let look = Look {
        theme,
        mode: Paint::Normal,
        shadow: BLACK,
        time: t,
        fade: 1.0,
    };
    atlas.begin();
    root.draw_struts(atlas, Vec2::ZERO, ang, &look.beam());
    root.draw(atlas, Vec2::ZERO, ang, &look);
    atlas.end();
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

impl Game {
    /// Las lecturas y tu silueta: dónde cree el Corazón que vas a estar.
    pub fn draw_reads(&self, atlas: &Atlas) {
        let t = self.time;
        let m = &self.run.mind;
        if !self.alive || self.mode != Mode::Play {
            return;
        }
        let always = self.show_ghost > 0.0 || (self.run.zone == Zone::Heart && self.stage == Stage::Boss);
        if always {
            if let Some(q) = m.foresee(HORIZON) {
                let k = 0.25 + 0.12 * (t * 7.0).sin();
                atlas.draw(self.run.form.hull(), q, self.heading(), Color::new(1.0, 0.25, 0.45, k));
                if q.distance(self.player) > 14.0 {
                    dashed(self.player, q, 3.0, t * 30.0, alpha(pal(26), 0.35));
                }
            }
        }
        for r in &m.reads {
            let k = (r.t / HORIZON).clamp(0.0, 1.0);
            let blink = (r.t * 14.0).fract() < 0.6;
            atlas.draw(
                self.run.form.hull(),
                r.pos,
                self.heading(),
                Color::new(1.0, 0.2, 0.35, 0.3 + 0.45 * k),
            );
            // mira que se cierra
            let rad = READ_R + 26.0 * (1.0 - k);
            for i in 0..4 {
                let a = PI * 0.25 + i as f32 * PI * 0.5 + (1.0 - k) * 2.0;
                let d = Vec2::from_angle(a);
                line(
                    r.pos + d * rad,
                    r.pos + d * (rad + 5.0),
                    1.0,
                    if blink { pal(29) } else { pal(26) },
                );
            }
            ring(r.pos, READ_R, alpha(pal(26), 0.35 + 0.5 * k));
            dashed(r.from, r.pos, 4.0, t * 40.0, alpha(pal(27), 0.5));
        }
    }

    pub fn mind_lights(&self, v: &mut Vec<Light>) {
        for r in &self.run.mind.reads {
            v.push(Light {
                pos: r.pos,
                z: 14.0,
                radius: 55.0,
                color: vec3(1.0, 0.2, 0.35),
                intensity: 0.5 + 1.3 * (r.t / HORIZON),
            });
        }
        for f in self.foes.iter().filter(|f| self.is_kin(f)) {
            v.push(Light {
                pos: f.ship.pos,
                z: 22.0,
                radius: 62.0,
                color: vec3(1.0, 0.35, 0.8),
                intensity: 0.8 + 0.25 * (self.time * 3.2).sin(),
            });
        }
    }

    /// La cresta del linaje: una marca por generación.
    pub fn draw_kin_marks(&self) {
        for f in self.foes.iter().filter(|f| self.is_kin(f)) {
            let Some(g) = self.run.lin.get(f.gene) else { continue };
            let n = g.gen.min(6);
            let p = f.ship.pos - vec2(0.0, f.ship.reach + 6.0);
            for k in 0..n {
                let x = p.x + (k as f32 - (n - 1) as f32 * 0.5) * 5.0;
                draw_triangle(
                    vec2(x - 2.0, p.y - 3.0),
                    vec2(x + 2.0, p.y - 3.0),
                    vec2(x, p.y + 1.0),
                    pal(29),
                );
            }
        }
    }

    /// Dónde va lo que está diciendo el Corazón, y en qué renglones.
    pub fn voice_box(&self, txt: &Txt, lx: f32) -> Option<(Rect, Vec<String>)> {
        // en medio de un reto entre dos se calla
        let v = self.run.mind.voice.as_ref().filter(|_| !self.duo_busy())?;
        let vw = self.screen.x;
        // entre dos, el panel del otro ocupa la derecha
        // y si vuelas otra nave, su placa ocupa la izquierda
        let side = if self.duo_on() { 90.0 + self.inset() } else { 17.0 };
        let left = match self.form_plate_w(txt) {
            w if w > 0.0 && !self.centered() => side.max(lx + w + 6.0),
            _ => side,
        };
        // centrado si cabe a gusto; si no (iPad), en el hueco que queda a la derecha
        let right = if vw - 2.0 * left < 210.0 { side } else { left };
        // mide lo que medirá el texto completo: no salta mientras se escribe
        let all = wrap(txt, &v.text, (vw - 26.0 - left - right).min(400.0));
        let w = all.iter().map(|l| txt.width(l, 8)).fold(0.0, f32::max) + 26.0;
        let h = all.len() as f32 * 10.0 + 6.0;
        // en los viajes y en los escenarios redondos no tapa el centro
        let y = if self.nest.zoom.is_some() {
            12.0
        } else if self.centered() {
            22.0
        } else {
            50.0
        };
        let x = ((vw + left - right - w) * 0.5).round();
        Some((Rect::new(x, y, w.round(), h), all))
    }

    /// La voz del Corazón y cuánto te lee. Se dibuja en la capa de interfaz.
    pub fn draw_voice(&self, txt: &Txt, mats: &Mats, lx: f32) {
        let vh = self.screen.y;
        let m = &self.run.mind;
        let text = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, 8, c);
            gl_use_material(&mats.ui);
        };
        if let (Some(v), Some((r, all))) = (&m.voice, self.voice_box(txt, lx)) {
            let shown = tr(&v.text).chars().count().min((v.t * 36.0) as usize);
            let a = ((v.life - v.t) / 0.4).clamp(0.0, 1.0);
            let (x, y, w, h) = (r.x, r.y, r.w, r.h);
            draw_rectangle(x, y, w, h, Color::new(0.10, 0.01, 0.06, 0.82 * a));
            draw_rectangle(x, y, w, 1.0, alpha(pal(26), a));
            draw_rectangle(x, y + h - 1.0, w, 1.0, alpha(pal(26), a));
            let beat = 1.0 + self.heart * 0.0;
            draw_icon(
                &iconos::HEART,
                vec2(x + 10.0, y + h * 0.5 + 0.5),
                beat,
                Ramp::Red,
                a * (0.65 + 0.35 * (self.time * 6.4).sin().max(0.0)),
            );
            let mut left = shown;
            for (i, l) in all.iter().enumerate() {
                let n = tr(l).chars().count();
                text(&typed(l, left), x + 20.0, y + 10.0 + i as f32 * 10.0, alpha(pal(29), a));
                left = left.saturating_sub(n + 1);
            }
        }
        // el medidor: cuánto de tu expediente tiene ya. Con el 100% y los sellos rotos, se abre
        // (si el consejo de abajo es tan largo que llega hasta aquí, espera a que se vaya)
        let clear = self.tip.as_ref().is_none_or(|(title, sub, _)| {
            let w = txt.width(title, 8).max(txt.width(sub, 8)) + 12.0;
            (self.screen.x - w) * 0.5 > lx + 20.0 + txt.width("TE LEE 100%", 8)
        }) && self.cine < 0.3;
        if m.samples > 260 && self.mode == Mode::Play && self.nest.zoom.is_none() && clear {
            let k = self.run.file.share();
            let y = vh - 9.0;
            let on = !m.reads.is_empty() && (self.time * 10.0).fract() < 0.5;
            draw_icon(
                &iconos::HEART,
                vec2(lx + 4.5, y - 2.5),
                1.0,
                Ramp::Red,
                if on { 1.0 } else { 0.75 },
            );
            let press = self.pressing();
            let c = if press && (self.time * 4.0).fract() < 0.5 {
                WHITE
            } else if k > 0.75 || press {
                pal(8)
            } else if k > 0.4 {
                pal(28)
            } else {
                pal(21)
            };
            // nunca dice 100 antes de tiempo: la última página se cierra al final
            let pct = if self.run.file.full() {
                100.0
            } else {
                (k * 100.0).floor().min(99.0)
            };
            let s = format!("TE LEE {pct:.0}%");
            text(&s, lx + 12.0, y, c);
            if press {
                // está apretando: una flecha hacia arriba
                let ax = (lx + 14.0 + txt.width(&s, 8)).round();
                for (i, w) in [1.0f32, 3.0, 5.0].into_iter().enumerate() {
                    draw_rectangle(ax + 2.0 - (w - 1.0) * 0.5, y - 6.0 + i as f32, w, 1.0, c);
                }
                draw_rectangle(ax + 1.0, y - 3.0, 3.0, 2.0, c);
            }
            if self.tip.is_none() {
                // los consejos largos llegan hasta ahí
                self.draw_file_pips((lx + 24.0 + txt.width("TE LEE 100%", 8)).round(), y - 5.0);
            }
        }
    }

    /// Al entrar al Corazón: el trozo de tu vuelo que se volvió melodía.
    pub fn draw_motif(&self) {
        let m = &self.run.motif;
        if m.len() < 2 || self.run.zone != Zone::Heart || self.stage != Stage::Intro && self.stage_t > 7.0 {
            return;
        }
        if !matches!(self.stage, Stage::Intro | Stage::Waves) {
            return;
        }
        let t = self.stage_t + if self.stage == Stage::Waves { 3.0 } else { 0.0 };
        let a = (t / 0.6).min((9.0 - t) / 1.0).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        let w = (vw * 0.42).round();
        let x0 = ((vw - w) * 0.5).round();
        let y0 = (vh * 0.72).round();
        for k in 0..5 {
            draw_rectangle(x0 - 8.0, y0 - k as f32 * 6.0, w + 16.0, 1.0, alpha(pal(23), 0.8 * a));
        }
        let n = m.len();
        let on = (t * 4.8) as usize % n;
        let at = |i: usize| vec2(x0 + w * i as f32 / (n - 1) as f32, y0 + 2.0 - m[i] as f32 * 3.0);
        let show = ((t - 0.4) * 9.0).max(0.0) as usize;
        for i in 0..n.min(show) {
            let p = at(i).floor();
            if i + 1 < n.min(show) {
                line(p, at(i + 1), 1.0, alpha(pal(26), 0.55 * a));
            }
            let c = if i == on { WHITE } else { pal(28) };
            draw_rectangle(p.x - 2.0, p.y - 1.0, 4.0, 3.0, alpha(c, a));
            draw_rectangle(p.x + 1.0, p.y - 8.0, 1.0, 8.0, alpha(c, a));
        }
    }

    /// Dos naves se cruzan y su cría se arma pieza por pieza.
    pub fn draw_birth(&self, atlas: &Atlas, txt: &Txt, mats: &Mats) {
        let Some(b) = &self.birth else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.pick_t;
        let cx = (vw * 0.5).round();
        let cy = (vh * 0.5).round();
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            let w = txt.width(s, size);
            txt.draw(s, (x - w * 0.5).round(), y, size, c);
            gl_use_material(&mats.ui);
        };
        draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.04, 0.0, 0.04, 0.55));
        let gen = b.child.gen;
        text_c(
            &format!("EL LINAJE · GENERACIÓN {gen}"),
            cx,
            (vh * 0.12).round(),
            16,
            pal(28),
        );
        text_c(
            "LAS DOS NAVES QUE MÁS TE COSTARON TIENEN DESCENDENCIA",
            cx,
            (vh * 0.12).round() + 12.0,
            8,
            pal(21),
        );
        let dx = (vw * 0.33).min(190.0);
        let side = |g: &Genome, x: f32, dir: f32| {
            draw_ship(atlas, &g.root, g.theme, vec2(x, cy), t * 0.35 * dir, self.time);
            let r = (g.root.reach(Vec2::ZERO, 0.0) * zoom_of(&g.root)).clamp(32.0, vh * 0.3);
            let y = cy + r + 12.0;
            text_c(&g.name, x, y, 8, pal(20));
            let s = match (g.hits, g.grazes) {
                (0, 0) => "TE PERSIGUIÓ".to_string(),
                (0, z) => format!("{z} ROCES"),
                (1, z) => format!("1 GOLPE · {z} ROCES"),
                (h, z) => format!("{h} GOLPES · {z} ROCES"),
            };
            text_c(&s, x, y + 10.0, 8, pal(if g.hits > 0 { 8 } else { 21 }));
        };
        side(&b.a, cx - dx, 1.0);
        side(&b.b, cx + dx, -1.0);
        // las piezas viajan de las madres a la cría
        let ra = (b.a.root.reach(Vec2::ZERO, 0.0) * zoom_of(&b.a.root)).clamp(32.0, dx - 50.0) + 6.0;
        for s in [-1.0f32, 1.0] {
            let from = vec2(cx + s * (dx - ra), cy);
            for k in 0..9 {
                let f = (t * 0.55 + k as f32 / 9.0).fract();
                let p = from.lerp(vec2(cx + s * 26.0, cy), f);
                let y = (f * TAU + k as f32 + t * 3.0).sin() * 9.0 * (1.0 - (f * 2.0 - 1.0).abs());
                let c = if s < 0.0 { b.a.theme.accent } else { b.b.theme.accent };
                draw_rectangle(p.x.floor(), (p.y + y).floor(), 2.0, 2.0, c);
                draw_rectangle(p.x.floor(), (p.y - y).floor(), 2.0, 2.0, alpha(c, 0.45));
            }
        }
        let mut child = b.child.root.clone();
        assemble(&mut child, 0, t - 0.5);
        for k in 0..3 {
            let r = 58.0 + k as f32 * 7.0 + (self.time * 3.0 + k as f32).sin() * 2.0;
            ring(vec2(cx, cy), r, alpha(pal(27), 0.35 - 0.1 * k as f32));
        }
        draw_ship(atlas, &child, b.child.theme, vec2(cx, cy), -t * 0.4, self.time);
        if t > 1.7 {
            let y = (cy + 58.0 + 26.0).min(vh - 34.0);
            let n = ((t - 1.7) * 22.0) as usize;
            let name = typed(&b.child.name, n);
            text_c(&name, cx, y, 16, pal(29));
            if t > 2.2 {
                let learned = b.child.wary > 0.3 && b.a.burned + b.b.burned > 0;
                let s = if learned {
                    "APRENDIÓ A ESQUIVAR LAS TRAMPAS"
                } else {
                    "LA VAS A VER EN EL PRÓXIMO ESCENARIO"
                };
                text_c(s, cx, y + 12.0, 8, pal(if learned { 10 } else { 21 }));
            }
        }
        if t > 1.4 && (self.time * 2.5).fract() < 0.65 {
            text_c(
                if self.pad.enabled {
                    "TOCA PARA SEGUIR"
                } else {
                    "CLIC PARA SEGUIR"
                },
                cx,
                vh - 10.0,
                8,
                pal(11),
            );
        }
    }
}
