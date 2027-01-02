//! La travesía entre dos.
//!
//! Cada quien vuela en su pantalla y en su propio mundo; lo que pasa en uno cae en el otro. No hay
//! una partida compartida que se tenga que calcular igual en los dos aparatos: hay dos partidas
//! completas que se hacen la vida difícil y se necesitan.
//!
//! * **Tu Pulso estalla en el mundo del otro**, y el suyo en el tuyo.
//! * **Lo que se te escapa le cae a él**, más fuerte; y al revés.
//! * **Si uno cae**, cae en el mundo del otro: hay que sacarlo antes de que se acabe el aire.
//! * **Puertas, láseres y candados** que solo se resuelven entre los dos (`cruces.rs`).
//! * **El jefe está partido en dos** y tiene que caer junto (`mitad.rs`).
//! * Entre escenario y escenario, cada quien elige una tarjeta para sí y otra para el otro.
//!
//! Aquí viven los recados que se mandan, lo que se sabe del otro y el paso de una etapa a la
//! siguiente. La línea por la que viajan está en `red.rs`; la sala de espera, en `sala.rs`.

use crate::cruces::*;
use crate::definitivas::{Ult, ULTS};
use crate::flota::Form;
use crate::forja::{BossKind, BossPlan};
use crate::gfx::*;
use crate::grieta::Phase;
use crate::idioma::{in_english, teach};
use crate::jefes::Mutation;
use crate::juego::*;
use crate::mejoras::*;
use crate::patron::keep;
use crate::pulsar::Husk;
use crate::red::{Eye, Pen, Wire};
use crate::sonido::Sfx;
use crate::ultimos::Last;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::VecDeque;

/// El color del otro. Tú siempre eres celeste y él siempre es naranja, en los dos aparatos.
pub const MATE: Ramp = Ramp::Gold;

/// Segundos sin noticias del otro hasta que el mundo se detiene a esperarlo.
pub const LOST: f32 = 1.8;

/// Con cuántos cascos vuelve el que cayó.
const BACK: i32 = 2;

// ───────────────────────────── quién es quién ─────────────────────────────

const NAMES: [&str; 24] = [
    "HALCÓN", "TUCÁN", "JAGUAR", "COLIBRÍ", "CÓNDOR", "PUMA", "LECHUZA", "LAPA", "OCELOTE", "GAVILÁN", "QUETZAL",
    "ZORRO", "DANTA", "IGUANA", "MANTIS", "TIBURÓN", "PIZOTE", "GARZA", "COYOTE", "AVISPA", "MANATÍ", "CAIMÁN",
    "BALLENA", "DELFÍN",
];

/// El nombre de guerra que corresponde a un número.
pub fn pilot_name(n: u16) -> &'static str {
    NAMES[n as usize % NAMES.len()]
}

/// Con su número, para distinguir a dos que se llamen igual.
pub fn pilot_tag(n: u16) -> String {
    format!("{} {}", pilot_name(n), 10 + n as usize / NAMES.len() % 90)
}

/// El siguiente de la lista, con el mismo número.
pub fn next_name(n: u16) -> u16 {
    let k = NAMES.len() as u16;
    n - n % k + (n % k + 1) % k
}

pub fn any_name() -> u16 {
    gen_range(0, NAMES.len() as u32 * 90) as u16
}

/// En qué anda cada quien. El orden importa: lo de más abajo va más adelante.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Step {
    #[default]
    Lobby,
    /// Eligiendo tarjeta.
    Card,
    /// Eligiendo la del otro.
    Gift,
    /// Listo para la ruta.
    Wait,
    /// Con las rutas a la vista.
    Route,
    Fly,
    /// Terminó sus oleadas: el jefe espera a los dos.
    Edge,
    Boss,
    /// Su cuerpo cayó; su medio núcleo duerme hasta que el otro llegue a lo mismo.
    Sealed,
    Half,
    Clear,
    Over,
}

const STEPS: [Step; 12] = [
    Step::Lobby,
    Step::Card,
    Step::Gift,
    Step::Wait,
    Step::Route,
    Step::Fly,
    Step::Edge,
    Step::Boss,
    Step::Sealed,
    Step::Half,
    Step::Clear,
    Step::Over,
];

pub mod flag {
    pub const ALIVE: u16 = 1;
    /// No tiene nada entre manos: se puede empezar un reto.
    pub const CALM: u16 = 1 << 1;
    /// Su medio núcleo está tumbado.
    pub const OUT: u16 = 1 << 2;
    /// Cayó: viaja en una cápsula.
    pub const DOWN: u16 = 1 << 3;
    /// Tiene la cápsula del otro en su mundo.
    pub const POD: u16 = 1 << 4;
    /// Trae una foto de su pantalla.
    pub const SCAN: u16 = 1 << 5;
    pub const RIFT: u16 = 1 << 6;
    /// Está eligiendo una tarjeta a media oleada.
    pub const PICK: u16 = 1 << 7;
    /// Quiere silencio: viene un reto.
    pub const HUSH: u16 = 1 << 8;
    /// Va por el último latido.
    pub const LAST: u16 = 1 << 9;
    /// Le hace falta un Pulso ya.
    pub const CALL: u16 = 1 << 10;
    /// Se detuvo a mirar.
    pub const VISTA: u16 = 1 << 11;
    pub const READY: u16 = 1 << 12;
    /// Viene bajando a un escenario nuevo.
    pub const LAND: u16 = 1 << 13;
    /// Todavía le falta doblar la nave de papel: que la A4 siga abriéndose.
    pub const FOLD: u16 = 1 << 14;
}

/// Lo que cada quien cuenta de sí unas treinta veces por segundo. Si uno se pierde, no importa.
#[derive(Clone, Copy, Default, Debug)]
pub struct Beacon {
    pub step: Step,
    /// Cuántos escenarios lleva.
    pub leg: u8,
    pub flags: u16,
    /// Dónde va, en partes de su pantalla.
    pub pos: Vec2,
    pub vel: Vec2,
    pub hull: u8,
    pub hull_max: u8,
    /// Cargas de Pulso (0..2).
    pub pulse: f32,
    /// Qué tan apretado está (0..1).
    pub need: f32,
    /// Lo que le queda a su jefe (0..1).
    pub boss: f32,
    /// Cuántas puertas ya pasó en este reto.
    pub gates: u8,
    pub score: u32,
    /// La cápsula del otro, si la tiene: dónde está, qué parte del aire le queda y cuánto falta.
    pub pod: Option<(Vec2, f32, f32)>,
    /// Hacia dónde se empuja el que cayó.
    pub drift: Vec2,
    /// Qué tan rápido quiere que corra el tiempo, donde eso depende de cómo se mueva uno.
    pub tempo: f32,
    /// Dónde están las suyas que solo yo puedo apuntar o alumbrar.
    marks: [Vec2; MARKS],
    marked: u8,
    /// En cuál de sus versiones viene.
    pub form: Form,
}

/// Cuántas marcas caben.
const MARKS: usize = 6;

impl Duo {
    /// La nave del otro, la que traiga ahora.
    pub fn mate_hull(&self) -> usize {
        match self.mate.form {
            Form::Own => MATE_ID,
            f => f.hull(),
        }
    }
}

impl Beacon {
    pub fn has(&self, f: u16) -> bool {
        self.flags & f != 0
    }

    pub fn marks(&self) -> &[Vec2] {
        &self.marks[..(self.marked as usize).min(MARKS)]
    }
}

/// Una foto chiquita del mundo de alguien, para que el que cayó vea dónde está.
#[derive(Clone, Default)]
pub struct Scan {
    /// (lugar, tamaño, color)
    pub foes: Vec<(Vec2, f32, u8)>,
    pub shots: Vec<Vec2>,
}

/// Las cuentas del viaje.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Tale {
    pub rescues: u16,
    pub pulses: u16,
    /// Lo que se le escapó al otro y tú tumbaste.
    pub caught: u16,
    pub gates: u16,
    pub warned: u16,
    pub keys: u16,
}

/// Lo que hace falta para que el otro pelee contra tu reverso.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Soul {
    pub deck: Vec<Upgrade>,
    pub ult: Option<Ult>,
    pub orbs: u8,
    pub phoenix: bool,
    /// Por dónde volaste el último rato, en partes de la pantalla.
    pub tape: Vec<Vec2>,
    /// En cuál de tus versiones vienes.
    pub form: Form,
}

// ───────────────────────────── recados ─────────────────────────────

#[derive(Clone)]
pub enum Msg {
    /// Los dos están listos: arranca.
    Go,
    /// Estas tres me sirven: elige una para mí.
    Wish(Vec<Upgrade>),
    Gift(u8),
    /// A dónde se puede ir (y el lugar inventado, si es uno de ellos).
    Routes(Vec<Route>, Option<Box<crate::mundo::World>>),
    Pick(u8),
    Dare(Dare),
    Leak(Leak),
    Pulse {
        wide: bool,
        twice: bool,
    },
    /// «Tu carril es ese».
    Tell(u8),
    /// Lo que le pegué a mi mitad dormida, en segundos de mi fuego.
    Aid(f32),
    /// Rompí la llave de tu candado.
    Key,
    Fell,
    Saved,
    Lost,
    /// Las dos mitades cayeron.
    Both,
    Pause(bool),
    Soul(Box<Soul>),
    /// Solté mi Pulso contra el último latido.
    Beat,
    /// Los dos Pulsos llegaron juntos: se apaga, en los dos lados a la vez.
    Hush,
    Tale(Tale),
    /// El núcleo viajero va para allá: a qué altura, con qué efecto y cuántos golpes lleva.
    Ball {
        y: f32,
        vy: f32,
        n: u8,
    },
    /// Se acabó el peloteo: lo reventamos entre los dos, o se me fue.
    Rally(bool),
}

fn zone_of(k: u8) -> Option<Zone> {
    const ALL: [Zone; 12] = [
        Zone::Rust,
        Zone::Coral,
        Zone::Station,
        Zone::Crystal,
        Zone::Corona,
        Zone::Heart,
        Zone::Wild,
        Zone::Nova,
        Zone::Hole,
        Zone::Sea,
        Zone::City,
        Zone::Eden,
    ];
    ALL.get(k as usize).copied()
}

