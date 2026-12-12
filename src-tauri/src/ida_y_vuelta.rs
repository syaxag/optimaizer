//! Prueba de ida y vuelta de los ajustes del catálogo: aplica cada uno, comprueba que quedó activo,
//! lo revierte y comprueba que cada valor volvió exactamente a como estaba.
//!
//! La prueba completa cambia Windows de verdad, así que solo corre en una máquina desechable de
//! GitHub Actions (`.github/workflows/ajustes.yml`). En cualquier otro PC no hace nada.

use super::*;

/// Ajustes que no se prueban en la máquina de GitHub, y por qué.
const NO_EN_CI: &[(&str, &str)] = &[
    ("nic_power_off", "reinicia la tarjeta de red y cortaría la conexión con GitHub"),
    ("nic_irq_mod_off", "reinicia la tarjeta de red y cortaría la conexión con GitHub"),
];

#[derive(Debug, PartialEq)]
enum Veredicto {
    Bien,
    Saltado(String),
    Fallo(String),
}

/// ¿Está esta acción en el estado que pone el ajuste? None = no se puede saber aquí (p. ej. el servicio no existe).
fn activa(a: &Action) -> Option<bool> {
    match a {
        Action::Reg { path, name, kind, value } => Some(reg_matches(path, name, kind, value)),
        Action::Svc { name, start } => svc_start(name).map(|c| c == start_code(start) || (c == 4 && start == "manual")),
        Action::Ps { check, .. } => Some(
            ps::run(&format!("[bool](& {{ {check} }})")).map(|s| s.trim().eq_ignore_ascii_case("true")).unwrap_or(false),
        ),
    }
}

/// Huella del estado actual de lo que toca una acción, para comparar antes y después.
fn huella(a: &Action) -> Value {
    match a {
        Action::Ps { read, .. } if read.is_empty() => serde_json::json!({ "check": activa(a) }),
        _ => serde_json::to_value(snapshot(a)).unwrap_or_default(),
    }
}

/// Aplica y revierte un ajuste. `romper` simula un revertir defectuoso (vuelve a aplicar la primera acción).
fn ida_y_vuelta(t: &Tweak, romper: bool) -> Veredicto {
    let antes: Vec<Value> = t.actions.iter().map(huella).collect();

    let mut problemas = vec![];
    let r = apply_tweak(t);
    let estados: Vec<bool> = t.actions.iter().filter_map(activa).collect();
    if !r.ok {
        problemas.push(format!("no se pudo aplicar: {}", r.message));
    } else if !estados.is_empty() && !(if t.any { estados.iter().any(|&b| b) } else { estados.iter().all(|&b| b) }) {
        problemas.push("tras aplicarlo no aparece como activo".to_string());
    }

    // Se revierte siempre, también si aplicar falló: no debe quedar nada a medias.
    let r = revert_tweak(t);
    if !r.ok {
        problemas.push(format!("revertir dio error: {}", r.message));
    }
    if romper {
        let _ = apply_action(&t.actions[0]);
    }
    let despues: Vec<Value> = t.actions.iter().map(huella).collect();
    for (i, (a, d)) in antes.iter().zip(&despues).enumerate() {
        if a != d {
            problemas.push(format!("la acción {} no volvió a su valor: antes {a}, después {d}", i + 1));
        }
    }
    if load_backup().contains_key(&t.id) {
        problemas.push("quedó en la copia de seguridad tras revertir".into());
    }
    if !problemas.is_empty() {
        Veredicto::Fallo(problemas.join(" · "))
    } else if estados.is_empty() {
        Veredicto::Saltado("nada que comprobar: lo que toca no existe en este Windows".into())
    } else {
        Veredicto::Bien
    }
}

