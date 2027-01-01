//! La forja: jefes y acontecimientos que no existían antes de tu partida.
//!
//! * **Planes de jefe.** Cada ruta trae su jefe ya decidido: uno conocido con una mutación, dos
//!   fundidos en un cuerpo, o uno forjado desde cero.
//! * **Jefes forjados.** Un esqueleto simétrico armado por recursión, con sus armas, su forma de
//!   moverse y tres ataques inventados con la gramática de `patron.rs`. El núcleo está cerrado
//!   hasta que le arrancas medio cuerpo.
//! * **Danzas.** Un acontecimiento inventado: varias boyas unidas bailan una figura y disparan
//!   un patrón nuevo, juntas o por turnos.

use crate::expediente::{adapt, Page};
use crate::gfx::*;
use crate::jefes::{Coro, Jefe, Mutation};
use crate::juego::*;
use crate::maw::Maw;
use crate::mejoras::Boost;
use crate::naves::*;
use crate::patron::*;
use crate::pulsar::{Husk, Pulsar};
use crate::sonido::Sfx;
use crate::ultimos::Last;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ───────────────────────────── planes ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BossKind {
    Known(Zone, Mutation),
    Fused(Zone, Zone),
    /// Forjado desde cero. `true`: golpea la pantalla y acuesta el mundo.
    Forged(bool),
    /// Lo que queda de una estrella.
    Husk(Husk),
    /// El fondo de un agujero negro.
    Maw,
    /// El de cada planeta nuevo: la hidra, el dragón de faroles y Gea.
    Titan(Zone),
    /// Los de siempre, en su versión definitiva. Solo después del Corazón.
    Last(Last),
}

/// Qué jefe espera al final de una ruta. Se decide al ofrecerla.
#[derive(Clone, Copy, Debug)]
pub struct BossPlan {
    pub kind: BossKind,
    pub name: &'static str,
}

fn any<T: Copy>(v: &[T]) -> T {
    v[gen_range(0, v.len())]
}

/// Nombre de un jefe nacido en la forja.
fn forged_name() -> &'static str {
    const HE: [&str; 12] = [
        "EL RELOJERO",
        "EL ARQUITECTO",
        "EL FARO",
        "EL ECLIPSE",
        "EL TITIRITERO",
        "EL CARTÓGRAFO",
        "EL ANCLA",
        "EL COLECCIONISTA",
        "EL METRÓNOMO",
        "EL VIGÍA",
        "EL OBELISCO",
        "EL HERRERO",
    ];
    const SHE: [&str; 12] = [
        "LA TEJEDORA",
        "LA CATEDRAL",
        "LA COLMENA",
        "LA CORONA",
        "LA ARAÑA",
        "LA MANDÍBULA",
        "LA ORQUESTA",
        "LA BRÚJULA",
        "LA FÁBRICA",
        "LA GUADAÑA",
        "LA MAREA",
        "LA RUEDA",
    ];
    const TAIL: [&str; 12] = [
        "SIN NOMBRE",
        "DE MIL OJOS",
        "DE CENIZA",
        "INSOMNE",
        "DEL REVÉS",
        "DE HAMBRE",
        "QUE CUENTA",
        "DE SAL",
        "IMPOSIBLE",
        "DE NADIE",
        "FERAL",
        "DE LOS ECOS",
    ];
    let who = if gen_range(0, 2) == 0 { any(&HE) } else { any(&SHE) };
    full_name(who, any(&TAIL))
}

/// El jefe que gira el mundo a golpes.
fn hammer() -> BossPlan {
    let who = any(&[
        "EL PUÑO",
        "EL MARTILLO",
        "LA MAZA",
        "EL ARIETE",
        "EL DERRUMBE",
        "EL GOLPE",
    ]);
    let tail = any(&[
        "QUE GIRA EL MUNDO",
        "DE LADO",
        "SIN NORTE",
        "DEL REVÉS",
        "QUE TUERCE EL SUELO",
    ]);
    BossPlan {
        kind: BossKind::Forged(true),
        name: full_name(who, tail),
    }
}

/// El segundo jefe de un escenario: el que gira el mundo, o el que se arma con lo que dejaste.
pub fn encore(slam: bool) -> BossPlan {
    if slam {
        hammer()
    } else {
        BossPlan {
            kind: BossKind::Forged(false),
            name: forged_name(),
        }
    }
}

