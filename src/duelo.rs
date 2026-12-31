//! Duelo de titanes: una realidad donde los monstruos se pelean entre ellos.
//!
//! La hidra sale del mar frente a una ciudad. Detrás de ti hay una isla que no era una isla: es
//! Volkán, y esta vez pelea de tu lado. Tú cortas cabezas y él las quema antes de que retoñen;
//! ella lo muerde y tú haces que lo suelte. Cuando sus dos chorros chocan, lo que decide quién
//! gana es a quién le estás pegando. Nada de lo que se avientan distingue bandos: si te
//! atraviesas, te toca.
//!
//! Volkán vive en un espejo: toda su cuenta va como cuando mira a la izquierda (`volkan.rs`) y se
//! voltea al dibujarlo y al pegar.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line, ring};
use crate::eventos::Meteor;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::Phase;
use crate::hidra::{fresh_kind, hue, Grip, Head, Neck};
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use crate::volkan::{ease, tilt, Hand, Part, State, Volkan, CRATER, FEET, NAP};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// A qué altura de la pantalla empieza el mar de adelante.
const SHORE: f32 = 0.885;
/// Cuánto tarda un muñón en retoñar aquí: con quien lo queme, hay que dar tiempo de verlo.
const REGROW: f32 = 6.5;
/// Lo que aguanta la hidra agarrada de Volkán antes de soltarlo sola.
const LATCH: f32 = 7.0;
const CROWD: usize = 6;
/// Lo que dura una cabeza, en segundos de tu propio fuego.
const LIFE: f32 = 7.0;
/// Cuándo cierra Volkán cada mano alrededor del cuello, desde que ella se le avienta.
const CATCH: f32 = 0.62;
const BOTH: f32 = 1.20;
/// Dónde la sostiene, desde su cuerpo: la mano de adelante (pegada a la cabeza) y la de atrás.
const HOLD: [Vec2; 2] = [vec2(-214.0, -46.0), vec2(-206.0, 46.0)];
/// El final: toma aire, sopla, y la suelta.
const INHALE: f32 = 1.05;
const MELT: f32 = 1.65;
const LET_GO: f32 = 2.35;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// La ciudad duerme y hay una isla en la bahía.
    Calm,
    /// Sale la hidra y se va la luz.
    Rise,
    /// Tú solo contra ella.
    Alone,
    /// La isla abre los ojos.
    Wake,
    Fight,
    /// Volkán la agarra del último cuello.
    Hold,
    /// Amanece.
    Dawn,
}

/// Lo que está haciendo Volkán.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Move {
    Rest,
    /// Quema el muñón de esta cabeza.
    Burn(u32),
    Breath,
    Throw,
    /// Zarpazo a la que lo tiene mordido o a la que se acercó de más.
    Claw(u32),
    Erupt,
    Roar,
    /// Se quedó sin aguante.
    Down,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Prey {
    You,
    Volkan,
}

struct Snake {
    id: u32,
    h: Head,
    prey: Prey,
    /// Segundos que lleva mordiendo a Volkán (0 = no lo tiene).
    latch: f32,
    /// Lo que le has pegado mientras muerde.
    torn: f32,
    /// Se queda atontada: más blanda y sin atacar.
    dizzy: f32,
}

/// Cosas de Volkán que van por el aire: peñascos y lava.
struct Rock {
    from: Vec2,
    to: Vec2,
    t: f32,
    len: f32,
    lava: bool,
}

/// Una marejada que cruza la bahía.
struct Tide {
    x: f32,
    h: f32,
}

/// Los dos chorros empujándose.
struct Clash {
    t: f32,
    /// Dónde chocan (fracción del ancho).
    x: f32,
    y: f32,
    beat: f32,
    spin: f32,
}

struct Chopper {
    pos: Vec2,
    home: Vec2,
    phase: f32,
    /// Segundos para que llegue otro (0 = está volando).
    out: f32,
}

pub struct Duel {
    t: f32,
    stage: Stage,
    st: f32,
    /// Vida de una cabeza entera.
    life: f32,
    max: f32,
    snakes: Vec<Snake>,
    ids: u32,
    next: f32,
    last: u32,
    cuts: u32,
    burnt: u32,
    told: bool,
    barrel: f32,
    pub(crate) v: Volkan,
    act: Move,
    at: f32,
    turn: u32,
    wait: f32,
    aim: Vec2,
    guts: f32,
    /// El chorro de este cuadro, ya en el mundo (y si todavía es solo el aviso).
    flow: Option<(Vec2, Vec2, bool)>,
    /// Los chorros de la hidra: (de dónde, a dónde, ancho, aviso).
    rays: Vec<(Vec2, Vec2, f32, bool)>,
    rocks: Vec<Rock>,
    tides: Vec<Tide>,
    clash: Option<Clash>,
    clashes: u32,
    choppers: Vec<Chopper>,
    // ── el lugar ──
    power: f32,
    bolt: f32,
    dawn: f32,
    storm: f32,
    wreck: f32,
    lamps: f32,
    /// Empujón de la última explosión grande.
    glare: f32,
    /// Lo que le queda a la mano con la que te está cubriendo.
    palm: f32,
    /// Segundos desde que la última cabeza ya no pudo más (0: todavía pelea).
    doom: f32,
}

/// Dónde se para cada cabeza, y de dónde sale su cuello.
const HOMES: [(Vec2, Vec2); 5] = [
    (vec2(0.970, 0.945), vec2(0.780, 0.160)),
    (vec2(0.870, 0.950), vec2(0.670, 0.280)),
    (vec2(0.785, 0.960), vec2(0.605, 0.430)),
    (vec2(0.880, 0.975), vec2(0.655, 0.580)),
    (vec2(0.975, 0.985), vec2(0.775, 0.700)),
];

impl Snake {
    fn new(id: u32, i: usize, kind: u8, gen: u8, hp: f32) -> Snake {
        let mut h = Head::new(i, kind, gen, hp);
        (h.base, h.home) = HOMES[i % 5];
        h.size = if gen == 0 { 1.42 } else { 1.05 };
        h.rise = 0.62;
        h.regrow = REGROW;
        h.st = -0.42 * i as f32;
        Snake {
            id,
            h,
            prey: Prey::You,
            latch: 0.0,
            torn: 0.0,
            dizzy: 0.0,
        }
    }

    fn free(&self) -> bool {
        self.h.state == Neck::Idle && self.dizzy <= 0.0
    }
}

impl Duel {
    fn new(b: Vec2, life: f32) -> Duel {
        let mut kinds = [0u8, 1, 2, 3, 4];
        for i in (1..5).rev() {
            kinds.swap(i, gen_range(0, i + 1));
        }
        let mut v = Volkan::new(b, 1.0);
        v.state = State::Asleep;
        v.pos = vec2(b.x + 430.0, Self::ground(b));
        Duel {
            t: 0.0,
            stage: Stage::Calm,
            st: 0.0,
            life,
            max: life * 5.0,
            snakes: (0..5)
                .map(|i| {
                    let mut s = Snake::new(i as u32 + 1, i, kinds[i], 0, life);
                    s.h.pos = s.h.base * b + vec2(0.0, 10.0);
                    s
                })
                .collect(),
            ids: 6,
            next: 1.2,
            last: 0,
            cuts: 0,
            burnt: 0,
            told: false,
            barrel: 0.0,
            v,
            act: Move::Rest,
            at: 0.0,
            turn: 0,
            wait: 1.2,
            aim: b * vec2(0.7, 0.4),
            guts: 1.0,
            flow: None,
            rays: Vec::new(),
            rocks: Vec::new(),
            tides: Vec::new(),
            clash: None,
            clashes: 0,
            choppers: (0..4)
                .map(|i| Chopper {
                    pos: b * vec2(0.30 + 0.09 * i as f32, 0.10),
                    home: vec2([0.40, 0.49, 0.55, 0.46][i], [0.13, 0.22, 0.09, 0.32][i]),
                    phase: i as f32 * 1.7,
                    out: 0.0,
                })
                .collect(),
            power: 1.0,
            bolt: 0.0,
            dawn: 0.0,
            storm: 0.25,
            wreck: 0.0,
            lamps: 0.0,
            glare: 0.0,
            palm: 0.0,
            doom: 0.0,
        }
    }

    /// La altura del centro de Volkán, con los pies metidos en el agua.
    fn ground(b: Vec2) -> f32 {
        b.y - FEET - 8.0
    }

    fn home(b: Vec2) -> Vec2 {
        vec2(b.x - (b.x * 0.095).clamp(56.0, 108.0), Self::ground(b))
    }

    pub fn rescale(&mut self, k: Vec2) {
        for s in self.snakes.iter_mut() {
            s.h.pos *= k;
            s.h.aim *= k;
        }
        for r in self.rocks.iter_mut() {
            r.from *= k;
            r.to *= k;
        }
        for q in self.tides.iter_mut() {
            q.x *= k.x;
        }
        for c in self.choppers.iter_mut() {
            c.pos *= k;
        }
        self.v.rescale(k);
        self.aim *= k;
        self.flow = None;
        self.rays.clear();
    }

    /// Para pruebas: pasa a lo que sigue.
    pub fn debug_end(&mut self) {
        match self.stage {
            Stage::Calm | Stage::Rise | Stage::Alone | Stage::Wake => self.st += 20.0,
            Stage::Fight => {
                if let Some(c) = &mut self.clash {
                    c.x = 0.9;
                } else if let Some(s) = self.snakes.iter_mut().find(|s| s.h.alive()) {
                    s.h.hp = 0.01;
                }
            }
            Stage::Hold => {
                for s in self.snakes.iter_mut() {
                    s.h.hp = 0.01;
                }
            }
            Stage::Dawn => {}
        }
    }

    /// Para pruebas: una marejada.
    pub fn debug_tide(&mut self, b: Vec2) {
        self.tides.push(Tide {
            x: b.x + 40.0,
            h: b.y * 0.34,
        });
    }

    /// Para pruebas: obliga el choque de los dos chorros.
    pub fn debug_clash(&mut self) {
        if self.stage == Stage::Fight && self.clash.is_none() {
            self.start_clash();
        }
    }

    /// Para pruebas: brinca al momento en que queda un solo cuello.
    pub fn debug_hold(&mut self) {
        self.stage = Stage::Fight;
        self.st = 20.0;
        self.snakes.truncate(1);
        self.v.cool = 0.0;
        self.v.fury = 0.3;
        self.power = 0.2;
        self.storm = 1.0;
        for s in self.snakes.iter_mut() {
            (s.h.base, s.h.home) = HOMES[2];
            s.h.state = Neck::Idle;
            s.h.st = 2.0;
            s.h.hp = 0.5 * s.h.max;
        }
    }

    fn alive(&self) -> usize {
        self.snakes.iter().filter(|s| s.h.alive()).count()
    }

    fn up(&self) -> bool {
        matches!(self.stage, Stage::Fight | Stage::Hold) && self.act != Move::Down
    }

    fn hp(&self) -> f32 {
        self.snakes
            .iter()
            .map(|s| match s.h.state {
                Neck::Stump => s.h.max * 0.35,
                Neck::Burnt => 0.0,
                _ => s.h.hp.max(0.0),
            })
            .sum::<f32>()
            / self.max
    }

    /// Lo que va arriba: vida de la hidra, qué hacer y cuánto aguanta Volkán.
    pub fn bar(&self) -> Option<(f32, String, Option<f32>)> {
        if matches!(self.stage, Stage::Calm | Stage::Dawn) {
            return None;
        }
        let ally = matches!(self.stage, Stage::Fight | Stage::Hold).then_some(self.guts.clamp(0.0, 1.0));
        let stump = self.snakes.iter().any(|s| s.h.state == Neck::Stump);
        let sub = if self.stage == Stage::Rise {
            ""
        } else if self.stage == Stage::Alone {
            "CORTA CABEZAS: AGUANTA"
        } else if self.stage == Stage::Wake {
            "¿QUÉ SE MUEVE DETRÁS DE TI?"
        } else if self.doom > 0.0 {
            "HAZTE A UN LADO"
        } else if self.stage == Stage::Hold {
            "¡LA TIENE! ¡DISPÁRALE!"
        } else if self.clash.is_some() {
            "¡A LAS CABEZAS! ASÍ EMPUJAS CON ÉL"
        } else if self.snakes.iter().any(|s| s.latch > 0.0) {
            "¡LO ESTÁ MORDIENDO! HAZ QUE LO SUELTE"
        } else if stump && self.act == Move::Down {
            "¡QUÉMALA TÚ! BARRIL O PULSO"
        } else if stump {
            "VOLKÁN LA QUEMA: HAZTE A UN LADO"
        } else if self.act == Move::Down {
            "VOLKÁN SE ESTÁ LEVANTANDO"
        } else {
            "TÚ CORTAS, ÉL QUEMA"
        };
        Some((self.hp(), sub.to_string(), ally))
    }

    /// Lo que se le cuenta al terreno.
    pub fn mood(&self, b: Vec2) -> (Vec4, Vec4) {
        let to = self
            .snakes
            .iter()
            .filter(|s| s.h.alive() && s.h.st > 0.3)
            .map(|s| s.h.pos)
            .min_by(|a, z| a.y.total_cmp(&z.y))
            .unwrap_or(b * vec2(0.7, 0.2));
        (
            vec4(self.power, self.bolt.max(self.glare * 0.8), self.dawn, self.storm),
            vec4(to.x, to.y, self.wreck, self.lamps),
        )
    }

    fn start_clash(&mut self) {
        self.clashes += 1;
        self.clash = Some(Clash {
            t: 0.0,
            x: 0.52,
            y: 0.50,
            beat: 0.7,
            spin: 0.0,
        });
        self.act = Move::Rest;
        self.at = 0.0;
        for s in self.snakes.iter_mut() {
            s.latch = 0.0;
            if s.h.alive() {
                s.h.state = Neck::Idle;
                s.h.st = 0.0;
                s.dizzy = 0.0;
            }
        }
    }
}

