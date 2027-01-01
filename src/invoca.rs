//! Lo que el Corazón llama.
//!
//! No pelea solo, y no tiene por qué: todo lo que venciste sigue siendo suyo.
//!
//! * **Los corruptos.** Entre una cámara y otra te mete en un recuerdo, y ahí está el jefe de ese
//!   lugar, como era. Entonces le clava tres arterias y lo mueve como títere. Por más que le pegues
//!   no cae: hay que cortárselas. Con cada una se le va cayendo lo podrido, y cuando queda libre te
//!   abre un candado y se cobra con él.
//! * **Los definitivos.** En plena pelea abre un ojo en el cielo y saca a uno de los que se quedan
//!   con la pantalla. Hace lo suyo una vez y queda agotado: lo que le pegues entonces le duele al
//!   Corazón.
//!
//! Lo podrido se ve en cualquier criatura: es una capa de sus moldes (`recorte.glsl`).

use crate::corazon::{Corazon, Ripple, Step};
use crate::criaturas::Pose;
use crate::definitivas::Ult;
use crate::dibujo::{disc, line, ring};
use crate::dragon::Dragon;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::RiftBar;
use crate::hidra::Hydra;
use crate::jefes::{wince, Coro, Jefe, PUPPET};
use crate::juego::*;
use crate::mejoras::Boost;
use crate::prisma::Prisma;
use crate::sonido::Sfx;
use crate::titanes::Titan;
use crate::ultimos::{ease, Last, Phase, Ultimo};
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

/// A quién llama.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    /// El jefe de un lugar, podrido. Si van dos, vienen cosidos.
    Puppet(Zone, Option<Zone>),
    /// Uno de los definitivos, y cuál de sus veces hace.
    Last(Last, usize),
    Prism(usize),
}

/// Los que puede traer podridos.
const PUPPETS: [Zone; 6] = [
    Zone::Sea,
    Zone::City,
    Zone::Rust,
    Zone::Coral,
    Zone::Station,
    Zone::Corona,
];

/// Arterias con las que mueve a cada uno, y segundos de tu propio fuego que aguanta cada una.
const CORDS: usize = 3;
const CORD: f32 = 4.4;
/// Lo menos que duran las tres juntas, por fuerte que pegues; y lo más que aguanta el títere.
const LEAST: f32 = 13.0;
const MOST: f32 = 50.0;
/// Segundos entre que queda libre y que se acaba el recuerdo.
const FREE: f32 = 2.0;
/// Lo que le quita al Corazón el que se cobra (de la cámara que sigue).
const OWED: f32 = 0.20;
/// Cuánto del golpe a un definitivo agotado le llega al Corazón.
const SHARE: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    /// Llega (y si es un títere, le clava las arterias).
    Come,
    Fight,
    /// Libre.
    Free,
    /// Se lo lleva de regreso.
    Leave,
}

/// Una arteria: del Corazón al cuerpo, con un nudo donde se clava.
struct Cord {
    /// El nudo, en el mundo.
    at: Vec2,
    /// Cuánto ha salido (0..1) y hace cuánto se cortó.
    out: f32,
    cut: Option<f32>,
    hp: f32,
    max: f32,
    hit: f32,
    glow: f32,
    phase: f32,
}

pub struct Called {
    pub who: Who,
    act: Act,
    pub t: f32,
    st: f32,
    /// La hidra, el dragón o un definitivo. Los de siempre andan en `Game.boss`.
    pub titan: Option<Box<Titan>>,
    cords: Vec<Cord>,
    /// Qué tan podrido está (0..1).
    rot: f32,
    seed: f32,
    /// Cuánto vale todavía lo que se le puede bajar.
    gate: f32,
    /// Dónde se abre el ojo, y cuánto.
    door: Vec2,
    open: f32,
    /// Del tamaño que va saliendo.
    size: f32,
    /// Segundos desde que se está acabando el recuerdo.
    end: Option<f32>,
}

/// Lo que te debe el que soltaste.
pub enum Favor {
    /// Cruza la pantalla y se le estrella.
    Ram(Box<dyn Jefe>, f32, Vec2),
    /// Su poder, una vez.
    Gift(Ult, f32),
}

impl Who {
    /// Cómo se llama podrido (o entero, si es de los definitivos).
    pub fn name(self) -> &'static str {
        match self {
            Who::Puppet(_, Some(_)) => "DOS COSIDOS",
            Who::Puppet(z, _) => match z {
                Zone::Sea => "HIDRA CORRUPTA",
                Zone::City => "DRAGÓN CORRUPTO",
                Zone::Rust => "EXCAVADORA CORRUPTA",
                Zone::Coral => "MEDUSA CORRUPTA",
                Zone::Station => "NÚCLEO CORRUPTO",
                _ => "LEVIATÁN CORRUPTO",
            },
            Who::Last(l, _) => l.name(),
            Who::Prism(_) => "PRISMA DEFINITIVO",
        }
    }

    /// Y cuando queda libre.
    fn free(self) -> &'static str {
        match self {
            Who::Puppet(_, Some(_)) => "LOS DOS",
            Who::Puppet(z, _) => match z {
                Zone::Sea => "LA HIDRA",
                Zone::City => "EL DRAGÓN",
                Zone::Rust => "LA EXCAVADORA",
                Zone::Coral => "LA MEDUSA",
                Zone::Station => "EL NÚCLEO",
                _ => "EL LEVIATÁN",
            },
            _ => "",
        }
    }

    pub fn puppet(self) -> bool {
        matches!(self, Who::Puppet(..))
    }

    /// El lugar que recuerda.
    fn place(self) -> Option<Zone> {
        match self {
            Who::Puppet(z, _) => Some(z),
            _ => None,
        }
    }

    /// Cuándo clava la primera arteria: a los que llegan nadando les da tiempo de llegar.
    fn clamp(self) -> f32 {
        match self {
            Who::Puppet(Zone::Sea, _) => 4.9,
            Who::Puppet(Zone::City, _) => 4.6,
            _ => 3.3,
        }
    }
}

