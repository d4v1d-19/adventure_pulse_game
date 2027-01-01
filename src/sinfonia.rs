//! La Medusa definitiva canta.
//!
//! Cada voz suelta ondas. Donde dos crestas se juntan la luz se suma y quema; donde una cresta cae
//! sobre un valle se cancelan, y ahí no pasa nada. El dibujo que queda en la pantalla es de verdad
//! la interferencia de sus voces (`Choir::field`, la misma cuenta que `sinfonia.glsl`), y se mueve
//! cuando ellas cambian de lugar, de tono o de ritmo.
//!
//! Entre canción y canción pelea con lo mismo: anillos que solo duelen donde se cruzan, cuerdas
//! tendidas entre una voz y otra, y rondas.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{wince, Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::ultimos::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

const VOICES: usize = 5;
/// Dónde espera cada hija (la primera es ella).
const SEATS: [Vec2; VOICES] = [
    vec2(0.80, 0.50),
    vec2(0.66, 0.15),
    vec2(0.66, 0.86),
    vec2(0.38, 0.12),
    vec2(0.38, 0.90),
];

/// Quién canta cada vez, a qué largo de onda, cuánto dura y desde dónde quema.
struct Song {
    who: [bool; VOICES],
    wave: f32,
    len: f32,
    edge: f32,
    /// Qué tan rápido se corren los silencios.
    slide: f32,
}

const SONGS: [Song; 5] = [
    Song {
        who: [false, true, true, false, false],
        wave: 104.0,
        len: 3.8,
        edge: 0.50,
        slide: 1.5,
    },
    Song {
        who: [true, true, true, false, false],
        wave: 124.0,
        len: 4.4,
        edge: 0.46,
        slide: 1.2,
    },
    Song {
        who: [true, true, true, false, false],
        wave: 168.0,
        len: 4.8,
        edge: 0.46,
        slide: 0.5,
    },
    Song {
        who: [false, true, true, true, true],
        wave: 132.0,
        len: 5.4,
        edge: 0.42,
        slide: 0.0,
    },
    Song {
        who: [true, true, true, true, true],
        wave: 140.0,
        len: 7.6,
        edge: 0.40,
        slide: 0.5,
    },
];

/// De qué tamaño es ella (una hija: 0.66).
const BIG: f32 = 3.25;
/// Segundos de aviso antes de cada canción.
const WARN: f32 = 2.5;

pub struct Voice {
    pub pos: Vec2,
    up: f32,
    hp: f32,
    max: f32,
    /// Segundos que le quedan callada.
    mute: f32,
    phase: f32,
    hit: f32,
    sing: f32,
}

struct Ring {
    who: usize,
    wave: u32,
    c: Vec2,
    r: f32,
}

pub struct Choir {
    t: f32,
    voices: Vec<Voice>,
    rings: Vec<Ring>,
    pub knots: Vec<Vec2>,
    /// Número de onda de ahora.
    k: f32,
    /// Por dónde van las crestas.
    flow: f32,
    loud: f32,
    sure: f32,
    edge: f32,
    turn: f32,
    waves: u32,
    gone: f32,
}

impl Choir {
    pub fn new(b: Vec2) -> Choir {
        Choir {
            t: 0.0,
            voices: SEATS
                .iter()
                .map(|s| Voice {
                    pos: *s * b,
                    up: 0.0,
                    hp: 1.0,
                    max: 1.0,
                    mute: 0.0,
                    phase: 0.0,
                    hit: 0.0,
                    sing: 0.0,
                })
                .collect(),
            rings: Vec::new(),
            knots: Vec::new(),
            k: TAU / 120.0,
            flow: 0.0,
            loud: 0.0,
            sure: 0.0,
            edge: 0.5,
            turn: 0.0,
            waves: 0,
            gone: 0.0,
        }
    }

