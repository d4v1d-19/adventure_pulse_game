//! Los definitivos.
//!
//! Después del Corazón, tres de los jefes de siempre vuelven enteros, como el Prisma cuando se
//! junta: cada uno se queda con la pantalla completa, y lo que se ve es la regla. La cuenta que
//! dibuja cada shader es la misma que decide aquí si te da.
//!
//! * **La Medusa** canta (`sinfonia.rs`): la luz vive donde sus voces se suman y se apaga donde se
//!   cancelan.
//! * **El Núcleo** desarma la pantalla en piezas y las cambia de lugar (`rompecabezas.rs`).
//! * **La Excavadora** cava un túnel que no se acaba, y se traga la pantalla (`tunel.rs`).
//!
//! Aquí está lo que comparten: primero llega el de siempre; cuando cae, se levanta entero. Luego
//! alterna ataques con lo suyo, cada vez distinto, y queda agotado un momento. Cuando ya no le
//! queda vida hace lo último, con todo.

use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::RiftBar;
use crate::iconos::{self, Icon};
use crate::jefes::{Coro, Mutation};
use crate::juego::*;
use crate::rompecabezas::Puzzle;
use crate::sinfonia::Choir;
use crate::sonido::Sfx;
use crate::tunel::Tunnel;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Last {
    Medusa,
    Core,
    Digger,
}

impl Last {
    /// Cuál espera en este escenario.
    pub fn at(z: Zone) -> Option<Last> {
        match z {
            Zone::Coral => Some(Last::Medusa),
            Zone::Station => Some(Last::Core),
            Zone::Rust => Some(Last::Digger),
            _ => None,
        }
    }

    pub fn zone(self) -> Zone {
        match self {
            Last::Medusa => Zone::Coral,
            Last::Core => Zone::Station,
            Last::Digger => Zone::Rust,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Last::Medusa => "MEDUSA DEFINITIVA",
            Last::Core => "NÚCLEO DEFINITIVO",
            Last::Digger => "EXCAVADORA DEFINITIVA",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Last::Medusa => "LA MEDUSA",
            Last::Core => "EL NÚCLEO",
            Last::Digger => "LA EXCAVADORA",
        }
    }

