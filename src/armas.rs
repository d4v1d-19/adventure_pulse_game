//! Con qué pegas tú: cuánto daño hizo cada arma en la partida y cuánto haces por segundo.
//!
//! De aquí sale la fuerza de tus definitivas, y es lo que el Corazón estudia para aprender a
//! resistirte.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    #[default]
    Cannon,
    Missile,
    Laser,
    Bolt,
    /// Escoltas, copias, órbitas: todo lo que dispara al lado tuyo.
    Drone,
    /// La habilidad definitiva.
    Power,
}

pub const TOOLS: usize = 6;
pub const ALL_TOOLS: [Tool; TOOLS] = [
    Tool::Cannon,
    Tool::Missile,
    Tool::Laser,
    Tool::Bolt,
    Tool::Drone,
    Tool::Power,
];

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::Cannon => "CAÑÓN",
            Tool::Missile => "MISILES",
            Tool::Laser => "LÁSER",
            Tool::Bolt => "RAYOS",
            Tool::Drone => "ESCOLTAS",
            Tool::Power => "DEFINITIVA",
        }
    }
}

#[derive(Default, Clone)]
pub struct Arsenal {
    pub dealt: [f32; TOOLS],
    acc: f32,
    clock: f32,
    /// Daño por segundo de tu fuego normal, suavizado: sube rápido y baja despacio.
    pace: f32,
    /// Lo mismo, pero solo desde `mark`: cuánto y durante cuántos segundos.
    sum: f32,
    busy: f32,
}

impl Arsenal {
    pub fn deal(&mut self, t: Tool, dmg: f32) {
        self.dealt[t as usize] += dmg;
        if t != Tool::Power {
            self.acc += dmg;
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock < 1.0 {
            return;
        }
        let v = self.acc / self.clock;
        if v > 0.0 {
            self.sum += self.acc;
            self.busy += self.clock;
        }
        self.clock = 0.0;
        self.acc = 0.0;
        if v > 0.0 {
            let k = if v > self.pace { 0.16 } else { 0.03 };
            self.pace += (v - self.pace) * k;
        }
    }

    /// Lo que haces por segundo cuando de verdad le estás pegando a algo.
    pub fn pace(&self) -> f32 {
        self.pace.max(4.0)
    }

    /// Empieza a medir de cero: contra un solo jefe no se pega igual que contra una oleada.
    pub fn mark(&mut self) {
        self.sum = 0.0;
        self.busy = 0.0;
    }

    /// Lo que has hecho por segundo desde `mark`, contando solo los segundos en que pegaste.
    pub fn rate(&self) -> f32 {
        if self.busy > 6.0 {
            (self.sum / self.busy).max(4.0)
        } else {
            self.pace() * 0.8
        }
    }

    /// Tu arma favorita y qué parte del daño hace.
    pub fn top(&self) -> Option<(Tool, f32)> {
        let all: f32 = self.dealt.iter().sum();
        if all < 1.0 {
            return None;
        }
        ALL_TOOLS
            .into_iter()
            .max_by(|a, b| self.dealt[*a as usize].total_cmp(&self.dealt[*b as usize]))
            .map(|t| (t, self.dealt[t as usize] / all))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mide_lo_que_pegas() {
        let mut a = Arsenal::default();
        for k in 0..(60 * 40) {
            a.tick(1.0 / 60.0);
            if k % 6 == 0 {
                a.deal(Tool::Cannon, 2.0);
            }
            if k % 60 == 0 {
                a.deal(Tool::Missile, 4.0);
            }
        }
        // 20 del cañón y 4 de los misiles por segundo
        assert!((a.pace() - 24.0).abs() < 2.5, "{}", a.pace());
        let (t, k) = a.top().unwrap();
        assert!(t == Tool::Cannon && k > 0.8);
        // la definitiva no cuenta para el ritmo: si no, cada una haría más fuerte a la siguiente
        a.deal(Tool::Power, 5000.0);
        a.tick(1.1);
        assert!(a.pace() < 26.0);
    }
}
