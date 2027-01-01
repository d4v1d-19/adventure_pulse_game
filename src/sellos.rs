//! Los sellos del Corazón.
//!
//! No basta con que él te conozca: su puerta tiene sellos, y cada uno lo guarda un jefe. En la
//! primera vuelta hay uno por lugar, once: nadie llega al Corazón sin haberlos enfrentado a todos.
//! En las que siguen son cuatro: los tres definitivos y el Prisma. Las rutas siempre ofrecen al
//! menos uno de los que faltan; si los vas dejando para después, llega un punto en que ya solo
//! quedan ellos.

use crate::dibujo::frame;
use crate::forja::{plan, BossKind};
use crate::gfx::*;
use crate::iconos::{self, draw_icon, Icon};
use crate::jefes::Mutation;
use crate::juego::*;
use crate::pulsar::Husk;
use crate::sonido::Sfx;
use crate::ultimos::Last;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seal {
    /// El jefe de un lugar.
    Place(Zone),
    Last(Last),
}

const FIRST: [Seal; 11] = [
    Seal::Place(Zone::Rust),
    Seal::Place(Zone::Coral),
    Seal::Place(Zone::Station),
    Seal::Place(Zone::Crystal),
    Seal::Place(Zone::Corona),
    Seal::Place(Zone::Sea),
    Seal::Place(Zone::City),
    Seal::Place(Zone::Eden),
    Seal::Place(Zone::Wild),
    Seal::Place(Zone::Nova),
    Seal::Place(Zone::Hole),
];
const AFTER: [Seal; 4] = [
    Seal::Last(Last::Medusa),
    Seal::Last(Last::Core),
    Seal::Last(Last::Digger),
    Seal::Place(Zone::Crystal),
];

impl Seal {
    pub fn name(self) -> &'static str {
        match self {
            Seal::Place(Zone::Nova) => "LA SUPERNOVA",
            Seal::Place(Zone::Wild) => "SU INVENTO",
            Seal::Place(z) => z.boss_name(),
            Seal::Last(l) => l.short(),
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Seal::Place(Zone::Rust) => &iconos::DRILL,
            Seal::Place(Zone::Coral) => &iconos::JELLY,
            Seal::Place(Zone::Station) => &iconos::EYE,
            Seal::Place(Zone::Crystal) => &iconos::U_GLARE,
            Seal::Place(Zone::Corona) => &iconos::FLAME,
            Seal::Place(Zone::Sea) => &iconos::U_HYDRA,
            Seal::Place(Zone::City) => &iconos::U_DRAGON,
            Seal::Place(Zone::Eden) => &iconos::U_THORNS,
            Seal::Place(Zone::Nova) => &iconos::U_NOVA,
            Seal::Place(Zone::Hole) => &iconos::U_HOLE,
            Seal::Place(_) => &iconos::STITCH,
            Seal::Last(l) => l.icon(),
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Seal::Place(Zone::Sea | Zone::Eden) => Ramp::Lime,
            Seal::Place(Zone::Crystal | Zone::Hole) => Ramp::Magenta,
            Seal::Place(Zone::Nova) => Ramp::Fire,
            Seal::Place(Zone::Wild) => Ramp::Red,
            Seal::Place(z) => z.ramp(),
            Seal::Last(l) => l.ramp(),
        }
    }

    /// Quién lo guarda.
    fn keeper(self) -> BossKind {
        match self {
            Seal::Place(z @ (Zone::Sea | Zone::City | Zone::Eden | Zone::Crystal)) => BossKind::Titan(z),
            Seal::Place(Zone::Nova) => BossKind::Husk(Husk::Pulsar),
            Seal::Place(Zone::Hole) => BossKind::Maw,
            Seal::Place(Zone::Wild) => BossKind::Fused(Zone::Rust, Zone::Coral),
            Seal::Place(z) => BossKind::Known(z, Mutation::None),
            Seal::Last(l) => BossKind::Last(l),
        }
    }

    /// Con qué poder se le cae la coraza a quien lo guarda.
    pub fn fear(self) -> Option<crate::definitivas::Ult> {
        crate::poderes::fears(self.keeper())
    }

    /// Cuál se rompe cuando cae el jefe de `zone`.
    pub fn at(zone: Zone, kind: BossKind, lap: u32) -> Option<Seal> {
        let s = match kind {
            BossKind::Last(l) => Seal::Last(l),
            _ if zone == Zone::Heart => return None,
            _ => Seal::Place(zone),
        };
        seals(lap).contains(&s).then_some(s)
    }

    /// El escenario donde espera.
    fn zone(self) -> Zone {
        match self {
            Seal::Place(z) => z,
            Seal::Last(l) => l.zone(),
        }
    }
}

