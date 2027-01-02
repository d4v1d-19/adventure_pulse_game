//! Estado de la travesía: jugador, enemigos, eventos, jefes, rutas y colisiones.
//! El dibujo vive en `dibujo.rs`. Cada partida es nueva: nada se guarda al terminar.
//!
//! Cómo se juega:
//! * La nave dispara sola. Te mueves arrastrando el dedo en cualquier parte de la pantalla:
//!   la nave se mueve lo mismo que tu dedo (sin palanca que se desplace).
//! * Solo el punto blanco del centro de la nave recibe daño: es más grande en las naves más
//!   grandes. Pasar rozando las balas
//!   enemigas carga el Pulso y sube el multiplicador.
//! * Con el Pulso lleno, un segundo dedo (o Espacio) lo suelta: una onda que borra balas.
//!   No hay bombas guardadas: el Pulso se gana jugando al filo.
//! * Las ventajas temporales se recogen en el tablero; las fijas se eligen con tarjetas.
//! * Las chispas son la moneda: sirven para comprarle al mercader y cambiar las tarjetas.

use crate::acontecimientos::*;
use crate::armas::Tool;
use crate::balanza::Guard;
use crate::camara::{Cam, Relic};
use crate::cruces::Lock;
use crate::definitivas::{Power, Ult};
use crate::dentro::*;
use crate::efectos::{Debris, Fx};
use crate::eventos::*;
use crate::expediente::{adapt, Expediente, Lesson, Study};
use crate::flaqueza::{Blow, Weak};
pub use crate::flota::hitbox;
use crate::flota::{Flota, Form, Shot, Volley};
use crate::forja::*;
use crate::gfx::*;
use crate::grieta::{Phase, Rift, World};
use crate::hoyo::{dilation, Hoyo};
use crate::jefes::{Beam, Ctx, Jefe, Out, ShotKind};
use crate::linaje::*;
use crate::mejoras::*;
use crate::mente::*;
use crate::naves::*;
use crate::nova::{Act, Nova};
use crate::planetas::Land;
use crate::retrato::{Mark, Portrait};
use crate::sellos::{routes, Seal, Table};
use crate::sonido::Sfx;
use crate::trampas::*;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Filas del atlas que no son piezas de nave.
pub const PLAYER_ID: usize = PARTS.len() * SIZES.len();
pub const METEOR_FIRST: usize = PLAYER_ID + 1;
/// Las copias de tu nave (REGRESIÓN), cada una más chica.
pub const COPY_FIRST: usize = METEOR_FIRST + 10;
/// Y al final, los núcleos de las naves gigantes.
pub const CORE_FIRST: usize = COPY_FIRST + crate::dentro::COPIES;
/// El meteorito que falló.
pub const COMET_ID: usize = CORE_FIRST + BIG_CORES.len();
/// La nave del otro, en la travesía entre dos.
pub const MATE_ID: usize = COMET_ID + 1;
/// Tus otras versiones, y las copias de cada una.
pub const FORM_FIRST: usize = MATE_ID + 1;
pub const FORM_COPY_FIRST: usize = FORM_FIRST + 8;
/// Tinte de las balas que manda el otro contra tu jefe.
pub const MATE_SHOT: u8 = 10;

/// Hasta dónde rozan las balas que cargan el Pulso, en la nave de siempre. (El punto que recibe
/// daño depende de cuál traes: `hitbox()`.)
pub const GRAZE: f32 = 11.0;
/// Solo para pruebas: la nave no recibe daño.
const GOD: bool = option_env!("PULSO_GOD").is_some();

pub fn invincible() -> bool {
    GOD
}
/// Cuánto se mueve la nave por cada píxel que arrastras el dedo.
pub const TOUCH_SENS: f32 = 1.6;
pub const MOUSE_SENS: f32 = 1.2;

const WAVES_LEN: f32 = 66.0;
const HEART_LEN: f32 = 50.0;

/// Segundos que toma, como mínimo, quitarle toda la vida a un jefe; y al núcleo de uno forjado.
const BOSS_PACE: f32 = 32.0;
/// La singularidad es una sola pieza sin escolta: tarda más en apagarse.
const MAW_PACE: f32 = 36.0;
/// Lo más que una sola definitiva le quita completo a un jefe (en partes de su vida).
const BURST: f32 = 0.33;
/// Lo que entra cuando ya le pegaste más rápido de lo que se deja, y lo que cuenta su parte vital.
const LEAK: f32 = 0.22;
const VITAL: f32 = 0.5;
const CORE_PACE: f32 = 22.0;

/// Cuánto duran las oleadas de un escenario antes de que llegue el jefe.
pub fn waves_len(z: Zone) -> f32 {
    if DEBUG {
        // para llegar pronto al jefe en las pruebas
        if let Some(n) = std::env::var("PULSO_LARGO").ok().and_then(|v| v.parse().ok()) {
            return n;
        }
    }
    if z == Zone::Heart {
        HEART_LEN
    } else {
        WAVES_LEN
    }
}

#[derive(Clone)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub dmg: f32,
    pub pierce: u8,
    pub bounces: u8,
    pub side: bool,
    pub crit: bool,
    /// Lanza solar: enorme y atraviesa casi todo.
    pub big: bool,
    /// 0 normal, 1 cruzó un muro de cristal y ya se partió en colores, 2 pluma del Fénix,
    /// 3 a 9 de tus otras versiones y de la nave colosal.
    pub tint: u8,
    /// Cómo vuela: cada una de tus naves dispara distinto.
    pub kind: Shot,
    pub age: f32,
    /// Segundos en los que no pega (acaba de atravesar algo).
    pub cool: f32,
    /// Dónde dobló en esquina, y hacia dónde iba antes.
    pub bend: Option<(Vec2, Vec2)>,
}

impl Bullet {
    pub fn new(pos: Vec2, vel: Vec2, life: f32, dmg: f32) -> Bullet {
        Bullet {
            pos,
            vel,
            life,
            dmg,
            pierce: 0,
            bounces: 0,
            side: true,
            crit: false,
            big: false,
            tint: 0,
            kind: Shot::Plain,
            age: 0.0,
            cool: 0.0,
            bend: None,
        }
    }
}

pub struct Missile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    /// Los hijos de la fusión ENJAMBRE son más chicos y ya no se vuelven a partir.
    pub small: bool,
    /// Daño propio (0: el de siempre).
    pub own: f32,
}

pub struct EBullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub kind: ShotKind,
    pub grazed: bool,
    pub gene: GeneId,
    /// Bando en el fuego cruzado (0 = solo le importa darte a ti).
    pub team: u8,
    /// Bala semilla: (segundos que faltan, generaciones que lleva dentro).
    pub seed: Option<(f32, u8)>,
    /// Perforante: rompe el escudo y además pega.
    pub drill: bool,
    /// Dardo de papel del reverso: segundos que le faltan para dar la vuelta (0 = no la da).
    pub flip: f32,
}

pub struct Wave {
    pub pos: Vec2,
    pub r: f32,
    pub speed: f32,
    pub strength: f32,
}

pub struct RingFx {
    pub pos: Vec2,
    pub r: f32,
    pub speed: f32,
    pub life: f32,
    pub max: f32,
    pub ramp: Ramp,
}

pub struct Flash {
    pub light: Light,
    pub life: f32,
    pub max: f32,
}

pub struct FloatText {
    pub pos: Vec2,
    pub text: String,
    pub life: f32,
    pub ramp: Ramp,
}

pub struct Banner {
    pub title: String,
    pub sub: String,
    pub ramp: Ramp,
    pub life: f32,
}

// ───────────────────────────── enemigos ─────────────────────────────

/// Trayectoria de una nave enemiga.
#[derive(Clone, Copy)]
pub enum Path {
    Sine {
        y0: f32,
        amp: f32,
        freq: f32,
        speed: f32,
        phase: f32,
    },
    Straight {
        vel: Vec2,
    },
    Dive {
        stage: u8,
        ty: f32,
    },
    Hold {
        x: f32,
        t: f32,
        exit: f32,
    },
    Rush {
        vel: Vec2,
    },
    Chase,
    Nemesis {
        dash: f32,
        burst: f32,
        ty: f32,
    },
    Final,
    /// Va a un puesto, se queda `stay` segundos y se retira hacia `exit`.
    Post {
        at: Vec2,
        stay: f32,
        exit: Vec2,
        spin: f32,
    },
    /// Duelo con una élite: ronda por la derecha siguiendo tu altura.
    Elite {
        ty: f32,
    },
    Leave {
        vel: Vec2,
    },
    /// Atornillada a la pared de una cueva: se mueve con el terreno.
    Anchor {
        top: bool,
    },
    /// Jefe forjado: cada uno se mueve a su manera.
    Roam {
        style: u8,
        at: Vec2,
        next: f32,
    },
    /// En la supernova: sale del centro en espiral, da vueltas `stay` segundos y se aleja.
    Orbit {
        a: f32,
        r: f32,
        goal: f32,
        w: f32,
        stay: f32,
    },
    /// Se cae al centro de la estrella.
    Sink {
        v: f32,
    },
    /// Cae en espiral a un agujero negro, cada vez más rápido y a la vez más lento.
    Infall {
        a: f32,
        r: f32,
        w: f32,
        v: f32,
    },
    /// Ladrón de cascos: va a donde le diga su robo (`coraza.rs`).
    Thief {
        at: Vec2,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Grunt,
    Drone,
    Nemesis,
    Final,
    Smuggler,
    Elite,
    /// La nave gigante en la que se puede entrar.
    Colossus,
    /// Jefe inventado en esta partida.
    Forged,
    /// Viene a arrancarte un casco.
    Thief,
}

pub struct Foe {
    pub ship: Ship,
    pub path: Path,
    pub t: f32,
    pub role: Role,
    pub fire: f32,
    /// Bando en el fuego cruzado (0 = ninguno).
    pub team: u8,
    /// Mientras una lanza apunta, la nave casi no gira (así se puede esquivar).
    pub aiming: f32,
    pub elite: Option<EliteInfo>,
    /// Su ficha en el linaje (0 = no compite).
    pub gene: GeneId,
    /// Cuánto sabe esquivar trampas (0..1; negativo = todavía no se sabe).
    pub wary: f32,
    /// Hacia dónde quiere apartarse y cuánto se ha apartado de su ruta.
    pub want: Vec2,
    pub off: Vec2,
    /// Segundos para que una trampa le vuelva a hacer daño.
    pub scald: f32,
    /// Vino por la recompensa que hay por ti.
    pub bounty: bool,
    /// Segundo de vuelo en que le diste por primera vez (negativo = todavía no).
    pub first: f32,
    /// Lo que está averiguando de ti y lo que ya aprendió.
    pub study: Study,
    /// Sus balas son perforantes.
    pub drill: bool,
    /// Su papel en el reto de los candados.
    pub lock: Lock,
    /// Se le escapó al otro: cuántas veces ha cruzado (0 = es de este mundo).
    pub hot: u8,
    /// Segundos que le quedan de verse, en el reto a oscuras.
    pub lit: f32,
}

impl Foe {
    pub fn new(ship: Ship, path: Path, role: Role) -> Foe {
        Foe {
            ship,
            path,
            t: 0.0,
            role,
            fire: gen_range(1.0, 2.5),
            team: 0,
            aiming: 0.0,
            elite: None,
            gene: 0,
            wary: -1.0,
            want: Vec2::ZERO,
            off: Vec2::ZERO,
            scald: 0.0,
            bounty: false,
            first: -1.0,
            study: Study::default(),
            drill: false,
            lock: Lock::None,
            hot: 0,
            lit: 0.0,
        }
    }

