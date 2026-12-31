//! Élites, eventos y acontecimientos al azar.
//!
//! Cada pieza vive en `Extra`, que se vacía al cambiar de escenario. El dibujo está en
//! `dibujo_extra.rs`. Lo que hay aquí:
//!
//! * Élites: una nave modular con nombre y uno o dos rasgos al azar. Guarda una tarjeta.
//! * Eventos por escenario: tren minero, cometas, cardumen, corales que crecen por recursión,
//!   naves que se ensamblan en vivo, prensas, tu reflejo, cortinas, arcos de plasma y soles.
//! * Anomalías: fuego cruzado, S.O.S., mercader, portal, dado cósmico y tiempo roto.

use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::mejoras::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::trampas::*;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// ───────────────────────────── élites ─────────────────────────────

/// Rasgos que se combinan al azar en cada élite.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affix {
    Armored,
    Swift,
    Volatile,
    Regen,
    Escort,
    Vortex,
    Phase,
}

const AFFIXES: [Affix; 7] = [
    Affix::Armored,
    Affix::Swift,
    Affix::Volatile,
    Affix::Regen,
    Affix::Escort,
    Affix::Vortex,
    Affix::Phase,
];

impl Affix {
    pub fn name(self) -> &'static str {
        match self {
            Affix::Armored => "BLINDADO",
            Affix::Swift => "VELOZ",
            Affix::Volatile => "VOLÁTIL",
            Affix::Regen => "INMORTAL",
            Affix::Escort => "CON ESCOLTA",
            Affix::Vortex => "VORAZ",
            Affix::Phase => "FANTASMA",
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            Affix::Armored => "AGUANTA EL DOBLE",
            Affix::Swift => "SE MUEVE Y DISPARA MÁS RÁPIDO",
            Affix::Volatile => "CADA PIEZA ROTA SUELTA FUEGO",
            Affix::Regen => "REPONE SUS PIEZAS",
            Affix::Escort => "NO VIENE SOLO",
            Affix::Vortex => "TE JALA HACIA ÉL",
            Affix::Phase => "A RATOS NO SE LE PUEDE DAR",
        }
    }
}

pub struct EliteInfo {
    pub name: String,
    pub affixes: Vec<Affix>,
}

// ───────────────────────────── piezas ─────────────────────────────

/// Mina: explota si te acercas. Si le disparas también daña a los enemigos (y a otras minas).
pub struct Mine {
    pub pos: Vec2,
    pub vel: Vec2,
    pub t: f32,
    pub fuse: f32,
    pub hp: f32,
}

impl Mine {
    pub fn new(pos: Vec2, vel: Vec2) -> Mine {
        Mine {
            pos,
            vel,
            t: 0.0,
            fuse: -1.0,
            hp: 1.0,
        }
    }
}

pub struct Zap {
    pub a: Vec2,
    pub b: Vec2,
    pub life: f32,
    pub seed: u32,
}

pub struct Fish {
    pub pos: Vec2,
    pub vel: Vec2,
    pub alive: bool,
}

/// Rama de coral: un árbol. Cortar un tramo se lleva todo lo que crece de él.
pub struct Twig {
    pub len: f32,
    pub off: f32,
    pub hp: f32,
    pub hit: f32,
    pub grow: f32,
    pub kids: Vec<Twig>,
}

impl Twig {
    fn sprout(depth: u32, max: u32) -> Twig {
        let mut t = Twig {
            len: (31.0 - depth as f32 * 4.6) * gen_range(0.85, 1.15),
            off: 0.0,
            hp: (6.0 - depth as f32).max(2.0),
            hit: 0.0,
            grow: -(depth as f32) * 0.32,
            kids: Vec::new(),
        };
        if depth + 1 < max {
            let n = if depth == 0 || gen_range(0.0, 1.0) < 0.55 { 2 } else { 1 };
            for k in 0..n {
                let mut c = Twig::sprout(depth + 1, max);
                let side = if n == 1 { gen_range(-0.35, 0.35) } else { [-0.5, 0.5][k] };
                c.off = side + gen_range(-0.15, 0.15);
                t.kids.push(c);
            }
        }
        t
    }

    fn end(&self, a: Vec2, ang: f32) -> (Vec2, f32) {
        let g = ang + self.off;
        (a + Vec2::from_angle(g) * self.len * self.grow.clamp(0.0, 1.0), g)
    }

    fn update(&mut self, dt: f32) {
        self.grow = (self.grow + dt * 0.75).min(1.0);
        self.hit -= dt;
        for k in self.kids.iter_mut() {
            k.update(dt);
        }
    }

    /// Recorre los tramos visibles: (inicio, fin, nivel, tramo).
    pub fn walk(&self, a: Vec2, ang: f32, depth: u32, f: &mut dyn FnMut(Vec2, Vec2, u32, &Twig)) {
        if self.grow <= 0.0 {
            return;
        }
        let (b, g) = self.end(a, ang);
        f(a, b, depth, self);
        for k in &self.kids {
            k.walk(b, g, depth + 1, f);
        }
    }

    /// Some(true) = este tramo murió y hay que quitarlo.
    fn hurt(&mut self, a: Vec2, ang: f32, p: Vec2, r: f32, dmg: f32, cut: &mut Vec<Vec2>) -> Option<bool> {
        if self.grow <= 0.0 {
            return None;
        }
        let (b, g) = self.end(a, ang);
        for i in 0..self.kids.len() {
            match self.kids[i].hurt(b, g, p, r, dmg, cut) {
                Some(true) => {
                    let dead = self.kids.remove(i);
                    dead.walk(b, g, 0, &mut |s, e, _, _| cut.push((s + e) * 0.5));
                    return Some(false);
                }
                Some(false) => return Some(false),
                None => {}
            }
        }
        if seg_dist(p, a, b) < r + 2.0 {
            self.hp -= dmg;
            self.hit = 0.05;
            return Some(self.hp <= 0.0);
        }
        None
    }
}

pub struct Coral {
    pub base: Vec2,
    /// Hacia dónde crece: arriba desde el piso o abajo desde el techo.
    pub ang: f32,
    pub root: Option<Twig>,
}

pub struct Comet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub warn: f32,
    pub trail: f32,
}

pub struct Sun {
    pub pos: Vec2,
    pub vel: Vec2,
    pub t: f32,
    pub hp: f32,
    pub hit: f32,
}

pub const SUN_LIFE: f32 = 5.6;

impl Sun {
    pub fn radius(&self) -> f32 {
        4.0 + 10.0 * (self.t / SUN_LIFE).clamp(0.0, 1.0).powf(1.4)
    }
}

/// Arco de plasma que nace de un borde.
pub struct Plasma {
    pub x: f32,
    pub w: f32,
    pub h: f32,
    pub t: f32,
    pub top: bool,
}

pub const PLASMA_WARN: f32 = 1.0;
pub const PLASMA_LIFE: f32 = 3.6;

impl Plasma {
    /// Altura actual del arco (0..1).
    pub fn grow(&self) -> f32 {
        let t = self.t - PLASMA_WARN;
        (t / 0.5).min((PLASMA_LIFE - t) / 0.5).clamp(0.0, 1.0)
    }

