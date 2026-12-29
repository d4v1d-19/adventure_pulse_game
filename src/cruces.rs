//! Los retos entre dos: cosas que en un mundo no se pueden resolver sin el otro.
//!
//! * **Puertas.** El hueco de tu muro está a la altura a la que vuela él, y el del suyo a la tuya.
//!   Se cruzan volando a la par... o al revés, si el muro es un espejo.
//! * **A ciegas.** Tus láseres solo se ven en su pantalla. Él toca el carril bueno para avisarte.
//! * **Candados.** Tu guardián no recibe daño hasta que él rompa la llave, que anda en su mundo.
//! * **El núcleo viajero.** Una bola de plasma va y viene de un mundo al otro: hay que devolverla.
//! * **El cañón.** Tu cañón dispara a la altura a la que vuela él; tú apuntas el suyo.
//! * **El faro.** Tu mundo queda a oscuras y la única luz es él. Tú eres la suya.
//! * **Fugas.** Lo que se te escapa le cae a él, más fuerte.
//! * **Rescate.** El que cae viaja en una cápsula por el mundo del otro.
//!
//! Los peligros de aquí también les pegan a los enemigos, como los de cualquier escenario.

use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::WORLDS;
use crate::juego::*;
use crate::juntos::{flag, Msg, MATE};
use crate::naves::*;
use crate::red::{Eye, Pen};
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// Carriles de los láseres a ciegas.
pub const LANES: usize = 5;
/// Cuánto se anuncia una fuga antes de entrar.
pub const LEAK_WARN: f32 = 1.1;
/// Lo más caliente que se pone una nave de tanto ir y venir.
const HOTTEST: u8 = 3;
/// Grueso de los muros.
pub const WALL: f32 = 16.0;
/// Qué tan cerca hay que estar de la cápsula y cuánto rato.
pub const CLOSE: f32 = 46.0;
const PULL: f32 = 2.6;
/// El aire de la primera caída; cada una que sigue trae menos.
const AIR: f32 = 8.5;

// ───────────────────────────── la agenda ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Gates,
    Volley,
    Locks,
    Ball,
    Cannon,
    Dark,
    Rift,
    Vista,
}

/// Hacia qué segundo de cada escenario toca un reto entre dos...
const TURNS: [f32; 3] = [5.0, 21.0, 40.0];
/// ...y hacia cuál, algo que cada quien enfrenta en su mundo. Se turnan: mientras uno está pasando,
/// el otro espera.
pub const ALONE: [f32; 2] = [12.0, 31.0];

/// Qué retos trae cada escenario. `last` son los dos del anterior: esos no se repiten.
pub fn agenda(leg: u8, zone: Zone, last: &[Kind]) -> VecDeque<(f32, Kind)> {
    use Kind::*;
    if DEBUG {
        // para probar un reto en particular: PULSO_RETO=puertas,ciegas
        if let Ok(v) = std::env::var("PULSO_RETO") {
            let k = |s: &str| match s {
                "puertas" => Gates,
                "ciegas" => Volley,
                "candados" => Locks,
                "bola" => Ball,
                "canon" => Cannon,
                "faro" => Dark,
                "grieta" => Rift,
                _ => Vista,
            };
            return TURNS.into_iter().zip(v.split(',').map(k)).collect();
        }
    }
    let v = match leg {
        _ if zone == Zone::Heart => [Gates, Volley, Ball],
        // los primeros escenarios los presentan todos, de a dos
        1 => [Gates, Rift, Volley],
        2 => [Cannon, Vista, Locks],
        3 => [Ball, Rift, Dark],
        _ => {
            let mut fresh: Vec<Kind> = [Gates, Volley, Locks, Ball, Cannon, Dark]
                .into_iter()
                .filter(|k| !last.contains(k))
                .collect();
            let a = fresh.swap_remove(gen_range(0, fresh.len()));
            let b = fresh.swap_remove(gen_range(0, fresh.len()));
            [a, if leg % 2 == 0 { Vista } else { Rift }, b]
        }
    };
    TURNS.into_iter().zip(v).collect()
}

/// Un reto listo para empezar: lo decide uno y lo reciben los dos.
#[derive(Clone, Debug, PartialEq)]
pub enum Dare {
    /// Cuántas puertas, a qué velocidad (pantallas por segundo), medio hueco y si son de espejo.
    Gates {
        n: u8,
        v: f32,
        half: f32,
        mirror: bool,
    },
    /// El carril bueno de cada quien en cada ronda (primero el del que lleva la agenda).
    Volley {
        safe: Vec<(u8, u8)>,
        warn: f32,
        tall: bool,
    },
    Locks,
    /// Cuántas veces hay que devolverla y a quién le llega primero.
    Ball {
        goal: u8,
        host: bool,
    },
    Rift(u8),
    Vista,
    /// Cuántas blindadas le tocan a cada quien.
    Cannon(u8),
    /// Cuántas naves en la sombra le tocan a cada quien.
    Dark(u8),
}

impl Dare {
    pub fn gates(leg: u8) -> Dare {
        let k = leg.min(9) as f32;
        Dare::Gates {
            n: if leg <= 1 { 2 } else { 3 },
            v: 0.205 + 0.011 * k,
            half: (0.140 - 0.005 * k).max(0.105),
            mirror: leg >= 3 && gen_range(0, 2) == 0,
        }
    }

    /// `mine` y `his`: a qué altura va cada quien, para que nadie esté ya en su carril.
    pub fn volley(leg: u8, mine: f32, his: f32) -> Dare {
        let far = |from: usize| loop {
            let k = gen_range(0, LANES);
            if k.abs_diff(from) >= 2 {
                return k;
            }
        };
        let tall = leg >= 3 && gen_range(0, 2) == 0;
        let lane = |v: f32| ((v * LANES as f32) as usize).min(LANES - 1);
        // en columnas nadie está al fondo: con que se tenga que mover alcanza
        let (mut a, mut b) = if tall { (0, 0) } else { (lane(mine), lane(his)) };
        let safe = (0..if leg <= 1 { 2 } else { 3 })
            .map(|_| {
                a = far(a);
                b = far(b);
                (a as u8, b as u8)
            })
            .collect();
        Dare::Volley {
            safe,
            warn: (5.2 - 0.32 * leg as f32).max(3.1),
            tall,
        }
    }

    pub fn ball(leg: u8) -> Dare {
        Dare::Ball {
            goal: (5 + leg / 2).min(9),
            host: gen_range(0, 2) == 0,
        }
    }

    pub fn pack(&self, w: &mut Pen) {
        match self {
            Dare::Gates { n, v, half, mirror } => {
                w.u8(0).u8(*n).f32(*v).f32(*half).u8(*mirror as u8);
            }
            Dare::Volley { safe, warn, tall } => {
                w.u8(1).f32(*warn).u8(*tall as u8).u8(safe.len() as u8);
                for (a, b) in safe {
                    w.u8(*a).u8(*b);
                }
            }
            Dare::Locks => {
                w.u8(2);
            }
            Dare::Ball { goal, host } => {
                w.u8(3).u8(*goal).u8(*host as u8);
            }
            Dare::Rift(k) => {
                w.u8(4).u8(*k);
            }
            Dare::Vista => {
                w.u8(5);
            }
            Dare::Cannon(n) => {
                w.u8(6).u8(*n);
            }
            Dare::Dark(n) => {
                w.u8(7).u8(*n);
            }
        }
    }

    pub fn unpack(e: &mut Eye) -> Option<Dare> {
        Some(match e.u8()? {
            0 => Dare::Gates {
                n: e.u8()?.clamp(1, 6),
                v: e.f32()?.clamp(0.05, 0.6),
                half: e.f32()?.clamp(0.06, 0.3),
                mirror: e.u8()? != 0,
            },
            1 => {
                let (warn, tall) = (e.f32()?.clamp(1.0, 9.0), e.u8()? != 0);
                let top = LANES as u8 - 1;
                let safe: Vec<(u8, u8)> = (0..e.u8()?.min(6))
                    .map(|_| Some((e.u8()?.min(top), e.u8()?.min(top))))
                    .collect::<Option<_>>()?;
                if safe.is_empty() {
                    return None;
                }
                Dare::Volley { safe, warn, tall }
            }
            2 => Dare::Locks,
            3 => Dare::Ball {
                goal: e.u8()?.clamp(1, 20),
                host: e.u8()? != 0,
            },
            4 => Dare::Rift(e.u8()?),
            5 => Dare::Vista,
            6 => Dare::Cannon(e.u8()?.clamp(1, 9)),
            7 => Dare::Dark(e.u8()?.clamp(1, 9)),
            _ => return None,
        })
    }
}

