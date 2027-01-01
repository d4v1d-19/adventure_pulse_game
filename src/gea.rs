//! Gea, el planeta.
//!
//! El jefe de Edén es Edén. La cámara sube hasta que el planeta cabe en la pantalla, y abre un ojo.
//! Hay que quebrárselo tres veces, y cada vez te traga por la pupila: primero la corteza, después
//! el manto y al final el núcleo. En cada capa hay un nervio que la mantiene enojada; en la última,
//! detrás del nervio, está la semilla del mundo. Afuera, con cada capa que pierde, cambia de
//! estación: verano, otoño, invierno... y cuando te llevas la semilla, primavera.

use crate::alterno::AltLook;
use crate::criaturas::Pose;
use crate::dibujo::{dashed, disc, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::jefes::{wince, Beam, ShotKind};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::trampas::{Hazard, Trap};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// El suelo se aleja hasta que es una bola.
    Rise,
    Fight,
    /// La pupila te traga.
    Drag,
    Inside,
    /// Sales disparado.
    Out,
    /// Vuelve a dormirse.
    Dream,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Rest,
    /// Te mira, y la mirada quema.
    Gaze,
    /// Le crecen enredaderas hacia ti.
    Vines,
    /// Te avienta una luna.
    Moon,
    /// Lo que cae en esa estación.
    Weather,
}

struct Vine {
    pts: [Vec3; 12],
    warn: f32,
    t: f32,
    hold: f32,
}

struct Moon {
    ang: f32,
    /// Segundos para que vuelva a tener una en ese lugar.
    gone: f32,
    kind: usize,
}

struct Nerve {
    pos: Vec2,
    hp: f32,
    max: f32,
    t: f32,
    hit: f32,
    glow: f32,
}

pub struct Gea {
    k: f32,
    t: f32,
    stage: Stage,
    st: f32,
    layer: usize,
    hp: f32,
    max: f32,
    pos: Vec2,
    r: f32,
    /// Párpado: 0 cerrado, 1 abierto; más de 1, la pupila creciendo.
    lid: f32,
    look: Vec2,
    mad: f32,
    season: f32,
    act: Act,
    at: f32,
    turn: u32,
    aim: f32,
    vines: Vec<Vine>,
    moons: [Moon; 2],
    nerve: Option<Nerve>,
    seed: Option<Vec2>,
    curtain: f32,
    next: f32,
    alarm: f32,
    hit: f32,
    /// Chorros de lava del manto: (x, desde arriba, aviso, vida).
    jets: Vec<(f32, bool, f32, f32)>,
    done: bool,
}

const LAYERS: [(&str, &str); 3] = [
    ("LA CORTEZA", "SIGUE LAS RAÍCES HASTA EL NERVIO"),
    ("EL MANTO", "OTRO NERVIO, MÁS ADENTRO"),
    ("EL NÚCLEO", "AQUÍ GUARDA LA SEMILLA DEL MUNDO"),
];

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Vine {
    fn grown(&self) -> f32 {
        ease(0.0, 0.5, self.t) * (1.0 - ease(self.hold, self.hold + 0.45, self.t))
    }

    fn new(a: Vec2, b: Vec2, warn: f32, hold: f32, wave: f32, r: f32) -> Vine {
        let d = b - a;
        let n = vec2(-d.y, d.x).normalize_or_zero();
        let ph = gen_range(0.0, TAU);
        let turns = gen_range(1.1, 1.7);
        Vine {
            pts: std::array::from_fn(|i| {
                let u = i as f32 / 11.0;
                let off = (u * turns * TAU + ph).sin() * wave * (u * PI).sin().max(0.25 * u);
                (a + d * u + n * off).extend(r * (1.0 - 0.42 * u))
            }),
            warn,
            t: 0.0,
            hold,
        }
    }
}

