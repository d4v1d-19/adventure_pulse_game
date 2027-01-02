//! Los cinco jefes de escenario. Cada uno juega distinto:
//!
//! * La Excavadora (Óxido): hay que arrancarle las placas para romper el taladro y llegar
//!   al núcleo; cuando se enoja, embiste.
//! * La Medusa (Coral): sus tentáculos son árboles recursivos; cortar un tramo se lleva todo
//!   lo que cuelga de él. Si se queda sin brazos, le vuelven a crecer una vez.
//! * El Núcleo (Estación): tres anillos que giran a distinta velocidad protegen el ojo; hay
//!   que abrir camino entre los huecos.
//! * El Prisma (Cristal): al romperse se parte en dos prismas más chicos, que se vuelven a
//!   partir (1 + 2 + 4 + 8).
//! * El Leviatán (Corona): una serpiente de segmentos; si rompes uno del medio, la cola se
//!   separa y se vuelve otra serpiente con cabeza propia.
//!
//! El sexto, el Corazón del Pulso, es una nave modular gigante y vive en `juego.rs`.

use crate::criaturas::Beasts;
use crate::gfx::*;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[path = "jefes_pintura.rs"]
mod pintura;
pub use pintura::{draw_serpent, wince};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShotKind {
    Dot,
    Orb,
    Rock,
    Fire,
    Needle,
    /// Cañonazo de una nave enorme.
    Shell,
    /// Chispa de un fuego artificial, del color del cohete.
    Ember(Ramp),
}

impl ShotKind {
    pub fn radius(self) -> f32 {
        match self {
            ShotKind::Shell => 6.0,
            ShotKind::Orb | ShotKind::Rock => 2.5,
            ShotKind::Fire | ShotKind::Ember(_) => 2.0,
            _ => 1.5,
        }
    }
}

pub struct Shot {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: ShotKind,
}

/// Haz de energía: primero un aviso (`warn`) y luego quema durante `life`.
#[derive(Clone, Copy)]
pub struct Beam {
    pub a: Vec2,
    pub b: Vec2,
    pub warn: f32,
    pub life: f32,
    pub width: f32,
    pub ramp: Ramp,
    pub vel: Vec2,
    /// Ficha del linaje de quien lo dispara (0 = nadie en particular).
    pub gene: u16,
}

impl Beam {
    pub fn active(&self) -> bool {
        self.warn <= 0.0
    }
    /// Haz que dura un solo cuadro (los que giran se vuelven a crear cada vez).
    pub fn now(a: Vec2, b: Vec2, width: f32, ramp: Ramp, warning: bool) -> Beam {
        Beam {
            a,
            b,
            warn: if warning { 0.0001 } else { 0.0 },
            life: 0.0001,
            width,
            ramp,
            vel: Vec2::ZERO,
            gene: 0,
        }
    }
    pub fn aimed(a: Vec2, dir: Vec2, warn: f32, life: f32, width: f32, ramp: Ramp) -> Beam {
        Beam {
            a,
            b: a + dir * 900.0,
            warn,
            life,
            width,
            ramp,
            vel: Vec2::ZERO,
            gene: 0,
        }
    }
}

/// Lo que un jefe le pide al juego en cada cuadro.
#[derive(Default)]
pub struct Out {
    pub shots: Vec<Shot>,
    pub beams: Vec<Beam>,
    pub booms: Vec<(Vec2, f32, Ramp)>,
    pub sparks: Vec<(Vec2, Ramp)>,
    pub meteors: Vec<(Vec2, Vec2, u8)>,
    pub gems: Vec<(Vec2, u32)>,
    /// Franjas horizontales de aviso: (y, alto).
    pub lanes: Vec<(f32, f32)>,
    pub shake: f32,
    pub score: u64,
    // ── solo en la supernova y el agujero negro ──
    pub fronts: Vec<crate::nova::Front>,
    /// Haces que alumbran el gas: ángulo, fuerza y pares.
    pub lamp: Option<(f32, f32, f32)>,
    /// Qué tan rápido giran.
    pub sweep: f32,
    pub shout: Option<(&'static str, &'static str, Ramp)>,
    /// Con cuánta fuerza jala lo que hay alrededor.
    pub pull: f32,
}

pub struct Ctx {
    pub player: Vec2,
    pub bounds: Vec2,
    /// 1.0 normal; más alto con «jefe furioso» y en las vueltas siguientes.
    pub rate: f32,
}

pub trait Jefe {
    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out);
    /// Bala del jugador en `p` (radio `r`): true si chocó con algo, aunque no le haga daño.
    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool;
    /// Partes del cuerpo que dañan al jugador si las toca.
    fn bodies(&self, v: &mut Vec<(Vec2, f32)>);
    fn hp(&self) -> (f32, f32);
    /// La parte que lo mata cuando se acaba (vida y máximo).
    fn vital(&self) -> (f32, f32) {
        self.hp()
    }
    fn dead(&self) -> bool;
    fn draw(&self, t: f32, shadow: Option<Color>);
    /// Lo dibuja en su lienzo, con el origen de su pantalla en `o` y a escala `k`. Si devuelve
    /// `false`, no tiene uno y hay que usar `draw`.
    fn paint(&self, _t: f32, _o: Vec2, _k: f32, _big: &Beasts) -> bool {
        false
    }
    fn lights(&self, t: f32, v: &mut Vec<Light>);
    /// Blancos para los misiles.
    fn targets(&self, v: &mut Vec<Vec2>);
    /// Se comió algo.
    fn feed(&mut self, _k: f32) {}
    /// Para su entrada (`entrada.rs`): con menos de 1 ya está en su lugar, pero no pelea.
    fn stage(&mut self, _e: f32) {}
    /// Qué tan lejos están una de otra las partes de una quimera (en pantallas).
    fn split(&mut self, _k: f32) {}
    /// El medio núcleo de la travesía entre dos (nadie más contesta).
    fn half(&self) -> Option<&crate::mitad::Mitad> {
        None
    }
    fn half_mut(&mut self) -> Option<&mut crate::mitad::Mitad> {
        None
    }
}

/// Crea el jefe del escenario. `k` multiplica la vida (vueltas y «jefe furioso»).
pub fn make(zone: Zone, b: Vec2, k: f32) -> Box<dyn Jefe> {
    match zone {
        Zone::Rust => Box::new(Excavadora::new(b, k)),
        Zone::Coral => Box::new(Medusa::new(b, k)),
        Zone::Station => Box::new(Nucleo::new(b, k)),
        Zone::Crystal => Box::new(Prisma::new(b, k)),
        _ => Box::new(Leviatan::new(b, k)),
    }
}

// ───────────────────────────── mutaciones y quimeras ─────────────────────────────

/// Cambios que puede traer un jefe conocido.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mutation {
    None,
    /// Dos a la vez, más chicos.
    Double,
    /// Tres diminutos.
    Swarm,
    Giant,
    /// Ataca más seguido.
    Fierce,
    /// Sangra balas.
    Volatile,
    /// A ratos desaparece.
    Ghost,
    /// Pide refuerzos.
    Escort,
    /// Trae acontecimientos.
    Storm,
}

impl Mutation {
    pub fn name(self) -> &'static str {
        match self {
            Mutation::None => "",
            Mutation::Double => "DOBLE",
            Mutation::Swarm => "TRIPLE",
            Mutation::Giant => "COLOSAL",
            Mutation::Fierce => "FEROZ",
            Mutation::Volatile => "QUE SANGRA FUEGO",
            Mutation::Ghost => "FANTASMA",
            Mutation::Escort => "Y SU CORTE",
            Mutation::Storm => "Y SU TORMENTA",
        }
    }
}

/// Uno o varios jefes en un solo cuerpo. Cada parte cree que está sola en una pantalla propia:
/// el coro traduce posiciones, disparos y golpes entre esa pantalla y la de verdad. Cuando
/// queda una sola, se queda con todo el espacio y se enfurece.
pub struct Coro {
    /// Tamaño de la pantalla en el último cuadro (el dibujo y los golpes no lo reciben).
    b: Vec2,
    parts: Vec<Voz>,
    n: usize,
    max: f32,
    vital: f32,
    out: Out,
    t: f32,
    rate: f32,
    /// Las quimeras llevan un cordón entre sus partes.
    cord: bool,
    mutation: Mutation,
    bleed: f32,
    /// Separación extra entre las partes, mientras llegan.
    apart: f32,
}

struct Voz {
    jefe: Box<dyn Jefe>,
    /// Corrimiento de su pantalla (en pantallas) y escala.
    off: Vec2,
    k: f32,
}

/// Qué tan grandes se ven los jefes de siempre, y los que mueve el Corazón.
const BIG: f32 = 1.3;
pub const PUPPET: f32 = 1.95;

impl Coro {
    fn new(list: &[(Zone, Vec2, f32)], b: Vec2, hp: f32, rate: f32, mutation: Mutation, cord: bool) -> Coro {
        let parts: Vec<Voz> = list
            .iter()
            .map(|&(z, off, k)| {
                // crecen desde donde se paran, no desde la esquina
                let k = k * BIG;
                Voz {
                    jefe: make(z, b / k, hp),
                    off,
                    k,
                }
            })
            .collect();
        let max = parts.iter().map(|v| v.jefe.hp().1).sum();
        let vital = parts.iter().map(|v| v.jefe.vital().1).sum();
        Coro {
            b,
            n: parts.len(),
            parts,
            max,
            vital,
            out: Out::default(),
            t: 0.0,
            rate,
            cord,
            mutation,
            bleed: 0.0,
            apart: 0.0,
        }
    }

