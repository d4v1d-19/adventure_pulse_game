//! Naves modulares generadas por recursión.
//!
//! Cada nave es un árbol: un núcleo del que salen brazos de blindaje que se ramifican y
//! terminan en piezas con función (torretas, motores, escudos, hangares, púas). Casi todo lo
//! que se hace con una nave recorre ese árbol de forma recursiva:
//!
//! * `grow` genera el árbol. Cada nivel decide qué pieza va, si la rama sigue creciendo
//!   (en línea, en ala espejada o en abanico) y se llama a sí misma para el siguiente nivel.
//!   La simetría sale de clonar la rama terminada en cada brazo; las alas usan `mirrored`,
//!   que refleja una rama completa, también de forma recursiva.
//! * `gather` suma estadísticas de todo el subárbol (masa, torretas, motores...). De ahí sale
//!   el comportamiento de la nave y su velocidad, y se recalcula cada vez que pierde una pieza.
//! * `tick` recorre el árbol cada frame: las torretas apuntan y disparan, los hangares sueltan
//!   drones (que son naves pequeñas generadas con la misma función) y los motores echan fuego.
//! * `hit_path` encuentra qué pieza recibió un disparo y devuelve el camino desde la raíz;
//!   `detach` arranca esa rama entera y `detonations` programa su explosión en cadena: cada
//!   pieza hija estalla un poco después que su madre.
//! * `strip_leaves` (el Pulso) arranca la capa exterior de piezas de todo el árbol.
//! * `regrow` compara el árbol con su plano original y vuelve a colocar la primera pieza que
//!   falte; `mend` repara todas las que estén cerca de una pieza médica.
//! * `fission` parte una nave muerta: cada rama grande asciende a nave propia con su núcleo.
//! * `chain` y `train` arman naves en hilera: serpientes articuladas y trenes de vagones.
//! * Cada pieza tiene un avance de acople (`dock`): las naves que se ensamblan en vivo son el
//!   mismo árbol con ese avance empezando en cero, nivel por nivel.

use crate::gfx::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Core,
    Armor,
    Turret,
    Shield,
    Thruster,
    Hangar,
    Spike,
    /// Apunta, avisa con una línea y dispara un haz.
    Lance,
    /// Lanza abanicos de orbes lentos.
    Mortar,
    /// Repara a las piezas y naves cercanas.
    Mender,
    /// Suelta minas.
    Layer,
    /// Vagón de carga: al romperse suelta una ventaja temporal.
    Cargo,
}

pub const PARTS: [Part; 12] = [
    Part::Core,
    Part::Armor,
    Part::Turret,
    Part::Shield,
    Part::Thruster,
    Part::Hangar,
    Part::Spike,
    Part::Lance,
    Part::Mortar,
    Part::Mender,
    Part::Layer,
    Part::Cargo,
];

impl Part {
    pub fn hp(self) -> f32 {
        match self {
            Part::Core => 5.0,
            Part::Armor => 3.0,
            Part::Turret => 2.0,
            Part::Shield => 2.5,
            Part::Thruster => 2.0,
            Part::Hangar => 3.0,
            Part::Spike => 1.0,
            Part::Lance => 2.5,
            Part::Mortar => 3.0,
            Part::Mender => 2.5,
            Part::Layer => 2.5,
            Part::Cargo => 5.0,
        }
    }
    pub fn value(self) -> u64 {
        match self {
            Part::Core => 80,
            Part::Armor => 15,
            Part::Turret => 35,
            Part::Shield => 45,
            Part::Thruster => 20,
            Part::Hangar => 50,
            Part::Spike => 10,
            Part::Lance => 50,
            Part::Mortar => 45,
            Part::Mender => 60,
            Part::Layer => 45,
            Part::Cargo => 70,
        }
    }
}

/// Radios disponibles en el atlas y el lado del sprite de cada uno.
pub const SIZES: [(f32, usize); 5] = [(3.0, 15), (4.5, 19), (6.0, 25), (9.0, 35), (13.0, 51)];

/// Núcleos de las naves gigantes, después de todo lo demás en el atlas.
pub const BIG_CORES: [(f32, usize); 4] = [(20.0, 43), (27.0, 57), (31.0, 65), (36.0, 75)];

fn nearest(sizes: &[(f32, usize)], r: f32) -> usize {
    sizes
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 .0 - r).abs().total_cmp(&(b.1 .0 - r).abs()))
        .map(|(i, _)| i)
        .unwrap()
}

/// Fila del atlas para una pieza de cierto tamaño.
pub fn atlas_id(p: Part, r: f32) -> usize {
    if p == Part::Core && r > 16.5 {
        return crate::juego::CORE_FIRST + nearest(&BIG_CORES, r);
    }
    p as usize * SIZES.len() + nearest(&SIZES, r)
}

// ───────────────────────────── el árbol ─────────────────────────────

#[derive(Clone)]
pub struct Module {
    pub part: Part,
    /// Ángulo de montaje alrededor de la madre.
    pub mount: f32,
    /// Distancia al centro de la madre.
    pub dist: f32,
    /// Giro propio (las torretas lo cambian para apuntar).
    pub facing: f32,
    pub r: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub cd: f32,
    pub hit: f32,
    /// Número de pieza dentro de la nave (para saber cuál falta al regenerarse).
    pub id: u16,
    /// Ángulo de montaje en reposo; `mount` oscila alrededor de él según `sway`.
    pub base: f32,
    pub sway: f32,
    pub phase: f32,
    /// Acople: <= 0 todavía no aparece, entre 0 y 1 viene volando, 1 ya está en su sitio.
    pub dock: f32,
    /// Carga de la lanza (cuenta atrás mientras apunta y dispara).
    pub aim_t: f32,
    pub children: Vec<Module>,
}

