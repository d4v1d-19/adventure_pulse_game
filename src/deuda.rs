//! La deuda de las naves.
//!
//! Cada nave de otra realidad es la única que cuida la suya. Si te la llevas un escenario entero,
//! allá se quedan solos una ronda; si sigues con ella, la cuenta sube, y mientras sube nuestra
//! realidad se va rasgando: se abren fallas, agujeros por donde se ve la de ella. Se tragan las
//! balas de todos, queman a quien las toca (a los enemigos también) y, con dos rondas de deuda,
//! por ahí se cuelan naves de aquel lado.
//!
//! A la tercera ronda ya no se elige ruta: su realidad te llama y hay que ir con esa nave a
//! ayudarla. Allá el mundo se está deshaciendo en fallas y se cosen quedándote encima de cada una.
//! Si coses las que hacen falta antes de que no quede nada, esa realidad queda en paz y la nave se
//! queda contigo sin deber nada más. Si caes allá, o se deshace, esa realidad se apaga: la nave
//! ya no vuelve a venir en lo que queda de la partida.
//!
//! La tuya no le debe nada a nadie, y la que cayó al agujero negro ya no tiene a dónde volver.

use crate::criaturas::Pose;
use crate::dibujo::{line, ring};
use crate::flaqueza::Blow;
use crate::flota::{paint_ship, Form, FORMS};
use crate::gfx::*;
use crate::grieta::{Phase, World};
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

/// Rondas seguidas con la misma nave para que su realidad te llame.
pub const DUE: u8 = 3;
/// Segundos de vuelo para que un escenario cuente como una ronda con esa nave.
const ROUND: f32 = 35.0;
/// Fallas que hay que coser para salvar una realidad, y lo que tarda cada una.
pub const NEED: u32 = 6;
const SEW: f32 = 1.5;
/// Lo que se pierde de esa realidad por segundo, por cada falla abierta.
const DRAIN: f32 = 0.021;
/// Lo que avisa una falla antes de abrirse.
const WARN: f32 = 1.3;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: f32, y: f32) -> f32 {
    ((x * 12.9898 + y * 78.233).sin() * 43758.547).fract().abs()
}

impl Form {
    /// La realidad de donde la sacaste, si queda alguien a quien dejar solo.
    pub fn home(self) -> Option<World> {
        match self {
            Form::Night => Some(World::Night),
            Form::War => Some(World::War),
            Form::Dino => Some(World::Dino),
            Form::Throne => Some(World::Throne),
            Form::Paper => Some(World::Page),
            Form::Light => Some(World::Grid),
            // (allá el tiempo solo camina con ella: mientras no está, no pasa nada)
            Form::Own | Form::Minute | Form::Eclipse => None,
        }
    }

    /// La nave que cuida esa realidad.
    pub fn of(w: World) -> Option<Form> {
        FORMS.into_iter().find(|f| f.home() == Some(w))
    }
}

/// Un agujero por donde se ve otra realidad.
pub struct Tear {
    pub pos: Vec2,
    pub r: f32,
    /// Segundos desde que avisó.
    t: f32,
    life: f32,
    /// Qué tan cosida va (0..1): solo allá.
    sewn: f32,
    ramp: Ramp,
    seed: f32,
    spit: f32,
    tick: f32,
    done: bool,
}

impl Tear {
    /// Qué tan abierta está (0..1).
    pub fn open(&self) -> f32 {
        ease(WARN, WARN + 0.35, self.t) * (1.0 - ease(self.life - 0.5, self.life, self.t))
    }
}

/// Lo que pasa allá mientras la ayudas.
pub struct Rescue {
    pub form: Form,
    /// Cuánto queda de esa realidad (0..1).
    pub whole: f32,
    pub sewn: u32,
    t: f32,
    next: f32,
    /// Ya se decidió: `true` si quedó a salvo.
    pub over: Option<bool>,
    /// Segundos desde que volviste.
    back: f32,
}

#[derive(Default)]
pub struct Debt {
    /// Rondas seguidas que lleva cada una lejos de su realidad.
    pub away: [u8; 9],
    /// Segundos volados con cada una en este escenario.
    secs: [f32; 9],
    /// Las que ya no vienen (su realidad se apagó) y las que quedaron en paz.
    pub lost: u16,
    pub calm: u16,
    pub tears: Vec<Tear>,
    next: f32,
    /// La que llama, mientras se lee el aviso.
    pub call: Option<Form>,
    pub rescue: Option<Rescue>,
    told: u8,
}

impl Debt {
    pub fn rescale(&mut self, k: Vec2) {
        for t in self.tears.iter_mut() {
            t.pos *= k;
        }
    }
}

fn bit(f: Form) -> u16 {
    1 << f as u16
}

impl Game {
    // ───────────────────────── la cuenta ─────────────────────────

