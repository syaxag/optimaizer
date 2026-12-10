// Optimaizer · recibe los resultados de la prueba antes/después (solo de quien dio permiso en la app)
// y los publica en el canal privado del equipo en Discord. La URL del webhook vive en la variable
// de entorno DISCORD_WEBHOOK_URL: nunca está en la app.

const APP_KEY = "optimaizer-bench-v1";
const MAX_BODY = 12_000;
const hits = new Map(); // límite de envíos por IP (mejor esfuerzo: cada instancia lleva su cuenta)

const METRICS = {
  fps_avg: ["FPS · media (prueba de render)", "FPS", "high", 0, 100000],
  fps_low: ["FPS · 1% más bajos", "FPS", "high", 0, 100000],
  boot_s: ["Arranque de Windows", "s", "low", 0, 600],
  stall_p99: ["Cortes del procesador (p99)", "µs", "low", 0, 100000],
  stalls_s: ["Cortes > 0,1 ms", "/s", "low", 0, 100000],
  idle_cpu: ["CPU en reposo", "%", "low", 0, 100],
  processes: ["Procesos", "", "low", 0, 5000],
  services: ["Servicios", "", "low", 0, 2000],
  startup: ["Apps al iniciar", "", "low", 0, 500],
  ram_used: ["RAM ocupada", "GB", "low", 0, 2048],
  cpu_single: ["CPU · 1 núcleo", "pts", "high", 0, 1e6],
  cpu_multi: ["CPU · todos", "pts", "high", 0, 1e8],
  mem_bw: ["Memoria · velocidad", "GB/s", "high", 0, 10000],
  mem_lat: ["Memoria · latencia", "ns", "low", 0, 100000],
};

const clean = (v, n = 80) => String(v ?? "").replace(/https?:\/\/\S*/gi, "").replace(/[`@<>*_~|\\[\]]/g, "").replace(/\s+/g, " ").trim().slice(0, n);

function validResult(r) {
  if (!r || typeof r !== "object") return false;
  for (const [k, [, , , lo, hi]] of Object.entries(METRICS)) {
    const v = r[k];
    if (v == null && (k === "boot_s" || k === "fps_avg" || k === "fps_low")) continue; // opcionales
    if (typeof v !== "number" || !Number.isFinite(v) || v < lo || v > hi) return false;
  }
  return true;
}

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

function index(before, after) {
  const floor = { idle_cpu: 1, stall_p99: 20 };
  const rs = Object.entries(METRICS).filter(([k]) => k !== "stalls_s").map(([k, [, , dir]]) => {
    const f = floor[k] || 0, x = before[k], y = after[k];
    if (x == null || y == null || x + f <= 0 || y + f <= 0) return null;
    const r = dir === "low" ? (x + f) / (y + f) : (y + f) / (x + f);
    return Math.min(2, Math.max(0.5, r));
  }).filter((r) => r != null);
  return rs.length ? 100 * Math.exp(rs.reduce((s, r) => s + Math.log(r), 0) / rs.length) : null;
}

module.exports = async (req, res) => {
  if (req.method !== "POST") return res.status(405).json({ error: "method" });
  if (req.headers["x-optimaizer-key"] !== APP_KEY) return res.status(403).json({ error: "key" });
  const webhook = process.env.DISCORD_WEBHOOK_URL;
  if (!webhook) return res.status(503).json({ error: "not configured" });

  const ip = String(req.headers["x-forwarded-for"] || "").split(",")[0].trim() || "?";
  const now = Date.now();
  // Limpieza: las IP sin envíos en la última hora se olvidan.
  if (hits.size > 500) for (const [k, v] of hits) if (!v.some((t) => now - t < 3600_000)) hits.delete(k);
  const list = (hits.get(ip) || []).filter((t) => now - t < 3600_000);
  if (list.length >= 6) return res.status(429).json({ error: "rate" });
  list.push(now);
  hits.set(ip, list);

  let body;
  try { body = req.body; } catch { body = null; } // JSON mal formado
  if (typeof body === "string") { try { body = JSON.parse(body); } catch { body = null; } }
  if (!body || JSON.stringify(body).length > MAX_BODY) return res.status(400).json({ error: "body" });
  const { kind, id, result, before, profile } = body;
  const hw = body.hw && typeof body.hw === "object" ? body.hw : {};
  if (!["before", "after"].includes(kind) || !/^[a-z0-9]{8,16}$/.test(String(id))) return res.status(400).json({ error: "fields" });
  if (!validResult(result) || (kind === "after" && !validResult(before))) return res.status(400).json({ error: "result" });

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
    return res.status(502).json({ error: "discord" });
  }
  if (!r.ok) return res.status(502).json({ error: "discord", status: r.status });
  return res.status(200).json({ ok: true });
};
