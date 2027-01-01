//! El Núcleo definitivo desarma la pantalla.
//!
//! La parte en piezas y las cambia de lugar. El mundo sigue siendo uno solo: si sales por la orilla
//! derecha de tu pieza entras por la izquierda de la que le toca, aunque en la pantalla esté en la
//! otra esquina. Quien las acomoda es la composición (`COMP_FRAG`); aquí se decide dónde va cada una
//! y cuáles va a borrar.
//!
//! Las orillas dicen el camino: por la celeste te acercas a una pieza sana; por la roja, no.

use crate::criaturas::Pose;
use crate::gfx::*;
use crate::jefes::{wince, Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::ultimos::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Piezas como mucho.
pub const TILES: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Trick {
    /// Se cambian de dos en dos.
    Swap,
    /// Todas a la vez.
    Shuffle,
    /// Además, algunas quedan de cabeza.
    Flip,
    /// No paran: cada una toma el lugar de la que sigue.
    Belt,
}

struct Mess {
    cols: usize,
    rows: usize,
    trick: Trick,
    rounds: u32,
    /// Segundos para salir, y cuántas se borran.
    count: f32,
    bad: usize,
}

const MESSES: [Mess; 5] = [
    Mess {
        cols: 3,
        rows: 2,
        trick: Trick::Swap,
        rounds: 2,
        count: 2.7,
        bad: 3,
    },
    Mess {
        cols: 3,
        rows: 2,
        trick: Trick::Shuffle,
        rounds: 3,
        count: 2.6,
        bad: 3,
    },
    Mess {
        cols: 3,
        rows: 2,
        trick: Trick::Flip,
        rounds: 3,
        count: 2.7,
        bad: 4,
    },
    Mess {
        cols: 4,
        rows: 2,
        trick: Trick::Belt,
        rounds: 4,
        count: 2.6,
        bad: 5,
    },
    Mess {
        cols: 4,
        rows: 2,
        trick: Trick::Flip,
        rounds: 4,
        count: 2.5,
        bad: 7,
    },
];

/// Lo que tardan en cambiar de lugar, lo que dura el borrado y el respiro entre ronda y ronda.
const MOVE: f32 = 0.66;
const WIPE: f32 = 0.55;
const REST: f32 = 0.45;
const WARN: f32 = 1.9;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Still,
    Move,
    Count,
    Wipe,
    Home,
}

pub struct Puzzle {
    pub cols: usize,
    pub rows: usize,
    /// En qué lugar de la pantalla va cada pieza, y de dónde viene.
    slot: [usize; TILES],
    from: [Vec2; TILES],
    at: [Vec2; TILES],
    /// Media vuelta: a dónde va y por dónde anda.
    flip: [bool; TILES],
    turn0: [f32; TILES],
    turn: [f32; TILES],
    /// Cuánto se separan (0: la pantalla está entera).
    pub open: f32,
    bad: [bool; TILES],
    /// Pasos hasta la pieza sana más cercana.
    far: [u8; TILES],
    pub heat: f32,
    step: Step,
    st: f32,
    round: u32,
    belt: f32,
    spin: f32,
    look: Vec2,
}

impl Puzzle {
    pub fn new() -> Puzzle {
        let mut p = Puzzle {
            cols: 3,
            rows: 2,
            slot: std::array::from_fn(|i| i),
            from: [Vec2::ZERO; TILES],
            at: [Vec2::ZERO; TILES],
            flip: [false; TILES],
            turn0: [0.0; TILES],
            turn: [0.0; TILES],
            open: 0.0,
            bad: [false; TILES],
            far: [0; TILES],
            heat: 0.0,
            step: Step::Still,
            st: 0.0,
            round: 0,
            belt: 0.0,
            spin: 0.0,
            look: Vec2::NEG_X,
        };
        p.cut(3, 2);
        p
    }

    fn n(&self) -> usize {
        self.cols * self.rows
    }

