//! Tus otras versiones: la nave que habrías volado en otra realidad, y cómo se pasa de una a otra.
//!
//! Cada una se gana dentro de su propia realidad (`encuentro.rs`) y desde entonces está en el
//! hangar (`hangar.rs`): ahí el mundo se detiene y eliges con cuál sigues. Con la habilidad TUS
//! OTRAS VERSIONES llegan a pelear las que ya tienes; la que dejas se va con las demás y vuelve la
//! próxima vez. Cada una tiene su tamaño y su zona de golpe, dispara a su manera y trae una ventaja
//! y un punto débil. Todas reparten más o menos el mismo daño que la tuya, y tus tarjetas sirven en
//! todas: lo que cambia es a quién le pegas y desde dónde.

use crate::balanza::Guard;
use crate::criaturas::{Beasts, Pose};
use crate::dentro::COPIES;
use crate::dibujo::{disc, line, ring};
use crate::flaqueza::Blow;
use crate::gfx::*;
use crate::juego::*;
use crate::mejoras::Boost;
use crate::sonido::Sfx;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Cuál nave traes.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Form {
    #[default]
    Own,
    Night,
    War,
    Dino,
    Throne,
    Paper,
    Light,
    /// La del reloj: viene de donde el tiempo solo camina si alguien vuela.
    Minute,
    /// La legendaria (`eclipse.rs`).
    Eclipse,
}

pub const FORMS: [Form; 9] = [
    Form::Own,
    Form::Night,
    Form::War,
    Form::Dino,
    Form::Throne,
    Form::Paper,
    Form::Light,
    Form::Minute,
    Form::Eclipse,
];

/// Roces que cuesta un deseo de la DESVELADA.
pub const WISH: u32 = 33;
/// Piezas que se come la RAPTORA para sacar un casco.
pub const MEAL: u32 = 120;
/// Hasta dónde alcanza a morder.
const BITE: f32 = 118.0;
/// Segundos que tarda en repararse la plancha de la VETERANA.
pub const PLATE: f32 = 16.0;
/// Segundos entre una bala que se le rinde a la MAJESTAD y la siguiente.
const OBEY: f32 = 0.5;
/// Lo más que mide el muro de la NEÓN, en ladrillos, y los que recupera por segundo.
pub const INK: f32 = 14.0;
const INK_BACK: f32 = 1.5;
/// Lo que dura una llamarada.
const BREATH: f32 = 0.58;
/// Los dardos de papel: con cuánto salen, cuánto los frena el aire y qué parte de la pantalla
/// alcanzan antes de dar la vuelta.
const DART: f32 = 620.0;
const DRAG: f32 = 0.9;
const REACH: f32 = 0.80;
/// Lo que dura el cambio de una nave a otra.
const MORPH: f32 = 0.45;
/// La MINUTERA: segundos que regresa su reloj cuando te alcanzan, cada cuánto puede, y lo que tarda
/// el segundo golpe de sus agujas.
pub const REWIND: f32 = 2.0;
pub const WIND: f32 = 80.0;
const ECHO: f32 = 0.8;
/// Su Pulso: segundos que el tiempo camina contigo.
pub const WALK: f32 = 5.0;
/// Lo que pega cada uno de sus dos golpes, contra una bala de las de siempre.
const HAND: f32 = 0.52;

impl Form {
    pub fn from_id(k: u8) -> Form {
        FORMS.get(k as usize).copied().unwrap_or_default()
    }

    pub fn name(self) -> &'static str {
        match self {
            Form::Own => "LA TUYA",
            Form::Night => "DESVELADA",
            Form::War => "VETERANA",
            Form::Dino => "RAPTORA",
            Form::Throne => "MAJESTAD",
            Form::Paper => "GRULLA",
            Form::Light => "NEÓN",
            Form::Minute => "MINUTERA",
            Form::Eclipse => "ECLIPSE",
        }
    }

    /// De qué realidad viene.
    pub fn world(self) -> &'static str {
        match self {
            Form::Own => "REALIDAD CANÓNICA",
            Form::Night => "REALIDAD 11:11",
            Form::War => "REALIDAD 1914",
            Form::Dino => "REALIDAD 65 000 000",
            Form::Throne => "REALIDAD 404",
            Form::Paper => "REALIDAD A4",
            Form::Light => "REALIDAD 1982",
            Form::Minute => "REALIDAD 0",
            Form::Eclipse => "REALIDAD SIN SALIDA",
        }
    }

    pub fn tale(self) -> &'static str {
        match self {
            Form::Own => "LA QUE TE TRAJO HASTA AQUÍ",
            Form::Night => "NO DUERME DESDE QUE PIDIÓ UN DESEO",
            Form::War => "ALLÁ LA GUERRA NUNCA PARÓ",
            Form::Dino => "LA CRIÓ UNA MANADA",
            Form::Throne => "ALLÁ EL JEFE FINAL ERES TÚ",
            Form::Paper => "LA DOBLASTE EN CLASE",
            Form::Light => "ESTÁ HECHA DE PURA LUZ",
            Form::Minute => "ALLÁ EL TIEMPO SOLO CAMINA SI ELLA VUELA",
            Form::Eclipse => "TU NAVE: CAYÓ Y AÚN NO TERMINA DE CAER",
        }
    }

    pub fn gun(self) -> &'static str {
        match self {
            Form::Own => "TU CAÑÓN DE SIEMPRE",
            Form::Night => "ESTRELLAS QUE BUSCAN SOLAS",
            Form::War => "OBUSES QUE REVIENTAN AL PEGAR",
            Form::Dino => "FUEGO DE CERCA QUE QUEMA LAS BALAS",
            Form::Throne => "ANILLOS DE BALAS, COMO UN JEFE",
            Form::Paper => "DARDOS QUE VAN Y REGRESAN",
            Form::Light => "RAYOS QUE ATRAVIESAN Y DOBLAN EN ESQUINA",
            Form::Minute => "AGUJAS QUE PEGAN DOS VECES: AL LLEGAR Y UN MOMENTO DESPUÉS",
            Form::Eclipse => "DOBLE HÉLICE DE LUZ ROBADA",
        }
    }

    pub fn perk(self) -> &'static str {
        match self {
            Form::Own => "EL PULSO SE CARGA 30% MÁS RÁPIDO",
            Form::Night => "CADA 33 ROCES SE CUMPLE UN DESEO",
            Form::War => "SU PLANCHA PARA UNA BALA DE FRENTE Y SE REPARA SOLA",
            Form::Dino => "CADA 120 PIEZAS QUE MUERDE, +1 CASCO",
            Form::Throne => "LAS BALAS QUE ROZAS SE PONEN DE TU LADO",
            Form::Paper => "ES LA MÁS CHICA Y EL AIRE DE LAS BALAS LA APARTA",
            Form::Light => "AL MOVERTE PINTAS UN MURO QUE AVANZA Y PARA BALAS",
            Form::Minute => "SI TE ALCANZAN, SU RELOJ REGRESA 2 SEGUNDOS Y NO PASÓ NADA (CADA 80)",
            Form::Eclipse => "SU PULSO ABRE UN AGUJERO NEGRO QUE DURA HASTA QUE LO CIERRES",
        }
    }

    /// Su Pulso, en una línea (para el hangar).
    pub fn pulse(self) -> &'static str {
        match self {
            Form::Own => "PULSO: LA ONDA DE SIEMPRE",
            Form::Night => "PULSO: LLUEVEN ONCE ESTRELLAS",
            Form::War => "PULSO: SIETE BOMBAS AL FRENTE",
            Form::Dino => "PULSO: UN RUGIDO QUE DESHACE BALAS",
            Form::Throne => "PULSO: LAS BALAS CAMBIAN DE BANDO",
            Form::Paper => "PULSO: GRULLAS QUE SE LLEVAN BALAS",
            Form::Light => "PULSO: UNA LUZ BARRE LA PANTALLA",
            Form::Minute => "PULSO: EL TIEMPO CAMINA CONTIGO",
            // (lo suyo ya lo dice su ventaja)
            Form::Eclipse => "",
        }
    }

    /// Cómo se llama ese Pulso cuando lo sueltas.
    pub fn pulse_name(self) -> Option<&'static str> {
        Some(match self {
            Form::Own | Form::Eclipse => return None,
            Form::Night => "LLUVIA DE ESTRELLAS",
            Form::War => "BOMBARDEO",
            Form::Dino => "RUGIDO",
            Form::Throne => "DECRETO REAL",
            Form::Paper => "PARVADA",
            Form::Light => "APAGÓN",
            Form::Minute => "EL TIEMPO CAMINA CONTIGO",
        })
    }

    pub fn flaw(self) -> &'static str {
        match self {
            Form::Own => "NINGÚN PUNTO DÉBIL, NINGUNA SORPRESA",
            Form::Night => "A LOS JEFES LES PEGA MENOS",
            Form::War => "GRANDE, Y SUS TIROS VAN LENTOS",
            Form::Dino => "GRANDE, Y NO ALCANZA LEJOS",
            Form::Throne => "ENORME: ES LA MÁS FÁCIL DE ALCANZAR",
            Form::Paper => "PEGA MENOS, Y EL FUEGO LE QUITA 2 CASCOS",
            Form::Light => "SI TE QUEDAS QUIETO, NO HAY MURO",
            Form::Minute => "QUIETA DISPARA A LA MITAD: SU RELOJ ANDA CONTIGO",
            Form::Eclipse => "EL CORAZÓN CUENTA CADA SEGUNDO QUE LO USAS",
        }
    }

    /// Para qué momento es.
    pub fn good(self) -> &'static str {
        match self {
            Form::Own => "UN POCO DE TODO",
            Form::Night => "ENJAMBRES RÁPIDOS",
            Form::War => "JEFES Y ACORAZADAS",
            Form::Dino => "LO QUE SE TE VIENE ENCIMA",
            Form::Throne => "CUANDO TE RODEAN",
            Form::Paper => "LLUVIAS DE BALAS",
            Form::Light => "FILAS Y FUEGO DE FRENTE",
            Form::Minute => "JEFES Y PASILLOS CERRADOS",
            Form::Eclipse => "LO QUE SEA, SI SABES PARAR",
        }
    }

    /// Fuerza, alcance y tamaño, de 1 a 5.
    pub fn stats(self) -> [u8; 3] {
        match self {
            Form::Own => [3, 4, 2],
            Form::Night => [2, 5, 2],
            Form::War => [5, 3, 4],
            Form::Dino => [5, 1, 4],
            Form::Throne => [4, 3, 5],
            Form::Paper => [2, 4, 1],
            Form::Light => [3, 5, 2],
            Form::Minute => [3, 4, 2],
            Form::Eclipse => [5, 5, 2],
        }
    }

    /// Píxeles por unidad en vuelo: la del trono es casi el doble que la tuya; la de papel, la más
    /// chica.
    pub fn size(self) -> f32 {
        match self {
            Form::Own | Form::War | Form::Dino => 1.0,
            Form::Night => 0.92,
            Form::Throne => 1.10,
            Form::Paper => 0.78,
            Form::Light => 0.86,
            Form::Minute => 0.94,
            Form::Eclipse => 1.12,
        }
    }

    /// Radio del punto que recibe daño: las grandes son más fáciles de alcanzar.
    pub fn hit(self) -> f32 {
        match self {
            Form::Own | Form::Night | Form::Light | Form::Minute | Form::Eclipse => 2.0,
            Form::War => 3.2,
            Form::Dino => 3.0,
            Form::Throne => 4.0,
            Form::Paper => 1.2,
        }
    }

    /// Hasta dónde roza: crece con ella.
    pub fn graze(self) -> f32 {
        GRAZE + (self.hit() - 2.0).max(0.0) * 1.5
    }

    pub fn ramp(self) -> Ramp {
        match self {
            Form::Own | Form::Light => Ramp::Cyan,
            Form::Night => Ramp::Magenta,
            Form::War => Ramp::Red,
            Form::Dino => Ramp::Lime,
            Form::Throne | Form::Minute => Ramp::Gold,
            Form::Paper => Ramp::Steel,
            Form::Eclipse => Ramp::Fire,
        }
    }

    /// Su color en la paleta.
    pub fn coat(self) -> Color {
        match self {
            Form::Own => pal(18),
            Form::Night => Color::new(0.68, 0.60, 1.0, 1.0),
            Form::War => pal(29),
            Form::Dino => pal(12),
            Form::Throne => pal(10),
            Form::Paper => pal(20),
            Form::Light => Color::new(1.0, 0.42, 0.90, 1.0),
            Form::Minute => Color::new(0.98, 0.88, 0.66, 1.0),
            Form::Eclipse => Color::new(1.0, 0.68, 0.36, 1.0),
        }
    }

    /// Su fila en el atlas, para siluetas y copias.
    pub fn hull(self) -> usize {
        match self {
            Form::Own => PLAYER_ID,
            _ => FORM_FIRST + self as usize - 1,
        }
    }

    /// Y la de la copia `i`, cada vez más chica.
    pub fn copy(self, i: usize) -> usize {
        match self {
            Form::Own => COPY_FIRST + i,
            _ => FORM_COPY_FIRST + (self as usize - 1) * COPIES + i,
        }
    }

    /// Cada cuántos disparos de los tuyos suelta uno de los suyos.
    pub fn gap(self) -> f32 {
        match self {
            Form::Own => 1.0,
            Form::Night => 1.5,
            Form::War => 3.0,
            Form::Dino => 0.5,
            Form::Throne => 4.0,
            Form::Paper => 1.15,
            Form::Light => 1.2,
            Form::Minute => 1.25,
            Form::Eclipse => 1.0,
        }
    }

    /// Dónde vuela en la escuadra.
    pub fn slot(self) -> Vec2 {
        match self {
            Form::Own => vec2(-14.0, 36.0),
            Form::Night => vec2(-14.0, -36.0),
            Form::War => vec2(-34.0, 70.0),
            Form::Dino => vec2(44.0, -16.0),
            Form::Throne => vec2(-52.0, 0.0),
            Form::Paper => vec2(34.0, 26.0),
            Form::Light => vec2(-34.0, -70.0),
            Form::Minute => vec2(-74.0, -34.0),
            Form::Eclipse => vec2(-74.0, 34.0),
        }
    }

    fn sound(self) -> Sfx {
        match self {
            Form::Own => Sfx::Shoot,
            Form::Night => Sfx::Chime,
            Form::War => Sfx::Thump,
            Form::Dino => Sfx::Flame,
            Form::Throne => Sfx::Bell,
            Form::Paper => Sfx::Flick,
            Form::Light => Sfx::Neon,
            Form::Minute => Sfx::Tick,
            Form::Eclipse => Sfx::Zap,
        }
    }

    /// Lo que dice el Corazón cuando te ve llegar en ella.
    fn greeting(self) -> &'static str {
        match self {
            Form::Own => "VOLVISTE A SER TÚ. TE EXTRAÑÉ.",
            Form::Night => "ESA NO DUERME. YO TAMPOCO.",
            Form::War => "ESA YA PERDIÓ UNA GUERRA. CONTRA MÍ.",
            Form::Dino => "ESA MUERDE. A VER SI ALCANZA.",
            Form::Throne => "ESE TRONO ES MÍO.",
            Form::Paper => "TE PUEDO ROMPER CON UN SOPLO.",
            Form::Light => "A ESA LE BUSCO EL INTERRUPTOR.",
            Form::Minute => "A ESA LE PARO EL RELOJ CUANDO QUIERA.",
            Form::Eclipse => "ESA ES MÍA. DEVUÉLVEMELA.",
        }
    }
}

