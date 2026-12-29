//! Medio núcleo: el jefe partido en dos.
//!
//! En la travesía entre dos, cada quien pelea contra el mismo jefe en su mundo. Cuando cae el
//! cuerpo queda flotando **medio** núcleo; la otra mitad la tiene el otro.
//!
//! * El que llega primero la encuentra dormida. Lo que le dispare no la daña: le llega como ayuda
//!   al otro, contra su jefe.
//! * Cuando los dos tienen la suya, despiertan a la vez.
//! * Al quedarse sin vida se tumba siete segundos. Si en ese rato cae también la otra, se juntan y
//!   se acaba. Si no, se vuelve a levantar.

use crate::gfx::*;
use crate::jefes::{Ctx, Jefe, Out, Shot, ShotKind};
use crate::juego::*;
use crate::juntos::{flag, Msg, Step, MATE};
use crate::sonido::Sfx;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Segundos que queda tumbada. Cada vez que se levanta, la siguiente dura un poco más.
pub const OUT: f32 = 7.0;
const MORE: f32 = 2.0;
/// Con cuánta vida se levanta si la otra no cayó a tiempo, la primera vez y las que siguen.
const RISE: [f32; 3] = [0.35, 0.26, 0.18];
/// Segundos de tu propio fuego que aguanta.
const SECS: f32 = 9.0;
/// Lo menos que dura, por fuerte que pegues.
pub const LEAST: f32 = 8.0;
/// Radio del núcleo, igual al sprite más grande del atlas.
pub const R: f32 = 27.0;
/// Lo que tardan en juntarse.
const JOIN: f32 = 1.1;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Rest,
    /// Dos brazos de balas que giran.
    Spiral,
    /// Abanicos hacia ti.
    Fans,
    /// Aros con un hueco.
    Rings,
    /// Agujas de prisa.
    Needles,
}

pub struct Mitad {
    pub name: &'static str,
    pub ramp: Ramp,
    pub pos: Vec2,
    /// En la estrella y en el agujero se queda en el centro.
    core: bool,
    pub hp: f32,
    pub max: f32,
    pub t: f32,
    pub hit: f32,
    sleep: bool,
    /// Despertando (0..1).
    pub open: f32,
    pub out: f32,
    /// Veces que se ha levantado.
    pub rises: u32,
    /// Juntándose con la otra (0..1).
    pub join: f32,
    joining: bool,
    done: bool,
    /// Se quedó sin su otra mitad: la que hay es todo lo que hay.
    pub lonely: bool,
    /// Lo que le pegaste dormida.
    pub aid: f32,
    act: Act,
    act_t: f32,
    plan: Vec<Act>,
    cd: f32,
    turn: f32,
    dir: f32,
}

impl Mitad {
    pub fn new(name: &'static str, ramp: Ramp, pos: Vec2, core: bool, hp: f32) -> Mitad {
        Mitad {
            name,
            ramp,
            pos,
            core,
            hp,
            max: hp,
            t: 0.0,
            hit: 0.0,
            sleep: true,
            open: 0.0,
            out: 0.0,
            rises: 0,
            join: 0.0,
            joining: false,
            done: false,
            lonely: false,
            aid: 0.0,
            act: Act::Rest,
            act_t: 0.0,
            plan: Vec::new(),
            cd: 0.0,
            turn: 0.0,
            dir: 1.0,
        }
    }

    pub fn asleep(&self) -> bool {
        self.sleep
    }

    pub fn wake(&mut self) {
        self.sleep = false;
        self.act = Act::Rest;
        self.act_t = 0.0;
    }

    /// Lo que va a quedar tumbada esta vez.
    pub fn out_full(&self) -> f32 {
        OUT + MORE * self.rises.min(4) as f32
    }

    fn fall(&mut self) {
        self.hp = 0.0;
        self.out = self.out_full();
        self.act = Act::Rest;
        self.act_t = 0.0;
    }