// ───────────────────────────── los que están pasando ─────────────────────────────

pub enum Running {
    Gates(Gates),
    Volley(Volley),
    Locks(Locks),
    Ball(Ball),
    Cannon(Cannon),
    Dark(Dark),
}

/// Lo que comparten los dos retos en los que cada quien le marca blancos al otro.
#[derive(Default)]
pub struct Hunt {
    pub t: f32,
    /// Cuántas son, cuántas faltan por salir, cuántas cayeron y cuántas se fueron.
    pub n: u8,
    left: u8,
    pub down: u8,
    pub lost: u8,
    next: f32,
    tail: f32,
}

impl Hunt {
    fn new(n: u8) -> Hunt {
        Hunt {
            n,
            left: n,
            tail: 14.0,
            ..Default::default()
        }
    }

    /// Las mías ya se resolvieron.
    pub fn over(&self) -> bool {
        self.down + self.lost >= self.n
    }
}

/// El cañón de tu mundo: lo apunta él.
pub struct Cannon {
    pub hunt: Hunt,
    /// A qué altura apunta (en partes de la pantalla).
    pub aim: f32,
    /// Lo que falta para el próximo tiro; mientras `fire` sea positivo, está disparando.
    pub load: f32,
    pub fire: f32,
    pub kick: f32,
}

/// Tu mundo a oscuras: solo se ve donde está él.
pub struct Dark {
    pub hunt: Hunt,
}

/// Segundos entre un tiro del cañón y el siguiente, y cuánto antes deja de moverse.
pub const LOAD: f32 = 2.6;
const HOLD: f32 = 0.34;
const SHOT: f32 = 0.46;
/// Medio grueso del rayo.
pub const BORE: f32 = 17.0;
/// Hasta dónde alumbra el otro.
pub const LAMP: f32 = 58.0;

pub struct Gates {
    pub n: u8,
    pub i: u8,
    /// Dónde va el muro (en partes de la pantalla) y a qué altura tiene el hueco.
    pub x: f32,
    pub v: f32,
    pub gap: f32,
    pub half: f32,
    pub mirror: bool,
    /// Ya no se mueve: lo tienes encima.
    pub shut: bool,
    /// Lo rompiste con la nave.
    pub bad: bool,
    pub done: bool,
    pub wait: f32,
    pub fails: u8,
    /// Ya cruzaste las tuyas, pero a él todavía le falta: su hueco sigue siendo tu altura.
    pub tail: bool,
}

pub struct Volley {
    pub rounds: Vec<(u8, u8)>,
    pub i: usize,
    /// Segundos de aviso; mientras `fire` sea positivo, queman.
    pub t: f32,
    pub warn: f32,
    pub fire: f32,
    /// En columnas en vez de renglones.
    pub tall: bool,
    /// Lo que me dijo él y lo que le dije yo.
    pub told: Option<u8>,
    pub sent: Option<u8>,
    pub hit: bool,
    host: bool,
}

impl Volley {
    /// Mi carril bueno: solo él lo ve.
    pub fn mine(&self) -> u8 {
        let (a, b) = self.rounds[self.i.min(self.rounds.len() - 1)];
        if self.host {
            a
        } else {
            b
        }
    }

    /// El de él: sale en mi pantalla.
    pub fn his(&self) -> u8 {
        let (a, b) = self.rounds[self.i.min(self.rounds.len() - 1)];
        if self.host {
            b
        } else {
            a
        }
    }

    /// Se está avisando (y todavía sirve decir algo).
    pub fn warning(&self) -> bool {
        self.fire <= 0.0 && self.t >= 0.0
    }
}

pub struct Locks {
    pub t: f32,
    born: bool,
    /// Él ya rompió la llave de mi candado.
    pub open: bool,
    /// Yo ya rompí la suya.
    pub key: bool,
    pub free: bool,
}

pub struct Ball {
    pub mine: bool,
    pub pos: Vec2,
    pub vel: Vec2,
    pub n: u8,
    pub goal: u8,
    pub t: f32,
    pub wait: f32,
    pub hit: f32,
    pub trail: VecDeque<Vec2>,
    away: f32,
}

impl Ball {
    /// Cada golpe la acelera un poco.
    fn speed(n: u8) -> f32 {
        (0.30 + 0.035 * n as f32).min(0.66)
    }
}

/// Qué tiene de especial una nave en el reto de los candados.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lock {
    #[default]
    None,
    Closed,
    Open,
    Key,
    /// Blindada: solo la baja el cañón que apunta el otro.
    Armor,
    /// En la sombra: solo existe donde la alumbra el otro.
    Shade,
}

impl Lock {
    /// No le entra nada de lo tuyo.
    pub fn shut(self) -> bool {
        matches!(self, Lock::Closed | Lock::Armor)
    }

    /// El otro tiene que verla para poder ayudarte.
    pub fn marked(self) -> bool {
        matches!(self, Lock::Armor | Lock::Shade)
    }
}

/// La cápsula del otro, en tu mundo.
pub struct Pod {
    pub pos: Vec2,
    pub from: Vec2,
    pub air: f32,
    pub full: f32,
    /// Cuánto falta para sacarlo (0..1).
    pub k: f32,
    /// Cayendo todavía.
    pub land: f32,
    pub near: bool,
    beat: f32,
    /// Cada latido, un aro que crece.
    pub ring: f32,
}

// ───────────────────────────── fugas ─────────────────────────────

/// Una nave que se escapó de un mundo y va para el otro, pieza por pieza.
#[derive(Clone, Debug, PartialEq)]
pub struct Leak {
    pub y: f32,
    pub hot: u8,
    class: u8,
    tree: Vec<u8>,
}

const CLASSES: [Class; 9] = [
    Class::Common,
    Class::Lancer,
    Class::Bomber,
    Class::Sapper,
    Class::Medic,
    Class::Nest,
    Class::Hydra,
    Class::Serpent,
    Class::Fortress,
];

fn turn(a: f32) -> u8 {
    (a.rem_euclid(TAU) / TAU * 256.0).round() as i32 as u8
}

/// Una pieza y todo lo que cuelga de ella: siete bytes cada una.
fn put_tree(w: &mut Pen, m: &Module) {
    let part = PARTS.iter().position(|p| *p == m.part).unwrap_or(0) as u8;
    let n = m.children.len().min(12);
    w.u8(part | (n as u8) << 4);
    w.u8((m.r * 8.0).clamp(1.0, 255.0) as u8);
    w.u8(turn(m.base)).u8((m.dist * 3.0).clamp(0.0, 255.0).round() as u8);
    w.tilt(m.sway).frac(m.hp / m.max_hp.max(0.01)).u8(turn(m.facing));
    for c in &m.children[..n] {
        put_tree(w, c);
    }
}

fn get_tree(e: &mut Eye, depth: u32, left: &mut u32) -> Option<Module> {
    // de afuera no se acepta cualquier cosa: ni árboles sin fin ni naves de mil piezas
    if depth > 16 || *left == 0 {
        return None;
    }
    *left -= 1;
    let head = e.u8()?;
    let part = *PARTS.get((head & 15) as usize)?;
    let mut m = Module::new(part, e.u8()? as f32 / 8.0);
    m.mount = e.u8()? as f32 / 256.0 * TAU;
    m.dist = e.u8()? as f32 / 3.0;
    m.sway = e.tilt()?;
    m.hp = m.max_hp * e.frac()?.max(0.2);
    m.facing = e.u8()? as f32 / 256.0 * TAU;
    for _ in 0..head >> 4 {
        m.children.push(get_tree(e, depth + 1, left)?);
    }
    Some(m)
}

impl Leak {
    pub fn of(f: &Foe, y: f32) -> Option<Leak> {
        let n = f.ship.stats.count;
        if !(3..=40).contains(&n) {
            return None;
        }
        let mut w = Pen::default();
        put_tree(&mut w, &f.ship.root);
        Some(Leak {
            y,
            hot: (f.hot + 1).min(HOTTEST),
            class: CLASSES.iter().position(|c| *c == f.ship.class).unwrap_or(0) as u8,
            tree: w.0,
        })
    }

    fn root(&self) -> Option<Module> {
        let mut m = get_tree(&mut Eye::new(&self.tree), 0, &mut 60)?;
        m.settle(0, &mut 0, 0.0);
        Some(m)
    }

    pub fn pack(&self, w: &mut Pen) {
        w.spot(self.y).u8(self.hot).u8(self.class).blob(&self.tree);
    }