/// Distancia de una cabeza (con su cuello) a un chorro.
fn reach(h: &Head, chain: &[Vec3], a: Vec2, z: Vec2) -> f32 {
    chain[3..]
        .iter()
        .map(|c| seg_dist(c.truncate(), a, z) - c.z)
        .fold(seg_dist(h.pos, a, z) - 17.0 * h.size, f32::min)
}

impl Game {
    pub fn start_duel(&mut self) {
        // la vida va con lo que pegas de verdad, sin salirse de lo que aguanta todo lo demás
        let hard = self.run.toughness();
        let life = (LIFE * self.run.arms.pace()).max(9.0 * hard);
        self.rift.duel = Some(Box::new(Duel::new(self.bounds, life)));
        self.rift.cover = 1;
    }

    pub fn update_duel(&mut self, dt: f32) {
        let Some(mut d) = self.rift.duel.take() else {
            return;
        };
        self.lanes.clear();
        let done = self.run_duel(&mut d, dt);
        self.rift.duel = Some(d);
        if done {
            self.earn_ult(crate::definitivas::Ult::Lava);
            self.close_rift(true);
        }
    }

    fn run_duel(&mut self, d: &mut Duel, dt: f32) -> bool {
        let b = self.bounds;
        d.t += dt;
        d.st += dt;
        d.v.t += dt;
        d.v.hit -= dt;
        d.bolt = (d.bolt - dt * 3.2).max(0.0);
        d.glare = (d.glare - dt * 1.6).max(0.0);
        d.v.bolt = d.bolt;
        d.flow = None;
        d.rays.clear();
        if self.rift.cover == 2 {
            self.rift.cover = 0;
            self.cover_you(d);
        }
        let st = d.st;
        let mark = |x: f32| st >= x && st - dt < x;
        let to = |s: Stage, d: &mut Duel| {
            d.stage = s;
            d.st = 0.0;
        };
        if d.storm > 0.6 && gen_range(0.0, 1.0) < dt * 0.30 {
            d.bolt = 1.0;
        }
        match d.stage {
            Stage::Calm => {
                self.slide_island(d);
                if st > 2.4 {
                    to(Stage::Rise, d);
                    self.snd(Sfx::Collapse);
                    self.note("duelo: sale la hidra");
                }
            }
            Stage::Rise => {
                self.slide_island(d);
                // se va la luz por cuadras
                d.power = 1.0 - 0.80 * ease(0.2, 2.6, st);
                d.storm = 0.25 + 0.75 * ease(0.0, 2.0, st);
                d.lamps = ease(1.2, 2.4, st);
                d.wreck = 0.14 * ease(0.6, 3.0, st);
                self.shake = self.shake.max(3.0 + 3.0 * (1.0 - ease(1.0, 3.6, st)));
                if mark(0.1) {
                    self.snd(Sfx::Alarm);
                    d.bolt = 1.0;
                }
                if mark(1.0) {
                    self.announce("LA HIDRA", "SALIÓ DEL MAR Y LA CIUDAD ES SUYA", Ramp::Lime);
                    self.snd(Sfx::Warning);
                }
                if mark(3.2) {
                    self.roar_all(d);
                }
                if st > 3.9 {
                    to(Stage::Alone, d);
                    d.next = 0.3;
                    self.run.arms.mark();
                }
            }
            Stage::Alone => {
                self.slide_island(d);
                if st > 7.5 {
                    to(Stage::Wake, d);
                    self.snd(Sfx::Collapse);
                    self.note("duelo: despierta la isla");
                }
            }
            Stage::Wake => {
                if self.wake_island(d, dt) {
                    to(Stage::Fight, d);
                    d.act = Move::Rest;
                    d.at = 0.0;
                    d.wait = 0.2;
                    // lo primero que hace es soplar
                    d.turn = 1;
                    // ya se sabe cuánto pegas: que le alcance para una pelea de verdad
                    let hard = self.run.toughness();
                    let want = (LIFE * self.run.arms.rate().max(self.run.arms.pace())).max(9.0 * hard);
                    if want > d.life {
                        let k = want / d.life;
                        d.life = want;
                        d.max *= k;
                        for s in d.snakes.iter_mut() {
                            s.h.hp *= k;
                            s.h.max *= k;
                        }
                    }
                    for s in d.snakes.iter_mut().filter(|s| s.h.state == Neck::Stump) {
                        s.h.st = 0.2;
                    }
                    self.note(&format!(
                        "duelo: pelea vida {:.0} ritmo {:.0} medido {:.0}",
                        d.life,
                        self.run.arms.pace(),
                        self.run.arms.rate()
                    ));
                    self.announce("VOLKÁN", "ESTA VEZ PELEA DE TU LADO", Ramp::Fire);
                    self.run.mind.say("¿DESDE CUÁNDO TIENES AMIGOS?");
                }
            }
            Stage::Fight => {
                if d.alive() == 1 && d.clash.is_none() && !d.snakes.iter().any(|s| s.h.state == Neck::Stump) {
                    let s = d.snakes.iter().find(|s| s.h.alive());
                    if s.is_some_and(|s| s.h.hp < 0.60 * s.h.max) {
                        to(Stage::Hold, d);
                        self.seize(d);
                    }
                } else if d.alive() == 0 && d.snakes.is_empty() {
                    to(Stage::Dawn, d);
                    self.last_neck(d);
                }
            }
            Stage::Hold => {
                if d.snakes.is_empty() {
                    to(Stage::Dawn, d);
                    self.last_neck(d);
                }
            }
            Stage::Dawn => {
                if self.sunrise(d, dt) {
                    return true;
                }
            }
        }
        if d.stage != Stage::Calm {
            self.run_snakes(d, dt);
        }
        match d.stage {
            Stage::Fight => {
                if d.clash.is_some() {
                    self.run_clash(d, dt);
                } else {
                    self.run_ally(d, dt);
                }
            }
            Stage::Hold => self.hold_neck(d, dt),
            _ => {}
        }
        self.shelter(d, dt);
        self.fly_rocks(d, dt);
        self.roll_tides(d, dt);
        self.fly_choppers(d, dt);
        self.smoke_ally(d, dt);
        // lo que quema en este cuadro
        if let Some((a, z, false)) = d.flow {
            self.hazards.push(Hazard {
                a,
                b: z,
                r: if d.doom > 0.0 { 21.0 } else { 13.0 },
                trap: Trap::Lava,
                blow: Blow::Fire,
                dmg: 9.0,
            });
        }
        for (a, z, w, warn) in &d.rays {
            if !warn {
                self.hazards.push(Hazard {
                    a: *a,
                    b: *z,
                    r: w * 0.62,
                    trap: Trap::Laser,
                    blow: Blow::Beam,
                    dmg: 8.0,
                });
            }
        }
        d.v.erupt = (d.v.erupt - dt * 0.7).max(0.0);
        let _ = b;
        false
    }

    // ───────────────────────── lo que pasa una vez ─────────────────────────

    /// Te iban a tirar y alguien metió la mano. Solo lo hace una vez.
    fn cover_you(&mut self, d: &mut Duel) {
        let p = self.player;
        d.palm = 1.5;
        self.ebullets.clear();
        self.beams.clear();
        self.slowmo = self.slowmo.max(1.0);
        self.shake = self.shake.max(14.0);
        self.push_wave(p, 2.8, 400.0);
        self.ring_fx(p, 150.0, 0.7, Ramp::Fire);
        self.flash_light(p, vec3(1.0, 0.6, 0.25), 200.0, 2.2, 0.8);
        self.snd(Sfx::Slam);
        self.snd(Sfx::Collapse);
        for k in 0..70 {
            self.parts.spark(
                p + rand_dir() * gen_range(0.0, 22.0),
                rand_dir() * gen_range(40.0, 220.0),
                0.9,
                1.0,
                if k % 3 == 0 { Ramp::Fire } else { Ramp::Steel },
                2,
                false,
            );
        }
        for s in d.snakes.iter_mut().filter(|s| s.h.alive() && s.latch <= 0.0) {
            s.h.state = Neck::Idle;
            s.h.st = 0.0;
            s.dizzy = s.dizzy.max(1.2);
        }
        self.banners.clear();
        match d.stage {
            Stage::Calm | Stage::Rise | Stage::Alone | Stage::Wake => {
                self.banner("ALGO TE CUBRIÓ", "NO ESTABAS TAN SOLO", Ramp::Fire);
                if d.stage != Stage::Wake {
                    // ya no espera más: despierta
                    d.stage = Stage::Wake;
                    d.st = -1.3;
                    self.note("duelo: despierta la isla");
                }
            }
            _ => self.banner("VOLKÁN TE CUBRIÓ", "SOLO PUEDE UNA VEZ", Ramp::Fire),
        }
        self.note("duelo: te cubre");
    }

    /// Su mano va a donde estés y se queda un momento.
    fn shelter(&mut self, d: &mut Duel, dt: f32) {
        if d.palm <= 0.0 || matches!(d.stage, Stage::Hold | Stage::Dawn) {
            return;
        }
        d.palm -= dt;
        // él se dibuja en espejo: su izquierda es la derecha del mundo
        let to = vec2(self.bounds.x - self.player.x - 8.0, self.player.y + 5.0) - d.v.pos;
        let to = to * (250.0 / to.length().max(1.0)).min(1.0);
        if d.palm > 0.45 {
            // la garra se abre hacia donde estás
            let way = to - d.v.lift(crate::volkan::ARMS[0]);
            d.v.reach(0, to, Hand::Claw((-way.y).atan2(-way.x)), 30.0, dt);
        } else {
            let (goal, hand) = d.v.rest_hand(0);
            d.v.reach(0, goal, hand, 3.0, dt);
        }
    }

    /// La isla entra con el paisaje, como cualquier otra.
    fn slide_island(&mut self, d: &mut Duel) {
        let b = self.bounds;
        let k = ease(0.0, 3.6, d.t);
        d.v.pos = vec2(b.x + 430.0 + (Duel::home(b).x - b.x - 430.0) * k, Duel::ground(b));
        d.v.head = NAP;
        d.v.cool = 1.0;
    }

    fn roar_all(&mut self, d: &mut Duel) {
        self.snd(Sfx::Collapse);
        self.snd(Sfx::Slam);
        self.shake = self.shake.max(12.0);
        d.bolt = 1.0;
        let c = d.snakes.get(2).map_or(self.bounds * 0.6, |s| s.h.pos);
        self.push_wave(c, 2.6, 420.0);
        self.ring_fx(c, 300.0, 0.7, Ramp::Lime);
        for s in d.snakes.iter_mut() {
            s.h.jaw = 1.0;
            s.h.open = 1.0;
        }
    }

    fn wake_island(&mut self, d: &mut Duel, dt: f32) -> bool {
        let b = self.bounds;
        let st = d.st;
        let mark = |x: f32| st >= x && st - dt < x;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        d.v.pos = Duel::home(b);
        d.v.cool = 1.0 - ease(0.5, 2.1, st);
        d.v.fury = 0.6 * ease(0.8, 2.0, st);
        d.v.stand(0.42 * ease(1.1, 2.1, st) * (1.0 - 0.4 * ease(3.0, 3.5, st)), 10.0, dt);
        d.v.head = NAP.lerp(d.v.brow() + vec2(10.0, -10.0), ease(0.9, 2.1, st));
        for i in 0..2 {
            let (to, hand) = d.v.rest_hand(i);
            d.v.reach(i, to, hand, 8.0, dt);
        }
        self.shake = self.shake.max(2.0 + 5.0 * ease(0.0, 2.0, st));
        if st < 2.0 && gen_range(0.0, 1.0) < dt * 90.0 {
            // se le cae la selva de encima
            let q = turn(d.v.pos + vec2(gen_range(-120.0, 120.0), gen_range(-180.0, 40.0)));
            let c = if gen_range(0, 3) == 0 { Ramp::Steel } else { Ramp::Lime };
            self.parts.spark(
                q,
                vec2(gen_range(-30.0, 40.0), gen_range(10.0, 90.0)),
                1.1,
                0.8,
                c,
                2,
                false,
            );
        }
        if mark(0.7) {
            self.banners.clear();
            self.banner("ESA ISLA NO ERA UNA ISLA", "ALGO DESPERTÓ DETRÁS DE TI", Ramp::Fire);
            self.snd(Sfx::Warning);
        }
        if mark(2.2) {
            // el rugido limpia la pantalla y le echa las cabezas para atrás
            let m = turn(d.v.mouth());
            self.snd(Sfx::Nova);
            self.shake = 16.0;
            self.push_wave(m, 3.4, 460.0);
            self.ring_fx(m, 420.0, 0.8, Ramp::Fire);
            self.flash = self.flash.max(0.4);
            self.slowmo = self.slowmo.max(0.5);
            d.v.erupt = 1.0;
            d.bolt = 1.0;
            let n = self.ebullets.len().min(24);
            for e in self.ebullets.drain(..).take(n) {
                self.parts.burst(e.pos, Ramp::Fire, 2, 60.0, 0.3);
            }
            self.beams.clear();
            for s in d.snakes.iter_mut().filter(|s| s.h.alive()) {
                s.h.state = Neck::Idle;
                s.h.st = 0.0;
                s.dizzy = 1.6;
                s.h.pos.x += 34.0;
            }
        }
        d.v.jaw += (if st > 2.0 { 1.0 } else { 0.0 } - d.v.jaw) * (1.0 - (-9.0 * dt).exp());
        st > 3.5
    }

    /// Queda un solo cuello, y Volkán lo agarra.
    fn seize(&mut self, d: &mut Duel) {
        d.act = Move::Rest;
        d.at = 0.0;
        d.guts = d.guts.max(0.4);
        d.clash = None;
        d.tides.clear();
        self.ebullets.clear();
        for s in d.snakes.iter_mut().filter(|s| s.h.alive()) {
            s.latch = 0.0;
            s.dizzy = 0.0;
            s.h.state = Neck::Idle;
            s.h.st = 0.0;
            // toda la furia que le queda se le va a una sola cabeza
            s.h.max = 1.25 * d.life;
            s.h.hp = s.h.max;
            s.h.gen = 0;
        }
        d.doom = 0.0;
        self.snd(Sfx::Dive);
        self.slowmo = self.slowmo.max(0.35);
        self.note("duelo: se le avienta");
    }

