//! Ejecución de PowerShell / comandos sin abrir ventanas de consola.

use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Ejecuta un script de PowerShell (codificado en base64 UTF-16LE para evitar problemas de comillas).
/// Devuelve stdout si el código de salida es 0; en otro caso, el error.
pub fn run(script: &str) -> Result<String, String> {
    let full = format!(
        "$ProgressPreference='SilentlyContinue';$ErrorActionPreference='Stop';\
         [Console]::OutputEncoding=[Text.Encoding]::UTF8;\n{script}"
    );
    let utf16: Vec<u8> = full.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    let out = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &b64(&utf16),
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| trf!("No se pudo iniciar PowerShell: {e}", "Couldn't start PowerShell: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { clean_ps_error(&stderr) })
    }
}

/// Ejecuta un programa directamente (sc.exe, ipconfig, etc.).
pub fn exec(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| trf!("No se pudo ejecutar {program}: {e}", "Couldn't run {program}: {e}"))?;
    let s = crate::win::decode_console(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(s)
    } else {
        let e = crate::win::decode_console(&out.stderr).trim().to_string();
        let detail = if s.is_empty() { e } else { s };
        Err(tr!("{} terminó con código {}: {}", "{} exited with code {}: {}", program, out.status.code().unwrap_or(-1), last_lines(&detail, 3)))
    }
}

pub(crate) fn clean_ps_error(stderr: &str) -> String {
    // PowerShell serializa errores como CLIXML cuando usa -EncodedCommand; extraemos el texto útil.
    if stderr.contains("#< CLIXML") {
        let mut msg = String::new();
        for part in stderr.split("<S S=\"Error\">").skip(1) {
            if let Some(end) = part.find("</S>") {
                let decoded = part[..end]
                    .replace("_x000D__x000A_", " ")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&")
                    .replace("&apos;", "'")
                    .replace("&quot;", "\"");
                msg.push_str(&decoded);
            }
        }
        if !msg.trim().is_empty() {
            return shorten_ps_error(&msg);
        }
    }
    shorten_ps_error(stderr)
}

/// Deja solo el mensaje humano: quita "En línea:", la línea de código y CategoryInfo/FullyQualifiedErrorId.
fn shorten_ps_error(msg: &str) -> String {
    let mut m = msg.replace("_x000D__x000A_", " ").replace(['\r', '\n'], " ");
    for cut in [" En línea:", " At line:", " + CategoryInfo", " Activity ID:", " Id. de actividad:"] {
        if let Some(i) = m.find(cut) {
            m.truncate(i);
        }
    }
    let m = m.split_whitespace().collect::<Vec<_>>().join(" ");
    // "Optimize-Volume : Failed Extended information: X" → "X"
    let m = match m.find(" : ") {
        Some(i) if i < 40 => m[i + 3..].to_string(),
        _ => m,
    };
    m.replace("Failed Extended information: ", "").trim().to_string()
}

/// Últimas `n` líneas no vacías de un texto.
pub fn last_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join(" ")
}

/// Escapa una cadena para usarla dentro de comillas simples de PowerShell.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn readable_errors() {
        let raw = "Optimize-Volume : Failed Extended information: No se puede iniciar el servicio, porque está deshabilitado o porque no tiene dispositivos habilitados asociados a él. Activity ID: {894b293c} En línea: 2 Carácter: 123 + ... + CategoryInfo : NotSpecified";
        assert_eq!(
            super::shorten_ps_error(raw),
            "No se puede iniciar el servicio, porque está deshabilitado o porque no tiene dispositivos habilitados asociados a él."
        );
    }
}