fn ramp_of(k: u8) -> Ramp {
    const ALL: [Ramp; 7] = [
        Ramp::Fire,
        Ramp::Cyan,
        Ramp::Magenta,
        Ramp::Lime,
        Ramp::Gold,
        Ramp::Red,
        Ramp::Steel,
    ];
    ALL[k as usize % ALL.len()]
}

const MUTATIONS: [Mutation; 9] = [
    Mutation::None,
    Mutation::Double,
    Mutation::Swarm,
    Mutation::Giant,
    Mutation::Fierce,
    Mutation::Volatile,
    Mutation::Ghost,
    Mutation::Escort,
    Mutation::Storm,
];
const HUSKS: [Husk; 3] = [Husk::Pulsar, Husk::Magnetar, Husk::Twins];

/// Un nombre inventado viaja en los dos idiomas: el otro aparato puede estar en el otro.
fn put_name(w: &mut Pen, s: &str) {
    w.text(s).text(&in_english(s));
}

fn get_name(e: &mut Eye) -> Option<&'static str> {
    let (es, en) = (e.text()?, e.text()?);
    if es.len() > 90 || en.len() > 90 {
        return None;
    }
    // si ya se sabe decir, no hace falta aprenderlo
    let known = in_english(&es) == en;
    let es = keep(es);
    Some(if known { es } else { teach(es, en) })
}

fn put_card(w: &mut Pen, u: Upgrade) {
    let k = match u {
        Upgrade::Regression => 90,
        Upgrade::Pact(a, b) => {
            let i = BOONS.iter().position(|x| *x == a).unwrap_or(0);
            let j = BANES.iter().position(|x| *x == b).unwrap_or(0);
            100 + (i * BANES.len() + j) as u8
        }
        _ => ALL_UPGRADES.iter().position(|x| *x == u).unwrap_or(0) as u8,
    };
    w.u8(k);
}

fn get_card(e: &mut Eye) -> Option<Upgrade> {
    match e.u8()? {
        90 => Some(Upgrade::Regression),
        k if k >= 100 => {
            let k = (k - 100) as usize;
            Some(Upgrade::Pact(
                *BOONS.get(k / BANES.len())?,
                *BANES.get(k % BANES.len())?,
            ))
        }
        k => ALL_UPGRADES.get(k as usize).copied(),
    }
}

fn put_cards(w: &mut Pen, v: &[Upgrade]) {
    let n = v.len().min(60);
    w.u8(n as u8);
    for u in &v[..n] {
        put_card(w, *u);
    }
}

fn get_cards(e: &mut Eye) -> Option<Vec<Upgrade>> {
    (0..e.u8()?.min(60)).map(|_| get_card(e)).collect()
}

fn put_route(w: &mut Pen, r: &Route) {
    w.u8(r.zone as u8);
    w.u8(MODIFIERS.iter().position(|m| *m == r.modi).unwrap_or(0) as u8);
    let (tag, a, b) = match r.boss.kind {
        BossKind::Known(z, m) => (0, z as u8, MUTATIONS.iter().position(|x| *x == m).unwrap_or(0) as u8),
        BossKind::Fused(a, b) => (1, a as u8, b as u8),
        BossKind::Forged(h) => (2, h as u8, 0),
        BossKind::Husk(h) => (3, HUSKS.iter().position(|x| *x == h).unwrap_or(0) as u8, 0),
        BossKind::Maw => (4, 0, 0),
        BossKind::Titan(z) => (5, z as u8, 0),
        BossKind::Last(l) => (6, l.zone() as u8, 0),
    };
    w.u8(tag).u8(a).u8(b);
    put_name(w, r.boss.name);
}

fn get_route(e: &mut Eye) -> Option<Route> {
    let zone = zone_of(e.u8()?)?;
    let modi = *MODIFIERS.get(e.u8()? as usize)?;
    let (tag, a, b) = (e.u8()?, e.u8()?, e.u8()?);
    let kind = match tag {
        0 => BossKind::Known(zone_of(a)?, *MUTATIONS.get(b as usize)?),
        1 => BossKind::Fused(zone_of(a)?, zone_of(b)?),
        2 => BossKind::Forged(a != 0),
        3 => BossKind::Husk(*HUSKS.get(a as usize)?),
        4 => BossKind::Maw,
        5 => BossKind::Titan(zone_of(a)?),
        6 => BossKind::Last(Last::at(zone_of(a)?)?),
        _ => return None,
    };
    let name = get_name(e)?;
    Some(Route {
        zone,
        modi,
        boss: BossPlan { kind, name },
    })
}

impl Msg {
    pub fn pack(&self) -> Vec<u8> {
        let mut w = Pen::default();
        match self {
            Msg::Go => {
                w.u8(2);
            }
            Msg::Wish(v) => {
                w.u8(3);
                put_cards(&mut w, v);
            }
            Msg::Gift(i) => {
                w.u8(4).u8(*i);
            }
            Msg::Routes(v, wild) => {
                w.u8(5).u8(v.len() as u8);
                for r in v {
                    put_route(&mut w, r);
                }
                w.u8(wild.is_some() as u8);
                if let Some(z) = wild {
                    put_name(&mut w, z.name);
                    for l in z.blurb {
                        put_name(&mut w, l);
                    }
                    for v in z.genes {
                        w.f32(v);
                    }
                    for c in [z.a, z.b, z.e] {
                        w.f32(c.x).f32(c.y).f32(c.z);
                    }
                    for ev in z.events {
                        w.u8(ev as u8);
                    }
                    w.u8(z.bosses.0 as u8).u8(z.bosses.1 as u8);
                    put_name(&mut w, z.boss_name);
                    w.u8(z.ramp as u8).f32(z.scroll).u32(z.seed);
                }
            }
            Msg::Pick(i) => {
                w.u8(6).u8(*i);
            }
            Msg::Dare(d) => {
                w.u8(7);
                d.pack(&mut w);
            }
            Msg::Leak(l) => {
                w.u8(8);
                l.pack(&mut w);
            }
            Msg::Pulse { wide, twice } => {
                w.u8(9).u8(*wide as u8).u8(*twice as u8);
            }
            Msg::Tell(k) => {
                w.u8(10).u8(*k);
            }
            Msg::Aid(s) => {
                w.u8(11).f32(*s);
            }
            Msg::Key => {
                w.u8(12);
            }
            Msg::Fell => {
                w.u8(13);
            }
            Msg::Saved => {
                w.u8(14);
            }
            Msg::Lost => {
                w.u8(15);
            }
            Msg::Both => {
                w.u8(16);
            }
            Msg::Pause(on) => {
                w.u8(17).u8(*on as u8);
            }
            Msg::Soul(s) => {
                w.u8(18);
                put_cards(&mut w, &s.deck);
                let u = s.ult.and_then(|u| ULTS.iter().position(|x| *x == u));
                w.u8(u.map_or(255, |k| k as u8)).u8(s.orbs).u8(s.phoenix as u8);
                let n = s.tape.len().min(200);
                w.u8(n as u8);
                for p in &s.tape[..n] {
                    w.frac(p.x).frac(p.y);
                }
                // al final, para que a una versión anterior no le estorbe
                w.u8(s.form as u8);
            }
            Msg::Beat => {
                w.u8(19);
            }
            Msg::Tale(t) => {
                w.u8(20);
                for v in [t.rescues, t.pulses, t.caught, t.gates, t.warned, t.keys] {
                    w.u16(v);
                }
            }
            Msg::Ball { y, vy, n } => {
                w.u8(21).spot(*y).tilt(*vy).u8(*n);
            }
            Msg::Rally(won) => {
                w.u8(22).u8(*won as u8);
            }
            Msg::Hush => {
                w.u8(23);
            }
        }
        w.0
    }

    pub fn unpack(b: &[u8]) -> Option<Msg> {
        let mut r = Eye::new(b);
        let e = &mut r;
        Some(match e.u8()? {
            2 => Msg::Go,
            3 => Msg::Wish(get_cards(e)?),
            4 => Msg::Gift(e.u8()?),
            5 => {
                let v: Vec<Route> = (0..e.u8()?.min(6)).map(|_| get_route(e)).collect::<Option<_>>()?;
                let wild = if e.u8()? != 0 {
                    let name = get_name(e)?;
                    let blurb = [get_name(e)?, get_name(e)?];
                    let mut genes = [0.0; 4];
                    for g in genes.iter_mut() {
                        *g = e.f32()?;
                    }
                    let mut c = [Vec3::ZERO; 3];
                    for c in c.iter_mut() {
                        *c = vec3(e.f32()?, e.f32()?, e.f32()?);
                    }
                    let mut events = [Ev::Lasers; 5];
                    for v in events.iter_mut() {
                        *v = Ev::from_id(e.u8()?)?;
                    }
                    let bosses = (zone_of(e.u8()?)?, zone_of(e.u8()?)?);
                    let boss_name = get_name(e)?;
                    Some(Box::new(crate::mundo::World {
                        name,
                        blurb,
                        genes,
                        a: c[0],
                        b: c[1],
                        e: c[2],
                        events,
                        bosses,
                        boss_name,
                        ramp: ramp_of(e.u8()?),
                        scroll: e.f32()?,
                        seed: e.u32()?,
                    }))
                } else {
                    None
                };
                if v.is_empty() {
                    return None;
                }
                Msg::Routes(v, wild)
            }
            6 => Msg::Pick(e.u8()?),
            7 => Msg::Dare(Dare::unpack(e)?),
            8 => Msg::Leak(Leak::unpack(e)?),
            9 => Msg::Pulse {
                wide: e.u8()? != 0,
                twice: e.u8()? != 0,
            },
            10 => Msg::Tell(e.u8()?.min(LANES as u8 - 1)),
            11 => Msg::Aid(e.f32()?.clamp(0.0, 4.0)),
            12 => Msg::Key,
            13 => Msg::Fell,
            14 => Msg::Saved,
            15 => Msg::Lost,
            16 => Msg::Both,
            17 => Msg::Pause(e.u8()? != 0),
            18 => {
                let deck = get_cards(e)?;
                let ult = ULTS.get(e.u8()? as usize).copied();
                let (orbs, phoenix) = (e.u8()?.min(4), e.u8()? != 0);
                let tape = (0..e.u8()?)
                    .map(|_| Some(vec2(e.frac()?, e.frac()?)))
                    .collect::<Option<_>>()?;
                Msg::Soul(Box::new(Soul {
                    deck,
                    ult,
                    orbs,
                    phoenix,
                    tape,
                    form: Form::from_id(e.u8().unwrap_or(0)),
                }))
            }
            19 => Msg::Beat,
            20 => Msg::Tale(Tale {
                rescues: e.u16()?,
                pulses: e.u16()?,
                caught: e.u16()?,
                gates: e.u16()?,
                warned: e.u16()?,
                keys: e.u16()?,
            }),
            21 => Msg::Ball {
                y: e.spot()?,
                vy: e.tilt()?,
                n: e.u8()?,
            },
            22 => Msg::Rally(e.u8()? != 0),
            23 => Msg::Hush,
            _ => return None,
        })
    }
}

