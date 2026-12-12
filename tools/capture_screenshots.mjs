// Captura las 9 imágenes de docs/screenshots/ desde la vista previa de ui/ usando Microsoft Edge headless (CDP).
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const [, , outDir, edge, profile] = process.argv;
const version = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")).version;
const port = 9334;
const proc = spawn(
  edge,
  [
    "--headless=new",
    `--remote-debugging-port=${port}`,
    `--user-data-dir=${profile}`,
    "--window-size=1240,800",
    "--hide-scrollbars",
    "--force-device-scale-factor=1",
    "about:blank",
  ],
  { stdio: "ignore" }
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let targets;
for (let i = 0; i < 40; i++) {
  try {
    targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    if (targets.some((t) => t.type === "page")) break;
  } catch {}
  await sleep(250);
}
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pending = new Map();
ws.addEventListener("message", (m) => {
  const d = JSON.parse(m.data);
  if (d.id && pending.has(d.id)) {
    pending.get(d.id)(d);
    pending.delete(d.id);
  }
});
const send = (method, params = {}) =>
  new Promise((r) => {
    const i = ++id;
    pending.set(i, r);
    ws.send(JSON.stringify({ id: i, method, params }));
  });
const js = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true })).result;

await send("Emulation.setDeviceMetricsOverride", { width: 1240, height: 800, deviceScaleFactor: 1, mobile: false });
await send("Page.enable");
await send("Page.addScriptToEvaluateOnNewDocument", {
  source: "try { localStorage.setItem('optimaizer.tour', 'done'); } catch {}",
});
await send("Page.navigate", { url: "http://localhost:5174/ui/index.html?shots=" + Date.now() });
await sleep(4500);

await js(`
  document.querySelectorAll('.modal-bg, .tour').forEach(m => m.remove());
  if (typeof state !== 'undefined' && state.sys) {
    state.version = ${JSON.stringify(version)};
    state.sys.rebar = { gpu: 'NVIDIA GeForce RTX 3060', supported: true, enabled: true, bar_mb: 12288, vram_mb: 12288 };
    if (typeof renderPanel === 'function') renderPanel();
    if (typeof renderFoot === 'function') renderFoot();
  }
`);

const clean = "document.querySelectorAll('.modal-bg, .tour').forEach(m=>m.remove());";
const shots = [
  ["panel", "go('panel')", 1200],
  ["perfiles", "go('perfiles')", 1200],
  ["modo-partida", "go('juego')", 2000],
  ["limpieza", "go('limpieza')", 2200],
  ["drivers", "go('drivers')", 2200],
  ["bios", "state.bios = null; go('bios'); setTimeout(()=>{ if(state.bios){ state.bios.rebar={ gpu:'NVIDIA GeForce RTX 5060 Ti', supported:true, enabled:true, bar_mb:16384, vram_mb:16384 }; loadBios(); } }, 600);", 2200],
  ["herramientas", "go('herramientas')", 1800],
  ["resultado", "go('herramientas'); setTimeout(()=>document.querySelector('[data-tool]')?.click(), 800)", 3200],
  ["rycerz", "go('rycerz')", 1800],
];

for (const [name, code, wait] of shots) {
  await js(clean + code);
  await sleep(wait);
  if (name !== "resultado") await js(clean);
  else await js("document.querySelectorAll('.tour').forEach(m=>m.remove());");
  const r = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(`${outDir}/${name}.png`, Buffer.from(r.result.data, "base64"));
  console.log("saved", name);
}
ws.close();
proc.kill();
process.exit(0);
