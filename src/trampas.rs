//! Las trampas son de todos.
//!
//! Lo que te mata a ti también mata a tus enemigos: láseres, rocas, cometas, soles, plasma,
//! prensas, ondas de choque, el gas del disco... En cada cuadro se junta la lista de peligros
//! encendidos (`perils`) y se revisa contra cada nave pieza por pieza: un láser no baja una barra
//! de vida, corta. Si un enemigo cae así, la trampa te la pagan a ti.
//!
//! Y como las naves evolucionan, las que caen en trampas dejan crías que aprenden a esquivarlas
//! (`Genome::wary`): se apartan de las líneas de aviso igual que tú.
//!
//! También hay tanques de combustible a la deriva: los rompes tú (o un láser, o una roca) y
//! estallan con todo lo que tengan cerca.

use crate::acontecimientos::*;
use crate::dibujo::{disc, line};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::juego::*;
use crate::nova::Nova;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trap {
    Laser,
    Rock,
    Comet,
    Sun,
    Plasma,
    Press,
    Wave,
    Gas,
    Pit,
    Flare,
    Bolt,
    Mine,
    Tank,
    Star,
    Horn,
    Fish,
    Car,
    Show,
    Geyser,
    Bite,
    Lava,
    Thorn,
}

/// Un peligro que alguien puso en este cuadro: le pega a quien lo toque, sea quien sea. Los
/// acontecimientos los vuelven a poner cada vez, así no hay que enseñarle cada cosa nueva a las
/// trampas, a los choques y al piloto.
#[derive(Clone, Copy)]
pub struct Hazard {
    pub a: Vec2,
    pub b: Vec2,
    pub r: f32,
    pub trap: Trap,
    /// Cómo se llama si te pega a ti.
    pub blow: Blow,
    /// Cuánto le quita a una nave por golpe.
    pub dmg: f32,
}

impl Trap {
    pub fn name(self) -> &'static str {
        match self {
            Trap::Laser => "LÁSER",
            Trap::Rock => "PEDRADA",
            Trap::Comet => "COMETA",
            Trap::Sun => "QUEMADO",
            Trap::Plasma => "PLASMA",
            Trap::Press => "APLASTADO",
            Trap::Wave => "ONDA",
            Trap::Gas => "GAS",
            Trap::Pit => "TRAGADO",
            Trap::Flare => "LLAMARADA",
            Trap::Bolt => "RAYO",
            Trap::Mine => "MINA",
            Trap::Tank => "TANQUE",
            Trap::Star => "ESTRELLADO",
            Trap::Horn => "EMBESTIDO",
            Trap::Fish => "PESCADO",
            Trap::Car => "ATROPELLADO",
            Trap::Show => "PIROTECNIA",
            Trap::Geyser => "GÉISER",
            Trap::Bite => "MORDIDO",
            Trap::Lava => "DERRETIDO",
            Trap::Thorn => "ENREDADO",
        }
    }
}

/// La cuenta de lo que cae en trampas.
#[derive(Default)]
pub struct Trampas {
    /// Lo que está golpeando ahora mismo (para saber de quién es la baja).
    pub now: Option<Trap>,
    /// Bajas seguidas y cuánto falta para que se corte la racha.
    pub chain: u32,
    left: f32,
    next_tank: f32,
}

enum Shape {
    /// Un tramo encendido. Con `own`, quien lo dispara está en la punta `a` y no se corta solo.
    Line {
        a: Vec2,
        b: Vec2,
        w: f32,
        own: bool,
    },
    Disc(Vec2, f32),
    Slab(Rect),
    /// Una onda de la supernova o del agujero negro.
    Arc(usize),
}

struct Peril {
    shape: Shape,
    trap: Trap,
    dmg: f32,
}

fn nearest(p: Vec2, a: Vec2, b: Vec2) -> (Vec2, f32) {
    let ab = b - a;
    let l = ab.length_squared().max(0.0001);
    let t = ((p - a).dot(ab) / l).clamp(0.0, 1.0);
    (a + ab * t, t)
}

