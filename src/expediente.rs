//! El expediente: lo que el Corazón sabe de ti, página por página, y las naves que lo llenan.
//!
//! Las naves modulares medianas y grandes vuelan con el núcleo cerrado mientras conserven más de
//! la mitad de sus piezas: no se les parte de un tiro. Ese rato lo usan para estudiarte.
//! Proyectan tu silueta donde creen que vas a estar y, medio segundo después, comprueban si
//! acertaron: es la misma regresión de `mente.rs`, a la vista. Si te mueves como siempre,
//! terminan pronto; si las sorprendes, tienen que volver a mirar.
//!
//! * Si terminan, se rearman contra ti ahí mismo (`adapt`: piezas nuevas que llegan volando y se
//!   acoplan al árbol) y le mandan el dato al Corazón.
//! * Si las abres o las tumbas antes, el dato se pierde y te llevas un premio.
//!
//! El expediente tiene ocho páginas y cada una se llena con algo medido en esta partida (hacia
//! dónde esquivas, tu rincón, con qué pegas...). Página cerrada: desde ahí, algunas naves ya
//! nacen sabiéndolo. Con las ocho y todos los sellos rotos, el Corazón se abre. En la primera
//! vuelta eso es después de los once lugares: las páginas se reparten por el camino y, si se va
//! quedando atrás porque no te dejas leer, aprieta (`press`).

use crate::acontecimientos::Affix;
use crate::armas::Tool;
use crate::dibujo::{dashed, disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::iconos::{self, draw_icon, Icon};
use crate::juego::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

// ───────────────────────────── las páginas ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Page {
    Dodge,
    Haunt,
    Weapon,
    Hurt,
    Pulse,
    Power,
    Deck,
    Reflex,
}

pub const PAGES: usize = 8;
pub const ALL_PAGES: [Page; PAGES] = [
    Page::Dodge,
    Page::Haunt,
    Page::Weapon,
    Page::Hurt,
    Page::Pulse,
    Page::Power,
    Page::Deck,
    Page::Reflex,
];

/// Lo que una nave puede averiguar mirándote volar.
const SCANS: [Page; 5] = [Page::Reflex, Page::Weapon, Page::Dodge, Page::Hurt, Page::Haunt];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Dodge => "CÓMO ESQUIVAS",
            Page::Haunt => "TU RINCÓN",
            Page::Weapon => "TU ARMA",
            Page::Hurt => "LO QUE TE PEGA",
            Page::Pulse => "TU PULSO",
            Page::Power => "TU DEFINITIVA",
            Page::Deck => "TUS TARJETAS",
            Page::Reflex => "A DÓNDE VAS",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Page::Dodge => &iconos::BOUNCE,
            Page::Haunt => &iconos::TARGET,
            Page::Weapon => &iconos::CANNON,
            Page::Hurt => &iconos::BURST,
            Page::Pulse => &iconos::WAVES,
            Page::Power => &iconos::NOVA,
            Page::Deck => &iconos::CARD,
            Page::Reflex => &iconos::GHOST,
        }
    }

    /// Lo que cambia desde que la cierra. Cada frase es cierta: así pelean sus naves después.
    fn verdict(self) -> &'static str {
        match self {
            Page::Dodge => "YA SÉ CÓMO ESQUIVAS. MIS NAVES VAN A CERRARTE ESE LADO.",
            Page::Haunt => "YA SÉ CUÁL ES TU RINCÓN. MIS NAVES TAMBIÉN.",
            Page::Weapon => "YA SÉ CON QUÉ PEGAS. MIS NAVES VAN A NACER BLINDADAS.",
            Page::Hurt => "YA SÉ QUÉ TE DUELE MÁS. MIS NAVES LO VAN A TRAER PUESTO.",
            Page::Pulse => "YA SÉ CÓMO USAS EL PULSO. VOY A ESPERAR A QUE LO SUELTES.",
            Page::Power => "YA SÉ CUÁL ES TU DEFINITIVA. LA MÍA VA A SER IGUAL.",
            Page::Deck => "YA SÉ QUÉ TARJETAS LLEVAS. ME LAS ESTOY COPIANDO.",
            Page::Reflex => "YA SÉ A DÓNDE VAS ANTES QUE TÚ. MIS TORRETAS TAMBIÉN.",
        }
    }
}

/// Un dato que viaja de la nave al Corazón.
pub struct Chip {
    pub from: Vec2,
    pub t: f32,
    pub page: Page,
}

/// Segundos que tarda un dato en llegar.
const FLIGHT: f32 = 0.9;

pub struct Expediente {
    /// Lo que aportaron los escaneos a cada página.
    data: [f32; PAGES],
    /// Qué tan llena está cada una (0..1). Nunca baja.
    pub fill: [f32; PAGES],
    /// Las que ya cerró, en orden.
    pub done: Vec<Page>,
    /// Escaneos que terminaron y los que cortaste.
    pub sent: u32,
    pub blind: u32,
    /// Pulsos y definitivas que soltaste, y cuánto los guardaste llenos.
    pub pulses: u32,
    pub held: f32,
    pub ults: u32,
    /// Segundos para el próximo escaneo y para volver a hacer cuentas.
    wait: f32,
    look: f32,
    rest: f32,
    pub chips: Vec<Chip>,
    /// La última página que cerró y hace cuánto.
    pub seal: Option<(Page, f32)>,
    /// Emboscada pendiente después de un Pulso.
    pub ambush: f32,
    /// Segundos para poder volver a sonar como metal.
    clang: f32,
    /// Cuánto aprieta (0..1): va atrasado porque no te dejas leer, y sube la dificultad para
    /// sacarte el dato por las malas.
    pub press: f32,
    pressed: bool,
    /// Qué tan atrasado iba al empezar la pelea con el jefe (0..1): eso lo sostiene; y si ya lo dijo.
    pub hold: f32,
    hold_said: bool,
    /// La pelea de ahora: cuánto lleva leída (0..1), cuántos segundos le toma (0 = esta no la
    /// sostiene), y hace cuánto paró un golpe que lo habría tumbado. Y si ya se explicó.
    pub read: f32,
    read_len: f32,
    pub holding: f32,
    hold_told: bool,
    /// Lo que ya se explicó en esta partida.
    told: [bool; 3],
    turn: usize,
    last: Option<Page>,
    /// De qué vuelta es. Desde la segunda se vuelve a llenar, pero lo que sus naves ya aprendieron
    /// no se les olvida.
    lap: u32,
}

impl Default for Expediente {
    fn default() -> Self {
        Expediente {
            data: [0.0; PAGES],
            fill: [0.0; PAGES],
            done: Vec::new(),
            sent: 0,
            blind: 0,
            pulses: 0,
            held: 0.0,
            ults: 0,
            wait: 9.0,
            look: 0.0,
            rest: 0.0,
            chips: Vec::new(),
            seal: None,
            ambush: 0.0,
            clang: 0.0,
            press: 0.0,
            pressed: false,
            hold: 0.0,
            hold_said: false,
            read: 0.0,
            read_len: 0.0,
            holding: 0.0,
            hold_told: false,
            told: [false; 3],
            lap: 0,
            turn: 0,
            last: None,
        }
    }
}

/// Qué tan atrás del camino tiene que ir el expediente para que empiece a apretar, y con cuánto
/// más aprieta a fondo (en fracción del expediente).
const LATE: f32 = 0.04;
const FAR: f32 = 0.16;
/// Lo que le saca por segundo a la página más vacía cuando aprieta a fondo.
const FEED: f32 = 0.013;
/// Lo más que alarga a un jefe para alcanzar a leerte (0.6 = 60% más).
pub const HOLD: f32 = 0.6;
/// Segundos que le toma leer una pelea con un jefe (la primera de la partida, menos). Antes de
/// eso no lo deja caer: le sostiene esta parte de la vida. Con el jefe ya en las últimas, se apura.
const READ: f32 = 36.0;
const READ_FIRST: f32 = 22.0;
pub const GATE: f32 = 0.08;
const HURRY: f32 = 1.7;

