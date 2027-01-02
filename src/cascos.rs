//! Los cascos de tus otras versiones, en chiquito: los que van en el atlas para las copias, las
//! lecturas y las siluetas. De cerca y en vuelo las pinta `flota.glsl`.
//!
//! Cada función da la altura, el tono, la pintura (0 casco, 1 adorno, 2 vidrio, 3 fierro, 4 fuego,
//! 5 el Pulso) y si brilla sola, en el punto `q` en píxeles, con la nariz hacia +x.

use macroquad::prelude::*;
use std::f32::consts::PI;

type Px = Option<(f32, f32, usize, bool)>;

/// Lado del dibujo de cada una, a tamaño natural.
pub const BOX: [usize; 8] = [25, 29, 31, 33, 23, 23, 27, 29];

/// Su contorno.
pub const EDGE: [[f32; 3]; 8] = [
    [0.045, 0.035, 0.130],
    [0.100, 0.034, 0.050],
    [0.032, 0.072, 0.056],
    [0.045, 0.018, 0.066],
    [0.200, 0.225, 0.330],
    [0.010, 0.065, 0.120],
    [0.060, 0.045, 0.100],
    // a la oscura le da la vuelta la luz
    [0.620, 0.250, 0.170],
];

pub const PAINTS: [[[u32; 6]; 6]; 8] = [
    // la de la noche
    [
        [0x161238, 0x2b2466, 0x4a3f9c, 0x7a6fd0, 0xb9b2f2, 0xf2f0ff],
        [0x7a4a10, 0xb87a1c, 0xe8ad34, 0xffd866, 0xfff2b0, 0xffffff],
        [0x5a2c0c, 0xa85a14, 0xf09a2c, 0xffc95c, 0xfff0b4, 0xffffff],
        [0x120f2c, 0x231e4c, 0x3a3270, 0x584e98, 0x8a80c4, 0xd8d2f8],
        [0x3a2a8c, 0x6a4ad8, 0x9a7cff, 0xc8b4ff, 0xeee4ff, 0xffffff],
        [0x7a1233, 0xb81d47, 0xe83a5f, 0xff7a86, 0xffc2b8, 0xffffff],
    ],
    // la de la guerra
    [
        [0x3a0e14, 0x6a1c1e, 0xa0342c, 0xcc5a40, 0xe8926a, 0xffdcb8],
        [0x6a5a3c, 0xa08c5c, 0xd2be88, 0xeee0b4, 0xfcf6dc, 0xffffff],
        [0x141c2c, 0x24405c, 0x3c7498, 0x74b4cc, 0xc4ecf4, 0xffffff],
        [0x1c1a1e, 0x38343a, 0x5c565c, 0x8a8280, 0xbab0a6, 0xf0e8dc],
        [0x7a1f1c, 0xc2401c, 0xf0761c, 0xffab35, 0xffe07a, 0xffffff],
        [0x5a3c10, 0x94681c, 0xcc9a34, 0xf0c65c, 0xffe8a0, 0xffffff],
    ],
    // la de los dinosaurios
    [
        [0x10261a, 0x1f4a2a, 0x3c7a3a, 0x74ac4c, 0xb6d878, 0xf2ffcc],
        [0x4a160c, 0x8a2c14, 0xc85020, 0xf08438, 0xffc070, 0xfff0cc],
        [0x3a1c08, 0x8a5010, 0xe09a1c, 0xffd23c, 0xfff4a0, 0xffffff],
        [0x4a4030, 0x7c6c50, 0xb0a080, 0xdccfae, 0xf6eed8, 0xffffff],
        [0x8a1c0c, 0xd8481c, 0xff8a24, 0xffc848, 0xfff2a4, 0xffffff],
        [0x7a1233, 0xb81d47, 0xe83a5f, 0xff7a86, 0xffc2b8, 0xffffff],
    ],
    // la del trono
    [
        [0x0e0a1a, 0x221634, 0x3c2856, 0x62447e, 0x9a78b0, 0xe4ccf0],
        [0x5a300a, 0x96601a, 0xd09a2a, 0xf8cc4c, 0xffeea0, 0xffffff],
        [0x3c0612, 0x740e22, 0xb01c34, 0xdc3c4c, 0xf67c78, 0xffd0c4],
        [0x141018, 0x2a222e, 0x4a3e4c, 0x746470, 0xa8969c, 0xe8dcd8],
        [0x8a1c0c, 0xd8481c, 0xff8a24, 0xffc848, 0xfff2a4, 0xffffff],
        [0x7a0a1c, 0xc01832, 0xf23c50, 0xff7a78, 0xffd0b8, 0xffffff],
    ],
    // la de papel
    [
        [0x6c7490, 0x9aa4bc, 0xc4ccd8, 0xe2e6ea, 0xf6f6f2, 0xffffff],
        [0x3a6cb0, 0x5a90d0, 0x86b4e4, 0xb4d2f0, 0xdcecfa, 0xffffff],
        [0xb02c3c, 0xd84a54, 0xf0747a, 0xf8a4a4, 0xfcd0cc, 0xffffff],
        [0x4c5470, 0x767e98, 0xa4acc0, 0xccd2dc, 0xe8ecf0, 0xffffff],
        [0xffffff, 0xffffff, 0xffffff, 0xffffff, 0xffffff, 0xffffff],
        [0x7a1233, 0xb81d47, 0xe83a5f, 0xff7a86, 0xffc2b8, 0xffffff],
    ],
    // la de luz
    [
        [0x04060e, 0x070c1c, 0x0c162e, 0x142444, 0x1e3a60, 0x3a6c98],
        [0x0a5a80, 0x1090b8, 0x18c8e8, 0x40f0ff, 0xa8ffff, 0xffffff],
        [0x3a0a4a, 0x7a1488, 0xc024c0, 0xff50e0, 0xffa8f4, 0xffffff],
        [0x0a3a5a, 0x105a84, 0x1480ac, 0x20a8d0, 0x60d8f0, 0xffffff],
        [0x7a1488, 0xc024c0, 0xff50e0, 0xff8cec, 0xffd8fa, 0xffffff],
        [0x7a1488, 0xc024c0, 0xff50e0, 0xff8cec, 0xffd8fa, 0xffffff],
    ],
    // la del reloj: aguja de acero pavonado, latón, carátula crema
    [
        [0x0c1424, 0x18304c, 0x2c5278, 0x4c82a8, 0x8cbcd4, 0xe0f4fc],
        [0x5a3a0c, 0x94661a, 0xcc9a30, 0xf0c858, 0xffeaa0, 0xffffff],
        [0x6a5a44, 0xa8987a, 0xd8ccae, 0xf0e8d0, 0xfcf8ec, 0xffffff],
        [0x14121a, 0x2a2630, 0x4a4450, 0x787080, 0xa8a0ac, 0xe8e0e8],
        [0x8a1c0c, 0xd8481c, 0xff8a24, 0xffc848, 0xfff2a4, 0xffffff],
        [0x7a1233, 0xb81d47, 0xe83a5f, 0xff7a86, 0xffc2b8, 0xffffff],
    ],
    // la que cayó
    [
        [0x05030c, 0x0d091b, 0x1a122f, 0x2f224c, 0x58427a, 0xba96c4],
        [0x4a144a, 0xa02e48, 0xee6e3a, 0xffb85c, 0xffe8aa, 0xfffef0],
        [0x05030c, 0x0d091b, 0x1a122f, 0x2f224c, 0x58427a, 0xba96c4],
        [0x0a0710, 0x181222, 0x2c223a, 0x483a58, 0x6e5e7e, 0xb4a4be],
        [0xa02e48, 0xee6e3a, 0xffb85c, 0xffe8aa, 0xfffef0, 0xffffff],
        [0xa02e48, 0xee6e3a, 0xffb85c, 0xffe8aa, 0xfffef0, 0xffffff],
    ],
];

