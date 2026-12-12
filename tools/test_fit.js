// Pruebas de las reglas de «En tu PC» con PCs inventados: node tools/test_fit.js
"use strict";
const assert = require("assert");
const { tweakFit, gpuInfo, isDualCcdX3d, isCoreUltra, isIntelHybrid } = require("../ui/fit.js");

const GB = 1024 ** 3;
const v = (id, sys) => tweakFit({ id }, sys).v;
let n = 0;
const test = (name, fn) => { fn(); n++; console.log("ok  " + name); };

const portatilModesto = {
  cpu: "Intel(R) Core(TM) i5-1135G7 @ 2.40GHz", gpus: ["Intel(R) Iris(R) Xe Graphics"], ram_total: 8 * GB, is_laptop: true,
  hvci_running: true, mbec: true, hags: 1, wired_nic: false, printers: ["HP DeskJet 2700"], xbox_app: false, vanguard: false,
  virt: [], shares: [], hiberfil: 3 * GB, disk_free: 20 * GB, disk_total: 256 * GB, monitors: 1, ram_widgets: 180 * 1024 ** 2,
};
const sobremesaX3d = {
  cpu: "AMD Ryzen 9 7950X3D 16-Core Processor", gpus: ["NVIDIA GeForce RTX 4070 Ti"], ram_total: 32 * GB, is_laptop: false,
  hvci_running: true, mbec: true, hags: 1, wired_nic: true, printers: [], xbox_app: true, vanguard: true,
  virt: ["WSL", "Docker"], shares: ["Juegos"], hiberfil: 12 * GB, disk_free: 500 * GB, disk_total: 1000 * GB, monitors: 2, ram_widgets: 0,
};
const pcAntiguo = {
  cpu: "Intel(R) Core(TM) i5-6600 CPU @ 3.30GHz", gpus: ["NVIDIA GeForce GTX 1060 6GB"], ram_total: 16 * GB, is_laptop: false,
  hvci_running: true, mbec: false, hags: 1, wired_nic: true, printers: [], xbox_app: false, vanguard: false,
  virt: [], shares: [], hiberfil: 6 * GB, disk_free: 10 * GB, disk_total: 240 * GB, monitors: 1, ram_widgets: 0,
};
const yaOptimizado = { ...pcAntiguo, hvci_running: false, hags: 2, hiberfil: 0, ram_total: 3 * GB };

test("gráficas: dedicada, integrada y serie de NVIDIA", () => {
  assert.deepStrictEqual(gpuInfo(portatilModesto).integratedOnly, true);
  assert.strictEqual(gpuInfo(sobremesaX3d).nvidia.series, 40);
  assert.strictEqual(gpuInfo(pcAntiguo).nvidia.series, 10);
  assert.strictEqual(gpuInfo({ gpus: ["NVIDIA GeForce GTX 970"] }).nvidia.series, 9);
  assert.strictEqual(gpuInfo({ gpus: ["NVIDIA GeForce GTX 1660 SUPER"] }).nvidia.series, 16);
  assert.strictEqual(gpuInfo({ gpus: ["NVIDIA GeForce RTX 5060 Ti", "AMD Radeon(TM) Graphics"] }).integratedOnly, false);
  assert.strictEqual(gpuInfo({ gpus: ["Intel(R) Arc(TM) Graphics"] }).integratedOnly, true, "la Arc de los Core Ultra es integrada");
  assert.strictEqual(gpuInfo({ gpus: ["Intel(R) Arc(TM) A770 Graphics"] }).integratedOnly, false);
});

test("X3D de dos chiplets, y no los de uno", () => {
  assert.ok(isDualCcdX3d(sobremesaX3d));
  assert.ok(isDualCcdX3d({ cpu: "AMD Ryzen 9 9950X3D 16-Core Processor" }));
  assert.ok(!isDualCcdX3d({ cpu: "AMD Ryzen 7 7800X3D 8-Core Processor" }));
  assert.ok(!isDualCcdX3d({ cpu: "AMD Ryzen 5 9600X 6-Core Processor" }));
});

test("Integridad de memoria", () => {
  assert.strictEqual(v("hvci_off", sobremesaX3d), "bad", "con Vanguard no conviene");
  assert.strictEqual(v("hvci_off", pcAntiguo), "good", "sin MBEC cuesta más");
  assert.strictEqual(v("hvci_off", portatilModesto), "same");
  assert.strictEqual(v("hvci_off", yaOptimizado), "na");
});

