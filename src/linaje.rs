//! El linaje: naves que evolucionan contra ti durante la partida.
//!
//! Cada formación que aparece queda anotada con su árbol de piezas (su genoma) y va sumando
//! aptitud según cuánto te aprieta: golpes, roces y tiempo en pantalla. Al terminar un
//! escenario, las dos más aptas se cruzan (`cross`) y su cría muta (`mutate`). En el siguiente
//! escenario la cría vuela con el resto, y si también te cuesta, tendrá descendencia.
//!
//! El cruce trabaja sobre el árbol, de forma recursiva: o alterna los brazos de los dos
//! padres alrededor del núcleo, o injerta el brazo de uno en la punta del otro. Los nombres
//! también se heredan: la primera sílaba de una rama y la última de la otra.

use crate::gfx::*;
use crate::naves::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::TAU;

pub type GeneId = u16;

#[derive(Clone)]
pub struct Genome {
    pub id: GeneId,
    pub name: String,
    pub root: Module,
    pub class: Class,
    /// 0 = fundadora (generada por el azar), 1 en adelante = cría.
    pub gen: u32,
    pub parents: Option<(GeneId, GeneId)>,
    pub theme: Theme,
    /// Qué te hizo.
    pub hits: u32,
    pub grazes: u32,
    pub air: f32,
    /// Cuántas naves suyas volaron.
    pub ships: u32,
    pub killed: u32,
    /// Cuánto sabe apartarse de las trampas (0..1) y cuántas cayeron en una.
    pub wary: f32,
    pub burned: u32,
}

impl Genome {
    /// Aptitud por nave: un golpe vale mucho más que rondar por ahí.
    pub fn fitness(&self) -> f32 {
        let n = (self.ships as f32).max(1.0).sqrt();
        (self.hits as f32 * 10.0 + self.grazes as f32 * 0.7 + self.air * 0.05) / n
    }
}

#[derive(Default)]
pub struct Linaje {
    /// Todas las naves con historia: vivas, muertas y crías.
    pub all: Vec<Genome>,
    /// Las que nacieron en el último cruce y vuelan ahora.
    pub alive: Vec<GeneId>,
    /// Fundadoras de este escenario (compiten por reproducirse).
    pool: Vec<GeneId>,
    next: GeneId,
    pub generation: u32,
}

/// Un cruce, para mostrarlo entre escenarios.
pub struct Birth {
    pub a: Genome,
    pub b: Genome,
    pub child: Genome,
}

impl Linaje {
    pub fn get(&self, id: GeneId) -> Option<&Genome> {
        self.all.iter().find(|g| g.id == id)
    }

    fn get_mut(&mut self, id: GeneId) -> Option<&mut Genome> {
        self.all.iter_mut().find(|g| g.id == id)
    }

    fn add(&mut self, mut g: Genome) -> GeneId {
        self.next += 1;
        g.id = self.next;
        self.all.push(g);
        self.next
    }

    /// Anota una nave recién generada. Devuelve su número para seguirle la pista.
    pub fn enroll(&mut self, root: &Module, class: Class, theme: Theme, ships: u32) -> GeneId {
        // las fundadoras que no dejaron huella se olvidan
        if self.all.len() > 120 {
            let keep: Vec<GeneId> = self.kept();
            self.all.retain(|g| keep.contains(&g.id));
            self.pool.retain(|id| keep.contains(id));
        }
        let id = self.add(Genome {
            id: 0,
            name: syllables(2),
            root: root.clone(),
            class,
            gen: 0,
            parents: None,
            theme,
            hits: 0,
            grazes: 0,
            air: 0.0,
            ships,
            killed: 0,
            wary: gen_range(0.0, 0.22),
            burned: 0,
        });
        self.pool.push(id);
        id
    }

    /// Las que tienen que quedarse: crías, sus ancestros y las candidatas de este escenario.
    fn kept(&self) -> Vec<GeneId> {
        let mut v: Vec<GeneId> = self.pool.clone();
        v.extend(self.alive.iter());
        for g in self.all.iter().filter(|g| g.gen > 0) {
            v.push(g.id);
            if let Some((a, b)) = g.parents {
                v.push(a);
                v.push(b);
            }
        }
        v
    }

    pub fn credit(&mut self, id: GeneId, hits: u32, grazes: u32, air: f32) {
        if id == 0 {
            return;
        }
        if let Some(g) = self.get_mut(id) {
            g.hits += hits;
            g.grazes += grazes;
            g.air += air;
        }
    }

    pub fn flew(&mut self, id: GeneId, n: u32) {
        if let Some(g) = self.get_mut(id) {
            g.ships += n;
        }
    }