    pub fn points(&self, bounds: Vec2, full: bool) -> Vec<Vec2> {
        let g = if full { 1.0 } else { self.grow() };
        (0..=14)
            .map(|k| {
                let f = k as f32 / 14.0;
                let y = (f * PI).sin().powf(0.75) * self.h * g;
                let wob = (self.t * 9.0 + k as f32 * 1.7).sin() * if full { 0.0 } else { 1.4 };
                vec2(
                    self.x + self.w * f,
                    if self.top {
                        y + wob - 4.0
                    } else {
                        bounds.y + 4.0 - y - wob
                    },
                )
            })
            .collect()
    }
}

/// Tu reflejo: vuela al otro lado de la pantalla y copia tus movimientos con retraso.
pub struct Reflection {
    pub pos: Vec2,
    pub hp: f32,
    pub max: f32,
    pub t: f32,
    pub cd: f32,
    pub hit: f32,
    trail: Vec<Vec2>,
}

pub struct Friend {
    pub ship: Ship,
    pub hp: f32,
    pub max: f32,
    pub t: f32,
    pub hit: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ware {
    Card,
    Repair,
    Temp(Boost),
}

pub struct Item {
    pub ware: Ware,
    pub price: u32,
    pub sold: bool,
}

pub struct Shop {
    pub pos: Vec2,
    pub t: f32,
    pub items: Vec<Item>,
    /// Hace un momento intentaste comprar sin suficientes chispas.
    pub deny: f32,
}

impl Shop {
    pub fn item_pos(&self, i: usize, b: Vec2) -> Vec2 {
        let n = self.items.len() as f32;
        vec2(self.pos.x - 52.0, b.y * 0.5 + (i as f32 - (n - 1.0) * 0.5) * 52.0 + 6.0)
    }
    pub fn open(&self) -> bool {
        self.t > 1.4 && self.t < SHOP_TIME
    }
}

pub const SHOP_TIME: f32 = 12.5;

pub struct Gate {
    pub pos: Vec2,
    pub t: f32,
}

pub struct Dice {
    pub pos: Vec2,
    pub t: f32,
    pub hp: f32,
    pub hit: f32,
    /// > 0 mientras rueda.
    pub rolling: f32,
    pub face: u8,
    pub done: bool,
}

pub struct Star {
    pub pos: Vec2,
    pub vel: Vec2,
}

#[derive(Default)]
pub struct Extra {
    pub mines: Vec<Mine>,
    pub fish: Vec<Fish>,
    pub fish_t: f32,
    pub corals: Vec<Coral>,
    pub comets: Vec<Comet>,
    pub suns: Vec<Sun>,
    pub plasma: Vec<Plasma>,
    pub twin: Option<Reflection>,
    pub friend: Option<Friend>,
    pub shop: Option<Shop>,
    pub portal: Option<Gate>,
    /// Segundos que quedan dentro del portal (0 = estás fuera).
    pub pocket: f32,
    pocket_t: f32,
    pocket_kind: u8,
    stash: Vec<Foe>,
    stash_events: Vec<ActiveEv>,
    pub dice: Option<Dice>,
    pub dance: Option<crate::forja::Dance>,
    pub stars: Vec<Star>,
    pub tanks: Vec<Tank>,
    star_t: f32,
    pub press_t: f32,
    pub rails: Option<(f32, f32)>,
    broken: Option<f32>,
    curtain: f32,
    pub lance_snd: f32,
    /// Al ganar, todo el botín viene hacia ti.
    pub pull: f32,
}

impl Extra {
    /// El mundo cambió de tamaño: todo conserva su lugar en la pantalla.
    pub fn rescale(&mut self, k: Vec2) {
        for m in self.mines.iter_mut() {
            m.pos *= k;
        }
        for f in self.fish.iter_mut() {
            f.pos *= k;
        }
        for c in self.corals.iter_mut() {
            c.base *= k;
        }
        for c in self.comets.iter_mut() {
            c.pos *= k;
        }
        for s in self.suns.iter_mut() {
            s.pos *= k;
        }
        for a in self.plasma.iter_mut() {
            a.x *= k.x;
        }
        for s in self.stars.iter_mut() {
            s.pos *= k;
        }
        for s in self.tanks.iter_mut() {
            s.pos *= k;
        }
        for z in [
            self.twin.as_mut().map(|t| &mut t.pos),
            self.friend.as_mut().map(|t| &mut t.ship.pos),
            self.shop.as_mut().map(|t| &mut t.pos),
            self.portal.as_mut().map(|t| &mut t.pos),
            self.dice.as_mut().map(|t| &mut t.pos),
        ]
        .into_iter()
        .flatten()
        {
            *z *= k;
        }
        if let Some((y, _)) = &mut self.rails {
            *y *= k.y;
        }
    }

    /// Velocidad del mundo durante TIEMPO ROTO: va y viene entre muy lento y rápido.
    pub fn time_k(&self) -> f32 {
        match self.broken {
            Some(t) => 0.9 + 0.58 * (t * 2.0).sin(),
            None => 1.0,
        }
    }
}

/// Apertura de una prensa a lo largo de su ciclo: espera, tiembla, cae de golpe y sube.
pub fn press_ext(t: f32) -> f32 {
    const CYCLE: f32 = 3.0;
    if t < 0.0 {
        return 0.0;
    }
    let rise = (t / 0.8).min(1.0);
    let k = t % CYCLE;
    let e = if k < 1.4 {
        0.24
    } else if k < 1.9 {
        0.24 + 0.03 * ((k * 70.0).sin())
    } else if k < 2.05 {
        0.24 + 0.76 * (k - 1.9) / 0.15
    } else if k < 2.35 {
        1.0
    } else {
        1.0 - 0.76 * (k - 2.35) / 0.65
    };
    e * rise
}

/// Efectos del dado, por cara.
const DICE: [(&str, &str); 6] = [
    ("SALIÓ 1", "EMBOSCADA"),
    ("SALIÓ 2", "APAGÓN CON PREMIO: LLUVIA DE ORO"),
    ("SALIÓ 3", "LLUVIA DE CHISPAS"),
    ("SALIÓ 4", "DOS VENTAJAS"),
    ("SALIÓ 5", "PULSO LLENO Y REPARACIÓN"),
    ("SALIÓ 6", "¡UNA TARJETA!"),
];

impl Game {
    // ───────────────────────── arranque de cada acontecimiento ─────────────────────────

