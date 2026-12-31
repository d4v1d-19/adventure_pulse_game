//! Neópolis: hora pico, reflectores, fuegos artificiales y un cartel con tu nave.

use crate::dibujo::{dashed, disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{Beam, ShotKind};
use crate::juego::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::zonas::Ev;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

struct Lane {
    y: f32,
    dir: f32,
    v: f32,
    next: f32,
    t: f32,
    /// Segundos que le quedan soltando carros.
    left: f32,
}

struct Car {
    pos: Vec2,
    v: f32,
    long: f32,
    paint: usize,
    hp: f32,
    hit: f32,
    honk: bool,
}

struct Spot {
    base: Vec2,
    pos: Vec2,
    seen: f32,
    rest: f32,
    t: f32,
    seed: f32,
}

const EYE: f32 = 31.0;

/// Un cohete de feria: sube, estalla y dibuja algo.
pub struct Rocket {
    from: Vec2,
    pub to: Vec2,
    t: f32,
    len: f32,
    shape: u8,
    ramp: Ramp,
    trail: f32,
}

#[derive(Default)]
pub struct Urbe {
    lanes: Vec<Lane>,
    cars: Vec<Car>,
    spots: Vec<Spot>,
    pub rockets: Vec<Rocket>,
    /// El cartel: segundos y cazadores que faltan.
    wanted: Option<(f32, u32)>,
    turn: u32,
}

impl Urbe {
    pub fn rescale(&mut self, k: Vec2) {
        for l in self.lanes.iter_mut() {
            l.y *= k.y;
        }
        for c in self.cars.iter_mut() {
            c.pos *= k;
        }
        for s in self.spots.iter_mut() {
            s.base *= k;
            s.pos *= k;
        }
        for r in self.rockets.iter_mut() {
            r.from *= k;
            r.to *= k;
        }
    }
}

const PARTY: [Ramp; 6] = [Ramp::Gold, Ramp::Magenta, Ramp::Cyan, Ramp::Lime, Ramp::Red, Ramp::Fire];

/// Lo que dibuja un cohete: hacia dónde sale cada chispa (largo 1 = la orilla).
pub fn firework(shape: u8, turn: f32) -> Vec<Vec2> {
    let on = |a: f32| Vec2::from_angle(a);
    let mut v = Vec::new();
    match shape % 8 {
        0 => (0..26).for_each(|k| v.push(on(k as f32 * TAU / 26.0 + turn))),
        1 => {
            // corazón
            for k in 0..28 {
                let a = k as f32 * TAU / 28.0;
                let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
                v.push(vec2(16.0 * a.sin().powi(3), -y) / 15.5);
            }
        }
        2 => {
            // estrella de cinco puntas
            for k in 0..30 {
                let u = k as f32 / 3.0;
                let (i, f) = (u.floor(), u.fract());
                let c = |i: f32| on(turn - PI * 0.5 + i * PI / 5.0) * if i as i32 % 2 == 0 { 1.1 } else { 0.46 };
                v.push(c(i).lerp(c(i + 1.0), f));
            }
        }
        3 => {
            for arm in 0..4 {
                for k in 0..7 {
                    let u = 0.28 + 0.12 * k as f32;
                    v.push(on(turn + arm as f32 * PI * 0.5 + u * 2.3) * u);
                }
            }
        }
        4 => {
            (0..20).for_each(|k| v.push(on(k as f32 * TAU / 20.0 + turn)));
            (0..10).for_each(|k| v.push(on(k as f32 * TAU / 10.0 - turn) * 0.45));
        }
        5 => {
            // carita
            (0..22).for_each(|k| v.push(on(k as f32 * TAU / 22.0)));
            for x in [-0.36f32, 0.36] {
                v.push(vec2(x, -0.32));
                v.push(vec2(x, -0.20));
            }
            (0..7).for_each(|k| v.push(on(0.35 + k as f32 * 0.407) * 0.58));
        }
        6 => {
            // tu nave
            let p = [vec2(1.1, 0.0), vec2(-0.75, -0.75), vec2(-0.35, 0.0), vec2(-0.75, 0.75)];
            for i in 0..4 {
                for k in 0..7 {
                    v.push(p[i].lerp(p[(i + 1) % 4], k as f32 / 7.0));
                }
            }
        }
        _ => (0..32).for_each(|k| {
            let a = k as f32 * TAU / 32.0;
            v.push(on(a + turn) * (0.72 + 0.36 * (a * 5.0).cos()));
        }),
    }
    v
}

impl Game {
    pub fn start_city(&mut self, kind: Ev) {
        let b = self.bounds;
        self.land.city.turn = gen_range(0, 8);
        match kind {
            Ev::Traffic => {
                let flip = if gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
                for k in 0..4 {
                    let dir = if k % 2 == 0 { flip } else { -flip };
                    self.land.city.lanes.push(Lane {
                        y: b.y * (0.17 + 0.22 * k as f32),
                        dir,
                        v: gen_range(118.0, 150.0) + if dir < 0.0 { 40.0 } else { 0.0 },
                        next: 1.5 + 0.3 * k as f32,
                        t: 0.0,
                        left: 12.0,
                    });
                }
                self.snd(Sfx::LanceWarn);
            }
            Ev::Spots => {
                self.dark_goal = 0.66;
                for (k, x) in [(0, 0.18), (1, 0.52), (2, 0.88)] {
                    let base = vec2(b.x * x, if k == 1 { -8.0 } else { b.y + 8.0 });
                    self.land.city.spots.push(Spot {
                        base,
                        pos: vec2(b.x * (0.5 + 0.2 * k as f32), b.y * 0.5),
                        seen: 0.0,
                        rest: 1.2,
                        t: 0.0,
                        seed: gen_range(0.0, 50.0),
                    });
                }
            }
            Ev::Wanted => {
                self.land.city.wanted = Some((0.0, 3));
                self.run.mind.say("PUSE PRECIO POR TU NAVE. NO FUE BARATO.");
            }
            _ => {}
        }
    }

    pub fn tick_city(&mut self, kind: Ev, t: f32, ready: bool, dt: f32) -> Option<f32> {
        let b = self.bounds;
        match kind {
            Ev::Festival if ready && t < 11.0 => {
                let c = &mut self.land.city;
                c.turn += 1;
                let n = if t > 8.6 { 3 } else { 1 + (t > 4.0) as usize };
                for k in 0..n {
                    let to = vec2(b.x * gen_range(0.34, 0.9), b.y * gen_range(0.18, 0.72));
                    let shape = (self.land.city.turn + k as u32 * 3) as u8;
                    self.launch(to, shape, PARTY[(self.land.city.turn as usize + k) % PARTY.len()]);
                }
                Some(if t > 8.0 { 0.75 } else { 1.35 })
            }
            Ev::Wanted => {
                let (age, _) = self.land.city.wanted.as_mut()?;
                let was = *age;
                *age += dt;
                let now = *age;
                // llegan de uno en uno, cada quien por su lado
                for (k, at) in [2.4f32, 3.6, 4.8].into_iter().enumerate() {
                    if was < at && now >= at {
                        self.hunter(k);
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// Lanza un cohete que estalla en `to`.
    pub fn launch(&mut self, to: Vec2, shape: u8, ramp: Ramp) {
        let b = self.bounds;
        self.land.city.rockets.push(Rocket {
            from: vec2(to.x + gen_range(-40.0, 40.0), b.y + 8.0),
            to,
            t: 0.0,
            len: 1.15,
            shape,
            ramp,
            trail: 0.0,
        });
        self.snd(Sfx::Missile);
    }

    fn hunter(&mut self, k: usize) {
        let b = self.bounds;
        let class = [Class::Lancer, Class::Bomber, Class::Lancer][k];
        let (root, _) = forge(class, self.run.tier() + 1.0, false);
        let ramp = [Ramp::Gold, Ramp::Red, Ramp::Magenta][k];
        let theme = Theme {
            ramp,
            hull: pal(22),
            accent: pal(RAMPS[ramp as usize][1]),
        };
        let from = [
            vec2(b.x + 24.0, b.y * 0.25),
            vec2(b.x + 24.0, b.y * 0.75),
            vec2(b.x * 0.8, -24.0),
        ][k];
        let mut s = Ship::new(root, class, theme, from);
        s.spawn = 0.0;
        s.ang = PI;
        scale_hp(&mut s.root, 1.5 * self.run.toughness());
        let at = [vec2(0.82, 0.26), vec2(0.80, 0.76), vec2(0.66, 0.50)][k] * b;
        let mut f = Foe::new(
            s,
            Path::Post {
                at,
                stay: 13.0,
                exit: vec2(-90.0, 0.0),
                spin: 0.0,
            },
            Role::Grunt,
        );
        f.bounty = true;
        self.foes.push(f);
        self.float_text(from.clamp(vec2(30.0, 20.0), b - 40.0), "CAZADOR", ramp);
        self.snd(Sfx::Alarm);
    }

    /// Cayó uno de los que venían por la recompensa.
    pub fn bounty_down(&mut self, pos: Vec2) {
        self.spawn_gems(pos, 12);
        let Some((_, left)) = &mut self.land.city.wanted else {
            return;
        };
        *left = left.saturating_sub(1);
        if *left == 0 {
            self.land.city.wanted = None;
            self.banner("COBRASTE TU PROPIA RECOMPENSA", "NADIE MÁS SE ANIMA", Ramp::Gold);
            self.spawn_gems(pos, 40);
            self.drop_cycle(pos);
            self.add_score(3000, pos, true);
            self.snd(Sfx::Victory);
        }
    }

    pub fn update_city(&mut self, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let mut c = std::mem::take(&mut self.land.city);

        // ── hora pico ──
        let mut new = Vec::new();
        for l in c.lanes.iter_mut() {
            l.t += dt;
            l.left -= dt;
            l.next -= dt;
            if l.next <= 0.0 && l.left > 0.0 {
                let truck = gen_range(0, 6) == 0;
                let long = if truck { 36.0 } else { gen_range(12.0, 15.0) };
                // el hueco siempre alcanza para cruzar
                l.next = (long + gen_range(46.0, 104.0)) / l.v;
                new.push(Car {
                    pos: vec2(if l.dir > 0.0 { -long } else { b.x + long }, l.y),
                    v: l.v * l.dir,
                    long,
                    paint: if truck { 99 } else { gen_range(0, 6) },
                    hp: if truck { 7.0 } else { 2.5 },
                    hit: 0.0,
                    honk: false,
                });
            }
        }
        c.lanes.retain(|l| l.left > -1.5);
        c.cars.extend(new);
        for k in c.cars.iter_mut() {
            k.pos.x += k.v * dt;
            k.hit -= dt;
            let d = player - k.pos;
            if !k.honk && d.y.abs() < 15.0 && d.x * k.v > 0.0 && d.x.abs() < 60.0 {
                k.honk = true;
                if gen_range(0, 3) == 0 {
                    self.float_text(k.pos - vec2(0.0, 9.0), "¡PIIII!", Ramp::Gold);
                }
            }
            self.hazards.push(Hazard {
                a: k.pos - vec2(k.long * 0.5 - 3.0, 0.0),
                b: k.pos + vec2(k.long * 0.5 - 3.0, 0.0),
                r: 4.0,
                trap: Trap::Car,
                blow: Blow::Crash,
                dmg: 9.0,
            });
        }
        c.cars.retain(|k| k.hp > 0.0 && k.pos.x > -80.0 && k.pos.x < b.x + 80.0);

        // ── reflectores ──
        let live = self.events.iter().any(|e| e.kind == Ev::Spots);
        for (i, s) in c.spots.iter_mut().enumerate() {
            s.t += dt;
            s.rest -= dt;
            let k = s.t * 0.55 + s.seed;
            let roam = vec2(
                b.x * (0.5 + 0.42 * (k * 1.1 + i as f32 * 2.1).sin()),
                b.y * (0.5 + 0.36 * (k * 1.7 + i as f32).cos()),
            );
            // de vez en cuando va directo a donde estás
            let hunt = ((s.t * 0.42 + i as f32 / 3.0).fract() > 0.62) as u8 as f32;
            let goal = roam.lerp(player, 0.85 * hunt);
            let v = (goal - s.pos).clamp_length_max(if s.seen > 0.0 { 58.0 } else { 88.0 });
            s.pos += v * dt * 1.35;
            let inside = self.alive && s.rest <= 0.0 && s.pos.distance(player) < EYE;
            s.seen = if inside {
                s.seen + dt
            } else {
                (s.seen - dt * 1.6).max(0.0)
            };
            if s.seen > 0.62 {
                s.seen = 0.0;
                s.rest = 1.7;
                self.float_text(player - vec2(0.0, 14.0), "¡TE VIERON!", Ramp::Red);
                self.snd(Sfx::LanceWarn);
                for (j, a) in [-0.10f32, 0.0, 0.10].into_iter().enumerate() {
                    let d = rot(dir_or(player - s.base, Vec2::NEG_Y), a);
                    self.beams
                        .push(Beam::aimed(s.base, d, 0.85 + 0.16 * j as f32, 0.45, 4.0, Ramp::Red));
                }
            }
        }
        if !live {
            c.spots.clear();
        }

        // ── fuegos artificiales ──
        let mut burst = Vec::new();
        c.rockets.retain_mut(|r| {
            r.t += dt;
            r.trail -= dt;
            let u = (r.t / r.len).min(1.0);
            let p = r.from.lerp(r.to, 1.0 - (1.0 - u) * (1.0 - u));
            if r.trail <= 0.0 {
                r.trail = 0.02;
                self.parts.spark(
                    p + vec2(gen_range(-1.0, 1.0), 2.0),
                    vec2(gen_range(-8.0, 8.0), gen_range(10.0, 40.0)),
                    0.45,
                    1.0,
                    Ramp::Gold,
                    1,
                    true,
                );
            }
            if u >= 1.0 {
                burst.push((r.to, r.shape, r.ramp));
            }
            u < 1.0
        });
        self.land.city = c;
        for (p, shape, ramp) in burst {
            self.blossom(p, shape, ramp);
        }
        if let Some((age, _)) = self.land.city.wanted {
            if age > 22.0 {
                self.land.city.wanted = None;
            }
        }
    }

    /// Estalla un cohete: cada bala es una chispa del dibujo.
    pub fn blossom(&mut self, p: Vec2, shape: u8, ramp: Ramp) {
        let turn = gen_range(-0.5, 0.5);
        let bs = self.bspeed().min(1.35);
        for d in firework(shape, turn) {
            self.enemy_shot(p, d * 104.0 * bs, ShotKind::Ember(ramp));
            if let Some(e) = self.ebullets.last_mut() {
                e.life = 2.3;
            }
            for k in 0..3 {
                let u = 0.45 + 0.28 * k as f32;
                self.parts.spark(p, d * 150.0 * u, 0.9, 1.5, ramp, 1, true);
            }
        }
        self.hazards.push(Hazard {
            a: p,
            b: p,
            r: 19.0,
            trap: Trap::Show,
            blow: Blow::Fire,
            dmg: 16.0,
        });
        self.parts.burst(p, Ramp::Gold, 24, 120.0, 0.5);
        self.flash_light(p, ramp_rgb(ramp), 260.0, 2.8, 0.7);
        self.shake = self.shake.max(2.5);
        self.snd(Sfx::Boom2);
    }

    pub fn city_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let cars = &mut self.land.city.cars;
        let Some(i) = cars
            .iter()
            .position(|k| (k.pos.x - p.x).abs() < k.long * 0.5 + r && (k.pos.y - p.y).abs() < 6.0 + r)
        else {
            return false;
        };
        let k = &mut cars[i];
        k.hp -= dmg;
        k.hit = 0.05;
        if k.hp <= 0.0 {
            let (q, truck) = (k.pos, k.paint == 99);
            self.boom(q, if truck { 9.0 } else { 5.0 }, Ramp::Fire);
            self.spawn_gems(q, if truck { 10 } else { 2 });
            self.add_score(if truck { 400 } else { 80 }, q, false);
            if truck && gen_range(0, 2) == 0 {
                self.drop_pickup(q, crate::mejoras::Boost::random());
            }
        }
        true
    }

    pub fn city_targets(&self, v: &mut Vec<Vec2>) {
        v.extend(self.land.city.cars.iter().map(|k| k.pos));
    }

    pub fn city_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let mut fell = Vec::new();
        for k in self.land.city.cars.iter_mut() {
            if (r0..r1).contains(&k.pos.distance(c)) {
                k.hp = 0.0;
                fell.push(k.pos);
            }
        }
        for p in fell {
            self.boom(p, 5.0, Ramp::Fire);
            self.spawn_gems(p, 2);
        }
        for s in self.land.city.spots.iter_mut() {
            // los deslumbra un rato
            s.rest = s.rest.max(2.2);
            s.seen = 0.0;
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_city_ground(&self) {
        let c = &self.land.city;
        let b = self.bounds;
        let t = self.time;
        for l in &c.lanes {
            let a = (l.t / 0.6).min(1.0) * (1.0 + l.left / 1.5).clamp(0.0, 1.0);
            draw_rectangle(
                0.0,
                l.y.floor() - 8.0,
                b.x,
                17.0,
                Color::new(0.02, 0.02, 0.06, 0.45 * a),
            );
            for s in [-9.0f32, 9.0] {
                let tint = if l.dir > 0.0 { pal(18) } else { pal(28) };
                dashed(
                    vec2(0.0, l.y + s),
                    vec2(b.x, l.y + s),
                    6.0,
                    t * l.v * l.dir * 0.4 + 1000.0,
                    alpha(tint, 0.75 * a),
                );
            }
            // flechas del lado por donde entran
            if l.t < 2.6 && (t * 5.0).fract() < 0.65 {
                for k in 0..3 {
                    let x = if l.dir > 0.0 {
                        10.0 + 9.0 * k as f32
                    } else {
                        b.x - 10.0 - 9.0 * k as f32
                    };
                    let q = vec2(x, l.y);
                    draw_triangle(
                        q + vec2(5.0 * l.dir, 0.0),
                        q + vec2(0.0, -4.0),
                        q + vec2(0.0, 4.0),
                        pal(10),
                    );
                }
            }
        }
        if let Some((age, _)) = c.wanted {
            // el holograma del cartel, con rayas de televisión
            let k = (age / 0.4).min(1.0) * ((6.4 - age) / 0.6).clamp(0.0, 1.0);
            if k > 0.0 {
                let (w, h) = (118.0, 150.0 * k);
                let o = vec2(b.x * 0.60 - w * 0.5, b.y * 0.5 - h * 0.5).floor();
                draw_rectangle(o.x, o.y, w, h, Color::new(0.10, 0.75, 0.95, 0.16));
                let mut y = 0.0;
                while y < h {
                    if ((y + t * 14.0) % 6.0) < 2.0 {
                        draw_rectangle(o.x, o.y + y, w, 1.0, Color::new(0.4, 0.95, 1.0, 0.18));
                    }
                    y += 2.0;
                }
                for (p, q) in [
                    (o, o + vec2(w, 0.0)),
                    (o + vec2(0.0, h), o + vec2(w, h)),
                    (o, o + vec2(0.0, h)),
                    (o + vec2(w, 0.0), o + vec2(w, h)),
                ] {
                    line(p, q, 1.0, alpha(pal(18), 0.9));
                }
            }
        }
    }

    /// Tu nave en el cartel (necesita el atlas).
    pub fn draw_wanted(&self, atlas: &Atlas) {
        let Some((age, _)) = self.land.city.wanted else { return };
        if !(0.35..=6.0).contains(&age) || (age > 5.4 && (age * 14.0).fract() < 0.5) {
            return;
        }
        let b = self.bounds;
        let p = b * vec2(0.60, 0.5) + vec2(0.0, 2.0);
        atlas.draw_big(
            self.run.form.hull(),
            p,
            age * 0.9,
            4.0,
            Color::new(0.45, 0.95, 1.0, 0.85),
        );
    }

    /// Lo que dice el cartel.
    pub fn draw_wanted_labels(&self, txt: &Txt) {
        let Some((age, _)) = self.land.city.wanted else { return };
        if !(0.35..6.0).contains(&age) {
            return;
        }
        let c = self.to_view(self.bounds * vec2(0.60, 0.5));
        txt.center("SE BUSCA", c.x, c.y - 48.0, 16, pal(19));
        txt.center("RECOMPENSA", c.x, c.y + 46.0, 8, pal(18));
        txt.center(&fmt_num(self.score.max(1000) / 10 * 10), c.x, c.y + 62.0, 16, pal(10));
    }

    pub fn draw_city(&self) {
        let c = &self.land.city;
        let t = self.time;
        for k in &c.cars {
            let p = k.pos.floor();
            let fwd = k.v.signum();
            let half = (k.long * 0.5).floor();
            let lit = k.hit > 0.0;
            draw_rectangle(p.x - half + 2.0, p.y + 2.0, k.long, 7.0, Color::new(0.0, 0.0, 0.0, 0.4));
            // faros
            draw_triangle(
                vec2(p.x + fwd * half, p.y),
                vec2(p.x + fwd * (half + 34.0), p.y - 9.0),
                vec2(p.x + fwd * (half + 34.0), p.y + 9.0),
                Color::new(1.0, 0.95, 0.7, 0.13),
            );
            draw_rectangle(p.x - half - 1.0, p.y - 4.0, k.long + 2.0, 9.0, pal(25));
            if k.paint == 99 {
                let body = if lit { WHITE } else { pal(22) };
                draw_rectangle(p.x - half, p.y - 3.0, k.long, 7.0, body);
                draw_rectangle(p.x - half + 2.0, p.y - 2.0, k.long - 12.0, 5.0, pal(27));
                // un anuncio que cambia
                let shown = ["$", "+", "!", "*"][(t * 1.5) as usize % 4];
                let _ = shown;
                let n = (t * 3.0) as i32 % 5;
                for i in 0..5 {
                    let h = 1.0 + ((i + n) % 5) as f32;
                    draw_rectangle(p.x - half + 4.0 + 4.0 * i as f32, p.y + 3.0 - h, 2.0, h, pal(10));
                }
                draw_rectangle(p.x + fwd * (half - 5.0) - 2.0, p.y - 2.0, 4.0, 5.0, pal(18));
            } else {
                let i = [8usize, 10, 18, 28, 12, 20][k.paint % 6];
                draw_rectangle(p.x - half, p.y - 3.0, k.long, 7.0, if lit { WHITE } else { pal(i) });
                draw_rectangle(p.x - half + 3.0, p.y - 2.0, k.long - 6.0, 5.0, pal(24));
                draw_rectangle(p.x + fwd * (half - 5.0) - 1.0, p.y - 2.0, 2.0, 5.0, pal(19));
                draw_rectangle(p.x - half + 1.0, p.y - 3.0, k.long - 2.0, 1.0, alpha(WHITE, 0.4));
            }
            for y in [-3.0f32, 2.0] {
                draw_rectangle(p.x + fwd * half - 0.5, p.y + y, 1.0, 2.0, WHITE);
                draw_rectangle(p.x - fwd * half - 0.5, p.y + y, 1.0, 2.0, pal(26));
            }
        }
        for s in &c.spots {
            let hot = s.seen > 0.0;
            let blind = s.rest > 0.9;
            let c = if hot { pal(26) } else { pal(11) };
            let k = if blind { 0.35 } else { 1.0 };
            let d = dir_or(s.pos - s.base, Vec2::Y);
            let n = rot(d, PI * 0.5) * EYE;
            draw_triangle(s.base, s.pos + n, s.pos - n, alpha(c, 0.10 * k));
            draw_triangle(s.base, s.pos + n * 0.6, s.pos - n * 0.6, alpha(c, 0.08 * k));
            disc(s.pos, EYE, alpha(c, 0.13 * k));
            ring(s.pos, EYE, alpha(c, 0.9 * k));
            if hot {
                // cuánto falta para que disparen
                let u = (s.seen / 0.62).min(1.0);
                ring(s.pos, EYE * (1.0 - u) + 4.0, WHITE);
            }
        }
        for r in &c.rockets {
            let u = (r.t / r.len).min(1.0);
            let p = r.from.lerp(r.to, 1.0 - (1.0 - u) * (1.0 - u));
            draw_rectangle(p.x.floor() - 1.0, p.y.floor() - 2.0, 3.0, 5.0, pal(19));
            draw_rectangle(p.x.floor(), p.y.floor() + 3.0, 1.0, 3.0, pal(9));
            // dónde va a estallar
            let c = ramp_color(r.ramp, 0.85);
            let q = r.to;
            let z = 5.0 + 13.0 * (1.0 - u);
            if (t * 12.0).fract() < 0.7 {
                ring(q, z, alpha(c, 0.9));
                line(q - vec2(z + 3.0, 0.0), q - vec2(z - 2.0, 0.0), 1.0, c);
                line(q + vec2(z - 2.0, 0.0), q + vec2(z + 3.0, 0.0), 1.0, c);
                line(q - vec2(0.0, z + 3.0), q - vec2(0.0, z - 2.0), 1.0, c);
                line(q + vec2(0.0, z - 2.0), q + vec2(0.0, z + 3.0), 1.0, c);
            }
        }
    }

    pub fn city_lights(&self, v: &mut Vec<Light>) {
        for s in &self.land.city.spots {
            v.push(Light {
                pos: s.pos,
                z: 30.0,
                radius: 74.0,
                color: if s.seen > 0.0 {
                    vec3(1.0, 0.35, 0.35)
                } else {
                    vec3(1.0, 0.95, 0.75)
                },
                intensity: if s.rest > 0.9 { 0.5 } else { 2.2 },
            });
        }
        for k in self.land.city.cars.iter().take(5) {
            v.push(Light {
                pos: k.pos + vec2(k.v.signum() * 20.0, 0.0),
                z: 12.0,
                radius: 42.0,
                color: vec3(1.0, 0.92, 0.7),
                intensity: 0.8,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_los_dibujos_caben() {
        for s in 0..8 {
            let v = firework(s, 0.2);
            assert!((20..=34).contains(&v.len()), "{s}: {}", v.len());
            assert!(v.iter().all(|p| p.length() < 1.25), "{s}");
        }
    }
}
