//! La línea entre dos pilotos.
//!
//! Cada aparato juega su propia partida completa; por aquí solo viajan mensajes cortos. Esta capa
//! no sabe nada del juego: mueve bytes.
//!
//! * [`Link`] es el camino: el WiFi, la sala de la página o la memoria (para ensayar). Puede
//!   perder, repetir y desordenar paquetes, y no pasa nada.
//! * [`Wire`] va encima y ofrece dos cosas: un **estado** que se pisa con el que sigue (si uno se
//!   pierde, el próximo lo reemplaza) y **recados** que llegan siempre, una vez y en orden. Los
//!   recados que faltan por confirmar viajan en todos los paquetes hasta que el otro los acusa.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

const MAGIC: [u8; 2] = *b"PP";
/// Cambia cuando dos versiones del juego ya no se entienden.
pub const PROTO: u8 = 1;
/// Lo más que mide un paquete: cabe entero en cualquier WiFi.
pub const MTU: usize = 1180;
const HELLO: u8 = 0;
const DATA: u8 = 1;
const BYE: u8 = 2;

/// A dónde se manda: cada camino sabe qué significa el número.
pub type Addr = u64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Todavía está abriendo.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Opening,
    Open,
    /// No hay red (WiFi apagado).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    NoNet,
    /// El sistema no deja hablar con otros aparatos.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Denied,
    /// Desde aquí no se puede.
    Unavailable,
    /// La página pública: ahí no hay quien lleve los mensajes.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Alone,
}

/// Azar del sistema. El reloj no alcanza para bautizar una conexión: dos aparatos que abran el juego
/// en el mismo milisegundo tendrían el mismo número y no se verían nunca.
#[cfg(not(target_arch = "wasm32"))]
pub fn dice() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

#[cfg(target_arch = "wasm32")]
pub fn dice() -> u64 {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn pulso_dice() -> f64;
    }
    unsafe { (pulso_dice() * 9.0e15) as u64 }
}

/// Un camino por donde van paquetes sueltos.
pub trait Link {
    fn tick(&mut self, _dt: f32) {}
    fn send(&mut self, to: Addr, data: &[u8]);
    fn recv(&mut self) -> Option<(Addr, Vec<u8>)>;
    /// Un saludo para cualquiera que ande cerca. Se llama en cada cuadro mientras se busca.
    fn shout(&mut self, hello: &[u8], dt: f32);
    fn status(&self) -> Status;
    /// Lo que hay que dictarle al otro si no se encuentran solos.
    fn code(&self) -> Option<String> {
        None
    }
    /// Buscar además donde dice este código.
    fn dial(&mut self, _code: &str) -> bool {
        false
    }
    /// Segundos entre un paquete y el siguiente.
    fn pace(&self) -> f64 {
        1.0 / 30.0
    }
}

// ───────────────────────────── escribir y leer ─────────────────────────────

/// Va juntando bytes.
#[derive(Default, Clone, Debug)]
pub struct Pen(pub Vec<u8>);

impl Pen {
    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.0.push(v);
        self
    }
    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    pub fn f32(&mut self, v: f32) -> &mut Self {
        self.u32(v.to_bits())
    }
    /// De 0 a 1, en un byte.
    pub fn frac(&mut self, v: f32) -> &mut Self {
        self.u8((v.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
    /// Un lugar de la pantalla: de −0.5 a 1.5, en dos bytes.
    pub fn spot(&mut self, v: f32) -> &mut Self {
        self.u16((((v + 0.5) * 0.5).clamp(0.0, 1.0) * 65535.0).round() as u16)
    }
    /// De −1 a 1, en un byte.
    pub fn tilt(&mut self, v: f32) -> &mut Self {
        self.u8((v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8)
    }
    pub fn blob(&mut self, b: &[u8]) -> &mut Self {
        self.u16(b.len() as u16);
        self.0.extend(b);
        self
    }
    pub fn text(&mut self, s: &str) -> &mut Self {
        self.blob(s.as_bytes())
    }
}

/// Va leyendo lo que escribió un [`Pen`]. Todo puede faltar: lo que llega de afuera no es de fiar.
pub struct Eye<'a> {
    b: &'a [u8],
}

impl<'a> Eye<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        Eye { b }
    }
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.b.len() < n {
            return None;
        }
        let (a, rest) = self.b.split_at(n);
        self.b = rest;
        Some(a)
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    /// Siempre un número de verdad: ni infinitos ni nada raro.
    pub fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits).filter(|v| v.is_finite())
    }
    pub fn frac(&mut self) -> Option<f32> {
        self.u8().map(|v| v as f32 / 255.0)
    }
    pub fn spot(&mut self) -> Option<f32> {
        self.u16().map(|v| v as f32 / 65535.0 * 2.0 - 0.5)
    }
    pub fn tilt(&mut self) -> Option<f32> {
        self.u8().map(|v| (v as i8).max(-127) as f32 / 127.0)
    }
    pub fn blob(&mut self) -> Option<&'a [u8]> {
        let n = self.u16()? as usize;
        self.take(n)
    }
    pub fn text(&mut self) -> Option<String> {
        self.blob().and_then(|b| String::from_utf8(b.to_vec()).ok())
    }
    pub fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.b)
    }
    pub fn left(&self) -> usize {
        self.b.len()
    }
}

