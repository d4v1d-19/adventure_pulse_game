//! Grietas: realidades alternas que se meten en la nuestra a media partida.
//!
//! Una línea quebrada aparece por la derecha y barre la pantalla. Detrás de ella el universo es
//! otro: otro lugar, otras reglas y otra gente. Lo que estaba pasando de este lado se guarda y
//! vuelve cuando la grieta se cierra. Nada se deforma: es un borde que pasa.
//!
//! Aquí vive el ir y venir. Cada realidad tiene su propio archivo: `guerra.rs`, `deseos.rs`,
//! `dinos.rs`, `trono.rs`, `quieto.rs`, `luz.rs` y `duelo.rs`.

use crate::alterno::*;
use crate::deseos::Night;
use crate::dinos::Dino;
use crate::duelo::Duel;
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::guerra::War;
use crate::juego::*;
use crate::luz::Grid;
use crate::quieto::Still;
use crate::sonido::Sfx;
use crate::trono::Throne;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum World {
    /// Dos flotas en guerra.
    War,
    /// La noche de los deseos: lluvia de estrellas sobre un lago.
    Night,
    /// El meteorito que mató a los dinosaurios nunca llegó.
    Dino,
    /// Aquí el jefe final eres tú.
    Throne,
    /// El tiempo solo camina cuando te mueves.
    Still,
    /// Un mundo de luz donde tu estela encierra.
    Grid,
    /// Dos monstruos se pelean por una ciudad, contigo en medio.
    Duel,
    /// Una hoja de cuaderno. Solo se llega cuando la GRULLA tiene que volver (`deuda.rs`).
    Page,
}

/// Entre dos no hay pausa para mirar: la regla del lugar se lee este rato, y después, si ahí vive
/// una nave que no tienes, lo que hay que hacer para ganársela.
pub const DUO_RULE: f32 = 5.0;

pub const WORLDS: [World; 7] = [
    World::Night,
    World::Grid,
    World::Still,
    World::War,
    World::Dino,
    World::Throne,
    World::Duel,
];

impl World {
    /// El número con que viaja de un jugador al otro: las de siempre, y después la A4.
    pub fn code(self) -> u8 {
        WORLDS.iter().position(|w| *w == self).unwrap_or(WORLDS.len()) as u8
    }

    /// La realidad que nombra ese número.
    pub fn of(k: u8) -> Option<World> {
        let k = k as usize;
        WORLDS.get(k).copied().or((k == WORLDS.len()).then_some(World::Page))
    }
}