/// Zona de golpe de la nave que se está moviendo ahora. Las criaturas preguntan por aquí, sin saber
/// de naves; entre dos, cada quien pone la suya antes de su cuadro.
static HIT: AtomicU32 = AtomicU32::new(0x4000_0000);

pub fn hitbox() -> f32 {
    f32::from_bits(HIT.load(Relaxed))
}

pub fn set_hitbox(r: f32) {
    HIT.store(r.to_bits(), Relaxed);
}

/// Cómo vuela una bala tuya.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Shot {
    #[default]
    Plain,
    /// Estrella: dobla hacia el que tenga más cerca.
    Star,
    /// Obús: donde pega, revienta.
    Shell,
    /// Se frena, crece y se apaga; de paso quema las balas que toca.
    Flame,
    /// Del trono, en anillos.
    Royal,
    /// Dardo de papel: llega hasta cierto punto y regresa a tu mano.
    Dart,
    /// Rayo: atraviesa, y cuando se alinea con alguien dobla en esquina.
    Ray,
    /// Luz robada: avanza trenzada con su pareja. (`bend` guarda hacia dónde va, y su fase y ancho.)
    Helix,
    /// Aguja de reloj: donde pega, un momento después vuelve a pegar.
    Hand,
}

impl Shot {
    /// Qué tan ancha pega.
    pub fn radius(self, age: f32) -> f32 {
        match self {
            Shot::Plain | Shot::Ray => 1.0,
            Shot::Hand => 1.5,
            Shot::Star | Shot::Dart | Shot::Helix => 2.0,
            Shot::Royal => 2.5,
            Shot::Shell => 3.0,
            Shot::Flame => 2.0 + 11.0 * age,
        }
    }
}

/// Una andanada: desde dónde, hacia dónde y con cuánto.
pub struct Volley {
    pub at: Vec2,
    pub to: f32,
    /// Lo que pega una bala sencilla de las tuyas.
    pub dmg: f32,
    pub guns: u32,
    pub wide: bool,
    pub pierce: u8,
    pub bounces: u8,
    pub crit: f32,
    pub tint: u8,
}

/// Cuántas de tus balas le dan de verdad al blanco según tu nivel de cañón: las que salen en
/// abanico casi siempre se van de largo.
fn aimed(guns: u32) -> f32 {
    [1.0, 1.0, 1.9, 2.4, 3.1, 3.8][guns.min(5) as usize]
}

/// Un ladrillo del muro de luz.
struct Brick {
    pos: Vec2,
    t: f32,
}

struct Bird {
    pos: Vec2,
    vel: Vec2,
    life: f32,
}

/// Donde pegó una aguja de la MINUTERA: ahí mismo vuelve a pegar cuando se acaba `t`.
#[derive(Clone, Copy)]
struct Tock {
    pos: Vec2,
    t: f32,
    dmg: f32,
    tool: crate::armas::Tool,
}

/// Lo que está pasando con la nave que traes. (Cuál es vive en `Run`: se pierde al terminar.)
pub struct Flota {
    /// De cuál vienes, dónde se quedó y cuánto hace.
    from: Form,
    left_at: Vec2,
    pub since: f32,
    /// Ya toca elegir: el hangar se abre en cuanto se pueda (y pasen estos segundos).
    pub due: bool,
    pub wait: f32,
    /// Dónde quedó cada una al terminar la habilidad: de ahí salen volando al elegir.
    pub seats: Vec<(Form, Vec2)>,
    /// La maniobra con la que llega, y en qué segundo va.
    show: Option<(Form, f32)>,
    pub wish: u32,
    pub meal: u32,
    /// Segundos para que la plancha quede lista, y destello de lo último que paró.
    pub plate: f32,
    clang: f32,
    obey: f32,
    pub ink: f32,
    brush: Vec2,
    wall: Vec<Brick>,
    birds: Vec<Bird>,
    /// La luz que barre la pantalla al llegar la NEÓN.
    sweep: Option<f32>,
    /// El agujero negro de ECLIPSE; que acaban de rescatarla; cuánto lleva el Corazón arrancándotela
    /// (0..1), y que en esta pelea ya no vienen las demás. (`found` vale para cualquiera que acabes
    /// de ganar: el hangar se abre en ella.)
    pub pit: Option<crate::eclipse::Pit>,
    pub found: Option<Form>,
    pub torn: Option<f32>,
    pub sealed: bool,
    /// Qué tan de cerca se ve mientras él decide (0..1).
    pub big: f32,
    spin: f32,
    /// La MINUTERA: los segundos golpes que faltan; lo que le queda a su cuerda para poder regresar
    /// el reloj; por dónde has pasado (un punto cada décima) y el camino que acaba de desandar.
    tocks: Vec<Tock>,
    pub wind: f32,
    trail: Vec<Vec2>,
    trail_t: f32,
    undone: (Vec<Vec2>, f32),
    /// Su Pulso: segundos que le quedan al tiempo caminando contigo, y qué tanto camina (0..1).
    pub walk: f32,
    pub walk_k: f32,
    /// Para ajustar: veces que sirvió la ventaja, y balas que se llevó por delante.
    pub perks: u32,
    pub saved: u32,
}

impl Default for Flota {
    fn default() -> Flota {
        Flota {
            from: Form::Own,
            left_at: Vec2::ZERO,
            since: 99.0,
            due: false,
            wait: 0.0,
            seats: Vec::new(),
            show: None,
            wish: 0,
            meal: 0,
            plate: 0.0,
            clang: 0.0,
            obey: 0.0,
            ink: INK,
            brush: Vec2::ZERO,
            wall: Vec::new(),
            birds: Vec::new(),
            sweep: None,
            pit: None,
            found: None,
            torn: None,
            big: 0.0,
            sealed: false,
            spin: 0.0,
            tocks: Vec::new(),
            wind: 0.0,
            trail: Vec::new(),
            trail_t: 0.0,
            undone: (Vec::new(), 9.0),
            walk: 0.0,
            walk_k: 1.0,
            perks: 0,
            saved: 0,
        }
    }
}