/// ¿`a` va antes que `b`? (la cuenta da la vuelta al llegar al tope)
fn before(a: u16, b: u16) -> bool {
    b.wrapping_sub(a) as i16 > 0
}

// ───────────────────────────── la línea ─────────────────────────────

/// Alguien que anda buscando con quién volar.
#[derive(Clone, Debug)]
pub struct Found {
    pub id: u32,
    pub name: u16,
    /// A quién quiere (0 = todavía a nadie).
    pub want: u32,
    pub heard: f64,
}

/// El otro.
pub struct Peer {
    pub id: u32,
    pub name: u16,
    addr: Addr,
    /// Recados que faltan por confirmar.
    out: VecDeque<(u16, Vec<u8>)>,
    next_out: u16,
    next_in: u16,
    inbox: VecDeque<Vec<u8>>,
    seq_out: u16,
    seq_in: Option<u16>,
    state: Option<Vec<u8>>,
    /// Cuándo se le oyó por última vez.
    heard: f64,
    /// Su reloj en su último paquete, y cuándo me llegó: se lo devuelvo para medir la ida y vuelta.
    their_t: u32,
    their_at: f64,
    trips: VecDeque<f32>,
    /// Colgó.
    pub gone: bool,
}

pub struct Wire {
    link: Box<dyn Link>,
    /// Quién soy en esta conexión (al azar, nunca 0).
    pub me: u32,
    pub name: u16,
    /// Segundos desde que se abrió.
    pub now: f64,
    pub found: Vec<Found>,
    /// Con quién quiero volar (0 = con nadie todavía).
    pub want: u32,
    pub peer: Option<Peer>,
    /// Se oyó a alguien con otra versión del juego.
    pub stranger: bool,
    send_at: f64,
}

impl Wire {
    pub fn new(link: Box<dyn Link>, me: u32, name: u16) -> Wire {
        Wire {
            link,
            me: me.max(1),
            name,
            now: 0.0,
            found: Vec::new(),
            want: 0,
            peer: None,
            stranger: false,
            send_at: 0.0,
        }
    }

    pub fn status(&self) -> Status {
        self.link.status()
    }

    pub fn code(&self) -> Option<String> {
        self.link.code()
    }

    pub fn dial(&mut self, code: &str) -> bool {
        self.link.dial(code)
    }

    /// Segundos sin oír al otro.
    pub fn silence(&self) -> f32 {
        self.peer.as_ref().map_or(0.0, |p| (self.now - p.heard) as f32)
    }

    /// Ida y vuelta, en segundos: la mejor de las últimas.
    pub fn trip(&self) -> f32 {
        self.peer
            .as_ref()
            .and_then(|p| p.trips.iter().copied().min_by(f32::total_cmp))
            .unwrap_or(0.0)
    }

    /// Un cuadro: oye lo que llegó, se presenta si está solo y manda lo que toque.
    pub fn update(&mut self, dt: f32, state: &[u8]) {
        self.now += dt as f64;
        self.link.tick(dt);
        for _ in 0..240 {
            let Some((from, data)) = self.link.recv() else { break };
            self.hear(from, &data);
        }
        let now = self.now;
        self.found.retain(|f| now - f.heard < 4.0);
        match &self.peer {
            None => {
                let hello = self.hello();
                self.link.shout(&hello, dt);
            }
            Some(_) => {
                if now >= self.send_at {
                    self.send_at = now + self.link.pace();
                    self.talk(state);
                }
            }
        }
    }

    /// Un recado: llega sí o sí, y en orden.
    pub fn post(&mut self, msg: Vec<u8>) {
        debug_assert!(msg.len() < MTU - 40, "un recado de {} bytes no cabe", msg.len());
        if let Some(p) = &mut self.peer {
            p.out.push_back((p.next_out, msg));
            p.next_out = p.next_out.wrapping_add(1);
            // que salga en el próximo cuadro
            self.send_at = 0.0;
        }
    }

    /// El siguiente recado que llegó.
    pub fn next(&mut self) -> Option<Vec<u8>> {
        self.peer.as_mut()?.inbox.pop_front()
    }