test("Plataforma de máquina virtual", () => {
  assert.strictEqual(v("vmp_off", sobremesaX3d), "bad");
  assert.match(tweakFit({ id: "vmp_off" }, sobremesaX3d).why, /WSL y Docker/);
  assert.strictEqual(v("vmp_off", pcAntiguo), "low", "con la Integridad de memoria activa el hipervisor sigue");
  assert.strictEqual(v("vmp_off", yaOptimizado), "same");
});

test("HAGS según la gráfica", () => {
  assert.strictEqual(v("hags_on", sobremesaX3d), "good");
  assert.match(tweakFit({ id: "hags_on" }, sobremesaX3d).why, /RTX 4070 Ti/);
  assert.strictEqual(v("hags_on", pcAntiguo), "low");
  assert.strictEqual(v("hags_on", portatilModesto), "same");
  assert.strictEqual(v("hags_on", yaOptimizado), "na");
});

test("Ryzen X3D: aparcamiento de núcleos y Modo Juego", () => {
  assert.strictEqual(v("core_parking_off", sobremesaX3d), "bad");
  assert.strictEqual(v("game_mode_on", sobremesaX3d), "good");
  assert.strictEqual(v("core_parking_off", pcAntiguo), "same");
});

test("RAM: svchost y lo que vive en segundo plano", () => {
  assert.strictEqual(v("svchost_split", yaOptimizado), "na");
  assert.strictEqual(v("svchost_split", sobremesaX3d), "low");
  assert.strictEqual(v("widgets_off", portatilModesto), "good");
  assert.match(tweakFit({ id: "widgets_off" }, portatilModesto).why, /180 MB/);
  assert.strictEqual(v("widgets_off", sobremesaX3d), "same");
  assert.strictEqual(v("edge_bg_off", portatilModesto), "good");
});

test("hibernación según el disco", () => {
  assert.strictEqual(v("hibernation_off", pcAntiguo), "good", "4 % libre");
  assert.match(tweakFit({ id: "hibernation_off" }, pcAntiguo).why, /6\.0 GB/);
  assert.strictEqual(v("hibernation_off", sobremesaX3d), "same", "con la mitad del disco libre no hace falta");
  assert.strictEqual(v("hibernation_off", yaOptimizado), "na");
});

test("lo que usas: impresora, Xbox, carpetas compartidas, red por cable, monitores", () => {
  assert.strictEqual(v("spooler_off", portatilModesto), "bad");
  assert.strictEqual(v("spooler_off", sobremesaX3d), "same");
  assert.strictEqual(v("xbox_services_off", sobremesaX3d), "bad");
  assert.strictEqual(v("file_sharing_off", sobremesaX3d), "bad");
  assert.strictEqual(v("nic_power_off", portatilModesto), "na");
  assert.strictEqual(v("nic_irq_mod_off", sobremesaX3d), "same");
  assert.strictEqual(v("mpo_off", portatilModesto), "low");
  assert.strictEqual(v("mpo_off", sobremesaX3d), "same");
});

test("sin datos del PC o sin regla: efecto parecido", () => {
  assert.strictEqual(v("hvci_off", null), "same");
  assert.strictEqual(v("dark_mode", sobremesaX3d), "same");
  assert.strictEqual(v("hibernation_off", {}), "same");
});

test("Intel híbridos (P+E) y Core Ultra: protegen EcoQoS y el planificador", () => {
  const i7Hibrido = { cpu: "13th Gen Intel(R) Core(TM) i7-13700K" };
  const i5Puro = { cpu: "12th Gen Intel(R) Core(TM) i5-12400F" };
  const ultra = { cpu: "Intel(R) Core(TM) Ultra 7 265K" };
  assert.ok(isIntelHybrid(i7Hibrido));
  assert.ok(!isIntelHybrid(i5Puro));
  assert.ok(isIntelHybrid(ultra) && isCoreUltra(ultra));
  assert.strictEqual(v("power_throttling_off", i7Hibrido), "bad");
  assert.strictEqual(v("power_throttling_off", i5Puro), "same");
  assert.strictEqual(v("core_parking_off", ultra), "bad");
  assert.strictEqual(v("power_ultimate", ultra), "bad");
});

console.log(`\n${n} pruebas bien`);
