//! PULSO PIXEL: TRAVESÍA — bucle principal, entradas y pipeline de render.
//!
//! El motor gráfico (`gfx.rs`) es el de Pulso Pixel: resolución virtual baja, terreno con
//! normal map (ahora uno distinto por escenario), luces dinámicas con sombras, bloom, paleta
//! retro y lente gravitacional.

use crate::camara::vista_look;
use crate::dentro::{copy_scale, Pane, Trip, COPIES, FALL};
use crate::ensayo::Ensayo;
use crate::eventos::METEOR_R;
use crate::gfx::*;
use crate::grieta::World;
use crate::juego::*;
use crate::naves::{Part, BIG_CORES, PARTS, SIZES};
use crate::nova::Act;
use crate::sala::Hit;
use crate::sonido::{Audio, Mute, Track};
use crate::sprites::{Art, HERO};
use crate::zonas::Zone;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

pub fn window_conf() -> macroquad::conf::Conf {
    // para probar dos ventanas a la vez o con la forma de un teléfono: PULSO_VENTANA=1278x588
    let size = DEBUG
        .then(|| {
            let v = std::env::var("PULSO_VENTANA").ok()?;
            let (w, h) = v.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .flatten()
        .unwrap_or((1280, 720));
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Pulso Pixel: Travesía · Rust".to_owned(),
            window_width: size.0,
            window_height: size.1,
            high_dpi: true,
            window_resizable: true,
            ..Default::default()
        },
        draw_call_vertex_capacity: 40_000,
        draw_call_index_capacity: 60_000,
        ..Default::default()
    }
}

/// Un solo atlas con todas las piezas (12 tipos × 4 tamaños × 32 ángulos), la nave del
/// jugador y los meteoros (5 tamaños × 2 variantes).
fn build_atlas() -> Atlas {
    let mut arts = Vec::new();
    for p in PARTS {
        for (r, size) in SIZES {
            arts.push((Art::Part(p, r), size));
        }
    }
    arts.push((Art::Hero(1.0), HERO));
    for (lvl, r) in METEOR_R.iter().enumerate() {
        for v in 0..2 {
            let size = (r * 2.0 + 5.0) as usize | 1;
            arts.push((Art::Rock(*r, (lvl * 7 + v * 3 + 1) as u32), size));
        }
    }
    for i in 0..COPIES {
        let k = copy_scale(i);
        arts.push((Art::Hero(k), ((HERO as f32 * k) as usize).max(5) | 1));
    }
    for (r, size) in BIG_CORES {
        arts.push((Art::Part(Part::Core, r), size));
    }
    arts.push((Art::Rock(crate::dinos::ROCK_R, 9), 71));
    arts.push((Art::Mate(1.0), HERO));
    // tus otras versiones, y sus copias cada vez más chicas
    let sized = |w: usize, k: f32| {
        let k = k * crate::flota::FORMS[w].size();
        let side = crate::cascos::BOX[w - 1] as f32;
        (Art::Form(w, k), ((side * k).ceil() as usize).max(5) | 1)
    };
    arts.extend((1..=7).map(|w| sized(w, 1.0)));
    arts.extend(
        (1..=7)
            .flat_map(|w| (0..COPIES).map(move |i| (w, i)))
            .map(|(w, i)| sized(w, copy_scale(i))),
    );
    Atlas::build(&arts)
}

/// Las chispas que hay a la vez, como mucho, cuando se está ahorrando.
const FEW: usize = 900;

/// Cuántos pasos da la barra de carga (uno por shader).
const SHADERS: usize = 56;

