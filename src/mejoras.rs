//! Ayudas para el jugador. Dos familias que no se mezclan:
//!
//! * Temporales (`Boost`): cápsulas que aparecen en el tablero. Se activan al tocarlas y
//!   duran unos segundos; tomar otra igual alarga el tiempo.
//! * Fijas (`Upgrade`): tarjetas. Eliges 1 de 3 al vencer a un jefe, al recoger la tarjeta
//!   que suelta una élite o al comprarla. Duran toda la partida y nada se guarda después.
//!   Tienen rareza, y ciertas parejas abren una tarjeta de fusión.

use crate::gfx::*;
use crate::iconos::{self, Icon};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

// ───────────────────────────── temporales ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boost {
    Laser,
    Spread,
    Rapid,
    Swarm,
    Slow,
    Ghost,
    Magnet,
    Mirror,
    Storm,
    Twin,
    /// Instantánea: +1 casco.
    Repair,
}

/// Las que duran un tiempo (tienen su reloj en la interfaz).
pub const TEMPS: [Boost; 10] = [
    Boost::Laser,
    Boost::Spread,
    Boost::Rapid,
    Boost::Swarm,
    Boost::Slow,
    Boost::Ghost,
    Boost::Magnet,
    Boost::Mirror,
    Boost::Storm,
    Boost::Twin,
];

impl Boost {
    pub fn slot(self) -> Option<usize> {
        TEMPS.iter().position(|b| *b == self)
    }

    /// Segundos que dura.
    pub fn time(self) -> f32 {
        match self {
            Boost::Laser => 8.0,
            Boost::Spread | Boost::Rapid | Boost::Swarm => 12.0,
            Boost::Slow => 7.0,
            Boost::Ghost => 6.0,
            Boost::Magnet => 15.0,
            Boost::Mirror | Boost::Storm => 11.0,
            Boost::Twin => 14.0,
            Boost::Repair => 0.0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Boost::Laser => "LÁSER",
            Boost::Spread => "ABANICO",
            Boost::Rapid => "RÁFAGA",
            Boost::Swarm => "MISILES",
            Boost::Slow => "TIEMPO LENTO",
            Boost::Ghost => "FANTASMA",
            Boost::Magnet => "IMÁN",
            Boost::Mirror => "ESPEJO",
            Boost::Storm => "RELÁMPAGO",
            Boost::Twin => "GEMELA",
            Boost::Repair => "REPARACIÓN",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Boost::Laser => "ATRAVIESA TODO",
            Boost::Spread => "MÁS BALAS EN ABANICO",
            Boost::Rapid => "CADENCIA AL MÁXIMO",
            Boost::Swarm => "MISILES QUE PERSIGUEN",
            Boost::Slow => "TODO VA LENTO MENOS TÚ",
            Boost::Ghost => "NADA TE TOCA, PERO ROZAS",
            Boost::Magnet => "ATRAES TODO EL BOTÍN",
            Boost::Mirror => "DEVUELVE LAS BALAS",
            Boost::Storm => "RAYOS A LOS MÁS CERCANOS",
            Boost::Twin => "UNA COPIA REFLEJA TU VUELO",
            Boost::Repair => "+1 CASCO",
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Boost::Laser | Boost::Repair => Ramp::Lime,
            Boost::Spread | Boost::Magnet => Ramp::Gold,
            Boost::Rapid | Boost::Swarm => Ramp::Fire,
            Boost::Slow | Boost::Ghost => Ramp::Steel,
            Boost::Mirror | Boost::Storm => Ramp::Cyan,
            Boost::Twin => Ramp::Magenta,
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Boost::Laser => &iconos::LASER,
            Boost::Spread => &iconos::SPREAD,
            Boost::Rapid => &iconos::RAPID,
            Boost::Swarm => &iconos::MISSILE,
            Boost::Slow => &iconos::HOURGLASS,
            Boost::Ghost => &iconos::GHOST,
            Boost::Magnet => &iconos::MAGNET,
            Boost::Mirror => &iconos::MIRROR,
            Boost::Storm => &iconos::BOLT,
            Boost::Twin => &iconos::TWIN,
            Boost::Repair => &iconos::CROSS,
        }
    }

