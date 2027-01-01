//! El Prisma, en su versión definitiva.
//!
//! Empieza como el de siempre: un cristal que al romperse se parte en dos, y esos en dos más.
//! Cuando cae el último, los pedazos se vuelven a juntar y aparece completo. Entonces reúne los
//! siete colores y suelta un reflector que cubre casi toda la pantalla: solo la sombra de un muro
//! te salva. La cuenta de quién está a la sombra (`Prisma::lit`) es la misma que dibuja el shader.
//!
//! No muere. Cuando ya no le queda vida suelta un último rayo, un color por segundo; si lo
//! aguantas, todo se va a blanco, el lugar amanece y el Prisma te reconoce.

use crate::criaturas::Pose;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{wince, Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

const BIT_R: [f32; 4] = [8.0, 13.0, 20.0, 34.0];
const BIT_HP: [f32; 4] = [3.5, 8.0, 17.0, 36.0];
/// Vida del cristal completo.
const WHOLE: f32 = 190.0;
const R: f32 = 58.0;
const TALL: f32 = 1.15;
/// Medio ángulo del reflector, y el resplandor que quema alrededor del cristal.
const SPREAD: f32 = 1.42;
const HALO: f32 = 86.0;

/// Los siete colores, como rampas de chispas.
const SEVEN: [Ramp; 7] = [
    Ramp::Red,
    Ramp::Fire,
    Ramp::Gold,
    Ramp::Lime,
    Ramp::Cyan,
    Ramp::Steel,
    Ramp::Magenta,
];
/// Las luces de un solo color: matiz y nombre.
const PURE: [(f32, &str); 4] = [
    (0.0, "LUZ ROJA"),
    (0.33, "LUZ VERDE"),
    (0.62, "LUZ AZUL"),
    (0.15, "LUZ AMARILLA"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// Todavía está del otro lado del cielo.
    Enter,
    /// Se parte en dos, y en dos, y en dos.
    Bits,
    /// Los pedazos vuelven.
    Gather,
    Fight,
    /// Crecen los muros.
    Walls,
    Charge,
    Flood,
    /// Recién disparado: al rojo, y le duele más.
    Hot,
    /// Después del último rayo no se ve nada.
    White,
    /// Amanece.
    Dawn,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    /// Siete rayos en abanico, y otra vez por donde no pasaron.
    Fan,
    /// Un rayo que rebota arriba y abajo.
    Zigzag,
    Kaleido,
    /// Agujas de vidrio desde arriba.
    Rain,
}

/// Cómo sale el reflector esta vez.
#[derive(Clone, Copy)]
struct Cast {
    walls: usize,
    charge: f32,
    pulses: u32,
    len: f32,
    gap: f32,
    /// Cuánto sube y baja la fuente mientras alumbra.
    sweep: f32,
    /// Cuánto se funde cada muro.
    melt: f32,
    /// El muro que te tapó se rompe después de cada destello.
    once: bool,
    /// Luz de un solo color: el vidrio de ese color no tapa.
    pure: bool,
    title: &'static str,
    hint: &'static str,
}

/// El último: un color por segundo, y detrás del último muro.
const LAST: Cast = Cast {
    walls: 1,
    charge: 3.4,
    pulses: 1,
    len: 8.0,
    gap: 0.0,
    sweep: 0.24,
    melt: 0.80,
    once: false,
    pure: false,
    title: "EL ÚLTIMO RAYO",
    hint: "AGUANTA DETRÁS DEL MURO",
};
/// Del rojo al violeta.
const RAINBOW: [f32; 7] = [0.0, 0.07, 0.155, 0.33, 0.5, 0.64, 0.80];

/// Lo que se lee cuando amanece: (cuándo, cuánto dura, renglones).
const WORDS: [(f32, f32, [&str; 2]); 2] = [
    (1.5, 4.4, ["EL PRISMA FINALMENTE", "ENCONTRÓ UN DIGNO RIVAL..."]),
    (6.3, 4.4, ["HICISTE QUE EL LUGAR", "VUELVA A BRILLAR..."]),
];

const CASTS: [Cast; 4] = [
    Cast {
        walls: 4,
        charge: 3.0,
        pulses: 1,
        len: 3.0,
        gap: 0.0,
        sweep: 0.0,
        melt: 0.25,
        once: false,
        pure: false,
        title: "REFLECTOR",
        hint: "ESCÓNDETE DETRÁS DE UN MURO",
    },
    Cast {
        walls: 4,
        charge: 2.7,
        pulses: 1,
        len: 5.0,
        gap: 0.0,
        sweep: 0.30,
        melt: 0.55,
        once: false,
        pure: false,
        title: "BARRIDO",
        hint: "LA SOMBRA SE MUEVE: MUÉVETE CON ELLA",
    },
    Cast {
        walls: 5,
        charge: 2.6,
        pulses: 3,
        len: 1.2,
        gap: 1.45,
        sweep: 0.0,
        melt: 0.3,
        once: true,
        pure: false,
        title: "TRES DESTELLOS",
        hint: "CADA MURO AGUANTA UNO SOLO",
    },
    Cast {
        walls: 5,
        charge: 2.9,
        pulses: 2,
        len: 1.9,
        gap: 1.9,
        sweep: 0.0,
        melt: 0.3,
        once: false,
        pure: true,
        title: "LUZ DE COLOR",
        hint: "EL VIDRIO DE ESE COLOR NO TE TAPA",
    },
];

struct Bit {
    pos: Vec2,
    vel: Vec2,
    level: usize,
    hp: f32,
    turn: Vec3,
    spin: Vec3,
    cd: f32,
    hit: f32,
    hue: f32,
    age: f32,
}

struct Wall {
    pos: Vec2,
    /// Media altura cuando está entero.
    half: f32,
    hue: f32,
    up: f32,
    wait: f32,
    hp: f32,
    turn: f32,
    glow: f32,
}

impl Wall {
    /// Media altura que tapa ahora.
    fn tall(&self) -> f32 {
        self.half * self.up * (0.42 + 0.58 * self.hp)
    }

    /// ¿Queda a su sombra? Por delante, una proa redonda; por detrás, un pasillo que se abre.
    fn covers(&self, src: Vec2, p: Vec2) -> bool {
        if self.up < 0.05 || self.hp <= 0.0 {
            return false;
        }
        let u = self.pos - src;
        let l = u.length().max(1.0);
        let u = u / l;
        let e = p - self.pos;
        let (a, c) = (e.dot(u), u.perp_dot(e));
        if a > 0.0 {
            c.abs() < self.tall() * (1.0 + a / l)
        } else {
            vec2(a * 2.2, c).length() < self.tall()
        }
    }
}

/// Un pedazo de vidrio suelto.
struct Chip {
    pos: Vec2,
    vel: Vec2,
    ang: f32,
    spin: f32,
    hue: f32,
    size: f32,
    life: f32,
}

pub struct Prisma {
    t: f32,
    st: f32,
    stage: Stage,
    told: Stage,
    k: f32,
    bits: Vec<Bit>,
    first: f32,
    chips: Vec<Chip>,
    pos: Vec2,
    turn: Vec3,
    r: f32,
    hp: f32,
    max: f32,
    hit: f32,
    heat: f32,
    act: Act,
    at: f32,
    acts: u32,
    turns: u32,
    spin: f32,
    casts: u32,
    /// En qué orden salen las variantes esta vez.
    order: [usize; 3],
    cast: Cast,
    pulse: u32,
    need: f32,
    /// Matiz de la luz que viene (negativo: los siete).
    hue: f32,
    open: f32,
    walls: Vec<Wall>,
    /// El Pulso te abre un hueco en la luz por un momento.
    bubble: f32,
    burn: f32,
    dim: f32,
    /// Está dando el último.
    last: bool,
    white: f32,
    /// Las siete luces que te entrega.
    gift: Vec<Chip>,
    gone: bool,
    /// Lo llamó el Corazón: llega entero, alumbra una vez y se va. Y lo que le duele a él.
    called: bool,
    pub spill: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// El color de un matiz del arcoíris (igual que `spec` en el shader).
pub fn spectrum(h: f32) -> Color {
    let f = |o: f32| {
        let v = (((h * 6.0 + o).rem_euclid(6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let (r, g, b) = (f(0.0), f(4.0), f(2.0));
    let l = 0.30 * r + 0.59 * g + 0.11 * b;
    let m = |v: f32| v * 0.92 + l * 0.08;
    Color::new(m(r), m(g), m(b), 1.0)
}

fn tree(level: usize, k: f32) -> f32 {
    BIT_HP[level] * k + if level == 0 { 0.0 } else { 2.0 * tree(level - 1, k) }
}

impl Prisma {
    pub fn new(b: Vec2, k: f32) -> Prisma {
        Prisma {
            t: 0.0,
            st: 0.0,
            stage: Stage::Enter,
            told: Stage::Enter,
            k,
            bits: Vec::new(),
            first: tree(3, k),
            chips: Vec::new(),
            pos: b * vec2(0.80, 0.5),
            turn: vec3(0.22, 0.0, 0.0),
            r: 0.0,
            hp: WHOLE * k,
            max: WHOLE * k,
            hit: 0.0,
            heat: 0.0,
            act: Act::Fan,
            at: 0.0,
            acts: 0,
            turns: gen_range(0, 4) as u32,
            spin: 0.0,
            casts: 0,
            order: {
                let s = gen_range(0, 3);
                let up = gen_range(1, 3);
                [1 + s, 1 + (s + up) % 3, 1 + (s + 2 * up) % 3]
            },
            cast: CASTS[0],
            pulse: 0,
            need: 0.0,
            hue: -1.0,
            open: 0.0,
            walls: Vec::new(),
            bubble: 0.0,
            burn: 0.0,
            dim: 0.0,
            last: false,
            white: 0.0,
            gift: Vec::new(),
            gone: false,
            called: false,
            spill: 0.0,
        }
    }

    /// El que llama el Corazón, con una de sus luces.
    pub fn called(b: Vec2, cast: usize) -> Prisma {
        let mut z = Prisma::new(b, 1.0);
        z.called = true;
        z.stage = Stage::Gather;
        z.told = Stage::Gather;
        z.st = 0.75;
        z.casts = (cast % 4 > 0) as u32;
        z.order[0] = cast % 4;
        for i in 0..80 {
            let a = i as f32 * 2.4;
            z.shatter(
                z.pos + Vec2::from_angle(a) * b.x * gen_range(0.2, 0.5),
                1,
                20.0,
                a / TAU,
            );
        }
        z
    }

    /// Se lo llevan.
    pub fn shrink(&mut self, k: f32) {
        self.r = R * k;
        self.walls.clear();
        self.chips.clear();
        self.open = 0.0;
    }

    pub fn rescale(&mut self, k: Vec2) {
        for q in self.bits.iter_mut() {
            q.pos *= k;
        }
        for w in self.walls.iter_mut() {
            w.pos *= k;
        }
        for c in self.chips.iter_mut() {
            c.pos *= k;
        }
        self.pos *= k;
    }

    pub fn dead(&self) -> bool {
        self.gone
    }

    /// Ya no es un pedazo: es el cristal entero.
    pub fn whole(&self) -> bool {
        !matches!(self.stage, Stage::Enter | Stage::Bits | Stage::Gather)
    }

    /// Recién salió: todavía viene hacia ti y no cuenta.
    fn fresh(&self) -> bool {
        self.stage == Stage::Bits && self.st < 0.9 && self.bits.first().is_some_and(|q| q.level == 3)
    }

    /// Para pruebas: salta a lo que sigue.
    pub fn debug_end(&mut self) {
        match self.stage {
            Stage::Bits if !self.fresh() => self.bits.clear(),
            Stage::Fight => {
                self.acts = 9;
                self.at = 99.0;
            }
            Stage::Hot => {
                self.casts = 9;
                self.hp = 0.0;
            }
            _ => {}
        }
    }

    /// Ya nadie pelea: ni disparos ni marcador.
    pub fn hush(&self) -> bool {
        matches!(self.stage, Stage::White | Stage::Dawn)
    }

    /// Llegando, o juntándose en el definitivo.
    pub fn debut(&self) -> bool {
        !self.called && matches!(self.stage, Stage::Enter | Stage::Gather)
    }

    /// Qué se lee ahora: renglones, segundos desde que empezó y opacidad.
    pub fn words(&self) -> Option<([&'static str; 2], f32, f32)> {
        if self.stage != Stage::Dawn {
            return None;
        }
        WORDS
            .iter()
            .find(|(at, len, _)| self.st >= *at && self.st < at + len)
            .map(|(at, len, w)| (*w, self.st - at, 1.0 - ease(at + len - 0.6, at + len, self.st)))
    }

    fn floods(&self) -> bool {
        self.stage == Stage::Flood && self.open > 0.35
    }

    /// Cuánto se oscurece todo mientras se guarda la luz.
    pub fn dim(&self) -> f32 {
        1.0 - 0.72 * self.dim
    }

    /// Hasta dónde puede bajar su vida antes del siguiente reflector: hay que verlo al menos dos veces.
    fn floor(&self) -> f32 {
        self.max * [0.66, 0.33].get(self.casts as usize).copied().unwrap_or(0.0)
    }

    /// Un muro del color de la luz es una ventana.
    fn window(&self, w: &Wall) -> bool {
        self.cast.pure && self.hue >= 0.0 && (w.hue - self.hue).abs() < 0.02
    }

    fn shaded(&self, p: Vec2) -> bool {
        self.walls.iter().any(|w| !self.window(w) && w.covers(self.pos, p))
    }

    /// ¿La luz le pega a ese punto? La misma cuenta del shader.
    fn lit(&self, p: Vec2) -> bool {
        let v = p - self.pos;
        if v.length() < HALO {
            return true;
        }
        v.y.atan2(-v.x).abs() < SPREAD * self.open && !self.shaded(p)
    }

    /// Para el piloto de pruebas: el escondite más cercano, si hace falta uno.
    pub fn refuge(&self, p: Vec2) -> Option<Vec2> {
        if !matches!(self.stage, Stage::Walls | Stage::Charge | Stage::Flood) {
            return None;
        }
        self.walls
            .iter()
            .filter(|w| !self.window(w) && w.hp > 0.0)
            .map(|w| {
                let d = (w.pos - self.pos).normalize_or_zero();
                w.pos + d * 34.0
            })
            .min_by(|a, c| a.distance(p).total_cmp(&c.distance(p)))
    }

    pub fn risky(&self, p: Vec2) -> bool {
        match self.stage {
            Stage::Flood => self.lit(p),
            Stage::Charge => self.need - self.st < 0.5 && !self.shaded(p),
            _ => false,
        }
    }

    pub fn bar(&self) -> (f32, String) {
        match self.stage {
            Stage::Enter => (1.0, String::new()),
            Stage::Bits | Stage::Gather => {
                let left: f32 = self
                    .bits
                    .iter()
                    .map(|q| q.hp.max(0.0) + tree(q.level, self.k) - BIT_HP[q.level] * self.k)
                    .sum();
                (left / self.first, String::new())
            }
            _ => {
                let sub = match self.stage {
                    Stage::Walls | Stage::Charge | Stage::Flood if self.last => "¡AGUANTA!",
                    Stage::Walls | Stage::Charge | Stage::Flood => "¡DETRÁS DE UN MURO!",
                    Stage::Hot => "SOBRECALENTADO: ¡PÉGALE AHORA!",
                    _ => "",
                };
                ((self.hp / self.max).clamp(0.0, 1.0), sub.to_string())
            }
        }
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.bits.iter().map(|q| q.pos));
        if self.whole() && !self.last {
            v.push(self.pos);
        }
    }

    pub fn touch(&self, p: Vec2) -> Option<Blow> {
        if self.floods() && self.bubble <= 0.0 && self.lit(p) {
            return Some(Blow::Beam);
        }
        if self.fresh() {
            return None;
        }
        if self
            .bits
            .iter()
            .any(|q| q.pos.distance(p) < BIT_R[q.level] * 0.72 + hitbox())
        {
            return Some(Blow::Crash);
        }
        let near = self.whole() && !self.hush() && self.pos.distance(p) < self.r * 0.78 + hitbox();
        near.then_some(Blow::Crash)
    }

    pub fn lights(&self, v: &mut Vec<Light>, b: Vec2) {
        let rgb = |h: f32| {
            let c = spectrum(h);
            vec3(c.r, c.g, c.b)
        };
        for q in &self.bits {
            v.push(Light {
                pos: q.pos,
                z: 20.0,
                radius: 50.0 + BIT_R[q.level] * 2.2,
                color: rgb(q.hue),
                intensity: 0.7,
            });
        }
        if self.r > 4.0 {
            let charge = self.glow();
            v.push(Light {
                pos: self.pos,
                z: 34.0,
                radius: 130.0 + 150.0 * charge,
                color: if self.heat > 0.1 {
                    vec3(1.0, 0.55, 0.25)
                } else {
                    rgb(self.t * 0.13)
                },
                intensity: 0.8 + 1.6 * charge,
            });
        }
        if self.floods() {
            for i in 0..5 {
                let h = if self.hue < 0.0 {
                    i as f32 / 5.0 + self.t * 0.05
                } else {
                    self.hue
                };
                v.push(Light {
                    pos: vec2(b.x * 0.42, b.y * (0.1 + 0.2 * i as f32)),
                    z: 40.0,
                    radius: 170.0,
                    color: rgb(h),
                    intensity: 1.2 * self.open,
                });
            }
        }
    }

    /// Cuánta luz lleva adentro.
    fn glow(&self) -> f32 {
        match self.stage {
            Stage::Charge => 0.15 + 0.85 * (self.st / self.need.max(0.1)).min(1.0),
            Stage::Flood => 1.0,
            Stage::White => 1.0,
            Stage::Dawn => 0.22,
            _ => 0.10,
        }
    }

    fn shatter(&mut self, p: Vec2, n: usize, speed: f32, hue: f32) {
        for _ in 0..n {
            if self.chips.len() > 170 {
                self.chips.remove(0);
            }
            let d = rand_dir();
            self.chips.push(Chip {
                pos: p + d * gen_range(0.0, 8.0),
                vel: d * speed * gen_range(0.3, 1.0),
                ang: gen_range(0.0, TAU),
                spin: gen_range(-7.0, 7.0),
                hue: hue + gen_range(-0.10, 0.10),
                size: gen_range(2.0, 6.5),
                life: 60.0,
            });
        }
    }
}

impl Game {
    pub fn update_prisma(&mut self, z: &mut Prisma, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        z.t += dt;
        let was = z.st;
        z.st += dt;
        let st = z.st;
        let mark = |s: f32| was < s && st >= s;
        z.hit -= dt;
        z.bubble -= dt;
        let home = b * vec2(0.80, 0.5);
        // los pedazos sueltos
        let back = z.stage == Stage::Gather;
        for c in z.chips.iter_mut() {
            c.ang += c.spin * dt;
            if back {
                let d = home - c.pos;
                let l = d.length().max(1.0);
                let pull = d / l * (160.0 + 900.0 * ease(0.3, 1.8, st))
                    + rot(d / l, PI * 0.5) * 190.0 * (1.0 - ease(0.6, 2.0, st));
                c.vel += (pull - c.vel) * (1.0 - (-4.0 * dt).exp());
                if l < 14.0 {
                    c.life = 0.0;
                }
            } else {
                c.vel *= (-1.1 * dt).exp();
                if z.stage != Stage::Bits {
                    c.life = c.life.min(2.4) - dt;
                }
            }
            c.pos += c.vel * dt;
        }
        z.chips.retain(|c| c.life > 0.0);

        let mut goal = home + vec2(5.0 * (z.t * 0.9).sin(), b.y * 0.10 * (z.t * 0.55).sin());
        let mut spin = 0.55;
        let mut dim: f32 = 0.0;
        match z.stage {
            Stage::Enter => {
                // espera a que se rompa el cielo
                if self.intro.as_ref().is_none_or(|i| i.broken()) {
                    z.stage = Stage::Bits;
                    z.st = 0.0;
                    z.bits.push(Bit {
                        pos: b * vec2(0.76, 0.46),
                        vel: vec2(-16.0, 20.0),
                        level: 3,
                        hp: BIT_HP[3] * z.k,
                        turn: vec3(0.25, 0.0, 0.05),
                        spin: vec3(0.1, 0.9, 0.06),
                        cd: 1.6,
                        hit: 0.0,
                        hue: 0.52,
                        age: 0.0,
                    });
                }
            }
            Stage::Bits => {
                self.bits_prisma(z, dt);
                if z.bits.is_empty() {
                    z.stage = Stage::Gather;
                    z.st = 0.0;
                    self.ebullets.clear();
                    self.beams.clear();
                    self.slowmo = self.slowmo.max(0.7);
                    // si faltan pedazos, llegan de afuera
                    while z.chips.len() < 90 {
                        let a = gen_range(0.0, TAU);
                        z.shatter(home + Vec2::from_angle(a) * b.x * 0.5, 1, 20.0, a / TAU);
                    }
                    self.run.mind.say("¿CREÍSTE QUE ROMPERLO ERA VENCERLO?");
                    self.snd(Sfx::Collapse);
                }
            }
            Stage::Gather => {
                if mark(0.7) {
                    self.cam.goal = 1.5;
                }
                z.pos = home;
                z.r = R * ease(1.2, 2.5, st);
                spin = 6.0 * (1.0 - ease(1.6, 3.0, st)) + 0.6;
                if mark(2.4) {
                    self.announce("PRISMA DEFINITIVO", "SIETE COLORES EN UN SOLO CRISTAL", Ramp::Magenta);
                    self.snd(Sfx::Nova);
                    self.push_wave(z.pos, 3.2, 420.0);
                    self.fx.phase(z.pos);
                    self.shake = self.shake.max(10.0);
                    self.flash = self.flash.max(0.35);
                    for r in SEVEN {
                        self.parts.burst(z.pos, r, 14, 210.0, 0.9);
                    }
                }
                if st > 3.2 {
                    z.r = R;
                    z.chips.clear();
                    z.stage = Stage::Fight;
                    z.st = 0.0;
                    z.at = 0.0;
                    z.act = self.next_prisma(z);
                    if z.called {
                        self.raise_walls(z);
                    }
                }
            }
            Stage::Fight => {
                let rage = z.hp < z.max * 0.4;
                z.at += dt;
                if z.casts < 2 && z.hp <= z.floor() + 0.01 {
                    z.acts = 0;
                    self.raise_walls(z);
                } else if self.act_prisma(z, dt) {
                    z.at = 0.0;
                    z.acts += 1;
                    if z.acts >= if rage || z.casts == 0 { 1 } else { 2 } {
                        z.acts = 0;
                        self.raise_walls(z);
                    } else {
                        z.act = self.next_prisma(z);
                    }
                }
            }
            Stage::Walls => {
                dim = 0.25;
                if st > 1.1 {
                    z.stage = Stage::Charge;
                    z.st = 0.0;
                    z.pulse = 0;
                    z.need = z.cast.charge * if z.hp < z.max * 0.4 { 0.82 } else { 1.0 };
                    self.tint_prisma(z);
                    self.snd(Sfx::Gather7);
                }
            }
            Stage::Charge => {
                let left = z.need - st;
                dim = 0.45 + 0.55 * ease(0.0, z.need, st);
                spin = 0.5 + 7.0 * ease(0.0, z.need, st).powi(2);
                goal = home + vec2(0.0, -b.y * z.cast.sweep);
                for k in [1.5f32, 0.9, 0.45] {
                    if mark(z.need - k) {
                        self.snd(Sfx::LanceWarn);
                    }
                }
                // la luz de todo el lugar se va hacia adentro
                if gen_range(0.0, 1.0) < dt * 70.0 {
                    let q = vec2(gen_range(0.0, b.x * 0.8), gen_range(0.0, b.y));
                    let d = z.pos - q;
                    let v = d / left.max(0.3) * 0.9;
                    self.parts
                        .spark(q, v, left.clamp(0.2, 1.0), 0.0, SEVEN[gen_range(0, 7)], 1, true);
                }
                if left <= 0.0 {
                    z.stage = Stage::Flood;
                    z.st = 0.0;
                    z.burn = 0.0;
                    self.snd(Sfx::Flood);
                    self.push_wave(z.pos, 3.0, 460.0);
                    self.shake = self.shake.max(9.0);
                }
            }
            Stage::Flood => {
                let len = z.cast.len;
                spin = 5.0;
                dim = 0.55;
                z.open = ease(0.0, 0.26, st) * (1.0 - ease(len - 0.24, len, st));
                goal = home
                    + if z.last {
                        // sube, baja y vuelve al centro: el pasillo gira con él
                        vec2(0.0, -b.y * z.cast.sweep * (st / 7.2 * TAU).sin())
                    } else {
                        vec2(0.0, -b.y * z.cast.sweep * (st / len * TAU).cos())
                    };
                self.shake = self.shake.max(if z.last { 2.5 + 0.7 * st } else { 3.0 });
                if z.last {
                    // un color por segundo; al final, todos
                    let i = st as usize;
                    let h = |i: usize| RAINBOW[i.min(6)];
                    z.hue = if st > 7.0 {
                        -1.0
                    } else {
                        h(i.max(1) - 1) + (h(i) - h(i.max(1) - 1)) * ease(0.0, 0.28, st.fract())
                    };
                    z.open = ease(0.0, 0.26, st);
                    z.white = ease(6.8, 7.9, st);
                    if st.floor() > was.floor() && i < 7 {
                        self.snd(Sfx::Fuse);
                        self.parts.burst(z.pos, SEVEN[i], 20, 220.0, 0.7);
                        self.ring_fx(z.pos, 300.0, 0.5, SEVEN[i]);
                    }
                }
                if (st / 0.62).floor() > (was / 0.62).floor() && len - st > 0.6 {
                    self.snd(Sfx::Flood);
                }
                self.burn_prisma(z, dt);
                if st >= len {
                    z.open = 0.0;
                    z.pulse += 1;
                    if z.cast.once {
                        // el que te tapó ya no aguanta otro
                        let who = z
                            .walls
                            .iter()
                            .position(|w| w.hp > 0.0 && w.covers(z.pos, player))
                            .or_else(|| z.walls.iter().position(|w| w.hp > 0.0));
                        if let Some(i) = who {
                            self.drop_wall(z, i);
                        }
                    }
                    if z.last {
                        z.stage = Stage::White;
                        z.st = 0.0;
                        z.white = 1.0;
                    } else if z.pulse < z.cast.pulses {
                        z.stage = Stage::Charge;
                        z.st = 0.0;
                        z.need = z.cast.gap;
                        self.tint_prisma(z);
                    } else {
                        z.stage = Stage::Hot;
                        z.st = 0.0;
                        z.casts += 1;
                        z.heat = 1.0;
                        self.snd(Sfx::Fading);
                    }
                }
            }
            Stage::Hot => {
                spin = 0.18;
                z.heat = 1.0 - ease(3.4, 4.6, st);
                goal = home + vec2(0.0, 14.0);
                if mark(0.5) {
                    for i in (0..z.walls.len()).rev() {
                        self.drop_wall(z, i);
                    }
                    z.walls.clear();
                }
                if gen_range(0.0, 1.0) < dt * 26.0 {
                    let q = z.pos + rand_dir() * z.r * 0.7;
                    self.parts.spark(
                        q,
                        vec2(gen_range(-8.0, 8.0), -gen_range(20.0, 50.0)),
                        0.9,
                        0.6,
                        Ramp::Fire,
                        2,
                        true,
                    );
                }
                if st > 4.4 && z.called {
                    z.gone = true;
                } else if st > 4.6 {
                    z.heat = 0.0;
                    z.stage = Stage::Fight;
                    z.st = 0.0;
                    z.at = 0.0;
                    z.act = self.next_prisma(z);
                }
            }
            Stage::White => {
                z.white = 1.0;
                spin = 0.4;
                goal = home;
                self.invuln = self.invuln.max(0.1);
                if mark(0.02) {
                    // nadie lo ve: el lugar ya es otro
                    z.walls.clear();
                    z.chips.clear();
                    z.heat = 0.0;
                    z.hue = -1.0;
                    self.foes.clear();
                    self.ebullets.clear();
                    self.bullets.clear();
                    self.missiles.clear();
                    self.beams.clear();
                    self.x.tanks.clear();
                    self.land.shine = 1.0;
                    self.cam.goal = 2.0;
                    self.cam.rate = 0.42;
                    z.pos = home;
                }
                if st > 0.9 {
                    z.stage = Stage::Dawn;
                    z.st = 0.0;
                }
            }
            Stage::Dawn => {
                self.invuln = self.invuln.max(0.1);
                z.white = 1.0 - ease(0.0, 2.2, st);
                spin = 0.32;
                let up = ease(10.3, 12.2, st);
                let sun = b * vec2(0.62, 0.23);
                goal = (b * vec2(0.66, 0.44)).lerp(sun, up) + vec2(0.0, 6.0 * (1.0 - up) * (z.t * 0.8).sin());
                z.r = R * (1.0 - 0.94 * up);
                if mark(0.5) {
                    self.snd(Sfx::Victory);
                }
                for (at, ..) in WORDS {
                    if mark(at) {
                        self.snd(Sfx::Star);
                    }
                }
                // la luz sube del hielo
                if gen_range(0.0, 1.0) < dt * 34.0 {
                    let q = vec2(gen_range(0.0, b.x), gen_range(b.y * 0.55, b.y));
                    let c = [Ramp::Gold, Ramp::Cyan, Ramp::Magenta][gen_range(0, 3)];
                    self.parts.spark(
                        q,
                        vec2(gen_range(-6.0, 6.0), -gen_range(12.0, 34.0)),
                        1.8,
                        0.4,
                        c,
                        1,
                        true,
                    );
                }
                if mark(11.7) {
                    // se queda arriba, y te deja su luz
                    self.ring_fx(sun, 150.0, 1.0, Ramp::Gold);
                    self.push_wave(sun, 1.2, 260.0);
                    self.snd(Sfx::Fusion);
                    for h in RAINBOW {
                        z.gift.push(Chip {
                            pos: sun,
                            vel: Vec2::from_angle(h * TAU + 0.4) * 190.0,
                            ang: 0.0,
                            spin: 0.0,
                            hue: h,
                            size: 3.0,
                            life: 9.0,
                        });
                    }
                }
                for c in z.gift.iter_mut() {
                    let d = player - c.pos;
                    let k = ease(11.9, 13.2, st);
                    let want = dir_or(d, Vec2::X) * (90.0 + 420.0 * k);
                    c.vel += (want - c.vel) * (1.0 - (-(1.0 + 7.0 * k) * dt).exp());
                    c.pos += c.vel * dt;
                    let ramp = SEVEN[RAINBOW.iter().position(|h| *h == c.hue).unwrap_or(0)];
                    self.parts.spark(c.pos, rand_dir() * 6.0, 0.6, 1.5, ramp, 2, true);
                    if d.length() < 12.0 {
                        c.life = 0.0;
                        self.parts.burst(player, ramp, 12, 90.0, 0.5);
                    }
                }
                let n = z.gift.len();
                z.gift.retain(|c| c.life > 0.0);
                if z.gift.len() < n {
                    self.snd(Sfx::Gem);
                }
                if st > 12.2 && z.gift.is_empty() || st > 15.0 {
                    self.land.sun = vec2(0.62, 0.23);
                    z.gone = true;
                }
            }
        }
        if z.stage != Stage::Flood {
            z.open = 0.0;
        }
        z.dim += (dim - z.dim) * (1.0 - (-3.0 * dt).exp());
        let quick = match z.stage {
            Stage::Flood if z.cast.sweep > 0.0 => 9.0,
            Stage::Dawn if z.st > 10.0 => 6.0,
            _ => 1.8,
        };
        if z.stage == Stage::Dawn {
            self.land.sun = z.pos / b;
        }
        z.pos += (goal - z.pos) * (1.0 - (-quick * dt).exp());
        z.turn.y += spin * dt;
        z.turn.x = 0.20 + 0.16 * (z.t * 0.6).sin();
        z.turn.z = 0.10 * (z.t * 0.43).sin();
        // los muros
        for w in z.walls.iter_mut() {
            w.wait -= dt;
            if w.wait <= 0.0 {
                w.up = (w.up + dt * 2.6).min(1.0);
            }
            w.turn += dt * 0.35;
            w.glow += ((z.stage == Stage::Flood) as u8 as f32 - w.glow) * (1.0 - (-7.0 * dt).exp());
        }
        self.glass_walls(z, dt);
        if z.told != z.stage {
            z.told = z.stage;
            self.note(&format!("prisma {:?}", z.stage));
        }
    }

    /// Lo que pasa con las balas al tocar un muro: las suyas se quedan; las tuyas se parten en tres
    /// colores y siguen.
    fn glass_walls(&mut self, z: &Prisma, dt: f32) {
        if z.walls.is_empty() {
            return;
        }
        let near = |p: Vec2, pad: f32| {
            z.walls
                .iter()
                .find(|w| w.up > 0.4 && (p.x - w.pos.x).abs() < 6.0 + pad && (p.y - w.pos.y).abs() < w.tall())
                .map(|w| w.hue)
        };
        let mut stuck = Vec::new();
        self.ebullets.retain(|e| {
            let inside = near(e.pos, 1.0).is_some();
            if inside {
                stuck.push(e.pos);
            }
            !inside
        });
        for q in stuck {
            self.parts.burst(q, Ramp::Cyan, 3, 60.0, 0.2);
        }
        let mut more = Vec::new();
        for bl in self.bullets.iter_mut().filter(|bl| bl.tint != 1 && !bl.big) {
            let Some(_) = near(bl.pos, bl.vel.x.abs() * dt * 0.5) else {
                continue;
            };
            bl.tint = 1;
            for s in [-1.0f32, 1.0] {
                let mut c = bl.clone();
                c.vel = rot(bl.vel, 0.085 * s);
                c.dmg *= 0.4;
                c.side = true;
                more.push(c);
            }
        }
        if self.bullets.len() < 220 {
            self.bullets.extend(more);
        }
    }

    /// La luz no distingue bandos: quema lo que no esté a la sombra.
    fn burn_prisma(&mut self, z: &mut Prisma, dt: f32) {
        if !z.floods() {
            return;
        }
        if z.bubble <= 0.0 && z.lit(self.player) {
            // aquí no hay dos segundos de gracia: hay que salir ya
            self.invuln = self.invuln.min(0.9);
        }
        let melt = z.cast.melt * dt / (z.cast.len * z.cast.pulses as f32);
        for w in z.walls.iter_mut() {
            w.hp = (w.hp - melt).max(0.05);
        }
        for w in &z.walls {
            if gen_range(0.0, 1.0) < dt * 24.0 {
                let q = w.pos + vec2(6.0, gen_range(-1.0, 1.0) * w.tall());
                self.parts.spark(
                    q,
                    vec2(gen_range(10.0, 60.0), gen_range(-40.0, 40.0)),
                    0.35,
                    1.5,
                    Ramp::Gold,
                    1,
                    true,
                );
            }
        }
        z.burn -= dt;
        if z.burn > 0.0 {
            return;
        }
        z.burn = 0.10;
        for i in (0..self.foes.len()).rev() {
            let q = self.foes[i].ship.pos;
            if !self.foes[i].ship.dead && z.lit(q) {
                self.foe_hit(i, q, 2.6, vec2(-60.0, 0.0));
                self.parts.burst(q, Ramp::Gold, 3, 90.0, 0.3);
            }
        }
        self.ebullets.retain(|e| !z.lit(e.pos));
        self.meteors.retain(|m| !z.lit(m.pos));
    }

    /// El color de la luz que sigue.
    fn tint_prisma(&mut self, z: &mut Prisma) {
        if !z.cast.pure {
            z.hue = if z.last { RAINBOW[0] } else { -1.0 };
            return;
        }
        // un color que tenga al menos un muro, pero no todos
        let hues: Vec<f32> = z.walls.iter().map(|w| w.hue).collect();
        let was = z.hue;
        let pick = PURE
            .iter()
            .filter(|(h, _)| {
                let n = hues.iter().filter(|x| (**x - h).abs() < 0.02).count();
                n > 0 && n < hues.len() && (h - was).abs() > 0.02
            })
            .nth(z.pulse as usize % 2)
            .or_else(|| PURE.iter().find(|(h, _)| hues.iter().any(|x| (x - h).abs() < 0.02)))
            .copied()
            .unwrap_or(PURE[0]);
        z.hue = pick.0;
        self.banner(
            pick.1,
            "ESE VIDRIO NO TE TAPA",
            [Ramp::Red, Ramp::Lime, Ramp::Cyan, Ramp::Gold][PURE.iter().position(|p| p.1 == pick.1).unwrap_or(0)],
        );
    }

    /// Ya no le queda vida: junta lo que tiene en un solo rayo.
    fn last_ray(&mut self, z: &mut Prisma) {
        let b = self.bounds;
        z.last = true;
        z.cast = LAST;
        z.heat = 0.0;
        z.hue = RAINBOW[0];
        z.walls = vec![Wall {
            pos: b * vec2(0.48, 0.5),
            half: 0.125 * b.y,
            hue: 0.52,
            up: 0.0,
            wait: 0.0,
            hp: 1.0,
            turn: 0.4,
            glow: 0.0,
        }];
        z.stage = Stage::Walls;
        z.st = 0.0;
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        self.foes.clear();
        self.meteors.clear();
        self.x.tanks.clear();
        // de cerca, para que después la distancia se sienta
        self.cam.goal = 1.2;
        self.slowmo = self.slowmo.max(0.8);
        self.shake = self.shake.max(9.0);
        self.fx.phase(z.pos);
        self.push_wave(z.pos, 3.0, 420.0);
        self.banner(LAST.title, LAST.hint, Ramp::Magenta);
        self.snd(Sfx::Slam);
        for r in SEVEN {
            self.parts.burst(z.pos, r, 12, 190.0, 0.9);
        }
    }

    fn raise_walls(&mut self, z: &mut Prisma) {
        let b = self.bounds;
        let rage = z.hp < z.max * 0.4;
        z.cast = CASTS[if z.casts == 0 {
            0
        } else {
            z.order[(z.casts as usize - 1) % 3]
        }];
        let n = z.cast.walls - (rage && z.cast.walls > 3 && !z.cast.once) as usize;
        z.walls.clear();
        // una franja para cada uno, en desorden
        let mut rows: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            rows.swap(i, gen_range(0, i + 1));
        }
        for (i, row) in rows.into_iter().enumerate() {
            let y = (row as f32 + 0.5 + gen_range(-0.16, 0.16)) / n as f32;
            let half = gen_range(0.070, 0.092) * b.y * if rage { 0.9 } else { 1.0 };
            z.walls.push(Wall {
                pos: b * vec2(gen_range(0.27, 0.56), 0.10 + 0.84 * y),
                half,
                hue: PURE[if z.cast.pure { i % 3 } else { (i + z.casts as usize) % 4 }].0,
                up: 0.0,
                wait: 0.12 * i as f32,
                hp: 1.0,
                turn: gen_range(0.0, TAU),
                glow: 0.0,
            });
        }
        z.stage = Stage::Walls;
        z.st = 0.0;
        self.beams.clear();
        self.banner(z.cast.title, z.cast.hint, Ramp::Magenta);
        self.snd(Sfx::Grow);
        self.shake = self.shake.max(4.0);
    }

    fn drop_wall(&mut self, z: &mut Prisma, i: usize) {
        let w = &mut z.walls[i];
        if w.hp <= 0.0 {
            return;
        }
        w.hp = 0.0;
        w.up = 0.0;
        w.wait = 99.0;
        let (p, h, hue) = (w.pos, w.half, w.hue);
        for k in -2..=2 {
            z.shatter(p + vec2(0.0, h * 0.4 * k as f32), 5, 90.0, hue);
        }
        self.parts.burst(p, Ramp::Cyan, 16, 110.0, 0.5);
        self.snd(Sfx::ShieldBreak);
    }

    /// Qué sigue. Cada tercera vez, lo que más te cuesta.
    fn next_prisma(&mut self, z: &mut Prisma) -> Act {
        const TURN: [Act; 4] = [Act::Fan, Act::Kaleido, Act::Zigzag, Act::Rain];
        z.turns += 1;
        if z.turns % 3 == 0 {
            match self.run.weak.worst() {
                Some(Blow::Beam | Blow::Bolt | Blow::Read) => {
                    return if z.turns % 2 == 0 { Act::Fan } else { Act::Zigzag }
                }
                Some(Blow::Shot | Blow::Swarm) => return Act::Kaleido,
                Some(Blow::Rock | Blow::Mine | Blow::Wall) => return Act::Rain,
                _ => {}
            }
        }
        TURN[z.turns as usize % 4]
    }

    /// Avanza el ataque en curso; dice si ya terminó.
    fn act_prisma(&mut self, z: &mut Prisma, dt: f32) -> bool {
        let b = self.bounds;
        let bs = self.bspeed();
        let (a, was) = (z.at, z.at - dt);
        let mark = |s: f32| was < s && a >= s;
        let rage = z.hp < z.max * 0.4;
        let to = dir_or(self.player - z.pos, Vec2::NEG_X).to_angle();
        match z.act {
            Act::Fan => {
                for (i, s) in [0.45f32, 1.75].into_iter().enumerate() {
                    if mark(s) {
                        let off = if i == 0 { 0.0 } else { 0.5 };
                        for k in 0..7 {
                            let d = Vec2::from_angle(to + (k as f32 - 3.0 + off) * 0.23);
                            self.beams
                                .push(Beam::aimed(z.pos + d * z.r * 0.7, d, 0.95, 0.45, 4.0, SEVEN[k]));
                        }
                        self.snd(Sfx::LanceWarn);
                    }
                    if mark(s + 0.95) {
                        self.snd(Sfx::LanceFire);
                        self.shake = self.shake.max(3.0);
                    }
                }
                a > 3.4
            }
            Act::Zigzag => {
                for (i, s) in [0.4f32, 1.5].into_iter().enumerate() {
                    if mark(s) {
                        let up = if i == 0 { -1.0 } else { 1.0 };
                        for (j, side) in [up, -up].into_iter().enumerate() {
                            if j == 1 && !rage {
                                continue;
                            }
                            self.bounce_beam(z.pos, vec2(-1.0, side * gen_range(0.85, 1.25)), 0.85, i * 3 + j);
                        }
                        self.snd(Sfx::LanceWarn);
                    }
                    if mark(s + 0.85) {
                        self.snd(Sfx::Reflect);
                        self.shake = self.shake.max(3.0);
                    }
                }
                a > 3.3
            }
            Act::Kaleido => {
                if a > 0.4 && a < 3.4 {
                    let gap = if rage { 0.15 } else { 0.19 };
                    if (a / gap).floor() > (was / gap).floor() {
                        z.spin += 0.23 * if (a / 1.1) as u32 % 2 == 0 { 1.0 } else { -1.0 };
                        let n = 6;
                        for k in 0..n {
                            let q = z.spin + k as f32 * TAU / n as f32;
                            let d = Vec2::from_angle(q);
                            self.enemy_shot(z.pos + d * z.r * 0.6, d * 66.0 * bs, ShotKind::Ember(SEVEN[k]));
                        }
                    }
                }
                a > 4.2
            }
            Act::Rain => {
                if a > 0.3 && a < 2.4 && (a / 0.13).floor() > (was / 0.13).floor() {
                    let x = gen_range(0.02, 0.86) * b.x;
                    self.enemy_shot(
                        vec2(x, -6.0),
                        vec2(gen_range(-16.0, 4.0), gen_range(84.0, 112.0)) * bs,
                        ShotKind::Needle,
                    );
                }
                if mark(1.0) || mark(2.0) {
                    let d = Vec2::from_angle(to);
                    for k in -2..=2 {
                        self.enemy_shot(
                            z.pos + d * z.r * 0.6,
                            rot(d, 0.17 * k as f32) * 92.0 * bs,
                            ShotKind::Orb,
                        );
                    }
                    self.snd(Sfx::Missile);
                }
                a > 3.2
            }
        }
    }

    /// Un rayo que rebota arriba y abajo hasta salir por la izquierda.
    fn bounce_beam(&mut self, from: Vec2, dir: Vec2, warn: f32, hue: usize) {
        let b = self.bounds;
        let mut p = from;
        let mut d = dir.normalize_or_zero();
        for i in 0..9 {
            let wall = if d.y < 0.0 { 2.0 } else { b.y - 2.0 };
            let s = ((wall - p.y) / d.y).max(0.0);
            let e = p + d * s;
            let mut bm = Beam::now(p, e, 3.5, SEVEN[(hue + i) % 7], true);
            bm.warn = warn + 0.045 * i as f32;
            bm.life = 0.5;
            self.beams.push(bm);
            if e.x < -10.0 {
                break;
            }
            p = e;
            d.y = -d.y;
        }
    }

    /// La primera parte: el cristal que se parte.
    fn bits_prisma(&mut self, z: &mut Prisma, dt: f32) {
        let b = self.bounds;
        let bs = self.bspeed();
        let player = self.player;
        let mut beams = Vec::new();
        let mut shots = Vec::new();
        // las astillas se cansan de perseguir, y pasado un rato todo se deshace solo: así nunca
        // queda una dando vueltas a tus espaldas
        let worn = ((z.st - 42.0) / 10.0).clamp(0.0, 1.0);
        let mut spent = Vec::new();
        z.bits.retain_mut(|q| {
            q.age += dt;
            q.hp -= worn * dt * BIT_HP[q.level] * z.k * 0.3;
            let done = q.hp <= 0.0 || q.level == 0 && q.age > 8.0;
            if done {
                spent.push((q.pos, q.level, q.hue));
            }
            !done
        });
        for (p, l, h) in spent {
            z.shatter(p, 5 + 3 * l, 60.0, h);
            self.snd(Sfx::ShieldBreak);
        }
        for q in z.bits.iter_mut() {
            let r = BIT_R[q.level];
            q.hit -= dt;
            // sale girando como loco y se va calmando
            q.turn += q.spin
                * dt
                * if q.level == 3 {
                    1.0 + 9.0 * (1.0 - ease(0.0, 1.3, z.st))
                } else {
                    1.0
                };
            q.hue += dt * 0.03;
            if q.level == 0 {
                let want = dir_or(player - q.pos, Vec2::NEG_X) * 36.0;
                q.vel += (want - q.vel) * (1.0 - (-1.5 * dt).exp());
            } else {
                let (x0, x1) = (b.x * 0.42, b.x - r - 8.0);
                if q.pos.x < x0 {
                    q.vel.x = q.vel.x.abs();
                } else if q.pos.x > x1 {
                    q.vel.x = -q.vel.x.abs().max(24.0);
                }
                if q.pos.y < r + 18.0 {
                    q.vel.y = q.vel.y.abs();
                } else if q.pos.y > b.y - r - 8.0 {
                    q.vel.y = -q.vel.y.abs();
                }
                q.vel *= (1.0 - dt * 0.25).max(0.0);
                if q.vel.length() < 18.0 {
                    q.vel = dir_or(q.vel, vec2(-0.3, 1.0)) * 22.0;
                }
            }
            q.pos += q.vel * dt;
            if z.st < 1.4 {
                continue;
            }
            q.cd -= dt;
            if q.cd > 0.0 {
                continue;
            }
            let d = dir_or(player - q.pos, Vec2::NEG_X);
            let kind = (q.hue * 7.0) as usize;
            match q.level {
                3 => {
                    q.cd = 2.9;
                    for k in 0..3 {
                        let e = rot(d, 0.34 * (k as f32 - 1.0));
                        beams.push(Beam::aimed(
                            q.pos + e * r * 0.6,
                            e,
                            0.95,
                            0.35,
                            3.5,
                            SEVEN[(kind + k * 2) % 7],
                        ));
                    }
                }
                2 => {
                    q.cd = 3.0;
                    beams.push(Beam::aimed(q.pos + d * r * 0.6, d, 0.9, 0.3, 3.0, SEVEN[kind % 7]));
                    for k in 0..6 {
                        let e = Vec2::from_angle(q.turn.y + k as f32 * TAU / 6.0);
                        shots.push((q.pos, e * 56.0 * bs, ShotKind::Needle));
                    }
                }
                1 => {
                    q.cd = gen_range(2.0, 2.8);
                    for k in -1..=1 {
                        shots.push((q.pos, rot(d, 0.24 * k as f32) * 84.0 * bs, ShotKind::Needle));
                    }
                }
                _ => {
                    q.cd = gen_range(2.6, 3.4);
                    shots.push((q.pos, d * 74.0 * bs, ShotKind::Dot));
                }
            }
        }
        if !beams.is_empty() {
            self.snd(Sfx::LanceWarn);
        }
        self.beams.append(&mut beams);
        for (p, v, k) in shots {
            self.enemy_shot(p, v, k);
        }
    }

    pub fn prisma_hit(&mut self, z: &mut Prisma, p: Vec2, r: f32, dmg: f32) -> bool {
        if z.fresh() {
            return false;
        }
        if z.stage == Stage::Bits {
            let Some(i) = z
                .bits
                .iter()
                .position(|q| q.pos.distance(p) < BIT_R[q.level] * 0.86 + r)
            else {
                return false;
            };
            let q = &mut z.bits[i];
            q.hp -= dmg;
            q.hit = 0.05;
            self.parts.burst(p, Ramp::Cyan, 3, 80.0, 0.25);
            if q.hp <= 0.0 {
                let q = z.bits.swap_remove(i);
                let size = BIT_R[q.level];
                self.boom(q.pos, size * 0.5, SEVEN[(q.hue * 7.0) as usize % 7]);
                z.shatter(q.pos, 6 + q.level * 5, 70.0 + 26.0 * q.level as f32, q.hue);
                self.spawn_gems(q.pos, 2 + q.level as u32 * 2);
                self.add_score(150 * (q.level as u64 + 1), q.pos, false);
                self.shake = self.shake.max(1.0 + 1.6 * q.level as f32);
                self.snd(Sfx::ShieldBreak);
                self.run.modules += 1;
                if q.level > 0 {
                    let n = rot(dir_or(q.vel, Vec2::X), PI * 0.5);
                    for s in [-1.0f32, 1.0] {
                        z.bits.push(Bit {
                            pos: q.pos + n * s * size * 0.6,
                            vel: n * s * 74.0 + vec2(-8.0, 0.0),
                            level: q.level - 1,
                            hp: BIT_HP[q.level - 1] * z.k,
                            turn: q.turn + vec3(0.4 * s, 0.9 * s, 0.6 * s),
                            spin: vec3(gen_range(-1.2, 1.2), 1.6 * s, gen_range(-1.0, 1.0)),
                            cd: gen_range(1.2, 2.4),
                            hit: 0.0,
                            hue: q.hue + 0.16 * s,
                            age: 0.0,
                        });
                    }
                }
            }
            return true;
        }
        if !z.whole() || z.hush() || z.pos.distance(p) > z.r * 0.92 + r {
            return false;
        }
        if z.called {
            let hot = z.stage == Stage::Hot;
            z.spill += if hot { dmg } else { 0.0 };
            z.hit = if hot { 0.04 } else { 0.0 };
            self.parts
                .burst(p, if hot { Ramp::Red } else { Ramp::Steel }, 2, 90.0, 0.25);
            return true;
        }
        // mientras junta luz casi no le entra nada; recién disparado, le entra de más
        let k = match z.stage {
            Stage::Hot if z.heat > 0.15 => 1.7,
            Stage::Walls | Stage::Charge | Stage::Flood => 0.4,
            _ => 1.0,
        };
        z.hp = (z.hp - dmg * k).max(z.floor());
        z.hit = 0.04;
        self.parts
            .burst(p, if k > 1.0 { Ramp::Fire } else { Ramp::Cyan }, 3, 90.0, 0.25);
        if z.hp <= 0.0 && !z.last {
            self.last_ray(z);
        }
        true
    }

    pub fn prisma_pulse(&mut self, z: &mut Prisma, c: Vec2, r0: f32, r1: f32) {
        z.bubble = z.bubble.max(1.5);
        let band = |p: Vec2, pad: f32| {
            let d = p.distance(c);
            d >= r0 - pad && d < r1 + pad
        };
        let spots: Vec<(Vec2, f32)> = z
            .bits
            .iter()
            .filter(|q| band(q.pos, BIT_R[q.level]))
            .map(|q| (q.pos, 3.0))
            .collect();
        for (p, d) in spots {
            self.prisma_hit(z, p, 2.0, d);
        }
        if z.whole() && band(z.pos, 0.0) {
            let p = z.pos;
            self.prisma_hit(z, p, 2.0, 7.0);
        }
    }

    pub fn draw_prisma(&self, z: &Prisma, mats: &Mats) {
        let b = self.bounds;
        let big = &mats.beasts;
        // ── la luz ──
        let warn = z.stage == Stage::Charge;
        let party = z.stage == Stage::Dawn;
        if warn || party || z.open > 0.01 {
            let mut q = Pose::new(b.ceil() + 2.0, Vec2::ZERO, z.t);
            let on = if party {
                0.13 * (1.0 - ease(10.3, 11.8, z.st))
            } else {
                (z.open * 3.0).min(1.0)
            };
            q.p[0] = vec4(
                z.pos.x,
                z.pos.y,
                if party {
                    PI
                } else if warn {
                    SPREAD
                } else {
                    SPREAD * z.open
                },
                on,
            );
            let a = if warn {
                (z.st / z.need.max(0.1)).clamp(0.02, 1.0)
            } else {
                0.0
            };
            q.p[1] = vec4(z.hue, z.walls.len() as f32, a, z.t * if party { 0.25 } else { 0.03 });
            q.p[2] = vec4(if party { 0.0 } else { HALO }, 0.0, 0.0, 0.0);
            for (i, w) in z.walls.iter().take(7).enumerate() {
                q.pts[2 * i] = vec4(w.pos.x, w.pos.y, 7.0, w.tall());
                q.pts[2 * i + 1] = vec4(
                    w.hue,
                    w.up * if w.hp > 0.0 { 0.35 + 0.65 * w.hp } else { 0.0 },
                    z.window(w) as u8 as f32,
                    0.0,
                );
            }
            big.draw(&big.glare, Vec2::ZERO, &q);
        }
        // ── los muros ──
        for w in z.walls.iter().filter(|w| w.up > 0.02 && w.hp > 0.0) {
            let h = w.tall();
            let r = h / 1.62;
            let size = vec2(r * 1.4, h * 2.3) + 8.0;
            let mut q = Pose::new(size.ceil(), (size * 0.5).floor(), z.t);
            q.p[0] = vec4(0.12, w.turn, 0.03, 2.0);
            q.p[1] = vec4(r, w.hue, 0.75 * w.glow, 0.0);
            q.p[2] = vec4(0.0, 1.0 - w.hp, 0.9, w.hp);
            big.draw(&big.prism, w.pos, &q);
            if z.window(w) && z.stage == Stage::Charge && (z.t * 5.0).fract() < 0.6 {
                // este no sirve
                let p = w.pos.floor();
                for s in [-1.0f32, 1.0] {
                    crate::dibujo::line(p + vec2(-7.0, -7.0 * s), p + vec2(7.0, 7.0 * s), 3.0, pal(25));
                    crate::dibujo::line(p + vec2(-7.0, -7.0 * s), p + vec2(7.0, 7.0 * s), 1.0, pal(8));
                }
            }
        }
        // ── el cristal ──
        for q in &z.bits {
            let near = if q.level == 3 { 1.0 - ease(0.0, 1.0, z.st) } else { 0.0 };
            let r = BIT_R[q.level] * (1.0 + 1.7 * near);
            let half = (r * 1.45).ceil();
            let mut o = Pose::new(Vec2::splat(half * 2.0), Vec2::splat(half), z.t);
            let kind = if q.level == 3 { 0.0 } else { 1.0 };
            o.p[0] = vec4(q.turn.x, q.turn.y, q.turn.z, kind);
            let ready = (1.0 - q.cd).clamp(0.0, 1.0) * 0.6;
            o.p[1] = vec4(r, q.hue, ready, 0.0);
            o.p[2] = vec4(0.30 * wince(q.hit, z.t) + 0.12 * near * near, 0.0, 1.0, 1.0);
            big.draw(&big.prism, q.pos, &o);
        }
        if z.r > 2.0 {
            let half = vec2(z.r * 1.30, z.r * 1.62).ceil();
            let mut o = Pose::new(half * 2.0, half, z.t);
            o.p[0] = vec4(z.turn.x, z.turn.y, z.turn.z, 0.0);
            o.p[1] = vec4(z.r, 0.56 + 0.10 * (z.t * 0.3).sin(), z.glow(), z.heat);
            let hurt = 1.0 - (z.hp / z.max).clamp(0.0, 1.0);
            let white = if z.stage == Stage::Gather {
                (1.0 - ((z.st - 2.4) * 2.2).abs()).clamp(0.0, 1.0)
            } else if z.stage == Stage::Dawn {
                ease(10.6, 11.9, z.st)
            } else {
                0.16 * wince(z.hit, z.t)
            };
            let cracks = if z.hush() { 0.0 } else { (hurt - 0.25).max(0.0) * 1.2 };
            o.p[2] = vec4(white, cracks, TALL, 1.0);
            big.draw(&big.prism, z.pos, &o);
        }
        for c in &z.chips {
            // cada pedazo destella cuando su cara queda de frente
            let s = (c.ang * 1.7).sin();
            let w = c.size * (0.35 + 0.65 * s.abs());
            let e = Vec2::from_angle(c.ang);
            let n = vec2(-e.y, e.x) * w * 0.55;
            let base = spectrum(c.hue);
            let col = if s > 0.82 {
                WHITE
            } else {
                Color::new(
                    base.r * 0.6 + 0.35,
                    base.g * 0.6 + 0.35,
                    base.b * 0.6 + 0.35,
                    c.life.min(1.0),
                )
            };
            let p = c.pos.floor();
            draw_triangle(p + e * c.size, p + n, p - n, col);
            draw_triangle(
                p - e * c.size * 0.6,
                p + n,
                p - n,
                Color::new(col.r * 0.6, col.g * 0.6, col.b * 0.75, col.a),
            );
        }
        for c in &z.gift {
            let p = c.pos.floor();
            let k = spectrum(c.hue);
            crate::dibujo::disc(p, 3.0, k);
            draw_rectangle(p.x - 1.0, p.y - 1.0, 2.0, 2.0, WHITE);
        }
        if z.bubble > 0.0 && z.stage == Stage::Flood {
            // el hueco que abrió tu Pulso
            let k = (z.bubble / 1.5).clamp(0.0, 1.0);
            for i in 0..3 {
                crate::dibujo::ring(
                    self.player,
                    15.0 + 2.0 * i as f32,
                    alpha(pal(18 + (i == 0) as usize), 0.35 + 0.5 * k),
                );
            }
        }
    }
}

impl Prisma {
    /// Cuánto tapa el blanco.
    pub fn white(&self) -> f32 {
        self.white
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La sombra se abre al alejarse del muro y no tapa nada delante de él.
    #[test]
    fn la_sombra_es_la_de_verdad() {
        let mut z = Prisma::new(vec2(700.0, 380.0), 1.0);
        z.pos = vec2(560.0, 190.0);
        z.stage = Stage::Flood;
        z.open = 1.0;
        z.walls.push(Wall {
            pos: vec2(300.0, 190.0),
            half: 30.0,
            hue: 0.0,
            up: 1.0,
            wait: 0.0,
            hp: 1.0,
            turn: 0.0,
            glow: 0.0,
        });
        assert!(!z.lit(vec2(250.0, 190.0)), "detrás del muro no llega");
        assert!(z.lit(vec2(340.0, 190.0)), "delante sí");
        assert!(z.lit(vec2(290.0, 224.0)), "justo afuera de la orilla");
        assert!(!z.lit(vec2(40.0, 240.0)), "lejos, la sombra es más ancha");
        // el vidrio del color de la luz es una ventana
        z.cast = CASTS[3];
        z.hue = 0.0;
        assert!(z.lit(vec2(250.0, 190.0)));
        z.hue = 0.33;
        assert!(!z.lit(vec2(250.0, 190.0)));
    }

    /// Con cualquier variante queda al menos un escondite para cada destello.
    #[test]
    fn siempre_hay_donde_esconderse() {
        for c in CASTS {
            assert!(c.walls as u32 > if c.once { c.pulses } else { 0 });
            assert!(c.charge > 2.0 && (c.pulses == 1 || c.gap > 1.2), "{}", c.title);
        }
    }
}
