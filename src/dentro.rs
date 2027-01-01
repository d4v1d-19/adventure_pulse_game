//! Niveles dentro de niveles.
//!
//! Un COLOSO es una nave tan grande que en su núcleo cabe una pantalla con tu misma partida.
//! Cuando rompes ese núcleo se abre una brecha: entras, y adentro hay otro nivel, con otra nave
//! más chica adentro, que también tiene un nivel adentro. Al fondo está LA SEMILLA. Al salir,
//! la cámara se aleja sin cortes por todos los niveles hasta el escenario de donde venías, y
//! el coloso revienta desde adentro.
//!
//! El zoom es de verdad continuo: cada nivel se guarda como una foto (`Targets::shots`) y se
//! dibuja dentro del rectángulo que ocupaba el núcleo en la foto del nivel de afuera. Entre un
//! nivel y otro solo cambia la escala, siempre alrededor del punto que no se mueve: nada se
//! tuerce ni deja estela.
//!
//! Con los efectos suaves la cámara no se mueve: se abre (o se cierra) una ventana redonda y del
//! otro lado ya está el otro lugar, a su tamaño (`Nest::iris`).
//!
//! El mismo mecanismo cierra la vuelta: al detener el Corazón, todo lo que cruzaste resulta
//! ser el punto blanco del centro de tu propia nave.

use crate::acontecimientos::*;
use crate::gfx::*;
use crate::jefes::Beam;
use crate::juego::*;
use crate::mejoras::*;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Niveles que hay hacia adentro.
pub const DEPTHS: usize = 3;
/// La foto del final de la vuelta se guarda aparte de las de los niveles.
const LAST: usize = SHOTS - 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trip {
    /// Hacia adentro, un nivel.
    In,
    /// Hacia afuera, todos los niveles de una vez.
    Out,
    /// Hacia afuera de tu propia nave: empieza otra vuelta.
    Ascend,
    /// Caer desde el espacio hasta tu nave: empieza un escenario.
    Arrive,
    /// Salir de la supernova hasta ver la nebulosa que dejó.
    Depart,
}

/// Qué se dibuja en cada cuadro de un viaje.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pane {
    /// Lo que está pasando ahora.
    Live,
    Shot(usize),
    /// El escenario visto desde el espacio.
    Space,
}

/// Cuánto se acerca la cámara en una llegada (y cuánto se aleja al salir de la supernova).
pub const FALL: f32 = 700.0;
/// Segundos que tarda en abrirse la ventana a un lugar nuevo (con los efectos suaves).
const OPEN: f32 = 0.85;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub struct Zoom {
    pub trip: Trip,
    pub t: f32,
    pub len: f32,
}

impl Zoom {
    pub fn k(&self) -> f32 {
        let x = (self.t / self.len).clamp(0.0, 1.0);
        ease(match self.trip {
            // un momento quieto para mirar, y después la caída
            Trip::Arrive => (x - 0.3) / 0.7,
            // sale, y al final se queda quieta para mirar
            Trip::Depart => 1.0 - ((x - 0.03) / 0.6).clamp(0.0, 1.0),
            _ => x,
        })
    }
}

/// Compuerta de energía: dos haces con un hueco que a veces se mueve.
pub struct Valve {
    pub x: f32,
    pub gap: f32,
    pub half: f32,
    pub amp: f32,
    pub t: f32,
}

impl Valve {
    pub fn y(&self) -> f32 {
        self.gap + self.amp * (self.t * 1.5).sin()
    }
}

/// Lo que se queda esperando afuera.
#[derive(Default)]
struct Frozen {
    foes: Vec<Foe>,
    events: Vec<ActiveEv>,
    pickups: Vec<Pickup>,
    cards: Vec<CardDrop>,
    gems: Vec<Gem>,
    x: Extra,
    dark: f32,
}

#[derive(Default)]
pub struct Nest {
    /// En qué nivel estás: 0 es afuera.
    pub depth: usize,
    /// Segundos en este nivel.
    pub t: f32,
    /// Dónde estaba el núcleo en la foto de cada nivel.
    pub rects: [Rect; DEPTHS],
    pub zoom: Option<Zoom>,
    /// Punto de la pantalla (0..1) hacia el que se cae en una llegada, y el mismo punto en el
    /// cuerpo celeste.
    pub pin: Vec2,
    pub ground: Vec2,
    /// Llegada (o salida) de un agujero negro: se calcula rayo por rayo, y en vez de acercarse
    /// mil veces la cámara sube hasta quedar encima.
    pub swoop: bool,
    /// Foto que falta tomar. Mientras tanto la partida espera.
    pub snap: Option<usize>,
    pub taken: bool,
    next: Option<Trip>,
    /// Segundos desde que se abrió la brecha (0 = cerrada).
    pub breach: f32,
    /// Tu nave se encoge al entrar (0..1) y crece al salir (1..0).
    pub shrink: f32,
    pub grow: f32,
    path: (Vec2, Vec2),
    /// Paredes: cuánto se cierran y su dibujo.
    pub amp: f32,
    pub phase: f32,
    pub valves: Vec<Valve>,
    pub seed: Option<Vec2>,
    /// Segundos desde que tomaste la semilla.
    pub got: f32,
    /// Cuenta atrás para que el coloso suelte su botín (después de estallar).
    pub prize: f32,
    frozen: Option<Box<Frozen>>,
}

