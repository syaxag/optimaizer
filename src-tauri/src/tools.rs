//! Herramientas de mantenimiento y reparación, y desinstalación de apps preinstaladas.

use serde::Serialize;
use serde_json::Value;

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use winreg::enums::*;
use winreg::RegKey;

use crate::{ps, win};

#[derive(Clone)]
pub struct Tool {
    pub id: &'static str,
    /// diag = comprobar, mant = mantenimiento, apps = programas, rep = reparar
    pub group: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub what: &'static str,
    pub what_en: &'static str,
    pub when: &'static str,
    pub when_en: &'static str,
    pub duration: &'static str,
    pub duration_en: &'static str,
    pub reboot: bool,
    pub admin: bool,
}

/// A la interfaz le llegan `name`, `what`, `when` y `duration` ya en el idioma elegido.
impl Serialize for Tool {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let en = crate::i18n::en();
        let pick = |es: &'static str, en_text: &'static str| if en { en_text } else { es };
        let mut st = s.serialize_struct("Tool", 8)?;
        st.serialize_field("id", self.id)?;
        st.serialize_field("group", self.group)?;
        st.serialize_field("name", pick(self.name, self.name_en))?;
        st.serialize_field("what", pick(self.what, self.what_en))?;
        st.serialize_field("when", pick(self.when, self.when_en))?;
        st.serialize_field("duration", pick(self.duration, self.duration_en))?;
        st.serialize_field("reboot", &self.reboot)?;
        st.serialize_field("admin", &self.admin)?;
        st.end()
    }
}

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "latency",
        group: "diag",
        name: "Test de ping y estabilidad",
        name_en: "Ping and stability test",
        what: "Envía 20 pings a Cloudflare (1.1.1.1) y Google (8.8.8.8) y mide la media, la variación (jitter) y los paquetes perdidos. No cambia nada.",
        what_en: "Sends 20 pings to Cloudflare (1.1.1.1) and Google (8.8.8.8) and measures the average, the variation (jitter) and lost packets. Changes nothing.",
        when: "Si notas lag, tirones de red o 'rubber banding' en partidas online.",
        when_en: "If you notice lag, network stutters or 'rubber banding' in online matches.",
        duration: "~10 s",
        duration_en: "~10 s",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "disk_health",
        group: "diag",
        name: "Salud de los discos",
        name_en: "Disk health",
        what: "Lee el estado que reporta cada disco (sano, con avisos o con fallos), su desgaste y su temperatura. No cambia nada.",
        what_en: "Reads the status each disk reports (healthy, with warnings or failing), its wear and its temperature. Changes nothing.",
        when: "Si el PC va a tirones al cargar, hace ruidos o quieres saber cuánta vida le queda al SSD.",
        when_en: "If your PC stutters while loading, makes noises, or you want to know how much life your SSD has left.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "battery_report",
        group: "diag",
        name: "Informe de batería (portátiles)",
        name_en: "Battery report (laptops)",
        what: "Genera el informe oficial de Windows con la capacidad original de la batería, la actual y su historial de uso.",
        what_en: "Creates the official Windows report with the battery's original capacity, its current capacity and its usage history.",
        when: "Si la batería dura menos que antes o vas a comprar un portátil de segunda mano.",
        when_en: "If the battery lasts less than before or you're buying a used laptop.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "winget_upgrade",
        group: "apps",
        name: "Actualizar todas tus apps",
        name_en: "Update all your apps",
        what: "Usa winget, el gestor oficial de Microsoft, para actualizar de una vez los programas instalados (navegadores, Discord, Steam, 7-Zip…). Las apps abiertas pueden cerrarse para actualizarse.",
        what_en: "Uses winget, Microsoft's official package manager, to update your installed programs in one go (browsers, Discord, Steam, 7-Zip…). Open apps may close to update.",
        when: "Una vez al mes. Cierra tus juegos antes.",
        when_en: "Once a month. Close your games first.",
        duration: "2–20 min",
        duration_en: "2–20 min",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "store_reset",
        group: "apps",
        name: "Reparar Microsoft Store",
        name_en: "Repair Microsoft Store",
        what: "Vacía la caché de la Tienda de Microsoft / Xbox app.",
        what_en: "Clears the cache of the Microsoft Store / Xbox app.",
        when: "Si la Store o Game Pass no descargan o se quedan atascados.",
        when_en: "If the Store or Game Pass won't download or gets stuck.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "trim",
        group: "mant",
        name: "Optimizar SSD (TRIM)",
        name_en: "Optimize SSD (TRIM)",
        what: "Le dice al SSD qué bloques ya no se usan para que escriba más rápido. En discos duros (HDD) se omite.",
        what_en: "Tells the SSD which blocks are no longer in use so it writes faster. Hard drives (HDD) are skipped.",
        when: "Una vez al mes, o si notas el disco más lento que antes.",
        when_en: "Once a month, or if your disk feels slower than before.",
        duration: "1–2 min",
        duration_en: "1–2 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "component_cleanup",
        group: "mant",
        name: "Limpiar restos de actualizaciones",
        name_en: "Clean up update leftovers",
        what: "Elimina versiones antiguas de componentes de Windows que quedan tras las actualizaciones (WinSxS). Suele liberar varios GB.",
        what_en: "Removes old versions of Windows components left behind by updates (WinSxS). It often frees several GB.",
        when: "Después de una actualización grande de Windows.",
        when_en: "After a big Windows update.",
        duration: "5–15 min",
        duration_en: "5–15 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "sfc",
        group: "rep",
        name: "Reparar archivos de Windows (SFC)",
        name_en: "Repair Windows files (SFC)",
        what: "Revisa todos los archivos del sistema y reemplaza los dañados por copias buenas.",
        what_en: "Checks all system files and replaces damaged ones with good copies.",
        when: "Si tienes cierres inesperados, pantallazos azules o algo de Windows no abre.",
        when_en: "If you get unexpected crashes, blue screens, or something in Windows won't open.",
        duration: "5–20 min",
        duration_en: "5–20 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "dism",
        group: "rep",
        name: "Reparar imagen de Windows (DISM)",
        name_en: "Repair Windows image (DISM)",
        what: "Descarga de Windows Update las piezas buenas para reparar la base del sistema. Úsalo antes de SFC si SFC no pudo arreglar algo.",
        what_en: "Downloads good parts from Windows Update to repair the base of the system. Use it before SFC if SFC couldn't fix something.",
        when: "Cuando SFC dice que encontró errores que no pudo reparar.",
        when_en: "When SFC says it found errors it couldn't repair.",
        duration: "10–30 min",
        duration_en: "10–30 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "dns_flush",
        group: "mant",
        name: "Vaciar caché DNS",
        name_en: "Clear DNS cache",
        what: "Borra las direcciones de webs y servidores que Windows tiene guardadas; las vuelve a pedir al conectarse.",
        what_en: "Deletes the website and server addresses Windows has stored; it asks for them again when connecting.",
        when: "Si una web o un juego no conecta después de cambiar de DNS o de router.",
        when_en: "If a website or game won't connect after changing DNS or router.",
        duration: "Al instante",
        duration_en: "Instant",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "net_reset",
        group: "rep",
        name: "Reiniciar la red",
        name_en: "Reset network",
        what: "Restablece Winsock y la pila TCP/IP a valores de fábrica. Borra también la IP y el DNS fijos si los habías puesto a mano.",
        what_en: "Resets Winsock and the TCP/IP stack to factory defaults. It also clears any static IP and DNS you had set by hand.",
        when: "Si internet va raro, no carga páginas o los juegos no conectan y el router está bien.",
        when_en: "If the internet acts up, pages won't load or games won't connect and the router is fine.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: true,
        admin: true,
    },
    Tool {
        id: "restore_ui",
        group: "rep",
        name: "Abrir Restaurar sistema",
        name_en: "Open System Restore",
        what: "Abre la herramienta de Windows para volver a un punto de restauración anterior.",
        what_en: "Opens the Windows tool to go back to an earlier restore point.",
        when: "Si algo dejó de funcionar y quieres volver atrás todo el equipo.",
        when_en: "If something stopped working and you want to roll back the whole PC.",
        duration: "—",
        duration_en: "—",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "crash_analyzer",
        group: "diag",
        name: "Analizar cierres y pantallazos",
        name_en: "Analyze crashes and BSODs",
        what: "Revisa los últimos 14 días del registro de Windows buscando reinicios del driver de la gráfica (TDR), errores de hardware (WHEA), apagones forzados y cierres de juegos.",
        what_en: "Scans the last 14 days of the Windows Event Log for graphics driver resets (TDR), hardware errors (WHEA), sudden power losses and game crashes.",
        when: "Si un juego se cierra solo, la pantalla se pone negra un segundo o tuviste un pantallazo azul.",
        when_en: "If a game closes by itself, the screen goes black for a second, or you had a blue screen.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "net_route_check",
        group: "diag",
        name: "Red local vs. operadora",
        name_en: "Home network vs. ISP check",
        what: "Comprueba si tu cable Ethernet está limitado a 100 Mbps y compara el ping a tu router frente a Internet para saber si el lag está en tu casa o en tu compañía.",
        what_en: "Checks if your Ethernet cable is capped at 100 Mbps and compares ping to your router vs. the Internet to tell whether lag is at home or with your ISP.",
        when: "Si tienes subidas de ping, microcortes o descargas más lentas de lo contratado.",
        when_en: "If you get ping spikes, micro-disconnects or slower downloads than your plan.",
        duration: "~8 s",
        duration_en: "~8 s",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "audio_check",
        group: "diag",
        name: "Comprobar audio competitivo",
        name_en: "Check competitive audio",
        what: "Detecta si tus cascos inalámbricos o Bluetooth están en modo telefónico 'Hands-Free' (sonido mono con mucha latencia) y muestra tus salidas de sonido activas.",
        what_en: "Detects if your wireless or Bluetooth headset is in 'Hands-Free' phone mode (high-latency mono sound) and lists your active audio outputs.",
        when: "Si el sonido del juego se oye enlatado al abrir Discord o notas retraso en los disparos.",
        when_en: "If game audio sounds muffled when opening Discord or gunshots feel delayed.",
        duration: "Al instante",
        duration_en: "Instant",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "game_runtimes",
        group: "apps",
        name: "Librerías de juegos (VC++ y DirectX)",
        name_en: "Game runtimes (VC++ & DirectX)",
        what: "Verifica Microsoft Visual C++ 2015–2022 (64 y 32 bits) y DirectX; si falta alguna pieza, la instala desde el repositorio oficial de Microsoft con winget.",
        what_en: "Checks Microsoft Visual C++ 2015–2022 (64-bit & 32-bit) and DirectX; if anything is missing, installs it from Microsoft's official repository via winget.",
        when: "Tras formatear el PC o si un juego no abre por errores tipo 'Falta VCRUNTIME140.dll' o 'XINPUT1_3.dll'.",
        when_en: "After formatting your PC or if a game won't start with 'VCRUNTIME140.dll' or 'XINPUT1_3.dll missing' errors.",
        duration: "Segundos–2 min",
        duration_en: "Seconds–2 min",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "anticheat_doctor",
        group: "rep",
        name: "Estado de Antitrampas y Xbox",
        name_en: "Anti-cheat & Xbox Services status",
        what: "Revisa Riot Vanguard, Easy Anti-Cheat, BattlEye y Xbox Gaming Services, además de TPM 2.0 y Secure Boot, para detectar qué impide abrir un juego competitivo.",
        what_en: "Checks Riot Vanguard, Easy Anti-Cheat, BattlEye and Xbox Gaming Services, plus TPM 2.0 and Secure Boot, to spot what blocks a competitive game from launching.",
        when: "Si Valorant, Fortnite, Apex, Call of Duty o Game Pass dan error al iniciar.",
        when_en: "If Valorant, Fortnite, Apex, Call of Duty or Game Pass fail on launch.",
        duration: "Segundos",
        duration_en: "Seconds",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "gpu_stack_reset",
        group: "rep",
        name: "Reiniciar driver de gráfica",
        name_en: "Restart graphics driver",
        what: "Reinicia en caliente el adaptador gráfico de Windows (PnP) y el escritorio sin cerrar tus programas. La pantalla parpadeará un par de segundos.",
        what_en: "Live-restarts the Windows graphics adapter (PnP) and desktop compositor without closing your apps. The screen will blink for a couple of seconds.",
        when: "Si tras salir de un juego el escritorio queda a tirones, el HDR se ve lavado o un monitor no despierta.",
        when_en: "If the desktop stutters after exiting a game, HDR looks washed out, or a monitor won't wake up.",
        duration: "~5 s",
        duration_en: "~5 s",
        reboot: false,
        admin: true,
    },
];

