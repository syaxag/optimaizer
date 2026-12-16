//! Modo Partida automático: cuando se abre uno de tus juegos se activa el Modo Partida, y al cerrarlo se restaura todo.
//!
//! Apagado de fábrica. Tus juegos son los que marcaste con "Siempre alta" (prioridad permanente) o "GPU dedicada";
//! cada uno se puede excluir. Cada 3 s el vigilante mira solo qué programa tiene la ventana en primer plano
//! (unos microsegundos, sin PowerShell): mientras juegas, el juego está delante.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use crate::{game, win};
#[cfg(test)]
use crate::ps;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Config {
    pub enabled: bool,
    /// Juegos de la lista que no deben activar el Modo Partida (nombre del .exe en minúsculas).
    #[serde(default)]
    pub excluded: Vec<String>,
}

static CONFIG: Mutex<Option<Config>> = Mutex::new(None);
/// La partida activa la empezó el vigilante: al terminar no se abre la ventana.
static AUTO_SESSION: AtomicBool = AtomicBool::new(false);
/// Algo cambió (interruptor, lista de juegos): el vigilante vuelve a leer la lista en su siguiente vuelta.
static DIRTY: AtomicBool = AtomicBool::new(true);
/// Procesos ya atendidos. Si desactivas a mano el Modo Partida con el juego abierto, no vuelve a activarse para ese proceso.
static HANDLED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn file() -> std::path::PathBuf {
    crate::tweaks::data_dir().join("partida-automatica.json")
}

/// El archivo existe pero no se pudo leer (ni su copia): no se toma como «apagado» para borrar la tarea de inicio.
static DAMAGED: AtomicBool = AtomicBool::new(false);

pub fn config() -> Config {
    let mut c = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    c.get_or_insert_with(|| match crate::store::read_json(&file()) {
        Ok(v) => v.unwrap_or_default(),
        Err(_) => {
            DAMAGED.store(true, Ordering::SeqCst);
            Config::default()
        }
    })
    .clone()
}

pub fn config_damaged() -> bool {
    let _ = config();
    DAMAGED.load(Ordering::SeqCst)
}

fn save(c: Config) -> Result<(), String> {
    crate::store::write_json(&file(), &c).map_err(|e| trf!("No se pudo guardar la configuración: {e}", "Couldn't save the settings: {e}"))?;
    DAMAGED.store(false, Ordering::SeqCst);
    *CONFIG.lock().unwrap_or_else(|e| e.into_inner()) = Some(c);
    mark_dirty();
    Ok(())
}

pub fn mark_dirty() {
    DIRTY.store(true, Ordering::SeqCst);
}

pub fn set_enabled(on: bool) -> Result<(), String> {
    let mut c = config();
    c.enabled = on;
    save(c)
}

pub fn set_game(exe: &str, on: bool) -> Result<(), String> {
    let exe = exe.to_lowercase();
    let mut c = config();
    c.excluded.retain(|e| *e != exe);
    if !on {
        c.excluded.push(exe);
    }
    save(c)
}

/// Tus juegos: los de prioridad alta permanente y los forzados a la GPU dedicada (nombre del .exe en minúsculas).
pub fn known_games() -> Vec<String> {
    let owned = game::owned_preferences().unwrap_or_default();
    let mut v: Vec<String> = game::list_persistent()
        .into_iter()
        .filter(|exe| game::priority_is_game(exe))
        .chain(
            game::list_gpu_preferences()
                .into_iter()
                .filter(|p| game::gpu_pref_is_game(p, &owned))
                .map(|p| p.rsplit(['\\', '/']).next().unwrap_or(&p).to_string()),
        )
        .map(|s| s.to_lowercase())
        .filter(|s| s.ends_with(".exe"))
        .collect();
    v.sort();
    v.dedup();
    v
}

pub fn status() -> Value {
    let c = config();
    let games: Vec<Value> = known_games()
        .into_iter()
        .map(|exe| serde_json::json!({ "on": !c.excluded.contains(&exe), "exe": exe }))
        .collect();
    serde_json::json!({ "enabled": c.enabled, "games": games })
}

/// Juegos que hay que vigilar ahora mismo.
pub fn watched() -> Vec<String> {
    let c = config();
    if !c.enabled {
        return vec![];
    }
    known_games().into_iter().filter(|g| !c.excluded.contains(g)).collect()
}

/// ¿El programa en primer plano es un juego vigilado que aún no se atendió? `alive` dice si un PID sigue abierto.
pub fn find_new(fg: Option<(u32, String)>, games: &[String], alive: impl Fn(u32) -> bool) -> Option<(u32, String)> {
    let mut handled = HANDLED.lock().unwrap();
    // Olvida los procesos que ya se cerraron (y así un PID reutilizado por Windows no se ignora).
    handled.retain(|pid| alive(*pid));
    let hit = fg.filter(|(pid, exe)| games.contains(exe) && !handled.contains(pid))?;
    handled.push(hit.0);
    Some(hit)
}

