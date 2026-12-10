// Optimaizer · idiomas. El español es el texto original y se queda en el código; cada idioma más
// (hoy el inglés, en lang/en.js) lo traduce frase a frase con T("…"). Si falta una traducción se ve el español,
// nunca un hueco, y `node tools/i18n_check.js` avisa de lo que falta.
"use strict";

const LANG_KEY = "optimaizer.lang";
const LANGS = { es: "Español", en: "English" };
const I18N = { en: {} };

/** Idioma: el que elegiste en Acerca de; si no, el de Windows (español si Windows está en español). */
const LANG = (() => {
  try {
    const v = localStorage.getItem(LANG_KEY);
    if (v && LANGS[v]) return v;
  } catch {}
  return /^es\b/i.test(navigator.language || "") ? "es" : "en";
})();
document.documentElement.lang = LANG;

// En la vista previa (fuera de la app) se apuntan las frases sin traducir: window.I18N_MISSING.
if (LANG !== "es" && !window.__TAURI__) window.I18N_MISSING = new Set();

/** Traduce un texto. `{nombre}` se sustituye por `v.nombre`. (Se llama T porque `t` ya es «el ajuste» en el código.) */
function T(s, v) {
  let r = LANG === "es" ? s : I18N[LANG]?.[s] ?? (window.I18N_MISSING?.add(s), s);
  if (v) r = r.replace(/\{(\w+)\}/g, (m, k) => (k in v ? v[k] : m));
  return r;
}
/** Locale para fechas y números. */
const LOCALE = LANG === "es" ? "es" : "en-US";

function setLang(l) {
  try { localStorage.setItem(LANG_KEY, l); } catch {}
  location.reload();
}

// ───────────── textos fijos de index.html ─────────────
// Una frase cortada por <b>, <em>… se traduce entera (su HTML es la clave); el resto, texto a texto.
const T_INLINE = new Set(["B", "STRONG", "EM", "I", "CODE", "KBD", "A", "SMALL", "BR", "U"]);
const T_SKIP = new Set(["SCRIPT", "STYLE", "SVG", "PRE", "TEXTAREA", "CODE"]);
const norm = (s) => s.replace(/\s+/g, " ").trim();
const hasWords = (s) => /\p{L}{2,}/u.test(s);

/** Traduce el HTML fijo. Con `keys` (un Set) solo apunta las frases, sin cambiar nada: lo usa la comprobación. */
function translateTree(root, keys) {
  if (LANG === "es" && !keys) return;
  const tr = (k) => (keys ? (keys.add(k), k) : T(k));
  const walk = (el) => {
    if (T_SKIP.has(el.tagName?.toUpperCase()) || el.hasAttribute?.("data-no-t")) return;
    for (const a of ["title", "placeholder", "aria-label", "alt"]) {
      const v = el.getAttribute?.(a);
      if (v && hasWords(v)) { const r = tr(norm(v)); if (!keys) el.setAttribute(a, r); }
    }
    const kids = [...el.childNodes];
    const text = kids.some((n) => n.nodeType === 3 && hasWords(n.nodeValue));
    const inlineOnly = kids.every((n) => n.nodeType !== 1 || (T_INLINE.has(n.tagName) && !n.querySelector("svg, input, button, select")));
    if (text && inlineOnly && kids.some((n) => n.nodeType === 1)) {
      const k = norm(el.innerHTML), r = tr(k);
      if (!keys && r !== k) el.innerHTML = r;
      return;
    }
    for (const n of kids) {
      if (n.nodeType === 3) {
        if (!hasWords(n.nodeValue)) continue;
        const k = norm(n.nodeValue), r = tr(k);
        if (!keys && r !== k) n.nodeValue = n.nodeValue.replace(n.nodeValue.trim(), r);
      } else if (n.nodeType === 1) walk(n);
    }
  };
  walk(root);
}
