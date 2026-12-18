//! Recovery snapshots for explicit profile operations. Values remain local.
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileOperation {
    pub id: String,
    pub name: String,
    pub at: u64,
    steps: Vec<OperationStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OperationStep {
    id: String,
    #[serde(default)]
    definition: Value,
    before: Vec<Prev>,
    backup: Option<BackupEntry>,
    after: Option<Vec<Prev>>,
    restored: bool,
}

fn file() -> PathBuf { data_dir().join("profile-operations.json") }
fn read() -> Result<Vec<ProfileOperation>, String> {
    crate::store::read_json(&file()).map(Option::unwrap_or_default)
}
fn save(operations: &[ProfileOperation]) -> Result<(), String> {
    crate::store::write_json(&file(), operations)
}

pub fn begin(name: String) -> Result<String, String> {
    let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut operations = read()?;
    // Se conservan las operaciones que aún se pueden deshacer; las vacías (perfil cancelado o sin ajustes) se descartan.
    operations.retain(|op| op.steps.iter().any(|step| !step.restored));
    let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?.as_nanos().to_string();
    operations.push(ProfileOperation { id: id.clone(), name: name.chars().take(120).collect(), at: now(), steps: vec![] });
    save(&operations)?;
    Ok(id)
}

pub fn list() -> Result<Value, String> {
    let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    Ok(Value::Array(read()?.iter().rev().filter(|op| !op.steps.is_empty()).map(|op| {
        serde_json::json!({"id": op.id, "name": op.name, "at": op.at, "steps": op.steps.iter().map(|step| {
            serde_json::json!({"id": step.id, "restored": step.restored, "interrupted": step.after.is_none()})
        }).collect::<Vec<_>>()})
    }).collect()))
}

pub fn apply(operation: &str, id: &str, confirmed: bool) -> ApplyResult {
    let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let run = || -> Result<ApplyResult, String> {
        let t = find(id)?;
        let mut operations = read()?;
        let op = operations.iter_mut().find(|op| op.id == operation).ok_or("Unknown operation")?;
        if op.steps.iter().any(|step| step.id == id) { return Err("Duplicate operation step".into()); }
        let before = t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>()?;
        let backup = load_backup_checked()?.get(id).cloned();
        op.steps.push(OperationStep { id: id.into(), definition: serde_json::to_value(&t.actions).map_err(|e| e.to_string())?, before, backup, after: None, restored: false });
        save(&operations)?; // Persist before changing Windows.
        let result = apply_tweak_locked(&t, confirmed);
        let op = operations.iter_mut().find(|op| op.id == operation).ok_or("Unknown operation")?;
        if result.message == "EXTERNAL_CHANGE" {
            // No se cambió nada: el paso sale de la operación para que «Aplicar igualmente» pueda volver a intentarlo.
            op.steps.pop();
            save(&operations)?;
            return Ok(result);
        }
        // Una lectura que falla justo ahora no convierte en error un cambio que sí se aplicó: el paso queda
        // para revisión individual en Respaldo (sin «después» verificado no se deshace a ciegas).
        let snap = || t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>();
        if let Ok(after) = snap().or_else(|_| snap()) {
            if let Some(step) = op.steps.last_mut() {
                step.after = Some(after);
            }
        }
        save(&operations)?;
        Ok(result)
    };
    let result = run().unwrap_or_else(|e| failed(id, e));
    record_operation(id, "apply", &result);
    result
}

pub fn undo(operation: &str) -> Result<Vec<ApplyResult>, String> {
    let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut operations = read()?;
    let index = operations.iter().position(|op| op.id == operation).ok_or("Unknown operation")?;
    let mut results = vec![];
    for step_index in (0..operations[index].steps.len()).rev() {
        let step = operations[index].steps[step_index].clone();
        if step.restored { continue; }
        let mut run = || -> Result<ApplyResult, String> {
            let t = find(&step.id)?;
            if serde_json::to_value(&t.actions).map_err(|e| e.to_string())? != step.definition {
                return Err(tr!("El catálogo cambió. Revisa este ajuste individualmente.", "The catalog changed. Review this tweak individually.").into());
            }
            if uses_active_plan(&t) && crate::game::is_active() { return Err(tr!("Desactiva Modo Partida antes de restaurar ajustes de energía.", "Turn off Match Mode before restoring power settings.").into()); }
            let after = step.after.as_ref().ok_or(tr!("Paso interrumpido. Revisa y restaura este ajuste desde Respaldo.", "Interrupted step. Review and restore this tweak from Backup."))?;
            let current = t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>()?;
            if current != *after && current != step.before { return Err("EXTERNAL_CHANGE".into()); }
            if t.actions.len() != step.before.len() { return Err(tr!("El catálogo cambió. Revisa este ajuste individualmente.", "The catalog changed. Review this tweak individually.").into()); }
            for (action_index, (action, previous)) in t.actions.iter().zip(&step.before).enumerate().rev() {
                restore_verified(action, Some(previous))?;
                let restored = snapshot(action)?;
                operations[index].steps[step_index].after.as_mut().unwrap()[action_index] = restored;
                save(&operations)?;
            }
            let mut backup = load_backup_checked()?;
            if let Some(original) = &step.backup { backup.insert(step.id.clone(), original.clone()); }
            else { backup.remove(&step.id); }
            save_backup(&backup)?;
            if !t.live.is_empty() { crate::live::refresh(&t.live); }
            Ok(ApplyResult { id: step.id.clone(), ok: true, message: tr!("Restaurado", "Restored").into(), reboot: t.reboot, restart_explorer: t.restart_explorer, unchanged: false })
        };
        let result = run().unwrap_or_else(|e| failed(&step.id, e));
        if result.ok {
            operations[index].steps[step_index].restored = true;
            save(&operations)?;
        }
        record_operation(&step.id, "revert", &result);
        results.push(result);
    }
    Ok(results)
}

/// Integration probe restricted to disposable CI Windows.
#[cfg(test)]
pub fn verify_recovery() -> Result<String, String> {
    if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || std::env::var("OPTIMAIZER_PRUEBA_AJUSTES").as_deref() != Ok("maquina-desechable") {
        return Err("Disposable Windows required".into());
    }
    let t = find("show_ext")?;
    let original = t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>()?;
    let backup = load_backup_checked()?;
    let probe = || -> Result<(), String> {
        let op = begin("Recovery integration probe".into())?;
        let result = apply(&op, &t.id, true);
        if !result.ok { return Err(result.message); }
        // Simulate another program changing a value after this operation.
        if let Action::Reg { path, name, .. } = &t.actions[0] {
            reg_set(path, name, "dword", &serde_json::json!(999))?;
            let external = snapshot(&t.actions[0])?;
            let conflict = undo(&op)?;
            if conflict.len() != 1 || conflict[0].ok || conflict[0].message != "EXTERNAL_CHANGE" {
                return Err("External change was not protected".into());
            }
            if snapshot(&t.actions[0])? != external { return Err("Undo overwrote an external change".into()); }
            apply_action(&t.actions[0])?;
        }
        let first = undo(&op)?;
        if first.len() != 1 || !first[0].ok { return Err("Profile undo failed".into()); }
        if t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>()? != original {
            return Err("Profile undo did not restore the exact previous values".into());
        }
        if !undo(&op)?.is_empty() { return Err("Second undo must perform no changes".into()); }
        // A journal written before an interrupted apply must remain reviewable.
        let interrupted = begin("Interrupted integration probe".into())?;
        {
            let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let mut operations = read()?;
            operations.iter_mut().find(|entry| entry.id == interrupted).unwrap().steps.push(OperationStep {
                id: t.id.clone(), definition: serde_json::to_value(&t.actions).map_err(|e| e.to_string())?, before: original.clone(), backup: backup.get(&t.id).cloned(), after: None, restored: false,
            });
            save(&operations)?;
        }
        let incomplete = undo(&interrupted)?;
        if incomplete.len() != 1 || incomplete[0].ok { return Err("Interrupted step was not protected".into()); }
        if t.actions.iter().map(snapshot).collect::<Result<Vec<_>, _>>()? != original {
            return Err("Interrupted recovery changed Windows without a verified snapshot".into());
        }
        Ok(())
    };
    let result = probe();
    // Restore the pre-test state even when an assertion failed.
    let _guard = BACKUP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for (action, previous) in t.actions.iter().zip(&original).rev() { restore_verified(action, Some(previous))?; }
    save_backup(&backup)?;
    result.map(|_| "Profile snapshots restore exact values and repeated undo is empty".into())
}
