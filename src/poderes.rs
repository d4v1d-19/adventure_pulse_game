//! Los poderes se guardan, y cada jefe le teme a uno.
//!
//! * **Los que ganas son tuyos.** Traes uno puesto y los demás esperan: se cambian con un toque, y
//!   la carga que llevabas se pasa.
//! * **Repetir cansa.** Cada vez que sueltas uno, el siguiente cuesta más; mientras usas otro,
//!   descansa.
//! * **El miedo.** Desde el segundo jefe todos traen coraza: casi no les entra nada hasta que les
//!   sueltas el poder al que le temen. Entonces se les cae un rato. Los demás definitivos, con la
//!   coraza puesta, apenas la raspan: limpian la pantalla, pero no lo matan.
//! * **El eco.** Si no tienes el poder que hace falta, pasa flotando un eco: un préstamo. Sale una
//!   vez por pelea (en las largas, cada tanto), pega menos de la mitad y la coraza se rehace en
//!   unos segundos. Ganarte el poder de verdad es otra cosa.
//! * **El Corazón** les teme a los que menos le has enseñado.

use crate::armas::Tool;
use crate::definitivas::{Power, Ult, TOP, ULTS};
use crate::dibujo::{disc, frame, ring};
use crate::forja::BossKind;
use crate::gfx::*;
use crate::iconos::{self, draw_icon};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::ultimos::Last;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

/// Uno de tus poderes.
#[derive(Clone, Copy, Debug)]
pub struct Own {
    pub ult: Ult,
    pub lv: u8,
    /// Qué tan cansado está (0..MAX_WORN).
    pub worn: f32,
    pub used: u16,
}

const MAX_WORN: f32 = 4.0;
/// Segundos en descansar un punto: esperando, y puesto.
const REST: f32 = 55.0;
const SLOW_REST: f32 = 170.0;
/// Cuánto pasa por la coraza, y cuánto cuando se les cae.
const ARMOR: f32 = 0.5;
const HEART_ARMOR: f32 = 0.62;
const BARE: f32 = 1.3;
/// Segundos que tarda en rehacerse.
const OPEN: f32 = 26.0;
/// Lo que pasa de un definitivo al que no le teme, encima de la coraza. Con el Corazón no cambia
/// nada: él ya tiene sus maneras de castigar al que repite (la balanza, el escudo contra lo que más
/// usas, el miedo que va rotando), y su pelea está medida con eso.
const GLANCE: f32 = 0.30;
const HEART_GLANCE: f32 = 1.0;
/// Un eco: cuánto pega de lo que pegaría el tuyo, y cuánto tarda la coraza en rehacerse.
const LENT: f32 = 0.45;
const LENT_OPEN: f32 = 5.0;
/// Cuándo pasa el primero, y cada cuánto vuelve en las peleas largas.
const ECHO_AT: f32 = 14.0;
const ECHO_AGAIN: f32 = 48.0;

impl Ult {
    /// Cuánto más cuesta por cada punto de cansancio.
    fn strain(self) -> f32 {
        // traer a todos tus otros tú pesa más
        if self == Ult::Army {
            0.85
        } else {
            0.5
        }
    }

    /// Después de «LE TEME...».
    pub fn dread(self) -> &'static str {
        match self {
            Ult::Glare => "AL REFLECTOR",
            Ult::Hydra => "A LAS CABEZAS DE LA HIDRA",
            Ult::Dragon => "AL DRAGÓN DE FAROLES",
            Ult::Lava => "AL FUEGO DE VOLKÁN",
            Ult::Thorns => "AL BOSQUE DE GEA",
            Ult::Nova => "A LA SUPERNOVA",
            Ult::Hole => "AL AGUJERO NEGRO",
            Ult::Still => "AL TIEMPO CONGELADO",
            Ult::Army => "A TUS OTRAS VERSIONES",
            Ult::Giant => "A LA NAVE COLOSAL",
        }
    }
}

