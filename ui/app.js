"use strict";
// Si se abre fuera de Tauri (vista previa en navegador) usamos datos de ejemplo.
const TAURI = window.__TAURI__;
const invoke = TAURI ? TAURI.core.invoke : mockInvoke;

translateTree(document.body); // textos fijos de index.html en el idioma elegido
const $ = (s, el = document) => el.querySelector(s);
const $$ = (s, el = document) => [...el.querySelectorAll(s)];
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const icon = (id) => `<svg class="i"><use href="#i-${id}" /></svg>`;
const loading = (msg) => `<div class="card loading-card"><span class="loader"></span>${msg}</div>`;
/** Marca los hijos de un contenedor para que entren escalonados. */
// «Reducir animaciones»: el interruptor de Acerca de o el ajuste de Windows.
const MOTION_KEY = "optimaizer.motion";
try { if (localStorage.getItem(MOTION_KEY) === "reduce") document.documentElement.classList.add("reduce"); } catch {}
function motionOK() {
  return !document.documentElement.classList.contains("reduce") && !matchMedia("(prefers-reduced-motion: reduce)").matches;
}
/** Barra de progreso: se escala en vez de cambiar de anchura. */
function setBar(el, pct) {
  if (el) el.style.transform = `scaleX(${Math.max(0, Math.min(100, pct)) / 100})`;
}
function stagger(el) {
  el.classList.add("stagger");
  [...el.children].forEach((c, i) => c.style.setProperty("--i", Math.min(i, 14)));
}
const CAT_ICON = { juegos: "pad", energia: "bolt", rendimiento: "gauge", privacidad: "eye", servicios: "cog", red: "wifi", seguridad: "shield", estabilidad: "check", interfaz: "palette" };
const TOOL_ICON = { trim: "disk", component_cleanup: "layers", sfc: "check", dism: "wrench", net_reset: "wifi", store_reset: "bag", restore_ui: "undo",
  latency: "pulse", disk_health: "ssd", battery_report: "battery", winget_upgrade: "download" };
const TOOL_GROUPS = [["diag", "Comprobar", "No cambian nada: solo miden y te dicen qué hacer."], ["apps", "Programas", "Mantén al día tus apps y la Tienda."], ["mant", "Mantenimiento", "Tareas periódicas para que el equipo no se degrade."], ["rep", "Reparar", "Solo cuando algo falla."]];
/** Colaboración: rellena web / discord para que aparezcan los botones en la sección Rycerz eSports. */
const PARTNER = {
  name: "Rycerz eSports",
  instagram: "https://www.instagram.com/rycerz_esports/",
  discord: "https://discord.gg/NHBNk6B5Q",
};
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

function toast(msg, err = false) {
  const t = $("#toast");
  t.textContent = msg;
  t.className = "toast" + (err ? " err" : "");
  clearTimeout(t._h);
  t._h = setTimeout(() => t.classList.add("hidden"), 4500);
}

