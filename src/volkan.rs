//! Volkán, la montaña que camina.
//!
//! El golpe que mató al rey despierta algo peor: una de las montañas del paisaje no era una
//! montaña. Es medio dinosaurio y medio volcán, llena la pantalla y tiene tres placas de vidrio
//! volcánico; debajo de ellas late un corazón de magma. Cuando se apaga vuelve a ser montaña, y
//! le crece la selva encima.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line, ring};
use crate::dinos::DinoEnd;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Sus placas, desde el centro del cuerpo: (lugar, radio).
pub(crate) const PLATES: [(Vec2, f32); 3] = [
    (vec2(-88.0, -34.0), 23.0),
    (vec2(34.0, -62.0), 27.0),
    (vec2(142.0, 8.0), 23.0),
];
pub(crate) const HEART: Vec2 = vec2(-14.0, 34.0);
pub(crate) const CRATER: Vec2 = vec2(38.0, -210.0);
/// De dónde nacen los brazos: el de adelante y el de atrás.
pub(crate) const ARMS: [Vec2; 2] = [vec2(-80.0, 24.0), vec2(-40.0, 26.0)];
/// La cadera: alrededor de ella gira cuando se levanta sobre las patas de atrás.
const HIP: Vec2 = vec2(140.0, 70.0);
/// Donde pisa cada mano, y donde le cuelgan si está levantado.
pub(crate) const PAWS: [Vec2; 2] = [vec2(-146.0, 122.0), vec2(-66.0, 122.0)];
const HANG: [Vec2; 2] = [vec2(-203.0, 6.0), vec2(-168.0, 44.0)];
/// Del centro del cuerpo a la planta de los pies.
pub(crate) const FEET: f32 = 150.0;
pub(crate) const HEAD: Vec2 = vec2(-196.0, 6.0);
/// Dormido, esconde la cabeza detrás del brazo.
pub(crate) const NAP: Vec2 = vec2(-122.0, 92.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum State {
    /// Todavía es una montaña del paisaje.
    Asleep,
    Waking,
    Fight,
    /// Se enfría: vuelve a ser montaña.
    Cooling,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Act {
    Rest,
    /// Pisotón: una ola de piedra por el suelo y géiseres de lava.
    Quake,
    /// Su espalda hace erupción.
    Erupt,
    /// Traga aire (y a ti) y barre la pantalla con lava.
    Breath,
    /// Zarpazo por un carril.
    Swipe,
    /// Con la cola arranca peñascos y los lanza.
    Mace,
    Roar,
}

/// Cómo lleva una mano.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Hand {
    /// Puño, como pata.
    Fist,
    /// Garra abierta, y hacia dónde gira (0: de frente).
    Claw(f32),
    /// Agarrando un cuello, y hacia dónde va ese cuello.
    Grip(f32),
}

/// Qué parte de él se dibuja: cuando agarra algo, eso va en medio.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Part {
    All,
    /// Todo menos lo que va por delante de lo que agarra.
    Behind,
    /// El brazo de adelante.
    Arm,
    /// Los dedos de la otra mano.
    Fingers,
}

pub(crate) struct Bomb {
    from: Vec2,
    to: Vec2,
    t: f32,
    len: f32,
    /// Un peñasco se parte en rocas al caer; la lava estalla.
    rock: bool,
    done: bool,
}

pub(crate) struct Jet {
    x: f32,
    warn: f32,
    life: f32,
}

pub struct Volkan {
    pub pos: Vec2,
    pub(crate) t: f32,
    pub(crate) state: State,
    /// Segundos en este estado.
    pub(crate) st: f32,
    pub(crate) act: Act,
    pub(crate) at: f32,
    pub(crate) turn: u32,
    pub(crate) head: Vec2,
    pub(crate) jaw: f32,
    pub(crate) fury: f32,
    pub(crate) breath: f32,
    pub(crate) erupt: f32,
    pub(crate) plates: [f32; 3],
    pub(crate) plate: f32,
    pub(crate) heart: f32,
    pub(crate) heart_max: f32,
    pub(crate) bare: f32,
    pub(crate) cool: f32,
    pub(crate) hit: f32,
    /// Puños, desde el centro del cuerpo.
    pub(crate) fists: [Vec2; 2],
    pub(crate) hands: [Hand; 2],
    /// Qué tan abierta está cada garra (0..1).
    pub(crate) spread: [f32; 2],
    /// Cuánto se levanta sobre las patas de atrás (en radianes; con 0.4 ya está de pie).
    pub(crate) rear: f32,
    pub(crate) step: f32,
    /// Qué tan levantada lleva la cola (0..1).
    pub(crate) tail: f32,
    /// Lo que se echa hacia adelante al pegar.
    pub(crate) lunge: f32,
    pub(crate) aim: f32,
    pub(crate) bombs: Vec<Bomb>,
    pub(crate) jets: Vec<Jet>,
    /// Olas de piedra que corren por el suelo.
    pub(crate) crests: Vec<f32>,
    /// Chorro de lava encendido: hasta dónde llega.
    pub(crate) stream: Option<Vec2>,
    pub(crate) drizzle: f32,
    pub(crate) bolt: f32,
}

pub(crate) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cuánto hay que pararse para que la cabeza quede a la altura `y` (desde el cuerpo).
pub(crate) fn tilt(y: f32) -> f32 {
    ((HEAD.y - y) / 336.0).clamp(-0.05, 0.42)
}

/// El codo entre dos puntos; si no alcanza, el brazo se estira.
fn elbow(s: Vec2, h: Vec2, bend: f32) -> Vec2 {
    let l = (h - s).length().max(1.0);
    let k = (l / 133.0).max(1.0);
    let (a, b) = (74.0 * k, 61.0 * k);
    let x = ((a * a - b * b + l * l) / (2.0 * l)).clamp(-a, a);
    let y = (a * a - x * x).max(0.0).sqrt();
    let u = (h - s) / l;
    s + u * x + vec2(-u.y, u.x) * y * bend
}