/// Media cúpula: 0 en la orilla (`d` = 0) y `w` hacia adentro.
fn dome(d: f32, w: f32) -> f32 {
    let t = (-d / w).clamp(0.0, 1.0);
    (t * (2.0 - t)).sqrt() * w
}

fn tube(y: f32, w: f32) -> f32 {
    let k = y / w;
    (1.0 - k * k).max(0.0).sqrt() * w
}

fn cap(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (p - a - ab * t).length()
}

/// Cuál casco: 1 la de la noche, 2 la guerra, 3 los dinosaurios, 4 el trono, 5 papel, 6 luz, 7 la
/// del reloj, 8 la que cayó al agujero negro.
pub fn hull(which: usize, q: Vec2) -> Px {
    match which {
        1 => moon(q),
        2 => biplane(q),
        3 => beast(q),
        4 => throne(q),
        5 => crane(q),
        6 => arrow(q),
        7 => clock(q),
        _ => claw(q),
    }
}

fn moon(q: Vec2) -> Px {
    let (x, y) = (q.x, q.y.abs());
    // el farol
    let c = vec2((x - 3.2) / 2.3, y / 1.35).length();
    if c < 1.0 {
        return Some((3.0 + dome(c - 1.0, 1.0) * 1.6, 1.12, 2, false));
    }
    if vec2(x + 1.7, y).length() < 1.1 {
        return Some((3.2, 1.0, 5, true));
    }
    // el cuerpo: una gota
    let w = if x > 1.0 {
        2.35 * (1.0 - ((x - 1.0) / 8.6).clamp(0.0, 1.0)).powf(0.8)
    } else {
        2.35 - 0.10 * (1.0 - x)
    };
    if x > -8.5 && x < 9.4 && y < w {
        let paint = if x > 7.2 {
            1
        } else if x < -6.6 {
            3
        } else {
            0
        };
        return Some((1.7 + tube(y, w), if c < 1.42 { 0.58 } else { 1.1 }, paint, false));
    }
    // la luna
    let a = 10.2 - vec2(x + 1.5, y).length();
    let b = vec2(x - 4.2, y).length() - 9.2;
    if a > 0.0 && b > 0.0 {
        let h = 0.7 + dome(-a.min(b), 2.6) * 0.62;
        if b < 1.0 {
            return Some((h, 1.35, 1, false));
        }
        if a < 1.0 && x < -3.0 {
            return Some((h, 0.86, 3, false));
        }
        return Some((h, 1.02 + 0.10 * (y * 1.3 + x).sin(), 0, false));
    }
    None
}