    pub fn start_extra(&mut self, kind: Ev) {
        let b = self.bounds;
        let tier = self.run.tier();
        match kind {
            Ev::Elite => self.spawn_elite(),
            Ev::Dance => self.start_dance(),
            Ev::Train => {
                // el tren cruza de izquierda a derecha: rompes los vagones desde la cola
                let y = if self.player.y > b.y * 0.5 {
                    b.y * 0.26
                } else {
                    b.y * 0.76
                };
                let root = train(tier);
                let theme = Theme {
                    ramp: Ramp::Fire,
                    hull: pal(3),
                    accent: pal(9),
                };
                let mut s = Ship::new(root, Class::Common, theme, vec2(-34.0, y));
                s.spawn = 0.0;
                s.ang = 0.0;
                let long = s.reach;
                self.x.rails = Some((y, 0.0));
                let speed = ((b.x + long + 60.0) / 14.0).max(44.0);
                self.foes
                    .push(Foe::new(s, Path::Straight { vel: vec2(speed, 0.0) }, Role::Grunt));
            }
            Ev::Shoal => {
                let y = gen_range(b.y * 0.3, b.y * 0.7);
                let n = 26 + (tier * 3.0) as usize;
                for _ in 0..n.min(42) {
                    self.x.fish.push(Fish {
                        pos: vec2(b.x + gen_range(10.0, 80.0), y + gen_range(-26.0, 26.0)),
                        vel: vec2(-70.0, gen_range(-10.0, 10.0)),
                        alive: true,
                    });
                }
                self.x.fish_t = 0.0;
            }
            Ev::Assembly => {
                self.meet(Class::Fortress);
                let (mut root, _) = forge(Class::Fortress, tier + 2.6, false);
                root.scatter();
                let mut s = Ship::new(root, Class::Fortress, Theme::random(), vec2(b.x * 0.76, b.y * 0.5));
                s.spawn = 0.0;
                s.docking = true;
                self.ring_fx(s.pos, 90.0, 0.5, Ramp::Steel);
                self.foes.push(Foe::new(
                    s,
                    Path::Post {
                        at: vec2(b.x * 0.76, b.y * 0.5),
                        stay: 17.0,
                        exit: vec2(-46.0, 0.0),
                        spin: 0.32,
                    },
                    Role::Grunt,
                ));
            }
            Ev::Press => {
                self.blocks.clear();
                self.x.press_t = -0.6;
                for k in 0..3 {
                    let x = b.x * (0.34 + 0.22 * k as f32);
                    let gap = b.y * gen_range(0.36, 0.64);
                    let phase = -(k as f32) * 1.0;
                    for top in [true, false] {
                        self.blocks.push(Block {
                            rect: Rect::new(x, if top { 0.0 } else { b.y - 8.0 }, 34.0, 8.0),
                            vel: Vec2::ZERO,
                            press: Some((top, phase, gap)),
                        });
                    }
                }
            }
            Ev::Reflection => {
                let hp = 34.0 + tier * 14.0;
                self.x.twin = Some(Reflection {
                    pos: vec2(b.x + 20.0, self.player.y),
                    hp,
                    max: hp,
                    t: 0.0,
                    cd: 2.0,
                    hit: 0.0,
                    trail: Vec::new(),
                });
            }
            Ev::Curtain => self.x.curtain = gen_range(0.0, TAU),
            Ev::Crossfire => {
                for (k, (ramp, y)) in [(Ramp::Cyan, 0.24), (Ramp::Red, 0.78)].into_iter().enumerate() {
                    let theme = Theme {
                        ramp,
                        hull: pal(if k == 0 { 21 } else { 31 }),
                        accent: pal(RAMPS[ramp as usize][1]),
                    };
                    for i in 0..3 {
                        let (root, _) = generate(tier + 0.6, false);
                        let mut s = Ship::new(root, Class::Common, theme, vec2(b.x + 20.0 + i as f32 * 20.0, b.y * y));
                        s.spawn = 0.0;
                        s.ang = PI;
                        scale_hp(&mut s.root, 1.7);
                        let mut f = Foe::new(
                            s,
                            Path::Post {
                                at: vec2(b.x * (0.5 + 0.16 * i as f32), b.y * y + if i == 1 { 10.0 } else { 0.0 }),
                                stay: 11.5,
                                exit: vec2(-70.0, 0.0),
                                spin: 0.0,
                            },
                            Role::Grunt,
                        );
                        f.team = k as u8 + 1;
                        self.foes.push(f);
                    }
                }
            }
            Ev::Sos => {
                let (root, _) = generate(2.2, false);
                let theme = Theme {
                    ramp: Ramp::Cyan,
                    hull: pal(19),
                    accent: pal(18),
                };
                let mut s = Ship::new(root, Class::Common, theme, vec2(-26.0, b.y * 0.5));
                s.spawn = 0.0;
                s.ang = 0.0;
                let hp = 16.0 + tier * 3.0;
                self.x.friend = Some(Friend {
                    ship: s,
                    hp,
                    max: hp,
                    t: 0.0,
                    hit: 0.0,
                });
            }
            Ev::Merchant => {
                let up = 1.0 + 0.3 * self.run.cleared as f32;
                let price = |base: f32| ((base * up / 5.0).round() * 5.0) as u32;
                let mut items = vec![Item {
                    ware: Ware::Card,
                    price: price(170.0),
                    sold: false,
                }];
                items.push(if self.hull < self.hull_max {
                    Item {
                        ware: Ware::Repair,
                        price: price(90.0),
                        sold: false,
                    }
                } else {
                    Item {
                        ware: Ware::Temp(Boost::random()),
                        price: price(45.0),
                        sold: false,
                    }
                });
                items.push(Item {
                    ware: Ware::Temp(Boost::random()),
                    price: price(45.0),
                    sold: false,
                });
                self.x.shop = Some(Shop {
                    pos: vec2(b.x + 40.0, b.y * 0.5),
                    t: 0.0,
                    items,
                    deny: 0.0,
                });
            }
            Ev::Portal => {
                self.x.portal = Some(Gate {
                    pos: vec2(b.x + 16.0, gen_range(b.y * 0.28, b.y * 0.74)),
                    t: 0.0,
                });
            }
            Ev::Dice => {
                self.x.dice = Some(Dice {
                    pos: vec2(b.x + 16.0, gen_range(b.y * 0.35, b.y * 0.65)),
                    t: 0.0,
                    hp: 9.0,
                    hit: 0.0,
                    rolling: 0.0,
                    face: 1,
                    done: false,
                });
            }
            Ev::BrokenTime => self.x.broken = Some(0.0),
            _ => self.start_land(kind),
        }
    }

    pub fn end_extra(&mut self, kind: Ev) {
        match kind {
            Ev::BrokenTime => self.x.broken = None,
            Ev::Press => self.blocks.retain(|b| b.press.is_none()),
            Ev::Train => self.x.rails = None,
            Ev::Reflection => {
                // si no lo derrotas, se desvanece
                if let Some(r) = self.x.twin.take() {
                    self.boom(r.pos, 4.0, Ramp::Magenta);
                    self.banner("TU REFLEJO SE DESVANECE", "", Ramp::Magenta);
                }
            }
            _ => self.end_land(kind),
        }
    }

