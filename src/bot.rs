//! Piloto automático para probar el juego: esquiva, apunta, recoge y elige tarjetas solo.
//! Únicamente funciona en compilaciones de prueba:
//!
//! `PULSO_DEBUG=1 cargo build --release && PULSO_BOT=1 PULSO_FAST=30 ./target/release/pulso_travesia`

use crate::acontecimientos::*;
use crate::flota::{Form, FORMS};
use crate::gfx::*;
use crate::juego::*;
use crate::mejoras::{Bane, Boon, Upgrade};
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const SPEED: f32 = 150.0;
/// Cuadros entre una decisión y la siguiente: imita los reflejos de una persona.
const REFLEX: u32 = 11;

/// De qué tamaño se cree: el mismo en todas las naves, para que se note cuál es más fácil de alcanzar.
const BODY: f32 = 2.0;

/// Memoria del piloto entre decisiones.
#[derive(Default)]
pub struct Pilot {
    frame: u32,
    dir: Vec2,
    zone: u32,
    /// Personalidad de esta partida: qué lado prefiere y dónde se siente cómodo.
    taste: Vec2,
    home: f32,
    /// Órdenes que ya decidió y todavía no llegan a la mano (`PULSO_HUMANO`).
    late: std::collections::VecDeque<Vec2>,
    /// Segundos para la próxima decisión y para avisarle al compañero su carril.
    think: f32,
    tell: f32,
    /// Cuánto va a dejar abierto su agujero negro.
    pit: f32,
    /// Cuándo hizo cuentas por última vez.
    book: f32,
    meter: Meter,
    /// Dónde estaban los blancos la última vez que decidió, y cuándo fue.
    seen: Vec<Vec2>,
    seen_t: f32,
}

/// Segundos de pelea con un jefe tras los que empieza a apuntarle adelantado, y lo rápido que
/// vuelan sus balas.
const LEAD_AFTER: f32 = 75.0;
const SHOT_SPEED: f32 = 340.0;

/// Para comparar naves: lo que pasa en las oleadas y contra los jefes.
#[derive(Default)]
struct Meter {
    /// [oleadas, jefe]: segundos, daño, naves, piezas y golpes.
    sum: [[f32; 8]; 2],
    /// Lo mismo, solo mientras hay un agujero negro abierto.
    pit: [f32; 8],
    last: [f32; 7],
    said: f32,
}

impl Meter {
    fn tick(&mut self, g: &Game, dt: f32) {
        let r = &g.run;
        let now = [
            r.arms.dealt.iter().sum::<f32>() - r.arms.dealt[crate::armas::Tool::Power as usize],
            r.ships as f32,
            r.modules as f32,
            r.weak.hits.iter().sum::<u32>() as f32,
            g.flota.perks as f32,
            r.grazes as f32,
            g.flota.saved as f32,
        ];
        let i = match g.stage {
            Stage::Waves => 0,
            Stage::Boss if !g.staging() => 1,
            _ => 2,
        };
        if let Some(s) = self.sum.get_mut(i) {
            s[0] += dt;
            for k in 0..7 {
                s[k + 1] += (now[k] - self.last[k]).max(0.0);
            }
        }
        if g.pit_open() {
            self.pit[0] += dt;
            for k in 0..7 {
                self.pit[k + 1] += (now[k] - self.last[k]).max(0.0);
            }
        }
        self.last = now;
        self.said += dt;
        if self.said > 300.0 {
            self.said = 0.0;
            self.tell(g);
        }
    }

    fn tell(&self, g: &Game) {
        let f = |s: &[f32; 8]| {
            let t = s[0].max(0.1);
            format!(
                "s={:.0} dano/s={:.1} naves/min={:.1} piezas/min={:.0} golpes/min={:.2} ventaja/min={:.2} roces/min={:.1} paradas/min={:.1}",
                s[0],
                s[1] / t,
                s[2] / t * 60.0,
                s[3] / t * 60.0,
                s[4] / t * 60.0,
                s[5] / t * 60.0,
                s[6] / t * 60.0,
                s[7] / t * 60.0
            )
        };
        println!(
            "VUELO {:?} olas {} | jefe {}",
            g.run.form,
            f(&self.sum[0]),
            f(&self.sum[1]),
        );
        if self.pit[0] > 0.0 {
            println!("ABIERTO {} pozos={} abuso={:.0}", f(&self.pit), g.run.pits, g.run.abuse);
        }
    }
}

/// Con `PULSO_ZONA=nova` (o cualquier otro escenario) cada partida empieza ahí, con un mazo normal.
fn drill() -> Option<Zone> {
    zone_named("PULSO_ZONA")
}

/// Con `PULSO_PRIMERA=eden`, ese es siempre el primer escenario, y al vencerlo se vuelve a empezar.
fn debut() -> Option<Zone> {
    zone_named("PULSO_PRIMERA")
}

/// Con `PULSO_NAVE=3`, el piloto vuela siempre en esa.
fn hangar_order() -> Option<Form> {
    Some(Form::from_id(std::env::var("PULSO_NAVE").ok()?.parse().ok()?))
}

