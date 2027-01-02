//! ECLIPSE, la legendaria: tu propia nave, la que cayó al agujero negro y todavía no termina de caer.
//!
//! No se puede elegir hasta que la sacas de ahí: está congelada en el borde, en el escenario del
//! agujero negro. Su Pulso abre un agujero negro que se queda abierto hasta que tú lo cierras, y
//! se traga las balas y hasta la luz de los láseres. Por eso el Corazón, que es el dueño, lleva la
//! cuenta de los segundos: si al llegar con él abusaste, dice que fue suficiente, te la quita y te
//! devuelve a la tuya. Si supiste parar, te deja quedártela.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line, ring};
use crate::flota::{paint_ship, set_hitbox, Form};
use crate::gfx::*;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Segundos de agujero negro que el Corazón deja pasar, sumando todas las veces.
pub const LIMIT: f32 = 90.0;
/// Radio con el que nace, y hasta cuánto crece con lo que se traga.
const BORN: f32 = 13.0;
const FULL: f32 = 21.0;
/// Hasta dónde jala, en radios.
const REACH: f32 = 8.5;
/// Lo que tarda en cerrarse.
const SHUT: f32 = 0.34;
/// Para sacarla del borde: hilos que la detienen, segundos junto a ella y qué tan cerca.
const THREADS: usize = 6;
const PULL: f32 = 2.4;
const NEAR: f32 = 44.0;

/// En qué va la nave que cayó.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Dark {
    /// Sigue en el borde del agujero negro.
    #[default]
    Falling,
    Yours,
    /// El Corazón se la quedó.
    Taken,
}

/// El agujero negro de su Pulso.
pub struct Pit {
    pub pos: Vec2,
    t: f32,
    /// Lo que se ha tragado.
    eaten: u32,
    /// Segundos desde que lo mandaste cerrar.
    close: Option<f32>,
    beat: f32,
}

impl Pit {
    pub fn new(pos: Vec2) -> Pit {
        Pit {
            pos,
            t: 0.0,
            eaten: 0,
            close: None,
            beat: 0.0,
        }
    }

    /// Radio de la sombra.
    pub fn r(&self) -> f32 {
        let grown = (BORN + 0.10 * self.eaten as f32).min(FULL);
        let open = (self.t / 0.45).min(1.0);
        let open = 1.0 + 1.7 * (open - 1.0).powi(3) + 0.7 * (open - 1.0).powi(2);
        let left = self.close.map_or(1.0, |c| (1.0 - c / SHUT).clamp(0.0, 1.0));
        (grown * open * left).max(0.0)
    }

    pub fn open(&self) -> bool {
        self.close.is_none()
    }

    pub fn shut(&mut self) {
        self.close.get_or_insert(0.0);
    }
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// ¿Se le fue la mano?
pub fn too_much(secs: f32) -> bool {
    secs >= LIMIT
}

impl Game {
    /// ¿Puedes elegir esa nave?
    pub fn has_form(&self, f: Form) -> bool {
        self.owns(f) && !self.form_lost(f)
    }

    // ───────────────────────── sacarla ─────────────────────────

    /// Dónde está la que cayó: conforme la sacas, se va despegando del borde.
    pub fn fallen_at(&self) -> Option<(Vec2, f32)> {
        let a = self.hole.relic.filter(|_| self.run.dark == Dark::Falling)?;
        let r = self.hole.rim + 33.0 + 30.0 * self.hole.tug;
        Some((self.nova.core + Vec2::from_angle(a) * r, a))
    }

    /// Quédate junto a ella y se van reventando los hilos que la detienen; si te alejas, vuelve a caer.
    pub fn pull_out_dark(&mut self, dt: f32, pdt: f32) {
        let Some((q, a)) = self.fallen_at() else {
            self.hole.tug = 0.0;
            return;
        };
        let was = self.hole.tug;
        let near = self.alive && self.player.distance(q) < NEAR && !self.gazing();
        let k = if near { was + pdt / PULL } else { was - 0.3 * pdt };
        self.hole.tug = k.clamp(0.0, 1.0);
        self.hole.relic = Some(a - 0.10 * dt * (1.0 - was));
        let step = |k: f32| (k * THREADS as f32).floor();
        if near {
            self.shake = self.shake.max(1.5 + 3.0 * was);
            let c = self.nova.core;
            if gen_range(0.0, 1.0) < pdt * 50.0 {
                // el borde se queda con chispas de ella
                let v = (c - q) * 1.6 + rand_dir() * 30.0;
                self.parts.spark(q + rand_dir() * 9.0, v, 0.4, 0.0, Ramp::Fire, 1, true);
            }
        }
        if step(self.hole.tug) > step(was) && self.hole.tug < 1.0 {
            // reventó un hilo
            self.snd(Sfx::ShieldBreak);
            self.shake = self.shake.max(7.0);
            self.push_wave(q, 1.4, 260.0);
            self.parts.burst(q, Ramp::Gold, 14, 150.0, 0.4);
        }
        if self.hole.tug >= 1.0 {
            self.hole.relic = None;
            self.hole.tug = 0.0;
            self.hole.freed = true;
            self.free_dark(q);
        }
    }

