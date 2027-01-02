//! Las entradas: cada jefe llega a su manera.
//!
//! Primero se siente venir (`Stage::Warning`): tiembla, se va la luz, algo pasa por debajo. Luego
//! llega de golpe, sale su nombre y empieza la pelea. Mientras entra no ataca ni se le puede pegar,
//! y tú sigues volando todo el tiempo: aquí no hay película que esperar.
//!
//! * la Excavadora viene adentro de un asteroide y lo revienta;
//! * la Medusa sube del fondo y pasa por enfrente de la cámara;
//! * al Núcleo lo tenían encerrado detrás de una compuerta;
//! * el Leviatán da la vuelta por debajo del fuego y salta sobre ti;
//! * las quimeras son dos que chocan y quedan cosidas;
//! * los forjados se arman con la chatarra que atraen;
//! * el Prisma quiebra el cielo a golpes, como si fuera un vidrio, y sale por el hoyo;
//! * la hidra y el dragón traen su lugar con ellos: el mar que se abre y la ciudad sin luz.

use crate::criaturas::Pose;
use crate::dibujo::{disc, line};
use crate::forja::BossKind;
use crate::gfx::*;
use crate::jefes::{draw_serpent, Coro, Ctx, Jefe, Mutation, Out};
use crate::juego::*;
use crate::prisma::spectrum;
use crate::sonido::Sfx;
use crate::ultimos::Last;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// Lo que dura el aviso, antes de que llegue.
pub const OMEN: f32 = 3.2;
/// Pedazos en los que revienta el asteroide.
const CHUNKS: usize = 13;
/// Cuándo se oyen los golpes desde adentro de la roca.
const KNOCKS: [f32; 5] = [1.25, 1.85, 2.35, 2.75, 3.05];
/// Cómo late el Corazón mientras se va la luz.
const PULSES: [f32; 4] = [0.45, 1.35, 2.10, 2.70];
/// El cielo quebrado: cuántas grietas salen del centro, a qué distancia se cruzan, cuándo cae cada
/// golpe y hasta dónde llega.
const SPOKES: usize = 12;
const WEB: [f32; 6] = [0.0, 0.15, 0.33, 0.55, 0.78, 1.0];
const CRACKS: [(f32, f32); 5] = [(0.45, 0.20), (1.25, 0.40), (1.95, 0.60), (2.55, 0.82), (3.05, 1.0)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Show {
    Burst,
    Deep,
    Gate,
    Breach,
    Crash,
    Magnet,
    Sea,
    Lanterns,
    Shatter,
    Heart,
    /// Ya trae la suya (Gea, la estrella muerta...): aquí no se hace nada.
    Own,
}

/// Lo que anda suelto en una entrada: rocas, chatarra, faroles o medusas chicas.
struct Bit {
    pos: Vec2,
    vel: Vec2,
    ang: f32,
    spin: f32,
    k: f32,
    t: f32,
    kind: u8,
}

pub struct Intro {
    pub show: Show,
    /// Segundos desde el aviso.
    t: f32,
    /// Segundos desde que llegó (negativo: todavía no).
    a: f32,
    /// En qué momento golpea (ahí sale su nombre) y cuándo empieza la pelea.
    hit: f32,
    end: f32,
    named: bool,
    /// Para lo que pasa una sola vez.
    done: u8,
    bits: Vec<Bit>,
    /// Un doble, para las sombras que pasan antes de que llegue el de verdad.
    double: Option<Coro>,
    rock: Vec2,
    big: f32,
}

/// El letrero con el que se presenta un jefe.
pub struct Card {
    name: String,
    sub: String,
    ramp: Ramp,
    t: f32,
}

/// Lo que tarda en leerse su nombre, y lo que tiene para arrancar antes de que le puedas pegar.
const NAMED: f32 = 1.8;
const LEAD: f32 = 1.1;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Los mismos números que `hash` en los moldes de las criaturas.
fn hash(x: f32, y: f32) -> f32 {
    let f = |v: f32| v - v.floor();
    let q = vec3(f(x * 0.1031), f(y * 0.1031), f(x * 0.1031));
    let q = q + q.dot(vec3(q.y, q.z, q.x) + 33.33);
    f((q.x + q.y) * q.z)
}

/// El centro de cada pedazo cuando todavía es parte del asteroide (`asteroide.glsl`).
fn site(i: usize) -> Vec2 {
    let f = i as f32;
    let (a, m) = if i < 4 {
        (f * PI * 0.5 + 0.5, 0.24 + 0.08 * hash(f, 5.0))
    } else {
        (f * 0.6981 + 0.45 * (hash(f, 3.0) - 0.5), 0.70 + 0.12 * hash(f, 8.0))
    };
    Vec2::from_angle(a) * m
}

/// Un rayo entre dos puntos, distinto en cada parpadeo.
fn bolt(a: Vec2, z: Vec2, wild: f32, seed: f32, w: f32, c: Color) {
    let n = 9;
    let side = rot(dir_or(z - a, Vec2::Y), PI * 0.5);
    let mut p = a;
    for i in 1..=n {
        let u = i as f32 / n as f32;
        let bend = (hash(i as f32, seed) - 0.5) * 2.0 * wild * (u * PI).sin();
        let q = a.lerp(z, u) + side * bend;
        line(p, q, w, c);
        p = q;
    }
}

impl Intro {
    fn new(show: Show, b: Vec2) -> Intro {
        let (hit, end) = match show {
            Show::Burst => (0.42, 2.2),
            Show::Deep => (1.75, 2.7),
            Show::Gate => (0.80, 2.4),
            Show::Breach => (0.62, 1.55),
            Show::Crash => (1.10, 2.6),
            Show::Magnet => (9.0, 9.9),
            Show::Sea => (2.40, 3.4),
            Show::Lanterns => (2.10, 3.2),
            Show::Shatter => (0.34, 2.3),
            // lo demás lo lleva él (`Game::heart_wakes`)
            Show::Heart => (2.05, 2.1),
            Show::Own => (1.3, 1.4),
        };
        Intro {
            show,
            t: 0.0,
            a: -OMEN,
            hit,
            end,
            named: false,
            done: 0,
            bits: Vec::new(),
            double: None,
            rock: vec2(b.x + 200.0, b.y * 0.5),
            big: 1.0,
        }
    }

    /// Radio del asteroide.
    fn radius(&self, b: Vec2) -> f32 {
        ((b.y * 0.37).clamp(92.0, 150.0) * self.big).floor()
    }

    /// Cuánto se oscurece el lugar.
    fn hush(&self) -> f32 {
        let (t, a) = (self.t, self.a);
        match self.show {
            Show::Deep => 0.66 * ease(0.0, 1.5, t) * (1.0 - ease(self.hit, self.hit + 0.5, a)),
            Show::Gate => 0.46 * ease(0.0, 0.8, t) * (1.0 - ease(self.hit, self.end, a)),
            Show::Sea => 0.50 * ease(0.2, 1.8, t) * (1.0 - ease(self.hit, self.hit + 0.5, a)),
            Show::Crash => 0.34 * ease(0.2, 1.8, t) * (1.0 - ease(self.hit, self.hit + 0.6, a)),
            Show::Magnet => 0.30 * ease(0.2, 1.8, t) * (1.0 - ease(self.hit, self.hit + 0.6, a)),
            Show::Breach => 0.24 * ease(0.2, 1.4, t) * (1.0 - ease(0.0, 0.3, a)),
            Show::Burst => 0.18 * ease(0.2, 1.8, t) * (1.0 - ease(self.hit, self.hit + 0.5, a)),
            Show::Shatter => 0.38 * ease(0.2, 1.8, t) * (1.0 - ease(self.hit + 0.2, self.end, a)),
            Show::Heart if a < 0.0 => {
                // se va la luz, y vuelve un poco con cada latido
                let beat = PULSES
                    .iter()
                    .map(|x| if t > *x { (-(t - x) * 4.0).exp() } else { 0.0 })
                    .fold(0.0, f32::max);
                let k = ease(0.1, 2.7, t);
                0.985 * k * (1.0 - 0.55 * beat * (1.0 - ease(2.95, OMEN, t)))
            }
            Show::Lanterns | Show::Heart | Show::Own => 0.0,
        }
    }

    /// Qué tan abierto está el remolino del mar.
    pub fn whirl(&self, b: Vec2) -> Option<(Vec2, f32)> {
        let k = 2.5 * ease(0.2, 2.8, self.t) * (1.0 - ease(0.2, 1.7, self.a));
        (self.show == Show::Sea && k > 0.02).then_some((b * vec2(0.80, 0.55), k))
    }

    /// Las luces de la ciudad: 1 prendidas, 0 todo negro.
    pub fn city(&self) -> f32 {
        if self.show != Show::Lanterns {
            return 1.0;
        }
        1.0 - ease(0.1, 1.5, self.t) * (1.0 - ease(self.hit, self.hit + 0.9, self.a))
    }

    pub fn rescale(&mut self, k: Vec2) {
        for m in self.bits.iter_mut() {
            m.pos *= k;
        }
        self.rock *= k;
    }

    /// ¿El jefe todavía está entrando y no cuenta?
    fn holds(&self) -> bool {
        self.a < self.end
            && !matches!(
                self.show,
                Show::Own | Show::Sea | Show::Lanterns | Show::Magnet | Show::Shatter | Show::Heart
            )
    }

    /// ¿Ya se rompió el cielo?
    pub fn broken(&self) -> bool {
        self.show != Show::Shatter || self.a >= self.hit
    }

    /// Hasta dónde han llegado las grietas (0..1).
    fn reach(&self) -> f32 {
        let mut r = 0.0;
        for (at, to) in CRACKS {
            r += (to - r) * ease(0.0, 0.10, self.t - at);
        }
        r
    }

    /// Lo que todavía retumba el último golpe.
    fn ring(&self) -> f32 {
        CRACKS
            .iter()
            .map(|(at, _)| {
                if self.t > *at {
                    (-(self.t - at) * 5.0).exp()
                } else {
                    0.0
                }
            })
            .fold(0.0, f32::max)
    }
}

/// El centro de las grietas, y hasta dónde llegan.
fn web_core(b: Vec2) -> (Vec2, f32) {
    (b * vec2(0.76, 0.46), (b.y * 0.80).min(b.x * 0.52))
}

/// Un cruce de la telaraña de grietas, contado desde el centro.
fn web(i: usize, k: usize) -> Vec2 {
    let i = i % SPOKES;
    let (x, y) = (i as f32, k as f32);
    let a = (x + 0.62 * (hash(x + 2.0, y + 1.0) - 0.5) + 0.2) / SPOKES as f32 * TAU;
    let r = WEB[k] * (0.84 + 0.32 * hash(x + 9.0, y + 4.0));
    Vec2::from_angle(a) * vec2(1.16, 0.94) * r
}

/// Las cuatro esquinas de un pedazo de cielo (en el centro son tres).
fn pane(n: usize) -> [Vec2; 4] {
    let (i, k) = (n % SPOKES, n / SPOKES);
    [web(i, k), web(i, k + 1), web(i + 1, k + 1), web(i + 1, k)]
}

impl Game {
    /// Empieza el aviso: algo cambia en el lugar.
    pub fn begin_intro(&mut self) {
        let b = self.bounds;
        let kind = self.run.boss.kind;
        let show = match kind {
            BossKind::Known(Zone::Rust, _) => Show::Burst,
            BossKind::Known(Zone::Coral, _) => Show::Deep,
            BossKind::Known(Zone::Station, _) => Show::Gate,
            BossKind::Known(Zone::Corona, _) => Show::Breach,
            BossKind::Fused(..) => Show::Crash,
            BossKind::Forged(_) => Show::Magnet,
            BossKind::Titan(Zone::Sea) => Show::Sea,
            BossKind::Titan(Zone::City) => Show::Lanterns,
            BossKind::Titan(Zone::Crystal) => Show::Shatter,
            BossKind::Known(Zone::Heart, _) => Show::Heart,
            BossKind::Last(Last::Digger) => Show::Burst,
            BossKind::Last(Last::Medusa) => Show::Deep,
            BossKind::Last(Last::Core) => Show::Gate,
            _ => Show::Own,
        };
        let (title, sub, ramp) = match show {
            Show::Burst => ("ALGO CAVA HACIA TI", "VIENE ADENTRO DE ESA ROCA", Ramp::Fire),
            Show::Deep => ("SE APAGÓ EL ARRECIFE", "ALGO ENORME SUBE DEL FONDO", Ramp::Magenta),
            Show::Gate => ("CIERRE DE EMERGENCIA", "POR ALGO LO ENCERRARON", Ramp::Red),
            Show::Breach => ("ALGO PASÓ POR DEBAJO", "Y NO SE LE VIO EL FINAL", Ramp::Fire),
            Show::Crash => ("VIENEN DOS", "UNO DE ARRIBA Y OTRO DE ABAJO", Ramp::Gold),
            Show::Magnet => ("SE ESTÁ JUNTANDO LA CHATARRA", "ALGUIEN LA LLAMA", Ramp::Steel),
            Show::Sea => ("EL MAR SE ESTÁ ABRIENDO", "HAY OJOS ALLÁ ABAJO", Ramp::Cyan),
            Show::Lanterns => ("SE FUE LA LUZ", "LOS FAROLES SE ESTÁN SOLTANDO", Ramp::Gold),
            Show::Shatter => (
                "SE ESTÁ QUEBRANDO EL CIELO",
                "ALGO LE PEGA DESDE EL OTRO LADO",
                Ramp::Cyan,
            ),
            Show::Heart => ("YA LLEGASTE", "LLEVA TODA LA PARTIDA ESPERÁNDOTE", Ramp::Red),
            Show::Own if kind == BossKind::Titan(Zone::Eden) => ("EL SUELO SE MOVIÓ", "NO ERA SUELO", Ramp::Lime),
            Show::Own if matches!(kind, BossKind::Husk(_)) => {
                ("ALGO SIGUE LATIENDO AHÍ", "LA ESTRELLA NO TERMINÓ DE MORIR", Ramp::Cyan)
            }
            Show::Own if kind == BossKind::Maw => (
                "SE ACABÓ EL CAMINO",
                "ALGO CON HAMBRE TE ESPERA AL FONDO",
                Ramp::Magenta,
            ),
            Show::Own => ("¡PELIGRO!", self.run.boss.name, Ramp::Red),
        };
        self.banner(title, sub, ramp);
        self.shake = self.shake.max(3.0);
        self.snd(Sfx::Warning);
        let mut i = Intro::new(show, b);
        // el doble que se ve pasar antes
        let zone = match show {
            Show::Deep => Some(Zone::Coral),
            _ => None,
        };
        i.double = zone.map(|z| {
            let mut c = Coro::mutant(z, Mutation::None, b, 1.0);
            c.stage(0.97);
            c
        });
        if let BossKind::Known(_, m) = kind {
            i.big = match m {
                Mutation::Giant => 1.42,
                Mutation::Double | Mutation::Swarm => 1.16,
                _ => 1.0,
            };
        }
        if show != Show::Own {
            // la cámara se va haciendo para atrás desde ahora
            self.cam.goal = self.boss_zoom();
            self.cam.rate = 0.5;
        }
        self.note(&format!("entrada {show:?}"));
        self.intro = Some(Box::new(i));
    }

    /// ¿El jefe está entrando? No ataca y no se le puede pegar.
    /// Para las pruebas: en qué va la entrada (segundos, cuánto dura, lo que ya hizo, pedazos).
    pub fn intro_state(&self) -> Option<(f32, f32, u8, usize)> {
        self.intro.as_ref().map(|i| (i.a, i.end, i.done, i.bits.len()))
    }

    pub fn staging(&self) -> bool {
        self.stage == Stage::Boss && self.intro.as_ref().is_some_and(|i| i.holds())
    }

    /// Un jefe se está presentando: ni tú disparas ni a él le entra nada. Dura lo que su entrada,
    /// lo que tarda en leerse su nombre y un momento más, para que alcance a empezar.
    pub fn debut(&self) -> bool {
        if self.stage != Stage::Boss || self.rift.on() {
            return false;
        }
        let entering = self.intro.as_ref().is_some_and(|i| i.a < i.end && i.done & 128 == 0);
        let named = self.card.as_ref().is_some_and(|c| c.t < NAMED);
        entering || named || self.lead > 0.0 || self.titan_debut()
    }

    /// ¿Ya se sabe quién es? Hasta entonces no sale su barra de vida.
    pub fn unveiled(&self) -> bool {
        self.on_stage().is_none_or(|i| i.show == Show::Own || i.a >= i.hit)
    }

    /// La entrada que se está viendo (en otra realidad no se ve ninguna).
    fn on_stage(&self) -> Option<&Intro> {
        self.intro.as_deref().filter(|_| !self.rift.on())
    }

    /// El que ni se mueve ni se ve todavía.
    pub fn offstage(&self) -> bool {
        self.staging() && self.intro.as_ref().is_some_and(|i| i.show == Show::Breach)
    }

    /// Presenta a alguien: su nombre en grande.
    pub fn announce(&mut self, name: impl Into<String>, sub: impl Into<String>, ramp: Ramp) {
        self.banners.clear();
        self.card = Some(Card {
            name: name.into(),
            sub: sub.into(),
            ramp,
            t: 0.0,
        });
    }

    /// Lo que se dice de cada jefe. Casi siempre, también dice cómo ganarle.
    fn epithet(&self) -> (&'static str, Ramp) {
        match self.run.boss.kind {
            BossKind::Last(_) => ("OTRA VEZ... ¿O NO?", Ramp::Red),
            BossKind::Known(_, Mutation::Double) => ("SON DOS, Y CADA UNO CREE QUE ES EL ÚNICO", Ramp::Red),
            BossKind::Known(_, Mutation::Swarm) => ("TRES CHICOS PEGAN COMO UNO GRANDE", Ramp::Red),
            BossKind::Known(Zone::Rust, _) => ("SE COME LAS LUNAS. PRIMERO, SUS PLACAS", Ramp::Fire),
            BossKind::Known(Zone::Coral, _) => ("CÓRTALE LOS BRAZOS Y SE QUEDA SIN DEFENSA", Ramp::Magenta),
            BossKind::Known(Zone::Station, _) => ("NUNCA DEJÓ DE MIRAR", Ramp::Magenta),
            BossKind::Known(Zone::Corona, _) => ("SI LO PARTES, SE VUELVE DOS", Ramp::Fire),
            BossKind::Known(Zone::Heart, _) => ("LO SABE TODO DE TI", Ramp::Red),
            BossKind::Fused(..) => ("CHOCARON Y QUEDARON COSIDOS", Ramp::Gold),
            BossKind::Forged(true) => ("DE UN GOLPE TE ACUESTA EL MUNDO", Ramp::Gold),
            BossKind::Forged(false) => ("HECHO CON LO QUE DEJASTE TIRADO", Ramp::Cyan),
            BossKind::Husk(_) => ("ES LO QUE QUEDÓ DE LA ESTRELLA", Ramp::Cyan),
            BossKind::Maw => ("LAS BALAS QUE LE DEVUELVAS LE DUELEN", Ramp::Magenta),
            BossKind::Titan(Zone::Sea) => ("SI LE CORTAS UNA, LE SALEN DOS", Ramp::Lime),
            BossKind::Titan(Zone::City) => ("ENCIÉNDELE TODOS LOS FAROLES", Ramp::Gold),
            BossKind::Titan(Zone::Crystal) => ("ROMPERLO ES SOLO EL PRINCIPIO", Ramp::Cyan),
            _ => ("", Ramp::Red),
        }
    }

    /// Sale su nombre.
    pub fn present_boss(&mut self) {
        let (sub, ramp) = self.epithet();
        let name = match self.run.boss.kind {
            BossKind::Last(l) => l.short(),
            _ => self.run.boss.name,
        };
        self.announce(name, sub, ramp);
    }

    pub fn update_card(&mut self, dt: f32) {
        if let Some(c) = &mut self.card {
            c.t += dt;
            if c.t > 3.0 {
                self.card = None;
            }
        }
        let show = self.card.as_ref().is_some_and(|c| c.t < 2.5)
            || self
                .on_stage()
                .is_some_and(|i| i.show != Show::Own && i.t > 0.25 && i.a < i.hit);
        // mientras se presenta, las franjas siguen: cuando se van, ya se puede disparar
        // (las franjas de una mirada las pone ella)
        let goal = if (show || self.debut()) && !self.gazing() && self.mode == Mode::Play {
            1.0
        } else {
            0.0
        };
        self.cine += (goal - self.cine) * (1.0 - (-7.0 * dt).exp());
    }

    pub fn update_intro(&mut self, dt: f32) {
        self.lead = (self.lead - dt).max(0.0);
        if !matches!(self.stage, Stage::Warning | Stage::Boss) || self.mode != Mode::Play {
            // si algo la corta, el jefe queda donde le toca
            let cut = self.intro.take().is_some_and(|i| i.a >= 0.0 && i.done & 128 == 0);
            if let (true, Some(b)) = (cut, &mut self.boss) {
                b.stage(1.0);
            }
            return;
        }
        let Some(mut i) = self.intro.take() else { return };
        i.t += dt;
        i.a = if self.stage == Stage::Boss {
            i.a.max(0.0) + dt
        } else {
            -(OMEN - i.t).max(0.001)
        };
        if let Some(d) = &mut i.double {
            // el doble solo se mueve: lo que quiera disparar no cuenta
            let c = Ctx {
                player: self.player,
                bounds: self.bounds,
                rate: 1.0,
            };
            d.stage(0.97);
            d.update(dt, &c, &mut Out::default());
        }
        match i.show {
            Show::Burst => self.play_burst(&mut i, dt),
            Show::Deep => self.play_deep(&mut i, dt),
            Show::Gate => self.play_gate(&mut i, dt),
            Show::Breach => self.play_breach(&mut i, dt),
            Show::Crash => self.play_crash(&mut i, dt),
            Show::Magnet => self.play_magnet(&mut i, dt),
            Show::Sea => self.play_sea(&mut i, dt),
            Show::Lanterns => self.play_lanterns(&mut i, dt),
            Show::Shatter => self.play_shatter(&mut i, dt),
            Show::Heart => {
                for x in PULSES {
                    if i.t >= x && i.t - dt < x {
                        self.snd(Sfx::Beat);
                        self.shake = self.shake.max(3.0 + 2.0 * x);
                        self.push_wave(self.bounds * vec2(0.62, 0.5), 0.5 + 0.4 * x, 260.0);
                    }
                }
            }
            Show::Own => {}
        }
        let mine = !matches!(i.show, Show::Own | Show::Heart)
            || matches!(self.run.boss.kind, BossKind::Husk(_) | BossKind::Maw);
        if i.a >= i.hit && !i.named && mine {
            i.named = true;
            self.present_boss();
        }
        for m in i.bits.iter_mut() {
            m.t += dt;
            m.pos += m.vel * dt;
            m.ang += m.spin * dt;
        }
        let over = i.a >= i.end && i.bits.is_empty();
        if i.a >= i.end && i.done & 128 == 0 {
            i.done |= 128;
            self.lead = LEAD;
            if let Some(b) = &mut self.boss {
                b.stage(1.0);
            }
        }
        // lo que quedó volando termina de irse aunque ya haya empezado la pelea
        if !(over || i.a > i.end + 3.0) {
            self.intro = Some(i);
        }
    }

    // ───────────────────────── la Excavadora ─────────────────────────

    fn play_burst(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let r = i.radius(b);
        let (t, a) = (i.t, i.a);
        if a < i.hit {
            let home = vec2(b.x * 0.80, b.y * 0.5);
            let k = ease(0.0, 2.3, t);
            i.rock = vec2(
                b.x + r + 24.0 + (home.x - b.x - r - 24.0) * k,
                home.y + 5.0 * (t * 1.3).sin(),
            );
            self.shake = self.shake.max(1.4 + 1.6 * ease(1.0, 3.0, t));
            // se le va cayendo la tierra
            if gen_range(0.0, 1.0) < dt * (14.0 + 40.0 * ease(1.0, 3.0, t)) {
                let q = i.rock + Vec2::from_angle(gen_range(0.0, TAU)) * r * gen_range(0.75, 1.0);
                self.parts.spark(
                    q,
                    (q - i.rock) * gen_range(0.2, 0.7) + vec2(0.0, 12.0),
                    gen_range(0.6, 1.2),
                    0.6,
                    Ramp::Steel,
                    2,
                    false,
                );
            }
            for (n, k) in KNOCKS.into_iter().enumerate() {
                if t >= k && t - dt < k {
                    // un golpe desde adentro
                    let q = i.rock + vec2(-r * 0.86, gen_range(-0.25, 0.25) * r);
                    self.shake = self.shake.max(5.0 + 1.4 * n as f32);
                    self.parts.burst(q, Ramp::Fire, 14 + 6 * n, 150.0, 0.5);
                    self.push_wave(q, 0.8 + 0.2 * n as f32, 260.0);
                    self.snd(Sfx::Boom2);
                    self.snd(Sfx::Slam);
                }
            }
        }
        if a > 0.0 && a < i.hit {
            // asoma la punta: el taladro escupe chispas
            let q = i.rock + vec2(-r * 0.95, 0.0);
            for _ in 0..3 {
                self.parts.spark(
                    q,
                    Vec2::from_angle(PI + gen_range(-1.1, 1.1)) * gen_range(80.0, 300.0),
                    0.5,
                    1.0,
                    Ramp::Fire,
                    2,
                    true,
                );
            }
            self.shake = self.shake.max(9.0);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            let c = i.rock;
            let spin = Self::rock_turn(i);
            for n in 0..CHUNKS {
                let q = rot(site(n) * r, spin);
                let d = dir_or(q, Vec2::X);
                i.bits.push(Bit {
                    pos: c + q,
                    vel: d * gen_range(110.0, 260.0) * (0.6 + q.length() / r) + vec2(-50.0, gen_range(-30.0, 30.0)),
                    ang: spin,
                    spin: gen_range(-2.6, 2.6),
                    k: 1.0,
                    t: 0.0,
                    kind: n as u8,
                });
            }
            for _ in 0..7 {
                let q = c + rand_dir() * r * gen_range(0.2, 0.9);
                self.boom(q, gen_range(6.0, 12.0), Ramp::Fire);
            }
            self.parts.burst(c, Ramp::Fire, 90, 330.0, 0.9);
            self.parts.burst(c, Ramp::Steel, 70, 260.0, 1.2);
            self.push_wave(c, 3.6, 460.0);
            self.ring_fx(c, 340.0, 0.7, Ramp::Fire);
            self.flash = self.flash.max(0.45);
            self.shake = 19.0;
            self.slowmo = self.slowmo.max(0.55);
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Slam);
            self.snd(Sfx::Boom3);
        }
        // unos pedazos se van para atrás y otros se vienen encima de la cámara
        for m in i.bits.iter_mut() {
            let toward = if m.kind % 3 == 0 { 0.95 } else { -0.10 };
            m.k += toward * dt;
            m.vel *= 1.0 - 0.35 * dt;
        }
        i.bits.retain(|m| {
            m.t < 2.6 && m.k > 0.2 && m.pos.x > -r && m.pos.x < b.x + r && m.pos.y > -r && m.pos.y < b.y + r
        });
    }

    fn rock_turn(i: &Intro) -> f32 {
        0.4 + 0.05 * i.t.min(OMEN + 0.42)
    }

    // ───────────────────────── la Medusa ─────────────────────────

    fn play_deep(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        // un cardumen que huye de lo que viene
        if a < 0.4 && gen_range(0.0, 1.0) < dt * 7.0 {
            i.bits.push(Bit {
                pos: vec2(b.x * gen_range(0.06, 0.98), b.y + 16.0),
                vel: vec2(gen_range(-7.0, 7.0), -gen_range(30.0, 72.0)),
                ang: gen_range(0.0, TAU),
                spin: 0.0,
                k: gen_range(0.5, 1.15),
                t: 0.0,
                kind: 0,
            });
        }
        let mark = |x: f32| t >= x && t - dt < x;
        if mark(0.1) {
            self.snd(Sfx::Fading);
        }
        for x in [1.2f32, 2.0, 2.7] {
            if mark(x) {
                // un latido que se siente en el agua
                self.snd(Sfx::Beat);
                self.shake = self.shake.max(2.0 + 1.4 * x);
                self.push_wave(b * vec2(0.78, 0.9), 0.5 + 0.3 * x, 220.0);
            }
        }
        if a > 0.0 && a - dt <= 0.0 {
            self.snd(Sfx::Dive);
        }
        if a > 0.0 && a < 1.3 {
            self.shake = self.shake.max(4.0);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            let c = vec2(b.x * 0.76, b.y * 0.5);
            for (n, r) in [Ramp::Magenta, Ramp::Cyan, Ramp::Magenta].into_iter().enumerate() {
                self.ring_fx(c, 220.0 + 90.0 * n as f32, 0.8, r);
            }
            self.flash_light(c, vec3(1.0, 0.45, 0.95), 420.0, 2.4, 0.9);
            self.push_wave(c, 3.0, 430.0);
            self.parts.burst(c, Ramp::Magenta, 80, 240.0, 1.0);
            self.shake = self.shake.max(13.0);
            self.slowmo = self.slowmo.max(0.4);
            self.snd(Sfx::Nova);
            self.snd(Sfx::Slam);
            for m in i.bits.iter_mut() {
                m.vel = dir_or(m.pos - c, Vec2::NEG_Y) * gen_range(120.0, 260.0);
            }
        }
        i.bits.retain(|m| {
            m.pos.y > -30.0 && m.pos.y < b.y + 40.0 && m.pos.x > -30.0 && m.pos.x < b.x + 30.0 && m.t < 7.0
        });
    }

    // ───────────────────────── el Núcleo ─────────────────────────

    /// Dónde empieza la compuerta.
    fn gate_x(b: Vec2) -> f32 {
        (b.x * 0.56).floor()
    }

    /// Cuánto está separada cada hoja.
    fn gate_gap(i: &Intro, b: Vec2) -> f32 {
        let far = b.y * 0.60;
        if i.a < 0.0 {
            // cae de golpe
            let k = ((i.t - 0.25) / 0.60).clamp(0.0, 1.0);
            return far * (1.0 - k * k * k);
        }
        far * ease(0.18, 0.95, i.a).powf(1.4)
    }

    fn play_gate(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let x0 = Self::gate_x(b);
        let mid = b.y * 0.5;
        let mark = |x: f32| t >= x && t - dt < x;
        let ends = |x: f32| a >= x && a - dt < x;
        for x in [0.05f32, 1.30, 2.45] {
            if mark(x) {
                self.snd(Sfx::Alarm);
            }
        }
        let steam = |g: &mut Game, n: usize, v: f32| {
            for _ in 0..n {
                let q = vec2(gen_range(x0, b.x), mid + gen_range(-8.0, 8.0));
                let up = if gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
                g.parts.spark(
                    q,
                    vec2(-gen_range(0.2, 1.0) * v, up * gen_range(0.1, 0.8) * v),
                    gen_range(0.4, 0.9),
                    1.8,
                    Ramp::Steel,
                    2,
                    false,
                );
            }
        };
        if mark(0.85) {
            // se cerró
            self.snd(Sfx::Slam);
            self.snd(Sfx::Boom3);
            self.shake = self.shake.max(13.0);
            self.push_wave(vec2(x0 + 80.0, mid), 1.8, 360.0);
            steam(self, 60, 170.0);
        }
        for (n, x) in [1.70f32, 2.30, 2.90].into_iter().enumerate() {
            if mark(x) {
                // un seguro menos, y algo empuja desde adentro
                self.snd(Sfx::Dock);
                self.snd(Sfx::Boom2);
                self.shake = self.shake.max(5.0 + 2.0 * n as f32);
                steam(self, 16 + 10 * n, 120.0);
            }
        }
        if ends(0.18) {
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Whoosh);
            self.shake = self.shake.max(12.0);
            steam(self, 70, 230.0);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            let c = vec2(b.x * 0.74, mid);
            self.flash_light(c, vec3(1.0, 0.35, 0.90), 460.0, 2.8, 0.9);
            self.flash = self.flash.max(0.3);
            self.push_wave(c, 3.0, 430.0);
            self.ring_fx(c, 330.0, 0.7, Ramp::Magenta);
            self.shake = self.shake.max(12.0);
            self.slowmo = self.slowmo.max(0.35);
            self.snd(Sfx::Nova);
            self.snd(Sfx::LanceWarn);
        }
        // te busca, y te encuentra
        if let Some((c, _)) = Self::gate_scan(i, b) {
            let want = (self.player - c).to_angle();
            let now = Self::scan_angle(i);
            let off = (want - now + PI).rem_euclid(TAU) - PI;
            if off.abs() < 0.10 && i.done & 2 == 0 && self.alive {
                i.done |= 2;
                self.float_text(self.player - vec2(0.0, 16.0), "TE VIO", Ramp::Magenta);
                self.snd(Sfx::Read);
            }
        }
    }

    fn scan_angle(i: &Intro) -> f32 {
        let u = ((i.a - i.hit) / 0.95).clamp(0.0, 1.0);
        PI - 0.95 * (u * PI).cos()
    }

    /// El rayo con el que barre la sala: de dónde sale y qué tan fuerte.
    fn gate_scan(i: &Intro, b: Vec2) -> Option<(Vec2, f32)> {
        let u = (i.a - i.hit) / 0.95;
        (i.show == Show::Gate && (0.0..1.0).contains(&u))
            .then(|| (vec2(b.x * 0.74, b.y * 0.5), (u * PI).sin().max(0.0).sqrt()))
    }

    // ───────────────────────── el Leviatán ─────────────────────────

    /// El salto: del fuego, por encima de ti, y otra vez al fuego.
    fn leap(u: f32, b: Vec2) -> Vec2 {
        vec2(
            b.x * (0.10 + 0.78 * u),
            b.y + 120.0 - (b.y + 62.0) * 4.0 * u * (1.0 - u),
        )
    }

    fn play_breach(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let mark = |x: f32| t >= x && t - dt < x;
        if mark(0.35) || mark(1.75) {
            self.snd(Sfx::Dive);
        }
        if t < OMEN {
            self.shake = self.shake.max(1.5 + 2.0 * ease(0.3, 1.2, t));
            // el plasma se abre por donde va
            let heads = Self::shadows(i, b);
            for (p, k) in heads {
                if gen_range(0.0, 1.0) < dt * 36.0 {
                    self.parts.spark(
                        p + rand_dir() * 16.0 * k,
                        rand_dir() * 40.0,
                        0.7,
                        1.2,
                        Ramp::Fire,
                        2,
                        true,
                    );
                }
            }
        }
        let splash = |g: &mut Game, x: f32, n: usize| {
            for _ in 0..n {
                g.parts.spark(
                    vec2(x + gen_range(-34.0, 34.0), b.y + 2.0),
                    vec2(gen_range(-110.0, 110.0), -gen_range(90.0, 420.0)),
                    gen_range(0.5, 1.2),
                    1.0,
                    Ramp::Fire,
                    2,
                    true,
                );
            }
            g.shake = g.shake.max(13.0);
            g.push_wave(vec2(x, b.y), 2.6, 420.0);
            g.snd(Sfx::Collapse);
            g.snd(Sfx::Slam);
        };
        if a > 0.0 && i.done & 1 == 0 {
            i.done |= 1;
            splash(self, b.x * 0.22, 110);
            self.slowmo = self.slowmo.max(0.3);
            self.flash = self.flash.max(0.25);
        }
        if a >= i.hit && i.done & 2 == 0 {
            i.done |= 2;
            self.snd(Sfx::Cry);
            self.shake = self.shake.max(9.0);
            self.slowmo = self.slowmo.max(0.35);
        }
        if a > 1.12 && i.done & 4 == 0 {
            i.done |= 4;
            splash(self, b.x * 0.80, 90);
        }
    }

    /// Las cabezas de las sombras que pasan por debajo, y su tamaño.
    fn shadows(i: &Intro, b: Vec2) -> Vec<(Vec2, f32)> {
        let mut v = Vec::new();
        for n in 0..2 {
            if let Some((p, k)) = Self::shadow(i, b, n).map(|(f, k, _)| (f(0.0), k)) {
                v.push((p, k));
            }
        }
        v
    }

    /// Una sombra: su camino (de la cabeza hacia atrás, en píxeles), su tamaño y su tinte.
    #[allow(clippy::type_complexity)]
    fn shadow(i: &Intro, b: Vec2, n: usize) -> Option<(Box<dyn Fn(f32) -> Vec2>, f32, Vec4)> {
        let (from, len, k, y, way, tint) = if n == 0 {
            (0.25, 1.75, 3.0, 0.68, 1.0, vec4(0.10, 0.05, 0.10, 0.97))
        } else {
            (1.75, 1.45, 2.1, 0.30, -1.0, vec4(0.34, 0.18, 0.20, 0.97))
        };
        let u = (i.t - from) / len;
        if !(0.0..1.0).contains(&u) {
            return None;
        }
        let body = 9.0 * k * 26.0;
        let head = u * (b.x + body + 80.0) - 40.0;
        Some((
            Box::new(move |s: f32| {
                let x = head - s;
                let x = if way > 0.0 { x } else { b.x - x };
                vec2(x, b.y * y + b.y * 0.11 * (x / (46.0 * k)).sin())
            }),
            k,
            tint,
        ))
    }

    // ───────────────────────── las quimeras ─────────────────────────

    /// En medio de las dos: ahí chocan.
    fn seam(&self) -> Vec2 {
        let mut v = Vec::new();
        if let Some(j) = &self.boss {
            j.targets(&mut v);
        }
        if v.is_empty() {
            return self.bounds * vec2(0.76, 0.5);
        }
        let (mut lo, mut hi) = (v[0], v[0]);
        for p in v {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        (lo + hi) * 0.5
    }

    fn play_crash(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let c = self.seam();
        if t < OMEN {
            self.shake = self.shake.max(1.0 + 3.0 * ease(0.4, 3.0, t));
            for x in [0.7f32, 1.5, 2.1, 2.6, 2.95] {
                if t >= x && t - dt < x {
                    // se van llamando de lado a lado
                    self.snd(Sfx::Zap);
                    self.shake = self.shake.max(3.0 + 1.5 * x);
                    for s in [0.0, b.y] {
                        self.ring_fx(
                            vec2(c.x, s),
                            150.0 + 40.0 * x,
                            0.6,
                            if s > 0.0 { Ramp::Cyan } else { Ramp::Gold },
                        );
                    }
                }
            }
        }
        if let Some(j) = &mut self.boss {
            // caen uno sobre otro, rebotan un poco y quedan pegados
            let k = (a / i.hit).clamp(0.0, 1.0);
            let back = if a > i.hit {
                0.09 * (1.0 - ease(i.hit, i.hit + 0.7, a)) * ((a - i.hit) * 13.0).sin().abs()
            } else {
                0.0
            };
            let fall = k.powf(1.7);
            j.split(0.64 * (1.0 - fall) - 0.12 * fall * (1.0 - ease(i.hit, i.hit + 0.8, a)) + back);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            self.boom(c, 14.0, Ramp::Gold);
            self.parts.burst(c, Ramp::Gold, 90, 330.0, 0.9);
            self.parts.burst(c, Ramp::Cyan, 60, 260.0, 0.9);
            self.push_wave(c, 3.6, 460.0);
            self.ring_fx(c, 360.0, 0.7, Ramp::Gold);
            self.flash = self.flash.max(0.5);
            self.shake = 19.0;
            self.slowmo = self.slowmo.max(0.55);
            self.snd(Sfx::Slam);
            self.snd(Sfx::Boom3);
            self.snd(Sfx::Zap);
        }
        if a > i.hit && a < i.hit + 1.1 && gen_range(0.0, 1.0) < dt * 9.0 {
            self.snd(Sfx::Zap);
            self.flash_light(c, vec3(0.75, 0.90, 1.0), 260.0, 1.6, 0.16);
        }
    }

    // ───────────────────────── los forjados ─────────────────────────

    fn play_magnet(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let c = self.forged_foe().map_or(b * vec2(0.75, 0.5), |f| f.ship.pos);
        if t < OMEN - 0.2 && gen_range(0.0, 1.0) < dt * (12.0 + 26.0 * ease(0.2, 2.0, t)) {
            // viene de todas las orillas
            let q = match gen_range(0, 4) {
                0 => vec2(gen_range(0.2, 1.0) * b.x, -8.0),
                1 => vec2(gen_range(0.2, 1.0) * b.x, b.y + 8.0),
                2 => vec2(-8.0, gen_range(0.0, 1.0) * b.y),
                _ => vec2(b.x + 8.0, gen_range(0.0, 1.0) * b.y),
            };
            let d = dir_or(c - q, Vec2::X);
            i.bits.push(Bit {
                pos: q,
                vel: (d + vec2(-d.y, d.x) * 0.8) * gen_range(60.0, 120.0),
                ang: gen_range(0.0, TAU),
                spin: gen_range(-7.0, 7.0),
                k: gen_range(0.7, 1.9),
                t: 0.0,
                kind: gen_range(0, 5) as u8,
            });
        }
        let mut eaten = Vec::new();
        for m in i.bits.iter_mut() {
            let d = c - m.pos;
            let l = d.length().max(1.0);
            // cae en espiral: de lejos da vueltas, de cerca ya no se escapa
            let u = d / l;
            let far = (l / 240.0).min(1.0);
            let want = u * (105.0 + 190.0 * (1.0 - far)) + vec2(-u.y, u.x) * 190.0 * far;
            m.vel += (want - m.vel) * (1.0 - (-3.2 * dt).exp());
            if l < 10.0 + 4.0 * i.big {
                m.t = 99.0;
                eaten.push(m.pos);
            }
        }
        i.bits.retain(|m| m.t < 9.0);
        if !eaten.is_empty() {
            i.big = (i.big + 0.055 * eaten.len() as f32).min(3.4);
            for q in eaten {
                self.parts.burst(q, Ramp::Steel, 5, 90.0, 0.35);
            }
            self.shake = self.shake.max(1.6 + 0.8 * i.big);
            if gen_range(0, 3) == 0 {
                self.snd(Sfx::Hit);
            }
        }
        for x in [0.35f32, 1.7] {
            if t >= x && t - dt < x {
                self.snd(Sfx::Charge);
            }
        }
        // cada pieza que encaja suena
        let state = self
            .forged_foe()
            .map(|f| (f.ship.pos, f.ship.docking, f.ship.root.docked(), f.ship.theme.ramp));
        if let (Some((pos, docking, n, ramp)), true) = (state, a > 0.0) {
            if n > i.done as usize && i.done < 120 {
                i.done = n.min(120) as u8;
                self.snd(Sfx::Dock);
                self.shake = self.shake.max(4.0);
                self.parts
                    .burst(pos + rand_dir() * gen_range(10.0, 34.0), Ramp::Fire, 8, 130.0, 0.35);
            }
            if i.hit > 8.0 && (!docking && a > 0.8 || a > 3.0) {
                i.hit = a;
                i.end = a + 1.0;
                self.push_wave(pos, 3.2, 450.0);
                self.ring_fx(pos, 330.0, 0.7, ramp);
                self.flash_light(pos, vec3(1.0, 0.9, 0.8), 380.0, 2.2, 0.6);
                self.parts.burst(pos, ramp, 70, 280.0, 0.8);
                self.shake = self.shake.max(14.0);
                self.slowmo = self.slowmo.max(0.4);
                self.flash = self.flash.max(0.3);
                self.snd(Sfx::Slam);
                self.snd(Sfx::Nova);
            }
        }
    }

    // ───────────────────────── la hidra ─────────────────────────

    fn play_sea(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        if let Some((c, k)) = i.whirl(b) {
            self.shake = self.shake.max(1.0 + 1.6 * k);
            if gen_range(0.0, 1.0) < dt * 60.0 * k {
                // el agua gira hacia adentro
                let q = Vec2::from_angle(gen_range(0.0, TAU));
                let r = gen_range(44.0, 76.0) * k;
                self.parts.spark(
                    c + q * r,
                    vec2(-q.y, q.x) * 120.0 - q * 70.0,
                    0.8,
                    0.6,
                    Ramp::Cyan,
                    2,
                    false,
                );
            }
        }
        for n in 0..5 {
            let x = 1.0 + 0.36 * n as f32;
            if t >= x && t - dt < x {
                // se abre otro par de ojos
                self.snd(Sfx::Beat);
                self.shake = self.shake.max(3.0 + n as f32);
            }
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            // las cinco rugen a la vez
            let c = b * vec2(0.66, 0.5);
            self.push_wave(c, 3.4, 460.0);
            for (n, r) in [Ramp::Lime, Ramp::Cyan].into_iter().enumerate() {
                self.ring_fx(c, 260.0 + 110.0 * n as f32, 0.8, r);
            }
            self.shake = 17.0;
            self.flash = self.flash.max(0.3);
            self.slowmo = self.slowmo.max(0.45);
            self.snd(Sfx::Collapse);
            self.snd(Sfx::Slam);
            self.snd(Sfx::Nova);
        }
    }

    // ───────────────────────── el dragón de faroles ─────────────────────────

    fn play_lanterns(&mut self, i: &mut Intro, dt: f32) {
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        if t >= 0.1 && t - dt < 0.1 {
            self.snd(Sfx::Fading);
        }
        if t > 0.7 && a < 0.3 && gen_range(0.0, 1.0) < dt * 34.0 {
            i.bits.push(Bit {
                pos: vec2(gen_range(-0.05, 1.0) * b.x, b.y + 8.0),
                vel: vec2(gen_range(-6.0, 10.0), -gen_range(34.0, 84.0)),
                ang: gen_range(0.0, TAU),
                spin: gen_range(1.0, 2.4),
                k: gen_range(0.6, 1.3),
                t: 0.0,
                kind: gen_range(0, 4) as u8,
            });
        }
        // al final todos se van tras él
        let head = match self.titan.as_deref() {
            Some(crate::titanes::Titan::Dragon(d)) => d.head(),
            _ => b * vec2(1.08, 0.24),
        };
        let pull = ease(OMEN - 1.0, OMEN + 0.4, t);
        for m in i.bits.iter_mut() {
            let d = dir_or(head - m.pos, Vec2::X);
            m.vel += (d * 260.0 - m.vel * 0.9) * pull * dt;
            m.vel.x += 8.0 * (m.t * 1.7 + m.ang).sin() * dt;
        }
        i.bits.retain(|m| {
            m.t < 7.5 && m.pos.y > -20.0 && m.pos.x < b.x + 60.0 && !(a > 0.2 && m.pos.distance(head) < 22.0)
        });
        if a > i.hit {
            // la llegada termina: los que quedan se apagan solos
            i.bits.retain(|m| m.t < 5.0);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            for (n, r) in [Ramp::Gold, Ramp::Red, Ramp::Cyan, Ramp::Magenta]
                .into_iter()
                .enumerate()
            {
                self.show(
                    b * vec2(0.16 + 0.24 * n as f32, [0.20, 0.34, 0.16, 0.30][n]),
                    n as u8,
                    r,
                );
            }
            self.push_wave(head, 3.0, 440.0);
            self.shake = self.shake.max(14.0);
            self.slowmo = self.slowmo.max(0.4);
            self.flash = self.flash.max(0.25);
            self.snd(Sfx::Cry);
            self.snd(Sfx::Nova);
        }
    }

    // ───────────────────────── el Prisma ─────────────────────────

    fn play_shatter(&mut self, i: &mut Intro, dt: f32) {
        let (c, r) = web_core(self.bounds);
        let (t, a) = (i.t, i.a);
        for (n, (at, to)) in CRACKS.into_iter().enumerate() {
            if t >= at && t - dt < at {
                // un golpe del otro lado, y la grieta avanza
                let k = n as f32;
                self.shake = self.shake.max(4.0 + 1.8 * k);
                self.push_wave(c, 0.7 + 0.35 * k, 300.0);
                self.flash_light(c, vec3(0.75, 0.90, 1.0), 200.0 + 60.0 * k, 1.6, 0.35);
                for _ in 0..(8 + 6 * n) {
                    let q = c + Vec2::from_angle(gen_range(0.0, TAU)) * r * to * gen_range(0.2, 0.9);
                    self.parts.spark(
                        q,
                        (q - c) * gen_range(0.2, 0.8) + vec2(0.0, 26.0),
                        gen_range(0.4, 0.9),
                        0.9,
                        [Ramp::Cyan, Ramp::Magenta, Ramp::Gold][n % 3],
                        1,
                        true,
                    );
                }
                self.snd(Sfx::ShieldBreak);
                self.snd(if n < 3 { Sfx::Boom2 } else { Sfx::Slam });
            }
        }
        if a > 0.0 && a < i.hit {
            self.shake = self.shake.max(10.0);
        }
        if a >= i.hit && i.done & 1 == 0 {
            i.done |= 1;
            for n in 0..SPOKES * (WEB.len() - 1) {
                let mid = pane(n).iter().sum::<Vec2>() * 0.25 * r;
                let d = dir_or(mid, Vec2::NEG_X);
                // los de adentro salen más rápido
                let push = 330.0 - 190.0 * mid.length() / r;
                i.bits.push(Bit {
                    pos: c + mid,
                    vel: d * push * gen_range(0.6, 1.1) + vec2(-40.0, -30.0),
                    ang: 0.0,
                    spin: gen_range(1.4, 5.0) * if n % 2 == 0 { 1.0 } else { -1.0 },
                    k: 1.0,
                    t: 0.0,
                    kind: n as u8,
                });
            }
            for ramp in [Ramp::Red, Ramp::Gold, Ramp::Lime, Ramp::Cyan, Ramp::Magenta] {
                self.parts.burst(c, ramp, 22, 330.0, 0.9);
            }
            for (n, ramp) in [Ramp::Cyan, Ramp::Magenta].into_iter().enumerate() {
                self.ring_fx(c, 280.0 + 110.0 * n as f32, 0.8, ramp);
            }
            self.fx.phase(c);
            self.flash_light(c, vec3(1.0, 1.0, 1.0), 420.0, 1.6, 0.7);
            self.push_wave(c, 3.6, 460.0);
            self.flash = self.flash.max(0.4);
            self.shake = 19.0;
            self.slowmo = self.slowmo.max(0.6);
            self.snd(Sfx::Collapse);
            self.snd(Sfx::ShieldBreak);
            self.snd(Sfx::Nova);
        }
        for m in i.bits.iter_mut() {
            // unos se vienen encima de la cámara; los demás se caen
            if m.kind % 4 == 0 {
                m.k += 1.3 * dt;
            } else {
                m.k -= 0.16 * dt;
                m.vel.y += 190.0 * dt;
            }
            m.vel.x *= 1.0 - 0.5 * dt;
        }
        let b = self.bounds;
        i.bits
            .retain(|m| m.t < 2.0 && m.pos.y < b.y + 60.0 && m.pos.x > -80.0 && m.pos.y > -90.0);
    }

    /// El cielo como un vidrio: las grietas antes, el hoyo después.
    fn draw_cracked_sky(&self, i: &Intro) {
        let (c, r) = web_core(self.bounds);
        let (t, a) = (i.t, i.a);
        let hue = |n: usize| spectrum(hash(n as f32, 21.0) + 0.09 * self.time);
        if a < i.hit {
            let reach = i.reach();
            let shiver = i.ring() + ease(0.0, i.hit, a);
            // cada pedazo ya quedó un poco chueco: brilla distinto
            for n in 0..SPOKES * (WEB.len() - 1) {
                if WEB[n / SPOKES + 1] > reach + 0.01 {
                    break;
                }
                let q = pane(n).map(|p| c + p * r);
                let k = hash(n as f32, 6.0);
                let col = if k > 0.66 { pal(19) } else { hue(n) };
                let v = 0.03 + 0.09 * k + 0.30 * shiver * hash(n as f32, (t * 14.0).floor());
                draw_triangle(q[0], q[1], q[2], alpha(col, v));
                draw_triangle(q[0], q[2], q[3], alpha(col, v * 0.8));
            }
            let crack = |p: Vec2, q: Vec2, n: usize, w: f32| {
                line(p + 1.0, q + 1.0, w, alpha(hue(n), 0.85));
                line(p, q, w, pal(19));
            };
            for k in 0..WEB.len() - 1 {
                let f = ((reach - WEB[k]) / (WEB[k + 1] - WEB[k])).clamp(0.0, 1.0);
                if f <= 0.0 {
                    break;
                }
                for n in 0..SPOKES {
                    let (p, q) = (c + web(n, k) * r, c + web(n, k + 1) * r);
                    crack(p, p.lerp(q, f), n + k * 5, if k < 2 { 2.0 } else { 1.0 });
                    if f >= 1.0 && hash(n as f32 + 3.0, k as f32) > 0.22 {
                        crack(q, c + web(n + 1, k + 1) * r, n + k * 7, 1.0);
                    }
                }
            }
            // lo que empuja del otro lado
            let core = (4.0 + 26.0 * reach + 10.0 * shiver) * ease(0.4, 0.6, t);
            for (n, s) in [1.0f32, 0.72, 0.46].into_iter().enumerate() {
                disc(
                    c,
                    core * s,
                    alpha([hue(3), pal(18), pal(19)][n], 0.28 + 0.22 * n as f32),
                );
            }
            return;
        }
        // el hoyo: detrás del cielo no hay nada, y se va cerrando
        let k = 1.0 - ease(i.hit + 0.55, i.end, a);
        if k < 0.02 {
            return;
        }
        let s = r * k;
        for n in 0..SPOKES {
            draw_triangle(
                c,
                c + web(n, 5) * s,
                c + web(n + 1, 5) * s,
                Color::new(0.016, 0.004, 0.050, 0.97),
            );
        }
        // siete rayos que dan la vuelta desde adentro
        let turn = 1.9 * a;
        for n in 0..7 {
            let an = turn + n as f32 * TAU / 7.0;
            let l = s * 0.80;
            let w = 0.10 + 0.03 * (self.time * 7.0 + n as f32).sin();
            let col = spectrum(n as f32 / 7.0);
            let e = |x: f32| c + Vec2::from_angle(an + x) * vec2(1.16, 0.94) * l;
            draw_triangle(c, e(-w), e(w), alpha(col, 0.42 * k));
            line(c, e(0.0), 1.0, alpha(col, 0.95));
        }
        for n in 0..46 {
            let q = Vec2::from_angle(hash(n as f32, 31.0) * TAU) * hash(n as f32, 32.0).sqrt() * 0.78;
            let q = (c + q * s).floor();
            let on = 0.4 + 0.6 * (self.time * 3.0 + n as f32).sin().abs();
            draw_rectangle(q.x, q.y, 1.0, 1.0, alpha(if n % 5 == 0 { hue(n) } else { pal(19) }, on));
        }
        for n in 0..SPOKES {
            let (p, q) = (c + web(n, 5) * s, c + web(n + 1, 5) * s);
            line(p + 1.0, q + 1.0, 2.0, alpha(hue(n), 0.9));
            line(p, q, 1.0, pal(19));
        }
    }

    /// Un pedazo de cielo dando vueltas.
    fn draw_pane(&self, m: &Bit, r: f32) {
        let n = m.kind as usize;
        let q = pane(n);
        let mid = q.iter().sum::<Vec2>() * 0.25;
        // gira de canto, como una carta
        let flip = (m.ang * 1.2 + 0.4).cos();
        let axis = Vec2::from_angle(hash(n as f32, 40.0) * PI);
        let side = vec2(-axis.y, axis.x);
        let q = q.map(|p| {
            let p = rot((p - mid) * r * m.k, m.ang * 0.35);
            m.pos + axis * p.dot(axis) + side * p.dot(side) * flip
        });
        let out = 1.0 - ease(1.5, 2.0, m.t);
        let hue = spectrum(hash(n as f32, 21.0) + 0.3 * m.ang);
        let lit = flip.abs();
        // de frente refleja; de canto se ve oscuro
        let g = 0.16 + 0.34 * lit;
        let shine = if m.t > 0.22 && hash(n as f32, 44.0) > 0.45 {
            0.62 * ease(0.95, 0.985, lit)
        } else {
            0.0
        };
        let mix = |v: f32, h: f32| (v + g * h) * (1.0 - shine) + shine;
        let col = Color::new(mix(0.10, hue.r), mix(0.16, hue.g), mix(0.30, hue.b), 1.0);
        let soft = if m.kind % 4 == 0 { 0.52 } else { 0.86 };
        draw_triangle(q[0], q[1], q[2], alpha(col, soft * out));
        draw_triangle(q[0], q[2], q[3], alpha(col, soft * 0.86 * out));
        for k in 0..4 {
            let (p, z) = (q[k], q[(k + 1) % 4]);
            line(p, z, 1.0, alpha(if k % 2 == 0 { pal(19) } else { hue }, 0.9 * out));
        }
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// Cómo se ve el jefe en este cuadro: corrimiento, escala y luz (`None`: tal cual).
    fn boss_stand(&self) -> Option<(Vec2, f32, Vec4)> {
        let i = self.intro.as_ref().filter(|_| self.stage == Stage::Boss)?;
        let b = self.bounds;
        let a = i.a;
        let u = a - i.hit;
        match i.show {
            Show::Burst => {
                let r = i.radius(b);
                if u < 0.0 {
                    // todavía adentro: empuja hacia afuera
                    let x = 0.62 * r - 0.62 * r * ease(0.0, i.hit, a);
                    return Some((vec2(x, 0.0), 1.0, Vec4::ZERO));
                }
                // sale disparada hacia ti y regresa a su lugar
                let k = 1.0 + 0.80 * (1.0 - ease(0.0, 1.0, u)) * ease(-0.12, 0.10, u);
                let x = -b.x * 0.22 * (PI * (u / 1.5).clamp(0.0, 1.0)).sin();
                Some((vec2(x, 0.0), k, Vec4::ZERO))
            }
            Show::Deep => {
                // mientras su doble tapa la cámara, ella todavía no está
                if a < 1.15 {
                    return Some((vec2(9999.0, 0.0), 1.0, Vec4::ZERO));
                }
                let k = 1.0 + 1.5 * (1.0 - ease(1.15, 2.1, a));
                let dark = 1.0 - ease(i.hit - 0.12, i.hit + 0.30, a);
                Some((
                    vec2(b.x * 0.05, b.y * 0.55) * (1.0 - ease(1.15, 1.85, a)),
                    k,
                    vec4(0.10, 0.10, 0.26, 0.97 * dark),
                ))
            }
            Show::Gate => {
                let dark = 1.0 - ease(i.hit - 0.25, i.hit + 0.05, a);
                Some((Vec2::ZERO, 1.0, vec4(0.20, 0.10, 0.26, 0.95 * dark)))
            }
            _ => None,
        }
    }

    /// El jefe, donde y como toque.
    pub fn draw_boss(&self, mats: &Mats) {
        let Some(boss) = &self.boss else { return };
        if self.offstage() {
            return;
        }
        let t = self.time;
        let big = &mats.beasts;
        if let Some((h, c)) = self.heart().and_then(|h| Some((h, h.called.as_ref()?))) {
            // títere del Corazón
            let (at, k) = (c.door(), c.size());
            if k > 0.02 {
                big.sick.set(c.sick(h.beat, t));
                boss.paint(t, at * (1.0 - k), k, big);
                big.sick.set(Vec4::ZERO);
            }
            return;
        }
        let Some((shift, k, air)) = self.boss_stand() else {
            if !boss.paint(t, Vec2::ZERO, 1.0, big) {
                boss.draw(t, None);
            }
            return;
        };
        if shift.x > 9000.0 {
            return;
        }
        // crece y se encoge desde su centro
        let mut v = Vec::new();
        boss.targets(&mut v);
        let c = if v.is_empty() {
            self.bounds * vec2(0.76, 0.5)
        } else {
            v.iter().copied().sum::<Vec2>() / v.len() as f32
        };
        big.air.set(air);
        boss.paint(t, c * (1.0 - k) + shift, k, big);
        big.air.set(Vec4::ZERO);
    }

    /// Lo que va detrás de todos.
    pub fn draw_intro_back(&self, mats: &Mats) {
        let Some(i) = self.on_stage() else { return };
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let big = &mats.beasts;
        let hush = i.hush();
        if hush > 0.01 {
            draw_rectangle(-4.0, -4.0, b.x + 8.0, b.y + 8.0, Color::new(0.010, 0.004, 0.045, hush));
        }
        match i.show {
            Show::Deep => {
                for m in &i.bits {
                    self.draw_small_jelly(m, hush);
                }
                // primero se le ve la sombra, allá abajo
                if let (Some(d), true) = (&i.double, a < 0.05) {
                    let k = 2.5;
                    let c = vec2(b.x * 0.76, b.y * 0.5);
                    let u = ease(1.1, OMEN + 0.1, t);
                    if u > 0.0 {
                        let at = b * vec2(0.92, 1.75).lerp(vec2(0.66, 0.62), u);
                        big.air.set(vec4(0.10, 0.09, 0.24, 0.97));
                        d.paint(self.time, at - c * k, k, big);
                        big.air.set(Vec4::ZERO);
                    }
                }
            }
            Show::Gate => {
                // el cuarto oscuro donde lo tenían
                let k = if a < 0.0 {
                    ((t - 0.25) / 0.6).clamp(0.0, 1.0)
                } else {
                    1.0 - ease(1.1, 1.9, a)
                };
                let x0 = Self::gate_x(b) + 4.0;
                draw_rectangle(
                    x0,
                    -4.0,
                    b.x - x0 + 8.0,
                    b.y + 8.0,
                    Color::new(0.022, 0.010, 0.050, 0.94 * k),
                );
            }
            Show::Breach => {
                for n in 0..2 {
                    if let Some((path, k, tint)) = Self::shadow(i, b, n) {
                        let pts: Vec<Vec2> = (0..26).map(|s| path(s as f32 * 9.0 * k)).collect();
                        big.air.set(tint);
                        draw_serpent(big, &pts, k, self.time, 0.0);
                        big.air.set(Vec4::ZERO);
                    }
                }
                // columnas de fuego por donde sale y por donde se mete
                for (x, from) in [(0.20f32, 0.0f32), (0.81, 1.10)] {
                    let u = (a - from) / 0.9;
                    if (0.0..1.0).contains(&u) {
                        let h = b.y * 0.75 * (1.0 - u) * ease(0.0, 0.12, u);
                        for (dx, w) in [(-26.0, 13.0), (0.0, 22.0), (24.0, 15.0)] {
                            let h = h * (0.6 + w / 55.0);
                            if h > 12.0 {
                                big.lava(
                                    vec2(b.x * x + dx, b.y + 10.0),
                                    vec2(b.x * x + dx * 1.5, b.y - h),
                                    w,
                                    true,
                                    self.time + dx,
                                );
                            }
                        }
                    }
                }
            }
            Show::Crash if t < OMEN + 0.1 => {
                // chispazos entre las dos orillas, cada vez más seguidos
                let step = (self.time * 11.0).floor();
                let much = ease(0.5, 3.1, t);
                if hash(step, 7.0) < 0.12 + 0.55 * much {
                    let x = b.x * (0.70 + 0.16 * hash(step, 9.0));
                    let c = if hash(step, 4.0) < 0.5 { pal(18) } else { pal(10) };
                    bolt(
                        vec2(x, -4.0),
                        vec2(b.x * (0.70 + 0.16 * hash(step, 12.0)), b.y + 4.0),
                        46.0,
                        step,
                        1.0 + (2.0 * much).floor(),
                        c,
                    );
                }
            }
            Show::Magnet => {
                let c = b * vec2(0.75, 0.5);
                for m in &i.bits {
                    self.draw_scrap(m);
                }
                if a < 0.35 && i.big > 1.02 {
                    // una bola de fierros que late
                    let r = 6.0 + 7.0 * (i.big - 1.0) + 1.2 * (self.time * 9.0).sin();
                    let step = (self.time * 14.0).floor();
                    for n in 0..3 {
                        let q = Vec2::from_angle(hash(step, n as f32) * TAU)
                            * (r + 26.0 + 30.0 * hash(step, 5.0 + n as f32));
                        bolt(c, c + q, 9.0, step + n as f32, 1.0, pal(18));
                    }
                    disc(c, r + 1.0, pal(25));
                    disc(c, r, pal(23));
                    for n in 0..9 {
                        let q =
                            c + Vec2::from_angle(n as f32 * 0.7 + self.time) * r * (0.35 + 0.6 * hash(n as f32, 2.0));
                        draw_rectangle(q.x.floor() - 2.0, q.y.floor() - 1.0, 4.0, 3.0, pal([22, 21, 24][n % 3]));
                    }
                    disc(c, r * 0.34, pal(9));
                    disc(c, r * 0.20, pal(11));
                }
            }
            Show::Sea => {
                // pares de ojos bajo el agua, del color de su cabeza
                let Some((c, k)) = i.whirl(b) else { return };
                for n in 0..5 {
                    let from = 1.0 + 0.36 * n as f32;
                    let up = ease(from, from + 0.25, t) * (1.0 - ease(0.0, 0.3 + 0.35 * n as f32, a));
                    if up < 0.05 {
                        continue;
                    }
                    let an = n as f32 * TAU / 5.0 + 0.5 + 0.35 * t;
                    let p = c + Vec2::from_angle(an) * vec2(86.0, 60.0) * (0.55 + 0.20 * k);
                    let h = crate::hidra::hue(n as u8);
                    // parpadean cada quien a su tiempo
                    let lid = if (t * 0.9 + n as f32 * 0.37).fract() < 0.07 {
                        0.2
                    } else {
                        1.0
                    };
                    for s in [-1.0, 1.0] {
                        let q = p + vec2(9.0 * s, 1.5 * s);
                        let (w, e) = (6.4 * up, 3.6 * up * lid);
                        draw_ellipse(q.x, q.y, w + 1.5, e + 1.5, 14.0 * s, Color::new(0.0, 0.02, 0.06, 0.8));
                        draw_ellipse(q.x, q.y, w, e, 14.0 * s, Color::new(h.x, h.y, h.z, 1.0));
                        draw_rectangle(q.x.floor(), (q.y - e).floor(), 1.0, (2.0 * e).max(1.0), pal(25));
                    }
                }
            }
            Show::Lanterns => {
                for m in &i.bits {
                    self.draw_lantern_bit(m);
                }
            }
            Show::Shatter => self.draw_cracked_sky(i),
            _ => {}
        }
    }

    /// Lo que va delante de los jefes (tu nave siempre queda encima).
    pub fn draw_intro_front(&self, mats: &Mats) {
        let Some(i) = self.on_stage() else { return };
        let b = self.bounds;
        let (t, a) = (i.t, i.a);
        let big = &mats.beasts;
        match i.show {
            Show::Burst => {
                let r = i.radius(b);
                if a < i.hit {
                    let s = (r * 1.2).ceil();
                    let at = i.rock + rand_dir() * if a > 0.0 { 1.6 } else { 0.0 };
                    let mut p = Pose::new(Vec2::splat(s * 2.0), Vec2::splat(s), self.time);
                    // cada golpe abre más las grietas
                    let knock = KNOCKS
                        .iter()
                        .map(|k| if t > *k { (-(t - k) * 5.0).exp() } else { 0.0 })
                        .sum::<f32>();
                    let g = 0.62 * ease(1.1, OMEN, t) + 0.25 * knock + 0.4 * ease(0.0, i.hit, a);
                    p.p[0] = vec4(r, g.clamp(0.0, 1.0), 0.0, Self::rock_turn(i));
                    p.p[1] = vec4(-1.0, 0.0, 0.0, 0.0);
                    // la punta del taladro ya va por fuera
                    if a > 0.0 {
                        self.draw_drill_hole(i, r);
                    }
                    big.draw(&big.asteroid, at, &p);
                }
                for m in &i.bits {
                    let s = (r * 0.62 * m.k).ceil();
                    let mut p = Pose::new(Vec2::splat(s * 2.0), Vec2::splat(s), self.time);
                    p.p[0] = vec4(r, 1.0, 1.0, m.ang);
                    p.p[1] = vec4(-1.0, 0.0, (1.0 - m.t * 0.8).max(0.0), m.kind as f32);
                    let c = site(m.kind as usize);
                    p.p[2] = vec4(c.x, c.y, m.k, 0.0);
                    big.draw(&big.asteroid, m.pos, &p);
                }
            }
            Show::Deep => {
                // pasa por enfrente de la cámara, tapándolo todo
                if let (Some(d), true) = (&i.double, a > 0.0 && a < 1.4) {
                    let k = 3.7;
                    let c = vec2(b.x * 0.76, b.y * 0.5);
                    // frena un momento cuando la tienes encima
                    let u = a / 1.4;
                    let u = u + 0.11 * (u * TAU).sin();
                    let at = b * vec2(0.40, 1.95).lerp(vec2(0.98, -1.05), u);
                    big.air.set(vec4(0.07, 0.07, 0.20, 0.97));
                    d.paint(self.time, at - c * k, k, big);
                    big.air.set(Vec4::ZERO);
                }
            }
            Show::Gate => {
                let gap = Self::gate_gap(i, b);
                let x0 = Self::gate_x(b);
                let shown = t > 0.25 && gap < b.y * 0.56;
                if shown {
                    let size = vec2(b.x - x0 + 6.0, b.y + 8.0);
                    let mut p = Pose::new(size, Vec2::ZERO, self.time);
                    let leak = if a < 0.0 {
                        0.85 * ease(1.6, OMEN, t)
                    } else {
                        1.0 - 0.7 * ease(0.8, 1.5, a)
                    };
                    let locks = [1.70f32, 2.30, 2.90].iter().filter(|x| t < **x).count();
                    p.p[0] = vec4(
                        gap,
                        leak,
                        if t > 0.85 { locks as f32 } else { 0.0 },
                        (b.y * 0.5 + 4.0).floor(),
                    );
                    p.p[1] = vec4(ease(0.0, 0.5, t) * (1.0 - ease(1.2, 2.2, a)), 0.0, 0.0, 0.0);
                    big.draw(&big.gate, vec2(x0, -4.0), &p);
                }
                if let Some((c, k)) = Self::gate_scan(i, b) {
                    let an = Self::scan_angle(i);
                    let l = b.x * 1.1;
                    let (p, q) = (c + Vec2::from_angle(an - 0.07) * l, c + Vec2::from_angle(an + 0.07) * l);
                    draw_triangle(c, p, q, Color::new(1.0, 0.35, 0.90, 0.20 * k));
                    line(c, p, 1.0, alpha(pal(29), 0.8 * k));
                    line(c, q, 1.0, alpha(pal(29), 0.8 * k));
                }
            }
            Show::Breach => {
                // salta sobre ti: así de grande es
                let u = a / 1.15;
                if (0.0..1.5).contains(&u) {
                    let k = 2.5;
                    let step = 9.0 * k / (b.x * 1.25);
                    let pts: Vec<Vec2> = (0..26).map(|s| Self::leap(u * 1.02 - s as f32 * step, b)).collect();
                    if pts.iter().any(|p| p.y < b.y + 90.0) {
                        draw_serpent(big, &pts, k, self.time, ease(0.3, 0.6, u) * (1.0 - ease(0.7, 0.9, u)));
                    }
                }
            }
            Show::Shatter => {
                let r = web_core(b).1;
                for m in &i.bits {
                    self.draw_pane(m, r);
                }
            }
            Show::Crash => {
                let u = a - i.hit;
                if (0.0..1.2).contains(&u) {
                    let c = self.seam();
                    let step = (self.time * 18.0).floor();
                    for n in 0..4 {
                        let s = step + n as f32 * 3.0;
                        let q = |y: f32, z: f32| c + vec2((hash(s, z) - 0.5) * 70.0, y * b.y * 0.17);
                        if hash(s, 1.0) > 0.35 * u {
                            bolt(
                                q(-1.0, 2.0),
                                q(1.0, 6.0),
                                20.0,
                                s,
                                if n == 0 { 3.0 } else { 1.0 },
                                if n % 2 == 0 { pal(19) } else { pal(18) },
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// El hoyo por donde asoma la punta.
    fn draw_drill_hole(&self, i: &Intro, r: f32) {
        let q = i.rock + vec2(-r * 0.92, 0.0);
        let k = ease(0.0, i.hit, i.a);
        for n in 0..10 {
            let an = PI + (n as f32 / 9.0 - 0.5) * 2.4;
            let l = (30.0 + 46.0 * hash(n as f32, (self.time * 20.0).floor())) * k;
            line(q, q + Vec2::from_angle(an) * l, 2.0, pal([11, 10, 9][n % 3]));
        }
    }

    fn draw_small_jelly(&self, m: &Bit, hush: f32) {
        let t = self.time + m.ang;
        let beat = 1.0 + 0.16 * (t * 5.0).sin();
        let r = 6.0 * m.k * beat;
        let c = if m.ang > PI { pal(28) } else { pal(18) };
        let dim = 0.35 + 0.65 * (1.0 - hush);
        for k in 0..3 {
            let x0 = m.pos.x + (k as f32 - 1.0) * r * 0.5;
            let mut p = vec2(x0, m.pos.y);
            for s in 1..5 {
                let q = vec2(
                    x0 + 1.6 * m.k * (t * 6.0 - s as f32 + k as f32).sin(),
                    m.pos.y + s as f32 * 4.0 * m.k,
                );
                line(p, q, 1.0, alpha(c, 0.7 * dim));
                p = q;
            }
        }
        disc(m.pos, r + 1.0, alpha(pal(25), 0.7));
        disc(m.pos, r, alpha(c, 0.55 * dim));
        disc(m.pos - vec2(0.0, r * 0.3), r * 0.45, alpha(pal(29), 0.9 * dim));
    }

    fn draw_scrap(&self, m: &Bit) {
        let (s, c) = (m.ang.sin(), m.ang.cos());
        let axis = vec2(c, s) * 4.5 * m.k;
        let side = vec2(-s, c) * 2.2 * m.k;
        let p = m.pos.floor();
        let (dark, mid, lit) = (pal(25), pal([22, 23, 6, 22, 4][m.kind as usize]), pal(21));
        draw_line(p.x - axis.x, p.y - axis.y, p.x + axis.x, p.y + axis.y, 5.0 * m.k, dark);
        draw_line(
            p.x - axis.x * 0.8,
            p.y - axis.y * 0.8,
            p.x + axis.x * 0.8,
            p.y + axis.y * 0.8,
            3.2 * m.k,
            mid,
        );
        if m.kind < 3 {
            // un trozo de ala o de antena
            let q = p + side * 1.6;
            draw_line(p.x, p.y, q.x, q.y, 1.0, lit);
        }
        draw_rectangle(p.x - 1.0, p.y - 1.0, 2.0, 1.0, lit);
    }

    fn draw_lantern_bit(&self, m: &Bit) {
        let glow = 0.75 + 0.25 * (m.t * 5.0 + m.ang).sin();
        let p = (m.pos + vec2(2.0 * (m.t * 1.9 + m.ang).sin(), 0.0)).floor();
        let (w, h) = ((5.0 * m.k).round(), (7.0 * m.k).round());
        let (c0, c1) = [(7, 9), (8, 10), (9, 11), (26, 9)][m.kind as usize % 4];
        draw_rectangle(
            p.x - w * 0.5 - 1.0,
            p.y - h * 0.5 - 1.0,
            w + 2.0,
            h + 2.0,
            alpha(pal(25), 0.7),
        );
        draw_rectangle(p.x - w * 0.5, p.y - h * 0.5, w, h, pal(c0));
        draw_rectangle(
            p.x - w * 0.5 + 1.0,
            p.y - h * 0.5 + 1.0,
            w - 2.0,
            h - 2.0,
            alpha(pal(c1), glow),
        );
        draw_rectangle(p.x - 1.0, p.y, 2.0, (h * 0.5 - 1.0).max(1.0), alpha(pal(19), glow));
        draw_rectangle(p.x - w * 0.5 + 1.0, p.y - h * 0.5 - 2.0, w - 2.0, 1.0, pal(25));
    }

    /// Halos de lo que anda suelto.
    pub fn intro_glow(&self, spot: &dyn Fn(Vec2, f32, Color)) -> usize {
        let Some(i) = self.on_stage() else { return 0 };
        match i.show {
            Show::Lanterns => {
                for m in &i.bits {
                    spot(m.pos, 17.0 * m.k, Color::new(1.0, 0.52, 0.16, 0.50));
                }
                i.bits.len()
            }
            Show::Deep => {
                for m in &i.bits {
                    let c = if m.ang > PI {
                        Color::new(1.0, 0.36, 0.86, 0.34)
                    } else {
                        Color::new(0.30, 0.86, 1.0, 0.34)
                    };
                    spot(m.pos, 20.0 * m.k, c);
                }
                i.bits.len()
            }
            _ => 0,
        }
    }

    pub fn intro_lights(&self, v: &mut Vec<Light>) {
        let Some(i) = self.on_stage() else { return };
        let b = self.bounds;
        let mut add = |pos: Vec2, radius: f32, color: Vec3, intensity: f32| {
            v.push(Light {
                pos,
                z: 20.0,
                radius,
                color,
                intensity,
            });
        };
        match i.show {
            Show::Burst if i.a < i.hit => add(
                i.rock - vec2(i.radius(b) * 0.7, 0.0),
                150.0,
                vec3(1.0, 0.5, 0.16),
                1.6 * ease(1.2, OMEN, i.t),
            ),
            Show::Gate if i.a < 1.5 => {
                // la alarma da vueltas
                let an = self.time * 4.2;
                add(
                    vec2(Self::gate_x(b) - 30.0, b.y * (0.5 + 0.4 * an.sin())),
                    170.0,
                    vec3(1.0, 0.16, 0.16),
                    1.5,
                );
            }
            Show::Magnet if i.a < 0.3 => add(b * vec2(0.75, 0.5), 60.0 + 40.0 * i.big, vec3(1.0, 0.7, 0.35), 1.1),
            Show::Shatter if i.a < i.end => {
                let c = spectrum(0.35 * self.time);
                let k = i.reach() * (1.0 - ease(i.hit + 0.6, i.end, i.a));
                add(
                    web_core(b).0,
                    90.0 + 190.0 * k,
                    vec3(0.4 + 0.6 * c.r, 0.4 + 0.6 * c.g, 0.4 + 0.6 * c.b),
                    0.5 + 1.3 * k + 0.8 * i.ring(),
                );
            }
            Show::Lanterns => {
                for m in i.bits.iter().step_by(9).take(5) {
                    add(m.pos, 70.0, vec3(1.0, 0.62, 0.25), 0.9);
                }
            }
            _ => {}
        }
    }

    /// Las franjas de cine: van detrás de los números, para que se sigan leyendo.
    pub fn draw_bars(&self) {
        if self.cine < 0.02 {
            return;
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        let h = (24.0 * self.cine).round();
        let c = Color::new(0.012, 0.006, 0.03, 0.90);
        draw_rectangle(0.0, 0.0, vw, h, c);
        draw_rectangle(0.0, vh - h, vw, h, c);
    }

    /// El nombre de quien llega.
    pub fn draw_card(&self, txt: &Txt, mats: &Mats, lx: f32) {
        let Some(c) = &self.card else { return };
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = c.t;
        let size = [32u16, 24, 16, 8]
            .into_iter()
            .find(|s| txt.width(&c.name, *s) < vw * 0.62)
            .unwrap_or(8);
        let (w, wide) = (txt.width(&c.name, size), txt.width(&c.sub, 8));
        let tall = size as f32 * 0.78;
        // entra corriendo desde la izquierda y se va por donde vino
        let come = 1.0 - (1.0 - (t / 0.24).clamp(0.0, 1.0)).powi(3);
        let go = ((t - 2.55) / 0.35).clamp(0.0, 1.0).powi(2);
        let span = lx + w.max(wide * 0.6) + 34.0;
        let x = (-(1.0 - come) * span - go * span).round();
        let (y1, y0) = (vh - 24.0, vh - 24.0 - tall - 13.0);
        let ink = ramp_color(c.ramp, 0.78);
        // una placa de canto cortado
        let cut = 20.0;
        let r = x + span;
        let plate = Color::new(0.03, 0.02, 0.07, 0.84);
        draw_rectangle(x - 400.0, y0, r - x + 400.0 - cut, y1 - y0, plate);
        draw_triangle(vec2(r - cut, y0), vec2(r, y0), vec2(r - cut, y1), plate);
        draw_rectangle(x - 400.0, y0 - 2.0, r - x + 400.0 + 2.0, 2.0, ink);
        draw_line(r + 1.0, y0, r + 1.0 - cut, y1, 2.0, ink);
        gl_use_material(&mats.text_ui);
        let base = y1 - 6.0;
        let k = size as f32 / 8.0;
        txt.draw(&c.name, x + lx + k * 0.5, base + k * 0.5, size, pal(25));
        // un destello la recorre al llegar
        let lit = if t < 0.30 { pal(19) } else { ink };
        txt.draw(&c.name, x + lx, base, size, lit);
        let n = c.sub.chars().count();
        let shown = ((t - 0.35) * 46.0).max(0.0) as usize;
        if !c.sub.is_empty() && go <= 0.0 {
            let s = crate::idioma::tr(&c.sub);
            let s: String = s.chars().take(shown.min(n + 40)).collect();
            txt.draw(&s, lx + 1.0, vh - 9.0, 8, pal(20));
        }
        gl_use_material(&mats.ui);
        if t > 0.16 && t < 0.62 {
            let u = (t - 0.16) / 0.46;
            let q = x + lx + (w + 60.0) * u - 30.0;
            draw_rectangle(q, y0 + 1.0, 3.0, y1 - y0 - 2.0, alpha(WHITE, 0.8 * (1.0 - u)));
            draw_rectangle(q - 7.0, y0 + 1.0, 5.0, y1 - y0 - 2.0, alpha(ink, 0.5 * (1.0 - u)));
        }
    }
}