    /// Centro de un lugar, en fracciones de la pantalla.
    fn place(&self, s: usize) -> Vec2 {
        vec2(
            ((s % self.cols) as f32 + 0.5) / self.cols as f32,
            ((s / self.cols) as f32 + 0.5) / self.rows as f32,
        )
    }

    fn cut(&mut self, cols: usize, rows: usize) {
        (self.cols, self.rows) = (cols, rows);
        for i in 0..TILES {
            self.slot[i] = i;
            self.at[i] = self.place(i.min(cols * rows - 1));
            self.from[i] = self.at[i];
            self.flip[i] = false;
            self.turn[i] = 0.0;
            self.turn0[i] = 0.0;
            self.bad[i] = false;
            self.far[i] = 0;
        }
    }

    /// En qué pieza cae un punto del mundo.
    pub fn tile_of(&self, p: Vec2, b: Vec2) -> usize {
        let c = ((p.x / b.x * self.cols as f32).floor().max(0.0) as usize).min(self.cols - 1);
        let r = ((p.y / b.y * self.rows as f32).floor().max(0.0) as usize).min(self.rows - 1);
        r * self.cols + c
    }

    /// Las vecinas de verdad: izquierda, derecha, arriba y abajo.
    fn around(&self, i: usize) -> [Option<usize>; 4] {
        let (c, r) = (i % self.cols, i / self.cols);
        [
            (c > 0).then(|| i - 1),
            (c + 1 < self.cols).then(|| i + 1),
            (r > 0).then(|| i - self.cols),
            (r + 1 < self.rows).then(|| i + self.cols),
        ]
    }

    pub fn burns(&self, p: Vec2, b: Vec2) -> bool {
        self.step == Step::Wipe && self.st < WIPE * 0.8 && self.bad[self.tile_of(p, b)]
    }

    /// La pieza donde estás quedó de cabeza: tus manos, no.
    pub fn upside(&self, p: Vec2, b: Vec2) -> bool {
        self.open > 0.02 && self.turn[self.tile_of(p, b)].cos() < 0.0
    }

    pub fn refuge(&self, p: Vec2, b: Vec2) -> Option<Vec2> {
        let i = self.tile_of(p, b);
        if !matches!(self.step, Step::Count | Step::Wipe) || !self.bad[i] {
            return None;
        }
        // a la vecina que más se acerca a una sana
        let j = self
            .around(i)
            .into_iter()
            .flatten()
            .min_by_key(|j| (self.far[*j], *j))?;
        let q = self.place(j) * b;
        // sin atravesar al ojo, que está en la orilla de en medio
        Some(if (q.x - b.x * 0.76).abs() < 60.0 && (q.y - p.y).abs() > 40.0 {
            vec2(b.x * 0.60, if (p.x - b.x * 0.60).abs() < 20.0 { q.y } else { p.y })
        } else {
            q
        })
    }

    pub fn risk(&self, p: Vec2, b: Vec2) -> f32 {
        let i = self.tile_of(p, b);
        match self.step {
            Step::Wipe if self.bad[i] => 14.0,
            Step::Count if self.bad[i] => 1.0 + 6.0 * self.heat,
            _ => 0.0,
        }
    }

    fn start(&mut self, step: Step) {
        self.step = step;
        self.st = 0.0;
        self.from = self.at;
        self.turn0 = self.turn;
    }