impl Peril {
    /// Dónde toca a una nave que está en `p` y mide `reach`.
    fn touch(&self, p: Vec2, reach: f32, nova: &Nova, out: &mut Vec<Vec2>) {
        out.clear();
        match self.shape {
            Shape::Line { a, b, w, own } => {
                let (q, _) = nearest(p, a, b);
                let d = q.distance(p);
                if d > reach + w || (own && a.distance(p) < reach + 4.0) {
                    return;
                }
                let dir = dir_or(b - a, Vec2::X);
                let half = (reach * reach - d * d).max(0.0).sqrt() + 1.0;
                let mut s = -half;
                while s <= half {
                    let z = q + dir * s;
                    if (z - a).dot(dir) >= 0.0 && (b - z).dot(dir) >= 0.0 {
                        out.push(z);
                    }
                    s += 3.5;
                }
            }
            Shape::Disc(c, r) => {
                if c.distance(p) > reach + r {
                    return;
                }
                let d = dir_or(p - c, Vec2::X);
                for t in [0.0, 0.55, -0.55, 1.1, -1.1] {
                    out.push(c + rot(d, t) * r * 0.92);
                }
                out.push(c);
            }
            Shape::Slab(r) => {
                let q = vec2(p.x.clamp(r.x, r.x + r.w), p.y.clamp(r.y, r.y + r.h));
                if q.distance(p) < reach {
                    for k in 0..4 {
                        out.push(q + dir_or(p - q, Vec2::Y) * (k as f32 * 2.5));
                    }
                }
            }
            Shape::Arc(i) => {
                let Some(f) = nova.fronts.get(i) else { return };
                let d = p - nova.core;
                let l = d.length();
                if (l - f.r).abs() > reach + f.w * 0.5 || f.r < 8.0 {
                    return;
                }
                let a = d.y.atan2(d.x);
                let n = (reach / 4.0).ceil() as i32;
                for k in -n..=n {
                    let z = a + k as f32 * 4.0 / f.r;
                    if !f.open(z) {
                        out.push(nova.core + Vec2::from_angle(z) * f.r);
                    }
                }
            }
        }
    }
}

/// Lo que pega una roca, según su tamaño.
const ROCK: [f32; 5] = [0.0, 2.6, 5.5, 14.0, 40.0];

// ───────────────────────────── tanques ─────────────────────────────

/// Tanque de combustible a la deriva: estalla con todo lo que tenga cerca.
pub struct Tank {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub hp: f32,
    pub hit: f32,
    /// Segundos para que estalle (negativo = entero).
    pub fuse: f32,
}

/// Hasta dónde llega la explosión de un tanque.
pub const TANK_R: f32 = 58.0;
/// Hasta dónde te alcanza a ti: un poco menos.
const TANK_YOU: f32 = 40.0;

