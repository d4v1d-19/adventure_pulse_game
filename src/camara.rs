//! La cámara: se aleja, gira y cae desde el espacio.
//!
//! El mundo y la pantalla son cosas distintas. `Game::screen` es la pantalla en píxeles
//! virtuales (ahí vive la interfaz) y `Game::bounds` es el trozo de mundo que se ve: crece
//! cuando la cámara se aleja y se acuesta cuando el mundo gira. La simulación solo conoce el
//! mundo, donde siempre se avanza hacia +x; por eso girar la pantalla no cambia ninguna regla.

use crate::criaturas::Pose;
use crate::forja::sculpt;
use crate::gfx::*;
use crate::juego::*;
use crate::mejoras::Gem;
use crate::naves::*;
use crate::sonido::Sfx;
use crate::zonas::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct Cam {
    /// Cuánto mundo se ve: 1 es lo normal, 2 es el doble de lejos.
    pub zoom: f32,
    pub goal: f32,
    /// Qué tan rápido va hacia `goal`.
    pub rate: f32,
    /// El mundo está girado un cuarto de vuelta: se avanza hacia arriba.
    pub turned: bool,
    /// Lo que falta por girar (en radianes): baja a cero.
    pub spin: f32,
}

impl Default for Cam {
    fn default() -> Self {
        Cam {
            zoom: 1.0,
            goal: 1.0,
            rate: 1.4,
            turned: false,
            spin: 0.0,
        }
    }
}

impl Cam {
    pub fn angle(&self) -> f32 {
        self.spin - if self.turned { FRAC_PI_2 } else { 0.0 }
    }

    /// Con la cámara lejos o girando, la escena se dibuja al doble de resolución.
    pub fn fine(&self) -> bool {
        self.zoom > 1.03 || self.spin.abs() > 0.01
    }
}

/// Restos de algo enorme en el suelo. Solo se entienden al alejar la cámara.
pub struct Relic {
    pub root: Module,
    pub pos: Vec2,
    pub ang: f32,
    /// Cuánto más grande que una nave normal.
    pub k: f32,
}

impl Game {
    /// Trozo de mundo que se ve ahora mismo.
    fn world_size(&self) -> Vec2 {
        let s = if self.cam.turned {
            vec2(self.screen.y, self.screen.x)
        } else {
            self.screen
        };
        s * self.cam.zoom
    }

    /// Lo que se vería sin alejarse.
    pub fn home_bounds(&self) -> Vec2 {
        self.world_size() / self.cam.zoom
    }

    /// Una vez por cuadro, antes de simular: tamaño de la pantalla y de lo que se ve.
    pub fn fit_view(&mut self, screen: Vec2) {
        self.screen = screen;
        let new = self.world_size();
        let k = new / self.bounds.max(Vec2::ONE);
        if (k - Vec2::ONE).abs().max_element() > 0.0001 {
            // todo conserva su lugar en la pantalla aunque cambie el tamaño del mundo
            self.rescale(k);
            // el suelo no se estira: se abre desde el centro
            let grow = (new - self.bounds) * 0.5;
            for r in self.relics.iter_mut() {
                r.pos += grow;
            }
            self.slide_nova(grow, k);
            self.bounds = new;
        }
    }

    fn rescale(&mut self, k: Vec2) {
        self.player *= k;
        if let Some(i) = &mut self.intro {
            i.rescale(k);
        }
        for p in self.options.iter_mut().chain(self.copies.iter_mut()) {
            *p *= k;
        }
        for f in self.foes.iter_mut() {
            f.ship.pos *= k;
            match &mut f.path {
                Path::Sine { y0, amp, .. } => {
                    *y0 *= k.y;
                    *amp *= k.y;
                }
                Path::Dive { ty, .. } | Path::Nemesis { ty, .. } | Path::Elite { ty } => *ty *= k.y,
                Path::Hold { x, .. } => *x *= k.x,
                Path::Post { at, .. } | Path::Roam { at, .. } => *at *= k,
                Path::Infall { r, .. } => *r *= k.x,
                Path::Orbit { r, goal, .. } => {
                    *r *= k.x;
                    *goal *= k.x;
                }
                _ => {}
            }
        }
        for p in self.bullets.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.missiles.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.ebullets.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for b in self.beams.iter_mut() {
            b.a *= k;
            b.b *= k;
        }
        for (y, h) in self.lanes.iter_mut() {
            *y *= k.y;
            *h *= k.y;
        }
        for p in self.pending.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.meteors.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.pairs.iter_mut() {
            p.a *= k;
            p.b *= k;
        }
        for s in self.strikes.iter_mut() {
            s.x *= k.x;
        }
        for p in self.jellies.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.spores.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.shards.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.nodes.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.globs.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for b in self.blocks.iter_mut() {
            b.rect.x *= k.x;
            b.rect.y *= k.y;
            if let Some((_, _, gap)) = &mut b.press {
                *gap *= k.y;
            }
        }
        for p in self.holes.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.capsules.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.pickups.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.gems.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.cards.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.waves.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.rings.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.flashes.iter_mut().map(|b| &mut b.light.pos) {
            *p *= k;
        }
        for p in self.texts.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.parts.list.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        for p in self.debris.iter_mut().map(|b| &mut b.pos) {
            *p *= k;
        }
        if let Some((c, _, _)) = &mut self.pulse_ring {
            *c *= k;
        }
        self.x.rescale(k);
        self.rift.rescale(k);
        self.land.rescale(k);
        self.fenix.rescale(k);
        self.flota.rescale(k);
        self.run.debt.rescale(k);
        if let Some(p) = &mut self.power {
            p.rescale(k);
        }
        if let Some(t) = &mut self.titan {
            t.rescale(k);
        }
        self.run.mind.rescale(k);
    }