impl Called {
    fn new(who: Who, b: Vec2, rate: f32) -> Called {
        let cords = if who.puppet() { CORDS } else { 0 };
        Called {
            who,
            act: Act::Come,
            t: 0.0,
            st: 0.0,
            titan: None,
            cords: (0..cords)
                .map(|i| Cord {
                    at: b * vec2(0.8, 0.5),
                    out: 0.0,
                    cut: None,
                    hp: rate * CORD,
                    max: rate * CORD,
                    hit: 0.0,
                    glow: 0.0,
                    phase: 1.7 * i as f32,
                })
                .collect(),
            rot: 0.0,
            seed: gen_range(0.0, 40.0),
            gate: 0.1,
            door: b * vec2(0.76, 0.5),
            open: 0.0,
            size: 0.0,
            end: None,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        if let Some(t) = &mut self.titan {
            t.rescale(k);
        }
        for c in self.cords.iter_mut() {
            c.at *= k;
        }
        self.door *= k;
    }

    fn go(&mut self, a: Act) {
        self.act = a;
        self.st = 0.0;
    }

    fn held(&self) -> usize {
        self.cords.iter().filter(|c| c.cut.is_none()).count()
    }

    /// Lo que lleva de arteria, entre todas (1 → 0).
    fn left(&self) -> f32 {
        let all: f32 = self.cords.iter().map(|c| c.max).sum();
        self.cords.iter().map(|c| c.hp.max(0.0)).sum::<f32>() / all.max(0.1)
    }

    /// El recuerdo que se ve detrás, y por dónde va su borde.
    pub fn memory(&self) -> Option<(Zone, f32)> {
        let z = self.who.place()?;
        let back = self.end.map_or(0.0, |e| ease(0.0, 1.2, e));
        Some((z, 1.04 - 1.10 * ease(0.3, 1.7, self.t) + 1.10 * back))
    }

    /// Un recuerdo se ve con los colores al revés... hasta que él mete la mano.
    pub fn faded(&self) -> bool {
        self.t < self.who.clamp() - 0.35 && self.memory().is_some_and(|m| m.1 < 0.35)
    }

    /// El ojo del cielo: cuánto se abre en cada momento.
    fn lid(&self) -> f32 {
        let (from, shut) = match self.who {
            // esos llegan por su cuenta
            Who::Puppet(Zone::Sea, _) => return 0.0,
            Who::Puppet(..) => (1.1, 2.9),
            _ => (0.5, 2.7),
        };
        let out = match self.act {
            Act::Leave => ease(0.0, 0.35, self.st) * (1.0 - ease(0.8, 1.3, self.st)),
            _ => 0.0,
        };
        let come = if self.act == Act::Come || !self.who.puppet() {
            ease(from, from + 0.45, self.t) * (1.0 - ease(shut - 0.5, shut, self.t))
        } else {
            0.0
        };
        out.max(come)
    }

    /// Cómo se pudre ahora: lo que pide `Beasts::sick`.
    pub fn sick(&self, beat: f32, time: f32) -> Vec4 {
        if self.rot < 0.01 || self.act == Act::Free && self.st > 1.2 {
            return Vec4::ZERO;
        }
        let shiver = 0.20 + 0.55 * beat + 0.15 * (time * 1.3).sin().max(0.0);
        vec4(self.rot, beat, self.seed, shiver)
    }

    /// Tamaño con el que se dibuja el de siempre mientras sale del ojo, y dónde está el ojo.
    pub fn size(&self) -> f32 {
        self.size
    }

    pub fn door(&self) -> Vec2 {
        self.door
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        if self.act == Act::Fight {
            v.extend(self.cords.iter().filter(|c| c.cut.is_none()).map(|c| c.at));
        }
        if let Some(t) = self.titan.as_deref().filter(|_| !self.who.puppet()) {
            match t {
                Titan::Last(u) => u.targets(v),
                Titan::Prism(z) => z.targets(v),
                _ => {}
            }
        }
    }

    pub fn touch(&self, p: Vec2, b: Vec2) -> Option<Blow> {
        if matches!(self.act, Act::Free | Act::Leave) || self.who.puppet() && self.act == Act::Come {
            return None;
        }
        match self.titan.as_deref()? {
            Titan::Hydra(h) => h.touch(p, b),
            Titan::Dragon(d) => d.touch(p),
            Titan::Last(u) => u.touch(p, b),
            Titan::Prism(z) => z.touch(p),
            _ => None,
        }
    }

    pub fn lights(&self, v: &mut Vec<Light>, b: Vec2, beat: f32) {
        match self.titan.as_deref() {
            Some(Titan::Hydra(h)) => h.lights(v),
            Some(Titan::Dragon(d)) => d.lights(v),
            Some(Titan::Last(u)) => u.lights(v, b),
            Some(Titan::Prism(z)) => z.lights(v, b),
            _ => {}
        }
        for c in self.cords.iter().filter(|c| c.cut.is_none() && c.out > 0.9) {
            v.push(Light {
                pos: c.at,
                z: 16.0,
                radius: 46.0 + 30.0 * beat,
                color: vec3(1.0, 0.28, 0.30),
                intensity: 0.7 + 0.9 * beat + c.glow,
            });
        }
        if self.open > 0.05 {
            v.push(Light {
                pos: self.door,
                z: 26.0,
                radius: 190.0 * self.open,
                color: vec3(1.0, 0.25, 0.42),
                intensity: 1.5 * self.open,
            });
        }
    }
}

/// Dónde se le clava cada arteria a los de siempre: desde su centro, a su escala.
fn spots(z: Zone) -> [Vec2; CORDS] {
    match z {
        Zone::Rust => [vec2(-12.0, -25.0), vec2(30.0, -33.0), vec2(4.0, 27.0)],
        Zone::Coral => [vec2(-22.0, -20.0), vec2(4.0, -36.0), vec2(26.0, -14.0)],
        _ => [vec2(-26.0, -26.0), vec2(28.0, -27.0), vec2(-4.0, 37.0)],
    }
}

impl Corazon {
    /// A quién va a llamar, y cuándo.
    pub fn plan_calls(&mut self, visited: &[Zone], lap: u32) {
        let mut pool: Vec<Zone> = PUPPETS.into_iter().filter(|z| lap > 0 || visited.contains(z)).collect();
        // por si llegaste sin pasar por ninguno
        for z in [Zone::Rust, Zone::Coral] {
            if pool.len() < 2 && !pool.contains(&z) {
                pool.push(z);
            }
        }
        for i in (1..pool.len()).rev() {
            pool.swap(i, gen_range(0, i + 1));
        }
        let classic = |z: &Zone| matches!(z, Zone::Rust | Zone::Coral | Zone::Station);
        let first = pool.remove(0);
        // después de la primera vuelta, el segundo viene con alguien cosido
        let pair: Vec<Zone> = pool.iter().copied().filter(classic).take(2).collect();
        let second = match pair[..] {
            [a, b] if lap > 0 => Who::Puppet(a, Some(b)),
            _ => Who::Puppet(pool[0], None),
        };
        self.puppets = vec![second, Who::Puppet(first, None)];
        // el Prisma ya lo conoces; a los otros tres, en la primera vuelta, todavía no
        let mut last = [Last::Medusa, Last::Core, Last::Digger];
        for i in (1..3).rev() {
            last.swap(i, gen_range(0, i + 1));
        }
        let cast = || gen_range(1, 4) as usize;
        self.calls = if lap == 0 {
            vec![
                (1, 0.55, Who::Prism(gen_range(0, 3) as usize)),
                (2, 0.50, Who::Last(last[0], 0)),
            ]
        } else {
            // uno por cámara: el Prisma y dos de los tres definitivos (con cuatro era demasiado)
            let mut v = vec![
                Who::Prism(cast()),
                Who::Last(last[0], cast()),
                Who::Last(last[1], cast()),
            ];
            for i in (1..3).rev() {
                v.swap(i, gen_range(0, i + 1));
            }
            let at = [(0, 0.5), (1, 0.5), (2, 0.5)];
            at.into_iter().zip(v).map(|((r, k), w)| (r, k, w)).collect()
        };
    }
}

impl Game {
    // ───────────────────────── lo llama ─────────────────────────