impl Nest {
    /// ¿Hay algo de esto en marcha? (el jefe espera)
    pub fn busy(&self) -> bool {
        self.depth > 0 || self.zoom.is_some() || self.snap.is_some() || self.taken || self.shrink > 0.0
    }

    /// Tu nave no se ve mientras la cámara sale.
    pub fn hides_player(&self) -> bool {
        self.snap.is_some_and(|k| k != LAST) || self.zoom.as_ref().is_some_and(|z| z.trip == Trip::Out)
    }

    /// Tamaño de tu nave mientras entra o sale.
    pub fn scale(&self) -> f32 {
        if self.shrink > 0.0 {
            1.0 - 0.96 * self.shrink.min(1.0).powf(0.7)
        } else if self.grow > 0.0 {
            1.0 - 0.96 * self.grow.powf(1.4)
        } else {
            1.0
        }
    }

    /// Por dónde sales disparado del coloso.
    pub fn exit_at(&self) -> Vec2 {
        let (a, b) = self.path;
        let k = 1.0 - self.grow.clamp(0.0, 1.0);
        a.lerp(b, 1.0 - (1.0 - k) * (1.0 - k))
    }

    pub fn name(&self) -> &'static str {
        match self.depth {
            1 => "DENTRO DEL COLOSO",
            2 => "DENTRO DE LA NAVE DE ADENTRO",
            _ => "LA SEMILLA",
        }
    }

    /// Color de la energía de cada nivel.
    pub fn tint(&self) -> Vec3 {
        match self.depth {
            0 | 1 => vec3(1.0, 0.42, 0.16),
            2 => vec3(1.0, 0.26, 0.72),
            _ => vec3(0.30, 0.90, 1.0),
        }
    }

    pub fn ramp(&self) -> Ramp {
        [Ramp::Red, Ramp::Fire, Ramp::Magenta, Ramp::Cyan][self.depth.min(DEPTHS)]
    }

    /// Llegada al agujero negro: cuánto subió la cámara (0 de lado, 1 desde arriba) y cuánto se
    /// ve ya el disco de verdad.
    pub fn landing(&self) -> (f32, f32) {
        let x = self.zoom.as_ref().map_or(1.0, |z| (z.t / z.len).clamp(0.0, 1.0));
        (ease((x - 0.36) / 0.50), ease((x - 0.86) / 0.14))
    }

    /// Con los efectos suaves se entra y se sale por una ventana redonda que se abre o se cierra:
    /// qué se ve en ella, su centro y su radio (píxeles virtuales).
    pub fn iris(&self, screen: Vec2, white: Vec2) -> Option<(Pane, Vec2, f32)> {
        let z = self.zoom.as_ref()?;
        let far = |p: Vec2| vec2(p.x.max(screen.x - p.x), p.y.max(screen.y - p.y)).length() + 3.0;
        let span = |p: Vec2, small: f32, k: f32| small + (far(p) - small) * ease(k);
        let left = z.len - z.t;
        match z.trip {
            Trip::Arrive => {
                let p = self.pin * screen;
                Some((Pane::Live, p, span(p, 0.0, 1.0 - left / OPEN)))
            }
            Trip::In => {
                let q = self.rects[self.depth - 1];
                Some((Pane::Live, q.center(), span(q.center(), q.h * 0.5, z.t / z.len)))
            }
            Trip::Depart if !self.swoop => {
                let p = self.pin * screen;
                Some((Pane::Live, p, span(p, 0.0, 1.0 - z.t / 1.6)))
            }
            Trip::Out => {
                let (o, k) = self.step_out();
                let q = self.rects[o];
                Some((Pane::Shot(o + 1), q.center(), span(q.center(), q.h * 0.5, 1.0 - k)))
            }
            Trip::Ascend => Some((Pane::Shot(LAST), white, span(white, 0.0, 1.0 - (z.t - 1.2) / 2.6))),
            _ => None,
        }
    }

    /// Salida suave de los niveles: hacia cuál se sale y cuánto falta (0..1).
    fn step_out(&self) -> (usize, f32) {
        let x = self.zoom.as_ref().map_or(1.0, |z| (z.t / z.len).clamp(0.0, 0.999)) * DEPTHS as f32;
        (DEPTHS - 1 - x as usize, x.fract() * 1.15)
    }

    /// Qué cuadros dibujar durante un viaje: (cuál, dónde, opacidad).
    pub fn view(&self, screen: Vec2, white: Vec2, soft: bool) -> Vec<(Pane, Rect, f32)> {
        let Some(z) = &self.zoom else { return Vec::new() };
        let k = z.k();
        let full = Rect::new(0.0, 0.0, screen.x, screen.y);
        match z.trip {
            // con la ventana, el fondo se queda quieto
            Trip::Arrive if soft => vec![(Pane::Space, full, 1.0)],
            Trip::In if soft => vec![(Pane::Shot(self.depth - 1), full, 1.0)],
            Trip::Ascend if soft => vec![(Pane::Live, full, 1.0)],
            Trip::Out if soft => match self.step_out().0 {
                0 => vec![(Pane::Live, full, 1.0)],
                o => vec![(Pane::Shot(o), full, 1.0)],
            },
            Trip::Arrive if self.swoop => vec![(Pane::Space, full, 1.0), (Pane::Live, full, self.landing().1)],
            // afuera se ve por la ventana redonda, que crece encima
            Trip::Depart if self.swoop => vec![(Pane::Live, full, 1.0)],
            Trip::In => {
                let d = self.depth - 1;
                frames(&self.rects[d..=d], screen, k)
                    .into_iter()
                    .map(|(i, r)| match i {
                        0 => (Pane::Shot(d), r, 1.0),
                        _ => (Pane::Live, r, (z.t / (z.len * 0.3)).min(1.0)),
                    })
                    .collect()
            }
            Trip::Depart if soft => vec![(Pane::Space, full, 1.0)],
            Trip::Out => {
                let n = DEPTHS as f32;
                frames(&self.rects, screen, n * (1.0 - k))
                    .into_iter()
                    .map(|(i, r)| (if i == 0 { Pane::Live } else { Pane::Shot(i) }, r, 1.0))
                    .collect()
            }
            Trip::Ascend => {
                // el punto blanco mide un píxel: adentro cabe la pantalla entera
                let h = screen.y / screen.x;
                let p = white.floor();
                let r = Rect::new(p.x, p.y + (1.0 - h) * 0.5, 1.0, h);
                frames(&[r], screen, 1.0 - k)
                    .into_iter()
                    .map(|(i, q)| (if i == 0 { Pane::Live } else { Pane::Shot(LAST) }, q, 1.0))
                    .collect()
            }
            Trip::Arrive | Trip::Depart => {
                let u = FALL.powf(k) / FALL;
                let f = self.pin * screen;
                let q = Rect::new(f.x * (1.0 - u), f.y * (1.0 - u), screen.x * u, screen.y * u);
                // de cerca, el terreno de verdad reemplaza al del espacio
                let a = ((u - 0.1) / 0.5).clamp(0.0, 1.0);
                vec![(Pane::Space, full, 1.0), (Pane::Live, q, a * a * (3.0 - 2.0 * a))]
            }
        }
    }
}

