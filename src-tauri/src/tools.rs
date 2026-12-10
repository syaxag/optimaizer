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

#[derive(Serialize, Clone)]
pub struct Tool {
    pub id: &'static str,
    /// diag = comprobar, mant = mantenimiento, apps = programas, rep = reparar
    pub group: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub when: &'static str,
    pub duration: &'static str,
    pub reboot: bool,
    pub admin: bool,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "latency",
        group: "diag",
        name: "Test de ping y estabilidad",
        what: "Envía 20 pings a Cloudflare (1.1.1.1) y Google (8.8.8.8) y mide la media, la variación (jitter) y los paquetes perdidos. No cambia nada.",
        when: "Si notas lag, tirones de red o 'rubber banding' en partidas online.",
        duration: "~10 s",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "disk_health",
        group: "diag",
        name: "Salud de los discos",
        what: "Lee el estado que reporta cada disco (sano, con avisos o con fallos), su desgaste y su temperatura. No cambia nada.",
        when: "Si el PC va a tirones al cargar, hace ruidos o quieres saber cuánta vida le queda al SSD.",
        duration: "Segundos",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "battery_report",
        group: "diag",
        name: "Informe de batería (portátiles)",
        what: "Genera el informe oficial de Windows con la capacidad original de la batería, la actual y su historial de uso.",
        when: "Si la batería dura menos que antes o vas a comprar un portátil de segunda mano.",
        duration: "Segundos",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "winget_upgrade",
        group: "apps",
        name: "Actualizar todas tus apps",
        what: "Usa winget, el gestor oficial de Microsoft, para actualizar de una vez los programas instalados (navegadores, Discord, Steam, 7-Zip…). Las apps abiertas pueden cerrarse para actualizarse.",
        when: "Una vez al mes. Cierra tus juegos antes.",
        duration: "2–20 min",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "store_reset",
        group: "apps",
        name: "Reparar Microsoft Store",
        what: "Vacía la caché de la Tienda de Microsoft / Xbox app.",
        when: "Si la Store o Game Pass no descargan o se quedan atascados.",
        duration: "Segundos",
        reboot: false,
        admin: false,
    },
    Tool {
        id: "trim",
        group: "mant",
        name: "Optimizar SSD (TRIM)",
        what: "Le dice al SSD qué bloques ya no se usan para que escriba más rápido. En discos duros (HDD) se omite.",
        when: "Una vez al mes, o si notas el disco más lento que antes.",
        duration: "1–2 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "component_cleanup",
        group: "mant",
        name: "Limpiar restos de actualizaciones",
        what: "Elimina versiones antiguas de componentes de Windows que quedan tras las actualizaciones (WinSxS). Suele liberar varios GB.",
        when: "Después de una actualización grande de Windows.",
        duration: "5–15 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "sfc",
        group: "rep",
        name: "Reparar archivos de Windows (SFC)",
        what: "Revisa todos los archivos del sistema y reemplaza los dañados por copias buenas.",
        when: "Si tienes cierres inesperados, pantallazos azules o algo de Windows no abre.",
        duration: "5–20 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "dism",
        group: "rep",
        name: "Reparar imagen de Windows (DISM)",
        what: "Descarga de Windows Update las piezas buenas para reparar la base del sistema. Úsalo antes de SFC si SFC no pudo arreglar algo.",
        when: "Cuando SFC dice que encontró errores que no pudo reparar.",
        duration: "10–30 min",
        reboot: false,
        admin: true,
    },
    Tool {
        id: "net_reset",
        group: "rep",
        name: "Reiniciar la red",
        what: "Restablece Winsock y la pila TCP/IP a valores de fábrica y renueva la IP.",
        when: "Si internet va raro, no carga páginas o los juegos no conectan y el router está bien.",
        duration: "Segundos",
        reboot: true,
        admin: true,
    },
    Tool {
        id: "restore_ui",
        group: "rep",
        name: "Abrir Restaurar sistema",
        what: "Abre la herramienta de Windows para volver a un punto de restauración anterior.",
        when: "Si algo dejó de funcionar y quieres volver atrás todo el equipo.",
        duration: "—",
        reboot: false,
        admin: false,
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

/// Arranca un programa y espera como máximo `mins` minutos. Devuelve (código, salida decodificada).
fn run_timed(program: &str, args: &[&str], mins: u64) -> Result<(i32, String), String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|e| format!("No se pudo iniciar {program}: {e}"))?;
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let t_out = std::thread::spawn(move || { let mut b = vec![]; let _ = out.read_to_end(&mut b); b });
    let t_err = std::thread::spawn(move || { let mut b = vec![]; let _ = err.read_to_end(&mut b); b });
    let deadline = Instant::now() + Duration::from_secs(mins * 60);
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            return Err(format!("Se canceló: tardó más de {mins} minutos."));
        }
        std::thread::sleep(Duration::from_millis(400));
    };
    let mut bytes = t_out.join().unwrap_or_default();
    bytes.extend(t_err.join().unwrap_or_default());
    Ok((status.code().unwrap_or(-1), win::decode_console(&bytes)))
}

