//! Elegir con cuál de tus versiones sigues.
//!
//! Nueve franjas inclinadas, una por realidad: en cada una vuela su nave sobre su propio mundo. La
//! que está abierta dice cómo pelea, qué ventaja trae y cuál es su punto débil; tocarla otra vez es
//! seguir con ella. Cambiar es opcional: empieza abierta la que ya traes, hay un botón para dejarlo
//! así, y una estrella señala la que más te sirve en ese momento. Solo se pueden elegir las que ya
//! ganaste en su realidad (`encuentro.rs`): las demás se ven de lejos, con la pista de dónde están.

use crate::alterno::*;
use crate::criaturas::Pose;
use crate::dibujo::{disc, frame, line};
use crate::dibujo_mente::wrap;
use crate::eclipse::Dark;
use crate::flota::*;
use crate::gfx::*;
use crate::grieta::{Phase, World};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::zonas::Zone;
use macroquad::prelude::*;

/// Cuántas franjas.
const N: usize = FORMS.len();
/// Lo que tarda en cerrarse después de elegir.
const OUT: f32 = 0.42;
/// Lo que tarda en entrar cada franja, y cuánto le lleva la siguiente.
const DROP: f32 = 0.30;
const STEP: f32 = 0.035;

pub struct Hangar {
    t: f32,
    pub sel: usize,
    /// Qué tan abierta va cada franja.
    wide: [f32; N],
    /// La que más te sirve ahora mismo.
    best: usize,
    /// De dónde sale volando cada una: su lugar en la escuadra, en la pantalla.
    from: [Option<Vec2>; N],
    /// Segundos desde que elegiste.
    gone: Option<f32>,
    /// Se abrió porque acabas de rescatar a la legendaria.
    gift: bool,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Lo que mide de punta a punta, en unidades de su dibujo, y qué tanto se acerca: así todas llenan
/// parecido su franja, aunque unas sean mucho más grandes.
fn fit(f: Form) -> (f32, f32) {
    match f {
        Form::Own => (24.0, 1.0),
        Form::Night => (26.0, 0.96),
        Form::War => (30.0, 0.84),
        Form::Dino => (33.0, 0.80),
        Form::Throne => (31.0, 0.74),
        Form::Paper => (25.0, 0.98),
        Form::Light => (23.0, 0.96),
        Form::Minute => (27.0, 0.94),
        Form::Eclipse => (25.0, 0.98),
    }
}

/// Un cuadrilátero con el material que esté puesto. `o` y `size`: el rectángulo que va de 0 a 1.
fn sheet(q: [Vec2; 4], o: Vec2, size: Vec2, tex: &Texture2D) {
    let v = |p: Vec2| Vertex::new(p.x, p.y, 0.0, (p.x - o.x) / size.x, (p.y - o.y) / size.y, WHITE);
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.texture(Some(tex));
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(&[v(q[0]), v(q[1]), v(q[2]), v(q[3])], &[0, 1, 2, 0, 2, 3]);
}

fn slab(q: [Vec2; 4], c: Color) {
    draw_triangle(q[0], q[1], q[2], c);
    draw_triangle(q[0], q[2], q[3], c);
}

/// Dónde caen las orillas de las franjas a media altura, y cuánto se inclinan.
struct Rails {
    x: [f32; N + 1],
    lean: f32,
    high: f32,
}

impl Rails {
    fn new(screen: Vec2, wide: &[f32; N]) -> Rails {
        let lean = (screen.y * 0.16).round();
        let open = (screen.x * 0.5).clamp(188.0, 252.0);
        let shut = (screen.x - open) / (N - 1) as f32;
        let sum: f32 = wide.iter().sum::<f32>().max(0.01);
        let mut x = [0.0; N + 1];
        for i in 0..N {
            x[i + 1] = x[i] + shut + (open - shut) * wide[i] / sum;
        }
        // se reparte lo que falte o sobre mientras una se abre y otra se cierra
        let k = screen.x / x[N].max(1.0);
        x.iter_mut().for_each(|v| *v *= k);
        x[0] = -lean;
        x[N] = screen.x + lean;
        Rails {
            x,
            lean,
            high: screen.y,
        }
    }

    fn at(&self, i: usize, y: f32) -> f32 {
        self.x[i] + self.lean * (0.5 - y / self.high)
    }

