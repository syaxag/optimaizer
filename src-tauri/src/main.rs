// Oculta la consola en release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bios;
mod cleaner;
mod game;
mod ps;
mod startup;
mod system;
mod drivers;
mod tools;
mod tweaks;
mod updates;
mod win;

use serde_json::Value;
use tauri::async_runtime::spawn_blocking;

/// Ejecuta trabajo bloqueante fuera del hilo de la interfaz.
async fn bg<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    spawn_blocking(f).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_system_info() -> Result<Value, String> {
    bg(system::info).await
}

#[tauri::command]
fn get_catalog() -> tweaks::Catalog {
    tweaks::catalog()
}

#[tauri::command]
async fn get_tweak_status() -> Result<Value, String> {
    bg(|| serde_json::to_value(tweaks::status_all()).unwrap()).await
}

#[tauri::command]
async fn apply_tweak(id: String) -> Result<tweaks::ApplyResult, String> {
    bg(move || tweaks::apply(&id)).await
}

#[tauri::command]
async fn revert_tweak(id: String) -> Result<tweaks::ApplyResult, String> {
    bg(move || tweaks::revert(&id)).await
}

#[tauri::command]
async fn applied_tweaks() -> Result<Vec<String>, String> {
    bg(tweaks::applied_ids).await
}

#[tauri::command]
async fn restart_explorer() -> Result<(), String> {
    bg(tweaks::restart_explorer).await
}

#[tauri::command]
async fn create_restore_point() -> Result<String, String> {
    bg(|| tweaks::create_restore_point("Optimaizer - antes de optimizar")).await?
}

#[tauri::command]
async fn scan_junk() -> Result<Vec<cleaner::ScanItem>, String> {
    bg(cleaner::scan).await
}

#[tauri::command]
async fn clean_junk(ids: Vec<String>) -> Result<Vec<cleaner::CleanResult>, String> {
    bg(move || cleaner::clean(&ids)).await
}

#[tauri::command]
async fn flush_dns() -> Result<String, String> {
    bg(cleaner::flush_dns).await?
}

#[tauri::command]
async fn list_startup() -> Result<Vec<startup::StartupItem>, String> {
    bg(startup::list).await
}

#[tauri::command]
async fn set_startup(id: String, enabled: bool) -> Result<(), String> {
    bg(move || startup::set_enabled(&id, enabled)).await?
}

#[tauri::command]
async fn list_game_processes() -> Result<Value, String> {
    bg(game::list_processes).await
}

#[tauri::command]
async fn boost_process(pid: u32, level: String) -> Result<(), String> {
    bg(move || win::set_priority(pid, &level)).await?
}

#[tauri::command]
async fn set_persistent_priority(exe: String, enabled: bool) -> Result<(), String> {
    bg(move || game::set_persistent_priority(&exe, enabled)).await?
}

#[tauri::command]
async fn list_persistent_priorities() -> Result<Vec<String>, String> {
    bg(game::list_persistent).await
}

#[tauri::command]
async fn purge_memory() -> Result<u64, String> {
    bg(win::purge_standby_list).await?
}

#[tauri::command]
fn memory_status() -> Value {
    let (total, avail, load) = win::memory();
    serde_json::json!({ "total": total, "avail": avail, "load": load })
}

#[tauri::command]
async fn game_mode_start(pid: Option<u32>) -> Result<Value, String> {
    bg(move || game::start(pid)).await
}

#[tauri::command]
async fn game_mode_stop() -> Result<Value, String> {
    bg(game::stop).await
}

#[tauri::command]
async fn kill_process(pid: u32) -> Result<(), String> {
    bg(move || game::kill(pid)).await?
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Solo se permiten enlaces https".into());
    }
    // explorer.exe devuelve código 1 aunque abra el enlace, así que ignoramos el resultado.
    let _ = ps::exec("explorer.exe", &[&url]);
    Ok(())
}

#[tauri::command]
fn live_stats() -> Value {
    let (total, avail, load) = win::memory();
    serde_json::json!({ "cpu": win::cpu_usage(), "ram": load, "ram_used": total - avail, "ram_total": total })
}

#[tauri::command]
fn list_tools() -> Vec<tools::Tool> {
    tools::TOOLS.to_vec()
}

