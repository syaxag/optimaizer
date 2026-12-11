const test = require("node:test");
const assert = require("node:assert/strict");
const { isId, isTweakId, intIn, validResult, readBody, clean } = require("../lib/comun");
const { _internals } = require("../api/panel");

const sampleResult = () => ({
  fps_avg: 120,
  fps_low: 80,
  boot_s: 12,
  stall_p99: 400,
  stalls_s: 1.5,
  idle_cpu: 2.0,
  processes: 90,
  services: 70,
  startup: 5,
  ram_used: 6.5,
  cpu_single: 1800,
  cpu_multi: 12000,
  mem_bw: 45.2,
  mem_lat: 68.4,
});

test("isId / isTweakId rechazan undefined, null y tipos no string", () => {
  assert.equal(isId(undefined), false);
  assert.equal(isId(null), false);
  assert.equal(isId(12345678), false);
  assert.equal(isId("abc12345"), true);

  assert.equal(isTweakId(undefined), false);
  assert.equal(isTweakId(null), false);
  assert.equal(isTweakId("mouse_accel_off"), true);
});

test("validResult y readBody rechazan arrays y valores fuera de rango", () => {
  assert.equal(validResult([]), false);
  assert.equal(validResult(null), false);
  assert.equal(validResult(sampleResult()), true);
  assert.equal(validResult({ ...sampleResult(), idle_cpu: 101 }), false);
  assert.equal(validResult({ ...sampleResult(), processes: Infinity }), false);

  assert.equal(readBody({ body: [] }, 1000), null);
  assert.equal(readBody({ body: "[]" }, 1000), null);
  assert.deepEqual(readBody({ body: { a: 1 } }, 1000), { a: 1 });
});

test("intIn acota enteros finitos", () => {
  assert.equal(intIn(16.4, 1, 512), 16);
  assert.equal(intIn(Infinity, 1, 512), null);
  assert.equal(intIn(-1, 1, 512), null);
});

test("clean elimina enlaces y formato Markdown", () => {
  assert.equal(clean("hola https://evil.com @everyone *test*"), "hola everyone test");
});

test("panel summarize resiste claves de Object.prototype como __proto__ o toString", () => {
  const base = sampleResult();
  const after = { ...base, fps_avg: 140, stall_p99: 300 };
  const envios = [
    { id: "aaaaaaaa", kind: "after", t: "2026-12-10T10:00:00Z", profile: "__proto__", before: base, result: after, tweaks: ["game_mode_on"] },
    { id: "bbbbbbbb", kind: "after", t: "2026-12-10T10:01:00Z", profile: "toString", before: base, result: after, tweaks: ["game_mode_on"] },
    { id: "cccccccc", kind: "after", t: "2026-12-10T10:02:00Z", profile: "constructor", before: base, result: after, tweaks: [] },
  ];
  const s = _internals.summarize(envios);
  assert.equal(s.installs, 3);
  assert.equal(s.byProfile.toString.length, 1);
  assert.equal(s.byProfile.constructor.length, 1);
  assert.equal(s.byProfile["__proto__"].length, 1);
  const html = _internals.page(s, _internals.groupFallos([]), false);
  assert.ok(html.includes("toString"));
});