/// Los de esta vuelta.
pub fn seals(lap: u32) -> &'static [Seal] {
    if lap == 0 {
        &FIRST
    } else {
        &AFTER
    }
}

/// Lo que hay que saber para poner la mesa.
pub struct Table<'a> {
    pub visited: &'a [Zone],
    /// Escenarios superados en toda la partida.
    pub total: u32,
    /// El expediente está completo.
    pub known: bool,
    pub lap: u32,
    /// Los sellos que faltan.
    pub missing: &'a [Seal],
}

fn heart(total: u32) -> Route {
    Route {
        zone: Zone::Heart,
        modi: Modifier::Fury,
        boss: plan(Zone::Heart, total, false, 0),
    }
}

fn deal(out: &[Route]) -> Modifier {
    loop {
        let m = Modifier::random();
        if out.iter().all(|r| r.modi != m) {
            return m;
        }
    }
}

/// La primera vuelta pasa por todos los lugares, en el orden que quieras. La supernova y el
/// agujero negro nunca salen de primeros: se abren más adelante y entonces siguen en la mesa
/// mientras no hayas ido. Lo mismo el mundo que inventa el Corazón. Cuando ya no queda ninguno,
/// la única ruta es él.
fn tour(t: &Table) -> Vec<Route> {
    let n = t.visited.len();
    let left = |z: &Zone| !t.visited.contains(z);
    let mut plain: Vec<Zone> = ZONES.iter().copied().filter(left).collect();
    shuffle(&mut plain);
    let rare: Vec<Zone> = unlock(t.lap)
        .into_iter()
        .filter(|(z, k)| n >= *k && left(z))
        .map(|(z, _)| z)
        .collect();
    let room = if rare.len() > 1 { 1 } else { 2 };
    let mut out: Vec<Route> = Vec::new();
    while out.len() < room {
        let Some(zone) = plain.pop() else { break };
        let modi = deal(&out);
        out.push(Route {
            zone,
            modi,
            boss: plan(zone, t.total, false, t.lap),
        });
    }
    if n >= wild_at(t.lap) && left(&Zone::Wild) {
        let mut modi = [Modifier::Loot, Modifier::Hunt, Modifier::Tempest];
        modi.rotate_left(gen_range(0, 3));
        let first = out.first().map(|r| r.modi);
        let modi = modi.into_iter().find(|m| Some(*m) != first).unwrap_or(Modifier::Loot);
        let r = Route {
            zone: Zone::Wild,
            modi,
            boss: plan(Zone::Wild, t.total, false, t.lap),
        };
        // si cabe, es una ruta más; si no, le toca el lugar de una de las de siempre
        if out.len() + rare.len() < 3 {
            out.push(r);
        } else if out.len() >= room && room > 1 {
            out[room - 1] = r;
        }
    }
    let flip = gen_range(0, 2);
    for (i, z) in rare.into_iter().enumerate() {
        out.push(Route {
            zone: z,
            modi: if (i + flip) % 2 == 0 {
                Modifier::Loot
            } else {
                Modifier::Fury
            },
            boss: plan(z, t.total, false, t.lap),
        });
    }
    if out.is_empty() {
        // ya los viste a todos
        return vec![heart(t.total)];
    }
    out.truncate(3);
    out
}

