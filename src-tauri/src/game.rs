//! Modo Partida: prioridad de CPU para el juego, plan de energía temporal, liberar RAM en espera.

use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use winreg::enums::*;
use winreg::RegKey;

use crate::{ps, win};

const IFEO: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options";
/// Plan duplicado de "Máximo rendimiento" que crea Optimaizer (GUID fijo para poder reconocerlo).
pub const OUR_PLAN: &str = "3f6c1a2e-7b1d-4c55-9a51-0e7a11a0f001";
const HIGH_PLAN: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

static PREV_PLAN: Mutex<Option<String>> = Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Cambia en cada activación: un vigilante de una partida anterior sabe que ya no le toca.
static SESSION: AtomicU64 = AtomicU64::new(0);

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn session() -> u64 {
    SESSION.load(Ordering::SeqCst)
}

/// Procesos con ventana visible (candidatos a ser el juego).
pub fn list_processes() -> Value {
    let script = r#"Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.Id -ne $PID } |
      Sort-Object WorkingSet64 -Descending |
      Select-Object Id, ProcessName, MainWindowTitle, Path, @{n='MemMB';e={[int]($_.WorkingSet64/1MB)}},
        @{n='Priority';e={ try { [string]$_.PriorityClass } catch { '' } }} |
      ConvertTo-Json -Compress"#;
    match ps::run(script).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        Some(Value::Array(a)) => Value::Array(a),
        Some(v @ Value::Object(_)) => Value::Array(vec![v]),
        _ => Value::Array(vec![]),
    }
}

/// Prioridad persistente: Windows aplicará "Alta" cada vez que se abra ese .exe (IFEO\PerfOptions).
pub fn set_persistent_priority(exe: &str, enabled: bool) -> Result<(), String> {
    let exe = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_string();
    if !exe.to_ascii_lowercase().ends_with(".exe") || exe.contains("..") {
        return Err(tr!("Nombre de ejecutable inválido", "Invalid executable name").into());
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = format!("{IFEO}\\{exe}\\PerfOptions");
    if enabled {
        let (k, _) = hklm.create_subkey(&path).map_err(|e| trf!("{e} (¿administrador?)", "{e} (Administrator?)"))?;
        k.set_value("CpuPriorityClass", &3u32).map_err(|e| e.to_string())?; // 3 = Alta
    } else {
        let _ = hklm.delete_subkey_all(&path);
        // si la clave del exe quedó vacía, la quitamos
        if let Ok(k) = hklm.open_subkey(format!("{IFEO}\\{exe}")) {
            if k.enum_keys().next().is_none() && k.enum_values().next().is_none() {
                let _ = hklm.delete_subkey(format!("{IFEO}\\{exe}"));
            }
        }
    }
    Ok(())
}

pub fn list_persistent() -> Vec<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(root) = hklm.open_subkey(IFEO) else { return vec![] };
    root.enum_keys()
        .flatten()
        .filter(|name| {
            root.open_subkey(format!("{name}\\PerfOptions"))
                .and_then(|k| k.get_value::<u32, _>("CpuPriorityClass"))
                .map(|v| v == 3)
                .unwrap_or(false)
        })
        .collect()
}

pub(crate) fn active_plan() -> Option<String> {
    let out = ps::exec("powercfg.exe", &["/getactivescheme"]).ok()?;
    out.split_whitespace().find(|w| w.len() == 36 && w.matches('-').count() == 4).map(|s| s.to_string())
}

fn plan_exists(guid: &str) -> bool {
    ps::exec("powercfg.exe", &["/list"]).map(|s| s.to_lowercase().contains(guid)).unwrap_or(false)
}

