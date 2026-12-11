//! Drivers: los instalados (con su antigüedad) y las actualizaciones que ofrece Windows Update.
//! Windows Update es la fuente oficial que reúne los drivers firmados por cada fabricante
//! (chipset, audio, red, Bluetooth, almacenamiento…). Las gráficas se actualizan mejor desde
//! la web de NVIDIA / AMD / Intel, que la interfaz enlaza.

use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::process::Command;

use crate::{ps, win};

/// Clases de dispositivo que importan para el rendimiento y la estabilidad.
const LIST_PS: &str = r#"
$want=@('DISPLAY','NET','MEDIA','SYSTEM','HDC','SCSIADAPTER','BLUETOOTH','USB','HIDCLASS','MOUSE','KEYBOARD','AUDIOENDPOINT')
$seen=@{}; $r=@()
foreach($d in Get-CimInstance Win32_PnPSignedDriver) {
  if(-not $d.DeviceName -or -not $d.DriverVersion -or -not ($want -contains $d.DeviceClass)) { continue }
  if("$($d.DeviceID)" -match '^(ROOT|SWD|SW)\\' -or $d.DeviceName -match 'WAN Miniport|Kernel Debug|Teredo|Virtual|Hyper-V') { continue }
  $k="$($d.DeviceName)|$($d.DriverVersion)"; if($seen[$k]) { continue }; $seen[$k]=1
  $r+=[pscustomobject]@{ name=$d.DeviceName; cls=[string]$d.DeviceClass; provider=[string]$d.DriverProviderName; version=$d.DriverVersion
    date= if($d.DriverDate) { $d.DriverDate.ToUniversalTime().ToString('yyyy-MM-dd') } else { '' } }
}
ConvertTo-Json @($r) -Compress
"#;

pub fn list_installed() -> Value {
    ps::run(LIST_PS)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| Value::Array(vec![]))
}

/// Ejecuta un script de PowerShell sin ventana y con límite de tiempo (Windows Update puede tardar).
fn ps_timed(script: &str, mins: u64) -> Result<String, String> {
    // Stop: si Windows Update falla (sin internet…), el script termina con error en vez de decir "todo al día".
    let full = format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Stop'; {script}");
    let wide: Vec<u8> = full.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let b64 = base64_encode(&wide);
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &b64])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|e| trf!("No se pudo iniciar PowerShell: {e}", "Couldn't start PowerShell: {e}"))?;
    // Se leen las salidas mientras corre: si se llenara el búfer, PowerShell se quedaría bloqueado hasta el límite de tiempo.
    let mut so = child.stdout.take().ok_or(tr!("Sin salida de PowerShell", "No output from PowerShell"))?;
    let mut se = child.stderr.take().ok_or(tr!("Sin salida de PowerShell", "No output from PowerShell"))?;
    let t_out = std::thread::spawn(move || { let mut b = vec![]; let _ = std::io::Read::read_to_end(&mut so, &mut b); b });
    let t_err = std::thread::spawn(move || { let mut b = vec![]; let _ = std::io::Read::read_to_end(&mut se, &mut b); b });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(mins * 60);
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = t_out.join();
            let _ = t_err.join();
            return Err(trf!(
                "Windows Update no respondió en {mins} minutos. Inténtalo más tarde.",
                "Windows Update didn't respond within {mins} minutes. Try again later."
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(400));
    };
    let text = win::decode_console(&t_out.join().unwrap_or_default());
    if !status.success() {
        let err = win::decode_console(&t_err.join().unwrap_or_default());
        let raw = if err.trim().is_empty() { &text } else { &err };
        return Err(ps::clean_ps_error(raw));
    }
    Ok(text.trim().to_string())
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

const SEARCH: &str = r#"$s=New-Object -ComObject Microsoft.Update.Session; $s.ClientApplicationID='Optimaizer'
$q=$s.CreateUpdateSearcher(); $q.Online=$true
$res=$q.Search("IsInstalled=0 and Type='Driver' and IsHidden=0")"#;

/// Busca en Windows Update drivers más nuevos para este equipo. Solo lee, no instala nada.
pub fn scan_updates() -> Result<Value, String> {
    let out = ps_timed(
        &format!(
            "{SEARCH}
$o=@(); foreach($u in $res.Updates) {{ $o+=[pscustomobject]@{{ id=$u.Identity.UpdateID; title=$u.Title; model=[string]$u.DriverModel;
  maker=[string]$u.DriverManufacturer; cls=[string]$u.DriverClass; size=[int64]$u.MaxDownloadSize;
  date= if($u.DriverVerDate) {{ ([datetime]$u.DriverVerDate).ToString('yyyy-MM-dd') }} else {{ '' }} }} }}
ConvertTo-Json @($o) -Compress"
        ),
        6,
    )?;
    serde_json::from_str(if out.is_empty() { "[]" } else { &out }).map_err(|_| tr!("Windows Update devolvió una respuesta que no se pudo leer", "Windows Update returned a response that couldn't be read").into())
}

/// Descarga e instala las actualizaciones de driver elegidas (por su UpdateID).
pub fn install_updates(ids: &[String]) -> Result<Value, String> {
    static BUSY: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let Ok(_guard) = BUSY.try_lock() else {
        return Err(tr!("Ya hay una instalación de drivers en curso.", "A driver installation is already running.").into());
    };
    if !win::is_admin() {
        return Err(tr!(
            "Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.",
            "Administrator rights needed: close Optimaizer and reopen it with right-click → Run as administrator."
        ).into());
    }
    let ids: Vec<String> = ids
        .iter()
        .filter(|i| i.len() == 36 && i.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
        .map(|i| format!("'{i}'"))
        .collect();
    if ids.is_empty() {
        return Err(tr!("No hay drivers seleccionados", "No drivers selected").into());
    }
    let out = ps_timed(
        &format!(
            "$want=@({}); {SEARCH}
$col=New-Object -ComObject Microsoft.Update.UpdateColl
foreach($u in $res.Updates) {{ if($want -contains $u.Identity.UpdateID) {{ if(-not $u.EulaAccepted) {{ $u.AcceptEula() }}; [void]$col.Add($u) }} }}
if($col.Count -eq 0) {{ [pscustomobject]@{{ reboot=$false; items=@() }} | ConvertTo-Json -Compress; exit }}
$d=$s.CreateUpdateDownloader(); $d.Updates=$col; [void]$d.Download()
$i=$s.CreateUpdateInstaller(); $i.Updates=$col; $ir=$i.Install()
$o=@(); for($k=0; $k -lt $col.Count; $k++) {{ $o+=[pscustomobject]@{{ id=$col.Item($k).Identity.UpdateID; title=$col.Item($k).Title; code=[int]$ir.GetUpdateResult($k).ResultCode }} }}
[pscustomobject]@{{ reboot=[bool]$ir.RebootRequired; items=@($o) }} | ConvertTo-Json -Compress -Depth 4",
            ids.join(",")
        ),
        45,
    )?;
    serde_json::from_str(&out).map_err(|_| tr!("La instalación terminó pero no se pudo leer el resultado", "The installation finished but the result couldn't be read").into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64() {
        assert_eq!(super::base64_encode(b"hola"), "aG9sYQ==");
        assert_eq!(super::base64_encode(b"abc"), "YWJj");
    }
}