pub fn is_auto_session() -> bool {
    AUTO_SESSION.load(Ordering::SeqCst)
}

pub fn set_auto_session(on: bool) {
    AUTO_SESSION.store(on, Ordering::SeqCst);
}

/// Una vuelta del vigilante: si toca, activa el Modo Partida y devuelve (PID, exe, resultado).
/// `games` se vuelve a calcular solo cuando algo cambió o cada 30 s (leer el registro cuesta más que la instantánea).
pub fn tick(games: &mut Vec<String>, last_refresh: &mut std::time::Instant) -> Option<(u32, String, Value)> {
    if !config().enabled || game::is_active() {
        return None;
    }
    if DIRTY.swap(false, Ordering::SeqCst) || last_refresh.elapsed().as_secs() >= 30 {
        *games = watched();
        *last_refresh = std::time::Instant::now();
    }
    if games.is_empty() {
        return None;
    }
    let (pid, exe) = find_new(win::foreground_process(), games, win::process_alive)?;
    let r = game::start(Some(pid));
    if r["started"] != true {
        return None;
    }
    set_auto_session(true);
    Some((pid, exe, r))
}

/// Tarea programada que abre Optimaizer junto al reloj al iniciar sesión. Hace falta una tarea (y no la clave
/// Run del registro) porque Optimaizer pide administrador y Windows no abre al inicio programas que lo piden.
pub const TASK_PATH: &str = r"\Optimaizer\";
pub const TASK_NAME: &str = "Inicio con Windows";
/// Argumento con el que la tarea abre Optimaizer: sin ventana, solo el icono junto al reloj.
pub const TRAY_ARG: &str = "--bandeja";

/// Crea (o borra) la tarea de inicio. Se lanza 15 s después de iniciar sesión, solo para tu usuario,
/// sin límite de tiempo y también con batería.
pub fn set_autostart(on: bool) -> Result<(), String> {
    let script = if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().replace('\'', "''");
        // Se ve en el Programador de tareas. Sin comillas simples: va dentro de '…' en PowerShell.
        let desc = tr!(
            "Abre Optimaizer junto al reloj para el Modo Partida automático. Se quita al apagarlo en Optimaizer.",
            "Opens Optimaizer next to the clock for automatic Match Mode. It is removed when you turn that off in Optimaizer."
        )
        .replace('\'', "''");
        format!(
            "$u=[Security.Principal.WindowsIdentity]::GetCurrent().Name; \
             $a=New-ScheduledTaskAction -Execute '{exe}' -Argument '{TRAY_ARG}'; \
             $t=New-ScheduledTaskTrigger -AtLogOn -User $u; $t.Delay='PT15S'; \
             $p=New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive -RunLevel {level}; \
             $s=New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew; \
             Register-ScheduledTask -TaskPath '{TASK_PATH}' -TaskName '{TASK_NAME}' -Action $a -Trigger $t -Principal $p -Settings $s \
               -Description '{desc}' -Force | Out-Null",
            level = crate::updates::logon_task_run_level()
        )
    } else {
        format!("Unregister-ScheduledTask -TaskPath '{TASK_PATH}' -TaskName '{TASK_NAME}' -Confirm:$false -ErrorAction SilentlyContinue")
    };
    crate::ps::run(&script).map(|_| ()).map_err(|e| trf!("No se pudo preparar el inicio con Windows: {e}", "Couldn't set Optimaizer to start with Windows: {e}"))
}

