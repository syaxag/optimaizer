"use strict";
// Si se abre fuera de Tauri (vista previa en navegador) usamos datos de ejemplo.
const TAURI = window.__TAURI__;
const rawInvoke = TAURI ? TAURI.core.invoke : mockInvoke;
async function invoke(cmd, args) {
  const result = await rawInvoke(cmd, args);
  if (cmd === "apply_tweak" && result?.message === "EXTERNAL_CHANGE") {
    if (await ask(T("Cambio externo detectado"), T("El valor cambió fuera de Optimaizer. Aplicar de nuevo sobrescribirá ese cambio. El original guardado se conserva para revertir."), T("Aplicar igualmente"), true))
      return rawInvoke(cmd, { ...args, confirmed: true });
    return { ...result, unchanged: true, message: T("No se cambió nada") };
  }
  return result;
}

translateTree(document.body); // textos fijos de index.html en el idioma elegido
const $ = (s, el = document) => el.querySelector(s);
const $$ = (s, el = document) => [...el.querySelectorAll(s)];
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const icon = (id) => `<svg class="i"><use href="#i-${id}" /></svg>`;
const loading = (msg) => `<div class="card loading-card"><span class="loader"></span>${msg}</div>`;
/** Marca los hijos de un contenedor para que entren escalonados. */
// «Reducir animaciones»: el interruptor de Acerca de o, si no lo has tocado, el ajuste de Windows.
// Excepción: si las animaciones de Windows las apagó Optimaizer («Efectos visuales en modo rendimiento»), la app
// sigue animada: ese ajuste busca rendimiento en Windows, no quitar el movimiento de Optimaizer (dejaba el logo quieto).
const MOTION_KEY = "optimaizer.motion", FX_OWN_KEY = "optimaizer.fxOwn", COMPACT_KEY = "optimaizer.compact";
function compactPref() {
  try { return localStorage.getItem(COMPACT_KEY) === "1"; } catch { return false; }
}
document.documentElement.classList.toggle("compact", compactPref());
function motionPref() {
  try {
    const v = localStorage.getItem(MOTION_KEY);
    if (v) return v === "reduce";
    // La app lo sabe desde antes de pintar (main.rs la avisa); la copia guardada sirve en la vista previa.
    const fxOwn = typeof window.__OPTIMAIZER_FX__ === "boolean" ? window.__OPTIMAIZER_FX__ : localStorage.getItem(FX_OWN_KEY) === "1";
    return matchMedia("(prefers-reduced-motion: reduce)").matches && !fxOwn;
  } catch { return false; }
}
document.documentElement.classList.toggle("reduce", motionPref());
function motionOK() {
  const c = document.documentElement.classList;
  return !c.contains("reduce") && !c.contains("gaming"); // en Modo Partida tampoco se anima nada
}
/** Recuerda si el ajuste de efectos visuales de Optimaizer está puesto, para decidir el movimiento desde el arranque. */
function syncMotion(status) {
  const on = status?.visual_fx?.state === "on";
  window.__OPTIMAIZER_FX__ = on; // al aplicar o revertir el ajuste cambia en el momento
  try { localStorage.setItem(FX_OWN_KEY, on ? "1" : "0"); } catch {}
  document.documentElement.classList.toggle("reduce", motionPref());
  if ($("#reduce-motion")) $("#reduce-motion").checked = motionPref();
}
/** Barra de progreso: se escala en vez de cambiar de anchura. */
function setBar(el, pct) {
  if (el) el.style.transform = `scaleX(${Math.max(0, Math.min(100, pct)) / 100})`;
}
function stagger(el) {
  // Una sola vez por lista: al volver a la pestaña o refrescar los datos ya no se repite (se veía como varias animaciones seguidas).
  if (!el || el.dataset.staggered) return;
  el.dataset.staggered = "1";
  if (!motionOK()) return;
  // La clase va en cada elemento de ahora: si la lista se repinta enseguida, los nuevos ya no la llevan.
  const kids = [...el.children];
  kids.forEach((c, i) => { c.style.setProperty("--i", Math.min(i, 14)); c.classList.add("rise"); });
  setTimeout(() => kids.forEach((c) => c.classList.remove("rise")), 1200);
}
const CAT_ICON = { juegos: "pad", energia: "bolt", rendimiento: "gauge", privacidad: "eye", servicios: "cog", red: "wifi", seguridad: "shield", estabilidad: "check", interfaz: "palette" };
const TOOL_ICON = { trim: "disk", component_cleanup: "layers", sfc: "check", dism: "wrench", net_reset: "wifi", store_reset: "bag", restore_ui: "undo",
  latency: "pulse", disk_health: "ssd", battery_report: "battery", winget_upgrade: "download",
  crash_analyzer: "warn", net_route_check: "wifi", audio_check: "pulse", game_runtimes: "box", anticheat_doctor: "shield", gpu_stack_reset: "gpu" };
const TOOL_GROUPS = [["diag", T("Comprobar"), T("No cambian nada: solo miden y te dicen qué hacer.")], ["apps", T("Programas"), T("Mantén al día tus apps y la Tienda.")], ["mant", T("Mantenimiento"), T("Tareas periódicas para que el equipo no se degrade.")], ["rep", T("Reparar"), T("Solo cuando algo falla.")]];
/** Colaboración: rellena web / discord para que aparezcan los botones en la sección Rycerz eSports. */
const PARTNER = {
  name: "Rycerz eSports",
  instagram: "https://www.instagram.com/rycerz_esports/",
  discord: "https://discord.gg/NHBNk6B5Q",
};
/** Apoyo voluntario: rellena los enlaces y aparece la tarjeta «Apoya Optimaizer» en Acerca de. */
const SUPPORT = {
  paypal: "",   // p. ej. https://www.paypal.com/paypalme/usuario
  coffee: "https://buymeacoffee.com/syax_ag",
};
function renderSupport() {
  const links = [];
  if (SUPPORT.coffee) links.push(`<button class="btn primary" data-url="${esc(SUPPORT.coffee)}">${icon("coffee")} Buy Me a Coffee</button>`);
  if (SUPPORT.paypal) links.push(`<button class="btn" data-url="${esc(SUPPORT.paypal)}">${icon("heart")} PayPal</button>`);
  $("#support-links").innerHTML = links.join("");
  $("#support-card").hidden = !links.length;
}
renderSupport();
/** Botones de filtro por estado: [valor, texto, cuántos]. Los vacíos se ocultan (menos «Todos» y el elegido). */
const filters = { tw: "all", st: "all", bl: "all" };
function filterBar(box, key, opts, redraw) {
  box.innerHTML = opts.filter(([v, , n]) => n || v === "all" || v === filters[key]).map(([v, label, n]) =>
    `<button class="fchip ${v === filters[key] ? "active" : ""}" role="radio" aria-checked="${v === filters[key]}" data-f="${v}">${label} <span class="cnt">${n}</span></button>`).join("");
  box.querySelectorAll("[data-f]").forEach((b) => b.addEventListener("click", () => { filters[key] = b.dataset.f; redraw(); }));
}
const warnIcon = icon("warn");
const fmtBytes = (b) => {
  if (!b) return "0 MB";
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (b >= 1024 && i < u.length - 1) { b /= 1024; i++; }
  return `${b.toFixed(i >= 3 ? 1 : 0)} ${u[i]}`;
};

const state = {
  sys: null, catalog: null, status: {}, scan: [], selectedProfile: 0, selectedPid: null, busy: false,
  tab: "juegos", gameActive: false, diagIssues: 0,
};

const TASKS_KEY = "optimaizer.taskCenter.v1";
const taskStore = { items: [] };
try {
  const saved = JSON.parse(localStorage.getItem(TASKS_KEY) || "[]");
  if (Array.isArray(saved)) taskStore.items = saved.filter((x) => x && typeof x.title === "string" && Array.isArray(x.steps)).slice(0, 20);
} catch {}
let recoveredTask = false;
for (const task of taskStore.items) if (task.status === "running") {
  task.status = "interrupted";
  for (const step of task.steps) if (step.status === "running") step.status = "interrupted";
  recoveredTask = true;
}
function persistTasks() {
  try { localStorage.setItem(TASKS_KEY, JSON.stringify(taskStore.items.slice(0, 20))); } catch {}
  renderTaskCenter();
}
function taskBegin(title, total) {
  const task = { id: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`, title, status: "running", startedAt: Date.now(), updatedAt: Date.now(), total: Math.max(1, total), rebootPending: false, steps: [] };
  taskStore.items.unshift(task);
  taskStore.items = taskStore.items.slice(0, 20);
  persistTasks();
  return task.id;
}
function taskStepStart(id, label) {
  const task = taskStore.items.find((x) => x.id === id);
  if (!task) return -1;
  task.steps.push({ label, status: "running", at: Date.now() });
  task.total = Math.max(task.total, task.steps.length);
  task.updatedAt = Date.now();
  persistTasks();
  return task.steps.length - 1;
}
function taskStepFinish(id, index, status = "done", reboot = false, error = "") {
  const task = taskStore.items.find((x) => x.id === id), step = task?.steps[index];
  if (!step) return;
  step.status = status;
  if (status === "error") {
    const message = String(error);
    step.code = /EXTERNAL_CHANGE/.test(message) ? "EXTERNAL_CHANGE"
      : /access.*denied|acceso.*denegado|permission|0x80070005/i.test(message) ? "ACCESS_DENIED"
      : /backup|respaldo|copia de seguridad/i.test(message) ? "BACKUP_ERROR" : "UNKNOWN";
  }
  step.finishedAt = Date.now();
  task.rebootPending ||= reboot;
  task.updatedAt = Date.now();
  persistTasks();
}
function taskFinish(id, status = "done", reboot = false) {
  const task = taskStore.items.find((x) => x.id === id);
  if (!task) return;
  for (const step of task.steps) if (step.status === "running") { step.status = "error"; step.finishedAt = Date.now(); }
  task.status = status === "done" && task.steps.some((step) => step.status === "warning") ? "partial" : status;
  task.finishedAt = Date.now();
  task.updatedAt = Date.now();
  task.rebootPending ||= reboot;
  task.total = Math.max(1, task.steps.length);
  persistTasks();
}
function taskStatusLabel(status) {
  return T(({ running: "En curso", done: "Completada", partial: "Parcial", error: "Falló", interrupted: "Interrumpida" })[status] || "Completada");
}
function renderTaskCenter() {
  const box = $("#task-list"), summary = $("#task-summary"), badge = $("#task-badge");
  const needsAttention = taskStore.items.filter((x) => x.status === "running" || x.status === "interrupted" || x.status === "partial" || x.status === "error" || x.rebootPending).length;
  if (badge) { badge.textContent = needsAttention > 99 ? "99+" : String(needsAttention); badge.hidden = !needsAttention; }
  if (summary) {
    const running = taskStore.items.filter((x) => x.status === "running").length;
    const reboot = taskStore.items.filter((x) => x.rebootPending).length;
    const issues = taskStore.items.filter((x) => ["partial", "error", "interrupted"].includes(x.status)).length;
    summary.innerHTML = `<div class="task-metric"><b>${running}</b><span>${T("En curso")}</span></div><div class="task-metric"><b>${reboot}</b><span>${T("Reinicio pendiente")}</span></div><div class="task-metric"><b>${issues}</b><span>${T("Con avisos")}</span></div>`;
  }
  if (!box) return;
  if (!taskStore.items.length) { box.innerHTML = `<div class="card muted">${T("Las operaciones que ejecutes aparecerán aquí con sus pasos y resultados.")}</div>`; return; }
  box.innerHTML = taskStore.items.map((task) => {
    const finished = task.steps.filter((s) => ["done", "warning", "error", "skipped"].includes(s.status)).length;
    const current = task.steps.some((s) => s.status === "running") ? .45 : 0;
    const progress = task.status === "running" ? Math.min(99, Math.round((finished + current) / Math.max(1, task.total) * 100))
      : task.status === "interrupted" ? Math.round(finished / Math.max(1, task.total) * 100) : 100;
    const steps = task.steps.map((step) => `<li class="task-step ${esc(step.status)}"><span>${esc(step.label)}</span><b>${taskStepLabel(step.status)}</b></li>`).join("");
    const date = new Date(task.startedAt).toLocaleString(LOCALE);
    return `<article class="task-card ${esc(task.status)}"><header class="task-card-head"><div><b>${esc(task.title)}</b><span>${esc(date)}</span></div><span class="task-status">${taskStatusLabel(task.status)}</span></header>
      <div class="task-progress" role="progressbar" aria-valuenow="${progress}" aria-valuemin="0" aria-valuemax="100"><span style="width:${progress}%"></span></div>
      <div class="task-progress-label">${T("{done} de {total} pasos", { done: finished, total: task.total })}${task.status === "running" ? ` · ${T("En curso")}` : ""}</div>
      ${steps ? `<ol class="task-steps">${steps}</ol>` : ""}
      ${["error", "partial", "interrupted"].includes(task.status) ? `<button class="btn sm" data-task-diagnostic="${esc(task.id)}">${T("Preparar diagnóstico")}</button>` : ""}
      ${task.rebootPending ? `<div class="task-reboot"><span>${T("Reinicio pendiente")}</span><button class="btn sm" data-task-reboot="${esc(task.id)}">${T("Ya reinicié")}</button></div>` : ""}
    </article>`;
  }).join("");
  $$("[data-task-diagnostic]", box).forEach((button) => button.addEventListener("click", async () => {
    const task = taskStore.items.find((item) => item.id === button.dataset.taskDiagnostic);
    if (!task) return;
    await go("respaldo");
    // Only allow-listed status codes enter the report. Titles and step labels may contain paths.
    supportDiagnostic = {
      status: ["error", "partial", "interrupted"].includes(task.status) ? task.status : "unknown",
      reboot: !!task.rebootPending,
      steps: task.steps.map((step, index) => ({ index: index + 1, status: ["done", "warning", "error", "interrupted", "skipped"].includes(step.status) ? step.status : "unknown", code: ["EXTERNAL_CHANGE", "ACCESS_DENIED", "BACKUP_ERROR"].includes(step.code) ? step.code : "UNKNOWN" })),
    };
    await prepareSupportReport(supportDiagnostic);
  }));
  $$("[data-task-reboot]", box).forEach((button) => button.addEventListener("click", () => {
    const task = taskStore.items.find((x) => x.id === button.dataset.taskReboot);
    if (task) { task.rebootPending = false; task.updatedAt = Date.now(); persistTasks(); }
  }));
}
function taskStepLabel(status) {
  return T(({ running: "En curso", done: "Hecho", warning: "Con avisos", error: "Falló", interrupted: "Interrumpida", skipped: "Omitido" })[status] || "Hecho");
}
if (recoveredTask) persistTasks();
else renderTaskCenter();
$("#task-clear")?.addEventListener("click", () => {
  const before = taskStore.items.length;
  taskStore.items = taskStore.items.filter((x) => x.status === "running" || x.rebootPending);
  if (taskStore.items.length === before) return toast(T("No hay tareas completadas para limpiar."));
  persistTasks();
});

function toast(msg, err = false) {
  const t = $("#toast");
  t.textContent = msg;
  // Si ya había un aviso a la vista, se reinicia su animación: la barrita de tiempo volvía a medias o ya vacía.
  t.className = "toast hidden";
  void t.offsetWidth;
  t.className = "toast" + (err ? " err" : "");
  clearTimeout(t._h);
  t._h = setTimeout(() => t.classList.add("hidden"), 4500);
}

/** Una sola operación que cambia Windows a la vez. Mientras dura, la app no se actualiza ni cambia de idioma,
 *  y los interruptores no se mueven (state.busy lo comprueban el actualizador, los interruptores y el idioma). */
async function exclusive(fn) {
  if (state.busy) { toast(T("Espera a que termine lo que está en marcha."), true); return; }
  state.busy = true;
  try { return await fn(); } finally { state.busy = false; }
}

/** ¿Es este fondo de diálogo el de arriba del todo? Esc solo cierra ese, no también el que hay debajo. */
const isTopModal = (bg) => [...document.querySelectorAll(".modal-bg")].at(-1) === bg;

/** Mantiene la navegación por teclado dentro de un diálogo y devuelve el foco a quien lo abrió. */
function trapDialogFocus(bg, preferred) {
  const previous = document.activeElement;
  const dialog = bg.querySelector('[role="dialog"]') || bg.firstElementChild;
  if (!dialog) return () => {};
  if (!dialog.hasAttribute("tabindex")) dialog.setAttribute("tabindex", "-1");
  const focusables = () => [...dialog.querySelectorAll('a[href], button:not(:disabled), input:not(:disabled):not([type="hidden"]), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])')].filter((el) => el.getClientRects().length && !el.closest("[hidden]"));
  const initial = preferred || focusables()[0] || dialog;
  requestAnimationFrame(() => { if (bg.isConnected) initial.focus(); });
  const key = (e) => {
    if (e.key !== "Tab") return;
    const items = focusables();
    if (!items.length) { e.preventDefault(); dialog.focus(); return; }
    const first = items[0], last = items.at(-1), active = document.activeElement;
    if (e.shiftKey && (active === first || !dialog.contains(active))) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && (active === last || !dialog.contains(active))) { e.preventDefault(); first.focus(); }
  };
  bg.addEventListener("keydown", key);
  return () => {
    bg.removeEventListener("keydown", key);
    if (previous?.isConnected) previous.focus();
  };
}

/** Ventana emergente con el resultado de una herramienta (verde = bien, ámbar = avisos, rojo = error). */
function showResult(title, r) {
  if (typeof r === "string") r = { level: "ok", summary: r, rows: [], note: "" };
  const lvl = ["ok", "warn", "bad"].includes(r.level) ? r.level : "ok";
  const kicker = { ok: T("Completado"), warn: T("Completado con avisos"), bad: T("Necesita atención") }[lvl];
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card result-box ${lvl}" role="dialog" aria-modal="true" aria-label="${esc(title)}">
    <div class="rh"><div class="ri">${icon(lvl === "ok" ? "ok" : lvl === "warn" ? "warn" : "x")}</div>
      <div><div class="rk">${kicker}</div><h3>${esc(title)}</h3></div></div>
    <div class="rb">
      <div class="summary">${esc(r.summary)}</div>
      ${r.rows?.length ? `<div class="rows">${r.rows.map(([k, v], i) => `<div style="--i:${i}"><b>${esc(k)}</b><span>${esc(v)}</span></div>`).join("")}</div>` : ""}
      ${r.note ? `<div class="note">${icon("info")} ${esc(r.note)}</div>` : ""}
      <div class="acts"><button class="btn primary" data-a="1">${T("Entendido")}</button></div>
    </div></div>`;
  document.body.appendChild(bg);
  const releaseFocus = trapDialogFocus(bg, bg.querySelector("[data-a]"));
  const close = () => { bg.remove(); document.removeEventListener("keydown", esc_); releaseFocus(); };
  const esc_ = (e) => { if (e.key === "Escape" && isTopModal(bg)) close(); };
  document.addEventListener("keydown", esc_);
  bg.addEventListener("click", (e) => { if (e.target === bg || e.target.closest("[data-a]")) close(); });
}

/** Ventana de confirmación con el estilo de la app. Devuelve true/false. */
function ask(title, body, okLabel = T("Continuar"), danger = false, cancelLabel = T("Cancelar")) {
  return new Promise((resolve) => {
    const bg = document.createElement("div");
    bg.className = "modal-bg";
    bg.innerHTML = `<div class="card glow modal" role="dialog" aria-modal="true" aria-label="${esc(title)}" aria-describedby="ask-description"><h3>${esc(title)}</h3><div class="body" id="ask-description">${esc(body)}</div>
      <div class="acts"><button class="btn ghost" data-a="0">${esc(cancelLabel)}</button><button class="btn ${danger ? "danger" : "primary"}" data-a="1">${esc(okLabel)}</button></div></div>`;
    document.body.appendChild(bg);
    // Clic fuera o Esc: se cierra sin elegir nada (null). Antes contaba como el botón de cancelar,
    // y en «Medir primero / Optimizar sin medir» un doble clic aplicaba el perfil sin medir.
    const releaseFocus = trapDialogFocus(bg, bg.querySelector('[data-a="0"]'));
    const done = (v) => { bg.remove(); document.removeEventListener("keydown", key); releaseFocus(); resolve(v); };
    const key = (e) => { if (e.key === "Escape" && isTopModal(bg)) { e.preventDefault(); done(null); } };
    document.addEventListener("keydown", key);
    bg.addEventListener("click", (e) => {
      const a = e.target.closest("[data-a]");
      if (a) done(a.dataset.a === "1");
      else if (e.target === bg) done(null);
    });
  });
}

// ───────────────────────── navegación ─────────────────────────
const LOADERS = {
  mediciones: () => { renderBench(); loadFpsGame(); },
  limpieza: () => state.scan.length ? renderClean() : scan(),
  inicio: loadStartup, juego: loadGame, respaldo: loadApplied, tareas: renderTaskCenter, ajustes: renderTweaks, ram: loadRam,
  apps: loadBloat, herramientas: loadTools, rycerz: loadRycerz, drivers: loadDrivers, bios: loadBios, overclock: loadOverclock,
};
/** Pestañas del menú que juntan varias partes: se ven como sub-pestañas arriba de la vista. */
const SUBNAV = {
  optimizar: [["perfiles", T("Perfiles"), "gauge"], ["ajustes", T("Uno por uno"), "sliders"]],
  limpieza: [["limpieza", T("Basura"), "trash"], ["inicio", T("Inicio de Windows"), "power"], ["apps", T("Apps preinstaladas"), "box"]],
  hardware: [["drivers", T("Drivers"), "chip"], ["bios", T("BIOS"), "board"], ["overclock", T("Overclock"), "bolt"], ["herramientas", T("Herramientas"), "wrench"]],
};
const groupOf = (view) => Object.keys(SUBNAV).find((g) => SUBNAV[g].some(([v]) => v === view)) || view;
function go(view) {
  // ¿Se queda la misma barra de sub-pestañas? Entonces no participa en el fundido; si aparece o desaparece, va con el contenido.
  const cur = $(".view.active")?.id.replace("view-", "");
  const keepSub = !!SUBNAV[groupOf(view)] && !!cur && groupOf(cur) === groupOf(view);
  $("#subnav").classList.toggle("keep", keepSub);
  const swap = () => {
    const grp = groupOf(view), sub = SUBNAV[grp];
    $$(".nav").forEach((x) => x.classList.toggle("active", x.dataset.group === grp));
    $$(".foot-link").forEach((x) => x.classList.toggle("active", x.dataset.go === view));
    $$(".view").forEach((v) => v.classList.toggle("active", v.id === "view-" + view));
    const sn = $("#subnav");
    sn.classList.toggle("hidden", !sub);
    sn.classList.toggle("keep", !!sub && keepSub); // misma barra antes y después: se queda quieta
    sn.innerHTML = sub ? sub.map(([v, name, ic]) => `<button class="tab ${v === view ? "active" : ""}" role="tab" aria-selected="${v === view}" data-go="${v}">${icon(ic)} ${name}</button>`).join("") : "";
    $(".content").scrollTop = 0;
    const tb = $(`.nav[data-group="${grp}"]`) || $(`.foot-link[data-go="${view}"]`);
    const top = tb?.textContent.trim() || tb?.getAttribute("aria-label") || "";
    $("#crumb").textContent = top; // la sub-pestaña ya se ve marcada justo debajo
    document.body.classList.toggle("team", view === "rycerz"); // colores de Rycerz eSports en su sección
    moveGlider();
    LOADERS[view]?.();
  };
  // Transición nativa del motor (fundido suave entre vistas) si está disponible.
  // Durante el recorrido, sin transición: la vista en transición se pinta por encima de todo y tapaba la tarjeta del recorrido.
  // Devuelve una promesa que se cumple cuando la vista nueva ya está puesta (para desplazarse dentro de ella).
  if (document.startViewTransition && motionOK() && !document.querySelector(".tour")) return document.startViewTransition(swap).updateCallbackDone.catch(() => {});
  swap();
  return Promise.resolve();
}
/** Barra luminosa que se desliza hasta el botón activo del menú. */
function moveGlider() {
  const a = $(".nav.active"), g = $("#nav-glider");
  g?.classList.toggle("off", !a); // Rycerz eSports y Acerca de no están en el menú principal
  if (!a || !g) return;
  g.style.transform = `translateY(${a.offsetTop}px)`;
  g.style.height = a.offsetHeight + "px";
}
window.addEventListener("resize", moveGlider);
requestAnimationFrame(moveGlider);
$$(".nav").forEach((b) => b.addEventListener("click", () => go(b.dataset.view)));
document.addEventListener("click", (e) => {
  const u = e.target.closest("[data-url]");
  if (u && /^https:\/\//i.test(u.dataset.url || "")) invoke("open_url", { url: u.dataset.url });
  const g = e.target.closest("[data-go]");
  if (g) go(g.dataset.go);
  const r = e.target.closest("[data-run]");
  if (r) quickTool(r);
  const fx = e.target.closest("[data-fix]");
  if (fx) quickFix(fx);
});

/** Aplica un ajuste concreto en 1 clic directamente desde el diagnóstico del Panel. */
async function quickFix(b) {
  if (state.busy || b.disabled) return;
  const id = b.dataset.fix, label = b.innerHTML;
  const t = state.catalog?.tweaks.find((x) => x.id === id);
  if (t?.confirm && !(await ask(t.name, t.warning, T("Aplicar"), true))) return;
  state.busy = true;
  b.disabled = true;
  b.innerHTML = '<span class="loader"></span>' + T("Aplicando…");
  const taskId = taskBegin(T("Aplicar ajuste: {name}", { name: t?.name || id }), 1);
  const step = taskStepStart(taskId, t?.name || id);
  try {
    const r = await invoke("apply_tweak", { id });
    taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot));
    taskFinish(taskId, r.ok ? "done" : "error", !!(r.ok && r.reboot));
    if (r.ok && r.restart_explorer) await invoke("restart_explorer").catch(() => {});
    await refreshStatus(true);
    toast(r.ok ? (r.reboot ? T("{name} activado — reinicia para completar.", { name: t?.name || id }) : T("{name} aplicado.", { name: t?.name || id })) : r.message, !r.ok);
  } catch (err) {
    taskStepFinish(taskId, step, "error");
    taskFinish(taskId, "error");
    toast(String(err), true);
  } finally {
    state.busy = false;
    b.disabled = false;
    b.innerHTML = label;
  }
}

/** Ejecuta una herramienta rápida desde un botón (p. ej. abrir ajustes de pantalla o medir el ping). */
async function quickTool(b) {
  const id = b.dataset.run, label = b.innerHTML, name = b.textContent.trim() || id;
  b.disabled = true;
  b.innerHTML = '<span class="loader"></span>' + (id === "latency" ? T("Midiendo…") : T("Abriendo…"));
  const taskId = taskBegin(T("Ejecutar herramienta: {name}", { name }), 1);
  const step = taskStepStart(taskId, name);
  try {
    const r = await invoke("run_tool", { id });
    const status = r?.level === "bad" ? "error" : r?.level === "warn" ? "warning" : "done";
    taskStepFinish(taskId, step, status, !!r?.reboot);
    taskFinish(taskId, status === "error" ? "error" : status === "warning" ? "partial" : "done", !!r?.reboot);
    if (id === "latency") { state.latency = r; renderReady(); showResult(T("Test de conexión"), r); }
    else toast(r.summary);
  } catch (e) {
    taskStepFinish(taskId, step, "error");
    taskFinish(taskId, "error");
    toast(String(e), true);
  }
  b.disabled = false;
  b.innerHTML = label;
}

// Brillo que sigue al ratón en tarjetas (solo transform/opacity: no cuesta rendimiento).
document.addEventListener("pointermove", (e) => {
  const c = e.target.closest(".card, .tw, .diag, .profile");
  if (!c) return;
  const r = c.getBoundingClientRect();
  c.style.setProperty("--mx", e.clientX - r.left + "px");
  c.style.setProperty("--my", e.clientY - r.top + "px");
}, { passive: true });

// Si la ventana está minimizada o detrás del juego, se pausan animaciones y lecturas: cero consumo mientras juegas.
// WebView2 no cambia document.hidden cuando la ventana se esconde junto al reloj o se minimiza: nos avisa la app.
// Medido: con las animaciones corriendo a escondidas gastaba ~6 % de un núcleo; en pausa, ~0 %.
const sleep = { tray: false, min: false };
function syncSleep() {
  document.documentElement.classList.toggle("paused", document.hidden || sleep.tray || sleep.min);
}
document.addEventListener("visibilitychange", syncSleep);
window.__TAURI__?.event?.listen("window-minimized", (e) => { sleep.min = !!e.payload; state.hidden = sleep.tray || sleep.min; syncSleep(); });
// Sin foco (el juego delante): se paran las animaciones decorativas que giran sin fin; lo que aparece nuevo sigue viéndose.
window.__TAURI__?.event?.listen("window-focus", (e) => document.documentElement.classList.toggle("idle", !e.payload));

// ───────────────────────── monitor en vivo ─────────────────────────
let tickingStats = false;
async function tickStats() {
  if (tickingStats || document.hidden || state.hidden) return; // minimizada o escondida junto al reloj: cero lecturas mientras juegas
  tickingStats = true;
  try {
    const s = await invoke("live_stats");
    const cpu = Math.round(s.cpu), ram = Math.round(s.ram);
    setSeg($("#cpu-seg"), cpu);
    $("#cpu-val").textContent = cpu + "%";
    setSeg($("#ram-seg"), ram);
    $("#ram-val").textContent = ram + "%";
  } catch { /* sin datos */ }
  finally { tickingStats = false; }
}
/** Medidor segmentado de 10 barras (estilo HUD) para el uso de CPU y RAM. */
function setSeg(el, pct) {
  if (!el.children.length) el.innerHTML = "<i></i>".repeat(10);
  const n = Math.round(pct / 10);
  [...el.children].forEach((b, i) => b.classList.toggle("on", i < n));
  el.className = "seg" + (pct > 90 ? " crit" : pct > 75 ? " hot" : "");
}
setInterval(tickStats, 2000);

/** Anillo de puntuación: 48 marcas en un arco de 270° (sin brillos, se encienden una a una). */
(function buildScoreTicks() {
  const g = $("#score-ticks"), N = 48, out = [];
  for (let i = 0; i < N; i++) {
    const a = ((135 + (270 * i) / (N - 1)) * Math.PI) / 180;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    out.push(`<line class="tick" x1="${(50 + 38 * c).toFixed(2)}" y1="${(50 + 38 * s).toFixed(2)}" x2="${(50 + 46 * c).toFixed(2)}" y2="${(50 + 46 * s).toFixed(2)}" />`);
  }
  g.innerHTML = out.join("");
})();
tickStats();

// ───────────────────────── textos de ayuda ─────────────────────────
const CAT_HELP = {
  juegos: T("Ajustes que afectan directamente a cómo Windows trata los juegos: latencia, grabación en segundo plano, prioridad de CPU y del ratón."),
  energia: T("Controla cuánto deja Windows 'dormir' a tu CPU. En escritorio conviene no ahorrar energía; en portátil solo cuando está enchufado."),
  rendimiento: T("Animaciones, indexado y tareas de fondo que consumen recursos sin que lo notes. Ideal para equipos modestos."),
  privacidad: T("Telemetría, anuncios y procesos de Microsoft que se ejecutan en segundo plano. Menos procesos = más recursos para el juego."),
  servicios: T("Servicios de Windows que casi nadie necesita. Pasan a 'Manual': si algo los necesita, arrancan solos."),
  red: T("Ajustes de conexión. El ping depende sobre todo de tu conexión y del servidor del juego; aquí solo hay cambios con efecto real."),
  estabilidad: T("Ajustes comprobados que evitan los problemas más comunes: drivers sustituidos por Windows Update, reinicios inesperados, USB que se desconectan y SSD sin TRIM. No suben FPS: hacen que el PC falle menos."),
  seguridad: T("La mayor ganancia de FPS medida en Windows 11 está aquí, pero reduce protecciones. Lee cada aviso antes de activarlo."),
  interfaz: T("Personalización y comodidad. No cambian FPS, pero hacen Windows más cómodo."),
};
const IMPACT = { alta: [3, T("Alto")], media: [2, T("Medio")], baja: [1, T("Bajo")], calidad: [0, T("Comodidad")] };
const RISK = { bajo: ["safe", T("Seguro")], medio: ["care", T("Con cuidado")], alto: ["risk", T("Riesgoso")] };
const LEVEL = [T("Manual"), T("Estándar"), T("Moderado"), T("Extremo")];

function impactMeter(t) {
  const [n, label] = IMPACT[t.evidence] || [0, T("Impacto sin medir")];
  return `<div class="impact"><span class="lbl">${T("Impacto estimado")}</span><div class="bars">${[1, 2, 3].map((i) => `<span class="${i <= n ? "on" : ""}"></span>`).join("")}</div><span class="txt">${label}</span><span class="muted small">${T("Comprueba el resultado en Mediciones.")}</span></div>`;
}
function tweakDetails(t) {
  return `<details class="tweak-details"><summary>${T("Alcance y recuperación")}</summary><p>${T("Afecta a Windows y puede influir en otros juegos y aplicaciones.")}</p><p>${t.reboot ? T("Necesita reiniciar Windows para completar el cambio.") : t.restart_explorer ? T("Puede reiniciar el Explorador de Windows.") : T("No se prevé reiniciar Windows.")}</p><p>${T("El valor original se guarda antes de aplicar. Puedes intentar recuperarlo desde Respaldo y revisar allí el resultado.")}</p>${t.warning ? `<p class="warning">${esc(t.warning)}</p>` : ""}</details>`;
}
/** «En tu PC»: veredicto y motivo del ajuste para este equipo (reglas en fit.js). */
const fit = (t) => tweakFit(t, state.sys);
function fitLine(t) {
  const f = fit(t);
  if (f.v === "same") return `<div class="fit same"><b>${T("En tu PC:")}</b> ${FIT_LABEL.same}.</div>`;
  return `<div class="fit ${f.v}"><b>${FIT_LABEL[f.v]}:</b> ${esc(f.why)}</div>`;
}
function badges(t) {
  const [cls, word] = RISK[t.risk] || ["", t.risk];
  return `<span class="badge ${cls}">${word}</span><span class="badge lvl">${LEVEL[t.level]}</span>${t.reboot ? `<span class="badge">${T("requiere reinicio")}</span>` : ""}`;
}

// ───────────────────────── perfiles ─────────────────────────
const PROFILES = [
  { lvl: 1, name: T("Estándar"), color: "#00f0a8", tag: T("Seguro para cualquier PC"), gain: T("Limpieza y privacidad: casi nada en FPS"), for: T("Ideal para: portátiles, PCs de oficina o si es tu primera vez."),
    points: [T("Quita grabación en segundo plano, anuncios y telemetría"), T("Juegos en ventana con menos latencia"), T("Limpia temporales y reportes de error"), T("No toca la seguridad")] },
  { lvl: 2, name: T("Moderado"), color: "#ffb020", tag: T("Recomendado para jugar"), gain: T("Hasta un 3% de FPS"), for: T("Ideal para: PCs gamer de escritorio y portátiles gaming enchufados."),
    points: [T("Todo lo de Estándar"), T("Plan de máximo rendimiento (o 'Mejor rendimiento' en portátil)"), T("HAGS, prioridad multimedia, efectos visuales ligeros"), T("Servicios innecesarios a manual y limpieza de cachés")] },
  { lvl: 3, name: T("Extremo"), color: "#ff3d6e", tag: T("Máximo FPS, con concesiones"), gain: T("Hasta un 10%, solo sin Integridad de memoria"), for: T("Ideal para: jugadores competitivos que aceptan menos seguridad y búsqueda."),
    points: [T("Todo lo de Moderado"), T("Sin aparcamiento de núcleos ni Power Throttling"), T("Indexación y SysMain desactivados"), T("Opcional: desactivar Integridad de memoria (VBS)")] },
];