    pub fn random() -> Boost {
        const W: [(Boost, u32); 10] = [
            (Boost::Spread, 5),
            (Boost::Rapid, 5),
            (Boost::Swarm, 4),
            (Boost::Magnet, 3),
            (Boost::Mirror, 3),
            (Boost::Storm, 3),
            (Boost::Twin, 3),
            (Boost::Laser, 2),
            (Boost::Slow, 2),
            (Boost::Ghost, 2),
        ];
        let total: u32 = W.iter().map(|w| w.1).sum();
        let mut x = gen_range(0, total);
        for (b, w) in W {
            if x < w {
                return b;
            }
            x -= w;
        }
        Boost::Spread
    }

    /// Tres distintas, para las cápsulas que van cambiando.
    pub fn three() -> [Boost; 3] {
        let a = Boost::random();
        let mut b = Boost::random();
        while b == a {
            b = Boost::random();
        }
        let mut c = Boost::random();
        while c == a || c == b {
            c = Boost::random();
        }
        [a, b, c]
    }
}

pub struct Pickup {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: Boost,
    /// Las de los cargueros van rotando entre tres: eliges tocándola en el momento justo.
    pub cycle: Option<[Boost; 3]>,
    /// Va hacia ti desde donde esté.
    pub home: bool,
    pub life: f32,
    pub t: f32,
}

impl Pickup {
    pub fn current(&self) -> Boost {
        match self.cycle {
            Some(c) => c[(self.t / 1.25) as usize % 3],
            None => self.kind,
        }
    }
}

/// Chispa: lo que suelta cada pieza destruida. Da puntos, un poco de Pulso y es la moneda.
pub struct Gem {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub big: bool,
}

/// Tarjeta física que suelta una élite: al recogerla eliges una mejora fija.
pub struct CardDrop {
    pub pos: Vec2,
    pub vel: Vec2,
    pub t: f32,
}

// ───────────────────────────── tarjetas ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Fusion,
    Pact,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "COMÚN",
            Rarity::Rare => "RARA",
            Rarity::Epic => "ÉPICA",
            Rarity::Fusion => "FUSIÓN",
            Rarity::Pact => "PACTO",
        }
    }
    pub fn ramp(self) -> Ramp {
        match self {
            Rarity::Common => Ramp::Steel,
            Rarity::Rare => Ramp::Cyan,
            Rarity::Epic => Ramp::Magenta,
            Rarity::Fusion => Ramp::Gold,
            Rarity::Pact => Ramp::Red,
        }
    }
    fn weight(self) -> f32 {
        match self {
            Rarity::Common => 10.0,
            Rarity::Rare => 5.0,
            Rarity::Epic => 2.0,
            Rarity::Fusion | Rarity::Pact => 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upgrade {
    // comunes
    Cannon,
    Trigger,
    Power,
    Missiles,
    Magnet,
    Hull,
    Resonance,
    Clock,
    // raras
    Option,
    Tail,
    Pierce,
    Ricochet,
    Shrapnel,
    Shield,
    Orbit,
    Crit,
    Arc,
    Greed,
    // épicas
    Overload,
    Phoenix,
    Reserve,
    // fusiones
    SunLance,
    Hive,
    Sentinels,
    Tempest,
    DoubleWave,
    /// Solo se consigue en el fondo de un coloso: nunca sale en las tarjetas.
    Regression,
    /// Un trato con el Corazón: algo para ti y algo para él. No se acaban nunca.
    Pact(Boon, Bane),
}

/// Lo que ganas con un pacto.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boon {
    Fury,
    Haste,
    Blood,
    Time,
    Pulse,
    Copy,
}

/// Lo que te cobra.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bane {
    Swift,
    Horde,
    Eyes,
    Glass,
    Hunters,
    Drought,
}

