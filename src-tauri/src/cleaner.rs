//! Limpieza de basura: temporales, cachés, reportes de error, papelera, etc.
//! Solo se borra el CONTENIDO de carpetas conocidas; los archivos en uso se saltan.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{ps, win};

#[derive(Clone, Serialize)]
pub struct Target {
    pub id: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub description: &'static str,
    pub description_en: &'static str,
    /// Perfil mínimo que lo incluye (0 = solo manual)
    pub level: u8,
    pub paths: &'static [&'static str],
}

/// Rutas con variables de entorno `%VAR%` y comodines `*` dentro de un segmento.
/// Si el último segmento lleva `*` se borran archivos sueltos que coinciden; si no, el contenido de la carpeta.
pub const TARGETS: &[Target] = &[
    Target {
        id: "user_temp",
        name: "Archivos temporales del usuario",
        name_en: "User temporary files",
        description: "Carpeta %TEMP%: restos de instaladores y programas. Lo de las últimas 24 horas no se toca, por si algo lo está usando.",
        description_en: "%TEMP% folder: leftovers from installers and programs. Anything from the last 24 hours is left alone, in case something is using it.",
        level: 1,
        paths: &["%TEMP%"],
    },
    Target {
        id: "win_temp",
        name: "Temporales de Windows",
        name_en: "Windows temporary files",
        description: "C:\\Windows\\Temp. Lo de las últimas 24 horas no se toca.",
        description_en: "C:\\Windows\\Temp. Anything from the last 24 hours is left alone.",
        level: 1,
        paths: &["%SystemRoot%\\Temp"],
    },
    Target {
        id: "crash",
        name: "Reportes de error y volcados",
        name_en: "Error reports and dumps",
        description: "Informes de Windows Error Reporting y minidumps de cuelgues antiguos.",
        description_en: "Windows Error Reporting reports and minidumps from old crashes.",
        level: 1,
        paths: &[
            "%ProgramData%\\Microsoft\\Windows\\WER\\ReportArchive",
            "%ProgramData%\\Microsoft\\Windows\\WER\\ReportQueue",
            "%LOCALAPPDATA%\\CrashDumps",
            "%SystemRoot%\\Minidump",
            "%SystemRoot%\\LiveKernelReports\\*.dmp",
        ],
    },
    Target {
        id: "thumbs",
        name: "Caché de miniaturas",
        name_en: "Thumbnail cache",
        description: "Windows la regenera sola. Útil si las miniaturas se ven mal.",
        description_en: "Windows rebuilds it by itself. Useful if thumbnails look wrong.",
        level: 1,
        paths: &["%LOCALAPPDATA%\\Microsoft\\Windows\\Explorer\\thumbcache_*.db", "%LOCALAPPDATA%\\Microsoft\\Windows\\Explorer\\iconcache_*.db"],
    },
    Target {
        id: "wu_cache",
        name: "Descargas de Windows Update",
        name_en: "Windows Update downloads",
        description: "Paquetes de actualización ya instalados (SoftwareDistribution\\Download).",
        description_en: "Update packages that are already installed (SoftwareDistribution\\Download).",
        level: 2,
        paths: &["%SystemRoot%\\SoftwareDistribution\\Download"],
    },
    Target {
        id: "delivery",
        name: "Caché de Optimización de distribución",
        name_en: "Delivery Optimization cache",
        description: "Copias de actualizaciones compartidas P2P.",
        description_en: "Copies of updates shared P2P.",
        level: 2,
        paths: &["%SystemRoot%\\ServiceProfiles\\NetworkService\\AppData\\Local\\Microsoft\\Windows\\DeliveryOptimization\\Cache"],
    },
    Target {
        id: "browsers",
        name: "Caché de navegadores",
        name_en: "Browser cache",
        description: "Chrome, Edge, Brave, Opera GX y Firefox. NO borra contraseñas, cookies ni historial. Cierra el navegador antes.",
        description_en: "Chrome, Edge, Brave, Opera GX and Firefox. Does NOT delete passwords, cookies or history. Close the browser first.",
        level: 2,
        paths: &[
            "%LOCALAPPDATA%\\Google\\Chrome\\User Data\\*\\Cache",
            "%LOCALAPPDATA%\\Google\\Chrome\\User Data\\*\\Code Cache",
            "%LOCALAPPDATA%\\Google\\Chrome\\User Data\\*\\GPUCache",
            "%LOCALAPPDATA%\\Microsoft\\Edge\\User Data\\*\\Cache",
            "%LOCALAPPDATA%\\Microsoft\\Edge\\User Data\\*\\Code Cache",
            "%LOCALAPPDATA%\\Microsoft\\Edge\\User Data\\*\\GPUCache",
            "%LOCALAPPDATA%\\BraveSoftware\\Brave-Browser\\User Data\\*\\Cache",
            "%LOCALAPPDATA%\\BraveSoftware\\Brave-Browser\\User Data\\*\\Code Cache",
            "%LOCALAPPDATA%\\Opera Software\\Opera GX Stable\\Cache",
            "%LOCALAPPDATA%\\Mozilla\\Firefox\\Profiles\\*\\cache2",
        ],
    },
    Target {
        id: "apps_cache",
        name: "Caché de Discord, Steam y Spotify",
        name_en: "Discord, Steam and Spotify cache",
        description: "Cachés web de launchers y apps. Se regeneran solas.",
        description_en: "Web caches of launchers and apps. They rebuild by themselves.",
        level: 2,
        paths: &[
            "%APPDATA%\\discord\\Cache",
            "%APPDATA%\\discord\\Code Cache",
            "%APPDATA%\\discord\\GPUCache",
            "%LOCALAPPDATA%\\Steam\\htmlcache\\Cache*",
            "%LOCALAPPDATA%\\Steam\\htmlcache\\Code Cache",
            "%LOCALAPPDATA%\\Steam\\htmlcache\\GPUCache",
            "%LOCALAPPDATA%\\Spotify\\Data",
            "%LOCALAPPDATA%\\EpicGamesLauncher\\Saved\\webcache*\\Cache*",
            "%LOCALAPPDATA%\\EpicGamesLauncher\\Saved\\webcache*\\Code Cache",
            "%LOCALAPPDATA%\\EpicGamesLauncher\\Saved\\webcache*\\GPUCache",
        ],
    },
    Target {
        id: "shaders",
        name: "Caché de shaders de la GPU",
        name_en: "GPU shader cache",
        description: "DirectX, NVIDIA, AMD e Intel. Solo recomendable tras actualizar el driver o si un juego tiene artefactos: la primera partida recompilará shaders (tirones temporales).",
        description_en: "DirectX, NVIDIA, AMD and Intel. Only recommended after updating the driver or if a game shows artifacts: the first match will recompile shaders (temporary stutters).",
        level: 0,
        paths: &[
            "%LOCALAPPDATA%\\D3DSCache",
            "%LOCALAPPDATA%\\NVIDIA\\DXCache",
            "%LOCALAPPDATA%\\NVIDIA\\GLCache",
            "%ProgramData%\\NVIDIA Corporation\\NV_Cache",
            "%LOCALAPPDATA%\\AMD\\DxCache",
            "%LOCALAPPDATA%\\AMD\\DxcCache",
            "%LOCALAPPDATA%\\AMD\\VkCache",
            "%LOCALAPPDATA%\\AMD\\GLCache",
            "%LOCALAPPDATA%\\Intel\\ShaderCache",
        ],
    },
    Target {
        id: "recycle",
        name: "Papelera de reciclaje",
        name_en: "Recycle Bin",
        description: "Vacía la papelera de todas las unidades. No se puede deshacer.",
        description_en: "Empties the Recycle Bin on all drives. Can't be undone.",
        level: 0,
        paths: &[],
    },
];

