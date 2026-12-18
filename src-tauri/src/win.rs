//! Llamadas directas a la API de Windows (sin dependencias extra).

#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::ptr::null_mut;

type HANDLE = *mut c_void;
type BOOL = i32;

#[repr(C)]
#[derive(Default)]
struct SYSTEM_POWER_STATUS {
    ACLineStatus: u8,
    BatteryFlag: u8,
    BatteryLifePercent: u8,
    SystemStatusFlag: u8,
    BatteryLifeTime: u32,
    BatteryFullLifeTime: u32,
}

#[repr(C)]
#[derive(Default)]
struct MEMORYSTATUSEX {
    dwLength: u32,
    dwMemoryLoad: u32,
    ullTotalPhys: u64,
    ullAvailPhys: u64,
    ullTotalPageFile: u64,
    ullAvailPageFile: u64,
    ullTotalVirtual: u64,
    ullAvailVirtual: u64,
    ullAvailExtendedVirtual: u64,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct LUID {
    LowPart: u32,
    HighPart: i32,
}

#[repr(C)]
struct LUID_AND_ATTRIBUTES {
    Luid: LUID,
    Attributes: u32,
}

#[repr(C)]
struct TOKEN_PRIVILEGES {
    PrivilegeCount: u32,
    Privileges: [LUID_AND_ATTRIBUTES; 1],
}

#[repr(C)]
#[derive(Default)]
struct SHQUERYRBINFO {
    cbSize: u32,
    i64Size: i64,
    i64NumItems: i64,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemPowerStatus(status: *mut SYSTEM_POWER_STATUS) -> BOOL;
    fn GlobalMemoryStatusEx(status: *mut MEMORYSTATUSEX) -> BOOL;
    fn GetCurrentProcess() -> HANDLE;
    fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    fn SetPriorityClass(process: HANDLE, class: u32) -> BOOL;
    fn GetPriorityClass(process: HANDLE) -> u32;
    fn GetExitCodeProcess(process: HANDLE, code: *mut u32) -> BOOL;
    fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    fn CloseHandle(h: HANDLE) -> BOOL;
    fn GetLastError() -> u32;
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> BOOL;
    fn MultiByteToWideChar(cp: u32, flags: u32, src: *const u8, srclen: i32, dst: *mut u16, dstlen: i32) -> i32;
}

/// Decodifica la salida de una herramienta de consola de Windows: UTF-16LE (sfc), UTF-8 o la página OEM (dism, net, ipconfig en español).
pub fn decode_console(bytes: &[u8]) -> String {
    if bytes.len() >= 4 && bytes.len().is_multiple_of(2) && bytes.iter().skip(1).step_by(2).filter(|b| **b == 0).count() * 3 > bytes.len() {
        let u: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&u).replace('\0', "");
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    unsafe {
        let n = MultiByteToWideChar(1 /* CP_OEMCP */, 0, bytes.as_ptr(), bytes.len() as i32, std::ptr::null_mut(), 0);
        if n <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut buf = vec![0u16; n as usize];
        MultiByteToWideChar(1, 0, bytes.as_ptr(), bytes.len() as i32, buf.as_mut_ptr(), n);
        String::from_utf16_lossy(&buf)
    }
}

static CPU_PREV: std::sync::Mutex<(u64, u64)> = std::sync::Mutex::new((0, 0));

/// Uso total de CPU (%) desde la llamada anterior.
pub fn cpu_usage() -> f64 {
    let (mut idle, mut kernel, mut user) = (0u64, 0u64, 0u64);
    unsafe {
        if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 {
            return 0.0;
        }
    }
    let total = kernel + user; // kernel incluye idle
    let mut prev = CPU_PREV.lock().unwrap_or_else(|e| e.into_inner());
    let (pi, pt) = *prev;
    *prev = (idle, total);
    if pt == 0 || total <= pt {
        return 0.0;
    }
    let dt = (total - pt) as f64;
    let di = idle.saturating_sub(pi) as f64;
    ((1.0 - di / dt) * 100.0).clamp(0.0, 100.0)
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> BOOL;
    fn GetTokenInformation(token: HANDLE, class: i32, info: *mut c_void, len: u32, ret_len: *mut u32) -> BOOL;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut LUID) -> BOOL;
    fn AdjustTokenPrivileges(
        token: HANDLE,
        disable_all: BOOL,
        new_state: *const TOKEN_PRIVILEGES,
        buf_len: u32,
        prev: *mut c_void,
        ret_len: *mut u32,
    ) -> BOOL;
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetSystemInformation(class: i32, info: *mut c_void, len: u32) -> i32;
    fn NtQuerySystemInformation(class: i32, info: *mut c_void, len: u32, ret_len: *mut u32) -> i32;
}

