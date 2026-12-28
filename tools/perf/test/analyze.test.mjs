import assert from "node:assert/strict";
import test from "node:test";
import zlib from "node:zlib";
import {
  analyzeIdleTrace,
  analyzeRun,
  analyzeTraceWindow,
  computeDistribution,
  parseTrace,
  renderMarkdownReport,
} from "../analyze.mjs";

test("computeDistribution calculates R-7 quantiles, IQR, missRate, per-visit spread, and preserves outliers", () => {
  const samples = [
    { value: 10, visit: 1, rep: 1, label: "a" },
    { value: 20, visit: 1, rep: 2, label: "b" },
    { value: 30, visit: 1, rep: 3, label: "c" },
    { value: 40, visit: 2, rep: 1, label: "d" },
    { value: 60, visit: 2, rep: 2, label: "e" },
    { value: 210, visit: 2, rep: 3, label: "spike-200" },
    { value: 1120, visit: 3, rep: 1, label: "spike-1s" },
  ];

  const dist = computeDistribution(samples, { budgetMs: 50, outlierThresholdMs: 200 });
  assert.equal(dist.count, 7);
  assert.equal(dist.validCount, 7);
  assert.equal(dist.missingCount, 0);
  assert.equal(dist.min, 10);
  assert.equal(dist.median, 40);
  assert.equal(dist.p75, 135);
  assert.ok(Math.abs(dist.p95 - 847) < 1e-6);
  assert.equal(dist.max, 1120);
  assert.equal(dist.iqr, 110);
  assert.ok(Math.abs(dist.missRate - 3 / 7) < 1e-9);

  // Per-visit medians: visit 1 -> 20, visit 2 -> 60, visit 3 -> 1120
  assert.deepEqual(dist.perVisitMedians, [
    { visit: 1, median: 20, count: 3 },
    { visit: 2, median: 60, count: 3 },
    { visit: 3, median: 1120, count: 1 },
  ]);
  assert.deepEqual(dist.perVisitSpread, { minMedian: 20, maxMedian: 1120, range: 1100 });

  // Outliers sorted descending, preserving metadata
  assert.equal(dist.outliers.length, 2);
  assert.equal(dist.outliers[0].value, 1120);
  assert.equal(dist.outliers[0].label, "spike-1s");
  assert.equal(dist.outliers[0].visit, 3);
  assert.equal(dist.outliers[0].index, 6);
  assert.equal(dist.outliers[1].value, 210);
  assert.equal(dist.outliers[1].label, "spike-200");

  // Dynamic > 2 * p95 threshold when p95 >= 50ms even if outlierThresholdMs is higher
  const dynamicSamples = [50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 180];
  const dynamicDist = computeDistribution(dynamicSamples, { outlierThresholdMs: 500 });
  assert.ok(dynamicDist.p95 >= 50);
  assert.ok(dynamicDist.outliers.some((o) => o.value === 180));
});

test("computeDistribution preserves missing Event Timing values as null and never coerces to 0", () => {
  const mixed = [null, undefined, Number.NaN, Number.POSITIVE_INFINITY, 42, 84];
  const dist = computeDistribution(mixed, { budgetMs: 50 });
  assert.equal(dist.count, 6);
  assert.equal(dist.validCount, 2);
  assert.equal(dist.missingCount, 4);
  assert.equal(dist.min, 42);
  assert.equal(dist.median, 63);
  assert.equal(dist.max, 84);
  assert.equal(dist.missRate, 0.5);

  const allMissing = [null, undefined, Number.NaN, Number.NEGATIVE_INFINITY];
  const emptyDist = computeDistribution(allMissing, { budgetMs: 50 });
  assert.equal(emptyDist.count, 4);
  assert.equal(emptyDist.validCount, 0);
  assert.equal(emptyDist.missingCount, 4);
  assert.equal(emptyDist.min, null);
  assert.equal(emptyDist.median, null);
  assert.equal(emptyDist.p75, null);
  assert.equal(emptyDist.p95, null);
  assert.equal(emptyDist.max, null);
  assert.equal(emptyDist.iqr, null);
  assert.equal(emptyDist.missRate, null);
  assert.deepEqual(emptyDist.outliers, []);
  assert.equal(emptyDist.perVisitSpread, null);
});

