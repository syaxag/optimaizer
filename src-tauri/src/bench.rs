//! Prueba de rendimiento "antes y después": mide lo que los ajustes de Optimaizer pueden cambiar
//! (cortes del procesador, carga en segundo plano, procesos, arranque) y una base de CPU y memoria.
//! Los resultados se guardan en `%LOCALAPPDATA%\Optimaizer\bench.json`. Solo se envían al equipo
//! de Optimaizer si el usuario lo permitió, y nunca incluyen su nombre, su usuario ni sus archivos.

use std::hint::black_box;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ps, startup, tweaks, win};

/// Dirección del servicio que recibe los resultados y los publica en el Discord del equipo.
pub const ENDPOINT: &str = "https://optimaizer-bench.vercel.app/api/bench";
const FALLO_ENDPOINT: &str = "https://optimaizer-bench.vercel.app/api/fallo";
/// Clave pública de la app: no es secreta, solo filtra peticiones que no vienen de Optimaizer.
const APP_KEY: &str = "optimaizer-bench-v1";

static BUSY: Mutex<()> = Mutex::new(());
pub fn is_busy() -> bool { BUSY.try_lock().is_err() }


#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Medicion {
    pub at: u64,
    pub version: String,
    /// Tweaks de Optimaizer aplicados al medir.
    pub applied: usize,
    /// CPU: millones de operaciones por segundo (un núcleo / todos).
    pub cpu_single: f64,
    pub cpu_multi: f64,
    /// Memoria: copia en GB/s y latencia en ns.
    pub mem_bw: f64,
    pub mem_lat: f64,
    /// Cortes del procesador (lo que se nota como tirones): p99 por milisegundo, máximo y cortes/s > 100 µs.
    pub stall_p99: f64,
    pub stall_max: f64,
    pub stalls_s: f64,
    /// Uso de CPU con el PC en reposo (%), RAM usada (GB), procesos, servicios y apps de inicio.
    pub idle_cpu: f64,
    pub ram_used: f64,
    pub processes: u32,
    pub services: u32,
    pub startup: u32,
    /// Duración del último arranque de Windows (s), si Windows la registró.
    pub boot_s: Option<f64>,
    pub power_plan: String,
    /// Prueba de render (WebGL en segundo plano, sin límite de Hz): FPS medios y del 1% más lento.
    pub fps_avg: Option<f64>,
    pub fps_low: Option<f64>,
    /// Versión de la prueba de FPS (1 = la primera, sin este campo). Solo se comparan FPS de la misma versión.
    #[serde(default)]
    pub fps_ver: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Store {
    pub install_id: String,
    /// None = aún no ha elegido; Some(true) = comparte resultados anónimos (hardware y mediciones).
    pub consent: Option<bool>,
    /// Permiso ampliado (desde 0.4): también qué ajustes aplicó y los fallos de los ajustes.
    /// None = no se le ha preguntado (quien aceptó el texto viejo sigue enviando solo lo de antes).
    #[serde(default)]
    pub extended: Option<bool>,
    pub before: Option<Medicion>,
    pub after: Option<Medicion>,
    /// Falta medir el "después" tras aplicar un perfil.
    pub pending_after: bool,
    /// Si el perfil pidió reinicio, momento (unix) desde el que hay que haber reiniciado.
    pub pending_since: Option<u64>,
    pub profile: Option<String>,
    /// Hay una tarea de Windows que abrirá Optimaizer al iniciar sesión para medir el después.
    #[serde(default)]
    pub task: bool,
}

fn file() -> PathBuf {
    tweaks::data_dir().join("bench.json")
}

/// Lee las mediciones para cambiarlas. Si el archivo existe pero no se puede leer (ni su copia), da error en vez
/// de devolver uno vacío: así nadie guarda encima y se pierden el antes, el después y el identificador.
fn load_for_update() -> Result<Store, String> {
    let mut s: Store = crate::store::read_json(&file())
        .map_err(|e| trf!("No se pudieron leer las mediciones: {e}", "Couldn't read the measurements: {e}"))?
        .unwrap_or_default();
    if s.install_id.is_empty() {
        s.install_id = random_id();
        save(&s)?;
    }
    Ok(s)
}