/// SYSTEM_MEMORY_LIST_INFORMATION (clase 80): las listas de páginas de la RAM, como las muestra RAMMap.
#[repr(C)]
#[derive(Default)]
struct MemoryLists {
    zero: usize,
    free: usize,
    modified: usize,
    modified_no_write: usize,
    bad: usize,
    standby_by_priority: [usize; 8],
    repurposed_by_priority: [usize; 8],
    modified_page_file: usize,
}

/// Bytes en espera (standby: caché que Windows suelta al instante si hace falta), libres de verdad y modificados.
/// `None` sin permisos de administrador.
pub fn memory_lists() -> Option<(u64, u64, u64)> {
    let _ = enable_privilege("SeProfileSingleProcessPrivilege");
    memory_lists_raw()
}

fn memory_lists_raw() -> Option<(u64, u64, u64)> {
    const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
    const PAGE: u64 = 4096;
    let mut m = MemoryLists::default();
    let mut ret = 0u32;
    let status = unsafe {
        NtQuerySystemInformation(
            SYSTEM_MEMORY_LIST_INFORMATION,
            &mut m as *mut MemoryLists as *mut c_void,
            std::mem::size_of::<MemoryLists>() as u32,
            &mut ret,
        )
    };
    if status != 0 {
        return None;
    }
    let standby: usize = m.standby_by_priority.iter().sum();
    Some((standby as u64 * PAGE, (m.zero + m.free) as u64 * PAGE, (m.modified + m.modified_no_write) as u64 * PAGE))
}

#[link(name = "shell32")]
extern "system" {
    fn SHQueryRecycleBinW(root: *const u16, info: *mut SHQUERYRBINFO) -> i32;
    fn SHEmptyRecycleBinW(hwnd: *mut c_void, root: *const u16, flags: u32) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `true` si el equipo tiene batería (portátil / tablet).
pub fn has_battery() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe {
        if GetSystemPowerStatus(&mut s) == 0 {
            return false;
        }
    }
    // 128 = sin batería, 255 = desconocido
    s.BatteryFlag != 128 && s.BatteryFlag != 255
}

/// `true` si está conectado a la corriente (o si no hay batería).
pub fn on_ac_power() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe {
        if GetSystemPowerStatus(&mut s) == 0 {
            return true;
        }
    }
    s.ACLineStatus != 0
}

/// (total, disponible) de memoria física en bytes y porcentaje de uso.
pub fn memory() -> (u64, u64, u32) {
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe {
        GlobalMemoryStatusEx(&mut m);
    }
    (m.ullTotalPhys, m.ullAvailPhys, m.dwMemoryLoad)
}

fn enable_privilege(name: &str) -> Result<(), String> {
    const TOKEN_ADJUST_PRIVILEGES: u32 = 0x20;
    const TOKEN_QUERY: u32 = 0x8;
    const SE_PRIVILEGE_ENABLED: u32 = 0x2;
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return Err(tr!("No se pudo abrir el token del proceso", "Couldn't open the process token").into());
        }
        let mut luid = LUID::default();
        let w = wide(name);
        if LookupPrivilegeValueW(std::ptr::null(), w.as_ptr(), &mut luid) == 0 {
            CloseHandle(token);
            return Err(trf!("Privilegio desconocido: {name}", "Unknown privilege: {name}"));
        }
        let tp = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
        };
        let ok = AdjustTokenPrivileges(token, 0, &tp, 0, null_mut(), null_mut());
        let err = GetLastError();
        CloseHandle(token);
        if ok == 0 || err == 1300 {
            return Err(tr!("Se necesitan permisos de administrador", "Administrator rights are required").into());
        }
    }
    Ok(())
}

/// Vacía la "lista en espera" (standby list) de la RAM, igual que ISLC / RAMMap.
/// Devuelve los bytes de RAM que quedaron libres.
pub fn purge_standby_list() -> Result<u64, String> {
    purge_standby_cmd(4)
}

