//! Ensayos que cambian el plan de energía: Windows desechable y casos locales opt-in.
use super::*;
use std::process::Command;
use std::time::{Duration, Instant};

fn disposable() -> bool {
    std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && std::env::var("OPTIMAIZER_PRUEBA_AJUSTES").as_deref() == Ok("maquina-desechable")
}

pub(crate) fn windows_packages() -> Result<String, String> {
    if !disposable() {
        return Err("Disposable Windows required".into());
    }
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/test_windows_packages.ps1");
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(script)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok("portable, instalador, datos anteriores y desinstalador comprobados".into())
    } else {
        Err(format!("El ensayo de paquetes termino con {status}. Consultar su salida en el registro del job."))
    }
}

#[test]
#[ignore = "solo en Windows desechable, como proceso hijo del ensayo de recuperación"]
fn crash_worker() {
    assert!(disposable());
    assert_eq!(
        std::env::var("OPTIMAIZER_CRASH_WORKER").as_deref(),
        Ok("child")
    );
    let result = start(None);
    assert_eq!(result["active"], true);
    assert!(plan_file().exists());
    std::fs::write(crate::tweaks::data_dir().join("crash-ready"), b"ready").unwrap();
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

pub(crate) fn forced_close_recovery() -> Result<String, String> {
    if !disposable() {
        return Err("Disposable Windows required".into());
    }
    const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
    const MANUAL: &str = "0e7a1100-0000-4000-8000-000000000001";
    if plan_file().exists() {
        return Err("A recovery journal already exists; refusing to overwrite it".into());
    }
    let original = active_plan().ok_or("Cannot read initial power plan")?;
    let ready = crate::tweaks::data_dir().join("crash-ready");
    let mut child: Option<std::process::Child> = None;
    let mut manual_created = false;
    let result = (|| {
        ps::exec("powercfg.exe", &["/duplicatescheme", BALANCED, MANUAL])?;
        manual_created = true;
        for manual in [false, true] {
            ps::exec("powercfg.exe", &["/setactive", BALANCED])?;
            let _ = std::fs::remove_file(&ready);
            child = Some(
                Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                    .args([
                        "--exact",
                        "game::recovery_tests::crash_worker",
                        "--ignored",
                        "--nocapture",
                    ])
                    .env("OPTIMAIZER_CRASH_WORKER", "child")
                    .spawn()
                    .map_err(|e| e.to_string())?,
            );
            let begin = Instant::now();
            while !ready.exists() {
                if begin.elapsed() > Duration::from_secs(30) {
                    return Err("Crash worker timeout".into());
                }
                let worker = child.as_mut().ok_or("Crash worker was not started")?;
                if worker.try_wait().map_err(|e| e.to_string())?.is_some() {
                    return Err("Crash worker exited before changing the power plan".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let worker = child.as_mut().ok_or("Crash worker was not started")?;
            worker.kill().map_err(|e| e.to_string())?;
            worker.wait().map_err(|e| e.to_string())?;
            child = None;
            if !plan_file().exists() {
                return Err("Forced close did not preserve the recovery journal".into());
            }
            if manual {
                ps::exec("powercfg.exe", &["/setactive", MANUAL])?;
            }
            // Este proceso tiene una sesión nueva, igual que al volver a abrir la aplicación.
            restore_leftover_plan();
            let expected = if manual { MANUAL } else { BALANCED };
            if active_plan().as_deref() != Some(expected) || plan_file().exists() {
                return Err(format!("Recovery failed with manual change = {manual}"));
            }
        }
        Ok("cierre forzado recuperado en otra sesión y cambio manual conservado".into())
    })();
    let mut cleanup = vec![];
    if let Some(mut worker) = child {
        if worker.try_wait().ok().flatten().is_none() {
            if let Err(e) = worker.kill() {
                cleanup.push(format!("could not stop crash worker: {e}"));
            }
        }
        if let Err(e) = worker.wait() {
            cleanup.push(format!("could not reap crash worker: {e}"));
        }
    }
    if let Err(e) = std::fs::remove_file(&ready) {
        if e.kind() != std::io::ErrorKind::NotFound {
            cleanup.push(format!("could not remove readiness marker: {e}"));
        }
    }
    // Si el ensayo falló en mitad de la recuperación, volver a intentar la restauración antes de
    // restituir el plan inicial. El diario se conserva si aún no se pudo restaurar.
    if plan_file().exists() {
        restore_leftover_plan();
    }
    if plan_file().exists() {
        cleanup.push("recovery journal remains after cleanup attempt".into());
    }
    if let Err(e) = ps::exec("powercfg.exe", &["/setactive", &original]) {
        cleanup.push(format!(
            "could not restore original power plan {original}: {e}"
        ));
    }
    if active_plan().as_deref() != Some(original.as_str()) {
        cleanup.push(format!(
            "original power plan {original} is not active after cleanup"
        ));
    }
    if manual_created {
        if let Err(e) = ps::exec("powercfg.exe", &["/delete", MANUAL]) {
            cleanup.push(format!("could not remove temporary power plan: {e}"));
        }
    }
    match (result, cleanup.is_empty()) {
        (Ok(message), true) => Ok(message),
        (Err(error), true) => Err(error),
        (Ok(_), false) => Err(cleanup.join("; ")),
        (Err(error), false) => Err(format!("{error}; cleanup: {}", cleanup.join("; "))),
    }
}

/// Fase 1 del ensayo manual de reinicio real. El proceso termina dejando el diario como lo haría
/// una pérdida de energía; una invocación posterior al reinicio ejecuta la fase de verificación.
#[test]
#[ignore = "cambia temporalmente el plan de energía y prepara un reinicio real"]
fn reinicio_real_preparar() {
    if std::env::var("OPTIMAIZER_PRUEBA_REINICIO").as_deref() != Ok("preparar") {
        return;
    }
    const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
    let marker = crate::tweaks::data_dir().join("reboot-test-original-plan.json");
    assert!(
        !marker.exists(),
        "Hay un ensayo de reinicio anterior sin cerrar."
    );
    assert!(
        !plan_file().exists(),
        "Hay una recuperación de Modo Partida pendiente."
    );
    let original = active_plan().expect("No se pudo leer el plan de energía original");
    assert_ne!(
        original, BALANCED,
        "El plan actual ya es Equilibrado; se necesita otra base."
    );
    let before_boot = ps::run(
        "(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToUniversalTime().ToString('o')",
    )
    .expect("No se pudo leer la hora de inicio de Windows");
    std::fs::write(
        &marker,
        serde_json::json!({"original": original, "boot": before_boot}).to_string(),
    )
    .expect("No se pudo guardar el plan original del ensayo");

    if let Err(error) = ps::exec("powercfg.exe", &["/setactive", BALANCED]) {
        let _ = std::fs::remove_file(&marker);
        panic!("No se pudo preparar el plan Equilibrado: {error}");
    }
    let started = start(None);
    if started["active"] != true
        || !plan_file().exists()
        || active_plan().as_deref() != Some(OUR_PLAN)
    {
        restore_leftover_plan();
        let _ = ps::exec("powercfg.exe", &["/setactive", &original]);
        let _ = std::fs::remove_file(&marker);
        panic!("No se pudo dejar activo y respaldado el Modo Partida: {started}");
    }
    eprintln!("Ensayo preparado: reinicia Windows y ejecuta la fase `verificar` después de iniciar sesión.");
}

/// Fase 2, tras el reinicio. Sirve también si Optimaizer ya se abrió e hizo la recuperación al iniciar.
#[test]
#[ignore = "verifica el resultado después del reinicio real de Windows"]
fn reinicio_real_verificar() {
    if std::env::var("OPTIMAIZER_PRUEBA_REINICIO").as_deref() != Ok("verificar") {
        return;
    }
    const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
    let marker = crate::tweaks::data_dir().join("reboot-test-original-plan.json");
    let saved: Value = serde_json::from_slice(
        &std::fs::read(&marker).expect("No se encontró el marcador de preparación"),
    )
    .expect("El marcador de preparación está dañado");
    let original = saved["original"]
        .as_str()
        .expect("Falta el plan original")
        .to_string();
    let old_boot = saved["boot"]
        .as_str()
        .expect("Falta la hora de inicio anterior");
    let new_boot = ps::run(
        "(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToUniversalTime().ToString('o')",
    )
    .expect("No se pudo leer la hora de inicio de Windows");
    assert_ne!(
        new_boot, old_boot,
        "Windows no se ha reiniciado desde la fase de preparación."
    );

    restore_leftover_plan();
    let recovered = !plan_file().exists() && active_plan().as_deref() == Some(BALANCED);
    // Siempre devuelve el plan personal incluso si la comprobación de recuperación falla.
    let restored_original = ps::exec("powercfg.exe", &["/setactive", &original]).is_ok()
        && active_plan().as_deref() == Some(original.as_str());
    if restored_original {
        let _ = std::fs::remove_file(&marker);
    }
    assert!(
        restored_original,
        "No se pudo restituir el plan original del equipo ({original})."
    );
    assert!(
        recovered,
        "Windows reinició, pero el Modo Partida no restauró Equilibrado ni limpió su diario."
    );
    eprintln!("Reinicio real confirmado; Modo Partida restauró Equilibrado y se restituyó el plan original {original}.");
}
