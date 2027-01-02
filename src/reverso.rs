//! El espejo y tu reverso.
//!
//! Baja un vidrio y del otro lado estás tú, haciendo lo mismo que tú. Hasta que deja de copiarte.
//!
//! El reverso lleva tus mismas tarjetas, vuela con tus propios movimientos, esquiva, te regresa
//! las balas, tiene su propio Pulso y suelta tu definitiva. Cada vida aprende a resistir el arma
//! con la que lo venciste en la anterior, y si llevabas el Fénix, él también renace. Su aguante se
//! mide en segundos de tu propio fuego, así que ninguna ventaja lo vuelve un paseo.

use crate::armas::{Tool, ALL_TOOLS, TOOLS};
use crate::copia::Copia;
use crate::corazon::{Corazon, Ripple, Step};
use crate::criaturas::Pose;
use crate::definitivas::Ult;
use crate::dibujo::{dashed, disc, line, ring};
use crate::eclipse::{Dark, Pit};
use crate::flaqueza::Blow;
use crate::flota::{paint_ship, Form, FORMS};
use crate::gfx::*;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::mejoras::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Píxeles por unidad de `nave.glsl`: poco más de tres veces tu nave.
const SIZE: f32 = 3.3;
/// Segundos de tu propio fuego que aguanta cada vida.
const LIFE: f32 = 11.5;
/// Lo menos que dura cada vida suya, por fuerte que pegues.
const LEAST: f32 = 12.5;
const LIVES: usize = 3;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ───────────────────────────── el espejo ─────────────────────────────

pub struct Mirror {
    pub x: f32,
    pos: Vec2,
    vel: Vec2,
    size: f32,
    /// De ti (0) a tu reverso (1).
    turn: f32,
    /// Golpes que lleva el vidrio: (dónde, semilla).
    cracks: Vec<(f32, f32)>,
    fall: f32,
    t: f32,
}

impl Mirror {
    pub fn rescale(&mut self, k: Vec2) {
        self.x *= k.x;
        self.pos *= k;
        for c in self.cracks.iter_mut() {
            c.0 *= k.y;
        }
    }
}

/// Cuándo embiste el vidrio.
const RAMS: [f32; 3] = [7.0, 7.9, 8.8];

impl Game {
    /// ¿El Corazón te quitó la oscura? Entonces tu reverso sale en ella.
    fn dark_stolen(&self) -> bool {
        self.run.dark == Dark::Taken && self.mate_soul().is_none()
    }

    /// La nave que trae tu reverso.
    pub fn foe_form(&self) -> Form {
        self.heart()
            .and_then(|h| h.rev.as_ref())
            .map_or(self.run.form, |r| r.form)
    }

    /// Cambiaste de nave en plena pelea: tu reverso hace lo mismo, un momento después.
    pub fn swap_heard(&mut self, f: Form) {
        let Some(crate::titanes::Titan::Heart(h)) = self.titan.as_deref_mut() else {
            return;
        };
        if let Some(r) = h.rev.as_mut().filter(|r| r.form != f && !r.stolen) {
            r.turn = Some((f, 1.5, true));
        }
    }

    pub fn start_mirror(&mut self, h: &mut Corazon) {
        let b = self.bounds;
        self.ebullets.clear();
        self.cam.goal = 1.36;
        self.cam.rate = 0.9;
        h.mirror = Some(Mirror {
            x: b.x * 0.5,
            pos: vec2(b.x - self.player.x, self.player.y),
            vel: Vec2::ZERO,
            size: 1.0,
            turn: 0.0,
            cracks: Vec::new(),
            fall: 0.0,
            t: 0.0,
        });
        self.snd(Sfx::Whoosh);
        self.note("espejo");
    }

    pub fn update_mirror(&mut self, h: &mut Corazon, dt: f32) {
        let Some(mut m) = h.mirror.take() else {
            h.go(Step::Duel);
            return;
        };
        let b = self.bounds;
        let st = h.st;
        m.t += dt;
        let mark = |x: f32| st >= x && st - dt < x;
        h.far += (1.0 - h.far) * (1.0 - (-2.0 * dt).exp());
        m.x = b.x * 0.5;
        m.fall = ease(0.0, 0.55, st);
        if mark(0.5) {
            self.snd(Sfx::Slam);
            self.shake = self.shake.max(8.0);
            self.push_wave(vec2(m.x, b.y), 2.2, 340.0);
            self.banner("EL ESPEJO", "MUÉVETE", Ramp::Steel);
        }
        // tú no lo puedes cruzar
        self.player.x = self.player.x.min(m.x - 12.0);
        let twin = vec2(2.0 * m.x - self.player.x, self.player.y);
        let own = ease(4.6, 5.4, st);
        if own <= 0.0 {
            m.pos = twin;
            m.vel = vec2(-self.pvel.x, self.pvel.y);
        }
        m.size = 1.0 + (SIZE - 1.0) * ease(1.2, 5.6, st);
        if mark(4.6) {
            self.run.mind.say("¿Y SI FUERAS TÚ EL QUE COPIA?");
            self.snd(Sfx::Dive);
            self.fx.glitch = 1.0;
        }
        if own > 0.0 {
            m.turn = ease(5.4, 6.5, st);
            // retrocede, toma vuelo y embiste
            let mut goal = b * vec2(0.76, 0.5);
            let mut grip = 3.4;
            for (i, at) in RAMS.into_iter().enumerate() {
                let hit = b.y * [0.36, 0.64, 0.5][i];
                if st > at - 0.45 && st < at {
                    let u = (st - at + 0.45) / 0.45;
                    goal = if u < 0.62 {
                        vec2(b.x * 0.86, hit)
                    } else {
                        vec2(m.x + 22.0, hit)
                    };
                    grip = if u < 0.62 { 11.0 } else { 26.0 };
                }
                if mark(at) {
                    m.cracks.push((m.pos.y, gen_range(0.0, 99.0)));
                    self.snd(if i < 2 { Sfx::ShieldBreak } else { Sfx::Nova });
                    self.shake = self.shake.max(9.0 + 4.0 * i as f32);
                    self.push_wave(vec2(m.x, m.pos.y), 2.4 + i as f32, 360.0);
                    self.parts
                        .burst(vec2(m.x, m.pos.y), Ramp::Steel, 40 + 50 * i, 230.0, 0.8);
                    self.fx.glitch = 1.0;
                }
            }
            m.pos += (goal - m.pos) * (1.0 - (-grip * dt).exp());
        }
        if st > RAMS[2] + 0.03 {
            self.break_glass(h, &m);
            return;
        }
        h.mirror = Some(m);
    }

