"use strict";
// «En tu PC»: qué tal le sienta cada ajuste a este equipo concreto, con su motivo.
// Las reglas y sus fuentes están en docs/REGLAS-EN-TU-PC.md. Sin evidencia de que un ajuste dependa del hardware,
// no hay regla: la app dice «Efecto parecido en cualquier PC» en vez de inventar diferencias.
// Archivo independiente para poder probarlo con PCs inventados (tools/test_fit.js).

// En la app T() viene de i18n.js; en las pruebas con node se queda el español.
if (typeof T === "undefined") var T = (s, v) => s.replace(/\{(\w+)\}/g, (m, k) => (v && k in v ? v[k] : m));

const FIT_LABEL = {
  good: T("Te conviene"),
  low: T("Poco efecto en tu PC"),
  bad: T("No te conviene"),
  na: T("No aplica"),
  same: T("Efecto parecido en cualquier PC"),
};

const GB = 1024 ** 3;

/** Gráficas del equipo: cuáles son dedicadas y la serie de las NVIDIA (10 = GTX 10xx, 40 = RTX 40xx…). */
function gpuInfo(sys) {
  const names = (sys?.gpus || []).map(String);
  // «Radeon(TM) RX 6600M», «Radeon (TM) RX 480», «Radeon R9 200», «Radeon VII» también son dedicadas.
  const dedicated = names.filter((n) => /nvidia|geforce|quadro|radeon.*\b(rx|pro|r[579]|vii)\b|\barc\b.*\b[ab]\d{3}/i.test(n));
  let nvidia = null;
  for (const n of names) {
    const m = n.match(/\b(?:RTX|GTX|GT)\s*(\d{3,4})/i);
    if (!m) continue;
    const d = m[1];
    // 4 cifras: las dos primeras son la serie (RTX 4070 → 40, GTX 1060 → 10). 3 cifras: la primera (GTX 970 → 9).
    const series = d.length === 4 ? +d.slice(0, 2) : +d[0];
    nvidia = { name: n.replace(/^NVIDIA\s+/i, ""), series, rtx: /RTX/i.test(m[0]) };
    break;
  }
  return { names, dedicated, integratedOnly: names.length > 0 && dedicated.length === 0, nvidia };
}

/** Ryzen con caché 3D en dos chiplets: aparcan medio procesador al jugar, guiados por el Modo Juego. */
function isDualCcdX3d(sys) {
  return /ryzen\s*9\s*\d{4}h?x3d/i.test(sys?.cpu || "");
}

/** Intel Core Ultra: el planificador de núcleos P y E está ajustado sobre el plan Equilibrado. */
function isCoreUltra(sys) {
  return /core\s*(?:\(tm\)\s*)?ultra/i.test(sys?.cpu || "");
}

/** Procesadores híbridos de Intel (núcleos P + E: 12.ª–14.ª gen con E-cores y Core Ultra): necesitan EcoQoS activo. */
function isIntelHybrid(sys) {
  const cpu = sys?.cpu || "";
  return isCoreUltra(sys) || /i[79]-1[234]\d{3}|i5-1[34]\d{3}|i5-12(?:600k|[4-9]\d{2}[hpu])/i.test(cpu);
}

const ramGb = (sys) => (sys?.ram_total || 0) / GB;
const fmtGb = (b) => `${(b / GB).toFixed(b >= 10 * GB ? 0 : 1)} GB`;
const listNames = (a) => (a.length === 1 ? a[0] : T("{a} y {b}", { a: a.slice(0, -1).join(", "), b: a[a.length - 1] }));