    pub fn call_boss(&mut self, h: &mut Corazon, who: Who) {
        let rate = self.run.arms.rate();
        h.called = Some(Box::new(Called::new(who, self.bounds, rate)));
        h.settle();
        h.go(Step::Call);
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.globs.clear();
        self.fear.echo = None;
        // los consejos de antes ya no vienen al caso
        self.tip = None;
        let n = h.told_call as usize;
        h.told_call += 1;
        self.run.mind.voice = None;
        self.run.mind.say(if who.puppet() {
            ["¿TE ACUERDAS DE QUIÉN VIVÍA AQUÍ?", "ESTO TAMBIÉN LO GUARDÉ."][n % 2]
        } else if self.run.lap == 0 && matches!(who, Who::Last(..)) {
            "A ESTE TODAVÍA NO LO CONOCES."
        } else {
            [
                "VEN.",
                "NO PELEO SOLO. NO TENGO POR QUÉ.",
                "TODO LO QUE VENCISTE SIGUE SIENDO MÍO.",
            ][n % 3]
        });
        self.snd(Sfx::Warning);
        self.note(&format!("el corazon llama a {who:?}"));
    }

    /// Para pruebas: llama ahora mismo al `n`.
    pub fn debug_call(&mut self, n: usize) {
        let Some(mut t) = self.titan.take() else { return };
        if let Titan::Heart(h) = &mut *t {
            let who = match n {
                0..=5 => Who::Puppet(PUPPETS[n], None),
                6 => Who::Puppet(Zone::Rust, Some(Zone::Coral)),
                10..=13 => Who::Prism(n - 10),
                20..=23 => Who::Last(Last::Medusa, n - 20),
                30..=33 => Who::Last(Last::Core, n - 30),
                _ => Who::Last(Last::Digger, n % 10),
            };
            self.foes.clear();
            h.vast = 0.0;
            h.home();
            h.max = h.max.max(self.run.arms.rate() * 9.0);
            h.hp = h.hp.max(h.max * 0.5);
            self.call_boss(h, who);
        }
        self.titan = Some(t);
    }

    pub fn update_called(&mut self, h: &mut Corazon, dt: f32) {
        let Some(mut c) = h.called.take() else {
            h.go(Step::Open);
            return;
        };
        c.t += dt;
        c.st += dt;
        c.open += (c.lid() - c.open) * (1.0 - (-14.0 * dt).exp());
        let over = if c.who.puppet() {
            self.update_puppet(h, &mut c, dt)
        } else {
            self.update_summon(h, &mut c, dt)
        };
        if over {
            self.call_ends(h, *c);
        } else {
            h.called = Some(c);
        }
    }

    /// Se fue el que llamó: sigue él.
    fn call_ends(&mut self, h: &mut Corazon, c: Called) {
        self.boss = None;
        self.ebullets.clear();
        self.beams.clear();
        h.vast = 0.0;
        h.far = 0.0;
        h.home();
        let eye = h.eye(self.bounds);
        self.push_wave(eye, 2.6, 380.0);
        self.snd(Sfx::Slam);
        if c.who.puppet() {
            let room = h.room() + 1;
            h.go(Step::Open);
            self.new_room(h, room);
            if h.favor.is_none() {
                // no lo soltaste a tiempo: un respiro, y nada más
                let kind = if self.hull <= 2 { Boost::Repair } else { Boost::random() };
                self.drop_pickup(eye - vec2(90.0, 0.0), kind);
            }
            self.charge_pulse(0.4);
        } else {
            h.go(Step::Open);
            h.breathe();
            self.charge_pulse(0.25);
        }
    }

    // ───────────────────────── los corruptos ─────────────────────────