    fn spawn_elite(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        let class = [
            Class::Common,
            Class::Lancer,
            Class::Bomber,
            Class::Nest,
            Class::Fortress,
            Class::Medic,
        ][gen_range(0, 6)];
        let mut affixes = Vec::new();
        let n = if self.run.visited.len() >= 3 || self.run.lap > 0 {
            2
        } else {
            1
        };
        while affixes.len() < n {
            let a = AFFIXES[gen_range(0, AFFIXES.len())];
            if !affixes.contains(&a) {
                affixes.push(a);
            }
        }
        let (root, _) = forge(class, tier + 1.7, false);
        let mut theme = Theme::random();
        theme.ramp = Ramp::Red;
        theme.accent = pal(26);
        let mut s = Ship::new(root, class, theme, vec2(b.x + 40.0, b.y * 0.5));
        s.spawn = 0.0;
        s.ang = PI;
        let mut hp = 1.7 * self.run.toughness();
        if affixes.contains(&Affix::Armored) {
            hp *= 1.8;
        }
        if affixes.contains(&Affix::Swift) {
            hp *= 0.85;
        }
        scale_hp(&mut s.root, hp);
        s.plan = Some(Box::new(s.root.clone()));
        let name = boss_name(1);
        let first = affixes[0];
        let title = format!("{name} EL {}", first.name().trim_start_matches("CON "));
        let title = if first == Affix::Escort {
            format!("{name} Y SU ESCOLTA")
        } else {
            title
        };
        let sub = affixes.iter().map(|a| a.tip()).collect::<Vec<_>>().join(" · ");
        self.banner(format!("ÉLITE: {title}"), sub, Ramp::Red);
        if affixes.contains(&Affix::Escort) {
            for k in 0..3 {
                let (r, _) = forge(Class::Common, tier * 0.7, false);
                let y = b.y * (0.25 + 0.25 * k as f32);
                let mut e = Ship::new(r, Class::Common, theme, vec2(b.x + 24.0, y));
                e.spawn = 0.0;
                e.ang = PI;
                self.foes.push(Foe::new(
                    e,
                    Path::Post {
                        at: vec2(b.x * 0.62, y),
                        stay: 16.0,
                        exit: vec2(-60.0, 0.0),
                        spin: 0.0,
                    },
                    Role::Grunt,
                ));
            }
        }
        let mut f = Foe::new(s, Path::Elite { ty: b.y * 0.5 }, Role::Elite);
        f.elite = Some(EliteInfo { name: title, affixes });
        self.foes.push(f);
    }

    // ───────────────────────── mientras dura el evento ─────────────────────────

    /// Devuelve cada cuánto volver a llamar cuando el evento suelta algo.
    pub fn tick_extra(&mut self, kind: Ev, t: f32, ready: bool, dt: f32) -> Option<f32> {
        let b = self.bounds;
        let player = self.player;
        match kind {
            Ev::BrokenTime => {
                let k = self.x.time_k();
                if let Some(c) = &mut self.x.broken {
                    // el reloj de la anomalía corre a velocidad normal
                    *c += dt / k.max(0.3);
                }
                self.warp = self.warp.max(0.35 * (1.3 - self.x.time_k()).max(0.0));
                None
            }
            Ev::Press => {
                let before = press_ext(self.x.press_t);
                self.x.press_t += dt;
                let _ = before;
                // golpe seco cuando alguna prensa termina de caer
                for k in 0..3 {
                    let ph = self.x.press_t - k as f32;
                    if ph > 0.0 && (ph % 3.0) >= 2.05 && ((ph - dt) % 3.0) < 2.05 {
                        self.snd(Sfx::Slam);
                        self.shake = self.shake.max(3.0);
                    }
                }
                None
            }
            Ev::Comets if ready && t < 9.5 => {
                let down = gen_range(0, 2) == 0;
                let from = vec2(b.x + 60.0, if down { -40.0 } else { b.y + 40.0 });
                let to = vec2(-60.0, player.y + gen_range(-20.0, 20.0));
                self.x.comets.push(Comet {
                    pos: from,
                    vel: dir_or(to - from, Vec2::NEG_X) * 330.0,
                    warn: 1.15,
                    trail: 0.0,
                });
                self.snd(Sfx::LanceWarn);
                Some((2.2 - 0.1 * self.run.tier()).max(1.2))
            }
            Ev::Bloom if ready && t < 11.5 => {
                let top = gen_range(0, 2) == 0;
                self.x.corals.push(Coral {
                    base: vec2(b.x + 34.0, if top { 0.0 } else { b.y }),
                    ang: if top { FRAC_PI_2 } else { -FRAC_PI_2 } + gen_range(-0.25, 0.25),
                    root: Some(Twig::sprout(0, 5)),
                });
                Some(1.35)
            }
            Ev::Curtain if ready && t < 10.5 => {
                // columnas de agujas con un hueco que sube y baja
                self.x.curtain += 0.62;
                let gap = b.y * 0.52 + (self.x.curtain).sin() * b.y * 0.3;
                let half = 32.0 - 1.3 * self.run.depth();
                let mut y = 6.0;
                let bs = self.bspeed();
                while y < b.y {
                    if (y - gap).abs() > half {
                        self.enemy_shot(vec2(b.x + 8.0, y), vec2(-78.0 * bs, 0.0), ShotKind::Needle);
                    }
                    y += 11.0;
                }
                Some(1.25 - 0.05 * self.run.depth())
            }
            Ev::Plasma if ready && t < 9.6 && self.x.plasma.len() < 3 => {
                let w = gen_range(80.0, 150.0);
                self.x.plasma.push(Plasma {
                    x: (player.x + gen_range(-60.0, 130.0) - w * 0.5).clamp(-20.0, b.x - w + 20.0),
                    w,
                    h: gen_range(b.y * 0.34, b.y * 0.62),
                    t: 0.0,
                    top: gen_range(0, 2) == 0,
                });
                Some(1.7 - 0.12 * self.run.depth())
            }
            Ev::Suns if ready && t < 10.5 => {
                self.x.suns.push(Sun {
                    pos: vec2(b.x + 12.0, gen_range(26.0, b.y - 22.0)),
                    vel: vec2(-gen_range(34.0, 52.0), gen_range(-6.0, 6.0)),
                    t: 0.0,
                    hp: 11.0 + self.run.tier() * 3.0,
                    hit: 0.0,
                });
                self.snd(Sfx::Charge);
                Some(1.9)
            }
            Ev::Sos if ready && t < 11.0 => {
                // drones que van por la nave que hay que proteger
                let target = self.x.friend.as_ref().map(|f| f.ship.pos)?;
                let y = gen_range(16.0, b.y - 16.0);
                let from = [
                    vec2(b.x + 14.0, y),
                    vec2(target.x + 90.0, -14.0),
                    vec2(target.x + 90.0, b.y + 14.0),
                ][gen_range(0, 3)];
                let theme = Theme::random();
                for k in 0..3 {
                    let p = from + rand_dir() * (6.0 + 8.0 * k as f32);
                    let mut s = Ship::new(drone(), Class::Common, theme, p);
                    s.spawn = 0.0;
                    s.drone = true;
                    let lead = target + vec2(24.0, 0.0);
                    self.foes.push(Foe::new(
                        s,
                        Path::Rush {
                            vel: dir_or(lead - p, Vec2::NEG_X) * 78.0,
                        },
                        Role::Drone,
                    ));
                }
                Some(1.55)
            }
            _ => self.tick_land(kind, t, ready, dt),
        }
    }

    /// Estrellas fugaces: pasan sin avisar. Si le das a una, suelta una ventaja.
    pub fn random_star(&mut self, dt: f32) {
        self.x.star_t += dt;
        if self.x.star_t > 14.0 && gen_range(0.0, 1.0) < dt * 0.07 {
            self.x.star_t = 0.0;
            let b = self.bounds;
            let y = gen_range(20.0, b.y * 0.5);
            self.x.stars.push(Star {
                pos: vec2(b.x + 10.0, y),
                vel: vec2(-gen_range(150.0, 190.0), gen_range(18.0, 46.0)),
            });
            self.snd(Sfx::Star);
        }
    }

    // ───────────────────────── movimiento ─────────────────────────