impl Beacon {
    pub fn pack(&self, scan: Option<&Scan>) -> Vec<u8> {
        let mut w = Pen::default();
        let mut flags = self.flags & !(flag::POD | flag::SCAN);
        if self.pod.is_some() {
            flags |= flag::POD;
        }
        if scan.is_some() {
            flags |= flag::SCAN;
        }
        w.u8(self.step as u8).u8(self.leg).u16(flags);
        w.spot(self.pos.x).spot(self.pos.y).tilt(self.vel.x).tilt(self.vel.y);
        w.u8(self.hull).u8(self.hull_max).frac(self.pulse * 0.5);
        w.frac(self.need).frac(self.boss).u8(self.gates).u32(self.score);
        w.tilt(self.tempo * 0.5);
        w.u8(self.marked);
        for m in self.marks() {
            w.spot(m.x).spot(m.y);
        }
        if let Some((p, air, k)) = self.pod {
            w.spot(p.x).spot(p.y).frac(air).frac(k);
        }
        if self.has(flag::DOWN) {
            w.tilt(self.drift.x).tilt(self.drift.y);
        }
        if let Some(s) = scan {
            // a esta escala un byte por lado alcanza de sobra
            let q = |v: f32| (((v + 0.1) / 1.2).clamp(0.0, 1.0) * 255.0) as u8;
            w.u8(s.foes.len() as u8);
            for (p, r, hue) in &s.foes {
                w.u8(q(p.x)).u8(q(p.y)).frac(*r).u8(*hue);
            }
            w.u8(s.shots.len() as u8);
            for p in &s.shots {
                w.u8(q(p.x)).u8(q(p.y));
            }
        }
        // al final, para que a una versión anterior no le estorbe
        w.u8(self.form as u8);
        w.0
    }

    pub fn unpack(b: &[u8]) -> Option<(Beacon, Option<Scan>)> {
        let mut e = Eye::new(b);
        let mut s = Beacon {
            step: *STEPS.get(e.u8()? as usize)?,
            leg: e.u8()?,
            flags: e.u16()?,
            pos: vec2(e.spot()?, e.spot()?),
            vel: vec2(e.tilt()?, e.tilt()?),
            hull: e.u8()?,
            hull_max: e.u8()?.min(12),
            pulse: e.frac()? * 2.0,
            need: e.frac()?,
            boss: e.frac()?,
            gates: e.u8()?,
            score: e.u32()?,
            tempo: e.tilt()? * 2.0,
            pod: None,
            drift: Vec2::ZERO,
            marks: [Vec2::ZERO; MARKS],
            marked: 0,
            form: Form::Own,
        };
        s.marked = e.u8()?;
        if s.marked as usize > MARKS {
            return None;
        }
        for k in 0..s.marked as usize {
            s.marks[k] = vec2(e.spot()?, e.spot()?);
        }
        if s.has(flag::POD) {
            s.pod = Some((vec2(e.spot()?, e.spot()?), e.frac()?, e.frac()?));
        }
        if s.has(flag::DOWN) {
            s.drift = vec2(e.tilt()?, e.tilt()?);
        }
        let scan = if s.has(flag::SCAN) {
            let q = |v: u8| v as f32 / 255.0 * 1.2 - 0.1;
            let mut c = Scan::default();
            for _ in 0..e.u8()? {
                c.foes.push((vec2(q(e.u8()?), q(e.u8()?)), e.frac()?, e.u8()?));
            }
            for _ in 0..e.u8()? {
                c.shots.push(vec2(q(e.u8()?), q(e.u8()?)));
            }
            Some(c)
        } else {
            None
        };
        s.form = Form::from_id(e.u8().unwrap_or(0));
        Some((s, scan))
    }
}

// ───────────────────────────── lo que se lleva entre dos ─────────────────────────────

/// El que cayó: viaja en su cápsula por el mundo del otro.
#[derive(Default)]
pub struct Fallen {
    pub t: f32,
    /// Lo que empuja con el dedo.
    pub push: Vec2,
    /// Lo último que se vio de aquel lado.
    pub scan: Scan,
}

pub struct Duo {
    pub wire: Wire,
    /// El que lleva la agenda: el del número más chico.
    pub host: bool,
    /// Ya van volando (si no, todavía están en la sala).
    pub on: bool,
    pub mate: Beacon,
    /// Dónde va el otro, sin saltos.
    pub at: Vec2,
    /// Lo que él y yo tenemos que hacer a la vez: para mí espera lo que tarda en llegarle.
    later: Vec<(f64, Msg)>,
    pub leg: u8,

    // ── entre escenario y escenario ──
    /// Las que pidió él y lo que ya le di; las que pedí yo.
    pub wish: Vec<Upgrade>,
    pub asked: Vec<Upgrade>,
    pub given: bool,
    pub got: bool,
    /// Las rutas ya están en la mesa, y ya se eligió una.
    pub routed: bool,
    picked: bool,

    // ── en vuelo ──
    /// Terminé mis oleadas.
    pub edge: bool,
    pub agenda: VecDeque<(f32, Kind)>,
    /// Los retos del escenario anterior.
    last: Vec<Kind>,
    /// Ya mandé uno y todavía va en camino.
    coming: f32,
    /// Al siguiente le faltan unos segundos.
    soon: bool,
    /// Qué tan cerrada está la noche del faro (0 a 1).
    pub veil: f32,
    /// Lleva un rato esperando turno.
    pub stale: f32,
    pub dare: Option<Running>,
    /// Descanso entre un reto y el siguiente.
    pub rest: f32,
    pub inbound: VecDeque<(f32, Leak)>,
    pub leak_cd: f32,
    pub gates: u8,

    // ── la caída ──
    pub fallen: Option<Fallen>,
    /// Viene una cápsula y todavía no hay dónde ponerla.
    pub falling: bool,
    pub pod: Option<Pod>,

    // ── el jefe ──
    pub aid: f32,
    pub aid_t: f32,
    /// Balas del otro que faltan por entrar: (cuánto pega cada una, cuántas).
    pub help: VecDeque<f32>,
    pub help_t: f32,
    /// Su mitad estaba tumbada en el cuadro anterior, y ya se avisó que las dos lo están.
    pub their_out: bool,
    pub told_both: bool,
    /// Cuándo soltó cada quien su Pulso contra el último latido.
    pub beat: (f32, f32),
    pub soul: Option<Box<Soul>>,
    /// Los dos van ya por el último latido.
    at_last: bool,
    /// El silencio: 0 todavía no, 1 ya viene, 2 ahora.
    hush: u8,
    /// Qué tan rápido quiero yo que corra el tiempo.
    pub tempo: f32,

    // ── la pausa y la línea ──
    /// Quién detuvo el juego.
    pub paused_by: bool,
    pub quiet: f32,
    /// Lo último que me dijo y lo último que le dije: (carril, segundos).
    pub told: Option<(u8, f32)>,
    /// Destello de su Pulso en mi mundo, y del mío yéndose.
    pub came: f32,
    pub went: f32,
    pub tale: Tale,
    pub theirs: Tale,
    /// Lo que ya se explicó una vez, y lo que se está diciendo ahora.
    pub taught: u32,
    pub say: Option<(String, String, f32)>,
}

impl Duo {
    /// Hay un reto en curso, en camino o a punto de salir.
    fn about(&self) -> bool {
        self.dare.is_some() || self.coming > 0.0 || self.stale > 0.0 || self.soon
    }

    pub fn new(wire: Wire) -> Duo {
        Duo {
            wire,
            host: false,
            on: false,
            mate: Beacon::default(),
            at: vec2(0.2, 0.5),
            later: Vec::new(),
            leg: 0,
            wish: Vec::new(),
            asked: Vec::new(),
            given: false,
            got: false,
            routed: false,
            picked: false,
            edge: false,
            agenda: VecDeque::new(),
            last: Vec::new(),
            coming: 0.0,
            soon: false,
            veil: 0.0,
            stale: 0.0,
            dare: None,
            rest: 0.0,
            inbound: VecDeque::new(),
            leak_cd: 0.0,
            gates: 0,
            fallen: None,
            falling: false,
            pod: None,
            aid: 0.0,
            aid_t: 0.0,
            help: VecDeque::new(),
            help_t: 0.0,
            their_out: false,
            told_both: false,
            beat: (-9.0, -9.0),
            soul: None,
            at_last: false,
            hush: 0,
            tempo: 1.0,
            paused_by: false,
            quiet: 0.0,
            told: None,
            came: 0.0,
            went: 0.0,
            tale: Tale::default(),
            theirs: Tale::default(),
            taught: 0,
            say: None,
        }
    }

    /// Partida nueva con la misma línea.
    fn reset(&mut self) {
        let wire = std::mem::replace(
            &mut self.wire,
            Wire::new(Box::new(crate::red::pair(0.0, 0.0, 0.0).0), 1, 0),
        );
        let (mate, host) = (self.mate, self.host);
        *self = Duo {
            mate,
            host,
            on: true,
            ..Duo::new(wire)
        };
    }

