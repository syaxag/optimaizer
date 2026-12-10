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
use std::sync::Mutex;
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
}

enum Phase {
    /// Escuchando; el juego aún no ha dibujado nada o no pulsaste la tecla.
    Waiting,
    /// Midiendo desde este instante (ms del contador de Windows, igual que la columna CPUStartQPCTime).
    Recording { from_ms: f64, since: Instant },
}

struct Capture {
    exe: String,
    child: Child,
    /// Mientras se mide, el .exe de PresentMon queda abierto sin permiso de escritura ni borrado: nadie puede
    /// cambiarlo entre la comprobación y el arranque (Optimaizer lo ejecuta como administrador).
    _lock: File,
    pm: PathBuf,
    csv: PathBuf,
    started: Instant,
    phase: Phase,
    hotkey_thread: u32,
    seconds: u64,
}

static CAP: Mutex<Option<Capture>> = Mutex::new(None);
/// Resultado o error de la última medición, para que la interfaz lo recoja.
static LAST: Mutex<Option<Result<FpsResult, String>>> = Mutex::new(None);

fn dir() -> PathBuf {
    crate::tweaks::data_dir().join("presentmon")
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
    let p = d.join(PM_FILE);
    if std::fs::read(&p).map(|b| b != PM_BYTES).unwrap_or(true) {
        std::fs::write(&p, PM_BYTES).map_err(|e| format!("No se pudo preparar PresentMon: {e}"))?;
    }
    const FILE_SHARE_READ: u32 = 1;
    let mut lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&p)
        .map_err(|e| format!("PresentMon está en uso por otro programa: {e}"))?;
    let mut now = Vec::with_capacity(PM_BYTES.len());
    std::io::Read::read_to_end(&mut lock, &mut now).map_err(|e| e.to_string())?;
    if now != PM_BYTES {
        return Err("La copia de PresentMon no coincide con la de Optimaizer; no se ejecuta.".into());
    }
    Ok((p, lock))
}

fn valid_exe(exe: &str) -> Result<String, String> {
    let exe = exe.trim().to_lowercase();
    if !exe.ends_with(".exe") || exe.len() < 5 || exe.contains(['\\', '/', '"', ':']) || exe.contains("..") {
        return Err("Nombre de juego inválido: debe ser el nombre del .exe, por ejemplo valorant.exe".into());
    }
    Ok(exe)
}

/// Empieza a escuchar los fotogramas de `exe`. `seconds` es lo que dura la medición tras la tecla.
pub fn start(exe: &str, seconds: u64) -> Result<(), String> {
    let exe = valid_exe(exe)?;
    cancel();
    *LAST.lock().unwrap() = None;
    let (pm, lock) = extract()?;
    let csv = dir().join("medicion.csv");
    let _ = std::fs::remove_file(&csv);
    let child = Command::new(&pm)
        .args(["--process_name", &exe, "--output_file"])
        .arg(&csv)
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
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("No se pudo abrir PresentMon: {e}"))?;
    let hotkey_thread = spawn_hotkey();
    *CAP.lock().unwrap() = Some(Capture {
        exe,
        child,
        _lock: lock,
        pm,
        csv,
        started: Instant::now(),
        phase: Phase::Waiting,
        hotkey_thread,
        seconds,
    });
    std::thread::spawn(supervise);
    Ok(())
}

/// Hilo de la tecla Ctrl+Mayús+F10: devuelve su id para poder cerrarlo.
fn spawn_hotkey() -> u32 {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        const MOD_CONTROL: u32 = 0x2;
        const MOD_SHIFT: u32 = 0x4;
        const MOD_NOREPEAT: u32 = 0x4000;
        const VK_F10: u32 = 0x79;
        const WM_HOTKEY: u32 = 0x0312;
        let _ = tx.send(GetCurrentThreadId());
        let ok = RegisterHotKey(std::ptr::null_mut(), 1, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_F10) != 0;
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let _ = mark();
            }
        }
        if ok {
            UnregisterHotKey(std::ptr::null_mut(), 1);
        }
    });
    rx.recv_timeout(Duration::from_secs(2)).unwrap_or(0)
}

/// Empieza los 60 s de medición (la tecla, o el botón de la ventana).
pub fn mark() -> Result<(), String> {
    let mut g = CAP.lock().unwrap();
    let c = g.as_mut().ok_or("No hay ninguna medición preparada")?;
    if let Phase::Waiting = c.phase {
        c.phase = Phase::Recording { from_ms: qpc_ms(), since: Instant::now() };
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
            let mut err = String::new();
            if let Some(mut e) = c.child.stderr.take() {
                let _ = std::io::Read::read_to_string(&mut e, &mut err);
            }
            let msg = if crate::win::is_admin() {
                format!("PresentMon se cerró ({status}). {}", err.lines().next().unwrap_or("").trim())
            } else {
                "Medir los FPS de un juego necesita Optimaizer abierto como administrador.".into()
            };
            let c = g.take().unwrap();
            drop(g);
            close(c, false);
            *LAST.lock().unwrap() = Some(Err(msg));
            return;
        }
        match c.phase {
            Phase::Recording { since, .. } if since.elapsed() >= Duration::from_secs(c.seconds) => {
                let c = g.take().unwrap();
                drop(g);
                finish(c);
                return;
            }
            Phase::Waiting if c.started.elapsed() > MAX_WAIT => {
                let c = g.take().unwrap();
                drop(g);
                close(c, false);
                *LAST.lock().unwrap() =
                    Some(Err("Se canceló la medición: pasaron 30 minutos sin pulsar Ctrl+Mayús+F10.".into()));
                return;
            }
            _ => {}
        }
    }
}