    fn update_puppet(&mut self, h: &mut Corazon, c: &mut Called, dt: f32) -> bool {
        let b = self.bounds;
        let (t, st) = (c.t, c.st);
        let mark = |x: f32| t >= x && t - dt < x;
        let Who::Puppet(zone, other) = c.who else { return true };
        // el titiritero se va arriba, al fondo
        let k = 1.0 - (-2.6 * dt).exp();
        let back = c.end.map_or(0.0, |e| ease(0.0, 1.2, e));
        h.far += (1.0 - back - h.far) * k;
        h.perch(1.0 - back, k);
        h.dead += (0.30 * (1.0 - back) - h.dead) * k;
        h.open += (0.55 - h.open) * k;
        if mark(0.35) {
            self.snd(Sfx::Collapse);
            self.banner(zone.name(), "PERO AL REVÉS", zone.ramp());
        }
        let clamp = c.who.clamp();
        match c.act {
            Act::Come => {
                self.ebullets.clear();
                self.beams.clear();
                self.strikes.clear();
                self.summon_puppet(c, zone, other, dt);
                if let Some(t) = &mut c.titan {
                    self.move_puppet(t, dt * 1.15);
                }
                self.ebullets.clear();
                self.beams.clear();
                self.lanes.clear();
                self.place_cords(c, zone, other);
                for i in 0..c.cords.len() {
                    let at = clamp + 0.42 * i as f32;
                    c.cords[i].out = ease(at - 0.30, at, t);
                    if mark(at - 0.30) {
                        self.snd(Sfx::Whoosh);
                    }
                    if mark(at) {
                        // se le clava
                        let q = c.cords[i].at;
                        h.beat = 1.0;
                        self.snd(Sfx::Slam);
                        self.snd(Sfx::Beat);
                        self.shake = self.shake.max(7.0 + 2.0 * i as f32);
                        self.push_wave(q, 1.9, 300.0);
                        self.parts.burst(q, Ramp::Red, 34, 190.0, 0.7);
                        self.fx.glitch = self.fx.glitch.max(0.35 + 0.1 * i as f32);
                        c.cords[i].glow = 1.0;
                    }
                }
                let grip = c.cords.iter().filter(|q| q.out >= 1.0).count() as f32 / CORDS as f32;
                c.rot += (grip - c.rot) * (1.0 - (-5.0 * dt).exp());
                if mark(clamp + 1.3) {
                    self.announce(c.who.name(), "CORTA LAS TRES ARTERIAS QUE LA MUEVEN", Ramp::Red);
                    self.snd(Sfx::Warning);
                }
                if t > clamp + 1.7 {
                    c.go(Act::Fight);
                }
            }
            Act::Fight => {
                let might = self.run.might();
                if let Some(t) = &mut c.titan {
                    self.move_puppet(t, dt * (0.86 + 0.28 * might + 0.06 * self.run.lap.min(3) as f32));
                }
                self.puppeteer_beats(h, c, might, dt);
                self.place_cords(c, zone, other);
                c.gate = (c.gate + dt / LEAST).min(0.10);
                let goal = c.held() as f32 / CORDS as f32;
                c.rot += (goal - c.rot) * (1.0 - (-3.5 * dt).exp());
                if c.held() == 0 {
                    self.puppet_free(c);
                    c.go(Act::Free);
                } else if st > MOST {
                    // se le acabó la sangre: se lo lleva
                    self.ebullets.clear();
                    self.beams.clear();
                    self.run.mind.say("YA NO ME SIRVE.");
                    c.go(Act::Leave);
                }
            }
            Act::Free => {
                self.ebullets.clear();
                self.beams.clear();
                self.lanes.clear();
                self.invuln = self.invuln.max(0.3);
                c.rot *= (-4.0 * dt).exp();
                match c.titan.as_deref_mut() {
                    Some(Titan::Hydra(x)) => {
                        if st > 1.0 {
                            x.dive();
                        }
                        self.move_hydra(x, dt);
                    }
                    Some(Titan::Dragon(d)) => self.lead_dragon(d, b * vec2(-0.4, -0.3), 210.0 + 190.0 * st, dt),
                    _ => {}
                }
                self.ebullets.clear();
                if gen_range(0.0, 1.0) < dt * 40.0 {
                    // se le cae la costra
                    let mut v = Vec::new();
                    self.puppet_body(c, &mut v);
                    if !v.is_empty() {
                        let (q, r) = v[gen_range(0, v.len())];
                        let q = q + rand_dir() * r;
                        let d = vec2(gen_range(-26.0, 26.0), gen_range(20.0, 90.0));
                        self.parts
                            .spark(q, d, 0.9, 0.6, [Ramp::Red, Ramp::Magenta][gen_range(0, 2)], 2, false);
                    }
                }
                if st > FREE && c.end.is_none() {
                    c.end = Some(0.0);
                    let p = self.player;
                    h.favor = Some(match zone {
                        Zone::Sea => Favor::Gift(Ult::Hydra, 0.0),
                        Zone::City => Favor::Gift(Ult::Dragon, 0.0),
                        _ => match self.boss.take() {
                            Some(x) => Favor::Ram(x, 0.0, vec2(-90.0, p.y)),
                            None => Favor::Gift(Ult::Giant, 0.0),
                        },
                    });
                }
            }
            Act::Leave => {
                self.ebullets.clear();
                self.beams.clear();
                self.lanes.clear();
                match c.titan.as_deref_mut() {
                    Some(Titan::Hydra(x)) => {
                        x.dive();
                        self.move_hydra(x, dt);
                    }
                    Some(Titan::Dragon(d)) => self.lead_dragon(d, b * vec2(1.3, 0.2), 320.0, dt),
                    _ => {
                        c.size = 1.0 - ease(0.35, 1.0, st);
                        if c.size < 0.02 {
                            self.boss = None;
                        }
                    }
                }
                self.ebullets.clear();
                self.place_cords(c, zone, other);
                for q in c.cords.iter_mut() {
                    q.out = 1.0 - ease(0.9, 1.5, st);
                }
                if st > 1.5 && c.end.is_none() {
                    c.end = Some(0.0);
                }
            }
        }
        for q in c.cords.iter_mut() {
            q.hit -= dt;
            q.glow = (q.glow - dt * 2.0).max(0.0);
            if let Some(x) = &mut q.cut {
                *x += dt;
            }
        }
        if let Some(e) = &mut c.end {
            *e += dt;
            if *e > 1.3 {
                return true;
            }
        }
        false
    }

    /// Mientras mueve los hilos también late: entre más traes, más seguido. Cada onda trae su puerta.
    fn puppeteer_beats(&mut self, h: &mut Corazon, c: &Called, might: f32, dt: f32) {
        let every = 11.0 - 6.6 * might;
        if (c.st / every).floor() <= ((c.st - dt) / every).floor() {
            return;
        }
        let o = h.center(self.bounds);
        let to = (self.player - o).to_angle();
        // la puerta nunca queda justo donde estás, pero siempre a la mano
        let gap = to + [0.20, -0.20][gen_range(0, 2)];
        h.ripples.push(Ripple {
            c: o,
            r: 30.0,
            v: 112.0 + 26.0 * might,
            gap,
            half: 0.19 - 0.02 * might,
            hue: 3.0,
        });
        h.beat = 1.0;
        self.snd(Sfx::Beat);
        self.shake = self.shake.max(4.0);
        self.push_wave(o, 1.6, 300.0);
    }