/** Veredicto de un ajuste en este PC: { v: good|low|bad|na|same, why }. */
function tweakFit(t, sys) {
  const same = { v: "same", why: "" };
  if (!sys) return same;
  const r = (v, why) => ({ v, why });
  const lowRam = sys.ram_total && ramGb(sys) <= 8.5;
  switch (t.id) {
    case "hvci_off":
      if (sys.hvci_running === false) return r("na", T("La Integridad de memoria ya está desactivada en tu PC."));
      if (sys.vanguard) return r("bad", T("Tienes Riot Vanguard (Valorant): puede exigir la Integridad de memoria, y Valorant no abriría sin ella."));
      if (sys.mbec === false)
        return r("good", T("Tu procesador no tiene MBEC/GMET: Windows emula la Integridad de memoria y te cuesta más FPS que en un PC nuevo."));
      return same;
    case "vmp_off":
      if (sys.virt?.length) return r("bad", T("Usas {list}: dejaría de funcionar.", { list: listNames(sys.virt) }));
      if (sys.hvci_running === true)
        return r("low", T("Mientras la Integridad de memoria esté activa, el hipervisor sigue en marcha y apenas ganas."));
      return same;
    case "hags_on": {
      if (sys.hags === 2) return r("na", T("HAGS ya está activado en tu PC."));
      const g = gpuInfo(sys).nvidia;
      if (g?.rtx && g.series >= 40) return r("good", T("Tu {gpu} puede usar DLSS Frame Generation, y sin HAGS no funciona.", { gpu: g.name }));
      if (g && !g.rtx && g.series <= 10)
        return r("low", T("En gráficas como tu {gpu} HAGS no ayuda y a veces rinde un poco peor.", { gpu: g.name }));
      return same;
    }
    case "power_ultimate":
      if (isDualCcdX3d(sys))
        return r("bad", T("Tu procesador necesita el plan Equilibrado para aparcar la mitad de sus núcleos al jugar y usar la caché 3D: con este plan pierdes FPS."));
      if (isCoreUltra(sys))
        return r("bad", T("Tu Intel Core Ultra coordina mejor sus núcleos P y E con el plan Equilibrado."));
      return same;
    case "core_parking_off":
      if (isDualCcdX3d(sys))
        return r("bad", T("Tu procesador aparca a propósito la mitad de sus núcleos al jugar para usar la caché 3D: desactivarlo te quita FPS."));
      if (isCoreUltra(sys))
        return r("bad", T("En Intel Core Ultra Windows coordina los núcleos P y E con el aparcamiento activo: desactivarlo puede bajar los FPS."));
      return same;
    case "power_throttling_off":
      if (isIntelHybrid(sys))
        return r("bad", T("Tu procesador Intel mezcla núcleos rápidos (P) y de eficiencia (E): desactivar EcoQoS lleva tareas de fondo a los núcleos del juego y da tirones."));
      return same;
    case "game_mode_on":
      if (isDualCcdX3d(sys))
        return r("good", T("El driver de AMD usa el Modo Juego para saber cuándo juegas y llevar el juego a los núcleos con caché 3D."));
      return same;
    case "svchost_split":
      if (!sys.ram_total) return same;
      if (ramGb(sys) < 3.5) return r("na", T("Con tu RAM, Windows ya agrupa los svchost."));
      return r("low", T("Con {ram} de RAM baja el número de procesos, pero apenas cambia el rendimiento.", { ram: fmtGb(sys.ram_total) }));
    case "hibernation_off": {
      if (sys.hiberfil === 0) return r("na", T("La hibernación ya está apagada en tu PC."));
      const freePct = sys.disk_total ? (sys.disk_free / sys.disk_total) * 100 : null;
      if (sys.hiberfil > 0 && !sys.is_laptop && freePct !== null && freePct < 15)
        return r("good", T("A tu disco de Windows le queda un {pct} % libre: esto libera {size}.", { pct: Math.round(freePct), size: fmtGb(sys.hiberfil) }));
      return same;
    }
    case "nic_power_off":
    case "nic_irq_mod_off":
      if (sys.wired_nic === false) return r("na", T("Solo cambia la tarjeta de red por cable, y tu PC no tiene."));
      return same;
    case "widgets_off":
      if (!lowRam) return same;
      return r("good", sys.ram_widgets > 0
        ? T("Con {ram} de RAM cuenta cada MB: al abrir Optimaizer, los Widgets ocupaban {mb} MB.", { ram: fmtGb(sys.ram_total), mb: Math.round(sys.ram_widgets / 1024 ** 2) })
        : T("Con {ram} de RAM cuenta cada MB que se libera.", { ram: fmtGb(sys.ram_total) }));
    case "bg_apps_off":
    case "edge_bg_off":
      if (lowRam) return r("good", T("Con {ram} de RAM, cada programa que deja de estar en segundo plano se nota.", { ram: fmtGb(sys.ram_total) }));
      return same;
    case "spooler_off":
      if (sys.printers?.length) return r("bad", T("Tienes instalada la impresora {list}: no podrías imprimir.", { list: listNames(sys.printers.slice(0, 2)) }));
      return same;
    case "xbox_services_off":
      if (sys.xbox_app) return r("bad", T("Tienes la app Xbox: Game Pass y tus guardados en la nube dejarían de funcionar."));
      return same;
    case "file_sharing_off":
      if (sys.shares?.length) return r("bad", T(sys.shares.length === 1 ? "Compartes la carpeta {list}: nadie podría entrar a ella." : "Compartes las carpetas {list}: nadie podría entrar a ellas.", { list: listNames(sys.shares.slice(0, 3)) }));
      return same;
    case "mpo_off":
      if (sys.monitors === 1) return r("low", T("El parpadeo que arregla suele darse con varios monitores, y tú tienes uno."));
      return same;
    default:
      return same;
  }
}

if (typeof module !== "undefined") module.exports = { tweakFit, gpuInfo, isDualCcdX3d, isCoreUltra, isIntelHybrid, FIT_LABEL };