pub const BOONS: [Boon; 6] = [
    Boon::Fury,
    Boon::Haste,
    Boon::Blood,
    Boon::Time,
    Boon::Pulse,
    Boon::Copy,
];
pub const BANES: [Bane; 6] = [
    Bane::Swift,
    Bane::Horde,
    Bane::Eyes,
    Bane::Glass,
    Bane::Hunters,
    Bane::Drought,
];

impl Boon {
    fn name(self) -> &'static str {
        match self {
            Boon::Fury => "PACTO DE FURIA",
            Boon::Haste => "PACTO DE PRISA",
            Boon::Blood => "PACTO DE SANGRE",
            Boon::Time => "PACTO DE TIEMPO",
            Boon::Pulse => "PACTO DEL PULSO",
            Boon::Copy => "PACTO DEL ESPEJO",
        }
    }
    fn text(self) -> &'static str {
        match self {
            Boon::Fury => "+20% DE DAÑO",
            Boon::Haste => "DISPARAS 12% MÁS RÁPIDO",
            Boon::Blood => "+1 CASCO Y REPARACIÓN",
            Boon::Time => "TEMPORALES 30% MÁS LARGAS",
            Boon::Pulse => "EL PULSO CARGA 40% MÁS",
            Boon::Copy => "UNA COPIA MÁS DE TU NAVE",
        }
    }
}

impl Bane {
    fn text(self) -> &'static str {
        match self {
            Bane::Swift => "SUS BALAS VAN 8% MÁS RÁPIDO",
            Bane::Horde => "LLEGAN MÁS NAVES",
            Bane::Eyes => "TE LEE MÁS SEGUIDO",
            Bane::Glass => "PIERDES 1 CASCO MÁXIMO",
            Bane::Hunters => "UNA ÉLITE MÁS POR LUGAR",
            Bane::Drought => "MENOS CÁPSULAS",
        }
    }
}

/// Un pacto al azar. Nunca da casco con una mano y lo quita con la otra.
pub fn pact(hull_max: i32, copies: bool) -> Upgrade {
    loop {
        let a = BOONS[gen_range(0, BOONS.len())];
        let b = BANES[gen_range(0, BANES.len())];
        let bad = (b == Bane::Glass && (a == Boon::Blood || hull_max <= 2))
            || (a == Boon::Blood && hull_max >= crate::coraza::HULL_TOP)
            || (a == Boon::Copy && !copies);
        if !bad {
            return Upgrade::Pact(a, b);
        }
    }
}

pub const ALL_UPGRADES: [Upgrade; 26] = [
    Upgrade::Cannon,
    Upgrade::Trigger,
    Upgrade::Power,
    Upgrade::Missiles,
    Upgrade::Magnet,
    Upgrade::Hull,
    Upgrade::Resonance,
    Upgrade::Clock,
    Upgrade::Option,
    Upgrade::Tail,
    Upgrade::Pierce,
    Upgrade::Ricochet,
    Upgrade::Shrapnel,
    Upgrade::Shield,
    Upgrade::Orbit,
    Upgrade::Crit,
    Upgrade::Arc,
    Upgrade::Greed,
    Upgrade::Overload,
    Upgrade::Phoenix,
    Upgrade::Reserve,
    Upgrade::SunLance,
    Upgrade::Hive,
    Upgrade::Sentinels,
    Upgrade::Tempest,
    Upgrade::DoubleWave,
];