    fn break_glass(&mut self, h: &mut Corazon, m: &Mirror) {
        let b = self.bounds;
        self.fx.slam();
        self.flash = 0.8;
        self.hitstop = 0.12;
        self.slowmo = self.slowmo.max(0.7);
        self.push_wave(vec2(m.x, m.pos.y), 5.0, 520.0);
        // el vidrio vuela en pedazos hacia ti, pero no corta
        for k in 0..120 {
            let q = vec2(m.x, b.y * (k as f32 + 0.5) / 120.0);
            let v = vec2(-gen_range(30.0, 320.0), gen_range(-120.0, 120.0));
            self.parts.spark(
                q,
                v,
                gen_range(0.6, 1.5),
                0.7,
                [Ramp::Steel, Ramp::Cyan][k % 2],
                1 + (k % 3 == 0) as u8,
                k % 4 == 0,
            );
        }
        // entre dos, el que sale del espejo no eres tú: es el otro
        let mate = self.mate_soul().cloned();
        let who = self.mate_name();
        let mut deck: Vec<Upgrade> = Vec::new();
        for u in mate.as_ref().map_or(&self.run.taken, |m| &m.deck) {
            let quiet = matches!(
                u,
                Upgrade::Magnet
                    | Upgrade::Greed
                    | Upgrade::Hull
                    | Upgrade::Phoenix
                    | Upgrade::Pact(..)
                    | Upgrade::Orbit
                    | Upgrade::Missiles
            );
            if !quiet && !deck.contains(u) {
                deck.push(*u);
            }
        }
        if deck.is_empty() {
            deck.push(Upgrade::SunLance);
        }
        let mut tape = mate
            .as_ref()
            .map_or_else(|| self.run.mind.tape.clone(), |m| m.tape.clone());
        if tape.len() < 60 {
            tape = (0..200)
                .map(|i| {
                    let a = i as f32 * 0.05;
                    vec2(0.25 + 0.1 * a.cos(), 0.5 + 0.3 * (a * 1.7).sin())
                })
                .collect();
        }
        let max = LIFE * self.run.arms.rate();
        let ult = mate
            .as_ref()
            .map_or(self.run.ult, |m| m.ult)
            .unwrap_or([Ult::Still, Ult::Army, Ult::Giant][gen_range(0, 3)]);
        let orbs = mate
            .as_ref()
            .map_or(self.run.orbit.min(4) as usize, |m| m.orbs as usize);
        let phoenix = mate
            .as_ref()
            .map_or(self.run.phoenix || self.run.taken.contains(&Upgrade::Phoenix), |m| {
                m.phoenix
            });
        h.go(Step::Duel);
        let stolen = self.dark_stolen();
        h.rev = Some(Box::new(Reverso {
            form: match &mate {
                Some(m) => m.form,
                None if stolen => Form::Eclipse,
                None => self.run.form,
            },
            turn: None,
            since: 9.0,
            pos: m.pos,
            vel: Vec2::ZERO,
            side: 1.0,
            face: PI,
            hp: max,
            max,
            gate: 0.1,
            life: 0,
            life_t: 0.0,
            hit: 0.0,
            stun: 0.0,
            act: Do::Enter,
            at: 0.0,
            plan: Vec::new(),
            nerve: 1.0,
            slip: 0.0,
            slip_t: 0.0,
            volley: (0, 1.4),
            seek_t: 3.0,
            bolt_t: 4.0,
            seekers: Vec::new(),
            orbs,
            spin: 0.0,
            back: Vec::new(),
            guides: Vec::new(),
            dash: 0.0,
            resist: None,
            took: [0.0; TOOLS],
            copy: None,
            ult,
            tape,
            k: 0.0,
            open: 0.0,
            charge: 0.0,
            fade: 0.0,
            phoenix,
            flame: 0.0,
            burst: (0, 0.0),
            rings: (0, 0.0),
            deck,
            played: 0,
            told: Vec::new(),
            stolen,
            pit: None,
        }));
        if stolen {
            self.banner("TU REVERSO", "ME QUEDÉ CON TU NAVE. MÍRALA BIEN.", Ramp::Red);
        } else if mate.is_some() {
            self.banner(
                format!("EL REVERSO DE {who}"),
                "SUS TARJETAS. SU VUELO. SU DEFINITIVA.",
                Ramp::Red,
            );
        } else {
            self.banner("TU REVERSO", "TUS TARJETAS. TU VUELO. TU DEFINITIVA.", Ramp::Red);
        }
        self.drop_pickup(
            vec2(b.x * 0.42, b.y * 0.5),
            if self.hull < self.hull_max {
                Boost::Repair
            } else {
                Boost::random()
            },
        );
        self.note(&format!("reverso vida {max:.0}"));
    }

    /// Tus balas se estrellan contra el vidrio.
    pub fn glass_hit(&mut self, h: &mut Corazon, p: Vec2) -> bool {
        let Some(m) = &h.mirror else { return false };
        if p.x < m.x - 3.0 {
            return false;
        }
        self.parts.burst(vec2(m.x, p.y), Ramp::Steel, 3, 80.0, 0.25);
        true
    }

    pub fn draw_mirror(&self, m: &Mirror, mats: &Mats) {
        let b = self.bounds;
        let t = self.time;
        let h = b.y * m.fall;
        let x = m.x.floor();
        // el otro lado: más frío, con brillos que resbalan
        draw_rectangle(x, 0.0, b.x - x + 8.0, h, Color::new(0.10, 0.20, 0.34, 0.26));
        for i in 0..5 {
            let u = (i as f32 * 0.23 + t * 0.018).fract();
            let x0 = x + u * (b.x - x + 160.0) - 90.0;
            let w = 9.0 + 9.0 * (i % 3) as f32;
            let (a, c) = (vec2(x0 + 90.0, 0.0), vec2(x0 + 90.0 + w, 0.0));
            let (d, e) = (vec2(x0 - 30.0, h), vec2(x0 - 30.0 + w, h));
            let clip = |q: Vec2| vec2(q.x.max(x), q.y);
            let k = Color::new(0.75, 0.95, 1.0, 0.07);
            draw_triangle(clip(a), clip(c), clip(d), k);
            draw_triangle(clip(c), clip(e), clip(d), k);
        }
        // tus balas, del otro lado
        for bl in &self.bullets {
            let q = vec2(2.0 * m.x - bl.pos.x, bl.pos.y);
            if q.x > x && m.turn <= 0.0 {
                let d = dir_or(vec2(-bl.vel.x, bl.vel.y), Vec2::NEG_X);
                line(q - d * 6.0, q, 1.0, pal(18));
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 1.0, WHITE);
            }
        }
        // el reflejo: primero eres tú; luego se deshace y se vuelve a armar al revés
        let g = m.size;
        let bank = (m.vel.y * 0.004).clamp(-0.4, 0.4);
        // (si te quitó la oscura, lo que sale del vidrio es ella)
        let mine = self.run.form;
        let his = if self.dark_stolen() {
            (Form::Eclipse, 0.0)
        } else {
            (mine, 2.0)
        };
        for (f, paint, fade) in [(mine, 0.0, m.turn * 1.9), (his.0, his.1, 1.9 - m.turn * 1.9)] {
            if fade >= 1.05 {
                continue;
            }
            let look = vec4(0.0, 0.0, 0.3 + 0.7 * m.turn, m.turn);
            let state = vec4(m.turn, fade.max(0.0), paint, 1.0);
            paint_ship(&mats.beasts, f, m.pos, PI - bank, g * f.size(), bank, look, state, t);
        }
        // el canto del vidrio
        draw_rectangle(x - 2.0, 0.0, 5.0, h, pal(25));
        draw_rectangle(x - 1.0, 0.0, 3.0, h, pal(17));
        draw_rectangle(x, 0.0, 1.0, h, WHITE);
        let s = (t * 90.0).rem_euclid(b.y + 60.0) - 30.0;
        draw_rectangle(x - 1.0, s.min(h), 3.0, 22.0f32.min((h - s).max(0.0)), WHITE);
        for (y, seed) in &m.cracks {
            draw_crack(vec2(m.x, *y), *seed, 1.0 + 0.35 * m.cracks.len() as f32);
        }
    }
}

/// Una estrella de grietas, siempre igual para la misma semilla.
fn draw_crack(c: Vec2, seed: f32, k: f32) {
    let rnd = |i: f32| ((seed * 12.9 + i * 78.23).sin() * 43758.547).fract().abs();
    for i in 0..11 {
        let a0 = i as f32 / 11.0 * TAU + rnd(i as f32) * 0.5;
        let mut p = c;
        let mut a = a0;
        let mut prev_side = c;
        for j in 0..4 {
            let l = (13.0 + 26.0 * rnd(i as f32 * 3.0 + j as f32)) * k;
            a += (rnd(i as f32 * 7.0 + j as f32 * 5.0) - 0.5) * 0.7;
            // sobre el vidrio visto de canto, las grietas corren más hacia arriba y abajo
            let q = p + Vec2::from_angle(a) * vec2(0.75, 1.0) * l;
            line(p + vec2(1.0, 1.0), q + vec2(1.0, 1.0), 1.0, alpha(pal(25), 0.8));
            line(
                p,
                q,
                if j == 0 { 2.0 } else { 1.0 },
                alpha(WHITE, 0.95 - 0.18 * j as f32),
            );
            if j == 1 {
                let b = c + Vec2::from_angle(a0 + TAU / 11.0) * vec2(0.75, 1.0) * p.distance(c);
                line(p, b, 1.0, alpha(pal(19), 0.6));
                prev_side = b;
            }
            p = q;
        }
        let _ = prev_side;
    }
}

// ───────────────────────────── el reverso ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Enter,
    /// Se bate contigo: te apunta y esquiva.
    Duel,
    /// Vuela tu propio vuelo.
    Tape,
    /// Te regresa las balas.
    Rewind,
    /// Cruza la pantalla y sale por detrás de ti.
    Dash,
    /// Su Pulso: si sueltas el tuyo a tiempo, chocan.
    Pulse,
    Card,
    Reads,
    /// Tu definitiva.
    Power,
    /// El agujero negro de la oscura.
    Maw,
    Stun,
    /// Perdió una vida: se deshace y se vuelve a armar.
    Fall,
    /// Él también tiene Fénix.
    Rise,
    End,
}