test("analyzeRun separates rAF callback proxy from real Event Timing and never passes presentation budget without Event Timing", () => {
  const manifest = {
    environment: {
      browser: { name: "chromium", version: "159", hardwareAccelerated: true },
      cpuThrottleRate: 1,
      display: { refreshHz: 60, dpr: 2 },
    },
    savedTraces: [],
  };
  const rawResults = {
    workloads: {
      p3: {
        interactions: [
          {
            condition: "full-gallery",
            controlScope: "host",
            controlName: "variant",
            phase: "warm",
            motionState: "settled",
            inputKind: "pointer",
            visit: 1,
            rep: 1,
            inputDelayMs: null,
            processingDurationMs: null,
            eventTimingDurationMs: null,
            presentationDelayMs: null,
            domObservationMs: 12,
            rafCallbackProxyMs: 18,
            usableMenuMs: 25,
            passed: true,
          },
        ],
      },
    },
    errors: [],
  };

  const analysis = analyzeRun({ manifest, rawResults });
  assert.equal(analysis.interactions.length, 1);
  const g = analysis.interactions[0];
  assert.equal(g.eventTimingMatchedCount, 0);
  assert.equal(g.eventTimingMissingCount, 1);
  assert.equal(g.presentationDelayMs.median, null);
  assert.equal(g.presentationDelayMs.missingCount, 1);
  assert.equal(g.rafCallbackProxyMs.median, 18);

  const firstVis = analysis.budgets.find((b) => b.id === "firstVisibleResponseDesktop");
  assert.equal(firstVis.status, "unverified");
  assert.match(firstVis.reason, /Event Timing/i);
});

