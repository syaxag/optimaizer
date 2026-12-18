// Optimaizer · recibe los resultados de la prueba antes/después (solo de quien dio permiso en la app),
// los guarda en el almacén privado de Vercel Blob para analizarlos en el panel y los publica en el
// canal privado del equipo en Discord. La URL del webhook vive en la variable de entorno
// DISCORD_WEBHOOK_URL y la clave del almacén en BLOB_READ_WRITE_TOKEN: nunca están en la app.

const { put, list } = require("@vercel/blob");
const { APP_KEY, METRICS, clean, isId, isTweakId, intIn, validResult, index, limited, readBody, blobPath, isTest } = require("../lib/comun");

const MAX_BODY = 14_000;
const hits = new Map();

const fmt = (v, unit) => (v == null ? "—" : `${Number(v).toLocaleString("es", { maximumFractionDigits: v >= 100 ? 0 : 1 })}${unit ? " " + unit : ""}`);

function rows(after, before) {
  return Object.entries(METRICS).map(([k, [name, unit, dir]]) => {
    const a = after[k], b = before?.[k];
    if (a == null && b == null) return null;
    if (!before) return `**${name}:** ${fmt(a, unit)}`;
    let change = "";
    if (a != null && b) {
      const d = (a - b) / b;
      const nz = { fps_avg: 0.04, fps_low: 0.08 }[k] ?? 0.02; // margen de ruido
      const better = dir === "low" ? d < -nz : d > nz;
      const worse = dir === "low" ? d > nz : d < -nz;
      change = Math.abs(d) <= nz ? " ≈" : ` ${better ? "🟢" : worse ? "🟠" : ""} ${d > 0 ? "+" : "−"}${Math.abs(d * 100).toFixed(0)}%`;
    }
    return `**${name}:** ${fmt(b, unit)} → ${fmt(a, unit)}${change}`;
  }).filter(Boolean).join("\n");
}

/** Solo los números de las métricas conocidas: no se guarda nada que la app no deba mandar. */
const pick = (r) => r && Object.fromEntries(
  Object.keys(METRICS).filter((k) => typeof r[k] === "number").map((k) => [k, r[k]])
    .concat([["version", clean(r.version, 12)], ["applied", intIn(r.applied, 0, 500) ?? 0], ["power_plan", clean(r.power_plan, 30)], ["fps_ver", intIn(r.fps_ver, 1, 1000)]]),
);