    /// ¿Esta nave deja a alguien solo cuando te la llevas?
    pub fn owes(&self, f: Form) -> bool {
        let d = &self.run.debt;
        f.home().is_some() && (d.lost | d.calm) & bit(f) == 0 && !self.duo_on()
    }

    /// Su realidad se apagó: ya no viene.
    pub fn form_lost(&self, f: Form) -> bool {
        self.run.debt.lost & bit(f) != 0
    }

    /// Quedó en paz: ya no debe nada.
    pub fn form_calm(&self, f: Form) -> bool {
        self.run.debt.calm & bit(f) != 0
    }

    /// Rondas que lleva fuera la que traes.
    pub fn debt_of(&self) -> u8 {
        let f = self.run.form;
        if self.owes(f) {
            self.run.debt.away[f as usize]
        } else {
            0
        }
    }

    /// Ya hay una realidad que se apagó: sus grietas no vuelven a abrirse.
    pub fn world_dark(&self, w: World) -> bool {
        Form::of(w).is_some_and(|f| self.form_lost(f))
    }

    pub fn rescuing(&self) -> bool {
        self.run.debt.rescue.is_some()
    }

    /// Terminó un escenario: la nave con la que más volaste lleva una ronda más fuera, y las
    /// demás descansan una. Devuelve la que ya tiene que volver.
    fn settle_debt(&mut self) -> Option<Form> {
        let secs = std::mem::take(&mut self.run.debt.secs);
        let most = FORMS
            .into_iter()
            .filter(|f| self.owes(*f) && secs[*f as usize] >= ROUND)
            .max_by(|a, b| secs[*a as usize].total_cmp(&secs[*b as usize]));
        for f in FORMS {
            let n = &mut self.run.debt.away[f as usize];
            if Some(f) == most {
                *n = (*n + 1).min(DUE);
            } else {
                *n = n.saturating_sub(1);
            }
        }
        if let Some(f) = most {
            self.note(&format!("deuda {f:?} {}", self.run.debt.away[f as usize]));
        }
        FORMS
            .into_iter()
            .find(|f| self.owes(*f) && self.run.debt.away[*f as usize] >= DUE)
    }

    /// Antes de poner la mesa de rutas: si una realidad te llama, no hay mesa.
    pub fn debt_calls(&mut self) -> bool {
        if self.duo_on() || self.run.zone == Zone::Heart {
            return false;
        }
        let Some(f) = self.settle_debt() else { return false };
        self.run.debt.call = Some(f);
        self.pick = PickKind::Call;
        self.pick_t = 0.0;
        self.mode = Mode::Pick;
        self.pad.drag_id = None;
        self.snd(Sfx::Portal);
        self.snd(Sfx::Warning);
        self.note(&format!("llama {f:?}"));
        true
    }

    /// Al empezar un escenario: cuánto lleva fuera la que traes.
    pub fn debt_notice(&mut self) {
        let f = self.run.form;
        let d = self.debt_of();
        if d == 0 {
            return;
        }
        let title = if d == 1 {
            format!("{} LLEVA 1 RONDA LEJOS DE SU REALIDAD", f.name())
        } else {
            format!("{} LLEVA {d} RONDAS LEJOS DE SU REALIDAD", f.name())
        };
        let sub = if d + 1 >= DUE {
            "UNA MÁS Y TENDRÁS QUE IR A AYUDARLA"
        } else {
            "LA NUESTRA SE EMPIEZA A RASGAR"
        };
        self.tip = Some((title, sub.into(), 7.0));
    }

    // ───────────────────────── las fallas ─────────────────────────

    fn tear_at(&self, wide: bool) -> Vec2 {
        let b = self.bounds;
        let (x0, x1) = match (wide, self.rift.world) {
            // en el trono no te puedes ir a la izquierda
            (true, Some(World::Throne)) => (0.57, 0.93),
            (true, _) => (0.14, 0.88),
            _ => (0.28, 0.90),
        };
        let mut best = b * 0.6;
        let mut far = 0.0;
        for _ in 0..12 {
            let q = vec2(gen_range(x0, x1) * b.x, gen_range(0.16, 0.86) * b.y);
            let d = self
                .run
                .debt
                .tears
                .iter()
                .map(|t| t.pos.distance(q) * 0.6)
                .fold(q.distance(self.player), f32::min);
            if d > far {
                (best, far) = (q, d);
            }
            if d > 96.0 {
                break;
            }
        }
        best
    }

    fn open_tear(&mut self, ramp: Ramp, rescue: bool) {
        let pos = self.tear_at(rescue);
        self.run.debt.tears.push(Tear {
            pos,
            r: if rescue { 17.0 } else { gen_range(15.0, 21.0) },
            t: 0.0,
            life: if rescue { 9999.0 } else { WARN + gen_range(5.5, 7.0) },
            sewn: 0.0,
            ramp,
            seed: gen_range(0.0, 90.0),
            spit: if rescue { gen_range(1.8, 2.6) } else { 0.0 },
            tick: 0.0,
            done: false,
        });
        self.snd(Sfx::Read);
    }

