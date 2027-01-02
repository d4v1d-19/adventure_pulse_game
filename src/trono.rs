//! Realidad 404: aquí el jefe final eres tú.
//!
//! Tu nave mide cinco veces más, disparas como disparan los jefes y arriba está tu barra de
//! vida. Enfrente hay un grupo de héroes con naves iguales a la tuya: esquivan, rozan tus
//! balas, se quejan de la dificultad y vuelven a entrar mientras les queden vidas.

use crate::dibujo::{disc, line, ring};
use crate::gfx::*;
use crate::jefes::Beam;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

struct Hero {
    pos: Vec2,
    vel: Vec2,
    goal: Vec2,
    think: f32,
    fire: f32,
    inv: f32,
    /// Segundos para volver a entrar (0 = está jugando).
    out: f32,
    gone: bool,
    look: usize,
    talk: f32,
    line: usize,
}

struct Orb {
    pos: Vec2,
    vel: Vec2,
    t: f32,
}

#[derive(Default)]
pub struct Throne {
    heroes: Vec<Hero>,
    shots: Vec<Orb>,
    darts: Vec<(Vec2, Vec2)>,
    pub hp: f32,
    /// Vidas que le quedan al grupo.
    pub lives: i32,
    act: u32,
    at: f32,
    beat: f32,
    spin: f32,
    rage: bool,
    hit: f32,
    quiet: f32,
    end: f32,
    /// Tamaño de tu nave (1 = normal).
    pub grow: f32,
    lost: bool,
}

/// Colores de cada héroe: casco y brillo.
const PAINT: [(usize, usize); 6] = [(18, 17), (10, 9), (12, 13), (29, 28), (19, 21), (30, 4)];
const TAGS: [&str; 6] = ["P1", "P2", "P3", "P4", "P5", "P6"];

/// Lo que dicen los que te enfrentan.
const CHAT: [&str; 14] = [
    "¡ES ENORME!",
    "¿QUIÉN BALANCEÓ ESTO?",
    "¡AL PUNTO BLANCO!",
    "¡CÚBREME!",
    "ROCEN LAS BALAS",
    "YA CASI CAE",
    "¿TIENE OTRA FASE?",
    "NO VI ESE LÁSER",
    "¡PULSO, PULSO!",
    "OTRA VEZ ESTE JEFE",
    "¡ESO NO ME DIO!",
    "ESPEREN, ME LLAMAN",
    "¿ALGUIEN LLEVA ESCUDO?",
    "ERA MI ÚLTIMA VIDA",
];

pub const THRONE_HP: f32 = 100.0;
const BODY: f32 = 17.0;

impl Throne {
    pub fn debug_end(&mut self) {
        self.lives = 0;
        for h in self.heroes.iter_mut() {
            h.out = 0.1;
        }
    }

    /// Vidas que les quedan entre todos, contando a los que están jugando.
    pub fn left(&self) -> i32 {
        self.lives + self.heroes.iter().filter(|h| !h.gone && h.out <= 0.0).count() as i32
    }

    pub fn rescale(&mut self, k: Vec2) {
        for h in self.heroes.iter_mut() {
            h.pos *= k;
            h.goal *= k;
        }
        for s in self.shots.iter_mut() {
            s.pos *= k;
        }
        for s in self.darts.iter_mut() {
            s.0 *= k;
        }
    }
}

impl Game {
    pub fn start_throne(&mut self) {
        let b = self.bounds;
        let heroes = (0..6)
            .map(|i| Hero {
                pos: vec2(-30.0 - 16.0 * i as f32, b.y * (0.15 + 0.14 * i as f32)),
                vel: Vec2::ZERO,
                goal: b * vec2(0.2, 0.5),
                think: 0.0,
                fire: 1.0 + 0.2 * i as f32,
                inv: 1.5,
                out: 0.0,
                gone: false,
                look: i,
                talk: 0.0,
                line: 0,
            })
            .collect();
        self.rift.throne = Throne {
            heroes,
            hp: THRONE_HP,
            lives: 9,
            grow: 1.0,
            quiet: 1.6,
            ..Default::default()
        };
    }

