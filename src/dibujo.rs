//! Dibujo de la travesía: luces, escena e interfaz.

use crate::acontecimientos::*;
use crate::dentro::Trip;
use crate::dibujo_dentro::draw_pilot;
use crate::dibujo_mente::wrap;
use crate::dibujo_nova::plate;
use crate::flota::{Form, Shot};
use crate::gfx::*;
use crate::grieta::World;
use crate::iconos::{self, draw_icon};
use crate::jefes::ShotKind;
use crate::juego::*;
use crate::mejoras::*;
use crate::naves::*;
use crate::sellos::Seal;
use crate::sonido::Mute;
use crate::zonas::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

fn px(v: Vec2) -> Vec2 {
    v.floor() + 0.5
}

pub fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    let (a, b) = (px(a), px(b));
    draw_line(a.x, a.y, b.x, b.y, w, c);
}

pub fn ring(p: Vec2, r: f32, c: Color) {
    draw_poly_lines(
        p.x.floor() + 0.5,
        p.y.floor() + 0.5,
        (r * 1.2).clamp(12.0, 96.0) as u8,
        r,
        0.0,
        1.0,
        c,
    );
}

pub fn disc(p: Vec2, r: f32, c: Color) {
    draw_poly(
        p.x.floor() + 0.5,
        p.y.floor() + 0.5,
        (r * 1.6).clamp(8.0, 32.0) as u8,
        r,
        0.0,
        c,
    );
}

/// Marco de `t` píxeles exactos (el de macroquad pierde dos lados a esta resolución).
pub fn frame(x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
    draw_rectangle(x, y, w, t, c);
    draw_rectangle(x, y + h - t, w, t, c);
    draw_rectangle(x, y + t, t, h - 2.0 * t, c);
    draw_rectangle(x + w - t, y + t, t, h - 2.0 * t, c);
}

/// Línea punteada (avisos de láser y rayos).
pub fn dashed(a: Vec2, b: Vec2, step: f32, phase: f32, c: Color) {
    let len = a.distance(b);
    let d = dir_or(b - a, Vec2::X);
    let mut s = (phase % (step * 2.0)) - step * 2.0;
    while s < len {
        let s0 = s.max(0.0);
        let s1 = (s + step).min(len);
        if s1 > s0 {
            line(a + d * s0, a + d * s1, 1.0, c);
        }
        s += step * 2.0;
    }
}

/// De qué están hechas las rocas de cada lugar, y de qué color brillan sus vetas.
pub fn rock_coat(z: Zone) -> Coat {
    let (hull, trim) = match z {
        Zone::Rust | Zone::Wild => (0xb98a6c, 0xffa53a),
        Zone::Coral => (0x9a6aa8, 0xff7ad0),
        Zone::Station => (0x8088a6, 0x4fe8f0),
        Zone::Crystal => (0x7fb2cf, 0x9ff6ff),
        Zone::Corona | Zone::Nova => (0x8a5648, 0xff6a24),
        Zone::Hole => (0x8d86a0, 0xb08cff),
        Zone::Sea => (0x6a8f8a, 0x7dffd0),
        Zone::City => (0x767c9c, 0xff5fb0),
        Zone::Eden => (0x7d9468, 0xc8ff6a),
        Zone::Heart => (0x8a5468, 0xff3a6a),
    };
    Coat {
        hull: Color::from_hex(hull),
        trim: Color::from_hex(trim),
        beat: 0.3,
    }
}

impl Game {
    // ───────────────────────── luces ─────────────────────────

    pub fn shader_lights(&self) -> Vec<Light> {
        let mut v = Vec::new();
        let t = self.time;
        let b = self.bounds;
        if self.alive && self.mode != Mode::Title {
            v.push(Light {
                pos: self.player,
                z: 22.0,
                radius: if self.dark > 0.5 { 130.0 } else { 95.0 },
                color: vec3(0.55, 0.92, 1.0),
                intensity: 1.15,
            });
        }
        if self.mode == Mode::Title || self.mode == Mode::Over {
            let c = b * 0.5;
            let r = b.min_element() * 0.42;
            for (k, col) in [(0.0, vec3(0.2, 0.9, 1.0)), (PI, vec3(1.0, 0.35, 0.75))] {
                let a = t * 0.55 + k;
                v.push(Light {
                    pos: c + vec2(a.cos() * r * 1.35, a.sin() * r),
                    z: 26.0,
                    radius: 170.0,
                    color: col,
                    intensity: 1.4,
                });
            }
            if self.mode == Mode::Title {
                v.push(Light {
                    pos: self.player,
                    z: 22.0,
                    radius: 90.0,
                    color: vec3(0.55, 0.92, 1.0),
                    intensity: 1.1,
                });
            }
        }
        if let Some(boss) = self.boss.as_ref().filter(|_| !self.staging()) {
            boss.lights(t, &mut v);
        }
        self.intro_lights(&mut v);
        for f in self.foes.iter().filter(|f| {
            matches!(
                f.role,
                Role::Final | Role::Nemesis | Role::Smuggler | Role::Forged | Role::Thief
            )
        }) {
            let c = ramp_rgb(f.ship.theme.ramp);
            v.push(Light {
                pos: f.ship.pos,
                z: 24.0,
                radius: 110.0,
                color: c,
                intensity: 1.2 + 0.3 * (t * 3.0).sin(),
            });
        }
        for h in &self.holes {
            v.push(Light {
                pos: h.pos,
                z: 18.0,
                radius: 100.0,
                color: vec3(1.0, 0.2, 0.4),
                intensity: 1.3 * h.strength(),
            });
        }
        for c in &self.capsules {
            v.push(Light {
                pos: c.pos,
                z: 16.0,
                radius: 60.0,
                color: vec3(1.0, 0.8, 0.35),
                intensity: 1.0,
            });
        }
        for s in self.strikes.iter().filter(|s| s.warn <= 0.0) {
            v.push(Light {
                pos: vec2(s.x, b.y * 0.5),
                z: 30.0,
                radius: 170.0,
                color: vec3(0.7, 0.9, 1.0),
                intensity: 2.6,
            });
        }
        if let Some(f) = &self.flare {
            // luz baja desde el lado del sol: los escudos proyectan sombras hacia la izquierda
            let x = if f.sweeping { f.x + 30.0 } else { b.x + 40.0 };
            let k = if f.sweeping { 2.6 } else { (f.t / 3.0).min(1.0) * 1.4 };
            v.push(Light {
                pos: vec2(x, b.y * 0.5),
                z: 5.0,
                radius: 900.0,
                color: vec3(1.0, 0.55, 0.15),
                intensity: k,
            });
        }
        for n in &self.nodes {
            v.push(Light {
                pos: n.pos,
                z: 14.0,
                radius: 50.0,
                color: vec3(0.4, 0.9, 1.0),
                intensity: 0.9,
            });
        }
        if let Some((c, r, _)) = self.pulse_ring {
            v.push(Light {
                pos: c,
                z: 30.0,
                radius: r + 60.0,
                color: vec3(0.5, 0.95, 1.0),
                intensity: 1.2,
            });
        }
        for f in &self.flashes {
            let k = f.life / f.max;
            let mut l = f.light;
            l.intensity *= k * k;
            v.push(l);
        }
        self.extra_lights(&mut v);
        self.rift_lights(&mut v);
        self.titan_lights(&mut v);
        if self.mode == Mode::Play && self.alive {
            self.fenix.lights(&mut v, self.player, self.bounds.y);
            self.power_lights(&mut v);
            self.form_lights(&mut v);
            self.debt_lights(&mut v);
            self.pit_lights(&mut v);
        }
        self.land_lights(&mut v);
        self.mind_lights(&mut v);
        self.study_lights(&mut v);
        self.raid_lights(&mut v);
        self.nest_lights(&mut v);
        self.nova_lights(&mut v);
        self.hole_lights(&mut v);
        self.tank_lights(&mut v);
        self.duo_lights(&mut v);
        if self.duo_fallen() {
            v.clear();
        }
        v.sort_by(|a, b| (b.intensity * b.radius).total_cmp(&(a.intensity * a.radius)));
        v.truncate(MAX_LIGHTS);
        v
    }

    pub fn draw_lightmap(&mut self, light_tex: &Texture2D) -> usize {
        let mut count = 0;
        let spot = |p: Vec2, r: f32, c: Color| {
            draw_texture_ex(
                light_tex,
                p.x - r,
                p.y - r,
                c,
                DrawTextureParams {
                    dest_size: Some(vec2(r * 2.0, r * 2.0)),
                    ..Default::default()
                },
            );
        };
        let dark = self.dark > 0.5;
        for b in &self.bullets {
            let c = if b.crit {
                Color::new(1.0, 0.25, 0.3, 0.7)
            } else {
                Color::new(1.0, 0.8, 0.4, 0.4)
            };
            spot(b.pos, if b.big { 30.0 } else { 14.0 }, c);
            count += 1;
        }
        for m in &self.missiles {
            spot(m.pos, 18.0, Color::new(1.0, 0.6, 0.2, 0.6));
            count += 1;
        }
        for e in &self.ebullets {
            spot(e.pos, 12.0, Color::new(1.0, 0.2, 0.35, if dark { 0.95 } else { 0.6 }));
            count += 1;
        }
        for f in &self.foes {
            let c = ramp_rgb(f.ship.theme.ramp);
            spot(
                f.ship.pos,
                f.ship.reach + 14.0,
                Color::new(c.x, c.y, c.z, if dark { 0.6 } else { 0.32 }),
            );
            count += 1;
        }
        for bm in self.beams.iter().filter(|b| b.active()) {
            let c = ramp_rgb(bm.ramp);
            let n = ((bm.a.distance(bm.b) / 40.0) as usize).clamp(2, 24);
            for k in 0..=n {
                let p = bm.a.lerp(bm.b, k as f32 / n as f32);
                spot(p, 26.0, Color::new(c.x, c.y, c.z, 0.5));
            }
            count += n + 1;
        }
        for pr in self.pairs.iter().filter(|p| p.laser_on()) {
            for k in 0..=4 {
                spot(pr.a.lerp(pr.b, k as f32 / 4.0), 18.0, Color::new(1.0, 0.3, 0.6, 0.45));
            }
            count += 5;
        }
        for k in &self.pickups {
            let c = ramp_rgb(k.current().ramp());
            spot(k.pos, 22.0, Color::new(c.x, c.y, c.z, 0.6));
            count += 1;
        }
        for g in &self.globs {
            spot(g.pos, 22.0, Color::new(1.0, 0.5, 0.1, 0.7));
            count += 1;
        }
        for j in &self.jellies {
            spot(j.pos, 24.0, Color::new(1.0, 0.4, 0.8, 0.45));
            count += 1;
        }
        if let Some((c, r, _)) = self.pulse_ring {
            for k in 0..24 {
                spot(
                    c + Vec2::from_angle(k as f32 * TAU / 24.0) * r,
                    22.0,
                    Color::new(0.4, 0.9, 1.0, 0.5),
                );
            }
            count += 24;
        }
        count += self.extra_glow(&spot);
        count += self.intro_glow(&spot);
        count += self.nova_glow(&spot);
        count += self.duo_glow(&spot);
        count + self.parts.draw_glow()
    }

    // ───────────────────────── escena ─────────────────────────

