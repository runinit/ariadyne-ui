// Pure-Node unit tests for extracted performance metric, percentile, delta,
// and budget-threshold math (zero browser or filesystem I/O).
import assert from "node:assert/strict";
import test from "node:test";
import { analyzeRun, compareRuns as analyzeCompareRuns, computeDistribution as analyzeComputeDistribution } from "../analyze.mjs";
import {
  DELIVERY_INVESTIGATE_BYTES,
  DELIVERY_REDUCE_BYTES,
  MIB,
  aggregateTriState,
  buildComparisons,
  buildMemoryLifetime,
  classifyProfileEnvironment,
  compareRuns,
  computeDistribution,
  deltaOrNull,
  detectMonotonicWasmLeak,
  evaluateBudgets,
  evaluateIdlePairing,
  quantile,
  round,
} from "../metrics.mjs";

function budgetById(result, id) {
  const row = result.budgets.find((b) => b.id === id);
  assert.ok(row, `expected budget '${id}' to be present`);
  return row;
}

function makeInteractionGroup(overrides = {}) {
  const etValues = overrides.etValues ?? [];
  const usableValues = overrides.usableValues ?? [];
  const domValues = overrides.domValues ?? [];
  const rafValues = overrides.rafValues ?? [];
  const etDist = computeDistribution(etValues);
  return {
    workload: "p1",
    profile: "desktop-1280",
    condition: "full-gallery",
    controlScope: "host",
    controlName: "variant-select",
    phase: "warm",
    motionState: "normal",
    inputKind: "pointer",
    eventTimingDurationMs: etDist,
    usableMenuMs: computeDistribution(usableValues),
    domObservationMs: computeDistribution(domValues),
    rafCallbackProxyMs: computeDistribution(rafValues),
    eventTimingMatchedCount: etDist.validCount,
    openings: [],
    ...overrides,
  };
}

test("analyze.mjs re-exports computeDistribution and compareRuns from metrics.mjs", () => {
  assert.equal(analyzeComputeDistribution, computeDistribution);
  assert.equal(analyzeCompareRuns, compareRuns);
});

test("computeDistribution handles empty, zero, and missing/NaN samples without coercing to 0", () => {
  for (const empty of [[], null, undefined]) {
    const dist = computeDistribution(empty);
    assert.equal(dist.count, 0);
    assert.equal(dist.validCount, 0);
    assert.equal(dist.missingCount, 0);
    assert.equal(dist.min, null);
    assert.equal(dist.median, null);
    assert.equal(dist.p75, null);
    assert.equal(dist.p95, null);
    assert.equal(dist.max, null);
    assert.equal(dist.iqr, null);
    assert.equal(dist.missRate, null);
    assert.deepEqual(dist.outliers, []);
    assert.deepEqual(dist.perVisitMedians, []);
    assert.equal(dist.perVisitSpread, null);
    assert.equal(dist.worstVisit, null);
  }

  // Missing and non-finite values increment missingCount and never coerce to 0.
  const allMissing = computeDistribution([null, undefined, Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY, "42"]);
  assert.equal(allMissing.count, 6);
  assert.equal(allMissing.validCount, 0);
  assert.equal(allMissing.missingCount, 6);
  assert.equal(allMissing.median, null);
  assert.equal(allMissing.p95, null);

  // Explicit zeroes are valid finite samples, not missing.
  const zeros = computeDistribution([0, 0, 0], { budgetMs: 0 });
  assert.equal(zeros.count, 3);
  assert.equal(zeros.validCount, 3);
  assert.equal(zeros.missingCount, 0);
  assert.equal(zeros.min, 0);
  assert.equal(zeros.median, 0);
  assert.equal(zeros.p75, 0);
  assert.equal(zeros.p95, 0);
  assert.equal(zeros.max, 0);
  assert.equal(zeros.iqr, 0);
  assert.equal(zeros.missRate, 0);

  // Mixed missing and finite samples compute stats strictly over valid entries.
  const mixed = computeDistribution([null, 10, Number.NaN, 30, undefined, 20], { budgetMs: 15 });
  assert.equal(mixed.count, 6);
  assert.equal(mixed.validCount, 3);
  assert.equal(mixed.missingCount, 3);
  assert.equal(mixed.min, 10);
  assert.equal(mixed.median, 20);
  assert.equal(mixed.max, 30);
  assert.equal(round(mixed.missRate, 4), round(2 / 3, 4));
});