    /// Se calla y se va.
    pub fn fade(&mut self, k: f32) {
        self.rings.clear();
        for v in self.voices.iter_mut() {
            v.up *= k;
            v.sing *= k;
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.voices.iter_mut().for_each(|v| v.pos *= k);
        self.rings.iter_mut().for_each(|r| r.c *= k);
    }

    /// Cuánto suena en `p` (0 silencio, 1 todas a la vez) y por dónde va su cresta. La misma cuenta
    /// del shader.
    pub fn field(&self, p: Vec2, ahead: f32, song: usize) -> (f32, f32) {
        let (mut s, mut all) = (Vec2::ZERO, 0.0);
        for (i, v) in self.voices.iter().enumerate() {
            if v.sing < 0.01 {
                continue;
            }
            let later = ahead * drift(song, i);
            s += Vec2::from_angle(self.k * v.pos.distance(p) + v.phase + later) * v.sing;
            all += v.sing;
        }
        if all < 0.05 {
            return (0.0, 0.0);
        }
        (s.length() / all, s.y.atan2(s.x))
    }

    fn burns(&self, p: Vec2) -> bool {
        self.loud > 0.4 && self.field(p, 0.0, 0).0 > self.edge + 0.02
    }

    pub fn touch(&self, p: Vec2, on: bool) -> Option<Blow> {
        if on && self.burns(p) {
            return Some(Blow::Beam);
        }
        if self.knots.iter().any(|q| q.distance(p) < 4.0 + hitbox()) {
            return Some(Blow::Shot);
        }
        let near = self.voices[1..]
            .iter()
            .any(|v| v.up > 0.8 && v.mute <= 0.0 && v.pos.distance(p) < 13.0 + hitbox());
        near.then_some(Blow::Crash)
    }

    pub fn targets(&self, v: &mut Vec<Vec2>) {
        v.extend(
            self.voices[1..]
                .iter()
                .filter(|q| q.up > 0.9 && q.mute <= 0.0)
                .map(|q| q.pos),
        );
    }

    pub fn pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        for v in self.voices[1..].iter_mut() {
            let d = v.pos.distance(c);
            if d >= r0 && d < r1 && v.mute <= 0.0 {
                v.hp -= v.max * 0.5;
                v.hit = 0.1;
            }
        }
    }

    /// El silencio más cercano.
    pub fn refuge(&self, p: Vec2, b: Vec2) -> Option<Vec2> {
        let mut best = (f32::MAX, None);
        for i in 0..220 {
            // en espiral desde donde estás
            let r = 7.0 * (i as f32).sqrt() * 1.6;
            let q = p + Vec2::from_angle(i as f32 * 2.4) * r;
            if q.x < 12.0 || q.y < 16.0 || q.x > b.x * 0.62 || q.y > b.y - 10.0 {
                continue;
            }
            let e = self.field(q, 0.25, 0).0;
            let cost = r * 0.012 + (e - self.edge * 0.45).max(0.0) * 4.0;
            if cost < best.0 {
                best = (cost, Some(q));
            }
        }
        best.1
    }

    pub fn risk(&self, p: Vec2, t: f32, stage: Phase, st: f32) -> f32 {
        let mut c = 0.0;
        for q in &self.knots {
            let d = q.distance(p);
            c += if d < 9.0 {
                8.0
            } else {
                (1.0 - (d - 9.0) / 14.0).max(0.0) * 2.0
            };
        }
        for v in &self.voices[1..] {
            c += (1.0 - (v.pos.distance(p) - 14.0) / 14.0).clamp(0.0, 1.0) * 4.0;
        }
        let soon = stage == Phase::Warn && WARN - st < 0.7;
        if stage == Phase::On || soon {
            let e = self.field(p, t, 0).0;
            c += if e > self.edge - 0.06 { 12.0 } else { e * 2.0 };
        }
        c
    }

    pub fn lights(&self, v: &mut Vec<Light>, b: Vec2) {
        for q in self.voices[1..].iter().filter(|q| q.up > 0.2) {
            v.push(Light {
                pos: q.pos,
                z: 22.0,
                radius: 70.0,
                color: vec3(0.35, 0.95, 1.0),
                intensity: 0.8 * q.up * if q.mute > 0.0 { 0.2 } else { 1.0 },
            });
        }
        if self.loud > 0.2 {
            for i in 0..3 {
                v.push(Light {
                    pos: b * vec2(0.2 + 0.25 * i as f32, 0.5),
                    z: 40.0,
                    radius: 190.0,
                    color: vec3(1.0, 0.45, 0.75),
                    intensity: 0.9 * self.loud,
                });
            }
        }
    }

    fn up(&self) -> Vec<usize> {
        (0..VOICES)
            .filter(|i| self.voices[*i].mute <= 0.0 && self.voices[*i].up > 0.9)
            .collect()
    }
}