fn biplane(q: Vec2) -> Px {
    let (x, y) = (q.x, q.y.abs());
    // hélice y motor
    if x > 9.6 && x < 10.9 && y < 6.2 {
        return Some((
            1.6,
            if y > 4.6 { 1.25 } else { 0.95 },
            if y > 4.4 { 1 } else { 3 },
            false,
        ));
    }
    if x > 9.2 && x < 11.6 && y < 0.9 {
        return Some((3.2, 1.2, 5, false));
    }
    if x > 6.2 && x <= 9.6 && y < 3.1 {
        let tone = if (y * 1.4 + 0.3) as i32 % 2 == 1 { 0.62 } else { 1.1 };
        return Some((2.0 + tube(y, 3.1) * 0.8, tone, if x > 8.4 { 5 } else { 3 }, false));
    }
    // las ametralladoras
    if x > 1.4 && x <= 6.8 && (y - 1.35).abs() < 0.55 {
        return Some((4.6, if x < 5.6 { 0.8 } else { 1.2 }, 3, false));
    }
    // el piloto
    let c = vec2((x + 1.7) / 1.9, y / 1.45).length();
    if c < 1.0 {
        let head = c < 0.55;
        return Some((
            3.4 + dome(c - 1.0, 1.0),
            if head { 1.0 } else { 0.5 },
            if head { 1 } else { 3 },
            false,
        ));
    }
    // ala de arriba
    let out = (x - 3.4).abs();
    let round = (out - 1.1).max(0.0).powi(2) + (y - 11.3).max(0.0).powi(2);
    if out < 2.35 && y < 12.6 && (y < 11.3 || round < 1.4) {
        let h = 3.0 + dome((out - 2.35).max(y - 12.6), 1.1) * 0.7;
        if y > 8.3 && y < 10.1 {
            return Some((h, 1.12, 1, false));
        }
        return Some((h, 1.1, 0, false));
    }
    // fuselaje de lona
    let w = 2.3 - 0.10 * (-x - 1.0).max(0.0);
    if x > -9.6 && x <= 6.4 && y < w {
        let rib = (-x * 0.5 + 20.0) as i32 % 3 == 0;
        return Some((1.6 + tube(y, w) * 0.9, if rib { 0.82 } else { 1.05 }, 0, false));
    }
    if x > -1.0 && x <= 1.1 && (y - 7.2).abs() < 0.55 {
        return Some((1.4, 0.9, 3, false));
    }
    // ala de abajo, en sombra
    if (x + 2.9).abs() < 1.95 && y < 10.4 {
        let h = 0.7 + dome(((x + 2.9).abs() - 1.95).max(y - 10.4), 1.0) * 0.6;
        let band = y > 6.9 && y < 8.4;
        return Some((h, if band { 0.80 } else { 0.74 }, band as usize, false));
    }
    if x > -7.0 && x <= -4.8 && (y - 3.7).abs() < 1.0 {
        return if x < -6.0 {
            Some((1.0, 1.0, 4, true))
        } else {
            Some((1.1 + tube(y - 3.7, 1.0), 0.8, 3, false))
        };
    }
    if x > -11.6 && x <= -8.6 && y < 4.7 - 0.4 * (-x - 10.0).max(0.0) {
        let tip = y >= 3.2;
        return Some((1.2, if tip { 1.15 } else { 1.0 }, tip as usize, false));
    }
    None
}