/// Bucle principal del juego (lo arranca `start` en lib.rs).
pub async fn run() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64 ^ crate::red::dice());
    let same = crate::guion::seed();
    if let Some(s) = same {
        rand::srand(s);
    }
    let mut guion = crate::guion::Guion::new();
    let chars: Vec<char> = (' '..='~').chain("ÓóÍíÁáÉéÚúÑñÜü×·¡¿«»º".chars()).collect();
    let txt = Txt::new(FONT_TTF, &chars);
    let light_tex = light_texture();
    let white = Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]);
    let atlas = build_atlas();
    let mut meter = crate::carga::Meter {
        txt: &txt,
        atlas: &atlas,
        done: 0,
        total: SHADERS,
    };
    let mats = Mats::load(&mut meter).await;
    if DEBUG && meter.done != SHADERS {
        eprintln!("la barra de carga dice {SHADERS} y son {}", meter.done);
    }
    let palette: [Vec3; 32] = std::array::from_fn(pal3);
    let mut targets: Option<Targets> = None;
    let mut game = Game::new(light_tex.clone());
    game.ritmo.force = DEBUG && std::env::var("PULSO_AHORRO").is_ok();
    let clean = DEBUG && std::env::var("PULSO_LIMPIO").is_ok();
    let (mut show_panel, mut bloom_on, mut lit_on, mut pal_on) = (false, true, true, false);
    let mut fps = 60.0f32;
    let mut last_mouse: Option<Vec2> = None;
    let mut audio = Audio::new();
    let mut mute = Mute::All;
    let bot = DEBUG && std::env::var("PULSO_BOT").is_ok();
    let mut dbg_i = 0usize;
    let mut pilot = crate::bot::Pilot::default();
    let mut reel: Option<Option<std::fs::File>> = None;
    let mut frames = 0u32;
    let mut perfil = crate::perfil::Perfil::new();
    // la otra partida, cuando se ensaya sin nadie más
    let mut other: Option<Ensayo> = None;
    let duo_test = if DEBUG {
        std::env::var("PULSO_DUO").unwrap_or_default()
    } else {
        String::new()
    };
    // cuál de las dos copias del cuadro se escribe ahora
    let mut turn = 0usize;
    // cuando se ahorra: el trozo de mundo que ya está pintado en `ground` y vale para otro cuadro
    let mut kept: Option<Rect> = None;
    // a dónde va lo que se graba (dos copias a la vez graban cada una en la suya)
    let tape_at = if DEBUG {
        std::env::var("PULSO_CINTA").unwrap_or("/tmp/film".into())
    } else {
        String::new()
    };

    loop {
        // para grabar: cada cuadro dura lo mismo aunque la máquina de pruebas sea lenta
        let film = DEBUG && std::path::Path::new(&format!("{tape_at}.on")).exists();
        let real_dt = if film || same.is_some() {
            1.0 / 30.0
        } else {
            get_frame_time().clamp(0.0001, 0.05)
        };
        fps += (1.0 / real_dt - fps) * 0.05;
        let place = match game.rift.inside() {
            Some(w) => w.title().0,
            None => game.run.zone.name(),
        };
        // lo que se graba o se repite cuadro por cuadro no va a su paso: no dice nada
        let playing = game.mode == Mode::Play && !game.paused && game.nest.zoom.is_none() && !film && same.is_none();
        let was = game.ritmo.saving();
        game.ritmo.tick(get_frame_time(), place, playing);
        if DEBUG && was != game.ritmo.saving() {
            eprintln!("AHORRO {} {:?}", !was, game.ritmo.lines());
        }
        game.parts.cap = if game.ritmo.saving() { FEW } else { MAX_PARTICLES };
        if DEBUG && std::env::var("PULSO_MS").is_ok() {
            // para medir: milisegundos por cuadro, uno por renglón
            eprintln!("MS {:.1} t={:.1}", get_frame_time() * 1000.0, get_time());
        }

        // resolución virtual: cada píxel del juego mide `scale` píxeles reales exactos
        let dpi = screen_dpi_scale();
        let (sw, sh) = (screen_width(), screen_height());
        let (pw, ph) = (sw * dpi, sh * dpi);
        let scale = (ph / TARGET_LINES).round().max(1.0);
        let (vw, vh) = (
            ((pw / scale).floor() as u32).max(64),
            ((ph / scale).floor() as u32).max(64),
        );
        if targets.as_ref().is_none_or(|t| t.vw != vw || t.vh != vh) {
            let t = Targets::new(vw, vh);
            game.glass = Some(t.mini.texture.clone());
            targets = Some(t);
        }
        let t = targets.as_ref().unwrap();
        let (dest_w, dest_h) = (vw as f32 * scale / dpi, vh as f32 * scale / dpi);
        let off = vec2(((sw - dest_w) * 0.5).floor(), ((sh - dest_h) * 0.5).floor());
        game.fit_view(vec2(vw as f32, vh as f32));
        let (mx, my) = mouse_position();
        let raw = (vec2(mx, my) - off) * dpi / scale;
        game.mouse = raw.clamp(Vec2::ZERO, game.screen - Vec2::ONE);

        // la travesía entre dos: el compañero del ensayo entra y sale con la sala
        if !duo_test.is_empty() && game.mode == Mode::Title && game.sala.is_none() {
            game.open_sala();
        }
        if let Some(s) = &mut game.sala {
            if std::mem::take(&mut s.rehearse) || duo_test == "ensayo" && other.is_none() {
                other = Ensayo::join(&mut game, light_tex.clone());
            }
        }
        if game.duo.is_none() {
            other = None;
        }
        // toques: el primer dedo arrastra la nave; el segundo suelta el Pulso
        game.pad.pause = false;
        // una tableta que en realidad se maneja con ratón
        if cfg!(target_arch = "wasm32") && is_mouse_button_pressed(MouseButton::Left) && touches().is_empty() {
            game.pad.enabled = false;
        }
        for t in touches() {
            let v = (t.position / dpi - off) * dpi / scale;
            game.pad.enabled = true;
            match t.phase {
                TouchPhase::Started if game.mode == Mode::Play => game.touch_start(t.id, v),
                TouchPhase::Moved | TouchPhase::Stationary => game.touch_move(t.id, v),
                TouchPhase::Ended | TouchPhase::Cancelled => game.touch_end(t.id),
                _ => {}
            }
        }
        if bot {
            game.bot(&mut pilot);
            if film || same.is_some() {
                game.bot(&mut pilot);
            }
        }
        if game.pad.pause && game.mode == Mode::Play {
            game.paused = !game.paused;
            game.duo_paused();
            game.pad.drag_id = None;
        }
        // ratón: arrastrar con el botón izquierdo mueve la nave igual que el dedo
        if !game.pad.enabled && game.mode == Mode::Play && !game.paused && is_mouse_button_down(MouseButton::Left) {
            if let Some(prev) = last_mouse {
                game.orden.arrastre += game.drag_to_world(raw - prev) * MOUSE_SENS;
            }
            last_mouse = Some(raw);
        } else {
            last_mouse = None;
        }

        if is_key_pressed(KeyCode::H) {
            show_panel = !show_panel;
        }
        if is_key_pressed(KeyCode::B) {
            bloom_on = !bloom_on;
        }
        if is_key_pressed(KeyCode::L) {
            lit_on = !lit_on;
        }
        if is_key_pressed(KeyCode::Q) {
            pal_on = !pal_on;
        }
        if (is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape)) && game.mode == Mode::Play {
            game.paused = !game.paused;
            game.duo_paused();
        }
        if game.sala.is_some() && is_key_pressed(KeyCode::Escape) {
            game.sala_do(Hit::Back);
        }
        let start_key = is_key_pressed(KeyCode::Enter);
        // en iPhone un toque también llega como clic
        let click = is_mouse_button_pressed(MouseButton::Left);
        let on_sound = click
            && (matches!(game.mode, Mode::Title | Mode::Over) || (game.mode == Mode::Play && game.paused))
            && grow(game.sound_rect(), 5.0).contains(game.mouse);
        if on_sound || is_key_pressed(KeyCode::M) {
            mute = mute.next();
        }
        let on_lang = click && game.lang_rect().is_some_and(|r| grow(r, 3.0).contains(game.mouse));
        if on_lang || is_key_pressed(KeyCode::I) {
            set_lang(if english() { Lang::Es } else { Lang::En });
        }
        if (click && game.fx_rect().is_some_and(|r| grow(r, 1.0).contains(game.mouse))) || is_key_pressed(KeyCode::F) {
            game.fx.soft = !game.fx.soft;
        }
        let homeward = click && game.home_rect().is_some_and(|r| grow(r, 1.0).contains(game.mouse));
        if homeward || (is_key_pressed(KeyCode::V) && game.mode == Mode::Play) {
            game.go_home();
        }
        let alone = click && game.alone_rect().is_some_and(|r| grow(r, 4.0).contains(game.mouse));
        if alone {
            // ya no se espera al otro
            game.fly_alone();
        } else if (click && !on_sound && !on_lang) || start_key {
            let to_sala = game.duo_rect().is_some_and(|r| grow(r, 4.0).contains(game.mouse));
            match game.mode {
                Mode::Title if game.sala.is_some() && start_key => game.sala_do(Hit::Ready),
                Mode::Title if game.sala.is_some() => game.sala_tap(game.mouse),
                Mode::Title if to_sala && !start_key => game.open_sala(),
                Mode::Title => game.start(),
                Mode::Over if game.over_t > 1.4 && game.duo_on() => game.back_to_sala(),
                Mode::Over if game.over_t > 1.4 => game.start(),
                Mode::Play if click && game.paused => game.pause_tap(game.mouse),
                Mode::Play if click && !game.pad.enabled && !game.paused => {
                    let p = game.mouse;
                    game.duo_tap(p);
                }
                Mode::Pick if game.pick == PickKind::Ship => {
                    if start_key {
                        game.hangar_take();
                    } else {
                        game.hangar_tap(game.mouse);
                    }
                }
                Mode::Pick if game.pick == PickKind::Call => game.choose(0),
                Mode::Pick if !start_key => {
                    if let Some(i) = game.card_rects().iter().position(|r| r.contains(game.mouse)) {
                        game.choose(i);
                    } else if game.reroll_rect().is_some_and(|r| grow(r, 5.0).contains(game.mouse)) {
                        game.reroll();
                    } else if game.extra_rect().is_some_and(|r| grow(r, 5.0).contains(game.mouse)) {
                        game.buy_extra();
                    }
                }
                _ => {}
            }
        }
        if game.mode == Mode::Play && game.duo_busy() {
            // volando a ciegas: del 1 al 5, el carril del otro
            for (i, k) in [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
            ]
            .into_iter()
            .enumerate()
            {
                if is_key_pressed(k) {
                    game.duo_tell(i as u8);
                }
            }
        }
        if game.mode == Mode::Pick {
            if is_key_pressed(KeyCode::R) {
                game.reroll();
            }
            if is_key_pressed(KeyCode::T) {
                game.buy_extra();
            }
            const KEYS: [KeyCode; 8] = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
            ];
            for (i, k) in KEYS.into_iter().enumerate() {
                if is_key_pressed(k) {
                    game.choose(i);
                }
            }
            if game.pick == PickKind::Ship {
                let hit = |v: &[KeyCode]| v.iter().any(|k| is_key_pressed(*k));
                if hit(&[KeyCode::Left, KeyCode::A, KeyCode::Up, KeyCode::W]) {
                    game.hangar_move(-1);
                }
                if hit(&[KeyCode::Right, KeyCode::D, KeyCode::Down, KeyCode::S]) {
                    game.hangar_move(1);
                }
                if hit(&[KeyCode::Space, KeyCode::E]) {
                    game.hangar_take();
                }
                if hit(&[KeyCode::Escape, KeyCode::N]) {
                    game.hangar_skip();
                }
            }
        }
        if DEBUG {
            let zones = [
                Zone::Rust,
                Zone::Coral,
                Zone::Station,
                Zone::Crystal,
                Zone::Corona,
                Zone::Heart,
            ];
            let keys = [
                KeyCode::F5,
                KeyCode::F6,
                KeyCode::F7,
                KeyCode::F8,
                KeyCode::F9,
                KeyCode::F10,
            ];
            for (k, z) in keys.into_iter().zip(zones) {
                if is_key_pressed(k) {
                    game.debug_zone(z);
                }
            }
            if is_key_pressed(KeyCode::F1) {
                game.debug_skip();
            }
            if is_key_pressed(KeyCode::F2) && game.mode == Mode::Play {
                let evs = game.run.zone.events();
                game.start_event(evs[dbg_i % evs.len()]);
                dbg_i += 1;
            }
            if is_key_pressed(KeyCode::F3) {
                game.pulse = 1.0;
            }
            if is_key_pressed(KeyCode::F11) {
                game.debug_kill_boss();
            }
            if is_key_pressed(KeyCode::F12) {
                game.debug_die();
            }
            if let Some(o) = &mut other {
                // al compañero del ensayo también se le puede tumbar y vencerle el jefe
                if is_key_pressed(KeyCode::Insert) {
                    o.game.debug_die();
                }
                if is_key_pressed(KeyCode::Delete) {
                    o.game.debug_kill_boss();
                }
            }
            if is_key_pressed(KeyCode::Backslash) {
                game.debug_phoenix();
            }
            if is_key_pressed(KeyCode::Home) {
                game.debug_powers();
            }
            if is_key_pressed(KeyCode::End) {
                let b = game.bounds;
                if let Some(d) = &mut game.rift.duel {
                    if is_key_down(KeyCode::LeftShift) {
                        d.debug_tide(b);
                    } else {
                        d.debug_clash();
                    }
                } else {
                    game.debug_heart(dbg_i, false);
                    dbg_i += 1;
                }
            }
            if is_key_pressed(KeyCode::PageDown) {
                game.debug_heart(dbg_i, true);
                dbg_i += 1;
            }
            // la T es para el navegador, que no reconoce el apóstrofo
            if is_key_pressed(KeyCode::Apostrophe) || game.mode == Mode::Play && is_key_pressed(KeyCode::T) {
                game.debug_ult(is_key_down(KeyCode::LeftShift));
            }
            if is_key_pressed(KeyCode::F4) && game.mode == Mode::Play {
                use crate::zonas::{Ev, ANOMALIES};
                let i = dbg_i % (ANOMALIES.len() + 2);
                dbg_i += 1;
                game.start_event(match i.checked_sub(ANOMALIES.len()) {
                    None => ANOMALIES[i],
                    Some(0) => Ev::Elite,
                    _ => Ev::Nemesis,
                });
            }
            // teclas de prueba: formaciones, cápsulas, tarjetas y chispas
            if game.mode == Mode::Play {
                use KeyCode::*;
                for (n, k) in [Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, Key0]
                    .into_iter()
                    .enumerate()
                {
                    if is_key_pressed(k) {
                        if is_key_down(LeftShift) {
                            game.collect(crate::mejoras::TEMPS[n]);
                        } else {
                            game.debug_formation(n);
                        }
                    }
                }
                if is_key_pressed(O) {
                    // la nave que sigue; con mayúsculas, el hangar
                    use crate::flota::Form;
                    if is_key_down(LeftShift) {
                        game.flota.due = true;
                    } else {
                        let f = Form::from_id(game.run.form as u8 + 1);
                        if f == Form::Eclipse {
                            game.run.dark = crate::eclipse::Dark::Yours;
                        }
                        game.swap_to(f);
                    }
                }
                if is_key_pressed(C) {
                    game.drop_card(game.player + vec2(60.0, 0.0));
                }
                if is_key_pressed(K) {
                    game.run.sparks += 300;
                }
                if is_key_pressed(Z) {
                    game.start_event(crate::zonas::Ev::Colossus);
                }
                if is_key_pressed(V) {
                    game.open_breach();
                }
                if is_key_pressed(G) {
                    game.begin_ascend();
                }
                if is_key_pressed(J) {
                    game.debug_forge();
                }
                if is_key_pressed(H) {
                    game.bury_relic();
                }
                if is_key_pressed(X) {
                    game.start_event(crate::zonas::Ev::Vista);
                }
                if is_key_pressed(I) {
                    game.start_event(crate::zonas::Ev::Dance);
                }
                if is_key_pressed(Y) {
                    game.debug_lap();
                }
                if is_key_pressed(Period) {
                    game.debug_zone(if is_key_down(LeftShift) { Zone::Hole } else { Zone::Nova });
                }
                if is_key_pressed(Comma) {
                    if game.in_hole() {
                        game.debug_hole();
                    } else {
                        game.debug_nova();
                    }
                }
                if is_key_pressed(Slash) {
                    // un peligro con compañía
                    use crate::zonas::Ev::*;
                    let all = [
                        Lasers, Comets, Storm, Plasma, Press, Flare, Suns, Hole, RockRain, Miners,
                    ];
                    if is_key_down(LeftShift) {
                        let b = game.bounds;
                        for y in [0.35, 0.55] {
                            game.drop_tank(vec2(b.x * 0.72, b.y * y));
                        }
                    } else {
                        game.events.clear();
                        game.start_event(all[dbg_i % all.len()]);
                        dbg_i += 1;
                    }
                }
                if is_key_pressed(LeftBracket) {
                    // la siguiente realidad (con mayúsculas, repite la última)
                    use crate::grieta::WORLDS;
                    if !is_key_down(LeftShift) {
                        dbg_i += 1;
                    }
                    game.events.clear();
                    game.foes.clear();
                    game.debug_rift(WORLDS[dbg_i % WORLDS.len()]);
                }
                if is_key_pressed(Semicolon) {
                    let all = [Zone::Sea, Zone::City, Zone::Eden];
                    game.debug_zone(all[dbg_i % 3]);
                    dbg_i += 1;
                }
                if is_key_pressed(RightBracket) {
                    let n = game.rift.force.map_or(10.0, |f| f + 1.0);
                    game.rift.force = (n < 18.5).then_some(n);
                }
                if is_key_pressed(N) {
                    crate::mundo::invent(&game.run.mind);
                    game.debug_zone(Zone::Wild);
                }
                if is_key_pressed(Equal) {
                    if is_key_down(LeftShift) {
                        for f in game.foes.iter_mut() {
                            f.drill = true;
                        }
                    } else {
                        game.send_thief();
                    }
                }
                if is_key_pressed(Minus) {
                    game.debug_study(is_key_down(LeftShift));
                }
                if is_key_pressed(GraveAccent) {
                    game.coraza.truce = 0.0;
                    game.start_hunt();
                }
                if is_key_pressed(O) {
                    game.debug_portal();
                }
                if is_key_pressed(U) {
                    game.debug_fusion();
                }
                if is_key_pressed(E) {
                    game.debug_event(dbg_i);
                    dbg_i += 1;
                }
            }
        }
        // el teclado y el ratón se traducen a una orden, igual que el dedo
        {
            let held = |a: KeyCode, b: KeyCode| (is_key_down(a) || is_key_down(b)) as u8 as f32;
            let o = &mut game.orden;
            o.dir = vec2(
                held(KeyCode::D, KeyCode::Right) - held(KeyCode::A, KeyCode::Left),
                held(KeyCode::S, KeyCode::Down) - held(KeyCode::W, KeyCode::Up),
            );
            o.lento = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            o.pulso |= is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::X)
                || is_mouse_button_pressed(MouseButton::Right);
            o.ulti |= is_key_pressed(KeyCode::E) || is_mouse_button_pressed(MouseButton::Middle);
            o.cambia |= is_key_pressed(KeyCode::C) || mouse_wheel().1.abs() > 0.1 && !game.pad.enabled;
        }
        perfil.start();
        guion.step(&mut game);
        if DEBUG && std::mem::take(&mut guion.mate) {
            if let Some(o) = &mut other {
                o.game.debug_skip();
            }
        }
        game.update(real_dt);
        if let Some(o) = &mut other {
            o.update(vec2(vw as f32, vh as f32), real_dt);
        }
        let fast = if bot { bot_speed() } else { 1 };
        for _ in 1..fast {
            game.fit_view(vec2(vw as f32, vh as f32));
            game.bot(&mut pilot);
            game.update(1.0 / 60.0);
            if let Some(o) = &mut other {
                o.update(vec2(vw as f32, vh as f32), 1.0 / 60.0);
            }
        }

        // sonido
        let now = if film { frames as f64 / 30.0 } else { get_time() };
        for fx in std::mem::take(&mut game.sfx) {
            audio.play(fx, now, mute);
        }
        let star = game.in_nova();
        let hole = game.in_hole();
        let boss = matches!(game.stage, Stage::Boss | Stage::Warning) && game.run.zone != Zone::Heart && !star && !hole;
        let act = game.nova.act;
        let track = match game.mode {
            Mode::Title => Track::Title,
            _ if game.nest.busy() => Track::Inside,
            _ if game.x.pocket > 0.0 => Track::Pocket,
            Mode::Play if game.rift.inside().is_some() => {
                // la hoja de papel suena como el mundo quieto
                Track::World(match game.rift.inside() {
                    Some(World::Page) => World::Still,
                    w => w.unwrap_or(World::War),
                })
            }
            Mode::Play if boss => Track::Boss,
            Mode::Over => Track::Title,
            _ if hole && act == Act::Out => Track::Title,
            _ if hole && game.hole_deep() => Track::Maw,
            _ if star && act == Act::Dusk => Track::Title,
            _ if star && game.nova.round() => Track::Blast,
            _ if game.run.zone == Zone::Wild => Track::Wild(crate::mundo::world().seed),
            _ if game.run.zone == Zone::Heart && !game.run.motif.is_empty() => {
                crate::sonido::set_motif(&game.run.motif);
                Track::Soul(game.run.seed.wrapping_add(game.run.lap))
            }
            _ => Track::Zone(game.run.zone),
        };
        let duck = match game.mode {
            Mode::Play if game.paused => 0.45,
            // cuando la estrella se apaga, también se apaga la música
            Mode::Play if star && act == Act::Iron => 0.3,
            Mode::Play if star && matches!(act, Act::Fall | Act::Dark) => 0.0,
            Mode::Play if hole && act == Act::Edge => 0.0,
            Mode::Pick => 0.7,
            _ => 1.0,
        };
        // la música de la explosión se compone desde antes: tiene que entrar en el momento justo
        let soon = match game.mode {
            Mode::Play if star && !game.nova.round() => Some(Track::Blast),
            Mode::Play if hole && !game.hole_deep() => Some(Track::Maw),
            _ => None,
        };
        audio.update(real_dt, track, soon, game.intensity(), duck, mute);
        let tape = std::mem::take(&mut audio.tape);
        if film {
            // para ponerle sonido a lo grabado
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(format!("{tape_at}.snd"))
            {
                for l in &tape {
                    let _ = writeln!(f, "{frames} {l}");
                }
            }
            frames += 1;
        } else {
            frames = 0;
        }

        // la cámara: qué trozo de mundo se ve y a qué resolución
        game.fit_view(vec2(vw as f32, vh as f32));
        let area = {
            // en píxeles enteros del mundo: así cada uno del suelo cae justo en el suyo
            let a = game.view_area();
            let (x, y) = (a.x.floor(), a.y.floor());
            Rect::new(x, y, (a.x + a.w).ceil() - x, (a.y + a.h).ceil() - y)
        };
        let fine = if game.cam.fine() { 2.0f32 } else { 1.0 };
        let l = &t.layers[fine as usize - 1];
        let lights = game.shader_lights();

        perfil.mark("cuenta");
        // 1) mapa de luces pequeñas
        set_camera(&rt_camera(&l.light, area));
        clear_background(BLACK);
        gl_use_material(&mats.add);
        let map_lights = game.draw_lightmap(&light_tex);
        gl_use_default_material();

        // en la portada se ven los escenarios desde el espacio
        let title = game.mode == Mode::Title;
        if title {
            let at = vec2(vw as f32 * 0.70, vh as f32 * 0.54);
            if game.zone_b == Zone::Hole {
                draw_hole(&white, t, &mats, &game, at, vec4(vh as f32 * 0.050, 1.41, 1.0, 1.0));
            } else {
                draw_space(&white, t, &mats, &game, game.zone_b, at, 1.0, false);
            }
        }

        perfil.mark("luces");
        // 2) escena: terreno iluminado + mundo
        set_camera(&game.world_camera(&l.scene));
        clear_background(BLACK);
        if title {
            kept = None;
            let k = game.title_fade();
            draw_texture_ex(
                &t.shots[0].texture,
                area.x,
                area.y,
                Color::new(k, k, k, 1.0),
                DrawTextureParams {
                    dest_size: Some(vec2(area.w, area.h)),
                    ..Default::default()
                },
            );
        } else {
            let alt = game.alt_looks();
            // si el otro suelo lo cubre todo, este ni se dibuja
            let covered = alt.iter().any(|a| a.front.z == 0.0);
            let m = &mats.floor;
            let mut lpos = [Vec4::ZERO; MAX_LIGHTS];
            let mut lcol = [Vec4::ZERO; MAX_LIGHTS];
            for (i, l) in lights.iter().enumerate() {
                lpos[i] = vec4(l.pos.x, l.pos.y, l.z, l.radius);
                lcol[i] = vec4(l.color.x, l.color.y, l.color.z, l.intensity);
            }
            let mut boxes = [Vec4::ZERO; MAX_BOXES];
            for (i, b) in game.blocks.iter().take(MAX_BOXES).enumerate() {
                boxes[i] = vec4(b.rect.x.round(), b.rect.y.round(), b.rect.w, b.rect.h);
            }
            // al alejarse, el suelo se abre desde el centro de la pantalla
            let slide = ((game.bounds - game.home_bounds()) * 0.5).floor();
            // con la cámara lejos, la escena va al doble de resolución; el suelo no gana nada con eso:
            // se calcula aparte, un píxel por píxel del mundo, y se copia
            let g = &t.ground;
            let (gw, gh) = (g.texture.width(), g.texture.height());
            let fits = area.w <= gw && area.h <= gh;
            let saving = game.ritmo.saving() && fits;
            let apart = saving
                || fine > 1.0 && fits && area.w * area.h < 0.85 * l.scene.texture.width() * l.scene.texture.height();
            // un cuadro sí y uno no, el fondo es el del cuadro anterior
            let again = saving && kept == Some(area);
            kept = (saving && !again).then_some(area);
            let corner = if again {
                Vec2::ZERO
            } else if apart {
                set_camera(&rt_camera(g, Rect::new(0.0, 0.0, gw, gh)));
                clear_background(BLACK);
                Vec2::ZERO
            } else {
                area.point()
            };
            let sheet = |m: &Material| {
                gl_use_material(m);
                draw_texture_ex(
                    &white,
                    corner.x,
                    corner.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(area.w, area.h)),
                        ..Default::default()
                    },
                );
                gl_use_default_material();
            };
            if !covered && !again {
                m.set_texture("LightMap", l.light.texture.clone());
                m.set_uniform("area", vec4(area.x, area.y, area.w, area.h));
                m.set_uniform("time", game.time);
                m.set_uniform_array("lpos", &lpos[..]);
                m.set_uniform_array("lcol", &lcol[..]);
                m.set_uniform("nlights", lights.len() as f32);
                m.set_uniform_array("boxes", &boxes[..]);
                m.set_uniform("nboxes", game.blocks.len().min(MAX_BOXES) as f32);
                m.set_uniform("lit", if lit_on { 1.0f32 } else { 0.0 });
                m.set_uniform("ambient", game.zone_ambient());
                m.set_uniform("scroll", game.scroll.floor() - slide.x);
                m.set_uniform("lift", slide.y);
                m.set_uniform("zones", game.terrain());
                m.set_uniform("zedge", game.zedge);
                m.set_uniform("bstyle", game.run.zone.box_style());
                m.set_uniform("heat", game.heat);
                let nest = &game.nest;
                let glow = 0.25 + 0.2 * (game.time * 3.0).sin();
                m.set_uniform(
                    "cave",
                    vec4(if nest.depth > 0 { nest.amp } else { 0.0 }, nest.phase, glow, 0.0),
                );
                m.set_uniform("tint", if game.in_nova() { game.nova_wind() } else { nest.tint() });
                let w = crate::mundo::world();
                m.set_uniform("genes", Vec4::from_array(w.genes));
                m.set_uniform("wild_a", w.a);
                m.set_uniform("wild_b", w.b);
                m.set_uniform("wild_e", w.e);
                let (n1, n2) = if game.in_hole() {
                    game.hole_uniforms()
                } else {
                    game.nova.uniforms()
                };
                m.set_uniform("nova", n1);
                m.set_uniform("nova2", n2);
                m.set_uniform_array("past", &game.hole.past[..]);
                sheet(m);
            }
            for a in alt.into_iter().filter(|_| !again) {
                let i = (a.id - crate::suelos::FIRST) as usize;
                let m = if a.id >= crate::suelos::FIRST {
                    &mats.places[i]
                } else {
                    &mats.alt
                };
                m.set_texture("LightMap", l.light.texture.clone());
                m.set_uniform("area", vec4(area.x, area.y, area.w, area.h));
                m.set_uniform("time", game.time);
                m.set_uniform_array("lpos", &lpos[..]);
                m.set_uniform_array("lcol", &lcol[..]);
                m.set_uniform("nlights", lights.len() as f32);
                m.set_uniform_array("boxes", &boxes[..]);
                m.set_uniform("nboxes", game.blocks.len().min(MAX_BOXES) as f32);
                m.set_uniform("lit", if lit_on { 1.0f32 } else { 0.0 });
                m.set_uniform("ambient", a.ambient);
                m.set_uniform("scroll", game.scroll.floor() - slide.x);
                m.set_uniform("lift", slide.y);
                m.set_uniform("bstyle", game.run.zone.box_style());
                m.set_uniform("heat", game.heat);
                m.set_uniform("tint", a.tint);
                m.set_uniform("alt", a.id);
                m.set_uniform("front", a.front);
                m.set_uniform("mood", a.mood);
                m.set_uniform("mood2", a.mood2);
                m.set_uniform("room", game.bounds);
                sheet(m);
            }
            if apart {
                set_camera(&game.world_camera(&l.scene));
                draw_texture_ex(
                    &g.texture,
                    area.x,
                    area.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(area.w, area.h)),
                        source: Some(Rect::new(0.0, 0.0, area.w, area.h)),
                        ..Default::default()
                    },
                );
            }
        }
        perfil.mark("suelo");
        atlas.light(lit_on.then_some((&l.light.texture, area)), game.time);
        game.draw_world(&atlas, &mats);
        perfil.mark("mundo");
        // los textos no giran con el mundo
        let still = Rect::new(-MARGIN, -MARGIN, vw as f32 + 2.0 * MARGIN, vh as f32 + 2.0 * MARGIN);
        set_camera(&rt_camera(&l.scene, still));
        game.draw_labels(&txt, &mats);

        perfil.mark("letras");
        // 3) paleta limitada + 4) bloom
        let res = vec2(l.quant.texture.width(), l.quant.texture.height());
        let few = pal_on || game.retro();
        let pic = if few || game.ink() > 0.01 {
            pass(&l.scene.texture, &l.quant, &mats.quant, |m| {
                m.set_uniform_array("pal", &palette[..]);
                m.set_uniform("res", res);
                m.set_uniform("on", if few { 1.0f32 } else { 0.0 });
                m.set_uniform("ink", game.ink());
            });
            &l.quant.texture
        } else {
            &l.scene.texture
        };
        perfil.mark("paleta");
        pass(&l.scene.texture, &l.b1, &mats.bright, |m| {
            m.set_uniform("texel", vec2(1.0 / res.x, 1.0 / res.y));
            // de día casi todo es claro: solo destella lo que de verdad brilla
            m.set_uniform("threshold", 0.5 + 0.36 * game.daylight());
        });
        blur(&l.b1, &l.b2, &mats.blur);

        perfil.mark("brillo");
        // 5) interfaz a resolución virtual
        set_camera(&rt_camera(&t.ui, Rect::new(0.0, 0.0, vw as f32, vh as f32)));
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        gl_use_material(&mats.ui);
        let info = Info {
            fps,
            vw,
            vh,
            scale,
            panel: show_panel,
            bloom: bloom_on,
            lit: lit_on,
            palette: pal_on,
            shader_lights: lights.len(),
            map_lights,
            mute,
        };
        atlas.light(None, game.time);
        // para sacar fotos sin letreros: PULSO_LIMPIO=1
        if !(DEBUG && clean) {
            game.draw_ui(&atlas, &txt, &mats, &info);
        }
        gl_use_default_material();

        perfil.mark("interfaz");
        // 6) composición: la misma receta para la pantalla y para las copias del cuadro
        let to_px = |p: Vec2| game.to_view(p) * fine;
        let near = fine / game.cam.zoom;
        let mut waves = [Vec4::ZERO; 8];
        for (i, w) in game.waves.iter().rev().take(8).enumerate() {
            let p = to_px(w.pos);
            waves[i] = vec4(p.x, p.y, w.r * near, w.strength);
        }
        let mut wells = [Vec4::ZERO; 4];
        for (i, (p, s)) in game.lenses().iter().take(4).enumerate() {
            let p = to_px(*p);
            wells[i] = vec4(p.x, p.y, *s * near, 0.0);
        }
        let fx = &game.fx;
        let soft = if fx.soft { 0.3 } else { 1.0 };
        let old = 1 - turn;
        // sobre papel, la luz no brilla
        let halo = if bloom_on {
            0.9 * (1.0 - game.ink()) * (1.0 - 0.55 * game.daylight())
        } else {
            0.0
        };
        // lo que se le hace al cuadro que ves (la copia que se guarda va sin nada de esto)
        let edge = if game.shake > 3.0 { 1.0 } else { 0.0 };
        let bend = vec4(fx.glitch, fx.prism + edge, fx.kaleido, fx.swirl) * soft;
        // con el tiempo hacia atrás, los colores se dan la vuelta
        let hue = (fx.hue + 0.46 * game.hole.back) * soft.max(0.6);
        // las estelas también van en la copia: así se acumulan de un cuadro a otro
        let trail = if game.nest.busy() {
            0.0
        } else {
            (fx.trail * soft).min(0.93)
        };
        // el rompecabezas y la boca: no son adorno, son la pelea, así que van aunque pidas calma
        let sheet = game.puzzle().map(|p| (p, p.sheet(vec2(vw as f32, vh as f32) * fine)));
        let maw = game.maw_hole().map(|(c, r, dive)| {
            let c = to_px(c);
            let r = r * near;
            let far = vec2(vw as f32, vh as f32).length() * 0.5 * fine;
            let fall = if fx.soft { 0.0 } else { dive.fract() };
            (vec4(c.x, c.y, r, (far / r.max(1.0)).max(1.5)), fall)
        });
        let comp = |m: &Material, shake: Vec2, on: bool, bloom: f32| {
            let k = on as u8 as f32;
            m.set_texture("Bloom", l.b1.texture.clone());
            m.set_texture("Echo", t.echo[old].texture.clone());
            m.set_uniform("vres", vec2(vw as f32, vh as f32) * fine);
            m.set_uniform("margin", MARGIN * fine);
            m.set_uniform("px", fine);
            m.set_uniform("time", game.time);
            m.set_uniform("shake", shake);
            m.set_uniform_array("waves", &waves[..]);
            m.set_uniform_array("wells", &wells[..]);
            m.set_uniform("bloom", bloom);
            m.set_uniform("warp", if on { 0.0 } else { game.warp });
            m.set_uniform("shade", 1.0 - k);
            m.set_uniform("fx", bend * k);
            let c = to_px(fx.focus);
            m.set_uniform("focus", vec4(c.x, c.y, fx.crack * soft * k, fx.shatter));
            m.set_uniform("rush", fx.rush * soft * k);
            m.set_uniform("hue", hue * k);
            let n = fx.neg.unwrap_or((Vec2::ZERO, 0.0, 0.0));
            let p = to_px(n.0);
            let wide = if fx.neg.is_some() && soft * k > 0.5 {
                90.0 * near
            } else {
                0.0
            };
            m.set_uniform("neg", vec4(p.x, p.y, n.1 * near, wide));
            m.set_uniform("feed", vec4(trail, 0.012 + 0.02 * fx.rush, 0.018, 0.004 * fx.swirl));
            match sheet.as_ref().filter(|_| on) {
                Some((p, (a, t, s))) => {
                    let here = p.tile_of(game.player, game.bounds) as f32;
                    m.set_uniform("grid", vec4(p.cols as f32, p.rows as f32, p.open, here));
                    m.set_uniform_array("tile", &a[..]);
                    m.set_uniform_array("tspin", &t[..]);
                    m.set_uniform_array("tside", &s[..]);
                }
                None => m.set_uniform("grid", Vec4::ZERO),
            }
            let (hole, fall) = maw.unwrap_or((Vec4::ZERO, 0.0));
            m.set_uniform("maw", hole);
            m.set_uniform("dive", if on { fall } else { 0.0 });
        };
        let trails = fx.trail > 0.01;
        if game.wants_echo() || trails {
            pass(pic, &t.echo[turn], &mats.comp, |m| comp(m, Vec2::ZERO, false, halo));
            if game.colossus().is_some() {
                let cell = vec2(1.0 / t.mini.texture.width(), 1.0 / t.mini.texture.height());
                pass(&t.echo[turn].texture, &t.mini, &mats.shrink, |m| {
                    m.set_uniform("cell", cell)
                });
            }
        }
        let snap = game.nest.snap;
        if let Some(k) = snap {
            pass(&t.echo[turn].texture, &t.shots[k], &mats.copy, |_| {});
        }
        let falling = game
            .nest
            .zoom
            .as_ref()
            .filter(|z| matches!(z.trip, Trip::Arrive | Trip::Depart))
            .map(|z| (z.k(), z.trip == Trip::Depart));
        let soft_trip = game.fx.soft;
        if game.nest.swoop && falling.is_some() {
            let screen = vec2(vw as f32, vh as f32);
            let (at, h) = match &game.nest.zoom {
                Some(z) if z.trip == Trip::Depart => {
                    // se evapora mientras la miras: sin masa, la luz deja de doblarse
                    let x = z.t / z.len;
                    let s = |a: f32, b: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
                    let mass = 1.0 - s(0.46, 0.72).powi(2);
                    let dim = 1.0 - 0.45 * s(0.72, 1.0);
                    (vec2(0.5, 0.44), vec4(screen.y * 0.047, 1.38, mass, dim))
                }
                _ => {
                    // de lado se ve la cúpula; la cámara sube hasta quedar justo encima
                    let k = if soft_trip { 0.0 } else { game.nest.landing().0 };
                    let mix = |a: f32, b: f32| a + (b - a) * k;
                    let rim = crate::hoyo::RIM / game.cam.zoom / 2.6;
                    (
                        game.nest.pin.lerp(vec2(0.5, 0.5), k),
                        vec4(mix(screen.y * 0.062, rim), 1.44 * (1.0 - k), 1.0, mix(1.0, 0.62)),
                    )
                }
            };
            draw_hole(&white, t, &mats, &game, at * screen, h);
        } else if let Some((k, after)) = falling {
            let screen = vec2(vw as f32, vh as f32);
            draw_space(
                &white,
                t,
                &mats,
                &game,
                game.run.zone,
                game.nest.pin * screen,
                if soft_trip { 1.0 } else { FALL.powf(k) },
                after,
            );
        }
        perfil.mark("copias");
        let zooming = game.nest.zoom.is_some();
        let shake = if game.shake > 0.4 {
            (rand_dir() * game.shake * gen_range(0.4, 1.0)).round() * fine * soft.max(0.5)
        } else {
            Vec2::ZERO
        };
        // efectos que mueven o repintan todo: el resplandor va con ellos, y se hacen al doble de
        // resolución para que no se les noten los escalones
        let deep = fx.crack * soft > 0.01
            || bend.z > 0.01
            || bend.w.abs() > 0.01
            || hue.abs() > 0.002
            || sheet.is_some()
            || maw.is_some()
            || fx.neg.is_some() && soft > 0.5;
        let any = deep
            || bend.x > 0.01
            || bend.y != 0.0
            || fx.rush * soft > 0.01
            || trail > 0.01
            || waves.iter().any(|w| w.w > 0.001)
            || wells.iter().any(|w| w.z > 0.001);
        let mixed = (any && !zooming).then(|| {
            let to = &t.mix[(deep || fine > 1.0) as usize];
            pass(pic, to, &mats.comp, |m| {
                comp(m, shake, true, if deep { halo } else { 0.0 })
            });
            &to.texture
        });
        perfil.mark("efectos");
        // desde aquí todo va a la pantalla: es el único destino grande y se abre una sola vez
        set_default_camera();
        clear_background(BLACK);
        if zooming {
            draw_zoom(&game, t, turn, &mats, off, scale, dpi);
        } else {
            let seen = vec2(vw as f32, vh as f32) * fine;
            let whole = seen + Vec2::splat(2.0 * MARGIN * fine);
            let m = &mats.show;
            if let Some(tex) = mixed {
                let size = vec2(tex.width(), tex.height());
                m.set_uniform("view", size.extend(0.0));
                m.set_uniform("full", size);
                m.set_uniform("shift", Vec2::ZERO);
            } else {
                m.set_uniform("view", seen.extend(MARGIN * fine));
                m.set_uniform("full", whole);
                m.set_uniform("shift", shake);
            }
            m.set_texture("Bloom", l.b1.texture.clone());
            m.set_texture("UI", t.ui.texture.clone());
            let from = (Vec2::splat(MARGIN * fine) + shake) / whole;
            let span = seen / whole;
            m.set_uniform("halo", vec4(from.x, from.y, span.x, span.y));
            m.set_uniform("bloom", if deep { 0.0 } else { halo });
            m.set_uniform("cells", vec2(vw as f32, vh as f32));
            m.set_uniform("scale", scale / fine);
            m.set_uniform("flash", game.flash.min(0.8) * soft);
            m.set_uniform("warp", game.warp);
            m.set_uniform("ink", if game.mode == Mode::Play { game.ink() } else { 0.0 });
            gl_use_material(m);
            draw_texture_ex(
                mixed.unwrap_or(pic),
                off.x,
                off.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dest_w, dest_h)),
                    ..Default::default()
                },
            );
            gl_use_default_material();
            draw_window(&game, t, &mats, off, scale / dpi);
        }
        if game.wants_echo() || game.fx.trail > 0.01 {
            turn = 1 - turn;
        }
        if snap.is_some() {
            game.nest.snap = None;
            game.nest.taken = true;
        }
        perfil.mark("pantalla");
        perfil.end(&game.where_am_i());
        show_mouse(game.mode != Mode::Play || game.paused);

        guion.shoot();
        if film {
            use std::io::Write;
            let shot = get_screen_data();
            if let Some(f) = reel.get_or_insert_with(|| {
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(format!("{tape_at}.fifo"))
                    .ok()
            }) {
                let _ = f.write_all(&shot.bytes);
            }
        } else {
            reel = None;
        }
        next_frame().await;
    }
}