/// Cuánto adelanta cada voz su ritmo (radianes por segundo): así se corren los silencios.
fn drift(song: usize, i: usize) -> f32 {
    SONGS[song].slide * [0.0, 1.0, -0.6, 0.5, -1.0][i]
}

impl Game {
    /// Lo de siempre: las hijas en su lugar, los anillos que crecen y dónde se cruzan.
    pub fn choir_tick(&mut self, u: &mut Ultimo, c: &mut Choir, dt: f32) {
        let b = self.bounds;
        c.t += dt;
        c.flow += dt * 5.2;
        let song = u.busy().then_some(u.cast);
        let round = matches!(song, Some(3 | 4)) && !u.hush();
        // el coro gira: todas dan la vuelta al centro
        if round && u.stage == Phase::On {
            let way = if u.casts % 2 == 0 { 1.0 } else { -1.0 };
            c.turn += dt * way * 0.34 * ease(0.2, 1.4, u.st);
        } else if !round {
            c.turn *= (-1.4 * dt).exp();
        }
        let full = u.whole() && !u.hush();
        let strong = self.run.arms.pace() * 2.6;
        for (i, v) in c.voices.iter_mut().enumerate() {
            v.hit -= dt;
            if i == 0 {
                v.pos = u.pos;
                v.up = u.size;
            } else {
                let base = SEATS[i] * b;
                let mut goal = base
                    + vec2(
                        11.0 * (c.t * 0.9 + i as f32 * 1.7).sin(),
                        9.0 * (c.t * 1.2 + i as f32 * 2.3).cos(),
                    );
                if round {
                    let mid = b * vec2(0.47, 0.5);
                    let a = (i as f32 - 1.0) * TAU / 4.0 + 0.785 + c.turn;
                    goal = mid + Vec2::from_angle(a) * vec2(b.x * 0.30, b.y * 0.37);
                }
                let quick = if round { 3.4 } else { 2.2 };
                v.pos += (goal - v.pos) * (1.0 - (-quick * dt).exp());
                v.up += (if full { 1.0 } else { 0.0 } - v.up) * (1.0 - (-3.0 * dt).exp());
                if v.mute > 0.0 {
                    v.mute -= dt;
                    if v.mute <= 0.0 || u.busy() {
                        v.mute = 0.0;
                        v.hp = v.max;
                    }
                }
                if v.max < strong * 0.5 {
                    (v.hp, v.max) = (strong, strong);
                }
                if v.hp <= 0.0 && v.mute <= 0.0 && full {
                    v.mute = 9.0;
                    let p = v.pos;
                    self.boom(p, 8.0, Ramp::Magenta);
                    self.parts.burst(p, Ramp::Cyan, 26, 140.0, 0.7);
                    self.spawn_gems(p, 4);
                    self.add_score(700, p, false);
                    self.snd(Sfx::Split);
                }
            }
            let sings = song.is_some_and(|s| SONGS[s].who[i]);
            let goal = if sings { 1.0 } else { 0.0 };
            v.sing += (goal - v.sing) * (1.0 - (-6.0 * dt).exp());
        }
        // los anillos
        for r in c.rings.iter_mut() {
            r.r += dt * (78.0 + 0.10 * r.r);
        }
        let far = b.x.max(b.y) * 0.95;
        c.rings.retain(|r| r.r < far);
        c.knots.clear();
        if !u.busy() && full {
            for (n, a) in c.rings.iter().enumerate() {
                for z in c.rings[n + 1..].iter().filter(|z| z.wave == a.wave && z.who != a.who) {
                    let d = z.c - a.c;
                    let l = d.length().max(1.0);
                    if l > a.r + z.r || l < (a.r - z.r).abs() || a.r < 18.0 || z.r < 18.0 {
                        continue;
                    }
                    // donde se cortan dos círculos
                    let x = (a.r * a.r - z.r * z.r + l * l) / (2.0 * l);
                    let h = (a.r * a.r - x * x).max(0.0).sqrt();
                    let (e, n) = (d / l, vec2(-d.y, d.x) / l);
                    for s in [-1.0f32, 1.0] {
                        let q = a.c + e * x + n * h * s;
                        if q.x > -6.0 && q.y > -6.0 && q.x < b.x + 6.0 && q.y < b.y + 6.0 {
                            c.knots.push(q);
                        }
                    }
                }
            }
        }
    }