/// Vacía solo las páginas de baja prioridad de la lista en espera (comando 5): ideal en segundo plano
/// mientras juegas porque no expulsa los archivos activos del juego (prioridades altas).
pub fn purge_standby_list_low_priority() -> Result<u64, String> {
    purge_standby_cmd(5)
}

fn purge_standby_cmd(mut cmd: i32) -> Result<u64, String> {
    const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
    enable_privilege("SeProfileSingleProcessPrivilege")?;
    // «Disponible» incluye la lista en espera, así que apenas cambia al vaciarla: se mide la propia lista.
    let before = memory_lists_raw().map(|l| l.0);
    let status = unsafe {
        NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &mut cmd as *mut i32 as *mut c_void, 4)
    };
    if status != 0 {
        return Err(tr!("Windows rechazó la operación (NTSTATUS 0x{:08X})", "Windows rejected the operation (NTSTATUS 0x{:08X})", status as u32));
    }
    let after = memory_lists_raw().map(|l| l.0);
    Ok(match (before, after) {
        (Some(b), Some(a)) => b.saturating_sub(a),
        _ => 0,
    })
}

pub const PRIORITY_NORMAL: u32 = 0x20;
pub const PRIORITY_HIGH: u32 = 0x80;
pub const PRIORITY_REALTIME: u32 = 0x100;
pub const PRIORITY_ABOVE: u32 = 0x8000;

/// Clase de prioridad actual de un proceso (None si Windows no deja leerla).
pub fn get_priority(pid: u32) -> Option<u32> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let c = GetPriorityClass(h);
        CloseHandle(h);
        (c != 0).then_some(c)
    }
}

/// Cambia la prioridad de CPU de un proceso. `level`: "high" | "above" | "normal".
pub fn set_priority(pid: u32, level: &str) -> Result<(), String> {
    set_priority_class(pid, match level {
        "high" => PRIORITY_HIGH,
        "above" => PRIORITY_ABOVE,
        _ => PRIORITY_NORMAL,
    })
}

/// Pone una clase de prioridad concreta (las constantes PRIORITY_* de arriba u otra leída con `get_priority`).
pub fn set_priority_class(pid: u32, class: u32) -> Result<(), String> {
    const PROCESS_SET_INFORMATION: u32 = 0x0200;
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return Err(tr!("No se pudo abrir el proceso (¿permisos de administrador?)", "Couldn't open the process (administrator rights?)").into());
        }
        let ok = SetPriorityClass(h, class);
        CloseHandle(h);
        if ok == 0 {
            return Err(tr!("Windows no permitió cambiar la prioridad", "Windows didn't allow changing the priority").into());
        }
    }
    Ok(())
}

/// ¿Sigue abierto el proceso? (Si Windows no deja abrirlo por permisos, se asume que sí.)
pub fn process_alive(pid: u32) -> bool {
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const WAIT_TIMEOUT: u32 = 0x102;
    const WAIT_FAILED: u32 = 0xFFFF_FFFF;
    const STILL_ACTIVE: u32 = 259;
    unsafe {
        let mut h = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return GetLastError() == 5; // acceso denegado: existe; cualquier otro error: ya no existe
            }
        }
        let r = WaitForSingleObject(h, 0);
        // Antitrampas de kernel (Easy Anti-Cheat, BattlEye) quitan SYNCHRONIZE del handle sin denegar OpenProcess:
        // WaitForSingleObject devuelve WAIT_FAILED, pero GetExitCodeProcess sí funciona con QUERY_LIMITED_INFORMATION.
        let alive = if r == WAIT_FAILED {
            let mut code = 0u32;
            GetExitCodeProcess(h, &mut code) != 0 && code == STILL_ACTIVE
        } else {
            r == WAIT_TIMEOUT
        };
        CloseHandle(h);
        alive
    }
}

/// (bytes, elementos) en la papelera de reciclaje de todas las unidades.
pub fn recycle_bin_size() -> (u64, u64) {
    let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if hr != 0 {
        return (0, 0);
    }
    (info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64)
}

pub fn empty_recycle_bin() {
    const FLAGS: u32 = 0x1 | 0x2 | 0x4; // sin confirmación, sin progreso, sin sonido
    unsafe {
        SHEmptyRecycleBinW(null_mut(), std::ptr::null(), FLAGS);
    }
}

