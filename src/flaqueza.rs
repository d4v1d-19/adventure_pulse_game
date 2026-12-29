//! Qué te pega. El Corazón anota de qué fue cada golpe (láser, bala, roca, choque...) y cuánto
//! rato conviviste con cada cosa. Cuando está seguro de qué te cuesta más, se ensaña: manda más
//! de eso, cada vez de otra forma, y dobla el calendario hacia ahí.
//!
//! Se puede ganar. Cada rato que lo aguantas sin un golpe llena la lección; un golpe la vacía un
//! poco. Si la completas, lo dominaste: te quedas con esa arma y él tiene que buscar otra cosa.
//!
//! Solo cuenta lo que pasó de verdad en esta partida, y se olvida al terminar.

use crate::acontecimientos::Mine;
use crate::eventos::Meteor;
use crate::gfx::*;
use crate::iconos::{self, draw_icon, Icon};
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::mejoras::Upgrade;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// De qué fue un golpe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Blow {
    Shot,
    Beam,
    Rock,
    Mine,
    Crash,
    Wall,
    Bolt,
    Fire,
    Swarm,
    Read,
}

pub const BLOWS: usize = 10;
const ALL: [Blow; BLOWS] = [
    Blow::Shot,
    Blow::Beam,
    Blow::Rock,
    Blow::Mine,
    Blow::Crash,
    Blow::Wall,
    Blow::Bolt,
    Blow::Fire,
    Blow::Swarm,
    Blow::Read,
];

impl Blow {
    pub fn name(self) -> &'static str {
        match self {
            Blow::Shot => "LAS BALAS",
            Blow::Beam => "LOS LÁSERES",
            Blow::Rock => "LAS ROCAS",
            Blow::Mine => "LAS MINAS",
            Blow::Crash => "LOS CHOQUES",
            Blow::Wall => "LOS MUROS",
            Blow::Bolt => "LOS RAYOS",
            Blow::Fire => "EL FUEGO",
            Blow::Swarm => "LOS ENJAMBRES",
            Blow::Read => "MIS LECTURAS",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Blow::Read => "LECTURAS",
            Blow::Fire => "FUEGO",
            b => b.name().split_once(' ').map_or("", |x| x.1),
        }
    }

    /// Lo que te llevas al dominarlo; si ya lo tienes completo, lo segundo.
    fn loot(self) -> [Upgrade; 2] {
        match self {
            Blow::Shot => [Upgrade::Orbit, Upgrade::Resonance],
            Blow::Beam => [Upgrade::SunLance, Upgrade::Power],
            Blow::Rock => [Upgrade::Shrapnel, Upgrade::Power],
            Blow::Mine => [Upgrade::Sentinels, Upgrade::Missiles],
            Blow::Crash => [Upgrade::Shield, Upgrade::Hull],
            Blow::Wall => [Upgrade::Pierce, Upgrade::Ricochet],
            Blow::Bolt => [Upgrade::Arc, Upgrade::Tempest],
            Blow::Fire => [Upgrade::Power, Upgrade::Crit],
            Blow::Swarm => [Upgrade::Hive, Upgrade::Option],
            Blow::Read => [Upgrade::Resonance, Upgrade::DoubleWave],
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Blow::Read => &iconos::HEART,
            b => b.loot()[0].icon(),
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Blow::Beam | Blow::Read => Ramp::Red,
            Blow::Rock | Blow::Fire => Ramp::Fire,
            Blow::Mine | Blow::Wall => Ramp::Gold,
            Blow::Bolt => Ramp::Cyan,
            Blow::Swarm => Ramp::Magenta,
            Blow::Shot | Blow::Crash => Ramp::Steel,
        }
    }

    /// Acontecimientos que son de lo mismo.
    fn events(self) -> &'static [Ev] {
        match self {
            Blow::Shot | Blow::Read => &[Ev::Curtain, Ev::Reflection, Ev::Crossfire],
            Blow::Beam => &[Ev::Lasers, Ev::Miners, Ev::Resonance],
            Blow::Rock => &[Ev::RockRain, Ev::Comets, Ev::Collapse],
            Blow::Mine => &[Ev::Spores, Ev::Suns, Ev::Bloom],
            Blow::Crash => &[Ev::Ambush, Ev::Shoal, Ev::Train],
            Blow::Wall => &[Ev::Gates, Ev::Press, Ev::Crystals],
            Blow::Bolt => &[Ev::Storm, Ev::Plasma],
            Blow::Fire => &[Ev::Eruption, Ev::Flare, Ev::Suns],
            Blow::Swarm => &[Ev::Jellies, Ev::Prisms, Ev::Shoal],
        }
    }
}