impl Gea {
    pub fn new(k: f32) -> Gea {
        let hp = 27.0 * k;
        Gea {
            k,
            t: 0.0,
            stage: Stage::Rise,
            st: 0.0,
            layer: 0,
            hp,
            max: hp,
            pos: Vec2::ZERO,
            r: 100.0,
            lid: 0.0,
            look: Vec2::ZERO,
            mad: 0.0,
            season: 0.0,
            act: Act::Rest,
            at: 0.0,
            turn: gen_range(0, 4) as u32,
            aim: 0.0,
            vines: Vec::new(),
            moons: [
                Moon {
                    ang: 0.4,
                    gone: 0.0,
                    kind: 8,
                },
                Moon {
                    ang: 3.7,
                    gone: 0.0,
                    kind: 6,
                },
            ],
            nerve: None,
            seed: None,
            curtain: 0.0,
            next: 0.0,
            alarm: 0.0,
            hit: 0.0,
            jets: Vec::new(),
            done: false,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.pos *= k;
        self.r *= k.y;
        for v in self.vines.iter_mut() {
            for p in v.pts.iter_mut() {
                p.x *= k.x;
                p.y *= k.y;
            }
        }
        for j in self.jets.iter_mut() {
            j.0 *= k.x;
        }
        if let Some(n) = &mut self.nerve {
            n.pos *= k;
        }
        if let Some(s) = &mut self.seed {
            *s *= k;
        }
    }

    /// El suelo todavía se está volviendo planeta.
    pub fn debut(&self) -> bool {
        self.stage == Stage::Rise
    }

    pub fn dead(&self) -> bool {
        self.done
    }

    /// Para pruebas.
    pub fn debug_end(&mut self) {
        match self.stage {
            Stage::Fight => self.hp = 0.0,
            Stage::Inside => {
                self.st = self.st.max(6.0);
                if let Some(n) = &mut self.nerve {
                    n.hp = 0.0;
                }
            }
            _ => {}
        }
    }

    /// Qué tan chica se ve tu nave mientras te traga.
    pub fn shrink(&self) -> f32 {
        match self.stage {
            Stage::Drag => 1.0 - 0.86 * ease(0.5, 1.5, self.st),
            Stage::Inside => 0.14 + 0.86 * ease(0.0, 0.6, self.st),
            _ => 1.0,
        }
    }

    fn inside(&self) -> bool {
        self.stage == Stage::Inside
    }

    fn pupil(&self) -> Vec2 {
        self.pos + self.look * vec2(0.20, 0.11) * self.r
    }

    /// ¿Este punto cae en el ojo abierto?
    fn in_eye(&self, p: Vec2, pad: f32) -> bool {
        let w = (p - self.pos) / self.r;
        let arc = 1.0 - (w.x / 0.66).powi(2);
        let open = self.lid.min(1.0);
        if arc <= 0.0 || open < 0.25 {
            return false;
        }
        let y = w.y - 0.15 * arc * (1.0 - open);
        let pad = pad / self.r;
        y > -0.47 * arc * open - pad && y < 0.33 * arc * open + pad
    }

    fn moon_at(&self, i: usize) -> (Vec2, bool) {
        let a = self.moons[i].ang;
        let e = vec2(a.cos() * 1.34, a.sin() * 0.36) * self.r;
        (self.pos + rot(e, -0.30), a.sin() > 0.0)
    }

    /// Cómo se ve el suelo: el planeta entero, o sus entrañas.
    pub fn view(&self, base: AltLook, b: Vec2) -> Option<AltLook> {
        if self.stage == Stage::Rise && self.st < 0.75 {
            return None;
        }
        if self.inside() || (self.stage == Stage::Out && self.st < 0.55) {
            let n = self
                .nerve
                .as_ref()
                .map(|n| n.pos)
                .or(self.seed)
                .unwrap_or(b * vec2(1.05, 0.5));
            let glow = self
                .nerve
                .as_ref()
                .map_or(self.seed.is_some() as u8 as f32, |n| 0.6 + n.glow);
            return Some(AltLook {
                id: crate::suelos::FIRST + 6.0,
                mood: vec4(self.layer.min(2) as f32, self.alarm, self.curtain, self.st),
                mood2: vec4(n.x, n.y, glow, 0.0),
                ..base
            });
        }
        Some(AltLook {
            id: crate::suelos::FIRST + 5.0,
            mood: vec4(self.pos.x, self.pos.y, self.r, self.lid),
            mood2: vec4(self.look.x, self.look.y, self.season, self.mad),
            ..base
        })
    }

    pub fn bar(&self) -> (f32, String) {
        let total = 3.0 * self.max + 3.0 * self.nerve_hp();
        let later = (2 - self.layer.min(2)) as f32 * (self.max + self.nerve_hp());
        let (now, sub) = match self.stage {
            Stage::Rise => (self.max + self.nerve_hp(), ""),
            Stage::Fight => (
                self.hp.max(0.0) + self.nerve_hp(),
                if self.lid > 0.6 {
                    "AL OJO"
                } else {
                    "ESPERA A QUE LO ABRA"
                },
            ),
            Stage::Drag => (self.nerve_hp(), ""),
            Stage::Inside => (
                self.nerve
                    .as_ref()
                    .map_or(if self.seed.is_some() { 0.0 } else { self.nerve_hp() }, |n| {
                        n.hp.max(0.0)
                    }),
                if self.seed.is_some() {
                    "TOMA LA SEMILLA"
                } else if self.nerve.is_some() {
                    "ROMPE EL NERVIO"
                } else {
                    ""
                },
            ),
            _ => (0.0, ""),
        };
        let left = if self.stage == Stage::Dream { 0.0 } else { now + later };
        (left / total, sub.to_string())
    }

    fn nerve_hp(&self) -> f32 {
        15.0 * self.k
    }

    /// La semilla, cuando ya se puede tomar.
    pub fn prize(&self) -> Option<Vec2> {
        self.seed
    }

    pub fn targets(&self, v: &mut Vec<Vec2>, _b: Vec2) {
        match self.stage {
            Stage::Fight if self.lid > 0.5 => v.push(self.pupil()),
            Stage::Inside => v.extend(self.nerve.as_ref().map(|n| n.pos)),
            _ => {}
        }
    }

    pub fn touch(&self, p: Vec2, _b: Vec2) -> Option<Blow> {
        match self.stage {
            Stage::Fight => {
                let moon = (0..2).any(|i| {
                    let (q, front) = self.moon_at(i);
                    self.moons[i].gone <= 0.0 && front && q.distance(p) < 15.0 + hitbox()
                });
                (moon || p.distance(self.pos) < self.r * 0.97 + hitbox()).then_some(Blow::Crash)
            }
            Stage::Inside => self
                .nerve
                .as_ref()
                .is_some_and(|n| n.t > 0.6 && n.pos.distance(p) < 26.0 + hitbox())
                .then_some(Blow::Crash),
            _ => None,
        }
    }

    pub fn lights(&self, v: &mut Vec<Light>, _b: Vec2) {
        if let Some(n) = &self.nerve {
            v.push(Light {
                pos: n.pos,
                z: 18.0,
                radius: 150.0,
                color: [vec3(0.5, 1.0, 0.5), vec3(1.0, 0.6, 0.2), vec3(1.0, 0.9, 0.6)][self.layer.min(2)],
                intensity: 0.8 + 0.8 * n.glow,
            });
        }
        if let Some(s) = self.seed {
            v.push(Light {
                pos: s,
                z: 18.0,
                radius: 190.0,
                color: vec3(1.0, 0.85, 0.45),
                intensity: 1.6,
            });
        }
    }
}

impl Game {
    /// Al cambiar de lado no pasa nada de lo que andaba suelto.
    fn gea_wipe(&mut self, g: &mut Gea) {
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        self.hazards.clear();
        self.meteors.clear();
        self.foes.clear();
        self.events.clear();
        self.x.tanks.clear();
        g.vines.clear();
        g.jets.clear();
    }