fn veredicto(t: &Tweak, build: u32, romper: &str) -> Veredicto {
    if let Some((_, por_que)) = NO_EN_CI.iter().find(|(id, _)| *id == t.id) {
        return Veredicto::Saltado((*por_que).into());
    }
    if build < t.min_build {
        return Veredicto::Saltado(format!("necesita Windows {} o posterior", t.min_build));
    }
    ida_y_vuelta(t, romper == t.id)
}

/// Prueba completa sobre el catálogo real. Solo en la máquina desechable de GitHub Actions.
#[test]
#[ignore = "cambia Windows de verdad: solo en la máquina desechable de GitHub Actions"]
fn todos_los_ajustes_ida_y_vuelta() {
    let en_ci = std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && std::env::var("OPTIMAIZER_PRUEBA_AJUSTES").as_deref() == Ok("maquina-desechable");
    if !en_ci {
        eprintln!("No es la máquina desechable de GitHub: no se toca nada.");
        return;
    }
    let solo: Vec<String> = std::env::var("OPTIMAIZER_AJUSTES")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let romper = std::env::var("OPTIMAIZER_ROMPER").unwrap_or_default();
    let build = crate::win::os_build();

    let mut filas = vec![];
    let mut fallos = vec![];
    for t in catalog().tweaks.iter().filter(|t| solo.is_empty() || solo.contains(&t.id)) {
        let inicio = std::time::Instant::now();
        let v = veredicto(t, build, &romper);
        let (icono, texto) = match &v {
            Veredicto::Bien => ("✅", "bien".to_string()),
            Veredicto::Saltado(m) => ("⏭️", format!("saltado: {m}")),
            Veredicto::Fallo(m) => ("❌", format!("FALLO: {m}")),
        };
        println!("{icono} {} ({:.1} s) — {texto}", t.id, inicio.elapsed().as_secs_f32());
        filas.push(format!("| {icono} | `{}` | {} |", t.id, texto.replace('|', "\\|").replace('\n', " ")));
        if let Veredicto::Fallo(m) = v {
            fallos.push(format!("{}: {m}", t.id));
        }
    }

    // Fase 4: el Modo Partida automático de punta a punta (también cambia el plan de energía) y su inicio con Windows.
    type Prueba = fn() -> Result<String, String>;
    let extras: [(&str, Prueba); 6] = [
        ("recuperacion_perfil", crate::tweaks::operations::verify_recovery),
        ("partida_automatica", crate::auto::punta_a_punta),
        ("inicio_con_windows", crate::auto::inicio_con_windows_ida_y_vuelta),
        // Fase 5: PresentMon arranca y se cierra limpio. La comparación con una escena 3D necesita gráfica real
        // (la de GitHub es "Hyper-V Video" y PresentMon no ve fotogramas): se hace en un PC, con permiso.
        ("fps_presentmon", crate::presentmon::prueba_arranque_y_parada),
        ("recuperacion_cierre_forzado", crate::game::recovery_tests::forced_close_recovery),
        ("paquetes_windows", crate::game::recovery_tests::windows_packages),
    ];
    for (id, prueba) in extras {
        if !(solo.is_empty() || solo.iter().any(|s| s == id)) {
            continue;
        }
        let inicio = std::time::Instant::now();
        let (icono, texto) = match prueba() {
            Ok(m) => ("✅", format!("bien: {m}")),
            Err(m) => {
                fallos.push(format!("{id}: {m}"));
                ("❌", format!("FALLO: {m}"))
            }
        };
        println!("{icono} {id} ({:.1} s) — {texto}", inicio.elapsed().as_secs_f32());
        filas.push(format!("| {icono} | `{id}` | {} |", texto.replace('|', "\\|")));
    }

    if let Ok(resumen) = std::env::var("GITHUB_STEP_SUMMARY") {
        let bien = filas.iter().filter(|f| f.starts_with("| ✅")).count();
        let md = format!(
            "## Ajustes: ida y vuelta en Windows {build}\n\n{bien} bien · {} saltados · {} con fallo\n\n| | Ajuste | Resultado |\n|---|---|---|\n{}\n",
            filas.iter().filter(|f| f.starts_with("| ⏭️")).count(),
            fallos.len(),
            filas.join("\n")
        );
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(resumen)
            .and_then(|mut f| std::io::Write::write_all(&mut f, md.as_bytes()));
    }
    assert!(fallos.is_empty(), "{} ajustes no hacen bien la ida y vuelta:\n{}", fallos.len(), fallos.join("\n"));
}