/// Decide el jefe de una ruta: siempre el del lugar. `n` es cuántos escenarios llevas en total y
/// `slam` (solo en pruebas) pide al que gira el mundo. Desde la segunda vuelta, tres de los de
/// siempre vuelven definitivos.
pub fn plan(zone: Zone, n: u32, slam: bool, lap: u32) -> BossPlan {
    if let Some(l) = Last::at(zone).filter(|_| lap > 0) {
        return BossPlan {
            kind: BossKind::Last(l),
            name: l.name(),
        };
    }
    if zone == Zone::Hole {
        return BossPlan {
            kind: BossKind::Maw,
            name: zone.boss_name(),
        };
    }
    if matches!(zone, Zone::Sea | Zone::City | Zone::Eden) || zone == Zone::Crystal && !slam {
        return BossPlan {
            kind: BossKind::Titan(zone),
            name: zone.boss_name(),
        };
    }
    if zone == Zone::Nova {
        let h = Husk::any();
        return BossPlan {
            kind: BossKind::Husk(h),
            name: h.name(),
        };
    }
    if slam && zone != Zone::Heart && zone != Zone::Wild {
        return hammer();
    }
    if zone == Zone::Heart {
        return BossPlan {
            kind: BossKind::Known(zone, Mutation::None),
            name: zone.boss_name(),
        };
    }
    if zone == Zone::Wild {
        let w = crate::mundo::world();
        return BossPlan {
            kind: BossKind::Fused(w.bosses.0, w.bosses.1),
            name: w.boss_name,
        };
    }
    // para pruebas: PULSO_JEFE=0 el de siempre, 1 doble, 2 triple, 3 colosal, 4 cosido con otro,
    // 5 forjado
    if let Some(i) = DEBUG
        .then(|| std::env::var("PULSO_JEFE").ok()?.parse::<usize>().ok())
        .flatten()
    {
        let other = OLD.iter().copied().filter(|z| *z != zone).nth(n as usize % 4);
        return BossPlan {
            kind: match (i, other) {
                (4, Some(o)) => BossKind::Fused(zone, o),
                (5, _) => BossKind::Forged(false),
                _ => BossKind::Known(
                    zone,
                    [Mutation::None, Mutation::Double, Mutation::Swarm, Mutation::Giant][i % 4],
                ),
            },
            name: zone.boss_name(),
        };
    }
    // el del lugar, cada vez con otra maña: las suaves salen desde el principio; las duras, después
    let soft = [Mutation::Double, Mutation::Volatile, Mutation::Giant];
    let hard = [
        Mutation::Double,
        Mutation::Giant,
        Mutation::Swarm,
        Mutation::Fierce,
        Mutation::Volatile,
        Mutation::Ghost,
        Mutation::Escort,
        Mutation::Storm,
    ];
    let m = if n == 0 { any(&soft) } else { any(&hard) };
    BossPlan {
        kind: BossKind::Known(zone, m),
        name: full_name(zone.boss_name(), m.name()),
    }
}

// ───────────────────────────── el cuerpo forjado ─────────────────────────────

fn joint(part: Part, r: f32, parent_r: f32, mount: f32) -> Module {
    let mut m = Module::new(part, r);
    m.mount = mount;
    m.dist = parent_r + r + 0.5;
    m
}

/// Brazo de `n` tramos que se afina, se curva y remata en un arma.
fn limb(n: u32, r: f32, parent_r: f32, bend: f32, tip: Part, side: Option<Part>) -> Module {
    let mut m = joint(Part::Armor, r, parent_r, bend);
    let next = (r * 0.8).max(4.5);
    if n <= 1 {
        m.children.push(joint(tip, next.clamp(6.0, 9.0), r, bend));
    } else {
        m.children.push(limb(n - 1, next, r, bend, tip, side));
    }
    if let Some(p) = side {
        for s in [-1.0f32, 1.0] {
            m.children.push(joint(p, 4.5, r, s * FRAC_PI_2));
        }
    }
    m
}

/// Una corona: brazos iguales alrededor de un centro. Con `depth` > 0 cada brazo termina en
/// otra corona más chica.
fn crown(part: Part, r: f32, arms: u32, depth: u32, w: [Part; 2]) -> Module {
    let mut hub = Module::new(part, r);
    for i in 0..arms {
        let a = i as f32 * TAU / arms as f32 + if depth == 0 { PI / arms as f32 } else { 0.0 };
        if depth > 0 {
            let mut c = crown(Part::Armor, (r * 0.62).max(6.0), 3, depth - 1, w);
            c.mount = a;
            c.dist = r + c.r + 3.0;
            // la mini corona mira hacia afuera
            for (k, g) in c.children.iter_mut().enumerate() {
                g.mount = (k as f32 - 1.0) * 1.05;
            }
            hub.children.push(c);
        } else {
            hub.children.push(joint(w[(i % 2) as usize], 6.0, r, a));
        }
    }
    hub
}