/// Cuántas páginas puede tener cerradas, como mucho, después de `u` escenarios (con decimales).
pub fn allowed(u: f32, short: usize) -> usize {
    ((u * PAGES as f32 / short as f32 + 0.001) as usize).min(PAGES)
}

/// Y cuántas tiene seguro, aunque no le hayas dado casi nada: por el camino va dos atrás (antes de
/// regalarse nada, aprieta: `press`), y al final del viaje, todas.
pub fn granted(u: f32, long: usize) -> usize {
    if u + 0.001 >= long as f32 {
        PAGES
    } else {
        allowed(u, long).saturating_sub(2)
    }
}

impl Expediente {
    pub fn full(&self) -> bool {
        self.done.len() >= PAGES
    }

    pub fn has(&self, p: Page) -> bool {
        self.done.contains(&p)
    }

    /// Lo sabe, de ahora o de una vuelta anterior.
    pub fn knows(&self, p: Page) -> bool {
        self.lap > 0 || self.has(p)
    }

    /// Uno nuevo para la vuelta `lap`. Las cuentas de toda la partida siguen.
    pub fn again(&self, lap: u32) -> Expediente {
        Expediente {
            sent: self.sent,
            blind: self.blind,
            pulses: self.pulses,
            held: self.held,
            ults: self.ults,
            told: self.told,
            hold_told: self.hold_told,
            lap,
            ..Default::default()
        }
    }

    /// Avance del expediente entero (0..1).
    pub fn share(&self) -> f32 {
        let s: f32 = ALL_PAGES
            .iter()
            .map(|p| {
                if self.has(*p) {
                    1.0
                } else {
                    self.fill[*p as usize] * 0.95
                }
            })
            .sum();
        s / PAGES as f32
    }

    /// Qué va a mirar la próxima nave: una vez la página que más le falta, y a la siguiente una
    /// cualquiera, para que no se rearmen siempre igual.
    fn next_scan(&mut self) -> Page {
        self.turn += 1;
        if self.turn % 2 == 0 {
            let p = SCANS[gen_range(0, SCANS.len())];
            if Some(p) != self.last {
                self.last = Some(p);
                return p;
            }
        }
        let p = SCANS
            .into_iter()
            .filter(|p| !self.has(*p))
            .min_by(|a, b| self.fill[*a as usize].total_cmp(&self.fill[*b as usize]))
            .unwrap_or(SCANS[self.turn % SCANS.len()]);
        self.last = Some(p);
        p
    }

    /// Pone al día cuánto se sabe y dice qué página toca cerrar, si toca alguna.
    fn review(&mut self, known: [f32; PAGES], u: f32) -> Option<Page> {
        for p in ALL_PAGES {
            let i = p as usize;
            self.fill[i] = self.fill[i].max((known[i] + self.data[i]).min(1.0));
        }
        let best = ALL_PAGES
            .into_iter()
            .filter(|p| !self.has(*p))
            .max_by(|a, b| self.fill[*a as usize].total_cmp(&self.fill[*b as usize]))?;
        let n = self.done.len();
        let (short, long) = span(self.lap);
        let ripe = self.fill[best as usize] >= 1.0 && n < allowed(u, short);
        (ripe || n < granted(u, long)).then_some(best)
    }

    fn close(&mut self, p: Page) {
        self.fill[p as usize] = 1.0;
        self.done.push(p);
        self.seal = Some((p, 0.0));
    }
}

// ───────────────────────────── lo que aprende una nave ─────────────────────────────

/// Piezas desde las que una nave ya protege su núcleo (en el primer escenario, una más).
pub const SHELL: usize = 5;
/// Cada cuánto comprueba si acertó, y a qué distancia vale.
const CHECK: f32 = 0.46;
const NEAR: f32 = 15.0;
const CLOSE: f32 = 29.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lesson {
    /// Placas o escudo contra lo que más usas.
    Guard(Tool),
    /// Se aparta de tu línea de tiro.
    Evade,
    /// Le sale el arma que más te pega.
    Fang(Part),
    /// Dispara a donde vas a estar.
    Lead,
    /// Cada disparo trae otro hacia el lado al que esquivas (true = abajo).
    Side(bool),
    /// Bombardea tu rincón (en fracción de pantalla).
    Shell(Vec2),
}

impl Lesson {
    pub fn text(self) -> &'static str {
        match self {
            Lesson::Guard(Tool::Cannon) => "SE BLINDÓ CONTRA TU CAÑÓN",
            Lesson::Guard(Tool::Laser) => "SE BLINDÓ CONTRA TU LÁSER",
            Lesson::Guard(Tool::Missile) => "SE BLINDÓ CONTRA TUS MISILES",
            Lesson::Guard(Tool::Bolt) => "SE BLINDÓ CONTRA TUS RAYOS",
            Lesson::Guard(Tool::Drone) => "SE BLINDÓ CONTRA TUS ESCOLTAS",
            Lesson::Guard(Tool::Power) => "SE BLINDÓ CONTRA TU DEFINITIVA",
            Lesson::Evade => "YA ESQUIVA TU MIRA",
            Lesson::Fang(_) => "SACÓ LO QUE MÁS TE DUELE",
            Lesson::Lead => "YA APUNTA A DONDE VAS",
            Lesson::Side(_) => "TE CIERRA EL LADO",
            Lesson::Shell(_) => "BOMBARDEA TU RINCÓN",
        }
    }
}

/// Lo que una nave está averiguando (o ya averiguó) de ti.
#[derive(Clone, Default)]
pub struct Study {
    /// Qué página está llenando (`None` = no te está mirando).
    pub page: Option<Page>,
    /// Avance (0..1) y segundos que lleva.
    pub k: f32,
    pub t: f32,
    /// Dónde cree que vas a estar y cuánto falta para comprobarlo.
    ghost: Vec2,
    check: f32,
    /// Destello de la última comprobación: positivo si acertó.
    blink: f32,
    pub lesson: Option<Lesson>,
    /// Segundos desde que se rearmó.
    pub since: f32,
    /// Ya lo intentó: no vuelve a empezar.
    spent: bool,
    /// Demasiado chica para tener caparazón en este punto del viaje.
    pub soft: bool,
    /// Qué tan abierto está el núcleo (0 cerrado, 1 abierto).
    pub iris: f32,
    bare: bool,
    /// Golpe reciente contra el núcleo cerrado.
    pub clang: f32,
    /// Reloj del bombardeo.
    gun: f32,
    /// Segundos para la próxima andanada (0 = todavía no se ha puesto a contar).
    volley: f32,
}

impl Study {
    /// Cambiaste de nave: lo que llevaba apuntado era de otra.
    pub fn lose_track(&mut self) {
        if self.page.is_some() {
            self.k = 0.0;
            self.t = 0.0;
            self.check = CHECK;
            self.blink = -1.0;
        }
    }
}

impl Foe {
    /// ¿Es de las que protegen su núcleo? Las que reponen piezas no: serían eternas.
    pub fn shelled(&self) -> bool {
        self.ship.max_count >= SHELL
            && !self.study.soft
            && !self.ship.drone
            && matches!(self.role, Role::Grunt | Role::Elite | Role::Nemesis)
            && !self.has(Affix::Regen)
    }

    /// Núcleo cerrado: todavía le queda más de la mitad de lo que lo rodea.
    pub fn shut(&self) -> bool {
        self.shelled() && (self.ship.stats.count as usize - 1) * 2 > self.ship.max_count - 1
    }
}

/// Lo que tarda en cargar una andanada a la vista de todos.
const CHARGE: f32 = 0.55;

/// Qué pieza sale cuando lo que más te pega es `b`.
fn fang(b: Option<Blow>) -> Part {
    match b {
        Some(Blow::Beam | Blow::Bolt) => Part::Lance,
        Some(Blow::Rock | Blow::Fire) => Part::Mortar,
        Some(Blow::Mine | Blow::Wall) => Part::Layer,
        Some(Blow::Swarm | Blow::Crash) => Part::Hangar,
        _ => Part::Turret,
    }
}