/// Para mostrar: si no se puede leer, se ve vacío (pero no se guarda nada encima).
pub fn load() -> Store {
    load_for_update().unwrap_or_default()
}

fn save(s: &Store) -> Result<(), String> {
    // Temporal + volcado + renombrado, y la versión anterior en bench.json.bak.
    crate::store::write_json(&file(), s).map_err(|e| trf!("No se pudo guardar el resultado: {e}", "Couldn't save the result: {e}"))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Identificador aleatorio de la instalación (solo sirve para emparejar el antes con el después).
fn random_id() -> String {
    let mut x = now() ^ (std::process::id() as u64).rotate_left(32) ^ (Instant::now().elapsed().as_nanos() as u64);
    let addr = &x as *const u64 as u64;
    x ^= addr.rotate_left(17);
    let mut out = String::new();
    for _ in 0..12 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push(b"abcdefghjkmnpqrstuvwxyz23456789"[(x % 31) as usize] as char);
    }
    out
}

/// Segundos desde que arrancó Windows.
fn uptime_s() -> u64 {
    extern "system" {
        fn GetTickCount64() -> u64;
    }
    unsafe { GetTickCount64() / 1000 }
}

// ───────────────────────── mediciones ─────────────────────────

fn work(iters: u64, seed: u64) -> u64 {
    let mut x = seed | 1;
    let mut acc = 0u64;
    let mut f = 1.0f64;
    for i in 0..iters {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        acc = acc.wrapping_add(x.rotate_left((i & 63) as u32));
        f = f * 1.000_000_1 + (x & 0xff) as f64 * 1e-9;
    }
    acc ^ f.to_bits()
}

/// Millones de iteraciones por segundo durante `dur` (con un breve calentamiento).
fn cpu_rate(dur: Duration, seed: u64) -> f64 {
    const CHUNK: u64 = 2_000_000;
    black_box(work(CHUNK, seed));
    let t0 = Instant::now();
    let mut n = 0u64;
    while t0.elapsed() < dur {
        black_box(work(black_box(CHUNK), seed.wrapping_add(n)));
        n += CHUNK;
    }
    n as f64 / t0.elapsed().as_secs_f64() / 1e6
}

fn cpu_multi(dur: Duration) -> f64 {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let hs: Vec<_> = (0..threads).map(|i| std::thread::spawn(move || cpu_rate(dur, 0x9E37_79B9_7F4A_7C15 ^ i as u64))).collect();
    hs.into_iter().map(|h| h.join().unwrap_or(0.0)).sum()
}

/// Ancho de banda de copia (GB/s, lectura + escritura) con dos bloques de 64 MB.
fn mem_bandwidth() -> f64 {
    let n = 8 * 1024 * 1024; // u64 → 64 MB
    let src: Vec<u64> = (0..n as u64).collect();
    let mut dst = vec![0u64; n];
    dst.copy_from_slice(&src);
    let t0 = Instant::now();
    let reps = 8;
    for _ in 0..reps {
        dst.copy_from_slice(black_box(&src));
        black_box(&dst);
    }
    (2 * reps * n * 8) as f64 / t0.elapsed().as_secs_f64() / 1e9
}

/// Latencia de memoria (ns): recorrido aleatorio por 64 MB, imposible de predecir para la caché.
fn mem_latency() -> f64 {
    let n: usize = 16 * 1024 * 1024; // u32 → 64 MB
    let mut next: Vec<u32> = (0..n as u32).collect();
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let j = (x % i as u64) as usize; // Sattolo: un solo ciclo que pasa por todo el bloque
        next.swap(i, j);
    }
    let steps = 6_000_000u32;
    let mut p = 0u32;
    let t0 = Instant::now();
    for _ in 0..steps {
        p = next[p as usize];
    }
    black_box(p);
    t0.elapsed().as_nanos() as f64 / steps as f64
}

