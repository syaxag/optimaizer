//! Programas que arrancan con Windows. Se desactivan igual que el Administrador de tareas
//! (valor `StartupApproved`), así el usuario puede reactivarlos también desde Windows.

use serde::Serialize;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

#[derive(Serialize)]
pub struct StartupItem {
    /// identificador: "<origen>|<nombre>"
    pub id: String,
    pub name: String,
    pub command: String,
    pub source: String,
    pub scope: String,
    pub enabled: bool,
}

struct Source {
    key: &'static str,
    hive: isize,
    run_path: Option<&'static str>,
    approved: &'static str,
    /// Textos que ve el usuario: (español, inglés).
    label: (&'static str, &'static str),
    scope: (&'static str, &'static str),
}

fn shown((es, en): (&'static str, &'static str)) -> &'static str {
    if crate::i18n::en() { en } else { es }
}

const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";

const SOURCES: &[Source] = &[
    Source { key: "hkcu_run", hive: 0, run_path: Some("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), approved: "Run", label: ("Registro", "Registry"), scope: ("Usuario", "Current user") },
    Source { key: "hklm_run", hive: 1, run_path: Some("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run"), approved: "Run", label: ("Registro", "Registry"), scope: ("Todos", "All users") },
    Source { key: "hklm_run32", hive: 1, run_path: Some("SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run"), approved: "Run32", label: ("Registro (32 bits)", "Registry (32-bit)"), scope: ("Todos", "All users") },
    Source { key: "hkcu_folder", hive: 0, run_path: None, approved: "StartupFolder", label: ("Carpeta Inicio", "Startup folder"), scope: ("Usuario", "Current user") },
    Source { key: "hklm_folder", hive: 1, run_path: None, approved: "StartupFolder", label: ("Carpeta Inicio", "Startup folder"), scope: ("Todos", "All users") },
];

fn root(h: isize) -> RegKey {
    RegKey::predef(if h == 0 { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE })
}

fn folder(h: isize) -> std::path::PathBuf {
    if h == 0 {
        std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup")
    } else {
        std::path::PathBuf::from(std::env::var("ProgramData").unwrap_or_default()).join("Microsoft\\Windows\\Start Menu\\Programs\\StartUp")
    }
}

fn is_enabled(src: &Source, name: &str) -> bool {
    let path = format!("{APPROVED}\\{}", src.approved);
    match root(src.hive).open_subkey(path).and_then(|k| k.get_raw_value(name)) {
        // Primer byte par (02, 06) = activo; impar (03, 07) = desactivado
        Ok(v) => v.bytes.first().map(|b| b % 2 == 0).unwrap_or(true),
        Err(_) => true,
    }
}

pub fn list() -> Vec<StartupItem> {
    let mut out = vec![];
    for src in SOURCES {
        let mut push = |name: String, command: String| {
            out.push(StartupItem {
                id: format!("{}|{}", src.key, name),
                enabled: is_enabled(src, &name),
                name,
                command,
                source: shown(src.label).into(),
                scope: shown(src.scope).into(),
            });
        };
        if let Some(p) = src.run_path {
            if let Ok(k) = root(src.hive).open_subkey(p) {
                for (name, _) in k.enum_values().flatten() {
                    let cmd: String = k.get_value(&name).unwrap_or_default();
                    if !name.is_empty() {
                        push(name, cmd);
                    }
                }
            }
        } else if let Ok(rd) = std::fs::read_dir(folder(src.hive)) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                push(name, e.path().to_string_lossy().to_string());
            }
        }
    }
    out.sort_by_key(|i| i.name.to_lowercase());
    out
}

pub fn set_enabled(id: &str, enabled: bool) -> Result<(), String> {
    let (key, name) = id.split_once('|').ok_or(tr!("Identificador inválido", "Invalid identifier"))?;
    let src = SOURCES.iter().find(|s| s.key == key).ok_or(tr!("Origen desconocido", "Unknown source"))?;
    let path = format!("{APPROVED}\\{}", src.approved);
    let (k, _) = root(src.hive).create_subkey(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            tr!(
                "Acceso denegado: este programa se instaló para todos los usuarios, ejecuta Optimaizer como administrador",
                "Access denied: this program was installed for all users. Run Optimaizer as Administrator"
            )
            .to_string()
        } else {
            e.to_string()
        }
    })?;
    let mut bytes = vec![0u8; 12];
    if enabled {
        bytes[0] = 2;
    } else {
        bytes[0] = 3;
        // FILETIME de cuándo se desactivó (lo muestra el Administrador de tareas)
        let ft = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64 / 100 + 116_444_736_000_000_000)
            .unwrap_or(0);
        bytes[4..12].copy_from_slice(&ft.to_le_bytes());
    }
    k.set_raw_value(name, &RegValue { bytes, vtype: REG_BINARY }).map_err(|e| e.to_string())
}