test("quantile and computeDistribution compute R-7 percentiles, outliers, and per-visit spread", () => {
  assert.equal(quantile([], 0.5), null);
  assert.equal(quantile([42], 0.95), 42);
  assert.equal(quantile([10, 20], 0.5), 15);
  assert.equal(quantile([10, 20, 30, 40, 50], 0.25), 20);
  assert.equal(quantile([10, 20, 30, 40, 50], 0.5), 30);
  assert.equal(quantile([10, 20, 30, 40, 50], 0.75), 40);
  assert.equal(quantile([10, 20, 30, 40, 50], 0.95), 48);

  const dist = computeDistribution(
    [
      { value: 12, visit: 2, rep: 0 },
      { value: 18, visit: 2, rep: 1 },
      { value: 40, visit: 1, rep: 0 },
      { value: 240, visit: 2, rep: 2 },
      { value: 44, visit: 1, rep: 1 },
      { value: null, visit: 1, rep: 2 },
    ],
    { budgetMs: 50 },
  );
  assert.equal(dist.validCount, 5);
  assert.equal(dist.missingCount, 1);
  assert.equal(dist.median, 40);
  assert.equal(dist.max, 240);
  assert.equal(dist.maxVisit, 2);
  assert.equal(dist.maxRep, 2);
  assert.equal(dist.missRate, 0.2);
  assert.equal(dist.outliers.length, 1);
  assert.equal(dist.outliers[0].value, 240);
  assert.equal(dist.outliers[0].visit, 2);
  // Visit 1 has higher median (42) than visit 2 (18), even though visit 2 has the single peak (240).
  assert.deepEqual(dist.perVisitMedians, [
    { visit: 1, median: 42, count: 2 },
    { visit: 2, median: 18, count: 3 },
  ]);
  assert.deepEqual(dist.perVisitSpread, { minMedian: 18, maxMedian: 42, range: 24 });
  assert.deepEqual(dist.worstVisit, { visit: 1, median: 42, count: 2 });

  // Dynamic outlier threshold (> 2 * p95 when p95 >= 50) catches spikes below a raised static cutoff.
  const dyn = computeDistribution([50, 55, 60, 65, 70, 75, 80, 85, 90, 250], { outlierThresholdMs: 500 });
  assert.ok(dyn.p95 >= 50);
  assert.equal(dyn.outliers.length, 0); // 250 < 2 * 178 = 356
  const dynHit = computeDistribution(
    [50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 180],
    { outlierThresholdMs: 500 },
  );
  assert.ok(dynHit.p95 >= 50 && dynHit.p95 < 90);
  assert.equal(dynHit.outliers.length, 1);
  assert.equal(dynHit.outliers[0].value, 180);
});