    /// Hacia dónde apunta y dónde se para tu nave mientras eres el jefe.
    fn sit_down(&mut self, dt: f32) {
        let b = self.bounds;
        let t = self.rift.t;
        self.aim = angle_lerp(self.aim, PI, 1.0 - (-5.0 * dt).exp());
        let th = &mut self.rift.throne;
        let want = if th.end > 0.0 && th.lost { 1.0 } else { 3.0 };
        th.grow += (want - th.grow) * (1.0 - (-2.6 * dt).exp());
        if t < 1.5 {
            // el trono está a la derecha
            let k = 1.0 - (-4.0 * dt).exp();
            self.player.x += (b.x * 0.80 - self.player.x) * k;
            self.invuln = 0.1;
        }
        self.player.x = self.player.x.max(b.x * 0.52);
    }

    pub fn update_throne(&mut self, dt: f32) {
        let b = self.bounds;
        self.sit_down(dt);
        let me = self.player;
        let mut th = std::mem::take(&mut self.rift.throne);
        th.hit = (th.hit - dt).max(0.0);
        th.quiet -= dt;
        let fight = self.rift.t > 1.6 && th.end <= 0.0;

        // ── tus ataques ──
        if fight {
            th.at += dt;
            th.beat -= dt;
            let rage = if th.rage { 1.35 } else { 1.0 };
            let near = th
                .heroes
                .iter()
                .filter(|h| h.out <= 0.0 && !h.gone)
                .map(|h| h.pos)
                .min_by(|a, c| a.distance_squared(me).total_cmp(&c.distance_squared(me)));
            let to = near.map_or(PI, |p| (p - me).to_angle());
            let mut put = |a: f32, v: f32| {
                if th.shots.len() < 420 {
                    let d = Vec2::from_angle(a);
                    th.shots.push(Orb {
                        pos: me + d * 18.0,
                        vel: d * v,
                        t: 0.0,
                    });
                }
            };
            match th.act % 5 {
                // abanicos apuntados
                0 if th.beat <= 0.0 => {
                    th.beat = 0.42 / rage;
                    for k in -4..=4 {
                        put(to + k as f32 * 0.13, 118.0);
                    }
                    self.snd(Sfx::Missile);
                }
                // espiral
                1 if th.beat <= 0.0 => {
                    th.beat = 0.055 / rage;
                    th.spin += 0.21;
                    for k in 0..3 {
                        put(th.spin + k as f32 * TAU / 3.0, 92.0);
                        put(-th.spin + k as f32 * TAU / 3.0, 74.0);
                    }
                }
                // anillos con hueco
                2 if th.beat <= 0.0 => {
                    th.beat = 0.62 / rage;
                    let gap = to + gen_range(-0.7, 0.7);
                    for k in 0..34 {
                        let a = k as f32 * TAU / 34.0;
                        let off = (a - gap + PI).rem_euclid(TAU) - PI;
                        if off.abs() > 0.2 {
                            put(a, 104.0);
                        }
                    }
                    self.snd(Sfx::Boom1);
                }
                // el láser del jefe: tú lo mueves
                3 if th.beat <= 0.0 => {
                    th.beat = 9.0;
                    self.snd(Sfx::LanceWarn);
                }
                // lluvia hacia adelante
                4 if th.beat <= 0.0 => {
                    th.beat = 0.09 / rage;
                    put(PI + gen_range(-0.62, 0.62), gen_range(80.0, 160.0));
                    put(PI + gen_range(-0.62, 0.62), gen_range(80.0, 160.0));
                }
                _ => {}
            }
            if th.act % 5 == 3 {
                let warn = th.at < 0.8;
                for y in if th.rage {
                    vec![-26.0f32, 0.0, 26.0]
                } else {
                    vec![0.0f32]
                } {
                    let a = me + vec2(-30.0, y);
                    self.beams.push(Beam::now(
                        a,
                        vec2(-10.0, a.y),
                        if warn { 1.0 } else { 8.0 },
                        Ramp::Magenta,
                        warn,
                    ));
                }
                if th.at - dt < 0.8 && th.at >= 0.8 {
                    self.snd(Sfx::LanceFire);
                    self.shake = self.shake.max(5.0);
                }
            }
            if th.at > 2.7 {
                th.at = 0.0;
                th.beat = 0.25;
                th.act += 1;
            }
        }
        for s in th.shots.iter_mut() {
            s.pos += s.vel * dt;
            s.t += dt;
        }
        th.shots
            .retain(|s| s.pos.x > -8.0 && s.pos.x < b.x + 8.0 && s.pos.y > -8.0 && s.pos.y < b.y + 8.0);

        // ── los héroes ──
        let laser = fight && th.act % 5 == 3 && th.at > 0.8;
        let lanes: Vec<f32> = if fight && th.act % 5 == 3 {
            if th.rage {
                vec![me.y - 26.0, me.y, me.y + 26.0]
            } else {
                vec![me.y]
            }
        } else {
            vec![]
        };
        let shots = &th.shots;
        let mut hurt = Vec::new();
        let mut back = 0;
        let lives = th.lives;
        for (i, h) in th.heroes.iter_mut().enumerate() {
            h.talk -= dt;
            if h.gone {
                continue;
            }
            if h.out > 0.0 {
                h.out -= dt;
                if h.out <= 0.0 {
                    if lives - back > 0 {
                        back += 1;
                        h.pos = vec2(-14.0, b.y * gen_range(0.2, 0.8));
                        h.vel = vec2(90.0, 0.0);
                        h.inv = 2.0;
                    } else {
                        h.gone = true;
                    }
                }
                continue;
            }
            h.inv -= dt;
            h.think -= dt;
            if h.think <= 0.0 {
                h.think = gen_range(0.7, 1.6);
                h.goal = vec2(
                    b.x * gen_range(0.10, 0.44),
                    (me.y + gen_range(-0.42, 0.42) * b.y).clamp(18.0, b.y - 14.0),
                );
            }
            // esquivan mirando hacia adelante, como tú; no son perfectos
            let mut push = Vec2::ZERO;
            for s in shots.iter() {
                let d = s.pos - h.pos;
                if d.length_squared() > 60.0 * 60.0 {
                    continue;
                }
                let v2 = s.vel.length_squared().max(1.0);
                let tt = (-d.dot(s.vel) / v2).clamp(0.0, 0.6);
                let c = d + s.vel * tt;
                let l = c.length();
                if l < 13.0 {
                    let away = if l < 1.0 {
                        rot(dir_or(s.vel, Vec2::X), PI * 0.5)
                    } else {
                        -c / l
                    };
                    push += away * (13.0 - l) / 13.0 * (1.1 - tt);
                }
            }
            for y in &lanes {
                let d = h.pos.y - y;
                if d.abs() < 24.0 {
                    push.y += if d >= 0.0 { 1.3 } else { -1.3 };
                }
            }
            let to = h.goal - h.pos;
            let want = dir_or(to, Vec2::ZERO) * to.length().min(26.0) * 3.0 + push * 165.0;
            h.vel += (want.clamp_length_max(128.0) - h.vel) * (1.0 - (-9.0 * dt).exp());
            h.pos = (h.pos + h.vel * dt).clamp(vec2(8.0, 12.0), vec2(b.x * 0.56, b.y - 8.0));
            if h.inv <= 0.0 {
                let shot = shots.iter().any(|s| s.pos.distance(h.pos) < 5.4);
                let burned = laser && lanes.iter().any(|y| (y - h.pos.y).abs() < 7.0);
                if shot || burned {
                    hurt.push(i);
                }
            }
            h.fire -= dt;
            if h.fire <= 0.0 && fight {
                h.fire = 0.42;
                for y in [-3.0f32, 3.0] {
                    th.darts.push((h.pos + vec2(8.0, y), vec2(255.0, 0.0)));
                }
            }
        }
        th.lives -= back;
        for i in hurt {
            let h = &mut th.heroes[i];
            let p = h.pos;
            h.out = 1.7;
            h.talk = 0.0;
            self.boom(p, 6.0, Ramp::Cyan);
            self.run.ships += 1;
            self.add_score(350, p, true);
            self.spawn_gems(p, 3);
            if gen_range(0, 3) == 0 {
                th.quiet = th.quiet.min(0.1);
            }
        }

        // ── sus balas contra ti ──
        let mut took = 0.0;
        th.darts.retain_mut(|(p, v)| {
            *p += *v * dt;
            if p.distance(me) < BODY {
                took += 1.0;
                return false;
            }
            p.x < b.x + 8.0
        });
        if took > 0.0 && fight {
            th.hp -= took * 0.62;
            th.hit = 0.07;
            for _ in 0..2 {
                self.parts
                    .burst(me - vec2(BODY, gen_range(-8.0, 8.0)), Ramp::Gold, 3, 70.0, 0.2);
            }
            if th.hp < THRONE_HP * 0.5 && !th.rage {
                // como todo buen jefe, tienes segunda fase
                th.rage = true;
                self.banner("SEGUNDA FASE", "TODO BUEN JEFE TIENE UNA", Ramp::Magenta);
                self.fx.phase(me);
                self.push_wave(me, 2.6, 380.0);
                self.shake = 10.0;
                self.snd(Sfx::Slam);
                for k in 0..40 {
                    let d = Vec2::from_angle(k as f32 * TAU / 40.0);
                    th.shots.push(Orb {
                        pos: me + d * 18.0,
                        vel: d * 130.0,
                        t: 0.0,
                    });
                }
            }
        }

        // ── charla ──
        if th.quiet <= 0.0 && th.end <= 0.0 {
            th.quiet = gen_range(1.6, 2.8);
            let on: Vec<usize> = (0..th.heroes.len())
                .filter(|&i| th.heroes[i].out <= 0.0 && !th.heroes[i].gone)
                .collect();
            if !on.is_empty() {
                let h = &mut th.heroes[on[gen_range(0, on.len())]];
                h.talk = 1.9;
                h.line = gen_range(0, CHAT.len());
            }
        }

        // ── final ──
        if fight {
            if th.hp <= 0.0 {
                th.lost = true;
                th.end = 0.01;
                th.shots.clear();
                self.banner("TE GANARON", "ESTA VEZ LES TOCÓ A ELLOS", Ramp::Red);
                self.boom(me, 14.0, Ramp::Fire);
                self.invuln = 0.0;
                self.hurt_by(crate::flaqueza::Blow::Shot);
                // perder aquí también cuesta un casco del lado de acá
                if self.rift.phase == crate::grieta::Phase::In {
                    self.rift.hull = (self.rift.hull - 1).max(1);
                    self.hull = self.rift.hull;
                }
            } else if th.heroes.iter().all(|h| h.gone) || self.rift.t > 75.0 {
                th.end = 0.01;
                self.banner("FIN DEL JUEGO", "PARA ELLOS", Ramp::Gold);
                self.snd(Sfx::Victory);
                // ganaste siendo el jefe: el trono se va contigo
                self.earn_form(crate::flota::Form::Throne, me);
                self.fx.phase(b * 0.5);
                self.run.mind.say("ASÍ SE SIENTE. ¿VERDAD QUE NO ES TAN FÁCIL?");
            }
        } else if th.end > 0.0 {
            th.end += dt;
        }
        let (done, won) = (th.end > 3.4, !th.lost);
        self.rift.throne = th;
        if done {
            self.close_rift(won);
        }
    }