/// Estadísticas de un subárbol.
#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub count: u32,
    pub turrets: u32,
    pub thrusters: u32,
    pub shields: u32,
    pub hangars: u32,
    pub spikes: u32,
    pub menders: u32,
    pub mass: f32,
    pub depth: u32,
}

/// Una pieza que va a estallar dentro de `delay` segundos.
pub struct Detonation {
    pub pos: Vec2,
    pub delay: f32,
    pub part: Part,
    pub r: f32,
    pub ramp: Ramp,
}

/// Lo que el árbol pide al juego mientras se actualiza.
#[derive(Default)]
pub struct Tick {
    pub target: Vec2,
    pub fire_rate: f32,
    pub time: f32,
    pub shots: Vec<(Vec2, Vec2)>,
    pub orbs: Vec<(Vec2, Vec2)>,
    /// Lanzas activas: (punta, dirección, todavía es solo el aviso).
    pub beams: Vec<(Vec2, Vec2, bool)>,
    pub heals: Vec<Vec2>,
    pub mines: Vec<Vec2>,
    /// Piezas que acaban de acoplarse.
    pub docked: Vec<Vec2>,
    pub spawns: Vec<Vec2>,
    pub exhaust: Vec<(Vec2, Vec2)>,
}

/// Posición y giro de una hija a partir de los de su madre.
pub fn child_xform(pos: Vec2, rot: f32, c: &Module) -> (Vec2, f32) {
    // una pieza que se está acoplando llega en espiral desde lejos
    let k = 1.0 - c.dock.clamp(0.0, 1.0);
    let a = rot + c.mount + k * k * 2.4;
    (
        pos + Vec2::from_angle(a) * (c.dist + k * k * 130.0),
        a + c.facing + k * 6.0,
    )
}

impl Module {
    pub fn new(part: Part, r: f32) -> Self {
        let hp = part.hp() * (r / 4.5).max(0.7);
        Module {
            part,
            mount: 0.0,
            dist: 0.0,
            facing: 0.0,
            r,
            hp,
            max_hp: hp,
            cd: gen_range(0.8, 2.8),
            hit: 0.0,
            id: 0,
            base: 0.0,
            sway: 0.0,
            phase: 0.0,
            dock: 1.0,
            aim_t: 0.0,
            children: Vec::new(),
        }
    }

    /// Numera las piezas y fija el vaivén de cada nivel. Se llama al terminar de generar.
    pub fn settle(&mut self, depth: u32, next: &mut u16, sway: f32) {
        self.id = *next;
        *next += 1;
        self.base = self.mount;
        if self.sway == 0.0 && depth >= 2 {
            self.sway = sway;
            self.phase = -(depth as f32) * 0.8;
        }
        for c in self.children.iter_mut() {
            c.settle(depth + 1, next, sway);
        }
    }

    /// Deja todo el árbol desarmado: las piezas llegarán por niveles.
    pub fn scatter(&mut self) {
        for c in self.children.iter_mut() {
            c.dock = -gen_range(0.0, 0.7);
            c.scatter();
        }
    }

    /// Cuántas piezas ya encajaron.
    pub fn docked(&self) -> usize {
        self.children
            .iter()
            .map(|c| (c.dock >= 1.0) as usize + c.docked())
            .sum()
    }

    /// ¿Queda alguna pieza sin acoplar?
    pub fn docking(&self) -> bool {
        self.children.iter().any(|c| c.dock < 1.0 || c.docking())
    }

    pub fn gather(&self, depth: u32, s: &mut Stats) {
        s.count += 1;
        s.mass += self.r * self.r;
        s.depth = s.depth.max(depth);
        match self.part {
            Part::Turret => s.turrets += 1,
            Part::Thruster => s.thrusters += 1,
            Part::Shield => s.shields += 1,
            Part::Hangar => s.hangars += 1,
            Part::Spike => s.spikes += 1,
            Part::Mender => s.menders += 1,
            _ => {}
        }
        for c in &self.children {
            c.gather(depth + 1, s);
        }
    }

    /// Distancia máxima desde el centro de la nave hasta el borde de cualquier pieza.
    pub fn reach(&self, pos: Vec2, rot: f32) -> f32 {
        let mut m = pos.length() + self.r;
        for c in self.children.iter().filter(|c| c.dock > 0.0) {
            let (p, r) = child_xform(pos, rot, c);
            m = m.max(c.reach(p, r));
        }
        m
    }

    /// Copia reflejada de la rama completa (para las alas espejadas).
    pub fn mirrored(&self) -> Module {
        let mut m = self.clone();
        m.mount = -m.mount;
        m.facing = -m.facing;
        m.sway = -m.sway;
        m.children = self.children.iter().map(|c| c.mirrored()).collect();
        m
    }

    pub fn hit_path(&self, pos: Vec2, rot: f32, p: Vec2, pad: f32, path: &mut Vec<usize>) -> bool {
        for (i, c) in self.children.iter().enumerate() {
            if c.dock <= 0.0 {
                continue;
            }
            let (cp, cr) = child_xform(pos, rot, c);
            path.push(i);
            if c.hit_path(cp, cr, p, pad, path) {
                return true;
            }
            path.pop();
        }
        p.distance_squared(pos) < (self.r + pad) * (self.r + pad)
    }