struct Seeker {
    pos: Vec2,
    vel: Vec2,
    life: f32,
}

pub struct Reverso {
    /// En qué nave viene, a cuál va a cambiar (cuándo, y si es por copiarte) y cuánto hace que cambió.
    form: Form,
    turn: Option<(Form, f32, bool)>,
    since: f32,
    pub pos: Vec2,
    vel: Vec2,
    /// De qué lado está: 1 a la derecha, -1 detrás de ti.
    pub side: f32,
    face: f32,
    hp: f32,
    max: f32,
    /// Qué parte de su vida puede perder ahora mismo a daño completo.
    gate: f32,
    life: usize,
    life_t: f32,
    hit: f32,
    stun: f32,
    act: Do,
    at: f32,
    plan: Vec<Do>,
    /// Lo que le queda de reflejos para esquivar.
    nerve: f32,
    slip: f32,
    slip_t: f32,
    volley: (u32, f32),
    seek_t: f32,
    bolt_t: f32,
    seekers: Vec<Seeker>,
    orbs: usize,
    spin: f32,
    /// Tus balas, detenidas antes de regresar.
    back: Vec<(Vec2, Vec2)>,
    guides: Vec<(Vec2, Vec2)>,
    dash: f32,
    resist: Option<Tool>,
    took: [f32; TOOLS],
    copy: Option<Copia>,
    ult: Ult,
    tape: Vec<Vec2>,
    k: f32,
    open: f32,
    charge: f32,
    fade: f32,
    phoenix: bool,
    flame: f32,
    burst: (u32, f32),
    rings: (u32, f32),
    deck: Vec<Upgrade>,
    played: usize,
    told: Vec<Do>,
    /// La oscura que el Corazón te quitó: ahora la vuela él. Y su agujero negro.
    stolen: bool,
    pit: Option<Pit>,
}

impl Reverso {
    pub fn rescale(&mut self, k: Vec2) {
        self.pos *= k;
        self.dash *= k.y;
        for s in self.seekers.iter_mut() {
            s.pos *= k;
        }
        for s in self.back.iter_mut() {
            s.0 *= k;
        }
        for s in self.guides.iter_mut() {
            s.0 *= k;
            s.1 *= k;
        }
        if let Some(c) = &mut self.copy {
            c.rescale(k);
        }
        if let Some(c) = &mut self.pit {
            c.pos *= k;
        }
    }

    /// El Corazón acaba de quitarte la oscura en plena pelea: se la pasa a él.
    pub fn steal(&mut self) {
        self.stolen = true;
        self.turn = Some((Form::Eclipse, 1.0, false));
    }

    pub fn debug_end(&mut self) {
        self.hp = 0.0;
    }

    /// Para pruebas: el truco `i`.
    pub fn debug_next(&mut self, i: usize) {
        const ALL: [Do; 7] = [
            Do::Tape,
            Do::Rewind,
            Do::Dash,
            Do::Pulse,
            Do::Card,
            Do::Reads,
            Do::Power,
        ];
        self.go(ALL[i % ALL.len()]);
        self.hp = self.max;
        self.life_t = 0.0;
        self.copy = None;
    }

    /// Para pruebas: suelta la definitiva `i`.
    pub fn debug_power(&mut self, i: usize) {
        self.ult = crate::definitivas::ULTS[i % crate::definitivas::ULTS.len()];
        self.copy = None;
        self.hp = self.max;
        self.life_t = 0.0;
        self.go(Do::Power);
    }

    pub fn phase(&self) -> String {
        let u = self.copy.as_ref().map_or(String::new(), |c| format!("-{:?}", c.ult));
        format!("{:?}{u}", self.act)
    }

    pub fn dazed(&self) -> bool {
        self.stun > 0.0 || self.act == Do::End
    }

    /// ¿Se le puede pegar?
    fn solid(&self) -> bool {
        self.fade < 0.3 && !matches!(self.act, Do::Enter | Do::Fall | Do::Rise | Do::End)
    }

    pub fn bar(&self) -> (&'static str, Option<f32>, String) {
        let sub = if self.act == Do::Pulse {
            "¡SUELTA TU PULSO CONTRA EL SUYO!".to_string()
        } else if self.pit.as_ref().is_some_and(|k| k.open()) {
            "SE TRAGA TUS BALAS: CIÉRRALO CON TU PULSO".to_string()
        } else if self.stun > 0.0 {
            "ATURDIDO: ¡DALE!".to_string()
        } else if let Some(t) = self.resist {
            format!("RESISTE TU {}", t.name())
        } else if self.life >= LIVES {
            "RENACIÓ".to_string()
        } else {
            format!("VIDA {} DE {LIVES}", self.life + 1)
        };
        ("TU REVERSO", Some((self.hp / self.max.max(0.1)).clamp(0.0, 1.0)), sub)
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        if self.solid() {
            v.push(self.pos);
        }
        v.extend(self.seekers.iter().map(|s| s.pos));
    }

    fn orb(&self, i: usize) -> Vec2 {
        let a = self.spin + i as f32 * TAU / self.orbs.max(1) as f32;
        self.pos + Vec2::from_angle(a) * (41.0 + 5.0 * (self.spin * 1.3).sin())
    }

    pub fn touch(&self, p: Vec2) -> Option<Blow> {
        if self.seekers.iter().any(|s| s.pos.distance(p) < 3.0 + hitbox()) {
            return Some(Blow::Shot);
        }
        if !self.solid() {
            return None;
        }
        let d = Vec2::from_angle(self.face);
        let g = self.scale();
        let wide = 2.6 * self.bulk() * g;
        let body = seg_dist(p, self.pos - d * 5.0 * g, self.pos + d * 8.0 * g) < wide + hitbox();
        let orb = self.stun <= 0.0 && (0..self.orbs).any(|i| self.orb(i).distance(p) < 4.0 + hitbox());
        (body || orb).then_some(Blow::Crash)
    }

    fn scale(&self) -> f32 {
        SIZE * self.form.size() * self.copy.as_ref().map_or(1.0, |c| c.grow())
    }

    /// A él también le cuesta traer una grande: es más fácil de alcanzar.
    fn bulk(&self) -> f32 {
        (5.0 + self.form.hit()) / 7.0
    }

    pub fn lights(&self, v: &mut Vec<Light>) {
        let k = 1.0 - self.fade.clamp(0.0, 1.0);
        v.push(Light {
            pos: self.pos,
            z: 24.0,
            radius: 120.0 + 60.0 * self.charge,
            color: vec3(1.0, 0.18, 0.34),
            intensity: (0.8 + 1.2 * self.charge) * k,
        });
        if self.flame > 0.1 {
            v.push(Light {
                pos: self.pos,
                z: 30.0,
                radius: 190.0,
                color: vec3(1.0, 0.5, 0.15),
                intensity: 1.1 * self.flame,
            });
        }
    }

    pub fn risk(&self, p: Vec2, t: f32) -> f32 {
        let near = |d: f32, r: f32| (1.0 - (d - r) / 16.0).clamp(0.0, 1.0) * 6.0;
        let mut c = near((self.pos + self.vel * t).distance(p), 24.0);
        for s in &self.seekers {
            c += near((s.pos + s.vel * t).distance(p), 5.0);
        }
        for i in 0..self.orbs {
            c += near(self.orb(i).distance(p), 6.0);
        }
        for (a, z) in &self.guides {
            c += near(seg_dist(p, *a, *z), 5.0);
        }
        if self.act == Do::Dash && self.at < 1.5 {
            c += near((p.y - self.dash).abs(), 24.0);
        }
        if let Some(k) = &self.copy {
            c += k.risk(p, self.pos);
        }
        if let Some(k) = &self.pit {
            c += near(k.pos.distance(p), k.r() + 22.0);
        }
        c
    }

    pub fn wants_clash(&self, p: Vec2) -> bool {
        let pit = self.pit.as_ref().is_some_and(|k| k.open() && k.pos.distance(p) < 150.0);
        pit || self.act == Do::Pulse && self.at > 0.6 && self.pos.distance(p) < 160.0
    }

    fn go(&mut self, d: Do) {
        self.guides.clear();
        self.back.clear();
        self.act = d;
        self.at = 0.0;
    }

