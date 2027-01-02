//! Tus otras versiones no llegan solas: cada una vive en su realidad, y ahí es donde se gana, igual
//! que la oscura en el agujero negro. Mientras dura la grieta está ahí, en lo suyo, y hay que hacer
//! algo con ella: volar en su ala, darle de comer, encerrarla con tu estela, darle cuerda, doblarla,
//! pedirla de deseo o ganar su trono. Si la grieta se cierra antes, ahí sigue para la próxima vez.
//! Nada se guarda: la colección es de esta partida, y empieza solo con la tuya.

use crate::dibujo::{disc, line, ring};
use crate::flota::{gray, paint_ship, Form, FORMS};
use crate::gfx::*;
use crate::grieta::{Phase, World, DUO_RULE};
use crate::idioma::settled;
use crate::juego::*;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

/// 1914: segundos pegado a su ala, y qué tan cerca hay que ir.
const WING: f32 = 6.0;
const WING_R: f32 = 36.0;
/// 65 000 000: presas que hay que tirarle.
pub const MEALS: u32 = 6;
/// 1982: veces que hay que encerrarla.
pub const LOOPS: u32 = 2;
/// 0: vueltas de cuerda, en el sentido de las agujas.
pub const LAPS: u32 = 3;
/// A4: los dobleces (de 0 a 1 de la hoja), y lo que dura la hoja si solo vienes a doblar.
const CREASES: [(Vec2, Vec2); 5] = [
    (vec2(0.28, 0.20), vec2(0.84, 0.80)),
    (vec2(0.84, 0.20), vec2(0.28, 0.80)),
    (vec2(0.22, 0.50), vec2(0.90, 0.50)),
    (vec2(0.56, 0.86), vec2(0.56, 0.14)),
    (vec2(0.40, 0.68), vec2(0.72, 0.32)),
];
const SHEET: f32 = 55.0;
/// Entre dos, lo menos y lo más que se queda en la hoja quien solo vino a acompañar.
const VISIT: (f32, f32) = (8.0, 30.0);
/// Qué tan cerca del doblez hay que ir, y qué tan rápido se deja doblar.
const BEAD_R: f32 = 21.0;
const BEAD_V: f32 = 125.0;

impl World {
    /// La nave que vive en esa realidad.
    pub fn ship(self) -> Option<Form> {
        match self {
            World::Night => Some(Form::Night),
            World::War => Some(Form::War),
            World::Dino => Some(Form::Dino),
            World::Throne => Some(Form::Throne),
            World::Page => Some(Form::Paper),
            World::Grid => Some(Form::Light),
            World::Still => Some(Form::Minute),
            World::Duel => None,
        }
    }
}

impl Form {
    /// De qué realidad es. (La tuya es de aquí, y la oscura, del agujero negro.)
    pub fn realm(self) -> Option<World> {
        [
            World::Night,
            World::War,
            World::Dino,
            World::Throne,
            World::Page,
            World::Grid,
            World::Still,
        ]
        .into_iter()
        .find(|w| w.ship() == Some(self))
    }

    /// Dónde está y cómo se gana.
    pub fn find(self) -> [&'static str; 2] {
        match self {
            Form::Night => [
                "VIVE EN LA REALIDAD 11:11",
                "ATRAPA UNA ESTRELLA DORADA Y PIDE QUE VENGA CONTIGO",
            ],
            Form::War => [
                "VUELA EN LA REALIDAD 1914",
                "PÉGATE A SU ALA EN PLENA BATALLA HASTA QUE TE ACEPTE",
            ],
            Form::Dino => [
                "CAZA EN LA REALIDAD 65 000 000",
                "DERRIBA PRESAS PARA ELLA HASTA QUE SE LLENE",
            ],
            Form::Throne => [
                "REINA EN LA REALIDAD 404",
                "GANA AHÍ SIENDO TÚ EL JEFE FINAL Y EL TRONO TE SIGUE",
            ],
            Form::Paper => [
                "ESTÁ SIN DOBLAR EN LA REALIDAD A4",
                "SIGUE LOS DOBLECES PUNTEADOS HASTA ARMARLA",
            ],
            Form::Light => ["CORRE EN LA REALIDAD 1982", "ENCIÉRRALA DOS VECES CON TU ESTELA"],
            Form::Minute => [
                "ESTÁ DETENIDA EN LA REALIDAD 0",
                "DALE CUERDA: TRES VUELTAS A SU ALREDEDOR, COMO LAS AGUJAS",
            ],
            Form::Eclipse => [
                "SIGUE CONGELADA EN EL BORDE DEL AGUJERO NEGRO",
                "ENTRA AHÍ, ACÉRCATE A ELLA Y SÁCALA",
            ],
            Form::Own => ["", ""],
        }
    }