    /// Lo que se corre cada parte mientras las quimeras todavía no chocan.
    fn gap(&self, off: Vec2, b: Vec2) -> Vec2 {
        vec2(0.0, off.y.signum() * self.apart * b.y)
    }

    /// Un jefe conocido con una mutación.
    pub fn mutant(z: Zone, m: Mutation, b: Vec2, k: f32) -> Coro {
        match m {
            Mutation::Double => Coro::new(
                &[(z, vec2(0.0, -0.22), 0.72), (z, vec2(0.02, 0.24), 0.72)],
                b,
                k * 0.55,
                0.72,
                m,
                false,
            ),
            Mutation::Swarm => Coro::new(
                &[
                    (z, vec2(0.02, -0.32), 0.5),
                    (z, vec2(-0.08, 0.0), 0.5),
                    (z, vec2(0.02, 0.33), 0.5),
                ],
                b,
                k * 0.38,
                0.52,
                m,
                false,
            ),
            Mutation::Giant => Coro::new(&[(z, vec2(0.04, 0.0), 1.5)], b, k * 1.15, 0.95, m, false),
            Mutation::Fierce => Coro::new(&[(z, Vec2::ZERO, 1.0)], b, k * 0.85, 1.5, m, false),
            _ => Coro::new(&[(z, Vec2::ZERO, 1.0)], b, k * 0.95, 1.0, m, false),
        }
    }

    /// El que mueve el Corazón: más grande, y por más que le pegues no cae.
    pub fn puppet(z: Zone, b: Vec2, rate: f32) -> Coro {
        Coro::new(&[(z, Vec2::ZERO, PUPPET / BIG)], b, 1e5, rate, Mutation::None, false)
    }

    /// Dos jefes distintos cosidos.
    pub fn fused(z1: Zone, z2: Zone, b: Vec2, k: f32) -> Coro {
        Coro::new(
            &[(z1, vec2(0.0, -0.22), 0.72), (z2, vec2(0.0, 0.24), 0.72)],
            b,
            k * 0.55,
            0.72,
            Mutation::None,
            true,
        )
    }

    /// El fantasma está ausente.
    fn away(&self) -> bool {
        self.mutation == Mutation::Ghost && (self.t % 6.0) > 4.4
    }
}

impl Jefe for Coro {
    fn stage(&mut self, e: f32) {
        for v in self.parts.iter_mut() {
            v.jefe.stage(e);
        }
        if e >= 1.0 {
            self.apart = 0.0;
        }
    }

    fn split(&mut self, k: f32) {
        self.apart = k;
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.b = c.bounds;
        self.t += dt;
        let alone = self.n > 1 && self.parts.len() == 1;
        let rate = c.rate * if alone { 1.25 } else { self.rate };
        let mut i = 0;
        while i < self.parts.len() {
            let v = &mut self.parts[i];
            // la que queda sola se acomoda al centro
            if alone {
                v.off *= (1.0 - dt).max(0.0);
                v.k += (0.9 * BIG - v.k) * (1.0 - (-dt).exp());
            }
            let (o, k) = (v.off * c.bounds, v.k);
            let ctx = Ctx {
                player: (c.player - o) / k,
                bounds: c.bounds / k,
                rate,
            };
            let mut mine = std::mem::take(&mut self.out);
            v.jefe.update(dt, &ctx, &mut mine);
            translate(&mut mine, o, k, out);
            self.out = mine;
            if v.jefe.dead() {
                let mut t = Vec::new();
                v.jefe.targets(&mut t);
                let at = t.first().copied().unwrap_or(ctx.bounds * vec2(0.75, 0.5)) * k + o;
                for j in 0..5 {
                    out.booms
                        .push((at + rand_dir() * gen_range(0.0, 26.0), 6.0 + j as f32, Ramp::Magenta));
                }
                out.shake = 8.0;
                out.gems.push((at, 14));
                self.parts.remove(i);
            } else {
                i += 1;
            }
        }
        if self.away() && gen_range(0.0, 1.0) < dt * 30.0 {
            let mut t = Vec::new();
            self.targets(&mut t);
            if let Some(p) = t.first() {
                out.sparks.push((*p + rand_dir() * 20.0, Ramp::Steel));
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.away() {
            return false;
        }
        let b = self.b;
        for v in self.parts.iter_mut() {
            let (o, k) = (v.off * b, v.k);
            let before = v.jefe.hp().0;
            let mut mine = std::mem::take(&mut self.out);
            let hit = v.jefe.hit((p - o) / k, r / k, dmg, &mut mine);
            translate(&mut mine, o, k, out);
            self.out = mine;
            if hit {
                if self.mutation == Mutation::Volatile {
                    // cada cierto daño, la herida escupe fuego
                    self.bleed += before - v.jefe.hp().0;
                    if self.bleed > self.max * 0.07 {
                        self.bleed = 0.0;
                        let a0 = gen_range(0.0, TAU);
                        for j in 0..9 {
                            out.shots.push(Shot {
                                pos: p,
                                vel: Vec2::from_angle(a0 + j as f32 * TAU / 9.0) * 62.0,
                                kind: ShotKind::Fire,
                            });
                        }
                        out.booms.push((p, 5.0, Ramp::Fire));
                    }
                }
                return true;
            }
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        if self.away() {
            return;
        }
        let b = self.b;
        for h in &self.parts {
            let n = v.len();
            h.jefe.bodies(v);
            for x in v[n..].iter_mut() {
                *x = (x.0 * h.k + h.off * b, x.1 * h.k);
            }
        }
    }

    fn hp(&self) -> (f32, f32) {
        (self.parts.iter().map(|h| h.jefe.hp().0).sum(), self.max)
    }

    fn vital(&self) -> (f32, f32) {
        let s: f32 = self.parts.iter().map(|h| h.jefe.vital().0).sum();
        (s, self.vital)
    }

    fn dead(&self) -> bool {
        self.parts.is_empty()
    }

    fn draw(&self, _t: f32, _shadow: Option<Color>) {}

    fn paint(&self, t: f32, o0: Vec2, k0: f32, big: &Beasts) -> bool {
        // el fantasma se ve a parpadeos cuando no está
        if self.away() && (t * 24.0).fract() > 0.3 {
            return true;
        }
        let b = self.b;
        let mut mid = Vec::new();
        for h in &self.parts {
            let (o, k) = ((h.off * b + self.gap(h.off, b)) * k0 + o0, h.k * k0);
            if !h.jefe.paint(t, o, k, big) {
                let m = Mat4::from_translation(vec3(o.x, o.y, 0.0)) * Mat4::from_scale(vec3(k, k, 1.0));
                unsafe { get_internal_gl().quad_gl.push_model_matrix(m) };
                h.jefe.draw(t, None);
                unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
            }
            let mut v = Vec::new();
            h.jefe.targets(&mut v);
            if let Some(p) = v.first() {
                mid.push(*p * k + o);
            }
        }
        // el cordón que las une
        if let ([a, c], true) = (mid.as_slice(), self.cord && self.apart < 0.02) {
            let side = rot(dir_or(*c - *a, Vec2::Y), PI * 0.5);
            for s in 0..3 {
                let mut prev = *a;
                for n in 1..=10 {
                    let f = n as f32 / 10.0;
                    let w = (f * PI).sin() * 9.0 * (self.t * 3.0 + f * 6.0 + s as f32 * 2.1).sin();
                    let q = a.lerp(*c, f) + side * w;
                    line(prev, q, if s == 0 { 3.0 } else { 1.0 }, pal([27, 28, 29][s]));
                    prev = q;
                }
            }
        }
        true
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        let b = self.b;
        for h in &self.parts {
            let n = v.len();
            h.jefe.lights(t, v);
            for l in v[n..].iter_mut() {
                l.pos = l.pos * h.k + h.off * b;
                l.radius *= h.k;
            }
        }
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        let b = self.b;
        for h in &self.parts {
            let n = v.len();
            h.jefe.targets(v);
            for p in v[n..].iter_mut() {
                *p = *p * h.k + h.off * b;
            }
        }
    }
}

/// Pasa lo que pidió una parte, de su pantalla a la de verdad.
fn translate(from: &mut Out, o: Vec2, k: f32, to: &mut Out) {
    let p = |v: Vec2| v * k + o;
    to.shots.extend(from.shots.drain(..).map(|s| Shot {
        pos: p(s.pos),
        // que el jefe sea más grande no hace sus balas más rápidas
        vel: s.vel * (k / BIG).max(0.85),
        kind: s.kind,
    }));
    to.beams.extend(from.beams.drain(..).map(|mut b| {
        b.a = p(b.a);
        b.b = p(b.b);
        b.vel *= k;
        b
    }));
    to.booms.extend(from.booms.drain(..).map(|(q, s, r)| (p(q), s * k, r)));
    to.sparks.extend(from.sparks.drain(..).map(|(q, r)| (p(q), r)));
    to.meteors
        .extend(from.meteors.drain(..).map(|(q, v, l)| (p(q), v * k, l)));
    to.gems.extend(from.gems.drain(..).map(|(q, n)| (p(q), n)));
    to.lanes.extend(from.lanes.drain(..).map(|(y, h)| (y * k + o.y, h * k)));
    to.shake = to.shake.max(from.shake);
    from.shake = 0.0;
    to.score += from.score;
    from.score = 0;
}

// ───────────────────────────── ayudas ─────────────────────────────

fn aim(from: Vec2, to: Vec2) -> Vec2 {
    dir_or(to - from, Vec2::NEG_X)
}

fn fan(out: &mut Out, pos: Vec2, dir: Vec2, n: usize, spread: f32, speed: f32, kind: ShotKind) {
    let a0 = dir.y.atan2(dir.x);
    for i in 0..n {
        let f = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 - 0.5 };
        out.shots.push(Shot {
            pos,
            vel: Vec2::from_angle(a0 + f * spread) * speed,
            kind,
        });
    }
}

fn ring(out: &mut Out, pos: Vec2, n: usize, speed: f32, a0: f32, kind: ShotKind) {
    for i in 0..n {
        out.shots.push(Shot {
            pos,
            vel: Vec2::from_angle(a0 + i as f32 * TAU / n as f32) * speed,
            kind,
        });
    }
}

/// Color normal, blanco si acaba de recibir un disparo, o el de la sombra.
fn tone(c: Color, hit: f32, shadow: Option<Color>) -> Color {
    match shadow {
        Some(s) => s,
        None if hit > 0.0 => Color::new(
            c.r + (1.0 - c.r) * 0.7,
            c.g + (1.0 - c.g) * 0.7,
            c.b + (1.0 - c.b) * 0.7,
            1.0,
        ),
        None => c,
    }
}

fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    let (a, b) = (a.floor() + 0.5, b.floor() + 0.5);
    draw_line(a.x, a.y, b.x, b.y, w, c);
}

/// Entrada desde la derecha: 0 → 1 en unos segundos.
fn ease(e: f32) -> f32 {
    let e = e.clamp(0.0, 1.0);
    1.0 - (1.0 - e) * (1.0 - e)
}

#[derive(Clone, Copy)]
struct Node {
    off: Vec2,
    r: f32,
    hp: f32,
    max: f32,
    hit: f32,
}

impl Node {
    fn new(off: Vec2, r: f32, hp: f32) -> Node {
        Node {
            off,
            r,
            hp,
            max: hp,
            hit: 0.0,
        }
    }
    fn alive(&self) -> bool {
        self.hp > 0.0
    }
}

// ───────────────────────────── 1. la Excavadora ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Drive {
    Patrol,
    Warn,
    Charge,
    Back,
}