    /// El centro de la franja `i` a la altura `y`, contando solo lo que se ve.
    fn mid(&self, i: usize, y: f32, vw: f32) -> f32 {
        (self.at(i, y).max(0.0) + self.at(i + 1, y).min(vw)) * 0.5
    }

    fn quad(&self, i: usize, y0: f32, y1: f32) -> [Vec2; 4] {
        [
            vec2(self.at(i, y0), y0),
            vec2(self.at(i + 1, y0), y0),
            vec2(self.at(i + 1, y1), y1),
            vec2(self.at(i, y1), y1),
        ]
    }
}

impl Game {
    // ───────────────────────── abrirlo y elegir ─────────────────────────

    /// ¿Se puede parar el mundo ahora mismo?
    pub fn hangar_ok(&self) -> bool {
        self.mode == Mode::Play
            && self.alive
            && !self.paused
            && self.cut <= 0.0
            && self.power.is_none()
            && self.stage != Stage::Clear
            && self.nest.zoom.is_none()
            && !self.nest.busy()
            && self.nest.breach <= 0.0
            && !self.titan_hush()
            && !self.debut()
            && !self.gazing()
            && !self.rescuing()
            && !self.fenix.rising()
            && !self.staging()
            // ni a media canción, ni mientras se levanta un definitivo
            && self.last_boss().is_none_or(|u| !u.scene())
            && self.heart().is_none_or(|h| h.called.as_ref().is_none_or(|c| !c.scene()))
            && self.held <= 0.0
            && !self.duo_busy()
            && !self.barred(crate::balanza::Guard::Ship)
            && !self.duo_fallen()
            && !matches!(self.rift.phase, Phase::Open | Phase::Close)
    }

    pub fn open_hangar(&mut self) {
        self.flota.due = false;
        let best = self.best_form() as usize;
        // empieza en la que traes: si no quieres cambiar, basta con un toque
        let gift = self.flota.found.take().filter(|f| self.has_form(*f));
        let sel = gift.unwrap_or(self.run.form) as usize;
        let gift = gift.is_some();
        let mut from = [None; N];
        for (f, p) in self.flota.seats.drain(..) {
            from[f as usize] = Some(p);
        }
        for p in from.iter_mut().flatten() {
            *p = self.to_view(*p);
        }
        from[self.run.form as usize] = Some(self.to_view(self.player));
        let mut wide = [0.0; N];
        wide[sel] = 1.0;
        self.hangar = Some(Hangar {
            t: 0.0,
            sel,
            wide,
            best,
            from,
            gone: None,
            gift,
        });
        self.mid_pick = true;
        self.pick = PickKind::Ship;
        self.pick_t = 0.0;
        self.mode = Mode::Pick;
        self.pad.drag_id = None;
        self.snd(Sfx::Portal);
        self.note("hangar");
    }

    /// La que más te sirve en este momento, según lo que tienes enfrente.
    pub fn best_form(&self) -> Form {
        let p = self.player;
        let v = self.missile_targets();
        let n = v.len() as f32;
        let boss = matches!(self.stage, Stage::Boss | Stage::Warning) as u8 as f32;
        let ahead = |q: &Vec2| rot(*q - p, -self.aim);
        let count = |f: &dyn Fn(&Vec2) -> bool| v.iter().filter(|q| f(q)).count() as f32;
        let near = count(&|q| q.distance(p) < 120.0);
        let around = count(&|q| {
            let d = ahead(q);
            d.x < 12.0 || d.y.abs() > d.x * 1.4
        });
        let rows = count(&|q| v.iter().any(|z| z != q && (ahead(z).y - ahead(q).y).abs() < 9.0));
        let big = self.foes.iter().filter(|f| f.ship.stats.count >= 10).count() as f32;
        let rain = self.ebullets.len() as f32 / 45.0;
        let hot = matches!(self.run.zone, Zone::Corona | Zone::Nova) as u8 as f32;
        let hurt = (self.hull <= 1) as u8 as f32;
        [
            (Form::Own, 0.62),
            (Form::Night, 0.34 + 0.10 * n * (1.0 - 0.6 * boss)),
            (Form::War, 0.32 + 0.90 * boss + 0.30 * big + 0.25 * hurt),
            (Form::Dino, 0.20 + 0.30 * near + 0.20 * rain),
            (Form::Throne, 0.22 + 0.30 * around),
            (Form::Paper, 0.26 + 0.90 * rain + 0.35 * hurt - 1.5 * hot),
            (Form::Light, 0.32 + 0.13 * rows + 0.42 * rain),
            (Form::Minute, 0.30 + 0.55 * boss + 0.30 * rain),
        ]
        .into_iter()
        .filter(|x| self.has_form(x.0))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(Form::Own, |x| x.0)
    }