    pub fn name(&self) -> &'static str {
        self.wire.peer.as_ref().map_or("NADIE", |p| pilot_name(p.name))
    }

    pub fn send(&mut self, m: Msg) {
        self.wire.post(m.pack());
    }

    /// A los dos a la vez: a él por la línea, y a mí cuando ya le haya llegado.
    pub fn both(&mut self, m: Msg) {
        self.send(m.clone());
        let at = self.wire.now + self.wire.trip() as f64 * 0.5;
        self.later.push((at, m));
    }

    /// Le toca elegir la ruta: una vez cada uno.
    pub fn my_turn(&self) -> bool {
        self.host == (self.leg % 2 == 0)
    }

    /// Un cuadro de la línea. Devuelve los recados que ya hay que atender, en orden.
    fn pump(&mut self, dt: f32, state: &[u8]) -> Vec<Msg> {
        self.wire.update(dt, state);
        let mut v = Vec::new();
        while let Some(b) = self.wire.next() {
            match Msg::unpack(&b) {
                Some(m) => v.push(m),
                None if DEBUG => println!("recado que no se entiende: {:?}", b.first()),
                None => {}
            }
        }
        let now = self.wire.now;
        let mut i = 0;
        while i < self.later.len() {
            if self.later[i].0 <= now {
                v.push(self.later.remove(i).1);
            } else {
                i += 1;
            }
        }
        if let Some(b) = self.wire.news() {
            if let Some((s, scan)) = Beacon::unpack(&b) {
                self.mate = s;
                if let (Some(f), Some(c)) = (&mut self.fallen, scan) {
                    f.scan = c;
                }
            }
        }
        // su nave se sigue moviendo entre una noticia y la siguiente
        let ahead = self.mate.pos + self.mate.vel * (self.wire.silence().min(0.15) + self.wire.trip() * 0.5);
        self.at += (ahead - self.at) * (1.0 - (-18.0 * dt).exp());
        self.quiet = self.wire.silence();
        self.came = (self.came - dt).max(0.0);
        self.went = (self.went - dt).max(0.0);
        if let Some(s) = &mut self.say {
            s.2 -= dt;
            if s.2 <= 0.0 {
                self.say = None;
            }
        }
        if let Some((_, t)) = &mut self.told {
            *t -= dt;
            if *t <= 0.0 {
                self.told = None;
            }
        }
        v
    }
}

impl Game {
    // ───────────────────────── preguntas ─────────────────────────

