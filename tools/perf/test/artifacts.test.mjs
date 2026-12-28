import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { createRunDirectory, redactSensitive, writeRunBundle } from "../artifacts.mjs";
import { analyzeRun } from "../analyze.mjs";

test("redaction expands shared references, including cyclic children, without mutating the source", () => {
  const shared = { name: "visible", nested: { authorization: "private" } };
  shared.self = shared;
  const root = { first: shared, second: shared, array: [], legacy: "[Circular]" };
  root.array.push(root, root.array);
  const saved = redactSensitive(root);
  assert.deepEqual(saved.first, { name: "visible", nested: { authorization: "[REDACTED]" }, self: "[Circular]" });
  assert.deepEqual(saved.second, saved.first);
  assert.notEqual(saved.first, saved.second);
  assert.deepEqual(saved.array, ["[Circular]", "[Circular]"]);
  assert.equal(saved.legacy, "[Circular]");
  assert.equal(shared.self, shared);
  assert.equal(root.second.nested.authorization, "private");
});

test("live and saved pre-scroll metrics, companion checks and resource counts agree", (t) => {
  const outRoot = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-bundle-"));
  t.after(() => fs.rmSync(outRoot, { recursive: true, force: true }));
  const info = createRunDirectory({ outRoot, runId: "shared" });
  const preScrollSnapshot = {
    readyEmbedFrames: 1, totalWasmBytes: 9043968, compactDeferredPlaceholders: 6, galleryMode: "deferred",
  };
  const preScrollMemory = { totals: { readyEmbedFrames: 1, totalWasmBytes: 9043968 } };
  const resources = {
    host: { count: 2, cacheHits: 1 }, embed: { count: 1, cacheHits: 0 }, other: { count: 0, cacheHits: 0 },
    waterfall: [{ role: "host" }, { role: "host" }, { role: "embed" }],
  };
  const cold = {
    condition: "full-gallery", visit: 0, profile: "desktop-1280",
    primaryReadiness: { ready: true, preScrollSnapshot, preScrollMemory },
    preScrollSnapshot, memorySnapshot: preScrollMemory, resources,
  };
  const companion = { condition: "full-gallery", profile: cold.profile, visit: 0, passed: true };
  const rawResults = { workloads: { p1: {
    coldLoads: [cold],
    assertions: [{ name: "post-scroll-companions-ready", passed: true, detail: companion }],
    companionChecks: [companion],
  } } };
  const manifest = { runId: info.runId, token: "private" };
  const analysis = analyzeRun({ manifest, rawResults });
  const paths = writeRunBundle({ ...info, manifest, rawResults, analysis, markdownReport: "# Report" });
  const read = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
  const saved = read(paths.rawResultsPath);
  assert.deepEqual(saved, rawResults);
  const reloaded = analyzeRun({ manifest: read(paths.manifestPath), rawResults: saved });
  assert.deepEqual(reloaded.coldLoading, analysis.coldLoading);
  assert.deepEqual(reloaded.companionChecks, analysis.companionChecks);
  assert.equal(reloaded.coldLoading[0].preScrollReadyEmbedFrames.median, 1);
  const r = saved.workloads.p1.coldLoads[0].resources;
  for (const role of ["host", "embed", "other"]) {
    assert.equal(r[role].count, resources[role].count);
    assert.equal(r[role].count, r.waterfall.filter((entry) => entry.role === role).length);
  }
  assert.equal(read(paths.manifestPath).token, "[REDACTED]");
});
