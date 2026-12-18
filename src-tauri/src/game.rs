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

/// Ejecutables que comparten muchos programas: una prioridad fija por nombre los afectaría a todos.
const GENERIC_EXES: &[&str] = &["java", "javaw", "python", "pythonw", "node", "electron", "game", "launcher", "start", "app", "main", "run"];

/// Carpetas típicas de bibliotecas de juegos (en minúsculas).
const GAME_LIBRARY_DIRS: &[&str] = &[
    "\\steamapps\\common\\", "\\epic games\\", "\\xboxgames\\", "\\riot games\\", "\\gog games\\",
    "\\gog galaxy\\games\\", "\\ea games\\", "\\ubisoft game launcher\\games\\",
    "\\blizzard\\", "\\rockstar games\\", "\\games\\",
];

/// ¿Es un juego para el Modo Partida automático? Una preferencia de GPU que puso Optimaizer, o una que apunta a
/// una biblioteca de juegos. Así no se activa con Chrome u OBS si les pusiste la gráfica dedicada en Windows.
pub fn gpu_pref_is_game(path: &str, owned: &[String]) -> bool {
    let low = path.to_ascii_lowercase();
    let stem = low.rsplit(['\\', '/']).next().unwrap_or(&low).trim_end_matches(".exe").to_string();
    if NON_GAME_PROCS.contains(&stem.as_str()) || GENERIC_EXES.contains(&stem.as_str()) {
        return false;
    }
    owned.iter().any(|o| o == &format!("gpu|{low}")) || GAME_LIBRARY_DIRS.iter().any(|d| low.contains(d))
}

/// ¿Puede la prioridad fija de este .exe contar como juego para el modo automático?
pub fn priority_is_game(exe: &str) -> bool {
    let low = exe.to_ascii_lowercase();
    let stem = low.trim_end_matches(".exe");
    !NON_GAME_PROCS.contains(&stem) && !GENERIC_EXES.contains(&stem)
}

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

#[derive(serde::Serialize, serde::Deserialize)]
struct GameOriginal {
    previous: Option<(u32, Vec<u8>)>,
    applied: (u32, Vec<u8>),
}
static PREF_LOCK: Mutex<()> = Mutex::new(());