    /// Su último estado, si llegó uno nuevo.
    pub fn news(&mut self) -> Option<Vec<u8>> {
        self.peer.as_mut()?.state.take()
    }

    /// Se despide: el otro se entera en el acto en vez de esperar.
    pub fn hang_up(&mut self) {
        if let Some(p) = self.peer.take() {
            let mut w = Pen(MAGIC.to_vec());
            w.u8(PROTO).u8(BYE).u32(self.me).u32(p.id);
            for _ in 0..4 {
                self.link.send(p.addr, &w.0);
            }
        }
        self.want = 0;
    }

    fn hello(&self) -> Vec<u8> {
        let mut w = Pen(MAGIC.to_vec());
        w.u8(PROTO).u8(HELLO).u32(self.me).u16(self.name).u32(self.want);
        w.0
    }

    fn talk(&mut self, state: &[u8]) {
        let now = self.now;
        let me = self.me;
        let Some(p) = &mut self.peer else { return };
        p.seq_out = p.seq_out.wrapping_add(1);
        let mut w = Pen(MAGIC.to_vec());
        w.u8(PROTO).u8(DATA).u32(me).u32(p.id).u16(p.seq_out);
        w.u32((now * 1000.0) as u32).u32(p.their_t);
        w.u16(((now - p.their_at) * 1000.0).clamp(0.0, 65000.0) as u16);
        w.u16(p.next_in);
        let at = w.0.len();
        w.u8(0);
        let mut n = 0;
        // los recados más viejos primero; si el estado ya no cabe, espera al próximo
        for (id, msg) in p.out.iter().take(24) {
            if w.0.len() + msg.len() + 4 > MTU {
                break;
            }
            w.u16(*id).blob(msg);
            n += 1;
        }
        w.0[at] = n;
        if w.0.len() + state.len() <= MTU {
            w.0.extend(state);
        }
        self.link.send(p.addr, &w.0);
    }

    fn hear(&mut self, from: Addr, data: &[u8]) -> Option<()> {
        let mut e = Eye::new(data);
        if e.take(2)? != MAGIC {
            return None;
        }
        if e.u8()? != PROTO {
            self.stranger = true;
            return None;
        }
        let kind = e.u8()?;
        let id = e.u32()?;
        if id == self.me || id == 0 {
            return None;
        }
        let now = self.now;
        match kind {
            HELLO => {
                let (name, want) = (e.u16()?, e.u32()?);
                let f = Found {
                    id,
                    name,
                    want,
                    heard: now,
                };
                if let Some(x) = self.found.iter_mut().find(|x| x.id == id) {
                    *x = f;
                } else if self.found.len() < 24 {
                    self.found.push(f);
                    // se le contesta en el acto: quizá a él sí le llega lo mío y no al revés
                    let h = self.hello();
                    self.link.send(from, &h);
                }
                if self.peer.is_none() && self.want == id && want == self.me {
                    self.pair(id, name, from);
                }
            }
            DATA => {
                if e.u32()? != self.me {
                    return None;
                }
                if self.peer.is_none() && self.want == id {
                    // él ya me oyó decir que sí, aunque a mí no me haya llegado el suyo
                    let name = self.found.iter().find(|f| f.id == id).map_or(0, |f| f.name);
                    self.pair(id, name, from);
                }
                let p = self.peer.as_mut().filter(|p| p.id == id)?;
                let (seq, t, echo, held, ack) = (e.u16()?, e.u32()?, e.u32()?, e.u16()?, e.u16()?);
                p.heard = now;
                p.addr = from;
                while p.out.front().is_some_and(|(k, _)| before(*k, ack)) {
                    p.out.pop_front();
                }
                for _ in 0..e.u8()? {
                    let k = e.u16()?;
                    let msg = e.blob()?;
                    if k == p.next_in {
                        p.next_in = p.next_in.wrapping_add(1);
                        p.inbox.push_back(msg.to_vec());
                    }
                }
                if p.seq_in.is_none_or(|s| before(s, seq)) {
                    p.seq_in = Some(seq);
                    p.their_t = t;
                    p.their_at = now;
                    if echo != 0 {
                        let trip = (now * 1000.0) as u32 as f32 - echo as f32 - held as f32;
                        if (0.0..20_000.0).contains(&trip) {
                            p.trips.push_back(trip / 1000.0);
                            if p.trips.len() > 40 {
                                p.trips.pop_front();
                            }
                        }
                    }
                    if e.left() > 0 {
                        p.state = Some(e.rest().to_vec());
                    }
                }
            }
            BYE if e.u32()? == self.me => {
                self.found.retain(|f| f.id != id);
                if let Some(p) = self.peer.as_mut().filter(|p| p.id == id) {
                    p.gone = true;
                }
            }
            _ => {}
        }
        Some(())
    }