    /// Dónde cae un punto del mundo en la pantalla (píxeles virtuales).
    pub fn to_view(&self, p: Vec2) -> Vec2 {
        self.screen * 0.5 + rot(p - self.bounds * 0.5, self.cam.angle()) / self.cam.zoom
    }

    /// Un movimiento del dedo en la pantalla, convertido a movimiento en el mundo.
    pub fn drag_to_world(&self, d: Vec2) -> Vec2 {
        // con tu pieza de cabeza (`rompecabezas.rs`), la nave sigue yendo a donde va tu dedo
        let hand = if self.puzzle().is_some_and(|p| p.upside(self.player, self.bounds)) {
            -1.0
        } else {
            1.0
        };
        rot(d, if self.cam.turned { FRAC_PI_2 } else { 0.0 }) * self.cam.zoom * hand
    }

    /// Rectángulo del mundo que cubre toda la textura, con sus márgenes.
    pub fn view_area(&self) -> Rect {
        let m = MARGIN * self.cam.zoom;
        let b = self.bounds;
        if self.cam.spin.abs() > 0.01 {
            // girando se ven las esquinas: se dibuja un cuadrado que las tapa
            let d = b.length() * 0.5 + 2.0 * m;
            let c = b * 0.5;
            return Rect::new(c.x - d, c.y - d, 2.0 * d, 2.0 * d);
        }
        Rect::new(-m, -m, b.x + 2.0 * m, b.y + 2.0 * m)
    }

    pub fn world_camera(&self, rt: &RenderTarget) -> Camera2D {
        let s = (self.screen + Vec2::splat(2.0 * MARGIN)) * self.cam.zoom;
        Camera2D {
            zoom: vec2(2.0 / s.x, 2.0 / s.y),
            target: self.bounds * 0.5,
            rotation: self.cam.angle().to_degrees(),
            render_target: Some(rt.clone()),
            ..Default::default()
        }
    }

    pub fn update_cam(&mut self, dt: f32) {
        let c = &mut self.cam;
        c.zoom += (c.goal - c.zoom) * (1.0 - (-c.rate * dt).exp());
        if (c.goal - c.zoom).abs() < 0.004 {
            c.zoom = c.goal;
        }
        if c.spin != 0.0 {
            // el giro arranca de golpe y se asienta
            c.spin *= (-6.5 * dt).exp();
            if c.spin.abs() < 0.012 {
                c.spin = 0.0;
            }
        }
    }

    /// Con los jefes la cámara se abre un poco: más cuanto más grandes son.
    pub fn boss_zoom(&self) -> f32 {
        use crate::forja::BossKind;
        use crate::jefes::Mutation;
        match self.run.boss.kind {
            // cuatro tercios: el patrón de píxeles queda parejo
            BossKind::Forged(_)
            | BossKind::Known(_, Mutation::Giant)
            | BossKind::Fused(..)
            | BossKind::Husk(_)
            | BossKind::Maw => 4.0 / 3.0,
            BossKind::Titan(z) => crate::titanes::Titan::zoom(z),
            // primero llega el de siempre; cuando se levanta entero, se abre más
            BossKind::Last(_) => 1.18,
            _ => 1.0,
        }
    }