    /// Lo que hay que hacer, en dos o tres palabras, debajo de ella.
    fn task(self) -> &'static str {
        match self {
            Form::War => "VUELA EN SU ALA",
            Form::Dino => "DALE DE COMER",
            Form::Light => "ENCIÉRRALA",
            Form::Minute => "DALE CUERDA",
            Form::Paper => "SIGUE EL DOBLEZ",
            _ => "",
        }
    }
}

/// Lo que se avisa al llegar a su realidad, mientras miras.
pub fn arrival_hint(w: World) -> &'static str {
    match w {
        World::War => "AQUÍ VUELA OTRA VERSIÓN DE TI: PÉGATE A SU ALA",
        World::Night => "AQUÍ VIVE OTRA VERSIÓN DE TI: PÍDELA DE DESEO",
        World::Dino => "AQUÍ CAZA OTRA VERSIÓN DE TI: DALE DE COMER",
        World::Throne => "GANA, Y ESTE TRONO SE VA CONTIGO",
        World::Still => "AQUÍ SE DETUVO OTRA VERSIÓN DE TI: DALE CUERDA",
        World::Grid => "AQUÍ CORRE OTRA VERSIÓN DE TI: ENCIÉRRALA",
        World::Page => "AQUÍ HAY OTRA VERSIÓN DE TI SIN DOBLAR: ÁRMALA",
        World::Duel => "",
    }
}

/// Tu otra versión, dentro de su realidad.
pub struct Meet {
    pub form: Form,
    pub pos: Vec2,
    vel: Vec2,
    face: f32,
    /// Cuánto llevas de lo que hay que hacer (0..1), y lo que se ve, que va detrás.
    pub k: f32,
    shown: f32,
    t: f32,
    /// Ya es tuya: segundos que lleva volando a tu lado.
    pub won: Option<f32>,
    /// Comidas, encierros, vueltas o dobleces que van.
    n: u32,
    /// Lo que descansa antes de su siguiente carrera, o lo que le falta para llegar a su presa.
    wait: f32,
    goal: Vec2,
    /// El reloj: en qué ángulo ibas, y cuánta cuerda lleva (radianes).
    at: Option<f32>,
    turn: f32,
    /// La hoja: cuánto llevas del doblez de ahora (0..1).
    bead: f32,
    cheer: f32,
}

impl Meet {
    fn new(form: Form, pos: Vec2) -> Meet {
        Meet {
            form,
            pos,
            vel: Vec2::ZERO,
            face: 0.0,
            k: 0.0,
            shown: 0.0,
            t: 0.0,
            won: None,
            n: 0,
            wait: 1.4,
            goal: pos,
            at: None,
            turn: 0.0,
            bead: 0.0,
            cheer: 0.0,
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.pos *= k;
        self.goal *= k;
    }

    fn wild(&self) -> bool {
        self.won.is_none()
    }
}

fn crease(i: usize, b: Vec2) -> (Vec2, Vec2) {
    let (a, z) = CREASES[i.min(CREASES.len() - 1)];
    (a * b, z * b)
}

/// Gira `a` hacia `to`, lo que dé el tiempo.
fn turn_to(a: f32, to: f32, k: f32) -> f32 {
    let mut d = (to - a).rem_euclid(TAU);
    if d > PI {
        d -= TAU;
    }
    a + d * k.clamp(0.0, 1.0)
}

/// Con PULSO_FLOTA, en las pruebas, ya las traes todas.
fn all_ships() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    DEBUG && *ON.get_or_init(|| std::env::var("PULSO_FLOTA").is_ok())
}

impl Game {
    // ───────────────────────── la colección ─────────────────────────

    /// ¿Ya vuela contigo? La tuya, siempre. Las demás se ganan en su realidad, y entre dos también:
    /// cada quien las suyas, en su pantalla.
    pub fn owns(&self, f: Form) -> bool {
        match f {
            Form::Own => true,
            Form::Eclipse => self.run.dark == crate::eclipse::Dark::Yours,
            _ => self.run.fleet & (1 << f as u16) != 0 || all_ships(),
        }
    }

