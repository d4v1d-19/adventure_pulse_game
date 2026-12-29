//! El idioma. El juego está escrito en español; si el aparato está en cualquier otro idioma, cada
//! texto pasa por aquí justo antes de dibujarse y sale en inglés.
//!
//! `assets/en.txt` tiene una línea por texto: el español, una barra y el inglés. Las llaves `{}`
//! son huecos (un número, un nombre, otro texto que también se traduce); en el inglés se pueden
//! numerar (`{1}`, `{0}`) si van en otro orden. Un `~` al principio marca los adjetivos que en
//! inglés van antes del nombre: «EL RELOJERO INSOMNE» es «THE SLEEPLESS CLOCKMAKER».

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
}

/// Lo que se va a dibujar: el mismo texto o su traducción.
pub enum Say<'a> {
    Same(&'a str),
    New(Rc<str>),
}

impl Deref for Say<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Say::Same(s) => s,
            Say::New(s) => s,
        }
    }
}

/// Marca lo que ya está traducido (renglones partidos, frases a medio escribir): no se busca.
const DONE: char = '\u{1}';

/// Frase con huecos: los trozos fijos en español y su versión en inglés.
struct Mold {
    es: Vec<&'static str>,
    en: &'static str,
    /// Cuántas letras fijas tiene: las más precisas se prueban primero.
    weight: usize,
}

struct Book {
    exact: HashMap<&'static str, &'static str>,
    molds: Vec<Mold>,
}

impl Book {
    fn open(text: &'static str) -> Book {
        let mut b = Book {
            exact: HashMap::new(),
            molds: Vec::new(),
        };
        for line in text.lines() {
            let Some((es, en)) = line.split_once('|') else { continue };
            if es.contains("{}") {
                let parts: Vec<&'static str> = es.split("{}").collect();
                let weight = parts.iter().map(|p| p.chars().count()).sum();
                b.molds.push(Mold { es: parts, en, weight });
            } else {
                b.exact.insert(es, en);
            }
        }
        b.molds.sort_by_key(|m| std::cmp::Reverse(m.weight));
        b
    }
}

thread_local! {
    static LANG: Cell<Option<Lang>> = const { Cell::new(None) };
    static BOOK: Book = Book::open(include_str!("../assets/en.txt"));
    /// Lo ya traducido. Los textos con números cambian mucho, así que se vacía de vez en cuando.
    static SEEN: RefCell<HashMap<String, Option<Rc<str>>>> = RefCell::new(HashMap::new());
    /// Nombres inventados durante la partida, con su versión en inglés.
    static TAUGHT: RefCell<HashMap<&'static str, Rc<str>>> = RefCell::new(HashMap::new());
}

pub fn lang() -> Lang {
    LANG.with(|l| {
        l.get().unwrap_or_else(|| {
            let x = detect();
            l.set(Some(x));
            x
        })
    })
}

pub fn set_lang(x: Lang) {
    LANG.with(|l| l.set(Some(x)));
}

pub fn english() -> bool {
    lang() == Lang::En
}

/// El texto en el idioma del aparato.
pub fn tr(s: &str) -> Say<'_> {
    if let Some(rest) = s.strip_prefix(DONE) {
        return Say::Same(rest);
    }
    if !english() || !s.chars().any(char::is_alphabetic) {
        return Say::Same(s);
    }
    if let Some(hit) = SEEN.with(|m| m.borrow().get(s).cloned()) {
        return hit.map_or(Say::Same(s), Say::New);
    }
    let new: Option<Rc<str>> = find(s, 0).map(Into::into);
    #[cfg(not(test))]
    if crate::gfx::DEBUG && new.is_none() && s.chars().filter(|c| c.is_alphabetic()).count() > 1 {
        println!("SIN INGLÉS «{s}»");
    }
    SEEN.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4000 {
            m.clear();
        }
        m.insert(s.to_string(), new.clone());
    });
    new.map_or(Say::Same(s), Say::New)
}