/// Cámara que atraviesa niveles anidados. `rects[i]` es dónde está el nivel `i + 1` dentro del
/// nivel `i`; `z` es en qué nivel está la cámara (con decimales entre uno y otro). Devuelve qué
/// niveles se ven y en qué rectángulo de la pantalla, del más grande al más chico.
pub fn frames(rects: &[Rect], screen: Vec2, z: f32) -> Vec<(usize, Rect)> {
    let n = rects.len();
    let j = (z.max(0.0).floor() as usize).min(n);
    let mut cur = Rect::new(0.0, 0.0, screen.x, screen.y);
    if j < n {
        let r = rects[j];
        let a = r.w / screen.x;
        let s = (1.0 / a).powf(z - j as f32);
        // el punto que no se mueve: donde el nivel de adentro y el de afuera coinciden
        let f = r.point() / (1.0 - a);
        let p = f * (1.0 - s);
        cur = Rect::new(p.x, p.y, screen.x * s, screen.y * s);
    }
    let mut out = vec![(j, cur)];
    for k in j..n {
        let u = cur.w / screen.x;
        let r = rects[k];
        cur = Rect::new(cur.x + r.x * u, cur.y + r.y * u, r.w * u, screen.y * r.w / screen.x * u);
        out.push((k + 1, cur));
        if cur.w < 0.7 {
            break;
        }
    }
    out
}

/// Cuánto entra la pared en la columna `x` del terreno (0..1). Es la misma cuenta que hace el
/// shader del suelo (`wall` en gfx.rs): por eso lo que ves es lo que te frena.
pub fn cave_wall(x: f32, ph: f32) -> f32 {
    let k = TAU / SCROLL_WRAP;
    0.5 + 0.26 * (x * k * 31.0 + ph).sin()
        + 0.15 * (x * k * 69.0 + ph * 1.7).sin()
        + 0.09 * (x * k * 161.0 + ph * 2.3).sin()
}

/// ¿Pasó un múltiplo de `step` (desde `from`) en este cuadro?
fn every(t: f32, dt: f32, step: f32, from: f32) -> bool {
    t >= from && ((t - from) / step).floor() != ((t - dt - from) / step).floor()
}

impl Game {
    // ───────────────────────── el coloso ─────────────────────────

