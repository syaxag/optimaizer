//! Idioma de los mensajes del backend. El español es el texto original; `tr!` elige el inglés si toca.
//! El idioma lo elige la interfaz (Acerca de) y se guarda en `%LOCALAPPDATA%\Optimaizer\lang.txt`, para
//! que el icono junto al reloj y los avisos salgan en el mismo idioma aunque la ventana no se haya abierto.
//! Sin archivo, se usa el idioma de Windows: español si Windows está en español, inglés si no.

use std::sync::atomic::{AtomicU8, Ordering};

const UNSET: u8 = 0;
const ES: u8 = 1;
const EN: u8 = 2;
static LANG: AtomicU8 = AtomicU8::new(UNSET);

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

fn file() -> std::path::PathBuf {
    crate::tweaks::data_dir().join("lang.txt")
}

fn detect() -> u8 {
    if let Ok(s) = std::fs::read_to_string(file()) {
        match s.trim() {
            "es" => return ES,
            "en" => return EN,
            _ => {}
        }
    }
    // LANG_SPANISH = 0x0A en los 10 bits bajos del identificador de idioma.
    if unsafe { GetUserDefaultUILanguage() } & 0x3ff == 0x0a {
        ES
    } else {
        EN
    }
}

/// ¿Los mensajes van en inglés?
pub fn en() -> bool {
    let mut v = LANG.load(Ordering::Relaxed);
    if v == UNSET {
        v = detect();
        LANG.store(v, Ordering::Relaxed);
    }
    v == EN
}

/// Lo llama la interfaz al arrancar y al cambiar de idioma.
pub fn set(lang: &str) -> Result<(), String> {
    let v = if lang == "en" { EN } else { ES };
    LANG.store(v, Ordering::Relaxed);
    if std::fs::read_to_string(file()).is_ok_and(|s| s.trim() == if v == EN { "en" } else { "es" }) {
        return Ok(()); // ya guardado: nada que escribir
    }
    let _ = std::fs::create_dir_all(crate::tweaks::data_dir());
    std::fs::write(file(), if v == EN { "en" } else { "es" }).map_err(|e| e.to_string())
}

/// `tr!("Hola", "Hello")` → `&'static str`.
/// `tr!("Hola, {}", "Hello, {}", nombre)` o con huecos por nombre `{x}` → `String` (como `format!`).
#[macro_export]
macro_rules! tr {
    ($es:literal, $en:literal $(,)?) => {
        if $crate::i18n::en() { $en } else { $es }
    };
    ($es:literal, $en:literal, $($a:tt)+) => {
        if $crate::i18n::en() { format!($en, $($a)+) } else { format!($es, $($a)+) }
    };
}

/// `trf!("Hola, {nombre}", "Hello, {nombre}")` → `String`, con las variables del sitio donde se llama.
#[macro_export]
macro_rules! trf {
    ($es:literal, $en:literal $(,)?) => {
        if $crate::i18n::en() { format!($en) } else { format!($es) }
    };
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn elige_idioma() {
        let n = 3;
        super::LANG.store(super::EN, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(tr!("Hola", "Hello"), "Hello");
        assert_eq!(tr!("{} ajustes", "{} tweaks", n), "3 tweaks");
        assert_eq!(trf!("{n} ajustes", "{n} tweaks"), "3 tweaks");
        super::LANG.store(super::ES, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(tr!("Hola", "Hello"), "Hola");
        assert_eq!(trf!("{n} ajustes", "{n} tweaks"), "3 ajustes");
    }
}