    pub fn update_hangar(&mut self, dt: f32) {
        let Some(h) = &mut self.hangar else { return };
        h.t += dt;
        for (i, w) in h.wide.iter_mut().enumerate() {
            let goal = (i == h.sel) as u8 as f32;
            *w += (goal - *w) * (1.0 - (-14.0 * dt).exp());
        }
        let Some(g) = &mut h.gone else { return };
        *g += dt;
        if *g < OUT {
            return;
        }
        let f = FORMS[h.sel];
        let gift = h.gift;
        self.hangar = None;
        self.resume_play();
        self.swap_to(f);
        if gift && self.run.form == Form::Own {
            // te quedaste en la tuya: que sepa que la otra lo espera en el hangar
            let how = if self.pad.enabled {
                "EN LA PAUSA PUEDES ABRIR EL HANGAR CUANDO QUIERAS"
            } else {
                "CON LA TECLA V ABRES EL HANGAR CUANDO QUIERAS"
            };
            self.tip = Some(("TE ESPERA EN EL HANGAR".into(), how.into(), 7.0));
        }
    }

    /// Se ve la franja `i`.
    pub fn hangar_show(&mut self, i: usize) {
        let Some(h) = self.hangar.as_mut().filter(|h| h.gone.is_none()) else {
            return;
        };
        if h.sel != i {
            h.sel = i;
            self.snd(Sfx::Card);
        }
    }

    pub fn hangar_move(&mut self, d: i32) {
        if let Some(i) = self.hangar.as_ref().map(|h| h.sel as i32) {
            self.hangar_show((i + d).rem_euclid(N as i32) as usize);
        }
    }

    /// Te quedas con la que está abierta.
    pub fn hangar_take(&mut self) {
        // un poco de espera, para no elegir con el dedo que venía volando
        if self.pick_t < 0.6 {
            return;
        }
        let Some(h) = self.hangar.as_ref().filter(|h| h.gone.is_none()) else {
            return;
        };
        if !self.has_form(FORMS[h.sel]) {
            self.snd(Sfx::Deny);
            return;
        }
        if let Some(h) = &mut self.hangar {
            h.gone = Some(0.0);
        }
        self.snd(Sfx::Choose);
    }

    /// No cambiar: sigues como venías.
    pub fn hangar_skip(&mut self) {
        let me = self.run.form as usize;
        if self.pick_t < 0.35 {
            return;
        }
        if let Some(h) = self.hangar.as_mut().filter(|h| h.gone.is_none()) {
            h.sel = me;
            h.wide = std::array::from_fn(|i| (i == me) as u8 as f32);
            h.gone = Some(0.0);
            self.snd(Sfx::Choose);
        }
    }

    /// El botón de no cambiar, arriba a la derecha.
    fn skip_rect(&self) -> Rect {
        let w = if self.pad.enabled { 74.0 } else { 98.0 };
        Rect::new(self.screen.x - self.inset() - w - 4.0, 2.0, w, 16.0)
    }

    /// Con los números, o el piloto automático: la primera vez la abre; la segunda, se queda con ella.
    pub fn hangar_pick(&mut self, i: usize) {
        match self.hangar.as_ref().map(|h| h.sel) {
            Some(s) if s == i => self.hangar_take(),
            Some(_) if i < N => self.hangar_show(i),
            _ => {}
        }
    }

    /// Un toque: en una cerrada la abre; en la abierta, es esa.
    pub fn hangar_tap(&mut self, p: Vec2) {
        if self.pick_t < 0.35 {
            return;
        }
        let skip = self.skip_rect();
        if Rect::new(skip.x - 4.0, skip.y - 2.0, skip.w + 8.0, skip.h + 6.0).contains(p) {
            self.hangar_skip();
            return;
        }
        let Some(h) = &self.hangar else { return };
        let r = Rails::new(self.screen, &h.wide);
        let Some(i) = (0..N).find(|i| p.x >= r.at(*i, p.y) && p.x < r.at(i + 1, p.y)) else {
            return;
        };
        if i == h.sel {
            self.hangar_take();
        } else {
            self.hangar_show(i);
        }
    }