    pub fn colossus(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Colossus)
    }

    /// Llega un coloso (o la nave que hay dentro de él).
    pub fn spawn_colossus(&mut self) {
        let b = self.bounds;
        let d = self.nest.depth as u32;
        let mut root = colossus(self.run.tier(), d);
        scale_hp(&mut root, self.run.toughness());
        let theme = Theme {
            ramp: [Ramp::Fire, Ramp::Magenta, Ramp::Cyan][d.min(2) as usize],
            hull: pal([22, 31, 23][d.min(2) as usize]),
            accent: pal([9, 28, 18][d.min(2) as usize]),
        };
        let mut s = Ship::new(root, Class::Common, theme, vec2(b.x + 130.0, b.y * 0.5));
        s.spawn = 0.0;
        s.boss = Some("COLOSO".into());
        let at = vec2(b.x * 0.71, b.y * 0.5);
        self.note("llega un coloso");
        self.nest.breach = 0.0;
        self.foes.push(Foe::new(
            s,
            Path::Post {
                at,
                stay: 1.0e9,
                exit: Vec2::ZERO,
                spin: 0.05,
            },
            Role::Colossus,
        ));
        self.shake = self.shake.max(4.0);
        self.snd(Sfx::Grow);
    }

    /// ¿Hace falta guardar una copia del cuadro?
    pub fn wants_echo(&self) -> bool {
        self.colossus().is_some() || self.nest.snap.is_some() || self.nest.zoom.is_some() || self.maw_hole().is_some()
    }

    /// La pantalla del núcleo: misma forma que tu pantalla, en chiquito.
    pub fn core_screen(&self) -> Option<Rect> {
        let f = self.colossus()?;
        let b = self.bounds;
        let r = f.ship.root.r * 0.94;
        let w = (2.0 * r * b.x / b.length()).round();
        let h = w * b.y / b.x;
        let p = f.ship.pos.floor();
        Some(Rect::new((p.x - w * 0.5).round(), (p.y - h * 0.5).round(), w, h))
    }

    pub fn open_breach(&mut self) {
        if self.nest.breach > 0.0 {
            return;
        }
        self.nest.breach = 0.001;
        self.note("se abre un nucleo");
        let Some(p) = self.colossus().map(|f| f.ship.pos) else {
            return;
        };
        self.ebullets.clear();
        self.beams.clear();
        self.slowmo = self.slowmo.max(0.5);
        self.shake = self.shake.max(9.0);
        self.flash = self.flash.max(0.35);
        self.push_wave(p, 3.0, 380.0);
        for k in 0..4 {
            self.boom(p + rand_dir() * gen_range(8.0, 30.0), 6.0 + k as f32, Ramp::Red);
        }
        self.banner("SU NÚCLEO SE ABRIÓ", "ENTRA", Ramp::Cyan);
        self.snd(Sfx::Slam);
    }

    /// La brecha te jala, cada vez más fuerte. Lo llama `update_player`.
    pub fn breach_pull(&mut self, dt: f32) {
        let br = self.nest.breach;
        if br <= 0.0 || self.nest.shrink > 0.0 {
            return;
        }
        let Some((p, r)) = self.colossus().map(|f| (f.ship.pos, f.ship.root.r)) else {
            return;
        };
        let k = ((br - 0.6) * 46.0).clamp(0.0, 270.0);
        self.player += dir_or(p - self.player, Vec2::X) * k * dt;
        if br > 0.7 && self.player.distance(p) < r * 0.62 {
            let Some(q) = self.core_screen() else { return };
            // la nave se encoge hasta quedar justo donde va a aparecer adentro
            self.nest.path = (self.player, q.point() + q.size() * vec2(0.16, 0.5));
            self.nest.shrink = 0.001;
            self.ebullets.clear();
            self.beams.clear();
            self.snd(Sfx::Dive);
        }
    }

    // ───────────────────────── viajes ─────────────────────────

    /// Avanza las transiciones. Devuelve `true` si el resto del mundo tiene que esperar.
    pub fn update_nest(&mut self, dt: f32, pdt: f32) -> bool {
        if self.nest.snap.is_some() {
            return true;
        }
        if self.nest.prize > 0.0 {
            self.nest.prize -= dt;
            if self.nest.prize <= 0.0 {
                let p = self.nest.path.0;
                self.drop_card(p);
                self.drop_cycle(p + vec2(0.0, 26.0));
            }
        }
        if std::mem::take(&mut self.nest.taken) {
            match self.nest.next.take() {
                Some(Trip::In) => self.go_in(),
                Some(Trip::Out) => self.go_out(),
                Some(Trip::Ascend) => self.ascend(),
                Some(Trip::Arrive | Trip::Depart) | None => {}
            }
        }
        if let Some(z) = &mut self.nest.zoom {
            z.t += pdt;
            let hurry = self.orden.pulso || self.orden.arrastre.length() > 1.0 || self.orden.dir != Vec2::ZERO;
            if z.trip == Trip::Arrive && hurry {
                // si ya la viste, apúrala
                z.t += pdt * 2.5;
            }
            let trip = z.trip;
            if z.t >= z.len {
                self.nest.zoom = None;
                self.landed(trip);
            }
            if trip != Trip::In {
                return true;
            }
        }
        if self.nest.shrink > 0.0 {
            self.nest.shrink += pdt / 0.55;
            let k = self.nest.shrink.min(1.0);
            let (a, b) = self.nest.path;
            self.player = a.lerp(b, k * k * (3.0 - 2.0 * k));
            self.update_world(dt * 0.2, pdt * 0.2);
            if self.nest.shrink >= 1.0 {
                self.nest.snap = Some(self.nest.depth);
                self.nest.next = Some(Trip::In);
            }
            return true;
        }
        if self.nest.breach > 0.0 {
            self.nest.breach += dt;
        }
        false
    }

    fn go_in(&mut self) {
        let d = self.nest.depth;
        let Some(r) = self.core_screen() else {
            self.nest = Nest::default();
            return;
        };
        self.nest.rects[d] = r;
        if d == 0 {
            // el escenario se congela tal como está y vuelve al salir
            self.nest.frozen = Some(Box::new(Frozen {
                foes: std::mem::take(&mut self.foes),
                events: std::mem::take(&mut self.events),
                pickups: std::mem::take(&mut self.pickups),
                cards: std::mem::take(&mut self.cards),
                gems: std::mem::take(&mut self.gems),
                x: std::mem::take(&mut self.x),
                dark: self.dark_goal,
            }));
        }
        self.clear_inside();
        self.cam.goal = 1.0;
        self.nest.depth = d + 1;
        self.note("entra un nivel");
        self.nest.t = 0.0;
        self.nest.breach = 0.0;
        self.nest.shrink = 0.0;
        self.nest.phase = gen_range(0.0, TAU);
        self.nest.amp = 34.0;
        self.nest.seed = None;
        self.nest.got = 0.0;
        self.nest.zoom = Some(Zoom {
            trip: Trip::In,
            t: 0.0,
            len: if self.fx.soft { 1.0 } else { 1.7 },
        });
        self.player = self.bounds * vec2(0.16, 0.5);
        self.pvel = Vec2::ZERO;
        self.pad.drag_id = None;
        self.line_up();
        self.slowmo = 0.0;
        self.scroll_speed = 150.0;
        self.dark_goal = if d + 1 == DEPTHS { 0.42 } else { 0.0 };
        self.run.mind.blink();
        self.banners.clear();
        match d {
            0 => self.run.mind.say("ADENTRO HAY ESPACIO. SIEMPRE HAY ESPACIO ADENTRO."),
            1 => self.run.mind.say("¿HASTA DÓNDE CREES QUE LLEGA?"),
            _ => self.run.mind.say("HASTA AQUÍ. AL FONDO DE TODO ESTÁS TÚ."),
        }
    }

    fn clear_inside(&mut self) {
        self.foes.clear();
        self.events.clear();
        self.x = Extra::default();
        self.pickups.clear();
        self.cards.clear();
        self.gems.clear();
        self.ebullets.clear();
        self.bullets.clear();
        self.missiles.clear();
        self.beams.clear();
        self.strikes.clear();
        self.meteors.clear();
        self.jellies.clear();
        self.shards.clear();
        self.nodes.clear();
        self.globs.clear();
        self.pairs.clear();
        self.spores.clear();
        self.blocks.clear();
        self.holes.clear();
        self.capsules.clear();
        self.pending.clear();
        self.parts.list.clear();
        self.rings.clear();
        self.waves.clear();
        self.texts.clear();
        self.nest.valves.clear();
        self.flare = None;
        self.wind = Vec2::ZERO;
    }

    fn go_out(&mut self) {
        self.clear_inside();
        if let Some(f) = self.nest.frozen.take() {
            self.foes = f.foes;
            self.events = f.events;
            self.pickups = f.pickups;
            self.cards = f.cards;
            self.gems = f.gems;
            self.x = f.x;
            self.dark_goal = f.dark;
        }
        self.nest.depth = 0;
        self.nest.zoom = Some(Zoom {
            trip: Trip::Out,
            t: 0.0,
            len: 4.6,
        });
        self.dark = self.dark_goal;
        self.shake = 0.0;
        self.flash = 0.0;
        self.scroll_speed = 14.0;
        if let Some(p) = self.colossus().map(|f| f.ship.pos) {
            self.player = p;
        }
        self.snd(Sfx::Dive);
    }

    /// Llegada a un escenario: se ve entero desde el espacio y la cámara cae hasta tu nave.
    pub fn arrive(&mut self) {
        self.nest = Nest::default();
        let soft = self.fx.soft;
        if self.in_hole() {
            self.nest.swoop = true;
            // de lado, el agujero se ve a la derecha
            self.nest.pin = vec2(0.64, 0.5);
            self.nest.zoom = Some(Zoom {
                trip: Trip::Arrive,
                t: 0.0,
                len: if soft { 4.4 } else { 6.0 },
            });
            let b = self.bounds;
            self.player = b * 0.5 - vec2(b.y * 0.30, 0.0);
            self.pvel = Vec2::ZERO;
            self.aim = PI;
            self.line_up();
            self.cam.zoom = 4.0 / 3.0;
            self.cam.goal = 4.0 / 3.0;
            self.invuln = 0.0;
            self.snd(Sfx::Whoosh);
            return;
        }
        let ground = match self.run.zone {
            // en el mundo anillo hay que caer sobre el anillo
            Zone::Station => Vec2::from_angle(gen_range(2.6, 3.7)) * 0.87,
            Zone::Nova => self.nova_ground(),
            _ => Vec2::from_angle(gen_range(2.2, 4.0)) * gen_range(0.35, 0.6),
        };
        self.nest.ground = ground;
        // el cuerpo se ve a la derecha del centro; el punto de caída queda donde toca
        let r = self.screen.y * 0.36;
        let at = if self.in_nova() { 0.71 } else { 0.67 };
        self.nest.pin = (self.screen * vec2(at, 0.5) + ground * r) / self.screen;
        if self.in_nova() {
            self.place_star(self.nest.pin.x);
        }
        self.nest.zoom = Some(Zoom {
            trip: Trip::Arrive,
            t: 0.0,
            len: if soft { 3.2 } else { 4.4 },
        });
        self.player = self.bounds * vec2(0.2, 0.5);
        self.pvel = Vec2::ZERO;
        self.line_up();
        self.cam.zoom = if soft { 1.0 } else { 2.0 };
        self.cam.goal = self.cam.zoom;
        self.invuln = 0.0;
        self.snd(Sfx::Whoosh);
    }

    /// Fin de la vuelta: la cámara sale por el punto blanco de tu propia nave.
    pub fn begin_ascend(&mut self) {
        self.nest = Nest::default();
        self.nest.snap = Some(LAST);
        self.nest.next = Some(Trip::Ascend);
    }

    fn ascend(&mut self) {
        self.clear_inside();
        self.next_lap();
        self.dark = 0.0;
        self.dark_goal = 0.0;
        self.warp = 0.0;
        self.shake = 0.0;
        self.flash = 0.0;
        self.heat = 0.0;
        self.scroll_speed = 40.0;
        self.player = (self.bounds * vec2(0.4, 0.56)).floor();
        self.bank = 0.0;
        self.invuln = 0.0;
        self.line_up();
        self.nest.zoom = Some(Zoom {
            trip: Trip::Ascend,
            t: 0.0,
            len: 7.0,
        });
        self.run
            .mind
            .say("TODO LO QUE CRUZASTE CABÍA EN EL PUNTO BLANCO DE TU NAVE.");
        self.snd(Sfx::Dive);
    }

    fn landed(&mut self, trip: Trip) {
        match trip {
            Trip::In => {
                self.invuln = self.invuln.max(1.2);
                let (a, b) = match self.nest.depth {
                    1 => ("ESTÁS ADENTRO", "BUSCA EL NÚCLEO DE ESTA NAVE"),
                    2 => ("OTRO NIVEL ADENTRO", "TODO ES MÁS ANGOSTO Y MÁS RÁPIDO"),
                    _ => ("LA SEMILLA", "TÓMALA"),
                };
                let r = self.nest.ramp();
                self.banner(a, b, r);
            }
            Trip::Out => {
                // lo que rompes adentro se cae afuera
                if let Some(i) = self.foes.iter().position(|f| f.role == Role::Colossus) {
                    let s = &self.foes[i].ship;
                    let (p, ang, ramp) = (s.pos, s.ang, s.theme.ramp);
                    let mut dets = Vec::new();
                    s.root.detonations(p, ang, 0.0, ramp, &mut dets);
                    for d in dets.iter_mut() {
                        d.delay = d.delay * 2.6 + gen_range(0.0, 0.25);
                    }
                    self.pending.extend(dets);
                    self.foes[i].ship.dead = true;
                    self.foe_killed(i);
                    self.nest.path = (p, vec2(self.bounds.x * 0.26, p.y));
                }
                self.nest.breach = 0.0;
                self.nest.prize = 2.4;
                self.note("sale del coloso");
                self.nest.grow = 1.0;
                self.invuln = 3.0;
                self.run.mind.blink();
                self.run.mind.say("LO ROMPISTE DESDE ADENTRO. ESO NO LO VI VENIR.");
            }
            Trip::Arrive => {
                self.cam.goal = if self.in_hole() { 4.0 / 3.0 } else { 1.0 };
                self.cam.rate = 1.2;
                self.invuln = self.invuln.max(1.5);
                if self.run.cleared == 0 {
                    self.run.mind.blink();
                }
            }
            Trip::Depart => self.offer_upgrade(),
            Trip::Ascend => {
                self.run.mind.say("¿Y TU NAVE? ¿DÓNDE CREES QUE CABE?");
                self.offer_upgrade();
            }
        }
    }

    // ───────────────────────── adentro ─────────────────────────

    /// Orillas de la cueva en la columna `x` de la pantalla: (techo, piso).
    pub fn cave(&self, x: f32) -> (f32, f32) {
        if self.nest.depth == 0 {
            return (0.0, self.bounds.y);
        }
        let q = x + self.scroll.floor();
        let ph = self.nest.phase;
        (
            (cave_wall(q, ph) * self.nest.amp).floor(),
            self.bounds.y - (cave_wall(q + 2311.0, ph + 2.0) * self.nest.amp).floor(),
        )
    }

    pub fn update_inside(&mut self, dt: f32, pdt: f32) {
        let d = self.nest.depth;
        let dive = self.nest.zoom.is_some();
        self.nest.t += dt;
        self.run.time += dt;
        self.run.clean += dt;
        let t = self.nest.t;
        let ship = self.colossus().is_some();
        let speed = [0.0, 62.0, 92.0, 12.0][d] * if ship { 0.35 } else { 1.0 };
        self.scroll_speed += (speed - self.scroll_speed) * (1.0 - (-1.6 * dt).exp());
        let amp = if ship { 15.0 } else { [0.0, 66.0, 84.0, 30.0][d] };
        self.nest.amp += (amp - self.nest.amp) * (1.0 - (-0.8 * dt).exp());
        if dive {
            self.invuln = self.invuln.max(0.1);
        }
        if self.alive {
            self.update_player(pdt);
            let (top, bot) = self.cave(self.player.x);
            // la pared frena, no golpea
            if bot - top > 16.0 {
                self.player.y = self.player.y.clamp(top + 6.0, bot - 6.0);
            }
        } else {
            self.over_t += pdt;
            if self.over_t > 2.6 {
                self.enter_over();
                return;
            }
        }
        self.update_world(dt, pdt);
        self.update_valves(dt);
        self.update_events(dt);
        self.update_extra(dt);
        self.update_traps(dt);
        self.cave_bullets();
        if self.alive && !dive {
            self.inside_script(t, dt);
        }
        if self.nest.depth == 0 {
            return;
        }
        self.collisions();
        self.update_mind(dt);
        if self.nest.breach > 0.0 && gen_range(0.0, 1.0) < dt * 40.0 {
            if let Some(p) = self.colossus().map(|f| f.ship.pos) {
                let q = p + rand_dir() * gen_range(60.0, 130.0);
                self.parts.spark(q, (p - q) * 1.4, 0.6, 0.0, Ramp::Cyan, 1, true);
            }
        }
    }

    /// Las balas se apagan contra las paredes.
    fn cave_bullets(&mut self) {
        let mut hits = Vec::new();
        let edge = |g: &Game, p: Vec2| {
            let (t, b) = g.cave(p.x);
            p.y < t || p.y > b
        };
        let dead: Vec<usize> = (0..self.bullets.len())
            .rev()
            .filter(|&i| edge(self, self.bullets[i].pos))
            .collect();
        for i in dead {
            hits.push(self.bullets.swap_remove(i).pos);
        }
        let dead: Vec<usize> = (0..self.ebullets.len())
            .rev()
            .filter(|&i| edge(self, self.ebullets[i].pos))
            .collect();
        for i in dead {
            self.ebullets.swap_remove(i);
        }
        for p in hits {
            self.parts.burst(p, Ramp::Fire, 2, 40.0, 0.2);
        }
    }

    fn update_valves(&mut self, dt: f32) {
        let scroll = self.scroll_speed;
        for v in self.nest.valves.iter_mut() {
            v.t += dt;
            v.x -= scroll * dt;
        }
        self.nest.valves.retain(|v| v.x > -8.0);
        let mut beams = Vec::new();
        for v in &self.nest.valves {
            let (top, bot) = self.cave(v.x);
            let y = v.y();
            // se encienden cuando ya están a la vista
            let warn = v.x > self.bounds.x * 0.9;
            for (a, c) in [(top, y - v.half), (y + v.half, bot)] {
                if c > a {
                    beams.push(Beam::now(vec2(v.x, a), vec2(v.x, c), 2.0, Ramp::Red, warn));
                }
            }
        }
        self.beams.extend(beams);
    }

    fn wall_gun(&mut self, top: bool) {
        let tier = self.run.tier();
        let mut root = Module::new(Part::Core, 6.0);
        let mut gun = Module::new(
            if gen_range(0, 3) == 0 {
                Part::Mortar
            } else {
                Part::Turret
            },
            6.0,
        );
        gun.dist = 10.0;
        root.children.push(gun);
        for s in [-1.0f32, 1.0] {
            let mut a = Module::new(Part::Armor, 4.5);
            a.mount = s * PI * 0.5;
            a.dist = 9.0;
            root.children.push(a);
        }
        root.settle(0, &mut 0, 0.0);
        scale_hp(&mut root, 0.8 + 0.12 * tier);
        let r = self.nest.ramp();
        let theme = Theme {
            ramp: r,
            hull: pal(22),
            accent: pal(RAMPS[r as usize][1]),
        };
        let mut s = Ship::new(root, Class::Common, theme, vec2(self.bounds.x + 14.0, 0.0));
        s.spawn = 0.0;
        s.ang = if top { PI * 0.75 } else { -PI * 0.75 };
        self.foes.push(Foe::new(s, Path::Anchor { top }, Role::Grunt));
    }

    /// Anticuerpos: drones que nadan por el centro.
    fn antibodies(&mut self, n: usize) {
        let b = self.bounds;
        let r = self.nest.ramp();
        let theme = Theme {
            ramp: r,
            hull: pal(21),
            accent: pal(RAMPS[r as usize][1]),
        };
        let y0 = b.y * gen_range(0.42, 0.58);
        for i in 0..n {
            let mut s = Ship::new(drone(), Class::Common, theme, vec2(b.x + 14.0 + i as f32 * 17.0, y0));
            s.spawn = 0.0;
            s.drone = true;
            self.foes.push(Foe::new(
                s,
                Path::Sine {
                    y0,
                    amp: b.y * 0.12,
                    freq: 2.6,
                    speed: -84.0,
                    phase: -(i as f32) * 0.5,
                },
                Role::Drone,
            ));
        }
    }

    fn valve(&mut self, amp: f32) {
        let b = self.bounds;
        self.nest.valves.push(Valve {
            x: b.x + 6.0,
            gap: b.y * gen_range(0.4, 0.6),
            half: 25.0,
            amp,
            t: gen_range(0.0, 4.0),
        });
    }

    fn inside_script(&mut self, t: f32, dt: f32) {
        let b = self.bounds;
        let ship = self.colossus().is_some();
        match self.nest.depth {
            1 if !ship => {
                if every(t, dt, 4.2, 2.0) && t < 14.0 {
                    self.wall_gun(gen_range(0, 2) == 0);
                }
                if every(t, dt, 3.6, 3.4) && t < 13.5 {
                    self.valve(0.0);
                }
                if every(t, dt, 4.8, 4.4) && t < 13.0 {
                    self.antibodies(5);
                }
                if t > 16.5 {
                    self.spawn_colossus();
                    self.run.mind.say("OTRA NAVE. ADENTRO DE LA NAVE.");
                }
            }
            2 if !ship => {
                if every(t, dt, 2.7, 2.0) && t < 12.0 {
                    self.valve(26.0);
                }
                if every(t, dt, 1.7, 2.6) && t < 12.0 {
                    // células: laten y sueltan anillos
                    self.jellies.push(Jelly {
                        pos: vec2(b.x + 10.0, b.y * gen_range(0.36, 0.64)),
                        vel: vec2(-46.0, gen_range(-8.0, 8.0)),
                        t: 0.0,
                        hp: 3.0 + self.run.tier(),
                        hit: 0.0,
                        beat: gen_range(0.8, 2.0),
                    });
                }
                if every(t, dt, 5.0, 4.0) && t < 12.0 {
                    self.antibodies(4);
                }
                if t > 14.0 {
                    self.spawn_colossus();
                }
            }
            3 => {
                if self.nest.seed.is_none() && self.nest.got <= 0.0 {
                    self.nest.seed = Some(b * vec2(0.66, 0.5));
                }
                if let Some(q) = self.nest.seed {
                    // te espera flotando y se acerca sola si tardas
                    let q = q + vec2(-(t - 6.0).max(0.0) * 14.0 * dt, (t * 1.3).cos() * 7.0 * dt);
                    self.nest.seed = Some(q);
                    if q.distance(self.player) < 17.0 || t > 14.0 {
                        self.nest.seed = None;
                        self.nest.got = 0.001;
                        self.take_seed(q);
                    }
                } else {
                    self.nest.got += dt;
                    self.shake = self.shake.max(1.0 + self.nest.got * 2.2);
                    self.nest.amp += dt * 26.0;
                    if gen_range(0.0, 1.0) < dt * 14.0 {
                        let x = gen_range(0.0, b.x);
                        let (top, bot) = self.cave(x);
                        let y = if gen_range(0, 2) == 0 { top } else { bot };
                        self.boom(vec2(x, y), 5.0, Ramp::Fire);
                    }
                    if self.nest.got > 2.4 {
                        self.nest.snap = Some(DEPTHS);
                        self.nest.next = Some(Trip::Out);
                    }
                }
            }
            _ => {}
        }
    }

    fn take_seed(&mut self, q: Vec2) {
        self.apply_upgrade(Upgrade::Regression);
        self.copies.resize(self.copies_wanted(), q);
        self.snd(Sfx::Fusion);
        self.flash = self.flash.max(0.5);
        self.slowmo = self.slowmo.max(0.5);
        self.push_wave(q, 3.0, 300.0);
        self.parts.ring(q, Ramp::Cyan, 40, 150.0, 0.7);
        let more = self.run.regress > 1;
        self.banner(
            "REGRESIÓN",
            if more {
                "UNA COPIA MÁS EN LA FILA"
            } else {
                "TU NAVE LLEVA UNA COPIA, QUE LLEVA OTRA COPIA, QUE LLEVA OTRA"
            },
            Ramp::Cyan,
        );
        self.hull = (self.hull + 1).min(self.hull_max);
    }

    /// Acomoda drones y copias alrededor de la nave, como si ya vinieran volando.
    fn line_up(&mut self) {
        let aim = self.aim;
        let mut q = self.player;
        for (i, c) in self.copies.iter_mut().enumerate() {
            q -= rot(vec2(13.0 * copy_scale(i).max(0.45), 0.0), aim);
            *c = q;
        }
        for (i, o) in self.options.iter_mut().enumerate() {
            *o = self.player + rot(vec2(-8.0, if i % 2 == 0 { -13.0 } else { 13.0 }), aim);
        }
    }

    /// Cuántas copias de tu nave te siguen.
    pub fn copies_wanted(&self) -> usize {
        if self.run.regress == 0 {
            0
        } else {
            (2 + self.run.regress as usize).min(COPIES)
        }
    }
}