    fn rise(&mut self) {
        self.out = 0.0;
        self.hp = self.max * RISE[(self.rises as usize).min(RISE.len() - 1)];
        self.rises += 1;
        self.act = Act::Rest;
        self.act_t = 0.0;
    }

    fn meet(&mut self) {
        if !self.joining {
            self.joining = true;
            self.out = 0.0;
            self.join = 0.0;
        }
    }
}

impl Jefe for Mitad {
    fn update(&mut self, dt: f32, c: &Ctx, out: &mut Out) {
        self.t += dt;
        self.hit = (self.hit - dt).max(0.0);
        let calm = if self.sleep || self.out > 0.0 { 0.25 } else { 1.0 };
        let goal = if self.core {
            c.bounds * 0.5
        } else {
            c.bounds * vec2(0.755, 0.5 + 0.22 * (self.t * 0.72).sin() * calm)
        };
        self.pos += (goal - self.pos) * (1.0 - (-2.2 * dt).exp());
        if self.joining {
            self.join += dt / JOIN;
            if self.join >= 1.0 {
                self.done = true;
            }
            return;
        }
        if self.out > 0.0 {
            if gen_range(0.0, 1.0) < dt * 14.0 {
                out.sparks.push((self.pos + rand_dir() * gen_range(4.0, R), Ramp::Fire));
            }
            return;
        }
        if self.sleep {
            return;
        }
        if self.open < 1.0 {
            self.open = (self.open + dt / 0.9).min(1.0);
            return;
        }
        // la que se levanta viene enojada
        let rate = c.rate * (1.0 + 0.16 * self.rises.min(3) as f32);
        self.act_t += dt * rate;
        self.cd -= dt * rate;
        let p = self.pos;
        let aim = (c.player - p).to_angle();
        let mut shot = |a: f32, v: f32, kind: ShotKind| {
            out.shots.push(Shot {
                pos: p + Vec2::from_angle(a) * (R - 6.0),
                vel: Vec2::from_angle(a) * v,
                kind,
            });
        };
        let len = match self.act {
            Act::Rest => 0.75,
            Act::Spiral => 3.3,
            Act::Fans => 2.9,
            Act::Rings => 3.0,
            Act::Needles => 2.3,
        };
        match self.act {
            Act::Rest => {}
            Act::Spiral => {
                self.turn += dt * rate * 1.55 * self.dir;
                if self.cd <= 0.0 {
                    self.cd = 0.105;
                    for k in 0..2 {
                        shot(self.turn + k as f32 * PI, 66.0, ShotKind::Orb);
                    }
                }
            }
            Act::Fans => {
                if self.cd <= 0.0 {
                    self.cd = 0.72;
                    let n = 5 + (self.rises.min(1) as i32) * 2;
                    for j in 0..n {
                        let off = (j as f32 - (n - 1) as f32 * 0.5) * 0.20;
                        shot(aim + off, 78.0, ShotKind::Dot);
                    }
                }
            }
            Act::Rings => {
                if self.cd <= 0.0 {
                    self.cd = 0.95;
                    let gap = aim + gen_range(-0.7, 0.7);
                    for j in 0..24 {
                        let a = j as f32 * TAU / 24.0;
                        let off = (a - gap + PI).rem_euclid(TAU) - PI;
                        if off.abs() > 0.40 {
                            shot(a, 58.0, ShotKind::Dot);
                        }
                    }
                }
            }
            Act::Needles => {
                if self.cd <= 0.0 {
                    self.cd = 0.16;
                    shot(aim + gen_range(-0.42, 0.42), 118.0, ShotKind::Needle);
                }
            }
        }
        if self.act_t > len {
            self.act_t = 0.0;
            self.cd = 0.0;
            self.act = if self.act == Act::Rest {
                if self.plan.is_empty() {
                    self.plan = vec![Act::Spiral, Act::Fans, Act::Rings, Act::Needles];
                }
                self.dir = -self.dir;
                self.plan.swap_remove(gen_range(0, self.plan.len()))
            } else {
                Act::Rest
            };
        }
    }