    /// Aparece como era: sano.
    fn summon_puppet(&mut self, c: &mut Called, zone: Zone, other: Option<Zone>, dt: f32) {
        let b = self.bounds;
        let t = c.t;
        let mark = |x: f32| t >= x && t - dt < x;
        match zone {
            Zone::Sea => {
                if mark(1.5) {
                    let mut x = Hydra::new(1.0);
                    x.puppet();
                    c.titan = Some(Box::new(Titan::Hydra(x)));
                }
            }
            Zone::City => {
                c.door = b * vec2(0.86, 0.24);
                if mark(1.5) {
                    c.titan = Some(Box::new(Titan::Dragon(Dragon::new(b, 1.0))));
                    self.snd(Sfx::Portal);
                }
            }
            _ => {
                if mark(1.1) {
                    self.snd(Sfx::Portal);
                    self.shake = self.shake.max(5.0);
                }
                if mark(1.55) {
                    let rate = 0.95 + 0.25 * self.run.might() + 0.06 * self.run.lap.min(3) as f32;
                    let mut x: Box<dyn Jefe> = Box::new(match other {
                        Some(z) => Coro::fused(zone, z, b, 1e5),
                        None => Coro::puppet(zone, b, rate),
                    });
                    x.stage(0.97);
                    self.boss = Some(x);
                    self.push_wave(c.door, 2.4, 380.0);
                    self.snd(Sfx::Nova);
                    self.parts.burst(c.door, Ramp::Magenta, 60, 230.0, 0.8);
                }
                let k = ease(1.55, 2.15, t);
                // sale con impulso y se acomoda
                c.size = k * (1.0 + 0.22 * (k * std::f32::consts::PI).sin());
            }
        }
    }

    fn move_puppet(&mut self, t: &mut Titan, dt: f32) {
        match t {
            Titan::Hydra(x) => self.move_hydra(x, dt),
            Titan::Dragon(x) => self.update_dragon(x, dt),
            _ => {}
        }
    }

    fn move_hydra(&mut self, x: &mut Hydra, dt: f32) {
        self.update_hydra(x, dt);
    }

    /// Las redondas que ocupa su cuerpo.
    fn puppet_body(&self, c: &Called, v: &mut Vec<(Vec2, f32)>) {
        match c.titan.as_deref() {
            Some(Titan::Hydra(x)) => x.body(self.bounds, v),
            Some(Titan::Dragon(d)) => v.extend(d.spots().into_iter().map(|p| (p, 15.0))),
            _ => {
                if let Some(x) = &self.boss {
                    x.bodies(v);
                }
            }
        }
    }

    /// Cada nudo sigue a la parte donde está clavado.
    fn place_cords(&self, c: &mut Called, zone: Zone, other: Option<Zone>) {
        let b = self.bounds;
        let mut at = [None; CORDS];
        match c.titan.as_deref() {
            Some(Titan::Hydra(x)) => {
                for (i, a) in at.iter_mut().enumerate() {
                    *a = x.nape_of(2 * i, b);
                }
            }
            Some(Titan::Dragon(d)) => {
                let v = d.spots();
                for (i, k) in [1usize, 4, 8].into_iter().enumerate() {
                    at[i] = v.get(k.min(v.len() - 1)).map(|q| *q - vec2(0.0, 13.0));
                }
            }
            _ => {
                let Some(x) = &self.boss else { return };
                let mut v = Vec::new();
                x.bodies(&mut v);
                if v.is_empty() {
                    return;
                }
                if zone == Zone::Corona && other.is_none() {
                    // a lo largo del lomo
                    let n = v.len();
                    for (i, k) in [1, n / 3, 2 * n / 3].into_iter().enumerate() {
                        let (q, r) = v[k.min(n - 1)];
                        let (next, _) = v[(k + 1).min(n - 1)];
                        let d = dir_or(q - next, Vec2::NEG_X);
                        let up = vec2(d.y, -d.x);
                        let up = if up.y > 0.0 { -up } else { up };
                        at[i] = Some(q + up * (r + 9.0));
                    }
                } else if let Some(z2) = other {
                    // dos arriba y una que los amarra
                    let big = |z: Zone, half: f32| {
                        v.iter()
                            .filter(|(q, _)| (q.y - b.y * 0.5) * half > 0.0)
                            .max_by(|a, c| a.1.total_cmp(&c.1))
                            .map(|(q, _)| *q + spots(z)[0] * 0.9)
                    };
                    let (a, z) = (big(zone, -1.0), big(z2, 1.0));
                    at = [a, z, a.zip(z).map(|(a, z)| (a + z) * 0.5 + vec2(22.0, 0.0))];
                } else {
                    let mid = v[0].0
                        - if zone == Zone::Rust {
                            vec2(17.0 * PUPPET, 0.0)
                        } else {
                            Vec2::ZERO
                        };
                    for (a, s) in at.iter_mut().zip(spots(zone)) {
                        *a = Some(mid + s * PUPPET);
                    }
                }
            }
        }
        for (q, a) in c.cords.iter_mut().zip(at) {
            if let Some(a) = a.filter(|_| q.cut.is_none()) {
                q.at = a.clamp(Vec2::splat(9.0), b - 9.0);
            }
        }
    }

    /// Le cortaste la última.
    fn puppet_free(&mut self, c: &mut Called) {
        let mut v = Vec::new();
        self.puppet_body(c, &mut v);
        let p = v.first().map_or(c.door, |x| x.0);
        self.ebullets.clear();
        self.beams.clear();
        self.slowmo = self.slowmo.max(1.0);
        self.flash = self.flash.max(0.35);
        self.shake = self.shake.max(12.0);
        self.fx.phase(p);
        self.push_wave(p, 3.4, 430.0);
        for (k, r) in [Ramp::Gold, Ramp::Cyan, Ramp::Steel].into_iter().enumerate() {
            self.ring_fx(p, 170.0 + 90.0 * k as f32, 0.9, r);
        }
        self.parts.burst(p, Ramp::Gold, 90, 250.0, 1.0);
        self.snd(Sfx::Fusion);
        self.snd(Sfx::Collapse);
        self.add_score(9000, p, true);
        self.spawn_gems(p - vec2(50.0, 0.0), 14);
        self.announce(c.who.free(), "YA NO ES DE ÉL, Y TE DEBE UNA", Ramp::Gold);
        self.run.mind.voice = None;
        self.run.mind.say(if self.run.lap == 0 {
            "¿QUÉ HACES? ESO ERA MÍO."
        } else {
            "SIEMPRE HAY OTRO."
        });
        self.free_lock();
        self.note(&format!("libre {:?} en {:.0}s", c.who, c.st));
    }