/// `true` si el proceso corre como administrador (puede escribir en HKLM\SOFTWARE).
/// ¿Corre Optimaizer elevado? Se pregunta al token del proceso (TokenElevation), que es lo que Windows usa.
/// Antes se probaba a abrir HKLM\SOFTWARE para escribir, y en algunos equipos eso fallaba con la app elevada:
/// la interfaz decía «Sin admin» aunque sí lo era. Solo si el token no se puede leer se usa esa prueba.
pub fn is_admin() -> bool {
    const TOKEN_QUERY: u32 = 0x8;
    const TOKEN_ELEVATION: i32 = 20;
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) != 0 {
            let mut elevated: u32 = 0;
            let mut len: u32 = 0;
            let ok = GetTokenInformation(token, TOKEN_ELEVATION, &mut elevated as *mut u32 as *mut c_void, 4, &mut len) != 0;
            CloseHandle(token);
            if ok {
                return elevated != 0;
            }
        }
    }
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_WRITE};
    winreg::RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags("SOFTWARE", KEY_WRITE).is_ok()
}

#[link(name = "user32")]
extern "system" {
    fn EnumDisplaySettingsW(device: *const u16, mode: u32, devmode: *mut u32) -> BOOL;
    fn EnumDisplayDevicesW(device: *const u16, dev_num: u32, display_device: *mut DisplayDeviceW, flags: u32) -> BOOL;
    fn GetSystemMetrics(index: i32) -> i32;
}

#[repr(C)]
struct DisplayDeviceW {
    cb: u32,
    device_name: [u16; 32],
    device_string: [u16; 128],
    state_flags: u32,
    device_id: [u16; 128],
    device_key: [u16; 128],
}

impl Default for DisplayDeviceW {
    fn default() -> Self {
        Self {
            cb: std::mem::size_of::<Self>() as u32,
            device_name: [0; 32],
            device_string: [0; 128],
            state_flags: 0,
            device_id: [0; 128],
            device_key: [0; 128],
        }
    }
}

fn from_wide_nul(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end]).trim().to_string()
}

/// Pantallas conectadas al escritorio (SM_CMONITORS).
pub fn monitor_count() -> u32 {
    unsafe { GetSystemMetrics(80) }.max(0) as u32
}

/// DEVMODEW como bloque de 220 bytes: ancho (offset 172), alto (176) y frecuencia (184).
fn display_mode_for(device: *const u16, index: u32) -> Option<(u32, u32, u32)> {
    let mut m = [0u32; 55];
    m[17] = 220; // dmSize (offset 68) en la parte baja de la palabra 17
    if unsafe { EnumDisplaySettingsW(device, index, m.as_mut_ptr()) } == 0 {
        return None;
    }
    Some((m[43], m[44], m[46]))
}

fn refresh_for_device(device: *const u16) -> Option<(u32, u32, u32, u32)> {
    let (w, h, hz) = display_mode_for(device, 0xFFFF_FFFF)?;
    if hz <= 1 {
        return None;
    }
    let mut max = hz;
    for i in 0..4000 {
        match display_mode_for(device, i) {
            Some((mw, mh, mhz)) if mw == w && mh == h => max = max.max(mhz),
            Some(_) => {}
            None => break,
        }
    }
    Some((hz, max, w, h))
}

/// (Hz actuales, Hz máximos a la misma resolución, ancho, alto) de la pantalla principal.
pub fn display_refresh() -> Option<(u32, u32, u32, u32)> {
    refresh_for_device(std::ptr::null())
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub primary: bool,
    pub width: u32,
    pub height: u32,
    pub hz: u32,
    pub max_hz: u32,
}