/// Un texto que ya pasó por `tr` y se va a cortar, escribir letra por letra o guardar.
pub fn settled(s: impl Into<String>) -> String {
    let s = s.into();
    if s.is_empty() || s.starts_with(DONE) {
        return s;
    }
    let mut out = String::with_capacity(s.len() + 1);
    out.push(DONE);
    out.push_str(&s);
    out
}

/// Las primeras `n` letras de un texto, ya en el idioma del aparato: para escribirlo poco a poco.
pub fn typed(s: &str, n: usize) -> String {
    settled(tr(s).chars().take(n).collect::<String>())
}

/// Cómo se dice en inglés, esté el juego en el idioma que esté.
pub fn in_english(s: &str) -> String {
    find(s, 0).unwrap_or_else(|| s.to_string())
}

/// Une un nombre y su apellido («EL RELOJERO» + «DE CENIZA») y recuerda cómo se dice en inglés.
pub fn full_name(who: &str, tail: &str) -> &'static str {
    let es = crate::patron::keep(format!("{who} {tail}"));
    let en = BOOK.with(|b| {
        let head = b.exact.get(who).copied().unwrap_or(who).trim_start_matches('~');
        let tail = b.exact.get(tail).copied().unwrap_or(tail);
        match (tail.strip_prefix('~'), head.strip_prefix("THE ")) {
            (Some(adj), Some(noun)) => format!("THE {adj} {noun}"),
            (Some(adj), None) => format!("{adj} {head}"),
            (None, _) => format!("{head} {tail}"),
        }
    });
    teach(es, en)
}

