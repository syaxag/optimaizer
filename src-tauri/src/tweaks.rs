//! Motor de ajustes: catálogo declarativo + aplicar / revertir con copia de seguridad automática.
//!
//! Cada ajuste es una lista de acciones (registro, servicio o PowerShell). Antes de aplicar un ajuste
//! por primera vez se guarda el estado original de cada acción en `%LOCALAPPDATA%\Optimaizer\backup.json`,
//! así "Revertir" deja el sistema exactamente como estaba (no un valor por defecto supuesto).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

use crate::ps;

static CATALOG_JSON: &str = include_str!("../catalog/tweaks.json");
static BACKUP_LOCK: Mutex<()> = Mutex::new(());
static HISTORY_LOCK: Mutex<()> = Mutex::new(());
const HISTORY_LIMIT: usize = 100;

#[path = "operations.rs"]
pub mod operations;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationHistoryEntry {
    pub at: u64,
    pub id: String,
    pub operation: String,
    pub ok: bool,
    pub reboot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub icon: String,
    /// Nombre en inglés (lo usa `catalog()` si el idioma es inglés).
    #[serde(default, skip_serializing)]
    pub name_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tweak {
    pub id: String,
    pub category: String,
    pub name: String,
    pub description: String,
    /// 0 = solo manual, 1 = Estándar, 2 = Moderado, 3 = Extremo
    pub level: u8,
    /// "bajo" | "medio" | "alto"
    pub risk: String,
    /// Evidencia de impacto real: "alta" | "media" | "baja" | "calidad" (comodidad, no FPS)
    #[serde(default)]
    pub evidence: String,
    /// "ok" | "warn" | "skip" — cómo tratarlo en portátiles
    #[serde(default = "ok")]
    pub laptop: String,
    #[serde(default)]
    pub reboot: bool,
    #[serde(default)]
    pub restart_explorer: bool,
    /// Si es true, nunca se marca automáticamente: el usuario debe elegirlo a mano.
    #[serde(default)]
    pub confirm: bool,
    /// Si es true, basta con que funcione una de sus acciones (son caminos alternativos para lo mismo):
    /// las que Windows u otro programa bloquee no hacen fallar el ajuste.
    #[serde(default)]
    pub any: bool,
    #[serde(default)]
    pub min_build: u32,
    /// Requisito de hardware, p. ej. "ssd"
    #[serde(default)]
    pub requires: String,
    #[serde(default)]
    pub warning: String,
    /// Textos en inglés: `catalog()` los pone en lugar de los españoles si el idioma es inglés.
    #[serde(default, skip_serializing)]
    pub name_en: String,
    #[serde(default, skip_serializing)]
    pub description_en: String,
    #[serde(default, skip_serializing)]
    pub warning_en: String,
    #[serde(default)]
    pub sources: Vec<String>,
    /// Grupos que se aplican al momento en la sesión abierta (ver live.rs): "mouse", "keyboard", "menu", "sticky".
    #[serde(default)]
    pub live: Vec<String>,
    pub actions: Vec<Action>,
}

fn ok() -> String {
    "ok".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Action {
    /// Valor de registro. `value: null` = borrar el valor.
    Reg { path: String, name: String, #[serde(default)] kind: String, value: Value },
    /// Tipo de inicio de un servicio: "auto" | "manual" | "disabled".
    Svc { name: String, start: String },
    /// Script de PowerShell. `read` guarda el estado previo y `revert` puede usar `{prev}`.
    Ps {
        apply: String,
        revert: String,
        check: String,
        #[serde(default)]
        read: String,
        #[serde(default)]
        prev_default: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub categories: Vec<Category>,
    pub tweaks: Vec<Tweak>,
}

/// El catálogo en el idioma elegido. Si a un ajuste le falta un texto en inglés, se queda el español.
pub fn catalog() -> Catalog {
    static CACHE: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    let mut c = CACHE
        .get_or_init(|| serde_json::from_str(CATALOG_JSON).expect("catalog/tweaks.json inválido"))
        .clone();
    if crate::i18n::en() {
        let swap = |es: &mut String, en: &str| {
            if !en.is_empty() {
                *es = en.to_string();
            }
        };
        for cat in &mut c.categories {
            swap(&mut cat.name, &cat.name_en.clone());
        }
        for t in &mut c.tweaks {
            swap(&mut t.name, &t.name_en.clone());
            swap(&mut t.description, &t.description_en.clone());
            swap(&mut t.warning, &t.warning_en.clone());
        }
    }
    c
}

fn find(id: &str) -> Result<Tweak, String> {
    catalog().tweaks.into_iter().find(|t| t.id == id).ok_or_else(|| trf!("Ajuste desconocido: {id}", "Unknown tweak: {id}"))
}

// ───────────────────────────── Registro ─────────────────────────────

fn split_path(path: &str) -> Result<(RegKey, String), String> {
    let (hive, rest) = path.split_once('\\').ok_or_else(|| trf!("Ruta inválida: {path}", "Invalid path: {path}"))?;
    let root = match hive.to_ascii_uppercase().as_str() {
        "HKCU" | "HKEY_CURRENT_USER" => RegKey::predef(HKEY_CURRENT_USER),
        "HKLM" | "HKEY_LOCAL_MACHINE" => RegKey::predef(HKEY_LOCAL_MACHINE),
        "HKCR" => RegKey::predef(HKEY_CLASSES_ROOT),
        "HKU" => RegKey::predef(HKEY_USERS),
        h => return Err(trf!("Colmena no soportada: {h}", "Unsupported hive: {h}")),
    };
    Ok((root, rest.to_string()))
}

fn read_raw(path: &str, name: &str) -> Option<RegValue> {
    let (root, sub) = split_path(path).ok()?;
    root.open_subkey_with_flags(&sub, KEY_READ).ok()?.get_raw_value(name).ok()
}

fn read_raw_checked(path: &str, name: &str) -> Result<Option<RegValue>, String> {
    let (root, sub) = split_path(path)?;
    let key = match root.open_subkey_with_flags(&sub, KEY_READ) {
        Ok(k) => k,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    match key.get_raw_value(name) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn key_exists(path: &str) -> bool {
    split_path(path).map(|(r, s)| r.open_subkey_with_flags(&s, KEY_READ).is_ok()).unwrap_or(false)
}

/// Ancestro más profundo que ya existe (para borrar luego solo lo que creamos nosotros).
fn deepest_existing(path: &str) -> String {
    let mut p = path.to_string();
    while !key_exists(&p) {
        match p.rfind('\\') {
            Some(i) => p.truncate(i),
            None => break,
        }
    }
    p
}

fn to_regvalue(kind: &str, value: &Value) -> Result<RegValue, String> {
    match kind {
        "dword" | "" => {
            let n = value
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(tr!("Valor DWORD inválido", "Invalid DWORD value"))?;
            Ok(RegValue { bytes: n.to_le_bytes().to_vec(), vtype: REG_DWORD })
        }
        "qword" => {
            let n = value.as_u64().ok_or(tr!("Valor QWORD inválido", "Invalid QWORD value"))?;
            Ok(RegValue { bytes: n.to_le_bytes().to_vec(), vtype: REG_QWORD })
        }
        "string" | "expand" => {
            let s = value.as_str().ok_or(tr!("Valor de texto inválido", "Invalid text value"))?;
            let bytes: Vec<u8> = s.encode_utf16().chain(std::iter::once(0)).flat_map(|c| c.to_le_bytes()).collect();
            Ok(RegValue { bytes, vtype: if kind == "expand" { REG_EXPAND_SZ } else { REG_SZ } })
        }
        "binary" => {
            let s = value.as_str().ok_or(tr!("Valor binario inválido", "Invalid binary value"))?;
            let bytes = hex_decode(s)?;
            Ok(RegValue { bytes, vtype: REG_BINARY })
        }
        k => Err(trf!("Tipo de registro no soportado: {k}", "Unsupported registry type: {k}")),
    }
}

/// `true` si todos los valores de registro de un ajuste están puestos. Rápido (sin PowerShell): se usa al abrir,
/// antes de pintar la ventana, para saber si las animaciones de Windows las apagó Optimaizer.
pub fn reg_tweak_on(id: &str) -> bool {
    let cat = catalog();
    let Some(t) = cat.tweaks.iter().find(|t| t.id == id) else { return false };
    let mut any = false;
    for a in &t.actions {
        if let Action::Reg { path, name, kind, value } = a {
            if !reg_matches(path, name, kind, value) {
                return false;
            }
            any = true;
        }
    }
    any
}

fn reg_matches(path: &str, name: &str, kind: &str, value: &Value) -> bool {
    let current = read_raw(path, name);
    if value.is_null() {
        return current.is_none();
    }
    let (Some(cur), Ok(want)) = (current, to_regvalue(kind, value)) else { return false };
    match want.vtype {
        REG_SZ | REG_EXPAND_SZ => decode_sz(&cur.bytes) == decode_sz(&want.bytes),
        _ => cur.bytes == want.bytes,
    }
}

fn decode_sz(b: &[u8]) -> String {
    let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&w).trim_end_matches('\0').to_string()
}

fn reg_set(path: &str, name: &str, kind: &str, value: &Value) -> Result<(), String> {
    let (root, sub) = split_path(path)?;
    if value.is_null() {
        match root.open_subkey_with_flags(&sub, KEY_SET_VALUE) {
            Ok(k) => match k.delete_value(name) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{path}\\{name}: {e}")),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
            Err(e) => return Err(e.to_string()),
        }
        return Ok(());
    }
    let (key, _) = root.create_subkey(&sub).map_err(|e| format!("{path}: {}", deny(e)))?;
    key.set_raw_value(name, &to_regvalue(kind, value)?).map_err(|e| format!("{path}\\{name}: {}", deny(e)))
}

fn deny(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        if crate::win::is_admin() {
            tr!(
                "este valor está bloqueado (por Windows, el antivirus o una directiva) y no se puede cambiar ni siendo administrador",
                "this value is locked (by Windows, the antivirus or a policy) and can't be changed even as administrator"
            )
            .into()
        } else {
            tr!("acceso denegado (ejecuta Optimaizer como administrador)", "access denied (run Optimaizer as administrator)").into()
        }
    } else {
        e.to_string()
    }
}

/// Borra la clave `path` y sus padres vacíos hasta `stop` (sin incluirlo).
fn delete_empty_keys(path: &str, stop: &str) {
    let mut p = path.to_string();
    while p.len() > stop.len() && p.starts_with(stop) {
        let Ok((root, sub)) = split_path(&p) else { return };
        let empty = root
            .open_subkey_with_flags(&sub, KEY_READ)
            .map(|k| k.enum_keys().next().is_none() && k.enum_values().next().is_none())
            .unwrap_or(false);
        if !empty || root.delete_subkey(&sub).is_err() {
            return;
        }
        match p.rfind('\\') {
            Some(i) => p.truncate(i),
            None => return,
        }
    }
}

// ───────────────────────────── Servicios ─────────────────────────────

fn svc_path(name: &str) -> String {
    format!("HKLM\\SYSTEM\\CurrentControlSet\\Services\\{name}")
}

fn start_code(start: &str) -> u32 {
    match start {
        "auto" => 2,
        "manual" => 3,
        _ => 4,
    }
}

/// Cambia el tipo de inicio de un servicio. Primero en el registro; si Windows protege la clave
/// (p. ej. TrkWks: los administradores solo pueden leerla), lo pide al Administrador de servicios con sc.exe,
/// que sí puede cambiarlo.
fn set_svc_start(name: &str, code: u32) -> Result<(), String> {
    let reg_err = match reg_set(&svc_path(name), "Start", "dword", &Value::from(code)) {
        Ok(()) => return Ok(()),
        Err(e) => e,
    };
    let delayed = read_raw(&svc_path(name), "DelayedAutostart")
        .and_then(|v| v.bytes.first().copied())
        .unwrap_or(0)
        == 1;
    let mode = match code {
        2 if delayed => "delayed-auto",
        2 => "auto",
        3 => "demand",
        4 => "disabled",
        _ => return Err(reg_err),
    };
    match ps::exec("sc.exe", &["config", name, "start=", mode]) {
        Ok(_) if svc_start(name) == Some(code) => Ok(()),
        Ok(_) => Err(trf!("{name}: Windows no aplicó el cambio", "{name}: Windows didn't apply the change")),
        Err(_) => Err(trf!(
            "{name}: Windows protege este servicio y no deja cambiar cómo arranca",
            "{name}: Windows protects this service and doesn't allow changing how it starts"
        )),
    }
}

fn svc_start(name: &str) -> Option<u32> {
    read_raw(&svc_path(name), "Start").and_then(|v| v.bytes.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])))
}

// ───────────────────────────── Copia de seguridad ─────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum Prev {
    Reg { existed: bool, vtype: u32, hex: String, key_from: Option<String> },
    Svc { start: Option<u32> },
    Ps { value: String },
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BackupEntry {
    applied_at: u64,
    prev: Vec<Prev>,
    #[serde(default)]
    attempted: Option<Vec<usize>>,
}

pub fn data_dir() -> PathBuf {
    // Las pruebas usan su carpeta aislada salvo ensayos manuales que apuntan explícitamente a los datos reales.
    #[cfg(test)]
    let dir = std::env::var_os("OPTIMAIZER_TEST_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("optimaizer-pruebas"));
    #[cfg(not(test))]
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    #[cfg(not(test))]
    let dir = PathBuf::from(base).join("Optimaizer");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn backup_file() -> PathBuf {
    data_dir().join("backup.json")
}

fn history_file() -> PathBuf {
    data_dir().join("history.json")
}

fn read_history(path: &std::path::Path) -> Result<Vec<OperationHistoryEntry>, String> {
    crate::store::read_json(path).map(Option::unwrap_or_default).map_err(|e| format!("History: {e}"))
}

pub fn operation_history() -> Result<Vec<OperationHistoryEntry>, String> {
    let _guard = HISTORY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut entries = read_history(&history_file())?;
    entries.reverse();
    Ok(entries)
}

fn append_history(entry: OperationHistoryEntry) -> Result<(), String> {
    let _guard = HISTORY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = history_file();
    let mut entries = read_history(&path)?;
    entries.push(entry);
    if entries.len() > HISTORY_LIMIT {
        entries.drain(..entries.len() - HISTORY_LIMIT);
    }
    crate::store::write_json(&path, &entries).map_err(|e| format!("History write: {e}"))
}

fn record_operation(id: &str, operation: &str, result: &ApplyResult) {
    let _ = append_history(OperationHistoryEntry {
        at: now(), id: id.to_string(), operation: operation.to_string(), ok: result.ok, reboot: result.reboot,
    });
}

fn read_backup(path: &std::path::Path) -> Result<BTreeMap<String, BackupEntry>, String> {
    crate::store::read_json(path).map(Option::unwrap_or_default).map_err(|e| format!("Backup: {e}"))
}

fn load_backup_checked() -> Result<BTreeMap<String, BackupEntry>, String> {
    read_backup(&backup_file())
}

fn load_backup() -> BTreeMap<String, BackupEntry> {
    load_backup_checked().unwrap_or_default()
}

fn failed(id: &str, message: String) -> ApplyResult {
    ApplyResult { id: id.into(), ok: false, message, reboot: false, restart_explorer: false, unchanged: false }
}

fn save_backup(b: &BTreeMap<String, BackupEntry>) -> Result<(), String> {
    // Temporal + volcado + renombrado, con la versión anterior en backup.json.bak: un apagón no deja el respaldo roto.
    crate::store::write_json(&backup_file(), b)
        .map_err(|e| trf!("No se pudo guardar la copia de seguridad: {e}", "Couldn't save the backup: {e}"))
}

fn snapshot(action: &Action) -> Result<Prev, String> {
    Ok(match action {
        Action::Reg { path, name, .. } => match read_raw_checked(path, name)? {
            Some(v) => Prev::Reg { existed: true, vtype: v.vtype as u32, hex: hex_encode(&v.bytes), key_from: None },
            None => Prev::Reg {
                existed: false,
                vtype: 0,
                hex: String::new(),
                key_from: if key_exists(path) { None } else { Some(deepest_existing(path)) },
            },
        },
        Action::Svc { name, .. } => Prev::Svc { start: read_raw_checked(&svc_path(name), "Start")?.and_then(|v| v.bytes.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))) },
        Action::Ps { read, .. } if !read.is_empty() => Prev::Ps { value: ps::run(read)? },
        Action::Ps { .. } => Prev::None,
    })
}

// ───────────────────────────── Aplicar / revertir ─────────────────────────────

fn apply_action(a: &Action) -> Result<(), String> {
    match a {
        Action::Reg { path, name, kind, value } => reg_set(path, name, kind, value),
        Action::Svc { name, start } => {
            match svc_start(name) {
                None => return Ok(()), // el servicio no existe en este Windows: nada que hacer
                Some(4) if start == "manual" => return Ok(()), // ya está deshabilitado: más estricto que lo pedido
                _ => {}
            }
            set_svc_start(name, start_code(start))?;
            if start == "disabled" {
                let _ = ps::exec("sc.exe", &["stop", name]);
            }
            Ok(())
        }
        Action::Ps { apply, .. } => ps::run(apply).map(|_| ()),
    }
}

fn revert_action(a: &Action, prev: Option<&Prev>) -> Result<(), String> {
    match (a, prev) {
        (Action::Reg { path, name, .. }, Some(Prev::Reg { existed, vtype, hex, key_from })) => {
            let (root, sub) = split_path(path)?;
            if *existed {
                let v = RegValue { bytes: hex_decode(hex)?, vtype: vtype_from(*vtype) };
                let (key, _) = root.create_subkey(&sub).map_err(deny)?;
                key.set_raw_value(name, &v).map_err(deny)
            } else {
                reg_set(path, name, "", &Value::Null)?;
                if let Some(stop) = key_from {
                    delete_empty_keys(path, stop);
                }
                Ok(())
            }
        }
        (Action::Reg { path, name, .. }, _) => reg_set(path, name, "", &Value::Null),
        (Action::Svc { name, .. }, Some(Prev::Svc { start: Some(code) })) => {
            set_svc_start(name, *code)?;
            if *code == 2 {
                let _ = ps::exec("sc.exe", &["start", name]); // estaba en automático: que vuelva a funcionar ya
            }
            Ok(())
        }
        (Action::Svc { .. }, _) => Ok(()),
        (Action::Ps { revert, prev_default, .. }, p) => {
            let prev_val = match p {
                Some(Prev::Ps { value }) if !value.trim().is_empty() => value.trim().to_string(),
                _ => prev_default.clone(),
            };
            if revert.is_empty() {
                return Ok(());
            }
            // Las comillas simples dobladas ('') son seguras dentro de '{prev}': así llegan los nombres de adaptador con apóstrofo.
            if prev_val.replace("''", "").chars().any(|c| matches!(c, '\'' | '"' | '$' | '`' | '\r' | '\n'))
                || (revert.replace("'{prev}'", "").contains("{prev}")
                    && !prev_val.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
            {
                return Err(tr!("Valor previo inválido para restaurar", "Invalid previous value to restore").into());
            }
            ps::run(&revert.replace("{prev}", &prev_val)).map(|_| ())
        }
    }
}

/// ¿El valor leído tras restaurar equivale al original guardado? Las lecturas por PowerShell dependen del contexto:
/// - «GUID|valor» (ajustes de un plan de energía): si ahora está activo otro plan, el restaurado no se puede leer;
///   el revert ya apunta a su plan original, así que no se cuenta como fallo.
/// - listas por adaptador («guid=dns;…», «nombre|propiedad|valor;…»): solo se comparan los adaptadores que siguen ahí.
/// - estados pendientes de reinicio (EnablePending) y separadores de DNS (coma o espacio) equivalen a su forma final.
fn ps_equivalent(prev: &str, actual: &str) -> bool {
    let norm = |s: &str| -> String {
        match s.trim() {
            "EnablePending" => "Enabled".into(),
            "DisablePending" | "DisabledWithPayloadRemoved" => "Disabled".into(),
            v => v.split(';').map(|e| e.split([' ', ',']).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"),
        }
    };
    let (p, a) = (norm(prev), norm(actual));
    if p == a {
        return true;
    }
    let plan = |v: &str| {
        v.split_once('|')
            .filter(|(g, rest)| g.len() == 36 && g.matches('-').count() == 4 && !rest.contains('|'))
            .map(|(g, _)| g.to_ascii_lowercase())
    };
    if let (Some(gp), Some(ga)) = (plan(&p), plan(&a)) {
        return gp != ga;
    }
    let entries = |v: &str| -> Option<BTreeMap<String, String>> {
        let mut m = BTreeMap::new();
        for e in v.split(';').filter(|e| !e.is_empty()) {
            let f: Vec<&str> = e.split('|').collect();
            if f.len() == 3 {
                m.insert(format!("{}|{}", f[0], f[1]), f[2].to_string());
            } else if let Some((k, val)) = e.split_once('=') {
                m.insert(k.to_string(), val.to_string());
            } else {
                return None;
            }
        }
        Some(m)
    };
    match (entries(&p), entries(&a)) {
        (Some(mp), Some(ma)) if !mp.is_empty() || !ma.is_empty() => mp.iter().all(|(k, v)| ma.get(k).is_none_or(|x| x == v)),
        _ => false,
    }
}

fn restore_verified(action: &Action, previous: Option<&Prev>) -> Result<(), String> {
    revert_action(action, previous)?;
    if let Some(prev) = previous {
        if !matches!(prev, Prev::None) {
            let actual = snapshot(action)?;
            let equal = match (prev, &actual) {
                (Prev::Reg { existed: a, vtype: at, hex: ah, .. }, Prev::Reg { existed: b, vtype: bt, hex: bh, .. }) => a == b && (!a || (at == bt && ah == bh)),
                (Prev::Ps { value: a }, Prev::Ps { value: b }) => ps_equivalent(a, b),
                _ => prev == &actual,
            };
            if !equal { return Err("Original value verification failed".into()); }
        }
    }
    Ok(())
}

#[derive(Serialize)]
pub struct ApplyResult {
    pub id: String,
    pub ok: bool,
    pub message: String,
    pub reboot: bool,
    pub restart_explorer: bool,
    /// No se hizo nada porque no había nada que hacer (p. ej. desmarcar un ajuste que Optimaizer no aplicó).
    pub unchanged: bool,
}

pub fn apply(id: &str) -> ApplyResult {
    let result = match find(id) {
        Ok(t) => apply_tweak(&t),
        Err(e) => ApplyResult { id: id.into(), ok: false, message: e, reboot: false, restart_explorer: false, unchanged: false },
    };
    record_operation(id, "apply", &result);
    result
}

/// ¿El ajuste lee o cambia el plan de energía activo?
fn uses_active_plan(t: &Tweak) -> bool {
    t.actions.iter().any(|a| matches!(a, Action::Ps { apply, read, .. } if apply.contains("getactivescheme") || read.contains("getactivescheme")))
}

fn apply_tweak(t: &Tweak) -> ApplyResult {
    apply_tweak_confirmed(t, false)
}

pub fn apply_confirmed(id: &str) -> ApplyResult {
    let result = match find(id) {
        Ok(t) => apply_tweak_confirmed(&t, true),
        Err(e) => failed(id, e),
    };
    record_operation(id, "apply", &result);
    result
}

fn apply_tweak_confirmed(t: &Tweak, confirmed: bool) -> ApplyResult {
    let _g = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    apply_tweak_locked(t, confirmed)
}

fn apply_tweak_locked(t: &Tweak, confirmed: bool) -> ApplyResult {
    let id = t.id.as_str();
    // Durante el Modo Partida está puesto el plan temporal de alto rendimiento: lo que se guardara como
    // «original» sería ese plan, y al salir del Modo Partida se desharía el ajuste sin avisar.
    if uses_active_plan(t) && crate::game::is_active() {
        return ApplyResult { id: id.into(), ok: false, message: tr!("Desactiva el Modo Partida antes de cambiar ajustes de energía", "Turn off Match Mode before changing power settings").into(), reboot: false, restart_explorer: false, unchanged: false };
    }
    let mut backup = match load_backup_checked() { Ok(b) => b, Err(e) => return failed(id, e) };
    let missing = backup.get(id).map(|e| e.prev.len() < t.actions.len()).unwrap_or(true);
    let created = !backup.contains_key(id);
    if let Some(entry) = backup.get(id) {
        let checks = ps_checks(&[t]);
        for (i, action) in t.actions.iter().enumerate() {
            let Some(original) = entry.prev.get(i) else { continue };
            let current = match snapshot(action) { Ok(value) => value, Err(e) => return failed(id, e) };
            if let (Prev::Ps { value: old }, Prev::Ps { value: fresh }) = (original, &current) {
                let plan = |value: &str| value.split_once('|').map(|(guid, _)| guid.to_ascii_lowercase()).filter(|guid| guid.len() == 36);
                if plan(old).is_some() && plan(old) != plan(fresh) {
                    return failed(id, tr!("Restaura primero el ajuste del plan anterior.", "Restore the previous power plan setting first.").into());
                }
            }
            let wanted = match action {
                Action::Reg { path, name, kind, value } => reg_matches(path, name, kind, value),
                Action::Svc { name, start } => svc_start(name) == Some(start_code(start)),
                Action::Ps { .. } => checks.get(&format!("{}#{}", t.id, i)).copied().flatten() == Some(true),
            };
            if !wanted && current != *original && !confirmed {
                return failed(id, "EXTERNAL_CHANGE".into());
            }
        }
    }
    if missing {
        match backup.get_mut(id) {
            // Una versión nueva añadió acciones a un ajuste ya aplicado: guarda el original solo de las nuevas.
            Some(e) => {
                let from = e.prev.len();
                match t.actions[from..].iter().map(snapshot).collect::<Result<Vec<_>, _>>() {
                    Ok(prev) => e.prev.extend(prev), Err(e) => return failed(id, e),
                }
            }
            None => {
                let prev = match t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>() { Ok(p) => p, Err(e) => return failed(id, e) };
                backup.insert(id.to_string(), BackupEntry { applied_at: now(), prev, attempted: Some(Vec::new()) });
            }
        }
        if let Err(e) = save_backup(&backup) {
            return ApplyResult { id: id.into(), ok: false, message: e, reboot: false, restart_explorer: false, unchanged: false };
        }
    }
    let mut errors = Vec::new();
    let mut attempted = Vec::new();
    for (i, action) in t.actions.iter().enumerate() {
        attempted.push(i);
        if let Some(entry) = backup.get_mut(id) {
            if let Some(indices) = entry.attempted.as_mut() {
                if !indices.contains(&i) { indices.push(i); }
            }
        }
        if let Err(e) = save_backup(&backup) { return failed(id, e); }
        if let Err(e) = apply_action(action) {
            errors.push(e);
            if !t.any { break; }
        }
    }
    let ok = errors.is_empty() || (t.any && errors.len() < attempted.len());
    if created && !ok {
        let mut restored = true;
        if let Some(entry) = backup.get(id) {
            for &i in attempted.iter().rev() {
                if let Err(e) = restore_verified(&t.actions[i], entry.prev.get(i)) {
                    errors.push(format!("Recovery: {e}"));
                    restored = false;
                }
            }
        }
        if restored {
            backup.remove(id);
            if let Err(e) = save_backup(&backup) { errors.push(e); }
        }
    }
    let mut not_set = false;
    if ok && !t.reboot {
        let checks = ps_checks(&[t]);
        if t.actions.iter().enumerate().any(|(i, a)| matches!(a, Action::Ps { .. }) && checks.get(&format!("{}#{}", t.id, i)).copied().flatten().is_none()) {
            return failed(id, tr!("No se pudo verificar el cambio. Se conserva el respaldo para restaurar o reintentar.", "The change could not be verified. The backup is preserved for restoring or retrying.").into());
        }
        let (hits, total) = real_hits(t, &checks);
        not_set = total > 0 && hits == 0;
    }
    let ok = ok && !not_set;
    if ok && !t.live.is_empty() {
        crate::live::refresh(&t.live);
    }
    ApplyResult {
        id: id.into(),
        ok,
        message: if not_set {
            tr!("Windows no aplicó el cambio: el ajuste sigue como estaba", "Windows didn't apply the change: the setting is still as it was").into()
        } else if errors.is_empty() {
            tr!("Aplicado", "Applied").into()
        } else if ok {
            tr!(
                "Aplicado (parte de los valores están bloqueados en este PC; se usó otro camino)",
                "Applied (some values are locked on this PC; another way was used)"
            )
            .into()
        } else {
            errors.join(" · ")
        },
        reboot: t.reboot,
        restart_explorer: t.restart_explorer,
        unchanged: false,
    }
}

pub fn revert(id: &str) -> ApplyResult {
    let result = match find(id) {
        Ok(t) => revert_tweak(&t),
        Err(e) => ApplyResult { id: id.into(), ok: false, message: e, reboot: false, restart_explorer: false, unchanged: false },
    };
    record_operation(id, "revert", &result);
    result
}

fn revert_tweak(t: &Tweak) -> ApplyResult {
    let id = t.id.as_str();
    // Con el Modo Partida activo está puesto su plan temporal: restaurar ahora mezclaría los dos planes.
    if uses_active_plan(t) && crate::game::is_active() {
        return failed(id, tr!("Desactiva el Modo Partida antes de restaurar ajustes de energía", "Turn off Match Mode before restoring power settings").into());
    }
    let _g = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut backup = match load_backup_checked() { Ok(b) => b, Err(e) => return failed(id, e) };
    let entry = backup.get(id).cloned();
    if entry.is_none() {
        // Optimaizer no aplicó este ajuste: el PC ya venía así. No se toca nada de lo que puso el usuario u otro programa.
        return ApplyResult {
            id: id.into(),
            ok: false,
            message: tr!(
                "Tu PC ya estaba así antes de Optimaizer, así que no hay nada que deshacer. No se cambió nada.",
                "Your PC was already like this before Optimaizer, so there's nothing to undo. Nothing was changed."
            )
            .into(),
            reboot: false,
            restart_explorer: false,
            unchanged: true,
        };
    }
    let mut errors = vec![];
    for (i, a) in t.actions.iter().enumerate().rev() {
        if entry.as_ref().and_then(|e| e.attempted.as_ref()).is_some_and(|indices| !indices.contains(&i)) { continue; }
        let p = entry.as_ref().and_then(|e| e.prev.get(i));
        if entry.is_some() && p.is_none() {
            continue; // acción añadida en una versión posterior y nunca aplicada: no hay nada que deshacer
        }
        if let Err(e) = restore_verified(a, p) {
            errors.push(e);
        }
    }
    if errors.is_empty() {
        backup.remove(id);
        if let Err(e) = save_backup(&backup) { errors.push(e); }
        if !t.live.is_empty() {
            crate::live::refresh(&t.live);
        }
    }
    ApplyResult {
        id: id.into(),
        ok: errors.is_empty(),
        message: if errors.is_empty() {
            tr!("Restaurado al estado original", "Restored to the original state").into()
        } else {
            errors.join(" · ")
        },
        reboot: t.reboot,
        restart_explorer: t.restart_explorer,
        unchanged: false,
    }
}

/// Estado de todos los ajustes: "on" | "off" | "partial", más si tenemos copia de seguridad.
/// Ejecuta de una vez las comprobaciones PowerShell de los ajustes dados (mucho más rápido que una a una).
fn ps_checks(tweaks: &[&Tweak]) -> BTreeMap<String, Option<bool>> {
    let mut script = String::from("$r=@{}\n");
    let mut any = false;
    for t in tweaks {
        for (i, a) in t.actions.iter().enumerate() {
            if let Action::Ps { check, .. } = a {
                any = true;
                script.push_str(&format!(
                    "try {{ $r['{}#{}'] = [bool](& {{ {} }}) }} catch {{ $r['{}#{}'] = $null }}\n",
                    t.id, i, check, t.id, i
                ));
            }
        }
    }
    if !any {
        return BTreeMap::new();
    }
    script.push_str("$r | ConvertTo-Json -Compress");
    ps::run(&script).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Cuántas acciones del ajuste están puestas de verdad en Windows ahora mismo: (puestas, comprobables).
fn real_hits(t: &Tweak, ps_results: &BTreeMap<String, Option<bool>>) -> (usize, usize) {
    let (mut hits, mut total) = (0, 0);
    for (i, a) in t.actions.iter().enumerate() {
        let m = match a {
            Action::Reg { path, name, kind, value } => Some(reg_matches(path, name, kind, value)),
            Action::Svc { name, start } => svc_start(name).map(|c| c == start_code(start) || (c == 4 && start == "manual")),
            Action::Ps { .. } => ps_results.get(&format!("{}#{}", t.id, i)).copied().flatten(),
        };
        if let Some(m) = m {
            total += 1;
            if m {
                hits += 1;
            }
        }
    }
    (hits, total)
}

/// Lee el estado sin eliminar originales. Una lectura fallida es desconocida.
pub fn status_all() -> BTreeMap<String, Value> {
    let cat = catalog();
    let all: Vec<&Tweak> = cat.tweaks.iter().collect();
    let ps_results = ps_checks(&all);


    let _g = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let backup_result = load_backup_checked();
    let unreadable = backup_result.is_err();
    let backup = backup_result.unwrap_or_default();
    let mut out = BTreeMap::new();
    for t in &cat.tweaks {
        let (hits, total) = real_hits(t, &ps_results);
        let registry_error = t.actions.iter().any(|a| match a {
            Action::Reg { path, name, .. } => read_raw_checked(path, name).is_err(),
            Action::Svc { name, .. } => read_raw_checked(&svc_path(name), "Start").is_err(),
            _ => false,
        });
        let unknown = unreadable || registry_error || t.actions.iter().enumerate().any(|(i, a)| matches!(a, Action::Ps { .. }) && ps_results.get(&format!("{}#{}", t.id, i)).copied().flatten().is_none());
        let state = if unknown { "unknown" } else if total == 0 || hits == 0 {
            "off"
        } else if hits == total || (t.any && backup.contains_key(&t.id)) {
            "on"
        } else if backup.contains_key(&t.id) {
            "partial"
        } else {
            // Sin haberlo aplicado Optimaizer, que coincidan algunos valores es lo normal en Windows
            // (p. ej. servicios que ya vienen en manual): no es «aplicado parcialmente».
            "off"
        };
        out.insert(
            t.id.clone(),
            serde_json::json!({ "state": state, "backup": backup.contains_key(&t.id) }),
        );
    }
    out
}

/// IDs de los ajustes con copia de seguridad (aplicados por Optimaizer).
pub fn applied_ids() -> Vec<String> {
    // Solo los que siguen en el catálogo (un ajuste retirado en una versión nueva ya no se lista).
    let cat = catalog();
    let _g = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load_backup().keys().filter(|k| cat.tweaks.iter().any(|t| &t.id == *k)).cloned().collect()
}

pub fn restart_explorer() {
    let _ = ps::run("Stop-Process -Name explorer -Force; for($i=0; $i -lt 25 -and -not (Get-Process explorer -EA SilentlyContinue); $i++){ Start-Sleep -Milliseconds 200 }; if (-not (Get-Process explorer -EA SilentlyContinue)) { Start-Process explorer.exe }");
}

/// Crea un punto de restauración del sistema (requiere administrador).
pub fn create_restore_point(desc: &str) -> Result<String, String> {
    // Windows limita a un punto cada 24 h; desactivamos el límite temporalmente.
    let script = format!(
        "$k='HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore';\
         $old=(Get-ItemProperty $k -EA SilentlyContinue).SystemRestorePointCreationFrequency;\
         Set-ItemProperty $k SystemRestorePointCreationFrequency 0 -Type DWord;\
         try {{ Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -EA SilentlyContinue; Checkpoint-Computer -Description {} -RestorePointType MODIFY_SETTINGS }}\
         finally {{ if ($null -eq $old) {{ Remove-ItemProperty $k SystemRestorePointCreationFrequency -EA SilentlyContinue }} else {{ Set-ItemProperty $k SystemRestorePointCreationFrequency $old -Type DWord }} }};\
         'ok'",
        ps::quote(desc)
    );
    ps::run(&script).map(|_| tr!("Punto de restauración creado", "Restore point created").into())
}

// ───────────────────────────── utilidades ─────────────────────────────

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn vtype_from(n: u32) -> RegType {
    match n {
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        3 => REG_BINARY,
        4 => REG_DWORD,
        7 => REG_MULTI_SZ,
        11 => REG_QWORD,
        _ => REG_BINARY,
    }
}

fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let clean: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if !clean.len().is_multiple_of(2) {
        return Err(tr!("Valor binario inválido", "Invalid binary value").into());
    }
    (0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_original_restores_after_new_version_load() {
        const BASE: &str = r"Software\OptimaizerLegacyMigrationTest";
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = root.create_subkey(BASE).unwrap();
        key.set_value("Value", &1u32).unwrap();
        let tweak: Tweak = serde_json::from_value(serde_json::json!({
            "id":"selftest_legacy_restore", "category":"juegos", "name":"test", "description":"",
            "level":0, "risk":"bajo", "actions":[
                {"t":"reg","path":format!(r"HKCU\{BASE}"),"name":"Value","kind":"dword","value":1}
            ]
        })).unwrap();
        {
            let _guard = BACKUP_LOCK.lock().unwrap();
            let mut backup = load_backup_checked().unwrap();
            let legacy = serde_json::json!({"applied_at":1,"prev":[{"t":"reg","existed":true,"vtype":4,"hex":"07000000","key_from":null}]});
            backup.insert(tweak.id.clone(), serde_json::from_value(legacy).unwrap());
            save_backup(&backup).unwrap();
        }
        let result = revert_tweak(&tweak);
        assert!(result.ok, "{}", result.message);
        assert_eq!(key.get_value::<u32, _>("Value").unwrap(), 7);
        assert!(!load_backup_checked().unwrap().contains_key(&tweak.id));
        root.delete_subkey_all(BASE).unwrap();
    }

    #[test]
    fn legacy_backup_and_read_errors_remain_recoverable() {
        let file = std::env::temp_dir().join(format!("optimaizer-legacy-{}.json", std::process::id()));
        let legacy = r#"{"old":{"applied_at":1,"prev":[{"t":"ps","value":"original"}]}}"#;
        std::fs::write(&file, legacy).unwrap();
        let backup = read_backup(&file).unwrap();
        assert!(backup["old"].attempted.is_none());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), legacy);
        assert!(read_backup(file.parent().unwrap()).is_err());
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn restore_verification_understands_context_dependent_reads() {
        let g1 = "381b4222-f694-41f0-9685-ff5bb260df2e";
        let g2 = "3f6c1a2e-7b1d-4c55-9a51-0e7a11a0f001";
        assert!(ps_equivalent(&format!("{g1}|5"), &format!("{g1}|5")));
        assert!(!ps_equivalent(&format!("{g1}|5"), &format!("{g1}|100")));
        assert!(ps_equivalent(&format!("{g1}|5"), &format!("{g2}|100")));
        assert!(ps_equivalent("{A}=1.1.1.1,8.8.8.8;{B}=", "{A}=1.1.1.1 8.8.8.8;{B}=;{C}=9.9.9.9"));
        assert!(!ps_equivalent("{A}=1.1.1.1", "{A}=8.8.8.8"));
        assert!(ps_equivalent("Wi-Fi|*EEE|1;Ethernet|*EEE|1", "Wi-Fi|*EEE|1"));
        assert!(!ps_equivalent("Ethernet|*EEE|1", "Ethernet|*EEE|0"));
        assert!(ps_equivalent("Enabled", "EnablePending"));
        assert!(!ps_equivalent("Enabled", "Disabled"));
        assert!(!ps_equivalent("1", "0"));
        assert!(!ps_equivalent("original", "changed"));
    }

    #[test]
    fn malformed_backup_is_preserved() {
        let file = std::env::temp_dir().join(format!("optimaizer-invalid-{}.json", std::process::id()));
        std::fs::write(&file, "{broken").unwrap();
        assert!(read_backup(&file).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{broken");
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn failed_recovery_keeps_original() {
        let t: Tweak = serde_json::from_value(serde_json::json!({
            "id":"selftest_recovery", "category":"juegos", "name":"test", "description":"",
            "level":0, "risk":"bajo", "actions":[
                {"t":"ps","read":"'original'","apply":"throw 'apply failure'",
                 "revert":"throw 'restore failure'","check":"throw 'read failure'"}
            ]
        })).unwrap();
        let r = apply_tweak(&t);
        assert!(!r.ok && r.message.contains("Recovery:"));
        assert!(load_backup_checked().unwrap().contains_key(&t.id));
        assert_eq!(ps_checks(&[&t]).get("selftest_recovery#0"), Some(&None));
        let _g = BACKUP_LOCK.lock().unwrap();
        let mut backup = load_backup_checked().unwrap();
        backup.remove(&t.id);
        save_backup(&backup).unwrap();
    }

    #[test]
    fn snapshot_failure_prevents_apply() {
        let t: Tweak = serde_json::from_value(serde_json::json!({
            "id":"selftest_snapshot", "category":"juegos", "name":"test", "description":"",
            "level":0, "risk":"bajo", "actions":[
                {"t":"ps","read":"throw 'snapshot unavailable'","apply":"throw 'must not run'",
                 "revert":"","check":"$false"}
            ]
        })).unwrap();
        let r = apply_tweak(&t);
        assert!(!r.ok && !r.message.contains("must not run"));
        assert!(!load_backup_checked().unwrap().contains_key(&t.id));
    }

    use super::*;

    /// Desmarcar un ajuste que Optimaizer nunca aplicó no debe tocar nada (antes borraba los valores del usuario).
    #[test]
    fn revert_without_backup_changes_nothing() {
        const BASE: &str = r"Software\OptimaizerSelfTestNoBackup";
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(BASE);
        let (k, _) = hkcu.create_subkey(BASE).unwrap();
        k.set_value("Mine", &"del usuario").unwrap();
        let t: Tweak = serde_json::from_value(serde_json::json!({
            "id": "selftest_nobackup", "category": "juegos", "name": "test", "description": "", "level": 0,
            "risk": "bajo", "actions": [
                {"t":"reg","path":r"HKCU\Software\OptimaizerSelfTestNoBackup","name":"Mine","kind":"string","value":"del usuario"}
            ]
        })).unwrap();
        assert!(!load_backup().contains_key("selftest_nobackup"));
        let r = revert_tweak(&t);
        assert!(!r.ok && r.unchanged, "{}", r.message);
        assert_eq!(k.get_value::<String, _>("Mine").unwrap(), "del usuario");
        hkcu.delete_subkey_all(BASE).unwrap();
    }

    /// Aplica y revierte un ajuste sobre una clave de prueba en HKCU (no toca Windows).
    #[test]
    fn apply_then_revert_restores_exactly() {
        const BASE: &str = r"Software\OptimaizerSelfTest";
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(BASE);
        let (k, _) = hkcu.create_subkey(BASE).unwrap();
        k.set_value("Existing", &7u32).unwrap();
        k.set_value("Text", &"hola").unwrap();

        let root = r"HKCU\Software\OptimaizerSelfTest";
        let deep = r"HKCU\Software\OptimaizerSelfTest\New\Deep";
        let t: Tweak = serde_json::from_value(serde_json::json!({
            "id": "selftest_tmp", "category": "juegos", "name": "test", "description": "", "level": 0,
            "risk": "bajo", "actions": [
                {"t":"reg","path":root,"name":"Existing","kind":"dword","value":0},
                {"t":"reg","path":root,"name":"Text","kind":"string","value":"adios"},
                {"t":"reg","path":deep,"name":"Created","kind":"binary","value":"0a0b"},
                {"t":"reg","path":root,"name":"Existing2","kind":"dword","value":null}
            ]
        })).unwrap();

        let r = apply_tweak(&t);
        assert!(r.ok, "{}", r.message);
        assert_eq!(k.get_value::<u32, _>("Existing").unwrap(), 0);
        assert_eq!(k.get_value::<String, _>("Text").unwrap(), "adios");
        for a in &t.actions {
            if let Action::Reg { path, name, kind, value } = a {
                assert!(reg_matches(path, name, kind, value), "{path} / {name} no coincide tras aplicar");
            }
        }

        let r = revert_tweak(&t);
        assert!(r.ok, "{}", r.message);
        assert_eq!(k.get_value::<u32, _>("Existing").unwrap(), 7);
        assert_eq!(k.get_value::<String, _>("Text").unwrap(), "hola");
        assert!(hkcu.open_subkey(format!(r"{BASE}\New")).is_err(), "las claves creadas deben borrarse al revertir");
        assert!(!load_backup().contains_key("selftest_tmp"));
        hkcu.delete_subkey_all(BASE).unwrap();
    }
}

#[cfg(test)]
#[path = "ida_y_vuelta.rs"]
mod ida_y_vuelta;