    fn pair(&mut self, id: u32, mut name: u16, addr: Addr) {
        use crate::juntos::{next_name, pilot_name};
        if pilot_name(name) == pilot_name(self.name) {
            // se llaman igual: los dos hacen la misma cuenta, y uno toma el nombre que sigue
            if self.me > id {
                self.name = next_name(self.name);
            } else {
                name = next_name(name);
            }
        }
        self.peer = Some(Peer {
            id,
            name,
            addr,
            out: VecDeque::new(),
            next_out: 0,
            next_in: 0,
            inbox: VecDeque::new(),
            seq_out: 0,
            seq_in: None,
            state: None,
            heard: self.now,
            their_t: 0,
            their_at: self.now,
            trips: VecDeque::new(),
            gone: false,
        });
        self.send_at = 0.0;
    }
}

// ───────────────────────────── por la memoria ─────────────────────────────

/// Un aire de mentiras entre dos partidas del mismo programa, con sus demoras y sus pérdidas.
struct Air {
    now: f64,
    to: [Vec<(f64, Vec<u8>)>; 2],
    lag: f32,
    jitter: f32,
    loss: f32,
    rng: u32,
}

impl Air {
    fn dice(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }
}

pub struct Mem {
    air: Rc<RefCell<Air>>,
    side: usize,
    wait: f32,
}

/// Los dos extremos. `lag` y `jitter` en segundos; `loss`, de 0 a 1.
pub fn pair(lag: f32, jitter: f32, loss: f32) -> (Mem, Mem) {
    let air = Rc::new(RefCell::new(Air {
        now: 0.0,
        to: [Vec::new(), Vec::new()],
        lag,
        jitter,
        loss,
        rng: 0x9e37_79b9,
    }));
    let end = |side| Mem {
        air: air.clone(),
        side,
        wait: 0.0,
    };
    (end(0), end(1))
}

impl Link for Mem {
    fn tick(&mut self, dt: f32) {
        if self.side == 0 {
            self.air.borrow_mut().now += dt as f64;
        }
    }

    fn send(&mut self, _to: Addr, data: &[u8]) {
        let mut a = self.air.borrow_mut();
        if a.dice() < a.loss {
            return;
        }
        let at = a.now + (a.lag + a.jitter * a.dice()) as f64;
        let far = 1 - self.side;
        if a.to[far].len() < 400 {
            a.to[far].push((at, data.to_vec()));
        }
    }

    fn recv(&mut self) -> Option<(Addr, Vec<u8>)> {
        let mut a = self.air.borrow_mut();
        let now = a.now;
        let q = &mut a.to[self.side];
        let i = q.iter().position(|(t, _)| *t <= now)?;
        Some((1, q.remove(i).1))
    }

    fn shout(&mut self, hello: &[u8], dt: f32) {
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = 0.25;
            self.send(1, hello);
        }
    }

    fn status(&self) -> Status {
        Status::Open
    }
}

// ───────────────────────────── por el WiFi ─────────────────────────────

/// Las letras de los códigos: dieciséis, sin vocales ni las que se confunden.
pub const LETTERS: [char; 16] = [
    'B', 'C', 'D', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'P', 'R', 'S', 'T', 'V',
];