impl Game {
    /// Todo lo que está encendido y le hace daño a quien lo toque.
    fn perils(&self) -> Vec<Peril> {
        let mut v = Vec::new();
        let mut add = |shape, trap, dmg| v.push(Peril { shape, trap, dmg });
        for b in self.beams.iter().filter(|b| b.active()) {
            let w = b.width * 0.5;
            add(
                Shape::Line {
                    a: b.a,
                    b: b.b,
                    w,
                    own: true,
                },
                Trap::Laser,
                2.4,
            );
        }
        for p in self.pairs.iter().filter(|p| p.laser_on()) {
            let (a, b) = (p.a, p.b);
            add(
                Shape::Line {
                    a,
                    b,
                    w: 1.0,
                    own: false,
                },
                Trap::Laser,
                2.4,
            );
        }
        let x = &self.x;
        for c in x.comets.iter().filter(|c| c.warn <= 0.0) {
            add(Shape::Disc(c.pos, 13.0), Trap::Comet, 9.0);
        }
        for s in &x.suns {
            add(Shape::Disc(s.pos, s.radius() * 0.9), Trap::Sun, 3.0);
        }
        for a in x.plasma.iter().filter(|a| a.grow() > 0.15) {
            for w in a.points(self.bounds, false).windows(2) {
                let (a, b) = (w[0], w[1]);
                add(
                    Shape::Line {
                        a,
                        b,
                        w: 2.0,
                        own: false,
                    },
                    Trap::Plasma,
                    2.4,
                );
            }
        }
        for b in &self.blocks {
            if let Some((_, phase, _)) = b.press {
                // solo aplasta mientras cae o está cerrada
                if press_ext(x.press_t + phase) > 0.45 {
                    add(Shape::Slab(b.rect), Trap::Press, 7.0);
                }
            }
        }
        for g in self.globs.iter().filter(|g| g.warn <= 0.0) {
            add(Shape::Disc(g.pos, 4.0), Trap::Plasma, 3.0);
        }
        for h in self.holes.iter().filter(|h| h.strength() > 0.5) {
            add(Shape::Disc(h.pos, 9.0), Trap::Pit, 60.0);
        }
        for i in 0..self.nova.fronts.len() {
            add(Shape::Arc(i), Trap::Wave, 2.6);
        }
        for h in &self.hazards {
            add(
                Shape::Line {
                    a: h.a,
                    b: h.b,
                    w: h.r,
                    own: false,
                },
                h.trap,
                h.dmg,
            );
        }
        for k in self.hole.clumps.iter().filter(|k| k.t > 0.6) {
            let p = self.nova.core + Vec2::from_angle(k.a) * k.r;
            add(Shape::Disc(p, k.size), Trap::Gas, 4.0);
        }
        v
    }

    /// Un golpe que no diste tú, pero que cuenta como tuyo.
    pub fn trap_hit(&mut self, fi: usize, p: Vec2, dmg: f32, push: Vec2, k: Trap) -> bool {
        let was = self.traps.now.replace(k);
        let hit = self.foe_hit(fi, p, dmg * self.run.toughness().max(1.0), push);
        self.traps.now = was;
        hit
    }

    pub fn update_traps(&mut self, dt: f32) {
        self.traps.left -= dt;
        if self.traps.left <= 0.0 {
            self.traps.chain = 0;
        }
        self.update_tanks(dt);
        if dt <= 0.0 || self.foes.is_empty() {
            return;
        }
        self.dodge();
        let list = self.perils();
        let b = self.bounds;
        let mut pts = Vec::new();
        for fi in 0..self.foes.len() {
            let f = &mut self.foes[fi];
            f.scald -= dt;
            let (p, reach) = (f.ship.pos, f.ship.reach);
            let seen = p.x > -4.0 && p.x < b.x + 4.0 && p.y > -8.0 && p.y < b.y + 8.0;
            if f.scald > 0.0 || f.ship.dead || !f.ship.solid() || !seen {
                continue;
            }
            let Some(soft) = softness(f.role) else { continue };
            for q in &list {
                q.touch(p, reach, &self.nova, &mut pts);
                let mut last: Option<Vec2> = None;
                for z in &pts {
                    // un golpe por pieza, más o menos
                    if last.is_some_and(|l| l.distance(*z) < 7.0) {
                        continue;
                    }
                    if self.trap_hit(fi, *z, q.dmg * soft, p - *z, q.trap) {
                        last = Some(*z);
                        self.parts.burst(*z, Ramp::Gold, 2, 80.0, 0.2);
                    }
                    if self.foes[fi].ship.dead {
                        break;
                    }
                }
                if last.is_some() {
                    self.foes[fi].scald = 0.09;
                }
                if self.foes[fi].ship.dead {
                    break;
                }
            }
        }
        self.rocks_vs_foes();
    }