    pub fn throne_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let mut out = Vec::new();
        for h in self.rift.throne.heroes.iter_mut() {
            let l = h.pos.distance(c);
            if h.out <= 0.0 && !h.gone && l >= r0 && l < r1 {
                h.out = 2.2;
                out.push(h.pos);
            }
        }
        for p in out {
            self.boom(p, 7.0, Ramp::Magenta);
            self.spawn_gems(p, 3);
        }
        self.rift
            .throne
            .darts
            .retain(|(p, _)| !(r0..r1).contains(&p.distance(c)));
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_throne(&self, atlas: &Atlas) {
        let th = &self.rift.throne;
        let t = self.time;
        for (p, _) in &th.darts {
            line(*p - vec2(6.0, 0.0), *p, 1.0, pal(10));
            draw_rectangle(p.x.floor() - 1.0, p.y.floor(), 2.0, 1.0, WHITE);
        }
        for h in &th.heroes {
            if h.out > 0.0 || h.gone || !self.rift_side(h.pos.x) {
                continue;
            }
            if h.inv > 0.0 && (t * 16.0).fract() < 0.45 {
                continue;
            }
            let (a, c) = PAINT[h.look % PAINT.len()];
            draw_triangle(
                h.pos + vec2(3.0, 6.0) + vec2(8.0, 0.0),
                h.pos + vec2(3.0, 6.0) + vec2(-6.0, -6.0),
                h.pos + vec2(3.0, 6.0) + vec2(-6.0, 6.0),
                Color::new(0.0, 0.0, 0.0, 0.35),
            );
            let bank = (h.vel.y * 0.004).clamp(-0.4, 0.4);
            let base = pal(a);
            atlas.draw(PLAYER_ID, h.pos, bank, Color::new(base.r, base.g, base.b, 1.0));
            let k = 5.0 + 3.0 * (t * 40.0 + h.look as f32).sin().abs();
            line(h.pos - vec2(6.0 + k, 0.0), h.pos - vec2(5.0, 0.0), 2.0, pal(c));
        }
        for s in &th.shots {
            let blink = (t * 10.0 + s.t).fract() < 0.5;
            let p = s.pos.floor();
            draw_rectangle(p.x - 2.0, p.y - 1.0, 5.0, 3.0, pal(27));
            draw_rectangle(p.x - 1.0, p.y - 2.0, 3.0, 5.0, pal(27));
            draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, if blink { pal(26) } else { pal(28) });
            draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
        }
    }

    /// Tu nave cuando mides cinco veces más: el mismo dibujo, con los píxeles grandes.
    pub fn draw_giant(&self, atlas: &Atlas) -> bool {
        let g = self.rift.throne.grow;
        if self.rift.world != Some(crate::grieta::World::Throne) || !self.rift.on() || g < 1.08 {
            return false;
        }
        let t = self.time;
        let th = &self.rift.throne;
        let p = self.player;
        let shake = if th.hit > 0.0 { rand_dir() } else { Vec2::ZERO };
        atlas.draw_big(
            self.run.form.hull(),
            p + vec2(6.0, 12.0),
            self.heading(),
            g,
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        let c = if th.rage {
            Color::new(1.0, 0.62, 0.80, 1.0)
        } else {
            WHITE
        };
        // corona de jefe: anillos de púas girando
        for (n, r, w) in [(12, 27.0f32, 0.7f32), (8, 34.0, -0.5)] {
            for k in 0..n {
                let a = t * w + k as f32 * TAU / n as f32;
                let q = p + Vec2::from_angle(a) * r * (g / 3.0);
                let d = Vec2::from_angle(a);
                draw_triangle(
                    q + d * 5.0,
                    q + rot(d, PI * 0.5) * 2.5,
                    q - rot(d, PI * 0.5) * 2.5,
                    if th.rage { pal(26) } else { pal(28) },
                );
            }
        }
        ring(p, 30.0 * g / 3.0, alpha(pal(27), 0.7));
        atlas.draw_big(self.run.form.hull(), p + shake, self.heading(), g, c);
        let l = 12.0 + 7.0 * (t * 36.0).sin().abs();
        line(p + vec2(17.0, 0.0), p + vec2(17.0 + l, 0.0), 6.0, pal(17));
        line(p + vec2(17.0, 0.0), p + vec2(17.0 + l * 0.6, 0.0), 3.0, pal(18));
        disc(p, 3.0, pal(26));
        disc(p, 1.5, WHITE);
        true
    }

    /// Nombres y globos de los héroes.
    pub fn draw_throne_labels(&self, txt: &Txt, mats: &Mats) {
        let th = &self.rift.throne;
        for h in &th.heroes {
            if h.out > 0.0 || h.gone || !self.rift_side(h.pos.x) {
                continue;
            }
            let q = self.to_view(h.pos).round();
            if h.talk > 0.0 {
                let s = CHAT[h.line];
                let w = txt.width(s, 8);
                let x = (q.x - w * 0.4).max(6.0);
                let y = (q.y - 15.0).max(26.0);
                gl_use_default_material();
                draw_rectangle(x - 3.0, y - 8.0, w + 6.0, 11.0, WHITE);
                draw_triangle(
                    vec2(q.x, y + 3.0),
                    vec2(q.x + 6.0, y + 3.0),
                    vec2(q.x + 1.0, y + 8.0),
                    WHITE,
                );
                gl_use_material(&mats.text_scene);
                txt.draw(s, x, y, 8, pal(25));
            } else {
                let s = TAGS[h.look % 6];
                let x = (q.x - txt.width(s, 8) * 0.5).round();
                txt.draw(s, x, q.y - 9.0, 8, pal(PAINT[h.look % 6].0));
            }
        }
    }
}