test("parseTrace handles plain object and gzipped Buffer, aligns marks, attributes initiators, preserves >1s FunctionCall outliers, and splits host vs embed", () => {
  const trace = {
    metadata: { source: "unit-test" },
    traceEvents: [
      { ph: "M", name: "process_name", pid: 100, tid: 0, args: { name: "Renderer" } },
      { ph: "M", name: "thread_name", pid: 100, tid: 1, args: { name: "CrRendererMain" } },
      {
        ph: "I",
        name: "TracingStartedInBrowser",
        pid: 1,
        tid: 1,
        ts: 1000,
        args: {
          data: {
            frames: [
              { frame: "HOST_FRAME", url: "http://127.0.0.1/docs/organism-assembly", processId: 100 },
              { frame: "EMBED_FRAME", url: "http://127.0.0.1/embed/?name=assembly", processId: 100 },
            ],
          },
        },
      },
      {
        cat: "blink.user_timing",
        ph: "I",
        name: "perf:open:visit1:rep1",
        pid: 100,
        tid: 1,
        ts: 10_000,
        args: {},
      },
      // Invalidation tracking with stackTrace for host style recalc
      {
        ph: "I",
        name: "StyleRecalcInvalidationTracking",
        pid: 100,
        tid: 1,
        ts: 11_000,
        args: {
          data: {
            frame: "HOST_FRAME",
            reason: "StyleInvalidation",
            nodeName: "DIV.menu",
            stackTrace: [
              {
                functionName: "openVariantMenu",
                url: "http://127.0.0.1/host.js",
                lineNumber: 42,
                columnNumber: 7,
              },
            ],
          },
        },
      },
      {
        ph: "X",
        name: "UpdateLayoutTree",
        pid: 100,
        tid: 1,
        ts: 12_000,
        dur: 30_000,
        args: { beginData: { frame: "HOST_FRAME" }, elementCount: 150 },
      },
      // Unattributed style recalc with no frame ID (outside deliberateStyleStorm)
      {
        ph: "X",
        name: "UpdateLayoutTree",
        pid: 100,
        tid: 1,
        ts: 60_000,
        dur: 5_000,
        args: { elementCount: 10 },
      },
      // Enclosing FunctionCall > 1s wrapping an embed Layout with no invalidation tracking
      {
        ph: "X",
        name: "FunctionCall",
        pid: 100,
        tid: 1,
        ts: 80_000,
        dur: 1_250_000,
        args: {
          data: {
            frame: "EMBED_FRAME",
            functionName: "deliberateStyleStorm",
            url: "http://127.0.0.1/embed.js",
            lineNumber: 99,
            columnNumber: 3,
          },
        },
      },
      {
        ph: "X",
        name: "UpdateLayoutTree",
        pid: 100,
        tid: 1,
        ts: 85_000,
        dur: 15_000,
        args: { beginData: { frame: "EMBED_FRAME" }, elementCount: 60 },
      },
      {
        ph: "X",
        name: "Layout",
        pid: 100,
        tid: 1,
        ts: 105_000,
        dur: 10_000,
        args: { beginData: { frame: "EMBED_FRAME" } },
      },
      // EventTiming inside window
      {
        ph: "b",
        name: "EventTiming",
        pid: 100,
        tid: 1,
        ts: 10_000,
        id: "et1",
        args: {
          data: {
            interactionId: 7,
            startTime: 10,
            processingStart: 14,
            processingEnd: 30,
            duration: 64,
          },
        },
      },
      {
        ph: "e",
        name: "EventTiming",
        pid: 100,
        tid: 1,
        ts: 74_000,
        id: "et1",
        args: {},
      },
    ],
  };

  const fromObj = parseTrace(trace);
  const gz = zlib.gzipSync(Buffer.from(JSON.stringify(trace)));
  const fromGz = parseTrace(gz);

  for (const parsed of [fromObj, fromGz]) {
    assert.equal(parsed.frames.get("HOST_FRAME").isEmbed, false);
    assert.equal(parsed.frames.get("EMBED_FRAME").isEmbed, true);
    assert.equal(parsed.marksByName.get("perf:open:visit1:rep1").length, 1);

    const win = analyzeTraceWindow(parsed, { markName: "perf:open:visit1:rep1", windowMs: 400 });
    assert.equal(win.found, true);
    assert.equal(win.markMatched, true);
    assert.equal(win.updateLayoutTree.count, 3);
    assert.equal(win.updateLayoutTree.totalMs, 50);
    assert.equal(win.updateLayoutTree.totalElementsAffected, 220);
    assert.equal(win.layout.count, 1);
    assert.equal(win.layout.totalMs, 10);

    // >1s FunctionCall outlier preserved
    assert.equal(win.functionCall.count, 1);
    assert.equal(win.functionCall.outliersOver200ms.length, 1);
    assert.equal(win.functionCall.outliersOver200ms[0].functionName, "deliberateStyleStorm");
    assert.equal(win.functionCall.outliersOver200ms[0].durMs, 1250);

    // EventTiming matched
    assert.equal(win.eventTimingFromTrace.matched, true);
    assert.equal(win.eventTimingFromTrace.inputDelayMs, 4);
    assert.equal(win.eventTimingFromTrace.processingMs, 16);
    assert.equal(win.eventTimingFromTrace.presentationDelayMs, 44);
    assert.equal(win.eventTimingFromTrace.totalDurationMs, 64);

    // Initiators include both invalidation-tracking stackTrace and enclosing FunctionCall
    const hostInit = win.initiators.find((i) => i.functionName === "openVariantMenu");
    assert.ok(hostInit);
    assert.equal(hostInit.sampleSource, "invalidation-tracking");
    assert.equal(hostInit.reason, "StyleInvalidation");
    assert.equal(hostInit.totalStyleMs, 30);

    const embedInit = win.initiators.find((i) => i.functionName === "deliberateStyleStorm");
    assert.ok(embedInit);
    assert.equal(embedInit.sampleSource, "enclosing-function");
    assert.equal(embedInit.totalStyleMs, 15);
    assert.equal(embedInit.totalLayoutMs, 10);

    // Host vs child embed split
    assert.equal(win.documentSplit.host.styleCount, 1);
    assert.equal(win.documentSplit.host.styleMs, 30);
    assert.equal(win.documentSplit.childEmbeds.styleCount, 1);
    assert.equal(win.documentSplit.childEmbeds.layoutCount, 1);
    assert.equal(win.documentSplit.childEmbeds.functionCallMs, 1250);
    assert.deepEqual(win.documentSplit.childEmbeds.frameUrls, ["http://127.0.0.1/embed/?name=assembly"]);
    assert.equal(win.documentSplit.sharedThreadUnattributed.styleCount, 1);
  }

  // Missing mark returns found: false with null timestamps
  const miss = analyzeTraceWindow(fromObj, { markName: "nonexistent-mark" });
  assert.equal(miss.found, false);
  assert.equal(miss.startUs, null);
  assert.equal(miss.reason, "mark not found");
});