    /// Cambia los lugares según lo que toque.
    fn mix(&mut self, trick: Trick, here: usize) {
        let n = self.n();
        match trick {
            Trick::Swap => {
                // tres piezas en ronda, y la tuya siempre entre ellas
                let mut v: Vec<usize> = (0..n).filter(|i| *i != here).collect();
                for i in (1..v.len()).rev() {
                    v.swap(i, gen_range(0, i + 1));
                }
                let (a, z) = (v[0], v[1]);
                let s = self.slot[here];
                self.slot[here] = self.slot[a];
                self.slot[a] = self.slot[z];
                self.slot[z] = s;
            }
            Trick::Shuffle | Trick::Flip => {
                let was = self.slot;
                for _ in 0..40 {
                    for i in (1..n).rev() {
                        let j = gen_range(0, i + 1);
                        self.slot.swap(i, j);
                    }
                    if (0..n).filter(|i| self.slot[*i] == was[*i]).count() <= 1 {
                        break;
                    }
                }
                if trick == Trick::Flip {
                    for i in 0..n {
                        // la tuya se voltea una ronda sí y otra no
                        self.flip[i] = if i == here { !self.flip[i] } else { gen_range(0, 2) == 0 };
                    }
                }
            }
            Trick::Belt => {
                // una vuelta por la orilla: arriba hacia la derecha, abajo hacia la izquierda
                let (c, all) = (self.cols, n);
                let next = |s: usize| -> usize {
                    let (x, y) = (s % c, s / c);
                    if y == 0 {
                        if x + 1 < c {
                            s + 1
                        } else {
                            s + c
                        }
                    } else if x > 0 {
                        s - 1
                    } else {
                        s - c
                    }
                };
                for s in self.slot[..all].iter_mut() {
                    *s = next(*s);
                }
            }
        }
    }

    /// Escoge cuáles se borran. La tuya siempre, y siempre queda una sana a dos pasos o menos.
    fn doom(&mut self, here: usize, bad: usize) {
        let n = self.n();
        for _ in 0..200 {
            self.bad = [false; TILES];
            self.bad[here] = true;
            let mut left = bad.min(n - 1) - 1;
            while left > 0 {
                let i = gen_range(0, n);
                if !self.bad[i] {
                    self.bad[i] = true;
                    left -= 1;
                }
            }
            self.measure();
            if self.far[here] <= 2 {
                return;
            }
        }
    }

    fn measure(&mut self) {
        let n = self.n();
        self.far = [99; TILES];
        for i in 0..n {
            if !self.bad[i] {
                self.far[i] = 0;
            }
        }
        for _ in 0..n {
            for i in 0..n {
                let near = self
                    .around(i)
                    .into_iter()
                    .flatten()
                    .map(|j| self.far[j])
                    .min()
                    .unwrap_or(99);
                self.far[i] = self.far[i].min(near.saturating_add(1));
            }
        }
    }

    /// Lo que necesita la composición: por pieza, a dónde va y de dónde sale (en píxeles), su giro,
    /// su tamaño y su calor, y el color de cada orilla. Una orilla: 9 pared, 8 por aquí, 7 por aquí
    /// no, y de 0 a 1, su matiz.
    pub fn sheet(&self, view: Vec2) -> ([Vec4; TILES], [Vec4; TILES], [Vec4; TILES]) {
        let (mut a, mut t, mut s) = ([Vec4::ZERO; TILES], [Vec4::ZERO; TILES], [Vec4::ZERO; TILES]);
        let n = self.n();
        let count = matches!(self.step, Step::Count | Step::Wipe);
        for i in 0..n {
            let (p, h) = (self.at[i] * view, self.place(i) * view);
            a[i] = vec4(p.x, p.y, h.x, h.y);
            let busy = if matches!(self.step, Step::Move | Step::Home) {
                (self.st / MOVE * PI).sin().max(0.0) * 0.10
            } else {
                0.0
            };
            let heat = if count && self.bad[i] { self.heat } else { 0.0 };
            let wipe = if self.step == Step::Wipe && self.bad[i] {
                1.0 - self.st / WIPE
            } else {
                0.0
            };
            t[i] = vec4(self.turn[i], 1.0 - (0.022 + busy) * self.open.min(1.0), heat, wipe);
            let side: [f32; 4] = std::array::from_fn(|k| match self.around(i)[k] {
                None => 9.0,
                Some(j) if count && self.bad[i] => {
                    if self.far[j] < self.far[i] {
                        8.0
                    } else {
                        7.0
                    }
                }
                Some(j) if count && self.bad[j] => 7.0,
                // cada orilla comparte color con la que le toca
                Some(j) => {
                    let (lo, hi) = (i.min(j), i.max(j));
                    ((lo * 5 + hi * 3) as f32 * 0.137).fract()
                }
            });
            s[i] = Vec4::from_array(side);
        }
        (a, t, s)
    }
}