    pub fn draw_world(&mut self, atlas: &Atlas, mats: &Mats) {
        let t = self.time;
        let b = self.bounds;
        let shadow = Color::new(0.03, 0.02, 0.06, 0.55);
        let player_visible = self.mode != Mode::Over
            && (self.alive || self.mode == Mode::Title)
            && !self.nest.hides_player()
            && !self.fenix.hides()
            && !(self.invuln > 0.12 && self.mode == Mode::Play && self.flota.big <= 0.0 && (t * 18.0) as i32 % 2 == 0);
        let look = |s: &Ship, mode: Paint| Look {
            theme: s.theme,
            mode,
            shadow,
            time: t,
            fade: s.fade,
        };

        if self.duo_fallen() {
            // por la ventana de la cápsula se ve el lugar; lo que hay en él lo pone `draw_scan`
            self.draw_nova_ground();
            self.draw_hole_ground(atlas);
            return;
        }
        self.draw_duo_night();
        self.draw_relics(mats);
        self.draw_rift_ground();
        self.draw_page_ground(mats);
        self.draw_land_ground(mats);
        self.draw_heart_back(mats);
        self.draw_wanted(atlas);
        self.draw_intro_back(mats);
        // sombras
        gl_use_material(&mats.sil);
        self.draw_debris(atlas, Some(shadow));
        for f in &self.foes {
            f.ship.draw(atlas, &look(&f.ship, Paint::Shadow));
        }
        for m in &self.meteors {
            atlas.draw(m.atlas_id(METEOR_FIRST), m.pos + vec2(3.0, 5.0), m.ang, shadow);
        }
        if player_visible {
            draw_pilot(
                atlas,
                self.run.form,
                self.player + vec2(3.0, 6.0),
                self.heading(),
                self.ship_scale(),
                shadow,
            );
        }
        gl_use_default_material();
        if let Some(boss) = &self.boss {
            boss.draw(t, Some(shadow));
        }
        for j in &self.jellies {
            disc(j.pos + vec2(3.0, 5.0), 6.0, shadow);
        }
        for s in &self.shards {
            disc(s.pos + vec2(3.0, 5.0), SHARD_R[s.level as usize] * 0.8, shadow);
        }

        // avisos en el suelo
        for &(y, h) in &self.lanes {
            if (t * 8.0).fract() < 0.6 {
                draw_rectangle(
                    0.0,
                    (y - h * 0.5).floor(),
                    b.x,
                    h.floor(),
                    Color::new(0.9, 0.1, 0.2, 0.22),
                );
                draw_rectangle(0.0, (y - h * 0.5).floor(), b.x, 1.0, pal(26));
                draw_rectangle(0.0, (y + h * 0.5).floor(), b.x, 1.0, pal(26));
            }
        }
        for s in self.strikes.iter().filter(|s| s.warn > 0.0) {
            let blink = (s.warn * 10.0).fract() < 0.5;
            let c = if blink { pal(18) } else { pal(16) };
            dashed(vec2(s.x, 0.0), vec2(s.x, b.y), 4.0, t * 40.0, c);
            draw_rectangle(
                (s.x - 5.0).floor(),
                0.0,
                10.0,
                b.y,
                Color::new(0.4, 0.8, 1.0, 0.06 + 0.06 * (1.0 - s.warn)),
            );
        }
        for g in self.globs.iter().filter(|g| g.warn > 0.0) {
            if (g.warn * 10.0).fract() < 0.6 {
                let p = vec2(g.pos.x, b.y - 3.0);
                draw_triangle(p + vec2(0.0, -6.0), p + vec2(-4.0, 0.0), p + vec2(4.0, 0.0), pal(9));
            }
        }
        for h in &self.holes {
            draw_well(h.pos, t, h.strength());
        }

        self.draw_extra_ground();
        self.draw_nova_ground();
        self.draw_hole_ground(atlas);
        self.draw_duo_ground();

        // enemigos
        atlas.begin();
        for f in &self.foes {
            f.ship.draw(atlas, &look(&f.ship, Paint::Normal));
        }
        let stone = rock_coat(self.run.zone);
        for m in &self.meteors {
            atlas.hull(m.atlas_id(METEOR_FIRST), m.pos, m.ang, &stone);
        }
        atlas.end();
        self.draw_boss(mats);
        gl_use_material(&mats.sil);
        for f in &self.foes {
            f.ship.draw(atlas, &look(&f.ship, Paint::Flash));
        }
        for m in self.meteors.iter().filter(|m| m.hit > 0.0) {
            atlas.draw(m.atlas_id(METEOR_FIRST), m.pos, m.ang, WHITE);
        }
        gl_use_default_material();
        for f in self.foes.iter().filter(|f| f.ship.shielded()) {
            let s = &f.ship;
            let c = if s.shield_flash > 0.0 { pal(19) } else { pal(18) };
            draw_poly_lines(
                s.pos.x.floor() + 0.5,
                s.pos.y.floor() + 0.5,
                32,
                s.reach + 3.0,
                t * 20.0,
                1.0,
                alpha(c, 0.6),
            );
        }
        self.draw_core();
        self.draw_valves();
        self.draw_seed(atlas);
        self.draw_dance();
        self.draw_forged();
        self.draw_elite_mark();
        self.draw_kin_marks();
        self.draw_irises();
        self.draw_raid();
        // en el fuego cruzado, cada bando lleva su color
        for f in self.foes.iter().filter(|f| f.team != 0) {
            let c = pal(if f.team == 1 { 18 } else { 8 });
            let p = f.ship.pos - vec2(0.0, f.ship.reach + 7.0);
            draw_triangle(p + vec2(-3.0, -2.0), p + vec2(3.0, -2.0), p + vec2(0.0, 2.0), c);
        }
        // marca del némesis
        if let Some(f) = self.nemesis_foe() {
            let p = f.ship.pos;
            let r = f.ship.reach + 6.0;
            for k in 0..4 {
                let a = t * 2.0 + k as f32 * PI * 0.5;
                let q = p + Vec2::from_angle(a) * r;
                draw_rectangle(q.x.floor() - 1.0, q.y.floor() - 1.0, 3.0, 3.0, pal(12));
            }
        }

        // piezas de eventos
        for pr in &self.pairs {
            if pr.laser_on() {
                let flick = if (t * 30.0).fract() < 0.5 { WHITE } else { pal(29) };
                line(pr.a, pr.b, 2.0, pal(26));
                line(pr.a, pr.b, 1.0, flick);
            } else if pr.laser_warn() && (t * 12.0).fract() < 0.5 {
                dashed(pr.a, pr.b, 3.0, 0.0, pal(26));
            }
            for k in 0..2 {
                if pr.hp[k] <= 0.0 {
                    continue;
                }
                let q = if k == 0 { pr.a } else { pr.b };
                disc(q, 5.0, pal(25));
                disc(q, 4.0, if pr.hit[k] > 0.0 { WHITE } else { pal(23) });
                draw_rectangle(q.x.floor() - 1.0, q.y.floor() - 1.0, 3.0, 3.0, pal(8));
                draw_rectangle(q.x.floor() + 3.0, q.y.floor() - 1.0, 3.0, 2.0, pal(21));
            }
        }
        for j in &self.jellies {
            let beat = 1.0 + 0.25 * (1.0 - (j.beat / 2.2)).powi(6);
            let c = if j.hit > 0.0 { WHITE } else { pal(27) };
            for k in 0..3 {
                let x0 = j.pos.x - 2.0 + k as f32 * 2.0;
                let mut prev = vec2(x0, j.pos.y + 3.0);
                for s in 1..5 {
                    let q = vec2(
                        x0 + s as f32 * 2.5,
                        j.pos.y + 3.0 + (t * 4.0 + s as f32 + k as f32).sin() * 2.0,
                    );
                    line(prev, q, 1.0, pal(26));
                    prev = q;
                }
            }
            disc(j.pos, 6.0 * beat + 1.0, pal(25));
            disc(j.pos, 6.0 * beat, c);
            disc(j.pos + vec2(1.0, -1.5), 3.0 * beat, pal(28));
            draw_rectangle(j.pos.x.floor() - 1.0, j.pos.y.floor(), 2.0, 2.0, pal(19));
        }
        for s in &self.spores {
            let armed = s.fuse > 0.0 && (t * 20.0).fract() < 0.5;
            disc(s.pos, 3.5, pal(25));
            disc(s.pos, 3.0, if armed { WHITE } else { pal(28) });
            for k in 0..4 {
                let q = s.pos + Vec2::from_angle(s.t * 2.0 + k as f32 * PI * 0.5) * 4.0;
                draw_rectangle(q.x.floor(), q.y.floor(), 1.0, 1.0, pal(29));
            }
        }
        for s in &self.shards {
            let n = 3 + s.level as usize;
            let r = SHARD_R[s.level as usize];
            let pts: Vec<Vec2> = (0..n)
                .map(|i| s.pos + Vec2::from_angle(s.ang + i as f32 * TAU / n as f32) * r)
                .collect();
            for i in 0..n {
                let c = if s.hit > 0.0 {
                    WHITE
                } else {
                    [pal(18), pal(17), pal(19)][i % 3]
                };
                draw_triangle(s.pos, pts[i], pts[(i + 1) % n], c);
            }
            for i in 0..n {
                line(pts[i], pts[(i + 1) % n], 1.0, pal(16));
            }
        }
        for n in &self.nodes {
            let c = if n.hit > 0.0 { WHITE } else { pal(18) };
            let p = n.pos;
            let d = [vec2(0.0, -6.0), vec2(5.0, 0.0), vec2(0.0, 6.0), vec2(-5.0, 0.0)];
            draw_triangle(p + d[0], p + d[1], p + d[2], c);
            draw_triangle(p + d[0], p + d[2], p + d[3], pal(17));
            for k in 0..4 {
                line(p + d[k], p + d[(k + 1) % 4], 1.0, pal(16));
            }
            if (t * 6.0).fract() < 0.5 {
                draw_rectangle(p.x.floor(), p.y.floor() - 1.0, 1.0, 2.0, WHITE);
            }
        }
        for g in self.globs.iter().filter(|g| g.warn <= 0.0) {
            disc(g.pos, 3.5, pal(7));
            disc(g.pos, 2.5, if (t * 16.0).fract() < 0.5 { pal(10) } else { pal(9) });
        }

        self.draw_extra(atlas);
        self.draw_debt();
        self.draw_rift(atlas, mats);
        self.draw_titan(atlas, mats);
        self.draw_land();
        self.draw_tanks();
        self.draw_nuclei();
        self.draw_intro_front(mats);

        if self.mode == Mode::Play {
            self.draw_power(mats);
            self.draw_pit(mats);
            self.draw_fallen(mats);
            self.draw_meet(mats);
        }
        if player_visible && self.mode == Mode::Play {
            self.draw_wings(mats);
        }
        // cápsulas, ventajas y chispas
        for c in &self.capsules {
            let p = c.pos.floor();
            let col = if c.hit > 0.0 { WHITE } else { pal(10) };
            draw_rectangle(p.x - 6.0, p.y - 4.0, 13.0, 9.0, pal(25));
            draw_rectangle(p.x - 5.0, p.y - 3.0, 11.0, 7.0, col);
            draw_rectangle(p.x - 5.0, p.y - 3.0, 11.0, 1.0, pal(11));
            draw_rectangle(p.x - 1.0, p.y - 3.0, 3.0, 7.0, pal(5));
            if (c.t * 4.0).fract() < 0.5 {
                draw_rectangle(p.x, p.y - 6.0, 1.0, 2.0, pal(8));
            }
        }
        self.draw_echo();
        self.draw_here();
        for k in &self.pickups {
            if k.life < 3.0 && (k.life * 8.0).fract() < 0.4 {
                continue;
            }
            let p = (k.pos + vec2(0.0, (k.t * 4.0).sin() * 1.5)).floor();
            let b = k.current();
            let c = ramp_color(b.ramp(), 0.8);
            // cápsula redondeada con el icono dentro
            draw_rectangle(p.x - 7.0, p.y - 6.0, 15.0, 13.0, pal(25));
            draw_rectangle(p.x - 6.0, p.y - 7.0, 13.0, 15.0, pal(25));
            draw_rectangle(p.x - 6.0, p.y - 6.0, 13.0, 13.0, c);
            draw_rectangle(p.x - 5.0, p.y - 5.0, 11.0, 11.0, pal(24));
            draw_icon(b.icon(), p + 0.5, 1.0, b.ramp(), 1.0);
            if let Some(set) = k.cycle {
                // cápsula cambiante: tres puntos dicen cuál toca
                let on = set.iter().position(|x| *x == b).unwrap_or(0);
                for (i, x) in set.iter().enumerate() {
                    let q = vec2(p.x - 5.0 + i as f32 * 4.0, p.y + 10.0);
                    let col = if i == on { WHITE } else { ramp_color(x.ramp(), 0.5) };
                    draw_rectangle(q.x, q.y, 3.0, 2.0, col);
                }
                if (k.t / 1.25).fract() < 0.12 {
                    draw_rectangle(p.x - 6.0, p.y - 6.0, 13.0, 13.0, alpha(WHITE, 0.7));
                }
            }
        }
        for g in &self.gems {
            let p = g.pos.floor();
            let c = if g.big { pal(10) } else { pal(18) };
            draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, c);
            draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, c);
            if (t * 8.0 + p.x * 0.1).fract() < 0.3 {
                draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
            }
        }

        // balas enemigas: primero un contorno oscuro para que se vean sobre cualquier terreno
        for e in &self.ebullets {
            if e.kind == ShotKind::Shell || e.drill {
                continue;
            }
            let p = e.pos.floor();
            let r = if matches!(e.kind, ShotKind::Orb | ShotKind::Rock) {
                3.0
            } else {
                2.0
            };
            draw_rectangle(
                p.x - r,
                p.y - r + 1.0,
                r * 2.0 + 1.0,
                r * 2.0 - 1.0,
                alpha(pal(25), 0.85),
            );
            draw_rectangle(
                p.x - r + 1.0,
                p.y - r,
                r * 2.0 - 1.0,
                r * 2.0 + 1.0,
                alpha(pal(25), 0.85),
            );
        }
        for (e, (left, n)) in self.ebullets.iter().filter_map(|e| Some((e, e.seed?))) {
            // la semilla late más rápido cuando está por abrirse
            let k = (1.0 - left).clamp(0.0, 1.0);
            let r = 3.0 + n as f32 + k * 2.0 + (t * (10.0 + 20.0 * k)).sin();
            ring(e.pos, r, alpha(pal(29), 0.8));
            ring(e.pos, r + 2.0, alpha(pal(27), 0.45));
        }
        for e in &self.ebullets {
            if e.drill {
                self.draw_drill(e);
                continue;
            }
            let p = e.pos.floor();
            let blink = (t * 10.0).fract() < 0.5;
            match e.kind {
                ShotKind::Dot => {
                    let c = if blink { pal(26) } else { pal(29) };
                    draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, c);
                    draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, c);
                    draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
                }
                ShotKind::Orb => {
                    draw_rectangle(p.x - 2.0, p.y - 1.0, 5.0, 3.0, pal(27));
                    draw_rectangle(p.x - 1.0, p.y - 2.0, 3.0, 5.0, pal(27));
                    draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, if blink { pal(29) } else { pal(28) });
                    draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
                }
                ShotKind::Shell => {
                    let d = dir_or(e.vel, Vec2::X);
                    line(e.pos - d * 26.0, e.pos + d * 5.0, 13.0, pal(25));
                    line(e.pos - d * 22.0, e.pos + d * 4.0, 9.0, pal(27));
                    line(
                        e.pos - d * 15.0,
                        e.pos + d * 4.0,
                        6.0,
                        if blink { pal(26) } else { pal(29) },
                    );
                    line(e.pos - d * 8.0, e.pos + d * 4.0, 3.0, WHITE);
                }
                ShotKind::Rock => {
                    draw_rectangle(p.x - 2.0, p.y - 2.0, 5.0, 5.0, pal(25));
                    draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, pal(4));
                    draw_rectangle(p.x - 1.0, p.y - 1.0, 2.0, 1.0, pal(10));
                }
                ShotKind::Fire => {
                    let c = if blink { pal(9) } else { pal(10) };
                    draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, c);
                    draw_rectangle(p.x, p.y, 1.0, 1.0, pal(19));
                }
                ShotKind::Ember(r) => {
                    // titila antes de apagarse
                    if e.life > 0.55 || (t * 18.0 + e.pos.x).fract() < 0.6 {
                        let c = ramp_color(r, if blink { 0.9 } else { 0.7 });
                        draw_rectangle(p.x - 2.0, p.y, 5.0, 1.0, c);
                        draw_rectangle(p.x, p.y - 2.0, 1.0, 5.0, c);
                        draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, ramp_color(r, 0.55));
                        draw_rectangle(p.x, p.y, 1.0, 1.0, WHITE);
                    }
                }
                ShotKind::Needle => {
                    let d = dir_or(e.vel, Vec2::X);
                    line(e.pos - d * 5.0, e.pos + d * 2.0, 3.0, pal(26));
                    line(e.pos - d * 4.0, e.pos + d, 1.0, if blink { pal(29) } else { WHITE });
                }
            }
        }
        // balas y misiles del jugador
        for bl in &self.bullets {
            let d = dir_or(bl.vel, Vec2::X);
            if bl.big {
                // lanza solar
                line(bl.pos - d * 26.0, bl.pos + d * 6.0, 7.0, pal(9));
                line(bl.pos - d * 22.0, bl.pos + d * 7.0, 4.0, pal(10));
                line(bl.pos - d * 16.0, bl.pos + d * 8.0, 2.0, WHITE);
                continue;
            }
            if bl.kind != Shot::Plain {
                self.draw_shot(bl);
                continue;
            }
            if bl.crit {
                line(bl.pos - d * 7.0, bl.pos, 2.0, pal(8));
                draw_rectangle(bl.pos.x.floor() - 1.0, bl.pos.y.floor() - 1.0, 3.0, 3.0, WHITE);
                continue;
            }
            if bl.tint == MATE_SHOT {
                // las que manda el otro contra tu jefe
                line(bl.pos - d * 11.0, bl.pos, 3.0, pal(9));
                line(bl.pos - d * 8.0, bl.pos + d, 1.0, pal(11));
                draw_rectangle(bl.pos.x.floor() - 1.0, bl.pos.y.floor() - 1.0, 3.0, 3.0, WHITE);
                continue;
            }
            let tail = if bl.tint == 1 {
                crate::prisma::spectrum(bl.pos.x / 90.0 + bl.pos.y / 60.0)
            } else if bl.tint == 2 {
                pal(8)
            } else if bl.tint >= 3 {
                Form::from_id(bl.tint - 3).coat()
            } else if bl.pierce > 0 {
                pal(28)
            } else if bl.side {
                pal(18)
            } else {
                pal(10)
            };
            line(bl.pos - d * 5.0, bl.pos, 1.0, tail);
            draw_rectangle(bl.pos.x.floor() - 1.0, bl.pos.y.floor(), 2.0, 1.0, WHITE);
        }
        for m in &self.missiles {
            let d = dir_or(m.vel, Vec2::X);
            line(m.pos - d * if m.small { 2.0 } else { 4.0 }, m.pos, 2.0, pal(21));
            draw_rectangle(m.pos.x.floor(), m.pos.y.floor(), 1.0, 1.0, pal(8));
        }

        if self.mode == Mode::Play {
            self.draw_form_things(atlas, mats);
        }
        self.draw_duo_things(atlas, mats);
        // jugador
        if player_visible {
            let ghost = self.temp(Boost::Ghost) && self.mode == Mode::Play;
            let c = if ghost {
                Color::new(0.7, 0.85, 1.0, 0.4 + 0.15 * (t * 9.0).sin())
            } else {
                WHITE
            };
            let giant = self.draw_giant(atlas) || self.draw_colossal(mats);
            if self.mode == Mode::Play && !giant {
                self.draw_reads(atlas);
                self.draw_studies(atlas);
                self.draw_temps(atlas);
                self.draw_copies(atlas, c);
            }
            if !giant && !(self.mode != Mode::Title && self.draw_form(mats, c)) {
                draw_pilot(atlas, self.run.form, self.player, self.heading(), self.ship_scale(), c);
            }
            let whole = self.ship_scale() > 0.95 && !giant;
            if self.mode == Mode::Play && whole {
                if self.shield_up {
                    let r = 9.0 + (t * 6.0).sin().abs();
                    draw_poly_lines(
                        self.player.x.floor() + 0.5,
                        self.player.y.floor() + 0.5,
                        20,
                        r,
                        t * 40.0,
                        1.0,
                        alpha(pal(18), 0.8),
                    );
                }
                self.draw_hit_point();
                if self.pulse >= 1.0 {
                    let r = 12.0 + (t * 5.0).sin() * 1.5;
                    ring(self.player, r, alpha(pal(18), 0.5));
                }
            }
            if self.mode == Mode::Play && !giant {
                for (i, o) in self.orbitals().into_iter().enumerate() {
                    let q = o.floor();
                    let c = if (t * 6.0 + i as f32).fract() < 0.5 {
                        pal(19)
                    } else {
                        pal(20)
                    };
                    draw_rectangle(q.x - 1.0, q.y - 2.0, 3.0, 5.0, pal(25));
                    draw_rectangle(q.x - 2.0, q.y - 1.0, 5.0, 3.0, pal(25));
                    draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, pal(21));
                    draw_rectangle(q.x, q.y, 1.0, 1.0, c);
                }
            }
            for o in self.options.iter().filter(|_| !giant) {
                let q = o.floor();
                draw_rectangle(q.x - 2.0, q.y - 1.0, 5.0, 3.0, pal(25));
                draw_rectangle(q.x - 1.0, q.y, 3.0, 1.0, pal(18));
                draw_rectangle(q.x, q.y - 1.0, 1.0, 3.0, pal(18));
                draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
            }
        }

        self.draw_rise(mats);
        self.draw_debris(atlas, None);
        gl_use_material(&mats.add);
        self.parts.draw();
        gl_use_default_material();
        for r in &self.rings {
            let k = r.life / r.max;
            let seg = (r.r * 0.9).clamp(16.0, 96.0) as u8;
            draw_poly_lines(
                r.pos.x.floor() + 0.5,
                r.pos.y.floor() + 0.5,
                seg,
                r.r,
                0.0,
                1.0,
                ramp_color(r.ramp, k),
            );
        }

        self.draw_still_paths();
        // haces, rayos, llamarada y Pulso
        for bm in &self.beams {
            let c = ramp_color(bm.ramp, 0.75);
            if bm.active() {
                line(bm.a, bm.b, bm.width + 2.0, alpha(c, 0.55));
                line(bm.a, bm.b, bm.width, c);
                line(bm.a, bm.b, 1.0, WHITE);
            } else if (t * 14.0).fract() < 0.6 {
                dashed(bm.a, bm.b, 3.0, t * 30.0, alpha(c, 0.85));
            }
        }
        for s in self.strikes.iter().filter(|s| s.warn <= 0.0) {
            let mut seed = s.seed.wrapping_add((t * 30.0) as u32);
            let mut rnd = || {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                ((seed >> 16) & 0x7fff) as f32 / 32767.0
            };
            let mut prev = vec2(s.x, -4.0);
            let steps = (b.y / 10.0) as i32 + 2;
            for k in 1..=steps {
                let q = vec2(s.x + (rnd() - 0.5) * 10.0, k as f32 * 10.0 - 4.0);
                line(prev, q, 3.0, alpha(pal(18), 0.6));
                line(prev, q, 1.0, WHITE);
                prev = q;
            }
        }
        if let Some(f) = &self.flare {
            if f.sweeping {
                let x = f.x.max(-10.0);
                draw_rectangle(x, 0.0, b.x - x + 10.0, b.y, Color::new(1.0, 0.45, 0.1, 0.18));
                draw_rectangle(x.floor(), 0.0, 6.0, b.y, alpha(pal(10), 0.7));
                draw_rectangle(x.floor() + 1.0, 0.0, 2.0, b.y, WHITE);
            } else {
                let k = (f.t / 3.0).min(1.0);
                for i in 0..6 {
                    let w = 4.0 + i as f32 * 5.0;
                    draw_rectangle(b.x - w, 0.0, w, b.y, Color::new(1.0, 0.5, 0.1, 0.05 * k));
                }
            }
        }
        if let Some((c, r, _)) = self.pulse_ring {
            ring(c, r, pal(19));
            ring(c, r - 2.0, alpha(pal(18), 0.7));
            ring(c, (r - 6.0).max(1.0), alpha(pal(17), 0.4));
        }
        self.draw_weighing(mats);
    }

    /// Textos que van dentro de la escena. La cámara puede estar girada o lejos: se escriben
    /// derechos y a su tamaño, en el lugar que les toca.
    pub fn draw_labels(&self, txt: &Txt, mats: &Mats) {
        let t = self.time;
        gl_use_material(&mats.text_scene);
        if self.duo_fallen() {
            return;
        }
        if let Some(shop) = self.x.shop.as_ref().filter(|s| s.t > 1.0) {
            for (i, it) in shop.items.iter().enumerate() {
                if it.sold {
                    continue;
                }
                let q = self.to_view(shop.item_pos(i, self.bounds));
                let can = self.run.sparks >= it.price;
                let label = match it.ware {
                    Ware::Card => "TARJETA",
                    Ware::Repair => "REPARAR",
                    Ware::Temp(k) => k.name(),
                };
                let price = format!("{}", it.price);
                let c = if can { pal(19) } else { pal(22) };
                for (s, y, c) in [
                    (label, q.y - 13.0, c),
                    (&price, q.y + 18.0, if can { pal(10) } else { pal(8) }),
                ] {
                    let x = (q.x - txt.width(s, 8) * 0.5).round();
                    txt.draw(s, x + 1.0, y + 1.0, 8, pal(25));
                    txt.draw(s, x, y, 8, c);
                }
            }
        }
        self.draw_nova_labels(txt);
        self.draw_rift_labels(txt, mats);
        self.draw_meet_labels(txt);
        self.draw_wanted_labels(txt);
        if self.mode == Mode::Play {
            self.draw_duo_labels(txt);
        }
        if self.rift.inside().is_none() {
            self.draw_night_labels(txt);
        }
        for f in &self.texts {
            let w = txt.width(&f.text, 8);
            let p = self.to_view(f.pos);
            let (x, y) = ((p.x - w * 0.5).round(), p.y.round());
            txt.draw(&f.text, x + 1.0, y + 1.0, 8, pal(25));
            let c = if f.life > 0.85 {
                pal(19)
            } else {
                pal(RAMPS[f.ramp as usize][1])
            };
            txt.draw(&f.text, x, y, 8, c);
        }
        let b = self.screen;
        if self.mode == Mode::Title && self.sala.is_none() {
            let cx = self.title_x();
            let y = (b.y * 0.15).round() + 8.0;
            txt.center("PULSO PIXEL", cx + 2.0, y + 2.0, 24, pal(27));
            txt.center("PULSO PIXEL", cx + 1.0, y + 1.0, 24, pal(28));
            let c = if (t * 1.2).fract() < 0.5 { pal(19) } else { pal(20) };
            txt.center("PULSO PIXEL", cx, y, 24, c);
            txt.center("TRAVESÍA", cx + 1.0, y + 17.0, 16, pal(7));
            txt.center("TRAVESÍA", cx, y + 16.0, 16, pal(10));
        }
        gl_use_default_material();
    }

    // ───────────────────────── interfaz ─────────────────────────

    pub fn card_rects(&self) -> Vec<Rect> {
        let n = match self.pick {
            PickKind::Route => self.routes.len() + self.far_off().is_some() as usize,
            PickKind::Upgrade => self.offers.len(),
            PickKind::Power => self.power_offers().len(),
            PickKind::Gift => self.offers.len(),
            PickKind::Wait => 0,
            PickKind::Kin | PickKind::Call => return vec![Rect::new(0.0, 0.0, self.screen.x, self.screen.y)],
            // no son cartas: se tocan en `hangar_tap`
            PickKind::Ship => 0,
        };
        if n == 0 {
            return Vec::new();
        }
        let (vw, vh) = (self.screen.x, self.screen.y);
        let gap = 8.0;
        let w = ((vw - 2.0 * self.inset() - 24.0 - gap * (n as f32 - 1.0)) / n as f32)
            .min(156.0)
            .floor();
        // angostas (iPad): el texto se parte, así que van más altas
        let thin = self.pick == PickKind::Route && w < 110.0;
        let h = match self.pick {
            PickKind::Route if thin => (vh - 90.0).clamp(128.0, 152.0).floor(),
            PickKind::Route => (vh * 0.5).clamp(96.0, 128.0).floor(),
            PickKind::Power if w < 110.0 => 156.0,
            PickKind::Power => 142.0,
            _ => (vh * 0.55).clamp(112.0, 134.0).floor(),
        };
        let total = w * n as f32 + gap * (n as f32 - 1.0);
        let x0 = ((vw - total) * 0.5).floor();
        let low = matches!(self.pick, PickKind::Upgrade | PickKind::Gift);
        let y0 = if thin {
            44.0
        } else {
            ((vh - h) * 0.5 + if low { 4.0 } else { 10.0 }).floor()
        };
        (0..n).map(|i| Rect::new(x0 + i as f32 * (w + gap), y0, w, h)).collect()
    }

    /// Botón para cambiar las tarjetas por otras a cambio de chispas.
    pub fn reroll_rect(&self) -> Option<Rect> {
        if self.pick != PickKind::Upgrade || self.offers.is_empty() {
            return None;
        }
        let last = *self.card_rects().last()?;
        let w = 128.0;
        Some(Rect::new(
            (self.screen.x * 0.5 - w - 5.0).floor(),
            (last.y + last.h + 8.0).min(self.screen.y - 18.0),
            w,
            16.0,
        ))
    }

    /// Botón de efectos (solo en pausa), debajo del de sonido.
    pub fn fx_rect(&self) -> Option<Rect> {
        if self.mode != Mode::Play || !self.paused {
            return None;
        }
        let r = self.sound_rect();
        Some(Rect::new(r.x, r.y + r.h + 3.0, r.w, r.h))
    }

    /// Botón del idioma: junto al del sonido, en la portada, al final y en la pausa.
    pub fn lang_rect(&self) -> Option<Rect> {
        let r = self.sound_rect();
        match self.mode {
            Mode::Title => Some(Rect::new(r.x - 41.0, r.y, 35.0, r.h)),
            // al final el título llega hasta ahí: va debajo del altavoz
            Mode::Over => Some(Rect::new(r.x + r.w - 35.0, r.y + r.h + 7.0, 35.0, r.h)),
            Mode::Play if self.paused => Some(Rect::new(r.x + r.w + 3.0, r.y, 35.0, r.h)),
            _ => None,
        }
    }

    /// ES | EN, con el que está puesto encendido.
    fn draw_lang(&self, txt: &Txt, mats: &Mats) {
        let Some(r) = self.lang_rect() else { return };
        gl_use_material(&mats.ui);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.05, 0.04, 0.1, 0.9));
        frame(r.x, r.y, r.w, r.h, 1.0, pal(21));
        let on = english() as usize;
        let half = (r.w - 1.0) * 0.5;
        draw_rectangle(r.x + 1.0 + half * on as f32, r.y + 1.0, half - 1.0, r.h - 2.0, pal(23));
        gl_use_material(&mats.text_ui);
        for (i, s) in ["ES", "EN"].iter().enumerate() {
            let x = (r.x + half * (i as f32 + 0.5)).round() + 1.0;
            txt.center(&settled(*s), x, r.y + 10.0, 8, pal(if i == on { 19 } else { 21 }));
        }
        gl_use_material(&mats.ui);
    }

    /// Botón para llevarse otra tarjeta más de la mesa.
    pub fn extra_rect(&self) -> Option<Rect> {
        let r = self.reroll_rect()?;
        Some(Rect::new(r.x + r.w + 10.0, r.y, r.w, r.h))
    }

    /// Centro del título: a la izquierda, para dejarle sitio al planeta.
    fn title_x(&self) -> f32 {
        let k = if self.screen.x < 400.0 { 0.5 } else { 0.31 };
        (self.screen.x * k).round() + self.inset() * 0.5
    }

    /// Pantalla final: dónde va el retrato (si cabe) y el centro de los números.
    fn over_layout(&self) -> (Option<Rect>, f32) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        if vw < 400.0 {
            return (None, (vw * 0.5).round());
        }
        let x = 8.0 + self.inset();
        let w = (vw * 0.4).min(214.0).round();
        let r = Rect::new(x, 9.0, w, vh - 18.0);
        (Some(r), ((x + w + vw - self.inset()) * 0.5).round())
    }

    /// Lo que el Corazón aprendió, en palabras.
    fn learned(&self) -> Vec<String> {
        let m = &self.run.mind;
        let mut v = vec![format!(
            "TE LEYÓ UN {:.0}% · LO ENGAÑASTE {} VECES",
            m.reading() * 100.0,
            m.fooled
        )];
        if let Some((down, k)) = m.lean() {
            let s = if down { "ABAJO" } else { "ARRIBA" };
            v.push(format!("ESQUIVAS HACIA {s} EL {:.0}% DE LAS VECES", k * 100.0));
        }
        let top = self.run.weak.ranking();
        if let Some((b, n)) = top.first() {
            v.push(format!("LO QUE MÁS TE PEGÓ: {} ({n})", b.name()));
        } else if let Some(t) = m.worst() {
            v.push(format!("LO QUE MÁS TE COSTÓ: {}", t.name()));
        }
        if !self.run.weak.tamed.is_empty() {
            let l: Vec<&str> = self.run.weak.tamed.iter().map(|b| b.short()).collect();
            v.push(format!("DOMINASTE: {}", l.join(", ")));
        }
        if self.run.lin.generation > 0 {
            let n = self.run.lin.generation;
            v.push(format!(
                "CRIÓ {n} {} DE NAVES",
                if n == 1 { "GENERACIÓN" } else { "GENERACIONES" }
            ));
        }
        v
    }

    /// Botón de sonido (portada, pausa y final).
    pub fn sound_rect(&self) -> Rect {
        let rx = self.screen.x - 6.0 - self.inset();
        if self.mode == Mode::Play {
            Rect::new(
                (self.screen.x * 0.5 - 62.0).floor(),
                (self.screen.y * 0.24).floor(),
                124.0,
                15.0,
            )
        } else {
            Rect::new(rx - 17.0, 6.0, 17.0, 15.0)
        }
    }

    pub fn draw_ui(&self, atlas: &Atlas, txt: &Txt, mats: &Mats, info: &Info) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            text(s, (x - w * 0.5).round(), y, size, c);
        };
        let text_r = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            text(s, x - w, y, size, c);
        };
        let panel = |x: f32, y: f32, w: f32, h: f32, border: Color| {
            draw_rectangle(x, y, w, h, Color::new(0.05, 0.04, 0.1, 0.85));
            frame(x, y, w, h, 1.0, border);
        };
        let blink = (self.time * 2.5).fract() < 0.65;
        let touch = self.pad.enabled;
        let (lx, rx) = (6.0 + self.inset(), vw - 6.0 - self.inset());

        match self.mode {
            Mode::Title if self.sala.is_some() => self.draw_sala(atlas, txt, mats),
            Mode::Title => {
                let zone = self.zone_b;
                let wide = cx;
                let cx = self.title_x();
                // el nombre va al pie del planeta
                let nx = if cx < wide { (vw * 0.70).round() } else { cx };
                let ny = if cx < wide {
                    vh - 8.0
                } else {
                    (vh * 0.15 + 44.0).round()
                };
                text_c(zone.name(), nx, ny, 8, ramp_color(zone.ramp(), 0.75));
                let rows: &[(&str, &str)] = if touch {
                    &[
                        ("ARRASTRA EL DEDO", "MOVER"),
                        ("LA NAVE", "DISPARA SOLA"),
                        ("ROZA LAS BALAS", "CARGA EL PULSO"),
                        ("SEGUNDO DEDO", "SUELTA EL PULSO"),
                        ("CÁPSULAS", "VENTAJA CON TIEMPO"),
                        ("TARJETAS", "VENTAJA FIJA"),
                        ("VENCE A UN JEFE", "TE DEJA SU PODER"),
                    ]
                } else {
                    &[
                        ("WASD O ARRASTRAR", "MOVER"),
                        ("SHIFT", "PRECISIÓN"),
                        ("ROZA LAS BALAS", "CARGA EL PULSO"),
                        ("ESPACIO", "SUELTA EL PULSO"),
                        ("CÁPSULAS", "VENTAJA CON TIEMPO"),
                        ("TARJETAS", "VENTAJA FIJA"),
                        ("E", "EL PODER DE UN JEFE"),
                    ]
                };
                let top = (vh * 0.48).round();
                let w = 236.0;
                panel(
                    (cx - w * 0.5).round(),
                    top - 9.0,
                    w,
                    rows.len() as f32 * 9.0 + 16.0,
                    pal(23),
                );
                for (i, (k, d)) in rows.iter().enumerate() {
                    let y = top + 2.0 + i as f32 * 9.0;
                    text_r(k, cx - 8.0, y, 8, pal(18));
                    text(d, cx, y, 8, pal(19));
                }
                let py = (top + rows.len() as f32 * 9.0 + 24.0).min(vh - 14.0);
                if blink {
                    text_c(
                        if touch {
                            "TOCA PARA EMPEZAR"
                        } else {
                            "HAZ CLIC PARA EMPEZAR"
                        },
                        cx,
                        py,
                        8,
                        pal(11),
                    );
                }
                text_c(
                    "EL JUEGO SE CONSTRUYE CONTIGO · NADA SE REPITE",
                    cx,
                    (py + 11.0).min(vh - 3.0),
                    8,
                    pal(22),
                );
                self.draw_duo_button(atlas, txt, mats);
            }
            Mode::Play | Mode::Pick => {
                let white = self.titan_white();
                if white < 1.0 {
                    self.draw_hud(atlas, txt, mats, info);
                }
                if white > 0.0 {
                    draw_rectangle(0.0, 0.0, vw, vh, alpha(WHITE, white));
                }
            }
            Mode::Over => {
                let (area, cx) = self.over_layout();
                if let (Some(a), Some(p)) = (area, &self.portrait) {
                    draw_rectangle(a.x, a.y, a.w, a.h, Color::new(0.03, 0.02, 0.07, 0.82));
                    frame(a.x, a.y, a.w, a.h, 1.0, pal(23));
                    p.draw(atlas, a, self.over_t / 4.0, self.time);
                    gl_use_material(&mats.text_ui);
                    txt.draw("RETRATO DE TU VUELO", a.x + 5.0, a.y + 11.0, 8, pal(21));
                    gl_use_material(&mats.ui);
                }
                // fondo oscuro detrás de los números: se leen sobre cualquier escenario
                let half = (vw * 0.27).min(172.0);
                draw_rectangle(
                    cx - half,
                    9.0,
                    half * 2.0,
                    vh - 18.0,
                    Color::new(0.03, 0.02, 0.07, 0.72),
                );
                text_c("FIN DE LA TRAVESÍA", cx + 1.0, 27.0, 16, pal(7));
                text_c("FIN DE LA TRAVESÍA", cx, 26.0, 16, pal(29));
                let r = &self.run;
                let mut y = 42.0;
                text_c(&fmt_num(self.score), cx, y + 4.0, 16, pal(19));
                y += 16.0;
                let lines = [
                    format!("ESCENARIOS {} · VUELTA {}", r.cleared, r.lap + 1),
                    format!("NAVES {} · PIEZAS {} · ÉLITES {}", r.ships, r.modules, r.elites),
                    format!("ROCES {} · MULTIPLICADOR X{}", r.grazes, r.best_mult),
                ];
                for l in &lines {
                    text_c(l, cx, y, 8, pal(20));
                    y += 10.0;
                }
                y += 5.0;
                if self.duo_on() {
                    y += self.draw_tale(txt, mats, cx, y);
                } else {
                    text_c("LO QUE EL CORAZÓN SUPO DE TI", cx, y, 8, pal(26));
                    y += 11.0;
                    for l in self.learned() {
                        text_c(&l, cx, y, 8, pal(28));
                        y += 10.0;
                    }
                }
                y += 2.0;
                if !self.run.taken.is_empty() {
                    y += self.draw_taken(txt, mats, cx, y);
                }
                y += 6.0;
                text_c("YA LO OLVIDÓ: LA PRÓXIMA SERÁ DISTINTA", cx, y, 8, pal(11));
                y += 10.0;
                text_c(&format!("SEMILLA {:08X}", self.run.seed), cx, y, 8, pal(22));
                if self.over_t > 1.4 && blink {
                    text_c(
                        match (self.duo_on(), touch) {
                            (true, true) => "TOCA PARA VOLVER A LA SALA",
                            (true, false) => "CLIC PARA VOLVER A LA SALA",
                            (false, true) => "TOCA PARA JUGAR OTRA VEZ",
                            (false, false) => "CLIC PARA JUGAR OTRA VEZ",
                        },
                        cx,
                        (y + 14.0).min(vh - 4.0),
                        8,
                        pal(18),
                    );
                }
            }
        }
        if matches!(self.mode, Mode::Title | Mode::Over) {
            let r = self.sound_rect();
            draw_speaker(vec2(r.x + 8.0, r.y + 7.0), info.mute, self.time);
            self.draw_lang(txt, mats);
        }

        if self.mode == Mode::Pick && self.pick == PickKind::Ship {
            self.draw_hangar(txt, mats);
        } else if self.mode == Mode::Pick {
            draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.02, 0.01, 0.05, 0.6));
            let rects = self.card_rects();
            let top = rects.first().map(|r| r.y).unwrap_or(vh * 0.3);
            match self.pick {
                PickKind::Route => {
                    let turn = self.duo.as_ref().filter(|d| d.on).map(|d| d.my_turn());
                    let title = match turn {
                        _ if self.routes.first().is_some_and(|r| r.zone == Zone::Heart) => {
                            "EL FINAL TE ESPERA".to_string()
                        }
                        Some(true) => "TE TOCA ELEGIR LA RUTA".to_string(),
                        Some(false) => format!("LA RUTA LA ELIGE {}", self.mate_name()),
                        None => "ELIGE TU RUTA".to_string(),
                    };
                    text_c(
                        &title,
                        cx,
                        top - 14.0,
                        16,
                        pal(if turn == Some(false) { 10 } else { 19 }),
                    );
                    if let (Some((_, left)), Some(r)) = (self.far_off(), rects.last()) {
                        self.draw_locked_card(txt, mats, *r, left);
                    }
                    for (r, route) in rects.iter().zip(&self.routes) {
                        let zc = ramp_color(route.zone.ramp(), 0.75);
                        panel(r.x, r.y, r.w, r.h, zc);
                        draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, 3.0, zc);
                        let mid = r.x + r.w * 0.5;
                        let mut y = r.y + 15.0;
                        let seal = Seal::at(route.zone, route.boss.kind, self.run.lap)
                            .filter(|s| self.seals_left().contains(s));
                        // en la primera vuelta todos guardan uno: no hace falta decirlo en cada carta
                        let every = self.run.lap == 0;
                        // lo que no quepa en un renglón va en dos
                        let lines = |s: &str, y: &mut f32, c: Color| {
                            for l in wrap(txt, s, r.w - 5.0) {
                                text_c(&l, mid, *y, 8, c);
                                *y += 9.0;
                            }
                        };
                        lines(route.zone.name(), &mut y, pal(19));
                        y += 1.0;
                        // en una carta angosta no cabe todo: primero se va lo que solo adorna
                        let thin = r.w < 110.0;
                        let star = matches!(route.zone, Zone::Nova | Zone::Hole);
                        let dread = self.dread_of(route.boss.kind).is_some();
                        let words = match thin {
                            false => 2,
                            true => !(star || dread) as usize,
                        };
                        for l in route.zone.blurb().into_iter().take(words) {
                            lines(l, &mut y, pal(20));
                        }
                        y += 1.0;
                        let long = format!("JEFE: {}", route.boss.name);
                        let name = if txt.width(&long, 8) <= r.w - 4.0 {
                            &long
                        } else {
                            route.boss.name
                        };
                        lines(name, &mut y, if seal.is_some() && !every { pal(10) } else { pal(8) });
                        if dread {
                            y += 1.0;
                            y += 9.0 * self.draw_route_fear(txt, mats, route.boss.kind, mid, y, r.w);
                        }
                        y -= 3.0;
                        draw_rectangle(r.x + 8.0, y, r.w - 16.0, 1.0, pal(23));
                        y += 10.0;
                        text_c(route.modi.name(), mid, y, 8, ramp_color(route.modi.ramp(), 0.75));
                        y += 9.0;
                        for l in route.modi.desc().into_iter().filter(|_| !(thin && star)) {
                            lines(l, &mut y, pal(21));
                        }
                        if let Some(s) = seal {
                            // quien lo guarda está ahí: marco de oro y el sello en la esquina
                            let k = 0.55 + 0.45 * (self.time * 3.0 + r.x * 0.02).sin();
                            if !every {
                                frame(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, 1.0, alpha(pal(10), k));
                            }
                            self.draw_seal(s, vec2(r.x - 5.0, r.y - 6.0), 15.0);
                            let mut low = r.y + r.h - if thin { 14.0 } else { 5.0 };
                            if !star && !every && y < low - 6.0 {
                                lines("GUARDA UN SELLO", &mut low, pal(10));
                            }
                        }
                        if route.zone == Zone::Wild {
                            // una muestra del lugar, con sus colores
                            let w = crate::mundo::world();
                            let col = |v: Vec3, k: f32| Color::new(v.x * k, v.y * k, v.z * k, 1.0);
                            let n = ((r.w - 16.0) / 6.0) as i32;
                            for i in 0..n {
                                let k = (i as f32 * 0.37 - self.time * 1.4).sin();
                                let c = match i % 3 {
                                    0 => col(w.a, 2.0),
                                    1 => col(w.b, 2.0),
                                    _ => col(w.e, 0.45 + 0.55 * k.max(0.0)),
                                };
                                let x = r.x + 8.0 + i as f32 * 6.0;
                                draw_rectangle(x, r.y + r.h - 18.0 + (k * 1.5).round(), 5.0, 4.0, c);
                            }
                            let c = if blink { pal(29) } else { pal(28) };
                            text_c("INVENTADO PARA TI", mid, r.y + r.h - 5.0, 8, c);
                        }
                        if route.zone == Zone::Nova {
                            self.draw_nova_card(txt, mats, *r);
                        }
                        if route.zone == Zone::Hole {
                            self.draw_hole_card(txt, mats, *r);
                        }
                    }
                }
                PickKind::Gift if self.offers.is_empty() => self.draw_wait(atlas, txt, mats),
                PickKind::Wait => self.draw_wait(atlas, txt, mats),
                PickKind::Upgrade | PickKind::Gift => self.draw_cards(txt, mats, &rects),
                PickKind::Power => self.draw_powers(txt, mats, &rects),
                PickKind::Kin => self.draw_birth(atlas, txt, mats),
                PickKind::Call => self.draw_call(txt, mats),
                PickKind::Ship => {}
            }
            if let Some(last) = rects.last().filter(|_| self.pick == PickKind::Route) {
                let mine = self.duo.as_ref().is_none_or(|d| !d.on || d.my_turn());
                if self.pick_t > 0.35 && mine {
                    text_c(
                        if touch { "TOCA UNA CARTA" } else { "CLIC O TECLAS 1 2 3" },
                        cx,
                        (last.y + last.h + 12.0).min(vh - 3.0),
                        8,
                        pal(22),
                    );
                }
                let w = (vw - 2.0 * self.inset() - 24.0).min(380.0);
                let y = (last.y + last.h + 33.0).min(vh - 18.0);
                self.draw_file_strip(txt, mats, cx, y, w);
            }
        }

        if info.panel {
            let n = self.parts.list.len() as u64;
            let on = |b: bool| if b { "ON" } else { "OFF" };
            let modules: u32 = self.foes.iter().map(|f| f.ship.stats.count).sum();
            let fps_c = if info.fps > 55.0 {
                pal(12)
            } else if info.fps > 30.0 {
                pal(11)
            } else {
                pal(8)
            };
            let lines = [
                (
                    format!("{:.0} FPS · {:.1} MS", info.fps, 1000.0 / info.fps.max(1.0)),
                    fps_c,
                ),
                (format!("NAVES {} · PIEZAS {}", self.foes.len(), modules), pal(19)),
                (
                    format!("BALAS {} · PARTÍCULAS {}", self.ebullets.len(), fmt_num(n)),
                    pal(19),
                ),
                (
                    format!("LUCES {} + {}", info.shader_lights, fmt_num(info.map_lights as u64)),
                    pal(19),
                ),
                (format!("RES {}×{} · X{}", info.vw, info.vh, info.scale), pal(19)),
                (
                    format!("L {} · Q {} · B {}", on(info.lit), on(info.palette), on(info.bloom)),
                    pal(18),
                ),
            ];
            let w = lines.iter().map(|(l, _)| txt.width(l, 8)).fold(0.0, f32::max) + 10.0;
            let h = lines.len() as f32 * 9.0 + 6.0;
            let (x, y0) = (lx - 2.0, (vh - h - 24.0).round());
            panel(x, y0, w.round(), h, pal(23));
            for (i, (l, c)) in lines.iter().enumerate() {
                text(l, x + 5.0, y0 + 10.0 + i as f32 * 9.0, 8, *c);
            }
        }
        let _ = rx;
    }

    /// Las tarjetas: rareza, icono, nivel y con qué se fusionan. Entran girando una por una.
    fn draw_cards(&self, txt: &Txt, mats: &Mats, rects: &[Rect]) {
        let cx = (self.screen.x * 0.5).round();
        let t = self.time;
        let touch = self.pad.enabled;
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            text(s, (x - w * 0.5).round(), y, size, c);
        };
        let top = rects.first().map(|r| r.y).unwrap_or(60.0);
        let gift = self.pick == PickKind::Gift;
        let who = self.mate_name();
        let own;
        let title = if gift {
            own = format!("UNA TARJETA PARA {who}");
            &own
        } else if self.run.taken.is_empty() && self.run.time < 1.0 {
            "TU PRIMERA TARJETA"
        } else if self.mid_pick {
            "TARJETA GANADA"
        } else if self.run.picks_left > 1 {
            "ELIGE UNA TARJETA (1 DE 2)"
        } else {
            "ELIGE UNA TARJETA"
        };
        text_c(title, cx, top - 16.0, 16, pal(if gift { 10 } else { 19 }));
        let sub = if gift {
            format!("ESTAS LE SIRVEN: TÚ DECIDES CUÁL LE LLEGA A {who}")
        } else {
            format!("DURAN TODA LA PARTIDA · TIENES {} CHISPAS", self.run.sparks)
        };
        text_c(&sub, cx, top - 6.0, 8, pal(21));
        for (i, (r, u)) in rects.iter().zip(&self.offers).enumerate() {
            let rar = u.rarity();
            let rc = ramp_color(rar.ramp(), 0.75);
            let c = ramp_color(u.ramp(), 0.78);
            let mid = (r.x + r.w * 0.5).round();
            // giro de entrada: el dorso se angosta y aparece el frente
            let k = ((self.pick_t - i as f32 * 0.07) / 0.3).clamp(0.0, 1.0);
            let face = k > 0.5;
            let wide = ((k - 0.5).abs() * 2.0).max(0.04);
            let w = (r.w * if k >= 1.0 { 1.0 } else { wide }).round();
            let hover = !touch && r.contains(self.mouse) && k >= 1.0;
            let y0 = r.y + ((1.0 - k) * 18.0).round() - if hover { 2.0 } else { 0.0 };
            let x0 = (mid - w * 0.5).round();
            draw_rectangle(x0 - 1.0, y0 - 1.0, w + 2.0, r.h + 2.0, pal(25));
            if !face {
                draw_rectangle(x0, y0, w, r.h, pal(10));
                draw_rectangle(x0 + 2.0, y0 + 2.0, (w - 4.0).max(0.0), r.h - 4.0, pal(7));
                continue;
            }
            draw_rectangle(x0, y0, w, r.h, Color::new(0.07, 0.05, 0.13, 0.96));
            draw_rectangle(x0, y0, w, 13.0, alpha(rc, 0.32));
            frame(x0, y0, w, r.h, if hover { 2.0 } else { 1.0 }, rc);
            if k < 1.0 {
                continue;
            }
            if rar == Rarity::Fusion {
                // brillo que recorre el borde
                for n in 0..14 {
                    let f = (t * 0.35 + n as f32 / 14.0).fract() * 2.0 * (r.w + r.h);
                    let p = if f < r.w {
                        vec2(f, 0.0)
                    } else if f < r.w + r.h {
                        vec2(r.w, f - r.w)
                    } else if f < 2.0 * r.w + r.h {
                        vec2(2.0 * r.w + r.h - f, r.h)
                    } else {
                        vec2(0.0, 2.0 * (r.w + r.h) - f)
                    };
                    draw_rectangle((x0 + p.x).floor() - 1.0, (y0 + p.y).floor() - 1.0, 2.0, 2.0, pal(11));
                }
            }
            text_c(rar.name(), mid, y0 + 10.0, 8, rc);
            // icono grande con resplandor
            let ic = vec2(mid, y0 + 33.0);
            for (rad, a) in [(19.0, 0.10), (15.0, 0.16)] {
                draw_poly(ic.x, ic.y, 20, rad + (t * 3.0 + i as f32).sin(), 0.0, alpha(c, a));
            }
            draw_icon(u.icon(), ic, 3.0, u.ramp(), 1.0);
            let name = u.name();
            let big = txt.width(name, 16) <= r.w - 6.0;
            text_c(
                name,
                mid,
                y0 + if big { 66.0 } else { 63.0 },
                if big { 16 } else { 8 },
                c,
            );
            let mut y = y0 + 78.0;
            let deal = rar == Rarity::Pact;
            for (q, l) in u.desc().into_iter().enumerate() {
                // en un pacto, lo bueno en verde y lo malo en rojo
                let c = match (deal, q) {
                    (true, 0) => pal(12),
                    (true, _) => pal(8),
                    _ => pal(20),
                };
                // lo que no cabe en la carta sigue en otro renglón
                let rows = crate::dibujo_mente::wrap(txt, l, r.w - 8.0);
                for (k, s) in rows.iter().enumerate() {
                    text_c(s, mid, y, 8, c);
                    y += if deal && k + 1 == rows.len() { 12.0 } else { 9.0 };
                }
            }
            // nivel en puntos (de las del otro no se sabe)
            let lvl = self.run.taken.iter().filter(|x| *x == u).count();
            let n = if gift { 0 } else { u.max() };
            if n > 1 {
                let x = mid - n as f32 * 3.0 + 1.0;
                for q in 0..n {
                    let col = if q < lvl {
                        c
                    } else if q == lvl && (t * 3.0).fract() < 0.6 {
                        pal(19)
                    } else {
                        pal(23)
                    };
                    draw_rectangle(x + q as f32 * 6.0, y - 4.0, 4.0, 3.0, col);
                }
            }
            if let Some(f) = u.opens(&self.run.taken).filter(|_| !gift) {
                text_c("ABRE FUSIÓN", mid, y0 + r.h - 13.0, 8, pal(10));
                text_c(f.name(), mid, y0 + r.h - 4.0, 8, pal(11));
            } else if let Some((a, b)) = u.recipe() {
                let s = format!("{} + {}", a.name(), b.name());
                if txt.width(&s, 8) <= r.w - 4.0 {
                    text_c(&s, mid, y0 + r.h - 4.0, 8, pal(10));
                }
            } else if !touch {
                text_c(&format!("{}", i + 1), mid, y0 + r.h - 4.0, 8, pal(22));
            }
        }
        for (r, name, price) in [
            (self.reroll_rect(), "CAMBIAR", self.run.reroll),
            (self.extra_rect(), "LLEVAR OTRA", self.run.extra),
        ] {
            let Some(r) = r.filter(|_| self.pick_t > 0.35) else {
                continue;
            };
            let can = self.run.sparks >= price;
            let c = if can { pal(10) } else { pal(22) };
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.05, 0.04, 0.1, 0.9));
            frame(r.x, r.y, r.w, r.h, 1.0, c);
            let s = format!("{name}: {price}");
            let w = txt.width(&s, 8) + 12.0;
            let x = (r.x + (r.w - w) * 0.5).round();
            let a = if can { 1.0 } else { 0.4 };
            draw_icon(&iconos::COIN, vec2(x + 4.0, r.y + 8.0), 1.0, Ramp::Gold, a);
            text(&s, x + 12.0, r.y + 11.0, 8, c);
        }
    }

    /// Fila de iconos con las tarjetas de esta partida. Devuelve el alto que ocupó.
    fn draw_taken(&self, txt: &Txt, mats: &Mats, cx: f32, y: f32) -> f32 {
        let mut uniq: Vec<(Upgrade, usize)> = Vec::new();
        for u in &self.run.taken {
            // los pactos se juntan por lo que dan
            match uniq.iter_mut().find(|x| x.0.name() == u.name()) {
                Some(x) => x.1 += 1,
                None => uniq.push((*u, 1)),
            }
        }
        let cols = self.card_cols();
        for (row, chunk) in uniq.chunks(cols).enumerate() {
            let x0 = (cx - chunk.len() as f32 * 9.0).round();
            for (i, (u, n)) in chunk.iter().enumerate() {
                let (x, y) = (x0 + i as f32 * 18.0, (y + row as f32 * 19.0).round());
                let e = ramp_color(u.rarity().ramp(), 0.6);
                draw_rectangle(x, y, 16.0, 16.0, pal(25));
                frame(x, y, 16.0, 16.0, 1.0, e);
                draw_icon(u.icon(), vec2(x + 8.5, y + 8.5), 1.0, u.ramp(), 1.0);
                if *n > 1 {
                    let s = format!("{n}");
                    let w = txt.width(&s, 8);
                    draw_rectangle(x + 16.0 - w, y + 8.0, w + 1.0, 9.0, pal(25));
                    gl_use_material(&mats.text_ui);
                    txt.draw(&s, x + 17.0 - w, y + 16.0, 8, pal(19));
                    gl_use_material(&mats.ui);
                }
            }
        }
        uniq.len().div_ceil(cols) as f32 * 19.0 + 6.0
    }

    /// Ficha del escenario mientras la cámara cae.
    fn draw_arrival(&self, txt: &Txt, mats: &Mats, k: f32) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let a = (k / 0.08).min((0.62 - k) / 0.1).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let z = self.run.zone;
        let x = (vw * 0.07).round() + self.inset();
        // la estrella y el agujero necesitan ese lado de la pantalla: ahí la ficha va abajo
        let y = (vh * if self.centered() { 0.80 } else { 0.42 }).round();
        let shown = (k * 90.0) as usize;
        let type_in = |s: &str, from: usize| typed(s, shown.saturating_sub(from));
        let big = if txt.width(z.name(), 32) < vw * 0.62 { 32 } else { 16 };
        draw_rectangle(x - 6.0, y - 24.0, 2.0, 62.0, alpha(ramp_color(z.ramp(), 0.8), a));
        gl_use_material(&mats.text_ui);
        let n = self.run.cleared + 1;
        txt.draw(&format!("ESCENARIO {n}"), x, y - 17.0, 8, alpha(pal(21), a));
        let name = type_in(z.name(), 0);
        txt.draw(&name, x + 2.0, y + 9.0, big, alpha(pal(25), a));
        txt.draw(&name, x, y + 7.0, big, alpha(pal(19), a));
        txt.draw(
            &type_in(self.run.modi.name(), 9),
            x,
            y + 21.0,
            8,
            alpha(ramp_color(self.run.modi.ramp(), 0.8), a),
        );
        let foe = format!("TE ESPERA {}", self.run.boss.name);
        txt.draw(&type_in(&foe, 14), x, y + 33.0, 8, alpha(pal(8), a));
        gl_use_material(&mats.ui);
    }

    fn draw_hud(&self, atlas: &Atlas, txt: &Txt, mats: &Mats, info: &Info) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        let t = self.time;
        self.draw_bars();
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            text(s, (x - w * 0.5).round(), y, size, c);
        };
        let text_r = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            text(s, x - w, y, size, c);
        };
        let blink = (t * 2.5).fract() < 0.65;
        let touch = self.pad.enabled;
        let rift = self.rift_bar().or_else(|| self.titan_bar().filter(|_| self.unveiled()));
        let (lx, rx) = (6.0 + self.inset(), vw - 6.0 - self.inset());
        if self.nest.snap.is_some() {
            return;
        }
        if self.duo_fallen() && !self.paused {
            // estás en el mundo del otro: del tuyo no se ve nada
            self.draw_scan(atlas, txt, mats);
            self.draw_lost(txt, mats);
            return;
        }
        if let Some(z) = self.nest.zoom.as_ref().filter(|z| z.trip != Trip::In) {
            // durante el viaje hacia afuera solo se oye al Corazón
            self.draw_voice(txt, mats, lx);
            self.draw_weak(txt, mats, lx);
            let k = ((z.t / z.len - 0.74) / 0.12).clamp(0.0, 1.0);
            if z.trip == Trip::Arrive {
                self.draw_arrival(txt, mats, z.t / z.len);
            }
            if z.trip == Trip::Depart && self.in_hole() {
                self.draw_return(txt, mats, z.t / z.len);
            } else if z.trip == Trip::Depart {
                self.draw_depart(txt, mats, z.t / z.len);
            }
            if z.trip == Trip::Ascend && k > 0.0 {
                let y = (vh * 0.34).round();
                let s = format!("VUELTA {}", self.run.lap + 1);
                text_c(&s, cx + 1.0, y + 1.0, 32, alpha(pal(25), k));
                text_c(&s, cx, y, 32, alpha(pal(19), k));
                text_c("UNA CAPA MÁS AFUERA", cx, y + 13.0, 8, alpha(pal(28), k));
            }
            return;
        }

        if self.gazing() {
            // solo lo que estás mirando
            self.draw_gaze(txt, mats);
            return;
        }
        if self.titan_hush() {
            self.draw_words(txt, mats);
            self.draw_card(txt, mats, lx);
            return;
        }

        // puntos, multiplicador y Pulso
        self.draw_nova_plates(lx, rx);
        text("PUNTOS", lx, 10.0, 8, pal(22));
        self.draw_crowns(txt, mats, lx + txt.width("PUNTOS", 8) + 7.0, 10.0);
        let s = fmt_num(self.score);
        text(&s, lx, 26.0, 16, pal(19));
        if self.mult > 1 {
            let w = txt.width(&s, 16);
            let c = ramp_color(
                [
                    Ramp::Steel,
                    Ramp::Cyan,
                    Ramp::Lime,
                    Ramp::Gold,
                    Ramp::Fire,
                    Ramp::Magenta,
                    Ramp::Red,
                ][(self.mult as usize - 2).min(6)],
                0.9,
            );
            text(&format!("X{}", self.mult), lx + w + 5.0, 26.0, 8, c);
        }
        if !self.paused {
            self.draw_pulse_bar(txt, mats, lx);
        }

        // casco y escudo
        for i in 0..self.hull_max {
            let x = rx - 8.0 - i as f32 * 11.0;
            let on = i < self.hull;
            let c = if on {
                if self.hull == 1 && blink {
                    pal(8)
                } else {
                    self.run.form.coat()
                }
            } else {
                pal(23)
            };
            draw_triangle(vec2(x + 7.0, 8.0), vec2(x, 4.0), vec2(x, 12.0), c);
            draw_rectangle(x + 1.0, 7.0, 2.0, 2.0, if on { pal(19) } else { pal(24) });
        }
        if self.run.shield {
            let x = rx - 8.0 - self.hull_max as f32 * 11.0 - 4.0;
            let c = if self.shield_up { pal(18) } else { pal(23) };
            draw_poly_lines(x.floor() + 0.5, 8.5, 12, 4.0, 0.0, 1.0, c);
        }
        // chispas para gastar
        let sp = format!("{}", self.run.sparks);
        text_r(&sp, rx, 26.0, 8, pal(10));
        draw_icon(
            &iconos::COIN,
            vec2(rx - txt.width(&sp, 8) - 7.0, 23.0),
            1.0,
            Ramp::Gold,
            1.0,
        );
        if self.paused {
            self.draw_pause(txt, mats, info);
            return;
        }
        // los ojos de la alerta, debajo; con pantalla táctil, al lado del botón de pausa
        let ax = rx - if touch { 17.0 } else { 0.0 };
        self.draw_alert(ax, 36.0);
        if self.coraza.hunt > 0.0 {
            // la cacería: cuánto falta, junto a los ojos y en los bordes de la pantalla
            let k = (self.coraza.hunt / crate::coraza::HUNT).clamp(0.0, 1.0);
            let c = if (t * 6.0).fract() < 0.5 { pal(26) } else { pal(27) };
            text_r("CACERÍA", ax, 47.0, 8, c);
            draw_rectangle(ax - 48.0, 51.0, 48.0, 2.0, alpha(pal(25), 0.8));
            draw_rectangle(ax - 48.0 * k, 51.0, 48.0 * k, 2.0, c);
            let half = self.screen.x * 0.5 * k;
            for y in [0.0, self.screen.y - 2.0] {
                draw_rectangle(self.screen.x * 0.5 - half, y, half * 2.0, 2.0, alpha(c, 0.75));
            }
        }
        // ventajas temporales: icono y el tiempo que les queda
        // (debajo de la placa de la nave, si traes otra)
        let mut bx = lx;
        let by = if self.run.form == Form::Own { 49.0 } else { 62.0 };
        for (i, b) in TEMPS.iter().enumerate() {
            let left = self.boosts[i];
            if left <= 0.0 {
                continue;
            }
            let c = ramp_color(b.ramp(), 0.75);
            let ending = left < 2.5 && (t * 8.0).fract() < 0.45;
            draw_rectangle(bx, by, 15.0, 15.0, alpha(pal(25), 0.85));
            frame(bx, by, 15.0, 15.0, 1.0, if ending { WHITE } else { alpha(c, 0.7) });
            draw_icon(
                b.icon(),
                vec2(bx + 7.5, by + 7.5),
                1.0,
                b.ramp(),
                if ending { 0.3 } else { 1.0 },
            );
            let k = (left / self.boost_max[i].max(0.1)).clamp(0.0, 1.0);
            draw_rectangle(bx, by + 17.0, 15.0, 3.0, pal(25));
            draw_rectangle(bx, by + 17.0, (15.0 * k).ceil(), 2.0, if ending { pal(8) } else { c });
            bx += 18.0;
        }

        // escenario, avance o barra del jefe
        let zone = self.run.zone;
        let boss_hp = self
            .boss
            .as_ref()
            .filter(|_| rift.is_none() && !self.staging())
            .map(|b| (b.half().map_or(self.run.boss.name, |h| h.name), b.hp()))
            .or_else(|| {
                self.final_foe().map(|f| {
                    (
                        "EL CORAZÓN DEL PULSO",
                        (f.ship.stats.count as f32, f.ship.max_count as f32),
                    )
                })
            });
        let boss_hp = boss_hp.or_else(|| {
            self.forged_foe().filter(|_| self.unveiled()).map(|f| {
                // la primera mitad de la barra es el cuerpo; la segunda, el núcleo
                let s = &f.ship;
                let body = (s.stats.count as f32 / s.max_count.max(1) as f32 - 0.48).max(0.0) / 0.52;
                let body = body
                    .min(1.0 - self.forge.strain / (s.root.max_hp * crate::forja::STRAIN).max(0.1))
                    .max(0.0);
                let core = (s.root.hp / s.root.max_hp.max(0.1)).clamp(0.0, 1.0);
                let k = match (self.forge.open, self.forge.remade) {
                    // a medio núcleo se rehace: la barra ya cuenta los dos cuerpos
                    (false, false) if self.can_remake() => 0.75 + body * 0.25,
                    (true, false) if self.can_remake() => 0.5 + (core - 0.5).max(0.0) * 0.5,
                    (false, true) => 0.25 + body * 0.25,
                    (true, true) => core / crate::forja::REMADE * 0.25,
                    (true, _) => core * 0.5,
                    (false, _) => 0.5 + body * 0.5,
                };
                (self.run.boss.name, (k, 1.0))
            })
        });
        let boss_hp = boss_hp.or_else(|| {
            self.colossus().map(|f| {
                let name = ["COLOSO", "LA NAVE DE ADENTRO", "LA ÚLTIMA NAVE"][self.nest.depth.min(2)];
                let r = &f.ship.root;
                (name, (if self.nest.breach > 0.0 { 0.0 } else { r.hp }, r.max_hp))
            })
        });
        let barw = (vw * 0.3).clamp(100.0, 180.0).round();
        let x0 = (cx - barw * 0.5).round();
        // un fondo tenue: los escenarios ya no son lisos (la estrella y el hoyo ponen el suyo)
        let own = rift.is_none() && boss_hp.is_none() && self.centered();
        // lo que ocupa el letrero de a qué le teme
        let mut feared = 0.0;
        if !own && self.rift.inside() != Some(World::Still) {
            let two = rift.as_ref().is_some_and(|r| !r.sub.is_empty());
            let wide = rift.as_ref().map_or(0.0, |r| txt.width(&r.sub, 8)).max(barw);
            let tall = if two { 32.0 } else { 21.0 }
                + if rift.as_ref().is_some_and(|r| r.ally.is_some()) {
                    9.0
                } else {
                    0.0
                };
            plate((cx - wide * 0.5).round() - 7.0, 0.0, wide + 14.0, tall);
            if rift.is_some() || boss_hp.is_some() {
                feared = self.draw_fear(txt, mats, cx, tall + 1.0, barw);
            }
        }
        if let Some(r) = &rift {
            text_c(r.name, cx, 10.0, 8, ramp_color(r.ramp, 0.85));
            if let Some(k) = r.fill {
                draw_rectangle(x0 - 1.0, 13.0, barw + 2.0, 6.0, pal(25));
                draw_rectangle(
                    x0,
                    14.0,
                    (barw * k.clamp(0.0, 1.0)).round(),
                    4.0,
                    ramp_color(r.ramp, 0.6),
                );
                draw_rectangle(
                    x0,
                    14.0,
                    (barw * k.clamp(0.0, 1.0)).round(),
                    1.0,
                    ramp_color(r.ramp, 1.0),
                );
                self.draw_armor_bar(x0, 14.0, (barw * k.clamp(0.0, 1.0)).round());
            }
            if !r.sub.is_empty() {
                text_c(&r.sub, cx, 28.0, 8, pal(20));
            }
            if let Some((who, k)) = r.ally {
                // el que pelea contigo
                let w = txt.width(who, 8);
                let low = k < 0.3 && (t * 6.0).fract() < 0.5;
                let c = if low { pal(8) } else { pal(10) };
                let bw = (barw - w - 6.0).max(30.0);
                text(who, x0, 38.0, 8, c);
                draw_rectangle(x0 + w + 5.0, 33.0, bw + 2.0, 5.0, pal(25));
                draw_rectangle(
                    x0 + w + 6.0,
                    34.0,
                    (bw * k).round(),
                    3.0,
                    if low { pal(8) } else { pal(9) },
                );
                draw_rectangle(x0 + w + 6.0, 34.0, (bw * k).round(), 1.0, pal(11));
            }
        } else if let Some((name, (hp, max))) = boss_hp {
            // si el Corazón lo está sosteniendo, lo dice ahí mismo
            let held = self.run.file.holding > 0.0 && (t * 5.0).fract() < 0.7;
            text_c(if held { "EL CORAZÓN LO SOSTIENE" } else { name }, cx, 10.0, 8, pal(8));
            if let Some(k) = self.read_bar() {
                // cuánto lleva leído de esta pelea: una raya suya encima de la barra
                let w = (barw * k).round();
                draw_rectangle(x0, 12.0, w, 1.0, pal(8));
                draw_rectangle(x0 + w - 1.0, 11.0, 2.0, 2.0, WHITE);
            }
            draw_rectangle(x0 - 1.0, 13.0, barw + 2.0, 6.0, pal(25));
            draw_rectangle(
                x0,
                14.0,
                (barw * (hp / max.max(1.0)).clamp(0.0, 1.0)).round(),
                4.0,
                pal(26),
            );
            draw_rectangle(
                x0,
                14.0,
                (barw * (hp / max.max(1.0)).clamp(0.0, 1.0)).round(),
                1.0,
                pal(29),
            );
            self.draw_armor_bar(x0, 14.0, (barw * (hp / max.max(1.0)).clamp(0.0, 1.0)).round());
        } else if self.nest.depth > 0 {
            text_c(self.nest.name(), cx, 10.0, 8, ramp_color(self.nest.ramp(), 0.75));
            self.draw_depth(cx - 6.0, 14.0);
        } else if self.in_hole() {
            self.draw_hole_bar(txt, mats, cx, barw);
        } else if self.in_nova() {
            self.draw_nova_bar(txt, mats, cx, barw);
        } else {
            let c = ramp_color(zone.ramp(), 0.75);
            if self.run.lap > 0 {
                text_c(
                    &format!("{} · VUELTA {}", zone.name(), self.run.lap + 1),
                    cx,
                    10.0,
                    8,
                    c,
                );
            } else {
                text_c(zone.name(), cx, 10.0, 8, c);
            }
            let len = waves_len(zone);
            let prog = match self.stage {
                Stage::Intro => 0.0,
                Stage::Waves => (self.stage_t / len).min(1.0),
                _ => 1.0,
            };
            draw_rectangle(x0, 13.0, barw, 2.0, pal(24));
            draw_rectangle(x0, 13.0, (barw * prog).round(), 2.0, ramp_color(zone.ramp(), 0.8));
            // marcas de los eventos que faltan
            for (at, _) in &self.schedule {
                let x = x0 + barw * (at / len).min(1.0);
                draw_rectangle(x.floor(), 12.0, 1.0, 4.0, pal(19));
            }
            draw_rectangle((x0 + barw - 2.0).floor(), 11.0, 3.0, 6.0, pal(8));
        }
        let mut ny = 27.0 + feared;
        if let Some(f) = self.elite_foe() {
            if let Some(e) = &f.elite {
                let s = &f.ship;
                let k = (s.root.hp / s.root.max_hp.max(0.1)).clamp(0.0, 1.0) * 0.4
                    + 0.6 * s.stats.count as f32 / s.max_count.max(1) as f32;
                let nw = (barw * 0.8).round();
                let nx = (cx - nw * 0.5).round();
                text_c(&format!("ÉLITE · {}", e.name), cx, ny, 8, pal(29));
                draw_rectangle(nx, ny + 3.0, nw, 3.0, pal(24));
                draw_rectangle(nx, ny + 3.0, (nw * k).round(), 3.0, pal(26));
                let a: Vec<&str> = e.affixes.iter().map(|a| a.name()).collect();
                if a.len() > 1 {
                    text_c(&a.join(" · "), cx, ny + 14.0, 8, pal(21));
                    ny += 10.0;
                }
                ny += 16.0;
            }
        }
        if let Some(r) = &self.x.twin {
            let nw = (barw * 0.6).round();
            let nx = (cx - nw * 0.5).round();
            text_c("TU REFLEJO", cx, ny, 8, pal(28));
            draw_rectangle(nx, ny + 3.0, nw, 2.0, pal(24));
            draw_rectangle(
                nx,
                ny + 3.0,
                (nw * (r.hp / r.max).clamp(0.0, 1.0)).round(),
                2.0,
                pal(28),
            );
            ny += 16.0;
        }
        if self.x.pocket > 0.0 {
            text_c(
                &format!("SALIDA EN {}", self.x.pocket.ceil() as i32),
                cx,
                ny,
                8,
                pal(11),
            );
        }
        if let Some(f) = self.nemesis_foe() {
            let k = f.ship.stats.count as f32 / f.ship.max_count.max(1) as f32;
            let nw = (barw * 0.6).round();
            let nx = (cx - nw * 0.5).round();
            text_c(&format!("NÉMESIS {}", self.run.nemesis.name), cx, ny, 8, pal(12));
            draw_rectangle(nx, ny + 3.0, nw, 2.0, pal(24));
            draw_rectangle(nx, ny + 3.0, (nw * k).round(), 2.0, pal(12));
        }

        // eventos activos
        // (con un reto entre dos, el borde de abajo es del reto)
        let mut ey = vh - if self.duo_busy() { 22.0 } else { 6.0 };
        for e in self.events.iter().rev() {
            let k = 1.0 - (e.t / e.dur).min(1.0);
            let name = e.kind.name();
            if matches!(e.kind, Ev::Elite | Ev::Colossus) {
                continue;
            }
            text_c(name, cx, ey, 8, ramp_color(e.kind.ramp(), 0.5 + k * 0.5));
            ey -= 9.0;
        }
        // explicación corta de lo nuevo: una clase de nave o una ventaja recién tomada
        // en la entrada de un jefe, abajo va su nombre
        let quiet = self.cine > 0.3 || self.balanza.scene.is_some();
        if let Some((title, sub, life)) = self.tip_now().filter(|_| !quiet) {
            let a = (life / 0.4).min(1.0);
            let w = txt.width(title, 8).max(txt.width(sub, 8)) + 12.0;
            let h = if sub.is_empty() { 13.0 } else { 22.0 };
            let (x, y) = ((cx - w * 0.5).round(), ey + 3.0 - h);
            draw_rectangle(x, y, w.round(), h, Color::new(0.05, 0.04, 0.1, 0.72 * a));
            draw_rectangle(x, y, 2.0, h, alpha(pal(10), a));
            text_c(title, cx, y + 9.0, 8, alpha(pal(10), a));
            text_c(sub, cx, y + 18.0, 8, alpha(pal(20), a));
        }

        // avisos
        if self.ambush_warn > 0.0 && blink {
            for k in 0..3 {
                let y = vh * (0.3 + 0.2 * k as f32);
                let x = lx;
                draw_triangle(vec2(x, y), vec2(x + 6.0, y - 5.0), vec2(x + 6.0, y + 5.0), pal(8));
            }
            text("¡ATRÁS!", lx + 10.0, (vh * 0.5 + 3.0).round(), 8, pal(8));
        }
        if let Some(f) = &self.flare {
            if !f.sweeping {
                let n = (3.0 - f.t).ceil().max(1.0) as i32;
                text_c(&format!("{n}"), (vw * 0.8).round(), (vh * 0.5).round(), 32, pal(10));
            }
        }

        self.draw_motif();
        self.draw_voice(txt, mats, lx);
        self.draw_weak(txt, mats, lx);
        // carteles
        let clean = self.paused || self.mode != Mode::Play;
        // entre dos, para no quedar debajo del panel del otro
        let wide = |b: &Banner| cx + txt.width(&b.title, 16) * 0.5 > rx - 78.0;
        let mate = match self.duo_on() {
            false => 0.0,
            true if self.banners.iter().any(wide) => 24.0,
            true => 12.0,
        };
        // si el Corazón está hablando, el cartel baja lo que haga falta
        let talk = match self.voice_box(txt, lx) {
            Some((r, _)) => (r.y + r.h + 16.0 - (vh * 0.3).round()).max(20.0),
            None => 0.0,
        };
        for (i, bn) in self.banners.iter().enumerate().filter(|_| !clean) {
            let a = (bn.life / 0.4).min(1.0);
            // en el duelo, arriba están sus caras: el cartel va sobre el mar
            let y = if self.rift.duel.is_some() {
                (vh * 0.76).round() - i as f32 * 32.0
            } else {
                (vh * 0.3).round() + talk + mate + i as f32 * 32.0
            };
            let c = ramp_color(bn.ramp, 0.75);
            let size = if txt.width(&bn.title, 16) < vw - 20.0 { 16 } else { 8 };
            // franja oscura detrás: se lee sobre cualquier terreno
            draw_rectangle(0.0, y - 15.0, vw, 30.0, Color::new(0.03, 0.02, 0.07, 0.38 * a));
            text_c(&bn.title, cx + 1.0, y + 1.0, size, alpha(pal(25), a));
            text_c(&bn.title, cx, y, size, alpha(c, a));
            if !bn.sub.is_empty() {
                text_c(&bn.sub, cx, y + 11.0, 8, alpha(pal(20), a));
            }
        }

        self.draw_nova_hud(txt, mats);
        self.draw_hole_hud(txt, mats, lx);
        if !clean {
            self.draw_card(txt, mats, lx);
        }
        self.draw_duo_hud(atlas, txt, mats, rx);
        if self.mode == Mode::Play {
            if !self.paused {
                self.draw_padlocks(txt, mats);
            }
            self.draw_weighing_words(txt, mats);
        }

        if self.mode == Mode::Play && !self.paused {
            if self.balanza.scene.is_none() {
                self.draw_ult_button(txt, mats);
            }
            self.draw_cut(txt, mats);
        }
        self.draw_lost(txt, mats);
        // botones táctiles
        if touch && self.mode == Mode::Play {
            let [(pc, pr), (uc, ur)] = self.touch_buttons();
            draw_poly(pc.x + 0.5, pc.y + 0.5, 20, pr, 0.0, Color::new(0.05, 0.04, 0.1, 0.8));
            draw_poly_lines(
                pc.x + 0.5,
                pc.y + 0.5,
                20,
                pr,
                0.0,
                1.0,
                pal(if self.paused { 19 } else { 21 }),
            );
            draw_rectangle(pc.x - 2.0, pc.y - 2.0, 1.0, 5.0, pal(20));
            draw_rectangle(pc.x + 1.0, pc.y - 2.0, 1.0, 5.0, pal(20));
            if self.pit_open() && !self.paused {
                // el mismo botón lo cierra
                let r = ur + (t * 7.0).sin();
                let c = Form::Eclipse.coat();
                draw_poly(uc.x + 0.5, uc.y + 0.5, 24, r, 0.0, Color::new(0.10, 0.04, 0.05, 0.85));
                draw_poly_lines(uc.x + 0.5, uc.y + 0.5, 24, r, 0.0, 1.0, c);
                draw_poly(uc.x + 0.5, uc.y + 0.5, 20, 5.0, 0.0, pal(25));
                draw_poly_lines(uc.x + 0.5, uc.y + 0.5, 20, 5.5, 0.0, 1.0, WHITE);
                text_c("CERRAR", uc.x + 1.0, uc.y - r - 4.0, 8, c);
            } else if self.pulse >= 1.0 && !self.paused {
                let call = self.mate_calls();
                let r = ur + (t * if call { 14.0 } else { 5.0 }).sin() * if call { 2.0 } else { 1.0 };
                let lent = self.duo_on() && !self.pulse_stays();
                let edge = pal(if lent { 10 } else { 18 });
                draw_poly(uc.x + 0.5, uc.y + 0.5, 24, r, 0.0, Color::new(0.05, 0.1, 0.15, 0.75));
                draw_poly_lines(uc.x + 0.5, uc.y + 0.5, 24, r, 0.0, 1.0, edge);
                draw_poly_lines(uc.x + 0.5, uc.y + 0.5, 24, r - 4.0, t * 2.0, 1.0, alpha(pal(19), 0.6));
                text_c("PULSO", uc.x + 1.0, uc.y + 4.0, 8, pal(19));
                if lent {
                    text_c(self.mate_name(), uc.x + 1.0, uc.y - r - 4.0, 8, pal(10));
                }
            }
        }
    }

    /// La barra del Pulso, qué se puede hacer con él y la placa de tu nave.
    fn draw_pulse_bar(&self, txt: &Txt, mats: &Mats, lx: f32) {
        let t = self.time;
        let blink = (t * 2.5).fract() < 0.65;
        let touch = self.pad.enabled;
        let text = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            gl_use_material(&mats.text_ui);
            txt.draw(s, x, y, size, c);
            gl_use_material(&mats.ui);
        };
        let bw = 62.0;
        draw_rectangle(lx, 31.0, bw, 4.0, pal(24));
        let full = self.pulse >= 1.0;
        let pc = if full {
            if blink {
                pal(19)
            } else {
                pal(18)
            }
        } else {
            pal(17)
        };
        draw_rectangle(lx, 31.0, (bw * self.pulse.min(1.0)).round(), 4.0, pc);
        if self.pulse > 1.0 {
            // segundo pulso guardado
            draw_rectangle(lx, 31.0, (bw * (self.pulse - 1.0).min(1.0)).round(), 4.0, pal(28));
        }
        frame(lx - 1.0, 30.0, bw + 2.0, 6.0, 1.0, pal(23));
        let lent = self.duo_on() && !self.pulse_stays();
        let dark = self.run.form == Form::Eclipse;
        if self.pit_open() {
            let s = if touch { "TOCA CERRAR" } else { "ESPACIO LO CIERRA" };
            text(s, lx, 44.0, 8, if blink { WHITE } else { Form::Eclipse.coat() });
        } else if full && dark && !lent {
            if blink {
                let s = if touch {
                    "PULSO CÓSMICO LISTO"
                } else {
                    "PULSO CÓSMICO · ESPACIO"
                };
                text(s, lx, 44.0, 8, Form::Eclipse.coat());
            }
        } else if full && lent {
            // entre dos, se va para el otro
            let who = self.mate_name();
            if self.mate_calls() {
                let c = if (t * 7.0).fract() < 0.5 { WHITE } else { pal(10) };
                text(&format!("¡{who} TE NECESITA!"), lx, 44.0, 8, c);
            } else if blink {
                text(&format!("PULSO PARA {who}"), lx, 44.0, 8, pal(18));
            }
        } else if full {
            if blink {
                text(
                    if touch {
                        "PULSO LISTO · 2º DEDO"
                    } else {
                        "PULSO LISTO · ESPACIO"
                    },
                    lx,
                    44.0,
                    8,
                    pal(18),
                );
            }
        } else {
            text("PULSO · ROZA BALAS", lx, 44.0, 8, pal(22));
        }
        self.draw_form_plate(txt, mats, lx, 54.0);
        if self.run.form != crate::flota::Form::Own {
            self.draw_debt_pips(lx + self.form_plate_w(txt) + 8.0, 48.0);
        }
    }

    /// La pausa: qué llevas, qué te pega, qué te salva y lo que el Corazón ya sabe.
    fn draw_pause(&self, txt: &Txt, mats: &Mats, info: &Info) {
        let (vw, vh) = (self.screen.x, self.screen.y);
        let cx = (vw * 0.5).round();
        let t = self.time;
        let blink = (t * 2.5).fract() < 0.65;
        let touch = self.pad.enabled;
        let text_c = |s: &str, x: f32, y: f32, size: u16, c: Color| {
            let w = txt.width(s, size);
            gl_use_material(&mats.text_ui);
            txt.draw(s, (x - w * 0.5).round(), y, size, c);
            gl_use_material(&mats.ui);
        };
        draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.02, 0.01, 0.05, 0.68));
        text_c("PAUSA", cx, (vh * 0.14).round(), 16, pal(19));
        text_c(
            if touch { "TOCA II PARA SEGUIR" } else { "P PARA SEGUIR" },
            cx,
            (vh * 0.14).round() + 12.0,
            8,
            pal(21),
        );
        let r = self.sound_rect();
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.05, 0.04, 0.1, 0.9));
        frame(r.x, r.y, r.w, r.h, 1.0, pal(21));
        draw_speaker(vec2(r.x + 9.0, r.y + 7.0), info.mute, t);
        text_c(info.mute.name(), cx + 7.0, r.y + 10.0, 8, pal(20));
        self.draw_lang(txt, mats);
        if let Some(q) = self.fx_rect() {
            draw_rectangle(q.x, q.y, q.w, q.h, Color::new(0.05, 0.04, 0.1, 0.9));
            frame(q.x, q.y, q.w, q.h, 1.0, pal(21));
            let c = if self.fx.soft {
                pal(22)
            } else {
                ramp_color(Ramp::Magenta, 0.8)
            };
            draw_icon(
                &iconos::NOVA,
                vec2(q.x + 9.0, q.y + 7.5),
                1.0,
                Ramp::Magenta,
                if self.fx.soft { 0.4 } else { 1.0 },
            );
            text_c(
                if self.fx.soft {
                    "EFECTOS: SUAVES"
                } else {
                    "EFECTOS: LOCOS"
                },
                cx + 7.0,
                q.y + 10.0,
                8,
                c,
            );
        }
        let mut y = r.y + 46.0;
        if let Some(q) = self.home_rect() {
            // siempre se puede volver
            draw_rectangle(q.x, q.y, q.w, q.h, Color::new(0.05, 0.04, 0.1, 0.9));
            let c = if blink { WHITE } else { pal(18) };
            frame(q.x, q.y, q.w, q.h, 1.0, c);
            let s = match (self.run.form, touch) {
                (Form::Own, true) => "ABRIR EL HANGAR",
                (Form::Own, false) => "V: ABRIR EL HANGAR",
                (_, true) => "VOLVER A TU NAVE",
                (_, false) => "V: VOLVER A TU NAVE",
            };
            text_c(s, cx, q.y + 10.0, 8, c);
            y += 18.0;
        }
        if !self.run.taken.is_empty() {
            text_c("TARJETAS · TODA LA PARTIDA", cx, y, 8, pal(28));
            y += 5.0;
            y += self.draw_taken(txt, mats, cx, y) + 6.0;
        }
        let on: Vec<(usize, &Boost)> = TEMPS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.boosts[*i] > 0.0)
            .collect();
        if !on.is_empty() && y < vh - 90.0 {
            text_c("VENTAJAS CON TIEMPO", cx, y, 8, pal(10));
            y += 11.0;
            for chunk in on.chunks(3) {
                let s: Vec<String> = chunk
                    .iter()
                    .map(|(i, b)| format!("{} {:.0} S", b.name(), self.boosts[*i].ceil()))
                    .collect();
                text_c(&s.join(" · "), cx, y, 8, pal(20));
                y += 9.0;
            }
        }
        // hasta donde empieza el expediente
        let seed = format!("SEMILLA {:08X}", self.run.seed);
        y += 6.0;
        for s in self.ritmo.lines().into_iter().chain([seed]) {
            if y < vh - 68.0 {
                text_c(&s, cx, y, 8, pal(22));
                y += 10.0;
            }
        }
        self.draw_pause_boxes(txt, mats);
        self.draw_duo_pause(txt, mats);
        if touch {
            let [(pc, pr), _] = self.touch_buttons();
            draw_poly(pc.x + 0.5, pc.y + 0.5, 20, pr, 0.0, Color::new(0.05, 0.04, 0.1, 0.9));
            draw_poly_lines(pc.x + 0.5, pc.y + 0.5, 20, pr, 0.0, 1.0, pal(19));
            draw_rectangle(pc.x - 2.0, pc.y - 2.0, 1.0, 5.0, pal(20));
            draw_rectangle(pc.x + 1.0, pc.y - 2.0, 1.0, 5.0, pal(20));
        }
        self.draw_lost(txt, mats);
    }
}