    /// Un golpe a lo que trajo. Las arterias primero; el cuerpo es un escudo, pero algo les llega.
    pub fn called_hit(&mut self, h: &mut Corazon, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(mut c) = h.called.take() else { return false };
        let hit = if c.who.puppet() {
            self.puppet_hit(&mut c, p, r, dmg)
        } else {
            match c.titan.as_deref_mut() {
                Some(Titan::Last(u)) => self.last_hit(u, p, r, dmg),
                Some(Titan::Prism(z)) => self.prisma_hit(z, p, r, dmg),
                _ => false,
            }
        };
        h.called = Some(c);
        hit
    }

    fn puppet_hit(&mut self, c: &mut Called, p: Vec2, r: f32, dmg: f32) -> bool {
        if c.act != Act::Fight {
            return false;
        }
        let near = c
            .cords
            .iter()
            .position(|q| q.cut.is_none() && q.at.distance(p) < 16.0 + r);
        let (i, k) = match near {
            Some(i) => (i, 1.0),
            None => {
                let mut v = Vec::new();
                self.puppet_body(c, &mut v);
                if !v.iter().any(|(q, x)| q.distance(p) < x + r) {
                    return false;
                }
                self.parts.burst(p, Ramp::Steel, 2, 80.0, 0.2);
                // a la que ya va más gastada
                let worst = (0..c.cords.len())
                    .filter(|i| c.cords[*i].cut.is_none())
                    .min_by(|a, b| c.cords[*a].hp.total_cmp(&c.cords[*b].hp));
                (worst.unwrap_or(0), 0.30)
            }
        };
        let all = c.cords.iter().map(|q| q.max).sum::<f32>().max(0.1);
        let q = &mut c.cords[i];
        let through = (dmg * k / all).min(c.gate.max(0.0));
        c.gate -= through;
        q.hp -= through * all;
        if k >= 1.0 {
            q.hit = 0.05;
            self.parts.burst(p, Ramp::Red, 3, 90.0, 0.25);
        }
        if q.hp <= 0.0 {
            self.cut_cord(c, i);
        }
        true
    }

    fn cut_cord(&mut self, c: &mut Called, i: usize) {
        let q = &mut c.cords[i];
        q.hp = 0.0;
        q.cut = Some(0.0);
        let p = q.at;
        match c.titan.as_deref_mut() {
            Some(Titan::Hydra(x)) => x.let_go(2 * i),
            Some(Titan::Dragon(d)) if c.cords.iter().all(|q| q.cut.is_some()) => d.wake(),
            _ => {}
        }
        self.boom(p, 8.0, Ramp::Red);
        self.parts.burst(p, Ramp::Red, 56, 230.0, 0.8);
        self.push_wave(p, 2.2, 340.0);
        self.shake = self.shake.max(8.0);
        self.slowmo = self.slowmo.max(0.28);
        self.snd(Sfx::ShieldBreak);
        self.snd(Sfx::Split);
        self.spawn_gems(p, 8);
        self.add_score(2500, p, true);
        // lo que andaba en el aire era de él
        self.ebullets.retain(|e| e.pos.distance(p) > 130.0);
        let left = c.held();
        if left > 0 {
            self.float_text(
                p - vec2(0.0, 16.0),
                match left {
                    1 => "QUEDA UNA".to_string(),
                    n => format!("QUEDAN {n}"),
                },
                Ramp::Gold,
            );
        }
    }

    /// Tu Pulso también las lastima.
    pub fn called_pulse(&mut self, h: &mut Corazon, o: Vec2, r0: f32, r1: f32) {
        let Some(mut c) = h.called.take() else { return };
        if c.who.puppet() {
            for i in 0..c.cords.len() {
                let q = &mut c.cords[i];
                let d = q.at.distance(o);
                if c.act == Act::Fight && q.cut.is_none() && d >= r0 && d < r1 {
                    q.hp -= q.max * 0.22;
                    q.hit = 0.12;
                    if q.hp <= 0.0 {
                        self.cut_cord(&mut c, i);
                    }
                }
            }
        } else {
            match c.titan.as_deref_mut() {
                Some(Titan::Last(u)) => self.last_pulse(u, o, r0, r1),
                Some(Titan::Prism(z)) => self.prisma_pulse(z, o, r0, r1),
                _ => {}
            }
        }
        h.called = Some(c);
    }

    // ───────────────────────── los definitivos ─────────────────────────

    fn update_summon(&mut self, h: &mut Corazon, c: &mut Called, dt: f32) -> bool {
        let b = self.bounds;
        let (t, st) = (c.t, c.st);
        let mark = |x: f32| t >= x && t - dt < x;
        let leaving = c.act == Act::Leave;
        // detrás de todo y enorme: lo mira pelear
        let k = 1.0 - (-2.4 * dt).exp();
        h.far += (0.0 - h.far) * k;
        h.vast += (if leaving { 0.0 } else { 1.0 } - h.vast) * k;
        h.dead += (if leaving { 0.0 } else { 0.34 } - h.dead) * k;
        h.open += (0.9 - h.open) * k;
        match c.act {
            Act::Come => {
                if let Who::Last(l, _) = c.who {
                    c.door = l.home() * b;
                } else {
                    c.door = b * vec2(0.80, 0.5);
                }
                self.ebullets.clear();
                self.beams.clear();
                if mark(0.05) {
                    h.beat = 1.0;
                    self.snd(Sfx::Boom3);
                    self.push_wave(h.eye(b), 2.6, 420.0);
                    self.fx.glitch = self.fx.glitch.max(0.4);
                    self.shake = self.shake.max(8.0);
                }
                if mark(0.5) {
                    self.snd(Sfx::Portal);
                }
                if mark(0.95) {
                    c.titan = Some(Box::new(match c.who {
                        Who::Last(l, n) => Titan::Last(Box::new(Ultimo::called(l, b, n))),
                        Who::Prism(n) => Titan::Prism(Prisma::called(b, n)),
                        _ => return true,
                    }));
                    c.go(Act::Fight);
                }
            }
            Act::Fight => {
                let (gone, spill) = match c.titan.as_deref_mut() {
                    Some(Titan::Last(u)) => {
                        self.update_last(u, dt);
                        (u.gone, std::mem::take(&mut u.spill))
                    }
                    Some(Titan::Prism(z)) => {
                        self.update_prisma(z, dt);
                        (z.dead(), std::mem::take(&mut z.spill))
                    }
                    _ => (true, 0.0),
                };
                if spill > 0.0 {
                    // comparten la sangre
                    h.bleed(spill * SHARE);
                }
                if gone {
                    self.ebullets.clear();
                    self.beams.clear();
                    self.snd(Sfx::Portal);
                    c.go(Act::Leave);
                }
            }
            _ => {
                let size = 1.0 - ease(0.15, 0.85, st);
                match c.titan.as_deref_mut() {
                    Some(Titan::Last(u)) => {
                        u.size = size;
                        u.fade(dt);
                    }
                    Some(Titan::Prism(z)) => z.shrink(size),
                    _ => {}
                }
                if gen_range(0.0, 1.0) < dt * 60.0 && st < 0.9 {
                    let a = rand_dir() * gen_range(40.0, 130.0);
                    self.parts.spark(
                        c.door + a,
                        -a * 2.2,
                        0.45,
                        0.0,
                        [Ramp::Red, Ramp::Magenta][gen_range(0, 2)],
                        1,
                        true,
                    );
                }
                if st > 0.9 {
                    c.titan = None;
                }
                return st > 1.3;
            }
        }
        false
    }