/// Copias que caben en la fila (cada una es más chica que la anterior).
pub const COPIES: usize = 6;

/// Tamaño de la copia `i` de tu nave.
pub fn copy_scale(i: usize) -> f32 {
    crate::gfx::pow_n(0.74, i as i32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: Vec2 = vec2(480.0, 270.0);

    fn cores() -> [Rect; 3] {
        [
            Rect::new(311.0, 118.0, 62.0, 62.0 * 270.0 / 480.0),
            Rect::new(320.0, 121.0, 53.0, 53.0 * 270.0 / 480.0),
            Rect::new(318.0, 122.0, 46.0, 46.0 * 270.0 / 480.0),
        ]
    }

    /// Al llegar justo a un nivel, ese nivel llena la pantalla exacta, y no hay salto entre el
    /// final de un tramo y el principio del siguiente.
    #[test]
    fn el_zoom_no_tiene_cortes() {
        let r = cores();
        for k in 0..=3usize {
            let v = frames(&r, V, k as f32);
            assert_eq!(v[0].0, k);
            assert!((v[0].1.w - V.x).abs() < 0.01 && v[0].1.x.abs() < 0.01 && v[0].1.y.abs() < 0.01);
        }
        for k in 1..=3usize {
            // un instante antes de llegar, el nivel k ya ocupa la pantalla completa
            let v = frames(&r, V, k as f32 - 1.0e-4);
            let q = v.iter().find(|f| f.0 == k).unwrap().1;
            assert!(
                (q.w - V.x).abs() < 0.5 && q.x.abs() < 0.5 && q.y.abs() < 0.5,
                "{k}: {q:?}"
            );
        }
        // y siempre hay algo cubriendo toda la pantalla
        for i in 0..=300 {
            let q = frames(&r, V, i as f32 / 100.0)[0].1;
            assert!(q.x <= 0.01 && q.y <= 0.01 && q.x + q.w >= V.x - 0.01 && q.y + q.h >= V.y - 0.01);
        }
    }

    #[test]
    fn las_paredes_no_saltan_al_dar_la_vuelta() {
        for i in 0..40 {
            let x = i as f32 * 13.0;
            assert!((cave_wall(x, 1.3) - cave_wall(x + SCROLL_WRAP, 1.3)).abs() < 0.01);
            assert!((0.0..=1.0).contains(&cave_wall(x, 1.3)));
        }
    }
}