/// Esculpe un cuerpo nuevo. Hay seis esqueletos, cada uno con proporciones y armas al azar.
pub fn sculpt(tier: f32) -> Module {
    let arsenal = [
        Part::Turret,
        Part::Lance,
        Part::Mortar,
        Part::Turret,
        Part::Layer,
        Part::Hangar,
        Part::Spike,
    ];
    let w = [any(&arsenal[..5]), any(&arsenal)];
    let big = gen_range(12.0, 16.0);
    let mut root = Module::new(Part::Core, big);
    match gen_range(0, 6) {
        // corona de coronas
        0 => root = crown(Part::Core, big, gen_range(3, 6), 1, w),
        // estrella de brazos largos, rectos o en espiral
        1 => {
            let n = gen_range(4, 7);
            let bend = any(&[0.0, 0.0, 0.32, -0.32]);
            let len = if n > 4 { 2 } else { 3 };
            for i in 0..n {
                let mut a = limb(len, 9.0, big, bend, w[(i % 2) as usize], None);
                a.mount = i as f32 * TAU / n as f32;
                root.children.push(a);
            }
        }
        // alas: simétrica, con proa y cola
        2 => {
            let bend = gen_range(-0.25, 0.3);
            for (at, len, tip) in [(1.35, 3, w[0]), (0.55, 1, w[1]), (2.35, 2, Part::Thruster)] {
                let mut a = limb(len, 9.0, big, bend, tip, (len == 3).then_some(w[1]));
                a.mount = at;
                root.children.push(a.mirrored());
                root.children.push(a);
            }
            root.children.push(joint(Part::Spike, 9.0, big, 0.0));
        }
        // tenaza: dos garras enormes hacia adelante
        3 => {
            for s in [-1.0f32, 1.0] {
                let mut a = limb(4, 10.5, big, -0.36 * s, w[0], None);
                a.mount = s * 1.25;
                root.children.push(a);
                let mut b = limb(1, 9.0, big, 0.0, w[1], None);
                b.mount = s * 2.3;
                root.children.push(b);
            }
            root.children.push(joint(Part::Thruster, 9.0, big, PI));
        }
        // muralla: una columna a cada lado
        4 => {
            for s in [-1.0f32, 1.0] {
                let mut a = limb(4, 9.0, big, 0.0, w[0], Some(w[1]));
                a.mount = s * FRAC_PI_2;
                root.children.push(a);
            }
            for a in [0.0, PI] {
                root.children.push(joint(Part::Armor, 9.0, big, a));
            }
        }
        // anillo: placas gruesas con armas entre ellas
        _ => {
            let n = gen_range(5, 8);
            for i in 0..n {
                let a = i as f32 * TAU / n as f32;
                let mut p = joint(Part::Armor, 11.0, big, a);
                p.children.push(joint(w[(i % 2) as usize], 9.0, 11.0, 0.0));
                root.children.push(p);
            }
        }
    }
    root.settle(0, &mut 0, gen_range(0.0, 0.12));
    let _ = tier;
    root
}

// ───────────────────────────── ataques en curso ─────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum Muzzle {
    Boss,
    Buoy(usize),
    /// El centro de la supernova o del agujero negro.
    Hub,
    /// Un punto fijo.
    At(Vec2),
}

/// Un ataque inventado que se está disparando.
pub struct Song {
    beats: Vec<Beat>,
    t: f32,
    from: Muzzle,
}

/// Cuántas veces la vida del núcleo hay que pegarle estando cerrado para que ceda, y con
/// cuánta vuelve cuando se rehace.
pub const STRAIN: f32 = 1.4;
pub const REMADE: f32 = 0.62;
/// Lo que tarda en quedar pelado un jefe forjado aunque le pegues con todo.
const PEEL: f32 = 15.0;
const GIVE: f32 = 0.14;

/// Vida que suman las piezas que cuelgan de un módulo.
fn bulk(m: &Module) -> f32 {
    m.children.iter().map(|c| c.max_hp + bulk(c)).sum()
}

#[derive(Default)]
pub struct Forge {
    pub songs: Vec<Song>,
    acts: Vec<Vec<Beat>>,
    next: f32,
    turn: usize,
    /// Segundos que faltan para el próximo ataque: el núcleo se carga a la vista.
    pub charge: f32,
    pub open: bool,
    /// Ya se rehízo contra ti una vez.
    pub remade: bool,
    /// Daño que recibió el núcleo estando cerrado.
    pub strain: f32,
    /// Vida que suman todas sus piezas, y cuánto se dejan quitar por ahora.
    pub bulk: f32,
    pub give: f32,
    extra_t: f32,
    /// El golpe: segundos para el próximo, en qué momento va y si es de los que golpean.
    hammer: bool,
    slam_t: f32,
    pub slam: f32,
    slam_from: Vec2,
}

// ───────────────────────────── danzas ─────────────────────────────

pub struct Buoy {
    pub pos: Vec2,
    pub hp: f32,
    pub hit: f32,
}

pub struct Dance {
    pub buoys: Vec<Buoy>,
    pub t: f32,
    figure: u8,
    speed: f32,
    size: f32,
    act: Vec<Beat>,
    chorus: bool,
    next: f32,
    pub ramp: Ramp,
}