/** Ventana emergente con el resultado de una herramienta (verde = bien, ámbar = avisos, rojo = error). */
function showResult(title, r) {
  if (typeof r === "string") r = { level: "ok", summary: r, rows: [], note: "" };
  const lvl = ["ok", "warn", "bad"].includes(r.level) ? r.level : "ok";
  const kicker = { ok: "Completado", warn: "Completado con avisos", bad: "Necesita atención" }[lvl];
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card result-box ${lvl}" role="dialog" aria-modal="true">
    <div class="rh"><div class="ri">${icon(lvl === "ok" ? "ok" : lvl === "warn" ? "warn" : "x")}</div>
      <div><div class="rk">${kicker}</div><h3>${esc(title)}</h3></div></div>
    <div class="rb">
      <div class="summary">${esc(r.summary)}</div>
      ${r.rows?.length ? `<div class="rows">${r.rows.map(([k, v], i) => `<div style="--i:${i}"><b>${esc(k)}</b><span>${esc(v)}</span></div>`).join("")}</div>` : ""}
      ${r.note ? `<div class="note">${icon("info")} ${esc(r.note)}</div>` : ""}
      <div class="acts"><button class="btn primary" data-a="1">Entendido</button></div>
    </div></div>`;
  document.body.appendChild(bg);
  const close = () => { bg.remove(); document.removeEventListener("keydown", esc_); };
  const esc_ = (e) => { if (e.key === "Escape" || e.key === "Enter") close(); };
  document.addEventListener("keydown", esc_);
  bg.addEventListener("click", (e) => { if (e.target === bg || e.target.closest("[data-a]")) close(); });
  bg.querySelector("[data-a]").focus();
}

/** Ventana de confirmación con el estilo de la app. Devuelve true/false. */
function ask(title, body, okLabel = "Continuar", danger = false, cancelLabel = "Cancelar") {
  return new Promise((resolve) => {
    const bg = document.createElement("div");
    bg.className = "modal-bg";
    bg.innerHTML = `<div class="card glow modal"><h3>${esc(title)}</h3><div class="body">${esc(body)}</div>
      <div class="acts"><button class="btn ghost" data-a="0">${esc(cancelLabel)}</button><button class="btn ${danger ? "danger" : "primary"}" data-a="1">${esc(okLabel)}</button></div></div>`;
    document.body.appendChild(bg);
    bg.addEventListener("click", (e) => {
      const a = e.target.closest("[data-a]");
      if (!a && e.target !== bg) return;
      bg.remove();
      resolve(a?.dataset.a === "1");
    });
  });
}

// ───────────────────────── navegación ─────────────────────────
const LOADERS = {
  mediciones: () => { renderBench(); loadFpsGame(); },
  limpieza: () => state.scan.length ? renderClean() : scan(),
  inicio: loadStartup, juego: loadGame, respaldo: loadApplied, ajustes: renderTweaks,
  apps: loadBloat, herramientas: loadTools, rycerz: loadRycerz, drivers: loadDrivers, bios: loadBios,
};
function go(view) {
  const swap = () => {
    $$(".nav").forEach((x) => x.classList.toggle("active", x.dataset.view === view));
    $$(".view").forEach((v) => v.classList.toggle("active", v.id === "view-" + view));
    $(".content").scrollTop = 0;
    $("#crumb").textContent = $(`.nav[data-view="${view}"]`)?.textContent.trim() || "";
    document.body.classList.toggle("team", view === "rycerz"); // colores de Rycerz eSports en su sección
    moveGlider();
    LOADERS[view]?.();
  };
  // Transición nativa del motor (fundido suave entre vistas) si está disponible.
  if (document.startViewTransition && motionOK()) document.startViewTransition(swap);
  else swap();
}
/** Barra luminosa que se desliza hasta el botón activo del menú. */
function moveGlider() {
  const a = $(".nav.active"), g = $("#nav-glider");
  if (!a || !g) return;
  g.style.transform = `translateY(${a.offsetTop}px)`;
  g.style.height = a.offsetHeight + "px";
}
window.addEventListener("resize", moveGlider);
requestAnimationFrame(moveGlider);
$$(".nav").forEach((b) => b.addEventListener("click", () => go(b.dataset.view)));
document.addEventListener("click", (e) => {
  const u = e.target.closest("[data-url]");
  if (u) invoke("open_url", { url: u.dataset.url });
  const g = e.target.closest("[data-go]");
  if (g) go(g.dataset.go);
  const r = e.target.closest("[data-run]");
  if (r) quickTool(r);
});

/** Ejecuta una herramienta rápida desde un botón (p. ej. abrir ajustes de pantalla o medir el ping). */
async function quickTool(b) {
  const id = b.dataset.run, label = b.innerHTML;
  b.disabled = true;
  b.innerHTML = '<span class="loader"></span>' + (id === "latency" ? "Midiendo…" : "Abriendo…");
  try {
    const r = await invoke("run_tool", { id });
    if (id === "latency") { state.latency = r; renderReady(); showResult("Test de conexión", r); }
    else toast(r.summary);
  } catch (e) { toast(String(e), true); }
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
document.addEventListener("visibilitychange", () => document.documentElement.classList.toggle("paused", document.hidden));

// ───────────────────────── monitor en vivo ─────────────────────────
async function tickStats() {
  if (document.hidden) return;
  try {
    const s = await invoke("live_stats");
    const cpu = Math.round(s.cpu), ram = Math.round(s.ram);
    setSeg($("#cpu-seg"), cpu);
    $("#cpu-val").textContent = cpu + "%";
    setSeg($("#ram-seg"), ram);
    $("#ram-val").textContent = ram + "%";
  } catch { /* sin datos */ }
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
  juegos: "Ajustes que afectan directamente a cómo Windows trata los juegos: latencia, grabación en segundo plano, prioridad de CPU y del ratón.",
  energia: "Controla cuánto deja Windows 'dormir' a tu CPU. En escritorio conviene no ahorrar energía; en portátil solo cuando está enchufado.",
  rendimiento: "Animaciones, indexado y tareas de fondo que consumen recursos sin que lo notes. Ideal para equipos modestos.",
  privacidad: "Telemetría, anuncios y procesos de Microsoft que se ejecutan en segundo plano. Menos procesos = más recursos para el juego.",
  servicios: "Servicios de Windows que casi nadie necesita. Pasan a 'Manual': si algo los necesita, arrancan solos.",
  red: "Ajustes de conexión. El ping depende sobre todo de tu conexión y del servidor del juego; aquí solo hay cambios con efecto real.",
  estabilidad: "Ajustes comprobados que evitan los problemas más comunes: drivers sustituidos por Windows Update, reinicios inesperados, USB que se desconectan y SSD sin TRIM. No suben FPS: hacen que el PC falle menos.",
  seguridad: "La mayor ganancia de FPS medida en Windows 11 está aquí, pero reduce protecciones. Lee cada aviso antes de activarlo.",
  interfaz: "Personalización y comodidad. No cambian FPS, pero hacen Windows más cómodo.",
};
const IMPACT = { alta: [3, "Alto"], media: [2, "Medio"], baja: [1, "Bajo"], calidad: [0, "Comodidad"] };
const RISK = { bajo: ["safe", "Seguro"], medio: ["care", "Con cuidado"], alto: ["risk", "Riesgoso"] };
const LEVEL = ["Manual", "Estándar", "Moderado", "Extremo"];

function impactMeter(t) {
  const [n, label] = IMPACT[t.evidence] || [0, "—"];
  return `<div class="impact"><span class="lbl">Impacto FPS</span><div class="bars">${[1, 2, 3].map((i) => `<span class="${i <= n ? "on" : ""}"></span>`).join("")}</div><span class="txt">${label}</span></div>`;
}
/** «En tu PC»: veredicto y motivo del ajuste para este equipo (reglas en fit.js). */
const fit = (t) => tweakFit(t, state.sys);
function fitLine(t) {
  const f = fit(t);
  if (f.v === "same") return `<div class="fit same"><b>En tu PC:</b> ${FIT_LABEL.same}.</div>`;
  return `<div class="fit ${f.v}"><b>${FIT_LABEL[f.v]}:</b> ${esc(f.why)}</div>`;
}
function badges(t) {
  const [cls, word] = RISK[t.risk] || ["", t.risk];
  return `<span class="badge ${cls}">${word}</span><span class="badge lvl">${LEVEL[t.level]}</span>${t.reboot ? '<span class="badge">requiere reinicio</span>' : ""}`;
}

// ───────────────────────── perfiles ─────────────────────────
const PROFILES = [
  { lvl: 1, name: "Estándar", color: "#00f0a8", tag: "Seguro para cualquier PC", gain: "+2–5% FPS", for: "Ideal para: portátiles, PCs de oficina o si es tu primera vez.",
    points: ["Quita grabación en segundo plano, anuncios y telemetría", "Juegos en ventana con menos latencia", "Limpia temporales y reportes de error", "No toca energía ni seguridad"] },
  { lvl: 2, name: "Moderado", color: "#ffb020", tag: "Recomendado para jugar", gain: "+5–10% FPS", for: "Ideal para: PCs gamer de escritorio y portátiles gaming enchufados.",
    points: ["Todo lo de Estándar", "Plan de máximo rendimiento (o 'Mejor rendimiento' en portátil)", "HAGS, prioridad multimedia, efectos visuales ligeros", "Servicios innecesarios a manual y limpieza de cachés"] },
  { lvl: 3, name: "Extremo", color: "#ff3d6e", tag: "Máximo FPS, con concesiones", gain: "+10–15% FPS", for: "Ideal para: jugadores competitivos que aceptan menos seguridad y búsqueda.",
    points: ["Todo lo de Moderado", "Sin aparcamiento de núcleos ni Power Throttling", "Indexación y SysMain desactivados", "Opcional: desactivar Integridad de memoria (VBS)"] },
];

const isLaptop = () => !!state.sys?.is_laptop;
const build = () => state.sys?.build || 0;
const recommendedLevel = () => (isLaptop() ? 1 : 2);

function tweakSupported(t) {
  if (t.min_build && build() && build() < t.min_build) return "Requiere una versión más nueva de Windows";
  if (isLaptop() && t.laptop === "skip") return "No recomendado en portátiles";
  if (!isLaptop() && t.laptop === "only") return "Solo para portátiles";
  if (t.requires === "ssd" && state.sys && state.sys.disk_type !== "SSD") return "Solo si Windows está en un SSD";
  return null;
}
function profileTweaks(lvl) {
  return state.catalog.tweaks.filter((t) => t.level >= 1 && t.level <= lvl && !tweakSupported(t) && fit(t).v !== "bad");
}
/** Ajustes del perfil que se quedan fuera porque en este PC rompen algo que usas. */
function profileSkipped(lvl) {
  return state.catalog.tweaks.filter((t) => t.level >= 1 && t.level <= lvl && !tweakSupported(t) && fit(t).v === "bad");
}
/** Por qué un perfil es (o no es) el indicado para este PC, en una o dos frases. */
function profileWhy(p) {
  const rec = recommendedLevel();
  const parts = [];
  if (p.lvl === rec)
    parts.push(isLaptop()
      ? "<b>Tu PC es portátil:</b> mejora sin tocar la energía ni la batería."
      : "<b>Tu PC es de sobremesa:</b> sube el rendimiento sin quitar seguridad.");
  const skip = profileSkipped(p.lvl);
  if (skip.length) parts.push(`En tu PC se omite${skip.length > 1 ? "n" : ""} ${skip.map((t) => `«${esc(t.name)}»`).join(", ")}: no te conviene${skip.length > 1 ? "n" : ""}.`);
  return parts.length ? `<div class="p-why">${parts.join(" ")}</div>` : "";
}

function renderProfiles() {
  const rec = recommendedLevel();
  $("#profiles").innerHTML = PROFILES.map((p) => `
    <div class="card profile ${state.selectedProfile === p.lvl ? "selected" : ""}" data-lvl="${p.lvl}" style="--pc:${p.color}">
      ${p.lvl === rec ? '<span class="recommended">Recomendado</span>' : ""}
      <div class="p-name">${p.name}</div>
      <div class="p-tag">${p.tag}</div>
      <div class="power">${Array.from({ length: 9 }, (_, i) => `<span class="${i < p.lvl * 3 ? "on" : ""}"></span>`).join("")}</div>
      <div class="p-gain"><span>Ganancia esperada</span><b>${p.gain}</b></div>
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
  $("#pp-title").textContent = `${p.name}: ${pending} de ${list.length} ajustes por aplicar`;
  $("#pp-list").innerHTML = list.map((t) => {
    const on = state.status[t.id]?.state === "on";
    const checked = !on && !t.confirm;
    return `<label class="tw ${on ? "on" : ""}">
      <input type="checkbox" class="pp-item" value="${t.id}" ${checked ? "checked" : ""} ${on ? "disabled" : ""} style="margin-top:3px" />
      <div>
        <div class="name">${esc(t.name)} ${on ? '<span class="badge st-on">' + icon("check") + ' ya activo</span>' : ""}</div>
        <div class="desc">${esc(t.description)}</div>
        ${t.warning ? `<div class="warning">${warnIcon}${esc(t.warning)}</div>` : ""}
        ${t.confirm ? `<div class="warning">No se marca solo: márcalo tú si aceptas el riesgo.</div>` : ""}
        ${fitLine(t)}
        <div class="meta">${badges(t)}</div>
      </div>
      ${impactMeter(t)}
    </label>`;
  }).join("");
  const skipped = profileSkipped(lvl);
  if (skipped.length)
    $("#pp-list").insertAdjacentHTML("beforeend", `<p class="muted small">Se omite${skipped.length > 1 ? "n" : ""} porque en tu PC no te conviene${skipped.length > 1 ? "n" : ""} (puedes activar${skipped.length > 1 ? "los" : "lo"} a mano en Ajustes):</p>` +
      skipped.map((t) => `<div class="tw"><span></span><div><div class="name">${esc(t.name)}</div>${fitLine(t)}</div></div>`).join(""));
  $("#pp-clean").innerHTML = cleanTargetsFor(lvl).map((c) => `<span class="chip">${icon("broom")} ${esc(c.name)}</span>`).join("") || '<span class="muted">—</span>';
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
const CLEAN_FALLBACK = [
  { id: "user_temp", name: "Archivos temporales del usuario", level: 1 }, { id: "win_temp", name: "Temporales de Windows", level: 1 },
  { id: "crash", name: "Reportes de error y volcados", level: 1 }, { id: "thumbs", name: "Caché de miniaturas", level: 1 },
  { id: "wu_cache", name: "Descargas de Windows Update", level: 2 }, { id: "delivery", name: "Caché de Optimización de distribución", level: 2 },
  { id: "browsers", name: "Caché de navegadores", level: 2 }, { id: "apps_cache", name: "Caché de Discord, Steam y Spotify", level: 2 },
];

function log(html, cls = "") {
  const l = $("#pp-log");
  l.classList.remove("hidden");
  l.insertAdjacentHTML("beforeend", `<div class="${cls}">${html}</div>`);
  l.scrollTop = l.scrollHeight;
}

$("#hero-optimize").addEventListener("click", () => { go("perfiles"); selectProfile(state.selectedProfile || recommendedLevel()); });

$("#pp-apply").addEventListener("click", async () => {
  if (state.busy) return;
  const ids = $$(".pp-item:checked").map((i) => i.value);
  if (!ids.length) return toast("No hay ajustes marcados");
  const risky = ids.map((id) => state.catalog.tweaks.find((t) => t.id === id)).filter((t) => t.confirm);
  if (risky.length && !(await ask("Ajustes de riesgo alto", risky.map((t) => `• ${t.name}\n  ${t.warning}`).join("\n\n"), "Aplicar igualmente", true))) return;
  if (!state.bench?.before && await ask("Mide tu PC antes de optimizar", "Así podrás ver la diferencia real después, FPS incluidos. Tarda unos 35 segundos.", "Medir primero", false, "Optimizar sin medir")) {
    await runBench("before");
  }
  state.busy = true;
  $("#pp-apply").disabled = true;
  $("#pp-log").innerHTML = "";
  $("#pp-next").classList.add("hidden");
  let reboot = false, explorer = false, fails = 0, freed = 0;
  const done = [], failed = [];
  try {
    if ($("#pp-restore").checked) {
      log("Creando punto de restauración…", "info");
      try { log("[ OK ] " + esc(await invoke("create_restore_point")), "ok"); }
      catch (e) { log("[FAIL] Punto de restauración: " + esc(e) + " (continuamos: igualmente guardamos tus valores originales)", "err"); }
    }
    for (const id of ids) {
      const t = state.catalog.tweaks.find((x) => x.id === id);
      const row = $(`#pp-list .pp-item[value="${id}"]`)?.closest(".tw");
      row?.classList.add("doing");
      if (row && motionOK()) row.scrollIntoView({ block: "nearest", behavior: "smooth" });
      const r = await invoke("apply_tweak", { id });
      row?.classList.replace("doing", r.ok ? "applied" : "failed");
      if (r.ok) { done.push(t); log(`[ OK ] ${esc(t.name)}`, "ok"); } else { fails++; failed.push(t); log(`[FAIL] ${esc(t.name)}: ${esc(r.message)}`, "err"); }
      reboot ||= r.ok && r.reboot; explorer ||= r.ok && r.restart_explorer;
    }
    const cleanIds = cleanTargetsFor(state.selectedProfile).map((c) => c.id);
    if (cleanIds.length) {
      log("Limpiando archivos basura…", "info");
      const res = await invoke("clean_junk", { ids: cleanIds });
      freed = res.reduce((a, r) => a + r.freed, 0);
      log(`[ OK ] Liberado: ${fmtBytes(freed)}`, "ok");
      state.scan = [];
      $("#m-junk").textContent = fmtBytes(0);
    }
    if (explorer) { await invoke("restart_explorer"); log("[ OK ] Explorador reiniciado", "ok"); }
    log(`<b>Listo.</b> ${ids.length - fails} ajustes aplicados${fails ? `, ${fails} con errores` : ""}.`, "info");
    if (ids.length > fails) {
      await invoke("bench_mark", { profile: PROFILES[state.selectedProfile - 1]?.name || "" }).catch(() => {});
      await loadBench();
    }
    const auto = await invoke("auto_game_status").then((x) => x.enabled).catch(() => false);
    await refreshStatus(true);
    showNext({ done, failed, freed, auto });
  } finally {
    state.busy = false;
    $("#pp-apply").disabled = false;
    await refreshStatus();
    renderScore();
    if (state.selectedProfile) selectProfile(state.selectedProfile, true);
  }
});

// ───────────────────────── ajustes individuales ─────────────────────────
function renderTabs() {
  $("#tw-tabs").innerHTML = state.catalog.categories.map((c) => {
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
  const items = state.catalog.tweaks.filter((t) => (q ? (t.name + t.description).toLowerCase().includes(q) : t.category === state.tab));
  $("#tw-intro").textContent = q ? `Resultados para "${q}" en todas las categorías.` : CAT_HELP[state.tab] || "";
  const safe = q ? [] : safePending(state.tab);
  const total = q ? 0 : state.catalog.tweaks.filter((t) => t.category === state.tab && t.risk === "bajo" && t.level >= 1 && !tweakSupported(t)).length;
  $("#tw-bulk").innerHTML = q || !total ? "" : safe.length
    ? `<span class="muted">${total - safe.length} de ${total} ajustes seguros de esta sección activados.</span><button class="btn primary sm" id="tw-apply-safe">${icon("check")} Activar los ${safe.length} seguros</button>`
    : `<span class="muted">${icon("check")} Todos los ajustes seguros de esta sección están activados.</span>`;
  $("#tw-apply-safe")?.addEventListener("click", () => applySafe(state.tab));
  $("#tw-list").innerHTML = items.map((t) => {
    const st = state.status[t.id]?.state || "off";
    const unsupported = tweakSupported(t);
    return `<div class="tw ${st === "on" ? "on" : ""} ${unsupported && st !== "on" ? "disabled" : ""}">
      <label class="switch" title="${st === "partial" ? "Aplicado parcialmente" : ""}">
        <input type="checkbox" data-tw="${t.id}" ${st === "on" ? "checked" : ""} ${unsupported && st !== "on" ? "disabled" : ""} /><span></span>
      </label>
      <div>
        <div class="name">${esc(t.name)} ${st === "partial" ? '<span class="badge care">parcial</span>' : ""}</div>
        <div class="desc">${esc(t.description)}</div>
        ${unsupported ? `<div class="warning">${esc(unsupported)}</div>` : fitLine(t)}
        ${t.warning ? `<div class="warning">${warnIcon}${esc(t.warning)}</div>` : ""}
        <div class="meta">${badges(t)}${(t.sources || []).map((s, i) => `<button class="btn link" data-url="${esc(s)}">fuente ${i + 1}</button>`).join("")}</div>
      </div>
      ${impactMeter(t)}
    </div>`;
  }).join("") || '<p class="muted">Sin resultados.</p>';
  stagger($("#tw-list"));
  $$("[data-tw]").forEach((inp) => inp.addEventListener("change", () => toggleTweak(inp)));
}
$("#tw-search").addEventListener("input", renderTweaks);

/** Ajustes de riesgo bajo, incluidos en algún perfil y compatibles con este PC, que aún no están activados. */
function safePending(cat) {
  return state.catalog.tweaks.filter((t) => t.category === cat && t.risk === "bajo" && t.level >= 1 && !tweakSupported(t) && fit(t).v !== "bad" && state.status[t.id]?.state !== "on");
}

async function applySafe(cat) {
  const list = safePending(cat);
  if (!list.length) return;
  const name = state.catalog.categories.find((c) => c.id === cat)?.name || cat;
  if (!(await ask(`Activar lo seguro de ${name}`, list.map((t) => `• ${t.name}`).join("\n") + "\n\nCada uno se puede desactivar aquí mismo y vuelve tu valor original exacto.", `Activar ${list.length}`))) return;
  const btn = $("#tw-apply-safe");
  if (btn) { btn.disabled = true; btn.textContent = "Aplicando…"; }
  let fails = 0, reboot = false, explorer = false;
  for (const t of list) {
    const r = await invoke("apply_tweak", { id: t.id }).catch((e) => ({ ok: false, message: String(e) }));
    if (!r.ok) fails++;
    reboot ||= r.ok && r.reboot; explorer ||= r.ok && r.restart_explorer;
  }
  if (explorer) await invoke("restart_explorer").catch(() => {});
  await refreshStatus();
  renderTweaks();
  renderScore();
  toast(fails ? `${list.length - fails} activados, ${fails} con error. Revisa cada uno en la lista.` : `${list.length} ajustes activados${reboot ? " — reinicia para que surtan efecto" : ""}.`, !!fails);
}

async function toggleTweak(inp) {
  const t = state.catalog.tweaks.find((x) => x.id === inp.dataset.tw);
  const f = fit(t);
  if (inp.checked && f.v === "bad" && !(await ask(`${t.name}: no te conviene`, `${f.why}\n\n¿Aplicarlo igualmente? Se puede desactivar aquí mismo y vuelve tu valor original exacto.`, "Aplicar igualmente", true))) { inp.checked = false; return; }
  if (inp.checked && t.confirm && f.v !== "bad" && !(await ask(t.name, t.warning, "Aplicar", true))) { inp.checked = false; return; }
  inp.disabled = true;
  const r = await invoke(inp.checked ? "apply_tweak" : "revert_tweak", { id: t.id });
  if (r.ok && r.restart_explorer) await invoke("restart_explorer");
  toast(r.ok || r.unchanged ? `${t.name}: ${r.message}${r.ok && r.reboot ? " — reinicia para que surta efecto" : ""}` : `Error: ${r.message}`, !r.ok && !r.unchanged);
  await refreshStatus();
  renderTweaks();
  renderScore();
}

async function refreshStatus(wait = false) {
  state.status = await invoke("get_tweak_status");
  // El diagnóstico del Panel (plan de energía, HAGS, VBS…) también cambia al aplicar o revertir.
  const p = invoke("get_system_info").then((s) => { state.sys = s; renderPanel(); renderScore(); }).catch(() => {});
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
    out.push([`<b>Activa XMP/EXPO en la BIOS.</b> Tu RAM va a ${s.ram_configured} y puede ir a ${s.ram_rated || s.ram_speed}. Suele dar más FPS que cualquier ajuste de Windows.`,
      `<button class="btn sm" data-go="bios">Ver cómo</button>`]);
  if (s.refresh_hz && s.refresh_max > s.refresh_hz + 1)
    out.push([`<b>Sube tu pantalla a ${s.refresh_max} Hz.</b> Ahora va a ${s.refresh_hz} Hz. Es la mejora de fluidez que más se nota.`,
      `<button class="btn sm" data-run="display_settings">Cambiar</button>`]);
  for (const g of driverAges())
    if (g.days > 180)
      out.push([`<b>Actualiza el driver de ${g.short}.</b> El tuyo es de hace ${Math.round(g.days / 30)} meses. Descárgalo solo de la web oficial.`,
        `<button class="btn sm" data-url="${g.url}">Descargar</button>`]);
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
    ? ` ${failed.length} no se ${n(failed.length, "pudo", "pudieron")} aplicar: ${names(failed)}. Puedes reintentar${n(failed.length, "lo", "los")} en Ajustes.`
    : "";
  const changed = `<div class="blk"><h3>Qué cambió</h3>
    <div><b>${done.length} ${n(done.length, "ajuste aplicado", "ajustes aplicados")}</b>${freed ? ` y ${fmtBytes(freed)} de archivos basura borrados` : ""}.${failText}</div>
    ${notes.length
      ? `<div>Lo que vas a notar distinto:</div><ul>${notes.map((t) => `<li><b>${esc(t.name)}:</b> ${esc(t.warning)}</li>`).join("")}</ul>`
      : "<div>Nada cambia en cómo usas Windows: los cambios son internos.</div>"}</div>`;

  const steps = [];
  if (needsReboot.length)
    steps.push(`${names(needsReboot)} ${n(needsReboot.length, "se completa", "se completan")} al reiniciar. Hasta entonces no ${n(needsReboot.length, "hace", "hacen")} efecto.`);
  if (measure) {
    steps.push("Pulsa <b>Reiniciar y medir</b>: el PC se reinicia a los 10 segundos. Guarda antes lo que tengas abierto. Si prefieres reiniciar más tarde, pasará lo mismo en tu próximo reinicio.");
    steps.push("Entra en Windows como siempre. Al minuto, <b>Optimaizer se abre solo y sin pedirte permiso</b>: ya quedó programado al aplicar el perfil.");
    steps.push("Mide tu PC unos 35 segundos. <b>No abras nada ni muevas el ratón</b> mientras tanto, para que la comparación sea justa.");
    steps.push("Al terminar verás el antes y el después en Mediciones.");
  } else if (needsReboot.length) {
    steps.push("Reinicia cuando te venga bien.");
  }
  if (steps.length)
    steps.push(auto
      ? "Con el Modo Partida automático, Optimaizer se abre junto al reloj al entrar en Windows, sin pedirte permiso."
      : `${measure ? "Las veces que lo abras tú" : "Cuando abras Optimaizer tú"}, Windows te preguntará si permites que haga cambios en el equipo. <b>Acepta:</b> lo necesita para aplicar y deshacer ajustes. No es un fallo.`);
  const reboot = `<div class="blk"><h3>${steps.length ? "Qué va a pasar al reiniciar" : "No hace falta reiniciar"}</h3>
    ${steps.length ? `<ol>${steps.map((x) => `<li>${x}</li>`).join("")}</ol>` : "<div>Todo lo aplicado ya funciona.</div>"}
    <div>Si algo no te convence, en <b>Respaldo</b> puedes deshacer cada ajuste o todos: vuelve tu valor original exacto.</div></div>`;

  const yours = `<div class="blk"><h3>Lo que te toca a ti</h3>
    ${todo.length
      ? `<div>Optimaizer no puede hacerlo desde Windows, y es lo que más se nota:</div><div class="todo">${todo.map(([t, a]) => `<div><span>${t}</span>${a}</div>`).join("")}</div>`
      : "<div>Nada: lo que se puede mejorar desde Windows ya está hecho.</div>"}</div>`;

  const acts = measure
    ? `<button class="btn ghost" data-next="later">Más tarde</button><button class="btn primary" data-next="measure">${icon("gauge")} Reiniciar y medir</button>`
    : needsReboot.length
      ? `<button class="btn ghost" data-next="later">Más tarde</button><button class="btn primary" data-next="reboot">Reiniciar ahora</button>`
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
      toast(measure ? "De acuerdo. Cuando reinicies, Optimaizer se abrirá solo al minuto de entrar y medirá el después." : "De acuerdo. Los cambios se completarán la próxima vez que reinicies.");
      return;
    }
    enable(false);
    invoke(a === "measure" ? "bench_reboot_and_measure" : "reboot_now")
      .then(() => toast("Reiniciando en 10 segundos…"))
      .catch((e) => { toast("No se pudo reiniciar: " + e, true); enable(true); });
  }));
}