    /// La que cayó: congelada en el borde, detenida por hilos de luz.
    pub fn draw_fallen(&self, mats: &Mats) {
        let Some((q, a)) = self.fallen_at() else { return };
        let (c, t, u) = (self.nova.core, self.time, self.hole.tug);
        let rim = self.hole.rim;
        gl_use_material(&mats.ui);
        // una sombra la separa del brillo del disco
        for (r, k) in [(33.0, 0.30), (28.0, 0.40), (23.0, 0.55)] {
            disc(q, r, Color::new(0.012, 0.0, 0.03, k));
        }
        ghost_trail(c, rim + 33.0, a, t, 1.0 - u);
        // los hilos que quedan
        let side = Vec2::from_angle(a + PI * 0.5);
        for i in (0..THREADS).filter(|i| u * (THREADS as f32) < *i as f32 + 1.0) {
            let s = i as f32 - (THREADS as f32 - 1.0) * 0.5;
            let from = c + Vec2::from_angle(a + s * 0.27) * rim;
            let to = q + side * s * 4.4;
            let mut p = from;
            for n in 1..=8 {
                let f = n as f32 / 8.0;
                let wob = (1.0 + 2.4 * u) * (t * 21.0 + i as f32 * 1.9 + f * 5.0).sin() * (f * PI).sin();
                let z = from.lerp(to, f) + side * wob;
                line(p, z, 1.0, if (n + i) % 3 == 0 { WHITE } else { pal(10) });
                p = z;
            }
        }
        // cae de cabeza; conforme la sacas, voltea hacia afuera
        let ang = a + PI + PI * ease(0.15, 0.95, u) + 0.05 * (t * 2.3).sin();
        let jig = rand_dir() * 1.3 * (u > 0.0) as u8 as f32;
        let look = vec4(0.12 * u, 0.0, 0.15 + 0.85 * u, 0.4 + 0.6 * u);
        let state = vec4(
            0.4 + 0.6 * u,
            0.20 * (1.0 - u) * (0.7 + 0.3 * (t * 5.0).sin()),
            0.0,
            1.0,
        );
        paint_ship(
            &mats.beasts,
            Form::Eclipse,
            (q + jig).floor(),
            ang,
            1.5,
            0.0,
            look,
            state,
            t,
        );
        gl_use_material(&mats.ui);
        // cuánto te falta, y por dónde se va
        let gold = pal(10);
        const N: usize = 32;
        for i in 0..N {
            let f = i as f32 / N as f32;
            let d = Vec2::from_angle(f * TAU - PI * 0.5);
            let on = f < u;
            let r = 34.0 + on as u8 as f32;
            let k = if on {
                1.0
            } else {
                0.38 + 0.2 * (t * 3.0 - f * 9.0).sin()
            };
            line(
                q + d * r,
                q + d * (r + if on { 3.0 } else { 1.0 }),
                1.0,
                alpha(if on { WHITE } else { gold }, k),
            );
        }
        let to = q - self.player;
        if self.alive && to.length() > NEAR + 14.0 {
            // flechas que llevan hasta ella
            let d = dir_or(to, Vec2::X);
            let n = vec2(-d.y, d.x);
            for i in 0..3 {
                let f = (t * 1.6 + i as f32 / 3.0).fract();
                let p = self.player + d * (20.0 + 20.0 * f);
                let k = alpha(gold, (f * PI).sin());
                line(p, p - d * 4.0 + n * 4.0, 1.0, k);
                line(p, p - d * 4.0 - n * 4.0, 1.0, k);
            }
        }
    }