    /// Dónde va su cinta: tu vuelo, en espejo.
    fn place(&self, b: Vec2) -> Vec2 {
        let n = self.tape.len();
        let i = (self.k.max(0.0) as usize) % n;
        let j = (i + 1) % n;
        let p = self.tape[i].lerp(self.tape[j], self.k.fract());
        let x = if self.side > 0.0 {
            (1.0 - p.x).max(0.55)
        } else {
            p.x.min(0.45)
        };
        vec2(x, p.y) * b
    }
}

impl Game {
    pub fn update_reverso(&mut self, h: &mut Corazon, dt: f32) {
        let Some(mut r) = h.rev.take() else { return };
        let b = self.bounds;
        let p = self.player;
        let bs = self.bspeed();
        r.at += dt;
        r.life_t += dt;
        r.gate = (r.gate + dt / LEAST).min(0.14);
        r.hit -= dt;
        r.stun -= dt;
        r.spin += dt * (2.0 + 0.3 * r.life as f32);
        r.nerve = (r.nerve + dt * (0.24 + 0.05 * r.life as f32)).min(1.0);
        r.since += dt;
        self.reverso_turns(&mut r, dt);
        let at = r.at;
        let mark = |x: f32| at >= x && at - dt < x;
        let side = r.side;
        let home = b * vec2(0.5 + 0.28 * side, 0.5);
        let nose = |r: &Reverso| r.pos + Vec2::from_angle(r.face) * 9.0 * r.scale();
        let (mut top, mut grip) = (170.0, 5.0);
        let goal;
        let (mut open, mut charge) = (0.25, 0.0);
        let mut done = false;
        if r.hp <= 0.0 && r.solid() {
            self.reverso_falls(&mut r);
        }
        match r.act {
            Do::Enter => {
                goal = home;
                top = 240.0;
                done = at > 1.5;
            }
            Do::Duel => {
                open = 0.6;
                (goal, top, grip) = self.shadow_box(&mut r, home, dt);
                self.reverso_guns(&mut r, dt, 1.0);
                done = at > 3.3 - 0.35 * r.life.min(3) as f32;
            }
            Do::Tape => {
                if mark(0.02) {
                    r.k = gen_range(0, r.tape.len()) as f32;
                    self.say_first(&mut r, Do::Tape, "ASÍ VUELAS TÚ. MÍRATE.");
                }
                open = 0.6;
                r.k += dt * 15.0 * 1.45 * ease(0.0, 0.8, at);
                goal = r.place(b);
                (top, grip) = (420.0, 12.0);
                let gap = 0.19 - 0.015 * r.life.min(3) as f32;
                if at > 0.8 && (at / gap).floor() > ((at - dt) / gap).floor() {
                    // dispara igual que tú: derecho y sin parar
                    let d = Vec2::from_angle(r.face);
                    self.enemy_shot(nose(&r), d * 150.0 * bs, ShotKind::Needle);
                    self.snd(Sfx::Shoot);
                }
                if mark(2.6) || mark(4.2) {
                    self.cast_read();
                }
                done = at > 5.6;
            }
            Do::Rewind => {
                goal = home;
                if mark(0.02) {
                    self.say_first(&mut r, Do::Rewind, "TUS BALAS, DE REGRESO.");
                    self.snd(Sfx::Dive);
                    let q = r.pos;
                    let mut mine = std::mem::take(&mut self.bullets);
                    mine.sort_by(|x, y| x.pos.distance_squared(q).total_cmp(&y.pos.distance_squared(q)));
                    r.back = mine
                        .into_iter()
                        .take(30)
                        .map(|x| (x.pos, dir_or(-x.vel, Vec2::NEG_X)))
                        .collect();
                    // y otras vienen desde atrás de ti, como si las estuviera desdisparando
                    let x0 = if side > 0.0 { -8.0 } else { b.x + 8.0 };
                    let n = 5 + r.life.min(2);
                    r.guides = (0..n)
                        .map(|k| (vec2(x0, b.y * (k as f32 + 0.5) / n as f32), q))
                        .collect();
                }
                if at < 0.8 {
                    self.fx.hue = 0.5;
                    self.fx.trail = self.fx.trail.max(0.8);
                    self.fx.prism = self.fx.prism.max(3.0);
                }
                if mark(0.8) {
                    self.snd(Sfx::LanceFire);
                    for (q, d) in std::mem::take(&mut r.back) {
                        self.enemy_shot(q, d * 128.0 * bs, ShotKind::Needle);
                    }
                }
                for k in 0..3 {
                    if mark(0.95 + 0.22 * k as f32) {
                        for (a, z) in &r.guides {
                            let d = dir_or(*z - *a, Vec2::X);
                            self.enemy_shot(*a, d * 165.0 * bs, ShotKind::Needle);
                        }
                    }
                }
                if mark(1.6) {
                    r.guides.clear();
                }
                done = at > 3.0;
            }
            Do::Dash => {
                if at < 0.62 {
                    r.dash = p.y.clamp(26.0, b.y - 24.0);
                }
                if mark(0.02) {
                    self.snd(Sfx::Charge);
                }
                if at < 0.95 {
                    self.lanes.push((r.dash, 46.0));
                    goal = vec2(home.x + 40.0 * side, r.dash);
                    (top, grip) = (300.0, 9.0);
                    charge = at / 0.95;
                    open = 1.0;
                } else if at < 1.55 {
                    if mark(0.96) {
                        self.snd(Sfx::Whoosh);
                        self.shake = self.shake.max(9.0);
                        self.fx.rush = 0.7;
                        self.push_wave(r.pos, 2.4, 420.0);
                    }
                    open = 1.0;
                    charge = 1.0;
                    r.vel = vec2(-side * 1150.0, 0.0);
                    r.pos += r.vel * dt;
                    r.pos.y = r.dash;
                    self.fx.trail = self.fx.trail.max(0.75);
                    self.hazards.push(Hazard {
                        a: r.pos - vec2(0.0, 26.0),
                        b: r.pos + vec2(0.0, 26.0),
                        r: 8.0,
                        trap: Trap::Rock,
                        blow: Blow::Crash,
                        dmg: 3.0,
                    });
                    goal = r.pos;
                    top = 0.0;
                } else {
                    if mark(1.56) {
                        r.side = -side;
                        r.pos = vec2(if side > 0.0 { -70.0 } else { b.x + 70.0 }, b.y * 0.5);
                        r.vel = Vec2::ZERO;
                        r.face = if side > 0.0 { 0.0 } else { PI };
                        self.tip = Some((
                            if side > 0.0 {
                                "¡DETRÁS DE TI!"
                            } else {
                                "¡DE FRENTE OTRA VEZ!"
                            }
                            .into(),
                            "TU NAVE YA SE DIO LA VUELTA".into(),
                            2.6,
                        ));
                        self.snd(Sfx::Alarm);
                        self.say_first(&mut r, Do::Dash, "¿QUIÉN PERSIGUE A QUIÉN?");
                    }
                    goal = b * vec2(0.5 + 0.28 * r.side, 0.5);
                    (top, grip) = (260.0, 4.0);
                }
                done = at > 2.9;
            }
            Do::Pulse => {
                (goal, grip) = (vec2(home.x - 26.0 * side, p.y * 0.4 + b.y * 0.3), 3.0);
                top = 90.0;
                if mark(0.02) {
                    self.snd(Sfx::PulseReady);
                    self.say_first(&mut r, Do::Pulse, "YO TAMBIÉN TENGO UN PULSO.");
                }
                charge = ease(0.0, 1.5, at) * (1.0 - ease(1.9, 2.1, at));
                if at < 1.9 && gen_range(0.0, 1.0) < dt * 60.0 {
                    let a = rand_dir() * gen_range(50.0, 120.0);
                    self.parts.spark(r.pos + a, -a * 2.0, 0.5, 0.0, Ramp::Magenta, 1, true);
                }
                if mark(1.9) {
                    self.snd(Sfx::Pulse);
                    self.push_wave(r.pos, 3.0, 420.0);
                    self.shake = self.shake.max(8.0);
                    self.fx.neg = Some((r.pos, 0.0, 420.0));
                    // borra tus balas, como el tuyo borra las suyas
                    self.bullets.clear();
                    let a = (p - r.pos).to_angle();
                    for k in 0..(2 + r.life.min(2)) {
                        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                        h.ripples.push(Ripple {
                            c: r.pos,
                            r: 14.0 - 62.0 * k as f32,
                            v: 168.0 * bs.powf(0.6),
                            gap: a + s * 0.24,
                            half: 0.24,
                            hue: 2.0,
                        });
                    }
                }
                done = at > 3.3;
            }
            Do::Card => {
                (goal, top, grip) = self.shadow_box(&mut r, home, dt);
                if mark(0.3) {
                    let u = r.deck[r.played % r.deck.len()];
                    r.played += 1;
                    let q = r.pos;
                    self.float_text(q + vec2(0.0, -44.0), format!("TU {}", u.name()), Ramp::Red);
                    self.ring_fx(q, 90.0, 0.4, u.ramp());
                    self.snd(Sfx::Charge);
                    self.copycat(u, q, &mut r.burst, &mut r.rings);
                }
                done = at > 2.9;
            }
            Do::Reads => {
                (goal, top, grip) = self.shadow_box(&mut r, home, dt);
                self.reverso_guns(&mut r, dt, 0.6);
                for k in 0..3 {
                    if mark(0.2 + 0.75 * k as f32) {
                        self.cast_read();
                    }
                }
                if mark(0.1) {
                    self.say_first(&mut r, Do::Reads, "YA SÉ A DÓNDE VAS.");
                }
                done = at > 2.9;
            }
            Do::Power => {
                open = 1.0;
                charge = 1.0;
                if mark(0.02) {
                    r.copy = Some(self.copy_ult(r.ult, r.pos, side));
                }
                goal = vec2(home.x, home.y + b.y * 0.12 * (at * 0.9).sin());
                top = 110.0;
                done = at > 0.5 && r.copy.is_none();
            }
            Do::Maw => {
                (goal, top, grip) = self.shadow_box(&mut r, home, dt);
                open = 0.8;
                charge = ease(0.0, 0.7, at) * (1.0 - ease(0.8, 1.2, at));
                if mark(0.02) {
                    self.snd(Sfx::Charge);
                    let line = if r.stolen {
                        "ASÍ SE USA EL PODER CÓSMICO."
                    } else {
                        "YO TAMBIÉN TENGO PODERES CÓSMICOS."
                    };
                    self.say_first(&mut r, Do::Maw, line);
                }
                if mark(0.75) {
                    let q = vec2(
                        b.x * 0.5 + 14.0 * side,
                        (p.y * 0.5 + b.y * 0.25).clamp(50.0, b.y - 46.0),
                    );
                    r.pit = Some(Pit::new(q));
                    self.snd(Sfx::Dive);
                    self.push_wave(q, 3.0, 300.0);
                    self.shake = self.shake.max(8.0);
                }
                if at > 1.5 {
                    self.reverso_guns(&mut r, dt, 0.55);
                }
                if mark(5.4) {
                    if let Some(k) = &mut r.pit {
                        k.shut();
                    }
                }
                done = at > 6.4;
            }
            Do::Stun => {
                goal = vec2(home.x, r.pos.y + 10.0 * (at * 3.0).sin());
                (top, grip) = (40.0, 2.0);
                open = 0.0;
                if gen_range(0.0, 1.0) < dt * 34.0 {
                    self.parts.spark(
                        r.pos + rand_dir() * 18.0,
                        rand_dir() * 90.0,
                        0.5,
                        1.2,
                        Ramp::Cyan,
                        1,
                        true,
                    );
                }
                done = r.stun <= 0.0;
            }
            Do::Fall => {
                goal = home;
                top = 60.0;
                r.fade = if at < 1.1 {
                    ease(0.1, 0.9, at)
                } else {
                    1.0 - ease(1.5, 2.4, at)
                };
                if mark(1.3) {
                    r.pos = home;
                    self.snd(Sfx::Grow);
                    self.ring_fx(home, 130.0, 0.7, Ramp::Red);
                    let line = match (r.life, r.resist) {
                        (_, Some(Tool::Cannon)) => "TU CAÑÓN YA NO ME DUELE.",
                        (_, Some(Tool::Missile)) => "TUS MISILES YA NO ME DUELEN.",
                        (_, Some(Tool::Laser)) => "TU LÁSER YA NO ME DUELE.",
                        (_, Some(Tool::Bolt)) => "TUS RAYOS YA NO ME DUELEN.",
                        (_, Some(Tool::Drone)) => "TUS ESCOLTAS YA NO ME DUELEN.",
                        (_, Some(Tool::Power)) => "TU DEFINITIVA YA ME LA SÉ.",
                        _ => "OTRA VEZ.",
                    };
                    self.run.mind.say(line);
                }
                done = at > 2.5;
            }
            Do::Rise => {
                goal = b * vec2(0.5 + 0.2 * side, 0.45);
                top = 50.0;
                r.fade = if at < 1.4 {
                    ease(0.1, 0.8, at)
                } else {
                    1.0 - ease(1.4, 2.0, at)
                };
                r.flame = ease(1.3, 2.6, at);
                if mark(1.4) {
                    self.snd(Sfx::Cry);
                    self.flash = self.flash.max(0.4);
                    self.shake = self.shake.max(12.0);
                    self.push_wave(r.pos, 3.6, 420.0);
                    self.parts.burst(r.pos, Ramp::Fire, 110, 260.0, 1.2);
                    self.banner("ÉL TAMBIÉN RENACE", "LLEVABAS EL FÉNIX", Ramp::Fire);
                }
                done = at > 2.8;
            }
            Do::End => {
                goal = r.pos;
                top = 0.0;
                r.fade = ease(0.6, 2.4, at);
                if gen_range(0.0, 1.0) < dt * 16.0 {
                    let q = r.pos + rand_dir() * gen_range(0.0, 34.0);
                    self.boom(q, gen_range(4.0, 9.0), [Ramp::Red, Ramp::Magenta][gen_range(0, 2)]);
                }
                if at > 2.9 {
                    self.start_last(h);
                    return;
                }
            }
        }
        // ── moverse ──
        if top > 0.0 {
            let want = ((goal - r.pos) * 3.4).clamp_length_max(top);
            r.vel += (want - r.vel) * (1.0 - (-grip * dt).exp());
            r.pos += r.vel * dt;
        }
        r.pos.y = r.pos.y.clamp(18.0, b.y - 16.0);
        let look = if r.side > 0.0 { PI } else { 0.0 };
        r.face = angle_lerp(r.face, look, 1.0 - (-9.0 * dt).exp());
        r.open += (open - r.open) * (1.0 - (-7.0 * dt).exp());
        r.charge += (charge - r.charge) * (1.0 - (-9.0 * dt).exp());
        // tu nave siempre le da la cara
        let want = if r.side > 0.0 { 0.0 } else { PI };
        self.aim = angle_lerp(self.aim, want, 1.0 - (-8.0 * dt).exp());
        if (self.aim - want).abs() < 0.004 {
            self.aim = want;
        }
        // y si cambió de lado, te hace sitio
        let lim = if r.side > 0.0 { 0.40 } else { 0.60 } * b.x;
        let over = if r.side > 0.0 {
            p.x - b.x * 0.62
        } else {
            b.x * 0.38 - p.x
        };
        if over > 0.0 {
            let to = (lim - self.player.x).clamp(-150.0 * dt, 150.0 * dt);
            self.player.x += to;
        }
        self.reverso_extras(&mut r, dt);
        if let Some(mut k) = r.pit.take() {
            if !self.foe_pit(&mut k, dt) {
                r.pit = Some(k);
            }
        }
        let (mut bu, mut ri) = (r.burst, r.rings);
        self.card_bursts(&mut bu, &mut ri, r.pos, h.t, dt);
        (r.burst, r.rings) = (bu, ri);
        if done {
            self.reverso_next(&mut r);
        }
        h.rev = Some(r);
    }