// ───────────────────────── panel ─────────────────────────
function renderPanel() {
  const s = state.sys;
  const card = (ic, label, value, sub = "") => `<div class="card hw"><div class="ic">${icon(ic)}</div><div><div class="label">${label}</div><div class="value">${esc(value)}</div><div class="sub">${esc(sub)}</div></div></div>`;
  $("#hw").innerHTML = [
    card("cpu", "Procesador", s.cpu || "—", s.cores ? `${s.cores} núcleos · ${s.threads} hilos` : ""),
    card("gpu", "Gráfica", (s.gpus || []).join(" + ") || "—"),
    card("ram", "Memoria RAM", fmtBytes(s.ram_total), s.ram_speed ? `${s.ram_modules} módulo(s) · ${s.ram_configured || s.ram_speed} MHz` : ""),
    card("disk", "Disco del sistema", `${fmtBytes(s.disk_free)} libres`, `${s.disk_type || ""} de ${fmtBytes(s.disk_total)}`),
    card("win", "Windows", s.os || "—", s.build ? `${s.display_version || ""} · compilación ${s.build}.${s.ubr}` : ""),
    card("pc", "Tipo de equipo", s.is_laptop ? "Portátil" : "Escritorio", s.is_laptop ? (s.on_ac ? "Conectado a la corriente" : "Usando batería") : (s.model || "")),
  ].join("");

  const d = [];
  let issues = 0;
  // `w`: cuánto pesa en el rendimiento de este PC. El Panel enseña primero lo crítico y, dentro, lo que más pesa.
  const item = (lvl, t, desc, act = "", counts = true, w = 0) => {
    if (lvl !== "good" && counts) issues++;
    const tag = { good: "OK", warn: "Mejorable", bad: "Crítico" }[lvl];
    d.push({ lvl, w, html: `<div class="diag ${lvl}"><span class="tag">${tag}</span><div><div class="t">${t}</div><div class="d">${desc}</div></div>${act ? `<div>${act}</div>` : "<div></div>"}</div>` });
  };
  const btn = (view, label) => `<button class="btn sm" data-go="${view}">${label}</button>`;

  if (!s.is_admin) item("bad", "Sin permisos de administrador", "Muchos ajustes no se podrán aplicar. Cierra y abre Optimaizer con clic derecho → Ejecutar como administrador.", "", false, 100);
  const hvciFit = fit({ id: "hvci_off" });
  if (s.hvci_running === true && hvciFit.v === "bad") item("good", "Integridad de memoria activada, y en tu PC conviene así", esc(hvciFit.why));
  else if (s.hvci_running === true) item("warn", "Integridad de memoria (VBS/HVCI) activada",
    (hvciFit.v === "good" ? esc(hvciFit.why) + " " : "") + "Es lo que más FPS cuesta en Windows 11: entre 4% y 10% en juegos limitados por CPU. Desactivarla reduce la seguridad: decide tú.",
    btn("ajustes", "Ver"), true, hvciFit.v === "good" ? 75 : 60);
  else if (s.hvci_running === false) item("good", "Integridad de memoria desactivada", "No hay penalización por VBS/HVCI.");
  const plan = (s.power_name || "").toLowerCase();
  const perfPlan = /rendimiento|performance|optimaizer/.test(plan) && !/equilibrado|balanced/.test(plan);
  if (s.is_laptop) item("good", `Plan de energía: ${esc(s.power_name || "?")}`, "En portátiles recomendamos 'Mejor rendimiento' solo enchufado (perfil Moderado).");
  else item(perfPlan ? "good" : "warn", `Plan de energía: ${esc(s.power_name || "?")}`, perfPlan ? "Plan de alto rendimiento activo: la CPU no baja frecuencias." : "Un plan de alto rendimiento evita que la CPU baje frecuencias y aparque núcleos.", perfPlan ? "" : btn("perfiles", "Optimizar"), true, 50);
  if (s.game_dvr === 1) item("warn", "Grabación en segundo plano activada", "La Game Bar puede estar capturando vídeo mientras juegas.", btn("perfiles", "Optimizar"), true, 20);
  const hagsFit = fit({ id: "hags_on" });
  if (s.hags !== 2) item("warn", "Programación de GPU por hardware (HAGS) desactivada",
    hagsFit.v === "good" || hagsFit.v === "low" ? esc(hagsFit.why) : "Necesaria para DLSS Frame Generation en NVIDIA RTX 40/50 y reduce algo de latencia.",
    btn("ajustes", "Activar"), hagsFit.v !== "low", hagsFit.v === "good" ? 65 : hagsFit.v === "low" ? 5 : 30);
  const JEDEC = [2133, 2400, 2666, 4800];
  if (s.ram_rated && s.ram_configured && s.ram_configured < s.ram_rated - 100)
    item("bad", `Tu RAM es de ${s.ram_rated} MT/s pero funciona a ${s.ram_configured}`, `XMP/EXPO está apagado: estás perdiendo un ${Math.round((s.ram_rated / s.ram_configured - 1) * 100)}% de velocidad de memoria. Te explicamos cómo activarlo en tu placa.`, btn("bios", "Ver cómo"), true, 90);
  else if (s.ram_rated && s.ram_configured) item("good", `RAM a su velocidad real (${s.ram_configured} MT/s)`, "XMP/EXPO activo.");
  else if (s.ram_speed && s.ram_configured && s.ram_configured < s.ram_speed - 100)
    item("bad", `Tu RAM va a ${s.ram_configured} MHz pero soporta ${s.ram_speed} MHz`, "Activa XMP / EXPO / DOCP en la BIOS. Suele dar más FPS que cualquier ajuste de Windows.", btn("bios", "Ver cómo"), true, 90);
  else if (JEDEC.includes(s.ram_configured))
    item("warn", `RAM a ${s.ram_configured} MHz: probablemente sin XMP/EXPO`, `${s.ram_configured} MHz es la velocidad base estándar. Si tus módulos son más rápidos (p. ej. DDR5-6000 o DDR4-3200), activa XMP/EXPO en la BIOS: suele dar más FPS que cualquier ajuste de Windows.`, btn("bios", "Ver cómo"), true, 70);
  else if (s.ram_configured) item("good", `RAM a ${s.ram_configured} MHz`, "Velocidad por encima de la base: XMP/EXPO parece activo.");
  if (s.ram_modules === 1) item("warn", "Un solo módulo de RAM", "Con un módulo la RAM funciona en canal simple: en juegos puede costar 10–20% de FPS frente a dos módulos (dual channel).", "", true, 80);
  if (s.refresh_hz && s.refresh_max > s.refresh_hz + 1)
    item("bad", `Tu pantalla va a ${s.refresh_hz} Hz pero admite ${s.refresh_max} Hz`, "Windows a veces deja el monitor a 60 Hz tras instalar drivers o cambiar el cable. Súbelo en Pantalla avanzada → Frecuencia de actualización: es la mejora de fluidez que más se nota.", `<button class="btn sm" data-run="display_settings">Cambiar</button>`, true, 95);
  else if (s.refresh_hz >= 100) item("good", `Pantalla a ${s.refresh_hz} Hz`, "Tu monitor ya funciona a su frecuencia máxima.");
  for (const g of driverAges()) {
    if (g.days > 180) item("warn", `Driver de ${g.short} de hace ${Math.round(g.days / 30)} meses`, "Los drivers nuevos traen mejoras de rendimiento para juegos recientes y corrigen fallos. Descárgalo solo de la web oficial.", `<button class="btn sm" data-url="${g.url}">Descargar</button>`, true, 45);
    else item("good", `Driver de ${g.short} reciente`, `Versión ${esc(g.version)}, del ${esc(g.date)}.`);
  }
  if (s.disk_total && s.disk_free / s.disk_total < 0.12) item("warn", "Poco espacio libre en el disco", "Menos del 12% libre puede causar tirones al cargar.", btn("limpieza", "Limpiar"), true, 40);
  if (s.disk_type === "HDD") item("warn", "Windows está en un disco duro mecánico", "Un SSD es la mejora que más se nota en tiempos de carga y tirones.", "", true, 55);
  const ORDER = { bad: 0, warn: 1, good: 2 };
  d.sort((a, b) => ORDER[a.lvl] - ORDER[b.lvl] || b.w - a.w);
  $("#diag").innerHTML = d.map((x) => x.html).join("");
  stagger($("#diag"));
  stagger($("#hw"));
  state.diagIssues = issues;

  renderFoot();
  $("#pill-admin").className = "pill " + (s.is_admin ? "on" : "off");
  $("#pill-admin").textContent = s.is_admin ? "Admin" : "Sin admin";
  $("#pill-admin").title = s.is_admin ? "Optimaizer tiene permisos de administrador" : "Ábrelo como administrador para aplicar ajustes";
}

