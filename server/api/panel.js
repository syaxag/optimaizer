// Optimaizer · panel privado con los resultados compartidos. Protegido con la contraseña de la variable
// de entorno PANEL_PASSWORD (el usuario puede ser cualquiera). /api/panel?pruebas=1 muestra los envíos
// de prueba y permite borrarlos.

const crypto = require("crypto");
const { list, get, del } = require("@vercel/blob");
const { index, limited } = require("../lib/comun");

const MAX_BLOBS = 3000;   // envíos que se leen (los más recientes)
const MAX_LISTED = 100000; // nombres que se recorren para encontrar esos más recientes
const MIN_N = 10; // por debajo de esto no se saca ninguna conclusión
const authHits = new Map();

const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const median = (a) => {
  if (!a.length) return null;
  const s = [...a].sort((x, y) => x - y), m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
};
const pct = (v) => (v == null ? "—" : `${v >= 0 ? "+" : "−"}${Math.abs(v).toFixed(1)}%`);

function authorized(req) {
  const pass = process.env.PANEL_PASSWORD;
  if (!pass) return null;
  const h = String(req.headers.authorization || "");
  if (!h.startsWith("Basic ")) return false;
  const given = Buffer.from(h.slice(6), "base64").toString("utf8").split(":").slice(1).join(":");
  const a = crypto.createHash("sha256").update(given).digest();
  const b = crypto.createHash("sha256").update(pass).digest();
  return crypto.timingSafeEqual(a, b);
}

async function listAll(prefix) {
  const out = [];
  let cursor;
  do {
    const page = await list({ prefix, cursor, limit: 1000 });
    out.push(...page.blobs);
    cursor = page.hasMore ? page.cursor : undefined;
  } while (cursor && out.length < MAX_LISTED);
  return out;
}

async function readAll(blobs) {
  const recent = blobs.sort((a, b) => new Date(b.uploadedAt) - new Date(a.uploadedAt)).slice(0, MAX_BLOBS);
  const out = [];
  for (let i = 0; i < recent.length; i += 25) {
    const part = await Promise.all(recent.slice(i, i + 25).map(async (b) => {
      try {
        const r = await get(b.pathname, { access: "private" });
        return r && r.statusCode === 200 ? JSON.parse(await new Response(r.stream).text()) : null;
      } catch { return null; }
    }));
    out.push(...part.filter(Boolean));
  }
  return out;
}

function summarize(envios) {
  const ids = new Set(envios.map((e) => e.id));
  const latest = new Map();
  for (const e of envios) if (e.kind === "after" && e.before && (!latest.has(e.id) || latest.get(e.id).t < e.t)) latest.set(e.id, e);
  const afters = [...latest.values()].map((e) => {
    const idx = index(e.before, e.result);
    const fpsOk = e.before.fps_avg && e.result.fps_avg && e.before.fps_ver === e.result.fps_ver;
    return { ...e, idx: idx == null ? null : idx - 100, fps: fpsOk ? (e.result.fps_avg / e.before.fps_avg - 1) * 100 : null };
  }).filter((e) => e.idx != null);

  const byProfile = Object.create(null);
  for (const e of afters) (byProfile[e.profile || "Ajustes sueltos"] ||= []).push(e);

  const withList = afters.filter((e) => Array.isArray(e.tweaks));
  const tweakIds = [...new Set(withList.flatMap((e) => e.tweaks))].sort();
  const byTweak = tweakIds.map((t) => {
    const yes = withList.filter((e) => e.tweaks.includes(t)), no = withList.filter((e) => !e.tweaks.includes(t));
    const my = median(yes.map((e) => e.idx)), mn = median(no.map((e) => e.idx));
    return { t, ny: yes.length, nn: no.length, my, mn, diff: my != null && mn != null ? my - mn : null };
  }).sort((a, b) => (b.diff ?? -1e9) - (a.diff ?? -1e9));

  return { installs: ids.size, afters, byProfile, withList: withList.length, byTweak };
}