test("deltaOrNull, buildComparisons, and compareRuns preserve zero baselines and missing deltas", () => {
  assert.equal(deltaOrNull(0, 12), 12);
  assert.equal(deltaOrNull(12, 0), -12);
  assert.equal(deltaOrNull(0, 0), 0);
  assert.equal(deltaOrNull(null, 5), null);
  assert.equal(deltaOrNull(5, Number.NaN), null);
  assert.equal(deltaOrNull(Number.POSITIVE_INFINITY, 5), null);
  assert.equal(aggregateTriState([null, undefined]), null);
  assert.equal(aggregateTriState([true, null]), true);
  assert.equal(aggregateTriState([true, false, true]), false);

  const emptyDiff = compareRuns({});
  assert.equal(emptyDiff.baselineFailures, 0);
  assert.equal(emptyDiff.candidateFailures, 0);
  assert.equal(emptyDiff.failureDelta, 0);
  assert.deepEqual(emptyDiff.coldComparisons, []);
  assert.deepEqual(emptyDiff.interactionComparisons, []);
  assert.deepEqual(emptyDiff.companionComparisons, []);

  // A/B buildComparisons selects Event Timing first, falls back to DOM obs, then rAF proxy.
  const cold = [
    {
      workload: "p1",
      profile: "desktop-1280",
      condition: "full-gallery",
      totalWasmBytes: computeDistribution([4 * MIB]),
      readyEmbedFrames: computeDistribution([3]),
    },
    {
      workload: "p1",
      profile: "desktop-1280",
      condition: "main-only",
      totalWasmBytes: computeDistribution([1 * MIB]),
      readyEmbedFrames: computeDistribution([1]),
    },
  ];
  const ints = [
    makeInteractionGroup({ condition: "full-gallery", etValues: [40, 60] }),
    makeInteractionGroup({ condition: "main-only", etValues: [20, 30] }),
    makeInteractionGroup({ controlName: "fallback-dom", condition: "full-gallery", domValues: [0, 10] }),
    makeInteractionGroup({ controlName: "fallback-dom", condition: "main-only", domValues: [5, 15] }),
  ];
  const ab = buildComparisons(cold, ints);
  assert.equal(ab.length, 2);
  assert.equal(ab[0].metric, "eventTimingDurationMs");
  assert.equal(ab[0].medianDeltaMs, -25);
  assert.equal(ab[0].wasmMemoryDeltaBytes, -3 * MIB);
  assert.equal(ab[0].readyEmbedDelta, -2);
  assert.equal(ab[1].metric, "domObservationMs");
  assert.equal(ab[1].medianDeltaMs, 5);

  // compareRuns handles zero baselines and unpaired keys cleanly.
  const diff = compareRuns({
    baselineManifest: { runId: "base" },
    candidateManifest: { runId: "cand" },
    baselineAnalysis: {
      coldLoading: [
        {
          workload: "p1",
          profile: "desktop-1280",
          condition: "full-gallery",
          primaryControlReadyMs: computeDistribution([0]),
          cls: computeDistribution([0]),
          preScrollReadyEmbedFrames: computeDistribution([1]),
        },
      ],
      interactions: [makeInteractionGroup({ etValues: [0, 10] })],
      companionChecks: [
        {
          workload: "p1",
          profile: "desktop-1280",
          condition: "full-gallery",
          passCount: 2,
          failCount: 0,
          brokenCompanionCount: 0,
          postScrollReadyCompanions: 4,
        },
      ],
      failures: [],
    },
    candidateAnalysis: {
      coldLoading: [
        {
          workload: "p1",
          profile: "desktop-1280",
          condition: "full-gallery",
          primaryControlReadyMs: computeDistribution([25]),
          cls: computeDistribution([0.05]),
          preScrollReadyEmbedFrames: computeDistribution([1]),
        },
        {
          workload: "p2",
          profile: "desktop-1280",
          condition: "isolated",
          primaryControlReadyMs: computeDistribution([100]),
        },
      ],
      interactions: [makeInteractionGroup({ etValues: [15, 25] })],
      companionChecks: [
        {
          workload: "p1",
          profile: "desktop-1280",
          condition: "full-gallery",
          passCount: 1,
          failCount: 1,
          brokenCompanionCount: 2,
          postScrollReadyCompanions: 2,
        },
      ],
      failures: [{ message: "boom" }],
    },
  });
  assert.equal(diff.failureDelta, 1);
  assert.equal(diff.coldComparisons.length, 2);
  assert.equal(diff.coldComparisons[0].paired, true);
  assert.equal(diff.coldComparisons[0].primaryControlReadyMs.deltaMs, 25);
  assert.equal(diff.coldComparisons[0].cls.delta, 0.05);
  assert.equal(diff.coldComparisons[1].paired, false);
  assert.equal(diff.coldComparisons[1].primaryControlReadyMs.deltaMs, null);
  assert.equal(diff.interactionComparisons[0].eventTimingDurationMs.medianDeltaMs, 15);
  assert.equal(diff.companionComparisons[0].brokenCountDelta, 2);
  assert.equal(diff.companionComparisons[0].postScrollReadyDelta, -2);
});

test("detectMonotonicWasmLeak and buildMemoryLifetime handle warmup, zero baseline, and non-monotonic series", () => {
  assert.equal(detectMonotonicWasmLeak([]), false);
  assert.equal(detectMonotonicWasmLeak([100, 120, 140, 160]), false); // < 4 after warmup
  assert.equal(detectMonotonicWasmLeak([0, 0, 0, 0, 0]), false); // zero growth
  assert.equal(detectMonotonicWasmLeak([100, 100, 110, 120, 125]), false); // exact +25% boundary
  assert.equal(detectMonotonicWasmLeak([100, 100, 110, 120, 126]), true); // monotonic > +25%
  assert.equal(detectMonotonicWasmLeak([100, 100, 120, 115, 150]), false); // non-monotonic dip

  const life = buildMemoryLifetime(
    [
      { totalWasmBytes: 100, jsHeapUsedBytes: 10, domNodeCount: 50 },
      { totalWasmBytes: 100, jsHeapUsedBytes: 12, domNodeCount: 52 },
      { totalWasmBytes: 110, jsHeapUsedBytes: 14, domNodeCount: 55 },
      { totalWasmBytes: 120, jsHeapUsedBytes: 16, domNodeCount: 58 },
      { totalWasmBytes: 140, jsHeapUsedBytes: 18, domNodeCount: 60 },
    ],
    [],
  );
  assert.equal(life.wasmGrowthBytes, 40);
  assert.equal(life.jsHeapDeltaBytes, 8);
  assert.equal(life.domDelta, 10);
  assert.equal(life.leakDetected, true);
  assert.equal(life.allIdleClean, null);
});