/** Gráficas dedicadas con la antigüedad de su driver y la web oficial para actualizarlo. */
function driverAges() {
  const VENDORS = [
    [/nvidia/i, "NVIDIA", "https://www.nvidia.com/es-es/drivers/"],
    [/radeon rx|radeon pro|radeon\(tm\) rx/i, "AMD Radeon", "https://www.amd.com/es/support/download/drivers.html"],
    [/intel.*arc/i, "Intel Arc", "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html"],
  ];
  return (state.sys?.gpu_drivers || []).flatMap((g) => {
    const v = VENDORS.find(([re]) => re.test(g.name || ""));
    if (!v || !g.date) return [];
    return [{ short: v[1], url: v[2], date: g.date, version: g.version, days: (Date.now() - Date.parse(g.date)) / 864e5 }];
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
  const [grade, title, lead] =
    score >= 85 ? ["Nivel PRO", "Tu PC está <em>a tope</em>", "Ya tienes casi todo optimizado. Revisa los avisos de abajo: lo que queda suele estar en la BIOS o en la seguridad."]
    : score >= 60 ? ["Buen nivel", "Tu PC puede dar <em>más</em>", `Te faltan ${list.length - on} ajustes del perfil recomendado. Un clic y listo.`]
    : ["Sin optimizar", "Tu PC está <em>frenado</em>", `Hay ${list.length - on} ajustes recomendados sin aplicar y ${state.diagIssues} avisos. Pulsa Optimizar ahora.`];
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
async function scan() {
  $("#clean-list").innerHTML = loading("Analizando tu disco…");
  $("#scan-btn").disabled = true;
  try {
    state.scan = await invoke("scan_junk");
    renderClean();
  } finally { $("#scan-btn").disabled = false; }
}
function renderClean(results = {}) {
  const max = Math.max(1, ...state.scan.map((c) => c.bytes));
  const admin = !!state.sys?.is_admin;
  $("#clean-list").innerHTML = state.scan.map((c) => {
    const r = results[c.id];
    const notes = [];
    if (c.admin && !admin) notes.push(`<div class="warning">${warnIcon}Carpeta del sistema: sin administrador solo se ve y se limpia una parte.</div>`);
    if ((c.running || []).length) notes.push(`<div class="warning">${warnIcon}${esc(c.running.join(", "))} ${c.running.length > 1 ? "están abiertos: ciérralos" : "está abierto: ciérralo"} antes para limpiar todo.</div>`);
    if (r) notes.push(r.note
      ? `<div class="result part">${icon("warn")}Liberado ${fmtBytes(r.freed)} · quedan ${fmtBytes(r.remaining)}. ${esc(r.note)}</div>`
      : `<div class="result ok">${icon("check")}Liberado ${fmtBytes(r.freed)}. Limpio.</div>`);
    return `<label class="tw">
      <input type="checkbox" class="cl-item" value="${c.id}" ${c.level >= 1 && c.bytes > 0 ? "checked" : ""} style="margin-top:3px" />
      <div><div class="name">${esc(c.name)}</div><div class="desc">${esc(c.description)}</div>${notes.join("")}</div>
      <div class="side"><div class="size">${fmtBytes(c.bytes)}</div><div class="sizebar"><div style="transform:scaleX(${c.bytes / max})"></div></div><span class="muted small">${c.files.toLocaleString("es")} archivos</span></div>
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
  if (ids.includes("recycle") && !(await ask("Vaciar papelera", "Se vaciará la papelera de reciclaje. No se puede deshacer.", "Vaciar", true))) return;
  $("#clean-btn").disabled = true;
  $("#clean-total").textContent = "Limpiando…";
  $("#clean-list").insertAdjacentHTML("afterbegin", loading("Limpiando… los archivos en uso se saltan solos."));
  const res = await invoke("clean_junk", { ids });
  const freed = res.reduce((a, r) => a + r.freed, 0);
  const left = res.reduce((a, r) => a + (r.remaining || 0), 0);
  toast(`Liberado: ${fmtBytes(freed)}${left > 1048576 ? ` · ${fmtBytes(left)} estaban en uso (mira el detalle)` : ""}`);
  state.scan = await invoke("scan_junk");
  renderClean(Object.fromEntries(res.map((r) => [r.id, r])));
});
const flushDns = async () => { try { toast(await invoke("flush_dns")); } catch (e) { toast(String(e), true); } };
$("#dns-btn").addEventListener("click", flushDns);
$("#dns-btn2").addEventListener("click", flushDns);

// ───────────────────────── inicio de Windows ─────────────────────────
async function loadStartup() {
  $("#startup-list").innerHTML = loading("Leyendo programas de inicio…");
  const items = await invoke("list_startup");
  $("#startup-list").innerHTML = items.length ? items.map((i) => `
    <div class="tw ${i.enabled ? "on" : ""}">
      <label class="switch"><input type="checkbox" data-st="${esc(i.id)}" ${i.enabled ? "checked" : ""} /><span></span></label>
      <div><div class="name">${esc(i.name)}</div><div class="desc" style="word-break:break-all">${esc(i.command)}</div>
        <div class="meta"><span class="badge">${esc(i.source)}</span><span class="badge">${esc(i.scope)}</span></div></div>
      <div class="muted small">${i.enabled ? "Arranca con Windows" : "Desactivado"}</div>
    </div>`).join("") : '<p class="muted">No hay programas de inicio.</p>';
  stagger($("#startup-list"));
  $$("[data-st]").forEach((inp) => inp.addEventListener("change", async () => {
    try {
      await invoke("set_startup", { id: inp.dataset.st, enabled: inp.checked });
      toast(inp.checked ? "Se iniciará con Windows" : "Ya no se iniciará con Windows");
      loadStartup();
    } catch (e) { inp.checked = !inp.checked; toast(String(e), true); }
  }));
}
$("#startup-refresh").addEventListener("click", loadStartup);

// ───────────────────────── modo partida ─────────────────────────
async function loadGame() {
  updateRam();
  loadProcs();
  loadPersistent();
  loadGpuPrefs();
  loadAutoGame();
}
async function updateRam() {
  const m = await invoke("memory_status");
  setBar($("#ram-bar"), m.load);
  $("#ram-text").textContent = `${m.load}% en uso · ${fmtBytes(m.avail)} libres de ${fmtBytes(m.total)}`;
}
async function loadProcs() {
  $("#proc-list").innerHTML = loading("Buscando ventanas abiertas…");
  const procs = await invoke("list_game_processes");
  // El juego elegido ya no está abierto: no se debe activar el Modo Partida sobre un PID viejo.
  if (state.selectedPid && !procs.some((p) => p.Id === state.selectedPid) && !state.gameActive) {
    state.selectedPid = null;
    $("#gm-state").textContent = "";
  }
  $("#proc-list").innerHTML = procs.map((p) => `
    <div class="proc ${state.selectedPid === p.Id ? "selected" : ""}" data-pid="${p.Id}">
      <div class="pic">${esc((p.ProcessName || "?")[0])}</div>
      <div style="min-width:0"><div class="pn">${esc(p.ProcessName)}</div><div class="pt">${esc(p.MainWindowTitle)}</div></div>
      <span class="badge">${p.MemMB} MB · ${esc(p.Priority || "?")}</span>
      <div class="row gap">
        <button class="btn sm" data-persist="${esc(p.ProcessName)}.exe" title="Prioridad alta cada vez que se abra">${icon("star")} Siempre alta</button>
        ${p.Path ? `<button class="btn sm" data-gpu="${esc(p.Path)}" title="Usar siempre la tarjeta gráfica potente">GPU dedicada</button>` : ""}
        <button class="btn sm danger" data-kill="${p.Id}">Cerrar</button>
      </div>
    </div>`).join("") || '<p class="muted">No hay ventanas abiertas.</p>';
  $$(".proc").forEach((el) => el.addEventListener("click", (e) => {
    if (e.target.closest("button")) return;
    state.selectedPid = +el.dataset.pid;
    $$(".proc").forEach((x) => x.classList.toggle("selected", x === el));
    $("#gm-state").textContent = `Juego seleccionado: ${$(".pn", el).textContent}`;
  }));
  $$("[data-kill]").forEach((b) => b.addEventListener("click", async () => {
    if (!(await ask("Cerrar programa", "Se cerrará este programa. Perderás lo que no hayas guardado.", "Cerrar", true))) return;
    try { await invoke("kill_process", { pid: +b.dataset.kill }); if (state.selectedPid === +b.dataset.kill) state.selectedPid = null; toast("Programa cerrado"); loadProcs(); } catch (e) { toast(String(e), true); }
  }));
  $$("[data-persist]").forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_persistent_priority", { exe: b.dataset.persist, enabled: true }); toast(`${b.dataset.persist} se abrirá siempre con prioridad alta`); loadPersistent(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
  $$("[data-gpu]").forEach((b) => b.addEventListener("click", async () => {
    try { await invoke("set_gpu_preference", { path: b.dataset.gpu, high: true }); toast("Usará la GPU dedicada la próxima vez que lo abras"); loadGpuPrefs(); loadAutoGame(); }
    catch (e) { toast(String(e), true); }
  }));
}
async function loadPersistent() {
  const list = await invoke("list_persistent_priorities");
  $("#persist-list").innerHTML = list.map((x) => `<span class="chip">${icon("star")} ${esc(x)} <button data-unpersist="${esc(x)}" title="Quitar">×</button></span>`).join("") || '<span class="muted small">Ninguno todavía.</span>';
  $$("[data-unpersist]").forEach((b) => b.addEventListener("click", async () => {
    await invoke("set_persistent_priority", { exe: b.dataset.unpersist, enabled: false });
    loadPersistent();
    loadAutoGame();
  }));
}
async function loadGpuPrefs() {
  const list = await invoke("list_gpu_preferences");
  $("#gpu-list").innerHTML = list.map((x) => `<span class="chip" title="${esc(x)}">${icon("pad")} ${esc(x.split("\\").pop())} <button data-ungpu="${esc(x)}" title="Quitar">×</button></span>`).join("") || '<span class="muted small">Ninguno todavía.</span>';
  $$("[data-ungpu]").forEach((b) => b.addEventListener("click", async () => {
    await invoke("set_gpu_preference", { path: b.dataset.ungpu, high: false });
    loadGpuPrefs();
    loadAutoGame();
  }));
}
/** Modo Partida automático: interruptor y qué juegos lo activan (cada uno se puede excluir). */
async function loadAutoGame() {
  const st = await invoke("auto_game_status").catch(() => null);
  if (!st) return;
  $("#auto-game").checked = st.enabled;
  const box = $("#auto-games");
  box.innerHTML = st.games.length
    ? st.games.map((g) => `<label class="chip" title="${g.on ? "Lo activa" : "No lo activa"}"><input type="checkbox" data-auto-exe="${esc(g.exe)}" ${g.on ? "checked" : ""} /> ${esc(g.exe)}</label>`).join("")
    : '<span class="muted small">Aún no tienes juegos en la lista. Abre tu juego y pulsa <b>⭐ Siempre alta</b> o <b>GPU dedicada</b> en "Programas abiertos".</span>';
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
    if (on && r && !r.autostart) toast("Activado, pero no se pudo hacer que Optimaizer se abra al encender el PC: " + (r.error || ""), true);
    else if (on) showResult("Modo Partida automático activado", {
      level: "ok",
      summary: "Desde ahora Optimaizer se encarga solo. Esto es lo que va a pasar:",
      rows: [
        ["Al abrir uno de tus juegos", "Se activa el Modo Partida y te avisa junto al reloj."],
        ["Al cerrar el juego", "Todo vuelve a como estaba, también el plan de energía."],
        ["Al encender el PC", "Optimaizer se abre junto al reloj unos segundos después de entrar en Windows, sin pedirte permiso."],
        ["Si cierras la ventana", "Sigue junto al reloj vigilando tus juegos. Para cerrarlo del todo: clic derecho en su icono → «Salir»."],
      ],
      note: "Para dejar de usarlo, apaga este interruptor: también deja de abrirse al encender el PC.",
    });
    else toast("Modo Partida automático apagado. Optimaizer ya no se abre al encender el PC.");
  } catch (err) { toast(String(err), true); e.target.checked = !on; }
  loadAutoGame();
});
window.__TAURI__?.event?.listen("window-hidden", () => { state.hidden = true; });
window.__TAURI__?.event?.listen("window-shown", () => {
  state.hidden = false;
  if (state.deferred) { const f = state.deferred; state.deferred = null; f(); }
  else if (state.updPending) { state.updPending = false; setTimeout(() => checkForUpdate(false), 3000); }
});
window.__TAURI__?.event?.listen("game-mode-auto", (e) => {
  state.selectedPid = null;
  setGameUI(true, e.payload?.steps || [], `Activado solo al abrir ${e.payload?.exe || "tu juego"}. Se desactiva al cerrarlo.`);
  updateRam();
});
$("#proc-refresh").addEventListener("click", loadProcs);
$("#purge-btn").addEventListener("click", async () => {
  try { const b = await invoke("purge_memory"); toast(`Liberados ${fmtBytes(b)} de RAM en espera`); } catch (e) { toast(String(e), true); }
  updateRam();
});
$("#gm-toggle").addEventListener("click", async () => {
  const btn = $("#gm-toggle");
  btn.disabled = true;
  $("#gm-state").innerHTML = `<span class="loader"></span>${state.gameActive ? "Restaurando…" : "Activando…"}`;
  try {
    const r = state.gameActive ? await invoke("game_mode_stop") : await invoke("game_mode_start", { pid: state.selectedPid });
    setGameUI(!state.gameActive, r.steps);
  } catch (e) { toast(String(e), true); }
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
  btn.firstChild.textContent = active ? "ACTIVO" : "BOOST";
  $("#gm-sub").textContent = active ? "PULSA PARA RESTAURAR" : "PULSA PARA ACTIVAR";
  $("#gm-state").textContent = msg || (active
    ? (state.selectedPid
      ? "Modo Partida activo. Puedes cerrar esta ventana: sigue funcionando desde el icono junto al reloj y se desactiva solo al cerrar el juego."
      : "Activo (sin juego elegido: solo ajustes generales). Puedes cerrar esta ventana: sigue desde el icono junto al reloj.")
    : "Todo restaurado.");
  $("#gm-steps").innerHTML = steps.map((s) => `<li>${esc(s)}</li>`).join("");
  $("#gm-hide").hidden = !active || !window.__TAURI__;
  $("#pill-game").className = "pill " + (active ? "on" : "");
  $("#pill-game").textContent = active ? "Partida activa" : "Partida";
}
$("#gm-hide").addEventListener("click", () => invoke("hide_to_tray").catch((e) => toast(String(e), true)));
window.__TAURI__?.event?.listen("game-mode-ended", (e) => {
  const why = e.payload?.reason === "game_closed" ? "Se cerró el juego: Modo Partida desactivado y todo restaurado." : "Modo Partida desactivado desde la bandeja. Todo restaurado.";
  state.selectedPid = null;
  setGameUI(false, e.payload?.steps || [], why);
  if (e.payload?.auto && e.payload?.reason === "game_closed") return; // vino solo: sin saltar de sección ni avisos en la ventana
  go("juego");
  toast(why);
  updateRam();
});

// ───────────────────────── apps preinstaladas ─────────────────────────
async function loadBloat() {
  $("#bloat-list").innerHTML = loading("Buscando apps instaladas…");
  const apps = await invoke("list_bloat");
  $("#bloat-list").innerHTML = apps.length ? apps.map((a) => `
    <label class="tw">
      <input type="checkbox" class="bl-item" value="${esc(a.pattern)}" ${a.recommended ? "checked" : ""} style="margin-top:3px" />
      <div><div class="name">${esc(a.name)}</div><div class="desc">${esc(a.what)}</div></div>
      <span class="badge ${a.recommended ? "safe" : ""}">${a.recommended ? "Se puede quitar" : "Quítala si no la usas"}</span>
    </label>`).join("") : '<div class="card result ok" style="font-size:14px">' + icon("check") + 'No queda ninguna app preinstalada de nuestra lista. ¡Limpio!</div>';
  stagger($("#bloat-list"));
  const upd = () => { $("#bloat-remove").disabled = !$$(".bl-item:checked").length; };
  $$(".bl-item").forEach((i) => i.addEventListener("change", upd));
  upd();
}
$("#bloat-remove").addEventListener("click", async () => {
  const pats = $$(".bl-item:checked").map((i) => i.value);
  if (!(await ask("Quitar apps", `Se desinstalarán ${pats.length} apps para tu usuario. Puedes reinstalarlas desde Microsoft Store cuando quieras.`, "Quitar"))) return;
  $("#bloat-remove").disabled = true;
  const res = await invoke("remove_bloat", { patterns: pats });
  const fails = res.filter((r) => !r.ok).length;
  toast(fails ? `${res.length - fails} quitadas, ${fails} con error` : `${res.length} apps quitadas`, !!fails);
  loadBloat();
});

// ───────────────────────── herramientas ─────────────────────────
async function loadTools() {
  if ($("#tools-list").dataset.ready) return;
  const tools = await invoke("list_tools");
  const card = (t) => `
    <div class="card tool">
      <div class="head"><div class="emo">${icon(TOOL_ICON[t.id] || "wrench")}</div><h3 style="margin:0">${esc(t.name)}</h3></div>
      <div class="what">${esc(t.what)}</div>
      <div class="when"><b>Cuándo usarla:</b> ${esc(t.when)}</div>
      <div class="foot"><span class="muted small">${icon("clock")} ${esc(t.duration)}${t.reboot ? " · requiere reinicio" : ""}${t.admin ? " · admin" : ""}</span><button class="btn sm" data-tool="${t.id}">Ejecutar</button></div>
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
    if (!["restore_ui", "latency", "disk_health", "battery_report"].includes(t.id) && !(await ask(t.name, `${t.what}\n\nTiempo aproximado: ${t.duration}. Puedes seguir usando el PC mientras tanto.`, "Ejecutar"))) return;
    b.disabled = true;
    const res = $("#res-" + t.id);
    res.style.color = "";
    const t0 = Date.now();
    const tick = () => {
      const sec = Math.floor((Date.now() - t0) / 1000);
      res.innerHTML = `<span class="loader"></span>En curso · ${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")} <span class="muted">(${esc(t.duration)}; puedes seguir usando el PC)</span><div class="progress"><div></div></div>`;
    };
    tick();
    const timer = setInterval(tick, 1000);
    try {
      const r = await invoke("run_tool", { id: t.id });
      if (t.id === "latency") { state.latency = r; }
      res.textContent = "";
      showResult(t.name, r);
    } catch (e) {
      res.textContent = "";
      showResult(t.name, { level: "bad", summary: String(e), rows: [], note: "" });
    }
    clearInterval(timer);
    b.disabled = false;
  }));
}

// ───────────────────────── drivers ─────────────────────────
const DRV_CLASS = { DISPLAY: "Gráfica", NET: "Red", MEDIA: "Audio", AUDIOENDPOINT: "Audio", SYSTEM: "Sistema / chipset", HDC: "Almacenamiento", SCSIADAPTER: "Almacenamiento", BLUETOOTH: "Bluetooth", USB: "USB", HIDCLASS: "Periféricos", MOUSE: "Ratón", KEYBOARD: "Teclado" };
const ageDays = (d) => d ? (Date.now() - Date.parse(d)) / 864e5 : NaN;
function ageTag(d) {
  // Los drivers integrados en Windows llevan la fecha simbólica 21/06/2006: se actualizan con el propio Windows.
  if (d === "2006-06-21") return `<span class="age new" title="Driver de Microsoft incluido en Windows; se actualiza con Windows Update">Integrado</span>`;
  const days = ageDays(d);
  if (isNaN(days)) return `<span class="age">Sin fecha</span>`;
  const y = days / 365;
  const txt = y >= 1 ? (y < 1.05 ? "1 año" : `${y.toFixed(1).replace(".0", "")} años`) : (Math.max(1, Math.round(days / 30)) === 1 ? "1 mes" : `${Math.round(days / 30)} meses`);
  return `<span class="age ${y >= 3 ? "old" : days < 180 ? "new" : ""}">${txt}</span>`;
}
async function loadDrivers() {
  const gpus = driverAges();
  const allGpu = state.sys?.gpu_drivers || [];
  $("#drv-gpu").innerHTML = allGpu.length ? allGpu.map((g) => {
    const v = gpus.find((x) => x.version === g.version);
    return `<div class="card drv-card"><div class="head hw"><div class="ic">${icon("gpu")}</div><div><h3 style="margin:0">${esc(g.name)}</h3><div class="ver">Versión ${esc(g.version || "?")} · ${esc(g.date || "sin fecha")}</div></div></div>
      <div class="foot">${ageTag(g.date)}${v ? `<button class="btn sm" data-url="${v.url}">${icon("download")} Web de ${esc(v.short)}</button>` : `<span class="muted small">Se actualiza con Windows Update</span>`}</div></div>`;
  }).join("") : `<div class="card empty">No se detectó ninguna gráfica.</div>`;
  stagger($("#drv-gpu"));
  if (state.drivers) return renderDriverList();
  try { state.drivers = await invoke("list_drivers"); } catch { state.drivers = []; }
  renderDriverList();
}
function renderDriverList() {
  const q = ($("#drv-search").value || "").toLowerCase();
  const list = (state.drivers || []).filter((d) => !q || `${d.name} ${d.provider} ${DRV_CLASS[d.cls] || ""}`.toLowerCase().includes(q))
    .sort((a, b) => {
      const k = (d) => d.date === "2006-06-21" ? "9" : d.date || "8";
      return k(a) < k(b) ? -1 : 1;
    });
  $("#drv-count").textContent = `${list.length} drivers · los más antiguos primero`;
  $("#drv-list").innerHTML = list.length ? `<div class="table">
    <div class="tr th noc"><span>Dispositivo</span><span>Tipo</span><span>Fabricante</span><span>Versión</span><span>Antigüedad</span></div>
    ${list.map((d) => `<div class="tr noc"><span class="nm" title="${esc(d.name)}">${esc(d.name)}</span><span class="mut">${esc(DRV_CLASS[d.cls] || d.cls)}</span><span class="mut" title="${esc(d.provider)}">${esc(d.provider)}</span><span class="mut">${esc(d.version)}</span>${ageTag(d.date)}</div>`).join("")}
  </div>` : `<div class="card empty">No hay drivers que coincidan.</div>`;
}
$("#drv-search").addEventListener("input", renderDriverList);

$("#drv-scan").addEventListener("click", async () => {
  const b = $("#drv-scan");
  b.disabled = true;
  $("#drv-updates").innerHTML = `<div class="card loading-card"><span class="loader"></span>Consultando Windows Update… puede tardar uno o dos minutos.<div class="progress" style="flex:1"><div></div></div></div>`;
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
    $("#drv-updates").innerHTML = `<div class="card empty">${icon("ok")}<b>Todo al día.</b> Windows Update no tiene drivers más nuevos para tu equipo.</div>`;
    return;
  }
  const mb = (b) => b > 0 ? `${(b / 1048576).toFixed(b > 1048576 * 10 ? 0 : 1)} MB` : "–";
  $("#drv-updates").innerHTML = `<div class="row between" style="margin-bottom:10px"><span class="muted small">${u.length} actualizaciones encontradas. Marca las que quieras instalar.</span><button class="btn primary" id="drv-install">${icon("download")} Instalar seleccionados</button></div>
    <div class="table"><div class="tr th"><span></span><span>Driver</span><span>Tipo</span><span>Fabricante</span><span>Fecha</span><span>Tamaño</span></div>
    ${u.map((d) => `<label class="tr" style="cursor:pointer"><input type="checkbox" class="drv-up" value="${esc(d.id)}" checked /><span class="nm" title="${esc(d.title)}">${esc(d.model || d.title)}</span><span class="mut">${esc(d.cls || "–")}</span><span class="mut">${esc(d.maker || "–")}</span><span class="mut">${esc(d.date || "–")}</span><span class="mut">${mb(d.size)}</span></label>`).join("")}</div>`;
  stagger($("#drv-updates .table"));
  $("#drv-install").addEventListener("click", installDrivers);
}
async function installDrivers() {
  const ids = $$(".drv-up:checked").map((i) => i.value);
  if (!ids.length) return toast("Marca al menos un driver", true);
  if (!state.sys?.is_admin) return showResult("Actualizar drivers", { level: "warn", summary: "Para instalar drivers abre Optimaizer como administrador (clic derecho → Ejecutar como administrador).", rows: [], note: "" });
  if (!(await ask("Instalar drivers", `Se descargarán e instalarán ${ids.length} drivers desde Windows Update.\n\nRecomendado: crea antes un punto de restauración (pestaña Respaldo). Puede que la pantalla parpadee y que haga falta reiniciar.`, "Instalar"))) return;
  const b = $("#drv-install");
  b.disabled = true;
  b.innerHTML = '<span class="loader"></span>Instalando…';
  try {
    const r = await invoke("install_driver_updates", { ids });
    const names = Object.fromEntries((state.drvUpdates || []).map((d) => [d.id, d.model || d.title]));
    r.items = Array.isArray(r?.items) ? r.items : [];
    if (!r.items.length) {
      showResult("Actualizar drivers", { level: "ok", summary: "Esos drivers ya no están pendientes: Windows Update los instaló o los retiró desde la última búsqueda.", rows: [], note: "" });
      state.drivers = null; $("#drv-scan").click(); loadDrivers();
      return;
    }
    const ok = r.items.filter((i) => i.code === 2 || i.code === 3).length;
    showResult("Actualizar drivers", {
      level: ok === r.items.length ? "ok" : ok ? "warn" : "bad",
      summary: `${ok} de ${r.items.length} drivers instalados.${r.reboot ? " Reinicia el equipo para terminar." : ""}`,
      rows: r.items.map((i) => [names[i.id] || i.title, { 2: "Instalado", 3: "Instalado con avisos", 4: "Falló", 5: "Cancelado" }[i.code] || "Sin cambios"]),
      note: r.reboot
        ? "Windows necesita reiniciar para usar los drivers nuevos: hasta entonces sigues con los anteriores. Si algo va mal después y creaste un punto de restauración, puedes volver a él desde Respaldo."
        : ok ? "Ya están funcionando: no hace falta reiniciar." : "",
    });
    state.drivers = null;
    $("#drv-scan").click();
    loadDrivers();
  } catch (e) {
    showResult("Actualizar drivers", { level: "bad", summary: String(e), rows: [], note: "" });
    b.disabled = false;
    b.innerHTML = icon("download") + " Instalar seleccionados";
  }
}

// ───────────────────────── BIOS y RAM ─────────────────────────
const BIOS_GUIDE = {
  asus: { name: "ASUS", key: "Supr (o F2). Pulsa F7 para el modo avanzado", xmp: "Ai Tweaker → Ai Overclock Tuner → XMP I / EXPO I", tpmAmd: "Advanced → AMD fTPM configuration → Firmware TPM", tpmIntel: "Advanced → PCH-FW Configuration → PTT → Enable", sb: "Boot → Secure Boot → OS Type: Windows UEFI mode" },
  msi: { name: "MSI", key: "Supr. Pulsa F7 para el modo avanzado", xmp: "OC → Extreme Memory Profile (XMP) / A-XMP / EXPO → Profile 1", tpmAmd: "Settings → Security → Trusted Computing → AMD fTPM switch", tpmIntel: "Settings → Security → Trusted Computing → Intel Platform Trust Technology (PTT)", sb: "Settings → Security → Secure Boot → Enabled" },
  gigabyte: { name: "Gigabyte / AORUS", key: "Supr. Pulsa F2 para el modo avanzado", xmp: "Tweaker → Extreme Memory Profile (X.M.P.) → EXPO1 / Profile1", tpmAmd: "Settings → Miscellaneous → AMD CPU fTPM → Enabled", tpmIntel: "Settings → Miscellaneous → Intel Platform Trust Technology (PTT) → Enabled", sb: "Boot → Secure Boot → Enabled" },
  asrock: { name: "ASRock", key: "F2 o Supr. Pulsa F6 para el modo avanzado", xmp: "OC Tweaker → DRAM Profile Setting → XMP / EXPO", tpmAmd: "Security → AMD fTPM switch → AMD CPU fTPM", tpmIntel: "Security → Intel Platform Trust Technology → Enabled", sb: "Security → Secure Boot → Enabled" },
  generic: { name: "tu placa", key: "Supr, F2, F10 o Esc (depende de la marca)", xmp: "Busca un menú de overclock o memoria (\"OC\", \"Tweaker\", \"Ai Tweaker\") y la opción XMP, EXPO o DOCP", tpmAmd: "Busca \"AMD fTPM\" en Security o Advanced", tpmIntel: "Busca \"Intel PTT\" en Security o Advanced", sb: "Busca \"Secure Boot\" en Boot o Security" },
};
const boardKey = (m = "") => /asus/i.test(m) ? "asus" : /micro-star|msi/i.test(m) ? "msi" : /gigabyte/i.test(m) ? "gigabyte" : /asrock/i.test(m) ? "asrock" : "generic";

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
  const xmpOn = rated && conf > 0 ? conf >= rated - 100 : overStd ? true : null;
  const profile = amd && ram[0]?.ddr === "DDR5" ? "EXPO" : "XMP";
  const gain = rated && conf > 0 && !xmpOn ? Math.round((rated / conf - 1) * 100) : 0;
  const card = (ok, title, value, desc, icn) => `
    <div class="card bios-card ${ok === true ? "good" : ok === false ? "warn" : ""}">
      <div class="row between"><div class="row gap">${icon(icn)}<h3 style="margin:0">${title}</h3></div><span class="tag">${ok === true ? "Activado" : ok === false ? "Desactivado" : "Sin datos"}</span></div>
      <div class="big">${value}</div><div class="muted small">${desc}</div></div>`;
  $("#bios-status").innerHTML = [
    card(xmpOn, `Perfil ${profile} de la RAM`, rated ? `${conf} <small>de ${rated} MT/s</small>` : `${conf} <small>MT/s</small>`,
      xmpOn === false ? `Tu RAM está a velocidad básica: actívalo para ganar un ${gain}% de ancho de banda (más FPS mínimos en juegos que dependen de CPU).`
        : xmpOn ? (rated ? "Tu memoria ya funciona a la velocidad para la que se fabricó." : "Funciona por encima de la velocidad estándar: el perfil está activo.")
        : ram.length ? `No pudimos leer para qué velocidad se fabricó tu RAM. Mira la etiqueta del módulo: si dice más de ${conf} MT/s, activa ${profile} en la BIOS.` : "Windows no informa de los módulos de RAM en este PC.", "ram"),
    card(b.tpm === 2 ? true : b.tpm ? false : false, "TPM 2.0", b.tpm === 2 ? "TPM 2.0" : b.tpm === 1 ? "TPM 1.2" : "No detectado",
      "Lo exigen Windows 11 y antitrampas como Riot Vanguard (Valorant), FACEIT y Call of Duty.", "lock"),
    card(b.secure_boot, "Secure Boot", b.secure_boot ? "Activo" : b.firmware === "UEFI" ? "Inactivo" : "Modo BIOS antiguo",
      "Lo exigen Battlefield 6, Call of Duty Black Ops 7 y Valorant en Windows 11.", "shield"),
  ].join("");
  stagger($("#bios-status"));

  const ryzenNew = /ryzen\s+\d\s+(7|8|9)\d{3}(?![a-z]*\s*(hs|hx|u|h)\b)/i.test(b.cpu || "") && ram[0]?.ddr === "DDR5";
  $("#bios-amd").innerHTML = xmpOn === false && ryzenNew ? `
    <div class="card glow amd-path"><div>${icon("bolt")}</div><div><h3>Actívalo sin entrar en la BIOS: AMD Ryzen Master</h3>
      <p class="muted small" style="margin:0">Tu procesador (${esc(b.cpu)}) es compatible con <b>AMD Ryzen Master 2.14.1 o superior</b>, el programa oficial de AMD que permite activar EXPO desde Windows. Instálalo, ábrelo y activa el perfil EXPO en la sección de memoria. Si algo falla, desactívalo desde el mismo programa.</p></div>
      <button class="btn primary" data-url="https://www.amd.com/en/products/software/ryzen-master.html">${icon("download")} Descargar Ryzen Master</button></div>` : "";

  $("#bios-hw").innerHTML = `<div class="table">
    <div class="tr th bios-row"><span>Componente</span><span>Modelo</span><span>Detalle</span></div>
    <div class="tr bios-row"><span class="mut">Placa base</span><span class="nm">${esc(b.board_maker || "?")} ${esc(b.board || "")}</span><span class="mut">BIOS ${esc(b.bios || "?")} · ${esc(b.bios_date || "")} · ${esc(b.firmware)}</span></div>
    <div class="tr bios-row"><span class="mut">Procesador</span><span class="nm">${esc(b.cpu || "?")}</span><span class="mut">TPM ${amd ? "AMD fTPM" : "Intel PTT"}</span></div>
    ${ram.map((m) => `<div class="tr bios-row"><span class="mut">RAM ${esc(m.slot)}</span><span class="nm">${esc(m.maker)} ${esc(m.part)}</span><span class="mut">${m.gb} GB ${esc(m.ddr)} ${m.configured ? ` · funciona a ${m.configured} MT/s` : ""}${m.rated ? ` · fabricada para ${m.rated} MT/s` : ""}</span></div>`).join("")}
  </div>`;

  const g = BIOS_GUIDE[boardKey(b.board_maker)];
  const steps = [
    ["Entrar", `Pulsa <b>Reiniciar en la BIOS</b> (arriba). Si prefieres hacerlo a mano: ${esc(g.key)} justo al encender.`],
    [`${profile}`, esc(g.xmp)],
    ["TPM", esc(amd ? g.tpmAmd : g.tpmIntel)],
    ["Secure Boot", esc(g.sb)],
    ["Guardar", "Pulsa <b>F10</b> y confirma. El primer arranque tras activar la memoria puede tardar 1–2 minutos: es normal, la placa está ajustando la RAM."],
  ];
  $("#bios-guide").innerHTML = `<div class="card"><div class="muted small" style="margin-bottom:10px">Guía para <b>${esc(g.name)}</b>${b.board ? ` (${esc(b.board)})` : ""}. Los nombres pueden variar un poco según la versión de la BIOS.</div>
    <div class="steps-list">${steps.map(([k, v], i) => `<div><span class="n">${i + 1}</span><b>${k}</b><span>${v}</span></div>`).join("")}</div>
    <div class="note-warn">${icon("warn")} Si tras activar ${profile} el PC no arranca, no pasa nada: la mayoría de placas vuelven solas a los valores seguros tras varios intentos. Si no, usa el botón o puente <b>Clear CMOS</b> de la placa.</div></div>`;
}
$("#bios-reboot").addEventListener("click", async () => {
  if (!(await ask("Reiniciar en la BIOS", "El equipo se reiniciará en 5 segundos y entrará directamente en la configuración de la placa base (BIOS/UEFI).\n\nGuarda y cierra lo que tengas abierto antes de continuar.", "Reiniciar", true))) return;
  try { toast(await invoke("reboot_to_firmware")); } catch (e) { showResult("Reiniciar en la BIOS", { level: "warn", summary: String(e), rows: [], note: "" }); }
});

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
  const checks = [
    { ok: s.refresh_hz ? s.refresh_max <= s.refresh_hz + 1 : null, t: "Monitor a su frecuencia máxima", d: s.refresh_hz ? `${s.refresh_hz} Hz de ${s.refresh_max} Hz posibles.` : "No se pudo leer la pantalla.", act: `<button class="btn sm" data-run="display_settings">Ajustar</button>` },
    { ok: s.ram_rated ? s.ram_configured >= s.ram_rated - 100 : s.ram_configured ? !(JEDEC.includes(s.ram_configured) || s.ram_configured < s.ram_speed - 100) : null, t: "RAM con XMP / EXPO", d: s.ram_rated ? `Funciona a ${s.ram_configured} de ${s.ram_rated} MT/s posibles.` : `Funciona a ${s.ram_configured || "?"} MHz. Se activa en la BIOS (perfil XMP, EXPO o DOCP).`, act: `<button class="btn sm" data-go="bios">Ver cómo</button>` },
    { ok: drivers.length ? drivers.every((g) => g.days <= 180) : null, t: "Driver de gráfica al día", d: drivers.length ? drivers.map((g) => `${g.short}: ${g.date}`).join(" · ") : "Sin gráfica dedicada detectada.", act: drivers[0] ? `<button class="btn sm" data-url="${drivers[0].url}">Descargar</button>` : "" },
    { ok: s.game_mode === 1 || st("game_mode_on"), t: "Modo Juego de Windows activado", d: "Prioriza el juego frente a tareas de fondo.", act: `<button class="btn sm" data-go="ajustes">Ajustes</button>` },
    { ok: s.game_dvr === 0 || st("game_dvr_off"), t: "Sin grabación en segundo plano", d: "La Game Bar no debe estar grabando mientras compites.", act: `<button class="btn sm" data-go="perfiles">Optimizar</button>` },
    { ok: s.hags === 2 || st("hags_on"), t: "Programación de GPU por hardware (HAGS)", d: "Menos latencia y necesaria para Frame Generation.", act: `<button class="btn sm" data-go="ajustes">Ajustes</button>` },
    { ok: s.is_laptop ? !!s.on_ac : /rendimiento|performance|optimaizer/.test(plan) && !/equilibrado|balanced/.test(plan), t: s.is_laptop ? "Portátil enchufado" : "Plan de energía de alto rendimiento", d: s.is_laptop ? "Con batería el portátil reduce mucho la potencia." : `Plan actual: ${s.power_name || "?"}.`, act: s.is_laptop ? "" : `<button class="btn sm" data-go="perfiles">Optimizar</button>` },
    { ok: lat ? lat.level === "ok" : null, t: "Conexión estable", d: lat ? lat.rows.map(([k, v]) => `${k.split(" ")[0]}: ${v}`).join(" · ") : "Mide tu ping, variación y paquetes perdidos.", act: `<button class="btn sm" data-run="latency">Medir</button>` },
  ];
  const done = checks.filter((c) => c.ok === true).length;
  $("#ready-list").innerHTML = checks.map((c) => `
    <div class="diag ${c.ok === true ? "good" : c.ok === false ? "warn" : ""}">
      <span class="tag">${c.ok === true ? "Listo" : c.ok === false ? "Pendiente" : "Sin datos"}</span>
      <div><div class="t">${c.t}</div><div class="d">${esc(c.d)}</div></div>
      <div>${c.ok === true ? "" : c.act || ""}</div>
    </div>`).join("");
  stagger($("#ready-list"));
  $("#ready-num").textContent = `${done}/${checks.length}`;
  $("#ready-arc").style.strokeDashoffset = 263.9 * (1 - done / checks.length);
  $("#ready-title").textContent = done === checks.length ? "Listo para competir" : done >= checks.length - 2 ? "Casi listo para competir" : `Te faltan ${checks.length - done} puntos para competir al máximo`;
}

