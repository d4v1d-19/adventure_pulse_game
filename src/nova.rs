//! Dentro de una supernova.
//!
//! El nivel es una estrella de verdad, contada con sus tiempos de verdad (los de una de 25 soles):
//!
//! * **Las capas.** Vuelas desde la superficie hacia el centro. Cada capa quema un elemento más
//!   pesado y le dura mucho menos que la anterior: millones de años, siglos, meses, un día. El
//!   centro existe y está a tantos píxeles: las capas son círculos alrededor de él.
//! * **Los núcleos.** Dos iguales se buscan y se funden en el siguiente elemento, soltando
//!   energía. Puedes romperlos antes, o dejar que crezcan: los pesados valen más. El hierro ya no
//!   se funde ni se rompe.
//! * **El colapso.** Al llegar al hierro la estrella se apaga y cae sobre sí misma. Todo lo que
//!   cruzaste vuelve a pasar, encogiéndose alrededor de ti, hasta quedar en un punto.
//! * **La explosión.** El centro pasa a ser el centro de la pantalla: tu nave le apunta sola y
//!   vuelas en círculos mientras las capas salen al revés de como entraste.
//! * **Lo que queda** es el jefe (`pulsar.rs`) y, después, una nebulosa.
//!
//! La estrella no te espera: mientras más tarde llegues en la vuelta, menos le queda por quemar.

use crate::acontecimientos::Plasma;
use crate::dentro::{Nest, Trip, Zoom};
use crate::eventos::Meteor;
use crate::forja::BossKind;
use crate::gfx::*;
use crate::hoyo::dilation;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::mejoras::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

// ───────────────────────────── la estrella ─────────────────────────────

/// Píxeles por segundo que te acercas al centro.
pub const PACE: f32 = 36.0;
pub const SHELLS: usize = 7;
/// Elementos que pueden tener los núcleos: los de las capas y, después de estallar, el oro.
pub const AU: usize = SHELLS;

pub struct Shell {
    pub sym: &'static str,
    pub number: u32,
    pub name: &'static str,
    /// Cuánto le dura a la estrella.
    pub lasts: &'static str,
    /// Lo que tardas en cruzarla.
    pub secs: f32,
    pub glow: Vec3,
}

const fn shell(
    sym: &'static str,
    number: u32,
    name: &'static str,
    lasts: &'static str,
    secs: f32,
    glow: Vec3,
) -> Shell {
    Shell {
        sym,
        number,
        name,
        lasts,
        secs,
        glow,
    }
}

/// De afuera hacia adentro. Los colores son los mismos de `shell` en el shader.
pub const SHELL: [Shell; SHELLS + 1] = [
    shell(
        "H",
        1,
        "HIDRÓGENO",
        "LE DURÓ 7 MILLONES DE AÑOS",
        18.0,
        vec3(1.0, 0.40, 0.12),
    ),
    shell("HE", 2, "HELIO", "LE DURÓ 700 MIL AÑOS", 14.0, vec3(1.0, 0.80, 0.28)),
    shell("C", 6, "CARBONO", "LE DURÓ 600 AÑOS", 11.0, vec3(0.60, 0.88, 1.0)),
    shell("NE", 10, "NEÓN", "LE DURÓ UN AÑO", 8.0, vec3(1.0, 0.26, 0.62)),
    shell("O", 8, "OXÍGENO", "LE DURÓ SEIS MESES", 6.5, vec3(0.25, 1.0, 0.72)),
    shell("SI", 14, "SILICIO", "LE DURA UN DÍA", 5.5, vec3(0.62, 0.50, 1.0)),
    shell("FE", 26, "HIERRO", "EL HIERRO NO ARDE", 3.0, vec3(0.95, 0.50, 0.28)),
    shell("AU", 79, "ORO", "", 0.0, vec3(1.0, 0.84, 0.30)),
];

/// Radio de afuera de la capa `k`, en píxeles.
pub fn radius(k: usize) -> f32 {
    SHELL[k.min(SHELLS)..SHELLS].iter().map(|s| s.secs).sum::<f32>() * PACE
}

pub fn glow(k: usize) -> Color {
    let g = SHELL[k.min(AU)].glow;
    Color::new(g.x, g.y, g.z, 1.0)
}

/// Lo que tarda en caer.
pub const FALL_TIME: f32 = 4.6;
/// Lo que tardaría de verdad: un cuarto de segundo.
pub const FALL_REAL: f32 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Act {
    #[default]
    Shells,
    /// Llegaste al hierro: silencio.
    Iron,
    Fall,
    /// Un segundo sin nada.
    Dark,
    Blast,
    Orbit,
    /// Queda el cadáver: el jefe.
    Husk,
    /// Se acabó: la nebulosa.
    Dusk,
    // ── el agujero negro (`hoyo.rs`) usa el mismo centro ──
    /// Dando vueltas en el disco.
    Disk,
    /// El horizonte crece hasta tragarte.
    Edge,
    Cross,
    Inside,
    /// Con la singularidad.
    Maw,
    /// Se evaporó: todo sale.
    Out,
}

/// Onda de fuego que sale del centro. Se pasa por los huecos.
pub struct Front {
    pub r: f32,
    pub v: f32,
    pub w: f32,
    /// (ángulo, media abertura)
    pub gaps: Vec<(f32, f32)>,
    pub spin: f32,
    /// Capa de la que toma el color.
    pub tone: usize,
    /// Ya te pasó por encima.
    pub past: bool,
}

impl Front {
    /// Desde el centro, con `n` huecos parejos.
    pub fn ring(n: usize, half: f32, v: f32, spin: f32, tone: usize) -> Front {
        let a0 = gen_range(0.0, TAU);
        Front {
            r: 16.0,
            v,
            w: 5.0,
            gaps: (0..n).map(|i| (a0 + i as f32 * TAU / n as f32, half)).collect(),
            spin,
            tone,
            past: false,
        }
    }
    pub fn open(&self, a: f32) -> bool {
        self.gaps.iter().any(|(g, h)| turn(*g, a).abs() < *h)
    }
}

/// Diferencia entre dos ángulos (-π..π).
pub fn turn(a: f32, b: f32) -> f32 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI {
        d - TAU
    } else {
        d
    }
}

/// Un átomo del tamaño de tu nave.
pub struct Nucleus {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: usize,
    pub hp: f32,
    pub max: f32,
    pub hit: f32,
    pub t: f32,
    /// Guarda una tarjeta.
    pub card: bool,
}

/// Radio de un núcleo según su elemento.
pub fn size(kind: usize) -> f32 {
    [5.0, 6.0, 7.5, 9.0, 10.5, 12.0, 13.5, 13.0][kind.min(AU)]
}