test("evaluateBudgets keeps empty, software-rendered, throttled, and missing-ET runs unverified", () => {
  const emptyRun = analyzeRun({});
  for (const b of emptyRun.budgets) {
    assert.equal(b.status, "unverified", `empty run budget '${b.id}' must be unverified`);
  }

  // Fast samples under software rendering or CPU throttling must NEVER pass desktop budgets.
  for (const env of [
    { browser: { hardwareAccelerated: false } },
    { browser: { hardwareAccelerated: true }, cpuThrottleRate: 4 },
  ]) {
    const res = evaluateBudgets({
      manifest: { environment: env },
      interactions: [makeInteractionGroup({ etValues: [10, 12, 14], usableValues: [20, 22] })],
    });
    assert.equal(budgetById(res, "firstVisibleResponseDesktop").status, "unverified");
    assert.equal(budgetById(res, "menuUsableDesktop").status, "unverified");
    assert.equal(budgetById(res, "activeMotionFrameWork").status, "unverified");
  }

  // Missing Event Timing stays unverified even when rafCallbackProxyMs is fast.
  const noEt = evaluateBudgets({
    manifest: { environment: { browser: { hardwareAccelerated: true } } },
    interactions: [makeInteractionGroup({ etValues: [null, null], rafValues: [4, 5, 6] })],
  });
  assert.equal(budgetById(noEt, "firstVisibleResponseDesktop").status, "unverified");

  // Emulated touch profile is classified separately and never satisfies desktop or physical lower-end budgets.
  assert.equal(
    classifyProfileEnvironment("mobile-390", { environment: { browser: { hardwareAccelerated: true } } }).envClass,
    "emulated-touch",
  );
  const touchOnly = evaluateBudgets({
    manifest: { environment: { browser: { hardwareAccelerated: true } } },
    interactions: [makeInteractionGroup({ profile: "mobile-390", etValues: [20, 25], usableValues: [40, 45] })],
  });
  assert.equal(budgetById(touchOnly, "firstVisibleResponseDesktop").status, "unverified");
  assert.equal(budgetById(touchOnly, "firstVisibleResponseLowerEnd").status, "unverified");
  assert.equal(budgetById(touchOnly, "emulatedTouchDiagnostic").status, "unverified");
});