/// Lo que cada formación usa para pegar.
fn blow_of(f: Formation) -> Blow {
    match f {
        Formation::Guard(Class::Lancer) => Blow::Beam,
        Formation::Sappers | Formation::Guard(Class::Sapper) => Blow::Mine,
        Formation::Snake | Formation::Pincer | Formation::Serpent => Blow::Crash,
        Formation::Swarm | Formation::Carrier | Formation::Guard(Class::Nest) => Blow::Swarm,
        _ => Blow::Shot,
    }
}

/// Segundos de convivencia sin golpes que completan una lección.
const LESSON: f32 = 24.0;

pub struct Weak {
    /// Golpes de verdad, por causa.
    pub hits: [u32; BLOWS],
    /// Los golpes viejos pesan menos: si mejoras, se nota.
    fresh: [f32; BLOWS],
    /// Segundos que has convivido con cada cosa.
    seen: [f32; BLOWS],
    /// En qué se está ensañando.
    pub focus: Option<Blow>,
    /// Cuánto llevas de la lección (0..1).
    pub lesson: f32,
    pub tamed: Vec<Blow>,
    /// Segundos hasta que vuelva a sacar conclusiones.
    look: f32,
    /// Segundos hasta la próxima clase.
    class_t: f32,
    pub turn: u32,
    /// Destello al avanzar o retroceder.
    pub flash: f32,
}

impl Weak {
    pub fn new() -> Weak {
        Weak {
            hits: [0; BLOWS],
            fresh: [0.0; BLOWS],
            seen: [0.0; BLOWS],
            focus: None,
            lesson: 0.0,
            tamed: Vec::new(),
            look: 26.0,
            class_t: 4.0,
            turn: 0,
            flash: 0.0,
        }
    }

    pub fn total(&self) -> u32 {
        self.hits.iter().sum()
    }

    /// Te pegó algo.
    pub fn hit(&mut self, b: Blow) {
        self.hits[b as usize] += 1;
        self.fresh[b as usize] += 1.0;
        if self.focus == Some(b) {
            self.lesson = (self.lesson - 0.22).max(0.0);
            self.flash = -1.0;
        }
        // un golpe es una buena razón para volver a pensar
        self.look = self.look.min(1.5);
    }

