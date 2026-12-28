// Recompute a saved run into a fresh directory. Pool only matching, untraced
// openings batches. Neither the inputs nor their latest pointers are written.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { analyzeRun, parseTrace, renderMarkdownReport } from "./analyze.mjs";
import { writeJsonArtifact } from "./artifacts.mjs";

function conditions({ args, assets, environment, seed }) {
  const { browser, git } = environment;
  return {
    seed, profiles: args.profiles, conditions: args.conditions, workloads: args.workloads,
    reps: args.reps, visits: args.visits, basePath: args.basePath,
    browser: browser.version, renderer: browser.renderer, throttle: browser.cpuThrottleRate,
    harness: git.commit, assets: assets.map(({ role, sha256 }) => [role, sha256]),
  };
}

export function poolOpenings(runs) {
  const first = runs[0].manifest;
  const rawResults = { workloads: {}, errors: [], rejectedRuns: [] };
  const ids = new Set();
  for (const [batch, { manifest, rawResults: raw }] of runs.entries()) {
    assert.equal(manifest.preset, "openings");
    assert.equal(manifest.savedTraces.length, 0);
    assert.equal(manifest.args.noTraces, true);
    assert.ok(!ids.has(manifest.runId), "Repeated run");
    ids.add(manifest.runId);
    assert.deepEqual(conditions(manifest), conditions(first), "Incompatible measurement batches");
    const tag = (row) => {
      if (typeof row === "string") return { runId: manifest.runId, message: row };
      const result = { ...row, runId: manifest.runId };
      if (Number.isInteger(row.visit)) result.visit += batch * manifest.args.visits;
      return result;
    };
    for (const field of ["errors", "rejectedRuns"]) rawResults[field].push(...raw[field].map(tag));
    for (const [id, data] of Object.entries(raw.workloads)) {
      assert.ok(!data.interactions.some((row) => row.traced), "Unexpected traced sample");
      const dest = rawResults.workloads[id] ??= {};
      for (const [field, rows] of Object.entries(data)) {
        if (Array.isArray(rows)) (dest[field] ??= []).push(...rows.map(tag));
      }
    }
  }
  const runId = [...ids].join(" + ");
  return {
    manifest: {
      ...first, runId, command: `Pooled fresh visits from ${runId}`,
      args: { ...first.args, visits: first.args.visits * runs.length },
    },
    rawResults,
  };
}

function readRun(dir) {
  const read = (file) => JSON.parse(fs.readFileSync(path.join(dir, file), "utf8"));
  return { manifest: read("manifest.json"), rawResults: read("raw-results.json") };
}

function main([dest, ...sources]) {
  if (!sources.length) throw new Error("Usage: node tools/perf/reanalyze.mjs <new-directory> <run> [matching-openings-run ...]");
  const runs = sources.map(readRun);
  const { manifest, rawResults } = runs.length === 1 ? runs[0] : poolOpenings(runs);
  const root = fs.realpathSync(sources[0]);
  const traceLoader = (rel) => {
    const file = fs.realpathSync(path.resolve(root, rel));
    if (!file.startsWith(root + path.sep)) throw new Error("Trace outside run directory");
    return parseTrace(fs.readFileSync(file));
  };
  const analysis = analyzeRun({ manifest, rawResults, traceLoader });
  const slow = Object.values(rawResults.workloads).flatMap((data) =>
    (data.interactions ?? []).filter(({ timings }) =>
      timings?.eventTimingDurationMs >= 200 || timings?.usableMenuMs >= 200,
    ),
  );
  fs.mkdirSync(dest);
  writeJsonArtifact(path.join(dest, "sources.json"), runs.map(({ manifest: m }, i) => ({
    dir: path.resolve(sources[i]), runId: m.runId, visitOffset: i * m.args.visits, conditions: conditions(m),
  })));
  writeJsonArtifact(path.join(dest, "analysis.json"), analysis);
  writeJsonArtifact(path.join(dest, "responses-200ms.json"), slow);
  fs.writeFileSync(path.join(dest, "summary.md"), renderMarkdownReport({ manifest, analysis }));
  console.log(dest, analysis.assertionsSummary, analysis.failures.length, "failures,", slow.length, "responses >=200ms");
  if (analysis.failures.length || analysis.traceAttributions.entries.some((entry) => entry.error)) process.exitCode = 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2));
}