    /// Los ataques entre canción y canción. Dice si ya terminó el que va.
    pub fn choir_act(&mut self, u: &mut Ultimo, c: &mut Choir, dt: f32) -> bool {
        let (a, was) = (u.at, u.at - dt);
        let mark = |s: f32| was < s && a >= s;
        let bs = self.bspeed();
        let rage = u.rage();
        let n = c.voices.len();
        match u.act {
            // anillos: solo duelen donde se cruzan
            0 => {
                for w in 0..3 {
                    let from = 0.35 + 1.5 * w as f32;
                    for i in c.up() {
                        if mark(from + 0.16 * ((i + w) % n) as f32) {
                            if i == c.up()[0] {
                                c.waves += 1;
                                self.snd(Sfx::Bell);
                            }
                            let p = c.voices[i].pos;
                            c.rings.push(Ring {
                                who: i,
                                wave: w as u32,
                                c: p,
                                r: 4.0,
                            });
                            c.voices[i].hit = c.voices[i].hit.max(0.0);
                            self.push_wave(p, 0.7, 150.0);
                        }
                    }
                }
                a > 6.6
            }
            // cuerdas tendidas entre una y otra
            1 => {
                for (k, s) in [0.4f32, 1.75, 3.1].into_iter().enumerate() {
                    if !mark(s) {
                        continue;
                    }
                    let up = c.up();
                    for (x, &i) in up.iter().enumerate() {
                        for &j in &up[x + 1..] {
                            let want = match k {
                                0 => i == 0,
                                1 => i != 0,
                                _ => rage || (i + j) % 2 == 1,
                            };
                            if want {
                                let (p, q) = (c.voices[i].pos, c.voices[j].pos);
                                // la cuerda sigue de largo un poco, para que no haya rincones
                                let d = (q - p).normalize_or_zero() * 700.0;
                                let mut bm = Beam::now(p, q + d, 4.0, Ramp::Magenta, true);
                                bm.warn = 0.95;
                                bm.life = 0.42;
                                self.beams.push(bm);
                            }
                        }
                    }
                    self.snd(Sfx::LanceWarn);
                }
                if [0.4f32, 1.75, 3.1].into_iter().any(|s| mark(s + 0.95)) {
                    self.snd(Sfx::Bell);
                    self.snd(Sfx::LanceFire);
                    self.shake = self.shake.max(3.0);
                }
                a > 4.7
            }
            // una ronda: cada quien entra a su tiempo
            _ => {
                let gap = if rage { 0.30 } else { 0.38 };
                if a > 0.3 && a < 4.2 && (a / gap).floor() > (was / gap).floor() {
                    let up = c.up();
                    let turn = (a / gap) as usize;
                    let i = up[turn % up.len().max(1)];
                    let p = c.voices[i].pos;
                    let own = i == 0;
                    let k = if own { 16 } else { 9 };
                    let to = (self.player - p).to_angle();
                    for j in 0..k {
                        let ang = to + (j as f32 + 0.5) * TAU / k as f32;
                        let d = Vec2::from_angle(ang);
                        self.enemy_shot(
                            p + d * if own { 40.0 } else { 11.0 },
                            d * 62.0 * bs,
                            if own {
                                ShotKind::Orb
                            } else {
                                ShotKind::Ember(Ramp::Cyan)
                            },
                        );
                    }
                    self.ring_fx(p, 40.0, 0.35, Ramp::Magenta);
                    self.snd(Sfx::Chime);
                }
                a > 5.0
            }
        }
    }

    pub fn choir_warn(&mut self, u: &mut Ultimo, c: &mut Choir, dt: f32) -> bool {
        let s = &SONGS[u.cast];
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        u.dim_goal = 0.35 + 0.35 * ease(0.0, WARN, st);
        if mark(0.02) || was <= 0.0 {
            c.edge = s.edge;
            c.rings.clear();
            for (i, v) in c.voices.iter_mut().enumerate() {
                v.phase = gen_range(0.0, TAU) + i as f32;
            }
        }
        // el tono llega desde más grave
        let goal = TAU / s.wave;
        c.k += (goal - c.k) * (1.0 - (-4.0 * dt).exp());
        c.sure = ease(0.25, 1.1, st);
        for x in [1.0f32, 1.5, 2.0] {
            if mark(x) {
                self.snd(Sfx::Bell);
                for (i, v) in c.voices.iter().enumerate() {
                    if s.who[i] {
                        self.ring_fx(v.pos, 60.0 + 50.0 * x, 0.4, Ramp::Magenta);
                    }
                }
            }
        }
        // entre todas juntan el aire
        if gen_range(0.0, 1.0) < dt * 60.0 {
            let i = gen_range(0, VOICES);
            if s.who[i] {
                let q = c.voices[i].pos + rand_dir() * gen_range(40.0, 90.0);
                self.parts
                    .spark(q, (c.voices[i].pos - q) * 1.6, 0.6, 0.0, Ramp::Cyan, 1, true);
            }
        }
        st > WARN
    }