#[derive(Serialize)]
pub struct ScanItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub level: u8,
    pub bytes: u64,
    pub files: u64,
    /// Necesita administrador para leer/borrar todo
    pub admin: bool,
    /// Programas abiertos que bloquean parte de esta caché
    pub running: Vec<String>,
}

/// Cachés de carpetas del sistema: sin administrador no se pueden leer ni borrar.
fn needs_admin(id: &str) -> bool {
    matches!(id, "win_temp" | "wu_cache" | "delivery" | "crash")
}

/// Procesos que mantienen abiertos los archivos de cada caché (nombre del .exe, nombre visible).
fn blockers(id: &str) -> &'static [(&'static str, &'static str)] {
    match id {
        "browsers" => &[("chrome.exe", "Chrome"), ("msedge.exe", "Edge"), ("brave.exe", "Brave"), ("opera.exe", "Opera GX"), ("firefox.exe", "Firefox")],
        "apps_cache" => &[("discord.exe", "Discord"), ("steamwebhelper.exe", "Steam"), ("spotify.exe", "Spotify"), ("epicgameslauncher.exe", "Epic Games")],
        _ => &[],
    }
}

/// Nombres (en minúsculas) de los procesos en ejecución.
fn running_processes() -> Vec<String> {
    ps::exec("tasklist.exe", &["/FO", "CSV", "/NH"])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split(',').next())
        .map(|n| n.trim_matches('"').to_ascii_lowercase())
        .collect()
}

