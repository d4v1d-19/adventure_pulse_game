//! El Corazón del Pulso: el último jefe, y el único que te conoce.
//!
//! 1. **Expediente.** Enseña lo que midió de ti en esta partida. No inventa nada.
//! 2. **Su cuerpo** se arma pieza por pieza con lo que cruzaste, y con medio cuerpo empieza a
//!    jugar tus propias tarjetas.
//! 3. **Tres cámaras.** Abierto, su vida se mide en segundos de tu propio fuego: por más ventajas
//!    que lleves, dura lo mismo. Si abusas de un arma le crece una coraza contra esa, que rompe tu
//!    Pulso. Pega con lo que más te cuesta, en tu rincón y del lado hacia donde esquivas. Entre una
//!    cámara y otra te mete en un recuerdo: un lugar que ya cruzaste, al revés, con su jefe podrido
//!    y colgado de sus arterias. Y a media cámara llama a los definitivos (`invoca.rs`).
//! 4. **El espejo y tu reverso** (`reverso.rs`).
//! 5. **El último latido.** Lo apagas tú.

use crate::armas::{Tool, TOOLS};
use crate::criaturas::Pose;
use crate::dibujo::{dashed, disc, line, ring};
use crate::eclipse::{too_much, Dark};
use crate::expediente::{Page, ALL_PAGES};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::invoca::{Called, Favor, Who};
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::linaje::*;
use crate::mejoras::*;
use crate::mente::{Topic, GRID};
use crate::naves::*;
use crate::reverso::{Mirror, Reverso};
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// A oscuras. Cada latido lo alumbra más cerca.
    Wake,
    /// Enseña lo que sabe.
    File,
    /// Decide si te deja la nave que le sacaste.
    Judge,
    /// Pesa lo que traes: quiere que pelees con lo mismo que cualquiera.
    Weigh,
    Guard,
    Open,
    Memory,
    /// Llamó a alguien (`invoca.rs`).
    Call,
    /// Se detiene. Algo viene.
    Still,
    Mirror,
    Duel,
    Last,
    /// Silencio.
    Hush,
    Gone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Rest,
    /// Laten ondas con una puerta.
    Beat,
    /// Te mira, y la mirada quema.
    Stare,
    /// Tus tarjetas en tu contra.
    Card,
    /// Lo que más te pega.
    Lesson,
    /// Arterias que clavan en tu rincón.
    Corner,
    /// Cierra el lado hacia donde esquivas.
    Side,
    /// Glóbulos: los rojos pegan, los azules te cargan.
    Blood,
}

/// Una onda que crece con una puerta por donde pasar.
#[derive(Clone, Copy)]
pub struct Ripple {
    pub c: Vec2,
    pub r: f32,
    pub v: f32,
    pub gap: f32,
    pub half: f32,
    pub hue: f32,
}

impl Ripple {
    /// ¿Te toca? Solo cuenta el frente, no lo que ya pasó.
    pub fn hits(&self, p: Vec2) -> bool {
        let d = p - self.c;
        let off = (d.to_angle() - self.gap + PI).rem_euclid(TAU) - PI;
        (d.length() - self.r).abs() < 5.0 + hitbox() && off.abs() > self.half
    }

    pub fn draw(&self, b: Vec2, t: f32, mats: &Mats) {
        let mut q = Pose::new(b.ceil() + 2.0, self.c, t);
        q.p[0] = vec4(self.r, 9.0, self.hue, 1.0);
        q.p[1] = vec4(self.gap, self.half, 0.0, 0.0);
        mats.beasts.draw(&mats.beasts.wave, self.c, &q);
    }
}

struct Cell {
    pos: Vec2,
    vel: Vec2,
    blue: bool,
    hp: f32,
    t: f32,
    hit: f32,
}

/// Una arteria que se clava.
struct Spear {
    from: Vec2,
    to: Vec2,
    t: f32,
}

const SPEAR_WARN: f32 = 0.95;
const SPEAR_LIFE: f32 = 2.2;