    pub fn choir_on(&mut self, u: &mut Ultimo, c: &mut Choir, dt: f32) -> bool {
        let s = &SONGS[u.cast];
        let (st, was) = (u.st, u.st - dt);
        u.dim_goal = 0.6;
        c.sure = 1.0 - ease(0.0, 0.2, st);
        c.loud = ease(0.0, 0.22, st) * (1.0 - ease(s.len - 0.3, s.len, st));
        if was <= 0.0 {
            self.snd(Sfx::Flood);
            self.snd(Sfx::Cry);
            self.shake = self.shake.max(8.0);
            self.flash = self.flash.max(0.2);
            self.push_wave(u.pos, 3.0, 460.0);
        }
        self.shake = self.shake.max(if u.last { 2.0 + 0.4 * st } else { 2.0 });
        if (st / 0.62).floor() > (was / 0.62).floor() && s.len - st > 0.5 {
            self.snd(Sfx::Flood);
        }
        // los silencios empiezan a correrse después de un respiro
        let on = ease(0.35, 1.3, st);
        for (i, v) in c.voices.iter_mut().enumerate() {
            v.phase = (v.phase + dt * on * drift(u.cast, i)).rem_euclid(TAU);
        }
        match u.cast {
            // el tono sube: los silencios se encogen
            2 => c.k = TAU / (s.wave - 74.0 * ease(0.5, s.len - 0.4, st)),
            4 => c.k = TAU / (s.wave - 36.0 * (st * 0.9).sin().max(0.0)),
            _ => {}
        }
        if u.bubble <= 0.0 && c.burns(self.player) {
            // aquí no hay dos segundos de gracia: hay que moverse ya
            self.invuln = self.invuln.min(0.9);
        }
        // la luz no distingue bandos
        for i in (0..self.foes.len()).rev() {
            let q = self.foes[i].ship.pos;
            if !self.foes[i].ship.dead && c.burns(q) && gen_range(0.0, 1.0) < dt * 9.0 {
                self.foe_hit(i, q, 2.4, vec2(-60.0, 0.0));
            }
        }
        self.ebullets.retain(|e| !c.burns(e.pos));
        if gen_range(0.0, 1.0) < dt * 50.0 {
            // motas que brincan en las crestas
            let b = self.bounds;
            let q = vec2(gen_range(0.0, b.x), gen_range(0.0, b.y));
            if c.field(q, 0.0, 0).0 > c.edge + 0.25 {
                let r = [Ramp::Magenta, Ramp::Gold, Ramp::Red][gen_range(0, 3)];
                self.parts.spark(q, rand_dir() * 40.0, 0.5, 1.0, r, 2, true);
            }
        }
        if st >= s.len {
            c.loud = 0.0;
            c.sure = 0.0;
            return true;
        }
        false
    }

    /// Se quedó sin voz: la luz vuelve a ella, y sube.
    pub fn choir_end(&mut self, u: &mut Ultimo, c: &mut Choir, dt: f32) -> bool {
        let b = self.bounds;
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        c.loud = 0.0;
        c.sure = 0.0;
        c.gone = ease(0.4, 3.6, st);
        u.dim_goal = 0.55 * (1.0 - c.gone);
        u.pos.y -= dt * 16.0 * ease(1.2, 2.6, st);
        u.size = 1.0 - 0.55 * ease(1.6, 4.0, st);
        for k in 0..5 {
            if mark(0.3 + 0.5 * k as f32) {
                self.snd(Sfx::Chime);
                self.ring_fx(u.pos, 60.0 + 70.0 * k as f32, 1.2, Ramp::Cyan);
                self.push_wave(u.pos, 1.0, 180.0);
            }
        }
        // plancton que sube por toda la pantalla
        let n = (4.0 * ease(0.2, 1.5, st)) as usize;
        for _ in 0..n {
            let q = vec2(gen_range(0.0, b.x), gen_range(b.y * 0.2, b.y + 6.0));
            let r = [Ramp::Cyan, Ramp::Magenta, Ramp::Cyan][gen_range(0, 3)];
            self.parts.spark(
                q,
                vec2(gen_range(-8.0, 8.0), -gen_range(14.0, 46.0)),
                1.6,
                0.3,
                r,
                1,
                true,
            );
        }
        st > END
    }