/// Cortes del procesador: un hilo mira el reloj sin parar y anota cuánto tiempo lo interrumpen
/// (drivers, servicios, otros programas). Es lo que se nota como tirones o micro-cortes.
fn stalls(dur: Duration) -> (f64, f64, f64) {
    let t0 = Instant::now();
    let mut last = t0;
    let mut win_start = t0;
    let mut win_max = 0f64;
    let mut maxima = Vec::with_capacity(5000);
    let (mut max, mut over) = (0f64, 0u32);
    loop {
        let t = Instant::now();
        let gap = (t - last).as_secs_f64() * 1e6;
        last = t;
        if gap > win_max {
            win_max = gap;
        }
        if gap > 100.0 {
            over += 1;
        }
        if gap > max {
            max = gap;
        }
        if t - win_start >= Duration::from_millis(1) {
            maxima.push(win_max);
            win_max = 0.0;
            win_start = t;
            if t - t0 >= dur {
                break;
            }
        }
    }
    maxima.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p99 = maxima.get(maxima.len() * 99 / 100).copied().unwrap_or(0.0);
    (p99, max, over as f64 / dur.as_secs_f64())
}

const STATE_PS: &str = r#"
$o=[ordered]@{}
$o.processes=@(Get-Process).Count
$o.services=@(Get-Service | Where-Object Status -eq 'Running').Count
try { $e=Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Diagnostics-Performance/Operational'; Id=100} -MaxEvents 1 -ErrorAction Stop
  $x=[xml]$e.ToXml(); $b=($x.Event.EventData.Data | Where-Object Name -eq 'BootTime').'#text'; if($b){ $o.boot_ms=[int64]$b } } catch {}
$p=powercfg /getactivescheme
if ($p -match '\((.+)\)') { $o.power_plan=$Matches[1] }
$o | ConvertTo-Json -Compress
"#;

fn round(v: f64, d: i32) -> f64 {
    let m = 10f64.powi(d);
    (v * m).round() / m
}

fn measure(version: &str, fps: (Option<f64>, Option<f64>, Option<u32>)) -> Medicion {
    let state: Value = ps::run(STATE_PS).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    // Reposo: sin nuestra propia carga, cuánto CPU consume el resto del PC.
    win::cpu_usage();
    std::thread::sleep(Duration::from_secs(3));
    let idle_cpu = win::cpu_usage();
    let (total, avail, _) = win::memory();
    // Tres muestras de 2 s y se queda la del medio: un pico aislado no decide el resultado.
    let mut samples: Vec<_> = (0..3).map(|_| stalls(Duration::from_secs(2))).collect();
    samples.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let (p99, _, sps) = samples[1];
    let smax = samples.iter().map(|s| s.1).fold(0.0, f64::max);
    let cpu_single = cpu_rate(Duration::from_millis(1500), 0x51_7CC1_B727_220A);
    let cpu_multi = cpu_multi(Duration::from_millis(2000));
    let mem_bw = mem_bandwidth();
    let mem_lat = mem_latency();
    Medicion {
        at: now(),
        version: version.to_string(),
        applied: tweaks::applied_ids().len(),
        cpu_single: round(cpu_single, 1),
        cpu_multi: round(cpu_multi, 1),
        mem_bw: round(mem_bw, 2),
        mem_lat: round(mem_lat, 1),
        stall_p99: round(p99, 1),
        stall_max: round(smax, 0),
        stalls_s: round(sps, 2),
        idle_cpu: round(idle_cpu, 1),
        ram_used: round(total.saturating_sub(avail) as f64 / 1_073_741_824.0, 2),
        processes: state["processes"].as_u64().unwrap_or(0) as u32,
        services: state["services"].as_u64().unwrap_or(0) as u32,
        startup: startup::list().iter().filter(|s| s.enabled).count() as u32,
        boot_s: state["boot_ms"].as_f64().filter(|b| *b > 0.0).map(|b| round(b / 1000.0, 1)),
        power_plan: state["power_plan"].as_str().unwrap_or("").to_string(),
        fps_avg: fps.0.filter(|v| v.is_finite() && *v > 0.0).map(|v| round(v, 1)),
        fps_low: fps.1.filter(|v| v.is_finite() && *v > 0.0).map(|v| round(v, 1)),
        fps_ver: fps.0.filter(|v| v.is_finite() && *v > 0.0).map(|_| fps.2.unwrap_or(1)),
    }
}

// ───────────────────────── flujo antes / después ─────────────────────────

