//! Tanto casco: lo que hace el Corazón cuando ya casi nada te baja.
//!
//! No quita ninguna ventaja. Mide qué tan acorazado vas (`armor`: cascos de sobra, escudo,
//! órbitas, Fénix) y contesta con dos cosas pensadas para eso, y solo para eso. Quien va con lo
//! justo no las ve nunca.
//!
//! * **Balas perforantes**, doradas y en punta. Rompen el escudo y además pegan; si vas con más
//!   de cuatro cascos, se llevan dos. Las órbitas las desvían en vez de deshacerlas. Las trae
//!   una parte de las naves, y los jefes las cargan por tandas: antes brillan en dorado.
//! * **Ladrones de cascos.** Apuntan, lanzan una garra con cadena y, si te agarran, te arrancan
//!   un casco y huyen con él a la vista. Si los tumbas antes de que salgan, el casco vuelve.
//!
//! * **Cacería.** Si vas acorazado y te rompen el escudo, van todos por ti durante diez segundos:
//!   disparan a la vez los que ya están y entran tres tandas más. Si nadie te da, el escudo vuelve
//!   en el acto.
//!
//! Y para quien no se deja tocar, la **alerta**: cinco ojos junto a tus chispas. Se van abriendo
//! mientras nadie te da y se cierran con cada golpe. Con más ojos abiertos hay más naves, más
//! rápidas, que se adelantan a tu vuelo y que al morir sueltan un último disparo; también hay
//! más chispas y más puntos. Con los cinco abiertos, también hay cacería.