    pub fn has(&self, a: Affix) -> bool {
        self.elite.as_ref().is_some_and(|e| e.affixes.contains(&a))
    }
}

// ───────────────────────────── piezas de eventos ─────────────────────────────

/// Dos mineros unidos por un láser.
pub struct Pair {
    pub a: Vec2,
    pub b: Vec2,
    pub vel: Vec2,
    pub hp: [f32; 2],
    pub hit: [f32; 2],
    pub t: f32,
}

impl Pair {
    pub fn laser_on(&self) -> bool {
        self.hp[0] > 0.0 && self.hp[1] > 0.0 && (self.t % 3.0) < 2.0
    }
    pub fn laser_warn(&self) -> bool {
        self.hp[0] > 0.0 && self.hp[1] > 0.0 && (self.t % 3.0) > 2.6
    }
}

pub struct Strike {
    pub x: f32,
    pub warn: f32,
    pub life: f32,
    pub seed: u32,
}

pub struct Jelly {
    pub pos: Vec2,
    pub vel: Vec2,
    pub t: f32,
    pub hp: f32,
    pub hit: f32,
    pub beat: f32,
}

pub struct Spore {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub t: f32,
    pub fuse: f32,
}

/// Prisma chico del enjambre: se parte en dos al romperse.
pub struct Shard {
    pub pos: Vec2,
    pub vel: Vec2,
    pub level: u8,
    pub hp: f32,
    pub ang: f32,
    pub spin: f32,
    pub hit: f32,
    pub cd: f32,
}

pub const SHARD_R: [f32; 3] = [4.0, 6.0, 9.0];

/// Nodo de resonancia: une sus haces con el siguiente.
pub struct Node {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub hit: f32,
}

pub struct Glob {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub warn: f32,
}

pub struct Block {
    pub rect: Rect,
    pub vel: Vec2,
    /// Prensas de la estación: (viene de arriba, desfase, altura del hueco).
    pub press: Option<(bool, f32, f32)>,
}

pub struct Flare {
    pub t: f32,
    pub x: f32,
    pub sweeping: bool,
    pub done: bool,
}

pub struct ActiveEv {
    pub kind: Ev,
    pub t: f32,
    pub dur: f32,
    pub spawn: f32,
}

pub struct NemesisInfo {
    pub name: String,
    pub theme: Theme,
    pub meetings: u32,
    pub down: bool,
}

const TAUNTS: [&str; 6] = [
    "«ESTE SECTOR ES MÍO»",
    "«TE ESTABA ESPERANDO»",
    "«ESTA VEZ NO TE ESCAPAS»",
    "«VUELAS COMO NOVATO»",
    "«¿OTRA VEZ TÚ?»",
    "«TU TRAVESÍA TERMINA AQUÍ»",
];

// ───────────────────────────── controles táctiles ─────────────────────────────

/// Arrastre relativo: el primer dedo mueve la nave exactamente lo que se mueve el dedo
/// (sin palanca); un segundo dedo suelta el Pulso. Botones: pausa y Pulso.
#[derive(Default)]
pub struct Pad {
    pub enabled: bool,
    pub drag_id: Option<u64>,
    pub last: Vec2,
    pub pause: bool,
    /// El primer dedo recién apoyado: (cuál, dónde, cuándo). Si se levanta enseguida, fue un toque.
    pub tap: Option<(u64, Vec2, f64)>,
}

/// Lo que un piloto pide en un cuadro. La simulación solo conoce esto: no le importa si viene
/// del dedo, del teclado, del piloto automático o (más adelante) de otro teléfono en la misma
/// red. Es chico y se puede mandar tal cual por un socket.
#[derive(Clone, Copy, Default)]
pub struct Orden {
    /// Píxeles arrastrados con el dedo o el ratón.
    pub arrastre: Vec2,
    /// Dirección del teclado (-1..1 por eje).
    pub dir: Vec2,
    pub lento: bool,
    pub pulso: bool,
    /// Soltar la habilidad definitiva.
    pub ulti: bool,
    /// Ponerse otro poder.
    pub cambia: bool,
}

// ───────────────────────────── partida ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Title,
    Play,
    Pick,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Intro,
    Waves,
    Warning,
    Boss,
    Clear,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickKind {
    Route,
    Upgrade,
    /// El cruce de dos naves del linaje.
    Kin,
    /// El poder del jefe que venciste.
    Power,
    /// Entre dos: una tarjeta para el otro.
    Gift,
    /// Entre dos: esperando a que termine de elegir.
    Wait,
    /// Con cuál de tus otras versiones sigues.
    Ship,
    /// La realidad de una nave te llama: no hay nada que elegir (`deuda.rs`).
    Call,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Formation {
    /// Naves del linaje: crías de las que más daño te hicieron.
    Kin,
    Snake,
    Vee,
    Pincer,
    Turret,
    Swarm,
    Carrier,
    /// Naves de una clase que se plantan a disparar.
    Guard(Class),
    /// Minadores que cruzan de arriba abajo.
    Sappers,
    /// Una cuña con un médico detrás.
    Medics,
    Serpent,
    Hydra,
}

/// Todo lo que dura una travesía y se pierde al terminar.
pub struct Run {
    pub seed: u32,
    pub lap: u32,
    pub zone: Zone,
    pub modi: Modifier,
    /// El jefe que espera al final de este escenario.
    pub boss: BossPlan,
    pub visited: Vec<Zone>,
    pub cleared: u32,
    /// Enemigos que cayeron en trampas del escenario.
    pub trapped: u32,
    pub saw_tank: bool,
    pub cannon: u32,
    pub rate: f32,
    pub damage: f32,
    pub missiles: u32,
    pub options: u32,
    pub tail: bool,
    pub pierce: u8,
    pub ricochet: bool,
    pub magnet: f32,
    pub resonance: f32,
    pub overload: bool,
    pub shrapnel: bool,
    pub shield: bool,
    pub orbit: u32,
    pub crit: f32,
    pub arc: u32,
    pub clock: f32,
    pub greed: f32,
    pub phoenix: bool,
    pub reserve: bool,
    pub sun_lance: bool,
    pub hive: bool,
    pub sentinels: bool,
    pub tempest: bool,
    pub double_wave: bool,
    /// Chispas para gastar.
    pub sparks: u32,
    pub reroll: u32,
    /// Lo que cuesta llevarse una tarjeta más de la mesa.
    pub extra: u32,
    /// Lo que cobran los pactos.
    pub swift: f32,
    pub horde: f32,
    pub eyes: f32,
    pub hunters: usize,
    pub drought: f32,
    /// Segundos sin recibir un golpe.
    pub clean: f32,
    /// Veces que caíste en otra realidad.
    pub fell: u32,
    pub elites: u32,
    /// Clases que ya se presentaron y anomalías que ya salieron.
    pub met: Vec<Class>,
    pub seen: Vec<Ev>,
    pub taken: Vec<Upgrade>,
    pub ships: u32,
    pub modules: u32,
    pub grazes: u32,
    pub best_mult: u32,
    pub events_seen: u32,
    /// Ya te giraron el mundo en esta vuelta, y ya se armó el que junta lo que dejaste.
    pub slammed: bool,
    pub forged: bool,
    /// Lo que le deben tus naves a sus realidades (`deuda.rs`).
    pub debt: crate::deuda::Debt,
    /// El segundo jefe de este escenario, si viene uno, y si ya es con él la pelea.
    pub encore: Option<BossPlan>,
    pub second: bool,
    /// Miradores que ya pasaste.
    pub vistas: u32,
    /// Segundos de vuelo.
    pub time: f32,
    pub picks_left: u32,
    pub nemesis: NemesisInfo,
    /// Cuántas semillas has tomado: cada una alarga la fila de copias de tu nave.
    pub regress: u32,
    /// Lo que fue pasando, para el retrato del final: (segundo, qué).
    pub log: Vec<(f32, Mark)>,
    /// Tu vuelo convertido en melodía para la música del Corazón.
    pub motif: Vec<i32>,
    /// Lo que el Corazón va aprendiendo de este piloto.
    pub mind: Mente,
    pub lin: Linaje,
    /// De qué son los golpes que recibes y en qué se está ensañando.
    pub weak: Weak,
    /// Con qué pegas y cuánto.
    pub arms: crate::armas::Arsenal,
    /// Lo que el Corazón ya sabe de ti, página por página.
    pub file: Expediente,
    /// Los sellos del Corazón que ya rompiste en esta vuelta, y hace cuánto el último.
    pub seals: Vec<Seal>,
    pub seal_t: f32,
    /// Qué tan alterado está por no poder tocarte (0..5). Lo mueve `coraza.rs`.
    pub alert: f32,
    /// Cuentas para ajustar la dificultad (solo se llenan en las pruebas).
    pub tally: Tally,
    /// Tu habilidad definitiva, su nivel y qué tan cargada va.
    pub ult: Option<Ult>,
    pub ult_lv: u8,
    pub ult_charge: f32,
    /// Todas las que tienes, con su cansancio, y si ya se explicó lo de cansarse y lo del miedo.
    pub powers: Vec<crate::poderes::Own>,
    pub told_worn: bool,
    pub told_fear: bool,
    /// Con cuál de tus versiones vuelas, cuántas veces cambiaste y cuáles has traído (un bit cada
    /// una).
    pub form: Form,
    pub swaps: u32,
    pub flown: u16,
    /// Las que ya ganaste en su realidad (un bit cada una), y las realidades en las que ya estuviste.
    pub fleet: u16,
    pub known: u16,
    /// La legendaria: si ya la sacaste, cuántas veces abriste su agujero negro y cuántos segundos
    /// en total. De eso se acuerda el Corazón.
    pub dark: crate::eclipse::Dark,
    pub pits: u32,
    pub abuse: f32,
    /// Cuántas veces te la dejó.
    pub spared: u32,
}

/// Lo que pasó en un escenario, para medir: no cambia nada del juego.
#[derive(Default, Clone, Debug)]
pub struct Tally {
    /// Cascos recuperados, escudos que se rompieron, golpes de perforantes y robos.
    pub heals: i32,
    pub shields: u32,
    pub sharp: u32,
    pub robbed: u32,
    /// Cacerías que hubo y las que terminaron porque te dieron.
    pub hunts: u32,
    pub caught: u32,
    /// Balas enemigas disparadas en total, y cuántas eran perforantes.
    pub shots: u32,
    pub gold: u32,
    /// Segundos con cada ayuda temporal que protege.
    pub ghost: f32,
    pub mirror: f32,
    pub slow: f32,
    /// Naves modulares caídas: (segundos desde el primer golpe, piezas, piezas que le quedaban).
    pub kills: Vec<(f32, u32, u32)>,
    /// Segundos de pelea, y de esos cuántos protegido por: respiro, escudo, Pulso y definitiva.
    pub secs: f32,
    pub safe: [f32; 4],
    /// Segundos en que nada podía bajarte un casco, por lo que fuera.
    pub sure: f32,
    /// Candados por segundo (dos puestos a la vez cuentan doble).
    pub locked: f32,
    /// Cascos perdidos, Pulsos, cápsulas que recogiste y deseos.
    pub lost: u32,
    pub waves: u32,
    pub caps: u32,
    pub wishes: u32,
}

impl Run {
    #[cfg(test)]
    pub fn blank() -> Run {
        Run::new(7)
    }

    fn new(seed: u32) -> Run {
        let mut theme = Theme::random();
        theme.ramp = Ramp::Lime;
        theme.accent = pal(12);
        Run {
            seed,
            lap: 0,
            zone: Zone::Rust,
            modi: Modifier::Calm,
            boss: plan(Zone::Heart, 0, false, 0),
            visited: Vec::new(),
            cleared: 0,
            trapped: 0,
            saw_tank: false,
            cannon: 1,
            rate: 1.0,
            damage: 1.0,
            missiles: 0,
            options: 0,
            tail: false,
            pierce: 0,
            ricochet: false,
            magnet: 22.0,
            resonance: 1.0,
            overload: false,
            shrapnel: false,
            shield: false,
            orbit: 0,
            crit: 0.0,
            arc: 0,
            clock: 1.0,
            greed: 1.0,
            phoenix: false,
            reserve: false,
            sun_lance: false,
            hive: false,
            sentinels: false,
            tempest: false,
            double_wave: false,
            sparks: 0,
            reroll: 50,
            extra: 600,
            swift: 1.0,
            horde: 1.0,
            eyes: 1.0,
            hunters: 0,
            drought: 1.0,
            clean: 0.0,
            fell: 0,
            elites: 0,
            met: Vec::new(),
            seen: Vec::new(),
            taken: Vec::new(),
            ships: 0,
            modules: 0,
            grazes: 0,
            best_mult: 1,
            events_seen: 0,
            slammed: false,
            debt: Default::default(),
            forged: false,
            encore: None,
            second: false,
            vistas: 0,
            time: 0.0,
            picks_left: 0,
            nemesis: NemesisInfo {
                name: boss_name(0),
                theme,
                meetings: 0,
                down: false,
            },
            regress: 0,
            log: Vec::new(),
            motif: Vec::new(),
            mind: Mente::new(),
            lin: Linaje::default(),
            weak: Weak::new(),
            arms: Default::default(),
            file: Expediente::default(),
            seals: Vec::new(),
            seal_t: 99.0,
            alert: 0.0,
            tally: Tally::default(),
            ult: None,
            ult_lv: 0,
            ult_charge: 0.0,
            powers: Vec::new(),
            told_worn: false,
            told_fear: false,
            form: Form::Own,
            swaps: 0,
            flown: 1,
            fleet: 0,
            known: 0,
            dark: Default::default(),
            pits: 0,
            abuse: 0.0,
            spared: 0,
        }
    }

    /// En qué escalón de la travesía vas: 1 en el primer escenario y cerca de 6.5 en el Corazón.
    /// El viaje dura entre siete y nueve escenarios, así que cada uno sube un poco menos de uno.
    pub fn depth(&self) -> f32 {
        let n = self.visited.len() as f32;
        // la primera vuelta es más larga: sube más despacio y llega a lo mismo
        let step = if self.lap == 0 { 0.58 } else { 0.72 };
        let d = if n > 0.0 { 1.0 + (n - 1.0) * step } else { 0.0 };
        if self.zone == Zone::Heart {
            (d + 0.8).clamp(6.2, 7.0)
        } else {
            d
        }
    }

    /// Como `depth`, pero cada vuelta empieza donde terminó la anterior.
    pub fn heat(&self) -> f32 {
        self.depth() + self.lap as f32 * 6.0
    }

    /// Lo mismo, hasta lo más hondo de la primera vuelta; de ahí en adelante crece a `k` del paso.
    fn late(&self, k: f32) -> f32 {
        let h = self.heat();
        h.min(7.0) + k * (h - 7.0).max(0.0)
    }

    /// Qué tan hondo vas, para lo que tiene un tope (0..7,5).
    pub fn deep(&self) -> f32 {
        self.heat().min(7.5)
    }

    /// Dificultad: sube con cada escenario visitado y con cada vuelta.
    pub fn tier(&self) -> f32 {
        0.5 + 0.8 * self.late(0.45)
    }

    /// Como `depth`, pero no vuelve a empezar con cada vuelta.
    pub fn climb(&self) -> f32 {
        self.depth() + self.lap as f32 * 4.5
    }

    /// Cuánto aguanta cada pieza: acompaña a tus tarjetas para que no se vuelva un paseo.
    pub fn toughness(&self) -> f32 {
        let cards = self.taken.len().min(16) as f32;
        (0.85 + 0.13 * self.climb() + 0.045 * cards) * self.edge()
    }

    /// Cuánto pega tu nave comparada con la del principio, sumando todo lo que dispara.
    pub fn power(&self) -> f32 {
        let guns = self.cannon.clamp(1, 5) as f32;
        let main = guns * (1.0 + 2.0 * self.crit) * (1.0 + 0.22 * self.pierce as f32);
        let mut p = main + 0.4 * self.options as f32 + 0.8 * self.missiles as f32 + 0.4 * self.arc as f32;
        for (has, k) in [
            (self.tail, 0.4),
            (self.sun_lance, 2.2),
            (self.hive, 1.6),
            (self.tempest, 1.2),
            (self.sentinels, 0.6),
            (self.shrapnel, 0.4),
            (self.regress > 0, 1.5),
        ] {
            p += if has { k } else { 0.0 };
        }
        p * self.damage * self.rate
    }

    /// Un mazo normal al final de la primera vuelta vale 1. De ahí para arriba, los enemigos
    /// aguantan casi en la misma proporción: tener todas las tarjetas no puede ser un paseo.
    pub fn edge(&self) -> f32 {
        (self.power() / 6.5).max(1.0).powf(0.93)
    }

    /// Con cuánto llegas al Corazón (0..1): 0, el mazo con el que llega casi cualquiera; 1, todas las
    /// tarjetas. Entre más traes, más aprieta: la pelea es la misma para todos.
    pub fn might(&self) -> f32 {
        ((self.power().max(1.0) / 20.0).ln() / (110.0f32 / 20.0).ln()).clamp(0.0, 1.0)
    }

    /// Cuánto te exige (0..1,4): lo sobrado que vas, más lo que aprieta el Corazón cuando no te
    /// dejas leer (`expediente.rs`).
    pub fn push(&self) -> f32 {
        (self.swagger() + 0.8 * self.file.press).min(1.4)
    }

    /// Qué tan sobrado vas (0..1): la alerta crece mientras nadie te toca y baja con cada golpe.
    pub fn swagger(&self) -> f32 {
        (self.alert / 5.0).clamp(0.0, 1.0)
    }
}

pub struct Info {
    pub fps: f32,
    pub vw: u32,
    pub vh: u32,
    pub scale: f32,
    pub panel: bool,
    pub bloom: bool,
    pub lit: bool,
    pub palette: bool,
    pub shader_lights: usize,
    pub map_lights: usize,
    pub mute: crate::sonido::Mute,
}

pub struct Game {
    pub mode: Mode,
    pub paused: bool,
    /// La pantalla, en píxeles virtuales: aquí vive la interfaz.
    pub screen: Vec2,
    /// El trozo de mundo que se ve (cambia si la cámara se aleja o gira).
    pub bounds: Vec2,
    pub cam: Cam,
    /// La entrada del jefe, el letrero con su nombre y las franjas de cine (0..1).
    pub intro: Option<Box<crate::entrada::Intro>>,
    pub card: Option<crate::entrada::Card>,
    /// Segundos que le quedan al jefe para arrancar sin que le pegues (`entrada.rs`).
    pub lead: f32,
    /// Un momento para mirar: el mundo casi se detiene (`mirada.rs`).
    pub gaze: Option<crate::mirada::Gaze>,
    pub cine: f32,
    pub ritmo: crate::ritmo::Ritmo,
    pub fx: Fx,
    pub debris: Vec<Debris>,
    pub relics: Vec<Relic>,
    pub mouse: Vec2,
    pub time: f32,
    pub player: Vec2,
    pub pvel: Vec2,
    pub bank: f32,
    pub alive: bool,
    pub invuln: f32,
    pub hull: i32,
    pub hull_max: i32,
    /// La respuesta del Corazón cuando vas demasiado acorazado.
    pub coraza: crate::coraza::Coraza,
    pub balanza: crate::balanza::Balanza,
    pub shield_up: bool,
    pub shield_t: f32,
    pub pulse: f32,
    pub pulse_ring: Option<(Vec2, f32, f32)>,
    pub score: u64,
    pub mult: u32,
    pub chain: f32,
    pub chain_t: f32,
    pub fire_cd: f32,
    pub side_cd: f32,
    pub missile_cd: f32,
    pub options: Vec<Vec2>,
    pub stage: Stage,
    pub stage_t: f32,
    pub spawn_t: f32,
    pub supply_t: f32,
    pub schedule: Vec<(f32, Ev)>,
    pub events: Vec<ActiveEv>,
    pub boss: Option<Box<dyn Jefe>>,
    /// Los jefes de los planetas nuevos (`titanes.rs`).
    pub fenix: crate::fenix::Fenix,
    pub flota: Flota,
    pub hangar: Option<crate::hangar::Hangar>,
    /// La definitiva que está pasando, el corte que la anuncia y las que ganaste sin elegir.
    pub power: Option<Power>,
    pub cut: f32,
    pub spoils: Vec<Ult>,
    /// A qué le teme el jefe de ahora, y hace cuánto cambiaste de poder.
    pub fear: crate::poderes::Fear,
    pub swap_t: f32,
    /// Con qué se está pegando ahora mismo.
    pub tool: Tool,
    pub titan: Option<Box<crate::titanes::Titan>>,
    pub boss_out: Out,
    pub over_t: f32,
    pub pick: PickKind,
    pub pick_t: f32,
    pub offers: Vec<Upgrade>,
    pub routes: Vec<Route>,
    /// Segundos que le quedan a cada ventaja temporal y con cuántos empezó.
    pub boosts: [f32; TEMPS.len()],
    pub boost_max: [f32; TEMPS.len()],
    /// Segundos sin que salga una cápsula: sube la probabilidad para que no haya sequías.
    pub pity: f32,
    pub cards: Vec<CardDrop>,
    pub zaps: Vec<Zap>,
    /// La tarjeta se está eligiendo a media oleada.
    pub mid_pick: bool,
    pub laser_t: f32,
    pub storm_t: f32,
    pub swarm_t: f32,
    pub sentinel_t: f32,
    pub shot_n: u32,
    pub second_wave: bool,
    pub hitstop: f32,
    pub tip: Option<(String, String, f32)>,
    pub sfx: Vec<Sfx>,
    /// Los acontecimientos nuevos guardan aquí sus piezas.
    pub x: Extra,
    pub run: Run,
    pub foes: Vec<Foe>,
    pub bullets: Vec<Bullet>,
    pub missiles: Vec<Missile>,
    pub ebullets: Vec<EBullet>,
    pub beams: Vec<Beam>,
    pub lanes: Vec<(f32, f32)>,
    /// Los que pidió el titán en este cuadro, antes de que se mueva el mundo.
    pub titan_lanes: Vec<(f32, f32)>,
    pub pending: Vec<Detonation>,
    pub meteors: Vec<Meteor>,
    pub pairs: Vec<Pair>,
    pub strikes: Vec<Strike>,
    pub jellies: Vec<Jelly>,
    pub spores: Vec<Spore>,
    pub shards: Vec<Shard>,
    pub nodes: Vec<Node>,
    pub res_t: f32,
    pub globs: Vec<Glob>,
    pub blocks: Vec<Block>,
    pub holes: Vec<Hole>,
    pub capsules: Vec<Capsule>,
    pub flare: Option<Flare>,
    pub wind: Vec2,
    pub gold: f32,
    pub ambush_warn: f32,
    pub pickups: Vec<Pickup>,
    pub gems: Vec<Gem>,
    pub banners: Vec<Banner>,
    pub waves: Vec<Wave>,
    pub rings: Vec<RingFx>,
    pub flashes: Vec<Flash>,
    pub texts: Vec<FloatText>,
    pub parts: Particles,
    pub shake: f32,
    pub flash: f32,
    pub slowmo: f32,
    pub dark: f32,
    pub dark_goal: f32,
    pub warp: f32,
    pub heat: f32,
    pub scroll: f32,
    pub scroll_speed: f32,
    pub zone_a: Zone,
    pub zone_b: Zone,
    pub zedge: f32,
    pub title_zone: usize,
    pub title_t: f32,
    pub pad: Pad,
    pub orden: Orden,
    /// Latido en pantalla cuando el Corazón habla (1 → 0).
    pub heart: f32,
    /// Segundos que tu silueta futura queda a la vista.
    pub show_ghost: f32,
    /// De qué nave vino el último golpe (0 = de ninguna en particular).
    pub blame: GeneId,
    /// De qué es el golpe que se está dando.
    pub cause: Option<Blow>,
    /// El cruce que se va a mostrar antes de elegir ruta.
    pub birth: Option<Birth>,
    pub portrait: Option<Portrait>,
    /// Ataques inventados y jefes forjados.
    pub forge: Forge,
    /// Qué parte de su vida te deja quitarle ahorita el jefe: se rellena con el tiempo.
    pub pace: f32,
    /// Lo que tu definitiva en curso ya le quitó completo al jefe.
    pub burst: f32,
    /// Segundos que quedas detenido (el tiempo congelado de tu reverso).
    pub held: f32,
    /// El corte que se ve es del reverso, con esta definitiva.
    pub cut_foe: Option<Ult>,
    /// Lo que dice arriba del nombre, si no es la tuya: un eco, o alguien que te debía una.
    pub cut_tag: Option<&'static str>,
    /// Niveles dentro de niveles.
    pub nest: Nest,
    /// La estrella que revienta (y el centro de todo lo que gira).
    pub nova: Nova,
    /// El agujero negro.
    pub hole: Hoyo,
    /// Lo que cae en las trampas del escenario.
    pub traps: Trampas,
    /// Realidades alternas.
    pub rift: Rift,
    /// Lo que pasa en los planetas nuevos (`planetas.rs`).
    pub land: Land,
    /// Peligros puestos en este cuadro (`trampas::Hazard`).
    pub hazards: Vec<Hazard>,
    /// Hacia dónde apunta tu nave (0 = a la derecha).
    pub aim: f32,
    /// Las copias de tu nave que siguen a tu nave.
    pub copies: Vec<Vec2>,
    /// Lo que se vio en el cuadro anterior, en chiquito: la pantalla de los núcleos.
    pub glass: Option<Texture2D>,
    /// La travesía entre dos (`juntos.rs`) y su sala de espera (`sala.rs`).
    pub duo: Option<Box<crate::juntos::Duo>>,
    pub sala: Option<Box<crate::sala::Sala>>,
    /// Con qué nombre vuelas ahí (0 = todavía no se escoge).
    pub pilot: u16,
    /// Lo que duró el último cuadro, sin cámaras lentas, y la suma de todos.
    pub real: f32,
    pub clock: f64,
}

impl Game {
    pub fn new(light_tex: Texture2D) -> Self {
        Game {
            mode: Mode::Title,
            paused: false,
            screen: vec2(400.0, 240.0),
            bounds: vec2(400.0, 240.0),
            cam: Cam::default(),
            intro: None,
            card: None,
            lead: 0.0,
            gaze: None,
            cine: 0.0,
            ritmo: Default::default(),
            fx: Fx::default(),
            debris: Vec::new(),
            relics: Vec::new(),
            mouse: Vec2::ZERO,
            time: 0.0,
            player: vec2(80.0, 120.0),
            pvel: Vec2::ZERO,
            bank: 0.0,
            alive: false,
            invuln: 0.0,
            hull: 3,
            hull_max: 3,
            coraza: Default::default(),
            balanza: Default::default(),
            shield_up: false,
            shield_t: 0.0,
            pulse: 0.0,
            pulse_ring: None,
            score: 0,
            mult: 1,
            chain: 0.0,
            chain_t: 0.0,
            fire_cd: 0.0,
            side_cd: 0.0,
            missile_cd: 0.0,
            options: Vec::new(),
            stage: Stage::Intro,
            stage_t: 0.0,
            spawn_t: 2.0,
            supply_t: 30.0,
            schedule: Vec::new(),
            events: Vec::new(),
            boss: None,
            fenix: Default::default(),
            flota: Flota::default(),
            hangar: None,
            power: None,
            cut: 0.0,
            spoils: Vec::new(),
            fear: Default::default(),
            swap_t: 9.0,
            tool: Tool::Cannon,
            titan: None,
            boss_out: Out::default(),
            over_t: 0.0,
            pick: PickKind::Route,
            pick_t: 0.0,
            offers: Vec::new(),
            routes: Vec::new(),
            boosts: [0.0; TEMPS.len()],
            boost_max: [1.0; TEMPS.len()],
            pity: 0.0,
            cards: Vec::new(),
            zaps: Vec::new(),
            mid_pick: false,
            laser_t: 0.0,
            storm_t: 0.0,
            swarm_t: 0.0,
            sentinel_t: 0.0,
            shot_n: 0,
            second_wave: false,
            hitstop: 0.0,
            tip: None,
            sfx: Vec::new(),
            x: Extra::default(),
            run: Run::new(0),
            foes: Vec::new(),
            bullets: Vec::new(),
            missiles: Vec::new(),
            ebullets: Vec::new(),
            beams: Vec::new(),
            lanes: Vec::new(),
            titan_lanes: Vec::new(),
            pending: Vec::new(),
            meteors: Vec::new(),
            pairs: Vec::new(),
            strikes: Vec::new(),
            jellies: Vec::new(),
            spores: Vec::new(),
            shards: Vec::new(),
            nodes: Vec::new(),
            res_t: 0.0,
            globs: Vec::new(),
            blocks: Vec::new(),
            holes: Vec::new(),
            capsules: Vec::new(),
            flare: None,
            wind: Vec2::ZERO,
            gold: 0.0,
            ambush_warn: 0.0,
            pickups: Vec::new(),
            gems: Vec::new(),
            banners: Vec::new(),
            waves: Vec::new(),
            rings: Vec::new(),
            flashes: Vec::new(),
            texts: Vec::new(),
            parts: Particles::new(light_tex),
            shake: 0.0,
            flash: 0.0,
            slowmo: 0.0,
            dark: 0.0,
            dark_goal: 0.0,
            warp: 0.0,
            heat: 0.0,
            scroll: 0.0,
            scroll_speed: 30.0,
            zone_a: Zone::Nova,
            zone_b: Zone::Nova,
            zedge: -1000.0,
            title_zone: 0,
            title_t: 0.0,
            pad: Pad {
                enabled: crate::idioma::by_finger()
                    || option_env!("PULSO_TOUCH").is_some()
                    || DEBUG && std::env::var("PULSO_DEDO").is_ok(),
                ..Default::default()
            },
            orden: Orden::default(),
            heart: 0.0,
            show_ghost: 0.0,
            blame: 0,
            cause: None,
            birth: None,
            portrait: None,
            forge: Forge::default(),
            pace: 0.0,
            burst: 0.0,
            held: 0.0,
            cut_foe: None,
            cut_tag: None,
            nest: Nest::default(),
            nova: Nova::default(),
            hole: Hoyo::default(),
            traps: Trampas::default(),
            rift: Rift::default(),
            land: Land::default(),
            hazards: Vec::new(),
            aim: 0.0,
            copies: Vec::new(),
            glass: None,
            duo: None,
            sala: None,
            pilot: 0,
            real: 0.0,
            clock: 0.0,
        }
    }

    // ───────────────────────── ciclo de la travesía ─────────────────────────

    /// Partida nueva: semilla nueva, cero progreso. Empieza eligiendo la primera ruta.
    pub fn start(&mut self) {
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64 as u32 ^ gen_range(0, u32::MAX);
        let seed = crate::guion::seed().map_or(seed, |s| s as u32);
        rand::srand(seed as u64);
        self.run = Run::new(seed);
        self.flota = Flota::default();
        self.hangar = None;
        self.power = None;
        self.cut = 0.0;
        self.spoils.clear();
        self.fear = Default::default();
        self.score = 0;
        self.mult = 1;
        self.chain = 0.0;
        self.hull = 3;
        self.hull_max = 3;
        self.coraza = Default::default();
        self.balanza = Default::default();
        self.shield_up = false;
        self.pulse = 0.35;
        self.boosts = [0.0; TEMPS.len()];
        self.pity = 0.0;
        self.mid_pick = false;
        self.second_wave = false;
        self.tip = None;
        self.alive = true;
        self.invuln = 2.0;
        self.player = vec2(self.bounds.x * 0.2, self.bounds.y * 0.5);
        self.pvel = Vec2::ZERO;
        self.options.clear();
        self.copies.clear();
        self.nest = Nest::default();
        self.cam = Cam::default();
        self.clear_field(true);
        self.rift.seen.clear();
        self.rift.count = 0;
        self.banners.clear();
        self.texts.clear();
        // cada partida arranca con una tarjeta a elegir
        self.run.picks_left = 1;
        self.offer_upgrade();
    }

    /// Vacía el escenario (al cambiar de zona o empezar).
    fn clear_field(&mut self, all: bool) {
        if all {
            self.foes.clear();
            self.meteors.clear();
            self.pickups.clear();
            self.gems.clear();
            self.cards.clear();
            self.zaps.clear();
        }
        self.flota.clear();
        self.x = Extra::default();
        self.nova = Nova::default();
        self.hole = Hoyo::default();
        self.traps = Trampas::default();
        self.hazards.clear();
        self.rift.leave();
        self.land = Land::default();
        self.aim = 0.0;
        self.ebullets.clear();
        self.beams.clear();
        self.pairs.clear();
        self.strikes.clear();
        self.jellies.clear();
        self.spores.clear();
        self.shards.clear();
        self.nodes.clear();
        self.globs.clear();
        self.blocks.clear();
        self.holes.clear();
        self.capsules.clear();
        self.events.clear();
        self.flare = None;
        self.wind = Vec2::ZERO;
        self.gold = 0.0;
        self.dark_goal = self.base_dark();
        self.boss = None;
        self.titan = None;
        self.intro = None;
        self.held = 0.0;
        self.cut_foe = None;
        self.cut_tag = None;
        self.forge = Forge::default();
        self.relics.clear();
        self.debris.clear();
        self.cam.goal = 1.0;
        if self.cam.turned {
            self.cam.turned = false;
            self.cam.spin = 0.0;
        }
        self.pending.clear();
    }

    /// Oscuridad de fondo: la ruta nocturna deja todo casi a oscuras.
    pub fn base_dark(&self) -> f32 {
        if self.run.modi == Modifier::Night {
            0.72
        } else {
            0.0
        }
    }

    pub fn snd(&mut self, s: Sfx) {
        if self.sfx.len() < 24 {
            self.sfx.push(s);
        }
    }

    pub fn offer_routes(&mut self) {
        if self.debt_calls() {
            // antes que cualquier ruta: hay una realidad que se quedó sola
            return;
        }
        if self.duo_on() {
            // entre dos, primero una tarjeta para el otro; la ruta la eligen por turnos
            self.duo_after_cards();
        } else {
            self.offer_routes_now();
        }
    }

    pub fn offer_routes_now(&mut self) {
        if self.run.visited.len() == wild_at(self.run.lap) {
            crate::mundo::invent(&self.run.mind);
        }
        self.settle_file();
        self.routes = routes(&Table {
            visited: &self.run.visited,
            total: self.run.cleared,
            known: self.run.file.full(),
            lap: self.run.lap,
            missing: &self.seals_left(),
        });
        self.pick = PickKind::Route;
        self.pick_t = 0.0;
        self.mode = Mode::Pick;
        self.pad.drag_id = None;
    }

    /// Un lugar que todavía no se abre (se muestra con candado cuando solo hay dos rutas).
    pub fn far_off(&self) -> Option<(Zone, usize)> {
        locked(&self.run.visited, self.run.lap).filter(|_| self.routes.len() == 2)
    }

    fn luck(&self) -> f32 {
        0.12 * self.run.cleared as f32
    }

    pub fn offer_upgrade(&mut self) {
        if !self.mid_pick && !self.spoils.is_empty() {
            // antes que las tarjetas: el poder de quien acabas de vencer
            self.pick = PickKind::Power;
            self.pick_t = 0.0;
            self.mode = Mode::Pick;
            self.pad.drag_id = None;
            self.snd(Sfx::Gather7);
            return;
        }
        self.deal(self.luck());
        self.pick = PickKind::Upgrade;
        self.pick_t = 0.0;
        self.mode = Mode::Pick;
        self.pad.drag_id = None;
        self.snd(Sfx::Card);
    }

    /// Reparte tres tarjetas. Lo que falte se llena con pactos, que no se acaban; desde la
    /// segunda vuelta siempre hay uno en la mesa.
    fn deal(&mut self, luck: f32) {
        let only_pacts = DEBUG && std::env::var("PULSO_PACTO").is_ok();
        let n = match self.run.lap {
            _ if only_pacts => 0,
            0 => 3,
            _ => 2,
        };
        // con el casco al tope, la tarjeta de casco ya no sale
        let mut have = self.run.taken.clone();
        if self.hull_cap() >= crate::coraza::HULL_TOP {
            have.extend([Upgrade::Hull; 2]);
        }
        self.offers = offer(&have, n, luck);
        let copies = self.run.regress > 0 && self.copies_wanted() < COPIES;
        let mut tries = 0;
        while self.offers.len() < 3 {
            let p = pact(self.hull_cap(), copies);
            let same = |u: &Upgrade| u.name() == p.name();
            tries += 1;
            if tries > 40 || !self.offers.iter().any(same) {
                self.offers.push(p);
            }
        }
    }

    /// Paga chispas por llevarte dos tarjetas de esta mesa en vez de una.
    pub fn buy_extra(&mut self) {
        if self.mode != Mode::Pick || self.pick != PickKind::Upgrade || self.pick_t < 0.35 {
            return;
        }
        if self.run.sparks < self.run.extra {
            self.snd(Sfx::Deny);
            return;
        }
        if DEBUG {
            println!("COMPRA {} {}", self.run.extra, self.run.visited.len());
        }
        self.run.sparks -= self.run.extra;
        self.run.extra = (self.run.extra as f32 * 1.6 / 50.0).round() as u32 * 50;
        self.run.picks_left += 1;
        self.snd(Sfx::Card);
    }

    /// Vuelve a la acción después de elegir una tarjeta a media oleada.
    pub fn resume_play(&mut self) {
        self.mid_pick = false;
        self.mode = Mode::Play;
        self.invuln = self.invuln.max(1.6);
        let p = self.player;
        self.ebullets.retain(|e| e.pos.distance(p) > 60.0);
        self.pad.drag_id = None;
    }

    /// Cambia las tres tarjetas a cambio de chispas (cada vez cuesta más).
    pub fn reroll(&mut self) {
        if self.mode != Mode::Pick || self.pick != PickKind::Upgrade || self.pick_t < 0.35 {
            return;
        }
        if self.run.sparks < self.run.reroll {
            self.snd(Sfx::Deny);
            return;
        }
        self.run.sparks -= self.run.reroll;
        self.run.reroll += 40;
        self.deal(self.luck() + 0.25);
        self.pick_t = 0.0;
        self.snd(Sfx::Card);
    }

    pub fn choose(&mut self, i: usize) {
        // a media oleada se espera un poco más, para no elegir sin querer
        if self.mode != Mode::Pick || self.pick_t < if self.mid_pick { 0.6 } else { 0.35 } {
            return;
        }
        match self.pick {
            PickKind::Power => {
                if self.pick_t > 0.6 && self.take_power(i) {
                    self.snd(Sfx::Fusion);
                    self.offer_upgrade();
                }
            }
            PickKind::Kin => {
                if self.pick_t > 1.4 {
                    self.birth = None;
                    self.offer_routes();
                }
            }
            PickKind::Call => {
                if self.pick_t > 1.4 {
                    self.snd(Sfx::Whoosh);
                    self.answer_call();
                }
            }
            PickKind::Gift => self.duo_give(i),
            PickKind::Wait => {}
            PickKind::Ship => self.hangar_pick(i),
            PickKind::Route => {
                if self.duo_on() {
                    self.duo_pick(i);
                } else if let Some(r) = self.routes.get(i).copied() {
                    self.snd(Sfx::Whoosh);
                    self.enter_zone(r);
                } else {
                    self.snd(Sfx::Deny);
                }
            }
            PickKind::Upgrade => {
                if let Some(u) = self.offers.get(i).copied() {
                    self.snd(if u.rarity() == Rarity::Fusion {
                        Sfx::Fusion
                    } else {
                        Sfx::Choose
                    });
                    self.apply_upgrade(u);
                    self.run.picks_left = self.run.picks_left.saturating_sub(1);
                    if self.run.picks_left > 0 {
                        self.offer_upgrade();
                    } else if self.mid_pick {
                        self.resume_play();
                    } else {
                        self.after_upgrades();
                    }
                }
            }
        }
    }

    fn after_upgrades(&mut self) {
        if self.birth.is_some() && self.run.zone != Zone::Heart {
            self.pick = PickKind::Kin;
            self.pick_t = 0.0;
            self.mode = Mode::Pick;
            self.snd(Sfx::Beat);
            return;
        }
        self.offer_routes();
    }

    /// Empieza otra vuelta, una capa más afuera.
    pub fn next_lap(&mut self) {
        self.run.lap += 1;
        // en la vuelta que sigue, la cuenta empieza de cero (y si te la quitaron, volvió a caer)
        self.run.abuse = 0.0;
        self.run.pits = 0;
        if self.run.dark == crate::eclipse::Dark::Taken {
            self.run.dark = crate::eclipse::Dark::Falling;
        }
        self.run.visited.clear();
        self.run.slammed = false;
        self.run.forged = false;
        self.run.encore = None;
        self.run.second = false;
        self.run.seen.clear();
        // un viaje nuevo de verdad: otro expediente que llenar y otros sellos que romper
        self.run.file = self.run.file.again(self.run.lap);
        self.run.seals.clear();
        self.run.nemesis = NemesisInfo {
            name: boss_name(0),
            theme: self.run.nemesis.theme,
            meetings: 0,
            down: false,
        };
        let z = OLD[gen_range(0, OLD.len())];
        self.run.zone = z;
        self.run.modi = Modifier::Calm;
        self.zone_a = z;
        self.zone_b = z;
        self.zedge = -1000.0;
        self.birth = None;
        self.banners.clear();
        self.banner(
            format!("VUELTA {}", self.run.lap + 1),
            "UNA CAPA MÁS AFUERA · TODO MÁS RÁPIDO Y MÁS DURO",
            Ramp::Red,
        );
    }

    #[track_caller]
    pub fn apply_upgrade(&mut self, u: Upgrade) {
        if DEBUG {
            println!(
                "TOMA {} {} {u:?}",
                std::panic::Location::caller(),
                self.run.visited.len()
            );
        }
        self.run.taken.push(u);
        self.log(Mark::Card(u));
        let mut blood = u == Upgrade::Hull;
        let r = &mut self.run;
        match u {
            Upgrade::Cannon => r.cannon += 1,
            Upgrade::Trigger => r.rate *= 1.18,
            Upgrade::Power => r.damage *= 1.25,
            Upgrade::Missiles => r.missiles += 1,
            Upgrade::Option => r.options += 1,
            Upgrade::Tail => r.tail = true,
            Upgrade::Pierce => r.pierce += 1,
            Upgrade::Ricochet => r.ricochet = true,
            Upgrade::Magnet => r.magnet += 26.0,
            Upgrade::Hull => {}
            Upgrade::Resonance => r.resonance += 0.6,
            Upgrade::Overload => r.overload = true,
            Upgrade::Shrapnel => r.shrapnel = true,
            Upgrade::Shield => {
                r.shield = true;
                self.shield_up = true;
            }
            Upgrade::Clock => r.clock += 0.35,
            Upgrade::Orbit => r.orbit += 1,
            Upgrade::Crit => r.crit += 0.12,
            Upgrade::Arc => r.arc += 1,
            Upgrade::Greed => r.greed += 0.5,
            Upgrade::Phoenix => r.phoenix = true,
            Upgrade::Reserve => r.reserve = true,
            Upgrade::SunLance => r.sun_lance = true,
            Upgrade::Hive => r.hive = true,
            Upgrade::Sentinels => r.sentinels = true,
            Upgrade::Tempest => r.tempest = true,
            Upgrade::DoubleWave => r.double_wave = true,
            Upgrade::Regression => r.regress += 1,
            Upgrade::Pact(a, b) => {
                match a {
                    Boon::Fury => r.damage *= 1.2,
                    Boon::Haste => r.rate *= 1.12,
                    Boon::Blood => blood = true,
                    Boon::Time => r.clock += 0.3,
                    Boon::Pulse => r.resonance += 0.4,
                    Boon::Copy => r.regress += 1,
                }
                match b {
                    Bane::Swift => r.swift *= 1.08,
                    Bane::Horde => r.horde *= 0.88,
                    Bane::Eyes => r.eyes *= 0.78,
                    Bane::Glass if self.balanza.caged > 0 => self.balanza.caged -= 1,
                    Bane::Glass => {
                        self.hull_max = (self.hull_max - 1).max(1);
                        self.hull = self.hull.min(self.hull_max);
                    }
                    Bane::Hunters => r.hunters += 1,
                    Bane::Drought => r.drought *= 0.75,
                }
            }
        }
        if blood {
            self.raise_hull();
        }
        while self.options.len() < self.run.options as usize {
            self.options.push(self.player);
        }
        if self.run.regress > 0 {
            let n = self.copies_wanted();
            let at = self.copies.last().copied().unwrap_or(self.player);
            self.copies.resize(n, at);
        }
    }

    /// En dos lugares de la primera vuelta, cuando cae el jefe llega otro que nadie esperaba: el que
    /// gira el mundo (`true`) y, más adelante, el que se arma con lo que dejaste tirado. Así nadie le
    /// quita su sitio al jefe del lugar.
    fn pick_encore(&self, zone: Zone) -> Option<bool> {
        if self.run.lap > 0 || self.duo_on() {
            return None;
        }
        let n = self.run.visited.len();
        let mine = |z: Zone| matches!(z, Zone::Rust | Zone::Coral | Zone::Station | Zone::Corona);
        // los que quedan para más adelante
        let later = ZONES
            .iter()
            .filter(|z| mine(**z) && **z != zone && !self.run.visited.contains(z))
            .count();
        if !(mine(zone) || matches!(zone, Zone::Sea | Zone::City) && later == 0) {
            return None;
        }
        if !self.run.slammed {
            (n >= 1 || later == 0).then_some(true)
        } else if !self.run.forged {
            (n >= 5 || later == 0).then_some(false)
        } else {
            None
        }
    }

    /// Cayó el jefe del lugar, y con lo que quedó de él se está armando otro.
    fn begin_encore(&mut self, next: BossPlan) {
        self.note(&format!("segundo jefe {:?}", next.kind));
        self.run.boss = next;
        self.run.second = true;
        self.stage = Stage::Warning;
        self.stage_t = 0.0;
        self.begin_intro();
        let at = vec2(self.bounds.x - 6.0, self.bounds.y * 0.5);
        if self.hull <= 1 {
            self.drop_pickup(at, Boost::Repair);
        } else {
            self.drop_cycle(at);
        }
    }

    pub fn enter_zone(&mut self, r: Route) {
        // estos dos traen su propio guion
        let star = matches!(r.zone, Zone::Nova | Zone::Hole);
        let nemesis_due = !self.run.nemesis.down
            && !star
            && match self.run.visited.len() {
                _ if r.zone == Zone::Heart => true,
                2 | 3 => self.run.nemesis.meetings == 0,
                6 | 7 => self.run.nemesis.meetings <= 1,
                _ => false,
            };
        // el mercader pasa seguro dos veces: al principio y cuando ya tienes con qué comprar
        let shops = self.run.seen.iter().filter(|e| **e == Ev::Merchant).count();
        let n = self.run.visited.len();
        let shop_due =
            !star && r.zone != Zone::Heart && (n >= 1 && shops == 0 || n >= 5 && shops == 1 || n >= 8 && shops == 2);
        self.run.zone = r.zone;
        self.run.modi = r.modi;
        self.run.boss = r.boss;
        self.run.slammed |= r.boss.kind == BossKind::Forged(true);
        self.run.second = false;
        self.run.encore = self.pick_encore(r.zone).map(|slam| {
            if slam {
                self.run.slammed = true;
            } else {
                self.run.forged = true;
            }
            crate::forja::encore(slam)
        });
        if r.zone != Zone::Heart {
            self.run.visited.push(r.zone);
        }
        self.log(Mark::Zone(r.zone));
        self.debt_notice();
        if r.zone == Zone::Heart {
            if let Some(m) = self.run.mind.melody(12) {
                self.run.motif = m;
                self.run.mind.say("ESTA MÚSICA LA HICE CON TU VUELO.");
            }
        }
        if r.zone == Zone::Wild {
            self.run
                .mind
                .say("HICE ESTE LUGAR PENSANDO EN TI. TIENE TODO LO QUE TE CUESTA.");
        }
        self.clear_field(false);
        self.calm_coraza();
        self.run.mind.blink();
        self.show_ghost = 0.0;
        let len = waves_len(r.zone);
        let must = if nemesis_due {
            Some(Ev::Nemesis)
        } else if shop_due {
            Some(Ev::Merchant)
        } else {
            None
        };
        let first = self.run.depth() < 1.5 && self.run.lap == 0;
        self.schedule = if star {
            // la estrella trae su propio guion
            Vec::new()
        } else {
            schedule(r.zone, r.modi, len, must, &self.run.seen, first)
        };
        if nemesis_due && shop_due {
            self.schedule.push((len * 0.32, Ev::Merchant));
        }
        for _ in 0..if star { 0 } else { self.run.hunters.min(3) } {
            // cazadores que trajo un pacto
            self.schedule.push((gen_range(len * 0.3, len * 0.8), Ev::Elite));
        }
        self.schedule.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.bend_schedule();
        let seen = self.run.seen.contains(&Ev::Colossus);
        let giant = self.run.visited.len() >= 3 && !seen && !star && r.zone != Zone::Heart;
        if giant {
            // el tercer escenario de cada vuelta termina con un coloso
            self.schedule.push((len - 3.0, Ev::Colossus));
        }
        self.mode = Mode::Play;
        self.stage = Stage::Intro;
        self.stage_t = 0.0;
        self.spawn_t = 3.5;
        // el mirador: hacia la mitad, cuando el suelo ya mostró algo raro
        let look = len * gen_range(0.42, 0.56);
        if r.zone != Zone::Heart && !star {
            self.schedule.push((look, Ev::Vista));
            // y una realidad alterna: en la primera, pronto; después, lejos del mirador
            let at = if first {
                len * gen_range(0.20, 0.28)
            } else if gen_range(0, 2) == 0 {
                len * gen_range(0.12, 0.26)
            } else {
                len * gen_range(0.68, 0.80)
            };
            // (salvo cuando viene el coloso: serían dos cosas largas en el mismo lugar)
            if !giant && !(DEBUG && std::env::var("PULSO_SINGRIETA").is_ok()) {
                self.schedule.push((at, Ev::Rift));
            }
            self.schedule.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        self.supply_t = gen_range(18.0, len - 10.0);
        // el lugar se ve primero desde el espacio y la cámara cae hasta tu nave
        self.zone_a = r.zone;
        self.zone_b = r.zone;
        self.zedge = -1000.0;
        self.scroll_speed = 60.0;
        self.warp = 0.0;
        self.banners.clear();
        if star {
            self.supply_t = 999.0;
            if r.zone == Zone::Nova {
                self.start_nova();
            } else {
                self.start_hole();
            }
        }
        self.duo_zone();
        self.arrive();
    }

    pub fn enter_over(&mut self) {
        self.x = Extra::default();
        self.nest = Nest::default();
        self.hazards.clear();
        self.rift.leave();
        self.duo_over();
        self.make_portrait();
        self.mode = Mode::Over;
        self.over_t = 0.0;
        self.pad.drag_id = None;
    }

    // ───────────────────────── controles ─────────────────────────

    pub fn inset(&self) -> f32 {
        match (self.pad.enabled, cfg!(target_os = "ios")) {
            (false, _) => 0.0,
            (true, true) => 18.0,
            (true, false) => 14.0,
        }
    }

    /// Botones táctiles: (centro, radio) de pausa y de Pulso.
    pub fn touch_buttons(&self) -> [(Vec2, f32); 2] {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let r = vw - self.inset();
        [(vec2(r - 10.0, 42.0), 7.0), (vec2(r - 22.0, vh - 24.0), 13.0)]
    }

    pub fn touch_start(&mut self, id: u64, p: Vec2) {
        let [(pc, pr), (uc, ur)] = self.touch_buttons();
        if p.distance(pc) < pr + 8.0 {
            self.pad.pause = true;
            return;
        }
        if self.paused {
            return;
        }
        // volando a ciegas, otro dedo sirve para avisarle al compañero cuál es su carril
        if self.pad.drag_id.is_some() && p.distance(uc) > ur + 6.0 && self.duo_tap(p) {
            return;
        }
        // la definitiva y el Pulso están uno al lado del otro: gana el más cercano
        let (dc, dr) = self.ult_button();
        if let Some((sc, sr)) = self.swap_button() {
            if p.distance(sc) < sr + 6.0 && p.distance(sc) - sr < p.distance(dc) - dr {
                self.orden.cambia = true;
                return;
            }
        }
        let near = p.distance(dc) < p.distance(uc) + dr - ur;
        if self.run.ult.is_some() && near && p.distance(dc) < dr + 10.0 {
            if self.ult_ready() || self.army_ready() {
                self.orden.ulti = true;
                return;
            }
            if self.pad.drag_id.is_some() {
                // no estaba lista: que no se vaya el Pulso por error
                self.snd(Sfx::Deny);
                return;
            }
        }
        if (self.pulse >= 1.0 || self.pit_open()) && p.distance(uc) < ur + 6.0 {
            self.orden.pulso = true;
            return;
        }
        if self.pad.drag_id.is_none() {
            self.pad.drag_id = Some(id);
            self.pad.last = p;
            self.pad.tap = Some((id, p, macroquad::miniquad::date::now()));
        } else {
            // segundo dedo: suelta el Pulso
            self.orden.pulso = true;
        }
    }

    pub fn touch_move(&mut self, id: u64, p: Vec2) {
        // un dedo que sigue apoyado después de tocar una carta también mueve la nave
        if self.pad.drag_id.is_none() && self.mode == Mode::Play && !self.paused {
            self.pad.drag_id = Some(id);
            self.pad.last = p;
        }
        if self.pad.drag_id == Some(id) {
            self.orden.arrastre += self.drag_to_world(p - self.pad.last) * TOUCH_SENS;
            self.pad.last = p;
        }
    }

    pub fn touch_end(&mut self, id: u64) {
        if let Some((_, at, when)) = self.pad.tap.take_if(|t| t.0 == id) {
            // apoyó y levantó sin moverse: fue un toque, no un arrastre
            if macroquad::miniquad::date::now() - when < 0.28 && self.pad.last.distance(at) < 7.0 {
                self.duo_tap(at);
            }
        }
        if self.pad.drag_id == Some(id) {
            self.pad.drag_id = None;
        }
    }

    // ───────────────────────── efectos ─────────────────────────

    pub fn push_wave(&mut self, pos: Vec2, strength: f32, speed: f32) {
        if self.waves.len() >= 8 {
            self.waves.remove(0);
        }
        self.waves.push(Wave {
            pos,
            r: 0.0,
            speed,
            strength,
        });
    }

    pub fn ring_fx(&mut self, pos: Vec2, speed: f32, life: f32, ramp: Ramp) {
        self.rings.push(RingFx {
            pos,
            r: 0.0,
            speed,
            life,
            max: life,
            ramp,
        });
    }

    pub fn flash_light(&mut self, pos: Vec2, color: Vec3, radius: f32, intensity: f32, life: f32) {
        if self.flashes.len() > 24 {
            self.flashes.remove(0);
        }
        self.flashes.push(Flash {
            light: Light {
                pos,
                z: 20.0,
                radius,
                color,
                intensity,
            },
            life,
            max: life,
        });
    }

    pub fn float_text(&mut self, pos: Vec2, text: impl Into<String>, ramp: Ramp) {
        if self.texts.len() > 30 {
            self.texts.remove(0);
        }
        self.texts.push(FloatText {
            pos,
            text: text.into(),
            life: 1.0,
            ramp,
        });
    }

    pub fn banner(&mut self, title: impl Into<String>, sub: impl Into<String>, ramp: Ramp) {
        self.banners.push(Banner {
            title: title.into(),
            sub: sub.into(),
            ramp,
            life: 3.2,
        });
        if self.banners.len() > 3 {
            self.banners.remove(0);
        }
    }

    pub fn boom(&mut self, pos: Vec2, size: f32, ramp: Ramp) {
        self.snd(if size >= 8.0 {
            Sfx::Boom3
        } else if size > 4.5 {
            Sfx::Boom2
        } else {
            Sfx::Boom1
        });
        self.parts
            .burst(pos, ramp, (10.0 + size * 6.0) as usize, 70.0 + size * 12.0, 0.7);
        if size > 5.0 {
            self.parts.burst(pos, Ramp::Steel, (size * 2.0) as usize, 110.0, 0.4);
            self.ring_fx(pos, 80.0 + size * 10.0, 0.4, ramp);
            self.push_wave(pos, 0.3 + size * 0.05, 230.0);
        }
        self.flash_light(pos, ramp_rgb(ramp), 40.0 + size * 8.0, 1.6, 0.35);
        self.shake = self.shake.max(1.0 + size * 0.25);
    }

    pub fn add_score(&mut self, base: u64, pos: Vec2, show: bool) {
        let gold = if self.gold > 0.0 { 3 } else { 1 };
        // mientras más alterado, mejor paga
        let pts = base * self.mult as u64 * gold * (10 + self.run.alert as u64) / 10;
        let pts = (pts as f64 * self.crown_pay() as f64) as u64;
        self.score += pts;
        if show {
            self.float_text(pos, format!("+{}", fmt_num(pts)), Ramp::Gold);
        }
    }

    pub fn spawn_gems(&mut self, pos: Vec2, n: u32) {
        for _ in 0..n.min(30) {
            if self.gems.len() > 260 {
                break;
            }
            self.gems.push(Gem {
                pos,
                vel: rand_dir() * gen_range(20.0, 70.0),
                life: 9.0,
                big: gen_range(0, 6) == 0,
            });
        }
    }

    pub fn drop_pickup(&mut self, pos: Vec2, kind: Boost) {
        if self.barred(if kind == Boost::Repair {
            Guard::Mend
        } else {
            Guard::Caps
        }) {
            // bajo candado: en su lugar, chispas
            self.spawn_gems(pos, 6);
            return;
        }
        self.pity = 0.0;
        self.pickups.push(Pickup {
            pos,
            vel: vec2(gen_range(-30.0, 10.0), gen_range(-30.0, 30.0)),
            kind,
            cycle: None,
            home: false,
            life: 12.0,
            t: gen_range(0.0, 6.0),
        });
    }

    /// Cápsula que rota entre tres ventajas: la que esté a la vista al tocarla es la tuya.
    pub fn drop_cycle(&mut self, pos: Vec2) {
        self.drop_pickup(pos, Boost::Spread);
        if let Some(k) = self.pickups.last_mut() {
            k.cycle = Some(Boost::three());
            k.t = 0.0;
            k.life = 14.0;
        }
    }

    #[track_caller]
    pub fn drop_card(&mut self, pos: Vec2) {
        if DEBUG {
            println!("SUELTA {} {}", std::panic::Location::caller(), self.run.visited.len());
        }
        self.cards.push(CardDrop {
            pos,
            vel: vec2(-30.0, 0.0),
            t: 0.0,
        });
    }

    /// ¿Está activa esta ventaja temporal?
    pub fn temp(&self, b: Boost) -> bool {
        b.slot().is_some_and(|i| self.boosts[i] > 0.0)
    }

    pub fn pulse_max(&self) -> f32 {
        if self.run.reserve {
            2.0
        } else {
            1.0
        }
    }

    pub fn charge_pulse(&mut self, k: f32) {
        let k = if self.barred(Guard::Pulse) { 0.0 } else { k };
        // la tuya es la que mejor lo carga: a las demás les cuesta un 30% más
        let k = if self.run.form == Form::Own { k } else { k / 1.3 };
        let before = self.pulse.floor();
        self.pulse = (self.pulse + k).min(self.pulse_max());
        if self.pulse.floor() > before {
            self.float_text(self.player + vec2(0.0, -14.0), "PULSO LISTO", Ramp::Cyan);
            self.snd(Sfx::PulseReady);
        }
    }

    /// Posiciones de los escudos que giran alrededor de la nave (tarjeta ÓRBITA).
    pub fn orbitals(&self) -> Vec<Vec2> {
        let n = if self.barred(Guard::Orbit) { 0 } else { self.run.orbit };
        (0..n)
            .map(|i| self.player + Vec2::from_angle(self.time * 3.2 + i as f32 * TAU / n as f32) * 15.0)
            .collect()
    }

    /// La nave gemela vuela reflejada de arriba abajo; en la supernova, al otro lado del centro.
    pub fn twin_pos(&self) -> Vec2 {
        if self.nova.round() {
            return self.nova.core * 2.0 - self.player;
        }
        let y = 14.0 + (self.bounds.y - 6.0) - self.player.y;
        // en el centro no se enciman
        let gap = y - self.player.y;
        let y = if gap.abs() < 20.0 {
            self.player.y + if gap < 0.0 { -20.0 } else { 20.0 }
        } else {
            y
        };
        vec2(self.player.x, y)
    }

    pub fn twin_aim(&self) -> f32 {
        if self.nova.round() {
            self.aim + PI
        } else {
            self.aim
        }
    }

    /// Velocidad de las balas enemigas.
    pub fn bspeed(&self) -> f32 {
        (0.92 + 0.08 * self.run.late(0.42)) * self.run.swift.min(1.5) * (1.0 + 0.18 * self.run.push())
    }

    /// Lo que jala balas, rocas y chispas.
    pub fn wells(&self) -> Vec<(Vec2, f32)> {
        let mut v = self.lenses();
        if self.centered() && self.nova.pull > 0.05 {
            v.push((self.nova.core, self.nova.pull));
        }
        v
    }

    /// Lo que además dobla la luz.
    pub fn lenses(&self) -> Vec<(Vec2, f32)> {
        let mut v: Vec<(Vec2, f32)> = self.holes.iter().map(|h| (h.pos, h.strength())).collect();
        if self.in_nova() && self.nova.hole > 0.05 {
            v.push((self.nova.core, self.nova.hole));
        }
        if let Some(p) = self.flota.pit.as_ref().filter(|p| p.r() > 2.0) {
            v.push((p.pos, p.r() / 17.0));
        }
        if self.in_hole() && self.nova.act == Act::Maw {
            // la singularidad dobla la luz a su alrededor; menos mientras más chica
            if let Some(b) = &self.boss {
                let mut c = Vec::new();
                b.bodies(&mut c);
                v.extend(c.into_iter().map(|(p, r)| (p, r / 30.0)));
            }
        }
        v
    }

    /// Ángulo con el que se dibuja tu nave.
    pub fn heading(&self) -> f32 {
        self.aim + self.bank
    }

    /// Un vector de tu nave (adelante = +x) puesto en el mundo.
    pub fn ahead(&self, v: Vec2) -> Vec2 {
        rot(v, self.aim)
    }

    pub fn zone_ambient(&self) -> Vec3 {
        if self.in_hole() && self.mode != Mode::Title {
            let k = if self.hole_deep() {
                0.1 + 0.9 * self.nova.glow.min(1.0)
            } else {
                1.0 - 0.85 * self.hole.red
            };
            return self.run.zone.ambient() * k;
        }
        if self.in_nova() && self.mode != Mode::Title && self.nest.depth == 0 {
            let base = if self.nova.round() {
                vec3(0.36, 0.33, 0.48)
            } else {
                vec3(0.46, 0.30, 0.32)
            };
            return base * (0.08 + 0.92 * self.nova.glow.min(1.0));
        }
        let k = if self.zedge > self.bounds.x {
            0.0
        } else {
            1.0 - (self.zedge / self.bounds.x).clamp(0.0, 1.0)
        };
        let mut a = self.zone_a.ambient().lerp(self.zone_b.ambient(), k);
        if self.nest.depth > 0 {
            a = self.nest.tint() * 0.12 + vec3(0.32, 0.26, 0.42);
        }
        a * (1.0 - 0.88 * self.dark) * self.titan_dim()
    }

    pub fn final_foe(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Final)
    }

    pub fn nemesis_foe(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Nemesis)
    }

    pub fn elite_foe(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.role == Role::Elite)
    }