/// Hasta dónde llega el árbol en una dirección (vista desde el núcleo, con la nave sin girar).
fn extent(m: &Module, pos: Vec2, rot: f32, angle: f32, r: f32, best: &mut f32) {
    let d = pos.length();
    if d > 0.5 {
        let mut a = pos.to_angle() - angle;
        a = (a + PI).rem_euclid(TAU) - PI;
        // solo estorba lo que de verdad queda en el camino
        if d * a.sin().abs() < m.r + r + 1.0 && a.abs() < PI * 0.5 {
            *best = best.max(d * a.cos() + m.r);
        }
    }
    for c in m.children.iter() {
        // donde va a quedar, no donde viene volando
        let a = rot + c.mount;
        extent(c, pos + Vec2::from_angle(a) * c.dist, a + c.facing, angle, r, best);
    }
}

/// Una pieza nueva que llega volando y se acopla en `angle`, por fuera de todo lo que haya.
fn mount(root: &mut Module, part: Part, r: f32, angle: f32, hp: f32, late: f32) {
    let mut reach = root.r;
    extent(root, Vec2::ZERO, 0.0, angle, r, &mut reach);
    let mut m = Module::new(part, r);
    m.hp *= hp;
    m.max_hp = m.hp;
    m.mount = angle;
    m.base = angle;
    m.dist = reach + r + 1.0;
    m.dock = -late;
    m.id = 1000 + root.children.len() as u16;
    root.children.push(m);
}

/// Rearma una nave con lo que aprendió. Todas las lecciones se notan en su forma.
pub fn adapt(s: &mut Ship, l: Lesson, tough: f32) {
    let root = &mut s.root;
    match l {
        Lesson::Guard(Tool::Cannon | Tool::Laser | Tool::Power) => {
            // un muro de placas entre tu cañón y su núcleo
            for (k, a) in [0.0f32, 0.62, -0.62].into_iter().enumerate() {
                mount(root, Part::Armor, 6.0, a, tough * 1.7, 0.12 * k as f32);
            }
        }
        Lesson::Guard(_) => {
            // lo que persigue o rebota no entra si hay escudo
            mount(root, Part::Shield, 4.5, 0.55, tough * 1.8, 0.0);
            mount(root, Part::Shield, 4.5, -0.55, tough * 1.8, 0.15);
        }
        Lesson::Evade => {
            mount(root, Part::Thruster, 4.5, 2.5, tough, 0.0);
            mount(root, Part::Thruster, 4.5, -2.5, tough, 0.1);
        }
        Lesson::Fang(p) => {
            let r = part_radius(p, 1, false);
            mount(root, p, r, 0.7, tough * 1.2, 0.0);
            mount(root, p, r, -0.7, tough * 1.2, 0.15);
        }
        Lesson::Lead => mount(root, Part::Turret, 6.0, 0.0, tough * 1.2, 0.0),
        Lesson::Side(_) => {
            mount(root, Part::Turret, 4.5, 0.9, tough, 0.0);
            mount(root, Part::Turret, 4.5, -0.9, tough, 0.1);
        }
        Lesson::Shell(_) => mount(root, Part::Mortar, 6.0, 0.35, tough * 1.2, 0.0),
    }
    s.docking = true;
    s.refresh();
    s.max_count = s.max_count.max(s.stats.count as usize);
}

/// Para pruebas: PULSO_LEE=0.3 hace de alguien que casi no se deja leer.
fn slow() -> f32 {
    if DEBUG {
        if let Some(k) = std::env::var("PULSO_LEE").ok().and_then(|v| v.parse().ok()) {
            return k;
        }
    }
    1.0
}

impl Run {
    /// Cuántos escenarios llevas, con decimales: el que estás jugando cuenta según avanza.
    fn voyage(&self, frac: f32) -> f32 {
        (self.visited.len() as f32 - 1.0 + frac).max(0.0)
    }

    /// Lo que se sabe de ti sin que nadie te escanee: cada número sale de la partida.
    pub fn known(&self) -> [f32; PAGES] {
        let m = &self.mind;
        let f = &self.file;
        let dodges = (m.dodge[0] + m.dodge[1]) as f32;
        let flown: f32 = m.grid.iter().sum();
        let hurt = self.weak.total() as f32;
        [
            dodges / 200.0,
            flown / 1500.0,
            self.ships as f32 / 700.0,
            hurt / 28.0 + self.time / 3200.0,
            f.pulses as f32 / 34.0 + f.held / 560.0,
            f.ults as f32 / 20.0 + self.ult_lv as f32 / 13.0,
            self.taken.len() as f32 / 30.0,
            m.samples as f32 / 18000.0 + m.reading() * 0.35,
        ]
        .map(|x| x * slow())
    }

    /// El dato de una página, con sus números.
    pub fn datum(&self, p: Page) -> String {
        match p {
            Page::Dodge => match self.mind.lean() {
                Some((down, k)) => {
                    let side = if down { "ABAJO" } else { "ARRIBA" };
                    format!("{side} · {:.0}%", k * 100.0)
                }
                None => "A LOS DOS LADOS".into(),
            },
            Page::Haunt => crate::corazon::corner_name(self.mind.haunt().0),
            Page::Weapon => match self.arms.top() {
                Some((t, k)) => format!("{} · {:.0}% DEL DAÑO", t.name(), k * 100.0),
                None => "TODAVÍA NADA".into(),
            },
            Page::Hurt => {
                let total = self.weak.total();
                match self.weak.ranking().first() {
                    Some((b, n)) if total > 0 => format!("{} · {n} DE {total}", b.short()),
                    _ => "TODAVÍA NADA".into(),
                }
            }
            Page::Pulse => {
                let n = self.file.pulses;
                if n == 0 {
                    "NO LO SUELTAS".into()
                } else if self.file.held / n as f32 > 11.0 {
                    format!("{n} VECES · LO GUARDAS")
                } else {
                    format!("{n} VECES · LO SUELTAS PRONTO")
                }
            }
            Page::Power => self.ult.map_or("NINGUNA".into(), |u| u.name().into()),
            Page::Deck if self.taken.len() == 1 => "1 TARJETA".into(),
            Page::Deck => format!("{} TARJETAS", self.taken.len()),
            Page::Reflex => format!("ADIVINO UN {:.0}%", self.mind.reading() * 100.0),
        }
    }

    /// Lo que aprende una nave al terminar de mirarte.
    pub fn lesson(&self, p: Page) -> Lesson {
        match p {
            Page::Dodge => match self.mind.lean() {
                Some((down, _)) => Lesson::Side(down),
                None => Lesson::Lead,
            },
            Page::Haunt => Lesson::Shell(self.mind.haunt().0),
            Page::Weapon => {
                let t = self.arms.top().map_or(Tool::Cannon, |x| x.0);
                if t == Tool::Cannon && gen_range(0, 5) < 2 {
                    Lesson::Evade
                } else {
                    Lesson::Guard(t)
                }
            }
            Page::Hurt => Lesson::Fang(fang(self.weak.worst())),
            _ => Lesson::Lead,
        }
    }

    /// Con qué nacen algunas naves, según las páginas que ya cerró.
    pub fn inborn(&self) -> Option<Lesson> {
        let v: Vec<Page> = SCANS.into_iter().filter(|p| self.file.knows(*p)).collect();
        if v.is_empty() || gen_range(0.0, 1.0) > 0.10 + 0.07 * v.len() as f32 {
            return None;
        }
        Some(self.lesson(v[gen_range(0, v.len())]))
    }
}

impl Game {
    // ───────────────────────── el núcleo cerrado ─────────────────────────