fn game_value(root: &RegKey, path: &str, name: &str) -> Result<Option<(u32, Vec<u8>)>, String> {
    let key = match root.open_subkey(path) {
        Ok(k) => k,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    match key.get_raw_value(name) {
        Ok(v) => Ok(Some((v.vtype as u32, v.bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Clave con la que versiones anteriores guardaban la prioridad de TODOS los juegos (un solo hueco compartido).
const LEGACY_PRIORITY_ID: &str = "priority|cpupriorityclass";

/// `owner` identifica a qué juego pertenece el valor: la ruta del .exe (GPU) o su nombre (prioridad, IFEO).
fn set_game_value(root: &RegKey, path: &str, name: &str, value: (u32, Vec<u8>), enabled: bool, tag: &str, owner: &str) -> Result<(), String> {
    let _guard = PREF_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file = crate::tweaks::data_dir().join("game-originals.json");
    let mut originals: std::collections::BTreeMap<String, GameOriginal> = crate::store::read_json(&file)?.unwrap_or_default();
    let id = format!("{tag}|{}", owner.to_ascii_lowercase());
    let current = game_value(root, path, name)?;
    if enabled {
        let mut inserted = false;
        if let Some(original) = originals.get(&id) {
            if current.as_ref() != Some(&original.applied) {
                return Err(tr!("La preferencia ha cambiado fuera de Optimaizer. Revisa el valor antes de continuar.", "The preference changed outside Optimaizer. Review it before continuing.").into());
            }
        } else {
            originals.insert(id.clone(), GameOriginal { previous: current, applied: value.clone() });
            save_game_originals(&file, &originals)?;
            inserted = true;
        }
        let written = root
            .create_subkey(path)
            .map_err(|e| e.to_string())
            .and_then(|(key, _)| key.set_raw_value(name, &raw_game_value(value)?).map_err(|e| e.to_string()));
        if let Err(e) = written {
            // Windows no dejó escribir (sin permisos, antivirus): el original apuntado no debe bloquear el siguiente intento.
            if inserted {
                originals.remove(&id);
                let _ = save_game_originals(&file, &originals);
            }
            return Err(e);
        }
    } else {
        // Versiones anteriores guardaban la prioridad en un hueco compartido. Solo se usa ese original si no hay duda
        // de a qué juego pertenece: es el único con prioridad fija y tiene justo el valor que puso Optimaizer.
        let id = if !originals.contains_key(&id)
            && tag == "priority"
            && originals.get(LEGACY_PRIORITY_ID).is_some_and(|o| current.as_ref() == Some(&o.applied))
            && list_persistent().len() == 1
        {
            LEGACY_PRIORITY_ID.to_string()
        } else {
            id
        };
        let original = originals.get(&id).ok_or_else(|| tr!("Configuración previa sin original guardado. Se conserva.", "Existing configuration has no saved original. It was preserved.").to_string())?;
        if current.as_ref() != Some(&original.applied) && current != original.previous {
            return Err(tr!("La preferencia ha cambiado fuera de Optimaizer. Se conserva.", "The preference changed outside Optimaizer. It was preserved.").into());
        }
        if current != original.previous {
            let key = root.open_subkey_with_flags(path, KEY_SET_VALUE).map_err(|e| e.to_string())?;
            if let Some(v) = &original.previous {
                key.set_raw_value(name, &raw_game_value(v.clone())?).map_err(|e| e.to_string())?;
            } else {
                key.delete_value(name).map_err(|e| e.to_string())?;
            }
        }
        if game_value(root, path, name)? != original.previous { return Err("Game preference restore verification failed".into()); }
        originals.remove(&id);
        save_game_originals(&file, &originals)?;
    }
    Ok(())
}

pub fn owned_preferences() -> Result<Vec<String>, String> {
    let _guard = PREF_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file = crate::tweaks::data_dir().join("game-originals.json");
    let originals: std::collections::BTreeMap<String, GameOriginal> = crate::store::read_json(&file)?.unwrap_or_default();
    Ok(originals.into_keys().collect())
}

fn raw_game_value(value: (u32, Vec<u8>)) -> Result<winreg::RegValue, String> {
    let vtype = match value.0 {
        1 => REG_SZ, 2 => REG_EXPAND_SZ, 3 => REG_BINARY, 4 => REG_DWORD,
        7 => REG_MULTI_SZ, 11 => REG_QWORD, _ => return Err("Unsupported registry type".into()),
    };
    Ok(winreg::RegValue { vtype, bytes: value.1 })
}

fn save_game_originals(file: &std::path::Path, originals: &std::collections::BTreeMap<String, GameOriginal>) -> Result<(), String> {
    crate::store::write_json(file, originals)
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
    // Nombres genéricos: la prioridad fija se aplicaría a cualquier programa que se llame igual (Java, Python…).
    if enabled && (NON_GAME_PROCS.contains(&stem) || GENERIC_EXES.contains(&stem)) {
        return Err(tr!("Ese programa no es un juego: no conviene subirle la prioridad fija", "That app isn't a game: setting a permanent high priority isn't recommended").into());
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = format!("{IFEO}\\{exe}\\PerfOptions");
    set_game_value(&hklm, &path, "CpuPriorityClass", (REG_DWORD as u32, 6u32.to_le_bytes().to_vec()), enabled, "priority", &exe)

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
    restore_leftover_plan();
    let _op = OP.lock().unwrap_or_else(|e| e.into_inner());
    let mut steps: Vec<String> = vec![];
    if ACTIVE.load(Ordering::SeqCst) {
        steps.push(tr!("El Modo Partida ya estaba activo", "Match Mode was already on").into());
        return serde_json::json!({ "active": true, "steps": steps });
    }
    if plan_file().exists() {
        steps.push(tr!("Hay un plan pendiente de recuperar. No se iniciaron nuevos cambios.", "A power plan still needs recovery. No new changes were started.").into());
        return serde_json::json!({ "active": false, "steps": steps });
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
            if let Err(e) = crate::store::write_bytes(&plan_file(), format!("{prev}\n{target}").as_bytes()) {
                steps.push(format!("Recovery file: {e}"));
                ACTIVE.store(false, Ordering::SeqCst);
                return serde_json::json!({ "active": false, "steps": steps });
            }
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
    // `started`: esta llamada activó el Modo Partida (no lo estaba ya ni se rechazó).
    serde_json::json!({ "active": true, "started": true, "steps": steps })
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
        // Archivo dañado (apagón a mitad de escritura) o plan original borrado desde entonces: no hay a qué volver.
        // Se descarta para que el Modo Partida no quede bloqueado para siempre.
        if !is_guid(prev) || (active_plan().is_some() && !plan_exists(&prev.to_ascii_lowercase())) {
            let _ = std::fs::remove_file(plan_file());
            return;
        }
        let still_temp = match active_plan() {
            Some(now) if is_guid(temp) => now.eq_ignore_ascii_case(temp),
            // Archivo de una versión anterior (sin el plan temporal apuntado): solo si sigue en uno de los nuestros.
            Some(now) => now.eq_ignore_ascii_case(OUR_PLAN) || now.eq_ignore_ascii_case(HIGH_PLAN),
            None => return,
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
        let Some(current) = active_plan() else {
            st.prev_plan = Some(prev);
            steps.push(tr!("No se pudo leer el plan activo. Recuperacion pendiente.", "Could not read the active plan. Recovery pending.").into());
            return serde_json::json!({ "active": false, "steps": steps });
        };
        if !current.eq_ignore_ascii_case(OUR_PLAN) && !current.eq_ignore_ascii_case(HIGH_PLAN) {
            let _ = std::fs::remove_file(plan_file());
            steps.push(tr!("Se conserva el plan elegido manualmente.", "The manually selected plan was preserved.").into());
        } else if ps::exec("powercfg.exe", &["/setactive", &prev]).is_ok() {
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
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\DirectX\UserGpuPreferences";
    let current = game_value(&root, path, exe_path)?;
    let text = current.as_ref().map(|(_, bytes)| {
        String::from_utf16_lossy(&bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())
    }).unwrap_or_default();
    let mut parts: Vec<&str> = text.trim_end_matches('\0').split(';').filter(|p| !p.is_empty() && !p.starts_with("GpuPreference=")).collect();
    parts.insert(0, "GpuPreference=2");
    let bytes = format!("{};", parts.join(";")).encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect();
    set_game_value(&root, path, exe_path, (REG_SZ as u32, bytes), high, "gpu", exe_path)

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

// ───────────────────────── Biblioteca de juegos instalados ─────────────────────────

#[derive(serde::Serialize, Clone, Debug)]
pub struct InstalledGame {
    pub name: String,
    pub source: &'static str,
    pub exe: String,
    pub path: String,
    pub priority: bool,
    pub gpu: bool,
}

/// Partes de nombre que solo llevan las herramientas (se buscan en cualquier posición).
const HELPER_EXES: &[&str] = &[
    "unitycrashhandler", "crashhandler", "crashreport", "crashpad", "crashsender", "crashuploader",
    "easyanticheat", "beservice", "beclient", "dxsetup", "vcredist", "vc_redist", "dotnetfx", "ue4prereq",
    "ueprereq", "cefprocess", "steamerror", "epicwebhelper", "riotclient", "gamelaunchhelper", "crs-handler",
    "bugreport", "anticheat", "unittest", "crystaldiskinfo", "resourcecompiler", "steamredownloadfixer",
    "apputil", "webview2",
];
/// Palabras que también aparecen en nombres de juegos (Crash Bandicoot, Crashlands): solo cuentan como palabra
/// suelta, al principio seguida de algo que no es letra (unins000, setup_x64) o al final (gamesetup, gameupdater).
const HELPER_WORDS: &[&str] = &["unins", "crash", "setup", "updater", "installer", "diagnostics", "dotnet"];

fn is_helper_exe(file_lower: &str) -> bool {
    let stem = file_lower.strip_suffix(".exe").unwrap_or(file_lower);
    let word = |w: &str| {
        stem == w
            || stem.ends_with(w)
            || stem.strip_prefix(w).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphabetic()))
            || stem.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t == w)
    };
    HELPER_EXES.iter().any(|h| stem.contains(h))
        || HELPER_WORDS.iter().any(|w| word(w))
        || NON_GAME_PROCS.contains(&stem)
}

fn collect_exes(dir: &std::path::Path, depth: u8, out: &mut Vec<(std::path::PathBuf, u64)>) {
    if depth > 3 || out.len() >= 60 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let p = entry.path();
        if ft.is_dir() {
            let dn = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if matches!(
                dn.as_str(),
                "redist"
                    | "_commonredist"
                    | "directx"
                    | "vcredist"
                    | "installers"
                    | "support"
                    | "replays"
                    | "screenshots"
                    | "recordings"
                    | "captures"
                    | "logs"
                    | "cache"
                    | "tools"
                    | "tests"
                    | "test"
                    | "thirdparty"
                    | "third_party"
            ) {
                continue;
            }
            collect_exes(&p, depth + 1, out);
        } else if ft.is_file() {
            let fname = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if fname.ends_with(".exe") && !is_helper_exe(&fname) {
                let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if len >= 200 * 1024 {
                    out.push((p, len));
                }
            }
        }
    }
}

/// Elige el ejecutable del juego: primero la ruta declarada, después Unreal y los binarios válidos de la raíz.
fn best_game_exe(root: &std::path::Path, hint: Option<&str>) -> Option<std::path::PathBuf> {
    let mut exes = Vec::new();
    collect_exes(root, 0, &mut exes);
    if let Some(h) = hint {
        let joined = root.join(h);
        if joined.is_file() {
            let fname = joined.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if !is_helper_exe(&fname) && !fname.contains("launcher") {
                return Some(joined);
            }
        }
    }
    if let Some(shipping) = exes.iter().find(|(p, _)| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase().ends_with("-win64-shipping.exe"))
            .unwrap_or(false)
    }) {
        return Some(shipping.0.clone());
    }
    let root_exes: Vec<_> = exes
        .iter()
        .filter(|(p, _)| {
            p.parent() == Some(root)
                && !p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase().contains("launcher"))
                    .unwrap_or(false)
        })
        .collect();
    if let Some((p, _)) = root_exes.into_iter().max_by_key(|(_, len)| *len) {
        return Some(p.clone());
    }
    exes.into_iter()
        .max_by_key(|(p, len)| {
            let fname = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            let depth = p.strip_prefix(root).map(|rel| rel.components().count()).unwrap_or(1).max(1) as u64;
            // Prefiere rutas más cercanas a la raíz y penaliza launchers si no hay binario raíz.
            let path_score = len / depth;
            if fname.contains("launcher") { path_score / 4 } else { path_score }
        })
        .map(|(p, _)| p)
}

fn vdf_val(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        if parts.len() >= 4 && parts[1].eq_ignore_ascii_case(key) {
            return Some(parts[3].replace(r"\\", r"\"));
        }
    }
    None
}

fn scan_steam(out: &mut Vec<(String, &'static str, std::path::PathBuf)>) {
    let steam_root = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam")
        .and_then(|k| k.get_value::<String, _>("SteamPath"))
        .or_else(|_| {
            RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam")
                .and_then(|k| k.get_value::<String, _>("InstallPath"))
        });
    let Ok(root_str) = steam_root else { return };
    let root = std::path::PathBuf::from(root_str.replace('/', r"\"));
    let mut libs = vec![root.clone()];
    if let Ok(vdf) = std::fs::read_to_string(root.join(r"steamapps\libraryfolders.vdf")) {
        for line in vdf.lines() {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 && parts[1].eq_ignore_ascii_case("path") {
                let p = std::path::PathBuf::from(parts[3].replace(r"\\", r"\"));
                if !libs.contains(&p) {
                    libs.push(p);
                }
            }
        }
    }
    for lib in libs {
        let apps = lib.join("steamapps");
        let Ok(rd) = std::fs::read_dir(&apps) else { continue };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().to_string();
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let Ok(acf) = std::fs::read_to_string(e.path()) else { continue };
            let appid = vdf_val(&acf, "appid").unwrap_or_default();
            let Some(name) = vdf_val(&acf, "name") else { continue };
            let Some(dir_name) = vdf_val(&acf, "installdir") else { continue };
            let low = name.to_ascii_lowercase();
            if appid == "228980"
                || low.contains("steamworks common")
                || low.starts_with("proton ")
                || low.starts_with("steam linux runtime")
            {
                continue;
            }
            let game_dir = apps.join("common").join(dir_name);
            if let Some(exe) = best_game_exe(&game_dir, None) {
                out.push((name, "Steam", exe));
            }
        }
    }
}

fn scan_epic(out: &mut Vec<(String, &'static str, std::path::PathBuf)>) {
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let manifests = std::path::Path::new(&pd).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(rd) = std::fs::read_dir(manifests) else { return };
    for e in rd.flatten() {
        if !e.file_name().to_string_lossy().ends_with(".item") {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(e.path()) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&txt) else { continue };
        let name = v["DisplayName"].as_str().unwrap_or("").trim();
        let loc = v["InstallLocation"].as_str().unwrap_or("").trim();
        let launch = v["LaunchExecutable"].as_str().unwrap_or("").trim();
        if name.is_empty() || loc.is_empty() {
            continue;
        }
        let dir = std::path::Path::new(loc);
        if let Some(exe) = best_game_exe(dir, (!launch.is_empty()).then_some(launch)) {
            out.push((name.to_string(), "Epic Games", exe));
        }
    }
}

fn scan_riot(out: &mut Vec<(String, &'static str, std::path::PathBuf)>) {
    let mut dirs: Vec<(String, std::path::PathBuf)> = vec![
        ("VALORANT".into(), std::path::PathBuf::from(r"C:\Riot Games\VALORANT\live")),
        ("League of Legends".into(), std::path::PathBuf::from(r"C:\Riot Games\League of Legends")),
        ("2XKO".into(), std::path::PathBuf::from(r"C:\Riot Games\2XKO\live")),
    ];
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    if let Ok(rd) = std::fs::read_dir(std::path::Path::new(&pd).join(r"Riot Games\Metadata")) {
        for e in rd.flatten() {
            let sub_name = e.file_name().to_string_lossy().to_string();
            if sub_name.to_ascii_lowercase().contains("riot_client") {
                continue;
            }
            let Ok(files) = std::fs::read_dir(e.path()) else { continue };
            for f in files.flatten() {
                if !f.file_name().to_string_lossy().ends_with(".product_settings.yaml") {
                    continue;
                }
                let Ok(yaml) = std::fs::read_to_string(f.path()) else { continue };
                for line in yaml.lines() {
                    if let Some(rest) = line.trim().strip_prefix("product_install_full_path:") {
                        let p = std::path::PathBuf::from(rest.trim().trim_matches('"').trim_matches('\''));
                        let title = if sub_name.to_ascii_lowercase().contains("valorant") {
                            "VALORANT".into()
                        } else if sub_name.to_ascii_lowercase().contains("league") {
                            "League of Legends".into()
                        } else {
                            sub_name.split('.').next().unwrap_or(&sub_name).to_uppercase()
                        };
                        if !dirs.iter().any(|(_, d)| d == &p) {
                            dirs.push((title, p));
                        }
                    }
                }
            }
        }
    }
    for (name, dir) in dirs {
        if !dir.is_dir() {
            continue;
        }
        // En League of Legends el cliente de partida es Game\League of Legends.exe (no LeagueClient.exe).
        let lol_game = dir.join(r"Game\League of Legends.exe");
        let exe = if lol_game.is_file() { Some(lol_game) } else { best_game_exe(&dir, None) };
        if let Some(exe) = exe {
            out.push((name, "Riot Games", exe));
        }
    }
}

fn scan_xbox_and_bnet(out: &mut Vec<(String, &'static str, std::path::PathBuf)>) {
    for drive in ["C", "D", "E", "F"] {
        let root = std::path::PathBuf::from(format!(r"{drive}:\XboxGames"));
        let Ok(rd) = std::fs::read_dir(root) else { continue };
        for e in rd.flatten() {
            if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let content = e.path().join("Content");
            let search = if content.is_dir() { content } else { e.path() };
            if let Some(exe) = best_game_exe(&search, None) {
                out.push((name, "Xbox", exe));
            }
        }
    }
    if let Ok(uninst) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall")
    {
        for sub in uninst.enum_keys().flatten() {
            let Ok(k) = uninst.open_subkey(&sub) else { continue };
            let pub_name = k.get_value::<String, _>("Publisher").unwrap_or_default();
            if !pub_name.to_ascii_lowercase().contains("blizzard") {
                continue;
            }
            let disp = k.get_value::<String, _>("DisplayName").unwrap_or_default();
            let loc = k.get_value::<String, _>("InstallLocation").unwrap_or_default();
            if disp.is_empty() || disp.to_ascii_lowercase().contains("battle.net") || loc.is_empty() {
                continue;
            }
            if let Some(exe) = best_game_exe(std::path::Path::new(&loc), None) {
                out.push((disp, "Battle.net", exe));
            }
        }
    }
}

/// Detecta juegos instalados en Steam, Epic Games, Riot Games, Xbox y Battle.net (solo lectura, < 50 ms).
pub fn list_installed() -> Vec<InstalledGame> {
    let mut raw = Vec::new();
    scan_steam(&mut raw);
    scan_epic(&mut raw);
    scan_riot(&mut raw);
    scan_xbox_and_bnet(&mut raw);

    let persist: Vec<String> = list_persistent().into_iter().map(|s| s.to_ascii_lowercase()).collect();
    let gpus: Vec<String> = list_gpu_preferences().into_iter().map(|s| s.to_ascii_lowercase()).collect();

    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    for (name, source, path_buf) in raw {
        let Some(exe_os) = path_buf.file_name() else { continue };
        let exe = exe_os.to_string_lossy().to_string();
        let exe_low = exe.to_ascii_lowercase();
        let path = path_buf.to_string_lossy().to_string();
        let path_low = path.to_ascii_lowercase();
        if !seen.insert(path_low.clone()) {
            continue;
        }
        list.push(InstalledGame {
            name,
            source,
            priority: persist.contains(&exe_low),
            gpu: gpus.contains(&path_low),
            exe,
            path,
        });
    }
    list.sort_by_key(|a| a.name.to_ascii_lowercase());
    list
}


#[cfg(test)]
mod preference_tests {
    use super::*;

    #[test]
    fn restore_preserves_other_values_and_original_types() {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let path = r"Software\OptimaizerPreferenceTest";
        let (key, _) = root.create_subkey(path).unwrap();
        key.set_value("Previous", &42u32).unwrap();
        key.set_value("Unrelated", &"keep").unwrap();
        let desired = (REG_DWORD as u32, 6u32.to_le_bytes().to_vec());
        set_game_value(&root, path, "Previous", desired.clone(), true, "test", "Previous").unwrap();
        set_game_value(&root, path, "Previous", desired.clone(), false, "test", "Previous").unwrap();
        assert_eq!(key.get_value::<u32,_>("Previous").unwrap(), 42);
        assert_eq!(key.get_value::<String,_>("Unrelated").unwrap(), "keep");
        assert!(set_game_value(&root, path, "Unrelated", desired.clone(), false, "test", "Unrelated").is_err());
        set_game_value(&root, path, "Absent", desired.clone(), true, "test", "Absent").unwrap();
        key.set_value("Absent", &77u32).unwrap();
        assert!(set_game_value(&root, path, "Absent", desired.clone(), false, "test", "Absent").is_err());
        assert_eq!(key.get_value::<u32,_>("Absent").unwrap(), 77);
        key.set_value("Absent", &6u32).unwrap();
        set_game_value(&root, path, "Absent", desired.clone(), false, "test", "Absent").unwrap();
        assert!(key.get_raw_value("Absent").is_err());

        // Dos juegos con el mismo nombre de valor (como CpuPriorityClass en IFEO): cada uno guarda su original.
        let a = format!(r"{path}\a.exe");
        let b = format!(r"{path}\b.exe");
        root.create_subkey(&b).unwrap().0.set_value("Prio", &3u32).unwrap();
        set_game_value(&root, &a, "Prio", desired.clone(), true, "test", "a.exe").unwrap();
        set_game_value(&root, &b, "Prio", desired.clone(), true, "test", "b.exe").unwrap();
        set_game_value(&root, &a, "Prio", desired.clone(), false, "test", "a.exe").unwrap();
        set_game_value(&root, &b, "Prio", desired, false, "test", "b.exe").unwrap();
        assert!(root.open_subkey(&a).unwrap().get_raw_value("Prio").is_err());
        assert_eq!(root.open_subkey(&b).unwrap().get_value::<u32,_>("Prio").unwrap(), 3);
        root.delete_subkey_all(path).unwrap();
    }
}

#[cfg(test)]
mod installed_game_detection_tests {
    use super::*;

    struct TempDir(std::path::PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fake_exe(root: &std::path::Path, relative: &str, size: u64) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = std::fs::File::create(path).unwrap();
        file.set_len(size).unwrap();
    }

    #[test]
    fn ignores_auxiliary_executables_and_prefers_game_binaries() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = TempDir(std::env::temp_dir().join(format!(
            "optimaizer-game-detection-{}-{nonce}",
            std::process::id()
        )));

        let apex = root.0.join("Apex Legends");
        fake_exe(&apex, "EAAntiCheat.Installer.exe", 315 * 1024 * 1024);
        fake_exe(&apex, "EAAntiCheat.GameServiceLauncher.exe", 19 * 1024 * 1024);
        fake_exe(&apex, "r5apex_dx12.exe", 65 * 1024 * 1024);
        assert_eq!(best_game_exe(&apex, None).unwrap().file_name().unwrap(), "r5apex_dx12.exe");

        let geometry_dash = root.0.join("Geometry Dash");
        fake_exe(&geometry_dash, "GeometryDash.exe", 13 * 1024 * 1024);
        fake_exe(&geometry_dash, "replays/CrystalDiskInfo9_9_5Aoi.exe", 62 * 1024 * 1024);
        fake_exe(&geometry_dash, "replays/GeminiSetup.exe", 12 * 1024 * 1024);
        assert_eq!(best_game_exe(&geometry_dash, None).unwrap().file_name().unwrap(), "GeometryDash.exe");

        let wallpaper_engine = root.0.join("wallpaper_engine");
        fake_exe(&wallpaper_engine, "wallpaper64.exe", 6 * 1024 * 1024);
        fake_exe(&wallpaper_engine, "distribution/bin/unittestsceneeditor32.exe", 50 * 1024 * 1024);
        assert_eq!(best_game_exe(&wallpaper_engine, None).unwrap().file_name().unwrap(), "wallpaper64.exe");

        let epic = root.0.join("Epic");
        fake_exe(&epic, "Binaries/Win64/Engine-Win64-Shipping.exe", 10 * 1024 * 1024);
        fake_exe(&epic, "Game.exe", 2 * 1024 * 1024);
        assert_eq!(best_game_exe(&epic, Some("Game.exe")).unwrap().file_name().unwrap(), "Game.exe");
    }

    #[test]
    fn game_names_with_tool_words_are_kept() {
        for game in ["crashbandicootnsanetrilogy.exe", "crashlands.exe", "crashteamrumble.exe"] {
            assert!(!is_helper_exe(game), "{game}");
        }
        for tool in ["unins000.exe", "crashreportclient.exe", "unitycrashhandler64.exe", "setup.exe", "setup_x64.exe",
            "geminisetup.exe", "gameupdater.exe", "epicinstaller.exe", "dotnet.exe", "crash.exe", "ue4-crash-reporter.exe"] {
            assert!(is_helper_exe(tool), "{tool}");
        }
    }
}

#[cfg(test)]
#[path = "recovery_tests.rs"]
pub(crate) mod recovery_tests;