fn beast(q: Vec2) -> Px {
    let (x, y) = (q.x, q.y.abs());
    if vec2(x - 8.0, y - 1.45).length() < 0.8 {
        return Some((4.0, 1.0, 4, true));
    }
    if vec2(x + 2.2, y).length() < 1.1 {
        return Some((5.4, 1.0, 5, true));
    }
    // cabeza y pico
    if x > 5.6 && x < 14.4 {
        let w = if x > 7.2 {
            2.5 * (1.0 - ((x - 7.2) / 7.4).clamp(0.0, 1.0)).powf(0.9)
        } else {
            1.7 + 0.5 * (x - 5.6)
        };
        if y < w {
            return Some((2.6 + tube(y, w) * 0.9, 1.15, if x > 10.0 { 3 } else { 0 }, false));
        }
    }
    if x > 0.6 && x <= 8.0 && y < 0.95 {
        return Some((4.6, 1.25, 1, false));
    }
    // cuerpo con escamas
    let w = 3.1 * (1.0 - ((x - 0.2) / 8.2).powi(2)).max(0.0).sqrt();
    if y < w {
        let odd = ((x * 0.75 + 40.0) as i32 + (y * 0.8) as i32) % 2 == 1;
        return Some((2.0 + tube(y, w) * 0.95, if odd { 1.12 } else { 0.88 }, 0, false));
    }
    // cola con punta de lanza
    if x > -14.8 && x < -6.0 {
        let mut w = 0.6 + 0.17 * (x + 14.0);
        let tip = x < -11.4;
        if tip {
            w = w.max(2.2 * (1.0 - (x + 12.8).abs() / 2.0));
        }
        if y < w {
            return Some((1.4 + tube(y, w) * 0.6, 1.05, tip as usize, false));
        }
    }
    if cap(vec2(x, y), vec2(5.6, 7.3), vec2(8.2, 7.9)) < 0.6 {
        return Some((2.6, 1.25, 3, false));
    }
    // alas
    if y > 1.8 && y < 13.6 {
        let near = y < 7.2;
        let front = if near {
            2.6 + (y - 1.8) * 0.62
        } else {
            5.95 - (y - 7.2) * 1.62
        };
        let back = -7.4 + 2.6 * (PI * ((y - 1.8) / 3.93).fract()).sin() + 0.10 * y;
        if x > back && x < front {
            let lead = (front - x) * if near { 0.85 } else { 0.53 };
            if lead < 1.35 {
                return Some((2.5 - 0.06 * y, 1.15, 0, false));
            }
            if [5.75, 9.65]
                .iter()
                .any(|k| cap(vec2(x, y), vec2(4.4, 7.0), vec2(-7.0, *k)) < 0.42)
            {
                return Some((1.5, 0.80, 1, false));
            }
            let u = (x - back) / (front - back);
            return Some((0.7 - 0.03 * y, 0.92 + 0.34 * u, 1, false));
        }
    }
    None
}