test("analyzeIdleTrace distinguishes recurring FireAnimationFrame callbacks from stillness", () => {
  const leaky = parseTrace([
    { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 100_000, dur: 2_000 },
    { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 116_000, dur: 1_500 },
    { ph: "X", name: "UpdateLayoutTree", pid: 1, tid: 1, ts: 117_000, dur: 500 },
    { ph: "X", name: "FunctionCall", pid: 1, tid: 1, ts: 600_000, dur: 1_000 },
  ]);
  const leakyResult = analyzeIdleTrace(leaky);
  assert.equal(leakyResult.hasRecurringRaf, true);
  assert.equal(leakyResult.fireAnimationFrameCount, 2);
  assert.equal(leakyResult.updateLayoutTreeCount, 1);
  assert.equal(leakyResult.functionCallCount, 1);
  assert.ok(leakyResult.durationMs > 400);
  assert.ok(leakyResult.perSecondRafRate > 0);

  const clean = parseTrace([
    { ph: "M", name: "thread_name", pid: 1, tid: 1, args: { name: "CrRendererMain" } },
    { ph: "X", name: "Commit", pid: 1, tid: 1, ts: 100_000, dur: 1_000 },
    { ph: "X", name: "Commit", pid: 1, tid: 1, ts: 600_000, dur: 1_000 },
  ]);
  const cleanResult = analyzeIdleTrace(clean);
  assert.equal(cleanResult.hasRecurringRaf, false);
  assert.equal(cleanResult.fireAnimationFrameCount, 0);
  assert.equal(cleanResult.perSecondRafRate, 0);
});

test("analyzeRun marks hardware-dependent, lower-end, and second-engine budgets unverified on SwiftShader / throttled Chromium", () => {
  const baseResults = {
    workloads: {
      p3: {
        coldLoads: [
          { condition: "full-gallery", readyEmbedFrames: 7, totalWasmBytes: 18_000_000 },
          { condition: "main-only", readyEmbedFrames: 1, totalWasmBytes: 2_600_000 },
        ],
        interactions: [
          {
            condition: "full-gallery",
            controlScope: "host",
            controlName: "variant",
            phase: "warm",
            motionState: "settled",
            inputKind: "pointer",
            visit: 1,
            rep: 1,
            eventTimingDurationMs: 12,
            presentationDelayMs: 5,
            usableMenuMs: 20,
            passed: true,
          },
        ],
      },
    },
    errors: [],
  };

  const swiftShaderManifest = {
    environment: {
      browser: { name: "chromium", version: "159", hardwareAccelerated: false, gpuRenderer: "SwiftShader" },
      cpuThrottleRate: 1,
      display: { refreshHz: 60 },
    },
    assets: [
      { name: "host.wasm", bytes: 4_145_926, gzipBytes: 1_573_466, sha256: "abc123" },
      { name: "embed.wasm", bytes: 5_775_721, gzipBytes: 2_158_231, sha256: "def456" },
    ],
  };

  const throttledManifest = {
    ...swiftShaderManifest,
    environment: {
      browser: { name: "chromium", version: "159", hardwareAccelerated: true, gpuRenderer: "ANGLE" },
      cpuThrottleRate: 4,
      display: { refreshHz: 60 },
    },
  };

  for (const manifest of [swiftShaderManifest, throttledManifest]) {
    const analysis = analyzeRun({ manifest, rawResults: baseResults });
    const byId = new Map(analysis.budgets.map((b) => [b.id, b]));
    assert.equal(byId.get("firstVisibleResponseDesktop").status, "unverified");
    assert.equal(byId.get("firstVisibleResponseLowerEnd").status, "unverified");
    assert.equal(byId.get("menuUsableDesktop").status, "unverified");
    assert.equal(byId.get("menuUsableLowerEnd").status, "unverified");
    assert.equal(byId.get("activeMotionFrameWork").status, "unverified");
    assert.equal(byId.get("secondBrowserEngine").status, "unverified");
    assert.equal(byId.get("resourceScope").status, "fail");
    assert.equal(byId.get("deliverySize").status, "fail");
    assert.equal(byId.get("functionalFidelity").status, "pass");
  }
});

