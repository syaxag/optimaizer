// Optimaizer · recibe un informe cuando un ajuste falla al aplicarse o revertirse (solo de quien aceptó
// compartirlo en la app) y lo guarda en el almacén privado para verlo en el panel. No avisa en Discord:
// los fallos se revisan juntos en el panel.

const { put } = require("@vercel/blob");
const { APP_KEY, clean, TWEAK_ID, limited, readBody, blobPath, isTest } = require("../lib/comun");

const hits = new Map();

module.exports = async (req, res) => {
  if (req.method !== "POST") return res.status(405).json({ error: "method" });
  if (req.headers["x-optimaizer-key"] !== APP_KEY) return res.status(403).json({ error: "key" });
  if (limited(hits, req, 30)) return res.status(429).json({ error: "rate" });

  const body = readBody(req, 3_000);
  if (!body) return res.status(400).json({ error: "body" });
  const { id, tweak, op } = body;
  if (!/^[a-z0-9]{8,16}$/.test(String(id)) || !TWEAK_ID.test(String(tweak)) || !["apply", "revert"].includes(op))
    return res.status(400).json({ error: "fields" });
  // Solo para el panel privado (que escapa el HTML): se conservan \ y _ de las rutas, se quitan enlaces y saltos.
  const error = String(body.error ?? "").replace(/https?:\/\/\S*/gi, "").replace(/[\u0000-\u001f\u007f]+/g, " ")
    .replace(/\s+/g, " ").trim().slice(0, 400);
  if (!error) return res.status(400).json({ error: "fields" });

  const record = {
    t: new Date().toISOString(), id: String(id), tweak: String(tweak), op, error,
    build: Number(body.build) || null, version: clean(body.version, 12), admin: body.admin === true,
  };
  try {
    await put(blobPath("fallos", `${tweak}-${op}`, isTest(req)), JSON.stringify(record), {
      access: "private", contentType: "application/json", addRandomSuffix: true,
    });
  } catch (e) {
    console.error("blob", e?.message);
    return res.status(502).json({ error: "storage" });
  }
  return res.status(200).json({ ok: true, prueba: isTest(req) || undefined });
};