impl Flota {
    pub fn rescale(&mut self, k: Vec2) {
        self.left_at *= k;
        self.brush *= k;
        self.seats.iter_mut().for_each(|s| s.1 *= k);
        self.wall.iter_mut().for_each(|w| w.pos *= k);
        self.birds.iter_mut().for_each(|b| b.pos *= k);
        self.tocks.iter_mut().for_each(|c| c.pos *= k);
        self.trail.iter_mut().for_each(|c| *c *= k);
        self.undone.0.clear();
        if let Some(x) = &mut self.sweep {
            *x *= k.x;
        }
        if let Some(p) = &mut self.pit {
            p.pos *= k;
        }
    }

    /// Al cambiar de lugar se quedan las cuentas y se va lo que iba volando.
    pub fn clear(&mut self) {
        self.wall.clear();
        self.birds.clear();
        self.tocks.clear();
        self.trail.clear();
        self.undone.0.clear();
        self.walk = 0.0;
        self.sweep = None;
        self.show = None;
        self.pit = None;
        self.torn = None;
        self.big = 0.0;
        self.sealed = false;
    }

    /// Sin maniobra ni transición: ya está en la nave que trae.
    pub fn settle(&mut self) {
        self.show = None;
        self.since = 99.0;
    }
}

/// Sin color: así sale en tinta negra.
pub fn gray(c: Color) -> Color {
    let l = (0.34 * c.r + 0.50 * c.g + 0.16 * c.b) * 1.1;
    Color::new(l, l, l * 1.04, c.a)
}

/// Pinta a cualquiera de las ocho, de cerca o en vuelo. `look`: (destello, daño, motor, carga);
/// `state`: (armas afuera, deshecha, pintura, opacidad).
#[allow(clippy::too_many_arguments)]
pub fn paint_ship(big: &Beasts, f: Form, at: Vec2, ang: f32, g: f32, bank: f32, look: Vec4, state: Vec4, t: f32) {
    // con el fuego de los motores, el polvo de estrellas y el brillo de las líneas
    let half = (vec2(26.0, 19.0) * g).ceil() + 2.0;
    let half = if ang.sin().abs() > 0.12 {
        Vec2::splat(half.x)
    } else {
        half
    };
    let mut q = Pose::new(half * 2.0, half, t);
    // la tuya, su reverso y la que cayó viven en otro molde
    let own = matches!(f, Form::Own | Form::Eclipse);
    let rev = state.z == 2.0;
    let (form, paint) = match f {
        Form::Own => (rev as u8 as f32, state.z),
        // el reverso de la oscura es la de siempre, en rojo
        Form::Eclipse if rev => (0.0, 2.0),
        Form::Eclipse => (1.0, if state.z == 3.0 { 3.0 } else { 6.0 }),
        _ => (f as usize as f32, state.z),
    };
    let state = vec4(state.x, state.y, paint, state.w);
    q.p[0] = vec4(ang, g, form, bank);
    q.p[1] = look;
    q.p[2] = state;
    big.draw(if own { &big.ship } else { &big.fleet }, at, &q);
}

/// Lo más rápido que puede ir una bala sin saltarse lo que tiene enfrente.
const FASTEST: f32 = 520.0;

impl Game {
    // ───────────────────────── disparar ─────────────────────────

    /// Cuando la cámara se aleja el mundo es más grande: las balas tienen que alcanzar igual, y tardar
    /// lo mismo en llegar. Van más rápido (hasta donde no se saltan nada) y lo que falte lo viven
    /// de más. (Los dardos ya miden su vuelta con el ancho de la pantalla.) `from`: desde cuál de
    /// tus balas, para las que acaban de salir.
    pub fn stretch_shots(&mut self, from: usize) {
        let far = self.cam.zoom;
        // (con el Corazón no: su reverso te devuelve tus propias balas, y esa pelea está medida con
        // las de siempre)
        if far <= 1.0 || self.run.zone == crate::zonas::Zone::Heart {
            return;
        }
        for b in self.bullets.iter_mut().skip(from) {
            if b.kind == Shot::Dart {
                continue;
            }
            let v = b.vel.length().max(1.0);
            let fast = (v * far).min(v.max(FASTEST));
            b.vel *= fast / v;
            b.life *= v * far / fast;
        }
    }

