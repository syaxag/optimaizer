// Optimaizer · tutorial de bienvenida (opcional), ayuda «?» de cada sección y explicación de términos.
// Se carga después de app.js y usa sus utilidades: $, $$, go, esc.
"use strict";

const TOUR_KEY = "optimaizer.tour"; // "done" o "skipped": no vuelve a ofrecerse solo

/** Un paso por sección. `sel`: lo que se ilumina. El recorrido completo usa los que llevan `tour: true`. */
const HELP = {
  panel: { sel: "#view-panel .hero", tour: true, title: T("Panel"),
    text: T("Tu PC de un vistazo: la nota de optimización, tu equipo y qué te está quitando rendimiento, con lo que más pesa primero.") },
  perfiles: { sel: "#profiles", tour: true, title: T("Optimizar"),
    text: T("Elige un perfil y aplícalo. Antes ves cada ajuste y si a tu PC le conviene; en «Uno por uno» decides cada ajuste por separado.") },
  juego: { sel: "#view-juego .view-head", tour: true, title: T("Modo Partida"),
    text: T("Da prioridad a tu juego y pone el plan de energía de alto rendimiento mientras juegas. Al terminar todo vuelve a como estaba. Puede activarse solo al abrir tus juegos.") },
  ram: { sel: "#view-ram .ram-card", tour: true, title: T("RAM"),
    text: T("Qué programas ocupan tu memoria y cuánta guarda Windows en espera. Libérala a mano o deja que se libere sola mientras juegas si te queda poca.") },
  limpieza: { sel: "#view-limpieza .bigstat", tour: true, title: T("Limpieza"),
    text: T("Borra temporales y cachés que Windows vuelve a crear solo, sin tocar tus archivos. En sus pestañas eliges qué arranca con Windows y quitas apps preinstaladas.") },
  drivers: { sel: "#view-drivers .view-head", tour: true, title: T("Hardware"),
    text: T("Drivers nuevos desde Windows Update, la BIOS (XMP para que tu RAM vaya a su velocidad) y herramientas oficiales de Windows para comprobar y reparar.") },
  mediciones: { sel: "#bench-guide", tour: true, title: T("Mediciones"),
    text: T("Mide tu PC antes y después de optimizar, y los FPS de tus juegos de verdad. Los pasos te dicen qué toca en cada momento.") },
  respaldo: { sel: "#view-respaldo .view-head", tour: true, title: T("Respaldo"),
    text: T("Restaura los ajustes con los valores originales guardados y revisa el resultado de cada paso. Los archivos eliminados por la limpieza no se recuperan aquí.") },
  ajustes: { sel: "#view-ajustes .view-head", title: T("Ajustes"),
    text: T("Todos los ajustes uno a uno, con lo que hacen, su riesgo y su efecto en tu PC. Para quien quiere decidir cada cosa.") },
  inicio: { sel: "#view-inicio .view-head", title: T("Inicio de Windows"),
    text: T("Los programas que arrancan con Windows. Desactivarlos no los desinstala: los abres cuando quieras y no gastan mientras juegas.") },
  apps: { sel: "#view-apps .view-head", title: T("Apps preinstaladas"),
    text: T("Apps que trae Windows y casi nadie usa. Quitarlas libera espacio y procesos; todas se reinstalan gratis desde Microsoft Store.") },
  bios: { sel: "#view-bios .view-head", title: T("BIOS y RAM"),
    text: T("XMP o EXPO, TPM y Secure Boot se activan en la BIOS: Windows solo puede leerlos. Aquí ves cómo los tienes y dónde cambiarlos en tu placa.") },
  overclock: { sel: "#view-overclock .view-head", title: T("Overclock"),
    text: T("Optimaizer no hace overclock: te explica cómo hacerlo con las herramientas oficiales de tu marca, paso a paso, con el riesgo de cada cosa y cómo volver atrás.") },
  herramientas: { sel: "#view-herramientas .view-head", title: T("Herramientas"),
    text: T("Utilidades oficiales de Windows para comprobar y reparar el equipo, cada una con lo que hace y cuándo usarla.") },
  apoyo: { sel: "#view-apoyo .view-head", title: T("Apoya Optimaizer"),
    text: T("Optimaizer es gratis y lo seguirá siendo. Aquí puedes apoyarlo con un café si quieres, o ayudar sin gastar nada.") },
  rycerz: { sel: "#view-rycerz .partner-hero", title: "Rycerz eSports",
    text: T("La colaboración con Rycerz eSports: el PC a punto para competir, sin nada que ponga en riesgo tu cuenta.") },
};
const TOUR_END = { sel: ".foot-links", title: T("Eso es todo"), text: T("Abajo a la izquierda están Rycerz eSports, el corazón para apoyar Optimaizer y el engranaje de «Acerca de», donde cambias el idioma y puedes repetir este recorrido. El botón «?» de cada sección explica esa parte.") };