/// Prueba local y optativa de los dos ajustes que reinician la interfaz de red.
/// Solo se activa de forma explícita y exige elevación; nunca ejecuta el catálogo completo.
#[test]
#[ignore = "reinicia adaptadores físicos: solo con autorización explícita en un equipo local"]
fn ajustes_red_local_ida_y_vuelta() {
    if std::env::var("OPTIMAIZER_PRUEBA_RED_LOCAL").as_deref() != Ok("acepto-corte") {
        eprintln!("Prueba local de red desactivada; no se cambia ningún adaptador.");
        return;
    }
    assert!(crate::win::is_admin(), "La prueba de red necesita una sesión elevada.");

    let ids = ["nic_power_off", "nic_irq_mod_off"];
    let catalogo = catalog();
    for id in ids {
        let tweak = catalogo
            .tweaks
            .iter()
            .find(|t| t.id == id)
            .unwrap_or_else(|| panic!("Falta el ajuste {id} en el catálogo"));
        assert_eq!(ida_y_vuelta(tweak, false), Veredicto::Bien, "Falló {id}");
    }
}

/// La prueba distingue un ajuste que revierte bien de uno que no (sobre una clave de prueba en HKCU).
#[test]
fn detecta_un_revertir_defectuoso() {
    const BASE: &str = r"Software\OptimaizerSelfTestIdaVuelta";
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hkcu.delete_subkey_all(BASE);
    let (k, _) = hkcu.create_subkey(BASE).unwrap();
    k.set_value("V", &0u32).unwrap();
    let ruta = r"HKCU:\Software\OptimaizerSelfTestIdaVuelta";
    let ajuste = |id: &str, revert: &str| -> Tweak {
        serde_json::from_value(serde_json::json!({
            "id": id, "category": "juegos", "name": "test", "description": "", "level": 0, "risk": "bajo",
            "actions": [
                {"t":"ps",
                 "apply": format!("Set-ItemProperty '{ruta}' V 1 -Type DWord"),
                 "revert": revert,
                 "check": format!("(Get-ItemProperty '{ruta}').V -eq 1"),
                 "read": format!("(Get-ItemProperty '{ruta}').V")},
                {"t":"reg","path":r"HKCU\Software\OptimaizerSelfTestIdaVuelta","name":"W","kind":"dword","value":5}
            ]
        }))
        .unwrap()
    };

    let bueno = ajuste("selftest_idavuelta_ok", &format!("Set-ItemProperty '{ruta}' V {{prev}} -Type DWord"));
    assert_eq!(ida_y_vuelta(&bueno, false), Veredicto::Bien);

    // Mismo ajuste, pero con un revertir que no restaura nada.
    let roto = ajuste("selftest_idavuelta_roto", "");
    assert!(matches!(ida_y_vuelta(&roto, false), Veredicto::Fallo(_)));
    k.set_value("V", &0u32).unwrap();

    // Y el modo de romper a propósito que usa el flujo de GitHub también se detecta.
    assert!(matches!(ida_y_vuelta(&bueno, true), Veredicto::Fallo(_)));

    // Una restauracion defectuosa conserva su original para poder reintentar.
    assert!(load_backup().contains_key("selftest_idavuelta_roto"));
    let _guard = BACKUP_LOCK.lock().unwrap();
    let mut backup = load_backup_checked().unwrap();
    backup.retain(|k, _| !k.starts_with("selftest_idavuelta"));
    save_backup(&backup).unwrap();
    hkcu.delete_subkey_all(BASE).unwrap();
}