/// Todas las pantallas activas del escritorio con su resolución, Hz actuales y Hz máximos posibles.
pub fn all_displays() -> Vec<DisplayInfo> {
    const ATTACHED_TO_DESKTOP: u32 = 0x1;
    const PRIMARY_DEVICE: u32 = 0x4;
    let mut out = Vec::new();
    for idx in 0..16 {
        let mut dd = DisplayDeviceW::default();
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), idx, &mut dd, 0) } == 0 {
            break;
        }
        if dd.state_flags & ATTACHED_TO_DESKTOP == 0 {
            continue;
        }
        let Some((hz, max_hz, width, height)) = refresh_for_device(dd.device_name.as_ptr()) else {
            continue;
        };
        let mut mon = DisplayDeviceW::default();
        let mon_name = if unsafe { EnumDisplayDevicesW(dd.device_name.as_ptr(), 0, &mut mon, 0) } != 0 {
            // DeviceID suele traer el código EDID del modelo (p. ej. MONITOR\AUS2592\... -> AUS2592)
            let dev_id = from_wide_nul(&mon.device_id);
            let code = dev_id.split('\\').nth(1).unwrap_or("").trim();
            let friendly = from_wide_nul(&mon.device_string);
            if !code.is_empty() && (friendly.is_empty() || friendly.contains("PnP")) {
                format!("{friendly} ({code})")
            } else if !friendly.is_empty() {
                friendly
            } else {
                from_wide_nul(&dd.device_string)
            }
        } else {
            from_wide_nul(&dd.device_string)
        };
        let raw_id = from_wide_nul(&dd.device_name);
        let short_id = raw_id.trim_start_matches(r"\\.\").to_string();
        out.push(DisplayInfo {
            id: short_id,
            name: mon_name,
            primary: dd.state_flags & PRIMARY_DEVICE != 0,
            width,
            height,
            hz,
            max_hz,
        });
    }
    out.sort_by_key(|d| !d.primary);
    out
}

#[link(name = "cfgmgr32")]
extern "system" {
    fn CM_Locate_DevNodeW(dev_inst: *mut u32, device_id: *const u16, flags: u32) -> u32;
    fn CM_Get_First_Log_Conf(log_conf: *mut usize, dev_inst: u32, flags: u32) -> u32;
    fn CM_Free_Log_Conf_Handle(log_conf: usize) -> u32;
    fn CM_Get_Next_Res_Des(res_des: *mut usize, cur_res: usize, for_res: u32, res_id: *mut u32, flags: u32) -> u32;
    fn CM_Free_Res_Des_Handle(res_des: usize) -> u32;
    fn CM_Get_Res_Des_Data(res_des: usize, buffer: *mut u8, buffer_len: u32, flags: u32) -> u32;
}