impl Game {
    /// El rompecabezas, si la pantalla está desarmada.
    pub fn puzzle(&self) -> Option<&Puzzle> {
        let u = self.last_boss()?;
        match &u.body {
            Body::Puzzle(p) if p.open > 0.01 => Some(p),
            _ => None,
        }
    }

    pub fn puzzle_tick(&mut self, u: &mut Ultimo, c: &mut Puzzle, dt: f32) {
        let b = self.bounds;
        c.spin += dt * if u.busy() { 2.1 } else { 0.8 };
        let look = dir_or(self.player - u.pos, Vec2::NEG_X);
        c.look += (look - c.look) * (1.0 - (-6.0 * dt).exp());
        if u.whole() && !u.hush() {
            // a este siempre le apuntas solo: puedes quedar de cualquier lado
            let d = u.pos - self.player;
            let want = d.y.atan2(d.x);
            self.aim = angle_lerp(self.aim, want, 1.0 - (-10.0 * dt).exp());
        } else {
            self.aim = angle_lerp(self.aim, 0.0, 1.0 - (-6.0 * dt).exp());
            if self.aim.sin().abs() < 0.01 && self.aim.cos() > 0.0 {
                self.aim = 0.0;
            }
        }
        let goal = b * vec2(0.76, 0.5) + vec2(4.0 * (u.t * 0.8).sin(), 7.0 * (u.t * 0.6).sin());
        if u.whole() {
            u.pos += (goal - u.pos) * (1.0 - (-2.0 * dt).exp());
        }
        c.st += dt;
        if matches!(c.step, Step::Move | Step::Home) {
            let k = ease(0.0, MOVE, c.st);
            for i in 0..c.n() {
                let to = c.place(c.slot[i]);
                c.at[i] = c.from[i].lerp(to, k);
                // no todas salen al mismo tiempo: unas pasan por encima de otras
                let arc = (k * PI).sin() * 0.05 * if i % 2 == 0 { 1.0 } else { -1.0 };
                c.at[i].y += arc;
                let goal = if c.flip[i] { PI } else { 0.0 };
                c.turn[i] = c.turn0[i] + (goal - c.turn0[i]) * k;
            }
        }
    }

