import assert from "node:assert/strict";
import test from "node:test";
import { poolOpenings } from "../reanalyze.mjs";

import { incompleteVisits } from "../workloads/openings.mjs";

function run(runId) {
  return {
    manifest: {
      runId, preset: "openings", savedTraces: [], seed: 20261227,
      args: { profiles: ["desktop-1280"], conditions: ["full-page"], visits: 10, noTraces: true },
      environment: { browser: { version: "159" }, git: { commit: "test" } },
      assets: [{ role: "embed", sha256: "fixture" }],
    },
    rawResults: {
      errors: [], rejectedRuns: [],
      workloads: { p3: { interactions: [{ visit: 2 }], rejectedRuns: [{ visit: 3 }] } },
    },
  };
}

test("pooled batches retain distinct visits and failures", () => {
  const { rawResults, manifest } = poolOpenings([run("A"), run("B"), run("C")]);
  assert.equal(manifest.args.visits, 30);
  assert.deepEqual(rawResults.workloads.p3.interactions.map((i) => i.visit), [2, 12, 22]);
  assert.deepEqual(rawResults.workloads.p3.rejectedRuns[2], { visit: 23, runId: "C" });
});

test("cannot pool the same run twice or mix different builds, seeds, routes or traces", () => {
  const a = run("A");
  assert.throws(() => poolOpenings([a, a]), /Repeated run/);
  for (const change of [
    (r) => { r.manifest.assets[0].sha256 = "other"; },
    (r) => { r.manifest.seed++; },
    (r) => { r.manifest.args.conditions = ["isolated"]; },
    (r) => { r.rawResults.workloads.p3.interactions[0].traced = true; },
  ]) {
    const b = run("B");
    change(b);
    assert.throws(() => poolOpenings([a, b]), /Incompatible|traced/);
  }
});

test("repeated openings cannot replace missing first visits", () => {
  const ctx = { profiles: [{ id: "desktop-1280" }], conditions: ["full-page"], options: { visits: 2, warmReps: 1 } };
  const row = { profile: "desktop-1280", condition: "full-page", passed: true };
  const interactions = [0, 1].flatMap((visit) => [
    ...[0, 1].map((rep) => ({ ...row, visit, rep, controlName: "embed-rhythm-select" })),
    ...["first-input", "warm"].map((phase) => ({ ...row, visit, phase, rep: 0, controlName: "sort-notes-dropdown-menu" })),
  ]);
  assert.deepEqual(incompleteVisits("p3", { interactions }, ctx), []);
  interactions[4].rep = 1;
  interactions[2].phase = "warm";
  assert.deepEqual(incompleteVisits("p3", { interactions }, ctx).map((r) => r.visit), [0, 1]);
});

test("Assembly requires a cold sample and a first open during motion", () => {
  const ctx = { profiles: [{ id: "desktop-1280" }], conditions: ["full-gallery"], options: { visits: 1, warmReps: 1 } };
  const visit = { profile: "desktop-1280", condition: "full-gallery", visit: 0 };
  const action = { ...visit, controlName: "host-variant-select", phase: "mid-motion", rep: 0, passed: true };
  const result = { coldLoads: [visit], interactions: [action] };
  assert.deepEqual(incompleteVisits("p1", result, ctx), []);
  assert.equal(incompleteVisits("p1", { ...result, coldLoads: [] }, ctx).length, 1);
  action.phase = "first-input";
  assert.equal(incompleteVisits("p1", result, ctx).length, 1);
  result.interactions.push({ ...action, phase: "warm" });
  assert.deepEqual(incompleteVisits("p2", result, ctx), []);
  result.interactions[1].traced = true;
  assert.equal(incompleteVisits("p2", result, ctx).length, 1);
});