use crate::dibujo::{dashed, disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::grieta::Phase;
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::mejoras::Boost;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::PI;

/// Tope de cascos. Pasado de ahí, lo que daría uno más repara o da otra cosa.
pub const HULL_TOP: i32 = 6;
/// Cascos desde los que vale la pena robarte uno.
const RICH: i32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grab {
    Come,
    Aim,
    Fly,
    Reel,
    Flee,
}

/// Un robo en curso.
pub struct Raid {
    pub phase: Grab,
    pub t: f32,
    tries: u8,
    pub claw: Vec2,
    dir: Vec2,
    pub loot: bool,
    /// Para que no ronde siempre a la misma altura.
    sway: f32,
    /// Cuántas garras lanza a la vez: el primero, una; los que siguen, tres en abanico.
    hands: u8,
    /// Cuál de ellas te agarró.
    hand: usize,
}

#[derive(Default)]
pub struct Coraza {
    pub raid: Option<Raid>,
    /// Segundos para el próximo ladrón, y cuántos van en este escenario y en la partida.
    next: f32,
    count: u8,
    total: u32,
    /// Mientras sea positivo, lo que dispara el jefe perfora.
    pub drill: f32,
    load: f32,
    /// El golpe que viene es de una bala perforante.
    pub sharp: bool,
    told: [bool; 3],
    /// Destello de los ojos de la alerta: positivo al abrirse uno, negativo al cerrarse.
    pub eye: f32,
    /// La cacería: segundos que le quedan, para la andanada, para la próxima tanda y cuántas van.
    pub hunt: f32,
    salvo: f32,
    pack: f32,
    packs: u8,
    hunts: usize,
    /// Descanso entre una cacería y la siguiente.
    pub truce: f32,
}

/// Alcance de la garra, su velocidad y cuánto avisa.
const REACH: f32 = 340.0;
const THROW: f32 = 390.0;
const WARN: f32 = 1.05;
const LOCK: f32 = 0.30;
/// Cuánto se abre el abanico cuando son tres garras.
const FAN: f32 = 0.2;
/// Cuánto dura una cacería, cuántas tandas entran y cada cuánto.
pub const HUNT: f32 = 10.0;
const PACKS: u8 = 3;
const PACK: f32 = 2.7;

/// La nave del ladrón: dos tenazas al frente, motores atrás y un saco para llevarse el botín.
pub fn robber(tier: f32) -> Module {
    let mut root = Module::new(Part::Core, 6.0);
    root.hp = 28.0 + 5.0 * tier;
    root.max_hp = root.hp;
    for s in [-1.0f32, 1.0] {
        let mut arm = Module::new(Part::Armor, 4.5);
        arm.mount = 0.62 * s;
        arm.dist = 12.0;
        let mut tip = Module::new(Part::Spike, 4.5);
        tip.mount = -0.55 * s;
        tip.dist = 9.0;
        arm.children.push(tip);
        root.children.push(arm);
        let mut jet = Module::new(Part::Thruster, 4.5);
        jet.mount = 2.35 * s;
        jet.dist = 11.0;
        root.children.push(jet);
    }
    let mut bag = Module::new(Part::Armor, 6.0);
    bag.mount = PI;
    bag.dist = 13.0;
    root.children.push(bag);
    root.settle(0, &mut 0, 0.0);
    root
}

impl Raid {
    /// Dónde va cada garra. Al volver, solo la que agarró algo trae cadena.
    fn claws(&self, s: Vec2) -> Vec<Vec2> {
        let d = self.claw - s;
        (0..self.hands as i32)
            .map(|k| s + rot(d, (k - (self.hands as i32 - 1) / 2) as f32 * FAN))
            .collect()
    }
}

impl Game {
    /// Qué tan acorazado vas (0..1): cascos de sobra y todo lo que para un golpe por ti.
    pub fn armor(&self) -> f32 {
        let r = &self.run;
        let spare = (self.hull - 3).max(0) as f32;
        let k =
            0.17 * spare + 0.20 * r.shield as u8 as f32 + 0.07 * r.orbit.min(3) as f32 + 0.10 * r.phoenix as u8 as f32;
        k.clamp(0.0, 1.0)
    }

    /// Cuánto se nota la respuesta del Corazón a tu coraza (0..1). En los primeros escenarios,
    /// nada: apenas estás juntando con qué defenderte.
    pub fn piercing(&self) -> f32 {
        let far = if self.run.lap > 0 {
            1.0
        } else {
            ((self.run.visited.len() as f32 - 1.6) / 2.6).clamp(0.0, 1.0)
        };
        ((self.armor() - 0.28) / 0.6).clamp(0.0, 1.0) * far
    }

    /// ¿Esta nave nueva trae perforantes?
    pub fn deal_drill(&self) -> bool {
        let p = self.piercing();
        p > 0.02 && gen_range(0.0, 1.0) < 0.07 + 0.33 * p
    }

    /// Conviene soltar una reparación: siempre si vas herido; con cascos de sobra, a veces.
    pub fn wounded(&self) -> bool {
        !self.barred(crate::balanza::Guard::Mend)
            && self.hull < self.hull_max
            && (self.hull <= 3 || gen_range(0, 3) == 0)
    }

    /// Un casco más y todo reparado; en el tope, solo repara. Dice si subió.
    pub fn raise_hull(&mut self) -> bool {
        let up = self.hull_cap() < HULL_TOP;
        if up && self.barred(crate::balanza::Guard::Hulls) {
            self.balanza.caged += 1;
        } else if up {
            self.hull_max += 1;
        }
        self.hull = self.hull_max;
        up
    }

    /// Marca la última bala que se disparó como perforante (la primera vez, se explica).
    pub fn sharpen(&mut self) {
        if let Some(e) = self.ebullets.last_mut() {
            if matches!(e.kind, ShotKind::Dot | ShotKind::Orb | ShotKind::Needle) {
                e.drill = true;
                self.run.tally.gold += 1;
                self.explain_drill();
            }
        }
    }

    fn explain_drill(&mut self) {
        if self.coraza.told[0] {
            return;
        }
        self.coraza.told[0] = true;
        self.run.mind.say("TANTO CASCO. VOY A USAR OTRAS BALAS.");
        self.tip = Some((
            "BALAS PERFORANTES".into(),
            "LAS DORADAS ROMPEN EL ESCUDO Y PEGAN IGUAL".into(),
            7.0,
        ));
    }

    pub fn update_coraza(&mut self, dt: f32) {
        self.update_alert(dt);
        self.load_drills(dt);
        self.update_raid(dt);
        self.update_hunt(dt);
    }

    // ───────────────────────── la cacería ─────────────────────────

    /// Cuánto se apuran todos mientras dura.
    pub fn frenzy(&self) -> f32 {
        if self.coraza.hunt > 0.0 {
            1.0
        } else {
            0.0
        }
    }

    /// Te quedaste sin escudo yendo muy acorazado, o hace mucho que nadie te toca: van todos.
    pub fn start_hunt(&mut self) {
        let calm = self.rift.on()
            || self.nest.busy()
            || self.nest.grow > 0.0
            || self.x.shop.is_some()
            || self.x.friend.is_some()
            || self.events.iter().any(|e| matches!(e.kind, Ev::Vista | Ev::Colossus))
            || self.foes.iter().any(|f| f.role == Role::Nemesis);
        let fight = match self.stage {
            Stage::Waves => !calm && !self.duo_hush(),
            Stage::Boss => true,
            _ => false,
        };
        if self.piercing() < 0.12 || self.coraza.hunt > 0.0 || self.coraza.truce > 0.0 || !fight || !self.alive {
            return;
        }
        let c = &mut self.coraza;
        c.hunt = HUNT;
        c.salvo = 0.9;
        c.pack = 1.4;
        c.packs = 0;
        c.hunts += 1;
        c.load = 0.0;
        let n = c.hunts;
        self.run.tally.hunts += 1;
        const SAY: [&str; 4] = [
            "AHORA. TODOS POR TI.",
            "AHÍ ESTÁS. POR FIN.",
            "NO LE DEN RESPIRO.",
            "A VER CUÁNTO AGUANTAS ASÍ.",
        ];
        self.run.mind.say(SAY[(n - 1) % SAY.len()]);
        self.banner("CACERÍA", "QUE NO TE DEN Y HAY PREMIO", Ramp::Red);
        self.snd(Sfx::Alarm);
        self.shake = self.shake.max(3.0);
        let at: Vec<Vec2> = self.hunters().into_iter().map(|h| h.0).collect();
        for p in at {
            self.ring_fx(p, 60.0, 0.6, Ramp::Red);
        }
        self.note(&format!("caceria {n}"));
    }

    /// Los que están a la vista y pueden dispararte: dónde y con cuántas piezas.
    fn hunters(&self) -> Vec<(Vec2, u32)> {
        let (b, me) = (self.bounds, self.player);
        let mut v: Vec<(Vec2, u32)> = self
            .foes
            .iter()
            .filter(|f| {
                let p = f.ship.pos;
                f.team == 0
                    && f.ship.solid()
                    && !f.ship.dead
                    && p.x < b.x - 4.0
                    && p.x > 4.0
                    && p.distance(me) > 84.0
                    && matches!(
                        f.role,
                        Role::Grunt | Role::Elite | Role::Nemesis | Role::Drone | Role::Forged
                    )
            })
            .map(|f| (f.ship.pos, f.ship.stats.count))
            .collect();
        v.sort_by_key(|h| std::cmp::Reverse(h.1));
        v.truncate(9);
        v
    }

    fn update_hunt(&mut self, dt: f32) {
        self.coraza.truce = (self.coraza.truce - dt).max(0.0);
        if self.coraza.hunt <= 0.0 {
            return;
        }
        if !self.alive || !matches!(self.stage, Stage::Waves | Stage::Boss) {
            self.coraza.hunt = 0.0;
            return;
        }
        self.coraza.hunt -= dt;
        // primero disparan los que ya están; después entran los demás
        if self.coraza.salvo > 0.0 {
            self.coraza.salvo -= dt;
            if self.coraza.salvo <= 0.0 {
                self.fire_salvo();
                // y otra a la mitad
                if self.coraza.hunt > HUNT * 0.6 {
                    self.coraza.salvo = 4.2;
                }
            }
        }
        if self.stage == Stage::Waves && self.coraza.packs < PACKS {
            self.coraza.pack -= dt;
            if self.coraza.pack <= 0.0 {
                self.coraza.pack = PACK;
                let f = [Formation::Pincer, Formation::Swarm, Formation::Vee]
                    [(self.coraza.packs as usize + self.coraza.hunts) % 3];
                self.coraza.packs += 1;
                self.spawn_formation(f, false);
            }
        }
        if self.coraza.hunt <= 0.0 {
            self.survive_hunt();
        }
    }

    fn fire_salvo(&mut self) {
        let bs = self.bspeed();
        let gold = 0.2 + 0.5 * self.piercing();
        for (p, count) in self.hunters() {
            let n = if count >= 5 { 3 } else { 1 };
            let v = self.lead(p, dir_or(self.player - p, Vec2::NEG_X) * 80.0, bs) * bs;
            for k in 0..n {
                let s = (k as f32 - (n - 1) as f32 * 0.5) * 0.17;
                self.enemy_shot(p, rot(v, s), ShotKind::Dot);
                if gen_range(0.0, 1.0) < gold {
                    self.sharpen();
                }
            }
            self.parts.ring(p, Ramp::Red, 12, 90.0, 0.25);
        }
        self.snd(Sfx::Missile);
    }

    /// Nadie te dio en los diez segundos.
    fn survive_hunt(&mut self) {
        self.coraza.hunt = 0.0;
        self.coraza.truce = 16.0;
        let p = self.player;
        if self.run.shield && !self.shield_up {
            self.shield_t = 0.0;
            self.banner("CACERÍA SUPERADA", "TU ESCUDO VUELVE YA", Ramp::Gold);
        } else {
            self.banner("CACERÍA SUPERADA", "BOTÍN PARA TI", Ramp::Gold);
            self.drop_cycle(p + vec2(70.0, 0.0));
        }
        self.spawn_gems(p + vec2(60.0, 0.0), 18);
        self.add_score(2500, p, true);
        self.run.alert = (self.run.alert - 1.5).max(0.0);
        self.snd(Sfx::Power);
        self.note("caceria superada");
    }

    /// Te dieron: con eso les basta por ahora.
    pub fn end_hunt(&mut self) {
        if self.coraza.hunt > 0.0 {
            self.coraza.hunt = 0.0;
            self.coraza.truce = 12.0;
            self.run.tally.caught += 1;
            self.note("caceria: te dieron");
        }
    }

    /// Hasta dónde puede subir la alerta: en los primeros escenarios casi no sube.
    fn alert_top(&self) -> f32 {
        match self.run.visited.len() + self.run.lap as usize * 9 {
            0 | 1 => 0.0,
            2 => 1.5,
            3 => 3.0,
            _ => 5.0,
        }
    }

    fn update_alert(&mut self, dt: f32) {
        self.coraza.eye -= self.coraza.eye.signum() * dt.min(self.coraza.eye.abs());
        let fight = match self.stage {
            Stage::Waves => !self.events.iter().any(|e| e.kind == Ev::Vista) && self.x.shop.is_none(),
            Stage::Boss => true,
            _ => false,
        };
        if !fight || !self.alive {
            return;
        }
        let was = self.run.alert;
        let up = dt * (0.040 + 0.024 * self.armor());
        self.run.alert = (was + up).min(self.alert_top().max(was));
        if self.run.alert.floor() > was.floor() {
            self.coraza.eye = 1.4;
            self.snd(Sfx::Beat);
            if !self.coraza.told[2] && self.run.alert >= 2.0 {
                self.coraza.told[2] = true;
                self.tip = Some((
                    "SUBE LA ALERTA".into(),
                    "MIENTRAS NO TE TOQUEN, TODO VIENE MÁS BRAVO Y PAGA MEJOR".into(),
                    7.0,
                ));
            }
            self.note(&format!("alerta {:.0}", self.run.alert));
        }
        if self.run.alert >= 4.99 {
            self.start_hunt();
        }
    }

    /// Te dieron: se calma según lo que te costó. Con cascos de sobra, casi nada.
    pub fn calm_down(&mut self, k: f32) {
        let fat = ((self.hull - 2) as f32 / 3.0).clamp(0.0, 1.0);
        let k = k * (1.0 - 0.72 * fat);
        let was = self.run.alert;
        self.run.alert = (was - k).max(0.0);
        if self.run.alert.floor() < was.floor() {
            self.coraza.eye = -0.8;
        }
    }

    /// Con la alerta alta, una nave que cae alcanza a disparar una vez más: matar rápido también
    /// llena la pantalla.
    pub fn last_word(&mut self, pos: Vec2, count: usize, team: u8, drill: bool) {
        let a = self.run.alert;
        let far = pos.distance(self.player) > 70.0;
        let seen = pos.x < self.bounds.x - 4.0 && pos.x > 10.0;
        if a < 3.0 || count < 4 || team != 0 || !far || !seen || self.traps.now.is_some() {
            return;
        }
        let n = 1 + a as i32 - 2 + (count >= 9) as i32;
        let d = dir_or(self.player - pos, Vec2::NEG_X);
        let speed = 74.0 * self.bspeed();
        for k in 0..n {
            let s = (k as f32 - (n - 1) as f32 * 0.5) * 0.2;
            self.enemy_shot(pos, rot(d, s) * speed, ShotKind::Dot);
            if drill {
                self.sharpen();
            }
        }
        self.parts.ring(pos, Ramp::Red, 14, 90.0, 0.3);
    }

    /// Apunta a donde vas a estar cuando llegue la bala.
    pub fn lead(&self, from: Vec2, v: Vec2, bs: f32) -> Vec2 {
        let speed = v.length();
        let t = (from.distance(self.player) / (speed * bs).max(20.0)).min(1.2);
        let to = self.run.mind.foresee(t).unwrap_or(self.player);
        dir_or(to - from, v / speed.max(0.1)) * speed
    }

    /// Un escenario nuevo empieza sin ladrones.
    pub fn calm_coraza(&mut self) {
        self.coraza.raid = None;
        self.coraza.count = 0;
        self.coraza.next = gen_range(16.0, 26.0);
        self.coraza.drill = 0.0;
        self.coraza.load = 5.0;
        self.coraza.hunt = 0.0;
        self.coraza.truce = 6.0;
    }

    /// Los jefes cargan perforantes por tandas.
    fn load_drills(&mut self, dt: f32) {
        self.coraza.drill = (self.coraza.drill - dt).max(0.0);
        let p = self.piercing();
        if self.stage != Stage::Boss || p <= 0.02 || !self.alive {
            return;
        }
        self.coraza.load -= dt;
        if self.coraza.load > 0.0 {
            return;
        }
        self.coraza.load = 14.0 - 6.0 * p;
        self.coraza.drill = 1.3 + 1.5 * p;
        let at = self.missile_targets().first().copied();
        if let Some(q) = at {
            self.ring_fx(q, 150.0, 0.5, Ramp::Gold);
            self.parts.ring(q, Ramp::Gold, 30, 140.0, 0.4);
            self.flash_light(q, vec3(1.0, 0.8, 0.3), 120.0, 1.8, 0.5);
        }
        self.snd(Sfx::Charge);
        self.explain_drill();
    }

    // ───────────────────────── el ladrón ─────────────────────────

    pub fn thief(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Thief && !f.ship.dead)
    }

    /// Trae un ladrón.
    pub fn send_thief(&mut self) {
        let b = self.bounds;
        let tier = self.run.tier();
        let mut root = robber(tier);
        scale_hp(&mut root, self.run.toughness());
        let theme = Theme {
            ramp: Ramp::Gold,
            hull: Color::from_hex(0x8f7cb0),
            accent: pal(10),
        };
        let y = if self.player.y > b.y * 0.5 {
            b.y * 0.22
        } else {
            b.y * 0.78
        };
        let at = vec2(b.x + 24.0, y);
        let mut s = Ship::new(root, Class::Common, theme, at);
        s.spawn = 0.0;
        s.ang = PI;
        self.foes.push(Foe::new(s, Path::Thief { at }, Role::Thief));
        self.coraza.raid = Some(Raid {
            phase: Grab::Come,
            t: 0.0,
            tries: 0,
            claw: at,
            dir: Vec2::NEG_X,
            loot: false,
            sway: gen_range(0.0, 6.0),
            hands: if self.coraza.total > 0 { 3 } else { 1 },
            hand: 0,
        });
        self.coraza.count += 1;
        self.coraza.total += 1;
        self.banner("LADRÓN DE CASCOS", "ESQUIVA LA GARRA O TE ARRANCA UNO", Ramp::Gold);
        self.snd(Sfx::Alarm);
        if !self.coraza.told[1] {
            self.coraza.told[1] = true;
            self.run.mind.say("TE SOBRAN CASCOS. MANDÉ A ALGUIEN POR UNO.");
        }
        self.note("llega un ladron");
    }

    fn update_raid(&mut self, dt: f32) {
        let b = self.bounds;
        let p = self.player;
        let Some(mut r) = self.coraza.raid.take() else {
            // ¿toca mandar uno?
            let free = self.stage == Stage::Waves
                && self.alive
                && !self.centered()
                && self.nest.depth == 0
                && !self.nest.busy()
                && self.rift.phase == Phase::Off
                && self.hull >= RICH
                && self.coraza.count < 2
                && !self.duo_hush()
                && self.x.shop.is_none()
                && !self.events.iter().any(|e| matches!(e.kind, Ev::Vista | Ev::Colossus))
                && !self
                    .foes
                    .iter()
                    .any(|f| matches!(f.role, Role::Nemesis | Role::Elite | Role::Colossus));
            if free {
                self.coraza.next -= dt;
                if self.coraza.next <= 0.0 {
                    self.coraza.next = gen_range(30.0, 42.0);
                    self.send_thief();
                }
            }
            return;
        };
        let Some(fi) = self.foes.iter().position(|f| f.role == Role::Thief && !f.ship.dead) else {
            // lo tumbaste, o se fue con todo
            return;
        };
        r.t += dt;
        let s = self.foes[fi].ship.pos;
        let goal = match r.phase {
            Grab::Come => {
                // ronda a media distancia, sin quedarse quieto
                let y = p.y + (r.t * 1.9 + r.sway).sin() * b.y * 0.26;
                r.claw = s;
                if r.t > 1.7 && s.x < b.x - 14.0 {
                    r.phase = Grab::Aim;
                    r.t = 0.0;
                    self.snd(Sfx::LanceWarn);
                }
                vec2((p.x + 210.0).clamp(b.x * 0.52, b.x * 0.86), y.clamp(26.0, b.y - 22.0))
            }
            Grab::Aim => {
                // te sigue con la mira y al final la clava: ahí es cuando hay que quitarse
                if r.t < WARN - LOCK {
                    // si ya sabe a dónde vas, apunta ahí
                    let to = if self.run.file.knows(crate::expediente::Page::Reflex) {
                        let t = LOCK + s.distance(p) / THROW;
                        self.run.mind.foresee(t * 0.8).unwrap_or(p)
                    } else {
                        p
                    };
                    r.dir = dir_or(to - s, Vec2::NEG_X);
                }
                r.claw = s;
                if r.t >= WARN {
                    r.phase = Grab::Fly;
                    r.t = 0.0;
                    self.snd(Sfx::LanceFire);
                }
                s
            }
            Grab::Fly => {
                r.claw += r.dir * THROW * dt;
                let near = r.claws(s).iter().position(|c| c.distance(p) < 10.0);
                if let Some(k) = near {
                    r.hand = k;
                }
                if near.is_some() && self.alive && self.invuln <= 0.0 && !self.temp(Boost::Ghost) {
                    self.rob(&mut r);
                } else if r.claw.distance(s) > REACH || r.claw.x < -10.0 || r.claw.y < -10.0 || r.claw.y > b.y + 10.0 {
                    r.phase = Grab::Reel;
                    r.t = 0.0;
                }
                s
            }
            Grab::Reel => {
                let d = s - r.claw;
                let step = 520.0 * dt;
                if d.length() <= step + 4.0 {
                    r.claw = s;
                    r.t = 0.0;
                    r.tries += 1;
                    r.phase = if r.loot || r.tries >= 3 { Grab::Flee } else { Grab::Come };
                } else {
                    r.claw += dir_or(d, Vec2::X) * step;
                }
                s
            }
            Grab::Flee => {
                // huye en zigzag, primero despacio: da tiempo de alcanzarlo
                r.claw = s;
                // con el casco a cuestas va más pesado
                let (v, w, h) = if r.loot {
                    (4.0 + 4.5 * r.t, 1.2, 0.27)
                } else {
                    (16.0 + 9.0 * r.t, 2.1, 0.34)
                };
                let y = b.y * 0.5 + (r.t * w + r.sway).sin() * b.y * h;
                if s.x > b.x + 26.0 {
                    if r.loot {
                        self.banner("SE LLEVÓ TU CASCO", "AL PRÓXIMO NO LO DEJES IR", Ramp::Red);
                        self.snd(Sfx::Deny);
                    }
                    self.note(&format!(
                        "el ladron se va botin={} vida={:.0}/{:.0}",
                        r.loot, self.foes[fi].ship.root.hp, self.foes[fi].ship.root.max_hp
                    ));
                    self.foes.remove(fi);
                    return;
                }
                vec2(s.x + v, y)
            }
        };
        if let Path::Thief { at } = &mut self.foes[fi].path {
            *at = goal;
        }
        self.coraza.raid = Some(r);
    }

    /// La garra te alcanzó: ni el escudo la para.
    fn rob(&mut self, r: &mut Raid) {
        r.phase = Grab::Reel;
        r.t = 0.0;
        let p = self.player;
        if self.hull <= 1 {
            // al que ya no tiene nada, no se le roba
            return;
        }
        r.loot = true;
        if !crate::juego::invincible() {
            self.hull -= 1;
        }
        self.invuln = 1.2;
        self.run.clean = 0.0;
        self.calm_down(1.5);
        self.run.mind.feel(1.0);
        self.run.weak.hit(Blow::Crash);
        self.run.tally.robbed += 1;
        self.shake = self.shake.max(7.0);
        self.flash = self.flash.max(0.3);
        self.fx.hurt();
        self.push_wave(p, 1.4, 320.0);
        self.parts.burst(p, Ramp::Cyan, 40, 150.0, 0.5);
        self.float_text(p - vec2(0.0, 14.0), "¡TE ARRANCÓ UN CASCO!", Ramp::Gold);
        self.snd(Sfx::ShieldBreak);
        self.note("robo de casco");
    }

    /// Tumbaste al ladrón: lo que llevaba vuelve contigo.
    pub fn thief_falls(&mut self, pos: Vec2) {
        let loot = self.coraza.raid.take().is_some_and(|r| r.loot);
        self.boom(pos, 9.0, Ramp::Gold);
        self.spawn_gems(pos, 12);
        self.add_score(1800, pos, true);
        if loot {
            self.banner("CASCO RECUPERADO", "ERA TUYO", Ramp::Lime);
            self.drop_pickup(pos, Boost::Repair);
            if let Some(k) = self.pickups.last_mut() {
                // vuelve solo: no hay que ir por él hasta el otro lado
                k.life = 30.0;
                k.home = true;
            }
        } else {
            self.banner("LADRÓN DERRIBADO", "SE QUEDÓ CON LAS GANAS", Ramp::Gold);
            self.drop_cycle(pos);
        }
        self.note(&format!("cae el ladron botin={loot}"));
    }

    // ───────────────────────── dibujo ─────────────────────────

    /// Una bala perforante: punta blanca, cuerpo dorado y dos aletas.
    pub fn draw_drill(&self, e: &EBullet) {
        let d = dir_or(e.vel, Vec2::X);
        let n = vec2(-d.y, d.x);
        let hot = (self.time * 14.0 + e.pos.x * 0.1).fract() < 0.5;
        let big = e.kind == ShotKind::Orb;
        let l = if big { 5.0 } else { 3.5 };
        line(e.pos - d * (l + 5.0), e.pos - d * l, 1.0, alpha(pal(9), 0.7));
        line(e.pos - d * (l + 1.0), e.pos + d * (l + 1.0), 3.0, pal(25));
        line(e.pos - d * l, e.pos + d * l, if big { 3.0 } else { 2.0 }, pal(10));
        line(e.pos - d * 1.5, e.pos + d * l, 1.0, if hot { WHITE } else { pal(11) });
        for s in [-1.0f32, 1.0] {
            let q = (e.pos - d * l + n * s * 2.0).floor();
            draw_rectangle(q.x, q.y, 1.0, 1.0, pal(9));
        }
    }

    pub fn draw_raid(&self) {
        let (Some(r), Some(f)) = (&self.coraza.raid, self.thief()) else {
            return;
        };
        let t = self.time;
        let s = f.ship.pos;
        if r.phase == Grab::Aim {
            // la mira: se angosta y al final se queda fija y parpadea
            let locked = r.t >= WARN - LOCK;
            let c = if locked { pal(8) } else { pal(10) };
            if !locked || (t * 22.0).fract() < 0.6 {
                for k in 0..r.hands as i32 {
                    let d = rot(r.dir, (k - (r.hands as i32 - 1) / 2) as f32 * FAN);
                    dashed(
                        s,
                        s + d * REACH,
                        if locked { 6.0 } else { 3.0 },
                        -t * 60.0,
                        alpha(c, if locked { 1.0 } else { 0.7 }),
                    );
                }
            }
            let k = (r.t / WARN).min(1.0);
            ring(s, f.ship.reach + 4.0 + 26.0 * (1.0 - k), alpha(c, 0.4 + 0.5 * k));
        }
        let out = matches!(r.phase, Grab::Fly | Grab::Reel);
        let claws = r.claws(s);
        for (i, claw) in claws.iter().enumerate().filter(|_| out) {
            let claw = *claw;
            // la cadena, eslabón por eslabón
            let d = claw - s;
            let n = (d.length() / 5.0) as i32;
            for k in 1..n {
                let q = s + d * (k as f32 / n as f32);
                let q = (q + vec2(0.0, (k as f32 * 0.7 + t * 30.0).sin() * 1.2)).floor();
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, pal(25));
                draw_rectangle(
                    q.x,
                    q.y,
                    if k % 2 == 0 { 2.0 } else { 1.0 },
                    if k % 2 == 0 { 1.0 } else { 2.0 },
                    pal(20),
                );
            }
            // la garra: tres dedos que se cierran al agarrar
            let a = d.to_angle();
            let open = if r.loot && i == r.hand { 0.35 } else { 0.95 };
            for k in [-1.0f32, 0.0, 1.0] {
                let v = Vec2::from_angle(a + k * open);
                let knee = claw + v * 5.0;
                let tip = knee + Vec2::from_angle(a + k * (open - 0.9)) * 5.0;
                line(claw - Vec2::from_angle(a) * 2.0, knee, 3.0, pal(25));
                line(knee, tip, 3.0, pal(25));
                line(claw - Vec2::from_angle(a) * 2.0, knee, 1.0, pal(10));
                line(knee, tip, 1.0, pal(11));
            }
            disc(claw, 3.0, pal(25));
            disc(claw, 2.0, pal(11));
        }
        if r.loot {
            // tu casco, a la vista: por eso hay que perseguirlo
            let q = if out {
                claws[r.hand.min(claws.len() - 1)]
            } else {
                s + Vec2::from_angle(f.ship.ang + PI) * 15.0
            };
            let a = t * 3.0;
            let v = |k: f32, d: f32| q + Vec2::from_angle(a + k) * d;
            draw_triangle(v(0.0, 8.0), v(2.5, 7.0), v(-2.5, 7.0), pal(25));
            draw_triangle(v(0.0, 6.5), v(2.5, 5.5), v(-2.5, 5.5), pal(18));
            disc(q, 1.5, WHITE);
            ring(q, 10.0 + 2.0 * (t * 8.0).sin(), alpha(pal(18), 0.7));
        }
    }

    pub fn raid_lights(&self, v: &mut Vec<Light>) {
        for e in self.ebullets.iter().filter(|e| e.drill).take(10) {
            v.push(Light {
                pos: e.pos,
                z: 12.0,
                radius: 26.0,
                color: vec3(1.0, 0.8, 0.3),
                intensity: 1.0,
            });
        }
        let (Some(r), Some(f)) = (&self.coraza.raid, self.thief()) else {
            return;
        };
        let at = if matches!(r.phase, Grab::Fly | Grab::Reel) {
            r.claw
        } else {
            f.ship.pos
        };
        v.push(Light {
            pos: at,
            z: 16.0,
            radius: 60.0,
            color: if r.loot {
                vec3(0.3, 0.9, 1.0)
            } else {
                vec3(1.0, 0.75, 0.3)
            },
            intensity: 1.3,
        });
    }

    /// Los ojos de la alerta, junto a las chispas.
    pub fn draw_alert(&self, rx: f32, y: f32) {
        let a = self.run.alert;
        if a < 0.95 && self.coraza.eye == 0.0 {
            return;
        }
        let t = self.time;
        for k in 0..5 {
            let x = (rx - 7.0 - (4 - k) as f32 * 10.0).floor();
            let on = (a - k as f32).clamp(0.0, 1.0);
            let new = self.coraza.eye > 0.0 && k + 1 == a as i32 && (t * 12.0).fract() < 0.5;
            let gone = self.coraza.eye < 0.0 && k == a as i32 && (t * 12.0).fract() < 0.5;
            draw_rectangle(x - 1.0, y - 3.0, 9.0, 7.0, alpha(pal(25), 0.7));
            if on >= 1.0 {
                // abierto: párpados y una pupila que te sigue
                let c = if new { WHITE } else { pal(26) };
                draw_rectangle(x + 1.0, y - 2.0, 5.0, 1.0, c);
                draw_rectangle(x, y - 1.0, 7.0, 3.0, c);
                draw_rectangle(x + 1.0, y + 2.0, 5.0, 1.0, c);
                let look = ((t * 0.9 + k as f32).sin() * 1.4).round();
                draw_rectangle(x + 2.0 + look, y - 1.0, 3.0, 3.0, pal(25));
                draw_rectangle(x + 3.0 + look, y, 1.0, 1.0, WHITE);
            } else {
                // cerrado: una rayita que se va llenando
                draw_rectangle(x, y, 7.0, 1.0, if gone { WHITE } else { pal(23) });
                draw_rectangle(x, y, (7.0 * on).floor(), 1.0, pal(27));
            }
        }
    }

    /// Por dónde pasa (o va a pasar) la garra: lo usa el piloto automático.
    pub fn claw_lines(&self) -> Vec<(Vec2, Vec2)> {
        let (Some(r), Some(f)) = (&self.coraza.raid, self.thief()) else {
            return Vec::new();
        };
        let s = f.ship.pos;
        // un piloto de carne y hueso reacciona cuando la mira ya se clavó
        let warned = r.phase == Grab::Aim && r.t > WARN - LOCK + 0.12;
        if !warned && r.phase != Grab::Fly {
            return Vec::new();
        }
        (0..r.hands as i32)
            .map(|k| rot(r.dir, (k - (r.hands as i32 - 1) / 2) as f32 * FAN))
            .map(|d| (s, s + d * REACH))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_ladron_cabe_y_aguanta() {
        for k in 0..12 {
            let tier = 0.5 * k as f32;
            let r = robber(tier);
            let reach = r.reach(Vec2::ZERO, 0.0);
            assert!((20.0..40.0).contains(&reach), "alcance {reach}");
            assert!(r.hp > 24.0 && r.hp < 80.0);
        }
    }
}