const isLaptop = () => !!state.sys?.is_laptop;
const build = () => state.sys?.build || 0;
const recommendedLevel = () => (isLaptop() ? 1 : 2);

function tweakSupported(t) {
  if (t.min_build && build() && build() < t.min_build) return T("Requiere una versión más nueva de Windows");
  if (isLaptop() && t.laptop === "skip") return T("No recomendado en portátiles");
  if (!isLaptop() && t.laptop === "only") return T("Solo para portátiles");
  if (t.requires === "ssd" && state.sys && state.sys.disk_type !== "SSD") return T("Solo si Windows está en un SSD");
  return null;
}
function profileTweaks(lvl) {
  return state.catalog.tweaks.filter((t) => t.level >= 1 && t.level <= lvl && !tweakSupported(t) && fit(t).v !== "bad");
}
/** Ajustes del perfil que se quedan fuera porque en este PC rompen algo que usas. */
function profileSkipped(lvl) {
  return state.catalog.tweaks.filter((t) => t.level >= 1 && t.level <= lvl && (tweakSupported(t) || fit(t).v === "bad"));
}
/** Por qué un perfil es (o no es) el indicado para este PC, en una o dos frases. */
function profileWhy(p) {
  const rec = recommendedLevel();
  const parts = [];
  if (p.lvl === rec)
    parts.push(isLaptop()
      ? T("<b>Tu PC es portátil:</b> mejora sin tocar la energía ni la batería.")
      : T("<b>Tu PC es de sobremesa:</b> sube el rendimiento sin quitar seguridad."));
  const skip = profileSkipped(p.lvl);
  if (skip.length) parts.push(T(skip.length > 1 ? "En tu PC se omiten {list}: no te convienen." : "En tu PC se omite {list}: no te conviene.", { list: skip.map((t) => `«${esc(t.name)}»`).join(", ") }));
  return parts.length ? `<div class="p-why">${parts.join(" ")}</div>` : "";
}

function renderProfiles() {
  const rec = recommendedLevel();
  $("#profiles").innerHTML = PROFILES.map((p) => `
    <div class="card profile ${state.selectedProfile === p.lvl ? "selected" : ""}" data-lvl="${p.lvl}" role="button" aria-pressed="${state.selectedProfile === p.lvl}" tabindex="0" style="--pc:${p.color}">
      ${p.lvl === rec ? `<span class="recommended">${T("Recomendado")}</span>` : ""}
      <div class="p-name">${p.name}</div>
      <div class="p-tag">${p.tag}</div>
      <div class="power">${Array.from({ length: 9 }, (_, i) => `<span class="${i < p.lvl * 3 ? "on" : ""}"></span>`).join("")}</div>
      <div class="p-gain"><span>${T("Ganancia esperada")}</span><b>${p.gain}</b></div>
      <ul>${p.points.map((x) => `<li>${x}</li>`).join("")}</ul>
      <div class="p-for">${p.for}</div>
      ${state.catalog ? profileWhy(p) : ""}
    </div>`).join("");
  if (!$("#profiles").dataset.shown) { stagger($("#profiles")); $("#profiles").dataset.shown = 1; }
  $$(".profile").forEach((c) => c.addEventListener("click", () => selectProfile(+c.dataset.lvl)));
}

/** `keep`: tras aplicar, se actualiza la lista sin esconder el registro ni el resumen ni mover la vista. */
function selectProfile(lvl, keep = false) {
  state.selectedProfile = lvl;
  renderProfiles();
  const p = PROFILES[lvl - 1];
  const list = profileTweaks(lvl);
  const pending = list.filter((t) => state.status[t.id]?.state !== "on").length;
  $("#pp-title").textContent = T("{name}: {n} de {total} ajustes por aplicar", { name: p.name, n: pending, total: list.length });
  $("#pp-list").innerHTML = list.map((t) => {
    const on = state.status[t.id]?.state === "on";
    const checked = !on && !t.confirm;
    return `<label class="tw ${on ? "on" : ""}">
      <input type="checkbox" class="pp-item" value="${t.id}" ${checked ? "checked" : ""} ${on ? "disabled" : ""} style="margin-top:3px" />
      <div>
        <div class="name">${esc(t.name)} ${on ? '<span class="badge st-on">' + icon("check") + " " + T("ya activo") + "</span>" : ""}</div>
        <div class="desc">${esc(t.description)}</div>
        ${t.warning ? `<div class="warning">${warnIcon}${esc(t.warning)}</div>` : ""}
        ${t.confirm ? `<div class="warning">${T("No se marca solo: márcalo tú si aceptas el riesgo.")}</div>` : ""}
        ${fitLine(t)}
        <div class="meta">${badges(t)}</div>
        ${tweakDetails(t)}
      </div>
      ${impactMeter(t)}
    </label>`;
  }).join("");
  const skipped = profileSkipped(lvl);
  if (skipped.length)
    $("#pp-list").insertAdjacentHTML("beforeend", `<p class="muted small">${T("Ajustes omitidos por compatibilidad o por su efecto en este equipo")}</p>` +
      skipped.map((t) => `<div class="tw"><span></span><div><div class="name">${esc(t.name)}</div>${tweakSupported(t) ? `<p class="muted">${esc(tweakSupported(t))}</p>` : fitLine(t)}</div></div>`).join(""));
  $("#pp-clean").innerHTML = cleanTargetsFor(lvl).map((c) => `<span class="chip">${icon("broom")} ${esc(c.name)}</span>`).join("") || '<span class="muted">—</span>';
  $$("#pp-list .pp-item").forEach((input) => input.addEventListener("change", () => renderProfileSummary(lvl)));
  renderProfileSummary(lvl);
  stagger($("#pp-list"));
  $("#profile-preview").classList.remove("hidden");
  if (keep) return;
  $("#pp-log").classList.add("hidden");
  $("#pp-next").classList.add("hidden");
  $("#profile-preview").scrollIntoView({ behavior: motionOK() ? "smooth" : "auto", block: "start" });
}

function cleanTargetsFor(lvl) {
  return (state.scan.length ? state.scan : CLEAN_FALLBACK).filter((c) => c.level >= 1 && c.level <= lvl);
}
function renderProfileSummary(lvl) {
  const chosen = $$("#pp-list .pp-item:checked").map((input) => state.catalog.tweaks.find((t) => t.id === input.value)).filter(Boolean);
  const warnings = chosen.filter((t) => t.warning || t.confirm);
  const reboots = chosen.filter((t) => t.reboot);
  const explorer = chosen.filter((t) => t.restart_explorer);
  const cleanTargets = cleanTargetsFor(lvl);
  const cleanIds = new Set(cleanTargets.map((c) => c.id));
  const openApps = [...new Set(state.scan.filter((c) => cleanIds.has(c.id)).flatMap((c) => c.running || []))];
  const noteItems = warnings.map((t) => `<li><b>${esc(t.name)}:</b> ${esc(t.warning || T("Este ajuste requiere confirmación manual."))}</li>`);
  if (cleanTargets.length) noteItems.push(`<li>${T("La limpieza elimina archivos. Los archivos eliminados no se recuperan al deshacer los ajustes.")}</li>`);
  if (reboots.length) noteItems.push(`<li>${T("{n} ajustes marcados pedirán reiniciar Windows.", { n: reboots.length })}</li>`);
  if (explorer.length) noteItems.push(`<li>${T("{n} ajustes pueden reiniciar el Explorador de Windows.", { n: explorer.length })}</li>`);
  if (!noteItems.length) noteItems.push(`<li>${T("No hay advertencias ni reinicios previstos para los ajustes marcados.")}</li>`);
  const appsText = openApps.length
    ? T("{apps} está abierto. No se cerrará; los archivos que estén en uso se omitirán.", { apps: esc(openApps.join(", ")) })
    : state.scan.length
      ? T("No se detectaron aplicaciones abiertas en las cachés que limpiará este perfil.")
      : T("Aún no se han detectado aplicaciones abiertas. Al limpiar, los archivos en uso se omiten.");
  $("#pp-summary").innerHTML = `
    <div class="profile-summary-head"><b>${T("Resumen antes de aplicar")}</b><span class="muted small">${T("Revisa estos efectos antes de confirmar.")}</span></div>
    <div class="profile-summary-grid">
      <div><span>${T("Ajustes marcados")}</span><b>${chosen.length}</b></div>
      <div><span>${T("Elementos de limpieza")}</span><b>${cleanTargets.length}</b></div>
      <div><span>${T("Ajustes que requieren reinicio")}</span><b>${reboots.length}</b></div>
    </div>
    <div class="profile-summary-details"><div><b>${T("Advertencias y reinicios")}</b><ul>${noteItems.join("")}</ul></div>
      <div><b>${T("Aplicaciones relacionadas con la limpieza")}</b><p>${appsText}</p></div></div>`;
}
function renderProfileComparison() {
  const a = PROFILES[Number($("#profile-compare-a").value) - 1];
  const b = PROFILES[Number($("#profile-compare-b").value) - 1];
  if (!a || !b) return;
  const stats = (profile) => {
    const tweaks = profileTweaks(profile.lvl);
    const skipped = state.catalog.tweaks.filter((t) => t.level >= 1 && t.level <= profile.lvl && (tweakSupported(t) || fit(t).v === "bad")).length;
    return {
      tweaks: tweaks.length,
      risk: tweaks.filter((t) => t.risk === "alto").length,
      confirm: tweaks.filter((t) => t.confirm).length,
      reboot: tweaks.filter((t) => t.reboot).length,
      skipped,
      clean: cleanTargetsFor(profile.lvl).length,
    };
  };
  const x = stats(a), y = stats(b);
  const rows = [
    [T("Ajustes compatibles"), x.tweaks, y.tweaks], [T("Ajustes de riesgo alto"), x.risk, y.risk],
    [T("Confirmaciones manuales"), x.confirm, y.confirm], [T("Reinicios requeridos"), x.reboot, y.reboot],
    [T("Ajustes omitidos por compatibilidad"), x.skipped, y.skipped], [T("Elementos de limpieza"), x.clean, y.clean],
    [T("Ganancia esperada"), a.gain, b.gain],
  ];
  $("#profile-compare-result").innerHTML = `<table><thead><tr><th>${T("Qué comparar")}</th><th>${esc(a.name)}</th><th>${esc(b.name)}</th></tr></thead><tbody>${rows.map(([label, left, right]) => `<tr><th scope="row">${esc(label)}</th><td>${esc(left)}</td><td>${esc(right)}</td></tr>`).join("")}</tbody></table><p class="muted small">${T("Los recuentos usan los ajustes compatibles con este PC. La ganancia es orientativa, no una promesa de FPS.")}</p>`;
}
$("#compare-profiles").addEventListener("click", (e) => {
  const panel = $("#profile-compare"), open = panel.hidden;
  panel.hidden = !open;
  e.currentTarget.setAttribute("aria-expanded", String(open));
  if (open) {
    if (!panel.dataset.initialized) {
      const rec = recommendedLevel();
      $("#profile-compare-a").value = String(rec);
      $("#profile-compare-b").value = String(rec === 3 ? 2 : rec + 1);
      panel.dataset.initialized = "1";
    }
    renderProfileComparison();
  }
});
$("#profile-compare-a").addEventListener("change", renderProfileComparison);
$("#profile-compare-b").addEventListener("change", renderProfileComparison);
const CLEAN_FALLBACK = [
  { id: "user_temp", name: T("Archivos temporales del usuario"), level: 1 }, { id: "win_temp", name: T("Temporales de Windows"), level: 1 },
  { id: "crash", name: T("Reportes de error y volcados"), level: 1 }, { id: "thumbs", name: T("Caché de miniaturas"), level: 1 },
  { id: "wu_cache", name: T("Descargas de Windows Update"), level: 2 }, { id: "delivery", name: T("Caché de Optimización de distribución"), level: 2 },
  { id: "browsers", name: T("Caché de navegadores"), level: 2 }, { id: "apps_cache", name: T("Caché de Discord, Steam y Spotify"), level: 2 },
];

function log(html, cls = "") {
  const l = $("#pp-log");
  l.classList.remove("hidden");
  l.insertAdjacentHTML("beforeend", `<div class="${cls}">${html}</div>`);
  l.scrollTop = l.scrollHeight;
}

$("#hero-optimize").addEventListener("click", async () => { await go("perfiles"); selectProfile(state.selectedProfile || recommendedLevel()); });

$("#pp-apply").addEventListener("click", async () => {
  if (state.busy) return;
  const ids = $$(".pp-item:checked").map((i) => i.value);
  if (!ids.length) return toast(T("No hay ajustes marcados"));
  const risky = ids.map((id) => state.catalog.tweaks.find((t) => t.id === id)).filter((t) => t.confirm);
  if (risky.length && !(await ask(T("Ajustes de riesgo alto"), risky.map((t) => `• ${t.name}\n  ${t.warning}`).join("\n\n"), T("Aplicar igualmente"), true))) return;
  if (!state.bench?.before) {
    const m = await ask(T("Mide tu PC antes de optimizar"), T("Así podrás ver la diferencia real después, FPS incluidos. Tarda unos 35 segundos."), T("Medir primero"), false, T("Optimizar sin medir"));
    if (m === null || state.busy) return; // cerrada sin elegir, o ya se está aplicando
    if (m) await runBench("before");
  }
  if (state.busy) return;
  state.busy = true;
  $("#pp-apply").disabled = true;
  $("#pp-log").innerHTML = "";
  $("#pp-next").classList.add("hidden");
  const cleanIds = cleanTargetsFor(state.selectedProfile).map((c) => c.id);
  const profileName = PROFILES[state.selectedProfile - 1]?.name || T("perfil seleccionado");
  const taskId = taskBegin(T("Aplicar perfil: {name}", { name: profileName }), ids.length + (cleanIds.length ? 1 : 0) + ($("#pp-restore").checked ? 1 : 0) + 1);
  let taskCompleted = false;
  let reboot = false, explorer = false, fails = 0, freed = 0;
  const done = [], failed = [];
  try {
    if ($("#pp-restore").checked) {
      const step = taskStepStart(taskId, T("Crear punto de restauración"));
      log(T("Creando punto de restauración…"), "info");
      try { log("[ OK ] " + esc(await invoke("create_restore_point")), "ok"); taskStepFinish(taskId, step, "done"); }
      catch (e) { log("[FAIL] " + T("Punto de restauración: {e} (continuamos: igualmente guardamos tus valores originales)", { e: esc(e) }), "err"); taskStepFinish(taskId, step, "warning"); }
    }
    const operation = await invoke("profile_operation_begin", { name: profileName });
    for (const id of ids) {
      const t = state.catalog.tweaks.find((x) => x.id === id);
      const step = taskStepStart(taskId, t?.name || id);
      const row = $(`#pp-list .pp-item[value="${id}"]`)?.closest(".tw");
      row?.classList.add("doing");
      if (row && motionOK()) row.scrollIntoView({ block: "nearest", behavior: "smooth" });
      let r;
      // El aviso de riesgo ya se aceptó antes; «confirmed» solo significa «sobrescribir un cambio externo» y eso se pregunta aparte.
      try { r = await invoke("apply_tweak", { id, operation }); }
      catch (e) { taskStepFinish(taskId, step, "error"); throw e; }
      row?.classList.replace("doing", r.ok ? "applied" : "failed");
      taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot), r.message);
      if (r.ok) { done.push(t); log(`[ OK ] ${esc(t.name)}`, "ok"); } else { fails++; failed.push(t); log(`[FAIL] ${esc(t.name)}: ${esc(r.message)}`, "err"); }
      reboot ||= r.ok && r.reboot; explorer ||= r.ok && r.restart_explorer;
    }
    if (cleanIds.length) {
      const step = taskStepStart(taskId, T("Limpiar {n} elementos", { n: cleanIds.length }));
      log(T("Limpiando archivos basura…"), "info");
      let res;
      try { res = await invoke("clean_junk", { ids: cleanIds }); }
      catch (e) { taskStepFinish(taskId, step, "error"); throw e; }
      freed = res.reduce((a, r) => a + r.freed, 0);
      taskStepFinish(taskId, step, res.some((r) => r.remaining > 0) ? "warning" : "done");
      log("[ OK ] " + T("Liberado: {size}", { size: fmtBytes(freed) }), "ok");
      state.scan = [];
      $("#m-junk").textContent = fmtBytes(0);
    }
    if (explorer) {
      const step = taskStepStart(taskId, T("Reiniciar el Explorador de Windows"));
      try { await invoke("restart_explorer"); taskStepFinish(taskId, step, "done"); log("[ OK ] " + T("Explorador reiniciado"), "ok"); }
      catch (e) { taskStepFinish(taskId, step, "error"); throw e; }
    }
    taskFinish(taskId, fails ? (done.length ? "partial" : "error") : "done", reboot);
    taskCompleted = true;
    log(fails ? T("<b>Listo.</b> {n} ajustes aplicados, {f} con errores.", { n: ids.length - fails, f: fails }) : T("<b>Listo.</b> {n} ajustes aplicados.", { n: ids.length }), "info");
    if (ids.length > fails) {
      // Nombre fijo (no traducido) para que las estadísticas no separen un mismo perfil por idioma.
      await invoke("bench_mark", { profile: ["Estándar", "Moderado", "Extremo"][state.selectedProfile - 1] || "" }).catch(() => {});
      await loadBench();
    }
    const auto = await invoke("auto_game_status").then((x) => x.enabled).catch(() => false);
    showNext({ done, failed, freed, auto });
  } catch (e) {
    log("[FAIL] " + esc(String(e)), "err");
    toast(T("No se pudo terminar de aplicar el perfil: {e}", { e: String(e) }), true);
  } finally {
    if (!taskCompleted) taskFinish(taskId, "error", reboot);
    state.busy = false;
    $("#pp-apply").disabled = false;
    await refreshStatus().catch(() => {});
    renderScore();
    if (state.selectedProfile) selectProfile(state.selectedProfile, true);
  }
});

// ───────────────────────── ajustes individuales ─────────────────────────
function renderTabs() {
  const all = state.catalog.tweaks, allOn = all.filter((t) => state.status[t.id]?.state === "on").length;
  $("#tw-tabs").innerHTML = `<button class="tab ${state.tab === "all" ? "active" : ""}" data-tab="all">${icon("layers")} ${T("Todas")} <span class="cnt">${allOn}/${all.length}</span></button>` + state.catalog.categories.map((c) => {
    const items = state.catalog.tweaks.filter((t) => t.category === c.id);
    const on = items.filter((t) => state.status[t.id]?.state === "on").length;
    return `<button class="tab ${state.tab === c.id ? "active" : ""}" data-tab="${c.id}">${icon(CAT_ICON[c.id] || "sliders")} ${esc(c.name)} <span class="cnt">${on}/${items.length}</span></button>`;
  }).join("");
  $$("[data-tab]").forEach((b) => b.addEventListener("click", () => { state.tab = b.dataset.tab; $("#tw-search").value = ""; renderTweaks(); }));
}

function renderTweaks() {
  if (!state.catalog) return;
  renderTabs();
  const q = $("#tw-search").value.trim().toLowerCase();
  const scope = state.catalog.tweaks.filter((t) => (q ? (t.name + t.description).toLowerCase().includes(q) : state.tab === "all" || t.category === state.tab));
  // Estado de cada ajuste para el filtro: activado, desactivado, recomendado sin activar o no disponible en este PC.
  const kind = (t) => {
    const st = state.status[t.id]?.state || "off";
    if (st === "unknown") return "na";
    if (st === "on" || st === "partial") return "on";
    return tweakSupported(t) ? "na" : "off";
  };
  const rec = (t) => kind(t) === "off" && t.level >= 1 && fit(t).v !== "bad";
  const count = (k) => scope.filter((t) => (k === "rec" ? rec(t) : kind(t) === k)).length;
  filterBar($("#tw-filter"), "tw", [["all", T("Todos"), scope.length], ["on", T("Activados"), count("on")], ["off", T("Desactivados"), count("off")],
    ["rec", T("Recomendados sin activar"), count("rec")], ["na", T("No disponibles en tu PC"), count("na")]], renderTweaks);
  const f = filters.tw;
  const items = f === "all" ? scope : scope.filter((t) => (f === "rec" ? rec(t) : kind(t) === f));
  $("#tw-intro").textContent = q ? T("Resultados para \"{q}\" en todas las categorías.", { q }) : state.tab === "all" ? T("Todos los ajustes de todas las categorías. Usa el filtro para ver de un vistazo cuáles tienes activados.") : CAT_HELP[state.tab] || "";
  const safe = q || state.tab === "all" ? [] : safePending(state.tab);
  const total = q || state.tab === "all" ? 0 : state.catalog.tweaks.filter((t) => t.category === state.tab && t.risk === "bajo" && t.level >= 1 && !tweakSupported(t)).length;
  $("#tw-bulk").innerHTML = q || !total ? "" : safe.length
    ? `<span class="muted">${T("{n} de {total} ajustes seguros de esta sección activados.", { n: total - safe.length, total })}</span><button class="btn primary sm" id="tw-apply-safe">${icon("check")} ${T("Activar los {n} seguros", { n: safe.length })}</button>`
    : `<span class="muted">${icon("check")} ${T("Todos los ajustes seguros de esta sección están activados.")}</span>`;
  $("#tw-apply-safe")?.addEventListener("click", () => applySafe(state.tab));
  $("#tw-list").innerHTML = items.map((t) => {
    const st = state.status[t.id]?.state || "off";
    const unsupported = tweakSupported(t);
    const want = pendingTw.has(t.id) ? pendingTw.get(t.id) : st === "on"; // lo marcado manda sobre lo que hay, hasta aplicar o descartar
    return `<div class="tw ${st === "on" ? "on" : ""} ${pendingTw.has(t.id) ? "pending" : ""} ${unsupported && st !== "on" ? "disabled" : ""}">
      <label class="switch" title="${st === "partial" ? T("Aplicado parcialmente") : ""}">
        <input type="checkbox" data-tw="${t.id}" ${want ? "checked" : ""} ${unsupported && st !== "on" ? "disabled" : ""} /><span></span>
      </label>
      <div>
        <div class="name">${esc(t.name)} ${st === "partial" ? `<span class="badge care">${T("parcial")}</span>` : ""}</div>
        <div class="desc">${esc(t.description)}</div>
        ${st === "unknown" ? '<div class="warning">' + T("No se pudo comprobar el estado. Reintenta la lectura antes de aplicar.") + "</div>" : ""}
        ${unsupported ? `<div class="warning">${esc(unsupported)}</div>` : fitLine(t)}
        ${t.warning ? `<div class="warning">${warnIcon}${esc(t.warning)}</div>` : ""}
        <div class="meta">${badges(t)}${(t.sources || []).map((s, i) => `<button class="btn link" data-url="${esc(s)}">${T("fuente {n}", { n: i + 1 })}</button>`).join("")}</div>
        ${tweakDetails(t)}
      </div>
      ${impactMeter(t)}
    </div>`;
  }).join("") || `<p class="muted">${f === "all" ? T("Sin resultados.") : T("No hay ajustes con este filtro aquí.")}</p>`;
  stagger($("#tw-list"));
  $$("[data-tw]").forEach((inp) => inp.addEventListener("change", () => toggleTweak(inp)));
  renderTwPending();
}
let twSearchTimer = null;
$("#tw-search").addEventListener("input", () => {
  clearTimeout(twSearchTimer);
  twSearchTimer = setTimeout(renderTweaks, 120);
});

/** Ajustes de riesgo bajo, incluidos en algún perfil y compatibles con este PC, que aún no están activados. */
function safePending(cat) {
  return state.catalog.tweaks.filter((t) => t.category === cat && t.risk === "bajo" && t.level >= 1 && !tweakSupported(t) && fit(t).v !== "bad" && state.status[t.id]?.state !== "on");
}

async function applySafe(cat) {
  const list = safePending(cat);
  if (state.busy || !list.length) return;
  const name = state.catalog.categories.find((c) => c.id === cat)?.name || cat;
  if (!(await ask(T("Activar lo seguro de {name}", { name }), list.map((t) => `• ${t.name}`).join("\n") + "\n\n" + T("Cada uno se puede desactivar aquí mismo y vuelve tu valor original exacto."), T("Activar {n}", { n: list.length })))) return;
  state.busy = true;
  const btn = $("#tw-apply-safe");
  if (btn) { btn.disabled = true; btn.textContent = T("Aplicando…"); }
  const taskId = taskBegin(T("Aplicar ajustes seguros: {name}", { name }), list.length + 1);
  let fails = 0, reboot = false, explorer = false;
  try {
    for (const t of list) {
      const step = taskStepStart(taskId, t.name);
      const r = await invoke("apply_tweak", { id: t.id }).catch((e) => ({ ok: false, message: String(e) }));
      taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot));
      if (r.ok) pendingTw.delete(t.id); else fails++;
      reboot ||= r.ok && r.reboot; explorer ||= r.ok && r.restart_explorer;
    }
    if (explorer) {
      const step = taskStepStart(taskId, T("Reiniciar el Explorador de Windows"));
      await invoke("restart_explorer").then(() => taskStepFinish(taskId, step, "done")).catch(() => taskStepFinish(taskId, step, "warning"));
    }
    await refreshStatus();
    taskFinish(taskId, fails ? (fails < list.length ? "partial" : "error") : "done", reboot);
  } finally {
    if (taskStore.items.find((x) => x.id === taskId)?.status === "running") taskFinish(taskId, "error", reboot);
    state.busy = false;
  }
  renderTweaks();
  renderScore();
  toast(fails ? T("{n} activados, {f} con error. Revisa cada uno en la lista.", { n: list.length - fails, f: fails })
    : reboot ? T("{n} ajustes activados — reinicia para que surtan efecto.", { n: list.length }) : T("{n} ajustes activados.", { n: list.length }), !!fails);
}

/** Cambios marcados que aún no se han aplicado: id → activar (true) o desactivar (false). Nada toca Windows hasta «Aplicar cambios». */
const pendingTw = new Map();
const twIsOn = (id) => state.status[id]?.state === "on";
/** Barra de cambios pendientes (la comparten Ajustes e Inicio de Windows). */
function pendingBar(box, on, off, apply, discard, extraHtml = "") {
  const n = on + off;
  box.hidden = !n;
  if (!n) { box.innerHTML = ""; return; }
  const parts = [];
  if (on) parts.push(T("{n} para activar", { n: on }));
  if (off) parts.push(T("{n} para desactivar", { n: off }));
  box.innerHTML = `<span class="row gap" style="flex-wrap:wrap"><b>${T(n === 1 ? "{n} cambio sin aplicar" : "{n} cambios sin aplicar", { n })}</b> <span class="muted">· ${parts.join(" · ")}</span>${extraHtml}</span>
    <span class="row gap"><button class="btn sm" data-p="discard">${T("Descartar")}</button><button class="btn primary sm" data-p="apply">${icon("check")} ${T("Aplicar cambios")}</button></span>`;
  box.querySelector('[data-p="apply"]').addEventListener("click", apply);
  box.querySelector('[data-p="discard"]').addEventListener("click", discard);
}
function renderTwPending() {
  const entries = [...pendingTw.entries()];
  const tws = entries.map(([id]) => state.catalog?.tweaks.find((t) => t.id === id)).filter(Boolean);
  const tags = [];
  if (tws.some((t) => t.reboot)) tags.push(`<span class="badge care">${T("Pedirá reiniciar")}</span>`);
  if (tws.some((t) => t.restart_explorer)) tags.push(`<span class="badge">${T("Reinicia el Explorador")}</span>`);
  const v = entries.map(([, x]) => x);
  pendingBar($("#tw-pending"), v.filter(Boolean).length, v.filter((x) => !x).length, applyPendingTweaks, () => { pendingTw.clear(); renderTweaks(); }, tags.join(""));
}
async function toggleTweak(inp) {
  // Mientras se aplica algo no se marca nada nuevo: se perdería o se aplicaría dos veces.
  if (state.busy) { inp.checked = !inp.checked; return toast(T("Espera a que termine lo que está en marcha."), true); }
  const t = state.catalog.tweaks.find((x) => x.id === inp.dataset.tw);
  const f = fit(t);
  // Los avisos se preguntan al marcar; el cambio en Windows espera al botón «Aplicar cambios».
  if (inp.checked && f.v === "bad" && !(await ask(T("{name}: no te conviene", { name: t.name }), f.why + "\n\n" + T("¿Marcarlo igualmente? Se puede desactivar aquí mismo y vuelve tu valor original exacto."), T("Marcar igualmente"), true))) { inp.checked = false; return; }
  if (inp.checked && t.confirm && f.v !== "bad" && !(await ask(t.name, t.warning, T("Marcar"), true))) { inp.checked = false; return; }
  if (inp.checked === twIsOn(t.id)) pendingTw.delete(t.id); else pendingTw.set(t.id, inp.checked);
  inp.closest(".tw")?.classList.toggle("pending", pendingTw.has(t.id));
  renderTwPending();
}
async function applyPendingTweaks() {
  if (state.busy || !pendingTw.size) return;
  state.busy = true;
  const bar = $("#tw-pending");
  bar.querySelectorAll("button").forEach((b) => (b.disabled = true));
  const todo = [...pendingTw.entries()];
  const taskId = taskBegin(T("Aplicar {n} cambios", { n: todo.length }), todo.length + 1);
  let okN = 0, explorer = false, reboot = false;
  const failed = [];
  try {
    for (const [id, on] of todo) {
      const t = state.catalog.tweaks.find((x) => x.id === id);
      const step = taskStepStart(taskId, t?.name || id);
      const lbl = bar.querySelector("b");
      if (lbl) lbl.textContent = T("Aplicando {i} de {n}: {name}", { i: okN + failed.length + 1, n: todo.length, name: t?.name || id });
      const r = await invoke(on ? "apply_tweak" : "revert_tweak", { id }).catch((e) => ({ ok: false, message: String(e) }));
      taskStepFinish(taskId, step, r.ok || r.unchanged ? "done" : "error", !!(r.ok && r.reboot));
      if (r.ok || r.unchanged) { okN++; pendingTw.delete(id); explorer ||= !!(r.ok && r.restart_explorer); reboot ||= !!(r.ok && r.reboot); }
      else failed.push([t?.name || id, r.message]);
    }
    if (explorer) {
      const step = taskStepStart(taskId, T("Reiniciar el Explorador de Windows"));
      await invoke("restart_explorer").then(() => taskStepFinish(taskId, step, "done")).catch(() => taskStepFinish(taskId, step, "warning"));
    }
    await refreshStatus();
    // Lo que falló deja de estar pendiente: el interruptor vuelve a mostrar lo que Windows tiene de verdad.
    pendingTw.clear();
    taskFinish(taskId, failed.length ? (okN ? "partial" : "error") : "done", reboot);
  } finally {
    if (taskStore.items.find((x) => x.id === taskId)?.status === "running") taskFinish(taskId, "error", reboot);
    state.busy = false;
  }
  renderTweaks();
  renderScore();
  if (failed.length) showResult(T("Aplicar cambios"), { level: "warn", summary: T("{ok} aplicados, {f} no se pudieron aplicar", { ok: okN, f: failed.length }), rows: failed, note: "" });
  else toast(T(okN === 1 ? "{n} cambio aplicado" : "{n} cambios aplicados", { n: okN }) + (reboot ? T(" — reinicia para que surta efecto") : ""));
}

async function refreshStatus(wait = false) {
  state.status = await invoke("get_tweak_status");
  // Lo marcado que ya está así en Windows (lo aplicó un perfil, «Revertir todo» o una importación) deja de estar pendiente.
  let changed = false;
  for (const [id, on] of pendingTw) if (twIsOn(id) === on) { pendingTw.delete(id); changed = true; }
  if (changed) renderTwPending();
  syncMotion(state.status);
  // El diagnóstico del Panel (plan de energía, HAGS, VBS…) también cambia al aplicar o revertir.
  const p = invoke("get_system_info").then((s) => {
    state.sys = s; renderPanel(); renderScore();
    if (!state.bios && /i[3579]-(?:[6-9]\d{3}|10\d{3})/i.test(s.cpu || "")) invoke("bios_info").then((b) => { state.bios = b; renderPanel(); renderScore(); }).catch(() => {});
  }).catch(() => {});
  if (wait) await p;
}

// ───────────────────────── qué va a pasar ahora ─────────────────────────
/** Lo que Optimaizer no puede hacer por ti y que más se nota: BIOS, pantalla y driver de la gráfica. */
function yourTodo() {
  const s = state.sys || {};
  const out = [];
  const ramSlow = s.ram_rated
    ? s.ram_configured && s.ram_configured < s.ram_rated - 100
    : s.ram_speed && s.ram_configured && s.ram_configured < s.ram_speed - 100;
  if (ramSlow)
    out.push([T("<b>Activa XMP/EXPO en la BIOS.</b> Tu RAM va a {now} y puede ir a {max}. Suele dar más FPS que cualquier ajuste de Windows.", { now: s.ram_configured, max: s.ram_rated || s.ram_speed }),
      `<button class="btn sm" data-go="bios">${T("Ver cómo")}</button>`]);
  if (s.refresh_hz && s.refresh_max > s.refresh_hz + 1)
    out.push([T("<b>Sube tu pantalla a {max} Hz.</b> Ahora va a {now} Hz. Es la mejora de fluidez que más se nota.", { max: s.refresh_max, now: s.refresh_hz }),
      `<button class="btn sm" data-run="display_settings">${T("Cambiar")}</button>`]);
  for (const g of driverAges())
    if (g.days > 180)
      out.push([T("<b>Actualiza el driver de {gpu}.</b> El tuyo es de hace {m} meses. Descárgalo solo de la web oficial.", { gpu: g.short, m: Math.round(g.days / 30) }),
        `<button class="btn sm" data-url="${g.url}">${T("Descargar")}</button>`]);
  return out;
}