/// Los dos últimos números de una dirección, en cuatro letras.
#[cfg(not(target_arch = "wasm32"))]
pub fn to_code(a: u8, b: u8) -> String {
    [a >> 4, a & 15, b >> 4, b & 15]
        .into_iter()
        .map(|k| LETTERS[k as usize])
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn from_code(s: &str) -> Option<(u8, u8)> {
    let v: Vec<u8> = s
        .chars()
        .map(|c| LETTERS.iter().position(|l| *l == c).map(|k| k as u8))
        .collect::<Option<_>>()?;
    match v[..] {
        [a, b, c, d] => Some((a << 4 | b, c << 4 | d)),
        _ => None,
    }
}

/// UDP directo entre los dos aparatos, sin servidor. El iPhone no deja gritarle a toda la red
/// (haría falta un permiso especial de Apple), así que se saluda casa por casa: a las 254
/// direcciones de la red, una por una y varias veces por minuto. Como lo hacen los dos, basta con
/// que uno alcance al otro.
#[cfg(not(target_arch = "wasm32"))]
pub mod wifi {
    use super::*;
    use std::io::ErrorKind;
    use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};

    const PORT: u16 = 47147;
    /// Cuántos puertos seguidos se prueban: así caben dos copias en la misma máquina.
    const PORTS: u16 = 3;

    pub struct Udp {
        sock: Option<UdpSocket>,
        homes: Vec<Ipv4Addr>,
        look: f32,
        /// Por dónde va la ronda, cuántas lleva y cuánto falta para el próximo saludo.
        step: usize,
        laps: u32,
        owed: f32,
        dialed: Vec<Ipv4Addr>,
        /// Los que ya contestaron.
        friends: Vec<SocketAddrV4>,
        tried: f32,
        refused: f32,
        broken: u32,
    }

    fn pack(a: SocketAddrV4) -> Addr {
        (u32::from(*a.ip()) as u64) << 16 | a.port() as u64
    }

    fn unpack(a: Addr) -> SocketAddrV4 {
        SocketAddrV4::new(Ipv4Addr::from((a >> 16) as u32), a as u16)
    }

    /// Mis direcciones. No se manda nada: se le pregunta al sistema por dónde saldría un paquete
    /// hacia cada uno de estos lugares, y así aparece también la red que hace el propio aparato
    /// cuando comparte su internet.
    fn homes() -> Vec<Ipv4Addr> {
        const TO: [[u8; 4]; 8] = [
            [8, 8, 8, 8],
            [192, 168, 1, 1],
            [192, 168, 0, 1],
            [10, 0, 0, 1],
            [172, 16, 0, 1],
            [172, 20, 10, 2],
            [192, 168, 137, 2],
            [192, 168, 2, 2],
        ];
        let mut v: Vec<Ipv4Addr> = Vec::new();
        for to in TO {
            let Ok(s) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else {
                continue;
            };
            if s.connect((Ipv4Addr::from(to), 9)).is_err() {
                continue;
            }
            if let Ok(SocketAddr::V4(a)) = s.local_addr() {
                let ip = *a.ip();
                if !ip.is_loopback() && !ip.is_unspecified() && !v.contains(&ip) {
                    v.push(ip);
                }
            }
        }
        // primero la de la casa
        v.sort_by_key(|ip| !ip.is_private());
        v.truncate(3);
        v
    }

    fn open() -> Option<UdpSocket> {
        let s = (0..PORTS)
            .find_map(|k| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT + k)).ok())
            .or_else(|| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok())?;
        s.set_nonblocking(true).ok()?;
        // en una computadora esto los encuentra al instante; en el iPhone no hace nada
        let _ = s.set_broadcast(true);
        Some(s)
    }

    impl Udp {
        pub fn new() -> Udp {
            Udp {
                sock: open(),
                homes: homes(),
                look: 3.0,
                step: 0,
                laps: 0,
                owed: 0.0,
                dialed: Vec::new(),
                friends: Vec::new(),
                tried: 0.0,
                refused: 0.0,
                broken: 0,
            }
        }

        fn fire(&mut self, to: SocketAddrV4, data: &[u8]) {
            let Some(s) = &self.sock else { return };
            let r = s.send_to(data, to);
            if to.ip().is_private() {
                // sin permiso, el iPhone contesta que no hay camino a ningún vecino
                self.tried = self.tried * 0.995 + 1.0;
                self.refused *= 0.995;
                if r.is_err_and(|e| matches!(e.kind(), ErrorKind::HostUnreachable | ErrorKind::PermissionDenied)) {
                    self.refused += 1.0;
                }
            }
        }

        /// La próxima casa de la ronda. Primero las de al lado: suelen ser vecinas.
        fn door(&self, k: usize) -> Option<Ipv4Addr> {
            let home = self.homes.get(k / 254)?;
            let [a, b, c, d] = home.octets();
            let n = (k % 254) as i32;
            let off = if n % 2 == 0 { n / 2 + 1 } else { -(n / 2 + 1) };
            let h = (d as i32 - 1 + off).rem_euclid(254) + 1;
            Some(Ipv4Addr::new(a, b, c, h as u8))
        }
    }

    impl Default for Udp {
        fn default() -> Self {
            Udp::new()
        }
    }

    impl Link for Udp {
        fn tick(&mut self, dt: f32) {
            self.look -= dt;
            if self.look <= 0.0 {
                self.look = 3.0;
                let v = homes();
                if v != self.homes {
                    self.homes = v;
                    self.step = 0;
                    self.laps = 0;
                }
                if self.sock.is_none() || self.broken > 30 {
                    // al volver de una llamada, el sistema puede haberse llevado el enchufe
                    self.sock = None;
                    self.sock = open();
                    self.broken = 0;
                }
            }
        }

        fn send(&mut self, to: Addr, data: &[u8]) {
            self.fire(unpack(to), data);
        }

        fn recv(&mut self) -> Option<(Addr, Vec<u8>)> {
            let mut buf = [0u8; 2048];
            for _ in 0..64 {
                match self.sock.as_ref()?.recv_from(&mut buf) {
                    Ok((n, SocketAddr::V4(a))) => {
                        self.broken = 0;
                        if !self.friends.contains(&a) && self.friends.len() < 24 {
                            self.friends.push(a);
                        }
                        return Some((pack(a), buf[..n].to_vec()));
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => return None,
                    // en Windows, tocar una puerta donde no hay nadie regresa como error al leer
                    Err(e) if matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::Interrupted) => {}
                    Err(_) => {
                        self.broken += 1;
                        return None;
                    }
                }
            }
            None
        }

        fn shout(&mut self, hello: &[u8], dt: f32) {
            // las primeras vueltas van de prisa; las demás, sin molestar
            let pace = match self.laps {
                0..4 => 260.0,
                4..14 => 110.0,
                _ => 45.0,
            };
            self.owed = (self.owed + dt * pace).min(12.0);
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                if self.step == 0 {
                    self.laps += 1;
                    let me = Ipv4Addr::LOCALHOST;
                    let mut near: Vec<SocketAddrV4> = self.friends.clone();
                    for k in 0..PORTS {
                        near.push(SocketAddrV4::new(me, PORT + k));
                        near.push(SocketAddrV4::new(Ipv4Addr::BROADCAST, PORT + k));
                        near.extend(self.dialed.iter().map(|ip| SocketAddrV4::new(*ip, PORT + k)));
                        for h in &self.homes {
                            let [a, b, c, _] = h.octets();
                            near.push(SocketAddrV4::new(Ipv4Addr::new(a, b, c, 255), PORT + k));
                        }
                    }
                    for to in near {
                        self.fire(to, hello);
                    }
                }
                match self.door(self.step) {
                    Some(ip) => {
                        self.fire(SocketAddrV4::new(ip, PORT), hello);
                        self.step += 1;
                    }
                    None => self.step = 0,
                }
                if self.homes.is_empty() {
                    self.owed = 0.0;
                    break;
                }
            }
        }

        fn status(&self) -> Status {
            if self.sock.is_none() {
                Status::Unavailable
            } else if self.homes.is_empty() {
                Status::NoNet
            } else if self.tried > 60.0 && self.refused > self.tried * 0.9 {
                Status::Denied
            } else {
                Status::Open
            }
        }

        fn code(&self) -> Option<String> {
            let [_, _, a, b] = self.homes.first()?.octets();
            Some(to_code(a, b))
        }

        fn dial(&mut self, code: &str) -> bool {
            let Some((c, d)) = from_code(code) else { return false };
            for h in &self.homes {
                let [a, b, ..] = h.octets();
                let ip = Ipv4Addr::new(a, b, c, d);
                if !self.dialed.contains(&ip) && !self.homes.contains(&ip) {
                    self.dialed.push(ip);
                }
            }
            // a ellos primero
            self.step = 0;
            !self.dialed.is_empty()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn las_direcciones_van_y_vuelven() {
            let a = SocketAddrV4::new(Ipv4Addr::new(192, 168, 7, 21), 47148);
            assert_eq!(unpack(pack(a)), a);
        }

        #[test]
        fn la_ronda_toca_todas_las_puertas_y_empieza_por_las_vecinas() {
            let mut u = Udp::new();
            u.homes = vec![Ipv4Addr::new(192, 168, 1, 40)];
            let v: Vec<Ipv4Addr> = (0..254).filter_map(|k| u.door(k)).collect();
            assert_eq!(v[0], Ipv4Addr::new(192, 168, 1, 41));
            assert_eq!(v[1], Ipv4Addr::new(192, 168, 1, 39));
            let mut n: Vec<u8> = v.iter().map(|ip| ip.octets()[3]).collect();
            n.sort_unstable();
            n.dedup();
            assert!(n.len() >= 253, "{}", n.len());
            assert!(u.door(254).is_none());
            assert!(!n.contains(&0) && !n.contains(&255));
        }

        #[test]
        fn dos_copias_en_la_misma_maquina_se_encuentran() {
            let mut a = Wire::new(Box::new(Udp::new()), 11, 3);
            let mut b = Wire::new(Box::new(Udp::new()), 22, 4);
            let t = std::time::Instant::now();
            while (a.peer.is_none() || b.peer.is_none()) && t.elapsed().as_secs_f32() < 8.0 {
                for w in [&mut a, &mut b] {
                    w.update(0.016, b"hola");
                    // (en la máquina de pruebas puede haber otra copia corriendo: se busca a la nuestra)
                    let who = if w.me == 11 { 22 } else { 11 };
                    if w.found.iter().any(|f| f.id == who) {
                        w.want = who;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(4));
            }
            assert!(a.peer.is_some() && b.peer.is_some(), "no se encontraron");
            a.post(b"recado".to_vec());
            let mut got = None;
            for _ in 0..200 {
                a.update(0.016, b"yo");
                b.update(0.016, b"tu");
                got = got.or(b.next());
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert_eq!(got.as_deref(), Some(&b"recado"[..]));
        }
    }
}

// ───────────────────────────── por la página ─────────────────────────────

/// La sala de la página: quien tenga abierto el mismo enlace. Los bytes los lleva `index.html`.
#[cfg(target_arch = "wasm32")]
pub mod sala {
    use super::*;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn pulso_room_open();
        fn pulso_room_close();
        fn pulso_room_state() -> i32;
        fn pulso_room_send(ptr: *const u8, len: u32);
        fn pulso_room_recv(ptr: *mut u8, cap: u32) -> i32;
    }

    pub struct Room {
        wait: f32,
    }

    impl Room {
        pub fn new() -> Room {
            unsafe { pulso_room_open() };
            Room { wait: 0.0 }
        }
    }

    impl Drop for Room {
        fn drop(&mut self) {
            // que nadie lo siga viendo en la lista
            unsafe { pulso_room_close() };
        }
    }

    impl Default for Room {
        fn default() -> Self {
            Room::new()
        }
    }

    impl Link for Room {
        fn send(&mut self, _to: Addr, data: &[u8]) {
            // a todos: cada paquete dice para quién es
            unsafe { pulso_room_send(data.as_ptr(), data.len() as u32) };
        }

        fn recv(&mut self) -> Option<(Addr, Vec<u8>)> {
            let mut buf = [0u8; 2048];
            let n = unsafe { pulso_room_recv(buf.as_mut_ptr(), buf.len() as u32) };
            // los primeros cuatro bytes dicen de quién viene
            if n < 4 {
                return None;
            }
            let who = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            Some((who as Addr, buf[4..n as usize].to_vec()))
        }

        fn shout(&mut self, hello: &[u8], dt: f32) {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.wait = 0.3;
                self.send(0, hello);
            }
        }

        fn status(&self) -> Status {
            match unsafe { pulso_room_state() } {
                2 => Status::Open,
                3 => Status::Unavailable,
                4 => Status::Alone,
                _ => Status::Opening,
            }
        }

        fn pace(&self) -> f64 {
            // la sala reparte unos treinta por segundo: se le deja aire
            1.0 / 18.0
        }
    }
}