/// A qué le teme cada jefe. Al Corazón se le pregunta aparte.
pub fn fears(kind: BossKind) -> Option<Ult> {
    Some(match kind {
        // los muñones solo se quedan quietos si se queman
        BossKind::Titan(Zone::Sea) => Ult::Lava,
        // las enredaderas lo agarran
        BossKind::Titan(Zone::City) => Ult::Thorns,
        // de ahí no sale ninguna luz
        BossKind::Titan(Zone::Crystal) => Ult::Hole,
        BossKind::Titan(_) => Ult::Dragon,
        BossKind::Known(Zone::Heart, _) => return None,
        BossKind::Known(Zone::Rust, _) => Ult::Thorns,
        // se ve en el espejo
        BossKind::Known(Zone::Coral, _) | BossKind::Last(Last::Medusa) => Ult::Glare,
        // el ojo que nunca dejó de mirar
        BossKind::Known(Zone::Station, _) | BossKind::Last(Last::Core) => Ult::Nova,
        BossKind::Known(Zone::Crystal, _) => Ult::Hole,
        BossKind::Known(..) => Ult::Hydra,
        BossKind::Last(Last::Digger) => Ult::Lava,
        // dos en uno contra muchos
        BossKind::Fused(..) => Ult::Army,
        BossKind::Forged(_) => Ult::Giant,
        // un púlsar es un reloj
        BossKind::Husk(_) => Ult::Still,
        BossKind::Maw => Ult::Nova,
    })
}

/// Un poder prestado que pasa flotando.
pub struct Echo {
    pub ult: Ult,
    pub pos: Vec2,
    t: f32,
    /// Ya lo agarraste: va contigo hasta que se pueda soltar.
    held: bool,
}

/// El miedo del jefe de ahora.
#[derive(Default)]
pub struct Fear {
    pub of: Option<Ult>,
    /// Segundos que le quedan sin coraza.
    pub open: f32,
    pub breaks: u32,
    pub echo: Option<Echo>,
    echo_t: f32,
    /// Para dibujar: acaba de romperse, o de rehacerse.
    flash: f32,
    /// Segundos para volver a sonar como metal.
    tink: f32,
    /// Con el botón de cambiar ya pasaste por el que hace falta.
    shown: f32,
    told: bool,
    /// El que anda suelto es prestado.
    pub lent: bool,
}

impl Run {
    pub fn owned(&self, u: Ult) -> Option<&Own> {
        self.powers.iter().find(|o| o.ult == u)
    }

    /// Se queda con él (o con su nivel nuevo) y se lo pone.
    pub fn keep_power(&mut self, u: Ult, lv: u8) {
        match self.powers.iter_mut().find(|o| o.ult == u) {
            Some(o) => {
                o.lv = o.lv.max(lv);
                o.worn = 0.0;
            }
            None => self.powers.push(Own {
                ult: u,
                lv,
                worn: 0.0,
                used: 0,
            }),
        }
        self.wear_power(u);
    }

    pub fn wear_power(&mut self, u: Ult) {
        if let Some(o) = self.owned(u).copied() {
            self.ult = Some(u);
            self.ult_lv = o.lv;
        }
    }

    /// Cuántas veces más cuesta llenar el que traes puesto.
    pub fn strain(&self) -> f32 {
        self.ult
            .and_then(|u| self.owned(u))
            .map_or(1.0, |o| 1.0 + o.worn * o.ult.strain())
    }

    /// Acabas de soltar uno de los tuyos.
    pub fn tire(&mut self, u: Ult) {
        for o in self.powers.iter_mut() {
            if o.ult == u {
                o.worn = (o.worn + 1.0).min(MAX_WORN);
                o.used += 1;
            } else {
                o.worn = (o.worn - 0.5).max(0.0);
            }
        }
    }

    fn rest_powers(&mut self, dt: f32) {
        let on = self.ult;
        for o in self.powers.iter_mut() {
            let k = if Some(o.ult) == on { SLOW_REST } else { REST };
            o.worn = (o.worn - dt / k).max(0.0);
        }
    }

    /// Lo que menos le has enseñado al Corazón.
    fn least_shown(&self, not: Option<Ult>) -> Option<Ult> {
        self.powers
            .iter()
            .filter(|o| Some(o.ult) != not)
            .min_by_key(|o| (o.used, (Some(o.ult) == self.ult) as u8))
            .map(|o| o.ult)
    }
}

impl Game {
    // ───────────────────────── el miedo ─────────────────────────