    pub fn update_gea(&mut self, g: &mut Gea, dt: f32) {
        let b = self.bounds;
        g.t += dt;
        g.st += dt;
        g.hit -= dt;
        let (st, player) = (g.st, self.player);
        let mark = |x: f32| st >= x && st - dt < x;
        let home = vec2((b.x * 0.71).max(b.x - b.y * 0.62), b.y * 0.52);
        let size = b.y * 0.405;
        let go = |g: &mut Gea, s: Stage| {
            g.stage = s;
            g.st = 0.0;
        };
        // la estación se corre despacio, para que se vea cambiar
        let season = if g.stage == Stage::Dream {
            3.0
        } else {
            g.layer.min(2) as f32
        };
        if !g.inside() {
            g.season += (season - g.season).clamp(-dt * 0.8, dt * 0.8);
        }
        match g.stage {
            Stage::Rise => {
                self.invuln = self.invuln.max(0.15);
                if mark(0.02) {
                    self.snd(Sfx::Collapse);
                    self.foes.clear();
                    self.events.clear();
                    self.run.mind.say("YA SE DIO CUENTA DE QUE ESTÁS AHÍ.");
                }
                self.shake = self.shake.max(6.0 * (1.0 - ease(0.6, 3.0, st)));
                if st < 0.75 {
                    self.flash = self.flash.max(0.8 * ease(0.3, 0.75, st));
                    if gen_range(0.0, 1.0) < dt * 60.0 {
                        let q = vec2(gen_range(0.0, b.x), b.y + 4.0);
                        self.parts
                            .spark(q, vec2(0.0, -gen_range(120.0, 320.0)), 0.8, 0.5, Ramp::Lime, 2, false);
                    }
                } else {
                    // el horizonte se curva y se cierra sobre sí mismo
                    let k = ease(0.75, 3.5, st);
                    let k = 1.0 - (1.0 - k).powi(3);
                    g.r = b.y * 9.0 * (1.0 - k) + size * k;
                    let from = vec2(b.x * 0.55, b.y * 0.62 + b.y * 9.0);
                    g.pos = from.lerp(home, k);
                    g.lid = 0.0;
                }
                if mark(3.6) {
                    self.announce("GEA", "EL PLANETA ENTERO TE ESTÁ MIRANDO", Ramp::Lime);
                    self.snd(Sfx::Warning);
                }
                g.lid = ease(3.7, 4.5, st);
                g.look += (dir_or(player - g.pos, Vec2::NEG_X) - g.look) * (1.0 - (-3.0 * dt).exp());
                if st > 4.8 {
                    go(g, Stage::Fight);
                    g.act = Act::Rest;
                    g.at = 0.0;
                }
            }
            Stage::Fight => {
                g.pos = home + vec2(3.0 * (g.t * 0.6).sin(), 5.0 * (g.t * 0.8).cos());
                g.r = size;
                self.fight_gea(g, dt);
                if g.hp <= 0.0 {
                    self.gea_wipe(g);
                    let p = g.pupil();
                    self.boom(p, 12.0, Ramp::Lime);
                    self.push_wave(p, 3.0, 420.0);
                    self.fx.phase(p);
                    self.shake = 14.0;
                    self.slowmo = self.slowmo.max(0.5);
                    self.snd(Sfx::Nova);
                    self.spawn_gems(p - vec2(60.0, 0.0), 16);
                    self.add_score(3000 * (self.run.lap as u64 + 1), p, true);
                    self.banner("SE LE QUEBRÓ LA MIRADA", "TE TRAGA POR LA PUPILA", Ramp::Magenta);
                    go(g, Stage::Drag);
                }
            }
            Stage::Drag => {
                self.invuln = self.invuln.max(0.15);
                let k = ease(0.35, 1.7, st);
                g.mad += (0.9 - g.mad) * (1.0 - (-6.0 * dt).exp());
                g.lid = 1.0 + ease(0.5, 1.9, st);
                g.look *= 1.0 - (3.0 * dt).min(1.0);
                let p = g.pupil();
                self.player += (p - self.player) * (1.0 - (-7.0 * k * dt).exp());
                self.shake = self.shake.max(5.0);
                self.fx.rush = self.fx.rush.max(0.7 * k);
                if mark(0.5) {
                    self.snd(Sfx::Portal);
                }
                if st > 1.95 {
                    self.gea_wipe(g);
                    g.curtain = 1.0;
                    g.nerve = None;
                    g.next = 1.6;
                    self.player = vec2(b.x * 0.16, b.y * 0.5);
                    self.pad.drag_id = None;
                    self.cam.goal = 1.12;
                    let (a, z) = LAYERS[g.layer.min(2)];
                    self.banner(a, z, [Ramp::Lime, Ramp::Fire, Ramp::Gold][g.layer.min(2)]);
                    self.snd(Sfx::Whoosh);
                    go(g, Stage::Inside);
                }
            }
            Stage::Inside => self.inside_gea(g, dt),
            Stage::Out => {
                self.invuln = self.invuln.max(0.15);
                if st < 0.55 {
                    g.curtain = -ease(0.0, 0.5, st);
                    self.player.x = (self.player.x - 260.0 * dt).max(b.x * 0.1);
                } else {
                    if mark(0.55) {
                        self.flash = self.flash.max(0.4);
                        g.pos = home;
                        g.lid = 0.0;
                        g.mad = 0.0;
                        g.nerve = None;
                        self.cam.goal = crate::titanes::Titan::zoom(crate::zonas::Zone::Eden);
                        self.snd(Sfx::Whoosh);
                        self.push_wave(home, 2.6, 400.0);
                    }
                    g.r = size * (0.94 + 0.06 * ease(0.55, 1.2, st));
                    g.pos = home;
                }
                if g.layer >= 3 {
                    if st > 1.2 {
                        self.foes.clear();
                        self.meteors.clear();
                        go(g, Stage::Dream);
                    }
                } else if st > 1.4 {
                    if g.lid <= 0.0 {
                        let (a, z) = if g.layer == 1 {
                            ("OTOÑO", "SE LE CAEN LAS HOJAS, NO LAS GANAS")
                        } else {
                            ("INVIERNO", "LO ÚLTIMO QUE LE QUEDA ES EL FRÍO")
                        };
                        self.banner(a, z, if g.layer == 1 { Ramp::Fire } else { Ramp::Steel });
                    }
                    g.lid = ease(1.4, 2.2, st).max(0.001);
                    if st > 2.4 {
                        g.hp = g.max;
                        g.act = Act::Rest;
                        g.at = 0.0;
                        go(g, Stage::Fight);
                    }
                }
            }
            Stage::Dream => {
                self.invuln = self.invuln.max(0.15);
                g.pos = home + vec2(0.0, 4.0 * (g.t * 0.7).sin());
                g.r = size;
                // te mira una última vez y cierra el ojo
                g.lid = 0.62 * ease(0.0, 0.8, st) * (1.0 - ease(2.4, 3.8, st));
                g.look += (dir_or(player - g.pos, Vec2::NEG_X) * 0.8 - g.look) * (1.0 - (-2.0 * dt).exp());
                if mark(0.5) {
                    self.banner("PRIMAVERA", "GEA VUELVE A SOÑAR", Ramp::Magenta);
                    self.snd(Sfx::Victory);
                    self.run.mind.say("¿ESO ES TODO? ¿LA DEJASTE DORMIR?");
                }
                if gen_range(0.0, 1.0) < dt * 40.0 {
                    let a = gen_range(0.0, TAU);
                    let q = g.pos + Vec2::from_angle(a) * g.r * gen_range(0.2, 1.0);
                    let c = if gen_range(0, 2) == 0 {
                        Ramp::Magenta
                    } else {
                        Ramp::Lime
                    };
                    self.parts
                        .spark(q, Vec2::from_angle(a) * gen_range(10.0, 46.0), 1.3, 0.6, c, 2, true);
                }
                if mark(3.4) {
                    // lo último que te regala antes de dormirse
                    let p = g.pupil() - vec2(g.r * 1.2, 0.0);
                    self.drop_card(p);
                }
                if st > 4.6 {
                    self.land.eden.asleep = g.view(
                        AltLook {
                            id: 0.0,
                            front: Vec4::ZERO,
                            mood: Vec4::ZERO,
                            mood2: Vec4::ZERO,
                            tint: Vec3::ONE,
                            ambient: self.zone_ambient(),
                        },
                        b,
                    );
                    g.done = true;
                }
            }
        }
        self.grow_vines(g, dt);
    }