test("evaluateBudgets enforces desktop, lower-end, frame-work, delivery-size, idle, resource-scope, and fidelity thresholds", () => {
  const hwManifest = {
    environment: {
      browser: { hardwareAccelerated: true, name: "chromium" },
      display: { refreshHz: 120 },
      browsersTested: ["chromium", "firefox"],
    },
    assets: {
      host: { gzip9Bytes: Math.floor(1.5 * MIB) },
      embed: { gzip9Bytes: Math.floor(1.2 * MIB) },
    },
  };

  const cleanIdlePair = [
    {
      relPath: "a-neutral.json",
      idleMode: "pointer-neutral",
      pairingIdentityComplete: true,
      pairKey: "p1|full-gallery|desktop-1280|v1",
      workload: "p1",
      condition: "full-gallery",
      profile: "desktop-1280",
      visit: 1,
      captureFailed: false,
      fireAnimationFrameCount: 0,
      callbackPattern: "none",
      attributedIntentional: false,
    },
    {
      relPath: "a-outside.json",
      idleMode: "pointer-outside",
      pairingIdentityComplete: true,
      pairKey: "p1|full-gallery|desktop-1280|v1",
      workload: "p1",
      condition: "full-gallery",
      profile: "desktop-1280",
      visit: 1,
      captureFailed: false,
      fireAnimationFrameCount: 0,
      callbackPattern: "none",
      attributedIntentional: false,
    },
  ];
  const { idlePairs, idleSummary } = evaluateIdlePairing(cleanIdlePair);

  const passing = evaluateBudgets({
    manifest: hwManifest,
    coldLoading: [
      { condition: "full-gallery", preScrollReadyEmbedFrames: computeDistribution([1]) },
      { condition: "main-only", preScrollReadyEmbedFrames: computeDistribution([1]) },
    ],
    interactions: [makeInteractionGroup({ etValues: [30, 50], usableValues: [80, 100] })],
    traceAttributions: {
      entries: [
        { windows: [{ found: true, framePacing: { pipelineFramesCount: 20, mainThreadWorkP95Ms: 5.0, missedRefreshRate: 0.05 } }] },
      ],
      idleVerdicts: cleanIdlePair,
      idlePairs,
      idleSummary,
    },
    memoryLifetime: { leakDetected: false },
    assertionsSummary: { total: 4, passed: 4, failed: 0, skipped: 0 },
  });

  assert.equal(budgetById(passing, "firstVisibleResponseDesktop").status, "pass");
  assert.equal(budgetById(passing, "menuUsableDesktop").status, "pass");
  assert.equal(budgetById(passing, "activeMotionFrameWork").status, "pass"); // 120 Hz -> 5 ms budget
  assert.equal(budgetById(passing, "restAndLifetime").status, "pass");
  assert.equal(budgetById(passing, "resourceScope").status, "pass");
  assert.equal(budgetById(passing, "deliverySize").status, "pass"); // exact 1.5 MiB boundary passes
  assert.equal(budgetById(passing, "secondBrowserEngine").status, "pass");
  assert.equal(budgetById(passing, "functionalFidelity").status, "pass");

  // Regression thresholds trigger fail / warning accurately.
  const failing = evaluateBudgets({
    manifest: {
      ...hwManifest,
      assets: { host: { gzip9Bytes: DELIVERY_REDUCE_BYTES + 1 } },
    },
    coldLoading: [{ condition: "full-gallery", preScrollReadyEmbedFrames: computeDistribution([2]) }],
    interactions: [makeInteractionGroup({ etValues: [50.1], usableValues: [100.1] })],
    traceAttributions: {
      entries: [
        { windows: [{ found: true, framePacing: { pipelineFramesCount: 20, mainThreadWorkP95Ms: 5.1, missedRefreshRate: 0.02 } }] },
      ],
      idleVerdicts: [cleanIdlePair[0]], // missing outside side
      ...evaluateIdlePairing([cleanIdlePair[0]]),
    },
    memoryLifetime: { leakDetected: true },
    assertionsSummary: { total: 4, passed: 4, failed: 0, skipped: 0 },
    rejectedRuns: [{ reason: "budget-gate-rejected" }],
  });

  assert.equal(budgetById(failing, "firstVisibleResponseDesktop").status, "fail");
  assert.equal(budgetById(failing, "menuUsableDesktop").status, "fail");
  assert.equal(budgetById(failing, "activeMotionFrameWork").status, "fail");
  assert.equal(budgetById(failing, "restAndLifetime").status, "fail");
  assert.equal(budgetById(failing, "resourceScope").status, "fail");
  assert.equal(budgetById(failing, "deliverySize").status, "fail");
  assert.equal(budgetById(failing, "functionalFidelity").status, "fail");

  // Delivery size between 1.5 MiB and 2.0 MiB produces "warning".
  const warnSize = evaluateBudgets({
    manifest: { assets: { embed: { gzip9Bytes: DELIVERY_INVESTIGATE_BYTES + 1 } } },
  });
  assert.equal(budgetById(warnSize, "deliverySize").status, "warning");

  // Physical lower-end device thresholds: 100 ms ET, 150 ms usable.
  const lowerEndPass = evaluateBudgets({
    manifest: { environment: { device: { isPhysicalLowerEnd: true }, browser: { hardwareAccelerated: true } } },
    interactions: [makeInteractionGroup({ profile: "phone-a52", etValues: [95, 100], usableValues: [140, 150] })],
  });
  assert.equal(budgetById(lowerEndPass, "firstVisibleResponseLowerEnd").status, "pass");
  assert.equal(budgetById(lowerEndPass, "menuUsableLowerEnd").status, "pass");

  const lowerEndFail = evaluateBudgets({
    manifest: { environment: { device: { isPhysicalLowerEnd: true }, browser: { hardwareAccelerated: true } } },
    interactions: [makeInteractionGroup({ profile: "phone-a52", etValues: [101], usableValues: [151] })],
  });
  assert.equal(budgetById(lowerEndFail, "firstVisibleResponseLowerEnd").status, "fail");
  assert.equal(budgetById(lowerEndFail, "menuUsableLowerEnd").status, "fail");
});