    /// A qué le va a temer el jefe de esta ruta. El primero de todos viene sin coraza.
    pub fn dread_of(&self, kind: BossKind) -> Option<Ult> {
        if self.run.cleared == 0 && self.run.lap == 0 {
            return None;
        }
        fears(kind)
    }

    pub fn start_fear(&mut self) {
        let heart = self.run.zone == Zone::Heart;
        let of = if heart {
            self.heart_fear(None)
        } else {
            self.dread_of(self.run.boss.kind)
        };
        self.fear = Fear {
            of,
            echo_t: ECHO_AT,
            ..Default::default()
        };
    }

    /// Al Corazón le asusta lo que no ha visto: el que menos has usado. Si solo traes uno, ya lo
    /// conoce, y hay que esperar un eco.
    fn heart_fear(&self, was: Option<Ult>) -> Option<Ult> {
        if self.run.powers.len() > 1 {
            return self.run.least_shown(was);
        }
        let other: Vec<Ult> = ULTS
            .into_iter()
            .filter(|u| self.run.owned(*u).is_none() && Some(*u) != was)
            .collect();
        other.get(gen_range(0, other.len().max(1))).copied()
    }

    /// Está peleando otro en lugar del Corazón.
    pub fn visited(&self) -> bool {
        self.heart().is_some_and(|h| h.called.is_some())
    }

    /// Trae la coraza puesta.
    pub fn armored(&self) -> bool {
        self.stage == Stage::Boss && self.fear.of.is_some() && self.fear.open <= 0.0
    }

    /// El fuego de Volkán anda suelto en la pelea.
    pub fn volkan_burns(&self) -> bool {
        let hot = self
            .power
            .as_ref()
            .is_some_and(|w| w.ult == Ult::Lava && w.age() > 0.45);
        hot || self.fear.of == Some(Ult::Lava) && self.fear.open > 0.0
    }

    /// Cuánto le entra al jefe por su coraza.
    pub fn dread(&self) -> f32 {
        if self.stage != Stage::Boss || self.fear.of.is_none() {
            1.0
        } else if self.fear.open > 0.0 {
            BARE
        } else {
            let (armor, glance) = if self.run.zone == Zone::Heart {
                (HEART_ARMOR, HEART_GLANCE)
            } else {
                (ARMOR, GLANCE)
            };
            // un definitivo al que no le teme apenas la raspa
            if self.tool == Tool::Power {
                armor * glance
            } else {
                armor
            }
        }
    }

    /// El definitivo que anda suelto entra sin freno: es tuyo y ya le tumbó la coraza.
    pub fn unbound(&self) -> bool {
        !self.fear.lent && !self.armored()
    }

    /// El poder al que le teme, si está saliendo ahora mismo.
    fn scares(&self, w: &Power) -> bool {
        Some(w.ult) == self.fear.of && w.age() > 0.45
    }

    pub fn update_fear(&mut self, dt: f32) {
        self.run.rest_powers(dt);
        self.fear.flash -= dt;
        self.fear.tink -= dt;
        self.fear.shown -= dt;
        self.update_echo(dt);
        if self.stage != Stage::Boss || self.staging() || self.titan_hush() || self.debut() || !self.alive {
            return;
        }
        let Some(of) = self.fear.of else { return };
        if self.visited() {
            return;
        }
        if self.power.as_ref().is_some_and(|w| self.scares(w)) {
            if self.fear.open <= 0.0 {
                self.break_armor(of);
            }
            let open = if self.fear.lent { LENT_OPEN } else { OPEN };
            self.fear.open = self.fear.open.max(open);
        } else if self.fear.open > 0.0 {
            self.fear.open -= dt;
            if self.fear.open <= 0.0 {
                self.mend_armor();
            }
        }
        if !self.fear.told && self.stage_t > 5.0 && self.tip.is_none() {
            self.fear.told = true;
            if !std::mem::replace(&mut self.run.told_fear, true) {
                let have = self.run.owned(of).is_some();
                self.tip = Some((
                    "TRAE CORAZA".into(),
                    if have {
                        "SUÉLTALE EL PODER AL QUE LE TEME"
                    } else {
                        "AGARRA EL ECO DEL PODER AL QUE LE TEME"
                    }
                    .into(),
                    7.0,
                ));
            }
        }
        // sin el poder que hace falta, el eco
        if self.run.owned(of).is_none() && self.fear.echo.is_none() && self.fear.open < 6.0 {
            self.fear.echo_t -= dt;
            if self.fear.echo_t <= 0.0 {
                // uno por pelea; con los colosos y el Corazón, que duran, vuelve cada tanto
                self.fear.echo_t = if self.titan.is_some() {
                    ECHO_AGAIN
                } else {
                    f32::INFINITY
                };
                let b = self.bounds;
                self.fear.echo = Some(Echo {
                    ult: of,
                    pos: vec2(b.x * gen_range(0.42, 0.60), -12.0),
                    t: 0.0,
                    held: false,
                });
                self.banner("UN ECO", "UN PODER PRESTADO: LE ABRE LA CORAZA UN MOMENTO", of.ramp());
                self.snd(Sfx::Star);
            }
        }
    }