fn running_for(id: &str, procs: &[String]) -> Vec<String> {
    blockers(id).iter().filter(|(exe, _)| procs.iter().any(|p| p == exe)).map(|(_, name)| name.to_string()).collect()
}

fn expand_env(p: &str) -> String {
    let mut out = String::new();
    let mut rest = p;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('%') {
            let var = &after[..end];
            out.push_str(&std::env::var(var).unwrap_or_default());
            rest = &after[end + 1..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

/// Carpetas que nunca se vacían enteras, por mal configurada que esté una variable de entorno: la raíz de un disco,
/// las carpetas de usuario y de sistema, y cualquier carpeta que las contenga.
fn is_protected(p: &Path) -> bool {
    let norm = |s: &str| s.trim_end_matches('\\').to_ascii_lowercase();
    let target = norm(&p.to_string_lossy());
    // Raíz de unidad («D:» o «D:\») o algo sin carpeta debajo.
    if target.split('\\').filter(|s| !s.is_empty()).count() < 2 {
        return true;
    }
    let mut vital: Vec<String> = ["USERPROFILE", "SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "LOCALAPPDATA", "APPDATA", "PUBLIC", "SystemDrive"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .filter(|v| !v.is_empty())
        .map(|v| norm(&v))
        .collect();
    if let Ok(root) = std::env::var("SystemRoot") {
        vital.push(norm(&format!("{root}\\System32")));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        for sub in ["Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music", "OneDrive"] {
            vital.push(norm(&format!("{home}\\{sub}")));
        }
    }
    vital.iter().any(|v| target == *v || v.starts_with(&format!("{target}\\")))
}

/// ¿Hay algo de las últimas 24 h en cualquier parte de esta carpeta? Entonces se deja entera (un programa abierto
/// puede estar usando sus archivos viejos aunque no estén bloqueados).
fn tree_has_recent(p: &Path, depth: u8) -> bool {
    let Ok(rd) = fs::read_dir(p) else { return true };
    for e in rd.flatten() {
        if is_recent(&e) {
            return true;
        }
        let Ok(ft) = e.file_type() else { return true };
        if ft.is_dir() && !ft.is_symlink() && (depth >= 8 || tree_has_recent(&e.path(), depth + 1)) {
            return true;
        }
    }
    false
}

fn wildcard(pattern: &str, name: &str) -> bool {
    let p = pattern.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    let parts: Vec<&str> = p.split('*').collect();
    if parts.len() == 1 {
        return p == n;
    }
    let mut pos = 0;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        match n[pos..].find(part) {
            Some(idx) => {
                if i == 0 && idx != 0 {
                    return false;
                }
                pos += idx + part.len();
            }
            None => return false,
        }
    }
    parts.last().map(|l| l.is_empty() || n.ends_with(l)).unwrap_or(true)
}

/// Resuelve un patrón a rutas reales. Devuelve (ruta, es_archivo_suelto).
fn resolve(pattern: &str) -> Vec<(PathBuf, bool)> {
    let expanded = expand_env(pattern);
    let segs: Vec<&str> = expanded.split('\\').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() || expanded.starts_with('\\') {
        return vec![];
    }
    // %TEMP% puede apuntar a cualquier sitio (un disco RAM, D:\). Solo se limpia si parece de verdad una carpeta temporal.
    if pattern.to_ascii_uppercase().starts_with("%TEMP%") {
        let base = expand_env("%TEMP%");
        let last = base.trim_end_matches('\\').rsplit('\\').next().unwrap_or("").to_ascii_lowercase();
        if !(last.contains("temp") || last.contains("tmp")) || is_protected(Path::new(&base)) {
            return vec![];
        }
    }
    let mut current = vec![PathBuf::from(format!("{}\\", segs[0]))];
    for (i, seg) in segs.iter().enumerate().skip(1) {
        let last = i == segs.len() - 1;
        let mut next = vec![];
        for base in &current {
            if seg.contains('*') {
                if let Ok(rd) = fs::read_dir(base) {
                    for e in rd.flatten() {
                        if wildcard(seg, &e.file_name().to_string_lossy()) {
                            next.push(e.path());
                        }
                    }
                }
            } else {
                next.push(base.join(seg));
            }
        }
        current = next;
        let _ = last;
    }
    let file_mode = segs.last().map(|s| s.contains('*')).unwrap_or(false);
    current
        .into_iter()
        .filter(|p| p.exists() && !is_protected(p))
        .map(|p| {
            let is_file = file_mode && p.is_file();
            (p, is_file)
        })
        .collect()
}

/// En las carpetas temporales no se toca lo creado o cambiado en las últimas 24 h: puede ser de un instalador
/// o un programa que está en marcha ahora mismo (borrárselo lo rompería).
const KEEP_RECENT_SECS: u64 = 24 * 3600;
fn keeps_recent(target_id: &str) -> bool {
    matches!(target_id, "user_temp" | "win_temp")
}
fn is_recent(e: &fs::DirEntry) -> bool {
    let Ok(m) = e.metadata() else { return true };
    let fresh = |t: std::io::Result<std::time::SystemTime>| {
        t.ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() < KEEP_RECENT_SECS).unwrap_or(false)
    };
    fresh(m.modified()) || fresh(m.created())
}

fn dir_size(p: &Path, bytes: &mut u64, files: &mut u64, keep_recent: bool) {
    let Ok(rd) = fs::read_dir(p) else { return };
    for e in rd.flatten() {
        if keep_recent && is_recent(&e) {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue; // nunca seguir enlaces/junctions
        }
        if ft.is_dir() {
            if keep_recent && tree_has_recent(&e.path(), 0) {
                continue;
            }
            dir_size(&e.path(), bytes, files, keep_recent);
        } else if let Ok(m) = e.metadata() {
            *bytes += m.len();
            *files += 1;
        }
    }
}

fn measure(t: &Target) -> (u64, u64) {
    if t.id == "recycle" {
        return win::recycle_bin_size();
    }
    let (mut bytes, mut files) = (0, 0);
    for pat in t.paths {
        for (p, is_file) in resolve(pat) {
            if is_file {
                if let Ok(m) = fs::metadata(&p) {
                    bytes += m.len();
                    files += 1;
                }
            } else {
                dir_size(&p, &mut bytes, &mut files, keeps_recent(t.id));
            }
        }
    }
    (bytes, files)
}

pub fn scan() -> Vec<ScanItem> {
    let procs = running_processes();
    let en = crate::i18n::en();
    TARGETS
        .iter()
        .map(|t| {
            let (bytes, files) = measure(t);
            ScanItem {
                id: t.id.into(),
                name: if en { t.name_en } else { t.name }.into(),
                description: if en { t.description_en } else { t.description }.into(),
                level: t.level,
                bytes,
                files,
                admin: needs_admin(t.id),
                running: running_for(t.id, &procs),
            }
        })
        .collect()
}

/// Borra un archivo; si es de solo lectura, quita el atributo y lo reintenta.
fn remove_file(path: &Path) -> bool {
    if fs::remove_file(path).is_ok() {
        return true;
    }
    if let Ok(m) = fs::metadata(path) {
        let mut perm = m.permissions();
        if perm.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            if fs::set_permissions(path, perm).is_ok() {
                return fs::remove_file(path).is_ok();
            }
        }
    }
    false
}

/// Borra el contenido de `p` (no la carpeta). Devuelve bytes liberados.
fn wipe_dir(p: &Path, keep_recent: bool) -> u64 {
    let mut freed = 0;
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    for e in rd.flatten() {
        if keep_recent && is_recent(&e) {
            continue;
        }
        let path = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            let _ = fs::remove_dir(&path).or_else(|_| fs::remove_file(&path));
            continue;
        }
        if ft.is_dir() {
            if keep_recent && tree_has_recent(&path, 0) {
                continue;
            }
            freed += wipe_dir(&path, keep_recent);
            let _ = fs::remove_dir(&path);
        } else {
            let len = e.metadata().map(|m| m.len()).unwrap_or(0);
            if remove_file(&path) {
                freed += len;
            }
        }
    }
    freed
}

