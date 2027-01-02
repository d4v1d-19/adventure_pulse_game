//! Habilidades definitivas: el poder del jefe que vences.
//!
//! Se cargan jugando bien (rozar, derribar, pegarles a los jefes), alcanzan para una por
//! escenario más o menos, y duran lo que dura la partida. Su fuerza sale de la tuya: cada una
//! reparte unos segundos de tu propio fuego entre todo lo que toca, así nunca se queda corta ni
//! acaba sola con un jefe.

use crate::armas::Tool;
use crate::criaturas::Pose;
use crate::dibujo::{disc, frame, line, ring};
use crate::dibujo_mente::wrap;
use crate::dragon::Dragon;
use crate::flota::{paint_ship, Form, Volley, FORMS};
use crate::gfx::*;
use crate::hidra::Pack;
use crate::iconos::{draw_icon, Icon};
use crate::juego::*;
use crate::sonido::Sfx;
use crate::volkan::Friend;
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ult {
    Glare,
    Hydra,
    Dragon,
    Lava,
    Thorns,
    Nova,
    Hole,
    Still,
    Army,
    Giant,
}

pub const ULTS: [Ult; 10] = [
    Ult::Glare,
    Ult::Hydra,
    Ult::Dragon,
    Ult::Lava,
    Ult::Thorns,
    Ult::Nova,
    Ult::Hole,
    Ult::Still,
    Ult::Army,
    Ult::Giant,
];

impl Ult {
    pub fn name(self) -> &'static str {
        match self {
            Ult::Glare => "REFLECTOR",
            Ult::Hydra => "LLAMADO DE LA HIDRA",
            Ult::Dragon => "DRAGÓN DE FAROLES",
            Ult::Lava => "ALIENTO DE VOLKÁN",
            Ult::Thorns => "BOSQUE DE GEA",
            Ult::Nova => "SUPERNOVA",
            Ult::Hole => "AGUJERO NEGRO",
            Ult::Still => "TIEMPO CONGELADO",
            Ult::Army => "TUS OTRAS VERSIONES",
            Ult::Giant => "NAVE COLOSAL",
        }
    }

    pub fn desc(self) -> [&'static str; 2] {
        match self {
            Ult::Glare => ["SIETE COLORES", "DE LADO A LADO"],
            Ult::Hydra => ["TRES CABEZAS SALEN", "A PELEAR POR TI"],
            Ult::Dragon => ["CRUZA EL CIELO", "QUEMANDO TODO"],
            Ult::Lava => ["LA MONTAÑA SOPLA", "DETRÁS DE TI"],
            Ult::Thorns => ["ESPINAS QUE ATRAPAN", "NAVES Y FRENAN BALAS"],
            Ult::Nova => ["TRES ONDAS DE", "ESTRELLA QUE REVIENTA"],
            Ult::Hole => ["SE TRAGA BALAS", "Y ENEMIGOS"],
            Ult::Still => ["LAS BALAS QUE TOQUES", "PASAN A SER TUYAS"],
            Ult::Army => ["PELEAN CONTIGO; LUEGO", "ELIGES EN CUÁL SEGUIR"],
            Ult::Giant => ["TE VUELVES DEL TAMAÑO", "DE UN JEFE"],
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Ult::Glare | Ult::Army => Ramp::Magenta,
            Ult::Hydra | Ult::Thorns => Ramp::Lime,
            Ult::Dragon | Ult::Giant => Ramp::Gold,
            Ult::Lava | Ult::Nova => Ramp::Fire,
            Ult::Hole => Ramp::Steel,
            Ult::Still => Ramp::Cyan,
        }
    }

    pub fn icon(self) -> &'static Icon {
        use crate::iconos::*;
        match self {
            Ult::Glare => &U_GLARE,
            Ult::Hydra => &U_HYDRA,
            Ult::Dragon => &U_DRAGON,
            Ult::Lava => &U_LAVA,
            Ult::Thorns => &U_THORNS,
            Ult::Nova => &U_NOVA,
            Ult::Hole => &U_HOLE,
            Ult::Still => &U_STILL,
            Ult::Army => &U_ARMY,
            Ult::Giant => &U_GIANT,
        }
    }

    fn len(self) -> f32 {
        match self {
            Ult::Glare => 5.0,
            Ult::Hydra => 7.0,
            Ult::Dragon => 6.0,
            Ult::Lava => 5.0,
            Ult::Thorns => 6.5,
            Ult::Nova => 3.4,
            Ult::Hole => 5.0,
            Ult::Still => 4.6,
            Ult::Army => 7.0,
            Ult::Giant => 7.0,
        }
    }

    /// La que deja cada jefe. `None`: sale una de las tres que no son de nadie.
    pub fn from_boss(kind: crate::forja::BossKind) -> Option<Ult> {
        use crate::forja::BossKind;
        match kind {
            BossKind::Titan(Zone::Sea) => Some(Ult::Hydra),
            BossKind::Titan(Zone::City) => Some(Ult::Dragon),
            BossKind::Titan(Zone::Eden) => Some(Ult::Thorns),
            BossKind::Titan(Zone::Crystal) => Some(Ult::Glare),
            BossKind::Husk(_) => Some(Ult::Nova),
            BossKind::Maw => Some(Ult::Hole),
            _ => None,
        }
    }
}

/// Cuántos segundos de tu propio fuego reparte cada una.
const WORTH: f32 = 7.0;
/// Segundos en llenarse sin hacer nada, y pegando sin parar. Entre las dos cosas y los roces sale
/// más o menos una por escenario.
const SLOW_FILL: f32 = 230.0;
const BUSY_FILL: f32 = 110.0;
/// Lo que dura el corte que la anuncia.
pub const CUT: f32 = 0.85;
/// De qué tamaño te deja la NAVE COLOSAL.
const HUGE: f32 = 4.4;
/// Nivel máximo.
pub const TOP: u8 = 5;

/// Una enredadera de Gea, tuya o de tu reverso.
pub struct Vine {
    pub from: Vec2,
    pub to: Vec2,
    pub pts: Vec<Vec3>,
    pub wait: f32,
    pub grown: f32,
    side: f32,
}

impl Vine {
    pub fn new(from: Vec2, to: Vec2, wait: f32) -> Vine {
        Vine {
            from,
            to,
            pts: Vec::new(),
            wait,
            grown: 0.0,
            side: if from.y < 0.0 { 1.0 } else { -1.0 },
        }
    }

    pub fn rescale(&mut self, k: Vec2) {
        self.from *= k;
        self.to *= k;
        for p in self.pts.iter_mut() {
            p.x *= k.x;
            p.y *= k.y;
        }
    }
}

/// Le da su curva de este momento.
pub fn grow_vine(x: &mut Vine, t: f32) {
    let n = 14;
    let (from, to, side) = (x.from, x.to, x.side);
    x.pts = (0..n)
        .map(|k| {
            let u = k as f32 / (n - 1) as f32;
            let q = from.lerp(to, u);
            let sway = side * 26.0 * (u * PI).sin() + 5.0 * (u * 9.0 - t * 2.6 + from.x).sin() * u;
            vec3(q.x + sway, q.y, 8.5 * (1.0 - 0.62 * u))
        })
        .collect();
}

/// `season`: 0 verde, 1 de otoño, 2 de hielo.
pub fn draw_vines(v: &[Vine], season: f32, t: f32, mats: &Mats) {
    for x in v.iter().filter(|x| x.grown > 0.03 && x.pts.len() > 1) {
        let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
        for q in &x.pts {
            lo = lo.min(q.truncate() - 26.0);
            hi = hi.max(q.truncate() + 26.0);
        }
        let (lo, hi) = (lo.floor(), hi.ceil());
        let mut q = Pose::new(hi - lo, Vec2::ZERO, t);
        q.p[0] = vec4(0.0, x.grown, season, 1.0);
        for (a, c) in q.pts.iter_mut().zip(&x.pts) {
            *a = vec4(c.x - lo.x, c.y - lo.y, c.z, 0.0);
        }
        mats.beasts.draw(&mats.beasts.root, lo, &q);
    }
}

struct Twin {
    form: Form,
    pos: Vec2,
    wait: f32,
    fire: f32,
    /// Hacia dónde mira.
    ang: f32,
}

enum Data {
    Plain,
    Heads(Box<Pack>),
    Dragon(Box<Dragon>, f32),
    Lava(Box<Friend>),
    Vines(Vec<Vine>),
    /// (centro, radio).
    Waves(Vec<(Vec2, f32)>),
    Hole(Vec2, f32),
    /// Balas atrapadas.
    Still(u32),
    Army(Vec<Twin>),
}