/// Estado para la interfaz, incluido si toca medir el "después" ahora.
pub fn status() -> Value {
    let s = load();
    let due = s.pending_after && s.pending_since.is_none_or(|since| now().saturating_sub(uptime_s()) > since);
    serde_json::json!({
        "consent": s.consent,
        "extended": s.extended,
        "before": s.before,
        "after": s.after,
        "pending_after": s.pending_after,
        "after_due": due,
        "waiting_reboot": s.pending_after && !due,
        "profile": s.profile,
        "uptime_s": uptime_s(),
    })
}

/// Permiso con el texto actual: cubre a la vez las mediciones y lo ampliado.
pub fn set_consent(allow: bool) -> Result<(), String> {
    let mut s = load_for_update()?;
    s.consent = Some(allow);
    s.extended = Some(allow);
    save(&s)
}

/// Respuesta de quien ya compartía con el texto viejo a la pregunta por el permiso ampliado.
pub fn set_extended(allow: bool) -> Result<(), String> {
    let mut s = load_for_update()?;
    s.extended = Some(allow);
    save(&s)
}

/// Quita del texto de un error lo que podría identificar a la persona: su carpeta, su usuario y el nombre del PC.
fn anonymize(text: &str) -> String {
    // Minúsculas solo ASCII: no cambia la longitud en bytes, así las posiciones valen para el texto original.
    fn replace_ci(text: &str, needle: &str, tag: &str) -> String {
        if needle.chars().count() < 3 {
            return text.to_string();
        }
        let (lo, nl) = (text.to_ascii_lowercase(), needle.to_ascii_lowercase());
        let mut res = String::new();
        let mut last = 0;
        for (i, _) in lo.match_indices(&nl) {
            res.push_str(&text[last..i]);
            res.push_str(tag);
            last = i + nl.len();
        }
        res.push_str(&text[last..]);
        res
    }
    let mut out = replace_ci(text, &std::env::var("USERPROFILE").unwrap_or_default(), "%CARPETA_USUARIO%");
    // Cualquier otra carpeta de perfil, también en su forma corta (C:\Users\NOMBRE~1\…).
    let mut res = String::new();
    let mut rest = out.as_str();
    while let Some(i) = rest.to_ascii_lowercase().find("\\users\\") {
        let start = i + "\\users\\".len();
        res.push_str(&rest[..start]);
        let tail = &rest[start..];
        if tail.starts_with('%') {
            rest = tail; // ya anonimizada
            continue;
        }
        let end = tail.find(['\\', '/', '\'', '"', '\r', '\n']).unwrap_or(tail.len());
        res.push_str("%USUARIO%");
        rest = &tail[end..];
    }
    res.push_str(rest);
    out = res;
    out = replace_ci(&out, &std::env::var("USERNAME").unwrap_or_default(), "%USUARIO%");
    out = replace_ci(&out, &std::env::var("COMPUTERNAME").unwrap_or_default(), "%EQUIPO%");
    out.chars().take(400).collect()
}

/// Fallos ya informados en esta sesión: el mismo ajuste con el mismo error se manda una sola vez.
static SENT_FAILURES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Informa de un ajuste que falló, solo si la persona aceptó el permiso ampliado. Nunca bloquea ni falla hacia fuera.
pub fn report_failure(tweak: &str, op: &str, error: &str) {
    let s = load();
    if s.consent != Some(true) || s.extended != Some(true) || s.install_id.is_empty() {
        return;
    }
    let error = anonymize(error);
    let key = format!("{tweak}|{op}|{error}");
    {
        let mut sent = SENT_FAILURES.lock().unwrap_or_else(|e| e.into_inner());
        if sent.contains(&key) {
            return;
        }
        sent.push(key);
    }
    let body = serde_json::json!({
        "id": s.install_id, "tweak": tweak, "op": op, "error": error,
        "build": win::os_build(), "version": env!("CARGO_PKG_VERSION"), "admin": win::is_admin(),
    });
    let _ = post(FALLO_ENDPOINT, &body, &format!("fallo-{tweak}"));
}

/// Envía un JSON al servidor con PowerShell (usa el proxy y los certificados de Windows).
fn post(url: &str, body: &Value, tag: &str) -> Result<(), String> {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("optimaizer-{tag}-{}-{seq}.json", std::process::id()));
    std::fs::write(&path, body.to_string()).map_err(|e| e.to_string())?;
    let script = format!(
        "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12\n\
         $b=[IO.File]::ReadAllBytes('{}')\n\
         Invoke-RestMethod -Uri '{url}' -Method Post -ContentType 'application/json; charset=utf-8' -Headers @{{'x-optimaizer-key'='{APP_KEY}'}} -Body $b -TimeoutSec 20 | Out-Null\n'ok'",
        path.display().to_string().replace('\'', "''")
    );
    let res = ps::run(&script);
    let _ = std::fs::remove_file(&path);
    res.map(|_| ())
}

