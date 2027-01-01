//! La balanza: lo que te salva.
//!
//! `flaqueza.rs` anota qué te pega. Aquí el Corazón anota lo contrario: qué te libró de cada golpe
//! (el escudo, un casco de sobra, el Pulso...). Cuando llevas rato sin pasar un susto lo pesa, le
//! pone un candado a lo que más te salva y mira si eres tan bueno sin eso.
//!
//! El candado se abre de dos maneras: pasando una prueba corta (rozar balas, que no te den, tumbar
//! de cerca), y entonces te llevas una corona, o venciendo al jefe del lugar. Mientras nadie te
//! asuste, cada vez pesa más cosas a la vez. Quien va con lo justo no lo ve nunca.

use crate::flota::Form;
use crate::gfx::*;
use crate::iconos::{self, Icon};
use crate::juego::*;
use crate::mejoras::*;
use crate::retrato::Mark;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;

/// Lo que puede librarte de un golpe o devolverte lo perdido.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Guard {
    Shield,
    Hulls,
    Mend,
    Pulse,
    Orbit,
    Caps,
    Ship,
}

pub const GUARDS: usize = 7;
pub const ALL_GUARDS: [Guard; GUARDS] = [
    Guard::Shield,
    Guard::Hulls,
    Guard::Mend,
    Guard::Pulse,
    Guard::Orbit,
    Guard::Caps,
    Guard::Ship,
];

impl Guard {
    pub fn name(self, form: Form) -> &'static str {
        match self {
            Guard::Shield => "ESCUDO",
            Guard::Hulls => "CASCOS DE SOBRA",
            Guard::Mend => "REPARACIONES",
            Guard::Pulse => "PULSO",
            Guard::Orbit => "ÓRBITAS",
            Guard::Caps => "CÁPSULAS",
            Guard::Ship => form.name(),
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Guard::Shield => &iconos::SHIELD,
            Guard::Hulls => &iconos::HULL,
            Guard::Mend => &iconos::CROSS,
            Guard::Pulse => &iconos::WAVES,
            Guard::Orbit => &iconos::ORBIT,
            Guard::Caps => &iconos::GHOST,
            Guard::Ship => &iconos::NESTED,
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Guard::Shield | Guard::Pulse | Guard::Orbit => Ramp::Cyan,
            Guard::Hulls | Guard::Mend => Ramp::Lime,
            Guard::Caps => Ramp::Steel,
            Guard::Ship => Ramp::Magenta,
        }
    }

    /// Cuántas veces te salvó, dicho por él.
    fn count(self, n: u32, form: Form) -> String {
        match self {
            Guard::Shield => format!("TU ESCUDO TE SALVÓ {n} VECES."),
            Guard::Hulls => format!("TUS CASCOS DE SOBRA TE SALVARON {n} VECES."),
            Guard::Mend => format!("LAS REPARACIONES TE SALVARON {n} VECES."),
            Guard::Pulse => format!("TU PULSO TE SALVÓ {n} VECES."),
            Guard::Orbit => format!("TUS ÓRBITAS TE SALVARON {n} VECES."),
            Guard::Caps => format!("LAS CÁPSULAS TE SALVARON {n} VECES."),
            Guard::Ship => format!("{} TE SALVÓ {n} VECES.", form.name()),
        }
    }

    /// La prueba que le va mejor.
    fn test(self) -> Test {
        match self {
            Guard::Shield | Guard::Pulse => Test::Graze,
            Guard::Hulls | Guard::Caps => Test::Clean,
            Guard::Mend | Guard::Orbit | Guard::Ship => Test::Near,
        }
    }
}

/// Lo que te pide para devolvértelo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Test {
    /// Rozar tantas balas.
    Graze,
    /// Tantos segundos sin que te den.
    Clean,
    /// Tumbar tantas naves de cerca.
    Near,
    /// Contra él no hay prueba que valga: se abre soltando a sus títeres.
    Free,
}

/// Con cuánto te deja pelear el Corazón (en cascos de sobra): si pegas normal, y si pegas con todo.
const EVEN: (f32, f32) = (8.5, 3.5);

