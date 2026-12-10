"use strict";
// «En tu PC»: qué tal le sienta cada ajuste a este equipo concreto, con su motivo.
// Las reglas y sus fuentes están en docs/REGLAS-EN-TU-PC.md. Sin evidencia de que un ajuste dependa del hardware,
// no hay regla: la app dice «Efecto parecido en cualquier PC» en vez de inventar diferencias.
// Archivo independiente para poder probarlo con PCs inventados (tools/test_fit.js).

const FIT_LABEL = {
  good: "Te conviene",
  low: "Poco efecto en tu PC",
  bad: "No te conviene",
  na: "No aplica",
  same: "Efecto parecido en cualquier PC",
};

const GB = 1024 ** 3;

/** Gráficas del equipo: cuáles son dedicadas y la serie de las NVIDIA (10 = GTX 10xx, 40 = RTX 40xx…). */
function gpuInfo(sys) {
  const names = (sys?.gpus || []).map(String);
  const dedicated = names.filter((n) => /nvidia|geforce|quadro|radeon\s*(rx|pro)|\barc\b.*\b[ab]\d{3}\b/i.test(n));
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
  return /ryzen\s*9\s*(7900|7950|9900|9950)x3d/i.test(sys?.cpu || "");
}

const ramGb = (sys) => (sys?.ram_total || 0) / GB;
const fmtGb = (b) => `${(b / GB).toFixed(b >= 10 * GB ? 0 : 1)} GB`;
const listNames = (a) => (a.length === 1 ? a[0] : `${a.slice(0, -1).join(", ")} y ${a[a.length - 1]}`);

/** Veredicto de un ajuste en este PC: { v: good|low|bad|na|same, why }. */
function tweakFit(t, sys) {
  const same = { v: "same", why: "" };
  if (!sys) return same;
  const r = (v, why) => ({ v, why });
  const lowRam = sys.ram_total && ramGb(sys) <= 8.5;
  switch (t.id) {
    case "hvci_off":
      if (sys.hvci_running === false) return r("na", "La Integridad de memoria ya está desactivada en tu PC.");
      if (sys.vanguard) return r("bad", "Tienes Riot Vanguard (Valorant): puede exigir la Integridad de memoria, y Valorant no abriría sin ella.");
      if (sys.mbec === false)
        return r("good", "Tu procesador no tiene MBEC/GMET: Windows emula la Integridad de memoria y te cuesta más FPS que en un PC nuevo.");
      return same;
    case "vmp_off":
      if (sys.virt?.length) return r("bad", `Usas ${listNames(sys.virt)}: dejaría de funcionar.`);
      if (sys.hvci_running === true)
        return r("low", "Mientras la Integridad de memoria esté activa, el hipervisor sigue en marcha y apenas ganas.");
      return same;
    case "hags_on": {
      if (sys.hags === 2) return r("na", "HAGS ya está activado en tu PC.");
      const g = gpuInfo(sys).nvidia;
      if (g?.rtx && g.series >= 40) return r("good", `Tu ${g.name} puede usar DLSS Frame Generation, y sin HAGS no funciona.`);
      if (g && !g.rtx && g.series <= 10)
        return r("low", `En gráficas como tu ${g.name} HAGS no ayuda y a veces rinde un poco peor.`);
      return same;
    }
    case "core_parking_off":
      if (isDualCcdX3d(sys))
        return r("bad", "Tu procesador aparca a propósito la mitad de sus núcleos al jugar para usar la caché 3D: desactivarlo te quita FPS.");
      return same;
    case "game_mode_on":
      if (isDualCcdX3d(sys))
        return r("good", "El driver de AMD usa el Modo Juego para saber cuándo juegas y llevar el juego a los núcleos con caché 3D.");
      return same;
    case "svchost_split":
      if (!sys.ram_total) return same;
      if (ramGb(sys) < 3.5) return r("na", "Con tu RAM, Windows ya agrupa los svchost.");
      return r("low", `Con ${fmtGb(sys.ram_total)} de RAM baja el número de procesos, pero apenas cambia el rendimiento.`);
    case "hibernation_off": {
      if (sys.hiberfil === 0) return r("na", "La hibernación ya está apagada en tu PC.");
      const freePct = sys.disk_total ? (sys.disk_free / sys.disk_total) * 100 : null;
      if (sys.hiberfil > 0 && !sys.is_laptop && freePct !== null && freePct < 15)
        return r("good", `A tu disco de Windows le queda un ${Math.round(freePct)} % libre: esto libera ${fmtGb(sys.hiberfil)}.`);
      return same;
    }
    case "nic_power_off":
    case "nic_irq_mod_off":
      if (sys.wired_nic === false) return r("na", "Solo cambia la tarjeta de red por cable, y tu PC no tiene.");
      return same;
    case "widgets_off":
      if (!lowRam) return same;
      return r("good", sys.ram_widgets > 0
        ? `Con ${fmtGb(sys.ram_total)} de RAM cuenta cada MB: al abrir Optimaizer, los Widgets ocupaban ${Math.round(sys.ram_widgets / 1024 ** 2)} MB.`
        : `Con ${fmtGb(sys.ram_total)} de RAM cuenta cada MB que se libera.`);
    case "bg_apps_off":
    case "edge_bg_off":
      if (lowRam) return r("good", `Con ${fmtGb(sys.ram_total)} de RAM, cada programa que deja de estar en segundo plano se nota.`);
      return same;
    case "spooler_off":
      if (sys.printers?.length) return r("bad", `Tienes instalada la impresora ${listNames(sys.printers.slice(0, 2))}: no podrías imprimir.`);
      return same;
    case "xbox_services_off":
      if (sys.xbox_app) return r("bad", "Tienes la app Xbox: Game Pass y tus guardados en la nube dejarían de funcionar.");
      return same;
    case "file_sharing_off":
      if (sys.shares?.length) return r("bad", `Compartes ${sys.shares.length === 1 ? "la carpeta" : "las carpetas"} ${listNames(sys.shares.slice(0, 3))}: nadie podría entrar a ${sys.shares.length === 1 ? "ella" : "ellas"}.`);
      return same;
    case "mpo_off":
      if (sys.monitors === 1) return r("low", "El parpadeo que arregla suele darse con varios monitores, y tú tienes uno.");
      return same;
    default:
      return same;
  }
}

if (typeof module !== "undefined") module.exports = { tweakFit, gpuInfo, isDualCcdX3d, FIT_LABEL };