    /// Pasa a otra de tus naves: porque tú cambiaste, o porque se acuerda de una que volaste antes.
    fn reverso_turns(&mut self, r: &mut Reverso, dt: f32) {
        let Some((f, left, mine)) = r.turn else { return };
        if left > dt || !(r.solid() || r.act == Do::Fall) {
            r.turn = Some((f, (left - dt).max(0.0), mine));
            return;
        }
        r.turn = None;
        if r.form == f {
            return;
        }
        r.form = f;
        r.since = 0.0;
        r.volley = (0, 0.9);
        let q = r.pos;
        self.parts.burst(q, Ramp::Red, 70, 220.0, 0.8);
        self.parts.burst(q, f.ramp(), 40, 180.0, 0.7);
        for i in 0..2 {
            self.ring_fx(q, 150.0 + 90.0 * i as f32, 0.5, Ramp::Red);
        }
        self.push_wave(q, 2.4, 360.0);
        self.shake = self.shake.max(6.0);
        self.fx.glitch = 0.7;
        self.snd(Sfx::Fusion);
        if mine {
            self.run.mind.say("YO TAMBIÉN TENGO ESA.");
        } else {
            self.banner(f.name(), "LA VOLASTE TÚ. AHORA LA VUELA ÉL.", Ramp::Red);
        }
        self.note(&format!("reverso en {f:?}"));
    }