    pub fn update_extra(&mut self, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let scroll = self.scroll_speed;
        self.x.lance_snd -= dt;
        self.update_land(dt);

        // minas
        let mut blasts = Vec::new();
        for m in self.x.mines.iter_mut() {
            m.t += dt;
            m.pos += (m.vel + vec2(-scroll * 0.25, 0.0)) * dt;
            m.vel *= (1.0 - 0.6 * dt).max(0.0);
            if m.fuse < 0.0 && m.t > 0.7 && m.pos.distance(player) < 26.0 {
                m.fuse = 0.55;
            }
            if m.fuse > 0.0 {
                m.fuse -= dt;
                if m.fuse <= 0.0 {
                    m.hp = 0.0;
                }
            }
            if m.hp <= 0.0 {
                blasts.push((m.pos, true));
            }
        }
        self.x.mines.retain(|m| m.hp > 0.0 && m.pos.x > -12.0 && m.t < 18.0);
        for (p, hot) in blasts {
            self.mine_blast(p, hot);
        }

        self.update_fish(dt);
        self.update_dance(dt);
        self.update_songs(dt);

        // corales
        let mut gone = false;
        for c in self.x.corals.iter_mut() {
            c.base.x -= scroll * dt;
            if let Some(r) = &mut c.root {
                r.update(dt);
            }
            gone |= c.root.is_none() || c.base.x < -90.0;
        }
        if gone {
            self.x.corals.retain(|c| c.root.is_some() && c.base.x > -90.0);
        }

        // cometas
        let mut embers = Vec::new();
        let mut launched = false;
        for c in self.x.comets.iter_mut() {
            if c.warn > 0.0 {
                c.warn -= dt;
                launched |= c.warn <= 0.0;
                continue;
            }
            c.pos += c.vel * dt;
            c.trail -= dt;
            if c.trail <= 0.0 {
                c.trail = 0.07;
                embers.push((c.pos, rand_dir() * gen_range(5.0, 16.0)));
            }
        }
        if launched {
            self.snd(Sfx::Whoosh);
        }
        for (p, v) in embers {
            self.parts.burst(p, Ramp::Fire, 8, 70.0, 0.5);
            if p.x > 0.0 && p.x < b.x && p.y > 0.0 && p.y < b.y {
                self.enemy_shot(p, v, ShotKind::Fire);
                if let Some(e) = self.ebullets.last_mut() {
                    e.life = 1.9;
                }
            }
        }
        self.x
            .comets
            .retain(|c| c.warn > 0.0 || (c.pos.x > -60.0 && c.pos.y > -90.0 && c.pos.y < b.y + 90.0));

        // soles enanos
        let mut novas = Vec::new();
        for s in self.x.suns.iter_mut() {
            s.t += dt;
            s.hit -= dt;
            s.pos += s.vel * dt;
            s.vel.x *= (1.0 - 0.25 * dt).max(0.0);
            if s.t >= SUN_LIFE && s.hp > 0.0 {
                s.hp = 0.0;
                novas.push(s.pos);
            }
        }
        self.x.suns.retain(|s| s.hp > 0.0 && s.pos.x > -20.0);
        for p in novas {
            self.boom(p, 9.0, Ramp::Fire);
            self.shot_ring(p, 18, 62.0, ShotKind::Fire);
            self.shot_ring(p, 12, 40.0, ShotKind::Fire);
        }

        // arcos de plasma
        for a in self.x.plasma.iter_mut() {
            a.t += dt;
            a.x -= scroll * 0.3 * dt;
        }
        self.x.plasma.retain(|a| a.t < PLASMA_WARN + PLASMA_LIFE);

        self.update_reflection(dt);
        self.update_friend(dt);
        self.update_shop(dt);

        // portal
        let mut enter = false;
        if let Some(g) = &mut self.x.portal {
            g.t += dt;
            g.pos.x -= (scroll * 0.7).max(24.0) * dt;
            g.pos.y += (g.t * 1.3).sin() * 8.0 * dt;
            enter = self.alive && g.pos.distance(player) < 15.0;
            if g.pos.x < -24.0 {
                self.x.portal = None;
            }
        }
        if enter {
            self.enter_pocket();
        }

        self.update_dice(dt);

        // estrellas fugaces
        let mut touched = Vec::new();
        self.x.stars.retain_mut(|s| {
            s.pos += s.vel * dt;
            if s.pos.distance(player) < 12.0 {
                touched.push(s.pos);
                return false;
            }
            s.pos.x > -20.0 && s.pos.y < b.y + 20.0
        });
        for p in touched {
            self.star_prize(p);
        }
        for s in &self.x.stars {
            self.parts
                .spark(s.pos, -s.vel * 0.2 + rand_dir() * 8.0, 0.5, 1.0, Ramp::Gold, 1, true);
        }
        // rieles del tren
        if let Some((_, k)) = &mut self.x.rails {
            *k = (*k + dt * 1.6).min(1.0);
        }
    }

    fn star_prize(&mut self, p: Vec2) {
        self.boom(p, 5.0, Ramp::Gold);
        self.float_text(p, "¡ESTRELLA!", Ramp::Gold);
        self.drop_pickup(p, Boost::random());
        self.spawn_gems(p, 10);
        self.add_score(800, p, true);
    }

    /// Explosión de una mina: daña a los enemigos cercanos, prende otras minas y, si te
    /// estaba persiguiendo (`hot`), también a ti.
    fn mine_blast(&mut self, p: Vec2, hot: bool) {
        const R: f32 = 34.0;
        self.boom(p, 6.0, Ramp::Red);
        self.ring_fx(p, 170.0, 0.2, Ramp::Red);
        let ids: Vec<usize> = (0..self.foes.len())
            .filter(|&i| {
                let s = &self.foes[i].ship;
                s.pos.distance(p) < R + s.reach * 0.5
            })
            .collect();
        for i in ids {
            let q = self.foes[i].ship.pos;
            // golpea la pieza más cercana a la mina
            let edge = q + dir_or(p - q, Vec2::X) * (self.foes[i].ship.reach * 0.5).min(p.distance(q));
            if !self.trap_hit(i, edge, 7.0, q - p, Trap::Mine) {
                self.trap_hit(i, q, 7.0, q - p, Trap::Mine);
            }
        }
        for m in self.x.mines.iter_mut() {
            if m.hp > 0.0 && m.fuse < 0.0 && m.pos.distance(p) < R {
                m.fuse = 0.12;
            }
        }
        if hot && self.player.distance(p) < 23.0 {
            self.hurt_by(Blow::Mine);
        }
    }

    /// Cardumen: cada pez mira solo a sus vecinos (separarse, alinearse, juntarse) y el grupo
    /// entero da vueltas alrededor de ti.
    fn update_fish(&mut self, dt: f32) {
        if self.x.fish.is_empty() {
            return;
        }
        self.x.fish_t += dt;
        let t = self.x.fish_t;
        let b = self.bounds;
        let leaving = t > 13.0;
        let goal = if leaving {
            vec2(-120.0, b.y * 0.5)
        } else {
            let a = t * 0.95;
            let c = vec2(b.x * 0.56, b.y * 0.5).lerp(self.player, 0.45);
            c + vec2(a.cos() * b.x * 0.3, (a * 1.6).sin() * b.y * 0.36)
        };
        let snap: Vec<(Vec2, Vec2)> = self.x.fish.iter().map(|f| (f.pos, f.vel)).collect();
        for (i, f) in self.x.fish.iter_mut().enumerate() {
            let (mut sep, mut ali, mut coh, mut n) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO, 0.0f32);
            for (j, (p, v)) in snap.iter().enumerate() {
                let d = f.pos - *p;
                let l2 = d.length_squared();
                if i == j || l2 > 34.0 * 34.0 {
                    continue;
                }
                if l2 < 100.0 {
                    sep += d / l2.max(4.0) * 90.0;
                }
                ali += *v;
                coh += *p;
                n += 1.0;
            }
            let mut acc = sep * 9.0 + dir_or(goal - f.pos, Vec2::NEG_X) * 120.0;
            if n > 0.0 {
                acc += (ali / n - f.vel) * 1.8 + (coh / n - f.pos) * 3.0;
            }
            f.vel += acc * dt;
            let sp = f.vel.length().clamp(55.0, 125.0);
            f.vel = dir_or(f.vel, Vec2::NEG_X) * sp;
            f.pos += f.vel * dt;
        }
        self.x
            .fish
            .retain(|f| f.alive && !(leaving && (f.pos.x < -20.0 || f.pos.y < -60.0 || f.pos.y > b.y + 60.0)));
    }