/// Qué tan cerca es «de cerca».
pub const NEAR: f32 = 96.0;

impl Test {
    fn need(self, k: f32) -> f32 {
        match self {
            Test::Graze => (40.0 * k).round(),
            Test::Clean => (40.0 * k).round(),
            Test::Near => (12.0 * k).round(),
            Test::Free => f32::MAX,
        }
    }

    pub fn label(self, done: f32, need: f32) -> String {
        let (a, b) = (done.floor(), need);
        match self {
            Test::Graze => format!("ROZA {a:.0}/{b:.0}"),
            Test::Clean => format!("SIN GOLPES {a:.0}/{b:.0}"),
            Test::Near => format!("DE CERCA {a:.0}/{b:.0}"),
            Test::Free => "SUELTA A SU TÍTERE".to_string(),
        }
    }

    fn tip(self, need: f32) -> String {
        match self {
            Test::Graze => format!("ROZA {need:.0} BALAS Y SE ABRE"),
            Test::Clean => format!("{need:.0} SEGUNDOS SIN QUE TE DEN Y SE ABRE"),
            Test::Near => format!("TUMBA {need:.0} NAVES DE CERCA Y SE ABRE"),
            Test::Free => "CADA TÍTERE QUE SUELTES ABRE UNO".to_string(),
        }
    }
}

/// Un candado puesto.
pub struct Lock {
    pub guard: Guard,
    pub test: Test,
    pub done: f32,
    pub need: f32,
    /// Hace cuánto, y el destello de cuando avanza.
    pub t: f32,
    pub glow: f32,
    /// La nave que traías, si es eso lo que guarda.
    pub ship: Form,
    /// Lo que pesaba.
    w: f32,
}

/// La balanza bajando del cielo: lo que va a pesar y lo que dice.
pub struct Weighing {
    pub t: f32,
    pub quick: bool,
    pub picks: Vec<(Guard, u32)>,
    pub words: Vec<(f32, String)>,
}

impl Weighing {
    /// Cuándo cierra el candado y cuándo termina todo.
    pub fn snap(&self) -> f32 {
        if self.quick {
            2.7
        } else {
            4.1
        }
    }
    pub fn len(&self) -> f32 {
        self.snap() + 2.3
    }
}

#[derive(Default)]
pub struct Balanza {
    /// Golpes que te evitó cada cosa: en toda la partida, y desde la última vez que lo pesó.
    pub saved: [f32; GUARDS],
    fresh: [f32; GUARDS],
    /// Segundos de pelea sin pasar un susto, y qué tan fresco está el último (1 → 0).
    pub calm: f32,
    pub scare: f32,
    pub locks: Vec<Lock>,
    pub scene: Option<Weighing>,
    /// Descanso antes de poder poner otro.
    rest: f32,
    /// Lo último que soltó: no lo vuelve a pedir enseguida.
    last: Option<Guard>,
    /// Veces que pesó, pruebas pasadas.
    pub times: u32,
    pub crowns: u32,
    /// Cascos de sobra que están bajo candado.
    pub caged: i32,
    /// Para no contar dos veces el mismo golpe que atravesó el fantasma.
    haunt: f32,
    /// Destello de una corona nueva.
    pub shine: f32,
}

impl Game {
    /// ¿Está bajo candado?
    pub fn barred(&self, g: Guard) -> bool {
        self.balanza.locks.iter().any(|l| l.guard == g)
    }

    /// Algo te acaba de librar de un golpe (`k`: cuánto de un golpe).
    pub fn saved_by(&mut self, g: Guard, k: f32) {
        self.balanza.saved[g as usize] += k;
        self.balanza.fresh[g as usize] += k;
    }

    /// ¿Esta bala te iba a dar?
    pub fn was_coming(&self, e: &EBullet) -> bool {
        let d = self.player - e.pos;
        let v2 = e.vel.length_squared().max(1.0);
        let t = d.dot(e.vel) / v2;
        (0.0..1.1).contains(&t) && (d - e.vel * t).length() < 2.5 + e.kind.radius()
    }