    /// Una de las suyas se rearmó contra ti: sus crías salen de la forma nueva.
    pub fn taught(&mut self, id: GeneId, root: &Module) {
        if let Some(g) = self.get_mut(id) {
            g.root = root.clone();
            fresh(&mut g.root);
            g.hits += 1;
        }
    }

    pub fn fell(&mut self, id: GeneId) {
        if id != 0 {
            if let Some(g) = self.get_mut(id) {
                g.killed += 1;
            }
        }
    }

    /// Una de las suyas cayó en una trampa: sus crías lo van a saber.
    pub fn burn(&mut self, id: GeneId) {
        if id != 0 {
            if let Some(g) = self.get_mut(id) {
                g.burned += 1;
            }
        }
    }

    /// La más apta de toda la partida (el jefe final lleva sus piezas).
    pub fn champion(&self) -> Option<&Genome> {
        self.all.iter().max_by(|a, b| {
            let k = |g: &Genome| g.fitness() * (1.0 + 0.25 * g.gen as f32);
            k(a).total_cmp(&k(b))
        })
    }

    /// Termina el escenario: se cruzan las más aptas. `size` limita las piezas de las crías.
    pub fn breed(&mut self, size: u32) -> Option<Birth> {
        let mut c: Vec<GeneId> = self.pool.iter().chain(&self.alive).copied().collect();
        let fit = |s: &Linaje, id: GeneId| s.get(id).map_or(0.0, |g| g.fitness());
        c.sort_by(|a, b| fit(self, *b).total_cmp(&fit(self, *a)));
        c.dedup();
        if c.len() < 2 {
            return None;
        }
        self.generation += 1;
        let pairs = [(0usize, 1usize), (0, 2), (1, 2)];
        let mut born = Vec::new();
        let mut first = None;
        for (i, j) in pairs {
            let (Some(a), Some(b)) = (c.get(i), c.get(j)) else {
                continue;
            };
            let (Some(a), Some(b)) = (self.get(*a).cloned(), self.get(*b).cloned()) else {
                continue;
            };
            let child = cross(&a, &b, size, self.generation);
            let id = self.add(child);
            born.push(id);
            if first.is_none() {
                first = Some(Birth {
                    a,
                    b,
                    child: self.get(id).cloned()?,
                });
            }
        }
        self.alive = born;
        self.pool.clear();
        first
    }
}

/// Sílabas al azar, por recursión.
fn syllables(n: u32) -> String {
    const S: [&str; 16] = [
        "VOR", "KA", "ZETH", "OR", "MAL", "XAN", "TRI", "QUOR", "NEX", "UL", "DRA", "SIL", "OM", "RIX", "LU", "VEN",
    ];
    let s = S[gen_range(0, S.len())].to_string();
    if n <= 1 {
        s
    } else {
        polite(s + &syllables(n - 1))
    }
}

/// Hay sílabas que juntas suenan a otra cosa.
pub fn polite(s: String) -> String {
    s.replace("KAKA", "KADRA")
}

/// El nombre de la cría: el principio de una madre y el final de la otra.
fn blend(a: &str, b: &str) -> String {
    let ca: Vec<char> = a.chars().collect();
    let cb: Vec<char> = b.chars().collect();
    let head = ca.len().div_ceil(2).clamp(2, 4);
    let tail = (cb.len() / 2).clamp(2, 4);
    let mut s: String = ca[..head.min(ca.len())].iter().collect();
    s.extend(&cb[cb.len().saturating_sub(tail)..]);
    polite(s)
}

// ───────────────────────────── herencia ─────────────────────────────

fn count(m: &Module) -> u32 {
    1 + m.children.iter().map(count).sum::<u32>()
}

/// Quita hojas, de afuera hacia adentro, hasta que la rama quepa en `max` piezas.
fn prune(m: &mut Module, max: u32) {
    while count(m) > max && !m.children.is_empty() {
        drop_leaf(m);
    }
}

fn drop_leaf(m: &mut Module) {
    let Some(i) = (0..m.children.len()).max_by_key(|&i| height(&m.children[i])) else {
        return;
    };
    if m.children[i].children.is_empty() {
        m.children.remove(i);
    } else {
        drop_leaf(&mut m.children[i]);
    }
}

fn height(m: &Module) -> u32 {
    1 + m.children.iter().map(height).max().unwrap_or(0)
}

/// Corta todo lo que pase de `h` niveles: brazos cortos y anchos, no antenas.
fn shorten(m: &mut Module, h: u32) {
    if h <= 1 {
        m.children.clear();
    }
    for c in m.children.iter_mut() {
        shorten(c, h - 1);
    }
}