    /// Lo dice una sola vez por pelea.
    fn say_first(&mut self, r: &mut Reverso, d: Do, line: &str) {
        if !r.told.contains(&d) {
            r.told.push(d);
            self.run.mind.say(line);
        }
    }

    /// Qué sigue: entre truco y truco, se bate.
    fn reverso_next(&mut self, r: &mut Reverso) {
        let was = r.act;
        if matches!(was, Do::Enter | Do::Fall | Do::Rise | Do::Stun) || was != Do::Duel {
            r.go(Do::Duel);
            return;
        }
        if r.plan.is_empty() {
            // se sacan por atrás
            let mut v = match r.life {
                0 => vec![Do::Dash, Do::Pulse, Do::Reads, Do::Card, Do::Tape],
                1 => vec![Do::Pulse, Do::Dash, Do::Card, Do::Power, Do::Rewind],
                2 => vec![Do::Card, Do::Dash, Do::Pulse, Do::Tape, Do::Rewind, Do::Power],
                _ => vec![Do::Pulse, Do::Rewind, Do::Dash, Do::Power],
            };
            // de la segunda vuelta en adelante, en cualquier orden
            if r.life_t > 30.0 {
                for i in (1..v.len()).rev() {
                    v.swap(i, gen_range(0, i + 1));
                }
            }
            if r.form == Form::Eclipse {
                // con la oscura, su truco es otro
                for d in v.iter_mut() {
                    if *d == Do::Rewind || (r.life == 0 && *d == Do::Tape) {
                        *d = Do::Maw;
                    }
                }
            }
            r.plan = v;
        }
        let d = r.plan.pop().unwrap_or(Do::Card);
        self.note(&format!("reverso {d:?}"));
        r.go(d);
    }

    /// Se pone a tu altura para pegarte y se quita de donde van tus balas.
    fn shadow_box(&mut self, r: &mut Reverso, home: Vec2, dt: f32) -> (Vec2, f32, f32) {
        let b = self.bounds;
        let aim = self.run.mind.foresee(0.45).unwrap_or(self.player);
        r.slip_t -= dt;
        if r.slip_t <= 0.0 {
            r.slip = 0.0;
        }
        if r.slip == 0.0 && r.nerve > 0.42 {
            // ¿viene algo derecho?
            let mut lean = 0.0;
            for bl in &self.bullets {
                let d = r.pos - bl.pos;
                if d.x * bl.vel.x > 0.0 && d.x.abs() < 120.0 && d.x.abs() > 20.0 {
                    let y = bl.pos.y + bl.vel.y * d.x / bl.vel.x;
                    let off = r.pos.y - y;
                    if off.abs() < 24.0 {
                        lean += if off >= 0.0 { 1.0 } else { -1.0 };
                    }
                }
            }
            if lean != 0.0 || self.bullets.iter().any(|x| x.big) {
                let mut s = if lean > 0.0 { 1.0 } else { -1.0 };
                // sin salirse por arriba ni por abajo
                if r.pos.y < b.y * 0.22 {
                    s = 1.0;
                } else if r.pos.y > b.y * 0.78 {
                    s = -1.0;
                }
                r.slip = s * gen_range(52.0, 84.0);
                r.slip_t = 0.42;
                r.nerve -= 0.42;
            }
        }
        let y = aim.y * 0.72 + b.y * 0.14 + r.slip;
        let x = home.x + 18.0 * (r.spin * 0.6).sin();
        if r.slip != 0.0 {
            (vec2(x, r.pos.y + r.slip), 250.0, 13.0)
        } else {
            (vec2(x, y), 150.0, 4.0)
        }
    }

    /// Sus armas son las tuyas: el mismo cañón, tus misiles, tus rayos.
    fn reverso_guns(&mut self, r: &mut Reverso, dt: f32, k: f32) {
        if !self.alive {
            return;
        }
        let bs = self.bspeed();
        let d0 = Vec2::from_angle(r.face);
        let nose = r.pos + d0 * 8.0 * SIZE;
        r.volley.1 -= dt * k;
        if r.volley.1 <= 0.0 {
            if r.volley.0 == 0 {
                r.volley.0 = 3;
            }
            r.volley.0 -= 1;
            // entre tiro y tiro, y entre ráfaga y ráfaga
            let (quick, rest) = match r.form {
                Form::Own => (0.13, 1.12),
                Form::Night => (0.24, 1.30),
                Form::War => (0.26, 1.20),
                Form::Dino => (0.10, 1.00),
                Form::Throne => (0.34, 1.35),
                Form::Paper => (0.20, 1.25),
                Form::Light => (0.30, 1.40),
                Form::Minute => (0.18, 1.15),
                Form::Eclipse => (0.16, 1.00),
            };
            r.volley.1 = if r.volley.0 > 0 {
                quick
            } else {
                rest - 0.12 * r.life.min(3) as f32
            };
            self.reverso_shoots(r, nose, d0, bs);
        }
        if self.run.missiles > 0 {
            r.seek_t -= dt * k;
            if r.seek_t <= 0.0 {
                r.seek_t = 5.2;
                for i in 0..self.run.missiles.min(3) {
                    let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                    r.seekers.push(Seeker {
                        pos: r.pos,
                        vel: rot(d0, s * (0.9 + 0.3 * i as f32)) * 90.0,
                        life: 4.6,
                    });
                }
                self.snd(Sfx::Missile);
            }
        }
        if self.run.arc > 0 {
            r.bolt_t -= dt * k;
            if r.bolt_t <= 0.0 {
                r.bolt_t = 5.6;
                let x = self.run.mind.foresee(0.9).unwrap_or(self.player).x;
                for i in 0..self.run.arc.min(3) {
                    self.strikes.push(Strike {
                        x: x + 44.0 * (i as f32 - 1.0),
                        warn: 0.95 + 0.14 * i as f32,
                        life: 0.3,
                        seed: gen_range(0, u32::MAX),
                    });
                }
            }
        }
    }