    /// Una nave del otro lado, con los colores de allá.
    fn intruder(&mut self, at: Vec2, ramp: Ramp) {
        let tier = (self.run.tier() * 0.55).max(0.6);
        let (root, _) = forge(Class::Common, tier, false);
        let mut theme = Theme::random();
        theme.ramp = ramp;
        theme.accent = pal(RAMPS[ramp as usize][1]);
        let mut s = Ship::new(root, Class::Common, theme, at);
        s.spawn = 0.0;
        s.ang = std::f32::consts::PI;
        scale_hp(&mut s.root, self.run.toughness() * 0.8);
        let f = Foe::new(
            s,
            Path::Sine {
                y0: at.y,
                amp: gen_range(12.0, 26.0),
                freq: gen_range(1.0, 1.7),
                speed: gen_range(34.0, 52.0),
                phase: gen_range(0.0, TAU),
            },
            Role::Grunt,
        );
        self.foes.push(f);
    }

    pub fn update_debt(&mut self, dt: f32) {
        if self.duo_on() {
            return;
        }
        let fighting = matches!(self.stage, Stage::Waves | Stage::Boss) && self.alive;
        if fighting && !self.rift.on() {
            self.run.debt.secs[self.run.form as usize] += dt;
        }
        if self.rescuing() {
            self.update_rescue(dt);
            self.update_tears(dt, true);
            return;
        }
        let d = self.debt_of();
        let star = matches!(self.run.zone, Zone::Heart | Zone::Nova | Zone::Hole);
        let calm = self.staging() || self.debut() || self.titan_hush() || self.nest.depth > 0 || self.nest.busy();
        if d > 0 && fighting && !star && !self.rift.on() && !calm {
            self.run.debt.next -= dt;
            if self.run.debt.next <= 0.0 && self.run.debt.tears.len() < d.min(2) as usize {
                self.run.debt.next = if d >= 2 { 8.0 } else { 14.0 } * gen_range(0.8, 1.2);
                let ramp = self.run.form.ramp();
                self.open_tear(ramp, false);
                if self.run.debt.told & 1 == 0 {
                    self.run.debt.told |= 1;
                    self.tip = Some((
                        "NUESTRA REALIDAD SE RASGA".into(),
                        "ESA NAVE LLEVA MUCHO LEJOS DE LA SUYA: NO TOQUES LAS FALLAS".into(),
                        7.0,
                    ));
                    if self.run.mind.voice.is_none() {
                        self.run.mind.say("ESA NAVE NO ES DE AQUÍ. SU MUNDO LA ESTÁ BUSCANDO.");
                    }
                }
            }
        } else if self.rift.on() || !fighting {
            // lo de allá no cruza con nosotros, ni se queda para la mesa de rutas
            self.run.debt.tears.clear();
        }
        self.update_tears(dt, false);
    }