    fn hit(&mut self, p: Vec2, r: f32, dmg: f32, _out: &mut Out) -> bool {
        if self.out > 0.0 || self.joining || p.distance(self.pos) > R + r {
            return false;
        }
        self.hit = 0.06;
        if self.sleep {
            self.aid += dmg;
        } else if self.open >= 1.0 {
            self.hp -= dmg;
        }
        true
    }

    fn bodies(&self, v: &mut Vec<(Vec2, f32)>) {
        if !self.joining {
            v.push((self.pos, R * if self.out > 0.0 { 0.6 } else { 0.92 }));
        }
    }

    fn hp(&self) -> (f32, f32) {
        (self.hp.max(0.0), self.max)
    }

    fn dead(&self) -> bool {
        self.done
    }

    fn draw(&self, _t: f32, shadow: Option<Color>) {
        // el cuerpo lo dibuja `dibujo_juntos.rs`, que sí tiene los sprites
        if let Some(c) = shadow {
            crate::dibujo::disc(self.pos + vec2(5.0, 9.0), R * 0.95, c);
        }
    }

    fn lights(&self, t: f32, v: &mut Vec<Light>) {
        let low = self.sleep || self.out > 0.0;
        v.push(Light {
            pos: self.pos,
            z: 26.0,
            radius: if low { 110.0 } else { 190.0 },
            color: ramp_rgb(if self.out > 0.0 { Ramp::Red } else { self.ramp }),
            intensity: if low { 0.8 } else { 1.5 + 0.3 * (t * 7.0).sin() },
        });
        v.push(Light {
            pos: self.pos + vec2(R, 0.0),
            z: 26.0,
            radius: 120.0,
            color: ramp_rgb(MATE),
            intensity: 0.9 + 0.3 * (t * 5.0).sin(),
        });
    }

    fn targets(&self, v: &mut Vec<Vec2>) {
        if self.out <= 0.0 && !self.joining {
            v.push(self.pos);
        }
    }

    fn half(&self) -> Option<&Mitad> {
        Some(self)
    }

    fn half_mut(&mut self) -> Option<&mut Mitad> {
        Some(self)
    }
}

impl Game {
    pub fn half(&self) -> Option<&Mitad> {
        self.boss.as_ref().and_then(|b| b.half())
    }

    pub fn half_mut(&mut self) -> Option<&mut Mitad> {
        self.boss.as_mut().and_then(|b| b.half_mut())
    }

    /// ¿Este jefe deja medio núcleo? (el Corazón no: a ese lo apagan los dos de otra manera)
    pub fn leaves_half(&self) -> bool {
        self.duo_on() && self.run.zone != Zone::Heart && self.half().is_none()
    }