impl World {
    /// (número de la realidad, qué cambió ahí)
    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            World::War => ("REALIDAD 1914", "AQUÍ LA GUERRA NUNCA PARÓ"),
            World::Night => ("REALIDAD 11:11", "LA NOCHE DE LOS DESEOS"),
            World::Dino => ("REALIDAD 65 000 000", "EL METEORITO FALLÓ"),
            World::Throne => ("REALIDAD 404", "AQUÍ EL JEFE FINAL ERES TÚ"),
            World::Still => ("REALIDAD 0", "EL TIEMPO CAMINA CONTIGO"),
            World::Grid => ("REALIDAD 1982", "UN MUNDO HECHO DE LUZ"),
            // la escala con la que se miden los temblores
            World::Duel => ("REALIDAD 9.5", "AQUÍ LA TIERRA SE PELEA"),
            World::Page => ("REALIDAD A4", "AQUÍ TODO ESTÁ DOBLADO A MANO"),
        }
    }

    /// La regla, en una línea.
    pub fn rule(self) -> &'static str {
        match self {
            World::War => "ATACA A UNA FLOTA Y LA OTRA PELEARÁ POR TI",
            World::Night => "ALCANZA LA ESTRELLA DORADA Y PIDE UN DESEO",
            World::Dino => "ELLOS TAMBIÉN APRENDIERON A VOLAR",
            World::Throne => "ESOS HÉROES VIENEN POR TI: NO LOS DEJES",
            World::Still => "SI TE QUEDAS QUIETO, TODO SE DETIENE",
            World::Grid => "AQUÍ NO HAY BALAS: ENCIÉRRALOS CON TU ESTELA",
            World::Duel => "SON ENORMES: NO TE QUEDES EN MEDIO",
            World::Page => "LO QUE SE ROMPE AQUÍ NO SE VUELVE A DOBLAR",
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            World::War | World::Dino | World::Duel => Ramp::Fire,
            World::Night => Ramp::Gold,
            World::Throne => Ramp::Red,
            World::Still | World::Page => Ramp::Steel,
            World::Grid => Ramp::Cyan,
        }
    }

    fn id(self) -> f32 {
        match self {
            World::War => WAR,
            World::Night => NIGHT,
            World::Dino => DINO,
            World::Throne => THRONE,
            // debajo de la hoja, un suelo claro
            World::Still | World::Page => STILL,
            World::Grid => GRID,
            World::Duel => crate::suelos::BAY,
        }
    }

    /// Color del borde de la grieta.
    fn tint(self) -> Vec3 {
        match self {
            World::War => vec3(1.0, 0.45, 0.20),
            World::Night => vec3(0.60, 0.55, 1.0),
            World::Dino => vec3(1.0, 0.62, 0.25),
            World::Throne => vec3(1.0, 0.20, 0.30),
            World::Still | World::Page => vec3(0.95, 0.92, 0.85),
            World::Grid => vec3(0.20, 0.85, 1.0),
            World::Duel => vec3(0.55, 0.62, 1.0),
        }
    }

    pub fn ambient(self) -> Vec3 {
        match self {
            World::Throne => vec3(0.42, 0.34, 0.44),
            _ => vec3(0.5, 0.5, 0.6),
        }
    }

    fn pace(self) -> f32 {
        match self {
            World::War => 40.0,
            World::Night => 26.0,
            World::Dino => 46.0,
            World::Throne | World::Duel | World::Page => 0.0,
            World::Still => 30.0,
            World::Grid => 34.0,
        }
    }

    /// Cuánto se aleja la cámara.
    pub fn zoom(self) -> f32 {
        match self {
            // que quepan los dos, y se vea lo chico que eres
            World::Duel => 1.8,
            World::War => 1.32,
            World::Throne => 1.25,
            World::Dino => 1.18,
            World::Night | World::Grid => 1.1,
            World::Still | World::Page => 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Phase {
    #[default]
    Off,
    /// La grieta se anuncia en el borde.
    Warn,
    Open,
    In,
    Close,
}

#[derive(Default)]
pub struct Rift {
    pub world: Option<World>,
    pub phase: Phase,
    /// Segundos en esta etapa.
    pub t: f32,
    /// Dónde va el borde (fracción de pantalla: 1 = a la derecha, 0 = a la izquierda).
    pub edge: f32,
    /// Las que ya salieron en esta vuelta.
    pub seen: Vec<World>,
    pub count: u32,
    /// Tu otra nave, la que cayó allá.
    wreck: Option<Wreck>,
    /// El casco que traías al cruzar: el de tu realidad.
    pub hull: i32,
    /// Lo que quedó de nuestro lado.
    stash: Vec<Foe>,
    stash_events: Vec<ActiveEv>,
    cam: f32,
    pub war: War,
    pub night: Night,
    pub dino: Dino,
    pub throne: Throne,
    pub still: Still,
    pub grid: Grid,
    pub duel: Option<Box<Duel>>,
    /// El golpe que te iba a tirar lo para Volkán: 1 si todavía puede, 2 si lo acaba de hacer.
    pub cover: u8,
    /// Solo para pruebas: obliga a dibujar un terreno.
    pub force: Option<f32>,
    /// Tu otra versión de esta realidad, mientras no te la ganes (`encuentro.rs`).
    pub meet: Option<crate::encuentro::Meet>,
    /// Al llegar había a quién ganarse.
    pub met: bool,
}

/// Tu nave de la otra realidad, cayendo mientras la grieta se cierra.
struct Wreck {
    pos: Vec2,
    vel: Vec2,
    ang: f32,
}

/// Lo que va arriba, en medio, mientras estás del otro lado.
pub struct RiftBar {
    pub name: &'static str,
    pub ramp: Ramp,
    pub fill: Option<f32>,
    pub sub: String,
    /// Quién pelea de tu lado y cuánto aguanta (0..1): va en una barra más angosta.
    pub ally: Option<(&'static str, f32)>,
}

/// Lo que tarda el borde en cruzar la pantalla.
const SWEEP: f32 = 1.7;
const WARN: f32 = 1.5;

impl Rift {
    pub fn on(&self) -> bool {
        self.phase != Phase::Off
    }

    /// La realidad en la que estás parado (cuando ya se abrió).
    pub fn inside(&self) -> Option<World> {
        self.world
            .filter(|_| matches!(self.phase, Phase::In | Phase::Open | Phase::Close))
    }

    pub fn is(&self, w: World) -> bool {
        self.phase == Phase::In && self.world == Some(w)
    }

    /// Naves que pelean de tu lado.
    pub fn friendly(&self, team: u8) -> bool {
        team != 0 && self.war.ally == team && self.world == Some(World::War) && self.on()
    }

    /// Aquí tu nave no dispara como siempre.
    pub fn mute_guns(&self) -> bool {
        matches!(self.world, Some(World::Grid | World::Throne)) && self.phase == Phase::In
    }

    /// Se acabó de golpe (cambio de escenario, fin de la partida): todo a cero menos las que ya
    /// viste.
    pub fn leave(&mut self) {
        *self = Rift {
            seen: std::mem::take(&mut self.seen),
            count: self.count,
            force: self.force,
            ..Default::default()
        };
    }

    pub fn rescale(&mut self, k: Vec2) {
        for f in self.stash.iter_mut() {
            f.ship.pos *= k;
        }
        self.war.rescale(k);
        self.night.rescale(k);
        self.dino.rescale(k);
        self.throne.rescale(k);
        self.grid.rescale(k);
        if let Some(d) = &mut self.duel {
            d.rescale(k);
        }
        if let Some(w) = &mut self.wreck {
            w.pos *= k;
        }
        if let Some(m) = &mut self.meet {
            m.rescale(k);
        }
    }
}

impl Game {
    // ───────────────────────── ir y volver ─────────────────────────

    /// Qué realidad toca: las tranquilas primero, y ninguna se repite hasta que salen todas.
    pub fn next_world(&mut self) -> World {
        if DEBUG {
            // PULSO_GRIETA=n obliga siempre la misma en las pruebas
            if let Some(w) = std::env::var("PULSO_GRIETA")
                .ok()
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| WORLDS.get(n).copied().or((n == 7).then_some(World::Page)))
            {
                return w;
            }
        }
        // la A4 también se abre, mientras su nave siga ahí sin doblar
        let mut all = WORLDS.to_vec();
        // (entre dos, también mientras le falte al otro)
        if self.page_open() || self.mate_folds() {
            all.push(World::Page);
        }
        // las realidades que se apagaron ya no se abren
        let alive = |g: &Game, w: &World| !g.world_dark(*w);
        if all.iter().all(|w| self.rift.seen.contains(w) || !alive(self, w)) {
            self.rift.seen.clear();
        }
        let left: Vec<World> = all
            .into_iter()
            .filter(|w| !self.rift.seen.contains(w) && alive(self, w))
            .collect();
        let first = self.rift.count == 0;
        let pool: Vec<World> = left
            .iter()
            .copied()
            .filter(|w| !first || matches!(w, World::Night | World::Grid | World::Still))
            .collect();
        let v = if pool.is_empty() { left } else { pool };
        if self.rift.count > 0 && v.contains(&World::Duel) && gen_range(0, 100) < 45 {
            return World::Duel;
        }
        v[gen_range(0, v.len())]
    }

    pub fn start_rift(&mut self, w: Option<World>) {
        if self.rift.on() {
            return;
        }
        let w = w.unwrap_or_else(|| self.next_world());
        self.rift.world = Some(w);
        self.rift.phase = Phase::Warn;
        self.rift.t = 0.0;
        self.rift.edge = 1.04;
        self.rift.seen.push(w);
        self.run.known |= 1 << w as u16;
        self.rift.count += 1;
        self.rift.cam = self.cam.goal;
        self.run.mind.blink();
        self.snd(Sfx::Portal);
        self.shake = self.shake.max(4.0);
        self.banner("¡UNA GRIETA!", "ALGO DEL OTRO LADO VIENE PARA ACÁ", w.ramp());
        self.note(&format!("grieta {w:?}"));
    }

    /// Todo lo que haya en `x > front` deja de existir de este lado.
    pub fn sweep_away(&mut self, front: f32) {
        let gone = |p: Vec2| p.x > front;
        let mut dust = Vec::new();
        self.ebullets.retain(|e| {
            if gone(e.pos) {
                dust.push(e.pos);
            }
            !gone(e.pos)
        });
        for p in dust.into_iter().take(12) {
            self.parts.burst(p, Ramp::Steel, 2, 40.0, 0.25);
        }
        self.bullets.retain(|b| !gone(b.pos));
        self.missiles.retain(|b| !gone(b.pos));
        self.beams.retain(|b| !gone((b.a + b.b) * 0.5));
        self.strikes.retain(|s| s.x < front);
        self.meteors.retain(|m| !gone(m.pos));
        self.jellies.retain(|m| !gone(m.pos));
        self.spores.retain(|m| !gone(m.pos));
        self.shards.retain(|m| !gone(m.pos));
        self.nodes.retain(|m| !gone(m.pos));
        self.globs.retain(|m| !gone(m.pos));
        self.pairs.retain(|m| !gone((m.a + m.b) * 0.5));
        self.blocks.retain(|b| b.rect.x + b.rect.w < front);
        self.holes.retain(|m| !gone(m.pos));
        self.capsules.retain(|m| !gone(m.pos));
        let x = &mut self.x;
        x.mines.retain(|m| !gone(m.pos));
        x.fish.retain(|m| !gone(m.pos));
        x.corals.retain(|m| !gone(m.base));
        x.comets.retain(|m| !gone(m.pos));
        x.suns.retain(|m| !gone(m.pos));
        x.plasma.retain(|m| m.x < front);
        x.tanks.retain(|m| !gone(m.pos));
        x.stars.retain(|m| !gone(m.pos));
        let mut k = 0;
        while k < self.foes.len() {
            if gone(self.foes[k].ship.pos) {
                let f = self.foes.swap_remove(k);
                if !f.ship.dead {
                    self.rift.stash.push(f);
                }
            } else {
                k += 1;
            }
        }
    }

    pub fn update_rift(&mut self, dt: f32, pdt: f32) {
        let Some(w) = self.rift.world else {
            self.rift.phase = Phase::Off;
            return;
        };
        let b = self.bounds;
        self.rift.t += dt;
        let t = self.rift.t;
        match self.rift.phase {
            Phase::Warn => {
                if gen_range(0.0, 1.0) < dt * 40.0 {
                    let p = vec2(b.x - 4.0, gen_range(0.0, b.y));
                    self.parts
                        .spark(p, vec2(-gen_range(30.0, 120.0), 0.0), 0.5, 2.0, w.ramp(), 1, true);
                }
                if t > WARN {
                    self.rift.phase = Phase::Open;
                    self.rift.t = 0.0;
                    self.rift.stash_events = std::mem::take(&mut self.events);
                    self.dark_goal = 0.0;
                    self.wind = Vec2::ZERO;
                    self.flare = None;
                    self.lanes.clear();
                    self.pending.clear();
                    self.snd(Sfx::Collapse);
                    let (a, c) = w.title();
                    self.banners.clear();
                    self.banner(a, c, w.ramp());
                    match w {
                        World::War => self.start_war(),
                        World::Night => self.start_night(),
                        World::Dino => self.start_dino(),
                        World::Throne => self.start_throne(),
                        World::Still => self.start_still(),
                        World::Grid => self.start_grid(),
                        World::Duel => self.start_duel(),
                        World::Page => {}
                    }
                }
            }
            Phase::Open => {
                let k = (t / SWEEP).min(1.0);
                self.rift.edge = 1.04 - 1.12 * k * k * (3.0 - 2.0 * k);
                let x = self.rift.edge * b.x;
                self.sweep_away(x);
                self.rift_sparks(x, w.ramp(), dt);
                self.cam.goal = w.zoom();
                self.cam.rate = 0.9;
                if k >= 1.0 {
                    self.rift.hull = self.hull;
                    self.sweep_away(-1000.0);
                    self.rift.phase = Phase::In;
                    self.rift.t = 0.0;
                    self.start_meet(w);
                    if self.duo_on() {
                        self.tip = Some((w.title().1.to_string(), w.rule().to_string(), DUO_RULE));
                    } else {
                        // primero, unos segundos para ver dónde caíste
                        self.begin_gaze(crate::mirada::Sight::Arrival(w));
                    }
                }
            }
            Phase::In => match w {
                World::War => self.update_war(dt),
                World::Night => self.update_night(dt),
                World::Dino => self.update_dino(dt),
                World::Throne => self.update_throne(dt),
                World::Still => self.update_still(dt, pdt),
                World::Grid => self.update_grid(dt),
                World::Duel => self.update_duel(dt),
                // si viniste a ayudar, lo que pasa ahí lo lleva el rescate
                World::Page => self.update_sheet(dt),
            },
            Phase::Close => {
                let k = (t / SWEEP).min(1.0);
                self.rift.edge = 1.04 - 1.12 * k * k * (3.0 - 2.0 * k);
                let x = self.rift.edge * b.x;
                self.rift_sparks(x, w.ramp(), dt);
                self.aim_ship(pdt);
                if let Some(q) = &mut self.rift.wreck {
                    q.vel.y += 60.0 * dt;
                    q.pos += q.vel * dt;
                    q.ang += 2.8 * dt;
                    let ramp = if gen_range(0, 3) == 0 { Ramp::Fire } else { Ramp::Steel };
                    self.parts.spark(q.pos, vec2(20.0, -26.0), 0.7, 1.0, ramp, 2, false);
                }
                // lo de este lado vuelve conforme pasa el borde, y lo del otro se borra
                self.foes
                    .retain(|f| f.ship.pos.x < x || !matches!(f.path, Path::Leave { .. }));
                let p = self.player;
                let mut i = 0;
                while i < self.rift.stash.len() {
                    if self.rift.stash[i].ship.pos.x > x {
                        let mut f = self.rift.stash.swap_remove(i);
                        // nadie reaparece encima de ti
                        if f.ship.pos.distance(p) < f.ship.reach + 46.0 {
                            f.ship.pos.x = p.x + f.ship.reach + 90.0;
                        }
                        self.foes.push(f);
                    } else {
                        i += 1;
                    }
                }
                if k >= 1.0 {
                    let rest = std::mem::take(&mut self.rift.stash);
                    self.foes.extend(rest);
                    self.events = std::mem::take(&mut self.rift.stash_events);
                    self.dark_goal = self.base_dark();
                    self.rift.phase = Phase::Off;
                    self.rift.world = None;
                    self.rift.meet = None;
                    self.spawn_t = self.spawn_t.max(1.6);
                    let (say, n) = if self.rift.wreck.take().is_some() {
                        const FELL: [&str; 3] = [
                            "MURIÓ OTRO TÚ. A MÍ ME INTERESA ESTE.",
                            "ALLÁ YA TE LLORARON. AQUÍ TODAVÍA NO.",
                            "¿CUÁNTOS TÚ TE QUEDAN?",
                        ];
                        (FELL, self.run.fell)
                    } else {
                        const BACK: [&str; 3] = [
                            "TE PERDÍ DE VISTA. ¿DÓNDE ESTABAS?",
                            "OTRA VEZ TE FUISTE. ESE LADO NO ES MÍO.",
                            "HUELES A OTRO UNIVERSO.",
                        ];
                        (BACK, self.rift.count)
                    };
                    let i = (n.max(1) as usize - 1) % say.len();
                    if self.run.mind.voice.is_none() {
                        self.run.mind.say(say[i]);
                    }
                }
            }
            Phase::Off => {}
        }
        self.update_meet(pdt);
    }

    fn rift_sparks(&mut self, x: f32, ramp: Ramp, dt: f32) {
        let n = (dt * 90.0).ceil() as usize;
        for _ in 0..n {
            let p = vec2(x + gen_range(-6.0, 6.0), gen_range(0.0, self.bounds.y));
            self.parts.spark(
                p,
                vec2(gen_range(20.0, 90.0), gen_range(-20.0, 20.0)),
                gen_range(0.2, 0.6),
                2.0,
                ramp,
                1,
                gen_range(0, 3) == 0,
            );
        }
        if gen_range(0.0, 1.0) < dt * 8.0 {
            let c = self.rift.world.map_or(Vec3::ONE, |w| w.tint());
            self.flash_light(vec2(x, gen_range(0.0, self.bounds.y)), c, 120.0, 1.6, 0.25);
        }
    }

    /// Terminó lo que había que hacer del otro lado: premio y de vuelta a casa.
    pub fn close_rift(&mut self, prize: bool) {
        if self.rescue_holds(prize) {
            return;
        }
        self.note(&format!("se cierra la grieta, premio={prize} s={:.0}", self.rift.t));
        if self.rift.phase != Phase::In {
            return;
        }
        self.rift.phase = Phase::Close;
        self.rift.t = 0.0;
        self.rift.edge = 1.04;
        self.cam.goal = self.rift.cam;
        self.cam.rate = 0.9;
        self.beams.clear();
        self.lanes.clear();
        self.ebullets.clear();
        // lo que pasó allá se queda allá: vuelves con el casco que traías, salvo que hayas ganado
        let whole = self.rift.hull.min(self.hull_max);
        if self.hull < whole {
            self.hull = whole;
            self.float_text(self.player + vec2(0.0, -12.0), "CASCO COMO ANTES", Ramp::Lime);
            self.snd(Sfx::Repair);
        }
        for f in self.foes.iter_mut() {
            if !matches!(f.path, Path::Leave { .. }) {
                f.path = Path::Leave {
                    vel: vec2(-150.0, gen_range(-20.0, 20.0)),
                };
            }
        }
        self.invuln = self.invuln.max(1.0);
        self.snd(Sfx::Portal);
        if prize {
            let p = self.player + vec2(60.0, 0.0);
            self.drop_card(p.min(self.bounds - 30.0));
            self.spawn_gems(p, 26);
            self.add_score(4000 * (self.run.lap as u64 + 1), p, true);
        }
    }

    /// Te quedaste sin casco del otro lado. El que cae es tu otro tú: la grieta se cierra sin
    /// premio y en tu realidad sigues, con un casco menos que al cruzar.
    pub fn fall_between(&mut self) {
        self.rescue_fell();
        let p = self.player;
        let ramp = self.rift.world.map_or(Ramp::Steel, |w| w.ramp());
        self.rift.hull = (self.rift.hull - 1).max(1);
        self.hull = self.rift.hull;
        self.run.fell += 1;
        self.rift.wreck = Some(Wreck {
            pos: p,
            vel: vec2(-34.0, -46.0),
            ang: 0.0,
        });
        self.close_rift(false);
        self.invuln = 4.0;
        self.slowmo = self.slowmo.max(0.8);
        self.flash = self.flash.max(0.6);
        self.snd(Sfx::Death);
        for k in 0..4 {
            self.boom(p + rand_dir() * gen_range(2.0, 14.0), 5.0 + k as f32 * 2.0, Ramp::Fire);
        }
        self.parts.ring(p, ramp, 60, 170.0, 0.9);
        self.push_wave(p, 1.8, 340.0);
        self.fx.slam();
        self.banners.clear();
        let left = match self.hull {
            1 => "EN LA TUYA TE QUEDA 1 CASCO".to_string(),
            n => format!("EN LA TUYA TE QUEDAN {n} CASCOS"),
        };
        self.banner("CAÍSTE EN OTRA REALIDAD", left, Ramp::Red);
        self.note("cae en otra realidad");
    }

    /// Qué tan lejos está `p` de lo que quema en esta realidad dentro de `t` segundos. Solo lo usa
    /// el piloto de pruebas.
    pub fn rift_gap(&self, p: Vec2, t: f32) -> f32 {
        if self.rift.phase != Phase::In {
            return f32::MAX;
        }
        let mut d = match self.rift.world {
            Some(World::Night) => self.rift.night.gap(p, t),
            Some(World::Grid) => self.rift.grid.gap(p, t),
            _ => f32::MAX,
        };
        if self.rift_touch(p).is_some() {
            d = 0.0;
        } else if d > 7.0
            && (0..8).any(|k| {
                self.rift_touch(p + Vec2::from_angle(k as f32 * TAU / 8.0) * 9.0)
                    .is_some()
            })
        {
            d = 7.0;
        }
        d
    }

    // ───────────────────────── golpes ─────────────────────────

    /// ¿La bala en `p` le pegó a algo de la otra realidad?
    pub fn rift_hit(&mut self, p: Vec2, r: f32, dmg: f32, vel: Vec2) -> bool {
        match self.rift.world.filter(|_| self.rift.phase == Phase::In) {
            Some(World::War) => self.war_hit(p, r, dmg),
            Some(World::Night) => self.night_hit(p, r),
            Some(World::Dino) => self.dino_hit(p, r, dmg, vel),
            Some(World::Duel) => self.duel_hit(p, r, dmg),
            _ => false,
        }
    }

    pub fn rift_touch(&self, p: Vec2) -> Option<Blow> {
        match self.rift.world.filter(|_| self.rift.phase == Phase::In)? {
            World::War => self.war_touch(p),
            World::Night => self.night_touch(p),
            World::Dino => self.dino_touch(p),
            World::Duel => self.duel_touch(p),
            _ => None,
        }
    }

    pub fn rift_targets(&self, v: &mut Vec<Vec2>) {
        if self.rift.phase != Phase::In {
            return;
        }
        match self.rift.world {
            Some(World::War) => self.war_targets(v),
            Some(World::Dino) => self.dino_targets(v),
            Some(World::Duel) => self.duel_targets(v),
            _ => {}
        }
    }

    pub fn rift_pulse(&mut self, c: Vec2, r0: f32, r1: f32) {
        if self.rift.phase != Phase::In {
            return;
        }
        match self.rift.world {
            Some(World::War) => self.war_pulse(c, r0, r1),
            Some(World::Dino) => self.dino_pulse(c, r0, r1),
            Some(World::Throne) => self.throne_pulse(c, r0, r1),
            Some(World::Grid) => self.grid_pulse(c, r0, r1),
            Some(World::Duel) => self.duel_pulse(c, r0, r1),
            _ => {}
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// ¿Se dibuja esta realidad? Durante el barrido, solo lo que está de su lado del borde.
    pub fn rift_side(&self, x: f32) -> bool {
        match self.rift.phase {
            Phase::In => true,
            Phase::Open => x > self.rift.edge * self.bounds.x,
            Phase::Close => x < self.rift.edge * self.bounds.x,
            _ => false,
        }
    }

    pub fn draw_rift_ground(&self) {
        match self.rift.inside() {
            Some(World::War) => self.draw_war_back(),
            Some(World::Night) => self.draw_night_back(),
            Some(World::Dino) => self.draw_dino_back(),
            Some(World::Grid) => self.draw_grid_back(),
            _ => {}
        }
        if self.rift.phase == Phase::Warn {
            // la rajadura que crece en el borde
            let b = self.bounds;
            let k = (self.rift.t / WARN).min(1.0);
            let c = ramp_color(self.rift.world.map_or(Ramp::Steel, |w| w.ramp()), 0.9);
            let mut prev = vec2(b.x - 2.0, b.y * (0.5 - 0.5 * k));
            let n = 18;
            for i in 1..=n {
                let u = i as f32 / n as f32;
                let y = b.y * (0.5 + (u - 0.5) * k);
                let x = b.x - 5.0 - 6.0 * ((i * 7 % 5) as f32 / 5.0) * k + (self.time * 50.0 + i as f32 * 3.0).sin();
                let q = vec2(x, y);
                crate::dibujo::line(prev, q, 3.0, alpha(c, 0.5));
                crate::dibujo::line(prev, q, 1.0, WHITE);
                prev = q;
            }
        }
    }

    pub fn draw_rift(&self, atlas: &Atlas, mats: &Mats) {
        match self.rift.inside() {
            Some(World::War) => self.draw_war(),
            Some(World::Night) => self.draw_night(),
            Some(World::Dino) => self.draw_dino(atlas, mats),
            Some(World::Duel) => self.draw_duel(mats),
            Some(World::Throne) => self.draw_throne(atlas),
            Some(World::Grid) => self.draw_grid(),
            _ => {}
        }
        if let Some(w) = self.rift.wreck.as_ref().filter(|w| self.rift_side(w.pos.x)) {
            atlas.draw(crate::juego::PLAYER_ID, w.pos, w.ang, Color::new(0.45, 0.42, 0.50, 1.0));
        }
    }

    /// Textos que van dentro de la escena.
    pub fn draw_rift_labels(&self, txt: &Txt, mats: &Mats) {
        match self.rift.inside() {
            Some(World::Night) => self.draw_night_labels(txt),
            Some(World::Throne) => self.draw_throne_labels(txt, mats),
            Some(World::Duel) => self.draw_duel_labels(txt),
            _ => {}
        }
    }

    pub fn rift_bar(&self) -> Option<RiftBar> {
        let w = self.rift.inside()?;
        let r = &self.rift;
        let mut bar = RiftBar {
            name: w.title().0,
            ramp: w.ramp(),
            fill: None,
            sub: String::new(),
            ally: None,
        };
        if r.phase != Phase::In {
            return Some(bar);
        }
        match w {
            World::War => {
                if let Some((hp, max)) = self.war_bar() {
                    bar.name = "LA NAVE INSIGNIA";
                    bar.fill = Some(hp / max.max(1.0));
                }
            }
            World::Dino => {
                if let Some((k, sub)) = r.dino.volkan.as_ref().and_then(|v| v.bar()) {
                    bar.name = "VOLKÁN";
                    bar.fill = Some(k);
                    bar.sub = sub.into();
                } else if r.dino.king() {
                    bar.name = "TIRANOSAURIO REY";
                    bar.sub = "INMUNE A LAS BALAS".into();
                }
            }
            World::Throne => {
                // aquí la barra de arriba es la tuya
                bar.name = "TÚ, EL JEFE FINAL";
                bar.fill = Some(r.throne.hp / crate::trono::THRONE_HP);
                bar.sub = match r.throne.left() {
                    0 => String::new(),
                    1 => "LES QUEDA 1 VIDA".into(),
                    n => format!("LES QUEDAN {n} VIDAS"),
                };
            }
            World::Still => bar.fill = Some(r.still.progress()),
            World::Grid => {
                bar.fill = Some(r.grid.caught as f32 / crate::luz::QUOTA as f32);
                bar.sub = format!("LUZ PARA {} S", r.grid.left(r.t).ceil() as i32);
            }
            World::Night => {}
            World::Duel => {
                if let Some((k, sub, ally)) = r.duel.as_ref().and_then(|d| d.bar()) {
                    bar.name = "LA HIDRA";
                    bar.ramp = Ramp::Red;
                    bar.fill = Some(k);
                    bar.sub = sub;
                    bar.ally = ally.map(|x| ("VOLKÁN", x));
                }
            }
            World::Page => {
                if let Some((k, sub)) = self.sheet_bar() {
                    bar.fill = Some(k);
                    bar.sub = sub;
                }
            }
        }
        if let Some(x) = &self.run.debt.rescue {
            // viniste a ayudar: arriba va cuánto queda de esta realidad
            bar.name = x.form.world();
            bar.ramp = x.form.ramp();
            bar.fill = Some(x.whole.max(0.0));
            bar.sub = format!(
                "FALLAS COSIDAS {}/{}",
                x.sewn.min(crate::deuda::NEED),
                crate::deuda::NEED
            );
            bar.ally = None;
        }
        Some(bar)
    }

    /// Para pruebas: salta al desenlace de la que esté abierta.
    pub fn debug_rift_end(&mut self) {
        self.rift.war.debug_end();
        self.rift.dino.debug_end();
        self.rift.throne.debug_end();
        self.rift.still.walked = 40.0;
        self.rift.grid.caught = crate::luz::QUOTA;
        if let Some(d) = &mut self.rift.duel {
            d.debug_end();
        }
        if self.rift.is(World::Night) {
            self.rift.t = 34.0;
        }
    }

    /// Para pruebas: abre la que se pida, sin esperar.
    pub fn debug_rift(&mut self, w: World) {
        self.rift.leave();
        self.stage = Stage::Waves;
        self.start_rift(Some(w));
        self.rift.t = 1.2;
    }

    pub fn rift_lights(&self, v: &mut Vec<Light>) {
        match self.rift.inside() {
            Some(World::War) => self.war_lights(v),
            Some(World::Night) => self.night_lights(v),
            Some(World::Dino) => self.dino_lights(v),
            Some(World::Grid) => self.grid_lights(v),
            Some(World::Duel) => self.duel_lights(v),
            _ => {}
        }
    }

    /// Qué dibuja el segundo suelo en este momento, si es que dibuja algo.
    /// Los suelos que se ven, del de abajo al de arriba: el del lugar y, si hay una frontera
    /// cruzando la pantalla, el que viene del otro lado.
    pub fn alt_looks(&self) -> Vec<AltLook> {
        let base = AltLook {
            id: 0.0,
            front: Vec4::ZERO,
            mood: Vec4::ZERO,
            mood2: Vec4::ZERO,
            tint: Vec3::ONE,
            ambient: self.zone_ambient(),
        };
        let b = self.bounds;
        if let Some(id) = self.rift.force {
            let t = self.time;
            let mut l = AltLook { id, ..base };
            if id == NIGHT {
                l.mood = vec4((t * 0.2).sin().max(0.0), 0.64, 0.0, 0.0);
            } else if id == EDEN {
                l.mood.x = 0.5 + 0.5 * (t * 1.4).sin();
            } else if id == CITY {
                l.mood.x = 1.0;
            } else if id == SEA {
                l.mood = vec4(b.x * 0.7, b.y * 0.5, 1.0, 0.0);
            } else if id == WAR {
                l.mood = vec4(b.x * 0.7, b.y * 0.4, (t * 3.0).sin().max(0.0), 0.0);
            } else if id == STILL {
                l.mood = vec4(t, t * 0.1, 0.0, 0.0);
            } else if id == crate::suelos::BAY {
                l.mood = vec4(1.0, 0.0, 0.0, 0.5);
            }
            return vec![l];
        }
        if self.nest.depth > 0 || self.x.pocket > 0.0 {
            return Vec::new();
        }
        let over = self.rift_look().or_else(|| self.memory_look(base));
        match over {
            // lo tapa todo: el de abajo ni se dibuja
            Some(a) if a.front.z == 0.0 => vec![a],
            a => self.zone_look(self.run.zone, base).into_iter().chain(a).collect(),
        }
    }

    /// El lugar que el Corazón te está recordando, con su borde.
    fn memory_look(&self, base: AltLook) -> Option<AltLook> {
        let Some(crate::titanes::Titan::Heart(h)) = self.titan.as_deref() else {
            return None;
        };
        let (z, edge) = h.memory()?;
        let mut l = self.zone_look(z, base)?;
        l.front = if edge < -0.03 {
            Vec4::ZERO
        } else {
            vec4(edge * self.bounds.x, 26.0, 1.0, 1.0)
        };
        Some(l)
    }

    /// El terreno de la otra realidad, con su borde.
    fn rift_look(&self) -> Option<AltLook> {
        let w = self.rift.inside()?;
        let b = self.bounds;
        let x = self.rift.edge * b.x;
        let front = match self.rift.phase {
            Phase::Open => vec4(x, 26.0, 1.0, 1.0),
            Phase::Close => vec4(x, 26.0, -1.0, 1.0),
            _ => Vec4::ZERO,
        };
        let mood = match w {
            World::War => self.rift.war.mood(b),
            World::Night => vec4(self.rift.night.dawn, crate::deseos::SHORE, 0.0, 0.0),
            World::Dino => self.rift.dino.volkan.as_ref().map_or(Vec4::ZERO, |v| v.mood()),
            World::Still => {
                let (h, m) = self.rift.still.hands();
                vec4(m, h, 0.0, 0.0)
            }
            _ => Vec4::ZERO,
        };
        let (mood, mood2) = match self.rift.duel.as_ref().filter(|_| w == World::Duel) {
            Some(d) => d.mood(b),
            None => (mood, Vec4::ZERO),
        };
        Some(AltLook {
            id: w.id(),
            front,
            mood,
            mood2,
            tint: w.tint(),
            ambient: w.ambient(),
        })
    }

    /// Si Gea está despierta (o recién dormida), el suelo es ella.
    fn gea_view(&self, base: AltLook) -> Option<AltLook> {
        match self.titan.as_deref() {
            Some(crate::titanes::Titan::Gea(g)) => g.view(base, self.bounds),
            _ => self.land.eden.asleep.map(|l| {
                // con la cámara cambia el tamaño del mundo, pero ella se queda en su lugar
                let b = self.bounds;
                AltLook {
                    mood: vec4((b.x * 0.71).max(b.x - b.y * 0.62), b.y * 0.52, b.y * 0.405, l.mood.w),
                    ..l
                }
            }),
        }
    }

    /// Los planetas nuevos.
    pub fn zone_look(&self, z: Zone, base: AltLook) -> Option<AltLook> {
        Some(match z {
            Zone::Heart => AltLook {
                id: crate::suelos::ground_id(Zone::Heart)?,
                mood: match self.titan.as_deref() {
                    Some(crate::titanes::Titan::Heart(h)) => h.mood(),
                    // ya se detuvo: no vuelve a latir
                    _ if self.stage == Stage::Clear => vec4(0.0, 1.0, 0.0, 1.0),
                    // antes de verlo ya se oye: la cámara late sola
                    _ => vec4((1.0 - (self.time * 0.9).fract()).powi(4), 0.0, 0.0, 0.0),
                },
                ..base
            },
            Zone::Sea => AltLook {
                id: SEA,
                mood: self
                    .land
                    .sea
                    .vortex
                    .map(|(c, k, _)| (c, k))
                    .or_else(|| self.intro.as_ref()?.whirl(self.bounds))
                    .map_or(Vec4::ZERO, |(c, k)| vec4(c.x, c.y, k, 0.0)),
                ..base
            },
            Zone::City => AltLook {
                id: CITY,
                mood: vec4(
                    (1.0 - self.dark) * self.intro.as_ref().map_or(1.0, |i| i.city()),
                    0.0,
                    0.0,
                    0.0,
                ),
                ..base
            },
            Zone::Eden if z == self.run.zone && self.gea_view(base).is_some() => return self.gea_view(base),
            Zone::Eden => AltLook {
                id: EDEN,
                mood: vec4(
                    if self.land.eden.breathing() {
                        0.5 + 0.5 * self.land.eden.breath
                    } else {
                        0.5 + 0.5 * (self.time * 1.4).sin()
                    },
                    0.0,
                    0.0,
                    0.0,
                ),
                ..base
            },
            Zone::Crystal if self.land.shine > 0.0 => {
                let sun = self.land.sun * self.bounds;
                AltLook {
                    id: crate::suelos::ground_id(Zone::Crystal)?,
                    mood: vec4(self.land.shine, sun.x, sun.y, 1.0),
                    ..base
                }
            }
            z => AltLook {
                id: crate::suelos::ground_id(z)?,
                ..base
            },
        })
    }

    /// Qué tan de día es en el lugar que se ve (0..1).
    pub fn daylight(&self) -> f32 {
        if self.mode == Mode::Title || self.rift.on() {
            return 0.0;
        }
        self.land.shine
    }

    /// Cuánto se ve la imagen como tinta sobre papel.
    pub fn ink(&self) -> f32 {
        if self.rift.force == Some(STILL) {
            return 1.0;
        }
        if self.rift.world != Some(World::Still) {
            return 0.0;
        }
        match self.rift.phase {
            Phase::Open => 1.0 - self.rift.edge.clamp(0.0, 1.0),
            Phase::In => 1.0,
            Phase::Close => self.rift.edge.clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// Velocidad del suelo del otro lado.
    pub fn rift_pace(&self) -> f32 {
        self.rift.inside().map_or(self.run.zone.scroll_speed(), |w| w.pace())
    }
}
