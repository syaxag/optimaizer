//! Detección de hardware y estado actual de Windows relevante para el rendimiento.

use serde_json::Value;

use crate::{ps, win};

const SYSINFO_PS: &str = r#"
$o=[ordered]@{}
try {
  $cpu=Get-CimInstance Win32_Processor -EA Stop | Select-Object -First 1
  $o.cpu=$cpu.Name.Trim(); $o.cores=[int]$cpu.NumberOfCores; $o.threads=[int]$cpu.NumberOfLogicalProcessors
  $o.cpu_mhz=[int]$cpu.MaxClockSpeed
} catch {}
try {
  $vcs=@(Get-CimInstance Win32_VideoController -EA Stop | Where-Object { $_.Name -notmatch 'Basic Display|Remote|Virtual|Parsec|Meta' })
  $o.gpus=@($vcs | ForEach-Object { $_.Name })
  $o.gpu_drivers=@($vcs | ForEach-Object { [pscustomobject]@{ name=$_.Name; version=$_.DriverVersion; date= if ($_.DriverDate) { $_.DriverDate.ToUniversalTime().ToString('yyyy-MM-dd') } else { '' } } })
} catch {}
try {
  $mem=@(Get-CimInstance Win32_PhysicalMemory -EA Stop)
  $o.ram_modules=$mem.Count
  $o.ram_speed=[int]($mem | Measure-Object Speed -Maximum).Maximum
  $o.ram_configured=[int]($mem | Measure-Object ConfiguredClockSpeed -Minimum).Minimum
  $o.ram_parts=@($mem | ForEach-Object { ([string]$_.PartNumber).Trim() })
} catch {}
try {
  $cv=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -EA Stop
  $o.os=$cv.ProductName; $o.build=[int]$cv.CurrentBuild; $o.ubr=[int]$cv.UBR; $o.display_version=$cv.DisplayVersion
  if ($o.build -ge 22000) { $o.os = $o.os -replace 'Windows 10','Windows 11' }
} catch {}
try { $o.chassis=@((Get-CimInstance Win32_SystemEnclosure -EA Stop).ChassisTypes) } catch {}
try { $o.model=(Get-CimInstance Win32_ComputerSystem -EA Stop).Model } catch {}
# Nombre visible: el de la pantalla de inicio de sesion (cuenta Microsoft incluida), luego el nombre completo local
$o.user=''
try {
  $sids=@()
  try { $e=Get-CimInstance Win32_Process -Filter "Name='explorer.exe'" -EA Stop | Select-Object -First 1; if ($e) { $sids+=[string](Invoke-CimMethod -InputObject $e -MethodName GetOwnerSid).Sid } } catch {}
  $sids+=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
  $sd=@(Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI\SessionData' -EA Stop | ForEach-Object { Get-ItemProperty $_.PSPath })
  foreach ($s in $sids) { $m=$sd | Where-Object { $_.LoggedOnUserSID -eq $s -and $_.LoggedOnDisplayName } | Select-Object -First 1; if ($m) { $o.user=[string]$m.LoggedOnDisplayName; break } }
  if (-not $o.user.Trim()) { $l=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI' -EA Stop; if ($sids -contains $l.LastLoggedOnUserSID) { $o.user=[string]$l.LastLoggedOnDisplayName } }
} catch {}
if (-not $o.user.Trim()) { try { $o.user=[string](Get-LocalUser -Name $env:USERNAME -EA Stop).FullName } catch {} }
if (-not $o.user.Trim()) { $o.user=$env:USERNAME }
try {
  $d=Get-PSDrive -Name $env:SystemDrive.Substring(0,1) -EA Stop
  $o.disk_free=[int64]$d.Free; $o.disk_total=[int64]($d.Free+$d.Used)
} catch {}
# Consultas CIM directas: los cmdlets Get-Partition / Get-PhysicalDisk / Get-NetAdapter tardan segundos en cargar al abrir.
try { $st='root/Microsoft/Windows/Storage'; $n=(Get-CimInstance -Namespace $st -ClassName MSFT_Partition -Filter "DriveLetter='$($env:SystemDrive.Substring(0,1))'" -EA Stop | Select-Object -First 1).DiskNumber; $mt=[string](Get-CimInstance -Namespace $st -ClassName MSFT_PhysicalDisk -Filter "DeviceId='$n'" -EA Stop | Select-Object -First 1).MediaType; $o.disk_type=switch ($mt) { '3' {'HDD'} '4' {'SSD'} '5' {'SCM'} '0' {'Unspecified'} default {$mt} } } catch { $o.disk_type='' }
try { $dg=Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard -EA Stop; $o.hvci_running=[bool]($dg.SecurityServicesRunning -contains 2); $o.vbs_status=[int]$dg.VirtualizationBasedSecurityStatus; $o.mbec=[bool]($dg.AvailableSecurityProperties -contains 7) } catch { $o.hvci_running=$null; $o.vbs_status=$null; $o.mbec=$null }
$o.hags=(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -EA SilentlyContinue).HwSchMode
$gm=(Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -EA SilentlyContinue).AutoGameModeEnabled
$o.game_mode= if ($null -eq $gm) { 1 } else { [int]$gm }
$dvr=(Get-ItemProperty 'HKCU:\System\GameConfigStore' -EA SilentlyContinue).GameDVR_Enabled
$o.game_dvr= if ($null -eq $dvr) { 1 } else { [int]$dvr }
# Para las reglas de «En tu PC»: solo lectura, y nada de esto se comparte (bench.rs elige sus campos uno a uno).
$o.wired_nic=[bool](Get-CimInstance -Namespace root/StandardCimv2 -ClassName MSFT_NetAdapter -Filter "ConnectorPresent=TRUE AND NdisPhysicalMedium=14" -EA SilentlyContinue)
$o.printers=@(Get-CimInstance Win32_Printer -EA SilentlyContinue | Where-Object { $_.Name -notmatch 'Microsoft|OneNote|Fax|PDF|XPS|AnyDesk|Send To' } | ForEach-Object { $_.Name })
$o.xbox_app=Test-Path "$env:LOCALAPPDATA\Packages\Microsoft.GamingApp_8wekyb3d8bbwe"
$o.vanguard=[bool](Get-Service vgc -EA SilentlyContinue)
$vm=@()
if (Get-Service LxssManager,WslService -EA SilentlyContinue) { $vm+='WSL' }
if (Get-Service vmms -EA SilentlyContinue) { $vm+='Hyper-V' }
$un=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*' -EA SilentlyContinue
if ($un | Where-Object { $_.DisplayName -like 'Docker Desktop*' }) { $vm+='Docker' }
if ($un | Where-Object { $_.DisplayName -like 'BlueStacks*' }) { $vm+='BlueStacks' }
$o.virt=$vm
$o.shares=@(Get-CimInstance Win32_Share -EA SilentlyContinue | Where-Object { $_.Type -eq 0 -and $_.Name -notmatch '\$$' } | ForEach-Object { $_.Name })
$hf=Get-Item -Force "$env:SystemDrive\hiberfil.sys" -EA SilentlyContinue
$o.hiberfil= if ($hf) { [int64]$hf.Length } else { [int64]0 }
$o.ram_widgets=[int64](Get-Process Widgets,WidgetService -EA SilentlyContinue | Measure-Object WorkingSet64 -Sum).Sum
try {
  $p=powercfg /getactivescheme
  if ($p -match '([0-9a-fA-F-]{36})\s+\((.+)\)') { $o.power_guid=$Matches[1]; $o.power_name=$Matches[2] }
} catch {}
$o | ConvertTo-Json -Compress -Depth 3
"#;

const DESKTOP_CHASSIS: &[i64] = &[3, 4, 5, 6, 7, 13, 15, 16, 35, 36];
const LAPTOP_CHASSIS: &[i64] = &[8, 9, 10, 11, 12, 14, 18, 21, 30, 31, 32];
static IS_LAPTOP: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// `true` si el equipo es portátil (teniendo en cuenta torres con SAI/UPS por USB cuando ya se leyó el chasis).
pub fn is_laptop_cached() -> bool {
    match IS_LAPTOP.load(std::sync::atomic::Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => win::has_battery(),
    }
}

pub fn info() -> Value {
    crate::game::restore_leftover_plan();
    let mut v: Value = ps::run(SYSINFO_PS)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    let chassis_laptop = v["chassis"]
        .as_array()
        .map(|a| a.iter().any(|c| c.as_i64().map(|n| LAPTOP_CHASSIS.contains(&n)).unwrap_or(false)))
        .unwrap_or(false);
    let (total, avail, load) = win::memory();
    if !v.is_object() {
        v = serde_json::json!({});
    }
    let obj = v.as_object_mut().expect("object");
    // Una torre con un SAI (UPS) por USB también «tiene batería»: si la caja dice sobremesa, es sobremesa.
    let chassis_desktop = obj.get("chassis").and_then(|c| c.as_array())
        .map(|a| a.iter().any(|c| c.as_i64().map(|n| DESKTOP_CHASSIS.contains(&n)).unwrap_or(false)))
        .unwrap_or(false);
    let is_laptop = chassis_laptop || (win::has_battery() && !chassis_desktop);
    IS_LAPTOP.store(if is_laptop { 2 } else { 1 }, std::sync::atomic::Ordering::Relaxed);
    obj.insert("is_laptop".into(), Value::from(is_laptop));
    obj.insert("on_ac".into(), Value::from(win::on_ac_power()));
    obj.insert("ram_total".into(), Value::from(total));
    obj.insert("ram_avail".into(), Value::from(avail));
    obj.insert("ram_load".into(), Value::from(load));
    // Velocidad anunciada del kit (la más baja de los módulos), leída del modelo: sirve para saber si XMP/EXPO está apagado.
    // Basta con un módulo reconocido: los de un mismo PC suelen ser del mismo kit.
    let rated = obj.get("ram_parts").and_then(|p| p.as_array()).and_then(|a| {
        a.iter().filter_map(|p| p.as_str().and_then(crate::bios::rated_speed)).min()
    });
    obj.insert("ram_rated".into(), serde_json::json!(rated));
    obj.insert("is_admin".into(), Value::from(win::is_admin()));
    if let Some((hz, max, w, h)) = win::display_refresh() {
        obj.insert("refresh_hz".into(), Value::from(hz));
        obj.insert("refresh_max".into(), Value::from(max));
        obj.insert("resolution".into(), Value::from(format!("{w}x{h}")));
    }
    obj.insert("displays".into(), serde_json::json!(win::all_displays()));
    obj.insert("rebar".into(), serde_json::json!(win::gpu_rebar_status()));
    obj.insert("monitors".into(), Value::from(win::monitor_count()));
    v
}