    /// ¿Van dos en esta partida?
    pub fn duo_on(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.on)
    }

    /// El otro anda del otro lado de una grieta.
    pub fn mate_away(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.on && d.mate.has(flag::RIFT))
    }

    /// Al otro todavía le falta doblar la nave de papel.
    pub fn mate_folds(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.on && d.mate.has(flag::FOLD))
    }

    pub fn mate_name(&self) -> &'static str {
        self.duo.as_ref().map_or("NADIE", |d| d.name())
    }

    /// El otro está volando ahora mismo y puede recibir lo que le mande.
    pub fn mate_flying(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| {
            let m = &d.mate;
            d.on && (Step::Fly..=Step::Clear).contains(&m.step)
                && m.has(flag::ALIVE)
                && !m.has(flag::DOWN | flag::RIFT | flag::PICK)
        })
    }

    /// Está en un apuro y yo tengo con qué ayudarle.
    pub fn mate_calls(&self) -> bool {
        self.mode == Mode::Play
            && self.pulse >= 1.0
            && !self.pulse_stays()
            && self
                .duo
                .as_ref()
                .is_some_and(|d| d.on && !d.mate.has(flag::DOWN) && (d.mate.need > 0.55 || d.mate.has(flag::CALL)))
    }

    pub fn duo_fallen(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.fallen.is_some())
    }

    /// El mundo se detiene: se perdió la señal.
    pub fn duo_lost_signal(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.on && d.quiet > LOST)
    }

    /// Hay un reto en curso o está por empezar: que nadie más empiece nada.
    pub fn duo_hush(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| {
            // (y un respiro, para leer cómo salió el que acaba de terminar)
            let mine = d.about() || d.rest > 2.4 || d.pod.is_some() || d.falling;
            d.on && (mine || d.mate.has(flag::HUSH | flag::DOWN))
        })
    }

    /// Un reto de verdad en la pantalla (no se recogen tarjetas a la mitad).
    pub fn duo_busy(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.dare.is_some() || d.pod.is_some())
    }

    /// Aquí se puede empezar un reto o soltar una cápsula.
    fn duo_calm(&self) -> bool {
        self.mode == Mode::Play
            && self.alive
            && self.stage == Stage::Waves
            && !self.nest.busy()
            && !self.rift.on()
            && self.x.pocket <= 0.0
            && self.x.shop.is_none()
            && self.x.portal.is_none()
            && self.x.friend.is_none()
            && self.coraza.hunt <= 0.0
            && self.coraza.raid.is_none()
            && self.events.is_empty()
            // (una tarjeta que nadie recoge no puede tener esperando al otro)
            && self.cards.iter().all(|c| c.t > 9.0)
            && !self
                .foes
                .iter()
                .any(|f| matches!(f.role, Role::Nemesis | Role::Elite | Role::Colossus | Role::Smuggler))
    }

    /// Qué es lo que no deja empezar (solo para las pruebas).
    fn duo_why(&self) -> String {
        let foes: Vec<u8> = self
            .foes
            .iter()
            .filter(|f| f.role != Role::Grunt)
            .map(|f| f.role as u8)
            .collect();
        format!(
            "vivo {} nido {} grieta {} bolsillo {} tienda {} portal {} amigo {} caza {} robo {} eventos {:?} tarjetas {} naves {foes:?}",
            self.alive,
            self.nest.busy(),
            self.rift.on(),
            self.x.pocket > 0.0,
            self.x.shop.is_some(),
            self.x.portal.is_some(),
            self.x.friend.is_some(),
            self.coraza.hunt > 0.0,
            self.coraza.raid.is_some(),
            self.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
            self.cards.len(),
        )
    }

    /// Me detuve a mirar: el mirador, o el silencio después del último latido.
    pub fn stands_still(&self) -> bool {
        use crate::corazon::Step as H;
        self.events.iter().any(|e| e.kind == Ev::Vista && e.t > 0.6)
            || self.heart().is_some_and(|h| matches!(h.step, H::Hush | H::Gone))
    }

    fn duo_step(&self) -> Step {
        let Some(d) = &self.duo else { return Step::Lobby };
        if !d.on {
            return Step::Lobby;
        }
        match self.mode {
            Mode::Title => Step::Lobby,
            Mode::Over => Step::Over,
            Mode::Pick if self.mid_pick => self.duo_flight(d),
            Mode::Pick => match self.pick {
                PickKind::Upgrade | PickKind::Power | PickKind::Kin | PickKind::Ship | PickKind::Call => Step::Card,
                PickKind::Gift => Step::Gift,
                PickKind::Wait => Step::Wait,
                PickKind::Route => Step::Route,
            },
            Mode::Play => self.duo_flight(d),
        }
    }

    fn duo_flight(&self, d: &Duo) -> Step {
        match self.stage {
            Stage::Intro | Stage::Waves if d.edge => Step::Edge,
            Stage::Intro | Stage::Waves => Step::Fly,
            Stage::Warning => Step::Boss,
            Stage::Boss => match self.half() {
                Some(h) if h.asleep() => Step::Sealed,
                Some(_) => Step::Half,
                None => Step::Boss,
            },
            Stage::Clear => Step::Clear,
        }
    }

    /// Lo que le queda al jefe, sea cual sea (0..1).
    pub fn boss_left(&self) -> f32 {
        if self.stage != Stage::Boss {
            return 1.0;
        }
        if let Some(b) = self.titan_bar() {
            return b.fill.unwrap_or(1.0).clamp(0.0, 1.0);
        }
        if let Some(b) = &self.boss {
            let (hp, max) = b.hp();
            return (hp / max.max(0.1)).clamp(0.0, 1.0);
        }
        self.forged_foe().map_or(1.0, |f| {
            let s = &f.ship;
            let body = s.stats.count as f32 / s.max_count.max(1) as f32;
            let core = (s.root.hp / s.root.max_hp.max(0.1)).clamp(0.0, 1.0);
            (0.5 * body + 0.5 * core).clamp(0.0, 1.0)
        })
    }

    // ───────────────────────── lo que cuento de mí ─────────────────────────

    fn duo_beacon(&self) -> (Beacon, Option<Scan>) {
        let Some(d) = &self.duo else {
            return (Beacon::default(), None);
        };
        let b = self.bounds.max(Vec2::ONE);
        let mut flags = 0;
        let mut set = |f: u16, on: bool| {
            if on {
                flags |= f;
            }
        };
        set(flag::ALIVE, self.alive);
        set(flag::CALM, self.duo_calm());
        set(flag::OUT, self.half().is_some_and(|h| h.out > 0.0));
        set(flag::DOWN, d.fallen.is_some());
        set(flag::RIFT, self.rift.on() || self.nest.busy() || self.x.pocket > 0.0);
        set(flag::LAND, self.stage == Stage::Intro);
        set(flag::FOLD, self.page_open());
        set(flag::PICK, self.mode == Mode::Pick);
        set(flag::HUSH, d.about());
        set(flag::VISTA, self.stands_still());
        let last = self.heart().is_some_and(|h| h.step == crate::corazon::Step::Last);
        set(flag::LAST, last);
        set(flag::CALL, self.wants_mate_pulse());
        set(flag::READY, self.sala.as_ref().is_some_and(|s| s.ready));
        let near = self
            .ebullets
            .iter()
            .filter(|e| e.pos.distance_squared(self.player) < 52.0 * 52.0)
            .count();
        let need = near as f32 / 9.0 + if self.hull <= 1 && near > 1 { 0.3 } else { 0.0 };
        let (mut marks, mut marked) = ([Vec2::ZERO; MARKS], 0);
        for f in self.foes.iter().filter(|f| f.lock.marked() && !f.ship.dead).take(MARKS) {
            marks[marked as usize] = f.ship.pos / b;
            marked += 1;
        }
        let s = Beacon {
            step: self.duo_step(),
            leg: d.leg,
            flags,
            pos: self.player / b,
            vel: self.pvel / b,
            hull: self.hull.max(0) as u8,
            hull_max: self.hull_max.max(0) as u8,
            pulse: self.pulse,
            need: if self.alive { need.min(1.0) } else { 0.0 },
            boss: self.boss_left(),
            gates: d.gates,
            score: self.score.min(u32::MAX as u64) as u32,
            tempo: d.tempo,
            marks,
            marked,
            form: self.run.form,
            pod: d
                .pod
                .as_ref()
                .map(|p| (p.pos / b, (p.air / p.full).clamp(0.0, 1.0), p.k.clamp(0.0, 1.0))),
            drift: d.fallen.as_ref().map_or(Vec2::ZERO, |f| f.push),
        };
        // el que cayó en mi mundo necesita ver mi mundo
        let scan = d.pod.is_some().then(|| {
            let mut c = Scan::default();
            for f in self.foes.iter().filter(|f| !f.ship.dead).take(36) {
                c.foes
                    .push((f.ship.pos / b, (f.ship.reach / 80.0).min(1.0), f.ship.theme.ramp as u8));
            }
            if let Some(j) = &self.boss {
                let mut v = Vec::new();
                j.bodies(&mut v);
                c.foes.extend(
                    v.iter()
                        .take(12)
                        .map(|(p, r)| (*p / b, (*r / 80.0).min(1.0), Ramp::Red as u8)),
                );
            }
            c.shots = self.ebullets.iter().take(130).map(|e| e.pos / b).collect();
            c
        });
        (s, scan)
    }

    /// Hay algo que solo un Pulso resuelve, y el que sirve es el suyo.
    fn wants_mate_pulse(&self) -> bool {
        self.duo_on() && self.heart().is_some_and(|h| h.wants_pulse(self.player, self.bounds)) && !self.pulse_stays()
    }

    // ───────────────────────── cada cuadro ─────────────────────────

    /// Corre siempre, también en pausa y eligiendo tarjetas: si no, se cortaría la línea.
    pub fn update_duo(&mut self, dt: f32) {
        self.real = dt;
        if self.duo.is_none() {
            return;
        }
        let (me, scan) = self.duo_beacon();
        let state = me.pack(scan.as_ref());
        let Some(d) = &mut self.duo else { return };
        let msgs = d.pump(dt, &state);
        for m in msgs {
            self.duo_hear(m);
        }
        if self.sala.is_some() {
            self.update_sala(dt);
            return;
        }
        let Some(d) = &mut self.duo else { return };
        if !d.on {
            return;
        }
        if d.wire.peer.as_ref().is_none_or(|p| p.gone) {
            self.fly_alone();
            return;
        }
        self.duo_flow();
        if !self.paused && !self.duo_lost_signal() && self.mode == Mode::Play {
            self.duo_agenda(dt);
        }
    }

    /// El otro se fue: el viaje sigue, solo.
    pub fn fly_alone(&mut self) {
        self.drop_dare();
        let Some(mut d) = self.duo.take() else { return };
        d.wire.hang_up();
        if !d.on {
            self.sala = None;
            return;
        }
        self.paused = false;
        self.sala = None;
        if self.mode == Mode::Over {
            return;
        }
        self.note("sigue solo");
        self.banner("SIGUES POR TU CUENTA", format!("{} YA NO ESTÁ", d.name()), Ramp::Steel);
        for f in self.foes.iter_mut().filter(|f| f.lock != Lock::None) {
            // sin el otro no hay quien abra ningún candado
            f.lock = Lock::None;
        }
        if d.fallen.is_some() {
            self.duo_rise();
        }
        if let Some(h) = self.half_mut() {
            // y su mitad del jefe se va con él
            h.lonely = true;
            h.wake();
        }
        let stuck = match self.pick {
            PickKind::Gift | PickKind::Wait => true,
            PickKind::Route => self.routes.is_empty(),
            _ => false,
        };
        if self.mode == Mode::Pick && stuck {
            self.offer_routes();
        }
    }

    // ───────────────────────── de una etapa a la otra ─────────────────────────

    /// Los dos listos en la sala: partida nueva para cada uno.
    pub fn duo_start(&mut self) {
        let Some(d) = &mut self.duo else { return };
        d.host = d.wire.peer.as_ref().is_some_and(|p| d.wire.me < p.id);
        d.reset();
        self.sala = None;
        self.paused = false;
        self.note("empieza entre dos");
        self.start();
        if DEBUG {
            self.duo_drill();
        }
    }

    /// Para las pruebas: con `PULSO_PASOS=5` los dos empiezan como si ya llevaran cinco escenarios.
    fn duo_drill(&mut self) {
        let Some(n) = std::env::var("PULSO_PASOS").ok().and_then(|v| v.parse::<u8>().ok()) else {
            return;
        };
        let star = |z: &Zone| matches!(z, Zone::Nova | Zone::Hole);
        self.run.cleared = n as u32;
        self.run.visited = ZONES.iter().copied().filter(|z| !star(z)).take(n as usize).collect();
        for _ in 0..n as usize * 8 / 5 {
            if let Some(u) = offer(&self.run.taken, 1, 0.3).first().copied() {
                self.apply_upgrade(u);
            }
        }
        if let Some(d) = &mut self.duo {
            d.leg = n;
        }
    }

    /// Ya elegí lo mío: le digo qué me sirve y paso a elegir lo suyo.
    pub fn duo_after_cards(&mut self) {
        let have = {
            let mut v = self.run.taken.clone();
            if self.hull_max >= crate::coraza::HULL_TOP {
                v.extend([Upgrade::Hull; 2]);
            }
            v
        };
        let mut list = offer(&have, 3, 0.10 * self.run.cleared as f32);
        list.truncate(3);
        while list.len() < 3 {
            // un pacto no se le regala a nadie: si ya tiene todo, se repite algo útil
            list.push([Upgrade::Trigger, Upgrade::Power, Upgrade::Resonance][list.len()]);
        }
        let Some(d) = &mut self.duo else { return };
        d.asked = list.clone();
        d.given = false;
        d.got = false;
        d.routed = false;
        d.send(Msg::Wish(list));
        self.pick = PickKind::Gift;
        self.pick_t = 0.0;
        self.offers.clear();
        self.mode = Mode::Pick;
        self.pad.drag_id = None;
        self.duo_flow();
    }

    /// Le doy una de las que pidió.
    pub fn duo_give(&mut self, i: usize) {
        let Some(d) = &mut self.duo else { return };
        let Some(u) = d.wish.get(i).copied() else { return };
        d.send(Msg::Gift(i as u8));
        d.given = true;
        d.wish.clear();
        let who = d.name();
        self.offers.clear();
        self.pick = PickKind::Wait;
        self.pick_t = 0.0;
        self.snd(Sfx::Choose);
        self.duo_say(format!("LE DISTE {} A {who}", u.name()));
    }

    /// Elijo la ruta por los dos, si me toca.
    pub fn duo_pick(&mut self, i: usize) {
        let ok = i < self.routes.len();
        let Some(d) = &mut self.duo else { return };
        if !ok || !d.my_turn() || d.picked {
            self.snd(Sfx::Deny);
            return;
        }
        d.picked = true;
        d.both(Msg::Pick(i as u8));
        self.snd(Sfx::Choose);
    }

    /// Cuántas naves mandan las oleadas: con un reto encima, menos.
    pub fn duo_crowd(&self) -> f32 {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return 1.0;
        };
        if d.pod.is_some() || d.falling {
            return 0.0;
        }
        match &d.dare {
            Some(Running::Volley(_)) => 0.35,
            Some(Running::Locks(_)) => 0.30,
            Some(Running::Gates(_)) => 0.60,
            Some(Running::Ball(_)) => 0.55,
            Some(Running::Cannon(_)) => 0.35,
            Some(Running::Dark(_)) => 0.0,
            None if d.edge => 0.75,
            None => 0.92,
        }
    }

    /// Él ya terminó con su jefe y le está pegando al mío.
    pub fn mate_helps(&self) -> bool {
        self.duo
            .as_ref()
            .is_some_and(|d| d.on && d.mate.leg == d.leg && d.mate.step == Step::Sealed)
    }

    /// Lo que avanza solo cuando los dos ya llegaron.
    fn duo_flow(&mut self) {
        let Some(d) = &self.duo else { return };
        let mate = d.mate;
        let level = mate.leg == d.leg;
        if self.mode == Mode::Pick && !self.mid_pick {
            match self.pick {
                PickKind::Gift if self.offers.is_empty() && !d.wish.is_empty() => {
                    self.offers = d.wish.clone();
                    self.pick_t = 0.0;
                    self.snd(Sfx::Card);
                }
                PickKind::Wait if d.my_turn() && !d.routed && d.given && d.got && level && mate.step == Step::Wait => {
                    self.table_routes();
                }
                _ => {}
            }
        }
    }

    /// Me toca a mí poner las rutas en la mesa.
    fn table_routes(&mut self) {
        self.offer_routes_now();
        if let Some(z) = DEBUG.then(|| crate::bot::zone_named("PULSO_LUGAR")).flatten() {
            for r in self.routes.iter_mut() {
                r.zone = z;
                r.boss = crate::forja::plan(z, self.run.cleared, false, self.run.lap);
            }
        }
        let wild = self
            .routes
            .iter()
            .any(|r| r.zone == Zone::Wild)
            .then(|| Box::new(crate::mundo::world()));
        let list = self.routes.clone();
        // hasta que las vean los dos, se sigue esperando
        self.pick = PickKind::Wait;
        if let Some(d) = &mut self.duo {
            d.routed = true;
            d.both(Msg::Routes(list, wild));
        }
    }

    /// Terminé mis oleadas. `true` cuando ya se puede llamar al jefe.
    pub fn duo_edge(&mut self) -> bool {
        let Some(d) = self.duo.as_mut().filter(|d| d.on) else {
            return true;
        };
        if d.dare.is_some() || d.pod.is_some() || d.falling || d.coming > 0.0 || !d.inbound.is_empty() {
            return false;
        }
        // con un reto pendiente, primero el reto (si no se tarda demasiado)
        if d.host && !d.agenda.is_empty() && self.stage_t < waves_len(self.run.zone) + 22.0 {
            return false;
        }
        if d.mate.has(flag::HUSH) || d.mate.has(flag::DOWN) {
            return false;
        }
        d.agenda.clear();
        d.stale = 0.0;
        d.edge = true;
        d.mate.leg == d.leg && d.mate.step >= Step::Edge
    }

    /// Lo que cambia en un escenario cuando se cruza entre dos.
    pub fn duo_zone(&mut self) {
        let Some(d) = self.duo.as_mut().filter(|d| d.on) else {
            return;
        };
        d.leg = d.leg.wrapping_add(1);
        d.edge = false;
        d.routed = false;
        d.picked = false;
        d.their_out = false;
        d.told_both = false;
        d.stale = 0.0;
        d.dare = None;
        d.rest = 0.0;
        d.inbound.clear();
        d.gates = 0;
        d.pod = None;
        d.falling = false;
        d.aid = 0.0;
        d.help.clear();
        d.at_last = false;
        d.hush = 0;
        d.beat = (-9.0, -9.0);
        let star = matches!(self.run.zone, Zone::Nova | Zone::Hole);
        d.agenda = if star || !d.host {
            VecDeque::new()
        } else {
            agenda(d.leg, self.run.zone, &d.last)
        };
        if !d.agenda.is_empty() {
            d.last = d.agenda.iter().map(|k| k.1).collect();
        }
        // el mirador y las grietas llegan para los dos a la vez, y un coloso se tragaría a uno solo.
        // De lo demás quedan dos turnos: lo que no puede faltar y lo que traía el lugar
        let mut must = Vec::new();
        let mut rest = Vec::new();
        let mut elite = false;
        for (_, e) in std::mem::take(&mut self.schedule) {
            match e {
                Ev::Vista | Ev::Rift | Ev::Colossus | Ev::Portal => {}
                Ev::Elite => elite = true,
                Ev::Nemesis | Ev::Merchant => must.push(e),
                _ => rest.push(e),
            }
        }
        let n = ALONE.len().saturating_sub(must.len()).min(rest.len());
        rest.truncate(n);
        rest.extend(must);
        self.schedule = ALONE.into_iter().zip(rest).collect();
        if elite && d.leg > 1 {
            self.schedule
                .insert(1.min(self.schedule.len()), (ALONE[0] + 3.0, Ev::Elite));
        }
        if self.run.zone == Zone::Heart {
            self.send_soul();
        }
    }

    /// El que lleva la agenda abre el siguiente reto cuando los dos tienen las manos libres.
    fn duo_agenda(&mut self, dt: f32) {
        let calm = self.duo_calm();
        let tear = self.can_tear();
        let away = self.rift.on() || self.events.iter().any(|e| e.kind == Ev::Vista);
        let Some(d) = &mut self.duo else { return };
        d.rest = (d.rest - dt).max(if away { 3.5 } else { 0.0 });
        d.coming = (d.coming - dt).max(0.0);
        let night = matches!(d.dare, Some(crate::cruces::Running::Dark(_))) as u8 as f32;
        d.veil += (night - d.veil) * (1.0 - (-2.2 * dt).exp());
        d.soon = d.host && self.stage == Stage::Waves && d.agenda.front().is_some_and(|k| self.stage_t > k.0 - 5.0);
        if !d.host || d.dare.is_some() || d.pod.is_some() || d.falling || d.fallen.is_some() {
            d.stale = 0.0;
            let waited = !d.host && d.dare.is_none() && d.mate.has(flag::HUSH) && !calm;
            if DEBUG && waited && (self.clock / 6.0).floor() != ((self.clock - dt as f64) / 6.0).floor() {
                self.note(&format!("me esperan: etapa {} {}", self.stage as u8, self.duo_why()));
            }
            return;
        }
        let Some(&(at, kind)) = d.agenda.front() else {
            d.stale = 0.0;
            return;
        };
        let due = self.stage == Stage::Waves && self.stage_t > at && d.rest <= 0.0;
        if !due || d.mate.leg != d.leg || !matches!(d.mate.step, Step::Fly | Step::Edge) {
            d.stale = 0.0;
            return;
        }
        d.stale += dt;
        // (y que el otro ya haya terminado el anterior)
        let free = d.mate.has(flag::CALM) && !d.mate.has(flag::HUSH);
        let ready = calm && free && (kind != Kind::Rift || tear);
        if !ready {
            if d.stale > 26.0 {
                // no se pudo: mejor otro día que forzarlo
                d.agenda.pop_front();
                d.stale = 0.0;
                let his = d.mate.has(flag::CALM);
                self.note(&format!("se cancela {kind:?}: el calmado {his}, yo {}", self.duo_why()));
            }
            return;
        }
        d.agenda.pop_front();
        d.stale = 0.0;
        // lo que tarda en llegar: que no salga otro ni venga el jefe mientras tanto
        d.rest = 2.0;
        d.coming = 1.0;
        let (leg, mine, his) = (d.leg, self.player.y / self.bounds.y, d.at.y);
        let dare = match kind {
            Kind::Gates => Dare::gates(leg),
            Kind::Volley => Dare::volley(leg, mine, his),
            Kind::Locks => Dare::Locks,
            Kind::Ball => Dare::ball(leg),
            Kind::Cannon => Dare::Cannon((3 + leg / 3).min(6)),
            Kind::Dark => Dare::Dark((3 + leg / 4).min(5)),
            Kind::Vista => Dare::Vista,
            Kind::Rift => Dare::Rift(self.next_world().code()),
        };
        if let Some(d) = &mut self.duo {
            d.both(Msg::Dare(dare));
        }
    }

    // ───────────────────────── recados que llegan ─────────────────────────

    fn duo_hear(&mut self, m: Msg) {
        if self.sala.is_some() || !self.duo_on() {
            // (lo demás es lo que haya quedado en camino de la partida anterior)
            if matches!(m, Msg::Go) {
                self.duo_start();
            }
            return;
        }
        let who = self.mate_name();
        match m {
            Msg::Go => {}
            Msg::Wish(v) => {
                if let Some(d) = &mut self.duo {
                    d.wish = v;
                }
            }
            Msg::Gift(i) => {
                let u = self.duo.as_mut().and_then(|d| {
                    d.got = true;
                    d.asked.get(i as usize).copied()
                });
                if let Some(u) = u {
                    self.apply_upgrade(u);
                    self.snd(Sfx::Power);
                    self.duo_say(format!("{who} TE DIO {}", u.name()));
                }
            }
            Msg::Routes(v, wild) => {
                if let Some(w) = wild {
                    crate::mundo::set(*w);
                }
                self.routes = v;
                self.pick = PickKind::Route;
                self.pick_t = 0.0;
                self.mode = Mode::Pick;
                self.pad.drag_id = None;
                self.snd(Sfx::Card);
            }
            Msg::Pick(i) => {
                if let Some(r) = self.routes.get(i as usize).copied() {
                    self.snd(Sfx::Whoosh);
                    self.enter_zone(r);
                }
            }
            Msg::Dare(d) => self.start_dare(d),
            Msg::Leak(l) => {
                if let Some(d) = self.duo.as_mut().filter(|d| d.inbound.len() < 3 && d.fallen.is_none()) {
                    d.inbound.push_back((LEAK_WARN, l));
                }
            }
            Msg::Pulse { wide, twice } => self.mate_pulse(wide, twice),
            Msg::Tell(k) => {
                if let Some(d) = &mut self.duo {
                    d.told = Some((k, 2.4));
                    if let Some(Running::Volley(v)) = &mut d.dare {
                        v.told = Some(k);
                    }
                }
                self.snd(Sfx::Read);
            }
            Msg::Aid(secs) => {
                let dmg = secs * self.run.arms.pace() * 0.55;
                if let Some(d) = self.duo.as_mut().filter(|d| d.help.len() < 24) {
                    // en balas que se ven venir, no de golpe
                    for _ in 0..2 {
                        d.help.push_back(dmg * 0.5);
                    }
                }
            }
            Msg::Key => self.unlock(),
            Msg::Fell => self.mate_fell(),
            Msg::Saved => self.duo_rise(),
            Msg::Lost => self.duo_lose(),
            Msg::Both => self.halves_meet(),
            Msg::Pause(on) => {
                if self.mode == Mode::Play && self.paused != on {
                    self.paused = on;
                    if let Some(d) = &mut self.duo {
                        d.paused_by = on;
                    }
                }
            }
            Msg::Soul(s) => {
                if let Some(d) = &mut self.duo {
                    d.soul = Some(s);
                }
            }
            Msg::Beat => {
                let now = self.time;
                if let Some(d) = &mut self.duo {
                    d.beat.1 = now;
                }
                self.snd(Sfx::Charge);
            }
            Msg::Hush => {
                if let Some(d) = &mut self.duo {
                    d.hush = 2;
                }
            }
            Msg::Tale(t) => {
                if let Some(d) = &mut self.duo {
                    d.theirs = t;
                }
            }
            Msg::Ball { y, vy, n } => self.ball_back(y, vy, n),
            Msg::Rally(won) => self.rally_over(won),
        }
    }

    /// Una línea corta sobre lo que acaba de pasar entre los dos.
    pub fn duo_say(&mut self, s: String) {
        if let Some(d) = &mut self.duo {
            d.say = Some((s, String::new(), 3.2));
        }
    }

    /// Una explicación, solo la primera vez que hace falta.
    pub fn duo_teach(&mut self, k: u32, title: &str, sub: &str) {
        // (en medio de un reto no: ya se dirá la próxima vez)
        let busy = self.duo_busy();
        if let Some(d) = self.duo.as_mut().filter(|d| !busy && d.taught & (1 << k) == 0) {
            d.taught |= 1 << k;
            d.say = Some((title.to_string(), sub.to_string(), 6.0));
        }
    }

    /// La explicación que toca mostrar: primero lo de los dos, y en medio de un reto nada más.
    pub fn tip_now(&self) -> Option<&(String, String, f32)> {
        if self.mode != Mode::Play {
            return None;
        }
        let ours = self.duo.as_ref().and_then(|d| d.say.as_ref());
        ours.or_else(|| self.tip.as_ref().filter(|_| !self.duo_busy()))
    }

    /// Quién detuvo o soltó el juego: se detiene para los dos.
    pub fn duo_paused(&mut self) {
        let on = self.paused;
        if let Some(d) = self.duo.as_mut().filter(|d| d.on) {
            d.paused_by = false;
            d.send(Msg::Pause(on));
        }
    }

    // ───────────────────────── el reloj de los dos ─────────────────────────

    /// En el agujero negro el tiempo lo mueve tu nave: hacia el centro corre y hacia afuera se
    /// devuelve. Entre dos, lo mueven a medias, y así tampoco se separan un mundo del otro.
    pub fn duo_hole_clock(&mut self, mine: f32, ruled: bool) -> f32 {
        let Some(d) = self.duo.as_mut().filter(|d| d.on) else {
            return mine;
        };
        d.tempo = if ruled { mine } else { 1.0 };
        let m = &d.mate;
        let here = m.leg == d.leg && (Step::Fly..=Step::Half).contains(&m.step) && m.has(flag::ALIVE);
        let his = if here { m.tempo } else { 0.9 };
        if !ruled {
            return mine;
        }
        let who = d.name();
        self.duo_teach(
            6,
            "EL TIEMPO AQUÍ LO MUEVEN LOS DOS",
            &format!("LO QUE HAGA {who} TAMBIÉN CORRE EL TUYO"),
        );
        // un poco más de prisa que solo: aquí hay dos relojes que ponerse de acuerdo
        (mine + his) * 0.5 + 0.12
    }

    /// Donde el tiempo solo corre si te mueves, entre dos corre si se mueve cualquiera.
    pub fn duo_still_clock(&mut self, mine: f32) -> f32 {
        let Some(d) = self.duo.as_mut().filter(|d| d.on) else {
            return mine;
        };
        d.tempo = mine;
        if !d.mate.has(flag::RIFT) || !d.mate.has(flag::ALIVE) {
            return mine;
        }
        let his = d.mate.tempo * 0.85;
        let who = d.name();
        self.duo_teach(
            5,
            "EL TIEMPO CORRE SI CUALQUIERA SE MUEVE",
            &format!("SI {who} SE MUEVE, TU MUNDO TAMBIÉN"),
        );
        mine.max(his)
    }

    // ───────────────────────── Pulso prestado ─────────────────────────

    /// ¿Tu Pulso se queda contigo? Solo cuando no hay a quién dárselo o hace falta aquí mismo.
    pub fn pulse_stays(&self) -> bool {
        !self.duo_on()
            || !self.mate_flying()
            || self.rift.on()
            || self.duo.as_ref().is_some_and(|d| d.pod.is_some())
            || self.heart().is_some_and(|h| {
                use crate::corazon::Step as H;
                match h.step {
                    H::Duel | H::Mirror | H::Still => true,
                    // mientras él siga peleando, los tuyos son para él
                    H::Last => self.duo.as_ref().is_some_and(|d| d.mate.has(flag::LAST)),
                    _ => false,
                }
            })
    }

    /// Se va para el otro mundo.
    pub fn lend_pulse(&mut self) {
        let (wide, twice) = (self.run.overload, self.run.double_wave);
        let who = self.mate_name();
        if let Some(d) = &mut self.duo {
            d.send(Msg::Pulse { wide, twice });
            d.went = 0.9;
            d.tale.pulses += 1;
        }
        let p = self.player;
        // se junta en tu nave y sale disparado hacia él
        self.parts.ring(p, Ramp::Cyan, 40, -120.0, 0.35);
        self.ring_fx(p, 60.0, 0.35, Ramp::Cyan);
        for k in 0..26 {
            let u = k as f32 / 26.0;
            self.parts.spark(
                p,
                vec2(-gen_range(260.0, 520.0), (u - 0.5) * 60.0),
                gen_range(0.25, 0.6),
                0.4,
                Ramp::Cyan,
                1 + (k % 4 == 0) as u8,
                true,
            );
        }
        self.flash_light(p, vec3(0.5, 0.95, 1.0), 120.0, 1.8, 0.4);
        self.snd(Sfx::Whoosh);
        self.snd(Sfx::Pulse);
        self.float_text(p + vec2(0.0, -14.0), format!("PULSO PARA {who}"), Ramp::Cyan);
        self.duo_teach(0, "TU PULSO ESTALLA EN SU MUNDO", "Y EL SUYO, EN EL TUYO: PÍDANSELO");
    }

    /// Llegó el suyo: estalla en tu nave.
    fn mate_pulse(&mut self, wide: bool, twice: bool) {
        if self.mode != Mode::Play || !self.alive || self.nest.busy() {
            return;
        }
        let who = self.mate_name();
        if let Some(d) = &mut self.duo {
            d.came = 1.1;
        }
        let c = self.player;
        self.pulse_ring = Some((c, 0.0, if wide { 900.0 } else { 200.0 }));
        self.second_wave = twice;
        self.push_wave(c, 2.6, 380.0);
        for (v, r) in [(380.0, MATE), (300.0, Ramp::Fire), (220.0, MATE)] {
            self.ring_fx(c, v, 0.55, r);
        }
        self.flash = self.flash.max(0.28);
        self.shake = self.shake.max(5.0);
        self.flash_light(c, vec3(1.0, 0.70, 0.25), 230.0, 2.4, 0.6);
        self.parts.burst(c, MATE, 40, 240.0, 0.6);
        self.fx.pulse(c);
        self.nova_pulse();
        self.invuln = self.invuln.max(0.7);
        self.snd(Sfx::Pulse);
        self.banner(format!("¡{who} TE CUBRE!"), "", MATE);
    }

    // ───────────────────────── caer y levantarse ─────────────────────────

    /// Te quedaste sin cascos. `true` si todavía hay quien te saque.
    pub fn duo_fall(&mut self) -> bool {
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return false;
        };
        if d.quiet > LOST {
            return false;
        }
        let alone = d.mate.has(flag::DOWN) || d.pod.is_some() || d.falling || d.mate.step == Step::Over;
        let p = self.player;
        let who = d.name();
        self.snd(Sfx::Death);
        self.alive = false;
        self.slowmo = 0.6;
        for k in 0..5 {
            self.boom(p + rand_dir() * gen_range(0.0, 10.0), 6.0 + k as f32 * 2.0, Ramp::Fire);
        }
        self.fx.slam();
        self.ebullets.clear();
        self.beams.clear();
        self.power = None;
        self.cut = 0.0;
        self.cut_foe = None;
        self.pulse_ring = None;
        let Some(d) = &mut self.duo else { return false };
        if alone {
            // cayeron los dos: no queda quien saque a nadie
            d.both(Msg::Lost);
            return true;
        }
        d.send(Msg::Fell);
        d.fallen = Some(Fallen::default());
        d.inbound.clear();
        self.drop_dare();
        self.note("cae en el mundo del otro");
        self.banner(
            format!("CAÍSTE EN EL MUNDO DE {who}"),
            "ARRASTRA PARA ACERCARTE A SU NAVE",
            MATE,
        );
        true
    }

    /// El tuyo se queda quieto mientras tú estás en el de él.
    pub fn update_fallen(&mut self, dt: f32) {
        let speed = if self.stage == Stage::Boss {
            14.0
        } else {
            self.run.zone.scroll_speed()
        };
        self.scroll_speed += (speed - self.scroll_speed) * (1.0 - (-3.0 * dt).exp());
        let pull = self.orden.arrastre * 0.05 + self.orden.dir * 0.9;
        let Some(f) = self.duo.as_mut().and_then(|d| d.fallen.as_mut()) else {
            return;
        };
        f.t += dt;
        f.push = (f.push * (1.0 - 2.6 * dt).max(0.0) + pull * if pull.length() > 0.0 { 1.0 } else { 0.0 })
            .clamp_length_max(1.0);
    }

    /// Te sacó (o te quedaste solo): de vuelta a tu mundo.
    pub fn duo_rise(&mut self) {
        if self.duo.as_mut().is_some_and(|d| d.fallen.take().is_none()) {
            return;
        }
        let who = self.mate_name();
        self.alive = true;
        self.over_t = 0.0;
        self.hull = BACK.min(self.hull_max);
        self.shield_up = self.run.shield;
        self.invuln = 3.2;
        self.player = vec2(self.bounds.x * 0.2, self.bounds.y * 0.5);
        if self.centered() {
            self.player = self.nova.core - vec2(self.bounds.y * 0.3, 0.0);
        }
        self.pvel = Vec2::ZERO;
        let p = self.player;
        for o in self.options.iter_mut().chain(self.copies.iter_mut()) {
            *o = p;
        }
        self.ebullets.clear();
        self.pulse_ring = Some((p, 0.0, 240.0));
        self.push_wave(p, 2.8, 380.0);
        self.parts.burst(p, Ramp::Cyan, 60, 240.0, 0.8);
        self.flash = self.flash.max(0.5);
        self.shake = self.shake.max(7.0);
        self.fx.pulse(p);
        self.snd(Sfx::Cry);
        if self.duo.is_some() {
            self.banner(format!("{who} TE SACÓ"), "DE VUELTA EN TU MUNDO", Ramp::Cyan);
        }
        self.note("vuelve a su mundo");
    }

    /// No se pudo: se acaba para los dos.
    fn duo_lose(&mut self) {
        if self.mode == Mode::Over {
            return;
        }
        self.note("pierden los dos");
        self.mid_pick = false;
        self.paused = false;
        self.alive = false;
        self.snd(Sfx::Death);
        self.flash = self.flash.max(0.5);
        self.enter_over();
    }

    // ───────────────────────── el reverso del otro ─────────────────────────

    /// Le mando quién soy: en el Corazón, él pelea contra mi reverso y yo contra el suyo.
    fn send_soul(&mut self) {
        let tape = &self.run.mind.tape;
        let step = (tape.len() / 180).max(1);
        let s = Soul {
            deck: self.run.taken.clone(),
            ult: self.run.ult,
            orbs: self.run.orbit.min(4) as u8,
            phoenix: self.run.phoenix || self.run.taken.contains(&Upgrade::Phoenix),
            tape: tape.iter().step_by(step).copied().take(180).collect(),
            form: self.run.form,
        };
        if let Some(d) = &mut self.duo {
            d.send(Msg::Soul(Box::new(s)));
        }
    }

    /// ¿Contra quién es el reverso?
    pub fn mate_soul(&self) -> Option<&Soul> {
        self.duo.as_ref().filter(|d| d.on)?.soul.as_deref()
    }

    /// Solté mi Pulso contra el último latido: que él se entere.
    pub fn beat_now(&mut self) {
        let now = self.time;
        if !self.heart().is_some_and(|h| h.step == crate::corazon::Step::Last) {
            return;
        }
        if let Some(d) = self.duo.as_mut().filter(|d| d.on) {
            d.beat.0 = now;
            d.send(Msg::Beat);
        }
    }

    /// El último latido solo se apaga si los dos sueltan su Pulso a la vez. `true` cuando ya.
    pub fn last_beat(&mut self, st: f32, dt: f32) -> bool {
        /// Cuánto puede adelantarse uno al otro.
        const SYNC: f32 = 1.6;
        let now = self.time;
        let who = self.mate_name();
        let Some(d) = self.duo.as_mut() else { return true };
        let there = d.mate.has(flag::LAST) || d.mate.step == Step::Clear;
        let was = std::mem::replace(&mut d.at_last, there);
        let (a, b) = d.beat;
        if !there {
            // él todavía pelea: tus balas le llegan, y tus Pulsos también
            d.aid_t += dt;
            if d.aid_t > 0.5 {
                let secs = std::mem::take(&mut d.aid_t);
                d.send(Msg::Aid(secs.min(1.0)));
            }
            self.pulse = (self.pulse + dt / 4.0).min(1.0);
            if st > 1.4 && st - dt <= 1.4 {
                self.banner(
                    "EL ÚLTIMO LATIDO",
                    format!("ESPERA A {who}: TUS BALAS Y TUS PULSOS LE LLEGAN"),
                    MATE,
                );
            }
            return false;
        }
        self.pulse = self.pulse.max(1.0);
        if !was {
            self.banner(
                "EL ÚLTIMO LATIDO",
                "ES DE LOS DOS: SUELTEN EL PULSO A LA VEZ",
                Ramp::Cyan,
            );
        }
        if DEBUG && (st * 0.2).floor() != ((st - dt) * 0.2).floor() {
            self.note(&format!(
                "latido st {st:.0} mio hace {:.1} suyo hace {:.1} pulso {:.1} aro {}",
                now - a,
                now - b,
                self.pulse,
                self.pulse_ring.is_some()
            ));
        }
        let Some(d) = self.duo.as_mut() else { return true };
        if d.hush == 2 {
            return true;
        }
        // y si no se ponen de acuerdo, al final se cansa solo
        let same = st > 1.2 && (a - b).abs() < SYNC && now - a.max(b) < SYNC;
        if d.hush == 0 && (same || st > 60.0) {
            // lo ve primero uno de los dos: que se entere el otro, para que pare a la vez
            d.hush = 1;
            d.both(Msg::Hush);
        }
        false
    }

    /// Los dos están ya frente al último latido.
    pub fn last_together(&self) -> bool {
        self.duo.as_ref().is_some_and(|d| d.on && d.at_last)
    }

    /// Él ya soltó el suyo contra el último latido y el mío todavía alcanza a llegar.
    pub fn beat_window(&self) -> Option<f32> {
        let d = self.duo.as_ref().filter(|d| d.on && d.at_last && d.hush == 0)?;
        let left = 1.6 - (self.time - d.beat.1);
        (d.beat.1 > d.beat.0 + 0.2 && left > 0.0).then_some(left)
    }

    /// Lo tocó un solo Pulso: da un salto y sigue latiendo.
    pub fn skip_beat(&mut self, at: Vec2) {
        let who = self.mate_name();
        self.shake = self.shake.max(5.0);
        self.push_wave(at, 1.8, 320.0);
        self.parts.ring(at, Ramp::Red, 40, 150.0, 0.6);
        self.snd(Sfx::Beat);
        self.float_text(
            at - vec2(0.0, 30.0),
            format!("SIGUE LATIENDO: A LA VEZ QUE {who}"),
            Ramp::Red,
        );
    }

    /// Al terminar: las cuentas de cada quien.
    pub fn duo_over(&mut self) {
        if let Some(d) = self.duo.as_mut().filter(|d| d.on) {
            d.fallen = None;
            d.pod = None;
            d.dare = None;
            d.falling = false;
            let t = d.tale;
            d.send(Msg::Tale(t));
        }
    }

    /// El otro cayó mientras andabas en otra realidad: se cierra, que te está esperando.
    pub fn duo_shut_rift(&mut self) {
        if self.rift.phase == Phase::In && self.duo.as_ref().is_some_and(|d| d.falling) {
            self.close_rift(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn again(m: &Msg) -> Msg {
        let b = m.pack();
        assert!(b.len() < crate::red::MTU - 40, "{} bytes", b.len());
        // cortado por cualquier lado no truena
        for n in 0..b.len() {
            let _ = Msg::unpack(&b[..n]);
        }
        Msg::unpack(&b).expect("se entiende")
    }

    #[test]
    fn las_tarjetas_van_y_vuelven() {
        let mut v: Vec<Upgrade> = ALL_UPGRADES.to_vec();
        v.push(Upgrade::Regression);
        for a in BOONS {
            for b in BANES {
                v.push(Upgrade::Pact(a, b));
            }
        }
        for c in v.chunks(60) {
            let Msg::Wish(w) = again(&Msg::Wish(c.to_vec())) else {
                panic!()
            };
            assert_eq!(w, c);
        }
    }

    #[test]
    fn las_rutas_van_y_vuelven_con_su_jefe_y_su_nombre() {
        use crate::sellos::{routes, seals, Table};
        macroquad::rand::srand(5);
        for n in 0..60 {
            let visited: Vec<Zone> = ZONES.iter().copied().take(n % 8).collect();
            let v = routes(&Table {
                visited: &visited,
                total: n as u32,
                known: false,
                lap: n as u32 % 2,
                missing: seals(n as u32 % 2),
            });
            let Msg::Routes(w, none) = again(&Msg::Routes(v.clone(), None)) else {
                panic!()
            };
            assert!(none.is_none());
            assert_eq!(v.len(), w.len());
            for (a, b) in v.iter().zip(&w) {
                assert!(a.zone == b.zone && a.modi == b.modi && a.boss.kind == b.boss.kind);
                assert_eq!(a.boss.name, b.boss.name);
                assert_eq!(in_english(a.boss.name), in_english(b.boss.name));
            }
        }
    }

    #[test]
    fn el_mundo_inventado_llega_igual() {
        macroquad::rand::srand(9);
        crate::mundo::invent(&crate::mente::Mente::new());
        let w = crate::mundo::world();
        let r = Route {
            zone: Zone::Wild,
            modi: Modifier::Loot,
            boss: crate::forja::plan(Zone::Wild, 4, false, 0),
        };
        let Msg::Routes(_, Some(x)) = again(&Msg::Routes(vec![r], Some(Box::new(w)))) else {
            panic!()
        };
        assert_eq!((w.name, w.blurb, w.boss_name), (x.name, x.blurb, x.boss_name));
        assert_eq!((w.genes, w.a, w.b, w.e, w.seed), (x.genes, x.a, x.b, x.e, x.seed));
        assert!(w.events == x.events && w.bosses == x.bosses && w.ramp == x.ramp);
    }

    #[test]
    fn el_estado_va_y_vuelve_con_la_foto() {
        let s = Beacon {
            step: Step::Half,
            leg: 5,
            flags: flag::ALIVE | flag::DOWN | flag::OUT,
            pos: vec2(0.31, 0.72),
            vel: vec2(-0.4, 0.9),
            hull: 2,
            hull_max: 6,
            pulse: 1.4,
            need: 0.6,
            boss: 0.25,
            gates: 2,
            score: 123_456,
            pod: Some((vec2(0.5, 0.4), 0.7, 0.2)),
            drift: vec2(0.5, -0.5),
            tempo: -0.8,
            marks: [vec2(0.9, 0.2); MARKS],
            marked: 3,
            form: Form::Throne,
        };
        let scan = Scan {
            foes: (0..48).map(|i| (vec2(i as f32 / 48.0, 0.5), 0.3, 5)).collect(),
            shots: (0..130).map(|i| vec2(0.5, i as f32 / 130.0)).collect(),
        };
        let b = s.pack(Some(&scan));
        assert!(b.len() < 700, "{}", b.len());
        // una versión anterior no manda en qué nave viene: se queda con la de siempre
        assert_eq!(Beacon::unpack(&b[..b.len() - 1]).unwrap().0.form, Form::Own);
        for n in 0..b.len() {
            let _ = Beacon::unpack(&b[..n]);
        }
        let (t, c) = Beacon::unpack(&b).unwrap();
        assert_eq!(
            (t.step, t.leg, t.hull, t.hull_max, t.gates, t.score),
            (Step::Half, 5, 2, 6, 2, 123_456)
        );
        assert!(t.has(flag::DOWN) && t.has(flag::OUT) && t.has(flag::POD));
        assert_eq!(t.form, Form::Throne);
        assert!((t.pos - s.pos).length() < 0.001 && (t.pulse - 1.4).abs() < 0.01);
        assert!((t.drift - s.drift).length() < 0.02 && (t.tempo + 0.8).abs() < 0.02);
        assert!(t.marks().len() == 3 && (t.marks()[2] - vec2(0.9, 0.2)).length() < 0.001);
        let c = c.unwrap();
        assert!(c.foes.len() == 48 && c.shots.len() == 130);
        assert!((c.shots[65].y - 0.5).abs() < 0.01);
    }

    #[test]
    fn quien_soy_cabe_en_un_recado() {
        let s = Soul {
            deck: vec![Upgrade::Cannon; 40],
            ult: Some(Ult::Lava),
            orbs: 3,
            phoenix: true,
            tape: (0..180).map(|i| vec2(0.2, i as f32 / 180.0)).collect(),
            form: Form::Paper,
        };
        let Msg::Soul(t) = again(&Msg::Soul(Box::new(s.clone()))) else {
            panic!()
        };
        assert_eq!((&t.deck, t.ult, t.orbs, t.phoenix), (&s.deck, s.ult, 3, true));
        assert_eq!((t.tape.len(), t.form), (180, Form::Paper));
    }

    #[test]
    fn los_nombres_se_saben_decir_en_ingles() {
        for n in 0..NAMES.len() as u16 {
            let es = pilot_tag(n + 24 * 32);
            assert_ne!(in_english(&es), "", "{es}");
            assert!(pilot_name(n).chars().count() <= 8);
        }
        crate::idioma::set_lang(crate::idioma::Lang::En);
        assert_eq!(&*crate::idioma::tr(&pilot_tag(24 * 32)), "FALCON 42");
    }
}