pub struct Excavadora {
    pos: Vec2,
    home: Vec2,
    b: Vec2,
    t: f32,
    enter: f32,
    plates: [Node; 4],
    turrets: [Node; 2],
    drill: Node,
    core: Node,
    drive: Drive,
    dt_mode: f32,
    next_charge: f32,
    fire: [f32; 2],
    spit: f32,
    spiral: f32,
    aim: f32,
    max_total: f32,
    /// Vueltas que lleva el taladro, y qué tan caliente está.
    spin: f32,
    heat: f32,
}

impl Excavadora {
    fn new(b: Vec2, k: f32) -> Excavadora {
        let plate = |x: f32, y: f32| Node::new(vec2(x, y), 8.0, 16.0 * k);
        let mut e = Excavadora {
            pos: vec2(b.x + 80.0, b.y * 0.5),
            home: vec2(b.x * 0.8, b.y * 0.5),
            b,
            t: 0.0,
            enter: 0.0,
            plates: [
                plate(-2.0, -22.0),
                plate(20.0, -22.0),
                plate(-2.0, 22.0),
                plate(20.0, 22.0),
            ],
            turrets: [
                Node::new(vec2(-11.0, -17.0), 5.0, 12.0 * k),
                Node::new(vec2(-11.0, 17.0), 5.0, 12.0 * k),
            ],
            drill: Node::new(vec2(-20.0, 0.0), 12.0, 38.0 * k),
            core: Node::new(vec2(-10.0, 0.0), 9.0, 55.0 * k),
            drive: Drive::Patrol,
            dt_mode: 0.0,
            next_charge: 5.0,
            fire: [1.0, 1.8],
            spit: 3.0,
            spiral: 0.0,
            aim: PI,
            max_total: 0.0,
            spin: 0.0,
            heat: 0.0,
        };
        e.max_total = e.hp().0;
        e
    }

    fn plates_left(&self) -> bool {
        self.plates.iter().any(|p| p.alive())
    }

    /// Pasado un rato de pelea la coraza se afloja: lo que se traga el casco le llega,
    /// rebajado, a la pieza que sigue. Así nadie se queda pegándole a una pared para siempre
    /// porque lo último que le queda anda fuera de su alcance.
    fn rattle(&mut self, p: Vec2, dmg: f32, out: &mut Out) {
        let k = ((self.t - LOOSE_AT) / LOOSE_IN).clamp(0.0, 1.0) * LOOSE;
        if k <= 0.0 {
            return;
        }
        let pos = self.pos;
        let far = |n: &Node| (pos + n.off).distance_squared(p);
        let n = if self.plates_left() {
            self.plates
                .iter_mut()
                .filter(|n| n.alive())
                .min_by(|a, c| far(a).total_cmp(&far(c)))
        } else if self.drill.alive() {
            Some(&mut self.drill)
        } else {
            Some(&mut self.core)
        };
        if let Some(n) = n {
            wound(n, pos, dmg * k, out);
        }
    }
}

/// Segundos de vida del jefe en que su coraza empieza a aflojarse, lo que tarda en aflojarse
/// del todo y cuánto de cada golpe al casco pasa entonces a la pieza que sigue.
const LOOSE_AT: f32 = 60.0;
const LOOSE_IN: f32 = 90.0;
const LOOSE: f32 = 0.35;

/// Le quita vida a una pieza, y si se rompe, que se note.
fn wound(n: &mut Node, pos: Vec2, dmg: f32, out: &mut Out) {
    n.hp -= dmg;
    n.hit = 0.05;
    if n.hp <= 0.0 {
        let at = pos + n.off;
        out.booms.push((at, n.r, Ramp::Fire));
        out.gems.push((at, (n.r * 0.8) as u32));
        out.score += 300;
        out.shake += 2.5;
    }
}

