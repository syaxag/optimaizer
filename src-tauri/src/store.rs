//! Guardado seguro de los archivos de datos de Optimaizer.
//!
//! Escribir: temporal → volcado a disco → renombrado, y la versión válida anterior queda en `.bak`.
//! Leer: si el archivo quedó dañado (apagón, disco lleno), se usa la copia `.bak` en vez de empezar de cero,
//! y nunca se confunde «no se pudo leer» con «no existe»: así nadie sobrescribe datos buenos con una lista vacía.

use serde::{de::DeserializeOwned, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

pub fn bak_path(path: &Path) -> PathBuf {
    with_suffix(path, ".bak")
}

/// Escribe bytes de forma atómica (sin copia `.bak`).
pub fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = with_suffix(path, ".tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

/// Guarda un valor como JSON. Antes de reemplazar el archivo, guarda la versión anterior en `.bak` si era válida.
pub fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    if let Ok(old) = std::fs::read(path) {
        if serde_json::from_slice::<serde::de::IgnoredAny>(&old).is_ok() {
            let _ = write_bytes(&bak_path(path), &old);
        }
    }
    write_bytes(path, &bytes).map_err(|e| e.to_string())
}

fn read_retry(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut last = None;
    for i in 0..3 {
        match std::fs::read(path) {
            Ok(b) => return Ok(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(e),
            Err(e) => {
                last = Some(e);
                if i < 2 {
                    std::thread::sleep(std::time::Duration::from_millis(60));
                }
            }
        }
    }
    Err(last.unwrap())
}

/// Lee un JSON. `Ok(None)` solo si el archivo no existe. Si está dañado, prueba la copia `.bak`;
/// si tampoco sirve, devuelve error (y el archivo se deja intacto para poder revisarlo).
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match read_retry(path) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(v) => Ok(Some(v)),
            Err(e) => match read_retry(&bak_path(path)).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
                Some(v) => Ok(Some(v)),
                None => Err(e.to_string()),
            },
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_file_falls_back_to_previous_version() {
        let dir = std::env::temp_dir().join(format!("optimaizer-store-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("datos.json");
        write_json(&f, &vec![1, 2]).unwrap();
        write_json(&f, &vec![1, 2, 3]).unwrap();
        assert_eq!(read_json::<Vec<u32>>(&f).unwrap(), Some(vec![1, 2, 3]));
        std::fs::write(&f, "[1, 2, 3").unwrap(); // cortado a la mitad
        assert_eq!(read_json::<Vec<u32>>(&f).unwrap(), Some(vec![1, 2]));
        // Un archivo dañado no pasa a ser la copia de seguridad.
        write_json(&f, &vec![9]).unwrap();
        assert_eq!(read_json::<Vec<u32>>(&bak_path(&f)).unwrap(), Some(vec![1, 2]));
        assert_eq!(read_json::<Vec<u32>>(&dir.join("no-existe.json")).unwrap(), None);
        std::fs::write(&f, "{roto").unwrap();
        std::fs::remove_file(bak_path(&f)).unwrap();
        assert!(read_json::<Vec<u32>>(&f).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
