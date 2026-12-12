//! Ensayos que cambian el plan de energía, exclusivos de Windows desechable.
use super::*;
use std::process::Command;
use std::time::{Duration, Instant};

fn disposable() -> bool {
    std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && std::env::var("OPTIMAIZER_PRUEBA_AJUSTES").as_deref() == Ok("maquina-desechable")
}

pub(crate) fn windows_packages() -> Result<String, String> {
    if !disposable() { return Err("Disposable Windows required".into()); }
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/test_windows_packages.ps1");
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script).status().map_err(|e| e.to_string())?;
    if status.success() { Ok("portable, instalador, datos anteriores y desinstalador comprobados".into()) }
    else { Err(format!("El ensayo de paquetes termino con {status}. Consultar su salida en el registro del job.")) }
}

#[test]
#[ignore = "solo en Windows desechable, como proceso hijo del ensayo de recuperación"]
fn crash_worker() {
    assert!(disposable());
    assert_eq!(std::env::var("OPTIMAIZER_CRASH_WORKER").as_deref(), Ok("child"));
    let result = start(None);
    assert_eq!(result["active"], true);
    assert!(plan_file().exists());
    std::fs::write(crate::tweaks::data_dir().join("crash-ready"), b"ready").unwrap();
    loop { std::thread::sleep(Duration::from_secs(1)); }
}

pub(crate) fn forced_close_recovery() -> Result<String, String> {
    if !disposable() { return Err("Disposable Windows required".into()); }
    const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
    const MANUAL: &str = "0e7a1100-0000-4000-8000-000000000001";
    let original = active_plan().ok_or("Cannot read initial power plan")?;
    let ready = crate::tweaks::data_dir().join("crash-ready");
    let mut child: Option<std::process::Child> = None;
    let result = (|| {
        ps::exec("powercfg.exe", &["/duplicatescheme", BALANCED, MANUAL])?;
        for manual in [false, true] {
            ps::exec("powercfg.exe", &["/setactive", BALANCED])?;
            let _ = std::fs::remove_file(&ready);
            child = Some(Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                .args(["--exact", "game::recovery_tests::crash_worker", "--ignored", "--nocapture"])
                .env("OPTIMAIZER_CRASH_WORKER", "child")
                .spawn().map_err(|e| e.to_string())?);
            let begin = Instant::now();
            while !ready.exists() {
                if begin.elapsed() > Duration::from_secs(30) { return Err("Crash worker timeout".into()); }
                if child.as_mut().unwrap().try_wait().map_err(|e| e.to_string())?.is_some() {
                    return Err("Crash worker exited before changing the power plan".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let worker = child.as_mut().unwrap();
            worker.kill().map_err(|e| e.to_string())?;
            worker.wait().map_err(|e| e.to_string())?;
            child = None;
            assert!(plan_file().exists(), "forced close must preserve the original");
            if manual { ps::exec("powercfg.exe", &["/setactive", MANUAL])?; }
            // Este proceso tiene una sesión nueva, igual que al volver a abrir la aplicación.
            restore_leftover_plan();
            let expected = if manual { MANUAL } else { BALANCED };
            if active_plan().as_deref() != Some(expected) || plan_file().exists() {
                return Err(format!("Recovery failed with manual change = {manual}"));
            }
        }
        Ok("cierre forzado recuperado en otra sesión y cambio manual conservado".into())
    })();
    if let Some(mut worker) = child { let _ = worker.kill(); let _ = worker.wait(); }
    let _ = std::fs::remove_file(ready);
    let _ = ps::exec("powercfg.exe", &["/setactive", &original]);
    let _ = ps::exec("powercfg.exe", &["/delete", MANUAL]);
    result
}