    /// Un golpe que pasó de largo porque eras un fantasma.
    pub fn phased(&mut self) {
        if self.balanza.haunt <= 0.0 && self.invuln <= 0.0 {
            self.balanza.haunt = 1.6;
            self.saved_by(Guard::Caps, 1.0);
        }
    }

    /// Cascos que tendrías sin candados.
    pub fn hull_cap(&self) -> i32 {
        self.hull_max + self.balanza.caged
    }

    /// Perdiste un casco: si quedaste mal, eso fue un susto.
    pub fn scared(&mut self) {
        let low = if self.hull_cap() >= 5 { 2 } else { 1 };
        let b = &mut self.balanza;
        if self.hull <= low {
            b.calm = 0.0;
            b.scare = 1.0;
        } else {
            b.calm = (b.calm - 25.0).max(0.0);
        }
        for l in b.locks.iter_mut().filter(|l| l.test == Test::Clean) {
            l.done = 0.0;
        }
    }

    /// Cualquier golpe, aunque lo pare el escudo, rompe la cuenta de «sin golpes».
    pub fn touched(&mut self) {
        for l in self.balanza.locks.iter_mut().filter(|l| l.test == Test::Clean) {
            l.done = 0.0;
        }
    }

    /// Para medir: con `PULSO_SIN=Shield,Pulse` esos candados están siempre puestos.
    fn always_barred(&mut self) {
        static OFF: std::sync::OnceLock<Vec<Guard>> = std::sync::OnceLock::new();
        let off = OFF.get_or_init(|| {
            let s = std::env::var("PULSO_SIN").unwrap_or_default();
            ALL_GUARDS
                .into_iter()
                .filter(|g| s.split(',').any(|w| w == format!("{g:?}")))
                .collect()
        });
        for g in off {
            if !self.barred(*g) {
                self.put_lock(*g);
                if let Some(l) = self.balanza.locks.last_mut() {
                    l.need = f32::MAX;
                }
            }
        }
    }

    pub fn update_balanza(&mut self, dt: f32) {
        if DEBUG {
            self.always_barred();
        }
        self.balanza.haunt -= dt;
        self.balanza.shine = (self.balanza.shine - dt).max(0.0);
        if !self.alive {
            self.balanza.scene = None;
            return;
        }
        if self.balanza.scene.is_some() {
            self.weigh(dt);
            return;
        }
        let fight =
            matches!(self.stage, Stage::Waves | Stage::Boss) && !self.staging() && !self.titan_hush() && !self.debut();
        if !fight || self.rift.on() {
            return;
        }
        self.balanza.calm += dt;
        self.balanza.scare = (self.balanza.scare - dt / 150.0).max(0.0);
        self.balanza.rest -= dt;
        let mut open = Vec::new();
        for l in self.balanza.locks.iter_mut() {
            l.t += dt;
            l.glow = (l.glow - dt * 3.0).max(0.0);
            if l.test == Test::Clean {
                l.done += dt;
            }
            if l.done >= l.need {
                open.push(l.guard);
            }
        }
        for g in open {
            self.open_lock(g, true);
        }
        if self.time_to_weigh() {
            self.start_weighing();
        }
    }

    /// Un roce más, o una nave más que tumbaste de cerca.
    pub fn test_step(&mut self, t: Test) {
        if self.rift.on() {
            return;
        }
        for l in self.balanza.locks.iter_mut().filter(|l| l.test == t) {
            l.done += 1.0;
            l.glow = 1.0;
        }
    }

    /// Lo que pesa cada protección, en cascos: cuánto aguantas de más por tenerla.
    fn weight(&self, g: Guard) -> f32 {
        let r = &self.run;
        let on = |x: bool, k: f32| if x { k } else { 0.0 };
        match g {
            Guard::Shield => on(r.shield, 2.5),
            Guard::Hulls => (self.hull_max - 3).max(0) as f32,
            Guard::Mend => 1.0,
            Guard::Pulse => {
                0.8 + on(r.overload, 1.0) + on(r.reserve, 0.5) + on(r.double_wave, 0.4) + 0.25 * (r.resonance - 1.0)
            }
            Guard::Orbit => 0.5 * r.orbit as f32,
            Guard::Caps => 1.2 * r.clock.min(2.0),
            Guard::Ship => on(r.form != Form::Own, 1.0),
        }
    }