    pub fn unpack(e: &mut Eye) -> Option<Leak> {
        let l = Leak {
            y: e.spot()?.clamp(0.08, 0.94),
            hot: e.u8()?.clamp(1, HOTTEST),
            class: e.u8()?.min(CLASSES.len() as u8 - 1),
            tree: e.blob()?.to_vec(),
        };
        l.root().is_some().then_some(l)
    }
}

/// Los colores de lo que viene del otro lado.
pub fn mate_theme() -> Theme {
    Theme {
        ramp: MATE,
        hull: Color::from_hex(0xc9905e),
        accent: pal(10),
    }
}

/// La nave que lleva la llave: un aro con dientes, rápida y nerviosa.
fn key_ship(hp: f32) -> Module {
    let mut root = Module::new(Part::Core, 4.5);
    root.hp = hp;
    root.max_hp = hp;
    for s in [-1.0f32, 1.0] {
        let mut arm = Module::new(Part::Armor, 3.0);
        arm.mount = s * 1.1;
        arm.dist = 8.5;
        let mut tip = Module::new(Part::Spike, 3.0);
        tip.mount = -s * 0.9;
        tip.dist = 6.5;
        arm.children.push(tip);
        root.children.push(arm);
    }
    // el paletón: una fila con dos dientes hacia atrás
    let mut stem = Module::new(Part::Armor, 3.0);
    stem.mount = PI;
    stem.dist = 8.5;
    let mut end = Module::new(Part::Armor, 3.0);
    end.dist = 6.5;
    for s in [-1.0f32, 1.0] {
        let mut tooth = Module::new(Part::Spike, 3.0);
        tooth.mount = s * PI * 0.5;
        tooth.dist = 5.5;
        end.children.push(tooth);
    }
    stem.children.push(end);
    root.children.push(stem);
    root.settle(0, &mut 0, 0.0);
    root
}

fn pieces(m: &Module) -> u32 {
    1 + m.children.iter().map(pieces).sum::<u32>()
}

impl Game {
    // ───────────────────────── empezar ─────────────────────────

    pub fn start_dare(&mut self, d: Dare) {
        let host = self.duo.as_ref().is_some_and(|d| d.host);
        let who = self.mate_name();
        self.note(&format!("reto {d:?}"));
        let run = match d {
            Dare::Gates { n, v, half, mirror } => {
                self.banner(
                    if mirror { "PUERTAS DE ESPEJO" } else { "PUERTAS" },
                    if mirror {
                        format!("SI {who} SUBE, TU PUERTA BAJA")
                    } else {
                        format!("TU PUERTA SE ABRE A LA ALTURA DE {who}")
                    },
                    MATE,
                );
                Running::Gates(Gates {
                    n,
                    i: 0,
                    x: 1.06,
                    v,
                    gap: 0.5,
                    half,
                    mirror,
                    shut: false,
                    bad: false,
                    done: false,
                    wait: 1.5,
                    fails: 0,
                    tail: false,
                })
            }
            Dare::Volley { safe, warn, tall } => {
                self.banner(
                    "A CIEGAS",
                    format!("TUS LÁSERES SOLO LOS VE {who} · TÚ VES LOS SUYOS"),
                    MATE,
                );
                Running::Volley(Volley {
                    rounds: safe,
                    i: 0,
                    t: -1.6,
                    warn,
                    fire: 0.0,
                    tall,
                    told: None,
                    sent: None,
                    hit: false,
                    host,
                })
            }
            Dare::Locks => {
                self.banner(
                    "CANDADOS",
                    format!("{who} TIENE LA LLAVE DE TU GUARDIÁN, Y TÚ LA DEL SUYO"),
                    MATE,
                );
                Running::Locks(Locks {
                    t: 0.0,
                    born: false,
                    open: false,
                    key: false,
                    free: false,
                })
            }
            Dare::Ball { goal, host: first } => {
                self.banner(
                    "EL NÚCLEO VIAJERO",
                    format!("DEVUÉLVELO CON TU NAVE: {goal} GOLPES ENTRE LOS DOS"),
                    MATE,
                );
                Running::Ball(Ball {
                    mine: first == host,
                    pos: vec2(1.06, 0.5),
                    vel: vec2(-Ball::speed(0), 0.0),
                    n: 0,
                    goal,
                    t: 0.0,
                    wait: 1.8,
                    hit: 0.0,
                    trail: VecDeque::new(),
                    away: 0.0,
                })
            }
            Dare::Cannon(n) => {
                self.banner(
                    "EL CAÑÓN",
                    format!("EL TUYO LO APUNTA {who} · TÚ APUNTAS EL SUYO"),
                    MATE,
                );
                Running::Cannon(Cannon {
                    hunt: Hunt::new(n),
                    aim: 0.5,
                    load: LOAD,
                    fire: 0.0,
                    kick: 0.0,
                })
            }
            Dare::Dark(n) => {
                self.banner("EL FARO", format!("TU ÚNICA LUZ ES {who} · TÚ ERES LA SUYA"), MATE);
                self.snd(Sfx::Collapse);
                Running::Dark(Dark { hunt: Hunt::new(n) })
            }
            Dare::Rift(k) => {
                self.start_rift(WORLDS.get(k as usize).copied());
                return;
            }
            Dare::Vista => {
                self.start_event(Ev::Vista);
                return;
            }
        };
        self.snd(Sfx::Warning);
        if let Some(d) = &mut self.duo {
            d.gates = 0;
            d.dare = Some(run);
            d.say = None;
        }
    }

    /// Se corta el reto a medias: que no quede un candado sin llave ni el mundo a oscuras.
    pub fn drop_dare(&mut self) {
        let Some(r) = self.duo.as_mut().and_then(|d| d.dare.take()) else {
            return;
        };
        if matches!(r, Running::Dark(_)) {
            self.dark_goal = self.base_dark();
        }
        for f in self.foes.iter_mut().filter(|f| f.lock != Lock::None) {
            f.lock = Lock::None;
        }
    }

    /// Todo lo que cruza de un mundo al otro, una vez por cuadro. Lo que tiene que ir parejo en
    /// los dos aparatos usa el reloj de verdad: aquí no cuentan las cámaras lentas.
    pub fn update_crossed(&mut self, dt: f32) {
        if !self.duo_on() {
            return;
        }
        let real = self.real;
        self.enter_leaks(real);
        self.update_pod(real);
        self.fire_help(dt);
        let Some(mut r) = self.duo.as_mut().and_then(|d| d.dare.take()) else {
            return;
        };
        let live = match &mut r {
            Running::Gates(g) => self.run_gates(g, real),
            Running::Volley(v) => self.run_volley(v, real),
            Running::Locks(l) => self.run_locks(l, real),
            Running::Ball(b) => self.run_ball(b, real),
            Running::Cannon(c) => self.run_cannon(c, real),
            Running::Dark(k) => self.run_dark(k, real),
        };
        if live {
            if let Some(d) = &mut self.duo {
                d.dare = Some(r);
            }
            return;
        }
        self.note(&match &r {
            Running::Gates(g) => format!("fin del reto: puertas {} fallos {}", g.n, g.fails),
            Running::Volley(v) => format!("fin del reto: ciegas {}", v.rounds.len()),
            Running::Locks(l) => format!("fin del reto: candados llave={} libre={} en {:.0}s", l.key, l.free, l.t),
            Running::Ball(b) => format!("fin del reto: bola {} de {} en {:.0}s", b.n, b.goal, b.t),
            Running::Cannon(c) => format!(
                "fin del reto: cañón {} y {} en {:.0}s",
                c.hunt.down, c.hunt.lost, c.hunt.t
            ),
            Running::Dark(k) => format!(
                "fin del reto: faro {} y {} en {:.0}s",
                k.hunt.down, k.hunt.lost, k.hunt.t
            ),
        });
        if let Some(d) = &mut self.duo {
            d.rest = 4.0;
        }
    }

    // ───────────────────────── puertas ─────────────────────────