    fn grow_vines(&mut self, g: &mut Gea, dt: f32) {
        for v in g.vines.iter_mut() {
            if v.warn > 0.0 {
                v.warn -= dt;
                if v.warn <= 0.0 {
                    self.snd(Sfx::Grow);
                }
                continue;
            }
            v.t += dt;
            let k = v.grown();
            let total: f32 = v
                .pts
                .windows(2)
                .map(|w| w[0].truncate().distance(w[1].truncate()))
                .sum();
            let mut left = total * k;
            for w in v.pts.windows(2) {
                let (a, z) = (w[0].truncate(), w[1].truncate());
                let l = a.distance(z);
                if left <= 2.0 {
                    break;
                }
                self.hazards.push(Hazard {
                    a,
                    b: a.lerp(z, (left / l.max(0.1)).min(1.0)),
                    r: w[0].z * 0.8,
                    trap: Trap::Thorn,
                    blow: Blow::Wall,
                    dmg: 5.0,
                });
                left -= l;
            }
        }
        g.vines.retain(|v| v.t < v.hold + 0.45);
    }

    fn fight_gea(&mut self, g: &mut Gea, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let level = g.layer.min(2);
        g.at += dt;
        let at = g.at;
        let mark = |x: f32| at >= x && at - dt < x;
        let mut lid = 1.0;
        let mut mad = 0.10 + 0.16 * level as f32 + 0.5 * (1.0 - g.hp / g.max);
        let mut look = (player - g.pos) / g.r;
        look = look.clamp_length_max(1.0);
        let mut quick = 4.0;
        for m in g.moons.iter_mut() {
            m.ang += dt * 0.62;
            m.gone -= dt;
        }
        let rest = |g: &mut Gea| {
            g.act = Act::Rest;
            g.at = 0.0;
        };
        match g.act {
            Act::Rest => {
                if at > 1.15 - 0.2 * level as f32 {
                    const SCRIPT: [Act; 7] = [
                        Act::Weather,
                        Act::Vines,
                        Act::Gaze,
                        Act::Moon,
                        Act::Weather,
                        Act::Gaze,
                        Act::Vines,
                    ];
                    let fav = match self.run.weak.worst() {
                        Some(Blow::Beam | Blow::Fire | Blow::Bolt) => Some(Act::Gaze),
                        Some(Blow::Wall | Blow::Crash) => Some(Act::Vines),
                        Some(Blow::Rock) => Some(Act::Moon),
                        Some(Blow::Shot | Blow::Read) => Some(Act::Weather),
                        _ => None,
                    };
                    g.act = if g.turn % 4 == 3 {
                        fav.unwrap_or(SCRIPT[g.turn as usize % 7])
                    } else {
                        SCRIPT[g.turn as usize % 7]
                    };
                    g.turn += 1;
                    g.at = 0.0;
                    g.aim = (player - g.pupil()).to_angle();
                    if g.act == Act::Gaze {
                        self.snd(Sfx::LanceWarn);
                    }
                }
            }
            Act::Gaze => {
                mad = mad.max(0.85);
                let from = g.pupil() - vec2(0.05 * g.r, 0.0);
                let want = (player - from).to_angle();
                let off = (want - g.aim + PI).rem_euclid(TAU) - PI;
                let turn = if at < 0.85 {
                    3.0
                } else if at < 1.15 {
                    0.0
                } else {
                    // que alcance el lugar para correrle, aun desde el centro y de lejos
                    0.24 + 0.08 * level as f32
                };
                g.aim += off.clamp(-turn * dt, turn * dt);
                look = Vec2::from_angle(g.aim);
                quick = 12.0;
                let end = from + Vec2::from_angle(g.aim) * 1000.0;
                let ramp = [Ramp::Lime, Ramp::Fire, Ramp::Cyan][level];
                if at < 1.15 {
                    self.beams.push(Beam::now(from, end, 9.0, ramp, true));
                } else if at < 3.0 {
                    if mark(1.151) {
                        self.snd(Sfx::LanceFire);
                        self.shake = self.shake.max(7.0);
                    }
                    self.shake = self.shake.max(2.5);
                    self.beams.push(Beam::now(from, end, 9.0, ramp, false));
                }
                if at > 3.2 {
                    rest(g);
                }
            }
            Act::Vines => {
                // cierra el ojo y empuja raíces
                lid = if at < 0.5 { 1.0 - at * 1.6 } else { 0.16 };
                if mark(0.35) {
                    let n = 3 + level;
                    let gap = gen_range(0, n + 1);
                    for i in 0..=n {
                        if i == gap {
                            continue;
                        }
                        let y = b.y * (0.09 + 0.82 * i as f32 / n as f32);
                        let a = ((y - g.pos.y) / g.r).clamp(-0.92, 0.92).asin();
                        let from = g.pos - vec2(a.cos(), -a.sin()) * g.r * 0.93;
                        g.vines.push(Vine::new(
                            from,
                            vec2(-12.0, y + gen_range(-14.0, 14.0)),
                            0.95 + 0.10 * i as f32,
                            1.7,
                            13.0,
                            7.5,
                        ));
                    }
                }
                if at > 3.3 {
                    rest(g);
                }
            }
            Act::Moon => {
                lid = 0.75;
                for i in 0..2 {
                    if mark(0.35 + 0.75 * i as f32) && g.moons[i].gone <= 0.0 {
                        let (p, _) = g.moon_at(i);
                        g.moons[i].gone = 8.0;
                        let d = dir_or(player - p, Vec2::NEG_X);
                        self.meteors
                            .push(crate::eventos::Meteor::new(p, d * (104.0 + 14.0 * level as f32), 3));
                        self.boom(p, 5.0, Ramp::Steel);
                        self.snd(Sfx::Missile);
                        self.shake = self.shake.max(5.0);
                    }
                }
                if at > 2.2 {
                    rest(g);
                }
            }
            Act::Weather => {
                let p = g.pupil();
                match level {
                    // polen: tres brazos que giran
                    0 => {
                        let gap = 0.13;
                        if at > 0.4 && at < 2.5 && (at / gap).floor() != ((at - dt) / gap).floor() {
                            for k in 0..3 {
                                let a = at * 1.9 + k as f32 * TAU / 3.0;
                                self.enemy_shot(p, Vec2::from_angle(a) * 72.0 * bs, ShotKind::Ember(Ramp::Lime));
                            }
                        }
                    }
                    // hojas: caen en cortina, con un claro que se corre
                    1 => {
                        let gap = 0.16;
                        if at > 0.3 && at < 2.8 && (at / gap).floor() != ((at - dt) / gap).floor() {
                            let hole = 0.5 + 0.34 * (at * 1.7 + g.turn as f32).sin();
                            let u = gen_range(0.0, 1.0f32);
                            if (u - hole).abs() > 0.13 {
                                let q = vec2(b.x * 0.78 * u, -6.0);
                                let c = if gen_range(0, 2) == 0 { Ramp::Fire } else { Ramp::Gold };
                                self.enemy_shot(
                                    q,
                                    vec2(gen_range(-22.0, -4.0), gen_range(64.0, 88.0)) * bs,
                                    ShotKind::Ember(c),
                                );
                            }
                            if gen_range(0, 3) == 0 {
                                let a = (player - p).to_angle() + gen_range(-0.4, 0.4);
                                self.enemy_shot(p, Vec2::from_angle(a) * 84.0 * bs, ShotKind::Ember(Ramp::Red));
                            }
                        }
                    }
                    // agujas de hielo: ráfagas en abanico
                    _ => {
                        for k in 0..4 {
                            if mark(0.45 + 0.55 * k as f32) {
                                let base = (player - p).to_angle();
                                let n = 9;
                                for i in 0..n {
                                    let a = base + (i as f32 - (n - 1) as f32 * 0.5) * 0.17 + 0.085 * (k % 2) as f32;
                                    self.enemy_shot(p, Vec2::from_angle(a) * 132.0 * bs, ShotKind::Needle);
                                }
                                self.snd(Sfx::Split);
                            }
                        }
                    }
                }
                if at > 3.1 {
                    rest(g);
                }
            }
        }
        if g.hit > 0.0 {
            // parpadea del dolor
            lid *= 0.86;
        }
        g.lid += (lid - g.lid) * (1.0 - (-9.0 * dt).exp());
        g.mad += (mad.min(1.0) - g.mad) * (1.0 - (-3.0 * dt).exp());
        g.look += (look - g.look) * (1.0 - (-quick * dt).exp());
    }