// ───────────────────────── respaldo ─────────────────────────
async function loadApplied() {
  const ids = await invoke("applied_tweaks");
  const items = ids.map((id) => state.catalog.tweaks.find((t) => t.id === id)).filter(Boolean);
  $("#applied-list").innerHTML = items.length ? items.map((t) => `
    <div class="tw on"><span style="color:var(--acc)">${icon("check")}</span><div><div class="name">${esc(t.name)}</div><div class="desc">${esc(t.description)}</div></div>
    <button class="btn sm" data-revert="${t.id}">Revertir</button></div>`).join("")
    : '<div class="card muted">Todavía no has aplicado ningún ajuste con Optimaizer.</div>';
  $$("[data-revert]").forEach((b) => b.addEventListener("click", async () => {
    if (b.disabled) return;
    b.disabled = true;
    const r = await invoke("revert_tweak", { id: b.dataset.revert }).catch((e) => ({ ok: false, message: String(e) }));
    if (r.ok && r.restart_explorer) await invoke("restart_explorer");
    toast(r.message, !r.ok);
    await refreshStatus();
    loadApplied();
    renderScore();
  }));
}
$("#revert-all").addEventListener("click", async () => {
  const btn = $("#revert-all");
  if (btn.disabled) return;
  const ids = await invoke("applied_tweaks");
  if (!ids.length) return toast("No hay nada que revertir");
  if (!(await ask("Revertir todo", `Se restaurarán ${ids.length} ajustes a su valor original.`, "Revertir todo", true))) return;
  btn.disabled = true;
  let fails = 0, explorer = false;
  try {
    for (const id of ids) { const r = await invoke("revert_tweak", { id }).catch(() => ({ ok: false })); if (!r.ok) fails++; explorer ||= r.ok && r.restart_explorer; }
  } finally { btn.disabled = false; }
  if (explorer) await invoke("restart_explorer");
  toast(fails ? `${fails} ajustes no se pudieron revertir` : "Todo restaurado. Reinicia para completar.", !!fails);
  await refreshStatus();
  loadApplied();
  renderScore();
});
$("#rp-btn").addEventListener("click", async () => {
  $("#rp-btn").disabled = true;
  try { toast(await invoke("create_restore_point")); } catch (e) { toast(String(e), true); }
  $("#rp-btn").disabled = false;
});

