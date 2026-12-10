// Comprueba que cada texto de la interfaz tiene traducción al inglés.
// Uso: node tools/i18n_check.js   (sale con error si falta alguno)
// Revisa las llamadas t("…") de ui/*.js. Los textos fijos de index.html se comprueban en la vista previa:
// con el idioma en inglés, window.I18N_MISSING lista lo que se vio sin traducir.
"use strict";
const fs = require("fs");
const path = require("path");

const ui = path.join(__dirname, "..", "ui");
global.I18N = { en: {} };
require(path.join(ui, "lang", "en.js"));
const en = global.I18N.en;

// Literales "…" o `…` (sin ${}) como primer argumento de t(…).
const lit = /\bt\(\s*("(?:[^"\\]|\\.)*"|`(?:[^`\\$]|\\.|\$(?!\{))*`)/g;
const missing = [];
const used = new Set();
for (const f of fs.readdirSync(ui).filter((f) => f.endsWith(".js") && f !== "i18n.js")) {
  const src = fs.readFileSync(path.join(ui, f), "utf8");
  for (const m of src.matchAll(lit)) {
    const raw = m[1];
    const key = raw[0] === "`" ? raw.slice(1, -1).replace(/\\(.)/g, "$1") : JSON.parse(raw);
    used.add(key);
    if (!(key in en)) {
      const line = src.slice(0, m.index).split("\n").length;
      missing.push(`${f}:${line}  ${key.length > 90 ? key.slice(0, 90) + "…" : key}`);
    }
  }
}

// Huecos {x}: la traducción debe llevar los mismos que el original.
const holes = (s) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(",");
const badHoles = Object.entries(en).filter(([k, v]) => holes(k) !== holes(v)).map(([k]) => k);

console.log(`${used.size} textos en el código, ${Object.keys(en).length} traducciones.`);
if (badHoles.length) console.log(`\nHuecos {…} distintos en ${badHoles.length}:\n  ` + badHoles.join("\n  "));
if (missing.length) {
  console.log(`\nSin traducir (${missing.length}):\n  ` + missing.join("\n  "));
  process.exit(1);
}
if (badHoles.length) process.exit(1);
console.log("Todo traducido.");