    // ───────────────────────── dibujarlo ─────────────────────────

    /// El mundo de cada una, llenando su franja.
    fn paint_world(&self, f: Form, q: [Vec2; 4], cx: f32, w: f32, mats: &Mats) {
        let size = vec2(w.max(260.0), self.screen.y);
        let o = vec2((cx - size.x * 0.5).round(), 0.0);
        let t = self.time + self.pick_t;
        let white = mats.beasts.white();
        if f == Form::Paper {
            let mut z = Pose::new(size, Vec2::ZERO, t);
            z.p[0].x = t * 34.0;
            mats.beasts.wear(&mats.beasts.paper, &z);
            sheet(q, o, size, white);
            gl_use_material(&mats.ui);
            return;
        }
        if f == Form::Eclipse {
            slab(q, Color::new(0.012, 0.006, 0.030, 1.0));
            for i in 0..40 {
                let k = i as f32;
                let p = vec2(cx + ((k * 0.618).fract() - 0.5) * w, ((k * 0.377).fract()) * size.y);
                let c = if (t * 0.7 + k * 0.31).fract() < 0.8 {
                    pal(21)
                } else {
                    WHITE
                };
                if p.x > q[3].x.max(q[0].x) && p.x < q[1].x.min(q[2].x) && p.y > q[0].y && p.y < q[2].y {
                    draw_rectangle(p.x.floor(), p.y.floor(), 1.0, 1.0, c);
                }
            }
            let mut z = Pose::new(size, vec2(size.x * 0.5, size.y * 0.42), t);
            let mine = self.has_form(f);
            z.p[0] = vec4(size.y * if mine { 0.15 } else { 0.21 }, 0.24, 0.5, 1.0);
            mats.beasts.wear(&mats.beasts.pit, &z);
            sheet(q, o, size, white);
            gl_use_material(&mats.ui);
            return;
        }
        let base = AltLook {
            id: GRID,
            front: Vec4::ZERO,
            mood: Vec4::ZERO,
            mood2: Vec4::ZERO,
            tint: Vec3::ONE,
            ambient: Vec3::splat(0.75),
        };
        let look = match f {
            Form::Own => self.zone_look(self.run.zone, base).unwrap_or(AltLook {
                id: crate::suelos::FIRST + 2.0,
                ..base
            }),
            Form::Night => AltLook {
                id: NIGHT,
                mood: vec4(0.0, 0.62, 0.0, 0.0),
                ambient: World::Night.ambient(),
                ..base
            },
            Form::War => AltLook {
                id: WAR,
                mood: vec4(
                    size.x * 0.62,
                    size.y * 0.34,
                    (t * 2.2).sin().max(0.0) * (t * 7.0).sin().abs(),
                    0.0,
                ),
                ambient: World::War.ambient(),
                ..base
            },
            Form::Dino => AltLook {
                id: DINO,
                ambient: World::Dino.ambient(),
                ..base
            },
            Form::Throne => AltLook {
                id: THRONE,
                ambient: World::Throne.ambient() * 1.25,
                ..base
            },
            Form::Minute => AltLook {
                id: STILL,
                ambient: World::Still.ambient(),
                ..base
            },
            _ => base,
        };
        let m = if look.id >= crate::suelos::FIRST {
            &mats.places[(look.id - crate::suelos::FIRST) as usize]
        } else {
            &mats.alt
        };
        m.set_texture("LightMap", white.clone());
        m.set_uniform("area", vec4(0.0, 0.0, size.x, size.y));
        m.set_uniform("time", t);
        m.set_uniform("nlights", 0.0f32);
        m.set_uniform("nboxes", 0.0f32);
        m.set_uniform("lit", 0.0f32);
        m.set_uniform("ambient", look.ambient);
        m.set_uniform("scroll", (t * 40.0).floor());
        m.set_uniform("lift", 0.0f32);
        m.set_uniform("bstyle", 0.0f32);
        m.set_uniform("heat", 0.0f32);
        m.set_uniform("tint", look.tint);
        m.set_uniform("alt", look.id);
        m.set_uniform("front", Vec4::ZERO);
        m.set_uniform("mood", look.mood);
        m.set_uniform("mood2", look.mood2);
        m.set_uniform("room", size);
        gl_use_material(m);
        sheet(q, o, size, white);
        gl_use_material(&mats.ui);
    }