    /// Todo lo que te protege ahora mismo.
    pub fn capital(&self) -> f32 {
        let free = ALL_GUARDS.into_iter().filter(|g| !self.barred(*g));
        free.map(|g| self.weight(g)).sum::<f32>() + if self.run.phoenix { 1.5 } else { 0.0 }
    }

    /// Cuánto te deja llevar. Si hace poco pasaste un susto, más; si hace rato que no, menos.
    fn allowance(&self) -> f32 {
        let n = self.run.visited.len() as f32;
        let base = match self.run.lap {
            0 => (10.0 - 0.5 * n).max(6.5),
            l => (6.8 - 0.8 * l as f32).max(3.6),
        };
        let b = &self.balanza;
        base + 3.5 * b.scare - ((b.calm - 150.0) / 100.0).clamp(0.0, 4.0)
    }

    /// Cuántos candados aguanta este momento de la partida.
    fn lock_room(&self) -> usize {
        let n = self.run.visited.len();
        match self.run.lap {
            0 if n < 4 => 0,
            0 if n < 7 => 1,
            0 => 2,
            1 => 3,
            _ => 4,
        }
    }

    fn time_to_weigh(&self) -> bool {
        let b = &self.balanza;
        let over = self.capital() - self.allowance();
        if b.locks.len() >= self.lock_room() || b.rest > 0.0 || over < 0.5 || self.stage != Stage::Waves {
            return false;
        }
        // al principio del lugar, o si se alarga la calma, a la mitad: siempre que no haya nada en marcha
        let len = waves_len(self.run.zone);
        let early = self.stage_t < 1.0;
        let late = b.calm > 200.0 && self.stage_t > len * 0.4 && self.stage_t < len * 0.85;
        let star = matches!(self.run.zone, Zone::Nova | Zone::Hole);
        let quiet = self.events.is_empty()
            && !self
                .foes
                .iter()
                .any(|f| matches!(f.role, Role::Elite | Role::Nemesis | Role::Colossus))
            && self.coraza.hunt <= 0.0
            && self.coraza.raid.is_none()
            && self.x.shop.is_none()
            && self.x.friend.is_none()
            && self.x.portal.is_none()
            && self.cards.is_empty()
            && self.power.is_none()
            && self.traps.now.is_none();
        let soon = self.schedule.first().is_some_and(|(at, _)| at - self.stage_t < 7.0);
        (early || late && !soon)
            && quiet
            && !star
            && self.nest.depth == 0
            && !self.nest.busy()
            && self.nest.grow <= 0.0
            && self.nest.zoom.is_none()
            && !self.fenix.rising()
            && !self.duo_busy()
            && !self.duo_hush()
            && !self.duo_fallen()
            && !self.flota.due
            && !self.weighable(1).is_empty()
    }

    /// ¿Traes eso, y se te puede quitar?
    fn can_weigh(&self, g: Guard) -> bool {
        !self.barred(g)
            && match g {
                Guard::Shield => self.run.shield,
                Guard::Hulls => self.hull_max > 3,
                // contra el Corazón el Pulso hace falta; entre dos, es del otro
                Guard::Pulse => self.run.zone != Zone::Heart && !self.duo_on(),
                Guard::Orbit => self.run.orbit > 0,
                Guard::Mend | Guard::Caps => true,
                // la oscura se pelea aparte (`eclipse.rs`)
                Guard::Ship => !matches!(self.run.form, Form::Own | Form::Eclipse),
            }
    }

