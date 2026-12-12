"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");

const source = fs.readFileSync(require("node:path").join(__dirname, "../ui/bench-metrics.js"), "utf8");
const sandbox = { T: (value) => value, LOCALE: "es-MX" };
vm.runInNewContext(source, sandbox, { filename: "bench-metrics.js" });
const summarize = sandbox.fpsMedianSummary;
const compare = sandbox.fpsReferenceComparison;
const run = (avg, low, p95, context = "Ascent · Medio") => ({ avg_fps: avg, low1_fps: low, frametime_p95_ms: p95, context });
const baseline = [1, 2, 3].map((at) => ({ ...run(120, 85, 12), exe: "cs2.exe", at }));
const changed = [4, 5, 6].map((at) => ({ ...run(126, 72, 15), exe: "cs2.exe", at }));
assert.equal(compare(baseline, baseline).pending, true);
const comparison = compare(baseline, [...baseline, ...changed]);
assert.equal(comparison.metrics[0].inconclusive, true);
assert.equal(comparison.metrics[1].improved, false);
assert.equal(comparison.metrics[2].improved, false);
assert.equal(compare(baseline, [...baseline, ...changed.map((r) => ({ ...r, exe: "valorant.exe" }))]).pending, true);
assert.equal(compare(baseline, [...baseline, changed[0], changed[0]]).pending, true);
assert.equal(compare(baseline, [...baseline.slice(1), ...changed]), null);
assert.equal(compare([baseline[0], baseline[0]], baseline), null);

const rows = [run(80, 45, 16), run(145, 92, 8.4, "Dust II · Bajo"), run(92, 51, 14.2), run(106, 60, 12.1, "ascent · medio"), run(101, 58, 12.5)];
const median = summarize(rows, 3);
assert.equal(median.count, 3, "only the latest three runs from the latest matching scene are eligible");
assert.equal(median.avg_fps, 101);
assert.equal(median.low1_fps, 58);
assert.equal(median.frametime_p95_ms, 12.5);

const oneRun = summarize([run(100, 60, 10)], 3);
assert.equal(oneRun.count, 1);
assert.equal(oneRun.context, "Ascent · Medio");
assert.equal(oneRun.reason, "more-runs-needed");
assert.equal(summarize([run(100, 60, 10, "")], 3).reason, "missing-context");
assert.equal(summarize([run(100, 60, 10)], 1), null, "limits below two cannot produce a meaningful median");
assert.equal(summarize(null), null);
console.log("ok  mediana de FPS solo mezcla pasadas recientes con el mismo contexto");
