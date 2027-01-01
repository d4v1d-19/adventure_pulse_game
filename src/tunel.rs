//! La Excavadora definitiva cava un túnel que no se acaba.
//!
//! Se pone de frente, en el centro, con la boca abierta. Adentro de la boca se ve la pantalla
//! entera: tu nave, ella, y adentro de su boca otra vez todo. Cuando se traga el mundo, la cámara
//! cae por ahí y lo de adentro pasa a ser lo de afuera, sin costura (`maw` en `COMP_FRAG`).
//!
//! Del fondo suben aros con un hueco. Crecen como crece lo que se acerca: despacio al principio y
//! de golpe al final. La forma del túnel (`Tunnel::shape`) es la misma cuenta que dibuja
//! `tunel.glsl`.

use crate::criaturas::Pose;
use crate::eventos::Meteor;
use crate::gfx::*;
use crate::jefes::{wince, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::ultimos::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Radio de la boca, en el mundo.
pub const MOUTH: f32 = 60.0;
/// Qué parte de ella queda libre entre los dientes cuando está abierta.
const HOLE: f32 = 0.70;
/// Medio grueso de un aro, en partes de su radio.
const THICK: f32 = 0.055;
/// Aros a la vez.
const HOOPS: usize = 14;

struct Hoop {
    /// Radio.
    r: f32,
    /// Huecos: (ángulo, medio ancho). El segundo puede no estar.
    gaps: [(f32, f32); 2],
    hue: f32,
    /// Ya pasó por donde estabas.
    past: bool,
}

/// Cómo viene el túnel cada vez.
struct Dig {
    sides: f32,
    /// Cuántos aros, cada cuánto sale uno y qué tan rápido crecen.
    hoops: u32,
    every: f32,
    speed: f32,
    gap: f32,
    two: bool,
    /// Cuánto cambia de lugar el hueco de un aro al otro.
    jump: f32,
    spin: f32,
    back: bool,
}

const DIGS: [Dig; 5] = [
    Dig {
        sides: 0.0,
        hoops: 7,
        every: 1.15,
        speed: 0.62,
        gap: 0.36,
        two: true,
        jump: 1.3,
        spin: 0.0,
        back: false,
    },
    Dig {
        sides: 6.0,
        hoops: 8,
        every: 1.10,
        speed: 0.66,
        gap: 0.36,
        two: true,
        jump: 1.4,
        spin: 0.42,
        back: false,
    },
    Dig {
        sides: 4.0,
        hoops: 8,
        every: 1.15,
        speed: 0.60,
        gap: 0.40,
        two: true,
        jump: 1.4,
        spin: -0.30,
        back: true,
    },
    // medios aros, de un lado y del otro
    Dig {
        sides: 3.0,
        hoops: 10,
        every: 0.95,
        speed: 0.62,
        gap: 1.20,
        two: false,
        jump: PI,
        spin: 0.20,
        back: false,
    },
    Dig {
        sides: 5.0,
        hoops: 14,
        every: 0.82,
        speed: 0.84,
        gap: 0.38,
        two: true,
        jump: 1.2,
        spin: 0.55,
        back: false,
    },
];

const WARN: f32 = 2.3;

pub struct Tunnel {
    hoops: Vec<Hoop>,
    /// Cuánto ha girado el túnel, y qué tan rápido va.
    pub turn: f32,
    sides: f32,
    /// Avance de la pared (en logaritmo), y su velocidad.
    flow: f32,
    pace: f32,
    /// Qué tan presente está el túnel (0: el lugar de siempre).
    on: f32,
    /// Qué tan locos van los colores.
    wild: f32,
    /// Boca abierta (0..1) y caída por ella: cuántas pantallas lleva.
    pub open: f32,
    pub dive: f32,
    dive_t: f32,
    out: u32,
    next: f32,
    last: f32,
    teeth: f32,
    size: f32,
    far: f32,
    pub light: f32,
}

impl Tunnel {
    pub fn new() -> Tunnel {
        Tunnel {
            hoops: Vec::new(),
            turn: 0.0,
            sides: 0.0,
            flow: 0.0,
            pace: 0.3,
            on: 0.0,
            wild: 0.0,
            open: 0.0,
            dive: 0.0,
            dive_t: 99.0,
            out: 0,
            next: 0.0,
            last: PI,
            teeth: 0.0,
            size: 0.0,
            far: 480.0,
            light: 0.0,
        }
    }

    /// Se cierra.
    pub fn fade(&mut self, k: f32, size: f32) {
        self.hoops.clear();
        self.on *= k;
        self.open *= k;
        self.dive = 0.0;
        self.size = size;
    }

    pub fn rescale(&mut self, k: Vec2) {
        for h in self.hoops.iter_mut() {
            h.r *= (k.x * k.y).sqrt();
        }
    }

    /// Radio de la boca con todo y dientes.
    pub fn reach(&self) -> f32 {
        MOUTH * 1.20 * self.size
    }

    /// Qué tan lejos del centro queda `v` para un túnel de tantos lados (la misma cuenta del shader).
    fn shape(&self, v: Vec2) -> f32 {
        let r = v.length();
        if self.sides < 2.5 {
            return r;
        }
        let step = TAU / self.sides;
        let a = (v.y.atan2(v.x) - self.turn + step * 0.5).rem_euclid(step) - step * 0.5;
        // las esquinas quedan en el radio; las caras, más adentro. Se suaviza para que no corte
        let flat = (step * 0.5).cos();
        r * (a.cos() / (1.0 + flat) * 2.0)
    }

    fn in_gap(&self, h: &Hoop, v: Vec2, pad: f32) -> bool {
        let a = v.y.atan2(v.x) - self.turn;
        h.gaps.iter().any(|(g, w)| {
            let d = (a - g + PI).rem_euclid(TAU) - PI;
            *w > 0.0 && d.abs() < w - pad / v.length().max(20.0)
        })
    }

    pub fn hits(&self, p: Vec2, c: Vec2) -> bool {
        let v = p - c;
        let r = self.shape(v);
        self.hoops
            .iter()
            .any(|h| (r - h.r).abs() < h.r * THICK * 0.8 + hitbox() * 0.5 && !self.in_gap(h, v, hitbox() * 0.5))
    }

    /// El aro que va a llegar primero a donde estás.
    fn coming(&self, r: f32) -> Option<&Hoop> {
        let out = self.pace >= 0.0;
        self.hoops
            .iter()
            .filter(|h| if out { h.r < r * 1.04 } else { h.r > r * 0.96 })
            .min_by(|a, b| (a.r - r).abs().total_cmp(&(b.r - r).abs()))
    }

    pub fn refuge(&self, p: Vec2, c: Vec2) -> Vec2 {
        let v = p - c;
        let r = v.length().max(1.0);
        let ring = MOUTH * 2.3;
        let a = v.y.atan2(v.x);
        let Some(h) = self.coming(self.shape(v)) else {
            return c + Vec2::from_angle(a) * (r + (ring - r) * 0.5);
        };
        // al hueco más cercano, por el camino corto
        let best = h
            .gaps
            .iter()
            .filter(|g| g.1 > 0.0)
            .map(|g| (g.0 + self.turn - a + PI).rem_euclid(TAU) - PI)
            .min_by(|x, y| x.abs().total_cmp(&y.abs()))
            .unwrap_or(0.0);
        c + Vec2::from_angle(a + best.clamp(-0.7, 0.7)) * (r + (ring - r) * 0.4)
    }

    pub fn risk(&self, p: Vec2, c: Vec2, t: f32) -> f32 {
        let v = p - c;
        let r = self.shape(v);
        let mut k = 0.0;
        for h in &self.hoops {
            let hr = h.r * (self.pace * t).exp();
            let d = (r - hr).abs() - h.r * THICK;
            if d < 15.0 && !self.in_gap(h, v, 3.5) {
                k += if d < 4.0 { 9.0 } else { 3.0 * (1.0 - d / 15.0) };
            }
        }
        let near = v.length() - self.reach();
        k + (1.0 - near / 16.0).clamp(0.0, 1.0) * 6.0
    }

    /// Está cayendo por su boca: nadie pelea.
    pub fn falling(&self) -> bool {
        self.dive_t < DIVE
    }
}

/// Lo que tarda en tragarse la pantalla.
const DIVE: f32 = 1.7;

impl Game {
    /// La boca, para la composición: centro y radio en el mundo, y cuánto se ha caído por ella.
    pub fn maw_hole(&self) -> Option<(Vec2, f32, f32)> {
        let u = self.last_boss()?;
        match &u.body {
            Body::Tunnel(c) if c.open > 0.02 && u.size > 0.05 => {
                // (la misma abertura que `op` en el shader)
                let k = 0.24 + (HOLE - 0.24) * c.open;
                Some((u.pos, MOUTH * c.size * k, c.dive))
            }
            _ => None,
        }
    }

    pub fn tunnel_tick(&mut self, u: &mut Ultimo, c: &mut Tunnel, dt: f32) {
        let b = self.bounds;
        let mid = b * 0.5;
        c.size = u.size;
        c.far = b.length() * 0.5 + 20.0;
        if u.whole() {
            u.pos += (mid - u.pos) * (1.0 - (-3.0 * dt).exp());
        }
        let here = u.whole() && !u.hush();
        if here {
            // le apuntas siempre al centro
            let d = u.pos - self.player;
            self.aim = angle_lerp(self.aim, d.y.atan2(d.x), 1.0 - (-14.0 * dt).exp());
            // no te deja pegarte a la boca
            let l = d.length().max(1.0);
            let least = c.reach() + 9.0;
            if l < least {
                self.player -= d / l * (least - l);
            }
        } else if u.stage != Phase::Old {
            self.aim = angle_lerp(self.aim, 0.0, 1.0 - (-6.0 * dt).exp());
            if self.aim.sin().abs() < 0.01 && self.aim.cos() > 0.0 {
                self.aim = 0.0;
            }
        }
        // la pared corre sola; cuando va en serio, más
        let want = match u.stage {
            Phase::On | Phase::Warn => DIGS[u.cast].speed * if DIGS[u.cast].back { -1.0 } else { 1.0 },
            Phase::Hot => 0.08,
            Phase::End => 0.9,
            _ => 0.34,
        };
        c.pace += (want - c.pace) * (1.0 - (-2.5 * dt).exp());
        c.flow += c.pace * dt;
        c.teeth += dt * (0.8 + 3.0 * c.pace.abs()) * if u.stage == Phase::Hot { 0.1 } else { 1.0 };
        let spin = if u.stage == Phase::On {
            DIGS[u.cast].spin * if u.casts % 2 == 0 { 1.0 } else { -1.0 }
        } else {
            0.05
        };
        c.turn += spin * dt;
        let on = match u.stage {
            Phase::Old => 0.0,
            Phase::Rise => ease(1.4, 3.0, u.st),
            Phase::End => 1.0 - ease(2.0, 3.4, u.st),
            _ => 1.0,
        };
        c.on += (on - c.on) * (1.0 - (-5.0 * dt).exp());
        let wild = if u.busy() { 1.0 } else { 0.25 };
        c.wild += (wild - c.wild) * (1.0 - (-2.0 * dt).exp());
        let open = match u.stage {
            Phase::Old => 0.0,
            Phase::Rise => ease(2.2, 3.2, u.st),
            Phase::Hot => 0.72,
            Phase::End => 1.0,
            _ => 1.0,
        };
        c.open += (open - c.open) * (1.0 - (-5.0 * dt).exp());
        c.dive_t += dt;
        // los aros
        let k = (c.pace * dt).exp();
        let me = c.shape(self.player - u.pos);
        for h in c.hoops.iter_mut() {
            h.r *= k;
        }
        let out = c.pace >= 0.0;
        let mut clean = false;
        for h in c.hoops.iter_mut().filter(|h| !h.past) {
            let gone = if out {
                h.r > me * (1.0 + THICK) + 5.0
            } else {
                h.r < me * (1.0 - THICK) - 5.0
            };
            if gone {
                h.past = true;
                clean = true;
            }
        }
        if clean && self.invuln <= 0.0 {
            // pasaste por el hueco: cuenta como roce
            self.snd(Sfx::Graze);
            self.charge_pulse(0.03);
        }
        let far = c.far;
        c.hoops.retain(|h| h.r < far * 1.35 && h.r > MOUTH * 0.9);
    }

    pub fn tunnel_act(&mut self, u: &mut Ultimo, c: &mut Tunnel, dt: f32) -> bool {
        let bs = self.bspeed();
        let (a, was) = (u.at, u.at - dt);
        let mark = |s: f32| was < s && a >= s;
        let rage = u.rage();
        let rim = MOUTH * 1.2;
        let over = match u.act {
            // esquirlas: brazos que giran
            0 => {
                let gap = if rage { 0.15 } else { 0.19 };
                if a > 0.4 && a < 3.6 && (a / gap).floor() > (was / gap).floor() {
                    let turn = a * 1.05 * if u.casts % 2 == 0 { 1.0 } else { -1.0 };
                    for k in 0..5 {
                        let d = Vec2::from_angle(turn + k as f32 * TAU / 5.0);
                        self.enemy_shot(u.pos + d * rim, d * 64.0 * bs, ShotKind::Rock);
                    }
                    if (a / gap) as u32 % 3 == 0 {
                        self.snd(Sfx::Thump);
                    }
                }
                a > 4.6
            }
            // escupe rocas: las que tú rompas sueltan chispas
            1 => {
                for (i, s) in [0.4f32, 1.2, 2.0, 2.8].into_iter().enumerate() {
                    if mark(s) {
                        let to = (self.player - u.pos).to_angle();
                        for k in -1..=1 {
                            let d = Vec2::from_angle(to + 0.55 * k as f32 + 0.25 * (i % 2) as f32);
                            self.meteors.push(Meteor::new(
                                u.pos + d * rim,
                                d * gen_range(84.0, 104.0),
                                if k == 0 { 2 } else { 1 },
                            ));
                        }
                        self.snd(Sfx::Shell);
                        self.shake = self.shake.max(3.0);
                        self.push_wave(u.pos, 1.0, 200.0);
                    }
                }
                a > 4.2
            }
            // aspira, y luego lo devuelve todo
            _ => {
                if mark(0.2) {
                    self.float_text(u.pos + vec2(0.0, -MOUTH * 1.5), "¡ASPIRA!", Ramp::Fire);
                    self.snd(Sfx::Charge);
                }
                let pull = ease(0.3, 1.0, a) * (1.0 - ease(2.5, 2.8, a));
                if pull > 0.0 {
                    let d = u.pos - self.player;
                    self.player += d.normalize_or_zero() * 62.0 * pull * dt;
                    self.shake = self.shake.max(1.5 * pull);
                    for _ in 0..2 {
                        let an = gen_range(0.0, TAU);
                        let q = u.pos + Vec2::from_angle(an) * gen_range(130.0, 380.0);
                        self.parts.spark(q, (u.pos - q) * 1.5, 0.6, 0.0, Ramp::Fire, 1, true);
                    }
                }
                if mark(3.0) {
                    self.snd(Sfx::Slam);
                    self.shake = self.shake.max(7.0);
                    self.push_wave(u.pos, 2.6, 420.0);
                    let to = (self.player - u.pos).to_angle();
                    for k in 0..22 {
                        // una corona con un hueco justo donde estabas
                        let an = to + (k as f32 + 0.5) * TAU / 22.0;
                        if k == 0 || k == 21 {
                            continue;
                        }
                        let d = Vec2::from_angle(an);
                        self.enemy_shot(u.pos + d * rim, d * 96.0 * bs, ShotKind::Shell);
                    }
                }
                a > 4.4
            }
        };
        if over {
            c.out = 0;
        }
        over
    }

    /// Se traga la pantalla: todo cae por su boca, y del otro lado el túnel es otro.
    pub fn tunnel_warn(&mut self, u: &mut Ultimo, c: &mut Tunnel, dt: f32) -> bool {
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        u.dim_goal = 0.2;
        if was <= 0.0 || mark(0.01) {
            self.ebullets.clear();
            self.meteors.clear();
            c.hoops.clear();
            c.out = 0;
            c.next = 0.0;
            self.snd(Sfx::Charge);
        }
        if mark(0.45) {
            c.dive_t = 0.0;
            self.snd(Sfx::Dive);
            self.snd(Sfx::Collapse);
            self.shake = self.shake.max(6.0);
        }
        if c.falling() && c.dive_t >= 0.0 {
            self.invuln = self.invuln.max(0.35);
            self.slowmo = self.slowmo.max(0.1);
            // dos pantallas de un jalón (tres en la última)
            let n = if u.last { 3.0 } else { 2.0 };
            let x = c.dive_t / DIVE;
            c.dive = n * ease(0.0, 1.0, x);
            self.fx.prism = self.fx.prism.max(2.0 * (x * PI).sin());
        } else {
            c.dive = 0.0;
        }
        // del otro lado, otra forma
        if c.dive_t > DIVE * 0.5 && st > 0.5 {
            c.sides = DIGS[u.cast].sides;
        }
        st > WARN + 0.1
    }

    pub fn tunnel_on(&mut self, u: &mut Ultimo, c: &mut Tunnel, dt: f32) -> bool {
        let d = &DIGS[u.cast];
        c.dive = 0.0;
        u.dim_goal = 0.15;
        self.shake = self.shake.max(if u.last { 2.4 } else { 1.4 });
        c.next -= dt;
        // cuando lo trae el Corazón ya hay bastante encima: huecos más anchos y aros más espaciados
        let (wide, slow) = if u.called { (1.3, 1.15) } else { (1.0, 1.0) };
        if c.next <= 0.0 && c.out < d.hoops {
            c.next = d.every * slow;
            c.out += 1;
            // el hueco brinca, pero no más de lo que da tiempo
            let way = if gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
            let hop = if d.jump >= PI {
                PI
            } else {
                way * gen_range(0.45, 1.0) * d.jump
            };
            let first = c.out == 1;
            let a = if first {
                // el primero se abre donde estás
                (self.player - u.pos).to_angle() - c.turn
            } else {
                c.last + hop
            };
            c.last = a;
            let other = if d.two {
                (a + PI + gen_range(-0.4, 0.4), d.gap * 0.9 * wide)
            } else {
                (0.0, 0.0)
            };
            let r = if d.back { c.far * 1.1 } else { MOUTH * 1.05 };
            c.hoops.push(Hoop {
                r,
                gaps: [(a, (d.gap * wide).min(1.45)), other],
                hue: (c.out as f32 * 0.137 + u.casts as f32 * 0.21).fract(),
                past: false,
            });
            self.snd(if c.out % 2 == 0 { Sfx::Thump } else { Sfx::Neon });
            self.push_wave(u.pos, 0.8, 220.0);
            self.parts.burst(u.pos, Ramp::Fire, 14, 180.0, 0.5);
        }
        // los disparos de ellos que tocan un aro se deshacen
        let mid = u.pos;
        let hit = |p: Vec2| c.hits(p, mid);
        self.ebullets.retain(|e| !hit(e.pos));
        for i in (0..self.foes.len()).rev() {
            let q = self.foes[i].ship.pos;
            if !self.foes[i].ship.dead && c.hits(q, mid) && gen_range(0.0, 1.0) < dt * 12.0 {
                self.foe_hit(i, q, 5.0, Vec2::ZERO);
            }
        }
        c.out >= d.hoops && c.hoops.iter().all(|h| h.past)
    }

    /// Se le acaba el túnel: luz al fondo, y sales del otro lado.
    pub fn tunnel_end(&mut self, u: &mut Ultimo, c: &mut Tunnel, dt: f32) -> bool {
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        if was <= 0.0 || mark(0.01) {
            c.hoops.clear();
            self.meteors.clear();
        }
        for x in [0.2f32, 0.55, 0.85, 1.1] {
            if mark(x) {
                self.boom(u.pos + rand_dir() * MOUTH, 9.0, Ramp::Fire);
                self.snd(Sfx::Boom3);
                self.shake = self.shake.max(7.0);
            }
        }
        if mark(1.2) {
            self.snd(Sfx::Dive);
        }
        // la última caída: y adentro ya no hay otra, hay luz
        c.dive = 1.0 * ease(1.2, 2.7, st);
        c.light = ease(1.0, 2.4, st);
        if mark(2.7) {
            c.dive = 0.0;
            self.flash = self.flash.max(0.8);
            self.snd(Sfx::Nova);
            self.push_wave(u.pos, 3.6, 480.0);
            for k in 0..4 {
                self.ring_fx(u.pos, 180.0 + 110.0 * k as f32, 1.0, Ramp::Gold);
            }
            for _ in 0..90 {
                let d = rand_dir();
                self.parts.spark(
                    u.pos + d * gen_range(4.0, 40.0),
                    d * gen_range(80.0, 380.0),
                    gen_range(0.6, 1.5),
                    0.8,
                    if gen_range(0, 3) == 0 { Ramp::Steel } else { Ramp::Fire },
                    3,
                    gen_range(0, 2) == 0,
                );
            }
        }
        if st >= 2.7 {
            c.dive = 0.0;
            u.size = 0.02;
            c.open = 0.0;
        }
        self.invuln = self.invuln.max(0.2);
        st > END - 0.7
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// El túnel va detrás de todo.
    pub fn draw_tunnel(&self, u: &Ultimo, c: &Tunnel, mats: &Mats) {
        let b = self.bounds;
        let big = &mats.beasts;
        if c.on < 0.01 && c.size < 0.03 {
            return;
        }
        let mut q = Pose::new(b.ceil() + 2.0, Vec2::ZERO, u.t);
        q.p[0] = vec4(u.pos.x, u.pos.y, c.flow, c.turn);
        q.p[1] = vec4(c.sides, MOUTH * c.size.max(0.02), c.on, c.wild);
        let mood = if u.stage == Phase::Hot {
            1.0
        } else {
            0.5 * wince(u.hit, u.t)
        };
        q.p[2] = vec4(c.teeth, c.open, mood, c.light);
        for (i, h) in c.hoops.iter().take(HOOPS).enumerate() {
            q.pts[2 * i] = vec4(h.r, h.gaps[0].0, h.gaps[0].1, h.hue);
            q.pts[2 * i + 1] = vec4(h.gaps[1].0, h.gaps[1].1, h.past as u8 as f32, 0.0);
        }
        big.draw(&big.tunnel, Vec2::ZERO, &q);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Todo aro tiene por dónde pasar, en cualquier forma y giro, y el hueco es cómodo.
    #[test]
    fn todo_aro_tiene_salida() {
        macroquad::rand::srand(3);
        for d in &DIGS {
            let mut c = Tunnel::new();
            c.sides = d.sides;
            c.size = 1.0;
            for _ in 0..60 {
                c.turn = gen_range(0.0, TAU);
                let a = gen_range(0.0, TAU);
                let mid = vec2(400.0, 190.0);
                for r in [110.0f32, 170.0, 260.0] {
                    c.hoops = vec![Hoop {
                        r,
                        gaps: [(a, d.gap), (0.0, 0.0)],
                        hue: 0.0,
                        past: false,
                    }];
                    // se busca el lugar del aro justo en medio del hueco
                    let dir = Vec2::from_angle(a + c.turn);
                    let near = (20..700)
                        .map(|k| mid + dir * k as f32)
                        .filter(|p| (c.shape(*p - mid) - r).abs() < 1.5)
                        .collect::<Vec<_>>();
                    assert!(!near.is_empty());
                    assert!(near.iter().all(|p| !c.hits(*p, mid)));
                    let wide = 2.0 * d.gap * r;
                    assert!(wide > 50.0, "hueco de {wide:.0}");
                    // y del otro lado sí pega
                    let back = mid - dir * (near[0] - mid).length();
                    // en el triángulo la esquina queda al doble de lejos que la cara
                    let hit = (-70..130).any(|k| c.hits(mid + (back - mid) * (1.0 + k as f32 * 0.01), mid));
                    assert!(hit, "{} lados", d.sides);
                }
            }
        }
    }
}