function groupFallos(fallos) {
  const g = new Map();
  for (const f of fallos) {
    const k = `${f.tweak}|${f.op}|${String(f.error).slice(0, 120)}`;
    const x = g.get(k) || { tweak: f.tweak, op: f.op, error: f.error, n: 0, ids: new Set(), builds: new Set(), last: "" };
    x.n++; x.ids.add(f.id); if (f.build) x.builds.add(f.build); if (f.t > x.last) x.last = f.t;
    g.set(k, x);
  }
  return [...g.values()].sort((a, b) => b.ids.size - a.ids.size || b.n - a.n);
}

function page(s, fallos, test, deleted) {
  const enough = (n) => n >= MIN_N;
  const profRows = Object.entries(s.byProfile).sort((a, b) => b[1].length - a[1].length).map(([p, es]) => `
    <tr><td>${esc(p)}</td><td>${es.length}</td><td>${enough(es.length) ? pct(median(es.map((e) => e.idx))) : '<span class="m">pocos datos</span>'}</td>
    <td>${enough(es.filter((e) => e.fps != null).length) ? pct(median(es.filter((e) => e.fps != null).map((e) => e.fps))) : '<span class="m">pocos datos</span>'}</td></tr>`).join("");
  const twRows = s.byTweak.map((x) => `
    <tr><td><code>${esc(x.t)}</code></td><td>${x.ny}</td><td>${x.nn}</td>
    <td>${enough(x.ny) && enough(x.nn) ? `<b class="${x.diff >= 0 ? "up" : "down"}">${pct(x.diff)}</b>` : '<span class="m">pocos datos</span>'}</td></tr>`).join("");
  const fRows = fallos.slice(0, 100).map((f) => `
    <tr><td><code>${esc(f.tweak)}</code></td><td>${f.op === "apply" ? "aplicar" : "revertir"}</td><td>${f.ids.size}</td><td>${f.n}</td>
    <td>${esc([...f.builds].sort().join(", "))}</td><td class="err">${esc(f.error)}</td><td>${esc(f.last.slice(0, 10))}</td></tr>`).join("");
  return `<!doctype html><html lang="es"><head><meta charset="utf-8"><meta name="robots" content="noindex">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Optimaizer · panel${test ? " (pruebas)" : ""}</title>
<style>
body{font:14px/1.5 system-ui,Segoe UI,sans-serif;background:#0b1220;color:#dbe4f3;margin:0;padding:28px;max-width:1200px}
h1{font-size:22px;margin:0 0 4px}h2{font-size:16px;margin:28px 0 8px;color:#fff}.m{color:#8796ad}
.cards{display:flex;gap:12px;flex-wrap:wrap;margin:16px 0}.card{background:#121c2f;border:1px solid #22304a;border-radius:10px;padding:12px 16px;min-width:150px}
.card b{display:block;font-size:22px;color:#fff}table{border-collapse:collapse;width:100%;background:#121c2f;border-radius:10px;overflow:hidden}
th,td{padding:7px 10px;border-bottom:1px solid #1d2940;text-align:left;vertical-align:top}th{color:#8796ad;font-weight:600;background:#0f1828}
.up{color:#4ade80}.down{color:#fb923c}.err{font-family:Consolas,monospace;font-size:12px;color:#c7d2e4;max-width:480px}
.note{background:#121c2f;border-left:3px solid #3b82f6;padding:10px 14px;border-radius:6px;color:#b8c4d8}
button{background:#b91c1c;color:#fff;border:0;border-radius:6px;padding:8px 14px;cursor:pointer}
</style></head><body>
<h1>Optimaizer · resultados compartidos${test ? " · <span class='down'>ENVÍOS DE PRUEBA</span>" : ""}</h1>
<div class="m">Datos anónimos de quienes aceptaron compartirlos. Se generó el ${esc(new Date().toISOString().slice(0, 16).replace("T", " "))} UTC.</div>
${deleted != null ? `<p class="note">Borrados ${deleted} envíos de prueba.</p>` : ""}
${s.truncated ? `<p class="note">Se muestran los ${MAX_BLOBS} envíos más recientes de ${s.truncated}.</p>` : ""}
<div class="cards">
  <div class="card"><b>${s.installs}</b>instalaciones con datos</div>
  <div class="card"><b>${s.afters.length}</b>con antes y después</div>
  <div class="card"><b>${enough(s.afters.length) ? pct(median(s.afters.map((e) => e.idx))) : "—"}</b>mejora mediana del índice</div>
  <div class="card"><b>${s.withList}</b>con lista de ajustes</div>
  <div class="card"><b>${fallos.reduce((n, f) => n + f.n, 0)}</b>informes de fallo</div>
</div>
<p class="note">Con menos de ${MIN_N} equipos no se muestra ninguna cifra: con tan pocos datos, la media engaña.
La tabla por ajuste compara equipos que lo aplicaron con equipos que no. Es una correlación, no una prueba: los ajustes
suelen ir juntos en los perfiles, así que mira la columna de cuántos equipos hay detrás antes de decidir nada.</p>
<h2>Por perfil</h2>
<table><tr><th>Perfil</th><th>Equipos</th><th>Índice (mediana)</th><th>FPS (mediana)</th></tr>${profRows || '<tr><td colspan="4" class="m">Sin datos todavía.</td></tr>'}</table>
<h2>Por ajuste</h2>
<table><tr><th>Ajuste</th><th>Lo aplicaron</th><th>No lo aplicaron</th><th>Diferencia de índice (mediana)</th></tr>${twRows || '<tr><td colspan="4" class="m">Sin datos todavía: la lista de ajustes llega desde la versión con el permiso nuevo.</td></tr>'}</table>
<h2>Fallos más repetidos</h2>
<table><tr><th>Ajuste</th><th>Al</th><th>Equipos</th><th>Veces</th><th>Windows</th><th>Error</th><th>Último</th></tr>${fRows || '<tr><td colspan="7" class="m">Ningún fallo reportado.</td></tr>'}</table>
${test ? `<h2>Limpiar</h2><form method="post" action="?pruebas=1&borrar=1" onsubmit="return confirm('¿Borrar todos los envíos de prueba?')"><button>Borrar los envíos de prueba</button></form>` : ""}
</body></html>`;
}