    fn break_armor(&mut self, of: Ult) {
        let p = self.boss_center();
        self.fear.breaks += 1;
        self.fear.flash = 1.2;
        self.banner("CORAZA ROTA", "¡AHORA SÍ LE ENTRA TODO!", Ramp::Gold);
        if self.run.zone == Zone::Heart {
            self.run.mind.say(if self.fear.breaks == 1 {
                "ESO NO ME LO HABÍAS ENSEÑADO."
            } else {
                "¿CUÁNTOS MÁS TIENES ESCONDIDOS?"
            });
        }
        self.slowmo = self.slowmo.max(0.45);
        self.shake = self.shake.max(9.0);
        self.flash = self.flash.max(0.3);
        self.push_wave(p, 3.0, 420.0);
        for (k, r) in [Ramp::Steel, of.ramp(), Ramp::Gold].into_iter().enumerate() {
            self.ring_fx(p, 130.0 + 80.0 * k as f32, 0.7, r);
        }
        // las placas salen volando
        for k in 0..26 {
            let d = Vec2::from_angle(k as f32 / 26.0 * TAU + gen_range(-0.1, 0.1));
            self.parts.spark(
                p + d * gen_range(16.0, 40.0),
                d * gen_range(90.0, 230.0),
                gen_range(0.6, 1.2),
                0.8,
                if k % 3 == 0 { Ramp::Gold } else { Ramp::Steel },
                3,
                k % 2 == 0,
            );
        }
        self.parts.burst(p, Ramp::Steel, 40, 210.0, 0.9);
        self.snd(Sfx::ShieldBreak);
        self.snd(Sfx::Slam);
        self.note(&format!("coraza rota con {of:?} a los {:.0}s", self.stage_t));
    }

    fn mend_armor(&mut self) {
        self.fear.open = 0.0;
        self.fear.flash = 0.8;
        if self.run.zone == Zone::Heart {
            self.fear.of = self.heart_fear(self.fear.of);
            self.run.mind.say("ESE YA ME LO APRENDÍ.");
        }
        let p = self.boss_center();
        self.float_text(p + vec2(0.0, -26.0), "SE REHIZO LA CORAZA", Ramp::Steel);
        self.ring_fx(p, 90.0, 0.5, Ramp::Steel);
        self.snd(Sfx::Grow);
    }

    /// Algo le pegó a la coraza: chispas de metal.
    pub fn tink(&mut self, p: Vec2) {
        if self.armored() && self.fear.tink <= 0.0 {
            self.fear.tink = 0.11;
            self.parts.burst(p, Ramp::Steel, 3, 110.0, 0.22);
        }
    }

    pub fn boss_center(&self) -> Vec2 {
        let mut v = Vec::new();
        if let Some(b) = &self.boss {
            b.targets(&mut v);
        }
        self.titan_targets(&mut v);
        v.extend(self.forged_foe().map(|f| f.ship.pos));
        v.first().copied().unwrap_or(self.bounds * vec2(0.75, 0.5))
    }