/** Resumen tras aplicar un perfil: qué cambió, qué pasará al reiniciar y qué te toca a ti. */
function showNext({ done, failed, freed, auto }) {
  const box = $("#pp-next");
  const measure = !!state.bench?.before && done.length > 0;
  // El aviso de HAGS habla de gráficas antiguas: solo se enseña si la tuya lo es.
  const notes = done.filter((t) => t.warning && !(t.id === "hags_on" && fit(t).v !== "low"));
  const needsReboot = done.filter((t) => t.reboot);
  const todo = yourTodo();
  const names = (l) => l.map((t) => `«${esc(t.name)}»`).join(", ");
  const n = (k, one, many) => (k === 1 ? one : many);

  const failText = failed.length
    ? " " + T(n(failed.length, "{n} no se pudo aplicar: {list}. Puedes reintentarlo en Ajustes.", "{n} no se pudieron aplicar: {list}. Puedes reintentarlos en Ajustes."), { n: failed.length, list: names(failed) })
    : "";
  const changedHead = T(n(done.length, "<b>{n} ajuste aplicado</b>", "<b>{n} ajustes aplicados</b>"), { n: done.length })
    + (freed ? T(" y {size} de archivos basura borrados", { size: fmtBytes(freed) }) : "");
  const changed = `<div class="blk"><h3>${T("Qué cambió")}</h3>
    <div>${changedHead}.${failText}</div>
    ${notes.length
      ? `<div>${T("Lo que vas a notar distinto:")}</div><ul>${notes.map((t) => `<li><b>${esc(t.name)}:</b> ${esc(t.warning)}</li>`).join("")}</ul>`
      : `<div>${T("Nada cambia en cómo usas Windows: los cambios son internos.")}</div>`}</div>`;

  const steps = [];
  if (needsReboot.length)
    steps.push(T(n(needsReboot.length, "{list} se completa al reiniciar. Hasta entonces no hace efecto.", "{list} se completan al reiniciar. Hasta entonces no hacen efecto."), { list: names(needsReboot) }));
  if (measure) {
    steps.push(T("Pulsa <b>Reiniciar y medir</b>: el PC se reinicia a los 10 segundos. Guarda antes lo que tengas abierto. Si prefieres reiniciar más tarde, pasará lo mismo en tu próximo reinicio."));
    steps.push(T("Entra en Windows como siempre. Al minuto, <b>Optimaizer se abre solo y sin pedirte permiso</b>: ya quedó programado al aplicar el perfil."));
    steps.push(T("Mide tu PC unos 35 segundos. <b>No abras nada ni muevas el ratón</b> mientras tanto, para que la comparación sea justa."));
    steps.push(T("Al terminar verás el antes y el después en Mediciones."));
  } else if (needsReboot.length) {
    steps.push(T("Reinicia cuando te venga bien."));
  }
  if (steps.length)
    steps.push(auto
      ? T("Con el Modo Partida automático, Optimaizer se abre junto al reloj al entrar en Windows, sin pedirte permiso.")
      : T(measure ? "Las veces que lo abras tú, Windows te preguntará si permites que haga cambios en el equipo. <b>Acepta:</b> lo necesita para aplicar y deshacer ajustes. No es un fallo." : "Cuando abras Optimaizer tú, Windows te preguntará si permites que haga cambios en el equipo. <b>Acepta:</b> lo necesita para aplicar y deshacer ajustes. No es un fallo."));
  const reboot = `<div class="blk"><h3>${steps.length ? T("Qué va a pasar al reiniciar") : T("No hace falta reiniciar")}</h3>
    ${steps.length ? `<ol>${steps.map((x) => `<li>${x}</li>`).join("")}</ol>` : `<div>${T("Todo lo aplicado ya funciona.")}</div>`}
    <div>${T("Si algo no te convence, en <b>Respaldo</b> puedes deshacer cada ajuste o todos: vuelve tu valor original exacto.")}</div></div>`;

  const yours = `<div class="blk"><h3>${T("Lo que te toca a ti")}</h3>
    ${todo.length
      ? `<div>${T("Optimaizer no puede hacerlo desde Windows, y es lo que más se nota:")}</div><div class="todo">${todo.map(([t, a]) => `<div><span>${t}</span>${a}</div>`).join("")}</div>`
      : `<div>${T("Nada: lo que se puede mejorar desde Windows ya está hecho.")}</div>`}</div>`;

  const acts = measure
    ? `<button class="btn ghost" data-next="later">${T("Más tarde")}</button><button class="btn primary" data-next="measure">${icon("gauge")} ${T("Reiniciar y medir")}</button>`
    : needsReboot.length
      ? `<button class="btn ghost" data-next="later">${T("Más tarde")}</button><button class="btn primary" data-next="reboot">${T("Reiniciar ahora")}</button>`
      : "";

  box.innerHTML = changed + reboot + yours + (acts ? `<div class="acts">${acts}</div>` : "");
  box.classList.remove("hidden");
  stagger(box);
  box.scrollIntoView({ behavior: motionOK() ? "smooth" : "auto", block: "start" });
  const buttons = $$("[data-next]", box);
  const enable = (on) => buttons.forEach((x) => (x.disabled = !on));
  buttons.forEach((b) => b.addEventListener("click", () => {
    const a = b.dataset.next;
    if (a === "later") {
      toast(measure ? T("De acuerdo. Cuando reinicies, Optimaizer se abrirá solo al minuto de entrar y medirá el después.") : T("De acuerdo. Los cambios se completarán la próxima vez que reinicies."));
      return;
    }
    enable(false);
    invoke(a === "measure" ? "bench_reboot_and_measure" : "reboot_now")
      .then(() => toast(T("Reiniciando en 10 segundos…")))
      .catch((e) => { toast(T("No se pudo reiniciar: {e}", { e }), true); enable(true); });
  }));
}

// ───────────────────────── panel ─────────────────────────
const QUICK_ACCESS_KEY = "optimaizer.quickAccess.v1";
const QUICK_ACCESS_VIEWS = [
  ["mediciones", "Mediciones", "pulse"], ["juego", "Modo Partida", "pad"], ["herramientas", "Herramientas", "wrench"],
  ["limpieza", "Limpieza", "trash"], ["perfiles", "Perfiles", "gauge"], ["ajustes", "Uno por uno", "sliders"],
  ["ram", "RAM", "ram"], ["respaldo", "Respaldo", "undo"], ["tareas", "Tareas", "clock"],
  ["bios", "BIOS", "board"], ["inicio", "Inicio de Windows", "power"], ["apps", "Apps preinstaladas", "box"], ["drivers", "Drivers", "chip"],
];
const quickAccessDefaults = ["mediciones", "juego", "herramientas", "limpieza"];
function quickAccessViews() {
  try {
    const saved = JSON.parse(localStorage.getItem(QUICK_ACCESS_KEY) || "null");
    if (Array.isArray(saved) && saved.length === 4) return saved.map((v, i) => QUICK_ACCESS_VIEWS.some(([id]) => id === v) ? v : quickAccessDefaults[i]);
  } catch {}
  return [...quickAccessDefaults];
}
function saveQuickAccess(views) {
  try { localStorage.setItem(QUICK_ACCESS_KEY, JSON.stringify(views)); } catch {}
}
function renderQuickAccess() {
  const box = $("#quick-actions");
  if (!box) return;
  const selected = quickAccessViews();
  box.innerHTML = selected.map((view, index) => {
    const [id, , glyph] = QUICK_ACCESS_VIEWS.find(([key]) => key === view) || QUICK_ACCESS_VIEWS[0];
    const options = QUICK_ACCESS_VIEWS.map(([key, label]) => `<option value="${key}" ${key === id ? "selected" : ""}>${esc(T(label))}</option>`).join("");
    return `<div class="quick-action card"><div class="quick-action-head">${icon(glyph)}<b>${T("Acceso {n}", { n: index + 1 })}</b></div><select class="input" data-quick-slot="${index}" aria-label="${T("Elegir destino del acceso {n}", { n: index + 1 })}">${options}</select><button class="btn sm" type="button" data-quick-open="${index}" data-go="${id}">${T("Abrir")}</button></div>`;
  }).join("");
  $$('[data-quick-slot]', box).forEach((select) => select.addEventListener("change", () => {
    const views = quickAccessViews();
    const slot = Number(select.dataset.quickSlot), view = select.value;
    if (!QUICK_ACCESS_VIEWS.some(([key]) => key === view) || !Number.isInteger(slot) || slot < 0 || slot > 3) return;
    views[slot] = view;
    saveQuickAccess(views);
    const [, , glyph] = QUICK_ACCESS_VIEWS.find(([key]) => key === view);
    const card = select.closest(".quick-action");
    const use = card.querySelector(".quick-action-head use");
    use?.setAttribute("href", `#i-${glyph}`);
    card.querySelector("[data-quick-open]")?.setAttribute("data-go", view);
  }));
}

function renderPanel() {
  const s = state.sys;
  const gInfo = gpuInfo(s);
  const allGpus = s.gpus || [];
  const mainGpus = gInfo.dedicated.length ? gInfo.dedicated : allGpus;
  const igpus = gInfo.dedicated.length ? allGpus.filter((n) => !gInfo.dedicated.includes(n)) : [];
  const card = (ic, label, value, sub = "", nav = "") => `<div class="card hw ${nav ? "hw-link" : ""}" ${nav ? `data-go="${nav}" role="button" tabindex="0"` : ""}><div class="ic">${icon(ic)}</div><div><div class="label">${label}</div><div class="value">${esc(value)}</div><div class="sub">${esc(sub)}</div></div></div>`;
  $("#hw").innerHTML = [
    card("cpu", T("Procesador"), s.cpu || "—", s.cores ? T("{c} núcleos · {t} hilos", { c: s.cores, t: s.threads }) : "", "ajustes"),
    card("gpu", T("Gráfica"), mainGpus.join(" + ") || "—", igpus.length ? `+ ${igpus.join(" + ")}` : (s.rebar?.vram_mb >= 1024 ? `${Math.round(s.rebar.vram_mb / 1024)} GB VRAM` : ""), "drivers"),
    card("ram", T("Memoria RAM"), fmtBytes(s.ram_total), s.ram_speed ? T("{n} módulo(s) · {mhz} MHz", { n: s.ram_modules, mhz: s.ram_configured || s.ram_speed }) : "", "bios"),
    card("disk", T("Disco del sistema"), T("{size} libres", { size: fmtBytes(s.disk_free) }), T("{type} de {size}", { type: s.disk_type || "", size: fmtBytes(s.disk_total) }), "limpieza"),
    card("win", "Windows", s.os || "—", s.build ? T("{ver} · compilación {build}", { ver: s.display_version || "", build: `${s.build}.${s.ubr}` }) : ""),
    card("pc", T("Tipo de equipo"), s.is_laptop ? T("Portátil") : T("Escritorio"), s.is_laptop ? (s.on_ac ? T("Conectado a la corriente") : T("Usando batería")) : (s.model || ""), "bios"),
  ].join("");

  const d = [];
  let issues = 0;
  // `w`: cuánto pesa en el rendimiento de este PC. El Panel enseña primero lo crítico y, dentro, lo que más pesa.
  const item = (lvl, t, desc, act = "", counts = true, w = 0) => {
    if (lvl !== "good" && counts) issues++;
    const tag = { good: "OK", warn: T("Mejorable"), bad: T("Crítico") }[lvl];
    d.push({ lvl, w, html: `<div class="diag ${lvl}"><span class="tag">${tag}</span><div><div class="t">${t}</div><div class="d">${desc}</div></div>${act ? `<div>${act}</div>` : "<div></div>"}</div>` });
  };
  const btn = (view, label) => `<button class="btn sm" data-go="${view}">${label}</button>`;

  if (!s.is_admin) item("bad", T("Sin permisos de administrador"), T("Muchos ajustes no se podrán aplicar. Cierra y abre Optimaizer con clic derecho → Ejecutar como administrador."), "", false, 100);
  const hvciFit = fit({ id: "hvci_off" });
  if (s.hvci_running === true && hvciFit.v === "bad") item("good", T("Integridad de memoria activada, y en tu PC conviene así"), esc(hvciFit.why));
  else if (s.hvci_running === true) item("warn", T("Integridad de memoria (VBS/HVCI) activada"),
    (hvciFit.v === "good" ? esc(hvciFit.why) + " " : "") + T("Es lo que más FPS cuesta en Windows 11: entre 4% y 10% en juegos limitados por CPU. Desactivarla reduce la seguridad: decide tú."),
    btn("ajustes", T("Ver")), true, hvciFit.v === "good" ? 75 : 60);
  else if (s.hvci_running === false) item("good", T("Integridad de memoria desactivada"), T("No hay penalización por VBS/HVCI."));
  const plan = (s.power_name || "").toLowerCase();
  const perfPlan = /rendimiento|performance|optimaizer/.test(plan) && !/equilibrado|balanced/.test(plan);
  const planT = T("Plan de energía: {name}", { name: esc(s.power_name || "?") });
  if (s.is_laptop) item("good", planT, T("En portátiles recomendamos 'Mejor rendimiento' solo enchufado (perfil Moderado)."));
  else if (isDualCcdX3d(s)) item(perfPlan ? "warn" : "good", planT, perfPlan ? T("Tu Ryzen X3D rinde más en juegos con el plan Equilibrado: con este no aparca los núcleos sin caché 3D.") : T("Es el plan correcto para tu Ryzen X3D: deja que aparque los núcleos sin caché 3D al jugar."), "", true, 40);
  else if (isCoreUltra(s)) item(perfPlan ? "warn" : "good", planT, perfPlan ? T("Tu Intel Core Ultra coordina mejor sus núcleos P y E con el plan Equilibrado.") : T("Es el plan recomendado para tu Intel Core Ultra."), "", true, 30);
  else item(perfPlan ? "good" : "warn", planT, perfPlan ? T("Plan de alto rendimiento activo: la CPU no baja frecuencias.") : T("Un plan de alto rendimiento evita que la CPU baje frecuencias y aparque núcleos."), perfPlan ? "" : (s.is_admin ? `<button class="btn sm" data-fix="power_ultimate">${T("Activar ahora")}</button>` : btn("perfiles", T("Optimizar"))), true, 50);
  if (s.game_dvr === 1) item("warn", T("Grabación en segundo plano activada"), T("La Game Bar puede estar capturando vídeo mientras juegas."), `<button class="btn sm" data-fix="game_dvr_off">${T("Quitar ahora")}</button>`, true, 20);
  const hagsFit = fit({ id: "hags_on" });
  if (s.hags !== 2 && hagsFit.v === "good") item("warn", T("Programación de GPU por hardware (HAGS) desactivada"),
    hagsFit.v === "good" || hagsFit.v === "low" ? esc(hagsFit.why) : T("Necesaria para DLSS Frame Generation en NVIDIA RTX 40/50 y reduce algo de latencia."),
    s.is_admin ? `<button class="btn sm" data-fix="hags_on">${T("Activar ahora")}</button>` : btn("ajustes", T("Activar")), hagsFit.v !== "low", hagsFit.v === "good" ? 65 : hagsFit.v === "low" ? 5 : 30);
  if (s.rebar?.supported) {
    if (!s.rebar.enabled && !s.is_laptop)
      item("warn", T("Resizable BAR (ReBAR / SAM) desactivado"), T("Tu {gpu} permite que el procesador acceda a toda la memoria de vídeo de una vez: activarlo en la BIOS suele dar entre un 3% y un 12% más de FPS en juegos DirectX 12.", { gpu: esc(s.rebar.gpu) }), btn("bios", T("Ver cómo")), true, 62);
    else if (s.rebar.enabled)
      item("good", T("Resizable BAR activado"), T("El procesador accede directamente a la memoria de tu {gpu}.", { gpu: esc(s.rebar.gpu) }));
  }
  const rs = ramSpeedCheck(s);
  if (rs) item(rs.lvl, rs.t, rs.d, rs.act, true, rs.w);
  if (s.ram_modules === 1) item("warn", T("Un solo módulo de RAM"), T("Con un módulo la RAM funciona en canal simple: en juegos puede costar 10–20% de FPS frente a dos módulos (dual channel)."), "", true, 80);
  const displays = Array.isArray(s.displays) && s.displays.length ? s.displays : (s.refresh_hz ? [{ name: "", hz: s.refresh_hz, max_hz: s.refresh_max, primary: true }] : []);
  const cappedDisp = displays.filter((m) => m.hz && m.max_hz > m.hz + 1);
  if (cappedDisp.length) {
    for (const m of cappedDisp) {
      const label = displays.length > 1 && m.name ? `${esc(m.name)}: ` : "";
      item("bad", label + T("Tu pantalla va a {now} Hz pero admite {max} Hz", { now: m.hz, max: m.max_hz }), T("Windows a veces deja el monitor a 60 Hz tras instalar drivers o cambiar el cable. Súbelo en Pantalla avanzada → Frecuencia de actualización: es la mejora de fluidez que más se nota."), `<button class="btn sm" data-run="display_settings">${T("Cambiar")}</button>`, true, 95);
    }
  } else if (displays.some((m) => m.hz >= 100)) {
    const summary = displays.length > 1 ? displays.map((m) => `${esc(m.name || m.id)}: ${m.hz} Hz`).join(" · ") : T("Tu monitor ya funciona a su frecuencia máxima.");
    item("good", T("Pantalla a {now} Hz", { now: Math.max(...displays.map((m) => m.hz || 0)) }), summary);
  }
  for (const g of driverAges()) {
    if (g.days > 180) item("warn", T("Driver de {gpu} de hace {m} meses", { gpu: g.short, m: Math.round(g.days / 30) }), T("Los drivers nuevos traen mejoras de rendimiento para juegos recientes y corrigen fallos. Descárgalo solo de la web oficial."), `<button class="btn sm" data-url="${g.url}">${T("Descargar")}</button>`, true, 45);
    else item("good", T("Driver de {gpu} reciente", { gpu: g.short }), T("Versión {v}, del {d}.", { v: esc(g.version), d: esc(g.date) }));
  }
  if (s.disk_total && s.disk_free / s.disk_total < 0.12) item("warn", T("Poco espacio libre en el disco"), T("Menos del 12% libre puede causar tirones al cargar."), btn("limpieza", T("Limpiar")), true, 40);
  if (s.disk_type === "HDD") item("warn", T("Windows está en un disco duro mecánico"), T("Un SSD es la mejora que más se nota en tiempos de carga y tirones."), "", true, 55);
  const ORDER = { bad: 0, warn: 1, good: 2 };
  d.sort((a, b) => ORDER[a.lvl] - ORDER[b.lvl] || b.w - a.w);
  $("#diag").innerHTML = d.map((x) => x.html).join("");
  stagger($("#diag"));
  stagger($("#hw"));
  state.diagIssues = issues;

  renderFoot();
  renderQuickAccess();
  $("#pill-admin").className = "pill " + (s.is_admin ? "on" : "off");
  $("#pill-admin").textContent = s.is_admin ? "Admin" : T("Sin admin");
  $("#pill-admin").title = s.is_admin ? T("Optimaizer tiene permisos de administrador") : T("Ábrelo como administrador para aplicar ajustes");
}

/** Gráficas con la antigüedad de su driver y la web oficial para actualizarlo.
 *  Si hay gráfica dedicada (p. ej. RTX 5060 Ti + iGPU AMD Radeon), en el Panel solo se comprueba la dedicada. */
function driverAges(onlyDedicated = true) {
  const VENDORS = [
    [/nvidia/i, "NVIDIA", LANG === "es" ? "https://www.nvidia.com/es-es/drivers/" : "https://www.nvidia.com/en-us/drivers/"],
    [/radeon/i, "AMD Radeon", LANG === "es" ? "https://www.amd.com/es/support/download/drivers.html" : "https://www.amd.com/en/support/download/drivers.html"],
    [/intel.*(arc|iris|uhd)/i, "Intel", "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html"],
  ];
  const { dedicated } = gpuInfo(state.sys);
  return (state.sys?.gpu_drivers || []).flatMap((g) => {
    if (onlyDedicated && dedicated.length > 0 && !dedicated.includes(g.name)) return [];
    const v = VENDORS.find(([re]) => re.test(g.name || ""));
    if (!v || !g.date) return [];
    return [{ name: g.name, short: v[1], url: v[2], date: g.date, version: g.version, days: (Date.now() - Date.parse(g.date)) / 864e5 }];
  });
}

/** Puntuación 0–100: ajustes del perfil recomendado ya activos (70%) + diagnóstico sin avisos (30%). */
function renderScore() {
  if (!state.catalog || !state.sys) return;
  const list = profileTweaks(recommendedLevel());
  const on = list.filter((t) => state.status[t.id]?.state === "on").length;
  const total = state.catalog.tweaks.filter((t) => state.status[t.id]?.state === "on").length;
  const diagPart = Math.max(0, 1 - state.diagIssues / 6);
  const score = Math.round(70 * (list.length ? on / list.length : 1) + 30 * diagPart);
  const color = score >= 85 ? "var(--acc)" : score >= 60 ? "var(--warn)" : "var(--bad)";
  $("#score").style.setProperty("--sc", color);
  const ticks = $$("#score-ticks line"), lit = Math.round((score / 100) * ticks.length);
  ticks.forEach((t, i) => setTimeout(() => t.classList.toggle("on", i < lit), 300 + i * 18));
  countUp($("#score-num"), score);
  try {
    const k = "optimaizer.firstScore";
    let first = +(localStorage.getItem(k) || 0);
    if (!first || score < first) { first = score; localStorage.setItem(k, String(score)); }
    let badge = $("#score-delta");
    if (score >= first + 4) {
      if (!badge) { badge = document.createElement("span"); badge.id = "score-delta"; badge.className = "badge safe"; $(".hero-actions")?.appendChild(badge); }
      badge.textContent = T("Antes {a} → Ahora {b}", { a: first, b: score });
    } else if (badge) badge.remove();
  } catch {}
  const [grade, title, lead] =
    score >= 85 ? [T("Nivel PRO"), T("Tu PC está <em>a tope</em>"), T("Ya tienes casi todo optimizado. Revisa los avisos de abajo: lo que queda suele estar en la BIOS o en la seguridad.")]
    : score >= 60 ? [T("Buen nivel"), T("Tu PC puede dar <em>más</em>"), T("Te faltan {n} ajustes del perfil recomendado. Un clic y listo.", { n: list.length - on })]
    : [T("Sin optimizar"), T("Tu PC está <em>frenado</em>"), T("Hay {n} ajustes recomendados sin aplicar y {i} avisos. Pulsa Optimizar ahora.", { n: list.length - on, i: state.diagIssues })];
  $("#score-grade").textContent = grade;
  $("#hero-title").innerHTML = title;
  $("#hero-lead").textContent = lead;
  $("#m-on").textContent = `${total}/${state.catalog.tweaks.length}`;
  $("#m-issues").textContent = state.diagIssues;
}