/// Abre un programa sin esperar a que termine.
fn launch(program: &str, args: &[&str]) -> Result<(), String> {
    Command::new(program).args(args).spawn().map(|_| ()).map_err(|e| format!("No se pudo abrir {program}: {e}"))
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
        _ => run_simple(id).map(ToolResult::ok),
    }
}

fn run_simple(id: &str) -> Result<String, String> {
    let needs_admin = TOOLS.iter().find(|t| t.id == id).map(|t| t.admin).unwrap_or(false);
    if needs_admin && !win::is_admin() {
        return Err("Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.".into());
    }
    let _guard = BUSY.try_lock().map_err(|_| "Ya hay otra herramienta en marcha. Espera a que termine.".to_string())?;
    match id {
        "trim" => with_service("defragsvc", || {
            ps::run(
                "$r=@(); foreach($v in Get-Volume | Where-Object { $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and $_.FileSystem -eq 'NTFS' }) { \
                   try { Optimize-Volume -DriveLetter $v.DriveLetter -ReTrim -ErrorAction Stop; $r += \"$($v.DriveLetter): SSD optimizado\" } \
                   catch { $r += \"$($v.DriveLetter): no es SSD, se omite\" } }; $r -join ' · '",
            )
            .map(|s| if s.is_empty() { "No se encontraron unidades para optimizar".into() } else { s })
        }),
        "component_cleanup" => with_service("TrustedInstaller", || {
            let (code, out) = run_timed("dism.exe", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"], 45)?;
            if code == 0 { Ok("Restos de actualizaciones eliminados".into()) } else { Err(ps::last_lines(&out, 2)) }
        }),
        "sfc" => with_service("TrustedInstaller", || {
            let (_, out) = run_timed("sfc.exe", &["/scannow"], 45)?;
            let o = out.to_lowercase();
            Ok(if o.contains("no encontr") && o.contains("infracci") || o.contains("did not find any integrity") {
                "Sin errores: tus archivos de Windows están bien.".into()
            } else if o.contains("repar") && o.contains("correctamente") || o.contains("successfully repaired") {
                "Se encontraron archivos dañados y se repararon. Reinicia el equipo.".into()
            } else if o.contains("no pudo reparar") || o.contains("unable to fix") {
                "Hay archivos dañados que SFC no pudo reparar: ejecuta 'Reparar imagen de Windows (DISM)' y luego SFC otra vez.".into()
            } else {
                ps::last_lines(&out, 2)
            })
        }),
        "dism" => with_service("TrustedInstaller", || {
            let (code, out) = run_timed("dism.exe", &["/Online", "/Cleanup-Image", "/RestoreHealth"], 60)?;
            if code == 0 { Ok("Imagen de Windows reparada. Ahora ejecuta 'Reparar archivos de Windows (SFC)'.".into()) } else { Err(ps::last_lines(&out, 2)) }
        }),
        "net_reset" => {
            run_timed("netsh.exe", &["winsock", "reset"], 2)?;
            let _ = run_timed("netsh.exe", &["int", "ip", "reset"], 2);
            let _ = run_timed("ipconfig.exe", &["/flushdns"], 1);
            Ok("Red restablecida. Reinicia el equipo para terminar.".into())
        }
        "battery_report" => battery_report(),
        "winget_upgrade" => winget_upgrade(),
        "display_settings" => launch("explorer.exe", &["ms-settings:display-advanced"]).map(|_| "Abriendo Configuración → Pantalla avanzada…".into()),
        "store_reset" => launch("wsreset.exe", &[]).map(|_| "Vaciando la caché… la Store se abrirá sola cuando termine.".into()),
        "restore_ui" => launch("rstrui.exe", &[]).map(|_| "Abriendo Restaurar sistema…".into()),
        _ => Err("Herramienta desconocida".into()),
    }
}

fn latency() -> Result<ToolResult, String> {
    let _guard = BUSY.try_lock().map_err(|_| "Ya hay otra herramienta en marcha. Espera a que termine.".to_string())?;
    let out = ps::run(
        "$r=@(); foreach($h in @('1.1.1.1','8.8.8.8')) { $p=New-Object System.Net.NetworkInformation.Ping; $t=@(); $lost=0; \
         for($i=0;$i -lt 20;$i++){ try { $x=$p.Send($h,1000); if($x.Status -eq 'Success'){ $t+=[int]$x.RoundtripTime } else { $lost++ } } catch { $lost++ }; Start-Sleep -Milliseconds 80 }; \
         $j=0; for($k=1;$k -lt $t.Count;$k++){ $j+=[math]::Abs($t[$k]-$t[$k-1]) }; if($t.Count -gt 1){ $j=$j/($t.Count-1) }; \
         $avg= if($t.Count){ ($t | Measure-Object -Average).Average } else { -1 }; \
         $r+=[pscustomobject]@{host=$h; avg=[math]::Round($avg,1); jitter=[math]::Round($j,1); loss=$lost*5} }; ConvertTo-Json @($r) -Compress",
    )?;
    let v: Value = serde_json::from_str(&out).map_err(|_| "No se pudo medir la conexión".to_string())?;
    let mut rows = vec![];
    let (mut worst_j, mut worst_l, mut best) = (0.0f64, 0i64, f64::MAX);
    for r in v.as_array().cloned().unwrap_or_default() {
        let (avg, j, l) = (r["avg"].as_f64().unwrap_or(-1.0), r["jitter"].as_f64().unwrap_or(0.0), r["loss"].as_i64().unwrap_or(100));
        let host = match r["host"].as_str().unwrap_or("?") {
            "1.1.1.1" => "Cloudflare (1.1.1.1)",
            _ => "Google (8.8.8.8)",
        };
        if avg < 0.0 {
            rows.push((host.to_string(), "Sin respuesta".to_string()));
            worst_l = 100;
            continue;
        }
        rows.push((host.to_string(), format!("{avg:.0} ms · variación {j:.1} ms · {l}% perdidos")));
        worst_j = worst_j.max(j);
        worst_l = worst_l.max(l);
        best = best.min(avg);
    }
    let (level, summary) = if worst_l >= 100 {
        ("bad", "Sin conexión a internet o los pings están bloqueados.")
    } else if worst_l > 0 || worst_j > 10.0 {
        ("warn", "Conexión inestable: usa cable Ethernet si vas por Wi-Fi, cierra descargas y streams, y reinicia el router.")
    } else if best > 60.0 {
        ("warn", "Conexión estable pero con ping alto: elige servidores de juego cercanos a tu región.")
    } else {
        ("ok", "Conexión estable y rápida. Si hay lag en un juego, probablemente es el servidor.")
    };
    Ok(ToolResult {
        level,
        summary: summary.into(),
        rows,
        note: "Ping = tiempo de ida y vuelta. Variación (jitter) por encima de 10 ms o cualquier paquete perdido se nota como tirones en partidas online.".into(),
    })
}

/// Lee estado, vida restante, temperatura y horas de cada disco.
/// NVMe: registro de salud del propio disco (Percentage Used, horas, datos escritos); el contador "Wear"
/// de Windows a menudo se queda en 0. SATA: atributos SMART (231 vida restante, 169/177/202/233 según
/// fabricante), emparejados con cada disco por horas encendido porque Windows recorta el modelo.
fn disk_health() -> Result<ToolResult, String> {
    let _guard = BUSY.try_lock().map_err(|_| "Ya hay otra herramienta en marcha. Espera a que termine.".to_string())?;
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
    let v: Value = serde_json::from_str(&out).map_err(|_| "No se pudo leer el estado de los discos".to_string())?;
    let mut rows = vec![];
    let mut level = "ok";
    let mut missing = false;
    for d in v.as_array().cloned().unwrap_or_default() {
        let gb = d["size"].as_i64().unwrap_or(0) as f64 / 1e9;
        let size = if gb >= 1000.0 { format!("{:.1} TB", gb / 1000.0) } else { format!("{gb:.0} GB") };
        let kind = match (d["bus"].as_str().unwrap_or(""), d["media"].as_str().unwrap_or("")) {
            ("NVMe", _) => "SSD NVMe",
            (_, "SSD") => "SSD SATA",
            (_, "HDD") => "Disco duro",
            ("USB", _) => "USB",
            _ => "Disco",
        };
        let mut parts = vec![];
        match d["health"].as_str().unwrap_or("") {
            "Healthy" => parts.push("Sano".to_string()),
            "Warning" => { level = "warn"; parts.push("CON AVISOS".into()) }
            "Unhealthy" => { level = "bad"; parts.push("CON FALLOS".into()) }
            _ => parts.push("Estado desconocido".into()),
        }
        match d["life"].as_i64() {
            Some(l) => {
                parts.push(format!("vida restante {l}%"));
                if l <= 10 { level = "bad" } else if l <= 30 && level == "ok" { level = "warn" }
            }
            None if kind != "Disco duro" => missing = true,
            None => {}
        }
        if let Some(t) = d["temp"].as_i64().filter(|t| *t > 0 && *t < 120) {
            parts.push(format!("{t} °C"));
            if t >= 70 && level == "ok" { level = "warn" }
        }
        if let Some(h) = d["hours"].as_i64().filter(|h| *h > 0) {
            parts.push(format!("{h} h encendido"));
        }
        if let Some(tb) = d["written"].as_f64().filter(|w| *w > 0.0) {
            parts.push(if tb >= 1.0 { format!("{tb:.1} TB escritos") } else { format!("{:.0} GB escritos", tb * 1000.0) });
        }
        rows.push((format!("{} · {kind} {size}", d["name"].as_str().unwrap_or("Disco")), parts.join(" · ")));
    }
    if rows.is_empty() {
        return Err("Windows no devolvió información de los discos".into());
    }
    let summary = match level {
        "bad" => "Algún disco está dañado o casi gastado: haz copia de seguridad de tus archivos cuanto antes.",
        "warn" => "Algún disco necesita atención (desgaste o temperatura altos). Revisa el detalle.",
        _ => "Tus discos están sanos.",
    };
    let note = if missing && !win::is_admin() {
        "Para leer el desgaste y la temperatura abre Optimaizer como administrador.".to_string()
    } else if missing {
        "Algún disco no informa su desgaste a Windows (pasa con ciertos modelos y adaptadores USB).".to_string()
    } else {
        "Vida restante: 100% es nuevo. Un SSD sigue funcionando bien hasta cerca del 10%; cuanto más bajo, más importante tener copia de seguridad.".to_string()
    };
    Ok(ToolResult { level, summary: summary.into(), rows, note })
}

fn battery_report() -> Result<String, String> {
    if !win::has_battery() {
        return Err("Este equipo no tiene batería.".into());
    }
    let path = std::env::temp_dir().join("Optimaizer-bateria.html");
    let p = path.to_string_lossy().to_string();
    let (code, out) = run_timed("powercfg.exe", &["/batteryreport", "/output", &p], 2)?;
    if code != 0 {
        return Err(ps::last_lines(&out, 2));
    }
    launch("explorer.exe", &[&p])?;
    Ok("Informe abierto. Compara 'Design capacity' (original) con 'Full charge capacity' (actual): la diferencia es el desgaste.".into())
}

fn winget_upgrade() -> Result<String, String> {
    if run_timed("winget.exe", &["--version"], 1).map(|(c, _)| c != 0).unwrap_or(true) {
        return Err("winget no está disponible. Instala o actualiza 'Instalador de aplicación' desde Microsoft Store.".into());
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
        return Err(format!("winget no pudo buscar actualizaciones (código {code:#x}). Comprueba tu conexión. {}", crate::ps::last_lines(&out, 2)));
    }
    if ok == 0 && failed == 0 {
        return Ok("Todo al día: no hay actualizaciones pendientes.".into());
    }
    let mut msg = format!("{ok} apps actualizadas.");
    if failed > 0 {
        msg += &format!(" {failed} no se pudieron actualizar (suelen ser apps abiertas: ciérralas y vuelve a intentarlo).");
    }
    Ok(msg)
}

// ───────────────────────── Apps preinstaladas ─────────────────────────

pub struct Bloat {
    pub pattern: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub recommended: bool,
}

/// Lista basada en Win11Debloat (MIT). Todas se pueden reinstalar desde Microsoft Store.
/// Nunca incluimos Xbox / Game Bar (Game Pass y juegos de la Store los necesitan).
pub const BLOAT: &[Bloat] = &[
    Bloat { pattern: "Microsoft.BingNews", name: "Noticias (MSN)", what: "App de noticias de Microsoft.", recommended: true },
    Bloat { pattern: "Microsoft.BingWeather", name: "El Tiempo (MSN)", what: "App del tiempo de Microsoft.", recommended: true },
    Bloat { pattern: "Microsoft.BingSearch", name: "Bing Search", what: "Integración de búsqueda web de Bing.", recommended: true },
    Bloat { pattern: "Microsoft.GetHelp", name: "Obtener ayuda", what: "Asistente de soporte de Microsoft.", recommended: true },
    Bloat { pattern: "Microsoft.Getstarted", name: "Sugerencias / Introducción", what: "Tutoriales de bienvenida de Windows.", recommended: true },
    Bloat { pattern: "Microsoft.MicrosoftSolitaireCollection", name: "Solitaire Collection", what: "Juegos de cartas con anuncios.", recommended: true },
    Bloat { pattern: "Microsoft.WindowsFeedbackHub", name: "Centro de opiniones", what: "Enviar comentarios a Microsoft.", recommended: true },
    Bloat { pattern: "Microsoft.WindowsMaps", name: "Mapas", what: "Mapas sin conexión de Windows.", recommended: true },
    Bloat { pattern: "Microsoft.MicrosoftOfficeHub", name: "Microsoft 365 (Office Hub)", what: "Acceso directo/promoción de Office. No desinstala Word ni Excel.", recommended: true },
    Bloat { pattern: "Microsoft.People", name: "Contactos", what: "Libreta de contactos antigua.", recommended: true },
    Bloat { pattern: "Microsoft.Todos", name: "Microsoft To Do", what: "Lista de tareas.", recommended: false },
    Bloat { pattern: "Clipchamp.Clipchamp", name: "Clipchamp", what: "Editor de vídeo web de Microsoft.", recommended: true },
    Bloat { pattern: "Microsoft.PowerAutomateDesktop", name: "Power Automate", what: "Automatización para empresas.", recommended: true },
    Bloat { pattern: "MicrosoftCorporationII.QuickAssist", name: "Asistencia rápida", what: "Control remoto de tu PC. Muy usado en estafas de 'soporte técnico'.", recommended: true },
    Bloat { pattern: "Microsoft.Windows.DevHome", name: "Dev Home", what: "Panel para programadores (retirado por Microsoft).", recommended: true },
    Bloat { pattern: "Microsoft.549981C3F5F10", name: "Cortana", what: "Asistente de voz antiguo.", recommended: true },
    Bloat { pattern: "Microsoft.Copilot", name: "Copilot (app)", what: "Asistente de IA de Microsoft.", recommended: false },
    Bloat { pattern: "MSTeams", name: "Microsoft Teams (personal)", what: "Chat de Teams preinstalado. Arranca con Windows.", recommended: false },
    Bloat { pattern: "MicrosoftTeams", name: "Microsoft Teams (antiguo)", what: "Versión antigua de Teams.", recommended: true },
    Bloat { pattern: "Microsoft.OutlookForWindows", name: "Outlook (nuevo)", what: "Nuevo Outlook preinstalado.", recommended: false },
    Bloat { pattern: "Microsoft.YourPhone", name: "Vincular móvil", what: "Conecta tu teléfono al PC. Útil si lo usas.", recommended: false },
    Bloat { pattern: "Microsoft.ZuneVideo", name: "Películas y TV", what: "Reproductor de vídeo antiguo.", recommended: false },
    Bloat { pattern: "Microsoft.MixedReality.Portal", name: "Portal de realidad mixta", what: "Solo para gafas de realidad mixta de Windows.", recommended: true },
    Bloat { pattern: "Microsoft.SkypeApp", name: "Skype", what: "Skype (cerrado por Microsoft en 2025).", recommended: true },
    Bloat { pattern: "Microsoft.Microsoft3DViewer", name: "Visor 3D", what: "Visor de modelos 3D.", recommended: true },
    Bloat { pattern: "*CandyCrush*", name: "Candy Crush", what: "Juego patrocinado instalado por Windows.", recommended: true },
    Bloat { pattern: "*Disney*", name: "Disney+", what: "App patrocinada.", recommended: true },
    Bloat { pattern: "*Facebook*", name: "Facebook", what: "App patrocinada.", recommended: true },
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
    Value::Array(
        BLOAT
            .iter()
            .filter(|b| installed.iter().any(|i| i == b.pattern))
            .map(|b| serde_json::json!({ "pattern": b.pattern, "name": b.name, "what": b.what, "recommended": b.recommended }))
            .collect(),
    )
}

pub fn remove_bloat(patterns: &[String]) -> Value {
    let mut results = vec![];
    for p in patterns {
        if !BLOAT.iter().any(|b| b.pattern == p) {
            continue; // solo patrones de nuestra lista
        }
        let script = format!("Get-AppxPackage {} | Remove-AppxPackage; 'ok'", ps::quote(p));
        let r = ps::run(&script);
        results.push(serde_json::json!({ "pattern": p, "ok": r.is_ok(), "message": r.err().unwrap_or_default() }));
    }
    Value::Array(results)
}