function tourSeen() {
  try { return !!localStorage.getItem(TOUR_KEY); } catch { return true; }
}
function tourMark(v) {
  try { localStorage.setItem(TOUR_KEY, v); } catch {}
}

/** Se ofrece una sola vez: al terminar la primera medición o si la dejas para más tarde. */
function tourOffer() {
  if (tourSeen() || document.querySelector(".modal-bg, .tour")) return;
  const bg = document.createElement("div");
  bg.className = "modal-bg";
  bg.innerHTML = `<div class="card glow modal"><h3>${T("¿Te enseño Optimaizer en un minuto?")}</h3>
    <div class="body">${T("Un recorrido corto por cada parte: qué hace y cuándo usarla. Puedes saltarlo cuando quieras y repetirlo desde «Acerca de».")}</div>
    <div class="acts"><button class="btn ghost" data-a="0">${T("Ahora no")}</button><button class="btn primary" data-a="1">${T("Sí, enséñame")}</button></div></div>`;
  document.body.appendChild(bg);
  bg.addEventListener("click", (e) => {
    const a = e.target.closest("[data-a]");
    if (!a) return;
    bg.remove();
    if (a.dataset.a === "1") tourStart();
    else { tourMark("skipped"); toast(T("De acuerdo. Si cambias de idea, está en «Acerca de».")); }
  });
}

let activeTourCleanup = null;
let activeTourForced = false;

/** Recorrido sobre la interfaz real: oscurece el resto, ilumina una parte y la explica. `only`: un solo paso (botón «?»).
 *  `forced`: la primera vez que se abre Optimaizer el recorrido es obligatorio (sin «Saltar» ni Esc); `onEnd` se llama al terminar. */
