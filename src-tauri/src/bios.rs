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

/// Velocidades "raras" que se abrevian en los modelos (26 → 2666, 293 → 2933…).
fn speed_from_code(n: u32) -> u32 {
    match n {
        21 | 213 => 2133,
        26 | 266 => 2666,
        29 | 293 => 2933,
        34 | 346 => 3466,
        n if n < 100 => n * 100,
        n => n * 10,
    }
}

fn valid_speed(n: u32) -> bool {
    (2133..=9600).contains(&n) && (n.is_multiple_of(100) || [2133, 2666, 2933, 3466].contains(&n))
}

/// Velocidad para la que se fabricó el módulo (MT/s), leída de su modelo. Cubre los formatos de ADATA/XPG,
/// Corsair, G.Skill, Kingston (FURY, HyperX, ValueRAM), Crucial, Patriot, TeamGroup y los módulos de fábrica
/// de Samsung, SK Hynix y Micron. Ej.: AX4U320016G16A → 3200, KF560C36BBE → 6000, HMA81GU6CJR8N-XN → 3200.
pub fn rated_speed(part: &str) -> Option<u32> {
    let p = part.trim().to_uppercase();
    let b = p.as_bytes();
    let digits = |from: usize, n: usize| -> Option<u32> {
        let d = b.get(from..from + n)?;
        d.iter().all(u8::is_ascii_digit).then(|| p[from..from + n].parse().ok()).flatten()
    };
    // Kingston FURY (KF) y HyperX (HX): generación + 2 cifras de velocidad (KF560… = 6000, HX426… = 2666)
    // …o la velocidad entera con 4 cifras (KF3200C16D4/8GX → 3200, KF3600C17D4 → 3600), habitual en DDR4.
    if p.starts_with("KF") || p.starts_with("HX") {
        if let Some(n) = digits(2, 4).filter(|n| valid_speed(*n)) {
            return Some(n);
        }
    }
    if (p.starts_with("KF") || p.starts_with("HX")) && digits(2, 3).is_some() {
        return Some(speed_from_code(digits(3, 2)?));
    }
    // Kingston ValueRAM: KVR32N22S8 → 3200, KVR26S19S8 → 2666
    if p.starts_with("KVR") {
        if let Some(n) = digits(3, 2) {
            return Some(speed_from_code(n));
        }
    }
    // ADATA/XPG: AX4U3200…, AD4U2666…, AX5U6000… (la velocidad va pegada a la capacidad)
    if (p.starts_with("AX") || p.starts_with("AD")) && b.len() > 8 && b[3] == b'U' {
        if let Some(n) = digits(4, 4).filter(|n| valid_speed(*n)) {
            return Some(n);
        }
    }
    // SK Hynix de fábrica: HMA81GU6CJR8N-XN → 3200
    if p.starts_with("HMA") {
        if let Some(code) = p.rsplit('-').next() {
            let n = match code.get(..2) {
                Some("XN") => 3200,
                Some("WM") => 2933,
                Some("VK") => 2666,
                Some("UH") => 2400,
                Some("TF") => 2133,
                _ => 0,
            };
            if n > 0 {
                return Some(n);
            }
        }
    }
    // Samsung DDR4 de fábrica: M378A1K43DB2-CWE → 3200
    if p.starts_with('M') && p.get(4..5) == Some("A") {
        if let Some(code) = p.rsplit('-').next() {
            let n = match code.get(..3) {
                Some("CWE") => 3200,
                Some("CVF") => 2933,
                Some("CTD") => 2666,
                Some("CRC") => 2400,
                Some("CPB") => 2133,
                _ => 0,
            };
            if n > 0 {
                return Some(n);
            }
        }
    }
    // Micron de fábrica: MTA8ATF1G64AZ-3G2E1 → 3200, -2G6 → 2666
    if p.starts_with("MTA") {
        if let Some(i) = p.rfind('-') {
            if b.get(i + 2) == Some(&b'G') {
                if let (Some(x), Some(y)) = (digits(i + 1, 1), digits(i + 3, 1)) {
                    return Some(speed_from_code(x * 10 + y));
                }
            }
        }
    }
    // Crucial DDR4: CT16G4DFRA32A → 3200, CT8G4DFS8266 → 2666
    if p.starts_with("CT") && p.contains("G4") {
        let base = p.split('.').next().unwrap_or(&p); // CT16G4DFRA32A.C16FP → CT16G4DFRA32A
        if base.is_ascii() {
            let t = &base[base.len().saturating_sub(3)..];
            if t.ends_with('A') && t.len() >= 2 {
                if let Ok(n) = t[..2].parse::<u32>() {
                    return Some(speed_from_code(n));
                }
            } else if let Ok(n) = t.parse::<u32>() {
                let n = speed_from_code(n);
                if valid_speed(n) {
                    return Some(n);
                }
            }
        }
    }
    // Cifras seguidas: un número de 4 cifras que sea una velocidad (F4-3600C16, CMK32GX5M2B6000C36, TF3D416G3200HC16)
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i - start == 4 {
                let n: u32 = p[start..i].parse().unwrap_or(0);
                if valid_speed(n) {
                    return Some(n);
                }
            }
            // Patriot y otras: 3 cifras + C + latencia (PVS416G320C6 → 3200)
            if i - start == 3 && b.get(i) == Some(&b'C') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
                let n = speed_from_code(p[start..i].parse().unwrap_or(0));
                if valid_speed(n) {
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
    // Si el modelo trae la velocidad en texto (p. ej. "DDR4 3200"), el bucle de arriba ya la encontró.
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
    v["rebar"] = json!(win::gpu_rebar_status());
    v["is_admin"] = json!(win::is_admin());
    v
}

/// Reinicia el equipo y entra directamente en la configuración UEFI (sin pulsar Supr/F2 al arrancar).
pub fn reboot_to_firmware() -> Result<String, String> {
    if firmware() != "UEFI" {
        return Err(tr!(
            "Tu equipo arranca en modo BIOS antiguo: entra pulsando Supr o F2 justo al encenderlo.",
            "Your PC boots in legacy BIOS mode: enter it by pressing Del or F2 right when you turn it on."
        )
        .into());
    }
    if !win::is_admin() {
        return Err(tr!(
            "Necesita permisos: cierra Optimaizer y ábrelo con clic derecho → Ejecutar como administrador.",
            "Administrator rights needed: close Optimaizer and reopen it with right-click → Run as administrator."
        ).into());
    }
    ps::exec("shutdown.exe", &["/r", "/fw", "/t", "5", "/c", tr!("Optimaizer: reiniciando en la BIOS/UEFI", "Optimaizer: restarting into the BIOS/UEFI")])
        .map(|_| tr!("El equipo se reiniciará en 5 segundos y entrará en la BIOS. Guarda tu trabajo.", "Your PC will restart in 5 seconds and enter the BIOS. Save your work.").into())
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
        assert_eq!(rated_speed("AX4U320016G16A-BT60"), Some(3200)); // ADATA XPG DDR4 (velocidad pegada)
        assert_eq!(rated_speed("AD4U266638G19-B"), Some(2666));
        assert_eq!(rated_speed("DDR4 3200"), Some(3200));
        assert_eq!(rated_speed("KF426C16BB/8"), Some(2666));
        assert_eq!(rated_speed("HX432C16FB3/8"), Some(3200)); // HyperX
        assert_eq!(rated_speed("KVR32N22S8/8"), Some(3200)); // ValueRAM
        assert_eq!(rated_speed("PVS416G320C6K"), Some(3200)); // Patriot
        assert_eq!(rated_speed("TF3D416G3200HC16F01"), Some(3200)); // TeamGroup
        assert_eq!(rated_speed("CT16G4DFRA32A.C16FP"), Some(3200)); // Crucial con sufijo de lote
        assert_eq!(rated_speed("CT16G4DFRA32A"), Some(3200));
        assert_eq!(rated_speed("CT8G4DFS8266"), Some(2666));
        assert_eq!(rated_speed("HMA81GU6CJR8N-XN"), Some(3200)); // SK Hynix
        assert_eq!(rated_speed("M378A1K43DB2-CWE"), Some(3200)); // Samsung
        assert_eq!(rated_speed("MTA8ATF1G64AZ-3G2E1"), Some(3200)); // Micron
        assert_eq!(rated_speed("MTA8ATF1G64AZ-2G6E1"), Some(2666));
        assert_eq!(rated_speed(""), None);
    }

    #[test]
    #[ignore]
    fn read_real_bios_info() {
        println!("{}", super::info());
    }
}