    /// Le pegaste a un núcleo cerrado: suena a metal y, la primera vez, se explica.
    pub fn clang(&mut self, fi: usize, p: Vec2) {
        let f = &mut self.foes[fi];
        f.study.clang = 0.1;
        self.parts.burst(p, Ramp::Steel, 2, 90.0, 0.18);
        if self.run.file.clang <= 0.0 {
            self.run.file.clang = 0.16;
            self.snd(Sfx::Hit);
        }
        if !self.run.file.told[0] && self.tip.is_none() {
            self.run.file.told[0] = true;
            self.tip = Some((
                "NÚCLEO CERRADO".into(),
                "ARRÁNCALE LA MITAD DE LAS PIEZAS PARA ABRIRLO".into(),
                6.0,
            ));
        }
    }

    /// Los núcleos que se abren y se cierran, y las naves que te estudian.
    pub fn update_studies(&mut self, dt: f32) {
        self.run.file.clang -= dt;
        self.run.file.wait -= dt;
        if let Some((_, t)) = &mut self.run.file.seal {
            *t += dt;
        }
        let b = self.bounds;
        let player = self.player;
        let tough = self.run.toughness();
        let mut opened = Vec::new();
        let mut cut = Vec::new();
        let mut taught = Vec::new();
        let mut lost = Vec::new();
        let mut lobs = Vec::new();
        let mut fans = Vec::new();
        let every = (5.4 - 0.32 * self.run.deep()).max(3.4) / (1.0 + 0.3 * self.run.push());
        let calm = self.run.visited.len() <= 1 && self.run.lap == 0;
        let quiet = !self.alive || self.events.iter().any(|e| e.kind == Ev::Vista);
        let mind = &self.run.mind;
        let hurry = 1.0 + 2.0 * self.run.file.press;
        let ahead = Vec2::from_angle(self.aim);
        let across = vec2(-ahead.y, ahead.x);
        let exposed = self.forge.open;
        for (i, f) in self.foes.iter_mut().enumerate() {
            f.study.clang -= dt;
            f.study.blink -= f.study.blink.signum() * dt.min(f.study.blink.abs());
            if f.study.lesson.is_some() {
                f.study.since += dt;
            }
            if f.role == Role::Forged {
                let goal = if exposed { 1.0 } else { 0.0 };
                f.study.iris += (goal - f.study.iris) * (1.0 - (-9.0 * dt).exp());
            }
            if !f.shelled() || f.ship.dead {
                continue;
            }
            let shut = f.shut();
            let goal = if shut { 0.0 } else { 1.0 };
            f.study.iris += (goal - f.study.iris) * (1.0 - (-9.0 * dt).exp());
            if shut {
                f.study.bare = false;
            } else if !f.study.bare {
                f.study.bare = true;
                opened.push(f.ship.pos);
                if f.study.page.take().is_some() {
                    f.study.spent = true;
                    cut.push(f.ship.pos);
                }
            }
            let p = f.ship.pos;
            // las grandes, mientras están enteras, sueltan todas sus torretas a la vez
            let guns = f.ship.stats.turrets as i32;
            let inside = p.x < b.x - 12.0 && p.x > 80.0 && p.y > 0.0 && p.y < b.y;
            if shut && guns >= 3 && f.ship.max_count >= 8 && f.team == 0 && inside && !f.ship.docking && !quiet && !calm
            {
                if f.study.volley == 0.0 {
                    f.study.volley = gen_range(1.6, 3.0);
                }
                let was = f.study.volley;
                f.study.volley -= dt;
                if was > CHARGE && f.study.volley <= CHARGE {
                    self.sfx.push(Sfx::Fuse);
                }
                if f.study.volley <= 0.0 {
                    f.study.volley = every * gen_range(0.85, 1.2);
                    fans.push((p, (guns + 2).min(9), f.drill, f.gene));
                }
            } else if f.study.volley < CHARGE && f.study.volley != 0.0 {
                f.study.volley = 1.0;
            }
            if f.study.lesson == Some(Lesson::Evade) && p.x < b.x - 10.0 {
                // tu cañón dispara derecho: se sale de esa línea
                let d = p - player;
                let side = d.dot(across);
                let room = f.ship.reach + 13.0;
                if d.dot(ahead) > 20.0 && side.abs() < room {
                    let s = if side.abs() < 2.0 { f.off.dot(across) } else { side };
                    let s = if s < 0.0 { -1.0 } else { 1.0 };
                    f.want = (f.want + across * s * (room - side.abs()) * 1.5).clamp_length_max(60.0);
                }
            }
            if let Some(Lesson::Shell(at)) = f.study.lesson {
                f.study.gun -= dt;
                if f.study.gun <= 0.0 && p.x < b.x - 6.0 && p.x > 60.0 && !f.ship.docking {
                    f.study.gun = gen_range(3.0, 4.0);
                    lobs.push((p, at * b));
                }
            }
            let Some(page) = f.study.page else { continue };
            // te está mirando
            f.study.t += dt;
            f.study.check -= dt;
            f.study.k += 0.035 * hurry * dt;
            let far = p.x > b.x + 4.0 || p.x < -4.0 || p.y < -10.0 || p.y > b.y + 10.0;
            if quiet || far {
                f.study.page = None;
                f.study.spent = true;
                continue;
            }
            if f.study.check <= 0.0 {
                let d = f.study.ghost.distance(player);
                let (step, blink) = if d < NEAR {
                    (0.27, 0.3)
                } else if d < CLOSE {
                    (0.15, 0.2)
                } else {
                    (-0.05, -0.35)
                };
                if f.study.t > CHECK {
                    f.study.k = (f.study.k + step).max(0.0);
                    f.study.blink = blink;
                }
                f.study.check = CHECK;
                f.study.ghost = mind.foresee(CHECK).unwrap_or(player);
            }
            if f.study.k >= 1.0 {
                f.study.page = None;
                f.study.spent = true;
                taught.push((i, page));
            } else if f.study.t > 7.5 {
                f.study.page = None;
                f.study.spent = true;
                lost.push(p);
            }
        }
        for p in opened {
            self.ring_fx(p, 90.0, 0.3, Ramp::Gold);
            self.parts.burst(p, Ramp::Gold, 10, 90.0, 0.3);
            self.snd(Sfx::Split);
        }
        for p in cut {
            self.blinded(p);
        }
        for p in lost {
            // no hubo manera de adivinarte
            self.float_text(p - vec2(0.0, 12.0), "NO TE PUDO LEER", Ramp::Cyan);
            self.charge_pulse(0.10);
            self.run.file.blind += 1;
        }
        for (i, page) in taught {
            self.teach_foe(i, page, tough);
        }
        for (p, n, drill, gene) in fans {
            let speed = 82.0 * self.bspeed();
            let d = dir_or(self.player - p, Vec2::NEG_X);
            let gap = if n % 2 == 0 { 0.15 } else { 0.17 };
            for k in 0..n {
                let a = (k as f32 - (n - 1) as f32 * 0.5) * gap;
                self.enemy_shot(p + rot(d, a) * 8.0, rot(d, a) * speed, crate::jefes::ShotKind::Dot);
                if let Some(e) = self.ebullets.last_mut() {
                    e.gene = gene;
                }
                if drill {
                    self.sharpen();
                }
            }
            self.ring_fx(p, 120.0, 0.3, if drill { Ramp::Gold } else { Ramp::Red });
            self.flash_light(p, vec3(1.0, 0.4, 0.4), 70.0, 1.6, 0.2);
            self.snd(Sfx::Shell);
        }
        for (p, at) in lobs {
            let v = dir_or(at - p, Vec2::NEG_X) * 58.0 * self.bspeed();
            for a in [-0.16f32, 0.0, 0.16] {
                self.enemy_shot(p, rot(v, a), crate::jefes::ShotKind::Orb);
            }
        }
        self.start_study(quiet);
        self.update_chips(dt);
        self.update_file(dt);
    }