    fn last_neck(&mut self, d: &mut Duel) {
        let b = self.bounds;
        let c = b * vec2(0.62, 0.55);
        self.ebullets.clear();
        self.beams.clear();
        d.tides.clear();
        d.rocks.clear();
        d.clash = None;
        d.act = Move::Rest;
        d.at = 0.0;
        self.flash = self.flash.max(0.85);
        self.shake = 20.0;
        self.slowmo = self.slowmo.max(1.5);
        self.push_wave(c, 4.2, 480.0);
        self.fx.boss_down(c);
        self.snd(Sfx::Nova);
        d.glare = 1.0;
        self.add_score(9000 * (self.run.lap as u64 + 1), c, true);
        self.log(crate::retrato::Mark::Boss);
        self.note("duelo: cae la hidra");
    }

    /// Se acaba la noche, vuelve la luz y la montaña se vuelve a dormir.
    fn sunrise(&mut self, d: &mut Duel, dt: f32) -> bool {
        let b = self.bounds;
        let st = d.st;
        let mark = |x: f32| st >= x && st - dt < x;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        d.dawn = ease(0.8, 4.6, st);
        d.storm = 1.0 - ease(0.2, 2.2, st);
        d.lamps = 1.0 - ease(0.0, 1.2, st);
        d.power = 0.20 + 0.80 * ease(2.2, 5.0, st);
        d.v.pos += (Duel::home(b) - d.v.pos) * (1.0 - (-2.0 * dt).exp());
        d.v.lunge = 0.0;
        d.v.stand(if st < 3.2 { 0.40 } else { 0.0 }, if st < 3.2 { 3.0 } else { 2.0 }, dt);
        d.v.fury *= 1.0 - (0.9 * dt).min(1.0);
        d.v.breath = 0.0;
        if st < 1.6 && gen_range(0.0, 1.0) < dt * 16.0 {
            let q = b * vec2(gen_range(0.58, 0.98), gen_range(0.45, 0.95));
            let ramp = if gen_range(0, 2) == 0 { Ramp::Cyan } else { Ramp::Fire };
            self.boom(q, gen_range(5.0, 10.0), ramp);
        }
        // un último rugido al cielo, y a dormir
        let (goal, jaw) = if st < 3.4 {
            (d.v.brow() + vec2(20.0, -26.0), if st > 1.7 { 1.0 } else { 0.1 })
        } else {
            (NAP, 0.0)
        };
        d.v.head += (goal - d.v.head) * (1.0 - (-if st < 3.4 { 4.0 } else { 1.3 } * dt).exp());
        d.v.jaw += (jaw - d.v.jaw) * (1.0 - (-7.0 * dt).exp());
        for i in 0..2 {
            let (to, hand) = d.v.rest_hand(i);
            d.v.reach(i, to, hand, 4.0, dt);
        }
        if mark(1.8) {
            let m = turn(d.v.mouth());
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Flood);
            self.shake = 12.0;
            self.push_wave(m, 2.4, 420.0);
            self.ring_fx(m, 380.0, 0.9, Ramp::Gold);
            d.v.erupt = 1.0;
        }
        if mark(2.6) {
            self.banner("AMANECIÓ", "LA CIUDAD SIGUE AHÍ, GRACIAS A LOS DOS", Ramp::Gold);
            self.snd(Sfx::Victory);
            for k in 0..3 {
                self.spawn_gems(b * vec2(0.42 + 0.10 * k as f32, 0.30), 18);
            }
        }
        d.v.cool = ease(4.0, 6.4, st);
        // con el sol se le cierran las grietas; los boquetes quedan de lagunas
        let heal = 1.0 - (-0.9 * dt).exp();
        for q in d.v.plates.iter_mut().filter(|q| **q > 0.0) {
            *q += (0.9 * d.v.plate - *q).max(0.0) * heal;
        }
        if st > 4.2 && st < 6.6 && gen_range(0.0, 1.0) < dt * 40.0 {
            let q = turn(d.v.pos + vec2(gen_range(-120.0, 120.0), gen_range(-190.0, 40.0)));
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
        if mark(5.6) {
            self.banner("Y TIENE UNA ISLA NUEVA", "DUERME, VOLKÁN", Ramp::Lime);
        }
        st > 8.0
    }

    // ───────────────────────── la hidra ─────────────────────────