/// Vuelve a encajar la rama: distancias y vida según el tamaño de cada pieza.
fn refit(m: &mut Module, parent_r: f32) {
    m.dist = parent_r + m.r + 1.0;
    m.mount = if m.base != 0.0 { m.base } else { m.mount };
    m.facing = 0.0;
    m.hp = m.part.hp() * (m.r / 4.5).max(0.7);
    m.max_hp = m.hp;
    m.hit = 0.0;
    m.aim_t = 0.0;
    m.dock = 1.0;
    m.cd = gen_range(0.8, 2.8);
    let r = m.r;
    for c in m.children.iter_mut() {
        refit(c, r);
    }
}

/// Una nave que ya peleó, como recién salida: vida completa y todas las piezas en su sitio.
fn fresh(m: &mut Module) {
    m.hp = m.part.hp() * (m.r / 4.5).max(0.7);
    m.max_hp = m.hp;
    m.hit = 0.0;
    m.aim_t = 0.0;
    m.dock = 1.0;
    for c in m.children.iter_mut() {
        fresh(c);
    }
}

/// Un brazo representativo del genoma, listo para copiar.
fn arm(g: &Genome) -> Module {
    let best = g
        .root
        .children
        .iter()
        .max_by_key(|c| count(c))
        .cloned()
        .unwrap_or_else(|| Module::new(Part::Turret, 4.5));
    let mut a = best;
    // las serpientes son una cadena larguísima: se hereda solo el tramo del cuello
    prune(&mut a, 7);
    a.sway = 0.0;
    a.phase = 0.0;
    a
}

/// Injerta `b` en la punta más lejana de `a`.
fn graft(a: &mut Module, b: &Module) {
    if let Some(i) = (0..a.children.len()).max_by_key(|&i| height(&a.children[i])) {
        graft(&mut a.children[i], b);
        return;
    }
    if a.part != Part::Armor {
        // la punta pasa a ser estructura para sostener lo que viene
        a.part = Part::Armor;
        a.r = part_radius(Part::Armor, 2, false);
    }
    let mut t = b.clone();
    t.mount = 0.0;
    t.base = 0.0;
    a.children.push(t);
}

/// Piezas a las que puede mutar una punta.
const TIPS: [Part; 8] = [
    Part::Turret,
    Part::Lance,
    Part::Mortar,
    Part::Shield,
    Part::Spike,
    Part::Thruster,
    Part::Layer,
    Part::Hangar,
];

fn leaves(m: &Module) -> u32 {
    if m.children.is_empty() {
        1
    } else {
        m.children.iter().map(leaves).sum()
    }
}

fn nth_leaf<'a>(m: &'a mut Module, n: &mut u32) -> Option<&'a mut Module> {
    if m.children.is_empty() {
        if *n == 0 {
            return Some(m);
        }
        *n -= 1;
        return None;
    }
    for c in m.children.iter_mut() {
        if let Some(x) = nth_leaf(c, n) {
            return Some(x);
        }
    }
    None
}

/// Un cambio al azar en el brazo: otra pieza en una punta, o dos ramas nuevas.
fn mutate(m: &mut Module) {
    let mut n = gen_range(0, leaves(m));
    let Some(tip) = nth_leaf(m, &mut n) else { return };
    if gen_range(0, 3) == 0 {
        tip.part = Part::Armor;
        tip.r = part_radius(Part::Armor, 2, false);
        let p = TIPS[gen_range(0, 5)];
        let mut a = Module::new(p, part_radius(p, 2, false));
        a.mount = gen_range(0.5, 1.0);
        a.base = a.mount;
        let mut b = a.mirrored();
        b.base = b.mount;
        tip.children = vec![a, b];
    } else {
        let p = TIPS[gen_range(0, TIPS.len())];
        tip.part = p;
        tip.r = part_radius(p, 2, false);
    }
}