#[tauri::command]
async fn run_tool(id: String) -> Result<tools::ToolResult, String> {
    bg(move || tools::run(&id)).await?
}

#[tauri::command]
async fn bios_info() -> Result<Value, String> {
    bg(bios::info).await
}

#[tauri::command]
fn reboot_to_firmware() -> Result<String, String> {
    bios::reboot_to_firmware()
}

#[tauri::command]
async fn list_drivers() -> Result<Value, String> {
    bg(drivers::list_installed).await
}

#[tauri::command]
async fn scan_driver_updates() -> Result<Value, String> {
    bg(drivers::scan_updates).await?
}

#[tauri::command]
async fn install_driver_updates(ids: Vec<String>) -> Result<Value, String> {
    bg(move || drivers::install_updates(&ids)).await?
}

#[tauri::command]
async fn list_bloat() -> Result<Value, String> {
    bg(tools::list_bloat).await
}

#[tauri::command]
async fn remove_bloat(patterns: Vec<String>) -> Result<Value, String> {
    bg(move || tools::remove_bloat(&patterns)).await
}

#[tauri::command]
async fn set_gpu_preference(path: String, high: bool) -> Result<(), String> {
    bg(move || game::set_gpu_preference(&path, high)).await?
}

#[tauri::command]
fn list_gpu_preferences() -> Vec<String> {
    game::list_gpu_preferences()
}

#[tauri::command]
fn reboot_now() -> Result<(), String> {
    ps::exec("shutdown.exe", &["/r", "/t", "10", "/c", "Optimaizer: reiniciando para aplicar cambios"]).map(|_| ())
}

/// Pruebas de solo lectura contra el Windows real: `cargo test -- --ignored --nocapture`.
/// No aplican ni borran nada.
#[cfg(test)]
mod smoke {
    use super::*;

    #[test]
    fn catalog_is_valid() {
        let c = tweaks::catalog();
        assert!(c.tweaks.len() >= 40);
        for t in &c.tweaks {
            assert!(c.categories.iter().any(|k| k.id == t.category), "{} sin categoría", t.id);
            assert!(t.level <= 3 && !t.actions.is_empty(), "{}", t.id);
        }
    }

    #[test]
    #[ignore]
    fn read_only_against_this_pc() {
        let info = system::info();
        println!("SYSTEM {}", info);
        let st = tweaks::status_all();
        let on: Vec<_> = st.iter().filter(|(_, v)| v["state"] != "off").map(|(k, v)| format!("{k}={}", v["state"])).collect();
        println!("STATUS ({} ajustes) activos: {:?}", st.len(), on);
        for s in cleaner::scan() {
            println!("CLEAN {:<12} {:>8} MB {:>6} archivos", s.id, s.bytes / 1_048_576, s.files);
        }
        for i in startup::list() {
            println!("STARTUP {:<30} enabled={} [{}]", i.name, i.enabled, i.source);
        }
        let procs = game::list_processes();
        println!("PROCS {}", procs.as_array().map(|a| a.len()).unwrap_or(0));
        println!("PERSIST {:?}", game::list_persistent());
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending(std::sync::Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            get_catalog,
            get_tweak_status,
            apply_tweak,
            revert_tweak,
            applied_tweaks,
            restart_explorer,
            create_restore_point,
            scan_junk,
            clean_junk,
            flush_dns,
            list_startup,
            set_startup,
            list_game_processes,
            boost_process,
            set_persistent_priority,
            list_persistent_priorities,
            purge_memory,
            memory_status,
            game_mode_start,
            game_mode_stop,
            kill_process,
            open_url,
            reboot_now,
            live_stats,
            list_tools,
            run_tool,
            list_bloat,
            remove_bloat,
            set_gpu_preference,
            list_gpu_preferences,
            list_drivers,
            scan_driver_updates,
            install_driver_updates,
            bios_info,
            reboot_to_firmware,
            updates::app_version,
            updates::check_update,
            updates::install_update,
            #[cfg(debug_assertions)]
            updates::verify_update_download
        ])
        .setup(|app| {
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                if let Ok(h) = w.hwnd() {
                    win::style_titlebar(h.0 as isize);
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al iniciar Optimaizer");
}
