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
    let update = pending
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .ok_or(tr!("No hay ninguna actualización pendiente", "There's no pending update"))?;
    ensure_idle(&app)?;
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
    ensure_idle(&app)?;
    update.install(bytes).map_err(|e| e.to_string())
}

fn ensure_idle(app: &AppHandle) -> Result<(), String> {
    let focused = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false));
    if !focused || crate::game::is_active() || crate::bench::is_busy() || crate::tools::is_busy() || crate::presentmon::is_busy() {
        return Err(tr!("Actualizacion aplazada. Hay otra actividad en curso.", "Update postponed. Another activity is in progress.").into());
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
