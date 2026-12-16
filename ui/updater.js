"use strict";
async function checkForUpdate(manual = false) {
  if (!TAURI || state.updating || document.querySelector(".update-box")) return;
  // Con la ventana oculta (junto al reloj) no se actualiza sola: espera a que la abras.
  if (!manual && state.hidden) { state.updPending = true; return; }
  let u;
  try { u = await invoke("check_update"); } catch (e) { if (manual) toast(T("No se pudo comprobar: {e}", { e }), true); return; }
  state.latest = u ? u.version : null;
  renderFoot();
  if (!u) { if (manual) toast(T("Ya tienes la última versión de Optimaizer.")); return; }
  if (state.gameActive && !manual) return; // nunca interrumpir una partida
  // Nunca cerrar la app en mitad de una medición, un perfil, un driver o una herramienta: se reintenta en 2 minutos.
  if (!manual && (state.busy || state.benchRunning || ["waiting", "recording", "processing"].includes(state.fpsg?.state) || document.querySelector(".modal-bg") || document.querySelector(".tour") || document.querySelector(".loader"))) {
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
      <div><div class="rk">${T("Nueva versión disponible")}</div><h3>Optimaizer ${esc(u.version)}</h3></div></div>
    <div class="rb">
      <div class="summary">${u.portable
        ? T("Estás usando la versión portable. Descarga la nueva desde GitHub, o instala Optimaizer para que se actualice solo.")
        : T("Tienes la {v}. Se actualiza solo: la app se cerrará un momento y se abrirá de nuevo ya actualizada. Tus ajustes y respaldos se conservan.", { v: esc(u.current) })}</div>
      ${notes ? `<div class="upd-notes">${esc(notes)}</div>` : ""}
      <div class="upd-prog hidden"><div class="meter"><div></div></div><span class="muted upd-txt">${T("Descargando…")}</span></div>
      <div class="acts" style="gap:10px">${u.portable
        ? `<button class="btn ghost" data-a="later">${T("Ahora no")}</button><button class="btn primary" data-a="web">${icon("download")} ${T("Descargar")}</button>`
        : `<button class="btn ghost" data-a="later">${T("Ahora no")}</button><button class="btn primary" data-a="go">${icon("refresh")} <span class="upd-go">${T("Actualizar ahora")}</span></button>`}</div>
    </div></div>`;
  document.body.appendChild(bg);
  let timer = null;
  const releaseFocus = trapDialogFocus(bg, bg.querySelector('[data-a="later"]'));
  const escKey = (e) => { if (e.key === "Escape" && !state.updating && isTopModal(bg)) { e.preventDefault(); close(); } };
  document.addEventListener("keydown", escKey);
  const close = () => { clearInterval(timer); document.removeEventListener("keydown", escKey); bg.remove(); releaseFocus(); };
  const allowed = () => !state.gameActive && !state.hidden && !state.busy && !state.benchRunning && !["waiting", "recording", "processing"].includes(state.fpsg?.state) && !document.querySelector(".tour") && document.hasFocus();
  const start = async () => {
    if (!allowed()) { close(); state.updPending = true; return; }
    clearInterval(timer);
    state.updating = true;
    bg.querySelector(".acts").classList.add("hidden");
    bg.querySelector(".upd-prog").classList.remove("hidden");
    const bar = bg.querySelector(".meter div"), txt = bg.querySelector(".upd-txt");
    const ch = new TAURI.core.Channel();
    ch.onmessage = (m) => {
      if (m.finished) { setBar(bar, 100); txt.textContent = T("Instalando… la app se abrirá de nuevo en unos segundos."); return; }
      const pct = m.total ? Math.min(100, Math.round((m.done / m.total) * 100)) : 50;
      setBar(bar, pct);
      txt.textContent = m.total ? T("Descargando… {done} de {total}", { done: fmtBytes(m.done), total: fmtBytes(m.total) }) : T("Descargando… {done}", { done: fmtBytes(m.done) });
    };
    try { await invoke("install_update", { onEvent: ch }); }
    catch (e) {
      state.updating = false;
      close();
      // Aplazada porque empezó algo que no se puede cortar: no es un error, se instala al terminar.
      if (String(e).includes("UPDATE_POSTPONED")) {
        toast(T("La actualización se instalará cuando termine lo que está en marcha."));
        if (!state.updRetry) state.updRetry = setTimeout(() => { state.updRetry = null; checkForUpdate(false); }, 120000);
        return;
      }
      showResult(T("No se pudo actualizar"), { level: "bad", summary: String(e), rows: [], note: T("Puedes descargar la versión nueva a mano desde GitHub.") });
    }
  };
  bg.addEventListener("click", (e) => {
    const a = e.target.closest("[data-a]")?.dataset.a;
    if (a === "later") close();
    else if (a === "web") { invoke("open_url", { url: RELEASES }); close(); }
    else if (a === "go") start();
  });
  // Al abrir la app con foco se actualiza sola tras una cuenta atrás corta (nunca si tienes otra ventana o un juego delante).
  if (!u.portable && !manual && document.hasFocus()) {
    let n = 8;
    const lbl = bg.querySelector(".upd-go");
    lbl.textContent = T("Actualizando en {n} s", { n });
    timer = setInterval(() => { if (!allowed()) { close(); state.updPending = true; return; } n--; if (n <= 0) start(); else lbl.textContent = T("Actualizando en {n} s", { n }); }, 1000);
  }
}

$("#upd-check")?.addEventListener("click", () => checkForUpdate(true));

