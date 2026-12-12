//! Modo Partida: prioridad de CPU para el juego y plan de energía temporal; todo se devuelve al salir.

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

static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Cambia en cada activación: un vigilante de una partida anterior sabe que ya no le toca.
static SESSION: AtomicU64 = AtomicU64::new(0);

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn session() -> u64 {
    SESSION.load(Ordering::SeqCst)
}

/// Procesos con ventana visible (candidatos a ser el juego). Excluye el escritorio, navegadores y chat.
const NON_GAME_PROCS: &[&str] = &[
    "explorer", "optimaizer", "msedgewebview2", "applicationframehost", "textinputhost", "searchhost",
    "shellexperiencehost", "startmenuexperiencehost", "taskmgr", "cmd", "powershell", "pwsh", "windowsterminal",
    "discord", "obs64", "steamwebhelper", "epicwebhelper", "chrome", "msedge", "firefox", "brave", "opera",
    "spotify", "systemsettings",
];

pub fn list_processes() -> Value {
    let script = r#"Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.Id -ne $PID } |
      Sort-Object WorkingSet64 -Descending |
      Select-Object Id, ProcessName, MainWindowTitle, Path, @{n='MemMB';e={[int]($_.WorkingSet64/1MB)}},
        @{n='Priority';e={ try { [string]$_.PriorityClass } catch { '' } }} |
      ConvertTo-Json -Compress"#;
    let raw = match ps::run(script).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        Some(Value::Array(a)) => a,
        Some(v @ Value::Object(_)) => vec![v],
        _ => vec![],
    };
    Value::Array(
        raw.into_iter()
            .filter(|p| {
                let n = p["ProcessName"].as_str().unwrap_or("").to_ascii_lowercase();
                !n.is_empty() && !NON_GAME_PROCS.contains(&n.as_str())
            })
            .collect(),
    )
}