function countUp(el, to) {
  const from = +el.dataset.v || 0, t0 = performance.now(), dur = 1100;
  el.dataset.v = to;
  if (!motionOK()) { el.textContent = Math.round(to); return; }
  const step = (t) => {
    const k = Math.min(1, (t - t0) / dur), e = 1 - Math.pow(1 - k, 3);
    el.textContent = Math.round(from + (to - from) * e);
    if (k < 1) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

// ───────────────────────── limpieza ─────────────────────────
let scanning = null; // el análisis de arranque y el de abrir Limpieza no se duplican
function scan() {
  $("#clean-list").innerHTML = loading(T("Analizando tu disco…"));
  $("#scan-btn").disabled = true;
  scanning ||= (async () => {
    try {
      state.scan = await invoke("scan_junk");
      renderClean();
      if (!$("#profile-preview").classList.contains("hidden") && state.selectedProfile) renderProfileSummary(state.selectedProfile);
    } catch (e) {
      $("#clean-list").innerHTML = `<div class="card muted">${T("No se pudo analizar el disco: {e}", { e: esc(String(e)) })}</div>`;
    } finally { $("#scan-btn").disabled = false; scanning = null; }
  })();
  return scanning;
}
function renderClean(results = {}) {
  const max = Math.max(1, ...state.scan.map((c) => c.bytes));
  const admin = !!state.sys?.is_admin;
  $("#clean-list").innerHTML = state.scan.map((c) => {
    const r = results[c.id];
    const notes = [];
    if (c.admin && !admin) notes.push(`<div class="warning">${warnIcon}${T("Carpeta del sistema: sin administrador solo se ve y se limpia una parte.")}</div>`);
    if ((c.running || []).length) notes.push(`<div class="warning">${warnIcon}${T(c.running.length > 1 ? "{apps} están abiertos: ciérralos antes para limpiar todo." : "{apps} está abierto: ciérralo antes para limpiar todo.", { apps: esc(c.running.join(", ")) })}</div>`);
    if (r) notes.push(r.note
      ? `<div class="result part">${icon("warn")}${T("Liberado {freed} · quedan {left}.", { freed: fmtBytes(r.freed), left: fmtBytes(r.remaining) })} ${esc(r.note)}</div>`
      : `<div class="result ok">${icon("check")}${T("Liberado {freed}. Limpio.", { freed: fmtBytes(r.freed) })}</div>`);
    return `<label class="tw">
      <input type="checkbox" class="cl-item" value="${c.id}" ${c.level >= 1 && c.bytes > 0 ? "checked" : ""} style="margin-top:3px" />
      <div><div class="name">${esc(c.name)}</div><div class="desc">${esc(c.description)}</div>${notes.join("")}</div>
      <div class="side"><div class="size">${fmtBytes(c.bytes)}</div><div class="sizebar"><div style="transform:scaleX(${c.bytes / max})"></div></div><span class="muted small">${T("{n} archivos", { n: c.files.toLocaleString(LOCALE) })}</span></div>
    </label>`;
  }).join("");
  stagger($("#clean-list"));
  $$(".cl-item").forEach((i) => i.addEventListener("change", updateCleanTotal));
  updateCleanTotal();
  $("#m-junk").textContent = fmtBytes(state.scan.reduce((a, c) => a + c.bytes, 0));
}
function updateCleanTotal() {
  const sel = $$(".cl-item:checked").map((i) => i.value);
  const total = state.scan.filter((c) => sel.includes(c.id)).reduce((a, c) => a + c.bytes, 0);
  $("#clean-total").textContent = fmtBytes(total);
  $("#clean-btn").disabled = !sel.length;
}
$("#scan-btn").addEventListener("click", scan);
$("#clean-btn").addEventListener("click", async () => {
  const ids = $$(".cl-item:checked").map((i) => i.value);
  if (ids.includes("recycle") && !(await ask(T("Vaciar papelera"), T("Se vaciará la papelera de reciclaje. No se puede deshacer."), T("Vaciar"), true))) return;
  if (ids.includes("shaders") && !(await ask(T("Borrar caché de shaders"), T("Úsalo solo si un juego tiene fallos visuales o tirones tras cambiar de driver. En la primera partida después de borrarla habrá tirones breves mientras la gráfica recompila los shaders."), T("Borrar igualmente"), true))) return;
  $("#clean-btn").disabled = true;
  $("#clean-total").textContent = T("Limpiando…");
  $("#clean-list").insertAdjacentHTML("afterbegin", loading(T("Limpiando… los archivos en uso se saltan solos.")));
  const taskId = taskBegin(T("Limpiar elementos seleccionados"), 1);
  const step = taskStepStart(taskId, T("Eliminar archivos y cachés"));
  try {
    const res = await invoke("clean_junk", { ids });
    const freed = res.reduce((a, r) => a + r.freed, 0);
    const left = res.reduce((a, r) => a + (r.remaining || 0), 0);
    taskStepFinish(taskId, step, left > 0 ? "warning" : "done");
    taskFinish(taskId, left > 0 ? "partial" : "done");
    toast(T("Liberado: {size}", { size: fmtBytes(freed) }) + (left > 1048576 ? T(" · {size} estaban en uso (mira el detalle)", { size: fmtBytes(left) }) : ""));
    state.scan = await invoke("scan_junk");
    renderClean(Object.fromEntries(res.map((r) => [r.id, r])));
  } catch (e) {
    taskStepFinish(taskId, step, "error");
    taskFinish(taskId, "error");
    toast(String(e), true);
    renderClean();
  } finally {
    updateCleanTotal();
  }
});

// ───────────────────────── inicio de Windows ─────────────────────────
let startupItems = null;
const pendingSt = new Map(); // id → arrancar (true) o no (false), sin aplicar todavía
async function loadStartup(quiet = false) {
  if (!quiet || !startupItems) $("#startup-list").innerHTML = loading(T("Leyendo programas de inicio…"));
  try {
    startupItems = await invoke("list_startup");
    renderStartup();
  } catch (e) {
    $("#startup-list").innerHTML = `<p class="muted">${esc(String(e))}</p>`;
  }
}
function startupKind(i) {
  const s = `${i.name || ""} ${i.command || ""}`;
  if (/vgtray|vanguard|faceit|securityhealth|rtkaud|ravbg64|waves|nahimic|syntpenh|igfx/i.test(s))
    return { type: "protected", bad: true, tag: T("No desactivar"), why: T("Parece relacionado con un antitrampas, un controlador o Seguridad de Windows. Si no reconoces la entrada, no la desactives: podría afectar juegos, sonido o protecciones.") };
  if (/lghub|razer|synapse|icue|steelseries|rawaccel|wooting/i.test(s))
    return { type: "peripheral", bad: false, tag: T("Periféricos"), why: T("Puede controlar DPI, macros, iluminación o sonido. Si lo desactivas, quizá debas abrir la utilidad para recuperar esas funciones.") };
  if (/discord|spotify|steam|epicgameslauncher|epic games|battle\.net|battlenet|ea app|ubisoft connect|obs studio/i.test(s))
    return { type: "optional", bad: false, tag: T("Inicio opcional"), why: T("Solo se iniciará cuando abras esta aplicación. Desactivarlo del inicio no la desinstala ni impide abrirla manualmente.") };
  return { type: "review", bad: false, tag: T("Revisar"), why: T("Optimaizer no identifica esta entrada con suficiente certeza. Comprueba qué programa es antes de cambiar su inicio.") };
}
function renderStartup() {
  const all = startupItems || [], on = all.filter((i) => i.enabled).length;
  const types = all.map(startupKind);
  const count = (type) => types.filter((k) => k.type === type).length;
  $("#startup-summary").innerHTML = `<div class="startup-summary-grid">
    <div><b>${count("protected")}</b><span>${T("Antitrampas, drivers y seguridad")}</span></div>
    <div><b>${count("peripheral")}</b><span>${T("Utilidades de periféricos")}</span></div>
    <div><b>${count("optional")}</b><span>${T("Apps opcionales")}</span></div>
    <div><b>${count("review")}</b><span>${T("Por identificar")}</span></div>
  </div><p class="muted small">${T("La categoría se estima por nombre y comando; no mide el tiempo de arranque ni predice FPS. Revisa cada entrada antes de cambiarla.")}</p>`;
  filterBar($("#st-filter"), "st", [["all", T("Todos"), all.length], ["on", T("Arrancan con Windows"), on], ["off", T("Desactivados"), all.length - on]], renderStartup);
  const items = all.filter((i) => filters.st === "all" || (filters.st === "on") === !!i.enabled);
  $("#startup-list").innerHTML = items.length ? items.map((i) => {
    const k = startupKind(i);
    return `
    <div class="tw ${i.enabled ? "on" : ""} ${pendingSt.has(i.id) ? "pending" : ""}">
      <label class="switch"><input type="checkbox" data-st="${esc(i.id)}" ${(pendingSt.has(i.id) ? pendingSt.get(i.id) : i.enabled) ? "checked" : ""} /><span></span></label>
      <div><div class="name">${esc(i.name)} <span class="badge ${k.bad ? "care" : ""}">${k.tag}</span></div><div class="desc" style="word-break:break-all">${esc(i.command)}</div>
        <div class="${k.bad || k.type === "review" ? "warning" : "desc"}">${k.bad ? warnIcon : ""}${esc(k.why)}</div>
        <div class="meta"><span class="badge">${esc(i.source)}</span><span class="badge">${esc(i.scope)}</span></div></div>
      <div class="muted small">${i.enabled ? T("Arranca con Windows") : T("Desactivado")}</div>
    </div>`;
  }).join("") : `<p class="muted">${all.length ? T("No hay programas con este filtro.") : T("No hay programas de inicio.")}</p>`;
  stagger($("#startup-list"));
  // Los interruptores solo marcan el cambio: se aplica con el botón.
  $$("[data-st]").forEach((inp) => inp.addEventListener("change", async () => {
    const it = all.find((x) => x.id === inp.dataset.st);
    if (!it) return;
    if (state.busy) { inp.checked = !inp.checked; return toast(T("Espera a que termine lo que está en marcha."), true); }
    const k = startupKind(it);
    if (!inp.checked && k?.bad && !(await ask(T("¿Desactivar {name} del inicio?", { name: it.name }), k.why, T("Desactivar igualmente"), true))) {
      inp.checked = true;
      return;
    }
    if (inp.checked === !!it.enabled) pendingSt.delete(it.id); else pendingSt.set(it.id, inp.checked);
    inp.closest(".tw")?.classList.toggle("pending", pendingSt.has(it.id));
    renderStPending();
  }));
  renderStPending();
}
function renderStPending() {
  const v = [...pendingSt.values()];
  pendingBar($("#st-pending"), v.filter(Boolean).length, v.filter((x) => !x).length, applyPendingStartup, () => { pendingSt.clear(); renderStartup(); });
}
function applyPendingStartup() {
  if (state.busy || !pendingSt.size) return;
  return exclusive(applyPendingStartupNow);
}
async function applyPendingStartupNow() {
  const bar = $("#st-pending");
  bar.querySelectorAll("button").forEach((b) => (b.disabled = true));
  const todo = [...pendingSt.entries()];
  const taskId = taskBegin(T("Cambiar programas de inicio"), todo.length);
  let okN = 0;
  const failed = [];
  for (const [id, enabled] of todo) {
    const name = (startupItems || []).find((x) => x.id === id)?.name || id;
    const step = taskStepStart(taskId, name);
    try { await invoke("set_startup", { id, enabled }); okN++; taskStepFinish(taskId, step, "done"); }
    catch (e) { failed.push([name, String(e)]); taskStepFinish(taskId, step, "error"); }
  }
  pendingSt.clear();
  await loadStartup(true).catch(() => {});
  taskFinish(taskId, failed.length ? (okN ? "partial" : "error") : "done");
  if (failed.length) showResult(T("Aplicar cambios"), { level: "warn", summary: T("{ok} aplicados, {f} no se pudieron aplicar", { ok: okN, f: failed.length }), rows: failed, note: "" });
  else toast(T(okN === 1 ? "{n} cambio aplicado" : "{n} cambios aplicados", { n: okN }));
}
$("#startup-refresh").addEventListener("click", () => loadStartup());

// ───────────────────────── modo partida ─────────────────────────
async function loadGame() {
  loadInstalledGames();
  loadProcs();
  loadPersistent();
  loadGpuPrefs();
  loadAutoGame();
}

async function loadInstalledGames() {
  const box = $("#inst-list");
  if (!box) return;
  if (!box.querySelector(".proc")) box.innerHTML = loading(T("Buscando tus juegos instalados…"));
  let games = [], fpsHistory = [];
  try { games = await installedGames(); }
  catch (e) { box.innerHTML = `<p class="muted">${esc(String(e))}</p>`; return; }
  try { fpsHistory = (await invoke("fps_game_status")).history || []; } catch {}
  box.innerHTML = games.length ? games.map((g) => {
    const ready = !!g.managed;
    const key = gamePathKey(g);
    const historyAll = fpsHistory.filter((r) => [g.exe, g.detectedExe].some((exe) => exe && r.exe?.toLowerCase() === exe.toLowerCase())).sort((a, b) => a.at - b.at);
    const history = historyAll.slice(-5).reverse();
    const compare = historyAll.length > 1 ? [historyAll.at(-2), historyAll.at(-1)].map((r) => r) : null;
    const contextChanged = (a, b) => !a.context?.trim() || !b.context?.trim() || a.context.trim().toLocaleLowerCase() !== b.context.trim().toLocaleLowerCase();
    const delta = (before, after, lowerBetter = false) => {
      if (!Number.isFinite(before) || !Number.isFinite(after) || before <= 0) return `<span class="muted">—</span>`;
      const pct = (after - before) / Math.max(1, before);
      const cls = Math.abs(pct) <= .05 ? "same" : (lowerBetter ? pct < 0 : pct > 0) ? "better" : "worse";
      return `<span class="${cls}">${Math.abs(pct) <= .05 ? "≈" : (pct > 0 ? "+" : "−") + fmtNum(Math.abs(pct) * 100, 0) + "%"}</span>`;
    };
    const gameMeasurements = history.length
      ? `<div class="game-measurements"><b>${T("Últimas mediciones")}</b><div class="game-measurement-head"><span>${T("Fecha")}</span><span>${T("Media")}</span><span>${T("1% bajo")}</span><span>${T("Frametime P95")}</span><span>${T("Contexto")}</span></div>${history.map((r) => `<div><span>${new Date(r.at * 1000).toLocaleDateString(LOCALE)}</span><span>${fmtNum(r.avg_fps, 0)} FPS</span><span>${fmtNum(r.low1_fps, 0)} FPS</span><span>${r.frametime_p95_ms > 0 ? `${fmtNum(r.frametime_p95_ms, 1)} ms` : "—"}</span><span title="${esc(r.context || T("Contexto no registrado"))}">${esc(r.context || T("Contexto no registrado"))}</span></div>`).join("")}</div>
        ${compare ? `<p class="game-comparison"><b>${T("Cambio frente a la medición anterior")}</b> · ${T("Media")}: ${delta(compare[0].avg_fps, compare[1].avg_fps)} · ${T("1% bajo")}: ${delta(compare[0].low1_fps, compare[1].low1_fps)} · ${T("Frametime P95")}: ${delta(compare[0].frametime_p95_ms, compare[1].frametime_p95_ms, true)}${contextChanged(compare[0], compare[1]) ? `<br><span class="warning-text">${T("Los contextos son distintos; esta comparación no es directa.")}</span>` : ""}</p>` : ""}
        <p class="muted small">${T("Para comparar, mide la misma escena con la misma calidad gráfica. La ruta editable no cambia mediciones ya guardadas.")}</p><button class="btn sm" data-game-measure="${esc(g.exe)}">${T("Medir de nuevo")}</button>`
      : `<p class="muted small">${T("Aún no hay mediciones para este ejecutable.")} <button class="btn link sm" data-game-measure="${esc(g.exe)}">${T("Medir este juego")}</button></p>`;
    return `<div class="proc">
      <div class="pic">${esc((g.name || "?")[0])}</div>
      <div style="min-width:0"><div class="pn">${esc(g.name)} <span class="badge">${esc(g.source)}</span></div><div class="pt">${esc(g.exe)}</div></div>
      <span class="badge ${ready ? "safe" : ""}">${ready ? T("Preparado") : g.gpu ? T("GPU dedicada") : g.priority ? T("Prioridad activa") : T("Sin configurar")}</span>
      <div class="row gap">
        <button class="btn sm" data-game-sheet="${esc(key)}">${T("Ficha")}</button>
        <button class="btn sm ${ready ? "ghost" : "primary"}" data-inst-exe="${esc(g.exe)}" data-inst-path="${esc(g.path)}" data-inst-on="${ready ? "0" : "1"}">${ready ? T("Quitar") : T("Preparar juego")}</button>
      </div>
      <div class="game-sheet hidden" data-game-card="${esc(key)}">
        <div class="game-sheet-head"><b>${T("Ficha de {name}", { name: esc(g.name) })}</b><span class="muted small">${T("Preferencias para el próximo inicio")}</span></div>
        <div class="game-path-label"><span>${T("Ruta del ejecutable (.exe)")}</span><div class="game-path-edit"><input class="input" data-game-path aria-label="${T("Ruta del ejecutable (.exe)")}" value="${esc(g.path)}" spellcheck="false" /><button class="btn sm primary" data-game-path-save="${esc(key)}">${T("Guardar ruta")}</button></div></div>
        ${g.path.toLowerCase() !== g.detectedPath.toLowerCase() ? `<p class="muted small">${T("La ruta detectada era {path}. Las preferencias que hayas aplicado allí siguen vinculadas al ejecutable anterior.", { path: esc(g.detectedPath) })}</p>` : ""}
        <div class="game-sheet-actions"><button class="btn sm" data-game-gpu="${esc(g.path)}" data-game-on="${g.gpu ? "1" : "0"}">${g.gpu ? T("Quitar GPU dedicada") : T("Usar GPU dedicada")}</button><button class="btn sm" data-game-priority="${esc(g.exe)}" data-game-on="${g.priority ? "1" : "0"}">${g.priority ? T("Quitar prioridad alta") : T("Prioridad alta permanente")}</button><span class="muted small">${T("GPU: {gpu} · Prioridad: {priority}", { gpu: g.gpu ? T("dedicada") : T("predeterminada"), priority: g.priority ? T("alta") : T("normal") })}</span></div>
        ${gameMeasurements}
      </div>
    </div>`;
  }).join("") : `<p class="muted">${T("No encontramos juegos instalados en las carpetas habituales de Steam, Epic, Riot, Xbox o Battle.net. Si tu juego está en otra ruta, ábrelo y aparecerá abajo en «Programas abiertos».")}</p>`;
  stagger(box);
  $$('[data-game-sheet]', box).forEach((b) => b.addEventListener("click", () => {
    const card = box.querySelector(`[data-game-card="${CSS.escape(b.dataset.gameSheet)}"]`);
    card?.classList.toggle("hidden");
    b.textContent = card?.classList.contains("hidden") ? T("Ficha") : T("Cerrar ficha");
    const game = games.find((g) => gamePathKey(g) === b.dataset.gameSheet);
    if (card && game && !card.querySelector(".saved-game-profiles")) renderSavedGameProfiles(card, game);
  }));
  $$('[data-game-path-save]', box).forEach((b) => b.addEventListener("click", () => {
    const path = (b.closest(".game-sheet")?.querySelector("[data-game-path]")?.value.trim() || "").replace(/\//g, "\\");
    const absolute = /^[a-z]:[\\/]/i.test(path) || /^\\\\[^\\]/.test(path);
    if (!absolute || !/\.exe$/i.test(path)) { toast(T("Escribe una ruta completa de Windows que termine en .exe."), true); return; }
    const overrides = gamePathOverrides();
    overrides[b.dataset.gamePathSave] = path;
    try { localStorage.setItem(GAME_PATH_OVERRIDES_KEY, JSON.stringify(overrides)); }
    catch { toast(T("No se pudo guardar la ruta en este equipo."), true); return; }
    installedGamesPromise = null;
    toast(T("Ruta guardada. Las preferencias del sistema no se han cambiado."));
    loadInstalledGames();
  }));
  $$('[data-game-measure]', box).forEach((b) => b.addEventListener("click", async () => {
    try {
      await go("mediciones");
      await loadFpsGame();
      const exe = b.dataset.gameMeasure, select = $("#fpsg-exe"), other = $("#fpsg-other");
      if (!select) { toast(T("Ya hay una medición en curso; termínala antes de preparar otra."), true); return; }
      if ([...select.options].some((o) => o.value.toLowerCase() === exe.toLowerCase())) select.value = exe;
      else { select.value = "__otro"; other.hidden = false; other.value = exe; }
      $("#fpsg-context")?.focus();
    }
    catch (e) { toast(String(e), true); }
  }));
  $$('[data-game-gpu]', box).forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_gpu_preference", { path: b.dataset.gameGpu, high: b.dataset.gameOn !== "1" }); installedGamesPromise = null; loadInstalledGames(); loadGpuPrefs(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
  $$('[data-game-priority]', box).forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_persistent_priority", { exe: b.dataset.gamePriority, enabled: b.dataset.gameOn !== "1" }); installedGamesPromise = null; loadInstalledGames(); loadPersistent(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
  $$("[data-inst-exe]", box).forEach((b) => b.addEventListener("click", async () => {
    const on = b.dataset.instOn === "1";
    b.disabled = true;
    try {
      const result = await invoke("prepare_game", { path: b.dataset.instPath, exe: b.dataset.instExe, enabled: on });
      showResult(T("Preparar juego"), { level: result.ok ? "ok" : "warn", summary: result.ok ? T("Preparado") : T("Configuración parcial"), rows: result.rows, note: "" });
    } catch (e) { toast(String(e), true); }
    finally { b.disabled = false; loadInstalledGames(); loadPersistent(); loadGpuPrefs(); loadAutoGame(); }
  }));
}
$("#inst-refresh")?.addEventListener("click", () => { installedGamesPromise = null; loadInstalledGames(); });
/** Tras activar o apagar el Modo Partida la RAM cambia: si su vista está abierta, se repinta. */
function updateRam() {
  if ($("#view-ram")?.classList.contains("active")) renderRamStatus();
}

// ───────────────────────── RAM ─────────────────────────
/** Velocidad de la RAM frente a la de sus módulos (XMP/EXPO). La usan el Panel y la vista RAM. */
/** Intel de 6.ª a 10.ª generación en placas B/H: la plataforma limita la RAM aunque XMP esté activo. Devuelve el tope (MT/s) o 0. */
function intelRamCap(cpu = "", board = "") {
  const m = cpu.match(/i([3579])-(\d{4,5})/i);
  if (!m || !/\b[BH]\d{3}/i.test(board) || /\b[ZXW]\d{3}/i.test(board)) return 0;
  const gen = m[2].length === 5 ? +m[2].slice(0, 2) : +m[2][0];
  if (gen === 6 || gen === 7) return gen === 6 ? 2133 : 2400;
  if (gen === 8 || gen === 9) return 2666;
  if (gen === 10) return +m[1] >= 7 ? 2933 : 2666;
  return 0;
}
function ramSpeedCheck(s) {
  const cap = intelRamCap(s.cpu, state.bios?.board);
  if (cap && s.ram_configured && s.ram_configured >= cap - 50 && (!s.ram_rated || s.ram_rated > s.ram_configured))
    return { lvl: "good", t: T("RAM a {now} MT/s: el máximo de tu placa", { now: s.ram_configured }), d: T("Tu procesador y tu placa (chipset B o H) limitan la RAM a {cap} MT/s aunque el módulo sea más rápido. No hay nada que activar.", { cap }) };
  // Portátiles: la velocidad la fija el fabricante (sin perfil XMP/EXPO en la BIOS). Avisar ahí sería falso.
  if (s.is_laptop) return s.ram_configured ? { lvl: "good", t: T("RAM a {now} MT/s", { now: s.ram_configured }), d: T("En portátiles la velocidad de la RAM la fija el fabricante: no hay XMP/EXPO que activar.") } : null;
  const JEDEC = [2133, 2400, 2666, 4800];
  const how = `<button class="btn sm" data-go="bios">${T("Ver cómo")}</button>`;
  if (s.ram_rated && s.ram_configured && s.ram_configured < s.ram_rated - 100)
    return { lvl: "bad", w: 90, act: how, t: T("Tu RAM es de {rated} MT/s pero funciona a {now}", { rated: s.ram_rated, now: s.ram_configured }), d: T("XMP/EXPO está apagado: estás perdiendo un {pct}% de velocidad de memoria. Te explicamos cómo activarlo en tu placa.", { pct: Math.round((1 - s.ram_configured / s.ram_rated) * 100) }) };
  if (s.ram_rated && s.ram_configured) return { lvl: "good", t: T("RAM a su velocidad real ({now} MT/s)", { now: s.ram_configured }), d: T("XMP/EXPO activo.") };
  if (s.ram_speed && s.ram_configured && s.ram_configured < s.ram_speed - 100)
    return { lvl: "bad", w: 90, act: how, t: T("Tu RAM va a {now} MHz pero soporta {max} MHz", { now: s.ram_configured, max: s.ram_speed }), d: T("Activa XMP / EXPO / DOCP en la BIOS. Suele dar más FPS que cualquier ajuste de Windows.") };
  if (JEDEC.includes(s.ram_configured))
    return { lvl: "warn", w: 70, act: how, t: T("RAM a {now} MHz: probablemente sin XMP/EXPO", { now: s.ram_configured }), d: T("{now} MHz es la velocidad base estándar. Si tus módulos son más rápidos (p. ej. DDR5-6000 o DDR4-3200), activa XMP/EXPO en la BIOS: suele dar más FPS que cualquier ajuste de Windows.", { now: s.ram_configured }) };
  if (s.ram_configured) return { lvl: "good", t: T("RAM a {now} MHz", { now: s.ram_configured }), d: T("Velocidad por encima de la base: XMP/EXPO parece activo.") };
  return null;
}
function loadRam() {
  renderRamStatus();
  loadRamTop();
  renderRamSpeed();
}
async function renderRamStatus() {
  let m;
  try { m = await invoke("ram_status"); } catch { return; }
  const used = m.total - m.avail, lists = m.standby != null;
  const stat = (k, v, sub) => `<div><div class="k">${k}</div><div class="v">${v}</div><div class="s">${sub}</div></div>`;
  $("#ram-stats").innerHTML = stat(T("En uso"), fmtBytes(used), T("{pct}% de {total}", { pct: m.load, total: fmtBytes(m.total) }))
    + stat(T("En espera"), lists ? fmtBytes(m.standby) : "–", lists ? T("Caché que Windows suelta al instante si hace falta") : T("Se ve con permisos de administrador"))
    + stat(T("Libre"), fmtBytes(lists ? m.free : m.avail), lists ? T("Sin usar de verdad") : T("Disponible (incluye la que está en espera)"));
  const parts = lists
    ? [["u", used - (m.modified || 0), T("En uso")], ["m", m.modified || 0, T("Modificada")], ["sb", m.standby, T("En espera")], ["f", m.free, T("Libre")]]
    : [["u", used, T("En uso")], ["f", m.avail, T("Disponible")]];
  $("#ram-split").innerHTML = parts.map(([c, v]) => `<div class="${c}" style="flex-grow:${Math.max(0, v)}"></div>`).join("");
  $("#ram-legend").innerHTML = parts.map(([c, v, n]) => `<span class="${c}">${n} · ${fmtBytes(Math.max(0, v))}</span>`).join("");
  $("#ram-auto").checked = !!m.auto;
  $("#ram-auto").disabled = !lists;
  $("#ram-purge-info").textContent = m.purges
    ? T("Liberada {n} veces en esta sesión · la última, {size}", { n: m.purges, size: fmtBytes(m.last_freed) })
    : lists && m.free < 1024 ** 3 && m.standby > 1024 ** 3 ? T("Te queda poca RAM libre: liberarla puede ayudar.") : "";
  const autoRule = T("Con el Modo Partida activo, si quedan menos de 300 MB libres y hay más de 2 GB en espera, vacía solo la caché de baja prioridad (sin tocar los archivos activos del juego). Como mucho cada 5 minutos.");
  $("#ram-auto-txt").textContent = !lists ? T("Necesita permisos de administrador para leer la RAM en espera.")
    : m.auto && m.game ? T("Vigilando: el Modo Partida está activo.") + " " + autoRule
    : autoRule;
}
async function loadRamTop() {
  if (!$("#ram-top .proc")) $("#ram-top").innerHTML = loading(T("Mirando qué usa tu RAM…"));
  let list = [];
  try { list = await invoke("ram_top"); } catch {}
  const MB = 1024 * 1024;
  $("#ram-top").innerHTML = list.length ? list.map((p) => `
    <div class="proc">
      <div class="pic">${esc((p.name || "?")[0])}</div>
      <div style="min-width:0"><div class="pn">${esc(p.desc || p.name)}</div><div class="pt">${esc(p.title || (p.desc ? p.name + ".exe" : ""))}</div></div>
      <span class="badge">${fmtBytes(p.mb * MB)}${p.count > 1 ? " · " + T("{n} procesos", { n: p.count }) : ""}</span>
      <div class="row gap">${p.closable ? `<button class="btn sm danger" data-ramclose="${esc(p.name)}" data-label="${esc(p.desc || p.name)}">${T("Cerrar")}</button>` : `<span class="muted small">${T("En segundo plano")}</span>`}</div>
    </div>`).join("") : `<p class="muted">${T("No se pudo leer la lista de programas.")}</p>`;
  stagger($("#ram-top"));
}
function renderRamSpeed() {
  const s = state.sys || {}, r = ramSpeedCheck(s);
  const modules = s.ram_modules ? T("{n} módulos · {total}", { n: s.ram_modules, total: fmtBytes(s.ram_total) }) : fmtBytes(s.ram_total);
  $("#ram-speed").innerHTML = r
    ? `<div class="diag ${r.lvl}"><span class="tag">${{ good: "OK", warn: T("Mejorable"), bad: T("Crítico") }[r.lvl]}</span><div><div class="t">${esc(r.t)}</div><div class="d">${esc(r.d)} · ${esc(modules)}</div></div><div>${r.act || ""}</div></div>`
    : `<p class="muted">${T("Windows no informa de la velocidad de tu RAM.")}</p>`;
}
$("#ram-refresh").addEventListener("click", loadRam);
$("#ram-auto").addEventListener("change", async (e) => {
  try {
    await invoke("ram_auto_set", { on: e.target.checked });
    toast(e.target.checked ? T("La RAM en espera se liberará sola mientras juegas, si te queda poca.") : T("Liberación automática desactivada."));
  } catch (err) { e.target.checked = !e.target.checked; toast(String(err), true); }
  renderRamStatus();
});
$("#ram-top").addEventListener("click", async (e) => {
  const b = e.target.closest("[data-ramclose]");
  if (!b) return;
  if (!(await ask(T("¿Cerrar {name}?", { name: b.dataset.label }), T("Se le pide que se cierre, como al pulsar la X: si tienes algo sin guardar, te lo preguntará."), T("Cerrar"), true))) return;
  b.disabled = true;
  try { await invoke("ram_close", { name: b.dataset.ramclose }); toast(T("{name} cerrado", { name: b.dataset.label })); }
  catch (err) { toast(String(err), true); }
  setTimeout(() => { loadRamTop(); renderRamStatus(); }, 1500);
});
// En vivo mientras la vista está abierta.
let tickingRam = false;
setInterval(async () => {
  if (tickingRam || document.hidden || state.hidden || !$("#view-ram")?.classList.contains("active")) return;
  tickingRam = true;
  try { await renderRamStatus(); } finally { tickingRam = false; }
}, 3000);
async function loadProcs() {
  if (!$("#proc-list .proc")) $("#proc-list").innerHTML = loading(T("Buscando ventanas abiertas…"));
  let procs;
  try { procs = await invoke("list_game_processes"); }
  catch (e) { $("#proc-list").innerHTML = `<p class="muted">${esc(String(e))}</p>`; return; }
  // El juego elegido ya no está abierto: no se debe activar el Modo Partida sobre un PID viejo.
  if (state.selectedPid && !procs.some((p) => p.Id === state.selectedPid) && !state.gameActive) {
    state.selectedPid = null;
    $("#gm-state").textContent = "";
  }
  $("#proc-list").innerHTML = procs.map((p) => `
    <div class="proc ${state.selectedPid === p.Id ? "selected" : ""}" data-pid="${p.Id}" role="button" aria-pressed="${state.selectedPid === p.Id}" tabindex="0">
      <div class="pic">${esc((p.ProcessName || "?")[0])}</div>
      <div style="min-width:0"><div class="pn">${esc(p.ProcessName)}</div><div class="pt">${esc(p.MainWindowTitle)}</div></div>
      <span class="badge">${p.MemMB} MB · ${esc(p.Priority || "?")}</span>
      <div class="row gap">
        <button class="btn sm" data-persist="${esc(p.ProcessName)}.exe" title="${T("Prioridad alta cada vez que se abra")}">${icon("star")} ${T("Siempre alta")}</button>
        ${p.Path ? `<button class="btn sm" data-gpu="${esc(p.Path)}" title="${T("Usar siempre la tarjeta gráfica potente")}">${T("GPU dedicada")}</button>` : ""}
        <button class="btn sm danger" data-kill="${p.Id}">${T("Cerrar")}</button>
      </div>
    </div>`).join("") || `<p class="muted">${T("No hay ventanas abiertas.")}</p>`;
  const pl = $("#proc-list"); // solo las filas de juegos (antes también cogía las de la pestaña RAM)
  $$(".proc", pl).forEach((el) => el.addEventListener("click", (e) => {
    if (e.target.closest("button")) return;
    state.selectedPid = +el.dataset.pid;
    $$(".proc", pl).forEach((x) => { const selected = x === el; x.classList.toggle("selected", selected); x.setAttribute("aria-pressed", String(selected)); });
    $("#gm-state").textContent = T("Juego seleccionado: {name}", { name: $(".pn", el).textContent });
  }));
  $$("[data-kill]", pl).forEach((b) => b.addEventListener("click", async () => {
    if (!(await ask(T("Cerrar programa"), T("Se cerrará este programa. Perderás lo que no hayas guardado."), T("Cerrar"), true))) return;
    try { await invoke("kill_process", { pid: +b.dataset.kill }); if (state.selectedPid === +b.dataset.kill) state.selectedPid = null; toast(T("Programa cerrado")); loadProcs(); } catch (e) { toast(String(e), true); }
  }));
  $$("[data-persist]", pl).forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_persistent_priority", { exe: b.dataset.persist, enabled: true }); toast(T("{exe} se abrirá siempre con prioridad alta", { exe: b.dataset.persist })); loadPersistent(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
  $$("[data-gpu]", pl).forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_gpu_preference", { path: b.dataset.gpu, high: true }); toast(T("Usará la GPU dedicada la próxima vez que lo abras")); loadGpuPrefs(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
}
async function loadPersistent() {
  let list = [];
  try { list = await invoke("list_persistent_priorities"); } catch {}
  $("#persist-list").innerHTML = list.map((x) => `<span class="chip">${icon("star")} ${esc(x)} <button data-unpersist="${esc(x)}" title="${T("Quitar")}">×</button></span>`).join("") || `<span class="muted small">${T("Ninguno todavía.")}</span>`;
  $$("[data-unpersist]").forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_persistent_priority", { exe: b.dataset.unpersist, enabled: false }); loadPersistent(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
}
async function loadGpuPrefs() {
  let list = [];
  try { list = await invoke("list_gpu_preferences"); } catch {}
  $("#gpu-list").innerHTML = list.map((x) => `<span class="chip" title="${esc(x)}">${icon("pad")} ${esc(x.split("\\").pop())} <button data-ungpu="${esc(x)}" title="${T("Quitar")}">×</button></span>`).join("") || `<span class="muted small">${T("Ninguno todavía.")}</span>`;
  $$("[data-ungpu]").forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_gpu_preference", { path: b.dataset.ungpu, high: false }); loadGpuPrefs(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
}
/** Modo Partida automático: interruptor y qué juegos lo activan (cada uno se puede excluir). */
async function loadAutoGame() {
  const st = await invoke("auto_game_status").catch(() => null);
  if (!st) return;
  $("#auto-game").checked = st.enabled;
  const box = $("#auto-games");
  box.innerHTML = st.games.length
    ? st.games.map((g) => `<label class="chip" title="${g.on ? T("Lo activa") : T("No lo activa")}"><input type="checkbox" data-auto-exe="${esc(g.exe)}" ${g.on ? "checked" : ""} /> ${esc(g.exe)}</label>`).join("")
    : `<span class="muted small">${T("Aún no tienes juegos en la lista. Abre tu juego y pulsa <b>⭐ Siempre alta</b> o <b>GPU dedicada</b> en \"Programas abiertos\".")}</span>`;
  box.classList.toggle("off", !st.enabled);
  $$("[data-auto-exe]").forEach((c) => c.addEventListener("change", async () => {
    try { await invoke("auto_game_set", { exe: c.dataset.autoExe, on: c.checked }); }
    catch (e) { toast(String(e), true); c.checked = !c.checked; }
  }));
}
$("#auto-game").addEventListener("change", async (e) => {
  const on = e.target.checked;
  try {
    const r = await invoke("auto_game_enable", { on });
    if (on && r && !r.autostart) toast(T("Activado, pero no se pudo hacer que Optimaizer se abra al encender el PC: {e}", { e: r.error || "" }), true);
    else if (on) showResult(T("Modo Partida automático activado"), {
      level: "ok",
      summary: T("Desde ahora Optimaizer se encarga solo. Esto es lo que va a pasar:"),
      rows: [
        [T("Al abrir uno de tus juegos"), T("Se activa el Modo Partida y te avisa junto al reloj.")],
        [T("Al cerrar el juego"), T("Todo vuelve a como estaba, también el plan de energía.")],
        [T("Al encender el PC"), T("Optimaizer se abre junto al reloj unos segundos después de entrar en Windows, sin pedirte permiso.")],
        [T("Si cierras la ventana"), T("Sigue junto al reloj vigilando tus juegos. Para cerrarlo del todo: clic derecho en su icono → «Salir».")],
      ],
      note: T("Para dejar de usarlo, apaga este interruptor: también deja de abrirse al encender el PC."),
    });
    else toast(T("Modo Partida automático apagado. Optimaizer ya no se abre al encender el PC."));
  } catch (err) { toast(String(err), true); e.target.checked = !on; }
  loadAutoGame();
});
window.__TAURI__?.event?.listen("window-hidden", () => { state.hidden = true; sleep.tray = true; syncSleep(); });
window.__TAURI__?.event?.listen("window-shown", () => {
  state.hidden = false; sleep.tray = false; sleep.min = false; syncSleep();
  if (state.deferred) { const f = state.deferred; state.deferred = null; f(); }
  else if (state.updPending) { state.updPending = false; setTimeout(() => checkForUpdate(false), 3000); }
});
window.__TAURI__?.event?.listen("tray-navigate", (e) => {
  const views = new Set(["mediciones", "herramientas", "inicio", "limpieza"]);
  if (views.has(e.payload)) go(e.payload);
});
window.__TAURI__?.event?.listen("game-mode-auto", (e) => {
  state.selectedPid = null;
  setGameUI(e.payload?.active !== false, e.payload?.steps || [], e.payload?.exe === "bandeja" ? T("Activo (sin juego elegido: solo el plan de energía). Puedes cerrar esta ventana: sigue desde el icono junto al reloj.") : T("Activado solo al abrir {exe}. Se desactiva al cerrarlo.", { exe: e.payload?.exe || T("tu juego") }));
  updateRam();
});
$("#proc-refresh").addEventListener("click", loadProcs);
$("#purge-btn").addEventListener("click", async () => {
  try { const b = await invoke("purge_memory"); toast(T("Liberados {size} de RAM en espera", { size: fmtBytes(b) })); } catch (e) { toast(String(e), true); }
  renderRamStatus();
});
$("#gm-toggle").addEventListener("click", async () => {
  const btn = $("#gm-toggle");
  btn.disabled = true;
  $("#gm-state").innerHTML = `<span class="loader"></span>${state.gameActive ? T("Restaurando…") : T("Activando…")}`;
  try {
    const r = state.gameActive ? await invoke("game_mode_stop") : await invoke("game_mode_start", { pid: state.selectedPid });
    setGameUI(r.active, r.steps);
  } catch (e) { setGameUI(state.gameActive); toast(String(e), true); }
  btn.disabled = false;
  updateRam();
});

/** Pinta el estado del Modo Partida (también cuando se apaga desde el icono de la bandeja o al cerrar el juego). */
function setGameUI(active, steps = [], msg = "") {
  state.gameActive = active;
  document.documentElement.classList.toggle("gaming", active); // nada se anima mientras juegas
  const btn = $("#gm-toggle");
  btn.classList.toggle("active", active);
  $(".boost").classList.toggle("on", active);
  btn.firstChild.textContent = active ? T("ACTIVO") : "BOOST";
  $("#gm-sub").textContent = active ? T("PULSA PARA RESTAURAR") : T("PULSA PARA ACTIVAR");
  $("#gm-state").textContent = msg || (active
    ? (state.selectedPid
      ? T("Modo Partida activo. Puedes cerrar esta ventana: sigue funcionando desde el icono junto al reloj y se desactiva solo al cerrar el juego.")
      : T("Activo (sin juego elegido: solo el plan de energía). Puedes cerrar esta ventana: sigue desde el icono junto al reloj."))
    : T("Modo Partida desactivado."));
  $("#gm-steps").innerHTML = steps.map((s) => `<li>${esc(s)}</li>`).join("");
  $("#gm-hide").hidden = !active || !window.__TAURI__;
  $("#pill-game").className = "pill " + (active ? "on" : "");
  $("#pill-game").textContent = active ? T("Partida activa") : T("Partida");
}
$("#gm-hide").addEventListener("click", () => invoke("hide_to_tray").catch((e) => toast(String(e), true)));
window.__TAURI__?.event?.listen("game-mode-ended", (e) => {
  const why = e.payload?.reason === "game_closed" ? T("Se cerró el juego. Revisa los pasos de restauración.") : T("Modo Partida desactivado desde la bandeja.");
  state.selectedPid = null;
  setGameUI(false, e.payload?.steps || [], (e.payload?.steps || []).join(" · ") || why);
  if (e.payload?.auto && e.payload?.reason === "game_closed") return; // vino solo: sin saltar de sección ni avisos en la ventana
  go("juego");
  toast(why);
  updateRam();
});

// ───────────────────────── apps preinstaladas ─────────────────────────
let bloatApps = null, bloatPicked = new Set();
async function loadBloat() {
  if (!bloatApps) $("#bloat-list").innerHTML = loading(T("Buscando apps instaladas…"));
  try {
    const first = !bloatApps;
    bloatApps = await invoke("list_bloat");
    // Lo que marcaste se recuerda al volver; solo la primera vez se marcan las recomendadas.
    const present = new Set(bloatApps.map((a) => a.pattern));
    bloatPicked = first ? new Set(bloatApps.filter((a) => a.recommended).map((a) => a.pattern)) : new Set([...bloatPicked].filter((p) => present.has(p)));
    renderBloat();
  } catch (e) {
    $("#bloat-list").innerHTML = `<p class="muted">${esc(String(e))}</p>`;
  }
}
function renderBloat() {
  const all = bloatApps || [], rec = all.filter((a) => a.recommended).length;
  filterBar($("#bl-filter"), "bl", all.length ? [["all", T("Todas"), all.length], ["rec", T("Se pueden quitar"), rec], ["opt", T("Solo si no la usas"), all.length - rec]] : [], renderBloat);
  const apps = all.filter((a) => filters.bl === "all" || (filters.bl === "rec") === !!a.recommended);
  $("#bloat-list").innerHTML = apps.length ? apps.map((a) => `
    <label class="tw">
      <input type="checkbox" class="bl-item" value="${esc(a.pattern)}" ${bloatPicked.has(a.pattern) ? "checked" : ""} style="margin-top:3px" />
      <div><div class="name">${esc(a.name)}</div><div class="desc">${esc(a.what)}</div></div>
      <span class="badge ${a.recommended ? "safe" : ""}">${a.recommended ? T("Se puede quitar") : T("Quítala si no la usas")}</span>
    </label>`).join("") : all.length ? `<p class="muted">${T("No hay apps con este filtro.")}</p>` : '<div class="card result ok" style="font-size:14px">' + icon("check") + T("No queda ninguna app preinstalada de nuestra lista. ¡Limpio!") + "</div>";
  stagger($("#bloat-list"));
  // Lo marcado se recuerda aunque cambies de filtro; el botón dice cuántas se quitarán en total.
  const upd = () => {
    $("#bloat-remove").disabled = !bloatPicked.size;
    $("#bloat-remove").textContent = bloatPicked.size ? T("Quitar seleccionadas ({n})", { n: bloatPicked.size }) : T("Quitar seleccionadas");
  };
  $$(".bl-item").forEach((i) => i.addEventListener("change", () => { i.checked ? bloatPicked.add(i.value) : bloatPicked.delete(i.value); upd(); }));
  upd();
}
$("#bloat-remove").addEventListener("click", async () => {
  const btn = $("#bloat-remove");
  if (btn.disabled || state.busy) return;
  const pats = [...bloatPicked];
  if (!(await ask(T("Quitar apps"), T("Se desinstalarán {n} apps para tu usuario. Puedes reinstalarlas desde Microsoft Store cuando quieras.", { n: pats.length }), T("Quitar")))) return;
  await exclusive(async () => {
    btn.disabled = true;
    btn.innerHTML = `<span class="loader"></span>${T("Quitando {n} apps…", { n: pats.length })}`;
    const taskId = taskBegin(T("Quitar {n} apps", { n: pats.length }), 1);
    const step = taskStepStart(taskId, T("Quitar apps"));
    try {
      const res = await invoke("remove_bloat", { patterns: pats });
      const fails = res.filter((r) => !r.ok).length;
      taskStepFinish(taskId, step, fails ? (fails < res.length ? "warning" : "error") : "done");
      taskFinish(taskId, fails ? (fails < res.length ? "partial" : "error") : "done");
      res.filter((r) => r.ok).forEach((r) => bloatPicked.delete(r.pattern));
      toast(fails ? T("{n} quitadas, {f} con error", { n: res.length - fails, f: fails }) : T("{n} apps quitadas", { n: res.length }), !!fails);
    } catch (e) {
      taskStepFinish(taskId, step, "error");
      taskFinish(taskId, "error");
      toast(String(e), true);
    }
  });
  await loadBloat();
});

// ───────────────────────── herramientas ─────────────────────────
async function loadTools() {
  if ($("#tools-list").dataset.ready) return;
  let tools;
  try { tools = await invoke("list_tools"); }
  catch (e) { $("#tools-list").innerHTML = `<p class="muted">${esc(String(e))}</p>`; return; }
  const card = (t) => `
    <div class="card tool">
      <div class="head"><div class="emo">${icon(TOOL_ICON[t.id] || "wrench")}</div><h3 style="margin:0">${esc(t.name)}</h3></div>
      <div class="what">${esc(t.what)}</div>
      <div class="when"><b>${T("Cuándo usarla:")}</b> ${esc(t.when)}</div>
      <div class="foot"><span class="muted small">${icon("clock")} ${esc(t.duration)}${t.reboot ? " · " + T("requiere reinicio") : ""}${t.admin ? " · admin" : ""}</span><button class="btn sm" data-tool="${t.id}">${T("Ejecutar")}</button></div>
      <div class="res" id="res-${t.id}"></div>
    </div>`;
  $("#tools-list").innerHTML = TOOL_GROUPS.map(([g, title, sub]) => {
    const list = tools.filter((t) => t.group === g);
    return list.length ? `<h2>${title}</h2><p class="muted small" style="margin:-6px 0 12px">${sub}</p><div class="grid cols3 tool-group">${list.map(card).join("")}</div>` : "";
  }).join("");
  $("#tools-list").dataset.ready = "1";
  $$(".tool-group").forEach(stagger);
  $$("[data-tool]").forEach((b) => b.addEventListener("click", async () => {
    const t = tools.find((x) => x.id === b.dataset.tool);
    if (t.id === "winget_upgrade") {
      if (!(await ask(t.name, T("Se actualizarán en segundo plano tus programas instalados. Guarda antes lo que tengas abierto: algunos navegadores o apps pueden cerrarse y reabrirse solos al actualizarse."), T("Actualizar todo"), true))) return;
    } else if (!["restore_ui", "latency", "disk_health", "battery_report", "crash_analyzer", "net_route_check", "audio_check", "anticheat_doctor"].includes(t.id) && !(await ask(t.name, t.what + "\n\n" + T("Tiempo aproximado: {d}. Puedes seguir usando el PC mientras tanto.", { d: t.duration }), T("Ejecutar")))) return;
    b.disabled = true;
    const res = $("#res-" + t.id);
    res.style.color = "";
    const t0 = Date.now();
    const tick = () => {
      const sec = Math.floor((Date.now() - t0) / 1000);
      res.innerHTML = `<span class="loader"></span>${T("En curso")} · ${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")} <span class="muted">(${T("{d}; puedes seguir usando el PC", { d: esc(t.duration) })})</span><div class="progress"><div></div></div>`;
    };
    tick();
    const timer = setInterval(tick, 1000);
    const taskId = taskBegin(T("Ejecutar herramienta: {name}", { name: t.name }), 1);
    const step = taskStepStart(taskId, t.name);
    try {
      const r = await invoke("run_tool", { id: t.id });
      const status = r?.level === "bad" ? "error" : r?.level === "warn" ? "warning" : "done";
      taskStepFinish(taskId, step, status, !!r?.reboot);
      taskFinish(taskId, status === "error" ? "error" : status === "warning" ? "partial" : "done", !!r?.reboot);
      if (t.id === "latency") { state.latency = r; }
      res.textContent = "";
      showResult(t.name, r);
    } catch (e) {
      taskStepFinish(taskId, step, "error");
      taskFinish(taskId, "error");
      res.textContent = "";
      showResult(t.name, { level: "bad", summary: String(e), rows: [], note: "" });
    } finally { clearInterval(timer); }
    b.disabled = false;
  }));
}

// ───────────────────────── drivers ─────────────────────────
const DRV_CLASS = { DISPLAY: T("Gráfica"), NET: T("Red"), MEDIA: "Audio", AUDIOENDPOINT: "Audio", SYSTEM: T("Sistema / chipset"), HDC: T("Almacenamiento"), SCSIADAPTER: T("Almacenamiento"), BLUETOOTH: "Bluetooth", USB: "USB", HIDCLASS: T("Periféricos"), MOUSE: T("Ratón"), KEYBOARD: T("Teclado") };
const ageDays = (d) => d ? (Date.now() - Date.parse(d)) / 864e5 : NaN;
function ageTag(d) {
  // Los drivers integrados en Windows llevan la fecha simbólica 21/06/2006: se actualizan con el propio Windows.
  if (d === "2006-06-21") return `<span class="age new" title="${T("Driver de Microsoft incluido en Windows; se actualiza con Windows Update")}">${T("Integrado")}</span>`;
  const days = ageDays(d);
  if (isNaN(days)) return `<span class="age">${T("Sin fecha")}</span>`;
  const y = days / 365;
  const txt = y >= 1 ? (y < 1.05 ? T("1 año") : T("{n} años", { n: y.toFixed(1).replace(".0", "") })) : (Math.max(1, Math.round(days / 30)) === 1 ? T("1 mes") : T("{n} meses", { n: Math.round(days / 30) }));
  return `<span class="age ${y >= 3 ? "old" : days < 180 ? "new" : ""}">${txt}</span>`;
}
async function loadDrivers() {
  const gpus = driverAges(false);
  const allGpu = state.sys?.gpu_drivers || [];
  $("#drv-gpu").innerHTML = allGpu.length ? allGpu.map((g) => {
    const v = gpus.find((x) => x.name === g.name && x.version === g.version);
    return `<div class="card drv-card"><div class="head hw"><div class="ic">${icon("gpu")}</div><div><h3 style="margin:0">${esc(g.name)}</h3><div class="ver">${T("Versión {v}", { v: esc(g.version || "?") })} · ${esc(g.date || T("sin fecha"))}</div></div></div>
      <div class="foot">${ageTag(g.date)}${v ? `<button class="btn sm" data-url="${v.url}">${icon("download")} ${T("Web de {brand}", { brand: esc(v.short) })}</button>` : `<span class="muted small">${T("Se actualiza con Windows Update")}</span>`}</div></div>`;
  }).join("") : `<div class="card empty">${T("No se detectó ninguna gráfica.")}</div>`;
  stagger($("#drv-gpu"));
  if (state.drivers) return renderDriverList();
  try { state.drivers = await invoke("list_drivers"); }
  catch (e) {
    // No se guarda el fallo: al volver a la sección se intenta otra vez.
    state.drivers = null;
    $("#drv-list") && ($("#drv-list").innerHTML = `<div class="card muted">${T("No se pudo leer la lista de drivers: {e}", { e: esc(String(e)) })}</div>`);
    return;
  }
  renderDriverList();
}
function renderDriverList() {
  const q = ($("#drv-search").value || "").toLowerCase();
  const list = (state.drivers || []).filter((d) => !q || `${d.name} ${d.provider} ${DRV_CLASS[d.cls] || ""}`.toLowerCase().includes(q))
    .sort((a, b) => {
      const k = (d) => d.date === "2006-06-21" ? "9" : d.date || "8";
      return k(a) < k(b) ? -1 : 1;
    });
  $("#drv-count").textContent = T("{n} drivers · los más antiguos primero", { n: list.length });
  $("#drv-list").innerHTML = list.length ? `<div class="table">
    <div class="tr th noc"><span>${T("Dispositivo")}</span><span>${T("Tipo")}</span><span>${T("Fabricante")}</span><span>${T("Versión")}</span><span>${T("Antigüedad")}</span></div>
    ${list.map((d) => `<div class="tr noc"><span class="nm" title="${esc(d.name)}">${esc(d.name)}</span><span class="mut">${esc(DRV_CLASS[d.cls] || d.cls)}</span><span class="mut" title="${esc(d.provider)}">${esc(d.provider)}</span><span class="mut">${esc(d.version)}</span>${ageTag(d.date)}</div>`).join("")}
  </div>` : `<div class="card empty">${T("No hay drivers que coincidan.")}</div>`;
}
$("#drv-search").addEventListener("input", renderDriverList);

$("#drv-scan").addEventListener("click", async () => {
  const b = $("#drv-scan");
  b.disabled = true;
  $("#drv-updates").innerHTML = `<div class="card loading-card"><span class="loader"></span>${T("Consultando Windows Update… puede tardar uno o dos minutos.")}<div class="progress" style="flex:1"><div></div></div></div>`;
  try {
    state.drvUpdates = await invoke("scan_driver_updates");
    renderDriverUpdates();
  } catch (e) {
    $("#drv-updates").innerHTML = `<div class="card empty">${icon("warn")}${esc(e)}</div>`;
  }
  b.disabled = false;
});
function renderDriverUpdates() {
  const u = state.drvUpdates || [];
  if (!u.length) {
    $("#drv-updates").innerHTML = `<div class="card empty">${icon("ok")}${T("<b>Todo al día.</b> Windows Update no tiene drivers más nuevos para tu equipo.")}</div>`;
    return;
  }
  const mb = (b) => b > 0 ? `${(b / 1048576).toFixed(b > 1048576 * 10 ? 0 : 1)} MB` : "–";
  const hasDisplay = u.some((d) => /^display$/i.test(d.cls || ""));
  $("#drv-updates").innerHTML = `<div class="row between" style="margin-bottom:10px"><span class="muted small">${T("{n} actualizaciones encontradas. Marca las que quieras instalar.", { n: u.length })}</span><button class="btn primary" id="drv-install">${icon("download")} ${T("Instalar seleccionados")}</button></div>
    ${hasDisplay ? `<p class="warning" style="margin:0 0 10px">${warnIcon}${T("Los drivers de pantalla van desmarcados por seguridad: para tu gráfica de juegos es mejor usar la web oficial de NVIDIA, AMD o Intel de arriba.")}</p>` : ""}
    <div class="table"><div class="tr th"><span></span><span>Driver</span><span>${T("Tipo")}</span><span>${T("Fabricante")}</span><span>${T("Fecha")}</span><span>${T("Tamaño")}</span></div>
    ${u.map((d) => {
      const isGpu = /^display$/i.test(d.cls || "");
      return `<label class="tr" style="cursor:pointer"><input type="checkbox" class="drv-up" value="${esc(d.id)}" ${isGpu ? "" : "checked"} /><span class="nm" title="${esc(d.title)}">${esc(d.model || d.title)}</span><span class="mut">${esc(d.cls || "–")}</span><span class="mut">${esc(d.maker || "–")}</span><span class="mut">${esc(d.date || "–")}</span><span class="mut">${mb(d.size)}</span></label>`;
    }).join("")}</div>`;
  stagger($("#drv-updates .table"));
  $("#drv-install").addEventListener("click", installDrivers);
}
async function installDrivers() {
  const ids = $$(".drv-up:checked").map((i) => i.value);
  if (!ids.length) return toast(T("Marca al menos un driver"), true);
  if (!state.sys?.is_admin) return showResult(T("Actualizar drivers"), { level: "warn", summary: T("Para instalar drivers abre Optimaizer como administrador (clic derecho → Ejecutar como administrador)."), rows: [], note: "" });
  if (!(await ask(T("Instalar drivers"), T("Se descargarán e instalarán {n} drivers desde Windows Update.\n\nRecomendado: crea antes un punto de restauración (pestaña Respaldo). Puede que la pantalla parpadee y que haga falta reiniciar.", { n: ids.length }), T("Instalar")))) return;
  const b = $("#drv-install");
  b.disabled = true;
  b.innerHTML = '<span class="loader"></span>' + T("Instalando…");
  try {
    const r = await invoke("install_driver_updates", { ids });
    const names = Object.fromEntries((state.drvUpdates || []).map((d) => [d.id, d.model || d.title]));
    r.items = Array.isArray(r?.items) ? r.items : [];
    if (!r.items.length) {
      showResult(T("Actualizar drivers"), { level: "ok", summary: T("Esos drivers ya no están pendientes: Windows Update los instaló o los retiró desde la última búsqueda."), rows: [], note: "" });
      state.drivers = null; $("#drv-scan").click(); loadDrivers();
      return;
    }
    const ok = r.items.filter((i) => i.code === 2 || i.code === 3).length;
    showResult(T("Actualizar drivers"), {
      level: ok === r.items.length ? "ok" : ok ? "warn" : "bad",
      summary: T("{ok} de {n} drivers instalados.", { ok, n: r.items.length }) + (r.reboot ? " " + T("Reinicia el equipo para terminar.") : ""),
      rows: r.items.map((i) => [names[i.id] || i.title, { 2: T("Instalado"), 3: T("Instalado con avisos"), 4: T("Falló"), 5: T("Cancelado") }[i.code] || T("Sin cambios")]),
      note: r.reboot
        ? T("Windows necesita reiniciar para usar los drivers nuevos: hasta entonces sigues con los anteriores. Si algo va mal después y creaste un punto de restauración, puedes volver a él desde Respaldo.")
        : ok ? T("Ya están funcionando: no hace falta reiniciar.") : "",
    });
    state.drivers = null;
    $("#drv-scan").click();
    loadDrivers();
  } catch (e) {
    showResult(T("Actualizar drivers"), { level: "bad", summary: String(e), rows: [], note: "" });
    b.disabled = false;
    b.innerHTML = icon("download") + " " + T("Instalar seleccionados");
  }
}

// ───────────────────────── BIOS y RAM ─────────────────────────
const BIOS_GUIDE = {
  asus: { name: "ASUS", key: T("Supr (o F2). Pulsa F7 para el modo avanzado"), xmp: "Ai Tweaker → Ai Overclock Tuner → XMP I / EXPO I", rebar: "Advanced → PCI Subsystem Settings → Above 4G Decoding: Enabled → Re-Size BAR Support: Auto / Enabled", tpmAmd: "Advanced → AMD fTPM configuration → Firmware TPM", tpmIntel: "Advanced → PCH-FW Configuration → PTT → Enable", sb: "Boot → Secure Boot → OS Type: Windows UEFI mode" },
  msi: { name: "MSI", key: T("Supr. Pulsa F7 para el modo avanzado"), xmp: "OC → Extreme Memory Profile (XMP) / A-XMP / EXPO → Profile 1", rebar: "Settings → Advanced → PCIe/PCI Sub-system Settings → Above 4G memory: Enabled → Re-Size BAR Support: Enabled", tpmAmd: "Settings → Security → Trusted Computing → AMD fTPM switch", tpmIntel: "Settings → Security → Trusted Computing → Intel Platform Trust Technology (PTT)", sb: "Settings → Security → Secure Boot → Enabled" },
  gigabyte: { name: "Gigabyte / AORUS", key: T("Supr. Pulsa F2 para el modo avanzado"), xmp: "Tweaker → Extreme Memory Profile (X.M.P.) → EXPO1 / Profile1", rebar: "Settings → IO Ports → Above 4G Decoding: Enabled → Re-Size BAR Support: Auto / Enabled", tpmAmd: "Settings → Miscellaneous → AMD CPU fTPM → Enabled", tpmIntel: "Settings → Miscellaneous → Intel Platform Trust Technology (PTT) → Enabled", sb: "Boot → Secure Boot → Enabled" },
  asrock: { name: "ASRock", key: T("F2 o Supr. Pulsa F6 para el modo avanzado"), xmp: "OC Tweaker → DRAM Profile Setting → XMP / EXPO", rebar: "Advanced → PCI Configuration → Above 4G Decoding: Enabled → Re-Size BAR Support: Enabled", tpmAmd: "Security → AMD fTPM switch → AMD CPU fTPM", tpmIntel: "Security → Intel Platform Trust Technology → Enabled", sb: "Security → Secure Boot → Enabled" },
  generic: { name: T("tu placa"), key: T("Supr, F2, F10 o Esc (depende de la marca)"), xmp: T("Busca un menú de overclock o memoria (\"OC\", \"Tweaker\", \"Ai Tweaker\") y la opción XMP, EXPO o DOCP"), rebar: T("Busca \"Above 4G Decoding\" y \"Re-Size BAR Support\" (o \"Smart Access Memory\") en PCI / IO Ports / Advanced"), tpmAmd: T("Busca \"AMD fTPM\" en Security o Advanced"), tpmIntel: T("Busca \"Intel PTT\" en Security o Advanced"), sb: T("Busca \"Secure Boot\" en Boot o Security") },
};
const boardKey = (m = "") => isLaptop() ? "generic" : /asus/i.test(m) ? "asus" : /micro-star|msi/i.test(m) ? "msi" : /gigabyte/i.test(m) ? "gigabyte" : /asrock/i.test(m) ? "asrock" : "generic";

async function loadBios() {
  if (!state.bios) {
    try { state.bios = await invoke("bios_info"); } catch (e) { $("#bios-status").innerHTML = `<div class="card empty">${esc(e)}</div>`; return; }
  }
  const b = state.bios, amd = /amd/i.test(b.cpu || "");
  const ram = b.ram || [];
  const conf = ram.length ? Math.min(...ram.map((m) => m.configured || m.jedec)) : 0;
  // Velocidad de fábrica: la del modelo (basta un módulo reconocido); si no, la que declara el propio módulo cuando es mayor que la actual.
  const known = ram.map((m) => m.rated).filter(Boolean), spd = Math.max(0, ...ram.map((m) => m.jedec || 0));
  const rated = known.length ? Math.min(...known) : spd > conf + 100 ? spd : null;
  // Sin modelo reconocido: por encima del máximo estándar (DDR4-3200, DDR5-5600) solo se llega con XMP/EXPO.
  const overStd = conf > (ram[0]?.ddr === "DDR5" ? 5600 : ram[0]?.ddr === "DDR4" ? 3200 : 99999);
  const capI = intelRamCap(b.cpu, b.board);
  const capped = !!capI && conf >= capI - 50 && (!rated || rated > conf); // la placa no deja pasar de ahí
  const xmpOn = capped ? true : rated && conf > 0 ? conf >= rated - 100 : overStd ? true : null;
  const profile = amd && ram[0]?.ddr === "DDR5" ? "EXPO" : "XMP";
  const gain = rated && conf > 0 && !xmpOn ? Math.round((rated / conf - 1) * 100) : 0;
  const lap = isLaptop();
  const card = (ok, title, value, desc, icn, tag) => `
    <div class="card bios-card ${ok === true ? "good" : ok === false ? "warn" : ""}">
      <div class="row between"><div class="row gap">${icon(icn)}<h3 style="margin:0">${title}</h3></div><span class="tag">${tag || (ok === true ? T("Activado") : ok === false ? T("Desactivado") : T("Sin datos"))}</span></div>
      <div class="big">${value}</div><div class="muted small">${desc}</div></div>`;
  const rb = b.rebar || state.sys?.rebar;
  const rbCard = rb?.supported
    ? card(rb.enabled, "Resizable BAR", rb.enabled ? T("Activo") : T("Inactivo"),
        rb.enabled ? T("La CPU accede a toda la VRAM de tu {gpu} sin el límite antiguo de 256 MB.", { gpu: esc(rb.gpu) })
          : T("Tu {gpu} está limitada a bloques de 256 MB: actívalo en la BIOS para ganar hasta un 10% de FPS en DX12.", { gpu: esc(rb.gpu) }), "gpu")
    : card(null, "Resizable BAR", T("No aplica"), T("Disponible en gráficas dedicadas modernas (NVIDIA RTX 30/40/50, AMD RX 6000+ e Intel Arc)."), "gpu", T("No aplica"));
  $("#bios-status").innerHTML = [
    lap ? card(null, T("Velocidad de la RAM"), `${conf} <small>MT/s</small>`, T("En portátiles la velocidad de la RAM la fija el fabricante: no hay perfil XMP/EXPO que activar en la BIOS."), "ram", T("De fábrica"))
    : card(xmpOn, T("Perfil {p} de la RAM", { p: profile }), rated ? `${conf} <small>${T("de {r} MT/s", { r: rated })}</small>` : `${conf} <small>MT/s</small>`,
      xmpOn === false ? T("Tu RAM está a velocidad básica: actívalo para ganar un {gain}% de ancho de banda (más FPS mínimos en juegos que dependen de CPU).", { gain })
        : capped ? T("Tu procesador y tu placa (chipset B o H) limitan la RAM a {cap} MT/s aunque el módulo sea más rápido. No hay nada que activar.", { cap: capI })
        : xmpOn ? (rated ? T("Tu memoria ya funciona a la velocidad para la que se fabricó.") : T("Funciona por encima de la velocidad estándar: el perfil está activo."))
        : ram.length ? T("No pudimos leer para qué velocidad se fabricó tu RAM. Mira la etiqueta del módulo: si dice más de {c} MT/s, activa {p} en la BIOS.", { c: conf, p: profile }) : T("Windows no informa de los módulos de RAM en este PC."), "ram"),
    rbCard,
    card(b.tpm === 2 ? true : b.tpm ? false : false, "TPM 2.0", b.tpm === 2 ? "TPM 2.0" : b.tpm === 1 ? "TPM 1.2" : T("No detectado"),
      T("Lo exigen Windows 11 y antitrampas como Riot Vanguard (Valorant), FACEIT y Call of Duty."), "lock"),
    card(b.secure_boot, "Secure Boot", b.secure_boot ? T("Activo") : b.firmware === "UEFI" ? T("Inactivo") : T("Modo BIOS antiguo"),
      T("Lo exigen Battlefield 6, Call of Duty Black Ops 7 y Valorant en Windows 11."), "shield"),
  ].join("");
  stagger($("#bios-status"));

  const ryzenNew = !lap && /ryzen\s+\d\s+(7|8|9)\d{3}(?!(hs|hx|u|h))/i.test(b.cpu || "") && ram[0]?.ddr === "DDR5";
  $("#bios-amd").innerHTML = xmpOn === false && ryzenNew ? `
    <div class="card glow amd-path"><div>${icon("bolt")}</div><div><h3>${T("Actívalo sin entrar en la BIOS: AMD Ryzen Master")}</h3>
      <p class="muted small" style="margin:0">${T("Tu procesador ({cpu}) es compatible con <b>AMD Ryzen Master 2.14.1 o superior</b>, el programa oficial de AMD que permite activar EXPO desde Windows. Instálalo, ábrelo y activa el perfil EXPO en la sección de memoria. Si algo falla, desactívalo desde el mismo programa.", { cpu: esc(b.cpu) })}</p></div>
      <button class="btn primary" data-url="https://www.amd.com/en/products/software/ryzen-master.html">${icon("download")} ${T("Descargar Ryzen Master")}</button></div>` : "";

  $("#bios-hw").innerHTML = `<div class="table">
    <div class="tr th bios-row"><span>${T("Componente")}</span><span>${T("Modelo")}</span><span>${T("Detalle")}</span></div>
    <div class="tr bios-row"><span class="mut">${T("Placa base")}</span><span class="nm">${esc(b.board_maker || "?")} ${esc(b.board || "")}</span><span class="mut">BIOS ${esc(b.bios || "?")} · ${esc(b.bios_date || "")} · ${esc(b.firmware)}</span></div>
    <div class="tr bios-row"><span class="mut">${T("Procesador")}</span><span class="nm">${esc(b.cpu || "?")}</span><span class="mut">TPM ${amd ? "AMD fTPM" : "Intel PTT"}</span></div>
    ${ram.map((m) => `<div class="tr bios-row"><span class="mut">RAM ${esc(m.slot)}</span><span class="nm">${esc(m.maker)} ${esc(m.part)}</span><span class="mut">${m.gb} GB ${esc(m.ddr)} ${m.configured ? " · " + T("funciona a {n} MT/s", { n: m.configured }) : ""}${m.rated ? " · " + T("fabricada para {n} MT/s", { n: m.rated }) : ""}</span></div>`).join("")}
  </div>`;

  const g = BIOS_GUIDE[boardKey(b.board_maker)];
  // ASUS llama D.O.C.P. al perfil en placas AMD con DDR4 (y «DOCP / EXPO» en AM5).
  const xmpPath = boardKey(b.board_maker) === "asus" && amd ? (ram[0]?.ddr === "DDR5" ? "Ai Tweaker → Ai Overclock Tuner → EXPO I / DOCP I" : "Ai Tweaker → Ai Overclock Tuner → D.O.C.P.") : g.xmp;
  const steps = [
    [T("Entrar"), T("Pulsa <b>Reiniciar en la BIOS</b> (arriba). Si prefieres hacerlo a mano: {key} justo al encender.", { key: esc(g.key) })],
    ...(lap ? [] : [[`${profile}`, esc(xmpPath)], ["Resizable BAR", esc(g.rebar)]]),
    ["TPM", esc(amd ? g.tpmAmd : g.tpmIntel)],
    ["Secure Boot", b.firmware && b.firmware !== "UEFI"
      ? T("Tu Windows arranca en modo BIOS antiguo (CSM). <b>No actives Secure Boot ni apagues CSM todavía</b>: si el disco es MBR, Windows dejaría de arrancar. Primero hay que convertir el disco a GPT (herramienta mbr2gpt de Windows).")
      : esc(g.sb)],
    [T("Guardar"), T("Pulsa <b>F10</b> y confirma. El primer arranque tras activar la memoria puede tardar 1–2 minutos: es normal, la placa está ajustando la RAM.")],
  ];
  $("#bios-guide").innerHTML = `<div class="card"><div class="muted small" style="margin-bottom:10px">${T("Guía para <b>{name}</b>{board}. Los nombres pueden variar un poco según la versión de la BIOS.", { name: esc(g.name), board: b.board ? ` (${esc(b.board)})` : "" })}</div>
    <div class="steps-list">${steps.map(([k, v], i) => `<div><span class="n">${i + 1}</span><b>${k}</b><span>${v}</span></div>`).join("")}</div>
    <div class="note-warn">${icon("warn")} ${T("Si tras activar {p} el PC no arranca, no pasa nada: la mayoría de placas vuelven solas a los valores seguros tras varios intentos. Si no, usa el botón o puente <b>Clear CMOS</b> de la placa.", { p: profile })}</div></div>`;
}
$("#bios-reboot").addEventListener("click", async () => {
  if (!(await ask(T("Reiniciar en la BIOS"), T("El equipo se reiniciará en 5 segundos y entrará directamente en la configuración de la placa base (BIOS/UEFI).\n\nGuarda y cierra lo que tengas abierto antes de continuar."), T("Reiniciar"), true))) return;
  try { toast(await invoke("reboot_to_firmware")); } catch (e) { showResult(T("Reiniciar en la BIOS"), { level: "warn", summary: String(e), rows: [], note: "" }); }
});

// ───────────────────────── Overclock guiado ─────────────────────────
// Solo explica y enlaza a las herramientas oficiales: Optimaizer no cambia frecuencias ni voltajes.
const OC_TOOLS = {
  ryzen: ["Ryzen Master", "https://www.amd.com/en/products/software/ryzen-master.html"],
  xtu: ["Intel XTU", "https://www.intel.com/content/www/us/en/download/17881/intel-extreme-tuning-utility-intel-xtu.html"],
  afterburner: ["MSI Afterburner", "https://www.msi.com/Landing/afterburner/graphics-cards"],
  nvapp: ["NVIDIA App", "https://www.nvidia.com/en-us/software/nvidia-app/"],
  adrenalin: ["AMD Software (Adrenalin)", "https://www.amd.com/en/products/software/adrenalin.html"],
  arc: ["Intel Graphics Software", "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html"],
  fancontrol: ["FanControl", "https://getfancontrol.com/"],
  occt: ["OCCT", "https://www.ocbase.com/"],
  hwinfo: ["HWiNFO", "https://www.hwinfo.com/"],
};
async function loadOverclock() {
  if (!state.bios) { try { state.bios = await invoke("bios_info"); } catch { state.bios = {}; } }
  const s = state.sys || {}, b = state.bios || {}, laptop = isLaptop();
  const cpu = s.cpu || b.cpu || "", ram = b.ram || [];
  const gi = gpuInfo(s);
  const gpu = gi.dedicated.find((g) => /nvidia|geforce|quadro/i.test(g)) || gi.dedicated[0] || "";
  const nvAuto = !!gi.nvidia?.rtx && gi.nvidia.series >= 20 && !laptop && !/laptop|max-q/i.test(gpu); // el ajuste automático de la NVIDIA App pide RTX 20 o superior de sobremesa
  const amdCpu = /amd|ryzen/i.test(cpu);
  // Intel desbloqueados: K, KF, KS y la serie X/XE. En placas con chipset B o H el multiplicador sigue bloqueado.
  const intelK = !amdCpu && /\d{4,5}KS?F?\b|\d{3}KF?\b|i[79]-\d{4,5}XE?\b/i.test(cpu);
  const lockedBoard = intelK && /\b[BH]\d{3}/i.test(b.board || "") && !/\b[ZXW]\d{3}/i.test(b.board || "");
  // Ryzen: número de modelo y sufijo. Los de portátil (H, HS, HX, U) vienen bloqueados aunque estén en un mini PC.
  const rz = cpu.match(/ryzen\s+(?:ai\s+)?\d\s+(?:pro\s+)?(\d{4})([a-z0-9]*)/i);
  const rzModel = rz ? +rz[1] : 0;
  const mobileCpu = /ryzen\s+ai\b/i.test(cpu) || (rz && /^(hx3d|hx|hs|h|u|c)\b/i.test(rz[2])) || (!amdCpu && /\d{4,5}(H|HK|HX|HS|U|P|G\d)\b/i.test(cpu));
  const pboCO = amdCpu && rzModel >= 5000 && !mobileCpu;        // Zen 3 en adelante: PBO + Curve Optimizer
  const pboOnly = amdCpu && rzModel >= 2000 && rzModel < 5000 && !mobileCpu; // Zen+ y Zen 2: PBO sin Curve Optimizer
  const am5 = amdCpu && rzModel >= 7000 && !mobileCpu && !laptop;
  const ddr5 = ram[0]?.ddr === "DDR5", profile = amdCpu && ddr5 ? "EXPO" : "XMP";
  const conf = ram.length ? Math.min(...ram.map((m) => m.configured || m.jedec)) : 0;
  const rated = Math.min(...ram.map((m) => m.rated).filter(Boolean), Infinity);
  const xmpOn = isFinite(rated) && conf ? conf >= rated - 100 : conf > (ddr5 ? 5600 : 3200) ? true : null;
  const tool = (k) => `<button class="btn sm" data-url="${OC_TOOLS[k][1]}">${icon("link")} ${OC_TOOLS[k][0]}</button>`;
  const card = (ic, area, title, risk, gain, steps, tools, undo, note) => `
    <div class="card oc-card">
      <div class="row between"><div class="row gap">${icon(ic)}<div><div class="eyebrow">${area}</div><h3>${title}</h3></div></div>
        <span class="tag ${risk === 2 ? "warn" : risk === 0 ? "off" : ""}">${risk === 2 ? T("Riesgo medio") : risk === 0 ? T("No disponible") : T("Riesgo bajo")}</span></div>
      <p class="muted"><b>${T("Qué ganas")}:</b> ${gain}</p>
      ${steps.length ? `<ol class="oc-steps">${steps.map((x) => `<li>${x}</li>`).join("")}</ol>` : ""}
      ${note ? `<div class="note-warn">${icon("warn")} ${note}</div>` : ""}
      ${tools.length ? `<div class="row gap wrap oc-tools">${tools.join("")}</div>` : ""}
      ${undo ? `<div class="small muted oc-undo">${icon("undo")} <b>${T("Cómo volver atrás")}:</b> ${undo}</div>` : ""}
    </div>`;
  const out = [];
  // Procesador
  if (laptop || mobileCpu) out.push(card("cpu", T("Procesador"), T("Modo rendimiento del fabricante"), 1, T("Lo que permita tu portátil: los fabricantes ya ajustan el límite de energía según la refrigeración."),
    [T("En un portátil, el procesador casi siempre viene bloqueado. Usa el modo Rendimiento de la app de tu marca (Armoury Crate, Legion, Omen, Dragon Center…) enchufado a la corriente.")], [], T("Vuelve al modo Equilibrado en la app de tu marca.")));
  else if (pboOnly) out.push(card("cpu", T("Procesador"), T("Precision Boost Overdrive (PBO)"), 1,
    T("Entre un 1 y un 3% más en multinúcleo si tu refrigeración es buena. En juegos apenas se nota: lo que más sube los FPS con un Ryzen es la RAM (abajo)."),
    [T("En la BIOS, busca <b>Precision Boost Overdrive</b> (suele estar en AMD Overclocking o en Tweaker) y ponlo en <b>Enabled</b>."),
     T("Tu generación de Ryzen no tiene Curve Optimizer: con PBO activado ya está hecho. Guarda y pasa el test de CPU de OCCT 30 minutos.")],
    [tool("ryzen"), tool("occt")], T("En la BIOS, pon Precision Boost Overdrive en Auto o carga los valores por defecto (Load Optimized Defaults).")));
  else if (amdCpu && !pboCO) out.push(card("cpu", T("Procesador"), T("Tu procesador no tiene overclock automático"), 0,
    T("PBO y Curve Optimizer llegaron con los Ryzen 2000 y 5000. En el tuyo lo que más rinde es activar el perfil de la RAM (abajo) y tenerlo fresco."), [], [], ""));
  else if (lockedBoard) out.push(card("cpu", T("Procesador"), T("Tu placa no permite subir el multiplicador"), 0,
    T("Tu procesador es desbloqueado, pero las placas con chipset B o H no dejan cambiar el multiplicador (hace falta una Z). Lo que sí puedes hacer es activar el perfil de la RAM (abajo)."), [], [], ""));
  else if (amdCpu) out.push(card("cpu", T("Procesador"), T("Precision Boost Overdrive (PBO) y Curve Optimizer"), 1,
    T("Entre un 2 y un 5% más en multinúcleo y a menudo menos temperatura. En juegos suele notarse poco: lo que más sube los FPS con un Ryzen es la RAM (abajo)."),
    [T("En la BIOS, busca <b>Precision Boost Overdrive</b> (suele estar en AMD Overclocking o en Tweaker) y ponlo en <b>Enabled</b>."),
     T("En <b>Curve Optimizer</b> elige All Cores, signo <b>Negative</b> y magnitud <b>10</b>."),
     T("Guarda, arranca Windows y pasa el test de CPU de OCCT 30 minutos."),
     T("Si es estable, sube de 5 en 5 (15, 20…). Si se cuelga o reinicia, vuelve al último valor estable. Pocos procesadores pasan de 30.")],
    [tool("ryzen"), tool("occt")], T("En la BIOS, pon Precision Boost Overdrive en Auto o carga los valores por defecto (Load Optimized Defaults).")));
  else if (intelK) out.push(card("cpu", T("Procesador"), T("Multiplicador del procesador (modelos K)"), 2,
    T("Entre un 3 y un 8% más subiendo el multiplicador de los núcleos de rendimiento, si tu refrigeración aguanta."),
    [T("Primero actualiza la BIOS de tu placa: en Intel Core de 13.ª y 14.ª generación es imprescindible para evitar el problema de inestabilidad que Intel corrigió con microcódigo."),
     T("Abre Intel XTU (o la BIOS) y sube el multiplicador de los P-cores de 1 en 1 (100 MHz cada vez)."),
     T("Tras cada subida, pasa el test de CPU de OCCT 30 minutos y vigila que no pase de 90 °C."),
     T("Cuando se cuelgue o se caliente de más, vuelve al último paso estable. No subas el voltaje si no sabes lo que haces.")],
    [tool("xtu"), tool("occt")], T("En XTU pulsa Reset o, en la BIOS, carga los valores por defecto.")));
  else out.push(card("cpu", T("Procesador"), T("Tu procesador no permite subir el multiplicador"), 0,
    T("Solo los Intel terminados en K, KF o KS se pueden subir. En el tuyo lo que más rinde es activar el perfil de la RAM (abajo) y tenerlo fresco para que mantenga su turbo."), [], [], ""));
  // Gráfica
  if (/nvidia|geforce|quadro/i.test(gpu)) out.push(card("gpu", T("Gráfica"), T("Overclock y undervolt de la gráfica"), 1,
    T("Entre un 3 y un 8% más de FPS. El undervolt (mismo rendimiento con menos voltaje) baja la temperatura y el ruido."),
    [...(nvAuto ? [T("La forma más fácil: en la NVIDIA App, Rendimiento → <b>Ajuste automático</b>. Prueba tu gráfica y aplica un overclock seguro sola.")] : []),
     ...(laptop ? [T("En un portátil el límite de energía viene fijado y hay poco margen: vigila que la gráfica no pase de 85 °C.")] : []),
     T("A mano, con MSI Afterburner: sube Power Limit al máximo y Core Clock de +15 en +15 MHz."),
     T("Tras cada subida, juega 15 minutos a algo exigente. Si ves fallos gráficos o el juego se cierra, baja 30 MHz."),
     T("Luego la memoria (Memory Clock) de +100 en +100. Si los FPS bajan en vez de subir, te pasaste: la memoria corrige errores y pierde rendimiento.")],
    [...(nvAuto ? [tool("nvapp")] : []), tool("afterburner")], nvAuto ? T("En Afterburner pulsa Reset; en la NVIDIA App, desactiva el ajuste automático.") : T("En Afterburner pulsa Reset."),
    T("Si un ajuste falla, el driver se reinicia solo y vuelve a los valores de fábrica: no se rompe nada.")));
  else if (/\barc\b/i.test(gpu)) out.push(card("gpu", T("Gráfica"), T("Ajuste de rendimiento de Intel Arc"), 1,
    T("Unos pocos FPS más. Las Arc tienen poco margen, pero el ajuste es sencillo y seguro."),
    [T("Abre Intel Graphics Software (o Arc Control en versiones antiguas) y entra en Rendimiento → Ajuste de rendimiento."),
     T("Sube el límite de energía al máximo y el «GPU Performance Boost» de 5 en 5."),
     T("Tras cada cambio, juega 15 minutos a algo exigente. Si se cierra el juego o el driver se reinicia, vuelve al último valor estable.")],
    [tool("arc")], T("En el mismo panel, pulsa Restablecer."),
    T("Si un ajuste falla, el driver se reinicia solo y vuelve a los valores de fábrica: no se rompe nada.")));
  else if (gpu) out.push(card("gpu", T("Gráfica"), T("Overclock y undervolt de la gráfica"), 1,
    T("Entre un 3 y un 8% más de FPS. El undervolt (mismo rendimiento con menos voltaje) baja la temperatura y el ruido."),
    [T("La forma más fácil: en AMD Software (Adrenalin), Rendimiento → Ajuste → elige <b>Undervolt GPU</b> u <b>Overclock GPU</b>."),
     T("A mano, en Ajuste manual: sube el límite de energía al máximo y baja el voltaje de 10 en 10 mV."),
     T("Tras cada cambio, juega 15 minutos a algo exigente. Si se cierra el juego o el driver se reinicia, vuelve al último valor estable.")],
    [tool("adrenalin")], T("En Adrenalin, en Ajuste, pulsa Restablecer."),
    T("Si un ajuste falla, el driver se reinicia solo y vuelve a los valores de fábrica: no se rompe nada.")));
  else out.push(card("gpu", T("Gráfica"), T("Overclock y undervolt de la gráfica"), 0,
    T("No detectamos una gráfica dedicada de NVIDIA o AMD. Las gráficas integradas apenas ganan con overclock."), [], [], ""));
  // RAM
  const ramSteps = [T("Paso 1, imprescindible: activa <b>{p}</b> en la BIOS. Ahora mismo: {state}.", { p: profile, state: `<b>${xmpOn === true ? T("activado") : xmpOn === false ? T("desactivado") : T("sin datos")}</b>` })];
  if (am5 && ddr5) ramSteps.push(T("Con DDR5 en AM5, activa también <b>Memory Context Restore</b> si tu BIOS lo ofrece: el PC arranca en segundos en vez de entrenar la RAM cada vez."),
    T("En Ryzen 7000 y 9000, el punto dulce es DDR5-6000 con el controlador a la misma velocidad (UCLK = MEMCLK, 1:1)."));
  ramSteps.push(T("Avanzado: bajar timings o subir velocidad a mano. Cada cambio necesita al menos 30 minutos de test de memoria (OCCT, modo Memoria). Un error de RAM puede corromper archivos sin avisar."));
  if (laptop) out.push(card("ram", "RAM", T("Velocidad y timings de la RAM"), 0,
    T("En portátiles la velocidad y los timings los fija el fabricante: no hay XMP/EXPO ni ajuste manual. Lo que sí ayuda es tener dos módulos (doble canal) en vez de uno."), [], [], ""));
  else out.push(card("ram", "RAM", T("Velocidad y timings de la RAM"), 2,
    T("Activar {p} da entre un 5 y un 15% más en juegos que dependen del procesador. Ajustar timings a mano suma un 3–8% más, pero es lo más lento de probar.", { p: profile }),
    ramSteps, [`<button class="btn sm" data-go="bios">${icon("board")} ${T("Ir a BIOS y RAM")}</button>`, tool("occt")],
    T("Desactiva {p} o carga los valores por defecto. Si el PC no arranca, la placa vuelve sola a valores seguros tras varios intentos; si no, usa Clear CMOS.", { p: profile })));
  // Ventiladores
  if (laptop) out.push(card("pulse", T("Ventiladores"), T("Curva de ventiladores"), 1,
    T("No da FPS directamente, pero un equipo fresco mantiene el turbo más tiempo. Y puedes tenerlo en silencio cuando no juegas."),
    [T("En portátiles, los ventiladores los controla la app de tu marca: elige su modo Rendimiento o Turbo.")], [], ""));
  else out.push(card("pulse", T("Ventiladores"), T("Curva de ventiladores"), 1,
    T("No da FPS directamente, pero un equipo fresco mantiene el turbo más tiempo. Y puedes tenerlo en silencio cuando no juegas."),
    [T("En la BIOS (Q-Fan, Smart Fan o Fan Xpert según la marca) o con FanControl desde Windows."),
     T("Una curva que funciona bien: suave hasta 50 °C, sube poco a poco y llega al 100% a 85 °C."),
     T("Los ventiladores de la caja, mejor según la temperatura de la gráfica: es la que más calor mete al jugar."),
     T("Para el ventilador de la gráfica, usa la curva de MSI Afterburner o de Adrenalin.")],
    [tool("fancontrol")], T("En la BIOS elige el perfil Standard, o cierra FanControl.")));
  const hw = [cpu, gpu, ram.length ? `${conf} MT/s ${ram[0]?.ddr || ""}`.trim() : ""].filter(Boolean).map(esc).join(" · ");
  $("#oc-list").innerHTML = `
    <div class="card oc-rules">
      <div class="row between wrap gap"><h3>${T("Antes de empezar")}</h3><button class="btn sm" data-go="mediciones">${icon("pulse")} ${T("Ir a Mediciones")}</button></div>
      ${hw ? `<div class="small muted">${T("Guía para tu equipo: {hw}.", { hw })}</div>` : ""}
      <ol class="oc-steps">${[T("Un cambio cada vez. Si cambias tres cosas y falla, no sabrás cuál fue."), T("Mide antes y después en Mediciones: si los FPS no suben, ese cambio no vale la pena."),
        T("Vigila las temperaturas con HWiNFO mientras pruebas."), T("Tras cada cambio, pasa un test de estabilidad (OCCT) y juega un rato. Un PC que se cuelga una vez por semana no es estable.")].map((x) => `<li>${x}</li>`).join("")}</ol>
      <div class="row gap wrap oc-tools">${tool("hwinfo")}${tool("occt")}</div>
      <div class="note-warn">${icon("warn")} ${T("AMD e Intel avisan de que el overclock del procesador puede no estar cubierto por la garantía.")}</div>
    </div>
    <div class="grid cols2 oc-grid">${out.join("")}</div>`;
  // Solo la primera vez: la lista se rehace en cada visita y si no, las tarjetas volvían a subir cada vez.
  if (!$("#oc-list").dataset.done) { $("#oc-list").dataset.done = "1"; stagger($("#oc-list .oc-grid")); }
}

// ───────────────────────── Rycerz eSports ─────────────────────────
function loadRycerz() {
  const links = [];
  if (PARTNER.instagram) links.push(`<button class="btn" data-url="${esc(PARTNER.instagram)}">${icon("insta")} Instagram</button>`);
  if (PARTNER.discord) links.push(`<button class="btn" data-url="${esc(PARTNER.discord)}">${icon("discord")} Discord</button>`);
  $("#partner-links").innerHTML = links.join("");
  renderReady();
}

/** Lista de comprobación competitiva a partir del diagnóstico real del equipo. */
function renderReady() {
  const s = state.sys;
  if (!s) return;
  const st = (id) => state.status[id]?.state === "on";
  const drivers = driverAges();
  const plan = (s.power_name || "").toLowerCase();
  const JEDEC = [2133, 2400, 2666, 4800];
  const lat = state.latency;
  const rs = ramSpeedCheck(s);
  const preferBalanced = isDualCcdX3d(s) || isCoreUltra(s);
  const perfPlan = /rendimiento|performance|optimaizer/.test(plan) && !/equilibrado|balanced/.test(plan);
  const dispList = Array.isArray(s.displays) && s.displays.length ? s.displays : (s.refresh_hz ? [{ hz: s.refresh_hz, max_hz: s.refresh_max }] : []);
  const dispOk = dispList.length ? dispList.every((m) => m.max_hz <= m.hz + 1) : null;
  const checks = [
    { ok: dispOk, t: T("Monitor a su frecuencia máxima"), d: dispList.length ? dispList.map((m) => `${m.name ? m.name + ": " : ""}${m.hz} / ${m.max_hz} Hz`).join(" · ") : T("No se pudo leer la pantalla."), act: `<button class="btn sm" data-run="display_settings">${T("Ajustar")}</button>` },
    { ok: rs ? rs.lvl === "good" : null, t: T("RAM con XMP / EXPO"), d: rs ? rs.t : T("Funciona a {now} MHz. Se activa en la BIOS (perfil XMP, EXPO o DOCP).", { now: s.ram_configured || "?" }), act: `<button class="btn sm" data-go="bios">${T("Ver cómo")}</button>` },
    ...(s.rebar?.supported && !s.is_laptop ? [{ ok: !!s.rebar.enabled, t: "Resizable BAR / SAM", d: s.rebar.enabled ? T("Activado en {gpu}.", { gpu: s.rebar.gpu }) : T("Desactivado en {gpu}: actívalo en la BIOS.", { gpu: s.rebar.gpu }), act: `<button class="btn sm" data-go="bios">${T("Ver cómo")}</button>` }] : []),
    { ok: drivers.length ? drivers.every((g) => g.days <= 180) : null, t: T("Driver de gráfica al día"), d: drivers.length ? drivers.map((g) => `${g.short}: ${g.date}`).join(" · ") : T("Sin gráfica dedicada detectada."), act: drivers[0] ? `<button class="btn sm" data-url="${drivers[0].url}">${T("Descargar")}</button>` : "" },
    { ok: s.game_mode === 1 || st("game_mode_on"), t: T("Modo Juego de Windows activado"), d: T("Prioriza el juego frente a tareas de fondo."), act: `<button class="btn sm" data-go="ajustes">${T("Ajustes")}</button>` },
    { ok: s.game_dvr === 0 || st("game_dvr_off"), t: T("Sin grabación en segundo plano"), d: T("La Game Bar no debe estar grabando mientras compites."), act: `<button class="btn sm" data-go="perfiles">${T("Optimizar")}</button>` },
    { ok: s.hags === 2 || st("hags_on"), t: T("Programación de GPU por hardware (HAGS)"), d: T("Menos latencia y necesaria para Frame Generation."), act: `<button class="btn sm" data-go="ajustes">${T("Ajustes")}</button>` },
    { ok: s.is_laptop ? !!s.on_ac : preferBalanced ? !perfPlan : perfPlan, t: s.is_laptop ? T("Portátil enchufado") : preferBalanced ? T("Plan de energía adecuado para tu CPU") : T("Plan de energía de alto rendimiento"), d: s.is_laptop ? T("Con batería el portátil reduce mucho la potencia.") : T("Plan actual: {name}.", { name: s.power_name || "?" }), act: s.is_laptop || preferBalanced ? "" : `<button class="btn sm" data-go="perfiles">${T("Optimizar")}</button>` },
    { ok: lat ? lat.level === "ok" : null, t: T("Conexión estable"), d: lat ? lat.rows.map(([k, v]) => `${k.split(" ")[0]}: ${v}`).join(" · ") : T("Mide tu ping, variación y paquetes perdidos."), act: `<button class="btn sm" data-run="latency">${T("Medir")}</button>` },
  ];
  const done = checks.filter((c) => c.ok === true).length;
  $("#ready-list").innerHTML = checks.map((c) => `
    <div class="diag ${c.ok === true ? "good" : c.ok === false ? "warn" : ""}">
      <span class="tag">${c.ok === true ? T("Listo") : c.ok === false ? T("Pendiente") : T("Sin datos")}</span>
      <div><div class="t">${c.t}</div><div class="d">${esc(c.d)}</div></div>
      <div>${c.ok === true ? "" : c.act || ""}</div>
    </div>`).join("");
  stagger($("#ready-list"));
  $("#ready-num").textContent = `${done}/${checks.length}`;
  $("#ready-arc").style.strokeDashoffset = 263.9 * (1 - done / checks.length);
  $("#ready-title").textContent = done === checks.length ? T("Listo para competir") : done >= checks.length - 2 ? T("Casi listo para competir") : T("Te faltan {n} puntos para competir al máximo", { n: checks.length - done });
}

// ───────────────────────── respaldo ─────────────────────────
async function loadApplied() {
  await loadProfileOperations();
  let ids;
  try { ids = await invoke("applied_tweaks"); }
  catch (e) { $("#applied-list").innerHTML = `<div class="card muted">${esc(String(e))}</div>`; return; }
  const items = ids.map((id) => state.catalog.tweaks.find((t) => t.id === id)).filter(Boolean);
  $("#applied-list").innerHTML = items.length ? items.map((t) => `
    <div class="tw on"><span style="color:var(--acc)">${icon("check")}</span><div><div class="name">${esc(t.name)}</div><div class="desc">${esc(t.description)}</div></div>
    <button class="btn sm" data-revert="${t.id}">${T("Revertir")}</button></div>`).join("")
    : `<div class="card muted">${T("Todavía no has aplicado ningún ajuste con Optimaizer.")}</div>`;
  $$("[data-revert]").forEach((b) => b.addEventListener("click", async () => {
    if (b.disabled || state.busy) return;
    b.disabled = true;
    await exclusive(async () => {
      const tweak = state.catalog.tweaks.find((x) => x.id === b.dataset.revert);
      const taskId = taskBegin(T("Restaurar ajuste: {name}", { name: tweak?.name || b.dataset.revert }), 1);
      const step = taskStepStart(taskId, tweak?.name || b.dataset.revert);
      const r = await invoke("revert_tweak", { id: b.dataset.revert }).catch((e) => ({ ok: false, message: String(e) }));
      taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot));
      taskFinish(taskId, r.ok ? "done" : "error", !!(r.ok && r.reboot));
      if (r.ok && r.restart_explorer) await invoke("restart_explorer").catch(() => toast(T("Reinicia el Explorador o tu PC para ver el cambio."), true));
      toast(r.message, !r.ok);
    });
    b.disabled = false;
    await refreshStatus().catch(() => {});
    loadApplied();
    renderScore();
  }));
  await loadTweakHistory(ids);
}
async function loadProfileOperations() {
  let box = $("#profile-operations");
  if (!box) {
    box = document.createElement("div");
    box.id = "profile-operations";
    box.className = "stack";
    $("#applied-list").before(box);
  }
  try {
    const operations = await invoke("profile_operations");
    box.innerHTML = operations.map((op) => {
      const pending = op.steps.filter((step) => !step.restored);
      if (!pending.length) return "";
      return `<article class="card"><h2>${esc(op.name)}</h2><p class="muted small">${esc(new Date(op.at * 1000).toLocaleString(LOCALE))}</p><ul>${op.steps.map((step) => `<li>${esc(state.catalog.tweaks.find((t) => t.id === step.id)?.name || step.id)} · ${step.restored ? T("Restaurado") : step.interrupted ? T("Requiere revisión individual") : T("Pendiente de restaurar")}</li>`).join("")}</ul><button class="btn" data-undo-operation="${esc(op.id)}">${T("Deshacer esta optimización")}</button></article>`;
    }).join("");
    box.querySelectorAll("[data-undo-operation]").forEach((button) => button.addEventListener("click", async () => {
      if (state.busy || !(await ask(T("Deshacer esta optimización"), T("Se restaurarán los valores previos de esta operación. Se omitirán los conflictos y los pasos interrumpidos. Los archivos eliminados no se recuperan."), T("Restaurar"), true))) return;
      state.busy = true;
      button.disabled = true;
      const task = taskBegin(T("Deshacer esta optimización"), operations.find((op) => op.id === button.dataset.undoOperation)?.steps.filter((step) => !step.restored).length || 1);
      try {
        const results = await invoke("profile_operation_undo", { operation: button.dataset.undoOperation });
        results.forEach((r) => {
          const step = taskStepStart(task, state.catalog.tweaks.find((t) => t.id === r.id)?.name || r.id);
          taskStepFinish(task, step, r.ok ? "done" : "error", r.ok && r.reboot);
        });
        taskFinish(task, results.some((r) => !r.ok) ? "partial" : "done", results.some((r) => r.ok && r.reboot));
        if (results.some((r) => r.ok && r.restart_explorer)) await invoke("restart_explorer").catch(() => {});
        const failed = results.filter((r) => !r.ok);
        if (failed.length) await ask(T("Requiere revisión individual"), failed.map((r) => r.id + " · " + (r.message === "EXTERNAL_CHANGE" ? T("El valor cambió después de aplicar. Se omitió para conservar ese cambio.") : r.message)).join("\n"), T("Aceptar"));
        await refreshStatus();
        await loadApplied();
        renderScore();
      } catch (e) { taskFinish(task, "error"); toast(String(e), true); }
      finally { state.busy = false; button.disabled = false; }
    }));
  } catch (e) { box.innerHTML = `<p class="muted">${esc(String(e))}</p>`; }
}
async function loadTweakHistory(appliedIds = []) {
  const box = $("#history-list");
  if (!box) return;
  let entries;
  try { entries = await invoke("tweak_history"); }
  catch (e) { box.innerHTML = `<div class="card muted">${esc(String(e))}</div>`; return; }
  const applied = new Set(appliedIds), latest = new Set();
  if (!entries.length) {
    box.innerHTML = `<div class="card muted">${T("Sin historial todavía. Los próximos cambios aparecerán aquí.")}</div>`;
    return;
  }
  box.innerHTML = entries.map((entry) => {
    const tweak = state.catalog?.tweaks.find((t) => t.id === entry.id);
    const name = tweak?.name || entry.id;
    const isLatest = !latest.has(entry.id);
    latest.add(entry.id);
    let action = "";
    if (isLatest && entry.operation === "apply" && applied.has(entry.id)) action = "restore";
    else if (isLatest && !entry.ok) action = "retry";
    const date = new Date(Number(entry.at) * 1000);
    const when = Number.isNaN(date.getTime()) ? "" : date.toLocaleString(LOCALE);
    const operation = entry.operation === "apply" ? T("Aplicación") : T("Restauración");
    return `<article class="history-row">
      <div class="history-main"><b>${esc(name)}</b><div class="history-meta"><span>${operation}</span><span>${esc(when)}</span></div></div>
      <div class="history-actions"><span class="history-state ${entry.ok ? "" : "failed"}">${T(entry.ok ? "Correcto" : "Error")}</span>
        ${entry.reboot ? `<span class="history-reboot">${T("Requiere reinicio")}</span>` : ""}
        ${action ? `<button class="btn sm" data-history-action="${action}" data-history-id="${esc(entry.id)}" data-operation="${esc(entry.operation)}">${T(action === "restore" ? "Restaurar" : "Reintentar")}</button>` : ""}
      </div></article>`;
  }).join("");
  $$("[data-history-action]", box).forEach((button) => button.addEventListener("click", async () => {
    if (button.disabled) return;
    const id = button.dataset.historyId, operation = button.dataset.operation, action = button.dataset.historyAction;
    const tweak = state.catalog?.tweaks.find((t) => t.id === id);
    let confirmed = false;
    if (action === "retry" && operation === "apply" && tweak?.confirm) {
      if (!(await ask(tweak.name, tweak.warning, T("Aplicar"), true))) return;
      confirmed = true;
    }
    if (state.busy) return toast(T("Espera a que termine lo que está en marcha."), true);
    button.disabled = true;
    state.busy = true;
    const taskId = taskBegin(T(action === "restore" ? "Restaurar ajuste: {name}" : "Reintentar ajuste: {name}", { name: tweak?.name || id }), 1);
    const step = taskStepStart(taskId, tweak?.name || id);
    try {
      const command = action === "restore" || operation === "revert" ? "revert_tweak" : "apply_tweak";
      const result = await invoke(command, { id, ...(confirmed ? { confirmed: true } : {}) });
      taskStepFinish(taskId, step, result.ok ? "done" : "error", !!(result.ok && result.reboot));
      taskFinish(taskId, result.ok ? "done" : "error", !!(result.ok && result.reboot));
      if (result.ok && result.restart_explorer) await invoke("restart_explorer").catch(() => {});
      state.busy = false;
      toast(result.message, !result.ok);
      await refreshStatus();
      await loadApplied();
      renderScore();
    } catch (e) {
      taskStepFinish(taskId, step, "error");
      taskFinish(taskId, "error");
      toast(String(e), true);
      button.disabled = false;
    } finally { state.busy = false; }
  }));
}
$("#history-refresh")?.addEventListener("click", () => loadApplied());
$("#revert-all").addEventListener("click", async () => {
  const btn = $("#revert-all");
  if (btn.disabled) return;
  if (state.busy) return toast(T("Espera a que termine lo que está en marcha."), true);
  btn.disabled = true; // desde el primer clic: un doble clic ya no abre dos ventanas ni revierte dos veces
  const ids = await invoke("applied_tweaks").catch(() => []);
  if (!ids.length) { btn.disabled = false; return toast(T("No hay nada que revertir")); }
  if (!(await ask(T("Revertir todo"), T("Se restaurarán {n} ajustes a su valor original.", { n: ids.length }), T("Revertir todo"), true))) { btn.disabled = false; return; }
  if (state.busy) { btn.disabled = false; return toast(T("Espera a que termine lo que está en marcha."), true); }
  state.busy = true; // nada de actualizarse, cambiar de idioma ni marcar interruptores a mitad
  const taskId = taskBegin(T("Revertir {n} ajustes", { n: ids.length }), ids.length + 1);
  let fails = 0, explorer = false, reboot = false;
  try {
    for (const id of ids) {
      const tweak = state.catalog.tweaks.find((t) => t.id === id);
      const step = taskStepStart(taskId, tweak?.name || id);
      const r = await invoke("revert_tweak", { id }).catch(() => ({ ok: false }));
      taskStepFinish(taskId, step, r.ok ? "done" : "error", !!(r.ok && r.reboot));
      if (!r.ok) fails++;
      explorer ||= r.ok && r.restart_explorer;
      reboot ||= r.ok && r.reboot;
    }
    if (explorer) {
      const step = taskStepStart(taskId, T("Reiniciar el Explorador de Windows"));
      await invoke("restart_explorer").then(() => taskStepFinish(taskId, step, "done")).catch(() => taskStepFinish(taskId, step, "warning"));
    }
    taskFinish(taskId, fails ? (fails < ids.length ? "partial" : "error") : "done", reboot);
  } finally {
    if (taskStore.items.find((x) => x.id === taskId)?.status === "running") taskFinish(taskId, "error", reboot);
    btn.disabled = false;
    state.busy = false;
  }
  toast(fails ? T("{n} ajustes no se pudieron revertir", { n: fails }) : T("Todo restaurado. Reinicia para completar."), !!fails);
  await refreshStatus();
  loadApplied();
  renderScore();
});
$("#rp-btn").addEventListener("click", async () => {
  $("#rp-btn").disabled = true;
  try { toast(await invoke("create_restore_point")); } catch (e) { toast(String(e), true); }
  $("#rp-btn").disabled = false;
});
$("#export-cfg")?.addEventListener("click", async () => {
  const ids = await invoke("applied_tweaks").catch(() => []);
  if (!ids.length) return toast(T("Todavía no tienes ajustes aplicados para exportar."));
  const payload = { app: "Optimaizer", version: state.version || "1.0", date: new Date().toISOString().slice(0, 10), tweaks: ids };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = `optimaizer-ajustes-${payload.date}.json`;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 2000);
  toast(T("Exportados {n} ajustes.", { n: ids.length }));
});
let supportReportData = null;
let supportDiagnostic = null;
function renderSupportReport() {
  if (!supportReportData) return;
  const selected = new Set($$("[data-report-section]:checked").map((input) => input.dataset.reportSection));
  const { sys: s, applied, history } = supportReportData;
  const lines = [`Optimaizer v${state.version || "?"} · ${T("Informe técnico")}`, `${T("Fecha")}: ${new Date().toLocaleDateString(LOCALE)}`, ""];
  const section = (title, rows) => { lines.push(title, ...rows.map(([label, value]) => `  ${label}: ${value}`), ""); };
  if (selected.has("diagnostic") && supportDiagnostic) section(T("Diagnóstico de la tarea"), [
    [T("Estado"), supportDiagnostic.status],
    [T("Reinicio pendiente"), supportDiagnostic.reboot ? T("Sí") : T("No")],
    ...supportDiagnostic.steps.map((step) => [String(step.index), step.status + (step.status === "error" ? " · " + step.code : "")]),
  ]);
  if (selected.has("hardware")) {
    const displays = (s.displays || []).map((d) => `${d.width}x${d.height}@${d.hz || "?"}/${d.max_hz || "?"}Hz`).join(", ") || (s.resolution ? `${s.resolution}@${s.refresh_hz || "?"}Hz` : "?");
    section(T("Hardware"), [
      [T("Procesador"), `${s.cpu || "?"} (${s.cores || "?"}c/${s.threads || "?"}t)`],
      [T("Gráficas"), (s.gpus || []).join(" + ") || "?"],
      [T("Memoria"), `${fmtBytes(s.ram_total || 0)} · ${s.ram_modules || "?"} ${T("módulos")} · ${s.ram_configured || s.ram_speed || "?"} MT/s`],
      [T("Disco"), `${s.disk_type || "?"} (${fmtBytes(s.disk_free || 0)} ${T("libres de")} ${fmtBytes(s.disk_total || 0)})`],
      [T("Pantalla"), displays],
    ]);
  }
  if (selected.has("system")) section(T("Windows y Optimaizer"), [
    [T("Sistema"), `${s.os || "?"} ${s.display_version || ""} (${s.build || "?"}.${s.ubr || 0}) · ${s.is_laptop ? T("Portátil") : T("Escritorio")}`],
    [T("Plan de energía"), s.power_name || "?"],
    [T("HAGS / HVCI"), `${s.hags === 2 ? "ON" : "OFF"} / ${s.hvci_running ? "ON" : "OFF"}`],
  ]);
  if (selected.has("tweaks")) {
    const names = applied.map((id) => state.catalog?.tweaks?.find((t) => t.id === id)?.name || id);
    section(T("Ajustes aplicados"), [[T("Total"), String(names.length)], ...(names.length ? [[T("Lista"), names.join(", ")]] : [])]);
  }
  if (selected.has("fps")) {
    const latest = new Map();
    for (const r of history) latest.set(r.exe, r);
    const results = [...latest.values()].sort((a, b) => b.at - a.at).slice(0, 5);
    lines.push(T("Mediciones de juegos"));
    if (!results.length) lines.push(`  ${T("No hay mediciones guardadas.")}`);
    else for (const r of results) lines.push(`  ${r.exe} · ${r.context || T("Contexto no registrado")} · ${fmtNum(r.avg_fps, 0)} FPS · ${fmtNum(r.low1_fps, 0)} ${T("1% bajo")}${r.frametime_p95_ms > 0 ? ` · P95 ${fmtNum(r.frametime_p95_ms, 1)} ms` : ""}`);
    lines.push("");
  }
  if (!selected.size) lines.push(T("No seleccionaste datos adicionales."));
  $("#support-report-preview").textContent = lines.join("\n").trim();
}
async function prepareSupportReport(diagnostic = null) {
  supportDiagnostic = diagnostic;
  $('[data-report-section="diagnostic"]').checked = !!diagnostic;
  const card = $("#support-report");
  card.classList.remove("hidden");
  try {
    const [applied, fps] = await Promise.all([invoke("applied_tweaks").catch(() => []), invoke("fps_game_status").catch(() => ({ history: [] }))]);
    supportReportData = { sys: state.sys || {}, applied, history: fps.history || [] };
    renderSupportReport();
    card.scrollIntoView({ behavior: motionOK() ? "smooth" : "auto", block: "start" });
  } catch (e) { card.classList.add("hidden"); toast(String(e), true); }
}
$("#copy-report")?.addEventListener("click", () => prepareSupportReport());
$("#support-report-close")?.addEventListener("click", () => $("#support-report").classList.add("hidden"));
$$('[data-report-section]').forEach((input) => input.addEventListener("change", renderSupportReport));
$("#support-report-copy")?.addEventListener("click", async () => {
  try { await navigator.clipboard.writeText($("#support-report-preview").textContent); toast(T("Informe copiado al portapapeles.")); }
  catch { toast(T("No se pudo acceder al portapapeles. Puedes seleccionar y copiar la vista previa."), true); $("#support-report-preview").focus(); }
});
$("#support-report-download")?.addEventListener("click", () => {
  const blob = new Blob([$("#support-report-preview").textContent], { type: "text/plain;charset=utf-8" });
  const a = document.createElement("a"), url = URL.createObjectURL(blob);
  a.href = url; a.download = `optimaizer-informe-${new Date().toISOString().slice(0, 10)}.txt`; a.click();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
  toast(T("Informe descargado."));
});