    fn inside_gea(&mut self, g: &mut Gea, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let bs = self.bspeed();
        let level = g.layer.min(2);
        let st = g.st;
        let mark = |x: f32| st >= x && st - dt < x;
        g.curtain = 1.0 - ease(0.05, 0.9, st);
        if st < 1.0 {
            self.invuln = self.invuln.max(0.15);
        }
        // techo y piso: ahí no se cabe
        self.player.y = self.player.y.clamp(34.0, b.y - 36.0);
        let calm = if g.nerve.is_some() { 0.35 } else { 0.0 };
        g.alarm += (calm - g.alarm) * (1.0 - (-1.5 * dt).exp());

        // ── lo que pasa en cada capa ──
        g.next -= dt;
        if g.next <= 0.0 && g.seed.is_none() {
            g.next = [1.25, 1.35, 1.5][level] / (1.0 + 0.1 * self.run.climb().min(4.0));
            match level {
                0 | 2 => {
                    // raíces que salen del techo o del piso, una siempre donde estás
                    let up = gen_range(0, 2) == 0;
                    let x = if gen_range(0, 2) == 0 {
                        player.x + 18.0
                    } else {
                        gen_range(0.12, 0.66) * b.x
                    };
                    let (y0, y1) = if up {
                        (10.0, b.y * 0.60)
                    } else {
                        (b.y - 10.0, b.y * 0.40)
                    };
                    g.vines.push(Vine::new(
                        vec2(x + gen_range(-16.0, 16.0), y0),
                        vec2(x - 10.0, y1),
                        0.85,
                        1.1,
                        9.0,
                        8.0,
                    ));
                    if level == 2 {
                        g.vines.push(Vine::new(
                            vec2(x + 96.0, b.y - y0),
                            vec2(x + 80.0, b.y - y1),
                            1.15,
                            1.1,
                            9.0,
                            8.0,
                        ));
                    }
                }
                _ => {
                    for k in 0..2 {
                        let x = if k == 0 { player.x } else { gen_range(0.10, 0.66) * b.x };
                        g.jets.push((x, gen_range(0, 2) == 0, 0.8 + 0.25 * k as f32, 0.85));
                    }
                }
            }
        }
        for j in g.jets.iter_mut() {
            if j.2 > 0.0 {
                j.2 -= dt;
                if j.2 <= 0.0 {
                    self.snd(Sfx::Missile);
                }
            } else {
                j.3 -= dt;
                let h = jet_h(j.3) * b.y * 0.66;
                let (y0, y1) = if j.1 { (0.0, h) } else { (b.y, b.y - h) };
                self.hazards.push(Hazard {
                    a: vec2(j.0, y0),
                    b: vec2(j.0, y1),
                    r: 9.0,
                    trap: Trap::Lava,
                    blow: Blow::Fire,
                    dmg: 8.0,
                });
            }
        }
        g.jets.retain(|j| j.3 > 0.0);

        // ── el nervio ──
        if g.nerve.is_none() && g.seed.is_none() && st > 5.2 {
            let hp = g.nerve_hp();
            g.nerve = Some(Nerve {
                pos: vec2(b.x + 50.0, b.y * 0.5),
                hp,
                max: hp,
                t: 0.0,
                hit: 0.0,
                glow: 0.0,
            });
            self.snd(Sfx::Warning);
            self.shake = self.shake.max(5.0);
        }
        let mut broke = None;
        if let Some(n) = &mut g.nerve {
            n.t += dt;
            n.hit -= dt;
            n.glow = (n.glow - dt * 2.0).max(0.0);
            let goal = vec2(
                b.x * (0.80 + 0.05 * (n.t * 0.7).sin()),
                b.y * (0.5 + 0.24 * (n.t * (0.9 + 0.2 * level as f32)).sin()),
            );
            n.pos += (goal - n.pos) * (1.0 - (-2.2 * dt).exp());
            let p = n.pos;
            let beat = |every: f32| (n.t / every).floor() != ((n.t - dt) / every).floor() && n.t > 1.0;
            match level {
                0 if beat(1.5) => {
                    n.glow = 1.0;
                    for i in 0..12 {
                        let a = i as f32 * TAU / 12.0 + n.t;
                        self.enemy_shot(p, Vec2::from_angle(a) * 66.0 * bs, ShotKind::Ember(Ramp::Lime));
                    }
                }
                1 if beat(1.25) => {
                    n.glow = 1.0;
                    let a = (player - p).to_angle();
                    for s in [-0.30f32, -0.1, 0.1, 0.30] {
                        self.enemy_shot(p, Vec2::from_angle(a + s) * 96.0 * bs, ShotKind::Fire);
                    }
                }
                2 if beat(0.14) => {
                    let a = n.t * 1.4;
                    for s in [0.0, PI] {
                        self.enemy_shot(p, Vec2::from_angle(a + s) * 76.0 * bs, ShotKind::Ember(Ramp::Gold));
                    }
                    n.glow = n.glow.max(0.5);
                }
                _ => {}
            }
            if n.hp <= 0.0 {
                broke = Some(n.pos);
            }
        }
        if let Some(p) = broke {
            g.nerve = None;
            self.gea_wipe(g);
            for k in 0..7 {
                self.boom(p + rand_dir() * gen_range(0.0, 26.0), 6.0 + k as f32, Ramp::Magenta);
            }
            self.parts.burst(p, Ramp::Magenta, 50, 190.0, 0.9);
            self.push_wave(p, 2.8, 400.0);
            self.shake = 13.0;
            self.slowmo = self.slowmo.max(0.5);
            self.snd(Sfx::Nova);
            self.spawn_gems(p, 18);
            self.add_score(2500 * (self.run.lap as u64 + 1), p, true);
            self.run.modules += 3;
            if g.layer >= 2 {
                g.seed = Some(p);
                g.next = 0.0;
                self.banner("LA SEMILLA DEL MUNDO", "TÓMALA", Ramp::Gold);
            } else {
                self.drop_cycle(p);
                self.leave_gea(g);
            }
        }
        // ── la semilla ──
        if let Some(s) = &mut g.seed {
            // viene a ti si no vas por ella
            let late = ease(5.0, 13.0, -g.next);
            let goal = vec2(b.x * (0.62 - 0.42 * late), b.y * 0.5 + 8.0 * (g.t * 1.6).sin());
            let pull = if player.distance(*s) < 90.0 { 0.0 } else { 1.0 };
            *s += (goal - *s) * (1.0 - (-0.9 * pull * dt).exp());
            if player.distance(*s) < 94.0 {
                *s += dir_or(player - *s, Vec2::X) * 120.0 * dt;
            }
            if self.alive && player.distance(*s) < 18.0 {
                let p = *s;
                g.seed = None;
                let up = self.raise_hull();
                self.boom(p, 14.0, Ramp::Gold);
                self.fx.boss_down(p);
                self.push_wave(p, 3.4, 440.0);
                self.flash = 0.8;
                self.snd(Sfx::Fusion);
                self.snd(Sfx::Star);
                self.spawn_gems(p, 30);
                let s = if up { "+1 DE CASCO" } else { "CASCO REPARADO" };
                self.float_text(player - vec2(0.0, 16.0), s, Ramp::Gold);
                if !up {
                    // ya no te cabe otro casco: la semilla da una tarjeta
                    self.drop_card(p);
                }
                self.leave_gea(g);
            }
        }
        if mark(1.4) && self.run.weak.total() > 0 && level == 0 {
            self.run.mind.say("ESTÁS DENTRO DE ALGUIEN. TEN MODALES.");
        }
    }