/// Un escenario visto desde el espacio. `at` es dónde cae el punto de aterrizaje en la
/// pantalla y `mag` cuánto se acercó la cámara. Con `after`, en vez de la estrella se ve la
/// nebulosa que quedó.
#[allow(clippy::too_many_arguments)]
fn draw_space(white: &Texture2D, t: &Targets, mats: &Mats, game: &Game, z: Zone, at: Vec2, mag: f32, after: bool) {
    let (look, [ca, cb, ce]) = vista_look(z);
    let (look, ca) = match z {
        Zone::Nova if after => (11.0, game.nova_wind()),
        Zone::Nova if game.mode == Mode::Title => (10.2, ca),
        _ => (look, ca),
    };
    // el gas de la nebulosa sigue siendo el mismo que tenías alrededor
    let neb = (t.vh as f32 * 0.36 * FALL * game.cam.zoom).ln() - game.nova.flow;
    let g = game.nest.ground;
    pass(white, &t.shots[0], &mats.vista, |m| {
        m.set_uniform("res", vec2(t.vw as f32, t.vh as f32));
        m.set_uniform("time", game.time);
        m.set_uniform("look", look);
        m.set_uniform("pin", vec4(at.x, at.y, g.x, g.y));
        m.set_uniform("mag", mag);
        m.set_uniform("ca", ca);
        m.set_uniform("cb", cb);
        m.set_uniform("ce", ce);
        m.set_uniform("neb", neb);
    });
}