// ───────────────────────── actualizaciones automáticas ─────────────────────────
const RELEASES = "https://github.com/syaxag/optimaizer/releases/latest";
/** Busca una versión nueva en GitHub. Al abrir la app se instala sola (con 8 s para posponerla). */
// ───────────────────────── prueba antes / después ─────────────────────────
// [clave, nombre, unidad, mejor ("low" = menos es mejor), decimales]
// ───────────────────────── Mediciones: pasos guiados ─────────────────────────
/** Cada paso: [hecho, título, explicación, botón opcional]. El primero sin hacer es el que toca ahora. */
function benchGuide() {
  const st = state.bench || {};
  const b = !!st.before, a = !!st.after;
  const optimized = a || !!st.pending_after;
  const rebooted = a || !!st.after_due;
  return [
    [b, T("Mide el antes"), T("Con tu PC como está ahora. Unos 35 segundos: no lo uses mientras.")],
    [optimized, T("Optimiza"), T("Aplica un perfil en Optimizar."), `<button class="btn sm" data-go="perfiles">${T("Ir a Optimizar")}</button>`],
    [rebooted, T("Reinicia"), T("Algunos ajustes solo se completan al reiniciar. Al minuto de entrar, Optimaizer se abre solo.")],
    [a, T("Mide el después"), T("Se mide solo al abrirse tras reiniciar. Si no, pulsa «Medir el después». Verás qué mejoró y cuánto.")],
  ];
}