    /// El brazo que tapa el núcleo del lado de `p`.
    pub fn cover(&self, pos: Vec2, rot: f32, p: Vec2) -> Option<usize> {
        let far = |c: &Module| child_xform(pos, rot, c).0.distance_squared(p);
        self.children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.dock >= 1.0)
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
            .map(|x| x.0)
    }

    pub fn at_mut(&mut self, path: &[usize]) -> &mut Module {
        match path.split_first() {
            None => self,
            Some((&i, rest)) => self.children[i].at_mut(rest),
        }
    }

    pub fn world_of(&self, pos: Vec2, rot: f32, path: &[usize]) -> (Vec2, f32) {
        match path.split_first() {
            None => (pos, rot),
            Some((&i, rest)) => {
                let c = &self.children[i];
                let (cp, cr) = child_xform(pos, rot, c);
                c.world_of(cp, cr, rest)
            }
        }
    }

    /// Arranca la rama indicada por `path` (no vacío) y la devuelve.
    pub fn detach(&mut self, path: &[usize]) -> Module {
        let (last, parent) = path.split_last().expect("la raíz no se desprende");
        self.at_mut(parent).children.remove(*last)
    }

    /// Explosión en cadena: cada hija estalla un poco después que su madre.
    pub fn detonations(&self, pos: Vec2, rot: f32, delay: f32, ramp: Ramp, out: &mut Vec<Detonation>) {
        out.push(Detonation {
            pos,
            delay,
            part: self.part,
            r: self.r,
            ramp,
        });
        for c in self.children.iter().filter(|c| c.dock > 0.0) {
            let (cp, cr) = child_xform(pos, rot, c);
            c.detonations(cp, cr, delay + 0.07 + gen_range(0.0, 0.05), ramp, out);
        }
    }

    /// Quita todas las hojas del árbol (la capa exterior) y devuelve dónde estaban.
    pub fn strip_leaves(&mut self, pos: Vec2, rot: f32, out: &mut Vec<(Vec2, f32, Part)>) {
        let mut i = 0;
        while i < self.children.len() {
            let (cp, cr) = child_xform(pos, rot, &self.children[i]);
            if self.children[i].children.is_empty() {
                let c = self.children.remove(i);
                out.push((cp, c.r, c.part));
            } else {
                self.children[i].strip_leaves(cp, cr, out);
                i += 1;
            }
        }
    }

    /// Repara todas las piezas a menos de `radius` de `c`. Devuelve cuántas mejoraron.
    pub fn mend(&mut self, pos: Vec2, rot: f32, c: Vec2, radius: f32, amount: f32) -> u32 {
        let mut n = 0;
        if self.hp < self.max_hp && pos.distance(c) < radius {
            self.hp = (self.hp + amount).min(self.max_hp);
            n += 1;
        }
        for k in self.children.iter_mut() {
            let (cp, cr) = child_xform(pos, rot, k);
            n += k.mend(cp, cr, c, radius, amount);
        }
        n
    }

    /// Compara el árbol con su plano y vuelve a colocar la primera pieza que falte (sin sus
    /// hijas: esas vendrán en las siguientes llamadas). Devuelve false si está completo.
    pub fn regrow(&mut self, plan: &Module) -> bool {
        for pc in &plan.children {
            match self.children.iter_mut().find(|c| c.id == pc.id) {
                Some(c) => {
                    if c.dock >= 1.0 && c.regrow(pc) {
                        return true;
                    }
                }
                None => {
                    let mut leaf = pc.clone();
                    leaf.children.clear();
                    leaf.dock = 0.01;
                    leaf.hp = leaf.max_hp * 0.6;
                    self.children.push(leaf);
                    return true;
                }
            }
        }
        false
    }

    /// Una nave que se divide: cada rama con dos o más piezas asciende a nave propia.
    pub fn fission(&self, pos: Vec2, rot: f32) -> Vec<(Module, Vec2, f32)> {
        let mut out = Vec::new();
        for c in self.children.iter().filter(|c| c.dock >= 1.0) {
            let mut st = Stats::default();
            c.gather(0, &mut st);
            if st.count < 2 {
                continue;
            }
            let (cp, cr) = child_xform(pos, rot, c);
            let mut root = c.clone();
            root.part = Part::Core;
            root.hp = 4.0 + st.count as f32;
            root.max_hp = root.hp;
            root.mount = 0.0;
            root.base = 0.0;
            root.dist = 0.0;
            root.facing = 0.0;
            root.sway = 0.0;
            out.push((root, cp, cr));
        }
        out
    }

    /// Gira la pieza hacia el blanco sin apuntar hacia dentro de la nave. Devuelve hacia dónde
    /// mira y si ya lo tiene en la mira.
    fn swivel(&mut self, pos: Vec2, rot: f32, target: Vec2, speed: f32, dt: f32) -> (Vec2, bool) {
        let base = rot - self.facing;
        let to = target - pos;
        let mut d = (to.y.atan2(to.x) - base).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        let goal = d.clamp(-1.3, 1.3);
        self.facing += (goal - self.facing) * (1.0 - (-speed * dt).exp());
        (Vec2::from_angle(base + self.facing), (goal - d).abs() < 0.01)
    }

    pub fn tick(&mut self, pos: Vec2, rot: f32, dt: f32, ctx: &mut Tick) {
        if self.hit > 0.0 {
            self.hit -= dt;
        }
        self.cd -= dt;
        let near = pos.distance(ctx.target) < 460.0;
        match self.part {
            Part::Turret => {
                let (aim, ok) = self.swivel(pos, rot, ctx.target, 6.0, dt);
                if self.cd <= 0.0 {
                    self.cd = gen_range(1.9, 3.0) / ctx.fire_rate;
                    if ok && near {
                        ctx.shots.push((pos + aim * self.r * 1.6, aim));
                    }
                }
            }
            Part::Mortar => {
                let (aim, ok) = self.swivel(pos, rot, ctx.target, 4.0, dt);
                if self.cd <= 0.0 {
                    self.cd = gen_range(2.4, 3.6) / ctx.fire_rate;
                    if ok && near {
                        ctx.orbs.push((pos + aim * self.r * 1.3, aim));
                    }
                }
            }
            Part::Lance => {
                if self.aim_t > 0.0 {
                    // apunta fijo: primero el aviso, al final el haz
                    self.aim_t -= dt;
                    let aim = Vec2::from_angle(rot);
                    ctx.beams.push((pos + aim * self.r * 1.8, aim, self.aim_t > 0.3));
                } else {
                    let (_, ok) = self.swivel(pos, rot, ctx.target, 2.5, dt);
                    if self.cd <= 0.0 {
                        self.cd = gen_range(2.0, 3.2) / ctx.fire_rate;
                        if ok && near {
                            self.aim_t = 1.25;
                        }
                    }
                }
            }
            Part::Hangar => {
                if self.cd <= 0.0 {
                    self.cd = gen_range(5.0, 7.5);
                    ctx.spawns.push(pos);
                }
            }
            Part::Mender => {
                if self.cd <= 0.0 {
                    self.cd = 1.7;
                    ctx.heals.push(pos);
                }
            }
            Part::Layer => {
                if self.cd <= 0.0 {
                    self.cd = gen_range(2.2, 3.6);
                    ctx.mines.push(pos);
                }
            }
            Part::Thruster if gen_range(0.0, 1.0) < dt * 30.0 => {
                ctx.exhaust
                    .push((pos + Vec2::from_angle(rot) * self.r, Vec2::from_angle(rot)));
            }
            _ => {}
        }
        for c in self.children.iter_mut() {
            if c.dock < 1.0 {
                c.dock += dt * 1.15;
                if c.dock >= 1.0 {
                    c.dock = 1.0;
                    let (cp, _) = child_xform(pos, rot, c);
                    ctx.docked.push(cp);
                }
                // hasta que no llega a su sitio, ni dispara ni recibe a sus propias hijas
                continue;
            }
            if c.sway != 0.0 {
                c.mount = c.base + c.sway * (ctx.time * 2.2 + c.phase).sin();
            }
            let (cp, cr) = child_xform(pos, rot, c);
            c.tick(cp, cr, dt, ctx);
        }
    }

    /// Las vigas entre piezas, que dejan ver la estructura del árbol.
    pub fn draw_struts(&self, atlas: &Atlas, pos: Vec2, rot: f32, coat: &Coat) {
        for c in self.children.iter().filter(|c| c.dock >= 1.0) {
            let (cp, cr) = child_xform(pos, rot, c);
            atlas.strut(pos.floor() + 0.5, cp.floor() + 0.5, coat);
            c.draw_struts(atlas, cp, cr, coat);
        }
    }

    /// Dibuja el árbol: primero las hijas y encima la madre.
    pub fn draw(&self, atlas: &Atlas, pos: Vec2, rot: f32, look: &Look) {
        for c in self.children.iter().filter(|c| c.dock > 0.0) {
            let (cp, cr) = child_xform(pos, rot, c);
            c.draw(atlas, cp, cr, look);
        }
        let flashing = self.hit > 0.0;
        let id = atlas_id(self.part, self.r);
        match look.mode {
            Paint::Shadow => {
                let off = if self.r > 10.0 { vec2(6.0, 9.0) } else { vec2(2.0, 3.0) };
                atlas.draw(id, pos + off, rot, look.shadow);
            }
            Paint::Flash if flashing => atlas.draw(id, pos, rot, WHITE),
            Paint::Normal if !flashing => {
                let mut coat = look.theme.coat(self.part);
                coat.beat = (self.phase + self.id as f32 * 0.17).fract();
                if self.part == Part::Lance && self.aim_t > 0.3 && (look.time * 16.0).fract() < 0.5 {
                    (coat.hull, coat.trim) = (WHITE, WHITE);
                } else if self.hp < self.max_hp * 0.4 {
                    // maltrecha: se apagan sus luces y el casco parpadea
                    coat.beat = -1.0;
                    if (look.time * 12.0).fract() < 0.5 {
                        let dim = |c: Color| Color::new(c.r * 0.55, c.g * 0.50, c.b * 0.55, 1.0);
                        (coat.hull, coat.trim) = (dim(coat.hull), dim(coat.trim));
                    }
                }
                coat.hull.a = look.fade;
                atlas.hull(id, pos, rot, &coat);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    Normal,
    Flash,
    Shadow,
}

pub struct Look {
    pub theme: Theme,
    pub mode: Paint,
    pub shadow: Color,
    pub time: f32,
    /// Opacidad (los enemigos fantasma se desvanecen).
    pub fade: f32,
}

impl Look {
    /// Los colores de las vigas: el casco, más oscuro.
    pub fn beam(&self) -> Coat {
        let h = self.theme.hull;
        Coat {
            hull: Color::new(h.r * 0.62, h.g * 0.62, h.b * 0.70, self.fade),
            trim: self.theme.accent,
            beat: -1.0,
        }
    }
}

// ───────────────────────────── colores ─────────────────────────────

#[derive(Clone, Copy)]
pub struct Theme {
    pub ramp: Ramp,
    pub hull: Color,
    pub accent: Color,
}

impl Theme {
    pub fn random() -> Theme {
        let ramp = [Ramp::Cyan, Ramp::Magenta, Ramp::Gold, Ramp::Lime, Ramp::Red, Ramp::Fire][gen_range(0, 6)];
        // acero, hueso, ciruela, petróleo, grafito, cobre y blanco
        const HULLS: [u32; 7] = [0x9fb0cf, 0xd2c6ae, 0x8f7cb0, 0x6fa0a6, 0x707a98, 0xc08468, 0xd9e2ee];
        let hull = Color::from_hex(HULLS[gen_range(0, HULLS.len())]);
        Theme {
            ramp,
            hull,
            accent: pal(RAMPS[ramp as usize][1]),
        }
    }

    /// Casco y adorno de cada pieza. Las que hacen algo especial llevan siempre su color.
    pub fn coat(&self, p: Part) -> Coat {
        let mut hull = self.hull;
        let trim = match p {
            Part::Shield => pal(18),
            Part::Mender => pal(12),
            Part::Cargo => pal(10),
            _ => self.accent,
        };
        if p == Part::Spike {
            hull = Color::new((hull.r + 1.0) * 0.5, (hull.g + 1.0) * 0.5, (hull.b + 1.0) * 0.5, 1.0);
        }
        Coat { hull, trim, beat: 0.0 }
    }
}

// ───────────────────────────── generación ─────────────────────────────

#[derive(Clone, Copy)]
enum Layout {
    /// Brazos repartidos en círculo (alrededor del núcleo).
    Radial(f32),
    /// Dos brazos reflejados, como alas.
    Mirror(f32),
    /// Un brazo que sigue derecho.
    Straight,
    /// Tres brazos en abanico.
    Fan(f32),
}

fn layout_angle(l: Layout, k: u32, arms: u32) -> f32 {
    match l {
        Layout::Radial(phase) => phase + k as f32 * TAU / arms as f32,
        Layout::Mirror(s) => {
            if k == 0 {
                s
            } else {
                -s
            }
        }
        Layout::Straight => 0.0,
        Layout::Fan(s) => [-s, 0.0, s][k as usize % 3],
    }
}

/// Familias de naves: cada una cambia las probabilidades de las piezas y su forma de pelear.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Common,
    /// Haces que avisan antes de disparar.
    Lancer,
    /// Abanicos de orbes.
    Bomber,
    /// Deja minas a su paso.
    Sapper,
    /// Repara a sus compañeras y les repone piezas.
    Medic,
    /// Suelta drones.
    Nest,
    /// Al morir se divide en naves más chicas.
    Hydra,
    /// Hilera articulada que ondula.
    Serpent,
    /// Anillo de blindaje con escudos.
    Fortress,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Common => "CAZA",
            Class::Lancer => "LANCERO",
            Class::Bomber => "MORTERO",
            Class::Sapper => "MINADOR",
            Class::Medic => "MÉDICO",
            Class::Nest => "NIDO",
            Class::Hydra => "HIDRA",
            Class::Serpent => "SERPIENTE",
            Class::Fortress => "FORTALEZA",
        }
    }

    /// Consejo que se muestra la primera vez que aparece en la partida.
    pub fn tip(self) -> &'static str {
        match self {
            Class::Common => "",
            Class::Lancer => "SAL DE SU LÍNEA CUANDO PARPADEE",
            Class::Bomber => "SUS ORBES SON LENTOS: PASA ENTRE ELLOS",
            Class::Sapper => "DISPÁRALE A LAS MINAS: TAMBIÉN LOS DAÑAN",
            Class::Medic => "DERRÍBALO PRIMERO: REPARA A LOS DEMÁS",
            Class::Nest => "ROMPE LOS HANGARES PARA CORTAR LOS DRONES",
            Class::Hydra => "AL MORIR SE DIVIDE EN VARIAS",
            Class::Serpent => "CÓRTALA POR LA MITAD",
            Class::Fortress => "ROMPE EL ESCUDO ANTES QUE EL NÚCLEO",
        }
    }

    /// La pieza que nunca puede faltarle.
    fn signature(self) -> Option<Part> {
        match self {
            Class::Lancer => Some(Part::Lance),
            Class::Bomber => Some(Part::Mortar),
            Class::Sapper => Some(Part::Layer),
            Class::Medic => Some(Part::Mender),
            Class::Nest => Some(Part::Hangar),
            Class::Fortress => Some(Part::Shield),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Recipe {
    class: Class,
    boss: bool,
    tier: f32,
}

fn pick_part(depth: u32, max_depth: u32, can_branch: bool, rc: &Recipe) -> Part {
    let (boss, tier) = (rc.boss, rc.tier);
    // los jefes siguen ramificándose hasta cerca del último nivel y terminan en torretas
    if boss && can_branch && depth + 1 < max_depth {
        return Part::Armor;
    }
    let is = |c: Class, w: f32| if rc.class == c { w } else { 0.0 };
    let table = [
        (
            Part::Armor,
            if can_branch { 36.0 } else { 10.0 } + is(Class::Hydra, 40.0) + is(Class::Fortress, 24.0),
        ),
        (Part::Turret, 20.0 + tier * 2.0 + if boss { 14.0 } else { 0.0 }),
        (Part::Spike, if boss { 12.0 } else { 18.0 }),
        (Part::Thruster, if boss { 5.0 } else { 14.0 }),
        (
            Part::Shield,
            if tier >= 1.0 || boss { 6.0 } else { 0.0 } + is(Class::Fortress, 6.0),
        ),
        (
            Part::Hangar,
            if (tier >= 1.5 || boss) && depth <= 2 { 5.0 } else { 0.0 } + is(Class::Nest, 34.0),
        ),
        (
            Part::Lance,
            is(Class::Lancer, 30.0)
                + if boss {
                    9.0
                } else if tier >= 2.2 {
                    3.0
                } else {
                    0.0
                },
        ),
        (
            Part::Mortar,
            is(Class::Bomber, 34.0)
                + is(Class::Fortress, 16.0)
                + if boss {
                    10.0
                } else if tier >= 1.8 {
                    4.0
                } else {
                    0.0
                },
        ),
        (Part::Mender, is(Class::Medic, 26.0) + if boss { 3.0 } else { 0.0 }),
        (Part::Layer, is(Class::Sapper, 30.0)),
    ];
    let total: f32 = table.iter().map(|t| t.1).sum();
    let mut x = gen_range(0.0, total);
    for (p, w) in table {
        if x < w {
            return p;
        }
        x -= w;
    }
    Part::Spike
}

pub fn part_radius(p: Part, depth: u32, boss: bool) -> f32 {
    let big = boss && depth <= 2;
    match p {
        Part::Hangar | Part::Cargo => 6.0,
        Part::Shield => 3.0,
        Part::Lance | Part::Mortar | Part::Mender | Part::Layer => 4.5,
        Part::Spike => {
            if depth >= 3 {
                3.0
            } else {
                4.5
            }
        }
        _ if big => 6.0,
        _ if depth >= 3 => 3.0,
        _ => 4.5,
    }
}

/// Genera las hijas de una pieza de radio `parent_r`. `copies` es cuántas veces se va a
/// repetir esta rama por la simetría de los niveles de arriba: así el presupuesto de piezas
/// se descuenta bien aunque la rama se genere una sola vez.
#[allow(clippy::too_many_arguments)]
fn grow(
    parent_r: f32,
    depth: u32,
    max_depth: u32,
    arms: u32,
    layout: Layout,
    copies: i32,
    budget: &mut i32,
    rc: &Recipe,
) -> Vec<Module> {
    let cost = copies * arms as i32;
    if arms == 0 || depth > max_depth || *budget < cost {
        return Vec::new();
    }
    *budget -= cost;
    let can_branch = depth < max_depth && *budget >= cost * 2;
    let part = pick_part(depth, max_depth, can_branch, rc);
    let r = part_radius(part, depth, rc.boss);
    let mut tpl = Module::new(part, r);
    tpl.dist = parent_r + r + 1.0;
    if part == Part::Armor && can_branch {
        let (n, lay) = match gen_range(0, 10) {
            0..=3 => (1, Layout::Straight),
            4..=8 => (2, Layout::Mirror(gen_range(0.55, 1.15))),
            _ => (3, Layout::Fan(gen_range(0.7, 1.0))),
        };
        // recursión: la rama sigue creciendo un nivel más abajo
        tpl.children = grow(r, depth + 1, max_depth, n, lay, cost, budget, rc);
    }
    (0..arms)
        .map(|k| {
            let mut m = if matches!(layout, Layout::Mirror(_)) && k == 1 {
                tpl.mirrored()
            } else {
                tpl.clone()
            };
            m.mount = layout_angle(layout, k, arms);
            m
        })
        .collect()
}

/// Crea una nave común. `tier` sube con el avance: más piezas y árboles más profundos.
pub fn generate(tier: f32, boss: bool) -> (Module, u32) {
    forge(Class::Common, tier, boss)
}

/// Crea una nave de la clase pedida.
pub fn forge(class: Class, tier: f32, boss: bool) -> (Module, u32) {
    if class == Class::Serpent {
        return (serpent(tier), 1);
    }
    let extra = match class {
        Class::Hydra => 6.0,
        Class::Fortress => 10.0,
        Class::Nest => 3.0,
        _ => 0.0,
    };
    let max_depth = if boss {
        4
    } else {
        let floor = if matches!(class, Class::Hydra | Class::Fortress) {
            2.0
        } else {
            1.0
        };
        (1.0 + tier * 0.6).floor().clamp(floor, 4.0) as u32
    };
    let mut budget: i32 = if boss {
        44 + (tier * 4.0) as i32
    } else {
        2 + (tier * 2.6 + extra) as i32 + gen_range(0, 4)
    };
    let sym = match class {
        _ if boss => [3, 4, 5, 6][gen_range(0, 4)],
        Class::Hydra => [3, 3, 4][gen_range(0, 3)],
        Class::Fortress => [4, 6][gen_range(0, 2)],
        Class::Lancer | Class::Bomber => [1, 2, 2, 3][gen_range(0, 4)],
        Class::Medic | Class::Sapper => [2, 2, 3][gen_range(0, 3)],
        _ => match gen_range(0, 20) {
            0..=3 => 1,
            4..=10 => 2,
            11..=15 => 3,
            16..=18 => 4,
            _ => 6,
        },
    };
    let core_r = if boss {
        9.0
    } else if budget > 9 {
        6.0
    } else {
        4.5
    };
    let rc = Recipe { class, boss, tier };
    let mut root = Module::new(Part::Core, core_r);
    root.hp *= if boss { 7.0 } else { 1.0 + tier * 0.25 };
    root.max_hp = root.hp;
    let phase = if gen_range(0, 2) == 0 { 0.0 } else { PI / sym as f32 };
    budget = budget.max(sym as i32);
    root.children = grow(core_r, 1, max_depth, sym, Layout::Radial(phase), 1, &mut budget, &rc);
    // la pieza que define a la clase no puede faltar
    if let Some(p) = class.signature() {
        if !boss && !has_part(&root, p) {
            for (k, arm) in root.children.iter_mut().enumerate() {
                if sym <= 3 || k % 2 == 0 {
                    sign_tip(arm, p, core_r);
                }
            }
        }
    }
    let sway = match class {
        Class::Hydra => 0.3,
        _ if boss => 0.16,
        _ => 0.1,
    };
    root.settle(0, &mut 0, sway);
    (root, sym)
}

pub fn has_part(m: &Module, p: Part) -> bool {
    m.part == p || m.children.iter().any(|c| has_part(c, p))
}

/// Cambia la última pieza de una rama por `p`.
fn sign_tip(m: &mut Module, p: Part, parent_r: f32) {
    let r = m.r;
    if let Some(c) = m.children.last_mut() {
        sign_tip(c, p, r);
        return;
    }
    let mut n = Module::new(p, part_radius(p, 1, false));
    n.mount = m.mount;
    n.dist = parent_r + n.r + 1.0;
    *m = n;
}

/// Un par de piezas iguales a los costados (aletas, mandíbulas).
fn pair(part: Part, r: f32, parent_r: f32, angle: f32) -> [Module; 2] {
    let mut a = Module::new(part, r);
    a.mount = angle;
    a.dist = parent_r + r + 0.5;
    let b = a.mirrored();
    [a, b]
}

/// Hilera articulada: cada segmento se cuelga del anterior y se llama a sí mismo.
fn chain(k: u32, n: u32, parent_r: f32, tier: f32) -> Module {
    let r = if k < 2 {
        6.0
    } else if k * 3 < n * 2 {
        4.5
    } else {
        3.0
    };
    let mut m = Module::new(Part::Armor, r);
    m.hp *= 1.3;
    m.max_hp = m.hp;
    m.dist = parent_r + r - 0.5;
    m.sway = 0.34;
    m.phase = -(k as f32) * 0.8;
    if k % 3 == 1 && r > 3.0 {
        let fin = if tier >= 1.4 && gen_range(0, 3) == 0 {
            Part::Mortar
        } else {
            Part::Turret
        };
        m.children.extend(pair(fin, 4.5, r, 1.6));
    } else if k % 3 == 2 && r > 3.0 {
        m.children.extend(pair(Part::Spike, 3.0, r, 1.9));
    }
    if k + 1 < n {
        m.children.push(chain(k + 1, n, r, tier));
    } else {
        let mut tail = Module::new(Part::Spike, 3.0);
        tail.dist = r + 3.0;
        m.children.push(tail);
    }
    m
}

fn serpent(tier: f32) -> Module {
    let mut head = Module::new(Part::Core, 6.0);
    head.hp *= 1.6 + tier * 0.4;
    head.max_hp = head.hp;
    head.children.extend(pair(Part::Spike, 4.5, 6.0, 0.55));
    let n = (6.0 + tier * 1.3).min(13.0) as u32;
    let mut body = chain(0, n, 6.0, tier);
    body.mount = PI;
    head.children.push(body);
    head.settle(0, &mut 0, 0.0);
    // `settle` tomó el ángulo de montaje como reposo; el cuello casi no se dobla
    if let Some(b) = head.children.last_mut() {
        b.sway = 0.12;
    }
    head
}

/// Tren minero: la locomotora y una hilera rígida de vagones. Romper uno suelta los de atrás.
pub fn train(tier: f32) -> Module {
    fn wagon(k: u32, n: u32, parent_r: f32) -> Module {
        let part = match k % 4 {
            0 => Part::Armor,
            1 | 3 => Part::Cargo,
            _ => Part::Hangar,
        };
        let mut m = Module::new(part, 6.0);
        m.hp *= 1.8;
        m.max_hp = m.hp;
        m.dist = parent_r + 7.5;
        if part == Part::Armor {
            m.children.extend(pair(Part::Turret, 4.5, 6.0, 1.57));
        }
        if k + 1 < n {
            m.children.push(wagon(k + 1, n, 6.0));
        }
        m
    }
    let mut loco = Module::new(Part::Core, 9.0);
    loco.hp = 26.0 + tier * 6.0;
    loco.max_hp = loco.hp;
    loco.children.extend(pair(Part::Thruster, 4.5, 9.0, 2.2));
    let mut nose = Module::new(Part::Spike, 6.0);
    nose.dist = 14.0;
    loco.children.push(nose);
    let mut first = wagon(0, (7.0 + tier) as u32, 9.0);
    first.mount = PI;
    loco.children.push(first);
    loco.settle(0, &mut 0, 0.0);
    loco
}

/// Una nave tan grande que cabe un nivel entero en su núcleo. `depth` es cuántas naves la
/// contienen ya: cada una es más chica que la anterior.
pub fn colossus(tier: f32, depth: u32) -> Module {
    let k = [1.0, 0.86, 0.74][depth.min(2) as usize];
    let core = 36.0 * k;
    let mut root = Module::new(Part::Core, core);
    root.hp = (58.0 + tier * 13.0) * k;
    root.max_hp = root.hp;
    let arms = [6u32, 5, 4][depth.min(2) as usize];
    for i in 0..arms {
        let mut plate = Module::new(Part::Armor, 14.0 * k);
        plate.hp = (11.0 + tier * 3.0) * k;
        plate.max_hp = plate.hp;
        plate.mount = i as f32 * TAU / arms as f32 + 0.3;
        plate.dist = core + 14.0 * k - 2.0;
        // en la punta de cada placa, un arma distinta; a los lados, torretas
        let tip = [Part::Mortar, Part::Lance, Part::Hangar][i as usize % 3];
        let mut w = Module::new(tip, 9.0);
        w.hp *= 1.0 + tier * 0.3;
        w.max_hp = w.hp;
        w.dist = 14.0 * k + 8.0;
        let mut side = pair(Part::Turret, 6.0, 14.0 * k, 1.1);
        for t in side.iter_mut() {
            t.hp *= 1.0 + tier * 0.2;
            t.max_hp = t.hp;
        }
        plate.children.push(w);
        plate.children.extend(side);
        root.children.push(plate);
    }
    root.settle(0, &mut 0, 0.05);
    root
}

/// Dron pequeño que sale de los hangares: la misma generación, con poquísimo presupuesto.
pub fn drone() -> Module {
    let mut root = Module::new(Part::Core, 3.0);
    let mut budget = gen_range(1, 4);
    let arms = gen_range(1, 4) as u32;
    let rc = Recipe {
        class: Class::Common,
        boss: false,
        tier: 0.0,
    };
    root.children = grow(3.0, 1, 1, arms, Layout::Radial(0.0), 1, &mut budget, &rc);
    for c in root.children.iter_mut() {
        c.r = 3.0;
        c.dist = 7.0;
        c.hp = 1.0;
        c.max_hp = 1.0;
    }
    root.settle(0, &mut 0, 0.0);
    root
}

// ───────────────────────────── la nave ─────────────────────────────

pub struct Ship {
    pub root: Module,
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub spin: f32,
    pub theme: Theme,
    pub class: Class,
    /// Plano original, para las naves que se regeneran.
    pub plan: Option<Box<Module>>,
    pub stats: Stats,
    pub reach: f32,
    pub spawn: f32,
    pub shield_flash: f32,
    pub boss: Option<String>,
    pub max_count: usize,
    pub drone: bool,
    pub dead: bool,
    pub docking: bool,
    /// 1 = sólida; por debajo de 0.5 es intangible (rasgo fantasma).
    pub fade: f32,
}

impl Ship {
    pub fn new(root: Module, class: Class, theme: Theme, pos: Vec2) -> Ship {
        let mut s = Ship {
            root,
            pos,
            vel: Vec2::ZERO,
            ang: gen_range(0.0, TAU),
            spin: gen_range(0.6, 1.4) * if gen_range(0, 2) == 0 { 1.0 } else { -1.0 },
            theme,
            class,
            plan: None,
            stats: Stats::default(),
            reach: 0.0,
            spawn: 0.8,
            shield_flash: 0.0,
            boss: None,
            max_count: 0,
            drone: false,
            dead: false,
            docking: false,
            fade: 1.0,
        };
        s.refresh();
        s.max_count = s.stats.count as usize;
        s.docking = s.root.docking();
        if s.stats.menders > 0 {
            s.plan = Some(Box::new(s.root.clone()));
        }
        s
    }

    /// Vuelve a colocar una pieza perdida según el plano (si lo tiene).
    pub fn regrow(&mut self) -> bool {
        let Some(plan) = self.plan.take() else { return false };
        let grew = self.root.regrow(&plan);
        self.plan = Some(plan);
        if grew {
            self.docking = true;
            self.refresh();
        }
        grew
    }

    pub fn solid(&self) -> bool {
        self.fade > 0.5
    }

    /// Recalcula estadísticas y tamaño después de perder piezas.
    pub fn refresh(&mut self) {
        let mut st = Stats::default();
        self.root.gather(0, &mut st);
        self.stats = st;
        self.reach = self.root.reach(Vec2::ZERO, 0.0);
    }

    pub fn speed(&self) -> f32 {
        let s = &self.stats;
        let base = if self.drone { 70.0 } else { 34.0 };
        ((base + 24.0 * s.thrusters as f32) / (1.0 + s.mass * 0.0022)).clamp(12.0, 125.0)
    }

    pub fn active(&self) -> bool {
        self.spawn <= 0.0
    }

    pub fn shielded(&self) -> bool {
        self.stats.shields > 0
    }

    pub fn draw(&self, atlas: &Atlas, look: &Look) {
        if look.mode == Paint::Normal {
            self.root.draw_struts(atlas, self.pos, self.ang, &look.beam());
        }
        self.root.draw(atlas, self.pos, self.ang, look);
    }
}

/// Nombres de jefe hechos con sílabas, también por recursión: cada sílaba puede pedir otra.
pub fn boss_name(depth: u32) -> String {
    const SYL: [&str; 14] = [
        "VOR", "KA", "ZETH", "OR", "MAL", "XAN", "TRI", "QUOR", "NEX", "UL", "DRA", "SIL", "OM", "RIX",
    ];
    let mut s = SYL[gen_range(0, SYL.len())].to_string();
    if depth < 2 || (depth < 4 && gen_range(0.0, 1.0) < 0.4) {
        s.push_str(&boss_name(depth + 1));
    }
    crate::linaje::polite(s)
}
