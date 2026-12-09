//! Asistente BIOS: lee desde Windows el estado de XMP/EXPO, TPM y Secure Boot,
//! y permite reiniciar directamente en la configuración UEFI.
//!
//! XMP/EXPO, TPM y Secure Boot son ajustes del firmware de la placa base: Windows solo
//! puede leerlos. La única excepción probada es AMD Ryzen Master (2.14.1 o superior), que
//! activa EXPO desde Windows en Ryzen 7000/8000/9000 con DDR5; la interfaz lo ofrece cuando aplica.

use serde_json::{json, Value};
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

use crate::{ps, win};

#[link(name = "kernel32")]
extern "system" {
    fn GetFirmwareType(kind: *mut u32) -> i32;
}

#[link(name = "tbs")]
extern "system" {
    fn Tbsi_GetDeviceInfo(size: u32, info: *mut u32) -> u32;
}

/// "UEFI", "BIOS" (legado) o "?".
fn firmware() -> &'static str {
    let mut t = 0u32;
    if unsafe { GetFirmwareType(&mut t) } == 0 {
        return "?";
    }
    match t {
        1 => "BIOS",
        2 => "UEFI",
        _ => "?",
    }
}

/// Versión del TPM que Windows ve activo: Some(2) = TPM 2.0, Some(1) = TPM 1.2, None = no hay o está desactivado.
/// Usa la API TBS, que funciona sin permisos de administrador.
fn tpm_version() -> Option<u32> {
    let mut info = [1u32, 0, 0, 0]; // structVersion, tpmVersion, interfaceType, impRevision
    if unsafe { Tbsi_GetDeviceInfo(16, info.as_mut_ptr()) } != 0 {
        return None;
    }
    Some(info[1]).filter(|v| *v > 0)
}

fn secure_boot() -> Option<bool> {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\SecureBoot\State")
        .ok()?
        .get_value::<u32, _>("UEFISecureBootEnabled")
        .ok()
        .map(|v| v == 1)
}

/// Velocidad anunciada (MT/s) a partir del modelo del módulo, p. ej. AX5U6000C4816G → 6000,
/// CMK32GX5M2B6000C36 → 6000, F4-3600C16D → 3600, KF560C36BBE → 6000, CP2K16G56C46U5 → 5600.
pub fn rated_speed(part: &str) -> Option<u32> {
    let p = part.trim().to_uppercase();
    let b = p.as_bytes();
    // Kingston FURY: KF + generación + 2 dígitos de velocidad (KF560… = DDR5-6000, KF432… = DDR4-3200)
    if p.starts_with("KF") && b.len() > 5 && b[2..5].iter().all(u8::is_ascii_digit) {
        return Some(((b[3] - b'0') as u32 * 10 + (b[4] - b'0') as u32) * 100);
    }
    // Números de 4 cifras que son velocidades de memoria
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i - start == 4 {
                let n: u32 = p[start..i].parse().unwrap_or(0);
                if (2133..=9600).contains(&n) && (n % 100 == 0 || [2133, 2666, 2933, 3466].contains(&n)) {
                    return Some(n);
                }
            }
        } else {
            i += 1;
        }
    }
    // Crucial: …16G56C46… → 5600
    let w: Vec<char> = p.chars().collect();
    for k in 0..w.len().saturating_sub(3) {
        if w[k] == 'G' && w[k + 1].is_ascii_digit() && w[k + 2].is_ascii_digit() && w[k + 3] == 'C' {
            let n = (w[k + 1].to_digit(10)? * 10 + w[k + 2].to_digit(10)?) * 100;
            if (2100..=9600).contains(&n) {
                return Some(n);
            }
        }
    }
    None
}

const HW_PS: &str = r#"$b=Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$bi=Get-CimInstance Win32_BIOS | Select-Object -First 1
$c=Get-CimInstance Win32_Processor | Select-Object -First 1
$m=@(Get-CimInstance Win32_PhysicalMemory | ForEach-Object { [pscustomobject]@{ part=([string]$_.PartNumber).Trim(); maker=[string]$_.Manufacturer; slot=[string]$_.DeviceLocator; gb=[math]::Round($_.Capacity/1GB); jedec=[int]$_.Speed; configured=[int]$_.ConfiguredClockSpeed; type=[int]$_.SMBIOSMemoryType } })
[pscustomobject]@{ board_maker=[string]$b.Manufacturer; board=[string]$b.Product; bios=[string]$bi.SMBIOSBIOSVersion;
  bios_date= if($bi.ReleaseDate){ $bi.ReleaseDate.ToUniversalTime().ToString('yyyy-MM-dd') } else { '' }; cpu=([string]$c.Name).Trim(); ram=$m } | ConvertTo-Json -Compress -Depth 4"#;

pub fn info() -> Value {
    let mut v: Value = ps::run(HW_PS).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({}));
    if let Some(mods) = v.get_mut("ram").and_then(|r| r.as_array_mut()) {
        for m in mods {
            let rated = m["part"].as_str().and_then(rated_speed);
            m["rated"] = json!(rated);
            m["ddr"] = json!(match m["type"].as_i64() {
                Some(26) => "DDR4",
                Some(34) => "DDR5",
                _ => "",
            });
        }
    }
    v["firmware"] = json!(firmware());
    v["tpm"] = json!(tpm_version());
    v["secure_boot"] = json!(secure_boot());
    v["is_admin"] = json!(win::is_admin());
    v
}

/// Reinicia el equipo y entra directamente en la configuración UEFI (sin pulsar Supr/F2 al arrancar).
pub fn reboot_to_firmware() -> Result<String, String> {
    if firmware() != "UEFI" {
        return Err("Tu equipo arranca en modo BIOS antiguo: entra pulsando Supr o F2 justo al encenderlo.".into());
    }
    if !win::is_admin() {
        return Err("Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.".into());
    }
    ps::exec("shutdown.exe", &["/r", "/fw", "/t", "5", "/c", "Optimaizer: reiniciando en la BIOS/UEFI"])
        .map(|_| "El equipo se reiniciará en 5 segundos y entrará en la BIOS. Guarda tu trabajo.".into())
}

#[cfg(test)]
mod tests {
    use super::rated_speed;

    #[test]
    fn rated_speeds_from_part_numbers() {
        assert_eq!(rated_speed("AX5U6000C4816G-BLABRWH"), Some(6000)); // ADATA XPG
        assert_eq!(rated_speed("CMK32GX5M2B6000C36"), Some(6000)); // Corsair
        assert_eq!(rated_speed("F5-6000J3038F16G"), Some(6000)); // G.Skill DDR5
        assert_eq!(rated_speed("F4-3600C16-8GVKC"), Some(3600)); // G.Skill DDR4
        assert_eq!(rated_speed("KF560C36BBE-16"), Some(6000)); // Kingston FURY DDR5
        assert_eq!(rated_speed("KF432C16BB/8"), Some(3200)); // Kingston FURY DDR4
        assert_eq!(rated_speed("CP2K16G56C46U5"), Some(5600)); // Crucial Pro
        assert_eq!(rated_speed("CMK16GX4M2B3200C16"), Some(3200));
        assert_eq!(rated_speed("M323R2GA3BB0-CQKOD"), None); // módulo OEM sin velocidad en el nombre
        assert_eq!(rated_speed(""), None);
    }

    #[test]
    #[ignore]
    fn read_real_bios_info() {
        println!("{}", super::info());
    }
}