    /// Le cortaste el escaneo.
    pub fn blinded(&mut self, p: Vec2) {
        self.run.file.blind += 1;
        self.float_text(p - vec2(0.0, 12.0), "¡A CIEGAS!", Ramp::Cyan);
        self.parts.ring(p, Ramp::Cyan, 26, 110.0, 0.35);
        self.add_score(300, p, false);
        self.spawn_gems(p, 4);
        self.charge_pulse(0.08);
    }

    /// Terminó: se rearma contra ti y manda el dato.
    fn teach_foe(&mut self, i: usize, page: Page, tough: f32) {
        let l = self.run.lesson(page);
        let f = &mut self.foes[i];
        adapt(&mut f.ship, l, tough);
        f.study.lesson = Some(l);
        f.study.since = 0.0;
        f.study.gun = 1.4;
        let p = f.ship.pos;
        let gene = f.gene;
        self.run.file.sent += 1;
        self.run.file.chips.push(Chip { from: p, t: 0.0, page });
        self.texts.push(FloatText {
            pos: p - vec2(0.0, 14.0),
            text: l.text().into(),
            life: 1.9,
            ramp: Ramp::Red,
        });
        self.ring_fx(p, 130.0, 0.45, Ramp::Red);
        self.push_wave(p, 0.8, 260.0);
        self.flash_light(p, vec3(1.0, 0.2, 0.35), 90.0, 1.8, 0.4);
        self.snd(Sfx::Grow);
        // sus crías heredan la forma nueva
        self.run.lin.taught(gene, &self.foes[i].ship.root);
        self.note(&format!("estudio {page:?} {l:?}"));
    }

    /// Escoge quién te estudia ahora.
    fn start_study(&mut self, quiet: bool) {
        if quiet || self.run.file.wait > 0.0 || self.run.time < 24.0 {
            return;
        }
        self.run.file.wait = 0.7;
        let deep = self.run.deep();
        let busy = self.foes.iter().filter(|f| f.study.page.is_some()).count();
        let press = self.run.file.press;
        if busy >= if deep >= 3.0 { 2 } else { 1 } + (press > 0.5) as usize || self.nest.busy() {
            return;
        }
        let (b, p) = (self.bounds, self.player);
        let mut c: Vec<usize> = (0..self.foes.len())
            .filter(|&i| {
                let f = &self.foes[i];
                let q = f.ship.pos;
                f.shut()
                    && f.team == 0
                    && !f.study.spent
                    && f.study.lesson.is_none()
                    && !f.ship.docking
                    && f.ship.solid()
                    && f.t > 0.7
                    && q.x < b.x - 10.0
                    && q.x > b.x * 0.34
                    && q.y > 10.0
                    && q.y < b.y - 6.0
                    && q.distance(p) < 400.0
            })
            .collect();
        c.sort_by_key(|&i| std::cmp::Reverse(self.foes[i].ship.max_count));
        c.truncate(3);
        if c.is_empty() {
            return;
        }
        let i = c[gen_range(0, c.len())];
        let page = self.run.file.next_scan();
        self.run.file.wait = (13.0 - 0.8 * deep).max(8.0) * gen_range(0.8, 1.25) / (1.0 + press);
        let ghost = self.run.mind.foresee(CHECK).unwrap_or(p);
        let f = &mut self.foes[i];
        f.study.page = Some(page);
        f.study.k = 0.0;
        f.study.t = 0.0;
        f.study.ghost = ghost;
        f.study.check = CHECK;
        let at = f.ship.pos;
        self.ring_fx(at, 70.0, 0.35, Ramp::Red);
        self.snd(Sfx::Read);
        self.note(&format!("escanea {page:?}"));
        if !self.run.file.told[1] {
            self.run.file.told[1] = true;
            self.tip = Some((
                "TE ESTÁN ESTUDIANDO".into(),
                "ROMPE LA NAVE ANTES DE QUE TERMINE, O MUÉVETE RARO".into(),
                7.0,
            ));
        }
    }

    /// Pruebas: trae una nave que te estudia; con `now`, la que esté mirando termina ya.
    pub fn debug_study(&mut self, now: bool) {
        if now {
            for f in self.foes.iter_mut().filter(|f| f.study.page.is_some()) {
                f.study.k = 1.0;
            }
            return;
        }
        let b = self.bounds;
        let more = std::env::var("PULSO_GRANDE").ok().and_then(|s| s.parse::<f32>().ok());
        let tier = self.run.tier() + more.unwrap_or(1.0);
        let n = std::env::var("PULSO_CLASE").ok().and_then(|s| s.parse::<usize>().ok());
        let class = [Class::Common, Class::Fortress, Class::Lancer][n.unwrap_or_else(|| gen_range(0, 3)) % 3];
        let (root, _) = forge(class, tier, false);
        let mut s = Ship::new(root, class, Theme::random(), vec2(b.x * 0.7, b.y * 0.45));
        s.spawn = 0.0;
        s.ang = PI;
        scale_hp(&mut s.root, self.run.toughness());
        let at = s.pos;
        let mut f = Foe::new(
            s,
            Path::Post {
                at,
                stay: 60.0,
                exit: vec2(-20.0, 50.0),
                spin: if class == Class::Fortress { 0.4 } else { 0.0 },
            },
            Role::Grunt,
        );
        f.study.page = Some(self.run.file.next_scan());
        f.study.ghost = self.player;
        f.study.check = CHECK;
        self.foes.push(f);
    }

    fn update_chips(&mut self, dt: f32) {
        let mut got = Vec::new();
        self.run.file.chips.retain_mut(|c| {
            c.t += dt;
            if c.t >= FLIGHT {
                got.push(c.page);
                return false;
            }
            true
        });
        for p in got {
            self.run.file.data[p as usize] += 0.16;
            self.snd(Sfx::Gem);
        }
    }

    /// Hace cuentas con lo que sabe y, si toca, cierra una página.
    fn update_file(&mut self, dt: f32) {
        self.run.file.rest -= dt;
        self.run.file.look -= dt;
        if self.run.file.ambush > 0.0 {
            self.run.file.ambush -= dt;
            if self.run.file.ambush <= 0.0 && self.stage == Stage::Waves && self.nest.depth == 0 {
                self.spawn_formation(Formation::Swarm, false);
            }
        }
        if self.run.file.look > 0.0 || !self.alive || self.run.zone == Zone::Heart {
            return;
        }
        self.run.file.look = 0.5;
        let known = self.run.known();
        let u = self.run.voyage(self.stage_part());
        self.update_press(u);
        let Some(p) = self.run.file.review(known, u) else {
            return;
        };
        // no interrumpe a la voz ni cierra dos seguidas
        if self.run.file.rest > 0.0 || self.run.mind.voice.is_some() || self.stage != Stage::Waves {
            return;
        }
        self.run.file.rest = 9.0;
        self.run.file.close(p);
        self.run.mind.say(p.verdict());
        self.snd(Sfx::Slam);
        self.shake = self.shake.max(2.0);
        self.note(&format!("pagina {p:?} {:.2?}", self.run.file.fill));
    }