/// Enseña cómo se dice en inglés un nombre recién inventado.
pub fn teach(es: &'static str, en: String) -> &'static str {
    TAUGHT.with(|t| t.borrow_mut().insert(es, en.into()));
    SEEN.with(|m| m.borrow_mut().remove(es));
    es
}

fn find(s: &str, depth: u32) -> Option<String> {
    if depth > 4 {
        return None;
    }
    if let Some(x) = TAUGHT.with(|t| t.borrow().get(s).cloned()) {
        return Some(x.to_string());
    }
    // las frases más precisas primero; las cortas («{} EL {}») solo si no es una lista de varias
    BOOK.with(|b| {
        if let Some(x) = b.exact.get(s) {
            return Some(x.trim_start_matches('~').to_string());
        }
        let cut = b.molds.partition_point(|m| m.weight > 5);
        let (long, short) = b.molds.split_at(cut);
        long.iter()
            .find_map(|m| m.fit(s, depth))
            .or_else(|| pieces(s, depth))
            .or_else(|| short.iter().find_map(|m| m.fit(s, depth)))
    })
}

/// Un hueco vale si es un número, un nombre propio (una sola palabra) o algo que se sabe decir.
fn arg(s: &str, depth: u32) -> Option<String> {
    if !s.chars().any(char::is_alphabetic) {
        return Some(s.to_string());
    }
    if let Some(x) = find(s, depth + 1) {
        return Some(x);
    }
    let proper = !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    proper.then(|| s.to_string())
}

impl Mold {
    fn fit(&self, s: &str, depth: u32) -> Option<String> {
        let n = self.es.len();
        let mut rest = s.strip_prefix(self.es[0])?.strip_suffix(self.es[n - 1])?;
        let mut args: Vec<String> = Vec::with_capacity(n - 1);
        for mid in &self.es[1..n - 1] {
            let i = rest.find(mid).filter(|_| !mid.is_empty())?;
            args.push(arg(&rest[..i], depth)?);
            rest = &rest[i + mid.len()..];
        }
        args.push(arg(rest, depth)?);
        if args.iter().any(String::is_empty) {
            return None;
        }
        let mut out = String::new();
        let (mut left, mut next) = (self.en, 0);
        while let Some(i) = left.find('{') {
            out.push_str(&left[..i]);
            let j = i + left[i..].find('}')?;
            let k = left[i + 1..j].parse().unwrap_or(next);
            out.push_str(args.get(k)?);
            next += 1;
            left = &left[j + 1..];
        }
        out.push_str(left);
        Some(out)
    }
}

/// Textos hechos de varios: listas, sumas, un nombre con su precio o con su tiempo.
fn pieces(s: &str, depth: u32) -> Option<String> {
    for sep in [" · ", ", ", " + ", ": "] {
        if s.contains(sep) {
            let v: Option<Vec<String>> = s.split(sep).map(|p| arg(p, depth)).collect();
            if let Some(v) = v {
                return Some(v.join(sep));
            }
        }
    }
    // «¡COMETA! X3», «¡COMETA!»
    if let Some((word, after)) = s.strip_prefix('¡').and_then(|x| x.split_once('!')) {
        if !after.chars().any(|c| c.is_lowercase()) {
            return Some(format!("{}!{after}", arg(word, depth)?));
        }
    }
    // «LÁSER 12 S», «X12», «+350»
    let cut = s.rfind(|c: char| c.is_alphabetic() && c != 'S' && c != 'X')?;
    let cut = cut + s[cut..].chars().next()?.len_utf8();
    let (word, num) = s.split_at(cut);
    if num.chars().any(|c| c.is_ascii_digit()) && num.starts_with(' ') {
        return Some(format!("{}{num}", find(word, depth + 1)?));
    }
    None
}

// ───────────────────────────── ¿en qué idioma está el aparato? ─────────────────────────────

/// ¿Un código como «es», «es-CR» o «es_MX.UTF-8» es español?
#[cfg(any(test, not(target_arch = "wasm32")))]
fn spanish(code: &str) -> bool {
    let c = code.trim().to_ascii_lowercase();
    c == "es" || c.starts_with("es-") || c.starts_with("es_") || c.starts_with("es.")
}

/// Español si el aparato está en español; inglés en cualquier otro idioma.
fn detect() -> Lang {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(x) = std::env::var("PULSO_IDIOMA") {
        return if spanish(&x) { Lang::Es } else { Lang::En };
    }
    if system() {
        Lang::Es
    } else {
        Lang::En
    }
}

/// iPhone y Mac: el primero de la lista de idiomas preferidos (respeta el que se elija solo para
/// esta app en Ajustes).
#[cfg(any(target_os = "ios", target_os = "macos"))]
fn system() -> bool {
    use macroquad::miniquad::native::apple::{apple_util::nsstring_to_string, frameworks::*};
    unsafe {
        let list: ObjcId = msg_send![class!(NSLocale), preferredLanguages];
        if list.is_null() {
            return true;
        }
        let n: usize = msg_send![list, count];
        if n == 0 {
            return true;
        }
        let first: ObjcId = msg_send![list, objectAtIndex: 0usize];
        spanish(&nsstring_to_string(first))
    }
}

/// Windows: el idioma de los menús del sistema.
#[cfg(target_os = "windows")]
fn system() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // los diez bits de abajo son el idioma, sin el país
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x0a }
}

/// Navegador: lo dice la página (`navigator.languages`).
#[cfg(target_arch = "wasm32")]
fn system() -> bool {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn pulso_es() -> i32;
    }
    unsafe { pulso_es() != 0 }
}

/// ¿Este aparato se maneja con el dedo? Lo dice la página; las apps del teléfono siempre.
pub fn by_finger() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "env")]
        extern "C" {
            fn pulso_touch() -> i32;
        }
        unsafe { pulso_touch() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(target_os = "ios")
    }
}

/// El cargador de la página pide esta versión para saber que el complemento se usa.
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pulso_crate_version() -> u32 {
    2
}