test("renderMarkdownReport includes provenance, hashes, distributions, outliers, initiators, and gaps", () => {
  const trace = {
    traceEvents: [
      { ph: "M", name: "thread_name", pid: 10, tid: 1, args: { name: "CrRendererMain" } },
      { cat: "blink.user_timing", ph: "I", name: "open-1", pid: 10, tid: 1, ts: 1_000 },
      {
        ph: "X",
        name: "FunctionCall",
        pid: 10,
        tid: 1,
        ts: 2_000,
        dur: 350_000,
        args: { data: { functionName: "slowMenuHandler", url: "http://127.0.0.1/app.js", lineNumber: 12 } },
      },
      { ph: "X", name: "UpdateLayoutTree", pid: 10, tid: 1, ts: 3_000, dur: 20_000, args: { elementCount: 40 } },
    ],
  };

  const manifest = {
    targetUrl: "https://runinit.github.io/ariadyne-ui/docs/organism-assembly",
    deploymentSha: "f942c42",
    deploymentStatus: "verified-replay",
    runId: "run-2026-12-27-01",
    command: "node tools/perf/run.mjs --seed=42",
    seed: 42,
    environment: {
      browser: { name: "chromium", version: "159", hardwareAccelerated: false, gpuRenderer: "SwiftShader" },
      cpuThrottleRate: 1,
      display: { refreshHz: 60, dpr: 1 },
      host: { cpu: "TestCPU", cpus: 16, totalMemBytes: 32 * 1024 ** 3, loadAvg: [1.2, 0.9, 0.8] },
    },
    assets: [
      { name: "host.wasm", bytes: 4_145_926, gzipBytes: 1_573_466, sha256: "183fd452596b" },
    ],
    savedTraces: [
      { relPath: "traces/open.json.gz", metadata: { kind: "interaction", marks: ["open-1"], windowMs: 400 } },
    ],
  };

  const rawResults = {
    workloads: {
      p3: {
        interactions: [
          {
            condition: "full-gallery",
            controlScope: "host",
            controlName: "variant",
            phase: "warm",
            motionState: "settled",
            inputKind: "pointer",
            visit: 1,
            rep: 1,
            eventTimingDurationMs: 245,
            presentationDelayMs: 120,
            domObservationMs: 90,
            rafCallbackProxyMs: 115,
            usableMenuMs: 210,
            passed: true,
          },
        ],
      },
    },
    errors: [],
  };

  const analysis = analyzeRun({
    manifest,
    rawResults,
    traceLoader: () => trace,
  });
  const md = renderMarkdownReport({ manifest, analysis });

  assert.match(md, /f942c42/);
  assert.match(md, /183fd452596b/);
  assert.match(md, /SwiftShader/);
  assert.match(md, /rafCallbackProxyMs/);
  assert.match(md, /245\.0/);
  assert.match(md, /slowMenuHandler/);
  assert.match(md, /unverified/);
  assert.match(md, /Outstanding Hardware & Browser Gaps/);
});

test("functional fidelity accounts for failed interactions even with passing standalone assertions", () => {
  const workload = {
    assertions: [{ name: "gallery present", passed: true }],
    interactions: [{ controlName: "host-background-picker", passed: false, failureReason: "scroll moved" }],
  };
  const analyze = (p2) => analyzeRun({ rawResults: { workloads: { p2 } } });
  const verdict = (result) => result.budgets.find((budget) => budget.id === "functionalFidelity");
  const result = analyze(workload);
  assert.equal(result.assertionsSummary.passed, 1);
  assert.equal(result.failures.length, 1);
  assert.equal(result.failures[0].source, "interaction");
  assert.equal(verdict(result).status, "fail");
  assert.equal(verdict(analyze({ ...workload, interactions: [{ passed: true }] })).status, "pass");
  assert.equal(verdict(analyze({ assertions: [{ passed: false }] })).status, "fail");
  assert.equal(verdict(analyze({ errors: ["browser closed"] })).status, "fail");
  assert.equal(verdict(analyze({})).status, "unverified");
});