    pub fn puzzle_act(&mut self, u: &mut Ultimo, c: &mut Puzzle, dt: f32) -> bool {
        let b = self.bounds;
        let bs = self.bspeed();
        let (a, was) = (u.at, u.at - dt);
        let mark = |s: f32| was < s && a >= s;
        let rage = u.rage();
        let _ = &c;
        match u.act {
            // la mirada: un haz ancho que te sigue, y dos a los lados
            0 => {
                for s in [0.4f32, 1.7, 3.0] {
                    if mark(s) {
                        let to = (self.player - u.pos).to_angle();
                        let n: i32 = if rage { 2 } else { 1 };
                        for k in -n..=n {
                            let d = Vec2::from_angle(to + 0.30 * k as f32);
                            let w = if k == 0 { 9.0 } else { 4.0 };
                            self.beams
                                .push(Beam::aimed(u.pos + d * 30.0, d, 0.95, 0.40, w, Ramp::Cyan));
                        }
                        self.snd(Sfx::LanceWarn);
                    }
                    if mark(s + 0.95) {
                        self.snd(Sfx::LanceFire);
                        self.shake = self.shake.max(3.0);
                    }
                }
                a > 4.6
            }
            // la rejilla: corta por donde después se va a partir
            1 => {
                for (k, s) in [0.4f32, 1.9, 3.4].into_iter().enumerate() {
                    if mark(s) {
                        let off = if k == 1 { 0.5 } else { 0.0 };
                        for i in 1..4 {
                            let x = b.x * (i as f32 - off) / 3.0;
                            if x < b.x - 4.0 {
                                let mut bm = Beam::now(vec2(x, -4.0), vec2(x, b.y + 4.0), 5.0, Ramp::Red, true);
                                (bm.warn, bm.life) = (1.05, 0.38);
                                self.beams.push(bm);
                            }
                        }
                        let ys: &[f32] = if k == 1 { &[0.27, 0.73] } else { &[0.5] };
                        for y in ys {
                            let mut bm = Beam::now(vec2(-4.0, y * b.y), vec2(b.x + 4.0, y * b.y), 5.0, Ramp::Red, true);
                            (bm.warn, bm.life) = (1.05, 0.38);
                            self.beams.push(bm);
                        }
                        self.snd(Sfx::LanceWarn);
                    }
                    if mark(s + 1.05) {
                        self.snd(Sfx::LanceFire);
                        self.shake = self.shake.max(3.0);
                    }
                }
                a > 5.1
            }
            // ráfagas en cruz que giran
            _ => {
                let gap = if rage { 0.12 } else { 0.16 };
                if a > 0.4 && a < 3.6 && (a / gap).floor() > (was / gap).floor() {
                    let turn = a * 0.85 * if u.casts % 2 == 0 { 1.0 } else { -1.0 };
                    for k in 0..4 {
                        let d = Vec2::from_angle(turn + k as f32 * TAU / 4.0);
                        self.enemy_shot(u.pos + d * 34.0, d * 78.0 * bs, ShotKind::Orb);
                    }
                    if ((a / gap) as u32) % 4 == 0 {
                        self.snd(Sfx::Zap);
                    }
                }
                a > 4.6
            }
        }
    }

    pub fn puzzle_warn(&mut self, u: &mut Ultimo, c: &mut Puzzle, dt: f32) -> bool {
        let m = &MESSES[u.cast];
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        u.dim_goal = 0.30;
        if was <= 0.0 || mark(0.01) {
            c.cut(m.cols, m.rows);
            c.round = 0;
            c.step = Step::Still;
            self.snd(Sfx::Alarm);
        }
        for x in [0.5f32, 0.9, 1.3] {
            if mark(x) {
                // la pantalla truena por donde se va a partir
                self.snd(Sfx::ShieldBreak);
                self.shake = self.shake.max(5.0);
                self.fx.glitch = self.fx.glitch.max(0.8);
                self.fx.prism = self.fx.prism.max(4.0);
            }
        }
        c.open = 0.35 * ease(0.45, 0.55, st) + 0.3 * ease(0.85, 0.95, st) + 0.35 * ease(1.25, 1.4, st);
        st > WARN
    }