    pub fn choir_hit(&mut self, u: &mut Ultimo, c: &mut Choir, p: Vec2, r: f32, dmg: f32) -> bool {
        for v in c.voices[1..].iter_mut() {
            if v.up > 0.8 && v.mute <= 0.0 && v.pos.distance(p) < 15.0 + r {
                if u.stage == Phase::On {
                    // cantando no la callas
                    self.parts.burst(p, Ramp::Steel, 2, 90.0, 0.2);
                    return false;
                }
                v.hp -= dmg;
                v.hit = 0.05;
                // lo que le duele a una le duele a todas
                return true;
            }
        }
        let d = p - u.pos;
        vec2(d.x / (76.0 + r), d.y / (74.0 + r)).length() < u.size
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_choir(&self, u: &Ultimo, c: &Choir, mats: &Mats) {
        let b = self.bounds;
        let big = &mats.beasts;
        let t = c.t;
        // ── el campo ──
        if c.loud > 0.01 || c.sure > 0.01 {
            let mut q = Pose::new(b.ceil() + 2.0, Vec2::ZERO, t);
            q.p[0] = vec4(c.k, c.flow, c.loud, c.edge);
            q.p[1] = vec4(c.voices.len() as f32, c.sure, 0.05 * t, u.last as u8 as f32);
            for (i, v) in c.voices.iter().enumerate() {
                q.pts[i] = vec4(v.pos.x, v.pos.y, if v.sing < 0.01 { 0.0 } else { v.sing }, v.phase);
            }
            big.draw(&big.choir, Vec2::ZERO, &q);
        }
        // ── los anillos y sus nudos ──
        for r in &c.rings {
            let a = (1.0 - r.r / (b.x * 0.95)).clamp(0.0, 1.0);
            let col = if r.who == 0 { pal(28) } else { pal(17) };
            draw_poly_lines(r.c.x, r.c.y, 90, r.r, 0.0, 1.5, alpha(col, 0.20 + 0.5 * a));
        }
        for (i, q) in c.knots.iter().enumerate() {
            let q = q.round();
            let k = 0.5 + 0.5 * (t * 12.0 + i as f32).sin();
            disc(q, 5.0 + k, alpha(pal(26), 0.35));
            disc(q, 3.4, pal(28));
            disc(q, 1.6, WHITE);
        }
        // ── las hijas ──
        for (i, v) in c.voices.iter().enumerate().skip(1) {
            if v.up < 0.03 {
                continue;
            }
            // el hilo de luz que las une con ella
            if v.mute <= 0.0 && !u.hush() {
                let n = 9;
                for k in 1..n {
                    let f = k as f32 / n as f32;
                    let q = u.pos.lerp(v.pos, f) + vec2(0.0, 9.0 * (f * PI).sin() * (t * 2.0 + i as f32).sin());
                    let on = ((f * 3.0 - t * 1.6).rem_euclid(1.0) < 0.3) as u8 as f32;
                    draw_rectangle(
                        q.x.round(),
                        q.y.round(),
                        1.0,
                        1.0,
                        alpha(pal(18), (0.25 + 0.6 * on) * v.up),
                    );
                }
            }
            self.paint_jelly(big, v.pos, 0.66 * v.up, t + i as f32, v.hit, 0.0, v.sing, v.mute > 0.0);
        }
        // ── ella ──
        if u.size > 0.03 {
            let k = BIG * u.size;
            self.paint_arms(big, u.pos, k, t, u.rage());
            let rage = (u.rage() as u8 as f32).max(u.heat * 0.5);
            self.paint_jelly(big, u.pos, k, t, u.hit, rage, c.loud.max(c.sure * 0.5), false);
            if u.hush() {
                // se va haciendo de luz
                let g = ease(0.6, 3.0, u.st);
                disc(u.pos, 76.0 * u.size * g, alpha(pal(18), 0.16));
                disc(u.pos, 42.0 * u.size * g, alpha(WHITE, 0.22));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_jelly(
        &self,
        big: &crate::criaturas::Beasts,
        at: Vec2,
        k: f32,
        t: f32,
        hit: f32,
        rage: f32,
        sing: f32,
        mute: bool,
    ) {
        let (left, up) = (56.0, 27.0);
        let size = (vec2(left + 24.0, up * 2.0) * k).ceil();
        if size.x < 4.0 {
            return;
        }
        let mut q = Pose::new(size, (vec2(left, up) * k).floor(), t);
        let beat = (0.5 + 0.5 * (t * if sing > 0.3 { 5.2 } else { 2.6 }).sin()).max(0.0);
        let look = (self.player - at).to_angle();
        q.p[0] = vec4(beat, look, 1.0, k);
        q.p[1] = vec4(0.22 * wince(hit, t), 0.0, 1.0, rage);
        let was = big.air.get();
        if mute {
            big.air.set(vec4(0.32, 0.34, 0.46, 0.92));
        }
        big.draw(&big.jelly, at, &q);
        big.air.set(was);
    }

    /// Seis brazos largos que ondean hacia ti.
    fn paint_arms(&self, big: &crate::criaturas::Beasts, at: Vec2, k: f32, t: f32, rage: bool) {
        const N: usize = 10;
        for i in 0..6 {
            let f = i as f32 - 2.5;
            let base = at + vec2(-5.0, f * 6.2) * k;
            let long = (13.5 + 3.0 * (i as f32 * 1.9).sin()) * (0.55 + 0.45 * (k / BIG));
            let mut pts = vec![base];
            for j in 1..=N {
                let s = j as f32 / N as f32;
                let sway = 0.30 * f * 0.35 + 0.55 * s * (t * 1.9 - s * 4.2 + i as f32 * 1.1).sin();
                let d = Vec2::from_angle(PI - sway);
                pts.push(pts[j - 1] + d * long);
            }
            let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
            for p in &pts {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
            let at = (lo - 12.0).floor();
            let size = (hi - lo + 24.0).ceil() + 2.0;
            let mut q = Pose::new(size, Vec2::ZERO, t + i as f32 * 0.3);
            q.p[0] = vec4(0.0, 0.0, 1.0, 1.0);
            q.p[1] = vec4(0.0, 1.0, 1.0, 0.0);
            q.p[2] = vec4(N as f32, 0.0, 0.0, 0.0);
            for j in 0..N {
                let (a, z) = (pts[j] - at, pts[j + 1] - at);
                let r = |j: usize| (8.6 - 0.66 * j as f32) * (k / BIG);
                q.pts[j] = vec4(a.x, a.y, z.x, z.y);
                let tip = if j + 1 == N {
                    1.0 + if rage { 0.9 } else { 0.25 }
                } else {
                    0.0
                };
                q.pts[j + N] = vec4(r(j), r(j + 1), 0.0, tip);
            }
            big.draw(&big.jelly, at, &q);
        }
        let _ = line;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// En cada canción, y en cualquier momento, siempre hay silencios, y nunca es todo silencio.
    #[test]
    fn siempre_hay_donde_callarse() {
        macroquad::rand::srand(4);
        for b in [vec2(830.0, 383.0), vec2(681.0, 383.0), vec2(454.0, 340.0)] {
            for (n, s) in SONGS.iter().enumerate() {
                for _ in 0..12 {
                    let mut c = Choir::new(b);
                    c.k = TAU / s.wave;
                    c.edge = s.edge;
                    c.loud = 1.0;
                    for (i, v) in c.voices.iter_mut().enumerate() {
                        v.phase = gen_range(0.0, TAU);
                        v.sing = s.who[i] as u8 as f32;
                    }
                    let (mut safe, mut all) = (0, 0);
                    for x in 0..40 {
                        for y in 0..24 {
                            let p = b * vec2((x as f32 + 0.5) / 40.0 * 0.62, (y as f32 + 0.5) / 24.0);
                            all += 1;
                            safe += !c.burns(p) as u32;
                        }
                    }
                    let k = safe as f32 / all as f32;
                    assert!((0.22..0.80).contains(&k), "canción {n}: {k:.2} de silencio en {b}");
                }
            }
        }
    }
}