/// Ruta del programa que abre la tarea de inicio, si existe.
pub fn autostart_exe() -> Option<String> {
    let s = crate::ps::run(&format!(
        "(Get-ScheduledTask -TaskPath '{TASK_PATH}' -TaskName '{TASK_NAME}' -ErrorAction SilentlyContinue).Actions.Execute"
    ))
    .ok()?;
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// Al abrir Optimaizer con el modo automático encendido: si la tarea falta o apunta a otra ruta
/// (versión portable movida de carpeta), se vuelve a crear.
pub fn sync_autostart() {
    if !config().enabled {
        return;
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    if autostart_exe().map(|t| !t.eq_ignore_ascii_case(&exe)).unwrap_or(true) {
        let _ = set_autostart(true);
    }
}

/// Prueba de punta a punta, solo en la máquina desechable de GitHub (la llama ida_y_vuelta.rs):
/// pone el plan Equilibrado, abre un "juego" de prueba marcado como tuyo, comprueba que el vigilante activa el
/// Modo Partida y que al cerrarlo el plan vuelve a Equilibrado. Al final deja todo como estaba.
#[cfg(test)]
pub(crate) fn punta_a_punta() -> Result<String, String> {
    use std::time::{Duration, Instant};
    const EQUILIBRADO: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
    let marca = crate::tweaks::data_dir().join("plan-antes-de-partida.txt");
    let original = game::active_plan().ok_or("no se pudo leer el plan de energía")?;
    let config_antes = std::fs::read_to_string(file()).ok();
    // El "juego": una copia de PowerShell con nombre propio que abre una ventana.
    let dir = std::env::temp_dir().join("optimaizer-partida-prueba");
    let _ = std::fs::create_dir_all(&dir);
    let exe = dir.join("optimaizer-juego-prueba.exe");
    let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    std::fs::copy(format!(r"{windir}\System32\WindowsPowerShell\v1.0\powershell.exe"), &exe)
        .map_err(|e| format!("no se pudo preparar el juego de prueba: {e}"))?;
    let exe_s = exe.to_string_lossy().to_string();
    let mut hijo: Option<std::process::Child> = None;

    let r = (|| -> Result<String, String> {
        game::set_gpu_preference(&exe_s, true)?; // así entra en "tus juegos"
        ps::exec("powercfg.exe", &["/setactive", EQUILIBRADO])?;
        set_enabled(true)?;
        win::allow_any_foreground();
        let ventana = "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.Form; \
                       $f.Text='Juego de prueba'; $f.TopMost=$true; $f.Add_Shown({ $f.Activate() }); [void]$f.ShowDialog()";
        let h = std::process::Command::new(&exe)
            .args(["-NoProfile", "-Command", ventana])
            .spawn()
            .map_err(|e| format!("no se pudo abrir el juego de prueba: {e}"))?;
        let pid_juego = h.id();
        hijo = Some(h);

        let (mut games, mut last, t0) = (vec![], Instant::now(), Instant::now());
        let (pid, nombre, _) = loop {
            if let Some(x) = tick(&mut games, &mut last) {
                break x;
            }
            if t0.elapsed() > Duration::from_secs(25) {
                return Err(format!("no se activó en 25 s (en primer plano: {:?})", win::foreground_process()));
            }
            std::thread::sleep(Duration::from_millis(500));
        };
        let tardo = t0.elapsed().as_secs_f32();
        if pid != pid_juego {
            return Err(format!("se activó con otro proceso: {nombre} ({pid})"));
        }
        if !game::is_active() || !is_auto_session() {
            return Err("el Modo Partida no quedó activo".into());
        }
        let durante = game::active_plan().unwrap_or_default();
        if durante == EQUILIBRADO {
            return Err("el plan de energía no cambió al activarse".into());
        }
        if !marca.exists() {
            return Err("no guardó en disco el plan original (no se podría restaurar tras un apagón)".into());
        }

        // El jugador cierra el juego; lo que hace main.rs al notarlo: game::stop().
        if let Some(mut h) = hijo.take() {
            let _ = h.kill();
            let _ = h.wait();
        }
        let t1 = Instant::now();
        while win::process_alive(pid) && t1.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(200));
        }
        game::stop();
        set_auto_session(false);
        let despues = game::active_plan().unwrap_or_default();
        if despues != EQUILIBRADO {
            return Err(format!("al cerrar el juego el plan quedó en {despues}, no en Equilibrado"));
        }
        if marca.exists() || game::is_active() {
            return Err("quedaron restos del Modo Partida tras cerrarlo".into());
        }
        // Con el mismo juego todavía en primer plano no se vuelve a activar (ya se cerró, así que tampoco).
        if tick(&mut games, &mut last).is_some() {
            return Err("se volvió a activar sin abrir el juego otra vez".into());
        }
        Ok(format!("se activó a los {tardo:.1} s de abrir {nombre} (plan {durante}) y volvió a Equilibrado al cerrarlo"))
    })();

    // Limpieza, pase lo que pase.
    if let Some(mut h) = hijo {
        let _ = h.kill();
        let _ = h.wait();
    }
    if game::is_active() {
        game::stop();
    }
    set_auto_session(false);
    let _ = game::set_gpu_preference(&exe_s, false);
    match config_antes {
        Some(s) => {
            let _ = std::fs::write(file(), s);
        }
        None => {
            let _ = std::fs::remove_file(file());
        }
    }
    *CONFIG.lock().unwrap() = None;
    mark_dirty();
    let _ = ps::exec("powercfg.exe", &["/setactive", &original]);
    std::thread::sleep(Duration::from_millis(300));
    let _ = std::fs::remove_dir_all(&dir);
    r
}