pub fn zone_named(var: &str) -> Option<Zone> {
    zone_called(&std::env::var(var).ok()?)
}

pub fn zone_called(name: &str) -> Option<Zone> {
    match name {
        "nova" => Some(Zone::Nova),
        "hoyo" => Some(Zone::Hole),
        "oxido" => Some(Zone::Rust),
        "coral" => Some(Zone::Coral),
        "estacion" => Some(Zone::Station),
        "cristal" => Some(Zone::Crystal),
        "corona" => Some(Zone::Corona),
        "mar" => Some(Zone::Sea),
        "ciudad" => Some(Zone::City),
        "eden" => Some(Zone::Eden),
        "corazon" => Some(Zone::Heart),
        "inventado" => Some(Zone::Wild),
        _ => None,
    }
}

impl Game {
    fn bot_start(&mut self) {
        // con PULSO_TODO=1 (o la vuelta que sea), la partida de quien ya lo tiene todo
        let all: Option<u32> = std::env::var("PULSO_TODO").ok().and_then(|n| n.parse().ok());
        let usual: Option<u32> = std::env::var("PULSO_USUAL").ok().and_then(|n| n.parse().ok());
        match drill() {
            _ if usual.is_some() => self.debug_usual(usual.unwrap_or(1).max(1) - 1),
            _ if all.is_some() => self.debug_full(drill().unwrap_or(Zone::Heart), all.unwrap_or(1).max(1) - 1),
            Some(z) => self.debug_drill(z),
            None => self.start(),
        }
        if std::env::var("PULSO_MAZO").is_ok() {
            // el mazo de quien ya consiguió todos los cascos
            for u in [
                Upgrade::Hull,
                Upgrade::Hull,
                Upgrade::Shield,
                Upgrade::Orbit,
                Upgrade::Orbit,
                Upgrade::Phoenix,
                Upgrade::Cannon,
                Upgrade::Cannon,
                Upgrade::Cannon,
                Upgrade::Trigger,
                Upgrade::Trigger,
                Upgrade::Power,
                Upgrade::Power,
                Upgrade::Missiles,
                Upgrade::Missiles,
                Upgrade::Clock,
                Upgrade::Pact(Boon::Blood, Bane::Swift),
                Upgrade::Pact(Boon::Blood, Bane::Horde),
            ] {
                self.apply_upgrade(u);
            }
        }
    }