    fn update_echo(&mut self, dt: f32) {
        let Some(mut e) = self.fear.echo.take() else { return };
        if self.stage != Stage::Boss || !self.alive {
            return;
        }
        let b = self.bounds;
        e.t += dt;
        if e.held {
            let goal = self.player + Vec2::from_angle(self.time * 7.0) * 15.0;
            e.pos += (goal - e.pos) * (1.0 - (-14.0 * dt).exp());
            if self.power.is_none() && self.cut <= 0.0 {
                self.float_text(self.player + vec2(0.0, -18.0), e.ult.name(), e.ult.ramp());
                self.cut_tag = Some("UN ECO");
                self.release(e.ult, 1.0);
                // prestado: pega menos, y la coraza se rehace pronto
                self.fear.lent = true;
                if let Some(w) = &mut self.power {
                    w.dps *= LENT;
                }
                return;
            }
        } else {
            // baja meciéndose y se queda un rato a tu alcance
            let y = if e.t < 2.0 {
                -12.0 + (b.y * 0.5 + 12.0) * (1.0 - (1.0 - e.t / 2.0).powi(3))
            } else {
                b.y * (0.5 + 0.26 * ((e.t - 2.0) * 0.8).sin())
            };
            e.pos.y = y;
            e.pos.x -= dt * b.x * 0.022;
            if gen_range(0.0, 1.0) < dt * 24.0 {
                self.parts.spark(
                    e.pos + rand_dir() * 8.0,
                    rand_dir() * 16.0,
                    0.6,
                    0.6,
                    e.ult.ramp(),
                    1,
                    true,
                );
            }
            if e.pos.distance(self.player) < 17.0 {
                e.held = true;
                self.snd(Sfx::Power);
                self.ring_fx(e.pos, 70.0, 0.5, e.ult.ramp());
                self.parts.burst(e.pos, e.ult.ramp(), 24, 130.0, 0.6);
            }
            if e.t > 15.0 {
                self.parts.burst(e.pos, e.ult.ramp(), 14, 70.0, 0.6);
                return;
            }
        }
        self.fear.echo = Some(e);
    }

    /// Dónde está el eco, para quien lo busque.
    pub fn echo_at(&self) -> Option<Vec2> {
        self.fear.echo.as_ref().filter(|e| !e.held).map(|e| e.pos)
    }

    // ───────────────────────── cambiar ─────────────────────────

    /// El que entraría con el botón: primero el que hace falta, y luego los demás en orden.
    pub fn next_power(&self) -> Option<Ult> {
        let now = self.run.ult?;
        let own = &self.run.powers;
        if own.len() < 2 {
            return None;
        }
        let want = self.wanted().filter(|u| *u != now && self.fear.shown <= 0.0);
        if want.is_some_and(|u| self.run.owned(u).is_some()) {
            return want;
        }
        let i = own.iter().position(|o| o.ult == now)?;
        Some(own[(i + 1) % own.len()].ult)
    }

    /// El poder que pide el jefe de ahora, o el que viene.
    pub fn wanted(&self) -> Option<Ult> {
        match self.stage {
            Stage::Boss if self.fear.open <= 0.0 => self.fear.of,
            Stage::Boss => None,
            _ if self.run.zone == Zone::Heart => None,
            _ => self.dread_of(self.run.boss.kind),
        }
    }

    pub fn swap_power(&mut self) {
        match self.next_power() {
            Some(u) if self.power.is_none() && self.alive => {
                if Some(u) == self.wanted() {
                    self.fear.shown = 3.0;
                }
                self.put_on(u);
            }
            _ => self.snd(Sfx::Deny),
        }
    }

    /// Se pone otro. La carga pasa completa: si el que dejas estaba cansado, rinde más.
    pub fn put_on(&mut self, u: Ult) {
        if self.run.ult == Some(u) || self.run.owned(u).is_none() {
            return;
        }
        let pool = self.run.ult_charge * self.run.strain();
        self.run.wear_power(u);
        self.run.ult_charge = (pool / self.run.strain()).min(1.0);
        self.fear.shown = self.fear.shown.max(0.01);
        self.swap_t = 0.0;
        self.snd(Sfx::Reflect);
        if !self.paused {
            self.float_text(self.player + vec2(0.0, -16.0), u.name(), u.ramp());
            self.ring_fx(self.player, 46.0, 0.35, u.ramp());
        }
    }

    /// El botón de cambiar, a la izquierda del de la habilidad.
    pub fn swap_button(&self) -> Option<(Vec2, f32)> {
        self.next_power()?;
        let (c, r) = self.ult_button();
        Some((c - vec2(r + 16.0, -5.0), 9.0))
    }