    /// Las rocas chocan con quien se les ponga enfrente, y el golpe es de los dos.
    fn rocks_vs_foes(&mut self) {
        let b = self.bounds;
        let mut mi = 0;
        while mi < self.meteors.len() {
            let m = &self.meteors[mi];
            let (c, r, v, k) = (m.pos, m.radius(), m.vel, ROCK[(m.level as usize).min(4)]);
            let mut crash = None;
            if k > 0.0 && c.x < b.x {
                for fi in 0..self.foes.len() {
                    let f = &self.foes[fi];
                    let Some(soft) = softness(f.role) else { continue };
                    if f.scald > 0.0
                        || f.ship.dead
                        || !f.ship.solid()
                        || f.ship.pos.distance(c) > f.ship.reach + r
                        || f.ship.pos.x > b.x
                    {
                        continue;
                    }
                    let d = dir_or(f.ship.pos - c, Vec2::X);
                    for t in [0.0, 0.6, -0.6] {
                        let q = c + rot(d, t) * r * 0.9;
                        if self.trap_hit(fi, q, k * soft, v, Trap::Rock) {
                            self.foes[fi].scald = 0.3;
                            crash = Some(q);
                            break;
                        }
                    }
                    if crash.is_some() {
                        break;
                    }
                }
            }
            if let Some(q) = crash {
                self.parts.burst(q, Ramp::Fire, 8, 90.0, 0.3);
                self.meteor_hit(mi, 5.0, q);
            }
            mi += 1;
        }
    }

    /// Hacia dónde se aparta cada nave: las que saben, de las trampas; y a todas las jala un
    /// agujero que tengan cerca.
    fn dodge(&mut self) {
        let lin = &self.run.lin;
        let (beams, comets, holes, tanks) = (&self.beams, &self.x.comets, &self.holes, &self.x.tanks);
        for f in self.foes.iter_mut() {
            if f.wary < 0.0 {
                f.wary = match f.role {
                    Role::Elite => 0.6,
                    Role::Nemesis => 0.85,
                    Role::Grunt if crate::gfx::DEBUG && std::env::var("PULSO_LISTAS").is_ok() => 0.9,
                    Role::Grunt => lin.get(f.gene).map_or(0.1, |g| g.wary),
                    _ => 0.0,
                };
            }
            let (p, reach) = (f.ship.pos, f.ship.reach);
            let mut want = Vec2::ZERO;
            for h in holes {
                let d = h.pos - p;
                let l = d.length().max(1.0);
                if l < 105.0 && softness(f.role).is_some() {
                    want += d / l * (105.0 - l) * 0.9 * h.strength();
                }
            }
            if f.wary > 0.12 {
                let safe = reach + 15.0;
                let mut flee = |a: Vec2, b: Vec2, safe: f32| {
                    let (q, _) = nearest(p, a, b);
                    let l = p.distance(q);
                    if l < safe && a.distance(p) > reach + 4.0 {
                        let side = rot(dir_or(b - a, Vec2::X), PI * 0.5);
                        want += dir_or(p - q, side) * (safe - l) * f.wary * 1.6;
                    }
                };
                for b in beams {
                    flee(b.a, b.b, safe);
                }
                for c in comets {
                    flee(c.pos, c.pos + dir_or(c.vel, Vec2::NEG_X) * 900.0, safe + 12.0);
                }
                for k in tanks {
                    let l = k.pos.distance(p);
                    if l < TANK_R {
                        want += dir_or(p - k.pos, Vec2::Y) * (TANK_R - l) * f.wary;
                    }
                }
            }
            f.want = want.clamp_length_max(46.0);
        }
    }

    /// Cayó en una trampa: bono, racha y una lección para sus crías.
    pub fn trapped(&mut self, k: Trap, pos: Vec2, count: usize, gene: u16) {
        let t = &mut self.traps;
        t.chain += 1;
        t.left = 2.6;
        let n = t.chain;
        self.run.trapped += 1;
        self.run.lin.burn(gene);
        self.note(&format!("trampa {k:?}"));
        self.add_score(120 * n.min(12) as u64, pos, false);
        self.spawn_gems(pos, 2 + count as u32 / 3);
        self.charge_pulse(0.03);
        let text = if n > 1 {
            format!("¡{}! X{n}", k.name())
        } else {
            format!("¡{}!", k.name())
        };
        self.float_text(pos - vec2(0.0, 10.0), text, Ramp::Gold);
        match self.run.trapped {
            1 => {
                self.tip = Some((
                    "LAS TRAMPAS SON DE TODOS".into(),
                    "LLÉVALOS HACIA ELLAS: PAGAN MÁS".into(),
                    6.0,
                ));
            }
            8 => self
                .run
                .mind
                .say("USAS MIS TRAMPAS CONTRA MIS HIJAS. VAN A APRENDER A ESQUIVARLAS."),
            30 => self.run.mind.say("TREINTA. YA NI SIQUIERA LES DISPARAS."),
            _ => {}
        }
    }