    /// Cuántas de las otras puedes elegir ahora mismo.
    pub fn fleet_count(&self) -> usize {
        FORMS
            .into_iter()
            .filter(|f| *f != Form::Own && self.has_form(*f))
            .count()
    }

    /// ¿Ya estuviste en su realidad? (Mientras no, en el hangar ni su nombre se sabe.)
    pub fn knows(&self, f: Form) -> bool {
        self.owns(f) || f.realm().is_some_and(|w| self.run.known & (1 << w as u16) != 0)
    }

    /// Sin ceremonia: para las pruebas y los atajos.
    pub fn grant_form(&mut self, f: Form) {
        match f {
            Form::Own => {}
            Form::Eclipse => self.run.dark = crate::eclipse::Dark::Yours,
            _ => self.run.fleet |= 1 << f as u16,
        }
    }

    /// La ganaste: desde ahora está en tu hangar, y si quieres te vas en ella de una vez.
    pub fn earn_form(&mut self, f: Form, at: Vec2) {
        if self.owns(f) {
            return;
        }
        self.grant_form(f);
        self.banners.clear();
        self.banner(f.name(), "AHORA VUELA CONTIGO", f.ramp());
        self.snd(Sfx::Victory);
        self.snd(Sfx::Fusion);
        self.flash = self.flash.max(0.5);
        self.shake = self.shake.max(8.0);
        self.slowmo = self.slowmo.max(0.7);
        self.fx.phase(at);
        for i in 0..3 {
            self.ring_fx(at, 110.0 + 80.0 * i as f32, 0.6, f.ramp());
        }
        self.parts.burst(at, f.ramp(), 50, 200.0, 0.8);
        self.parts.burst(at, Ramp::Gold, 30, 150.0, 0.8);
        self.invuln = self.invuln.max(2.0);
        self.flota.found = Some(f);
        self.flota.due = true;
        // (el trono y la hoja se acaban solos en seguida: el hangar espera a estar de vuelta)
        self.flota.wait = if matches!(f, Form::Throne | Form::Paper) {
            4.0
        } else {
            2.1
        };
        const SAYS: [&str; 3] = [
            "OTRO TÚ. ¿CUÁNTOS PIENSAS JUNTAR?",
            "ESA NO ERA DE AQUÍ. LA ANOTO.",
            "TE ESTÁS VOLVIENDO UNA FLOTA.",
        ];
        if self.run.mind.voice.is_none() {
            self.run.mind.say(SAYS[self.fleet_count() % SAYS.len()]);
        }
        match &mut self.rift.meet {
            Some(m) if m.form == f => {
                m.won = Some(0.0);
                m.k = 1.0;
            }
            _ => {
                self.rift.meet = Some(Meet {
                    won: Some(0.0),
                    k: 1.0,
                    shown: 1.0,
                    ..Meet::new(f, at)
                })
            }
        }
        self.note(&format!("gana la nave {f:?}"));
    }

    // ───────────────────────── encontrarla ─────────────────────────

    /// ¿Hay a quién ganarse en esa realidad?
    pub fn meets_in(&self, w: World) -> Option<Form> {
        let f = w.ship()?;
        (!self.owns(f) && !self.form_lost(f) && !self.rescuing()).then_some(f)
    }

    /// Ya estás del otro lado: ahí anda.
    pub fn start_meet(&mut self, w: World) {
        self.rift.meet = None;
        self.rift.met = false;
        let Some(f) = self.meets_in(w) else { return };
        self.rift.met = true;
        let b = self.bounds;
        let pos = match w {
            World::War => b * vec2(0.46, 0.5),
            World::Dino => b * vec2(0.30, 0.28),
            World::Grid => b * vec2(0.66, 0.40),
            // en el centro del reloj grande: es la aguja que le falta
            World::Still => b * vec2(0.6, 0.44),
            World::Page => b * vec2(0.56, 0.5),
            // (la de la noche baja cuando la pides; y el trono eres tú)
            _ => return,
        };
        let mut m = Meet::new(f, pos);
        if w == World::Still {
            m.face = -PI * 0.5;
        }
        self.rift.meet = Some(m);
    }