fn cross(a: &Genome, b: &Genome, size: u32, gen: u32) -> Genome {
    let (mut aa, mut ab) = (arm(a), arm(b));
    let sym_of = |g: &Genome| g.root.children.len().clamp(2, 6);
    let sym = if gen_range(0, 2) == 0 { sym_of(a) } else { sym_of(b) };
    // cuántas mutaciones: más con cada generación
    for _ in 0..(1 + gen / 2).min(3) {
        if gen_range(0, 2) == 0 {
            mutate(&mut aa);
        } else {
            mutate(&mut ab);
        }
    }
    let mut root = Module::new(Part::Core, 6.0);
    let alternate = sym % 2 == 0 && sym >= 2 && gen_range(0, 3) != 0;
    let each = (size.saturating_sub(1) / sym as u32).max(1);
    if alternate {
        // brazos de una madre y de la otra, intercalados
        prune(&mut aa, each + 1);
        prune(&mut ab, each.max(1));
        for k in 0..sym {
            let mut m = if k % 2 == 0 { aa.clone() } else { ab.clone() };
            m.mount = k as f32 * TAU / sym as f32;
            m.base = m.mount;
            root.children.push(m);
        }
    } else {
        // el brazo de una crece en la punta del brazo de la otra
        prune(&mut aa, (each / 2).max(1));
        graft(&mut aa, &ab);
        prune(&mut aa, each.max(2));
        for k in 0..sym {
            let mut m = aa.clone();
            m.mount = k as f32 * TAU / sym as f32;
            m.base = m.mount;
            root.children.push(m);
        }
    }
    for c in root.children.iter_mut() {
        shorten(c, 4);
        refit(c, 6.0);
    }
    // una cría desarmada no asusta a nadie
    let armed = [Part::Turret, Part::Lance, Part::Mortar, Part::Hangar, Part::Layer]
        .iter()
        .any(|p| has_part(&root, *p));
    if !armed {
        for (k, c) in root.children.iter_mut().enumerate() {
            if k % 2 == 0 || sym < 4 {
                let mut n = 0;
                if let Some(t) = nth_leaf(c, &mut n) {
                    t.part = Part::Turret;
                    t.r = part_radius(Part::Turret, 2, false);
                }
            }
            refit(c, 6.0);
        }
    }
    root.hp *= 1.5 + 0.3 * gen as f32;
    root.max_hp = root.hp;
    root.settle(0, &mut 0, 0.14);
    Genome {
        id: 0,
        name: blend(&a.name, &b.name),
        root,
        class: Class::Common,
        gen,
        parents: Some((a.id, b.id)),
        theme: kin_theme(),
        hits: 0,
        grazes: 0,
        air: 0.0,
        ships: 0,
        killed: 0,
        wary: ((a.wary + b.wary) * 0.5
            + if a.burned + b.burned > 0 {
                0.14 + 0.04 * (a.burned + b.burned).min(6) as f32
            } else {
                0.0
            }
            + gen_range(-0.06, 0.08))
        .clamp(0.0, 0.95),
        burned: 0,
    }
}

/// Los colores del linaje: siempre los mismos, para reconocerlo de lejos.
pub fn kin_theme() -> Theme {
    Theme {
        ramp: Ramp::Magenta,
        hull: pal(30),
        accent: pal(28),
    }
}

/// Un brazo del genoma repetido `n` veces, para que el jefe final lo lleve puesto.
pub fn trophy(g: &Genome, max: u32) -> Module {
    let mut a = arm(g);
    prune(&mut a, max);
    a
}

/// Vuelve a encajar un brazo en un núcleo de radio `r`.
pub fn fit_arm(m: &mut Module, r: f32) {
    refit(m, r);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touching(m: &Module) -> bool {
        m.children
            .iter()
            .all(|c| (c.dist - (m.r + c.r + 1.0)).abs() < 0.01 && touching(c))
    }

    #[test]
    fn las_crias_son_naves_validas() {
        macroquad::rand::srand(99);
        for k in 0..400 {
            let class = [
                Class::Common,
                Class::Lancer,
                Class::Serpent,
                Class::Hydra,
                Class::Fortress,
                Class::Nest,
            ];
            let mut l = Linaje::default();
            for i in 0..5 {
                let (root, _) = forge(class[(k + i) % class.len()], 1.0 + i as f32, false);
                let id = l.enroll(&root, class[(k + i) % class.len()], Theme::random(), 3);
                l.credit(id, i as u32, 3, 4.0);
            }
            let size = 8 + (k % 20) as u32;
            for _ in 0..4 {
                let b = l.breed(size).expect("hay madres de sobra");
                let c = &b.child;
                assert!(touching(&c.root));
                let n = count(&c.root);
                assert!((3..=size + 14).contains(&n), "{n} piezas con límite {size}");
                assert!(c.root.reach(Vec2::ZERO, 0.0) < 90.0);
                assert!(c.name.len() >= 4);
                for id in l.alive.clone() {
                    l.flew(id, 2);
                    l.credit(id, 1, 5, 10.0);
                }
            }
            assert_eq!(l.generation, 4);
        }
    }

    #[test]
    fn se_reproduce_la_que_mas_golpea() {
        macroquad::rand::srand(5);
        let mut l = Linaje::default();
        let ids: Vec<GeneId> = (0..6)
            .map(|_| l.enroll(&generate(2.0, false).0, Class::Common, Theme::random(), 1))
            .collect();
        l.credit(ids[4], 3, 0, 1.0);
        l.credit(ids[1], 1, 2, 1.0);
        let b = l.breed(16).unwrap();
        assert_eq!((b.a.id, b.b.id), (ids[4], ids[1]));
    }
}