    /// Terrenos que ve el shader. En la dimensión del portal todo es el Corazón.
    pub fn terrain(&self) -> Vec2 {
        if self.nest.depth > 0 {
            Vec2::splat(6.0)
        } else if self.x.pocket > 0.0 {
            Vec2::splat(Zone::Heart.id())
        } else {
            vec2(self.zone_a.id(), self.zone_b.id())
        }
    }

    /// Dentro del portal la imagen usa la paleta retro.
    pub fn retro(&self) -> bool {
        self.x.pocket > 0.0
    }

    /// Qué tan fuerte debe sonar la capa intensa de la música (0..1).
    pub fn intensity(&self) -> f32 {
        if self.mode != Mode::Play || self.paused {
            return 0.0;
        }
        match self.stage {
            // adentro del agujero, esta capa es la misma canción al revés
            _ if self.in_hole() && self.hole_deep() => self.hole.back,
            _ if self.in_hole() => 0.35 + 0.65 * (self.nova.t / crate::hoyo::DISK_LEN).min(1.0),
            Stage::Boss | Stage::Warning => 1.0,
            _ if self.in_nova() => match self.nova.act {
                // cada capa suena con más prisa que la anterior
                Act::Shells => 0.18 + 0.14 * self.nova.shell.max(0) as f32,
                Act::Dusk => 0.1,
                _ => 0.95,
            },
            _ if self.colossus().is_some() => 1.0,
            _ if self.nest.depth > 0 => 0.6,
            _ if self.nemesis_foe().is_some() || self.elite_foe().is_some() => 0.9,
            Stage::Waves => (0.25 + 0.3 * self.events.len() as f32 + 0.02 * self.foes.len() as f32).min(0.8),
            _ => 0.1,
        }
    }

    // ───────────────────────── actualización ─────────────────────────

    pub fn update(&mut self, real_dt: f32) {
        self.clock += real_dt as f64;
        crate::flota::set_hitbox(self.run.form.hit());
        self.update_duo(real_dt);
        if self.paused || self.mode == Mode::Pick || self.duo_lost_signal() {
            if self.mode == Mode::Pick {
                self.pick_t += real_dt;
                self.flash = (self.flash - real_dt * 2.5).max(0.0);
                self.shake = 0.0;
                self.fx.update(real_dt);
                self.update_hangar(real_dt);
            }
            self.orden.arrastre = Vec2::ZERO;
            return;
        }
        self.slowmo = (self.slowmo - real_dt).max(0.0);
        self.hitstop = (self.hitstop - real_dt).max(0.0);
        let mut dt = real_dt * if self.slowmo > 0.0 { 0.35 } else { 1.0 };
        if self.hitstop > 0.0 {
            dt *= 0.08;
        }
        if self.cut > 0.0 {
            // mientras cruza el corte, el mundo contiene la respiración
            self.cut = (self.cut - real_dt).max(0.0);
            if self.cut <= 0.0 {
                self.cut_foe = None;
                self.cut_tag = None;
            }
            dt *= if self.cut > 0.18 { 0.05 } else { 0.5 };
        }
        // el mundo puede ir más lento (o más rápido) que tu nave
        let mut wdt = dt;
        if self.mode == Mode::Play {
            if self.temp(Boost::Slow) {
                wdt *= 0.45;
            }
            wdt *= self.x.time_k();
            let k = self.hole_tempo(real_dt);
            if k < 0.0 && self.nest.zoom.is_none() {
                self.rewind(-k * wdt);
            }
            wdt *= k.max(0.0) * self.rift_tempo(real_dt) * self.fenix.tempo() * self.power_tempo() * self.gaze_tempo();
            wdt *= self.walk_tempo(real_dt);
        }
        self.time += dt;
        self.update_card(real_dt);
        self.update_gaze(real_dt);
        self.shake *= (1.0 - real_dt * 7.0).max(0.0);
        self.flash = (self.flash - real_dt * 2.5).max(0.0);
        self.warp = (self.warp - real_dt * 0.5).max(0.0);
        self.dark += (self.dark_goal - self.dark) * (1.0 - (-2.5 * dt).exp());
        self.heat = (self.heat - dt * 0.8).max(0.0);
        if let Some(t) = &mut self.tip {
            t.2 -= real_dt;
            if t.2 <= 0.0 {
                self.tip = None;
            }
        }

        // terreno
        self.scroll = (self.scroll + self.scroll_speed * wdt).rem_euclid(SCROLL_WRAP);
        if self.zedge > -MARGIN - 2.0 {
            self.zedge -= self.scroll_speed * wdt;
            if self.zedge <= -MARGIN - 2.0 {
                self.zone_a = self.zone_b;
                self.zedge = -1000.0;
            }
        }

        if self.mode == Mode::Play {
            self.run.mind.speak(real_dt);
            self.heart = (self.heart - real_dt * 1.4).max(0.0);
            if std::mem::take(&mut self.run.mind.fresh) {
                self.snd(Sfx::Beat);
                self.heart = 1.0;
            }
        }
        match self.mode {
            Mode::Title => self.update_title(dt),
            Mode::Play => {
                if std::mem::take(&mut self.orden.cambia) {
                    self.swap_power();
                }
                if std::mem::take(&mut self.orden.ulti) {
                    self.cast_ult();
                }
                self.update_play(wdt, dt);
                self.update_fenix(real_dt);
                if self.mode == Mode::Play {
                    self.update_power(dt);
                    self.update_fear(dt);
                    self.swap_t += real_dt;
                }
                self.flota.wait -= dt;
                if self.flota.due && self.flota.wait <= 0.0 && self.hangar_ok() {
                    self.open_hangar();
                }
            }
            Mode::Over => {
                self.over_t += real_dt;
                self.scroll_speed += (14.0 - self.scroll_speed) * (1.0 - (-dt).exp());
                self.update_world(dt, dt);
            }
            Mode::Pick => {}
        }
        self.update_fx(dt, real_dt);
        self.fx.update(real_dt);
        if self.mode == Mode::Play {
            self.mood_fx();
        }
        self.update_cam(real_dt);
        self.update_debris(dt);
        if self.mode != Mode::Title && self.nest.depth == 0 && !self.nest.busy() && self.rift.inside().is_none() {
            self.update_relics(wdt);
        }
        self.orden.arrastre = Vec2::ZERO;
        self.orden.pulso = false;
    }

    /// La portada cambia de lugar con un fundido.
    pub fn title_fade(&self) -> f32 {
        let k = (self.title_t / 0.6).min((6.0 - self.title_t) / 0.4).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    fn update_title(&mut self, dt: f32) {
        // el terreno recorre los cinco escenarios
        self.title_t += dt;
        let goal = if self.zedge > -MARGIN - 2.0 { 240.0 } else { 60.0 };
        self.scroll_speed += (goal - self.scroll_speed) * (1.0 - (-dt).exp());
        if self.title_t > 6.0 {
            self.title_t = 0.0;
            const TOUR: [Zone; 11] = [
                Zone::Nova,
                Zone::Hole,
                Zone::Sea,
                Zone::Rust,
                Zone::City,
                Zone::Coral,
                Zone::Station,
                Zone::Eden,
                Zone::Crystal,
                Zone::Corona,
                Zone::Heart,
            ];
            self.title_zone = (self.title_zone + 1) % TOUR.len();
            self.zone_a = self.zone_b;
            self.zone_b = TOUR[self.title_zone];
            self.zedge = -1000.0;
            self.zone_a = self.zone_b;
        }
        let b = self.bounds;
        self.player = vec2(
            b.x * 0.60 + (self.time * 0.7).sin() * 14.0,
            b.y * 0.46 + (self.time * 1.1).sin() * b.y * 0.12,
        );
        self.bank = (self.time * 1.1).cos() * 0.25;
        if gen_range(0.0, 1.0) < dt * 30.0 {
            self.parts.spark(
                self.player - vec2(6.0, 0.0),
                vec2(-gen_range(40.0, 90.0), gen_range(-8.0, 8.0)),
                gen_range(0.2, 0.5),
                2.0,
                Ramp::Cyan,
                1,
                gen_range(0, 3) == 0,
            );
        }
    }

    /// Un cuadro con la grieta abierta: la oleada, el jefe y el calendario de este lado esperan.
    fn update_alternate(&mut self, dt: f32, pdt: f32) {
        self.run.time += dt;
        self.run.seal_t += dt;
        self.run.clean += dt;
        let goal = self.rift_pace();
        self.scroll_speed += (goal - self.scroll_speed) * (1.0 - (-1.4 * dt).exp());
        if self.alive {
            self.update_player(pdt);
        } else {
            self.over_t += pdt;
            if self.over_t > 2.6 {
                self.enter_over();
                return;
            }
        }
        // donde el tiempo camina contigo, tus balas también esperan
        let own = if self.rift.is(World::Still) { dt } else { pdt };
        self.update_world(dt, own);
        self.update_rift(dt, pdt);
        if self.rift.phase == Phase::Warn {
            self.update_events(dt);
        }
        self.update_extra(dt);
        self.update_traps(dt);
        self.update_debt(dt);
        self.collisions();
        self.update_weak(dt);
        self.duo_shut_rift();
    }

    fn update_play(&mut self, dt: f32, pdt: f32) {
        self.hazards.clear();
        if self.duo_fallen() {
            // estás en el mundo del otro: el tuyo se queda quieto
            self.update_fallen(self.real);
            return;
        }
        if self.nest.busy() || self.nest.breach > 0.0 || self.nest.prize > 0.0 {
            if self.update_nest(dt, pdt) {
                return;
            }
            if self.nest.depth > 0 {
                self.update_inside(dt, pdt);
                return;
            }
        }
        if self.rift.on() {
            self.update_alternate(dt, pdt);
            return;
        }
        if self.x.pocket > 0.0 {
            // dentro del portal el escenario espera
            self.scroll_speed += (150.0 - self.scroll_speed) * (1.0 - (-2.0 * dt).exp());
            if self.alive {
                self.update_player(pdt);
            }
            self.update_world(dt, pdt);
            self.update_pocket(dt);
            self.collisions();
            return;
        }
        self.stage_t += dt;
        // con la coraza puesta, la cuenta corre a la mitad: venir muy fuerte no la reemplaza
        self.pace = (self.pace + dt / self.boss_pace() * self.dread()).min(0.1);
        self.tick_read(dt);
        if DEBUG
            && self.stage == Stage::Boss
            && self.stage_t > 240.0
            && (self.stage_t / 120.0).floor() != ((self.stage_t - dt) / 120.0).floor()
        {
            // una pelea que no se acaba: qué está pasando
            let mut at = Vec::new();
            if let Some(b) = &self.boss {
                b.targets(&mut at);
            }
            println!(
                "ATORADO {:.0}s {:?} staging={} debut={} lead={:.1} intro={:?} carta={:?} jefe={:?} vital={:?} blancos={:?} mundo={:?} cam={:.2} yo={:?} miedo={:?}/{:.1} dread={:.2} pace={:.2} fatiga={:.1} grieta={} bolsa={:.1} nave={:?} balas={} ebalas={} titan={} leyendo={} frena={:?}",
                self.stage_t,
                self.run.boss.kind,
                self.staging(),
                self.debut(),
                self.lead,
                self.intro_state(),
                self.card.is_some(),
                self.boss.as_ref().map(|b| (b.hp(), b.dead())),
                self.boss.as_ref().map(|b| b.vital()),
                at,
                self.bounds,
                self.cam.zoom,
                self.player,
                self.fear.of,
                self.fear.open,
                self.dread(),
                self.pace,
                self.fatigue(),
                self.rift.on(),
                self.x.pocket,
                self.run.form,
                self.bullets.len(),
                self.ebullets.len(),
                self.titan.is_some(),
                self.reading(),
                (self.cut, self.slowmo, self.paused),
            );
        }
        self.run.time += dt;
        self.run.seal_t += dt;
        self.run.clean += dt;
        let star = self.centered();
        if !star && self.run.zone != Zone::Heart && self.aim != 0.0 {
            // vienes de una realidad donde se mira para el otro lado
            self.aim_ship(pdt);
        }
        if self.in_nova() {
            self.update_nova(dt, pdt);
        } else if star {
            self.update_hole(dt, pdt);
        }
        let speed_goal = match self.stage {
            _ if star => {
                if matches!(self.nova.act, Act::Shells | Act::Iron) {
                    crate::nova::PACE
                } else {
                    0.0
                }
            }
            _ if self.zedge > -MARGIN - 2.0 => 320.0,
            // en un recuerdo todo corre al revés
            Stage::Boss if self.heart().is_some_and(|h| h.memory().is_some()) => -110.0,
            Stage::Warning | Stage::Boss => 14.0,
            _ => self.run.zone.scroll_speed(),
        };
        self.scroll_speed += (speed_goal - self.scroll_speed) * (1.0 - (-1.4 * dt).exp());
        match self.stage {
            Stage::Intro => {
                if self.stage_t > 3.0 {
                    self.stage = Stage::Waves;
                    self.stage_t = 0.0;
                    if self.run.cleared == 0 && self.run.time < 5.0 && !star {
                        // la primera cápsula, para conocer las ventajas con tiempo
                        self.drop_cycle(vec2(self.bounds.x - 6.0, self.bounds.y * 0.5));
                    }
                }
            }
            Stage::Waves if star => {
                self.pity += dt;
                if self.nova.act == Act::Shells && self.nova.shell < 3 {
                    let was = self.spawn_t;
                    self.spawner(dt);
                    if self.spawn_t > was {
                        // los núcleos también cuentan como compañía
                        self.spawn_t *= 1.3;
                    }
                    self.random_star(dt);
                }
            }
            Stage::Waves => {
                let len = waves_len(self.run.zone);
                while let Some(&(at, ev)) = self.schedule.first() {
                    // el mirador espera a que haya calma, y mientras dura nada lo interrumpe
                    let calm = self.events.iter().all(|e| e.kind == Ev::Elite);
                    let looking = self.events.iter().any(|e| e.kind == Ev::Vista) || self.balanza.scene.is_some();
                    let hunted = self.coraza.hunt > 0.0;
                    if self.stage_t < at || looking || hunted || (ev == Ev::Vista && !calm) || self.duo_hush() {
                        break;
                    }
                    // y la grieta, a que no haya nadie importante ni nada a medias
                    if ev == Ev::Rift && !self.can_tear() {
                        break;
                    }
                    self.schedule.remove(0);
                    if ev == Ev::Rift {
                        self.start_rift(None);
                        return;
                    }
                    self.start_event(ev);
                    self.fuse_event(ev);
                }
                self.spawner(dt * self.duo_crowd());
                let near = self
                    .schedule
                    .first()
                    .is_some_and(|(at, e)| *e == Ev::Vista && self.stage_t > at - 15.0);
                if near && self.relics.is_empty() {
                    self.bury_relic();
                }
                self.supply_t -= dt;
                if self.supply_t <= 0.0 {
                    self.supply_t = 999.0;
                    let y = gen_range(self.bounds.y * 0.2, self.bounds.y * 0.8);
                    self.capsules.push(Capsule {
                        pos: vec2(self.bounds.x + 12.0, y),
                        vel: vec2(-30.0, 0.0),
                        hp: 6.0,
                        hit: 0.0,
                        t: 0.0,
                    });
                    self.float_text(vec2(self.bounds.x - 50.0, y - 10.0), "CARGUERO", Ramp::Gold);
                }
                self.pity += dt;
                self.random_star(dt);
                self.random_tank(dt);
                let busy = self
                    .foes
                    .iter()
                    .any(|f| matches!(f.role, Role::Nemesis | Role::Elite | Role::Colossus))
                    || self.nest.grow > 0.0
                    || self.nest.prize > 0.0
                    || self.x.shop.is_some()
                    || self.x.friend.is_some();
                if DEBUG
                    && self.stage_t > len + 12.0
                    && (self.stage_t / 12.0).floor() != ((self.stage_t - dt) / 12.0).floor()
                {
                    // para cazar escenarios que no terminan
                    let who: Vec<String> = self
                        .foes
                        .iter()
                        .filter(|f| !matches!(f.role, Role::Grunt | Role::Drone))
                        .map(|f| {
                            let s = &f.ship;
                            format!(
                                "{:?} t={:.0} {}/{} en {:.0}",
                                f.role as u8, f.t, s.stats.count, s.max_count, s.pos
                            )
                        })
                        .collect();
                    self.note(&format!(
                        "se alarga {:?} {:.0}s yo={:.0} calendario={:?} eventos={:?} quien={who:?} crece={} premio={} tienda={} amigo={} portal={} tarjetas={:?}",
                        self.run.zone,
                        self.stage_t,
                        self.player,
                        self.schedule,
                        self.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
                        self.nest.grow > 0.0,
                        self.nest.prize > 0.0,
                        self.x.shop.is_some(),
                        self.x.friend.is_some(),
                        self.x.portal.is_some(),
                        self.cards.iter().map(|c| (c.pos, c.t)).collect::<Vec<_>>(),
                    ));
                }
                if self.stage_t > len && !busy && self.schedule.is_empty() && self.duo_edge() {
                    self.stage = Stage::Warning;
                    self.stage_t = 0.0;
                    self.begin_intro();
                    // un respiro antes del jefe: reparación si vas muy golpeado, o una ventaja
                    let at = vec2(self.bounds.x - 6.0, self.bounds.y * 0.5);
                    if self.hull <= 1 && self.run.lap == 0 {
                        self.drop_pickup(at, Boost::Repair);
                    } else {
                        self.drop_cycle(at);
                    }
                }
            }
            Stage::Warning => {
                if self.stage_t > crate::entrada::OMEN {
                    self.stage = Stage::Boss;
                    self.stage_t = 0.0;
                    self.spawn_boss();
                }
            }
            Stage::Boss => {
                self.update_half();
                let defeated = match (&self.boss, self.run.zone) {
                    _ if self.titan.is_some() => self.titan.as_ref().is_some_and(|t| t.dead()),
                    (Some(b), _) => b.dead(),
                    (None, _) => self.stage_t > 1.0 && self.forged_foe().is_none(),
                };
                self.update_boss_extra(dt);
                if DEBUG && (self.stage_t / 20.0).floor() != ((self.stage_t - dt) / 20.0).floor() {
                    // para cazar peleas trabadas
                    let s = match (self.titan.as_deref(), &self.boss) {
                        (Some(crate::titanes::Titan::Hydra(h)), _) => h.debug(self.bounds),
                        (None, Some(b)) => {
                            let mut v = Vec::new();
                            b.targets(&mut v);
                            format!("vida {:.0?} blancos {:.0?} de {:.0}", b.hp(), v, self.bounds)
                        }
                        _ => self.forged_foe().map_or(String::new(), |f| {
                            let s = &f.ship;
                            format!(
                                "forjado en {:.0} de {:.0} piezas {}/{} nucleo {:.0}/{:.0} abierto={} acoplando={} escudos={} solido={} fuerza={:.0} rehecho={}",
                                s.pos, self.bounds, s.stats.count, s.max_count, s.root.hp, s.root.max_hp,
                                self.forge.open, s.docking, s.stats.shields, s.solid(), self.forge.strain, self.forge.remade
                            )
                        }),
                    };
                    let (me, n) = (self.player / self.bounds, self.bullets.len());
                    println!(
                        "PELEA {:.0}s yo ({:.2},{:.2}) miro {:.1} balas {n} fatiga {:.1} {s}",
                        self.stage_t,
                        me.x,
                        me.y,
                        self.aim,
                        self.fatigue()
                    );
                }
                if defeated && self.leaves_half() {
                    // entre dos, del cuerpo queda medio núcleo (`mitad.rs`)
                    self.body_down();
                } else if defeated {
                    self.boss_defeated();
                }
            }
            Stage::Clear => {
                // todo lo que queda viene hacia ti
                for g in self.gems.iter_mut() {
                    g.vel += dir_or(self.player - g.pos, Vec2::X) * 600.0 * dt;
                }
                for k in self.pickups.iter_mut() {
                    k.vel += dir_or(self.player - k.pos, Vec2::X) * 400.0 * dt;
                }
                for c in self.cards.iter_mut() {
                    c.vel += dir_or(self.player - c.pos, Vec2::X) * 500.0 * dt;
                }
                if self.rescuing() {
                    // estás ayudando a otra realidad: la mesa espera (`deuda.rs`)
                } else if star {
                    let wait = if self.in_nova() { 5.8 } else { 3.4 };
                    if self.stage_t > wait && self.alive && self.cards.is_empty() {
                        self.run.picks_left = 1;
                        if self.in_nova() {
                            self.begin_depart();
                        } else {
                            self.leave_hole();
                        }
                    }
                } else if self.run.encore.is_some() {
                    // no venía solo
                    if self.stage_t > 3.0 && self.alive {
                        if let Some(next) = self.run.encore.take() {
                            self.begin_encore(next);
                        }
                    }
                } else if self.stage_t > 3.6 && self.alive && self.cards.is_empty() && self.run.zone == Zone::Heart {
                    self.run.picks_left = 1;
                    self.begin_ascend();
                } else if self.stage_t > 3.6 && self.alive && self.cards.is_empty() {
                    self.run.picks_left = if self.run.modi == Modifier::Tempest { 2 } else { 1 };
                    self.offer_upgrade();
                }
            }
        }
        if self.alive {
            self.update_player(pdt);
        } else {
            self.over_t += pdt;
            if self.over_t > 2.6 {
                self.enter_over();
            }
        }
        self.update_intro(dt);
        self.update_world(dt, pdt);
        self.update_events(dt);
        self.update_extra(dt);
        self.update_crossed(dt);
        self.update_traps(dt);
        self.collisions();
        self.update_weak(dt);
        self.update_mind(dt);
        self.update_studies(dt);
        self.update_coraza(dt);
        self.update_balanza(dt);
        self.update_debt(dt);
    }

    /// ¿Se puede abrir una grieta sin cortar nada a la mitad?
    pub fn can_tear(&self) -> bool {
        self.events.is_empty()
            && !self.foes.iter().any(|f| {
                matches!(
                    f.role,
                    Role::Nemesis | Role::Elite | Role::Colossus | Role::Smuggler | Role::Thief
                )
            })
            && !self.nest.busy()
            && self.nest.grow <= 0.0
            && self.nest.prize <= 0.0
            && self.x.shop.is_none()
            && self.x.friend.is_none()
            && self.x.portal.is_none()
            && self.cards.is_empty()
            && self.alive
    }

    fn spawn_boss(&mut self) {
        self.start_hold();
        self.pace = 0.1;
        self.lead = 0.0;
        self.burst = 0.0;
        let fury = if self.run.modi == Modifier::Fury { 1.35 } else { 1.0 };
        self.note(&format!(
            "jefe {:?} {:?} {:.0?} lee {:.2} aprieta {:.2} sostiene {:.2}",
            self.run.zone,
            self.run.boss.kind,
            self.run.arms.dealt,
            self.run.file.share(),
            self.run.file.press,
            self.run.file.hold
        ));
        // entre dos, lo que le falta al cuerpo lo tiene su medio núcleo
        let part = if self.duo_on() { 0.78 } else { 1.0 };
        let k = (0.6 + 0.24 * self.run.climb()) * fury * self.run.edge() * part;
        self.start_fear();
        if self.run.zone == Zone::Heart {
            self.spawn_heart();
        } else {
            self.raise_boss(k);
        }
        self.cam.goal = self.boss_zoom();
        self.cam.rate = 0.9;
    }

    fn boss_defeated(&mut self) {
        let pos = self
            .boss
            .as_ref()
            .and_then(|b| {
                let mut v = Vec::new();
                b.targets(&mut v);
                v.first().copied()
            })
            .or_else(|| {
                let mut v = Vec::new();
                self.titan_targets(&mut v);
                v.first().copied()
            })
            .unwrap_or(vec2(self.bounds.x * 0.75, self.bounds.y * 0.5));
        self.note(&format!(
            "cae el jefe en {:.0}s {:.0?}",
            self.stage_t, self.run.arms.dealt
        ));
        // unos caen; otros te reconocen o se duermen, y ahí sobran los estallidos
        let calm = self.titan.as_deref().is_some_and(|t| t.peaceful());
        self.boss = None;
        self.titan = None;
        if !calm {
            self.fx.boss_down(pos);
        }
        if self.cam.turned {
            // si cae con el mundo acostado, se endereza con el último golpe
            self.flip_world();
        }
        self.cam.goal = 1.0;
        if self.in_nova() {
            self.cam.goal = 4.0 / 3.0;
            self.nova_ends();
        } else if self.in_hole() {
            self.cam.goal = 4.0 / 3.0;
            self.hole_ends();
        }
        self.snd(Sfx::Victory);
        self.unlock_all();
        // el segundo jefe de un escenario no cuenta dos veces
        let second = std::mem::take(&mut self.run.second);
        if !second {
            self.break_seal(pos);
            self.log(Mark::Boss);
            self.run.cleared += 1;
            if self.run.zone != Zone::Heart {
                self.win_ult();
            }
        }
        let size = 7 + (self.run.tier() * 3.0) as u32;
        self.birth = self.run.lin.breed(size.min(30));
        self.show_ghost = 0.0;
        self.stage = Stage::Clear;
        self.stage_t = 0.0;
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        if self.run.zone == Zone::Heart {
            self.banner("EL CORAZÓN SE DETIENE", "LA VUELTA SE COMPLETA", Ramp::Red);
            self.birth = None;
        } else if self.run.encore.is_some() {
            self.banner(
                format!("{} {}", self.run.boss.name, beaten(self.run.boss.name)),
                "PERO ALGO SE MUEVE ENTRE SUS RESTOS",
                Ramp::Gold,
            );
        } else {
            self.banner(
                "ESCENARIO SUPERADO",
                format!("{} {}", self.run.boss.name, beaten(self.run.boss.name)),
                Ramp::Gold,
            );
        }
        if !calm {
            self.flash = self.flash.max(0.5);
            self.slowmo = self.slowmo.max(0.8);
            self.shake = self.shake.max(8.0);
            self.push_wave(pos, 3.0, 420.0);
            for k in 0..6 {
                let p = pos + rand_dir() * gen_range(0.0, 30.0);
                self.boom(p, 8.0 + k as f32, Ramp::Gold);
            }
        }
        self.add_score(5000 * (self.run.lap as u64 + 1), pos, true);
        self.spawn_gems(pos, 30);
        let n = if self.run.modi == Modifier::Loot { 2 } else { 1 };
        for _ in 0..n {
            self.drop_cycle(pos);
        }
        self.x.pull = 1.0;
        if self.run.modi == Modifier::Fury {
            self.hull = self.hull_max;
            self.float_text(self.player + vec2(0.0, -12.0), "CASCO REPARADO", Ramp::Lime);
        }
        // los enemigos que quedan se van
        for f in self.foes.iter_mut().filter(|f| f.role != Role::Nemesis) {
            f.path = Path::Leave {
                vel: vec2(-120.0, gen_range(-30.0, 30.0)),
            };
        }
    }

    // ───────────────────────── jugador ─────────────────────────

    pub fn update_player(&mut self, dt: f32) {
        let b = self.bounds;
        let prev = self.player;
        let speed = if self.orden.lento { 70.0 } else { 150.0 };
        let dir = self.drag_to_world(self.orden.dir.normalize_or_zero());
        self.held = (self.held - dt).max(0.0);
        if self.held <= 0.0 {
            self.player += dir * speed * dt;
            self.player += self.orden.arrastre;
        }
        // viento solar y agujeros negros empujan la nave
        self.player += self.wind * dt * 0.6;
        for (p, s) in self.wells() {
            let d = p - self.player;
            let l = d.length().max(14.0);
            self.player += d / l * (3200.0 * s / (l * l)).min(60.0) * dt;
        }
        self.breach_pull(dt);
        self.form_drift(dt);
        // una élite voraz te jala hacia ella
        for f in self.foes.iter().filter(|f| f.has(Affix::Vortex) && f.t > 1.5) {
            self.player += dir_or(f.ship.pos - self.player, Vec2::X) * 26.0 * dt;
        }
        let top = 14.0;
        self.player = self.player.clamp(vec2(8.0, top), vec2(b.x - 8.0, b.y - 6.0));
        // bloques sólidos
        let rects: Vec<Rect> = self.blocks.iter().map(|bl| bl.rect).collect();
        let mut v = Vec2::ZERO;
        let hard = self.run.zone == Zone::Station || self.blocks.iter().any(|bl| bl.press.is_some());
        if push_out(&mut self.player, &mut v, 2.0 + hitbox(), &rects) && hard {
            self.hurt_by(Blow::Wall);
        }
        if self.nest.grow > 0.0 {
            // sales disparado del coloso
            self.nest.grow = (self.nest.grow - dt / 0.8).max(0.0);
            self.player = self.nest.exit_at();
        }
        let vel = (self.player - prev) / dt.max(0.0001);
        self.pvel += (vel - self.pvel) * (1.0 - (-10.0 * dt).exp());
        self.bank = (rot(self.pvel, -self.aim).y * 0.004).clamp(-0.4, 0.4);
        self.invuln = (self.invuln - dt).max(0.0);
        if matches!(self.stage, Stage::Waves | Stage::Boss) && !self.staging() {
            let by = [
                self.invuln > 0.0,
                self.shield_up,
                self.pulse_ring.is_some(),
                self.power.is_some(),
            ];
            let locks = self.balanza.locks.len() as f32;
            let y = &mut self.run.tally;
            y.secs += dt;
            y.locked += locks * dt;
            for (s, on) in y.safe.iter_mut().zip(by) {
                *s += if on { dt } else { 0.0 };
            }
            let ghost = self.boosts[5] > 0.0;
            y.sure += if by[0] || by[1] || ghost { dt } else { 0.0 };
        }
        for i in 0..TEMPS.len() {
            let before = self.boosts[i];
            self.boosts[i] = (before - dt).max(0.0);
            if before > 0.0 {
                match TEMPS[i] {
                    Boost::Ghost => self.run.tally.ghost += dt,
                    Boost::Mirror => self.run.tally.mirror += dt,
                    Boost::Slow => self.run.tally.slow += dt,
                    _ => {}
                }
            }
            // aviso sonoro cuando está por acabarse
            if before > 2.0 && self.boosts[i] <= 2.0 {
                self.snd(Sfx::Fading);
            }
        }
        if self.run.shield && !self.shield_up && !self.barred(Guard::Shield) {
            self.shield_t -= dt;
            if self.shield_t <= 0.0 {
                self.shield_up = true;
                self.float_text(self.player + vec2(0.0, -12.0), "ESCUDO", Ramp::Cyan);
            }
        }
        // estela del motor
        if gen_range(0.0, 1.0) < dt * 40.0 {
            self.parts.spark(
                self.player - self.ahead(vec2(6.0, 0.0)),
                self.ahead(vec2(-gen_range(40.0, 90.0), gen_range(-8.0, 8.0))),
                gen_range(0.15, 0.4),
                2.0,
                Ramp::Cyan,
                1,
                gen_range(0, 3) == 0,
            );
        }
        self.fire(dt);
        self.update_form(dt);
        // drones que siguen a la nave
        let aim = self.aim;
        for (i, o) in self.options.iter_mut().enumerate() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let goal = self.player + rot(vec2(-8.0 - 4.0 * (i / 2) as f32, side * 13.0), aim);
            *o += (goal - *o) * (1.0 - (-8.0 * dt).exp());
        }
        // y las copias: cada una sigue a la anterior
        let mut lead = self.player;
        for (i, c) in self.copies.iter_mut().enumerate() {
            let goal = lead - rot(vec2(13.0 * copy_scale(i).max(0.45), 0.0), aim);
            *c += (goal - *c) * (1.0 - (-11.0 * dt).exp());
            lead = *c;
        }
        // Pulso
        if self.orden.pulso
            && self.pulse_ring.is_none()
            && !self.pit_key()
            && self.pulse >= 1.0
            && !self.debut()
            && !self.gazing()
        {
            self.release_pulse();
        }
        if self.second_wave && self.pulse_ring.is_none() {
            // DOBLE ONDA: la segunda sale cuando termina la primera
            self.second_wave = false;
            self.wave_from(self.player);
        }
        // la cadena de roces se enfría si dejas de rozar
        self.chain_t -= dt;
        if self.chain_t <= 0.0 {
            self.chain = (self.chain - dt * 6.0).max(0.0);
        }
        self.mult = (1 + (self.chain / 12.0) as u32).min(8);
        self.run.best_mult = self.run.best_mult.max(self.mult);
    }