    /// Lo que más te ha salvado, de más a menos.
    fn weighable(&self, n: usize) -> Vec<(Guard, u32)> {
        let b = &self.balanza;
        let mut v: Vec<(Guard, f32)> = ALL_GUARDS
            .into_iter()
            .filter(|g| self.can_weigh(*g) && self.weight(*g) >= 0.8 && b.fresh[*g as usize] >= 1.0)
            .map(|g| {
                let again = if b.last == Some(g) { 0.35 } else { 1.0 };
                (g, b.fresh[g as usize] * again)
            })
            .collect();
        v.sort_by(|a, c| c.1.total_cmp(&a.1));
        v.truncate(n);
        v.into_iter()
            .map(|(g, _)| (g, b.saved[g as usize].round().max(2.0) as u32))
            .collect()
    }

    /// Antes de pelear contra él: te deja con lo mismo que a cualquiera. Dice si había algo de más.
    pub fn level_field(&mut self) -> bool {
        let even = EVEN.0 + (EVEN.1 - EVEN.0) * self.run.might();
        let mut over = self.capital() - even;
        if over < 0.5 {
            return false;
        }
        let b = &self.balanza;
        let mut v: Vec<(Guard, f32, f32)> = ALL_GUARDS
            .into_iter()
            .filter(|g| self.can_weigh(*g) && self.weight(*g) >= 0.8)
            .map(|g| (g, b.saved[g as usize], self.weight(g)))
            .collect();
        // primero lo que más te salvó
        v.sort_by(|a, c| (c.1 + c.2).total_cmp(&(a.1 + a.2)));
        let mut picks = Vec::new();
        for (g, n, w) in v {
            // si con eso te deja muy abajo, busca algo más chico
            if over >= 0.5 && over - w > -1.3 && picks.len() < 6 {
                over -= w;
                picks.push((g, n.round().max(2.0) as u32));
            }
        }
        if picks.is_empty() {
            return false;
        }
        self.bring_scale(picks);
        true
    }

    /// Se abre uno, empezando por lo que pesa menos: se lo debes al que soltaste.
    pub fn free_lock(&mut self) {
        let best = self
            .balanza
            .locks
            .iter()
            .min_by(|a, b| a.w.total_cmp(&b.w))
            .map(|l| l.guard);
        if let Some(g) = best {
            self.open_lock(g, false);
        }
    }

    /// Baja la balanza.
    fn start_weighing(&mut self) {
        let room = self.lock_room() - self.balanza.locks.len().min(self.lock_room());
        // lo que más te ha salvado, hasta quedar parejos
        let mut over = self.capital() - self.allowance();
        let mut picks = self.weighable(room.max(1));
        let all = picks.len();
        picks.retain(|(g, _)| {
            let take = over >= 0.5;
            over -= self.weight(*g);
            take
        });
        picks.truncate(all.max(1));
        self.bring_scale(picks);
    }

    fn bring_scale(&mut self, picks: Vec<(Guard, u32)>) {
        let calm = self.balanza.calm;
        let quick = self.balanza.times > 0;
        let form = self.run.form;
        let (first, n) = picks[0];
        let without = match &picks[..] {
            [a] => format!("SIN {}.", a.0.name(form)),
            [a, c] => format!("SIN {} NI {}.", a.0.name(form), c.0.name(form)),
            [a, c, ..] => format!("SIN {}, SIN {} Y SIN NADA.", a.0.name(form), c.0.name(form)),
            [] => return,
        };
        const AGAIN: [&str; 4] = [
            "¿Y SI TE QUITO ESO?",
            "ASÍ CUALQUIERA.",
            "VAMOS A NIVELAR ESTO.",
            "VEREMOS SI ERES TAN BUENO...",
        ];
        let snap = Weighing {
            t: 0.0,
            quick,
            picks: Vec::new(),
            words: Vec::new(),
        }
        .snap();
        let words = vec![
            (0.7, first.count(n, form)),
            (
                snap - 1.5,
                if quick {
                    AGAIN[(self.balanza.times as usize - 1) % AGAIN.len()].to_string()
                } else {
                    "VEREMOS SI ERES TAN BUENO...".to_string()
                },
            ),
            (snap, without),
        ];
        self.note(&format!(
            "balanza {:?} calma={:.0} llevas={:.1} deja={:.1} pesa={:.0?}",
            picks,
            calm,
            self.capital(),
            self.allowance(),
            self.balanza.fresh
        ));
        self.balanza.scene = Some(Weighing {
            t: 0.0,
            quick,
            picks,
            words,
        });
        self.balanza.times += 1;
        self.banners.clear();
        self.run.mind.voice = None;
        self.tip = None;
        self.ebullets.clear();
        self.beams.clear();
        self.snd(Sfx::Warning);
    }

