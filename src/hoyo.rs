//! Dentro de un agujero negro.
//!
//! Es lo contrario de la supernova: allá todo sale del centro, aquí todo cae hacia él.
//!
//! * **El disco.** Vuelas pegado al agujero y tu nave apunta hacia afuera. Cerca del horizonte el
//!   tiempo va más lento (con la fórmula de verdad): las balas que caen se frenan y quedan casi
//!   congeladas en el borde. Mientras tanto, afuera corren los años.
//! * **El horizonte.** Crece hasta tragarte. El universo entero se queda en una ventana redonda
//!   del tamaño de una moneda.
//! * **Adentro.** Un embudo forrado con todos los escenarios. El espacio y el tiempo cambian de
//!   papel: acercarte al centro es ir al futuro y alejarte es volver al pasado. Si retrocedes,
//!   las balas regresan por donde vinieron.
//! * **La singularidad** (`maw.rs`) escupe lo que se tragó: recuerda los escenarios que ya
//!   cruzaste. Las balas que le devuelves le duelen.
//! * **Afuera** pasaron miles de años: el linaje siguió criando sin ti.

use crate::acontecimientos::Sun;
use crate::dentro::{Nest, Trip, Zoom};
use crate::eclipse::Dark;
use crate::eventos::Meteor;
use crate::forja::Muzzle;
use crate::gfx::*;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::naves::*;
use crate::nova::{Act, Front, Nova};
use crate::patron::invent;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Radio de la sombra mientras estás en el disco (píxeles del mundo).
pub const RIM: f32 = 26.0;
/// Segundos de cada parte.
pub const DISK_LEN: f32 = 26.0;
const EDGE_LEN: f32 = 4.6;
const CROSS_LEN: f32 = 3.4;
pub const INSIDE_LEN: f32 = 24.0;
/// Vida con la que nace una bala: si al retroceder pasa de aquí, todavía no existía.
const NEWBORN: f32 = 7.0;
/// Foto de lo que se quedó afuera.
pub const OUTSIDE: usize = 3;

/// Grumo del disco: gas al rojo blanco que da vueltas.
pub struct Clump {
    pub a: f32,
    pub r: f32,
    pub size: f32,
    pub hp: f32,
    pub hit: f32,
    pub t: f32,
}

impl Clump {
    /// Vueltas a la Kepler: más rápido mientras más adentro.
    pub fn spin(&self) -> f32 {
        -0.62 * (90.0 / self.r.max(20.0)).powf(1.5)
    }
}

#[derive(Default)]
pub struct Hoyo {
    /// Radio de la sombra.
    pub rim: f32,
    /// Cuánto se corrió la luz al rojo.
    pub red: f32,
    /// Años que han pasado afuera.
    pub years: f64,
    /// A qué paso va el tiempo del mundo: 1 normal, 0 quieto, negativo hacia atrás.
    pub tempo: f32,
    /// Lo mismo, suavizado, para los efectos (0..1).
    pub back: f32,
    pub clumps: Vec<Clump>,
    /// Escenario de cada tajada del embudo.
    pub past: [f32; 6],
    /// La ventana al universo: centro (0..1) y radio en píxeles de la pantalla.
    pub eye: Vec2,
    pub eye_r: f32,
    /// Una nave que cayó hace siglos y sigue ahí: en qué ángulo está.
    pub relic: Option<f32>,
    /// Cuánto llevas sacada a la oscura (0..1), y si la sacaste en esta visita.
    pub tug: f32,
    pub freed: bool,
    fling: (Vec2, f32),
    /// Ya le mostró cómo funciona el tiempo.
    pub learned: f32,
    recall: usize,
}

/// Qué tan rápido corre el tiempo a la distancia `r` de un horizonte de radio `rim`.
pub fn dilation(rim: f32, r: f32) -> f32 {
    (1.0 - rim * 0.96 / r.max(1.0)).max(0.0).sqrt().max(0.05)
}

/// Cuánto tiempo es, en palabras.
pub fn span(years: f64) -> String {
    let days = years * 365.25;
    if days < 2.0 {
        format!("{:.0} HORAS", (days * 24.0).max(1.0))
    } else if years < 2.0 {
        format!("{days:.0} DÍAS")
    } else if years < 1.0e6 {
        format!("{} AÑOS", fmt_num(years as u64))
    } else {
        let n = format!("{:.1}", years / 1.0e6);
        let n = if english() { n } else { n.replace('.', ",") };
        format!("{n} MILLONES DE AÑOS")
    }
}

