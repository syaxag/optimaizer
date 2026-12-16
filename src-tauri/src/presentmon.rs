//! FPS medidos en tus juegos con PresentMon (Intel, licencia MIT; ver vendor/presentmon).
//!
//! PresentMon lee los fotogramas del registro de eventos de Windows (ETW): no inyecta nada en el juego.
//! La medición empieza a escuchar ANTES de abrir el juego, porque algunos antitrampas no dejan crear la
//! escucha con el juego ya abierto. En partida pulsas Ctrl+Mayús+F10 y se miden 60 s; un pitido al empezar
//! y dos al acabar. Va dentro de Optimaizer: no se descarga nada.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::c_void;
use std::fs::File;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PM_BYTES: &[u8] = include_bytes!("../vendor/presentmon/PresentMon-2.6.1-x64.exe");
const PM_FILE: &str = "PresentMon-2.6.1-x64.exe";
const SESSION: &str = "OptimaizerFPS";
/// Segundos que se mide desde que pulsas la tecla.
pub const SECONDS: u64 = 60;
/// Si no pulsas la tecla en este tiempo, la medición se cancela sola.
const MAX_WAIT: Duration = Duration::from_secs(30 * 60);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[link(name = "user32")]
extern "system" {
    fn RegisterHotKey(hwnd: *mut c_void, id: i32, modifiers: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: *mut c_void, id: i32) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
    fn PeekMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32, remove: u32) -> i32;
    fn PostThreadMessageW(thread: u32, msg: u32, wparam: usize, lparam: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(freq: *mut i64) -> i32;
    fn Beep(freq: u32, ms: u32) -> i32;
}

#[repr(C)]
struct Msg {
    hwnd: *mut c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: [i32; 2],
    private: u32,
}

/// Una medición terminada.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FpsResult {
    pub exe: String,
    /// Fecha (segundos desde 1970).
    pub at: u64,
    pub avg_fps: f64,
    /// FPS del 1% de fotogramas más lentos (percentil 99 del tiempo entre fotogramas).
    pub low1_fps: f64,
    pub frames: usize,
    /// Segundos realmente medidos (menos de 60 si cerraste el juego antes).
    pub seconds: f64,
    /// Ajustes de Optimaizer aplicados en ese momento.
    pub applied: usize,
    /// Serie de FPS segundo a segundo (hasta 60 puntos) para dibujar la curva de estabilidad.
    #[serde(default)]
    pub series: Vec<u16>,
    /// Percentil 95 del tiempo entre fotogramas, en ms.
    #[serde(default)]
    pub frametime_p95_ms: f64,
    /// Percentil 95 del frametime por segundo, en ms.
    #[serde(default)]
    pub frametime_series_p95_ms: Vec<f32>,
    /// Escena y calidad gráfica indicadas por la persona.
    #[serde(default)]
    pub context: String,
    /// Cuello de botella estimado: "cpu" | "gpu" | "cap" | "".
    #[serde(default)]
    pub bound: String,
}

enum Phase {
    /// Escuchando; el juego aún no ha dibujado nada o no pulsaste la tecla.
    Waiting,
    /// Midiendo desde este instante (ms del contador de Windows, igual que la columna CPUStartQPCTimeInMs).
    Recording { from_ms: f64, since: Instant },
}

/// Lo que llega de PresentMon mientras mide. PresentMon solo escribe su archivo CSV al terminar, así que
/// Optimaizer lee su salida en directo: sabe al momento si el juego ya dibuja y guarda solo los fotogramas
/// de la medición (no los de los minutos de espera).
#[derive(Default)]
struct Feed {
    header: Mutex<String>,
    rows: Mutex<Vec<String>>,
    /// Ya se vio algún fotograma del juego.
    seen: AtomicBool,
    /// Desde cuándo guardar fotogramas (bits de un f64 en ms; 0 = aún no se pulsó la tecla).
    from_bits: AtomicU64,
}

/// Lee la salida de PresentMon línea a línea (y así la tubería nunca se llena).
fn read_feed(out: impl std::io::Read, feed: Arc<Feed>) {
    use std::io::BufRead;
    let mut reader = std::io::BufReader::new(out);
    let mut time_col: Option<Option<usize>> = None; // None: aún sin cabecera
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // Sin cortar nunca la lectura por un carácter raro: si se dejara de leer, la tubería se llenaría.
        let line = String::from_utf8_lossy(&buf).trim_start_matches('\u{feff}').trim_end().to_string();
        let Some(tc) = time_col else {
            if line.starts_with("Application,") {
                time_col = Some(time_column(&line.split(',').map(str::trim).collect::<Vec<_>>()));
                *feed.header.lock().unwrap() = line;
            }
            continue;
        };
        if line.is_empty() {
            continue;
        }
        let timestamp = tc.and_then(|i| line.split(',').nth(i)).and_then(|v| v.trim().parse::<f64>().ok());
        if timestamp.is_some_and(|value| value.is_finite() && value > 0.0) {
            feed.seen.store(true, Ordering::SeqCst);
        }
        let from = f64::from_bits(feed.from_bits.load(Ordering::SeqCst));
        if from > 0.0 && timestamp.map(|t| t >= from).unwrap_or(false) {
            feed.rows.lock().unwrap().push(line);
        }
    }
}

/// Columna del instante de cada fotograma en ms del contador de Windows (opción --qpc_time_ms).
/// PresentMon 2.x la llama CPUStartQPCTimeInMs; versiones anteriores, CPUStartQPCTime.
fn time_column(header: &[&str]) -> Option<usize> {
    ["CPUStartQPCTimeInMs", "CPUStartQPCTime"]
        .iter()
        .find_map(|n| header.iter().position(|h| h.eq_ignore_ascii_case(n)))
}