/// El camino de siempre en este aparato.
pub fn open() -> Box<dyn Link> {
    #[cfg(target_arch = "wasm32")]
    return Box::new(sala::Room::new());
    #[cfg(not(target_arch = "wasm32"))]
    return Box::new(wifi::Udp::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two(lag: f32, jitter: f32, loss: f32) -> (Wire, Wire) {
        let (a, b) = pair(lag, jitter, loss);
        (Wire::new(Box::new(a), 7, 1), Wire::new(Box::new(b), 9, 2))
    }

    fn meet(a: &mut Wire, b: &mut Wire) -> usize {
        for i in 0..2000 {
            a.update(0.016, b"");
            b.update(0.016, b"");
            for w in [&mut *a, &mut *b] {
                if let Some(f) = w.found.first() {
                    w.want = f.id;
                }
            }
            if a.peer.is_some() && b.peer.is_some() {
                return i;
            }
        }
        panic!("no se encontraron");
    }

    #[test]
    fn se_encuentran_y_se_llaman_por_su_nombre() {
        let (mut a, mut b) = two(0.03, 0.02, 0.1);
        meet(&mut a, &mut b);
        assert_eq!(a.peer.as_ref().map(|p| (p.id, p.name)), Some((9, 2)));
        assert_eq!(b.peer.as_ref().map(|p| (p.id, p.name)), Some((7, 1)));
    }

    #[test]
    fn dos_que_se_llaman_igual_terminan_con_nombres_distintos() {
        use crate::juntos::pilot_name;
        for (x, y) in [(5, 5), (23, 47), (30, 54), (24, 24)] {
            let (mut a, mut b) = two(0.02, 0.01, 0.05);
            (a.name, b.name) = (x, y);
            meet(&mut a, &mut b);
            let (his, hers) = (a.peer.as_ref().unwrap().name, b.peer.as_ref().unwrap().name);
            assert_eq!(
                (pilot_name(a.name), pilot_name(b.name)),
                (pilot_name(hers), pilot_name(his))
            );
            assert_ne!(pilot_name(a.name), pilot_name(b.name));
        }
    }

    #[test]
    fn cada_conexion_tiene_su_numero() {
        let v: std::collections::HashSet<u64> = (0..1000).map(|_| dice()).collect();
        assert_eq!(v.len(), 1000);
    }

    #[test]
    fn los_recados_llegan_todos_una_vez_y_en_orden() {
        // un WiFi malísimo: se pierde casi la mitad y todo llega revuelto
        let (mut a, mut b) = two(0.05, 0.12, 0.45);
        meet(&mut a, &mut b);
        let (mut got_a, mut got_b) = (Vec::new(), Vec::new());
        let mut sent = 0u32;
        for i in 0..6000 {
            if i % 7 == 0 && sent < 300 {
                let mut w = Pen::default();
                w.u32(sent);
                w.0.resize(4 + (sent as usize * 37) % 700, 5);
                a.post(w.0.clone());
                b.post(w.0);
                sent += 1;
            }
            a.update(0.016, &[1; 300]);
            b.update(0.016, &[2; 300]);
            while let Some(m) = a.next() {
                got_a.push(Eye::new(&m).u32().unwrap());
            }
            while let Some(m) = b.next() {
                got_b.push(Eye::new(&m).u32().unwrap());
            }
        }
        let want: Vec<u32> = (0..300).collect();
        assert_eq!(got_a, want);
        assert_eq!(got_b, want);
        assert!(a.peer.as_ref().unwrap().out.is_empty());
    }

    #[test]
    fn el_estado_es_siempre_el_mas_nuevo() {
        let (mut a, mut b) = two(0.04, 0.10, 0.2);
        meet(&mut a, &mut b);
        let mut last = 0u32;
        let mut n = 0;
        for i in 1..2000u32 {
            a.update(0.016, &i.to_le_bytes());
            b.update(0.016, b"");
            if let Some(s) = b.news() {
                let v = Eye::new(&s).u32().unwrap();
                assert!(v > last, "llegó {v} después de {last}");
                last = v;
                n += 1;
            }
        }
        assert!(n > 300, "{n}");
        assert!(b.silence() < 0.4);
        let t = a.trip();
        assert!((0.08..0.20).contains(&t), "ida y vuelta {t}");
    }

    #[test]
    fn se_nota_cuando_se_va() {
        let (mut a, mut b) = two(0.02, 0.0, 0.0);
        meet(&mut a, &mut b);
        for _ in 0..60 {
            a.update(0.016, b"x");
            b.update(0.016, b"x");
        }
        // se corta sin avisar
        for _ in 0..125 {
            a.update(0.016, b"x");
        }
        assert!(a.silence() > 1.8);
        assert!(!a.peer.as_ref().unwrap().gone);
        // vuelve como si nada: ni se repite ni se pierde ningún recado
        a.post(b"sigues?".to_vec());
        for _ in 0..30 {
            a.update(0.016, b"x");
            b.update(0.016, b"x");
        }
        assert_eq!(b.next().as_deref(), Some(&b"sigues?"[..]));
        assert_eq!(b.next(), None);
        // y si cuelga, se sabe en el acto
        b.hang_up();
        for _ in 0..10 {
            a.update(0.016, b"x");
        }
        assert!(a.peer.as_ref().unwrap().gone);
    }

    #[test]
    fn un_paquete_roto_no_tumba_nada() {
        let (mut a, mut b) = two(0.0, 0.0, 0.0);
        meet(&mut a, &mut b);
        let mut w = Pen(MAGIC.to_vec());
        w.u8(PROTO)
            .u8(DATA)
            .u32(9)
            .u32(7)
            .u16(500)
            .u32(1)
            .u32(1)
            .u16(0)
            .u16(0)
            .u8(9);
        for n in 0..w.0.len() {
            a.hear(1, &w.0[..n]);
        }
        a.hear(1, &w.0);
        a.hear(1, b"PP\x63\x00");
        assert!(a.stranger);
        assert_eq!(a.next(), None);
    }

    #[test]
    fn los_codigos_van_y_vuelven() {
        for (a, b) in [(1, 17), (0, 0), (255, 255), (10, 200)] {
            let c = to_code(a, b);
            assert_eq!(c.len(), 4);
            assert_eq!(from_code(&c), Some((a, b)));
        }
        assert_eq!(from_code("ABCD"), None);
        assert_eq!(from_code("BCD"), None);
    }

    #[test]
    fn los_numeros_cortos_se_leen_bien() {
        let mut w = Pen::default();
        w.spot(0.25)
            .spot(-0.4)
            .tilt(-1.0)
            .tilt(0.5)
            .frac(0.5)
            .text("AÑO")
            .f32(2.5);
        let mut e = Eye::new(&w.0);
        assert!((e.spot().unwrap() - 0.25).abs() < 0.001);
        assert!((e.spot().unwrap() + 0.4).abs() < 0.001);
        assert!((e.tilt().unwrap() + 1.0).abs() < 0.01);
        assert!((e.tilt().unwrap() - 0.5).abs() < 0.01);
        assert!((e.frac().unwrap() - 0.5).abs() < 0.01);
        assert_eq!(e.text().as_deref(), Some("AÑO"));
        assert_eq!(e.f32(), Some(2.5));
        assert_eq!(e.u8(), None);
    }
}