    pub fn puzzle_on(&mut self, u: &mut Ultimo, c: &mut Puzzle, dt: f32) -> bool {
        let m = &MESSES[u.cast];
        let b = self.bounds;
        let here = c.tile_of(self.player, b);
        u.dim_goal = 0.25;
        match c.step {
            Step::Still if c.st > REST || u.st <= dt * 1.5 => {
                if c.round >= m.rounds {
                    // las vuelve a armar
                    for i in 0..TILES {
                        c.slot[i] = i;
                        c.flip[i] = false;
                    }
                    c.start(Step::Home);
                    self.snd(Sfx::Dock);
                    return false;
                }
                c.round += 1;
                c.mix(m.trick, here);
                c.start(Step::Move);
                c.belt = 0.0;
                self.snd(Sfx::Whoosh);
                self.snd(Sfx::Card);
                // mientras se mueven no cuenta nada
                self.invuln = self.invuln.max(MOVE + 0.1);
                self.slowmo = self.slowmo.max(0.25);
            }
            Step::Move if c.st > MOVE => {
                c.start(Step::Count);
                c.heat = 0.0;
                c.doom(here, m.bad);
                self.snd(Sfx::Warning);
                self.shake = self.shake.max(2.0);
            }
            Step::Count => {
                let was = c.heat;
                c.heat = (c.st / m.count).min(1.0);
                for x in [0.55f32, 0.72, 0.86] {
                    if was < x && c.heat >= x {
                        self.snd(Sfx::Alarm);
                    }
                }
                if m.trick == Trick::Belt {
                    // la banda no para: a media cuenta avanzan otra vez
                    c.belt += dt;
                    if c.belt > m.count * 0.5 && c.belt - dt <= m.count * 0.5 {
                        c.mix(Trick::Belt, here);
                        c.from = c.at;
                        self.snd(Sfx::Card);
                    }
                    if c.belt > m.count * 0.5 {
                        let k = ease(0.0, 0.5, c.belt - m.count * 0.5);
                        for i in 0..c.n() {
                            c.at[i] = c.from[i].lerp(c.place(c.slot[i]), k);
                        }
                    }
                }
                if c.heat >= 1.0 {
                    for i in 0..c.n() {
                        c.at[i] = c.place(c.slot[i]);
                    }
                    c.start(Step::Wipe);
                    self.snd(Sfx::LanceFire);
                    self.snd(Sfx::Slam);
                    self.shake = self.shake.max(8.0);
                    self.fx.glitch = 1.0;
                }
            }
            Step::Wipe => {
                if c.bad[here] && c.st < WIPE * 0.8 && u.bubble <= 0.0 {
                    self.invuln = self.invuln.min(0.05);
                }
                for i in (0..self.foes.len()).rev() {
                    let q = self.foes[i].ship.pos;
                    if !self.foes[i].ship.dead && c.burns(q, b) {
                        self.foe_hit(i, q, 9.0, Vec2::ZERO);
                    }
                }
                self.ebullets.retain(|e| !c.burns(e.pos, b));
                if c.st > WIPE {
                    c.bad = [false; TILES];
                    c.heat = 0.0;
                    c.start(Step::Still);
                }
            }
            Step::Home if c.st > MOVE => {
                c.open = (c.open - dt * 3.0).max(0.0);
                if c.open <= 0.0 {
                    c.cut(m.cols, m.rows);
                    c.step = Step::Still;
                    return true;
                }
            }
            _ => {}
        }
        // entre una cosa y otra, dispara un poco
        if c.step == Step::Count && u.rage() && c.st > 0.6 && c.st - dt <= 0.6 {
            let d = dir_or(self.player - u.pos, Vec2::NEG_X);
            for k in -1..=1 {
                self.enemy_shot(
                    u.pos + d * 34.0,
                    rot(d, 0.24 * k as f32) * 84.0 * self.bspeed(),
                    ShotKind::Orb,
                );
            }
        }
        false
    }

    /// Ya no puede: la pantalla se arma sola y él se apaga.
    pub fn puzzle_end(&mut self, u: &mut Ultimo, c: &mut Puzzle, dt: f32) -> bool {
        let (st, was) = (u.st, u.st - dt);
        let mark = |x: f32| was < x && st >= x;
        c.open = 0.0;
        u.dim_goal = ease(0.3, 1.6, st) * (1.0 - ease(2.6, 3.2, st));
        for x in [0.2f32, 0.7, 1.1, 1.4, 1.6, 1.75] {
            if mark(x) {
                self.snd(Sfx::Zap);
                self.fx.glitch = 1.0;
                self.shake = self.shake.max(5.0);
                self.boom(u.pos + rand_dir() * 26.0, 6.0, Ramp::Cyan);
            }
        }
        // se encoge hasta ser un punto, como una pantalla vieja
        u.size = (1.0 - ease(1.7, 2.3, st)).max(0.02);
        if mark(2.3) {
            self.snd(Sfx::Fading);
        }
        if mark(3.0) {
            self.flash = self.flash.max(0.6);
            self.ring_fx(u.pos, 420.0, 1.1, Ramp::Cyan);
            self.ring_fx(u.pos, 300.0, 0.9, Ramp::Steel);
            self.push_wave(u.pos, 3.4, 460.0);
            self.parts.burst(u.pos, Ramp::Cyan, 120, 320.0, 1.3);
            self.snd(Sfx::Nova);
        }
        st > END - 0.6
    }

