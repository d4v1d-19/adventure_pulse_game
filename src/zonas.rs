//! Escenarios, eventos y rutas.
//!
//! Una travesía cruza los cinco escenarios en el orden que elijas: al terminar cada uno se
//! ofrecen dos rutas, cada una con un modificador (más eventos, jefe furioso, botín...).
//! Después de los cinco viene el Corazón del Pulso, y luego la travesía vuelve a empezar
//! más difícil. Cada escenario tiene cinco eventos propios, una élite que guarda una tarjeta
//! y anomalías que pueden caer en cualquiera (mercader, portal, dado, S.O.S....).

use crate::forja::{plan, BossPlan};
use crate::gfx::*;
use crate::mundo::world;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Rust,
    Coral,
    Station,
    Crystal,
    Corona,
    Heart,
    /// Inventado por el Corazón en cada partida (`mundo.rs`).
    Wild,
    /// Una estrella que revienta contigo adentro (`nova.rs`).
    Nova,
    /// Un agujero negro (`hoyo.rs`).
    Hole,
    /// Planeta océano.
    Sea,
    /// Planeta ciudad.
    City,
    /// Un planeta vivo.
    Eden,
}

pub const ZONES: [Zone; 8] = [
    Zone::Rust,
    Zone::Coral,
    Zone::Station,
    Zone::Crystal,
    Zone::Corona,
    Zone::Sea,
    Zone::City,
    Zone::Eden,
];

/// Los que tienen jefe de cuerpo propio: los demás jefes conocidos salen de aquí.
pub const OLD: [Zone; 5] = [Zone::Rust, Zone::Coral, Zone::Station, Zone::Crystal, Zone::Corona];

/// Escenarios que se cruzan antes del Corazón: como poco y como mucho. Hay más de los que caben
/// en una vuelta, así que cada partida visita unos distintos, y cuántos exactamente depende de
/// qué tan rápido se llene tu expediente.
pub const SHORT: usize = 7;
pub const LONG: usize = 9;

impl Zone {
    /// Número de terreno en el shader.
    pub fn id(self) -> f32 {
        match self {
            Zone::Wild => 7.0,
            Zone::Nova => 8.0,
            Zone::Hole => 9.0,
            Zone::Sea => crate::alterno::SEA,
            Zone::City => crate::alterno::CITY,
            Zone::Eden => crate::alterno::EDEN,
            _ => self as usize as f32,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Zone::Rust => "CINTURÓN DE ÓXIDO",
            Zone::Coral => "NEBULOSA CORAL",
            Zone::Station => "ESTACIÓN ABANDONADA",
            Zone::Crystal => "MAR DE CRISTAL",
            Zone::Corona => "CORONA SOLAR",
            Zone::Heart => "CORAZÓN DEL PULSO",
            Zone::Wild => world().name,
            Zone::Nova => "SUPERNOVA",
            Zone::Hole => "AGUJERO NEGRO",
            Zone::Sea => "OCÉANO DE TALASA",
            Zone::City => "NEÓPOLIS",
            Zone::Eden => "EDÉN",
        }
    }

    pub fn blurb(self) -> [&'static str; 2] {
        match self {
            Zone::Rust => ["ROCAS, COMETAS", "Y UN TREN MINERO"],
            Zone::Coral => ["MEDUSAS, CARDÚMENES", "Y CORALES QUE CRECEN"],
            Zone::Station => ["APAGONES, PRENSAS", "Y NAVES QUE SE ARMAN"],
            Zone::Crystal => ["PRISMAS, CORTINAS", "Y TU PROPIO REFLEJO"],
            Zone::Corona => ["LLAMARADAS, PLASMA", "Y SOLES ENANOS"],
            Zone::Heart => ["EL FINAL", "DE LA TRAVESÍA"],
            Zone::Wild => world().blurb,
            Zone::Nova => ["UNA ESTRELLA QUE MUERE", "CONTIGO ADENTRO"],
            Zone::Hole => ["SE ENTRA UNA SOLA VEZ", "Y EL TIEMPO SE TUERCE"],
            Zone::Sea => ["MAREJADAS, REMOLINOS", "Y ALGO ENORME ABAJO"],
            Zone::City => ["TRÁNSITO, REFLECTORES", "Y FUEGOS ARTIFICIALES"],
            Zone::Eden => ["GÉISERES, MARIPOSAS", "Y UN PLANETA QUE RESPIRA"],
        }
    }