#[derive(Serialize)]
pub struct CleanResult {
    pub id: String,
    pub freed: u64,
    /// Lo que no se pudo borrar (archivos en uso o sin permiso)
    pub remaining: u64,
    /// Explicación de por qué quedó algo
    pub note: String,
}

pub fn clean(ids: &[String]) -> Vec<CleanResult> {
    let mut results = vec![];
    let procs = running_processes();
    let admin = win::is_admin();
    for t in TARGETS.iter().filter(|t| ids.iter().any(|i| i == t.id)) {
        if t.id == "wu_cache" && update_pending() {
            results.push(CleanResult {
                id: t.id.into(),
                freed: 0,
                remaining: measure(t).0,
                note: tr!(
                    "Windows Update tiene una actualización a medio instalar o esperando reinicio: estas descargas aún le hacen falta. Reinicia y vuelve a limpiar.",
                    "Windows Update has an update mid-install or waiting for a restart: it still needs these downloads. Restart and clean again."
                )
                .into(),
            });
            continue;
        }
        let freed = match t.id {
            "recycle" => {
                let (b, _) = win::recycle_bin_size();
                win::empty_recycle_bin();
                b.saturating_sub(win::recycle_bin_size().0)
            }
            _ => {
                // Windows Update y Optimización de distribución bloquean su caché mientras corren.
                let services: &[&str] = match t.id {
                    "wu_cache" => &["wuauserv", "bits"],
                    "delivery" => &["dosvc"],
                    _ => &[],
                };
                let mut stopped = Vec::new();
                for s in services {
                    if ps::exec("net.exe", &["stop", s]).is_ok() {
                        stopped.push(*s);
                    }
                }
                let mut freed = 0;
                for pat in t.paths {
                    for (p, is_file) in resolve(pat) {
                        if is_file {
                            let len = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                            if remove_file(&p) {
                                freed += len;
                            }
                        } else {
                            freed += wipe_dir(&p, keeps_recent(t.id));
                        }
                    }
                }
                for s in stopped {
                    let _ = ps::exec("net.exe", &["start", s]);
                }
                freed
            }
        };
        let remaining = measure(t).0;
        let note = if remaining < 1_048_576 {
            String::new()
        } else if needs_admin(t.id) && !admin {
            tr!(
                "Parte de esta carpeta es del sistema: abre Optimaizer como administrador para limpiarla entera.",
                "Part of this folder belongs to the system: open Optimaizer as administrator to clean all of it."
            )
            .into()
        } else {
            let open = running_for(t.id, &procs);
            if !open.is_empty() {
                if open.len() > 1 {
                    tr!(
                        "{} están abiertos y usan estos archivos. Ciérralos y vuelve a limpiar.",
                        "{} are open and using these files. Close them and clean again.",
                        open.join(", ")
                    )
                } else {
                    tr!("{} está abierto y usa estos archivos. Ciérralo y vuelve a limpiar.", "{} is open and using these files. Close it and clean again.", open[0])
                }
            } else if matches!(t.id, "user_temp" | "win_temp" | "thumbs") {
                tr!(
                    "Lo que queda lo están usando programas abiertos ahora mismo (es normal). Se borra tras reiniciar.",
                    "What's left is in use by programs that are open right now (this is normal). It gets deleted after a restart."
                )
                .into()
            } else {
                tr!("Algunos archivos están en uso por un programa abierto (es normal).", "Some files are in use by an open program (this is normal).").into()
            }
        };
        results.push(CleanResult { id: t.id.into(), freed, remaining, note });
    }
    results
}