/// Altavoz: con ondas (todo), sin ondas (sin música) o tachado (apagado).
fn draw_speaker(c: Vec2, mute: Mute, t: f32) {
    let p = c.floor();
    let col = pal(if mute == Mute::Off { 22 } else { 20 });
    draw_rectangle(p.x - 5.0, p.y - 2.0, 3.0, 5.0, col);
    for k in 0..4 {
        let k = k as f32;
        draw_rectangle(p.x - 2.0 + k, p.y - 2.0 - k, 1.0, 5.0 + 2.0 * k, col);
    }
    match mute {
        Mute::All => {
            let w = if (t * 2.0).fract() < 0.5 { 3.0 } else { 2.0 };
            draw_rectangle(p.x + 4.0, p.y - w + 1.0, 1.0, w * 2.0 - 1.0, pal(18));
            draw_rectangle(p.x + 6.0, p.y - w, 1.0, w * 2.0 + 1.0, pal(17));
        }
        Mute::NoMusic => draw_rectangle(p.x + 4.0, p.y - 1.0, 1.0, 3.0, pal(18)),
        Mute::Off => {
            for k in 0..5 {
                let k = k as f32;
                draw_rectangle(p.x + 3.0 + k, p.y - 2.0 + k, 1.0, 1.0, pal(8));
                draw_rectangle(p.x + 3.0 + k, p.y + 2.0 - k, 1.0, 1.0, pal(8));
            }
        }
    }
}

/// Agujero negro en píxeles: horizonte, anillo, partículas en órbita y pulso.
fn draw_well(p: Vec2, t: f32, s: f32) {
    let (x, y) = (p.x.floor() + 0.5, p.y.floor() + 0.5);
    draw_poly(x, y, 24, 7.5 * s, 0.0, pal(25));
    draw_poly_lines(x, y, 24, 8.0 * s, 0.0, 1.0, pal(26));
    for k in 0..6 {
        let a = t * 2.2 + k as f32 * TAU / 6.0;
        let q = p + Vec2::from_angle(a) * 12.0 * s;
        draw_rectangle(
            q.x.floor(),
            q.y.floor(),
            1.0,
            1.0,
            pal(if k % 2 == 0 { 29 } else { 11 }),
        );
    }
    let ph = (t * 0.9).fract();
    draw_poly_lines(
        x,
        y,
        28,
        (9.0 + ph * 18.0) * s,
        0.0,
        1.0,
        ramp_color(Ramp::Red, 1.0 - ph),
    );
}