    fn update_tears(&mut self, dt: f32, rescue: bool) {
        if self.run.debt.tears.is_empty() {
            return;
        }
        let mut tears = std::mem::take(&mut self.run.debt.tears);
        let p = self.player;
        let debt = self.debt_of();
        let dmg = 5.0 * self.run.toughness();
        for t in tears.iter_mut() {
            let was = t.t;
            t.t += dt;
            if was < WARN && t.t >= WARN {
                self.snd(Sfx::Collapse);
                self.shake = self.shake.max(3.5);
                self.ring_fx(t.pos, 150.0, 0.4, t.ramp);
                self.parts.burst(t.pos, t.ramp, 26, 150.0, 0.5);
                self.flash_light(t.pos, vec3(0.7, 0.5, 1.0), 110.0, 1.8, 0.35);
                if !rescue && debt >= 2 {
                    // con dos rondas de deuda, por ahí se cuela gente de allá
                    for k in 0..2 {
                        let at = t.pos + vec2(6.0, (k as f32 - 0.5) * 18.0);
                        self.intruder(at, t.ramp);
                    }
                    self.float_text(t.pos - vec2(0.0, t.r + 8.0), "SE COLARON DE ALLÁ", t.ramp);
                }
            }
            let open = t.open();
            if open < 0.5 {
                continue;
            }
            let r = t.r * open;
            // se traga lo que le caiga, sea de quien sea
            let at = t.pos;
            let n = self.ebullets.len() + self.bullets.len();
            self.ebullets.retain(|e| e.pos.distance(at) > r);
            self.bullets.retain(|b| b.pos.distance(at) > r);
            if self.ebullets.len() + self.bullets.len() < n && gen_range(0, 2) == 0 {
                self.parts.burst(at + rand_dir() * r * 0.7, t.ramp, 2, 60.0, 0.25);
            }
            let d = p.distance(at);
            if rescue {
                // allá se cosen: quédate encima
                // donde no puedes detenerte, basta con darle vueltas de cerca
                let reach = if self.rift.is(World::Grid) {
                    r * 3.4
                } else {
                    r * 1.42 + 4.0
                };
                let on = d < reach && self.alive && self.rift.phase == Phase::In;
                if on {
                    t.sewn += dt / SEW;
                    if gen_range(0.0, 1.0) < dt * 24.0 {
                        let a = gen_range(0.0, TAU);
                        let q = at + Vec2::from_angle(a) * r;
                        self.parts.spark(q, (at - q) * 2.4, 0.35, 0.0, Ramp::Gold, 1, true);
                    }
                } else {
                    t.sewn = (t.sewn - dt * 0.22).max(0.0);
                }
                if t.sewn >= 1.0 {
                    t.done = true;
                    continue;
                }
                // y mientras, escupe
                t.spit -= dt;
                if t.spit <= 0.0 && self.rift.phase == Phase::In && !self.rift.is(World::Grid) {
                    t.spit = gen_range(1.5, 2.3);
                    let aim = dir_or(p - at, Vec2::NEG_X);
                    let v = aim * 64.0 * self.bspeed();
                    for a in [-0.42f32, 0.0, 0.42] {
                        // si estás encima, salen hacia afuera: hay que moverse dentro del aro
                        let dir = if on { rot(v, a * 2.5 + 1.2) } else { rot(v, a) };
                        let from = at + dir_or(dir, Vec2::X) * (r + 3.0);
                        self.enemy_shot(from, dir, ShotKind::Dot);
                    }
                }
                continue;
            }
            // aquí queman: a ti y a los que tengas enfrente
            t.tick -= dt;
            if t.tick <= 0.0 {
                t.tick = 0.3;
                let hits: Vec<usize> = (0..self.foes.len())
                    .filter(|&i| {
                        let s = &self.foes[i].ship;
                        !s.dead && s.pos.distance(at) < r + s.reach * 0.5
                    })
                    .collect();
                for i in hits.into_iter().rev() {
                    if i < self.foes.len() {
                        let q = self.foes[i].ship.pos;
                        self.foe_hit(i, q, dmg, Vec2::ZERO);
                    }
                }
            }
            if d < r * 3.2 && d > 1.0 && self.held <= 0.0 {
                // jala un poco
                self.player += (at - p) / d * 13.0 * dt * (1.0 - d / (r * 3.2));
            }
            if d < r - 1.5 && self.invuln <= 0.0 && self.alive {
                self.hurt_by(Blow::Mine);
            }
        }
        let mut closed = 0;
        for t in tears.iter().filter(|t| t.done) {
            closed += 1;
            self.ring_fx(t.pos, 170.0, 0.5, Ramp::Gold);
            self.parts.ring(t.pos, Ramp::Gold, 30, 130.0, 0.5);
            self.push_wave(t.pos, 1.2, 300.0);
            self.float_text(t.pos - vec2(0.0, 14.0), "COSIDA", Ramp::Gold);
            self.add_score(800, t.pos, false);
            self.snd(Sfx::Dock);
            let at = t.pos;
            self.ebullets.retain(|e| e.pos.distance(at) > 70.0);
        }
        tears.retain(|t| !t.done && t.t < t.life);
        self.run.debt.tears = tears;
        if let Some(r) = self.run.debt.rescue.as_mut().filter(|_| closed > 0) {
            r.sewn += closed;
            r.whole = (r.whole + 0.05 * closed as f32).min(1.0);
        }
    }

    /// Qué tan lejos está `p` de una falla que quema (para el piloto de pruebas).
    pub fn debt_gap(&self, p: Vec2) -> f32 {
        if self.rescuing() {
            return f32::MAX;
        }
        self.run
            .debt
            .tears
            .iter()
            .map(|t| p.distance(t.pos) - t.r - 4.0)
            .fold(f32::MAX, f32::min)
    }

    /// A dónde ir allá: la falla sin coser que quede más cerca.
    pub fn debt_goal(&self) -> Option<Vec2> {
        if !self.rescuing() || self.rift.phase != Phase::In {
            return None;
        }
        let p = self.player;
        self.run
            .debt
            .tears
            .iter()
            .filter(|t| t.t > WARN * 0.5)
            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
            .map(|t| t.pos)
    }

    // ───────────────────────── la llamada ─────────────────────────

    /// Leíste el aviso: vas para allá, con ella.
    pub fn answer_call(&mut self) {
        let Some(f) = self.run.debt.call.take() else {
            self.offer_routes_now();
            return;
        };
        self.begin_rescue(f);
    }