    /// Un tiro de su ráfaga de tres, con el cañón de la nave que trae.
    fn reverso_shoots(&mut self, r: &mut Reverso, nose: Vec2, d0: Vec2, bs: f32) {
        let b = self.bounds;
        let to = self.run.mind.foresee(0.55).unwrap_or(self.player);
        let d = dir_or(to - nose, d0);
        let side = rot(d, PI * 0.5);
        let n = self.run.cannon.clamp(1, 5) as i32;
        // cuál de los tres es
        let k = 2 - r.volley.0.min(2) as i32;
        match r.form {
            Form::Own => {
                for i in 0..n {
                    let o = i as f32 - (n - 1) as f32 * 0.5;
                    self.enemy_shot(nose + side * o * 6.0, rot(d, o * 0.085) * 134.0 * bs, ShotKind::Needle);
                }
                self.snd(Sfx::Shoot);
            }
            Form::Night => {
                // estrellas que te buscan (se pueden romper)
                if r.seekers.len() < 6 {
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    r.seekers.push(Seeker {
                        pos: nose,
                        vel: rot(d0, s * (0.7 + 0.25 * k as f32)) * 110.0,
                        life: 3.6,
                    });
                }
                self.enemy_shot(nose, d * 120.0 * bs, ShotKind::Needle);
                self.snd(Sfx::Chime);
            }
            Form::War => {
                let m = 1 + (n > 2) as i32;
                for i in 0..m {
                    let o = i as f32 - (m - 1) as f32 * 0.5;
                    self.enemy_shot(nose + side * o * 26.0, d * 104.0 * bs, ShotKind::Shell);
                }
                self.snd(Sfx::Thump);
            }
            Form::Dino => {
                for i in 0..5 {
                    let a = (i as f32 - 2.0) * 0.17 + 0.07 * (k as f32 - 1.0);
                    let v = gen_range(96.0, 150.0) * bs;
                    self.enemy_shot(nose, rot(d, a) * v, ShotKind::Fire);
                }
                self.snd(Sfx::Flame);
            }
            Form::Throne => {
                // un anillo que gira; el tercero trae además un tiro derecho
                let m = 13;
                for i in 0..m {
                    let a = r.spin + (i as f32 + k as f32 / 3.0) / m as f32 * TAU;
                    self.enemy_shot(nose, Vec2::from_angle(a) * 82.0 * bs, ShotKind::Orb);
                }
                if k == 2 {
                    self.enemy_shot(nose, d * 150.0 * bs, ShotKind::Needle);
                }
                self.snd(Sfx::Bell);
            }
            Form::Paper => {
                // dardos que te pasan de largo, dan la vuelta y regresan por la espalda
                let far = (nose.distance(self.player) + 70.0).min(b.x * 0.92);
                let v = 150.0 * bs;
                for i in 0..3 {
                    let a = (i as f32 - 1.0) * 0.20 + 0.10 * (k as f32 - 1.0);
                    self.enemy_shot(nose, rot(d, a) * v, ShotKind::Needle);
                    if let Some(e) = self.ebullets.last_mut() {
                        e.flip = far / v;
                        e.life = 9.0;
                    }
                }
                self.snd(Sfx::Flick);
            }
            Form::Minute => {
                // agujas, una tras otra por el mismo camino
                for i in 0..3 {
                    self.enemy_shot(nose, d * (108.0 + 26.0 * i as f32) * bs, ShotKind::Needle);
                }
                self.snd(Sfx::Tick);
            }
            Form::Eclipse => {
                // dos espirales que se cruzan
                for i in 0..6 {
                    let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let a = s * (0.10 + 0.17 * k as f32) + (i / 2) as f32 * TAU / 3.0;
                    self.enemy_shot(nose, rot(d, a) * 128.0 * bs, ShotKind::Needle);
                }
                self.snd(Sfx::Zap);
            }
            Form::Light => {
                // un rayo que dobla justo en tu columna
                let x = (to.x + [0.0, 44.0, -44.0][k as usize]).clamp(12.0, b.x - 12.0);
                let corner = vec2(x, nose.y);
                let up = to.y < nose.y;
                let end = vec2(x, if up { -12.0 } else { b.y + 12.0 });
                for (a, z) in [(nose, corner), (corner, end)] {
                    self.beams.push(Beam {
                        a,
                        b: z,
                        warn: 0.80,
                        life: 0.24,
                        width: 3.0,
                        ramp: Ramp::Magenta,
                        vel: Vec2::ZERO,
                        gene: 0,
                    });
                }
                self.snd(Sfx::LanceWarn);
            }
        }
    }

    /// Lo que lo acompaña: misiles que te buscan, órbitas y la definitiva copiada.
    fn reverso_extras(&mut self, r: &mut Reverso, dt: f32) {
        let p = self.player;
        let b = self.bounds;
        let bs = self.bspeed();
        for s in r.seekers.iter_mut() {
            s.life -= dt;
            let want = (p - s.pos).to_angle();
            let a = s.vel.to_angle();
            let off = (want - a + PI).rem_euclid(TAU) - PI;
            let a = a + off.clamp(-1.7 * dt, 1.7 * dt);
            let v = (s.vel.length() + 60.0 * dt).min(116.0 * bs);
            s.vel = Vec2::from_angle(a) * v;
            s.pos += s.vel * dt;
            if gen_range(0.0, 1.0) < dt * 30.0 {
                self.parts.spark(s.pos, -s.vel * 0.3, 0.4, 1.5, Ramp::Red, 1, false);
            }
        }
        let mut pop = Vec::new();
        r.seekers.retain(|s| {
            let live = s.life > 0.0;
            if !live {
                pop.push(s.pos);
            }
            live && s.pos.x > -40.0 && s.pos.x < b.x + 40.0
        });
        for q in pop {
            self.parts.burst(q, Ramp::Red, 8, 80.0, 0.3);
        }
        if let Some(mut c) = r.copy.take() {
            if self.run_copy(&mut c, r.pos, r.side, dt) {
                r.copy = Some(c);
            }
        }
        // motores
        if r.fade < 0.5 && gen_range(0.0, 1.0) < dt * 50.0 {
            let d = Vec2::from_angle(r.face);
            self.parts.spark(
                r.pos - d * 8.0 * SIZE,
                -d * gen_range(50.0, 120.0) + rand_dir() * 14.0,
                0.4,
                1.6,
                if r.flame > 0.3 { Ramp::Fire } else { Ramp::Magenta },
                1,
                true,
            );
        }
    }

    // ───────────────────────── lo que recibe ─────────────────────────

    pub fn reverso_hit(&mut self, h: &mut Corazon, p: Vec2, rad: f32, dmg: f32) -> bool {
        let tool = self.tool;
        let Some(r) = &mut h.rev else { return false };
        if let Some(i) = r.seekers.iter().position(|s| s.pos.distance(p) < 5.0 + rad) {
            let q = r.seekers.swap_remove(i).pos;
            self.boom(q, 3.0, Ramp::Red);
            self.add_score(80, q, false);
            return true;
        }
        if !r.solid() {
            return false;
        }
        let d = Vec2::from_angle(r.face);
        let g = r.scale();
        let k = r.bulk();
        let hull = seg_dist(p, r.pos - d * 6.0 * g, r.pos + d * 9.0 * g) < 3.2 * k * g + rad;
        let wing = r.pos.distance(p) < 7.0 * k * g + rad;
        if !hull && !wing {
            return false;
        }
        r.took[tool as usize] += dmg;
        let mut k = 1.0;
        if r.stun > 0.0 {
            k *= 1.8;
        } else if r.resist == Some(tool) {
            // si casi todo lo haces con un arma, no te deja sin nada
            k *= 0.45;
        }
        k *= 1.0 + ((r.life_t - 32.0) / 14.0).max(0.0);
        if r.stun <= 0.0 {
            if r.gate <= 0.0 {
                k *= 0.2;
            }
            r.gate -= dmg * k / r.max.max(0.1);
        }
        r.hp -= dmg * k;
        r.hit = 0.05;
        let c = if r.resist == Some(tool) && r.stun <= 0.0 {
            Ramp::Gold
        } else {
            Ramp::Red
        };
        self.parts.burst(p, c, 3, 80.0, 0.25);
        true
    }

    pub fn reverso_pulse(&mut self, h: &mut Corazon, c: Vec2, r0: f32, r1: f32) {
        let Some(r) = &mut h.rev else { return };
        r.seekers.retain(|s| {
            let l = s.pos.distance(c);
            l < r0 || l >= r1
        });
        if let Some(k) = r
            .pit
            .as_ref()
            .filter(|k| k.open() && (r0..r1).contains(&k.pos.distance(c)))
        {
            // ── tu Pulso le cierra el agujero en la cara ──
            let at = k.pos;
            r.pit = None;
            r.stun = 3.2;
            r.go(Do::Stun);
            r.nerve = 0.0;
            r.volley = (0, 1.5);
            // se la devuelves con sus mismas palabras
            self.banner("SIN PODERES CÓSMICOS", "AHORA SÍ: DALE", Ramp::Cyan);
            self.flash = self.flash.max(0.6);
            self.shake = self.shake.max(13.0);
            self.push_wave(at, 4.6, 460.0);
            self.parts.burst(at, Ramp::Cyan, 80, 280.0, 0.9);
            self.parts.burst(at, Ramp::Red, 60, 240.0, 0.8);
            self.snd(Sfx::Collapse);
            self.add_score(3000, at, true);
            return;
        }
        let l = r.pos.distance(c);
        if l < r0 || l >= r1 || !r.solid() {
            return;
        }
        let q = r.pos;
        if r.act == Do::Pulse && r.at < 2.1 {
            // ── choque de Pulsos ──
            r.stun = 4.0;
            r.go(Do::Stun);
            r.nerve = 0.0;
            r.volley = (0, 1.5);
            h.ripples.clear();
            self.ebullets.clear();
            let mid = (c + q) * 0.5;
            self.banner("¡CHOQUE DE PULSOS!", "DALE AHORA", Ramp::Cyan);
            self.fx.boss_down(mid);
            self.flash = self.flash.max(0.7);
            self.hitstop = 0.16;
            self.slowmo = self.slowmo.max(0.7);
            self.shake = self.shake.max(15.0);
            self.push_wave(mid, 5.0, 460.0);
            self.parts.burst(mid, Ramp::Cyan, 80, 280.0, 0.9);
            self.parts.burst(mid, Ramp::Magenta, 80, 280.0, 0.9);
            self.snd(Sfx::Nova);
            self.charge_pulse(0.5);
            self.add_score(4000, mid, true);
        } else {
            r.hp -= r.max * 0.05;
            r.hit = 0.12;
            r.volley = (0, 1.0);
            self.parts.burst(q, Ramp::Cyan, 20, 140.0, 0.4);
        }
    }