    fn run_gates(&mut self, g: &mut Gates, dt: f32) -> bool {
        let b = self.bounds;
        let z = self.cam.zoom;
        let (at, passed) = self.duo.as_ref().map_or((vec2(0.2, 0.5), 0), |d| (d.at, d.mate.gates));
        let goal = (if g.mirror { 1.0 - at.y } else { at.y }).clamp(g.half + 0.01, 0.98 - g.half);
        if g.tail {
            g.wait -= dt;
            let busy = self.duo.as_ref().is_some_and(|d| d.mate.has(flag::HUSH));
            if passed < g.n && busy && g.wait > 0.0 && self.mate_flying() {
                return true;
            }
            if g.fails == 0 {
                self.banner("¡COMO UNO SOLO!", "", Ramp::Cyan);
                self.charge_pulse(0.5);
                self.spawn_gems(self.player + vec2(60.0, 0.0), 16);
            }
            return false;
        }
        if g.wait > 0.0 {
            g.wait -= dt;
            g.gap += (goal - g.gap) * (1.0 - (-12.0 * dt).exp());
            return true;
        }
        g.x -= g.v * dt;
        let (x, wide, me) = (g.x * b.x, WALL * z, self.player);
        if x - me.x > 26.0 * z {
            g.gap += (goal - g.gap) * (1.0 - (-12.0 * dt).exp());
        } else if !g.shut {
            g.shut = true;
            self.snd(Sfx::Dock);
        }
        let (y, half) = (g.gap * b.y, g.half * b.y);
        if !g.done && !g.bad && self.alive && x < me.x + 7.0 && x + wide > me.x - 6.0 && (me.y - y).abs() > half - 3.0 {
            // de frente contra el muro: se rompe él y te rompes tú
            g.bad = true;
            g.fails += 1;
            for k in 0..7 {
                let q = vec2(x + wide * 0.5, b.y * (k as f32 + 0.5) / 7.0);
                self.boom(q, 5.0 + (k % 3) as f32, if k % 2 == 0 { MATE } else { Ramp::Steel });
            }
            self.shake = self.shake.max(8.0);
            self.snd(Sfx::Slam);
            self.hurt_by(Blow::Wall);
        }
        if !g.done && x + wide < me.x - 6.0 {
            g.done = true;
            let clean = !g.bad;
            if let Some(d) = &mut self.duo {
                d.gates += 1;
                d.tale.gates += clean as u16;
            }
            if clean {
                self.parts.ring(me, Ramp::Cyan, 34, 130.0, 0.4);
                self.ring_fx(me, 150.0, 0.4, MATE);
                self.snd(Sfx::Star);
                self.charge_pulse(0.12);
            }
        }
        if !g.bad {
            let c = x + wide * 0.5;
            for (from, to) in [(-20.0, y - half - 7.0), (y + half + 7.0, b.y + 20.0)] {
                if to > from {
                    self.hazards.push(Hazard {
                        a: vec2(c, from),
                        b: vec2(c, to),
                        r: wide * 0.5,
                        trap: Trap::Press,
                        blow: Blow::Wall,
                        dmg: 8.0,
                    });
                }
            }
            // las balas de todos se estrellan contra el muro
            let wall = |p: Vec2| p.x > x && p.x < x + wide && (p.y - y).abs() > half;
            for q in self.bullets.iter().map(|q| q.pos).filter(|p| wall(*p)) {
                self.parts
                    .spark(q, vec2(-60.0, gen_range(-40.0, 40.0)), 0.2, 3.0, Ramp::Gold, 1, true);
            }
            self.bullets.retain(|q| !wall(q.pos));
            self.missiles.retain(|q| !wall(q.pos));
            self.ebullets.retain(|q| !wall(q.pos));
        }
        if g.x > -0.10 {
            return true;
        }
        g.i += 1;
        if g.i < g.n {
            g.x = 1.06;
            g.v *= 1.10;
            g.shut = false;
            g.bad = false;
            g.done = false;
            g.wait = 0.5;
        } else {
            g.tail = true;
            g.wait = 7.0;
        }
        true
    }

    // ───────────────────────── a ciegas ─────────────────────────

    /// En qué carril cae un punto (en partes de la pantalla).
    pub fn lane_at(tall: bool, p: Vec2) -> u8 {
        let v = if tall { p.x } else { p.y };
        ((v * LANES as f32).floor().max(0.0) as u8).min(LANES as u8 - 1)
    }

    fn run_volley(&mut self, v: &mut Volley, dt: f32) -> bool {
        let b = self.bounds;
        let was = v.t;
        v.t += dt;
        if v.fire > 0.0 {
            v.fire -= dt;
            let size = if v.tall { b.x } else { b.y } / LANES as f32;
            let safe = v.mine();
            for k in (0..LANES as u8).filter(|k| *k != safe) {
                let c = (k as f32 + 0.5) * size;
                let (from, to) = if v.tall {
                    (vec2(c, -10.0), vec2(c, b.y + 10.0))
                } else {
                    (vec2(-10.0, c), vec2(b.x + 10.0, c))
                };
                // entre un carril y otro no hay rendija que valga
                self.hazards.push(Hazard {
                    a: from,
                    b: to,
                    r: size * 0.5 - 3.0,
                    trap: Trap::Laser,
                    blow: Blow::Beam,
                    dmg: 5.0,
                });
            }
            if !v.hit && self.alive && Self::lane_at(v.tall, self.player / b) != safe {
                v.hit = true;
                self.hurt_by(Blow::Beam);
            }
            if v.fire <= 0.0 {
                if !v.hit {
                    self.float_text(self.player + vec2(0.0, -14.0), "¡A SALVO!", Ramp::Cyan);
                    self.charge_pulse(0.25);
                    if v.told.is_some() {
                        self.snd(Sfx::Star);
                    }
                }
                v.i += 1;
                v.t = -0.9;
                v.warn = (v.warn - 0.4).max(2.6);
                v.told = None;
                v.sent = None;
                v.hit = false;
                return v.i < v.rounds.len();
            }
            return true;
        }
        if v.t > 0.0 && (v.t * 3.0).floor() != (was * 3.0).floor() {
            // el tictac se apura hacia el final
            self.snd(if v.warn - v.t < 1.2 { Sfx::LanceWarn } else { Sfx::Read });
        }
        if v.t >= v.warn {
            v.fire = 0.62;
            self.snd(Sfx::LanceFire);
            self.snd(Sfx::Boom3);
            self.shake = self.shake.max(9.0);
            self.flash = self.flash.max(0.3);
        }
        true
    }

    /// Le digo cuál es su carril. `true` si el toque era para eso.
    pub fn duo_tell(&mut self, lane: u8) -> bool {
        let Some(d) = &mut self.duo else { return false };
        let Some(Running::Volley(v)) = &mut d.dare else {
            return false;
        };
        if !v.warning() && v.fire <= 0.0 {
            return true;
        }
        if v.sent != Some(lane) {
            let good = lane == v.his();
            v.sent = Some(lane);
            d.tale.warned += good as u16;
            d.send(Msg::Tell(lane));
            self.snd(Sfx::Choose);
        }
        true
    }

    /// Un toque en la pantalla (en píxeles de la interfaz) mientras vuelan a ciegas.
    pub fn duo_tap(&mut self, p: Vec2) -> bool {
        let tall = match self.duo.as_ref().and_then(|d| d.dare.as_ref()) {
            Some(Running::Volley(v)) => v.tall,
            _ => return false,
        };
        self.duo_tell(Self::lane_at(tall, p / self.screen))
    }

    // ───────────────────────── candados ─────────────────────────

    fn run_locks(&mut self, l: &mut Locks, dt: f32) -> bool {
        let b = self.bounds;
        l.t += dt;
        if !l.born && l.t > 1.0 {
            l.born = true;
            self.spawn_guard(l.open);
        }
        if !l.born {
            return true;
        }
        let guard = self
            .foes
            .iter()
            .any(|f| matches!(f.lock, Lock::Closed | Lock::Open) && !f.ship.dead);
        let me = self.player;
        let t = l.t;
        let mut key = false;
        for f in self.foes.iter_mut().filter(|f| f.lock == Lock::Key && !f.ship.dead) {
            key = true;
            // huye de tu línea de tiro, pero nunca del todo
            let sway = vec2((t * 0.9).sin() * 0.11, (t * 1.7).sin() * 0.20);
            let away = if me.y < b.y * 0.5 { 0.16 } else { -0.16 };
            if let Path::Thief { at } = &mut f.path {
                *at = b * (vec2(0.70, 0.5 + away) + sway);
            }
            f.fire = f.fire.max(1.0);
        }
        if !key && !l.key {
            l.key = true;
            let who = self.mate_name();
            if let Some(d) = &mut self.duo {
                d.tale.keys += 1;
                d.send(Msg::Key);
            }
            self.snd(Sfx::Star);
            self.banner("LLAVE ROTA", format!("EL GUARDIÁN DE {who} QUEDÓ ABIERTO"), MATE);
        }
        if !guard && !l.free {
            l.free = true;
            self.charge_pulse(0.4);
        }
        if l.t > 38.0 {
            // no se pudo: se van los dos
            for f in self.foes.iter_mut().filter(|f| f.lock != Lock::None) {
                f.path = Path::Leave {
                    vel: vec2(130.0, -30.0),
                };
                f.lock = Lock::None;
            }
            return false;
        }
        !(l.key && l.free)
    }

