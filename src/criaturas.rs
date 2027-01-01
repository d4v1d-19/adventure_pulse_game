//! Criaturas grandes, dibujadas píxel por píxel.
//!
//! Cada una es una cuenta en la tarjeta de video (`assets/criaturas/*.glsl`): músculos que se unen,
//! escamas, tramado y luz. Aquí solo se les dice cómo están paradas en este cuadro.

use crate::carga::Meter;
use crate::gfx::*;
use macroquad::miniquad::PipelineParams;
use macroquad::prelude::*;
use std::cell::Cell;

macro_rules! beast {
    ($file:literal) => {
        concat!(
            include_str!("../assets/criaturas/comun.glsl"),
            "#define main figura\n#define uv here\n",
            include_str!(concat!("../assets/criaturas/", $file, ".glsl")),
            "\n#undef main\n#undef uv\n",
            include_str!("../assets/criaturas/recorte.glsl")
        )
    };
}

pub const LINKS: usize = 28;

/// Los moldes, uno por criatura.
pub struct Beasts {
    pub rex: Material,
    pub ptero: Material,
    pub trike: Material,
    pub volkan: Material,
    /// Un chorro de lava.
    pub jet: Material,
    pub hydra: Material,
    pub dragon: Material,
    /// Enredaderas, nervios y la semilla de Gea.
    pub root: Material,
    /// Cristales tallados: el Prisma, sus pedazos y los muros.
    pub prism: Material,
    /// El reflector, con la sombra de cada muro.
    pub glare: Material,
    /// El ave de fuego, y las alas que le presta a tu nave.
    pub fenix: Material,
    /// Un frente de fuego que crece.
    pub wave: Material,
    /// Un agujero negro de bolsillo.
    pub pit: Material,
    /// Tu nave de cerca, y su reverso.
    pub ship: Material,
    /// Tus otras versiones, y el mundo de papel de una de ellas.
    pub fleet: Material,
    pub paper: Material,
    /// El chorro de fuego de la RAPTORA.
    pub flame: Material,
    /// El Corazón, con su ojo.
    pub heart: Material,
    /// Los jefes de siempre: la Excavadora, la Medusa, el Núcleo y el Leviatán.
    pub digger: Material,
    pub jelly: Material,
    pub eye: Material,
    pub serpent: Material,
    /// La ballena de Talasa.
    pub whale: Material,
    /// Piezas de las naves gigantes que quedaron enterradas.
    pub ruin: Material,
    /// Donde la lava choca con el agua hirviendo.
    pub clash: Material,
    /// El mar de adelante, que tapa los pies de los gigantes.
    pub tide: Material,
    /// Para las entradas: la roca que revienta y la puerta que se abre.
    pub asteroid: Material,
    pub gate: Material,
    /// Los definitivos: el campo de voces de la Medusa y el túnel de la Excavadora.
    pub choir: Material,
    pub tunnel: Material,
    /// La balanza del Corazón.
    pub scale: Material,
    /// El ojo que abre en el cielo para sacar lo que llama.
    pub door: Material,
    white: Texture2D,
    /// Roca y escamas talladas de una vez (`piel.png`): relieve, distancia a la orilla y número de
    /// cada laja. Los moldes solo guardan su número, así que hay que tenerla viva aquí.
    _skin: Texture2D,
    /// Franja a la que se recorta todo lo que se dibuje: (arriba, abajo, pendiente), con las orillas
    /// medidas en x = 0.
    pub band: Cell<Option<Vec3>>,
    /// Orilla derecha a la que se recorta todo: (x en el mundo, 1 si se ve a su derecha, -1 si a su
    /// izquierda). Es el borde de una grieta que va pasando.
    pub cut: Cell<Option<Vec2>>,
    /// Un círculo del mundo (x, y, radio): afuera de él no se dibuja nada.
    pub lens: Cell<Option<Vec3>>,
    /// La luz del lugar donde están: (color, cuánto pinta).
    pub air: Cell<Vec4>,
    /// Lo podrido: (cuánto, latido, dibujo, sacudida). Lo que se dibuje mientras está puesto es del
    /// Corazón (`invoca.rs`).
    pub sick: Cell<Vec4>,
}