/// Un agujero negro visto desde el espacio. `h`: radio del horizonte en píxeles, inclinación,
/// masa y brillo.
fn draw_hole(white: &Texture2D, t: &Targets, mats: &Mats, game: &Game, at: Vec2, h: Vec4) {
    pass(white, &t.shots[0], &mats.vista, |m| {
        m.set_uniform("res", vec2(t.vw as f32, t.vh as f32));
        m.set_uniform("time", game.time);
        m.set_uniform("look", 12.0f32);
        m.set_uniform("pin", vec4(at.x, at.y, 0.0, 0.0));
        m.set_uniform("mag", 1.0f32);
        m.set_uniform("hole", h);
    });
}

/// La ventana redonda por la que se ve lo que quedó afuera.
fn draw_window(game: &Game, t: &Targets, mats: &Mats, off: Vec2, k: f32) {
    let Some((at, r, flat, photo)) = game.window() else {
        return;
    };
    let screen = vec2(t.vw as f32, t.vh as f32);
    let c = at * screen;
    let ice = vec4(0.75, 0.88, 1.0, 1.0 - flat);
    if photo {
        // la foto entera cabe en la moneda
        let span = Vec2::splat(screen.length() * 0.5) / screen;
        lens(
            &t.shots[crate::hoyo::OUTSIDE].texture,
            mats,
            off,
            k,
            c,
            r,
            (Vec2::splat(0.5), span),
            flat,
            ice,
        );
    } else {
        // al crecer la llena siempre, y se queda en su tamaño cuando ya es tan alta como la pantalla
        let s = (r / (screen.y * 0.5)).min(1.0);
        lens(
            &t.shots[0].texture,
            mats,
            off,
            k,
            c,
            r,
            (Vec2::splat(0.5), Vec2::splat(r / s) / screen),
            flat,
            ice,
        );
    }
}