fn supports_rebar_gpu(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    if l.contains("rtx") {
        // RTX 30xx, 40xx, 50xx+ soportan Resizable BAR (no RTX 20xx ni GTX).
        if let Some(pos) = l.find("rtx") {
            let digits: String = l[pos + 3..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
            if digits.len() == 4 {
                if let Ok(series) = digits[..2].parse::<u32>() {
                    return series >= 30;
                }
            }
        }
    }
    if l.contains("radeon") && l.contains("rx") {
        // Radeon RX 6000, 7000, 9000+ (Smart Access Memory).
        if let Some(pos) = l.find("rx") {
            let digits: String = l[pos + 2..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
            if digits.len() == 4 {
                if let Ok(series) = digits[..1].parse::<u32>() {
                    return series >= 6;
                }
            }
        }
    }
    if l.contains("arc") && (l.contains(" a") || l.contains(" b")) {
        // Intel Arc serie A / B dedicada.
        return ["a3", "a5", "a7", "b5", "b7"].iter().any(|p| l.contains(p));
    }
    false
}

fn max_bar_bytes_for_instance(instance_id: &str) -> Option<u64> {
    const ALLOC_LOG_CONF: u32 = 2;
    const RES_MEM: u32 = 1;
    const RES_MEM_LARGE: u32 = 7;
    let w = wide(instance_id);
    unsafe {
        let mut dev: u32 = 0;
        if CM_Locate_DevNodeW(&mut dev, w.as_ptr(), 0) != 0 {
            return None;
        }
        let mut conf: usize = 0;
        if CM_Get_First_Log_Conf(&mut conf, dev, ALLOC_LOG_CONF) != 0 {
            return None;
        }
        let mut max_span: u64 = 0;
        for res_type in [RES_MEM, RES_MEM_LARGE] {
            let mut cur = conf;
            loop {
                let mut next: usize = 0;
                let mut out_type: u32 = 0;
                let cr = CM_Get_Next_Res_Des(&mut next, cur, res_type, &mut out_type, 0);
                if cur != conf {
                    CM_Free_Res_Des_Handle(cur);
                }
                if cr != 0 || next == 0 {
                    break;
                }
                cur = next;
                let mut buf = [0u8; 64];
                if CM_Get_Res_Des_Data(cur, buf.as_mut_ptr(), buf.len() as u32, 0) == 0 {
                    let base = u64::from_le_bytes(buf[8..16].try_into().unwrap_or([0; 8]));
                    let end = u64::from_le_bytes(buf[16..24].try_into().unwrap_or([0; 8]));
                    if end >= base {
                        max_span = max_span.max(end.saturating_sub(base).saturating_add(1));
                    }
                }
            }
        }
        CM_Free_Log_Conf_Handle(conf);
        (max_span > 0).then_some(max_span)
    }
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct RebarInfo {
    pub gpu: String,
    pub supported: bool,
    pub enabled: bool,
    pub bar_mb: u64,
    pub vram_mb: u64,
}

/// Estado de Resizable BAR / Smart Access Memory en la gráfica dedicada principal (solo lectura, sin admin).
pub fn gpu_rebar_status() -> Option<RebarInfo> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let class_path = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let pci_root = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Enum\PCI").ok()?;
    let mut drivers_to_pci = std::collections::HashMap::new();
    for dev_key in pci_root.enum_keys().flatten() {
        let Ok(dk) = pci_root.open_subkey(&dev_key) else { continue };
        for inst_key in dk.enum_keys().flatten() {
            let Ok(ik) = dk.open_subkey(&inst_key) else { continue };
            if let Ok(drv) = ik.get_value::<String, _>("Driver") {
                drivers_to_pci.insert(drv.to_ascii_lowercase(), format!(r"PCI\{dev_key}\{inst_key}"));
            }
        }
    }
    let class_key = hklm.open_subkey(class_path).ok()?;
    let mut best: Option<RebarInfo> = None;
    for sub in class_key.enum_keys().flatten() {
        if sub.len() != 4 || !sub.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(sk) = class_key.open_subkey(&sub) else { continue };
        let Ok(desc) = sk.get_value::<String, _>("DriverDesc") else { continue };
        let vram_bytes = sk
            .get_value::<u64, _>("HardwareInformation.qwMemorySize")
            .ok()
            .or_else(|| {
                sk.get_raw_value("HardwareInformation.qwMemorySize")
                    .ok()
                    .filter(|r| r.bytes.len() == 8)
                    .map(|r| u64::from_le_bytes(r.bytes[..8].try_into().unwrap_or([0; 8])))
            })
            .unwrap_or(0);
        let drv_tag = format!(r"{{4d36e968-e325-11ce-bfc1-08002be10318}}\{sub}").to_ascii_lowercase();
        let Some(inst_id) = drivers_to_pci.get(&drv_tag) else { continue };
        let Some(bar_bytes) = max_bar_bytes_for_instance(inst_id) else { continue };
        let supported = supports_rebar_gpu(&desc);
        // Sin ReBAR la ventana PCIe estándar es de 256 MB; con ReBAR supera los 512 MB (normalmente 1–32 GB).
        let enabled = bar_bytes > 512 * 1024 * 1024;
        let cand = RebarInfo {
            gpu: desc,
            supported,
            enabled,
            bar_mb: bar_bytes / (1024 * 1024),
            vram_mb: vram_bytes / (1024 * 1024),
        };
        if best.as_ref().is_none_or(|b| (!b.supported && cand.supported) || (cand.supported == b.supported && cand.vram_mb > b.vram_mb)) {
            best = Some(cand);
        }
    }
    best
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const u32, size: u32) -> i32;
}

/// Barra de título nativa con los colores de la app (Windows 11): modo oscuro, fondo, texto y borde.
/// En Windows 10 solo se aplica el modo oscuro; el resto se ignora sin error.
pub fn style_titlebar(hwnd: isize) {
    let set = |attr: u32, v: u32| unsafe { DwmSetWindowAttribute(hwnd, attr, &v, 4) };
    set(20, 1); // DWMWA_USE_IMMERSIVE_DARK_MODE
    set(35, 0x0012_0E0C); // DWMWA_CAPTION_COLOR  = #0c0e12 (formato 0x00BBGGRR)
    set(36, 0x00F1_ECE8); // DWMWA_TEXT_COLOR     = #e8ecf1
    set(34, 0x002C_2520); // DWMWA_BORDER_COLOR   = #20252c
}

/// Número de compilación de Windows (p. ej. 26100), o 0 si no se puede leer. Solo lo usan las pruebas.
#[cfg(test)]
pub fn os_build() -> u32 {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|k| k.get_value::<String, _>("CurrentBuild"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> HANDLE;
    fn GetWindowThreadProcessId(hwnd: HANDLE, pid: *mut u32) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryFullProcessImageNameW(process: HANDLE, flags: u32, name: *mut u16, size: *mut u32) -> BOOL;
}

/// (PID, nombre del .exe en minúsculas) de la ventana en primer plano: donde está el juego mientras juegas.
/// Cuesta unos microsegundos (no recorre la lista de procesos).
pub fn foreground_process() -> Option<(u32, String)> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Some((pid, path.rsplit(['\\', '/']).next().unwrap_or(&path).to_lowercase()))
    }
}