/// Resultado que la interfaz muestra en una ventana emergente.
#[derive(Serialize)]
pub struct ToolResult {
    /// ok, warn o bad: colorea la ventana
    pub level: &'static str,
    pub summary: String,
    /// Filas "etiqueta → valor" con el detalle
    pub rows: Vec<(String, String)>,
    pub note: String,
}

impl ToolResult {
    fn ok(summary: impl Into<String>) -> Self {
        ToolResult { level: "ok", summary: summary.into(), rows: vec![], note: String::new() }
    }
}

static BUSY: Mutex<()> = Mutex::new(());
pub fn is_busy() -> bool { BUSY.try_lock().is_err() }


/// Arranca un programa y espera como máximo `mins` minutos. Devuelve (código, salida decodificada).
fn run_timed(program: &str, args: &[&str], mins: u64) -> Result<(i32, String), String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|e| trf!("No se pudo iniciar {program}: {e}", "Couldn't start {program}: {e}"))?;
    let t_out = read_pipe(child.stdout.take().ok_or("stdout")?);
    let t_err = read_pipe(child.stderr.take().ok_or("stderr")?);
    let deadline = Instant::now() + Duration::from_secs(mins * 60);
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(trf!("Se canceló: tardó más de {mins} minutos.", "Canceled: it took more than {mins} minutes."));
        }
        std::thread::sleep(Duration::from_millis(400));
    };
    let mut bytes = collect(&t_out);
    bytes.extend(collect(&t_err));
    Ok((status.code().unwrap_or(-1), win::decode_console(&bytes)))
}

enum SfcVerdict {
    Clean,
    Repaired,
    Unrepaired,
}

/// Lee el final de %SystemRoot%\Logs\CBS\CBS.log (solo la última pasada de SFC).
fn sfc_log_verdict() -> Option<SfcVerdict> {
    use std::io::{Seek, SeekFrom};
    let root = std::env::var("SystemRoot").ok()?;
    let mut f = std::fs::File::open(format!("{root}\\Logs\\CBS\\CBS.log")).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(4 * 1024 * 1024))).ok()?;
    let mut bytes = vec![];
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let start = text.rfind("[SR] Beginning Verify and Repair transaction")?;
    let run = &text[start..];
    if !run.contains("[SR] Verify complete") && !run.contains("[SR] Repairing") {
        return None;
    }
    Some(if run.contains("Cannot repair member file") {
        SfcVerdict::Unrepaired
    } else if run.contains("Repairing corrupted file") || run.contains("Repaired file") {
        SfcVerdict::Repaired
    } else {
        SfcVerdict::Clean
    })
}

/// Lee una salida (stdout/stderr) en otro hilo. Se recoge con un límite de tiempo: si un proceso nieto heredó
/// la tubería (dismhost, un instalador), leer «hasta el final» podría no terminar nunca.
pub(crate) fn read_pipe<R: std::io::Read + Send + 'static>(mut r: R) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut b = vec![];
        let _ = r.read_to_end(&mut b);
        let _ = tx.send(b);
    });
    rx
}

pub(crate) fn collect(rx: &std::sync::mpsc::Receiver<Vec<u8>>) -> Vec<u8> {
    rx.recv_timeout(Duration::from_secs(5)).unwrap_or_default()
}

/// Abre un programa sin esperar a que termine.
fn launch(program: &str, args: &[&str]) -> Result<(), String> {
    Command::new(program).args(args).spawn().map(|_| ()).map_err(|e| trf!("No se pudo abrir {program}: {e}", "Couldn't open {program}: {e}"))
}

/// Si un servicio necesario está deshabilitado (Start=4), lo pasa a manual mientras dura `f` y luego lo deja como estaba.
fn with_service<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(format!(r"SYSTEM\CurrentControlSet\Services\{name}"), KEY_READ | KEY_WRITE).ok();
    let prev: Option<u32> = key.as_ref().and_then(|k| k.get_value("Start").ok());
    let changed = prev == Some(4) && key.as_ref().map(|k| k.set_value("Start", &3u32).is_ok()).unwrap_or(false);
    let r = f();
    if changed {
        let _ = ps::exec("sc.exe", &["stop", name]);
        if let Some(k) = key {
            let _ = k.set_value("Start", &4u32);
        }
    }
    r
}

pub fn run(id: &str) -> Result<ToolResult, String> {
    match id {
        "latency" => latency(),
        "disk_health" => disk_health(),
        "crash_analyzer" => crash_analyzer(),
        "net_route_check" => net_route_check(),
        "audio_check" => audio_check(),
        "game_runtimes" => game_runtimes(),
        "anticheat_doctor" => anticheat_doctor(),
        "gpu_stack_reset" => gpu_stack_reset(),
        _ => run_simple(id).map(ToolResult::ok),
    }
}