    /// Lo que se dice al presentarlo: también es cómo ganarle.
    fn epithet(self) -> &'static str {
        match self {
            Last::Medusa => "DONDE SUS VOCES SE CALLAN, NO QUEMA",
            Last::Core => "VA A DESARMAR LO QUE ESTÁS VIENDO",
            Last::Digger => "SE TRAGA TODO, HASTA LA PANTALLA",
        }
    }

    /// Lo que dice el Corazón cuando se levanta.
    fn taunt(self) -> &'static str {
        match self {
            Last::Medusa => "ESA SOLO ESTABA AFINANDO.",
            Last::Core => "ESE ERA EL ESTUCHE.",
            Last::Digger => "TODAVÍA NO HABÍA ABIERTO LA BOCA.",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Last::Medusa => &iconos::JELLY,
            Last::Core => &iconos::EYE,
            Last::Digger => &iconos::DRILL,
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Last::Medusa => Ramp::Magenta,
            Last::Core => Ramp::Cyan,
            Last::Digger => Ramp::Fire,
        }
    }

    /// Cuánto se abre la cámara.
    pub fn zoom(self) -> f32 {
        match self {
            Last::Medusa => 1.42,
            Last::Core => 1.36,
            Last::Digger => 1.5,
        }
    }

    /// Dónde se para (en fracciones de la pantalla).
    pub fn home(self) -> Vec2 {
        match self {
            Last::Medusa => vec2(0.80, 0.5),
            Last::Core => vec2(0.76, 0.5),
            Last::Digger => vec2(0.5, 0.5),
        }
    }

    /// Cómo se llama y qué dice cada una de sus veces; la última es la de despedida.
    fn casts(self) -> [(&'static str, &'static str); 5] {
        match self {
            Last::Medusa => [
                ("DÚO", "PÁRATE DONDE LAS VOCES SE CALLAN"),
                ("TRÍO", "LOS SILENCIOS SE MUEVEN: MUÉVETE CON ELLOS"),
                ("SUBE EL TONO", "CADA VEZ CABE MENOS SILENCIO"),
                ("EL CORO GIRA", "GIRA CON ÉL"),
                ("LA ÚLTIMA NOTA", "AGUANTA HASTA QUE SE QUEDE SIN VOZ"),
            ],
            Last::Core => [
                ("PIEZAS CAMBIADAS", "SAL DE LA PIEZA ROJA POR LA ORILLA CELESTE"),
                ("BARAJA", "TODAS CAMBIAN DE LUGAR"),
                ("DE CABEZA", "LA PIEZA SE VOLTEA, TUS MANOS NO"),
                ("CARRUSEL", "NO DEJAN DE MOVERSE"),
                ("ERROR FATAL", "SOLO QUEDA UNA PIEZA SANA"),
            ],
            Last::Digger => [
                ("SIN FONDO", "PASA POR EL HUECO DE CADA ARO"),
                ("EL TÚNEL GIRA", "LOS HUECOS GIRAN CON ÉL"),
                ("MARCHA ATRÁS", "AHORA VIENEN DE AFUERA"),
                ("SE ESTRECHA", "DE UN LADO Y DEL OTRO"),
                ("HASTA EL FONDO", "NO TE DETENGAS"),
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Todavía es el de siempre.
    Old,
    /// Cayó, y se está levantando entero.
    Rise,
    Fight,
    /// Anuncia lo suyo.
    Warn,
    /// Y se queda con la pantalla.
    On,
    /// Agotado: le entra de más.
    Hot,
    /// Se acabó.
    End,
}

// (uno solo a la vez, y ya va en una caja)
#[allow(clippy::large_enum_variant)]
pub enum Body {
    Choir(Choir),
    Puzzle(Puzzle),
    Tunnel(Tunnel),
    /// Mientras se mueve, su cuerpo anda prestado.
    Away,
}

pub struct Ultimo {
    pub who: Last,
    pub t: f32,
    /// Segundos en esta etapa.
    pub st: f32,
    pub stage: Phase,
    told: Phase,
    pub pos: Vec2,
    /// De qué tamaño va (0..1).
    pub size: f32,
    pub hp: f32,
    pub max: f32,
    pub hit: f32,
    pub heat: f32,
    /// Cuántas veces hizo ya lo suyo, y cuál va ahora.
    pub casts: u32,
    pub cast: usize,
    /// Ataques desde la última, cuál va y hace cuánto empezó.
    acts: u32,
    pub act: usize,
    pub at: f32,
    turns: usize,
    /// En qué orden salen esta vez: la primera siempre es la que enseña.
    order: [usize; 4],
    pub last: bool,
    pub gone: bool,
    /// Cuánto se oscurece el lugar.
    pub dim: f32,
    pub dim_goal: f32,
    /// El Pulso te abre un hueco un momento.
    pub bubble: f32,
    /// Cuánta vida más se le puede bajar ahora: por fuerte que vengas, la pelea alcanza a suceder.
    gate: f32,
    /// Lo llamó el Corazón: llega entero, hace lo suyo una vez y se va. Y lo que le duele a él.
    pub called: bool,
    pub spill: f32,
    pub body: Body,
}

pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Segundos de tu propio fuego que aguanta.
const SECS: f32 = 44.0;
/// Segundos de pelea que aguanta su vida, aunque le pegues con todo.
const LEAST: f32 = 40.0;
/// Veces que hace lo suyo antes de la última.
const TIMES: u32 = 3;
pub const RISE: f32 = 3.5;
const HOT: f32 = 4.4;
pub const END: f32 = 4.2;

impl Ultimo {
    fn new(who: Last, b: Vec2, max: f32) -> Ultimo {
        Ultimo {
            who,
            t: 0.0,
            st: 0.0,
            stage: Phase::Old,
            told: Phase::Old,
            pos: who.home() * b,
            size: 0.0,
            hp: max,
            max,
            hit: 0.0,
            heat: 0.0,
            casts: 0,
            cast: 0,
            acts: 0,
            act: 0,
            at: 0.0,
            turns: gen_range(0, 3) as usize,
            order: {
                let s = gen_range(0, 3);
                let up = gen_range(1, 3);
                let mut v = [0, 1 + s, 1 + (s + up) % 3, 1 + (s + 2 * up) % 3];
                if let Some(n) = DEBUG.then(|| std::env::var("PULSO_VEZ").ok()?.parse().ok()).flatten() {
                    // para pruebas: PULSO_VEZ=2 empieza por esa
                    v[0] = n;
                }
                v
            },
            last: false,
            gone: false,
            dim: 0.0,
            dim_goal: 0.0,
            bubble: 0.0,
            gate: 0.0,
            called: false,
            spill: 0.0,
            body: match who {
                Last::Medusa => Body::Choir(Choir::new(b)),
                Last::Core => Body::Puzzle(Puzzle::new()),
                Last::Digger => Body::Tunnel(Tunnel::new()),
            },
        }
    }

    /// El que llama el Corazón.
    pub fn called(who: Last, b: Vec2, cast: usize) -> Ultimo {
        let mut u = Ultimo::new(who, b, 1.0);
        u.order[0] = cast % 4;
        (u.stage, u.told) = (Phase::Rise, Phase::Rise);
        // ya se le ve venir en el ojo: se ahorra el principio
        u.st = 0.85;
        u.called = true;
        u
    }

    /// Se lo llevan: lo que llenaba la pantalla se apaga con él.
    pub fn fade(&mut self, dt: f32) {
        let k = (-6.0 * dt).exp();
        let size = self.size;
        match &mut self.body {
            Body::Choir(c) => c.fade(k),
            Body::Tunnel(c) => c.fade(k, size),
            _ => {}
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.pos *= k;
        match &mut self.body {
            Body::Choir(c) => c.rescale(k),
            Body::Tunnel(c) => c.rescale(k),
            _ => {}
        }
    }

    /// Hasta dónde puede bajar su vida antes de la siguiente: hay que verlas todas.
    fn floor(&self) -> f32 {
        self.max * [0.70, 0.40, 0.10].get(self.casts as usize).copied().unwrap_or(0.0)
    }

    pub fn rage(&self) -> bool {
        self.hp < self.max * 0.4
    }

    pub fn whole(&self) -> bool {
        !matches!(self.stage, Phase::Old | Phase::Rise)
    }

    /// Está haciendo lo suyo, o a punto.
    pub fn busy(&self) -> bool {
        matches!(self.stage, Phase::Warn | Phase::On)
    }

    pub fn dim(&self) -> f32 {
        1.0 - 0.75 * self.dim
    }

    /// Algo que no conviene cortar: se está levantando, o está haciendo lo suyo.
    pub fn scene(&self) -> bool {
        self.busy() || matches!(self.stage, Phase::Rise | Phase::End)
    }

    /// Se está levantando entero.
    pub fn debut(&self) -> bool {
        !self.called && self.stage == Phase::Rise
    }

    /// Su escena de despedida: ya nadie pelea.
    pub fn hush(&self) -> bool {
        self.stage == Phase::End
    }

    /// Para pruebas: salta a lo que sigue.
    pub fn debug_end(&mut self) {
        match self.stage {
            Phase::Fight => {
                self.acts = 9;
                self.at = 99.0;
            }
            Phase::Hot => {
                self.casts = 9;
                self.hp = 0.0;
            }
            _ => {}
        }
    }
}

impl Game {
    /// Llega uno de los definitivos: por ahora, con la cara de siempre.
    pub fn raise_last(&mut self, l: Last, k: f32) {
        let b = self.bounds;
        // el de siempre dura lo justo para reconocerlo
        self.boss = Some(Box::new(Coro::mutant(l.zone(), Mutation::None, b, k * 0.34)));
        let max = (70.0 * k).max(self.run.arms.pace() * SECS) * (1.0 + 0.5 * (self.read_hold() - 1.0));
        self.titan = Some(Box::new(crate::titanes::Titan::Last(Box::new(Ultimo::new(l, b, max)))));
    }

    pub fn update_last(&mut self, u: &mut Ultimo, dt: f32) {
        u.t += dt;
        let was = u.st;
        u.st += dt;
        u.at += dt;
        let st = u.st;
        let mark = |s: f32| was < s && st >= s;
        u.hit -= dt;
        u.bubble -= dt;
        // con la coraza puesta, la mitad; y mientras hace lo suyo, casi nada
        let soft = match u.stage {
            Phase::Warn | Phase::On => 0.35,
            Phase::Hot => 1.7,
            _ => 1.0,
        };
        u.gate = (u.gate + u.max * dt / LEAST * self.dread() * soft).min(u.max * 0.05);
        u.dim += (u.dim_goal - u.dim) * (1.0 - (-3.0 * dt).exp());
        u.dim_goal = 0.0;
        let home = u.who.home() * self.bounds;
        let mut body = std::mem::replace(&mut u.body, Body::Away);
        match u.stage {
            Phase::Old => {
                let down = self.boss.as_ref().is_none_or(|b| b.dead());
                if down {
                    let mut v = Vec::new();
                    if let Some(b) = &self.boss {
                        b.targets(&mut v);
                    }
                    u.pos = v.first().copied().unwrap_or(home);
                    self.boss = None;
                    self.fall_old(u);
                    go(u, Phase::Rise);
                }
            }
            Phase::Rise => {
                u.dim_goal = 1.0 - ease(1.9, 2.5, st);
                self.ebullets.clear();
                self.beams.clear();
                if mark(0.9) && !u.called {
                    self.cam.goal = u.who.zoom();
                    self.cam.rate = 0.9;
                }
                u.pos += (home - u.pos) * (1.0 - (-2.2 * dt).exp());
                u.size = ease(1.1, 2.4, st);
                // sus pedazos vuelven
                if st < 2.3 {
                    for _ in 0..(3.0 * st) as usize {
                        let a = gen_range(0.0, TAU);
                        let q = u.pos + Vec2::from_angle(a) * gen_range(80.0, 260.0);
                        let v = (u.pos - q) * 1.9 + rot(u.pos - q, 1.57) * 0.8;
                        self.parts.spark(
                            q,
                            v,
                            0.5,
                            0.0,
                            if gen_range(0, 3) == 0 { Ramp::Gold } else { u.who.ramp() },
                            2,
                            true,
                        );
                    }
                }
                if mark(2.35) {
                    self.announce(u.who.name(), u.who.epithet(), u.who.ramp());
                    self.snd(Sfx::Nova);
                    self.snd(Sfx::Slam);
                    self.push_wave(u.pos, 3.4, 440.0);
                    self.fx.phase(u.pos);
                    self.shake = self.shake.max(11.0);
                    self.flash = self.flash.max(0.4);
                    for k in 0..4 {
                        self.ring_fx(u.pos, 150.0 + 110.0 * k as f32, 0.9, u.who.ramp());
                    }
                    self.parts.burst(u.pos, u.who.ramp(), 90, 260.0, 1.0);
                }
                if st > RISE {
                    u.size = 1.0;
                    if u.called {
                        self.begin_cast(u);
                    } else {
                        self.turn_last(u);
                        go(u, Phase::Fight);
                    }
                }
            }
            Phase::Fight => {
                let due = u.casts < TIMES && u.hp <= u.floor() + 0.001;
                let need = if u.casts == 0 || u.rage() { 1 } else { 2 };
                let over = match &mut body {
                    Body::Choir(c) => self.choir_act(u, c, dt),
                    Body::Puzzle(c) => self.puzzle_act(u, c, dt),
                    Body::Tunnel(c) => self.tunnel_act(u, c, dt),
                    Body::Away => true,
                };
                if over {
                    u.acts += 1;
                }
                if due || over && u.acts >= need {
                    u.acts = 0;
                    self.begin_cast(u);
                } else if over {
                    self.turn_last(u);
                }
            }
            Phase::Warn => {
                let ready = match &mut body {
                    Body::Choir(c) => self.choir_warn(u, c, dt),
                    Body::Puzzle(c) => self.puzzle_warn(u, c, dt),
                    Body::Tunnel(c) => self.tunnel_warn(u, c, dt),
                    Body::Away => true,
                };
                if ready {
                    go(u, Phase::On);
                }
            }
            Phase::On => {
                let over = match &mut body {
                    Body::Choir(c) => self.choir_on(u, c, dt),
                    Body::Puzzle(c) => self.puzzle_on(u, c, dt),
                    Body::Tunnel(c) => self.tunnel_on(u, c, dt),
                    Body::Away => true,
                };
                if over && u.last {
                    self.ebullets.clear();
                    self.beams.clear();
                    self.slowmo = self.slowmo.max(0.9);
                    self.snd(Sfx::Collapse);
                    go(u, Phase::End);
                } else if over {
                    u.casts += 1;
                    u.heat = 1.0;
                    self.snd(Sfx::Fading);
                    go(u, Phase::Hot);
                }
            }
            Phase::Hot => {
                u.heat = 1.0 - ease(HOT - 1.0, HOT, st);
                if gen_range(0.0, 1.0) < dt * 24.0 {
                    let q = u.pos + rand_dir() * gen_range(10.0, 46.0);
                    let v = vec2(gen_range(-8.0, 8.0), -gen_range(20.0, 50.0));
                    self.parts.spark(q, v, 0.9, 0.6, Ramp::Fire, 2, true);
                }
                if st > HOT {
                    u.heat = 0.0;
                    if u.called {
                        u.gone = true;
                    } else {
                        self.turn_last(u);
                        go(u, Phase::Fight);
                    }
                }
            }
            Phase::End => {
                self.invuln = self.invuln.max(0.2);
                let over = match &mut body {
                    Body::Choir(c) => self.choir_end(u, c, dt),
                    Body::Puzzle(c) => self.puzzle_end(u, c, dt),
                    Body::Tunnel(c) => self.tunnel_end(u, c, dt),
                    Body::Away => true,
                };
                u.gone |= over;
            }
        }
        match &mut body {
            Body::Choir(c) => self.choir_tick(u, c, dt),
            Body::Puzzle(c) => self.puzzle_tick(u, c, dt),
            Body::Tunnel(c) => self.tunnel_tick(u, c, dt),
            Body::Away => {}
        }
        u.body = body;
        if u.told != u.stage {
            u.told = u.stage;
            self.note(&format!("definitivo {:?} {:?} {:.2}", u.who, u.stage, u.hp / u.max));
        }
    }

    /// Cae el de siempre, y no se acabó.
    fn fall_old(&mut self, u: &mut Ultimo) {
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        self.foes.clear();
        self.boom(u.pos, 15.0, u.who.ramp());
        for _ in 0..5 {
            let q = u.pos + rand_dir() * gen_range(8.0, 34.0);
            self.boom(q, gen_range(5.0, 10.0), Ramp::Gold);
        }
        self.slowmo = self.slowmo.max(0.9);
        self.shake = self.shake.max(9.0);
        self.fx.boss_down(u.pos);
        self.spawn_gems(u.pos, 12);
        self.add_score(4000, u.pos, true);
        self.run.mind.say(u.who.taunt());
        self.snd(Sfx::Collapse);
    }

    fn turn_last(&mut self, u: &mut Ultimo) {
        u.turns += 1;
        u.act = u.turns % 3;
        u.at = 0.0;
    }

    /// Le toca lo suyo: cada vez una distinta.
    fn begin_cast(&mut self, u: &mut Ultimo) {
        u.cast = if u.last { 4 } else { u.order[u.casts as usize % 4] };
        let (title, hint) = u.who.casts()[u.cast];
        self.banner(title, hint, u.who.ramp());
        self.snd(Sfx::Warning);
        self.shake = self.shake.max(4.0);
        self.beams.clear();
        go(u, Phase::Warn);
    }

    pub fn last_hit(&mut self, u: &mut Ultimo, p: Vec2, r: f32, dmg: f32) -> bool {
        if !u.whole() || u.hush() {
            return false;
        }
        let mut body = std::mem::replace(&mut u.body, Body::Away);
        let hit = match &mut body {
            Body::Choir(c) => self.choir_hit(u, c, p, r, dmg),
            Body::Puzzle(_) => u.pos.distance(p) < 46.0 * u.size + r,
            Body::Tunnel(c) => u.pos.distance(p) < c.reach() + r,
            Body::Away => false,
        };
        u.body = body;
        if !hit {
            return false;
        }
        self.hurt_last(u, p, dmg);
        true
    }

    /// Le baja la vida; si era la última, hace lo último.
    pub fn hurt_last(&mut self, u: &mut Ultimo, p: Vec2, dmg: f32) {
        let k = match u.stage {
            Phase::Hot if u.heat > 0.15 => 1.7,
            Phase::Warn | Phase::On => 0.4,
            _ => 1.0,
        };
        if u.last || u.called && u.stage != Phase::Hot {
            self.parts.burst(p, Ramp::Steel, 2, 90.0, 0.2);
            return;
        }
        if u.called {
            u.spill += dmg;
            u.hit = 0.05;
            self.parts.burst(p, Ramp::Red, 3, 90.0, 0.25);
            return;
        }
        let bite = dmg * k;
        let free = u.gate.max(0.0);
        let through = bite.min(free) + (bite - free).max(0.0) * 0.03;
        u.gate -= through;
        u.hp = (u.hp - through).max(u.floor());
        u.hit = 0.05;
        self.parts
            .burst(p, if k > 1.0 { Ramp::Fire } else { u.who.ramp() }, 3, 90.0, 0.25);
        if u.hp <= 0.0 {
            u.last = true;
            u.heat = 0.0;
            self.ebullets.clear();
            self.foes.clear();
            self.slowmo = self.slowmo.max(0.8);
            self.shake = self.shake.max(9.0);
            self.fx.phase(u.pos);
            self.push_wave(u.pos, 3.0, 420.0);
            self.snd(Sfx::Slam);
            self.begin_cast(u);
        }
    }

    pub fn last_pulse(&mut self, u: &mut Ultimo, c: Vec2, r0: f32, r1: f32) {
        u.bubble = u.bubble.max(1.3);
        let d = u.pos.distance(c);
        if u.whole() && !u.hush() && d >= r0 && d < r1 {
            let p = u.pos;
            let dmg = self.run.arms.pace() * 0.8;
            self.hurt_last(u, p, dmg);
        }
        if let Body::Choir(k) = &mut u.body {
            k.pulse(c, r0, r1);
        }
    }

    pub fn last_bar(&self, u: &Ultimo) -> RiftBar {
        let (name, fill) = match u.stage {
            Phase::Old => {
                let (hp, max) = self.boss.as_ref().map_or((0.0, 1.0), |b| b.hp());
                (u.who.short(), hp / max.max(0.1))
            }
            Phase::Rise => (u.who.name(), ease(1.2, 3.0, u.st)),
            Phase::Hot if u.called => (u.who.name(), 1.0 - u.st / HOT),
            _ => (u.who.name(), u.hp / u.max),
        };
        let sub = match (u.stage, u.who) {
            (Phase::Hot, Last::Medusa) => "SE QUEDÓ SIN AIRE: ¡PÉGALE AHORA!",
            (Phase::Hot, Last::Core) => "SE ESTÁ REINICIANDO: ¡PÉGALE AHORA!",
            (Phase::Hot, Last::Digger) => "SE ATASCÓ: ¡PÉGALE AHORA!",
            (Phase::Warn | Phase::On, _) if u.last => "¡AGUANTA!",
            (Phase::Warn | Phase::On, Last::Medusa) => "¡A UN SILENCIO!",
            (Phase::Warn | Phase::On, Last::Core) => "¡POR LA ORILLA CELESTE!",
            (Phase::Warn | Phase::On, Last::Digger) => "¡POR EL HUECO!",
            _ => "",
        };
        RiftBar {
            name,
            ramp: u.who.ramp(),
            fill: Some(fill.clamp(0.0, 1.0)),
            sub: sub.to_string(),
            ally: None,
        }
    }
}

impl Ultimo {
    pub fn targets(&self, v: &mut Vec<Vec2>) {
        if !self.whole() || self.last || self.hush() {
            return;
        }
        v.push(self.pos);
        if let Body::Choir(c) = &self.body {
            c.targets(v);
        }
    }

    pub fn touch(&self, p: Vec2, b: Vec2) -> Option<Blow> {
        if !self.whole() || self.hush() {
            return None;
        }
        let on = self.stage == Phase::On && self.bubble <= 0.0;
        match &self.body {
            Body::Choir(c) => c.touch(p, on).or_else(|| {
                let d = p - self.pos;
                let near = vec2(d.x / 74.0, d.y / 70.0).length() < self.size;
                near.then_some(Blow::Crash)
            }),
            Body::Puzzle(c) => {
                if on && c.burns(p, b) {
                    return Some(Blow::Beam);
                }
                (p.distance(self.pos) < 42.0 * self.size + hitbox()).then_some(Blow::Crash)
            }
            Body::Tunnel(c) => {
                if c.hits(p, self.pos) && self.bubble <= 0.0 {
                    return Some(Blow::Wall);
                }
                (p.distance(self.pos) < c.reach() + hitbox()).then_some(Blow::Crash)
            }
            Body::Away => None,
        }
    }

    /// Para el piloto de pruebas: a dónde conviene ir, si hace falta.
    pub fn refuge(&self, p: Vec2, b: Vec2) -> Option<Vec2> {
        match &self.body {
            Body::Choir(c) if self.busy() => c.refuge(p, b),
            Body::Puzzle(c) if self.busy() => c.refuge(p, b),
            Body::Tunnel(c) if self.whole() => Some(c.refuge(p, self.pos)),
            _ => None,
        }
    }

    /// Qué tan mal está quedarse en `p` dentro de `t` segundos.
    pub fn risk(&self, p: Vec2, t: f32, b: Vec2) -> f32 {
        match &self.body {
            Body::Choir(c) => c.risk(p, t, self.stage, self.st),
            Body::Puzzle(c) => c.risk(p, b),
            Body::Tunnel(c) => c.risk(p, self.pos, t),
            Body::Away => 0.0,
        }
    }

    pub fn lights(&self, v: &mut Vec<Light>, b: Vec2) {
        if self.size <= 0.05 {
            return;
        }
        let c = ramp_color(self.who.ramp(), 0.8);
        let hot = self.heat > 0.1;
        v.push(Light {
            pos: self.pos,
            z: 34.0,
            radius: (150.0 + 60.0 * (self.t * 3.0).sin().abs()) * self.size,
            color: if hot {
                vec3(1.0, 0.55, 0.25)
            } else {
                vec3(c.r, c.g, c.b)
            },
            intensity: 0.9 + 0.6 * self.dim,
        });
        if let Body::Choir(k) = &self.body {
            k.lights(v, b);
        }
    }
}

pub fn go(u: &mut Ultimo, to: Phase) {
    u.stage = to;
    u.st = 0.0;
}