#[derive(Default)]
pub struct Nova {
    pub act: Act,
    /// Segundos en este acto (o en esta capa).
    pub t: f32,
    pub core: Vec2,
    /// Capa en la que empezaste y en la que vas (-1 = todavía afuera).
    pub start: usize,
    pub shell: i32,
    /// Segundos que queda a la vista la ficha del elemento.
    pub tile: f32,
    /// Antes de estallar: cuánto se encogió la estrella. Después: logaritmo de su radio.
    pub flow: f32,
    pub glow: f32,
    /// Fuerza con la que el centro jala las cosas y tamaño del agujero negro del final.
    pub pull: f32,
    pub hole: f32,
    pub fronts: Vec<Front>,
    pub nuclei: Vec<Nucleus>,
    /// Haces del jefe: ángulo, fuerza y pares. Alumbran el gas.
    pub lamp: (f32, f32, f32),
    pub sweep: f32,
    /// Cuánto dura la parte de la órbita.
    pub orbit_len: f32,
    throw: (Vec2, Vec2),
    /// Fusiones que viste.
    pub fused: u32,
    /// Segundos del letrero gigante.
    pub title: f32,
    /// Ya no se avanza: solo queda mirar.
    pub calm: f32,
}

impl Nova {
    /// Todo gira alrededor del centro de la pantalla.
    pub fn round(&self) -> bool {
        !matches!(self.act, Act::Shells | Act::Iron | Act::Fall | Act::Dark)
    }
    /// Lo que necesita el shader del suelo.
    pub fn uniforms(&self) -> (Vec4, Vec4) {
        let mode = if self.round() { 1.0 } else { 0.0 };
        (
            vec4(self.core.x, self.core.y, mode, self.flow),
            vec4(self.lamp.0, self.lamp.1, self.lamp.2.max(1.0), self.glow),
        )
    }
}