    pub fn bot(&mut self, mem: &mut Pilot) {
        match self.mode {
            Mode::Title if self.sala.is_some() => {
                // entre dos (`PULSO_DUO=ensayo` o `red`): en cuanto se encuentran, listo
                if let Some(s) = self.sala.as_mut().filter(|s| s.t > 1.0) {
                    s.ready = true;
                }
            }
            Mode::Over if self.duo.is_some() => {
                if self.over_t > 2.0 {
                    println!(
                        "FIN DE LOS DOS t={:.0} superados={} zona={:?} tarjetas={} {:?}",
                        self.run.time,
                        self.run.cleared,
                        self.run.zone,
                        self.run.taken.len(),
                        self.duo.as_ref().map(|d| (d.tale, d.theirs)),
                    );
                    self.back_to_sala();
                }
            }
            Mode::Title => {
                mem.taste = vec2(gen_range(-0.2, 0.2), gen_range(-1.0, 1.0));
                mem.home = gen_range(0.14, 0.36);
                self.bot_start();
            }
            Mode::Over => {
                if self.over_t > 1.1 && std::env::var("PULSO_POSA").is_err() {
                    println!(
                        "LEE {:.2} lecturas={} acierta={} engaña={} generacion={} peor={:?} lado={:?}",
                        self.run.mind.reading(),
                        self.run.mind.shown,
                        self.run.mind.hits,
                        self.run.mind.fooled,
                        self.run.lin.generation,
                        self.run.mind.worst(),
                        self.run.mind.lean(),
                    );
                    self.ledger("FIN");
                    println!(
                        "FIN t={:.0} superados={} vuelta={} zona={:?} puntos={} elites={} eventos={} chispas={} tarjetas={} nave={} trampas={}",
                        self.run.time,
                        self.run.cleared,
                        self.run.lap,
                        self.run.zone,
                        self.score,
                        self.run.elites,
                        self.run.events_seen,
                        self.run.sparks,
                        self.run.taken.len(),
                        self.run.ships,
                        self.run.trapped,
                    );
                    mem.taste = vec2(gen_range(-0.2, 0.2), gen_range(-1.0, 1.0));
                    mem.home = gen_range(0.14, 0.36);
                    self.bot_start();
                }
            }
            Mode::Pick if self.pick == PickKind::Route && self.run.visited.is_empty() && debut().is_some() => {
                self.debug_first(debut().unwrap_or(Zone::Rust));
            }
            Mode::Pick
                if matches!(self.pick, PickKind::Gift | PickKind::Wait)
                    || self.pick == PickKind::Route && self.duo_on() =>
            {
                self.pick_any()
            }
            Mode::Pick if self.pick == PickKind::Ship => {
                // (para filmar la elección, elige el guion)
                if self.pick_t > 1.2 && std::env::var("PULSO_HANGAR").is_err() {
                    let mine: Vec<Form> = FORMS.into_iter().filter(|f| self.has_form(*f)).collect();
                    let any = || mine[gen_range(0, mine.len())];
                    let f =
                        hangar_order().unwrap_or_else(|| if gen_range(0, 2) == 0 { self.best_form() } else { any() });
                    self.hangar_show(f as usize);
                    self.hangar_take();
                }
            }
            Mode::Pick => {
                if self.pick_t > 0.5 {
                    let n = self.card_rects().len().max(1);
                    if self.pick == PickKind::Upgrade && self.run.sparks > self.run.reroll + 120 && gen_range(0, 4) == 0
                    {
                        self.reroll();
                    } else if self.pick == PickKind::Upgrade && self.run.sparks > self.run.extra + 300 {
                        self.buy_extra();
                        self.choose(gen_range(0, n));
                    } else {
                        self.choose(gen_range(0, n));
                    }
                }
            }
            Mode::Play if self.alive && self.nest.zoom.is_none() => {
                mem.meter.tick(self, self.real.clamp(0.001, 0.05));
                let gone = self.run.dark == crate::eclipse::Dark::Taken;
                let order = hangar_order().filter(|f| *f != self.run.form && self.run.time > 0.5);
                if let Some(f) = order.filter(|f| *f != Form::Eclipse || !gone) {
                    self.grant_form(f);
                    self.swap_to(f);
                }
                if mem.zone != self.run.cleared {
                    mem.zone = self.run.cleared;
                    println!(
                        "PASA {} t={:.0} casco={}/{} chispas={} elites={} tarjetas={:?}",
                        self.run.cleared,
                        self.run.time,
                        self.hull,
                        self.hull_max,
                        self.run.sparks,
                        self.run.elites,
                        self.run.taken,
                    );
                    self.ledger("ESCENARIO");
                    mem.book = self.run.time;
                    let y = std::mem::take(&mut self.run.tally);
                    let big = crate::expediente::SHELL as u32;
                    let mut k: Vec<f32> = y.kills.iter().filter(|k| k.1 >= big).map(|k| k.0).collect();
                    k.sort_by(f32::total_cmp);
                    let whole = y.kills.iter().filter(|k| k.1 >= big && k.2 * 2 > k.1).count();
                    println!(
                        "CUENTA {} cascos={} escudos={} perforantes={} cacerias={}/{} balas={}/{} robos={} coraza={:.2} alerta={:.1} fantasma={:.0} espejo={:.0} lento={:.0} naves={} mediana={:.2} p80={:.2} enteras={} fuerza={:.1} aguante={:.1}",
                        self.run.cleared,
                        y.heals,
                        y.shields,
                        y.sharp,
                        y.caught,
                        y.hunts,
                        y.gold,
                        y.shots,
                        y.robbed,
                        self.armor(),
                        self.run.alert,
                        y.ghost,
                        y.mirror,
                        y.slow,
                        k.len(),
                        k.get(k.len() / 2).copied().unwrap_or(0.0),
                        k.get(k.len() * 4 / 5).copied().unwrap_or(0.0),
                        whole,
                        self.run.power(),
                        self.run.toughness(),
                    );
                    println!(
                        "EXPEDIENTE {} cerradas={} enviados={} ciegas={} sabe={:.2?} lleno={:.2?} {:?}",
                        self.run.cleared,
                        self.run.file.done.len(),
                        self.run.file.sent,
                        self.run.file.blind,
                        self.run.known(),
                        self.run.file.fill,
                        self.run.file.done,
                    );
                }
                if debut().is_some() && self.run.cleared > 0 {
                    self.start();
                    return;
                }
                if self.run.tally.secs > 60.0 && self.run.time - mem.book > 60.0 {
                    mem.book = self.run.time;
                    self.ledger("MINUTO");
                }
                if std::env::var("PULSO_CORA").is_ok() && self.run.zone == Zone::Heart {
                    // solo la pelea con el Corazón, una y otra vez
                    if self.stage == Stage::Waves && self.stage_t > 20.0 {
                        self.debug_skip();
                    }
                    if self.stage == Stage::Clear {
                        println!("CORA GANA t={:.0} casco={}/{}", self.run.time, self.hull, self.hull_max);
                        self.bot_start();
                        return;
                    }
                }
                if drill().is_some() && self.run.cleared > 3 && std::env::var("PULSO_TODO").is_err() {
                    println!(
                        "PASO EL ENSAYO t={:.0} casco={}/{}",
                        self.run.time, self.hull, self.hull_max
                    );
                    self.bot_start();
                    return;
                }
                if self.run.lap > 0 && std::env::var("PULSO_LAP1").is_ok() {
                    println!("VUELTA COMPLETA t={:.0} casco={}", self.run.time, self.hull);
                    self.start();
                    return;
                }
                // un piloto con mejores reflejos, para medir a quien ya domina el juego
                // (PULSO_FINO=6: decide cada 6 cuadros y no se equivoca de dirección)
                let fine: Option<u32> = std::env::var("PULSO_FINO").ok().and_then(|n| n.parse().ok());
                // PULSO_HUMANO=11: lo que decide llega a la mano 11 cuadros después
                let lag: Option<usize> = std::env::var("PULSO_HUMANO").ok().and_then(|n| n.parse().ok());
                self.take_helm(mem, 1.0 / 60.0, fine.unwrap_or(REFLEX), fine.is_some(), lag);
            }
            Mode::Play if self.duo_fallen() => self.drift_home(),
            _ => {}
        }
    }