    /// Cayó una vida.
    fn reverso_falls(&mut self, r: &mut Reverso) {
        let q = r.pos;
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.boom(q, 15.0, Ramp::Red);
        self.parts.burst(q, Ramp::Magenta, 80, 240.0, 1.0);
        self.push_wave(q, 3.6, 420.0);
        self.fx.phase(q);
        self.shake = self.shake.max(12.0);
        self.slowmo = self.slowmo.max(0.8);
        self.add_score(7000, q, true);
        self.spawn_gems(q, 18);
        r.copy = None;
        r.pit = None;
        r.seekers.clear();
        r.back.clear();
        r.guides.clear();
        r.burst = (0, 0.0);
        r.rings = (0, 0.0);
        r.stun = 0.0;
        r.plan.clear();
        r.life += 1;
        r.life_t = 0.0;
        r.gate = 0.1;
        self.note(&format!("reverso pierde vida {}", r.life));
        if r.life > LIVES || (r.life == LIVES && !r.phoenix) {
            self.run.mind.say("NO... SI YO SOY TÚ, ENTONCES...");
            r.go(Do::End);
            return;
        }
        // aprende del arma con la que lo venciste
        let all: f32 = r.took.iter().sum();
        r.resist = ALL_TOOLS
            .into_iter()
            .max_by(|x, y| r.took[*x as usize].total_cmp(&r.took[*y as usize]))
            .filter(|t| r.took[*t as usize] > all * 0.45);
        r.took = [0.0; TOOLS];
        r.max = LIFE * self.run.arms.rate();
        if r.life == LIVES {
            r.max *= 0.6;
            r.resist = None;
            r.go(Do::Rise);
        } else {
            r.go(Do::Fall);
        }
        r.hp = r.max;
        let past: Vec<Form> = FORMS
            .into_iter()
            .filter(|f| self.mate_soul().is_none() && self.run.flown & (1 << *f as u16) != 0 && *f != r.form)
            .collect();
        if !past.is_empty() && r.act == Do::Fall && !r.stolen {
            r.turn = Some((past[gen_range(0, past.len())], 1.45, false));
        }
        self.drop_pickup(
            q.clamp(b_in(self.bounds, 0.2), b_in(self.bounds, 0.8)),
            if self.hull <= 2 { Boost::Repair } else { Boost::random() },
        );
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_reverso(&self, r: &Reverso, mats: &Mats) {
        let t = self.time;
        let b = self.bounds;
        for (a, z) in &r.guides {
            dashed(*a, *z, 5.0, t * 80.0, alpha(pal(29), 0.55));
        }
        for (q, d) in &r.back {
            let j = rand_dir() * 0.7;
            line(*q + j - *d * 5.0, *q + j, 2.0, pal(26));
            draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, WHITE);
        }
        if r.act == Do::Tape {
            // por dónde va a ir: el camino que tú volaste
            let mut ghost = r.place(b);
            for i in 1..24 {
                let mut c = Pointer(r, r.k + i as f32 * 1.6).at(b);
                if c.distance(ghost) > 90.0 {
                    break;
                }
                std::mem::swap(&mut c, &mut ghost);
                if i % 2 == 0 {
                    line(c, ghost, 1.0, alpha(pal(26), 0.55 * (1.0 - i as f32 / 24.0)));
                }
            }
        }
        if let Some(c) = &r.copy {
            self.draw_copy(c, r.pos, r.side, mats);
        }
        if let Some(k) = &r.pit {
            self.paint_pit(k, mats, 1.0);
        }
        let g = r.scale();
        let bank = (r.vel.y * 0.0035).clamp(-0.4, 0.4) * -r.side;
        if r.flame > 0.02 {
            let span = 74.0 * r.flame;
            let half = (span * 1.35).ceil();
            let mut q = Pose::new(Vec2::splat(half * 2.0), Vec2::splat(half), t + 3.0);
            q.p[0] = vec4(r.face, 0.5 + 0.5 * (t * 5.0).sin(), span, 0.0);
            q.p[1] = vec4(1.0, r.fade.min(1.0), 0.0, 0.92);
            mats.beasts.draw(&mats.beasts.fenix, r.pos, &q);
        }
        if r.act == Do::Pulse && r.at < 1.9 {
            // su Pulso se junta: cuando el aro llegue a él, sale
            let u = r.at / 1.9;
            for k in 0..3 {
                let s = 120.0 * (1.0 - u) + 26.0 + 9.0 * k as f32;
                ring(
                    r.pos,
                    s,
                    alpha(pal(if k == 0 { 29 } else { 27 }), 0.9 - 0.25 * k as f32),
                );
            }
        }
        // recién cambiado, se termina de armar
        let fade = r.fade.max(1.0 - r.since / 0.5);
        if fade < 1.02 {
            let hurt = (1.0 - r.hp / r.max.max(0.1)).clamp(0.0, 1.0) * 0.55;
            let motor = if r.act == Do::Dash {
                1.6
            } else {
                0.35 + r.vel.length() * 0.002
            };
            // con fuego continuo no se queda en blanco: parpadea
            let flash = if r.hit > 0.0 && (t * 22.0).fract() < 0.5 {
                0.20
            } else {
                0.0
            };
            let look = vec4(flash, hurt, motor, r.charge);
            // la que te quitó se ve tal cual era tuya
            let paint = if r.stolen && r.form == Form::Eclipse { 0.0 } else { 2.0 };
            let state = vec4(r.open, fade.max(0.0), paint, 1.0);
            let shake = if r.stun > 0.0 { rand_dir() * 1.2 } else { Vec2::ZERO };
            paint_ship(
                &mats.beasts,
                r.form,
                r.pos + shake,
                r.face + bank,
                g,
                bank,
                look,
                state,
                t,
            );
        }
        if let Some(tool) = r.resist.filter(|_| r.stun <= 0.0 && r.fade < 0.3) {
            // la marca de lo que ya no le duele
            let c = pal([10, 9, 12, 18, 28, 29][tool as usize]);
            for k in 0..18 {
                let a = t * 0.8 + k as f32 * TAU / 18.0;
                let q = r.pos + Vec2::from_angle(a) * 11.5 * g;
                draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, alpha(c, 0.75));
            }
        }
        if r.stun > 0.0 {
            for k in 0..5 {
                let a = t * 4.0 + k as f32 * TAU / 5.0;
                let q = r.pos + vec2(a.cos() * 26.0, -9.5 * g + a.sin() * 6.0);
                draw_rectangle(q.x.floor(), q.y.floor(), 3.0, 1.0, pal(11));
                draw_rectangle(q.x.floor() + 1.0, q.y.floor() - 1.0, 1.0, 3.0, pal(11));
            }
        }
        if r.solid() && r.stun <= 0.0 {
            for i in 0..r.orbs {
                let q = r.orb(i);
                disc(q, 5.0, pal(25));
                disc(q, 4.0, pal(26));
                disc(q, 2.0, pal(29));
            }
        }
        for s in &r.seekers {
            let d = dir_or(s.vel, Vec2::X);
            line(s.pos - d * 6.0, s.pos + d * 3.0, 5.0, pal(25));
            line(s.pos - d * 5.0, s.pos + d * 2.0, 3.0, pal(26));
            line(s.pos - d * 3.0, s.pos + d * 2.0, 1.0, WHITE);
        }
    }
}

/// Un punto más adelante en su cinta.
struct Pointer<'a>(&'a Reverso, f32);

impl Pointer<'_> {
    fn at(&self, b: Vec2) -> Vec2 {
        let r = self.0;
        let n = r.tape.len();
        let i = (self.1.max(0.0) as usize) % n;
        let p = r.tape[i];
        let x = if r.side > 0.0 {
            (1.0 - p.x).max(0.55)
        } else {
            p.x.min(0.45)
        };
        vec2(x, p.y) * b
    }
}

fn b_in(b: Vec2, k: f32) -> Vec2 {
    b * k
}