// ───────────────────────── actualizaciones automáticas ─────────────────────────
const RELEASES = "https://github.com/syaxag/optimaizer/releases/latest";
/** Busca una versión nueva en GitHub. Al abrir la app se instala sola (con 8 s para posponerla). */
async function checkForUpdate(manual = false) {
  if (!TAURI || state.updating || document.querySelector(".update-box")) return;
  // Con la ventana oculta (junto al reloj) no se actualiza sola: espera a que la abras.
  if (!manual && state.hidden) { state.updPending = true; return; }
  let u;
  try { u = await invoke("check_update"); } catch (e) { if (manual) toast("No se pudo comprobar: " + e, true); return; }
  state.latest = u ? u.version : null;
  renderFoot();
  if (!u) { if (manual) toast("Ya tienes la última versión de Optimaizer."); return; }
  if (state.gameActive && !manual) return; // nunca interrumpir una partida
  // Nunca cerrar la app en mitad de una medición, un perfil, un driver o una herramienta: se reintenta en 2 minutos.
  if (!manual && (state.busy || state.benchRunning || document.querySelector(".modal-bg") || document.querySelector(".loader"))) {
    if (!state.updRetry) state.updRetry = setTimeout(() => { state.updRetry = null; checkForUpdate(false); }, 120000);
    return;
  }
  showUpdate(u, manual);
}

function showUpdate(u, manual) {
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  const notes = (u.notes || "").trim();
  bg.innerHTML = `<div class="card result-box ok update-box" role="dialog" aria-modal="true">
    <div class="rh"><div class="ri">${icon("download")}</div>
      <div><div class="rk">Nueva versión disponible</div><h3>Optimaizer ${esc(u.version)}</h3></div></div>
    <div class="rb">
      <div class="summary">${u.portable
        ? "Estás usando la versión portable. Descarga la nueva desde GitHub, o instala Optimaizer para que se actualice solo."
        : `Tienes la ${esc(u.current)}. Se actualiza solo: la app se cerrará un momento y se abrirá de nuevo ya actualizada. Tus ajustes y respaldos se conservan.`}</div>
      ${notes ? `<div class="upd-notes">${esc(notes)}</div>` : ""}
      <div class="upd-prog hidden"><div class="meter"><div></div></div><span class="muted upd-txt">Descargando…</span></div>
      <div class="acts" style="gap:10px">${u.portable
        ? `<button class="btn ghost" data-a="later">Ahora no</button><button class="btn primary" data-a="web">${icon("download")} Descargar</button>`
        : `<button class="btn ghost" data-a="later">Ahora no</button><button class="btn primary" data-a="go">${icon("refresh")} <span class="upd-go">Actualizar ahora</span></button>`}</div>
    </div></div>`;
  document.body.appendChild(bg);
  let timer = null;
  const close = () => { clearInterval(timer); bg.remove(); };
  const start = async () => {
    clearInterval(timer);
    state.updating = true;
    bg.querySelector(".acts").classList.add("hidden");
    bg.querySelector(".upd-prog").classList.remove("hidden");
    const bar = bg.querySelector(".meter div"), txt = bg.querySelector(".upd-txt");
    const ch = new TAURI.core.Channel();
    ch.onmessage = (m) => {
      if (m.finished) { setBar(bar, 100); txt.textContent = "Instalando… la app se abrirá de nuevo en unos segundos."; return; }
      const pct = m.total ? Math.min(100, Math.round((m.done / m.total) * 100)) : 50;
      setBar(bar, pct);
      txt.textContent = `Descargando… ${fmtBytes(m.done)}${m.total ? " de " + fmtBytes(m.total) : ""}`;
    };
    try { await invoke("install_update", { onEvent: ch }); }
    catch (e) { state.updating = false; close(); showResult("No se pudo actualizar", { level: "bad", summary: String(e), rows: [], note: "Puedes descargar la versión nueva a mano desde GitHub." }); }
  };
  bg.addEventListener("click", (e) => {
    const a = e.target.closest("[data-a]")?.dataset.a;
    if (a === "later") close();
    else if (a === "web") { invoke("open_url", { url: RELEASES }); close(); }
    else if (a === "go") start();
  });
  // Al abrir la app se actualiza sola tras una cuenta atrás corta.
  if (!u.portable && !manual) {
    let n = 8;
    const lbl = bg.querySelector(".upd-go");
    lbl.textContent = `Actualizando en ${n} s`;
    timer = setInterval(() => { n--; if (n <= 0) start(); else lbl.textContent = `Actualizando en ${n} s`; }, 1000);
  }
}

$("#upd-check")?.addEventListener("click", () => checkForUpdate(true));

// ───────────────────────── prueba antes / después ─────────────────────────
// [clave, nombre, unidad, mejor ("low" = menos es mejor), decimales]
const BENCH_ROWS = [
  ["fps_avg", "FPS · prueba de render", "FPS", "high", 0],
  ["fps_low", "FPS · 1% más bajos", "FPS", "high", 0],
  ["boot_s", "Arranque de Windows", "s", "low", 1],
  ["stall_p99", "Cortes del procesador (p99)", "µs", "low", 0],
  ["stalls_s", "Cortes de más de 0,1 ms", "/s", "low", 1],
  ["idle_cpu", "CPU en reposo", "%", "low", 1],
  ["processes", "Procesos abiertos", "", "low", 0],
  ["services", "Servicios en marcha", "", "low", 0],
  ["startup", "Apps al iniciar Windows", "", "low", 0],
  ["ram_used", "RAM ocupada", "GB", "low", 1],
  ["cpu_single", "CPU · un núcleo", "pts", "high", 0],
  ["cpu_multi", "CPU · todos los núcleos", "pts", "high", 0],
  ["mem_bw", "Memoria · velocidad", "GB/s", "high", 1],
  ["mem_lat", "Memoria · latencia", "ns", "low", 1],
];
// Métricas que suelen valer 0: se suaviza para que 0 → 1 no cuente como "infinitamente mejor".
const BENCH_FLOOR = { idle_cpu: 1, stalls_s: 1, stall_p99: 20 };
// Margen de ruido: por debajo, el cambio se muestra como "≈". Los FPS varían algo entre pasadas aunque no cambie nada.
const BENCH_NOISE = { fps_avg: 0.04, fps_low: 0.08 };
const noiseOf = (k) => BENCH_NOISE[k] ?? 0.02;
/** Diferencia real en % (−37% = bajó un 37%). */
const benchDelta = (b, a) => (b == null || a == null || b === 0 ? null : (a - b) / b);
const fmtNum = (v, d) => v == null ? "—" : Number(v).toLocaleString(LOCALE, { minimumFractionDigits: d, maximumFractionDigits: d });

/** Cambio relativo orientado: positivo = mejor. */
function benchGain(k, dir, b, a) {
  const f = BENCH_FLOOR[k] || 0;
  if (b == null || a == null) return null;
  const x = b + f, y = a + f;
  if (x <= 0 || y <= 0) return null;
  return dir === "low" ? x / y - 1 : y / x - 1;
}
/** Índice Optimaizer: media geométrica de las mejoras (antes = 100). Cada medición pesa como mucho ×2,
 *  y los cortes por segundo (muy variables) no cuentan, para no inflar el resultado. */