    fn fire(&mut self, dt: f32) {
        let first = self.bullets.len();
        if self.rift.mute_guns() || self.titan_hush() || self.fenix.rising() || self.debut() || self.gazing() {
            return;
        }
        // donde el tiempo camina contigo, también lo que tarda en salir una bala
        let dt = if self.rift.is(World::Still) {
            dt * self.rift.still.k
        } else if self.flota.walk > 0.0 {
            dt * self.flota.walk_k
        } else {
            dt
        };
        // la MINUTERA, quieta, dispara a la mitad
        let dt = if self.clock_idles() { dt * 0.5 } else { dt };
        let rapid = if self.temp(Boost::Rapid) { 1.7 } else { 1.0 };
        let interval = 0.12 / (self.run.rate * rapid);
        let dmg = self.run.damage;
        let pierce = self.run.pierce;
        let bounces = if self.run.ricochet { 2 } else { 0 };
        // la GEMELA dispara lo mismo que tú
        let aim = self.aim;
        let mut guns = vec![(self.player, aim)];
        if self.temp(Boost::Twin) {
            guns.push((self.twin_pos(), self.twin_aim()));
        }
        self.fire_cd -= dt;
        if self.temp(Boost::Laser) {
            self.laser_t -= dt;
            if self.laser_t <= 0.0 {
                self.laser_t = 0.06;
                self.snd(Sfx::Laser);
                for (g, a) in &guns {
                    self.laser_ray(
                        *g + rot(vec2(9.0, 0.0), *a),
                        *a,
                        dmg * (0.62 + 0.12 * self.run.cannon as f32) * rapid,
                    );
                }
            }
        } else if self.fire_cd <= 0.0 {
            // las que tiran más despacio pegan más fuerte: por segundo sale parecido
            let form = self.run.form;
            let gap = form.gap();
            self.fire_cd = interval * gap;
            self.shot_n += 1;
            self.shot_sound();
            let pattern: &[(f32, f32)] = match self.run.cannon {
                1 => &[(0.0, 0.0)],
                2 => &[(-3.0, 0.0), (3.0, 0.0)],
                3 => &[(0.0, 0.0), (-3.0, -0.12), (3.0, 0.12)],
                4 => &[(-2.0, 0.0), (2.0, 0.0), (-4.0, -0.15), (4.0, 0.15)],
                _ => &[(0.0, 0.0), (-3.0, -0.07), (3.0, 0.07), (-5.0, -0.2), (5.0, 0.2)],
            };
            let fan: &[(f32, f32)] = if self.temp(Boost::Spread) {
                &[(-3.0, -0.26), (3.0, 0.26), (-4.0, -0.42), (4.0, 0.42)]
            } else {
                &[]
            };
            let lance = self.run.sun_lance && self.shot_n % 5 == 0;
            for (g, to) in &guns {
                if form != Form::Own {
                    self.volley(
                        form,
                        &Volley {
                            at: *g,
                            to: *to,
                            dmg,
                            guns: self.run.cannon,
                            wide: !fan.is_empty(),
                            pierce,
                            bounces,
                            crit: self.run.crit,
                            tint: 0,
                        },
                    );
                }
                for &(oy, a) in pattern.iter().chain(fan).filter(|_| form == Form::Own) {
                    let crit = gen_range(0.0, 1.0) < self.run.crit;
                    let mut b = Bullet::new(
                        *g + rot(vec2(7.0, oy), *to),
                        Vec2::from_angle(to + a) * 340.0,
                        1.5,
                        dmg * if crit { 3.0 } else { 1.0 },
                    );
                    b.pierce = pierce;
                    b.bounces = bounces;
                    b.side = false;
                    b.crit = crit;
                    self.bullets.push(b);
                }
                if lance {
                    let d = Vec2::from_angle(*to);
                    let mut b = Bullet::new(*g + d * 10.0, d * 420.0, 1.5, dmg * 4.0 * gap);
                    b.pierce = 12;
                    b.big = true;
                    b.side = false;
                    self.bullets.push(b);
                }
            }
            if lance {
                self.snd(Sfx::Lance);
            }
            for (i, c) in self.copies.iter().enumerate() {
                let k = 0.42 * pow_n(0.62, i as i32);
                for &(oy, a) in pattern.iter().take(2) {
                    let mut b = Bullet::new(
                        *c + rot(vec2(5.0, oy) * copy_scale(i), aim),
                        Vec2::from_angle(aim + a) * 340.0,
                        1.5,
                        dmg * k * gap,
                    );
                    b.pierce = pierce;
                    b.bounces = bounces;
                    self.bullets.push(b);
                }
            }
            // fogonazo en la punta
            if form == Form::Own {
                self.parts.spark(
                    self.player + self.ahead(vec2(9.0, 0.0)),
                    self.ahead(vec2(gen_range(40.0, 80.0), gen_range(-20.0, 20.0))),
                    0.08,
                    6.0,
                    Ramp::Gold,
                    1,
                    true,
                );
            }
        }
        self.side_cd -= dt;
        if self.side_cd <= 0.0 {
            self.side_cd = interval * 1.8;
            for o in self.options.clone() {
                let d = Vec2::from_angle(aim);
                let mut b = Bullet::new(o + d * 4.0, d * 320.0, 1.5, dmg * 0.7);
                b.pierce = pierce;
                b.bounces = bounces;
                self.bullets.push(b);
            }
            if self.run.tail {
                for a in [PI, PI - 0.55, PI + 0.55] {
                    let mut b = Bullet::new(
                        self.player - self.ahead(vec2(5.0, 0.0)),
                        Vec2::from_angle(aim + a) * 280.0,
                        1.0,
                        dmg * 0.7,
                    );
                    b.bounces = bounces;
                    self.bullets.push(b);
                }
            }
        }
        self.stretch_shots(first);
        if self.run.missiles > 0 {
            self.missile_cd -= dt;
            if self.missile_cd <= 0.0 {
                self.missile_cd = 1.5 - 0.25 * (self.run.missiles - 1) as f32;
                for i in 0..self.run.missiles {
                    self.launch_missile(i);
                }
                self.snd(Sfx::Missile);
            }
        }
        if self.temp(Boost::Swarm) {
            self.swarm_t -= dt;
            if self.swarm_t <= 0.0 {
                self.swarm_t = 0.42;
                self.launch_missile(0);
                self.launch_missile(1);
                self.snd(Sfx::Missile);
            }
        }
        if self.temp(Boost::Storm) {
            self.storm_t -= dt;
            if self.storm_t <= 0.0 {
                self.storm_t = 0.34;
                self.zap_from(self.player, 135.0, 2, 2.4 * dmg);
            }
        }
        if self.run.sentinels && self.run.orbit > 0 {
            self.sentinel_t -= dt;
            if self.sentinel_t <= 0.0 {
                self.sentinel_t = 0.55;
                let targets = self.missile_targets();
                for o in self.orbitals() {
                    let best = targets
                        .iter()
                        .min_by(|a, b| a.distance_squared(o).total_cmp(&b.distance_squared(o)))
                        .copied();
                    if let Some(t) = best.filter(|t| t.distance(o) < 190.0) {
                        let b = Bullet::new(o, dir_or(t - o, Vec2::X) * 300.0, 0.9, dmg);
                        self.bullets.push(b);
                    }
                }
            }
        }
    }

    fn launch_missile(&mut self, i: u32) {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        self.missiles.push(Missile {
            pos: self.player,
            vel: self.ahead(vec2(40.0, side * (70.0 + 20.0 * i as f32))),
            life: 2.6,
            small: false,
            own: 0.0,
        });
    }

    /// Un pulso del láser: recorre la línea hacia adelante y daña todo lo que cruza.
    fn laser_ray(&mut self, from: Vec2, aim: f32, dmg: f32) {
        let d = Vec2::from_angle(aim);
        let area = Rect::new(0.0, 0.0, self.glass().unwrap_or(self.bounds.x), self.bounds.y);
        let mut p = from;
        self.tool = Tool::Laser;
        // cruza a todos, pero dentro de un mismo cuerpo se va gastando: si no, a los más grandes
        // les pegaba diez veces por pulso
        let mut left = 1.0;
        while area.contains(p) {
            if self.hit_at(p, 2.5, dmg * left, d) {
                self.parts.spark(p, rand_dir() * 60.0, 0.2, 3.0, Ramp::Lime, 1, true);
                left *= 0.5;
                p += d * 13.0;
            } else {
                left = 1.0;
                p += d * 5.0;
            }
        }
        self.tool = Tool::Cannon;
    }