fn throne(q: Vec2) -> Px {
    let (x, yy) = (q.x, q.y);
    let y = yy.abs();
    let r = q.length();
    if r < 2.5 {
        return if y < 0.55 && x.abs() < 1.9 {
            Some((4.2, 0.35, 3, false))
        } else {
            Some((4.6 - 0.2 * r, 1.0, 5, true))
        };
    }
    if r < 3.7 {
        return Some((4.4, if r < 2.9 { 0.7 } else { 1.15 }, 1, false));
    }
    // la corona: cinco puntas con su perla
    for (a, l) in [(0.0f32, 14.4f32), (0.50, 13.2), (0.98, 11.8)] {
        let (s, c) = a.sin_cos();
        let u = x * c + y * s;
        let v = (-x * s + y * c).abs();
        let pearl = vec2(u - l + 1.0, v).length();
        if pearl < 1.25 {
            return Some((3.4 + dome(pearl - 1.25, 1.0), 1.1, 5, a == 0.0));
        }
        if u > 6.4 && u < l - 1.0 && v < 2.0 * (1.0 - (u - 6.4) / (l - 6.0)) {
            return Some((2.6 + tube(v, 2.0) * 0.5, 1.12, 1, false));
        }
    }
    // cuerpo: ocho lados
    let o = x.abs().max(y).max((x.abs() + y) * std::f32::consts::FRAC_1_SQRT_2);
    if o < 7.6 {
        let h = 2.0 + dome(o - 7.6, 2.2) * 0.75;
        if o > 6.5 {
            return Some((h, 1.12, 1, false));
        }
        if o < 5.0 {
            let odd = (y.atan2(x) * 3.2 + 20.0) as i32 % 2 == 1;
            return Some((h + 0.4, if odd { 0.95 } else { 0.72 }, 0, false));
        }
        return Some((h, 1.05, 0, false));
    }
    // hombreras con cañón
    let c = vec2((x + 1.6) / 4.4, (y - 11.0) / 2.9).length();
    if c < 1.0 {
        let rim = c > 0.72;
        return Some((
            2.0 + dome(c - 1.0, 0.6) * 2.0,
            if rim { 1.15 } else { 0.98 },
            rim as usize,
            false,
        ));
    }
    if x > 2.4 && x < 8.2 && (y - 11.0).abs() < 1.25 {
        let tip = x >= 6.9;
        return Some((
            1.9 + tube(y - 11.0, 1.25),
            if tip { 1.2 } else { 1.0 },
            if tip { 1 } else { 3 },
            false,
        ));
    }
    if x > -4.4 && x < 1.6 && y > 6.0 && y < 9.0 {
        return Some((1.4, 0.8, 3, false));
    }
    // la capa
    if x > -14.6 && x < -5.0 && y < 9.2 + 0.12 * (x + 6.0) {
        let end = -13.4 + 1.1 * (y * 1.15).sin().abs();
        if x > end {
            return Some((
                1.0 + 0.45 * (y * 1.9).sin(),
                1.0,
                if x < end + 1.0 { 1 } else { 2 },
                false,
            ));
        }
    }
    if x > -8.4 && x <= -5.4 && (y - 11.0).abs() < 1.3 {
        return Some((1.0, 1.0, 4, true));
    }
    None
}

fn crane(q: Vec2) -> Px {
    let (x, yy) = (q.x, q.y);
    let y = yy.abs();
    let up = yy < 0.0;
    let pick = |a: f32, b: f32| if up { a } else { b };
    if vec2(x + 1.7, y).length() < 1.0 {
        return Some((3.8, 1.0, 5, true));
    }
    // cuello, y la cabeza doblada hacia un lado
    if cap(q, vec2(9.0, -0.3), vec2(10.6, 1.5)) < 0.62 {
        return Some((2.2, 1.0, 2, false));
    }
    if x > 2.4 && x < 9.8 && y < 2.0 * (1.0 - (x - 2.4) / 8.4) + 0.2 {
        return Some((pick(2.8, 1.5), pick(1.15, 0.74), 0, false));
    }
    if x > -10.6 && x < -2.4 && y < 2.0 * (1.0 - (-2.4 - x) / 8.4) + 0.1 {
        return Some((pick(2.2, 1.1), pick(1.08, 0.70), 0, false));
    }
    if x.abs() / 4.8 + y / 2.4 < 1.0 {
        return Some((3.6 - 1.2 * y, pick(1.2, 0.92), 0, false));
    }
    // alas: dos caras y un doblez
    if y > 0.5 && y < 11.4 {
        let u = (y - 0.5) / 10.9;
        let front = 4.6 - 7.4 * u - (PI * u).sin();
        let back = -4.9 + 1.6 * u;
        if x > back && x < front {
            let m = back + (front - back) * 0.52;
            if (x - m).abs() < 0.40 && u < 0.9 {
                return Some((2.0 - 0.1 * y, 0.66, 3, false));
            }
            let f = x > m;
            let tone = if f { 1.17 } else { 0.86 } * pick(1.0, 0.92);
            return Some((if f { 2.2 } else { 1.2 } - 0.09 * y, tone, 0, false));
        }
    }
    None
}