/// Prioridad persistente: Windows aplicará "Por encima de lo normal" (6) cada vez que se abra ese .exe (IFEO\PerfOptions).
/// No usa "Alta" (3) para no quitarle CPU al audio (audiodg), al ratón o a Discord.
pub fn set_persistent_priority(exe: &str, enabled: bool) -> Result<(), String> {
    let exe = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_string();
    let low = exe.to_ascii_lowercase();
    let stem = low.strip_suffix(".exe").unwrap_or("");
    if stem.is_empty() || exe.contains("..") {
        return Err(tr!("Nombre de ejecutable inválido", "Invalid executable name").into());
    }
    if enabled && NON_GAME_PROCS.contains(&stem) {
        return Err(tr!("Ese programa no es un juego: no conviene subirle la prioridad fija", "That app isn't a game: setting a permanent high priority isn't recommended").into());
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = format!("{IFEO}\\{exe}\\PerfOptions");
    if enabled {
        let (k, _) = hklm.create_subkey(&path).map_err(|e| trf!("{e} (¿administrador?)", "{e} (Administrator?)"))?;
        k.set_value("CpuPriorityClass", &6u32).map_err(|e| e.to_string())?; // 6 = Por encima de lo normal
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
                .map(|v| v == 3 || v == 6)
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

/// Nombre del procesador (del registro: instantáneo).
fn cpu_name() -> String {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
        .and_then(|k| k.get_value::<String, _>("ProcessorNameString"))
        .unwrap_or_default()
}

/// Ryzen con caché 3D en dos chiplets: necesitan el plan Equilibrado para aparcar medio procesador al jugar.
fn dual_ccd_x3d(cpu: &str) -> bool {
    let c = cpu.to_ascii_lowercase();
    c.contains("x3d") && (c.contains("ryzen 9") || ["7900", "7945", "7950", "9900", "9950", "9955"].iter().any(|m| c.contains(m)))
}

/// Intel Core Ultra: el planificador de núcleos P+E está ajustado sobre el plan Equilibrado.
fn intel_core_ultra(cpu: &str) -> bool {
    let c = cpu.to_ascii_lowercase();
    c.contains("intel") && c.contains("core") && c.contains("ultra")
}

/// Lo que el Modo Partida cambió y hay que devolver al salir.
#[derive(Default)]
struct Session {
    prev_plan: Option<String>,
    /// (pid, clase de prioridad que tenía el juego)
    prev_priority: Option<(u32, u32)>,
}
static STATE: Mutex<Session> = Mutex::new(Session { prev_plan: None, prev_priority: None });
/// Activar y desactivar no se pisan entre sí (botón, bandeja, modo automático y vigilante del juego).
static OP: Mutex<()> = Mutex::new(());

/// Activa el Modo Partida. Solo hace lo que no puede empeorar el juego:
/// - plan de energía de alto rendimiento en sobremesas (nunca en portátiles ni en Ryzen X3D de dos chiplets);
/// - prioridad «Por encima de lo normal» para el juego elegido (no «Alta»: esa compite con el audio, el ratón y Discord).
///
/// Ya no vacía la RAM en espera ni la caché DNS al activar: lo primero tira la caché de archivos que el juego
/// acaba de cargar (tirones) y lo segundo no cambia el ping ni los FPS. Siguen como botones aparte.
pub fn start(pid: Option<u32>) -> Value {
    let _op = OP.lock().unwrap_or_else(|e| e.into_inner());
    let mut steps: Vec<String> = vec![];
    if ACTIVE.load(Ordering::SeqCst) {
        steps.push(tr!("El Modo Partida ya estaba activo", "Match Mode was already on").into());
        return serde_json::json!({ "active": true, "steps": steps });
    }
    ACTIVE.store(true, Ordering::SeqCst);
    SESSION.fetch_add(1, Ordering::SeqCst);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let cpu = cpu_name();

    if crate::system::is_laptop_cached() {
        steps.push(tr!("Plan de energía sin cambios: en un portátil el de alto rendimiento da más calor que FPS", "Power plan unchanged: on a laptop the high performance one gives more heat than FPS").into());
    } else if dual_ccd_x3d(&cpu) {
        steps.push(tr!("Plan de energía sin cambios: tu Ryzen X3D rinde más con el plan Equilibrado", "Power plan unchanged: your Ryzen X3D performs best on the Balanced plan").into());
    } else if intel_core_ultra(&cpu) {
        steps.push(tr!("Plan de energía sin cambios: tu Intel Core Ultra coordina mejor sus núcleos P y E con el plan Equilibrado", "Power plan unchanged: your Intel Core Ultra schedules P and E cores best on the Balanced plan").into());
    } else if let Some(prev) = active_plan() {
        let target = if plan_exists(OUR_PLAN) { OUR_PLAN } else { HIGH_PLAN };
        if prev.eq_ignore_ascii_case(target) {
            steps.push(tr!("Ya estabas en un plan de alto rendimiento", "You were already on a high performance power plan").into());
        } else {
            // Primero en disco: si el PC se apaga o la app se cierra en plena partida, se restaura al volver a abrirla.
            let _ = std::fs::write(plan_file(), format!("{prev}\n{target}"));
            if ps::exec("powercfg.exe", &["/setactive", target]).is_ok() {
                st.prev_plan = Some(prev);
                steps.push(tr!("Plan de energía de alto rendimiento activado temporalmente", "High performance power plan turned on temporarily").into());
            } else {
                let _ = std::fs::remove_file(plan_file());
                steps.push(tr!("No se pudo cambiar el plan de energía", "Couldn't change the power plan").into());
            }
        }
    }

    if let Some(pid) = pid {
        let before = win::get_priority(pid);
        match before {
            // Ya iba por encima de lo normal (p. ej. «Siempre alta»): no se toca.
            Some(c) if c == win::PRIORITY_HIGH || c == win::PRIORITY_ABOVE || c == win::PRIORITY_REALTIME => {
                steps.push(tr!("El juego ya tenía prioridad de CPU alta", "The game already had a high CPU priority").into());
            }
            _ => match win::set_priority(pid, "above") {
                Ok(_) => {
                    st.prev_priority = Some((pid, before.unwrap_or(win::PRIORITY_NORMAL)));
                    steps.push(tr!("Prioridad de CPU del juego: por encima de lo normal", "Game CPU priority: above normal").into());
                }
                Err(e) => steps.push(trf!("Prioridad del juego: {e}", "Game priority: {e}")),
            },
        }
    } else {
        steps.push(tr!("Sin juego elegido: no se cambió ninguna prioridad", "No game chosen: no priority was changed").into());
    }
    serde_json::json!({ "active": true, "steps": steps })
}

fn plan_file() -> std::path::PathBuf {
    crate::tweaks::data_dir().join("plan-antes-de-partida.txt")
}

fn is_guid(s: &str) -> bool {
    s.len() == 36 && s.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Al abrir la app: si quedó un Modo Partida a medias (apagón, cierre forzado, actualización), devuelve el plan original.
/// Solo si el plan activo sigue siendo el temporal: si el usuario eligió otro después, se respeta.
pub fn restore_leftover_plan() {
    let _op = OP.lock().unwrap_or_else(|e| e.into_inner());
    if ACTIVE.load(Ordering::SeqCst) {
        return;
    }
    if let Ok(text) = std::fs::read_to_string(plan_file()) {
        let mut lines = text.lines().map(str::trim);
        let prev = lines.next().unwrap_or("");
        let temp = lines.next().unwrap_or("");
        let still_temp = match active_plan() {
            Some(now) if is_guid(temp) => now.eq_ignore_ascii_case(temp),
            // Archivo de una versión anterior (sin el plan temporal apuntado): solo si sigue en uno de los nuestros.
            Some(now) => now.eq_ignore_ascii_case(OUR_PLAN) || now.eq_ignore_ascii_case(HIGH_PLAN),
            None => false,
        };
        let restored = if is_guid(prev) && still_temp {
            ps::exec("powercfg.exe", &["/setactive", prev]).is_ok()
        } else {
            true
        };
        if restored {
            let _ = std::fs::remove_file(plan_file());
        }
    }
}

/// Desactiva el Modo Partida y devuelve todo lo que cambió: el plan de energía y la prioridad del juego.
pub fn stop() -> Value {
    let _op = OP.lock().unwrap_or_else(|e| e.into_inner());
    let was_active = ACTIVE.swap(false, Ordering::SeqCst);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut steps: Vec<String> = vec![];
    if let Some((pid, class)) = st.prev_priority.take() {
        if win::process_alive(pid) && win::set_priority_class(pid, class).is_ok() {
            steps.push(tr!("Prioridad del juego devuelta a como estaba", "Game priority back to what it was").into());
        }
    }
    if let Some(prev) = st.prev_plan.take() {
        if ps::exec("powercfg.exe", &["/setactive", &prev]).is_ok() {
            let _ = std::fs::remove_file(plan_file());
            steps.push(tr!("Plan de energía original restaurado", "Original power plan restored").into());
        } else {
            // El archivo se queda: se volverá a intentar al abrir Optimaizer.
            steps.push(tr!("No se pudo restaurar el plan de energía: se reintentará al abrir Optimaizer", "Couldn't restore the power plan: it will be retried when Optimaizer opens").into());
        }
    }
    if steps.is_empty() {
        steps.push(if was_active {
            tr!("No había nada que restaurar", "There was nothing to restore").to_string()
        } else {
            tr!("El Modo Partida no estaba activo", "Match Mode wasn't on").to_string()
        });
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
