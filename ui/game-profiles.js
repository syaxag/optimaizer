"use strict";
const GAME_PROFILES_KEY = "optimaizer.gameProfiles.v1";
function savedGameProfiles() {
  try {
    const rows = JSON.parse(localStorage.getItem(GAME_PROFILES_KEY) || "[]");
    return Array.isArray(rows) ? rows.filter((r) => r && ["id", "key", "name", "path", "exe"].every((key) => typeof r[key] === "string") && Array.isArray(r.tweaks) && r.tweaks.every((id) => typeof id === "string")) : [];
  } catch { return []; }
}
function renderSavedGameProfiles(host, game) {
  host.querySelector(".saved-game-profiles")?.remove();
  const box = document.createElement("div");
  box.className = "saved-game-profiles";
  const rows = savedGameProfiles().filter((r) => r.key === gamePathKey(game));
  box.innerHTML = `<h3>${T("Perfiles guardados de este juego")}</h3><p class="muted small">${T("Las preferencias de GPU y prioridad son permanentes. Los ajustes de Windows afectan a otras aplicaciones. Modo Partida conserva su propia recuperación temporal.")}</p><label>${T("Nombre del perfil")} <input class="input" data-profile-name maxlength="80" value="${esc(game.name)}" /></label><div class="row gap wrap"><label class="check"><input type="checkbox" data-profile-gpu ${game.gpu ? "checked" : ""} />${T("GPU dedicada")}</label><label class="check"><input type="checkbox" data-profile-priority ${game.priority ? "checked" : ""} />${T("Prioridad alta permanente")}</label></div><details><summary>${T("Ajustes globales de Windows")}</summary>${state.catalog.tweaks.map((t) => `<label class="check"><input type="checkbox" data-profile-tweak value="${esc(t.id)}" />${esc(t.name)}</label>`).join("")}</details><button class="btn sm" data-profile-save>${T("Guardar como perfil")}</button><div class="stack">${rows.map((r) => `<div class="card"><b>${esc(r.name)}</b><p class="muted small">${esc(r.path)} · ${r.tweaks.length} ${T("Ajustes globales de Windows")}</p><div class="row gap wrap"><button class="btn sm" data-profile-apply="${esc(r.id)}">${T("Revisar y aplicar")}</button><button class="btn sm" data-profile-edit="${esc(r.id)}">${T("Editar")}</button><button class="btn link sm" data-profile-delete="${esc(r.id)}">${T("Eliminar perfil")}</button></div></div>`).join("")}</div>`;
  host.append(box);
  let editing = null;
  box.querySelectorAll("[data-profile-edit]").forEach((editButton) => {
    const duplicate = document.createElement("button");
    duplicate.className = "btn sm";
    duplicate.textContent = T("Duplicar");
    editButton.after(duplicate);
    duplicate.addEventListener("click", () => {
      const profile = rows.find((row) => row.id === editButton.dataset.profileEdit);
      const all = savedGameProfiles();
      all.push({ ...profile, tweaks: [...profile.tweaks], id: String(Date.now()), name: T("{name} (copia)", { name: profile.name }) });
      try { localStorage.setItem(GAME_PROFILES_KEY, JSON.stringify(all)); renderSavedGameProfiles(host, game); }
      catch (e) { toast(String(e), true); }
    });
  });
  box.querySelector("[data-profile-save]").addEventListener("click", () => {
    const name = box.querySelector("[data-profile-name]").value.trim();
    if (!name) return;
    const profile = { id: editing || String(Date.now()), key: gamePathKey(game), name, path: game.path, exe: game.exe,
      gpu: box.querySelector("[data-profile-gpu]").checked, priority: box.querySelector("[data-profile-priority]").checked,
      tweaks: [...box.querySelectorAll("[data-profile-tweak]:checked")].map((input) => input.value) };
    try {
      const all = savedGameProfiles().filter((r) => r.id !== profile.id);
      all.push(profile);
      localStorage.setItem(GAME_PROFILES_KEY, JSON.stringify(all));
      renderSavedGameProfiles(host, game);
    } catch (e) { toast(String(e), true); }
  });
  box.querySelectorAll("[data-profile-edit]").forEach((button) => button.addEventListener("click", () => {
    const profile = rows.find((r) => r.id === button.dataset.profileEdit);
    editing = profile.id;
    box.querySelector("[data-profile-name]").value = profile.name;
    box.querySelector("[data-profile-gpu]").checked = !!profile.gpu;
    box.querySelector("[data-profile-priority]").checked = !!profile.priority;
    box.querySelectorAll("[data-profile-tweak]").forEach((input) => { input.checked = profile.tweaks.includes(input.value); });
    box.querySelector("[data-profile-name]").focus();
  }));
  box.querySelectorAll("[data-profile-delete]").forEach((button) => button.addEventListener("click", async () => {
    if (!(await ask(T("Eliminar perfil"), T("Se elimina la plantilla guardada. Para restaurar Windows usa Respaldo."), T("Eliminar")))) return;
    try { localStorage.setItem(GAME_PROFILES_KEY, JSON.stringify(savedGameProfiles().filter((r) => r.id !== button.dataset.profileDelete))); renderSavedGameProfiles(host, game); }
    catch (e) { toast(String(e), true); }
  }));
  box.querySelectorAll("[data-profile-apply]").forEach((button) => button.addEventListener("click", async () => {
    if (state.busy || state.gameActive) return toast(T("Termina la operación activa y desactiva Modo Partida antes de aplicar un perfil."), true);
    let processes;
    try { processes = await invoke("list_game_processes"); }
    catch (e) { toast(String(e), true); return; }
    const running = processes.filter((process) => process.ProcessName && (process.ProcessName + ".exe").toLowerCase() === game.exe.toLowerCase());
    const profile = rows.find((r) => r.id === button.dataset.profileApply);
    if (profile.path.toLowerCase() !== game.path.toLowerCase()) return toast(T("La ruta del juego cambió. Edita y guarda el perfil antes de aplicarlo."), true);
    await refreshStatus();
    const tweaks = profile.tweaks.map((id) => state.catalog.tweaks.find((t) => t.id === id));
    const invalid = tweaks.filter((t) => !t || tweakSupported(t) || fit(t).v === "bad");
    if (invalid.length) return toast(T("El perfil contiene ajustes incompatibles. Edita la selección antes de aplicar."), true);
    const description = [T("Preferencias permanentes del juego"), T("GPU: {gpu} · Prioridad: {priority}", { gpu: profile.gpu ? T("dedicada") : T("predeterminada"), priority: profile.priority ? T("alta") : T("normal") }), T("Ajustes globales de Windows"), ...tweaks.map((t) => t.name + (t.warning ? "\n" + t.warning : "") + (t.reboot ? "\n" + T("Requiere reinicio") : ""))].join("\n");
    if (!(await ask(profile.name, description + (running.length ? "\n" + T("El juego está abierto. Reinícialo después para usar las preferencias nuevas.") : ""), T("Aplicar"), true))) return;
    if (state.busy || state.gameActive) return toast(T("Termina la operación activa y desactiva Modo Partida antes de aplicar un perfil."), true);
    state.busy = true;
    const task = taskBegin(profile.name, tweaks.length + 2);
    try {
      const operation = await invoke("profile_operation_begin", { name: profile.name });
      const actions = [
        { name: T("GPU dedicada"), run: () => invoke("set_gpu_preference", { path: game.path, high: !!profile.gpu }) },
        { name: T("Prioridad alta permanente"), run: () => invoke("set_persistent_priority", { exe: game.exe, enabled: !!profile.priority }) },
        // Sin «confirmed»: si un valor cambió fuera de Optimaizer, se pregunta antes de sobrescribirlo.
        ...tweaks.map((t) => ({ name: t.name, run: () => invoke("apply_tweak", { id: t.id, operation }) })),
      ];
      let failures = 0, reboot = false, explorer = false;
      for (const action of actions) {
        const step = taskStepStart(task, action.name);
        try {
          const result = await action.run();
          if (result?.ok === false) throw Error(result.message);
          reboot ||= !!result?.reboot; explorer ||= !!result?.restart_explorer;
          taskStepFinish(task, step, "done", !!result?.reboot);
        } catch (e) { failures++; taskStepFinish(task, step, "error"); toast(String(e), true); }
      }
      taskFinish(task, failures ? "partial" : "done", reboot);
      if (explorer) await invoke("restart_explorer");
    } catch (e) { taskFinish(task, "error"); toast(String(e), true); }
    finally { state.busy = false; installedGamesPromise = null; await loadInstalledGames(); }
  }));
}