    /// Si a estas alturas del viaje sabe menos de lo que debería, aprieta: todo se pone más difícil
    /// y, a cambio, la página que menos tiene se le va llenando sola. Cuando te alcanza, afloja.
    fn update_press(&mut self, u: f32) {
        let (_, long) = span(self.run.lap);
        let due = (u / long as f32).min(1.0);
        let lag = due - self.run.file.share();
        let fighting = matches!(self.stage, Stage::Waves | Stage::Boss) && !self.rift.on();
        // nadie se presenta con él gritando encima
        let loud = fighting && !self.staging() && !self.debut() && !self.titan_hush();
        let f = &mut self.run.file;
        if fighting {
            // el primer escenario es para conocerse: ahí todavía no hay a quién alcanzar
            let goal = if u < 1.0 {
                0.0
            } else {
                ((lag - LATE) / FAR).clamp(0.0, 1.0)
            };
            f.press += (goal - f.press) * 0.07;
            if f.press > 0.02 {
                let open = ALL_PAGES
                    .into_iter()
                    .filter(|p| !f.done.contains(p))
                    .min_by(|a, b| f.fill[*a as usize].total_cmp(&f.fill[*b as usize]));
                if let Some(p) = open {
                    f.data[p as usize] += 0.5 * FEED * f.press;
                }
            }
        }
        if self.stage == Stage::Boss && (f.hold > 0.0 || f.read_len > 0.0 && f.read < 1.0) {
            // mientras lo sostiene, lee: la página que menos tiene se va llenando
            let open = ALL_PAGES
                .into_iter()
                .filter(|p| !f.done.contains(p))
                .min_by(|a, b| f.fill[*a as usize].total_cmp(&f.fill[*b as usize]));
            if let Some(p) = open {
                f.data[p as usize] += 0.5 * FEED * (0.3 + f.hold);
            }
            if loud && f.hold > 0.3 && !f.hold_said && self.stage_t > 6.0 && self.run.mind.voice.is_none() {
                f.hold_said = true;
                self.run.mind.say("A ESTE LO SOSTENGO YO. TODAVÍA TE ESTOY LEYENDO.");
            }
        }
        let f = &mut self.run.file;
        if !f.pressed && f.press > 0.25 && loud {
            f.pressed = true;
            self.run.mind.say("NO TE DEJAS LEER. ENTONCES APRIETO.");
            self.banner("EL CORAZÓN APRIETA", "TE VA A LEER POR LAS MALAS", Ramp::Red);
            self.snd(Sfx::Warning);
            self.shake = self.shake.max(3.0);
            self.note(&format!("aprieta: lee {:.2} debe {due:.2}", self.run.file.share()));
        } else if f.pressed && f.press < 0.05 && loud {
            f.pressed = false;
            self.run.mind.say("YA TE ALCANCÉ. AFLOJO.");
            self.note("afloja");
        }
    }

    /// Qué tan atrás va en leerte, de 0 (al día) a 1. El primer escenario es para conocerse.
    pub fn read_lag(&self) -> f32 {
        if self.run.zone == Zone::Heart || self.duo_on() {
            return 0.0;
        }
        let u = self.run.voyage(self.stage_part());
        if u < 1.0 {
            return 0.0;
        }
        let (_, long) = span(self.run.lap);
        let due = (u / long as f32).min(1.0);
        ((due - self.run.file.share() - LATE) / FAR).clamp(0.0, 1.0)
    }

    /// Llega un jefe: si el Corazón va atrasado, lo sostiene para alcanzar a leerte en la pelea.
    pub fn start_hold(&mut self) {
        let lag = self.read_lag();
        let first = self.run.cleared == 0 && self.run.lap == 0;
        // los titanes y los definitivos ya traen su propio paso; y entre dos cada quien tiene medio
        let gated = !self.duo_on()
            && self.run.zone != Zone::Heart
            && !matches!(
                self.run.boss.kind,
                crate::forja::BossKind::Last(_) | crate::forja::BossKind::Titan(_)
            );
        let f = &mut self.run.file;
        f.hold = lag;
        f.hold_said = false;
        f.read = 0.0;
        f.holding = 0.0;
        f.read_len = match (gated, first) {
            (false, _) => 0.0,
            (_, true) => READ_FIRST,
            _ => READ * (1.0 + 0.5 * lag),
        };
    }

    /// ¿Sigue leyendo esta pelea? Mientras tanto, al jefe no se le acaba la vida.
    pub fn reading(&self) -> bool {
        let f = &self.run.file;
        f.read_len > 0.0 && f.read < 1.0 && self.stage == Stage::Boss
    }

    /// Cuánto lleva leído de la pelea, para la raya de encima de la barra.
    pub fn read_bar(&self) -> Option<f32> {
        (self.reading() && self.boss.is_some() && !self.staging()).then_some(self.run.file.read)
    }

    /// Un golpe que lo habría tumbado no entró: el Corazón lo está sosteniendo.
    pub fn held_up(&mut self) {
        let f = &mut self.run.file;
        f.holding = 0.7;
        if !f.hold_told {
            f.hold_told = true;
            self.tip = Some((
                "EL CORAZÓN TE LEE".into(),
                "MIENTRAS LEE LA PELEA, NO DEJA CAER AL JEFE".into(),
                7.0,
            ));
        }
    }

    /// La lectura avanza mientras de verdad se pelea.
    pub fn tick_read(&mut self, dt: f32) {
        let fighting = self.stage == Stage::Boss && self.boss.is_some() && !self.staging() && !self.debut();
        let f = &mut self.run.file;
        let held = f.holding > 0.0;
        f.holding = (f.holding - dt).max(0.0);
        if !fighting || f.read_len <= 0.0 || f.read >= 1.0 {
            return;
        }
        f.read = (f.read + dt * if held { HURRY } else { 1.0 } / f.read_len).min(1.0);
        if f.read >= 1.0 {
            self.snd(Sfx::Read);
            if held {
                self.float_text(self.player + vec2(0.0, -18.0), "YA TE LEYÓ", Ramp::Red);
            }
            self.note("ya leyo la pelea");
        }
    }

    /// Cuánto más aguanta el jefe por eso (1 = lo de siempre).
    pub fn read_hold(&self) -> f32 {
        1.0 + HOLD * self.run.file.hold
    }

    /// ¿Está apretando? (para el marcador)
    pub fn pressing(&self) -> bool {
        self.run.file.pressed
    }

    /// Qué parte del escenario va (0..1).
    fn stage_part(&self) -> f32 {
        match self.stage {
            Stage::Intro => 0.0,
            Stage::Waves => (self.stage_t / waves_len(self.run.zone)).min(0.98),
            _ => 0.99,
        }
    }

    /// Al salir de un escenario se cierran las páginas que ya tocaban.
    pub fn settle_file(&mut self) {
        let known = self.run.known();
        let u = self.run.visited.len() as f32;
        while let Some(p) = self.run.file.review(known, u) {
            self.run.file.close(p);
            self.note(&format!("pagina {p:?} al salir"));
        }
    }