impl Data {
    fn squad(&self) -> Option<&[Twin]> {
        match self {
            Data::Army(v) => Some(v),
            _ => None,
        }
    }
}

pub struct Power {
    pub ult: Ult,
    t: f32,
    len: f32,
    tick: f32,
    /// Daño por segundo que hace a cada blanco.
    pub dps: f32,
    data: Data,
}

impl Power {
    /// Segundos que lleva afuera.
    pub fn age(&self) -> f32 {
        self.t
    }

    pub fn left(&self) -> f32 {
        1.0 - (self.t / self.len).clamp(0.0, 1.0)
    }

    pub fn rescale(&mut self, k: Vec2) {
        match &mut self.data {
            Data::Heads(h) => h.rescale(k),
            Data::Lava(v) => v.rescale(k),
            Data::Dragon(d, _) => d.rescale(k),
            Data::Vines(v) => {
                v.iter_mut().for_each(|x| x.rescale(k));
            }
            Data::Waves(v) => v.iter_mut().for_each(|w| w.0 *= k),
            Data::Hole(p, _) => *p *= k,
            Data::Army(v) => v.iter_mut().for_each(|t| t.pos *= k),
            _ => {}
        }
    }
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// El tamaño de la NAVE COLOSAL en este momento.
fn grow_of(w: &Power) -> f32 {
    1.0 + (HUGE - 1.0) * ease(0.0, 0.5, w.t) * ease(0.0, 0.5, w.len - w.t)
}

/// Tamaño de las que vuelan contigo.
const SQUAD: f32 = 1.45;

impl Game {
    // ───────────────────────── ganarla y cargarla ─────────────────────────

    /// Lo que se puede ganar después de un jefe.
    pub fn win_ult(&mut self) {
        // lo suyo, o una de las que no son de nadie
        match Ult::from_boss(self.run.boss.kind) {
            Some(u) => self.earn_ult(u),
            None => {
                let mut common = vec![Ult::Still, Ult::Giant];
                common.retain(|u| !self.spoils.contains(u));
                let fresh: Vec<Ult> = common
                    .iter()
                    .copied()
                    .filter(|u| self.run.owned(*u).is_none())
                    .collect();
                let v = if fresh.is_empty() { common } else { fresh };
                if !v.is_empty() {
                    self.earn_ult(v[gen_range(0, v.len())]);
                }
            }
        }
        // siempre hay un camino: el poder que te falta contra alguno de los que guardan un sello
        let need: Vec<Ult> = self
            .seals_left()
            .into_iter()
            .filter_map(|s| s.fear())
            .filter(|u| self.run.owned(*u).is_none() && !self.spoils.contains(u))
            .collect();
        // la puerta a tus otras versiones está siempre, hasta que la abras: pero primero hay que
        // haberse ganado a alguna en su realidad
        let door = self.run.owned(Ult::Army).is_none() && self.fleet_count() > 0;
        if !need.is_empty() && self.spoils.len() + (door as usize) < 3 {
            self.earn_ult(need[gen_range(0, need.len())]);
        }
        if door {
            // no se queda afuera aunque traigas varias ganadas
            self.spoils.truncate(2);
            self.earn_ult(Ult::Army);
        }
    }

    pub fn earn_ult(&mut self, u: Ult) {
        if !self.spoils.contains(&u) {
            self.spoils.push(u);
        }
    }

    /// Las que se pueden elegir ahora: las que ganaste, y las tuyas un nivel más fuertes.
    pub fn power_offers(&self) -> Vec<(Ult, u8)> {
        crate::poderes::table(&self.spoils, &self.run)
    }

    pub fn take_power(&mut self, i: usize) -> bool {
        let Some((u, lv)) = self.power_offers().get(i).copied() else {
            return false;
        };
        let touch = self.pad.enabled;
        match self.run.powers.len() {
            0 => {
                let s = if touch {
                    "TOCA SU ICONO, ABAJO A LA DERECHA"
                } else {
                    "SUÉLTALA CON LA TECLA E"
                };
                self.tip = Some((u.name().to_string(), s.to_string(), 9.0));
            }
            1 if self.run.owned(u).is_none() => {
                let s = if touch {
                    "CÁMBIALOS CON EL BOTÓN CHICO DE AL LADO"
                } else {
                    "CÁMBIALOS CON LA TECLA C"
                };
                self.tip = Some(("YA TIENES DOS PODERES".to_string(), s.to_string(), 9.0));
            }
            _ => {}
        }
        self.run.keep_power(u, lv);
        // una recién ganada llega lista, para probarla
        self.run.ult_charge = 1.0;
        self.spoils.clear();
        true
    }

    pub fn charge_ult(&mut self, k: f32) {
        if self.run.ult.is_none() || self.power.is_some() || self.stage == Stage::Intro {
            return;
        }
        let was = self.run.ult_charge;
        self.run.ult_charge = (was + k / self.run.strain()).min(1.0);
        if was < 1.0 && self.run.ult_charge >= 1.0 {
            self.snd(Sfx::PulseReady);
            let p = self.player + vec2(0.0, -16.0);
            self.float_text(p, "DEFINITIVA LISTA", Ramp::Gold);
            self.ring_fx(self.player, 90.0, 0.5, Ramp::Gold);
        }
    }

    /// Pegar también carga.
    pub fn charge_by_damage(&mut self, dmg: f32) {
        let k = dmg / (self.run.arms.pace() * BUSY_FILL);
        self.charge_ult(k);
    }

    pub fn ult_ready(&self) -> bool {
        self.run.ult.is_some()
            && self.run.ult_charge >= 1.0
            && self.power.is_none()
            && self.alive
            && !self.titan_hush()
            && !self.debut()
            && !self.gazing()
            && !self.fenix.rising()
            && self.nest.zoom.is_none()
            && self.cut <= 0.0
    }

    /// El botón: (centro, radio).
    pub fn ult_button(&self) -> (Vec2, f32) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let x = vw - self.inset() - if self.pad.enabled { 58.0 } else { 20.0 };
        (vec2(x, vh - 22.0), 13.0)
    }

    /// Qué tan rápido corre el mundo mientras dura.
    pub fn power_tempo(&self) -> f32 {
        match &self.power {
            Some(p) if p.ult == Ult::Still => 0.03 + 0.97 * (1.0 - ease(0.0, 0.25, p.t) * ease(0.0, 0.3, p.len - p.t)),
            _ => 1.0,
        }
    }

    /// Tamaño de tu nave por la NAVE COLOSAL.
    pub fn power_grow(&self) -> f32 {
        match &self.power {
            Some(p) if p.ult == Ult::Giant => grow_of(p),
            _ => 1.0,
        }
    }

    /// Para pruebas: la siguiente definitiva, cargada; con `keep`, solo la recarga.
    pub fn debug_ult(&mut self, keep: bool) {
        if !keep || self.run.ult.is_none() {
            let i = ULTS.iter().position(|u| Some(*u) == self.run.ult).map_or(0, |i| i + 1);
            self.run.keep_power(ULTS[i % ULTS.len()], 1);
        }
        self.power = None;
        self.run.ult_charge = 1.0;
    }

    /// Para pruebas: abre la elección con las tres siguientes.
    pub fn debug_powers(&mut self) {
        let i = ULTS.iter().position(|u| Some(*u) == self.run.ult).map_or(0, |i| i + 1);
        let at = |k: usize| ULTS[(i + k) % ULTS.len()];
        self.run.keep_power(at(2), 2);
        self.spoils = vec![at(0), at(1)];
        self.mid_pick = false;
        self.offer_upgrade();
    }

    // ───────────────────────── soltarla ─────────────────────────

    pub fn cast_ult(&mut self) {
        if self.army_ready() {
            self.dismiss_army();
            return;
        }
        if !self.ult_ready() {
            return;
        }
        let Some(u) = self.run.ult else { return };
        self.run.ult_charge = 0.0;
        self.run.file.ults += 1;
        self.run.tire(u);
        if self.run.strain() > 1.7 && self.run.powers.len() > 1 && !std::mem::replace(&mut self.run.told_worn, true) {
            self.tip = Some((
                "ESTE PODER YA SE CANSÓ".into(),
                "REPETIRLO CUESTA MÁS: MIENTRAS USAS OTRO, DESCANSA".into(),
                7.0,
            ));
        }
        self.release(u, self.run.ult_lv.max(1) as f32);
    }