    pub fn begin_rescue(&mut self, f: Form) {
        let Some(w) = f.home() else { return };
        self.resume_play();
        if self.run.form != f {
            self.swap_to(f);
        }
        self.flota.due = false;
        self.run.debt.tears.clear();
        self.run.debt.rescue = Some(Rescue {
            form: f,
            whole: 1.0,
            sewn: 0,
            t: 0.0,
            next: 1.2,
            over: None,
            back: 0.0,
        });
        self.stage = Stage::Clear;
        self.stage_t = 0.0;
        self.rift.leave();
        self.start_rift(Some(w));
        self.banners.clear();
        self.banner(f.world(), "ALLÁ YA NO QUEDA QUIEN LA DEFIENDA", f.ramp());
        self.note(&format!("rescate {f:?}"));
    }

    /// Caíste allá: esa realidad se queda sin nadie.
    pub fn rescue_fell(&mut self) {
        if let Some(r) = self.run.debt.rescue.as_mut().filter(|r| r.over.is_none()) {
            r.over = Some(false);
        }
    }

    /// ¿Se deja cerrar la grieta? Mientras no se decida lo de allá, no: salvo que el propio mundo
    /// diga que perdiste.
    pub fn rescue_holds(&mut self, prize: bool) -> bool {
        let w = self.rift.world;
        let Some(r) = self.run.debt.rescue.as_mut().filter(|r| r.over.is_none()) else {
            return false;
        };
        if !prize && w == Some(World::Throne) {
            r.over = Some(false);
            return false;
        }
        true
    }

    fn update_rescue(&mut self, dt: f32) {
        let Some(r) = self.run.debt.rescue.as_mut() else { return };
        let f = r.form;
        if let Some(saved) = r.over {
            if self.rift.on() {
                return;
            }
            // ya de vuelta: lo que pasó allá, pasó
            let first = r.back == 0.0;
            r.back += dt;
            let back = r.back;
            if first {
                self.run.debt.tears.clear();
                self.end_rescue(f, saved);
            }
            if back > 3.0 && self.alive && self.banners.is_empty() {
                self.run.debt.rescue = None;
                self.offer_routes_now();
            }
            return;
        }
        if self.rift.phase != Phase::In || self.gaze.is_some() {
            return;
        }
        let was = r.t;
        r.t += dt;
        r.next -= dt;
        let open = self.run.debt.tears.len();
        let busy = self.run.debt.tears.iter().filter(|t| t.t > WARN).count();
        r.whole -= DRAIN * busy as f32 * dt;
        let (whole, sewn, next) = (r.whole, r.sewn, r.next);
        if was < 0.4 && r.t >= 0.4 {
            let how = if self.rift.is(World::Grid) {
                "DALE VUELTAS DE CERCA A CADA UNA HASTA QUE CIERRE"
            } else {
                "QUÉDATE ENCIMA DE CADA UNA HASTA QUE CIERRE"
            };
            self.tip = Some(("COSE LAS FALLAS".into(), how.into(), 8.0));
        }
        if sewn >= NEED {
            if let Some(r) = &mut self.run.debt.rescue {
                r.over = Some(true);
            }
            self.run.debt.tears.clear();
            self.flash = self.flash.max(0.5);
            self.snd(Sfx::Victory);
            self.close_rift(true);
            return;
        }
        if whole <= 0.0 {
            if let Some(r) = &mut self.run.debt.rescue {
                r.over = Some(false);
            }
            self.fx.slam();
            self.shake = self.shake.max(10.0);
            self.snd(Sfx::Collapse);
            self.close_rift(false);
            return;
        }
        if next <= 0.0 && open < 2 && sewn + (open as u32) < NEED {
            if let Some(r) = &mut self.run.debt.rescue {
                r.next = 4.2;
            }
            self.open_tear(f.ramp(), true);
        }
        if self.rift.is(World::Page) {
            self.update_page(dt);
        }
    }

    /// La realidad de papel no tiene guerra propia: de vez en cuando cruza algo doblado.
    pub fn update_page(&mut self, dt: f32) {
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 && self.foes.len() < 5 {
            self.spawn_t = gen_range(2.6, 4.0);
            let b = self.bounds;
            let at = vec2(b.x + 14.0, gen_range(0.18, 0.82) * b.y);
            self.intruder(at, Ramp::Steel);
        }
    }