    pub fn draw_hangar(&self, txt: &Txt, mats: &Mats) {
        let Some(h) = &self.hangar else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.time + self.pick_t;
        let touch = self.pad.enabled;
        let gone = h.gone.unwrap_or(0.0);
        // al elegir, la suya se come a las demás y luego se cierra como un párpado sobre tu nave
        let eat = ease(0.0, 0.20, gone);
        let shut = ease(0.17, OUT, gone);
        let me = self.to_view(self.player);
        let mut r = Rails::new(self.screen, &h.wide);
        for (i, x) in r.x.iter_mut().enumerate() {
            let goal = if i <= h.sel { -r.lean } else { vw + r.lean };
            *x += (goal - *x) * eat;
        }
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), size, c);
            gl_use_material(&mats.ui);
        };
        let shade = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            text(s, x + 1.0, y + 1.0, size, alpha(pal(25), c.a));
            text(s, x, y, size, c);
        };
        gl_use_material(&mats.ui);
        draw_rectangle(
            0.0,
            0.0,
            vw,
            vh,
            Color::new(0.03, 0.02, 0.07, 0.8 * ease(0.0, 0.2, h.t) * (1.0 - shut)),
        );
        let (top, low) = (me.y * shut, vh + (me.y - vh) * shut);
        // cada franja entra por su lado: una de arriba, otra de abajo
        let drop = |i: usize| {
            let k = ease(0.0, DROP, h.t - STEP * i as f32);
            if i % 2 == 0 {
                (top - vh * (1.0 - k), low - vh * (1.0 - k))
            } else {
                (top + vh * (1.0 - k), low + vh * (1.0 - k))
            }
        };
        for (i, f) in FORMS.into_iter().enumerate() {
            let (y0, y1) = drop(i);
            let (a, z) = (r.x[i], r.x[i + 1]);
            if z - a < 1.0 || y1 <= 0.0 || y0 >= vh || y1 - y0 < 1.0 {
                continue;
            }
            let q = r.quad(i, y0, y1);
            self.paint_world(f, q, r.mid(i, vh * 0.5, vw), z - a, mats);
            // las cerradas, en penumbra
            let dim = 0.46 * (1.0 - h.wide[i]) * (1.0 - eat);
            if dim > 0.01 {
                slab(q, Color::new(0.03, 0.02, 0.08, dim));
            }
        }
        // las rayas entre una y otra
        for i in 0..N {
            let (y0, y1) = drop(i);
            for (j, c) in [(i, i.wrapping_sub(1)), (i + 1, i)] {
                if j == 0 || j == N || r.x[j] < -r.lean + 1.0 || r.x[j] > vw + r.lean - 1.0 {
                    continue;
                }
                let on = i == h.sel || c == h.sel;
                let col = if on { FORMS[h.sel].coat() } else { pal(25) };
                let (a, z) = (vec2(r.at(j, y0), y0), vec2(r.at(j, y1), y1));
                line(a, z, if on { 4.0 } else { 3.0 }, pal(25));
                line(a, z, if on { 2.0 } else { 1.0 }, if on { col } else { pal(23) });
            }
        }
        let see = (1.0 - ease(0.0, 0.12, gone)) * ease(0.30, 0.55, h.t);
        // ── lo que dice la abierta ──
        let i = h.sel;
        let f = FORMS[i];
        let coat = f.coat();
        let open = ease(0.55, 0.95, h.wide[i]) * see;
        let near = self.inset() * 0.5;
        let edge = |y: f32| r.at(i, y).max(near) + 9.0;
        // lo más angosto que llega a ser la franja, contando lo que se inclina el texto
        let full = Rails::new(self.screen, &std::array::from_fn(|k| (k == i) as u8 as f32));
        let room = full.at(i + 1, vh * 0.8).min(vw - near) - full.at(i, vh * 0.8).max(near) - 18.0;
        let c = |c: Color, k: f32| alpha(c, open * k);
        // primero se parte todo en renglones, para saber cuánto ocupa
        let mut rows: Vec<(String, f32, bool, Color)> = Vec::new();
        let mine = self.has_form(f);
        // de las que no conoces ni la historia se sabe
        let known = self.knows(f) || self.form_lost(f) || f == Form::Eclipse;
        for l in wrap(txt, f.tale(), room).into_iter().filter(|_| known) {
            rows.push((l, 0.0, false, pal(21)));
        }
        let says = match (mine, self.run.dark) {
            (true, _) => vec![
                (f.gun(), WHITE),
                (f.perk(), pal(12)),
                (f.flaw(), pal(29)),
                (f.pulse(), pal(18)),
            ],
            _ if self.form_lost(f) => vec![("SU REALIDAD SE APAGÓ", pal(29)), ("YA NO HAY A QUIÉN LLAMAR", pal(21))],
            (_, Dark::Taken) => vec![
                ("EL CORAZÓN SE LA QUEDÓ", pal(29)),
                ("DIJO QUE ERA SUFICIENTE", pal(21)),
            ],
            _ if !known => vec![
                ("TODAVÍA NO CONOCES SU REALIDAD", WHITE),
                ("CRUZA GRIETAS: EN ALGUNA VUELA ELLA", pal(12)),
            ],
            _ => vec![(f.find()[0], WHITE), (f.find()[1], pal(12))],
        };
        for (s, col) in says.into_iter().filter(|x| !x.0.is_empty()) {
            for (n, l) in wrap(txt, s, room - 8.0).into_iter().enumerate() {
                rows.push((l, 8.0, n == 0, col));
            }
        }
        let good = settled(format!("{} {}", &*tr("BUENA PARA:"), &*tr(f.good())));
        for l in wrap(txt, &good, room).into_iter().filter(|_| mine) {
            rows.push((l, 0.0, false, pal(18)));
        }
        let tall = 34.0 + 9.0 * rows.len() as f32;
        let y0 = (vh - 22.0 - tall).min(vh * 0.56).round();
        if open > 0.01 {
            let mut q = r.quad(i, y0, vh);
            for (p, d) in q.iter_mut().zip([2.0, -2.0, -2.0, 2.0]) {
                p.x = (p.x + d).clamp(-1.0, vw + 1.0);
            }
            slab(q, Color::new(0.04, 0.03, 0.09, 0.80 * open));
            let mut y = y0 + 15.0;
            let name = if known { f.name() } else { "???" };
            shade(name, edge(y), y, 16, c(coat, 1.0));
            y += 10.0;
            if f == Form::Eclipse {
                let gold = if (t * 1.3).fract() < 0.12 { WHITE } else { pal(10) };
                let x = edge(y) + txt.width(f.name(), 16) + 8.0;
                shade("LEGENDARIA", x, y - 10.0, 8, c(gold, 1.0));
            }
            text(
                if known { f.world() } else { "REALIDAD ???" },
                edge(y),
                y,
                8,
                c(pal(20), 1.0),
            );
            y += 9.0;
            for (l, off, dot, col) in &rows {
                if *dot {
                    draw_rectangle(edge(y).round(), y.round() - 5.0, 4.0, 4.0, c(*col, 1.0));
                }
                text(l, edge(y) + off, y, 8, c(*col, 1.0));
                y += 9.0;
            }
            // el botón
            let here = f == self.run.form;
            let by = vh - 19.0;
            let bx = edge(by + 8.0);
            let beat = h.t > 0.6 && (t * 2.2).fract() < 0.62;
            let col = match (mine, beat) {
                (false, _) => pal(22),
                (_, true) => WHITE,
                _ => coat,
            };
            draw_rectangle(bx.round(), by, room, 15.0, c(Color::new(0.09, 0.07, 0.16, 1.0), 0.96));
            frame(bx.round(), by, room.round(), 15.0, 1.0, c(col, 1.0));
            let s = match (here, touch) {
                _ if !mine => "TODAVÍA NO ES TUYA",
                (true, true) => "TOCA PARA SEGUIR EN ESTA",
                (false, true) => "TOCA PARA SEGUIR CON ELLA",
                (true, false) => "ENTER: SEGUIR EN ESTA",
                (false, false) => "ENTER: SEGUIR CON ELLA",
            };
            text(s, bx + (room - txt.width(s, 8)) * 0.5, by + 10.0, 8, c(col, 1.0));
        }
        // ── y las naves, encima de las orillas ──
        for (i, f) in FORMS.into_iter().enumerate() {
            let k = ease(0.08 + STEP * i as f32, 0.50 + STEP * i as f32, h.t);
            let w = h.wide[i];
            let (span, near) = fit(f);
            // la abierta llena el hueco que le deja el texto
            let shy = vh * 0.42;
            let width = (r.at(i + 1, shy).min(vw) - r.at(i, shy).max(0.0)).max(1.0);
            let small = (width / 27.0).clamp(0.9, 2.5) * near.max(0.80);
            let large = (vh / 52.0 * near).min(width / 37.0).min((y0 - 23.0) / span);
            let g = small + (large - small) * ease(0.2, 1.0, w);
            let mid = shy + ((22.0 + y0) * 0.5 - shy) * w;
            let y = mid + 2.0 * (t * 1.8 + i as f32 * 1.3).sin();
            // la abierta se corre un poco: a su izquierda van los números
            let slot = vec2(r.mid(i, y, vw) + 15.0 * w, y);
            let start = h.from[i].unwrap_or(vec2(slot.x, vh + 40.0));
            let mut at = start.lerp(slot, k);
            let mut g = f.size() + (g - f.size()) * k;
            let mut fade = 0.0;
            if i == h.sel {
                let u = ease(0.05, OUT, gone);
                at = at.lerp(me, u);
                g += (f.size() * 1.5 - g) * u;
            } else if gone > 0.0 {
                // las demás se despiden
                at.x += 2600.0 * gone * gone;
                fade = ease(0.05, 0.22, gone);
            }
            if fade >= 1.0 || h.from[i].is_none() && k <= 0.0 {
                continue;
            }
            let look = vec4(0.0, 0.0, 0.35 + 0.35 * w + 2.0 * gone, w * 0.6);
            let far = !self.has_form(f);
            let lost = if far { 0.40 + 0.10 * (t * 1.7).sin() } else { 0.0 };
            let state = vec4(ease(0.6, 1.0, w), fade.max(lost), 0.0, 1.0);
            // su sombra sobre el mundo de atrás
            if h.t > 0.4 && gone <= 0.0 && f != Form::Eclipse {
                paint_ship(
                    &mats.beasts,
                    f,
                    at + vec2(3.0, 5.0) * (0.5 + g * 0.35),
                    0.0,
                    g,
                    0.0,
                    vec4(0.0, 0.0, 0.0, 0.0),
                    vec4(state.x, 0.0, 3.0, 0.32),
                    t,
                );
            }
            paint_ship(
                &mats.beasts,
                f,
                at,
                0.0,
                g,
                0.25 * (t * 1.1 + i as f32).sin(),
                look,
                state,
                t + i as f32,
            );
            gl_use_material(&mats.ui);
        }
        if see < 0.01 {
            return;
        }
        // fuerza, alcance y tamaño: encima de todo, con su placa
        if open > 0.01 {
            let x = r.at(i, 40.0).max(near) + 7.0;
            draw_rectangle(x, 24.0, 86.0, 34.0, Color::new(0.04, 0.03, 0.09, 0.62 * open));
            for (k, (s, v)) in ["FUERZA", "ALCANCE", "TAMAÑO"].into_iter().zip(f.stats()).enumerate() {
                let y = 28.0 + 10.0 * k as f32;
                text(s, x + 4.0, y + 5.0, 8, c(WHITE, 0.95));
                for n in 0..5 {
                    let q = vec2((x + 53.0 + 6.0 * n as f32).round(), y);
                    // una grande es más fácil de alcanzar: en naranja
                    let full = if k == 2 && v >= 4 { pal(9) } else { coat };
                    let col = if n < v { full } else { pal(23) };
                    draw_rectangle(q.x, q.y, 5.0, 5.0, c(col, 1.0));
                }
            }
        }
        for (i, f) in FORMS.into_iter().enumerate() {
            let k = (1.0 - ease(0.10, 0.45, h.wide[i])) * see;
            if k > 0.02 {
                // el nombre de las cerradas, letra bajo letra
                let s: Vec<char> = if self.knows(f) || self.form_lost(f) {
                    tr(f.name()).chars().collect()
                } else {
                    "???".chars().collect()
                };
                let y = vh * 0.62;
                for (n, ch) in s.iter().enumerate() {
                    let l = settled(ch.to_string());
                    let y = y + 9.0 * n as f32;
                    let x = r.mid(i, y, vw) - txt.width(&l, 8) * 0.5;
                    shade(&l, x, y, 8, alpha(f.coat(), k));
                }
                if f == self.run.form {
                    let y = vh * 0.62 - 13.0;
                    let x = r.mid(i, y, vw).round();
                    draw_triangle(
                        vec2(x - 4.0, y - 3.0),
                        vec2(x + 4.0, y - 3.0),
                        vec2(x, y + 2.0),
                        alpha(WHITE, k),
                    );
                }
            }
            if i == h.best && !h.gift && (t * 2.0).fract() < 0.7 {
                // una estrella en la que más te sirve
                let y = 32.0 + 34.0 * ease(0.3, 0.9, h.wide[i]);
                let x = if i == h.sel {
                    r.at(i + 1, y).min(vw - self.inset()) - 16.0
                } else {
                    r.mid(i, y, vw)
                };
                star(vec2(x, y), 6.0, alpha(pal(10), see));
            }
        }
        // ── arriba ──
        draw_rectangle(0.0, 0.0, vw, 20.0, Color::new(0.04, 0.03, 0.09, 0.86 * see));
        draw_rectangle(0.0, 20.0, vw, 1.0, alpha(coat, see));
        let x = 8.0 + self.inset();
        let head = match h.gift {
            true if x + txt.width("YA ES TUYA. ¿TE VAS EN ELLA?", 16) < self.skip_rect().x - 6.0 => {
                "YA ES TUYA. ¿TE VAS EN ELLA?"
            }
            true => "YA ES TUYA",
            false => "¿CON CUÁL SIGUES?",
        };
        text(head, x, 15.0, 16, alpha(WHITE, see));
        let note = settled(if i == h.best {
            tr("LA QUE MÁS TE SIRVE AHORA").to_string()
        } else {
            format!("{} {}", &*tr("TE SIRVE MÁS:"), &*tr(FORMS[h.best].name()))
        });
        let note = note.as_str();
        let col = pal(10);
        let w = txt.width(note, 8);
        // cambiar es opcional
        let q = self.skip_rect();
        let over = !touch && q.contains(self.mouse);
        draw_rectangle(q.x, q.y, q.w, q.h, alpha(Color::new(0.10, 0.09, 0.18, 1.0), see));
        frame(q.x, q.y, q.w, q.h, 1.0, alpha(if over { WHITE } else { pal(20) }, see));
        let s = if touch { "NO CAMBIAR" } else { "ESC: NO CAMBIAR" };
        text(s, q.x + (q.w - txt.width(s, 8)) * 0.5, q.y + 11.0, 8, alpha(WHITE, see));
        if !h.gift && x + txt.width(head, 16) + 22.0 + w < q.x - 8.0 {
            let x = q.x - 8.0 - w;
            text(note, x, 13.0, 8, alpha(col, see));
            star(vec2(x - 9.0, 10.0), 5.0, alpha(col, see));
        }
    }
}