    /// Para pruebas: baja la balanza ahora mismo.
    pub fn debug_weigh(&mut self) {
        for (g, n) in [(Guard::Shield, 23.0), (Guard::Hulls, 9.0), (Guard::Pulse, 6.0)] {
            self.balanza.saved[g as usize] += n;
            self.balanza.fresh[g as usize] += n;
        }
        self.start_weighing();
    }

    /// Mientras pesa, nadie dispara.
    fn weigh(&mut self, dt: f32) {
        let Some(mut w) = self.balanza.scene.take() else { return };
        let was = w.t;
        w.t += dt;
        let mark = |s: f32| w.t >= s && was < s;
        self.invuln = self.invuln.max(0.6);
        self.ebullets.clear();
        self.beams.clear();
        self.strikes.clear();
        self.run.mind.reads.clear();
        // el reloj del escenario espera
        self.stage_t -= dt;
        self.spawn_t = self.spawn_t.max(0.8);
        for f in self.foes.iter_mut() {
            f.fire = f.fire.max(0.8);
        }
        let at = self.scale_at();
        if mark(0.75) {
            self.snd(Sfx::Beat);
            self.push_wave(at, 1.4, 360.0);
        }
        if mark(w.snap()) {
            for (g, _) in w.picks.clone() {
                self.put_lock(g);
            }
            self.snd(Sfx::Slam);
            self.snd(Sfx::Boom3);
            self.shake = self.shake.max(13.0);
            self.flash = self.flash.max(0.35);
            self.push_wave(at, 3.6, 420.0);
            self.fx.slam();
            self.parts.burst(at, Ramp::Red, 60, 240.0, 0.8);
        }
        if w.t > w.len() {
            if let Some(l) = self.balanza.locks.last() {
                self.tip = Some(("UN CANDADO".into(), l.test.tip(l.need), 6.0));
            }
            self.balanza.rest = 30.0;
            return;
        }
        self.balanza.scene = Some(w);
    }

    /// Dónde cuelga la balanza.
    pub fn scale_at(&self) -> Vec2 {
        let b = self.bounds;
        // que en una pantalla angosta quepan los dos platos
        vec2(
            (b.x * 0.62).min(b.x - 142.0),
            b.y * if b.x < 400.0 { 0.31 } else { 0.35 },
        )
    }

    /// Cierra un candado.
    fn put_lock(&mut self, g: Guard) {
        let ship = self.run.form;
        let w = self.weight(g);
        match g {
            Guard::Shield => self.shield_up = false,
            Guard::Hulls => {
                self.balanza.caged = (self.hull_max - 3).max(0);
                self.hull_max -= self.balanza.caged;
                self.hull = self.hull.min(self.hull_max);
            }
            Guard::Mend => self.pickups.retain(|k| k.kind != Boost::Repair || k.cycle.is_some()),
            Guard::Pulse => {
                self.pulse = 0.0;
                self.pulse_ring = None;
                self.second_wave = false;
            }
            Guard::Orbit => {}
            Guard::Caps => {
                self.boosts = [0.0; TEMPS.len()];
                self.pickups.retain(|k| k.kind == Boost::Repair && k.cycle.is_none());
            }
            Guard::Ship => self.swap_to(Form::Own),
        }
        // que no pida dos veces lo mismo a la vez, y cada vez pide más
        let busy = |t: Test, b: &Balanza| b.locks.iter().any(|l| l.test == t);
        let test = if self.heart().is_some() {
            Test::Free
        } else {
            [g.test(), Test::Graze, Test::Clean, Test::Near]
                .into_iter()
                .find(|t| !busy(*t, &self.balanza))
                .unwrap_or(Test::Clean)
        };
        let k = 1.0 + 0.12 * self.balanza.crowns.min(8) as f32;
        self.balanza.fresh[g as usize] = 0.0;
        self.balanza.locks.push(Lock {
            guard: g,
            test,
            done: 0.0,
            need: test.need(k),
            t: 0.0,
            glow: 0.0,
            ship,
            w,
        });
        self.note(&format!("candado {g:?} prueba {test:?}"));
    }