#[cfg(test)]
#[link(name = "user32")]
extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> BOOL;
}

/// Solo pruebas: deja que la ventana que abra la prueba pase al primer plano.
#[cfg(test)]
pub fn allow_any_foreground() {
    unsafe {
        AllowSetForegroundWindow(u32::MAX);
    }
}

// ───────────── Fin de sesión: cerrar sesión, apagar o reiniciar con Optimaizer abierto ─────────────

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: extern "system" fn(isize, u32, usize, isize) -> isize,
    cls_extra: i32,
    wnd_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: isize,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct Msg {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
    private: u32,
}

// Misma función que declara presentmon.rs con su propia copia de MSG (idéntica en memoria).
#[allow(clashing_extern_declarations)]
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(wc: *const WndClassW) -> u16;
    #[allow(clippy::too_many_arguments)]
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, instance: isize, param: *mut c_void) -> isize;
    fn GetMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> BOOL;
    fn TranslateMessage(msg: *const Msg) -> BOOL;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
}

static ON_SESSION_END: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

extern "system" fn session_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    const WM_QUERYENDSESSION: u32 = 0x0011;
    const WM_ENDSESSION: u32 = 0x0016;
    match msg {
        WM_QUERYENDSESSION => 1,
        WM_ENDSESSION => {
            if wparam != 0 {
                if let Some(f) = ON_SESSION_END.get() {
                    f();
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Llama a `f` cuando Windows cierra la sesión (apagar, reiniciar, cerrar sesión). Usa una ventana oculta propia:
/// solo las ventanas de nivel superior reciben ese aviso.
pub fn on_session_end(f: impl Fn() + Send + Sync + 'static) {
    if ON_SESSION_END.set(Box::new(f)).is_err() {
        return;
    }
    std::thread::spawn(|| unsafe {
        let class: Vec<u16> = "OptimaizerSessionEnd\0".encode_utf16().collect();
        let instance = GetModuleHandleW(std::ptr::null());
        let wc = WndClassW {
            style: 0,
            wnd_proc: session_proc,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: 0,
            cursor: 0,
            background: 0,
            menu_name: std::ptr::null(),
            class_name: class.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, 0, 0, instance, null_mut());
        if hwnd == 0 {
            return;
        }
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

// ───────────── Procesos hijos que no sobreviven a Optimaizer ─────────────

#[repr(C)]
#[derive(Default)]
struct JobBasicLimits {
    per_process_user_time: i64,
    per_job_user_time: i64,
    limit_flags: u32,
    min_ws: usize,
    max_ws: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

#[repr(C)]
#[derive(Default)]
struct JobExtendedLimits {
    basic: JobBasicLimits,
    io: [u64; 6],
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory: usize,
    peak_job_memory: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attrs: *mut c_void, name: *const u16) -> HANDLE;
    fn SetInformationJobObject(job: HANDLE, class: i32, info: *mut c_void, len: u32) -> BOOL;
    fn AssignProcessToJobObject(job: HANDLE, process: HANDLE) -> BOOL;
}

/// Mete el proceso en un «trabajo» de Windows que se cierra con Optimaizer: si la app termina de golpe,
/// Windows cierra también el hijo (p. ej. PresentMon, que corre como administrador).
pub fn kill_with_app(child: &std::process::Child) {
    use std::os::windows::io::AsRawHandle;
    static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(null_mut(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
        const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
        let mut info = JobExtendedLimits::default();
        info.basic.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
            &mut info as *mut JobExtendedLimits as *mut c_void,
            std::mem::size_of::<JobExtendedLimits>() as u32,
        ) == 0
        {
            CloseHandle(job);
            return 0;
        }
        // El handle se queda abierto toda la vida de la app a propósito: al cerrarse el proceso, se cierra el trabajo.
        job as usize
    });
    if job != 0 {
        unsafe {
            AssignProcessToJobObject(job as HANDLE, child.as_raw_handle() as HANDLE);
        }
    }
}