    /// La alcanzaste en el borde: es tuya.
    pub fn free_dark(&mut self, at: Vec2) {
        self.run.dark = Dark::Yours;
        self.banners.clear();
        self.banner("LEGENDARIA", "SACASTE A ECLIPSE DEL AGUJERO NEGRO", Ramp::Gold);
        self.snd(Sfx::Ult);
        self.snd(Sfx::Fusion);
        self.flash = self.flash.max(0.6);
        self.shake = self.shake.max(12.0);
        self.slowmo = self.slowmo.max(0.9);
        self.push_wave(at, 4.2, 420.0);
        self.fx.phase(at);
        for (i, r) in [Ramp::Gold, Ramp::Fire, Ramp::Magenta].into_iter().enumerate() {
            self.ring_fx(at, 120.0 + 90.0 * i as f32, 0.7, r);
            self.parts.burst(at, r, 60, 220.0, 0.9);
        }
        self.invuln = self.invuln.max(3.0);
        // y si quieres, te vas en ella de una vez
        self.flota.found = Some(Form::Eclipse);
        self.flota.due = true;
        self.flota.wait = 2.1;
        self.note("saca a la legendaria");
    }

    // ───────────────────────── su Pulso ─────────────────────────

    /// El botón del Pulso con el agujero abierto: ciérralo. Devuelve si el botón ya sirvió para algo.
    pub fn pit_key(&mut self) -> bool {
        if self.pulse >= 1.0 && self.heart().is_some_and(|h| h.wants_pulse(self.player, self.bounds)) {
            // hay algo que solo un Pulso resuelve: ese sale primero
            return false;
        }
        let Some(p) = self.flota.pit.as_mut().filter(|p| p.open()) else {
            return false;
        };
        p.close = Some(0.0);
        self.snd(Sfx::Collapse);
        true
    }

    /// ¿Hay uno abierto?
    pub fn pit_open(&self) -> bool {
        self.flota.pit.as_ref().is_some_and(|p| p.open())
    }

    /// Junto con la onda del Pulso se abre el agujero, delante de ti.
    pub fn open_pit(&mut self) {
        if self.run.form != Form::Eclipse || self.flota.pit.is_some() {
            return;
        }
        let b = self.bounds;
        let q = (self.player + self.ahead(vec2(108.0, 0.0))).clamp(vec2(30.0, 34.0), b - vec2(30.0, 30.0));
        self.flota.pit = Some(Pit::new(q));
        self.run.pits += 1;
        self.banner("AGUJERO NEGRO", "SE QUEDA HASTA QUE TÚ LO CIERRES", Ramp::Fire);
        self.snd(Sfx::Dive);
        self.push_wave(q, 3.0, 300.0);
        self.shake = self.shake.max(7.0);
        for i in 0..70 {
            // todo lo de alrededor cae hacia adentro
            let a = i as f32 * 2.399;
            let r = gen_range(40.0, 150.0);
            let d = Vec2::from_angle(a);
            let v = -d * r * 1.9 + rot(d, 1.4) * 60.0;
            self.parts.spark(
                q + d * r,
                v,
                0.5,
                0.0,
                [Ramp::Fire, Ramp::Magenta][i % 2],
                1,
                i % 3 == 0,
            );
        }
        self.note("abre un agujero negro");
    }

    /// Lo que el dueño va diciendo mientras se lo tienes abierto.
    fn pit_talk(&mut self, was: f32) {
        let now = self.run.abuse;
        let lines = [
            (0.06, "ESE PODER ES MÍO."),
            (0.35, "ESTOY CONTANDO LOS SEGUNDOS."),
            (0.70, "TODAVÍA PUEDES PARAR."),
            (1.00, "YA FUE DEMASIADO. TE ESPERO."),
        ];
        for (k, s) in lines {
            let k = k * LIMIT;
            // en la última pelea ya no habla: decide
            if was < k && now >= k && self.heart().is_none() {
                self.run.mind.say(s);
                self.fx.glitch = self.fx.glitch.max(0.5);
            }
        }
    }