    fn spawn_guard(&mut self, open: bool) {
        let b = self.bounds;
        let tier = self.run.tier();
        let class = [Class::Common, Class::Lancer, Class::Bomber][gen_range(0, 3)];
        // un guardián se tiene que ver: la más grande de varias
        let (root, _) = (0..6)
            .map(|_| forge(class, tier + 1.6, false))
            .max_by_key(|(m, _)| {
                let n = pieces(m);
                if n > 26 {
                    0
                } else {
                    n
                }
            })
            .unwrap_or_else(|| forge(class, tier + 1.6, false));
        let mut f = self.grunt(
            root,
            class,
            Theme::random(),
            vec2(b.x + 40.0, b.y * 0.5),
            Path::Post {
                at: b * vec2(0.80, 0.5),
                stay: 60.0,
                exit: vec2(120.0, 0.0),
                spin: 0.35,
            },
        );
        f.study.soft = true;
        f.lock = if open { Lock::Open } else { Lock::Closed };
        self.foes.push(f);
        let hp = 9.0 * self.run.toughness() * (0.6 + 0.1 * self.run.power().min(8.0));
        let theme = Theme {
            ramp: MATE,
            hull: Color::from_hex(0xe8c15a),
            accent: pal(11),
        };
        let mut k = self.grunt(
            key_ship(hp / self.run.toughness().max(0.1)),
            Class::Common,
            theme,
            vec2(b.x + 26.0, b.y * 0.25),
            Path::Thief {
                at: b * vec2(0.70, 0.3),
            },
        );
        k.study.soft = true;
        k.lock = Lock::Key;
        self.foes.push(k);
        self.snd(Sfx::Grow);
    }

    /// Él rompió mi llave.
    pub fn unlock(&mut self) {
        if let Some(Running::Locks(l)) = self.duo.as_mut().and_then(|d| d.dare.as_mut()) {
            l.open = true;
        }
        let who = self.mate_name();
        let mut at = None;
        for f in self.foes.iter_mut().filter(|f| f.lock == Lock::Closed) {
            f.lock = Lock::Open;
            at = Some(f.ship.pos);
        }
        if let Some(p) = at {
            self.parts.ring(p, MATE, 50, 170.0, 0.5);
            self.parts.burst(p, MATE, 40, 190.0, 0.6);
            self.ring_fx(p, 190.0, 0.5, MATE);
            self.snd(Sfx::ShieldBreak);
            self.shake = self.shake.max(5.0);
            self.banner(format!("¡{who} ABRIÓ TU CANDADO!"), "AHORA SÍ: TÚMBALO", Ramp::Cyan);
        }
    }

    // ───────────────────────── el núcleo viajero ─────────────────────────

    fn run_ball(&mut self, k: &mut Ball, dt: f32) -> bool {
        let b = self.bounds;
        k.t += dt;
        k.hit = (k.hit - dt).max(0.0);
        if k.wait > 0.0 {
            k.wait -= dt;
            return true;
        }
        if !k.mine {
            k.trail.clear();
            k.away += dt;
            // si allá pasó otra cosa y nunca volvió, aquí no se espera para siempre
            return k.away < 14.0 && self.mate_flying();
        }
        k.away = 0.0;
        k.pos += k.vel * dt;
        if k.pos.y < 0.09 || k.pos.y > 0.93 {
            k.pos.y = k.pos.y.clamp(0.09, 0.93);
            k.vel.y = -k.vel.y;
            self.snd(Sfx::Reflect);
        }
        let p = k.pos * b;
        k.trail.push_front(p);
        k.trail.truncate(16);
        if gen_range(0.0, 1.0) < dt * 50.0 {
            self.parts.spark(
                p + rand_dir() * 6.0,
                -k.vel * b * 0.2 + rand_dir() * 20.0,
                0.5,
                1.5,
                MATE,
                1,
                true,
            );
        }
        let reach = 19.0 * self.cam.zoom;
        if k.vel.x < 0.0 && self.alive && p.distance(self.player) < reach {
            k.n += 1;
            k.hit = 0.25;
            let off = ((p.y - self.player.y) / reach).clamp(-1.0, 1.0);
            k.vel = vec2(Ball::speed(k.n), (off * 0.42 + k.vel.y * 0.25).clamp(-0.5, 0.5));
            self.push_wave(p, 1.4, 320.0);
            self.ring_fx(p, 170.0, 0.4, Ramp::Cyan);
            self.parts.burst(p, Ramp::Cyan, 26, 200.0, 0.4);
            self.flash_light(p, vec3(0.5, 0.95, 1.0), 120.0, 2.0, 0.3);
            self.snd(Sfx::Reflect);
            self.snd(Sfx::Zap);
            self.shake = self.shake.max(3.0);
            self.float_text(p + vec2(0.0, -14.0), format!("{} DE {}", k.n, k.goal), Ramp::Cyan);
            if k.n >= k.goal {
                if let Some(d) = &mut self.duo {
                    d.both(Msg::Rally(true));
                }
                return false;
            }
        }
        // a su paso derrite a quien se atraviese (a ti no: hay que tocarla)
        for fi in 0..self.foes.len() {
            let f = &self.foes[fi];
            if f.scald <= 0.0 && !f.ship.dead && f.ship.solid() && f.ship.pos.distance(p) < f.ship.reach + 8.0 {
                let q = p.lerp(f.ship.pos, 0.4);
                self.foes[fi].scald = 0.12;
                self.trap_hit(fi, q, 2.5, k.vel, Trap::Plasma);
            }
        }
        if k.vel.x > 0.0 && k.pos.x > 1.05 {
            k.mine = false;
            if let Some(d) = &mut self.duo {
                d.send(Msg::Ball {
                    y: k.pos.y,
                    vy: k.vel.y,
                    n: k.n,
                });
            }
            self.snd(Sfx::Whoosh);
        }
        if k.pos.x < -0.03 {
            // se te fue: estalla en tu lado
            let q = vec2(6.0, p.y);
            self.boom(q, 12.0, MATE);
            self.boom(q + vec2(10.0, 8.0), 8.0, Ramp::Fire);
            self.hurt_by(Blow::Fire);
            if let Some(d) = &mut self.duo {
                d.send(Msg::Rally(false));
            }
            self.banner("SE TE FUE EL NÚCLEO", "", Ramp::Red);
            return false;
        }
        true
    }

    /// Me la devolvió.
    pub fn ball_back(&mut self, y: f32, vy: f32, n: u8) {
        if let Some(Running::Ball(k)) = self.duo.as_mut().and_then(|d| d.dare.as_mut()) {
            k.mine = true;
            k.n = n;
            k.wait = 0.0;
            k.pos = vec2(1.05, y.clamp(0.1, 0.92));
            k.vel = vec2(-Ball::speed(n), vy.clamp(-0.5, 0.5));
        }
        self.snd(Sfx::Whoosh);
    }

    pub fn rally_over(&mut self, won: bool) {
        if matches!(self.duo.as_ref().and_then(|d| d.dare.as_ref()), Some(Running::Ball(_))) {
            self.note("fin del reto: bola, me avisan");
        }
        if let Some(d) = &mut self.duo {
            if matches!(d.dare, Some(Running::Ball(_))) {
                d.dare = None;
                d.rest = 4.0;
            }
        }
        if !won {
            let who = self.mate_name();
            self.banner(
                format!("SE LE FUE A {who}"),
                "EL NÚCLEO ESTALLÓ EN SU LADO",
                Ramp::Steel,
            );
            return;
        }
        let p = self.player;
        self.pulse_ring = Some((p, 0.0, 900.0));
        self.push_wave(p, 3.0, 420.0);
        self.flash = self.flash.max(0.5);
        self.shake = self.shake.max(9.0);
        self.parts.burst(p, MATE, 70, 300.0, 0.8);
        self.parts.burst(p, Ramp::Cyan, 70, 260.0, 0.8);
        self.fx.pulse(p);
        self.snd(Sfx::Nova);
        self.banner("¡LO REVENTARON ENTRE LOS DOS!", "", Ramp::Cyan);
        self.drop_cycle(p + vec2(90.0, 0.0));
        self.spawn_gems(p + vec2(80.0, 0.0), 24);
    }

    // ───────────────────────── el cañón ─────────────────────────

