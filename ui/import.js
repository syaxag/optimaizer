"use strict";
$("#import-cfg")?.addEventListener("click", () => $("#import-file")?.click());
$("#import-file")?.addEventListener("change", async (e) => {
  const file = e.target.files?.[0];
  e.target.value = "";
  if (!file || state.busy) return;
  let data;
  try { data = JSON.parse(await file.text()); } catch { return toast(T("El archivo no es un JSON válido de Optimaizer."), true); }
  if (data?.app !== "Optimaizer" || !Array.isArray(data.tweaks) || data.tweaks.length > 150 || !data.tweaks.every((x) => typeof x === "string")) return toast(T("El archivo no es un JSON válido de Optimaizer."), true);
  const raw = [...new Set(data.tweaks)];
  const valid = raw.map((id) => state.catalog?.tweaks.find((t) => t.id === id)).filter(Boolean);
  if (!valid.length) return toast(T("Ese archivo no contiene ajustes reconocibles."), true);
  let safe = valid.filter((t) => !tweakSupported(t) && fit(t).v !== "bad" && state.status[t.id]?.state !== "on");
  const skipped = valid.filter((t) => tweakSupported(t) || fit(t).v === "bad");
  if (!safe.length) return toast(skipped.length ? T("Todos los ajustes del archivo ya están activos o no convienen en este PC.") : T("Todos esos ajustes ya están activos en tu PC."));
  const risks = safe.filter((t) => t.confirm);
  safe = safe.filter((t) => !t.confirm);
  for (const t of risks) if (await ask(t.name, t.warning, T("Aplicar igualmente"), true)) safe.push(t);
  if (!safe.length) return;
  const msg = safe.map((t) => `• ${t.name}`).join("\n") + (skipped.length ? "\n\n" + T("Se omiten {n} ajustes incompatibles con este PC.", { n: skipped.length }) : "");
  if (!(await ask(T("Importar {n} ajustes", { n: safe.length }), msg, T("Aplicar {n}", { n: safe.length }), safe.some((t) => t.confirm)))) return;
  state.busy = true;
  const taskId = taskBegin(T("Importar {n} ajustes", { n: safe.length }), safe.length + 1);
  let taskCompleted = false;
  let okN = 0, explorer = false, reboot = false;
  const failures = [];
  const omitted = raw.filter((id) => !safe.some((t) => t.id === id));
  try {
    for (const t of safe) {
      const step = taskStepStart(taskId, t.name);
      const r = await invoke("apply_tweak", { id: t.id }).catch(() => ({ ok: false }));
      taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot));
      if (r.ok) { okN++; explorer ||= !!r.restart_explorer; reboot ||= !!r.reboot; }
      else failures.push([t.name, r.message || T("No se pudo completar la operacion")]);
    }
    if (explorer) {
      const step = taskStepStart(taskId, T("Reiniciar el Explorador de Windows"));
      await invoke("restart_explorer").then(() => taskStepFinish(taskId, step, "done")).catch(() => taskStepFinish(taskId, step, "warning"));
    }
    await refreshStatus();
    taskFinish(taskId, failures.length ? (okN ? "partial" : "error") : "done", reboot);
    taskCompleted = true;
  } finally {
    if (!taskCompleted) taskFinish(taskId, "error", reboot);
    state.busy = false;
  }
  loadApplied();
  renderScore();
  showResult(T("Importar ajustes"), { level: failures.length ? "warn" : "ok", summary: T("{n} ajustes importados y aplicados.", { n: okN }), rows: [...failures, ...omitted.map((id) => [id, T("Omitido")])], note: reboot ? T("requiere reinicio") : "" });
});