thread_local! {
    static DANCE: Cell<&'static str> = const { Cell::new("DANZA") };
}

/// Cómo se llama la danza de ahora.
pub fn dance_name() -> &'static str {
    DANCE.with(|d| d.get())
}

impl Dance {
    fn place(&self, i: usize, b: Vec2) -> Vec2 {
        let n = self.buoys.len().max(1) as f32;
        let u = i as f32 / n;
        let t = self.t * self.speed;
        let c = vec2(b.x * 0.68, b.y * 0.5);
        let come = 1.0 - (self.t / 1.6).min(1.0);
        let p = match self.figure {
            // ronda que respira
            0 => {
                let r = b.y * self.size * (0.8 + 0.25 * (t * 0.7).sin());
                c + Vec2::from_angle(t + u * TAU) * r
            }
            // columna que barre
            1 => vec2(
                c.x + (t * 0.8).sin() * b.x * 0.2,
                b.y * (0.14 + 0.72 * (u + 0.5 / n)) + (t * 1.3 + u * 5.0).sin() * 9.0,
            ),
            // ocho
            2 => {
                let a = t + u * TAU;
                c + vec2(a.sin() * b.x * 0.22, (a * 2.0).sin() * b.y * self.size * 0.9)
            }
            // dos filas que se cruzan
            3 => {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                vec2(b.x * (0.48 + 0.42 * u), c.y + s * (t * 0.9 + u).cos() * b.y * 0.36)
            }
            // serpentina
            _ => vec2(
                b.x * (0.46 + 0.46 * u),
                c.y + (t * 1.1 + u * 4.4).sin() * b.y * self.size,
            ),
        };
        p + vec2(come * come * b.x * 0.6, 0.0)
    }
}

impl Game {
    // ───────────────────────── jefes ─────────────────────────