    pub fn update_pit(&mut self, dt: f32) {
        let Some(mut k) = self.flota.pit.take() else { return };
        k.t += dt;
        if let Some(c) = &mut k.close {
            *c += dt;
            if *c >= SHUT {
                self.pop_pit(&k);
                return;
            }
        } else if self.alive {
            let was = self.run.abuse;
            self.run.abuse += dt;
            self.pit_talk(was);
        }
        let (c, r) = (k.pos, k.r());
        let far = r * REACH;
        // ── balas: caen en espiral, y las que cruzan el borde no vuelven a salir ──
        let mut gone = Vec::new();
        self.ebullets.retain_mut(|e| {
            let d = c - e.pos;
            let l = d.length();
            if l < r + 2.0 {
                gone.push(e.pos);
                return false;
            }
            if l < far {
                let n = d / l;
                let pull = 520.0 * (1.0 - l / far) * dt;
                e.vel += (n + rot(n, 1.2) * 0.35) * pull;
                e.vel = e.vel.clamp_length_max(260.0);
            }
            true
        });
        k.eaten += gone.len() as u32;
        self.flota.saved += gone.len() as u32;
        for q in gone {
            self.parts.burst(q, Ramp::Fire, 4, 60.0, 0.3);
        }
        // ── ni la luz: un rayo que pasa por el borde se queda ahí ──
        for b in self.beams.iter_mut() {
            if seg_dist(c, b.a, b.b) < r + 5.0 && b.a.distance(c) > r {
                b.b = c;
            }
        }
        // ── rocas y naves chicas ──
        self.meteors.retain_mut(|m| {
            let d = c - m.pos;
            let l = d.length();
            if l < far {
                m.vel += d / l.max(1.0) * 220.0 * (1.0 - l / far) * dt;
            }
            l > r
        });
        for f in self
            .foes
            .iter_mut()
            .filter(|f| matches!(f.role, Role::Grunt | Role::Drone))
        {
            let d = c - f.ship.pos;
            let l = d.length();
            if l < far && l > 4.0 {
                let heavy = 1.0 + f.ship.stats.mass * 0.03;
                f.ship.vel += d / l * 330.0 * (1.0 - l / far) / heavy * dt;
            }
        }
        // ── y a los grandes los va deshaciendo ──
        k.beat += dt;
        if k.beat >= 0.1 {
            k.beat -= 0.1;
            let dmg = self.run.arms.pace() * 0.05;
            self.scorch(dmg, &|q| q.distance(c) < r * 2.9);
        }
        if gen_range(0.0, 1.0) < dt * 60.0 {
            let d = rand_dir();
            let l = gen_range(1.8, 4.6) * r;
            let v = -d * l * 1.3 + rot(d, 1.45) * 90.0;
            let ramp = if gen_range(0, 3) == 0 {
                Ramp::Magenta
            } else {
                Ramp::Fire
            };
            self.parts.spark(c + d * l, v, 0.55, 0.0, ramp, 1, true);
        }
        self.shake = self.shake.max(0.7);
        self.flota.pit = Some(k);
    }

    /// Se cierra: lo que se tragó sale de golpe.
    fn pop_pit(&mut self, k: &Pit) {
        let c = k.pos;
        let n = k.eaten.min(60);
        let twice = if self.run.double_wave { 1.5 } else { 1.0 };
        let dmg = self.run.arms.pace() * (0.5 + 0.03 * n as f32) * twice;
        self.scorch(dmg, &|q| q.distance(c) < 190.0);
        self.erase_shots(Ramp::Fire, &|q| q.distance(c) < 150.0);
        self.push_wave(c, 4.6, 460.0);
        self.flash = self.flash.max(0.4);
        self.shake = self.shake.max(9.0);
        self.flash_light(c, vec3(1.0, 0.7, 0.35), 260.0, 2.6, 0.6);
        for (i, r) in [Ramp::Fire, Ramp::Gold, Ramp::Magenta].into_iter().enumerate() {
            self.ring_fx(c, 160.0 + 110.0 * i as f32, 0.6, r);
        }
        for i in 0..(40 + 2 * n) {
            // dos chorros, como los de verdad
            let up = if i % 2 == 0 { -1.0 } else { 1.0 };
            let v = vec2(gen_range(-0.16, 0.16), up) * gen_range(160.0, 520.0);
            self.parts.spark(
                c,
                v,
                gen_range(0.4, 0.9),
                0.8,
                [Ramp::Fire, Ramp::Gold][i as usize / 2 % 2],
                1,
                true,
            );
        }
        if k.eaten > 0 {
            self.float_text(c + vec2(0.0, -18.0), format!("{} DE REGRESO", k.eaten), Ramp::Gold);
        }
        self.snd(Sfx::Nova);
    }