struct Capture {
    exe: String,
    context: String,
    child: Child,
    feed: Arc<Feed>,
    reader: Option<std::thread::JoinHandle<()>>,
    /// Mientras se mide, el .exe de PresentMon queda abierto sin permiso de escritura ni borrado: nadie puede
    /// cambiarlo entre la comprobación y el arranque (Optimaizer lo ejecuta como administrador).
    _lock: File,
    pm: PathBuf,
    started: Instant,
    phase: Phase,
    hotkey_thread: u32,
    hotkey_handle: Option<std::thread::JoinHandle<()>>,
    /// Ctrl+Mayús+F10 quedó registrada (otro programa puede tenerla ya).
    hotkey_ok: bool,
    seconds: u64,
}

/// Dos «Empezar» seguidos no se pisan: el segundo espera a que el primero quede listo y luego lo cancela bien.
static START: Mutex<()> = Mutex::new(());

static CAP: Mutex<Option<Capture>> = Mutex::new(None);
/// Resultado o error de la última medición, para que la interfaz lo recoja.
static LAST: Mutex<Option<Result<FpsResult, String>>> = Mutex::new(None);
static FINALIZING: AtomicBool = AtomicBool::new(false);

pub fn is_busy() -> bool {
    CAP.lock().unwrap_or_else(|e| e.into_inner()).is_some() || FINALIZING.load(Ordering::SeqCst)
}

/// Carpeta de PresentMon. Como administrador se ejecuta desde %ProgramData%\Optimaizer\presentmon con permisos
/// solo para administradores: Windows busca sus DLL primero en la carpeta del .exe, y en %LOCALAPPDATA%
/// cualquier programa tuyo podría dejar una ahí y ejecutarse como administrador en la siguiente medición.
fn dir() -> PathBuf {
    if crate::win::is_admin() {
        if let Ok(pd) = std::env::var("ProgramData") {
            if !pd.is_empty() {
                return PathBuf::from(pd).join("Optimaizer").join("presentmon");
            }
        }
    }
    crate::tweaks::data_dir().join("presentmon")
}

/// Deja la carpeta solo para administradores y SYSTEM (lectura para el resto) y quita lo que no sea de Optimaizer.
fn secure_dir(d: &std::path::Path) -> Result<(), String> {
    if !crate::win::is_admin() {
        return Ok(()); // sin administrador PresentMon no corre elevado: no hay nada que proteger
    }
    for p in [d.parent().unwrap_or(d), d] {
        if std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(false) {
            return Err(tr!("La carpeta de PresentMon es un enlace: no se usa.", "The PresentMon folder is a link: it won't be used.").into());
        }
    }
    let path = d.to_string_lossy().to_string();
    let icacls = |args: &[&str]| crate::ps::exec("icacls.exe", args).map(|_| ());
    icacls(&[&path, "/setowner", "*S-1-5-32-544", "/T", "/C", "/Q"])?;
    icacls(&[&path, "/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-545:(OI)(CI)RX", "/T", "/C", "/Q"])?;
    if let Ok(rd) = std::fs::read_dir(d) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            if name != PM_FILE.to_ascii_lowercase() && name != "presentmon.log" {
                let p = e.path();
                let _ = std::fs::remove_dir_all(&p).or_else(|_| std::fs::remove_file(&p));
            }
        }
    }
    Ok(())
}

/// Al abrir Optimaizer: si una medición quedó a medias (cierre forzado), se cierra su sesión de Windows.
pub fn cleanup_leftovers() {
    if crate::win::is_admin() && !is_busy() {
        let _ = crate::ps::exec("logman.exe", &["stop", SESSION, "-ets"]);
    }
}

fn results_file() -> PathBuf {
    crate::tweaks::data_dir().join("fps-juegos.json")
}

fn qpc_ms() -> f64 {
    let (mut c, mut f) = (0i64, 1i64);
    unsafe {
        QueryPerformanceCounter(&mut c);
        QueryPerformanceFrequency(&mut f);
    }
    c as f64 * 1000.0 / f as f64
}

fn beep(times: u32) {
    std::thread::spawn(move || {
        for i in 0..times {
            if i > 0 {
                std::thread::sleep(Duration::from_millis(120));
            }
            unsafe {
                Beep(1046, 140);
            }
        }
    });
}

/// Deja PresentMon en su carpeta (solo si falta o no es idéntico al que lleva Optimaizer dentro) y lo
/// abre bloqueado contra escritura y borrado. Devuelve la ruta y el bloqueo.
fn extract() -> Result<(PathBuf, File), String> {
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    secure_dir(&d)?;
    let p = d.join(PM_FILE);
    if std::fs::read(&p).map(|b| b != PM_BYTES).unwrap_or(true) {
        std::fs::write(&p, PM_BYTES).map_err(|e| trf!("No se pudo preparar PresentMon: {e}", "Couldn't prepare PresentMon: {e}"))?;
    }
    const FILE_SHARE_READ: u32 = 1;
    let mut lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&p)
        .map_err(|e| trf!("PresentMon está en uso por otro programa: {e}", "PresentMon is in use by another program: {e}"))?;
    let mut now = Vec::with_capacity(PM_BYTES.len());
    std::io::Read::read_to_end(&mut lock, &mut now).map_err(|e| e.to_string())?;
    if now != PM_BYTES {
        return Err(tr!(
            "La copia de PresentMon no coincide con la de Optimaizer; no se ejecuta.",
            "The PresentMon copy doesn't match the one inside Optimaizer, so it won't run."
        )
        .into());
    }
    Ok((p, lock))
}

fn valid_exe(exe: &str) -> Result<String, String> {
    let exe = exe.trim().to_lowercase();
    if !exe.ends_with(".exe") || exe.len() < 5 || exe.contains(['\\', '/', '"', ':']) || exe.contains("..") {
        return Err(tr!(
            "Nombre de juego inválido: debe ser el nombre del .exe, por ejemplo valorant.exe",
            "Invalid game name: it must be the .exe name, for example valorant.exe"
        )
        .into());
    }
    Ok(exe)
}

