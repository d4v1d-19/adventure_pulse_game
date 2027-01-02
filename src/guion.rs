//! Para pruebas: partidas que salen siempre iguales, con órdenes y fotos en cuadros exactos.
//!
//! `PULSO_SEMILLA=7` fija el azar y el reloj; `PULSO_GUION="salta@60 mata@900 foto@1200 fin@1201"`
//! da órdenes en esos cuadros (30 por segundo) y `PULSO_FOTOS=/tmp/a` dice dónde se guardan.

use crate::gfx::DEBUG;
use crate::juego::Game;
use macroquad::prelude::*;

pub fn seed() -> Option<u64> {
    DEBUG
        .then(|| std::env::var("PULSO_SEMILLA").ok()?.parse().ok())
        .flatten()
}

#[derive(Default)]
pub struct Guion {
    list: Vec<(u32, String)>,
    pub n: u32,
    shot: Option<String>,
    /// Una foto cada tantos cuadros (0: ninguna).
    every: u32,
    /// Lo mismo para el compañero del ensayo.
    pub mate: bool,
}

impl Guion {
    pub fn new() -> Guion {
        let s = if DEBUG {
            std::env::var("PULSO_GUION").unwrap_or_default()
        } else {
            String::new()
        };
        Guion {
            list: s
                .split_whitespace()
                .filter_map(|w| {
                    let (what, at) = w.split_once('@')?;
                    Some((at.parse().ok()?, what.to_string()))
                })
                .collect(),
            n: 0,
            shot: None,
            every: 0,
            mate: false,
        }
    }