    /// El golpe que acuesta el mundo (o lo endereza).
    pub fn flip_world(&mut self) {
        self.cam.turned = !self.cam.turned;
        self.note(if self.cam.turned {
            "el mundo gira"
        } else {
            "el mundo vuelve"
        });
        self.cam.spin = if self.cam.turned { FRAC_PI_2 } else { -FRAC_PI_2 };
        let s = self.screen;
        self.fit_view(s);
        self.player = self.player.clamp(vec2(14.0, 18.0), self.bounds - vec2(14.0, 10.0));
        self.ebullets.clear();
        self.beams.clear();
        self.lanes.clear();
        self.run.mind.blink();
        self.pad.drag_id = None;
        self.invuln = self.invuln.max(1.4);
        self.hitstop = self.hitstop.max(0.09);
        self.shake = self.shake.max(14.0);
        self.flash = self.flash.max(0.5);
        self.fx.slam();
        let c = self.bounds * 0.5;
        self.push_wave(c, 4.0, 520.0);
        self.snd(Sfx::Slam);
        self.snd(Sfx::Boom3);
    }

    // ───────────────────────── miradores ─────────────────────────

    /// Deja caer en el suelo los restos de un gigante para el mirador de este escenario.
    pub fn bury_relic(&mut self) {
        let root = sculpt(2.0);
        let r = root.reach(Vec2::ZERO, 0.0).max(20.0);
        // entre 250 y 330 píxeles de radio: más grande que la pantalla
        let k = gen_range(250.0, 330.0) / r;
        self.relics.push(Relic {
            root,
            pos: vec2(self.bounds.x + r * k * 0.9, self.bounds.y * gen_range(0.42, 0.58)),
            ang: gen_range(0.0, TAU),
            k,
        });
    }

    pub fn start_vista(&mut self) {
        // al doble exacto, cada píxel del mundo cae en un píxel de la textura
        self.cam.goal = 2.0;
        self.cam.rate = 1.1;
        let n = self.run.vistas;
        self.run.vistas += 1;
        const LINES: [&str; 6] = [
            "MÍRATE DESDE ACÁ ARRIBA. ERES UN PUNTO.",
            "TODO ESTE RATO VOLABAS SOBRE ALGO QUE ESTUVO VIVO.",
            "ESTO TAMBIÉN CREYÓ QUE IBA A LLEGAR AL FINAL.",
            "ASÍ TE VEO YO SIEMPRE.",
            "¿SIGUES AHÍ? CASI NO TE DISTINGO.",
            "CUANDO TERMINE CONTIGO, VAS A SER PARTE DEL PAISAJE.",
        ];
        self.run.mind.say(LINES[n as usize % LINES.len()]);
        self.snd(Sfx::Whoosh);
    }

    pub fn update_vista(&mut self, t: f32, dt: f32) {
        let b = self.bounds;
        // es un rato para mirar: nada te hace daño
        self.invuln = self.invuln.max(0.11);
        let step = 0.05;
        if t > 1.0 && t < 7.0 && (t / step).floor() != ((t - dt) / step).floor() && self.gems.len() < 240 {
            for s in [-1.0f32, 1.0] {
                let y = b.y * 0.5 + (t * 1.9).sin() * b.y * 0.3 * s;
                self.gems.push(Gem {
                    pos: vec2(b.x + 8.0, y),
                    vel: vec2(-210.0, 0.0),
                    life: 9.0,
                    big: gen_range(0, 12) == 0,
                });
            }
        }
    }

    pub fn end_vista(&mut self) {
        self.cam.goal = 1.0;
        self.cam.rate = 1.3;
        self.snd(Sfx::Whoosh);
    }

    pub fn update_relics(&mut self, dt: f32) {
        let v = self.scroll_speed;
        for r in self.relics.iter_mut() {
            r.pos.x -= v * dt;
        }
        self.relics.retain(|r| r.pos.x > -420.0);
    }

    /// Los restos se dibujan sobre el suelo, antes que todo lo demás.
    pub fn draw_relics(&self, mats: &Mats) {
        if self.relics.is_empty() || self.nest.depth > 0 || self.x.pocket > 0.0 {
            return;
        }
        let a = self.zone_ambient();
        let tone = Color::new(a.x * 0.82 + 0.03, a.y * 0.82 + 0.03, a.z * 0.82 + 0.04, 1.0);
        for r in &self.relics {
            // del otro lado de la grieta no están enterradas
            if self.rift.inside().is_none() {
                draw_ruin(&r.root, r.pos, r.ang, r.k, tone, self.time, self.bounds, mats);
            }
        }
    }
}