    /// El de tu reverso: se traga lo que le tiras, te jala y, al cerrarse, te lo devuelve. Dice
    /// si ya se cerró.
    pub fn foe_pit(&mut self, k: &mut Pit, dt: f32) -> bool {
        k.t += dt;
        if let Some(c) = &mut k.close {
            *c += dt;
            if *c >= SHUT {
                self.foe_pit_pops(k);
                return true;
            }
        }
        let (c, r) = (k.pos, k.r());
        let far = r * 6.5;
        let mut gone = Vec::new();
        self.bullets.retain_mut(|b| {
            let d = c - b.pos;
            let l = d.length();
            if l < r + 2.0 {
                gone.push(b.pos);
                return false;
            }
            if l < far {
                // las dobla sin cambiarles el paso
                let n = d / l;
                let v = b.vel.length();
                let w = b.vel + (n + rot(n, 1.2) * 0.35) * 1500.0 * (1.0 - l / far) * dt;
                b.vel = dir_or(w, n) * v;
            }
            true
        });
        k.eaten += gone.len() as u32;
        for q in gone {
            self.parts.burst(q, Ramp::Red, 3, 60.0, 0.3);
        }
        if self.alive {
            let d = c - self.player;
            let l = d.length().max(0.1);
            if l < far {
                self.player += d / l * 46.0 * (1.0 - l / far) * dt;
            }
            if l < r + 4.0 {
                self.player = c - d / l * (r + 16.0);
                self.hurt_by(crate::flaqueza::Blow::Crash);
            }
        }
        if gen_range(0.0, 1.0) < dt * 60.0 {
            let d = rand_dir();
            let l = gen_range(1.8, 5.0) * r;
            let v = -d * l * 1.3 + rot(d, 1.45) * 90.0;
            self.parts.spark(c + d * l, v, 0.55, 0.0, Ramp::Red, 1, true);
        }
        self.shake = self.shake.max(0.8);
        false
    }

    fn foe_pit_pops(&mut self, k: &Pit) {
        let c = k.pos;
        let n = (10 + k.eaten / 3).min(22);
        let bs = self.bspeed();
        // el hueco entre dos va justo hacia ti
        let a0 = (self.player - c).to_angle() + PI / n as f32;
        for i in 0..n {
            let a = a0 + i as f32 / n as f32 * TAU;
            self.enemy_shot(c, Vec2::from_angle(a) * 104.0 * bs, crate::jefes::ShotKind::Orb);
        }
        self.push_wave(c, 3.6, 420.0);
        self.shake = self.shake.max(9.0);
        self.flash = self.flash.max(0.25);
        for i in 0..2 {
            self.ring_fx(c, 160.0 + 110.0 * i as f32, 0.6, Ramp::Red);
        }
        if k.eaten > 0 {
            self.float_text(c + vec2(0.0, -18.0), format!("{} DE REGRESO", k.eaten), Ramp::Red);
        }
        self.snd(Sfx::Nova);
    }

    pub fn draw_pit(&self, mats: &Mats) {
        if let Some(k) = &self.flota.pit {
            self.paint_pit(k, mats, 0.0);
        }
    }

    /// `red`: de quién es (0 tuyo, 1 de tu reverso).
    pub fn paint_pit(&self, k: &Pit, mats: &Mats, red: f32) {
        let r = k.r();
        if r < 1.5 {
            return;
        }
        let t = self.time;
        let half = vec2(r * 3.7, r * 3.1).ceil() + 6.0;
        let mut q = Pose::new(half * 2.0, half, t);
        q.p[0] = vec4(r, 0.24 + 0.08 * (t * 0.6).sin(), 0.45, 1.0);
        q.p[1] = vec4(
            (k.eaten as f32 / 60.0).min(1.0),
            k.close.map_or(0.0, |c| c / SHUT) * 0.8,
            red,
            0.0,
        );
        mats.beasts.draw(&mats.beasts.pit, k.pos, &q);
        // hasta dónde jala
        for i in 0..3 {
            let f = (t * 0.55 + i as f32 / 3.0).fract();
            let c = Color::new(1.0, 0.62 - 0.42 * red, 0.34, 0.26 * f);
            ring(k.pos, r + (r * REACH - r) * (1.0 - f), c);
        }
    }

    pub fn pit_lights(&self, v: &mut Vec<Light>) {
        if let Some(k) = &self.flota.pit {
            v.push(Light {
                pos: k.pos,
                z: 20.0,
                radius: 40.0 + 7.0 * k.r(),
                color: vec3(1.0, 0.55, 0.25),
                intensity: 1.1,
            });
        }
    }

    // ───────────────────────── volver a la tuya ─────────────────────────