    /// Sale un poder, tuyo o prestado.
    pub fn release(&mut self, u: Ult, lv: f32) {
        let b = self.bounds;
        let p = self.player;
        self.burst = 0.0;
        self.fear.lent = false;
        let len = u.len() + 0.6 * (lv - 1.0);
        let data = match u {
            Ult::Hydra => Data::Heads(Box::new(Pack::new(self.aim.cos() > 0.0, false))),
            Ult::Dragon => Data::Dragon(Box::new(Dragon::ally(b, self.aim.cos() > 0.0)), 0.0),
            Ult::Lava => Data::Lava(Box::new(Friend::new(b, self.aim.cos() > 0.0, false))),
            Ult::Thorns => Data::Vines(self.plant_vines(6 + lv as usize)),
            Ult::Nova => Data::Waves(Vec::new()),
            Ult::Hole => {
                let big = self.big_target().unwrap_or(p + self.ahead(vec2(b.x * 0.42, 0.0)));
                Data::Hole(big.clamp(b * 0.15, b * 0.85), 0.0)
            }
            Ult::Still => Data::Still(0),
            // las que ya ganaste y no traes puesta; si no queda ninguna, otro tú en una como la tuya
            Ult::Army => {
                let mut all: Vec<Form> = FORMS
                    .into_iter()
                    .filter(|f| *f != self.run.form && self.has_form(*f))
                    .collect();
                if all.is_empty() {
                    all.push(Form::Own);
                }
                Data::Army(
                    all.into_iter()
                        .enumerate()
                        .map(|(i, form)| Twin {
                            form,
                            pos: p + self.ahead(form.slot()),
                            wait: 0.10 * i as f32,
                            fire: 0.0,
                            ang: self.aim,
                        })
                        .collect(),
                )
            }
            _ => Data::Plain,
        };
        // entre más dura, menos pega por segundo: el total es el mismo
        let dps = self.run.arms.pace() * WORTH * (1.0 + 0.30 * (lv - 1.0)) / len;
        self.power = Some(Power {
            ult: u,
            t: 0.0,
            len,
            tick: 0.0,
            dps,
            data,
        });
        self.cut = CUT;
        self.invuln = self.invuln.max(1.2);
        self.shake = self.shake.max(7.0);
        self.flash = self.flash.max(0.25);
        self.push_wave(p, 3.0, 420.0);
        for k in 0..3 {
            self.ring_fx(p, 160.0 + 90.0 * k as f32, 0.6, u.ramp());
        }
        self.fx.pulse(p);
        self.snd(Sfx::Ult);
        self.note(&format!("definitiva {u:?} nivel {lv}"));
    }

    /// El blanco más importante: el jefe si hay, o el más grande.
    fn big_target(&self) -> Option<Vec2> {
        let mut v = Vec::new();
        self.titan_targets(&mut v);
        if let Some(b) = &self.boss {
            b.targets(&mut v);
        }
        v.first().copied().or_else(|| {
            self.foes
                .iter()
                .filter(|f| f.ship.active() && !f.ship.dead)
                .max_by_key(|f| f.ship.stats.count)
                .map(|f| f.ship.pos)
        })
    }

    /// Le pega a todo lo que esté adentro de la zona. Un jefe con muchas partes reparte el golpe
    /// entre ellas.
    pub fn scorch(&mut self, dmg: f32, inside: &dyn Fn(Vec2) -> bool) {
        let mut own = Vec::new();
        self.titan_targets(&mut own);
        if let Some(b) = &self.boss {
            b.targets(&mut own);
        }
        own.retain(|q| inside(*q));
        let share = (1.7 / own.len().max(1) as f32).min(1.0);
        self.tool = Tool::Power;
        for q in self.missile_targets() {
            if inside(q) {
                let k = if own.contains(&q) { share } else { 1.0 };
                self.hit_at(q, 4.0, dmg * k, self.ahead(vec2(40.0, 0.0)));
            }
        }
        self.tool = Tool::Cannon;
    }

    pub fn erase_shots(&mut self, ramp: Ramp, inside: &dyn Fn(Vec2) -> bool) {
        let mut gone = Vec::new();
        self.ebullets.retain(|e| {
            let x = inside(e.pos);
            if x {
                gone.push(e.pos);
            }
            !x
        });
        for q in gone.into_iter().take(12) {
            self.parts.burst(q, ramp, 2, 60.0, 0.25);
        }
    }