    pub fn boss_name(self) -> &'static str {
        match self {
            Zone::Rust => "LA EXCAVADORA",
            Zone::Coral => "LA MEDUSA",
            Zone::Station => "EL NÚCLEO",
            Zone::Crystal => "EL PRISMA",
            Zone::Corona => "EL LEVIATÁN",
            Zone::Heart => "EL CORAZÓN",
            Zone::Wild => world().boss_name,
            Zone::Nova => "EL PÚLSAR",
            Zone::Hole => "LA SINGULARIDAD",
            Zone::Sea => "LA HIDRA",
            Zone::City => "EL DRAGÓN DE FAROLES",
            Zone::Eden => "GEA",
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Zone::Rust => Ramp::Fire,
            Zone::Coral => Ramp::Magenta,
            Zone::Station => Ramp::Cyan,
            Zone::Crystal => Ramp::Steel,
            Zone::Corona => Ramp::Gold,
            Zone::Heart => Ramp::Red,
            Zone::Wild => world().ramp,
            Zone::Nova => Ramp::Fire,
            Zone::Hole => Ramp::Magenta,
            Zone::Sea => Ramp::Cyan,
            Zone::City => Ramp::Magenta,
            Zone::Eden => Ramp::Lime,
        }
    }

    /// Luz ambiente del escenario (el suelo la usa para su color general).
    pub fn ambient(self) -> Vec3 {
        match self {
            Zone::Rust => vec3(0.42, 0.31, 0.40),
            Zone::Coral => vec3(0.42, 0.26, 0.50),
            Zone::Station => vec3(0.33, 0.30, 0.57),
            Zone::Crystal => vec3(0.26, 0.32, 0.52),
            Zone::Corona => vec3(0.46, 0.27, 0.30),
            Zone::Heart => vec3(0.30, 0.18, 0.40),
            Zone::Wild => world().a * 0.6 + vec3(0.20, 0.18, 0.24),
            Zone::Nova => vec3(0.46, 0.30, 0.32),
            Zone::Hole => vec3(0.42, 0.36, 0.44),
            Zone::Sea => vec3(0.50, 0.56, 0.72),
            Zone::City => vec3(0.40, 0.34, 0.62),
            Zone::Eden => vec3(0.48, 0.52, 0.50),
        }
    }

    /// Cuánto hay que tapar el suelo para que ahí sea de noche: hay lugares que brillan solos.
    pub fn night(self) -> f32 {
        match self {
            Zone::Corona | Zone::Heart => 0.90,
            Zone::Coral | Zone::Crystal | Zone::City | Zone::Wild => 0.70,
            _ => 0.55,
        }
    }

    /// Estilo de los bloques: 0 compuerta de metal, 1 cristal, 2 escudo térmico.
    pub fn box_style(self) -> f32 {
        match self {
            Zone::Crystal | Zone::Nova | Zone::Sea => 1.0,
            Zone::Corona => 2.0,
            _ => 0.0,
        }
    }

    pub fn events(self) -> [Ev; 5] {
        match self {
            Zone::Rust => [Ev::RockRain, Ev::Miners, Ev::Collapse, Ev::Train, Ev::Comets],
            Zone::Coral => [Ev::Storm, Ev::Jellies, Ev::Spores, Ev::Shoal, Ev::Bloom],
            Zone::Station => [Ev::Blackout, Ev::Lasers, Ev::Gates, Ev::Assembly, Ev::Press],
            Zone::Crystal => [Ev::Crystals, Ev::Prisms, Ev::Resonance, Ev::Reflection, Ev::Curtain],
            Zone::Corona => [Ev::Flare, Ev::SolarWind, Ev::Eruption, Ev::Plasma, Ev::Suns],
            Zone::Heart => [Ev::Lasers, Ev::Storm, Ev::Curtain, Ev::Comets, Ev::Assembly],
            Zone::Wild => world().events,
            // no usa el calendario: tiene su propio guion
            Zone::Nova => [Ev::Plasma, Ev::Suns, Ev::Flare, Ev::Comets, Ev::Crystals],
            Zone::Hole => [Ev::Comets, Ev::RockRain, Ev::Suns, Ev::Hole, Ev::BrokenTime],
            Zone::Sea => [Ev::Swell, Ev::Vortex, Ev::Whale, Ev::Flyfish, Ev::Storm],
            Zone::City => [Ev::Traffic, Ev::Spots, Ev::Festival, Ev::Wanted, Ev::Lasers],
            Zone::Eden => [Ev::Breath, Ev::Geysers, Ev::Butterflies, Ev::Flytraps, Ev::Bloom],
        }
    }

    /// Velocidad del terreno (px por segundo).
    pub fn scroll_speed(self) -> f32 {
        match self {
            Zone::Rust => 34.0,
            Zone::Coral => 28.0,
            Zone::Station => 40.0,
            Zone::Crystal => 32.0,
            Zone::Corona => 44.0,
            Zone::Heart => 36.0,
            Zone::Wild => world().scroll,
            Zone::Nova => crate::nova::PACE,
            Zone::Hole => 0.0,
            Zone::Sea => 38.0,
            Zone::City => 42.0,
            Zone::Eden => 30.0,
        }
    }
}