    // ───────────────────────── tanques ─────────────────────────

    /// Suelta un tanque (a veces dos o tres) cada tanto. Lo llama la oleada.
    pub fn random_tank(&mut self, dt: f32) {
        self.traps.next_tank -= dt;
        if self.traps.next_tank > 0.0 || self.stage_t < 7.0 || empty_stage() {
            return;
        }
        self.traps.next_tank = gen_range(10.0, 16.0);
        if self.x.tanks.len() > 3 || self.x.shop.is_some() || self.x.pocket > 0.0 {
            return;
        }
        let b = self.bounds;
        let y = gen_range(b.y * 0.2, b.y * 0.8);
        for i in 0..[1, 1, 2, 3][gen_range(0, 4)] {
            self.drop_tank(vec2(
                b.x + 12.0 + 30.0 * i as f32,
                (y + gen_range(-34.0, 34.0) * i as f32).clamp(22.0, b.y - 16.0),
            ));
        }
        if !self.run.saw_tank {
            self.run.saw_tank = true;
            self.tip = Some((
                "TANQUE DE COMBUSTIBLE".into(),
                "RÓMPELO CUANDO PASEN CERCA. LEJOS DE TI".into(),
                6.0,
            ));
        }
    }

    pub fn drop_tank(&mut self, pos: Vec2) {
        self.x.tanks.push(Tank {
            pos,
            vel: vec2(-gen_range(14.0, 24.0), gen_range(-4.0, 4.0)),
            ang: gen_range(-0.4, 0.4),
            hp: 3.0,
            hit: 0.0,
            fuse: -1.0,
        });
    }

    fn update_tanks(&mut self, dt: f32) {
        if self.x.tanks.is_empty() {
            return;
        }
        let scroll = self.scroll_speed;
        let b = self.bounds;
        let list = self.perils();
        let (player, alive) = (self.player, self.alive);
        let mut booms = Vec::new();
        let mut pts = Vec::new();
        for i in 0..self.x.tanks.len() {
            let p = self.x.tanks[i].pos;
            // también los rompe cualquier peligro que los alcance
            let burnt = p.x < b.x
                && (list.iter().any(|q| {
                    q.touch(p, 6.0, &self.nova, &mut pts);
                    !pts.is_empty()
                }) || self
                    .meteors
                    .iter()
                    .any(|m| m.level > 0 && m.pos.distance(p) < m.radius() + 6.0));
            let k = &mut self.x.tanks[i];
            if burnt && k.fuse < 0.0 {
                k.fuse = 0.22;
            }
            k.hit -= dt;
            if k.fuse >= 0.0 {
                k.fuse -= dt;
                if k.fuse <= 0.0 {
                    k.hp = 0.0;
                    booms.push(k.pos);
                }
            }
            // si lo empujas con la nave, se va para ese lado
            let d = k.pos - player;
            if alive && d.length() < 13.0 {
                k.vel += dir_or(d, Vec2::X) * 420.0 * dt;
                k.ang += 3.0 * dt;
            }
            let drift = vec2(-14.0 - scroll * 0.35, 0.0);
            k.vel += (drift - k.vel) * (1.0 - (-0.5 * dt).exp());
            k.pos += k.vel * dt;
            k.pos.y = k.pos.y.clamp(12.0, b.y - 10.0);
            k.ang += 0.25 * dt;
        }
        self.x
            .tanks
            .retain(|k| k.hp > 0.0 && k.pos.x > -20.0 && k.pos.x < b.x + 140.0);
        for p in booms {
            self.tank_blast(p);
        }
    }