/// Hasta tres rutas a escenarios que aún no visitaste en esta vuelta, con tratos distintos. La
/// supernova y el agujero negro nunca salen de primeros: se abren más adelante y entonces siguen en
/// la mesa mientras no hayas ido. Con el expediente completo y los sellos rotos ya no queda más que
/// una: el Corazón.
pub fn routes(t: &Table) -> Vec<Route> {
    if t.lap == 0 {
        return tour(t);
    }
    let n = t.visited.len();
    let (_, long) = span(t.lap);
    let fresh: Vec<Zone> = ZONES.iter().copied().filter(|z| !t.visited.contains(z)).collect();
    if t.missing.is_empty() && (t.known || n >= long || fresh.is_empty()) {
        return vec![heart(t.total)];
    }
    // ya no hay tiempo para nada más que los sellos
    let only = n + t.missing.len() >= long;
    let rare: Vec<Zone> = unlock(t.lap)
        .into_iter()
        .filter(|(z, k)| n >= *k && !t.visited.contains(z))
        .map(|(z, _)| z)
        .filter(|_| !only)
        .collect();
    let room = if rare.len() > 1 { 1 } else { 2 };
    let mut out: Vec<Route> = Vec::new();
    let mut keepers: Vec<Seal> = t.missing.to_vec();
    shuffle(&mut keepers);
    let taken: Vec<Zone> = t.missing.iter().map(|s| s.zone()).collect();
    let mut plain: Vec<Zone> = fresh.iter().copied().filter(|z| !taken.contains(z)).collect();
    shuffle(&mut plain);
    // un sello siempre a la mano (en la primera mesa, todavía no)
    for s in keepers {
        let enough = if only { room } else { (n > 0) as usize };
        if out.len() >= enough {
            break;
        }
        let zone = s.zone();
        if !fresh.contains(&zone) {
            continue;
        }
        let modi = deal(&out);
        out.push(Route {
            zone,
            modi,
            boss: plan(zone, t.total, false, t.lap),
        });
    }
    // y lo demás
    while out.len() < room && !only {
        // en la primera mesa puede tocar cualquiera
        let z = if n == 0 {
            let i = gen_range(0, fresh.len());
            Some(fresh[i]).filter(|z| out.iter().all(|r| r.zone != *z))
        } else {
            plain.pop()
        };
        let Some(z) = z else {
            if n == 0 {
                continue;
            }
            break;
        };
        let modi = deal(&out);
        out.push(Route {
            zone: z,
            modi,
            boss: plan(z, t.total, false, t.lap),
        });
    }
    // una de las rutas lleva al mundo que inventó el Corazón
    if n >= wild_at(t.lap) && !t.visited.contains(&Zone::Wild) && !only {
        let mut modi = [Modifier::Loot, Modifier::Hunt, Modifier::Tempest];
        modi.rotate_left(gen_range(0, 3));
        let first = out.first().map(|r| r.modi);
        let modi = modi.into_iter().find(|m| Some(*m) != first).unwrap_or(Modifier::Loot);
        let r = Route {
            zone: Zone::Wild,
            modi,
            boss: plan(Zone::Wild, t.total, false, t.lap),
        };
        // no le quita el lugar a un sello
        if out.len() >= room && room > 1 {
            out[room - 1] = r;
        } else if out.len() < 3 - rare.len().min(2) {
            out.push(r);
        }
    }
    let flip = gen_range(0, 2);
    for (i, z) in rare.into_iter().enumerate() {
        out.push(Route {
            zone: z,
            modi: if (i + flip) % 2 == 0 {
                Modifier::Loot
            } else {
                Modifier::Fury
            },
            boss: plan(z, t.total, false, t.lap),
        });
    }
    if out.is_empty() {
        // no queda a dónde ir
        return vec![heart(t.total)];
    }
    out.truncate(3);
    out
}

fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, gen_range(0, i + 1));
    }
}

/// Cada cuánto va uno en la fila, y qué tan ancho es: cuando son muchos, más juntos.
pub fn seal_pitch(n: usize) -> (f32, f32) {
    if n > 6 {
        (13.0, 12.0)
    } else {
        (17.0, 15.0)
    }
}

impl Game {
    /// Los sellos que faltan en esta vuelta.
    pub fn seals_left(&self) -> Vec<Seal> {
        seals(self.run.lap)
            .iter()
            .copied()
            .filter(|s| !self.run.seals.contains(s))
            .collect()
    }

    /// Cayó el jefe: si guardaba un sello, se rompe.
    pub fn break_seal(&mut self, at: Vec2) {
        let Some(s) = Seal::at(self.run.zone, self.run.boss.kind, self.run.lap) else {
            return;
        };
        if self.run.seals.contains(&s) {
            return;
        }
        self.run.seals.push(s);
        self.run.seal_t = 0.0;
        let left = self.seals_left();
        self.banner(
            "SE ROMPIÓ UN SELLO",
            match left[..] {
                [] => "YA NO QUEDA NINGUNO".to_string(),
                [a] => format!("SOLO FALTA {}", a.name()),
                [a, b] => format!("FALTAN {} Y {}", a.name(), b.name()),
                _ => format!("FALTAN {} PARA ABRIR EL CORAZÓN", left.len()),
            },
            Ramp::Gold,
        );
        for k in 0..3 {
            self.ring_fx(at, 160.0 + 90.0 * k as f32, 0.9, Ramp::Gold);
        }
        self.parts.burst(at, Ramp::Gold, 70, 260.0, 1.1);
        self.snd(Sfx::ShieldBreak);
        self.note(&format!("sello {s:?}, faltan {}", left.len()));
    }