/// Una pose.
#[derive(Clone, Copy)]
pub struct Pose {
    /// Tamaño del cuadro y dónde cae adentro el centro de la criatura.
    pub size: Vec2,
    pub org: Vec2,
    pub time: f32,
    pub p: [Vec4; 3],
    /// Puntos de sus cadenas, si tiene.
    pub pts: [Vec4; LINKS],
}

impl Pose {
    pub fn new(size: Vec2, org: Vec2, time: f32) -> Pose {
        Pose {
            size,
            org,
            time,
            p: [Vec4::ZERO; 3],
            pts: [Vec4::ZERO; LINKS],
        }
    }
}

impl Beasts {
    pub async fn load(blend: PipelineParams, meter: &mut Meter<'_>) -> Beasts {
        let skin =
            Texture2D::from_file_with_format(include_bytes!("../assets/criaturas/piel.png"), Some(ImageFormat::Png));
        skin.set_filter(FilterMode::Nearest);
        let make = |src: &'static str, tex: &[&str]| {
            use UniformType::*;
            make_material(
                src,
                vec![
                    UniformDesc::new("size", Float2),
                    UniformDesc::new("org", Float2),
                    UniformDesc::new("time", Float1),
                    UniformDesc::new("clip", Float4),
                    UniformDesc::new("cut", Float2),
                    UniformDesc::new("air", Float4),
                    UniformDesc::new("sick", Float4),
                    UniformDesc::new("p0", Float4),
                    UniformDesc::new("p1", Float4),
                    UniformDesc::new("p2", Float4),
                    UniformDesc::new("pts", Float4).array(LINKS),
                ],
                tex,
                blend,
            )
        };
        macro_rules! go {
            ($src:expr) => {{
                meter.step().await;
                make($src, &[])
            }};
            ($src:expr, $skin:expr) => {{
                meter.step().await;
                let m = make($src, &["Skin"]);
                m.set_texture("Skin", $skin.clone());
                m
            }};
        }
        Beasts {
            rex: go!(beast!("rex")),
            ptero: go!(beast!("ptero")),
            trike: go!(beast!("trike")),
            volkan: go!(beast!("volkan"), skin),
            jet: go!(beast!("chorro")),
            hydra: go!(beast!("hidra"), skin),
            dragon: go!(beast!("dragon")),
            root: go!(beast!("raiz")),
            prism: go!(beast!("prisma")),
            glare: go!(beast!("reflector")),
            fenix: go!(beast!("fenix")),
            wave: go!(beast!("onda")),
            pit: go!(beast!("hoyito")),
            ship: go!(beast!("nave")),
            fleet: go!(beast!("flota")),
            paper: go!(beast!("papel")),
            flame: go!(beast!("llama")),
            heart: go!(beast!("corazon")),
            digger: go!(beast!("excavadora")),
            jelly: go!(beast!("medusa")),
            eye: go!(beast!("nucleo")),
            serpent: go!(beast!("leviatan")),
            whale: go!(beast!("ballena")),
            ruin: go!(beast!("ruina")),
            clash: go!(beast!("choque")),
            tide: go!(beast!("oleaje")),
            asteroid: go!(beast!("asteroide"), skin),
            gate: go!(beast!("compuerta")),
            choir: go!(beast!("sinfonia")),
            tunnel: go!(beast!("tunel")),
            scale: go!(beast!("balanza")),
            door: go!(beast!("ojo")),
            white: Texture2D::from_rgba8(1, 1, &[255; 4]),
            _skin: skin,
            band: Cell::new(None),
            cut: Cell::new(None),
            lens: Cell::new(None),
            air: Cell::new(Vec4::ZERO),
            sick: Cell::new(Vec4::ZERO),
        }
    }

    /// Un chorro de lava de `a` a `b`; con `loose` la punta se deshace.
    pub fn lava(&self, a: Vec2, b: Vec2, w: f32, loose: bool, t: f32) {
        self.stream(a, b, w, loose, false, t);
    }

    /// Un chorro de lava, o de agua hirviendo (`steam`).
    pub fn stream(&self, a: Vec2, b: Vec2, w: f32, loose: bool, steam: bool, t: f32) {
        let pad = Vec2::splat(w * 2.0 + 6.0);
        let lo = (a.min(b) - pad).floor();
        let hi = (a.max(b) + pad).ceil();
        let mut p = Pose::new(hi - lo, Vec2::ZERO, t);
        let (u, v) = (a - lo, b - lo);
        p.p[0] = vec4(u.x, u.y, v.x, v.y);
        p.p[1] = vec4(w, loose as u8 as f32, 1.0, steam as u8 as f32);
        self.draw(&self.jet, lo, &p);
    }

    pub fn white(&self) -> &Texture2D {
        &self.white
    }

    /// Deja puesto un molde sin recortes, para llenar con él la figura que se quiera.
    pub fn wear(&self, m: &Material, pose: &Pose) {
        m.set_uniform("size", pose.size);
        m.set_uniform("org", pose.org);
        m.set_uniform("time", pose.time);
        m.set_uniform("clip", Vec4::ZERO);
        m.set_uniform("cut", Vec2::ZERO);
        m.set_uniform("air", Vec4::ZERO);
        m.set_uniform("sick", Vec4::ZERO);
        m.set_uniform("p0", pose.p[0]);
        m.set_uniform("p1", pose.p[1]);
        m.set_uniform("p2", pose.p[2]);
        gl_use_material(m);
    }

    /// Dibuja la criatura con su centro en `at`.
    pub fn draw(&self, m: &Material, at: Vec2, pose: &Pose) {
        self.put(m, (at - pose.org).floor(), pose, false);
    }

    /// Lo mismo, pero en un espejo que está a la mitad de un mundo de ancho `w`: la que mira a la
    /// izquierda acaba mirando a la derecha.
    pub fn mirror(&self, m: &Material, at: Vec2, pose: &Pose, w: f32) {
        let q = (at - pose.org).floor();
        self.put(m, vec2((w - q.x - pose.size.x).floor(), q.y), pose, true);
    }

    fn put(&self, m: &Material, q: Vec2, pose: &Pose, flip_x: bool) {
        m.set_uniform("size", pose.size);
        m.set_uniform("org", pose.org);
        m.set_uniform("time", pose.time);
        let clip = match (self.lens.get(), self.band.get()) {
            (Some(l), _) => {
                let x = l.x - q.x;
                vec4(if flip_x { pose.size.x - x } else { x }, l.y - q.y, l.z, 2.0)
            }
            (None, None) => Vec4::ZERO,
            (None, Some(b)) => {
                // de la pantalla al cuadro; en el espejo, x corre al revés
                let (x0, s) = if flip_x { (q.x + pose.size.x, -b.z) } else { (q.x, b.z) };
                vec4(
                    b.x + b.z * x0 - q.y,
                    b.y + b.z * x0 - q.y,
                    s,
                    if flip_x { -1.0 } else { 1.0 },
                )
            }
        };
        m.set_uniform("clip", clip);
        m.set_uniform(
            "cut",
            match self.cut.get() {
                None => Vec2::ZERO,
                Some(c) if flip_x => vec2(q.x + pose.size.x - c.x, -c.y),
                Some(c) => vec2(c.x - q.x, c.y),
            },
        );
        m.set_uniform("air", self.air.get());
        m.set_uniform("sick", self.sick.get());
        m.set_uniform("p0", pose.p[0]);
        m.set_uniform("p1", pose.p[1]);
        m.set_uniform("p2", pose.p[2]);
        m.set_uniform_array("pts", &pose.pts[..]);
        gl_use_material(m);
        draw_texture_ex(
            &self.white,
            q.x,
            q.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pose.size),
                flip_x,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}