    /// La bala en `p` le pegó a un tanque.
    pub fn tank_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(k) = self.x.tanks.iter_mut().find(|k| k.pos.distance(p) < 8.0 + r) else {
            return false;
        };
        k.hit = 0.05;
        k.hp = (k.hp - dmg).max(0.01);
        if k.hp < 0.05 && k.fuse < 0.0 {
            k.fuse = 0.26;
            self.snd(Sfx::Charge);
        }
        true
    }

    pub fn tank_blast(&mut self, p: Vec2) {
        self.boom(p, 13.0, Ramp::Fire);
        self.ring_fx(p, 300.0, 0.25, Ramp::Gold);
        self.push_wave(p, 2.2, 300.0);
        self.parts.burst(p, Ramp::Fire, 60, 190.0, 0.7);
        self.flash_light(p, vec3(1.0, 0.7, 0.3), 220.0, 3.0, 0.45);
        self.shake = self.shake.max(6.0);
        self.snd(Sfx::Boom2);
        for fi in 0..self.foes.len() {
            let f = &self.foes[fi];
            let (q, reach) = (f.ship.pos, f.ship.reach);
            if f.ship.dead || q.distance(p) > TANK_R + reach * 0.5 {
                continue;
            }
            let Some(soft) = softness(f.role) else { continue };
            // el lado que mira a la explosión y después el centro
            let edge = q + dir_or(p - q, Vec2::X) * (reach * 0.5).min(p.distance(q));
            self.trap_hit(fi, edge, 9.0 * soft, q - p, Trap::Tank);
            if !self.foes[fi].ship.dead {
                self.trap_hit(fi, q, 9.0 * soft, q - p, Trap::Tank);
            }
        }
        // cadena: otros tanques, minas y rocas
        for k in self.x.tanks.iter_mut() {
            if k.fuse < 0.0 && k.pos.distance(p) < TANK_R {
                k.fuse = 0.14;
            }
        }
        for m in self.x.mines.iter_mut() {
            if m.fuse < 0.0 && m.pos.distance(p) < TANK_R {
                m.fuse = 0.1;
            }
        }
        for mi in (0..self.meteors.len()).rev() {
            if self.meteors[mi].pos.distance(p) < TANK_R {
                let q = self.meteors[mi].pos;
                self.meteor_hit(mi, 12.0, q);
            }
        }
        self.ebullets.retain(|e| e.pos.distance(p) > TANK_R * 0.8);
        self.titan_blast(p, TANK_R);
        let boss = if self.staging() || self.debut() {
            None
        } else {
            self.boss.take()
        };
        if let Some(mut boss) = boss {
            let mut out = std::mem::take(&mut self.boss_out);
            let mut v = Vec::new();
            boss.bodies(&mut v);
            for (c, r) in v {
                if c.distance(p) < TANK_R + r && boss.hit(c, 2.0, 12.0, &mut out) {
                    break;
                }
            }
            self.boss = Some(boss);
            self.boss_out = out;
        }
        if self.player.distance(p) < TANK_YOU {
            self.hurt_by(Blow::Fire);
        }
    }

    pub fn draw_tanks(&self) {
        let t = self.time;
        for k in &self.x.tanks {
            let p = k.pos.floor();
            let foe = self
                .foes
                .iter()
                .any(|f| !f.ship.dead && f.ship.pos.distance(p) < TANK_R + f.ship.reach * 0.5);
            let me = self.player.distance(p) < TANK_YOU + 8.0;
            let armed = k.fuse >= 0.0;
            // el alcance solo se ve cuando hay alguien adentro: ese es el momento
            if armed || foe || me {
                let c = if me { pal(8) } else { pal(10) };
                let a = if armed { 1.0 } else { 0.55 + 0.25 * (t * 9.0).sin() };
                let n = 26;
                for i in 0..n {
                    let q = (i as f32 + (t * 1.2).fract()) * TAU / n as f32;
                    let d = p + Vec2::from_angle(q) * TANK_R;
                    draw_rectangle(d.x.floor(), d.y.floor(), 2.0, 2.0, alpha(c, a));
                }
                if armed {
                    disc(p, TANK_R * (1.0 - k.fuse / 0.26).clamp(0.0, 1.0), alpha(pal(9), 0.16));
                }
            }
            let d = Vec2::from_angle(k.ang);
            let up = rot(d, -PI * 0.5);
            let lit = k.hit > 0.0 || (armed && (k.fuse * 34.0).fract() < 0.5);
            let body = if lit { WHITE } else { pal(8) };
            line(p - d * 9.0, p + d * 9.0, 12.0, pal(25));
            line(p - d * 8.0, p + d * 8.0, 10.0, body);
            if !lit {
                line(p - d * 8.0 - up * 3.5, p + d * 8.0 - up * 3.5, 3.0, pal(7));
                line(p - d * 7.0 + up * 3.0, p + d * 7.0 + up * 3.0, 1.0, pal(29));
                for x in [-3.0, 1.0, 5.0] {
                    line(p + d * (x - 1.0) + up * 4.5, p + d * (x - 3.0) - up * 4.5, 2.0, pal(10));
                }
            }
            line(p + d * 8.0, p + d * 11.0, 4.0, pal(22));
            if (t * 2.0 + k.ang).fract() < 0.35 {
                disc(p + d * 11.0, 1.5, pal(26));
            }
        }
    }

    pub fn tank_lights(&self, v: &mut Vec<Light>) {
        for k in &self.x.tanks {
            let hot = k.fuse >= 0.0;
            v.push(Light {
                pos: k.pos,
                z: 12.0,
                radius: if hot { 90.0 } else { 42.0 },
                color: vec3(1.0, 0.5, 0.2),
                intensity: if hot { 1.8 } else { 0.55 },
            });
        }
    }
}