fn run_simple(id: &str) -> Result<String, String> {
    let needs_admin = TOOLS.iter().find(|t| t.id == id).map(|t| t.admin).unwrap_or(false);
    if needs_admin && !win::is_admin() {
        return Err(tr!(
            "Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.",
            "Administrator rights needed: close Optimaizer and reopen it with right-click → Run as administrator."
        ).into());
    }
    let _guard = BUSY.try_lock().map_err(|_| tr!("Ya hay otra herramienta en marcha. Espera a que termine.", "Another tool is already running. Wait for it to finish.").to_string())?;
    match id {
        "trim" => with_service("defragsvc", || {
            ps::run(
                "$r=@(); foreach($v in Get-Volume | Where-Object { $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and $_.FileSystem -eq 'NTFS' }) { \
                   try { Optimize-Volume -DriveLetter $v.DriveLetter -ReTrim -ErrorAction Stop; $r += \"$($v.DriveLetter)=1\" } \
                   catch { $r += \"$($v.DriveLetter)=0\" } }; $r -join ','",
            )
            .map(|s| trim_summary(s.lines().last().unwrap_or("")))
        }),
        "component_cleanup" => with_service("TrustedInstaller", || {
            let (code, out) = run_timed("dism.exe", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"], 45)?;
            if code == 0 { Ok(tr!("Restos de actualizaciones eliminados", "Update leftovers removed").into()) } else { Err(ps::last_lines(&out, 2)) }
        }),
        "sfc" => with_service("TrustedInstaller", || {
            let (code, out) = run_timed("sfc.exe", &["/scannow"], 45)?;
            let unrepaired = || -> Result<String, String> {
                // No es un «todo bien»: se muestra como aviso, no en verde.
                Err(tr!(
                    "Hay archivos dañados que SFC no pudo reparar: ejecuta 'Reparar imagen de Windows (DISM)' y luego SFC otra vez.",
                    "Some damaged files couldn't be repaired by SFC: run 'Repair Windows image (DISM)' and then SFC again."
                )
                .into())
            };
            let clean = || tr!("Sin errores: tus archivos de Windows están bien.", "No errors: your Windows files are fine.").to_string();
            let repaired = || tr!("Se encontraron archivos dañados y se repararon. Reinicia el equipo.", "Damaged files were found and repaired. Restart your PC.").to_string();
            // El registro CBS está siempre en inglés: sirve igual con Windows en cualquier idioma.
            match sfc_log_verdict() {
                Some(SfcVerdict::Unrepaired) => return unrepaired(),
                Some(SfcVerdict::Repaired) => return Ok(repaired()),
                Some(SfcVerdict::Clean) if code == 0 => return Ok(clean()),
                _ => {}
            }
            let o = out.to_lowercase();
            if o.contains("no pudo reparar") || o.contains("unable to fix") {
                unrepaired()
            } else if o.contains("no encontr") && o.contains("infracci") || o.contains("did not find any integrity") {
                Ok(clean())
            } else if o.contains("repar") && o.contains("correctamente") || o.contains("successfully repaired") {
                Ok(repaired())
            } else {
                // Respuesta que no se reconoce: se enseña tal cual, como aviso y no en verde.
                Err(ps::last_lines(&out, 2))
            }
        }),
        "dism" => with_service("TrustedInstaller", || {
            let (code, out) = run_timed("dism.exe", &["/Online", "/Cleanup-Image", "/RestoreHealth"], 60)?;
            if code == 0 {
                Ok(tr!("Imagen de Windows reparada. Ahora ejecuta 'Reparar archivos de Windows (SFC)'.", "Windows image repaired. Now run 'Repair Windows files (SFC)'.").into())
            } else { Err(ps::last_lines(&out, 2)) }
        }),
        "dns_flush" => crate::cleaner::flush_dns(),
        "net_reset" => {
            run_timed("netsh.exe", &["winsock", "reset"], 2)?;
            let _ = run_timed("netsh.exe", &["int", "ip", "reset"], 2);
            let _ = run_timed("ipconfig.exe", &["/flushdns"], 1);
            Ok(tr!("Red restablecida. Reinicia el equipo para terminar.", "Network reset. Restart your PC to finish.").into())
        }
        "battery_report" => battery_report(),
        "winget_upgrade" => winget_upgrade(),
        "display_settings" => launch("explorer.exe", &["ms-settings:display-advanced"]).map(|_| tr!("Abriendo Configuración → Pantalla avanzada…", "Opening Settings → Advanced display…").into()),
        "store_reset" => launch("wsreset.exe", &[]).map(|_| tr!("Vaciando la caché… la Store se abrirá sola cuando termine.", "Clearing the cache… the Store will open by itself when it's done.").into()),
        "restore_ui" => launch("rstrui.exe", &[]).map(|_| tr!("Abriendo Restaurar sistema…", "Opening System Restore…").into()),
        _ => Err(tr!("Herramienta desconocida", "Unknown tool").into()),
    }
}

/// Texto del TRIM a partir de lo que devuelve el script ("C=1,D=0": 1 = SSD optimizado, 0 = no es SSD).
fn trim_summary(out: &str) -> String {
    let parts: Vec<String> = out
        .split(',')
        .filter_map(|x| x.trim().split_once('='))
        .map(|(d, ok)| {
            if ok == "1" {
                tr!("{}: SSD optimizado", "{}: SSD optimized", d)
            } else {
                tr!("{}: no es SSD, se omite", "{}: not an SSD, skipped", d)
            }
        })
        .collect();
    if parts.is_empty() {
        tr!("No se encontraron unidades para optimizar", "No drives found to optimize").into()
    } else {
        parts.join(" · ")
    }
}

fn latency() -> Result<ToolResult, String> {
    let _guard = BUSY.try_lock().map_err(|_| tr!("Ya hay otra herramienta en marcha. Espera a que termine.", "Another tool is already running. Wait for it to finish.").to_string())?;
    let out = ps::run(
        "$r=@(); foreach($h in @('1.1.1.1','8.8.8.8')) { $p=New-Object System.Net.NetworkInformation.Ping; $t=@(); $lost=0; \
         for($i=0;$i -lt 20;$i++){ try { $x=$p.Send($h,1000); if($x.Status -eq 'Success'){ $t+=[int]$x.RoundtripTime } else { $lost++ } } catch { $lost++ }; Start-Sleep -Milliseconds 80 }; \
         $j=0; for($k=1;$k -lt $t.Count;$k++){ $j+=[math]::Abs($t[$k]-$t[$k-1]) }; if($t.Count -gt 1){ $j=$j/($t.Count-1) }; \
         $avg= if($t.Count){ ($t | Measure-Object -Average).Average } else { -1 }; \
         $r+=[pscustomobject]@{host=$h; avg=[math]::Round($avg,1); jitter=[math]::Round($j,1); loss=$lost*5} }; ConvertTo-Json @($r) -Compress",
    )?;
    let v: Value = serde_json::from_str(&out).map_err(|_| tr!("No se pudo medir la conexión", "Couldn't measure the connection").to_string())?;
    let mut rows = vec![];
    let (mut worst_j, mut worst_l, mut best) = (0.0f64, 0i64, f64::MAX);
    for r in v.as_array().cloned().unwrap_or_default() {
        let (avg, j, l) = (r["avg"].as_f64().unwrap_or(-1.0), r["jitter"].as_f64().unwrap_or(0.0), r["loss"].as_i64().unwrap_or(100));
        let host = match r["host"].as_str().unwrap_or("?") {
            "1.1.1.1" => "Cloudflare (1.1.1.1)",
            _ => "Google (8.8.8.8)",
        };
        if avg < 0.0 {
            rows.push((host.to_string(), tr!("Sin respuesta", "No response").to_string()));
            worst_l = 100;
            continue;
        }
        rows.push((host.to_string(), trf!("{avg:.0} ms · variación {j:.1} ms · {l}% perdidos", "{avg:.0} ms · variation {j:.1} ms · {l}% lost")));
        worst_j = worst_j.max(j);
        worst_l = worst_l.max(l);
        best = best.min(avg);
    }
    let (level, summary) = if worst_l >= 100 {
        ("bad", tr!("Sin conexión a internet o los pings están bloqueados.", "No internet connection, or pings are blocked."))
    } else if worst_l > 0 || worst_j > 10.0 {
        (
            "warn",
            tr!(
                "Conexión inestable: usa cable Ethernet si vas por Wi-Fi, cierra descargas y streams, y reinicia el router.",
                "Unstable connection: use an Ethernet cable if you're on Wi-Fi, close downloads and streams, and restart the router."
            ),
        )
    } else if best > 60.0 {
        ("warn", tr!("Conexión estable pero con ping alto: elige servidores de juego cercanos a tu región.", "Stable connection but high ping: pick game servers close to your region."))
    } else {
        ("ok", tr!("Conexión estable y rápida. Si hay lag en un juego, probablemente es el servidor.", "Stable and fast connection. If a game lags, it's probably the server."))
    };
    Ok(ToolResult {
        level,
        summary: summary.into(),
        rows,
        note: tr!(
            "Ping = tiempo de ida y vuelta. Variación (jitter) por encima de 10 ms o cualquier paquete perdido se nota como tirones en partidas online.",
            "Ping = round-trip time. Variation (jitter) above 10 ms or any lost packet shows up as stutters in online matches."
        )
        .into(),
    })
}

/// Lee estado, vida restante, temperatura y horas de cada disco.
/// NVMe: registro de salud del propio disco (Percentage Used, horas, datos escritos); el contador "Wear"
/// de Windows a menudo se queda en 0. SATA: atributos SMART (231 vida restante, 169/177/202/233 según
/// fabricante), emparejados con cada disco por horas encendido porque Windows recorta el modelo.
fn disk_health() -> Result<ToolResult, String> {
    let _guard = BUSY.try_lock().map_err(|_| tr!("Ya hay otra herramienta en marcha. Espera a que termine.", "Another tool is already running. Wait for it to finish.").to_string())?;
    let out = ps::run(
        r#"$smart=@()
try { foreach($f in Get-CimInstance -Namespace root\wmi -ClassName MSStorageDriver_FailurePredictData -ErrorAction Stop) {
  $b=$f.VendorSpecific; $a=@{}
  for($i=2; $i+11 -lt $b.Count; $i+=12) { $id=[int]$b[$i]; if($id -eq 0){ continue }
    $raw=[int64]0; for($k=0; $k -lt 6; $k++){ $raw+=[int64]$b[$i+5+$k] -shl (8*$k) }
    $a["$id"]=@{ v=[int]$b[$i+3]; raw=$raw } }
  $smart+=[pscustomobject]@{ key=($f.InstanceName -replace '[^A-Za-z0-9]',''); attrs=$a; used=$false } } } catch {}
$nv=$null
try { Add-Type -ErrorAction Stop -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class NvmeLog {
  [DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)] static extern IntPtr CreateFile(string n, uint a, uint s, IntPtr p, uint c, uint f, IntPtr t);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool DeviceIoControl(IntPtr h, uint code, byte[] i, int il, byte[] o, int ol, out int r, IntPtr ov);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  public static byte[] Smart(int disk) {
    IntPtr h = CreateFile(new string((char)92, 2) + "." + (char)92 + "PhysicalDrive" + disk, 0xC0000000, 3, IntPtr.Zero, 3, 0, IntPtr.Zero);
    if (h == new IntPtr(-1)) return null;
    try {
      byte[] q = new byte[8 + 40 + 512];
      BitConverter.GetBytes(50).CopyTo(q, 0);   // StorageDeviceProtocolSpecificProperty
      BitConverter.GetBytes(0).CopyTo(q, 4);    // PropertyStandardQuery
      BitConverter.GetBytes(3).CopyTo(q, 8);    // ProtocolTypeNvme
      BitConverter.GetBytes(2).CopyTo(q, 12);   // NVMeDataTypeLogPage
      BitConverter.GetBytes(2).CopyTo(q, 16);   // SMART / health log
      BitConverter.GetBytes(40).CopyTo(q, 24);  // ProtocolDataOffset
      BitConverter.GetBytes(512).CopyTo(q, 28); // ProtocolDataLength
      byte[] o = new byte[q.Length]; int r;
      if (!DeviceIoControl(h, 0x2D1400, q, q.Length, o, o.Length, out r, IntPtr.Zero)) return null;
      byte[] log = new byte[512]; Array.Copy(o, 48, log, 0, 512); return log;
    } finally { CloseHandle(h); }
  }
}
"@; $nv=$true } catch {}
$r=@()
foreach($d in Get-PhysicalDisk) {
  $o=[ordered]@{ name=$d.FriendlyName.Trim(); media=[string]$d.MediaType; bus=[string]$d.BusType; health=[string]$d.HealthStatus; size=[int64]$d.Size; temp=$null; hours=$null; life=$null; written=$null; src='' }
  $c=$null; try { $c=$d | Get-StorageReliabilityCounter -ErrorAction Stop; $o.temp=$c.Temperature; $o.hours=$c.PowerOnHours } catch {}
  if($o.bus -eq 'NVMe') {
    if($c -and $null -ne $c.Wear) { $o.life=100-[int]$c.Wear; $o.src='NVMe' }
    if($nv) { $l=[NvmeLog]::Smart([int]$d.DeviceId)
      if($l) { $o.life=100-[math]::Min(100,[int]$l[5]); $o.src='NVMe'
        $k=[int]$l[1]+256*[int]$l[2]; if($k -gt 273){ $o.temp=$k-273 }
        $o.written=[math]::Round([BitConverter]::ToUInt64($l,48)*512000/1e12,1)
        $o.hours=[int64][BitConverter]::ToUInt64($l,128) } } }
  else {
    # Windows recorta el modelo en SMART y no dice a que disco pertenece: se empareja por horas encendido y, si no, por modelo.
    $id=($o.name -replace '[^A-Za-z0-9]','')
    $m=@($smart | Where-Object { -not $_.used -and $o.hours -and $_.attrs.ContainsKey('9') -and [math]::Abs($_.attrs['9'].raw - $o.hours) -le 1 })
    if($m.Count -ne 1) { $m=@($smart | Where-Object { -not $_.used -and $_.key -match 'Prod(\w{6,})' -and $id.StartsWith(($_.key -replace '^.*?Prod','').Substring(0,[math]::Min(12,($_.key -replace '^.*?Prod','').Length))) }) }
    if($m.Count -eq 1 -or ($m.Count -gt 1 -and -not $o.hours)) { $s=$m[0]; $s.used=$true; $a=$s.attrs
      foreach($aid in @('231','169','202','233','177')) { if($a.ContainsKey($aid) -and $a[$aid].v -gt 0 -and $a[$aid].v -le 100) { $o.life=$a[$aid].v; $o.src="SMART $aid"; break } }
      if($a.ContainsKey('194')) { $t=[int]($a['194'].raw -band 0xFF); if($t -gt 0 -and $t -lt 120){ $o.temp=$t } }
      if($a.ContainsKey('9')) { $o.hours=$a['9'].raw }
      if($a.ContainsKey('241') -and $o.name -match 'KINGSTON') { $o.written=[math]::Round($a['241'].raw*1.073741824/1000,1) } } }
  $r+=[pscustomobject]$o }
ConvertTo-Json @($r) -Compress"#,
    )?;
    let v: Value = serde_json::from_str(&out).map_err(|_| tr!("No se pudo leer el estado de los discos", "Couldn't read the disk status").to_string())?;
    let mut rows = vec![];
    let mut level = "ok";
    let mut missing = false;
    for d in v.as_array().cloned().unwrap_or_default() {
        let gb = d["size"].as_i64().unwrap_or(0) as f64 / 1e9;
        let size = if gb >= 1000.0 { format!("{:.1} TB", gb / 1000.0) } else { format!("{gb:.0} GB") };
        let (bus, media) = (d["bus"].as_str().unwrap_or(""), d["media"].as_str().unwrap_or(""));
        let hdd = bus != "NVMe" && media == "HDD";
        let kind = match (bus, media) {
            ("NVMe", _) => "SSD NVMe",
            (_, "SSD") => "SSD SATA",
            (_, "HDD") => tr!("Disco duro", "Hard drive"),
            ("USB", _) => "USB",
            _ => tr!("Disco", "Disk"),
        };
        let mut parts = vec![];
        match d["health"].as_str().unwrap_or("") {
            "Healthy" => parts.push(tr!("Sano", "Healthy").to_string()),
            "Warning" => { level = "warn"; parts.push(tr!("CON AVISOS", "WITH WARNINGS").into()) }
            "Unhealthy" => { level = "bad"; parts.push(tr!("CON FALLOS", "FAILING").into()) }
            _ => parts.push(tr!("Estado desconocido", "Unknown status").into()),
        }
        match d["life"].as_i64() {
            Some(l) => {
                parts.push(trf!("vida restante {l}%", "{l}% life left"));
                if l <= 10 { level = "bad" } else if l <= 30 && level == "ok" { level = "warn" }
            }
            None if !hdd => missing = true,
            None => {}
        }
        if let Some(t) = d["temp"].as_i64().filter(|t| *t > 0 && *t < 120) {
            parts.push(format!("{t} °C"));
            if t >= 70 && level == "ok" { level = "warn" }
        }
        if let Some(h) = d["hours"].as_i64().filter(|h| *h > 0) {
            parts.push(trf!("{h} h encendido", "{h} h powered on"));
        }
        if let Some(tb) = d["written"].as_f64().filter(|w| *w > 0.0) {
            let gb_w = tb * 1000.0;
            parts.push(if tb >= 1.0 { trf!("{tb:.1} TB escritos", "{tb:.1} TB written") } else { trf!("{gb_w:.0} GB escritos", "{gb_w:.0} GB written") });
        }
        rows.push((format!("{} · {kind} {size}", d["name"].as_str().unwrap_or(tr!("Disco", "Disk"))), parts.join(" · ")));
    }
    if rows.is_empty() {
        return Err(tr!("Windows no devolvió información de los discos", "Windows returned no disk information").into());
    }
    let summary = match level {
        "bad" => tr!(
            "Algún disco está dañado o casi gastado: haz copia de seguridad de tus archivos cuanto antes.",
            "A disk is damaged or almost worn out: back up your files as soon as possible."
        ),
        "warn" => tr!("Algún disco necesita atención (desgaste o temperatura altos). Revisa el detalle.", "A disk needs attention (high wear or temperature). Check the details."),
        _ => tr!("Tus discos están sanos.", "Your disks are healthy."),
    };
    let note = if missing && !win::is_admin() {
        tr!("Para leer el desgaste y la temperatura abre Optimaizer como administrador.", "To read wear and temperature, open Optimaizer as administrator.").to_string()
    } else if missing {
        tr!(
            "Algún disco no informa su desgaste a Windows (pasa con ciertos modelos y adaptadores USB).",
            "A disk doesn't report its wear to Windows (this happens with some models and USB adapters)."
        )
        .to_string()
    } else {
        tr!(
            "Vida restante: 100% es nuevo. Un SSD sigue funcionando bien hasta cerca del 10%; cuanto más bajo, más importante tener copia de seguridad.",
            "Life left: 100% is new. An SSD keeps working well until around 10%; the lower it gets, the more important it is to have a backup."
        )
        .to_string()
    };
    Ok(ToolResult { level, summary: summary.into(), rows, note })
}

fn battery_report() -> Result<String, String> {
    if !win::has_battery() {
        return Err(tr!("Este equipo no tiene batería.", "This PC has no battery.").into());
    }
    let path = std::env::temp_dir().join("Optimaizer-bateria.html");
    let p = path.to_string_lossy().to_string();
    let (code, out) = run_timed("powercfg.exe", &["/batteryreport", "/output", &p], 2)?;
    if code != 0 {
        return Err(ps::last_lines(&out, 2));
    }
    launch("explorer.exe", &[&p])?;
    Ok(tr!(
        "Informe abierto. Compara 'Design capacity' (original) con 'Full charge capacity' (actual): la diferencia es el desgaste.",
        "Report opened. Compare 'Design capacity' (original) with 'Full charge capacity' (current): the difference is the wear."
    )
    .into())
}

fn winget_upgrade() -> Result<String, String> {
    if crate::game::is_active() {
        return Err(tr!(
            "Desactiva el Modo Partida antes de actualizar todas las apps (algunas pueden cerrarse y reabrirse).",
            "Turn off Match Mode before updating all apps (some apps may close and reopen)."
        )
        .into());
    }
    if run_timed("winget.exe", &["--version"], 1).map(|(c, _)| c != 0).unwrap_or(true) {
        return Err(tr!(
            "winget no está disponible. Instala o actualiza 'Instalador de aplicación' desde Microsoft Store.",
            "winget isn't available. Install or update 'App Installer' from the Microsoft Store."
        )
        .into());
    }
    let (code, out) = run_timed(
        "winget.exe",
        &["upgrade", "--all", "--silent", "--accept-source-agreements", "--accept-package-agreements", "--disable-interactivity"],
        60,
    )?;
    let lo = out.to_lowercase();
    let ok = lo.lines().filter(|l| l.contains("successfully installed") || l.contains("instalado correctamente") || l.contains("se instaló correctamente")).count();
    let failed = lo.lines().filter(|l| l.contains("installer failed") || l.contains("error del instalador") || l.contains("no se pudo instalar")).count();
    // 0x8A15002B = "no hay actualizaciones aplicables": no es un error.
    if ok == 0 && failed == 0 && code != 0 && code as u32 != 0x8A15_002B {
        let detail = crate::ps::last_lines(&out, 2);
        return Err(trf!(
            "winget no pudo buscar actualizaciones (código {code:#x}). Comprueba tu conexión. {detail}",
            "winget couldn't check for updates (code {code:#x}). Check your connection. {detail}"
        ));
    }
    if ok == 0 && failed == 0 {
        // winget solo se sabe leer en español e inglés: en otro idioma no se puede afirmar que no hubiera nada.
        let nothing = code as u32 == 0x8A15_002B || lo.contains("no se encontr") || lo.contains("no installed package found") || lo.contains("no applicable") || lo.contains("no hay");
        return Ok(if nothing {
            tr!("Todo al día: no hay actualizaciones pendientes.", "All up to date: no pending updates.").into()
        } else {
            tr!("winget terminó sin errores: tus apps quedan al día.", "winget finished without errors: your apps are up to date.").into()
        });
    }
    let mut msg = trf!("{ok} apps actualizadas.", "{ok} apps updated.");
    if failed > 0 {
        msg += &trf!(
            " {failed} no se pudieron actualizar (suelen ser apps abiertas: ciérralas y vuelve a intentarlo).",
            " {failed} couldn't be updated (usually apps that are open: close them and try again)."
        );
    }
    Ok(msg)
}

fn crash_analyzer() -> Result<ToolResult, String> {
    let script = r#"
$since=(Get-Date).AddDays(-14)
$tdr=@(Get-WinEvent -FilterHashtable @{LogName='System';Id=4101;StartTime=$since} -EA SilentlyContinue).Count
$whea=@(Get-WinEvent -FilterHashtable @{LogName='System';ProviderName='Microsoft-Windows-WHEA-Logger';StartTime=$since} -EA SilentlyContinue | Where-Object { $_.Level -le 3 }).Count
$kp=@(Get-WinEvent -FilterHashtable @{LogName='System';ProviderName='Microsoft-Windows-Kernel-Power';Id=41;StartTime=$since} -EA SilentlyContinue).Count
$bsod=@(Get-WinEvent -FilterHashtable @{LogName='System';Id=1001;StartTime=$since} -EA SilentlyContinue | Where-Object { $_.ProviderName -match 'WER-SystemErrorReporting|BugCheck' }).Count
$apps=@(Get-WinEvent -FilterHashtable @{LogName='Application';Id=1000;StartTime=$since} -EA SilentlyContinue | ForEach-Object {
  $x=[string]$_.Properties[0].Value
  if ($x -and $x -match '\.exe$') { $x }
} | Group-Object | Sort-Object Count -Descending | Select-Object -First 4 | ForEach-Object { "$($_.Name) ($($_.Count))" })
[pscustomobject]@{ tdr=$tdr; whea=$whea; kp=$kp; bsod=$bsod; apps=$apps } | ConvertTo-Json -Compress
"#;
    let raw = ps::run(script)?;
    let v: Value = serde_json::from_str(&raw).map_err(|_| tr!("No se pudo leer el Visor de eventos", "Couldn't read the Event Log").to_string())?;
    let tdr = v["tdr"].as_u64().unwrap_or(0);
    let whea = v["whea"].as_u64().unwrap_or(0);
    let kp = v["kp"].as_u64().unwrap_or(0);
    let bsod = v["bsod"].as_u64().unwrap_or(0);
    let apps: Vec<String> = v["apps"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .or_else(|| v["apps"].as_str().filter(|s| !s.is_empty()).map(|s| vec![s.to_string()]))
        .unwrap_or_default();

    let rows = vec![
        (tr!("Reinicios del driver de gráfica (TDR)", "Graphics driver resets (TDR)").into(), tdr.to_string()),
        (tr!("Pantallazos azules (BSOD)", "Blue screens (BSOD)").into(), bsod.to_string()),
        (tr!("Errores de hardware (WHEA)", "Hardware errors (WHEA)").into(), whea.to_string()),
        (tr!("Apagados bruscos (Kernel-Power 41)", "Sudden shutdowns (Kernel-Power 41)").into(), kp.to_string()),
        (
            tr!("Programas con más cierres (14 días)", "Most crashed apps (14 days)").into(),
            if apps.is_empty() { tr!("Ninguno", "None").into() } else { apps.join(", ") },
        ),
    ];
    let level = if whea > 0 || bsod > 0 {
        "bad"
    } else if tdr > 0 || kp > 1 || !apps.is_empty() {
        "warn"
    } else {
        "ok"
    };
    let summary = if level == "ok" {
        tr!("Sin pantallazos, fallos de hardware ni reinicios de gráfica en los últimos 14 días.", "No blue screens, hardware errors or GPU driver resets in the last 14 days.").into()
    } else if whea > 0 {
        tr!("Se detectaron errores de hardware (WHEA): suelen deberse a undervolt/Curve Optimizer o perfil XMP/EXPO inestable.", "Hardware errors (WHEA) detected: usually caused by an unstable undervolt/Curve Optimizer or XMP/EXPO profile.").into()
    } else if tdr > 0 {
        trf!("El driver de tu gráfica se reinició {tdr} veces en 14 días.", "Your graphics driver reset {tdr} times in the last 14 days.")
    } else {
        tr!("Se registraron algunos cierres en los últimos 14 días. Revisa el detalle abajo.", "Some crashes were logged in the last 14 days. Check the details below.").into()
    };
    let note = if tdr > 0 {
        tr!("Si la pantalla parpadea en negro o el juego crashea con error de GPU, reinstala el driver oficial limpio o baja el overclock de la gráfica.", "If the screen flashes black or games crash with GPU errors, clean-install the official driver or lower any GPU overclock.").into()
    } else {
        tr!("Solo lectura de los últimos 14 días del Visor de eventos de Windows.", "Read-only summary of the last 14 days from Windows Event Log.").into()
    };
    Ok(ToolResult { level, summary, rows, note })
}

fn net_route_check() -> Result<ToolResult, String> {
    let script = r#"
$ad=Get-NetAdapter -Physical -EA SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | Sort-Object LinkSpeed -Descending | Select-Object -First 1
$gw=(Get-NetRoute -DestinationPrefix '0.0.0.0/0' -EA SilentlyContinue | Sort-Object RouteMetric | Select-Object -First 1).NextHop
function Measure-Host($h) {
  if (-not $h) { return $null }
  $p=@(1..10 | ForEach-Object { Test-Connection -ComputerName $h -Count 1 -EA SilentlyContinue })
  $t=@($p | Where-Object { $null -ne $_.ResponseTime } | ForEach-Object { [double]$_.ResponseTime })
  $loss = [int]((10 - $t.Count) * 10)
  if ($t.Count -eq 0) { return [pscustomobject]@{ ok=$false; loss=100; avg=0; max=0 } }
  $avg = [math]::Round(($t | Measure-Object -Average).Average, 1)
  $max = [math]::Round(($t | Measure-Object -Maximum).Maximum, 1)
  [pscustomobject]@{ ok=$true; loss=$loss; avg=$avg; max=$max }
}
[pscustomobject]@{
  name = if ($ad) { [string]$ad.InterfaceDescription } else { '' }
  media = if ($ad) { [string]$ad.NdisPhysicalMedium } else { '' }
  mbps = if ($ad -and $ad.ReceiveLinkSpeed) { [int]($ad.ReceiveLinkSpeed / 1000000) } else { 0 }
  gw = [string]$gw
  local = Measure-Host $gw
  net = Measure-Host '1.1.1.1'
} | ConvertTo-Json -Compress -Depth 3
"#;
    let raw = ps::run(script)?;
    let v: Value = serde_json::from_str(&raw).map_err(|_| tr!("No se pudo analizar la red", "Couldn't analyze the network").to_string())?;
    let name = v["name"].as_str().unwrap_or("");
    let media = v["media"].as_str().unwrap_or("");
    let mbps = v["mbps"].as_u64().unwrap_or(0);
    let is_wifi = media.contains("Wireless") || media == "9" || name.to_ascii_lowercase().contains("wi-fi") || name.to_ascii_lowercase().contains("wireless");
    let capped_100 = !is_wifi && mbps > 0 && mbps <= 100;
    let loc_avg = v["local"]["avg"].as_f64().unwrap_or(0.0);
    let loc_max = v["local"]["max"].as_f64().unwrap_or(0.0);
    let loc_loss = v["local"]["loss"].as_u64().unwrap_or(0);
    let net_ok = v["net"]["ok"].as_bool().unwrap_or(false);
    let net_avg = v["net"]["avg"].as_f64().unwrap_or(0.0);
    let net_max = v["net"]["max"].as_f64().unwrap_or(0.0);
    let net_loss = v["net"]["loss"].as_u64().unwrap_or(100);

    let mut rows = vec![
        (
            tr!("Conexión activa", "Active connection").into(),
            format!("{} ({})", if is_wifi { "Wi-Fi" } else { "Ethernet" }, if mbps > 0 { format!("{mbps} Mbps") } else { "?".into() }),
        ),
    ];
    if v["local"]["ok"].as_bool().unwrap_or(false) {
        rows.push((
            tr!("Tramo en tu casa (PC → Router)", "Home hop (PC → Router)").into(),
            trf!("{loc_avg} ms media · {loc_max} ms pico · {loc_loss}% pérdida", "{loc_avg} ms avg · {loc_max} ms peak · {loc_loss}% loss"),
        ));
    }
    rows.push((
        tr!("Salida a Internet (Cloudflare)", "Internet hop (Cloudflare)").into(),
        if net_ok {
            trf!("{net_avg} ms media · {net_max} ms pico · {net_loss}% pérdida", "{net_avg} ms avg · {net_max} ms peak · {net_loss}% loss")
        } else {
            tr!("Sin respuesta", "No response").into()
        },
    ));

    let home_bad = loc_loss > 0 || loc_avg > 6.0 || loc_max > 18.0;
    let isp_bad = !net_ok || net_loss > 0 || (net_max - net_avg) > 25.0;
    let level = if !net_ok || net_loss >= 20 {
        "bad"
    } else if capped_100 || home_bad || isp_bad || is_wifi {
        "warn"
    } else {
        "ok"
    };
    let summary = if !net_ok {
        tr!("No hay respuesta desde Internet (1.1.1.1). Comprueba tu router.", "No response from the Internet (1.1.1.1). Check your router.").into()
    } else if capped_100 {
        tr!("Tu cable Ethernet está negociando a solo 100 Mbps (cable CAT5 antiguo o con algún hilo dañado).", "Your Ethernet cable is negotiating at only 100 Mbps (old CAT5 cable or damaged wire).").into()
    } else if home_bad {
        tr!("La inestabilidad está dentro de tu casa (entre tu PC y el router). Si vas por Wi-Fi, prueba con cable Ethernet.", "Instability is inside your home (between your PC and router). If you're on Wi-Fi, try an Ethernet cable.").into()
    } else if isp_bad {
        tr!("Tu red local hasta el router va perfecta, pero hay picos o pérdida en tu operadora (ISP).", "Your local connection to the router is clean, but there are spikes or packet loss on your ISP's side.").into()
    } else if is_wifi {
        tr!("Conectado por Wi-Fi con buena señal. Para competir sin picos ocasionales, el cable Ethernet sigue siendo ideal.", "Connected via Wi-Fi with clean latency. For competitive play without occasional spikes, Ethernet is still ideal.").into()
    } else {
        tr!("Red local por cable a máxima velocidad y salida a Internet estable.", "Wired home network at full speed and stable Internet route.").into()
    };
    Ok(ToolResult { level, summary, rows, note: name.to_string() })
}

fn audio_check() -> Result<ToolResult, String> {
    let script = r#"
$ep=@(Get-PnpDevice -Class AudioEndpoint -Status OK -EA SilentlyContinue | Select-Object -ExpandProperty FriendlyName)
if (-not $ep.Count) {
  $ep=@(Get-CimInstance Win32_SoundDevice -EA SilentlyContinue | Where-Object { $_.Status -eq 'OK' } | Select-Object -ExpandProperty Name)
}
$ep | ConvertTo-Json -Compress
"#;
    let raw = ps::run(script).unwrap_or_else(|_| "[]".into());
    let devs: Vec<String> = match serde_json::from_str::<Value>(&raw) {
        Ok(Value::Array(a)) => a.into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        Ok(Value::String(s)) if !s.is_empty() => vec![s],
        _ => vec![],
    };
    let hands_free: Vec<&String> = devs
        .iter()
        .filter(|d| {
            let l = d.to_ascii_lowercase();
            l.contains("hands-free") || l.contains("manos libres") || l.contains("ag audio")
        })
        .collect();
    let rows: Vec<(String, String)> = if devs.is_empty() {
        vec![(tr!("Dispositivos detectados", "Detected devices").into(), tr!("Ninguno activo", "None active").into())]
    } else {
        devs.iter()
            .take(8)
            .map(|d| {
                let hf = hands_free.contains(&d);
                (
                    d.clone(),
                    if hf {
                        tr!("Modo telefónico (alta latencia)", "Hands-Free phone profile (high latency)").into()
                    } else {
                        tr!("Activo", "Active").into()
                    },
                )
            })
            .collect()
    };
    let level = if hands_free.is_empty() { "ok" } else { "warn" };
    let summary = if !hands_free.is_empty() {
        tr!("Detectado perfil Bluetooth 'Hands-Free': si un juego o Discord usa ese micrófono, el audio pasa a mono con +150 ms de retraso.", "Bluetooth 'Hands-Free' profile detected: if a game or Discord uses that mic, audio drops to mono with +150 ms latency.").into()
    } else {
        tr!("Tus dispositivos de sonido activos no presentan perfil telefónico de alta latencia.", "Your active audio devices aren't using a high-latency Hands-Free phone profile.").into()
    };
    let note = if !hands_free.is_empty() {
        tr!("Consejo: en Configuración → Sonido → Entrada, elige otro micrófono (o desactiva el micrófono 'Hands-Free') para mantener tus cascos en estéreo de baja latencia.", "Tip: in Settings → Sound → Input, pick a separate microphone (or disable the 'Hands-Free' mic) so your headset stays in low-latency stereo mode.").into()
    } else {
        String::new()
    };
    Ok(ToolResult { level, summary, rows, note })
}

fn game_runtimes() -> Result<ToolResult, String> {
    if crate::game::is_active() {
        return Err(tr!("Desactiva el Modo Partida antes de comprobar o instalar librerías.", "Turn off Match Mode before checking or installing runtimes.").into());
    }
    let _guard = BUSY.try_lock().map_err(|_| tr!("Ya hay otra herramienta en marcha. Espera a que termine.", "Another tool is already running. Wait for it to finish.").to_string())?;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let read_vc = |arch: &str| -> Option<(u32, String)> {
        for base in [
            format!(r"SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\{arch}"),
            format!(r"SOFTWARE\WOW6432Node\Microsoft\VisualStudio\14.0\VC\Runtimes\{arch}"),
        ] {
            if let Ok(k) = hklm.open_subkey(&base) {
                if k.get_value::<u32, _>("Installed").unwrap_or(0) == 1 {
                    let bld = k.get_value::<u32, _>("Bld").unwrap_or(0);
                    let ver = k.get_value::<String, _>("Version").unwrap_or_else(|_| format!("14.x ({bld})"));
                    return Some((bld, ver));
                }
            }
        }
        None
    };
    let mut vc64 = read_vc("x64");
    let mut vc86 = read_vc("x86");
    let mut installed_now = Vec::new();
    let has_winget = run_timed("winget.exe", &["--version"], 1).map(|(c, _)| c == 0).unwrap_or(false);

    if vc64.is_none() && has_winget {
        let (c, _) = run_timed("winget.exe", &["install", "--id", "Microsoft.VCRedist.2015+.x64", "--silent", "--accept-source-agreements", "--accept-package-agreements"], 5)?;
        if c == 0 {
            vc64 = read_vc("x64");
            installed_now.push("VC++ x64");
        }
    }
    if vc86.is_none() && has_winget {
        let (c, _) = run_timed("winget.exe", &["install", "--id", "Microsoft.VCRedist.2015+.x86", "--silent", "--accept-source-agreements", "--accept-package-agreements"], 5)?;
        if c == 0 {
            vc86 = read_vc("x86");
            installed_now.push("VC++ x86");
        }
    }
    let sys32 = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join("System32");
    let dx12 = sys32.join("d3d12.dll").is_file();
    let dx9_legacy = sys32.join("xinput1_3.dll").is_file() && sys32.join("d3dx9_43.dll").is_file();

    let rows = vec![
        ("Visual C++ 2015–2022 (64-bit)".into(), vc64.as_ref().map(|(_, v)| v.clone()).unwrap_or_else(|| tr!("Falta", "Missing").into())),
        ("Visual C++ 2015–2022 (32-bit)".into(), vc86.as_ref().map(|(_, v)| v.clone()).unwrap_or_else(|| tr!("Falta", "Missing").into())),
        ("DirectX 11 / 12".into(), if dx12 { tr!("Incluido en Windows", "Built into Windows").into() } else { tr!("Revisar con SFC", "Check with SFC").into() }),
        ("DirectX 9 clásico (juegos antiguos)".into(), if dx9_legacy { tr!("Instalado", "Installed").into() } else { tr!("Se instala con el primer juego DX9 en Steam/Epic", "Installed automatically by Steam/Epic DX9 games").into() }),
    ];
    let ok = vc64.is_some() && vc86.is_some() && dx12;
    let summary = if !installed_now.is_empty() && ok {
        let joined = installed_now.join(", ");
        trf!("Se instaló lo que faltaba ({joined}) y todas las librerías están listas.", "Installed missing packages ({joined}) and all game runtimes are ready.")
    } else if ok {
        tr!("Todas las librerías principales (Visual C++ 64/32 bits y DirectX) están instaladas.", "All core game runtimes (Visual C++ 64/32-bit and DirectX) are installed.").into()
    } else {
        tr!("Falta alguna librería Visual C++ y winget no pudo instalarla automáticamente.", "A Visual C++ runtime is missing and winget couldn't install it automatically.").into()
    };
    Ok(ToolResult {
        level: if ok { "ok" } else { "warn" },
        summary,
        rows,
        note: tr!("Paquetes oficiales firmados por Microsoft.", "Official Microsoft-signed runtime packages.").into(),
    })
}

fn anticheat_doctor() -> Result<ToolResult, String> {
    let script = r#"
$svcs=@('vgc','EasyAntiCheat','EasyAntiCheat_EOS','BEService','GamingServices')
$out=@()
foreach ($n in $svcs) {
  $s=Get-Service -Name $n -EA SilentlyContinue
  if ($s) {
    $w=Get-CimInstance Win32_Service -Filter "Name='$n'" -EA SilentlyContinue
    $out+=[pscustomobject]@{ name=$n; status=[string]$s.Status; start=if($w){[string]$w.StartMode}else{''} }
  }
}
$out | ConvertTo-Json -Compress
"#;
    let raw = ps::run(script).unwrap_or_else(|_| "[]".into());
    let list: Vec<Value> = match serde_json::from_str::<Value>(&raw) {
        Ok(Value::Array(a)) => a,
        Ok(v @ Value::Object(_)) => vec![v],
        _ => vec![],
    };
    let bios = crate::bios::info();
    let tpm2 = bios["tpm"].as_u64() == Some(2);
    let sb = bios["secure_boot"].as_bool() == Some(true);

    let mut disabled_ac = Vec::new();
    let mut rows = vec![
        ("TPM 2.0".into(), if tpm2 { tr!("Activo", "Active").into() } else { tr!("Inactivo (requerido por Vanguard/FACEIT/CoD)", "Inactive (required by Vanguard/FACEIT/CoD)").into() }),
        ("Secure Boot".into(), if sb { tr!("Activo", "Active").into() } else { tr!("Inactivo (requerido por Vanguard/BF6/CoD)", "Inactive (required by Vanguard/BF6/CoD)").into() }),
    ];
    for item in &list {
        let n = item["name"].as_str().unwrap_or("");
        let st = item["status"].as_str().unwrap_or("");
        let mode = item["start"].as_str().unwrap_or("");
        let label = match n {
            "vgc" => "Riot Vanguard (vgc)",
            "BEService" => "BattlEye (BEService)",
            "GamingServices" => "Xbox Gaming Services",
            _ => n,
        };
        if mode.eq_ignore_ascii_case("Disabled") {
            disabled_ac.push(label.to_string());
            rows.push((label.into(), tr!("Deshabilitado (impedirá abrir el juego)", "Disabled (will block the game from launching)").into()));
        } else {
            let state_txt = if st.eq_ignore_ascii_case("Running") {
                tr!("En marcha", "Running")
            } else {
                tr!("Listo (se abre con el juego)", "Ready (starts with the game)")
            };
            rows.push((label.into(), state_txt.into()));
        }
    }
    let has_vanguard = list.iter().any(|i| i["name"].as_str() == Some("vgc"));
    let level = if !disabled_ac.is_empty() || (has_vanguard && (!tpm2 || !sb)) {
        "warn"
    } else {
        "ok"
    };
    let summary = if !disabled_ac.is_empty() {
        let joined = disabled_ac.join(", ");
        trf!("Servicios bloqueados: {joined}. Pásalos a Manual o reinstala el antitrampas.", "Blocked services: {joined}. Set them to Manual or reinstall the anti-cheat.")
    } else if has_vanguard && (!tpm2 || !sb) {
        tr!("Tienes Riot Vanguard instalado, pero falta activar TPM 2.0 o Secure Boot en la BIOS.", "Riot Vanguard is installed, but TPM 2.0 or Secure Boot is off in your BIOS.").into()
    } else {
        tr!("Requisitos de antitrampas (TPM 2.0, Secure Boot) y servicios instalados sin bloqueos.", "Anti-cheat requirements (TPM 2.0, Secure Boot) and installed services look healthy.").into()
    };
    Ok(ToolResult {
        level,
        summary,
        rows,
        note: tr!("Los antitrampas suelen permanecer detenidos mientras no estás jugando: eso es lo normal y no gasta recursos.", "Anti-cheat services normally stay stopped while you aren't playing so they use zero resources.").into(),
    })
}

fn gpu_stack_reset() -> Result<ToolResult, String> {
    if crate::game::is_active() {
        return Err(tr!("Cierra tu juego y apaga el Modo Partida antes de reiniciar el driver gráfico.", "Close your game and turn off Match Mode before restarting the graphics driver.").into());
    }
    if !win::is_admin() {
        return Err(tr!(
            "Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.",
            "Administrator rights needed: close Optimaizer and reopen it with right-click → Run as administrator."
        )
        .into());
    }
    let _guard = BUSY.try_lock().map_err(|_| tr!("Ya hay otra herramienta en marcha. Espera a que termine.", "Another tool is already running. Wait for it to finish.").to_string())?;
    let script = r#"
$gpus=@(Get-PnpDevice -Class Display -Status OK -EA SilentlyContinue | Where-Object { $_.FriendlyName -notmatch 'Basic|Remote|Virtual|Parsec|Meta' })
if (-not $gpus.Count) { throw 'No display adapter' }
$results=@()
foreach ($g in $gpus) {
  $output = pnputil.exe /restart-device "$($g.InstanceId)" 2>&1
  $code = $LASTEXITCODE
  $status = [string](Get-PnpDevice -InstanceId $g.InstanceId -EA SilentlyContinue).Status
  $results += @{ name=[string]$g.FriendlyName; code=$code; status=$status; detail=($output | Out-String).Trim() }
}
ConvertTo-Json -InputObject @($results) -Compress
"#;
    gpu_restart_result(&ps::run(script)?)
}

fn gpu_restart_result(raw: &str) -> Result<ToolResult, String> {
    let results: Vec<Value> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if results.is_empty() { return Err("No display adapter result".into()); }
    let success = results.iter().filter(|r| r["code"] == 0 && r["status"] == "OK").count();
    let reboot = results.iter().any(|r| r["code"] == 3010);
    let rows = results.iter().map(|r| (
        r["name"].as_str().unwrap_or("?").into(),
        format!("{} | {} | {}", r["code"], r["status"].as_str().unwrap_or("?"), r["detail"].as_str().unwrap_or(""))
    )).collect();
    Ok(ToolResult {
        level: if success == results.len() { "ok" } else if success > 0 || reboot { "warn" } else { "bad" },
        summary: tr!("Adaptadores reiniciados", "Restarted adapters").to_string() + &format!(": {success}/{}", results.len()),
        rows,
        note: if reboot { tr!("Reinicia Windows para completar.", "Restart Windows to finish.").into() } else { String::new() },
    })
}
pub struct Bloat {
    pub pattern: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub what: &'static str,
    pub what_en: &'static str,
    pub recommended: bool,
}

/// Lista basada en Win11Debloat (MIT). Todas se pueden reinstalar desde Microsoft Store.
/// Nunca incluimos Xbox / Game Bar (Game Pass y juegos de la Store los necesitan).
pub const BLOAT: &[Bloat] = &[
    Bloat {
        pattern: "Microsoft.BingNews",
        name: "Noticias (MSN)",
        name_en: "News (MSN)",
        what: "App de noticias de Microsoft.",
        what_en: "Microsoft's news app.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.BingWeather",
        name: "El Tiempo (MSN)",
        name_en: "Weather (MSN)",
        what: "App del tiempo de Microsoft.",
        what_en: "Microsoft's weather app.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.BingSearch",
        name: "Bing Search",
        name_en: "Bing Search",
        what: "Integración de búsqueda web de Bing.",
        what_en: "Bing web search integration.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.GetHelp",
        name: "Obtener ayuda",
        name_en: "Get Help",
        what: "Asistente de soporte de Microsoft (lo usan los solucionadores de problemas de audio y red de Windows 11).",
        what_en: "Microsoft's support assistant (used by Windows 11's built-in audio and network troubleshooters).",
        recommended: false,
    },
    Bloat {
        pattern: "Microsoft.Getstarted",
        name: "Sugerencias / Introducción",
        name_en: "Tips / Get Started",
        what: "Tutoriales de bienvenida de Windows.",
        what_en: "Windows welcome tutorials.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.MicrosoftSolitaireCollection",
        name: "Solitaire Collection",
        name_en: "Solitaire Collection",
        what: "Juegos de cartas con anuncios.",
        what_en: "Card games with ads.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.WindowsFeedbackHub",
        name: "Centro de opiniones",
        name_en: "Feedback Hub",
        what: "Enviar comentarios a Microsoft.",
        what_en: "Send feedback to Microsoft.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.WindowsMaps",
        name: "Mapas",
        name_en: "Maps",
        what: "Mapas sin conexión de Windows.",
        what_en: "Windows offline maps.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.MicrosoftOfficeHub",
        name: "Microsoft 365 (Office Hub)",
        name_en: "Microsoft 365 (Office Hub)",
        what: "Acceso directo/promoción de Office. No desinstala Word ni Excel.",
        what_en: "Office shortcut/promotion. Doesn't uninstall Word or Excel.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.People",
        name: "Contactos",
        name_en: "People",
        what: "Libreta de contactos antigua.",
        what_en: "Old contacts app.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.Todos",
        name: "Microsoft To Do",
        name_en: "Microsoft To Do",
        what: "Lista de tareas.",
        what_en: "To-do list.",
        recommended: false,
    },
    Bloat {
        pattern: "Clipchamp.Clipchamp",
        name: "Clipchamp",
        name_en: "Clipchamp",
        what: "Editor de vídeo web de Microsoft.",
        what_en: "Microsoft's web video editor.",
        recommended: false,
    },
    Bloat {
        pattern: "Microsoft.PowerAutomateDesktop",
        name: "Power Automate",
        name_en: "Power Automate",
        what: "Automatización para empresas.",
        what_en: "Automation for businesses.",
        recommended: true,
    },
    Bloat {
        pattern: "MicrosoftCorporationII.QuickAssist",
        name: "Asistencia rápida",
        name_en: "Quick Assist",
        what: "Control remoto de tu PC. Muy usado en estafas de 'soporte técnico'.",
        what_en: "Remote control of your PC. Widely used in 'tech support' scams.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.Windows.DevHome",
        name: "Dev Home",
        name_en: "Dev Home",
        what: "Panel para programadores (retirado por Microsoft).",
        what_en: "Dashboard for developers (retired by Microsoft).",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.549981C3F5F10",
        name: "Cortana",
        name_en: "Cortana",
        what: "Asistente de voz antiguo.",
        what_en: "Old voice assistant.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.Copilot",
        name: "Copilot (app)",
        name_en: "Copilot (app)",
        what: "Asistente de IA de Microsoft.",
        what_en: "Microsoft's AI assistant.",
        recommended: false,
    },
    Bloat {
        pattern: "MSTeams",
        name: "Microsoft Teams (personal)",
        name_en: "Microsoft Teams (personal)",
        what: "Chat de Teams preinstalado. Arranca con Windows.",
        what_en: "Preinstalled Teams chat. Starts with Windows.",
        recommended: false,
    },
    Bloat {
        pattern: "MicrosoftTeams",
        name: "Microsoft Teams (antiguo)",
        name_en: "Microsoft Teams (old)",
        what: "Versión antigua de Teams.",
        what_en: "Old version of Teams.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.OutlookForWindows",
        name: "Outlook (nuevo)",
        name_en: "Outlook (new)",
        what: "Nuevo Outlook preinstalado.",
        what_en: "Preinstalled new Outlook.",
        recommended: false,
    },
    Bloat {
        pattern: "Microsoft.YourPhone",
        name: "Vincular móvil",
        name_en: "Phone Link",
        what: "Conecta tu teléfono al PC. Útil si lo usas.",
        what_en: "Connects your phone to your PC. Useful if you use it.",
        recommended: false,
    },
    Bloat {
        pattern: "Microsoft.ZuneVideo",
        name: "Películas y TV",
        name_en: "Movies & TV",
        what: "Reproductor de vídeo antiguo.",
        what_en: "Old video player.",
        recommended: false,
    },
    Bloat {
        pattern: "Microsoft.MixedReality.Portal",
        name: "Portal de realidad mixta",
        name_en: "Mixed Reality Portal",
        what: "Solo para gafas de realidad mixta de Windows.",
        what_en: "Only for Windows Mixed Reality headsets.",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.SkypeApp",
        name: "Skype",
        name_en: "Skype",
        what: "Skype (cerrado por Microsoft en 2025).",
        what_en: "Skype (shut down by Microsoft in 2025).",
        recommended: true,
    },
    Bloat {
        pattern: "Microsoft.Microsoft3DViewer",
        name: "Visor 3D",
        name_en: "3D Viewer",
        what: "Visor de modelos 3D.",
        what_en: "3D model viewer.",
        recommended: true,
    },
    Bloat {
        pattern: "king.com.CandyCrush*",
        name: "Candy Crush",
        name_en: "Candy Crush",
        what: "Juego patrocinado instalado por Windows.",
        what_en: "Sponsored game installed by Windows.",
        recommended: true,
    },
    Bloat {
        pattern: "Disney.37853FC22B2CE",
        name: "Disney+",
        name_en: "Disney+",
        what: "App patrocinada.",
        what_en: "Sponsored app.",
        recommended: true,
    },
    Bloat {
        pattern: "FACEBOOK.FACEBOOK",
        name: "Facebook",
        name_en: "Facebook",
        what: "App patrocinada.",
        what_en: "Sponsored app.",
        recommended: true,
    },
];

/// Apps de la lista que están instaladas para el usuario actual.
pub fn list_bloat() -> Value {
    let pats: Vec<String> = BLOAT.iter().map(|b| ps::quote(b.pattern)).collect();
    let script = format!(
        "$p=@({}); $all=Get-AppxPackage; $r=@(); foreach($x in $p) {{ $m=@($all | Where-Object {{ $_.Name -like $x }}); if ($m.Count) {{ $r += [pscustomobject]@{{pattern=$x; size=0}} }} }}; ConvertTo-Json @($r) -Compress",
        pats.join(",")
    );
    let installed: Vec<String> = ps::run(&script)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|o| o["pattern"].as_str().map(String::from))
        .collect();
    let en = crate::i18n::en();
    Value::Array(
        BLOAT
            .iter()
            .filter(|b| installed.iter().any(|i| i == b.pattern))
            .map(|b| {
                let (name, what) = if en { (b.name_en, b.what_en) } else { (b.name, b.what) };
                serde_json::json!({ "pattern": b.pattern, "name": name, "what": what, "recommended": b.recommended })
            })
            .collect(),
    )
}

pub fn remove_bloat(patterns: &[String]) -> Value {
    let valid: Vec<&String> = patterns
        .iter()
        .filter(|p| BLOAT.iter().any(|b| b.pattern == *p))
        .collect();
    if valid.is_empty() {
        return Value::Array(vec![]);
    }
    let list = valid.iter().map(|p| ps::quote(p)).collect::<Vec<_>>().join(",");
    let script = format!(
        "@({list}) | ForEach-Object {{ \
           $p=$_; \
           try {{ Get-AppxPackage $p -EA Stop | Remove-AppxPackage -EA Stop; [pscustomobject]@{{pattern=$p;ok=$true;message=''}} }} \
           catch {{ [pscustomobject]@{{pattern=$p;ok=$false;message=[string]$_.Exception.Message}} }} \
         }} | ConvertTo-Json -Compress"
    );
    match ps::run(&script).and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string())) {
        Ok(Value::Array(arr)) => Value::Array(arr),
        Ok(obj @ Value::Object(_)) => Value::Array(vec![obj]),
        _ => Value::Array(
            valid
                .iter()
                .map(|p| serde_json::json!({ "pattern": p, "ok": false, "message": tr!("No se pudo quitar la app", "Couldn't remove the app") }))
                .collect(),
        ),
    }
}


#[cfg(test)]
mod restart_tests {
    #[test]
    fn partial_failure_and_reboot_are_visible() {
        let partial = super::gpu_restart_result(r#"[{"name":"A","code":0,"status":"OK"},{"name":"B","code":5,"status":"Error"}]"#).unwrap();
        assert_eq!(partial.level, "warn");
        assert!(partial.summary.ends_with("1/2"));
        let reboot = super::gpu_restart_result(r#"[{"name":"A","code":3010,"status":"OK"}]"#).unwrap();
        assert_eq!(reboot.level, "warn");
        assert!(!reboot.note.is_empty());
        assert_eq!(super::gpu_restart_result(r#"[{"name":"A","code":5,"status":"Error"}]"#).unwrap().level, "bad");
    }
}