    fn run_snakes(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let t = d.t;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        let chest = turn(d.v.pos + d.v.lift(vec2(-96.0, -8.0)));
        let brow = turn(d.v.pos + d.v.head + vec2(-10.0, 0.0));
        let up = d.up();
        let rage = 1.0 + 0.10 * d.cuts.min(6) as f32;
        let fight = matches!(d.stage, Stage::Alone | Stage::Fight) && d.clash.is_none();

        // ── de quién es el turno ──
        if fight {
            d.next -= dt * rage;
            if d.next <= 0.0 {
                let free: Vec<usize> = (0..d.snakes.len()).filter(|&i| d.snakes[i].free()).collect();
                let pool: Vec<usize> = free.iter().copied().filter(|&i| d.snakes[i].id != d.last).collect();
                let pool = if pool.is_empty() { free } else { pool };
                if !pool.is_empty() {
                    let fav = match self.run.weak.worst() {
                        Some(Blow::Beam | Blow::Bolt | Blow::Fire) => 1,
                        Some(Blow::Crash | Blow::Swarm) => 2,
                        Some(Blow::Wall | Blow::Rock | Blow::Mine) => 4,
                        Some(Blow::Read) => 0,
                        _ => 9,
                    };
                    let i = pool
                        .iter()
                        .copied()
                        .find(|&i| d.snakes[i].h.kind == fav && gen_range(0, 3) == 0)
                        .unwrap_or(pool[gen_range(0, pool.len())]);
                    let taken = d.snakes.iter().any(|s| s.latch > 0.0);
                    let s = &mut d.snakes[i];
                    s.h.state = Neck::Attack;
                    s.h.st = 0.0;
                    s.h.aim = player;
                    s.prey = match s.h.kind {
                        1 if up && gen_range(0, 100) < 40 => Prey::Volkan,
                        2 if up && !taken && gen_range(0, 100) < 72 => Prey::Volkan,
                        _ => Prey::You,
                    };
                    d.last = s.id;
                    self.snd(if s.h.kind == 1 { Sfx::LanceWarn } else { Sfx::Charge });
                }
                d.next = gen_range(1.25, 1.85) * if d.alive() <= 2 { 0.75 } else { 1.0 };
            }
        }
        // si nadie quema los muñones, el mar trae con qué
        let stump = d.snakes.iter().find(|s| s.h.state == Neck::Stump).map(|s| s.h.pos.y);
        d.barrel -= dt;
        if !up && fight && stump.is_some() && d.barrel <= 0.0 && self.x.tanks.len() < 2 {
            d.barrel = 3.2;
            let y = stump.unwrap_or(b.y * 0.4);
            self.drop_tank(vec2(b.x + 10.0, y.clamp(24.0, b.y * 0.8)));
        }

        let choir = d.clash.as_ref().map(|c| (c.t, vec2(c.x * b.x, c.y * b.y)));
        let n_alive = d.alive().max(1);
        let mut nth = 0;
        let mut rank = 0;
        let hunt = if d.stage != Stage::Fight || d.clash.is_some() {
            0.0
        } else if n_alive <= 2 {
            0.85
        } else {
            0.55 * ease(38.0, 62.0, d.st)
        };
        let mut grown = Vec::new();
        let mut bites = Vec::new();
        for i in 0..d.snakes.len() {
            let s = &mut d.snakes[i];
            s.h.st += dt;
            s.h.hit -= dt;
            s.dizzy = (s.dizzy - dt).max(0.0);
            let n = &mut s.h;
            let st = n.st;
            let mark = |x: f32| st >= x && st - dt < x;
            let mut goal = n.home * b + vec2(8.0 * (t * 1.05 + n.phase).sin(), 10.0 * (t * 0.8 + n.phase * 1.7).cos());
            if hunt > 0.0 && n.alive() {
                // si se alarga, o si quedan pocas, te buscan a tu altura en vez de esperarte abajo
                let row = (rank as f32 - (n_alive as f32 - 1.0) * 0.5) * 46.0;
                let y = (player.y + row).clamp(30.0, b.y * 0.74);
                goal.y += (y - goal.y) * hunt;
                rank += 1;
            }
            let (mut jaw, mut open, mut glow) = (0.10 + 0.08 * (t * 1.7 + n.phase).sin(), 0.14, 0.0f32);
            let mut quick = 2.3;
            let mut look = player;
            match n.state {
                Neck::Rise => {
                    if st <= 0.0 {
                        n.pos = n.base * b + vec2(0.0, 10.0);
                        continue;
                    }
                    if mark(0.02) {
                        let q = vec2(n.base.x * b.x, b.y * SHORE);
                        self.snd(Sfx::Whoosh);
                        self.shake = self.shake.max(7.0);
                        self.parts.burst(q, Ramp::Cyan, 46, 190.0, 0.9);
                        self.push_wave(q, 1.6, 280.0);
                        for _ in 0..26 {
                            self.parts.spark(
                                q + vec2(gen_range(-26.0, 26.0), 0.0),
                                vec2(gen_range(-50.0, 50.0), -gen_range(60.0, 230.0)),
                                1.1,
                                0.9,
                                Ramp::Cyan,
                                2,
                                false,
                            );
                        }
                    }
                    quick = 2.2;
                    open = 1.0;
                    jaw = 0.9;
                    if st > 1.9 {
                        n.state = Neck::Idle;
                        n.st = 0.0;
                    }
                }
                Neck::Idle => {
                    if let Some((ct, c)) = choir {
                        // todas a una: se juntan alrededor del chorro y soplan al mismo punto
                        let k = nth as f32 - (n_alive as f32 - 1.0) * 0.5;
                        nth += 1;
                        goal = vec2(b.x * (0.735 + 0.012 * k.abs()), c.y + k * 50.0)
                            + vec2(4.0 * (t * 23.0 + n.phase).sin(), 3.0 * (t * 19.0 + n.phase).cos());
                        quick = 4.0;
                        look = c;
                        open = 1.0;
                        glow = ease(0.2, 1.4, ct);
                        jaw = 0.4 + 0.6 * glow;
                        if n.size > 1.2 {
                            // para caber todas, se encogen de hombros
                            goal.x += 6.0 * (nth % 2) as f32;
                        }
                        let m = n.mouth();
                        if ct > 1.5 {
                            d.rays.push((m, c, 8.0, false));
                        } else if ct > 0.5 && (ct * 14.0).fract() < 0.55 {
                            d.rays.push((m, c, 2.0, true));
                        }
                    } else if d.stage == Stage::Hold {
                        n.size += (1.5 - n.size) * (1.0 - (-3.0 * dt).exp());
                        open = 1.0;
                        look = brow;
                        let face = turn(d.v.mouth());
                        match n.grip {
                            // se le avienta a la cara
                            None => {
                                goal = face + vec2(66.0, -6.0);
                                quick = 3.0 + 7.0 * ease(0.15, CATCH, d.st);
                                jaw = 1.0;
                                glow = 0.3;
                            }
                            // ya no puede más: la tiene enfrente
                            Some(_) if d.doom > 0.0 => {
                                let hot = ease(INHALE, INHALE + 0.3, d.doom);
                                goal = face + vec2(62.0, -2.0) + rand_dir() * 5.0 * hot;
                                quick = 7.0;
                                jaw = 0.22 + 0.7 * hot;
                                open = 0.3 + 0.7 * hot;
                                glow = hot;
                                if hot > 0.0 {
                                    n.hit = 0.03;
                                }
                            }
                            // se retuerce, le tira mordidas y escupe a donde caiga
                            Some(g) => {
                                let whip = vec2(
                                    26.0 * (t * 3.3).sin() + 9.0 * (t * 8.1).sin(),
                                    13.0 * (t * 4.7).cos() - 5.0 * (t * 9.3).sin(),
                                );
                                goal = g.high + vec2(38.0, -72.0) + whip;
                                quick = 8.0;
                                jaw = 0.45 + 0.45 * (t * 7.0).sin().abs();
                                glow = 0.4 + 0.4 * (t * 6.0).sin();
                                let bite = (d.st * 0.42).fract();
                                if d.st > BOTH + 0.5 && bite < 0.16 {
                                    goal = face + vec2(50.0, -4.0);
                                    quick = 15.0;
                                    jaw = if bite < 0.09 { 1.0 } else { 0.0 };
                                }
                                let gap = 0.24;
                                if d.st > BOTH + 0.4 && (st / gap).floor() != ((st - dt) / gap).floor() {
                                    let a = t * 4.4;
                                    let m = n.mouth();
                                    for k in 0..2 {
                                        self.enemy_shot(
                                            m,
                                            Vec2::from_angle(a + k as f32 * PI) * 88.0 * bs,
                                            ShotKind::Orb,
                                        );
                                    }
                                }
                            }
                        }
                    } else if s.dizzy > 0.0 {
                        goal += vec2(26.0, 14.0 * (t * 6.0).sin());
                        jaw = 0.5;
                        look = n.pos + vec2(-60.0, 40.0 * (t * 5.0).sin());
                    }
                }
                Neck::Attack => {
                    let wind = [0.60, 1.00, 0.95, 0.75, 1.05][n.kind as usize % 5];
                    open = 1.0;
                    glow = ease(0.0, wind, st);
                    jaw = 0.35 + 0.65 * glow;
                    let m = n.mouth();
                    let gen = if n.gen == 0 { 1.0 } else { 0.7 };
                    match n.kind {
                        // agujas que serpentean
                        0 => {
                            let gap = 0.12 / gen;
                            if st > wind && st < wind + 1.2 && (st / gap).floor() != ((st - dt) / gap).floor() {
                                let a = (player - m).to_angle() + 0.28 * ((st - wind) * 6.0).sin();
                                for k in [-0.07f32, 0.07] {
                                    self.enemy_shot(m, Vec2::from_angle(a + k) * 126.0 * bs, ShotKind::Needle);
                                }
                                self.snd(Sfx::Graze);
                            }
                            if st > wind + 1.6 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // agua hirviendo, de lado a lado
                        1 => {
                            let at_him = s.prey == Prey::Volkan && up;
                            if st < wind * 0.6 {
                                n.aim = if at_him { brow } else { player };
                            }
                            look = n.aim;
                            let k = ((st - wind) / 1.4).clamp(0.0, 1.0);
                            let way = dir_or(n.aim - m, Vec2::NEG_X);
                            let side = if n.aim.y > n.pos.y { -1.0 } else { 1.0 };
                            let a = way.to_angle() + if at_him { 0.0 } else { side * (0.26 - 0.52 * k) };
                            let far = if at_him { n.aim.distance(m) } else { 1100.0 };
                            let end = m + Vec2::from_angle(a) * far;
                            if st < wind {
                                if (st * 14.0).fract() < 0.6 {
                                    d.rays.push((m, end, 2.0, true));
                                }
                            } else if st < wind + 1.4 {
                                if mark(wind + 0.001) {
                                    self.snd(Sfx::LanceFire);
                                }
                                self.shake = self.shake.max(3.0);
                                d.rays.push((m, end, 9.0 * gen, false));
                                if at_him {
                                    bites.push(0.050 * dt / 1.4 * 2.0);
                                    if gen_range(0.0, 1.0) < dt * 50.0 {
                                        self.parts.burst(n.aim, Ramp::Cyan, 3, 130.0, 0.4);
                                    }
                                }
                            }
                            if st > wind + 1.8 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // mordida: a ti, o al pecho de Volkán
                        2 if s.prey == Prey::Volkan && (up || s.latch > 0.0) => {
                            look = chest;
                            if st < wind {
                                goal = n.home * b + vec2(34.0, 0.0);
                                quick = 5.0;
                                self.lanes.push((chest.y, 38.0));
                            } else {
                                goal = chest
                                    + vec2(34.0 * n.size, -6.0 * n.size)
                                    + vec2(3.0 * (t * 31.0).sin(), 4.0 * (t * 27.0).sin());
                                quick = 8.0;
                                let on = n.mouth().distance(chest) < 26.0;
                                jaw = if on { 0.12 } else { 1.0 };
                                if on {
                                    if s.latch <= 0.0 {
                                        self.snd(Sfx::Slam);
                                        self.shake = self.shake.max(9.0);
                                        self.push_wave(chest, 1.8, 300.0);
                                        self.float_text(chest + vec2(0.0, -30.0), "¡LO MORDIÓ!", Ramp::Red);
                                        s.torn = 0.0;
                                        self.note("duelo: muerde a volkán");
                                    }
                                    s.latch += dt;
                                    bites.push(0.055 * dt);
                                    if gen_range(0.0, 1.0) < dt * 22.0 {
                                        self.parts.burst(chest, Ramp::Fire, 3, 110.0, 0.45);
                                    }
                                }
                                if s.latch > LATCH || !up {
                                    s.latch = 0.0;
                                    s.dizzy = 0.6;
                                    n.state = Neck::Idle;
                                    n.st = 0.0;
                                }
                            }
                        }
                        2 => {
                            if st < wind {
                                if st < wind * 0.55 {
                                    n.aim = player;
                                }
                                goal = vec2(n.home.x * b.x + 40.0, n.aim.y);
                                quick = 5.0;
                                self.lanes.push((n.aim.y, 46.0 * gen));
                            } else if st < wind + 0.55 {
                                goal = vec2(b.x * 0.14 + 30.0, n.aim.y);
                                quick = 8.0;
                                jaw = if st < wind + 0.36 { 1.0 } else { 0.0 };
                                if mark(wind + 0.36) {
                                    self.snd(Sfx::Slam);
                                    self.shake = self.shake.max(6.0);
                                    self.push_wave(m, 1.3, 260.0);
                                }
                            } else {
                                quick = 1.8;
                                jaw = 0.2;
                                open = 0.3;
                                glow = 0.0;
                                if st > wind + 1.9 {
                                    n.state = Neck::Idle;
                                    n.st = 0.0;
                                }
                            }
                        }
                        // anillos de burbujas, con salida
                        3 => {
                            for k in 0..2 {
                                if mark(wind + 0.50 * k as f32) {
                                    let gap = (player - m).to_angle() + [0.5, -0.5][k];
                                    let count = if n.gen == 0 { 17 } else { 11 };
                                    for i in 0..count {
                                        let a = i as f32 * TAU / count as f32 + 0.2 * k as f32;
                                        let off = (a - gap + PI).rem_euclid(TAU) - PI;
                                        if off.abs() > 0.32 {
                                            self.enemy_shot(m, Vec2::from_angle(a) * 60.0 * bs, ShotKind::Orb);
                                        }
                                    }
                                    self.ring_fx(m, 130.0, 0.5, Ramp::Magenta);
                                    self.snd(Sfx::Split);
                                }
                            }
                            if st > wind + 1.5 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                        // llama al mar: una marejada cruza la bahía
                        _ => {
                            goal.y -= 34.0 * glow;
                            let h = b.y * if n.gen == 0 { 0.34 } else { 0.24 };
                            if st < wind {
                                self.lanes.push((b.y - h * 0.5, h));
                            }
                            if mark(wind) {
                                self.snd(Sfx::Collapse);
                                self.snd(Sfx::Whoosh);
                                self.shake = self.shake.max(7.0);
                                self.ring_fx(m, 240.0, 0.6, Ramp::Cyan);
                                if d.tides.len() < 2 {
                                    d.tides.push(Tide { x: b.x + 40.0, h });
                                }
                            }
                            if st > wind + 1.5 {
                                n.state = Neck::Idle;
                                n.st = 0.0;
                            }
                        }
                    }
                }
                Neck::Stump => {
                    let back = (n.home * b).lerp(n.base * b, 0.30);
                    goal = back + vec2((t * 9.0 + n.phase).sin() * 5.0, (t * 11.0).cos() * 6.0);
                    quick = 2.6;
                    if gen_range(0.0, 1.0) < dt * 18.0 {
                        self.parts.spark(
                            n.pos,
                            vec2(gen_range(-60.0, 0.0), gen_range(-30.0, 40.0)),
                            0.7,
                            1.4,
                            Ramp::Magenta,
                            2,
                            true,
                        );
                    }
                    if st > REGROW && d.stage == Stage::Fight && d.clash.is_none() {
                        grown.push(i);
                    }
                }
                Neck::Burnt => {
                    goal = n.base * b + vec2(0.0, 40.0);
                    quick = 0.8 + 0.9 * st;
                    if let Some(g) = n.grip.filter(|_| d.doom < LET_GO) {
                        // lo que queda de ella, todavía en su mano
                        goal = g.high + vec2(14.0, -36.0);
                        quick = 9.0;
                        n.st = 0.0;
                    } else if mark(0.80) {
                        let q = vec2(n.base.x * b.x - 40.0, b.y * SHORE);
                        self.snd(Sfx::Whoosh);
                        self.shake = self.shake.max(6.0);
                        for _ in 0..40 {
                            self.parts.spark(
                                q + vec2(gen_range(-46.0, 46.0), 0.0),
                                vec2(gen_range(-70.0, 70.0), -gen_range(50.0, 240.0)),
                                1.1,
                                0.9,
                                Ramp::Cyan,
                                2,
                                false,
                            );
                        }
                    }
                    if gen_range(0.0, 1.0) < dt * 30.0 {
                        let c = if gen_range(0, 3) == 0 { Ramp::Fire } else { Ramp::Steel };
                        self.parts.spark(
                            n.pos,
                            vec2(gen_range(-14.0, 14.0), -gen_range(16.0, 60.0)),
                            1.0,
                            1.0,
                            c,
                            2,
                            false,
                        );
                    }
                }
            }
            let n = &mut s.h;
            let face = if n.alive() {
                let v = n.pos - look;
                v.y.atan2(v.x.abs().max(30.0)).clamp(-0.8, 0.8)
            } else {
                0.2 * (t * 3.0).sin()
            };
            n.pos += (goal - n.pos) * (1.0 - (-quick * dt).exp());
            n.ang += (face - n.ang) * (1.0 - (-5.0 * dt).exp());
            n.jaw += (jaw - n.jaw) * (1.0 - (-13.0 * dt).exp());
            n.open += (open - n.open) * (1.0 - (-7.0 * dt).exp());
            n.glow += (glow - n.glow) * (1.0 - (-10.0 * dt).exp());
        }
        let pain: f32 = bites.iter().sum();
        if pain > 0.0 {
            self.wound_ally(d, pain);
        }
        for i in grown.into_iter().rev() {
            self.regrow(d, i);
        }
        let was = d.snakes.len();
        d.snakes.retain(|s| !(s.h.state == Neck::Burnt && s.h.st > 2.0));
        if d.snakes.len() < was {
            self.snd(Sfx::Whoosh);
        }
    }

    fn regrow(&mut self, d: &mut Duel, i: usize) {
        let old = d.snakes.remove(i);
        let room = CROWD.saturating_sub(d.snakes.len()).clamp(1, 2);
        let c = old.h.pos;
        self.boom(c, 8.0, Ramp::Magenta);
        self.push_wave(c, 1.8, 300.0);
        self.snd(Sfx::Split);
        for k in 0..room {
            let side = if room == 1 { 0.0 } else { k as f32 * 2.0 - 1.0 };
            d.ids += 1;
            let have: Vec<u8> = d.snakes.iter().filter(|s| s.h.alive()).map(|s| s.h.kind).collect();
            let mut s = Snake::new(d.ids, 0, fresh_kind(&have), old.h.gen + 1, d.life * 0.42);
            s.h.base = old.h.base + vec2(0.024 * side, 0.01 * side);
            s.h.home = (old.h.home + vec2(0.03, 0.085 * side)).clamp(vec2(0.56, 0.12), vec2(0.82, 0.80));
            s.h.pos = c + vec2(0.0, 6.0 * side);
            s.h.state = Neck::Idle;
            s.h.st = 0.7;
            d.snakes.push(s);
        }
        self.banner(
            if room == 2 {
                "¡LE SALIERON DOS!"
            } else {
                "¡LE VOLVIÓ A SALIR!"
            },
            "HAY QUE QUEMARLA A TIEMPO",
            Ramp::Lime,
        );
    }

    /// El daño de Volkán la deja a punto: rematarla te toca a ti. Si la pelea se alarga
    /// demasiado, termina él.
    fn scald(&mut self, d: &mut Duel, a: Vec2, z: Vec2, r: f32, dmg: f32) {
        let b = self.bounds;
        for i in 0..d.snakes.len() {
            let tired = d.stage == Stage::Fight && d.st > 70.0 && d.clashes > 0 && d.alive() > 1;
            let n = &d.snakes[i].h;
            if matches!(n.state, Neck::Burnt) || (n.state == Neck::Rise && n.st < 0.7) {
                continue;
            }
            let chain = n.chain(b, d.t);
            if reach(n, &chain, a, z) > r {
                continue;
            }
            if n.state == Neck::Stump {
                if n.st > 0.35 {
                    self.burn_snake(d, i);
                }
                continue;
            }
            let n = &mut d.snakes[i].h;
            n.hp = (n.hp - dmg).max(n.max * if tired { 0.0 } else { 0.07 }).min(n.hp);
            n.hit = 0.05;
            if n.hp <= 0.0 {
                self.cut_snake(d, i);
            }
        }
    }

    /// Ya no puede más: lo que sigue es cosa de Volkán.
    fn doom_snake(&mut self, d: &mut Duel, i: usize) {
        if d.doom > 0.0 {
            return;
        }
        d.doom = 0.001;
        d.cuts += 1;
        let n = &mut d.snakes[i].h;
        n.hp = 0.0;
        n.state = Neck::Idle;
        let c = n.pos;
        d.aim = c;
        for e in self.ebullets.drain(..) {
            self.parts.burst(e.pos, Ramp::Lime, 2, 60.0, 0.3);
        }
        self.boom(c, 9.0, Ramp::Lime);
        self.push_wave(c, 2.0, 340.0);
        self.shake = self.shake.max(10.0);
        self.slowmo = self.slowmo.max(0.5);
        self.spawn_gems(c, 13);
        self.add_score(2200, c, true);
        self.run.modules += 1;
        self.snd(Sfx::Dive);
        self.banners.clear();
        self.banner("YA NO PUEDE MÁS", "HAZTE A UN LADO: LE TOCA A ÉL", Ramp::Fire);
        self.note("duelo: ya no puede más");
    }

    fn cut_snake(&mut self, d: &mut Duel, i: usize) {
        if d.stage == Stage::Hold {
            self.doom_snake(d, i);
            return;
        }
        let s = &mut d.snakes[i];
        s.latch = 0.0;
        let n = &mut s.h;
        let c = n.pos;
        let small = n.gen > 0;
        n.state = if small { Neck::Burnt } else { Neck::Stump };
        n.st = 0.0;
        n.hp = 0.0;
        n.glow = 0.0;
        d.cuts += 1;
        self.boom(c, 10.0, Ramp::Magenta);
        self.parts.burst(c, Ramp::Magenta, 40, 170.0, 0.8);
        self.push_wave(c, 2.0, 340.0);
        self.shake = self.shake.max(9.0);
        self.slowmo = self.slowmo.max(0.25);
        self.spawn_gems(c, if small { 7 } else { 13 });
        self.add_score(if small { 900 } else { 2200 }, c, true);
        self.run.modules += 1;
        self.note("duelo: corta una cabeza");
        if small {
            d.burnt += 1;
        } else if !d.told {
            d.told = true;
            self.banner(
                "CORTASTE UNA CABEZA",
                if d.up() {
                    "VOLKÁN LA VA A QUEMAR: HAZTE A UN LADO"
                } else {
                    "QUÉMALA O SALDRÁN DOS: BARRIL O PULSO"
                },
                Ramp::Gold,
            );
        }
    }

    fn burn_snake(&mut self, d: &mut Duel, i: usize) {
        let n = &mut d.snakes[i].h;
        n.state = Neck::Burnt;
        n.st = 0.0;
        n.hp = 0.0;
        let c = n.pos;
        d.burnt += 1;
        self.boom(c, 10.0, Ramp::Fire);
        self.parts.burst(c, Ramp::Fire, 40, 150.0, 0.9);
        self.push_wave(c, 1.8, 320.0);
        self.float_text(c, "¡QUEMADA!", Ramp::Gold);
        self.add_score(1500, c, true);
        self.snd(Sfx::Fuse);
        if d.burnt == 2 {
            self.drop_cycle(c.min(self.bounds * vec2(0.6, 0.9)));
        }
        if d.burnt == 4 && self.hull < self.hull_max {
            self.drop_pickup(c.min(self.bounds * vec2(0.6, 0.9)), crate::mejoras::Boost::Repair);
        }
        self.note("duelo: quema una cabeza");
    }

    // ───────────────────────── Volkán ─────────────────────────

    /// A quién le conviene pegarle: a la que lo muerde, o a la más entera.
    fn pick_target(&self, d: &Duel) -> Vec2 {
        d.snakes
            .iter()
            .filter(|s| s.h.alive() && s.h.st > 0.2)
            .max_by(|a, z| a.h.hp.total_cmp(&z.h.hp))
            .map_or(self.bounds * vec2(0.7, 0.4), |s| s.h.pos)
    }

    fn wound_ally(&mut self, d: &mut Duel, k: f32) {
        if !d.up() {
            return;
        }
        let was = d.guts;
        d.guts -= k;
        if gen_range(0, 9) == 0 {
            d.v.hit = 0.04;
        }
        // se le quiebran las placas conforme pierde aguante
        for (i, x) in [0.70, 0.40, 0.02].into_iter().enumerate() {
            if was > x && d.guts <= x {
                d.v.plates[i] = 0.0;
                let p = d.v.pos + d.v.lift(crate::volkan::PLATES[i].0);
                let q = vec2(self.bounds.x - p.x, p.y);
                self.boom(q, 9.0, Ramp::Cyan);
                self.snd(Sfx::ShieldBreak);
            } else if d.guts > x {
                d.v.plates[i] = d.v.plate * ((d.guts - x) / 0.30).clamp(0.15, 1.0);
            }
        }
        if d.guts <= 0.0 && d.stage == Stage::Fight {
            d.guts = 0.0;
            d.act = Move::Down;
            d.at = 0.0;
            for s in d.snakes.iter_mut().filter(|s| s.latch > 0.0) {
                s.latch = 0.0;
                s.h.state = Neck::Idle;
                s.h.st = 0.0;
            }
            self.banner("VOLKÁN CAYÓ", "AGUANTA TÚ HASTA QUE SE LEVANTE", Ramp::Red);
            self.shake = self.shake.max(14.0);
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Slam);
            self.note("duelo: cae volkán");
        }
    }

    fn run_ally(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        d.at += dt;
        let at = d.at;
        let mark = |x: f32| at >= x && at - dt < x;
        let vt = d.v.t;
        let brow = d.v.brow();
        let mut goal = brow + vec2(7.0 * (vt * 0.9).sin(), 9.0 * (vt * 0.7).cos());
        let (mut jaw, mut breath, mut tail, mut lunge) = (0.08 + 0.05 * (vt * 1.7).sin(), 0.0, 0.0, 0.0);
        let (mut quick, mut fury, mut cool) = (2.6, 0.18, 0.0);
        // de pie, con las garras listas: así pelea aquí
        let (mut rear, mut heave) = (0.27 + 0.02 * (vt * 0.8).sin(), 3.0);
        let mut near = d.v.rest_hand(0);
        let mut grip = 6.0;
        let end = |d: &mut Duel, wait: f32| {
            d.act = Move::Rest;
            d.at = 0.0;
            d.wait = wait;
        };
        let latched = d.snakes.iter().find(|s| s.latch > 0.0).map(|s| (s.id, s.latch));
        if latched.is_some() {
            // le duele: se sacude
            goal += vec2(10.0 * (vt * 23.0).sin(), -12.0 + 8.0 * (vt * 19.0).cos());
            rear += 0.07 + 0.02 * (vt * 9.0).sin();
            jaw = 0.8;
        }
        match d.act {
            Move::Rest => {
                d.guts = (d.guts + 0.006 * dt).min(1.0);
                // un muñón no espera
                let stump = d
                    .snakes
                    .iter()
                    .filter(|s| s.h.state == Neck::Stump && s.h.st > 0.15)
                    .max_by(|a, z| a.h.st.total_cmp(&z.h.st))
                    .map(|s| s.id);
                if let Some(id) = stump {
                    d.act = Move::Burn(id);
                    d.at = 0.0;
                    self.snd(Sfx::Dive);
                } else if at > d.wait {
                    d.turn += 1;
                    d.at = 0.0;
                    // los dos chorros se encuentran a la mitad de la pelea, y otra vez cerca del final
                    let due = match d.clashes {
                        0 => d.st > 14.0 || d.st > 6.0 && d.alive() <= 3,
                        1 => d.st > 48.0,
                        _ => false,
                    };
                    if due && d.alive() >= 2 && latched.is_none() {
                        d.start_clash();
                        self.snd(Sfx::Alarm);
                        self.banners.clear();
                        self.banner(
                            "CHOQUE DE TITANES",
                            "DISPARA A LAS CABEZAS: ASÍ EMPUJAS CON ÉL",
                            Ramp::Gold,
                        );
                        self.note("duelo: choque");
                        return;
                    }
                    d.aim = self.pick_target(d);
                    d.act = match latched {
                        Some((id, l)) if l > 2.4 => Move::Claw(id),
                        Some(_) => Move::Rest,
                        None => match d.turn % 5 {
                            1 => Move::Throw,
                            2 => Move::Breath,
                            3 => Move::Erupt,
                            4 => Move::Roar,
                            _ => Move::Breath,
                        },
                    };
                    match d.act {
                        Move::Breath => self.snd(Sfx::Dive),
                        Move::Erupt => self.snd(Sfx::Alarm),
                        Move::Roar => self.snd(Sfx::Collapse),
                        Move::Claw(_) => self.snd(Sfx::Charge),
                        _ => {}
                    }
                }
            }
            Move::Burn(_) | Move::Breath => {
                if let Move::Burn(id) = d.act {
                    match d.snakes.iter().find(|s| s.id == id && s.h.state == Neck::Stump) {
                        Some(s) => d.aim = s.h.pos,
                        // ya la quemó, o alguien se le adelantó
                        None if at < 0.9 => {
                            end(d, 0.5);
                            return;
                        }
                        None => {}
                    }
                }
                let m = turn(d.aim);
                let y = (m.y - d.v.pos.y - 24.0).clamp(-168.0, 44.0) * 0.80;
                rear = tilt(y).max(0.12);
                goal = vec2(brow.x - 8.0, y);
                quick = 5.0;
                jaw = 1.0;
                lunge = 34.0;
                fury = 1.0;
                breath = ease(0.1, 0.9, at);
                let mouth = turn(d.v.mouth());
                let way = dir_or(d.aim - mouth, Vec2::X);
                let far = if matches!(d.act, Move::Burn(_)) {
                    d.aim.distance(mouth) + 26.0
                } else {
                    b.x
                };
                let fire = 0.95;
                let last = if matches!(d.act, Move::Burn(_)) { 1.9 } else { 2.35 };
                if at < fire {
                    if gen_range(0.0, 1.0) < dt * 120.0 {
                        let q = mouth + Vec2::from_angle(gen_range(-1.0, 1.0)) * gen_range(60.0, 170.0);
                        self.parts.spark(q, (mouth - q) * 2.4, 0.42, 0.0, Ramp::Fire, 1, true);
                    }
                    if at > 0.18 && (at * 13.0).fract() < 0.6 {
                        d.flow = Some((mouth, mouth + way * far, true));
                    }
                } else if at < last {
                    if mark(fire + 0.001) {
                        self.snd(Sfx::Flood);
                        self.snd(Sfx::LanceFire);
                        self.shake = self.shake.max(11.0);
                        self.push_wave(mouth, 2.2, 400.0);
                        d.glare = d.glare.max(0.6);
                    }
                    self.shake = self.shake.max(5.0);
                    // el chorro crece hasta su presa
                    let k = ease(fire, fire + 0.22, at);
                    let z = mouth + way * far * k;
                    d.flow = Some((mouth, z, false));
                    let dmg = 0.20 * d.life * dt;
                    self.scald(d, mouth, z, 15.0, dmg);
                }
                if at > last + 0.45 {
                    end(d, 1.5);
                }
            }
            Move::Throw => {
                tail = if at < 0.9 { 1.0 } else { -0.6 };
                rear = 0.14;
                goal += vec2(16.0, 10.0);
                if mark(0.95) {
                    self.snd(Sfx::Slam);
                    self.shake = self.shake.max(8.0);
                    for k in 0..3 {
                        let to = self.any_snake(d).unwrap_or(b * vec2(0.7, 0.4));
                        d.rocks.push(Rock {
                            from: turn(d.v.pos + vec2(230.0, -120.0)),
                            to: to + rand_dir() * 12.0,
                            t: 0.0,
                            len: 1.25 + 0.26 * k as f32,
                            lava: false,
                        });
                    }
                }
                if at > 2.0 {
                    end(d, 1.6);
                }
            }
            Move::Erupt => {
                goal += vec2(10.0, -8.0);
                rear = 0.12;
                quick = 4.0;
                fury = 1.0;
                if at > 0.5 && at < 1.9 {
                    d.v.erupt = 1.0;
                    self.shake = self.shake.max(4.0);
                    let gap = 0.20;
                    if (at / gap).floor() != ((at - dt) / gap).floor() {
                        let to = if gen_range(0, 3) == 0 {
                            b * vec2(gen_range(0.45, 0.62), gen_range(0.2, 0.7))
                        } else {
                            self.any_snake(d).unwrap_or(b * vec2(0.7, 0.4)) + rand_dir() * 20.0
                        };
                        d.rocks.push(Rock {
                            from: turn(d.v.pos + d.v.lift(CRATER)),
                            to,
                            t: 0.0,
                            len: gen_range(1.4, 1.9),
                            lava: true,
                        });
                        self.snd(Sfx::Missile);
                    }
                }
                if at > 2.6 {
                    end(d, 1.5);
                }
            }
            Move::Claw(id) => {
                // se quita de encima a la que lo tiene agarrado
                let to = d.snakes.iter().find(|s| s.id == id && s.latch > 0.0).map(|s| s.h.pos);
                let y = (turn(to.unwrap_or(d.aim)).y - d.v.pos.y).clamp(-130.0, 90.0);
                quick = 8.0;
                jaw = 1.0;
                fury = 1.0;
                if at < 0.6 {
                    rear = 0.38;
                    near = (vec2(-96.0, y - 96.0), Hand::Claw(1.2));
                    grip = 8.0;
                    lunge = -14.0;
                } else {
                    rear = 0.20;
                    heave = 9.0;
                    near = (vec2(-236.0, y + 14.0), Hand::Claw(-0.2));
                    grip = 20.0;
                    lunge = 40.0;
                }
                if mark(0.72) {
                    self.snd(Sfx::Slam);
                    self.shake = self.shake.max(12.0);
                    let q = turn(d.v.pos + vec2(-200.0, y));
                    self.push_wave(q, 2.4, 360.0);
                    self.parts.burst(q, Ramp::Fire, 36, 200.0, 0.6);
                    if let Some(i) = d.snakes.iter().position(|s| s.id == id) {
                        self.shake_off(d, i, "¡SE LA QUITÓ!");
                        let n = &mut d.snakes[i].h;
                        n.hp = (n.hp - 0.18 * n.max).max(0.07 * n.max).min(n.hp);
                    }
                }
                if at > 1.3 {
                    end(d, 1.0);
                }
            }
            Move::Roar => {
                goal += vec2(10.0, -14.0);
                rear = 0.42;
                heave = 5.0;
                quick = 5.0;
                jaw = 1.0;
                fury = 0.9;
                self.shake = self.shake.max(4.0);
                if mark(0.5) {
                    // el rugido deshace las balas que tenga cerca
                    let m = turn(d.v.mouth());
                    self.ring_fx(m, 330.0, 0.7, Ramp::Fire);
                    self.push_wave(m, 2.2, 420.0);
                    self.snd(Sfx::Nova);
                    self.erase_shots(Ramp::Fire, &|q| q.distance(m) < 260.0);
                    d.guts = (d.guts + 0.05).min(1.0);
                }
                if at > 1.3 {
                    end(d, 0.9);
                }
            }
            Move::Down => {
                goal = NAP;
                rear = 0.0;
                heave = 5.0;
                quick = 1.8;
                jaw = 0.15;
                if mark(0.55) {
                    let q = turn(d.v.pos + vec2(-106.0, 118.0));
                    self.stomp(q, 110.0);
                    self.snd(Sfx::Boom3);
                    self.shake = self.shake.max(12.0);
                }
                fury = 0.0;
                cool = 0.5 * ease(0.0, 1.6, at) * (1.0 - ease(12.0, 13.6, at));
                lunge = -26.0;
                if at > 14.0 {
                    d.guts = 0.55;
                    for p in d.v.plates.iter_mut() {
                        *p = p.max(d.v.plate * 0.3);
                    }
                    self.banner("SE LEVANTÓ", "VOLKÁN NO SE RINDE", Ramp::Fire);
                    d.act = Move::Roar;
                    d.at = 0.0;
                    self.snd(Sfx::Collapse);
                    self.note("duelo: se levanta");
                }
            }
        }
        let v = &mut d.v;
        v.pos = Duel::home(b) + vec2(-v.lunge, 2.0 * (vt * 0.9).sin());
        v.stand(rear, heave, dt);
        v.head += (goal - v.head) * (1.0 - (-quick * dt).exp());
        v.jaw += (jaw - v.jaw) * (1.0 - (-9.0 * dt).exp());
        v.breath += (breath - v.breath) * (1.0 - (-8.0 * dt).exp());
        v.fury += (fury - v.fury) * (1.0 - (-2.4 * dt).exp());
        v.cool += (cool - v.cool) * (1.0 - (-3.0 * dt).exp());
        v.tail += (tail - v.tail) * (1.0 - (-if tail < 0.0 { 16.0f32 } else { 4.0 } * dt).exp());
        v.lunge += (lunge - v.lunge) * (1.0 - (-if lunge > 36.0 { 11.0f32 } else { 3.6 } * dt).exp());
        v.reach(0, near.0, near.1, grip, dt);
        let (to, hand) = v.rest_hand(1);
        v.reach(1, to, hand, 6.0, dt);
    }

    fn any_snake(&self, d: &Duel) -> Option<Vec2> {
        let v: Vec<Vec2> = d
            .snakes
            .iter()
            .filter(|s| s.h.alive() && s.latch <= 0.0)
            .map(|s| s.h.pos)
            .collect();
        (!v.is_empty()).then(|| v[gen_range(0, v.len())])
    }

    fn shake_off(&mut self, d: &mut Duel, i: usize, say: &str) {
        let s = &mut d.snakes[i];
        if s.latch <= 0.0 {
            return;
        }
        s.latch = 0.0;
        s.dizzy = 2.4;
        s.h.state = Neck::Idle;
        s.h.st = 0.0;
        let c = s.h.pos;
        self.float_text(c + vec2(0.0, -24.0), say, Ramp::Gold);
        self.parts.burst(c, Ramp::Lime, 26, 170.0, 0.6);
        self.push_wave(c, 1.6, 300.0);
        self.snd(Sfx::Reflect);
        self.add_score(800, c, true);
    }

    /// Los dos chorros, frente a frente.
    fn run_clash(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let bs = self.bspeed();
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        let Some(mut c) = d.clash.take() else { return };
        c.t += dt;
        let t = c.t;
        let mark = |x: f32| t >= x && t - dt < x;
        let on = t > 1.5;
        let at = vec2(c.x, c.y) * b;
        // Volkán, plantado
        let v = &mut d.v;
        let y = (at.y - v.pos.y - 24.0).clamp(-168.0, 44.0) * 0.80;
        v.stand(
            tilt(y).max(0.12) + if on { 0.012 * (t * 27.0).sin() } else { 0.0 },
            4.0,
            dt,
        );
        let goal = vec2(v.brow().x - 12.0, y) + if on { rand_dir() * 2.2 } else { Vec2::ZERO };
        v.head += (goal - v.head) * (1.0 - (-6.0 * dt).exp());
        v.jaw += (1.0 - v.jaw) * (1.0 - (-7.0 * dt).exp());
        v.breath += (ease(0.1, 1.2, t) - v.breath) * (1.0 - (-8.0 * dt).exp());
        v.fury += (1.0 - v.fury) * (1.0 - (-3.0 * dt).exp());
        v.cool *= 1.0 - (3.0 * dt).min(1.0);
        v.tail += (0.0 - v.tail) * (1.0 - (-4.0 * dt).exp());
        v.lunge += (52.0 - v.lunge) * (1.0 - (-3.0 * dt).exp());
        v.pos = Duel::home(b) + vec2(-v.lunge, 0.0);
        for i in 0..2 {
            let (to, hand) = v.rest_hand(i);
            v.reach(i, to, hand, 6.0, dt);
        }
        let mouth = turn(v.mouth());
        if !on {
            self.lanes.push((at.y, 46.0));
            if t > 0.4 && (t * 13.0).fract() < 0.6 {
                d.flow = Some((mouth, at, true));
            }
            if gen_range(0.0, 1.0) < dt * 150.0 {
                let q = mouth + Vec2::from_angle(gen_range(-1.0, 1.0)) * gen_range(60.0, 190.0);
                self.parts.spark(q, (mouth - q) * 2.4, 0.42, 0.0, Ramp::Fire, 1, true);
            }
            d.clash = Some(c);
            return;
        }
        if mark(1.501) {
            self.snd(Sfx::Flood);
            self.snd(Sfx::LanceFire);
            self.snd(Sfx::Nova);
            self.shake = 16.0;
            self.push_wave(at, 3.6, 460.0);
            self.flash = self.flash.max(0.45);
            d.bolt = 1.0;
        }
        d.flow = Some((mouth, at, false));
        d.glare = d.glare.max(0.55 + 0.25 * (t * 31.0).sin());
        self.shake = self.shake.max(6.0);
        self.hazards.push(Hazard {
            a: at - vec2(0.0, 26.0),
            b: at + vec2(0.0, 26.0),
            r: 20.0,
            trap: Trap::Lava,
            blow: Blow::Fire,
            dmg: 12.0,
        });
        self.flash_light(at, vec3(1.0, 0.92, 0.85), 300.0, 1.5, 0.08);
        // ella empuja con lo que le queda de cabezas; él, siempre igual. Lo demás lo pones tú
        c.x -= (0.003 + 0.0038 * d.alive() as f32) * dt;
        // de donde chocan salen anillos, siempre con una salida
        c.beat -= dt;
        if c.beat <= 0.0 {
            c.beat = 1.05;
            c.spin += 1.9;
            let n = 14;
            let door = (self.player - at).to_angle() + 0.55 * (c.spin).sin();
            for k in 0..n {
                let a = k as f32 * TAU / n as f32 + c.spin;
                let off = (a - door + PI).rem_euclid(TAU) - PI;
                if off.abs() > 0.30 {
                    let kind = if k % 2 == 0 { ShotKind::Fire } else { ShotKind::Orb };
                    self.enemy_shot(at, Vec2::from_angle(a) * 74.0 * bs, kind);
                }
            }
            self.snd(Sfx::Boom2);
            self.ring_fx(at, 170.0, 0.5, Ramp::Gold);
        }
        for _ in 0..2 {
            let side = if gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
            let hot = gen_range(0, 2) == 0;
            self.parts.spark(
                at,
                vec2(
                    if hot { -1.0 } else { 1.0 } * gen_range(10.0, 90.0),
                    side * gen_range(80.0, 260.0),
                ),
                gen_range(0.3, 0.7),
                1.6,
                if hot { Ramp::Fire } else { Ramp::Cyan },
                2,
                true,
            );
        }
        let won = c.x > 0.655;
        let lost = c.x < 0.40;
        if won || (t > 9.5 && c.x > 0.50) {
            // el chorro la atraviesa: una cabeza menos
            let lead = d
                .snakes
                .iter()
                .enumerate()
                .filter(|(_, s)| s.h.alive())
                .min_by(|a, z| (a.1.h.pos.y - at.y).abs().total_cmp(&(z.1.h.pos.y - at.y).abs()))
                .map(|(i, _)| i);
            if let Some(i) = lead.filter(|_| d.alive() > 1) {
                self.cut_snake(d, i);
                if d.snakes[i].h.state == Neck::Stump {
                    self.burn_snake(d, i);
                }
            }
            for s in d.snakes.iter_mut().filter(|s| s.h.alive()) {
                s.dizzy = 2.6;
            }
            self.ebullets.clear();
            self.flash = self.flash.max(0.6);
            self.slowmo = self.slowmo.max(0.9);
            self.shake = 18.0;
            self.push_wave(at, 4.0, 480.0);
            self.boom(at, 14.0, Ramp::Fire);
            self.snd(Sfx::Nova);
            d.wreck = (d.wreck + 0.10).min(0.75);
            self.banner("¡GANARON EL CHOQUE!", "LA LAVA PASÓ DE LARGO", Ramp::Fire);
            self.spawn_gems(at, 16);
            d.act = Move::Roar;
            d.at = 0.0;
            self.note("duelo: ganan el choque");
        } else if lost || t > 9.5 {
            self.shake = 16.0;
            self.push_wave(at, 3.4, 420.0);
            self.boom(at, 12.0, Ramp::Cyan);
            self.snd(Sfx::Slam);
            d.wreck = (d.wreck + 0.10).min(0.75);
            d.act = Move::Rest;
            d.at = 0.0;
            d.wait = 1.4;
            self.banner("ELLA PUDO MÁS", "VOLKÁN AGUANTA, PERO POCO", Ramp::Cyan);
            self.wound_ally(d, 0.30);
            self.note("duelo: pierden el choque");
        } else {
            d.clash = Some(c);
        }
    }

    /// Se le avienta a la cara, él la pesca del cuello en el aire, y ya no la suelta.
    fn hold_neck(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        let (t, st) = (d.t, d.st);
        let mark = |x: f32| st >= x && st - dt < x;
        if d.doom > 0.0 {
            d.doom += dt;
        }
        let end = d.doom;
        let ends = |x: f32| end >= x && end - dt < x;
        let prey = d.snakes.iter().position(|s| s.h.alive() || s.h.grip.is_some());
        let v = &mut d.v;
        v.cool *= 1.0 - (3.0 * dt).min(1.0);
        v.fury += (1.0 - v.fury) * (1.0 - (-3.0 * dt).exp());
        // que la agarre a media pantalla, mida lo que mida
        let mid = (0.55 * b.x + HOLD[0].x - (b.x - Duel::home(b).x)).clamp(60.0, 340.0);
        let far = mid * if prey.is_some() { 1.0 } else { 0.5 };
        v.lunge += (far - v.lunge) * (1.0 - (-if prey.is_some() { 5.0f32 } else { 1.4 } * dt).exp());
        v.pos = Duel::home(b) + vec2(-v.lunge, 2.0 * (t * 6.0).sin());
        let Some(i) = prey else {
            // la soltó: mira cómo se hunde
            v.stand(0.32, 3.0, dt);
            let goal = v.brow() + vec2(-6.0, 10.0);
            v.head += (goal - v.head) * (1.0 - (-3.0 * dt).exp());
            v.jaw += (0.15 - v.jaw) * (1.0 - (-4.0 * dt).exp());
            v.breath += (0.0 - v.breath) * (1.0 - (-3.0 * dt).exp());
            for k in 0..2 {
                let (to, hand) = v.rest_hand(k);
                v.reach(k, to, hand, 4.0, dt);
            }
            return;
        };
        // ── el cuerpo: se para y jala ──
        let held = st > CATCH;
        let calm = 1.0 - 0.7 * ease(0.0, 0.8, end);
        let sway = if held {
            vec2(
                10.0 * (t * 2.3).sin() + 4.0 * (t * 6.1).sin(),
                7.0 * (t * 1.7).sin() + 3.0 * (t * 7.3).cos(),
            ) * calm
        } else {
            Vec2::ZERO
        };
        let rear = if held {
            0.40 + 0.03 * (t * 1.9).sin() * calm
        } else {
            0.24 + 0.10 * ease(0.2, CATCH, st)
        };
        v.stand(rear, 7.0, dt);
        let mut goal = v.brow()
            + vec2(
                24.0 + 5.0 * (t * 13.0).sin() * calm,
                -12.0 + 4.0 * (t * 11.0).cos() * calm,
            );
        let mut jaw = 0.45 + 0.30 * (t * 5.0).sin().abs();
        let mut breath = 0.35;
        // ── las manos ──
        let way = d.snakes[i].h.grip.map_or(vec2(8.0, -92.0), |g| g.high - g.low);
        let tilt_up = way.y.atan2(-way.x);
        if end >= LET_GO {
            // ya la soltó
        } else if st < 0.26 {
            v.reach(0, vec2(-118.0, -138.0), Hand::Claw(1.1), 13.0, dt);
        } else if !held {
            v.reach(0, HOLD[0], Hand::Claw(0.25), 19.0, dt);
        } else {
            v.reach(0, HOLD[0] + sway, Hand::Grip(tilt_up + 0.10), 20.0, dt);
        }
        if end >= LET_GO {
        } else if st < CATCH + 0.12 {
            let (to, hand) = v.rest_hand(1);
            v.reach(1, to, hand, 6.0, dt);
        } else if st < BOTH {
            v.reach(1, HOLD[1], Hand::Claw(0.1), 13.0, dt);
        } else {
            v.reach(1, HOLD[1] + sway * 0.8, Hand::Grip(tilt_up), 20.0, dt);
        }
        let (high, low) = (turn(v.pos + v.fists[0]), turn(v.pos + v.fists[1]));
        // ── el cuello, entre las dos ──
        if held {
            let n = &mut d.snakes[i].h;
            let g = n.grip.get_or_insert(Grip {
                high,
                low: high + vec2(4.0, 90.0),
                top: 0.0,
                bottom: 0.0,
            });
            g.high = high;
            if end < LET_GO {
                g.top += (1.0 - g.top) * (1.0 - (-17.0 * dt).exp());
            }
            let both = (st > BOTH) as u8 as f32;
            g.bottom += (both - g.bottom) * (1.0 - (-17.0 * dt).exp());
            g.low = (high + vec2(4.0, 90.0)).lerp(low, g.bottom);
            // la arrastra hacia él
            let x = (low.x + 104.0) / b.x;
            n.base.x += (x - n.base.x).min(0.0) * g.bottom * (1.0 - (-1.6 * dt).exp());
        }
        if mark(CATCH) {
            // la pescó
            self.slowmo = self.slowmo.max(0.9);
            self.shake = self.shake.max(17.0);
            self.flash = self.flash.max(0.25);
            self.push_wave(high, 3.0, 440.0);
            self.ring_fx(high, 230.0, 0.6, Ramp::Fire);
            self.parts.burst(high, Ramp::Lime, 40, 210.0, 0.7);
            self.snd(Sfx::Slam);
            self.snd(Sfx::Collapse);
            d.bolt = 1.0;
            self.banners.clear();
            self.banner("¡LA AGARRÓ!", "AHORA: DISPÁRALE CON TODO", Ramp::Gold);
            self.note("duelo: la agarra");
        }
        if mark(BOTH) {
            self.shake = self.shake.max(11.0);
            self.push_wave(low, 1.8, 320.0);
            self.parts.burst(low, Ramp::Lime, 26, 170.0, 0.6);
            self.snd(Sfx::Slam);
        }
        if held && end <= 0.0 {
            self.shake = self.shake.max(3.0);
            if gen_range(0.0, 1.0) < dt * 20.0 {
                let q = if gen_range(0, 2) == 0 { high } else { low };
                self.parts.burst(q, Ramp::Lime, 3, 120.0, 0.4);
            }
            // esquiva la mordida
            let bite = (st * 0.42).fract();
            if st > BOTH + 0.5 && bite < 0.18 {
                goal += vec2(24.0, 4.0);
            }
        }
        // ── el final: a quemarropa ──
        if end > 0.0 {
            let m = turn(d.v.mouth());
            if end < INHALE {
                let to = d.snakes[i].h.pos + vec2(8.0, 2.0);
                d.aim += (to - d.aim) * (1.0 - (-8.0 * dt).exp());
            }
            let way = dir_or(d.aim - m, Vec2::X);
            let way = vec2(way.x.max(0.8), way.y.clamp(-0.3, 0.3)).normalize();
            let z = m + way * b.x;
            jaw = 1.0;
            breath = ease(0.0, 0.9, end);
            if end < INHALE {
                goal += vec2(14.0 * ease(0.2, 0.9, end), -4.0);
                if gen_range(0.0, 1.0) < dt * 170.0 {
                    let q = m + Vec2::from_angle(gen_range(-1.2, 1.2)) * gen_range(60.0, 230.0);
                    self.parts.spark(q, (m - q) * 2.4, 0.42, 0.0, Ramp::Fire, 2, true);
                }
                self.shake = self.shake.max(2.0 + 5.0 * end);
                if end > 0.25 && (t * 13.0).fract() < 0.6 {
                    d.flow = Some((m, z, true));
                }
            } else if end < LET_GO {
                goal += vec2(-16.0, 4.0) + rand_dir() * 2.0;
                let k = ease(INHALE, INHALE + 0.16, end);
                d.flow = Some((m, m + way * (70.0 + (b.x - 70.0) * k), false));
                d.glare = 1.0;
                self.shake = self.shake.max(9.0);
                let c = d.snakes[i].h.pos;
                if gen_range(0.0, 1.0) < dt * 16.0 {
                    self.boom(c + rand_dir() * 26.0, gen_range(5.0, 9.0), Ramp::Fire);
                }
            } else {
                breath = 0.0;
                jaw = 0.4;
            }
            if ends(INHALE) {
                self.snd(Sfx::Flood);
                self.snd(Sfx::LanceFire);
                self.snd(Sfx::Nova);
                self.flash = self.flash.max(0.5);
                self.shake = 18.0;
                self.push_wave(m, 3.6, 470.0);
                self.slowmo = self.slowmo.max(0.45);
            }
            if ends(MELT) && d.snakes[i].h.alive() {
                self.burn_snake(d, i);
                self.slowmo = self.slowmo.max(0.5);
            }
            if end >= LET_GO {
                // abre las manos y lo que queda se va al mar
                let n = &mut d.snakes[i].h;
                n.st = n.st.max(0.01);
                if let Some(g) = &mut n.grip {
                    g.top *= (-7.0 * dt).exp();
                    if g.top < 0.02 {
                        n.grip = None;
                    }
                }
                for k in 0..2 {
                    let (to, _) = d.v.rest_hand(k);
                    d.v.reach(k, to, Hand::Claw(0.4), 6.0, dt);
                }
            }
            if ends(LET_GO) {
                self.snd(Sfx::Whoosh);
            }
        } else if st > 9.5 {
            // si no le ayudas, la aprieta él solo: tarda más, pero no se queda así para siempre
            let n = &mut d.snakes[i].h;
            n.hp -= n.max * 0.10 * dt;
            if n.hp <= 0.0 {
                self.doom_snake(d, i);
            }
        }
        let v = &mut d.v;
        v.head += (goal - v.head) * (1.0 - (-7.0 * dt).exp());
        v.jaw += (jaw - v.jaw) * (1.0 - (-9.0 * dt).exp());
        v.breath += (breath - v.breath) * (1.0 - (-7.0 * dt).exp());
    }

    /// Humo del cráter.
    fn smoke_ally(&mut self, d: &mut Duel, dt: f32) {
        let awake = 1.0 - d.v.cool;
        if awake < 0.4 {
            return;
        }
        let b = self.bounds;
        let q = d.v.pos + d.v.lift(CRATER);
        let q = vec2(b.x - q.x, q.y);
        let n = 14.0 + 110.0 * d.v.erupt + 26.0 * d.v.fury;
        if gen_range(0.0, 1.0) < dt * n {
            let hot = gen_range(0.0, 1.0) < 0.35 + 0.5 * d.v.erupt;
            self.parts.spark(
                q + vec2(gen_range(-22.0, 22.0), 0.0),
                vec2(gen_range(-20.0, 40.0), -gen_range(30.0, 90.0 + 160.0 * d.v.erupt)),
                gen_range(0.6, 1.3),
                0.7,
                if hot { Ramp::Fire } else { Ramp::Steel },
                2,
                hot,
            );
        }
    }

    // ───────────────────────── lo que anda suelto ─────────────────────────

    fn fly_rocks(&mut self, d: &mut Duel, dt: f32) {
        let mut land = Vec::new();
        for r in d.rocks.iter_mut() {
            r.t += dt;
            if gen_range(0.0, 1.0) < dt * 34.0 {
                let q = r.at();
                self.parts.spark(
                    q,
                    rand_dir() * 9.0,
                    0.5,
                    1.0,
                    if r.lava { Ramp::Fire } else { Ramp::Steel },
                    2,
                    r.lava,
                );
            }
            if r.t >= r.len {
                land.push((r.to, r.lava));
            }
        }
        d.rocks.retain(|r| r.t < r.len);
        for (p, lava) in land {
            self.boom(p, 8.0, if lava { Ramp::Fire } else { Ramp::Steel });
            self.shake = self.shake.max(5.0);
            self.hazards.push(Hazard {
                a: p,
                b: p,
                r: 26.0,
                trap: if lava { Trap::Lava } else { Trap::Rock },
                blow: if lava { Blow::Fire } else { Blow::Rock },
                dmg: 12.0,
            });
            let dmg = 0.11 * d.life;
            self.scald(d, p, p, 26.0, dmg);
            if !lava && self.meteors.len() < 14 {
                for k in 0..2 {
                    let a = PI + (k as f32 - 0.5) * 1.1;
                    self.meteors
                        .push(Meteor::new(p, Vec2::from_angle(a) * gen_range(50.0, 90.0), 1));
                }
            }
        }
    }

    fn roll_tides(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let wall = b.x - Duel::home(b).x + 96.0;
        let up = d.stage != Stage::Wake;
        let mut crash = Vec::new();
        for q in d.tides.iter_mut() {
            q.x -= 215.0 * dt;
            let top = b.y - q.h;
            // la cresta y la panza que viene atrás
            self.hazards.push(Hazard {
                a: vec2(q.x + 6.0, top + 16.0),
                b: vec2(q.x + 6.0, b.y),
                r: 11.0,
                trap: Trap::Wave,
                blow: Blow::Wall,
                dmg: 9.0,
            });
            self.hazards.push(Hazard {
                a: vec2(q.x + 40.0, top + 34.0),
                b: vec2(q.x + 40.0, b.y),
                r: 16.0,
                trap: Trap::Wave,
                blow: Blow::Wall,
                dmg: 9.0,
            });
            for _ in 0..2 {
                self.parts.spark(
                    vec2(q.x + gen_range(-8.0, 22.0), top + gen_range(-4.0, 24.0)),
                    vec2(-gen_range(30.0, 160.0), -gen_range(10.0, 80.0)),
                    0.6,
                    1.4,
                    Ramp::Cyan,
                    2,
                    false,
                );
            }
            if up && q.x < wall {
                crash.push(vec2(q.x, top));
                q.x = -999.0;
            }
        }
        d.tides.retain(|q| q.x > -200.0);
        for q in crash {
            // se rompe contra la montaña
            self.snd(Sfx::Slam);
            self.shake = self.shake.max(9.0);
            self.push_wave(q + vec2(0.0, 50.0), 2.0, 320.0);
            for _ in 0..60 {
                self.parts.spark(
                    q + vec2(gen_range(-20.0, 20.0), gen_range(0.0, 120.0)),
                    vec2(gen_range(-90.0, 110.0), -gen_range(40.0, 260.0)),
                    1.0,
                    1.1,
                    Ramp::Cyan,
                    2,
                    false,
                );
            }
        }
    }

    /// Los de siempre: llegan, disparan y no le hacen nada.
    fn fly_choppers(&mut self, d: &mut Duel, dt: f32) {
        let b = self.bounds;
        let t = d.t;
        let mut hits = Vec::new();
        for (i, c) in d.choppers.iter_mut().enumerate() {
            if c.out > 0.0 {
                c.out -= dt;
                if c.out <= 0.0 {
                    c.pos = vec2(-20.0, b.y * 0.1);
                }
                continue;
            }
            let calm = matches!(d.stage, Stage::Calm);
            let away = if calm { vec2(-0.6, 0.0) } else { Vec2::ZERO };
            let goal =
                (c.home + away) * b + vec2(22.0 * (t * 0.7 + c.phase).sin(), 9.0 * (t * 1.3 + c.phase * 2.0).cos());
            c.pos += (goal - c.pos) * (1.0 - (-0.9 * dt).exp());
            if calm {
                continue;
            }
            let p = c.pos;
            let hit = d
                .snakes
                .iter()
                .any(|s| s.h.alive() && s.h.pos.distance(p) < 22.0 * s.h.size)
                || d.rays.iter().any(|r| !r.3 && seg_dist(p, r.0, r.1) < 9.0)
                || d.flow.is_some_and(|f| !f.2 && seg_dist(p, f.0, f.1) < 16.0);
            if hit {
                hits.push(p);
                c.out = 5.0 + 2.0 * i as f32;
            }
        }
        for p in hits {
            self.boom(p, 4.0, Ramp::Fire);
            d.wreck = (d.wreck + 0.015).min(0.75);
        }
        if d.stage == Stage::Fight || d.stage == Stage::Alone {
            d.wreck = (d.wreck + dt * 0.004).min(0.75);
        }
    }

    // ───────────────────────── golpes ─────────────────────────

    pub fn duel_hit(&mut self, p: Vec2, r: f32, dmg: f32) -> bool {
        let Some(mut d) = self.rift.duel.take() else {
            return false;
        };
        let hit = self.hit_snakes(&mut d, p, r, dmg);
        self.rift.duel = Some(d);
        hit
    }

    fn hit_snakes(&mut self, d: &mut Duel, p: Vec2, r: f32, dmg: f32) -> bool {
        let b = self.bounds;
        // si se alarga, se va cansando
        let dmg = dmg * (1.0 + ((d.t - 80.0) / 30.0).clamp(0.0, 2.0));
        // sin choque de titanes no hay final: las dos últimas esperan
        let last = d.alive() == 1 || d.alive() == 2 && d.clashes == 0;
        for i in 0..d.snakes.len() {
            let s = &mut d.snakes[i];
            let n = &mut s.h;
            if n.state == Neck::Burnt || (n.state == Neck::Rise && n.st < 0.7) {
                continue;
            }
            let skull = n.pos.distance(p) < 17.0 * n.size + r || n.mouth().distance(p) < 12.0 * n.size + r;
            let neck = !skull
                && n.chain(b, d.t)[2..]
                    .iter()
                    .any(|c| c.truncate().distance(p) < c.z + 1.0 + r);
            if !skull && !neck {
                continue;
            }
            if n.state == Neck::Stump || d.doom > 0.0 {
                self.parts.burst(p, Ramp::Magenta, 2, 60.0, 0.2);
                return true;
            }
            // mordiendo, atontada o agarrada del cuello, todo le duele más
            let soft = if s.latch > 0.0 || s.dizzy > 0.0 {
                1.5
            } else if d.stage == Stage::Hold {
                1.25
            } else {
                1.0
            };
            let bite = if skull || s.latch > 0.0 || d.stage == Stage::Hold {
                1.0
            } else {
                0.5
            };
            let dmg = dmg * soft * bite;
            // mientras estás solo no se le pueden cortar todas: falta quien las queme. Y la última
            // no se corta: la agarra Volkán
            let floor = match d.stage {
                Stage::Rise => 0.6,
                Stage::Alone | Stage::Wake if d.cuts > 0 => 0.75,
                Stage::Fight if last => 0.05,
                // aunque le pegues con todo, da guerra unos segundos
                Stage::Hold => (1.0 - (d.st - BOTH) / 4.4).clamp(0.0, 1.0),
                _ => 0.0,
            };
            let low = n.hp.min(floor * n.max);
            n.hp = (n.hp - dmg).max(if floor > 0.0 { low } else { -1.0 });
            n.hit = 0.05;
            let dead = n.hp <= 0.0;
            let (id, max) = (s.id, n.max);
            if s.latch > 0.0 {
                s.torn += dmg;
            }
            let torn = s.torn;
            self.parts
                .burst(p, if skull { Ramp::Lime } else { Ramp::Cyan }, 2, 70.0, 0.25);
            if let Some(c) = &mut d.clash {
                // cada segundo de tu fuego empuja el choque
                c.x += 0.058 * dmg / self.run.arms.pace();
                if dead {
                    d.snakes[i].h.hp = 0.05 * max;
                }
                return true;
            }
            if dead {
                self.cut_snake(d, i);
            } else if torn > 0.26 * max && d.snakes[i].latch > 0.0 {
                self.shake_off(d, i, "¡LO SOLTÓ!");
                self.note("duelo: lo suelta");
                let _ = id;
            }
            return true;
        }
        false
    }

    pub fn duel_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        let Some(mut d) = self.rift.duel.take() else { return };
        for i in 0..d.snakes.len() {
            let n = &mut d.snakes[i].h;
            let l = n.pos.distance(c);
            if l < r0 || l >= r1 {
                continue;
            }
            match n.state {
                Neck::Stump => self.burn_snake(&mut d, i),
                Neck::Idle | Neck::Attack if d.doom <= 0.0 => {
                    n.hp = (n.hp - 0.30 * d.life).max(0.02 * n.max).min(n.hp);
                    n.hit = 0.1;
                    self.shake_off(&mut d, i, "¡LO SOLTÓ!");
                }
                _ => {}
            }
        }
        if let Some(k) = &mut d.clash {
            k.x += 0.05;
        }
        self.rift.duel = Some(d);
    }

    /// Reventó un tanque en `p`.
    pub fn duel_blast(&mut self, p: Vec2, r: f32) {
        let Some(mut d) = self.rift.duel.take() else { return };
        let b = self.bounds;
        for i in 0..d.snakes.len() {
            let n = &d.snakes[i].h;
            if matches!(n.state, Neck::Burnt | Neck::Rise) || reach(n, &n.chain(b, d.t), p, p) > r + 8.0 {
                continue;
            }
            if n.state == Neck::Stump {
                self.burn_snake(&mut d, i);
            } else if d.doom <= 0.0 {
                let n = &mut d.snakes[i].h;
                n.hp = (n.hp - 0.25 * d.life).max(0.02 * n.max).min(n.hp);
                n.hit = 0.12;
            }
        }
        self.rift.duel = Some(d);
    }

    pub fn duel_touch(&self, p: Vec2) -> Option<Blow> {
        let d = self.rift.duel.as_ref()?;
        let b = self.bounds;
        d.snakes
            .iter()
            .map(|s| &s.h)
            .filter(|h| h.state != Neck::Burnt && (h.state != Neck::Rise || h.st > 0.9))
            .any(|h| {
                let bite = h.state != Neck::Stump
                    && (h.pos.distance(p) < 13.0 * h.size + hitbox()
                        || h.mouth().distance(p) < 8.0 * h.size + hitbox());
                bite || h
                    .chain(b, d.t)
                    .iter()
                    .any(|c| c.truncate().distance(p) < c.z * 0.8 + hitbox())
            })
            .then_some(Blow::Crash)
    }

    pub fn duel_targets(&self, v: &mut Vec<Vec2>) {
        if let Some(d) = &self.rift.duel {
            v.extend(d.snakes.iter().filter(|s| s.h.alive() && s.h.st > 0.6).map(|s| s.h.pos));
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    pub fn draw_duel(&self, mats: &Mats) {
        let Some(d) = &self.rift.duel else { return };
        let b = self.bounds;
        let t = d.t;
        // mientras pasa el borde de la grieta, solo se ve lo de este lado
        let x = self.rift.edge * b.x;
        mats.beasts.cut.set(match self.rift.phase {
            Phase::Open => Some(vec2(x, 1.0)),
            Phase::Close => Some(vec2(x, -1.0)),
            _ => None,
        });
        // de noche todo es azul; el relámpago y la lava los sacan de lo oscuro
        let near = d.glare.max(d.bolt);
        let night = vec3(0.60, 0.66, 0.90).lerp(vec3(1.02, 1.02, 1.12), near);
        let c = night.lerp(vec3(1.08, 0.92, 0.88), d.dawn);
        mats.beasts.air.set(c.extend(1.0));
        for c in d.choppers.iter().filter(|c| c.out <= 0.0 && self.rift_side(c.pos.x)) {
            self.draw_chopper(c, d);
        }
        let necks = d.snakes.iter().map(|s| &s.h);
        let grab = d.v.hands.map(|h| matches!(h, Hand::Grip(_)));
        if grab[0] {
            // el cuello pasa por adentro de la mano: la palma va por detrás y los dedos por delante
            self.volkan_part(&d.v, mats, Some(b.x), Part::Behind);
            self.draw_necks(necks, t, false, mats);
            if grab[1] {
                self.volkan_part(&d.v, mats, Some(b.x), Part::Fingers);
            }
            self.volkan_part(&d.v, mats, Some(b.x), Part::Arm);
        } else {
            self.volkan_body(&d.v, mats, Some(b.x));
            self.draw_necks(necks, t, false, mats);
        }
        for r in &d.rocks {
            let q = r.at();
            let k = r.t / r.len;
            if k > 0.4 {
                let u = (k - 0.4) / 0.6;
                ring(r.to, 26.0, alpha(pal(8), 0.25 + 0.45 * u));
                ring(r.to, 26.0 * (2.0 - u), alpha(pal(10), 0.2 + 0.5 * u));
            }
            let (c0, c1, c2) = if r.lava {
                (pal(7), pal(9), pal(11))
            } else {
                (pal(5), pal(4), pal(3))
            };
            let w = if r.lava { 8.0 } else { 13.0 };
            disc(q, w + 1.0, pal(25));
            disc(q, w, c0);
            disc(q - vec2(1.0, 1.0), w * 0.72, c1);
            disc(q - vec2(w * 0.28, w * 0.28), w * 0.36, c2);
        }
        mats.beasts.air.set(Vec4::ZERO);
        // los chorros: primero los avisos
        for (a, z, w, warn) in &d.rays {
            if *warn {
                line(*a, *z, *w, alpha(pal(18), 0.75));
            } else {
                mats.beasts.stream(*a, *z, *w + 3.0, false, true, t);
            }
        }
        if let Some((a, z, warn)) = d.flow {
            if warn {
                let n = dir_or(z - a, Vec2::X);
                let n = vec2(-n.y, n.x) * if d.doom > 0.0 { 24.0 } else { 14.0 };
                for s in [-1.0, 1.0] {
                    line(a + n * s, z + n * s, 2.0, alpha(pal(9), 0.85));
                }
            } else {
                let w = if d.doom > 0.0 { 35.0 } else { 21.0 };
                mats.beasts.lava(a - vec2(14.0, 0.0), z, w, false, t);
            }
        }
        if let Some(c) = d.clash.as_ref().filter(|c| c.t > 1.5) {
            let at = vec2(c.x, c.y) * b;
            let grow = ease(1.5, 1.9, c.t);
            let r = (34.0 + 4.0 * (t * 21.0).sin()) * grow;
            let mut p = Pose::new(Vec2::splat(250.0), Vec2::splat(125.0), t);
            p.p[0] = vec4(r, 0.65 + 0.35 * (t * 7.0).sin(), 0.10 * (t * 2.0).sin(), 0.0);
            mats.beasts.draw(&mats.beasts.clash, at, &p);
        }
        self.draw_tide(d, mats);
        mats.beasts.cut.set(None);
    }

    /// El mar de adelante, con la espuma alrededor de lo que está parado en él.
    fn draw_tide(&self, d: &Duel, mats: &Mats) {
        let b = self.bounds;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        let high = d.tides.iter().map(|q| q.h - b.y * (1.0 - SHORE)).fold(0.0, f32::max);
        let pad = 34.0 + high.max(0.0);
        let top = (b.y * SHORE - pad).floor();
        let edge = 40.0;
        let mut p = Pose::new(vec2(b.x + 2.0 * edge, b.y + 24.0 - top), vec2(edge, 0.0), d.t);
        p.p[0] = vec4(pad, 0.35 + 0.65 * d.storm, d.dawn, d.bolt);
        let hot = (1.0 - d.v.cool) * (0.35 + 0.5 * d.v.erupt) + if d.flow.is_some_and(|f| !f.2) { 0.8 } else { 0.0 };
        let cold = if d.rays.iter().any(|r| !r.3) { 0.8 } else { 0.0 };
        let lit = d.clash.as_ref().map_or(turn(d.v.mouth()).x, |c| c.x * b.x - 30.0);
        p.p[1] = vec4(
            lit,
            hot,
            d.clash.as_ref().map_or(b.x * 0.70, |c| c.x * b.x + 40.0),
            cold,
        );
        let mut n = 0;
        let mut put = |x: f32, w: f32, foam: f32, h: f32| {
            if n < 10 {
                p.pts[n] = vec4(x, w, foam, h);
                n += 1;
            }
        };
        for q in &d.tides {
            put(q.x, 92.0, 1.0, q.h - b.y * (1.0 - SHORE));
        }
        // le llega a la cintura: el agua sube a su alrededor, y más cuando se para
        let deep = 4.6 + 0.17 * (Duel::ground(b) - d.v.pos.y).max(0.0);
        put(turn(d.v.pos).x - 20.0, 150.0, deep, 0.0);
        if d.v.fists[0].y > 90.0 {
            put(turn(d.v.pos + d.v.fists[0]).x, 34.0, 1.0, 0.0);
        }
        for s in d.snakes.iter().filter(|s| s.h.state != Neck::Rise || s.h.st > 0.0) {
            put(s.h.base.x * b.x, 25.0 * s.h.size, 1.0, 0.0);
        }
        mats.beasts.draw(&mats.beasts.tide, vec2(0.0, top), &p);
    }

    fn draw_chopper(&self, c: &Chopper, d: &Duel) {
        let p = c.pos.floor();
        let t = d.t;
        let (body, dark) = if d.dawn > 0.5 {
            (pal(27), pal(6))
        } else {
            (pal(23), pal(24))
        };
        // cola, cabina y patines
        draw_rectangle(p.x - 11.0, p.y - 1.0, 8.0, 2.0, dark);
        draw_rectangle(p.x - 12.0, p.y - 3.0, 2.0, 4.0, dark);
        draw_rectangle(p.x - 4.0, p.y - 2.0, 9.0, 5.0, body);
        draw_rectangle(p.x - 3.0, p.y - 3.0, 6.0, 1.0, body);
        draw_rectangle(p.x + 2.0, p.y - 1.0, 3.0, 2.0, pal(18));
        draw_rectangle(p.x - 3.0, p.y + 4.0, 8.0, 1.0, dark);
        let w = 9.0 * ((t * 40.0 + c.phase).sin().abs() * 0.7 + 0.3);
        draw_rectangle(
            (p.x - w).floor(),
            p.y - 5.0,
            (w * 2.0).floor(),
            1.0,
            alpha(pal(21), 0.8),
        );
        if (t * 1.6 + c.phase).fract() < 0.18 {
            draw_rectangle(p.x - 12.0, p.y - 4.0, 2.0, 2.0, pal(8));
        }
        // dispara ráfagas que no le hacen ni cosquillas
        let burst = (t * 0.55 + c.phase * 0.31).fract();
        if burst < 0.34 && !matches!(d.stage, Stage::Calm | Stage::Dawn) {
            if let Some(s) = d
                .snakes
                .iter()
                .filter(|s| s.h.alive() && s.h.st > 0.4)
                .nth(c.phase as usize % 3)
            {
                let a = p + vec2(5.0, 2.0);
                let z = s.h.pos + vec2(12.0, 6.0 * (t * 9.0).sin());
                for k in 0..4 {
                    let u = (t * 2.6 + k as f32 * 0.25).fract();
                    let q = a.lerp(z, u);
                    let e = a.lerp(z, (u + 0.035).min(1.0));
                    line(q, e, 1.0, alpha(pal(11), 0.9));
                }
                if (t * 20.0).fract() < 0.5 {
                    draw_rectangle(a.x.floor(), a.y.floor(), 2.0, 2.0, pal(11));
                }
            }
        }
    }

    pub fn duel_lights(&self, out: &mut Vec<Light>) {
        let Some(d) = &self.rift.duel else { return };
        let b = self.bounds;
        let turn = |p: Vec2| vec2(b.x - p.x, p.y);
        let mut add = |pos: Vec2, radius: f32, color: Vec3, intensity: f32| {
            out.push(Light {
                pos,
                z: 20.0,
                radius,
                color,
                intensity,
            });
        };
        let lava = vec3(1.0, 0.48, 0.16);
        let hot = 1.0 - d.v.cool;
        if hot > 0.05 {
            add(turn(d.v.pos + d.v.lift(CRATER)), 200.0, lava, hot * (0.8 + d.v.erupt));
            if d.v.breath > 0.2 {
                add(turn(d.v.mouth()), 220.0, lava, 1.7 * d.v.breath);
            }
        }
        if let Some(c) = d.clash.as_ref().filter(|c| c.t > 1.5) {
            add(vec2(c.x, c.y) * b, 420.0, vec3(1.0, 0.94, 0.88), 2.4);
        } else if let Some((a, z, false)) = d.flow {
            add((a + z) * 0.5, 260.0, lava, 1.8);
        }
        for s in d.snakes.iter().filter(|s| s.h.alive()) {
            add(
                s.h.mouth(),
                70.0 + 90.0 * s.h.glow,
                hue(s.h.kind),
                0.35 + 1.4 * s.h.glow,
            );
        }
    }

    /// Los pasos de Volkán y los nombres, dentro de la escena.
    pub fn draw_duel_labels(&self, txt: &Txt) {
        let Some(d) = &self.rift.duel else { return };
        if !matches!(d.stage, Stage::Fight | Stage::Hold) || self.rift.phase != Phase::In {
            return;
        }
        // una flecha sobre la que lo está mordiendo
        for s in d.snakes.iter().filter(|s| s.latch > 0.0) {
            if (d.t * 6.0).fract() < 0.6 {
                let q = self.to_view(s.h.pos - vec2(0.0, 40.0 * s.h.size)).round();
                let w = txt.width("AQUÍ", 8);
                txt.draw("AQUÍ", q.x - w * 0.5 + 1.0, q.y + 1.0, 8, pal(25));
                txt.draw("AQUÍ", q.x - w * 0.5, q.y, 8, pal(11));
            }
        }
    }
}

impl Rock {
    /// Un arco: sube mucho y cae casi derecho.
    fn at(&self) -> Vec2 {
        let k = (self.t / self.len).clamp(0.0, 1.0);
        let p = self.from.lerp(self.to, k);
        p - vec2(
            0.0,
            4.0 * k * (1.0 - k) * (110.0 + 0.16 * (self.from.x - self.to.x).abs()),
        )
    }
}