    /// Cuentas de lo que te protege, para medir qué te vuelve invencible.
    fn ledger(&self, what: &str) {
        let y = &self.run.tally;
        let s = y.secs.max(1.0);
        let pct = |x: f32| x / s * 100.0;
        println!(
            "LIBRO {what} candados={:.2} coronas={} pesadas={} calma={:.0} t={:.0} vuelta={} {:?} puntos={} casco={}/{} tarjetas={} chispas={} segundos={:.0} golpes={} escudos={} cascosperdidos={} curas={} pulsos={} capsulas={} deseos={} respiro={:.0}% escudo={:.0}% pulso={:.0}% definitiva={:.0}% fantasma={:.0}% espejo={:.0}% lento={:.0}% seguro={:.0}% roces={} alerta={:.1} perfora={:.2} balas={} fuerza={:.1} aguante={:.1}",
            y.locked / s,
            self.balanza.crowns,
            self.balanza.times,
            self.balanza.calm,
            self.run.time,
            self.run.lap + 1,
            self.run.zone,
            self.score,
            self.hull,
            self.hull_max,
            self.run.taken.len(),
            self.run.sparks,
            y.secs,
            self.run.weak.hits.iter().sum::<u32>(),
            y.shields,
            y.lost,
            y.heals,
            y.waves,
            y.caps,
            y.wishes,
            pct(y.safe[0]),
            pct(y.safe[1]),
            pct(y.safe[2]),
            pct(y.safe[3]),
            pct(y.ghost),
            pct(y.mirror),
            pct(y.slow),
            pct(y.sure),
            self.run.grazes,
            self.run.alert,
            self.piercing(),
            y.shots,
            self.run.power(),
            self.run.toughness(),
        );
    }