    // ───────────────────────── el que soltaste se cobra ─────────────────────────

    /// Devuelve si sigue en eso: mientras, el Corazón no hace nada.
    pub fn update_favor(&mut self, h: &mut Corazon, dt: f32) -> bool {
        let Some(mut f) = h.favor.take() else { return false };
        let b = self.bounds;
        let eye = h.eye(b);
        let (over, blow) = match &mut f {
            Favor::Ram(_, t, at) => {
                let was = *t;
                *t += dt;
                const HIT: f32 = 1.05;
                let u = (*t / HIT).powf(2.1);
                let from = vec2(-110.0, at.y);
                let to = eye - vec2(30.0, 0.0);
                *at = if *t < HIT {
                    vec2(
                        from.x + (to.x - from.x) * u,
                        at.y + (to.y - at.y) * (1.0 - (-3.0 * dt).exp()),
                    )
                } else {
                    // lo atraviesa y sigue de largo
                    to + vec2((*t - HIT) * 520.0, 0.0)
                };
                if was <= 0.0 {
                    self.snd(Sfx::Whoosh);
                    self.snd(Sfx::Charge);
                }
                self.fx.rush = self.fx.rush.max(0.5 * u.min(1.0));
                (*t > 1.7, was < HIT && *t >= HIT)
            }
            Favor::Gift(u, t) => {
                let was = *t;
                *t += dt;
                if was <= 0.10 && *t > 0.10 && self.power.is_none() {
                    self.cut_tag = Some("TE DEBÍA UNA");
                    let u = *u;
                    self.release(u, 2.0);
                }
                (*t > 2.1, was < 1.6 && *t >= 1.6)
            }
        };
        if blow {
            h.bleed(h.max * OWED);
            h.daze(1.7);
            self.boom(eye, 16.0, Ramp::Gold);
            for _ in 0..5 {
                let q = eye + rand_dir() * gen_range(10.0, 50.0);
                self.boom(q, gen_range(5.0, 10.0), Ramp::Red);
            }
            self.parts.burst(eye, Ramp::Gold, 90, 280.0, 0.9);
            self.push_wave(eye, 3.8, 440.0);
            self.fx.slam();
            self.shake = self.shake.max(14.0);
            self.slowmo = self.slowmo.max(0.5);
            self.flash = self.flash.max(0.3);
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Boom3);
        }
        if !over {
            h.favor = Some(f);
        }
        !over
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// El ojo del cielo va detrás de quien sale de él.
    pub fn draw_door(&self, h: &Corazon, mats: &Mats) {
        let Some(c) = h.called.as_ref().filter(|c| c.open > 0.02) else {
            return;
        };
        let big = c.who.puppet();
        let w = if big { 92.0 } else { 112.0 };
        let half = vec2(w * 1.30, w * 0.95 + 26.0).ceil();
        let mut q = Pose::new(half * 2.0, half, self.time);
        // la pupila se abre cuando sale alguien
        let out = ease(0.35, 1.0, c.open);
        q.p[0] = vec4(c.open, h.beat, out, 0.6 + 0.4 * h.beat);
        q.p[1] = vec4(w, 0.0, 0.0, 0.0);
        mats.beasts.draw(&mats.beasts.door, c.door, &q);
    }

    /// Lo que trajo, con sus arterias encima.
    pub fn draw_called(&self, h: &Corazon, atlas: &Atlas, mats: &Mats) {
        if let Some(Favor::Ram(x, t, at)) = &h.favor {
            self.draw_ram(x.as_ref(), *t, *at, mats);
        }
        let Some(c) = &h.called else { return };
        let b = self.bounds;
        let sick = c.sick(h.beat, self.time);
        mats.beasts.sick.set(sick);
        match c.titan.as_deref() {
            Some(Titan::Hydra(x)) => self.draw_hydra(x, mats),
            Some(Titan::Dragon(d)) => self.draw_dragon(d, mats),
            _ => {}
        }
        mats.beasts.sick.set(Vec4::ZERO);
        if !c.who.puppet() {
            if let Some(t) = c.titan.as_deref() {
                self.draw_one(t, atlas, mats);
            }
            return;
        }
        let from = h.center(b);
        for q in &c.cords {
            self.draw_cord(c, q, from, h.beat, mats);
        }
    }