    /// Uno solo, de `w` de ancho: entero y gris, o roto y encendido.
    pub fn draw_seal(&self, s: Seal, at: Vec2, w: f32) {
        let broken = self.run.seals.contains(&s);
        let c = ramp_color(s.ramp(), 0.7);
        draw_rectangle(at.x, at.y, w, 15.0, Color::new(0.05, 0.03, 0.08, 0.95));
        if broken {
            draw_rectangle(at.x, at.y, w, 15.0, alpha(c, 0.34));
        }
        frame(at.x, at.y, w, 15.0, 1.0, if broken { pal(10) } else { pal(22) });
        let ramp = if broken { s.ramp() } else { Ramp::Steel };
        draw_icon(s.icon(), at + vec2((w * 0.5).ceil(), 7.5), 1.0, ramp, 1.0);
        if broken && w >= 15.0 {
            // la grieta por donde se abrió
            for (x, y) in [
                (4.0, 0.0),
                (5.0, 2.0),
                (4.0, 4.0),
                (6.0, 6.0),
                (7.0, 8.0),
                (6.0, 10.0),
                (8.0, 12.0),
                (9.0, 14.0),
            ] {
                draw_rectangle(at.x + x, at.y + y, 1.0, 2.0_f32.min(15.0 - y), pal(25));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Juega una vuelta eligiendo al azar: siempre se abre, y con todos los sellos rotos.
    fn lap(seed: u64, lap: u32, shy: bool) -> Vec<Zone> {
        macroquad::rand::srand(seed);
        let all = seals(lap);
        let (mut visited, mut broken) = (Vec::new(), Vec::new());
        for n in 0..40 {
            let missing: Vec<Seal> = all.iter().copied().filter(|s| !broken.contains(s)).collect();
            let (short, _) = span(lap);
            let v = routes(&Table {
                visited: &visited,
                total: n,
                known: visited.len() >= short,
                lap,
                missing: &missing,
            });
            assert!((1..=3).contains(&v.len()), "{} rutas", v.len());
            for (i, r) in v.iter().enumerate() {
                assert!(v[..i].iter().all(|q| q.zone != r.zone), "escenario repetido");
                assert!(
                    r.zone == Zone::Heart || !visited.contains(&r.zone),
                    "{:?} otra vez",
                    r.zone
                );
            }
            if v[0].zone == Zone::Heart {
                assert!(missing.is_empty(), "se abrió con {missing:?}");
                return visited;
            }
            let seal = |r: &Route| Seal::at(r.zone, r.boss.kind, lap).filter(|s| !broken.contains(s));
            // el tímido evita los sellos mientras pueda
            let pick = v
                .iter()
                .position(|r| shy && seal(r).is_none())
                .unwrap_or(gen_range(0, v.len()));
            if let Some(s) = seal(&v[pick]) {
                broken.push(s);
            }
            visited.push(v[pick].zone);
        }
        panic!("nunca se abre")
    }

    #[test]
    fn los_sellos_siempre_se_pueden_romper() {
        for seed in 0..400 {
            for shy in [false, true] {
                // la primera pasa por todos, y los lugares raros nunca van de primeros
                let v = lap(seed, 0, shy);
                assert_eq!(v.len(), 11, "primera vuelta de {}", v.len());
                for (z, k) in unlock(0) {
                    let at = v.iter().position(|x| *x == z).unwrap();
                    assert!(at >= k, "{z:?} en el lugar {at}");
                }
                assert!(v.iter().position(|x| *x == Zone::Wild).unwrap() >= wild_at(0));
                let n = lap(seed, 1, shy).len();
                assert!((4..=7).contains(&n), "segunda vuelta de {n}");
            }
        }
    }

    /// En cada lugar espera su propio jefe: nadie le quita el sitio.
    #[test]
    fn cada_lugar_tiene_a_su_jefe() {
        for seed in 0..60 {
            macroquad::rand::srand(seed);
            for s in seals(0) {
                let z = s.zone();
                let p = plan(z, seed as u32 % 11, false, 0);
                let ok = match p.kind {
                    BossKind::Known(x, _) | BossKind::Titan(x) => x == z,
                    BossKind::Husk(_) => z == Zone::Nova,
                    BossKind::Maw => z == Zone::Hole,
                    BossKind::Fused(..) => z == Zone::Wild,
                    _ => false,
                };
                assert!(ok, "{z:?}: {:?}", p.kind);
                assert_eq!(Seal::at(z, p.kind, 0), Some(*s));
            }
        }
    }
}
