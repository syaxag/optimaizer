"use strict";
const BENCH_ROWS = [
  ["fps_avg", T("FPS · prueba de render"), "FPS", "high", 0],
  ["fps_low", T("FPS · 1% más bajos"), "FPS", "high", 0],
  ["boot_s", T("Arranque de Windows"), "s", "low", 1],
  ["stall_p99", T("Cortes del procesador (p99)"), "µs", "low", 0],
  ["stalls_s", T("Cortes de más de 0,1 ms"), "/s", "low", 1],
  ["idle_cpu", T("CPU en reposo"), "%", "low", 1],
  ["processes", T("Procesos abiertos"), "", "low", 0],
  ["services", T("Servicios en marcha"), "", "low", 0],
  ["startup", T("Apps al iniciar Windows"), "", "low", 0],
  ["ram_used", T("RAM ocupada"), "GB", "low", 1],
  ["cpu_single", T("CPU · un núcleo"), "pts", "high", 0],
  ["cpu_multi", T("CPU · todos los núcleos"), "pts", "high", 0],
  ["mem_bw", T("Memoria · velocidad"), "GB/s", "high", 1],
  ["mem_lat", T("Memoria · latencia"), "ns", "low", 1],
];
// Métricas que suelen valer 0: se suaviza para que 0 → 1 no cuente como "infinitamente mejor".
const BENCH_FLOOR = { idle_cpu: 1, stalls_s: 1, stall_p99: 20 };
// Margen de ruido: por debajo, el cambio se muestra como "≈". Los FPS varían algo entre pasadas aunque no cambie nada.
const BENCH_NOISE = { fps_avg: 0.04, fps_low: 0.08 };
const noiseOf = (k) => BENCH_NOISE[k] ?? 0.02;
/** Diferencia real en % (−37% = bajó un 37%). */
const benchDelta = (b, a) => (b == null || a == null || b === 0 ? null : (a - b) / b);
const fmtNum = (v, d) => v == null ? "—" : Number(v).toLocaleString(LOCALE, { minimumFractionDigits: d, maximumFractionDigits: d });

/** Mediana de hasta tres pasadas recientes del mismo juego y contexto. No mezcla escenas sin etiquetar. */
function fpsMedianSummary(records, limit = 3) {
  if (!Array.isArray(records) || !Number.isInteger(limit) || limit < 2) return null;
  const last = records.at(-1);
  if (!last || typeof last.context !== "string" || !last.context.trim()) return { count: 0, context: "", reason: "missing-context" };
  const key = last.context.trim().normalize("NFKC").toLowerCase();
  const same = records.filter((r) => r && typeof r.context === "string" && r.context.trim().normalize("NFKC").toLowerCase() === key).slice(-limit);
  if (same.length < 2) return { count: same.length, context: last.context.trim(), reason: "more-runs-needed" };
  const median = (field) => {
    const values = same.map((r) => Number(r[field])).filter((n) => Number.isFinite(n) && n > 0).sort((a, b) => a - b);
    if (values.length < 2) return null;
    const mid = Math.floor(values.length / 2);
    return values.length % 2 ? values[mid] : (values[mid - 1] + values[mid]) / 2;
  };
  return {
    count: same.length,
    context: last.context.trim(),
    avg_fps: median("avg_fps"),
    low1_fps: median("low1_fps"),
    frametime_p95_ms: median("frametime_p95_ms"),
  };
}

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