    /// Un cuadro a los mandos: esquiva, apunta y decide cuándo gastar el Pulso y la definitiva.
    fn take_helm(&mut self, mem: &mut Pilot, dt: f32, reflex: u32, sharp: bool, lag: Option<usize>) {
        let step = SPEED * dt;
        if mem.home <= 0.0 {
            // cada piloto tiene su lugar y su lado
            mem.taste = vec2(gen_range(-0.2, 0.2), gen_range(-1.0, 1.0));
            mem.home = gen_range(0.16, 0.30);
        }
        mem.frame += 1;
        mem.think -= dt;
        self.help_mate(mem, dt);
        if let Some(n) = lag {
            mem.late.push_back(mem.dir);
            let d = if mem.late.len() > n {
                mem.late.pop_front().unwrap_or_default()
            } else {
                Vec2::ZERO
            };
            self.orden.arrastre += d * step;
            if mem.frame % 5 != 0 {
                return;
            }
        } else if mem.think > 0.0 {
            self.orden.arrastre += mem.dir * step;
            return;
        }
        mem.think = (reflex as f32 - 0.5) / 60.0;
        let mut best = (f32::MAX, Vec2::ZERO);
        // lo que se hace entre dos va primero
        let both = self.duo_goal(mem.home);
        let mut goal = both.unwrap_or_else(|| self.bot_goal(mem.home));
        // Perseguir un blanco que sube y baja es dispararle a donde estuvo. Si la pelea se alarga,
        // hace lo que haría cualquiera: apuntar a donde va a estar cuando lleguen las balas.
        let now = self.missile_targets();
        if self.stage == Stage::Boss && self.stage_t > LEAD_AFTER && both.is_none() {
            let me = self.player;
            let aimed = now
                .iter()
                .filter(|q| q.x > me.x + 20.0 && (q.y - goal.y).abs() < 0.5)
                .min_by(|a, c| a.x.total_cmp(&c.x));
            if let Some(q) = aimed {
                let was = mem
                    .seen
                    .iter()
                    .min_by(|a, c| a.distance_squared(*q).total_cmp(&c.distance_squared(*q)))
                    .filter(|o| o.distance(*q) < 10.0);
                let dt = self.run.time - mem.seen_t;
                if let (Some(o), true) = (was, dt > 1e-3 && dt < 0.5) {
                    let fly = (q.x - me.x).max(0.0) / SHOT_SPEED;
                    let b = self.bounds;
                    goal.y = (goal.y + (q.y - o.y) / dt * fly).clamp(8.0, b.y - 8.0);
                }
            }
        }
        mem.seen = now;
        mem.seen_t = self.run.time;
        // si la pelea se alarga, deja de esconderse en la esquina
        let brave = if self.stage == Stage::Boss {
            1.0 + (self.stage_t / 25.0).min(4.0)
        } else {
            1.0
        };
        let brave = match (both, self.duo.as_ref().is_some_and(|d| d.pod.is_some())) {
            // sacar al otro va antes que cualquier otra cosa
            (_, true) => 9.0,
            (Some(_), _) => brave.max(3.6),
            _ => brave,
        };
        for k in 0..17 {
            let d = if k == 16 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0)
            };
            let mut cost = 0.0;
            for t in [0.05f32, 0.14, 0.26, 0.42] {
                let p = self.bot_clamp(self.player + d * SPEED * t.min(0.26));
                cost += self.danger(p, t) * (1.2 - t);
            }
            let risk = cost;
            let p = self.bot_clamp(self.player + d * SPEED * 0.14);
            cost += p.distance(goal) * 0.012 * brave * self.cam.zoom;
            // cuando hay peligro, cada quien huye hacia su lado de siempre
            cost -= d.dot(mem.taste) * (risk * 0.35).min(0.8);
            if cost < best.0 {
                best = (cost, d);
            }
        }
        if DEBUG && std::env::var("PULSO_PIENSA").is_ok() && gen_range(0, 6) == 0 {
            let up = self.bot_clamp(self.player + dir_or(goal - self.player, Vec2::ZERO) * SPEED * 0.14);
            println!(
                "PIENSA t={:.1} yo={:.0} meta={goal:.0} entre={} aqui={:.1} alla={:.1} sale={:.1?} {:?} balas={} naves={:?}",
                self.time,
                self.player,
                both.is_some(),
                self.danger(self.player, 0.14),
                self.danger(up, 0.14),
                best.0,
                best.1,
                self.ebullets.len(),
                self.foes.iter().map(|f| (f.ship.pos.round(), f.lock, f.ship.reach.round())).collect::<Vec<_>>()
            );
        }
        // y a veces la mano no va a donde uno quiere
        mem.dir = if !sharp && gen_range(0, 8) == 0 {
            rot(best.1, gen_range(-1.2, 1.2))
        } else {
            best.1
        };
        if lag.is_none() {
            self.orden.arrastre += mem.dir * step;
        }
        // el pulso, solo cuando la cosa se pone fea
        // la definitiva: contra un jefe, o cuando hay bastante a quién darle
        self.bot_powers();
        if self.pit_open() {
            // unos lo cierran pronto y a otros se les olvida
            mem.pit -= if lag.is_some() { 5.0 } else { reflex as f32 } / 60.0;
            if mem.pit <= 0.0 {
                self.orden.pulso = true;
            }
            return;
        }
        mem.pit = gen_range(4.0, 13.0);
        let call = self.heart().is_some_and(|h| h.wants_pulse(self.player, self.bounds));
        // el último latido, entre dos: en cuanto el otro suelta el suyo, o cuando se anime
        let call = call && (!self.last_together() || self.beat_window().is_some() || gen_range(0, 90) == 0);
        // (entre dos, el Pulso es para el otro: de eso se encarga `help_mate`)
        // (con PULSO_PULSEA lo suelta en cuanto lo tiene)
        let eager = DEBUG && std::env::var("PULSO_PULSEA").is_ok() && !self.missile_targets().is_empty();
        let ugly = eager || best.0 > 6.0 || self.hull == 1 && best.0 > 3.0;
        if self.pulse >= 1.0 && self.pulse_stays() && (call || ugly) {
            self.orden.pulso = true;
        }
    }

    /// Se pone el poder que hace falta, o el más descansado, y lo suelta cuando vale la pena.
    fn bot_powers(&mut self) {
        // con PULSO_TERCO siempre usa el mismo, como quien no lee los letreros
        let stubborn = DEBUG && std::env::var("PULSO_TERCO").is_ok();
        if self.power.is_none() && self.run.powers.len() > 1 && !stubborn && gen_range(0, 12) == 0 {
            let want = self.wanted().filter(|u| self.run.owned(*u).is_some());
            let fresh = self
                .run
                .powers
                .iter()
                .min_by(|a, c| a.worn.total_cmp(&c.worn))
                .map(|o| o.ult);
            if let Some(u) = want.or(fresh) {
                self.put_on(u);
            }
        }
        if !self.ult_ready() || DEBUG && std::env::var("PULSO_CINE").is_ok() {
            return;
        }
        let boss = self.stage == Stage::Boss && self.stage_t > 6.0;
        // ya casi llega el jefe: se lo guarda
        let soon = self.stage == Stage::Waves && waves_len(self.run.zone) - self.stage_t < 22.0;
        self.orden.ulti = boss || !soon && self.missile_targets().len() >= 6;
    }

    /// Lo que un buen compañero hace por el otro: avisarle su carril y mandarle el Pulso a tiempo.
    fn help_mate(&mut self, mem: &mut Pilot, dt: f32) {
        use crate::cruces::Running;
        use crate::juntos::flag;
        let Some(d) = self.duo.as_ref().filter(|d| d.on) else {
            return;
        };
        if let Some(Running::Volley(v)) = &d.dare {
            if !v.warning() || v.sent.is_some() {
                // a cada quien le toma un rato encontrar el carril
                mem.tell = gen_range(0.7, 1.7);
            } else {
                mem.tell -= dt;
                if mem.tell <= 0.0 {
                    let k = v.his();
                    self.duo_tell(k);
                }
            }
            return;
        }
        let m = &d.mate;
        let wants = m.need > 0.5 || m.has(flag::CALL) || m.hull <= 1 && m.need > 0.3 || m.boss < 0.2 && m.need > 0.2;
        if self.pulse >= 1.0 && !self.pulse_stays() && wants && gen_range(0.0, 1.0) < dt * 4.0 {
            self.orden.pulso = true;
        }
    }

    /// El compañero automático del ensayo. `reflex` son los cuadros que tarda en decidir.
    pub fn fly(&mut self, mem: &mut Pilot, reflex: u32) {
        let dt = self.real.clamp(0.001, 0.05);
        match self.mode {
            Mode::Pick => self.pick_any(),
            Mode::Play if self.duo_fallen() => self.drift_home(),
            Mode::Play if self.alive && self.nest.zoom.is_none() => self.take_helm(mem, dt, reflex, false, None),
            _ => {}
        }
    }

    /// Elige lo que sea, sin apurarse.
    fn pick_any(&mut self) {
        if self.pick == PickKind::Ship && self.pick_t > 1.4 {
            self.hangar_take();
        }
        let n = self.card_rects().len();
        let mine = self.pick != PickKind::Route || self.duo.as_ref().is_none_or(|d| d.my_turn());
        if n > 0 && mine && self.pick_t > 1.1 {
            self.choose(gen_range(0, n));
        }
    }

    /// Cayó: empuja su cápsula hacia la nave del otro.
    fn drift_home(&mut self) {
        let to = self
            .duo
            .as_ref()
            .and_then(|d| Some(d.at - d.mate.pod?.0))
            .unwrap_or(Vec2::ZERO);
        // (con el arrastre: las teclas vuelven a cero en cada cuadro)
        if to.length() > 0.05 {
            self.orden.arrastre += to.normalize() * SPEED / 60.0;
        }
    }

    fn bot_clamp(&self, p: Vec2) -> Vec2 {
        p.clamp(vec2(10.0, 16.0), self.bounds - vec2(10.0, 8.0))
    }

    /// A dónde quiere ir: botín cercano o la altura del enemigo más próximo.
    fn bot_goal(&self, home: f32) -> Vec2 {
        let p = self.player;
        let b = self.bounds;
        if let Some(q) = self.debt_goal() {
            // allá hay que pararse sobre las fallas
            return q;
        }
        if let Some(z) = self.prism() {
            if let Some(q) = z.refuge(p) {
                return q;
            }
        }
        if let Some(q) = self.last_boss().and_then(|u| u.refuge(p, b)) {
            return q;
        }
        if let Some(q) = self.echo_at().filter(|q| q.y > 4.0) {
            return q;
        }
        if let Some(crate::titanes::Titan::Gea(g)) = self.titan.as_deref() {
            if let Some(q) = g.prize() {
                return q;
            }
        }
        if let Some(q) = self.meet_goal().filter(|_| std::env::var("PULSO_SOLO").is_err()) {
            // ahí anda otra versión suya: va por ella
            return self.bot_clamp(q);
        }
        if self.rift.is(crate::grieta::World::Night) {
            if let Some(q) = self.rift.night.prize(p) {
                return q;
            }
        }
        if self.rift.is(crate::grieta::World::Grid) {
            if let Some(q) = self.rift.grid.orbit(p) {
                return self.bot_clamp(q);
            }
        }
        // la que muerde se acerca; las demás esperan en su lugar
        let post = |q: Vec2| {
            match self.run.form {
                Form::Dino => vec2((q.x - 92.0).clamp(b.x * 0.08, b.x * 0.68), q.y),
                // los dardos regresan: que alcancen a llegar
                Form::Paper => vec2((q.x - 250.0).max(b.x * home), q.y),
                _ => vec2(b.x * home, q.y),
            }
        };
        if let Some(f) = self.colossus().filter(|_| self.nest.breach <= 0.0) {
            // primero el coloso: lo demás espera
            return post(f.ship.pos);
        }
        if let Some(f) = self.thief() {
            return post(f.ship.pos);
        }
        if let Some(c) = self.cards.first() {
            return c.pos;
        }
        if let Some((q, a)) = self.fallen_at().filter(|_| std::env::var("PULSO_COBARDE").is_err()) {
            // ahí está la oscura: junto a ella, del lado de afuera
            return q + Vec2::from_angle(a) * 28.0;
        }
        if self.in_hole() {
            // ni muy adentro ni muy afuera
            let d = p - self.nova.core;
            let a = d.y.atan2(d.x) + 0.35;
            return self.nova.core + Vec2::from_angle(a) * b.y * (0.20 + 0.4 * home);
        }
        if self.nova.round() {
            // en círculos, por delante de los haces
            let d = p - self.nova.core;
            let a = d.y.atan2(d.x) + if self.nova.sweep < 0.0 { -0.45 } else { 0.45 };
            return self.nova.core + Vec2::from_angle(a) * b.y * (0.24 + 0.5 * home);
        }
        if self.in_nova() {
            // por el hueco de la onda que viene
            let n = &self.nova;
            if let Some(f) = n.fronts.iter().find(|f| !f.past) {
                let g = n.core + Vec2::from_angle(f.gaps[0].0) * f.r;
                return vec2(b.x * home, g.y);
            }
        }
        if let Some(g) = &self.x.portal {
            return g.pos;
        }
        if let Some(s) = self.x.shop.as_ref().filter(|s| s.open()) {
            for (i, it) in s.items.iter().enumerate() {
                if !it.sold && it.price <= self.run.sparks {
                    return s.item_pos(i, b);
                }
            }
        }
        if let Some(k) = self
            .pickups
            .iter()
            .filter(|k| k.pos.x < b.x * 0.75)
            .min_by(|a, c| a.pos.distance(p).total_cmp(&c.pos.distance(p)))
        {
            return k.pos;
        }
        let mut v = self.missile_targets();
        v.retain(|q| q.x > p.x + 20.0 && q.x < b.x);
        let y = v
            .iter()
            .min_by(|a, c| (a.y - p.y).abs().total_cmp(&(c.y - p.y).abs()))
            .map(|q| q.y)
            .unwrap_or(b.y * 0.5);
        if self.run.form == Form::Dino {
            let near = v
                .iter()
                .min_by(|a, c| a.distance_squared(p).total_cmp(&c.distance_squared(p)));
            if let Some(q) = near {
                return post(*q);
            }
        }
        vec2(b.x * home, y)
    }

    /// Riesgo de estar en `p` dentro de `t` segundos.
    fn danger(&self, p: Vec2, t: f32) -> f32 {
        let near = |d: f32, r: f32| {
            // r: distancia de choque
            if d < r + 2.0 {
                8.0
            } else {
                (1.0 - (d - r) / 16.0).max(0.0).powi(2) * 2.0
            }
        };
        let mut c = 0.0;
        for e in &self.ebullets {
            c += near((e.pos + e.vel * t).distance(p), BODY + 2.0);
        }
        for f in &self.foes {
            let d = f.ship.pos.distance(p);
            c += near(d, f.ship.reach * 0.9 + 2.0) * 1.5;
        }
        for m in &self.meteors {
            c += near(
                (m.pos + m.vel * t).distance(p),
                crate::eventos::METEOR_R[m.level as usize] + 3.0,
            ) * 1.5;
        }
        for bl in &self.blocks {
            let mut r = bl.rect;
            r.x += bl.vel.x * t;
            if bl.press.is_some() {
                // la zona completa de la prensa es peligrosa si está por caer
                r.x -= 3.0;
                r.w += 6.0;
            }
            let q = p.clamp(r.point(), r.point() + r.size());
            c += near(q.distance(p), 5.0) * 1.5;
        }
        for bm in &self.beams {
            c += near(seg_dist(p, bm.a, bm.b), bm.width * 0.5 + 3.0);
        }
        for &(y, h) in &self.lanes {
            c += near((p.y - y).abs(), h * 0.5 + 3.0);
        }
        for k in &self.x.tanks {
            // un tanque con la mecha encendida
            let d = k.pos.distance(p);
            if d < crate::trampas::TANK_R {
                c += if k.fuse >= 0.0 { 9.0 } else { 0.5 } * (1.0 - d / crate::trampas::TANK_R);
            }
        }
        for s in &self.strikes {
            c += near((p.x - s.x).abs(), 7.0);
        }
        if let Some(boss) = &self.boss {
            let mut v = Vec::new();
            boss.bodies(&mut v);
            for (q, r) in v {
                c += near(q.distance(p), r + 3.0) * 1.5;
            }
        }
        for s in &self.shards {
            c += near(s.pos.distance(p), 8.0);
        }
        for s in &self.spores {
            c += near(s.pos.distance(p), 16.0);
        }
        for j in &self.jellies {
            c += near(j.pos.distance(p), 9.0);
        }
        for g in &self.globs {
            c += near(g.pos.distance(p), 6.0);
        }
        for pr in self.pairs.iter() {
            c += near(seg_dist(p, pr.a, pr.b), 4.0);
        }
        for h in &self.holes {
            c += near(h.pos.distance(p), 26.0);
        }
        for r in self.run.mind.reads.iter().filter(|r| r.t > 0.25) {
            c += near(r.pos.distance(p), crate::mente::READ_R + 1.0);
        }
        // con PULSO_TORPE se deja robar (para grabar)
        let dodge = !(DEBUG && std::env::var("PULSO_TORPE").is_ok());
        for (a, z) in self.claw_lines().into_iter().filter(|_| dodge) {
            c += near(seg_dist(p, a, z), 10.0);
        }
        for h in &self.hazards {
            c += near(seg_dist(p, h.a, h.b), h.r + 3.0);
        }
        if let Some(z) = self.prism() {
            c += if z.risky(p) { 14.0 } else { 0.0 };
        }
        if let Some(u) = self.last_boss() {
            c += u.risk(p, t, self.bounds);
        }
        let gap = self.rift_gap(p, t).min(self.titan_gap(p, t)).min(self.debt_gap(p));
        if gap < 60.0 {
            c += near(gap, BODY + 1.0) * 1.5;
        }
        c += self.nova_risk(p, t) + self.hole_risk(p, t);
        let x = &self.x;
        for m in &x.mines {
            c += near(m.pos.distance(p), 26.0);
        }
        for f in &x.fish {
            c += near((f.pos + f.vel * t).distance(p), 5.0);
        }
        for k in &x.comets {
            let d = dir_or(k.vel, Vec2::NEG_X);
            c += near(seg_dist(p, k.pos, k.pos + d * 600.0), 15.0);
        }
        for s in &x.suns {
            c += near(s.pos.distance(p), s.radius() + 4.0);
        }
        for a in &x.plasma {
            let pts = a.points(self.bounds, a.t < PLASMA_WARN);
            for w in pts.windows(2) {
                c += near(seg_dist(p, w[0], w[1]), 4.0) * 0.4;
            }
        }
        for k in &x.corals {
            if let Some(r) = &k.root {
                r.walk(k.base, k.ang, 0, &mut |a, b, _, _| {
                    c += near(seg_dist(p, a, b), 4.0) * 0.5
                });
            }
        }
        if let Some(r) = &x.twin {
            c += near(r.pos.distance(p), 10.0);
        }
        if let Some(h) = self.heart() {
            c += h.risk(p, t);
        }
        // no pegarse a los bordes
        c + near(p.y - 14.0, 0.0) * 0.1 + near(self.bounds.y - 6.0 - p.y, 0.0) * 0.1
    }

    /// Pasa por los eventos uno por uno, para no depender del azar en las pruebas.
    pub fn debug_event(&mut self, i: usize) {
        const ALL: [Ev; 14] = [
            Ev::Train,
            Ev::Comets,
            Ev::Shoal,
            Ev::Bloom,
            Ev::Assembly,
            Ev::Press,
            Ev::Reflection,
            Ev::Curtain,
            Ev::Plasma,
            Ev::Suns,
            Ev::Crossfire,
            Ev::Sos,
            Ev::Merchant,
            Ev::Dice,
        ];
        self.start_event(ALL[i % ALL.len()]);
    }

    /// Como si ya hubieras cruzado toda la vuelta: cinco escenarios, varias tarjetas y linaje.
    pub fn debug_lap(&mut self) {
        use crate::mejoras::*;
        crate::mundo::invent(&self.run.mind);
        self.run.visited = vec![Zone::Rust, Zone::Wild, Zone::Station, Zone::Crystal, Zone::Corona];
        for _ in 0..4 {
            self.run.lin.breed(24);
        }
        for _ in 0..9 {
            if let Some(u) = offer(&self.run.taken, 1, 0.5).first() {
                self.apply_upgrade(*u);
            }
        }
        self.apply_upgrade(Upgrade::Regression);
        self.copies.resize(self.copies_wanted(), self.player);
        self.debug_zone(Zone::Heart);
    }

    /// Salta a un jefe forjado nuevo.
    pub fn debug_forge(&mut self) {
        use crate::forja::BossKind;
        self.run.boss = crate::forja::encore(is_key_down(KeyCode::LeftShift));
        debug_assert!(matches!(self.run.boss.kind, BossKind::Forged(_)));
        self.foes.clear();
        self.boss = None;
        self.titan = None;
        self.debug_skip();
    }

    pub fn debug_portal(&mut self) {
        self.x.portal = Some(Gate {
            pos: self.player,
            t: 0.0,
        });
    }

    /// Deja listas todas las fusiones y suelta una tarjeta.
    pub fn debug_fusion(&mut self) {
        use crate::mejoras::ALL_UPGRADES;
        for (a, b) in ALL_UPGRADES.iter().filter_map(|u| u.recipe()) {
            self.apply_upgrade(a);
            self.apply_upgrade(b);
        }
        self.drop_card(self.player + vec2(30.0, 0.0));
    }

    pub fn debug_formation(&mut self, i: usize) {
        use crate::naves::Class;
        const F: [Formation; 8] = [
            Formation::Guard(Class::Lancer),
            Formation::Guard(Class::Bomber),
            Formation::Guard(Class::Nest),
            Formation::Guard(Class::Fortress),
            Formation::Sappers,
            Formation::Medics,
            Formation::Serpent,
            Formation::Hydra,
        ];
        if let Some(f) = F.get(i) {
            self.spawn_formation(*f, false);
        }
    }
}