/// Bloqueo entre procesos: si Optimaizer se abrió dos veces (a mano y solo tras reiniciar), mide solo uno.
struct RunLock(PathBuf);
impl RunLock {
    fn take() -> Result<Self, String> {
        let p = tweaks::data_dir().join("bench.lock");
        let stale = std::fs::metadata(&p)
            .and_then(|m| m.modified())
            .map(|t| t.elapsed().map_or(true, |e| e > Duration::from_secs(180)))
            .unwrap_or(false);
        if stale {
            let _ = std::fs::remove_file(&p);
        }
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).map_err(|_| tr!("Ya se está midiendo.", "A measurement is already running.").to_string())?;
        Ok(RunLock(p))
    }
}
impl Drop for RunLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Mide y guarda. `kind` = "before" o "after". `fps` = resultado de la prueba de render de la interfaz.
pub fn run(kind: &str, version: &str, fps: (Option<f64>, Option<f64>, Option<u32>)) -> Result<Value, String> {
    let _g = BUSY.try_lock().map_err(|_| tr!("Ya se está midiendo.", "A measurement is already running.").to_string())?;
    let _lock = RunLock::take()?;
    let r = measure(version, fps);
    let mut s = load_for_update()?;
    match kind {
        "before" => {
            s.before = Some(r);
            s.after = None;
            s.profile = None;
            s.pending_after = false;
            s.pending_since = None;
        }
        _ => {
            if s.before.is_none() {
                return Err(tr!("Primero hay que medir el antes.", "Take the before measurement first.").into());
            }
            s.after = Some(r);
            s.pending_after = false;
            s.pending_since = None;
        }
    }
    save(&s)?;
    unschedule_after();
    Ok(status())
}

/// Tras aplicar cualquier ajuste: el "después" se mide en el siguiente arranque de Windows
/// (así cuentan también los cambios que solo surten efecto al reiniciar). `profile` vacío = ajuste suelto.
pub fn mark_applied(profile: &str) -> Result<(), String> {
    let mut s = load_for_update()?;
    if s.before.is_none() {
        return Ok(());
    }
    s.pending_after = true;
    if !profile.is_empty() {
        s.profile = Some(profile.to_string());
    }
    s.pending_since = Some(now());
    let schedule = !s.task;
    s.task = true;
    save(&s)?;
    if schedule {
        // En segundo plano: registrar la tarea tarda un segundo y no debe frenar el ajuste.
        std::thread::spawn(|| {
            if schedule_after().is_err() {
                if let Ok(mut s) = load_for_update() {
                    s.task = false;
                    let _ = save(&s);
                }
            }
        });
    }
    Ok(())
}

const TASK: &str = "Optimaizer - medir el despues";

/// Abre Optimaizer al iniciar sesión, con permisos de administrador y sin aviso, para medir el después
/// tras reiniciar. La tarea se borra en cuanto se mide el después (o al empezar de cero).
pub fn schedule_after() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$u = [Security.Principal.WindowsIdentity]::GetCurrent().Name; if (-not $u) {{ $u = \"$env:USERDOMAIN\\$env:USERNAME\" }}\n\
         $a = New-ScheduledTaskAction -Execute '{exe}' -Argument '--medir-despues'\n\
         $t = New-ScheduledTaskTrigger -AtLogOn -User $u; $t.Delay = 'PT1M'\n\
         $p = New-ScheduledTaskPrincipal -UserId $u -LogonType Interactive -RunLevel {level}\n\
         $s = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)\n\
         Register-ScheduledTask -TaskName '{TASK}' -Action $a -Trigger $t -Principal $p -Settings $s -Force | Out-Null\n'ok'",
        level = crate::updates::logon_task_run_level()
    );
    ps::run(&script).map_err(|e| trf!("No se pudo programar la medición tras reiniciar: {e}", "Couldn't schedule the measurement after restart: {e}"))?;
    let mut s = load_for_update()?;
    s.task = true;
    save(&s)
}

