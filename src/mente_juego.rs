//! El puente entre la mente del Corazón y la partida: qué mira en cada cuadro y qué hace con
//! lo que aprende (lecturas, contramedidas y las naves del linaje).

use crate::gfx::*;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::mejoras::Boost;
use crate::mente::*;
use crate::naves::*;
use crate::nova::Act;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::PI;

impl Formation {
    /// De qué familia es, para compararla con lo aprendido.
    pub fn topic(self) -> Topic {
        match self {
            Formation::Kin => Topic::Kin,
            Formation::Swarm => Topic::Drone,
            Formation::Sappers => Topic::Sapper,
            Formation::Medics => Topic::Medic,
            Formation::Serpent => Topic::Serpent,
            Formation::Hydra => Topic::Hydra,
            Formation::Guard(c) => class_topic(c),
            _ => Topic::Common,
        }
    }
}

fn class_topic(c: Class) -> Topic {
    match c {
        Class::Common => Topic::Common,
        Class::Lancer => Topic::Lancer,
        Class::Bomber => Topic::Bomber,
        Class::Sapper => Topic::Sapper,
        Class::Medic => Topic::Medic,
        Class::Nest => Topic::Nest,
        Class::Hydra => Topic::Hydra,
        Class::Serpent => Topic::Serpent,
        Class::Fortress => Topic::Fortress,
    }
}

impl Game {
    /// Presión que busca el director en este momento.
    pub fn target(&self) -> f32 {
        self.run
            .mind
            .target(self.run.time, self.hull, self.hull_max, self.run.deep())
    }

    /// Cuánto hay de cada cosa en pantalla.
    fn topics(&self) -> [f32; TOPICS] {
        let mut v = [0.0f32; TOPICS];
        let b = self.bounds;
        for f in &self.foes {
            let p = f.ship.pos;
            if p.x < -10.0 || p.x > b.x + 10.0 {
                continue;
            }
            let (t, k) = match f.role {
                Role::Drone => (Topic::Drone, 0.12),
                Role::Elite | Role::Nemesis => (Topic::Elite, 1.0),
                Role::Final | Role::Colossus | Role::Forged => (Topic::Boss, 1.0),
                Role::Smuggler | Role::Thief => continue,
                Role::Grunt if self.is_kin(f) => (Topic::Kin, 0.5),
                Role::Grunt => {
                    let t = class_topic(f.ship.class);
                    (t, if t == Topic::Common { 0.2 } else { 0.5 })
                }
            };
            v[t as usize] = (v[t as usize] + k).min(1.5);
        }
        v[Topic::Sapper as usize] = (v[Topic::Sapper as usize] + 0.15 * self.x.mines.len() as f32).min(1.5);
        for e in &self.events {
            if let Some(t) = Topic::of(e.kind) {
                v[t as usize] = v[t as usize].max(1.0);
            }
        }
        if self.boss.is_some() || self.titan.is_some() {
            v[Topic::Boss as usize] = 1.0;
        }
        v
    }

    pub fn is_kin(&self, f: &Foe) -> bool {
        f.gene != 0 && self.run.lin.alive.contains(&f.gene)
    }

