//! Actualizaciones automáticas desde GitHub Releases.
//!
//! La app lee `latest.json` de la última release (ver `plugins.updater` en tauri.conf.json),
//! descarga el instalador nuevo, comprueba su firma con la clave pública incrustada y lo
//! instala en modo pasivo. Si la firma no coincide, no se instala nada.
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{ipc::Channel, AppHandle, State, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Actualización encontrada y pendiente de instalar.
pub struct Pending(pub Mutex<Option<Update>>);

/// La copia portable no tiene desinstalador al lado: el instalador la convertiría en instalada,
/// así que a esas copias solo les avisamos.
/// Nivel de las tareas que abren Optimaizer al iniciar sesión. Solo con permisos de administrador si el .exe
/// está instalado en Archivos de programa: una copia portátil en Descargas la podría cambiar cualquier programa
/// tuyo, y se ejecutaría como administrador sin preguntar.
pub fn logon_task_run_level() -> &'static str {
    let installed = std::env::current_exe().ok().is_some_and(|exe| {
        let exe = exe.to_string_lossy().to_ascii_lowercase();
        ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"].iter().filter_map(|v| std::env::var(v).ok()).any(|dir| {
            let dir = dir.trim_end_matches('\\').to_ascii_lowercase();
            !dir.is_empty() && exe.starts_with(&format!("{dir}\\"))
        })
    });
    if installed && !is_portable() { "Highest" } else { "Limited" }
}

fn is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| !d.join("uninstall.exe").exists()))
        .unwrap_or(true)
}

#[tauri::command]
pub fn app_version(app: AppHandle) -> Value {
    json!({ "version": app.package_info().version.to_string(), "portable": is_portable() })
}

#[tauri::command]
pub async fn check_update(app: AppHandle, pending: State<'_, Pending>) -> Result<Option<Value>, String> {
    #[cfg_attr(not(debug_assertions), allow(unused_mut))] // solo se reasigna en compilaciones de desarrollo
    let mut builder = app.updater_builder();
    // Solo en compilaciones de desarrollo: permite probar el flujo contra la release publicada.
    #[cfg(debug_assertions)]
    if std::env::var_os("OPTIMAIZER_FORCE_UPDATE").is_some() {
        builder = builder.version_comparator(|_, _| true);
    }
    let update = builder.build().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let info = update.as_ref().map(|u| {
        json!({
            "version": u.version,
            "current": u.current_version,
            "notes": u.body.clone().unwrap_or_default(),
            "date": u.date.map(|d| d.to_string()),
            "portable": is_portable(),
        })
    });
    *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = update;
    Ok(info)
}

/// Descarga, verifica la firma e instala. En Windows la app se cierra sola al lanzar el instalador,
/// que vuelve a abrirla al terminar.
#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, Pending>, on_event: Channel<Value>) -> Result<(), String> {
    // Primero se comprueba y después se saca la actualización: si se aplaza, sigue pendiente para la próxima vez.
    ensure_idle(&app, true)?;
    let update = pending
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .ok_or(tr!("No hay ninguna actualización pendiente", "There's no pending update"))?;
    let mut done: u64 = 0;
    let mut last_emit = std::time::Instant::now() - std::time::Duration::from_millis(100);
    let bytes = update
        .download(
            |chunk, total| {
                done += chunk as u64;
                if last_emit.elapsed() >= std::time::Duration::from_millis(80) || total.is_some_and(|t| done >= t) {
                    last_emit = std::time::Instant::now();
                    let _ = on_event.send(json!({ "done": done, "total": total }));
                }
            },
            || {
                let _ = on_event.send(json!({ "finished": true }));
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    // Tras descargar ya no hace falta que la ventana tenga el foco (puedes cambiar de ventana mientras baja);
    // solo que no haya empezado nada que no se pueda cortar. Si lo hay, se guarda para después.
    if let Err(e) = ensure_idle(&app, false) {
        *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
        return Err(e);
    }
    update.install(bytes).map_err(|e| e.to_string())
}

/// Mensaje que la interfaz reconoce para reintentar más tarde en vez de mostrar un error.
pub const POSTPONED: &str = "UPDATE_POSTPONED";

fn ensure_idle(app: &AppHandle, need_focus: bool) -> Result<(), String> {
    let focused = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false));
    if (need_focus && !focused) || crate::game::is_active() || crate::bench::is_busy() || crate::tools::is_busy() || crate::presentmon::is_busy() {
        return Err(POSTPONED.into());
    }
    Ok(())
}

/// Solo en desarrollo: descarga y verifica la firma sin instalar (para probar una release real).
#[cfg(debug_assertions)]
#[tauri::command]
pub async fn verify_update_download(pending: State<'_, Pending>) -> Result<Value, String> {
    let update = pending
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .ok_or(tr!("Primero llama a check_update", "Call check_update first"))?;
    let bytes = update.download(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    Ok(json!({ "version": update.version, "bytes": bytes.len(), "signature": "válida" }))
}