    pub fn update_power(&mut self, dt: f32) {
        self.run.arms.tick(dt);
        if self.nest.zoom.is_some() || !self.alive {
            self.power = None;
            return;
        }
        if self.stage != Stage::Clear {
            self.charge_ult(dt / SLOW_FILL);
        }
        let Some(mut w) = self.power.take() else { return };
        w.t += dt;
        w.tick -= dt;
        let beat = w.tick <= 0.0;
        if beat {
            w.tick += 0.1;
        }
        let dmg = w.dps * 0.1;
        let b = self.bounds;
        let p = self.player;
        let on = ease(0.0, 0.3, w.t) * ease(0.0, 0.35, w.len - w.t);
        let mut data = std::mem::replace(&mut w.data, Data::Plain);
        match (&mut data, w.ult) {
            (_, Ult::Glare) => {
                let src = p + self.ahead(vec2(9.0, 0.0));
                let half = self.glare_half() * on;
                let aim = self.aim;
                let inside = move |q: Vec2| {
                    let v = rot(q - src, -aim);
                    v.x > 0.0 && (v.y.atan2(v.x).abs() < half + 0.03 || v.y.abs() < 8.0)
                };
                if beat {
                    self.scorch(dmg, &inside);
                    self.erase_shots(Ramp::Magenta, &inside);
                }
                self.shake = self.shake.max(2.4);
                if (w.t / 0.62).floor() > ((w.t - dt) / 0.62).floor() && w.len - w.t > 0.7 {
                    self.snd(Sfx::Flood);
                }
                let d = self.ahead(vec2(1.0, 0.0));
                for _ in 0..2 {
                    let r = [Ramp::Red, Ramp::Gold, Ramp::Lime, Ramp::Cyan, Ramp::Magenta][gen_range(0, 5)];
                    let v = rot(d, gen_range(-half, half)) * gen_range(200.0, 420.0);
                    self.parts.spark(src, v, 0.6, 0.5, r, 1, true);
                }
            }
            (Data::Heads(h), _) => {
                let left = w.len - w.t;
                self.update_pack(h, dt, left, w.dps, beat);
            }
            (Data::Dragon(d, pop), _) => {
                // cruza ondeando y vuelve
                let u = w.t / w.len;
                let x = if u < 0.52 {
                    -40.0 + (b.x + 170.0) * u / 0.52
                } else {
                    b.x + 130.0 - (b.x + 420.0) * (u - 0.52) / 0.48
                };
                let goal = vec2(
                    x + if u < 0.5 { 60.0 } else { -60.0 },
                    b.y * (0.5 + 0.36 * (w.t * 2.7).sin()),
                );
                self.lead_dragon(d, goal, 370.0, dt);
                let spots = d.spots();
                if beat {
                    self.scorch(dmg * 1.6, &|q| spots.iter().any(|s| s.distance(q) < 30.0));
                    self.erase_shots(Ramp::Gold, &|q| spots.iter().any(|s| s.distance(q) < 22.0));
                }
                *pop -= dt;
                if *pop <= 0.0 {
                    *pop = 0.34;
                    let live: Vec<Vec2> = spots
                        .iter()
                        .copied()
                        .filter(|s| s.x > 10.0 && s.x < b.x - 10.0)
                        .collect();
                    if !live.is_empty() {
                        let s = live[gen_range(0, live.len())];
                        let c = [Ramp::Gold, Ramp::Red, Ramp::Cyan, Ramp::Magenta][gen_range(0, 4)];
                        self.show(s, gen_range(0, 6) as u8, c);
                        self.scorch(dmg * 2.0, &|q| q.distance(s) < 52.0);
                    }
                }
            }
            (Data::Lava(v), _) => {
                let left = w.len - w.t;
                let aim = self.big_target();
                if let Some((a, z)) = self.back_you_up(v, dt, left, aim) {
                    if beat {
                        self.scorch(dmg * 1.3, &|q| seg_dist(q, a, z) < 26.0);
                        self.erase_shots(Ramp::Fire, &|q| seg_dist(q, a, z) < 20.0);
                    }
                    self.shake = self.shake.max(3.0);
                }
            }
            (Data::Vines(v), _) => {
                self.grow_forest(v, dt, w.len - w.t);
                if beat {
                    let tips: Vec<Vec2> = v.iter().filter(|x| x.grown > 0.8).map(|x| x.to).collect();
                    self.scorch(dmg, &|q| tips.iter().any(|t| t.distance(q) < 20.0));
                    let segs: Vec<(Vec2, Vec2)> = v
                        .iter()
                        .flat_map(|x| {
                            let n = (x.pts.len() as f32 * x.grown) as usize;
                            x.pts[..n]
                                .windows(2)
                                .map(|w| (w[0].truncate(), w[1].truncate()))
                                .collect::<Vec<_>>()
                        })
                        .collect();
                    self.erase_shots(Ramp::Lime, &|q| segs.iter().any(|(a, z)| seg_dist(q, *a, *z) < 8.0));
                }
            }
            (Data::Waves(v), _) => {
                self.invuln = self.invuln.max(0.1);
                let due = ((w.t / 0.75) as usize + 1).min(3);
                while v.len() < due {
                    v.push((p, 0.0));
                    self.snd(Sfx::Shell);
                    self.push_wave(p, 3.4, 460.0);
                    self.shake = self.shake.max(9.0);
                    self.flash = self.flash.max(0.2);
                }
                for i in 0..v.len() {
                    let (c, r0) = v[i];
                    let r1 = r0 + 330.0 * dt * (1.0 + r0 / 700.0);
                    v[i].1 = r1;
                    // cada onda le pega una sola vez a cada quien
                    let whole = w.dps * w.len / 3.0;
                    self.scorch(whole, &|q| {
                        let d = q.distance(c);
                        d >= r0 && d < r1
                    });
                    self.erase_shots(Ramp::Fire, &|q| q.distance(c) < r1);
                }
            }
            (Data::Hole(c, r), _) => {
                *r = 20.0 * on * (1.0 + 0.10 * (w.t * 6.0).sin());
                let c = *c;
                self.drag_in(c, *r, dt);
                if beat {
                    self.scorch(dmg, &|q| q.distance(c) < 96.0);
                }
                if w.t >= w.len {
                    // devuelve lo que se comió
                    self.boom(c, 16.0, Ramp::Magenta);
                    self.push_wave(c, 4.0, 460.0);
                    self.shake = self.shake.max(11.0);
                    self.spawn_gems(c, 18);
                    self.scorch(w.dps * 0.9, &|q| q.distance(c) < 130.0);
                    self.snd(Sfx::Nova);
                }
            }
            (Data::Still(n), _) => {
                // tocarlas las vuelve tuyas
                self.invuln = self.invuln.max(0.1);
                let mut got = Vec::new();
                self.ebullets.retain(|e| {
                    let near = e.pos.distance(p) < 15.0;
                    if near {
                        got.push(e.pos);
                    }
                    !near
                });
                for q in got {
                    *n += 1;
                    self.parts.burst(q, Ramp::Gold, 6, 90.0, 0.4);
                    self.snd(Sfx::Gem);
                }
                if w.t >= w.len {
                    // y salen todas a la vez
                    let k = (*n + 8).min(44);
                    let pool = w.dps * w.len * (0.45 + 0.03 * (*n).min(30) as f32);
                    for i in 0..k {
                        let d = Vec2::from_angle(i as f32 / k as f32 * TAU);
                        self.missiles.push(Missile {
                            pos: p + d * 14.0,
                            vel: d * gen_range(120.0, 200.0),
                            life: 2.6,
                            small: true,
                            own: pool / k as f32,
                        });
                    }
                    self.boom(p, 9.0, Ramp::Gold);
                    self.push_wave(p, 3.4, 440.0);
                    self.shake = self.shake.max(9.0);
                    self.snd(Sfx::Nova);
                    if *n > 0 {
                        self.float_text(p + vec2(0.0, -18.0), format!("{n} BALAS TUYAS"), Ramp::Gold);
                    }
                }
            }
            (Data::Army(v), _) => self.lead_army(v, dt, w.t, w.len, w.dps),
            (_, Ult::Giant) => {
                self.invuln = self.invuln.max(0.1);
                let g = grow_of(&w);
                if beat {
                    self.scorch(dmg * 1.4, &|q| q.distance(p) < 12.0 * g);
                    self.erase_shots(Ramp::Gold, &|q| q.distance(p) < 10.0 * g);
                }
                if (w.t / 0.15).floor() > ((w.t - dt) / 0.15).floor() && g > 2.0 {
                    // salen de los cañones que se le abrieron en las alas
                    for (o, a) in [(-5.3, -0.02), (5.3, 0.02), (-9.0, -0.06), (9.0, 0.06)] {
                        let d = self.ahead(Vec2::from_angle(a));
                        let at = p + self.ahead(vec2(5.0, o) * g);
                        let mut s = Bullet::new(at, d * 380.0, 1.8, w.dps * 0.15 / 4.0 * 0.8);
                        s.big = true;
                        s.pierce = 3;
                        s.side = false;
                        s.tint = 9;
                        self.bullets.push(s);
                    }
                    self.snd(Sfx::Lance);
                    self.shake = self.shake.max(2.0);
                }
            }
            _ => {}
        }
        w.data = data;
        if w.t < w.len {
            self.power = Some(w);
        } else {
            self.snd(Sfx::Fading);
            if let Some(v) = w.data.squad().filter(|_| !self.flota.sealed) {
                // se acabó su tiempo: ahora, si quieres, sigues en otra
                self.flota.seats = v.iter().map(|x| (x.form, x.pos)).collect();
                self.flota.due = true;
            }
        }
    }

    /// ¿Ya se puede elegir nave sin esperar a que se acabe la habilidad?
    pub fn army_ready(&self) -> bool {
        matches!(&self.power, Some(w) if w.ult == Ult::Army && w.t > 1.2) && !self.flota.sealed
    }

    /// La boca de la RAPTORA de la escuadra, si viene.
    pub fn squad_mouth(&self) -> Option<Vec2> {
        let Data::Army(v) = &self.power.as_ref()?.data else {
            return None;
        };
        let x = v.iter().find(|x| x.form == Form::Dino && x.wait <= 0.0)?;
        Some(x.pos + Vec2::from_angle(x.ang) * 12.0 * SQUAD)
    }

    /// El botón otra vez: que se vayan ya, para elegir.
    fn dismiss_army(&mut self) {
        if let Some(w) = self.power.as_mut() {
            w.len = w.len.min(w.t + 0.35);
        }
    }

    fn glare_half(&self) -> f32 {
        0.27 + 0.045 * self.run.ult_lv as f32
    }

    /// Lo que cae hacia el agujero.
    fn drag_in(&mut self, c: Vec2, r: f32, dt: f32) {
        let mut gone = Vec::new();
        self.ebullets.retain_mut(|e| {
            let d = c - e.pos;
            let l = d.length().max(6.0);
            e.vel += d / l * (52000.0 / (l + 40.0)) * dt;
            e.vel = e.vel.clamp_length_max(420.0);
            if l < r + 3.0 {
                gone.push(e.pos);
                return false;
            }
            true
        });
        for m in self.meteors.iter_mut() {
            let d = c - m.pos;
            m.vel += d.normalize_or_zero() * 420.0 * dt;
        }
        for f in self.foes.iter_mut() {
            let s = &mut f.ship;
            let d = c - s.pos;
            let l = d.length().max(8.0);
            if s.boss.is_none() && !matches!(f.role, Role::Forged | Role::Final | Role::Colossus) {
                let k = 5200.0 / (l + 30.0) / (1.0 + s.stats.mass * 0.008);
                s.pos += d / l * k * dt;
                s.ang += 2.0 * dt;
            }
        }
        for g in self.gems.iter_mut() {
            g.vel += (c - g.pos).normalize_or_zero() * 260.0 * dt;
        }
        for q in gone {
            self.parts.spark(q, rand_dir() * 30.0, 0.3, 1.0, Ramp::Magenta, 1, true);
        }
        // el gas que entra girando
        for _ in 0..3 {
            let a = gen_range(0.0, TAU);
            let q = c + Vec2::from_angle(a) * gen_range(50.0, 120.0);
            let d = c - q;
            let v = d * 1.5 + rot(d, PI * 0.5) * 1.6;
            self.parts.spark(
                q,
                v,
                0.5,
                0.0,
                if gen_range(0, 2) == 0 {
                    Ramp::Fire
                } else {
                    Ramp::Magenta
                },
                1,
                true,
            );
        }
    }

    // ───────────────────────── el bosque ─────────────────────────