/// Empieza a escuchar los fotogramas de `exe`. `seconds` es lo que dura la medición tras la tecla.
pub fn start(exe: &str, context: &str, seconds: u64) -> Result<(), String> {
    if FINALIZING.load(Ordering::SeqCst) {
        return Err(tr!("Espera a que termine de procesarse la captura anterior.", "Wait for the previous capture to finish processing.").into());
    }
    let exe = valid_exe(exe)?;
    let context: String = context.chars().filter(|c| !c.is_control()).take(120).collect();
    let _start = START.lock().unwrap_or_else(|e| e.into_inner());
    cancel();
    *LAST.lock().unwrap() = None;
    let (pm, lock) = extract()?;
    // Sus mensajes van a un archivo; los fotogramas, por la salida estándar (ver Feed).
    let log = File::create(dir().join("presentmon.log")).map_err(|e| e.to_string())?;
    let mut child = Command::new(&pm)
        .args(["--process_name", &exe, "--output_stdout"])
        .args([
            "--no_console_stats",
            "--qpc_time_ms",
            "--no_track_input",
            "--no_track_gpu",
            "--no_track_display",
            "--session_name",
            SESSION,
            "--stop_existing_session",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(log))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| trf!("No se pudo abrir PresentMon: {e}", "Couldn't open PresentMon: {e}"))?;
    // Si Optimaizer se cierra de golpe (fallo, Administrador de tareas), Windows cierra también PresentMon.
    crate::win::kill_with_app(&child);
    let feed = Arc::new(Feed::default());
    let out = child.stdout.take().ok_or(tr!("PresentMon no dio salida", "PresentMon gave no output"))?;
    let f2 = feed.clone();
    let reader = Some(std::thread::spawn(move || read_feed(out, f2)));
    let mut hotkey_handle: Option<std::thread::JoinHandle<()>> = None;
    let (hotkey_thread, hotkey_ok) = spawn_hotkey(&mut hotkey_handle);
    *CAP.lock().unwrap_or_else(|e| e.into_inner()) = Some(Capture {
        exe,
        context,
        child,
        feed,
        reader,
        _lock: lock,
        pm,
        started: Instant::now(),
        phase: Phase::Waiting,
        hotkey_thread,
        hotkey_handle,
        hotkey_ok,
        seconds,
    });
    std::thread::spawn(supervise);
    Ok(())
}

/// Hilo de la tecla Ctrl+Mayús+F10: devuelve su id para poder cerrarlo y si la tecla quedó registrada.
fn spawn_hotkey(handle_out: &mut Option<std::thread::JoinHandle<()>>) -> (u32, bool) {
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || unsafe {
        const MOD_CONTROL: u32 = 0x2;
        const MOD_SHIFT: u32 = 0x4;
        const MOD_NOREPEAT: u32 = 0x4000;
        const VK_F10: u32 = 0x79;
        const WM_HOTKEY: u32 = 0x0312;
        let mut msg: Msg = std::mem::zeroed();
        // Crea la cola de mensajes del hilo antes de publicar el ThreadId para que PostThreadMessageW no falle.
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 0);
        let ok = RegisterHotKey(std::ptr::null_mut(), 1, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_F10) != 0;
        let _ = tx.send((GetCurrentThreadId(), ok));
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let _ = mark();
            }
        }
        if ok {
            UnregisterHotKey(std::ptr::null_mut(), 1);
        }
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(v) => {
            *handle_out = Some(h);
            v
        }
        // Sin su id no se le puede pedir que termine: no se espera por él al cerrar (se queda suelto, sin bloquear).
        Err(_) => (0, false),
    }
}

/// Empieza los 60 s de medición (la tecla, o el botón de la ventana).
pub fn mark() -> Result<(), String> {
    let mut g = CAP.lock().unwrap();
    let c = g.as_mut().ok_or(tr!("No hay ninguna medición preparada", "No measurement is set up"))?;
    if let Phase::Waiting = c.phase {
        let from_ms = qpc_ms();
        c.feed.from_bits.store(from_ms.to_bits(), Ordering::SeqCst);
        c.phase = Phase::Recording { from_ms, since: Instant::now() };
        beep(1);
    }
    Ok(())
}

/// Vigila la medición: la termina a los 60 s, si PresentMon se cierra o si nadie pulsa la tecla.
fn supervise() {
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let mut g = CAP.lock().unwrap();
        let Some(c) = g.as_mut() else { return };
        if let Ok(Some(status)) = c.child.try_wait() {
            let err = std::fs::read_to_string(dir().join("presentmon.log")).unwrap_or_default();
            let err = err.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("").to_string();
            let msg = if crate::win::is_admin() {
                tr!("PresentMon se cerró ({}). {}", "PresentMon closed ({}). {}", status, err.trim())
            } else {
                tr!(
                    "Medir los FPS de un juego necesita Optimaizer abierto como administrador.",
                    "To measure a game's FPS, Optimaizer must be running as Administrator."
                )
                .into()
            };
            FINALIZING.store(true, Ordering::SeqCst);
            let c = g.take().unwrap();
            drop(g);
            close(c, false);
            *LAST.lock().unwrap() = Some(Err(msg));
            FINALIZING.store(false, Ordering::SeqCst);
            return;
        }
        match c.phase {
            Phase::Recording { since, .. } if since.elapsed() >= Duration::from_secs(c.seconds) => {
                FINALIZING.store(true, Ordering::SeqCst);
                let c = g.take().unwrap();
                drop(g);
                finish(c);
                FINALIZING.store(false, Ordering::SeqCst);
                return;
            }
            Phase::Waiting if c.started.elapsed() > MAX_WAIT => {
                FINALIZING.store(true, Ordering::SeqCst);
                let c = g.take().unwrap();
                drop(g);
                close(c, false);
                *LAST.lock().unwrap() =
                    Some(Err(tr!(
                    "Se canceló la medición: pasaron 30 minutos sin pulsar Ctrl+Mayús+F10.",
                    "The measurement was canceled: 30 minutes passed without pressing Ctrl+Shift+F10."
                )
                .into()));
                FINALIZING.store(false, Ordering::SeqCst);
                return;
            }
            _ => {}
        }
    }
}