function tourStart(only, { forced = false, onEnd } = {}) {
  // El recorrido obligatorio de la primera vez no lo sustituye un «?» ni nada pulsado con el teclado.
  if (activeTourForced) return;
  activeTourCleanup?.();
  activeTourForced = forced;
  const steps = only ? [{ view: only, ...HELP[only] }]
    : [...Object.entries(HELP).filter(([, h]) => h.tour).map(([view, h]) => ({ view, ...h })), { view: null, ...TOUR_END }];
  let i = 0;
  const root = document.createElement("div");
  root.className = "tour";
  root.innerHTML = `<div class="tour-hole"></div>
    <div class="tour-card card glow" role="dialog" aria-modal="true" aria-labelledby="tour-t">
      <div class="tour-count"></div><h3 id="tour-t"></h3><p></p>
      <div class="acts"><button class="btn link" data-t="skip"></button><span class="sp"></span>
        <button class="btn ghost" data-t="back">${T("Atrás")}</button><button class="btn primary" data-t="next"></button></div></div>`;
  document.body.appendChild(root);
  const hole = root.querySelector(".tour-hole"), card = root.querySelector(".tour-card");
  let target = null;

  const place = () => {
    const r = target?.getBoundingClientRect();
    const vw = innerWidth, vh = innerHeight, pad = 8;
    if (!r || !r.width) {
      hole.style.cssText = `left:${vw / 2}px;top:${vh / 2}px;width:0;height:0`;
      card.style.left = Math.max(12, (vw - card.offsetWidth) / 2) + "px";
      card.style.top = Math.max(12, (vh - card.offsetHeight) / 2) + "px";
      return;
    }
    const top = Math.max(4, r.top - pad), bottom = Math.min(vh - 4, r.bottom + pad);
    hole.style.cssText = `left:${r.left - pad}px;top:${top}px;width:${r.width + pad * 2}px;height:${bottom - top}px`;
    const h = card.offsetHeight, w = card.offsetWidth;
    let y = bottom + 12;
    if (y + h > vh - 12) y = top - h - 12;
    if (y < 12) y = Math.min(vh - h - 12, Math.max(12, top + 12));
    card.style.left = Math.min(vw - w - 12, Math.max(12, r.left)) + "px";
    card.style.top = y + "px";
  };

  const show = async () => {
    const s = steps[i];
    card.classList.remove("in");
    if (s.view && !$(`#view-${s.view}`)?.classList.contains("active")) {
      go(s.view); // durante el recorrido el cambio de sección es instantáneo (sin transición)
      await new Promise((r) => setTimeout(r, 30));
    }
    target = s.sel ? $(s.sel) : null;
    target?.scrollIntoView({ block: "center", behavior: "instant" });
    root.querySelector(".tour-count").textContent = only ? T("Ayuda") : T("{n} de {total}", { n: i + 1, total: steps.length });
    root.querySelector("#tour-t").textContent = s.title;
    card.querySelector("p").textContent = s.text;
    root.querySelector('[data-t="back"]').hidden = only || i === 0;
    root.querySelector('[data-t="skip"]').textContent = only ? "" : T("Saltar");
    root.querySelector('[data-t="skip"]').hidden = !!only || forced || i === steps.length - 1;
    root.querySelector('[data-t="next"]').textContent = only ? T("Entendido") : i === steps.length - 1 ? T("Terminar") : T("Siguiente");
    requestAnimationFrame(() => { place(); card.classList.add("in"); root.querySelector('[data-t="next"]').focus(); });
    // La sección puede terminar de cargar sus datos después: se recoloca para que el marco no quede desplazado.
    const step = i;
    [350, 1000].forEach((ms) => setTimeout(() => { if (root.isConnected && step === i) place(); }, ms));
  };

  // Lo de detrás no se puede usar con el teclado mientras dura el recorrido (con el ratón ya lo tapa el fondo).
  const inerted = [...document.body.children].filter((el) => el !== root && !el.inert);
  inerted.forEach((el) => (el.inert = true));
  const cleanup = () => {
    removeEventListener("resize", place);
    removeEventListener("keydown", key, true);
    inerted.forEach((el) => (el.inert = false));
    root.remove();
    if (activeTourCleanup === cleanup) { activeTourCleanup = null; activeTourForced = false; }
  };
  activeTourCleanup = cleanup;
  const close = (how) => {
    cleanup();
    if (!only) {
      tourMark(how);
      if (how === "skipped") toast(T("Recorrido saltado. Puedes repetirlo desde «Acerca de»."));
    }
    onEnd?.();
  };
  const move = (d) => {
    if (i + d >= steps.length) return close("done");
    if (i + d < 0) return;
    i += d;
    show();
  };
  const key = (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); e.stopPropagation(); return; }
    if (e.key === "Tab") {
      const items = [...card.querySelectorAll("button")].filter((b) => !b.hidden && b.getClientRects().length);
      if (!items.length) return;
      const at = items.indexOf(document.activeElement);
      e.preventDefault();
      items[(at + (e.shiftKey ? -1 : 1) + items.length) % items.length].focus();
      return;
    }
    if (e.key === "Escape") { e.preventDefault(); if (!forced) close(only ? "done" : "skipped"); }
    else if (e.key === "ArrowRight") { e.preventDefault(); move(1); }
    else if (e.key === "ArrowLeft") { e.preventDefault(); move(-1); }
  };
  root.addEventListener("click", (e) => {
    const b = e.target.closest("[data-t]");
    if (!b) return;
    if (b.dataset.t === "next") move(1);
    else if (b.dataset.t === "back") move(-1);
    else if (!forced) close("skipped");
  });
  addEventListener("resize", place);
  addEventListener("keydown", key, true);
  show();
}

// Botón «?» en la cabecera de cada sección: repite solo su paso.
for (const view of Object.keys(HELP)) {
  // En el Panel el título cambia con la nota, así que el botón va en la esquina de la tarjeta.
  const h1 = view === "panel" ? $("#view-panel .hero") : $(`#view-${view} .view-head h1, #view-${view} .partner-hero h1`);
  if (!h1) continue;
  const b = document.createElement("button");
  b.className = "help-btn";
  b.type = "button";
  b.textContent = "?";
  b.title = T("¿Para qué sirve esta sección?");
  b.setAttribute("aria-label", T("Ayuda de esta sección"));
  b.addEventListener("click", (e) => { e.stopPropagation(); tourStart(view); });
  if (view === "panel") b.classList.add("float");
  h1.append(b);
}
$("#tour-again")?.addEventListener("click", () => tourStart());

/** Primera vez en este PC (nunca vio el recorrido ni respondió a la bienvenida): el recorrido sale solo y entero. */
function tourFirstRun() {
  return !tourSeen() && state.bench?.consent == null;
}