    /// Cuenta las que quedan vivas de las que marca el reto y anota las que ya cayeron. Devuelve
    /// cuántas hay en pantalla.
    fn tally_hunt(&mut self, h: &mut Hunt, lock: Lock) -> u8 {
        let alive = self.foes.iter().filter(|f| f.lock == lock && !f.ship.dead).count() as u8;
        let gone = (h.n - h.left).saturating_sub(alive);
        let new = gone.saturating_sub(h.down + h.lost);
        if new > 0 {
            h.down += new;
            self.charge_pulse(0.08 * new as f32);
        }
        if let Some(d) = &mut self.duo {
            // él mira esto para saber si todavía lo necesito
            d.gates = h.down + h.lost;
        }
        alive
    }

    /// Las mías ya se acabaron: ¿a él todavía le hago falta?
    fn hunt_tail(&mut self, h: &mut Hunt, dt: f32) -> bool {
        h.tail -= dt;
        let need = self
            .duo
            .as_ref()
            .is_some_and(|d| d.mate.gates < h.n && d.mate.has(flag::HUSH));
        need && h.tail > 0.0 && self.mate_flying()
    }

    fn run_cannon(&mut self, c: &mut Cannon, dt: f32) -> bool {
        let b = self.bounds;
        let z = self.cam.zoom;
        let at = self.duo.as_ref().map_or(0.5, |d| d.at.y).clamp(0.05, 0.96);
        let h = &mut c.hunt;
        h.t += dt;
        c.kick *= (1.0 - 5.0 * dt).max(0.0);
        if h.t < 1.7 {
            c.aim += (at - c.aim) * (1.0 - (-6.0 * dt).exp());
            return true;
        }
        let alive = self.tally_hunt(h, Lock::Armor);
        h.next -= dt;
        if h.left > 0 && (h.next <= 0.0 && alive < 3 || alive == 0) {
            h.left -= 1;
            h.next = 3.6;
            self.spawn_armored();
        }
        let y = c.aim * b.y;
        if c.fire > 0.0 {
            c.fire -= dt;
            self.burn(y, BORE * z);
        } else {
            let was = c.load;
            c.load -= dt;
            if c.load > HOLD {
                c.aim += (at - c.aim) * (1.0 - (-15.0 * dt).exp());
            } else if was > HOLD {
                self.snd(Sfx::LanceWarn);
            }
            if c.load <= 0.0 {
                c.load = LOAD;
                c.fire = SHOT;
                c.kick = 1.0;
                self.snd(Sfx::LanceFire);
                self.snd(Sfx::Boom3);
                self.shake = self.shake.max(9.0);
                self.flash = self.flash.max(0.22);
                self.push_wave(vec2(10.0, y), 2.2, 420.0);
                self.parts.burst(vec2(26.0 * z, y), MATE, 30, 260.0, 0.4);
                if self.alive && (self.player.y - y).abs() < BORE * z {
                    // su rayo no te hace nada: te carga
                    self.charge_pulse(0.22);
                    self.float_text(self.player + vec2(0.0, -14.0), "¡CARGA!", Ramp::Cyan);
                    self.parts.ring(self.player, Ramp::Cyan, 26, -90.0, 0.3);
                }
            }
        }
        // las que llegan al otro lado te embisten
        for fi in 0..self.foes.len() {
            let f = &self.foes[fi];
            if f.lock == Lock::Armor && !f.ship.dead && f.ship.pos.x < b.x * 0.07 {
                let p = f.ship.pos;
                self.foes[fi].lock = Lock::None;
                self.foes[fi].path = Path::Leave { vel: vec2(-160.0, 0.0) };
                c.hunt.lost += 1;
                self.boom(p, 12.0, Ramp::Fire);
                self.shake = self.shake.max(8.0);
                self.hurt_by(Blow::Crash);
                self.float_text(p + vec2(30.0, -10.0), "¡PASÓ!", Ramp::Red);
            }
        }
        if !c.hunt.over() || c.fire > 0.0 {
            return true;
        }
        if self.hunt_tail(&mut c.hunt, dt) {
            return true;
        }
        if c.hunt.lost == 0 {
            self.banner("¡NI UNA BLINDADA EN PIE!", "", Ramp::Cyan);
            self.charge_pulse(0.4);
            self.spawn_gems(self.player + vec2(60.0, 0.0), 16);
        }
        false
    }

    /// Lo que se encuentra el rayo del cañón.
    fn burn(&mut self, y: f32, r: f32) {
        let b = self.bounds;
        self.hazards.push(Hazard {
            a: vec2(-10.0, y),
            b: vec2(b.x + 10.0, y),
            r: r * 0.8,
            trap: Trap::Laser,
            blow: Blow::Beam,
            dmg: 6.0,
        });
        self.ebullets.retain(|q| (q.pos.y - y).abs() > r);
        for fi in 0..self.foes.len() {
            let f = &self.foes[fi];
            let p = f.ship.pos;
            if f.lock != Lock::Armor || f.ship.dead || p.x > b.x + 6.0 || (p.y - y).abs() > r + f.ship.reach * 0.55 {
                continue;
            }
            self.foes[fi].lock = Lock::None;
            for _ in 0..5 {
                if self.foes[fi].ship.dead {
                    break;
                }
                self.trap_hit(fi, p, 1.0e4, vec2(300.0, 0.0), Trap::Laser);
            }
            self.boom(p, 13.0, MATE);
            self.parts.burst(p, Ramp::Steel, 30, 240.0, 0.6);
            self.ring_fx(p, 180.0, 0.4, MATE);
            self.shake = self.shake.max(7.0);
            self.snd(Sfx::Slam);
        }
    }

    fn spawn_armored(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        // ni diminuta ni inmensa, y lejos de la altura de la anterior
        let (root, _) = (0..5)
            .map(|_| forge(Class::Common, (tier * 0.6 + 0.8).min(3.0), false))
            .min_by_key(|(m, _)| pieces(m).abs_diff(9))
            .unwrap_or_else(|| forge(Class::Common, 1.0, false));
        let last: Vec<f32> = self
            .foes
            .iter()
            .filter(|f| f.lock == Lock::Armor && !f.ship.dead)
            .map(|f| f.ship.pos.y / b.y)
            .collect();
        let y = (0..12)
            .map(|_| gen_range(0.16, 0.86))
            .max_by(|p, q| {
                let far = |v: &f32| last.iter().map(|l| (l - v).abs()).fold(0.5, f32::min);
                far(p).total_cmp(&far(q))
            })
            .unwrap_or(0.5);
        let theme = Theme {
            ramp: Ramp::Steel,
            hull: Color::from_hex(0x97a2bd),
            accent: pal(21),
        };
        let mut f = self.grunt(
            root,
            Class::Common,
            theme,
            vec2(b.x + 26.0, y * b.y),
            Path::Straight {
                vel: vec2(-b.x / 13.5, 0.0),
            },
        );
        f.study.soft = true;
        f.lock = Lock::Armor;
        f.fire = 1.4;
        self.foes.push(f);
        self.snd(Sfx::Grow);
    }

    // ───────────────────────── el faro ─────────────────────────

    fn run_dark(&mut self, k: &mut Dark, dt: f32) -> bool {
        let b = self.bounds;
        let z = self.cam.zoom;
        let at = self.duo.as_ref().map_or(vec2(0.2, 0.5), |d| d.at) * b;
        let h = &mut k.hunt;
        h.t += dt;
        self.dark_goal = 0.94;
        if h.t < 1.8 {
            return true;
        }
        let alive = self.tally_hunt(h, Lock::Shade);
        h.next -= dt;
        if h.left > 0 && (h.next <= 0.0 && alive < 2 || alive == 0) {
            h.left -= 1;
            h.next = 4.5;
            self.spawn_shade();
        }
        for fi in 0..self.foes.len() {
            let f = &mut self.foes[fi];
            if f.lock != Lock::Shade || f.ship.dead {
                continue;
            }
            if f.ship.pos.distance(at) < LAMP * z + f.ship.reach * 0.5 {
                let new = f.lit <= 0.0;
                f.lit = 1.5;
                if new {
                    let p = f.ship.pos;
                    self.parts.ring(p, MATE, 30, 90.0, 0.4);
                    self.snd(Sfx::Read);
                }
            }
        }
        if h.t > 36.0 {
            // amaneció: las que quedan se van
            for f in self.foes.iter_mut().filter(|f| f.lock == Lock::Shade && !f.ship.dead) {
                f.lock = Lock::None;
                f.path = Path::Leave { vel: vec2(130.0, 0.0) };
                h.lost += 1;
            }
            h.lost += h.left;
            h.left = 0;
        }
        if !h.over() || self.hunt_tail(&mut k.hunt, dt) {
            return true;
        }
        self.dark_goal = self.base_dark();
        self.flash = self.flash.max(0.3);
        self.snd(Sfx::Star);
        if k.hunt.lost == 0 {
            self.banner("¡NADA QUEDÓ A OSCURAS!", "", Ramp::Cyan);
            self.charge_pulse(0.4);
            self.spawn_gems(self.player + vec2(60.0, 0.0), 16);
        }
        false
    }