    fn end_rescue(&mut self, f: Form, saved: bool) {
        let d = &mut self.run.debt;
        d.away[f as usize] = 0;
        self.banners.clear();
        if saved {
            d.calm |= bit(f);
            self.hull = (self.hull + 1).min(self.hull_max);
            self.banner(
                format!("{} A SALVO", f.world()),
                format!("{} SE QUEDA CONTIGO, Y YA NO DEBE NADA", f.name()),
                Ramp::Gold,
            );
            self.float_text(self.player + vec2(0.0, -12.0), "CASCO REPARADO", Ramp::Lime);
            self.snd(Sfx::Repair);
            for k in 0..3 {
                self.ring_fx(self.player, 140.0 + 70.0 * k as f32, 0.7, Ramp::Gold);
            }
            if self.run.mind.voice.is_none() {
                self.run.mind.say("FUISTE A CUIDAR UN MUNDO QUE NO ES TUYO. LO ANOTO.");
            }
        } else {
            d.lost |= bit(f);
            self.banner(
                format!("{} SE APAGÓ", f.world()),
                format!("{} YA NO VA A VENIR", f.name()),
                Ramp::Red,
            );
            self.fx.slam();
            self.shake = self.shake.max(9.0);
            if self.run.form == f {
                self.swap_to(Form::Own);
            }
            self.banners.retain(|b| b.ramp == Ramp::Red);
            self.run.mind.say("UNA REALIDAD MENOS. ESA NO FUI YO.");
        }
        self.note(&format!("rescate {f:?} a salvo={saved}"));
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// La hoja de cuaderno de la realidad A4, hasta donde va el borde de la grieta.
    pub fn draw_page_ground(&self, mats: &Mats) {
        if self.rift.inside() != Some(World::Page) {
            return;
        }
        let b = self.bounds;
        let size = (b + 4.0).ceil();
        let mut z = Pose::new(size, Vec2::ZERO, self.time);
        z.p[0].x = self.time * 34.0;
        let x = self.rift.edge * b.x;
        let big = &mats.beasts;
        match self.rift.phase {
            Phase::Open => big.cut.set(Some(vec2(x, 1.0))),
            Phase::Close => big.cut.set(Some(vec2(x, -1.0))),
            _ => {}
        }
        big.draw(&big.paper, vec2(-2.0, -2.0), &z);
        big.cut.set(None);
        gl_use_default_material();
        // la hoja es clara y aquí todo lleva luz encima: se le baja para que no se queme
        let (x0, x1) = match self.rift.phase {
            Phase::Open => (x.max(0.0), b.x),
            Phase::Close => (0.0, x.min(b.x)),
            _ => (0.0, b.x),
        };
        if x1 > x0 {
            draw_rectangle(x0, 0.0, x1 - x0, b.y, Color::new(0.07, 0.05, 0.16, 0.32));
        }
    }

    pub fn draw_debt(&self) {
        let time = self.time;
        let q = (time * 11.0).floor();
        for t in self.run.debt.tears.iter() {
            let c = t.pos.floor();
            let light = pal(RAMPS[t.ramp as usize][0]);
            let main = pal(RAMPS[t.ramp as usize][1]);
            let open = t.open();
            if open < 0.02 {
                // el aviso: el aire se pixela donde va a abrirse
                let k = (t.t / WARN).min(1.0);
                for i in 0..22 {
                    let n = i as f32;
                    if hash(n + t.seed, q) > 0.25 + 0.6 * k {
                        continue;
                    }
                    let a = hash(n, t.seed) * TAU;
                    let d = t.r * (0.25 + 0.85 * hash(n + 3.0, t.seed + q * 0.13));
                    let at = c + Vec2::from_angle(a) * d;
                    let w = 1.0 + (hash(n, q) * 5.0).floor();
                    draw_rectangle(
                        at.x.floor(),
                        at.y.floor(),
                        w,
                        1.0,
                        if i % 3 == 0 { light } else { main },
                    );
                }
                if (time * 9.0).fract() < 0.5 {
                    ring(c, t.r * (1.6 - 0.6 * k), alpha(main, 0.5 * k));
                }
                continue;
            }
            let r = (t.r * open).max(1.0);
            // más alta que ancha y con picos: una rajadura, no un disco
            let tall = r * 1.42;
            let n = tall.ceil() as i32;
            let band = pal(RAMPS[t.ramp as usize][3]);
            let zone = if self.rift.is(World::Grid) { r * 3.4 } else { tall + 6.0 };
            for y in -n..=n {
                let yy = y as f32;
                let u = (yy / tall).abs();
                let teeth = 1.0 + 0.16 * (yy * 0.9 + t.seed).sin() + 0.10 * (yy * 2.3 + t.seed * 3.0).sin();
                let half = r * 0.98 * (1.0 - u.powf(1.7)) * teeth;
                if half < 0.5 {
                    continue;
                }
                // renglones que se corren: la orilla nunca se queda quieta
                let j = hash(yy + t.seed, q);
                let dx = if j < 0.2 {
                    ((hash(yy, q + t.seed) - 0.5) * 12.0).round()
                } else {
                    0.0
                };
                let (x0, w) = ((c.x - half + dx).floor(), (half * 2.0).ceil());
                draw_rectangle(x0, c.y + yy, w, 1.0, Color::new(0.016, 0.0, 0.045, 1.0));
                // del otro lado el cielo es de su color, y corre
                let s = ((yy * 0.35 + time * 2.2 + t.seed).sin() * 0.5 + 0.5) * w;
                let bw = (w * 0.34).floor().min(w - s.floor()).max(0.0);
                if y % 3 != 0 && bw >= 1.0 {
                    draw_rectangle(x0 + s.floor(), c.y + yy, bw, 1.0, alpha(band, 0.55));
                }
                draw_rectangle(x0 - 1.0, c.y + yy, 2.0, 1.0, if j > 0.6 { light } else { main });
                draw_rectangle(x0 + w - 1.0, c.y + yy, 2.0, 1.0, if j > 0.4 { main } else { light });
                if j > 0.93 {
                    // un renglón de allá que se escapa hacia acá
                    let far = 6.0 + 14.0 * hash(yy, q);
                    draw_rectangle(x0 + w + 1.0, c.y + yy, far.floor(), 1.0, alpha(main, 0.7));
                }
            }
            // adentro se ve su cielo: puntos que pasan
            for i in 0..9 {
                let n = i as f32;
                let y = (hash(n, t.seed) - 0.5) * 1.9 * r;
                let span = r * 0.9 * (1.0 - (y / tall).abs().powf(1.7)) - 2.0;
                if span < 1.0 {
                    continue;
                }
                let u = (hash(n + 5.0, t.seed) + time * (0.18 + 0.22 * hash(n, 2.0))).fract();
                let x = (u * 2.0 - 1.0) * span;
                let col = if i % 4 == 0 { WHITE } else { light };
                draw_rectangle(
                    (c.x - x).floor(),
                    (c.y + y).floor(),
                    if i % 3 == 0 { 2.0 } else { 1.0 },
                    1.0,
                    col,
                );
            }
            if t.sewn > 0.0 {
                // las puntadas, de arriba abajo
                let k = t.sewn.min(1.0);
                let rows = 7;
                for i in 0..rows {
                    let u = (i as f32 + 0.5) / rows as f32;
                    if u > k {
                        break;
                    }
                    let y = (u * 2.0 - 1.0) * tall * 0.86;
                    let half = r * (1.0 - (y / tall).abs().powf(1.7)) + 2.0;
                    let s = if i % 2 == 0 { 2.0 } else { -2.0 };
                    line(c + vec2(-half, y - s), c + vec2(half, y + s), 1.0, pal(10));
                }
                ring(c, zone, alpha(pal(10), 0.5 + 0.5 * k));
            } else if self.rescuing() && (time * 3.0).fract() < 0.6 {
                // aquí hay que pararse
                ring(c, zone, alpha(pal(10), 0.55));
            }
        }
    }

    pub fn debt_lights(&self, v: &mut Vec<Light>) {
        for t in self.run.debt.tears.iter() {
            let k = t.open().max(0.25 * (t.t / WARN).min(1.0));
            v.push(Light {
                pos: t.pos,
                z: 14.0,
                radius: 60.0,
                color: vec3(0.75, 0.45, 1.0),
                intensity: 1.2 * k,
            });
        }
    }

    /// Junto a la placa de la nave: cuántas rondas lleva fuera.
    pub fn draw_debt_pips(&self, x: f32, y: f32) {
        let f = self.run.form;
        if !self.owes(f) {
            if self.form_calm(f) {
                // en paz: una marca dorada
                draw_rectangle(x, y + 1.0, 5.0, 1.0, pal(10));
                draw_rectangle(x + 2.0, y - 1.0, 1.0, 5.0, pal(10));
            }
            return;
        }
        let d = self.debt_of();
        let hot = d + 1 >= DUE && (self.time * 3.0).fract() < 0.5;
        for i in 0..DUE {
            let c = if i < d {
                if hot {
                    WHITE
                } else {
                    pal(8)
                }
            } else {
                pal(24)
            };
            draw_rectangle(x + 5.0 * i as f32, y, 4.0, 4.0, c);
        }
    }

    /// El aviso: su realidad te llama y no hay nada que elegir.
    pub fn draw_call(&self, txt: &Txt, mats: &Mats) {
        let Some(f) = self.run.debt.call else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = self.pick_t;
        let cx = (vw * 0.5).round();
        let text_c = |s: &str, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            let w = txt.width(s, size);
            txt.draw(s, (cx - w * 0.5).round(), y, size, c);
            gl_use_material(&mats.ui);
        };
        draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.02, 0.0, 0.05, 0.78));
        // la pantalla se raja de lado a lado
        let main = pal(RAMPS[f.ramp() as usize][1]);
        let light = pal(RAMPS[f.ramp() as usize][0]);
        let dim = pal(RAMPS[f.ramp() as usize][3]);
        let q = (self.time * 11.0).floor();
        let mid = (vh * 0.47).round();
        let open = ease(0.0, 0.5, t);
        for y in -22..=22 {
            let yy = y as f32;
            let half = (1.0 - (yy / 23.0).abs()).sqrt() * vw * 0.62 * open;
            let j = hash(yy, q);
            let dx = if j < 0.22 {
                ((hash(yy, q + 2.0) - 0.5) * 18.0).round()
            } else {
                0.0
            };
            let x0 = (cx - half + dx).floor();
            let w = (half * 2.0).ceil();
            draw_rectangle(x0, mid + yy, w, 1.0, Color::new(0.016, 0.0, 0.045, 1.0));
            // del otro lado todo pasa de largo, del color de allá
            let n = hash(yy, 7.0);
            if y % 2 == 0 && w > 40.0 {
                let u = (n + self.time * (0.25 + 0.5 * hash(yy, 3.0))).fract();
                let len = (16.0 + 60.0 * hash(yy, 5.0)).min(w * 0.3);
                let sx = x0 + u * (w - len);
                let c = if n > 0.7 { light } else { dim };
                draw_rectangle(sx.floor(), mid + yy, len.floor(), 1.0, alpha(c, 0.75));
            }
            draw_rectangle(x0 - 2.0, mid + yy, 3.0, 1.0, if j > 0.5 { light } else { main });
            draw_rectangle(x0 + w - 1.0, mid + yy, 3.0, 1.0, if j > 0.4 { main } else { light });
        }
        // y del otro lado está ella
        let g = 1.5;
        let at = vec2(cx, mid + 2.0 * (self.time * 1.7).sin());
        paint_ship(
            &mats.beasts,
            f,
            at,
            0.0,
            g,
            0.2 * (self.time * 1.1).sin(),
            vec4(0.0, 0.0, 0.7, 0.5),
            vec4(open, 0.0, 0.0, 1.0),
            self.time,
        );
        gl_use_material(&mats.ui);
        let wide = vw >= 400.0;
        let y0 = if wide { (vh * 0.13).round() } else { (vh * 0.10).round() };
        let title = format!("{} TE LLAMA", f.world());
        let size = if txt.width(&title, 16) <= vw - 12.0 { 16 } else { 8 };
        text_c(&title, y0 + 1.0, size, alpha(pal(25), open));
        text_c(&title, y0, size, alpha(f.coat(), open));
        let a = ease(0.3, 0.8, t);
        let who = format!("TE LLEVASTE A {} TRES RONDAS SEGUIDAS", f.name());
        let mut y = y0 + 14.0;
        for l in crate::dibujo_mente::wrap(txt, &who, vw - 16.0) {
            text_c(&l, y, 8, alpha(pal(19), a));
            y += 9.0;
        }
        for l in crate::dibujo_mente::wrap(txt, "ALLÁ YA NO QUEDA QUIEN DEFIENDA SU MUNDO", vw - 16.0) {
            text_c(&l, y, 8, alpha(pal(21), a));
            y += 9.0;
        }
        let b = ease(0.7, 1.2, t);
        let mut y = mid + 34.0;
        for (s, c) in [
            ("VE CON ELLA Y COSE LAS FALLAS", pal(10)),
            ("SI LA SALVAS, SE QUEDA CONTIGO Y YA NO DEBE NADA", pal(12)),
            ("SI CAES ALLÁ, ESA REALIDAD SE APAGA Y LA PIERDES", pal(29)),
        ] {
            for l in crate::dibujo_mente::wrap(txt, s, vw - 16.0) {
                text_c(&l, y, 8, alpha(c, b));
                y += 9.0;
            }
            y += 2.0;
        }
        if t > 1.4 && (self.time * 2.0).fract() < 0.65 {
            let go = if self.pad.enabled {
                "TOCA PARA IR"
            } else {
                "CLIC O ESPACIO PARA IR"
            };
            text_c(go, (vh - 12.0).min(y + 10.0), 8, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada nave que debe tiene a dónde volver, y ninguna comparte realidad.
    #[test]
    fn cada_nave_tiene_su_realidad() {
        let homes: Vec<World> = FORMS.into_iter().filter_map(|f| f.home()).collect();
        assert_eq!(homes.len(), 6);
        for (i, w) in homes.iter().enumerate() {
            assert!(homes[..i].iter().all(|x| x != w));
            assert!(Form::of(*w).is_some());
        }
        assert!(Form::Own.home().is_none() && Form::Eclipse.home().is_none());
        assert!(Form::of(World::Still).is_none() && Form::of(World::Duel).is_none());
    }

    /// Una falla avisa, se abre, y se cierra sola.
    #[test]
    fn una_falla_avisa_antes() {
        let mut t = Tear {
            pos: Vec2::ZERO,
            r: 18.0,
            t: 0.0,
            life: WARN + 6.0,
            sewn: 0.0,
            ramp: Ramp::Fire,
            seed: 1.0,
            spit: 0.0,
            tick: 0.0,
            done: false,
        };
        assert_eq!(t.open(), 0.0);
        t.t = WARN * 0.9;
        assert_eq!(t.open(), 0.0);
        t.t = WARN + 2.0;
        assert!(t.open() > 0.99);
        t.t = t.life;
        assert!(t.open() < 0.01);
        // con las que hay que coser alcanza el tiempo, pero no sobra
        let slack = 1.0 / DRAIN;
        assert!(
            slack > NEED as f32 * (SEW + 2.0) && slack < NEED as f32 * 12.0,
            "{slack}"
        );
    }
}
