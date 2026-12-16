// Oculta la consola en release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Primero: `tr!` (textos en dos idiomas) tiene que existir antes que los módulos que lo usan.
#[macro_use]
mod i18n;
mod auto;
mod bench;
mod bios;
mod cleaner;
mod game;
mod live;
mod presentmon;
mod ram;
mod ps;
mod startup;
mod store;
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

/// Idioma de los mensajes del backend (lo elige la interfaz). El menú y el texto del icono junto al reloj
/// cambian al momento.
#[tauri::command]
async fn set_lang(app: tauri::AppHandle, lang: String) -> Result<(), String> {
    let before = i18n::en();
    let r = i18n::set(&lang);
    // La interfaz lo llama en cada arranque. El icono junto al reloj solo se toca si el idioma cambia de verdad:
    // hablar con la barra de tareas justo al abrir (por ejemplo, recién actualizada) dejaba la app en el logo.
    if i18n::en() != before {
        if let Some(t) = app.tray_by_id(TRAY_ID) {
            if let Ok(m) = tray_menu(&app) {
                let _ = t.set_menu(Some(m));
            }
        }
        refresh_tray(&app);
    }
    r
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
async fn get_tweak_status() -> Result<std::collections::BTreeMap<String, Value>, String> {
    bg(tweaks::status_all).await
}

#[tauri::command]
async fn apply_tweak(id: String, confirmed: Option<bool>, operation: Option<String>) -> Result<tweaks::ApplyResult, String> {
    let r = bg(move || if let Some(operation) = operation { tweaks::operations::apply(&operation, &id, confirmed == Some(true)) } else if confirmed == Some(true) { tweaks::apply_confirmed(&id) } else { tweaks::apply(&id) }).await?;
    if r.ok {
        let _ = bench::mark_applied(""); // el "después" se medirá tras el próximo reinicio
    }
    failure_report(&r, "apply");
    Ok(r)
}

#[tauri::command]
async fn revert_tweak(id: String) -> Result<tweaks::ApplyResult, String> {
    let r = bg(move || tweaks::revert(&id)).await?;
    failure_report(&r, "revert");
    Ok(r)
}

/// Si un ajuste falló, lo informa en segundo plano (solo con el permiso ampliado; ver bench::report_failure).
fn failure_report(r: &tweaks::ApplyResult, op: &'static str) {
    if !r.ok && !r.unchanged {
        let (id, msg) = (r.id.clone(), r.message.clone());
        std::thread::spawn(move || bench::report_failure(&id, op, &msg));
    }
}

#[tauri::command]
async fn applied_tweaks() -> Result<Vec<String>, String> {
    bg(tweaks::applied_ids).await
}

#[tauri::command]
async fn tweak_history() -> Result<Vec<tweaks::OperationHistoryEntry>, String> {
    bg(tweaks::operation_history).await?
}

#[tauri::command]
async fn profile_operation_begin(name: String) -> Result<String, String> {
    bg(move || tweaks::operations::begin(name)).await?
}
#[tauri::command]
async fn profile_operations() -> Result<serde_json::Value, String> {
    bg(tweaks::operations::list).await?
}
#[tauri::command]
async fn profile_operation_undo(operation: String) -> Result<Vec<tweaks::ApplyResult>, String> {
    bg(move || tweaks::operations::undo(&operation)).await?
}

#[tauri::command]
async fn restart_explorer() -> Result<(), String> {
    bg(tweaks::restart_explorer).await
}

#[tauri::command]
async fn create_restore_point() -> Result<String, String> {
    bg(|| tweaks::create_restore_point(tr!("Optimaizer - antes de optimizar", "Optimaizer - before optimizing"))).await?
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
    let r = bg(move || game::set_persistent_priority(&exe, enabled)).await?;
    auto::mark_dirty(); // la lista de juegos del Modo Partida automático cambió
    r
}

#[tauri::command]
async fn list_persistent_priorities() -> Result<Vec<String>, String> {
    bg(game::list_persistent).await
}

#[tauri::command]
async fn purge_memory() -> Result<u64, String> {
    bg(ram::purge).await?
}

#[tauri::command]
fn ram_status() -> Value {
    ram::status()
}

#[tauri::command]
async fn ram_top() -> Result<Value, String> {
    bg(ram::top).await
}

#[tauri::command]
async fn ram_close(name: String) -> Result<(), String> {
    bg(move || ram::close(&name)).await?
}

#[tauri::command]
fn ram_auto_set(on: bool) -> Result<(), String> {
    ram::set_auto(on)
}

#[tauri::command]
fn memory_status() -> Value {
    let (total, avail, load) = win::memory();
    serde_json::json!({ "total": total, "avail": avail, "load": load })
}

#[tauri::command]
async fn list_installed_games() -> Result<Vec<game::InstalledGame>, String> {
    bg(game::list_installed).await
}

#[tauri::command]
async fn game_mode_start(app: tauri::AppHandle, pid: Option<u32>) -> Result<Value, String> {
    let r = bg(move || game::start(pid)).await?;
    // Solo una activación nueva cambia de dueño y vigila al juego: si ya estaba activo, sigue la partida que había.
    if r["started"] == true {
        auto::set_auto_session(false);
        if let Some(pid) = pid {
            watch_game(app.clone(), pid);
        }
    }
    refresh_tray(&app);
    Ok(r)
}

/// ¿Está activo el Modo Partida? La interfaz lo pregunta al abrirse (p. ej. si se activó solo desde la bandeja).
#[tauri::command]
fn game_mode_status() -> Value {
    serde_json::json!({ "active": game::is_active(), "auto": auto::is_auto_session() })
}

#[tauri::command]
async fn game_mode_stop(app: tauri::AppHandle) -> Result<Value, String> {
    let r = bg(game::stop).await?;
    auto::set_auto_session(false);
    refresh_tray(&app);
    Ok(r)
}

/// Oculta la ventana: el Modo Partida sigue activo desde el icono junto al reloj.
#[tauri::command]
fn hide_to_tray(window: tauri::WebviewWindow) -> Result<(), String> {
    use tauri::Emitter;
    let _ = window.emit("window-hidden", ());
    window.hide().map_err(|e| e.to_string())
}

/// Durante la prueba de FPS la ventana va al frente y encima de las demás: si queda tapada o minimizada,
/// Windows frena su dibujo y los FPS saldrían más bajos de lo real.
#[tauri::command]
fn bench_focus(window: tauri::WebviewWindow, on: bool) {
    if on {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    } else {
        let _ = window.set_always_on_top(false);
    }
}

const TRAY_ID: &str = "optimaizer";

/// El icono junto al reloj se ve durante el Modo Partida y, con el modo automático encendido, mientras espera a tus juegos.
fn refresh_tray(app: &tauri::AppHandle) {
    if let Some(t) = app.tray_by_id(TRAY_ID) {
        let active = game::is_active();
        let _ = t.set_tooltip(Some(if active {
            tr!("Optimaizer · Modo Partida activo", "Optimaizer · Match Mode active")
        } else {
            tr!("Optimaizer · esperando a que abras uno de tus juegos", "Optimaizer · waiting for you to open one of your games")
        }));
        let _ = t.set_visible(active || auto::config().enabled);
    }
}

/// Menú del icono junto al reloj, en el idioma actual.
fn tray_menu(app: &tauri::AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    let open = MenuItem::with_id(app, "open", tr!("Abrir Optimaizer", "Open Optimaizer"), true, None::<&str>)?;
    let measurements = MenuItem::with_id(app, "measurements", tr!("Abrir mediciones", "Open measurements"), true, None::<&str>)?;
    let tools = MenuItem::with_id(app, "tools", tr!("Abrir herramientas", "Open tools"), true, None::<&str>)?;
    let startup = MenuItem::with_id(app, "startup", tr!("Abrir inicio de Windows", "Open Windows startup"), true, None::<&str>)?;
    let cleanup = MenuItem::with_id(app, "cleanup", tr!("Abrir limpieza", "Open cleanup"), true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", tr!("Activar / Desactivar Modo Partida", "Toggle Match Mode"), true, None::<&str>)?;
    let purge = MenuItem::with_id(app, "purge", tr!("Liberar RAM en espera", "Free standby RAM"), true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", tr!("Salir (restaura todo)", "Quit (restores everything)"), true, None::<&str>)?;
    Menu::with_items(app, &[&open, &measurements, &tools, &startup, &cleanup, &toggle, &purge, &sep, &quit])
}

/// Aviso discreto de Windows. Mientras juegas a pantalla completa, Windows no lo muestra encima del juego:
/// lo deja en el centro de notificaciones.
fn notify(app: &tauri::AppHandle, title: &str, body: &str) {
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder().title(title).body(body).show();
}

/// Vigilante del Modo Partida automático (ver auto.rs). Una vuelta cada 3 s.
fn start_auto_watcher(app: tauri::AppHandle) {
    use tauri::Emitter;
    std::thread::spawn(move || {
        let mut games = vec![];
        let mut last = std::time::Instant::now();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3));
            if let Some((pid, exe, mut r)) = auto::tick(&mut games, &mut last) {
                if !game::is_active() { continue; }
                notify(
                    &app,
                    tr!("Modo Partida activado", "Match Mode turned on"),
                    &trf!(
                        "Detecté {exe}. Al cerrarlo, todo vuelve a como estaba.",
                        "Detected {exe}. When you close it, everything goes back to how it was."
                    ),
                );
                r["exe"] = Value::from(exe);
                refresh_tray(&app);
                let _ = app.emit("game-mode-auto", r);
                watch_game(app.clone(), pid);
            }
        }
    });
}