    /// Una arteria: por ella baja cada latido.
    fn draw_cord(&self, c: &Called, q: &Cord, from: Vec2, beat: f32, mats: &Mats) {
        let t = self.time;
        let (mut out, mut wild) = (q.out, 0.0);
        if let Some(x) = q.cut {
            // suelta, se recoge dando latigazos
            out = 1.0 - ease(0.05, 0.75, x);
            wild = 1.0 - ease(0.3, 0.9, x);
        }
        if out < 0.02 {
            return;
        }
        const N: usize = 12;
        let d = q.at - from;
        let n = vec2(-d.y, d.x).normalize_or_zero();
        let long = d.length();
        let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
        let pts: Vec<Vec3> = (0..N)
            .map(|k| {
                let u = k as f32 / (N - 1) as f32;
                let arc = (u * std::f32::consts::PI).sin();
                let sway = (4.0 + 26.0 * wild) * (u * 8.0 - t * (3.0 + 16.0 * wild) + q.phase).sin() * arc;
                // cuelga un poco
                let sag = vec2(0.0, (0.10 * long).min(26.0) * arc);
                let p = from + d * u + n * sway + sag;
                // el latido corre como un bulto
                let w = (u * 7.5 - t * 5.2 - q.phase).sin().max(0.0).powi(4);
                let r = 6.4 + 2.0 * (1.0 - u) + 2.8 * w;
                lo = lo.min(p - 26.0);
                hi = hi.max(p + 26.0);
                vec3(p.x, p.y, r)
            })
            .collect();
        let (lo, hi) = (lo.max(Vec2::splat(-30.0)).floor(), hi.min(self.bounds + 30.0).ceil());
        if hi.x <= lo.x || hi.y <= lo.y {
            return;
        }
        let mut o = Pose::new(hi - lo, Vec2::ZERO, t);
        o.p[0] = vec4(0.0, out.max(0.03), 3.0, 0.6 + 0.4 * beat);
        for (a, p) in o.pts.iter_mut().zip(&pts) {
            *a = vec4(p.x - lo.x, p.y - lo.y, p.z, 0.0);
        }
        // más oscura que el nudo: lo que hay que ver es dónde pegarle
        mats.beasts.air.set(vec4(0.66, 0.34, 0.44, 0.8 - 0.35 * beat));
        mats.beasts.draw(&mats.beasts.root, lo, &o);
        mats.beasts.air.set(Vec4::ZERO);
        if q.cut.is_some() || out < 0.98 {
            return;
        }
        // ── el nudo ──
        let hp = (q.hp / q.max).clamp(0.0, 1.0);
        let r = 14.0 + 2.0 * beat;
        let half = (r * 2.9).ceil();
        let mut o = Pose::new(Vec2::splat(half * 2.0), Vec2::splat(half), t + q.phase);
        o.p[0] = vec4(1.0, 1.0, 3.0, 0.5 + 0.5 * beat);
        o.p[1] = vec4(0.45 * wince(q.hit, t), r, hp, 0.25);
        mats.beasts.draw(&mats.beasts.root, q.at, &o);
        if c.act == Act::Fight {
            // dónde pegarle, y cuánto le queda
            let g = r + 9.0 + 2.0 * (t * 6.0 + q.phase).sin();
            for k in 0..4 {
                let e = Vec2::from_angle(t * 1.1 + k as f32 * TAU / 4.0);
                let n = vec2(-e.y, e.x);
                let (a, b) = (q.at + e * g, q.at + e * (g + 6.0));
                line(a, b, 3.0, pal(25));
                draw_triangle(a - e * 2.0, b + n * 3.0, b - n * 3.0, pal(10));
            }
            let n = 18;
            for k in 0..n {
                let on = (k as f32) < hp * n as f32;
                let e = Vec2::from_angle(-TAU * 0.25 + TAU * k as f32 / n as f32);
                let p = (q.at + e * (r + 5.0)).floor() - 1.0;
                draw_rectangle(p.x - 1.0, p.y - 1.0, 4.0, 4.0, pal(25));
                draw_rectangle(p.x, p.y, 2.0, 2.0, if on { pal(11) } else { pal(23) });
            }
        }
    }

    /// El que soltaste, de lado contrario y a toda velocidad.
    fn draw_ram(&self, x: &dyn Jefe, t: f32, at: Vec2, mats: &Mats) {
        let b = self.bounds;
        let mut v = Vec::new();
        x.bodies(&mut v);
        let mid = v.first().map_or(b * vec2(0.76, 0.5), |q| q.0);
        // la estela
        for k in 1..5 {
            let q = at - vec2(26.0 * k as f32 * (0.4 + t), 0.0);
            disc(q, 26.0 - 4.0 * k as f32, alpha(pal(10), 0.16));
            ring(q, 30.0 - 3.0 * k as f32, alpha(pal(11), 0.22));
        }
        // de la pantalla donde mira a la izquierda, a la de verdad, volteado
        let m = Mat4::from_translation(vec3(at.x + mid.x, at.y - mid.y, 0.0)) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0));
        unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
        x.paint(self.time, Vec2::ZERO, 1.0, &mats.beasts);
        unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
    }

    /// La barra de arriba, mientras hay alguien de visita.
    pub fn called_bar(&self, h: &Corazon) -> Option<RiftBar> {
        let c = h.called.as_ref()?;
        let bar = match c.titan.as_deref() {
            Some(Titan::Last(u)) => self.last_bar(u),
            Some(Titan::Prism(z)) => {
                let (fill, sub) = z.bar();
                RiftBar {
                    name: c.who.name(),
                    ramp: Ramp::Magenta,
                    fill: Some(fill),
                    sub,
                    ally: None,
                }
            }
            _ => {
                let n = c.held();
                let sub = match (c.act, n) {
                    (Act::Fight, 1) => "LE QUEDA UNA ARTERIA".to_string(),
                    (Act::Fight, n) => format!("LE QUEDAN {n} ARTERIAS"),
                    _ => String::new(),
                };
                let fresh = c.act == Act::Come && c.rot < 0.3;
                RiftBar {
                    name: if fresh || c.act == Act::Free {
                        c.who.free()
                    } else {
                        c.who.name()
                    },
                    ramp: if fresh { Ramp::Steel } else { Ramp::Red },
                    fill: (c.act != Act::Free).then(|| c.left()),
                    sub,
                    ally: None,
                }
            }
        };
        Some(bar)
    }
}

impl Called {
    /// Algo que no conviene cortar.
    pub fn scene(&self) -> bool {
        self.act != Act::Fight
            || match self.titan.as_deref() {
                Some(Titan::Last(u)) => u.scene(),
                Some(Titan::Prism(_)) => true,
                _ => false,
            }
    }

    /// Para pruebas: corta lo que queda, o salta a lo que sigue.
    pub fn debug_end(&mut self) {
        for q in self.cords.iter_mut() {
            q.hp = q.hp.min(0.001);
        }
        if let Some(Titan::Last(u)) = self.titan.as_deref_mut() {
            if u.stage == Phase::Hot {
                u.gone = true;
            }
        }
    }
}