    /// Una andanada de la nave `f`.
    pub fn volley(&mut self, f: Form, v: &Volley) {
        let d = Vec2::from_angle(v.to);
        let n = v.guns.clamp(1, 5);
        let whole = v.dmg * aimed(n) * f.gap();
        // unas están hechas para los jefes, y otras no
        let duel = self.stage == Stage::Boss;
        let boss = |k: f32| if duel { k } else { 1.0 };
        let nose = |x: f32, y: f32| v.at + rot(vec2(x, y), v.to);
        let mut out: Vec<Bullet> = Vec::new();
        let mut put = |pos: Vec2, a: f32, speed: f32, life: f32, dmg: f32, kind: Shot| {
            let crit = v.crit > 0.0 && gen_range(0.0, 1.0) < v.crit;
            let mut b = Bullet::new(
                pos,
                Vec2::from_angle(a) * speed,
                life,
                dmg * if crit { 3.0 } else { 1.0 },
            );
            b.kind = kind;
            b.pierce = v.pierce;
            b.bounces = v.bounces;
            b.side = false;
            b.crit = crit;
            b.tint = v.tint;
            out.push(b);
        };
        match f {
            // (la suya va aparte, más abajo)
            Form::Eclipse => {}
            Form::Own => {
                for i in 0..n {
                    let o = i as f32 - (n - 1) as f32 * 0.5;
                    put(
                        nose(9.0, o * 3.0),
                        v.to + o * 0.05,
                        340.0,
                        1.5,
                        whole / n as f32,
                        Shot::Plain,
                    );
                }
            }
            Form::Night => {
                let k = n + 2 * v.wide as u32;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    let a = v.to + o * 0.30 + gen_range(-0.06, 0.06);
                    put(
                        nose(7.0, o * 3.0),
                        a,
                        235.0,
                        1.9,
                        whole * 1.10 * boss(0.46) / k as f32,
                        Shot::Star,
                    );
                }
            }
            Form::War => {
                let k = n.div_ceil(2) + v.wide as u32;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    put(
                        nose(10.0, o * 7.0),
                        v.to + o * 0.03,
                        250.0,
                        1.9,
                        whole * 1.20 * boss(1.65) / k as f32,
                        Shot::Shell,
                    );
                }
            }
            Form::Dino => {
                // el chorro barre como un látigo: entre más cañón, más abierto
                let open = if v.wide { 0.36 } else { 0.15 + 0.02 * n as f32 };
                let a = v.to + open * (self.time * 12.0).sin() + gen_range(-0.05, 0.05);
                put(nose(13.0, 0.0), a, 380.0, BREATH, whole * 2.1, Shot::Flame);
            }
            Form::Throne => {
                // unas van derecho al más cercano, esté donde esté; las demás, a todos lados
                let near = self
                    .missile_targets()
                    .into_iter()
                    .min_by(|a, c| a.distance_squared(v.at).total_cmp(&c.distance_squared(v.at)));
                let to = near.map_or(v.to, |q| (q - v.at).to_angle());
                let k = 2 + n / 2 + v.wide as u32 * 2;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    let a = to + o * 0.09;
                    put(
                        v.at + Vec2::from_angle(a) * 12.0,
                        a,
                        230.0,
                        2.2,
                        whole * 0.95 / k as f32,
                        Shot::Royal,
                    );
                }
                let m = 8 + 2 * n;
                for i in 0..m {
                    let a = self.flota.spin + i as f32 / m as f32 * TAU;
                    put(
                        v.at + Vec2::from_angle(a) * 12.0,
                        a,
                        165.0,
                        2.2,
                        v.dmg * 0.9,
                        Shot::Royal,
                    );
                }
                self.flota.spin += 0.19;
            }
            Form::Paper => {
                let k = n + 2 * v.wide as u32;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    put(
                        nose(8.0, o * 3.0),
                        v.to + o * 0.12,
                        DART,
                        3.6,
                        whole * 0.70 / k as f32,
                        Shot::Dart,
                    );
                }
            }
            Form::Light => {
                let k = n + 2 * v.wide as u32;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    put(nose(9.0, o * 5.0), v.to, 560.0, 1.3, whole * 0.86 / k as f32, Shot::Ray);
                }
            }
            Form::Minute => {
                // agujas casi en fila: cada una vale por dos golpes
                let k = n + v.wide as u32;
                for i in 0..k {
                    let o = i as f32 - (k - 1) as f32 * 0.5;
                    put(
                        nose(12.0, o * 2.6),
                        v.to + o * 0.032,
                        400.0,
                        1.4,
                        whole * HAND / k as f32,
                        Shot::Hand,
                    );
                }
            }
        }
        if f == Form::Eclipse {
            // dos hebras; con más cañón, más hélices
            let k = 1 + n / 3 + v.wide as u32;
            for i in 0..2 * k {
                let o = (i / 2) as f32 - (k - 1) as f32 * 0.5;
                put(
                    nose(10.0, o * 9.0),
                    v.to + o * 0.05,
                    390.0,
                    1.7,
                    whole * 1.12 / (2 * k) as f32,
                    Shot::Helix,
                );
            }
        }
        for (i, b) in out.iter_mut().enumerate() {
            if b.kind == Shot::Helix {
                let phase = self.time * 9.0 + if i % 2 == 0 { 0.0 } else { std::f32::consts::PI };
                b.bend = Some((dir_or(b.vel, d), vec2(phase, 8.0 + n as f32)));
                b.pierce += 1;
            }
            match b.kind {
                Shot::Ray => b.pierce += 2,
                Shot::Dart => b.pierce += 3,
                _ => {}
            }
        }
        self.bullets.extend(out);
        // el fogonazo, de su color
        if f != Form::Dino {
            let at = nose(11.0, 0.0);
            self.parts
                .spark(at, d * gen_range(40.0, 80.0), 0.08, 6.0, f.ramp(), 1, true);
        }
    }

    /// Lo que suena al disparar.
    pub fn shot_sound(&mut self) {
        let s = self.run.form.sound();
        self.snd(s);
    }

    /// Las balas que no van derecho.
    pub fn guide_shots(&mut self, dt: f32) {
        if self.bullets.iter().all(|b| b.kind == Shot::Plain) {
            return;
        }
        let targets = self.missile_targets();
        let me = self.player;
        // un dardo da la vuelta cuando ya cruzó casi toda la pantalla, sea ancha o angosta
        let span = self.ahead(Vec2::X).abs().dot(self.bounds);
        let turn = -(1.0 - (DRAG * REACH * span / DART).min(0.88)).ln() / DRAG;
        let mut embers = Vec::new();
        for b in self.bullets.iter_mut() {
            b.age += dt;
            b.cool -= dt;
            match b.kind {
                Shot::Star => {
                    let v = b.vel.length().max(1.0);
                    let dir = b.vel / v;
                    // al que le quede más de frente entre los cercanos
                    let best = targets
                        .iter()
                        .map(|t| (*t - b.pos, t))
                        .filter(|(d, _)| d.length() < 230.0 && d.dot(dir) > -0.35 * d.length())
                        .min_by(|a, c| {
                            let k = |d: Vec2| d.length() * (1.6 - 0.6 * d.normalize_or_zero().dot(dir));
                            k(a.0).total_cmp(&k(c.0))
                        });
                    if let Some((d, _)) = best {
                        let off = dir.angle_between(d);
                        b.vel = rot(b.vel, off.clamp(-6.5 * dt, 6.5 * dt));
                    }
                    if gen_range(0.0, 1.0) < dt * 16.0 {
                        embers.push((b.pos, -b.vel * 0.08, 0.32, Ramp::Gold));
                    }
                }
                Shot::Shell => {
                    b.vel *= 1.0 + 0.55 * dt;
                    if gen_range(0.0, 1.0) < dt * 34.0 {
                        embers.push((b.pos - b.vel * 0.02, -b.vel * 0.05, 0.30, Ramp::Steel));
                    }
                }
                Shot::Flame => b.vel *= (1.0 - 2.7 * dt).max(0.0),
                Shot::Dart => {
                    if b.age < turn {
                        b.vel *= (1.0 - DRAG * dt).max(0.0);
                    } else {
                        let d = me - b.pos;
                        let v = ((b.age - turn) * 1100.0).min(430.0);
                        b.vel += (dir_or(d, Vec2::NEG_X) * v - b.vel) * (1.0 - (-11.0 * dt).exp());
                        if d.length() < 11.0 {
                            b.life = 0.0;
                        }
                    }
                }
                Shot::Helix => {
                    if let Some((dir, k)) = b.bend {
                        // la trenza se abre al salir y luego guarda su ancho
                        const TURN: f32 = 15.0;
                        let side = vec2(-dir.y, dir.x);
                        let wide = k.y * (b.age * 6.0).min(1.0);
                        b.vel = dir * 390.0 + side * wide * TURN * (b.age * TURN + k.x).cos();
                    }
                }
                Shot::Ray if b.bend.is_none() && b.age > 0.05 => {
                    let v = b.vel.length();
                    let dir = b.vel / v.max(1.0);
                    let side = vec2(-dir.y, dir.x);
                    let step = v * dt * 0.6 + 2.0;
                    // si alguien le queda justo al lado, da la vuelta en esquina
                    let near = targets
                        .iter()
                        .map(|t| (*t - b.pos).dot(side) * ((*t - b.pos).dot(dir).abs() < step) as u8 as f32)
                        .filter(|s| s.abs() > 14.0 && s.abs() < 120.0)
                        .min_by(|a, c| a.abs().total_cmp(&c.abs()));
                    if let Some(s) = near {
                        b.bend = Some((b.pos, dir));
                        b.vel = side * s.signum() * v;
                        b.life = b.life.min(0.5);
                    }
                }
                _ => {}
            }
        }
        for (p, v, life, r) in embers {
            self.parts.spark(p, v, life, 1.0, r, 1, r != Ramp::Steel);
        }
    }

    /// Una bala especial le pegó a algo en `p`. Devuelve si se acaba ahí.
    pub fn shot_lands(&mut self, i: usize, p: Vec2) -> bool {
        let b = &mut self.bullets[i];
        match b.kind {
            Shot::Dart => {
                // pasa de largo, y al regresar vuelve a pegar
                b.cool = 0.20;
                if b.pierce == 0 {
                    return true;
                }
                b.pierce -= 1;
                false
            }
            Shot::Ray => {
                if b.pierce == 0 {
                    return true;
                }
                b.pierce -= 1;
                // dentro de un mismo cuerpo se va gastando
                b.dmg *= 0.5;
                b.cool = 0.012;
                false
            }
            Shot::Shell => {
                let (dmg, tool) = (b.dmg, self.tool);
                let r = 19.0 + 1.5 * self.run.cannon.min(5) as f32;
                let was = std::mem::replace(&mut self.tool, tool);
                for q in self.missile_targets() {
                    let d = q.distance(p);
                    if d > 7.0 && d < r {
                        self.hit_at(q, 3.0, dmg * 0.45, q - p);
                    }
                }
                self.tool = was;
                self.parts.burst(p, Ramp::Fire, 12, 120.0, 0.30);
                self.ring_fx(p, r * 5.0, 0.20, Ramp::Fire);
                self.flash_light(p, vec3(1.0, 0.6, 0.2), 46.0, 1.3, 0.16);
                self.snd(Sfx::Boom1);
                true
            }
            Shot::Flame => {
                self.parts.burst(p, Ramp::Fire, 2, 70.0, 0.22);
                true
            }
            Shot::Hand => {
                // se queda clavada la hora: ahí mismo, un momento después, vuelve a pegar
                let (dmg, gone) = (b.dmg, b.pierce == 0);
                if !gone {
                    b.pierce -= 1;
                    b.pos += dir_or(b.vel, Vec2::X) * 6.0;
                }
                let tool = self.tool;
                if self.flota.tocks.len() < 90 {
                    self.flota.tocks.push(Tock {
                        pos: p,
                        t: ECHO,
                        dmg,
                        tool,
                    });
                }
                gone
            }
            _ => {
                if b.pierce == 0 {
                    return true;
                }
                b.pierce -= 1;
                b.pos += dir_or(b.vel, Vec2::X) * 6.0;
                false
            }
        }
    }

    // ───────────────────────── su ventaja ─────────────────────────

    /// El aire de las balas empuja a la de papel hacia un lado.
    pub fn form_drift(&mut self, dt: f32) {
        if self.run.form != Form::Paper {
            return;
        }
        let p = self.player;
        let mut push = Vec2::ZERO;
        for e in &self.ebullets {
            let d = p - e.pos;
            let l = d.length();
            if !(0.1..=18.0).contains(&l) || d.dot(e.vel) <= 0.0 {
                continue;
            }
            let n = e.vel.normalize_or_zero();
            let off = d - n * d.dot(n);
            push += dir_or(off, vec2(-n.y, n.x)) * (1.0 - l / 18.0);
        }
        self.player += push.clamp_length_max(1.0) * 46.0 * dt;
    }

    /// Un roce, para la que saca algo de ellos.
    pub fn form_graze(&mut self, pos: Vec2) {
        match self.run.form {
            Form::Night => {
                self.flota.wish += 1;
                if self.flota.wish >= WISH {
                    self.flota.wish = 0;
                    self.flota.perks += 1;
                    self.grant_wish();
                }
            }
            Form::Throne if self.flota.obey <= 0.0 => {
                let Some(i) = self.ebullets.iter().position(|e| e.pos == pos) else {
                    return;
                };
                self.flota.obey = OBEY;
                self.flota.perks += 1;
                self.flota.saved += 1;
                self.ebullets.swap_remove(i);
                let to = self
                    .missile_targets()
                    .into_iter()
                    .min_by(|a, c| a.distance_squared(pos).total_cmp(&c.distance_squared(pos)))
                    .map_or(self.aim, |q| (q - pos).to_angle());
                let mut b = Bullet::new(pos, Vec2::from_angle(to) * 260.0, 2.0, 4.0 * self.run.damage);
                b.kind = Shot::Royal;
                b.side = false;
                self.bullets.push(b);
                self.parts.burst(pos, Ramp::Gold, 8, 90.0, 0.35);
                self.snd(Sfx::Reflect);
            }
            _ => {}
        }
    }

    /// Un deseo: lo que más falta te hace, o una cápsula al azar.
    fn grant_wish(&mut self) {
        self.run.tally.wishes += 1;
        self.saved_by(Guard::Ship, 1.0);
        let p = self.player;
        let b = self.bounds;
        let kind = if self.hull == 1 && self.wounded() && gen_range(0, 3) == 0 {
            Boost::Repair
        } else {
            Boost::random()
        };
        let at = vec2((p.x + 120.0).min(b.x - 20.0), 16.0);
        self.drop_pickup(at, kind);
        if let Some(k) = self.pickups.last_mut() {
            k.home = true;
        }
        self.float_text(p + vec2(0.0, -16.0), "DESEO CUMPLIDO", Ramp::Gold);
        self.ring_fx(at, 90.0, 0.5, Ramp::Gold);
        self.parts.burst(at, Ramp::Gold, 24, 120.0, 0.7);
        self.snd(Sfx::Star);
    }

    /// Cayó una pieza en `p`: si fue de cerca, la RAPTORA se la comió.
    pub fn form_meal(&mut self, p: Vec2) {
        if self.run.form != Form::Dino || p.distance(self.player) > BITE {
            return;
        }
        self.flota.meal += 1;
        if self.flota.meal < MEAL {
            return;
        }
        self.flota.meal = 0;
        self.flota.perks += 1;
        let q = self.player + vec2(0.0, -16.0);
        if self.wounded() {
            self.hull += 1;
            self.saved_by(Guard::Ship, 1.0);
            self.run.tally.heals += 1;
            self.float_text(q, "¡ÑAM! +1 CASCO", Ramp::Lime);
            self.snd(Sfx::Repair);
        } else {
            self.charge_pulse(0.4);
            self.float_text(q, "¡ÑAM! PULSO", Ramp::Lime);
            self.snd(Sfx::Power);
        }
        self.ring_fx(self.player, 80.0, 0.4, Ramp::Lime);
    }

    /// La MINUTERA: te alcanzaron, pero su reloj regresa dos segundos y estás donde estabas, sin un
    /// rasguño. (Una vez cada tanto: hay que dejar que se le vuelva a dar cuerda.)
    pub fn form_rewinds(&mut self) -> bool {
        if self.run.form != Form::Minute || self.flota.wind > 0.0 || self.barred(Guard::Ship) {
            return false;
        }
        let p = self.player;
        let path = std::mem::take(&mut self.flota.trail);
        let to = path.first().copied().unwrap_or(p);
        let k = &mut self.flota;
        k.wind = WIND;
        k.perks += 1;
        k.saved += 1;
        k.undone = (path, 0.0);
        self.player = to;
        self.invuln = self.invuln.max(1.2);
        // lo que había ahí y lo que te alcanzó, ya no está
        let near = move |q: Vec2| q.distance(to) < 44.0 || q.distance(p) < 26.0;
        self.erase_shots(Ramp::Gold, &near);
        self.saved_by(Guard::Ship, 1.0);
        self.slowmo = self.slowmo.max(0.45);
        self.flash = self.flash.max(0.3);
        for i in 0..3 {
            self.ring_fx(to, 70.0 + 50.0 * i as f32, 0.45, Ramp::Gold);
        }
        self.parts.burst(p, Ramp::Gold, 26, 130.0, 0.5);
        self.float_text(to + vec2(0.0, -20.0), "NO PASÓ NADA", Ramp::Gold);
        self.note("el reloj regresa");
        self.snd(Sfx::Tick);
        self.snd(Sfx::Reflect);
        true
    }

    /// ¿Está quieta? (Entonces su reloj anda a la mitad, y con él sus disparos.)
    pub fn clock_idles(&self) -> bool {
        self.run.form == Form::Minute && self.pvel.length() < 14.0
    }

    /// La plancha del frente y las llamas, antes de ver qué bala te llegó.
    pub fn form_guard(&mut self) {
        let p = self.player;
        let aim = self.aim;
        if self.run.form == Form::War && self.flota.plate <= 0.0 {
            let hit = self.ebullets.iter().position(|e| {
                let d = rot(e.pos - p, -aim);
                d.x > 4.0 && d.length() < 21.0 && d.y.abs() < 13.0
            });
            if let Some(i) = hit {
                let q = self.ebullets.swap_remove(i).pos;
                self.flota.plate = PLATE;
                self.flota.perks += 1;
                self.flota.saved += 1;
                self.flota.clang = 1.0;
                self.parts.burst(q, Ramp::Steel, 16, 150.0, 0.4);
                self.float_text(p + vec2(0.0, -20.0), "¡PLANCHA!", Ramp::Steel);
                self.shake = self.shake.max(2.5);
                self.snd(Sfx::ShieldBreak);
            }
        }
        // cada llama puede quemar una bala, y se gasta con ella
        if self.bullets.iter().any(|b| b.kind == Shot::Flame) {
            let mut burnt = Vec::new();
            for b in self
                .bullets
                .iter_mut()
                .filter(|b| b.kind == Shot::Flame && b.life > 0.0)
            {
                let r = b.kind.radius(b.age) + 2.0;
                if let Some(i) = self.ebullets.iter().position(|e| !e.drill && e.pos.distance(b.pos) < r) {
                    burnt.push(self.ebullets.swap_remove(i).pos);
                    b.life = 0.0;
                }
            }
            self.flota.saved += burnt.len() as u32;
            for q in burnt {
                self.parts.burst(q, Ramp::Fire, 4, 70.0, 0.25);
            }
        }
    }

    /// Papel y fuego: el golpe cuesta el doble, pero nunca es el último.
    pub fn form_burns(&self) -> bool {
        self.run.form == Form::Paper && self.cause == Some(Blow::Fire) && self.hull > 2
    }

    // ───────────────────────── cada cuadro ─────────────────────────

    pub fn update_form(&mut self, dt: f32) {
        let f = self.run.form;
        let p = self.player;
        let b = self.bounds;
        let mut k = std::mem::take(&mut self.flota);
        k.since += dt;
        k.obey -= dt;
        k.clang = (k.clang - dt * 3.0).max(0.0);
        if k.plate > 0.0 {
            k.plate -= dt;
            if k.plate <= 0.0 && f == Form::War {
                self.ring_fx(p, 60.0, 0.3, Ramp::Steel);
                self.snd(Sfx::Dock);
            }
        }
        // ── la MINUTERA: los segundos golpes, la cuerda y el rastro de por dónde pasaste ──
        k.wind = (k.wind - dt).max(0.0);
        k.undone.1 += dt;
        k.trail_t -= dt;
        if k.trail_t <= 0.0 {
            k.trail_t = 0.1;
            k.trail.push(p);
            let n = (REWIND * 10.0) as usize + 1;
            if k.trail.len() > n {
                let extra = k.trail.len() - n;
                k.trail.drain(..extra);
            }
        }
        let mut due = Vec::new();
        k.tocks.retain_mut(|c| {
            c.t -= dt;
            if c.t <= 0.0 {
                due.push(*c);
            }
            c.t > 0.0
        });
        for c in due {
            let was = std::mem::replace(&mut self.tool, c.tool);
            let hit = self.hit_at(c.pos, 8.0, c.dmg, self.ahead(Vec2::X));
            self.tool = was;
            self.parts.burst(c.pos, Ramp::Gold, if hit { 7 } else { 2 }, 90.0, 0.25);
            if hit {
                self.snd(Sfx::Tick);
            }
        }
        // ── el muro ──
        k.ink = (k.ink + INK_BACK * dt).min(INK);
        let nose = p + self.ahead(vec2(15.0, 0.0));
        let gone = nose - k.brush;
        if gone.length() > 5.0 {
            let across = rot(gone, -self.aim);
            if f == Form::Light && k.ink >= 1.0 && gone.length() < 60.0 && across.y.abs() > across.x.abs() {
                k.ink -= 1.0;
                k.wall.push(Brick { pos: nose, t: 0.0 });
            }
            k.brush = nose;
        }
        let ahead = self.ahead(Vec2::X);
        let dmg = self.run.damage * 1.6;
        let mut spent = Vec::new();
        k.wall.retain_mut(|w| {
            w.t += dt;
            w.pos += ahead * 58.0 * dt;
            if let Some(i) = self.ebullets.iter().position(|e| e.pos.distance(w.pos) < 5.5) {
                spent.push(self.ebullets.swap_remove(i).pos);
                return false;
            }
            w.t < 1.9
        });
        k.saved += spent.len() as u32;
        for q in spent {
            self.parts.burst(q, Ramp::Cyan, 7, 90.0, 0.3);
            self.snd(Sfx::Reflect);
        }
        let mut i = 0;
        while i < k.wall.len() {
            let q = k.wall[i].pos;
            if self.hit_at(q, 3.0, dmg, ahead) {
                self.parts.burst(q, Ramp::Cyan, 5, 80.0, 0.25);
                k.wall.swap_remove(i);
            } else {
                i += 1;
            }
        }
        // ── las grullas que trae la de papel: cada una se lleva una bala ──
        let mut i = 0;
        while i < k.birds.len() {
            let c = &mut k.birds[i];
            c.life -= dt;
            let prey = self
                .ebullets
                .iter()
                .enumerate()
                .min_by(|a, z| {
                    a.1.pos
                        .distance_squared(c.pos)
                        .total_cmp(&z.1.pos.distance_squared(c.pos))
                })
                .map(|(j, e)| (j, e.pos));
            let goal = prey.map_or(vec2(b.x + 60.0, c.pos.y - 30.0), |x| x.1);
            let want = dir_or(goal - c.pos, Vec2::X) * 340.0;
            c.vel += (want - c.vel) * (1.0 - (-8.0 * dt).exp());
            c.pos += c.vel * dt;
            let (at, dead) = (c.pos, c.life <= 0.0 || c.pos.x > b.x + 40.0);
            let caught = prey.filter(|(_, q)| q.distance(at) < 9.0);
            if let Some((j, _)) = caught {
                self.ebullets.swap_remove(j);
                self.parts.burst(at, Ramp::Steel, 8, 80.0, 0.4);
                self.snd(Sfx::Flick);
            }
            if dead || caught.is_some() {
                k.birds.swap_remove(i);
            } else {
                i += 1;
            }
        }
        // ── su agujero negro va aparte: necesita verse a sí mismo ──
        self.flota.pit = k.pit.take();
        self.update_pit(dt);
        k.pit = self.flota.pit.take();
        k.saved += std::mem::take(&mut self.flota.saved);
        // ── el barrido de luz ──
        if let Some(x0) = k.sweep {
            let x1 = x0 + 520.0 * dt;
            let aim = self.aim;
            let band = move |q: Vec2| {
                let u = rot(q - p, -aim).x;
                u >= x0 && u < x1
            };
            let near = move |q: Vec2| (rot(q - p, -aim).x - x1).abs() < 12.0;
            self.scorch(self.run.arms.pace() * 1.4, &band);
            self.erase_shots(Ramp::Cyan, &near);
            k.sweep = (x1 < b.length()).then_some(x1);
        }
        if let Some((g, t)) = k.show {
            let next = t + dt;
            k.show = (next < 1.3).then_some((g, next));
            self.make_entrance(g, t, next, &mut k);
        }
        self.flota = k;
    }

    // ───────────────────────── cambiar ─────────────────────────

    /// Sigues en `f`. La que traías se va con las demás.
    pub fn swap_to(&mut self, f: Form) {
        let was = self.run.form;
        self.flota.due = false;
        if f == was {
            return;
        }
        let p = self.player;
        // ir y venir a cada rato no sirve de escudo
        let fresh = self.flota.since > 20.0;
        self.run.form = f;
        // si traías la oscura con su agujero abierto, se va con ella
        self.flota.pit = None;
        self.run.swaps += 1;
        self.run.flown |= 1 << f as u16;
        set_hitbox(f.hit());
        let k = &mut self.flota;
        k.from = was;
        k.left_at = p;
        k.since = 0.0;
        k.plate = 0.0;
        k.ink = INK;
        k.brush = p;
        // (llega con su maniobra solo si hace rato que no cambias: ir y venir no es un arma)
        k.show = fresh.then_some((f, 0.0));
        self.invuln = self.invuln.max(if fresh { 2.0 } else { 0.6 });
        // los que te estaban estudiando ya no saben a quién miran
        for e in self.foes.iter_mut() {
            e.study.lose_track();
        }
        self.run.mind.reads.clear();
        if fresh {
            self.calm_down(0.8);
            self.slowmo = self.slowmo.max(0.35);
        }
        self.flash = self.flash.max(0.4);
        self.shake = self.shake.max(6.0);
        self.push_wave(p, 2.6, 400.0);
        for i in 0..3 {
            self.ring_fx(p, 120.0 + 80.0 * i as f32, 0.5, f.ramp());
        }
        self.parts.burst(p, f.ramp(), 60, 190.0, 0.7);
        self.snd(Sfx::Fusion);
        self.banner(f.name(), f.gun(), f.ramp());
        if f == Form::Own && self.tip.as_ref().is_some_and(|q| q.0 == "NO ES PARA SIEMPRE") {
            // ya volvió: el consejo sobra
            self.tip = None;
        }
        if was == Form::Own && self.run.flown.count_ones() < 3 {
            // las primeras veces, que sepa que no es para siempre
            let how = if self.pad.enabled {
                "EN LA PAUSA PUEDES VOLVER A TU NAVE"
            } else {
                "CON LA TECLA V VUELVES A TU NAVE"
            };
            self.tip = Some(("NO ES PARA SIEMPRE".into(), how.into(), 7.0));
        }
        self.run.mind.say(f.greeting());
        self.swap_heard(f);
        self.log(crate::retrato::Mark::Ship(f));
        self.note(&format!("cambia a {f:?}"));
    }

    /// Con qué llega cada una. `t0..t1`: el pedazo de la maniobra que cae en este cuadro.
    fn make_entrance(&mut self, f: Form, t0: f32, t1: f32, k: &mut Flota) {
        let mark = |x: f32| t1 >= x && t0 < x;
        let p = self.player;
        let b = self.bounds;
        let pace = self.run.arms.pace();
        match f {
            Form::Own if mark(0.12) => self.wave_from(p),
            Form::Night => {
                // once estrellas, una tras otra
                for i in 0..11 {
                    if mark(0.05 + 0.07 * i as f32) {
                        let x = b.x * (0.30 + 0.62 * ((i * 7 % 11) as f32 / 10.0));
                        let mut s = Bullet::new(vec2(x, 2.0), vec2(-50.0, 210.0), 3.0, pace * 0.15);
                        s.kind = Shot::Star;
                        s.tint = 3;
                        s.pierce = 1;
                        self.bullets.push(s);
                        self.parts.burst(vec2(x, 4.0), Ramp::Gold, 8, 90.0, 0.5);
                        self.snd(Sfx::Chime);
                    }
                }
            }
            Form::War => {
                // una pasada de bombas hacia adelante
                for i in 0..7 {
                    if mark(0.12 + 0.11 * i as f32) {
                        let c = p + self.ahead(vec2(56.0 + 50.0 * i as f32, 24.0 * (i as f32 * 1.9).sin()));
                        self.boom(c, 11.0, Ramp::Fire);
                        self.push_wave(c, 1.6, 300.0);
                        self.scorch(pace * 0.75, &|q| q.distance(c) < 40.0);
                        self.erase_shots(Ramp::Fire, &|q| q.distance(c) < 40.0);
                        self.shake = self.shake.max(5.0);
                    }
                }
            }
            Form::Dino if mark(0.10) => {
                // un rugido: lo que venía de frente se deshace, y a ellos los echa para atrás
                self.snd(Sfx::Roar);
                self.shake = self.shake.max(12.0);
                self.push_wave(p, 4.6, 480.0);
                let aim = self.aim;
                let cone = move |q: Vec2| {
                    let d = rot(q - p, -aim);
                    d.length() < 260.0 && d.y.atan2(d.x).abs() < 0.95
                };
                self.erase_shots(Ramp::Fire, &cone);
                self.scorch(pace * 1.2, &cone);
                let push = self.ahead(vec2(150.0, 0.0));
                for e in self
                    .foes
                    .iter_mut()
                    .filter(|e| e.role == Role::Grunt && cone(e.ship.pos))
                {
                    e.ship.vel += push / (1.0 + e.ship.stats.mass * 0.02);
                }
                for i in 0..46 {
                    let a = aim + gen_range(-0.9, 0.9);
                    let v = Vec2::from_angle(a) * gen_range(160.0, 460.0);
                    self.parts
                        .spark(p + v * 0.03, v, 0.7, 1.4, Ramp::Fire, 1 + (i % 3 == 0) as u8, true);
                }
            }
            Form::Throne => {
                for i in 0..3 {
                    if mark(0.10 + 0.26 * i as f32) {
                        let n = 26;
                        for j in 0..n {
                            let a = (j as f32 + 0.5 * (i % 2) as f32) / n as f32 * TAU;
                            let d = Vec2::from_angle(a);
                            let mut s = Bullet::new(p + d * 14.0, d * 190.0, 2.6, pace * 0.13);
                            s.kind = Shot::Royal;
                            s.tint = 7;
                            self.bullets.push(s);
                        }
                        self.erase_shots(Ramp::Gold, &|q| q.distance(p) < 60.0);
                        self.ring_fx(p, 240.0, 0.5, Ramp::Gold);
                        self.shake = self.shake.max(6.0);
                        self.snd(Sfx::Bell);
                    }
                }
            }
            Form::Paper if mark(0.08) => {
                for i in 0..18 {
                    let a = i as f32 / 18.0 * TAU;
                    let d = Vec2::from_angle(a);
                    k.birds.push(Bird {
                        pos: p + d * 10.0,
                        vel: d * gen_range(170.0, 260.0),
                        life: 3.0,
                    });
                }
                self.snd(Sfx::Whoosh);
            }
            Form::Eclipse if mark(0.10) => {
                // todo lo que venía hacia ti cae en ella
                for e in std::mem::take(&mut self.ebullets) {
                    let d = p - e.pos;
                    self.parts.spark(e.pos, d * 1.9, 0.5, 0.0, Ramp::Fire, 1, true);
                }
                self.fx.phase(p);
                self.shake = self.shake.max(11.0);
                self.push_wave(p, 4.4, 440.0);
                self.snd(Sfx::Collapse);
            }
            Form::Light if mark(0.10) => {
                k.sweep = Some(8.0);
                self.snd(Sfx::LanceFire);
            }
            Form::Minute if mark(0.10) && self.can_walk() => {
                k.walk = WALK;
                k.walk_k = 1.0;
                self.float_text(p + vec2(0.0, -34.0), "SI TE QUEDAS QUIETO, TODO SE DETIENE", Ramp::Gold);
                self.snd(Sfx::Tick);
                for i in 0..3 {
                    self.ring_fx(p, 90.0 + 70.0 * i as f32, 0.6, Ramp::Gold);
                }
            }
            _ => {}
        }
    }

    // ───────────────────────── su Pulso ─────────────────────────

    /// El Pulso de cada una: la onda de siempre y, encima, lo suyo (la misma maniobra con la que
    /// llega). Devuelve cómo se llama. La tuya y la oscura no pasan por aquí.
    pub fn form_pulse(&mut self) -> Option<&'static str> {
        let f = self.run.form;
        let name = f.pulse_name()?;
        match f {
            Form::Throne => self.decree(),
            _ => self.flota.show = Some((f, 0.0)),
        }
        Some(name)
    }

    /// ¿Puede caminar el tiempo contigo? (En su propia realidad ya lo hace; y entre dos, los relojes
    /// de los dos mundos tienen que ir juntos.)
    fn can_walk(&self) -> bool {
        !self.duo_on() && !self.rift.is(crate::grieta::World::Still)
    }

    /// El decreto de la MAJESTAD: lo que venía hacia ti cambia de bando, y sale un anillo suyo.
    fn decree(&mut self) {
        let p = self.player;
        let pace = self.run.arms.pace();
        let near = self.missile_targets();
        let mut turned = Vec::new();
        self.ebullets.retain(|e| {
            let take = turned.len() < 70 && !e.drill && e.pos.distance(p) < 190.0;
            if take {
                turned.push((e.pos, e.vel));
            }
            !take
        });
        let royal = |pos: Vec2, vel: Vec2, dmg: f32| {
            let mut s = Bullet::new(pos, vel, 2.6, dmg);
            s.kind = Shot::Royal;
            s.tint = 7;
            s
        };
        for (q, v) in turned {
            // de vuelta, contra el que quede más cerca
            let to = near
                .iter()
                .min_by(|a, c| a.distance_squared(q).total_cmp(&c.distance_squared(q)));
            let d = to.map_or(-dir_or(v, Vec2::X), |t| dir_or(*t - q, Vec2::X));
            self.bullets.push(royal(q, d * 210.0, pace * 0.10));
            self.parts.burst(q, Ramp::Gold, 2, 60.0, 0.25);
        }
        let n = 26;
        for j in 0..n {
            let d = Vec2::from_angle(j as f32 / n as f32 * TAU);
            self.bullets.push(royal(p + d * 14.0, d * 190.0, pace * 0.13));
        }
        self.ring_fx(p, 240.0, 0.5, Ramp::Gold);
        self.shake = self.shake.max(6.0);
        self.snd(Sfx::Bell);
    }

    /// Con el Pulso de la MINUTERA el tiempo camina contigo unos segundos, como en su realidad:
    /// lo que te mueves, y casi nada si te quedas quieto.
    pub fn walk_tempo(&mut self, real_dt: f32) -> f32 {
        if self.flota.walk <= 0.0 {
            return 1.0;
        }
        let moved = self.orden.arrastre.length() / real_dt.max(0.004);
        let keys = if self.orden.dir != Vec2::ZERO { 150.0 } else { 0.0 };
        let want = (moved.max(keys) / 105.0).clamp(0.04, 1.0);
        let k = &mut self.flota;
        k.walk -= real_dt;
        // arranca de golpe y frena suave, igual que allá
        let rate = if want > k.walk_k { 22.0 } else { 9.0 };
        k.walk_k += (want - k.walk_k) * (1.0 - (-rate * real_dt).exp());
        if k.walk <= 0.0 {
            k.walk_k = 1.0;
            let p = self.player;
            self.ring_fx(p, 160.0, 0.4, Ramp::Gold);
            self.snd(Sfx::Tick);
            return 1.0;
        }
        k.walk_k
    }

    // ───────────────────────── verla ─────────────────────────

    /// ¿En vuelo se pinta con su propio molde? (La tuya sale del atlas, como siempre.)
    pub fn draw_form(&self, mats: &Mats, tint: Color) -> bool {
        let f = self.run.form;
        let k = &self.flota;
        let u = (k.since / MORPH).clamp(0.0, 1.0);
        let t = self.time;
        let h = self.heading();
        if u < 1.0 {
            // la que se va: hacia atrás, deshaciéndose
            let back = k.left_at - self.ahead(vec2(120.0 * u * u, 0.0)) - vec2(0.0, 26.0 * u);
            let state = vec4(0.0, 0.15 + 0.85 * u, 0.0, 1.0);
            paint_ship(
                &mats.beasts,
                k.from,
                back,
                h,
                k.from.size(),
                0.0,
                vec4(0.0, 0.0, 1.0, 0.0),
                state,
                t,
            );
        }
        let near = 1.0 + 0.95 * k.big;
        if let Some(gone) = k.torn {
            // el Corazón te la está arrancando: debajo aparece la tuya
            let g = self.ship_scale() * near;
            let look = vec4(0.0, 0.0, 0.2, 0.0);
            let own = vec4(0.0, 1.0 - gone, 0.0, 1.0);
            paint_ship(&mats.beasts, Form::Own, self.player, h, g, 0.0, look, own, t);
            if gone < 1.0 {
                let j = rand_dir() * 1.6 * gone;
                let state = vec4(1.0 - gone, gone, 0.0, 1.0);
                paint_ship(&mats.beasts, f, self.player + j, h, g * f.size(), 0.0, look, state, t);
            }
            return true;
        }
        if f == Form::Own && u >= 1.0 && k.big <= 0.0 {
            return false;
        }
        let g = f.size() * (1.0 + 0.5 * (1.0 - u) * (1.0 - u)) * self.ship_scale() * near;
        let speed = rot(self.pvel, -self.aim).x;
        let look = vec4(
            0.8 * (1.0 - u),
            0.0,
            0.35 + (speed * 0.003).clamp(-0.2, 0.5),
            (self.pulse >= 1.0) as u8 as f32 * 0.4,
        );
        let state = vec4(0.4, 1.0 - u, 0.0, tint.a);
        paint_ship(&mats.beasts, f, self.player, h, g, self.bank * 2.0, look, state, t);
        true
    }

    /// El punto que recibe daño, del tamaño que de verdad tiene.
    pub fn draw_hit_point(&self) {
        let p = self.player.floor();
        match self.run.form.hit() {
            r if r < 1.6 => {
                draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, pal(26));
                draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, pal(26));
                draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
            }
            r if r < 2.6 => {
                draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, pal(26));
                draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
            }
            r => {
                let k = r.round();
                draw_rectangle(p.x - k + 1.0, p.y - k, 2.0 * k - 1.0, 2.0 * k + 1.0, pal(25));
                draw_rectangle(p.x - k, p.y - k + 1.0, 2.0 * k + 1.0, 2.0 * k - 1.0, pal(25));
                let k = k - 1.0;
                draw_rectangle(p.x - k + 1.0, p.y - k, 2.0 * k - 1.0, 2.0 * k + 1.0, pal(26));
                draw_rectangle(p.x - k, p.y - k + 1.0, 2.0 * k + 1.0, 2.0 * k - 1.0, pal(26));
                draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, WHITE);
                draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, WHITE);
            }
        }
    }

    /// Lo que la acompaña: la plancha, el muro, las grullas y el barrido.
    pub fn draw_form_things(&self, atlas: &Atlas, mats: &Mats) {
        self.draw_flames(mats);
        let k = &self.flota;
        let t = self.time;
        let p = self.player;
        let aim = self.aim;
        if self.run.form == Form::War && self.alive {
            // un arco de fierro delante de la hélice; roto, solo queda la marca
            let ready = k.plate <= 0.0;
            let n = 11;
            let fill = 1.0 - k.plate / PLATE;
            for i in 0..n {
                let f = i as f32 / (n - 1) as f32;
                let a = (f - 0.5) * 1.35;
                let q = p + self.ahead(Vec2::from_angle(a) * vec2(17.0, 15.0));
                let glint = ((t * 0.7).fract() * 1.6 - 0.3 - f).abs() < 0.08;
                if ready {
                    let c = if glint { WHITE } else { pal(21) };
                    disc(q, 2.0, pal(25));
                    draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, c);
                } else if k.clang > 0.0 {
                    let q = q + self.ahead(Vec2::from_angle(a)) * 20.0 * (1.0 - k.clang);
                    draw_rectangle(q.x.floor(), q.y.floor(), 2.0, 2.0, alpha(pal(19), k.clang));
                } else if f <= fill {
                    draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, alpha(pal(22), 0.8));
                }
            }
        }
        if k.walk > 0.0 && self.alive {
            // las doce marcas de su reloj: las que quedan encendidas son los segundos que faltan
            let gold = Form::Minute.coat();
            let left = k.walk / WALK;
            ring(p, 22.0, alpha(gold, 0.30));
            for i in 0..12 {
                let u = i as f32 / 12.0;
                let d = Vec2::from_angle(u * TAU - PI * 0.5);
                let on = u < left;
                let (r0, r1) = if i % 3 == 0 { (24.0, 31.0) } else { (26.0, 30.0) };
                let c = alpha(if on { WHITE } else { gold }, if on { 1.0 } else { 0.42 });
                line(p + d * r0, p + d * r1, if on { 2.0 } else { 1.0 }, c);
            }
            let hand = Vec2::from_angle(left * TAU - PI * 0.5);
            line(p + hand * 9.0, p + hand * 22.0, 2.0, alpha(gold, 0.9));
            line(p + hand * 9.0, p + hand * 22.0, 1.0, WHITE);
        }
        for c in &k.tocks {
            // un relojito que se va cerrando sobre la hora
            let u = (c.t / ECHO).clamp(0.0, 1.0);
            let q = c.pos.floor();
            let gold = Form::Minute.coat();
            ring(q, 3.0 + 4.0 * u, alpha(gold, 0.75 - 0.35 * u));
            let hand = Vec2::from_angle(-PI * 0.5 - u * TAU) * 4.0;
            line(q, q + hand, 1.0, alpha(WHITE, 0.9));
            draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
        }
        if k.undone.1 < 0.6 && k.undone.0.len() > 1 {
            // el camino que el reloj desanduvo
            let u = 1.0 - k.undone.1 / 0.6;
            let gold = Form::Minute.coat();
            for (i, w) in k.undone.0.windows(2).enumerate() {
                if i % 2 == 0 {
                    line(w[0], w[1], 1.0, alpha(gold, 0.8 * u));
                }
            }
            for (i, q) in k.undone.0.iter().enumerate().filter(|x| x.0 % 5 == 0) {
                ring(
                    *q,
                    5.0 + 4.0 * (1.0 - u),
                    alpha(gold, 0.5 * u * (0.4 + 0.6 * i as f32 / 20.0)),
                );
            }
        }
        for w in &k.wall {
            let left = ((1.9 - w.t) / 0.4).clamp(0.0, 1.0);
            let q = w.pos.floor();
            let c = Form::Light.coat();
            let side = self.ahead(Vec2::Y);
            line(q - side * 4.0, q + side * 4.0, 5.0, alpha(pal(17), 0.40 * left));
            line(q - side * 4.0, q + side * 4.0, 3.0, alpha(pal(18), 0.85 * left));
            line(
                q - side * 4.0,
                q + side * 4.0,
                1.0,
                alpha(if (t * 9.0 + q.y * 0.1).fract() < 0.3 { c } else { WHITE }, left),
            );
        }
        for c in &k.birds {
            // aletea: a ratos se ve de canto
            let a = c.vel.to_angle();
            let w = 0.42 + 0.10 * (t * 21.0 + c.life * 9.0).sin();
            atlas.draw_big(Form::Paper.hull(), c.pos, a, w, WHITE);
        }
        if let Some(x) = k.sweep {
            let far = self.bounds.length();
            let c = p + self.ahead(vec2(x, 0.0));
            let side = self.ahead(Vec2::Y);
            for i in 0..9 {
                let q = c - self.ahead(vec2(4.0 * i as f32, 0.0));
                let a = 0.55 * (1.0 - i as f32 / 9.0);
                line(q - side * far, q + side * far, 4.0, alpha(pal(18), a));
            }
            line(c - side * far, c + side * far, 3.0, Form::Light.coat());
            line(c - side * far, c + side * far, 1.0, WHITE);
        }
        if let Some((Form::Dino, u)) = k.show {
            // el rugido se ve: arcos que se abren
            for i in 0..4 {
                let r = 40.0 + 420.0 * (u - 0.08 - 0.07 * i as f32).max(0.0);
                if !(42.0..=330.0).contains(&r) {
                    continue;
                }
                let a0 = 0.95 * (1.0 - r / 700.0);
                let mut prev = None;
                for j in 0..=18 {
                    let a = aim + a0 * (j as f32 / 9.0 - 1.0);
                    let wob = 5.0 * (j as f32 * 2.4 + t * 40.0).sin();
                    let q = p + Vec2::from_angle(a) * (r + wob);
                    if let Some(z) = prev {
                        line(z, q, 2.0, alpha(pal(10), 0.8 * (1.0 - r / 340.0)));
                    }
                    prev = Some(q);
                }
            }
        }
    }

    /// Las bocas de donde sale fuego: tu nave, su gemela y la de la escuadra.
    fn nozzles(&self) -> Vec<Vec2> {
        let mut v = Vec::new();
        if self.run.form == Form::Dino {
            v.push(self.player + self.ahead(vec2(12.0, 0.0)));
            if self.temp(Boost::Twin) {
                v.push(self.twin_pos() + Vec2::from_angle(self.twin_aim()) * 12.0);
            }
        }
        v.extend(self.squad_mouth());
        v
    }

    /// El fuego de la RAPTORA: cada llamarada unida con la que salió después, hasta la boca.
    fn draw_flames(&self, mats: &Mats) {
        const LINK: f32 = 44.0;
        // un hilo por cada boca, de la más vieja a la más nueva
        let mut jets: Vec<Vec<Vec4>> = Vec::new();
        let mut blow = Vec2::ZERO;
        let mut n = 0;
        for b in self.bullets.iter().filter(|b| b.kind == Shot::Flame) {
            let hot = (1.0 - b.age / BREATH).clamp(0.01, 1.0);
            let q = vec4(b.pos.x, b.pos.y, b.kind.radius(b.age), hot);
            blow += b.vel;
            n += 1;
            let near = jets
                .iter_mut()
                .filter_map(|j| {
                    let z = *j.last()?;
                    let d = z.truncate().truncate().distance(b.pos);
                    (d < LINK && z.w < hot).then_some((d, j))
                })
                .min_by(|a, c| a.0.total_cmp(&c.0));
            match near {
                Some((_, j)) => j.push(q),
                None => jets.push(vec![q]),
            }
        }
        if n == 0 {
            return;
        }
        for m in self.nozzles() {
            if let Some(j) = jets
                .iter_mut()
                .filter(|j| j.last().is_some_and(|z| vec2(z.x, z.y).distance(m) < LINK))
                .max_by(|a, c| a[a.len() - 1].w.total_cmp(&c[c.len() - 1].w))
            {
                j.push(vec4(m.x, m.y, 1.8, 1.0));
            }
        }
        // caben 28 puntos: si son más, se salta algunos
        let all: usize = jets.iter().map(|j| j.len()).sum();
        let skip = all.div_ceil(28).max(1);
        let mut pts: Vec<Vec4> = Vec::new();
        for j in &jets {
            for (i, q) in j.iter().enumerate() {
                let end = i == 0 || i + 1 == j.len();
                if (i % skip == 0 || end) && pts.len() < 28 {
                    pts.push(vec4(q.x, q.y, q.z, if i == 0 { -q.w } else { q.w }));
                }
            }
        }
        let (mut lo, mut hi) = (Vec2::splat(1e6), Vec2::splat(-1e6));
        for q in &pts {
            lo = lo.min(vec2(q.x, q.y) - q.z * 1.6 - 9.0);
            hi = hi.max(vec2(q.x, q.y) + q.z * 1.6 + 9.0);
        }
        let (lo, hi) = (lo.floor(), hi.ceil());
        let mut pose = Pose::new(hi - lo, Vec2::ZERO, self.time);
        let d = dir_or(blow, self.ahead(Vec2::X));
        pose.p[0] = vec4(pts.len() as f32, d.x, d.y, self.ink());
        for (a, c) in pose.pts.iter_mut().zip(&pts) {
            *a = vec4(c.x - lo.x, c.y - lo.y, c.z, c.w);
        }
        mats.beasts.draw(&mats.beasts.flame, lo, &pose);
        gl_use_default_material();
    }

    /// Una bala de las que no son como las de siempre.
    pub fn draw_shot(&self, b: &Bullet) {
        let t = self.time;
        let d = dir_or(b.vel, Vec2::X);
        let p = b.pos;
        let q = p.floor();
        // en el mundo de tinta el rojo es peligro: lo tuyo va en negro
        let inked = self.ink() > 0.5;
        let k = |c: Color| if inked { gray(c) } else { c };
        match b.kind {
            Shot::Star => {
                line(p - d * 10.0, p, 1.0, alpha(k(pal(28)), 0.8));
                line(p - d * 5.0, p, 1.0, k(pal(10)));
                let s = if (t * 12.0 + p.x * 0.3).fract() < 0.5 { 3.0 } else { 2.0 };
                draw_rectangle(q.x - s, q.y, 2.0 * s + 1.0, 1.0, k(pal(11)));
                draw_rectangle(q.x, q.y - s, 1.0, 2.0 * s + 1.0, k(pal(11)));
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, WHITE);
            }
            Shot::Shell => {
                line(p - d * 4.0, p + d * 3.0, 5.0, k(pal(25)));
                line(p - d * 3.0, p + d * 2.0, 3.0, k(pal(30)));
                line(p - d * 3.0, p - d * 2.0, 3.0, k(pal(7)));
                line(p, p + d * 2.0, 1.0, WHITE);
                if (t * 30.0).fract() < 0.6 {
                    line(p - d * 8.0, p - d * 4.0, 2.0, k(pal(9)));
                }
            }
            // se pintan todas juntas, en un solo chorro
            Shot::Flame => return,
            Shot::Royal => {
                // el halo celeste es de los tuyos: que no se confundan con las de ellos
                disc(p, 3.0, k(pal(17)));
                disc(p, 2.0, k(pal(18)));
                draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, k(pal(10)));
                let up = (t * 10.0 + p.x * 0.2).fract() < 0.5;
                draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
                if up {
                    draw_rectangle(q.x - 1.0, q.y - 1.0, 1.0, 1.0, WHITE);
                }
            }
            Shot::Dart => {
                line(p - d * 9.0, p - d * 3.0, 1.0, alpha(k(pal(20)), 0.45));
                let n = vec2(-d.y, d.x);
                draw_triangle(p + d * 5.0, p - d * 4.0 + n * 3.5, p - d * 2.0, k(pal(19)));
                draw_triangle(p + d * 5.0, p - d * 4.0 - n * 3.5, p - d * 2.0, k(pal(21)));
            }
            Shot::Ray => {
                let far = 28.0f32.min(b.age * b.vel.length());
                let ray = |a: Vec2, z: Vec2, c: Color| {
                    line(a, z, 3.0, alpha(c, 0.55));
                    line(a, z, 1.0, WHITE);
                };
                match b.bend {
                    Some((c, was)) => {
                        // lo que todavía no pasa la esquina sigue por el otro lado
                        let l = c.distance(p);
                        let pink = k(Form::Light.coat());
                        if l < far {
                            ray(c - was * (far - l), c, k(pal(18)));
                            ray(c, p, pink);
                            disc(c, 3.0, alpha(pink, 0.8));
                            draw_rectangle(c.x.floor(), c.y.floor(), 1.0, 1.0, WHITE);
                        } else {
                            ray(p - d * far, p, pink);
                        }
                    }
                    None => ray(p - d * far, p, k(pal(18))),
                }
            }
            Shot::Hand => {
                // una aguja de acero pavonado con la punta de latón
                let n = vec2(-d.y, d.x);
                line(p - d * 9.0, p + d * 2.0, 1.0, k(Color::new(0.56, 0.80, 0.96, 0.95)));
                draw_triangle(
                    p + d * 5.0,
                    p + d * 1.0 + n * 2.0,
                    p + d * 1.0 - n * 2.0,
                    k(Form::Minute.coat()),
                );
                draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
            }
            Shot::Helix => {
                // un pedazo de luz con el centro hueco
                line(p - d * 8.0, p, 3.0, k(Color::new(0.63, 0.18, 0.28, 0.55)));
                line(p - d * 5.0, p, 1.0, k(Color::new(1.0, 0.72, 0.36, 0.95)));
                disc(p, 2.6, k(Color::new(1.0, 0.72, 0.36, 1.0)));
                draw_rectangle(q.x, q.y - 1.0, 1.0, 3.0, k(pal(25)));
                draw_rectangle(q.x - 1.0, q.y, 3.0, 1.0, k(pal(25)));
            }
            Shot::Plain => {}
        }
        if b.crit {
            // golpe crítico: una punta roja
            draw_rectangle(
                q.x + (d.x * 3.0).round(),
                q.y + (d.y * 3.0).round(),
                2.0,
                2.0,
                k(pal(8)),
            );
        }
    }

    /// Lo que alumbra.
    pub fn form_lights(&self, v: &mut Vec<Light>) {
        let mut put = |pos: Vec2, radius: f32, c: Color, intensity: f32| {
            v.push(Light {
                pos,
                z: 22.0,
                radius,
                color: vec3(c.r, c.g, c.b),
                intensity,
            });
        };
        let f = self.run.form;
        if f != Form::Own && self.alive {
            put(self.player, 60.0, f.coat(), 0.34);
        }
        // las llamas, de a una luz por cada montón
        let mut n = 0;
        let mut c = Vec2::ZERO;
        for b in self.bullets.iter().filter(|b| b.kind == Shot::Flame) {
            c += b.pos;
            n += 1;
        }
        if n > 1 {
            put(
                c / n as f32,
                90.0,
                Color::new(1.0, 0.55, 0.2, 1.0),
                0.5 + 0.05 * n.min(14) as f32,
            );
        }
        if self.flota.sweep.is_some() {
            put(self.player, 260.0, pal(18), 1.4);
        }
    }

    /// Cómo va su ventaja, en palabras y de 0 a 1.
    fn form_note(&self) -> (String, Option<f32>) {
        let k = &self.flota;
        match self.run.form {
            Form::Night => (format!("DESEO {}/{WISH}", k.wish), Some(k.wish as f32 / WISH as f32)),
            Form::War if k.plate <= 0.0 => ("PLANCHA LISTA".into(), Some(1.0)),
            Form::War => ("PLANCHA".into(), Some(1.0 - k.plate / PLATE)),
            Form::Dino => (format!("HAMBRE {}/{MEAL}", k.meal), Some(k.meal as f32 / MEAL as f32)),
            Form::Light => ("MURO".into(), Some(k.ink / INK)),
            Form::Minute if k.wind <= 0.0 => ("CUERDA LISTA".into(), Some(1.0)),
            Form::Minute => ("CUERDA".into(), Some(1.0 - k.wind / WIND)),
            Form::Eclipse => {
                let (n, all) = (self.run.abuse, crate::eclipse::LIMIT);
                (settled(format!("    {n:.0}/{all:.0} S")), Some(n / all))
            }
            _ => (String::new(), None),
        }
    }

    /// Lo que mide de ancho esa placa.
    pub fn form_plate_w(&self, txt: &Txt) -> f32 {
        if self.run.form == Form::Own {
            return 0.0;
        }
        let (label, _) = self.form_note();
        (txt.width(self.run.form.name(), 8) + 6.0 + txt.width(&label, 8)).max(62.0)
    }

    /// Junto al Pulso: cuál traes y cómo va su ventaja.
    pub fn draw_form_plate(&self, txt: &Txt, mats: &Mats, x: f32, y: f32) {
        let f = self.run.form;
        if f == Form::Own {
            return;
        }
        let (label, fill) = self.form_note();
        let c = f.coat();
        gl_use_material(&mats.text_ui);
        txt.draw(f.name(), x, y, 8, c);
        let w = txt.width(f.name(), 8);
        if !label.is_empty() {
            txt.draw(&label, x + w + 6.0, y, 8, pal(21));
        }
        gl_use_material(&mats.ui);
        let mut c = c;
        if f == Form::Eclipse {
            // cuánto lleva contado el Corazón
            let hot = crate::eclipse::too_much(self.run.abuse);
            self.draw_count_eye(vec2(x + w + 6.0, y - 6.0), hot);
            c = if hot { pal(8) } else { pal(29) };
        }
        if let Some(u) = fill {
            draw_rectangle(x, y + 2.0, 62.0, 2.0, pal(24));
            draw_rectangle(x, y + 2.0, (62.0 * u.clamp(0.0, 1.0)).round(), 2.0, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_nave_es_distinta() {
        for (i, f) in FORMS.into_iter().enumerate() {
            assert_eq!(f as usize, i);
            assert_eq!(Form::from_id(i as u8), f);
            assert!(FORMS[..i].iter().all(|g| g.name() != f.name() && g.gun() != f.gun()));
            assert!(f.stats().iter().all(|s| (1..=5).contains(s)));
        }
        // un número raro que llegue por la red no rompe nada
        assert_eq!(Form::from_id(200), Form::Own);
    }

    /// En inglés cabe y se entiende (`cargo test -- --nocapture lo_que_dicen` lo muestra).
    #[test]
    fn lo_que_dicen_en_ingles() {
        crate::idioma::set_lang(crate::idioma::Lang::En);
        for f in FORMS {
            for s in [
                f.name(),
                f.world(),
                f.tale(),
                f.gun(),
                f.perk(),
                f.flaw(),
                f.good(),
                f.greeting(),
            ] {
                let en = crate::idioma::tr(s).to_string();
                println!("{s}  >  {en}");
                // ECLIPSE se escribe igual en los dos
                assert!((en != s || s == "ECLIPSE") && en.is_ascii(), "{s} > {en}");
            }
        }
        crate::idioma::set_lang(crate::idioma::Lang::Es);
    }

    /// El tamaño es de verdad: la más grande recibe más, la más chica menos.
    #[test]
    fn el_tamano_se_paga() {
        let by = |f: Form| (f.hit(), f.stats()[2]);
        let mut v: Vec<(f32, u8)> = FORMS.iter().map(|f| by(*f)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(v.windows(2).all(|w| w[0].1 <= w[1].1), "{v:?}");
        assert_eq!(v[0], by(Form::Paper));
        assert_eq!(v[8], by(Form::Throne));
        assert!(FORMS.iter().all(|f| f.graze() > f.hit() + 6.0));
    }

    /// Los textos dicen los números que de verdad usa el juego.
    #[test]
    fn los_textos_no_mienten() {
        assert!(Form::Night.perk().contains(&WISH.to_string()));
        assert!(Form::Dino.perk().contains(&MEAL.to_string()));
        assert!(Form::Minute.perk().contains(&format!("{WIND:.0}")));
        assert!(Form::Minute.perk().contains(&format!("{REWIND:.0} SEGUNDOS")));
    }

    #[test]
    fn la_llama_crece_y_lo_demas_no() {
        assert!(Shot::Flame.radius(0.4) > Shot::Flame.radius(0.0) + 4.0);
        assert_eq!(Shot::Shell.radius(1.0), Shot::Shell.radius(0.0));
        assert!((aimed(0) - 1.0).abs() < 1e-6 && aimed(9) == aimed(5));
    }
}