fn show_main(app: &tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        // La interfaz deja para este momento lo que no debe pasar con la ventana oculta (actualizarse, avisos).
        let _ = app.emit("window-shown", ());
    }
}

/// Optimaizer se abrió desde la tarea de inicio, sin ventana.
static STARTED_IN_TRAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[tauri::command]
fn started_in_tray() -> bool {
    STARTED_IN_TRAY.load(std::sync::atomic::Ordering::SeqCst)
}

/// Termina el Modo Partida (restaurando todo), avisa a la ventana y la vuelve a mostrar.
fn end_game_mode(app: &tauri::AppHandle, reason: &str) {
    use tauri::Emitter;
    let mut r = game::stop();
    let was_auto = auto::is_auto_session();
    auto::set_auto_session(false);
    r["reason"] = Value::from(reason);
    r["auto"] = Value::from(was_auto);
    refresh_tray(app);
    let _ = app.emit("game-mode-ended", r);
    // Si lo activó el vigilante y el juego se cerró, todo se restaura sin abrirte la ventana: solo un aviso.
    if was_auto && reason == "game_closed" {
        notify(
            app,
            tr!("Modo Partida desactivado", "Match Mode turned off"),
            tr!(
                "Cerraste el juego: plan de energía y lo demás, como estaban.",
                "You closed the game: your power plan and everything else are back as they were."
            ),
        );
    } else {
        show_main(app);
    }
}