    /// Rayos desde `from` a los `n` blancos más cercanos dentro de `range`.
    pub fn zap_from(&mut self, from: Vec2, range: f32, n: usize, dmg: f32) {
        let mut t = self.missile_targets();
        t.retain(|p| {
            let d = p.distance(from);
            d < range && d > 9.0
        });
        t.sort_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from)));
        t.truncate(n);
        if t.is_empty() {
            return;
        }
        self.snd(Sfx::Zap);
        for p in t {
            self.zaps.push(Zap {
                a: from,
                b: p,
                life: 0.16,
                seed: gen_range(0, 99999),
            });
            let was = std::mem::replace(&mut self.tool, Tool::Bolt);
            self.hit_at(p, 4.0, dmg, p - from);
            self.tool = was;
            self.flash_light(p, vec3(0.5, 0.95, 1.0), 34.0, 1.0, 0.12);
        }
    }

    fn release_pulse(&mut self) {
        self.note_pulse();
        self.run.tally.waves += 1;
        self.pulse -= 1.0;
        self.open_pit();
        if !self.pulse_stays() {
            // entre dos, tu Pulso estalla en el mundo del otro
            self.run.mind.feel(0.25);
            self.lend_pulse();
            return;
        }
        if self.ebullets.iter().any(|e| self.was_coming(e)) {
            self.saved_by(Guard::Pulse, 1.0);
        }
        self.nova_pulse();
        self.beat_now();
        self.run.mind.feel(0.25);
        self.second_wave = self.run.double_wave;
        self.wave_from(self.player);
        // cada nave le pone lo suyo
        match self.form_pulse() {
            Some(name) => self.banner(name, "", self.run.form.ramp()),
            None if self.run.form != Form::Eclipse => self.banner("¡PULSO!", "", Ramp::Cyan),
            None => {}
        }
    }

    pub fn wave_from(&mut self, c: Vec2) {
        let max = if self.run.overload { 900.0 } else { 170.0 };
        self.pulse_ring = Some((c, 0.0, max));
        self.push_wave(c, 2.4, 380.0);
        self.ring_fx(c, 380.0, 0.5, Ramp::Cyan);
        self.flash = self.flash.max(0.25);
        self.shake = self.shake.max(4.0);
        self.flash_light(c, vec3(0.5, 0.95, 1.0), 220.0, 2.4, 0.6);
        self.fx.pulse(c);
        self.snd(Sfx::Pulse);
    }

    pub fn hurt_player(&mut self) {
        if self.alive && self.temp(Boost::Ghost) {
            self.phased();
        }
        if !self.alive || self.invuln > 0.0 || GOD || self.temp(Boost::Ghost) {
            return;
        }
        if self.form_rewinds() {
            return;
        }
        self.touched();
        self.run.mind.feel(1.0);
        if let Some(c) = self.cause {
            self.run.weak.hit(c);
        }
        let blame = self.blame;
        self.run.lin.credit(blame, 1, 0, 0.0);
        self.chain = 0.0;
        // con cascos de sobra, el respiro después de un golpe es más corto
        self.invuln = if self.hull > 4 { 1.5 } else { 2.0 };
        let sharp = std::mem::take(&mut self.coraza.sharp);
        self.shake = self.shake.max(6.0);
        self.flash = self.flash.max(0.35);
        self.fx.hurt();
        self.push_wave(self.player, 1.2, 300.0);
        // despeja las balas cercanas para que no sea un golpe tras otro
        let p = self.player;
        self.ebullets.retain(|e| e.pos.distance(p) > 46.0);
        if self.shield_up {
            self.shield_up = false;
            self.saved_by(Guard::Shield, 1.0);
            self.run.tally.shields += 1;
            self.shield_t = 25.0;
            self.calm_down(0.7);
            self.parts.ring(p, Ramp::Cyan, 40, 120.0, 0.4);
            self.float_text(p + vec2(0.0, -12.0), "ESCUDO ROTO", Ramp::Cyan);
            self.snd(Sfx::ShieldBreak);
            if !sharp {
                self.start_hunt();
                return;
            }
        } else if sharp && self.hull > 4 {
            // una perforante contra pura chapa: se lleva dos
            self.hull -= 1;
        }
        if sharp {
            self.run.tally.sharp += 1;
            self.parts.burst(p, Ramp::Gold, 18, 160.0, 0.4);
        }
        if self.form_burns() {
            self.hull -= 1;
            self.float_text(p + vec2(0.0, -22.0), "¡SE QUEMA!", Ramp::Fire);
            self.parts.burst(p, Ramp::Fire, 40, 120.0, 0.8);
        }
        self.snd(Sfx::Hurt);
        if self.hull > 3 {
            self.saved_by(Guard::Hulls, 1.0);
        }
        self.hull -= 1;
        self.scared();
        self.run.tally.lost += 1;
        self.run.clean = 0.0;
        self.calm_down(2.0);
        self.end_hunt();
        self.log(Mark::Hit);
        if DEBUG {
            // para ajustar la dificultad: qué estaba pasando en cada golpe
            let ev: Vec<&str> = self.events.iter().map(|e| e.kind.name()).collect();
            println!(
                "GOLPE t={:.0} {:?} {:?} {:.0}s casco={} nave={:?} naves={} balas={} {} [{:?}] {}",
                self.run.time,
                self.run.zone,
                self.stage,
                self.stage_t,
                self.hull,
                self.run.form,
                self.foes.len(),
                self.ebullets.len(),
                ev.join("+"),
                self.cause,
                self.heart().map_or(String::new(), |h| h.phase()),
            );
            // para medir una pelea entera: los golpes se cuentan, pero no se cae
            if std::env::var("PULSO_ETERNO").is_ok() {
                self.hull = self.hull_max;
            }
        }
        self.parts.burst(p, Ramp::Red, 40, 140.0, 0.6);
        self.flash_light(p, vec3(1.0, 0.3, 0.3), 120.0, 2.0, 0.4);
        if self.hull <= 0 && self.rift.phase == crate::grieta::Phase::In {
            if self.rift.cover == 1 {
                // en el duelo de titanes, una vez, alguien te cubre
                self.rift.cover = 2;
                self.hull = 1;
                self.invuln = 3.4;
                return;
            }
            // en otra realidad cae otro tú
            self.fall_between();
            return;
        }
        if self.hull <= 0 && self.run.phoenix {
            // FÉNIX: renaces una vez
            self.rise_up();
            return;
        }
        if self.hull <= 0 && self.duo_fall() {
            // entre dos, no se acaba: caes en el mundo del otro
            return;
        }
        if self.hull <= 0 {
            self.snd(Sfx::Death);
            self.alive = false;
            self.over_t = 0.0;
            self.slowmo = 1.2;
            for k in 0..5 {
                self.boom(p + rand_dir() * gen_range(0.0, 10.0), 6.0 + k as f32 * 2.0, Ramp::Fire);
            }
            self.fx.slam();
            self.banner("NAVE DESTRUIDA", "", Ramp::Red);
        } else {
            self.float_text(p + vec2(0.0, -12.0), format!("CASCO {}", self.hull), Ramp::Red);
        }
    }

    fn graze(&mut self, pos: Vec2) {
        self.run.grazes += 1;
        self.test_step(crate::balanza::Test::Graze);
        self.charge_ult(0.006);
        self.run.mind.feel(0.05);
        self.charge_pulse(0.04 * self.run.resonance);
        self.snd(Sfx::Graze);
        self.chain += 1.0;
        self.chain_t = 3.0;
        self.score += 5 * self.mult as u64;
        let d = dir_or(pos - self.player, Vec2::Y);
        for _ in 0..3 {
            self.parts.spark(
                self.player + d * 5.0,
                rot(d, gen_range(-0.6, 0.6)) * gen_range(30.0, 70.0),
                0.25,
                3.0,
                Ramp::Cyan,
                1,
                true,
            );
        }
    }

    // ───────────────────────── mundo ─────────────────────────

    pub fn update_world(&mut self, dt: f32, pdt: f32) {
        let b = self.bounds;
        let wells = self.wells();
        let scroll = self.scroll_speed;
        let edge = self.horizon();
        let slow = |p: Vec2| edge.map_or(1.0, |(c, rim)| dilation(rim, p.distance(c)));

        // balas del jugador
        for bl in self.bullets.iter_mut() {
            for (p, s) in &wells {
                let d = *p - bl.pos;
                let l2 = d.length_squared().max(64.0);
                bl.vel += d / l2.sqrt() * (24000.0 * s / l2) * pdt;
            }
            bl.pos += bl.vel * pdt * (0.45 + 0.55 * slow(bl.pos));
            bl.life -= pdt;
            if bl.bounces > 0 {
                if bl.pos.y < 0.0 || bl.pos.y > b.y {
                    bl.vel.y = -bl.vel.y;
                    bl.bounces -= 1;
                }
                if bl.pos.x > b.x && bl.bounces > 0 {
                    bl.vel.x = -bl.vel.x;
                    bl.bounces -= 1;
                }
            }
        }
        self.guide_shots(pdt);
        self.bullets.retain(|bl| {
            bl.life > 0.0 && bl.pos.x > -10.0 && bl.pos.x < b.x + 10.0 && bl.pos.y > -10.0 && bl.pos.y < b.y + 10.0
        });

        // misiles: buscan el blanco más cercano
        let targets = self.missile_targets();
        let star = self.nova.round();
        for m in self.missiles.iter_mut() {
            m.life -= pdt;
            let mut best: Option<Vec2> = None;
            let mut bd = f32::MAX;
            for t in &targets {
                let d = t.distance_squared(m.pos);
                if d < bd && (star || t.x > m.pos.x - 40.0) {
                    bd = d;
                    best = Some(*t);
                }
            }
            let want = best.map(|t| dir_or(t - m.pos, Vec2::X)).unwrap_or(Vec2::X);
            let speed = (m.vel.length() + 260.0 * pdt).min(if m.small { 230.0 } else { 190.0 });
            let cur = dir_or(m.vel, Vec2::X);
            let turn = 1.0 - (-6.0 * pdt).exp();
            m.vel = dir_or(cur + (want - cur) * turn, want) * speed;
            m.pos += m.vel * pdt;
            if gen_range(0, 2) == 0 {
                self.parts.spark(m.pos, -m.vel * 0.1, 0.25, 2.0, Ramp::Fire, 1, false);
            }
        }
        self.missiles.retain(|m| {
            m.life > 0.0 && m.pos.x > -10.0 && m.pos.x < b.x + 10.0 && m.pos.y > -20.0 && m.pos.y < b.y + 20.0
        });

        // balas enemigas
        let wind = self.wind;
        for e in self.ebullets.iter_mut() {
            for (p, s) in &wells {
                let d = *p - e.pos;
                let l2 = d.length_squared().max(64.0);
                e.vel += d / l2.sqrt() * (16000.0 * s / l2) * dt;
            }
            e.vel += wind * dt * 0.5;
            if matches!(e.kind, ShotKind::Ember(_)) {
                // las chispas de un cohete se frenan y caen un poco
                e.vel *= (1.0 - 1.15 * dt).max(0.0);
                e.vel.y += 7.0 * dt;
            }
            if e.flip > 0.0 {
                // se frena, se detiene un instante y regresa por donde vino
                let was = e.flip;
                e.flip -= dt;
                let v = |t: f32| (t / 0.45).clamp(-1.0, 1.0);
                if e.flip > 0.0 {
                    e.vel *= (v(e.flip) / v(was).max(0.05)).max(0.05);
                } else {
                    e.flip = 0.0;
                    e.vel = -dir_or(e.vel, Vec2::X) * 128.0;
                    e.grazed = false;
                }
            }
            // lo que cae se frena, se pone rojo y casi no llega
            e.pos += e.vel * dt * slow(e.pos);
            e.life -= dt;
        }
        if let Some((c, rim)) = edge {
            self.ebullets.retain(|e| e.pos.distance(c) > rim + 3.0);
        }
        // balas semilla: se parten a mitad de camino
        let mut kids = Vec::new();
        self.ebullets.retain_mut(|e| {
            let Some((t, n)) = &mut e.seed else { return true };
            *t -= dt;
            if *t > 0.0 {
                return true;
            }
            crate::patron::sprout(e.pos, e.vel, *n, &mut kids);
            false
        });
        for (p, v, kind, n) in kids {
            self.enemy_shot(p, v, kind);
            if let Some(e) = self.ebullets.last_mut().filter(|_| n > 0) {
                e.seed = Some((0.9, n));
            }
            self.parts.spark(p, v * 0.5, 0.2, 3.0, Ramp::Magenta, 1, true);
        }
        self.ebullets.retain(|e| {
            e.life > 0.0 && e.pos.x > -12.0 && e.pos.x < b.x + 30.0 && e.pos.y > -12.0 && e.pos.y < b.y + 12.0
        });

        // haces
        for bm in self.beams.iter_mut() {
            if bm.warn > 0.0 {
                bm.warn -= dt;
            } else {
                bm.life -= dt;
            }
            bm.a += bm.vel * dt;
            bm.b += bm.vel * dt;
        }
        self.beams.retain(|bm| bm.life > 0.0);
        // los carriles se anuncian cuadro por cuadro; los del titán ya se avisaron en este
        self.lanes.clear();
        self.lanes.append(&mut self.titan_lanes);

        self.update_foes(dt);
        if let Some(mut boss) = self.boss.take() {
            let ctx = Ctx {
                player: self.player,
                bounds: b,
                rate: (if self.run.modi == Modifier::Fury { 1.3 } else { 1.0 }) * (0.8 + 0.07 * self.run.late(0.5)),
            };
            let mut out = std::mem::take(&mut self.boss_out);
            if self.staging() {
                // está entrando: se mueve, pero todavía no pelea
                if !self.offstage() {
                    boss.stage(0.97);
                    boss.update(dt, &ctx, &mut out);
                }
                out = Out::default();
            } else {
                // con la alerta alta, el jefe también se apura
                boss.update(
                    dt * (1.0 + 0.16 * self.run.push() + 0.22 * self.frenzy()),
                    &ctx,
                    &mut out,
                );
            }
            self.boss = Some(boss);
            self.apply_out(&mut out);
            self.boss_out = out;
        }

        // meteoros
        for m in self.meteors.iter_mut() {
            for (p, s) in &wells {
                let d = *p - m.pos;
                let l = d.length().max(10.0);
                m.vel += d / l * (2200.0 * s / (l * l)).min(80.0) * dt;
            }
            m.pos += m.vel * dt * slow(m.pos);
            m.ang += m.spin * dt;
            m.hit -= dt;
        }
        if let Some((c, rim)) = edge {
            self.meteors.retain(|m| m.pos.distance(c) > rim + 4.0);
        }
        let r = |m: &Meteor| m.radius();
        self.meteors.retain(|m| {
            m.pos.x > -r(m) - 30.0 && m.pos.x < b.x + 120.0 && m.pos.y > -r(m) - 60.0 && m.pos.y < b.y + r(m) + 60.0
        });

        // chispas y cápsulas
        let magnet = if self.temp(Boost::Magnet) {
            420.0
        } else {
            self.run.magnet
        };
        let player = self.player;
        let alive = self.alive;
        for g in self.gems.iter_mut() {
            g.life -= pdt;
            let d = player - g.pos;
            if alive && d.length() < magnet {
                // frena lo que iba de lado para que no se quede orbitando la nave
                g.vel *= (1.0 - 3.0 * pdt).max(0.0);
                g.vel += dir_or(d, Vec2::X) * 720.0 * pdt;
            } else {
                g.vel.x += (-scroll * 0.8 - g.vel.x) * (1.0 - (-2.0 * pdt).exp());
                g.vel.y *= (1.0 - 2.0 * pdt).max(0.0);
            }
            g.pos += g.vel * pdt;
        }
        self.gems.retain(|g| g.life > 0.0 && g.pos.x > -10.0);
        let bay = self.rift.is(World::Duel);
        for k in self.pickups.iter_mut() {
            k.life -= pdt;
            k.t += pdt;
            let d = player - k.pos;
            // las que rotan no se atraen: tú eliges el momento
            if alive && k.cycle.is_none() && (k.home || d.length() < magnet.min(160.0) * 1.2) {
                k.vel *= (1.0 - 2.0 * pdt).max(0.0);
                k.vel += dir_or(d, Vec2::X) * 380.0 * pdt;
            } else {
                let drift = if k.cycle.is_some() { 0.35 } else { 0.6 };
                let scroll = if bay { 90.0 } else { scroll };
                k.vel += (vec2(-scroll * drift, 0.0) - k.vel) * (1.0 - (-1.5 * pdt).exp());
            }
            k.pos += k.vel * pdt;
            k.pos.y = k.pos.y.clamp(16.0, if bay { b.y * 0.84 } else { b.y - 10.0 });
        }
        self.pickups.retain(|k| k.life > 0.0 && k.pos.x > -10.0);
        for c in self.cards.iter_mut() {
            c.t += pdt;
            let d = player - c.pos;
            // si no vas por ella en un rato, va ella por ti: el viaje la espera
            if alive && (d.length() < 70.0 || c.t > 9.0) {
                c.vel += dir_or(d, Vec2::X) * 320.0 * pdt;
            } else {
                // espera a tu alcance: no se pierde
                let at = if star {
                    self.nova.core + dir_or(player - self.nova.core, Vec2::NEG_X) * 95.0
                } else {
                    vec2(b.x * 0.45, b.y * 0.5)
                };
                let goal = (at - c.pos) * vec2(0.5, if star { 0.5 } else { 0.3 });
                c.vel += (goal - c.vel) * (1.0 - (-2.0 * pdt).exp());
            }
            c.pos += c.vel * pdt;
        }
        for z in self.zaps.iter_mut() {
            z.life -= pdt;
        }
        self.zaps.retain(|z| z.life > 0.0);
        for c in self.capsules.iter_mut() {
            c.t += dt;
            c.hit -= dt;
            c.pos += c.vel * dt;
            c.pos.y += (c.t * 2.0).sin() * 10.0 * dt;
        }
        self.capsules.retain(|c| c.pos.x > -20.0 && c.hp > 0.0);

        // Pulso en expansión
        if let Some((c, r0, max)) = self.pulse_ring {
            let r1 = r0 + 420.0 * pdt;
            self.pulse_ring = if r1 > max { None } else { Some((c, r1, max)) };
            self.pulse_band(c, r0, r1);
        }
        self.process_pending(dt);
    }

    pub fn missile_targets(&self) -> Vec<Vec2> {
        let mut v: Vec<Vec2> = self
            .foes
            .iter()
            .filter(|f| f.ship.active() && !f.ship.dead && f.ship.solid() && !self.rift.friendly(f.team))
            .map(|f| f.ship.pos)
            .collect();
        // (a un títere no hay que pegarle: a sus arterias)
        if let Some(b) = self.boss.as_ref().filter(|_| !self.staging() && self.heart().is_none()) {
            b.targets(&mut v);
        }
        v.extend(self.meteors.iter().map(|m| m.pos));
        v.extend(self.jellies.iter().map(|j| j.pos));
        v.extend(self.shards.iter().map(|s| s.pos));
        v.extend(self.nodes.iter().map(|n| n.pos));
        self.extra_targets(&mut v);
        for p in &self.pairs {
            for k in 0..2 {
                if p.hp[k] > 0.0 {
                    v.push(if k == 0 { p.a } else { p.b });
                }
            }
        }
        let b = self.bounds;
        v.retain(|p| p.x > 0.0 && p.x < b.x && p.y > 0.0 && p.y < b.y);
        v
    }

    /// Aplica lo que pidió el jefe en este cuadro.
    fn apply_out(&mut self, out: &mut Out) {
        let bs = self.bspeed();
        for s in out.shots.drain(..) {
            self.enemy_shot(s.pos, s.vel * bs, s.kind);
        }
        self.beams.append(&mut out.beams);
        for (p, size, ramp) in std::mem::take(&mut out.booms) {
            self.boom(p, size, ramp);
            self.run.modules += 1;
        }
        for (p, ramp) in out.sparks.drain(..) {
            self.parts.burst(p, ramp, 4, 70.0, 0.25);
        }
        for (p, v, lvl) in out.meteors.drain(..) {
            self.meteors.push(Meteor::new(p, v, lvl));
        }
        for (p, n) in std::mem::take(&mut out.gems) {
            self.spawn_gems(p, n);
        }
        self.lanes.append(&mut out.lanes);
        if self.centered() {
            self.nova.fronts.append(&mut out.fronts);
            self.nova.sweep = out.sweep;
            self.nova.pull = out.pull;
            if let Some(l) = out.lamp.take() {
                self.nova.lamp = l;
            }
            if let Some((a, b, r)) = out.shout.take() {
                let c = self.nova.core;
                self.banner(a, b, r);
                self.fx.phase(c);
                self.push_wave(c, 2.2, 340.0);
                self.snd(Sfx::Slam);
            }
        }
        self.shake = self.shake.max(out.shake);
        out.shake = 0.0;
        if out.score > 0 {
            let s = out.score;
            out.score = 0;
            self.add_score(s, self.player, false);
        }
    }

    pub fn enemy_shot(&mut self, pos: Vec2, vel: Vec2, kind: ShotKind) {
        self.team_shot(pos, vel, kind, 0);
    }

    pub fn team_shot(&mut self, pos: Vec2, vel: Vec2, kind: ShotKind, team: u8) {
        if self.ebullets.len() < 420 {
            self.run.tally.shots += 1;
            if self.coraza.drill > 0.0 && self.stage == Stage::Boss {
                self.run.tally.gold += 1;
            }
            self.ebullets.push(EBullet {
                pos,
                vel,
                life: 7.0,
                kind,
                grazed: false,
                gene: 0,
                team,
                seed: None,
                drill: team == 0
                    && self.coraza.drill > 0.0
                    && self.stage == Stage::Boss
                    && matches!(kind, ShotKind::Dot | ShotKind::Orb | ShotKind::Needle),
                flip: 0.0,
            });
        }
    }

    /// Anillo de balas (lo usan minas, soles, élites volátiles...).
    pub fn shot_ring(&mut self, pos: Vec2, n: usize, speed: f32, kind: ShotKind) {
        let bs = self.bspeed();
        let a0 = gen_range(0.0, TAU);
        for k in 0..n {
            self.enemy_shot(pos, Vec2::from_angle(a0 + k as f32 * TAU / n as f32) * speed * bs, kind);
        }
    }

    // ───────────────────────── enemigos ─────────────────────────

    pub fn spawner(&mut self, dt: f32) {
        if empty_stage() {
            return;
        }
        self.spawn_t -= dt;
        if self.events.iter().any(|e| e.kind == Ev::Vista) || self.balanza.scene.is_some() {
            // en el mirador nadie molesta, y mientras pesa tampoco
            self.spawn_t = self.spawn_t.max(1.5);
            return;
        }
        if self.colossus().is_some() || self.nest.grow > 0.0 {
            // el coloso pelea solo
            self.spawn_t = self.spawn_t.max(2.0);
            return;
        }
        if self.foes.is_empty() && self.events.is_empty() {
            // pantalla vacía: que llegue algo pronto
            self.spawn_t = self.spawn_t.min(0.7);
        }
        if self.spawn_t > 0.0 {
            return;
        }
        let d = self.run.depth() + self.run.lap as f32 * 5.0;
        let busy = !self.events.is_empty();
        // el director: si vas sobrado manda más seguido; si te está costando, da aire
        let slack = self.target() - self.run.mind.tension;
        let pace = (1.0 - 0.55 * slack).clamp(0.72, 1.45) * self.run.horde * (1.0 - 0.32 * self.run.push());
        self.spawn_t = (4.3 - 0.42 * d).max(1.5) * if busy { 1.7 } else { 1.0 } * pace;
        let cap = 12 + (d * 1.5 + self.run.alert + 4.0 * self.run.file.press) as usize;
        if self.foes.len() >= cap {
            return;
        }
        let f = self.pick_formation();
        self.spawn_formation(f, false);
    }

    /// Cada escenario prefiere ciertas naves, y las clases raras llegan poco a poco.
    fn pick_formation(&self) -> Formation {
        use Formation::*;
        let zone = self.run.zone;
        // cuántos escenarios llevas: desbloquea clases nuevas
        let k = self.run.visited.len() + self.run.lap as usize * 5;
        let z = |zones: &[Zone], w: f32| {
            if zones.contains(&zone) || zone == Zone::Heart {
                w
            } else {
                0.0
            }
        };
        let kin = if self.run.lin.alive.is_empty() {
            0.0
        } else {
            3.4 + 0.5 * self.run.deep()
        };
        let mut table: [(Formation, f32); 15] = [
            (Kin, kin),
            (Snake, 2.0 + z(&[Zone::Coral], 1.5)),
            (Vee, 2.0 + z(&[Zone::Rust, Zone::Station], 1.0)),
            (Pincer, 1.5 + z(&[Zone::Crystal, Zone::Corona], 1.5)),
            (Turret, 1.2 + 0.25 * self.run.deep() + z(&[Zone::Station], 1.0)),
            (Swarm, 1.0 + z(&[Zone::Corona, Zone::Coral], 1.0)),
            (Carrier, 0.8 + 0.2 * self.run.deep()),
            (
                Guard(Class::Lancer),
                if k >= 2 { 1.2 } else { 0.0 } + z(&[Zone::Station, Zone::Crystal], 1.8),
            ),
            (
                Guard(Class::Bomber),
                if k >= 2 { 1.2 } else { 0.0 } + z(&[Zone::Corona, Zone::Rust], 1.8),
            ),
            (
                Guard(Class::Nest),
                if k >= 3 { 0.8 } else { 0.0 } + z(&[Zone::Coral], 1.4),
            ),
            (Guard(Class::Fortress), if k >= 3 { 1.4 } else { 0.0 }),
            (Sappers, if k >= 3 { 1.0 } else { 0.0 } + z(&[Zone::Rust], 1.8)),
            (Medics, if k >= 2 { 1.4 } else { 0.0 }),
            (
                Serpent,
                if k >= 2 { 1.0 } else { 0.0 } + z(&[Zone::Coral, Zone::Corona], 1.4),
            ),
            (Hydra, if k >= 2 { 1.2 } else { 0.0 } + z(&[Zone::Crystal], 1.6)),
        ];
        // lo aprendido inclina la balanza: se prefiere lo que da justo la presión que toca
        let want = self.target();
        for t in table.iter_mut() {
            t.1 *= self.run.mind.fit(t.0.topic(), want) * self.grudge(t.0);
        }
        let total: f32 = table.iter().map(|t| t.1).sum();
        let mut x = gen_range(0.0, total);
        for (f, w) in table {
            if x < w {
                return f;
            }
            x -= w;
        }
        Snake
    }

    /// Presenta una clase nueva la primera vez que aparece en la partida.
    pub fn meet(&mut self, c: Class) {
        if c != Class::Common && !self.run.met.contains(&c) {
            self.run.met.push(c);
            self.tip = Some((format!("NUEVO: {}", c.name()), c.tip().to_string(), 5.0));
        }
    }

    pub fn grunt(&self, root: Module, class: Class, theme: Theme, pos: Vec2, path: Path) -> Foe {
        let mut s = Ship::new(root, class, theme, pos);
        s.spawn = 0.0;
        s.ang = PI;
        let loot = if self.run.modi == Modifier::Loot { 1.3 } else { 1.0 };
        scale_hp(&mut s.root, self.run.toughness() * loot);
        s.plan = Some(Box::new(s.root.clone()));
        let mut f = Foe::new(s, path, Role::Grunt);
        // en el primer escenario, las chicas todavía caen de un par de tiros
        f.study.soft = self.run.visited.len() <= 1 && self.run.lap == 0 && f.ship.max_count <= crate::expediente::SHELL;
        f
    }

    pub fn spawn_formation(&mut self, f: Formation, behind: bool) {
        let b = self.bounds;
        let tier = self.run.tier();
        let theme = Theme::random();
        let x0 = if behind { -16.0 } else { b.x + 16.0 };
        let dirx = if behind { 1.0 } else { -1.0 };
        let common = Class::Common;
        let mut out = Vec::new();
        match f {
            Formation::Kin => {
                self.spawn_kin();
                return;
            }
            Formation::Snake => {
                let (root, _) = generate(tier * 0.55, false);
                let gap = (root.reach(Vec2::ZERO, 0.0) * 2.4).max(18.0);
                let n = gen_range(4, 7);
                let y0 = gen_range(b.y * 0.22, b.y * 0.78);
                for i in 0..n {
                    out.push(self.grunt(
                        root.clone(),
                        common,
                        theme,
                        vec2(x0 - dirx * i as f32 * gap, y0),
                        Path::Sine {
                            y0,
                            amp: b.y * 0.17,
                            freq: 2.2,
                            speed: 62.0 * dirx,
                            phase: -(i as f32) * 0.55,
                        },
                    ));
                }
            }
            Formation::Vee => {
                let (root, _) = generate(tier * 0.8, false);
                let gap = (root.reach(Vec2::ZERO, 0.0) * 2.2).max(14.0);
                let y0 = gen_range(b.y * 0.5 - gap, b.y * 0.5 + gap);
                for (dx, dy) in [(0.0, 0.0), (1.0, -1.0), (1.0, 1.0), (2.0, -2.0), (2.0, 2.0)] {
                    out.push(self.grunt(
                        root.clone(),
                        common,
                        theme,
                        vec2(x0 - dirx * dx * gap, y0 + dy * gap),
                        Path::Straight {
                            vel: vec2(38.0 * dirx, 0.0),
                        },
                    ));
                }
            }
            Formation::Pincer => {
                let (root, _) = generate(tier * 0.6, false);
                for top in [true, false] {
                    for i in 0..3 {
                        let y = if top {
                            -12.0 - i as f32 * 14.0
                        } else {
                            b.y + 12.0 + i as f32 * 14.0
                        };
                        out.push(self.grunt(
                            root.clone(),
                            common,
                            theme,
                            vec2(b.x * (0.92 - i as f32 * 0.04), y),
                            Path::Dive { stage: 0, ty: 0.0 },
                        ));
                    }
                }
            }
            Formation::Turret => {
                let n = if tier > 2.5 { 2 } else { 1 };
                for i in 0..n {
                    let (root, _) = generate(tier + 1.0, false);
                    let y = if n == 1 {
                        b.y * 0.5
                    } else {
                        b.y * (0.3 + 0.4 * i as f32)
                    };
                    out.push(self.grunt(
                        root,
                        common,
                        Theme::random(),
                        vec2(x0 + i as f32 * 20.0 * -dirx, y),
                        Path::Hold {
                            x: b.x * gen_range(0.76, 0.86),
                            t: 0.0,
                            exit: if y < b.y * 0.5 { -1.0 } else { 1.0 },
                        },
                    ));
                }
            }
            Formation::Swarm => {
                let n = gen_range(6, 10);
                let y0 = gen_range(b.y * 0.15, b.y * 0.85);
                for i in 0..n {
                    let p = vec2(x0 - dirx * i as f32 * 12.0, y0 + gen_range(-14.0, 14.0));
                    let aim = dir_or(self.player - p, vec2(dirx, 0.0));
                    let mut foe = self.grunt(drone(), common, theme, p, Path::Rush { vel: aim * 95.0 });
                    foe.role = Role::Drone;
                    foe.ship.drone = true;
                    out.push(foe);
                }
            }
            Formation::Carrier => {
                let (root, _) = generate(tier + 2.0, false);
                out.push(self.grunt(
                    root,
                    common,
                    theme,
                    vec2(x0, gen_range(b.y * 0.3, b.y * 0.7)),
                    Path::Straight {
                        vel: vec2(17.0 * dirx, 0.0),
                    },
                ));
            }
            Formation::Guard(class) => {
                self.meet(class);
                let heavy = matches!(class, Class::Fortress | Class::Nest);
                let n = if heavy { 1 } else { 2 };
                for i in 0..n {
                    let (root, _) = forge(class, tier + if heavy { 1.0 } else { 0.4 }, false);
                    let y = if n == 1 {
                        gen_range(b.y * 0.4, b.y * 0.6)
                    } else {
                        b.y * (0.26 + 0.48 * i as f32) + gen_range(-10.0, 10.0)
                    };
                    out.push(self.grunt(
                        root,
                        class,
                        theme,
                        vec2(x0 + i as f32 * 26.0, y),
                        Path::Post {
                            at: vec2(b.x * gen_range(0.78, 0.88), y),
                            stay: if heavy { 11.0 } else { 9.0 },
                            exit: vec2(-20.0, if y < b.y * 0.5 { -55.0 } else { 55.0 }),
                            spin: if class == Class::Fortress { 0.5 } else { 0.0 },
                        },
                    ));
                }
            }
            Formation::Sappers => {
                self.meet(Class::Sapper);
                let (root, _) = forge(Class::Sapper, tier * 0.7, false);
                for i in 0..2 {
                    let top = i == 0;
                    let x = b.x * (0.62 + 0.2 * i as f32) + gen_range(-14.0, 14.0);
                    out.push(self.grunt(
                        root.clone(),
                        Class::Sapper,
                        theme,
                        vec2(x, if top { -16.0 } else { b.y + 16.0 }),
                        Path::Straight {
                            vel: vec2(-12.0, if top { 34.0 } else { -34.0 }),
                        },
                    ));
                }
            }
            Formation::Medics => {
                self.meet(Class::Medic);
                let (root, _) = generate(tier * 0.8, false);
                let gap = (root.reach(Vec2::ZERO, 0.0) * 2.2).max(15.0);
                let y0 = gen_range(b.y * 0.35, b.y * 0.65);
                for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (1.0, -2.0), (1.0, 2.0)] {
                    out.push(self.grunt(
                        root.clone(),
                        common,
                        theme,
                        vec2(x0 + dx * gap, y0 + dy * gap),
                        Path::Straight { vel: vec2(-26.0, 0.0) },
                    ));
                }
                let (med, _) = forge(Class::Medic, tier * 0.8, false);
                let mut mt = theme;
                mt.accent = pal(12);
                out.push(self.grunt(
                    med,
                    Class::Medic,
                    mt,
                    vec2(x0 + gap * 1.2, y0),
                    Path::Straight { vel: vec2(-26.0, 0.0) },
                ));
            }
            Formation::Serpent => {
                self.meet(Class::Serpent);
                let (root, _) = forge(Class::Serpent, tier, false);
                let y0 = gen_range(b.y * 0.38, b.y * 0.62);
                out.push(self.grunt(
                    root,
                    Class::Serpent,
                    theme,
                    vec2(x0, y0),
                    Path::Sine {
                        y0,
                        amp: b.y * 0.27,
                        freq: 1.15,
                        speed: 40.0 * dirx,
                        phase: gen_range(0.0, TAU),
                    },
                ));
            }
            Formation::Hydra => {
                self.meet(Class::Hydra);
                let (root, _) = forge(Class::Hydra, tier, false);
                let y = gen_range(b.y * 0.35, b.y * 0.65);
                out.push(self.grunt(
                    root,
                    Class::Hydra,
                    theme,
                    vec2(x0 + 10.0, y),
                    Path::Post {
                        at: vec2(b.x * 0.72, y),
                        stay: 13.0,
                        exit: vec2(-50.0, 0.0),
                        spin: 0.3,
                    },
                ));
            }
        }
        let tough = self.run.toughness();
        for f in out.iter_mut() {
            f.fire = gen_range(1.0, 2.5);
            if f.role == Role::Grunt && f.ship.stats.turrets > 0 && self.deal_drill() {
                f.drill = true;
                f.ship.theme.accent = pal(11);
            }
            // las páginas que ya cerró se notan en las naves nuevas
            if f.shelled() {
                if let Some(l) = self.run.inborn() {
                    adapt(&mut f.ship, l, tough);
                    f.study.lesson = Some(l);
                }
            }
        }
        // la formación queda anotada: si te cuesta, tendrá descendencia
        if let Some(g) = out.iter().find(|g| g.role == Role::Grunt && g.ship.stats.count >= 3) {
            let (root, class, theme) = (g.ship.root.clone(), g.ship.class, g.ship.theme);
            let n = out.iter().filter(|g| g.role == Role::Grunt).count() as u32;
            let id = self.run.lin.enroll(&root, class, theme, n);
            for g in out.iter_mut().filter(|g| g.role == Role::Grunt) {
                g.gene = id;
            }
        }
        self.foes.extend(out);
    }

    fn update_foes(&mut self, dt: f32) {
        let b = self.bounds;
        let eye = self.heart().map_or(b * vec2(0.74, 0.5), |h| h.eye(b));
        let player = self.player;
        let fire_rate = (0.34 + 0.11 * self.run.late(0.5)) * (1.0 + 0.55 * self.run.push());
        let bs = self.bspeed();
        let mut shots = Vec::new();
        let mut spawns = Vec::new();
        let mut exhaust = Vec::new();
        let mut escapes = Vec::new();
        let mut heals: Vec<Vec2> = Vec::new();
        let mut mines: Vec<Vec2> = Vec::new();
        let mut docked: Vec<Vec2> = Vec::new();
        let mut beams: Vec<Beam> = Vec::new();
        let mut regrown: Vec<Vec2> = Vec::new();
        // las que cargan perforantes: todo lo que salga de ellas perfora
        let drills: Vec<(Vec2, f32)> = self
            .foes
            .iter()
            .filter(|f| f.drill)
            .map(|f| (f.ship.pos, f.ship.reach + 12.0))
            .collect();
        let wise: Vec<(Vec2, f32, Lesson)> = self
            .foes
            .iter()
            .filter_map(|f| Some((f.ship.pos, f.ship.reach + 12.0, f.study.lesson?)))
            .filter(|w| matches!(w.2, Lesson::Lead | Lesson::Side(_)))
            .collect();
        let (mut lance_warn, mut lance_fire) = (false, false);
        let open = self.nest.breach > 0.0;
        let scroll = self.scroll_speed;
        let hub = self.nova.core;
        let rim = self.hole.rim;
        let cave: Vec<(f32, f32)> = self.foes.iter().map(|f| self.cave(f.ship.pos.x)).collect();
        // en el fuego cruzado cada bando le dispara al otro
        let sides: Vec<(u8, Vec2)> = self
            .foes
            .iter()
            .filter(|f| f.team != 0)
            .map(|f| (f.team, f.ship.pos))
            .collect();
        // los que pelean por ti no te apuntan ni te estorban
        let ally = [1u8, 2].into_iter().find(|t| self.rift.friendly(*t)).unwrap_or(0);
        let flag = self.rift.war.flag.as_ref().map(|f| f.pos);
        let hurry = 1.0 + 0.32 * self.run.push() + 0.35 * self.frenzy();
        for (fi, f) in self.foes.iter_mut().enumerate() {
            let friend = f.team != 0 && f.team == ally;
            // con la alerta alta, las naves vuelan y disparan con más prisa
            let dt = if f.team == 0 && matches!(f.role, Role::Grunt | Role::Drone | Role::Elite) {
                dt * hurry
            } else {
                dt
            };
            f.t += dt;
            f.aiming -= dt;
            let phase = f.has(Affix::Phase);
            let regen = f.has(Affix::Regen) || f.role == Role::Final;
            let swift = f.has(Affix::Swift);
            let s = &mut f.ship;
            // rasgo fantasma: cada tanto se vuelve intangible
            f.lit = (f.lit - dt).max(0.0);
            let want = if f.lock == Lock::Shade && f.lit <= 0.0 {
                // a oscuras no se ve ni se deja tocar
                0.0
            } else if phase && (f.t % 4.4) > 3.0 {
                0.25
            } else {
                1.0
            };
            s.fade += (want - s.fade) * (1.0 - (-8.0 * dt).exp());
            if regen && s.plan.is_some() {
                let every = if f.role == Role::Final { 3.2 } else { 2.1 };
                if (f.t / every).floor() > ((f.t - dt) / every).floor() && s.regrow() {
                    regrown.push(s.pos);
                }
            }
            if s.shield_flash > 0.0 {
                s.shield_flash -= dt;
            }
            let ang_goal;
            s.pos -= f.off;
            match &mut f.path {
                Path::Sine {
                    y0,
                    amp,
                    freq,
                    speed,
                    phase,
                } => {
                    s.pos.x += *speed * dt;
                    s.pos.y = *y0 + *amp * (f.t * *freq + *phase).sin();
                    ang_goal = if *speed < 0.0 { PI } else { 0.0 } + 0.4 * (f.t * *freq + *phase).cos();
                }
                Path::Post { at, stay, exit, spin } => {
                    if *stay > 0.0 {
                        let goal = *at + vec2((f.t * 0.7).sin() * 6.0, (f.t * 1.1).sin() * 9.0);
                        s.pos += (goal - s.pos) * (1.0 - (-1.6 * dt).exp());
                        if s.pos.distance(*at) < 40.0 {
                            *stay -= dt;
                        }
                    } else {
                        s.pos += *exit * dt;
                    }
                    ang_goal = if *spin != 0.0 {
                        s.ang + *spin * dt * 5.0
                    } else if friend {
                        flag.map_or(0.0, |p| (p - s.pos).to_angle())
                    } else {
                        (player - s.pos).y.atan2((player - s.pos).x)
                    };
                }
                Path::Elite { ty } => {
                    let k = if swift { 1.7 } else { 0.8 };
                    *ty += (player.y - *ty) * (1.0 - (-k * dt).exp());
                    let goal = vec2(
                        b.x * 0.78 + (f.t * 0.6).sin() * b.x * 0.07,
                        (*ty + (f.t * 1.7).sin() * 22.0).clamp(30.0, b.y - 24.0),
                    );
                    s.pos += (goal - s.pos) * (1.0 - (-(if swift { 2.6 } else { 1.5 }) * dt).exp());
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                    if f.t > 34.0 {
                        f.path = Path::Leave {
                            vel: vec2(130.0, -20.0),
                        };
                    }
                }
                Path::Anchor { top } => {
                    s.pos.x -= scroll * dt;
                    let (a, c) = cave[fi];
                    s.pos.y = if *top { a + 3.0 } else { c - 3.0 };
                    let to = (player - s.pos).y.atan2((player - s.pos).x);
                    ang_goal = to;
                }
                Path::Roam { style, at, next } => {
                    *next -= dt;
                    let c = vec2(b.x * 0.74, b.y * 0.5);
                    let goal = match style {
                        // ronda ancha
                        0 => c + vec2((f.t * 0.5).sin() * b.x * 0.12, (f.t * 0.83).sin() * b.y * 0.24),
                        // péndulo de arriba abajo
                        1 => c + vec2(0.0, (f.t * 0.7).sin() * b.y * 0.3),
                        // salta de un puesto a otro
                        2 => {
                            if *next <= 0.0 {
                                *next = gen_range(2.4, 4.0);
                                *at = vec2(b.x * gen_range(0.58, 0.84), b.y * gen_range(0.24, 0.76));
                            }
                            *at
                        }
                        // te persigue la altura
                        _ => vec2(
                            c.x + (f.t * 0.6).sin() * b.x * 0.08,
                            player.y.clamp(b.y * 0.22, b.y * 0.78),
                        ),
                    };
                    let k = [1.2, 1.4, 2.6, 0.7][*style as usize % 4];
                    // que quepa entero, también con el mundo acostado
                    let goal = vec2(goal.x.min(b.x - s.reach * 0.92), goal.y);
                    s.pos += (goal - s.pos) * (1.0 - (-k * dt).exp());
                    ang_goal = if s.spin != 0.0 {
                        s.ang + s.spin * dt * 5.0
                    } else {
                        (player - s.pos).y.atan2((player - s.pos).x)
                    };
                }
                Path::Orbit { a, r, goal, w, stay } => {
                    *a += *w * dt;
                    if *stay > 0.0 {
                        *r += (*goal - *r) * (1.0 - (-1.1 * dt).exp());
                        if (*goal - *r).abs() < 14.0 {
                            *stay -= dt;
                        }
                    } else {
                        *r += 62.0 * dt;
                    }
                    s.pos = hub + Vec2::from_angle(*a) * *r;
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                }
                Path::Infall { a, r, w, v } => {
                    let k = dilation(rim, *r);
                    *a += *w * (90.0 / r.max(24.0)).powf(1.5) * k * dt;
                    *r -= *v * (0.3 + 0.7 * k) * dt;
                    s.pos = hub + Vec2::from_angle(*a) * *r;
                    // la luz ya casi no sale de ahí
                    s.fade = s.fade.min(((*r - rim - 5.0) / 22.0).clamp(0.05, 1.0));
                    s.dead |= *r < rim + 6.0;
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                }
                Path::Sink { v } => {
                    *v += 220.0 * dt;
                    let d = hub - s.pos;
                    s.pos += dir_or(d, Vec2::X) * (*v * dt).min(d.length());
                    ang_goal = s.ang + 1.2;
                    s.dead |= d.length() < 12.0;
                }
                Path::Thief { at } => {
                    s.pos += (*at - s.pos) * (1.0 - (-2.4 * dt).exp());
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                }
                Path::Straight { vel } | Path::Leave { vel } => {
                    s.pos += *vel * dt;
                    ang_goal = vel.y.atan2(vel.x);
                }
                Path::Dive { stage, ty } => {
                    if *stage == 0 {
                        let goal = vec2(b.x * 0.66, if s.pos.y < b.y * 0.5 { b.y * 0.25 } else { b.y * 0.75 });
                        let v = dir_or(goal - s.pos, Vec2::NEG_X) * 110.0;
                        s.vel += (v - s.vel) * (1.0 - (-4.0 * dt).exp());
                        if s.pos.distance(goal) < 14.0 {
                            *stage = 1;
                            *ty = player.y;
                        }
                    } else {
                        let goal = vec2(-60.0, *ty);
                        let v = dir_or(goal - s.pos, Vec2::NEG_X) * 125.0;
                        s.vel += (v - s.vel) * (1.0 - (-2.5 * dt).exp());
                    }
                    s.pos += s.vel * dt;
                    ang_goal = s.vel.y.atan2(s.vel.x);
                }
                Path::Hold { x, t, exit } => {
                    if *t <= 0.0 && s.pos.x > *x {
                        s.pos.x -= 70.0 * dt;
                        if s.pos.x <= *x {
                            *t = 0.001;
                        }
                    } else {
                        *t += dt;
                        s.pos.y += (f.t * 1.3).sin() * 8.0 * dt;
                        if *t > 7.5 {
                            s.pos.y += *exit * 55.0 * dt;
                            s.pos.x -= 15.0 * dt;
                        }
                    }
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                }
                Path::Rush { vel } => {
                    s.pos += *vel * dt;
                    ang_goal = vel.y.atan2(vel.x);
                }
                Path::Chase => {
                    let v = dir_or(player - s.pos, Vec2::NEG_X) * s.speed();
                    s.vel += (v - s.vel) * (1.0 - (-2.0 * dt).exp());
                    s.pos += s.vel * dt;
                    ang_goal = s.vel.y.atan2(s.vel.x);
                    if f.t > 11.0 {
                        // si no te alcanza, se retira
                        f.path = Path::Leave {
                            vel: vec2(-110.0, s.vel.y * 0.4),
                        };
                    }
                }
                Path::Nemesis { dash, burst, ty } => {
                    // duelo: se queda a la derecha, sigue tu altura con retraso y a veces embiste
                    *dash -= dt;
                    *burst -= dt;
                    let fast = *dash < 0.45 && *dash > 0.0;
                    if *dash <= 0.0 {
                        *dash = gen_range(2.2, 3.4);
                        *ty = player.y;
                    }
                    if !fast {
                        *ty += (player.y - *ty) * (1.0 - (-1.2 * dt).exp());
                    }
                    let goal = vec2(b.x * 0.8 + (f.t * 0.9).sin() * 18.0, *ty + (f.t * 2.0).sin() * 10.0);
                    let k = if fast { 9.0 } else { 2.0 };
                    s.pos += (goal - s.pos) * (1.0 - (-k * dt).exp());
                    if *burst <= 0.0 {
                        *burst = 1.5;
                        let d = dir_or(player - s.pos, Vec2::NEG_X);
                        for i in 0..5 {
                            let a = (i as f32 - 2.0) * 0.12;
                            shots.push((s.pos + d * s.reach * 0.6, rot(d, a) * 92.0, ShotKind::Needle, 0, 0));
                        }
                    }
                    ang_goal = (player - s.pos).y.atan2((player - s.pos).x);
                    // escapa si pierde la mitad de las piezas (las dos primeras veces)
                    if (s.stats.count as usize) * 2 < s.max_count {
                        escapes.push(fi);
                    }
                }
                Path::Final => {
                    // la guardia del Corazón flota justo delante de su ojo
                    let goal = eye + vec2(0.0, (f.t * 0.4).sin() * b.y * 0.05);
                    s.pos += (goal - s.pos) * (1.0 - (-dt).exp());
                    ang_goal = s.ang + s.spin * dt * 4.0;
                    f.fire -= dt;
                    let frac = s.stats.count as f32 / s.max_count.max(1) as f32;
                    if f.fire <= 0.0 && s.pos.x < b.x - 10.0 {
                        f.fire = if frac < 0.5 { 0.16 } else { 0.3 };
                        let a = f.t * 2.3;
                        let arms = if frac < 0.5 { 3 } else { 2 };
                        for k in 0..arms {
                            let d = Vec2::from_angle(a + k as f32 * TAU / arms as f32);
                            shots.push((s.pos + d * 8.0, d * 58.0, ShotKind::Dot, 0, 0));
                        }
                    }
                }
            }
            f.off += (f.want - f.off) * (1.0 - (-4.5 * dt).exp());
            s.pos += f.off;
            let turn = if matches!(f.path, Path::Final)
                || matches!(f.path, Path::Post { spin, .. } if spin != 0.0)
                || (matches!(f.path, Path::Roam { .. }) && s.spin != 0.0)
            {
                1.0
            } else if f.aiming > 0.0 {
                1.0 - (-0.35 * dt).exp()
            } else {
                1.0 - (-5.0 * dt).exp()
            };
            s.ang = angle_lerp(s.ang, ang_goal, turn);
            if f.role == Role::Smuggler {
                s.pos.y += (f.t * 2.4).sin() * 20.0 * dt;
            }
            let on_screen = s.pos.x < b.x - 4.0 && s.pos.x > 4.0;
            let rate = match f.role {
                Role::Final => fire_rate * 1.8,
                Role::Nemesis => fire_rate * 1.5,
                Role::Elite => fire_rate * if swift { 2.1 } else { 1.5 },
                Role::Smuggler | Role::Thief => 0.0,
                Role::Colossus => fire_rate * 0.8,
                Role::Forged => fire_rate * 1.1,
                _ if f.team != 0 => 1.5,
                _ => fire_rate,
            };
            let foe_target = sides
                .iter()
                .filter(|(t, _)| f.team != 0 && *t != f.team)
                .map(|(_, p)| *p)
                .min_by(|a, c| a.distance_squared(s.pos).total_cmp(&c.distance_squared(s.pos)));
            // en la guerra, los enemigos te cuentan como uno más de tu flota
            let foe_target = match (foe_target, friend) {
                (Some(q), false) if ally != 0 && player.distance(s.pos) < q.distance(s.pos) => Some(player),
                (None, true) => Some(flag.unwrap_or(s.pos + vec2(200.0, 0.0))),
                (q, _) => q,
            };
            let mut ctx = Tick {
                target: foe_target.unwrap_or(player),
                time: f.t,
                fire_rate: rate.max(0.01),
                ..Default::default()
            };
            s.root.tick(s.pos, s.ang, dt, &mut ctx);
            if s.docking {
                s.docking = s.root.docking();
                s.refresh();
            }
            docked.extend(ctx.docked);
            if friend {
                // de lo que sueltan, solo las balas saben de bandos
                ctx.beams.clear();
                ctx.mines.clear();
                ctx.spawns.clear();
            }
            let quiet = f.role == Role::Smuggler
                || (f.role == Role::Colossus && open)
                || matches!(f.path, Path::Sink { .. })
                || matches!(f.path, Path::Orbit { r, .. } if r < 50.0);
            if on_screen && !quiet && s.solid() {
                let (team, gene) = (f.team, f.gene);
                shots.extend(
                    ctx.shots
                        .into_iter()
                        .map(|(p, d)| (p, d * 70.0, ShotKind::Dot, team, gene)),
                );
                for (p, d) in ctx.orbs {
                    for a in [-0.3f32, 0.0, 0.3] {
                        shots.push((p, rot(d, a) * 46.0, ShotKind::Orb, team, gene));
                    }
                }
                for (p, d, warning) in ctx.beams {
                    f.aiming = 0.12;
                    let w = if warning { 1.0 } else { 2.5 };
                    let ramp = if f.drill { Ramp::Gold } else { Ramp::Red };
                    let mut bm = Beam::now(p, p + d * (b.x + b.y), w, ramp, warning);
                    bm.gene = gene;
                    beams.push(bm);
                    if warning {
                        lance_warn = true;
                    } else {
                        lance_fire = true;
                    }
                }
                heals.extend(ctx.heals);
                mines.extend(ctx.mines);
            }
            if !s.drone && on_screen && !quiet {
                spawns.extend(ctx.spawns.into_iter().map(|p| (p, s.theme)));
            }
            exhaust.extend(ctx.exhaust);
        }
        self.beams.append(&mut beams);
        if lance_warn && self.x.lance_snd <= 0.0 {
            self.x.lance_snd = 0.5;
            self.snd(Sfx::LanceWarn);
        }
        if lance_fire && self.x.lance_snd <= 0.22 {
            self.x.lance_snd = 0.4;
            self.snd(Sfx::LanceFire);
        }
        for p in mines {
            self.x.mines.push(Mine::new(p, vec2(-14.0, gen_range(-5.0, 5.0))));
        }
        for p in docked {
            self.parts.burst(p, Ramp::Steel, 8, 60.0, 0.25);
            self.snd(Sfx::Dock);
        }
        for p in regrown {
            self.ring_fx(p, 50.0, 0.3, Ramp::Lime);
        }
        for p in heals {
            self.heal_wave(p);
        }
        // con la alerta alta, cualquier torreta puede adelantarse
        // (y desde que cierra la página de a dónde vas, todas un poco más)
        let read = self.run.file.knows(crate::expediente::Page::Reflex) as u8 as f32;
        let guess = 0.09 * (self.run.alert - 1.5).max(0.0) + 0.16 * read;
        let burst = 0.17 * (self.run.alert - 1.0).max(0.0);
        for (p, v, k, team, gene) in shots {
            let mut v = v;
            if team == 0 && k == ShotKind::Dot && gen_range(0.0, 1.0) < burst {
                // y una torreta suelta tres en vez de una
                for s in [-0.17f32, 0.17] {
                    self.enemy_shot(p, rot(v, s) * bs * 0.94, k);
                    if let Some(e) = self.ebullets.last_mut() {
                        e.gene = gene;
                    }
                    if drills.iter().any(|(q, r)| q.distance_squared(p) < r * r) {
                        self.sharpen();
                    }
                }
            }
            if team == 0 && k == ShotKind::Dot {
                let l = wise.iter().find(|(q, r, _)| q.distance_squared(p) < r * r).map(|w| w.2);
                let speed = v.length();
                match l {
                    Some(Lesson::Side(down)) => {
                        // una para ti y otra para el lado al que siempre te vas
                        let at = player + vec2(0.0, if down { 27.0 } else { -27.0 });
                        self.enemy_shot(p, dir_or(at - p, v / speed) * speed * bs, k);
                    }
                    Some(Lesson::Lead) => v = self.lead(p, v, bs),
                    _ if gen_range(0.0, 1.0) < guess => v = self.lead(p, v, bs),
                    _ => {}
                }
            }
            self.team_shot(p, v * bs * if team != 0 { 1.5 } else { 1.0 }, k, team);
            if let Some(e) = self.ebullets.last_mut() {
                e.gene = gene;
            }
            let sharp = drills.iter().any(|(q, r)| q.distance_squared(p) < r * r);
            if sharp && team == 0 {
                self.sharpen();
            }
            self.parts.spark(
                p,
                v * 0.4,
                0.12,
                4.0,
                if sharp { Ramp::Gold } else { Ramp::Red },
                1,
                true,
            );
        }
        let drones = self.foes.iter().filter(|f| f.role == Role::Drone).count();
        for (i, (p, theme)) in spawns.into_iter().enumerate() {
            if drones + i < 24 {
                let mut s = Ship::new(drone(), Class::Common, theme, p);
                s.drone = true;
                s.spawn = 0.0;
                self.ring_fx(p, 60.0, 0.3, theme.ramp);
                self.foes.push(Foe::new(s, Path::Chase, Role::Drone));
            }
        }
        for (p, d) in exhaust {
            self.parts.spark(
                p,
                d * gen_range(20.0, 45.0),
                gen_range(0.2, 0.4),
                3.0,
                Ramp::Fire,
                1,
                gen_range(0, 4) == 0,
            );
        }
        for fi in escapes {
            self.nemesis_escape(fi);
        }
        // separación entre naves
        let n = self.foes.len();
        for i in 0..n {
            for j in (i + 1)..n {
                let push = {
                    let (a, c) = (&self.foes[i].ship, &self.foes[j].ship);
                    // los trenes, las serpientes y los jefes no se dejan empujar
                    let long = |s: &Ship| s.boss.is_some() || s.class == Class::Serpent || s.reach > 60.0;
                    if long(a) || long(c) {
                        continue;
                    }
                    let d = a.pos - c.pos;
                    let rr = (a.reach + c.reach) * 0.6;
                    let d2 = d.length_squared();
                    if d2 >= rr * rr || d2 < 0.0001 {
                        continue;
                    }
                    let dist = d2.sqrt();
                    d / dist * (rr - dist) * 0.5
                };
                self.foes[i].ship.pos += push;
                self.foes[j].ship.pos -= push;
            }
        }
        // las que salieron de la pantalla se van
        let mut gone = Vec::new();
        for (i, f) in self.foes.iter().enumerate() {
            let p = f.ship.pos;
            let r = f.ship.reach + 30.0;
            let out = match f.role {
                Role::Smuggler => p.x > b.x + r + 40.0,
                Role::Final | Role::Colossus | Role::Forged => false,
                Role::Thief => matches!(f.path, Path::Leave { .. }) && (p.x < -r || p.x > b.x + r),
                Role::Nemesis | Role::Elite => matches!(f.path, Path::Leave { .. }) && p.x > b.x + r,
                _ if matches!(f.path, Path::Infall { .. }) => false,
                _ if matches!(f.path, Path::Orbit { .. }) => p.x < -r || p.x > b.x + r || p.y < -r || p.y > b.y + r,
                _ if heading_right(&f.path) => p.x > b.x + r || p.y < -r - 60.0 || p.y > b.y + r + 60.0,
                _ => (p.x < -r && f.t > 0.5) || p.x > b.x + r + 420.0 || p.y < -r - 60.0 || p.y > b.y + r + 60.0,
            };
            if out || f.ship.dead {
                gone.push(i);
            }
        }
        for i in gone.into_iter().rev() {
            let f = self.foes.remove(i);
            self.run.lin.credit(f.gene, 0, 0, f.t);
            self.leak_out(&f);
            if f.role == Role::Smuggler && !f.ship.dead {
                self.banner("SE ESCAPÓ", "EL CONTRABANDISTA HUYÓ CON EL BOTÍN", Ramp::Gold);
            }
            if f.role == Role::Elite && !f.ship.dead {
                self.banner("LA ÉLITE SE FUE", "SE LLEVÓ SU TARJETA", Ramp::Red);
            }
        }
    }

    fn nemesis_escape(&mut self, fi: usize) {
        if self.run.nemesis.meetings >= 2 || self.run.zone == Zone::Heart {
            return;
        }
        let name = self.run.nemesis.name.clone();
        let f = &mut self.foes[fi];
        if matches!(f.path, Path::Leave { .. }) {
            return;
        }
        f.path = Path::Leave {
            vel: vec2(160.0, -20.0),
        };
        let pos = f.ship.pos;
        self.run.nemesis.meetings += 1;
        self.banner(format!("{name} ESCAPA"), "«¡NOS VOLVEREMOS A VER, PILOTO!»", Ramp::Lime);
        self.drop_pickup(pos, Boost::random());
        self.add_score(1500, pos, true);
        self.events.retain(|e| e.kind != Ev::Nemesis);
    }

    // ───────────────────────── eventos ─────────────────────────

    pub fn start_event(&mut self, kind: Ev) {
        let b = self.bounds;
        self.run.events_seen += 1;
        if kind == Ev::Dance {
            self.name_dance();
        } else {
            // para no repetirlo en esta partida
            self.run.seen.push(kind);
        }
        if !matches!(kind, Ev::Nemesis | Ev::Elite | Ev::Vista) {
            self.banner(kind.name(), kind.hint(), kind.ramp());
        }
        if kind != Ev::Vista {
            self.snd(Sfx::Alarm);
        }
        let ev = ActiveEv {
            kind,
            t: 0.0,
            dur: kind.duration(),
            spawn: 0.0,
        };
        match kind {
            Ev::Collapse => {
                self.meteors
                    .push(Meteor::new(vec2(b.x + 40.0, b.y * 0.5), vec2(-14.0, 0.0), 4));
            }
            Ev::Blackout => self.dark_goal = 1.0,
            Ev::SolarWind => {
                let up = if gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
                self.wind = vec2(-25.0, 45.0 * up);
            }
            Ev::GoldRain => self.gold = kind.duration(),
            Ev::Hole => self.holes.push(Hole {
                pos: vec2(b.x + 30.0, gen_range(b.y * 0.3, b.y * 0.7)),
                vel: vec2(-24.0, gen_range(-8.0, 8.0)),
                life: 14.0,
                max: 14.0,
            }),
            Ev::Ambush => self.ambush_warn = 1.4,
            Ev::Smuggler => {
                let tier = self.run.tier() + 1.5;
                let (root, _) = generate(tier, false);
                let mut theme = Theme::random();
                theme.ramp = Ramp::Gold;
                theme.accent = pal(10);
                let mut s = Ship::new(
                    root,
                    Class::Common,
                    theme,
                    vec2(-30.0, gen_range(b.y * 0.25, b.y * 0.75)),
                );
                s.spawn = 0.0;
                s.ang = 0.0;
                scale_hp(&mut s.root, 1.6);
                self.foes
                    .push(Foe::new(s, Path::Straight { vel: vec2(78.0, 0.0) }, Role::Smuggler));
            }
            Ev::Nemesis => {
                let nm = &self.run.nemesis;
                let lvl = nm.meetings as f32;
                let class = [Class::Common, Class::Lancer, Class::Bomber][nm.meetings.min(2) as usize];
                let (root, _) = forge(class, self.run.tier() + 2.0 + lvl, false);
                let mut s = Ship::new(root, class, nm.theme, vec2(b.x + 40.0, b.y * 0.5));
                s.spawn = 0.0;
                s.ang = PI;
                scale_hp(&mut s.root, 1.8 + lvl * 0.4);
                let last = nm.meetings >= 2 || self.run.zone == Zone::Heart;
                let title = format!("NÉMESIS: {}", nm.name);
                let taunt = if last {
                    "«ESTA ES LA ÚLTIMA VEZ»"
                } else {
                    TAUNTS[gen_range(0, TAUNTS.len())]
                };
                self.banner(title, taunt, Ramp::Lime);
                self.foes.push(Foe::new(
                    s,
                    Path::Nemesis {
                        dash: 2.5,
                        burst: 2.0,
                        ty: b.y * 0.5,
                    },
                    Role::Nemesis,
                ));
            }
            Ev::Vista => self.start_vista(),
            Ev::Colossus => {
                self.spawn_colossus();
                self.run.mind.say("MIRA SU NÚCLEO. ¿TE RECONOCES?");
            }
            _ => self.start_extra(kind),
        }
        self.events.push(ev);
    }

    /// A veces dos acontecimientos llegan juntos y se vuelven otra cosa.
    fn fuse_event(&mut self, ev: Ev) {
        const LIGHT: [Ev; 8] = [
            Ev::Blackout,
            Ev::SolarWind,
            Ev::Storm,
            Ev::Comets,
            Ev::Jellies,
            Ev::Spores,
            Ev::BrokenTime,
            Ev::GoldRain,
        ];
        let total = self.run.cleared;
        let solo = matches!(
            ev,
            Ev::Nemesis
                | Ev::Elite
                | Ev::Colossus
                | Ev::Vista
                | Ev::Merchant
                | Ev::Portal
                | Ev::Dice
                | Ev::Smuggler
                | Ev::Sos
        );
        let chance = (0.1 + 0.07 * total as f32).min(0.5);
        if solo || total == 0 || self.events.len() > 1 || gen_range(0.0, 1.0) > chance {
            return;
        }
        let pool: Vec<Ev> = LIGHT
            .into_iter()
            .filter(|e| *e != ev && !self.run.seen.contains(e))
            .collect();
        if pool.is_empty() {
            return;
        }
        let other = pool[gen_range(0, pool.len())];
        self.start_event(other);
        // un solo cartel con los dos nombres
        self.banners.retain(|b| b.title != ev.name() && b.title != other.name());
        self.banner(format!("{} + {}", ev.name(), other.name()), "DOS A LA VEZ", ev.ramp());
    }

    /// Un muro de lado a lado con un hueco.
    pub fn wall_gate(&mut self, x: f32, gy: f32, gap: f32) {
        let b = self.bounds;
        if self.blocks.len() > 4 {
            return;
        }
        let vel = vec2(-self.scroll_speed - 18.0, 0.0);
        for rect in [
            Rect::new(x, -4.0, 14.0, gy - gap * 0.5 + 4.0),
            Rect::new(x, gy + gap * 0.5, 14.0, b.y - gy - gap * 0.5 + 4.0),
        ] {
            self.blocks.push(Block { rect, vel, press: None });
        }
    }

    fn end_event(&mut self, kind: Ev) {
        match kind {
            Ev::Blackout => self.dark_goal = self.base_dark(),
            Ev::SolarWind => self.wind = Vec2::ZERO,
            Ev::Nemesis => {
                // si se acaba el tiempo, se retira
                let name = self.run.nemesis.name.clone();
                if let Some(f) = self.foes.iter_mut().find(|f| f.role == Role::Nemesis) {
                    if !matches!(f.path, Path::Leave { .. }) {
                        f.path = Path::Leave { vel: vec2(160.0, 0.0) };
                        self.run.nemesis.meetings += 1;
                        self.banner(format!("{name} SE RETIRA"), "«NO TENGO TIEMPO PARA TI»", Ramp::Lime);
                    }
                }
            }
            Ev::Vista => self.end_vista(),
            _ => self.end_extra(kind),
        }
    }

    pub fn update_events(&mut self, dt: f32) {
        let b = self.bounds;
        let player = self.player;
        let scroll = self.scroll_speed;
        let mut ended = Vec::new();
        let kinds: Vec<(usize, Ev)> = self.events.iter().enumerate().map(|(i, e)| (i, e.kind)).collect();
        for (i, kind) in kinds {
            let (t, spawn_ready) = {
                let e = &mut self.events[i];
                e.t += dt;
                e.spawn -= dt;
                if e.t >= e.dur {
                    ended.push(i);
                }
                (e.t, e.spawn <= 0.0)
            };
            match kind {
                Ev::Vista => self.update_vista(t, dt),
                Ev::RockRain if spawn_ready => {
                    self.events[i].spawn = 0.32;
                    let lvl = [0u8, 0, 1, 1, 2][gen_range(0, 5)];
                    let top = gen_range(0, 3) == 0;
                    let pos = if top {
                        vec2(gen_range(b.x * 0.5, b.x + 20.0), -16.0)
                    } else {
                        vec2(b.x + 20.0, gen_range(10.0, b.y - 10.0))
                    };
                    let vel = vec2(
                        -gen_range(60.0, 115.0),
                        if top {
                            gen_range(30.0, 70.0)
                        } else {
                            gen_range(-12.0, 25.0)
                        },
                    );
                    self.meteors.push(Meteor::new(pos, vel, lvl));
                }
                Ev::Miners if spawn_ready && t < 11.0 => {
                    self.events[i].spawn = 3.4;
                    let gap = gen_range(40.0, 90.0);
                    let y = gen_range(16.0, b.y - gap - 8.0);
                    let hp = 5.0 + self.run.tier();
                    self.pairs.push(Pair {
                        a: vec2(b.x + 12.0, y),
                        b: vec2(b.x + 12.0, y + gap),
                        vel: vec2(-36.0, 0.0),
                        hp: [hp, hp],
                        hit: [0.0; 2],
                        t: 2.2,
                    });
                }
                Ev::Collapse if spawn_ready && t < 14.0 => {
                    self.events[i].spawn = 1.6;
                    let lvl = gen_range(0, 2);
                    self.meteors.push(Meteor::new(
                        vec2(b.x + 12.0, gen_range(10.0, b.y - 10.0)),
                        vec2(-gen_range(40.0, 70.0), gen_range(-10.0, 10.0)),
                        lvl,
                    ));
                }
                Ev::Storm if spawn_ready => {
                    self.events[i].spawn = 0.62;
                    let x = (player.x + gen_range(-70.0, 70.0)).clamp(10.0, b.x - 10.0);
                    self.strikes.push(Strike {
                        x,
                        warn: 1.0,
                        life: 0.25,
                        seed: gen_range(0, 9999),
                    });
                }
                Ev::Jellies if spawn_ready && t < 11.0 => {
                    self.events[i].spawn = 1.5;
                    self.jellies.push(Jelly {
                        pos: vec2(b.x + 12.0, gen_range(20.0, b.y - 16.0)),
                        vel: vec2(-28.0, 0.0),
                        t: gen_range(0.0, 6.0),
                        hp: 5.0 + self.run.tier(),
                        hit: 0.0,
                        beat: gen_range(1.0, 2.2),
                    });
                }
                Ev::Spores if spawn_ready && t < 12.0 => {
                    self.events[i].spawn = 1.9;
                    let c = vec2(b.x + 14.0, gen_range(24.0, b.y - 24.0));
                    for k in 0..4 {
                        self.spores.push(Spore {
                            pos: c + Vec2::from_angle(k as f32 * TAU / 4.0 + gen_range(0.0, 1.0)) * 12.0,
                            vel: vec2(-scroll - 12.0, gen_range(-8.0, 8.0)),
                            hp: 1.0,
                            t: gen_range(0.0, 4.0),
                            fuse: -1.0,
                        });
                    }
                }
                Ev::Lasers if spawn_ready && t < 11.0 => {
                    self.events[i].spawn = 2.2;
                    let way = gen_range(0, 3);
                    if way == 2 {
                        // centinelas: le apuntan a lo que vean, seas tú o no
                        let near = self
                            .foes
                            .iter()
                            .filter(|f| f.role == Role::Grunt && f.ship.pos.x < b.x - 8.0 && f.ship.pos.x > 40.0)
                            .map(|f| f.ship.pos)
                            .min_by(|p, q| p.distance_squared(player).total_cmp(&q.distance_squared(player)));
                        let eyes = [
                            (vec2(gen_range(b.x * 0.15, b.x * 0.85), -6.0), near.unwrap_or(player)),
                            (vec2(gen_range(b.x * 0.15, b.x * 0.85), b.y + 6.0), player),
                        ];
                        for (from, to) in eyes {
                            let d = dir_or(to - from, Vec2::Y);
                            self.beams.push(Beam::aimed(from, d, 1.0, 0.8, 3.0, Ramp::Red));
                        }
                    } else if way == 0 {
                        let x = gen_range(b.x * 0.3, b.x * 0.9);
                        let v = if x > player.x { -38.0 } else { 38.0 };
                        self.beams.push(Beam {
                            a: vec2(x, -10.0),
                            b: vec2(x, b.y + 10.0),
                            warn: 1.0,
                            life: 3.0,
                            width: 2.0,
                            ramp: Ramp::Red,
                            gene: 0,
                            vel: vec2(v, 0.0),
                        });
                    } else {
                        let y = gen_range(b.y * 0.2, b.y * 0.8);
                        let v = if y > player.y { -26.0 } else { 26.0 };
                        self.beams.push(Beam {
                            a: vec2(-10.0, y),
                            b: vec2(b.x + 10.0, y),
                            warn: 1.0,
                            life: 3.0,
                            width: 2.0,
                            ramp: Ramp::Red,
                            gene: 0,
                            vel: vec2(0.0, v),
                        });
                    }
                }
                Ev::Gates if spawn_ready && t < 12.0 => {
                    self.events[i].spawn = 2.7;
                    if self.blocks.len() <= 4 {
                        let gap = 58.0;
                        let gy = gen_range(gap * 0.5 + 16.0, b.y - gap * 0.5 - 8.0);
                        self.wall_gate(b.x + 8.0, gy, gap);
                    }
                }
                Ev::Crystals if spawn_ready && t < 12.0 => {
                    self.events[i].spawn = 1.7;
                    if self.blocks.len() < 6 {
                        let h = [16.0, 24.0, 32.0][gen_range(0, 3)];
                        let w = [16.0, 24.0][gen_range(0, 2)];
                        self.blocks.push(Block {
                            rect: Rect::new(b.x + 8.0, gen_range(16.0, b.y - h - 4.0), w, h),
                            vel: vec2(-scroll, 0.0),
                            press: None,
                        });
                    }
                }
                Ev::Prisms if spawn_ready && t < 10.0 => {
                    self.events[i].spawn = 2.3;
                    self.shards.push(Shard {
                        pos: vec2(b.x + 12.0, gen_range(20.0, b.y - 20.0)),
                        vel: vec2(-34.0, gen_range(-15.0, 15.0)),
                        level: 2,
                        hp: 8.0 + self.run.tier(),
                        ang: 0.0,
                        spin: gen_range(-2.0, 2.0),
                        hit: 0.0,
                        cd: gen_range(1.0, 2.0),
                    });
                }
                Ev::Resonance if spawn_ready && t < 10.0 => {
                    self.events[i].spawn = 5.0;
                    for k in 0..3 {
                        self.nodes.push(Node {
                            pos: vec2(b.x + 12.0 + k as f32 * 36.0, gen_range(24.0, b.y - 20.0)),
                            vel: vec2(-18.0, 0.0),
                            hp: 9.0 + self.run.tier(),
                            hit: 0.0,
                        });
                    }
                }
                Ev::Flare => {
                    if self.flare.is_none() && (t < 0.1 || (t > 6.0 && t < 6.1)) {
                        self.flare = Some(Flare {
                            t: 0.0,
                            x: b.x + 30.0,
                            sweeping: false,
                            done: false,
                        });
                        // escudos térmicos donde esconderse
                        self.blocks.retain(|bl| bl.rect.x < b.x);
                        for k in 0..3 {
                            if self.blocks.len() < 6 {
                                let x = b.x * (0.3 + 0.2 * k as f32) + gen_range(-10.0, 10.0);
                                let y = gen_range(18.0, b.y - 46.0);
                                self.blocks.push(Block {
                                    rect: Rect::new(x, y, 14.0, 36.0),
                                    vel: vec2(-6.0, 0.0),
                                    press: None,
                                });
                            }
                        }
                    }
                }
                Ev::Eruption if spawn_ready => {
                    self.events[i].spawn = 0.75;
                    self.globs.push(Glob {
                        pos: vec2(gen_range(b.x * 0.2, b.x * 0.95), b.y + 6.0),
                        vel: vec2(gen_range(-25.0, 15.0), -gen_range(120.0, 160.0)),
                        hp: 2.0,
                        warn: 0.7,
                    });
                }
                Ev::Ambush => {
                    if self.ambush_warn > 0.0 {
                        self.ambush_warn -= dt;
                        if self.ambush_warn <= 0.0 {
                            let f = [Formation::Snake, Formation::Vee, Formation::Swarm][gen_range(0, 3)];
                            self.spawn_formation(f, true);
                        }
                    }
                }
                Ev::GoldRain if gen_range(0.0, 1.0) < dt * 25.0 => {
                    self.parts.spark(
                        vec2(gen_range(0.0, b.x), -4.0),
                        vec2(-20.0, gen_range(40.0, 90.0)),
                        gen_range(1.5, 3.0),
                        0.0,
                        Ramp::Gold,
                        1,
                        true,
                    );
                }
                Ev::SolarWind if gen_range(0.0, 1.0) < dt * 40.0 => {
                    let p = vec2(gen_range(0.0, b.x), gen_range(0.0, b.y));
                    self.parts.spark(p, self.wind * 3.0, 0.5, 0.0, Ramp::Gold, 1, false);
                }
                _ => {
                    if let Some(next) = self.tick_extra(kind, t, spawn_ready, dt) {
                        self.events[i].spawn = next;
                    }
                }
            }
        }
        for i in ended.into_iter().rev() {
            let e = self.events.remove(i);
            self.end_event(e.kind);
        }
        self.gold = (self.gold - dt).max(0.0);

        // mineros
        for p in self.pairs.iter_mut() {
            p.t += dt;
            p.a += p.vel * dt;
            p.b += p.vel * dt;
            p.a.y += (p.t * 1.4).sin() * 10.0 * dt;
            p.b.y -= (p.t * 1.4).sin() * 10.0 * dt;
            for h in p.hit.iter_mut() {
                *h -= dt;
            }
        }
        self.pairs.retain(|p| p.a.x > -20.0 && (p.hp[0] > 0.0 || p.hp[1] > 0.0));
        // rayos
        let mut bolts = Vec::new();
        for s in self.strikes.iter_mut() {
            if s.warn > 0.0 {
                s.warn -= dt;
                if s.warn <= 0.0 {
                    bolts.push(s.x);
                }
            } else {
                s.life -= dt;
            }
        }
        self.strikes.retain(|s| s.life > 0.0);
        for x in bolts {
            self.flash_light(vec2(x, b.y * 0.5), vec3(0.7, 0.9, 1.0), 160.0, 2.6, 0.25);
            self.shake = self.shake.max(2.0);
            if (player.x - x).abs() < 5.0 {
                self.hurt_by(Blow::Bolt);
            }
            let ids: Vec<usize> = (0..self.foes.len())
                .filter(|&i| (self.foes[i].ship.pos.x - x).abs() < self.foes[i].ship.reach)
                .collect();
            for i in ids {
                let p = self.foes[i].ship.pos;
                self.trap_hit(i, p, 5.0, Vec2::Y, Trap::Bolt);
            }
        }
        // medusas
        let mut rings = Vec::new();
        for j in self.jellies.iter_mut() {
            j.t += dt;
            j.hit -= dt;
            j.beat -= dt;
            j.pos += j.vel * dt;
            j.pos.y += (j.t * 1.6).sin() * 12.0 * dt;
            if j.beat <= 0.0 {
                j.beat = 2.2;
                if j.pos.x < b.x - 6.0 {
                    rings.push((j.pos, j.t));
                }
            }
        }
        self.jellies.retain(|j| j.pos.x > -20.0 && j.hp > 0.0);
        let bs = self.bspeed();
        for (p, a0) in rings {
            for k in 0..8 {
                self.enemy_shot(
                    p,
                    Vec2::from_angle(a0 + k as f32 * TAU / 8.0) * 40.0 * bs,
                    ShotKind::Orb,
                );
            }
        }
        // esporas
        let mut pops = Vec::new();
        for s in self.spores.iter_mut() {
            s.t += dt;
            s.pos += s.vel * dt;
            if s.fuse < 0.0 && s.pos.distance(player) < 28.0 {
                s.fuse = 0.3;
            }
            if s.fuse > 0.0 {
                s.fuse -= dt;
                if s.fuse <= 0.0 {
                    s.hp = 0.0;
                    pops.push(s.pos);
                }
            }
        }
        self.spores.retain(|s| s.pos.x > -10.0 && s.hp > 0.0);
        for p in pops {
            self.spore_pop(p);
        }
        // prismas del enjambre
        let mut shard_shots = Vec::new();
        for s in self.shards.iter_mut() {
            s.ang += s.spin * dt;
            s.hit -= dt;
            let want = dir_or(player - s.pos, Vec2::NEG_X) * (20.0 + (2 - s.level) as f32 * 10.0);
            s.vel += (want + vec2(-scroll * 0.3, 0.0) - s.vel) * (1.0 - (-0.8 * dt).exp());
            s.pos += s.vel * dt;
            s.cd -= dt;
            if s.cd <= 0.0 && s.level >= 1 {
                s.cd = gen_range(2.0, 3.2);
                shard_shots.push((s.pos, dir_or(player - s.pos, Vec2::NEG_X)));
            }
        }
        self.shards.retain(|s| s.pos.x > -20.0 && s.hp > 0.0);
        for (p, d) in shard_shots {
            self.enemy_shot(p, d * 80.0 * bs, ShotKind::Needle);
        }
        // nodos de resonancia: haces entre vecinos cada 3 s
        for n in self.nodes.iter_mut() {
            n.pos += n.vel * dt;
            n.hit -= dt;
        }
        self.nodes.retain(|n| n.pos.x > -20.0 && n.hp > 0.0);
        self.res_t += dt;
        let phase = self.res_t % 3.0;
        if phase > 1.6 {
            let pts: Vec<Vec2> = self.nodes.iter().map(|n| n.pos).collect();
            let warning = phase < 2.5;
            for w in pts.windows(2) {
                if w[0].distance(w[1]) < 110.0 {
                    self.beams.push(Beam::now(
                        w[0],
                        w[1],
                        if warning { 1.0 } else { 2.0 },
                        Ramp::Cyan,
                        warning,
                    ));
                }
            }
        }
        // plasma de la erupción
        let mut blasts = Vec::new();
        for g in self.globs.iter_mut() {
            if g.warn > 0.0 {
                g.warn -= dt;
                continue;
            }
            g.vel.y += 110.0 * dt;
            g.pos += g.vel * dt;
            if g.vel.y > 0.0 && g.hp > 0.0 {
                g.hp = 0.0;
                blasts.push(g.pos);
            }
        }
        self.globs.retain(|g| g.hp > 0.0);
        for p in blasts {
            self.boom(p, 3.0, Ramp::Fire);
            for k in 0..7 {
                self.enemy_shot(
                    p,
                    Vec2::from_angle(k as f32 * TAU / 7.0 + 0.3) * 50.0 * bs,
                    ShotKind::Fire,
                );
            }
        }
        // bloques
        let time = self.x.press_t;
        for bl in self.blocks.iter_mut() {
            bl.rect.x += bl.vel.x * dt;
            bl.rect.y += bl.vel.y * dt;
            if let Some((top, phase, gap)) = bl.press {
                let e = press_ext(time + phase);
                if top {
                    bl.rect.h = ((gap - 13.0) * e).max(8.0).round();
                    bl.rect.y = 0.0;
                } else {
                    let h = ((b.y - gap - 13.0) * e).max(8.0).round();
                    bl.rect.h = h + 8.0;
                    bl.rect.y = (b.y - h).round();
                }
            }
        }
        self.blocks.retain(|bl| bl.rect.x + bl.rect.w > -20.0);
        // agujeros negros
        for h in self.holes.iter_mut() {
            h.pos += h.vel * dt;
            h.life -= dt;
        }
        self.holes.retain(|h| h.life > 0.0);
        // llamarada
        if let Some(mut f) = self.flare.take() {
            f.t += dt;
            if f.t > 3.0 && !f.sweeping {
                f.sweeping = true;
                self.shake = self.shake.max(4.0);
            }
            if f.sweeping {
                let prev = f.x;
                f.x -= (b.x + 90.0) / 1.6 * dt;
                self.heat = 1.0;
                // ¿pasó por encima de la nave? solo te salva un escudo entre tú y el sol
                if prev > player.x && f.x <= player.x {
                    let safe = self.blocks.iter().any(|bl| {
                        bl.rect.x > player.x - 2.0
                            && player.y > bl.rect.y - 1.0
                            && player.y < bl.rect.y + bl.rect.h + 1.0
                    });
                    if safe {
                        self.float_text(player + vec2(0.0, -12.0), "¡A SALVO!", Ramp::Gold);
                        self.add_score(500, player, false);
                    } else {
                        self.hurt_by(Blow::Fire);
                    }
                }
                // quema balas y enemigos a su paso
                let (x0, x1) = (f.x, prev);
                self.ebullets.retain(|e| !(e.pos.x > x0 && e.pos.x <= x1));
                let ids: Vec<usize> = (0..self.foes.len())
                    .filter(|&i| self.foes[i].ship.pos.x > x0 && self.foes[i].ship.pos.x <= x1)
                    .collect();
                for i in ids {
                    let p = self.foes[i].ship.pos;
                    // detrás de un escudo térmico se salvan, igual que tú
                    let safe = self
                        .blocks
                        .iter()
                        .any(|bl| bl.rect.x > p.x - 2.0 && p.y > bl.rect.y - 1.0 && p.y < bl.rect.y + bl.rect.h + 1.0);
                    if !safe {
                        self.trap_hit(i, p, 9.0, Vec2::NEG_X, Trap::Flare);
                    }
                }
                if f.x < -60.0 {
                    f.done = true;
                }
            }
            if !f.done {
                self.flare = Some(f);
            }
        }
    }

    fn spore_pop(&mut self, p: Vec2) {
        self.parts.burst(p, Ramp::Magenta, 14, 80.0, 0.4);
        let bs = self.bspeed();
        let a0 = gen_range(0.0, TAU);
        for k in 0..6 {
            self.enemy_shot(
                p,
                Vec2::from_angle(a0 + k as f32 * TAU / 6.0) * 55.0 * bs,
                ShotKind::Dot,
            );
        }
    }

    // ───────────────────────── colisiones ─────────────────────────

    pub fn collisions(&mut self) {
        // balas del jugador contra bloques (los cristales las hacen rebotar)
        let crystal = matches!(self.run.zone, Zone::Crystal | Zone::Nova);
        for bl in self.bullets.iter_mut() {
            for blk in &self.blocks {
                let r = blk.rect;
                if r.contains(bl.pos) {
                    if crystal {
                        let (cx, cy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
                        let (dx, dy) = ((bl.pos.x - cx) / r.w, (bl.pos.y - cy) / r.h);
                        if dx.abs() > dy.abs() {
                            bl.vel.x = -bl.vel.x;
                            bl.pos.x = if dx > 0.0 { r.x + r.w + 1.0 } else { r.x - 1.0 };
                        } else {
                            bl.vel.y = -bl.vel.y;
                            bl.pos.y = if dy > 0.0 { r.y + r.h + 1.0 } else { r.y - 1.0 };
                        }
                    } else {
                        bl.life = 0.0;
                    }
                }
            }
        }
        for e in self.ebullets.iter_mut() {
            for blk in &self.blocks {
                if blk.rect.contains(e.pos) {
                    if crystal {
                        e.vel = -e.vel;
                    } else {
                        e.life = 0.0;
                    }
                }
            }
        }

        // fuego cruzado: las balas de un bando dañan al otro
        if self.foes.iter().any(|f| f.team != 0) {
            let mut k = 0;
            while k < self.ebullets.len() {
                let (p, v, team) = (self.ebullets[k].pos, self.ebullets[k].vel, self.ebullets[k].team);
                let mut used = false;
                if team != 0 {
                    for fi in 0..self.foes.len() {
                        let f = &self.foes[fi];
                        if f.team != 0 && f.team != team && f.ship.pos.distance(p) < f.ship.reach + 3.0 {
                            used = self.foe_hit(fi, p, 1.6, v);
                            if used {
                                break;
                            }
                        }
                    }
                }
                if used {
                    self.ebullets.swap_remove(k);
                } else {
                    k += 1;
                }
            }
        }

        // balas del jugador contra todo lo que tiene vida
        let mut i = 0;
        while i < self.bullets.len() {
            let (p, dmg, vel) = {
                let bl = &self.bullets[i];
                (bl.pos, bl.dmg, bl.vel)
            };
            if self.bullets[i].life <= 0.0 || self.bullets[i].cool > 0.0 {
                i += 1;
                continue;
            }
            let (kind, age) = (self.bullets[i].kind, self.bullets[i].age);
            let r = if self.bullets[i].big { 5.0 } else { kind.radius(age) };
            self.tool = match self.bullets[i].tint {
                2..=9 => Tool::Power,
                _ if self.bullets[i].side => Tool::Drone,
                _ => Tool::Cannon,
            };
            let hit = self.hit_at(p, r, dmg, vel);
            self.tool = Tool::Cannon;
            if hit {
                self.snd(Sfx::Hit);
                if self.bullets[i].crit {
                    self.parts.burst(p, Ramp::Red, 7, 110.0, 0.25);
                }
                // ARCO: el impacto salta a otro enemigo
                if self.run.arc > 0 && !self.bullets[i].side {
                    let chance = 0.16 * self.run.arc as f32 + if self.run.tempest { 0.12 } else { 0.0 };
                    if gen_range(0.0, 1.0) < chance {
                        let n = if self.run.tempest { 3 } else { 1 };
                        self.zap_from(p, 78.0, n, dmg * 0.8);
                    }
                }
                if kind != Shot::Plain {
                    if self.shot_lands(i, p) {
                        self.bullets[i].life = 0.0;
                    }
                    i += 1;
                    continue;
                }
                let bl = &mut self.bullets[i];
                if bl.pierce > 0 {
                    bl.pierce -= 1;
                    bl.pos += dir_or(bl.vel, Vec2::X) * if bl.big { 11.0 } else { 6.0 };
                } else {
                    bl.life = 0.0;
                }
            }
            i += 1;
        }
        let mut mi = 0;
        while mi < self.missiles.len() {
            let (p, vel, small) = (self.missiles[mi].pos, self.missiles[mi].vel, self.missiles[mi].small);
            let own = self.missiles[mi].own;
            let base = if small { 1.4 } else { 3.0 };
            let dmg = if own > 0.0 { own } else { base * self.run.damage };
            self.tool = if own > 0.0 { Tool::Power } else { Tool::Missile };
            let hit = self.hit_at(p, 2.0, dmg, vel);
            self.tool = Tool::Cannon;
            if hit {
                self.parts.burst(p, Ramp::Fire, 10, 90.0, 0.3);
                self.flash_light(p, vec3(1.0, 0.6, 0.2), 40.0, 1.2, 0.2);
                self.snd(Sfx::Boom1);
                self.missiles.swap_remove(mi);
                if self.run.hive && !small {
                    for k in 0..3 {
                        self.missiles.push(Missile {
                            pos: p,
                            vel: Vec2::from_angle(k as f32 * TAU / 3.0 + 0.5) * 120.0,
                            life: 1.4,
                            small: true,
                            own: 0.0,
                        });
                    }
                }
            } else {
                mi += 1;
            }
        }
        self.bullets.retain(|bl| bl.life > 0.0);

        if !self.alive || self.mode != Mode::Play {
            return;
        }
        let p = self.player;
        // chispas y cápsulas: una nave grande las alcanza desde más lejos
        let wide = 2.0 * (hitbox() - 2.0).max(0.0);
        let mut got = 0u32;
        let mut big = 0u32;
        self.gems.retain(|g| {
            if g.pos.distance(p) < 7.0 + wide {
                got += 1;
                if g.big {
                    big += 1;
                }
                false
            } else {
                true
            }
        });
        if got > 0 {
            self.charge_pulse(0.004 * got as f32);
            self.add_score(10 * got as u64 + 40 * big as u64, p, false);
            let night = if self.run.modi == Modifier::Night { 2.0 } else { 1.0 };
            let gain = (got + 3 * big) as f32 * self.run.greed * night;
            // las fracciones se redondean al azar para que CODICIA siempre rinda
            self.run.sparks += gain.floor() as u32 + (gen_range(0.0, 1.0) < gain.fract()) as u32;
            self.snd(Sfx::Gem);
        }
        let mut collected = Vec::new();
        self.pickups.retain(|k| {
            if k.pos.distance(p) < 11.0 + wide {
                collected.push(k.current());
                false
            } else {
                true
            }
        });
        for k in collected {
            self.collect(k);
        }
        // tarjeta de una élite: se elige en el momento
        // (con un reto entre dos a la mitad, espera)
        let card = self.cards.iter().position(|c| c.pos.distance(p) < 12.0);
        if let Some(i) = card.filter(|_| !self.duo_busy()) {
            self.cards.remove(i);
            self.mid_pick = true;
            self.run.picks_left = 1;
            self.offer_upgrade();
            return;
        }

        // ESPEJO: el escudo del frente devuelve las balas
        if self.temp(Boost::Mirror) {
            let aim = self.aim;
            let mut back = Vec::new();
            let front = |e: &EBullet| {
                let d = rot(e.pos - p, -aim);
                d.length() < 15.0 && d.x > -3.0
            };
            let close = self.ebullets.iter().filter(|e| front(e) && self.was_coming(e)).count();
            self.saved_by(Guard::Caps, 0.34 * close.min(3) as f32);
            self.ebullets.retain(|e| {
                let gone = front(e);
                if gone {
                    back.push(e.pos);
                }
                !gone
            });
            if !back.is_empty() {
                self.snd(Sfx::Reflect);
                let targets = self.missile_targets();
                for q in back {
                    let t = targets
                        .iter()
                        .min_by(|a, b| a.distance_squared(q).total_cmp(&b.distance_squared(q)))
                        .copied()
                        .unwrap_or(q + Vec2::X);
                    let b = Bullet::new(q, dir_or(t - q, Vec2::X) * 280.0, 1.4, 2.0 * self.run.damage);
                    self.bullets.push(b);
                    self.parts.burst(q, Ramp::Cyan, 3, 60.0, 0.2);
                }
            }
        }

        // ÓRBITA: los escudos que giran deshacen las balas que tocan
        let orbs = self.orbitals();
        if !orbs.is_empty() {
            let close = self
                .ebullets
                .iter()
                .filter(|e| orbs.iter().any(|o| o.distance(e.pos) < 3.5 + e.kind.radius()) && self.was_coming(e))
                .count();
            self.saved_by(Guard::Orbit, 0.34 * close.min(3) as f32);
            let mut blocked = Vec::new();
            self.ebullets.retain_mut(|e| {
                let Some(o) = orbs.iter().find(|o| o.distance(e.pos) < 3.5 + e.kind.radius()) else {
                    return true;
                };
                if e.drill {
                    // a una perforante no la deshacen: la sacan de tu camino
                    let out = dir_or(e.pos - p, Vec2::Y);
                    if e.vel.dot(out) < 0.0 {
                        e.vel -= out * e.vel.dot(out) * 1.7;
                        e.pos = *o + dir_or(e.pos - *o, out) * (4.5 + e.kind.radius());
                        blocked.push(e.pos);
                    }
                    return true;
                }
                blocked.push(e.pos);
                false
            });
            for q in blocked {
                self.parts.burst(q, Ramp::Steel, 4, 50.0, 0.2);
            }
        }
        self.form_guard();
        // balas enemigas: roce y golpe
        let mut hurt: Option<Blow> = None;
        let (hit, brush) = (hitbox(), self.run.form.graze());
        let mut grazes = Vec::new();
        self.coraza.sharp = false;
        self.blame = 0;
        let mut blame = 0;
        let ghost = self.temp(Boost::Ghost);
        let ally = self.rift.war.ally;
        let ally = if self.rift.friendly(ally) { ally } else { 0 };
        let mut phased = false;
        for e in self.ebullets.iter_mut().filter(|e| ally == 0 || e.team != ally) {
            let d = e.pos.distance(p);
            phased |= ghost && d < hit + e.kind.radius() * 0.6;
            if !ghost && d < hit + e.kind.radius() * 0.6 {
                self.coraza.sharp |= e.drill;
                hurt = Some(match e.kind {
                    ShotKind::Fire | ShotKind::Ember(_) => Blow::Fire,
                    ShotKind::Rock => Blow::Rock,
                    _ => Blow::Shot,
                });
                blame = e.gene;
                e.life = 0.0;
            } else if !e.grazed && d < brush {
                e.grazed = true;
                grazes.push(e.pos);
                self.run.lin.credit(e.gene, 0, 1, 0.0);
            }
        }
        if phased {
            self.phased();
        }
        for g in grazes {
            self.graze(g);
            self.form_graze(g);
        }
        // haces activos
        for bm in &self.beams {
            if bm.active() && seg_dist(p, bm.a, bm.b) < hitbox() + bm.width * 0.5 {
                hurt = Some(Blow::Beam);
                blame = bm.gene;
                // una lanza dorada también atraviesa el escudo
                self.coraza.sharp |= bm.ramp == Ramp::Gold && bm.gene != 0;
            }
        }
        for pr in &self.pairs {
            if pr.laser_on() && seg_dist(p, pr.a, pr.b) < hitbox() + 1.0 {
                hurt = Some(Blow::Beam);
            }
        }
        // cuerpos
        // choque pieza por pieza: puedes pasar por los huecos de una nave
        let mut path = Vec::new();
        for f in &self.foes {
            let s = &f.ship;
            if f.role == Role::Colossus && self.nest.breach > 0.0 {
                // con la brecha abierta se puede volar hacia adentro
                continue;
            }
            if ally != 0 && f.team == ally {
                continue;
            }
            if s.solid() && !s.dead && s.pos.distance(p) < s.reach + 3.0 {
                path.clear();
                if s.root.hit_path(s.pos, s.ang, p, hitbox() - 1.0, &mut path) {
                    hurt = Some(if f.role == Role::Drone {
                        Blow::Swarm
                    } else {
                        Blow::Crash
                    });
                    blame = f.gene;
                }
            }
        }
        if let Some(k) = self.extra_touch(p) {
            hurt = Some(k);
        }
        for m in &self.meteors {
            if m.pos.distance(p) < m.radius() * 0.85 + hitbox() {
                hurt = Some(Blow::Rock);
            }
        }
        if let Some(boss) = self.boss.as_ref().filter(|_| !self.staging()) {
            let mut v = Vec::new();
            boss.bodies(&mut v);
            if v.iter().any(|(c, r)| c.distance(p) < *r + hitbox()) {
                hurt = Some(Blow::Crash);
            }
        }
        for j in &self.jellies {
            if j.pos.distance(p) < 6.0 + hitbox() {
                hurt = Some(Blow::Swarm);
            }
        }
        for s in &self.shards {
            if s.pos.distance(p) < SHARD_R[s.level as usize] * 0.8 + hitbox() {
                hurt = Some(Blow::Swarm);
            }
        }
        for n in &self.nodes {
            if n.pos.distance(p) < 5.0 + hitbox() {
                hurt = Some(Blow::Crash);
            }
        }
        for g in &self.globs {
            if g.warn <= 0.0 && g.pos.distance(p) < 3.0 + hitbox() {
                hurt = Some(Blow::Fire);
            }
        }
        if let Some(k) = hurt {
            self.blame = blame;
            self.hurt_by(k);
            self.blame = 0;
        }
    }

    /// ¿La bala en `p` le pegó a algo? Aplica el daño en el momento.
    pub fn hit_at(&mut self, p: Vec2, r: f32, dmg: f32, vel: Vec2) -> bool {
        let hit = self.strike_at(p, r, dmg, vel);
        // pegarle a un espejo no cuenta
        if hit && self.glass().is_none() {
            self.run.arms.deal(self.tool, dmg);
            if self.tool != Tool::Power {
                self.charge_by_damage(dmg);
            }
        }
        hit
    }

    fn strike_at(&mut self, p: Vec2, r: f32, dmg: f32, vel: Vec2) -> bool {
        let big = self.boss.is_some() || self.titan.is_some();
        let hit = self.strike(p, r, dmg, vel);
        if hit && big {
            self.tink(p);
        }
        hit
    }

    fn strike(&mut self, p: Vec2, r: f32, dmg: f32, vel: Vec2) -> bool {
        for fi in 0..self.foes.len() {
            let s = &self.foes[fi].ship;
            let team = self.foes[fi].team;
            if s.dead || s.pos.distance(p) > s.reach + 4.0 || self.rift.friendly(team) {
                continue;
            }
            if self.foe_hit(fi, p, dmg, vel) {
                if self.rift.is(World::War) {
                    self.war_hurt(team, dmg);
                }
                return true;
            }
        }
        if self.rift_hit(p, r, dmg, vel) || self.titan_hit(p, r, dmg) {
            return true;
        }
        let boss = if self.staging() || self.debut() {
            None
        } else {
            self.boss.take()
        };
        if let Some(mut boss) = boss {
            let mut out = std::mem::take(&mut self.boss_out);
            // por fuerte que vengas, la pelea alcanza a suceder. Tu definitiva pega completa solo
            // si es tuya y ya le tumbó la coraza: las demás, y los ecos, van con el mismo freno
            let (was, max) = boss.hp();
            let (heart, whole) = boss.vital();
            let free = self.tool == Tool::Power && self.burst < BURST && self.unbound();
            let k = if free { 1.0 } else { self.leak() };
            let mut into = dmg * k * self.fatigue();
            if self.reading() {
                // mientras el Corazón lee la pelea, lo último de su vida no se toca
                let room = (heart - crate::expediente::GATE * whole).max(0.0);
                if into > room {
                    into = room;
                    self.held_up();
                }
            }
            let hit = boss.hit(p, r, into, &mut out);
            // cuenta lo que perdió del total y, si es más, lo que perdió la parte que lo mata
            let took = (was - boss.hp().0).max(0.0) / max.max(1.0);
            let deep = (heart - boss.vital().0).max(0.0) / whole.max(1.0);
            if free {
                self.burst += took.max(deep);
            } else {
                self.pace -= took.max(deep * VITAL);
            }
            self.boss = Some(boss);
            self.apply_out(&mut out);
            self.boss_out = out;
            if hit {
                return true;
            }
        }
        for mi in 0..self.meteors.len() {
            if self.meteors[mi].pos.distance(p) < self.meteors[mi].radius() + r {
                // el empujón queda: una roca se le puede tirar encima a alguien
                let m = &mut self.meteors[mi];
                m.vel += dir_or(vel, Vec2::X) * 26.0 / (1.0 + 0.7 * m.level as f32);
                self.meteor_hit(mi, dmg, p);
                return true;
            }
        }
        if self.extra_hit(p, r, dmg) {
            return true;
        }
        for c in self.capsules.iter_mut() {
            if c.pos.distance(p) < 7.0 + r {
                c.hp -= dmg;
                c.hit = 0.05;
                if c.hp <= 0.0 {
                    let pos = c.pos;
                    self.boom(pos, 5.0, Ramp::Gold);
                    self.drop_cycle(pos);
                    if self.wounded() {
                        self.drop_pickup(pos, Boost::Repair);
                    }
                    self.spawn_gems(pos, 8);
                }
                return true;
            }
        }
        for k in 0..self.pairs.len() {
            for side in 0..2 {
                let pr = &mut self.pairs[k];
                let q = if side == 0 { pr.a } else { pr.b };
                if pr.hp[side] > 0.0 && q.distance(p) < 5.0 + r {
                    pr.hp[side] -= dmg;
                    pr.hit[side] = 0.08;
                    if pr.hp[side] <= 0.0 {
                        self.boom(q, 4.0, Ramp::Red);
                        self.spawn_gems(q, 3);
                        self.add_score(150, q, true);
                    }
                    return true;
                }
            }
        }
        for j in self.jellies.iter_mut() {
            if j.pos.distance(p) < 7.0 + r {
                j.hp -= dmg;
                j.hit = 0.05;
                if j.hp <= 0.0 {
                    let q = j.pos;
                    self.boom(q, 4.0, Ramp::Magenta);
                    self.spawn_gems(q, 3);
                    self.add_score(150, q, true);
                }
                return true;
            }
        }
        for s in self.spores.iter_mut() {
            if s.hp > 0.0 && s.pos.distance(p) < 4.0 + r {
                s.hp = 0.0;
                let q = s.pos;
                self.spore_pop(q);
                self.add_score(40, q, false);
                return true;
            }
        }
        for si in 0..self.shards.len() {
            let s = &mut self.shards[si];
            if s.pos.distance(p) < SHARD_R[s.level as usize] + r {
                s.hp -= dmg;
                s.hit = 0.05;
                if s.hp <= 0.0 {
                    let dead = self.shards.swap_remove(si);
                    self.boom(dead.pos, 3.0 + dead.level as f32 * 2.0, Ramp::Cyan);
                    self.spawn_gems(dead.pos, 2);
                    self.add_score(100 * (dead.level as u64 + 1), dead.pos, true);
                    if dead.level > 0 {
                        let perp = rot(dir_or(dead.vel, Vec2::X), FRAC_PI_2);
                        for sgn in [-1.0f32, 1.0] {
                            self.shards.push(Shard {
                                pos: dead.pos + perp * sgn * 4.0,
                                vel: perp * sgn * 60.0,
                                level: dead.level - 1,
                                hp: 3.0 + dead.level as f32 * 2.0,
                                ang: dead.ang,
                                spin: -dead.spin * 1.5,
                                hit: 0.0,
                                cd: gen_range(1.5, 2.5),
                            });
                        }
                    }
                }
                return true;
            }
        }
        for n in self.nodes.iter_mut() {
            if n.pos.distance(p) < 6.0 + r {
                n.hp -= dmg;
                n.hit = 0.05;
                if n.hp <= 0.0 {
                    let q = n.pos;
                    self.boom(q, 4.0, Ramp::Cyan);
                    self.spawn_gems(q, 3);
                    self.add_score(200, q, true);
                }
                return true;
            }
        }
        for g in self.globs.iter_mut() {
            if g.warn <= 0.0 && g.hp > 0.0 && g.pos.distance(p) < 4.0 + r {
                g.hp -= dmg;
                if g.hp <= 0.0 {
                    let q = g.pos;
                    self.boom(q, 3.0, Ramp::Fire);
                    self.add_score(60, q, false);
                }
                return true;
            }
        }
        false
    }

    pub fn meteor_hit(&mut self, mi: usize, dmg: f32, p: Vec2) {
        let m = &mut self.meteors[mi];
        m.hp -= dmg;
        m.hit = 0.05;
        self.parts.burst(p, Ramp::Steel, 3, 60.0, 0.25);
        if m.hp > 0.0 {
            return;
        }
        let dead = self.meteors.swap_remove(mi);
        let mut pieces = Vec::new();
        dead.shatter(&mut pieces);
        self.meteors.extend(pieces);
        self.snd(if dead.level >= 2 { Sfx::Boom2 } else { Sfx::Boom1 });
        self.parts.burst(
            dead.pos,
            Ramp::Fire,
            8 + dead.level as usize * 8,
            60.0 + dead.level as f32 * 20.0,
            0.5,
        );
        self.spawn_gems(dead.pos, 1 + dead.level as u32);
        self.add_score(20 * (dead.level as u64 + 1), dead.pos, dead.level >= 2);
        if dead.level >= 3 {
            self.boom(dead.pos, 8.0 + dead.level as f32 * 2.0, Ramp::Fire);
            self.drop_pickup(dead.pos, Boost::random());
            if dead.level == 4 && self.wounded() {
                self.drop_pickup(dead.pos, Boost::Repair);
            }
        }
    }

    /// Recoger una ventaja temporal. Tomar otra igual alarga el tiempo.
    pub fn collect(&mut self, b: Boost) {
        if self.barred(if b == Boost::Repair { Guard::Mend } else { Guard::Caps }) {
            // bajo candado: solo paga
            self.add_score(200, self.player + vec2(0.0, -12.0), true);
            return;
        }
        self.run.tally.caps += 1;
        let at = self.player + vec2(0.0, -12.0);
        self.parts.ring(self.player, b.ramp(), 28, 90.0, 0.4);
        self.flash_light(self.player, ramp_rgb(b.ramp()), 80.0, 1.6, 0.3);
        let Some(i) = b.slot() else {
            // reparación: es instantánea
            self.snd(Sfx::Repair);
            self.run.tally.heals += 1;
            if self.hull < self.hull_max {
                self.hull += 1;
                self.saved_by(Guard::Mend, 1.0);
                self.float_text(at, "+1 CASCO", b.ramp());
            } else {
                self.add_score(500, at, true);
            }
            return;
        };
        let t = b.time() * self.run.clock;
        self.boosts[i] = (self.boosts[i] + t).min(t * 1.7);
        self.boost_max[i] = self.boosts[i];
        self.snd(Sfx::Power);
        self.float_text(at, b.name(), b.ramp());
        self.tip = Some((b.name().to_string(), b.effect().to_string(), 2.6));
    }

    /// Las piezas médicas sueltan una onda que repara y repone piezas de las naves cercanas.
    fn heal_wave(&mut self, p: Vec2) {
        const R: f32 = 66.0;
        self.ring_fx(p, 130.0, R / 130.0, Ramp::Lime);
        let mut any = false;
        for f in self.foes.iter_mut().filter(|f| !f.ship.dead) {
            let s = &mut f.ship;
            if s.pos.distance(p) > R + s.reach {
                continue;
            }
            any |= s.root.mend(s.pos, s.ang, p, R, 1.5) > 0;
            any |= s.regrow();
        }
        if any {
            self.snd(Sfx::Heal);
        }
    }

    /// Cuánto entra de un golpe: completo mientras no te adelantes, y cada vez menos si te adelantas.
    fn leak(&self) -> f32 {
        if self.pace > 0.0 {
            1.0
        } else {
            LEAK / (1.0 - 10.0 * self.pace)
        }
    }

    /// Segundos que aguanta un jefe entero aunque le pegues con todo.
    fn boss_pace(&self) -> f32 {
        if self.half().is_some() {
            return crate::mitad::LEAST;
        }
        let secs = if matches!(self.run.boss.kind, BossKind::Last(_)) {
            // el de siempre, antes de levantarse entero
            9.0
        } else if self.run.boss.kind == BossKind::Maw {
            MAW_PACE
        } else {
            BOSS_PACE
        };
        // con el otro ayudando, cae más rápido; y si el Corazón va atrasado en leerte, lo sostiene
        secs * self.read_hold() * if self.mate_helps() { 0.55 } else { 1.0 }
    }

    /// Un jefe no puede durar para siempre: pasado un minuto, cada vez aguanta menos.
    /// Y su coraza cuenta para todo.
    pub fn fatigue(&self) -> f32 {
        if self.stage == Stage::Boss {
            // con los titanes la pelea es más larga
            let from = if self.titan.is_some() { 85.0 } else { 50.0 };
            (1.0 + ((self.stage_t - from) / 22.0).max(0.0)) * self.dread()
        } else {
            1.0
        }
    }

    pub fn foe_hit(&mut self, fi: usize, p: Vec2, dmg: f32, vel: Vec2) -> bool {
        if self.foes[fi].role == Role::Forged && self.debut() {
            // todavía se está presentando
            return false;
        }
        let dmg = match self.foes[fi].role {
            Role::Forged | Role::Final => dmg * self.fatigue(),
            _ => dmg,
        };
        let mut dets = Vec::new();
        let mut split = Vec::new();
        let (mut killed, mut absorbed, mut chipped, mut broke) = (false, false, false, None);
        if self.foes[fi].lock.shut() {
            // con candado, la llave anda en el mundo del otro; blindada, solo la baja el cañón
            let s = &self.foes[fi].ship;
            if s.dead || !s.solid() || !s.root.hit_path(s.pos, s.ang, p, 2.0, &mut Vec::new()) {
                return false;
            }
            self.clang(fi, p);
            return true;
        }
        let giant = self.foes[fi].role == Role::Colossus;
        let forged = self.foes[fi].role == Role::Forged;
        let thief = self.foes[fi].role == Role::Thief;
        let mut breach = false;
        let mut strain = 0.0;
        let locked = match self.foes[fi].role {
            Role::Forged => !self.forge.open,
            Role::Final => self.heart().is_some_and(|h| h.guard_shut()),
            _ => false,
        };
        // las trampas y tu definitiva entran igual; lo demás, solo con el núcleo abierto
        let shut = self.foes[fi].shut() && self.traps.now.is_none() && self.tool != Tool::Power;
        let mut sealed = false;
        {
            let s = &mut self.foes[fi].ship;
            if s.dead || !s.solid() {
                return false;
            }
            let mut path = Vec::new();
            if !s.root.hit_path(s.pos, s.ang, p, 2.0, &mut path) {
                return false;
            }
            let mut dmg = dmg;
            if path.is_empty() && (shut || locked) && !s.shielded() {
                // núcleo cerrado: el golpe se lo come el brazo que lo tapa por ese lado
                sealed = true;
                strain = dmg;
                dmg *= 0.6;
                match s.root.cover(s.pos, s.ang, p) {
                    Some(i) => path.push(i),
                    None => dmg = 0.0,
                }
            }
            let ramp = s.theme.ramp;
            if s.shielded() && s.root.at_mut(&path).part != Part::Shield {
                s.shield_flash = 0.25;
                absorbed = true;
            } else {
                // (al ladrón no se le empuja: tus propias balas lo ayudarían a escapar)
                if s.boss.is_none() && !thief {
                    s.pos += dir_or(vel, Vec2::X) * 1.5 / (1.0 + s.stats.mass * 0.01);
                }
                if path.is_empty() && forged && !locked {
                    // el núcleo de un jefe forjado tampoco se funde de una sola ráfaga
                    let took = dmg / s.root.max_hp.max(1.0);
                    if self.tool == Tool::Power && self.burst < BURST {
                        self.burst += took * 1.5;
                    } else {
                        let k = if self.pace > 0.0 {
                            1.0
                        } else {
                            LEAK / (1.0 - 10.0 * self.pace)
                        };
                        dmg *= k;
                        self.pace -= took * k * (CORE_PACE / BOSS_PACE);
                    }
                }
                if forged && !path.is_empty() {
                    // ni sus piezas se caen todas de un tirón
                    let took = dmg.min(s.root.at_mut(&path).hp.max(0.0)) / self.forge.bulk.max(1.0);
                    if self.tool == Tool::Power && self.burst < BURST {
                        self.burst += took;
                    } else {
                        let k = if self.forge.give > 0.0 { 1.0 } else { 0.3 };
                        dmg *= k;
                        strain *= k;
                        self.forge.give -= took * k;
                    }
                }
                let m = s.root.at_mut(&path);
                m.hp -= dmg;
                m.hit = 0.05;
                if m.hp > 0.0 {
                    chipped = true;
                } else if path.is_empty() && locked {
                    // cerrado y sin nada que lo tape: aguanta hasta que se abra
                    s.root.hp = s.root.hp.max(1.0);
                } else if path.is_empty() && giant {
                    // el núcleo de un coloso no estalla: se abre
                    s.root.hp = 0.1;
                    breach = true;
                } else if path.is_empty() && s.docking {
                    // mientras se ensambla, el núcleo no recibe daño: solo sus piezas
                    s.root.hp = s.root.hp.max(1.0);
                    s.shield_flash = 0.12;
                } else if path.is_empty() {
                    if s.class == Class::Hydra && s.stats.count >= 4 {
                        split = s.root.fission(s.pos, s.ang);
                    }
                    if split.is_empty() {
                        s.root.detonations(s.pos, s.ang, 0.0, ramp, &mut dets);
                    } else {
                        // solo estalla el núcleo: las ramas siguen vivas como naves nuevas
                        dets.push(Detonation {
                            pos: s.pos,
                            delay: 0.0,
                            part: Part::Core,
                            r: s.root.r,
                            ramp,
                        });
                    }
                    s.dead = true;
                    killed = true;
                } else {
                    let (wp, wr) = s.root.world_of(s.pos, s.ang, &path);
                    broke = Some(wp);
                    let branch = s.root.detach(&path);
                    branch.detonations(wp, wr, 0.0, ramp, &mut dets);
                    s.refresh();
                }
            }
        }
        if breach {
            self.open_breach();
        }
        // golpear el núcleo cerrado también lo va aflojando
        if locked {
            self.forge.strain += strain;
        }
        if absorbed {
            self.parts.burst(p, Ramp::Cyan, 5, 70.0, 0.3);
        }
        if sealed {
            self.clang(fi, p);
        } else if chipped {
            let ramp = self.foes[fi].ship.theme.ramp;
            self.parts.burst(p, ramp, 4, 90.0, 0.3);
        }
        self.pending.extend(dets);
        if let Some(q) = broke {
            if self.foes[fi].has(Affix::Volatile) {
                self.shot_ring(q, 6, 58.0, ShotKind::Fire);
            }
        }
        if !split.is_empty() {
            let (theme, c) = (self.foes[fi].ship.theme, self.foes[fi].ship.pos);
            for (root, pos, ang) in split {
                let mut s = Ship::new(root, Class::Hydra, theme, pos);
                s.spawn = 0.0;
                s.ang = ang;
                s.vel = dir_or(pos - c, Vec2::X) * 120.0;
                self.foes.push(Foe::new(s, Path::Chase, Role::Grunt));
            }
            self.snd(Sfx::Split);
        }
        let now = self.run.time;
        let f = &mut self.foes[fi];
        if f.first < 0.0 {
            f.first = now;
        }
        if DEBUG && killed && f.ship.max_count >= 3 && matches!(f.role, Role::Grunt | Role::Elite) {
            let k = ((now - f.first).min(f.t), f.ship.max_count as u32, f.ship.stats.count);
            self.run.tally.kills.push(k);
            if k.0 > 16.0 {
                let e = f.elite.as_ref().map(|e| e.affixes.clone());
                println!(
                    "dura {:.0}s {:?} {}/{} vuelo={:.0} elite={e:?} leccion={:?}",
                    k.0, f.ship.class, k.2, k.1, f.t, f.study.lesson
                );
            }
        }
        if killed {
            if self.foes[fi].ship.pos.distance(self.player) < crate::balanza::NEAR {
                self.test_step(crate::balanza::Test::Near);
            }
            if self.foes[fi].study.page.take().is_some() {
                self.blinded(self.foes[fi].ship.pos);
            }
            self.foe_killed(fi);
        }
        true
    }

    pub fn foe_killed(&mut self, fi: usize) {
        let f = &self.foes[fi];
        let (pos, count, role) = (f.ship.pos, f.ship.max_count, f.role);
        let team = f.team;
        self.run.ships += 1;
        let (gene, hot) = (f.gene, f.hot);
        if hot > 0 {
            self.leak_down(pos, hot);
        }
        self.charge_ult(0.0025 + 0.0012 * (count as f32).sqrt());
        self.war_kill(team);
        if self.foes[fi].bounty {
            self.bounty_down(pos);
        }
        self.run.lin.fell(gene);
        if let Some(k) = self.traps.now {
            self.trapped(k, pos, count, gene);
        }
        match role {
            Role::Nemesis => {
                let name = self.run.nemesis.name.clone();
                self.run.nemesis.down = true;
                self.log(Mark::Elite);
                self.events.retain(|e| e.kind != Ev::Nemesis);
                self.banner("NÉMESIS DERRIBADO", format!("{name} NO VOLVERÁ"), Ramp::Lime);
                self.boom(pos, 12.0, Ramp::Lime);
                self.add_score(6000, pos, true);
                self.drop_pickup(pos, Boost::Repair);
                self.drop_cycle(pos);
                self.drop_card(pos);
                self.spawn_gems(pos, 25);
                self.slowmo = self.slowmo.max(0.6);
            }
            Role::Forged => self.forged_falls(pos),
            Role::Final => {
                self.body_falls(pos);
            }
            Role::Colossus => {
                self.log(Mark::Colossus);
                self.events.retain(|e| e.kind != Ev::Colossus);
                self.banner("COLOSO DERRIBADO", "DESDE ADENTRO", Ramp::Fire);
                self.boom(pos, 18.0, Ramp::Fire);
                self.flash = self.flash.max(0.7);
                self.slowmo = self.slowmo.max(1.1);
                self.shake = self.shake.max(12.0);
                self.push_wave(pos, 4.0, 420.0);
                self.add_score(9000 * (self.run.lap as u64 + 1), pos, true);
                self.spawn_gems(pos, 60);
            }
            Role::Thief => self.thief_falls(pos),
            Role::Smuggler => {
                self.banner("BOTÍN RECUPERADO", "EL CONTRABANDISTA CAYÓ", Ramp::Gold);
                self.drop_cycle(pos);
                self.drop_cycle(pos + vec2(0.0, 24.0));
                if self.wounded() {
                    self.drop_pickup(pos, Boost::Repair);
                }
                self.spawn_gems(pos, 30);
                self.add_score(2500, pos, true);
            }
            Role::Elite => {
                let name = self.foes[fi].elite.as_ref().map(|e| e.name.clone()).unwrap_or_default();
                self.run.elites += 1;
                self.log(Mark::Elite);
                self.events.retain(|e| e.kind != Ev::Elite);
                self.banner("ÉLITE DERRIBADA", format!("{name} SOLTÓ UNA TARJETA"), Ramp::Gold);
                self.boom(pos, 11.0, Ramp::Red);
                self.add_score(3000, pos, true);
                self.drop_card(pos);
                self.spawn_gems(pos, 22);
                self.slowmo = self.slowmo.max(0.45);
            }
            _ => {
                self.last_word(pos, count, team, self.foes[fi].drill);
                if count >= 7 {
                    self.hitstop = self.hitstop.max(0.045);
                }
                let gold = if self.gold > 0.0 { 3.0 } else { 1.0 };
                let loot = if self.run.modi == Modifier::Loot { 2.0 } else { 1.0 };
                let drone = if role == Role::Drone { 0.25 } else { 1.0 };
                // sin cápsulas por un rato, la próxima se vuelve cada vez más probable
                let pity = 1.0 + (self.pity / 9.0).powi(2);
                let chance = (0.022 + 0.008 * count as f32) * gold * loot * drone * pity * self.run.drought;
                if gen_range(0.0, 1.0) < chance.min(0.7) {
                    self.drop_pickup(pos, Boost::random());
                }
            }
        }
    }

    fn process_pending(&mut self, dt: f32) {
        if self.pending.is_empty() {
            return;
        }
        for d in self.pending.iter_mut() {
            d.delay -= dt;
        }
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|d| d.delay <= 0.0);
        self.pending = later;
        for d in now {
            self.explode(d);
        }
    }

    /// Una pieza estalla: chispas, luz, puntos, chispas de premio y (con metralla) balas.
    fn explode(&mut self, d: Detonation) {
        self.throw_debris(&d);
        let n = (12.0 + d.r * 6.0) as usize;
        self.parts.burst(d.pos, d.ramp, n, 80.0 + d.r * 14.0, 0.7);
        let rgb = ramp_rgb(d.ramp);
        if d.part == Part::Core {
            self.parts.burst(d.pos, Ramp::Steel, 20, 120.0, 0.4);
            self.ring_fx(d.pos, 90.0 + d.r * 12.0, 0.4, d.ramp);
            self.push_wave(d.pos, 0.35 + d.r * 0.05, 230.0);
            self.flash_light(d.pos, rgb, 70.0 + d.r * 8.0, 2.0, 0.4);
            self.shake = self.shake.max(1.5 + d.r * 0.2);
        } else {
            self.flash_light(d.pos, rgb, 40.0, 1.2, 0.2);
        }
        self.snd(if d.part == Part::Core && d.r > 5.0 {
            Sfx::Boom2
        } else {
            Sfx::Boom1
        });
        if d.part == Part::Cargo && self.mode == Mode::Play {
            self.boom(d.pos, 5.0, Ramp::Gold);
            if gen_range(0, 2) == 0 {
                self.drop_pickup(d.pos, Boost::random());
            } else {
                self.spawn_gems(d.pos, 9);
            }
        }
        if self.mode == Mode::Play {
            self.run.modules += 1;
            let v = d.part.value();
            self.add_score(v, d.pos, v >= 45);
            let more = (gen_range(0.0, 1.0) < 0.12 * self.run.alert) as u32;
            self.spawn_gems(d.pos, more + if d.part == Part::Core { 3 } else { 1 });
            self.charge_pulse(0.003);
            self.form_meal(d.pos);
            if self.run.shrapnel {
                let a0 = gen_range(0.0, TAU);
                for k in 0..4 {
                    let dir = Vec2::from_angle(a0 + k as f32 * FRAC_PI_2);
                    self.bullets.push(Bullet::new(d.pos, dir * 260.0, 0.4, self.run.damage));
                }
            }
        }
    }

    /// El anillo del Pulso pasa entre los radios `r0` y `r1`.
    fn pulse_band(&mut self, c: Vec2, r0: f32, r1: f32) {
        let in_band = |p: Vec2, pad: f32| {
            let d = p.distance(c);
            d >= r0 - pad && d < r1 + pad
        };
        let mut cancelled = Vec::new();
        self.ebullets.retain(|e| {
            if e.pos.distance(c) < r1 {
                cancelled.push(e.pos);
                false
            } else {
                true
            }
        });
        for p in cancelled {
            self.parts.spark(p, Vec2::ZERO, 0.3, 0.0, Ramp::Cyan, 1, true);
            if self.gems.len() < 260 {
                self.gems.push(Gem {
                    pos: p,
                    vel: Vec2::ZERO,
                    life: 6.0,
                    big: false,
                });
            }
        }
        self.beams.retain(|b| b.warn > 0.0 || b.a.distance(c) > r1);
        // naves: las chicas mueren, a las grandes les arranca las puntas
        let ids: Vec<usize> = (0..self.foes.len())
            .filter(|&i| !self.rift.friendly(self.foes[i].team) && !self.foes[i].lock.shut())
            .filter(|&i| in_band(self.foes[i].ship.pos, self.foes[i].ship.reach))
            .collect();
        for i in ids {
            let tough = matches!(
                self.foes[i].role,
                Role::Final | Role::Elite | Role::Nemesis | Role::Colossus | Role::Forged
            );
            let small = self.foes[i].ship.stats.count <= 4 && !tough;
            let mut leaves = Vec::new();
            {
                let s = &mut self.foes[i].ship;
                if s.dead {
                    continue;
                }
                if small {
                    let mut dets = Vec::new();
                    s.root.detonations(s.pos, s.ang, 0.0, s.theme.ramp, &mut dets);
                    s.dead = true;
                    self.pending.extend(dets);
                } else {
                    s.root.strip_leaves(s.pos, s.ang, &mut leaves);
                    s.root.hp -= if tough { 6.0 } else { 0.0 };
                    s.root.hp = s.root.hp.max(0.5);
                    s.refresh();
                }
            }
            if small {
                self.foe_killed(i);
            }
            let ramp = self.foes[i].ship.theme.ramp;
            for (p, r, part) in leaves {
                self.pending.push(Detonation {
                    pos: p,
                    delay: 0.0,
                    part,
                    r,
                    ramp,
                });
            }
        }
        // jefe: daño en cada blanco que toca el anillo
        let boss = if self.staging() || self.debut() {
            None
        } else {
            self.boss.take()
        };
        if let Some(mut boss) = boss {
            let mut t = Vec::new();
            boss.targets(&mut t);
            let mut out = std::mem::take(&mut self.boss_out);
            for p in t.into_iter().filter(|p| in_band(*p, 4.0)) {
                boss.hit(p, 6.0, 10.0, &mut out);
            }
            self.boss = Some(boss);
            self.apply_out(&mut out);
            self.boss_out = out;
        }
        let ms: Vec<usize> = (0..self.meteors.len())
            .filter(|&i| in_band(self.meteors[i].pos, 6.0))
            .collect();
        for i in ms.into_iter().rev() {
            let m = self.meteors.swap_remove(i);
            if m.level <= 2 {
                let mut dust = Vec::new();
                m.pulverize(&mut dust);
                for (p, lvl) in dust {
                    self.parts.burst(p, Ramp::Fire, 4 + lvl as usize * 4, 60.0, 0.4);
                }
                self.spawn_gems(m.pos, 2);
            } else {
                let mut pieces = Vec::new();
                m.shatter(&mut pieces);
                self.meteors.extend(pieces);
            }
        }
        for j in self.jellies.iter_mut().filter(|j| in_band(j.pos, 6.0)) {
            j.hp -= 10.0;
        }
        for s in self.shards.iter_mut().filter(|s| in_band(s.pos, 6.0)) {
            s.hp = 0.0;
        }
        for n in self.nodes.iter_mut().filter(|n| in_band(n.pos, 6.0)) {
            n.hp -= 10.0;
        }
        for s in self.spores.iter_mut().filter(|s| in_band(s.pos, 6.0)) {
            s.hp = 0.0;
        }
        for p in self.pairs.iter_mut() {
            for k in 0..2 {
                let q = if k == 0 { p.a } else { p.b };
                if in_band(q, 6.0) {
                    p.hp[k] = 0.0;
                }
            }
        }
        self.extra_pulse(c, r0, r1);
    }

    fn update_fx(&mut self, dt: f32, real_dt: f32) {
        let b = self.bounds;
        let wells = self.wells();
        let boxes: Vec<Rect> = self.blocks.iter().map(|bl| bl.rect).collect();
        self.parts.update(dt, b, &wells, &boxes);
        for w in self.waves.iter_mut() {
            w.r += w.speed * dt;
            w.strength *= (1.0 - dt * 1.6).max(0.0);
        }
        self.waves.retain(|w| w.r < 700.0 && w.strength > 0.03);
        for r in self.rings.iter_mut() {
            r.r += r.speed * dt;
            r.life -= dt;
        }
        self.rings.retain(|r| r.life > 0.0);
        for f in self.flashes.iter_mut() {
            f.life -= dt;
        }
        self.flashes.retain(|f| f.life > 0.0);
        for t in self.texts.iter_mut() {
            t.life -= real_dt * 0.8;
            t.pos.y -= 14.0 * real_dt;
        }
        self.texts.retain(|t| t.life > 0.0);
        for bn in self.banners.iter_mut() {
            bn.life -= real_dt;
        }
        self.banners.retain(|bn| bn.life > 0.0);
    }

    // ───────────────────────── atajos de prueba ─────────────────────────

    /// Solo con PULSO_DEBUG: saltar directo al jefe.
    pub fn debug_skip(&mut self) {
        if self.mode == Mode::Play && self.stage == Stage::Waves {
            self.schedule.clear();
            self.stage_t = 999.0;
            self.foes.retain(|f| !matches!(f.role, Role::Nemesis | Role::Elite));
            self.x = Extra::default();
        }
    }

    /// Solo con PULSO_DEBUG: derrotar al jefe al instante.
    pub fn debug_kill_boss(&mut self) {
        if self.mode == Mode::Play && self.rift.on() {
            self.debug_rift_end();
            return;
        }
        if self.titan.as_mut().is_some_and(|t| t.debug_end()) {
            return;
        }
        if self.last_boss().is_some() {
            // cae el de siempre
            self.boss = None;
            return;
        }
        if self.mode == Mode::Play && self.stage == Stage::Boss {
            // en el Corazón, primero cae el cuerpo y después el eco
            if let Some(i) = self
                .foes
                .iter()
                .position(|f| matches!(f.role, Role::Final | Role::Forged))
            {
                self.foes[i].ship.dead = true;
                self.foe_killed(i);
            } else {
                self.boss_defeated();
            }
        }
    }

    /// Solo en las compilaciones de prueba: deja constancia de cuándo pasó algo.
    pub fn note(&self, what: &str) {
        if DEBUG {
            let who = self.duo.as_ref().map_or(format!("real={:.0} ", self.clock), |d| {
                let who = crate::juntos::pilot_name(d.wire.name).to_lowercase();
                format!("[{who}] real={:.0} ", d.wire.now)
            });
            println!(
                "NOTA {who}t={:.0} vuelta={} casco={}/{} fuerza={:.1} aguante={:.1} limpio={:.0} {what}",
                self.run.time,
                self.run.lap,
                self.hull,
                self.hull_max,
                self.run.power(),
                self.run.toughness(),
                self.run.clean,
            );
        }
    }

    /// Solo con PULSO_DEBUG: la primera vez da el Fénix; la segunda, lo gasta.
    pub fn debug_phoenix(&mut self) {
        if self.run.phoenix {
            self.rise_up();
        } else {
            self.run.phoenix = true;
        }
    }

    /// Solo con PULSO_DEBUG: el siguiente truco del Corazón o de tu reverso.
    pub fn debug_heart(&mut self, i: usize, power: bool) {
        if let Some(crate::titanes::Titan::Heart(h)) = self.titan.as_deref_mut() {
            h.debug_next(i, power);
        }
    }

    /// Solo con PULSO_DEBUG: perder la nave.
    pub fn debug_die(&mut self) {
        if self.rift.phase == crate::grieta::Phase::In {
            if self.rift.cover == 1 {
                self.rift.cover = 2;
                self.hull = 1;
                self.invuln = 3.4;
            } else {
                self.fall_between();
            }
        } else if self.mode == Mode::Play && self.alive {
            self.hull = 0;
            if self.duo_fall() {
                return;
            }
            self.alive = false;
            self.over_t = 0.0;
            self.slowmo = 1.2;
            self.fx.slam();
            self.banner("NAVE DESTRUIDA", "", Ramp::Red);
        }
    }

    /// Solo con PULSO_DEBUG: como si llegaras a ese escenario con un mazo normal.
    pub fn debug_drill(&mut self, z: Zone) {
        self.start();
        self.run.cleared = 3;
        self.run.visited = vec![Zone::Rust, Zone::Coral, Zone::Station];
        for _ in 0..5 {
            if let Some(u) = offer(&self.run.taken, 1, 0.3).first().copied() {
                self.apply_upgrade(u);
            }
        }
        self.enter_zone(Route {
            zone: z,
            modi: Modifier::Loot,
            boss: plan(z, 3, std::env::var("PULSO_MARTILLO").is_ok(), self.run.lap),
        });
    }

    /// Solo con PULSO_DEBUG: como se llega al Corazón jugando normal (medido en partidas enteras): unas
    /// treinta tarjetas y los poderes de cuatro jefes.
    pub fn debug_usual(&mut self, lap: u32) {
        self.start();
        self.run.lap = lap;
        self.run.cleared = 8 + 6 * lap;
        self.run.visited = vec![
            Zone::Rust,
            Zone::Station,
            Zone::Crystal,
            Zone::Corona,
            Zone::Sea,
            Zone::City,
            Zone::Eden,
            Zone::Nova,
        ];
        let many = std::env::var("PULSO_TARJETAS").ok().and_then(|n| n.parse().ok());
        for _ in 0..many.unwrap_or(30) + 9 * lap {
            if let Some(u) = offer(&self.run.taken, 3, 0.3).first().copied() {
                self.apply_upgrade(u);
            }
        }
        use crate::definitivas::Ult;
        for (u, n) in [(Ult::Army, 2), (Ult::Hydra, 1), (Ult::Nova, 1), (Ult::Glare, 1)] {
            self.run.keep_power(u, n);
        }
        self.run.ult_charge = 0.5;
        self.hull = self.hull_max;
        self.mode = Mode::Play;
        self.enter_zone(Route {
            zone: Zone::Heart,
            modi: Modifier::Fury,
            boss: plan(Zone::Heart, self.run.cleared, false, 0),
        });
    }

    /// Solo con PULSO_DEBUG: la partida de quien ya lo tiene todo, calcada de una captura de verdad: 48
    /// tarjetas, seis cascos, DESVELADA y TUS OTRAS VERSIONES al máximo. `lap` es la vuelta.
    pub fn debug_full(&mut self, z: Zone, lap: u32) {
        self.start();
        self.run.lap = lap;
        self.run.cleared = 8 + 9 * lap;
        self.run.visited = if z == Zone::Heart {
            OLD.iter().copied().chain([Zone::Sea, Zone::City, Zone::Nova]).collect()
        } else {
            vec![Zone::Rust, Zone::Coral]
        };
        for u in crate::mejoras::ALL_UPGRADES {
            let n = if u == Upgrade::Hull { 0 } else { u.max() };
            for _ in 0..n {
                self.apply_upgrade(u);
            }
        }
        self.apply_upgrade(Upgrade::Regression);
        use crate::mejoras::{Bane, Boon};
        self.apply_upgrade(Upgrade::Pact(Boon::Haste, Bane::Horde));
        self.apply_upgrade(Upgrade::Pact(Boon::Haste, Bane::Swift));
        self.apply_upgrade(Upgrade::Pact(Boon::Fury, Bane::Eyes));
        self.hull = crate::coraza::HULL_TOP;
        self.hull_max = crate::coraza::HULL_TOP;
        self.run.keep_power(crate::definitivas::Ult::Army, 5);
        self.run.ult_charge = 0.9;
        self.run.sparks = 3490;
        self.run.form = crate::flota::Form::Night;
        self.mode = Mode::Play;
        self.enter_zone(Route {
            zone: z,
            modi: Modifier::Calm,
            boss: plan(z, 3, false, self.run.lap),
        });
    }

    /// Solo con PULSO_DEBUG: el primer escenario de la partida, con lo que traes.
    pub fn debug_first(&mut self, z: Zone) {
        self.enter_zone(Route {
            zone: z,
            modi: Modifier::Calm,
            boss: plan(z, 0, false, self.run.lap),
        });
    }

    /// Solo con PULSO_DEBUG: entrar a un escenario sin elegir ruta.
    pub fn debug_zone(&mut self, z: Zone) {
        if self.mode == Mode::Title || self.mode == Mode::Over {
            self.start();
        }
        self.enter_zone(Route {
            zone: z,
            modi: Modifier::Calm,
            boss: plan(z, 2, false, self.run.lap),
        });
        self.schedule.clear();
    }
}