impl Volkan {
    pub fn new(b: Vec2, hard: f32) -> Volkan {
        let plate = 21.0 * hard;
        let heart = 62.0 * hard;
        Volkan {
            pos: vec2(b.x + 420.0, b.y - FEET - 8.0),
            t: 0.0,
            state: State::Asleep,
            st: 0.0,
            act: Act::Rest,
            at: 0.0,
            turn: 0,
            head: NAP,
            jaw: 0.0,
            fury: 0.0,
            breath: 0.0,
            erupt: 0.0,
            plates: [plate; 3],
            plate,
            heart,
            heart_max: heart,
            bare: 0.0,
            cool: 1.0,
            hit: 0.0,
            fists: PAWS,
            hands: [Hand::Fist; 2],
            spread: [0.0; 2],
            rear: 0.0,
            step: 0.0,
            tail: 0.0,
            lunge: 0.0,
            aim: b.y * 0.5,
            bombs: Vec::new(),
            jets: Vec::new(),
            crests: Vec::new(),
            stream: None,
            drizzle: 2.0,
            bolt: 0.0,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        for m in self.bombs.iter_mut() {
            m.from *= k;
            m.to *= k;
        }
        for j in self.jets.iter_mut() {
            j.x *= k.x;
        }
        for c in self.crests.iter_mut() {
            *c *= k.x;
        }
        if let Some(p) = &mut self.stream {
            *p *= k;
        }
        self.aim *= k.y;
        self.pos *= k;
    }

    pub fn debug_end(&mut self) {
        match self.state {
            State::Asleep | State::Waking => self.t = self.t.max(3.4),
            State::Fight if self.plates.iter().any(|p| *p > 0.0) => {
                for p in self.plates.iter_mut().filter(|p| **p > 0.0) {
                    *p = 0.01;
                }
            }
            _ => self.heart = 0.01,
        }
    }

    /// Cuánto le queda (0..1) y qué hay que hacer.
    pub fn bar(&self) -> Option<(f32, &'static str)> {
        if !matches!(self.state, State::Fight) {
            return None;
        }
        let all = self.plate * 3.0 + self.heart_max;
        let left = self.plates.iter().map(|p| p.max(0.0)).sum::<f32>() + self.heart.max(0.0);
        let sub = if self.bare > 0.5 {
            "¡AL CORAZÓN!"
        } else {
            "ROMPE SUS TRES PLACAS"
        };
        Some((left / all, sub))
    }

    pub(crate) fn mouth(&self) -> Vec2 {
        self.pos + self.head + vec2(-52.0, 24.0)
    }

    /// Un punto de su cuerpo, contando lo que se haya levantado.
    pub(crate) fn lift(&self, q: Vec2) -> Vec2 {
        HIP + rot(q - HIP, self.rear)
    }

    /// Dónde carga la cabeza si no está haciendo nada con ella.
    pub(crate) fn brow(&self) -> Vec2 {
        self.lift(HEAD)
    }

    /// El codo de un brazo: del hombro al puño, o a la muñeca si está agarrando.
    fn elbow(&self, i: usize) -> Vec2 {
        let to = match self.hands[i] {
            Hand::Grip(a) => self.fists[i] + vec2(-a.sin(), a.cos()) * 40.0,
            _ => self.fists[i],
        };
        elbow(self.lift(ARMS[i]), to, 1.0)
    }

    /// Se para o se vuelve a apoyar, sin brincos.
    pub(crate) fn stand(&mut self, rear: f32, k: f32, dt: f32) {
        self.rear += (rear - self.rear) * (1.0 - (-k * dt).exp());
        if rear == 0.0 && self.rear < 0.004 {
            self.rear = 0.0;
        }
    }

    /// Lleva una mano a un lugar, en la forma que toque.
    pub(crate) fn reach(&mut self, i: usize, to: Vec2, hand: Hand, k: f32, dt: f32) {
        self.fists[i] += (to - self.fists[i]) * (1.0 - (-k * dt).exp());
        self.hands[i] = match (self.hands[i], hand) {
            // la garra gira poco a poco
            (Hand::Claw(a), Hand::Claw(b)) => Hand::Claw(a + (b - a) * (1.0 - (-9.0 * dt).exp())),
            (Hand::Grip(a), Hand::Grip(b)) => Hand::Grip(a + (b - a) * (1.0 - (-14.0 * dt).exp())),
            _ => hand,
        };
        let open = matches!(hand, Hand::Claw(_)) as u8 as f32;
        self.spread[i] += (open - self.spread[i]) * (1.0 - (-8.0 * dt).exp());
    }

    /// Dónde descansa una mano: en el suelo, o colgando enfrente si está levantado.
    pub(crate) fn rest_hand(&self, i: usize) -> (Vec2, Hand) {
        let up = ease(0.05, 0.20, self.rear);
        let sway = vec2(
            5.0 * (self.t * 1.1 + i as f32 * 1.9).sin(),
            6.0 * (self.t * 1.6 + i as f32 * 2.3).sin(),
        );
        // entre más derecho, más alto le cuelgan
        let hang = HANG[i] + sway + vec2(30.0, -110.0) * (self.rear - 0.28);
        let hand = if up > 0.35 {
            Hand::Claw(0.16 + 0.14 * i as f32 + 0.10 * (self.t * 1.3 + i as f32).sin())
        } else {
            Hand::Fist
        };
        (PAWS[i].lerp(hang, up), hand)
    }

    /// Cómo está parado, para dibujarlo en un cuadro de `size` con el centro del cuerpo en `org`.
    fn pose(&self, size: Vec2, org: Vec2, part: Part) -> Pose {
        let v = self;
        let mut p = Pose::new(size, org, v.t);
        p.p[0] = vec4(v.head.x.round(), v.head.y.round(), v.jaw, v.fury);
        // el destello parpadea: es tan grande que, si se queda, deslumbra
        let flash = if v.hit > 0.0 && (v.t * 15.0).fract() < 0.4 {
            0.13
        } else {
            0.0
        };
        p.p[1] = vec4(flash, v.breath, v.bare, v.cool);
        let whole = |i: usize| {
            if v.plates[i] <= 0.0 {
                0.0
            } else {
                (v.plates[i] / v.plate).clamp(0.05, 1.0)
            }
        };
        p.p[2] = vec4(whole(0), whole(1), whole(2), v.erupt);
        for i in 0..2 {
            let e = v.elbow(i);
            p.pts[2 * i] = vec4(e.x, e.y, 0.0, 0.0);
            let (hand, aim) = match v.hands[i] {
                Hand::Fist => (0.0, 0.0),
                Hand::Claw(a) => (0.55 + 0.45 * v.spread[i], a),
                // la de adelante se ve por el dorso; la de atrás, por los dedos
                Hand::Grip(a) => (2.0 + i as f32, a),
            };
            p.pts[2 * i + 1] = vec4(v.fists[i].x, v.fists[i].y, hand, aim);
        }
        p.pts[0].z = v.rear;
        p.pts[0].w = part as u8 as f32;
        // la cola: se enrosca, y para lanzar se tiende y azota
        let mut q = vec2(196.0, 44.0);
        let calm = 1.0 - v.cool;
        for i in 0..9 {
            let u = i as f32;
            p.pts[4 + i] = vec4(q.x, q.y, 46.0 - 4.1 * u, 0.0);
            let a = 0.62 - (0.46 + 0.10 * v.tail) * u - 0.5 * v.tail + 0.12 * calm * (v.t * 1.5 - u * 0.6).sin();
            q += Vec2::from_angle(a) * (28.0 - 1.2 * u);
        }
        p.pts[13] = vec4(q.x, q.y, 25.0, 0.0);
        p
    }

    /// Lo que le pone al cielo: ceniza y relámpagos.
    pub fn mood(&self) -> Vec4 {
        let ash = match self.state {
            State::Asleep => 0.0,
            State::Waking => ease(0.2, 2.0, self.st),
            State::Fight => 1.0,
            State::Cooling => 1.0 - ease(1.0, 4.4, self.st),
        };
        vec4(ash, self.bolt, self.pos.x, self.erupt)
    }

    /// Cuerpos con los que se choca.
    fn bodies(&self) -> [(Vec2, f32); 6] {
        let p = self.pos;
        let e = self.elbow(0);
        [
            (p + self.head + vec2(-6.0, -6.0), 34.0),
            (p + self.head + vec2(-48.0, 5.0), 20.0),
            (p + self.fists[0], 34.0),
            (p + (e + self.fists[0]) * 0.5, 32.0),
            (p + self.lift(vec2(-40.0, 4.0)), 78.0),
            (p + self.lift(vec2(70.0, 0.0)), 96.0),
        ]
    }
}

impl Game {
    pub fn update_volkan(&mut self, v: &mut Volkan, dt: f32) -> DinoEnd {
        let b = self.bounds;
        v.t += dt;
        v.st += dt;
        v.hit -= dt;
        v.bolt = (v.bolt - dt * 3.0).max(0.0);
        let home = vec2((b.x * 0.72).max(b.x - 262.0), b.y - FEET - 8.0);
        match v.state {
            State::Asleep => {
                // llega con el paisaje, como cualquier otra montaña
                let k = ease(0.0, 3.4, v.t);
                v.pos = vec2(b.x + 420.0 + (home.x - b.x - 420.0) * k, home.y);
                if v.t > 4.0 {
                    v.state = State::Waking;
                    v.st = 0.0;
                    self.snd(Sfx::Collapse);
                    self.run.mind.say("NO, NO, NO. ESA NO LA DESPIERTES.");
                }
            }
            State::Waking => {
                v.pos = home;
                v.cool = 1.0 - ease(0.5, 2.1, v.st);
                v.fury = 0.5 * ease(0.8, 2.0, v.st);
                self.shake = self.shake.max(2.0 + 5.0 * ease(0.0, 2.0, v.st));
                v.stand(0.40 * ease(1.2, 2.0, v.st) * (1.0 - ease(2.9, 3.2, v.st)), 9.0, dt);
                v.head = NAP.lerp(v.brow() + vec2(8.0, -10.0), ease(0.9, 2.1, v.st));
                // se le cae la selva de encima
                if v.st < 2.0 && gen_range(0.0, 1.0) < dt * 90.0 {
                    let q = v.pos + vec2(gen_range(-120.0, 170.0), gen_range(-180.0, 0.0));
                    let c = if gen_range(0, 3) == 0 { Ramp::Steel } else { Ramp::Lime };
                    self.parts.spark(
                        q,
                        vec2(gen_range(-40.0, 30.0), gen_range(10.0, 90.0)),
                        1.1,
                        0.8,
                        c,
                        2,
                        false,
                    );
                }
                let mark = |at: f32| v.st >= at && v.st - dt < at;
                if mark(0.9) {
                    self.banner("ESO NO ERA UNA MONTAÑA", "EL GOLPE LA DESPERTÓ", Ramp::Fire);
                    self.note("volkan: despierta");
                    self.snd(Sfx::Warning);
                }
                if mark(2.2) {
                    self.snd(Sfx::Nova);
                    self.shake = 16.0;
                    self.push_wave(v.mouth(), 3.0, 420.0);
                    self.flash = self.flash.max(0.4);
                    v.erupt = 1.0;
                    v.bolt = 1.0;
                }
                v.jaw += (if v.st > 2.0 { 1.0 } else { 0.0 } - v.jaw) * (1.0 - (-9.0 * dt).exp());
                if mark(3.25) {
                    self.snd(Sfx::Slam);
                    self.snd(Sfx::Boom3);
                    self.shake = 18.0;
                    self.stomp(v.pos + vec2(-110.0, 146.0), 110.0);
                    self.push_wave(v.pos + vec2(-110.0, 140.0), 2.6, 420.0);
                }
                if v.st > 3.5 {
                    v.state = State::Fight;
                    v.st = 0.0;
                    v.act = Act::Rest;
                    v.at = 0.0;
                    self.announce("VOLKÁN", "LA MONTAÑA QUE CAMINA", Ramp::Fire);
                }
            }
            State::Fight => {
                v.pos = home + vec2(-v.lunge, 2.0 * (v.t * 0.9).sin());
                self.fight_volkan(v, dt);
                if v.heart <= 0.0 {
                    self.fell_volkan(v);
                }
            }
            State::Cooling => {
                v.pos = home;
                v.cool = ease(0.6, 3.4, v.st);
                // el pecho se le cierra
                v.bare = 1.0 - ease(1.2, 2.8, v.st);
                v.fury *= 1.0 - (0.9 * dt).min(1.0);
                v.jaw += (0.0 - v.jaw) * (1.0 - (-1.6 * dt).exp());
                v.lunge = 0.0;
                v.stand(0.0, 2.2, dt);
                v.head += (NAP - v.head) * (1.0 - (-1.1 * dt).exp());
                v.breath = 0.0;
                if v.st < 1.4 && gen_range(0.0, 1.0) < dt * 16.0 {
                    let q = v.pos + vec2(gen_range(-150.0, 170.0), gen_range(-150.0, 90.0));
                    self.boom(q, gen_range(5.0, 10.0), Ramp::Fire);
                }
                if v.st > 1.4 && v.st < 4.2 && gen_range(0.0, 1.0) < dt * 40.0 {
                    let q = v.pos + vec2(gen_range(-120.0, 170.0), gen_range(-190.0, 40.0));
                    self.parts.spark(
                        q,
                        vec2(gen_range(-14.0, 14.0), -gen_range(8.0, 34.0)),
                        1.4,
                        0.6,
                        Ramp::Lime,
                        1,
                        true,
                    );
                }
                if v.st >= 2.2 && v.st - dt < 2.2 {
                    self.banner("OTRA VEZ ES MONTAÑA", "DUERME, VOLKÁN", Ramp::Lime);
                    self.snd(Sfx::Victory);
                    let c = v.pos + v.lift(CRATER);
                    for _ in 0..3 {
                        self.spawn_gems(c, 24);
                    }
                }
            }
        }
        v.erupt = (v.erupt - dt * 0.7).max(0.0);
        self.walk_volkan(v, dt);
        self.lava_volkan(v, dt);
        if v.state == State::Cooling && v.st > 5.6 {
            DinoEnd::Done
        } else {
            DinoEnd::Going
        }
    }