/// Activa el Modo Partida. En portátiles con batería no cambia el plan de energía.
pub fn start(pid: Option<u32>) -> Value {
    ACTIVE.store(true, Ordering::SeqCst);
    SESSION.fetch_add(1, Ordering::SeqCst);
    let mut steps = vec![];
    let laptop_on_battery = win::has_battery() && !win::on_ac_power();

    if laptop_on_battery {
        steps.push(tr!("Plan de energía sin cambios (portátil usando batería)", "Power plan unchanged (laptop on battery)").to_string());
    } else if let Some(prev) = active_plan() {
        let target = if plan_exists(OUR_PLAN) { OUR_PLAN } else { HIGH_PLAN };
        if prev != target && ps::exec("powercfg.exe", &["/setactive", target]).is_ok() {
            // También en disco: si el PC se apaga o la app se cierra en plena partida, se restaura al volver a abrirla.
            let _ = std::fs::write(plan_file(), &prev);
            *PREV_PLAN.lock().unwrap() = Some(prev);
            steps.push(tr!("Plan de energía de alto rendimiento activado temporalmente", "High performance power plan turned on temporarily").into());
        } else if prev == target {
            steps.push(tr!("Ya estabas en un plan de alto rendimiento", "You were already on a high performance power plan").into());
        } else {
            steps.push(tr!("No se pudo cambiar el plan de energía", "Couldn't change the power plan").into());
        }
    }

    match crate::ram::purge() {
        Ok(b) => steps.push(tr!("RAM en espera liberada: {} MB", "Standby RAM freed: {} MB", b / 1_048_576)),
        Err(e) => steps.push(trf!("No se pudo liberar RAM en espera: {e}", "Couldn't free standby RAM: {e}")),
    }
    if ps::exec("ipconfig.exe", &["/flushdns"]).is_ok() {
        steps.push(tr!("Caché DNS vaciada", "DNS cache cleared").into());
    }
    if let Some(pid) = pid {
        match win::set_priority(pid, "high") {
            Ok(_) => steps.push(tr!("Prioridad de CPU del juego: Alta", "Game CPU priority: High").into()),
            Err(e) => steps.push(trf!("Prioridad del juego: {e}", "Game priority: {e}")),
        }
    }
    serde_json::json!({ "active": true, "steps": steps })
}

fn plan_file() -> std::path::PathBuf {
    crate::tweaks::data_dir().join("plan-antes-de-partida.txt")
}

/// Al abrir la app: si quedó un Modo Partida a medias (apagón, cierre forzado, actualización), devuelve el plan original.
pub fn restore_leftover_plan() {
    if let Ok(prev) = std::fs::read_to_string(plan_file()) {
        let prev = prev.trim();
        if prev.len() == 36 && prev.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            let _ = ps::exec("powercfg.exe", &["/setactive", prev]);
        }
        let _ = std::fs::remove_file(plan_file());
    }
}

pub fn stop() -> Value {
    ACTIVE.store(false, Ordering::SeqCst);
    let mut steps = vec![];
    let _ = std::fs::remove_file(plan_file());
    if let Some(prev) = PREV_PLAN.lock().unwrap().take() {
        if ps::exec("powercfg.exe", &["/setactive", &prev]).is_ok() {
            steps.push(tr!("Plan de energía original restaurado", "Original power plan restored").to_string());
        }
    } else {
        steps.push(tr!("No había nada que restaurar", "There was nothing to restore").to_string());
    }
    serde_json::json!({ "active": false, "steps": steps })
}

/// Fuerza la GPU dedicada (alto rendimiento) para un ejecutable, como en Configuración → Pantalla → Gráficos.
/// Clave en HKCU: no necesita administrador. Útil en PCs/portátiles con gráfica integrada + dedicada.
pub fn set_gpu_preference(exe_path: &str, high: bool) -> Result<(), String> {
    if !exe_path.to_ascii_lowercase().ends_with(".exe") || !std::path::Path::new(exe_path).is_absolute() {
        return Err(tr!("Ruta de ejecutable inválida", "Invalid executable path").into());
    }
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\DirectX\UserGpuPreferences")
        .map_err(|e| e.to_string())?;
    // Windows guarda ahí más ajustes por app (HDR automático, modo ventana optimizado…): solo se toca GpuPreference.
    let cur: String = k.get_value(exe_path).unwrap_or_default();
    let mut parts: Vec<&str> = cur.split(';').filter(|p| !p.is_empty() && !p.starts_with("GpuPreference=")).collect();
    if high {
        parts.insert(0, "GpuPreference=2");
    }
    if parts.is_empty() {
        let _ = k.delete_value(exe_path);
        return Ok(());
    }
    k.set_value(exe_path, &format!("{};", parts.join(";"))).map_err(|e| e.to_string())
}

pub fn list_gpu_preferences() -> Vec<String> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\DirectX\UserGpuPreferences")
        .map(|k| {
            k.enum_values()
                .flatten()
                .filter(|(name, _)| name.to_ascii_lowercase().ends_with(".exe"))
                .filter(|(name, _)| k.get_value::<String, _>(name).map(|v| v.contains("GpuPreference=2")).unwrap_or(false))
                .map(|(name, _)| name)
                .collect()
        })
        .unwrap_or_default()
}

pub fn kill(pid: u32) -> Result<(), String> {
    ps::exec("taskkill.exe", &["/PID", &pid.to_string(), "/T"]).map(|_| ())
}