/// Para grabar: con `PULSO_VACIO` no viene nadie por su cuenta, solo lo que se pida.
pub fn empty_stage() -> bool {
    DEBUG && std::env::var("PULSO_VACIO").is_ok()
}

/// Derrotado, derrotada, derrotados o derrotadas, según el nombre.
fn beaten(name: &str) -> &'static str {
    match name.split(' ').next().unwrap_or("") {
        "LA" | "QUIMERA" => "DERROTADA",
        "GEA" => "VUELVE A DORMIR",
        _ if name == "EL PRISMA" => "TE RECONOCE",
        "LAS" => "DERROTADAS",
        "LOS" => "DERROTADOS",
        _ => "DERROTADO",
    }
}

/// Naves que avanzan hacia la derecha (emboscadas): no se borran mientras entran por la izquierda.
fn heading_right(p: &Path) -> bool {
    match p {
        Path::Sine { speed, .. } => *speed > 0.0,
        Path::Straight { vel } | Path::Rush { vel } | Path::Leave { vel } => vel.x > 0.0,
        _ => false,
    }
}

/// Distancia de un punto a un segmento.
pub fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(0.0001)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Multiplica la vida de todo el árbol de una nave.
pub fn scale_hp(m: &mut Module, k: f32) {
    m.hp *= k;
    m.max_hp *= k;
    for c in m.children.iter_mut() {
        scale_hp(c, k);
    }
}