    fn spawn_shade(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        let class = [Class::Common, Class::Lancer][gen_range(0, 2)];
        let (root, _) = forge(class, (tier * 0.5 + 0.8).min(2.6), false);
        let at = b * vec2(gen_range(0.50, 0.76), gen_range(0.18, 0.84));
        let mut f = self.grunt(
            root,
            class,
            Theme::random(),
            vec2(b.x + 20.0, at.y),
            Path::Post {
                at,
                stay: 60.0,
                exit: vec2(120.0, 0.0),
                spin: 0.2,
            },
        );
        f.study.soft = true;
        f.lock = Lock::Shade;
        f.ship.fade = 0.0;
        f.fire = 1.8;
        self.foes.push(f);
    }

    // ───────────────────────── fugas ─────────────────────────

    /// Se te fue una nave por la izquierda: ¿le toca a él?
    pub fn leak_out(&mut self, f: &Foe) {
        let ok = f.role == Role::Grunt
            && f.lock == Lock::None
            && !f.ship.dead
            && f.team == 0
            && self.stage == Stage::Waves
            && !matches!(f.path, Path::Leave { .. } | Path::Anchor { .. } | Path::Orbit { .. })
            && self.mate_flying();
        if !ok {
            return;
        }
        let y = f.ship.pos.y / self.bounds.y;
        let Some(d) = self
            .duo
            .as_mut()
            .filter(|d| d.leak_cd <= 0.0 && d.mate.step == crate::juntos::Step::Fly)
        else {
            return;
        };
        let Some(l) = Leak::of(f, y) else { return };
        d.leak_cd = 2.6;
        let who = d.name();
        d.send(Msg::Leak(l));
        let p = vec2(8.0, f.ship.pos.y.clamp(20.0, self.bounds.y - 14.0));
        for k in 0..20 {
            self.parts.spark(
                p + vec2(k as f32 * 2.0, 0.0),
                vec2(-gen_range(120.0, 320.0), gen_range(-16.0, 16.0)),
                0.5,
                0.6,
                Ramp::Cyan,
                1,
                true,
            );
        }
        // (a la derecha de los íconos de las ventajas)
        let x = 64.0 + self.inset();
        self.float_text(p + vec2(x, -8.0), format!("LE CAE A {who}"), Ramp::Cyan);
        self.snd(Sfx::Whoosh);
        self.duo_teach(
            2,
            "LO QUE SE TE ESCAPA LE CAE AL OTRO",
            "Y LO QUE SE LE ESCAPA, A TI: MÁS FUERTE CADA VEZ",
        );
    }

    fn enter_leaks(&mut self, dt: f32) {
        let ready = self.alive && matches!(self.stage, Stage::Waves | Stage::Intro);
        let Some(d) = &mut self.duo else { return };
        d.leak_cd = (d.leak_cd - dt).max(0.0);
        if !ready {
            return;
        }
        let Some((t, _)) = d.inbound.front_mut() else { return };
        if *t == LEAK_WARN {
            self.sfx.push(Sfx::Alarm);
        }
        *t -= dt;
        if *t > 0.0 {
            return;
        }
        let Some((_, l)) = d.inbound.pop_front() else { return };
        let Some(root) = l.root() else { return };
        let b = self.bounds;
        let class = CLASSES[l.class as usize];
        let hot = l.hot as f32;
        let y = l.y * b.y;
        let mut f = self.grunt(
            root,
            class,
            mate_theme(),
            vec2(b.x + 14.0, y),
            Path::Sine {
                y0: y,
                amp: b.y * 0.05,
                freq: 1.9,
                speed: -(46.0 + 13.0 * hot),
                phase: 0.0,
            },
        );
        scale_hp(&mut f.ship.root, 1.0 + 0.22 * hot);
        f.hot = l.hot;
        f.fire = 0.7;
        f.study.soft = true;
        self.foes.push(f);
        let p = vec2(b.x - 6.0, y);
        self.parts.burst(p, MATE, 34, 210.0, 0.5);
        self.ring_fx(p, 170.0, 0.45, MATE);
        self.flash_light(p, vec3(1.0, 0.68, 0.25), 120.0, 1.8, 0.4);
        self.shake = self.shake.max(3.5);
        self.snd(Sfx::Portal);
    }

    /// Tumbaste una que era de él.
    pub fn leak_down(&mut self, pos: Vec2, hot: u8) {
        if let Some(d) = &mut self.duo {
            d.tale.caught += 1;
        }
        self.spawn_gems(pos, 4 + 4 * hot as u32);
        self.charge_pulse(0.10 + 0.05 * hot as f32);
        self.add_score(200 * hot as u64, pos, true);
    }

    // ───────────────────────── rescate ─────────────────────────

    /// El otro se quedó sin cascos y viene para acá.
    pub fn mate_fell(&mut self) {
        let who = self.mate_name();
        self.drop_dare();
        if let Some(d) = &mut self.duo {
            d.falling = true;
            d.inbound.clear();
        }
        self.banner(
            format!("¡{who} CAYÓ EN TU MUNDO!"),
            "QUÉDATE A SU LADO HASTA QUE SALGA",
            Ramp::Red,
        );
        self.snd(Sfx::Alarm);
        self.note("cae la capsula del otro");
    }

    fn update_pod(&mut self, dt: f32) {
        let b = self.bounds;
        let z = self.cam.zoom;
        let me = self.player;
        let star = self.centered();
        let core = self.nova.core;
        let Some(d) = &mut self.duo else { return };
        if d.falling && self.alive && !self.nest.busy() && self.mode == Mode::Play {
            d.falling = false;
            let full = (AIR - 0.5 * d.tale.rescues as f32).max(6.0);
            let pos = if star {
                let a = (me - core).to_angle() + 1.3;
                core + Vec2::from_angle(a) * b.y * 0.27
            } else {
                vec2(b.x * 0.52, (b.y - me.y).clamp(b.y * 0.28, b.y * 0.72))
            };
            d.pod = Some(Pod {
                pos,
                from: vec2(b.x * 0.2, -40.0),
                air: full,
                full,
                k: 0.0,
                land: 1.0,
                near: false,
                beat: 0.0,
                ring: 0.0,
            });
            self.snd(Sfx::Dive);
            return;
        }
        let drift = d.mate.drift;
        let Some(mut p) = d.pod.take() else { return };
        p.ring += dt;
        if p.land > 0.0 {
            p.land -= dt;
            if p.land <= 0.0 {
                self.boom(p.pos, 9.0, MATE);
                self.shake = self.shake.max(6.0);
                self.spawn_hunters();
            }
            if let Some(d) = &mut self.duo {
                d.pod = Some(p);
            }
            return;
        }
        p.pos += drift * 48.0 * z * dt;
        p.pos.y += (self.time * 2.0).sin() * 3.0 * dt;
        p.pos = p.pos.clamp(vec2(b.x * 0.08, 24.0), vec2(b.x * 0.86, b.y - 18.0));
        p.air -= dt;
        p.near = self.alive && me.distance(p.pos) < CLOSE * z;
        p.k = (p.k + if p.near { dt / PULL } else { -dt / 6.0 }).clamp(0.0, 1.0);
        p.beat -= dt;
        if p.beat <= 0.0 {
            // late más rápido conforme se acaba el aire
            p.beat = (p.air / p.full).clamp(0.26, 0.85);
            p.ring = 0.0;
            self.snd(Sfx::Beat);
        }
        if p.near && gen_range(0.0, 1.0) < dt * 40.0 {
            let u = gen_range(0.0, 1.0);
            self.parts
                .spark(me.lerp(p.pos, u), rand_dir() * 14.0, 0.35, 1.0, Ramp::Cyan, 1, true);
        }
        if p.k >= 1.0 {
            self.pod_saved(p.pos);
            return;
        }
        if p.air <= 0.0 {
            if let Some(d) = &mut self.duo {
                d.both(Msg::Lost);
            }
            self.boom(p.pos, 14.0, Ramp::Red);
            return;
        }
        if let Some(d) = &mut self.duo {
            d.pod = Some(p);
        }
    }