/// ¿Windows Update está instalando algo o espera un reinicio para terminar?
fn update_pending() -> bool {
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\PackagesPending",
    ]
    .iter()
    .any(|k| hklm.open_subkey(k).is_ok())
}

pub fn flush_dns() -> Result<String, String> {
    ps::exec("ipconfig.exe", &["/flushdns"]).map(|_| tr!("Caché DNS vaciada", "DNS cache cleared").into())
}

#[cfg(test)]
mod tests {
    use super::wildcard;

    #[test]
    fn wipes_readonly_files_but_keeps_folder() {
        let dir = std::env::temp_dir().join("optimaizer_selftest_wipe");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let f = dir.join("sub").join("ro.tmp");
        std::fs::write(&f, vec![0u8; 4096]).unwrap();
        let mut perm = std::fs::metadata(&f).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&f, perm).unwrap();
        std::fs::write(dir.join("a.tmp"), b"hola").unwrap();
        assert!(super::is_protected(std::path::Path::new("D:\\")));
        assert!(super::is_protected(std::path::Path::new("C:")));
        if let Ok(home) = std::env::var("USERPROFILE") {
            assert!(super::is_protected(std::path::Path::new(&home)));
            assert!(super::is_protected(std::path::Path::new(&format!("{home}\\Documents"))));
            assert!(!super::is_protected(&std::path::Path::new(&home).join("AppData\\Local\\Temp")));
        }
        let freed = super::wipe_dir(&dir, false);
        assert_eq!(freed, 4100);
        assert!(dir.exists() && std::fs::read_dir(&dir).unwrap().next().is_none());
        std::fs::remove_dir(&dir).unwrap();
    }
    #[test]
    fn wildcards() {
        assert!(wildcard("thumbcache_*.db", "thumbcache_1280.db"));
        assert!(!wildcard("thumbcache_*.db", "iconcache_16.db"));
        assert!(wildcard("*", "Default"));
        assert!(wildcard("webcache*", "webcache_4430"));
    }
}