    /// Antes de simular el cuadro.
    pub fn step(&mut self, g: &mut Game) {
        if !DEBUG {
            return;
        }
        self.n += 1;
        let photo = |at: u32| {
            let base = std::env::var("PULSO_FOTOS").unwrap_or("/tmp/foto".into());
            Some(format!("{base}_{at}.png"))
        };
        for (at, what) in &self.list {
            if *at != self.n {
                continue;
            }
            let (w, arg) = what.split_once(':').unwrap_or((what, ""));
            match w {
                "salta" => {
                    g.debug_skip();
                    self.mate = true;
                }
                "mata" => g.debug_kill_boss(),
                "muere" => g.debug_die(),
                "zona" => {
                    if let Some(z) = crate::bot::zone_called(arg) {
                        g.debug_zone(z);
                    }
                }
                "mundo" => {
                    use crate::grieta::WORLDS;
                    g.events.clear();
                    g.foes.clear();
                    // (7: la A4, que no está en la lista de siempre)
                    let n = arg.parse::<usize>().unwrap_or(0);
                    g.debug_rift(if n == 7 {
                        crate::grieta::World::Page
                    } else {
                        WORLDS[n % WORLDS.len()]
                    });
                }
                "choque" => {
                    if let Some(d) = &mut g.rift.duel {
                        d.debug_clash();
                    }
                }
                "onda" => {
                    let c = g.bounds * 0.5;
                    g.push_wave(c, 3.0, 300.0);
                }
                "invencible" => g.invuln = 9999.0,
                "pausa" => g.paused = !g.paused,
                "agarra" => {
                    if let Some(d) = &mut g.rift.duel {
                        d.debug_hold();
                    }
                }
                "poder" => {
                    use crate::definitivas::ULTS;
                    g.run
                        .keep_power(ULTS[arg.parse::<usize>().unwrap_or(0) % ULTS.len()], 1);
                    g.run.ult_charge = 1.0;
                    g.cast_ult();
                }
                "nave" => {
                    use crate::flota::Form;
                    let f = Form::from_id(arg.parse().unwrap_or(0));
                    g.grant_form(f);
                    g.swap_to(f);
                }
                "cambia" => g.orden.cambia = true,
                "pesa" => g.debug_weigh(),
                "llama" => g.debug_call(arg.parse().unwrap_or(0)),
                // para tener varios poderes: «tengo:0134»
                "tengo" => {
                    for c in arg.chars().filter_map(|c| c.to_digit(10)) {
                        g.run.keep_power(crate::definitivas::ULTS[c as usize], 1);
                    }
                    g.run.ult_charge = 1.0;
                }
                "coraza" => g.run.cleared = g.run.cleared.max(1),
                "hangar" => g.flota.due = true,
                // deuda:N le pone N rondas a la nave que traes; rescate la manda a su realidad
                "deuda" => g.run.debt.away[g.run.form as usize] = arg.parse().unwrap_or(2),
                // llamada: la mesa de rutas, con la nave que traes ya debiendo todo
                "llamada" => {
                    g.run.debt.away[g.run.form as usize] = 9;
                    g.foes.clear();
                    g.stage = crate::juego::Stage::Clear;
                    g.offer_routes();
                }
                // pierde:N apaga la realidad de la nave N
                "pierde" => g.run.debt.lost |= 1 << arg.parse::<u8>().unwrap_or(3),
                // bis:1 deja esperando al que gira el mundo para cuando caiga el jefe (bis:0, al forjado)
                "bis" => g.run.encore = Some(crate::forja::encore(arg == "1")),
                "rescate" => {
                    let f = g.run.form;
                    g.begin_rescue(f);
                }
                "casa" => g.go_home(),
                "rutas" => {
                    // la mesa cuando ya se abrió el agujero negro, o después de tantos escenarios
                    use crate::sellos::{seals, Seal};
                    use crate::zonas::Zone;
                    g.run.visited = vec![
                        Zone::Rust,
                        Zone::Sea,
                        Zone::City,
                        Zone::Coral,
                        Zone::Nova,
                        Zone::Wild,
                        Zone::Station,
                        Zone::Crystal,
                        Zone::Hole,
                        Zone::Eden,
                        Zone::Corona,
                    ];
                    g.run.visited.truncate(arg.parse().unwrap_or(9));
                    let gone = g.run.visited.clone();
                    let broken = seals(g.run.lap).iter().copied().filter(|s| match s {
                        Seal::Place(z) => gone.contains(z),
                        Seal::Last(l) => gone.contains(&l.zone()),
                    });
                    g.run.seals = broken.collect();
                    g.offer_routes_now();
                }
                "pulso" => {
                    g.pulse = g.pulse.max(1.0);
                    g.orden.pulso = true;
                }
                "abuso" => g.run.abuse = arg.parse().unwrap_or(0.0),
                // ya las traes todas; o te acabas de ganar una
                "flota" => crate::flota::FORMS.into_iter().for_each(|f| g.grant_form(f)),
                "gana" => {
                    let p = g.player + vec2(40.0, -20.0);
                    g.earn_form(crate::flota::Form::from_id(arg.parse().unwrap_or(1)), p);
                }
                "rescata" => {
                    let p = g.player;
                    g.free_dark(p);
                }
                "ve" => g.hangar_show(arg.parse().unwrap_or(0)),
                "elige" => {
                    g.pick_t = 9.0;
                    g.hangar_pick(arg.parse().unwrap_or(0));
                }
                "cartas" => {
                    // las tres que siguen a la que se diga
                    use crate::definitivas::ULTS;
                    g.run
                        .keep_power(ULTS[arg.parse::<usize>().unwrap_or(0) % ULTS.len()], 1);
                    g.debug_powers();
                }
                "foto" => self.shot = photo(*at),
                "cada" => self.every = arg.parse().unwrap_or(0),
                "fin" => std::process::exit(0),
                _ => eprintln!("guion: no sé qué es {what}"),
            }
        }
        if self.every > 0 && self.n.is_multiple_of(self.every) {
            self.shot = photo(self.n);
        }
    }

    /// Con el cuadro ya dibujado.
    pub fn shoot(&mut self) {
        if let Some(f) = self.shot.take() {
            get_screen_data().export_png(&f);
        }
    }
}