module.exports = async (req, res) => {
  if (req.method !== "POST") return res.status(405).json({ error: "method" });
  if (req.headers["x-optimaizer-key"] !== APP_KEY) return res.status(403).json({ error: "key" });
  const webhook = process.env.DISCORD_WEBHOOK_URL;
  if (!webhook) return res.status(503).json({ error: "not configured" });
  if (limited(hits, req, 6)) return res.status(429).json({ error: "rate" });

  const body = readBody(req, MAX_BODY);
  if (!body) return res.status(400).json({ error: "body" });
  const { kind, id, result, before, profile } = body;
  const hw = body.hw && typeof body.hw === "object" && !Array.isArray(body.hw) ? body.hw : {};
  if (!["before", "after"].includes(kind) || !isId(id)) return res.status(400).json({ error: "fields" });
  if (!validResult(result) || (kind === "after" && !validResult(before))) return res.status(400).json({ error: "result" });
  // Lista de ajustes aplicados: solo la mandan quienes aceptaron el permiso nuevo.
  if (body.tweaks != null && (!Array.isArray(body.tweaks) || body.tweaks.length > 150 || !body.tweaks.every(isTweakId)))
    return res.status(400).json({ error: "tweaks" });
  const test = isTest(req);

  // ¿Ya mandó hoy esta instalación un resultado de este tipo? Entonces se guarda, pero Discord no se repite.
  // Así una instalación que repite la prueba (o un cliente que reintenta) no llena el canal.
  let repeat = false;
  try {
    const seen = await list({ prefix: blobPath("envios", `${kind}-${id}`, test).replace(/\.json$/, "-"), limit: 1 }); // "-" antes del sufijo aleatorio: un id no casa con otro más largo
    repeat = seen.blobs.length > 0;
  } catch { /* si no se puede comprobar, se avisa como siempre */ }

  // 1) Guardar para el panel. Si el almacén falla, el aviso a Discord sale igual.
  let stored = false;
  try {
    const record = {
      t: new Date().toISOString(), kind, id: String(id), profile: clean(profile, 20) || null,
      hw: {
        cpu: clean(hw.cpu), gpu: clean(hw.gpu), cores: intIn(hw.cores, 1, 512), threads: intIn(hw.threads, 1, 1024),
        ram_gb: intIn(hw.ram_gb, 1, 8192), ram_speed: intIn(hw.ram_speed, 100, 30000), os: clean(hw.os, 40),
        build: intIn(hw.build, 1000, 100000), laptop: hw.laptop === true, disk: clean(hw.disk, 10),
      },
      result: pick(result), before: kind === "after" ? pick(before) : null,
      tweaks: Array.isArray(body.tweaks) ? body.tweaks.map(String) : null,
    };
    await put(blobPath("envios", `${kind}-${id}`, test), JSON.stringify(record), {
      access: "private", contentType: "application/json", addRandomSuffix: true,
    });
    stored = true;
  } catch (e) {
    console.error("blob", e?.message);
  }
  if (test) return res.status(200).json({ ok: true, stored, prueba: true, repetido: repeat || undefined });
  if (repeat && stored) return res.status(200).json({ ok: true, stored, repetido: true });

  // 2) Aviso en Discord.
  const ramGb = Number(hw.ram_gb) > 0 && Number(hw.ram_gb) < 4096 ? `${Math.round(hw.ram_gb)} GB` : "?";
  const hardware = [
    `**CPU:** ${clean(hw.cpu) || "?"} (${Number(hw.cores) || "?"}c/${Number(hw.threads) || "?"}t)`,
    `**GPU:** ${clean(hw.gpu) || "?"}`,
    `**RAM:** ${ramGb}${Number(hw.ram_speed) ? ` · ${Number(hw.ram_speed)} MT/s` : ""}`,
    `**Windows:** ${clean(hw.os, 40) || "?"} (${Number(hw.build) || "?"})${hw.laptop === true ? " · portátil" : ""}`,
  ].join("\n");

  const idx = kind === "after" ? index(before, result) : null;
  const embed = {
    title: kind === "after"
      ? `✅ Después de optimizar · Índice ${idx != null ? idx.toFixed(0) : "?"} (${idx >= 100 ? "+" : ""}${idx != null ? (idx - 100).toFixed(1) : "?"}%)`
      : "🧪 Antes de optimizar",
    color: kind === "after" ? 0x802eff : 0x061a38,
    fields: [
      { name: "Equipo", value: hardware.slice(0, 1024) },
      { name: kind === "after" ? "Antes → después" : "Mediciones", value: rows(result, kind === "after" ? before : null).slice(0, 1024) },
    ],
    footer: { text: `Instalación ${clean(id, 16)} · v${clean(result.version, 12)}${profile ? ` · perfil ${clean(profile, 20)}` : ""} · ${Number(result.applied) || 0} ajustes · ${clean(result.power_plan, 30)}` },
    timestamp: new Date().toISOString(),
  };

  let r;
  try {
    r = await fetch(webhook, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ username: "Optimaizer · Benchmarks", embeds: [embed], allowed_mentions: { parse: [] } }),
      signal: AbortSignal.timeout(8000),
    });
  } catch {
    return res.status(stored ? 200 : 502).json({ ok: stored, error: "discord" });
  }
  if (!r.ok && !stored) return res.status(502).json({ error: "discord", status: r.status });
  return res.status(200).json({ ok: true, stored });
};
