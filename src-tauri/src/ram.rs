//! Optimizador de RAM: qué la está usando, la lista en espera y su vaciado automático mientras juegas.
//!
//! Solo se vacía la lista en espera (lo mismo que ISLC o RAMMap). No se vacía la memoria de los programas
//! («limpiadores de RAM»): obliga a volver a leerla del disco y da más tirones, no menos.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{game, ps, win};

const MB: u64 = 1024 * 1024;
/// Se vacía solo si quedan menos de esto libre de verdad…
const AUTO_FREE_BELOW: u64 = 300 * MB;
/// …y hay al menos esto en espera (si no, no hay nada que ganar).
const AUTO_STANDBY_ABOVE: u64 = 2048 * MB;
/// Como mucho una vez cada 5 minutos: vaciarla tira la caché de archivos del juego y, si se repite, da tirones.
const AUTO_COOLDOWN_S: u64 = 300;

#[derive(Serialize, Deserialize, Default, Clone)]
struct Config {
    auto: bool,
}

static CONFIG: Mutex<Option<Config>> = Mutex::new(None);
static PURGES: AtomicU64 = AtomicU64::new(0);
static LAST_PURGE: AtomicU64 = AtomicU64::new(0);
static LAST_FREED: AtomicU64 = AtomicU64::new(0);

fn file() -> std::path::PathBuf {
    crate::tweaks::data_dir().join("ram.json")
}

fn config() -> Config {
    let mut c = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    c.get_or_insert_with(|| std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
        .clone()
}

pub fn set_auto(on: bool) -> Result<(), String> {
    let c = Config { auto: on };
    std::fs::write(file(), serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    *CONFIG.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
    Ok(())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Vacía la lista en espera y lo apunta (para el contador de la pantalla).
pub fn purge() -> Result<u64, String> {
    let freed = win::purge_standby_list()?;
    PURGES.fetch_add(1, Ordering::SeqCst);
    LAST_PURGE.store(now(), Ordering::SeqCst);
    LAST_FREED.store(freed, Ordering::SeqCst);
    Ok(freed)
}

fn purge_auto() -> Result<u64, String> {
    let freed = win::purge_standby_list_low_priority()?;
    PURGES.fetch_add(1, Ordering::SeqCst);
    LAST_PURGE.store(now(), Ordering::SeqCst);
    LAST_FREED.store(freed, Ordering::SeqCst);
    Ok(freed)
}

pub fn status() -> Value {
    let (total, avail, load) = win::memory();
    let lists = win::memory_lists();
    json!({
        "total": total, "avail": avail, "load": load,
        "standby": lists.map(|l| l.0), "free": lists.map(|l| l.1), "modified": lists.map(|l| l.2),
        "auto": config().auto, "game": game::is_active(),
        "purges": PURGES.load(Ordering::SeqCst), "last_purge": LAST_PURGE.load(Ordering::SeqCst),
        "last_freed": LAST_FREED.load(Ordering::SeqCst),
        "free_below_mb": AUTO_FREE_BELOW / MB, "standby_above_mb": AUTO_STANDBY_ABOVE / MB,
    })
}

/// Programas que más RAM usan, agrupados por nombre (Chrome abre decenas de procesos).
/// `window`: alguno tiene ventana, es decir, lo abriste tú y se puede cerrar desde aquí.
pub fn top() -> Value {
    let script = r#"$me=$PID
Get-Process | Where-Object { $_.Id -ne $me -and $_.Id -ne 0 } | Group-Object ProcessName | ForEach-Object {
  $w=@($_.Group | Where-Object { $_.MainWindowHandle -ne 0 })
  $title= if ($w.Count) { [string]$w[0].MainWindowTitle } else { '' }
  $desc= try { [string]($_.Group | Where-Object { $_.Path } | Select-Object -First 1).Description } catch { '' }
  [pscustomobject]@{ name=$_.Name; mb=[int](($_.Group | Measure-Object WorkingSet64 -Sum).Sum/1MB); count=$_.Count;
    window=[bool]$w.Count; title=$title; desc=$desc; pids=@($_.Group | ForEach-Object { $_.Id }) }
} | Sort-Object mb -Descending | Select-Object -First 14 | ConvertTo-Json -Compress -Depth 3"#;
    let mut list = match ps::run(script).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        Some(Value::Array(a)) => a,
        Some(v @ Value::Object(_)) => vec![v],
        _ => vec![],
    };
    // Solo se ofrece cerrar lo que abriste tú (tiene ventana) y no es parte de Windows.
    for p in &mut list {
        let name = p["name"].as_str().unwrap_or("").to_lowercase();
        p["closable"] = Value::from(p["window"].as_bool().unwrap_or(false) && !NEVER_CLOSE.contains(&name.as_str()));
    }
    Value::Array(list)
}

/// Procesos que nunca se ofrecen cerrar: Windows, el escritorio y la propia ventana de Optimaizer.
const NEVER_CLOSE: &[&str] = &[
    "explorer", "applicationframehost", "lockapp", "dwm", "csrss", "winlogon", "wininit", "lsass", "services", "smss", "svchost", "system", "registry",
    "memory compression", "optimaizer", "msedgewebview2", "searchhost", "startmenuexperiencehost", "shellexperiencehost",
    "textinputhost", "sihost", "ctfmon", "fontdrvhost", "audiodg", "msmpeng", "securityhealthsystray",
    "vgc", "vgtray", "beservice", "easyanticheat", "easyanticheat_eos", "faceitclient", "faceitservice",
];

/// Cierra un programa por su nombre: le pide a cada ventana que se cierre (como pulsar la X), sin forzar ni matar hijos (/T).
pub fn close(name: &str) -> Result<(), String> {
    if name.is_empty() || name.contains(['\\', '/', ':', '*', '?']) || NEVER_CLOSE.contains(&name.to_lowercase().as_str()) {
        return Err(tr!("Ese proceso es de Windows o de un antitrampas: no se cierra desde aquí", "That process belongs to Windows or an anti-cheat: it can't be closed from here").into());
    }
    let exe = format!("{name}.exe");
    ps::exec("taskkill.exe", &["/IM", &exe]).map(|_| ())
}

/// Vigilante: mientras el Modo Partida está activo y el automático encendido, vacía las páginas de baja prioridad
/// de la lista en espera cuando queda poca RAM libre de verdad. Sin admin no puede leer las listas y no hace nada.
pub fn watch() {
    loop {
        std::thread::sleep(Duration::from_secs(4));
        if !config().auto || !game::is_active() || now().saturating_sub(LAST_PURGE.load(Ordering::SeqCst)) < AUTO_COOLDOWN_S {
            continue;
        }
        if let Some((standby, free, _)) = win::memory_lists() {
            if free < AUTO_FREE_BELOW && standby > AUTO_STANDBY_ABOVE {
                let _ = purge_auto();
            }
        }
    }
}