    pub fn forged_foe(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Forged)
    }

    /// Pone en escena el jefe que tocaba en esta ruta.
    pub fn raise_boss(&mut self, k: f32) {
        let b = self.bounds;
        self.forge = Forge {
            extra_t: 6.0,
            ..Default::default()
        };
        match self.run.boss.kind {
            BossKind::Known(z, m) => {
                let c: Box<dyn Jefe> = Box::new(Coro::mutant(z, m, b, k));
                self.boss = Some(c);
            }
            BossKind::Fused(z1, z2) => self.boss = Some(Box::new(Coro::fused(z1, z2, b, k))),
            // a estos dos siempre les apuntas solo: ninguna bala se pierde, así que aguantan según
            // lo que pegues
            BossKind::Husk(h) => {
                let steady = 0.55 + 0.08 * self.run.power().min(6.5);
                self.boss = Some(Box::new(Pulsar::new(h, b * 0.5, k * steady)));
            }
            BossKind::Maw => {
                let steady = 0.50 + 0.46 * self.run.power().min(6.5);
                self.boss = Some(Box::new(Maw::new(b * 0.5, k * steady)));
            }
            BossKind::Titan(z) => self.raise_titan(z, k),
            BossKind::Last(l) => self.raise_last(l, k),
            BossKind::Forged(h) => {
                self.forge.hammer = h;
                self.forge.slam_t = 7.0;
                self.raise_forged();
            }
        }
    }

    fn raise_forged(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        let hard = self.run.toughness();
        let mut root = sculpt(tier);
        let ease = self.first_ease();
        scale_hp(&mut root, 1.7 * hard * ease);
        root.hp = (52.0 + 14.0 * tier) * hard * ease;
        root.max_hp = root.hp;
        let mut theme = Theme::random();
        theme.ramp = any(&[Ramp::Red, Ramp::Magenta, Ramp::Fire, Ramp::Gold, Ramp::Lime, Ramp::Cyan]);
        theme.accent = pal(RAMPS[theme.ramp as usize][1]);
        root.scatter();
        self.forge.bulk = bulk(&root);
        self.forge.give = GIVE;
        let mut s = Ship::new(root, Class::Common, theme, vec2(b.x * 0.75, b.y * 0.5));
        s.spawn = 0.0;
        s.docking = true;
        s.boss = Some(self.run.boss.name.into());
        s.spin = any(&[0.0, 0.12, 0.2, -0.16]);
        self.foes.push(Foe::new(
            s,
            Path::Roam {
                style: gen_range(0, 4) as u8,
                at: vec2(b.x * 0.75, b.y * 0.5),
                next: 3.0,
            },
            Role::Forged,
        ));
        let level = tier + 0.6;
        self.forge.acts = (0..3).map(|_| invent(level, 1.0)).collect();
        self.forge.next = 2.6;
        self.ring_fx(b * vec2(0.75, 0.5), 120.0, 0.7, theme.ramp);
        self.snd(Sfx::Grow);
    }

    /// Lo que pasa durante un jefe además de lo que él mismo hace.
    pub fn update_boss_extra(&mut self, dt: f32) {
        self.update_titan(dt);
        if let BossKind::Known(_, m) = self.run.boss.kind {
            if matches!(m, Mutation::Escort | Mutation::Storm) && self.boss.is_some() && self.half().is_none() {
                self.forge.extra_t -= dt;
                if self.forge.extra_t <= 0.0 {
                    if m == Mutation::Escort {
                        self.forge.extra_t = 9.0;
                        let f = if self.run.lin.alive.is_empty() || gen_range(0, 2) == 0 {
                            Formation::Swarm
                        } else {
                            Formation::Kin
                        };
                        self.spawn_formation(f, false);
                    } else {
                        self.forge.extra_t = 15.0;
                        self.start_event(any(&[Ev::Storm, Ev::Comets, Ev::Jellies, Ev::Lasers, Ev::Dance]));
                    }
                }
            }
        }
        let Some((pos, count, max, docking, ramp)) = self.forged_foe().map(|f| {
            let s = &f.ship;
            (s.pos, s.stats.count as usize, s.max_count, s.docking, s.theme.ramp)
        }) else {
            return;
        };
        if docking {
            return;
        }
        self.forge.give = (self.forge.give + dt / PEEL).min(GIVE);
        if self.forge.hammer && self.update_slam(pos, dt) {
            return;
        }
        let (hp, tough) = self
            .forged_foe()
            .map_or((1.0, 0.0), |f| (f.ship.root.hp, f.ship.root.max_hp));
        if self.forge.open && !self.forge.remade && hp < tough * 0.5 && self.can_remake() {
            self.remake();
            return;
        }
        if !self.forge.open && (count * 100 <= max * 48 || self.forge.strain > tough * STRAIN) {
            self.note(&format!(
                "se abre a los {:.0}s: {count} de {max}, fuerza {:.1}",
                self.stage_t,
                self.forge.strain / tough.max(1.0)
            ));
            self.forge.open = true;
            self.forge.next = 1.2;
            // herido, inventa ataques nuevos
            let level = self.run.tier() + 1.6;
            self.forge.acts = (0..2).map(|_| invent(level, 1.0)).collect();
            self.shake = self.shake.max(7.0);
            self.push_wave(pos, 2.4, 380.0);
            self.ring_fx(pos, 160.0, 0.5, ramp);
            self.fx.phase(pos);
            self.banner("NÚCLEO EXPUESTO", "AHORA SÍ LE DUELE", Ramp::Gold);
            self.snd(Sfx::Slam);
        }
        self.forge.next -= dt * (1.0 + 0.3 * self.frenzy());
        self.forge.charge = if self.forge.next < 0.7 && self.forge.next > 0.0 {
            1.0 - self.forge.next / 0.7
        } else {
            0.0
        };
        if self.forge.next <= 0.0 && !self.forge.acts.is_empty() {
            let i = self.forge.turn % self.forge.acts.len();
            self.forge.turn += 1;
            let beats = self.forge.acts[i].clone();
            let long = beats.last().map_or(0.0, |b| b.at);
            self.forge.next = long + if self.forge.open { 1.5 } else { 2.1 };
            self.play(beats, Muzzle::Boss);
            self.ring_fx(pos, 80.0, 0.35, ramp);
        }
    }

    /// En el primer escenario todavía no te conoce lo suficiente.
    pub fn can_remake(&self) -> bool {
        self.run.visited.len() >= 2 || self.run.lap > 0
    }

    /// A medio núcleo, suelta lo que le quedaba de cuerpo y se arma otro distinto, con lo que ya
    /// vio de ti: placas contra lo que más usas o el arma que más te pega.
    fn remake(&mut self) {
        let hard = self.run.toughness();
        let tier = self.run.tier();
        let mut body = sculpt(tier);
        scale_hp(&mut body, 1.7 * hard * self.first_ease());
        let l = self
            .run
            .lesson(if gen_range(0, 3) == 0 { Page::Hurt } else { Page::Weapon });
        let Some(f) = self.foes.iter_mut().find(|f| f.role == Role::Forged) else {
            return;
        };
        let s = &mut f.ship;
        let (pos, ang, ramp) = (s.pos, s.ang, s.theme.ramp);
        let mut dets = Vec::new();
        for c in &s.root.children {
            let (p, a) = child_xform(pos, ang, c);
            c.detonations(p, a, gen_range(0.0, 0.25), ramp, &mut dets);
        }
        body.max_hp = s.root.max_hp;
        body.hp = s.root.max_hp * REMADE;
        s.root = body;
        s.refresh();
        s.max_count = 0;
        adapt(s, l, hard);
        s.root.scatter();
        s.docking = true;
        self.forge.bulk = bulk(&s.root);
        self.forge.give = GIVE;
        self.pending.extend(dets);
        self.forge.remade = true;
        self.forge.open = false;
        self.forge.strain = 0.0;
        self.forge.songs.clear();
        self.forge.next = 2.8;
        self.forge.turn = 0;
        let level = tier + 1.2;
        self.forge.acts = (0..3).map(|_| invent(level, 1.0)).collect();
        self.ebullets.clear();
        self.shake = self.shake.max(9.0);
        self.slowmo = self.slowmo.max(0.4);
        self.push_wave(pos, 3.0, 400.0);
        self.ring_fx(pos, 200.0, 0.6, Ramp::Red);
        self.fx.phase(pos);
        self.banner("SE REHIZO CONTRA TI", l.text(), Ramp::Red);
        self.run.mind.say("YA VI CÓMO ME ROMPES. PRUEBA OTRA VEZ.");
        self.snd(Sfx::Slam);
        self.snd(Sfx::Grow);
        self.note(&format!("se rehace a los {:.0}s {l:?}", self.stage_t));
    }

    /// Los primeros jefes forjados son más blandos: todavía no tienes con qué.
    fn first_ease(&self) -> f32 {
        (0.58 + 0.14 * self.run.climb()).min(1.0)
    }

    /// El golpe que acuesta el mundo, y el que lo endereza. Tres tiempos: toma impulso, embiste
    /// hacia la pantalla y se queda un momento contra el vidrio.
    fn update_slam(&mut self, pos: Vec2, dt: f32) -> bool {
        const WIND: f32 = 1.15;
        const HIT: f32 = 1.4;
        const END: f32 = 2.1;
        let b = self.bounds;
        if self.forge.slam <= 0.0 {
            self.forge.slam_t -= dt;
            if self.forge.slam_t > 0.0 || !self.alive {
                return false;
            }
            self.forge.slam = 0.001;
            self.forge.slam_from = pos;
            self.forge.songs.clear();
            self.snd(Sfx::Charge);
            self.run.mind.say(if self.cam.turned {
                "YA. DE VUELTA."
            } else {
                "¿Y SI EL MUNDO FUERA PARA EL OTRO LADO?"
            });
            return true;
        }
        let was = self.forge.slam;
        self.forge.slam += dt;
        let t = self.forge.slam;
        let from = self.forge.slam_from;
        let mid = b * vec2(0.56, 0.5);
        let goal = if t < WIND {
            // retrocede y tiembla
            let k = t / WIND;
            from + vec2(b.x * 0.12 * k, 0.0) + rand_dir() * 2.5 * k
        } else if t < HIT {
            let k = (t - WIND) / (HIT - WIND);
            (from + vec2(b.x * 0.12, 0.0)).lerp(mid, k * k)
        } else {
            let k = ((t - HIT) / (END - HIT)).min(1.0);
            mid.lerp(b * vec2(0.74, 0.5), k * k * (3.0 - 2.0 * k))
        };
        if let Some(f) = self.foes.iter_mut().find(|f| f.role == Role::Forged) {
            f.ship.pos = goal;
        }
        self.cam.goal = 1.0;
        if was < HIT && t >= HIT {
            self.flip_world();
            let c = self.bounds * vec2(0.56, 0.5);
            self.forge.slam_from = c;
            self.fx.focus = c;
            for k in 0..5 {
                self.boom(c + rand_dir() * gen_range(6.0, 46.0), 7.0 + k as f32, Ramp::Fire);
            }
            self.forge.slam_t = if self.cam.turned { 17.0 } else { 12.0 };
        }
        if t >= END {
            self.cam.goal = self.boss_zoom();
            self.forge.slam = 0.0;
            self.forge.next = 0.9;
        }
        true
    }

    // ───────────────────────── ataques ─────────────────────────

    pub fn play(&mut self, beats: Vec<Beat>, from: Muzzle) {
        self.forge.songs.push(Song { beats, t: 0.0, from });
    }

    fn muzzle(&self, m: Muzzle) -> Option<Vec2> {
        match m {
            Muzzle::Hub => self.boss.is_some().then_some(self.nova.core),
            Muzzle::At(p) => Some(p),
            Muzzle::Boss => self.forged_foe().map(|f| f.ship.pos),
            Muzzle::Buoy(i) => self
                .x
                .dance
                .as_ref()
                .and_then(|d| d.buoys.get(i))
                .filter(|b| b.hp > 0.0)
                .map(|b| b.pos),
        }
    }

    pub fn update_songs(&mut self, dt: f32) {
        if self.forge.songs.is_empty() {
            return;
        }
        let bs = self.bspeed();
        let player = self.player;
        let mut songs = std::mem::take(&mut self.forge.songs);
        let mut out = Vec::new();
        songs.retain_mut(|s| {
            s.t += dt;
            let Some(pos) = self.muzzle(s.from) else { return false };
            while s.beats.first().is_some_and(|b| b.at <= s.t) {
                s.beats.remove(0).fire(pos, player, &mut out);
            }
            !s.beats.is_empty()
        });
        self.forge.songs = songs;
        for (p, v, kind, seed) in out {
            self.enemy_shot(p, v * bs, kind);
            if let Some(e) = self.ebullets.last_mut().filter(|_| seed > 0) {
                e.seed = Some((gen_range(1.0, 1.25), seed));
            }
        }
    }

    // ───────────────────────── danzas ─────────────────────────

    /// Le pone nombre a la danza antes de anunciarla.
    pub fn name_dance(&mut self) {
        let what = any(&[
            "DANZA", "CORO", "MAREA", "RITUAL", "LLUVIA", "NUDO", "JARDÍN", "RELOJ", "ECO", "FUGA",
        ]);
        let of = any(&[
            "DE FAROS",
            "DE MEDIANOCHE",
            "DE HIERRO",
            "DE LUCIÉRNAGAS",
            "SIN MÚSICA",
            "DE CAMPANAS",
            "DE BOYAS",
            "DE NADIE",
            "DE CRISTAL",
            "EN ESPIRAL",
        ]);
        DANCE.with(|d| d.set(full_name(what, of)));
    }

    pub fn start_dance(&mut self) {
        let tier = self.run.tier();
        let n = gen_range(3, 7);
        let hp = (5.0 + 1.6 * tier) * self.run.toughness();
        let chorus = gen_range(0, 2) == 0;
        let share = if chorus { 1.25 / n as f32 } else { 0.34 };
        self.x.dance = Some(Dance {
            buoys: (0..n)
                .map(|_| Buoy {
                    pos: self.bounds * vec2(1.3, 0.5),
                    hp,
                    hit: 0.0,
                })
                .collect(),
            t: 0.0,
            figure: gen_range(0, 5) as u8,
            speed: gen_range(0.7, 1.25) * [-1.0, 1.0][gen_range(0, 2)],
            size: gen_range(0.24, 0.36),
            act: invent(tier + 0.4, share),
            chorus,
            next: 2.0,
            ramp: any(&[Ramp::Cyan, Ramp::Magenta, Ramp::Gold, Ramp::Lime, Ramp::Fire]),
        });
    }

    pub fn update_dance(&mut self, dt: f32) {
        let Some(mut d) = self.x.dance.take() else { return };
        let b = self.bounds;
        d.t += dt;
        for i in 0..d.buoys.len() {
            let p = d.place(i, b);
            d.buoys[i].pos = p;
            d.buoys[i].hit -= dt;
        }
        d.next -= dt;
        let alive: Vec<usize> = (0..d.buoys.len()).filter(|&i| d.buoys[i].hp > 0.0).collect();
        if d.next <= 0.0 && d.t < 13.0 && !alive.is_empty() {
            let long = d.act.last().map_or(0.0, |b| b.at);
            if d.chorus {
                for &i in &alive {
                    self.play(d.act.clone(), Muzzle::Buoy(i));
                }
                d.next = long + 2.0;
            } else {
                // por turnos: el ataque salta de una boya a la siguiente
                for (k, &i) in alive.iter().enumerate() {
                    let mut a = d.act.clone();
                    for b in a.iter_mut() {
                        b.at += k as f32 * 0.55;
                    }
                    self.play(a, Muzzle::Buoy(i));
                }
                d.next = long + 0.55 * alive.len() as f32 + 1.4;
            }
        }
        if alive.is_empty() {
            let p = d.place(0, b);
            self.banner("SE ACABÓ LA MÚSICA", "BOTÍN PARA TI", d.ramp);
            self.drop_cycle(vec2(p.x.clamp(60.0, b.x - 20.0), p.y.clamp(30.0, b.y - 30.0)));
            self.add_score(2000, p, true);
            self.events.retain(|e| e.kind != Ev::Dance);
            return;
        }
        self.x.dance = Some(d);
    }

    pub fn dance_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(d) = &mut self.x.dance else { return false };
        let ramp = d.ramp;
        let Some(i) = d.buoys.iter().position(|b| b.hp > 0.0 && b.pos.distance(p) < 7.0 + r) else {
            return false;
        };
        let k = &mut d.buoys[i];
        k.hp -= dmg;
        k.hit = 0.05;
        let (q, dead) = (k.pos, k.hp <= 0.0);
        self.parts.burst(p, ramp, 3, 70.0, 0.25);
        if dead {
            self.boom(q, 6.0, ramp);
            self.spawn_gems(q, 5);
            self.add_score(250, q, true);
        }
        true
    }

    pub fn dance_touch(&self, p: Vec2) -> bool {
        self.x
            .dance
            .as_ref()
            .is_some_and(|d| d.buoys.iter().any(|b| b.hp > 0.0 && b.pos.distance(p) < 6.0 + hitbox()))
    }

    /// Premio que suelta un jefe forjado, además del de siempre.
    pub fn forged_falls(&mut self, pos: Vec2) {
        self.boom(pos, 15.0, Ramp::Fire);
        self.drop_pickup(pos, Boost::random());
        self.forge.songs.clear();
    }

    /// El núcleo de un jefe forjado: cerrado lleva un candado de luz; antes de atacar, se carga.
    pub fn draw_forged(&self) {
        use crate::dibujo::ring;
        let Some(f) = self.forged_foe() else { return };
        let (p, r, t) = (f.ship.pos, f.ship.root.r, self.time);
        let c = f.ship.theme.accent;
        if !self.forge.open && !f.ship.docking {
            for k in 0..6 {
                let a = t * 0.9 + k as f32 * TAU / 6.0;
                let q = (p + Vec2::from_angle(a) * (r + 3.0)).floor();
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, pal(19));
            }
        }
        if self.forge.slam > 0.0 && self.forge.slam < 1.4 {
            // va a golpear: el aro se cierra sobre él y la pantalla se tensa
            let k = (self.forge.slam / 1.15).min(1.0);
            for i in 0..3 {
                ring(
                    p,
                    r + 20.0 + (90.0 - 26.0 * i as f32) * (1.0 - k),
                    alpha(pal(8), 0.4 + 0.5 * k),
                );
            }
        }
        let k = self.forge.charge;
        if k > 0.0 {
            ring(p, r + 44.0 * (1.0 - k), alpha(c, k));
            ring(p, r + 30.0 * (1.0 - k), alpha(WHITE, k * 0.7));
        }
    }

    pub fn draw_dance(&self) {
        use crate::dibujo::{disc, line, ring};
        let Some(d) = &self.x.dance else { return };
        let t = self.time;
        let alive: Vec<Vec2> = d.buoys.iter().filter(|b| b.hp > 0.0).map(|b| b.pos).collect();
        let c = pal(RAMPS[d.ramp as usize][1]);
        let dark = pal(RAMPS[d.ramp as usize][3]);
        for i in 0..alive.len() {
            let (a, b) = (alive[i], alive[(i + 1) % alive.len()]);
            if alive.len() > 1 {
                line(a, b, 1.0, alpha(dark, 0.55));
                // un pulso recorre el hilo
                let f = (t * 1.1 + i as f32 * 0.3).fract();
                let q = a.lerp(b, f).floor();
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, alpha(c, 0.8));
            }
        }
        for (i, b) in d.buoys.iter().enumerate().filter(|(_, b)| b.hp > 0.0) {
            let p = b.pos;
            disc(p + vec2(3.0, 5.0), 7.0, Color::new(0.03, 0.02, 0.06, 0.5));
            disc(p, 8.0, pal(25));
            disc(p, 7.0, if b.hit > 0.0 { WHITE } else { pal(22) });
            disc(p, 5.0, pal(24));
            for k in 0..4 {
                let a = t * 1.6 + i as f32 + k as f32 * FRAC_PI_2;
                let q = (p + Vec2::from_angle(a) * 6.0).floor();
                draw_rectangle(q.x, q.y, 2.0, 2.0, c);
            }
            let hot = d.next < 0.6;
            disc(
                p,
                if hot { 3.0 } else { 2.0 },
                if hot && (t * 16.0).fract() < 0.5 { WHITE } else { c },
            );
            if hot {
                ring(p, 8.0 + 14.0 * (d.next / 0.6).max(0.0), alpha(c, 0.7));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(m: &Module) -> usize {
        1 + m.children.iter().map(count).sum::<usize>()
    }

    #[test]
    fn los_cuerpos_forjados_caben_y_varian() {
        macroquad::rand::srand(5);
        let mut sizes = std::collections::HashSet::new();
        for i in 0..500 {
            let m = sculpt(i as f32 * 0.02);
            let (n, r) = (count(&m), m.reach(Vec2::ZERO, 0.0));
            assert!((8..60).contains(&n), "{n} piezas");
            assert!((36.0..118.0).contains(&r), "alcance {r}");
            sizes.insert((n, r as i32));
            let _ = i;
        }
        assert!(sizes.len() > 40, "{} siluetas", sizes.len());
    }

    #[test]
    fn hay_jefes_de_sobra() {
        macroquad::rand::srand(8);
        // el del lugar con sus mañas, y los dos que llegan después de él
        let names: std::collections::HashSet<_> = (0..300)
            .map(|i| match i % 3 {
                0 => encore(i % 2 == 0).name,
                _ => plan(OLD[i % 5], i as u32 / 5, false, 0).name,
            })
            .collect();
        assert!(names.len() > 80, "{} jefes distintos", names.len());
    }
}
