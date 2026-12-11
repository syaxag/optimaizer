//! Aplica al momento, en la sesión abierta, ajustes que Windows solo lee del registro al iniciar sesión
//! (ratón, teclado, Teclas especiales, menús). Lee el valor que ya quedó en el registro, aplicado o
//! restaurado, y se lo pasa a Windows con SystemParametersInfo sin volver a escribir el registro.

use std::ffi::c_void;
use std::mem::size_of;
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(action: u32, ui_param: u32, pv_param: *mut c_void, win_ini: u32) -> i32;
}

/// Avisa a las ventanas abiertas del cambio. Sin SPIF_UPDATEINIFILE: el registro ya tiene el valor.
const SPIF_SENDCHANGE: u32 = 0x02;
const SPI_SETMOUSE: u32 = 0x0004;
const SPI_SETKEYBOARDSPEED: u32 = 0x000B;
const SPI_SETKEYBOARDDELAY: u32 = 0x0017;
const SPI_GETFILTERKEYS: u32 = 0x0032;
const SPI_SETFILTERKEYS: u32 = 0x0033;
const SPI_GETTOGGLEKEYS: u32 = 0x0034;
const SPI_SETTOGGLEKEYS: u32 = 0x0035;
const SPI_GETSTICKYKEYS: u32 = 0x003A;
const SPI_SETSTICKYKEYS: u32 = 0x003B;
const SPI_SETMENUSHOWDELAY: u32 = 0x006B;

/// STICKYKEYS y TOGGLEKEYS tienen la misma forma.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Flags {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FilterKeys {
    cb_size: u32,
    dw_flags: u32,
    wait_ms: u32,
    delay_ms: u32,
    repeat_ms: u32,
    bounce_ms: u32,
}

fn spi(action: u32, ui: u32, pv: *mut c_void, win_ini: u32) -> bool {
    unsafe { SystemParametersInfoW(action, ui, pv, win_ini) != 0 }
}

/// Número guardado como texto en HKCU (así guarda Windows estos valores); si falta, el valor de fábrica.
fn reg_num(sub: &str, name: &str, default: u32) -> u32 {
    let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(sub) else {
        return default;
    };
    if let Ok(s) = k.get_value::<String, _>(name) {
        if let Ok(n) = s.trim().parse() {
            return n;
        }
    }
    k.get_value::<u32, _>(name).unwrap_or(default)
}

fn flags(get: u32, set: u32, sub: &str, default: u32) -> bool {
    let mut f = Flags { cb_size: size_of::<Flags>() as u32, dw_flags: 0 };
    if !spi(get, f.cb_size, &mut f as *mut Flags as *mut c_void, 0) {
        return false;
    }
    f.dw_flags = reg_num(sub, "Flags", default);
    spi(set, f.cb_size, &mut f as *mut Flags as *mut c_void, SPIF_SENDCHANGE)
}

fn filter_keys() -> bool {
    let mut f = FilterKeys { cb_size: size_of::<FilterKeys>() as u32, ..Default::default() };
    if !spi(SPI_GETFILTERKEYS, f.cb_size, &mut f as *mut FilterKeys as *mut c_void, 0) {
        return false;
    }
    f.dw_flags = reg_num(r"Control Panel\Accessibility\Keyboard Response", "Flags", 126);
    spi(SPI_SETFILTERKEYS, f.cb_size, &mut f as *mut FilterKeys as *mut c_void, SPIF_SENDCHANGE)
}

fn apply_one(name: &str) -> bool {
    match name {
        "mouse" => {
            let m = r"Control Panel\Mouse";
            let mut v: [i32; 3] =
                [reg_num(m, "MouseThreshold1", 6) as i32, reg_num(m, "MouseThreshold2", 10) as i32, reg_num(m, "MouseSpeed", 1) as i32];
            spi(SPI_SETMOUSE, 0, v.as_mut_ptr() as *mut c_void, SPIF_SENDCHANGE)
        }
        "keyboard" => {
            let k = r"Control Panel\Keyboard";
            let d = spi(SPI_SETKEYBOARDDELAY, reg_num(k, "KeyboardDelay", 1).min(3), std::ptr::null_mut(), SPIF_SENDCHANGE);
            let s = spi(SPI_SETKEYBOARDSPEED, reg_num(k, "KeyboardSpeed", 31).min(31), std::ptr::null_mut(), SPIF_SENDCHANGE);
            d && s
        }
        "menu" => spi(SPI_SETMENUSHOWDELAY, reg_num(r"Control Panel\Desktop", "MenuShowDelay", 400), std::ptr::null_mut(), SPIF_SENDCHANGE),
        "sticky" => {
            let a = flags(SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, r"Control Panel\Accessibility\StickyKeys", 510);
            let b = flags(SPI_GETTOGGLEKEYS, SPI_SETTOGGLEKEYS, r"Control Panel\Accessibility\ToggleKeys", 62);
            let c = filter_keys();
            a && b && c
        }
        _ => false,
    }
}

/// Aplica en vivo los grupos indicados. Si Windows rechaza alguno, el cambio llega igual al cerrar sesión.
pub fn refresh(names: &[String]) -> bool {
    // Se intentan todos aunque uno falle.
    names.iter().filter(|n| !apply_one(n)).count() == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    const SPI_GETMOUSE: u32 = 0x0003;

    /// Comprueba que las estructuras tienen el tamaño que Windows espera: lee los valores actuales
    /// y los vuelve a poner tal cual (no cambia nada del equipo).
    #[test]
    fn spi_layouts_roundtrip() {
        let mut f = Flags { cb_size: size_of::<Flags>() as u32, dw_flags: 0 };
        assert!(spi(SPI_GETSTICKYKEYS, f.cb_size, &mut f as *mut Flags as *mut c_void, 0));
        assert!(spi(SPI_SETSTICKYKEYS, f.cb_size, &mut f as *mut Flags as *mut c_void, 0));
        let mut t = Flags { cb_size: size_of::<Flags>() as u32, dw_flags: 0 };
        assert!(spi(SPI_GETTOGGLEKEYS, t.cb_size, &mut t as *mut Flags as *mut c_void, 0));
        assert!(spi(SPI_SETTOGGLEKEYS, t.cb_size, &mut t as *mut Flags as *mut c_void, 0));
        let mut k = FilterKeys { cb_size: size_of::<FilterKeys>() as u32, ..Default::default() };
        assert!(spi(SPI_GETFILTERKEYS, k.cb_size, &mut k as *mut FilterKeys as *mut c_void, 0));
        assert!(spi(SPI_SETFILTERKEYS, k.cb_size, &mut k as *mut FilterKeys as *mut c_void, 0));
        let mut m = [0i32; 3];
        assert!(spi(SPI_GETMOUSE, 0, m.as_mut_ptr() as *mut c_void, 0));
        assert!(spi(SPI_SETMOUSE, 0, m.as_mut_ptr() as *mut c_void, 0));
    }
}