function benchIndex(b, a) {
  const rs = BENCH_ROWS.filter(([k]) => k !== "stalls_s").map(([k, , , dir]) => { const g = benchGain(k, dir, b[k], a[k]); return g == null || Math.abs(g) > noiseOf(k) ? g : 0; }).filter((g) => g != null).map((g) => Math.min(2, Math.max(0.5, 1 + g)));
  return rs.length ? 100 * Math.exp(rs.reduce((s, r) => s + Math.log(r), 0) / rs.length) : null;
}

// ───────────────────────── Mediciones: pasos guiados ─────────────────────────
/** Cada paso: [hecho, título, explicación, botón opcional]. El primero sin hacer es el que toca ahora. */
function benchGuide() {
  const st = state.bench || {};
  const b = !!st.before, a = !!st.after;
  const optimized = a || !!st.pending_after;
  const rebooted = a || !!st.after_due;
  return [
    [b, "Mide el antes", "Con tu PC como está ahora. Unos 35 segundos: no lo uses mientras."],
    [optimized, "Optimiza", "Aplica un perfil en Optimizar.", `<button class="btn sm" data-go="perfiles">Ir a Optimizar</button>`],
    [rebooted, "Reinicia", "Algunos ajustes solo se completan al reiniciar. Al minuto de entrar, Optimaizer se abre solo."],
    [a, "Mide el después", "Se mide solo al abrirse tras reiniciar. Si no, pulsa «Medir el después». Verás qué mejoró y cuánto."],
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
    [busy || measured, "Elige tu juego", "Pulsa «Medir en mi juego». Si no sale en la lista, escribe su .exe."],
    [busy ? inGame : measured, "Entra en partida", "Abre el juego y empieza a jugar. Optimaizer te avisa cuando lo ve."],
    [!busy && measured, "Pulsa Ctrl+Mayús+F10", "Se miden 60 segundos mientras juegas: un pitido al empezar y dos al acabar."],
    [!busy && compared, "Optimiza y repite", "Tras optimizar y reiniciar, mide otra vez en la misma escena y compara."],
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
  let bench = "Aún no has medido tu PC.";
  if (st.before && st.after) {
    const [B, A] = benchPair(st.before, st.after);
    const idx = benchIndex(B, A);
    const fpsDl = benchDelta(B.fps_avg, A.fps_avg);
    bench = (idx == null ? "Comparación lista."
      : `Índice <b>${fmtNum(idx, 0)}</b> <span class="${idx >= 100 ? "up" : "down"}">(${idx >= 100 ? "+" : ""}${fmtNum(idx - 100, 1)}%)</span>`)
      + (fpsDl != null ? ` · FPS ${fmtNum(B.fps_avg, 0)} → <b>${fmtNum(A.fps_avg, 0)}</b>` : "");
  } else if (st.before) bench = "Ya tienes el antes. Falta el después.";

  const fg = state.fpsg || {};
  const hist = fg.history || [];
  const last = hist[hist.length - 1];
  let fps = "Aún no has medido ningún juego.";
  if (fg.state === "waiting" || fg.state === "recording") fps = `Midiendo ${esc(fg.exe || "tu juego")}…`;
  else if (last) {
    const first = hist.find((r) => r.exe === last.exe);
    fps = `${esc(last.exe)}: <b>${fmtNum(last.avg_fps, 0)}</b> FPS de media` + (first !== last ? ` (la primera vez, ${fmtNum(first.avg_fps, 0)})` : "");
  }

  const nb = benchGuide().find((x) => !x[0]), nf = fpsgGuide().find((x) => !x[0]);
  const next = nb ? `Antes y después: <b>${nb[1]}</b>` : nf ? `FPS en tus juegos: <b>${nf[1]}</b>` : "Lo tienes todo medido. Vuelve a medir cuando cambies algo.";
  el.innerHTML = `<div><div class="k">Antes y después</div><div class="v">${bench}</div></div>
    <div><div class="k">FPS en tus juegos</div><div class="v">${fps}</div></div>
    <div class="next-step"><span>Siguiente paso · ${next}</span><button class="btn sm primary" data-go="mediciones">Ir a Mediciones</button></div>`;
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
  try { st = await invoke("fps_game_status"); } catch { $("#fpsgame").innerHTML = '<div class="muted">No se pudo preparar la medición de juegos.</div>'; return; }
  const prev = state.fpsg?.state;
  state.fpsg = st;
  // Al terminar una medición: aviso con el resultado o el error.
  if (prev && prev !== "idle" && st.state === "idle" && st.last) {
    if (st.last.ok) toast(`${st.last.ok.exe}: ${fmtNum(st.last.ok.avg_fps, 0)} FPS de media, ${fmtNum(st.last.ok.low1_fps, 0)} en el 1% más bajo.`);
    else if (st.last.error) toast(st.last.error, true);
  }
  await renderFpsGame();
  clearTimeout(state.fpsgTimer);
  if (st.state !== "idle") state.fpsgTimer = setTimeout(loadFpsGame, 1000);
}

async function fpsGameCandidates() {
  const names = new Set();
  try { (await invoke("auto_game_status")).games.forEach((g) => names.add(g.exe)); } catch {}
  (state.fpsg?.history || []).forEach((r) => names.add(r.exe));
  try { (await invoke("list_game_processes")).forEach((p) => p.ProcessName && names.add(p.ProcessName.toLowerCase() + ".exe")); } catch {}
  ["optimaizer.exe", "explorer.exe", "msedgewebview2.exe", "applicationframehost.exe", "textinputhost.exe", "systemsettings.exe"].forEach((n) => names.delete(n));
  return [...names].sort();
}

async function renderFpsGame() {
  const el = $("#fpsgame"), st = state.fpsg;
  renderGuides();
  if (st.state === "waiting" || st.state === "recording") {
    const rec = st.state === "recording";
    el.innerHTML = `<div class="bench-top"><div class="txt">${rec
      ? `<b>Midiendo ${esc(st.exe)}…</b> quedan ${st.seconds_left} s. Sigue jugando normal; oirás dos pitidos al terminar.`
      : `<b>Listo para medir ${esc(st.exe)}.</b> Ábrelo y entra en partida. Cuando estés jugando, pulsa <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>F10</kbd>: se miden 60 s (un pitido al empezar, dos al acabar).<br><span class="${st.seen ? "good" : "muted"}">${st.seen ? "✔ Ya veo los fotogramas del juego." : "Esperando a que el juego dibuje algo…"}</span>`}</div>
      <div class="acts">${rec ? "" : `<button class="btn" id="fpsg-mark"${st.seen ? "" : " disabled"}>Empezar ya</button>`}<button class="btn link" id="fpsg-cancel">Cancelar</button></div></div>`;
    $("#fpsg-mark")?.addEventListener("click", () => invoke("fps_game_mark").then(loadFpsGame).catch((e) => toast(String(e), true)));
    $("#fpsg-cancel").addEventListener("click", () => invoke("fps_game_cancel").then(() => { state.fpsg.state = "idle"; loadFpsGame(); }));
    return;
  }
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
  const rows = Object.entries(byGame).map(([exe, rs]) => {
    const f = rs[0], l = rs[rs.length - 1], two = rs.length > 1;
    return `<div class="k" title="${esc(exe)}">${esc(exe)} <button class="btn link sm" data-fpsg-forget="${esc(exe)}" title="Borrar las mediciones de este juego">×</button></div>
      <div class="n">${fmtNum(f.avg_fps, 0)} · ${fmtNum(f.low1_fps, 0)}<small class="muted">&nbsp;${day(f)}</small></div>
      <div class="n">${two ? `${fmtNum(l.avg_fps, 0)} · ${fmtNum(l.low1_fps, 0)}<small class="muted">&nbsp;${day(l)}</small>` : "—"}</div>
      <div class="n">${two ? `${chg(f.avg_fps, l.avg_fps)}&nbsp;·&nbsp;${chg(f.low1_fps, l.low1_fps)}` : "—"}</div>`;
  }).join("");
  el.innerHTML = `<div class="bench-top"><div class="txt">Mide los FPS de tu juego de verdad, antes y después de optimizar. Usa <b>PresentMon</b> de Intel, que lee los fotogramas desde Windows sin inyectar nada en el juego.</div>
      <div class="acts"><select id="fpsg-exe" class="input">${opts}<option value="__otro">Otro juego…</option></select>
      <input id="fpsg-other" class="input" placeholder="nombre.exe" hidden />
      <button class="btn primary" id="fpsg-start">${icon("gauge")} Medir en mi juego</button></div></div>
    ${rows ? `<div class="bench-table"><div class="h">Juego</div><div class="h n">Primera · media · 1% bajo</div><div class="h n">Última</div><div class="h n">Cambio</div>${rows}</div>` : ""}
    <div class="bench-note">Para comparar bien, mide siempre la misma escena (mismo mapa o modo) con la misma calidad gráfica. En verde los cambios de más de un 5%: menos que eso es la variación normal entre partidas. El "1% bajo" son los FPS de los fotogramas más lentos: si sube, hay menos tirones.</div>`;
  const sel = $("#fpsg-exe"), other = $("#fpsg-other");
  sel.addEventListener("change", () => { other.hidden = sel.value !== "__otro"; if (!other.hidden) other.focus(); });
  if (!games.length) { sel.value = "__otro"; other.hidden = false; }
  $("#fpsg-start").addEventListener("click", async () => {
    let exe = sel.value === "__otro" ? other.value.trim() : sel.value;
    if (exe && !/\.exe$/i.test(exe)) exe += ".exe";
    if (!exe) { toast("Escribe el nombre del .exe del juego (lo ves en el Administrador de tareas → Detalles).", true); return; }
    try { await invoke("fps_game_start", { exe }); } catch (e) { toast(String(e), true); return; }
    state.fpsg.state = "waiting";
    loadFpsGame();
  });
  el.querySelectorAll("[data-fpsg-forget]").forEach((b) => b.addEventListener("click", async () => {
    if (!(await ask("Borrar mediciones", `Se borran las mediciones guardadas de ${b.dataset.fpsgForget}.`, "Borrar", true))) return;
    await invoke("fps_game_forget", { exe: b.dataset.fpsgForget });
    loadFpsGame();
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
  if (!st) { el.innerHTML = `<div class="muted">No se pudo leer la prueba de rendimiento.</div>`; return; }
  const [b, a] = benchPair(st.before, st.after);
  if (!b) {
    el.innerHTML = `<div class="bench-top"><div class="txt">Mide tu PC <b>antes</b> de optimizar y otra vez <b>después</b>: verás con números qué ha mejorado de verdad, FPS incluidos. Tarda unos 35 segundos.</div>
      <div class="acts"><button class="btn primary" data-bench="before">${icon("gauge")} Medir el antes</button></div></div>`;
  } else {
    const idx = a ? benchIndex(b, a) : null;
    const pct = idx != null ? idx - 100 : null;
    const msg = a ? "Comparación de tu PC antes y después de optimizar."
      : st.waiting_reboot ? "Reinicia el PC: al volver, Optimaizer se abrirá solo y medirá el después."
      : st.after_due ? "Ya optimizaste tu PC: mide el después para ver la diferencia."
      : "Optimiza tu PC: al reiniciar, Optimaizer medirá el después solo. También puedes medirlo ahora.";
    const head = idx != null
      ? `<div class="bench-index">Índice <b>${fmtNum(idx, 0)}</b><span class="${pct >= 0 ? "up" : "down"}">${pct >= 0 ? "+" : ""}${fmtNum(pct, 1)}%</span></div>`
      : "";
    const rows = BENCH_ROWS.filter(([k]) => b[k] != null || a?.[k] != null).map(([k, name, unit, dir, d]) => {
      const g = a ? benchGain(k, dir, b[k], a[k]) : null;
      const nz = noiseOf(k);
      const cls = g == null ? "same" : g > nz ? "better" : g < -nz ? "worse" : "same";
      const dl = a ? benchDelta(b[k], a[k]) : null;
      const ch = g == null || dl == null ? "—" : Math.abs(g) <= nz ? "≈" : `${dl > 0 ? "+" : "−"}${fmtNum(Math.abs(dl) * 100, 0)}%`;
      const u = unit ? ` ${unit}` : "";
      return `<div class="k" title="${esc(name)}">${esc(name)}</div><div class="n">${fmtNum(b[k], d)}${u}</div><div class="n">${a ? fmtNum(a[k], d) + u : "—"}</div><div class="n ${cls}">${ch}</div>`;
    }).join("");
    const when = (r) => new Date(r.at * 1000).toLocaleDateString(LOCALE, { day: "numeric", month: "short" });
    el.innerHTML = `<div class="bench-top">${head}<div class="txt">${esc(msg)}</div>
        <div class="acts">${st.waiting_reboot ? `<button class="btn primary" data-bench="reboot">${icon("gauge")} Reiniciar y medir</button>` : ""}
        <button class="btn ${a || st.waiting_reboot ? "" : "primary"}" data-bench="after">${a ? icon("gauge") + " Medir de nuevo" : st.waiting_reboot ? "Medir ahora" : icon("gauge") + " Medir el después"}</button>
        <button class="btn link" data-bench="before">Empezar de cero</button></div></div>
      <div class="bench-table"><div class="h">Medición</div><div class="h n">Antes · ${when(b)}</div><div class="h n">${a ? "Después · " + when(a) : "Después"}</div><div class="h n">Cambio</div>${rows}</div>
      <div class="bench-note">${b.applied ? `El antes se midió con ${b.applied} ajustes de Optimaizer ya aplicados. ` : ""}En verde lo que mejoró de verdad (más de un 2%; en FPS, más de un 4%, porque varían un poco entre pasadas). Los FPS salen de una escena 3D de Optimaizer sin límite de Hz: comparan tu PC consigo mismo, no un juego concreto. La CPU y la memoria casi no cambian con ajustes de Windows: sirven de referencia.</div>`;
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
    if (kind === "before" && b && !(await ask("Empezar de cero", "Se borra la comparación actual y se mide tu PC como está ahora.", "Medir"))) return;
    if (kind === "reboot") {
      if (await ask("Reiniciar y medir", "El PC se reinicia en 10 segundos. Al volver a entrar en Windows, Optimaizer se abrirá solo y medirá el después. Guarda tu trabajo antes.", "Reiniciar")) {
        invoke("bench_reboot_and_measure").catch((e) => toast("No se pudo reiniciar: " + e, true));
      }
      return;
    }
    runBench(kind);
  }));
}

// v2: los fotogramas se agrupan en tandas y se toma la mediana de 3 pasadas (v1 esperaba a la GPU en cada
// fotograma: en gráficas rápidas medía más la espera que el dibujo y variaba mucho entre pasadas).
const FPS_VER = 2, FPS_WARM = 3, FPS_SEG = 4, FPS_RUNS = 3, FPS_MS = (FPS_WARM + FPS_SEG * FPS_RUNS) * 1000;
const BENCH_STEPS = [[0, "Prueba de render · FPS"], ...[[0, "Leyendo el estado de Windows"], [2500, "Midiendo la carga en reposo"], [5500, "Midiendo cortes del procesador"], [11800, "Midiendo el procesador"], [15500, "Midiendo la memoria"]].map(([t, n]) => [t + FPS_MS, n])];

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
  const sh = (type, src) => { const x = gl.createShader(type); gl.shaderSource(x, src); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); return x; };
  const pr = gl.createProgram();
  gl.attachShader(pr, sh(gl.VERTEX_SHADER, FPS_VS)); gl.attachShader(pr, sh(gl.FRAGMENT_SHADER, FPS_FS)); gl.linkProgram(pr);
  if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) return null;
  gl.useProgram(pr);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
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
  bg.innerHTML = `<div class="card glow modal bench-run"><h3>Midiendo tu PC · ${kind === "before" ? "antes" : "después"}</h3>
    <div class="body">Tarda unos 35 segundos. Para que valga: cierra juegos, navegador y descargas; si es un portátil, enchúfalo. <b>Mientras mide, no toques el ratón ni el teclado.</b></div>
    <div class="bench-wait" hidden>Esperando a que el PC esté en reposo (CPU al <b>—</b>)… <button class="btn sm">Medir ya</button></div>
    <div class="fps-view"><canvas></canvas><div class="fps-hud"><b>—</b> FPS</div></div>
    <div class="meter"><div></div></div>
    <ul class="steps">${BENCH_STEPS.map(([, t]) => `<li>${t}</li>`).join("")}</ul></div>`;
  document.body.appendChild(bg);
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
    hud.innerHTML = fps?.avg ? `Media <b>${fmtNum(fps.avg, 0)}</b> FPS · 1% más bajos <b>${fmtNum(fps.low, 0)}</b>`
      : fps?.hidden ? "La ventana estuvo oculta: esta vez no se midieron los FPS" : "Prueba de render no disponible en este PC";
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
      const fpsTxt = fpsDl == null ? "" : `FPS: ${fmtNum(B.fps_avg, 0)} → ${fmtNum(A.fps_avg, 0)} (${Math.abs(fpsDl) <= noiseOf("fps_avg") ? "sin cambio apreciable" : (fpsDl >= 0 ? "+" : "−") + fmtNum(Math.abs(fpsDl) * 100, 1) + "%"}). `;
      showResult("Antes y después", {
        level: idx >= 100 ? "ok" : "warn",
        summary: `${fpsTxt}Índice Optimaizer: 100 → ${fmtNum(idx, 0)} (${idx >= 100 ? "+" : ""}${fmtNum(idx - 100, 1)}%).`,
        rows: best.map(([n, , dl, dir]) => [n, `${fmtNum(Math.abs(dl) * 100, 0)}% ${dir === "low" ? "menos" : "más"}`]),
        note: fpsDl != null && fpsDl < -noiseOf("fps_avg")
          ? "Los FPS bajaron: suele pasar si al medir había programas cargando o descargando. Vuelve a medir el después desde Mediciones con el PC en reposo; si siguen bajando, revierte los ajustes desde Respaldo."
          : B.fps_avg == null && state.bench.before.fps_avg != null ? "La prueba de FPS mejoró en esta versión: pulsa Empezar de cero en Mediciones para comparar los FPS."
          : "Tienes el detalle completo en Mediciones.",
      });
    } else {
      toast(kind === "before" ? "Listo: ya tenemos tu antes. Optimiza y luego mide el después." : "Medición guardada.");
      if (kind === "before") setTimeout(() => window.tourOffer?.(), 1200); // el tutorial, una sola vez
    }
  } catch (e) {
    toast("No se pudo medir: " + e, true);
  } finally {
    clearInterval(tick);
    bg.remove();
    state.benchRunning = false;
  }
}