    fn update_reflection(&mut self, dt: f32) {
        let Some(mut r) = self.x.twin.take() else { return };
        let b = self.bounds;
        r.t += dt;
        r.hit -= dt;
        r.cd -= dt;
        r.trail.push(self.player);
        // copia lo que hiciste hace un instante
        let lag = 18;
        let seen = if r.trail.len() > lag {
            r.trail.remove(0)
        } else {
            self.player
        };
        let goal = vec2((b.x - seen.x).max(b.x * 0.55), seen.y);
        r.pos += (goal - r.pos) * (1.0 - (-7.0 * dt).exp());
        if r.cd <= 0.0 && r.t > 1.6 {
            r.cd = 0.36;
            let bs = self.bspeed();
            self.enemy_shot(r.pos - vec2(9.0, 0.0), vec2(-118.0 * bs, 0.0), ShotKind::Needle);
            if (r.t / 0.36) as u32 % 6 == 0 {
                for a in [-0.35f32, 0.35] {
                    self.enemy_shot(r.pos - vec2(9.0, 0.0), rot(vec2(-95.0 * bs, 0.0), a), ShotKind::Orb);
                }
            }
        }
        if gen_range(0.0, 1.0) < dt * 40.0 {
            self.parts.spark(
                r.pos + vec2(7.0, 0.0),
                vec2(gen_range(40.0, 90.0), gen_range(-8.0, 8.0)),
                0.3,
                2.0,
                Ramp::Magenta,
                1,
                false,
            );
        }
        if r.hp <= 0.0 {
            self.boom(r.pos, 12.0, Ramp::Magenta);
            self.banner("VENCISTE A TU REFLEJO", "", Ramp::Magenta);
            self.drop_cycle(r.pos);
            self.spawn_gems(r.pos, 24);
            self.add_score(2500, r.pos, true);
            self.hitstop = 0.08;
            self.events.retain(|e| e.kind != Ev::Reflection);
        } else {
            self.x.twin = Some(r);
        }
    }

    fn update_friend(&mut self, dt: f32) {
        let Some(mut f) = self.x.friend.take() else { return };
        let b = self.bounds;
        f.t += dt;
        f.hit -= dt;
        let speed = (b.x + 60.0) / 14.0;
        f.ship.pos.x += speed * dt;
        f.ship.pos.y = b.y * 0.5 + (f.t * 0.8).sin() * b.y * 0.12;
        f.ship.ang = 0.1 * (f.t * 0.8).cos();
        // las balas enemigas y los drones le hacen daño
        let (p, reach) = (f.ship.pos, f.ship.reach);
        let mut hits = 0.0;
        self.ebullets.retain(|e| {
            if e.pos.distance(p) < reach * 0.7 {
                hits += 0.6;
                false
            } else {
                true
            }
        });
        let ids: Vec<usize> = (0..self.foes.len())
            .filter(|&i| self.foes[i].role == Role::Drone && self.foes[i].ship.pos.distance(p) < reach * 0.7 + 4.0)
            .collect();
        for i in ids {
            let q = self.foes[i].ship.pos;
            self.foe_hit(i, q, 99.0, Vec2::X);
            hits += 2.0;
        }
        if hits > 0.0 {
            f.hp -= hits;
            f.hit = 0.08;
            self.parts.burst(p, Ramp::Steel, 8, 70.0, 0.3);
        }
        if f.hp <= 0.0 {
            for k in 0..4 {
                self.boom(p + rand_dir() * 8.0, 6.0 + k as f32, Ramp::Fire);
            }
            self.banner("SE PERDIÓ LA NAVE", "NO LLEGASTE A TIEMPO", Ramp::Red);
            return;
        }
        if f.ship.pos.x > b.x + reach {
            self.banner("¡A SALVO!", "TE DEJARON UNA TARJETA EN AGRADECIMIENTO", Ramp::Cyan);
            self.drop_card(vec2(b.x - 20.0, p.y));
            self.add_score(2000, vec2(b.x - 40.0, p.y), true);
            self.snd(Sfx::Fusion);
            return;
        }
        self.x.friend = Some(f);
    }

    fn update_shop(&mut self, dt: f32) {
        let Some(mut s) = self.x.shop.take() else { return };
        let b = self.bounds;
        s.t += dt;
        s.deny -= dt;
        let goal = if s.t < SHOP_TIME { b.x * 0.82 } else { b.x + 90.0 };
        s.pos.x += (goal - s.pos.x) * (1.0 - (-2.2 * dt).exp());
        s.pos.y = b.y * 0.5 + (s.t * 1.2).sin() * 4.0;
        let mut buy_card = false;
        if s.open() && self.alive {
            for i in 0..s.items.len() {
                if s.items[i].sold || s.item_pos(i, b).distance(self.player) > 13.0 {
                    continue;
                }
                let price = s.items[i].price;
                if self.run.sparks < price {
                    if s.deny <= 0.0 {
                        s.deny = 1.2;
                        self.snd(Sfx::Deny);
                        let need = price - self.run.sparks;
                        self.float_text(
                            self.player + vec2(0.0, -14.0),
                            format!("TE FALTAN {need} CHISPAS"),
                            Ramp::Red,
                        );
                    }
                    continue;
                }
                self.run.sparks -= price;
                s.items[i].sold = true;
                self.snd(Sfx::Buy);
                self.parts.ring(s.item_pos(i, b), Ramp::Gold, 40, 110.0, 0.5);
                match s.items[i].ware {
                    Ware::Card => buy_card = true,
                    Ware::Repair => self.collect(Boost::Repair),
                    Ware::Temp(k) => self.collect(k),
                }
            }
        }
        if s.t < SHOP_TIME || s.pos.x < b.x + 60.0 {
            self.x.shop = Some(s);
        }
        if buy_card {
            self.mid_pick = true;
            self.run.picks_left = 1;
            self.offer_upgrade();
        }
    }