// ───────────────────────────── eventos ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev {
    // Cinturón de Óxido
    RockRain,
    Miners,
    Collapse,
    Train,
    Comets,
    // Nebulosa Coral
    Storm,
    Jellies,
    Spores,
    Shoal,
    Bloom,
    // Estación Abandonada
    Blackout,
    Lasers,
    Gates,
    Assembly,
    Press,
    // Mar de Cristal
    Crystals,
    Prisms,
    Resonance,
    Reflection,
    Curtain,
    // Corona Solar
    Flare,
    SolarWind,
    Eruption,
    Plasma,
    Suns,
    // anomalías: pueden caer en cualquier escenario
    Smuggler,
    Hole,
    Ambush,
    GoldRain,
    Crossfire,
    Sos,
    Merchant,
    Portal,
    Dice,
    BrokenTime,
    // Talasa
    Swell,
    Vortex,
    Whale,
    Flyfish,
    // Neópolis
    Traffic,
    Spots,
    Festival,
    Wanted,
    // Edén
    Breath,
    Geysers,
    Butterflies,
    Flytraps,
    /// Lluvia de estrellas: puede caer en cualquier lado.
    Shower,
    /// Inventado en el momento (`forja.rs`).
    Dance,
    /// La cámara se aleja para que veas dónde estás.
    Vista,
    /// Se abre una realidad alterna (`grieta.rs`).
    Rift,
    // con calendario propio
    Elite,
    Nemesis,
    Colossus,
}

/// Anomalías que pueden tocar al azar (la élite y el némesis tienen su propio calendario).
pub const ANOMALIES: [Ev; 11] = [
    Ev::Shower,
    Ev::Smuggler,
    Ev::Hole,
    Ev::Ambush,
    Ev::GoldRain,
    Ev::Crossfire,
    Ev::Sos,
    Ev::Merchant,
    Ev::Portal,
    Ev::Dice,
    Ev::BrokenTime,
];

impl Ev {
    /// El que tiene este número (los eventos de un mundo inventado viajan así de un aparato a otro).
    pub fn from_id(k: u8) -> Option<Ev> {
        const ALL: [Ev; 54] = [
            Ev::RockRain,
            Ev::Miners,
            Ev::Collapse,
            Ev::Train,
            Ev::Comets,
            Ev::Storm,
            Ev::Jellies,
            Ev::Spores,
            Ev::Shoal,
            Ev::Bloom,
            Ev::Blackout,
            Ev::Lasers,
            Ev::Gates,
            Ev::Assembly,
            Ev::Press,
            Ev::Crystals,
            Ev::Prisms,
            Ev::Resonance,
            Ev::Reflection,
            Ev::Curtain,
            Ev::Flare,
            Ev::SolarWind,
            Ev::Eruption,
            Ev::Plasma,
            Ev::Suns,
            Ev::Smuggler,
            Ev::Hole,
            Ev::Ambush,
            Ev::GoldRain,
            Ev::Crossfire,
            Ev::Sos,
            Ev::Merchant,
            Ev::Portal,
            Ev::Dice,
            Ev::BrokenTime,
            Ev::Swell,
            Ev::Vortex,
            Ev::Whale,
            Ev::Flyfish,
            Ev::Traffic,
            Ev::Spots,
            Ev::Festival,
            Ev::Wanted,
            Ev::Breath,
            Ev::Geysers,
            Ev::Butterflies,
            Ev::Flytraps,
            Ev::Shower,
            Ev::Dance,
            Ev::Vista,
            Ev::Rift,
            Ev::Elite,
            Ev::Nemesis,
            Ev::Colossus,
        ];
        ALL.get(k as usize).copied()
    }