/// Cuando el juego elegido se cierra, el Modo Partida se desactiva solo.
fn watch_game(app: tauri::AppHandle, pid: u32) {
    let session = game::session();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3));
        if !game::is_active() || game::session() != session {
            break;
        }
        if !win::process_alive(pid) {
            end_game_mode(&app, "game_closed");
            break;
        }
    });
}

#[tauri::command]
async fn kill_process(pid: u32) -> Result<(), String> {
    bg(move || game::kill(pid)).await?
}

/// Vuelve a abrir Optimaizer con permisos de administrador (Windows pide confirmación) y cierra esta ventana.
/// Si el usuario dice que no en el aviso de Windows, se queda abierta como estaba.
#[tauri::command]
async fn relaunch_admin(app: tauri::AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = exe.to_string_lossy().replace('\'', "''");
    // --after-pid: la copia nueva espera a que se cierre esta; si no, la «una sola copia» la cerraría al arrancar.
    let script = format!("Start-Process -FilePath '{path}' -ArgumentList '--after-pid','{}' -Verb RunAs -ErrorAction Stop", std::process::id());
    bg(move || ps::run(&script)).await?.map_err(|_| tr!("Windows no dio permisos de administrador", "Windows didn't grant Administrator rights").to_string())?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://")
        || url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"' || c == '\'')
    {
        return Err(tr!("Solo se permiten enlaces https", "Only https links are allowed").into());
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
async fn reboot_to_firmware() -> Result<String, String> {
    bg(bios::reboot_to_firmware).await?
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
async fn list_game_originals() -> Result<Vec<String>, String> {
    bg(game::owned_preferences).await?
}

#[tauri::command]
async fn prepare_game(path: String, exe: String, enabled: bool) -> Result<Value, String> {
    bg(move || {
        let gpu = game::set_gpu_preference(&path, enabled);
        let priority = if win::is_admin() { game::set_persistent_priority(&exe, enabled) }
            else { Err(tr!("Necesita permisos de administrador", "Administrator rights needed").into()) };
        auto::mark_dirty();
        serde_json::json!({
            "ok": gpu.is_ok() && priority.is_ok(),
            "rows": [
                ["GPU", gpu.map(|_| "OK".to_string()).unwrap_or_else(|e| e)],
                ["CPU", priority.map(|_| "OK".to_string()).unwrap_or_else(|e| e)]
            ]
        })
    }).await
}

#[tauri::command]
async fn set_gpu_preference(path: String, high: bool) -> Result<(), String> {
    let r = bg(move || game::set_gpu_preference(&path, high)).await?;
    auto::mark_dirty();
    r
}

#[tauri::command]
async fn auto_game_status() -> Result<Value, String> {
    bg(auto::status).await
}

#[tauri::command]
async fn auto_game_enable(app: tauri::AppHandle, on: bool) -> Result<Value, String> {
    auto::set_enabled(on)?;
    refresh_tray(&app);
    // Con el modo automático encendido, Optimaizer se abre solo (junto al reloj) al iniciar sesión.
    let r = bg(move || auto::set_autostart(on)).await?;
    Ok(serde_json::json!({ "autostart": r.is_ok(), "error": r.err() }))
}

#[tauri::command]
fn auto_game_set(exe: String, on: bool) -> Result<(), String> {
    auto::set_game(&exe, on)
}

/// FPS en tus juegos (PresentMon): empieza a escuchar antes de abrir el juego.
#[tauri::command]
async fn fps_game_start(exe: String, context: Option<String>) -> Result<(), String> {
    let context = context.unwrap_or_default();
    bg(move || presentmon::start(&exe, &context, presentmon::SECONDS)).await?
}

/// Empieza los 60 s ya (lo mismo que Ctrl+Mayús+F10).
#[tauri::command]
fn fps_game_mark() -> Result<(), String> {
    presentmon::mark()
}

#[tauri::command]
async fn fps_game_cancel() -> Result<(), String> {
    bg(presentmon::cancel).await
}

#[tauri::command]
fn fps_game_status() -> Value {
    presentmon::status()
}

#[tauri::command]
fn fps_game_forget(exe: String) {
    presentmon::forget(&exe)
}

#[tauri::command]
fn list_gpu_preferences() -> Vec<String> {
    game::list_gpu_preferences()
}

#[tauri::command]
fn bench_status() -> Value {
    bench::status()
}

#[tauri::command]
fn bench_consent(allow: bool) -> Result<(), String> {
    bench::set_consent(allow)
}

#[tauri::command]
fn bench_extended(allow: bool) -> Result<(), String> {
    bench::set_extended(allow)
}

#[tauri::command]
async fn bench_run(
    app: tauri::AppHandle,
    kind: String,
    fps_avg: Option<f64>,
    fps_low: Option<f64>,
    fps_ver: Option<u32>,
) -> Result<Value, String> {
    let version = app.package_info().version.to_string();
    bg(move || bench::run(&kind, &version, (fps_avg, fps_low, fps_ver))).await?
}

#[tauri::command]
fn bench_mark(profile: String) -> Result<(), String> {
    bench::mark_applied(&profile)
}

#[tauri::command]
async fn bench_dismiss_after() -> Result<(), String> {
    bg(bench::dismiss_after).await
}

/// Reinicia el PC y deja programado abrir Optimaizer al volver para medir el después.
#[tauri::command]
async fn bench_reboot_and_measure() -> Result<(), String> {
    bg(bench::schedule_after).await??;
    let msg = tr!("Optimaizer: reiniciando para medir el después", "Optimaizer: restarting to take the after measurement");
    ps::exec("shutdown.exe", &["/r", "/t", "10", "/c", msg]).map(|_| ())
}

#[tauri::command]
async fn bench_send(kind: String, sys: Value) -> Result<(), String> {
    bg(move || bench::send(&kind, &sys)).await?
}

#[tauri::command]
async fn reboot_now() -> Result<(), String> {
    bg(|| {
        let msg = tr!("Optimaizer: reiniciando para aplicar cambios", "Optimaizer: restarting to apply changes");
        ps::exec("shutdown.exe", &["/r", "/t", "10", "/c", msg]).map(|_| ())
    })
    .await?
}

fn main() {
    // Abierta desde «Abrir como administrador»: espera (hasta 10 s) a que se cierre la copia anterior.
    let args: Vec<String> = std::env::args().collect();
    if let Some(pid) = args.iter().position(|a| a == "--after-pid").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<u32>().ok()) {
        for _ in 0..100 {
            if !win::process_alive(pid) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    tauri::Builder::default()
        // Una sola copia abierta: si ya está junto al reloj y la abres otra vez, se muestra la ventana
        // (dos copias vigilarían los juegos a la vez).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        // Antes de pintar nada: si las animaciones de Windows las apagó Optimaizer («Efectos visuales en modo
        // rendimiento»), la interfaz sigue animada desde el primer cuadro (ui/app.js: motionPref).
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("optimaizer-fx")
                .js_init_script(format!("window.__OPTIMAIZER_FX__={};", tweaks::reg_tweak_on("visual_fx")))
                .build(),
        )
        .manage(updates::Pending(std::sync::Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            set_lang,
            get_system_info,
            get_catalog,
            get_tweak_status,
            apply_tweak,
            revert_tweak,
            applied_tweaks,
            tweak_history,
            profile_operation_begin,
            profile_operations,
            profile_operation_undo,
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
            ram_status,
            ram_top,
            ram_close,
            ram_auto_set,
            list_installed_games,
            game_mode_start,
            game_mode_stop,
            game_mode_status,
            auto_game_status,
            started_in_tray,
            auto_game_enable,
            auto_game_set,
            fps_game_start,
            fps_game_mark,
            fps_game_cancel,
            fps_game_status,
            fps_game_forget,
            hide_to_tray,
            bench_focus,
            relaunch_admin,
            kill_process,
            open_url,
            reboot_now,
            live_stats,
            list_tools,
            run_tool,
            list_bloat,
            remove_bloat,
            set_gpu_preference,
            prepare_game,
            list_game_originals,
            list_gpu_preferences,
            list_drivers,
            scan_driver_updates,
            install_driver_updates,
            bios_info,
            reboot_to_firmware,
            bench_status,
            bench_consent,
            bench_extended,
            bench_run,
            bench_mark,
            bench_dismiss_after,
            bench_reboot_and_measure,
            bench_send,
            updates::app_version,
            updates::check_update,
            updates::install_update,
            #[cfg(debug_assertions)]
            updates::verify_update_download
        ])
        .setup(|app| {
            // Si el Modo Partida quedó a medias la última vez, devuelve el plan de energía original.
            std::thread::spawn(game::restore_leftover_plan);
            std::thread::spawn(presentmon::cleanup_leftovers);
            // Apagar, reiniciar o cerrar sesión con el Modo Partida activo: se devuelve el plan de energía antes de salir.
            win::on_session_end(|| {
                presentmon::cancel();
                if game::is_active() {
                    game::stop();
                }
            });
            std::thread::spawn(ram::watch); // vacía la RAM en espera mientras juegas, si lo activaste
            use tauri::Manager;
            // Abierto tras reiniciar para medir el después: se borra ya la tarea para que no se repita en cada inicio.
            // Con Inicio rápido, apagar y encender no es un reinicio de verdad: la tarea se queda hasta que lo sea.
            if std::env::args().any(|a| a == "--medir-despues") && bench::status()["waiting_reboot"] != true {
                std::thread::spawn(bench::unschedule_after);
            }
            // Abierto por la tarea de inicio: sin ventana, solo el icono junto al reloj.
            let from_task = std::env::args().any(|a| a == auto::TRAY_ARG);
            STARTED_IN_TRAY.store(from_task, std::sync::atomic::Ordering::SeqCst);
            if from_task && !auto::config().enabled && !auto::config_damaged() {
                // Quedó la tarea pero el modo automático está apagado: se borra y no se abre nada.
                let _ = auto::set_autostart(false);
                app.handle().exit(0);
                return Ok(());
            }
            if let Some(w) = app.get_webview_window("main") {
                if let Ok(h) = w.hwnd() {
                    win::style_titlebar(h.0 as isize);
                }
                if !from_task {
                    let _ = w.show();
                }
            }
            std::thread::spawn(auto::sync_autostart);
            // Icono junto al reloj: solo se ve mientras el Modo Partida está activo.
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
            let menu = tray_menu(app.handle())?;
            let mut tray = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip(tr!("Optimaizer · Modo Partida activo", "Optimaizer · Match Mode active"))
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show_main(app),
                    "measurements" | "tools" | "startup" | "cleanup" => {
                        use tauri::Emitter;
                        let view = match e.id.as_ref() {
                            "measurements" => "mediciones",
                            "tools" => "herramientas",
                            "startup" => "inicio",
                            _ => "limpieza",
                        };
                        show_main(app);
                        let _ = app.emit("tray-navigate", view);
                    }
                    "toggle" => {
                        if game::is_active() {
                            end_game_mode(app, "tray");
                        } else {
                            let app2 = app.clone();
                            std::thread::spawn(move || {
                                use tauri::Emitter;
                                let r = game::start(None);
                                if r["started"] == true {
                                    auto::set_auto_session(false);
                                }
                                refresh_tray(&app2);
                                let _ = app2.emit("game-mode-auto", serde_json::json!({ "steps": r["steps"], "active": r["active"], "exe": "bandeja" }));
                                notify(&app2, tr!("Modo Partida activado", "Match Mode active"), tr!("Activado desde la bandeja del sistema.", "Turned on from the system tray."));
                            });
                        }
                    }
                    "purge" => {
                        let app2 = app.clone();
                        std::thread::spawn(move || {
                            match ram::purge() {
                                Ok(b) => {
                                    let mb = b / (1024 * 1024);
                                    notify(&app2, tr!("RAM en espera liberada", "Standby RAM freed"), &trf!("{mb} MB liberados.", "{mb} MB freed."));
                                }
                                Err(err) => notify(&app2, "Optimaizer", &err),
                            }
                        });
                    }
                    "quit" => {
                        if game::is_active() {
                            game::stop();
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(t.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            refresh_tray(app.handle());
            start_auto_watcher(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Con el Modo Partida activo, cerrar la ventana la oculta: el plan de energía sigue hasta desactivarlo.
            // Con el modo automático encendido también: Optimaizer sigue junto al reloj esperando a tus juegos.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if game::is_active() || auto::config().enabled {
                    use tauri::Emitter;
                    api.prevent_close();
                    let _ = window.emit("window-hidden", ());
                    let _ = window.hide();
                }
            }
            // WebView2 no se entera de que la ventana está minimizada o sin foco: se lo decimos, para que la
            // interfaz pare sus animaciones (medido: de ~6 % de un núcleo a ~0 % mientras juegas).
            match event {
                tauri::WindowEvent::Resized(_) => {
                    use tauri::Emitter;
                    let _ = window.emit("window-minimized", window.is_minimized().unwrap_or(false));
                }
                tauri::WindowEvent::Focused(f) => {
                    use tauri::Emitter;
                    let _ = window.emit("window-focus", *f);
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error al iniciar Optimaizer")
        .run(|_, e| {
            // Al salir no queda PresentMon escuchando, y el Modo Partida devuelve el plan de energía y la prioridad.
            if let tauri::RunEvent::Exit = e {
                presentmon::cancel();
                if game::is_active() {
                    game::stop();
                }
            }
        });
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