    /// Cayó el cuerpo del jefe: queda la mitad de su núcleo.
    pub fn body_down(&mut self) {
        let pos = self
            .boss
            .as_ref()
            .and_then(|b| {
                let mut v = Vec::new();
                b.targets(&mut v);
                v.first().copied()
            })
            .or_else(|| {
                let mut v = Vec::new();
                self.titan_targets(&mut v);
                v.first().copied()
            })
            .unwrap_or(self.bounds * vec2(0.75, 0.5));
        let calm = self.titan.as_deref().is_some_and(|t| t.peaceful());
        self.note(&format!("cae el cuerpo del jefe en {:.0}s", self.stage_t));
        self.boss = None;
        self.titan = None;
        self.forge.songs.clear();
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        self.nova.lamp = (0.0, 0.0, 1.0);
        self.nova.sweep = 0.0;
        self.nova.fronts.clear();
        if self.cam.turned {
            self.flip_world();
        }
        if !self.centered() {
            self.cam.goal = 1.12;
        }
        if !calm {
            self.fx.boss_down(pos);
        }
        self.flash = self.flash.max(0.45);
        self.slowmo = self.slowmo.max(0.6);
        self.shake = self.shake.max(8.0);
        self.push_wave(pos, 2.6, 400.0);
        for k in 0..6 {
            let p = pos + rand_dir() * gen_range(0.0, 34.0);
            self.boom(p, 7.0 + k as f32, [Ramp::Gold, Ramp::Fire][k % 2]);
        }
        for f in self.foes.iter_mut().filter(|f| f.role != Role::Nemesis) {
            f.path = Path::Leave {
                vel: vec2(-120.0, gen_range(-30.0, 30.0)),
            };
        }
        self.spawn_gems(pos, 16);
        let b = self.bounds;
        let core = self.centered();
        // en la estrella y en el agujero cuesta más tenerla en la mira
        let hp = self.run.arms.pace() * SECS * if core { 0.72 } else { 1.0 };
        let at = if core {
            b * 0.5
        } else {
            pos.clamp(b * vec2(0.5, 0.2), b * vec2(0.88, 0.8))
        };
        let (name, ramp) = match self.run.zone {
            Zone::Eden => ("MEDIA SEMILLA", Ramp::Lime),
            Zone::Crystal => ("MEDIO PRISMA", Ramp::Magenta),
            Zone::Nova => ("MEDIA ESTRELLA", Ramp::Cyan),
            Zone::Hole => ("MEDIO ABISMO", Ramp::Magenta),
            _ => ("MEDIO NÚCLEO", Ramp::Red),
        };
        self.boss = Some(Box::new(Mitad::new(name, ramp, at, core, hp)));
        self.pace = 0.1;
        self.burst = 0.0;
        self.stage_t = 0.0;
        let who = self.mate_name();
        let there = self
            .duo
            .as_ref()
            .is_some_and(|d| d.mate.leg == d.leg && d.mate.step >= Step::Sealed);
        self.banners.clear();
        if there {
            self.banner("CAYÓ SU CUERPO", "", Ramp::Gold);
        } else {
            self.banner("CAYÓ SU CUERPO", format!("LA OTRA MITAD LA TIENE {who}"), Ramp::Gold);
            self.duo_teach(
                3,
                "DISPÁRALE A TU MITAD DORMIDA",
                "TUS BALAS LE LLEGAN AL OTRO, CONTRA SU JEFE",
            );
        }
    }

    /// Lo que pasa entre las dos mitades. Con el reloj de verdad: el del otro no va en cámara lenta.
    pub fn update_half(&mut self) {
        let dt = self.real;
        let who = self.mate_name();
        let pace = self.run.arms.pace();
        let Some(h) = self.boss.as_mut().and_then(|b| b.half_mut()) else {
            return;
        };
        let (there, their_out, was_out) = self.duo.as_mut().map_or((true, true, true), |d| {
            let level = d.mate.leg == d.leg;
            let now = level && d.mate.has(flag::OUT);
            let was = std::mem::replace(&mut d.their_out, now);
            (level && d.mate.step >= Step::Sealed, now, was)
        });
        if h.joining {
            return;
        }
        if h.sleep {
            let aid = std::mem::take(&mut h.aid) / pace;
            let p = h.pos;
            if h.lonely || there && h.t > 1.1 {
                h.wake();
                self.banner("LAS DOS MITADES DESPIERTAN", "TIENEN QUE CAER JUNTAS", Ramp::Red);
                self.snd(Sfx::Grow);
                self.shake = self.shake.max(6.0);
                return;
            }
            if let Some(d) = &mut self.duo {
                d.aid += aid;
                d.aid_t += dt;
                if d.aid_t > 0.22 && d.aid > 0.02 {
                    let a = d.aid.min(1.5);
                    d.aid = 0.0;
                    d.aid_t = 0.0;
                    d.send(Msg::Aid(a));
                    // se ven cruzar hacia el otro lado
                    for k in 0..7 {
                        self.parts.spark(
                            p + vec2(R * 0.3, gen_range(-R, R) * 0.8),
                            vec2(gen_range(260.0, 460.0), gen_range(-14.0, 14.0)),
                            0.55,
                            0.4,
                            Ramp::Cyan,
                            1 + (k == 0) as u8,
                            true,
                        );
                    }
                }
            }
            return;
        }
        if h.out > 0.0 {
            h.out -= dt;
            if h.lonely {
                h.meet();
                return;
            }
            if h.out <= 0.0 && !their_out {
                h.rise();
                let (p, n) = (h.pos, h.rises);
                self.note(&format!("se levanta mi mitad, van {n}"));
                self.pace = 0.1;
                self.parts.ring(p, Ramp::Red, 60, 180.0, 0.6);
                self.push_wave(p, 2.0, 340.0);
                self.shake = self.shake.max(8.0);
                self.snd(Sfx::Slam);
                self.banner(
                    "SE VOLVIÓ A LEVANTAR",
                    format!("LA DE {who} NO CAYÓ A TIEMPO"),
                    Ramp::Red,
                );
                return;
            }
            if their_out {
                h.out = h.out.max(0.5);
                if let Some(d) = self.duo.as_mut().filter(|d| !d.told_both) {
                    d.told_both = true;
                    d.both(Msg::Both);
                }
            }
            return;
        }
        if h.hp <= 0.0 {
            h.fall();
            let (p, secs) = (h.pos, h.out);
            self.note("cae mi mitad");
            self.ebullets.clear();
            for k in 0..5 {
                self.boom(p + rand_dir() * gen_range(0.0, 22.0), 7.0 + k as f32, Ramp::Fire);
            }
            self.shake = self.shake.max(9.0);
            self.flash = self.flash.max(0.35);
            self.push_wave(p, 2.4, 360.0);
            self.snd(Sfx::Collapse);
            if !their_out {
                self.banner(
                    "CAYÓ TU MITAD",
                    format!("{who} TIENE {secs:.0} SEGUNDOS PARA TUMBAR LA SUYA"),
                    Ramp::Cyan,
                );
            }
            return;
        }
        if their_out && !was_out {
            self.banner(
                format!("CAYÓ LA MITAD DE {who}"),
                "TUMBA LA TUYA ANTES DE QUE SE LEVANTE",
                MATE,
            );
            self.snd(Sfx::Alarm);
        }
    }