/// Una estrella de cinco puntas.
fn star(c: Vec2, r: f32, col: Color) {
    let p = |i: usize, r: f32| {
        c + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0) * r
    };
    disc(c, r + 3.0, alpha(pal(25), 0.7 * col.a));
    for i in 0..5 {
        draw_triangle(c, p(2 * i, r), p(2 * i + 1, r * 0.45), col);
        draw_triangle(c, p(2 * i, r), p((2 * i + 9) % 10, r * 0.45), col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// En cualquier pantalla, las siete franjas la cubren completa y la abierta es la más ancha.
    #[test]
    fn las_franjas_cubren_la_pantalla() {
        for screen in [
            vec2(393.0, 273.0),
            vec2(480.0, 270.0),
            vec2(639.0, 294.0),
            vec2(700.0, 300.0),
        ] {
            for sel in 0..N {
                let mut wide = [0.0; N];
                wide[sel] = 1.0;
                let r = Rails::new(screen, &wide);
                for y in [0.0, screen.y * 0.5, screen.y] {
                    assert!(r.at(0, y) <= 0.0 && r.at(N, y) >= screen.x);
                    assert!((0..N).all(|i| r.at(i + 1, y) > r.at(i, y) + 20.0), "{screen} {sel}");
                }
                let w = |i: usize| r.x[i + 1].min(screen.x) - r.x[i].max(0.0);
                assert!((0..N).all(|i| i == sel || w(i) < w(sel) * 0.5), "{screen} {sel}");
                // cabe lo que dice: unas 26 letras por renglón
                assert!(w(sel) > 165.0, "{screen} {sel} {}", w(sel));
            }
        }
    }
}