/// Un disco de pantalla en `c` (píxeles virtuales) con un trozo de `tex`: el centro y el alcance
/// de lo que se ve van de 0 a 1. `flat` dice qué tan derecho se ve y `edge` el color del borde.
#[allow(clippy::too_many_arguments)]
fn lens(tex: &Texture2D, mats: &Mats, off: Vec2, k: f32, c: Vec2, r: f32, cut: (Vec2, Vec2), flat: f32, edge: Vec4) {
    let (mid, span) = cut;
    mats.orb.set_uniform("orb", vec4(mid.x, mid.y, span.x, span.y));
    mats.orb.set_uniform("edge", edge);
    mats.orb.set_uniform("shape", vec2(flat, 1.0 / r.max(1.0)));
    gl_use_material(&mats.orb);
    draw_texture_ex(
        tex,
        off.x + (c.x - r) * k,
        off.y + (c.y - r) * k,
        WHITE,
        DrawTextureParams {
            dest_size: Some(Vec2::splat(2.0 * r * k)),
            ..Default::default()
        },
    );
    gl_use_default_material();
}

/// Un zoom entre niveles: cada foto se dibuja dentro del núcleo de la anterior.
fn draw_zoom(game: &Game, t: &Targets, turn: usize, mats: &Mats, off: Vec2, scale: f32, dpi: f32) {
    let k = scale / dpi;
    let screen = vec2(t.vw as f32, t.vh as f32);
    let white = game.to_view(game.player);
    let calm = game.fx.soft;
    let show = |p: Pane| match p {
        Pane::Shot(i) => &t.shots[i].texture,
        Pane::Space => &t.shots[0].texture,
        Pane::Live => &t.echo[turn].texture,
    };
    for (shot, r, a) in game.nest.view(screen, white, calm) {
        let tex = show(shot);
        let fall = matches!(&game.nest.zoom, Some(z) if matches!(z.trip, Trip::Arrive | Trip::Depart));
        let soft = shot == Pane::Live && fall && r.w < screen.x;
        if soft {
            mats.feather
                .set_uniform("edge", 0.45 * (1.0 - r.w / screen.x).clamp(0.0, 1.0));
            mats.feather.set_uniform("cell", vec2(1.0, 1.0) / r.size());
            gl_use_material(&mats.feather);
        }
        draw_texture_ex(
            tex,
            off.x + r.x * k,
            off.y + r.y * k,
            Color::new(1.0, 1.0, 1.0, a),
            DrawTextureParams {
                dest_size: Some(r.size() * k),
                ..Default::default()
            },
        );
        if soft {
            gl_use_default_material();
        }
    }
    if let Some((pane, c, r)) = game.nest.iris(screen, white).filter(|w| calm && w.2 > 0.5) {
        // a su tamaño: nada se estira ni se acerca, solo se abre
        let g = ramp_color(game.run.zone.ramp(), 0.9);
        let edge = vec4(g.r, g.g, g.b, 1.0);
        lens(
            show(pane),
            mats,
            off,
            k,
            c,
            r,
            (c / screen, Vec2::splat(r) / screen),
            1.0,
            edge,
        );
    }
    if scale >= 3.0 {
        // las mismas líneas que pone la composición normal
        for y in 0..t.vh {
            draw_rectangle(
                off.x,
                off.y + (y + 1) as f32 * k - 1.0 / dpi,
                screen.x * k,
                1.0 / dpi,
                Color::new(0.0, 0.0, 0.0, 0.12),
            );
        }
    }
    draw_window(game, t, mats, off, k);
    gl_use_material(&mats.over);
    draw_texture_ex(
        &t.ui.texture,
        off.x,
        off.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(screen * k),
            ..Default::default()
        },
    );
    gl_use_default_material();
}

fn grow(r: Rect, k: f32) -> Rect {
    Rect::new(r.x - k, r.y - k, r.w + 2.0 * k, r.h + 2.0 * k)
}

/// Cuántos pasos de simulación da el bot por cuadro (solo en las compilaciones de prueba).
fn bot_speed() -> usize {
    std::env::var("PULSO_FAST")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
}