fn every(t: f32, dt: f32, step: f32, from: f32) -> bool {
    dt > 0.0 && t >= from && ((t - from) / step).floor() != ((t - dt - from) / step).floor()
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Game {
    pub fn in_hole(&self) -> bool {
        self.run.zone == Zone::Hole
    }

    /// ¿Estás en uno de los escenarios que giran alrededor de un centro?
    pub fn centered(&self) -> bool {
        self.in_nova() || self.in_hole()
    }

    /// Lo que necesita el shader del suelo.
    pub fn hole_uniforms(&self) -> (Vec4, Vec4) {
        let h = &self.hole;
        let c = self.nova.core;
        if self.hole_deep() {
            (
                vec4(c.x, c.y, 1.0, self.nova.flow),
                vec4(0.0, 0.0, h.back, self.nova.glow),
            )
        } else {
            // mientras se cae desde el espacio, el disco es el mismo que se ve allá
            let falling = self.nest.zoom.is_some();
            let t = if falling { self.time } else { self.nova.flow };
            (vec4(c.x, c.y, 0.0, t), vec4(h.rim, h.red, 0.0, self.nova.glow))
        }
    }

    /// El horizonte, mientras estés del lado de afuera: (centro, radio).
    pub fn horizon(&self) -> Option<(Vec2, f32)> {
        (self.in_hole() && !self.hole_deep() && self.mode == Mode::Play).then_some((self.nova.core, self.hole.rim))
    }

    /// ¿Ya cruzaste el horizonte?
    pub fn hole_deep(&self) -> bool {
        matches!(self.nova.act, Act::Cross | Act::Inside | Act::Maw | Act::Out)
    }

    pub fn start_hole(&mut self) {
        let mut past: Vec<f32> = Vec::new();
        let seen = self
            .run
            .visited
            .iter()
            .filter(|z| !matches!(z, Zone::Nova | Zone::Hole));
        let rest = [
            Zone::Corona,
            Zone::Crystal,
            Zone::Rust,
            Zone::Station,
            Zone::Coral,
            Zone::Heart,
        ];
        for z in seen.chain(rest.iter()) {
            if !past.contains(&z.id()) && past.len() < 6 {
                past.push(z.id());
            }
        }
        past.resize(6, Zone::Heart.id());
        // los que ya cruzaste no quedan todos juntos
        past.swap(1, 4);
        self.nova = Nova::default();
        self.nova.act = Act::Disk;
        self.nova.core = self.bounds * 0.5;
        self.nova.glow = 1.0;
        self.hole = Hoyo {
            rim: RIM,
            years: 0.002,
            tempo: 1.0,
            past: std::array::from_fn(|i| past[i]),
            ..Default::default()
        };
        self.run.mind.say("MIENTRAS CAES, AFUERA PASAN LOS AÑOS. YO TE ESPERO.");
        self.note("agujero negro");
    }

    /// A qué paso corre el tiempo del mundo. Lo llama `update` antes que nada.
    pub fn hole_tempo(&mut self, dt: f32) -> f32 {
        if !self.in_hole() {
            return 1.0;
        }
        let ruled = matches!(self.nova.act, Act::Inside | Act::Maw) && self.alive && self.nova.t > 0.4;
        let want = if ruled {
            let out = dir_or(self.player - self.nova.core, Vec2::X);
            // hacia el centro, el futuro; hacia afuera, el pasado
            (0.72 - self.pvel.dot(out) / 62.0).clamp(-1.35, 1.8)
        } else {
            1.0
        };
        let want = self.duo_hole_clock(want, ruled);
        let h = &mut self.hole;
        h.tempo += (want - h.tempo) * (1.0 - (-9.0 * dt).exp());
        let back = if h.tempo < 0.0 { 1.0 } else { 0.0 };
        h.back += (back - h.back) * (1.0 - (-10.0 * dt).exp());
        h.tempo
    }

    /// Una vez por cuadro mientras estés aquí. `dt` es tiempo del mundo: adentro puede ser cero.
    pub fn update_hole(&mut self, dt: f32, pdt: f32) {
        self.nova.core = self.bounds * 0.5;
        self.nova.t += dt;
        self.scroll_speed = 0.0;
        let t = self.nova.t;
        match self.nova.act {
            Act::Disk => self.disk(t, dt, pdt),
            Act::Edge => self.edge(t, dt, pdt),
            Act::Cross => self.cross(t),
            Act::Inside => {
                self.funnel(dt, pdt);
                if self.stage == Stage::Waves {
                    self.inside_hole_script(t, dt);
                }
            }
            Act::Maw => {
                self.funnel(dt, pdt);
                if self.stage == Stage::Boss {
                    self.maw_script(dt);
                }
            }
            Act::Out => self.white_hole(t, dt),
            _ => {}
        }
        self.update_clumps(dt);
        self.update_fronts(dt);
        self.aim_ship(pdt);
    }

    // ───────────────────────── el disco ─────────────────────────

    fn disk(&mut self, t: f32, dt: f32, pdt: f32) {
        let c = self.nova.core;
        let b = self.bounds;
        if t <= dt * 1.5 {
            self.nova.flow = self.time;
        }
        self.nova.flow += dt;
        let bs = self.bspeed();
        let far = b.length() * 0.5 + 16.0;
        let r = self.player.distance(c);
        let k = dilation(self.hole.rim, r);
        self.hole.years *= f64::from(((0.20 + 0.95 * (1.0 - k)) * dt).exp());
        // mientras la sacas, el agujero jala más: no la quiere soltar
        let grip = 1.0 + 0.9 * self.hole.tug;
        self.orbit_pull(pdt, (6.0 + 560.0 / r.max(20.0)) * grip);
        if self.stage != Stage::Waves {
            return;
        }
        let late = t > DISK_LEN - 4.0;
        if every(t, dt, 5.2, 0.4) && self.hole.clumps.len() < 6 && !late {
            let size = gen_range(4.0, 6.5);
            self.hole.clumps.push(Clump {
                a: gen_range(0.0, TAU),
                r: [66.0, 96.0, 128.0][(t / 5.2) as usize % 3] + gen_range(-6.0, 6.0),
                size,
                hp: size * 2.4 * self.run.toughness(),
                hit: 0.0,
                t: 0.0,
            });
        }
        if every(t, dt, 5.4, 1.4) && !late {
            self.falling_wing(far);
        }
        if every(t, dt, 6.2, 4.2) && !late {
            // ondas gravitacionales: vienen de afuera y se cierran sobre ti
            let mut f = Front::ring(3, (0.42 - 0.012 * self.run.climb()).max(0.30), -56.0 * bs, 0.0, 2);
            f.r = far;
            f.spin = [0.14, -0.14, 0.0][gen_range(0, 3)];
            self.nova.fronts.push(f);
            self.snd(Sfx::Whoosh);
            self.push_wave(c, 1.4, 260.0);
        }
        if every(t, dt, 1.15, 0.9) && !late {
            // escombros que caen girando
            let a = gen_range(0.0, TAU);
            let d = Vec2::from_angle(a);
            let side = rot(d, -PI * 0.5);
            let v = -d * gen_range(34.0, 52.0) * bs + side * gen_range(16.0, 40.0);
            self.meteors.push(Meteor::new(c + d * far, v, gen_range(0, 2) as u8));
        }
        if every(t, dt, 1000.0, 8.0) {
            let d = dir_or(self.player - c, Vec2::NEG_X);
            self.drop_cycle(c + d * 128.0);
        }
        // la oscura aparece antes: hay que atreverse a ir por ella
        let when = if self.run.dark == Dark::Falling { 6.5 } else { 11.5 };
        if every(t, dt, 1000.0, when) && !self.hole.freed {
            let d = self.player - c;
            self.hole.relic = Some(d.y.atan2(d.x) + PI * 0.7);
            if self.run.dark == Dark::Falling && !self.duo_on() {
                // un acercamiento que cuenta qué le pasó
                self.begin_gaze(crate::mirada::Sight::Fallen);
            }
            self.tip = Some(if self.run.dark == Dark::Falling {
                (
                    "UNA NAVE OSCURA, CONGELADA EN EL BORDE".into(),
                    "ERES TÚ. QUÉDATE A SU LADO HASTA SACARLA".into(),
                    8.0,
                )
            } else {
                (
                    "UNA NAVE CONGELADA EN EL BORDE".into(),
                    "CAYÓ HACE SIGLOS Y SIGUE AHÍ. TIENE UNA TARJETA".into(),
                    7.0,
                )
            });
            self.snd(Sfx::Star);
        }
        if self.run.dark == Dark::Falling {
            self.pull_out_dark(dt, pdt);
        } else if let Some(a) = &mut self.hole.relic {
            *a -= 0.10 * dt;
            let q = c + Vec2::from_angle(*a) * (self.hole.rim + 15.0);
            if self.alive && q.distance(self.player) < 15.0 {
                self.hole.relic = None;
                self.drop_card(self.player);
                self.ring_fx(q, 90.0, 0.5, Ramp::Gold);
                self.snd(Sfx::Fusion);
            }
        }
        // si la estás sacando, el horizonte espera
        if t > DISK_LEN && self.hole.tug <= 0.0 {
            self.start_edge();
        }
    }

    /// La caída libre: hay que estar corrigiendo todo el tiempo. Si tocas la sombra, sales
    /// rebotado con un golpe.
    fn orbit_pull(&mut self, pdt: f32, pull: f32) {
        if !self.alive {
            return;
        }
        let c = self.nova.core;
        let d = self.player - c;
        let r = d.length();
        let out = dir_or(d, Vec2::NEG_X);
        if self.hole.fling.1 > 0.0 {
            self.hole.fling.1 -= pdt;
            self.player += self.hole.fling.0 * 230.0 * (self.hole.fling.1 / 0.5).max(0.0) * pdt;
        } else {
            self.player -= out * pull * pdt;
        }
        if r < self.hole.rim + 6.0 {
            self.hole.fling = (out, 0.5);
            self.player = c + out * (self.hole.rim + 7.0);
            self.hurt_by(crate::flaqueza::Blow::Fire);
        }
    }

    /// Naves que caen en espiral desde el borde.
    fn falling_wing(&mut self, far: f32) {
        let tier = self.run.tier();
        let c = self.nova.core;
        let (root, _) = generate(tier * 0.65, false);
        let theme = Theme::random();
        let n = (3 + (tier * 0.5) as usize).min(6);
        let a0 = gen_range(0.0, TAU);
        let hard = self.run.toughness();
        // a veces llegan de todos lados, a veces en fila
        let gap = if gen_range(0, 2) == 0 { TAU / n as f32 } else { 0.24 };
        for i in 0..n {
            let mut s = Ship::new(root.clone(), Class::Common, theme, c);
            s.spawn = 0.0;
            scale_hp(&mut s.root, hard);
            let mut f = Foe::new(
                s,
                Path::Infall {
                    a: a0 + i as f32 * gap,
                    r: far + if gap < 0.3 { i as f32 * 9.0 } else { 0.0 },
                    w: -0.30,
                    v: 21.0,
                },
                Role::Grunt,
            );
            f.fire = gen_range(1.4, 3.0);
            self.foes.push(f);
        }
    }

    fn update_clumps(&mut self, dt: f32) {
        let rim = self.hole.rim;
        for k in self.hole.clumps.iter_mut() {
            k.t += dt;
            k.hit -= dt;
            k.a += k.spin() * dilation(rim, k.r) * dt;
            k.r -= 0.9 * dt;
        }
        self.hole.clumps.retain(|k| k.hp > 0.0 && k.r > rim + 5.0 && k.t < 60.0);
    }

    // ───────────────────────── el horizonte ─────────────────────────

    fn start_edge(&mut self) {
        self.note("cruza el horizonte");
        self.nova.act = Act::Edge;
        self.nova.t = 0.0;
        if self.hole.relic.take().is_some() && self.run.dark == Dark::Falling {
            self.run.mind.say("ESA SE QUEDA CONMIGO.");
        }
        self.nova.fronts.clear();
        for f in self.foes.iter_mut() {
            f.path = Path::Sink { v: 10.0 };
        }
        // la foto de lo que dejas atrás
        self.nest.snap = Some(OUTSIDE);
        self.banners.clear();
        self.banner("HORIZONTE DE SUCESOS", "DE AQUÍ NO SALE NI LA LUZ", Ramp::Red);
        self.snd(Sfx::Collapse);
        self.run.mind.blink();
    }

    fn edge(&mut self, t: f32, dt: f32, pdt: f32) {
        let u = (t / EDGE_LEN).min(1.0);
        let c = self.nova.core;
        let b = self.bounds;
        self.nova.flow += dt * (1.0 - 0.8 * u);
        self.hole.rim = RIM + 44.0 * smooth(0.0, 0.62, u) + b.length() * 0.62 * ((u - 0.58) / 0.42).max(0.0).powf(2.2);
        self.hole.red = smooth(0.0, 0.75, u);
        self.hole.years *= f64::from((1.85 * dt).exp());
        self.invuln = self.invuln.max(0.3);
        self.fx.focus = c;
        self.shake = self.shake.max(2.0 * u);
        self.nova.pull = u;
        if self.alive {
            let d = self.player - c;
            let l = d.length().max(1.0);
            let v = 10.0 + 120.0 * u * u;
            // te arrastra, pero la sombra te alcanza a ti, no tú a ella
            let to = (l - v * pdt).max((self.hole.rim * 0.7).min(130.0));
            self.player = c + d / l * to;
        }
        self.ebullets.retain(|e| e.pos.distance(c) > self.hole.rim);
        self.gems.retain(|g| g.pos.distance(c) > 8.0);
        self.meteors.retain(|m| m.pos.distance(c) > 14.0);
        if u >= 1.0 {
            self.nova.act = Act::Cross;
            self.nova.t = 0.0;
            self.nova.glow = 0.0;
            self.nova.pull = 0.0;
            self.nova.flow = 0.0;
            self.hole.eye = vec2(0.5, 0.5);
            self.hole.eye_r = 0.0;
            self.hole.clumps.clear();
            self.foes.clear();
            self.ebullets.clear();
            self.bullets.clear();
            self.missiles.clear();
            self.meteors.clear();
            self.beams.clear();
            self.pending.clear();
            self.parts.list.clear();
            self.rings.clear();
            self.waves.clear();
            self.debris.clear();
            self.banners.clear();
            self.texts.clear();
            self.shake = 0.0;
            self.fx.swirl = 0.0;
            self.fx.rush = 0.0;
            self.fx.trail = 0.0;
            let d = dir_or(self.player - c, Vec2::NEG_X);
            self.player = c + d * (b.y * 0.36);
            self.pvel = Vec2::ZERO;
        }
    }

    /// Dónde se queda la ventana al universo.
    fn eye_home(&self) -> Vec2 {
        let s = self.screen;
        vec2(20.0 + self.inset(), s.y - 33.0) / s
    }

    fn cross(&mut self, t: f32) {
        self.invuln = self.invuln.max(0.4);
        let u = (t / CROSS_LEN).min(1.0);
        self.nova.glow = smooth(0.30, 0.95, u);
        self.nova.flow += 170.0 * (1.0 - u).max(0.2) / 60.0;
        // el universo se encoge
        let k = smooth(0.12, 0.92, u);
        let big = self.screen.y * 0.46;
        self.hole.eye_r = if t < 0.25 {
            0.0
        } else {
            big * (1.0 - k).powf(1.8) + 12.0
        } * smooth(0.25, 0.6, t);
        let j = smooth(0.45, 0.95, u);
        self.hole.eye = vec2(0.5, 0.5).lerp(self.eye_home(), j);
        if t >= 0.35 && t - 1.0 / 60.0 < 0.35 && self.run.mind.voice.is_none() {
            self.run.mind.say("ESE PUNTO ES TODO LO QUE EXISTE. DESPÍDETE.");
        }
        if u >= 1.0 {
            self.nova.act = Act::Inside;
            self.nova.t = 0.0;
            self.invuln = self.invuln.max(1.6);
            self.hole.tempo = 0.6;
            self.banner("ADENTRO", "HACIA EL CENTRO ESTÁ EL FUTURO", Ramp::Magenta);
            self.tip = Some((
                "ALÉJATE DEL CENTRO Y EL TIEMPO REGRESA".into(),
                "LAS BALAS SE DEVUELVEN POR DONDE VINIERON".into(),
                8.0,
            ));
            self.snd(Sfx::Slam);
        }
    }

    // ───────────────────────── adentro ─────────────────────────

    /// El embudo te lleva: quedarte quieto también es avanzar.
    fn funnel(&mut self, dt: f32, pdt: f32) {
        let c = self.nova.core;
        self.nova.flow += 64.0 * dt;
        self.nova.glow += (1.0 - self.nova.glow) * (1.0 - (-2.0 * pdt).exp());
        self.hole.eye = self.eye_home();
        self.hole.eye_r = 12.0;
        self.hole.years *= f64::from((0.05 * dt).exp());
        if self.alive {
            let d = self.player - c;
            let r = d.length();
            let out = dir_or(d, Vec2::NEG_X);
            self.player -= out * (13.0 + 8.0 * self.nova.pull) * pdt;
            let least = 30.0 + if self.boss.is_some() { 14.0 } else { 0.0 };
            if r < least {
                self.player = c + out * least;
            }
        }
    }

    fn inside_hole_script(&mut self, t: f32, dt: f32) {
        let c = self.nova.core;
        let bs = self.bspeed();
        let lvl = self.run.climb();
        let far = self.bounds.length() * 0.5 + 16.0;
        // brazos de balas que salen del centro
        let on = |a: f32, b: f32| t > a && t < b;
        let arms = if on(1.2, 7.0) {
            2
        } else if on(9.5, 14.5) || on(17.5, 22.5) {
            3
        } else {
            0
        };
        if arms > 0 && every(t, dt, (0.19 - 0.008 * lvl).max(0.12), 0.0) {
            for i in 0..arms {
                let a = t * if arms == 2 { 1.15 } else { -0.95 } + i as f32 * TAU / arms as f32;
                let d = Vec2::from_angle(a);
                let kind = if i == 0 { ShotKind::Orb } else { ShotKind::Dot };
                self.enemy_shot(c + d * 12.0, d * 54.0 * bs, kind);
            }
        }
        if every(t, dt, 4.6, 4.0) && t < INSIDE_LEN - 3.0 {
            // lo que cayó antes que tú sigue cayendo
            let mut f = Front::ring(3, (0.40 - 0.01 * lvl).max(0.29), -60.0 * bs, 0.0, 5);
            f.r = far;
            f.spin = [0.2, -0.2][gen_range(0, 2)];
            self.nova.fronts.push(f);
            self.snd(Sfx::Whoosh);
        }
        if every(t, dt, 8.0, 6.0) && t < INSIDE_LEN - 4.0 {
            self.lost_ships();
        }
        if every(t, dt, 1000.0, 10.0) {
            let d = dir_or(self.player - c, Vec2::NEG_X);
            self.drop_cycle(c + d * 60.0);
        }
        if t > INSIDE_LEN {
            self.nova.act = Act::Maw;
            self.nova.t = 0.0;
            self.stage = Stage::Warning;
            self.stage_t = 0.0;
            self.nova.fronts.clear();
            self.begin_intro();
            self.run.mind.say("AL FONDO DE TODO HAY UN PUNTO CON HAMBRE.");
            self.snd(Sfx::Warning);
            for f in self.foes.iter_mut() {
                f.path = Path::Sink { v: 10.0 };
            }
            let d = dir_or(self.player - c, Vec2::NEG_X);
            if self.hull <= 1 && self.run.lap == 0 {
                self.drop_pickup(c + d * 70.0, crate::mejoras::Boost::Repair);
            } else {
                self.drop_cycle(c + d * 70.0);
            }
        }
    }

    /// Naves de cualquier época dando vueltas en el embudo.
    fn lost_ships(&mut self) {
        let c = self.nova.core;
        let tier = self.run.tier();
        let n = (2 + (tier * 0.5) as usize).min(5);
        let w = if gen_range(0, 2) == 0 { 0.46 } else { -0.46 };
        let a0 = gen_range(0.0, TAU);
        for i in 0..n {
            // cada una de otra época: ninguna se parece
            let class = [Class::Common, Class::Common, Class::Lancer, Class::Bomber][gen_range(0, 4)];
            let (root, _) = forge(class, tier * gen_range(0.5, 0.9), false);
            let mut s = Ship::new(root, class, Theme::random(), c);
            s.spawn = 0.0;
            scale_hp(&mut s.root, self.run.toughness());
            let mut f = Foe::new(
                s,
                Path::Orbit {
                    a: a0 + i as f32 * TAU / n as f32,
                    r: 14.0,
                    goal: gen_range(66.0, 96.0),
                    w,
                    stay: 8.0,
                },
                Role::Grunt,
            );
            f.fire = gen_range(1.6, 3.2);
            self.foes.push(f);
        }
        self.ring_fx(c, 90.0, 0.5, Ramp::Magenta);
        self.snd(Sfx::Grow);
    }

    /// El tiempo va hacia atrás `dt` segundos: todo lo que no eres tú regresa por donde vino.
    pub fn rewind(&mut self, dt: f32) {
        let c = self.nova.core;
        let far = self.bounds.length() * 0.5 + 17.0;
        self.nova.t = (self.nova.t - dt).max(0.5);
        self.nova.flow -= 64.0 * dt;
        self.hole.years *= f64::from((-0.05 * dt).exp());
        self.hole.learned += dt;
        let mut undone = Vec::new();
        self.ebullets.retain_mut(|e| {
            e.pos -= e.vel * dt;
            e.life += dt;
            if e.life > NEWBORN {
                undone.push(e.pos);
                return false;
            }
            true
        });
        let l = self.player.distance(c);
        for f in self.nova.fronts.iter_mut() {
            f.r -= f.v * dt;
            for g in f.gaps.iter_mut() {
                g.0 -= f.spin * dt;
            }
            f.past = if f.v > 0.0 { f.r > l } else { f.r < l };
        }
        self.nova.fronts.retain(|f| f.r < far && f.r > 15.0);
        for m in self.meteors.iter_mut() {
            m.pos -= m.vel * dt;
            m.ang -= m.spin * dt;
        }
        for f in self.foes.iter_mut() {
            f.t -= dt;
            if let Path::Orbit { a, r, w, .. } = &mut f.path {
                *a -= *w * dt;
                f.ship.pos = c + Vec2::from_angle(*a) * *r;
            }
        }
        // las que todavía no habían llegado, dejan de estar
        self.foes.retain(|f| f.t > 0.0 || !matches!(f.path, Path::Orbit { .. }));
        for bm in self.beams.iter_mut() {
            bm.warn += dt;
        }
        self.beams.retain(|b| b.warn < 1.6);
        let mut back = 0;
        for p in undone {
            self.parts.burst(p, Ramp::Cyan, 3, 50.0, 0.25);
            if p.distance(c) < 46.0 {
                back += 1;
            }
        }
        if back > 0 && self.stage == Stage::Boss {
            // se tragó lo que había escupido
            let dmg = 0.5 * back as f32 * self.run.toughness();
            if let Some(mut boss) = self.boss.take() {
                let mut out = std::mem::take(&mut self.boss_out);
                boss.hit(c, 4.0, dmg, &mut out);
                self.boss = Some(boss);
                self.boss_out = out;
            }
            self.snd(Sfx::Reflect);
            self.ring_fx(c, 70.0, 0.3, Ramp::Cyan);
            if self.hole.learned > 0.0 && self.hole.learned < 900.0 {
                self.hole.learned = 1000.0;
                self.float_text(c - vec2(0.0, 44.0), "¡LE DUELE!", Ramp::Cyan);
            }
        }
        if gen_range(0.0, 1.0) < dt * 60.0 {
            // el embudo se llena de lo que vuelve
            let a = gen_range(0.0, TAU);
            let d = Vec2::from_angle(a);
            self.parts
                .spark(c + d * 20.0, d * gen_range(80.0, 160.0), 0.9, 0.0, Ramp::Cyan, 1, true);
        }
    }

    // ───────────────────────── la singularidad ─────────────────────────

    /// Lo que pasa en la pelea además de lo que el jefe hace solo: come, y escupe recuerdos.
    fn maw_script(&mut self, dt: f32) {
        let c = self.nova.core;
        let r = self.boss.as_ref().map_or(20.0, |b| {
            let mut v = Vec::new();
            b.bodies(&mut v);
            v.first().map_or(20.0, |x| x.1)
        });
        // todo lo que llega al centro es comida
        let mut fed = 0.0;
        let mut eaten = Vec::new();
        self.meteors.retain(|m| {
            if m.pos.distance(c) < r + 3.0 {
                fed += 1.0 + m.level as f32;
                eaten.push(m.pos);
                return false;
            }
            true
        });
        if fed > 0.0 {
            if let Some(b) = &mut self.boss {
                b.feed(fed);
            }
            self.snd(Sfx::Heal);
            self.ring_fx(c, 60.0, 0.35, Ramp::Red);
            for p in eaten {
                self.parts.burst(p, Ramp::Red, 8, 60.0, 0.3);
            }
        }
        let t = self.stage_t;
        if every(t, dt, 7.5, 5.0) {
            let level = self.run.tier() + 0.8;
            let beats = invent(level, 0.85);
            self.play(beats, Muzzle::Hub);
            self.ring_fx(c, 90.0, 0.4, Ramp::Magenta);
        }
        if every(t, dt, 11.0, 8.6) {
            self.recall();
        }
    }

    /// Escupe algo de un escenario que ya cruzaste.
    fn recall(&mut self) {
        let c = self.nova.core;
        let b = self.bounds;
        let seen: Vec<Zone> = self
            .run
            .visited
            .iter()
            .copied()
            .filter(|z| !matches!(z, Zone::Hole))
            .collect();
        let all = if seen.is_empty() { OLD.to_vec() } else { seen };
        let z = all[self.hole.recall % all.len()];
        self.hole.recall += 1;
        let far = b.length() * 0.5;
        let ring = |n: usize, r: f32, a0: f32| -> Vec<Vec2> {
            (0..n)
                .map(|i| c + Vec2::from_angle(a0 + i as f32 * TAU / n as f32) * r)
                .collect()
        };
        let a0 = gen_range(0.0, TAU);
        match z {
            Zone::Rust => {
                for p in ring(7, far, a0) {
                    self.meteors.push(Meteor::new(p, dir_or(c - p, Vec2::X) * 62.0, 2));
                }
            }
            Zone::Coral => {
                for p in ring(3, 104.0, a0) {
                    self.jellies.push(Jelly {
                        pos: p,
                        vel: Vec2::ZERO,
                        t: 0.0,
                        hp: 4.0 + self.run.tier() * 2.0,
                        hit: 0.0,
                        beat: gen_range(0.8, 1.8),
                    });
                }
            }
            Zone::Station => {
                for i in 0..3 {
                    let d = Vec2::from_angle(a0 + i as f32 * PI / 3.0);
                    self.beams.push(Beam {
                        a: c - d * far,
                        b: c + d * far,
                        warn: 1.3,
                        life: 1.4,
                        width: 3.0,
                        ramp: Ramp::Red,
                        vel: Vec2::ZERO,
                        gene: 0,
                    });
                }
                self.snd(Sfx::LanceWarn);
            }
            Zone::Crystal => {
                for p in ring(4, 90.0, a0) {
                    self.shards.push(Shard {
                        pos: p,
                        vel: rot(dir_or(p - c, Vec2::X), PI * 0.5) * 36.0,
                        level: 2,
                        hp: 6.0,
                        ang: 0.0,
                        spin: 2.0,
                        hit: 0.0,
                        cd: 2.0,
                    });
                }
            }
            Zone::Corona | Zone::Nova => {
                for p in ring(2, 112.0, a0) {
                    self.x.suns.push(Sun {
                        pos: p,
                        vel: Vec2::ZERO,
                        t: 0.0,
                        hp: 10.0 + self.run.tier() * 3.0,
                        hit: 0.0,
                    });
                }
                self.snd(Sfx::Charge);
            }
            _ => {
                let beats = invent(self.run.tier() + 1.6, 1.0);
                self.play(beats, Muzzle::Hub);
            }
        }
        self.float_text(c - vec2(0.0, 40.0), format!("RECUERDA: {}", z.name()), Ramp::Magenta);
        self.push_wave(c, 1.8, 260.0);
    }

    /// Se evaporó: lo que entraba, sale.
    pub fn hole_ends(&mut self) {
        self.note("se evapora la singularidad");
        self.nova.act = Act::Out;
        self.nova.t = 0.0;
        self.nova.pull = 0.0;
        self.nova.fronts.clear();
        self.meteors.clear();
        self.jellies.clear();
        self.shards.clear();
        self.x.suns.clear();
        self.forge.songs.clear();
        self.hole.tempo = 1.0;
        self.fx.kaleido = 0.0;
        self.invuln = self.invuln.max(4.0);
    }

    fn white_hole(&mut self, t: f32, dt: f32) {
        let c = self.nova.core;
        self.nova.flow -= (60.0 + 260.0 * smooth(0.2, 2.0, t)) * dt;
        self.nova.glow = 1.0 + 0.8 * smooth(0.0, 1.2, t);
        self.hole.eye = self.eye_home();
        self.fx.focus = c;
        for _ in 0..4 {
            let d = Vec2::from_angle(gen_range(0.0, TAU));
            let ramp = [Ramp::Cyan, Ramp::Steel, Ramp::Gold, Ramp::Magenta][gen_range(0, 4)];
            self.parts
                .spark(c + d * 10.0, d * gen_range(90.0, 300.0), 1.2, 0.1, ramp, 1, true);
        }
    }

    /// De vuelta afuera, mucho después.
    pub fn leave_hole(&mut self) {
        let years = self.hole.years;
        self.note(&format!("sale {} despues", span(years)));
        self.nest = Nest::default();
        self.nest.swoop = true;
        self.nest.pin = vec2(0.5, 0.5);
        self.nest.zoom = Some(Zoom {
            trip: Trip::Depart,
            t: 0.0,
            len: 9.0,
        });
        // el linaje tuvo tiempo de sobra
        let size = 7 + (self.run.tier() * 3.0) as u32;
        for _ in 0..2 {
            if let Some(b) = self.run.lin.breed(size.min(30)) {
                self.birth = Some(b);
            }
        }
        self.run.mind.blink();
        self.run.mind.say(if self.birth.is_some() {
            "TE FUISTE UN MOMENTO. MIS HIJAS TUVIERON HIJAS."
        } else {
            "TE FUISTE UN MOMENTO. AQUÍ PASÓ TODO LO DEMÁS."
        });
        self.add_score((years as u64).min(60_000), self.nova.core, false);
        self.snd(Sfx::Dive);
    }

    /// La ventana redonda: centro en la pantalla (0..1), radio en píxeles virtuales, qué tan
    /// derecha se ve la imagen y si muestra la foto (o el espacio en vivo).
    pub fn window(&self) -> Option<(Vec2, f32, f32, bool)> {
        if !self.in_hole() || self.mode != Mode::Play || self.paused {
            return None;
        }
        if self.cine >= 0.3 && self.nest.zoom.is_none() {
            // ahí va el nombre del jefe
            return None;
        }
        let full = self.screen.length() * 0.5 + 2.0;
        match &self.nest.zoom {
            Some(z) if z.trip == Trip::Depart => {
                // la moneda crece hasta volver a ser el universo
                let k = smooth(0.02, 0.30, z.t / z.len);
                let r = 12.0 * (full / 12.0).powf(k);
                let at = self.hole.eye.lerp(vec2(0.5, 0.5), smooth(0.0, 0.16, z.t / z.len));
                Some((at, r, smooth(0.55, 1.0, k), false))
            }
            None if self.hole_deep() && self.hole.eye_r > 0.5 => Some((self.hole.eye, self.hole.eye_r, 0.0, true)),
            _ => None,
        }
    }

    // ───────────────────────── golpes ─────────────────────────

    pub fn hole_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let c = self.nova.core;
        let Some(i) = self
            .hole
            .clumps
            .iter()
            .position(|k| (c + Vec2::from_angle(k.a) * k.r).distance(p) < k.size + r)
        else {
            return false;
        };
        let k = &mut self.hole.clumps[i];
        k.hp -= dmg;
        k.hit = 0.05;
        self.parts.burst(p, Ramp::Fire, 2, 70.0, 0.2);
        if k.hp <= 0.0 {
            let k = self.hole.clumps.swap_remove(i);
            self.boom(p, k.size + 1.0, Ramp::Fire);
            self.spawn_gems(p, 5);
            self.add_score(160, p, true);
        }
        true
    }

    pub fn hole_touch(&self, p: Vec2) -> bool {
        let c = self.nova.core;
        self.hole
            .clumps
            .iter()
            .any(|k| k.t > 0.8 && (c + Vec2::from_angle(k.a) * k.r).distance(p) < k.size * 0.85 + hitbox())
    }

    /// Riesgo de estar en `p` dentro de `t` segundos (para el piloto automático).
    pub fn hole_risk(&self, p: Vec2, t: f32) -> f32 {
        if !self.in_hole() {
            return 0.0;
        }
        let c = self.nova.core;
        let l = p.distance(c);
        let mut k = 0.0;
        if !self.hole_deep() {
            k += (1.0 - (l - self.hole.rim - 8.0) / 22.0).clamp(0.0, 1.0) * 7.0;
        }
        for g in &self.hole.clumps {
            let a = g.a + g.spin() * dilation(self.hole.rim, g.r) * t;
            let q = (c + Vec2::from_angle(a) * g.r).distance(p) - g.size;
            k += if q < 4.0 { 9.0 } else { (1.0 - q / 20.0).max(0.0) * 3.0 };
        }
        k
    }

    pub fn hole_band(&mut self, c: Vec2, r0: f32, r1: f32) {
        let core = self.nova.core;
        let mut pops = Vec::new();
        self.hole.clumps.retain(|k| {
            let q = core + Vec2::from_angle(k.a) * k.r;
            let d = q.distance(c);
            if d >= r0 - 6.0 && d < r1 + 6.0 {
                pops.push(q);
                return false;
            }
            true
        });
        for q in pops {
            self.boom(q, 6.0, Ramp::Fire);
            self.spawn_gems(q, 4);
        }
    }

    /// Solo con PULSO_DEBUG: pasa a lo que sigue.
    pub fn debug_hole(&mut self) {
        match self.nova.act {
            Act::Disk => {
                self.stage = Stage::Waves;
                self.nova.t = self.nova.t.max(DISK_LEN);
            }
            Act::Inside => self.nova.t = self.nova.t.max(INSIDE_LEN),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_tiempo_se_frena_cerca_del_borde() {
        assert!(dilation(RIM, RIM) < 0.25);
        assert!(dilation(RIM, 60.0) > 0.7 && dilation(RIM, 400.0) > 0.95);
        let mut last = 0.0;
        for i in 0..200 {
            let k = dilation(RIM, RIM + i as f32);
            assert!(k >= last);
            last = k;
        }
    }

    #[test]
    fn el_tiempo_en_palabras() {
        set_lang(Lang::Es);
        assert_eq!(span(0.002), "18 HORAS");
        assert_eq!(span(0.5), "183 DÍAS");
        assert_eq!(span(48_213.4), "48 213 AÑOS");
        assert_eq!(span(2_340_000.0), "2,3 MILLONES DE AÑOS");
    }
}