/// ¿Pasó un múltiplo de `step` (desde `from`) en este cuadro?
fn every(t: f32, dt: f32, step: f32, from: f32) -> bool {
    t >= from && ((t - from) / step).floor() != ((t - dt - from) / step).floor()
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Dónde se ve cada capa en la tajada de la estrella vista desde el espacio (radio en el
/// shader de la vista): ahí cae la cámara.
const SLICE: [f32; 5] = [1.0, 0.80, 0.63, 0.49, 0.37];

impl Game {
    pub fn in_nova(&self) -> bool {
        self.run.zone == Zone::Nova
    }

    /// Color del viento del centro: depende de qué cadáver va a quedar.
    pub fn nova_wind(&self) -> Vec3 {
        match self.run.boss.kind {
            BossKind::Husk(h) => h.wind(),
            _ => vec3(0.42, 0.70, 1.0),
        }
    }

    /// Punto de la estrella donde se cae al llegar.
    pub fn nova_ground(&self) -> Vec2 {
        vec2(-1.2 * SLICE[self.nova.start.min(4)], 0.0)
    }

    /// Acomoda el centro para que la orilla de la capa caiga en la columna `pin` (0..1) de la
    /// pantalla con la cámara al doble de lejos: lo mismo que se ve desde el espacio.
    pub fn place_star(&mut self, pin: f32) {
        let home = self.home_bounds();
        let edge = (2.0 * pin - 0.5) * home.x;
        let at = vec2(radius(self.nova.start) + edge, home.y * 0.5);
        self.nova.core = at + (self.bounds - home) * 0.5;
    }

    /// Columna del mundo que cuenta como «dónde vas».
    fn nova_mark(&self) -> f32 {
        self.bounds.x * 0.5 - 100.0
    }

    /// Prepara la estrella. Lo llama `enter_zone`.
    pub fn start_nova(&mut self) {
        let late = self.run.visited.len().saturating_sub(1).min(4);
        self.nova = Nova {
            start: late,
            shell: late as i32 - 1,
            flow: 1.0,
            glow: 1.0,
            orbit_len: 25.0 + 3.0 * late as f32,
            ..Default::default()
        };
        self.run.mind.say(if late == 0 {
            "ESTA ESTRELLA SE MUERE HOY. TE GUARDÉ UN LUGAR ADENTRO."
        } else {
            "LA HICISTE ESPERAR. YA CASI NO LE QUEDA NADA QUE QUEMAR."
        });
        self.note(&format!("supernova, desde la capa {late}"));
    }

    /// El centro es parte del suelo: cuando la cámara se aleja, se abre con él.
    pub fn slide_nova(&mut self, grow: Vec2, k: Vec2) {
        self.nova.core += grow;
        if self.nova.round() {
            for f in self.nova.fronts.iter_mut() {
                f.r *= k.x;
            }
            for c in self.hole.clumps.iter_mut() {
                c.r *= k.x;
            }
        }
        for n in self.nova.nuclei.iter_mut() {
            n.pos *= k;
        }
    }

    /// Una vez por cuadro mientras estés aquí.
    pub fn update_nova(&mut self, dt: f32, pdt: f32) {
        self.nova.t += dt;
        self.nova.tile = (self.nova.tile - pdt).max(0.0);
        self.nova.title = (self.nova.title - pdt).max(0.0);
        let t = self.nova.t;
        match self.nova.act {
            Act::Shells => {
                self.nova.core.x -= self.scroll_speed * dt;
                let left = self.nova.core.x - self.nova_mark();
                let k = (0..SHELLS).rev().find(|k| left < radius(*k)).map_or(-1, |k| k as i32);
                if k > self.nova.shell {
                    self.enter_shell(k as usize);
                } else if self.nova.shell >= self.nova.start as i32 {
                    self.shell_script(self.nova.shell as usize, t, dt);
                }
            }
            Act::Iron => self.iron(t, dt),
            Act::Fall => self.fall(t, dt, pdt),
            Act::Dark => {
                self.nova.glow = 0.0;
                self.invuln = self.invuln.max(0.3);
                if t > 1.05 {
                    self.blast();
                }
            }
            Act::Blast => {
                self.expand(t, dt);
                self.invuln = self.invuln.max(0.3);
                let k = (t / 1.15).min(1.0);
                if k < 1.0 {
                    let (a, b) = self.nova.throw;
                    self.player = a.lerp(b, 1.0 - (1.0 - k).powi(3));
                }
                self.ejecta(dt, 26.0);
                if t > 2.9 {
                    self.nova.act = Act::Orbit;
                    self.nova.t = 0.0;
                    self.invuln = self.invuln.max(1.5);
                    self.tip = Some((
                        "TU NAVE APUNTA SOLA AL CENTRO".into(),
                        "VUELA EN CÍRCULOS Y PASA POR LOS HUECOS".into(),
                        6.0,
                    ));
                    self.run.mind.blink();
                    self.run.mind.say("BRILLA MÁS QUE TODA SU GALAXIA. Y TÚ ESTÁS ADENTRO.");
                }
            }
            Act::Orbit => {
                self.expand(t, dt);
                self.ejecta(dt, 9.0);
                if self.stage == Stage::Waves {
                    self.orbit_script(t, dt);
                }
            }
            Act::Husk => {
                self.expand(t, dt);
                self.ejecta(dt, 6.0);
            }
            Act::Dusk => self.dusk(t, dt),
            _ => {}
        }
        if self.nova.round() {
            self.nova.core = self.bounds * 0.5;
        }
        self.nova.lamp.1 *= (-6.0 * dt).exp();
        self.update_fronts(dt);
        self.update_nuclei(dt);
        self.aim_ship(pdt);
    }

    /// Hacia dónde apunta tu nave: al centro cuando todo gira, a la derecha en lo demás.
    pub fn aim_ship(&mut self, pdt: f32) {
        let on = self.nova.round() && !(self.nova.act == Act::Blast && self.nova.t < 0.35);
        let want = if on {
            // en el disco del agujero negro todo viene de afuera: ahí apunta al revés
            let out = matches!(self.nova.act, Act::Disk | Act::Edge);
            let d = (self.nova.core - self.player) * if out { -1.0 } else { 1.0 };
            d.y.atan2(d.x)
        } else {
            0.0
        };
        self.aim = angle_lerp(self.aim, want, 1.0 - (-14.0 * pdt).exp());
        if !on && self.aim.sin().abs() < 0.004 && self.aim.cos() > 0.0 {
            self.aim = 0.0;
        }
    }

    // ───────────────────────── las capas ─────────────────────────

    fn enter_shell(&mut self, k: usize) {
        self.nova.shell = k as i32;
        self.nova.t = 0.0;
        if k < self.nova.start {
            return;
        }
        let s = &SHELL[k];
        self.note(&format!("capa {}", s.name));
        self.nova.tile = 4.4;
        self.banners.clear();
        self.banner(s.name, s.lasts, Ramp::Steel);
        self.snd(Sfx::Shell);
        self.shake = self.shake.max(2.5 + k as f32 * 0.6);
        self.flash = self.flash.max(0.16);
        self.fx.focus = vec2(self.bounds.x * 0.9, self.bounds.y * 0.5);
        self.fx.rush = self.fx.rush.max(0.12);
        self.fx.prism = self.fx.prism.max(3.0);
        let c = vec2(self.bounds.x * 0.5, self.bounds.y * 0.5);
        self.push_wave(c, 1.4, 340.0);
        match k {
            2 => self.drop_cycle(vec2(self.bounds.x - 6.0, self.bounds.y * 0.5)),
            5 => self
                .run
                .mind
                .say("SIETE MILLONES DE AÑOS PARA LLEGAR AQUÍ. LE QUEDA UN DÍA."),
            6 => {
                self.nova.act = Act::Iron;
                self.wind = Vec2::ZERO;
            }
            _ => {}
        }
    }

    /// Cada capa tiene su manera de hacerte daño.
    fn shell_script(&mut self, k: usize, t: f32, dt: f32) {
        let b = self.bounds;
        match k {
            // hidrógeno: parejas que se buscan y lazos de plasma
            0 => {
                if every(t, dt, 3.1, 1.2) && t < 16.0 {
                    self.pair(0);
                }
                if every(t, dt, 5.6, 6.0) && t < 16.5 {
                    self.loops(if t > 11.0 { 2 } else { 1 });
                }
            }
            // helio: la estrella respira
            1 => {
                if every(t, dt, 4.0, 1.2) && t < 12.0 {
                    self.breath(96.0);
                }
                if every(t, dt, 3.7, 2.6) && t < 12.0 {
                    self.pair(1);
                }
            }
            // carbono: a esta presión, diamantes
            2 => {
                if every(t, dt, 1.9, 0.5) && t < 9.0 && self.blocks.len() < 5 {
                    let (w, h) = (gen_range(13.0, 22.0), gen_range(28.0, 58.0));
                    self.blocks.push(Block {
                        rect: Rect::new(b.x + 10.0, gen_range(18.0, b.y - h - 12.0), w, h),
                        vel: vec2(-52.0, 0.0),
                        press: None,
                    });
                }
                if every(t, dt, 3.6, 1.4) && t < 9.5 {
                    self.pair(2);
                }
            }
            // neón: letreros
            3 => {
                if every(t, dt, 2.1, 0.5) && t < 6.8 {
                    self.neon((t / 2.1) as usize);
                }
                if every(t, dt, 3.4, 1.6) && t < 6.5 {
                    self.pair(3);
                }
            }
            // oxígeno: respira cada vez más rápido
            4 => {
                if every(t, dt, 1.9, 0.4) && t < 5.4 {
                    self.breath(128.0);
                }
                if every(t, dt, 2.6, 1.0) && t < 5.0 {
                    self.pair(4);
                }
            }
            // silicio: todo empieza a caer hacia el centro
            5 => {
                self.wind = vec2(38.0, 0.0);
                self.shake = self.shake.max(1.2 + t * 0.35);
                self.fx.glitch = self.fx.glitch.max(0.05 + 0.03 * t);
                if every(t, dt, 1.0, 0.2) && t < 4.6 {
                    let y = gen_range(b.y * 0.15, b.y * 0.85);
                    let at = vec2(-12.0, y);
                    self.nucleus(5, at, vec2(gen_range(78.0, 100.0), gen_range(-8.0, 8.0)));
                }
            }
            _ => {}
        }
    }

    /// Dos núcleos iguales que entran juntos y se atraen.
    fn pair(&mut self, kind: usize) {
        let b = self.bounds;
        let gap = gen_range(26.0, 44.0);
        let y = gen_range(gap + 16.0, b.y - gap - 12.0);
        for s in [-1.0f32, 1.0] {
            let at = vec2(b.x + 14.0 + gen_range(0.0, 16.0), y + s * gap);
            self.nucleus(kind, at, vec2(-gen_range(48.0, 58.0), 0.0));
        }
    }

    fn nucleus(&mut self, kind: usize, pos: Vec2, vel: Vec2) {
        if self.nova.nuclei.len() >= 16 {
            return;
        }
        let hp = self.nucleus_hp(kind);
        self.nova.nuclei.push(Nucleus {
            pos,
            vel,
            kind,
            hp,
            max: hp,
            hit: 0.0,
            t: 0.0,
            card: false,
        });
    }

    fn nucleus_hp(&self, kind: usize) -> f32 {
        (3.0 + 3.2 * kind as f32) * self.run.toughness()
    }

    /// Lazos de plasma pegados a la superficie.
    fn loops(&mut self, n: usize) {
        let b = self.bounds;
        for i in 0..n {
            let w = gen_range(90.0, 150.0);
            self.x.plasma.push(Plasma {
                x: (self.player.x + gen_range(-20.0, 150.0) - w * 0.5).clamp(-10.0, b.x - w + 20.0),
                w,
                h: b.y * gen_range(0.36, 0.52),
                t: -0.4 * i as f32,
                top: i % 2 == 0,
            });
        }
    }

    /// Una onda que viene del centro, todavía lejos: se ve como un muro curvo con un hueco.
    fn breath(&mut self, v: f32) {
        let b = self.bounds;
        let c = self.nova.core;
        let r = (c.x - b.x - 12.0).max(40.0);
        // el hueco se calcula para la altura por donde va a pasar junto a ti
        let y = gen_range(b.y * 0.2, b.y * 0.8);
        let at = vec2(b.x * 0.28, y) - c;
        let half = (36.0 - 1.2 * self.run.depth()).max(28.0) / at.length();
        self.nova.fronts.push(Front {
            r,
            v: v * self.bspeed().min(1.5),
            w: 5.0,
            gaps: vec![(at.y.atan2(at.x), half)],
            spin: 0.0,
            tone: self.nova.shell.max(0) as usize,
            past: false,
        });
        self.snd(Sfx::Whoosh);
    }

    /// Un letrero de neón: el dibujo se enciende a tu alrededor. Adentro o afuera, no encima.
    fn neon(&mut self, n: usize) {
        let b = self.bounds;
        let k = (b.y * 0.30).min(84.0);
        let c = vec2(
            (self.player.x + gen_range(10.0, 70.0)).clamp(k + 10.0, b.x - k - 10.0),
            b.y * gen_range(0.42, 0.58),
        );
        // el Corazón, una estrella y un ojo
        let figure = |i: usize, m: usize| -> Vec2 {
            let a = i as f32 / m as f32 * TAU;
            match n % 3 {
                0 => {
                    let (s, q) = a.sin_cos();
                    vec2(
                        s * s * s,
                        -(0.8125 * q - 0.3125 * (2.0 * a).cos() - 0.125 * (3.0 * a).cos() - 0.0625 * (4.0 * a).cos()),
                    )
                }
                1 => {
                    let r = if i % 2 == 0 { 1.0 } else { 0.46 };
                    Vec2::from_angle(a - PI * 0.5) * r
                }
                _ => vec2(a.cos() * 1.35, a.sin() * (0.35 + 0.35 * a.sin().abs())),
            }
        };
        let m = if n % 3 == 1 { 10 } else { 22 };
        let ramp = [Ramp::Magenta, Ramp::Cyan, Ramp::Fire][n % 3];
        for i in 0..m {
            self.beams.push(Beam {
                a: c + figure(i, m) * k,
                b: c + figure(i + 1, m) * k,
                warn: 1.25,
                life: 1.5,
                width: 2.0,
                ramp,
                vel: vec2(-18.0, 0.0),
                gene: 0,
            });
        }
        self.snd(Sfx::LanceWarn);
    }

    // ───────────────────────── hierro, colapso y silencio ─────────────────────────

    fn iron(&mut self, t: f32, dt: f32) {
        let mid = self.bounds.x * 0.5;
        let c = &mut self.nova.core;
        c.x = (c.x - self.scroll_speed * dt).max(mid);
        self.nova.glow = 1.0 - 0.45 * smooth(0.4, 3.0, t);
        // la estrella late cada vez más despacio
        for (i, at) in [0.35f32, 1.15, 2.35].into_iter().enumerate() {
            if t >= at && t - dt < at {
                self.snd(Sfx::Beat);
                self.shake = self.shake.max(4.0 - i as f32);
                let c = self.nova.core;
                self.ring_fx(c, 150.0 - 40.0 * i as f32, 0.8, Ramp::Fire);
                self.push_wave(c, 1.3 - 0.3 * i as f32, 220.0);
            }
        }
        if t >= 0.6 && t - dt < 0.6 {
            self.run.mind.blink();
            self.run.mind.say("HIERRO. AQUÍ SE ACABA TODO LO QUE BRILLA.");
        }
        if t > 3.5 {
            self.start_fall();
        }
    }

    fn start_fall(&mut self) {
        self.nova.act = Act::Fall;
        self.nova.t = 0.0;
        self.nova.core.x = self.bounds.x * 0.5;
        self.note("colapsa");
        self.wind = Vec2::ZERO;
        self.nova.fronts.clear();
        self.events.clear();
        self.schedule.clear();
        for f in self.foes.iter_mut() {
            f.path = Path::Sink { v: 20.0 };
        }
        self.banners.clear();
        self.banner("COLAPSO", "¡ALÉJATE DEL CENTRO!", Ramp::Red);
        self.cam.goal = 4.0 / 3.0;
        self.cam.rate = 1.0;
        self.snd(Sfx::Collapse);
        self.shake = self.shake.max(8.0);
    }

    fn fall(&mut self, t: f32, dt: f32, pdt: f32) {
        let b = self.bounds;
        let c = b * 0.5;
        self.nova.core = c;
        let u = (t / FALL_TIME).min(1.0);
        // la cebolla entera se encoge hasta caber en un punto
        self.nova.flow = (u.powf(2.0) * 7.6).exp();
        self.nova.glow = 0.55 + 0.75 * smooth(0.0, 0.5, u) - 0.9 * smooth(0.86, 1.0, u);
        self.nova.pull = u;
        self.fx.focus = c;
        self.fx.swirl = self.fx.swirl.max(0.3 * u);
        self.fx.rush = self.fx.rush.max(0.10 + 0.3 * u * u);
        self.fx.trail = self.fx.trail.max(0.35 + 0.3 * u);
        self.shake = self.shake.max(1.0 + 7.0 * u * u);
        // te jala, cada vez más fuerte
        if self.alive {
            let d = c - self.player;
            let l = d.length().max(0.1);
            let v = 16.0 + 150.0 * u * u;
            self.player += d / l * (v * pdt).min((l - 7.0).max(0.0));
        }
        for g in self.gems.iter_mut() {
            g.vel += dir_or(c - g.pos, Vec2::X) * 260.0 * dt;
        }
        // pedazos de las capas de arriba te caen encima
        if gen_range(0.0, 1.0) < dt * (5.0 + 6.0 * u) && u < 0.86 {
            let a = gen_range(0.0, TAU);
            let from = c + Vec2::from_angle(a) * (b.length() * 0.5 + 18.0);
            let to = if gen_range(0, 3) == 0 { self.player } else { c };
            let v = dir_or(to - from, Vec2::X) * gen_range(80.0, 130.0) * (1.0 + 1.2 * u);
            self.meteors.push(Meteor::new(from, v, gen_range(0, 2) as u8));
        }
        let mut eaten = Vec::new();
        self.meteors.retain(|m| {
            let gone = m.pos.distance(c) < 11.0;
            if gone {
                eaten.push(m.pos);
            }
            !gone
        });
        self.ebullets.retain(|e| e.pos.distance(c) > 7.0);
        self.gems.retain(|g| g.pos.distance(c) > 6.0);
        self.blocks.clear();
        for p in eaten {
            self.parts.burst(p, Ramp::Fire, 6, 60.0, 0.25);
        }
        // y la luz también
        for _ in 0..(2.0 + 5.0 * u) as usize {
            let a = gen_range(0.0, TAU);
            let l = gen_range(60.0, b.x * 0.55);
            let p = c + Vec2::from_angle(a) * l;
            let ramp = [Ramp::Fire, Ramp::Gold, Ramp::Cyan, Ramp::Magenta][gen_range(0, 4)];
            let v = -Vec2::from_angle(a + 0.25) * l * (1.3 + 1.4 * u);
            self.parts.spark(p, v, 0.7, 0.0, ramp, 1, true);
        }
        if u >= 1.0 {
            self.nova.act = Act::Dark;
            self.nova.t = 0.0;
            self.nova.pull = 0.0;
            self.nova.glow = 0.0;
            self.foes.clear();
            self.ebullets.clear();
            self.bullets.clear();
            self.missiles.clear();
            self.beams.clear();
            self.meteors.clear();
            self.pending.clear();
            self.nova.nuclei.clear();
            self.parts.list.clear();
            self.rings.clear();
            self.waves.clear();
            self.flashes.clear();
            self.debris.clear();
            self.banners.clear();
            self.texts.clear();
            self.x.plasma.clear();
            self.shake = 0.0;
            self.fx.swirl = 0.0;
            self.fx.trail = 0.0;
            self.fx.rush = 0.0;
        }
    }

    // ───────────────────────── la explosión ─────────────────────────

    fn blast(&mut self) {
        let c = self.bounds * 0.5;
        self.note("estalla");
        self.nova.act = Act::Blast;
        self.nova.t = 0.0;
        self.nova.core = c;
        self.nova.flow = 3f32.ln();
        self.nova.glow = 1.6;
        self.nova.title = 3.4;
        // sales disparado con la onda
        let out = dir_or(self.player - c, Vec2::NEG_X);
        let out = if out.x.abs() < 0.3 { Vec2::NEG_X } else { out };
        self.nova.throw = (self.player, c + out * (self.bounds.y * 0.42));
        self.invuln = self.invuln.max(3.4);
        self.cam.goal = 4.0 / 3.0;
        self.flash = 1.0;
        self.shake = 24.0;
        self.fx.focus = c;
        self.fx.neg = Some((c, 0.0, 620.0));
        self.fx.rush = 1.0;
        self.fx.trail = 0.93;
        self.fx.prism = 13.0;
        self.fx.kaleido = 0.55;
        self.fx.glitch = 0.5;
        for v in [560.0, 390.0, 250.0] {
            self.push_wave(c, 4.0, v);
        }
        for (r, v) in [(Ramp::Steel, 520.0), (Ramp::Gold, 400.0), (Ramp::Fire, 300.0)] {
            self.ring_fx(c, v, 1.0, r);
            self.parts.ring(c, r, 90, v * 0.7, 1.3);
        }
        self.parts.burst(c, Ramp::Cyan, 160, 460.0, 1.5);
        self.parts.burst(c, Ramp::Magenta, 120, 340.0, 1.6);
        self.flash_light(c, vec3(1.0, 0.95, 0.85), 700.0, 4.0, 1.6);
        self.snd(Sfx::Nova);
        self.snd(Sfx::Slam);
        self.add_score(4000 * (self.run.lap as u64 + 1), c, false);
    }

    /// Los restos crecen siempre desde el centro: más rápido lejos que cerca.
    fn expand(&mut self, t: f32, dt: f32) {
        let n = &mut self.nova;
        if n.act == Act::Blast && t < 1.7 {
            n.flow = (3.0 + 620.0 * t).ln();
        } else {
            let v = match n.act {
                Act::Husk => 0.30 + 0.12 * n.sweep.abs(),
                Act::Dusk => 0.30 * (1.0 - n.calm) + 0.03,
                _ => 0.46,
            };
            n.flow += v * dt;
        }
        n.glow += (1.0 - n.glow) * (1.0 - (-1.3 * dt).exp());
        self.scroll_speed = 0.0;
        // el centro es un muro, no una trampa
        if self.alive && !(self.nova.act == Act::Blast) {
            let c = self.nova.core;
            let d = self.player - c;
            let least = if self.nova.act == Act::Dusk { 4.0 } else { 27.0 };
            if d.length() < least {
                self.player = c + dir_or(d, Vec2::NEG_X) * least;
            }
        }
    }

    /// Chispas que salen del centro todo el tiempo.
    fn ejecta(&mut self, dt: f32, rate: f32) {
        let c = self.nova.core;
        let mut n = rate * dt;
        while gen_range(0.0, 1.0) < n {
            n -= 1.0;
            let a = gen_range(0.0, TAU);
            let ramp = [Ramp::Fire, Ramp::Cyan, Ramp::Magenta, Ramp::Steel][gen_range(0, 4)];
            let v = gen_range(60.0, 210.0);
            let d = Vec2::from_angle(a);
            self.parts
                .spark(c + d * 14.0, d * v, gen_range(1.0, 2.0), 0.1, ramp, 1, true);
        }
    }

    fn orbit_script(&mut self, t: f32, dt: f32) {
        let c = self.nova.core;
        let b = self.bounds;
        let bs = self.bspeed();
        let len = self.nova.orbit_len;
        let late = t > len - 5.0;
        if every(t, dt, 4.9, 1.6) && !late {
            let half = (0.40 - 0.012 * self.run.climb()).max(0.27);
            let spin = [0.0, 0.16, -0.16][gen_range(0, 3)];
            let tone = (t / 4.9) as usize % SHELLS;
            self.nova.fronts.push(Front::ring(3, half, 58.0 * bs, spin, tone));
            self.snd(Sfx::Slam);
            self.shake = self.shake.max(3.0);
            self.push_wave(c, 1.2, 220.0);
        }
        if every(t, dt, 7.6, 3.4) && !late {
            self.spiral_wing();
        }
        // pedazos de la estrella
        if every(t, dt, 0.85, 0.6) && !late {
            let to = self.player - c;
            let a = if gen_range(0, 5) < 2 {
                to.y.atan2(to.x) + gen_range(-0.2, 0.2)
            } else {
                gen_range(0.0, TAU)
            };
            let d = Vec2::from_angle(a);
            self.meteors.push(Meteor::new(
                c + d * 14.0,
                d * gen_range(62.0, 104.0) * bs,
                gen_range(0, 2) as u8,
            ));
        }
        // lo pesado se hace aquí: dos hierros con tanta energía dan oro
        if every(t, dt, 6.4, 5.0) && !late {
            let a = gen_range(0.0, TAU);
            for s in [-0.45f32, 0.45] {
                let d = Vec2::from_angle(a + s);
                self.nucleus(6, c + d * 18.0, d * 46.0);
            }
        }
        if every(t, dt, 1000.0, 9.0) {
            let a = gen_range(0.0, TAU);
            let hp = 24.0 * self.run.toughness();
            self.nova.nuclei.push(Nucleus {
                pos: c + Vec2::from_angle(a) * 20.0,
                vel: Vec2::from_angle(a + 0.9) * 60.0,
                kind: AU,
                hp,
                max: hp,
                hit: 0.0,
                t: 0.0,
                card: true,
            });
            self.tip = Some((
                "ORO".into(),
                "NACE EN ESTALLIDOS COMO ESTE: GUARDA UNA TARJETA".into(),
                6.0,
            ));
        }
        if every(t, dt, 1000.0, 6.0) {
            let d = dir_or(self.player - c, Vec2::NEG_X);
            self.drop_cycle(c + d * 30.0);
            if let Some(k) = self.pickups.last_mut() {
                k.vel = d * 60.0;
            }
        }
        let card_left = self.nova.nuclei.iter().any(|n| n.card);
        if t > len && !card_left {
            self.nova.act = Act::Husk;
            self.nova.t = 0.0;
            self.nova.nuclei.clear();
            self.stage = Stage::Warning;
            self.stage_t = 0.0;
            self.begin_intro();
            self.shake = self.shake.max(3.0);
            self.snd(Sfx::Warning);
            for f in self.foes.iter_mut() {
                if let Path::Orbit { stay, .. } = &mut f.path {
                    *stay = 0.0;
                }
            }
            let d = dir_or(self.player - c, Vec2::NEG_X);
            if self.hull <= 1 && self.run.lap == 0 {
                self.drop_pickup(c + d * 40.0, Boost::Repair);
            } else {
                self.drop_cycle(c + d * 40.0);
            }
            if let Some(k) = self.pickups.last_mut() {
                k.vel = d * 60.0;
            }
        }
        let _ = b;
    }

    /// Una escuadra que sale del centro en espiral y se queda dando vueltas.
    fn spiral_wing(&mut self) {
        let c = self.nova.core;
        let tier = self.run.tier();
        let (root, _) = generate(tier * 0.6, false);
        let theme = Theme::random();
        let n = (3 + (tier * 0.6) as usize).min(6);
        let w = if gen_range(0, 2) == 0 { 0.42 } else { -0.42 };
        let a0 = gen_range(0.0, TAU);
        let goal = gen_range(74.0, 100.0);
        let hard = self.run.toughness();
        for i in 0..n {
            let mut s = Ship::new(root.clone(), Class::Common, theme, c);
            s.spawn = 0.0;
            scale_hp(&mut s.root, hard);
            let mut f = Foe::new(
                s,
                Path::Orbit {
                    a: a0 + i as f32 * TAU / n as f32,
                    r: 12.0,
                    goal,
                    w,
                    stay: 7.0,
                },
                Role::Grunt,
            );
            f.fire = gen_range(1.4, 3.0);
            self.foes.push(f);
        }
        self.ring_fx(c, 90.0, 0.5, theme.ramp);
        self.snd(Sfx::Grow);
    }

    // ───────────────────────── el final ─────────────────────────

    /// Cayó lo que quedaba: por un momento es un agujero negro, y después nada.
    pub fn nova_ends(&mut self) {
        self.note("cae el resto de la estrella");
        self.nova.act = Act::Dusk;
        self.nova.t = 0.0;
        self.nova.fronts.clear();
        self.nova.nuclei.clear();
        self.nova.lamp = (0.0, 0.0, 1.0);
        self.fx.kaleido = 0.0;
        self.meteors.clear();
    }

    fn dusk(&mut self, t: f32, dt: f32) {
        self.nova.calm = smooth(1.5, 4.0, t);
        self.expand(t, dt);
        let c = self.nova.core;
        // se traga lo último y se evapora
        self.nova.hole = 2.3 * smooth(0.0, 0.8, t) * (1.0 - smooth(2.2, 2.9, t));
        if self.nova.hole > 0.1 {
            self.fx.focus = c;
            self.fx.swirl = self.fx.swirl.max(0.3 * self.nova.hole / 2.3);
            for _ in 0..3 {
                let a = gen_range(0.0, TAU);
                let l = gen_range(30.0, 150.0);
                let v = -Vec2::from_angle(a + 0.7) * l * 1.6;
                self.parts
                    .spark(c + Vec2::from_angle(a) * l, v, 0.6, 0.0, Ramp::Magenta, 1, true);
            }
        }
        if t >= 2.6 && t - dt < 2.6 {
            self.flash = self.flash.max(0.45);
            self.push_wave(c, 3.0, 300.0);
            self.ring_fx(c, 260.0, 1.2, Ramp::Cyan);
            self.parts.burst(c, Ramp::Cyan, 90, 170.0, 2.0);
            self.snd(Sfx::Fuse);
            self.cam.goal = 2.0;
            self.cam.rate = 0.9;
        }
    }

    /// La cámara sale de la explosión hasta ver la nebulosa entera.
    pub fn begin_depart(&mut self) {
        self.note("sale a ver la nebulosa");
        self.nest = Nest::default();
        self.nest.pin = vec2(0.5, 0.5);
        self.nest.ground = Vec2::ZERO;
        self.nest.zoom = Some(Zoom {
            trip: Trip::Depart,
            t: 0.0,
            len: 9.4,
        });
        self.run.mind.blink();
        self.run.mind.say("EL HIERRO DE TU NAVE SE HIZO EN UN LUGAR COMO ESTE.");
        self.snd(Sfx::Dive);
    }

    // ───────────────────────── ondas ─────────────────────────

    pub fn update_fronts(&mut self, dt: f32) {
        if self.nova.fronts.is_empty() {
            return;
        }
        let b = self.bounds;
        let c = self.nova.core;
        let far = [Vec2::ZERO, vec2(b.x, 0.0), vec2(0.0, b.y), b]
            .iter()
            .map(|p| p.distance(c))
            .fold(0.0, f32::max)
            + 24.0;
        let to = self.player - c;
        let (l, a) = (to.length(), to.y.atan2(to.x));
        let mut through = 0;
        let slow = self.horizon();
        for f in self.nova.fronts.iter_mut() {
            f.r += f.v * dt * slow.map_or(1.0, |(_, rim)| dilation(rim, f.r));
            for g in f.gaps.iter_mut() {
                g.0 += f.spin * dt;
            }
            if !f.past && (if f.v > 0.0 { f.r > l + f.w } else { f.r < l - f.w }) {
                f.past = true;
                through += 1;
            }
        }
        let least = slow.map_or(12.0, |(_, rim)| rim + 3.0);
        self.nova.fronts.retain(|f| f.r < far && f.r > least);
        if through > 0 && self.alive && self.invuln <= 0.0 && self.mode == Mode::Play {
            // pasaste por el hueco
            self.charge_pulse(0.10 * self.run.resonance);
            self.chain += 4.0;
            self.chain_t = 3.0;
            self.spawn_gems(self.player - dir_or(to, Vec2::X) * 10.0, 3);
            self.snd(Sfx::Graze);
        }
        let _ = a;
    }

    /// El Pulso abre un hueco delante de ti.
    pub fn nova_pulse(&mut self) {
        let to = self.player - self.nova.core;
        let a = to.y.atan2(to.x);
        let l = to.length().max(20.0);
        for f in self.nova.fronts.iter_mut() {
            f.gaps.push((a, (120.0 / l).min(0.9)));
        }
    }

    // ───────────────────────── núcleos ─────────────────────────

    fn update_nuclei(&mut self, dt: f32) {
        if self.nova.nuclei.is_empty() {
            return;
        }
        let act = self.nova.act;
        let c = self.nova.core;
        let round = self.nova.round();
        let b = self.bounds;
        let n = self.nova.nuclei.len();
        let falling = self.nova.shell >= 5 && !round;
        let mut push = vec![Vec2::ZERO; n];
        for i in 0..n {
            for j in 0..n {
                let (p, q) = (&self.nova.nuclei[i], &self.nova.nuclei[j]);
                if i == j || p.kind != q.kind || p.kind >= AU {
                    continue;
                }
                let d = q.pos - p.pos;
                let l = d.length().max(1.0);
                if l < 150.0 {
                    push[i] += d / l * 62.0;
                }
            }
        }
        for (i, k) in self.nova.nuclei.iter_mut().enumerate() {
            k.t += dt;
            k.hit -= dt;
            k.vel += push[i] * dt;
            let drift = if act == Act::Fall {
                dir_or(c - k.pos, Vec2::X) * 190.0
            } else if round {
                let d = dir_or(k.pos - c, Vec2::X);
                let side = rot(d, PI * 0.5);
                if k.card {
                    // el oro se queda girando a tu alcance
                    let r = k.pos.distance(c);
                    side * 52.0 + d * ((82.0 - r) * 0.8)
                } else {
                    d * 42.0 + side * 16.0
                }
            } else if falling {
                vec2(88.0, 0.0)
            } else {
                vec2(-52.0, (k.t * 1.7 + i as f32).sin() * 5.0)
            };
            k.vel += (drift - k.vel) * (1.0 - (-1.1 * dt).exp());
            k.pos += k.vel * dt;
        }
        // dos iguales que se tocan son otra cosa
        let mut born = Vec::new();
        let mut i = 0;
        while i < self.nova.nuclei.len() {
            let mut joined = false;
            for j in (i + 1)..self.nova.nuclei.len() {
                let (p, q) = (&self.nova.nuclei[i], &self.nova.nuclei[j]);
                let top = if round { AU } else { SHELLS - 1 };
                if p.kind == q.kind && p.kind < top && p.pos.distance(q.pos) < size(p.kind) * 1.75 {
                    let kind = if p.kind == 6 { AU } else { p.kind + 1 };
                    born.push((kind, (p.pos + q.pos) * 0.5, (p.vel + q.vel) * 0.5));
                    self.nova.nuclei.swap_remove(j);
                    self.nova.nuclei.swap_remove(i);
                    joined = true;
                    break;
                }
            }
            if !joined {
                i += 1;
            }
        }
        for (kind, p, v) in born {
            self.fuse(kind, p, v);
        }
        self.nova.nuclei.retain(|k| {
            let m = size(k.kind) + 26.0;
            let inside = k.pos.x > -m && k.pos.x < b.x + m + 30.0 && k.pos.y > -m && k.pos.y < b.y + m;
            let eaten = act == Act::Fall && k.pos.distance(c) < 12.0;
            inside && !eaten && !(k.card && k.t > 17.0)
        });
    }

    /// Nace un elemento más pesado: la energía que sobra sale en un anillo.
    fn fuse(&mut self, kind: usize, p: Vec2, v: Vec2) {
        self.nova.fused += 1;
        self.nucleus(kind, p, v);
        let g = SHELL[kind].glow;
        self.push_wave(p, 1.6, 260.0);
        self.flash_light(p, g, 120.0, 2.6, 0.4);
        self.ring_fx(p, 130.0, 0.45, if kind == AU { Ramp::Gold } else { Ramp::Steel });
        self.parts.burst(p, Ramp::Gold, 24, 130.0, 0.5);
        self.shake = self.shake.max(3.0);
        self.snd(Sfx::Fuse);
        let s = if kind == AU {
            "¡ORO!".to_string()
        } else {
            format!(
                "{} + {} = {}",
                SHELL[kind - 1].sym,
                SHELL[kind - 1].sym,
                SHELL[kind].sym
            )
        };
        self.float_text(p - vec2(0.0, size(kind) + 6.0), s, Ramp::Gold);
        // el hierro ya no suelta nada
        if kind < SHELLS - 1 {
            self.shot_ring(p, 5 + kind, 50.0, if kind < 2 { ShotKind::Dot } else { ShotKind::Orb });
        }
        if self.nova.fused == 1 {
            self.tip = Some((
                "DOS IGUALES SE FUNDEN".into(),
                "RÓMPELOS ANTES, O DEJA QUE CREZCAN: VALEN MÁS".into(),
                6.0,
            ));
        }
        // la explosión también les pega a las naves de alrededor
        for fi in (0..self.foes.len()).rev() {
            let q = self.foes[fi].ship.pos;
            if q.distance(p) < 40.0 + self.foes[fi].ship.reach * 0.5 {
                self.foe_hit(fi, q, 5.0 + 2.0 * kind as f32, q - p);
            }
        }
    }

    pub fn nova_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(i) = self
            .nova
            .nuclei
            .iter()
            .position(|k| k.pos.distance(p) < size(k.kind) + r)
        else {
            return false;
        };
        let k = &mut self.nova.nuclei[i];
        if k.kind == 6 {
            // el hierro se traga lo que le tires
            k.vel += dir_or(k.pos - p, Vec2::X) * 1.5;
            self.parts.burst(p, Ramp::Steel, 2, 60.0, 0.15);
            return true;
        }
        k.hp -= dmg;
        k.hit = 0.05;
        self.parts.burst(p, Ramp::Gold, 2, 70.0, 0.2);
        if k.hp <= 0.0 {
            let k = self.nova.nuclei.swap_remove(i);
            self.split_atom(k);
        }
        true
    }

    fn split_atom(&mut self, k: Nucleus) {
        let ramp = [
            Ramp::Fire,
            Ramp::Gold,
            Ramp::Steel,
            Ramp::Magenta,
            Ramp::Cyan,
            Ramp::Steel,
            Ramp::Steel,
            Ramp::Gold,
        ][k.kind];
        self.boom(k.pos, 4.0 + k.kind as f32, ramp);
        self.spawn_gems(k.pos, 2 + 2 * k.kind as u32);
        self.add_score(80 * (k.kind as u64 + 1) * (k.kind as u64 + 1), k.pos, true);
        self.charge_pulse(0.02 + 0.015 * k.kind as f32);
        if k.kind == AU {
            self.spawn_gems(k.pos, 16);
            self.snd(Sfx::Fusion);
            self.flash_light(k.pos, vec3(1.0, 0.85, 0.35), 200.0, 3.0, 0.7);
        }
        if k.card {
            self.drop_card(k.pos);
        }
    }

    pub fn nova_touch(&self, p: Vec2) -> bool {
        let n = &self.nova;
        if n.nuclei
            .iter()
            .any(|k| k.t > 0.25 && k.pos.distance(p) < size(k.kind) * 0.85 + hitbox())
        {
            return true;
        }
        if n.fronts.is_empty() {
            return false;
        }
        let d = p - n.core;
        let (l, a) = (d.length(), d.y.atan2(d.x));
        n.fronts
            .iter()
            .any(|f| (l - f.r).abs() < f.w * 0.5 + hitbox() && !f.open(a))
    }

    /// El anillo del Pulso alcanza a los núcleos.
    pub fn nova_band(&mut self, c: Vec2, r0: f32, r1: f32) {
        let mut dead = Vec::new();
        for (i, k) in self.nova.nuclei.iter_mut().enumerate() {
            let d = k.pos.distance(c);
            if d >= r0 - 6.0 && d < r1 + 6.0 {
                k.hp -= if k.kind == 6 { 999.0 } else { 16.0 };
                k.hit = 0.1;
                if k.hp <= 0.0 {
                    dead.push(i);
                }
            }
        }
        for i in dead.into_iter().rev() {
            let k = self.nova.nuclei.swap_remove(i);
            self.split_atom(k);
        }
    }

    /// Riesgo de estar en `p` dentro de `t` segundos (para el piloto automático).
    pub fn nova_risk(&self, p: Vec2, t: f32) -> f32 {
        let n = &self.nova;
        let d = p - n.core;
        let (l, a) = (d.length(), d.y.atan2(d.x));
        let mut c = 0.0;
        let slow = self.horizon();
        for f in &n.fronts {
            let k = slow.map_or(1.0, |(_, rim)| dilation(rim, f.r));
            let off = (l - f.r - f.v * t * k).abs();
            let shut = f
                .gaps
                .iter()
                .map(|(g, h)| (turn(*g + f.spin * t, a).abs() - h).max(0.0) * l)
                .fold(f32::MAX, f32::min);
            if off < 34.0 {
                c += (shut / 14.0).min(3.0) * (1.0 - off / 34.0) * 2.0;
                if off < 6.0 && shut > 0.0 {
                    c += 8.0;
                }
            }
        }
        for k in &n.nuclei {
            let q = (k.pos + k.vel * t).distance(p) - size(k.kind);
            c += if q < 4.0 { 10.0 } else { (1.0 - q / 18.0).max(0.0) * 2.0 };
        }
        if n.sweep != 0.0 && n.lamp.1 > 0.05 {
            // los haces: mejor adelante de ellos que atrás
            let arms = 2.0 * n.lamp.2;
            let step = TAU / arms;
            let rel = (a - (n.lamp.0 + n.sweep * t)).rem_euclid(step);
            let near = rel.min(step - rel) * l;
            c += (1.0 - near / 26.0).max(0.0) * 9.0;
        }
        c
    }

    /// Solo con PULSO_DEBUG: pasa a lo que sigue.
    pub fn debug_nova(&mut self) {
        match self.nova.act {
            Act::Shells => {
                let k = (self.nova.shell + 1).clamp(0, SHELLS as i32 - 1) as usize;
                self.nova.core.x = self.nova_mark() + radius(k) + 6.0;
                self.stage = Stage::Waves;
            }
            Act::Iron => self.nova.t = 9.0,
            Act::Orbit => self.nova.t = self.nova.t.max(self.nova.orbit_len),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El shader tiene los radios escritos a mano: tienen que ser estos mismos.
    #[test]
    fn las_capas_del_shader_son_las_del_juego() {
        for k in 0..SHELLS {
            let r = radius(k);
            let s = format!("rr > {r:.1}");
            assert!(FLOOR_FRAG.contains(&s), "falta «{s}» en el shader");
            let g = SHELL[k].glow;
            let n = |x: f32| {
                if x == 1.0 {
                    "1.0".to_string()
                } else {
                    format!("{x:.2}")
                }
            };
            let c = format!("e = vec3({}, {}, {})", n(g.x), n(g.y), n(g.z));
            assert!(FLOOR_FRAG.contains(&c), "falta «{c}» en el shader");
        }
        assert_eq!(radius(SHELLS), 0.0);
    }

    #[test]
    fn los_huecos_dan_la_vuelta() {
        let f = Front {
            r: 50.0,
            v: 1.0,
            w: 4.0,
            gaps: vec![(PI - 0.05, 0.2)],
            spin: 0.0,
            tone: 0,
            past: false,
        };
        assert!(f.open(-PI + 0.05) && f.open(PI - 0.1) && !f.open(0.0) && !f.open(PI - 0.4));
        assert!((turn(0.1, -0.1) + 0.2).abs() < 1e-5 && turn(-3.0, 3.0) < 0.0);
    }
}