impl Jefe for Excavadora {
    fn stage(&mut self, e: f32) {
        self.enter = e;
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        let b = c.bounds;
        self.b = b;
        self.home = vec2(b.x * 0.8, b.y * 0.5);
        for n in self.plates.iter_mut().chain(self.turrets.iter_mut()) {
            n.hit -= dt;
        }
        self.drill.hit -= dt;
        self.core.hit -= dt;
        let to = c.player - self.pos;
        self.aim = to.y.atan2(to.x);
        let hot = match self.drive {
            Drive::Warn | Drive::Charge => 1.0,
            _ if !self.plates_left() => 0.16,
            _ => 0.0,
        };
        self.heat += (hot - self.heat) * (1.0 - (-3.2 * dt).exp());
        self.spin += dt * (1.1 + 5.0 * self.heat);
        if self.enter < 1.0 {
            self.enter += dt / 2.5;
            self.pos = vec2(b.x + 80.0 + (self.home.x - b.x - 80.0) * ease(self.enter), self.home.y);
            return;
        }
        let patrol_y = self.home.y + b.y * 0.27 * (self.t * 0.6).sin();
        self.dt_mode += dt;
        match self.drive {
            Drive::Patrol => {
                self.pos.x += (self.home.x - self.pos.x) * (1.0 - (-3.0 * dt).exp());
                self.pos.y += (patrol_y - self.pos.y) * (1.0 - (-2.0 * dt).exp());
                if !self.plates_left() {
                    self.next_charge -= dt;
                    if self.next_charge <= 0.0 {
                        self.drive = Drive::Warn;
                        self.dt_mode = 0.0;
                    }
                }
            }
            Drive::Warn => {
                out.lanes.push((self.pos.y, 36.0));
                if self.dt_mode > 1.1 {
                    self.drive = Drive::Charge;
                    self.dt_mode = 0.0;
                    out.shake += 3.0;
                }
            }
            Drive::Charge => {
                let goal = b.x * 0.2;
                self.pos.x += (goal - self.pos.x) * (1.0 - (-7.0 * dt).exp());
                if gen_range(0.0, 1.0) < dt * 14.0 {
                    out.meteors.push((
                        self.pos + vec2(30.0, gen_range(-14.0, 14.0)),
                        vec2(gen_range(-20.0, 20.0), gen_range(-60.0, 60.0)),
                        0,
                    ));
                }
                if self.dt_mode > 0.8 {
                    self.drive = Drive::Back;
                    self.dt_mode = 0.0;
                }
            }
            Drive::Back => {
                self.pos.x += (self.home.x - self.pos.x) * (1.0 - (-2.2 * dt).exp());
                if self.dt_mode > 1.4 {
                    self.drive = Drive::Patrol;
                    self.next_charge = if self.drill.alive() { 6.0 } else { 4.2 } / c.rate;
                }
            }
        }
        // torretas: ráfagas de tres apuntadas
        for (i, tr) in self.turrets.iter().enumerate() {
            if !tr.alive() {
                continue;
            }
            self.fire[i] -= dt;
            if self.fire[i] <= 0.0 {
                self.fire[i] = 1.8 / c.rate;
                let p = self.pos + tr.off;
                fan(out, p, aim(p, c.player), 3, 0.28, 85.0 * c.rate.sqrt(), ShotKind::Dot);
            }
        }
        // el taladro escupe rocas en abanico
        if self.drill.alive() {
            self.spit -= dt;
            if self.spit <= 0.0 && self.drive == Drive::Patrol {
                self.spit = 4.4 / c.rate;
                let tip = self.pos + vec2(-40.0, 0.0);
                fan(out, tip, Vec2::NEG_X, 7, 1.1, 68.0, ShotKind::Rock);
                out.shake += 1.5;
            }
        } else if self.core.alive() {
            // núcleo expuesto: espiral de rocas
            self.spiral -= dt;
            if self.spiral <= 0.0 {
                self.spiral = 0.13 / c.rate;
                let a = self.t * 4.2;
                let p = self.pos + self.core.off;
                out.shots.push(Shot {
                    pos: p,
                    vel: Vec2::from_angle(a) * 66.0,
                    kind: ShotKind::Rock,
                });
                out.shots.push(Shot {
                    pos: p,
                    vel: Vec2::from_angle(a + PI) * 66.0,
                    kind: ShotKind::Rock,
                });
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.enter < 0.3 {
            return false;
        }
        let pos = self.pos;
        let plates_left = self.plates_left();
        let drill_gone = !self.drill.alive();
        let near = |n: &Node| n.alive() && (pos + n.off).distance(p) < n.r + r;
        let mut struck: Option<&mut Node> = None;
        for n in self.turrets.iter_mut().chain(self.plates.iter_mut()) {
            if near(n) {
                struck = Some(n);
                break;
            }
        }
        let mut shielded = false;
        if struck.is_none() && near(&self.drill) {
            if plates_left {
                shielded = true;
            } else {
                struck = Some(&mut self.drill);
            }
        }
        if !shielded {
            if struck.is_none() && drill_gone && near(&self.core) {
                struck = Some(&mut self.core);
            }
            if let Some(n) = struck {
                wound(n, pos, dmg, out);
                out.sparks.push((p, Ramp::Fire));
                return true;
            }
        }
        // casco (y el taladro, mientras le queden placas): se traga las balas
        let l = p - pos;
        let in_hull = l.x > -6.0 - r && l.x < 40.0 + r && l.y.abs() < 16.0 + r;
        let in_drill = self.drill.alive() && l.x > -40.0 && l.x < -6.0 && l.y.abs() < (l.x + 40.0) * 13.0 / 34.0 + r;
        if shielded || in_hull || in_drill {
            out.sparks.push((p, Ramp::Steel));
            self.rattle(p, dmg, out);
            return true;
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        v.push((self.pos + vec2(17.0, 0.0), 16.0));
        if self.drill.alive() {
            v.push((self.pos + vec2(-22.0, 0.0), 9.0));
            v.push((self.pos + vec2(-34.0, 0.0), 4.0));
        }
        for n in self.plates.iter().filter(|n| n.alive()) {
            v.push((self.pos + n.off, n.r * 0.8));
        }
    }

    fn hp(&self) -> (f32, f32) {
        let s: f32 = self
            .plates
            .iter()
            .chain(self.turrets.iter())
            .chain([&self.drill, &self.core])
            .map(|n| n.hp.max(0.0))
            .sum();
        (s, self.max_total.max(s))
    }

    fn dead(&self) -> bool {
        !self.core.alive()
    }

    fn vital(&self) -> (f32, f32) {
        (self.core.hp.max(0.0), self.core.max)
    }

    fn draw(&self, _t: f32, _shadow: Option<Color>) {}

    fn paint(&self, t: f32, o: Vec2, k: f32, big: &Beasts) -> bool {
        self.on_canvas(t, o, k, big);
        true
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        v.push(Light {
            pos: self.pos + vec2(46.0, 0.0),
            z: 14.0,
            radius: 90.0,
            color: vec3(1.0, 0.55, 0.2),
            intensity: 1.2 + 0.3 * (t * 20.0).sin(),
        });
        if !self.drill.alive() && self.core.alive() {
            v.push(Light {
                pos: self.pos + self.core.off,
                z: 18.0,
                radius: 110.0,
                color: vec3(1.0, 0.3, 0.5),
                intensity: 1.6,
            });
        }
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        for n in self.plates.iter().chain(self.turrets.iter()).filter(|n| n.alive()) {
            v.push(self.pos + n.off);
        }
        if self.drill.alive() && !self.plates_left() {
            v.push(self.pos + self.drill.off);
        }
        if !self.drill.alive() {
            v.push(self.pos + self.core.off);
        }
    }
}

// ───────────────────────────── 2. la Medusa ─────────────────────────────

/// Tramo de tentáculo: un árbol. Cada tramo cuelga del anterior y puede abrirse en dos.
struct Tent {
    len: f32,
    off: f32,
    hp: f32,
    hit: f32,
    cd: f32,
    grow: f32,
    kids: Vec<Tent>,
}

fn grow_tent(depth: u32, max_depth: u32, hp: f32) -> Tent {
    let mut t = Tent {
        len: 10.0 - depth as f32 * 0.6,
        off: if depth == 0 { 0.0 } else { gen_range(-0.25, 0.25) },
        hp,
        hit: 0.0,
        cd: gen_range(1.5, 4.0),
        grow: 1.0,
        kids: Vec::new(),
    };
    if depth + 1 < max_depth {
        let n = if depth == 1 && gen_range(0.0, 1.0) < 0.65 { 2 } else { 1 };
        for k in 0..n {
            let mut c = grow_tent(depth + 1, max_depth, hp * 0.85);
            if n == 2 {
                c.off = if k == 0 { -0.5 } else { 0.5 };
            }
            t.kids.push(c);
        }
    }
    t
}

impl Tent {
    fn sum(&self) -> f32 {
        self.hp.max(0.0) + self.kids.iter().map(Tent::sum).sum::<f32>()
    }

    fn seg(&self, start: Vec2, pang: f32, time: f32, depth: u32, phase: f32) -> (f32, Vec2) {
        let sway = 0.38 * (time * 1.9 - depth as f32 * 0.8 + phase).sin() * (0.4 + depth as f32 * 0.22);
        let a = pang + self.off + sway;
        (a, start + Vec2::from_angle(a) * self.len * self.grow)
    }

    fn walk(
        &self,
        start: Vec2,
        pang: f32,
        time: f32,
        depth: u32,
        phase: f32,
        f: &mut dyn FnMut(&Tent, Vec2, Vec2, u32),
    ) {
        let (a, end) = self.seg(start, pang, time, depth, phase);
        f(self, start, end, depth);
        for k in &self.kids {
            k.walk(end, a, time, depth + 1, phase, f);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, start: Vec2, pang: f32, time: f32, depth: u32, phase: f32, dt: f32, c: &Ctx, out: &mut Out) {
        let (a, end) = self.seg(start, pang, time, depth, phase);
        self.hit -= dt;
        self.grow = (self.grow + dt * 0.7).min(1.0);
        if self.kids.is_empty() && self.grow >= 1.0 {
            self.cd -= dt;
            if self.cd <= 0.0 {
                self.cd = gen_range(2.6, 4.2) / c.rate;
                out.shots.push(Shot {
                    pos: end,
                    vel: aim(end, c.player) * 58.0,
                    kind: ShotKind::Orb,
                });
            }
        }
        for k in self.kids.iter_mut() {
            k.update(end, a, time, depth + 1, phase, dt, c, out);
        }
    }

    /// Some(true): este tramo murió (quien lo sostiene lo quita con todo lo que cuelga).
    #[allow(clippy::too_many_arguments)]
    fn hit(
        &mut self,
        start: Vec2,
        pang: f32,
        time: f32,
        depth: u32,
        phase: f32,
        p: Vec2,
        r: f32,
        dmg: f32,
        out: &mut Out,
    ) -> Option<bool> {
        let (a, end) = self.seg(start, pang, time, depth, phase);
        let mut i = 0;
        while i < self.kids.len() {
            match self.kids[i].hit(end, a, time, depth + 1, phase, p, r, dmg, out) {
                Some(true) => {
                    let dead = self.kids.remove(i);
                    dead.burst(end, a, time, depth + 1, phase, out);
                    return Some(false);
                }
                Some(false) => return Some(false),
                None => i += 1,
            }
        }
        let mid = (start + end) * 0.5;
        if mid.distance(p) < 3.5 + r || end.distance(p) < 3.0 + r {
            self.hp -= dmg;
            self.hit = 0.05;
            out.sparks.push((p, Ramp::Magenta));
            return Some(self.hp <= 0.0);
        }
        None
    }

    /// Un tramo cortado estalla con todo lo que colgaba de él.
    fn burst(&self, start: Vec2, pang: f32, time: f32, depth: u32, phase: f32, out: &mut Out) {
        self.walk(start, pang, time, depth, phase, &mut |_, s, e, _| {
            let m = (s + e) * 0.5;
            out.booms.push((m, 3.0, Ramp::Magenta));
            out.gems.push((m, 1));
            out.score += 60;
        });
    }
}

pub struct Medusa {
    pos: Vec2,
    base: Vec2,
    t: f32,
    enter: f32,
    bell: Node,
    roots: Vec<(f32, Tent)>,
    regrown: bool,
    k: f32,
    ring_t: f32,
    spiral_t: f32,
    max_total: f32,
    /// Hacia dónde mira su ojo.
    look: f32,
}

const ROOT_ANGLES: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];

impl Medusa {
    fn new(b: Vec2, k: f32) -> Medusa {
        let mut m = Medusa {
            pos: vec2(b.x + 60.0, b.y * 0.5),
            base: vec2(b.x * 0.76, b.y * 0.5),
            t: 0.0,
            enter: 0.0,
            bell: Node::new(Vec2::ZERO, 18.0, 70.0 * k),
            roots: Vec::new(),
            regrown: false,
            k,
            ring_t: 3.0,
            spiral_t: 0.0,
            max_total: 0.0,
            look: PI,
        };
        m.grow_roots(5, 1.0);
        m.max_total = m.hp().0 * 1.6;
        m
    }

    fn grow_roots(&mut self, depth: u32, grow: f32) {
        self.roots = ROOT_ANGLES
            .iter()
            .map(|a| {
                let mut t = grow_tent(0, depth, 5.0 * self.k);
                set_grow(&mut t, grow);
                (PI + a, t)
            })
            .collect();
    }

    fn root_start(&self, a: f32) -> Vec2 {
        self.pos + Vec2::from_angle(a) * 15.0
    }
}

fn set_grow(t: &mut Tent, g: f32) {
    t.grow = g;
    for k in t.kids.iter_mut() {
        set_grow(k, g);
    }
}

impl Jefe for Medusa {
    fn stage(&mut self, e: f32) {
        self.enter = e;
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        self.bell.hit -= dt;
        let b = c.bounds;
        self.base = vec2(b.x * 0.76, b.y * 0.5);
        self.look = angle_lerp(self.look, aim(self.pos, c.player).to_angle(), 1.0 - (-4.0 * dt).exp());
        let goal = self.base + vec2(6.0 * (self.t * 0.9).sin(), b.y * 0.22 * (self.t * 0.55).sin());
        if self.enter < 1.0 {
            self.enter += dt / 2.8;
            self.pos = vec2(b.x + 60.0 + (goal.x - b.x - 60.0) * ease(self.enter), goal.y);
        } else {
            self.pos += (goal - self.pos) * (1.0 - (-2.0 * dt).exp());
        }
        let t = self.t;
        let starts: Vec<Vec2> = self.roots.iter().map(|(a, _)| self.root_start(*a)).collect();
        let attacking = self.enter >= 1.0;
        for (i, (a, tent)) in self.roots.iter_mut().enumerate() {
            if attacking {
                tent.update(starts[i], *a, t, 0, i as f32 * 1.3, dt, c, out);
            }
        }
        if !attacking {
            return;
        }
        let frac = self.bell.hp / self.bell.max;
        // latido: anillo de orbes
        self.ring_t -= dt;
        if self.ring_t <= 0.0 {
            let (n, every) = if frac < 0.6 { (14, 2.2) } else { (10, 3.0) };
            self.ring_t = every / c.rate;
            ring(out, self.pos, n, 44.0, self.t, ShotKind::Orb);
        }
        // furia: espiral de tres brazos
        if frac < 0.35 {
            self.spiral_t -= dt;
            if self.spiral_t <= 0.0 {
                self.spiral_t = 0.16 / c.rate;
                for k in 0..3 {
                    let a = self.t * 1.7 + k as f32 * TAU / 3.0;
                    out.shots.push(Shot {
                        pos: self.pos,
                        vel: Vec2::from_angle(a) * 55.0,
                        kind: ShotKind::Dot,
                    });
                }
            }
        }
        // si se queda casi sin brazos, le vuelven a crecer (una sola vez)
        if !self.regrown && frac < 0.5 && self.roots.len() < 3 {
            self.regrown = true;
            self.grow_roots(4, 0.0);
            out.shake += 2.0;
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.enter < 0.3 {
            return false;
        }
        let t = self.t;
        let mut i = 0;
        while i < self.roots.len() {
            let start = self.root_start(self.roots[i].0);
            let a = self.roots[i].0;
            match self.roots[i].1.hit(start, a, t, 0, i as f32 * 1.3, p, r, dmg, out) {
                Some(true) => {
                    let (a, dead) = self.roots.remove(i);
                    dead.burst(start, a, t, 0, i as f32 * 1.3, out);
                    out.shake += 1.5;
                    return true;
                }
                Some(false) => return true,
                None => i += 1,
            }
        }
        if self.pos.distance(p) < self.bell.r + r {
            let armored = !self.roots.is_empty();
            self.bell.hp -= if armored { dmg * 0.3 } else { dmg };
            self.bell.hit = 0.05;
            out.sparks.push((p, if armored { Ramp::Steel } else { Ramp::Magenta }));
            if self.bell.hp <= 0.0 {
                out.booms.push((self.pos, 16.0, Ramp::Magenta));
                out.gems.push((self.pos, 20));
                out.score += 2000;
            }
            return true;
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        v.push((self.pos, 12.0));
        for (i, (a, tent)) in self.roots.iter().enumerate() {
            tent.walk(
                self.root_start(*a),
                *a,
                self.t,
                0,
                i as f32 * 1.3,
                &mut |tn, _, e, _| {
                    if tn.grow > 0.6 {
                        v.push((e, 2.5));
                    }
                },
            );
        }
    }

    fn hp(&self) -> (f32, f32) {
        let s = self.bell.hp.max(0.0) + self.roots.iter().map(|(_, t)| t.sum()).sum::<f32>();
        (s, self.max_total.max(s))
    }

    fn dead(&self) -> bool {
        self.bell.hp <= 0.0
    }

    fn vital(&self) -> (f32, f32) {
        (self.bell.hp.max(0.0), self.bell.max)
    }

    fn draw(&self, _t: f32, _shadow: Option<Color>) {}

    fn paint(&self, t: f32, o: Vec2, k: f32, big: &Beasts) -> bool {
        self.on_canvas(t, o, k, big);
        true
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        v.push(Light {
            pos: self.pos,
            z: 22.0,
            radius: 130.0,
            color: vec3(1.0, 0.35, 0.8),
            intensity: 1.3 + 0.4 * (t * 3.0).sin(),
        });
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        for (i, (a, tent)) in self.roots.iter().enumerate() {
            tent.walk(
                self.root_start(*a),
                *a,
                self.t,
                0,
                i as f32 * 1.3,
                &mut |tn, _, e, _| {
                    if tn.kids.is_empty() {
                        v.push(e);
                    }
                },
            );
        }
        if self.roots.is_empty() {
            v.push(self.pos);
        }
    }
}

// ───────────────────────────── 3. el Núcleo ─────────────────────────────

struct Ring {
    r: f32,
    rot: f32,
    w: f32,
    segs: Vec<f32>,
    hit: Vec<f32>,
    max: f32,
}

impl Ring {
    fn new(r: f32, n: usize, w: f32, hp: f32) -> Ring {
        let mut segs = vec![hp; n];
        // dos huecos para empezar
        for _ in 0..2 {
            let i = gen_range(0, n);
            segs[i] = 0.0;
        }
        Ring {
            r,
            rot: gen_range(0.0, TAU),
            w,
            segs,
            hit: vec![0.0; n],
            max: hp,
        }
    }
    fn n(&self) -> usize {
        self.segs.len()
    }
    fn arc(&self) -> f32 {
        TAU / self.n() as f32
    }
    fn alive_frac(&self) -> f32 {
        self.segs.iter().filter(|h| **h > 0.0).count() as f32 / self.n() as f32
    }
}

pub struct Nucleo {
    pos: Vec2,
    t: f32,
    enter: f32,
    core: Node,
    rings: Vec<Ring>,
    spiral_t: f32,
    burst_t: f32,
    emit_t: f32,
    sweep: f32,
    look: Vec2,
    max_total: f32,
}

impl Nucleo {
    fn new(b: Vec2, k: f32) -> Nucleo {
        let mut n = Nucleo {
            pos: vec2(b.x + 70.0, b.y * 0.5),
            t: 0.0,
            enter: 0.0,
            core: Node::new(Vec2::ZERO, 10.0, 70.0 * k),
            rings: vec![
                Ring::new(22.0, 10, 0.75, 7.0 * k),
                Ring::new(33.0, 14, -0.5, 9.0 * k),
                Ring::new(44.0, 18, 0.32, 11.0 * k),
            ],
            spiral_t: 0.0,
            burst_t: 2.0,
            emit_t: 1.5,
            sweep: 0.0,
            look: Vec2::NEG_X,
            max_total: 0.0,
        };
        n.max_total = n.hp().0;
        n
    }
}

impl Jefe for Nucleo {
    fn stage(&mut self, e: f32) {
        self.enter = e;
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        let b = c.bounds;
        let goal = vec2(b.x * 0.74, b.y * 0.5 + b.y * 0.16 * (self.t * 0.5).sin());
        if self.enter < 1.0 {
            self.enter += dt / 2.5;
            self.pos = vec2(b.x + 70.0 + (goal.x - b.x - 70.0) * ease(self.enter), goal.y);
        } else {
            self.pos += (goal - self.pos) * (1.0 - (-2.0 * dt).exp());
        }
        self.core.hit -= dt;
        self.look = aim(self.pos, c.player);
        for rg in self.rings.iter_mut() {
            let lost = 1.0 - rg.alive_frac();
            rg.rot += rg.w * (1.0 + 1.3 * lost) * dt;
            for h in rg.hit.iter_mut() {
                *h -= dt;
            }
        }
        if self.enter < 1.0 {
            return;
        }
        let frac = self.core.hp / self.core.max;
        // espiral doble desde el ojo
        self.spiral_t -= dt;
        if self.spiral_t <= 0.0 {
            self.spiral_t = 0.17 / c.rate;
            let a = self.t * 2.1;
            for k in 0..2 {
                out.shots.push(Shot {
                    pos: self.pos,
                    vel: Vec2::from_angle(a + k as f32 * PI) * 60.0,
                    kind: ShotKind::Dot,
                });
            }
        }
        if frac < 0.75 {
            self.burst_t -= dt;
            if self.burst_t <= 0.0 {
                self.burst_t = 2.4 / c.rate;
                fan(out, self.pos, self.look, 5, 0.6, 80.0, ShotKind::Needle);
            }
        }
        // los anillos disparan desde sus piezas
        self.emit_t -= dt;
        if self.emit_t <= 0.0 {
            self.emit_t = 1.4 / c.rate;
            if let Some(rg) = self.rings.iter().rev().find(|rg| rg.alive_frac() > 0.0) {
                let alive: Vec<usize> = (0..rg.n()).filter(|i| rg.segs[*i] > 0.0).collect();
                let i = alive[gen_range(0, alive.len())];
                let a = rg.rot + (i as f32 + 0.5) * rg.arc();
                let q = self.pos + Vec2::from_angle(a) * rg.r;
                out.shots.push(Shot {
                    pos: q,
                    vel: aim(q, c.player) * 75.0,
                    kind: ShotKind::Needle,
                });
            }
        }
        // con poca vida: dos haces que barren
        if frac < 0.4 {
            self.sweep += dt;
            let cycle = self.sweep % 7.0;
            let a = self.t * 0.45;
            if cycle < 5.0 {
                let warning = cycle < 1.2;
                for k in 0..2 {
                    let d = Vec2::from_angle(a + k as f32 * PI);
                    out.beams.push(Beam::now(
                        self.pos + d * 10.0,
                        self.pos + d * 900.0,
                        if warning { 1.0 } else { 3.0 },
                        Ramp::Magenta,
                        warning,
                    ));
                }
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        if self.enter < 0.3 {
            return false;
        }
        let d = p - self.pos;
        let dist = d.length();
        let a = d.y.atan2(d.x);
        if dist < self.core.r + r {
            self.core.hp -= dmg;
            self.core.hit = 0.05;
            out.sparks.push((p, Ramp::Magenta));
            if self.core.hp <= 0.0 {
                out.booms.push((self.pos, 18.0, Ramp::Magenta));
                out.gems.push((self.pos, 20));
                out.score += 2000;
            }
            return true;
        }
        for rg in self.rings.iter_mut() {
            if (dist - rg.r).abs() < 3.5 + r {
                let i = (((a - rg.rot).rem_euclid(TAU)) / rg.arc()) as usize % rg.n();
                if rg.segs[i] > 0.0 {
                    rg.segs[i] -= dmg;
                    rg.hit[i] = 0.05;
                    out.sparks.push((p, Ramp::Cyan));
                    if rg.segs[i] <= 0.0 {
                        let ca = rg.rot + (i as f32 + 0.5) * rg.arc();
                        let q = self.pos + Vec2::from_angle(ca) * rg.r;
                        out.booms.push((q, 4.0, Ramp::Cyan));
                        out.gems.push((q, 2));
                        out.score += 120;
                    }
                    return true;
                }
            }
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        v.push((self.pos, 9.0));
        for rg in &self.rings {
            for i in 0..rg.n() {
                if rg.segs[i] > 0.0 {
                    let a = rg.rot + (i as f32 + 0.5) * rg.arc();
                    v.push((self.pos + Vec2::from_angle(a) * rg.r, 3.0));
                }
            }
        }
    }

    fn hp(&self) -> (f32, f32) {
        let s = self.core.hp.max(0.0)
            + self
                .rings
                .iter()
                .map(|rg| rg.segs.iter().map(|h| h.max(0.0)).sum::<f32>())
                .sum::<f32>();
        (s, self.max_total.max(s))
    }

    fn dead(&self) -> bool {
        self.core.hp <= 0.0
    }

    fn vital(&self) -> (f32, f32) {
        (self.core.hp.max(0.0), self.core.max)
    }

    fn draw(&self, _t: f32, _shadow: Option<Color>) {}

    fn paint(&self, t: f32, o: Vec2, k: f32, big: &Beasts) -> bool {
        self.on_canvas(t, o, k, big);
        true
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        let red = self.core.hp / self.core.max < 0.4;
        v.push(Light {
            pos: self.pos,
            z: 20.0,
            radius: 140.0,
            color: if red {
                vec3(1.0, 0.25, 0.35)
            } else {
                vec3(0.3, 0.85, 1.0)
            },
            intensity: 1.3 + 0.3 * (t * 4.0).sin(),
        });
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        v.push(self.pos);
        if let Some(rg) = self.rings.iter().rev().find(|rg| rg.alive_frac() > 0.0) {
            for i in 0..rg.n() {
                if rg.segs[i] > 0.0 {
                    v.push(self.pos + Vec2::from_angle(rg.rot + (i as f32 + 0.5) * rg.arc()) * rg.r);
                }
            }
        }
    }
}

// ───────────────────────────── 4. el Prisma ─────────────────────────────

const PRISM_R: [f32; 4] = [7.0, 11.0, 16.0, 24.0];
const PRISM_HP: [f32; 4] = [6.0, 14.0, 30.0, 60.0];

struct Prism {
    pos: Vec2,
    vel: Vec2,
    level: usize,
    hp: f32,
    ang: f32,
    spin: f32,
    cd: f32,
    hit: f32,
}

pub struct Prisma {
    list: Vec<Prism>,
    t: f32,
    k: f32,
    enter: f32,
    max_total: f32,
    b: Vec2,
}

/// Vida de un prisma más la de todos los que van a salir de él (recursivo).
fn prism_tree(level: usize, k: f32) -> f32 {
    PRISM_HP[level] * k
        + if level == 0 {
            0.0
        } else {
            2.0 * prism_tree(level - 1, k)
        }
}

impl Prisma {
    fn new(b: Vec2, k: f32) -> Prisma {
        Prisma {
            list: vec![Prism {
                pos: vec2(b.x + 50.0, b.y * 0.5),
                vel: vec2(-40.0, 0.0),
                level: 3,
                hp: PRISM_HP[3] * k,
                ang: 0.0,
                spin: 0.6,
                cd: 3.0,
                hit: 0.0,
            }],
            t: 0.0,
            k,
            enter: 0.0,
            max_total: prism_tree(3, k),
            b,
        }
    }
}

impl Jefe for Prisma {
    fn stage(&mut self, e: f32) {
        self.enter = e;
        if e < 1.0 {
            for p in self.list.iter_mut() {
                p.pos = self.b * vec2(0.74, 0.5);
            }
        }
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        self.enter += dt / 2.0;
        let b = c.bounds;
        for pr in self.list.iter_mut() {
            let r = PRISM_R[pr.level];
            pr.hit -= dt;
            pr.ang += pr.spin * dt;
            if pr.level == 0 {
                let want = aim(pr.pos, c.player) * 34.0;
                pr.vel += (want - pr.vel) * (1.0 - (-1.5 * dt).exp());
            } else {
                let (x0, x1) = (b.x * 0.45, b.x - r - 6.0);
                if self.enter < 1.0 && pr.pos.x > b.x * 0.72 {
                    pr.vel.x = -40.0;
                } else if pr.vel.length() < 10.0 {
                    pr.vel = Vec2::from_angle(gen_range(0.0, TAU)) * 22.0;
                }
                if pr.pos.x < x0 {
                    pr.vel.x = pr.vel.x.abs();
                }
                if pr.pos.x > x1 && self.enter >= 1.0 {
                    pr.vel.x = -pr.vel.x.abs();
                }
                if pr.pos.y < r + 16.0 {
                    pr.vel.y = pr.vel.y.abs();
                }
                if pr.pos.y > b.y - r - 6.0 {
                    pr.vel.y = -pr.vel.y.abs();
                }
                pr.vel *= (1.0 - dt * 0.2).max(0.0);
                if pr.vel.length() < 14.0 {
                    pr.vel = dir_or(pr.vel, vec2(0.0, 1.0)) * 18.0;
                }
            }
            pr.pos += pr.vel * dt;
            if self.enter < 1.0 {
                continue;
            }
            pr.cd -= dt;
            if pr.cd > 0.0 {
                continue;
            }
            let d = aim(pr.pos, c.player);
            match pr.level {
                3 => {
                    pr.cd = 3.2 / c.rate;
                    for k in [-0.35f32, 0.0, 0.35] {
                        out.beams
                            .push(Beam::aimed(pr.pos, rot(d, k), 0.95, 0.35, 3.0, Ramp::Cyan));
                    }
                }
                2 => {
                    pr.cd = 3.4 / c.rate;
                    out.beams.push(Beam::aimed(pr.pos, d, 0.9, 0.3, 2.0, Ramp::Cyan));
                    ring(out, pr.pos, 6, 55.0, pr.ang, ShotKind::Needle);
                }
                1 => {
                    pr.cd = 2.0 / c.rate;
                    fan(out, pr.pos, d, 3, 0.25, 85.0, ShotKind::Needle);
                }
                _ => {
                    pr.cd = 2.6 / c.rate;
                    fan(out, pr.pos, d, 1, 0.0, 75.0, ShotKind::Dot);
                }
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        let k = self.k;
        for i in 0..self.list.len() {
            let pr = &mut self.list[i];
            if pr.pos.distance(p) >= PRISM_R[pr.level] + r {
                continue;
            }
            pr.hp -= dmg;
            pr.hit = 0.05;
            out.sparks.push((p, Ramp::Cyan));
            if pr.hp <= 0.0 {
                let dead = self.list.swap_remove(i);
                out.booms.push((dead.pos, PRISM_R[dead.level] * 0.7, Ramp::Cyan));
                out.gems.push((dead.pos, 2 + dead.level as u32 * 2));
                out.score += 150 * (dead.level as u64 + 1);
                out.shake += 1.0 + dead.level as f32;
                if dead.level > 0 {
                    let perp = rot(dir_or(dead.vel, Vec2::X), PI * 0.5);
                    for s in [-1.0f32, 1.0] {
                        let lv = dead.level - 1;
                        self.list.push(Prism {
                            pos: dead.pos + perp * s * PRISM_R[dead.level] * 0.6,
                            vel: perp * s * 70.0 + vec2(-10.0, 0.0),
                            level: lv,
                            hp: PRISM_HP[lv] * k,
                            ang: dead.ang,
                            spin: dead.spin * -1.4,
                            cd: gen_range(1.2, 2.2),
                            hit: 0.0,
                        });
                    }
                }
            }
            return true;
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        for pr in &self.list {
            v.push((pr.pos, PRISM_R[pr.level] * 0.75));
        }
    }

    fn hp(&self) -> (f32, f32) {
        let s: f32 = self
            .list
            .iter()
            .map(|pr| {
                pr.hp.max(0.0)
                    + if pr.level > 0 {
                        2.0 * prism_tree(pr.level - 1, self.k)
                    } else {
                        0.0
                    }
            })
            .sum();
        (s, self.max_total)
    }

    fn dead(&self) -> bool {
        self.list.is_empty()
    }

    fn draw(&self, t: f32, shadow: Option<Color>) {
        let o = if shadow.is_some() { vec2(3.0, 6.0) } else { Vec2::ZERO };
        for pr in &self.list {
            let n = 3 + pr.level;
            let r = PRISM_R[pr.level];
            let c = pr.pos + o;
            let pts: Vec<Vec2> = (0..n)
                .map(|i| c + Vec2::from_angle(pr.ang + i as f32 * TAU / n as f32) * r)
                .collect();
            let outline: Vec<Vec2> = (0..n)
                .map(|i| c + Vec2::from_angle(pr.ang + i as f32 * TAU / n as f32) * (r + 1.0))
                .collect();
            for i in 0..n {
                draw_triangle(c, outline[i], outline[(i + 1) % n], tone(pal(25), 0.0, shadow));
            }
            for i in 0..n {
                let base = [pal(18), pal(17), pal(19), pal(16)][i % 4];
                draw_triangle(c, pts[i], pts[(i + 1) % n], tone(base, pr.hit, shadow));
            }
            if shadow.is_none() && pr.hit <= 0.0 {
                for q in &pts {
                    line(c, *q, 1.0, pal(16));
                }
                let g = if (t * 3.0 + pr.level as f32).fract() < 0.5 {
                    pal(19)
                } else {
                    pal(18)
                };
                draw_rectangle(c.x.floor() - 1.0, c.y.floor() - 1.0, 3.0, 3.0, g);
            }
        }
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        for pr in self.list.iter().filter(|pr| pr.level >= 1) {
            v.push(Light {
                pos: pr.pos,
                z: 20.0,
                radius: 50.0 + PRISM_R[pr.level] * 3.0,
                color: vec3(0.45, 0.9, 1.0),
                intensity: 1.0 + 0.3 * (t * 5.0 + pr.ang).sin(),
            });
        }
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.list.iter().map(|pr| pr.pos));
    }
}

// ───────────────────────────── 5. el Leviatán ─────────────────────────────

struct Seg {
    pos: Vec2,
    hp: f32,
    max: f32,
    hit: f32,
    cd: f32,
}

struct Serpent {
    segs: Vec<Seg>,
    t: f32,
    amp: Vec2,
    freq: Vec2,
    phase: f32,
    breath: f32,
    ember: bool,
    dir: Vec2,
}

const SPACING: f32 = 7.5;

impl Serpent {
    fn radius(&self, i: usize) -> f32 {
        if self.ember {
            4.0
        } else if i == 0 {
            8.0
        } else {
            6.0 - 2.0 * i as f32 / self.segs.len().max(1) as f32
        }
    }
}

pub struct Leviatan {
    snakes: Vec<Serpent>,
    t: f32,
    max_total: f32,
    b: Vec2,
}

impl Leviatan {
    fn new(b: Vec2, k: f32) -> Leviatan {
        let n = 18;
        let segs = (0..n)
            .map(|i| {
                let hp = if i == 0 { 24.0 * k } else { 8.0 * k };
                Seg {
                    pos: vec2(b.x + 20.0 + i as f32 * SPACING, b.y * 0.5),
                    hp,
                    max: hp,
                    hit: 0.0,
                    cd: gen_range(2.0, 6.0),
                }
            })
            .collect::<Vec<_>>();
        let max_total = segs.iter().map(|s| s.hp).sum();
        Leviatan {
            snakes: vec![Serpent {
                segs,
                t: 0.0,
                amp: vec2(0.3, 0.34),
                freq: vec2(0.5, 0.83),
                phase: 0.0,
                breath: 3.0,
                ember: false,
                dir: Vec2::NEG_X,
            }],
            t: 0.0,
            max_total,
            b,
        }
    }
}

impl Jefe for Leviatan {
    fn stage(&mut self, e: f32) {
        if e < 1.0 && self.t == 0.0 {
            // ya enroscado en su lado, como si llevara rato ahí
            for sn in self.snakes.iter_mut() {
                for (i, s) in sn.segs.iter_mut().enumerate() {
                    let u = i as f32 * 0.42;
                    s.pos = self.b * vec2(0.72, 0.5) + Vec2::from_angle(PI + u) * (20.0 + 1.1 * i as f32);
                    s.cd += 2.5;
                }
                sn.breath += 1.5;
            }
        }
    }

    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        let b = c.bounds;
        for sn in self.snakes.iter_mut() {
            sn.t += dt;
            if sn.segs.is_empty() {
                continue;
            }
            let head = sn.segs[0].pos;
            let goal = if sn.ember {
                c.player
            } else {
                vec2(
                    b.x * 0.6 + b.x * sn.amp.x * (sn.t * sn.freq.x + sn.phase).sin(),
                    b.y * 0.5 + b.y * sn.amp.y * (sn.t * sn.freq.y + sn.phase * 0.7).sin(),
                )
            };
            let speed = if sn.ember { 52.0 } else { 78.0 * c.rate.sqrt() };
            let want = dir_or(goal - head, sn.dir);
            sn.dir = dir_or(sn.dir + (want - sn.dir) * (1.0 - (-3.0 * dt).exp()), want);
            let step = sn.dir * speed * dt;
            sn.segs[0].pos += step;
            for i in 1..sn.segs.len() {
                let prev = sn.segs[i - 1].pos;
                let d = dir_or(sn.segs[i].pos - prev, -sn.dir);
                sn.segs[i].pos = prev + d * SPACING;
            }
            for s in sn.segs.iter_mut() {
                s.hit -= dt;
            }
            // cada segmento dispara de vez en cuando
            let on_screen = |p: Vec2| p.x > 4.0 && p.x < b.x - 4.0 && p.y > 4.0 && p.y < b.y - 4.0;
            for i in 1..sn.segs.len() {
                let s = &mut sn.segs[i];
                s.cd -= dt;
                if s.cd <= 0.0 {
                    s.cd = gen_range(3.5, 6.5) / c.rate;
                    if on_screen(s.pos) {
                        out.shots.push(Shot {
                            pos: s.pos,
                            vel: aim(s.pos, c.player) * 70.0,
                            kind: ShotKind::Dot,
                        });
                    }
                }
            }
            if !sn.ember {
                sn.breath -= dt;
                if sn.breath <= 0.0 {
                    sn.breath = 2.6 / c.rate;
                    let h = sn.segs[0].pos;
                    if on_screen(h) {
                        fan(out, h + sn.dir * 6.0, aim(h, c.player), 5, 0.55, 80.0, ShotKind::Fire);
                    }
                }
            }
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, out: &mut Out) -> bool {
        for si in 0..self.snakes.len() {
            let hit_at = {
                let sn = &self.snakes[si];
                (0..sn.segs.len()).find(|&i| sn.segs[i].pos.distance(p) < sn.radius(i) + r)
            };
            let Some(i) = hit_at else { continue };
            let sn = &mut self.snakes[si];
            let mult = if i == 0 && !sn.ember { 0.6 } else { 1.0 };
            sn.segs[i].hp -= dmg * mult;
            sn.segs[i].hit = 0.05;
            out.sparks.push((p, Ramp::Fire));
            if sn.segs[i].hp > 0.0 {
                return true;
            }
            let at = sn.segs[i].pos;
            out.booms.push((at, 5.0, Ramp::Fire));
            out.gems.push((at, 2));
            out.score += if i == 0 { 500 } else { 100 };
            out.shake += 1.5;
            // la cola se separa y se vuelve otra serpiente con cabeza propia
            let tail = sn.segs.split_off(i + 1);
            sn.segs.truncate(i);
            if sn.segs.len() <= 2 {
                sn.ember = true;
            }
            if !tail.is_empty() {
                let ember = tail.len() <= 2;
                let dir = dir_or(tail[0].pos - at, Vec2::X);
                self.snakes.push(Serpent {
                    segs: tail,
                    t: gen_range(0.0, 10.0),
                    amp: vec2(gen_range(0.18, 0.32), gen_range(0.25, 0.38)),
                    freq: vec2(gen_range(0.45, 0.8), gen_range(0.7, 1.1)),
                    phase: gen_range(0.0, TAU),
                    breath: 1.5,
                    ember,
                    dir,
                });
            }
            self.snakes.retain(|s| !s.segs.is_empty());
            return true;
        }
        false
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        for sn in &self.snakes {
            for (i, s) in sn.segs.iter().enumerate() {
                v.push((s.pos, sn.radius(i) * 0.8));
            }
        }
    }

    fn hp(&self) -> (f32, f32) {
        let s = self
            .snakes
            .iter()
            .map(|sn| sn.segs.iter().map(|s| s.hp.max(0.0)).sum::<f32>())
            .sum::<f32>();
        (s, self.max_total)
    }

    fn dead(&self) -> bool {
        self.snakes.is_empty()
    }

    fn draw(&self, _t: f32, _shadow: Option<Color>) {}

    fn paint(&self, t: f32, o: Vec2, k: f32, big: &Beasts) -> bool {
        self.on_canvas(t, o, k, big);
        true
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        for sn in self.snakes.iter().filter(|s| !s.segs.is_empty()) {
            v.push(Light {
                pos: sn.segs[0].pos,
                z: 16.0,
                radius: if sn.ember { 50.0 } else { 110.0 },
                color: vec3(1.0, 0.5, 0.15),
                intensity: 1.2 + 0.3 * (t * 6.0).sin(),
            });
        }
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        for sn in &self.snakes {
            v.extend(sn.segs.iter().map(|s| s.pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dispara desde la izquierda a cada altura y dice en cuáles le quita vida a `j`.
    fn bands(j: &mut dyn Jefe, b: Vec2) -> Vec<(f32, f32)> {
        let mut out = Out::default();
        let mut hurt: Vec<f32> = Vec::new();
        let mut y = 0.0;
        while y < b.y {
            let mut any = false;
            for phase in 0..6 {
                let mut x = 60.0 + phase as f32 * 0.95;
                let before = j.hp().0;
                while x < b.x + 20.0 {
                    // (con daño diminuto: solo se quiere saber si llega)
                    if j.hit(vec2(x, y), 1.0, 0.0001, &mut out) {
                        break;
                    }
                    x += 340.0 / 60.0;
                }
                any |= j.hp().0 < before;
            }
            if any {
                hurt.push(y);
            }
            y += 0.5;
        }
        // en franjas
        let mut v: Vec<(f32, f32)> = Vec::new();
        for y in hurt {
            match v.last_mut() {
                Some(l) if y - l.1 < 0.75 => l.1 = y,
                _ => v.push((y, y)),
            }
        }
        v
    }

    /// A la Excavadora se le puede pegar aunque solo le queden las placas de un lado.
    #[test]
    fn a_la_excavadora_siempre_se_le_puede_pegar() {
        let b = vec2(640.0, 296.0);
        let c = Ctx {
            player: vec2(100.0, 150.0),
            bounds: b,
            rate: 1.0,
        };
        for m in [Mutation::None, Mutation::Double, Mutation::Swarm] {
            let mut j = Coro::mutant(Zone::Rust, m, b, 1.0);
            j.stage(1.0);
            let mut out = Out::default();
            for _ in 0..200 {
                j.update(1.0 / 60.0, &c, &mut out);
            }
            let whole = bands(&mut j, b);
            let mut t = Vec::new();
            j.targets(&mut t);
            println!("{m:?} entera: franjas {whole:?} blancos {t:?}");
            assert!(!whole.is_empty(), "{m:?}");
        }
    }

    /// Una bala de frente, de izquierda a derecha, a la altura `y`.
    fn shoot(j: &mut dyn Jefe, b: Vec2, y: f32, dmg: f32) {
        let mut out = Out::default();
        let mut x = 60.0;
        while x < b.x + 20.0 {
            if j.hit(vec2(x, y), 1.0, dmg, &mut out) {
                return;
            }
            x += 340.0 / 60.0;
        }
    }

    /// Pegándole solo al casco, al principio no pasa nada; pero la pelea no dura para siempre.
    #[test]
    fn el_casco_de_la_excavadora_termina_por_ceder() {
        let b = vec2(640.0, 296.0);
        let c = Ctx {
            player: vec2(100.0, 150.0),
            bounds: b,
            rate: 1.0,
        };
        for m in [Mutation::None, Mutation::Double, Mutation::Swarm] {
            let mut j = Coro::mutant(Zone::Rust, m, b, 1.0);
            j.stage(1.0);
            let mut out = Out::default();
            let whole = j.hp().0;
            let (mut t, mut fell) = (0.0f32, None);
            let mut at40 = whole;
            while t < 400.0 && fell.is_none() {
                j.update(1.0 / 60.0, &c, &mut out);
                t += 1.0 / 60.0;
                // diez balas por segundo, todas al centro de alguna: puro casco y taladro
                if (t * 10.0).floor() != ((t - 1.0 / 60.0) * 10.0).floor() {
                    let mut v = Vec::new();
                    j.bodies(&mut v);
                    if let Some(&(q, _)) = v.first() {
                        // (con el cansancio que le pondría el juego a esa altura de la pelea)
                        let tired = 1.0 + ((t - 50.0) / 22.0).max(0.0);
                        shoot(&mut j, b, q.y, 1.2 * tired);
                    }
                }
                if t < 55.0 {
                    at40 = j.hp().0;
                }
                if j.dead() {
                    fell = Some(t);
                }
            }
            println!("{m:?}: vida {whole:.0}, a los 55 s {at40:.0}, cae en {fell:?}");
            assert!(at40 > whole - 0.01, "{m:?}: el casco cedió antes de tiempo");
            assert!(fell.is_some_and(|t| t < 260.0), "{m:?}: {fell:?}");
        }
    }

    /// De tres excavadoras cae la de en medio: a las otras dos se les sigue pudiendo pegar.
    #[test]
    fn muerta_una_excavadora_las_otras_siguen_ahi() {
        let b = vec2(640.0, 296.0);
        let c = Ctx {
            player: vec2(100.0, 150.0),
            bounds: b,
            rate: 1.0,
        };
        let mut j = Coro::mutant(Zone::Rust, Mutation::Swarm, b, 1.0);
        j.stage(1.0);
        let mut out = Out::default();
        for _ in 0..200 {
            j.update(1.0 / 60.0, &c, &mut out);
        }
        // a la de en medio: sus dos filas de placas, y luego por el centro hasta que caiga
        let mut n = 0;
        while j.parts.len() == 3 && n < 4000 {
            let mut t = Vec::new();
            j.parts[1].jefe.targets(&mut t);
            let (o, k) = (j.parts[1].off * b, j.parts[1].k);
            for q in t {
                shoot(&mut j, b, q.y * k + o.y, 2.0);
            }
            j.update(1.0 / 60.0, &c, &mut out);
            n += 1;
        }
        assert_eq!(j.parts.len(), 2, "no cayó la de en medio");
        let mut open = 0;
        for step in 0..40 {
            for _ in 0..16 {
                j.update(1.0 / 60.0, &c, &mut out);
            }
            let v = bands(&mut j, b);
            let mut t = Vec::new();
            j.targets(&mut t);
            let ys: Vec<i32> = t.iter().map(|p| p.y as i32).collect();
            if step % 5 == 0 {
                println!("paso {step}: franjas {v:?} blancos {ys:?}");
            }
            if !v.is_empty() {
                open += 1;
            }
        }
        assert!(open > 20, "solo {open} de 40");
    }

    /// Las dos excavadoras, cada una ya sin el lado que mira a la otra: lo que queda
    /// son los lados de afuera, y se les tiene que poder pegar.
    #[test]
    fn a_las_dos_excavadoras_se_les_pega_por_fuera() {
        let b = vec2(640.0, 296.0);
        let c = Ctx {
            player: vec2(100.0, 150.0),
            bounds: b,
            rate: 1.0,
        };
        let mut j = Coro::mutant(Zone::Rust, Mutation::Double, b, 1.0);
        j.stage(1.0);
        let mut out = Out::default();
        for _ in 0..200 {
            j.update(1.0 / 60.0, &c, &mut out);
        }
        let mut t = Vec::new();
        j.targets(&mut t);
        assert_eq!(t.len(), 12);
        // el lado de abajo de la primera y el de arriba de la segunda
        for y in [t[2].y, t[6].y] {
            for _ in 0..400 {
                shoot(&mut j, b, y, 1.0);
            }
        }
        let mut t = Vec::new();
        j.targets(&mut t);
        println!("quedan {t:?} vida {:?}", j.hp());
        assert_eq!(t.len(), 6, "{t:?}");
        // y ahora, patrullando, en algún momento se les puede pegar
        let mut open = 0;
        for step in 0..40 {
            for _ in 0..16 {
                j.update(1.0 / 60.0, &c, &mut out);
            }
            let v = bands(&mut j, b);
            let mut t = Vec::new();
            j.targets(&mut t);
            let ys: Vec<i32> = t.iter().map(|p| p.y as i32).collect();
            println!("paso {step}: franjas {v:?} blancos {ys:?}");
            if !v.is_empty() {
                open += 1;
            }
        }
        assert!(open > 20, "solo {open} de 40");
    }
}