/// Para PresentMon (cerrando bien su escucha de Windows) y la tecla.
fn close(mut c: Capture, beep_end: bool) {
    const WM_QUIT: u32 = 0x0012;
    if c.hotkey_thread != 0 {
        unsafe {
            PostThreadMessageW(c.hotkey_thread, WM_QUIT, 0, 0);
        }
    }
    if let Some(h) = c.hotkey_handle.take() {
        let _ = h.join();
    }
    let _ = Command::new(&c.pm)
        .args(["--session_name", SESSION, "--terminate_existing_session"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(5) {
        if let Ok(Some(_)) = c.child.try_wait() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = c.child.kill();
    let _ = c.child.wait();
    if let Some(r) = c.reader.take() {
        let _ = r.join(); // PresentMon cerrado: su salida termina y el hilo lector también
    }
    if beep_end {
        beep(2);
    }
}

fn finish(c: Capture) {
    let from = match c.phase {
        Phase::Recording { from_ms, .. } => from_ms,
        Phase::Waiting => 0.0,
    };
    let (exe, context, secs, feed) = (c.exe.clone(), c.context.clone(), c.seconds, c.feed.clone());
    close(c, true);
    let header = feed.header.lock().unwrap().clone();
    let rows = std::mem::take(&mut *feed.rows.lock().unwrap());
    let r = if header.is_empty() || !feed.seen.load(Ordering::SeqCst) {
        Err(trf!(
            "PresentMon no vio ningún fotograma de {exe}. ¿Estaba abierto el juego?",
            "PresentMon didn't see any frames from {exe}. Was the game open?"
        ))
    } else {
        analyze(&format!("{header}\n{}", rows.join("\n")), &exe, from, from + secs as f64 * 1000.0).and_then(|result| validate_coverage(result, secs))
    }
    .map(|mut r| {
            r.applied = crate::tweaks::applied_ids().len();
            r.context = context;
            r
        });
    if let Ok(r) = &r {
        save(r.clone());
    }
    *LAST.lock().unwrap() = Some(r);
}

fn validate_coverage(result: FpsResult, seconds: u64) -> Result<FpsResult, String> {
    if result.seconds < seconds as f64 * 0.8 {
        Err(tr!("La captura quedó incompleta. Repite la medición con el juego dibujando durante todo el intervalo.", "The capture was incomplete. Repeat the measurement while the game is rendering throughout the interval.").into())
    } else { Ok(result) }
}

/// Calcula los FPS de la medición a partir del CSV de PresentMon. Toma la cadena de dibujo (swap chain)
/// con más fotogramas en la ventana [from_ms, to_ms): la del juego, no la de un menú o un overlay.
pub fn analyze(csv: &str, exe: &str, from_ms: f64, to_ms: f64) -> Result<FpsResult, String> {
    let mut lines = csv.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").trim_start_matches('\u{feff}').split(',').map(str::trim).collect();
    let col = |name: &str| header.iter().position(|h| h.eq_ignore_ascii_case(name));
    let (Some(app), Some(pid), Some(sc), Some(t), Some(ft)) = (
        col("Application"),
        col("ProcessID"),
        col("SwapChainAddress"),
        time_column(&header),
        col("MsBetweenPresents"),
    ) else {
        return Err(tr!("PresentMon no escribió las columnas esperadas", "PresentMon didn't write the expected columns").into());
    };
    let sync_col = col("SyncInterval");
    let cpu_busy_col = col("MsCPUBusy");
    let cpu_wait_col = col("MsCPUWait");
    type FrameRow = (f64, f64, f64, f64, i32);
    let mut groups: std::collections::HashMap<(String, String), Vec<FrameRow>> = Default::default();
    for line in lines {
        let f: Vec<&str> = line.split(',').collect();
        let get = |i: usize| f.get(i).map(|s| s.trim()).unwrap_or("");
        if !get(app).eq_ignore_ascii_case(exe) {
            continue;
        }
        let (Ok(at), Ok(ms)) = (get(t).parse::<f64>(), get(ft).parse::<f64>()) else { continue };
        let cb = cpu_busy_col.and_then(|c| get(c).parse::<f64>().ok()).unwrap_or(0.0);
        let cw = cpu_wait_col.and_then(|c| get(c).parse::<f64>().ok()).unwrap_or(0.0);
        let sy = sync_col.and_then(|c| get(c).parse::<i32>().ok()).unwrap_or(0);
        if at >= from_ms && at < to_ms && ms > 0.0 && ms < 5000.0 {
            groups.entry((get(pid).to_string(), get(sc).to_string())).or_default().push((at, ms, cb, cw, sy));
        }
    }
    #[cfg(test)]
    if std::env::var("OPTIMAIZER_PRUEBA_FPS").as_deref() == Ok("este-pc") {
        let mut stats: Vec<_> = groups.values().map(|rows| {
            let first = rows.iter().map(|r| r.0).fold(f64::INFINITY, f64::min);
            let last = rows.iter().map(|r| r.0).fold(f64::NEG_INFINITY, f64::max);
            (rows.len(), (last - first) / 1000.0, rows.iter().map(|r| r.1).sum::<f64>() / 1000.0)
        }).collect();
        stats.sort_by_key(|row| std::cmp::Reverse(row.0));
        eprintln!("Capture window {:.1}s, groups {}: {:?}", (to_ms - from_ms) / 1000.0, stats.len(), stats.iter().take(10).collect::<Vec<_>>());
    }
    let mut frames = groups.into_values().max_by_key(|v| v.len()).unwrap_or_default();
    if frames.len() < 60 {
        return Err(tr!(
            "Solo se vieron {} fotogramas de {exe} en la medición. ¿Estaba el juego abierto y en partida?",
            "Only {} frames from {exe} were seen during the measurement. Was the game open and in a match?",
            frames.len()
        ));
    }
    frames.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = frames.iter().map(|f| f.1).sum();
    let mut ms: Vec<f64> = frames.iter().map(|f| f.1).collect();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    // Percentil 99: con 100 fotogramas, el más lento.
    let p99 = ms[((ms.len() as f64 * 0.99) as usize).min(ms.len() - 1)];
    let p95 = ms[((ms.len() as f64 * 0.95).ceil() as usize).saturating_sub(1).min(ms.len() - 1)];

    // Curva segundo a segundo (hasta 60 tramos).
    let t_min = frames.first().map(|f| f.0).unwrap_or(0.0);
    let t_max = frames.last().map(|f| f.0).unwrap_or(t_min);
    let span = (t_max - t_min).max(1000.0);
    let buckets_n = ((span / 1000.0).ceil() as usize).clamp(1, 60);
    let step = span / buckets_n as f64;
    let mut b_cnt = vec![0usize; buckets_n];
    let mut b_ms = vec![0.0f64; buckets_n];
    let mut b_frames = vec![Vec::<f64>::new(); buckets_n];
    for &(at_t, frame_ms, _, _, _) in &frames {
        let idx = (((at_t - t_min) / step) as usize).min(buckets_n - 1);
        b_cnt[idx] += 1;
        b_ms[idx] += frame_ms;
        b_frames[idx].push(frame_ms);
    }
    let series: Vec<u16> = b_cnt
        .into_iter()
        .zip(b_ms)
        .filter(|(c, m)| *c > 0 && *m > 0.0)
        .map(|(c, m)| (1000.0 * c as f64 / m).round().clamp(1.0, 9999.0) as u16)
        .collect();
    let frametime_series_p95_ms: Vec<f32> = b_frames.into_iter().filter_map(|mut bucket| {
        if bucket.is_empty() { return None; }
        bucket.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let index = ((bucket.len() as f64 * 0.95).ceil() as usize).saturating_sub(1).min(bucket.len() - 1);
        Some((bucket[index] * 10.0).round() as f32 / 10.0)
    }).collect();

    // Diagnóstico orientativo de cuello de botella con MsCPUBusy / MsCPUWait / SyncInterval.
    let sum_cb: f64 = frames.iter().map(|f| f.2).sum();
    let sum_cw: f64 = frames.iter().map(|f| f.3).sum();
    let vsync_frames = frames.iter().filter(|f| f.4 > 0).count();
    let bound = if vsync_frames * 2 > frames.len() {
        "cap".to_string()
    } else if sum_cb > 0.0 && total > 0.0 {
        let ratio = sum_cb / (sum_cb + sum_cw).max(total);
        if ratio >= 0.82 {
            "cpu".to_string()
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    Ok(FpsResult {
        exe: exe.to_string(),
        at,
        avg_fps: (1000.0 * frames.len() as f64 / total * 10.0).round() / 10.0,
        low1_fps: (1000.0 / p99 * 10.0).round() / 10.0,
        frames: frames.len(),
        seconds: (total / 100.0).round() / 10.0,
        applied: 0,
        series,
        frametime_p95_ms: (p95 * 10.0).round() / 10.0,
        frametime_series_p95_ms,
        context: String::new(),
        bound,
    })
}

/// Cancela la medición en curso, sin resultado.
pub fn cancel() {
    let c = CAP.lock().unwrap().take();
    if let Some(c) = c {
        close(c, false);
    }
}

pub fn status() -> Value {
    let g = CAP.lock().unwrap();
    let last = LAST.lock().unwrap().clone();
    let hotkey_ok = g.as_ref().is_none_or(|c| c.hotkey_ok);
    let (state, exe, context, seen, left) = match g.as_ref() {
        None if FINALIZING.load(Ordering::SeqCst) => ("processing", String::new(), String::new(), false, 0),
        None => ("idle", String::new(), String::new(), false, 0),
        Some(c) => {
            let seen = c.feed.seen.load(Ordering::SeqCst);
            match c.phase {
                Phase::Waiting => ("waiting", c.exe.clone(), c.context.clone(), seen, 0),
                Phase::Recording { since, .. } => {
                    ("recording", c.exe.clone(), c.context.clone(), seen, c.seconds.saturating_sub(since.elapsed().as_secs()))
                }
            }
        }
    };
    serde_json::json!({
        "state": state, "exe": exe, "context": context, "seen": seen, "seconds_left": left, "hotkey_ok": hotkey_ok,
        "last": match last { Some(Ok(r)) => serde_json::json!({ "ok": r }), Some(Err(e)) => serde_json::json!({ "error": e }), None => Value::Null },
        "history": history(),
    })
}

/// Leer y escribir el historial no se pisan (la medición termina en otro hilo mientras puedes borrar un juego).
static HISTORY_LOCK: Mutex<()> = Mutex::new(());

/// Historial de mediciones. Una entrada dañada se descarta sola, no todo el archivo.
fn read_history() -> Result<Vec<FpsResult>, String> {
    let raw: Vec<serde_json::Value> = crate::store::read_json(&results_file())?.unwrap_or_default();
    Ok(raw.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

pub fn history() -> Vec<FpsResult> {
    let _g = HISTORY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    read_history().unwrap_or_default()
}

/// Lo que se conserva: las 10 últimas de cada juego en cada escena (así una referencia fija de una escena no
/// desaparece por medir otras), con un máximo de 30 por juego.
fn trim(h: Vec<FpsResult>) -> Vec<FpsResult> {
    let mut keep: Vec<FpsResult> = vec![];
    for r in h.into_iter().rev() {
        let same_scene = keep.iter().filter(|k| k.exe.eq_ignore_ascii_case(&r.exe) && k.context == r.context).count();
        let same_game = keep.iter().filter(|k| k.exe.eq_ignore_ascii_case(&r.exe)).count();
        if same_scene < 10 && same_game < 30 {
            keep.push(r);
        }
    }
    keep.reverse();
    keep
}

fn save(r: FpsResult) {
    let _g = HISTORY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Si el archivo no se puede leer, no se sobrescribe con una lista que solo tenga la medición nueva.
    let Ok(mut h) = read_history() else { return };
    h.push(r);
    let _ = crate::store::write_json(&results_file(), &trim(h));
}

/// Borra las mediciones de un juego.
pub fn forget(exe: &str) {
    let _g = HISTORY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(h) = read_history() else { return };
    let h: Vec<FpsResult> = h.into_iter().filter(|r| !r.exe.eq_ignore_ascii_case(exe)).collect();
    let _ = crate::store::write_json(&results_file(), &h);
}

/// Prueba con gráfica real (en tu PC, con tu permiso; la máquina de GitHub no tiene gráfica que PresentMon
/// pueda leer): mide una ventana de Edge con una escena WebGL que cuenta sus propios FPS y los escribe en el
/// título, y compara los dos números. Solo lee: no cambia nada. Usa un perfil de Edge aparte y solo cierra
/// esa ventana; tu historial de mediciones queda como estaba.
#[cfg(test)]
const EDGE_PRUEBA: &str =
    "(Get-CimInstance Win32_Process -Filter \"Name='msedge.exe'\" | Where-Object { $_.CommandLine -like '*optimaizer-fps-prueba*' })";

#[cfg(test)]
pub(crate) fn prueba_con_app_3d() -> Result<String, String> {
    let d = std::env::temp_dir().join("optimaizer-fps-prueba");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let html = d.join("escena.html");
    std::fs::write(
        &html,
        r#"<!doctype html><html><body style="margin:0;background:#000"><canvas id=c width=800 height=600></canvas><script>
const g=document.getElementById('c').getContext('webgl');let n=0,t0=performance.now(),a=0;
function f(t){a+=0.02;g.clearColor(Math.sin(a)*.5+.5,Math.cos(a)*.5+.5,.4,1);g.clear(g.COLOR_BUFFER_BIT);n++;
if(t-t0>=1000){document.title='FPS '+(n*1000/(t-t0)).toFixed(1);n=0;t0=t;}requestAnimationFrame(f);}requestAnimationFrame(f);
</script></body></html>"#,
    )
    .map_err(|e| e.to_string())?;
    let edge = [r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"]
        .into_iter()
        .find(|p| std::path::Path::new(p).exists())
        .ok_or("no está Edge en la máquina de prueba")?;
    let secs = 20;
    let historial = std::fs::read(results_file()).ok();
    start("msedge.exe", "prueba 3D Optimaizer", secs)?; // como en el uso real: primero se escucha, luego se abre la "partida"
    // Se espera a que PresentMon esté escuchando (escribe su cabecera), como cuando abres el juego después.
    let t = Instant::now();
    while CAP.lock().unwrap().as_ref().map(|c| c.feed.header.lock().unwrap().is_empty()).unwrap_or(false)
        && t.elapsed() < Duration::from_secs(10)
    {
        std::thread::sleep(Duration::from_millis(200));
    }
    std::thread::sleep(Duration::from_secs(1));
    let url = format!("file:///{}", html.to_string_lossy().replace('\\', "/"));
    let profile = d.join("perfil");
    let edge_proc = Command::new(edge)
        .arg(format!("--user-data-dir={}", profile.to_string_lossy()))
        .args(["--no-first-run", "--no-default-browser-check", "--disable-features=msEdgeFirstRunExperience", "--window-size=820,660"])
        .arg(format!("--app={url}"))
        .spawn()
        .map_err(|e| e.to_string())?;
    let r = (|| -> Result<String, String> {
        let t = Instant::now();
        while !status()["seen"].as_bool().unwrap_or(false) {
            if t.elapsed() > Duration::from_secs(40) || CAP.lock().unwrap().is_none() {
                return Err(format!("PresentMon no vio fotogramas de Edge en 40 s ({}). {}", status()["last"], diagnostico()));
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        std::thread::sleep(Duration::from_secs(3));
        mark()?;
        // Mientras mide, se lee el contador de la propia escena (título de la ventana) cada segundo.
        let mut propios = vec![];
        while CAP.lock().unwrap().is_some() {
            std::thread::sleep(Duration::from_secs(1));
            if let Ok(s) = crate::ps::run(&format!(
                "{EDGE_PRUEBA} | ForEach-Object {{ Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }} | \
                 Where-Object {{ $_.MainWindowTitle -like 'FPS *' }} | Select-Object -First 1 -ExpandProperty MainWindowTitle"
            )) {
                if let Some(v) = s.trim().strip_prefix("FPS ").and_then(|v| v.parse::<f64>().ok()) {
                    propios.push(v);
                }
            }
        }
        let finalized = Instant::now();
        while LAST.lock().unwrap().is_none() && finalized.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let r = match LAST.lock().unwrap().clone() {
            Some(Ok(r)) => r,
            Some(Err(e)) => return Err(e),
            None => return Err("la medición no dejó resultado".into()),
        };
        if propios.len() < 5 {
            return Err(format!("no se pudo leer el contador de la escena ({} lecturas)", propios.len()));
        }
        let propio = propios.iter().sum::<f64>() / propios.len() as f64;
        let dif = (r.avg_fps - propio).abs() / propio * 100.0;
        let txt = format!(
            "PresentMon midió {:.1} FPS de media (1% bajo {:.1}, {} fotogramas en {:.1} s) y la escena contó {:.1} FPS: {:.1}% de diferencia",
            r.avg_fps, r.low1_fps, r.frames, r.seconds, propio, dif
        );
        if dif > 10.0 || (r.seconds - secs as f64).abs() > 2.0 {
            return Err(txt);
        }
        Ok(txt)
    })();
    // Segundo caso, solo informativo: empezar a escuchar con la "partida" ya abierta.
    let ya_abierto = if r.is_ok() && start("msedge.exe", "Edge ya abierto", 5).is_ok() {
        let t = Instant::now();
        while !status()["seen"].as_bool().unwrap_or(false) && t.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(500));
        }
        format!("con el juego ya abierto: {}", if status()["seen"].as_bool().unwrap_or(false) {
            format!("visto en {:.1} s", t.elapsed().as_secs_f64())
        } else {
            "NO se vio en 15 s".into()
        })
    } else {
        String::new()
    };
    let r = r.map(|t| format!("{t}. {ya_abierto}"));
    cancel();
    // Solo los procesos de Edge con el perfil de la prueba, no otros Edge que tengas abiertos.
    drop(edge_proc);
    let _ = crate::ps::run(&format!("{EDGE_PRUEBA} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }}"));
    match historial {
        Some(h) => {
            let _ = std::fs::write(results_file(), h);
        }
        None => {
            let _ = std::fs::remove_file(results_file());
        }
    }
    std::thread::sleep(Duration::from_secs(1));
    let _ = std::fs::remove_dir_all(&d);
    r
}

/// Prueba en la máquina desechable de GitHub: PresentMon arranca, su .exe no se puede cambiar mientras se
/// ejecuta, y al cancelar no queda ni el proceso ni la escucha de Windows.
#[cfg(test)]
pub(crate) fn prueba_arranque_y_parada() -> Result<String, String> {
    let sesion_activa = || {
        crate::ps::exec("logman.exe", &["query", "-ets"]).map(|s| s.contains(SESSION)).unwrap_or(false)
    };
    let vivo = || {
        crate::ps::run("@(Get-Process -Name 'PresentMon-2.6.1-x64' -ErrorAction SilentlyContinue).Count")
            .map(|s| s.trim() != "0")
            .unwrap_or(false)
    };
    let historial = std::fs::read(results_file()).ok();
    start("optimaizer-juego-que-no-existe.exe", "prueba de arranque y parada", SECONDS)?;
    let r = (|| -> Result<(), String> {
        std::thread::sleep(Duration::from_secs(4));
        if status()["state"] != "waiting" {
            return Err(format!("PresentMon no siguió escuchando: {}", status()["last"]));
        }
        if !vivo() || !sesion_activa() {
            return Err("PresentMon no creó su escucha de Windows".into());
        }
        let exe = dir().join(PM_FILE);
        if std::fs::OpenOptions::new().write(true).open(&exe).is_ok() {
            return Err("el .exe de PresentMon se podía modificar mientras se ejecutaba".into());
        }
        if std::fs::remove_file(&exe).is_ok() {
            return Err("el .exe de PresentMon se podía borrar mientras se ejecutaba".into());
        }
        Ok(())
    })();
    cancel();
    std::thread::sleep(Duration::from_secs(1));
    let restos = (vivo(), sesion_activa());
    if let Some(h) = historial {
        let _ = std::fs::write(results_file(), h);
    }
    r?;
    if restos.0 || restos.1 {
        return Err(format!("al cancelar quedaron restos: proceso {}, escucha {}", restos.0, restos.1));
    }
    Ok("arranca, su .exe queda protegido contra cambios y al cancelar no queda ni el proceso ni la escucha".into())
}

/// Qué ve PresentMon sin filtro durante 6 s, y qué procesos de Edge hay: para entender un fallo de la prueba.
#[cfg(test)]
fn diagnostico() -> String {
    let propio = CAP
        .lock()
        .unwrap()
        .as_ref()
        .map(|c| format!("cabecera recibida: {}", !c.feed.header.lock().unwrap().is_empty()))
        .unwrap_or_else(|| "sin medición".into());
    let consola = std::fs::read_to_string(dir().join("presentmon.log")).unwrap_or_default();
    let propio = format!("{propio}; consola de PresentMon: {:?}", consola.chars().take(400).collect::<String>());
    cancel();
    let Ok((pm, _lock)) = extract() else { return propio };
    let out = dir().join("diagnostico.csv");
    let salida = Command::new(&pm)
        .args(["--output_file"])
        .arg(&out)
        .args(["--timed", "6", "--terminate_after_timed", "--session_name", "OptimaizerDiag", "--stop_existing_session"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| {
            let t = format!("código {:?} · {} {}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(700).collect::<String>()
        })
        .unwrap_or_else(|e| e.to_string());
    let gpu = crate::ps::run("(Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join ', '").unwrap_or_default();
    let mut cuenta: std::collections::BTreeMap<String, usize> = Default::default();
    if let Ok(t) = std::fs::read_to_string(&out) {
        let mut l = t.lines();
        let h: Vec<&str> = l.next().unwrap_or("").split(',').collect();
        let (a, r, m) = (
            h.iter().position(|x| *x == "Application").unwrap_or(0),
            h.iter().position(|x| *x == "PresentRuntime").unwrap_or(0),
            h.iter().position(|x| *x == "PresentMode").unwrap_or(0),
        );
        for line in l {
            let f: Vec<&str> = line.split(',').collect();
            let k = format!("{}/{}/{}", f.get(a).unwrap_or(&""), f.get(r).unwrap_or(&""), f.get(m).unwrap_or(&""));
            *cuenta.entry(k).or_default() += 1;
        }
    }
    let edge = crate::ps::run("(Get-Process msedge -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.Id):$($_.MainWindowTitle)\" }) -join ' | '")
        .unwrap_or_default();
    format!("{propio}. Sin filtro, en 6 s: {cuenta:?}. Procesos de Edge: {}. Gráfica: {}. PresentMon dijo: {salida}", edge.trim(), gpu.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Solo con permiso en un PC con gráfica: `OPTIMAIZER_PRUEBA_FPS=este-pc` y Optimaizer como administrador.
    #[test]
    #[ignore]
    fn fps_con_escena_3d_en_este_pc() {
        if std::env::var("OPTIMAIZER_PRUEBA_FPS").as_deref() != Ok("este-pc") {
            eprintln!("Falta OPTIMAIZER_PRUEBA_FPS=este-pc: no se mide nada.");
            return;
        }
        match prueba_con_app_3d() {
            Ok(m) => println!("RESULTADO BIEN: {m}"),
            Err(e) => panic!("RESULTADO FALLO: {e}"),
        }
    }

    fn csv(rows: &[(&str, u32, &str, f64, f64)]) -> String {
        // Cabecera tal cual la escribe PresentMon 2.6.1 con las opciones de Optimaizer (con su BOM).
        let mut s = String::from("\u{feff}Application,ProcessID,SwapChainAddress,PresentRuntime,SyncInterval,PresentFlags,TimeInSeconds,MsBetweenSimulationStart,MsBetweenPresents,MsInPresentAPI,MsRenderPresentLatency,CPUStartQPCTimeInMs,MsBetweenAppStart,MsCPUBusy,MsCPUWait\n");
        for (a, p, sc, t, ms) in rows {
            // Mismo orden de columnas: MsBetweenPresents es la 9.ª y CPUStartQPCTimeInMs la 12.ª.
            s.push_str(&format!("{a},{p},{sc},DXGI,0,0,1.0,NA,{ms},0.2,0.0,{t},1.7,1.5,0.2\n"));
        }
        s
    }

    /// 100 fotogramas a 10 ms (100 FPS) y uno de 50 ms: media algo menor y el 1% bajo lo marca el lento.
    #[test]
    fn analyze_computes_average_and_one_percent_low() {
        let mut rows = vec![];
        let mut t = 1000.0;
        for i in 0..100 {
            let ms = if i == 50 { 50.0 } else { 10.0 };
            t += ms;
            rows.push(("Juego.exe", 7, "0xA", t, ms));
        }
        // Otro proceso y otra swap chain con pocos fotogramas: se ignoran.
        rows.push(("otro.exe", 8, "0xB", 1500.0, 1.0));
        rows.push(("juego.exe", 7, "0xC", 1500.0, 16.0));
        let r = analyze(&csv(&rows), "juego.exe", 1000.0, 1000.0 + 60_000.0).unwrap();
        assert_eq!(r.frames, 100);
        assert_eq!(r.avg_fps, 96.2); // 100 fotogramas en 1040 ms
        assert_eq!(r.low1_fps, 20.0); // el de 50 ms
        assert_eq!(r.seconds, 1.0);
    }

    #[test]
    fn no_gpu_diagnosis_without_gpu_telemetry() {
        let rows: Vec<_> = (0..200).map(|i| ("juego.exe", 7, "0xA", i as f64 * 10.0, 10.0)).collect();
        let base = csv(&rows);
        let unknown = base.lines().map(|line| {
            if line.contains("Application") { line.to_string() } else {
                let mut cols: Vec<_> = line.split(',').map(str::to_string).collect();
                let n = cols.len();
                cols[n - 2] = "1".into();
                cols[n - 1] = "9".into();
                cols.join(",")
            }
        }).collect::<Vec<_>>().join("\n");
        assert!(analyze(&unknown, "juego.exe", 0.0, 2000.0).unwrap().bound.is_empty());
    }

    #[test]
    fn analyze_only_counts_the_window_and_needs_enough_frames() {
        let rows: Vec<_> = (0..200).map(|i| ("juego.exe", 7, "0xA", i as f64 * 10.0, 10.0)).collect();
        let r = analyze(&csv(&rows), "juego.exe", 500.0, 1500.0).unwrap();
        assert_eq!(r.frames, 100);
        assert!(analyze(&csv(&rows), "juego.exe", 500.0, 600.0).is_err(), "10 fotogramas no bastan");
        assert!(analyze("cabecera,rara\n", "juego.exe", 0.0, 1.0).is_err());
    }

    /// La salida en directo: se ignora lo previo a la cabecera, se nota el primer fotograma y solo se
    /// guardan los fotogramas desde que se pulsa la tecla.
    #[test]
    fn feed_keeps_only_frames_after_the_key() {
        let feed = Arc::new(Feed::default());
        feed.from_bits.store(1500f64.to_bits(), Ordering::SeqCst);
        let out = "Started recording.\nApplication,ProcessID,SwapChainAddress,CPUStartQPCTimeInMs,MsBetweenPresents\n\
                   j.exe,1,0xA,1000.0,5\nj.exe,1,0xA,1500.0,5\nj.exe,1,0xA,2000.0,5\n";
        read_feed(out.as_bytes(), feed.clone());
        assert!(feed.seen.load(Ordering::SeqCst));
        assert!(feed.header.lock().unwrap().starts_with("Application,"));
        assert_eq!(feed.rows.lock().unwrap().len(), 2);
        let nada = Arc::new(Feed::default());
        read_feed("Started recording.\n".as_bytes(), nada.clone());
        assert!(!nada.seen.load(Ordering::SeqCst), "sin cabecera ni fotogramas no hay nada visto");
        let messages = Arc::new(Feed::default());
        read_feed("Application,CPUStartQPCTimeInMs,MsBetweenPresents\nWaiting for process\nmsedge.exe,NA,NA\n".as_bytes(), messages.clone());
        assert!(!messages.seen.load(Ordering::SeqCst), "status messages must not make a capture ready");
    }

    #[test]
    fn incomplete_capture_is_not_accepted_as_a_full_measurement() {
        let rows: Vec<_> = (0..200).map(|i| ("juego.exe", 7, "0xA", i as f64 * 10.0, 10.0)).collect();
        let partial = analyze(&csv(&rows), "juego.exe", 0.0, 20_000.0).unwrap();
        assert!(validate_coverage(partial, 20).is_err(), "two seconds of frames cannot represent a twenty-second capture");
        let complete = analyze(&csv(&rows), "juego.exe", 0.0, 2000.0).unwrap();
        assert!(validate_coverage(complete, 2).is_ok());
    }

    #[test]
    fn game_names_are_checked() {
        assert_eq!(valid_exe(" VALORANT.exe ").unwrap(), "valorant.exe");
        for bad in ["", "juego", r"C:\juego.exe", "../a.exe", "a\".exe"] {
            assert!(valid_exe(bad).is_err(), "{bad}");
        }
    }

    /// El PresentMon que va dentro es exactamente el de Intel (huella publicada en GitHub).
    #[test]
    fn bundled_presentmon_is_intels() {
        assert_eq!(PM_BYTES.len(), 980_320);
        let out = Command::new("certutil.exe")
            .args(["-hashfile"])
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/presentmon").join(PM_FILE))
            .arg("SHA256")
            .output()
            .unwrap();
        let s = String::from_utf8_lossy(&out.stdout).to_lowercase().replace(' ', "");
        assert!(s.contains("809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a"), "{s}");
    }
}