    pub fn name(self) -> &'static str {
        match self {
            Ev::RockRain => "LLUVIA DE ROCAS",
            Ev::Miners => "MINEROS",
            Ev::Collapse => "DERRUMBE",
            Ev::Train => "TREN MINERO",
            Ev::Comets => "COMETAS",
            Ev::Shoal => "CARDUMEN",
            Ev::Bloom => "FLORACIÓN",
            Ev::Assembly => "ENSAMBLAJE",
            Ev::Press => "PRENSAS",
            Ev::Reflection => "TU REFLEJO",
            Ev::Curtain => "CORTINA DE AGUJAS",
            Ev::Plasma => "ARCOS DE PLASMA",
            Ev::Suns => "SOLES ENANOS",
            Ev::Crossfire => "FUEGO CRUZADO",
            Ev::Sos => "S.O.S.",
            Ev::Merchant => "MERCADER",
            Ev::Portal => "PORTAL",
            Ev::Dice => "DADO CÓSMICO",
            Ev::BrokenTime => "TIEMPO ROTO",
            Ev::Elite => "ÉLITE",
            Ev::Storm => "TORMENTA ELÉCTRICA",
            Ev::Jellies => "BANCO DE MEDUSAS",
            Ev::Spores => "ESPORAS",
            Ev::Blackout => "APAGÓN",
            Ev::Lasers => "LÁSERES DE SEGURIDAD",
            Ev::Gates => "COMPUERTAS",
            Ev::Crystals => "CAMPO DE CRISTALES",
            Ev::Prisms => "ENJAMBRE DE PRISMAS",
            Ev::Resonance => "RESONANCIA",
            Ev::Flare => "LLAMARADA",
            Ev::SolarWind => "VIENTO SOLAR",
            Ev::Eruption => "ERUPCIÓN",
            Ev::Smuggler => "CONTRABANDISTA",
            Ev::Hole => "AGUJERO NEGRO",
            Ev::Ambush => "EMBOSCADA",
            Ev::GoldRain => "LLUVIA DE ORO",
            Ev::Nemesis => "NÉMESIS",
            Ev::Colossus => "COLOSO",
            Ev::Dance => crate::forja::dance_name(),
            Ev::Vista => "MIRADOR",
            Ev::Rift => "GRIETA",
            Ev::Swell => "MAREJADA",
            Ev::Vortex => "REMOLINO",
            Ev::Whale => "LA BALLENA",
            Ev::Flyfish => "PECES VOLADORES",
            Ev::Traffic => "HORA PICO",
            Ev::Spots => "REFLECTORES",
            Ev::Festival => "FUEGOS ARTIFICIALES",
            Ev::Wanted => "SE BUSCA",
            Ev::Breath => "EL PLANETA RESPIRA",
            Ev::Geysers => "GÉISERES",
            Ev::Butterflies => "MARIPOSAS",
            Ev::Flytraps => "PLANTAS CARNÍVORAS",
            Ev::Shower => "LLUVIA DE ESTRELLAS",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Ev::RockRain => "ESQUIVA O ROMPE LAS ROCAS",
            Ev::Miners => "NO CRUCES SUS LÁSERES",
            Ev::Collapse => "PÁRTELA EN PEDAZOS: TRAE BOTÍN",
            Ev::Train => "ROMPE LOS VAGONES DE CARGA",
            Ev::Comets => "ARRASAN CON TODO LO QUE CRUZAN",
            Ev::Shoal => "SE MUEVEN COMO UNO SOLO",
            Ev::Bloom => "CORTA LAS RAMAS PARA ABRIR PASO",
            Ev::Assembly => "ROMPE LAS PIEZAS ANTES DE QUE SE UNAN",
            Ev::Press => "APLASTAN A CUALQUIERA",
            Ev::Reflection => "COPIA TODO LO QUE HACES",
            Ev::Curtain => "SIGUE EL HUECO",
            Ev::Plasma => "NACEN DEL BORDE Y SE ARQUEAN",
            Ev::Suns => "APÁGALOS ANTES DE QUE ESTALLEN",
            Ev::Crossfire => "DOS BANDOS PELEAN: APROVECHA",
            Ev::Sos => "PROTEGE A LA NAVE DEL CÍRCULO",
            Ev::Merchant => "VUELA SOBRE LO QUE QUIERAS COMPRAR",
            Ev::Portal => "¿TE ATREVES A ENTRAR?",
            Ev::Dice => "DISPÁRALE PARA TIRARLO",
            Ev::BrokenTime => "TODO VA LENTO... Y LUEGO NO",
            Ev::Elite => "GUARDA UNA TARJETA",
            Ev::Storm => "EL RAYO NO DISTINGUE BANDOS",
            Ev::Jellies => "CADA LATIDO SUELTA UN ANILLO",
            Ev::Spores => "ESTALLAN SI TE ACERCAS",
            Ev::Blackout => "SOLO VES LO QUE ILUMINAS",
            Ev::Lasers => "CORTAN LO QUE SEA: TAMBIÉN A ELLOS",
            Ev::Gates => "PASA POR EL HUECO",
            Ev::Crystals => "TUS BALAS REBOTAN EN ELLOS",
            Ev::Prisms => "SE PARTEN EN DOS AL ROMPERSE",
            Ev::Resonance => "ROMPE LOS NODOS ANTES DEL HAZ",
            Ev::Flare => "SIN ESCUDO, NADIE SE SALVA",
            Ev::SolarWind => "EL VIENTO TE EMPUJA",
            Ev::Eruption => "EL PLASMA CAE EN ARCO",
            Ev::Smuggler => "ALCÁNZALO ANTES DE QUE HUYA",
            Ev::Hole => "SE TRAGA LO QUE PASE CERCA",
            Ev::Ambush => "¡VIENEN POR DETRÁS!",
            Ev::GoldRain => "TODO SUELTA EL TRIPLE",
            Ev::Nemesis => "UN AS ENEMIGO TE BUSCA",
            Ev::Colossus => "ROMPE SU NÚCLEO: HAY ALGO ADENTRO",
            Ev::Dance => "NADIE LA HA VISTO ANTES: ROMPE LAS BOYAS",
            Ev::Vista | Ev::Rift => "",
            Ev::Swell => "PASA POR DONDE LA OLA ES BAJA",
            Ev::Vortex => "JALA A TODOS: NO TE ACERQUES AL CENTRO",
            Ev::Whale => "NO LE DISPARES: VIENE A AYUDAR",
            Ev::Flyfish => "SALTAN DE UN ARO AL OTRO",
            Ev::Traffic => "MIRA A LOS DOS LADOS ANTES DE CRUZAR",
            Ev::Spots => "SI TE VEN, DISPARAN",
            Ev::Festival => "SON MÁS BONITOS DE LEJOS",
            Ev::Wanted => "TRES CAZADORES VIENEN POR TI",
            Ev::Breath => "JALA Y EMPUJA TODO LO QUE VUELA",
            Ev::Geysers => "BURBUJEAN ANTES DE REVENTAR",
            Ev::Butterflies => "DÉJALAS VENIR",
            Ev::Flytraps => "MUERDEN LO QUE PASE CERCA",
            Ev::Shower => "LAS GRANDES QUEMAN, LAS CHICAS SE RECOGEN",
        }
    }

    pub fn duration(self) -> f32 {
        match self {
            Ev::RockRain => 13.0,
            Ev::Miners => 14.0,
            Ev::Collapse => 18.0,
            Ev::Train => 16.0,
            Ev::Comets => 12.0,
            Ev::Shoal => 15.0,
            Ev::Bloom => 16.0,
            Ev::Assembly => 14.0,
            Ev::Press => 15.0,
            Ev::Reflection => 17.0,
            Ev::Curtain => 13.0,
            Ev::Plasma => 13.0,
            Ev::Suns => 14.0,
            Ev::Crossfire => 15.0,
            Ev::Sos => 15.0,
            Ev::Merchant => 14.0,
            Ev::Portal => 12.0,
            Ev::Dice => 14.0,
            Ev::BrokenTime => 13.0,
            Ev::Elite => 34.0,
            Ev::Storm => 12.0,
            Ev::Jellies => 14.0,
            Ev::Spores => 14.0,
            Ev::Blackout => 13.0,
            Ev::Lasers => 13.0,
            Ev::Gates => 15.0,
            Ev::Crystals => 15.0,
            Ev::Prisms => 13.0,
            Ev::Resonance => 14.0,
            Ev::Flare => 12.0,
            Ev::SolarWind => 12.0,
            Ev::Eruption => 12.0,
            Ev::Smuggler => 10.0,
            Ev::Hole => 13.0,
            Ev::Ambush => 9.0,
            Ev::GoldRain => 14.0,
            Ev::Nemesis => 40.0,
            Ev::Colossus => 90.0,
            Ev::Dance => 15.0,
            Ev::Vista => 9.0,
            Ev::Rift => 1.0,
            Ev::Swell => 14.0,
            Ev::Vortex => 14.4,
            Ev::Whale => 17.0,
            Ev::Flyfish => 14.0,
            Ev::Traffic => 14.0,
            Ev::Spots => 14.0,
            Ev::Festival => 13.5,
            Ev::Wanted => 20.0,
            Ev::Breath => 14.0,
            Ev::Geysers => 13.5,
            Ev::Butterflies => 16.0,
            Ev::Flytraps => 16.0,
            Ev::Shower => 14.0,
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Ev::RockRain | Ev::Collapse | Ev::Eruption | Ev::Comets | Ev::Plasma | Ev::Suns => Ramp::Fire,
            Ev::Miners | Ev::Lasers | Ev::Ambush | Ev::Crossfire | Ev::Elite | Ev::Press => Ramp::Red,
            Ev::Storm | Ev::Crystals | Ev::Resonance | Ev::Sos | Ev::Curtain | Ev::Shoal => Ramp::Cyan,
            Ev::Jellies | Ev::Spores | Ev::Hole | Ev::Bloom | Ev::Portal | Ev::Reflection => Ramp::Magenta,
            Ev::Blackout | Ev::Gates | Ev::Prisms | Ev::Assembly | Ev::BrokenTime => Ramp::Steel,
            Ev::Flare | Ev::SolarWind | Ev::GoldRain | Ev::Smuggler | Ev::Train | Ev::Merchant | Ev::Dice => Ramp::Gold,
            Ev::Nemesis => Ramp::Lime,
            Ev::Colossus => Ramp::Fire,
            Ev::Dance | Ev::Vista | Ev::Rift => Ramp::Cyan,
            Ev::Swell | Ev::Vortex | Ev::Whale | Ev::Flyfish | Ev::Geysers => Ramp::Cyan,
            Ev::Traffic | Ev::Festival | Ev::Shower => Ramp::Gold,
            Ev::Spots | Ev::Wanted => Ramp::Red,
            Ev::Breath | Ev::Flytraps => Ramp::Lime,
            Ev::Butterflies => Ramp::Magenta,
        }
    }
}