/** Al abrir: la primera vez se ofrece medir (y se pide permiso para compartir); tras optimizar y reiniciar, se mide el después. */
async function benchOnStart() {
  const st = state.bench;
  if (!st || state.gameActive || document.querySelector(".modal-bg")) return;
  if (st.consent == null) return benchWelcome();
  if (st.after_due && st.before) return runBench("after");
  if (st.consent === true && st.extended == null) benchExtendedAsk();
}

/** Una sola vez, a quien ya compartía con el texto antiguo: el permiso nuevo incluye ajustes aplicados y fallos. */
function benchExtendedAsk() {
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal"><h3>Novedad en lo que puedes compartir</h3>
    <div class="body">Hasta ahora compartías tu hardware y las mediciones de la prueba antes/después. Ahora también puedes compartir <b>qué ajustes aplicaste</b> y, si alguno falla, <b>el nombre del ajuste y el error que dio Windows</b>. Así sabemos qué ajustes funcionan de verdad y arreglamos fallos antes de que los notes. Nunca tu nombre, tu usuario ni tus archivos.</div>
    <div class="acts"><button class="btn ghost" data-a="0">Seguir como hasta ahora</button><button class="btn primary" data-a="1">Compartir también esto</button></div></div>`;
  document.body.appendChild(bg);
  bg.addEventListener("click", async (e) => {
    const a = e.target.closest("[data-a]");
    if (!a) return;
    bg.remove();
    await invoke("bench_extended", { allow: a.dataset.a === "1" }).catch(() => {});
    await loadBench();
    toast(a.dataset.a === "1" ? "Gracias: ayudará a mejorar Optimaizer." : "Seguirás compartiendo solo el hardware y las mediciones.");
  });
}

function benchWelcome() {
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal"><h3>Bienvenido a Optimaizer</h3>
    <div class="body">Antes de cambiar nada, medimos cómo está tu PC ahora. Cuando lo optimices lo volveremos a medir para que veas la diferencia real, con números.</div>
    <label class="consent"><input type="checkbox" id="consent-share" /><div><b>Compartir mis resultados con el equipo de Optimaizer y Rycerz eSports</b>
      <span>Se envía tu hardware (CPU, GPU, RAM, Windows), las mediciones, qué ajustes aplicaste y, si alguno falla, el nombre del ajuste y el error que dio Windows. Sirve para saber qué ajustes funcionan de verdad y para arreglar fallos antes de que los notes. Nunca tu nombre, tu usuario ni tus archivos. Puedes cambiarlo cuando quieras en Acerca de.</span></div></label>
    <div class="acts"><button class="btn ghost" data-a="0">Más tarde</button><button class="btn primary" data-a="1">${icon("gauge")} Medir ahora (~35 s)</button></div></div>`;
  document.body.appendChild(bg);
  bg.addEventListener("click", async (e) => {
    const a = e.target.closest("[data-a]");
    if (!a) return;
    const share = bg.querySelector("#consent-share").checked;
    bg.remove();
    await invoke("bench_consent", { allow: share }).catch(() => {});
    await loadBench();
    if (a.dataset.a === "1") runBench("before");
    else setTimeout(() => window.tourOffer?.(), 600); // sin medir: el tutorial se ofrece igual, una sola vez
  });
}

$("#lang-sel").value = LANG;
$("#lang-sel").addEventListener("change", (e) => setLang(e.target.value));
$("#reduce-motion").checked = document.documentElement.classList.contains("reduce");
$("#reduce-motion").addEventListener("change", (e) => {
  document.documentElement.classList.toggle("reduce", e.target.checked);
  try { localStorage.setItem(MOTION_KEY, e.target.checked ? "reduce" : "full"); } catch {}
  toast(e.target.checked ? "Animaciones reducidas." : "Animaciones activadas.");
});

$("#share-bench")?.addEventListener("change", async (e) => {
  await invoke("bench_consent", { allow: e.target.checked }).catch(() => {});
  await loadBench();
  toast(e.target.checked ? "Gracias: tus próximos resultados se compartirán de forma anónima." : "Ya no se compartirán tus resultados.");
});

// ───────────────────────── arranque ─────────────────────────
(async function init() {
  state.catalog = await invoke("get_catalog");
  const [sys, status] = await Promise.all([invoke("get_system_info"), invoke("get_tweak_status")]);
  state.sys = sys;
  state.status = status;
  renderPanel();
  renderProfiles();
  renderScore();
  if (!sys.is_admin) {
    const b = $("#banner");
    b.innerHTML = warnIcon + '<span>Optimaizer no se está ejecutando como administrador: puedes ver el diagnóstico y limpiar tu usuario, pero no aplicar ajustes del sistema.</span><button class="btn sm primary" id="relaunch-admin">Abrir como administrador</button>';
    b.classList.remove("hidden");
    $("#relaunch-admin").addEventListener("click", async (ev) => {
      ev.target.disabled = true;
      try { await invoke("relaunch_admin"); } catch (e) { toast(String(e), true); ev.target.disabled = false; }
    });
  }
  hideSplash();
  await loadBench();
  loadFpsGame();
  // Abierto al iniciar sesión (solo el icono junto al reloj): bienvenida, análisis y actualización esperan a que abras la ventana.
  const startTasks = () => {
    setTimeout(benchOnStart, 2600);
    scan().catch(() => {}); // calcula la basura en segundo plano para el panel
    setTimeout(() => checkForUpdate(false), 3000);
  };
  state.hidden = TAURI ? await invoke("started_in_tray").catch(() => false) : false;
  if (state.hidden) state.deferred = startTasks; else startTasks();
  invoke("app_version").then((v) => { state.version = v.version; state.portable = v.portable; $("#app-ver").textContent = "Versión " + v.version + (v.portable ? " · portable" : ""); renderFoot(); }).catch(() => {});
  setInterval(() => checkForUpdate(false), 6 * 3600 * 1000);
})().catch((e) => { hideSplash(); toast("Error al iniciar: " + e, true); });

/** Tarjeta inferior del menú: nombre del usuario de Windows, permisos y versión (clic = buscar actualizaciones). */
function renderFoot() {
  const s = state.sys || {}, el = $("#admin-state");
  if (!el || !state.sys) return;
  const name = s.user || "Tu PC";
  const ver = state.version
    ? (state.latest ? `v${state.version} · nueva ${state.latest}` : `v${state.version}${state.portable ? " · portable" : ""}`)
    : "Versión…";
  el.innerHTML = `<span class="led ${s.is_admin ? "on" : "off"}"></span><span class="t" title="${esc(name)}">${esc(name)}</span>`
    + (s.is_admin ? `<span class="muted">Administrador · todo listo</span>`
                  : `<span class="muted" style="color:var(--warn)">Modo limitado (sin admin)</span>`)
    + `<button class="ver${state.latest ? " new" : ""}" id="ver-chip" title="Buscar actualizaciones">${esc(ver)}</button>`;
  $("#ver-chip").onclick = () => checkForUpdate(true);
}

const SPLASH_T0 = performance.now();
function hideSplash() {
  // La animación del logo dura ~2 s: se deja terminar aunque el análisis acabe antes.
  const wait = Math.max(350, 2300 - (performance.now() - SPLASH_T0));
  setTimeout(() => $("#splash")?.classList.add("done"), wait);
  // Tras el fundido se quita del todo: sus animaciones en bucle no deben seguir corriendo ocultas.
  setTimeout(() => $("#splash")?.remove(), wait + 800);
}
setTimeout(() => { if ($("#splash-msg")) $("#splash-msg").textContent = "Leyendo tu configuración de Windows…"; }, 1800);

// ───────────────────────── datos de ejemplo (solo vista previa en navegador) ─────────────────────────
const MOCK_BENCH = { consent: undefined, before: null, after: null, after_due: false, waiting_reboot: false };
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
    get_catalog: () => fetch("../src-tauri/catalog/tweaks.json").then((r) => r.json()),
    get_system_info: () => ({ cpu: "AMD Ryzen 5 5600X 6-Core Processor", cores: 6, threads: 12, gpus: ["NVIDIA GeForce RTX 3060"], ram_total: 17179869184, ram_modules: 2, ram_speed: 3600, ram_configured: 2133, os: "Windows 11 Home", build: 26200, ubr: 1000, display_version: "25H2", disk_free: 80e9, disk_total: 500e9, disk_type: "SSD", refresh_hz: 60, refresh_max: 165, resolution: "2560x1440", gpu_drivers: [{ name: "NVIDIA GeForce RTX 3060", version: "32.0.15.6094", date: "2025-03-10" }], hvci_running: true, hags: 1, game_dvr: 1, power_name: "Equilibrado", is_laptop: false, on_ac: true, is_admin: true, model: "Demo PC", user: "Syax",
      mbec: true, wired_nic: true, printers: [], xbox_app: true, vanguard: true, virt: ["WSL"], shares: [], hiberfil: 0, ram_widgets: 0, monitors: 2 }),
    get_tweak_status: () => ({ game_mode_on: { state: "on" }, dark_mode: { state: "on" }, telemetry_off: { state: "on" }, ads_off: { state: "on" } }),
    scan_junk: () => CLEAN_FALLBACK.map((c, i) => ({ ...c, description: "Ejemplo de vista previa", bytes: (i + 1) * 323456789, files: 1200 * (i + 1), admin: c.id === "win_temp", running: c.id === "browsers" ? ["Chrome"] : [] })),
    clean_junk: (a) => a.ids.map((id) => ({ id, freed: 300e6, remaining: id === "browsers" ? 120e6 : 0, note: id === "browsers" ? "Chrome está abierto y usa estos archivos. Ciérralo y vuelve a limpiar." : "" })),
    list_startup: () => [{ id: "a|Discord", name: "Discord", command: "C:\\Users\\demo\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe", source: "Registro", scope: "Usuario", enabled: true }],
    memory_status: () => ({ total: 17179869184, avail: 8e9, load: 54 }),
    bench_focus: () => {},
    live_stats: () => ({ cpu: 3 + Math.random() * 9, ram: 52 + Math.random() * 4 }),
    list_game_processes: () => [{ Id: 1234, ProcessName: "cs2", MainWindowTitle: "Counter-Strike 2", Path: "C:\\Games\\cs2.exe", MemMB: 2900, Priority: "Normal" }],
    list_persistent_priorities: () => [],
    list_gpu_preferences: () => [],
    auto_game_status: () => (window.__autoMock ||= { enabled: false, games: [{ exe: "cs2.exe", on: true }, { exe: "valorant.exe", on: false }] }),
    auto_game_enable: (a) => { window.__autoMock.enabled = a.on; return { autostart: true }; },
    started_in_tray: () => false,
    fps_game_status: () => (window.__fpsMock ||= { state: "idle", exe: "", seen: false, seconds_left: 0, last: null, history: [
      { exe: "cs2.exe", at: 1765300000, avg_fps: 212.4, low1_fps: 131.0, frames: 12744, seconds: 60, applied: 0 },
      { exe: "cs2.exe", at: 1765390000, avg_fps: 226.9, low1_fps: 152.3, frames: 13614, seconds: 60, applied: 14 },
      { exe: "valorant.exe", at: 1765390000, avg_fps: 318.0, low1_fps: 190.5, frames: 19080, seconds: 60, applied: 14 }] }),
    fps_game_start: (a) => { Object.assign(window.__fpsMock, { state: "waiting", exe: a.exe, seen: true }); },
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