/// Para PresentMon (cerrando bien su escucha de Windows) y la tecla.
fn close(mut c: Capture, beep_end: bool) {
    const WM_QUIT: u32 = 0x0012;
    unsafe {
        PostThreadMessageW(c.hotkey_thread, WM_QUIT, 0, 0);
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
    if beep_end {
        beep(2);
    }
}

fn finish(c: Capture) {
    let from = match c.phase {
        Phase::Recording { from_ms, .. } => from_ms,
        Phase::Waiting => 0.0,
    };
    let (exe, csv, secs) = (c.exe.clone(), c.csv.clone(), c.seconds);
    close(c, true);
    let r = std::fs::read_to_string(&csv)
        .map_err(|_| format!("PresentMon no vio ningún fotograma de {exe}. ¿Estaba abierto el juego?"))
        .and_then(|text| analyze(&text, &exe, from, from + secs as f64 * 1000.0))
        .map(|mut r| {
            r.applied = crate::tweaks::applied_ids().len();
            r
        });
    if let Ok(r) = &r {
        save(r.clone());
    }
    let _ = std::fs::remove_file(&csv);
    *LAST.lock().unwrap() = Some(r);
}

/// Calcula los FPS de la medición a partir del CSV de PresentMon. Toma la cadena de dibujo (swap chain)
/// con más fotogramas en la ventana [from_ms, to_ms): la del juego, no la de un menú o un overlay.
pub fn analyze(csv: &str, exe: &str, from_ms: f64, to_ms: f64) -> Result<FpsResult, String> {
    let mut lines = csv.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").split(',').map(str::trim).collect();
    let col = |name: &str| header.iter().position(|h| h.eq_ignore_ascii_case(name));
    let (Some(app), Some(pid), Some(sc), Some(t), Some(ft)) = (
        col("Application"),
        col("ProcessID"),
        col("SwapChainAddress"),
        col("CPUStartQPCTime"),
        col("MsBetweenPresents"),
    ) else {
        return Err("PresentMon no escribió las columnas esperadas".into());
    };
    let mut groups: std::collections::HashMap<(String, String), Vec<(f64, f64)>> = Default::default();
    for line in lines {
        let f: Vec<&str> = line.split(',').collect();
        let get = |i: usize| f.get(i).map(|s| s.trim()).unwrap_or("");
        if !get(app).eq_ignore_ascii_case(exe) {
            continue;
        }
        let (Ok(at), Ok(ms)) = (get(t).parse::<f64>(), get(ft).parse::<f64>()) else { continue };
        if at >= from_ms && at < to_ms && ms > 0.0 && ms < 5000.0 {
            groups.entry((get(pid).to_string(), get(sc).to_string())).or_default().push((at, ms));
        }
    }
    let frames = groups.into_values().max_by_key(|v| v.len()).unwrap_or_default();
    if frames.len() < 60 {
        return Err(format!(
            "Solo se vieron {} fotogramas de {exe} en la medición. ¿Estaba el juego abierto y en partida?",
            frames.len()
        ));
    }
    let total: f64 = frames.iter().map(|f| f.1).sum();
    let mut ms: Vec<f64> = frames.iter().map(|f| f.1).collect();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // Percentil 99: con 100 fotogramas, el más lento.
    let p99 = ms[((ms.len() as f64 * 0.99) as usize).min(ms.len() - 1)];
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    Ok(FpsResult {
        exe: exe.to_string(),
        at,
        avg_fps: (1000.0 * frames.len() as f64 / total * 10.0).round() / 10.0,
        low1_fps: (1000.0 / p99 * 10.0).round() / 10.0,
        frames: frames.len(),
        seconds: (total / 100.0).round() / 10.0,
        applied: 0,
    })
}

/// Cancela la medición en curso, sin resultado.
pub fn cancel() {
    let c = CAP.lock().unwrap().take();
    if let Some(c) = c {
        let csv = c.csv.clone();
        close(c, false);
        let _ = std::fs::remove_file(csv);
    }
}

pub fn status() -> Value {
    let g = CAP.lock().unwrap();
    let last = LAST.lock().unwrap().clone();
    let (state, exe, seen, left) = match g.as_ref() {
        None => ("idle", String::new(), false, 0),
        Some(c) => {
            // ¿El juego ya dibuja? En cuanto PresentMon ve un fotograma suyo, el CSV tiene una segunda línea.
            let seen = has_frames(&c.csv);
            match c.phase {
                Phase::Waiting => ("waiting", c.exe.clone(), seen, 0),
                Phase::Recording { since, .. } => {
                    ("recording", c.exe.clone(), seen, c.seconds.saturating_sub(since.elapsed().as_secs()))
                }
            }
        }
    };
    serde_json::json!({
        "state": state, "exe": exe, "seen": seen, "seconds_left": left,
        "last": match last { Some(Ok(r)) => serde_json::json!({ "ok": r }), Some(Err(e)) => serde_json::json!({ "error": e }), None => Value::Null },
        "history": history(),
    })
}

fn has_frames(csv: &std::path::Path) -> bool {
    let mut buf = [0u8; 4096];
    let n = File::open(csv).and_then(|mut f| std::io::Read::read(&mut f, &mut buf)).unwrap_or(0);
    buf[..n].iter().filter(|&&b| b == b'\n').count() >= 2
}

pub fn history() -> Vec<FpsResult> {
    std::fs::read_to_string(results_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(r: FpsResult) {
    let mut h = history();
    h.push(r);
    // Las 10 últimas de cada juego.
    let mut keep = vec![];
    for r in h.iter().rev() {
        if keep.iter().filter(|k: &&FpsResult| k.exe == r.exe).count() < 10 {
            keep.push(r.clone());
        }
    }
    keep.reverse();
    if let Ok(s) = serde_json::to_string_pretty(&keep) {
        let _ = std::fs::write(results_file(), s);
    }
}

/// Borra las mediciones de un juego.
pub fn forget(exe: &str) {
    let h: Vec<FpsResult> = history().into_iter().filter(|r| !r.exe.eq_ignore_ascii_case(exe)).collect();
    if let Ok(s) = serde_json::to_string_pretty(&h) {
        let _ = std::fs::write(results_file(), s);
    }
}

/// Prueba con gráfica real (en tu PC, con tu permiso; la máquina de GitHub no tiene gráfica que PresentMon
/// pueda leer): mide una ventana de Edge con una escena WebGL que cuenta sus propios FPS y los escribe en el
/// título, y compara los dos números. Solo lee: no cambia nada. Usa un perfil de Edge aparte y solo cierra
/// esa ventana; tu historial de mediciones queda como estaba.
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
    start("msedge.exe", secs)?; // como en el uso real: primero se escucha, luego se abre la "partida"
    let url = format!("file:///{}", html.to_string_lossy().replace('\\', "/"));
    let profile = d.join("perfil");
    let mut edge_proc = Command::new(edge)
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
                "$p={}; (Get-CimInstance Win32_Process -Filter \"Name='msedge.exe'\" | Where-Object {{ $_.ProcessId -eq $p -or $_.ParentProcessId -eq $p }} | \
                 ForEach-Object {{ Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }} | Where-Object {{ $_.MainWindowTitle -like 'FPS *' }} | Select-Object -First 1).MainWindowTitle",
                edge_proc.id()
            )) {
                if let Some(v) = s.trim().strip_prefix("FPS ").and_then(|v| v.parse::<f64>().ok()) {
                    propios.push(v);
                }
            }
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
    cancel();
    // Solo la ventana de la prueba (su proceso y los que cuelgan de él), no otros Edge que tengas abiertos.
    let _ = Command::new("taskkill.exe")
        .args(["/F", "/T", "/PID", &edge_proc.id().to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let _ = edge_proc.wait();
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
    start("optimaizer-juego-que-no-existe.exe", SECONDS)?;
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
    let csv = CAP.lock().unwrap().as_ref().map(|c| c.csv.clone());
    let propio = csv
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| format!("CSV propio: {} líneas", t.lines().count()))
        .unwrap_or_else(|| "CSV propio: no existe".into());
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
        let mut s = String::from("Application,ProcessID,SwapChainAddress,PresentRuntime,CPUStartQPCTime,MsBetweenPresents\n");
        for (a, p, sc, t, ms) in rows {
            s.push_str(&format!("{a},{p},{sc},DXGI,{t},{ms}\n"));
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
    fn analyze_only_counts_the_window_and_needs_enough_frames() {
        let rows: Vec<_> = (0..200).map(|i| ("juego.exe", 7, "0xA", i as f64 * 10.0, 10.0)).collect();
        let r = analyze(&csv(&rows), "juego.exe", 500.0, 1500.0).unwrap();
        assert_eq!(r.frames, 100);
        assert!(analyze(&csv(&rows), "juego.exe", 500.0, 600.0).is_err(), "10 fotogramas no bastan");
        assert!(analyze("cabecera,rara\n", "juego.exe", 0.0, 1.0).is_err());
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