function fpsgGuide() {
  const st = state.fpsg || {};
  const hist = st.history || [];
  const per = {};
  hist.forEach((r) => (per[r.exe] = (per[r.exe] || 0) + 1));
  const measured = hist.length > 0, compared = Object.values(per).some((n) => n > 1);
  const busy = st.state === "waiting" || st.state === "recording";
  const inGame = st.state === "recording" || (st.state === "waiting" && !!st.seen);
  return [
    [busy || measured, T("Elige tu juego"), T("Pulsa «Medir en mi juego». Si no sale en la lista, escribe su .exe.")],
    [busy ? inGame : measured, T("Entra en partida"), T("Abre el juego y empieza a jugar. Optimaizer te avisa cuando lo ve.")],
    [!busy && measured, T("Pulsa Ctrl+Mayús+F10"), T("Se miden 60 segundos mientras juegas: un pitido al empezar y dos al acabar.")],
    [!busy && compared, T("Optimiza y repite"), T("Tras optimizar y reiniciar, mide otra vez en la misma escena y compara.")],
  ];
}

function guideHtml(steps) {
  const now = steps.findIndex((x) => !x[0]);
  return steps.map(([done, t, d, act], i) =>
    `<li class="${done ? "done" : i === now ? "now" : ""}"${i === now ? ' aria-current="step"' : ""}><b>${t}</b>${d}${i === now && act ? `<div>${act}</div>` : ""}</li>`).join("");
}

/** Resumen en el Panel: el último resultado de cada prueba y el siguiente paso. */
function renderMeasSum() {
  const el = $("#meas-sum");
  if (!el) return;
  const st = state.bench || {};
  let bench = T("Aún no has medido tu PC.");
  if (st.before && st.after) {
    const [B, A] = benchPair(st.before, st.after);
    const idx = benchIndex(B, A);
    const fpsDl = benchDelta(B.fps_avg, A.fps_avg);
    bench = (idx == null ? T("Comparación lista.")
      : `${T("Índice")} <b>${fmtNum(idx, 0)}</b> <span class="${idx >= 100 ? "up" : "down"}">(${idx >= 100 ? "+" : ""}${fmtNum(idx - 100, 1)}%)</span>`)
      + (fpsDl != null ? ` · FPS ${fmtNum(B.fps_avg, 0)} → <b>${fmtNum(A.fps_avg, 0)}</b>` : "");
  } else if (st.before) bench = T("Ya tienes el antes. Falta el después.");

  const fg = state.fpsg || {};
  const hist = fg.history || [];
  const last = hist[hist.length - 1];
  let fps = T("Aún no has medido ningún juego.");
  if (fg.state === "waiting" || fg.state === "recording") fps = T("Midiendo {exe}…", { exe: esc(fg.exe || T("tu juego")) });
  else if (last) {
    const first = hist.find((r) => r.exe === last.exe);
    fps = T("{exe}: <b>{fps}</b> FPS de media", { exe: esc(last.exe), fps: fmtNum(last.avg_fps, 0) }) + (first !== last ? T(" (la primera vez, {fps})", { fps: fmtNum(first.avg_fps, 0) }) : "");
  }

  const nb = benchGuide().find((x) => !x[0]), nf = fpsgGuide().find((x) => !x[0]);
  const next = nb ? `${T("Antes y después")}: <b>${nb[1]}</b>` : nf ? `${T("FPS en tus juegos")}: <b>${nf[1]}</b>` : T("Lo tienes todo medido. Vuelve a medir cuando cambies algo.");
  el.innerHTML = `<div><div class="k">${T("Antes y después")}</div><div class="v">${bench}</div></div>
    <div><div class="k">${T("FPS en tus juegos")}</div><div class="v">${fps}</div></div>
    <div class="next-step"><span>${T("Siguiente paso")} · ${next}</span><button class="btn sm primary" data-go="mediciones">${T("Ir a Mediciones")}</button></div>`;
}

function renderGuides() {
  const paint = (el, steps, key) => {
    if (!el) return;
    const now = steps.map((x) => (x[0] ? 1 : 0));
    const prev = state[key];
    el.innerHTML = guideHtml(steps);
    if (prev) now.forEach((d, i) => { if (d && !prev[i]) el.children[i]?.classList.add("just"); });
    state[key] = now;
  };
  paint($("#bench-guide"), benchGuide(), "guideBench");
  paint($("#fpsg-guide"), fpsgGuide(), "guideFps");
  renderMeasSum();
}

// ───────────────────────── FPS en tus juegos (PresentMon) ─────────────────────────
/** Mide el juego real: se empieza a escuchar antes de abrirlo, en partida se pulsa Ctrl+Mayús+F10 y se miden 60 s. */
const FPSG_NOISE = 0.05; // entre partidas los FPS varían algo: por debajo de un 5% no se marca como cambio
async function loadFpsGame() {
  if (!$("#fpsgame")) return;
  let st;
  try { st = await invoke("fps_game_status"); } catch { $("#fpsgame").innerHTML = `<div class="muted">${T("No se pudo preparar la medición de juegos.")}</div>`; return; }
  const prev = state.fpsg?.state;
  state.fpsg = st;
  // Al terminar una medición: aviso con el resultado o el error.
  if (prev && prev !== "idle" && st.state === "idle" && st.last) {
    if (st.last.ok) toast(T("{exe}: {avg} FPS de media, {low} en el 1% más bajo.", { exe: st.last.ok.exe, avg: fmtNum(st.last.ok.avg_fps, 0), low: fmtNum(st.last.ok.low1_fps, 0) }));
    else if (st.last.error) toast(st.last.error, true);
  }
  await renderFpsGame();
  clearTimeout(state.fpsgTimer);
  if (st.state !== "idle") state.fpsgTimer = setTimeout(loadFpsGame, 1000);
}

async function fpsGameCandidates() {
  const names = new Set();
  try { (await invoke("auto_game_status")).games.forEach((g) => names.add(g.exe)); } catch {}
  try { (await installedGames()).forEach((g) => g.exe && names.add(g.exe.toLowerCase())); } catch {}
  (state.fpsg?.history || []).forEach((r) => names.add(r.exe));
  try { (await invoke("list_game_processes")).forEach((p) => p.ProcessName && names.add(p.ProcessName.toLowerCase() + ".exe")); } catch {}
  ["optimaizer.exe", "explorer.exe", "msedgewebview2.exe", "applicationframehost.exe", "textinputhost.exe", "systemsettings.exe"].forEach((n) => names.delete(n));
  return [...names].sort();
}