    fn leave_gea(&mut self, g: &mut Gea) {
        g.layer += 1;
        g.stage = Stage::Out;
        g.st = 0.0;
        g.curtain = 0.0;
        self.snd(Sfx::Collapse);
    }

    pub fn gea_hit(&mut self, g: &mut Gea, p: Vec2, r: f32, dmg: f32) -> bool {
        match g.stage {
            Stage::Fight => {
                for i in 0..2 {
                    let (q, front) = g.moon_at(i);
                    if g.moons[i].gone <= 0.0 && front && q.distance(p) < 17.0 + r {
                        self.parts.burst(p, Ramp::Steel, 2, 60.0, 0.2);
                        return true;
                    }
                }
                let w = (p - g.pos) / g.r;
                if w.length() > 1.0 {
                    return false;
                }
                if g.in_eye(p, r) {
                    let iris = p.distance(g.pupil()) < 0.30 * g.r;
                    g.hp -= dmg * if iris { 1.25 } else { 0.8 };
                    g.hit = 0.06;
                    self.parts
                        .burst(p, if iris { Ramp::Lime } else { Ramp::Cyan }, 3, 80.0, 0.3);
                    if gen_range(0, 6) == 0 {
                        self.snd(Sfx::Hit);
                    }
                    return true;
                }
                // las balas vuelan sobre la superficie hasta donde debería estar el ojo
                if w.x > -0.42 {
                    g.hp -= dmg * 0.18;
                    let c = [Ramp::Lime, Ramp::Fire, Ramp::Steel][g.layer.min(2)];
                    self.parts.burst(p, c, 2, 50.0, 0.25);
                    return true;
                }
                false
            }
            Stage::Inside => {
                let Some(n) = &mut g.nerve else { return false };
                if n.t < 0.5 || n.pos.distance(p) > 31.0 + r {
                    return false;
                }
                n.hp -= dmg;
                n.hit = 0.05;
                self.parts.burst(p, Ramp::Magenta, 3, 80.0, 0.3);
                true
            }
            _ => false,
        }
    }