    fn plant_vines(&self, n: usize) -> Vec<Vine> {
        let b = self.bounds;
        (0..n)
            .map(|i| {
                let up = i % 2 == 0;
                let x = b.x * (0.30 + 0.66 * (i as f32 + 0.5) / n as f32) + gen_range(-12.0, 12.0);
                let from = vec2(x, if up { -12.0 } else { b.y + 12.0 });
                Vine::new(
                    from,
                    vec2(x - 20.0, b.y * if up { 0.34 } else { 0.66 }),
                    0.09 * i as f32,
                )
            })
            .collect()
    }

    fn grow_forest(&mut self, v: &mut [Vine], dt: f32, left: f32) {
        let t = self.time;
        let mut prey = self.missile_targets();
        for x in v.iter_mut() {
            x.wait -= dt;
            if x.wait > 0.0 {
                continue;
            }
            // cada una busca a alguien distinto
            let near = prey
                .iter()
                .enumerate()
                .min_by(|a, c| (a.1.x - x.from.x).abs().total_cmp(&(c.1.x - x.from.x).abs()))
                .map(|(k, q)| (k, *q));
            if let Some((k, q)) = near {
                prey.swap_remove(k);
                x.to += (q - x.to) * (1.0 - (-5.0 * dt).exp());
            }
            let goal = if left < 0.8 { 0.0 } else { 1.0 };
            x.grown += (goal - x.grown).clamp(-2.4 * dt, 3.2 * dt);
            grow_vine(x, t);
            if x.grown > 0.8 {
                // lo que atrapa no se mueve
                for f in self.foes.iter_mut().filter(|f| f.ship.pos.distance(x.to) < 20.0) {
                    f.ship.vel = Vec2::ZERO;
                    f.fire = f.fire.max(0.4);
                }
            }
        }
    }

    // ───────────────────────── tus otras versiones ─────────────────────────

    fn lead_army(&mut self, v: &mut [Twin], dt: f32, t: f32, len: f32, dps: f32) {
        let p = self.player;
        let near = self.missile_targets();
        let each = dps / v.len().max(1) as f32;
        let b = self.bounds;
        for x in v.iter_mut() {
            let was = x.wait;
            x.wait -= dt;
            if x.wait > 0.0 {
                continue;
            }
            let f = x.form;
            if was > 0.0 {
                x.pos = p + self.ahead(f.slot());
                self.parts.ring(x.pos, f.ramp(), 26, 110.0, 0.45);
                self.ring_fx(x.pos, 70.0, 0.4, f.ramp());
                self.snd(Sfx::Dock);
            }
            let prey = near
                .iter()
                .min_by(|a, c| a.distance_squared(x.pos).total_cmp(&c.distance_squared(x.pos)))
                .copied();
            let sway = vec2(0.0, 3.0 * (t * 3.0 + f as usize as f32).sin());
            let mut goal = p + self.ahead(f.slot() + sway);
            let mut to = self.aim;
            match (f, prey) {
                // la que muerde se va encima del que tenga más cerca
                (Form::Dino, Some(q)) => {
                    let d = dir_or(q - x.pos, self.ahead(Vec2::X));
                    goal = q - d * 52.0;
                    to = d.to_angle();
                }
                (Form::War | Form::Paper, Some(q)) => to = (q - x.pos).to_angle(),
                _ => {}
            }
            let goal = goal.clamp(vec2(10.0, 14.0), b - 10.0);
            let lazy = if f == Form::Dino { 4.0 } else { 9.0 };
            x.pos += (goal - x.pos) * (1.0 - (-lazy * dt).exp());
            x.ang = angle_lerp(x.ang, to, 1.0 - (-9.0 * dt).exp());
            x.fire -= dt;
            if x.fire > 0.0 || len - t < 0.3 {
                continue;
            }
            // cada una dispara a su manera
            const PACE: f32 = 0.17;
            x.fire = PACE * f.gap();
            let shot = Volley {
                at: x.pos,
                to: x.ang,
                dmg: each * PACE,
                guns: 1,
                wide: false,
                pierce: 0,
                bounces: 0,
                crit: 0.0,
                tint: 3 + f as u8,
            };
            let first = self.bullets.len();
            self.volley(f, &shot);
            self.stretch_shots(first);
        }
    }

    // ───────────────────────── verla ─────────────────────────