/// Prueba en la máquina desechable de GitHub: la tarea de inicio se crea bien y se borra del todo.
#[cfg(test)]
pub(crate) fn inicio_con_windows_ida_y_vuelta() -> Result<String, String> {
    let q = |campo: &str| {
        ps::run(&format!(
            "$t=Get-ScheduledTask -TaskPath '{TASK_PATH}' -TaskName '{TASK_NAME}' -ErrorAction SilentlyContinue; if ($t) {{ {campo} }}"
        ))
        .unwrap_or_default()
        .trim()
        .to_string()
    };
    if !q("'existe'").is_empty() {
        return Err("ya había una tarea de inicio antes de la prueba".into());
    }
    set_autostart(true)?;
    let r = (|| {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().to_string();
        let (ruta, arg, nivel, logon, limite, bateria, retraso) = (
            q("$t.Actions.Execute"),
            q("$t.Actions.Arguments"),
            q("[string]$t.Principal.RunLevel"),
            q("[string]$t.Triggers[0].CimClass.CimClassName"),
            q("$t.Settings.ExecutionTimeLimit"),
            q("[string]$t.Settings.DisallowStartIfOnBatteries"),
            q("$t.Triggers[0].Delay"),
        );
        let checks = [
            (ruta.eq_ignore_ascii_case(&exe), format!("abre {ruta}, no {exe}")),
            (arg == TRAY_ARG, format!("argumento {arg:?}")),
            (nivel == crate::updates::logon_task_run_level(), format!("nivel {nivel}, no {}", crate::updates::logon_task_run_level())),
            (logon == "MSFT_TaskLogonTrigger", format!("disparador {logon}, no al iniciar sesión")),
            (limite == "PT0S", format!("límite de tiempo {limite}: Windows la cerraría a los 3 días")),
            (bateria == "False", "no arrancaría con batería".to_string()),
            (retraso == "PT15S", format!("retraso {retraso}")),
        ];
        if let Some((_, m)) = checks.iter().find(|(ok, _)| !ok) {
            return Err(format!("la tarea quedó mal: {m}"));
        }
        if autostart_exe().is_none() {
            return Err("autostart_exe() no la encuentra".into());
        }
        Ok(format!("se crea al nivel de administrador, 15 s tras iniciar sesión, sin límite de tiempo, abriendo {TRAY_ARG}"))
    })();
    set_autostart(false)?;
    if !q("'existe'").is_empty() {
        return Err("la tarea sigue ahí después de apagar el modo automático".into());
    }
    r.map(|m| format!("{m}; y al apagarlo se borra"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las dos pruebas usan la misma lista HANDLED: que no corran a la vez.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Un mismo proceso solo activa el Modo Partida una vez, y se olvida cuando se cierra.
    #[test]
    fn find_new_handles_each_process_once() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        HANDLED.lock().unwrap().clear();
        let games = vec!["juego.exe".to_string()];
        let juego = || Some((4242, "juego.exe".to_string()));
        let open = |_| true;
        assert_eq!(find_new(Some((10, "explorer.exe".into())), &games, open), None, "otro programa no cuenta");
        assert_eq!(find_new(juego(), &games, open), Some((4242, "juego.exe".into())));
        assert_eq!(find_new(juego(), &games, open), None, "no debe volver a activarse con el mismo proceso");
        assert_eq!(find_new(None, &games, |_| false), None);
        assert!(HANDLED.lock().unwrap().is_empty(), "el proceso cerrado se olvida");
        assert_eq!(find_new(juego(), &games, open), Some((4242, "juego.exe".into())), "si se vuelve a abrir, cuenta como nuevo");
        HANDLED.lock().unwrap().clear();
    }

    /// Una vuelta del vigilante debe quedar muy por debajo del 0,1% de CPU. Solo lee; no cambia nada.
    #[test]
    fn watcher_costs_well_under_a_tenth_of_a_percent() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let fg = win::foreground_process();
        println!("primer plano ahora: {fg:?}");
        // Caso real: un juego ya atendido y abierto (aquí, este mismo proceso).
        HANDLED.lock().unwrap().clear();
        HANDLED.lock().unwrap().push(std::process::id());
        let n = 200;
        let t = std::time::Instant::now();
        for _ in 0..n {
            let fg = win::foreground_process();
            std::hint::black_box(find_new(fg, &["no-existe-optimaizer.exe".to_string()], win::process_alive));
        }
        let per_tick_ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let cpu_pct = per_tick_ms / 3000.0 * 100.0; // una vuelta cada 3 s
        println!("vigilante: {per_tick_ms:.4} ms por vuelta = {cpu_pct:.5}% de un núcleo");
        assert!(cpu_pct < 0.01, "{cpu_pct:.5}%");
        HANDLED.lock().unwrap().clear();
    }
}