/// Una pieza gigante medio enterrada, y las que cuelgan de ella.
#[allow(clippy::too_many_arguments)]
fn draw_ruin(m: &Module, pos: Vec2, ang: f32, k: f32, tone: Color, t: f32, b: Vec2, mats: &Mats) {
    let r = m.r * k;
    let seed = (m.id as f32 * 0.6180339).fract() * 9.0 + 0.7;
    let put = |form: f32, r: f32, at: Vec2, a: f32, lo: Vec2, hi: Vec2, long: f32| {
        // con su sombra, que cae abajo y a la derecha
        let (lo, hi) = ((lo - 3.0).floor(), (hi + vec2(13.0, 17.0)).ceil());
        let q = at + lo;
        if q.x > b.x || q.y > b.y || at.x + hi.x < 0.0 || at.y + hi.y < 0.0 {
            return;
        }
        let mut p = Pose::new(hi - lo, -lo, t);
        p.p[0] = vec4(form, r, a, seed);
        p.p[1] = vec4(tone.r, tone.g, tone.b, long);
        mats.beasts.draw(&mats.beasts.ruin, at, &p);
    };
    for c in &m.children {
        let d = Vec2::from_angle(ang + c.mount);
        let q = pos + d * (c.dist * k);
        // viga entre piezas
        let w = (c.r * k * 0.24).clamp(5.0, 15.0);
        let to = q - pos;
        put(
            5.0,
            w,
            pos,
            ang + c.mount,
            to.min(Vec2::ZERO) - w,
            to.max(Vec2::ZERO) + w,
            c.dist * k,
        );
        draw_ruin(c, q, ang + c.mount + c.facing, k, tone, t, b, mats);
    }
    // forma, y hasta dónde llega hacia adelante
    let (form, reach) = match m.part {
        Part::Core | Part::Shield | Part::Mender => (0.0, 1.0),
        Part::Spike => (1.0, 1.7),
        Part::Armor => (2.0, 1.1),
        Part::Turret | Part::Lance | Part::Mortar | Part::Thruster => (3.0, 2.1),
        Part::Hangar | Part::Layer | Part::Cargo => (4.0, 1.3),
    };
    let tip = Vec2::from_angle(ang) * r * reach;
    let pad = r * if form == 4.0 { 1.32 } else { 1.08 };
    put(
        form,
        r,
        pos,
        ang,
        tip.min(Vec2::ZERO) - pad,
        tip.max(Vec2::ZERO) + pad,
        0.0,
    );
}

/// Color, forma y frase con la que cada escenario se ve desde el espacio.
pub fn vista_look(z: Zone) -> (f32, [Vec3; 3]) {
    match z {
        Zone::Rust => (
            0.0,
            [vec3(0.52, 0.33, 0.24), vec3(0.30, 0.20, 0.22), vec3(1.0, 0.62, 0.25)],
        ),
        Zone::Coral => (
            1.0,
            [vec3(0.46, 0.22, 0.56), vec3(0.22, 0.11, 0.38), vec3(1.0, 0.45, 0.85)],
        ),
        Zone::Station => (
            2.0,
            [vec3(0.34, 0.36, 0.56), vec3(0.14, 0.13, 0.30), vec3(0.35, 0.90, 1.0)],
        ),
        Zone::Crystal => (
            3.0,
            [vec3(0.30, 0.52, 0.82), vec3(0.12, 0.20, 0.46), vec3(0.70, 0.95, 1.0)],
        ),
        Zone::Corona => (
            4.0,
            [vec3(1.0, 0.52, 0.14), vec3(0.62, 0.16, 0.06), vec3(1.0, 0.85, 0.40)],
        ),
        Zone::Heart => (
            5.0,
            [vec3(0.42, 0.06, 0.18), vec3(0.14, 0.02, 0.10), vec3(1.0, 0.16, 0.38)],
        ),
        Zone::Nova => (
            // con decimal, la tajada queda del otro lado (portada)
            10.0,
            [vec3(0.62, 0.15, 0.09), vec3(0.24, 0.04, 0.05), vec3(1.0, 0.46, 0.16)],
        ),
        // este se calcula rayo por rayo: los colores no hacen falta
        Zone::Hole => (12.0, [Vec3::ONE; 3]),
        Zone::Sea => (
            -1.0,
            [vec3(0.12, 0.42, 0.62), vec3(0.03, 0.12, 0.34), vec3(0.45, 0.80, 1.0)],
        ),
        Zone::City => (
            -2.0,
            [vec3(0.20, 0.16, 0.34), vec3(0.06, 0.05, 0.14), vec3(1.0, 0.62, 0.30)],
        ),
        Zone::Eden => (
            -3.0,
            [vec3(0.22, 0.46, 0.20), vec3(0.03, 0.16, 0.22), vec3(0.30, 1.0, 0.70)],
        ),
        Zone::Wild => {
            let w = crate::mundo::world();
            (6.0 + w.genes[1], [w.a * 1.5, w.b * 1.5, w.e])
        }
    }
}