    /// Lo que ve el piloto en este instante, resumido.
    fn sight(&self) -> Sight {
        let p = self.player;
        let mut push = Vec2::ZERO;
        let mut danger = 0.0;
        for e in &self.ebullets {
            let d = e.pos - p;
            if d.length_squared() > 110.0 * 110.0 {
                continue;
            }
            // en qué momento pasa más cerca, y a qué distancia
            let v2 = e.vel.length_squared().max(1.0);
            let t = (-d.dot(e.vel) / v2).clamp(0.0, 1.2);
            let near = d + e.vel * t;
            let l = near.length();
            let w = (-l / 15.0).exp() * (-t / 0.7).exp();
            danger += w;
            push -= dir_or(near, rot(dir_or(e.vel, Vec2::X), PI * 0.5)) * w;
        }
        for f in &self.foes {
            let d = f.ship.pos - p;
            let l = (d.length() - f.ship.reach).max(0.0);
            if l < 60.0 {
                let w = (-l / 16.0).exp() * 0.8;
                danger += w;
                push -= dir_or(d, Vec2::X) * w;
            }
        }
        let mut t = self.missile_targets();
        t.retain(|q| q.x > p.x + 15.0);
        let aim = t
            .iter()
            .map(|q| q.y - p.y)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0);
        // el botín que de verdad llama la atención; las chispas, solo si no hay otra cosa
        let near = |a: &Vec2, b: &Vec2| a.length_squared().total_cmp(&b.length_squared());
        let loot = self
            .pickups
            .iter()
            .map(|k| k.pos - p)
            .chain(self.cards.iter().map(|c| c.pos - p))
            .min_by(near)
            .or_else(|| self.gems.iter().step_by(3).map(|g| g.pos - p).min_by(near))
            .unwrap_or(Vec2::ZERO);
        Sight {
            pos: p,
            vel: self.pvel,
            push,
            danger,
            aim,
            loot,
            drift: Vec2::ZERO,
            bounds: self.bounds,
        }
    }

    pub fn update_mind(&mut self, dt: f32) {
        if !self.alive {
            return;
        }
        let (s, t) = (self.sight(), self.topics());
        let full = self.pulse >= self.pulse_max();
        self.run.mind.watch(dt, s, &t, full);

        if self.run.clean > 110.0
            && self
                .run
                .mind
                .say_once(9, "NADIE TE TOCA HACE RATO. VOY A DEJAR DE SER AMABLE.")
        {
            self.shake = self.shake.max(3.0);
        }
        // mientras la estrella cae o revienta, hasta él se calla
        let act = self.nova.act;
        let hush = self.centered() && !matches!(act, Act::Shells | Act::Orbit | Act::Disk | Act::Inside);
        let fighting = self.nest.depth > 0
            || (self.stage == Stage::Waves && !hush)
            || (self.stage == Stage::Boss && self.run.zone == Zone::Heart);
        if fighting {
            let (time, grazes) = (self.run.time, self.run.grazes);
            let alone = self.nest.depth > 0 || self.colossus().is_some() || self.nova.round();
            if let Some(c) = (!alone).then(|| self.run.mind.think(time, grazes)).flatten() {
                self.counter(c);
            }
        }
        self.show_ghost = (self.show_ghost - dt).max(0.0);

        // lecturas: dispara a donde cree que vas a estar
        let deep = (self.run.visited.len() >= 2 || self.run.lap > 0) && self.nest.depth < crate::dentro::DEPTHS;
        if fighting && deep && self.invuln <= 0.0 {
            self.run.mind.read_t -= dt;
            if self.run.mind.read_t <= 0.0 {
                let gap = if self.run.zone == Zone::Heart {
                    3.2
                } else {
                    (10.5 - 0.9 * self.run.deep()).max(5.0)
                } * self.run.eyes
                    * (1.0 - 0.35 * self.run.push().min(1.0));
                self.run.mind.read_t = gap * gen_range(0.8, 1.2);
                self.cast_read();
            }
        }
        self.update_reads(dt);
    }

    pub fn cast_read(&mut self) {
        let from = self.player;
        if let Some(pos) = self.run.mind.foresee(HORIZON) {
            self.run.mind.reads.push(Read { pos, from, t: 0.0 });
            self.run.mind.shown += 1;
            self.snd(Sfx::Read);
        }
    }

    fn update_reads(&mut self, dt: f32) {
        let mut land = Vec::new();
        self.run.mind.reads.retain_mut(|r| {
            r.t += dt;
            if r.t >= HORIZON {
                land.push((r.pos, r.from));
                return false;
            }
            true
        });
        let p = self.player;
        for (q, from) in land {
            self.parts.ring(q, Ramp::Red, 26, 95.0, 0.35);
            self.boom(q, 5.0, Ramp::Red);
            let d = q.distance(p);
            if d < READ_R + hitbox() && !self.temp(Boost::Ghost) {
                self.run.mind.hits += 1;
                self.hurt_by(crate::flaqueza::Blow::Read);
                if gen_range(0, 4) == 0 && self.run.mind.voice.is_none() {
                    self.run.mind.say("LO SABÍA.");
                }
            } else if d > 30.0 && from.distance(p) > 12.0 {
                // te moviste, pero no a donde esperaba
                self.run.mind.fooled += 1;
                // se celebra al principio y de vez en cuando; si no, llena la pantalla de letras
                let n = self.run.mind.fooled;
                if n <= 2 || n % 6 == 0 {
                    self.float_text(p + vec2(0.0, -14.0), "¡LO ENGAÑASTE!", Ramp::Cyan);
                } else {
                    self.parts.ring(p, Ramp::Cyan, 10, 60.0, 0.3);
                }
                self.charge_pulse(0.12);
                self.spawn_gems(p, 3);
            }
        }
    }

    /// Lo que hace el Corazón con algo que descubrió de ti.
    pub fn counter(&mut self, c: Counter) {
        let b = self.bounds;
        match c {
            Counter::Close(down) => {
                // dos haces que barren el lado donde te refugias
                for k in 0..2 {
                    let y = if down {
                        b.y * (0.92 - 0.2 * k as f32)
                    } else {
                        b.y * (0.12 + 0.2 * k as f32)
                    };
                    self.beams.push(Beam {
                        a: vec2(-10.0, y),
                        b: vec2(b.x + 10.0, y),
                        warn: 1.6 + 0.3 * k as f32,
                        life: 4.5,
                        width: 3.0,
                        ramp: Ramp::Magenta,
                        gene: 0,
                        vel: vec2(0.0, if down { -3.0 } else { 3.0 }),
                    });
                }
            }
            Counter::Trap(at) => {
                let c = at * b;
                for k in 0..5 {
                    let d = Vec2::from_angle(k as f32 * PI * 0.4) * 24.0;
                    let mut m = crate::acontecimientos::Mine::new(c + d, Vec2::ZERO);
                    m.t = -0.6;
                    self.x.mines.push(m);
                }
            }
            Counter::Volley => {
                self.run.mind.read_t = 0.0;
                self.show_ghost = 9.0;
            }
            Counter::More(t) => {
                let f = match t {
                    Topic::Lancer | Topic::Beams => Formation::Guard(Class::Lancer),
                    Topic::Bomber | Topic::Curtain => Formation::Guard(Class::Bomber),
                    Topic::Sapper | Topic::Walls => Formation::Sappers,
                    Topic::Medic => Formation::Medics,
                    Topic::Nest | Topic::Drone | Topic::Swarm => Formation::Guard(Class::Nest),
                    Topic::Hydra => Formation::Hydra,
                    Topic::Serpent => Formation::Serpent,
                    Topic::Fortress | Topic::Rocks => Formation::Guard(Class::Fortress),
                    _ => Formation::Pincer,
                };
                // con un jefe enfrente no manda refuerzos: ya hay bastante que mirar
                if self.stage == Stage::Waves {
                    self.spawn_formation(f, false);
                }
            }
        }
    }

    // ───────────────────────── el linaje en combate ─────────────────────────

    /// Una pareja (o trío) de crías entra a pelear.
    pub fn spawn_kin(&mut self) {
        let ids = self.run.lin.alive.clone();
        if ids.is_empty() {
            return;
        }
        let id = ids[gen_range(0, ids.len())];
        let Some(g) = self.run.lin.get(id).cloned() else { return };
        if g.ships == 0 {
            self.tip = Some((
                format!("LINAJE: {}", g.name),
                format!("GENERACIÓN {} · HIJA DE LAS QUE MÁS TE COSTARON", g.gen),
                5.0,
            ));
            if self.run.lin.generation == 1 {
                self.run.mind.say_once(20, "MIS HIJAS YA SABEN CÓMO VUELAS.");
            }
        }
        let b = self.bounds;
        let n = if g.root.reach(Vec2::ZERO, 0.0) > 30.0 { 1 } else { 2 };
        let style = gen_range(0, 3);
        for i in 0..n {
            let y = if n == 1 {
                gen_range(b.y * 0.35, b.y * 0.65)
            } else {
                b.y * (0.28 + 0.44 * i as f32)
            };
            let path = match style {
                0 => Path::Sine {
                    y0: y,
                    amp: b.y * 0.14,
                    freq: 1.6,
                    speed: -36.0,
                    phase: i as f32 * PI,
                },
                _ => Path::Post {
                    at: vec2(b.x * gen_range(0.68, 0.84), y),
                    stay: 10.0,
                    exit: vec2(-55.0, 0.0),
                    spin: if style == 1 { 0.22 } else { 0.0 },
                },
            };
            let mut s = Ship::new(g.root.clone(), g.class, g.theme, vec2(b.x + 26.0 + i as f32 * 20.0, y));
            s.spawn = 0.0;
            s.ang = PI;
            scale_hp(&mut s.root, self.run.toughness() * 1.1);
            s.plan = Some(Box::new(s.root.clone()));
            let mut f = Foe::new(s, path, Role::Grunt);
            f.gene = id;
            self.foes.push(f);
        }
        self.run.lin.flew(id, n as u32);
    }

    /// Una bala dirigida a donde vas a estar cuando llegue.
    pub fn led_shot(&mut self, from: Vec2, speed: f32, kind: ShotKind) {
        let t = (from.distance(self.player) / speed.max(20.0)).min(1.3);
        let to = self.run.mind.foresee(t).unwrap_or(self.player);
        self.enemy_shot(from, dir_or(to - from, Vec2::NEG_X) * speed, kind);
    }
}