function fpsSparkline(series) {
  if (!Array.isArray(series) || series.length < 3) return "";
  const min = Math.min(...series), max = Math.max(...series);
  const span = Math.max(10, max - min);
  const pts = series.map((v, i) => {
    const x = ((i / (series.length - 1)) * 116 + 2).toFixed(1);
    const y = (22 - ((v - min) / span) * 18).toFixed(1);
    return `${x},${y}`;
  }).join(" ");
  return `<svg class="spark" viewBox="0 0 120 24" aria-hidden="true"><polyline points="${pts}" /></svg>`;
}
function frametimeSparkline(series, previous = []) {
  if (!Array.isArray(series) || series.length < 3) return `<span class="muted small">${T("Sin curva de frametime")}</span>`;
  const values = [...series, ...(previous.length >= 3 ? previous : [])];
  const min = Math.min(...values), max = Math.max(...values), span = Math.max(.2, max - min);
  const points = (data) => data.map((v, i) => `${((i / (data.length - 1)) * 116 + 2).toFixed(1)},${(28 - ((v - min) / span) * 22).toFixed(1)}`).join(" ");
  const oldLine = previous.length >= 3 ? `<polyline class="previous" points="${points(previous)}" />` : "";
  return `<svg class="frametime-spark" viewBox="0 0 120 32" role="img" aria-label="${T("Frametime P95 por segundo, en milisegundos")}"><title>${T("Frametime P95 por segundo, en milisegundos")}</title>${oldLine}<polyline class="latest" points="${points(series)}" /></svg>`;
}

function boundBadge(bound) {
  if (bound === "cpu") return `<span class="badge care" title="${T("El procesador estuvo ocupado casi todo el tiempo de dibujo: optimizar Windows y cerrar procesos de fondo es lo que más ayuda aquí.")}">${T("Límite: CPU")}</span>`;
  if (bound === "gpu") return `<span class="badge" title="${T("La tarjeta gráfica llevó el peso: bajar sombras/resolución o usar DLSS/FSR subirá más los FPS.")}">${T("Límite: GPU")}</span>`;
  if (bound === "cap") return `<span class="badge" title="${T("V-Sync o un límite de FPS mantuvo los fotogramas fijos.")}">${T("V-Sync / Tope")}</span>`;
  return "";
}

async function renderFpsGame() {
  const el = $("#fpsgame"), st = state.fpsg;
  renderGuides();
  if (st.state === "processing") {
    el.dataset.sig = "processing";
    el.innerHTML = `<div class="bench-top" role="status">${T("Procesando los fotogramas y cerrando la captura…")}</div>`;
    return;
  }
  if (st.state === "waiting" || st.state === "recording") {
    const rec = st.state === "recording";
    // Se consulta cada segundo: solo se redibuja si cambia algo más que la cuenta atrás (si no, un clic a medias
    // en «Empezar ya» o «Cancelar» se perdería y el foco del teclado saltaría).
    const sig = [st.state, st.seen, st.exe, st.context, st.hotkey_ok].join("|");
    if (el.dataset.sig === sig) {
      const left = el.querySelector(".fpsg-left");
      if (left) left.textContent = st.seconds_left;
      return;
    }
    el.dataset.sig = sig;
    const noHotkey = !rec && st.hotkey_ok === false
      ? `<br><span class="warn small">${T("Ctrl+Mayús+F10 la está usando otro programa. Cuando estés jugando, vuelve aquí y pulsa «Empezar ya».")}</span>` : "";
    el.innerHTML = `<div class="bench-top"><div class="txt">${rec
      ? T("<b>Midiendo {exe}…</b> quedan {s} s. Sigue jugando normal; oirás dos pitidos al terminar.", { exe: esc(st.exe), s: `<span class="fpsg-left">${st.seconds_left}</span>` })
      : T("<b>Listo para medir {exe}.</b> Ábrelo y entra en partida. Cuando estés jugando, pulsa <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>F10</kbd>: se miden 60 s (un pitido al empezar, dos al acabar).", { exe: esc(st.exe) })
        + `<br><span class="${st.seen ? "good" : "muted"}">${st.seen ? T("✔ Ya veo los fotogramas del juego.") : T("Esperando a que el juego dibuje algo…")}</span>` + noHotkey}${st.context ? `<br><span class="muted small">${T("Contexto")}: ${esc(st.context)}</span>` : ""}</div>
      <div class="acts">${rec ? "" : `<button class="btn" id="fpsg-mark"${st.seen ? "" : " disabled"}>${T("Empezar ya")}</button>`}<button class="btn link" id="fpsg-cancel">${T("Cancelar")}</button></div></div>`;
    $("#fpsg-mark")?.addEventListener("click", () => invoke("fps_game_mark").then(loadFpsGame).catch((e) => toast(String(e), true)));
    $("#fpsg-cancel").addEventListener("click", () => invoke("fps_game_cancel").then(() => { state.fpsg.state = "idle"; loadFpsGame(); }).catch((e) => toast(String(e), true)));
    return;
  }
  el.dataset.sig = "";
  const games = await fpsGameCandidates();
  const opts = games.map((g) => `<option value="${esc(g)}">${esc(g)}</option>`).join("");
  const byGame = {};
  (st.history || []).forEach((r) => (byGame[r.exe] ||= []).push(r));
  const day = (r) => new Date(r.at * 1000).toLocaleDateString(LOCALE, { day: "numeric", month: "short" });
  const chg = (a, b) => {
    const d = (b - a) / a;
    const cls = d > FPSG_NOISE ? "better" : d < -FPSG_NOISE ? "worse" : "same";
    return `<span class="${cls}">${Math.abs(d) <= FPSG_NOISE ? "≈" : (d > 0 ? "+" : "−") + fmtNum(Math.abs(d) * 100, 0) + "%"}</span>`;
  };
  const chgFrame = (a, b) => {
    if (!(a > 0) || !(b > 0)) return `<span class="muted">—</span>`;
    const d = (b - a) / a, cls = d < -FPSG_NOISE ? "better" : d > FPSG_NOISE ? "worse" : "same";
    return `<span class="${cls}">${Math.abs(d) <= FPSG_NOISE ? "≈" : (d > 0 ? "+" : "−") + fmtNum(Math.abs(d) * 100, 0) + "%"}</span>`;
  };
  const resultCell = (r) => `<div class="n sample-cell"><span>${fmtNum(r.avg_fps, 0)} · ${fmtNum(r.low1_fps, 0)} FPS</span><small>${T("Frametime P95")}: ${r.frametime_p95_ms > 0 ? `${fmtNum(r.frametime_p95_ms, 1)} ms` : "—"}</small><small title="${esc(r.context || T("Contexto no registrado"))}">${esc(r.context || T("Contexto no registrado"))}</small></div>`;
  const rows = Object.entries(byGame).map(([exe, rs]) => {
    const f = rs[0], l = rs[rs.length - 1], two = rs.length > 1;
    const contextChanged = two && (!f.context?.trim() || !l.context?.trim() || f.context.trim().toLocaleLowerCase() !== l.context.trim().toLocaleLowerCase());
    const median = fpsMedianSummary(rs, 3);
    const spark = fpsSparkline(l.series?.length ? l.series : f.series);
    const frameSpark = frametimeSparkline(l.frametime_series_p95_ms, two ? f.frametime_series_p95_ms : []);
    const bnd = boundBadge(l.bound || "") || '<span class="badge">' + T("Sin datos suficientes") + "</span>";
    const medianText = median?.avg_fps != null
      ? `<small class="fps-median">${T("Mediana de {n} pasadas comparables", { n: median.count })}: ${fmtNum(median.avg_fps, 0)} FPS · ${fmtNum(median.low1_fps, 0)} ${T("1% bajo")} · ${median.frametime_p95_ms != null ? fmtNum(median.frametime_p95_ms, 1) + " ms P95" : "P95 —"}</small>`
      : `<small class="fps-median muted">${T(median?.reason === "missing-context" ? "Añade el mapa, modo y calidad gráfica para calcular una mediana comparable." : "Repite la medición en el mismo contexto para calcular una mediana.")}</small>`;
    return `<div class="k" title="${esc(exe)}"><div class="row gap" style="flex-wrap:wrap"><span>${esc(exe)}</span>${bnd}<button class="btn link sm" data-fpsg-forget="${esc(exe)}" title="${T("Borrar las mediciones de este juego")}">×</button></div><small class="muted">${T("FPS por segundo")}</small>${spark}<small class="muted">${T("Frametime P95 por segundo")}</small>${frameSpark}${two && l.frametime_series_p95_ms?.length ? `<small class="frametime-legend"><i class="previous"></i>${T("Primera")} <i class="latest"></i>${T("Última")}</small>` : ""}</div>
      ${resultCell(f)}<div class="muted small">${day(f)}</div>
      ${two ? resultCell(l) : `<div class="n muted">—</div>`}<div class="muted small">${two ? day(l) : ""}</div>
      <div class="n sample-delta">${two ? `${T("Media")} ${chg(f.avg_fps, l.avg_fps)}<br>${T("1% bajo")} ${chg(f.low1_fps, l.low1_fps)}<br>${T("Frametime P95")} ${chgFrame(f.frametime_p95_ms, l.frametime_p95_ms)}${contextChanged ? `<small class="warning-text">${T("Los contextos son distintos; esta comparación no es directa.")}</small>` : ""}` : "—"}${medianText}</div>`;
  }).join("");
  el.innerHTML = `<div class="bench-top"><div class="txt">${T("Mide los FPS de tu juego de verdad, antes y después de optimizar. Usa <b>PresentMon</b> de Intel, que lee los fotogramas desde Windows sin inyectar nada en el juego.")}</div>
      <div class="acts"><select id="fpsg-exe" class="input">${opts}<option value="__otro">${T("Otro juego…")}</option></select>
      <input id="fpsg-other" class="input" placeholder="${T("nombre.exe")}" hidden />
      <input id="fpsg-context" class="input" maxlength="120" placeholder="${T("Contexto: mapa/modo y calidad gráfica")}" aria-label="${T("Contexto: mapa/modo y calidad gráfica")}" />
      <input id="fpsg-resolution" class="input" maxlength="20" placeholder="${T("Resolución del juego, por ejemplo 1920x1080")}" aria-label="${T("Resolución del juego, por ejemplo 1920x1080")}" />
      <input id="fpsg-quality" class="input" maxlength="40" placeholder="${T("Calidad gráfica y límite de FPS")}" aria-label="${T("Calidad gráfica y límite de FPS")}" />
      <button class="btn primary" id="fpsg-start">${icon("gauge")} ${T("Medir en mi juego")}</button></div></div>
    ${rows ? `<div class="bench-table"><div class="h">${T("Juego")}</div><div class="h n">${T("Primera")}</div><div class="h">${T("Fecha")}</div><div class="h n">${T("Última")}</div><div class="h">${T("Fecha")}</div><div class="h n">${T("Cambio")}</div>${rows}</div>` : ""}
    <div class="bench-note">${T("Para comparar bien, indica el mapa/modo y la calidad gráfica y repite esa escena. La gráfica superpone el P95 de frametime por segundo de la primera y la última medición; cuanto más bajo y estable, menos tirones. En FPS, los cambios menores al 5% suelen ser variación normal entre pasadas; una caída del frametime es una mejora.")} ${T("La mediana de FPS en tus juegos usa hasta las tres pasadas recientes con el mismo contexto.")}</div>`;
  const sel = $("#fpsg-exe"), other = $("#fpsg-other");
  try {
    const context = JSON.parse(localStorage.getItem("optimaizer.lastFpsContext.v1") || "{}");
    $("#fpsg-context").value = typeof context.scene === "string" ? context.scene : "";
    $("#fpsg-resolution").value = typeof context.resolution === "string" ? context.resolution : "";
    $("#fpsg-quality").value = typeof context.quality === "string" ? context.quality : "";
  } catch {}
  renderFpsReferences(el, byGame, st.history || []);
  sel.addEventListener("change", () => { other.hidden = sel.value !== "__otro"; if (!other.hidden) other.focus(); });
  if (!games.length) { sel.value = "__otro"; other.hidden = false; }
  $("#fpsg-start").addEventListener("click", async () => {
    let exe = sel.value === "__otro" ? other.value.trim() : sel.value;
    if (exe && !/\.exe$/i.test(exe)) exe += ".exe";
    if (!exe) { toast(T("Escribe el nombre del .exe del juego (lo ves en el Administrador de tareas → Detalles)."), true); return; }
    const scene = $("#fpsg-context").value.trim(), resolution = $("#fpsg-resolution").value.trim(), quality = $("#fpsg-quality").value.trim();
    if (!scene || !/^\d{3,5}\s*[x×]\s*\d{3,5}$/i.test(resolution) || !quality) return toast(T("Indica la escena, la resolución y la calidad para comparar las pasadas."), true);
    const context = [scene, resolution.replace(/\s/g, "").replace("×", "x").toLowerCase(), quality].join(" · ");
    if (context.length > 120) return toast(T("El contexto completo debe tener como máximo 120 caracteres."), true);
    try {
      await invoke("fps_game_start", { exe, context });
      localStorage.setItem("optimaizer.lastFpsContext.v1", JSON.stringify({ scene, resolution, quality }));
    } catch (e) { toast(String(e), true); return; }
    state.fpsg.state = "waiting";
    loadFpsGame();
  });
  el.querySelectorAll("[data-fpsg-forget]").forEach((b) => b.addEventListener("click", async () => {
    if (!(await ask(T("Borrar mediciones"), T("Se borran las mediciones guardadas de {exe}.", { exe: b.dataset.fpsgForget }), T("Borrar"), true))) return;
    try { await invoke("fps_game_forget", { exe: b.dataset.fpsgForget }); }
    catch (e) { return toast(String(e), true); }
    loadFpsGame();
  }));
}

function renderFpsReferences(el, byGame, history) {
  const storageKey = "optimaizer.fpsReferences.v1";
  let references;
  try { references = JSON.parse(localStorage.getItem(storageKey) || "{}"); }
  catch { references = {}; }
  if (!references || typeof references !== "object" || Array.isArray(references)) references = {};
  const box = document.createElement("div");
  box.className = "stack";
  box.innerHTML = Object.entries(byGame).map(([exe, runs]) => {
    const reference = references[exe];
    const result = fpsReferenceComparison(reference, history);
    const metrics = result && !result.pending ? result.metrics.map((m) =>
      `<li>${T(m.field === "avg_fps" ? "Media" : m.field === "low1_fps" ? "1% bajo" : "Frametime P95")}: ${fmtNum(m.before, 1)} → ${fmtNum(m.after, 1)} · ${fmtNum(m.delta * 100, 1)} % · ${m.inconclusive ? T("Resultado inconcluso") : m.improved ? T("Mejora") : T("Empeora")} · ${T("Variación entre pasadas")}: ${fmtNum(m.variation * 100, 1)} %</li>`
    ).join("") : "";
    return `<article class="card"><h2>${esc(exe)} · ${T("Referencia fija")}</h2><p class="muted">${result ? esc(reference[0].context) : Array.isArray(reference) && reference.length
      ? T("La referencia guardada ya no está en el historial (se borraron sus mediciones). Guarda una nueva.")
      : T("Guarda dos o tres pasadas del mismo juego y contexto como referencia.")}</p>${metrics ? `<ul>${metrics}</ul>` : `<p>${T("Repite al menos dos pasadas después de la referencia con el mismo contexto.")}</p>`}<button class="btn sm" data-fps-reference="${esc(exe)}">${T("Guardar referencia")}</button> ${reference ? `<button class="btn link sm" data-fps-reference-clear="${esc(exe)}">${T("Quitar referencia")}</button>` : ""}</article>`;
  }).join("");
  el.append(box);
  box.querySelectorAll("[data-fps-reference]").forEach((button) => button.addEventListener("click", async () => {
    const exe = button.dataset.fpsReference;
    const runs = byGame[exe];
    const key = (r) => (r.context || "").trim().normalize("NFKC").toLowerCase();
    const latest = runs[runs.length - 1];
    const selected = runs.filter((r) => key(r) && key(r) === key(latest)).slice(-3);
    if (!fpsReferenceComparison(selected, history)) return toast(T("Guarda dos o tres pasadas del mismo juego y contexto como referencia."), true);
    if (references[exe] && !(await ask(T("Guardar referencia"), T("Se sustituirá la referencia anterior. Las mediciones se conservan."), T("Guardar")))) return;
    try { references[exe] = selected; localStorage.setItem(storageKey, JSON.stringify(references)); await renderFpsGame(); }
    catch (e) { toast(String(e), true); }
  }));
  box.querySelectorAll("[data-fps-reference-clear]").forEach((button) => button.addEventListener("click", () => {
    try { delete references[button.dataset.fpsReferenceClear]; localStorage.setItem(storageKey, JSON.stringify(references)); renderFpsGame(); }
    catch (e) { toast(String(e), true); }
  }));
}

async function loadBench() {
  try { state.bench = await invoke("bench_status"); } catch { state.bench = null; }
  renderBench();
  const sw = $("#share-bench");
  if (sw) sw.checked = state.bench?.consent === true;
  // Quien aceptó el texto antiguo y no el ampliado sigue compartiendo solo hardware y mediciones.
  const note = $("#share-note");
  if (note) note.hidden = !(state.bench?.consent === true && state.bench?.extended === false);
}

function renderBench() {
  const el = $("#bench");
  if (!el) return;
  renderGuides();
  const st = state.bench;
  if (!st) { el.innerHTML = `<div class="muted">${T("No se pudo leer la prueba de rendimiento.")}</div>`; return; }
  const [b, a] = benchPair(st.before, st.after);
  if (!b) {
    el.innerHTML = `<div class="bench-top"><div class="txt">${T("Mide tu PC <b>antes</b> de optimizar y otra vez <b>después</b>: verás con números qué ha mejorado de verdad, FPS incluidos. Tarda unos 35 segundos.")}</div>
      <div class="acts"><button class="btn primary" data-bench="before">${icon("gauge")} ${T("Medir el antes")}</button></div></div>`;
  } else {
    const idx = a ? benchIndex(b, a) : null;
    const pct = idx != null ? idx - 100 : null;
    const msg = a ? T("Comparación de tu PC antes y después de optimizar.")
      : st.waiting_reboot ? T("Reinicia el PC: al volver, Optimaizer se abrirá solo y medirá el después.")
      : st.after_due ? T("Ya optimizaste tu PC: mide el después para ver la diferencia.")
      : T("Optimiza tu PC: al reiniciar, Optimaizer medirá el después solo. También puedes medirlo ahora.");
    const head = idx != null
      ? `<div class="bench-index">${T("Índice")} <b>${fmtNum(idx, 0)}</b><span class="${pct >= 0 ? "up" : "down"}">${pct >= 0 ? "+" : ""}${fmtNum(pct, 1)}%</span></div>`
      : "";
    const rows = BENCH_ROWS.filter(([k]) => b[k] != null || a?.[k] != null).map(([k, name, unit, dir, d]) => {
      const g = a ? benchGain(k, dir, b[k], a[k]) : null;
      const nz = noiseOf(k);
      const cls = g == null ? "same" : g > nz ? "better" : g < -nz ? "worse" : "same";
      const dl = a ? benchDelta(b[k], a[k]) : null;
      const ch = g == null || dl == null ? "—" : Math.abs(g) <= nz ? "≈" : `${dl > 0 ? "+" : "−"}${fmtNum(Math.abs(dl) * 100, 0)}%`;
      const u = unit ? ` ${unit}` : "";
      let bars = "";
      if (a && b[k] != null && a[k] != null) {
        const mx = Math.max(b[k], a[k], 0.001);
        const bw = Math.max(4, Math.round((b[k] / mx) * 100)), aw = Math.max(4, Math.round((a[k] / mx) * 100));
        bars = `<div class="b-bars"><i class="b0" style="width:${bw}%"></i><i class="b1 ${cls}" style="width:${aw}%"></i></div>`;
      }
      return `<div class="k" title="${esc(name)}"><div>${esc(name)}</div>${bars}</div><div class="n">${fmtNum(b[k], d)}${u}</div><div class="n">${a ? fmtNum(a[k], d) + u : "—"}</div><div class="n ${cls}">${ch}</div>`;
    }).join("");
    const when = (r) => new Date(r.at * 1000).toLocaleDateString(LOCALE, { day: "numeric", month: "short" });
    el.innerHTML = `<div class="bench-top">${head}<div class="txt">${esc(msg)}</div>
        <div class="acts">${st.waiting_reboot ? `<button class="btn primary" data-bench="reboot">${icon("gauge")} ${T("Reiniciar y medir")}</button>` : ""}
        <button class="btn ${a || st.waiting_reboot ? "" : "primary"}" data-bench="after">${a ? icon("gauge") + " " + T("Medir de nuevo") : st.waiting_reboot ? T("Medir ahora") : icon("gauge") + " " + T("Medir el después")}</button>
        <button class="btn link" data-bench="before">${T("Empezar de cero")}</button></div></div>
      <div class="bench-table"><div class="h">${T("Medición")}</div><div class="h n">${T("Antes")} · ${when(b)}</div><div class="h n">${a ? T("Después") + " · " + when(a) : T("Después")}</div><div class="h n">${T("Cambio")}</div>${rows}</div>
    <div class="bench-note">${b.applied ? T("El antes se midió con {n} ajustes de Optimaizer ya aplicados.", { n: b.applied }) + " " : ""}${T("En verde lo que mejoró de verdad (más de un 2%; en FPS, más de un 4%, porque varían un poco entre pasadas). Los FPS salen de una escena 3D de Optimaizer sin límite de Hz: comparan tu PC consigo mismo, no un juego concreto. La CPU y la memoria casi no cambian con ajustes de Windows: sirven de referencia.")}</div>`;
  }
  if (state.benchReveal) {
    state.benchReveal = false;
    const n = el.querySelector(".bench-index b");
    if (n) { n.dataset.v = 100; countUp(n, +n.textContent.replace(/\D/g, "") || 100); }
    const tb = el.querySelector(".bench-table");
    if (tb && motionOK()) stagger(tb);
  }
  el.querySelectorAll("[data-bench]").forEach((btn) => btn.addEventListener("click", async () => {
    const kind = btn.dataset.bench;
    if (kind === "before" && b && !(await ask(T("Empezar de cero"), T("Se borra la comparación actual y se mide tu PC como está ahora."), T("Medir")))) return;
    if (kind === "reboot") {
      if (await ask(T("Reiniciar y medir"), T("El PC se reinicia en 10 segundos. Al volver a entrar en Windows, Optimaizer se abrirá solo y medirá el después. Guarda tu trabajo antes."), T("Reiniciar"))) {
        invoke("bench_reboot_and_measure").catch((e) => toast(T("No se pudo reiniciar: {e}", { e }), true));
      }
      return;
    }
    runBench(kind);
  }));
}

// v2: los fotogramas se agrupan en tandas y se toma la mediana de 3 pasadas (v1 esperaba a la GPU en cada
// fotograma: en gráficas rápidas medía más la espera que el dibujo y variaba mucho entre pasadas).
const FPS_VER = 2, FPS_WARM = 3, FPS_SEG = 4, FPS_RUNS = 3, FPS_MS = (FPS_WARM + FPS_SEG * FPS_RUNS) * 1000;
const BENCH_STEPS = [[0, T("Prueba de render · FPS")], ...[[0, T("Leyendo el estado de Windows")], [2500, T("Midiendo la carga en reposo")], [5500, T("Midiendo cortes del procesador")], [11800, T("Midiendo el procesador")], [15500, T("Midiendo la memoria")]].map(([t, n]) => [t + FPS_MS, n])];

const FPS_VS = "attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}";
// Escena propia: un campo de esferas y anillos con sombras suaves, por raymarching. Exige a la GPU como un juego.
const FPS_FS = `precision highp float;uniform vec2 R;uniform float T;
float obj(vec3 p){vec2 id=floor((p.xz+2.)/4.);vec3 q=p;q.xz=mod(q.xz+2.,4.)-2.;float h=.7+.4*sin(T*1.7+id.x*1.3+id.y*2.1);
float s=length(q-vec3(0.,h,0.))-.7;float r=length(vec2(length(q.xz)-1.25,q.y-.15))-.12;return min(s,r);}
float map(vec3 p){return min(obj(p),p.y);}
vec3 nor(vec3 p){vec2 e=vec2(.001,0.);return normalize(vec3(map(p+e.xyy)-map(p-e.xyy),map(p+e.yxy)-map(p-e.yxy),map(p+e.yyx)-map(p-e.yyx)));}
float march(vec3 o,vec3 d){float t=0.;for(int i=0;i<140;i++){float h=map(o+d*t);if(h<.0005*t||t>50.)break;t+=h;}return t;}
float sha(vec3 o,vec3 d){float r=1.,t=.05;for(int i=0;i<48;i++){float h=map(o+d*t);r=min(r,8.*h/t);t+=clamp(h,.02,.4);if(h<.001||t>12.)break;}return clamp(r,0.,1.);}
float ao(vec3 p,vec3 n){float o=0.,k=1.;for(int i=1;i<6;i++){float d=.08*float(i);o+=k*(d-map(p+n*d));k*=.6;}return clamp(1.-2.*o,0.,1.);}
vec3 sky(vec3 d){return vec3(.02,.03,.07)+.07*max(d.y,0.);}
vec3 lit(vec3 p,vec3 n,vec3 rd){vec3 l=normalize(vec3(.6,.8,.3)),l2=normalize(vec3(-.7,.5,-.4));
float dif=max(dot(n,l),0.)*sha(p+n*.01,l),dif2=max(dot(n,l2),0.)*sha(p+n*.01,l2)*.35;float sp=pow(max(dot(reflect(rd,n),l),0.),32.);
vec3 b=p.y<.01?vec3(.07,.09,.15)*(.6+.4*mod(floor(p.x)+floor(p.z),2.)):vec3(.18,.56,1.);return b*(.12+dif+dif2)*ao(p,n)+sp*.6;}
void main(){vec2 uv=(gl_FragCoord.xy-.5*R)/R.y;float a=T*.25;vec3 ta=vec3(T*.8,.6,0.);vec3 ro=ta+vec3(6.*sin(a),2.8,6.*cos(a));
vec3 f=normalize(ta-ro),r=normalize(cross(vec3(0.,1.,0.),f)),u=cross(f,r);vec3 rd=normalize(uv.x*r+uv.y*u+1.6*f);
float t=march(ro,rd);vec3 c=sky(rd);
if(t<50.){vec3 p=ro+rd*t,n=nor(p);c=lit(p,n,rd);vec3 rr=reflect(rd,n);float t2=march(p+n*.02,rr);vec3 c2=sky(rr);
if(t2<50.){vec3 p2=p+n*.02+rr*t2;c2=lit(p2,nor(p2),rr);}c=mix(c,c2,p.y<.01?.22:.4);c=mix(c,sky(rd),1.-exp(-.003*t*t));}
gl_FragColor=vec4(pow(c,vec3(.4545)),1.);}`;

/** Prueba de render: dibuja la escena a 1920×1080 sin límite de Hz. Tras 3 s de calentamiento hace 3 pasadas de 4 s
 *  y se queda con la mediana (ni un pico de turbo ni un programa que se despierta a mitad cambian el resultado).
 *  Las pasadas con la ventana oculta o tapada no cuentan: Windows frena su dibujo. Los fotogramas se dibujan
 *  en tandas de ~8 ms y se espera a la GPU al final de cada tanda (readPixels): así se mide lo que tarda la GPU en
 *  dibujar y no la comunicación con ella. Devuelve FPS medios y del 1% de fotogramas más lentos. */
async function fpsTest(canvas, onTick) {
  canvas.width = 1920; canvas.height = 1080;
  const gl = canvas.getContext("webgl", { antialias: false, alpha: false, depth: false, powerPreference: "high-performance" });
  if (!gl) return null;
  let vs = null, fs = null, pr = null, buf = null;
  try {
    const sh = (type, src) => { const x = gl.createShader(type); gl.shaderSource(x, src); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); return x; };
    pr = gl.createProgram();
    vs = sh(gl.VERTEX_SHADER, FPS_VS); fs = sh(gl.FRAGMENT_SHADER, FPS_FS);
    gl.attachShader(pr, vs); gl.attachShader(pr, fs); gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) return null;
    gl.useProgram(pr);
    buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(pr, "p");
    gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
    gl.viewport(0, 0, 1920, 1080);
    gl.uniform2f(gl.getUniformLocation(pr, "R"), 1920, 1080);
    const uT = gl.getUniformLocation(pr, "T"), px = new Uint8Array(4);
    const warm = [], segs = Array.from({ length: FPS_RUNS }, () => ({ frames: 0, ms: 0, times: [], hidden: false }));
    const t0 = performance.now(), mStart = t0 + FPS_WARM * 1000;
    let batch = 1, hudAt = t0, hudFrames = 0;
    for (;;) {
      // Bloques de ~40 ms: entre bloque y bloque la ventana se pinta y se ve la escena.
      let last = performance.now();
      const end = last + 40;
      while (last < end) {
        for (let i = 0; i < batch; i++) {
          gl.uniform1f(uT, (last - t0) / 1000 + i * 0.002); // la escena avanza con el reloj: misma ruta para todos los PCs
          gl.drawArrays(gl.TRIANGLES, 0, 3);
        }
        gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
        const now = performance.now(), dt = now - last;
        if (last >= mStart) {
          const sg = segs[Math.min(FPS_RUNS - 1, Math.floor((last - mStart) / (FPS_SEG * 1000)))];
          sg.frames += batch; sg.ms += dt; sg.times.push(dt / batch);
          if (document.visibilityState !== "visible") sg.hidden = true;
        } else if (batch === 1) warm.push(dt);
        last = now; hudFrames += batch;
      }
      if (gl.isContextLost()) return null;
      // Al final del calentamiento: tandas de ~8 ms según lo que tarda un fotograma en esta GPU.
      if (batch === 1 && last >= mStart - 1000 && warm.length >= 10) {
        const med = [...warm].sort((x, y) => x - y)[warm.length >> 1];
        batch = Math.max(1, Math.min(16, Math.round(8 / med)));
      }
      if (last - hudAt > 400) { onTick?.(hudFrames * 1000 / (last - hudAt)); hudAt = last; hudFrames = 0; }
      if (last - t0 > FPS_MS) break;
      await new Promise((r) => setTimeout(r, 0));
    }
    const res = segs.filter((sg) => sg.times.length >= 10 && !sg.hidden).map((sg) => {
      const sorted = [...sg.times].sort((x, y) => x - y);
      const p99 = sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.99))];
      return { avg: Math.round(10000 * sg.frames / sg.ms) / 10, low: Math.round(10000 / p99) / 10 };
    });
    if (!res.length) return segs.some((sg) => sg.hidden) ? { hidden: true } : null;
    const mid = [...res].sort((x, y) => x.avg - y.avg)[(res.length - 1) >> 1];
    return { ...mid, runs: res.map((r) => r.avg), ver: FPS_VER };
  } finally {
    if (buf) gl.deleteBuffer(buf);
    if (vs) gl.deleteShader(vs);
    if (fs) gl.deleteShader(fs);
    if (pr) gl.deleteProgram(pr);
    gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}

/** Espera a que el PC esté en reposo (CPU por debajo del 15% unos segundos) antes de medir: justo después de
 *  arrancar Windows siguen cargando programas y eso bajaría el resultado. Se puede saltar con "Medir ya". */
async function waitIdle(bg, maxMs) {
  const box = bg.querySelector(".bench-wait");
  let skip = false, calm = 0;
  box.querySelector("button").addEventListener("click", () => { skip = true; });
  const t0 = performance.now();
  while (!skip && performance.now() - t0 < maxMs) {
    let cpu = null;
    try { cpu = (await invoke("live_stats")).cpu; } catch { return; }
    calm = cpu != null && cpu < 15 ? calm + 1 : 0;
    if (calm >= 5) break;
    box.hidden = false;
    box.querySelector("b").textContent = cpu != null ? `${fmtNum(cpu, 0)}%` : "—";
    await new Promise((r) => setTimeout(r, 1000));
  }
  box.hidden = true;
}

/** Quita los FPS de la comparación si el antes y el después se midieron con versiones distintas de la prueba. */
function benchPair(b, a) {
  if (!b || !a || (b.fps_ver || 1) === (a.fps_ver || 1)) return [b, a];
  const strip = (m) => ({ ...m, fps_avg: null, fps_low: null });
  return [strip(b), strip(a)];
}