    pub fn gea_pulse(&mut self, g: &mut Gea, c: Vec2, r0: f32, r1: f32) {
        let near = |p: Vec2| {
            let l = p.distance(c);
            l >= r0 && l < r1
        };
        match g.stage {
            Stage::Fight if g.lid > 0.4 && near(g.pupil()) => {
                g.hp -= 12.0;
                g.hit = 0.2;
            }
            Stage::Inside => {
                if let Some(n) = g.nerve.as_mut().filter(|n| near(n.pos)) {
                    n.hp -= 9.0;
                    n.hit = 0.2;
                }
                // la onda poda lo que toca
                g.vines.retain(|v| !v.pts.iter().any(|q| near(q.truncate())));
            }
            _ => {}
        }
    }

    pub fn draw_gea(&self, g: &Gea, atlas: &Atlas, mats: &Mats) {
        let b = self.bounds;
        let t = self.time;
        let tone = |i: usize| {
            let (hull, trim) = [(0x9fb7a4, 0x9dffb0), (0xc29a72, 0xffb04a), (0xb8c8e0, 0xc8f6ff)][g.layer.min(2)];
            let _ = i;
            Coat {
                hull: Color::from_hex(hull),
                trim: Color::from_hex(trim),
                beat: 0.2,
            }
        };
        if matches!(g.stage, Stage::Fight) || (g.stage == Stage::Out && g.st > 0.6) {
            atlas.begin();
            for i in 0..2 {
                let (p, front) = g.moon_at(i);
                let behind = !front && p.distance(g.pos) < g.r * 0.98;
                if g.moons[i].gone <= 0.0 && !behind {
                    atlas.hull(METEOR_FIRST + g.moons[i].kind, p, t * 0.4 + i as f32, &tone(i));
                }
            }
            atlas.end();
        }
        for j in &g.jets {
            let y = if j.1 { 0.0 } else { b.y };
            if j.2 > 0.0 {
                let k = (1.0 - j.2).clamp(0.0, 1.0);
                if (t * 13.0).fract() < 0.6 {
                    draw_rectangle(
                        (j.0 - 1.0).floor(),
                        b.y * 0.17,
                        2.0,
                        b.y * 0.66,
                        alpha(pal(8), 0.2 + 0.3 * k),
                    );
                }
                disc(vec2(j.0, y), 5.0 + 9.0 * k, pal(9));
            } else {
                let h = jet_h(j.3) * b.y * 0.66;
                let z = if j.1 { h } else { b.y - h };
                let from = if j.1 { -8.0 } else { b.y + 8.0 };
                mats.beasts.lava(vec2(j.0, from), vec2(j.0, z), 13.0, true, t + j.0);
            }
        }
        for v in &g.vines {
            if v.warn > 0.0 {
                if (t * 12.0).fract() < 0.6 {
                    let c = [pal(12), pal(9), pal(18)][g.layer.min(2)];
                    for w in v.pts.windows(2) {
                        dashed(w[0].truncate(), w[1].truncate(), 4.0, t * 30.0, alpha(c, 0.75));
                    }
                }
                continue;
            }
            let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
            for p in &v.pts {
                lo = lo.min(p.truncate() - 26.0);
                hi = hi.max(p.truncate() + 26.0);
            }
            let (lo, hi) = (lo.floor(), hi.ceil());
            let mut q = Pose::new(hi - lo, Vec2::ZERO, t);
            q.p[0] = vec4(0.0, v.grown(), g.layer.min(2) as f32, 1.0);
            for (a, p) in q.pts.iter_mut().zip(&v.pts) {
                *a = vec4(p.x - lo.x, p.y - lo.y, p.z, 0.0);
            }
            mats.beasts.draw(&mats.beasts.root, lo, &q);
        }
        if let Some(n) = &g.nerve {
            let mut q = Pose::new(vec2(190.0, 170.0), vec2(56.0, 85.0), t);
            q.p[0] = vec4(1.0, 1.0, g.layer.min(2) as f32, n.glow);
            q.p[1] = vec4(
                0.25 * wince(n.hit, g.t),
                32.0 * ease(0.0, 0.8, n.t),
                (n.hp / n.max).clamp(0.0, 1.0),
                1.0 - (n.hp / n.max).clamp(0.0, 1.0),
            );
            mats.beasts.draw(&mats.beasts.root, n.pos, &q);
        }
        if let Some(s) = g.seed {
            for k in 0..3 {
                let f = (t * 0.45 + k as f32 / 3.0).fract();
                ring(s, 16.0 + 46.0 * f, alpha(pal(10), 0.6 * (1.0 - f)));
            }
            let mut q = Pose::new(vec2(96.0, 96.0), vec2(48.0, 52.0), t);
            q.p[0] = vec4(2.0, ease(0.0, 1.4, g.st.fract() + 1.0), 0.0, 1.0);
            q.p[1].y = 14.0;
            mats.beasts.draw(&mats.beasts.root, s, &q);
        }
    }
}

fn jet_h(life: f32) -> f32 {
    ease(0.85, 0.70, life) * ease(0.0, 0.20, life)
}