// ───────────────────────────── rutas ─────────────────────────────

/// Cada ruta trae un trato: algo a favor y algo en contra.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modifier {
    Calm,
    Tempest,
    Fury,
    Loot,
    Hunt,
    Chaos,
    Night,
}

pub const MODIFIERS: [Modifier; 7] = [
    Modifier::Calm,
    Modifier::Tempest,
    Modifier::Fury,
    Modifier::Loot,
    Modifier::Hunt,
    Modifier::Chaos,
    Modifier::Night,
];

impl Modifier {
    pub fn name(self) -> &'static str {
        match self {
            Modifier::Calm => "RUTA TRANQUILA",
            Modifier::Tempest => "RUTA TORMENTOSA",
            Modifier::Fury => "JEFE FURIOSO",
            Modifier::Loot => "RUTA DEL BOTÍN",
            Modifier::Hunt => "RUTA DE CAZA",
            Modifier::Chaos => "RUTA DEL AZAR",
            Modifier::Night => "RUTA NOCTURNA",
        }
    }

    pub fn desc(self) -> [&'static str; 2] {
        match self {
            Modifier::Calm => ["MENOS EVENTOS", "SIN PREMIO EXTRA"],
            Modifier::Tempest => ["EVENTOS A LA VEZ", "PREMIO: DOS TARJETAS"],
            Modifier::Fury => ["JEFE MÁS DURO Y RÁPIDO", "PREMIO: REPARA EL CASCO"],
            Modifier::Loot => ["ENEMIGOS MÁS DUROS", "PREMIO: BOTÍN DOBLE"],
            Modifier::Hunt => ["DOS ÉLITES EN VEZ DE UNA", "CADA UNA DA TARJETA"],
            Modifier::Chaos => ["SOLO COSAS RARAS", "NADIE SABE QUÉ SALDRÁ"],
            Modifier::Night => ["CASI TODO A OSCURAS", "PREMIO: CHISPAS DOBLES"],
        }
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Modifier::Calm => Ramp::Cyan,
            Modifier::Tempest | Modifier::Chaos => Ramp::Magenta,
            Modifier::Fury | Modifier::Hunt => Ramp::Red,
            Modifier::Loot => Ramp::Gold,
            Modifier::Night => Ramp::Steel,
        }
    }

    fn random() -> Modifier {
        MODIFIERS[gen_range(0, MODIFIERS.len())]
    }

    /// Cuántos eventos propios, anomalías y élites trae.
    fn counts(self) -> (usize, usize, usize) {
        match self {
            Modifier::Calm => (2, 1, 1),
            Modifier::Tempest => (4, 2, 1),
            Modifier::Hunt => (2, 1, 2),
            Modifier::Chaos => (1, 4, 1),
            _ => (3, 1, 1),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Route {
    pub zone: Zone,
    pub modi: Modifier,
    pub boss: BossPlan,
}

/// Cuántos escenarios hay que vencer en la vuelta para que se abran los lugares raros. Primero
/// la estrella que se muere y después lo que queda cuando una estrella se muere.
const UNLOCK: [(Zone, usize); 2] = [(Zone::Nova, 3), (Zone::Hole, 5)];

/// Cuántos escenarios necesita ver el Corazón para inventar uno a tu medida.
pub const WILD_AT: usize = 4;

/// El próximo lugar que se va a abrir y cuántos escenarios faltan.
pub fn locked(visited: &[Zone]) -> Option<(Zone, usize)> {
    UNLOCK
        .into_iter()
        .find(|(_, n)| visited.len() < *n)
        .map(|(z, n)| (z, n - visited.len()))
        .filter(|_| visited.len() < 3)
}

/// Hasta tres rutas a escenarios que aún no visitaste en esta vuelta (con modificadores
/// distintos). La supernova y el agujero negro nunca salen de primeros: se abren más adelante y
/// entonces siguen en la mesa mientras no hayas ido. Con `open` (el expediente completo) ya no
/// queda más que una: el Corazón.
pub fn routes(visited: &[Zone], total: u32, slam: bool, open: bool) -> Vec<Route> {
    let mut left: Vec<Zone> = ZONES.iter().copied().filter(|z| !visited.contains(z)).collect();
    if left.is_empty() || open || visited.len() >= LONG {
        return vec![Route {
            zone: Zone::Heart,
            modi: Modifier::Fury,
            boss: plan(Zone::Heart, total, false),
        }];
    }
    let rare: Vec<Zone> = UNLOCK
        .into_iter()
        .filter(|(z, n)| visited.len() >= *n && !visited.contains(z))
        .map(|(z, _)| z)
        .collect();
    let room = if rare.len() > 1 { 1 } else { 2 };
    let mut out = Vec::new();
    while out.len() < room && !left.is_empty() {
        let z = left.remove(gen_range(0, left.len()));
        let mut modi = Modifier::random();
        while out.iter().any(|r: &Route| r.modi == modi) {
            modi = Modifier::random();
        }
        out.push(Route {
            zone: z,
            modi,
            boss: plan(z, total, slam),
        });
    }
    // desde el quinto, una de las rutas lleva al mundo que inventó el Corazón
    if visited.len() >= WILD_AT && !visited.contains(&Zone::Wild) {
        let mut modi = [Modifier::Loot, Modifier::Hunt, Modifier::Tempest];
        modi.rotate_left(gen_range(0, 3));
        let modi = modi.into_iter().find(|m| *m != out[0].modi).unwrap_or(Modifier::Loot);
        let r = Route {
            zone: Zone::Wild,
            modi,
            boss: plan(Zone::Wild, total, false),
        };
        if out.len() >= room {
            out[room - 1] = r;
        } else {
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
            boss: plan(z, total, false),
        });
    }
    out
}

/// Calendario de un escenario: (segundo, evento). `must` es un acontecimiento obligado
/// (némesis o mercader) y `seen` todo lo que ya salió en la partida: nada se repite hasta que
/// se agota. Una parte de los eventos viene de otros escenarios y otra se inventa.
pub fn schedule(zone: Zone, modi: Modifier, len: f32, must: Option<Ev>, seen: &[Ev], first: bool) -> Vec<(f32, Ev)> {
    let (mut own_n, mut odd_n, mut elites) = modi.counts();
    if first {
        // el primer escenario deja respirar: las élites llegan desde el segundo
        own_n = own_n.min(2);
        odd_n = odd_n.min(1);
        elites = elites.saturating_sub(1);
    }
    let fresh = |v: Vec<Ev>| -> Vec<Ev> { v.into_iter().filter(|e| !seen.contains(e)).collect() };
    let mut own = fresh(zone.events().to_vec());
    let mut away = fresh(ZONES.iter().filter(|z| **z != zone).flat_map(|z| z.events()).collect());
    let mut picks: Vec<Ev> = Vec::new();
    for i in 0..own_n {
        // el primero casi siempre es del lugar, para que cada sitio tenga su carácter
        let x = gen_range(0.0, 1.0) + if i == 0 { 0.0 } else { 0.35 };
        let from = if (x < 0.75 && !own.is_empty()) || away.is_empty() {
            &mut own
        } else {
            &mut away
        };
        if from.is_empty() || (i > 0 && x > 1.02 && !picks.contains(&Ev::Dance)) {
            picks.push(Ev::Dance);
        } else {
            let e = from.remove(gen_range(0, from.len()));
            away.retain(|a| *a != e);
            own.retain(|a| *a != e);
            picks.push(e);
        }
    }
    if !first && !picks.contains(&Ev::Dance) && gen_range(0, 2) == 0 {
        // en la mitad de los escenarios, uno de los eventos es inventado
        if let Some(l) = picks.last_mut() {
            *l = Ev::Dance;
        }
    }
    let mut odd: Vec<Ev> = ANOMALIES
        .iter()
        .copied()
        .filter(|e| !seen.contains(e) && Some(*e) != must)
        .collect();
    if let Some(m) = must {
        let at = gen_range(1, picks.len() + 1);
        picks.insert(at, m);
        odd_n = odd_n.saturating_sub(1);
    }
    for _ in 0..odd_n {
        if odd.is_empty() {
            odd = ANOMALIES.to_vec();
        }
        let e = odd.remove(gen_range(0, odd.len()));
        let at = gen_range(0, picks.len() + 1);
        picks.insert(at, e);
    }
    // las élites salen hacia la mitad (y la segunda, cerca del final)
    for k in 0..elites {
        let at = if k == 0 { picks.len().div_ceil(2) } else { picks.len() };
        picks.insert(at, Ev::Elite);
    }
    let n = picks.len() as f32;
    let span = (len - 19.0).max(8.0);
    picks
        .into_iter()
        .enumerate()
        .map(|(k, e)| (5.0 + span * k as f32 / (n - 1.0).max(1.0), e))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_evento_conserva_su_numero() {
        for k in 0..=u8::MAX {
            match Ev::from_id(k) {
                Some(e) => assert_eq!(e as u8, k, "{e:?}"),
                None => assert!(k >= 54, "falta el {k}"),
            }
        }
    }
}