impl Upgrade {
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Cannon => "CAÑÓN",
            Upgrade::Trigger => "GATILLO",
            Upgrade::Power => "POTENCIA",
            Upgrade::Missiles => "MISILES",
            Upgrade::Magnet => "ATRACTOR",
            Upgrade::Hull => "CASCO",
            Upgrade::Resonance => "RESONANCIA",
            Upgrade::Clock => "RELOJ",
            Upgrade::Option => "DRON",
            Upgrade::Tail => "COLA",
            Upgrade::Pierce => "PERFORANTE",
            Upgrade::Ricochet => "RICOCHET",
            Upgrade::Shrapnel => "METRALLA",
            Upgrade::Shield => "ESCUDO VIVO",
            Upgrade::Orbit => "ÓRBITA",
            Upgrade::Crit => "CRÍTICO",
            Upgrade::Arc => "ARCO",
            Upgrade::Greed => "CODICIA",
            Upgrade::Overload => "SOBRECARGA",
            Upgrade::Phoenix => "FÉNIX",
            Upgrade::Reserve => "RESERVA",
            Upgrade::SunLance => "LANZA SOLAR",
            Upgrade::Hive => "ENJAMBRE",
            Upgrade::Sentinels => "CENTINELAS",
            Upgrade::Tempest => "TEMPESTAD",
            Upgrade::DoubleWave => "DOBLE ONDA",
            Upgrade::Regression => "REGRESIÓN",
            Upgrade::Pact(a, _) => a.name(),
        }
    }

    pub fn desc(self) -> [&'static str; 2] {
        match self {
            Upgrade::Cannon => ["UN CAÑÓN MÁS", "EN EL DISPARO"],
            Upgrade::Trigger => ["DISPARAS", "UN 18% MÁS RÁPIDO"],
            Upgrade::Power => ["CADA BALA HACE", "UN 25% MÁS DE DAÑO"],
            Upgrade::Missiles => ["MISILES QUE BUSCAN", "AL ENEMIGO"],
            Upgrade::Magnet => ["ATRAES CHISPAS", "Y CÁPSULAS DE LEJOS"],
            Upgrade::Hull => ["+1 CASCO MÁXIMO", "Y REPARACIÓN TOTAL"],
            Upgrade::Resonance => ["ROZAR BALAS CARGA", "EL PULSO MÁS RÁPIDO"],
            Upgrade::Clock => ["LAS TEMPORALES DURAN", "UN 35% MÁS"],
            Upgrade::Option => ["UN DRON QUE VUELA", "CONTIGO Y DISPARA"],
            Upgrade::Tail => ["CAÑONES HACIA ATRÁS", "Y EN DIAGONAL"],
            Upgrade::Pierce => ["LAS BALAS ATRAVIESAN", "UNA PIEZA MÁS"],
            Upgrade::Ricochet => ["LAS BALAS REBOTAN", "EN LOS BORDES"],
            Upgrade::Shrapnel => ["CADA PIEZA ROTA", "SUELTA METRALLA"],
            Upgrade::Shield => ["ABSORBE UN GOLPE", "Y SE RECARGA SOLO"],
            Upgrade::Orbit => ["UN ESCUDO GIRA Y", "DESHACE LAS BALAS"],
            Upgrade::Crit => ["12% DE LAS BALAS", "PEGA EL TRIPLE"],
            Upgrade::Arc => ["TUS IMPACTOS SALTAN", "A OTRO ENEMIGO"],
            Upgrade::Greed => ["GANAS UN 50%", "MÁS DE CHISPAS"],
            Upgrade::Overload => ["EL PULSO LIMPIA", "TODA LA PANTALLA"],
            Upgrade::Phoenix => ["AL MORIR RENACES", "UNA VEZ"],
            Upgrade::Reserve => ["GUARDAS DOS PULSOS", "EN VEZ DE UNO"],
            Upgrade::SunLance => ["CADA 5 DISPAROS SALE", "UNA LANZA ENORME"],
            Upgrade::Hive => ["CADA MISIL ESTALLA", "EN TRES MÁS"],
            Upgrade::Sentinels => ["TUS ESCUDOS QUE", "GIRAN TAMBIÉN DISPARAN"],
            Upgrade::Tempest => ["LOS ARCOS SALTAN", "A TRES ENEMIGOS"],
            Upgrade::DoubleWave => ["EL PULSO SUELTA", "UNA SEGUNDA ONDA"],
            Upgrade::Regression => ["TU NAVE LLEVA UNA COPIA", "QUE LLEVA OTRA COPIA"],
            Upgrade::Pact(a, b) => [a.text(), b.text()],
        }
    }

    pub fn max(self) -> usize {
        match self {
            Upgrade::Cannon => 4,
            Upgrade::Trigger | Upgrade::Power | Upgrade::Missiles | Upgrade::Orbit => 3,
            Upgrade::Magnet
            | Upgrade::Hull
            | Upgrade::Resonance
            | Upgrade::Clock
            | Upgrade::Option
            | Upgrade::Pierce
            | Upgrade::Crit
            | Upgrade::Arc
            | Upgrade::Greed => 2,
            _ => 1,
        }
    }

    pub fn rarity(self) -> Rarity {
        match self {
            Upgrade::Cannon
            | Upgrade::Trigger
            | Upgrade::Power
            | Upgrade::Missiles
            | Upgrade::Magnet
            | Upgrade::Hull
            | Upgrade::Resonance
            | Upgrade::Clock => Rarity::Common,
            Upgrade::Overload | Upgrade::Phoenix | Upgrade::Reserve => Rarity::Epic,
            Upgrade::SunLance
            | Upgrade::Hive
            | Upgrade::Sentinels
            | Upgrade::Tempest
            | Upgrade::DoubleWave
            | Upgrade::Regression => Rarity::Fusion,
            Upgrade::Pact(..) => Rarity::Pact,
            _ => Rarity::Rare,
        }
    }

    /// Las dos tarjetas que hacen falta para que aparezca una fusión.
    pub fn recipe(self) -> Option<(Upgrade, Upgrade)> {
        match self {
            Upgrade::SunLance => Some((Upgrade::Cannon, Upgrade::Pierce)),
            Upgrade::Hive => Some((Upgrade::Missiles, Upgrade::Shrapnel)),
            Upgrade::Sentinels => Some((Upgrade::Orbit, Upgrade::Option)),
            Upgrade::Tempest => Some((Upgrade::Arc, Upgrade::Ricochet)),
            Upgrade::DoubleWave => Some((Upgrade::Resonance, Upgrade::Crit)),
            _ => None,
        }
    }

    /// Si llevas la mitad de una receta y esta tarjeta la completa, cuál fusión abre.
    pub fn opens(self, taken: &[Upgrade]) -> Option<Upgrade> {
        ALL_UPGRADES.iter().copied().find(|f| match f.recipe() {
            Some((a, b)) => {
                !taken.contains(f)
                    && !taken.contains(&self)
                    && ((a == self && taken.contains(&b)) || (b == self && taken.contains(&a)))
            }
            None => false,
        })
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Upgrade::Cannon | Upgrade::Trigger | Upgrade::Greed | Upgrade::Magnet => Ramp::Gold,
            Upgrade::Power | Upgrade::Missiles | Upgrade::Phoenix | Upgrade::SunLance | Upgrade::Hive => Ramp::Fire,
            Upgrade::Option | Upgrade::Tail | Upgrade::Arc | Upgrade::Orbit | Upgrade::Sentinels | Upgrade::Tempest => {
                Ramp::Cyan
            }
            Upgrade::Pierce | Upgrade::Ricochet | Upgrade::Overload | Upgrade::DoubleWave => Ramp::Magenta,
            Upgrade::Resonance | Upgrade::Clock | Upgrade::Reserve => Ramp::Steel,
            Upgrade::Hull | Upgrade::Shield => Ramp::Lime,
            Upgrade::Shrapnel | Upgrade::Crit => Ramp::Red,
            Upgrade::Regression => Ramp::Cyan,
            Upgrade::Pact(..) => Ramp::Red,
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Upgrade::Cannon => &iconos::CANNON,
            Upgrade::Trigger => &iconos::RAPID,
            Upgrade::Power => &iconos::SWORD,
            Upgrade::Missiles => &iconos::MISSILE,
            Upgrade::Magnet => &iconos::MAGNET,
            Upgrade::Hull => &iconos::HEART,
            Upgrade::Resonance => &iconos::WAVES,
            Upgrade::Clock => &iconos::HOURGLASS,
            Upgrade::Option => &iconos::DRONE,
            Upgrade::Tail => &iconos::TAIL,
            Upgrade::Pierce => &iconos::PIERCE,
            Upgrade::Ricochet => &iconos::BOUNCE,
            Upgrade::Shrapnel => &iconos::BURST,
            Upgrade::Shield => &iconos::SHIELD,
            Upgrade::Orbit => &iconos::ORBIT,
            Upgrade::Crit => &iconos::TARGET,
            Upgrade::Arc => &iconos::BOLT,
            Upgrade::Greed => &iconos::COIN,
            Upgrade::Overload => &iconos::NOVA,
            Upgrade::Phoenix => &iconos::PHOENIX,
            Upgrade::Reserve => &iconos::BATTERY,
            Upgrade::SunLance => &iconos::LANCE,
            Upgrade::Hive => &iconos::HIVE,
            Upgrade::Sentinels => &iconos::SENTINEL,
            Upgrade::Tempest => &iconos::TEMPEST,
            Upgrade::DoubleWave => &iconos::DOUBLE,
            Upgrade::Regression => &iconos::NESTED,
            Upgrade::Pact(a, _) => match a {
                Boon::Fury => &iconos::SWORD,
                Boon::Haste => &iconos::RAPID,
                Boon::Blood => &iconos::HEART,
                Boon::Time => &iconos::HOURGLASS,
                Boon::Pulse => &iconos::WAVES,
                Boon::Copy => &iconos::NESTED,
            },
        }
    }
}