    /// Camina en su sitio: es el mundo el que pasa.
    fn walk_volkan(&mut self, v: &mut Volkan, dt: f32) {
        let awake = 1.0 - v.cool;
        let busy = v.state == State::Fight && matches!(v.act, Act::Quake | Act::Swipe);
        let last = v.step;
        v.step += dt * 1.25 * awake * if busy { 0.0 } else { 1.0 };
        let foot = |ph: f32| {
            let c = (ph * PI).cos();
            let up = (ph * PI).sin().max(0.0);
            vec2(24.0 * c, -20.0 * up)
        };
        // parado sobre las patas de atrás, las manos le quedan libres
        let down = 1.0 - ease(0.05, 0.20, v.rear);
        for i in if busy { 1..2 } else { 0..2 } {
            let (to, hand) = v.rest_hand(i);
            let step = if busy { Vec2::ZERO } else { foot(v.step + i as f32) };
            v.reach(i, to + step * awake * down, hand, 7.0, dt);
        }
        if !busy {
            // cada paso se siente
            if v.step.floor() != last.floor() && v.state == State::Fight && down > 0.5 {
                self.shake = self.shake.max(2.6);
                self.snd(Sfx::Boom2);
                let i = v.step.floor() as usize % 2;
                let q = v.pos + v.fists[i] + vec2(0.0, 26.0);
                for _ in 0..9 {
                    self.parts.spark(
                        q + vec2(gen_range(-26.0, 26.0), 0.0),
                        vec2(gen_range(-40.0, 40.0), -gen_range(6.0, 36.0)),
                        0.6,
                        2.0,
                        Ramp::Steel,
                        2,
                        false,
                    );
                }
            }
        }
        // humo y chispas del cráter
        if awake > 0.4 {
            let q = v.pos + v.lift(CRATER);
            let n = 14.0 + 110.0 * v.erupt + 26.0 * v.fury;
            if gen_range(0.0, 1.0) < dt * n {
                let hot = gen_range(0.0, 1.0) < 0.35 + 0.5 * v.erupt;
                self.parts.spark(
                    q + vec2(gen_range(-22.0, 22.0), 0.0),
                    vec2(gen_range(-34.0, 26.0), -gen_range(30.0, 90.0 + 160.0 * v.erupt)),
                    gen_range(0.6, 1.3),
                    0.7,
                    if hot { Ramp::Fire } else { Ramp::Steel },
                    2,
                    hot,
                );
            }
        }
    }