// ───────────────────────── términos explicados al pasar el ratón ─────────────────────────
const TERMS = [
  [/FPS/, T("FPS: fotogramas por segundo, cuántas imágenes dibuja tu PC cada segundo. Más FPS, imagen más fluida.")],
  [/1\s?% (?:más )?baj[oa]s?|1\s?% lows?/i, T("1% bajo: los FPS de los fotogramas más lentos (el 1% peor). Si es bajo notas tirones aunque la media sea alta.")],
  [/latencia|latency/i, T("Latencia: el tiempo entre que haces algo (un clic, una tecla) y lo ves en pantalla. Menos es mejor.")],
  [/HAGS/, T("HAGS: programación de GPU acelerada por hardware. La gráfica organiza su propio trabajo; la necesita la Generación de fotogramas de NVIDIA.")],
  [/VBS|HVCI|Integridad de memoria|Memory integrity/, T("VBS / HVCI (Integridad de memoria): protegen Windows aislando partes del sistema, a cambio de algo de rendimiento. Algunos antitrampas, como Vanguard, la piden activa.")],
  [/XMP|EXPO|DOCP/, T("XMP / EXPO / DOCP: perfiles de la RAM que se activan en la BIOS para que vaya a la velocidad con la que se vende. Sin ellos va más lenta.")],
];
// Solo en textos explicativos: nunca dentro de botones, campos ni código.
const TERM_AREAS = ".view-head .lead, #hero-lead, .sect-sub, .diag .t, .diag .d, .bench-table .k, .bench-table .h, .bench-note, .guide li, .howto span, .tw .desc, .fit, .next .blk";
const TERM_RE = new RegExp(`(?<![\\w])(${TERMS.map(([r]) => r.source).join("|")})(?![\\w])`, "gi");

function glossify(el) {
  el.dataset.gl = "1";
  const used = new Set($$(".term", el).map((t) => +t.dataset.k)); // una vez por término y bloque
  const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, {
    acceptNode: (n) => (n.parentElement.closest("button, a, input, select, code, kbd, .term") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
  });
  const nodes = [];
  while (walk.nextNode()) nodes.push(walk.currentNode);
  for (const node of nodes) {
    const txt = node.nodeValue;
    TERM_RE.lastIndex = 0;
    let m, last = 0, frag = null;
    while ((m = TERM_RE.exec(txt))) {
      const k = TERMS.findIndex(([r]) => new RegExp(`^(?:${r.source})$`, r.flags).test(m[1]));
      if (k < 0 || used.has(k)) continue;
      used.add(k);
      frag ||= document.createDocumentFragment();
      frag.append(txt.slice(last, m.index));
      const t = document.createElement("span");
      t.className = "term";
      t.tabIndex = 0;
      t.dataset.k = k;
      t.textContent = m[1];
      frag.append(t);
      last = m.index + m[1].length;
    }
    if (frag) { frag.append(txt.slice(last)); node.replaceWith(frag); }
  }
}
let glPending = false;
// Si un bloque ya revisado cambia de texto, se vuelve a revisar; los cambios propios se descartan.
const glObs = new MutationObserver((ms) => {
  for (const m of ms) {
    const a = m.target.nodeType === 1 && m.target.closest(TERM_AREAS);
    if (a) delete a.dataset.gl;
  }
  if (!glPending) { glPending = true; requestAnimationFrame(glossifyAll); }
});
function glossifyAll() {
  glPending = false;
  $$(TERM_AREAS).forEach((el) => { if (!el.dataset.gl) glossify(el); });
  glObs.takeRecords();
}
glObs.observe(document.querySelector(".content") || document.body, { childList: true, subtree: true });
glossifyAll();

const tip = document.createElement("div");
tip.className = "term-tip";
tip.setAttribute("role", "tooltip");
document.body.appendChild(tip);
const showTip = (e) => {
  const t = e.target.closest?.(".term");
  if (!t) return;
  tip.textContent = TERMS[+t.dataset.k][1];
  tip.classList.add("on");
  const r = t.getBoundingClientRect(), w = tip.offsetWidth, h = tip.offsetHeight;
  tip.style.left = Math.min(innerWidth - w - 10, Math.max(10, r.left + r.width / 2 - w / 2)) + "px";
  tip.style.top = (r.top - h - 8 < 10 ? r.bottom + 8 : r.top - h - 8) + "px";
};
const hideTip = (e) => { if (e.target.closest?.(".term")) tip.classList.remove("on"); };
document.addEventListener("mouseover", showTip);
document.addEventListener("focusin", showTip);
document.addEventListener("mouseout", hideTip);
document.addEventListener("focusout", hideTip);