function sameOrigin(req) {
  const host = String(req.headers.host || "").toLowerCase();
  const src = req.headers.origin || req.headers.referer;
  if (!host || !src) return false;
  try {
    return new URL(src).host.toLowerCase() === host;
  } catch {
    return false;
  }
}

module.exports = async (req, res) => {
  const ok = authorized(req);
  if (ok === null) return res.status(503).send("Panel no configurado.");
  if (!ok) {
    if (limited(authHits, req, 20)) return res.status(429).send("Demasiados intentos.");
    res.setHeader("WWW-Authenticate", 'Basic realm="Optimaizer", charset="UTF-8"');
    return res.status(401).send("Contraseña necesaria.");
  }
  res.setHeader("Cache-Control", "no-store");
  res.setHeader("X-Frame-Options", "DENY");
  res.setHeader("X-Content-Type-Options", "nosniff");
  res.setHeader("Referrer-Policy", "no-referrer");
  res.setHeader("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'");
  const test = req.query?.pruebas === "1";
  const base = test ? "pruebas/" : "";
  try {
    let deleted;
    if (req.method === "POST" && test && req.query?.borrar === "1") {
      if (!sameOrigin(req)) return res.status(403).send("Origen no permitido.");
      const all = await listAll("pruebas/");
      for (let i = 0; i < all.length; i += 500) await del(all.slice(i, i + 500).map((b) => b.url));
      deleted = all.length;
    } else if (req.method !== "GET") {
      return res.status(405).send("Método no permitido.");
    }
    // El almacén lista por nombre (los días más antiguos primero): se recorre entero y se leen los más nuevos.
    const [envioBlobs, falloBlobs] = await Promise.all([listAll(`${base}envios/`), listAll(`${base}fallos/`)]);
    const [envios, fallos] = await Promise.all([readAll(envioBlobs), readAll(falloBlobs)]);
    const s = summarize(envios);
    s.truncated = envioBlobs.length > MAX_BLOBS ? envioBlobs.length : 0;
    res.setHeader("Content-Type", "text/html; charset=utf-8");
    return res.status(200).send(page(s, groupFallos(fallos), test, deleted));
  } catch (e) {
    console.error("panel", e?.message);
    return res.status(500).send("No se pudo leer el almacén.");
  }
};

module.exports._internals = { summarize, groupFallos, page, median };