    fn fight_volkan(&mut self, v: &mut Volkan, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        v.at += dt;
        let open = v.bare > 0.0;
        if open {
            v.bare = (v.bare + dt * 1.4).min(1.0);
        }
        let calm = if open { 0.85 } else { 0.18 };
        v.fury += (calm - v.fury) * (1.0 - (-1.6 * dt).exp());
        if gen_range(0.0, 1.0) < dt * 0.35 {
            v.bolt = 1.0;
        }
        let brow = v.brow();
        let mut goal = brow + vec2(7.0 * (v.t * 0.9).sin(), 9.0 * (v.t * 0.7).cos());
        let (mut jaw, mut breath, mut tail, mut lunge) = (0.08 + 0.05 * (v.t * 1.7).sin(), 0.0, 0.0, 0.0);
        // cuánto se para, y qué tan rápido
        let (mut rear, mut heave) = (0.0, 4.5);
        let mut quick = 2.6;
        let at = v.at;
        let mark = |x: f32| at >= x && at - dt < x;
        v.stream = None;
        match v.act {
            Act::Rest => {
                let wait = if open { 0.45 } else { 0.95 };
                if at > wait {
                    v.act = self.next_act(v.turn);
                    v.turn += 1;
                    v.at = 0.0;
                    v.aim = player.y;
                    match v.act {
                        Act::Quake | Act::Swipe => self.snd(Sfx::Charge),
                        Act::Breath => self.snd(Sfx::Dive),
                        Act::Roar => self.snd(Sfx::Collapse),
                        _ => {}
                    }
                }
            }
            Act::Quake => {
                goal += vec2(14.0, -8.0);
                if at < 0.95 {
                    // se para y levanta el puño
                    rear = 0.34;
                    v.reach(0, vec2(-132.0, -156.0), Hand::Fist, 6.0, dt);
                    self.lanes.push((b.y - 26.0, 50.0));
                } else {
                    heave = 22.0;
                    jaw = 0.8;
                    v.reach(0, vec2(-172.0, 124.0), Hand::Fist, 22.0, dt);
                }
                if mark(1.08) {
                    self.snd(Sfx::Slam);
                    self.snd(Sfx::Boom3);
                    self.shake = 15.0;
                    let q = v.pos + vec2(-172.0, 146.0);
                    self.push_wave(q, 2.4, 380.0);
                    self.stomp(q, 70.0);
                    v.crests.push(q.x - 20.0);
                    let n = if open { 4 } else { 3 };
                    for k in 0..n {
                        // uno donde estás y los demás repartidos: siempre queda por dónde
                        let x = if k == 0 {
                            player.x
                        } else {
                            b.x * (0.08 + 0.46 * (k as f32 - 0.5) / (n as f32 - 1.0)) + gen_range(-16.0, 16.0)
                        };
                        v.jets.push(Jet {
                            x,
                            warn: 0.75 + 0.22 * k as f32,
                            life: 0.95,
                        });
                    }
                }
                if at > 2.3 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
            Act::Erupt => {
                goal += vec2(14.0, 14.0);
                quick = 4.0;
                if mark(0.02) {
                    self.snd(Sfx::Alarm);
                }
                if at > 0.55 && at < 2.1 {
                    v.erupt = 1.0;
                    self.shake = self.shake.max(4.0);
                    let gap = if open { 0.115 } else { 0.155 };
                    if (at / gap).floor() != ((at - dt) / gap).floor() {
                        let n = ((at - 0.55) / gap) as i32;
                        let to = if n % 4 == 1 {
                            player + rand_dir() * 14.0
                        } else {
                            vec2(gen_range(0.02, 0.56) * b.x, gen_range(0.08, 0.92) * b.y)
                        };
                        self.throw_lava(v, to, 1.5 + gen_range(0.0, 0.5), false);
                        if n % 3 == 0 {
                            self.snd(Sfx::Missile);
                        }
                    }
                }
                if at > 2.9 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
            Act::Breath => {
                // primero traga aire: todo se va hacia su boca
                let y = (v.aim - v.pos.y - 24.0).clamp(-86.0, 44.0) * 0.75;
                rear = tilt(y).max(0.0);
                goal = vec2(brow.x - 10.0, y);
                quick = 4.0;
                jaw = 1.0;
                lunge = 26.0;
                if at < 1.45 {
                    breath = ease(0.2, 1.4, at);
                    let m = v.mouth();
                    let d = m - player;
                    self.player += dir_or(d, Vec2::X) * 46.0 * ease(0.2, 0.8, at) * dt;
                    if gen_range(0.0, 1.0) < dt * 120.0 {
                        let a = PI + gen_range(-1.0, 1.0);
                        let q = m + Vec2::from_angle(a) * gen_range(70.0, 190.0);
                        self.parts.spark(q, (m - q) * 2.4, 0.42, 0.0, Ramp::Fire, 1, true);
                    }
                    if at > 0.35 {
                        let (e, _) = self.stream_end(v, 0.0);
                        if (at * 14.0).fract() < 0.55 {
                            v.stream = Some(-e);
                        }
                    }
                } else if at < 3.35 {
                    breath = 1.0;
                    let k = (at - 1.45) / 1.9;
                    let (e, thick) = self.stream_end(v, k);
                    v.stream = Some(e);
                    self.shake = self.shake.max(5.0);
                    if mark(1.46) {
                        self.snd(Sfx::LanceFire);
                        self.snd(Sfx::Nova);
                        self.shake = 12.0;
                    }
                    self.hazards.push(Hazard {
                        a: v.mouth(),
                        b: e,
                        r: thick,
                        trap: Trap::Lava,
                        blow: Blow::Fire,
                        dmg: 9.0,
                    });
                }
                if at > 3.9 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
            Act::Swipe => {
                let y = (v.aim - v.pos.y).clamp(-150.0, 112.0);
                if at < 1.0 {
                    if at < 0.45 {
                        v.aim += (player.y - v.aim) * (1.0 - (-6.0 * dt).exp());
                    }
                    self.lanes.push((v.pos.y + y, 58.0));
                    v.reach(0, vec2(-96.0, y * 0.5 - 60.0), Hand::Claw(1.0), 7.0, dt);
                    lunge = -22.0;
                    rear = 0.26;
                    goal += vec2(20.0, 0.0);
                } else if at < 1.55 {
                    lunge = 128.0;
                    rear = 0.10;
                    heave = 9.0;
                    quick = 9.0;
                    jaw = 0.9;
                    v.reach(0, vec2(-262.0, y), Hand::Claw(-0.1), 19.0, dt);
                    let e = v.elbow(0);
                    self.hazards.push(Hazard {
                        a: v.pos + e,
                        b: v.pos + v.fists[0],
                        r: 31.0,
                        trap: Trap::Lava,
                        blow: Blow::Crash,
                        dmg: 12.0,
                    });
                } else {
                    let (to, hand) = v.rest_hand(0);
                    v.reach(0, to, hand, 4.5, dt);
                }
                if mark(1.16) {
                    // el puño arranca un puñado de piedras y lo avienta por el carril
                    self.snd(Sfx::Slam);
                    self.shake = 12.0;
                    let q = v.pos + vec2(-270.0, y);
                    self.push_wave(q, 2.0, 340.0);
                    for k in 0..6 {
                        self.meteors.push(crate::eventos::Meteor::new(
                            q + vec2(-18.0 - 15.0 * k as f32, gen_range(-20.0, 20.0)),
                            vec2(-gen_range(230.0, 300.0), gen_range(-9.0, 9.0)),
                            1 + (k % 2) as u8,
                        ));
                    }
                }
                if at > 2.3 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
            Act::Mace => {
                tail = if at < 1.0 { 1.0 } else { -0.6 };
                goal += vec2(16.0, 10.0);
                if mark(1.05) {
                    self.snd(Sfx::Slam);
                    self.shake = 10.0;
                    let n = if open { 4 } else { 3 };
                    for k in 0..n {
                        let u = (k as f32 + 0.5) / n as f32;
                        let to = if k == 0 {
                            player
                        } else {
                            vec2(
                                b.x * (0.06 + 0.46 * u),
                                b.y * (0.18 + 0.68 * ((k * 2 % n) as f32 + 0.5) / n as f32),
                            )
                        };
                        self.throw_lava(v, to, 1.3 + 0.28 * k as f32, true);
                    }
                }
                if at > 2.0 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
            Act::Roar => {
                goal += vec2(-4.0, -14.0);
                rear = if at < 1.6 { 0.38 } else { 0.0 };
                heave = if at < 1.6 { 6.0 } else { 14.0 };
                jaw = 1.0;
                quick = 5.0;
                self.shake = self.shake.max(5.0);
                self.player.x = (self.player.x - 30.0 * dt).max(8.0);
                for k in 0..3 {
                    if mark(0.4 + 0.45 * k as f32) {
                        let m = v.mouth();
                        let gap = (player - m).to_angle() + [0.24, -0.24, 0.0][k];
                        for i in 0..25 {
                            let a = PI - 1.32 + i as f32 * 0.11;
                            let off = (a - gap + PI).rem_euclid(TAU) - PI;
                            if off.abs() > 0.12 {
                                self.enemy_shot(m, Vec2::from_angle(a) * 104.0 * bs, ShotKind::Fire);
                            }
                        }
                        self.ring_fx(m, 260.0, 0.7, Ramp::Fire);
                        self.push_wave(m, 1.2, 360.0);
                    }
                }
                if mark(1.75) {
                    // cae otra vez sobre las manos
                    self.snd(Sfx::Slam);
                    self.shake = self.shake.max(9.0);
                    self.stomp(v.pos + vec2(-106.0, 146.0), 90.0);
                }
                if at > 1.9 {
                    v.act = Act::Rest;
                    v.at = 0.0;
                }
            }
        }
        v.stand(rear, heave, dt);
        // con el corazón al aire, no para de llover lava
        if open {
            v.drizzle -= dt;
            if v.drizzle <= 0.0 {
                v.drizzle = 1.25;
                self.throw_lava(v, player + rand_dir() * 10.0, 1.6, false);
            }
        }
        v.head += (goal - v.head) * (1.0 - (-quick * dt).exp());
        v.jaw += (jaw - v.jaw) * (1.0 - (-9.0 * dt).exp());
        v.breath += (breath - v.breath) * (1.0 - (-8.0 * dt).exp());
        v.tail += (tail - v.tail) * (1.0 - (-if tail < 0.0 { 16.0 } else { 4.0 } * dt).exp());
        v.lunge += (lunge - v.lunge) * (1.0 - (-if lunge > 60.0 { 15.0 } else { 3.6 } * dt).exp());
    }

    /// Polvo y piedras a los lados de algo enorme que cayó en `q`.
    pub(crate) fn stomp(&mut self, q: Vec2, w: f32) {
        for k in 0..46 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            self.parts.spark(
                q + vec2(gen_range(-0.5, 0.5) * w, gen_range(-4.0, 2.0)),
                vec2(side * gen_range(30.0, 210.0), -gen_range(4.0, 70.0)),
                gen_range(0.5, 1.1),
                2.0,
                if k % 5 == 0 { Ramp::Fire } else { Ramp::Steel },
                2,
                false,
            );
        }
    }

    /// Qué sigue: un orden que no se repite, y cada tercera vez lo que más te cuesta.
    fn next_act(&self, turn: u32) -> Act {
        const SCRIPT: [Act; 11] = [
            Act::Roar,
            Act::Quake,
            Act::Breath,
            Act::Erupt,
            Act::Swipe,
            Act::Mace,
            Act::Breath,
            Act::Quake,
            Act::Roar,
            Act::Erupt,
            Act::Swipe,
        ];
        if turn % 3 == 2 {
            match self.run.weak.worst() {
                Some(Blow::Beam | Blow::Fire | Blow::Bolt) => return Act::Breath,
                Some(Blow::Rock | Blow::Mine) => return if turn % 2 == 0 { Act::Erupt } else { Act::Mace },
                Some(Blow::Crash | Blow::Wall) => return if turn % 2 == 0 { Act::Swipe } else { Act::Quake },
                Some(Blow::Shot | Blow::Read) => return Act::Roar,
                _ => {}
            }
        }
        SCRIPT[turn as usize % SCRIPT.len()]
    }

    /// Dónde termina el chorro (barre desde la orilla que te queda más lejos) y qué tan ancho va.
    fn stream_end(&self, v: &Volkan, k: f32) -> (Vec2, f32) {
        let b = self.bounds;
        let down = v.turn % 2 == 0;
        let (from, to) = if down { (0.04, 0.80) } else { (0.96, 0.20) };
        (vec2(-30.0, b.y * (from + (to - from) * k)), 13.0)
    }

    fn throw_lava(&mut self, v: &mut Volkan, to: Vec2, len: f32, rock: bool) {
        let b = self.bounds;
        if v.bombs.len() > 22 {
            return;
        }
        let from = if rock {
            v.pos + vec2(230.0, -120.0)
        } else {
            v.pos + v.lift(CRATER) + vec2(gen_range(-14.0, 14.0), 0.0)
        };
        v.bombs.push(Bomb {
            from,
            to: to.clamp(vec2(8.0, 10.0), b - vec2(8.0, 8.0)),
            t: 0.0,
            len,
            rock,
            done: false,
        });
    }

    /// Lo que anda suelto: bombas, géiseres y olas de piedra. Nada de eso distingue bandos.
    fn lava_volkan(&mut self, v: &mut Volkan, dt: f32) {
        let b = self.bounds;
        let bs = self.bspeed();
        let quiet = v.state == State::Cooling;
        if quiet {
            v.bombs.clear();
            v.jets.clear();
            v.crests.clear();
            v.stream = None;
            return;
        }
        let mut land = Vec::new();
        for m in v.bombs.iter_mut() {
            m.t += dt;
            let q = m.at();
            if gen_range(0.0, 1.0) < dt * 34.0 {
                self.parts.spark(
                    q,
                    rand_dir() * 9.0,
                    0.5,
                    1.0,
                    if m.rock { Ramp::Steel } else { Ramp::Fire },
                    2,
                    !m.rock,
                );
            }
            if m.t >= m.len {
                m.done = true;
                land.push((m.to, m.rock));
            }
        }
        v.bombs.retain(|m| !m.done);
        for (p, rock) in land {
            self.boom(
                p,
                if rock { 6.0 } else { 8.0 },
                if rock { Ramp::Steel } else { Ramp::Fire },
            );
            self.shake = self.shake.max(4.0);
            self.hazards.push(Hazard {
                a: p,
                b: p,
                r: if rock { 20.0 } else { 25.0 },
                trap: Trap::Lava,
                blow: if rock { Blow::Rock } else { Blow::Fire },
                dmg: 14.0,
            });
            if rock {
                for k in 0..3 {
                    let a = PI + (k as f32 - 1.0) * 0.8;
                    self.meteors.push(crate::eventos::Meteor::new(
                        p,
                        Vec2::from_angle(a) * gen_range(60.0, 100.0),
                        2,
                    ));
                }
            } else {
                let turn = gen_range(0.0, TAU);
                for k in 0..5 {
                    let a = turn + k as f32 * TAU / 5.0;
                    self.enemy_shot(p, Vec2::from_angle(a) * 62.0 * bs, ShotKind::Fire);
                }
            }
        }
        for j in v.jets.iter_mut() {
            if j.warn > 0.0 {
                j.warn -= dt;
                if j.warn <= 0.0 {
                    self.snd(Sfx::Missile);
                    self.shake = self.shake.max(4.0);
                    self.flash_light(vec2(j.x, b.y - 40.0), vec3(1.0, 0.5, 0.15), 170.0, 1.6, 0.7);
                }
            } else {
                j.life -= dt;
                let top = b.y - j.height() * b.y * 0.74;
                self.hazards.push(Hazard {
                    a: vec2(j.x, top),
                    b: vec2(j.x, b.y),
                    r: 9.0,
                    trap: Trap::Lava,
                    blow: Blow::Fire,
                    dmg: 10.0,
                });
                if gen_range(0.0, 1.0) < dt * 60.0 {
                    self.parts.spark(
                        vec2(j.x, top),
                        vec2(gen_range(-70.0, 70.0), -gen_range(10.0, 90.0)),
                        0.8,
                        0.9,
                        Ramp::Fire,
                        2,
                        true,
                    );
                }
            }
        }
        v.jets.retain(|j| j.life > 0.0);
        for x in v.crests.iter_mut() {
            *x -= 330.0 * dt;
            self.hazards.push(Hazard {
                a: vec2(*x, b.y - 30.0),
                b: vec2(*x, b.y),
                r: 13.0,
                trap: Trap::Lava,
                blow: Blow::Rock,
                dmg: 10.0,
            });
            for _ in 0..2 {
                self.parts.spark(
                    vec2(*x + gen_range(-10.0, 16.0), b.y - gen_range(0.0, 30.0)),
                    vec2(gen_range(20.0, 80.0), -gen_range(20.0, 100.0)),
                    0.5,
                    1.5,
                    if gen_range(0, 3) == 0 { Ramp::Fire } else { Ramp::Steel },
                    2,
                    false,
                );
            }
        }
        v.crests.retain(|x| *x > -40.0);
    }

    fn fell_volkan(&mut self, v: &mut Volkan) {
        self.note(&format!("volkan: cae en {:.0}s", v.st));
        let c = v.pos + v.lift(HEART);
        v.state = State::Cooling;
        v.st = 0.0;
        v.act = Act::Rest;
        self.beams.clear();
        self.lanes.clear();
        self.ebullets.clear();
        self.hazards.clear();
        self.flash = 0.8;
        self.shake = 18.0;
        self.slowmo = self.slowmo.max(1.6);
        self.push_wave(c, 4.0, 460.0);
        self.fx.boss_down(c);
        self.snd(Sfx::Nova);
        self.add_score(9000 * (self.run.lap as u64 + 1), c, true);
        self.log(crate::retrato::Mark::Boss);
        self.run.mind.say("TARDÓ MILLONES DE AÑOS EN CRECER.");
    }

    /// ¿La bala se quedó en él?
    pub fn volkan_hit(&mut self, v: &mut Volkan, p: Vec2, r: f32, dmg: f32) -> bool {
        if v.state != State::Fight {
            return false;
        }
        // si la pelea se alarga, se va cansando
        let dmg = dmg * (1.0 + ((v.st - 55.0) / 30.0).clamp(0.0, 2.0));
        let open = v.bare > 0.4;
        if open && p.distance(v.pos + v.lift(HEART)) < 31.0 + r {
            v.heart -= dmg;
            v.hit = 0.05;
            self.parts.burst(p, Ramp::Fire, 3, 90.0, 0.3);
            self.snd(Sfx::Hit);
            return true;
        }
        if !open {
            for (i, (c, q)) in PLATES.into_iter().enumerate() {
                if v.plates[i] > 0.0 && p.distance(v.pos + v.lift(c)) < q + r {
                    self.chip_plate(v, i, dmg);
                    self.parts.burst(p, Ramp::Cyan, 3, 80.0, 0.25);
                    return true;
                }
            }
        }
        // en la roca casi no le duele, pero le duele
        let bodies = v.bodies();
        let hard = bodies[..4].iter().any(|(c, q)| p.distance(*c) < q * 0.92 + r);
        let deep = p.x > v.pos.x + 176.0 && (p.y - v.pos.y).abs() < 120.0;
        if !hard && !deep {
            return false;
        }
        self.parts
            .burst(p, if open { Ramp::Fire } else { Ramp::Steel }, 2, 70.0, 0.22);
        if open {
            v.heart -= dmg * 0.45;
            v.hit = v.hit.max(0.02);
        } else if let Some(i) = v.plates.iter().position(|h| *h > 0.0) {
            self.chip_plate(v, i, dmg * 0.3);
        }
        if gen_range(0, 14) == 0 {
            self.snd(Sfx::Reflect);
        }
        true
    }

    fn chip_plate(&mut self, v: &mut Volkan, i: usize, dmg: f32) {
        let was = v.plates[i];
        v.plates[i] -= dmg;
        if v.plates[i] > 0.0 || was <= 0.0 {
            return;
        }
        let c = v.pos + v.lift(PLATES[i].0);
        self.boom(c, 11.0, Ramp::Fire);
        self.parts.burst(c, Ramp::Cyan, 40, 210.0, 0.9);
        self.push_wave(c, 2.4, 380.0);
        self.shake = self.shake.max(11.0);
        self.slowmo = self.slowmo.max(0.35);
        self.snd(Sfx::ShieldBreak);
        self.spawn_gems(c, 14);
        self.drop_cycle(c - vec2(120.0, 0.0));
        v.erupt = 1.0;
        v.bolt = 1.0;
        v.act = Act::Rest;
        v.at = -0.9;
        v.jaw = 1.0;
        let left = v.plates.iter().filter(|p| **p > 0.0).count();
        if left == 0 {
            v.bare = 0.01;
            self.banner("SE LE ABRIÓ EL PECHO", "AHÍ LATE: DISPÁRALE", Ramp::Fire);
            self.note("volkan: pecho abierto");
            self.snd(Sfx::Fuse);
        } else {
            self.float_text(c, if left == 2 { "¡UNA!" } else { "¡DOS!" }, Ramp::Gold);
        }
    }

    pub fn volkan_pulse(&mut self, v: &mut Volkan, c: Vec2, r0: f32, r1: f32) {
        if v.state != State::Fight {
            return;
        }
        let near = |p: Vec2| {
            let l = p.distance(c);
            l >= r0 && l < r1
        };
        if v.bare > 0.4 {
            if near(v.pos + v.lift(HEART)) {
                v.heart -= 16.0;
                v.hit = 0.1;
            }
            return;
        }
        for (i, (q, _)) in PLATES.into_iter().enumerate() {
            if v.plates[i] > 0.0 && near(v.pos + v.lift(q)) {
                self.chip_plate(v, i, 12.0);
            }
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_volkan(&self, v: &Volkan, mats: &Mats) {
        let b = self.bounds;
        let t = self.time;
        for j in &v.jets {
            if j.warn > 0.0 {
                // la tierra se abre antes de reventar
                let k = 1.0 - j.warn;
                let w = 4.0 + 9.0 * k;
                if (t * 13.0).fract() < 0.6 {
                    draw_rectangle(
                        (j.x - 1.0).floor(),
                        b.y * 0.26,
                        2.0,
                        b.y * 0.74,
                        alpha(pal(8), 0.22 + 0.3 * k),
                    );
                }
                disc(vec2(j.x, b.y - 2.0), w, pal(7));
                disc(vec2(j.x, b.y - 2.0), w * 0.6, pal(9));
            } else {
                let h = j.height() * b.y * 0.74;
                mats.beasts
                    .lava(vec2(j.x, b.y + 8.0), vec2(j.x, b.y - h), 13.0, true, t + j.x);
            }
        }
        for x in &v.crests {
            // la ola: lajas que se levantan una tras otra
            for k in 0..7 {
                let u = k as f32 / 6.0;
                let q = vec2(x + u * 46.0, b.y);
                let h = 44.0 * (1.0 - u).powf(0.8) * (0.85 + 0.15 * (t * 30.0 + k as f32 * 2.0).sin());
                let w = 8.0;
                let tip = q + vec2(-7.0, -h);
                draw_triangle(
                    q + vec2(-w - 1.0, 2.0),
                    q + vec2(w + 1.0, 2.0),
                    tip + vec2(0.0, -2.0),
                    pal(25),
                );
                draw_triangle(q + vec2(-w, 2.0), q + vec2(w, 2.0), tip, pal(5));
                draw_triangle(q + vec2(-w, 2.0), q + vec2(0.0, 2.0), tip, pal(3));
                if k < 3 {
                    line(q + vec2(-2.0, -2.0), q + vec2(-5.0, -h * 0.6), 1.0, pal(9));
                }
            }
        }
        // dónde va a caer cada cosa
        for m in &v.bombs {
            let k = m.t / m.len;
            if k < 0.35 {
                continue;
            }
            let u = (k - 0.35) / 0.65;
            let r = if m.rock { 20.0 } else { 25.0 };
            ring(m.to, r, alpha(pal(8), 0.35 + 0.5 * u));
            ring(m.to, r * (2.1 - 1.1 * u), alpha(pal(10), 0.25 + 0.6 * u));
            line(m.to - vec2(4.0, 0.0), m.to + vec2(4.0, 0.0), 1.0, pal(8));
            line(m.to - vec2(0.0, 4.0), m.to + vec2(0.0, 4.0), 1.0, pal(8));
        }
        self.draw_volkan_body(v, mats);
        if let Some(e) = v.stream {
            let m = v.mouth();
            if v.at < 1.45 {
                // todavía es solo el aviso
                line(m, -e, 1.0, alpha(pal(8), 0.8));
            } else {
                mats.beasts.lava(m + vec2(14.0, 0.0), e, 19.0, false, t);
            }
        }
        for m in &v.bombs {
            let q = m.at();
            let (c0, c1, c2) = if m.rock {
                (pal(5), pal(4), pal(3))
            } else {
                (pal(7), pal(9), pal(11))
            };
            let r = if m.rock { 11.0 } else { 7.5 };
            disc(q, r + 1.0, pal(25));
            disc(q, r, c0);
            disc(q - vec2(1.0, 1.0), r * 0.72, c1);
            disc(q - vec2(r * 0.28, r * 0.28), r * 0.36, c2);
        }
    }

    fn draw_volkan_body(&self, v: &Volkan, mats: &Mats) {
        self.volkan_body(v, mats, None);
    }

    /// `flip`: el ancho del mundo, si va en el espejo.
    pub(crate) fn volkan_body(&self, v: &Volkan, mats: &Mats, flip: Option<f32>) {
        self.volkan_part(v, mats, flip, Part::All);
    }

    pub(crate) fn volkan_part(&self, v: &Volkan, mats: &Mats, flip: Option<f32>, part: Part) {
        // el cuadro abarca justo lo que haga falta, y nada de afuera de la pantalla
        let (mut lo, mut hi) = (Vec2::splat(1e4), Vec2::splat(-1e4));
        let mut add = |c: Vec2, r: f32| {
            lo = lo.min(c - r);
            hi = hi.max(c + r);
        };
        let arm = |i: usize, add: &mut dyn FnMut(Vec2, f32)| {
            add(v.fists[i], 62.0);
            add(v.elbow(i), 44.0);
            add(v.lift(ARMS[i]), 58.0);
        };
        match part {
            Part::Fingers => add(v.fists[1], 58.0),
            Part::Arm => arm(0, &mut add),
            _ => {
                arm(0, &mut add);
                arm(1, &mut add);
                add(v.head, 112.0);
                add(v.lift(CRATER), 34.0);
                add(v.lift(vec2(44.0, -196.0)), 12.0);
                add(v.lift(vec2(-60.0, -112.0)), 60.0);
                lo = lo.min(vec2(-168.0, -120.0));
                hi = hi.max(vec2(336.0, 172.0));
            }
        }
        let b = self.bounds;
        // en el espejo, el mundo empieza por el otro lado, pero mide lo mismo
        let w = flip.unwrap_or(b.x);
        let lo = lo.max(vec2(-4.0, -4.0) - v.pos).floor();
        let hi = hi.min(vec2(w + 4.0, b.y + 4.0) - v.pos).ceil();
        if hi.x <= lo.x || hi.y <= lo.y {
            return;
        }
        let p = v.pose(hi - lo, -lo, part);
        match flip {
            Some(w) => mats.beasts.mirror(&mats.beasts.volkan, v.pos, &p, w),
            None => mats.beasts.draw(&mats.beasts.volkan, v.pos, &p),
        }
    }

    pub fn volkan_lights(&self, v: &Volkan, out: &mut Vec<Light>) {
        let hot = 1.0 - v.cool;
        if hot < 0.05 {
            return;
        }
        let mut add = |pos: Vec2, radius: f32, intensity: f32| {
            out.push(Light {
                pos,
                z: 20.0,
                radius,
                color: vec3(1.0, 0.48, 0.16),
                intensity,
            });
        };
        add(v.pos + v.lift(CRATER), 200.0, hot * (1.0 + v.erupt));
        if v.bare > 0.3 {
            add(v.pos + v.lift(HEART), 170.0, 1.2 * v.bare * hot);
        }
        if v.breath > 0.2 {
            add(v.mouth(), 210.0, 1.7 * v.breath);
        }
        for j in v.jets.iter().filter(|j| j.warn <= 0.0).take(3) {
            add(vec2(j.x, self.bounds.y - 60.0), 130.0, 1.2);
        }
    }

    /// Si toca al jugador, y con qué.
    pub fn volkan_touch(&self, v: &Volkan, p: Vec2) -> Option<Blow> {
        if !matches!(v.state, State::Fight | State::Waking) {
            return None;
        }
        v.bodies()
            .iter()
            .any(|(c, q)| c.distance(p) < q * 0.86 + hitbox())
            .then_some(Blow::Crash)
    }

    pub fn volkan_targets(&self, v: &Volkan, out: &mut Vec<Vec2>) {
        if v.state != State::Fight {
            return;
        }
        if v.bare > 0.4 {
            out.push(v.pos + v.lift(HEART));
            return;
        }
        for (i, (c, _)) in PLATES.into_iter().enumerate() {
            if v.plates[i] > 0.0 {
                out.push(v.pos + v.lift(c));
            }
        }
    }
}

impl Bomb {
    /// Un arco: sube mucho y cae casi derecho.
    fn at(&self) -> Vec2 {
        let k = (self.t / self.len).clamp(0.0, 1.0);
        let p = self.from.lerp(self.to, k);
        p - vec2(
            0.0,
            4.0 * k * (1.0 - k) * (190.0 + 0.3 * (self.from.x - self.to.x).abs()),
        )
    }
}

impl Jet {
    fn height(&self) -> f32 {
        ease(0.95, 0.80, self.life) * ease(0.0, 0.22, self.life)
    }
}

// ───────────────────────────── de tu lado ─────────────────────────────

/// La montaña, ahora detrás de ti: asoma por el borde y sopla.
pub struct Friend {
    v: Volkan,
    /// El chorro de lava de este cuadro, ya en el mundo.
    flow: Option<(Vec2, Vec2)>,
    /// Mira a la derecha (va en el espejo).
    right: bool,
    /// Está del lado de tu reverso: avisa más y gira más despacio.
    foe: bool,
}

/// Su cara, para las cartas: llena el recuadro.
pub fn portrait(r: Rect, t: f32, mats: &Mats) {
    let mut v = Volkan::new(vec2(480.0, 270.0), 1.0);
    v.t = t;
    v.cool = 0.0;
    v.fury = 1.0;
    v.head = HEAD;
    v.jaw = 0.55 + 0.35 * (t * 1.4).sin();
    v.breath = 0.7;
    let p = v.pose(r.size(), (r.size() * vec2(0.56, 0.52) - HEAD).floor(), Part::All);
    mats.beasts
        .mirror(&mats.beasts.volkan, r.point() + p.org, &p, r.x * 2.0 + r.w);
}

impl Friend {
    pub fn new(b: Vec2, right: bool, foe: bool) -> Friend {
        let mut v = Volkan::new(b, 1.0);
        v.state = State::Fight;
        v.cool = 0.0;
        v.fury = 1.0;
        v.bare = 1.0;
        v.head = HEAD;
        v.pos = vec2(b.x + 400.0, b.y - FEET - 8.0);
        Friend {
            v,
            flow: None,
            right,
            foe,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.v.rescale(k);
        self.flow = None;
    }
}

impl Game {
    /// Mueve a la montaña; devuelve por dónde pasa la lava.
    pub fn back_you_up(&mut self, f: &mut Friend, dt: f32, left: f32, aim: Option<Vec2>) -> Option<(Vec2, Vec2)> {
        let b = self.bounds;
        let (turn, foe) = (f.right, f.foe);
        let flip = move |p: Vec2| if turn { vec2(b.x - p.x, p.y) } else { p };
        let fire = if foe { 1.45 } else { 0.85 };
        let v = &mut f.v;
        v.t += dt;
        let mark = |at: f32| v.t >= at && v.t - dt < at;
        if mark(0.05) {
            self.snd(Sfx::Collapse);
        }
        if mark(fire) {
            self.snd(Sfx::Flood);
            self.shake = self.shake.max(14.0);
            self.push_wave(flip(v.mouth()), 3.2, 440.0);
            self.flash = self.flash.max(0.3);
        }
        self.shake = self.shake.max(3.0);
        let k = ease(0.0, 0.65, v.t) * ease(0.0, 0.55, left);
        v.pos = vec2(b.x + 400.0 - 352.0 * k, b.y - FEET - 8.0);
        let want = aim.map_or(b.y * 0.5 + b.y * 0.3 * (v.t * 1.7).sin(), |q| q.y);
        let blow = v.t > fire && left > 0.5;
        if foe {
            // te sigue, pero siempre le ganas
            let top = if blow { 66.0 } else { 150.0 };
            v.aim += (want - v.aim).clamp(-top * dt, top * dt);
        } else {
            v.aim += (want - v.aim) * (1.0 - (-4.5 * dt).exp());
        }
        let wind = ease(0.25, fire, v.t);
        // se para lo justo para soplar a esa altura
        v.stand(tilt((v.aim - v.pos.y - 24.0) * 0.6).max(0.10), 4.0, dt);
        let lift = ((v.aim - (v.pos.y + v.brow().y)) * 0.20).clamp(-30.0, 26.0);
        let kick = if blow {
            7.0 * (v.t * 38.0).sin() * 0.3 + 5.0
        } else {
            16.0 * wind
        };
        let goal = v.brow() + vec2(kick, lift);
        v.head += (goal - v.head) * (1.0 - (-8.0 * dt).exp());
        v.jaw += (if blow { 1.0 } else { 0.35 * wind } - v.jaw) * (1.0 - (-12.0 * dt).exp());
        v.breath += (if blow || wind > 0.1 { 1.0 } else { 0.0 } - v.breath) * (1.0 - (-6.0 * dt).exp());
        v.erupt = if blow { 1.0 } else { 0.0 };
        for i in 0..2 {
            let (to, hand) = v.rest_hand(i);
            v.reach(i, to, hand, 7.0, dt);
        }
        f.flow = blow.then(|| {
            let m = v.mouth();
            let d = dir_or(vec2(-30.0, v.aim) - m, Vec2::NEG_X);
            (flip(m), flip(m + d * (b.x + 120.0)))
        });
        if gen_range(0.0, 1.0) < dt * 40.0 {
            let q = flip(v.pos + vec2(gen_range(-120.0, 40.0), gen_range(-200.0, 60.0)));
            self.parts.spark(
                q,
                vec2(gen_range(-20.0, 40.0), -gen_range(20.0, 80.0)),
                1.0,
                0.6,
                Ramp::Fire,
                2,
                true,
            );
        }
        f.flow
    }

    pub fn draw_backup(&self, f: &Friend, mats: &Mats) {
        let turn = f.right.then_some(self.bounds.x);
        self.volkan_body(&f.v, mats, turn);
        if f.foe && f.flow.is_none() && f.v.t > 0.3 && f.v.t < 1.45 && (f.v.t * 13.0).fract() < 0.6 {
            // por dónde va a soplar
            let b = self.bounds;
            let flip = |p: Vec2| if f.right { vec2(b.x - p.x, p.y) } else { p };
            let m = f.v.mouth();
            let d = dir_or(vec2(-30.0, f.v.aim) - m, Vec2::NEG_X);
            let n = vec2(-d.y, d.x) * 16.0;
            for s in [-1.0, 1.0] {
                let (a, z) = (flip(m + n * s), flip(m + n * s + d * (b.x + 120.0)));
                line(a, z, 2.0, alpha(pal(8), 0.8));
            }
        }
        if let Some((a, z)) = f.flow {
            let w = 24.0 * (1.0 + 0.05 * (f.v.t * 47.0).sin());
            mats.beasts.lava(a, z, w, false, f.v.t);
        }
    }
}