fn arrow(q: Vec2) -> Px {
    let inside = |p: Vec2| {
        let (x, y) = (p.x, p.y.abs());
        if y < 2.6 {
            x > -4.6 && x < 10.6 - y * 1.5
        } else if y < 5.6 {
            x > -6.6 && x < 6.7 - (y - 2.6)
        } else {
            y < 9.2 && x > -8.6 && x < 1.6 - (y - 5.6)
        }
    };
    if !inside(q) {
        return None;
    }
    let (x, y) = (q.x, q.y.abs());
    if [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .iter()
        .any(|d| !inside(q + *d))
    {
        return Some((1.6, 1.0, 1, true));
    }
    if vec2(x + 0.4, y).length() < 1.25 {
        return Some((2.4, 1.0, 5, true));
    }
    if (x - 4.6).abs() < 0.55 && y < 1.6 {
        return Some((1.6, 1.0, 2, true));
    }
    if y > 2.0 && y < 3.0 && x < 5.6 || (y - 6.0).abs() < 0.5 && x < 0.6 {
        return Some((1.4, 1.2, 3, false));
    }
    Some((1.0, 0.9, 0, false))
}

/// La del reloj: una carátula con su engrane, la aguja grande por proa y la corona atrás.
fn clock(q: Vec2) -> Px {
    let (x, y) = (q.x, q.y.abs());
    let c = vec2(x + 1.5, y).length();
    // el Pulso, en el eje de las agujas
    if c < 1.25 {
        return Some((3.6, 1.0, 5, true));
    }
    if c < 4.7 {
        // la carátula: la aguja de las horas y las marcas de los cuartos
        let hand = cap(q, vec2(-1.5, 0.0), vec2(-3.4, -2.7)) < 0.55;
        let mark = c > 3.5 && ((x + 1.5).abs() < 0.55 || y < 0.55);
        let dark = hand || mark;
        return Some((
            2.8 + dome(c - 4.7, 2.2) * 0.4,
            if dark { 0.5 } else { 1.12 },
            if dark { 3 } else { 2 },
            false,
        ));
    }
    // el aro de latón, con dientes
    let an = y.atan2(x + 1.5);
    let rim = if (an * 12.0 / PI).fract() < 0.5 { 6.7 } else { 6.05 };
    if c < rim {
        return Some((
            2.1 + (rim - c).min(1.0) * 0.9,
            if c > 5.7 { 0.88 } else { 1.25 },
            1,
            false,
        ));
    }
    // la aguja grande: derecha y, cerca de la punta, un rombo calado
    if x > 4.0 && x < 12.7 {
        let w = if x < 8.0 {
            0.9
        } else if x < 10.0 {
            0.9 + (x - 8.0) * 0.8
        } else {
            2.5 * (1.0 - (x - 10.0) / 2.7)
        };
        if y < w {
            let hole = x > 8.6 && x < 10.8 && y < 0.6;
            return Some((1.8 + tube(y, w.max(0.3)), if hole { 0.45 } else { 1.12 }, 0, false));
        }
    }
    // la corona para darle cuerda y su argolla
    if x < -7.0 && x > -9.4 && y < 1.5 {
        return Some((
            1.5 + tube(y, 1.5),
            if (y * 1.9).fract() < 0.4 { 0.6 } else { 1.0 },
            3,
            false,
        ));
    }
    let ring = vec2(x + 10.7, y).length();
    if ring < 1.9 && ring > 0.95 {
        return Some((1.2, 1.15, 1, false));
    }
    // dos engranes que le asoman por los lados
    let g = vec2(x + 4.6, y - 6.3).length();
    if g < 2.3 {
        return Some((1.0, if g < 0.7 { 0.5 } else { 0.95 }, 1, false));
    }
    // dos toberas pegadas a la caja
    if x < -5.2 && x > -8.1 && (y - 3.7).abs() < 1.0 {
        return Some(if x < -7.3 {
            (0.9, 1.0, 4, true)
        } else {
            (1.0 + tube(y - 3.7, 1.0), 0.85, 3, false)
        });
    }
    None
}

/// Tu nave al revés: alas hacia adelante, garras y dos huecos donde iban el piloto y el Pulso.
fn claw(q: Vec2) -> Px {
    let (x, y) = (q.x, q.y.abs());
    let c = vec2(x - 3.2, q.y).length();
    if c < 1.5 {
        return Some(if c < 0.8 {
            (3.0, 0.1, 0, false)
        } else {
            (3.3, 1.0, 1, true)
        });
    }
    let c = vec2(x + 1.8, q.y).length();
    if c < 1.6 {
        return Some(if c < 0.8 {
            (3.0, 0.1, 0, false)
        } else {
            (3.2, 1.0, 5, true)
        });
    }
    let w = if x > 0.5 {
        2.45 * (1.0 - ((x - 0.5) / 9.1).clamp(0.0, 1.0)).powf(0.7)
    } else {
        2.45
    };
    if x > -4.8 && x < 9.6 && y < w {
        return Some((1.9 + tube(y, w), 1.05, if x > 7.4 { 1 } else { 0 }, false));
    }
    if x > -7.2 && x <= -4.4 && (y - 1.62).abs() < 1.2 {
        return Some(if x < -6.0 {
            (0.9, 1.0, 4, true)
        } else {
            (1.0 + tube(y - 1.62, 1.2), 0.8, 3, false)
        });
    }
    // las garras
    let (a, b, z) = (vec2(1.6, 8.5), vec2(6.4, 9.4), vec2(10.4, 7.2));
    if cap(vec2(x, y), a, b) < 1.05 {
        return Some((1.0 + tube(cap(vec2(x, y), a, b), 1.05), 1.15, 0, false));
    }
    let u = ((x - b.x) / (z.x - b.x)).clamp(0.0, 1.0);
    let r = 0.95 - 0.6 * u;
    if cap(vec2(x, y), b, z) < r {
        return Some((1.0 + r, 1.2, if u > 0.5 { 1 } else { 0 }, false));
    }
    let front = 0.9 + (y - 1.6) * 0.74;
    let back = -5.0 + (y - 1.6) * 0.86;
    if y < 8.9 && x < front && x > back {
        let paint = if front - x < 0.9 { 1 } else { 0 };
        return Some((1.6 - 0.1 * y, 1.1, paint, false));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Todas caben en su cuadro, llevan el Pulso y no se parecen en tamaño.
    #[test]
    fn caben_en_su_cuadro() {
        let mut areas = Vec::new();
        for w in 1..=8 {
            let half = BOX[w - 1] as f32 * 0.5;
            let (mut n, mut heart) = (0, false);
            for i in -44..=44 {
                for j in -44..=44 {
                    let q = vec2(i as f32, j as f32) * 0.5;
                    if let Some((h, tone, paint, own)) = hull(w, q) {
                        // queda lugar para el contorno
                        assert!(
                            q.x.abs() < half - 0.4 && q.y.abs() < half - 0.4,
                            "{w}: {q} se sale de {half}"
                        );
                        assert!(h.is_finite() && tone > 0.0 && paint < 6);
                        heart |= paint == 5 && own;
                        n += 1;
                    }
                }
            }
            assert!(heart || w == 2, "{w} no lleva el Pulso");
            areas.push(n);
        }
        // la del trono es la más grande; la de papel, la más chica
        assert_eq!(areas.iter().max(), Some(&areas[3]));
        assert!(areas[4] < areas[1] && areas[4] < areas[2]);
    }
}
