// Piezas compartidas por las funciones del servidor de Optimaizer.

const APP_KEY = "optimaizer-bench-v1";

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

/** Texto seguro para Discord y para guardar: sin enlaces, sin formato, sin menciones. */
const clean = (v, n = 80) =>
  String(v ?? "").replace(/https?:\/\/\S*/gi, "").replace(/[`@<>*_~|\\[\]]/g, "").replace(/\s+/g, " ").trim().slice(0, n);

/** Identificador de ajuste del catálogo (p. ej. "mouse_accel_off"). */
const TWEAK_ID = /^[a-z0-9_]{2,40}$/;
const INSTALL_ID = /^[a-z0-9]{8,16}$/;
const isId = (v) => typeof v === "string" && INSTALL_ID.test(v);
const isTweakId = (v) => typeof v === "string" && TWEAK_ID.test(v);
const intIn = (v, lo, hi) => {
  const n = typeof v === "number" ? v : Number(v);
  return Number.isFinite(n) && n >= lo && n <= hi ? Math.round(n) : null;
};

function validResult(r) {
  if (!r || typeof r !== "object" || Array.isArray(r)) return false;
  for (const [k, [, , , lo, hi]] of Object.entries(METRICS)) {
    const v = r[k];
    if (v == null && (k === "boot_s" || k === "fps_avg" || k === "fps_low")) continue; // opcionales
    if (typeof v !== "number" || !Number.isFinite(v) || v < lo || v > hi) return false;
  }
  return true;
}

/** Índice global antes → después (100 = igual). Media geométrica de las mejoras, acotadas a ×0,5…×2. */
function index(before, after) {
  const floor = { idle_cpu: 1, stall_p99: 20 };
  const rs = Object.entries(METRICS).filter(([k]) => k !== "stalls_s").map(([k, [, , dir]]) => {
    const f = floor[k] || 0, x = before[k], y = after[k];
    if (x == null || y == null || x + f <= 0 || y + f <= 0) return null;
    const r = dir === "low" ? (x + f) / (y + f) : (y + f) / (x + f);
    const noise = { fps_avg: 0.04, fps_low: 0.08 }[k] ?? 0.02;
    return Math.min(2, Math.max(0.5, Math.abs(r - 1) > noise ? r : 1));
  }).filter((r) => r != null);
  return rs.length ? 100 * Math.exp(rs.reduce((s, r) => s + Math.log(r), 0) / rs.length) : null;
}

/** Límite de envíos por IP y hora (mejor esfuerzo: cada instancia lleva su cuenta). */
function limited(hits, req, max) {
  const ip = String(req.headers["x-real-ip"] || req.headers["x-forwarded-for"] || "").split(",")[0].trim() || "?";
  const now = Date.now();
  if (hits.size > 500) for (const [k, v] of hits) if (!v.some((t) => now - t < 3600_000)) hits.delete(k);
  const list = (hits.get(ip) || []).filter((t) => now - t < 3600_000);
  if (list.length >= max) return true;
  list.push(now);
  hits.set(ip, list);
  return false;
}

/** Cuerpo JSON de la petición, o null si falta o está mal formado. */
function readBody(req, maxLen) {
  let body;
  try { body = req.body; } catch { return null; }
  if (typeof body === "string") { try { body = JSON.parse(body); } catch { return null; } }
  if (!body || typeof body !== "object" || Array.isArray(body) || JSON.stringify(body).length > maxLen) return null;
  return body;
}

/** Ruta de guardado: carpeta por día y, si es un envío de prueba, todo bajo "pruebas/". */
function blobPath(folder, name, test) {
  const day = new Date().toISOString().slice(0, 10);
  return `${test ? "pruebas/" : ""}${folder}/${day}/${name}.json`;
}

const isTest = (req) => req.headers["x-optimaizer-prueba"] === "1";

module.exports = { APP_KEY, METRICS, clean, TWEAK_ID, INSTALL_ID, isId, isTweakId, intIn, validResult, index, limited, readBody, blobPath, isTest };