    /// Los poderes que tienes, en el panel de la pausa.
    pub fn power_slots(&self, r: Rect) -> Vec<Rect> {
        let n = self.run.powers.len();
        let per = ((r.w - 8.0) / 17.0).floor().max(1.0) as usize;
        (0..n)
            .map(|i| {
                Rect::new(
                    r.x + 6.0 + 17.0 * (i % per) as f32,
                    r.y + 16.0 + 17.0 * (i / per) as f32,
                    15.0,
                    15.0,
                )
            })
            .collect()
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// El botón chico: el poder que entraría, con sus dos flechas.
    pub fn draw_swap_button(&self, txt: &Txt, mats: &Mats) {
        let (Some((c, r)), Some(u)) = (self.swap_button(), self.next_power()) else {
            return;
        };
        if self.power.is_some() {
            return;
        }
        let t = self.time;
        let need = Some(u) == self.wanted();
        let col = ramp_color(u.ramp(), 0.7);
        if need {
            // este es el que hace falta
            let g = r + 2.5 + 1.5 * (t * 7.0).sin();
            ring(c, g, alpha(if (t * 3.0).fract() < 0.5 { WHITE } else { pal(10) }, 0.9));
        }
        draw_poly(c.x + 0.5, c.y + 0.5, 20, r, 0.0, Color::new(0.05, 0.04, 0.1, 0.82));
        ring(c, r - 1.0, alpha(col, if need { 1.0 } else { 0.55 }));
        draw_icon(u.icon(), c + 0.5, 1.0, u.ramp(), if need { 1.0 } else { 0.7 });
        let at = c + vec2(-r + 1.0, -r + 1.0);
        draw_poly(at.x, at.y, 12, 5.5, 0.0, pal(25));
        draw_icon(&iconos::SWAP, at + 0.5, 1.0, Ramp::Steel, 1.0);
        if !self.pad.enabled {
            gl_use_material(&mats.text_ui);
            txt.draw(
                "C",
                (c.x - 2.0).round(),
                c.y - r - 5.0,
                8,
                if need { pal(10) } else { pal(21) },
            );
            gl_use_material(&mats.ui);
        }
    }

    /// Puntos de cansancio debajo de un icono.
    pub fn draw_worn(&self, worn: f32, at: Vec2) {
        let n = worn.ceil() as usize;
        for i in 0..n.min(4) {
            let k = (worn - i as f32).clamp(0.0, 1.0);
            let c = if k > 0.66 {
                pal(8)
            } else if k > 0.33 {
                pal(27)
            } else {
                pal(26)
            };
            draw_rectangle(at.x + 3.0 * i as f32 - 1.5 * n as f32, at.y, 2.0, 2.0, c);
        }
    }

    /// Debajo de la barra del jefe: a qué le teme, o cuánto le queda sin coraza. Dice cuánto ocupa.
    pub fn draw_fear(&self, txt: &Txt, mats: &Mats, cx: f32, y: f32, barw: f32) -> f32 {
        let Some(u) = self.fear.of.filter(|_| self.stage == Stage::Boss) else {
            return 0.0;
        };
        if self.staging() || self.titan_hush() || self.visited() {
            return 0.0;
        }
        let t = self.time;
        let f = &self.fear;
        let put = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y.round(), 8, c);
            gl_use_material(&mats.ui);
        };
        if f.open > 0.0 {
            // sin coraza: la cuenta
            let k = (f.open / OPEN).clamp(0.0, 1.0);
            let s = "SIN CORAZA";
            let w = txt.width(s, 8);
            let late = f.open < 5.0 && (t * 6.0).fract() < 0.5;
            let c = if late { pal(8) } else { pal(10) };
            let bw = (barw - w - 8.0).max(24.0);
            let x = (cx - (w + 6.0 + bw) * 0.5).round();
            draw_rectangle(x - 4.0, y - 1.0, w + bw + 14.0, 11.0, Color::new(0.05, 0.04, 0.1, 0.72));
            put(s, x, y + 7.0, c);
            draw_rectangle(x + w + 6.0, y + 3.0, bw, 3.0, pal(25));
            draw_rectangle(x + w + 6.0, y + 3.0, (bw * k).round(), 3.0, c);
            return 12.0;
        }
        let have = self.run.owned(u).is_some();
        let head = "LE TEME";
        let name = u.dread();
        let (w0, w1) = (txt.width(head, 8), txt.width(name, 8));
        let w = 12.0 + w0 + 4.0 + 15.0 + w1;
        let x = (cx - w * 0.5).round();
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        let c = ramp_color(u.ramp(), 0.72 + 0.28 * pulse);
        draw_rectangle(x - 4.0, y - 1.0, w + 8.0, 11.0, Color::new(0.05, 0.04, 0.1, 0.80));
        let edge = if f.flash > 0.0 && (t * 16.0).fract() < 0.5 {
            WHITE
        } else {
            alpha(pal(21), 0.5)
        };
        frame(x - 4.0, y - 1.0, w + 8.0, 11.0, 1.0, edge);
        draw_icon(&iconos::PLATE, vec2(x + 4.5, y + 4.5), 1.0, Ramp::Steel, 1.0);
        put(head, x + 12.0, y + 7.0, pal(20));
        draw_icon(u.icon(), vec2(x + 12.0 + w0 + 8.5, y + 4.5), 1.0, u.ramp(), 1.0);
        put(name, x + 12.0 + w0 + 18.0, y + 7.0, if have { c } else { pal(21) });
        12.0
    }

    /// Las rayas de metal sobre la barra del jefe.
    pub fn draw_armor_bar(&self, x0: f32, y: f32, w: f32) {
        if !self.armored() || self.visited() {
            return;
        }
        let t = self.time;
        let n = (w / 6.0) as i32;
        for i in 0..n {
            let x = x0 + i as f32 * 6.0;
            let shine = ((i as f32 * 0.09 - t * 0.7).rem_euclid(1.0) < 0.08) as u8 as f32;
            draw_rectangle(x, y, 2.0, 4.0, mix(pal(21), WHITE, shine));
            draw_rectangle(x + 2.0, y, 1.0, 4.0, pal(24));
        }
    }

    /// El eco, flotando en el mundo.
    pub fn draw_echo(&self) {
        let Some(e) = &self.fear.echo else { return };
        let t = self.time;
        let p = e.pos.round();
        let col = ramp_color(e.ult.ramp(), 0.75);
        let fade = e.t > 12.0 && !e.held && (t * 9.0).fract() < 0.4;
        if fade {
            return;
        }
        let r = 11.0 + 1.3 * (t * 5.0).sin();
        disc(p, r + 4.0, alpha(col, 0.14));
        disc(p, r, alpha(pal(25), 0.86));
        ring(p, r, col);
        for k in 0..6 {
            let a = t * 1.8 + k as f32 * TAU / 6.0;
            let q = (p + Vec2::from_angle(a) * (r + 4.0)).round();
            draw_rectangle(q.x, q.y, 2.0, 2.0, if k % 2 == 0 { WHITE } else { col });
        }
        draw_icon(e.ult.icon(), p + 0.5, 1.0, e.ult.ramp(), 1.0);
    }

    /// En la mesa de rutas: a qué le teme ese jefe y si ya lo tienes. Dice cuántos renglones ocupó.
    pub fn draw_route_fear(&self, txt: &Txt, mats: &Mats, kind: BossKind, mid: f32, y: f32, w: f32) -> f32 {
        let Some(u) = self.dread_of(kind) else { return 0.0 };
        let have = self.run.owned(u).is_some();
        let (head, name) = ("LE TEME", u.dread());
        let (w0, w1) = (txt.width(head, 8), txt.width(name, 8));
        let tick = if have { 9.0 } else { 0.0 };
        let long = w0 + 18.0 + w1 + tick <= w - 4.0;
        let c = if have { ramp_color(u.ramp(), 0.8) } else { pal(21) };
        let put = |s: &str, x: f32, y: f32, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x.round(), y, 8, c);
            gl_use_material(&mats.ui);
        };
        let yes = |x: f32, y: f32| {
            // ya lo tienes
            for (dx, dy) in [
                (0.0, -4.0),
                (1.0, -3.0),
                (2.0, -2.0),
                (3.0, -3.0),
                (4.0, -4.0),
                (5.0, -5.0),
            ] {
                draw_rectangle(x.round() + dx, y + dy, 1.0, 3.0, pal(12));
            }
        };
        let tot = w0 + 15.0 + if long { 3.0 + w1 + tick } else { 0.0 };
        let mut x = (mid - tot * 0.5).round();
        put(head, x, y, pal(20));
        x += w0 + 3.0;
        let ramp = if have { u.ramp() } else { Ramp::Steel };
        draw_icon(u.icon(), vec2(x + 5.0, y - 3.0), 1.0, ramp, 1.0);
        x += 15.0;
        if long {
            put(name, x, y, c);
            if have {
                yes(x + w1 + 2.0, y);
            }
            return 1.0;
        }
        // (si la carta es angosta, el nombre puede no caber ni solo)
        let lines = crate::dibujo_mente::wrap(txt, name, w - 6.0 - tick);
        for (i, l) in lines.iter().enumerate() {
            let lw = txt.width(l, 8);
            let y = y + 9.0 * (i as f32 + 1.0);
            let last = i + 1 == lines.len() && have;
            let x = mid - (lw + if last { tick } else { 0.0 }) * 0.5;
            put(l, x, y, c);
            if last {
                yes(x + lw + 2.0, y);
            }
        }
        1.0 + lines.len() as f32
    }
}

pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * k,
        a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k,
        a.a + (b.a - a.a) * k,
    )
}

/// Cuál enseñar primero entre las que se pueden ganar: nunca más de tres.
pub fn table(spoils: &[Ult], run: &Run) -> Vec<(Ult, u8)> {
    let next = |u: Ult| match run.owned(u) {
        Some(o) => (o.lv + 1).min(TOP),
        None => 1,
    };
    let topped = |u: Ult| run.owned(u).is_some_and(|o| o.lv >= TOP);
    let mut v: Vec<(Ult, u8)> = Vec::new();
    for u in spoils {
        if !topped(*u) && v.iter().all(|x| x.0 != *u) && v.len() < 3 {
            v.push((*u, next(*u)));
        }
    }
    // lo que sobre, para reforzar: primero el que traes puesto
    let mut own: Vec<Ult> = run.ult.into_iter().collect();
    own.extend(run.powers.iter().map(|o| o.ult).filter(|u| Some(*u) != run.ult));
    for u in own {
        if v.len() < 3 && !topped(u) && v.iter().all(|x| x.0 != u) {
            v.push((u, next(u)));
        }
    }
    if v.is_empty() {
        // todo al máximo: la mesa no se queda vacía
        v.extend(run.ult.map(|u| (u, TOP)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sellos::seals;

    #[test]
    fn todo_poder_le_sirve_a_alguien() {
        use crate::jefes::Mutation;
        let all = [
            BossKind::Titan(Zone::Sea),
            BossKind::Titan(Zone::City),
            BossKind::Titan(Zone::Crystal),
            BossKind::Titan(Zone::Eden),
            BossKind::Known(Zone::Rust, Mutation::None),
            BossKind::Known(Zone::Coral, Mutation::None),
            BossKind::Known(Zone::Station, Mutation::None),
            BossKind::Known(Zone::Corona, Mutation::None),
            BossKind::Fused(Zone::Rust, Zone::Coral),
            BossKind::Forged(false),
            BossKind::Husk(crate::pulsar::Husk::Pulsar),
            BossKind::Maw,
        ];
        for u in ULTS {
            assert!(all.iter().any(|k| fears(*k) == Some(u)), "{u:?} no asusta a nadie");
        }
        // ningún jefe le teme a lo que él mismo regala
        for k in all {
            assert!(fears(k) != Ult::from_boss(k), "{k:?}");
        }
        for lap in 0..2 {
            for s in seals(lap) {
                assert!(s.fear().is_some());
            }
        }
    }

    #[test]
    fn repetir_cansa_y_cambiar_descansa() {
        let mut r = Run::blank();
        r.keep_power(Ult::Army, 1);
        r.keep_power(Ult::Nova, 1);
        r.wear_power(Ult::Army);
        let fresh = r.strain();
        r.tire(Ult::Army);
        r.tire(Ult::Army);
        assert!(r.strain() > fresh * 2.0);
        r.wear_power(Ult::Nova);
        assert!(r.strain() < 1.01);
        for _ in 0..60 {
            r.rest_powers(2.0);
        }
        r.wear_power(Ult::Army);
        assert!(r.strain() < 1.01, "{}", r.strain());
    }
}