    /// Se abre: porque pasaste la prueba (`won`) o porque cayó el jefe.
    fn open_lock(&mut self, g: Guard, won: bool) {
        let Some(i) = self.balanza.locks.iter().position(|l| l.guard == g) else {
            return;
        };
        let l = self.balanza.locks.remove(i);
        let p = self.player;
        match g {
            Guard::Shield => {
                self.shield_up = self.run.shield;
                self.shield_t = 0.0;
            }
            Guard::Hulls => {
                let n = std::mem::take(&mut self.balanza.caged);
                self.hull_max = (self.hull_max + n).min(crate::coraza::HULL_TOP);
                self.hull = (self.hull + n).min(self.hull_max);
            }
            Guard::Pulse => self.pulse = self.pulse.max(1.0),
            Guard::Ship if self.run.form == Form::Own => self.swap_to(l.ship),
            _ => {}
        }
        self.balanza.last = Some(g);
        self.balanza.rest = 25.0;
        let name = tr(g.name(l.ship)).to_string();
        if won {
            self.balanza.crowns += 1;
            self.balanza.shine = 2.4;
            self.log(Mark::Crown);
            self.banner(
                "SÍ ERES TAN BUENO",
                format!("CORONA {} · TODO PAGA 10% MÁS", self.balanza.crowns),
                Ramp::Gold,
            );
            self.add_score(4000 * (self.run.lap as u64 + 1), p, true);
            const SAY: [&str; 4] = [
                "ESTÁ BIEN. ERES BUENO.",
                "OTRA VEZ. NO ME GUSTA.",
                "VOY A TENER QUE QUITARTE MÁS.",
                "¿QUIÉN TE ENSEÑÓ A VOLAR ASÍ?",
            ];
            self.run.mind.say(SAY[(self.balanza.crowns as usize - 1) % SAY.len()]);
            self.snd(Sfx::Fusion);
            self.ring_fx(p, 150.0, 0.8, Ramp::Gold);
            self.parts.burst(p, Ramp::Gold, 60, 190.0, 0.9);
            self.flash = self.flash.max(0.2);
        } else {
            self.float_text(p + vec2(0.0, -24.0), "SE ABRE EL CANDADO", Ramp::Steel);
            self.snd(Sfx::Dock);
        }
        self.float_text(p + vec2(0.0, -14.0), settled(format!("+ {name}")), g.ramp());
        self.parts.ring(p, g.ramp(), 30, 110.0, 0.5);
        self.note(&format!(
            "se abre {g:?} {} en {:.0}s",
            if won { "con corona" } else { "por el jefe" },
            l.t
        ));
    }

    /// Cayó el jefe del lugar: devuelve todo.
    pub fn unlock_all(&mut self) {
        let all: Vec<Guard> = self.balanza.locks.iter().map(|l| l.guard).collect();
        if all.is_empty() {
            return;
        }
        for g in all {
            self.open_lock(g, false);
        }
        self.run.mind.say("TOMA. TODAVÍA LO NECESITAS.");
    }

    /// Lo que pagan las coronas.
    pub fn crown_pay(&self) -> f32 {
        1.0 + 0.1 * self.balanza.crowns as f32
    }

    /// Lo que te ha salvado, de más a menos, para la pausa y para el expediente.
    pub fn what_saves(&self) -> Vec<(Guard, u32)> {
        let mut v: Vec<(Guard, u32)> = ALL_GUARDS
            .into_iter()
            .map(|g| (g, self.balanza.saved[g as usize].round() as u32))
            .filter(|x| x.1 > 0)
            .collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        v
    }
}