    fn update_dice(&mut self, dt: f32) {
        let Some(mut d) = self.x.dice.take() else { return };
        let b = self.bounds;
        d.t += dt;
        d.hit -= dt;
        let goal = if d.t < 13.0 && !d.done { b.x * 0.68 } else { -40.0 };
        d.pos.x += (goal - d.pos.x) * (1.0 - (-1.4 * dt).exp());
        d.pos.y += (d.t * 1.5).sin() * 9.0 * dt;
        if d.hp <= 0.0 && d.rolling <= 0.0 && !d.done {
            d.rolling = 1.5;
            self.snd(Sfx::Dice);
        }
        if d.rolling > 0.0 {
            d.rolling -= dt;
            // las caras pasan cada vez más lento
            let step = 0.05 + 0.2 * (1.0 - d.rolling / 1.5).max(0.0);
            if (d.rolling / step).floor() != ((d.rolling + dt) / step).floor() {
                d.face = gen_range(1, 7) as u8;
            }
            if d.rolling <= 0.0 {
                d.done = true;
                self.dice_result(d.face, d.pos);
            }
        }
        if d.pos.x > -30.0 {
            self.x.dice = Some(d);
        }
    }

    fn dice_result(&mut self, face: u8, p: Vec2) {
        let (title, sub) = DICE[face as usize - 1];
        let good = face >= 3;
        self.banner(title, sub, if good { Ramp::Gold } else { Ramp::Red });
        self.boom(p, 6.0, if good { Ramp::Gold } else { Ramp::Red });
        self.snd(if good { Sfx::Choose } else { Sfx::Deny });
        match face {
            1 => {
                self.ambush_warn = 1.4;
                self.events.push(ActiveEv {
                    kind: Ev::Ambush,
                    t: 0.0,
                    dur: 6.0,
                    spawn: 0.0,
                });
            }
            2 => {
                self.dark_goal = 1.0;
                self.gold = 9.0;
                self.events.push(ActiveEv {
                    kind: Ev::Blackout,
                    t: 0.0,
                    dur: 9.0,
                    spawn: 0.0,
                });
            }
            3 => {
                for k in 0..4 {
                    self.spawn_gems(p + Vec2::from_angle(k as f32 * FRAC_PI_2) * 14.0, 14);
                }
            }
            4 => {
                self.drop_pickup(p + vec2(0.0, -10.0), Boost::random());
                self.drop_pickup(p + vec2(0.0, 10.0), Boost::random());
            }
            5 => {
                self.pulse = self.pulse_max();
                self.snd(Sfx::PulseReady);
                self.drop_pickup(p, Boost::Repair);
            }
            _ => self.drop_card(p),
        }
    }

    // ───────────────────────── la dimensión del portal ─────────────────────────

    fn enter_pocket(&mut self) {
        self.x.portal = None;
        self.x.pocket = 10.0;
        self.x.pocket_t = 0.0;
        self.x.pocket_kind = gen_range(0, 3) as u8;
        // lo que estaba pasando afuera se congela y vuelve al salir
        self.x.stash = std::mem::take(&mut self.foes);
        self.x.stash_events = std::mem::take(&mut self.events);
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.meteors.clear();
        self.jellies.clear();
        self.shards.clear();
        self.nodes.clear();
        self.globs.clear();
        self.pairs.clear();
        self.spores.clear();
        self.blocks.clear();
        self.holes.clear();
        self.x.mines.clear();
        self.x.corals.clear();
        self.x.comets.clear();
        self.x.suns.clear();
        self.x.plasma.clear();
        self.x.fish.clear();
        self.wind = Vec2::ZERO;
        self.dark_goal = 0.0;
        self.flash = 0.8;
        self.warp = 0.8;
        self.shake = self.shake.max(5.0);
        self.push_wave(self.player, 3.0, 420.0);
        self.banner("DIMENSIÓN DE BOLSILLO", "¡JUNTA TODO LO QUE PUEDAS!", Ramp::Magenta);
        self.snd(Sfx::Portal);
    }

    pub fn update_pocket(&mut self, dt: f32) {
        let b = self.bounds;
        self.x.pocket -= dt;
        self.x.pocket_t += dt;
        let t = self.x.pocket_t;
        self.invuln = self.invuln.max(0.1);
        // cintas de chispas con formas distintas
        let step = 0.085;
        if (t / step).floor() != ((t - dt) / step).floor() && self.x.pocket > 1.6 {
            let mid = b.y * 0.5;
            let a = t * 2.4;
            let ys: Vec<f32> = match self.x.pocket_kind {
                // doble hélice
                0 => vec![mid + a.sin() * b.y * 0.3, mid - a.sin() * b.y * 0.3],
                // serpentina que se abre
                1 => vec![mid + (a * 0.8).sin() * b.y * 0.34 * (0.4 + 0.6 * (t * 0.7).sin().abs())],
                // tres carriles que se turnan
                _ => {
                    let k = ((t * 1.4) as usize) % 3;
                    vec![b.y * (0.25 + 0.25 * k as f32), b.y * (0.25 + 0.25 * k as f32) + 9.0]
                }
            };
            for y in ys {
                if self.gems.len() < 260 {
                    self.gems.push(Gem {
                        pos: vec2(b.x + 8.0, y),
                        vel: vec2(-120.0, 0.0),
                        life: 7.0,
                        big: gen_range(0, 9) == 0,
                    });
                }
            }
        }
        for at in [2.6f32, 5.4] {
            if t >= at && t - dt < at {
                self.drop_cycle(vec2(b.x - 8.0, b.y * gen_range(0.3, 0.7)));
            }
        }
        self.warp = self.warp.max(0.12 + 0.08 * (t * 3.0).sin());
        if self.x.pocket <= 0.0 {
            self.x.pocket = 0.0;
            self.foes = std::mem::take(&mut self.x.stash);
            self.events = std::mem::take(&mut self.x.stash_events);
            self.dark_goal = 0.0;
            self.invuln = 2.0;
            self.flash = 0.7;
            self.warp = 0.7;
            self.push_wave(self.player, 2.5, 420.0);
            self.snd(Sfx::Portal);
            // nadie reaparece encima de ti
            let p = self.player;
            for f in self.foes.iter_mut() {
                if f.ship.pos.distance(p) < f.ship.reach + 40.0 {
                    f.ship.pos.x = p.x + f.ship.reach + 70.0;
                }
            }
        }
    }

    // ───────────────────────── golpes ─────────────────────────