/// Cuánto le duelen las trampas a cada quien. A un coloso y a un jefe final, nada.
fn softness(r: Role) -> Option<f32> {
    match r {
        Role::Colossus | Role::Final => None,
        Role::Forged => Some(0.25),
        Role::Nemesis | Role::Elite => Some(0.5),
        _ => Some(1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nova::Front;

    #[test]
    fn un_laser_toca_solo_lo_que_cruza() {
        let nova = Nova::default();
        let mut pts = Vec::new();
        let beam = |own| Peril {
            shape: Shape::Line {
                a: vec2(0.0, 50.0),
                b: vec2(400.0, 50.0),
                w: 1.0,
                own,
            },
            trap: Trap::Laser,
            dmg: 1.0,
        };
        beam(true).touch(vec2(200.0, 55.0), 14.0, &nova, &mut pts);
        assert!(pts.len() > 5 && pts.iter().all(|p| (p.y - 50.0).abs() < 0.01));
        beam(true).touch(vec2(200.0, 80.0), 14.0, &nova, &mut pts);
        assert!(pts.is_empty());
        // quien lo dispara no se corta a sí mismo
        beam(true).touch(vec2(4.0, 50.0), 14.0, &nova, &mut pts);
        assert!(pts.is_empty());
        beam(false).touch(vec2(4.0, 50.0), 14.0, &nova, &mut pts);
        assert!(!pts.is_empty());
    }

    #[test]
    fn por_el_hueco_de_la_onda_se_pasa() {
        let mut nova = Nova::default();
        nova.core = vec2(200.0, 100.0);
        let mut f = Front::ring(1, 0.4, 60.0, 0.0, 3);
        f.r = 80.0;
        let gap = f.gaps[0].0;
        nova.fronts.push(f);
        let wave = Peril {
            shape: Shape::Arc(0),
            trap: Trap::Wave,
            dmg: 1.0,
        };
        let mut pts = Vec::new();
        wave.touch(nova.core + Vec2::from_angle(gap) * 80.0, 8.0, &nova, &mut pts);
        assert!(pts.is_empty());
        wave.touch(nova.core + Vec2::from_angle(gap + PI) * 80.0, 8.0, &nova, &mut pts);
        assert!(!pts.is_empty());
    }
}