    pub fn update_meet(&mut self, pdt: f32) {
        if !self.rift.on() {
            self.rift.meet = None;
            return;
        }
        let Some(mut m) = self.rift.meet.take() else { return };
        let (p, b) = (self.player, self.bounds);
        // entre dos nadie se detuvo a leer la llegada: pasada la regla del lugar, esto
        if self.duo_on() && m.won.is_none() && m.t < DUO_RULE && m.t + pdt >= DUO_RULE {
            if let Some(w) = self.rift.world {
                self.tip = Some((w.title().1.to_string(), arrival_hint(w).to_string(), 6.0));
            }
        }
        m.t += pdt;
        m.cheer = (m.cheer - pdt).max(0.0);
        m.shown += (m.k - m.shown) * (1.0 - (-8.0 * pdt).exp());
        let ease = |rate: f32| 1.0 - (-rate * pdt).exp();
        if let Some(t) = &mut m.won {
            *t += pdt;
            if self.run.form == m.form {
                // ya vas en ella
                return;
            }
            // a tu lado, un poco atrás
            let goal = p + self.ahead(vec2(-24.0, 27.0));
            let step = (goal - m.pos) * ease(4.5);
            m.vel = step / pdt.max(0.004);
            m.pos += step;
            m.face = turn_to(m.face, self.aim, ease(6.0));
            self.rift.meet = Some(m);
            return;
        }
        if self.rift.phase != Phase::In || self.gazing() {
            self.rift.meet = Some(m);
            return;
        }
        match m.form {
            Form::War => {
                // va y viene por en medio de la batalla, dibujando ochos
                let c = b * vec2(0.46, 0.5);
                let to = c + vec2((m.t * 0.42).sin() * b.x * 0.24, (m.t * 0.84).sin() * b.y * 0.24);
                m.vel = (to - m.pos) / pdt.max(0.004);
                m.pos = to;
                m.face = turn_to(m.face, m.vel.to_angle(), ease(7.0));
                if m.pos.distance(p) < WING_R {
                    m.k += pdt / WING;
                    if gen_range(0.0, 1.0) < pdt * 14.0 {
                        let d = p - m.pos;
                        self.parts
                            .spark(m.pos + d * gen_range(0.2, 0.8), d * 0.4, 0.35, 1.0, Ramp::Gold, 1, true);
                    }
                } else {
                    m.k = (m.k - pdt * 0.05).max(0.0);
                }
            }
            Form::Dino => {
                // ronda en círculos; cuando cae una presa, se lanza por ella
                m.wait -= pdt;
                let a = m.t * 1.1;
                let home = b * vec2(0.30, 0.28) + vec2(a.cos() * 56.0, a.sin() * 30.0);
                let (goal, rate) = if m.wait > 0.0 { (m.goal, 7.0) } else { (home, 3.0) };
                let step = (goal - m.pos) * ease(rate);
                m.vel = step / pdt.max(0.004);
                m.pos += step;
                if m.vel.length() > 14.0 {
                    m.face = turn_to(m.face, m.vel.to_angle(), ease(9.0));
                }
            }
            Form::Light => {
                // una carrera en línea recta por la cuadrícula, y descansa
                m.wait -= pdt;
                if m.wait <= 0.0 {
                    m.wait = 2.7;
                    for _ in 0..8 {
                        let d = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y][gen_range(0, 4)];
                        let q = m.pos + d * gen_range(70.0, 130.0);
                        let inside = q.x > b.x * 0.16 && q.x < b.x * 0.9 && q.y > b.y * 0.16 && q.y < b.y * 0.84;
                        if inside && q.distance(p) > 46.0 {
                            m.goal = q;
                            break;
                        }
                    }
                }
                let to = m.goal - m.pos;
                let l = to.length();
                if l > 1.0 {
                    let step = (300.0 * pdt).min(l);
                    m.pos += to / l * step;
                    m.vel = to / l * 300.0;
                    m.face = m.vel.to_angle();
                    if gen_range(0.0, 1.0) < pdt * 50.0 {
                        self.parts.spark(m.pos, -m.vel * 0.1, 0.3, 1.0, Ramp::Magenta, 1, true);
                    }
                } else {
                    m.vel = Vec2::ZERO;
                }
            }
            Form::Minute => {
                // cada vuelta que le das, en el sentido de las agujas, es una vuelta de cuerda
                let d = p - m.pos;
                let an = d.y.atan2(d.x);
                let mut da = (an - m.at.unwrap_or(an)).rem_euclid(TAU);
                if da > PI {
                    da -= TAU;
                }
                m.at = Some(an);
                let r = d.length();
                if (16.0..130.0).contains(&r) && da > 0.0 {
                    m.turn += da;
                }
                let laps = (m.turn / TAU) as u32;
                if laps > m.n && laps < LAPS {
                    m.n = laps;
                    m.cheer = 0.7;
                    self.float_text(m.pos + vec2(0.0, -44.0), settled(format!("{laps}/{LAPS}")), Ramp::Steel);
                    self.snd(Sfx::Tick);
                    self.snd(Sfx::Chime);
                    self.ring_fx(m.pos, 90.0, 0.4, Ramp::Steel);
                }
                m.k = (m.turn / (LAPS as f32 * TAU)).min(1.0);
                // es la aguja grande: gira con la cuerda que le vas dando
                m.face = -PI * 0.5 + m.turn;
            }
            Form::Paper => {
                let i = m.n as usize;
                let (a, z) = crease(i, b);
                let len = a.distance(z).max(1.0);
                let at = a.lerp(z, m.bead);
                if p.distance(at) < BEAD_R {
                    m.bead += BEAD_V * pdt / len;
                    if gen_range(0.0, 1.0) < pdt * 30.0 {
                        self.parts.spark(at, rand_dir() * 30.0, 0.4, 1.0, Ramp::Gold, 1, true);
                    }
                }
                if m.bead >= 1.0 {
                    m.bead = 0.0;
                    m.n += 1;
                    m.cheer = 0.8;
                    m.k = m.n as f32 / CREASES.len() as f32;
                    let n = m.n;
                    self.float_text(
                        z + vec2(0.0, -14.0),
                        settled(format!("{n}/{}", CREASES.len())),
                        Ramp::Gold,
                    );
                    self.snd(Sfx::Flick);
                    self.snd(Sfx::Card);
                    self.flash = self.flash.max(0.12);
                    self.ring_fx(m.pos, 120.0, 0.45, Ramp::Steel);
                    self.parts.burst(m.pos, Ramp::Steel, 18, 110.0, 0.5);
                }
            }
            _ => {}
        }
        let done = m.k >= 1.0;
        let (f, at) = (m.form, m.pos);
        self.rift.meet = Some(m);
        if done {
            self.earn_form(f, at);
        }
    }

    /// Cayó una presa en el mundo de los dinosaurios: la RAPTORA va por ella.
    pub fn meet_meal(&mut self, at: Vec2) {
        let Some(m) = self.rift.meet.as_mut().filter(|m| m.form == Form::Dino && m.wild()) else {
            return;
        };
        m.goal = at;
        m.wait = 0.8;
        m.n += 1;
        m.cheer = 0.6;
        m.k = m.n as f32 / MEALS as f32;
        let n = m.n;
        self.float_text(at + vec2(0.0, -14.0), settled(format!("{n}/{MEALS}")), Ramp::Lime);
        self.snd(Sfx::Grow);
    }

    /// Cerraste un trazo en el mundo de luz: ¿quedó ella adentro?
    pub fn meet_loop(&mut self, pts: &[Vec2]) {
        let gazing = self.gazing();
        let Some(m) = self.rift.meet.as_mut().filter(|m| m.form == Form::Light && m.wild()) else {
            return;
        };
        // (mientras miras dónde caíste todavía no cuenta)
        if !crate::luz::within(m.pos, pts) || gazing {
            return;
        }
        m.n += 1;
        m.cheer = 0.8;
        m.k = m.n as f32 / LOOPS as f32;
        // no se queda a esperar el siguiente
        m.wait = 0.3;
        let (q, n) = (m.pos, m.n);
        self.parts.ring(q, Ramp::Magenta, 34, 150.0, 0.5);
        self.ring_fx(q, 130.0, 0.4, Ramp::Cyan);
        self.float_text(q + vec2(0.0, -18.0), settled(format!("{n}/{LOOPS}")), Ramp::Gold);
        self.snd(Sfx::Neon);
        self.snd(Sfx::Power);
    }

    /// A dónde iría quien quiere ganársela. (Lo usa el piloto de pruebas.)
    pub fn meet_goal(&self) -> Option<Vec2> {
        let m = self.rift.meet.as_ref().filter(|m| m.wild())?;
        if self.rift.phase != Phase::In {
            return None;
        }
        let (p, b) = (self.player, self.bounds);
        let around = |r: f32, lead: f32| {
            let d = p - m.pos;
            m.pos + Vec2::from_angle(d.y.atan2(d.x) + lead) * r
        };
        Some(match m.form {
            Form::War => m.pos + m.vel * 0.3 + vec2(-12.0, 14.0),
            Form::Minute => around(44.0, 0.6),
            Form::Light => around(24.0, 0.9),
            Form::Paper => {
                let (a, z) = crease(m.n as usize, b);
                a.lerp(z, (m.bead + 0.03).min(1.0))
            }
            _ => return None,
        })
    }

    // ───────────────────────── la hoja ─────────────────────────

    /// ¿Se abre la A4 como una grieta más? Solo mientras su nave siga ahí, sin doblar.
    pub fn page_open(&self) -> bool {
        self.meets_in(World::Page).is_some() && !self.world_dark(World::Page)
    }

    /// La A4 cuando solo vienes a doblar: cruzan cosas de papel, y se acaba al armarla o al
    /// terminarse la hoja.
    pub fn update_sheet(&mut self, dt: f32) {
        if self.rescuing() {
            return;
        }
        self.update_page(dt);
        let t = self.rift.t;
        let done = match &self.rift.meet {
            Some(m) => m.won.is_some_and(|w| w > 2.6),
            // ya vas en ella
            None if self.rift.met => t > 3.0,
            // Entre dos, quien ya la tenía vino de visita: acompaña al otro mientras dobla la suya.
            None => t > VISIT.0 && (!self.mate_away() || t > VISIT.1),
        };
        if done {
            // (el premio es por doblarla: quien solo vino de visita, entre dos, se va como llegó)
            self.close_rift(self.rift.met);
        } else if t > SHEET {
            self.banner("SE ACABÓ LA HOJA", "LA GRULLA SE QUEDA SIN DOBLAR", Ramp::Steel);
            self.snd(Sfx::Fading);
            self.close_rift(false);
        }
    }

    /// Cuánto llevas de la hoja, para la barra de arriba.
    pub fn sheet_bar(&self) -> Option<(f32, String)> {
        let m = self.rift.meet.as_ref().filter(|m| m.form == Form::Paper)?;
        let left = (SHEET - self.rift.t).max(0.0).ceil() as i32;
        Some((m.shown, format!("HOJA PARA {left} S")))
    }

    // ───────────────────────── verla ─────────────────────────

    pub fn draw_meet(&self, mats: &Mats) {
        let Some(m) = &self.rift.meet else { return };
        if !matches!(self.rift.phase, Phase::In | Phase::Close) || self.run.form == m.form && !m.wild() {
            return;
        }
        let (t, f, q, b) = (self.time, m.form, m.pos, self.bounds);
        let wild = m.wild();
        // en el mundo de tinta el rojo (y el oro) se leen como peligro: ahí todo esto va en negro
        let inked = self.ink() > 0.5;
        let tone = |c: Color| if inked { gray(c) } else { c };
        let gold = tone(pal(10));
        gl_use_material(&mats.ui);
        if f == Form::Paper && wild {
            // los dobleces: los hechos, marcados; el de ahora, punteado, con su cuenta que avanza
            for i in 0..(m.n as usize).min(CREASES.len()) {
                let (a, z) = crease(i, b);
                line(a, z, 1.0, Color::new(0.30, 0.28, 0.42, 0.55));
                line(
                    a + vec2(0.0, 1.0),
                    z + vec2(0.0, 1.0),
                    1.0,
                    Color::new(1.0, 1.0, 1.0, 0.35),
                );
            }
            let (a, z) = crease(m.n as usize, b);
            let d = dir_or(z - a, Vec2::X);
            let n = vec2(-d.y, d.x);
            let len = a.distance(z);
            let mut s = (t * 26.0).rem_euclid(12.0) - 12.0;
            while s < len {
                let (s0, s1) = (s.max(0.0), (s + 7.0).min(len));
                if s1 > s0 {
                    let done = s1 <= len * m.bead;
                    line(
                        a + d * s0,
                        a + d * s1,
                        if done { 2.0 } else { 1.0 },
                        if done {
                            WHITE
                        } else {
                            Color::new(0.75, 0.50, 0.10, 0.95)
                        },
                    );
                }
                s += 12.0;
            }
            // flechitas que dicen hacia dónde
            for j in 1..4 {
                let c = a.lerp(z, j as f32 / 4.0);
                let col = Color::new(0.75, 0.50, 0.10, 0.8);
                line(c + d * 4.0, c - d * 2.0 + n * 5.0, 1.0, col);
                line(c + d * 4.0, c - d * 2.0 - n * 5.0, 1.0, col);
            }
            let at = a.lerp(z, m.bead);
            let beat = 0.5 + 0.5 * (t * 7.0).sin();
            disc(at, 5.0 + 2.0 * beat, Color::new(0.10, 0.08, 0.20, 0.5));
            ring(at, BEAD_R * (0.55 + 0.1 * beat), alpha(gold, 0.9));
            disc(at, 3.0, WHITE);
        }
        // la nave (parada en el centro del reloj se ve más grande: es la aguja que le falta; y la de
        // papel, mientras se arma)
        let settle = (m.won.unwrap_or(0.0) / 0.8).min(1.0);
        let big = match f {
            Form::Minute => 1.9 - 0.7 * settle,
            Form::Paper => 2.1 - 0.9 * settle,
            _ => 1.2,
        };
        if f == Form::Paper && wild {
            // la hoja de donde sale: un rombo blanco que se va gastando con cada doblez
            let r = 30.0 * (1.0 - 0.8 * m.shown);
            let (up, side) = (vec2(0.0, r), vec2(r, 0.0));
            for (o, c) in [
                (vec2(2.0, 3.0), Color::new(0.10, 0.10, 0.25, 0.25)),
                (Vec2::ZERO, Color::new(0.97, 0.97, 0.99, 0.95)),
            ] {
                draw_triangle(q + o - up, q + o + side, q + o + up, c);
                draw_triangle(q + o - up, q + o - side, q + o + up, c);
            }
            for i in 0..(m.n as usize).min(4) {
                // los dobleces que ya lleva
                let d = Vec2::from_angle(i as f32 * PI * 0.25) * r;
                let w = if i % 2 == 0 { 1.0 } else { 0.5 };
                line(q - d * w, q + d * w, 1.0, Color::new(0.55, 0.58, 0.72, 0.9));
            }
        }
        let g = f.size() * big;
        let near = q.distance(self.player);
        let (mut look, mut state, mut clock) = (vec4(0.0, 0.0, 0.5, m.shown), vec4(0.0, 0.0, 0.0, 1.0), t);
        if m.cheer > 0.0 {
            look.x = 0.6 * m.cheer;
        }
        if wild {
            match f {
                // se va armando con cada doblez
                Form::Paper => {
                    state.y = 0.92 * (1.0 - m.shown).powf(0.7);
                    look.z = 0.0;
                }
                // está parada: sus engranes solo se mueven con la cuerda que le das
                Form::Minute => {
                    clock = m.turn * 2.2;
                    look.z = 0.15 + 0.85 * m.shown;
                }
                Form::War => look.z = 0.9,
                Form::Light => look.z = if m.vel.length() > 1.0 { 1.0 } else { 0.3 },
                _ => {}
            }
        } else {
            look.z = 0.8;
            state.x = 1.0;
        }
        if inked {
            state.z = 4.0;
        }
        let bank = rot(m.vel, -m.face).y * 0.004;
        if !inked {
            disc(q + vec2(3.0, 6.0), 9.0 * g, Color::new(0.02, 0.01, 0.05, 0.22));
        }
        paint_ship(
            &mats.beasts,
            f,
            q.floor(),
            m.face,
            g,
            bank.clamp(-0.4, 0.4),
            look,
            state,
            clock,
        );
        gl_use_material(&mats.ui);
        if !wild {
            return;
        }
        // cuánto te falta: un aro de rayitas, como el de la oscura
        const N: usize = 32;
        let r0 = if f == Form::Minute { 36.0 } else { 30.0 };
        for i in 0..N {
            let u = i as f32 / N as f32;
            let d = Vec2::from_angle(u * TAU - PI * 0.5);
            let on = u < m.shown;
            let k = if on {
                1.0
            } else {
                0.34 + 0.2 * (t * 3.0 - u * 9.0).sin()
            };
            line(
                q + d * (r0 + on as u8 as f32),
                q + d * (r0 + if on { 4.0 } else { 1.5 }),
                1.0,
                alpha(if on { tone(WHITE) } else { gold }, k),
            );
        }
        match f {
            Form::War => {
                // su ala: hasta dónde hay que pegarse
                let inside = near < WING_R;
                for i in 0..20 {
                    let a = i as f32 / 20.0 * TAU + t * 0.8;
                    if i % 2 == 0 || inside {
                        let d = Vec2::from_angle(a);
                        let c = if inside { WHITE } else { alpha(gold, 0.55) };
                        draw_rectangle((q + d * WING_R).x.floor(), (q + d * WING_R).y.floor(), 1.0, 1.0, c);
                    }
                }
                if inside {
                    line(q, self.player, 1.0, alpha(gold, 0.35 + 0.25 * (t * 14.0).sin()));
                }
            }
            Form::Minute => {
                // hacia dónde se le da cuerda: tres flechas que giran como las agujas
                for i in 0..3 {
                    let a = t * 1.5 + i as f32 * TAU / 3.0;
                    let c = q + Vec2::from_angle(a) * 52.0;
                    let tan = Vec2::from_angle(a + PI * 0.5);
                    let rad = Vec2::from_angle(a);
                    let col = alpha(gold, 0.85);
                    line(c - tan * 6.0, c + tan * 5.0, 1.0, col);
                    line(c + tan * 5.0, c + tan * 1.0 + rad * 3.0, 1.0, col);
                    line(c + tan * 5.0, c + tan * 1.0 - rad * 3.0, 1.0, col);
                }
            }
            _ => {}
        }
        if self.alive && near > 70.0 && f != Form::Paper {
            // flechas que llevan hasta ella
            let d = dir_or(q - self.player, Vec2::X);
            let n = vec2(-d.y, d.x);
            for i in 0..3 {
                let u = (t * 1.6 + i as f32 / 3.0).fract();
                let p = self.player + d * (20.0 + 20.0 * u);
                let k = alpha(gold, (u * PI).sin());
                line(p, p - d * 4.0 + n * 4.0, 1.0, k);
                line(p, p - d * 4.0 - n * 4.0, 1.0, k);
            }
        }
    }

    /// Lo que hay que hacer con ella, escrito debajo.
    pub fn draw_meet_labels(&self, txt: &Txt) {
        let Some(m) = self.rift.meet.as_ref().filter(|m| m.wild()) else {
            return;
        };
        if self.rift.phase != Phase::In || self.gazing() {
            return;
        }
        let s = m.form.task();
        if s.is_empty() {
            return;
        }
        let low = if m.form == Form::Minute { 50.0 } else { 40.0 };
        let q = self.to_view(m.pos + vec2(0.0, low));
        let x = (q.x - txt.width(s, 8) * 0.5).round();
        let c = if m.cheer > 0.0 || (self.time * 1.4).fract() < 0.12 {
            WHITE
        } else {
            pal(10)
        };
        if self.ink() > 0.5 {
            // sobre papel: en negro, sin sombra
            txt.draw(s, x, q.y, 8, gray(c));
            return;
        }
        txt.draw(s, x + 1.0, q.y + 1.0, 8, pal(25));
        txt.draw(s, x, q.y, 8, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada nave tiene dónde ganarse, y ninguna realidad promete una que no es la suya.
    #[test]
    fn cada_nave_tiene_donde_ganarse() {
        for f in FORMS {
            let here = matches!(f, Form::Own | Form::Eclipse);
            assert_eq!(f.realm().is_none(), here, "{f:?}");
            if let Some(w) = f.realm() {
                assert_eq!(w.ship(), Some(f));
                assert!(!arrival_hint(w).is_empty());
            }
            assert_eq!(f.find()[0].is_empty(), f == Form::Own);
        }
        assert!(World::Duel.ship().is_none());
        // la que le debe algo a su realidad es de esa misma realidad
        for f in FORMS {
            if let Some(w) = f.home() {
                assert_eq!(f.realm(), Some(w));
            }
        }
    }

    /// Entre dos, la realidad a la que se cruza viaja como un número: todas llegan como salieron,
    /// la A4 incluida (que es donde se gana la GRULLA).
    #[test]
    fn cada_realidad_viaja_con_su_numero() {
        use crate::grieta::WORLDS;
        for w in WORLDS.iter().copied().chain([World::Page]) {
            assert_eq!(World::of(w.code()), Some(w), "{w:?}");
        }
        assert_eq!(World::Page.code() as usize, WORLDS.len());
        assert_eq!(World::of(WORLDS.len() as u8 + 1), None);
    }

    /// Los dobleces caben en la hoja y ninguno es tan corto que no se vea.
    #[test]
    fn los_dobleces_caben() {
        let b = vec2(480.0, 270.0);
        for i in 0..CREASES.len() {
            let (a, z) = crease(i, b);
            assert!(a.distance(z) > 120.0);
            for p in [a, z] {
                assert!(p.x > 40.0 && p.x < b.x - 30.0 && p.y > 30.0 && p.y < b.y - 30.0, "{p}");
            }
        }
    }

    #[test]
    fn girar_va_por_el_camino_corto() {
        assert!((turn_to(0.1, TAU - 0.1, 1.0) - (-0.1)).abs() < 1e-4);
        assert!((turn_to(1.0, 2.0, 0.5) - 1.5).abs() < 1e-4);
    }
}