    /// Las dos en el suelo a la vez: se juntan y se acabó.
    pub fn halves_meet(&mut self) {
        let Some(h) = self.half_mut() else { return };
        h.meet();
        let p = h.pos;
        self.ebullets.clear();
        self.beams.clear();
        self.snd(Sfx::Charge);
        self.fx.focus = p;
        self.invuln = self.invuln.max(3.0);
        self.banners.clear();
        self.banner("¡CAYERON LAS DOS A LA VEZ!", "", Ramp::Gold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duerme_pelea_cae_y_se_levanta() {
        macroquad::rand::srand(6);
        let b = vec2(480.0, 270.0);
        let mut h = Mitad::new("X", Ramp::Red, b * 0.7, false, 60.0);
        let mut out = Out::default();
        let c = Ctx {
            player: b * vec2(0.2, 0.5),
            bounds: b,
            rate: 1.0,
        };
        // dormida: lo que le pega no la daña, se vuelve ayuda
        assert!(h.hit(h.pos, 1.0, 5.0, &mut out));
        assert_eq!((h.hp().0, h.aid), (60.0, 5.0));
        for _ in 0..120 {
            h.update(1.0 / 60.0, &c, &mut out);
        }
        assert!(out.shots.is_empty());
        h.wake();
        for _ in 0..1200 {
            h.update(1.0 / 60.0, &c, &mut out);
        }
        assert!(out.shots.len() > 150, "{}", out.shots.len());
        assert!(out.shots.iter().all(|s| s.pos.is_finite() && s.vel.length() < 160.0));
        while h.hp > 0.0 {
            h.hit(h.pos, 1.0, 7.0, &mut out);
        }
        h.fall();
        assert!(!h.hit(h.pos, 1.0, 7.0, &mut out) && h.hp().0 == 0.0 && !h.dead());
        h.rise();
        assert!((h.hp - 21.0).abs() < 0.01 && !h.asleep());
        h.fall();
        h.meet();
        for _ in 0..90 {
            h.update(1.0 / 60.0, &c, &mut out);
        }
        assert!(h.dead());
    }
}