    pub fn extra_targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.x.fish.iter().map(|f| f.pos));
        v.extend(self.nova.nuclei.iter().filter(|k| k.kind != 6).map(|k| k.pos));
        v.extend(self.x.suns.iter().map(|s| s.pos));
        v.extend(self.x.stars.iter().map(|s| s.pos));
        if let Some(r) = &self.x.twin {
            v.push(r.pos);
        }
        if let Some(d) = &self.x.dance {
            v.extend(d.buoys.iter().filter(|b| b.hp > 0.0).map(|b| b.pos));
        }
        if let Some(d) = self.x.dice.as_ref().filter(|d| d.hp > 0.0) {
            v.push(d.pos);
        }
        self.rift_targets(v);
        self.titan_targets(v);
        self.land_targets(v);
    }

    /// ¿Una bala tuya le pegó a algo de aquí?
    pub fn extra_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        if self.tank_hit(p, r, dmg) || self.land_hit(p, r, dmg) {
            return true;
        }
        if let Some(m) = self
            .x
            .mines
            .iter_mut()
            .find(|m| m.hp > 0.0 && m.pos.distance(p) < 5.0 + r)
        {
            // la detonas tú: daña a los enemigos, no a ti
            m.hp = 0.0;
            let q = m.pos;
            self.x.mines.retain(|m| m.hp > 0.0);
            self.mine_blast(q, false);
            self.add_score(60, q, false);
            return true;
        }
        if let Some(f) = self.x.fish.iter_mut().find(|f| f.alive && f.pos.distance(p) < 4.0 + r) {
            f.alive = false;
            let q = f.pos;
            self.parts.burst(q, Ramp::Cyan, 8, 80.0, 0.35);
            self.snd(Sfx::Boom1);
            self.spawn_gems(q, 1);
            self.add_score(35, q, false);
            return true;
        }
        for i in 0..self.x.corals.len() {
            let c = &mut self.x.corals[i];
            if (c.base.x - p.x).abs() > 110.0 {
                continue;
            }
            let mut cut = Vec::new();
            let Some(root) = &mut c.root else { continue };
            let base = c.base;
            let ang = c.ang;
            match root.hurt(base, ang, p, r, dmg, &mut cut) {
                None => continue,
                Some(true) => {
                    if let Some(dead) = c.root.take() {
                        dead.walk(base, ang, 0, &mut |s, e, _, _| cut.push((s + e) * 0.5));
                    }
                }
                Some(false) => {}
            }
            self.parts.burst(p, Ramp::Magenta, 3, 60.0, 0.25);
            for q in cut {
                self.boom(q, 3.0, Ramp::Magenta);
                self.spawn_gems(q, 1);
                self.add_score(45, q, false);
            }
            return true;
        }
        for i in 0..self.x.suns.len() {
            let s = &mut self.x.suns[i];
            if s.pos.distance(p) < s.radius() + r {
                s.hp -= dmg;
                s.hit = 0.05;
                // cada impacto lo retrasa un poco
                s.t = (s.t - 0.03).max(0.0);
                if s.hp <= 0.0 {
                    let q = s.pos;
                    self.boom(q, 7.0, Ramp::Gold);
                    self.spawn_gems(q, 7);
                    self.add_score(300, q, true);
                }
                return true;
            }
        }
        if self.dance_hit(p, r, dmg) || self.nova_hit(p, r, dmg) || self.hole_hit(p, r, dmg) {
            return true;
        }
        if let Some(t) = &mut self.x.twin {
            if t.pos.distance(p) < 8.0 + r {
                t.hp -= dmg;
                t.hit = 0.05;
                self.parts.burst(p, Ramp::Magenta, 4, 80.0, 0.25);
                return true;
            }
        }
        if let Some(d) = &mut self.x.dice {
            if d.hp > 0.0 && d.pos.distance(p) < 12.0 + r {
                d.hp -= dmg;
                d.hit = 0.05;
                return true;
            }
        }
        if let Some(i) = self.x.stars.iter().position(|s| s.pos.distance(p) < 10.0 + r) {
            let q = self.x.stars.remove(i).pos;
            self.star_prize(q);
            return true;
        }
        false
    }

    /// ¿Algo de los acontecimientos toca la nave? Dice qué fue.
    pub fn extra_touch(&self, p: Vec2) -> Option<Blow> {
        if self.dance_touch(p) {
            return Some(Blow::Crash);
        }
        if let Some(h) = self.hazards.iter().find(|h| seg_dist(p, h.a, h.b) < h.r + hitbox()) {
            return Some(h.blow);
        }
        if let Some(k) = self.rift_touch(p).or_else(|| self.titan_touch(p)) {
            return Some(k);
        }
        if self.nova_touch(p) || self.hole_touch(p) {
            return Some(Blow::Fire);
        }
        let x = &self.x;
        if x.fish.iter().any(|f| f.pos.distance(p) < 2.0 + hitbox()) {
            return Some(Blow::Swarm);
        }
        for c in &x.corals {
            if (c.base.x - p.x).abs() > 110.0 {
                continue;
            }
            let mut hit = false;
            if let Some(r) = &c.root {
                r.walk(c.base, c.ang, 0, &mut |a, b, d, _| {
                    hit |= seg_dist(p, a, b) < hitbox() + if d < 2 { 1.5 } else { 0.8 };
                });
            }
            if hit {
                return Some(Blow::Wall);
            }
        }
        if x.comets
            .iter()
            .any(|c| c.warn <= 0.0 && c.pos.distance(p) < 13.0 + hitbox())
        {
            return Some(Blow::Rock);
        }
        if x.suns.iter().any(|s| s.pos.distance(p) < s.radius() * 0.85 + hitbox()) {
            return Some(Blow::Fire);
        }
        for a in x.plasma.iter().filter(|a| a.grow() > 0.15) {
            let pts = a.points(self.bounds, false);
            if pts.windows(2).any(|w| seg_dist(p, w[0], w[1]) < 2.0 + hitbox()) {
                return Some(Blow::Bolt);
            }
        }
        let twin = x
            .twin
            .as_ref()
            .is_some_and(|t| t.t > 1.0 && t.pos.distance(p) < 6.0 + hitbox());
        twin.then_some(Blow::Crash)
    }

    pub fn extra_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        self.nova_band(c, r0, r1);
        self.hole_band(c, r0, r1);
        self.rift_pulse(c, r0, r1);
        self.titan_pulse(c, r0, r1);
        self.land_pulse(c, r0, r1);
        let in_band = |p: Vec2, pad: f32| {
            let d = p.distance(c);
            d >= r0 - pad && d < r1 + pad
        };
        let mut pops = Vec::new();
        for f in self.x.fish.iter_mut().filter(|f| f.alive && in_band(f.pos, 4.0)) {
            f.alive = false;
            pops.push(f.pos);
        }
        for p in pops {
            self.parts.burst(p, Ramp::Cyan, 6, 80.0, 0.35);
            self.spawn_gems(p, 1);
        }
        let mines: Vec<Vec2> = self
            .x
            .mines
            .iter()
            .filter(|m| in_band(m.pos, 4.0))
            .map(|m| m.pos)
            .collect();
        self.x.mines.retain(|m| !in_band(m.pos, 4.0));
        for k in self.x.tanks.iter_mut().filter(|k| k.fuse < 0.0 && in_band(k.pos, 6.0)) {
            k.fuse = 0.05;
        }
        for p in mines {
            self.mine_blast(p, false);
        }
        for s in self.x.suns.iter_mut().filter(|s| in_band(s.pos, 8.0)) {
            s.hp -= 14.0;
        }
        if let Some(t) = self.x.twin.as_mut().filter(|t| in_band(t.pos, 6.0)) {
            t.hp -= 14.0;
        }
        if let Some(d) = &mut self.x.dance {
            for k in d.buoys.iter_mut().filter(|k| k.hp > 0.0 && in_band(k.pos, 7.0)) {
                k.hp *= 0.4;
                k.hit = 0.1;
            }
        }
        self.x.plasma.retain(|a| (a.x + a.w * 0.5 - c.x).abs() > r1);
        // los corales que toca se quiebran enteros
        for i in (0..self.x.corals.len()).rev() {
            let mut near = false;
            let mut mids = Vec::new();
            let k = &self.x.corals[i];
            if let Some(r) = &k.root {
                r.walk(k.base, k.ang, 0, &mut |a, b, _, _| {
                    let m = (a + b) * 0.5;
                    near |= in_band(m, 6.0);
                    mids.push(m);
                });
            }
            if near {
                self.x.corals.remove(i);
                for m in mids {
                    self.parts.burst(m, Ramp::Magenta, 8, 80.0, 0.4);
                    self.spawn_gems(m, 1);
                }
            }
        }
    }
}