/** Mide el antes o el después con una ventana de progreso; al terminar envía el resultado si hay permiso. */
async function runBench(kind) {
  if (state.benchRunning) return;
  state.benchRunning = true;
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal bench-run" role="dialog" aria-modal="true" aria-label="${kind === "before" ? T("Midiendo tu PC · antes") : T("Midiendo tu PC · después")}"><h3>${kind === "before" ? T("Midiendo tu PC · antes") : T("Midiendo tu PC · después")}</h3>
    <div class="body">${T("Tarda unos 35 segundos. Para que valga: cierra juegos, navegador y descargas; si es un portátil, enchúfalo. <b>Mientras mide, no toques el ratón ni el teclado.</b>")}</div>
    <div class="bench-wait" hidden>${T("Esperando a que el PC esté en reposo (CPU al <b>—</b>)…")} <button class="btn sm">${T("Medir ya")}</button></div>
    <div class="fps-view"><canvas></canvas><div class="fps-hud"><b>—</b> FPS</div></div>
    <div class="meter"><div></div></div>
    <ul class="steps">${BENCH_STEPS.map(([, t]) => `<li>${t}</li>`).join("")}</ul></div>`;
  document.body.appendChild(bg);
  const releaseFocus = trapDialogFocus(bg);
  await waitIdle(bg, kind === "after" && state.bench?.after_due ? 180000 : 45000);
  const t0 = performance.now(), total = FPS_MS + 19000;
  const tick = setInterval(() => {
    const t = performance.now() - t0;
    setBar(bg.querySelector(".meter div"), Math.min(96, (t / total) * 100));
    const cur = BENCH_STEPS.filter(([at]) => t >= at).length - 1;
    bg.querySelectorAll(".steps li").forEach((li, i) => { li.className = i < cur ? "done" : i === cur ? "now" : ""; });
  }, 200);
  try {
    const hud = bg.querySelector(".fps-hud");
    let fps = null;
    invoke("bench_focus", { on: true }).catch(() => {});
    try { fps = await fpsTest(bg.querySelector("canvas"), (f) => { hud.innerHTML = `<b>${fmtNum(f, 0)}</b> FPS`; }); } catch { fps = null; }
    invoke("bench_focus", { on: false }).catch(() => {});
    hud.innerHTML = fps?.avg ? T("Media <b>{avg}</b> FPS · 1% más bajos <b>{low}</b>", { avg: fmtNum(fps.avg, 0), low: fmtNum(fps.low, 0) })
      : fps?.hidden ? T("La ventana estuvo oculta: esta vez no se midieron los FPS") : T("Prueba de render no disponible en este PC");
    if (!fps?.avg) fps = null;
    hud.classList.add("done");
    state.bench = await invoke("bench_run", { kind, fpsAvg: fps?.avg ?? null, fpsLow: fps?.low ?? null, fpsVer: fps ? FPS_VER : null });
    state.benchReveal = true;
    renderBench();
    if (state.bench.consent === true) invoke("bench_send", { kind, sys: state.sys }).catch(() => {});
    if (kind === "after" && state.bench.before && state.bench.after) {
      const [B, A] = benchPair(state.bench.before, state.bench.after);
      const idx = benchIndex(B, A);
      const best = BENCH_ROWS.map(([k, name, , dir]) => [name, benchGain(k, dir, B[k], A[k]), benchDelta(B[k], A[k]), dir, k])
        .filter(([, g, dl, , k]) => g != null && dl != null && g > noiseOf(k)).sort((x, y) => y[1] - x[1]).slice(0, 4);
      const fpsDl = benchDelta(B.fps_avg, A.fps_avg);
      const fpsTxt = fpsDl == null ? "" : `FPS: ${fmtNum(B.fps_avg, 0)} → ${fmtNum(A.fps_avg, 0)} (${Math.abs(fpsDl) <= noiseOf("fps_avg") ? T("sin cambio apreciable") : (fpsDl >= 0 ? "+" : "−") + fmtNum(Math.abs(fpsDl) * 100, 1) + "%"}). `;
      showResult(T("Antes y después"), {
        level: idx >= 100 ? "ok" : "warn",
        summary: fpsTxt + T("Índice Optimaizer: 100 → {idx} ({pct}%).", { idx: fmtNum(idx, 0), pct: (idx >= 100 ? "+" : "") + fmtNum(idx - 100, 1) }),
        rows: best.map(([n, , dl, dir]) => [n, T(dir === "low" ? "{pct}% menos" : "{pct}% más", { pct: fmtNum(Math.abs(dl) * 100, 0) })]),
        note: fpsDl != null && fpsDl < -noiseOf("fps_avg")
          ? T("Los FPS bajaron: suele pasar si al medir había programas cargando o descargando. Vuelve a medir el después desde Mediciones con el PC en reposo; si siguen bajando, revierte los ajustes desde Respaldo.")
          : B.fps_avg == null && state.bench.before.fps_avg != null ? T("La prueba de FPS mejoró en esta versión: pulsa Empezar de cero en Mediciones para comparar los FPS.")
          : T("Tienes el detalle completo en Mediciones."),
      });
    } else {
      toast(kind === "before" ? T("Listo: ya tenemos tu antes. Optimiza y luego mide el después.") : T("Medición guardada."));
      if (kind === "before") setTimeout(() => window.tourOffer?.(), 1200); // el tutorial, una sola vez
    }
  } catch (e) {
    toast(T("No se pudo medir: {e}", { e }), true);
  } finally {
    clearInterval(tick);
    bg.remove();
    releaseFocus();
    state.benchRunning = false;
  }
}

/** Al abrir: la primera vez se ofrece medir (y se pide permiso para compartir); tras optimizar y reiniciar, se mide el después. */
async function benchOnStart() {
  const st = state.bench;
  if (!st || state.gameActive || document.querySelector(".modal-bg")) return;
  if (st.after_due && st.before) {
    const ok = await ask(
      T("Medir el después de optimizar"),
      T("Ya reiniciaste tras aplicar tus ajustes. ¿Medimos ahora unos 35 segundos para comparar el antes y el después? No abras ningún juego mientras dura."),
      T("Medir ahora (~35 s)"),
      false,
      T("Más tarde")
    );
    if (ok) return runBench("after");
    await invoke("bench_dismiss_after").catch(() => {});
    await loadBench();
    return;
  }
  if (st.consent == null) return benchWelcome();
  if (st.consent === true && st.extended == null) benchExtendedAsk();
}

/** Una sola vez, a quien ya compartía con el texto antiguo: el permiso nuevo incluye ajustes aplicados y fallos. */
function benchExtendedAsk() {
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal" role="dialog" aria-modal="true" aria-label="${T("Novedad en lo que puedes compartir")}"><h3>${T("Novedad en lo que puedes compartir")}</h3>
    <div class="body">${T("Hasta ahora compartías tu hardware y las mediciones de la prueba antes/después. Ahora también puedes compartir <b>qué ajustes aplicaste</b> y, si alguno falla, <b>el nombre del ajuste y el error que dio Windows</b>. Así sabemos qué ajustes funcionan de verdad y arreglamos fallos antes de que los notes. Nunca tu nombre, tu usuario ni tus archivos.")}</div>
    <div class="acts"><button class="btn ghost" data-a="0">${T("Seguir como hasta ahora")}</button><button class="btn primary" data-a="1">${T("Compartir también esto")}</button></div></div>`;
  document.body.appendChild(bg);
  const releaseFocus = trapDialogFocus(bg, bg.querySelector('[data-a="0"]'));
  const escape = (e) => { if (e.key === "Escape") { e.preventDefault(); bg.querySelector('[data-a="0"]')?.click(); } };
  document.addEventListener("keydown", escape);
  bg.addEventListener("click", async (e) => {
    const a = e.target.closest("[data-a]");
    if (!a) return;
    document.removeEventListener("keydown", escape);
    releaseFocus();
    bg.remove();
    await invoke("bench_extended", { allow: a.dataset.a === "1" }).catch(() => {});
    await loadBench();
    toast(a.dataset.a === "1" ? T("Gracias: ayudará a mejorar Optimaizer.") : T("Seguirás compartiendo solo el hardware y las mediciones."));
  });
}

function benchWelcome() {
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal" role="dialog" aria-modal="true" aria-label="${T("Bienvenido a Optimaizer")}"><h3>${T("Bienvenido a Optimaizer")}</h3>
    <div class="body">${T("Antes de cambiar nada, medimos cómo está tu PC ahora. Cuando lo optimices lo volveremos a medir para que veas la diferencia real, con números.")}</div>
    <label class="consent"><input type="checkbox" id="consent-share" /><div><b>${T("Compartir mis resultados con el equipo de Optimaizer y Rycerz eSports")}</b>
      <span>${T("Se envía tu hardware (CPU, GPU, RAM, Windows), las mediciones, qué ajustes aplicaste y, si alguno falla, el nombre del ajuste y el error que dio Windows. Sirve para saber qué ajustes funcionan de verdad y para arreglar fallos antes de que los notes. Nunca tu nombre, tu usuario ni tus archivos. Puedes cambiarlo cuando quieras en Acerca de.")}</span></div></label>
    <div class="acts"><button class="btn ghost" data-a="0">${T("Más tarde")}</button><button class="btn primary" data-a="1">${icon("gauge")} ${T("Medir ahora (~35 s)")}</button></div></div>`;
  document.body.appendChild(bg);
  const releaseFocus = trapDialogFocus(bg, bg.querySelector('[data-a="0"]'));
  const escape = (e) => { if (e.key === "Escape") { e.preventDefault(); bg.querySelector('[data-a="0"]')?.click(); } };
  document.addEventListener("keydown", escape);
  bg.addEventListener("click", async (e) => {
    const a = e.target.closest("[data-a]");
    if (!a) return;
    const share = bg.querySelector("#consent-share").checked;
    document.removeEventListener("keydown", escape);
    releaseFocus();
    bg.remove();
    await invoke("bench_consent", { allow: share }).catch(() => {});
    await loadBench();
    if (a.dataset.a === "1") runBench("before");
    else setTimeout(() => window.tourOffer?.(), 600); // sin medir: el tutorial se ofrece igual, una sola vez
  });
}

$("#cmdk-btn")?.addEventListener("click", openCmdK);
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    openCmdK();
    return;
  }
  const el = document.activeElement;
  if (!el) return;
  if ((e.key === "Enter" || e.key === " ") && el.getAttribute("role") === "button" && el.tagName !== "BUTTON") {
    e.preventDefault();
    el.click();
    return;
  }
  if ((e.key === "ArrowRight" || e.key === "ArrowLeft") && el.classList.contains("tab")) {
    const bar = el.closest(".tabs");
    if (!bar) return;
    const tabs = [...bar.querySelectorAll(".tab")];
    const idx = tabs.indexOf(el);
    if (idx < 0) return;
    e.preventDefault();
    const next = tabs[(idx + (e.key === "ArrowRight" ? 1 : -1) + tabs.length) % tabs.length];
    next.focus();
    next.click();
  }
});

let cmdkOpening = false;
async function openCmdK() {
  const existing = document.querySelector(".cmdk-bg");
  if (existing) { existing.closeCmdK?.(); return; }
  if (cmdkOpening || document.querySelector(".modal-bg") || document.querySelector(".tour")) return;
  cmdkOpening = true;
  // Si falla, se busca sin herramientas esta vez y se reintenta la próxima (no se guarda una lista vacía).
  try { if (!state.toolsList) state.toolsList = await invoke("list_tools"); } catch {} finally { cmdkOpening = false; }
  if (document.querySelector(".cmdk-bg") || document.querySelector(".modal-bg")) return;
  const bg = document.createElement("div");
  bg.className = "modal-bg cmdk-bg";
  bg.innerHTML = `<div class="card glow cmdk" role="dialog" aria-modal="true" aria-label="${T("Buscar en Optimaizer")}">
    <input class="search cmdk-in" role="combobox" aria-autocomplete="list" aria-expanded="true" aria-controls="cmdk-options" aria-label="${T("Buscar ajuste, herramienta o sección…")}" placeholder="${T("Buscar ajuste, herramienta o sección…")}" />
    <div class="cmdk-list" id="cmdk-options" role="listbox"></div>
    <div class="cmdk-foot muted small"><span>↑↓ ${T("navegar")} · Enter ${T("abrir")} · Esc ${T("cerrar")}</span></div>
  </div>`;
  document.body.appendChild(bg);
  const inp = bg.querySelector(".cmdk-in"), listEl = bg.querySelector(".cmdk-list");
  let results = [], sel = 0;

  const buildItems = () => {
    const items = [];
    const views = [
      ["panel", T("Panel"), "home"], ["perfiles", T("Perfiles de optimización"), "gauge"], ["ajustes", T("Todos los ajustes"), "sliders"],
      ["juego", T("Modo Partida"), "pad"], ["ram", "RAM", "ram"], ["limpieza", T("Limpieza"), "trash"],
      ["inicio", T("Inicio de Windows"), "power"], ["apps", T("Apps preinstaladas"), "box"], ["drivers", "Drivers", "chip"],
      ["bios", T("BIOS y RAM"), "board"], ["overclock", T("Overclock guiado"), "bolt"], ["herramientas", T("Herramientas"), "wrench"],
      ["mediciones", T("Mediciones (Antes y después)"), "pulse"], ["respaldo", T("Respaldo y restauración"), "undo"], ["rycerz", "Rycerz eSports", "trophy"],
    ];
    for (const [id, name, ic] of views) items.push({ kind: T("Sección"), title: name, sub: "", ic, act: () => go(id) });
    for (const t of state.catalog?.tweaks || []) {
      const on = state.status[t.id]?.state === "on";
      items.push({
        kind: on ? T("Ajuste · Activo") : T("Ajuste"),
        title: t.name,
        sub: t.description,
        ic: CAT_ICON[t.category] || "sliders",
        act: async () => {
          await go("ajustes");
          state.tab = "all";
          $("#tw-search").value = t.name;
          filters.tw = "all";
          renderTweaks();
        },
      });
    }
    for (const tl of state.toolsList || []) {
      items.push({
        kind: T("Herramienta"),
        title: tl.name,
        sub: tl.what,
        ic: TOOL_ICON[tl.id] || "wrench",
        act: async () => {
          await go("herramientas");
          await loadTools();
          const btn = $(`[data-tool="${tl.id}"]`);
          const card = btn?.closest(".tool");
          card?.scrollIntoView({ behavior: motionOK() ? "smooth" : "auto", block: "center" });
          btn?.focus();
        },
      });
    }
    return items;
  };
  const allItems = buildItems();

  const render = () => {
    const q = inp.value.trim().toLowerCase();
    results = (q ? allItems.filter((x) => (x.title + " " + x.sub + " " + x.kind).toLowerCase().includes(q)) : allItems).slice(0, 18);
    if (sel >= results.length) sel = 0;
    listEl.innerHTML = results.length ? results.map((r, i) => `
      <button type="button" id="cmdk-option-${i}" role="option" aria-selected="${i === sel}" class="cmdk-row ${i === sel ? "sel" : ""}" data-idx="${i}">
        <span class="ic">${icon(r.ic)}</span>
        <span class="cmdk-txt"><b>${esc(r.title)}</b>${r.sub ? `<small>${esc(r.sub)}</small>` : ""}</span>
        <span class="badge">${esc(r.kind)}</span>
      </button>`).join("") : `<div class="muted small" style="padding:14px">${T("Sin resultados.")}</div>`;
    if (results.length) inp.setAttribute("aria-activedescendant", `cmdk-option-${sel}`);
    else inp.removeAttribute("aria-activedescendant");
  };

  let releaseFocus = () => {};
  const close = () => { bg.remove(); releaseFocus(); };
  bg.closeCmdK = close;
  const runSel = () => { const r = results[sel]; if (r) { close(); r.act(); } };

  inp.addEventListener("input", () => { sel = 0; render(); });
  inp.addEventListener("keydown", (e) => {
    if (e.key === "Escape") { e.preventDefault(); close(); }
    else if (e.key === "ArrowDown") { e.preventDefault(); if (results.length) { sel = (sel + 1) % results.length; render(); } }
    else if (e.key === "ArrowUp") { e.preventDefault(); if (results.length) { sel = (sel - 1 + results.length) % results.length; render(); } }
    else if (e.key === "Enter") { e.preventDefault(); runSel(); }
  });
  listEl.addEventListener("click", (e) => {
    const b = e.target.closest("[data-idx]");
    if (b) { sel = +b.dataset.idx; runSel(); }
  });
  bg.addEventListener("click", (e) => { if (e.target === bg) close(); });
  bg.addEventListener("keydown", (e) => { if (e.key === "Escape" && e.target !== inp) { e.preventDefault(); close(); } });
  render();
  releaseFocus = trapDialogFocus(bg, inp);
  inp.focus();
}

$("#lang-sel").value = LANG;
$("#lang-sel").addEventListener("change", (e) => {
  // Cambiar de idioma recarga la app: nunca a mitad de un perfil, una restauración o una medición.
  if (state.busy || state.benchRunning || ["waiting", "recording", "processing"].includes(state.fpsg?.state)) {
    e.target.value = LANG;
    return toast(T("Espera a que termine lo que está en marcha."), true);
  }
  setLang(e.target.value);
});
$("#reduce-motion").checked = document.documentElement.classList.contains("reduce");
$("#reduce-motion").addEventListener("change", (e) => {
  document.documentElement.classList.toggle("reduce", e.target.checked);
  try { localStorage.setItem(MOTION_KEY, e.target.checked ? "reduce" : "full"); } catch {}
  toast(e.target.checked ? T("Animaciones reducidas.") : T("Animaciones activadas."));
});
$("#compact-mode").checked = document.documentElement.classList.contains("compact");
$("#compact-mode").addEventListener("change", (e) => {
  document.documentElement.classList.toggle("compact", e.target.checked);
  try { localStorage.setItem(COMPACT_KEY, e.target.checked ? "1" : "0"); } catch {}
  toast(e.target.checked ? T("Modo compacto activado.") : T("Modo compacto desactivado."));
});

$("#share-bench")?.addEventListener("change", async (e) => {
  await invoke("bench_consent", { allow: e.target.checked }).catch(() => {});
  await loadBench();
  toast(e.target.checked ? T("Gracias: tus próximos resultados se compartirán de forma anónima.") : T("Ya no se compartirán tus resultados."));
});

// ───────────────────────── arranque ─────────────────────────
async function init() {
  // Textos del backend y catálogo en el idioma elegido. Nunca debe bloquear el arranque: como mucho 2 s.
  await Promise.race([invoke("set_lang", { lang: LANG }).catch(() => {}), new Promise((r) => setTimeout(r, 2000))]);
  state.catalog = await invoke("get_catalog");
  splashStep(15);
  // Las dos lecturas van en paralelo; la barra avanza con cada una que termina.
  const [sys, status] = await Promise.all([
    invoke("get_system_info").then((v) => { splashStep(45, T("Revisando tus ajustes de Windows…")); return v; }),
    invoke("get_tweak_status").then((v) => { splashStep(45, T("Leyendo tu equipo…")); return v; }),
  ]);
  splashStep(100, T("Listo"));
  state.sys = sys;
  state.status = status;
  syncMotion(status);
  renderPanel();
  renderProfiles();
  renderScore();
  if (!sys.is_admin) {
    const b = $("#banner");
    b.innerHTML = warnIcon + `<span>${T("Optimaizer no se está ejecutando como administrador: puedes ver el diagnóstico y limpiar tu usuario, pero no aplicar ajustes del sistema.")}</span><button class="btn sm primary" id="relaunch-admin">${T("Abrir como administrador")}</button>`;
    b.classList.remove("hidden");
    $("#relaunch-admin").addEventListener("click", async (ev) => {
      ev.target.disabled = true;
      try { await invoke("relaunch_admin"); } catch (e) { toast(String(e), true); ev.target.disabled = false; }
    });
  }
  hideSplash();
  await loadBench();
  // Abierto al iniciar sesión (solo el icono junto al reloj): bienvenida, análisis y actualización esperan a que abras la ventana.
  const startTasks = () => {
    // Quien acaba de descargar Optimaizer ve primero el recorrido (obligatorio) y después la bienvenida para medir.
    if (tourFirstRun()) setTimeout(() => tourStart(undefined, { forced: true, onEnd: () => setTimeout(benchOnStart, 500) }), 1200);
    else setTimeout(benchOnStart, 2600);
    scan().catch(() => {}); // calcula la basura en segundo plano para el panel
    setTimeout(() => checkForUpdate(false), 3000);
  };
  state.hidden = TAURI ? await invoke("started_in_tray").catch(() => false) : false;
  sleep.tray = state.hidden; syncSleep();
  // Si el Modo Partida ya estaba activo (se activó solo desde la bandeja antes de pintar la ventana), la interfaz lo refleja.
  if (TAURI) invoke("game_mode_status").then((g) => { if (g?.active && !state.gameActive) setGameUI(true); }).catch(() => {});
  if (state.hidden) state.deferred = startTasks; else startTasks();
  invoke("app_version").then((v) => { state.version = v.version; state.portable = v.portable; $("#app-ver").textContent = T("Versión {v}", { v: v.version }) + (v.portable ? " · portable" : ""); renderFoot(); }).catch(() => {});
  setInterval(() => checkForUpdate(false), 6 * 3600 * 1000);
}

/** Tarjeta inferior del menú: nombre del usuario de Windows, permisos y versión (clic = buscar actualizaciones). */
function renderFoot() {
  const s = state.sys || {}, el = $("#admin-state");
  if (!el || !state.sys) return;
  const name = s.user || T("Tu PC");
  const ver = state.version
    ? (state.latest ? T("v{v} · nueva {n}", { v: state.version, n: state.latest }) : `v${state.version}${state.portable ? " · portable" : ""}`)
    : T("Versión…");
  el.innerHTML = `<span class="led ${s.is_admin ? "on" : "off"}"></span><span class="t" title="${esc(name)}">${esc(name)}</span>`
    + (s.is_admin ? `<span class="muted">${T("Administrador · todo listo")}</span>`
                  : `<span class="muted" style="color:var(--warn)">${T("Modo limitado (sin admin)")}</span>`)
    + `<button class="ver${state.latest ? " new" : ""}" id="ver-chip" title="${T("Buscar actualizaciones")}">${esc(ver)}</button>`;
  $("#ver-chip").onclick = () => checkForUpdate(true);
}

const SPLASH_T0 = performance.now();
/** Barra de arranque con avance real: cada paso suma su parte y, mientras se espera, sigue avanzando despacio hacia el siguiente. */
let splashPct = 0, splashCap = 12;
function splashStep(add, msg) {
  splashCap = Math.min(100, (add === 100 ? 100 : splashCap + add));
  if (add === 100) splashPct = 100;
  if (msg && $("#splash-msg")) $("#splash-msg").textContent = msg;
  splashPaint();
}
function splashPaint() {
  const f = $("#splash-fill");
  if (f) f.style.transform = `scaleX(${splashPct / 100})`;
}
const splashTick = setInterval(() => {
  if (!$("#splash")) return clearInterval(splashTick);
  // Se acerca al tope del paso actual sin llegar nunca: la barra no se queda quieta, pero tampoco miente.
  if (splashPct < splashCap - 1) splashPct += Math.max(0.05, (splashCap - 1 - splashPct) * 0.05);
  splashPaint();
  const secs = (performance.now() - SPLASH_T0) / 1000;
  if (secs > 20 && !$("#splash-slow")) {
    $("#splash-msg")?.insertAdjacentHTML("afterend", `<div class="splash-msg" id="splash-slow">${T("Windows está respondiendo despacio: esto puede tardar un poco más la primera vez.")}</div>`);
  }
}, 120);
function hideSplash() {
  // La animación del logo dura ~2 s: se deja terminar aunque el análisis acabe antes.
  const wait = Math.max(350, 2300 - (performance.now() - SPLASH_T0));
  setTimeout(() => $("#splash")?.classList.add("done"), wait);
  // Tras el fundido se quita del todo: sus animaciones en bucle no deben seguir corriendo ocultas.
  setTimeout(() => $("#splash")?.remove(), wait + 800);
}
setTimeout(() => { if ($("#splash-msg") && splashCap < 50) $("#splash-msg").textContent = T("Leyendo tu configuración de Windows…"); }, 1800);

// ───────────────────────── datos de ejemplo (solo vista previa en navegador) ─────────────────────────
const MOCK_BENCH = { consent: undefined, before: null, after: null, after_due: false, waiting_reboot: false };
function mockTweakOperation(operation, id) {
  const applied = window.__historyApplied ||= ["telemetry_off"];
  const history = window.__historyRows ||= [
    { at: Math.floor(Date.now() / 1000) - 7200, id: "telemetry_off", operation: "apply", ok: true, reboot: false },
    { at: Math.floor(Date.now() / 1000) - 86400, id: "hvci_off", operation: "apply", ok: false, reboot: true },
  ];
  if (operation === "apply" && !applied.includes(id)) applied.push(id);
  if (operation === "revert") window.__historyApplied = applied.filter((x) => x !== id);
  history.unshift({ at: Math.floor(Date.now() / 1000), id, operation, ok: true, reboot: false });
  return { id, ok: true, message: operation === "apply" ? "Aplicado" : "Restaurado al estado original", reboot: false, restart_explorer: false };
}
async function mockInvoke(cmd, args) {
  await new Promise((r) => setTimeout(r, 150));
  const mock = {
    app_version: () => ({ version: "0.2.0", portable: false }),
    bench_status: () => (MOCK_BENCH.consent === undefined ? { consent: null } : MOCK_BENCH),
    bench_consent: () => { MOCK_BENCH.consent = args.allow; MOCK_BENCH.extended = args.allow; },
    bench_extended: () => { MOCK_BENCH.extended = args.allow; },
    bench_run: async () => {
      await new Promise((r) => setTimeout(r, 3000));
      const r = { at: Date.now() / 1000, version: "0.2.5", applied: 0, cpu_single: 881, cpu_multi: 8720, mem_bw: 49.8, mem_lat: 72, stall_p99: 38, stall_max: 410, stalls_s: 6.2, idle_cpu: 4.1, ram_used: 7.9, processes: 236, services: 141, startup: 11, boot_s: 31.4, power_plan: "Equilibrado" };
      r.fps_avg = args.fpsAvg; r.fps_low = args.fpsLow; r.fps_ver = args.fpsVer;
      MOCK_BENCH.after_due = false; MOCK_BENCH.waiting_reboot = false;
      if (args.kind === "before") { MOCK_BENCH.before = r; MOCK_BENCH.after = null; }
      else MOCK_BENCH.after = { ...r, applied: 24, stall_p99: 17, stalls_s: 1.1, idle_cpu: 1.3, ram_used: 6.4, processes: 188, services: 118, startup: 4, boot_s: 19.8, cpu_single: 889, cpu_multi: 8870, power_plan: "Alto rendimiento" };
      return { ...MOCK_BENCH, consent: MOCK_BENCH.consent ?? false };
    },
    bench_mark: () => { if (MOCK_BENCH.before) MOCK_BENCH.waiting_reboot = true; },
    bench_reboot_and_measure: () => { throw "Vista previa: no se reinicia."; },
    bench_send: () => null,
    check_update: () => null,
    // Como hace el backend: en inglés se usan name_en / description_en / warning_en.
    get_catalog: () => fetch("../src-tauri/catalog/tweaks.json").then((r) => r.json()).then((c) => {
      if (LANG !== "es") for (const x of [...c.categories, ...c.tweaks]) for (const k of ["name", "description", "warning"]) if (x[k + "_en"]) x[k] = x[k + "_en"];
      return c;
    }),
    game_mode_status: () => ({ active: false, auto: false }),
    get_system_info: () => ({ cpu: "AMD Ryzen 5 5600X 6-Core Processor", cores: 6, threads: 12, gpus: ["NVIDIA GeForce RTX 3060"], ram_total: 17179869184, ram_modules: 2, ram_speed: 3600, ram_configured: 2133, os: "Windows 11 Home", build: 26200, ubr: 1000, display_version: "25H2", disk_free: 80e9, disk_total: 500e9, disk_type: "SSD", refresh_hz: 60, refresh_max: 165, resolution: "2560x1440", gpu_drivers: [{ name: "NVIDIA GeForce RTX 3060", version: "32.0.15.6094", date: "2025-03-10" }], hvci_running: true, hags: 1, game_dvr: 1, power_name: "Equilibrado", is_laptop: false, on_ac: true, is_admin: true, model: "Demo PC", user: "Syax",
      mbec: true, wired_nic: true, printers: [], xbox_app: true, vanguard: true, virt: ["WSL"], shares: [], hiberfil: 0, ram_widgets: 0, monitors: 2 }),
    get_tweak_status: () => ({ game_mode_on: { state: "on" }, dark_mode: { state: "on" }, telemetry_off: { state: "on" }, ads_off: { state: "on" } }),
    applied_tweaks: () => (window.__historyApplied ||= ["telemetry_off"]),
    profile_operation_begin: () => String(Date.now()),
    profile_operations: () => [],
    profile_operation_undo: () => [],
    tweak_history: () => (window.__historyRows ||= [
      { at: Math.floor(Date.now() / 1000) - 7200, id: "telemetry_off", operation: "apply", ok: true, reboot: false },
      { at: Math.floor(Date.now() / 1000) - 86400, id: "hvci_off", operation: "apply", ok: false, reboot: true },
    ]),
    apply_tweak: (a) => mockTweakOperation("apply", a.id),
    revert_tweak: (a) => mockTweakOperation("revert", a.id),
    scan_junk: () => CLEAN_FALLBACK.map((c, i) => ({ ...c, description: "Ejemplo de vista previa", bytes: (i + 1) * 323456789, files: 1200 * (i + 1), admin: c.id === "win_temp", running: c.id === "browsers" ? ["Chrome"] : [] })),
    clean_junk: (a) => a.ids.map((id) => ({ id, freed: 300e6, remaining: id === "browsers" ? 120e6 : 0, note: id === "browsers" ? "Chrome está abierto y usa estos archivos. Ciérralo y vuelve a limpiar." : "" })),
    list_startup: () => [{ id: "a|Discord", name: "Discord", command: "C:\\Users\\demo\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe", source: "Registro", scope: "Usuario", enabled: true }],
    memory_status: () => ({ total: 17179869184, avail: 8e9, load: 54 }),
    ram_status: () => ({ total: 17179869184, avail: 8e9, load: 54, standby: 5.6e9, free: 2.4e9, modified: 3e8, auto: !!MOCK_BENCH.ramAuto, game: false, purges: 0, last_freed: 0 }),
    ram_top: () => [{ name: "chrome", desc: "Google Chrome", mb: 2150, count: 23, window: true, closable: true, title: "YouTube - Google Chrome" }, { name: "Discord", desc: "Discord", mb: 780, count: 6, window: true, closable: true, title: "#general" }, { name: "MsMpEng", desc: "Antimalware Service Executable", mb: 320, count: 1, window: false, title: "" }],
    ram_close: () => null,
    ram_auto_set: () => { MOCK_BENCH.ramAuto = args.on; },
    bench_focus: () => {},
    live_stats: () => ({ cpu: 3 + Math.random() * 9, ram: 52 + Math.random() * 4 }),
    list_game_processes: () => [{ Id: 1234, ProcessName: "cs2", MainWindowTitle: "Counter-Strike 2", Path: "C:\\Games\\cs2.exe", MemMB: 2900, Priority: "Normal" }],
    prepare_game: () => ({ ok: true, rows: [["GPU", "OK"], ["CPU", "OK"]] }),
    list_game_originals: () => [],
    list_installed_games: () => [{ name: "Counter-Strike 2", source: "Steam", exe: "cs2.exe", path: "C:\\Games\\cs2.exe", priority: false, gpu: false }],
    list_persistent_priorities: () => window.__priorityMock || [],
    list_gpu_preferences: () => window.__gpuMock || [],
    set_persistent_priority: (a) => { const list = window.__priorityMock ||= []; window.__priorityMock = a.enabled ? [...new Set([...list, a.exe])] : list.filter((x) => x.toLowerCase() !== a.exe.toLowerCase()); },
    set_gpu_preference: (a) => { const list = window.__gpuMock ||= []; window.__gpuMock = a.high ? [...new Set([...list, a.path])] : list.filter((x) => x.toLowerCase() !== a.path.toLowerCase()); },
    auto_game_status: () => (window.__autoMock ||= { enabled: false, games: [{ exe: "cs2.exe", on: true }, { exe: "valorant.exe", on: false }] }),
    auto_game_enable: (a) => { window.__autoMock.enabled = a.on; return { autostart: true }; },
    started_in_tray: () => false,
    fps_game_status: () => (window.__fpsMock ||= { state: "idle", exe: "", context: "", seen: false, seconds_left: 0, last: null, history: [
      { exe: "cs2.exe", at: 1765300000, avg_fps: 212.4, low1_fps: 131.0, frametime_p95_ms: 12.8, frametime_series_p95_ms: [11, 12, 14, 18, 13, 12, 11, 19, 16, 12], context: "Dust II · Bajo", series: [200, 211, 230, 186, 201, 218, 225, 192, 204, 220], frames: 12744, seconds: 60, applied: 0 },
      { exe: "cs2.exe", at: 1765390000, avg_fps: 226.9, low1_fps: 152.3, frametime_p95_ms: 10.4, frametime_series_p95_ms: [10, 9, 12, 11, 9, 10, 12, 10, 11, 9], context: "Dust II · Bajo", series: [220, 231, 240, 207, 221, 238, 235, 212, 224, 240], frames: 13614, seconds: 60, applied: 14 },
      { exe: "valorant.exe", at: 1765390000, avg_fps: 318.0, low1_fps: 190.5, frametime_p95_ms: 7.3, frametime_series_p95_ms: [8, 7, 9, 6, 7, 8, 7, 6, 8, 7], context: "Ascent · Competitiva · Medio", series: [310, 321, 330, 287, 301, 318, 325, 292, 304, 320], frames: 19080, seconds: 60, applied: 14 }] }),
    fps_game_start: (a) => { Object.assign(window.__fpsMock, { state: "waiting", exe: a.exe, context: a.context || "", seen: true }); },
    fps_game_mark: () => { Object.assign(window.__fpsMock, { state: "recording", seconds_left: 60 }); },
    fps_game_cancel: () => { window.__fpsMock.state = "idle"; },
    fps_game_forget: (a) => { window.__fpsMock.history = window.__fpsMock.history.filter((r) => r.exe !== a.exe); },
    auto_game_set: (a) => { window.__autoMock.games.find((g) => g.exe === a.exe).on = a.on; },
    applied_tweaks: () => [],
    list_bloat: () => [{ pattern: "Microsoft.BingNews", name: "Noticias (MSN)", what: "App de noticias de Microsoft.", recommended: true }, { pattern: "MSTeams", name: "Microsoft Teams (personal)", what: "Chat de Teams preinstalado.", recommended: false }],
    list_tools: () => [
      { id: "latency", group: "diag", name: "Test de ping y estabilidad", what: "Mide ping, variación y pérdidas.", when: "Si notas lag.", duration: "~10 s", reboot: false, admin: false },
      { id: "disk_health", group: "diag", name: "Salud de los discos", what: "Estado, desgaste y temperatura.", when: "Si hay tirones.", duration: "Segundos", reboot: false, admin: false },
      { id: "winget_upgrade", group: "apps", name: "Actualizar todas tus apps", what: "Actualiza programas con winget.", when: "Una vez al mes.", duration: "2–20 min", reboot: false, admin: false },
      { id: "trim", group: "mant", name: "Optimizar SSD (TRIM)", what: "Le dice al SSD qué bloques ya no se usan.", when: "Una vez al mes.", duration: "1–2 min", reboot: false, admin: true },
      { id: "sfc", group: "rep", name: "Reparar archivos de Windows (SFC)", what: "Revisa los archivos del sistema.", when: "Si hay cierres inesperados.", duration: "5–20 min", reboot: false, admin: true },
    ],
    run_tool: (a) => a.id === "latency"
      ? { level: "ok", summary: "Conexión estable y rápida. Si hay lag en un juego, probablemente es el servidor.", rows: [["Cloudflare (1.1.1.1)", "12 ms · variación 1.4 ms · 0% perdidos"], ["Google (8.8.8.8)", "18 ms · variación 2.0 ms · 0% perdidos"]], note: "Ping = tiempo de ida y vuelta." }
      : a.id === "disk_health"
      ? { level: "ok", summary: "Tus discos están sanos.", rows: [["Kingston NV3 · SSD NVMe 1.0 TB", "Sano · vida restante 97% · 41 °C · 1620 h encendido"], ["KINGSTON SA400 · SSD SATA 240 GB", "Sano · vida restante 88% · 35 °C"]], note: "Vida restante: 100% es nuevo." }
      : { level: "ok", summary: "(vista previa)", rows: [], note: "" },
    bios_info: () => ({ board_maker: "Gigabyte Technology Co., Ltd.", board: "B650 EAGLE AX", bios: "F40", bios_date: "2026-05-21", cpu: "AMD Ryzen 5 9600X 6-Core Processor", firmware: "UEFI", tpm: 2, secure_boot: true, is_admin: true,
      ram: [1, 2].map((i) => ({ slot: `DIMM ${i}`, maker: "A-DATA Technology", part: "AX5U6000C4816G-BLABRWH", gb: 16, jedec: 4800, configured: 4800, rated: 6000, ddr: "DDR5" })) }),
    reboot_to_firmware: () => { throw "Vista previa: no se reinicia."; },
    list_drivers: () => [
      { name: "AMD GPIO Controller", cls: "SYSTEM", provider: "Advanced Micro Devices", version: "2.2.0.130", date: "2021-03-10" },
      { name: "Realtek Gaming 2.5GbE Family Controller", cls: "NET", provider: "Realtek", version: "1.0.0.14", date: "2024-02-20" },
      { name: "Realtek High Definition Audio", cls: "MEDIA", provider: "Realtek Semiconductor Corp.", version: "6.0.9549.1", date: "2023-06-07" },
      { name: "Controladora NVM Express estándar", cls: "SCSIADAPTER", provider: "Microsoft", version: "10.0.26100.1", date: "2006-06-21" },
      { name: "Bluetooth Intel(R) Wireless", cls: "BLUETOOTH", provider: "Intel Corporation", version: "23.60.5.10", date: "2024-07-01" },
      { name: "NVIDIA GeForce RTX 5060 Ti", cls: "DISPLAY", provider: "NVIDIA", version: "32.0.15.7283", date: "2025-05-10" },
    ],
    scan_driver_updates: () => new Promise((r) => setTimeout(() => r([
      { id: "11111111-2222-3333-4444-555555555555", title: "Advanced Micro Devices, Inc. - System - 3.0.0.0", model: "AMD GPIO Controller", maker: "Advanced Micro Devices, Inc.", cls: "System", size: 3145728, date: "2025-08-14" },
      { id: "66666666-7777-8888-9999-000000000000", title: "Realtek - Net - 1.0.0.20", model: "Realtek Gaming 2.5GbE Family Controller", maker: "Realtek", cls: "Net", size: 1572864, date: "2025-04-02" },
    ]), 900)),
  };
  if (mock[cmd]) return mock[cmd](args);
  return { ok: true, message: "(vista previa)", steps: ["Vista previa: no se cambia nada"] };
}