    fn pod_saved(&mut self, at: Vec2) {
        let who = self.mate_name();
        if let Some(d) = &mut self.duo {
            d.tale.rescues += 1;
            d.rest = 5.0;
            d.send(Msg::Saved);
        }
        self.pulse_ring = Some((at, 0.0, 260.0));
        self.push_wave(at, 3.0, 400.0);
        self.parts.burst(at, MATE, 60, 260.0, 0.8);
        self.parts.ring(at, Ramp::Cyan, 60, 190.0, 0.7);
        self.flash = self.flash.max(0.5);
        self.shake = self.shake.max(8.0);
        self.invuln = self.invuln.max(1.4);
        self.fx.pulse(at);
        self.snd(Sfx::Cry);
        self.snd(Sfx::Repair);
        self.banner(format!("¡SACASTE A {who}!"), "VUELVE A SU MUNDO", Ramp::Cyan);
        self.note("rescate");
    }

    /// Tres cazadores que vienen por la cápsula (dos, si ya estás con el jefe).
    fn spawn_hunters(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        let n = if self.stage == Stage::Boss { 2 } else { 3 };
        for i in 0..n {
            let (root, _) = generate((tier * 0.7).max(0.9), false);
            let y = b.y * (i as f32 + 1.0) / (n as f32 + 1.0);
            let mut f = self.grunt(
                root,
                Class::Common,
                mate_theme(),
                vec2(b.x + 16.0 + (i % 2) as f32 * 20.0, y),
                Path::Post {
                    at: vec2(b.x * (0.80 + 0.06 * (i % 2) as f32), y),
                    stay: 10.0,
                    exit: vec2(90.0, 0.0),
                    spin: 0.0,
                },
            );
            f.fire = 0.8 + 0.4 * i as f32;
            f.study.soft = true;
            self.foes.push(f);
        }
    }

    // ───────────────────────── ayuda contra el jefe ─────────────────────────

    /// Las balas que él le pega a su mitad dormida llegan aquí, contra el tuyo.
    fn fire_help(&mut self, dt: f32) {
        let Some(d) = &mut self.duo else { return };
        d.help_t -= dt;
        if d.help_t > 0.0 || d.help.is_empty() || self.stage != Stage::Boss {
            return;
        }
        d.help_t = 0.13;
        let Some(dmg) = d.help.pop_front() else { return };
        let b = self.bounds;
        let to = self.missile_targets();
        if to.is_empty() {
            return;
        }
        let q = to[gen_range(0, to.len())];
        let from = vec2(-4.0, b.y * gen_range(0.12, 0.90));
        let dir = dir_or(q - from, Vec2::X);
        let mut bl = Bullet::new(from, dir * 380.0, 3.0, dmg);
        bl.tint = crate::juego::MATE_SHOT;
        self.bullets.push(bl);
    }

    // ───────────────────────── para el piloto ─────────────────────────

    /// A dónde conviene ir por lo que está pasando entre los dos.
    pub fn duo_goal(&self, home: f32) -> Option<Vec2> {
        let d = self.duo.as_ref().filter(|d| d.on)?;
        let (b, p) = (self.bounds, self.player);
        if let Some(q) = &d.pod {
            let side = if q.pos.x > b.x * 0.3 { -1.0 } else { 1.0 };
            return Some(q.pos + vec2(side * 22.0, (self.time * 2.0).sin() * 10.0));
        }
        match d.dare.as_ref()? {
            Running::Gates(g) => {
                // uno guía y el otro lo sigue; si los dos siguen, nunca se alinean
                let lead = d.host == (g.i % 2 == 0);
                let hold = [0.34, 0.66, 0.5, 0.4][g.i as usize % 4];
                let y = if lead {
                    if g.mirror && !d.host {
                        1.0 - hold
                    } else {
                        hold
                    }
                } else if g.mirror {
                    1.0 - d.at.y
                } else {
                    d.at.y
                };
                let y = if g.shut && !g.done && g.x * b.x > p.x - WALL - 8.0 {
                    g.gap
                } else {
                    y
                };
                Some(vec2(b.x * home, y * b.y))
            }
            Running::Volley(v) => {
                let k = v.told? as f32 + 0.5;
                let u = k / LANES as f32;
                Some(if v.tall {
                    vec2(b.x * u, p.y)
                } else {
                    vec2(b.x * home, b.y * u)
                })
            }
            // a la altura de la blindada suya que va más adelante
            Running::Cannon(_) => d
                .mate
                .marks()
                .iter()
                .min_by(|p, q| p.x.total_cmp(&q.x))
                .map(|m| vec2(b.x * home, m.y * b.y)),
            // un rato alumbra y otro rato, si le están alumbrando la suya, dispara
            Running::Dark(h) => {
                let shoot = ((h.hunt.t * 0.28) as i64 % 2 == 0) == d.host;
                let mine = self
                    .foes
                    .iter()
                    .filter(|f| f.lock == Lock::Shade && f.lit > 0.35 && !f.ship.dead)
                    .min_by(|p, q| p.ship.pos.x.total_cmp(&q.ship.pos.x))
                    .map(|f| vec2(b.x * home, f.ship.pos.y));
                let his = d.mate.marks().first().map(|m| *m * b - vec2(18.0, 0.0));
                if shoot {
                    mine.or(his)
                } else {
                    his.or(mine)
                }
            }
            Running::Ball(k) if k.mine && k.vel.x < 0.0 => {
                let q = k.pos * b;
                let t = ((q.x - p.x) / (-k.vel.x * b.x)).max(0.0);
                let y = (q.y + k.vel.y * b.y * t.min(0.6)).clamp(20.0, b.y - 16.0);
                Some(vec2(b.x * 0.22, y))
            }
            Running::Locks(l) if !l.key => self
                .foes
                .iter()
                .find(|f| f.lock == Lock::Key)
                .map(|f| vec2(b.x * home, f.ship.pos.y)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_nave_cruza_entera() {
        macroquad::rand::srand(3);
        for i in 0..80 {
            let class = CLASSES[i % CLASSES.len()];
            let (root, _) = forge(class, 0.5 + i as f32 * 0.08, false);
            let s = Ship::new(root, class, Theme::random(), Vec2::ZERO);
            let n = s.stats.count;
            let f = Foe::new(s, Path::Chase, Role::Grunt);
            let Some(l) = Leak::of(&f, 0.4) else {
                assert!(!(3..=40).contains(&n), "{n}");
                continue;
            };
            let mut w = Pen::default();
            l.pack(&mut w);
            assert!(w.0.len() < 340, "{} bytes con {n} piezas", w.0.len());
            for k in 0..w.0.len() {
                assert!(Leak::unpack(&mut Eye::new(&w.0[..k])).is_none());
            }
            let m = Leak::unpack(&mut Eye::new(&w.0)).expect("cruza");
            let t = Ship::new(m.root().unwrap(), class, mate_theme(), Vec2::ZERO);
            assert_eq!(t.stats.count, n);
            assert!((t.reach - f.ship.reach).abs() < 2.5, "{} y {}", t.reach, f.ship.reach);
            assert!(m.hot == 1);
        }
    }

    #[test]
    fn cada_reto_llega_como_salio() {
        macroquad::rand::srand(4);
        for leg in 1..12 {
            for d in [
                Dare::gates(leg),
                Dare::volley(leg, 0.5, 0.1),
                Dare::ball(leg),
                Dare::Locks,
                Dare::Rift(3),
                Dare::Vista,
                Dare::Cannon(leg.min(9)),
                Dare::Dark(leg.min(9)),
            ] {
                let mut w = Pen::default();
                d.pack(&mut w);
                assert_eq!(Dare::unpack(&mut Eye::new(&w.0)), Some(d));
            }
        }
    }

    #[test]
    fn nadie_empieza_en_su_carril_bueno() {
        macroquad::rand::srand(8);
        for _ in 0..200 {
            let Dare::Volley { safe, .. } = Dare::volley(1, 0.5, 0.05) else {
                panic!()
            };
            assert!(safe[0].0.abs_diff(2) >= 2 && safe[0].1 >= 2);
            assert!(safe[0].0.abs_diff(safe[1].0) >= 2);
        }
    }

    #[test]
    fn la_agenda_no_repite_lo_del_escenario_anterior() {
        macroquad::rand::srand(2);
        for _ in 0..40 {
            let mut last = Vec::new();
            for leg in 1..10 {
                let v = agenda(leg, Zone::Sea, &last);
                assert_eq!(v.len(), 3);
                assert!(v.iter().zip(v.iter().skip(1)).all(|(a, b)| a.0 < b.0), "{v:?}");
                let now: Vec<Kind> = v.iter().map(|k| k.1).collect();
                assert!(now[0] != now[1] && now[1] != now[2] && now[0] != now[2], "{v:?}");
                assert!(leg < 3 || now.iter().all(|k| !last.contains(k)), "{last:?} y {now:?}");
                last = now;
            }
        }
    }
}