    /// Lo que va por debajo de las naves.
    pub fn draw_power(&self, mats: &Mats) {
        let Some(w) = &self.power else { return };
        let b = self.bounds;
        let p = self.player;
        let t = self.time;
        let on = ease(0.0, 0.3, w.t) * ease(0.0, 0.35, w.len - w.t);
        let big = &mats.beasts;
        match &w.data {
            Data::Heads(h) => self.draw_pack(h, mats),
            Data::Dragon(d, _) => self.draw_dragon(d, mats),
            Data::Lava(v) => self.draw_backup(v, mats),
            Data::Vines(v) => draw_vines(v, 0.0, t, mats),
            Data::Waves(v) => {
                for (c, r) in v.iter().filter(|x| x.1 < b.length()) {
                    let mut q = Pose::new(b.ceil() + 2.0, *c, t + r * 0.01);
                    q.p[0] = vec4(*r, 15.0 + r * 0.03, 0.0, 1.0 - 0.35 * (r / b.length()));
                    big.draw(&big.wave, *c, &q);
                }
            }
            Data::Hole(c, r) => {
                let half = vec2(r * 3.6, r * 3.0).ceil() + 6.0;
                let mut q = Pose::new(half * 2.0, half, t);
                q.p[0] = vec4((*r).max(1.0), 0.22 + 0.1 * (t * 0.6).sin(), 0.45, on);
                q.p[1] = vec4(0.0, ease(0.35, 0.0, w.len - w.t), 0.0, 0.0);
                big.draw(&big.pit, *c, &q);
            }
            Data::Still(n) => {
                draw_rectangle(
                    -4.0,
                    -4.0,
                    b.x + 8.0,
                    b.y + 8.0,
                    Color::new(0.10, 0.22, 0.42, 0.34 * on),
                );
                // la carátula de un reloj que casi no avanza
                let r = 74.0;
                for k in 0..60 {
                    let a = k as f32 / 60.0 * TAU;
                    let d = Vec2::from_angle(a);
                    let l = if k % 5 == 0 { 9.0 } else { 4.0 };
                    line(p + d * (r - l), p + d * r, 1.0, alpha(pal(18), 0.55 * on));
                }
                let left = 1.0 - w.t / w.len;
                let a = -PI * 0.5 - TAU * left;
                line(p, p + Vec2::from_angle(a) * (r - 14.0), 1.0, alpha(WHITE, 0.6 * on));
                line(
                    p,
                    p + Vec2::from_angle(-PI * 0.5) * (r - 34.0),
                    2.0,
                    alpha(pal(18), 0.5 * on),
                );
                ring(p, r + 2.0, alpha(pal(19), 0.4 * on));
                ring(p, 15.0, alpha(pal(10), 0.7 * on));
                for i in 0..(*n).min(40) {
                    let a = i as f32 * 2.399 + t * 2.0;
                    let q = p + Vec2::from_angle(a) * (17.0 + 0.45 * i as f32);
                    draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, pal(10));
                }
            }
            Data::Army(v) => {
                for x in v.iter().filter(|x| x.wait <= 0.0) {
                    let f = x.form;
                    let u = (-x.wait * 2.2).min(1.0);
                    if u < 1.0 {
                        ring(x.pos, 19.0 * (1.0 - u) + 3.0, alpha(f.coat(), 1.0 - u));
                    }
                    let g = SQUAD * f.size();
                    let ang = x.ang - self.aim + self.heading();
                    let look = vec4(1.0 - u, 0.0, 0.45, 0.4);
                    let state = vec4(1.0, 1.0 - (u * 1.6).min(1.0), 0.0, 1.0);
                    let tt = t + f as usize as f32 * 1.7;
                    paint_ship(big, f, x.pos, ang, g, self.bank * 2.0, look, state, tt);
                }
                // ya puedes elegir: el aro se va cerrando
                if self.army_ready() {
                    let left = 1.0 - w.t / w.len;
                    for k in 0..40 {
                        let u = k as f32 / 40.0;
                        if u < left {
                            let q = p + Vec2::from_angle(u * TAU - PI * 0.5) * 21.0;
                            draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(pal(28), 0.8));
                        }
                    }
                }
            }
            Data::Plain if w.ult == Ult::Glare => {
                let src = p + self.ahead(vec2(9.0, 0.0));
                let mut q = Pose::new(b.ceil() + 2.0, Vec2::ZERO, t);
                q.p[0] = vec4(src.x, src.y, (self.glare_half() * on).max(0.012), 1.0);
                q.p[1] = vec4(-1.0, 0.0, 0.0, t * 0.09);
                q.p[2] = vec4(0.0, PI - self.aim, 1.0, 0.0);
                big.draw(&big.glare, Vec2::ZERO, &q);
                disc(src, 5.0 + (t * 40.0).sin().abs(), alpha(WHITE, 0.9 * on));
            }
            _ => {}
        }
    }

    /// Tu nave cuando es del tamaño de un jefe.
    pub fn draw_colossal(&self, mats: &Mats) -> bool {
        let g = self.power_grow();
        if g < 1.05 {
            return false;
        }
        let p = self.player;
        let open = ((g - 1.0) / (HUGE - 1.0)).clamp(0.0, 1.0);
        let f = self.run.form;
        let (h, bank, t) = (self.heading(), self.bank * 2.0, self.time);
        // la tuya se viste de oro; las otras ya traen lo suyo
        let gold = if f == Form::Own { 1.0 } else { 0.0 };
        let g = g * f.size();
        // su sombra, y ella
        let below = p + vec2(4.0, 7.0) * (0.4 + 0.3 * g);
        paint_ship(
            &mats.beasts,
            f,
            below,
            h,
            g,
            bank,
            Vec4::ZERO,
            vec4(open, 0.0, 3.0, 0.40),
            t,
        );
        let look = vec4(0.35 * (1.0 - open), 0.0, 1.0, 1.0);
        paint_ship(&mats.beasts, f, p, h, g, bank, look, vec4(open, 0.0, gold, 1.0), t);
        true
    }

    /// El poder en vivo, recortado a un recuadro: para las cartas y para el corte.
    fn draw_vignette(&self, u: Ult, r: Rect, t: f32, mats: &Mats) {
        let big = &mats.beasts;
        let r = Rect::new(r.x.floor(), r.y.floor(), r.w.floor(), r.h.floor());
        let (at, size) = (r.point(), r.size());
        let mid = (size * 0.5).floor();
        match u {
            Ult::Hydra => crate::hidra::portrait(r, t, mats),
            Ult::Dragon => crate::dragon::portrait(r, t, mats),
            Ult::Lava => crate::volkan::portrait(r, t, mats),
            Ult::Glare => {
                let src = vec2(size.x * 0.13, mid.y);
                let mut q = Pose::new(size, Vec2::ZERO, t);
                q.p[0] = vec4(src.x, src.y, 0.42 + 0.05 * (t * 1.7).sin(), 1.0);
                q.p[1] = vec4(-1.0, 0.0, 0.0, t * 0.09);
                q.p[2] = vec4(0.0, PI, 1.0, 0.0);
                big.draw(&big.glare, at, &q);
                let mut q = Pose::new(size, src - vec2(13.0, 0.0), t);
                q.p[0] = vec4(0.0, 1.7, 0.0, 0.0);
                q.p[1] = vec4(0.0, 0.0, 0.3, 1.0);
                q.p[2] = vec4(1.0, 0.0, 0.0, 1.0);
                big.draw(&big.ship, at + q.org, &q);
            }
            Ult::Thorns => {
                for i in 0..3 {
                    let up = i % 2 == 1;
                    let x = size.x * (0.22 + 0.28 * i as f32);
                    let from = vec2(x, if up { -8.0 } else { size.y + 8.0 });
                    let to = vec2(x + 26.0, size.y * if up { 0.74 } else { 0.22 });
                    let mut q = Pose::new(size, Vec2::ZERO, t);
                    q.p[0] = vec4(0.0, 0.86 + 0.14 * (t * 1.2 + i as f32).sin(), 0.0, 1.0);
                    for (k, p) in q.pts.iter_mut().take(14).enumerate() {
                        let f = k as f32 / 13.0;
                        let c = from.lerp(to, f);
                        let sway = 13.0 * (f * PI).sin() + 3.0 * (f * 8.0 - t * 2.4).sin() * f;
                        *p = vec4(c.x - sway, c.y, 7.5 * (1.0 - 0.6 * f), 0.0);
                    }
                    big.draw(&big.root, at, &q);
                }
            }
            Ult::Nova => {
                for i in 0..2 {
                    let f = (t * 0.55 + 0.5 * i as f32).fract();
                    let mut q = Pose::new(size, mid, t);
                    q.p[0] = vec4(8.0 + size.x * 0.62 * f, 9.0 + 7.0 * f, 0.0, 1.0 - 0.5 * f);
                    big.draw(&big.wave, at + mid, &q);
                }
            }
            Ult::Hole => {
                let mut q = Pose::new(size, mid, t);
                q.p[0] = vec4(size.y * 0.29, 0.22 + 0.1 * (t * 0.6).sin(), 0.5, 1.0);
                big.draw(&big.pit, at + mid, &q);
            }
            Ult::Army => {
                // las seis que no traes, cada una en su lugar
                let mates = FORMS
                    .into_iter()
                    .rev()
                    .filter(|f| *f != self.run.form && self.has_form(*f));
                for (i, f) in mates.take(6).enumerate() {
                    let c = vec2(
                        size.x * (0.19 + 0.30 * (i / 2) as f32) + if i % 2 == 0 { 0.0 } else { 12.0 },
                        size.y * if i % 2 == 0 { 0.27 } else { 0.74 } + 1.5 * (t * 2.0 + i as f32).sin(),
                    );
                    let mut q = Pose::new(size, c, t + i as f32 * 1.7);
                    let own = matches!(f, Form::Own | Form::Eclipse);
                    let dark = f == Form::Eclipse;
                    let g = size.y / 64.0 * 1.42 * f.size().min(1.0);
                    let which = if own { dark as u8 as f32 } else { f as usize as f32 };
                    q.p[0] = vec4(0.0, g, which, 0.0);
                    q.p[1] = vec4(0.0, 0.0, 0.4, 0.4);
                    q.p[2] = vec4(1.0, 0.0, if dark { 6.0 } else { 0.0 }, 1.0);
                    big.draw(if own { &big.ship } else { &big.fleet }, at + c, &q);
                }
            }
            Ult::Giant => {
                let c = vec2(size.x * 0.54, mid.y + 1.5 * (t * 1.8).sin());
                let mut q = Pose::new(size, c, t);
                q.p[0] = vec4(0.0, size.y / 64.0 * 3.5, 0.0, 0.25 * (t * 1.1).sin());
                q.p[1] = vec4(0.0, 0.0, 1.0, 0.0);
                q.p[2] = vec4(0.5 + 0.5 * (t * 1.6).sin(), 0.0, 1.0, 1.0);
                big.draw(&big.ship, at + c, &q);
            }
            Ult::Still => {
                gl_use_material(&mats.ui);
                let c = at + mid;
                let ra = mid.y * 0.86;
                draw_poly(c.x, c.y, 32, ra, 0.0, Color::new(0.10, 0.26, 0.46, 0.55));
                for k in 0..36 {
                    let d = Vec2::from_angle(k as f32 / 36.0 * TAU);
                    let l = if k % 3 == 0 { 6.0 } else { 3.0 };
                    line(c + d * (ra - l), c + d * ra, 1.0, pal(18));
                }
                let a = -PI * 0.5 + (t * 0.5).floor() * TAU / 12.0;
                line(c, c + Vec2::from_angle(a) * (ra - 9.0), 1.0, WHITE);
                line(c, c + Vec2::from_angle(-PI * 0.5) * (ra - 14.0), 2.0, pal(19));
                // balas detenidas; una por una, se vuelven tuyas
                for i in 0..14 {
                    let f = i as f32 / 14.0;
                    let d = Vec2::from_angle(i as f32 * 2.4) * vec2(size.x * 0.42, mid.y * 0.72);
                    let q = c + d * (0.55 + 0.45 * f);
                    let mine = (t * 3.0) as i32 % 16 > i;
                    draw_rectangle(
                        q.x.floor() - 1.0,
                        q.y.floor(),
                        3.0,
                        1.0,
                        pal(if mine { 10 } else { 27 }),
                    );
                    draw_rectangle(
                        q.x.floor(),
                        q.y.floor() - 1.0,
                        1.0,
                        3.0,
                        pal(if mine { 10 } else { 27 }),
                    );
                    draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, WHITE);
                }
            }
        }
        gl_use_material(&mats.ui);
    }

    /// El corte: se para el mundo y tu nave cruza de cerca con el nombre de lo que viene.
    pub fn draw_cut(&self, txt: &Txt, mats: &Mats) {
        if self.cut <= 0.0 {
            return;
        }
        let foe = self.cut_foe.is_some();
        // la que está saliendo, aunque no sea la que traes puesta
        let mine = self.power.as_ref().map(|w| w.ult).or(self.run.ult);
        let Some(u) = self.cut_foe.or(mine) else {
            return;
        };
        let big = &mats.beasts;
        let (vw, vh) = (self.screen.x, self.screen.y);
        let t = CUT - self.cut;
        let k = ease(0.0, 0.10, t) * ease(0.0, 0.14, self.cut);
        let cy = (vh * 0.5).round();
        let h = (vh * 0.27).min(74.0) * k;
        if h < 1.0 {
            return;
        }
        let tilt = 16.0 * k;
        let c = ramp_color(if foe { Ramp::Red } else { u.ramp() }, 0.56);
        let band = |y0: f32, y1: f32, c: Color| {
            let (a, b) = (vec2(0.0, y0 + tilt), vec2(vw, y0 - tilt));
            let (d, e) = (vec2(0.0, y1 + tilt), vec2(vw, y1 - tilt));
            draw_triangle(a, b, d, c);
            draw_triangle(b, e, d, c);
        };
        band(cy - h - 6.0, cy + h + 6.0, c);
        band(cy - h - 2.0, cy + h + 2.0, WHITE);
        band(
            cy - h,
            cy + h,
            Color::new(0.03 + c.r * 0.10, 0.02 + c.g * 0.10, 0.07 + c.b * 0.10, 1.0),
        );
        // rayas de velocidad
        for i in 0..30 {
            let s = (i as f32 * 0.618).fract();
            let y = cy + (s * 2.0 - 1.0) * (h - 3.0);
            let v = 700.0 + 900.0 * (i as f32 * 0.37).fract();
            let l = 30.0 + 80.0 * (i as f32 * 0.71).fract();
            let x = vw + 120.0 - (t * v + i as f32 * 97.0).rem_euclid(vw + 260.0);
            let y = y - tilt * (x / vw * 2.0 - 1.0);
            draw_rectangle(x.floor(), y.floor(), l, 1.0, alpha(c, 0.25 + 0.4 * s));
        }
        // tu nave: entra de golpe, casi se detiene y sale disparada
        let run = ease(0.0, 0.16, t);
        let gone = ((t - 0.62) / 0.23).max(0.0);
        let x = -90.0 + (vw * 0.24 + 90.0) * run + 26.0 * t + vw * 1.6 * gone * gone;
        let g = (vh / 270.0 * 5.4).clamp(4.2, 7.0);
        let at = vec2(x, cy - tilt * (x / vw * 2.0 - 1.0) + 2.0 * (t * 30.0).sin());
        let form = if foe { self.foe_form() } else { self.run.form };
        let g = g * if form == Form::Own { 1.0 } else { 0.86 };
        let look = vec4(0.8 * (1.0 - ease(0.0, 0.14, t)), 0.0, 0.7 + 0.5 * gone.min(1.0), 0.0);
        let state = vec4(ease(0.16, 0.34, t), 0.0, if foe { 2.0 } else { 0.0 }, 1.0);
        paint_ship(&mats.beasts, form, at, -0.06, g, 0.0, look, state, self.time + t * 3.0);
        gl_use_material(&mats.ui);
        // el nombre, y su marca detrás
        let nx = vw * 0.66 + 40.0 * (1.0 - ease(0.05, 0.24, t)) - 10.0 * t;
        let ny = cy - tilt * (nx / vw * 2.0 - 1.0);
        let a = ease(0.05, 0.16, t);
        if h > 24.0 {
            // de media pantalla al borde, recortado a la franja inclinada
            let slope = -2.0 * tilt / vw;
            big.band.set(Some(vec3(cy - h + tilt, cy + h + tilt, slope)));
            let x0 = nx - vw * 0.29;
            let c0 = (x0 + vw) * 0.5;
            let yc = cy + tilt + slope * c0;
            let r = Rect::new(x0, yc - h - tilt * 0.4, vw - x0 + 2.0, 2.0 * h + tilt * 0.8);
            self.draw_vignette(u, r, self.time + 2.0 * t, mats);
            big.band.set(None);
            // y un velo para que el nombre se lea encima
            let y = |x: f32, d: f32| ny + d + slope * (x - nx);
            let dark = Color::new(0.03, 0.02, 0.07, 0.60 * a);
            let (p, q) = (vec2(x0, y(x0, -24.0)), vec2(vw, y(vw, -24.0)));
            let (v, w) = (vec2(x0, y(x0, 15.0)), vec2(vw, y(vw, 15.0)));
            draw_triangle(p, q, v, dark);
            draw_triangle(q, w, v, dark);
        }
        let text_c = |s: &str, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, (nx - txt.width(s, size) * 0.5).round(), y.round(), size, c);
            gl_use_material(&mats.ui);
        };
        text_c(
            if foe {
                "TU DEFINITIVA, EN SUS MANOS"
            } else {
                self.cut_tag.unwrap_or("HABILIDAD DEFINITIVA")
            },
            ny - 14.0,
            8,
            alpha(pal(20), a),
        );
        let rows = wrap_big(txt, u.name(), vw * 0.52);
        let y0 = ny + 5.0 - 8.0 * (rows.len() as f32 - 1.0) + if rows.len() > 1 { 5.0 } else { 0.0 };
        for (i, r) in rows.iter().enumerate() {
            let y = y0 + 17.0 * i as f32;
            // con borde oscuro: se lee encima de lo que sea
            let nx0 = (nx - txt.width(r, 16) * 0.5).round();
            gl_use_material(&mats.text_ui);
            for o in [
                vec2(-1.0, 0.0),
                vec2(1.0, 0.0),
                vec2(0.0, -1.0),
                vec2(0.0, 1.0),
                vec2(1.0, 2.0),
            ] {
                txt.draw(r, nx0 + o.x, y.round() + o.y, 16, alpha(pal(25), a));
            }
            gl_use_material(&mats.ui);
            text_c(
                r,
                y,
                16,
                alpha(if t < 0.2 && (t * 24.0).fract() < 0.5 { c } else { WHITE }, a),
            );
            // y una raya de su color que crece
            let w = txt.width(r, 16) * ease(0.1, 0.45, t);
            draw_rectangle((nx - w * 0.5).round(), y.round() + 4.0, w, 2.0, alpha(c, a));
        }
    }

    /// El botón con su carga: se llena en redondo y brilla cuando está lista.
    pub fn draw_ult_button(&self, txt: &Txt, mats: &Mats) {
        let Some(u) = self.run.ult else { return };
        let (c, r) = self.ult_button();
        let t = self.time;
        let ready = self.run.ult_charge >= 1.0 && self.power.is_none();
        let fill = self.power.as_ref().map_or(self.run.ult_charge, |p| p.left());
        let col = ramp_color(u.ramp(), 0.7);
        if ready {
            let g = r + 3.0 + 2.0 * (t * 5.0).sin();
            draw_poly(c.x + 0.5, c.y + 0.5, 28, g + 2.0, 0.0, alpha(col, 0.16));
            ring(c, g, alpha(col, 0.75));
        }
        draw_poly(c.x + 0.5, c.y + 0.5, 28, r, 0.0, Color::new(0.05, 0.04, 0.1, 0.82));
        // la carga: una vuelta de puntos
        let n = 32;
        for i in 0..n {
            let f = i as f32 / n as f32;
            let q = c + Vec2::from_angle(-PI * 0.5 + f * TAU) * (r - 1.0);
            let on = f < fill;
            let k = if !on {
                pal(23)
            } else if self.power.is_some() || (ready && ((t * 1.4).fract() - f).abs() < 0.08) {
                WHITE
            } else {
                col
            };
            draw_rectangle(q.x.round(), q.y.round(), 2.0, 2.0, k);
        }
        draw_icon(
            u.icon(),
            c + 0.5,
            1.0,
            u.ramp(),
            if ready || self.power.is_some() { 1.0 } else { 0.42 },
        );
        if let Some(o) = self.run.owned(u).filter(|o| o.worn > 0.2 && self.power.is_none()) {
            self.draw_worn(o.worn, c + vec2(1.0, 6.0));
        }
        self.draw_swap_button(txt, mats);
        if self.army_ready() {
            // otra vez el botón, y eliges nave de una vez
            gl_use_material(&mats.text_ui);
            let s = "ELIGE";
            let y = c.y - r - 6.0 + ((t * 5.0).sin() * 1.4).round();
            txt.draw(s, (c.x - txt.width(s, 8) * 0.5 + 1.0).round(), y, 8, WHITE);
            gl_use_material(&mats.ui);
        }
        if ready && !self.pad.enabled {
            gl_use_material(&mats.text_ui);
            let w = txt.width("E", 8);
            txt.draw(
                "E",
                (c.x - w * 0.5 + 1.0).round(),
                c.y - r - 6.0,
                8,
                if (t * 3.0).fract() < 0.6 { WHITE } else { col },
            );
            gl_use_material(&mats.ui);
        }
    }

    /// Al vencer a un jefe: quedarte con su poder, o reforzar el tuyo.
    pub fn draw_powers(&self, txt: &Txt, mats: &Mats, rects: &[Rect]) {
        let cx = (self.screen.x * 0.5).round();
        let t = self.time;
        let touch = self.pad.enabled;
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, (x - txt.width(s, size) * 0.5).round(), y, size, c);
            gl_use_material(&mats.ui);
        };
        let top = rects.first().map(|r| r.y).unwrap_or(60.0);
        let offers = self.power_offers();
        let first = self.run.ult.is_none();
        text_c("HABILIDAD DEFINITIVA", cx, top - 16.0, 16, pal(10));
        text_c(
            if first {
                "EL PODER DE QUIEN VENCISTE AHORA ES TUYO"
            } else {
                "SUMA UNO NUEVO O REFUERZA LOS TUYOS: TODOS SE QUEDAN"
            },
            cx,
            top - 6.0,
            8,
            pal(21),
        );
        for (i, (r, (u, lv))) in rects.iter().zip(&offers).enumerate() {
            let k = ((self.pick_t - i as f32 * 0.09) / 0.32).clamp(0.0, 1.0);
            let back = 1.0 + 0.9 * (k - 1.0).powi(3) + (k - 1.0).powi(2);
            let c = ramp_color(u.ramp(), 0.7);
            let mine = self.run.owned(*u).is_some();
            let mid = (r.x + r.w * 0.5).round();
            let hover = !touch && r.contains(self.mouse) && k >= 1.0;
            let w = (r.w * back.clamp(0.04, 1.06)).round();
            let y0 = r.y - if hover { 2.0 } else { 0.0 };
            let x0 = (mid - w * 0.5).round();
            draw_rectangle(x0 - 1.0, y0 - 1.0, w + 2.0, r.h + 2.0, pal(25));
            draw_rectangle(x0, y0, w, r.h, Color::new(0.07, 0.05, 0.13, 0.97));
            draw_rectangle(x0, y0, w, 13.0, alpha(c, 0.32));
            if k < 0.7 {
                frame(x0, y0, w, r.h, 1.0, c);
                continue;
            }
            // (angosta: la viñeta cede lugar a los renglones)
            let thin = r.w < 110.0;
            let tall = if thin { 50.0 } else { 62.0 };
            let show = Rect::new(r.x + 1.0, y0 + 13.0, r.w - 2.0, tall);
            draw_rectangle(
                show.x,
                show.y,
                show.w,
                show.h,
                Color::new(0.02 + c.r * 0.07, 0.02 + c.g * 0.07, 0.06 + c.b * 0.07, 1.0),
            );
            self.draw_vignette(*u, show, t + i as f32 * 1.3, mats);
            draw_rectangle(show.x, show.y + show.h, show.w, 1.0, alpha(c, 0.6));
            frame(x0, y0, w, r.h, if hover { 2.0 } else { 1.0 }, c);
            text_c(
                match (mine, thin) {
                    (true, false) => "YA ES TUYO: MÁS FUERTE",
                    (true, true) => "MÁS FUERTE",
                    _ => "PODER NUEVO",
                },
                mid,
                y0 + 10.0,
                8,
                c,
            );
            draw_icon(u.icon(), vec2(r.x + 9.0, y0 + 20.0), 1.0, u.ramp(), 1.0);
            let mut y = show.y + show.h + 12.0;
            for l in wrap(txt, u.name(), r.w - 8.0) {
                text_c(&l, mid, y, 8, c);
                y += 9.0;
            }
            y += 3.0;
            let desc = if thin {
                let whole = settled(u.desc().map(|d| tr(d).to_string()).join(" "));
                wrap(txt, &whole, r.w - 6.0)
            } else {
                u.desc().map(|d| d.to_string()).to_vec()
            };
            for l in &desc {
                text_c(l, mid, y, 8, pal(20));
                y += 9.0;
            }
            // el nivel
            let y = y0 + r.h - 15.0;
            for q in 0..TOP {
                let on = q < *lv;
                let new = mine && q + 1 == *lv;
                let col = if new && (t * 3.0).fract() < 0.5 {
                    WHITE
                } else if on {
                    c
                } else {
                    pal(23)
                };
                draw_rectangle(mid - 14.0 + 6.0 * q as f32, y, 4.0, 3.0, col);
            }
            text_c(
                &if self.run.owned(*u).is_some_and(|o| o.lv >= TOP) {
                    "AL MÁXIMO".to_string()
                } else if mine && thin {
                    format!("NIVEL {lv}")
                } else if mine {
                    format!("NIVEL {lv} · +30% FUERZA")
                } else {
                    "NIVEL 1".to_string()
                },
                mid,
                y0 + r.h - 4.0,
                8,
                pal(21),
            );
        }
        if let Some(r) = rects.last().filter(|_| self.pick_t > 0.5) {
            let y = (r.y + r.h + 12.0).min(self.screen.y - 12.0);
            text_c("SE CARGA PEGANDO, DERRIBANDO Y ROZANDO BALAS", cx, y, 8, pal(20));
            text_c(
                if touch {
                    "LISTA: TOCA SU ICONO ABAJO A LA DERECHA"
                } else {
                    "LISTA: SUÉLTALA CON LA TECLA E"
                },
                cx,
                y + 10.0,
                8,
                pal(18),
            );
        }
    }

    pub fn power_lights(&self, v: &mut Vec<Light>) {
        let Some(w) = &self.power else { return };
        let on = ease(0.0, 0.3, w.t) * ease(0.0, 0.35, w.len - w.t);
        let mut put = |pos: Vec2, radius: f32, color: Vec3, intensity: f32| {
            v.push(Light {
                pos,
                z: 26.0,
                radius,
                color,
                intensity: intensity * on,
            });
        };
        match &w.data {
            Data::Waves(x) => {
                for (c, r) in x {
                    put(*c, 60.0 + r, vec3(1.0, 0.6, 0.25), 1.2 * (1.0 - r / 900.0).max(0.0));
                }
            }
            Data::Hole(c, _) => put(*c, 130.0, vec3(1.0, 0.5, 0.25), 1.1),
            Data::Dragon(d, _) => {
                for q in d.spots().iter().step_by(2) {
                    put(*q, 80.0, vec3(1.0, 0.56, 0.2), 0.8);
                }
            }
            Data::Army(x) => {
                for a in x.iter().filter(|a| a.wait <= 0.0) {
                    let c = a.form.coat();
                    put(a.pos, 40.0, vec3(c.r, c.g, c.b), 0.6);
                }
            }
            Data::Plain if w.ult == Ult::Glare => {
                for i in 1..5 {
                    let c = crate::prisma::spectrum(self.time * 0.4 + i as f32 * 0.21);
                    let q = self.player + self.ahead(vec2(90.0 * i as f32, 0.0));
                    put(q, 60.0 + 30.0 * i as f32, vec3(c.r, c.g, c.b), 1.2);
                }
            }
            _ => put(self.player, 130.0, ramp_rgb(w.ult.ramp()), 0.7),
        }
    }
}

/// Parte un nombre largo en renglones de letra grande.
fn wrap_big(txt: &Txt, s: &str, w: f32) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for word in tr(s).split(' ') {
        match rows.last_mut() {
            Some(r) if txt.width(&settled(format!("{r} {word}")), 16) <= w => {
                r.push(' ');
                r.push_str(word);
            }
            _ => rows.push(word.to_string()),
        }
    }
    rows.into_iter().map(settled).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forja::BossKind;

    /// Cada jefe grande deja la suya, y ninguna se repite.
    #[test]
    fn cada_jefe_deja_la_suya() {
        let mut seen = Vec::new();
        for z in [Zone::Sea, Zone::City, Zone::Eden, Zone::Crystal] {
            let u = Ult::from_boss(BossKind::Titan(z)).expect("los titanes dejan poder");
            assert!(!seen.contains(&u));
            seen.push(u);
        }
        assert_eq!(Ult::from_boss(BossKind::Maw), Some(Ult::Hole));
        assert_eq!(Ult::from_boss(BossKind::Forged(false)), None);
        for u in ULTS {
            assert!(!u.name().is_empty() && u.len() > 3.0);
            assert!(u.icon().iter().all(|r| r.len() == 9));
        }
    }
}