    /// Después de cada cambio, un aro se cierra sobre tu nave: «aquí estás».
    pub fn draw_here(&self) {
        let Some(c) = self.puzzle() else { return };
        let s = match c.step {
            Step::Move => c.st - MOVE * 0.5,
            Step::Count => c.st + MOVE * 0.5,
            _ => return,
        };
        let k = ease(0.0, 0.62, s);
        if s <= 0.0 || s > 1.1 {
            return;
        }
        let r = 120.0 * (1.0 - k) + 15.0;
        let a = 1.0 - ease(0.8, 1.1, s);
        for (d, col) in [(0.0, WHITE), (2.0, pal(18))] {
            draw_poly_lines(self.player.x, self.player.y, 48, r + d, 0.0, 2.0, alpha(col, a));
        }
    }

    pub fn draw_puzzle_body(&self, u: &Ultimo, c: &Puzzle, mats: &Mats) {
        if u.size < 0.03 {
            return;
        }
        let big = &mats.beasts;
        let t = u.t;
        let k = 1.34 * u.size;
        let r = (61.0 * k).ceil();
        let mut q = Pose::new(Vec2::splat(r * 2.0), Vec2::splat(r), t);
        let red = if u.rage() || u.busy() { 1.0 } else { 0.0 };
        q.p[0] = vec4(c.look.x, c.look.y, red, k);
        q.p[1] = vec4(
            wince(u.hit, t),
            (u.hp / u.max).clamp(0.05, 1.0),
            if u.stage == Phase::Hot {
                1.0
            } else {
                0.74 - 0.3 * u.busy() as u8 as f32
            },
            0.0,
        );
        q.p[2] = vec4(
            c.spin.rem_euclid(TAU),
            (-c.spin * 0.7).rem_euclid(TAU),
            (c.spin * 0.45).rem_euclid(TAU),
            (t * 0.13).rem_euclid(TAU),
        );
        // entero: todas las piezas de sus anillos en su lugar. Agotado, se le abren
        for i in 0..42 {
            let gone = u.stage == Phase::Hot && (i * 7) % 5 < 3;
            q.pts[i / 4][i % 4] = if gone { 0.0 } else { 1.0 };
        }
        big.draw(&big.eye, u.pos, &q);
        if u.size < 0.1 && u.stage == Phase::End {
            // el puntito que se queda
            let w = (40.0 * (1.0 - ease(2.3, 2.9, u.st))).max(3.0);
            draw_rectangle((u.pos.x - w).round(), u.pos.y.round(), w * 2.0, 2.0, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Por mucho que se revuelva, sigue siendo una baraja completa, y siempre hay salida.
    #[test]
    fn siempre_hay_una_pieza_sana_cerca() {
        macroquad::rand::srand(9);
        for m in &MESSES {
            let mut p = Puzzle::new();
            p.cut(m.cols, m.rows);
            let n = p.n();
            for round in 0..200 {
                let here = gen_range(0, n);
                p.mix(m.trick, here);
                let mut s = p.slot[..n].to_vec();
                s.sort();
                assert_eq!(s, (0..n).collect::<Vec<_>>(), "{:?} {round}", m.trick);
                p.doom(here, m.bad);
                assert!(p.bad[here] && p.far[here] >= 1 && p.far[here] <= 2);
                assert_eq!(p.bad.iter().filter(|x| **x).count(), m.bad);
                // siguiendo la orilla celeste se llega
                let mut at = here;
                for _ in 0..3 {
                    if !p.bad[at] {
                        break;
                    }
                    at = p.around(at).into_iter().flatten().min_by_key(|j| p.far[*j]).unwrap();
                }
                assert!(!p.bad[at]);
            }
        }
    }
}