pub fn unschedule_after() {
    let _ = ps::exec("schtasks.exe", &["/delete", "/tn", TASK, "/f"]);
    let Ok(mut s) = load_for_update() else { return };
    if s.task {
        s.task = false;
        let _ = save(&s);
    }
}

/// Descarta la medición automática pendiente tras reiniciar y borra la tarea programada.
pub fn dismiss_after() {
    let _ = ps::exec("schtasks.exe", &["/delete", "/tn", TASK, "/f"]);
    let Ok(mut s) = load_for_update() else { return };
    s.pending_after = false;
    s.pending_since = None;
    s.task = false;
    let _ = save(&s);
}

/// Envía el resultado al equipo (solo con permiso). Datos anónimos: hardware y métricas.
pub fn send(kind: &str, sys: &Value) -> Result<(), String> {
    let s = load();
    if s.consent != Some(true) {
        return Ok(());
    }
    let mut r = match kind {
        "before" => s.before.clone(),
        _ => s.after.clone(),
    }
    .ok_or(tr!("No hay resultado que enviar", "There's no result to send"))?;
    let mut before = s.before.clone();
    // FPS de versiones distintas de la prueba no son comparables: no se envían.
    if kind == "after" && before.as_ref().map(|b| b.fps_ver) != Some(r.fps_ver) {
        r.fps_avg = None;
        r.fps_low = None;
        if let Some(b) = before.as_mut() {
            b.fps_avg = None;
            b.fps_low = None;
        }
    }
    let body = serde_json::json!({
        "kind": kind,
        "id": s.install_id,
        "profile": s.profile,
        "hw": {
            "cpu": sys["cpu"], "cores": sys["cores"], "threads": sys["threads"],
            "gpu": sys["gpus"].get(0), "ram_gb": sys["ram_total"].as_f64().map(|b| round(b / 1_073_741_824.0, 0)),
            "ram_speed": sys["ram_configured"], "os": sys["os"], "build": sys["build"],
            "laptop": sys["is_laptop"], "disk": sys["disk_type"],
        },
        "result": r,
        "before": if kind == "after" { serde_json::to_value(&before).unwrap_or_default() } else { Value::Null },
        // Qué ajustes tiene aplicados: solo con el permiso ampliado.
        "tweaks": if s.extended == Some(true) { serde_json::to_value(tweaks::applied_ids()).unwrap_or_default() } else { Value::Null },
    });
    post(ENDPOINT, &body, &format!("bench-{kind}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los errores que se informan no deben llevar la carpeta, el usuario ni el nombre del PC.
    #[test]
    fn failure_text_is_anonymized() {
        let user = std::env::var("USERNAME").unwrap();
        let prof = std::env::var("USERPROFILE").unwrap();
        let pc = std::env::var("COMPUTERNAME").unwrap();
        let raw = format!(
            "No se pudo escribir {prof}\\AppData\\x.tmp ({}) en {pc}: acceso denegado. Ver C:\\Users\\OTRAPE~1\\a y C:\\USERS\\Ana Pérez",
            user.to_uppercase()
        );
        let out = anonymize(&raw);
        let lo = out.to_lowercase();
        assert!(!lo.contains(&user.to_lowercase()) && !lo.contains(&pc.to_lowercase()), "{out}");
        assert!(!out.contains("OTRAPE") && !out.contains("Ana"), "{out}");
        assert!(out.contains("%CARPETA_USUARIO%") && out.contains("acceso denegado"), "{out}");
        // Caracteres no ASCII no rompen nada.
        assert_eq!(anonymize("Ünïcödé İ ok"), "Ünïcödé İ ok");
    }

    #[test]
    fn micro_benchmarks_give_sane_numbers() {
        let c = cpu_rate(Duration::from_millis(300), 7);
        assert!(c > 1.0, "cpu {c}");
        let (p99, max, _) = stalls(Duration::from_millis(500));
        assert!(p99 >= 0.0 && max >= p99);
        assert!(mem_bandwidth() > 0.5);
        let lat = mem_latency();
        assert!(lat > 1.0 && lat < 2000.0, "lat {lat}");
    }
}