    /// Lo que puedes hacer cuando quieras: de cualquiera, volver a la tuya; y desde la tuya, si ya
    /// ganaste alguna, abrir el hangar. Siempre, menos mientras el Corazón te tiene agarrado.
    pub fn other_ship(&self) -> Option<Form> {
        // (mientras ayudas a otra realidad, te necesitan con esa nave)
        if !self.alive || self.flota.big > 0.0 || self.duo_fallen() || self.rescuing() {
            return None;
        }
        match self.run.form {
            Form::Own => (self.fleet_count() > 0 && !self.flota.sealed).then_some(Form::Own),
            _ => Some(Form::Own),
        }
    }

    /// Su botón, en la pausa.
    pub fn home_rect(&self) -> Option<Rect> {
        let r = self.fx_rect().filter(|_| self.other_ship().is_some())?;
        Some(Rect::new(r.x, r.y + r.h + 3.0, r.w, r.h))
    }

    pub fn go_home(&mut self) {
        let Some(f) = self.other_ship() else { return };
        if self.paused {
            self.paused = false;
            self.duo_paused();
        }
        if self.run.form == Form::Own {
            // desde la tuya: a escoger entre las que ya vuelan contigo
            if self.hangar_ok() {
                self.open_hangar();
            } else {
                self.snd(Sfx::Deny);
                self.float_text(self.player + vec2(0.0, -16.0), "AHORA NO SE PUEDE", Ramp::Steel);
            }
            return;
        }
        self.swap_to(f);
    }

    /// El Corazón te la quita: vuelves a ser tú, y las demás no vienen hasta que salgas de ahí.
    pub fn strip_powers(&mut self) {
        let p = self.player;
        self.run.dark = Dark::Taken;
        self.run.form = Form::Own;
        self.run.swaps += 1;
        self.run.ult_charge = 0.0;
        self.power = None;
        self.flota.pit = None;
        self.flota.torn = None;
        self.flota.sealed = true;
        self.flota.due = false;
        self.flota.settle();
        set_hitbox(Form::Own.hit());
        self.swap_heard(Form::Own);
        self.log(crate::retrato::Mark::Ship(Form::Own));
        self.flash = self.flash.max(0.8);
        self.shake = self.shake.max(14.0);
        self.push_wave(p, 4.0, 420.0);
        for i in 0..3 {
            self.ring_fx(p, 120.0 + 90.0 * i as f32, 0.6, Ramp::Cyan);
        }
        self.parts.burst(p, Ramp::Cyan, 80, 220.0, 0.9);
        self.snd(Sfx::Fusion);
        self.note("el corazon le quita la legendaria");
    }

    /// El ojito que cuenta, junto al nombre de la nave.
    pub fn draw_count_eye(&self, at: Vec2, hot: bool) {
        let c = if hot { pal(8) } else { pal(29) };
        let q = at.floor();
        draw_rectangle(q.x, q.y + 1.0, 9.0, 3.0, c);
        draw_rectangle(q.x + 2.0, q.y, 5.0, 5.0, c);
        draw_rectangle(q.x + 3.0, q.y + 1.0, 3.0, 3.0, pal(25));
        if self.pit_open() && (self.time * 3.0).fract() < 0.6 {
            draw_rectangle(q.x + 4.0, q.y + 2.0, 1.0, 1.0, WHITE);
        }
    }
}

/// El rastro de lo que cae, corrido al rojo.
fn ghost_trail(c: Vec2, r: f32, a: f32, t: f32, see: f32) {
    for i in 0..30 {
        let k = i as f32 / 30.0;
        let d = Vec2::from_angle(a + 0.24 + 1.1 * k + 0.02 * (t * 3.0 + i as f32).sin());
        let q = c + d * (r + 9.0 * (1.0 - k) * (i as f32 * 2.4).sin());
        disc(
            q,
            2.2 * (1.0 - k) + 0.5,
            Color::new(1.0, 0.26, 0.16, 0.75 * (1.0 - k) * see),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nace, crece con lo que se traga hasta un límite, y al cerrarlo desaparece.
    #[test]
    fn el_agujero_crece_y_se_cierra() {
        let mut p = Pit::new(Vec2::ZERO);
        assert!(p.r() < 1.0);
        p.t = 1.0;
        assert!((p.r() - BORN).abs() < 0.01);
        p.eaten = 1000;
        assert!((p.r() - FULL).abs() < 0.01);
        p.close = Some(SHUT);
        assert!(p.r() < 0.01 && !p.open());
    }

    #[test]
    fn el_corazon_sabe_contar() {
        assert!(!too_much(0.0) && !too_much(LIMIT - 1.0));
        assert!(too_much(LIMIT) && too_much(LIMIT * 3.0));
    }
}