    /// Soltaste el Pulso: queda anotado y, si ya cerró esa página, lo aprovecha.
    pub fn note_pulse(&mut self) {
        self.run.file.pulses += 1;
        self.run.file.held += self.run.mind.full_t.min(60.0);
        if self.run.file.knows(Page::Pulse) && self.run.file.ambush <= 0.0 && gen_range(0, 2) == 0 {
            self.run.file.ambush = 2.2;
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// Los núcleos: cerrados llevan un iris de acero; abiertos, laten.
    pub fn draw_irises(&self) {
        let t = self.time;
        for f in self
            .foes
            .iter()
            .filter(|f| (f.shelled() || f.role == Role::Forged) && !f.ship.dead)
        {
            let s = &f.ship;
            if s.root.hit > 0.0 && f.study.clang <= 0.0 {
                continue;
            }
            let (p, r) = (s.pos, s.root.r);
            let c = Vec2::new(p.x.floor() + 0.5, p.y.floor() + 0.5);
            let fade = s.fade;
            let shut = 1.0 - f.study.iris;
            if shut < 0.98 {
                // abierto: el corazón de la nave, al aire
                let k = 0.5 + 0.5 * (t * 9.0 + p.x * 0.05).sin();
                disc(c, r * 0.62, alpha(s.theme.accent, fade));
                disc(c, r * (0.30 + 0.16 * k), alpha(WHITE, fade));
                ring(c, r + 1.5 + 1.5 * k, alpha(pal(11), 0.75 * fade));
            }
            if shut > 0.02 {
                let clang = f.study.clang > 0.0;
                let q = r * 0.96;
                let edge = if clang { WHITE } else { pal(20) };
                draw_poly(c.x, c.y, 6, q, s.ang.to_degrees(), alpha(pal(25), fade * shut));
                // seis hojas que se cierran girando
                let open = (1.0 - shut) * q;
                for k in 0..6 {
                    let a = s.ang + k as f32 * TAU / 6.0;
                    let v = |a: f32, d: f32| c + Vec2::from_angle(a) * d;
                    let (o1, o2) = (v(a, q), v(a + TAU / 6.0, q));
                    let tip = v(a + TAU / 6.0 + 0.55, open + 0.8);
                    let col = if clang {
                        WHITE
                    } else if k % 2 == 0 {
                        pal(21)
                    } else {
                        pal(22)
                    };
                    draw_triangle(o1, o2, tip, alpha(col, fade));
                    line(o2, tip, 1.0, alpha(pal(24), fade));
                }
                draw_poly_lines(c.x, c.y, 6, q, s.ang.to_degrees(), 1.0, alpha(edge, fade));
                let eye = if f.study.page.is_some() && (t * 8.0).fract() < 0.6 {
                    pal(26)
                } else {
                    pal(7)
                };
                draw_rectangle(c.x.floor() - 0.0, c.y.floor(), 1.0, 1.0, alpha(eye, fade));
            }
            // cargando la andanada: el aro se cierra sobre el núcleo
            let v = f.study.volley;
            if v > 0.0 && v < CHARGE && f.shut() {
                let k = 1.0 - v / CHARGE;
                let col = if f.drill { pal(11) } else { pal(29) };
                ring(c, r + 3.0 + 26.0 * (1.0 - k), alpha(col, 0.35 + 0.6 * k));
                ring(c, r + 3.0 + 15.0 * (1.0 - k), alpha(WHITE, 0.7 * k));
                disc(c, 1.0 + r * 0.5 * k, alpha(WHITE, 0.8 * k));
            }
            // las piezas que faltan por arrancar, en un arco
            if f.first >= 0.0 && f.shut() {
                let half = (s.max_count - 1) / 2;
                let left = (s.stats.count as usize - 1 - half) as f32 / (s.max_count - 1 - half).max(1) as f32;
                let n = 12;
                for k in 0..n {
                    let on = (k as f32 + 0.5) / n as f32 <= left;
                    let a = -PI * 0.5 + (k as f32 + 0.5) / n as f32 * TAU;
                    let q = c + Vec2::from_angle(a) * (r + 3.0);
                    let col = if on { pal(10) } else { alpha(pal(23), 0.6) };
                    draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(col, fade));
                }
            }
        }
    }

    /// Las que te están estudiando: el haz, tu silueta y cuánto les falta.
    pub fn draw_studies(&self, atlas: &Atlas) {
        let t = self.time;
        if !self.alive || self.mode != Mode::Play {
            return;
        }
        for f in &self.foes {
            let y = &f.study;
            if y.page.is_none() {
                continue;
            }
            let (a, g) = (f.ship.pos, y.ghost);
            let show = (y.t / 0.25).min(1.0);
            let good = y.blink > 0.0;
            let miss = y.blink < 0.0;
            let c = if miss { pal(18) } else { pal(26) };
            // el haz: dos bordes, un relleno tenue y líneas que lo recorren
            let d = dir_or(g - a, Vec2::NEG_X);
            let n = vec2(-d.y, d.x);
            let w = 12.0 * show;
            let (g1, g2) = (g + n * w, g - n * w);
            draw_triangle(a, g1, g2, alpha(c, 0.10 + if good { 0.10 } else { 0.0 }));
            dashed(a, g1, 3.0, t * 36.0, alpha(c, 0.45 * show));
            dashed(a, g2, 3.0, t * 36.0, alpha(c, 0.45 * show));
            for k in 0..3 {
                let u = (t * 0.9 + k as f32 / 3.0).fract();
                let m = a.lerp(g, u);
                line(m + n * w * u, m - n * w * u, 1.0, alpha(c, 0.5 * u));
            }
            // tu silueta, donde cree que vas a estar
            let k = 0.35 + 0.25 * (1.0 - (y.check / CHECK).clamp(0.0, 1.0));
            let tint = if miss {
                Color::new(0.2, 0.9, 1.0, 0.35)
            } else {
                Color::new(1.0, 0.2, 0.4, k)
            };
            atlas.draw(self.run.form.hull(), g, self.heading(), tint);
            // esquinas de mira
            let s = 10.0 + 6.0 * (y.check / CHECK).clamp(0.0, 1.0);
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let q = (g + vec2(sx, sy) * s).floor();
                let e = if good { WHITE } else { alpha(c, 0.9) };
                draw_rectangle(q.x.min(q.x - sx * 3.0), q.y, 4.0, 1.0, e);
                draw_rectangle(q.x, q.y.min(q.y - sy * 3.0), 1.0, 4.0, e);
            }
            // cuánto lleva, encima de la nave: un ojo y su barra
            let q = (a - vec2(14.0, f.ship.reach + 13.0)).floor();
            draw_rectangle(q.x - 10.0, q.y - 2.0, 39.0, 8.0, alpha(pal(25), 0.8));
            draw_rectangle(q.x - 7.0, q.y, 5.0, 1.0, pal(29));
            draw_rectangle(q.x - 8.0, q.y + 1.0, 7.0, 2.0, pal(29));
            draw_rectangle(q.x - 7.0, q.y + 3.0, 5.0, 1.0, pal(29));
            let look = (d.x * 1.4).round();
            draw_rectangle(q.x - 5.0 + look, q.y + 1.0, 2.0, 2.0, pal(25));
            draw_rectangle(q.x, q.y, 27.0, 4.0, pal(23));
            draw_rectangle(
                q.x,
                q.y,
                (27.0 * y.k.min(1.0)).round(),
                4.0,
                if good { WHITE } else { pal(26) },
            );
            // y otra vez alrededor de tu silueta
            for i in 0..10 {
                let u = (i as f32 + 0.5) / 10.0;
                let q = g + Vec2::from_angle(-PI * 0.5 + u * TAU) * 17.0;
                let on = u <= y.k;
                let q = q.floor();
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, alpha(pal(25), 0.7));
                draw_rectangle(
                    q.x - 0.0,
                    q.y - 0.0,
                    if on { 2.0 } else { 1.0 },
                    if on { 2.0 } else { 1.0 },
                    if on { pal(29) } else { alpha(pal(27), 0.8) },
                );
            }
        }
        // los datos que ya van en camino
        let to = vec2(12.0, self.bounds.y - 10.0);
        for c in &self.run.file.chips {
            let u = (c.t / FLIGHT).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let mid = (c.from + to) * 0.5 - vec2(0.0, 60.0);
            let at = |e: f32| c.from.lerp(mid, e).lerp(mid.lerp(to, e), e);
            let p = at(e);
            for k in 1..7 {
                let q = at((e - 0.035 * k as f32).max(0.0)).floor();
                draw_rectangle(q.x, q.y, 2.0, 2.0, alpha(pal(26), 0.7 - 0.1 * k as f32));
            }
            let q = p.floor();
            draw_rectangle(q.x - 4.0, q.y - 5.0, 9.0, 11.0, pal(25));
            draw_rectangle(q.x - 3.0, q.y - 4.0, 7.0, 9.0, pal(29));
            for k in 0..3 {
                draw_rectangle(q.x - 2.0, q.y - 2.0 + 2.0 * k as f32, 5.0, 1.0, pal(7));
            }
        }
    }

    pub fn study_lights(&self, v: &mut Vec<Light>) {
        for f in self.foes.iter().filter(|f| f.study.page.is_some()) {
            v.push(Light {
                pos: f.study.ghost,
                z: 16.0,
                radius: 46.0,
                color: vec3(1.0, 0.2, 0.4),
                intensity: 0.5 + 0.9 * f.study.k,
            });
        }
        for f in self.foes.iter().filter(|f| f.shelled() && f.study.iris > 0.5) {
            v.push(Light {
                pos: f.ship.pos,
                z: 18.0,
                radius: 34.0,
                color: vec3(1.0, 0.85, 0.4),
                intensity: 0.9 + 0.4 * (self.time * 9.0).sin(),
            });
        }
    }

    /// El expediente en chiquito, abajo a la izquierda: una marca por página.
    pub fn draw_file_pips(&self, x: f32, y: f32) {
        let f = &self.run.file;
        for (i, p) in ALL_PAGES.into_iter().enumerate() {
            let q = vec2(x + i as f32 * 5.0, y);
            let done = f.has(p);
            draw_rectangle(q.x, q.y, 4.0, 5.0, pal(25));
            let k = f.fill[p as usize].min(1.0);
            if done {
                let hot = f
                    .seal
                    .is_some_and(|(s, t)| s == p && t < 2.4 && (t * 9.0).fract() < 0.5);
                draw_rectangle(q.x, q.y, 3.0, 5.0, if hot { WHITE } else { pal(8) });
            } else {
                draw_rectangle(q.x, q.y, 3.0, 5.0, pal(23));
                let h = (5.0 * k).floor();
                draw_rectangle(q.x, q.y + 5.0 - h, 3.0, h, pal(27));
            }
        }
    }

    /// La tira del expediente en la pantalla de rutas.
    pub fn draw_file_strip(&self, txt: &Txt, mats: &Mats, cx: f32, y: f32, w: f32) {
        let f = &self.run.file;
        let seals = crate::sellos::seals(self.run.lap);
        let (pitch, sw) = crate::sellos::seal_pitch(seals.len());
        let side = pitch * seals.len() as f32;
        let gap = 14.0;
        let cell = ((w - side - gap) / PAGES as f32).floor();
        let x0 = (cx - (cell * PAGES as f32 + gap + side) * 0.5).round();
        for (i, p) in ALL_PAGES.into_iter().enumerate() {
            let x = x0 + i as f32 * cell;
            let done = f.has(p);
            let k = f.fill[p as usize].min(1.0);
            draw_rectangle(x, y, cell - 2.0, 15.0, Color::new(0.05, 0.03, 0.08, 0.9));
            let c = if done { pal(8) } else { pal(23) };
            draw_rectangle(x, y, cell - 2.0, 1.0, c);
            draw_rectangle(x, y + 14.0, cell - 2.0, 1.0, c);
            draw_rectangle(x, y, 1.0, 15.0, c);
            draw_rectangle(x + cell - 3.0, y, 1.0, 15.0, c);
            if !done {
                let full = cell - 6.0;
                draw_rectangle(x + 2.0, y + 11.0, full, 2.0, pal(24));
                draw_rectangle(x + 2.0, y + 11.0, (full * k).round(), 2.0, pal(27));
            }
            draw_icon(
                p.icon(),
                vec2(x + (cell - 2.0) * 0.5, y + if done { 7.0 } else { 6.0 }),
                1.0,
                if done { Ramp::Red } else { Ramp::Steel },
                if done { 1.0 } else { 0.45 },
            );
        }
        // los sellos, del otro lado
        let sx = x0 + cell * PAGES as f32 + gap;
        let shake = if self.run.seal_t < 20.0 {
            (1.0 - self.pick_t / 1.1).max(0.0)
        } else {
            0.0
        };
        for (i, s) in seals.iter().enumerate() {
            let mut at = vec2(sx + pitch * i as f32, y);
            if self.run.seals.last() == Some(s) && shake > 0.0 {
                // el que acabas de romper todavía tiembla
                at += (rand_dir() * 2.5 * shake).round();
            }
            self.draw_seal(*s, at, sw);
        }
        let (a, b) = (f.full(), self.run.seals.len());
        let file = if a {
            "EXPEDIENTE COMPLETO".to_string()
        } else {
            format!("EXPEDIENTE {:.0}%", f.share() * 100.0)
        };
        let mine = format!("SELLOS {b}/{}", seals.len());
        gl_use_material(&mats.text_ui);
        txt.draw(&file, x0, y - 4.0, 8, if a { pal(8) } else { pal(21) });
        txt.draw(&mine, sx, y - 4.0, 8, if b == seals.len() { pal(10) } else { pal(21) });
        // lo que hace falta, si cabe en medio
        let need = "CON LOS DOS SE ABRE EL CORAZÓN";
        let (l, r) = (x0 + txt.width(&file, 8) + 10.0, sx - 10.0);
        let nw = txt.width(need, 8);
        if r - l > nw && !(a && b == seals.len()) {
            txt.draw(need, (r - nw).round(), y - 4.0, 8, pal(22));
        }
        gl_use_material(&mats.ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voyage(known: impl Fn(f32) -> [f32; PAGES], lap: u32) -> usize {
        let mut f = Expediente::default().again(lap);
        for n in 1..=20 {
            for k in 0..100 {
                let u = n as f32 - 1.0 + k as f32 / 100.0;
                if let Some(p) = f.review(known(u), u) {
                    f.close(p);
                }
            }
            let u = n as f32;
            while let Some(p) = f.review(known(u), u) {
                f.close(p);
            }
            if f.full() {
                return n;
            }
        }
        99
    }

    /// Ni quien se deja estudiar llega antes de tiempo, ni quien se esconde vuela para siempre.
    #[test]
    fn el_corazon_se_abre_a_tiempo() {
        for lap in 0..3 {
            assert_eq!(voyage(|_| [5.0; PAGES], lap), span(lap).0);
            assert_eq!(voyage(|_| [0.0; PAGES], lap), span(lap).1);
        }
        // las páginas se reparten por el camino
        let n = voyage(|u| std::array::from_fn(|i| u / (5.0 + i as f32 * 0.45)), 0);
        assert!((SHORT..=LONG).contains(&n), "{n}");
        let mut last = 0;
        for k in 0..900 {
            let u = k as f32 / 100.0;
            assert!(allowed(u, SHORT) >= granted(u, LONG));
            assert!(allowed(u, SHORT) - last <= 1 || k == 0, "salto en {u}");
            last = allowed(u, SHORT);
        }
    }

    fn count(m: &Module) -> usize {
        1 + m.children.iter().map(count).sum::<usize>()
    }

    /// Rearmarse siempre se nota, no encima piezas y no deja la nave indestructible.
    #[test]
    fn se_rearman_sin_encimarse() {
        macroquad::rand::srand(11);
        let all = [
            Lesson::Guard(Tool::Cannon),
            Lesson::Guard(Tool::Missile),
            Lesson::Evade,
            Lesson::Fang(Part::Lance),
            Lesson::Fang(Part::Hangar),
            Lesson::Lead,
            Lesson::Side(true),
            Lesson::Shell(vec2(0.2, 0.8)),
        ];
        for i in 0..300 {
            let tier = 0.6 + i as f32 * 0.018;
            let class = [Class::Common, Class::Fortress, Class::Hydra, Class::Serpent][i % 4];
            let (root, _) = forge(class, tier, false);
            for l in all {
                let mut s = Ship::new(root.clone(), class, Theme::random(), Vec2::ZERO);
                let was = count(&s.root);
                adapt(&mut s, l, 1.0);
                let now = count(&s.root);
                assert!(now > was && now <= was + 3);
                assert_eq!(s.max_count, now);
                // las piezas nuevas no tapan a las que ya había
                let old: Vec<(Vec2, f32)> = {
                    fn walk(m: &Module, p: Vec2, r: f32, out: &mut Vec<(Vec2, f32)>) {
                        out.push((p, m.r));
                        for c in m.children.iter().filter(|c| c.id < 1000) {
                            let mut c = c.clone();
                            c.dock = 1.0;
                            let (q, a) = child_xform(p, r, &c);
                            walk(&c, q, a, out);
                        }
                    }
                    let mut v = Vec::new();
                    walk(&s.root, Vec2::ZERO, 0.0, &mut v);
                    v
                };
                for c in s.root.children.iter().filter(|c| c.id >= 1000) {
                    let q = Vec2::from_angle(c.mount) * c.dist;
                    for (p, r) in &old {
                        assert!(q.distance(*p) > (c.r + r) * 0.72, "{l:?} encima de otra pieza");
                    }
                }
            }
        }
    }
}