    /// Lo que más te pega para el rato que lo has tenido enfrente.
    pub fn worst(&self) -> Option<Blow> {
        ALL.into_iter()
            .filter(|b| !self.tamed.contains(b) && self.fresh[*b as usize] > 0.6)
            .map(|b| {
                let i = b as usize;
                // dos golpes en poco rato dicen más que dos en media partida
                (b, self.fresh[i] / (10.0 + self.seen[i]).powf(0.4))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }

    /// De más a menos golpes.
    pub fn ranking(&self) -> Vec<(Blow, u32)> {
        let mut v: Vec<(Blow, u32)> = ALL
            .into_iter()
            .map(|b| (b, self.hits[b as usize]))
            .filter(|x| x.1 > 0)
            .collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        v
    }
}

impl Game {
    /// Un golpe del que se sabe la causa.
    pub fn hurt_by(&mut self, b: Blow) {
        self.cause = Some(b);
        self.hurt_player();
        self.cause = None;
    }

    /// Cuánto hay de cada peligro cerca (0..1): para saber con qué estás conviviendo.
    fn present(&self) -> [f32; BLOWS] {
        let mut v = [0.0f32; BLOWS];
        let p = self.player;
        let mut add = |b: Blow, k: f32| v[b as usize] = (v[b as usize] + k).min(1.0);
        for e in &self.ebullets {
            if e.pos.distance_squared(p) < 80.0 * 80.0 {
                add(
                    if e.kind == ShotKind::Fire {
                        Blow::Fire
                    } else {
                        Blow::Shot
                    },
                    0.12,
                );
            }
        }
        for b in &self.beams {
            add(Blow::Beam, if b.active() { 0.6 } else { 0.4 });
        }
        for q in &self.pairs {
            add(Blow::Beam, if q.laser_on() { 0.5 } else { 0.2 });
        }
        for m in &self.meteors {
            add(Blow::Rock, 0.15 + 0.1 * m.level as f32);
        }
        add(Blow::Rock, 0.5 * self.x.comets.len() as f32);
        add(Blow::Mine, 0.16 * self.x.mines.len() as f32);
        add(Blow::Wall, 0.3 * self.blocks.len() as f32);
        add(Blow::Bolt, 0.4 * (self.strikes.len() + self.x.plasma.len()) as f32);
        add(Blow::Fire, 0.3 * (self.globs.len() + self.x.suns.len()) as f32);
        let bugs = self.jellies.len() + self.spores.len() + self.shards.len() + self.x.fish.len() / 4;
        add(Blow::Swarm, 0.2 * bugs as f32);
        add(Blow::Read, self.run.mind.reads.len() as f32);
        for h in &self.hazards {
            add(h.blow, 0.3);
        }
        for f in &self.foes {
            if f.ship.pos.distance_squared(p) < 90.0 * 90.0 {
                add(
                    if f.role == Role::Drone {
                        Blow::Swarm
                    } else {
                        Blow::Crash
                    },
                    0.3,
                );
            }
        }
        v
    }

    pub fn update_weak(&mut self, dt: f32) {
        if !self.alive {
            return;
        }
        let here = self.present();
        let w = &mut self.run.weak;
        for i in 0..BLOWS {
            w.seen[i] += here[i] * dt;
            w.fresh[i] *= 1.0 - dt / 240.0;
        }
        w.flash -= w.flash * (dt * 3.0).min(1.0);
        w.look -= dt;
        match w.focus {
            None if w.look <= 0.0 => {
                w.look = 4.0;
                let total = w.total();
                let pick = w.worst().filter(|b| {
                    let n = w.hits[*b as usize];
                    n >= 2 || (n >= 1 && self.run.time > 80.0)
                });
                if let Some(b) = pick {
                    if self.run.mind.voice.is_none() {
                        self.obsess(b, total);
                    }
                }
            }
            Some(b) => {
                let k = here[b as usize];
                if k > 0.0 && self.invuln <= 0.0 {
                    let was = (w.lesson * 5.0).floor();
                    w.lesson += dt * (0.5 + 0.5 * k) / LESSON;
                    if (w.lesson * 5.0).floor() > was {
                        w.flash = 1.0;
                    }
                }
                w.class_t -= dt;
                if w.lesson >= 1.0 {
                    self.tame(b);
                } else if w.class_t <= 0.0 && self.can_teach() {
                    w_next(&mut self.run.weak);
                    self.teach(b);
                }
            }
            _ => {}
        }
    }

    /// Solo da clases cuando hay oleadas normales y no hay ya demasiado en pantalla.
    fn can_teach(&self) -> bool {
        self.stage == Stage::Waves
            && !self.centered()
            && !self.rift.on()
            && self.nest.depth == 0
            && self.colossus().is_none()
            && self.x.shop.is_none()
            && self.ebullets.len() < 60
            && !self.events.iter().any(|e| matches!(e.kind, Ev::Vista | Ev::Nemesis))
    }

    /// Encontró tu punto débil.
    fn obsess(&mut self, b: Blow, total: u32) {
        let w = &mut self.run.weak;
        let n = w.hits[b as usize];
        w.focus = Some(b);
        w.lesson = 0.0;
        w.class_t = 5.0;
        w.flash = 1.0;
        let say = if n == total {
            format!("LO ÚNICO QUE TE PEGA SON {}. TENGO MÁS.", b.name())
        } else {
            format!("{} DE TUS {total} GOLPES FUERON DE {}. TENGO MÁS.", n, b.short())
        };
        let say = say.replace("SON EL FUEGO", "ES EL FUEGO");
        self.run.mind.say(say);
        self.tip = Some((
            format!("SE ENSAÑA CON {}", b.short()),
            "AGUANTA SIN QUE TE PEGUEN Y TE QUEDAS CON SU ARMA".into(),
            6.0,
        ));
        self.bend_schedule();
        self.note(&format!("se ensaña {b:?}"));
    }

    /// Cambia lo que venía por algo de lo mismo que te cuesta.
    pub fn bend_schedule(&mut self) {
        let Some(b) = self.run.weak.focus else { return };
        let fresh: Vec<Ev> = b
            .events()
            .iter()
            .copied()
            .filter(|e| !self.run.seen.contains(e) && !self.schedule.iter().any(|s| s.1 == *e))
            .collect();
        if fresh.is_empty() {
            return;
        }
        let e = fresh[gen_range(0, fresh.len())];
        let slot = self.schedule.iter_mut().find(|s| {
            !matches!(
                s.1,
                Ev::Elite | Ev::Nemesis | Ev::Colossus | Ev::Vista | Ev::Merchant | Ev::Portal | Ev::Rift
            ) && !b.events().contains(&s.1)
        });
        if let Some(s) = slot {
            s.1 = e;
        }
    }

    /// Lo dominaste.
    fn tame(&mut self, b: Blow) {
        let w = &mut self.run.weak;
        w.focus = None;
        w.lesson = 0.0;
        w.look = 24.0;
        w.tamed.push(b);
        w.fresh[b as usize] = 0.0;
        let count = |u: Upgrade| self.run.taken.iter().filter(|t| **t == u).count();
        let prize = b.loot().into_iter().find(|u| count(*u) < u.max());
        let p = self.player;
        self.slowmo = self.slowmo.max(0.7);
        self.push_wave(p, 2.4, 380.0);
        self.fx.phase(p);
        self.parts.ring(p, b.ramp(), 60, 190.0, 0.8);
        self.ring_fx(p, 150.0, 0.7, b.ramp());
        self.ebullets.clear();
        self.beams.retain(|x| x.active());
        self.snd(Sfx::Fusion);
        self.spawn_gems(p + vec2(26.0, 0.0), 16);
        self.add_score(2500, p, true);
        let verb = if matches!(b, Blow::Fire) {
            "DOMINASTE"
        } else {
            "DOMINASTE A"
        };
        let title = format!("{verb} {}", b.name()).replace("DOMINASTE A L", "DOMINASTE L");
        match prize {
            Some(u) => {
                self.apply_upgrade(u);
                self.banner(title, format!("SU ARMA AHORA ES TUYA: {}", u.name()), Ramp::Gold);
            }
            None => {
                self.drop_card(p + vec2(40.0, 0.0));
                self.banner(title, "ELIGE UNA TARJETA", Ramp::Gold);
            }
        }
        self.run.mind.say(match self.run.weak.tamed.len() {
            1 => "ESO ERA MÍO.",
            2 => "¿TAMBIÉN ESO? VOY A TENER QUE PENSAR MÁS.",
            _ => "YA NO SÉ CON QUÉ PEGARTE.",
        });
        self.note(&format!("dominó {b:?}"));
    }

    /// Una clase: algo hecho con lo que te cuesta. Cambia cada vez y siempre avisa.
    pub fn teach(&mut self, blow: Blow) {
        let b = self.bounds;
        let p = self.player;
        let turn = self.run.weak.turn;
        let hard = 1 + (self.run.depth() * 0.5) as usize;
        let ramp = blow.ramp();
        let mut ray = |a: Vec2, z: Vec2, warn: f32, life: f32, vel: Vec2| {
            self.beams.push(Beam {
                a,
                b: z,
                warn,
                life,
                width: 3.0,
                ramp,
                vel,
                gene: 0,
            });
        };
        match blow {
            Blow::Beam => match turn % 5 {
                // una reja que se cierra hacia ti
                0 => {
                    for k in 0..(2 + hard).min(4) {
                        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                        let y = (p.y + s * (34.0 + 22.0 * (k / 2) as f32)).clamp(10.0, b.y - 8.0);
                        ray(
                            vec2(-10.0, y),
                            vec2(b.x + 10.0, y),
                            1.2 + 0.12 * k as f32,
                            1.5,
                            vec2(0.0, -s * 9.0),
                        );
                    }
                }
                // una cruz que gira de sitio
                1 => {
                    let c = p + vec2(gen_range(30.0, 70.0), gen_range(-20.0, 20.0));
                    let a0 = gen_range(0.3, 1.2);
                    for k in 0..2 {
                        let d = Vec2::from_angle(a0 + k as f32 * PI * 0.5) * 700.0;
                        ray(c - d, c + d, 1.3 + 0.4 * k as f32, 1.0, Vec2::ZERO);
                    }
                }
                // un abanico desde el borde derecho
                2 => {
                    let o = vec2(b.x + 6.0, b.y * gen_range(0.2, 0.8));
                    let a = (p - o).to_angle();
                    for k in 0..(3 + hard).min(6) {
                        let i = k as f32 - (2 + hard) as f32 * 0.5;
                        let d = Vec2::from_angle(a + i * 0.17) * 900.0;
                        ray(o, o + d, 1.1 + 0.16 * k as f32, 0.55, Vec2::ZERO);
                    }
                }
                // una barra que barre la pantalla
                3 => {
                    let down = p.y > b.y * 0.5;
                    let y = if down { 12.0 } else { b.y - 12.0 };
                    let v = b.y / 3.4 * if down { 1.0 } else { -1.0 };
                    ray(vec2(-10.0, y), vec2(b.x * 0.62, y), 1.3, 2.6, vec2(0.0, v));
                    ray(vec2(b.x * 0.62 + 34.0, y), vec2(b.x + 10.0, y), 1.3, 2.6, vec2(0.0, v));
                }
                // columnas que se turnan
                _ => {
                    for k in 0..4 {
                        let x = b.x * (0.10 + 0.13 * k as f32);
                        ray(
                            vec2(x, -10.0),
                            vec2(x, b.y + 10.0),
                            0.9 + 0.45 * k as f32,
                            0.5,
                            Vec2::ZERO,
                        );
                    }
                }
            },
            Blow::Rock => {
                let n = 4 + 2 * hard;
                for k in 0..n {
                    let at = match turn % 3 {
                        0 => vec2(b.x + 14.0 + 16.0 * k as f32, b.y * (k as f32 + 0.5) / n as f32),
                        1 => vec2(b.x * (0.35 + 0.65 * k as f32 / n as f32), -16.0 - 12.0 * k as f32),
                        _ => vec2(b.x + 12.0 + 26.0 * k as f32, p.y + gen_range(-14.0, 14.0)),
                    };
                    let v = match turn % 3 {
                        1 => vec2(-46.0, 74.0),
                        _ => vec2(-gen_range(74.0, 104.0), gen_range(-6.0, 6.0)),
                    };
                    self.meteors.push(Meteor::new(at, v, 1 + (k % 2) as u8));
                }
            }
            Blow::Mine => {
                let n = 6 + 2 * hard;
                for k in 0..n {
                    let u = k as f32 / n as f32;
                    let at = if turn % 2 == 0 {
                        // un anillo con una salida
                        if k == 0 {
                            continue;
                        }
                        p + Vec2::from_angle(u * TAU) * 52.0
                    } else {
                        vec2(b.x * (0.25 + 0.6 * u), b.y * (0.5 + 0.34 * (u * TAU).sin()))
                    };
                    let mut m = Mine::new(at.clamp(vec2(8.0, 16.0), b - 8.0), Vec2::ZERO);
                    m.t = -0.8;
                    self.x.mines.push(m);
                }
            }
            Blow::Crash => {
                self.spawn_formation(
                    if turn % 2 == 0 {
                        Formation::Pincer
                    } else {
                        Formation::Snake
                    },
                    turn % 4 == 3,
                );
            }
            Blow::Wall => {
                let y = b.y * gen_range(0.28, 0.72);
                self.wall_gate(b.x + 8.0, y, (52.0 - 3.0 * hard as f32).max(40.0));
            }
            Blow::Bolt => {
                for k in 0..(3 + hard).min(6) {
                    self.strikes.push(Strike {
                        x: (p.x + (k as f32 - 1.0) * 34.0 * if turn % 2 == 0 { 1.0 } else { -1.0 })
                            .clamp(10.0, b.x - 10.0),
                        warn: 0.9 + 0.28 * k as f32,
                        life: 0.22,
                        seed: gen_range(0, 9999) as u32,
                    });
                }
            }
            Blow::Fire => {
                for k in 0..(3 + hard).min(6) {
                    self.globs.push(Glob {
                        pos: vec2(b.x * (0.2 + 0.13 * k as f32), b.y),
                        vel: vec2(gen_range(-18.0, 10.0), -gen_range(130.0, 170.0)),
                        hp: 2.0,
                        warn: 0.8 + 0.22 * k as f32,
                    });
                }
            }
            Blow::Swarm => self.spawn_formation(Formation::Swarm, false),
            Blow::Shot => {
                let level = self.run.tier() + 0.8;
                let beats = crate::patron::invent(level, 0.8);
                self.play(
                    beats,
                    crate::forja::Muzzle::At(vec2(b.x * 0.86, b.y * gen_range(0.25, 0.75))),
                );
            }
            Blow::Read => self.run.mind.read_t = 0.0,
        }
        if !matches!(blow, Blow::Crash | Blow::Swarm | Blow::Read) {
            self.snd(Sfx::LanceWarn);
        }
    }

    /// Cuánto más seguido sale una formación si pega con lo que te cuesta.
    pub fn grudge(&self, f: Formation) -> f32 {
        match self.run.weak.focus {
            Some(b) if blow_of(f) == b => 2.8,
            _ => 1.0,
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// En qué se ensaña y cuánto te falta para dominarlo (abajo a la izquierda).
    pub fn draw_weak(&self, txt: &Txt, mats: &Mats, lx: f32) {
        let w = &self.run.weak;
        let Some(b) = w.focus else { return };
        if self.mode != Mode::Play || self.nest.zoom.is_some() {
            return;
        }
        let y = self.screen.y - 20.0;
        let shake = if w.flash < -0.05 {
            (self.time * 60.0).sin() * 1.5 * -w.flash
        } else {
            0.0
        };
        let x = lx + shake.round();
        draw_icon(b.icon(), vec2(x + 4.5, y - 2.5), 1.0, b.ramp(), 1.0);
        gl_use_material(&mats.text_ui);
        let c = if w.flash < -0.2 { pal(8) } else { pal(21) };
        txt.draw(b.short(), x + 12.0, y, 8, c);
        gl_use_material(&mats.ui);
        let bx = x + 15.0 + txt.width(b.short(), 8);
        for k in 0..5 {
            let on = w.lesson * 5.0 - k as f32;
            let q = vec2(bx + k as f32 * 6.0, y - 5.0);
            draw_rectangle(q.x, q.y, 5.0, 5.0, pal(24));
            if on > 0.0 {
                let lit = if w.flash > 0.2 { WHITE } else { pal(10) };
                draw_rectangle(
                    q.x,
                    q.y + 5.0 - (5.0 * on.min(1.0)).ceil(),
                    5.0,
                    (5.0 * on.min(1.0)).ceil(),
                    lit,
                );
            }
        }
    }
}

fn w_next(w: &mut Weak) {
    w.turn += 1;
    w.class_t = gen_range(9.0, 12.5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encuentra_lo_que_mas_te_pega() {
        let mut w = Weak::new();
        // mucho rato con balas y pocos golpes; poco rato con láseres y varios golpes
        w.seen[Blow::Shot as usize] = 200.0;
        w.seen[Blow::Beam as usize] = 20.0;
        for _ in 0..3 {
            w.hit(Blow::Shot);
            w.hit(Blow::Beam);
        }
        assert_eq!(w.worst(), Some(Blow::Beam));
        w.tamed.push(Blow::Beam);
        assert_eq!(w.worst(), Some(Blow::Shot));
        assert_eq!(w.total(), 6);
        for b in ALL {
            assert!(!b.short().is_empty() && !b.events().is_empty());
        }
    }
}