#[cfg(not(any(
    target_os = "ios",
    target_os = "macos",
    target_os = "windows",
    target_arch = "wasm32"
)))]
fn system() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .is_some_and(|v| spanish(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(s: &str) -> String {
        set_lang(Lang::En);
        tr(s).to_string()
    }

    #[test]
    fn el_idioma_se_reconoce_por_su_codigo() {
        for s in ["es", "es-CR", "es_MX.UTF-8", "ES", "es-419"] {
            assert!(spanish(s), "{s}");
        }
        for s in ["en", "en-US", "est-EE", "pt-BR", "fr", "C", "", "eu-ES"] {
            assert!(!spanish(s), "{s}");
        }
    }

    #[test]
    fn en_espanol_no_cambia_nada() {
        set_lang(Lang::Es);
        assert_eq!(&*tr("PULSO LISTO"), "PULSO LISTO");
        assert_eq!(&*tr(&settled("CAÑ")), "CAÑ");
    }

    #[test]
    fn frases_con_huecos() {
        assert_eq!(en("PULSO LISTO"), "PULSE READY");
        assert_eq!(en("ESCENARIO 12"), "STAGE 12");
        assert_eq!(
            en("EL 71% DE LAS VECES ESQUIVAS HACIA ARRIBA. YA CERRÉ ESE LADO."),
            "YOU DODGE UP 71% OF THE TIME. I'VE CLOSED THAT SIDE."
        );
        assert_eq!(
            en("3 DE TUS 9 GOLPES FUERON DE LÁSERES. TENGO MÁS."),
            "3 OF YOUR 9 HITS CAME FROM LASERS. I HAVE MORE."
        );
        assert_eq!(en("ÉLITE: VORKA EL BLINDADO"), "ELITE: VORKA THE ARMORED");
        assert_eq!(en("ÉLITE: VORKA Y SU ESCOLTA"), "ELITE: VORKA AND ITS ESCORT");
        assert_eq!(en("NUEVO: LÁSER"), "NEW: LASER");
        assert_eq!(en("JARDÍN DE VIDRIO"), "GARDEN OF GLASS");
        assert_eq!(en("LOS CAZAS Y"), "FIGHTERS AND");
        assert_eq!(en("NIVEL 3 · +30% FUERZA"), "LEVEL 3 · +30% POWER");
        assert_eq!(en("AFUERA PASARON"), "OUTSIDE, THIS WENT BY:");
    }

    #[test]
    fn frases_hechas_de_varias() {
        assert_eq!(
            en("AGUANTA EL DOBLE · NO VIENE SOLO"),
            "TAKES TWICE THE DAMAGE · IT IS NOT ALONE"
        );
        assert_eq!(en("CAÑÓN + MISILES"), "CANNON + MISSILES");
        assert_eq!(en("LÁSER 12 S"), "LASER 12 S");
        assert_eq!(en("¡COMETA! X3"), "COMET! X3");
        assert_eq!(en("¡PESCADO!"), "HOOKED!");
        assert_eq!(en("ABAJO · 64%"), "DOWN · 64%");
        assert_eq!(en("X12"), "X12");
        assert_eq!(en("+350"), "+350");
    }

    #[test]
    fn los_nombres_inventados_tambien() {
        let a = full_name("EL RELOJERO", "INSOMNE");
        assert_eq!(a, "EL RELOJERO INSOMNE");
        assert_eq!(en(a), "THE SLEEPLESS CLOCKMAKER");
        assert_eq!(en(full_name("LA MEDUSA", "COLOSAL")), "THE COLOSSAL JELLYFISH");
        assert_eq!(en(full_name("LA MEDUSA", "Y SU CORTE")), "THE JELLYFISH AND ITS COURT");
        assert_eq!(en(full_name("DANZA", "DE FAROS")), "DANCE OF LIGHTHOUSES");
        assert_eq!(en("LA MEDUSA COLOSAL DERROTADA"), "THE COLOSSAL JELLYFISH DEFEATED");
        assert_eq!(en("JEFE: EL RELOJERO INSOMNE"), "BOSS: THE SLEEPLESS CLOCKMAKER");
    }

    /// Lo que se escribe letra por letra no se vuelve a traducir a medio camino.
    #[test]
    fn a_medio_escribir() {
        set_lang(Lang::En);
        let s = typed("SALIDA EN 5", 3);
        assert_eq!(&*tr(&s), "EXI");
        assert_eq!(&*tr(&settled("SAL")), "SAL");
    }

    /// Cada texto en mayúsculas del código tiene que saberse decir en inglés.
    #[test]
    fn no_falta_ningun_texto() {
        set_lang(Lang::En);
        // lo que no se dibuja, se arma por partes o se dice igual
        const SKIP: &str = "|ES|EN|CON |UI|PULSO PIXEL|VEZ|VECES|E|TRAVESÍA|GENERACIÓN|GENERACIONES|ON|OFF| DE AÑOS\
            |SON EL FUEGO|ES EL FUEGO|DOMINASTE|DOMINASTE A|DOMINASTE A L|DOMINASTE L|LA|LAS|LOS|QUIMERA\
            |DERROTADA|DERROTADAS|DERROTADO|DERROTADOS|VUELVE A DORMIR|TE RECONOCE|C|X|H|HE|NE|O|SI|FE|AU\
            |KILONOVA|RIFF|WAVEfmt |P1|P2|P3|P4|P5|P6|S.O.S.|CHIMERA {}|{:.0} FPS · {:.1} MS|RES {}×{} · X{}\
            |L {} · Q {} · B {}|ESTO YA TE DOLIÓ {n} {}.|CRIÓ {n} {} DE NAVES\
            |VOR|KA|ZETH|OR|MAL|XAN|TRI|QUOR|NEX|UL|DRA|SIL|OM|RIX|PP|PULSO_LUGAR\
            |NOTA {who}t={:.0} vuelta={} casco={}/{} fuerza={:.1} aguante={:.1} limpio={:.0} {what}|";
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut lost = Vec::new();
        for f in std::fs::read_dir(root).unwrap() {
            let f = f.unwrap().path();
            let name = f.file_name().unwrap().to_string_lossy().to_string();
            if ["bot.rs", "guion.rs", "idioma.rs", "linaje.rs", "perfil.rs"].contains(&name.as_str())
                || !name.ends_with(".rs")
            {
                continue;
            }
            let src = std::fs::read_to_string(&f).unwrap();
            let src = src.split("#[cfg(test)]").next().unwrap();
            let mut raw = false;
            for (n, l) in src.lines().enumerate() {
                // sin comentarios, sin shaders y sin apuntes para las pruebas
                raw = (raw || l.contains("r#\"")) && !l.contains("\"#");
                let t = l.trim_start();
                let skip = [
                    "note(",
                    "println",
                    "panic!",
                    "env::var",
                    "env!",
                    "assert",
                    "PELEA",
                    "NOTA t",
                    "GOLPE t",
                    ".chain(\"",
                ];
                if raw || t.starts_with("//") || skip.iter().any(|x| l.contains(x)) {
                    continue;
                }
                for (i, s) in t.split('"').enumerate() {
                    if i % 2 == 0 || SKIP.contains(&format!("|{s}|")) {
                        continue;
                    }
                    let caps = s.chars().filter(|c| c.is_uppercase()).count();
                    if caps < 2 || s.chars().any(char::is_lowercase) && !s.contains('{') {
                        continue;
                    }
                    // los huecos con nombre o formato cuentan como un número
                    let mut q = String::new();
                    let mut open = false;
                    for c in s.chars() {
                        match c {
                            '{' => {
                                open = true;
                                q.push('7');
                            }
                            '}' => open = false,
                            c if !open => q.push(c),
                            _ => {}
                        }
                    }
                    if q.chars().filter(|c| c.is_uppercase()).count() < 2 {
                        continue;
                    }
                    if find(&q, 0).is_none() {
                        lost.push(format!("{name}:{} {s}", n + 1));
                    }
                }
            }
        }
        assert!(lost.is_empty(), "{} sin inglés:\n{}", lost.len(), lost.join("\n"));
    }

    /// Las letras del inglés existen en la fuente y los huecos cuadran.
    #[test]
    fn la_tabla_esta_bien_escrita() {
        for l in include_str!("../assets/en.txt").lines() {
            let (es, en) = l.split_once('|').expect(l);
            assert!(!en.contains('|') && !en.is_empty(), "{l}");
            assert_eq!(es.matches("{}").count(), en.matches('{').count(), "{l}");
            if es == en {
                continue;
            }
            for c in en.chars() {
                assert!((' '..='~').contains(&c) || "·×".contains(c), "{c} en {l}");
            }
        }
    }
}