/// `n` tarjetas distintas que todavía no llegaron a su máximo. Las raras salen más con
/// `luck`; si hay una fusión lista, siempre ocupa un lugar.
pub fn offer(taken: &[Upgrade], n: usize, luck: f32) -> Vec<Upgrade> {
    let level = |u: Upgrade| taken.iter().filter(|t| **t == u).count();
    let mut out = Vec::new();
    let mut fusions: Vec<Upgrade> = ALL_UPGRADES
        .iter()
        .copied()
        .filter(|u| match u.recipe() {
            Some((a, b)) => level(*u) == 0 && level(a) > 0 && level(b) > 0,
            None => false,
        })
        .collect();
    if !fusions.is_empty() {
        out.push(fusions.swap_remove(gen_range(0, fusions.len())));
    }
    let mut pool: Vec<(Upgrade, f32)> = ALL_UPGRADES
        .iter()
        .copied()
        .filter(|u| u.rarity() != Rarity::Fusion && level(*u) < u.max())
        .map(|u| {
            let w = match u.rarity() {
                Rarity::Common => Rarity::Common.weight(),
                r => r.weight() * (1.0 + luck),
            };
            (u, w)
        })
        .collect();
    while out.len() < n && !pool.is_empty() {
        let total: f32 = pool.iter().map(|p| p.1).sum();
        let mut x = gen_range(0.0, total);
        let mut k = 0;
        for (i, p) in pool.iter().enumerate() {
            k = i;
            if x < p.1 {
                break;
            }
            x -= p.1;
        }
        out.push(pool.swap_remove(k).0);
    }
    // que la fusión no salga siempre en el mismo lugar
    if out.len() > 1 {
        let j = gen_range(0, out.len());
        out.swap(0, j);
    }
    out
}