pub struct Corazon {
    pub step: Step,
    pub st: f32,
    pub t: f32,
    /// Centro, en fracciones de la pantalla.
    at: Vec2,
    /// Qué tan atrás está (0 cerca, 1 en el fondo).
    pub far: f32,
    /// Detrás de todo y enorme: mira pelear a tu reverso.
    pub vast: f32,
    pub beat: f32,
    next: f32,
    pub open: f32,
    rage: f32,
    pub dead: f32,
    look: Vec2,
    pub hp: f32,
    pub max: f32,
    /// Qué parte de la cámara puede perder ahora mismo a daño completo. Se llena con el tiempo.
    gate: f32,
    /// Segundos en esta cámara.
    room_t: f32,
    room: usize,
    hit: f32,
    stun: f32,
    shell: f32,
    shell_t: f32,
    against: Option<Tool>,
    took: [f32; TOOLS],
    act: Act,
    act_t: f32,
    plan: Vec<Act>,
    pub ripples: Vec<Ripple>,
    cells: Vec<Cell>,
    spears: Vec<Spear>,
    /// Hacia dónde mira cuando quema, y cuánto lleva.
    gaze: Option<(f32, f32)>,
    memory: Option<Zone>,
    pub edge: f32,
    places: Vec<Zone>,
    // ── su cuerpo ──
    guard: u8,
    deck: Vec<Upgrade>,
    played: usize,
    play_t: f32,
    told: u32,
    /// Ráfaga y anillos en curso: (cuántos faltan, para cuándo).
    burst: (u32, f32),
    rings: (u32, f32),
    // ── lo que sigue ──
    pub file: Vec<(&'static str, String)>,
    pub mirror: Option<Mirror>,
    pub rev: Option<Box<Reverso>>,
    pub words: Vec<(f32, String)>,
    /// A dónde vuelve después de decidir, y si ya decidió antes de empezar.
    after: (Step, f32, f32),
    judged: bool,
    // ── los que llama ──
    pub called: Option<Box<Called>>,
    /// Los definitivos: en qué cámara, con cuánta vida suya, y quién.
    pub calls: Vec<(usize, f32, Who)>,
    /// Los corruptos, del último al primero.
    pub puppets: Vec<Who>,
    pub favor: Option<Favor>,
    pub told_call: u32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// El color de la coraza según el arma que resiste (los de `corazon.glsl`).
fn shell_hue(t: Tool) -> f32 {
    match t {
        Tool::Cannon => 1.0,
        Tool::Missile => 2.0,
        Tool::Laser => 3.0,
        Tool::Bolt => 4.0,
        Tool::Drone => 5.0,
        Tool::Power => 6.0,
    }
}

impl Corazon {
    fn new(file: Vec<(&'static str, String)>, places: Vec<Zone>, deck: Vec<Upgrade>) -> Corazon {
        Corazon {
            step: Step::Wake,
            st: 0.0,
            t: 0.0,
            at: HOME,
            far: 0.0,
            vast: 0.0,
            beat: 0.0,
            next: 1.0,
            open: 0.0,
            rage: 1.0,
            dead: 0.0,
            look: Vec2::NEG_X,
            hp: 1.0,
            max: 1.0,
            gate: 0.1,
            room_t: 0.0,
            room: 0,
            hit: 0.0,
            stun: 0.0,
            shell: 0.0,
            shell_t: 0.0,
            against: None,
            took: [0.0; TOOLS],
            act: Act::Rest,
            act_t: 0.0,
            plan: Vec::new(),
            ripples: Vec::new(),
            cells: Vec::new(),
            spears: Vec::new(),
            gaze: None,
            memory: None,
            edge: 1.04,
            places,
            guard: 0,
            deck,
            played: 0,
            play_t: 0.0,
            told: 0,
            burst: (0, 0.0),
            rings: (0, 0.0),
            file,
            mirror: None,
            rev: None,
            words: Vec::new(),
            after: (Step::Guard, 0.0, 0.0),
            judged: false,
            called: None,
            calls: Vec::new(),
            puppets: Vec::new(),
            favor: None,
            told_call: 0,
        }
    }

    // ── para `invoca.rs` ──

    /// Suelta todo lo que estaba haciendo.
    pub fn settle(&mut self) {
        self.gaze = None;
        self.against = None;
        self.shell = 0.0;
        self.stun = 0.0;
        self.ripples.clear();
        self.cells.clear();
        self.spears.clear();
        self.burst = (0, 0.0);
        self.rings = (0, 0.0);
    }

    pub fn home(&mut self) {
        self.at = HOME;
    }

    /// Se sube a la esquina del fondo (`up`: cuánto) a mover los hilos.
    pub fn perch(&mut self, up: f32, k: f32) {
        let goal = HOME.lerp(vec2(0.825, 0.255), up);
        self.at += (goal - self.at) * k;
    }

    pub fn room(&self) -> usize {
        self.room
    }

    /// Un respiro antes de lo que sigue.
    pub fn breathe(&mut self) {
        self.act = Act::Rest;
        self.act_t = 0.0;
    }

    /// Le duele lo de los otros.
    pub fn bleed(&mut self, dmg: f32) {
        self.hp = (self.hp - dmg).max(self.floor());
        self.hit = 0.05;
    }

    pub fn daze(&mut self, secs: f32) {
        self.stun = self.stun.max(secs);
        self.gaze = None;
    }

    /// Hasta dónde le puede bajar la vida antes de llamar al que sigue.
    fn floor(&self) -> f32 {
        let next = self.calls.first().filter(|c| c.0 == self.room);
        next.map_or(0.0, |c| c.1 * self.max)
    }

    pub fn rescale(&mut self, k: Vec2) {
        for r in self.ripples.iter_mut() {
            r.c *= k;
            r.r *= k.x;
        }
        for c in self.cells.iter_mut() {
            c.pos *= k;
        }
        for s in self.spears.iter_mut() {
            s.from *= k;
            s.to *= k;
        }
        if let Some(r) = &mut self.rev {
            r.rescale(k);
        }
        if let Some(c) = &mut self.called {
            c.rescale(k);
        }
        if let Some(m) = &mut self.mirror {
            m.rescale(k);
        }
    }

    pub fn dead(&self) -> bool {
        self.step == Step::Gone
    }

    pub fn go(&mut self, s: Step) {
        self.step = s;
        self.st = 0.0;
    }

    pub fn debug_end(&mut self) {
        match self.step {
            Step::Wake | Step::File | Step::Still | Step::Mirror | Step::Hush | Step::Memory | Step::Judge => {
                self.st += 20.0
            }
            Step::Open => {
                self.hp = 0.0;
                let room = self.room;
                self.calls.retain(|c| c.0 != room);
            }
            Step::Call => {
                if let Some(c) = &mut self.called {
                    c.debug_end();
                }
            }
            Step::Duel => {
                if let Some(r) = &mut self.rev {
                    r.debug_end();
                }
            }
            _ => {}
        }
    }

    /// Para pruebas: lo `i` que sabe hacer; con `power`, la definitiva copiada.
    pub fn debug_next(&mut self, i: usize, power: bool) {
        const ALL: [Act; 7] = [
            Act::Beat,
            Act::Stare,
            Act::Card,
            Act::Lesson,
            Act::Corner,
            Act::Side,
            Act::Blood,
        ];
        if let Some(r) = &mut self.rev {
            if power {
                r.debug_power(i);
            } else {
                r.debug_next(i);
            }
        } else if self.step == Step::Open {
            self.act = ALL[i % ALL.len()];
            self.act_t = 0.0;
        }
    }

    /// En qué va la pelea, para los registros de prueba.
    pub fn phase(&self) -> String {
        match (&self.rev, self.step) {
            (Some(r), _) => format!("Duel/{}", r.phase()),
            (_, Step::Open) => format!("Open{}/{:?}", self.room + 1, self.act),
            (_, Step::Call) => self
                .called
                .as_ref()
                .map_or(String::new(), |c| format!("Call/{:?}", c.who).replace(", ", "+")),
            (_, s) => format!("{s:?}"),
        }
    }

    /// Escena tranquila: sin marcador y sin disparos.
    pub fn hush(&self) -> bool {
        matches!(
            self.step,
            Step::Wake | Step::File | Step::Judge | Step::Hush | Step::Gone
        )
    }

    /// Mientras despierta: qué tan negro está todo, cuánta luz hay detrás de él y cuánto le falta
    /// para dejar de ser una sombra.
    fn dusk(&self) -> (f32, f32, f32) {
        if self.step != Step::Wake {
            return (0.0, 0.0, 0.0);
        }
        let st = self.st;
        let seen = WAKE[2];
        let night = 1.0 - ease(seen + 0.35, SETTLE + 0.9, st);
        let light = WAKE
            .iter()
            .map(|t| if st > *t { (-(st - t) * 3.0).exp() } else { 0.0 })
            .fold(0.0, f32::max);
        // al tercero ya no se apaga
        let light = light.max(0.42 * ease(seen, seen + 0.1, st)) * (1.0 - ease(SETTLE, SETTLE + 0.9, st));
        (night, light, 1.0 - ease(seen + 0.02, seen + 0.30, st))
    }

    fn radius(&self, b: Vec2) -> f32 {
        (0.228 + 0.40 * self.vast) * b.y * (1.0 - 0.42 * self.far)
    }

    pub fn center(&self, b: Vec2) -> Vec2 {
        let sway = vec2((self.t * 0.6).sin() * 0.006, (self.t * 0.8).cos() * 0.012);
        let near = self.at + vec2(0.075 * self.far, -0.03 * self.far);
        // cuando decide algo se hace a un lado: enfrente quedas tú
        let over = if self.step == Step::Judge {
            vec2(0.685, 0.53)
        } else {
            vec2(0.55, 0.54)
        };
        (near.lerp(over, self.vast) + sway * (1.0 - self.dead)) * b
    }

    pub fn eye(&self, b: Vec2) -> Vec2 {
        self.center(b) + vec2(-0.12, 0.02) * self.radius(b)
    }

    /// En el juicio: ¿la sentencia es que te la quita? Y cuánto dura todo.
    fn takes_it(&self) -> bool {
        self.words.len() == 3
    }

    fn trial_len(&self) -> f32 {
        if self.takes_it() {
            TORN + 2.1
        } else {
            5.4
        }
    }

    /// Mientras le quede cuerpo, su núcleo no se puede tocar.
    pub fn guard_shut(&self) -> bool {
        self.step == Step::Guard && self.guard <= 1
    }

    pub fn bar(&self) -> (&'static str, Option<f32>, String) {
        let life = Some((self.hp / self.max.max(0.1)).clamp(0.0, 1.0));
        match self.step {
            Step::Open => {
                let sub = match self.against {
                    Some(t) if self.shell > 0.5 => {
                        format!("CORAZA CONTRA TU {} · RÓMPELA CON EL PULSO", t.name())
                    }
                    _ if self.stun > 0.0 => "¡AHORA, AL OJO!".to_string(),
                    // de qué página de tu expediente sale lo que está haciendo
                    _ => match self.act {
                        Act::Card => format!("USA UNA PÁGINA: {}", Page::Deck.title()),
                        Act::Lesson => format!("USA UNA PÁGINA: {}", Page::Hurt.title()),
                        Act::Corner => format!("USA UNA PÁGINA: {}", Page::Haunt.title()),
                        Act::Side => format!("USA UNA PÁGINA: {}", Page::Dodge.title()),
                        Act::Stare => format!("USA UNA PÁGINA: {}", Page::Reflex.title()),
                        _ => format!("CÁMARA {} DE 3", self.room + 1),
                    },
                };
                ("EL CORAZÓN DEL PULSO", life, sub)
            }
            Step::Memory => (
                "UN RECUERDO TUYO",
                Some(1.0 - (self.st / MEMORY).clamp(0.0, 1.0)),
                "TODO VA AL REVÉS".to_string(),
            ),
            Step::Duel => match &self.rev {
                Some(r) => r.bar(),
                None => ("TU REVERSO", None, String::new()),
            },
            Step::Last => ("EL ÚLTIMO LATIDO", None, "SUELTA TU PULSO".to_string()),
            Step::Mirror => ("EL ESPEJO", None, String::new()),
            _ => ("EL CORAZÓN DEL PULSO", None, String::new()),
        }
    }

    pub fn targets(&self, v: &mut Vec<Vec2>, b: Vec2) {
        match self.step {
            Step::Open => v.push(self.eye(b)),
            Step::Call => {
                if let Some(c) = &self.called {
                    c.targets(v);
                }
            }
            Step::Duel => {
                if let Some(r) = &self.rev {
                    r.targets(v);
                }
            }
            _ => {}
        }
        // los glóbulos rojos también son blanco, después de él
        if self.step == Step::Open {
            v.extend(self.cells.iter().filter(|c| !c.blue).map(|c| c.pos));
        }
    }

    pub fn touch(&self, p: Vec2, b: Vec2) -> Option<Blow> {
        if self.ripples.iter().any(|r| r.hits(p)) {
            return Some(Blow::Fire);
        }
        if self.cells.iter().any(|c| !c.blue && c.pos.distance(p) < 5.0 + hitbox()) {
            return Some(Blow::Swarm);
        }
        match self.step {
            Step::Open if self.center(b).distance(p) < self.radius(b) * 0.78 + hitbox() => Some(Blow::Crash),
            Step::Call => self.called.as_ref().and_then(|c| c.touch(p, b)),
            Step::Duel => self.rev.as_ref().and_then(|r| r.touch(p)),
            _ => None,
        }
    }

    pub fn lights(&self, v: &mut Vec<Light>, b: Vec2) {
        let k = 1.0 - self.dead;
        if k > 0.05 && self.step != Step::Duel && self.step != Step::Mirror {
            let hot = vec3(1.0, 0.24, 0.32);
            let cold = vec3(0.3, 0.85, 1.0);
            v.push(Light {
                pos: self.eye(b),
                z: 30.0,
                radius: 130.0 + 90.0 * self.beat,
                color: cold.lerp(hot, self.rage),
                intensity: (0.5 + 1.2 * self.beat + 0.5 * self.open) * k,
            });
        }
        for c in self.cells.iter().filter(|c| c.blue) {
            v.push(Light {
                pos: c.pos,
                z: 12.0,
                radius: 34.0,
                color: vec3(0.3, 0.9, 1.0),
                intensity: 0.8,
            });
        }
        if let Some(r) = &self.rev {
            r.lights(v);
        }
        if let Some(c) = &self.called {
            c.lights(v, b, self.beat);
        }
    }

    /// Cómo se ve la cámara: (latido, jefe presente, al revés, silencio).
    pub fn mood(&self) -> Vec4 {
        let back = match self.step {
            Step::Last => ease(0.0, 1.2, self.st),
            _ => 0.0,
        };
        vec4(self.beat, 1.0, back, self.dead)
    }

    /// El recuerdo que se está viendo y por dónde va su borde.
    pub fn memory(&self) -> Option<(Zone, f32)> {
        if let Some(c) = &self.called {
            return c.memory();
        }
        self.memory.map(|z| (z, self.edge))
    }

    /// Riesgo para el piloto automático.
    pub fn risk(&self, p: Vec2, t: f32) -> f32 {
        let mut c = 0.0;
        for r in &self.ripples {
            let mut q = *r;
            q.r += q.v * t;
            let d = p - q.c;
            let gap = (d.length() - q.r).abs();
            if q.hits(p) {
                c += 9.0;
            } else if gap < 60.0 {
                let off = ((d.to_angle() - q.gap + PI).rem_euclid(TAU) - PI).abs();
                c += ((off - q.half * 0.6).max(0.0) * 3.0).min(2.0) * (1.0 - gap / 60.0);
            }
        }
        for x in self.cells.iter().filter(|x| !x.blue) {
            let d = (x.pos + x.vel * t).distance(p);
            c += (1.0 - (d - 7.0) / 14.0).clamp(0.0, 1.0) * 6.0;
        }
        for s in &self.spears {
            if s.t < SPEAR_WARN + 1.2 {
                let d = seg_dist(p, s.from, s.to);
                c += (1.0 - (d - 9.0) / 16.0).clamp(0.0, 1.0) * 7.0;
            }
        }
        if let Some(r) = &self.rev {
            c += r.risk(p, t);
        }
        c
    }

    /// ¿Conviene soltar el Pulso ahora? (para el piloto automático)
    pub fn wants_pulse(&self, p: Vec2, b: Vec2) -> bool {
        match self.step {
            Step::Last => self.st > 2.0,
            Step::Open => self.shell > 0.8 && p.distance(self.center(b)) < 160.0 + self.radius(b) * 0.7,
            Step::Duel => self.rev.as_ref().is_some_and(|r| r.wants_clash(p)),
            _ => false,
        }
    }
}

/// Qué tan rápido va contra quien llega con lo normal, y contra quien trae todo.
const HASTE: (f32, f32) = (0.91, 1.31);
/// Lo que dura un recuerdo.
const MEMORY: f32 = 10.5;
/// Cuánto silencio hay antes de que se deshaga.
const ASH: f32 = 5.6;
/// Segundos de tu propio fuego que aguanta cada cámara.
const ROOM: f32 = 9.5;
/// Y lo menos que dura cada una, por fuerte que pegues: sin ese rato no alcanza a usar contigo
/// todo lo que averiguó.
const ROOM_LEAST: [f32; 3] = [14.0, 17.0, 19.0];

/// El brazo que recuerda cada escenario.
fn zone_arm(z: Zone) -> Module {
    let (tip, side) = match z {
        Zone::Rust => (Part::Layer, Part::Armor),
        Zone::Coral => (Part::Hangar, Part::Mender),
        Zone::Station => (Part::Lance, Part::Turret),
        Zone::Crystal => (Part::Turret, Part::Spike),
        Zone::Corona => (Part::Mortar, Part::Turret),
        Zone::Wild => (Part::Mortar, Part::Lance),
        Zone::Nova => (Part::Lance, Part::Mortar),
        Zone::Hole => (Part::Layer, Part::Lance),
        Zone::Sea => (Part::Spike, Part::Turret),
        Zone::City => (Part::Lance, Part::Hangar),
        Zone::Eden => (Part::Mender, Part::Layer),
        Zone::Heart => (Part::Turret, Part::Turret),
    };
    let mut base = Module::new(Part::Armor, 9.0);
    let mut w = Module::new(tip, 9.0);
    w.children.push({
        let mut s = Module::new(Part::Spike, 4.5);
        s.dist = 1.0;
        s
    });
    base.children.push(w);
    for s in [-1.0f32, 1.0] {
        let mut m = Module::new(side, 6.0);
        m.mount = s * 1.15;
        base.children.push(m);
    }
    base
}

/// Un escudo o un reparador en un cuerpo tan grande lo harían eterno: se vuelven armas.
fn disarm(m: &mut Module) {
    m.part = match m.part {
        Part::Shield => Part::Armor,
        Part::Mender => Part::Turret,
        p => p,
    };
    for c in m.children.iter_mut() {
        disarm(c);
    }
}

fn hits_part(t: Topic) -> Part {
    match t {
        Topic::Lancer | Topic::Beams => Part::Lance,
        Topic::Bomber | Topic::Curtain | Topic::Rocks => Part::Mortar,
        Topic::Sapper | Topic::Walls => Part::Layer,
        Topic::Medic => Part::Mender,
        Topic::Nest | Topic::Drone | Topic::Swarm => Part::Hangar,
        _ => Part::Turret,
    }
}

/// Qué pasa en cada recuerdo: solo lo que cabe entero en unos segundos.
fn remembers(z: Zone) -> &'static [Ev] {
    match z {
        Zone::Rust => &[Ev::RockRain, Ev::Comets],
        Zone::Coral => &[Ev::Jellies, Ev::Spores, Ev::Storm],
        Zone::Station => &[Ev::Lasers],
        Zone::Crystal => &[Ev::Prisms, Ev::Curtain],
        Zone::Corona => &[Ev::Eruption, Ev::Plasma, Ev::Suns],
        Zone::Sea => &[Ev::Flyfish, Ev::Whale],
        Zone::City => &[Ev::Traffic, Ev::Festival],
        Zone::Eden => &[Ev::Geysers, Ev::Butterflies],
        _ => &[Ev::Curtain, Ev::Comets],
    }
}

/// Con qué palabras se llama a una esquina de la pantalla (en fracciones).
pub fn corner_name(c: Vec2) -> String {
    let v = if c.y < 0.35 {
        "ARRIBA"
    } else if c.y > 0.65 {
        "ABAJO"
    } else {
        "AL CENTRO"
    };
    let h = if c.x < 0.34 {
        "A LA IZQUIERDA"
    } else if c.x > 0.66 {
        "A LA DERECHA"
    } else {
        "EN MEDIO"
    };
    format!("{v}, {h}")
}

impl Game {
    // ───────────────────────── nace ─────────────────────────

    pub fn spawn_heart(&mut self) {
        self.run.arms.mark();
        let mut deck: Vec<Upgrade> = Vec::new();
        for u in &self.run.taken {
            if !deck.contains(u)
                && !matches!(
                    u,
                    Upgrade::Magnet | Upgrade::Greed | Upgrade::Hull | Upgrade::Phoenix | Upgrade::Pact(..)
                )
            {
                deck.push(*u);
            }
        }
        for i in (1..deck.len()).rev() {
            deck.swap(i, gen_range(0, i + 1));
        }
        if deck.is_empty() {
            deck.push(Upgrade::Cannon);
        }
        // los lugares que sí se pueden volver a armar en un recuerdo
        let real = |z: &Zone| !matches!(z, Zone::Heart | Zone::Nova | Zone::Hole | Zone::Wild);
        let mut places: Vec<Zone> = self.run.visited.iter().copied().filter(real).collect();
        for z in [Zone::Rust, Zone::Coral, Zone::Crystal] {
            if places.len() < 2 && !places.contains(&z) {
                places.push(z);
            }
        }
        for i in (1..places.len()).rev() {
            places.swap(i, gen_range(0, i + 1));
        }
        self.ebullets.clear();
        self.beams.clear();
        self.banners.clear();
        self.run.mind.voice = None;
        let mut h = Corazon::new(self.dossier(), places, deck);
        if self.run.lap > 0 {
            // ya lo conoces: un latido menos
            h.st = WAKE[1] - 0.25;
        }
        h.plan_calls(&self.run.visited, self.run.lap);
        self.note(&format!("va a llamar a {:?} y {:?}", h.puppets, h.calls));
        self.titan = Some(Box::new(crate::titanes::Titan::Heart(Box::new(h))));
        self.note("nace el corazon");
    }

    /// Lo que midió de ti, en números de esta partida.
    fn dossier(&self) -> Vec<(&'static str, String)> {
        let r = &self.run;
        let s = r.time as u32;
        let mut v = vec![
            ("VUELO", format!("{} MIN {:02} S", s / 60, s % 60)),
            ("DERRIBOS", format!("{}", r.ships)),
        ];
        // las ocho páginas, que para eso las fue llenando
        for p in ALL_PAGES {
            v.push((p.title(), r.datum(p)));
        }
        if r.file.sent + r.file.blind > 0 {
            let (n, m) = (r.file.sent, r.file.blind);
            let ships = if n == 1 {
                "1 NAVE".to_string()
            } else {
                format!("{n} NAVES")
            };
            let blind = if m == 1 {
                "1 SE QUEDÓ A CIEGAS".to_string()
            } else {
                format!("{m} SE QUEDARON A CIEGAS")
            };
            v.push(("TE ESTUDIARON", format!("{ships} · {blind}")));
        }
        match r.fell {
            0 => {}
            1 => v.push(("TE VI CAER", "UNA VEZ, EN OTRA REALIDAD".into())),
            n => v.push(("TE VI CAER", format!("{n} VECES, EN OTRA REALIDAD"))),
        }
        if r.swaps > 0 {
            let n = r.flown.count_ones().max(2) - 1;
            v.push((
                "TUS NAVES",
                if n == 1 {
                    "TRAJISTE UNA DE OTRA REALIDAD".into()
                } else {
                    format!("TRAJISTE {n} DE OTRAS REALIDADES")
                },
            ));
        }
        if r.dark != Dark::Falling {
            let n = r.abuse.round() as u32;
            v.push((
                "PODER CÓSMICO",
                match n {
                    0 => "NO LO USASTE".into(),
                    1 => "UN SEGUNDO".into(),
                    _ => format!("{n} SEGUNDOS"),
                },
            ));
        }
        if r.mind.fooled > 0 {
            v.push(("ME ENGAÑASTE", format!("{} VECES", r.mind.fooled)));
        }
        v
    }

    /// Arma el cuerpo del Corazón con lo que pasó en esta vuelta.
    fn raise_guard(&mut self, eye: Vec2) {
        const R: f32 = 14.0;
        let mut root = Module::new(Part::Core, R);
        let mut arms: Vec<Module> = self.run.visited.iter().map(|z| zone_arm(*z)).collect();
        if let Some(g) = self.run.lin.champion() {
            let a = trophy(g, 6);
            arms.insert(arms.len() / 2, a.mirrored());
            arms.insert(0, a);
        }
        if let Some(t) = self.run.mind.worst() {
            let mut m = Module::new(Part::Armor, 6.0);
            let p = hits_part(t);
            for s in [-0.6f32, 0.6] {
                let mut w = Module::new(p, 6.0);
                w.mount = s;
                m.children.push(w);
            }
            arms.push(m);
        }
        let n = arms.len().max(1) as f32;
        for (i, mut a) in arms.into_iter().enumerate() {
            disarm(&mut a);
            a.base = 0.0;
            a.mount = i as f32 * TAU / n;
            fit_arm(&mut a, R);
            root.children.push(a);
        }
        let hard = self.run.toughness();
        // el cuerpo es solo la puerta: aguanta menos que lo que hay detrás
        scale_hp(&mut root, 1.15 * hard);
        root.hp = (62.0 + 14.0 * self.run.tier()) * hard;
        root.max_hp = root.hp;
        root.settle(0, &mut 0, 0.05);
        let theme = Theme {
            ramp: Ramp::Red,
            hull: pal(31),
            accent: pal(26),
        };
        let plan = root.clone();
        root.scatter();
        let mut s = Ship::new(root, Class::Common, theme, eye);
        s.spawn = 0.0;
        s.docking = true;
        s.boss = Some("EL CORAZÓN DEL PULSO".into());
        s.spin = 0.16;
        // mientras no pierda medio cuerpo, repone piezas
        s.plan = Some(Box::new(plan));
        self.foes.push(Foe::new(s, Path::Final, Role::Final));
        self.run.mind.say("ESTOY HECHO DE TODO LO QUE CRUZASTE.");
        self.snd(Sfx::Grow);
        self.ring_fx(eye, 120.0, 0.7, Ramp::Red);
    }

    // ───────────────────────── vive ─────────────────────────

    pub fn update_heart(&mut self, h: &mut Corazon, dt: f32) {
        if DEBUG && h.step == Step::File && std::env::var("PULSO_LATIDO").is_ok() {
            // para probar solo el final
            self.start_last(h);
        }
        let b = self.bounds;
        if matches!(h.step, Step::Guard | Step::Open | Step::Duel)
            && self.run.dark == Dark::Yours
            && too_much(self.run.abuse)
            && self.alive
        {
            // se te fue la mano aquí mismo, en su cara
            self.start_trial(h);
        }
        // si nadie te toca, él también se apura
        let dt = if matches!(h.step, Step::Open | Step::Duel) {
            dt * (HASTE.0 + (HASTE.1 - HASTE.0) * self.run.might() + 0.24 * self.run.swagger())
        } else {
            dt
        };
        h.t += dt;
        h.st += dt;
        h.hit -= dt;
        self.heart_beats(h, dt);
        let eye = h.eye(b);
        let to = dir_or(self.player - eye, Vec2::NEG_X);
        h.look += (to - h.look) * (1.0 - (-5.0 * dt).exp());
        match h.step {
            Step::Wake => self.heart_wakes(h, dt),
            Step::File => {
                self.cam.goal = 1.5;
                self.cam.rate = 1.0;
                // mientras lee, nadie más habla ni dispara
                self.beams.clear();
                self.strikes.clear();
                self.run.mind.reads.clear();
                h.dead = 0.55 * (1.0 - ease(0.0, 5.0, h.st));
                let row = |t: f32| ((t - 0.9) / ROW).floor();
                if row(h.st) > row(h.st - dt) && row(h.st) >= 0.0 && (row(h.st) as usize) < h.file.len() {
                    self.snd(Sfx::Read);
                }
                if h.st > 0.9 + ROW * h.file.len() as f32 + 1.9 {
                    h.dead = 0.0;
                    h.go(Step::Guard);
                    if self.on_trial() {
                        self.start_trial(h);
                    } else {
                        self.heart_weighs(h);
                    }
                }
            }
            Step::Weigh => {
                h.open += (0.9 - h.open) * (1.0 - (-4.0 * dt).exp());
                h.far += (0.55 - h.far) * (1.0 - (-2.0 * dt).exp());
                if self.balanza.scene.is_none() {
                    h.go(Step::Guard);
                    self.raise_guard(eye);
                }
            }
            Step::Call => self.update_called(h, dt),
            Step::Judge => self.heart_judges(h, dt),
            Step::Guard => self.heart_guard(h, dt),
            Step::Open => self.heart_open(h, dt),
            Step::Memory => self.heart_memory(h, dt),
            Step::Still => {
                h.open += (0.0 - h.open) * (1.0 - (-4.0 * dt).exp());
                h.dead = ease(0.4, 1.8, h.st) * 0.85;
                if h.st > 3.2 {
                    h.go(Step::Mirror);
                    self.start_mirror(h);
                }
            }
            Step::Mirror => self.update_mirror(h, dt),
            Step::Duel => {
                // se hace a un lado... y lo llena todo por detrás, mirando
                let k = 1.0 - (-1.3 * dt).exp();
                h.far += (0.0 - h.far) * k;
                h.vast += (1.0 - h.vast) * k;
                h.dead += (0.10 - h.dead) * (1.0 - (-0.8 * dt).exp());
                h.open += (0.62 - h.open) * (1.0 - (-0.7 * dt).exp());
                // si tu reverso queda aturdido, al ojo se le va el color
                let calm = h.rev.as_ref().is_some_and(|r| r.dazed());
                h.rage += (if calm { 0.0 } else { 1.0 } - h.rage) * (1.0 - (-3.0 * dt).exp());
                self.update_reverso(h, dt);
            }
            Step::Last => self.heart_last(h, dt),
            Step::Hush => {
                h.dead = ease(0.0, 1.4, h.st);
                h.open += (0.75 - h.open) * (1.0 - (-2.0 * dt).exp());
                self.cam.goal = 1.7;
                self.cam.rate = 0.35;
                self.ebullets.clear();
                // se deshace en ceniza, de abajo hacia arriba
                if h.st > ASH && h.st < ASH + 1.7 {
                    let (c, r) = (h.center(b), h.radius(b));
                    let y = c.y + r * (1.2 - 2.4 * (h.st - ASH) / 1.7);
                    for _ in 0..3 {
                        let q = vec2(c.x + r * gen_range(-0.9, 0.9), y + gen_range(-9.0, 9.0));
                        self.parts.spark(
                            q,
                            vec2(gen_range(-60.0, 10.0), gen_range(-70.0, -14.0)),
                            gen_range(0.7, 1.6),
                            0.6,
                            [Ramp::Steel, Ramp::Cyan][gen_range(0, 4) / 3],
                            1,
                            false,
                        );
                    }
                }
                if h.st > ASH + 2.3 {
                    h.go(Step::Gone);
                }
            }
            Step::Gone => {}
        }
        // ── lo que ya anda suelto ──
        let span = b.length() * 1.05;
        for r in h.ripples.iter_mut() {
            r.r += r.v * dt;
        }
        h.ripples.retain(|r| r.r < span);
        self.move_cells(h, dt);
        self.move_spears(h, dt);
    }

    // ───────────────────────── decide ─────────────────────────

    /// ¿Hay algo que decidir? Si le sacaste la nave; y si ya te la dejó una vez, solo si volviste a
    /// abrir su agujero.
    fn on_trial(&self) -> bool {
        self.run.dark == Dark::Yours && self.alive && (self.run.spared == 0 || self.run.abuse >= 1.0)
    }

    fn start_trial(&mut self, h: &mut Corazon) {
        let n = self.run.abuse.round() as u32;
        let guilty = too_much(self.run.abuse);
        let again = h.judged;
        h.judged = true;
        h.after = (h.step, h.st, h.vast);
        h.words = if guilty {
            vec![
                (
                    0.6,
                    if again {
                        "TE LO ADVERTÍ.".into()
                    } else {
                        "FUE SUFICIENTE.".into()
                    },
                ),
                (2.0, "VEREMOS SI ERES TAN BUENO...".into()),
                // aquí se la arranca
                (BLOW, "SIN PODERES CÓSMICOS.".into()),
            ]
        } else {
            vec![
                (
                    0.7,
                    match n {
                        0 => "NUNCA USASTE SU PODER.".to_string(),
                        1 => "UN SEGUNDO DE PODER CÓSMICO.".to_string(),
                        _ => format!("{n} SEGUNDOS DE PODER CÓSMICO."),
                    },
                ),
                (
                    3.2,
                    if self.run.spared == 0 {
                        "SUPISTE PARAR. QUÉDATELA."
                    } else {
                        "SIGUES SABIENDO PARAR."
                    }
                    .into(),
                ),
            ]
        };
        self.run.spared += !guilty as u32;
        h.go(Step::Judge);
        self.banners.clear();
        self.run.mind.voice = None;
        self.note(&format!("juicio: {n} s, culpable={guilty}"));
    }

    /// Todo se detiene, el ojo se te pone enfrente y decide.
    fn heart_judges(&mut self, h: &mut Corazon, dt: f32) {
        let b = self.bounds;
        let st = h.st;
        let mark = |s: f32| st >= s && st - dt < s;
        let guilty = h.takes_it();
        let end = h.trial_len();
        self.held = self.held.max(0.12);
        self.invuln = self.invuln.max(0.5);
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.run.mind.reads.clear();
        for f in self.foes.iter_mut() {
            f.fire = f.fire.max(0.8);
            f.ship.vel = Vec2::ZERO;
        }
        if mark(0.05) {
            self.snd(Sfx::Beat);
            self.snd(Sfx::Boom2);
            self.push_wave(h.eye(b), 2.2, 420.0);
        }
        // se acerca hasta llenarlo todo, y al final se va a su lugar
        let k = ease(0.0, 0.9, st) * (1.0 - ease(end - 0.8, end, st));
        // te sostiene enfrente de él, para verte bien
        let spot = vec2(0.165, 0.53) * b;
        self.player += (spot - self.player) * (1.0 - (-3.4 * dt).exp()) * k;
        self.flota.big = k;
        h.vast = h.after.2 + (1.0 - h.after.2) * k;
        h.open += (0.95 - h.open) * (1.0 - (-5.0 * dt).exp());
        h.dead = 0.35 * k;
        h.rage += (guilty as u8 as f32 - h.rage) * (1.0 - (-3.0 * dt).exp());
        let eye = h.eye(b);
        if !guilty {
            if mark(3.2) {
                self.snd(Sfx::Star);
                self.ring_fx(self.player, 110.0, 0.7, Ramp::Gold);
                self.parts.burst(self.player, Ramp::Gold, 40, 140.0, 0.8);
            }
        } else {
            if mark(BLOW) {
                self.snd(Sfx::Boom3);
                self.shake = self.shake.max(16.0);
                self.flash = self.flash.max(0.45);
                self.push_wave(eye, 4.6, 460.0);
                self.fx.slam();
            }
            if mark(BLOW + 0.4) {
                self.snd(Sfx::Collapse);
            }
            if st > BLOW + 0.4 && st < TORN {
                // le arranca lo oscuro a tu nave, y se lo traga
                let u = ease(BLOW + 0.4, TORN - 0.1, st);
                self.flota.torn = Some(u);
                self.shake = self.shake.max(3.0 + 5.0 * u);
                self.fx.glitch = self.fx.glitch.max(0.4);
                let p = self.player;
                let from = [Some(p), self.flota.pit.as_ref().map(|k| k.pos)];
                for q in from.into_iter().flatten() {
                    for _ in 0..4 {
                        let q = q + rand_dir() * gen_range(0.0, 11.0);
                        let v = (eye - q) * gen_range(1.1, 1.9);
                        let ramp = [Ramp::Fire, Ramp::Magenta, Ramp::Red][gen_range(0, 3)];
                        self.parts
                            .spark(q, v, 0.62, 0.0, ramp, 1 + (gen_range(0, 4) == 0) as u8, true);
                    }
                }
                // su agujero negro vuelve a su pupila
                if let Some(k) = &mut self.flota.pit {
                    k.pos = k.pos.lerp(eye, 1.0 - (-(1.0 + 7.0 * u) * dt).exp());
                    if k.pos.distance(eye) < 16.0 || u > 0.92 {
                        self.flota.pit = None;
                        self.snd(Sfx::Dive);
                        self.push_wave(eye, 3.0, 380.0);
                    }
                }
            }
            if mark(TORN) {
                self.strip_powers();
                if let Some(r) = h.rev.as_mut().filter(|_| self.mate_soul().is_none()) {
                    r.steal();
                }
            }
        }
        if st > end {
            let (step, at, vast) = h.after;
            h.go(step);
            h.st = at;
            h.vast = vast;
            h.dead = 0.0;
            h.words.clear();
            self.flota.big = 0.0;
            self.invuln = self.invuln.max(2.5);
            if step == Step::Guard && at <= 0.0 {
                self.heart_weighs(h);
            }
        }
    }

    /// Antes de empezar: si traes de más, lo nivela.
    fn heart_weighs(&mut self, h: &mut Corazon) {
        if self.level_field() {
            h.go(Step::Weigh);
        } else {
            h.go(Step::Guard);
            self.raise_guard(h.eye(self.bounds));
        }
    }

    /// La mirada que te sostiene mientras decide.
    fn draw_trial(&self, h: &Corazon) {
        let b = self.bounds;
        let t = self.time;
        let (eye, p) = (h.eye(b), self.player);
        let guilty = h.takes_it();
        let end = h.trial_len();
        let k = ease(0.8, 1.5, h.st) * (1.0 - ease(end - 0.9, end - 0.2, h.st));
        if k <= 0.0 {
            return;
        }
        let d = dir_or(p - eye, Vec2::NEG_X);
        let n = vec2(-d.y, d.x);
        let hold = if guilty {
            ease(BLOW, BLOW + 0.4, h.st) * (1.0 - ease(TORN, TORN + 0.4, h.st))
        } else {
            0.0
        };
        let c = if guilty { pal(26) } else { pal(10) };
        for i in 0..3 {
            let w = (26.0 - 8.0 * i as f32) * (0.7 + 0.3 * hold) + 1.5 * (t * 17.0 + i as f32).sin();
            draw_triangle(eye, p + n * w, p - n * w, alpha(c, (0.07 + 0.07 * hold) * k));
        }
        ring(p, 31.0 + 1.5 * (t * 7.0).sin(), alpha(c, 0.8 * k));
        for i in 0..4 {
            let a = t * 0.9 + i as f32 * PI * 0.5;
            let q = p + Vec2::from_angle(a) * 36.0;
            line(q, q + Vec2::from_angle(a) * 6.0, 1.0, alpha(c, k));
        }
        if hold > 0.0 {
            // hilos de luz que se lleva
            for i in 0..7 {
                let s = (i as f32 - 3.0) * 4.0;
                let wob = 5.0 * (t * 23.0 + i as f32 * 1.7).sin();
                let m = p.lerp(eye, 0.5) + n * (s * 1.6 + wob);
                line(p + n * s, m, 1.0, alpha(pal(29), 0.8 * hold));
                line(m, eye + n * s * 0.4, 1.0, alpha(pal(29), 0.8 * hold));
            }
        }
    }

    /// Late tres veces en lo oscuro, cada vez más cerca. A la tercera te tiene enfrente; luego se va
    /// a su lugar y se conecta.
    fn heart_wakes(&mut self, h: &mut Corazon, dt: f32) {
        let b = self.bounds;
        let st = h.st;
        let mark = |s: f32| st >= s && st - dt < s;
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.run.mind.reads.clear();
        let back = ease(SETTLE, SETTLE + 1.2, st);
        let size = match st {
            s if s < WAKE[1] - 0.05 => 0.06,
            s if s < WAKE[2] - 0.05 => 0.46,
            // y todavía se acerca un poco más
            s => 1.0 + 0.10 * ease(WAKE[2], SETTLE, s),
        };
        h.vast = size * (1.0 - back);
        h.at = vec2(0.5, 0.5).lerp(HOME, back);
        h.open = ease(WAKE[2] + 0.05, WAKE[2] + 0.45, st) * (1.0 - ease(SETTLE + 0.3, SETTLE + 1.2, st));
        // de tan cerca encandila: se le baja un poco la luz
        h.dead = 0.15 * (1.0 - back) + 0.55 * ease(WOKE - 0.5, WOKE, st);
        for (n, at) in WAKE.into_iter().enumerate() {
            if !mark(at) {
                continue;
            }
            h.beat = 1.0;
            let c = h.eye(b);
            self.snd(Sfx::Beat);
            self.snd(if n < 2 { Sfx::Boom2 } else { Sfx::Boom3 });
            self.push_wave(c, 1.2 + 1.2 * n as f32, 420.0);
            self.shake = self.shake.max(6.0 + 5.0 * n as f32);
            if n == 2 {
                self.present_boss();
                self.shake = 19.0;
                self.slowmo = self.slowmo.max(0.5);
                self.flash = self.flash.max(0.25);
                self.parts.burst(c, Ramp::Red, 110, 380.0, 1.1);
                for (k, r) in [Ramp::Red, Ramp::Magenta].into_iter().enumerate() {
                    self.ring_fx(c, 300.0 + 120.0 * k as f32, 0.9, r);
                }
                self.snd(Sfx::Collapse);
                self.snd(Sfx::Nova);
            }
        }
        if mark(SETTLE) {
            self.cam.goal = 1.5;
            self.cam.rate = 1.0;
            self.snd(Sfx::Whoosh);
        }
        for (n, q) in [(0.80f32, 0.0f32), (0.94, 0.10), (1.0, 0.62), (0.99, 0.90)]
            .into_iter()
            .enumerate()
        {
            if mark(SETTLE + 0.55 + 0.22 * n as f32) {
                // una arteria menos por conectar
                let q = vec2(q.0, q.1) * b;
                let way = dir_or(h.center(b) - q, Vec2::NEG_X);
                for _ in 0..26 {
                    let d = rot(way, gen_range(-0.8, 0.8));
                    self.parts.spark(
                        q + rand_dir() * 6.0,
                        d * gen_range(40.0, 210.0),
                        gen_range(0.4, 0.9),
                        1.6,
                        [Ramp::Steel, Ramp::Red][gen_range(0, 3) / 2],
                        2,
                        false,
                    );
                }
                h.beat = h.beat.max(0.5);
                self.shake = self.shake.max(5.0 + n as f32);
                self.snd(Sfx::Dock);
                self.snd(Sfx::Boom2);
            }
        }
        if st > WOKE {
            (h.at, h.vast, h.open) = (HOME, 0.0, 0.0);
            h.go(Step::File);
        }
    }

    fn heart_beats(&mut self, h: &mut Corazon, dt: f32) {
        h.beat *= (-5.5 * dt).exp();
        let every = match h.step {
            Step::File => 1.5 - 0.10 * h.st.min(8.0),
            Step::Judge => 1.25,
            Step::Guard => 1.0,
            Step::Open if h.stun > 0.0 => 0.36,
            Step::Open => 0.92 - 0.15 * h.room as f32,
            Step::Memory => 1.3,
            Step::Weigh => 1.2,
            Step::Call => 0.95,
            Step::Duel => 0.8,
            Step::Last => 1.7,
            _ => f32::MAX,
        };
        h.next = h.next.min(every) - dt;
        if h.next <= 0.0 && every < 90.0 {
            h.next = every;
            h.beat = 1.0;
            if h.step != Step::Duel {
                self.snd(Sfx::Beat);
            }
        }
    }

    // ───────────────────────── su cuerpo ─────────────────────────

    fn heart_guard(&mut self, h: &mut Corazon, dt: f32) {
        let body = self
            .final_foe()
            .map(|f| (f.ship.pos, f.ship.stats.count, f.ship.max_count, f.ship.docking));
        let Some((pos, count, max, docking)) = body else {
            if h.st > 1.0 {
                self.heart_opens(h);
            }
            return;
        };
        if docking {
            // piezas que llegan de toda la pantalla
            if gen_range(0.0, 1.0) < dt * 26.0 {
                let a = Vec2::from_angle(gen_range(0.0, TAU)) * gen_range(90.0, 180.0);
                self.parts.spark(pos + a, -a * 1.5, 0.6, 0.0, Ramp::Red, 1, true);
            }
            return;
        }
        h.guard = h.guard.max(1);
        let tough = self.final_foe().map_or(0.0, |f| f.ship.root.max_hp);
        let tired = h.st > 26.0;
        if h.guard == 1 && ((count as usize) * 100 < max * 62 || self.forge.strain > tough * 0.8 || tired) {
            h.guard = 2;
            self.note("corazon juega tus cartas");
            h.play_t = 2.2;
            if let Some(f) = self.foes.iter_mut().find(|f| f.role == Role::Final) {
                f.ship.plan = None;
            }
            self.shake = self.shake.max(7.0);
            self.push_wave(pos, 2.5, 380.0);
            self.run.mind.say("MIRÉ TUS CARTAS. AHORA JUEGO YO.");
        }
        if h.guard == 2 {
            // un cuerpo prestado no aguanta para siempre: se le va desarmando
            let worn = ((h.st - 42.0) / 26.0).clamp(0.0, 1.0);
            if worn > 0.0 {
                if let Some(f) = self.foes.iter_mut().find(|f| f.role == Role::Final) {
                    let left = &mut f.ship.root;
                    left.hp = (left.hp - left.max_hp * worn * dt / 16.0).max(1.0);
                }
            }
            h.play_t -= dt;
            if h.play_t <= 0.0 {
                h.play_t = if count as usize * 3 < max { 3.0 } else { 3.9 };
                self.play_card(h, pos);
            }
            self.heart_bursts(h, pos, dt);
        }
    }

    /// El cuerpo cayó. Era lo de menos.
    pub fn body_falls(&mut self, pos: Vec2) {
        self.note("cae el cuerpo");
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.boom(pos, 16.0, Ramp::Red);
        self.add_score(12000, pos, true);
        self.slowmo = self.slowmo.max(0.9);
        self.push_wave(pos, 3.5, 400.0);
        self.drop_pickup(pos, if self.hull <= 2 { Boost::Repair } else { Boost::random() });
        self.run.mind.say("EL CUERPO ERA LO DE MENOS.");
    }

    fn heart_opens(&mut self, h: &mut Corazon) {
        h.go(Step::Open);
        self.new_room(h, 0);
        let eye = h.eye(self.bounds);
        self.banner("EL CORAZÓN SE ABRE", "TIENE TRES CÁMARAS", Ramp::Red);
        self.push_wave(eye, 3.0, 420.0);
        self.fx.phase(eye);
        self.shake = self.shake.max(9.0);
        self.snd(Sfx::Slam);
    }

    pub fn new_room(&mut self, h: &mut Corazon, room: usize) {
        h.room = room;
        h.room_t = 0.0;
        h.gate = 0.1;
        h.max = ROOM * self.run.arms.rate();
        h.hp = h.max;
        h.took = [0.0; TOOLS];
        h.act = Act::Rest;
        h.act_t = 0.0;
        h.plan.clear();
        self.note(&format!("cámara {} vida {:.0}", room + 1, h.max));
    }

    // ───────────────────────── abierto ─────────────────────────

    fn heart_open(&mut self, h: &mut Corazon, dt: f32) {
        let b = self.bounds;
        let eye = h.eye(b);
        h.room_t += dt;
        h.gate = (h.gate + dt / ROOM_LEAST[h.room.min(2)]).min(0.14);
        h.far += (0.0 - h.far) * (1.0 - (-3.0 * dt).exp());
        h.dead += (0.0 - h.dead) * (1.0 - (-3.0 * dt).exp());
        h.stun -= dt;
        let dazed = h.stun > 0.0;
        let goal = if dazed {
            1.0
        } else if h.shell > 0.5 {
            0.42
        } else {
            0.80
        };
        h.open += (goal - h.open) * (1.0 - (-5.0 * dt).exp());
        h.rage += (if dazed { 0.0 } else { 1.0 } - h.rage) * (1.0 - (-3.0 * dt).exp());
        if self.update_favor(h, dt) {
            // alguien que soltaste se está cobrando
            h.breathe();
            return;
        }
        self.heart_adapts(h, dt);
        if h.hp <= 0.0 {
            self.room_breaks(h);
            return;
        }
        if h.calls.first().is_some_and(|c| c.0 == h.room) && h.hp <= h.floor() + 0.01 && h.stun <= 0.0 {
            let (_, _, who) = h.calls.remove(0);
            self.call_boss(h, who);
            return;
        }
        self.heart_bursts(h, eye, dt);
        if dazed {
            h.gaze = None;
            h.act = Act::Rest;
            h.act_t = 0.0;
            if gen_range(0.0, 1.0) < dt * 30.0 {
                self.parts.spark(
                    eye + rand_dir() * 20.0,
                    rand_dir() * 90.0,
                    0.5,
                    1.0,
                    Ramp::Cyan,
                    1,
                    true,
                );
            }
            return;
        }
        h.act_t += dt;
        if self.heart_act(h, dt) {
            h.act_t = 0.0;
            if h.act != Act::Rest {
                h.act = Act::Rest;
                return;
            }
            if h.plan.is_empty() {
                // cada cámara tiene su repertorio; el orden siempre cambia
                let mut v = match h.room {
                    0 => vec![Act::Beat, Act::Card, Act::Corner],
                    1 => vec![Act::Beat, Act::Stare, Act::Lesson, Act::Side, Act::Card],
                    _ => vec![Act::Beat, Act::Stare, Act::Corner, Act::Lesson, Act::Side, Act::Card],
                };
                for i in (1..v.len()).rev() {
                    v.swap(i, gen_range(0, i + 1));
                }
                v.insert(1, Act::Blood);
                h.plan = v;
            }
            h.act = h.plan.pop().unwrap_or(Act::Beat);
            self.note(&format!("corazon {:?}", h.act));
        }
    }

    /// Un cuadro de lo que esté haciendo. Devuelve si ya terminó.
    fn heart_act(&mut self, h: &mut Corazon, dt: f32) -> bool {
        let b = self.bounds;
        let bs = self.bspeed();
        let c = h.center(b);
        let r = h.radius(b);
        let eye = h.eye(b);
        let p = self.player;
        let at = h.act_t;
        let mark = |x: f32| at >= x && at - dt < x;
        match h.act {
            Act::Rest => at > 0.75 - 0.18 * h.room as f32,
            Act::Beat => {
                let n = 1 + h.room;
                if mark(0.02) {
                    self.snd(Sfx::Charge);
                }
                for k in 0..=n {
                    if mark(0.65 + 1.15 * k as f32) {
                        // la puerta se corre de una onda a la otra, siempre alcanzable
                        let gap = match h.ripples.last() {
                            Some(q) if k > 0 => q.gap + if k % 2 == 0 { 0.27 } else { -0.27 },
                            _ => (p - c).to_angle() + [0.26, -0.26][gen_range(0, 2)],
                        };
                        // nunca apunta fuera de la pantalla
                        let lim = 0.46;
                        let off = ((gap - PI + PI).rem_euclid(TAU) - PI).clamp(-lim, lim);
                        h.ripples.push(Ripple {
                            c,
                            r: r * 0.7,
                            v: 138.0 * bs.powf(0.6),
                            gap: PI + off,
                            half: 0.17,
                            hue: 3.0,
                        });
                        h.beat = 1.0;
                        self.snd(Sfx::Beat);
                        self.shake = self.shake.max(5.0);
                        self.push_wave(c, 1.8, 300.0);
                    }
                }
                at > 0.65 + 1.15 * n as f32 + 0.9
            }
            Act::Stare => {
                let want = (p - eye).to_angle();
                if mark(0.02) {
                    let s = [0.42, -0.42][gen_range(0, 2)];
                    h.gaze = Some((want + s, 0.0));
                    self.snd(Sfx::LanceWarn);
                }
                if let Some((a, t)) = &mut h.gaze {
                    *t += dt;
                    let burn = *t > GAZE;
                    let off = (want - *a + PI).rem_euclid(TAU) - PI;
                    let v = if burn { 0.29 + 0.03 * h.room as f32 } else { 0.10 };
                    *a += off.clamp(-v * dt, v * dt);
                    let d = Vec2::from_angle(*a);
                    if burn {
                        self.hazards.push(Hazard {
                            a: eye + d * r * 0.4,
                            b: eye + d * 1200.0,
                            r: 10.0,
                            trap: Trap::Laser,
                            blow: Blow::Beam,
                            dmg: 1.2,
                        });
                        self.shake = self.shake.max(3.0);
                    }
                }
                if mark(GAZE + 0.02) {
                    self.snd(Sfx::Flood);
                    self.flash = self.flash.max(0.2);
                }
                let done = at > GAZE + 2.5;
                if done {
                    h.gaze = None;
                }
                done
            }
            Act::Card => {
                if mark(0.05) {
                    self.play_card(h, eye);
                }
                at > 3.0
            }
            Act::Lesson => {
                if mark(0.05) {
                    let worst = self.run.weak.worst();
                    // los muros aquí adentro no caben
                    let w = match worst {
                        Some(Blow::Wall) | None => Blow::Beam,
                        Some(x) => x,
                    };
                    self.run.weak.turn += 1;
                    self.teach(w);
                    if let Some(x) = worst.filter(|_| h.told < 5 && self.run.mind.voice.is_none()) {
                        h.told += 1;
                        let n = self.run.weak.hits[x as usize];
                        self.run.mind.say(format!(
                            "ESTO YA TE DOLIÓ {n} {}.",
                            if n == 1 { "VEZ" } else { "VECES" }
                        ));
                    }
                }
                at > 3.4
            }
            Act::Corner => {
                let (cell, share) = self.run.mind.haunt();
                for (k, t) in [0.05, 0.55, 1.05].into_iter().enumerate() {
                    if mark(t) && k < 2 + h.room.min(1) {
                        let to = match k {
                            0 if share > 0.08 => cell * b,
                            1 => p,
                            _ => self.run.mind.foresee(1.0).unwrap_or(p),
                        };
                        let up = (k % 2 == 0) == (to.y > b.y * 0.5);
                        let from = vec2(to.x + gen_range(30.0, 110.0), if up { -14.0 } else { b.y + 14.0 });
                        let to = to + dir_or(to - from, Vec2::Y) * 34.0;
                        h.spears.push(Spear { from, to, t: 0.0 });
                        self.snd(Sfx::LanceWarn);
                    }
                }
                if mark(0.1) && share > 0.12 && h.told < 5 && self.run.mind.voice.is_none() {
                    h.told += 1;
                    self.run.mind.say("SIEMPRE VUELVES AQUÍ.");
                }
                at > 3.1
            }
            Act::Side => {
                if mark(0.05) {
                    let down = self.run.mind.lean().map_or(gen_range(0, 2) == 0, |l| l.0);
                    let s = if down { -1.0 } else { 1.0 };
                    let y0 = if down { b.y - 6.0 } else { 6.0 };
                    for k in 0..4 {
                        self.beams.push(Beam {
                            a: vec2(-10.0, y0 + s * 15.0 * k as f32),
                            b: vec2(c.x - r * 0.62, y0 + s * 15.0 * k as f32),
                            warn: 1.15 + 0.10 * k as f32,
                            life: 2.5,
                            width: 3.0,
                            ramp: Ramp::Red,
                            vel: vec2(0.0, s * b.y * 0.135),
                            gene: 0,
                        });
                    }
                    self.snd(Sfx::LanceWarn);
                    if self.run.mind.lean().is_some() && h.told < 5 && self.run.mind.voice.is_none() {
                        h.told += 1;
                        self.run
                            .mind
                            .say(if down { "POR ABAJO YA NO." } else { "POR ARRIBA YA NO." });
                    }
                }
                if mark(1.9) {
                    self.led_shot(eye, 105.0 * bs, ShotKind::Orb);
                    self.shot_ring(eye, 12, 58.0, ShotKind::Dot);
                }
                at > 3.8
            }
            Act::Blood => {
                let gap = 0.20 - 0.03 * h.room as f32;
                if at > 0.4 && at < 2.8 && (at / gap).floor() > ((at - dt) / gap).floor() {
                    let n = (at / gap) as i32;
                    let blue = n % 4 == 1;
                    let y = gen_range(-0.42, 0.42) * b.y;
                    h.cells.push(Cell {
                        pos: c + vec2(-r * 0.75, y * 0.35),
                        vel: vec2(-gen_range(72.0, 118.0) * bs.powf(0.5), y * 0.42),
                        blue,
                        hp: 0.30 * self.run.arms.rate(),
                        t: gen_range(0.0, 6.0),
                        hit: 0.0,
                    });
                }
                if mark(0.42) {
                    self.snd(Sfx::Split);
                    if h.told == 0 {
                        h.told = 1;
                        self.tip = Some((
                            "GLÓBULOS".into(),
                            "LOS ROJOS PEGAN · LOS AZULES CARGAN TU PULSO".into(),
                            6.0,
                        ));
                    }
                }
                at > 3.4
            }
        }
    }

    /// Mira con qué le pegas. Si abusas de un arma, se cubre contra esa.
    fn heart_adapts(&mut self, h: &mut Corazon, dt: f32) {
        let b = self.bounds;
        if h.shell > 0.0 && h.against.is_some() {
            h.shell = (h.shell + dt * 1.6).min(1.0);
            h.shell_t += dt;
            // con coraza siempre manda sangre azul: que tengas con qué romperla
            if (h.shell_t / 1.9).floor() > ((h.shell_t - dt) / 1.9).floor() {
                let c = h.center(b);
                h.cells.push(Cell {
                    pos: c - vec2(h.radius(b) * 0.7, 0.0),
                    vel: vec2(-96.0, gen_range(-44.0, 44.0)),
                    blue: true,
                    hp: 1.0,
                    t: 0.0,
                    hit: 0.0,
                });
            }
            if h.shell_t > 8.5 {
                // no la rompiste: se le cae sola, sin premio
                h.against = None;
                self.snd(Sfx::Fading);
            }
            return;
        }
        h.shell = (h.shell - dt * 2.2).max(0.0);
        let all: f32 = h.took.iter().sum();
        if h.stun > 0.0 || h.room_t < 4.0 || all < h.max * 0.30 {
            return;
        }
        let best = crate::armas::ALL_TOOLS
            .into_iter()
            .filter(|t| *t != Tool::Power)
            .max_by(|x, y| h.took[*x as usize].total_cmp(&h.took[*y as usize]));
        let used = best.map_or(0.0, |t| h.took[t as usize]);
        h.took = [0.0; TOOLS];
        let Some(t) = best.filter(|_| used > all * 0.5) else {
            return;
        };
        h.against = Some(t);
        h.shell = 0.01;
        h.shell_t = 0.0;
        let eye = h.eye(b);
        self.ring_fx(eye, 170.0, 0.6, Ramp::Red);
        self.snd(Sfx::Dock);
        self.run.mind.say(match t {
            Tool::Cannon => "TU CAÑÓN YA ME LO APRENDÍ.",
            Tool::Missile => "TUS MISILES YA ME LOS APRENDÍ.",
            Tool::Laser => "TU LÁSER YA ME LO APRENDÍ.",
            Tool::Bolt => "TUS RAYOS YA ME LOS APRENDÍ.",
            _ => "TUS ESCOLTAS YA ME LAS APRENDÍ.",
        });
        self.note(&format!("coraza contra {t:?}"));
    }

    fn room_breaks(&mut self, h: &mut Corazon) {
        let b = self.bounds;
        let eye = h.eye(b);
        h.gaze = None;
        h.against = None;
        h.shell = 0.0;
        h.ripples.clear();
        h.cells.clear();
        h.spears.clear();
        h.burst = (0, 0.0);
        h.rings = (0, 0.0);
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.globs.clear();
        self.boom(eye, 14.0, Ramp::Red);
        self.parts.burst(eye, Ramp::Red, 70, 220.0, 0.9);
        self.push_wave(eye, 3.4, 420.0);
        self.fx.phase(eye);
        self.shake = self.shake.max(11.0);
        self.slowmo = self.slowmo.max(0.6);
        self.snd(Sfx::Collapse);
        self.add_score(6000, eye, true);
        self.spawn_gems(eye - vec2(60.0, 0.0), 16);
        if let Some(who) = h.puppets.pop().filter(|_| h.room < 2) {
            self.call_boss(h, who);
        } else if h.room < 2 {
            h.memory = h.places.pop();
            h.edge = 1.04;
            h.go(Step::Memory);
            let z = h.memory.unwrap_or(Zone::Rust);
            self.run
                .mind
                .say(["¿TE ACUERDAS DE AQUÍ?", "ESTO TAMBIÉN LO GUARDÉ."][h.room % 2]);
            self.note(&format!("recuerdo {z:?}"));
        } else {
            h.go(Step::Still);
            for f in self.foes.iter_mut() {
                f.path = Path::Leave {
                    vel: vec2(150.0, gen_range(-30.0, 30.0)),
                };
            }
            self.run.mind.say("MUY BIEN. YA NO TENGO QUE ADIVINAR NADA DE TI.");
            self.drop_pickup(
                eye - vec2(80.0, 0.0),
                if self.hull < self.hull_max {
                    Boost::Repair
                } else {
                    Boost::random()
                },
            );
        }
    }

    // ───────────────────────── recuerdos ─────────────────────────

    fn heart_memory(&mut self, h: &mut Corazon, dt: f32) {
        let st = h.st;
        let mark = |x: f32| st >= x && st - dt < x;
        let z = h.memory.unwrap_or(Zone::Rust);
        h.open += (0.12 - h.open) * (1.0 - (-3.0 * dt).exp());
        let back = ease(MEMORY - 1.2, MEMORY, st);
        h.far += (1.0 - back - h.far) * (1.0 - (-3.0 * dt).exp());
        h.dead = 0.55 * ease(0.2, 1.4, st) * (1.0 - back);
        // la frontera entra por la derecha y se va por donde vino
        h.edge = 1.04 - 1.10 * ease(0.3, 1.7, st) + 1.10 * back;
        if mark(0.35) {
            self.snd(Sfx::Collapse);
            self.banner(z.name(), "PERO AL REVÉS", z.ramp());
        }
        if mark(1.5) {
            let evs = remembers(z);
            self.start_event(evs[gen_range(0, evs.len())]);
            // ya se dijo dónde estás: que el cartel del evento no lo tape
            self.banners.truncate(2);
        }
        if st > 2.4 && st < MEMORY - 3.4 {
            self.spawn_t = self.spawn_t.min(1.6);
            self.spawner(dt);
        }
        if mark(MEMORY - 1.2) || st > MEMORY {
            self.sweep_away(-1000.0);
            self.events.clear();
            self.wind = Vec2::ZERO;
            self.dark_goal = 0.0;
        }
        if mark(MEMORY - 1.2) {
            self.snd(Sfx::Whoosh);
            for f in self.foes.iter_mut() {
                f.path = Path::Leave {
                    vel: vec2(-170.0, gen_range(-30.0, 30.0)),
                };
            }
        }
        if st > MEMORY {
            h.memory = None;
            h.edge = 1.04;
            let room = h.room + 1;
            h.go(Step::Open);
            self.new_room(h, room);
            let eye = h.eye(self.bounds);
            self.push_wave(eye, 2.6, 380.0);
            self.snd(Sfx::Slam);
            // aguantar un recuerdo se paga
            let kind = if self.hull <= 2 { Boost::Repair } else { Boost::random() };
            self.drop_pickup(eye - vec2(90.0, 0.0), kind);
            self.charge_pulse(0.4);
        }
    }

    // ───────────────────────── glóbulos y arterias ─────────────────────────

    fn move_cells(&mut self, h: &mut Corazon, dt: f32) {
        let p = self.player;
        let b = self.bounds;
        let mut got = 0;
        h.cells.retain_mut(|c| {
            c.t += dt;
            c.hit -= dt;
            c.vel.y += 60.0 * (c.t * 2.3).sin() * dt;
            c.vel.y *= 1.0 - 0.5 * dt;
            c.pos += c.vel * dt;
            if c.blue {
                let d = p - c.pos;
                if d.length() < 46.0 {
                    c.pos += d.normalize_or_zero() * 150.0 * dt;
                }
                if d.length() < 10.0 {
                    got += 1;
                    return false;
                }
            }
            c.hp > 0.0 && c.pos.x > -12.0 && c.pos.y > -20.0 && c.pos.y < b.y + 20.0
        });
        for _ in 0..got {
            self.charge_pulse(0.24);
            self.charge_ult(0.02);
            self.snd(Sfx::Gem);
            self.parts.burst(p, Ramp::Cyan, 10, 90.0, 0.35);
        }
    }

    fn move_spears(&mut self, h: &mut Corazon, dt: f32) {
        for s in h.spears.iter_mut() {
            let was = s.t;
            s.t += dt;
            let out = spear_out(s.t);
            if was < SPEAR_WARN && s.t >= SPEAR_WARN {
                self.snd(Sfx::Slam);
                self.shake = self.shake.max(5.0);
                self.push_wave(s.to, 1.3, 260.0);
                self.parts.burst(s.to, Ramp::Red, 16, 130.0, 0.4);
            }
            if out > 0.1 {
                self.hazards.push(Hazard {
                    a: s.from,
                    b: s.from.lerp(s.to, out),
                    r: 7.0,
                    trap: Trap::Plasma,
                    blow: Blow::Crash,
                    dmg: 2.0,
                });
            }
        }
        h.spears.retain(|s| s.t < SPEAR_LIFE);
    }

    // ───────────────────────── tus cartas ─────────────────────────

    fn play_card(&mut self, h: &mut Corazon, pos: Vec2) {
        let u = h.deck[h.played % h.deck.len()];
        h.played += 1;
        let n = u.name();
        let many = matches!(u, Upgrade::Missiles | Upgrade::Sentinels);
        let line = if many {
            format!("TUS {n}. MIS {n}.")
        } else {
            format!("TU {n}. MI {n}.")
        };
        if h.played <= 2 && self.run.mind.voice.is_none() {
            self.run.mind.say(line);
        } else {
            self.float_text(pos + vec2(0.0, -34.0), line, Ramp::Red);
        }
        self.ring_fx(pos, 90.0, 0.4, u.ramp());
        self.snd(Sfx::Charge);
        self.copycat(u, pos, &mut h.burst, &mut h.rings);
    }

    /// Una de tus tarjetas, contra ti. Lo que dura más de un cuadro queda en `burst` y `rings`.
    pub fn copycat(&mut self, u: Upgrade, pos: Vec2, burst: &mut (u32, f32), rings: &mut (u32, f32)) {
        let b = self.bounds;
        let bs = self.bspeed();
        let p = self.player;
        let at_you = dir_or(p - pos, Vec2::NEG_X);
        match u {
            Upgrade::Missiles | Upgrade::Hive | Upgrade::Shrapnel => {
                for k in 0..5 {
                    let d = rot(at_you, (k as f32 - 2.0) * 0.42);
                    self.enemy_shot(pos, d * 62.0 * bs, ShotKind::Orb);
                }
                *burst = (4, 0.45);
            }
            Upgrade::SunLance | Upgrade::Pierce => {
                let to = self.run.mind.foresee(1.0).unwrap_or(p);
                let d = dir_or(to - pos, at_you);
                self.beams.push(Beam::aimed(pos, d, 0.95, 0.55, 6.0, Ramp::Red));
                if u == Upgrade::SunLance {
                    for s in [-0.32f32, 0.32] {
                        self.beams.push(Beam::aimed(pos, rot(d, s), 1.2, 0.5, 3.0, Ramp::Red));
                    }
                }
                self.snd(Sfx::LanceWarn);
            }
            Upgrade::Orbit | Upgrade::Sentinels | Upgrade::Shield => *rings = (3, 0.0),
            Upgrade::Arc | Upgrade::Tempest | Upgrade::Ricochet => {
                let x = self.run.mind.foresee(0.9).unwrap_or(p).x;
                let k = if u == Upgrade::Tempest { 5 } else { 3 };
                for i in 0..k {
                    self.strikes.push(Strike {
                        x: (x + (i as f32 - (k - 1) as f32 * 0.5) * 46.0).clamp(8.0, b.x - 8.0),
                        warn: 0.95 + 0.12 * i as f32,
                        life: 0.35,
                        seed: gen_range(0, u32::MAX),
                    });
                }
            }
            Upgrade::Overload | Upgrade::Reserve | Upgrade::DoubleWave | Upgrade::Resonance | Upgrade::Clock => {
                self.heart_wave(pos);
                if matches!(u, Upgrade::DoubleWave | Upgrade::Reserve | Upgrade::Overload) {
                    *rings = (1, 0.7);
                }
            }
            _ => *burst = (7 + self.run.cannon, 0.1),
        }
    }

    /// Un anillo de balas con un hueco que no apunta a donde vas a estar.
    pub fn heart_wave(&mut self, pos: Vec2) {
        let bs = self.bspeed();
        let to = self.run.mind.foresee(1.2).unwrap_or(self.player);
        let gap = (to - pos).to_angle() + [-0.55f32, 0.55][gen_range(0, 2)];
        for k in 0..34 {
            let a = k as f32 * TAU / 34.0;
            let off = (a - gap + PI).rem_euclid(TAU) - PI;
            if off.abs() > 0.3 {
                self.enemy_shot(pos, Vec2::from_angle(a) * 66.0 * bs, ShotKind::Dot);
            }
        }
        self.push_wave(pos, 1.6, 300.0);
        self.snd(Sfx::Beat);
    }

    fn heart_bursts(&mut self, h: &mut Corazon, pos: Vec2, dt: f32) {
        let mut b = h.burst;
        let mut r = h.rings;
        self.card_bursts(&mut b, &mut r, pos, h.t, dt);
        h.burst = b;
        h.rings = r;
    }

    /// Las ráfagas y los anillos que dejó una tarjeta.
    pub fn card_bursts(&mut self, burst: &mut (u32, f32), rings: &mut (u32, f32), pos: Vec2, t: f32, dt: f32) {
        let bs = self.bspeed();
        if burst.0 > 0 {
            burst.1 -= dt;
            if burst.1 <= 0.0 {
                burst.0 -= 1;
                burst.1 = 0.17;
                // tu mismo patrón de cañones, apuntado a donde vas a estar
                let to = self.run.mind.foresee(0.8).unwrap_or(self.player);
                let d = dir_or(to - pos, Vec2::NEG_X);
                let n = self.run.cannon.clamp(1, 5) as i32;
                for i in 0..n {
                    let o = i as f32 - (n - 1) as f32 * 0.5;
                    self.enemy_shot(
                        pos + rot(d, PI * 0.5) * o * 5.0,
                        rot(d, o * 0.09) * 112.0 * bs,
                        ShotKind::Needle,
                    );
                }
            }
        }
        if rings.0 > 0 {
            rings.1 -= dt;
            if rings.1 <= 0.0 {
                rings.0 -= 1;
                rings.1 = 0.42;
                for k in 0..12 {
                    let a = t * 1.7 + k as f32 * TAU / 12.0;
                    self.enemy_shot(pos, Vec2::from_angle(a) * 70.0 * bs, ShotKind::Needle);
                }
            }
        }
    }

    // ───────────────────────── el último latido ─────────────────────────

    /// Cayó tu reverso: solo queda apagarlo.
    pub fn start_last(&mut self, h: &mut Corazon) {
        h.go(Step::Last);
        h.rev = None;
        h.rage = 0.0;
        h.at = vec2(0.66, 0.51);
        h.ripples.clear();
        self.ebullets.clear();
        self.beams.clear();
        self.hazards.clear();
        self.cam.goal = 1.2;
        self.cam.rate = 0.7;
        self.run.mind.say("ENTONCES... ¿QUIÉN QUEDA?");
        self.note("ultimo latido");
    }

    fn heart_last(&mut self, h: &mut Corazon, dt: f32) {
        let b = self.bounds;
        let k = 1.0 - (-1.6 * dt).exp();
        h.far += (0.0 - h.far) * k;
        // más grande que nunca, y sin nadie que lo cuide
        h.vast += (0.26 - h.vast) * k;
        h.dead += (0.0 - h.dead) * k;
        h.open += (1.0 - h.open) * (1.0 - (-1.2 * dt).exp());
        self.aim = angle_lerp(self.aim, 0.0, 1.0 - (-5.0 * dt).exp());
        // tu Pulso aquí llega a todos lados
        if let Some(r) = &mut self.pulse_ring {
            r.2 = 900.0;
        }
        if self.duo_on() {
            // entre dos, se apaga a la vez o no se apaga
            if self.last_beat(h.st, dt) {
                self.stop_heart(h);
            }
        } else {
            self.pulse = self.pulse.max(1.0);
            if h.st > 1.4 && h.st - dt <= 1.4 {
                self.banner("EL ÚLTIMO LATIDO", "ES TUYO. SUELTA TU PULSO.", Ramp::Cyan);
            }
            // y si no te decides, él espera un rato... y se acaba solo
            if h.st > 14.0 {
                self.stop_heart(h);
            }
        }
        let eye = h.eye(b);
        if gen_range(0.0, 1.0) < dt * 24.0 {
            let a = rand_dir() * gen_range(60.0, 150.0);
            self.parts.spark(eye + a, -a * 0.9, 1.0, 0.0, Ramp::Cyan, 1, true);
        }
    }

    fn stop_heart(&mut self, h: &mut Corazon) {
        let eye = h.eye(self.bounds);
        h.go(Step::Hush);
        h.beat = 1.0;
        let last = if self.duo_on() {
            "POR PRIMERA VEZ, SOLO ESTÁN USTEDES DOS."
        } else {
            "POR PRIMERA VEZ, NADIE TE ESTÁ MIRANDO."
        };
        h.words = vec![(1.3, "SILENCIO.".into()), (3.6, last.into())];
        self.banners.clear();
        self.run.mind.voice = None;
        self.fx.slam();
        self.flash = 0.9;
        self.hitstop = 0.14;
        self.slowmo = self.slowmo.max(1.6);
        self.shake = self.shake.max(16.0);
        self.push_wave(eye, 5.0, 460.0);
        self.parts.burst(eye, Ramp::Cyan, 120, 260.0, 1.4);
        self.parts.ring(eye, Ramp::Red, 80, 240.0, 1.1);
        self.snd(Sfx::Nova);
        self.add_score(15000, eye, true);
        self.note("se detiene");
    }

    // ───────────────────────── lo que recibe ─────────────────────────

    pub fn heart_hit(&mut self, h: &mut Corazon, p: Vec2, r: f32, dmg: f32) -> bool {
        // los glóbulos rojos se atraviesan
        if let Some(c) = h.cells.iter_mut().find(|c| !c.blue && c.pos.distance(p) < 6.0 + r) {
            c.hp -= dmg;
            c.hit = 0.06;
            if c.hp <= 0.0 {
                let q = c.pos;
                self.boom(q, 3.0, Ramp::Red);
                self.spawn_gems(q, 1);
            }
            return true;
        }
        match h.step {
            Step::Open => {}
            Step::Call => return self.called_hit(h, p, r, dmg),
            Step::Duel => return self.reverso_hit(h, p, r, dmg),
            Step::Mirror => return self.glass_hit(h, p),
            _ => return false,
        }
        let b = self.bounds;
        let (c, big, eye) = (h.center(b), h.radius(b), h.eye(b));
        let core = eye.distance(p) < big * 0.42 + r;
        if !core && c.distance(p) > big * 0.80 + r {
            return false;
        }
        let tool = self.tool;
        let mut k = if core { 1.0 } else { 0.45 };
        if h.against.is_none() {
            h.took[tool as usize] += dmg * k;
        }
        if h.stun > 0.0 {
            k *= 1.7;
        }
        if h.shell > 0.3 && h.against == Some(tool) {
            k *= 0.22;
            if gen_range(0, 3) == 0 {
                self.snd(Sfx::Reflect);
            }
            self.parts.burst(p, Ramp::Gold, 2, 90.0, 0.2);
        } else {
            self.parts
                .burst(p, if core { Ramp::Cyan } else { Ramp::Red }, 2, 70.0, 0.25);
            h.hit = 0.05;
        }
        // si la cámara se alarga demasiado, se va cansando
        k *= 1.0 + ((h.room_t - 30.0) / 13.0).max(0.0);
        // y lo que no le has enseñado le da miedo
        k *= self.dread();
        // aturdido no hay límite: esa ventana te la ganaste
        if h.stun <= 0.0 {
            if h.gate <= 0.0 {
                k *= 0.2;
            }
            h.gate -= dmg * k / h.max.max(0.1);
        }
        h.hp = (h.hp - dmg * k).max(h.floor());
        true
    }

    pub fn heart_pulse(&mut self, h: &mut Corazon, c: Vec2, r0: f32, r1: f32) {
        let b = self.bounds;
        let near = |q: Vec2| {
            let l = q.distance(c);
            l >= r0 && l < r1
        };
        h.cells.retain(|x| x.blue || !near(x.pos));
        // tu Pulso le abre otra puerta a las ondas que cruza
        h.ripples.retain(|r| !((c - r.c).length() - r.r).abs().le(&(r1 * 0.5)));
        match h.step {
            Step::Open => {
                let d = (h.center(b).distance(c) - h.radius(b) * 0.75).max(1.0);
                if d < r0 || d >= r1 {
                    return;
                }
                let eye = h.eye(b);
                if h.against.take().is_some() && h.shell > 0.0 {
                    h.stun = 3.4;
                    h.gaze = None;
                    self.fx.slam();
                    self.snd(Sfx::ShieldBreak);
                    self.boom(eye, 10.0, Ramp::Gold);
                    self.parts.burst(eye, Ramp::Gold, 60, 240.0, 0.8);
                    self.push_wave(eye, 3.0, 400.0);
                    self.shake = self.shake.max(10.0);
                    self.float_text(eye - vec2(0.0, 50.0), "¡CORAZA ROTA!", Ramp::Gold);
                } else {
                    h.stun = h.stun.max(1.1);
                    h.hp = (h.hp - h.max * 0.06).max(h.floor());
                    h.hit = 0.12;
                }
            }
            Step::Last => {
                let d = h.eye(b).distance(c);
                if d >= r0 && d < r1 && h.st > 1.2 {
                    if self.duo_on() {
                        self.skip_beat(h.eye(b));
                    } else {
                        self.stop_heart(h);
                    }
                }
            }
            Step::Duel => self.reverso_pulse(h, c, r0, r1),
            Step::Call => self.called_pulse(h, c, r0, r1),
            _ => {}
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_heart(&self, h: &Corazon, mats: &Mats) {
        let b = self.bounds;
        let t = self.time;
        if h.step == Step::File {
            self.draw_file_world(h);
        }
        let (night, light, shade) = h.dusk();
        if night > 0.01 {
            draw_rectangle(
                -4.0,
                -4.0,
                b.x + 8.0,
                b.y + 8.0,
                Color::new(0.012, 0.0, 0.020, 0.985 * night),
            );
        }
        if light > 0.01 {
            // la luz le pega por detrás: solo se le ve la orilla
            let (c, r) = (h.center(b), h.radius(b));
            for (k, col) in [
                (2.10f32, Color::new(0.30, 0.00, 0.06, 0.55)),
                (1.62, Color::new(0.60, 0.02, 0.08, 0.60)),
                (1.22, Color::new(0.94, 0.12, 0.12, 0.70)),
                (0.90, Color::new(1.0, 0.52, 0.30, 0.80)),
            ] {
                disc(c, r * k * (0.86 + 0.14 * light), alpha(col, col.a * light));
            }
        }
        for r in &h.ripples {
            r.draw(b, t, mats);
        }
        // ── él ──
        let shown = !matches!(h.step, Step::Gone);
        if shown {
            let c = h.center(b);
            let r = h.radius(b);
            let lo = vec2((c.x - 1.25 * r).max(-6.0), -6.0).floor();
            let hi = vec2(b.x + 6.0, (c.y + 1.75 * r).min(b.y + 6.0)).ceil();
            let mut q = Pose::new(hi - lo, (c - lo).floor(), h.t);
            q.p[0] = vec4(
                h.beat,
                h.open,
                (h.room as f32 * 0.3 + 0.3 * (1.0 - h.hp / h.max)).clamp(0.0, 1.0),
                h.rage,
            );
            let flash = if h.hit > 0.0 { 0.10 } else { 0.0 };
            q.p[1] = vec4(flash, r, h.shell, h.dead);
            q.p[2] = vec4(
                h.look.x,
                h.look.y,
                h.against.map_or(0.0, shell_hue),
                if h.step == Step::Hush {
                    -((h.st - ASH) / 1.8).clamp(0.0, 1.0)
                } else if matches!(h.step, Step::Wake | Step::Judge) {
                    // aquí no es el fondo: es lo que tienes enfrente
                    0.0
                } else {
                    ease(0.34, 1.0, h.vast)
                },
            );
            mats.beasts.air.set(vec4(0.085, 0.004, 0.040, 0.975 * shade));
            mats.beasts.draw(&mats.beasts.heart, c.floor(), &q);
            mats.beasts.air.set(Vec4::ZERO);
            // entre un latido y otro no se ve nada
            let veil = shade * (1.0 - (light * 1.7).min(1.0));
            if veil > 0.01 {
                draw_rectangle(
                    -4.0,
                    -4.0,
                    b.x + 8.0,
                    b.y + 8.0,
                    Color::new(0.012, 0.0, 0.020, 0.975 * veil),
                );
            }
        }
        for s in &h.spears {
            self.draw_spear(s, mats);
        }
        for c in &h.cells {
            draw_cell(c);
        }
        if let Some((a, k)) = h.gaze {
            let eye = h.eye(b);
            let d = Vec2::from_angle(a);
            let from = eye + d * h.radius(b) * 0.16;
            let to = eye + d * 1200.0;
            if k < GAZE {
                let u = k / GAZE;
                if (t * 16.0).fract() < 0.65 {
                    dashed(from, to, 4.0, t * 60.0, alpha(pal(29), 0.4 + 0.5 * u));
                }
                ring(eye, 40.0 * (1.0 - u) + 6.0, alpha(pal(29), 0.8));
            } else {
                fat_ray(from, to, 19.0 * ease(0.0, 0.12, k - GAZE), t);
            }
        }
        if let Some(m) = &h.mirror {
            self.draw_mirror(m, mats);
        }
        if let Some(r) = &h.rev {
            self.draw_reverso(r, mats);
        }
        if h.step == Step::Judge {
            self.draw_trial(h);
        }
    }

    fn draw_spear(&self, s: &Spear, mats: &Mats) {
        let t = self.time;
        if s.t < SPEAR_WARN {
            let k = s.t / SPEAR_WARN;
            if (t * 14.0).fract() < 0.6 {
                dashed(s.from, s.to, 4.0, t * 50.0, alpha(pal(8), 0.4 + 0.5 * k));
            }
            ring(s.to, 9.0 + 20.0 * (1.0 - k), alpha(pal(29), 0.8));
            return;
        }
        let out = spear_out(s.t);
        let d = dir_or(s.to - s.from, Vec2::Y);
        let n = vec2(-d.y, d.x);
        let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
        let pts: Vec<Vec3> = (0..14)
            .map(|k| {
                let u = k as f32 / 13.0;
                let q = s.from.lerp(s.to, u) + n * 7.0 * (u * 7.0 + t * 5.0).sin() * (u * PI).sin();
                lo = lo.min(q - 26.0);
                hi = hi.max(q + 26.0);
                vec3(q.x, q.y, 10.5 * (1.0 - 0.66 * u))
            })
            .collect();
        let (lo, hi) = (lo.floor(), hi.ceil());
        let mut q = Pose::new(hi - lo, Vec2::ZERO, t);
        q.p[0] = vec4(0.0, out.max(0.05), 3.0, 1.0);
        for (a, c) in q.pts.iter_mut().zip(&pts) {
            *a = vec4(c.x - lo.x, c.y - lo.y, c.z, 0.0);
        }
        mats.beasts.draw(&mats.beasts.root, lo, &q);
    }

    /// El expediente, en el mundo: por dónde volaste y dónde te escondes.
    fn draw_file_world(&self, h: &Corazon) {
        let b = self.bounds;
        let tape = &self.run.mind.tape;
        let k = ease(0.6, 5.0, h.st);
        let n = (tape.len() as f32 * k) as usize;
        for i in 1..n {
            let f = i as f32 / tape.len() as f32;
            line(tape[i - 1] * b, tape[i] * b, 1.0, alpha(pal(26), 0.18 + 0.5 * f * f));
        }
        if n > 2 {
            let q = tape[n - 1] * b;
            ring(q, 5.0 + 2.0 * (h.st * 9.0).sin(), pal(29));
            disc(q, 2.0, WHITE);
        }
        let (c, share) = self.run.mind.haunt();
        if share > 0.1 && h.st > 2.6 {
            let s = b / vec2(GRID.0 as f32, GRID.1 as f32);
            let o = (c * b - s * 0.5).floor();
            if (h.st * 3.0).fract() < 0.7 {
                draw_rectangle_lines(o.x, o.y, s.x, s.y, 2.0, alpha(pal(8), 0.8));
            }
            draw_rectangle(o.x, o.y, s.x, s.y, alpha(pal(8), 0.10));
        }
    }

    /// El expediente, en la pantalla: letra por letra.
    pub fn draw_file(&self, h: &Corazon, txt: &Txt, mats: &Mats) {
        if h.step == Step::Wake {
            return;
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        gl_use_material(&mats.text_ui);
        // con muchos renglones, un poco más juntos
        let rh = if h.file.len() > 12 { 14.0 } else { 15.0 };
        if h.step == Step::File {
            let out = 1.0
                - ease(
                    0.9 + ROW * h.file.len() as f32 + 1.4,
                    0.9 + ROW * h.file.len() as f32 + 1.9,
                    h.st,
                );
            let x = (16.0 + self.inset()).round();
            let y0 = (vh * 0.5 - rh * 0.5 * h.file.len() as f32).round();
            let put = |s: &str, x: f32, y: f32, size: u16, c: Color| {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    txt.draw(s, x + dx, y + dy, size, alpha(pal(25), out * 0.9));
                }
                txt.draw(s, x, y, size, alpha(c, out));
            };
            // una hoja oscura, para que se lea encima de todo lo que late
            let rows = h.file.len() as f32;
            let (px, py) = (x - 10.0, y0 - 31.0);
            let mut wide = txt
                .width("EXPEDIENTE DEL PILOTO", 16)
                .max(txt.width("YA SÉ CÓMO ACABA ESTO.", 16));
            for (_, v) in &h.file {
                wide = wide.max(92.0 + txt.width(v, 8));
            }
            let wide = (wide + 24.0).round();
            let tall = ((rh * rows + 58.0) * ease(0.0, 0.5, h.st)).round();
            gl_use_material(&mats.ui);
            draw_rectangle(px, py, wide, tall, Color::new(0.035, 0.012, 0.045, 0.74 * out));
            draw_rectangle(px, py, 2.0, tall, alpha(pal(8), out));
            let scan = py + (h.st * 46.0).rem_euclid(tall.max(1.0));
            draw_rectangle(px + 2.0, scan.floor(), wide - 2.0, 1.0, alpha(pal(29), 0.28 * out));
            for (cx, s) in [(px + wide - 7.0, 1.0f32), (px + 5.0, 0.0)] {
                draw_rectangle(cx, py + 3.0, 4.0, 1.0, alpha(pal(26), out));
                draw_rectangle(cx + 3.0 * s, py + 3.0, 1.0, 4.0, alpha(pal(26), out));
            }
            for (i, _) in h.file.iter().enumerate() {
                if h.st > 0.9 + ROW * i as f32 {
                    let y = y0 + 4.0 + rh * i as f32;
                    let from = x + txt.width(h.file[i].0, 8) + 5.0;
                    let mut q = from.round();
                    while q < x + 87.0 {
                        draw_rectangle(q, y, 1.0, 1.0, alpha(pal(26), 0.6 * out));
                        q += 4.0;
                    }
                }
            }
            gl_use_material(&mats.text_ui);
            let head = "EXPEDIENTE DEL PILOTO";
            let n = (h.st * 34.0) as usize;
            let s = typed(head, n);
            put(&s, x, y0 - 12.0, 16, pal(8));
            for (i, (k, v)) in h.file.iter().enumerate() {
                let age = h.st - 0.9 - ROW * i as f32;
                if age <= 0.0 {
                    break;
                }
                let y = y0 + 6.0 + rh * i as f32;
                put(k, x, y, 8, pal(29));
                let s = typed(v, (age * 60.0) as usize);
                let new = age < 0.35;
                put(&s, x + 92.0, y, 8, if new { pal(11) } else { WHITE });
            }
            let end = h.st - 0.9 - ROW * h.file.len() as f32 - 0.2;
            if end > 0.0 {
                let s = typed("YA SÉ CÓMO ACABA ESTO.", (end * 26.0) as usize);
                put(&s, x, y0 + rh * h.file.len() as f32 + 16.0, 16, pal(8));
            }
        } else {
            let away = match h.step {
                Step::Judge => ease(h.trial_len() - 0.8, h.trial_len(), h.st),
                _ => 0.0,
            };
            let bar = (vh * 0.075 * ease(0.2, 1.2, h.st) * (1.0 - away)).round();
            gl_use_material(&mats.ui);
            draw_rectangle(0.0, 0.0, vw, bar, pal(25));
            draw_rectangle(0.0, vh - bar, vw, bar, pal(25));
            gl_use_material(&mats.text_ui);
            if let Some((i, (at, s))) = h.words.iter().enumerate().rev().find(|(_, w)| h.st > w.0) {
                let trial = h.step == Step::Judge;
                let verdict = trial && h.takes_it() && i == 2;
                // tan grande como quepa
                let sizes: &[u16] = if verdict { &[32, 24, 16] } else { &[16] };
                let fits = |n: &&u16| txt.width(s, **n) <= vw - 24.0;
                let size = *sizes.iter().find(fits).unwrap_or(&8);
                let x = ((vw - txt.width(s, size)) * 0.5).round();
                let y = (vh * 0.80).round();
                if trial {
                    // detrás está él, enorme: las letras necesitan su propio fondo
                    let rise = size as f32 * 0.98 + 4.0;
                    let top = y - rise;
                    let k = 1.0 - away;
                    gl_use_material(&mats.ui);
                    draw_rectangle(0.0, top, vw, rise + 7.0, Color::new(0.04, 0.0, 0.03, 0.72 * k));
                    draw_rectangle(0.0, top, vw, 1.0, alpha(pal(26), 0.8 * k));
                    gl_use_material(&mats.text_ui);
                }
                let fast = if trial { 30.0 } else { 20.0 };
                let part = if verdict {
                    s.clone()
                } else {
                    typed(s, ((h.st - at) * fast) as usize)
                };
                let see = 1.0 - away;
                let ink = alpha(if verdict { pal(29) } else { pal(20) }, see);
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    txt.draw(&part, x + dx, y + dy, size, alpha(pal(25), see));
                }
                txt.draw(&part, x, y, size, ink);
            }
        }
        gl_use_material(&mats.ui);
    }
}

/// Su lugar en la pantalla.
const HOME: Vec2 = Vec2::new(0.785, 0.52);
/// Los tres latidos con los que despierta, cuándo se va a su lugar y cuándo empieza a leerte.
const WAKE: [f32; 3] = [0.35, 1.30, 2.05];
const SETTLE: f32 = 3.05;
const WOKE: f32 = 4.7;
/// Segundos entre renglón y renglón del expediente, y lo que avisa la mirada antes de quemar.
const ROW: f32 = 0.52;
const GAZE: f32 = 1.15;
/// En el juicio: cuándo da el golpe y cuándo te la termina de arrancar.
const BLOW: f32 = 3.7;
const TORN: f32 = 6.1;

/// Qué tan clavada está una arteria (0..1).
fn spear_out(t: f32) -> f32 {
    if t < SPEAR_WARN {
        0.0
    } else {
        ease(0.0, 0.11, t - SPEAR_WARN) * (1.0 - ease(SPEAR_LIFE - 0.35, SPEAR_LIFE, t))
    }
}

/// Un glóbulo: un disco hundido al centro que rueda.
fn draw_cell(c: &Cell) {
    let p = c.pos.floor() + 0.5;
    let a = c.t * 1.7;
    let flat = 0.55 + 0.45 * (c.t * 2.6).sin().abs();
    let (dark, mid, lit) = if c.blue {
        (pal(16), pal(17), pal(18))
    } else {
        (pal(6), pal(7), pal(8))
    };
    let e = |r: f32, k: Color| draw_ellipse(p.x, p.y, r, r * flat, a.to_degrees(), k);
    e(7.2, pal(25));
    e(6.2, if c.hit > 0.0 { WHITE } else { mid });
    e(3.4, dark);
    let d = Vec2::from_angle(a) * 4.6;
    draw_rectangle((p.x + d.x).floor(), (p.y + d.y * flat).floor(), 2.0, 1.0, lit);
    draw_rectangle((p.x - d.x).floor(), (p.y - d.y * flat).floor(), 1.0, 1.0, lit);
    if c.blue {
        ring(c.pos, 9.0 + 1.5 * (c.t * 6.0).sin(), alpha(pal(18), 0.55));
    }
}

/// Un rayo grueso: capas que tiemblan y chispas que corren por adentro.
pub fn fat_ray(a: Vec2, z: Vec2, w: f32, t: f32) {
    if w < 1.0 {
        return;
    }
    let k = 1.0 + 0.08 * (t * 70.0).sin();
    line(a, z, w * 1.5 * k, alpha(pal(6), 0.55));
    line(a, z, w * 1.15 * k, pal(7));
    line(a, z, w * 0.80, pal(8));
    line(a, z, w * 0.50 * k, pal(29));
    line(a, z, w * 0.24, WHITE);
    let d = dir_or(z - a, Vec2::X);
    let n = vec2(-d.y, d.x);
    let l = a.distance(z).min(900.0);
    for i in 0..34 {
        let u = (i as f32 * 0.618 + t * 1.9).fract();
        let s = (i as f32 * 2.4 + t * 11.0 + u * 14.0).sin();
        let q = a + d * (u * l) + n * s * w * 0.72;
        draw_rectangle(
            q.x.floor(),
            q.y.floor(),
            3.0,
            2.0,
            if i % 3 == 0 { WHITE } else { pal(29) },
        );
    }
    disc(a, w * 0.62 * k, WHITE);
}
