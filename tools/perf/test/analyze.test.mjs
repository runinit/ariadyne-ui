import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import zlib from "node:zlib";
import {
  analyzeIdleTrace,
  analyzeRun,
  analyzeTraceWindow,
  compareRuns,
  computeDistribution,
  parseTrace,
  renderMarkdownReport,
} from "../analyze.mjs";
import { resolveDocsBundle } from "../bundle_provenance.mjs";
import { computeSessionWindowCls } from "../workloads/common.mjs";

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

test("analyzeRun supports readinessVersion 2.0 cold metrics, companionChecks aggregation, and v1.0 backward compatibility", () => {
  const v2Raw = {
    workloads: {
      p3: {
        coldLoads: [
          {
            profile: "desktop-1280",
            condition: "full-gallery",
            visit: 1,
            readinessVersion: "2.0",
            firstUsableControlMs: 420,
            lcpMs: 650,
            cls: 0.01,
            primaryReadiness: {
              version: "2.0",
              ready: true,
              timedOut: false,
              controlSelector: "#primary-btn",
              controlResponded: true,
              primaryControlReadyMs: 420,
              primaryControlResponseMs: 38,
              failureReason: null,
            },
            preScrollSnapshot: {
              readyEmbedFrames: 1,
              mainEmbedReady: true,
              compactTotalCards: 6,
              compactMountedIframes: 0,
              compactReadyEmbeds: 0,
              compactDeferredPlaceholders: 6,
              compactInterceptedEmbeds: 0,
              galleryMode: "deferred",
              totalWasmBytes: 4_200_000,
              totalDomNodes: 300,
            },
          },
          {
            profile: "desktop-1280",
            condition: "full-gallery",
            visit: 2,
            readinessVersion: "2.0",
            firstUsableControlMs: 500,
            lcpMs: 710,
            cls: 0.02,
            primaryReadiness: {
              version: "2.0",
              ready: true,
              timedOut: false,
              controlSelector: "#primary-btn",
              controlResponded: true,
              primaryControlReadyMs: 500,
              primaryControlResponseMs: 42,
              failureReason: null,
            },
            preScrollSnapshot: {
              readyEmbedFrames: 1,
              compactDeferredPlaceholders: 6,
              galleryMode: "deferred",
              totalWasmBytes: 4_600_000,
            },
          },
        ],
        companionChecks: [
          {
            profile: "desktop-1280",
            condition: "full-gallery",
            visit: 1,
            expectedCompanionCount: 6,
            preScrollReadyCompanions: 0,
            preScrollDeferredPlaceholders: 6,
            postScrollReadyCompanions: 6,
            brokenCompanions: [],
            settingsBeforeLoadVerified: true,
            keyboardActivateVerified: true,
            returnVisitRetained: null,
            clsAfterScroll: 0.015,
            passed: true,
            skipped: false,
            failureReason: null,
          },
          {
            profile: "desktop-1280",
            condition: "full-gallery",
            visit: 2,
            expectedCompanionCount: 6,
            preScrollReadyCompanions: 0,
            preScrollDeferredPlaceholders: 6,
            postScrollReadyCompanions: 5,
            brokenCompanions: [{ index: 3, variant: "outline", reason: "timeout" }],
            settingsBeforeLoadVerified: true,
            keyboardActivateVerified: false,
            returnVisitRetained: null,
            clsAfterScroll: 0.04,
            passed: false,
            skipped: false,
            failureReason: "1 companion timed out",
          },
          {
            profile: "desktop-1280",
            condition: "full-gallery",
            visit: 3,
            expectedCompanionCount: 6,
            preScrollReadyCompanions: 0,
            preScrollDeferredPlaceholders: 6,
            postScrollReadyCompanions: 0,
            brokenCompanions: [],
            settingsBeforeLoadVerified: null,
            keyboardActivateVerified: null,
            returnVisitRetained: null,
            clsAfterScroll: null,
            passed: true,
            skipped: true,
            failureReason: null,
          },
        ],
      },
    },
  };

  const v2Manifest = { schemaVersion: "2.0", runId: "run-v2-01" };
  const v2Analysis = analyzeRun({ manifest: v2Manifest, rawResults: v2Raw });
  assert.equal(v2Analysis.coldLoading.length, 1);
  const cold = v2Analysis.coldLoading[0];
  assert.equal(cold.readinessVersion, "2.0");
  assert.equal(cold.galleryMode, "deferred");
  assert.equal(cold.primaryControlReadyMs.median, 460);
  assert.equal(cold.primaryControlResponseMs.median, 40);
  assert.equal(cold.preScrollReadyEmbedFrames.median, 1);
  assert.equal(cold.preScrollDeferredPlaceholders.median, 6);
  assert.equal(cold.preScrollTotalWasmBytes.median, 4_400_000);

  assert.equal(v2Analysis.companionChecks.length, 1);
  const cc = v2Analysis.companionChecks[0];
  assert.equal(cc.sampleCount, 3);
  assert.equal(cc.expectedCompanionCount, 6);
  assert.equal(cc.preScrollReadyCompanions, 0);
  assert.equal(cc.preScrollDeferredPlaceholders, 6);
  assert.equal(cc.postScrollReadyCompanions, 5);
  assert.equal(cc.brokenCompanionCount, 1);
  assert.equal(cc.brokenCompanions.length, 1);
  assert.equal(cc.settingsBeforeLoadVerified, true);
  assert.equal(cc.keyboardActivateVerified, false);
  assert.equal(cc.returnVisitRetained, null);
  assert.equal(cc.clsAfterScrollMax, 0.04);
  assert.equal(cc.passCount, 1);
  assert.equal(cc.failCount, 1);
  assert.equal(cc.skippedCount, 1);

  const md = renderMarkdownReport({ manifest: v2Manifest, analysis: v2Analysis });
  assert.match(md, /Phase 9\.2 Performance Report/);
  assert.match(md, /Readiness Version \| 2\.0/);
  assert.match(md, /Primary ready \(ms\)/);
  assert.match(md, /Deferred cards/);
  assert.match(md, /Post-Scroll Companion Gallery Verification/);

  // Legacy v1.0 compatibility
  const v1Raw = {
    workloads: {
      p3: {
        coldLoads: [
          {
            condition: "full-gallery",
            firstUsableControlMs: 900,
            readyEmbedFrames: 7,
            totalWasmBytes: 18_000_000,
          },
        ],
      },
    },
  };
  const v1Analysis = analyzeRun({ rawResults: v1Raw });
  const v1Cold = v1Analysis.coldLoading[0];
  assert.equal(v1Cold.readinessVersion, "1.0");
  assert.equal(v1Cold.galleryMode, null);
  assert.equal(v1Cold.primaryControlReadyMs.median, 900);
  assert.equal(v1Cold.preScrollReadyEmbedFrames.median, 7);
  assert.equal(v1Cold.preScrollTotalWasmBytes.median, 18_000_000);
  assert.equal(v1Cold.preScrollDeferredPlaceholders.median, null);
  assert.deepEqual(v1Analysis.companionChecks, []);
});

test("resourceScope fails on eager embeds or broken post-scroll companions and passes when deferred checks pass", () => {
  const verdict = (rawResults) =>
    analyzeRun({ rawResults }).budgets.find((b) => b.id === "resourceScope");

  // 1. Eager 7 embeds fails even without main-only.
  const eager = verdict({
    workloads: {
      p3: {
        coldLoads: [
          {
            condition: "full-gallery",
            preScrollSnapshot: { readyEmbedFrames: 7, compactDeferredPlaceholders: 0 },
          },
        ],
      },
    },
  });
  assert.equal(eager.status, "fail");
  assert.match(eager.reason, /eagerly initializes/i);

  // 2. Deferred 1 embed with a broken post-scroll companion fails.
  const brokenCompanion = verdict({
    workloads: {
      p3: {
        coldLoads: [
          {
            condition: "full-gallery",
            preScrollSnapshot: { readyEmbedFrames: 1, compactDeferredPlaceholders: 6 },
          },
        ],
        companionChecks: [
          {
            condition: "full-gallery",
            expectedCompanionCount: 6,
            postScrollReadyCompanions: 5,
            brokenCompanions: [{ index: 2, variant: "ghost", reason: "empty frame" }],
            passed: false,
            skipped: false,
          },
        ],
      },
    },
  });
  assert.equal(brokenCompanion.status, "fail");
  assert.match(brokenCompanion.reason, /post-scroll/i);

  // 3. Deferred 1 embed with passing post-scroll companion checks passes.
  const passingDeferred = verdict({
    workloads: {
      p3: {
        coldLoads: [
          {
            condition: "full-gallery",
            preScrollSnapshot: { readyEmbedFrames: 1, compactDeferredPlaceholders: 6 },
          },
        ],
        companionChecks: [
          {
            condition: "full-gallery",
            expectedCompanionCount: 6,
            postScrollReadyCompanions: 6,
            brokenCompanions: [],
            passed: true,
            skipped: false,
          },
        ],
      },
    },
  });
  assert.equal(passingDeferred.status, "pass");

  // 4. No full-gallery rows -> unverified.
  assert.equal(verdict({ workloads: { p3: { coldLoads: [] } } }).status, "unverified");
});

test("functionalFidelity fails closed on primaryReadiness failure, timeout, rejectedRuns, and failed companionCheck", () => {
  const passingAssertion = [{ name: "shell rendered", passed: true }];
  const analyze = (p3, topLevel = {}) =>
    analyzeRun({
      rawResults: {
        ...topLevel,
        workloads: { p3: { assertions: passingAssertion, ...p3 } },
      },
    });
  const fidelity = (res) => res.budgets.find((b) => b.id === "functionalFidelity");

  const notReady = analyze({
    coldLoads: [
      {
        condition: "full-gallery",
        primaryReadiness: { version: "2.0", ready: false, timedOut: false, failureReason: "disabled" },
      },
    ],
  });
  assert.equal(notReady.assertionsSummary.passed, 1);
  assert.equal(notReady.failures.some((f) => f.source === "readiness"), true);
  assert.equal(fidelity(notReady).status, "fail");

  const timedOut = analyze({
    coldLoads: [
      {
        condition: "full-gallery",
        primaryReadiness: { version: "2.0", ready: false, timedOut: true, controlSelector: "#go" },
      },
    ],
  });
  assert.equal(timedOut.failures[0].source, "readiness");
  assert.match(timedOut.failures[0].message, /timed out/i);
  assert.equal(fidelity(timedOut).status, "fail");

  const unresponsive = analyze({
    coldLoads: [
      {
        condition: "full-gallery",
        primaryReadiness: { version: "2.0", ready: true, controlResponded: false, failureReason: "no response" },
      },
    ],
  });
  assert.equal(unresponsive.failures[0].source, "readiness");
  assert.equal(fidelity(unresponsive).status, "fail");

  const rejected = analyze(
    { rejectedRuns: [{ condition: "full-gallery", reason: "frame crashed" }] },
    { rejectedRuns: [{ reason: "global abort" }] },
  );
  assert.equal(rejected.failures.filter((f) => f.source === "rejected-run").length, 2);
  assert.equal(fidelity(rejected).status, "fail");

  // Duplicate message already in errors is not double-pushed as rejected-run.
  const deduped = analyze(
    { rejectedRuns: [{ reason: "duplicate boom" }] },
    { errors: ["duplicate boom"] },
  );
  assert.equal(deduped.failures.length, 1);
  assert.equal(deduped.failures[0].source, "error");

  const failedCompanion = analyze({
    companionChecks: [
      {
        condition: "full-gallery",
        brokenCompanions: [{ index: 0, variant: "default", reason: "timeout" }],
        passed: false,
        skipped: false,
      },
    ],
  });
  assert.equal(failedCompanion.failures.some((f) => f.source === "companion"), true);
  assert.equal(fidelity(failedCompanion).status, "fail");
});

test("compareRuns computes exact paired cross-run deltas for cold loading, interactions, companions, and failures", () => {
  const baselineAnalysis = analyzeRun({
    rawResults: {
      workloads: {
        p3: {
          coldLoads: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              primaryControlReadyMs: 1200,
              preScrollReadyEmbedFrames: 7,
              preScrollTotalWasmBytes: 18_000_000,
              preScrollDeferredPlaceholders: 0,
              cls: 0.12,
              lcpMs: 1400,
            },
          ],
          interactions: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              controlScope: "host",
              controlName: "variant",
              phase: "warm",
              motionState: "settled",
              inputKind: "pointer",
              eventTimingDurationMs: 160,
              presentationDelayMs: 90,
              usableMenuMs: 210,
              domObservationMs: 65,
              passed: false,
              failureReason: "slow menu",
            },
          ],
          companionChecks: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              postScrollReadyCompanions: 5,
              brokenCompanions: [{ index: 1, variant: "outline", reason: "blank" }],
              passed: false,
              skipped: false,
            },
          ],
        },
      },
    },
  });

  const candidateAnalysis = analyzeRun({
    rawResults: {
      workloads: {
        p3: {
          coldLoads: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              primaryControlReadyMs: 400,
              preScrollReadyEmbedFrames: 1,
              preScrollTotalWasmBytes: 4_000_000,
              preScrollDeferredPlaceholders: 6,
              cls: 0.02,
              lcpMs: 600,
            },
          ],
          interactions: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              controlScope: "host",
              controlName: "variant",
              phase: "warm",
              motionState: "settled",
              inputKind: "pointer",
              eventTimingDurationMs: 40,
              presentationDelayMs: null,
              usableMenuMs: 55,
              domObservationMs: 15,
              passed: true,
            },
          ],
          companionChecks: [
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              postScrollReadyCompanions: 6,
              brokenCompanions: [],
              passed: true,
              skipped: false,
            },
          ],
        },
      },
    },
  });

  const diff = compareRuns({
    baselineAnalysis,
    candidateAnalysis,
    baselineManifest: { runId: "base-01" },
    candidateManifest: { runId: "cand-01" },
  });

  assert.equal(diff.baselineRunId, "base-01");
  assert.equal(diff.candidateRunId, "cand-01");
  assert.equal(diff.baselineFailures, 2);
  assert.equal(diff.candidateFailures, 0);
  assert.equal(diff.failureDelta, -2);

  assert.equal(diff.coldComparisons.length, 1);
  const cold = diff.coldComparisons[0];
  assert.equal(cold.paired, true);
  assert.equal(cold.primaryControlReadyMs.deltaMs, -800);
  assert.equal(cold.preScrollReadyEmbedFrames.delta, -6);
  assert.equal(cold.preScrollTotalWasmBytes.deltaBytes, -14_000_000);
  assert.equal(cold.preScrollDeferredPlaceholders.delta, 6);
  assert.ok(Math.abs(cold.cls.delta - -0.1) < 1e-9);
  assert.equal(cold.lcpMs.deltaMs, -800);

  assert.equal(diff.interactionComparisons.length, 1);
  const int = diff.interactionComparisons[0];
  assert.equal(int.paired, true);
  assert.equal(int.eventTimingDurationMs.medianDeltaMs, -120);
  assert.equal(int.eventTimingDurationMs.p95DeltaMs, -120);
  assert.equal(int.presentationDelayMs.medianDeltaMs, null);
  assert.equal(int.presentationDelayMs.p95DeltaMs, null);
  assert.equal(int.usableMenuMs.medianDeltaMs, -155);
  assert.equal(int.domObservationMs.medianDeltaMs, -50);

  assert.equal(diff.companionComparisons.length, 1);
  const comp = diff.companionComparisons[0];
  assert.equal(comp.paired, true);
  assert.equal(comp.brokenCountDelta, -1);
  assert.equal(comp.postScrollReadyDelta, 1);
});

test("restAndLifetime rejects mixed leaky-neutral/clean-outside runs, missing pairs, wrong profiles, and failed captures while preserving legacy reading", () => {
  const breathingTrace = {
    traceEvents: [
      { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 100_000, dur: 2_000 },
      { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 116_000, dur: 1_500 },
      { ph: "X", name: "UpdateLayoutTree", pid: 1, tid: 1, ts: 117_000, dur: 500 },
      { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 800_000, dur: 1_500 },
    ],
  };
  const settlingTrace = {
    traceEvents: [
      { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 100_000, dur: 1_500 },
      { ph: "X", name: "FireAnimationFrame", pid: 1, tid: 1, ts: 116_000, dur: 1_200 },
      { ph: "X", name: "Commit", pid: 1, tid: 1, ts: 1_100_000, dur: 500 },
    ],
  };
  const stillTrace = {
    traceEvents: [
      { ph: "M", name: "thread_name", pid: 1, tid: 1, args: { name: "CrRendererMain" } },
      { ph: "X", name: "Commit", pid: 1, tid: 1, ts: 100_000, dur: 1_000 },
      { ph: "X", name: "Commit", pid: 1, tid: 1, ts: 1_100_000, dur: 1_000 },
    ],
  };
  const tracesByPath = {
    "traces/p3-idle.json.gz": breathingTrace,
    "traces/p3-idle-neutral.json.gz": breathingTrace,
    "traces/p3-idle-outside.json.gz": stillTrace,
    "traces/p2-idle-neutral.json.gz": stillTrace,
    "traces/p2-idle-outside.json.gz": stillTrace,
    "traces/p1-idle-neutral.json.gz": settlingTrace,
    "traces/p1-idle-outside.json.gz": stillTrace,
  };
  const rawResults = {
    workloads: {
      p3: {
        memorySnapshots: [
          { totalWasmBytes: 4_000_000 },
          { totalWasmBytes: 4_000_000 },
        ],
      },
    },
  };

  // (a) Mixed: neutral/near has recurring rAF while synthetic outside is clean -> MUST FAIL
  const mixedManifest = {
    schemaVersion: "2.0",
    savedTraces: [
      {
        relPath: "traces/p3-idle-neutral.json.gz",
        metadata: {
          kind: "idle-neutral",
          label: "p3-neutral",
          workload: "p3",
          condition: "full-page",
          profile: "desktop-1280",
          visit: 0,
          hitTarget: { descriptor: "div.docs-shell" },
        },
      },
      {
        relPath: "traces/p3-idle-outside.json.gz",
        metadata: {
          kind: "idle-outside",
          label: "p3-outside",
          workload: "p3",
          condition: "full-page",
          profile: "desktop-1280",
          visit: 0,
        },
      },
    ],
  };
  const mixedAnalysis = analyzeRun({
    manifest: mixedManifest,
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  const mixedRest = mixedAnalysis.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(mixedRest.status, "fail");
  assert.match(mixedRest.measured, /pairs 0\/1 pass/);
  assert.match(mixedRest.measured, /neutral\/near: 0\/1 clean, 1 persistent/);
  assert.match(mixedRest.measured, /outside-synthetic: 1\/1 clean/);
  assert.equal(mixedAnalysis.traceAttributions.idlePairs[0].status, "fail");

  const md = renderMarkdownReport({ manifest: mixedManifest, analysis: mixedAnalysis });
  const section7 = md.split("## 7. Trace Analysis & Style Recalculation Initiators")[1].split("## 8.")[0];
  assert.match(section7, /### Idle Traces/);
  assert.match(section7, /### Paired Idle Verification/);
  assert.match(section7, /pointer-neutral/);
  assert.match(section7, /pointer-outside/);
  assert.match(section7, /div\.docs-shell/);

  // (b) Missing-pair negative control: clean outside with no matching neutral -> FAIL
  const missingPairAnalysis = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p2-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  const missingRest = missingPairAnalysis.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(missingRest.status, "fail");
  assert.match(missingRest.reason, /missing neutral pair/i);

  // (c) Wrong-profile negative control: neutral on desktop-1280, outside on mobile-390-touch -> NEVER pair, FAIL
  const wrongProfileAnalysis = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p2-idle-neutral.json.gz",
          metadata: {
            kind: "idle-neutral",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
        {
          relPath: "traces/p2-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p2",
            condition: "full-gallery",
            profile: "mobile-390-touch",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  const wrongProfileRest = wrongProfileAnalysis.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(wrongProfileRest.status, "fail");
  assert.equal(wrongProfileAnalysis.traceAttributions.idlePairs.length, 2);
  assert.equal(wrongProfileAnalysis.traceAttributions.idleSummary.pairs.complete, 0);

  // (d) Failed capture negative control -> FAIL
  const failedCaptureAnalysis = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p2-idle-neutral.json.gz",
          metadata: {
            kind: "idle-neutral",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
        {
          relPath: "traces/p2-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => {
      if (relPath.includes("outside")) throw new Error("corrupt gzip");
      return tracesByPath[relPath];
    },
  });
  const failedCapRest = failedCaptureAnalysis.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(failedCapRest.status, "fail");
  assert.match(failedCapRest.reason, /failed idle capture/i);

  // (e) Settling tail is separated from persistent callbacks, yet still fails when unattributed
  const settlingAnalysis = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p1-idle-neutral.json.gz",
          metadata: {
            kind: "idle-neutral",
            workload: "p1",
            condition: "isolated",
            profile: "desktop-1280",
            visit: 0,
          },
        },
        {
          relPath: "traces/p1-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p1",
            condition: "isolated",
            profile: "desktop-1280",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  const neutralSettling = settlingAnalysis.traceAttributions.idleVerdicts.find(
    (v) => v.idleMode === "pointer-neutral",
  );
  assert.equal(neutralSettling.callbackPattern, "settling-tail");
  assert.equal(neutralSettling.hasRecurringRaf, true);
  assert.equal(settlingAnalysis.budgets.find((b) => b.id === "restAndLifetime").status, "fail");
  assert.match(
    settlingAnalysis.budgets.find((b) => b.id === "restAndLifetime").measured,
    /1 settling/,
  );

  // (f) Unverified attribution fails; verified positive clock attribution passes transparently
  const unverifiedAttr = analyzeIdleTrace(parseTrace(breathingTrace), {
    intentionalAttribution: { kind: "clock", selector: ".timer" },
  });
  assert.equal(unverifiedAttr.attributedIntentional, false);

  const attributedPass = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p3-idle-neutral.json.gz",
          metadata: {
            kind: "idle-neutral",
            workload: "p3",
            condition: "full-page",
            profile: "desktop-1280",
            visit: 0,
            intentionalAttribution: {
              verified: true,
              kind: "clock",
              selector: '[aria-label*="remaining"]',
              evidence: "live countdown timer ticking",
            },
          },
        },
        {
          relPath: "traces/p3-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p3",
            condition: "full-page",
            profile: "desktop-1280",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  const attrRest = attributedPass.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(attrRest.status, "pass");
  assert.match(attrRest.measured, /1 attributed/);

  // (g) Clean exact pair passes
  const cleanPair = analyzeRun({
    manifest: {
      schemaVersion: "2.0",
      savedTraces: [
        {
          relPath: "traces/p2-idle-neutral.json.gz",
          metadata: {
            kind: "idle-neutral",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
        {
          relPath: "traces/p2-idle-outside.json.gz",
          metadata: {
            kind: "idle-outside",
            workload: "p2",
            condition: "full-gallery",
            profile: "desktop-1280",
            visit: 0,
          },
        },
      ],
    },
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  assert.equal(cleanPair.budgets.find((b) => b.id === "restAndLifetime").status, "pass");

  // (h) Legacy-only idle (pointer-near, recurring rAF) still fails identically to before
  const legacyManifest = {
    savedTraces: [
      { relPath: "traces/p3-idle.json.gz", metadata: { kind: "idle", label: "p3-near" } },
    ],
  };
  const legacyAnalysis = analyzeRun({
    manifest: legacyManifest,
    rawResults,
    traceLoader: (relPath) => tracesByPath[relPath],
  });
  assert.equal(legacyAnalysis.traceAttributions.idleVerdicts.length, 1);
  assert.equal(legacyAnalysis.traceAttributions.idleVerdicts[0].idleMode, "pointer-near");

  const legacyRest = legacyAnalysis.budgets.find((b) => b.id === "restAndLifetime");
  assert.equal(legacyRest.status, "fail");
  assert.equal(legacyRest.measured, "0/1 idle traces clean");
  assert.equal(legacyRest.reason, "Detected 1 idle trace(s) with recurring rAF.");
});

test("computeSessionWindowCls and report clearly separate accumulated layout shifts from session-window CLS", () => {
  const entries = [
    { startTime: 100, value: 0.12, hadRecentInput: false },
    { startTime: 400, value: 0.08, hadRecentInput: false },
    // Recent input excluded from both.
    { startTime: 500, value: 0.5, hadRecentInput: true },
    // Gap > 1000ms starts a new session window.
    { startTime: 2000, value: 0.15, hadRecentInput: false },
  ];
  assert.ok(Math.abs(computeSessionWindowCls(entries) - 0.2) < 1e-9);

  const analysis = analyzeRun({
    manifest: { schemaVersion: "2.0" },
    rawResults: {
      workloads: {
        p2: {
          coldLoads: [
            {
              profile: "mobile-390-touch",
              condition: "full-gallery",
              cls: 0.35,
              accumulatedLayoutShift: 0.35,
              sessionWindowCls: 0.2,
            },
            {
              profile: "desktop-1280",
              condition: "full-gallery",
              cls: 1.01, // legacy record without sessionWindowCls
            },
          ],
          companionChecks: [
            {
              profile: "mobile-390-touch",
              condition: "full-gallery",
              clsAfterScroll: 0.35,
              accumulatedLayoutShiftAfterScroll: 0.35,
              sessionWindowClsAfterScroll: 0.2,
              passed: true,
              skipped: false,
            },
          ],
        },
      },
    },
  });
  const mob = analysis.coldLoading.find((c) => c.profile === "mobile-390-touch");
  const desk = analysis.coldLoading.find((c) => c.profile === "desktop-1280");
  assert.equal(mob.accumulatedLayoutShift.median, 0.35);
  assert.equal(mob.sessionWindowCls.median, 0.2);
  assert.equal(desk.accumulatedLayoutShift.median, 1.01);
  assert.equal(desk.sessionWindowCls.median, null);

  const md = renderMarkdownReport({ manifest: { schemaVersion: "2.0" }, analysis });
  assert.match(md, /Accum\. shift sum med/);
  assert.match(md, /Session-window CLS med/);
  assert.match(md, /Accum\. shift sum after scroll/);
  assert.match(md, /Session-window CLS after scroll/);
  assert.match(md, /0\.350/);
  assert.match(md, /0\.200/);
});

test("resolveDocsBundle enforces explicit provenance, rejects wrong digests and DOCS_REQUIRED without bundle, and never scans unrelated caches", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-prov-"));
  try {
    const bundleDir = path.join(tmp, "bundle");
    fs.mkdirSync(path.join(bundleDir, "assets"), { recursive: true });
    fs.mkdirSync(path.join(bundleDir, "embed", "assets"), { recursive: true });
    fs.writeFileSync(path.join(bundleDir, "index.html"), "<html></html>");
    fs.writeFileSync(path.join(bundleDir, "embed", "index.html"), "<html></html>");
    const hostBytes = Buffer.from("host-wasm-bytes");
    const embedBytes = Buffer.from("embed-wasm-bytes");
    fs.writeFileSync(path.join(bundleDir, "assets", "docs_bg-abc.wasm"), hostBytes);
    fs.writeFileSync(path.join(bundleDir, "embed", "assets", "docs-embed_bg-def.wasm"), embedBytes);

    const hostSha = crypto.createHash("sha256").update(hostBytes).digest("hex");
    const embedSha = crypto.createHash("sha256").update(embedBytes).digest("hex");

    // Unit-only without checkout mirror returns null (never scans caches).
    assert.equal(resolveDocsBundle({ env: {}, mirrorPathResolver: () => path.join(tmp, "missing-mirror") }), null);

    // DOCS_REQUIRED=1 without DOCS_PUBLIC_DIR throws.
    assert.throws(
      () => resolveDocsBundle({ env: { DOCS_REQUIRED: "1" }, mirrorPathResolver: () => bundleDir }),
      /DOCS_REQUIRED/,
    );

    // Wrong SHA throws.
    assert.throws(
      () =>
        resolveDocsBundle({
          env: {
            DOCS_PUBLIC_DIR: bundleDir,
            DOCS_REQUIRED: "1",
            DOCS_EXPECTED_HOST_SHA256: "0".repeat(64),
          },
        }),
      /Host wasm SHA-256 mismatch/,
    );
    assert.throws(
      () =>
        resolveDocsBundle({
          env: {
            DOCS_PUBLIC_DIR: bundleDir,
            DOCS_REQUIRED: "1",
            DOCS_EXPECTED_EMBED_SHA256: "f".repeat(64),
          },
        }),
      /Embed wasm SHA-256 mismatch/,
    );

    // Exact match passes.
    const ok = resolveDocsBundle({
      env: {
        DOCS_PUBLIC_DIR: bundleDir,
        DOCS_REQUIRED: "1",
        DOCS_EXPECTED_HOST_SHA256: hostSha,
        DOCS_EXPECTED_EMBED_SHA256: embedSha,
      },
    });
    assert.equal(ok.hostWasmSha256, hostSha);
    assert.equal(ok.embedWasmSha256, embedSha);
    assert.equal(ok.source, "DOCS_PUBLIC_DIR");
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("analyzeIdleTrace ignores historical InteractiveTime markers when classifying settling tails", () => {
  const baseTs = 10_000_000;
  const idleStart = baseTs + 4_500_000;
  const trace = {
    traceEvents: [
      { name: "InteractiveTime", cat: "loading,rail", ph: "I", ts: baseTs, dur: 0 },
      { name: "FireAnimationFrame", cat: "devtools.timeline", ph: "X", ts: idleStart, dur: 500 },
      { name: "FireAnimationFrame", cat: "devtools.timeline", ph: "X", ts: idleStart + 16_000, dur: 500 },
      { name: "FireAnimationFrame", cat: "devtools.timeline", ph: "X", ts: idleStart + 33_000, dur: 500 },
      { name: "FireAnimationFrame", cat: "devtools.timeline", ph: "X", ts: idleStart + 100_000, dur: 500 },
      { name: "RunTask", cat: "toplevel", ph: "X", ts: idleStart + 1_000_000, dur: 100 },
    ],
  };
  const analyzed = analyzeIdleTrace(trace);
  assert.ok(analyzed.durationMs >= 1000 && analyzed.durationMs < 1100, `unexpected durationMs=${analyzed.durationMs}`);
  assert.equal(analyzed.fireAnimationFrameCount, 4);
  assert.equal(analyzed.hasRecurringRaf, true);
  assert.equal(analyzed.callbackPattern, "settling-tail");
});

test("analyzeRun splits desktop vs emulated touch vs CPU stress and never counts emulation or throttling as physical device acceptance", () => {
  const touchOnlyManifest = {
    schemaVersion: "2.0",
    environment: {
      browser: { name: "chromium", version: "159", hardwareAccelerated: true },
      cpuThrottleRate: 1,
      display: { refreshHz: 60 },
    },
  };
  const touchOnlyRaw = {
    workloads: {
      p3: {
        assertions: [{ name: "ok", passed: true }],
        interactions: [
          {
            profile: "mobile-390-touch",
            condition: "full-page",
            controlScope: "embed",
            controlName: "embed-rhythm-select",
            phase: "warm",
            eventTimingDurationMs: 96,
            usableMenuMs: 45.4,
            passed: true,
          },
        ],
      },
    },
  };
  const touchRes = analyzeRun({ manifest: touchOnlyManifest, rawResults: touchOnlyRaw });
  const touchBudgets = new Map(touchRes.budgets.map((b) => [b.id, b]));
  assert.equal(touchBudgets.get("firstVisibleResponseDesktop").status, "unverified");
  assert.equal(touchBudgets.get("menuUsableDesktop").status, "unverified");
  assert.equal(touchBudgets.get("firstVisibleResponseLowerEnd").status, "unverified");
  assert.equal(touchBudgets.get("menuUsableLowerEnd").status, "unverified");
  assert.equal(touchBudgets.get("emulatedTouchDiagnostic").status, "unverified");
  assert.match(touchBudgets.get("emulatedTouchDiagnostic").measured, /96 ms ET/);
  assert.equal(touchRes.interactionBudgetsByClass["desktop-hw"].groupCount, 0);
  assert.equal(touchRes.interactionBudgetsByClass["emulated-touch"].worstWarmEventTimingP95Ms, 96);

  const mixedRaw = {
    workloads: {
      p3: {
        assertions: [{ name: "ok", passed: true }],
        interactions: [
          {
            profile: "desktop-1280",
            condition: "full-page",
            controlScope: "embed",
            controlName: "menu",
            phase: "warm",
            eventTimingDurationMs: 32,
            usableMenuMs: 24,
            passed: true,
          },
          {
            profile: "mobile-320-touch",
            condition: "full-page",
            controlScope: "embed",
            controlName: "menu",
            phase: "warm",
            eventTimingDurationMs: 96,
            usableMenuMs: 48,
            passed: true,
          },
          {
            profile: "desktop-cpu4x",
            condition: "full-page",
            controlScope: "embed",
            controlName: "menu",
            phase: "warm",
            eventTimingDurationMs: 240,
            usableMenuMs: 176,
            passed: true,
          },
        ],
      },
    },
  };
  const mixedRes = analyzeRun({ manifest: touchOnlyManifest, rawResults: mixedRaw });
  const mixedBudgets = new Map(mixedRes.budgets.map((b) => [b.id, b]));
  assert.equal(mixedBudgets.get("firstVisibleResponseDesktop").status, "pass");
  assert.equal(mixedBudgets.get("firstVisibleResponseDesktop").measured, "32 ms");
  assert.equal(mixedBudgets.get("menuUsableDesktop").status, "pass");
  assert.equal(mixedBudgets.get("firstVisibleResponseLowerEnd").status, "unverified");
  assert.equal(mixedBudgets.get("emulatedTouchDiagnostic").status, "unverified");
  assert.equal(mixedBudgets.get("cpuStressDiagnostic").status, "unverified");
  assert.match(mixedBudgets.get("cpuStressDiagnostic").measured, /240 ms ET/);

  const md = renderMarkdownReport({ manifest: touchOnlyManifest, analysis: mixedRes });
  assert.match(md, /Interaction Summary by Environment Class/);
  assert.match(md, /emulated-touch/);
  assert.match(md, /cpu-stress/);
});

test("analyzeRun exposes rejectedRuns separately and fails incomplete interactions claiming passed", () => {
  const raw = {
    workloads: {
      p3: {
        assertions: [{ name: "primary-control-ready", passed: true }],
        interactions: [
          {
            workload: "p3",
            profile: "desktop-1280",
            condition: "full-page",
            controlName: "sort-notes",
            phase: "warm",
            dismissMode: "escape",
            assertions: { controlPresent: true, opened: true, dismissed: null },
            passed: true,
          },
        ],
        rejectedRuns: [
          {
            workload: "p3",
            profile: "desktop-cpu4x",
            condition: "full-page",
            visit: 2,
            stage: "sort-notes-dropdown-menu",
            reason: "Timeout 4000ms exceeded",
          },
        ],
      },
    },
  };
  const res = analyzeRun({ manifest: { schemaVersion: "2.0" }, rawResults: raw });
  assert.equal(res.assertionsSummary.passed, 1);
  assert.equal(res.assertionsSummary.failed, 0);
  assert.equal(res.rejectedRunCount, 1);
  assert.equal(res.rejectedRuns[0].stage, "sort-notes-dropdown-menu");
  assert.equal(res.incompleteInteractions.length, 1);
  assert.equal(res.incompleteInteractions[0].claimedPassed, true);
  assert.ok(res.failures.some((f) => f.source === "rejected-run"));
  assert.ok(res.failures.some((f) => f.source === "incomplete-interaction"));
  const fidelity = res.budgets.find((b) => b.id === "functionalFidelity");
  assert.equal(fidelity.status, "fail");
  assert.match(fidelity.measured, /1 rejected run\(s\)/);
  assert.match(fidelity.measured, /1 incomplete interaction\(s\)/);

  const md = renderMarkdownReport({ manifest: { schemaVersion: "2.0" }, analysis: res });
  assert.match(md, /## Rejected Runs & Incomplete Interactions/);
  assert.match(md, /sort-notes-dropdown-menu/);
  assert.match(md, /dismiss outcome missing/);
});

const desktopManifest = { environment: { browser: { hardwareAccelerated: true } } };

function analyzeActions(interactions, rejectedRuns = []) {
  return analyzeRun({
    manifest: desktopManifest,
    rawResults: {
      workloads: {
        p3: { interactions, rejectedRuns, assertions: [{ name: "ready", passed: true }] },
      },
    },
  });
}

function selectAction(visit, rep, duration, overrides = {}) {
  return {
    profile: "desktop-1280",
    condition: "full-page",
    controlScope: "embed",
    controlName: "embed-rhythm-select",
    phase: "warm",
    motionState: "settled",
    inputKind: "pointer",
    visit,
    rep,
    passed: true,
    timings: { eventTimingDurationMs: duration, usableMenuMs: duration },
    ...overrides,
  };
}

test("slow traced actions cannot change ordinary distributions, comparisons, outliers or latency budgets", () => {
  const ordinary = [
    selectAction(0, 0, 40),
    selectAction(0, 1, 24, { traced: false }),
    selectAction(1, 0, 48),
    selectAction(1, 1, 32),
    selectAction(0, 0, 16, { condition: "isolated" }),
  ];
  const baseline = analyzeActions(ordinary);
  const result = analyzeActions([selectAction(0, 0, 1200, { traced: true }), ...ordinary]);
  assert.deepEqual(result.interactions, baseline.interactions);
  assert.deepEqual(result.comparisons, baseline.comparisons);
  assert.equal(result.comparisons.length, 1);
  assert.deepEqual(result.interactionBudgetsByClass, baseline.interactionBudgetsByClass);
  assert.deepEqual(result.budgets, baseline.budgets);
  for (const id of ["firstVisibleResponseDesktop", "menuUsableDesktop"]) {
    assert.equal(result.budgets.find((b) => b.id === id).status, "pass");
  }
  const g = result.interactions[0];
  assert.equal(g.sampleCount, 4);
  assert.equal(g.eventTimingMatchedCount, 4);
  assert.ok(Math.abs(g.eventTimingDurationMs.p95 - 46.8) < 1e-6);
  assert.deepEqual(g.outliers, []);
  const diff = compareRuns({ baselineAnalysis: baseline, candidateAnalysis: result });
  assert.equal(diff.interactionComparisons.length, 2);
  for (const row of diff.interactionComparisons) assert.equal(row.eventTimingDurationMs.p95DeltaMs, 0);

  assert.equal(result.tracedInteractions.length, 1);
  const trace = result.tracedInteractions[0];
  assert.equal(trace.sampleCount, 1);
  assert.equal(trace.eventTimingDurationMs.p95, 1200);
  assert.equal(trace.outliers[0].value, 1200);
  const md = renderMarkdownReport({ analysis: result });
  const [ordinaryText, diagnostics] = md.split("### Traced interactions (diagnostic only)");
  assert.doesNotMatch(ordinaryText, /1200\.0/);
  assert.match(diagnostics, /1200\.0/);
  assert.match(ordinaryText, /Ordinary actions \*\*5\*\*.*Traced diagnostics \*\*1\*\*/);
});

test("trace-only groups and missing ordinary timings cannot establish a latency pass", () => {
  const trace = selectAction(0, 0, 16, { traced: true });
  const only = analyzeActions([trace]);
  assert.deepEqual(only.interactions, []);
  assert.deepEqual(only.comparisons, []);
  assert.equal(only.interactionBudgetsByClass["desktop-hw"].groupCount, 0);
  const md = renderMarkdownReport({ analysis: only });
  assert.match(md, /No ordinary interaction samples/);
  assert.match(md, /Traced interactions \(diagnostic only\)/);
  const mixed = analyzeActions([trace, selectAction(0, 0, null), selectAction(1, 1, null, {
    condition: "isolated",
    timings: { rafCallbackProxyMs: 12, eventTimingMatched: false },
  })]);
  for (const result of [only, mixed]) {
    for (const id of ["firstVisibleResponseDesktop", "menuUsableDesktop"]) {
      assert.equal(result.budgets.find((b) => b.id === id).status, "unverified");
    }
  }
  for (const g of mixed.interactions) {
    assert.equal(g.eventTimingMissingCount, 1);
    const et = g.openings[0].eventTimingDurationMs;
    assert.equal(et.missingCount, 1);
    assert.equal(et.median, null);
    assert.equal(et.p95, null);
    assert.equal(et.worstVisit, null);
    assert.equal(et.maxVisit, null);
  }
});

test("traced failures, incomplete attempts and rejected traces each fail fidelity independently", () => {
  const ordinary = selectAction(0, 0, 32);
  const trace = selectAction(0, 0, null, { traced: true });
  const failed = analyzeActions([ordinary, { ...trace, passed: false, failureReason: "missed tap" }]);
  const incomplete = analyzeActions([ordinary, {
    ...trace, assertions: { controlPresent: true, opened: null },
  }]);
  const rejected = analyzeActions([ordinary], [{ stage: "trace", visit: 0, reason: "trace timeout" }]);
  for (const result of [failed, incomplete, rejected]) {
    assert.equal(result.assertionsSummary.passed, 1);
    assert.equal(result.interactions[0].sampleCount, 1);
    assert.equal(result.budgets.find((b) => b.id === "functionalFidelity").status, "fail");
    assert.ok(result.failures.length > 0);
  }
  assert.equal(failed.tracedInteractions[0].failedCount, 1);
  assert.equal(failed.failures[0].traced, true);
  assert.equal(failed.failures[0].message, "missed tap");
  assert.equal(incomplete.incompleteInteractions[0].traced, true);
  assert.equal(incomplete.failures[0].source, "incomplete-interaction");
  assert.equal(rejected.rejectedRunCount, 1);
  assert.equal(rejected.failures[0].source, "rejected-run");
});

test("P3 Select separates first openings from Weekly even out of order with missing observations", () => {
  const result = analyzeActions([
    selectAction(1, undefined, 32, { markName: "p3-desktop-1280-full-gallery-select-weekly" }),
    selectAction(0, 0, 64, {
      timings: {
        eventTimingDurationMs: 64, inputDelayMs: 4, processingDurationMs: 36,
        presentationDelayMs: 24, usableMenuMs: 23,
      },
    }),
    selectAction(2, undefined, 40, { markName: "p3-desktop-1280-full-gallery-select-open" }),
    selectAction(1, 0, 48),
    selectAction(0, 1, 24),
    selectAction(2, 1, null),
    selectAction(3, undefined, 88),
  ]);
  const group = result.interactions[0];
  const byKind = new Map(group.openings.map((o) => [o.kind, o]));
  assert.equal(byKind.get("unknown").sampleCount, 1);
  const first = byKind.get("first-open");
  assert.equal(first.sampleCount, 3);
  assert.equal(first.eventTimingDurationMs.median, 48);
  assert.ok(Math.abs(first.eventTimingDurationMs.p95 - 62.4) < 1e-6);
  assert.equal(first.eventTimingDurationMs.max, 64);
  assert.equal(first.eventTimingDurationMs.maxVisit, 0);
  assert.deepEqual(first.eventTimingDurationMs.worstVisit, { visit: 0, median: 64, count: 1 });
  assert.equal(first.inputDelayMs.median, 4);
  assert.equal(first.processingDurationMs.median, 36);
  assert.equal(first.presentationDelayMs.median, 24);
  assert.equal(first.usableMenuMs.median, 40); // 23, 40, 48
  const repeat = byKind.get("repeat-open");
  assert.equal(repeat.sampleCount, 3);
  assert.equal(repeat.eventTimingDurationMs.missingCount, 1);
  assert.equal(repeat.eventTimingDurationMs.median, 28);
  assert.equal(repeat.eventTimingDurationMs.maxVisit, 1);
  const md = renderMarkdownReport({ analysis: result });
  assert.match(md, /first-open \| 3\/3 · 48\.0 \/ 62\.4 \/ 64\.0 \(visit 0\)/);
  assert.match(md, /repeat-open \| 2\/3 · 28\.0/);
});

test("the slowest repeat can occur outside the visit with the highest median", () => {
  const host = { controlScope: "host", controlName: "host-variant-select" };
  const result = analyzeActions([
    selectAction(0, 0, 16, host),
    selectAction(0, 1, 16, host),
    selectAction(0, 2, 240, host),
    selectAction(1, 0, 48, host),
    selectAction(1, 1, 64, host),
    selectAction(1, 2, null, host),
  ]);
  const et = result.interactions[0].openings[0].eventTimingDurationMs;
  assert.equal(et.maxVisit, 0);
  assert.equal(et.maxRep, 2);
  assert.deepEqual(et.worstVisit, { visit: 1, median: 56, count: 2 });
  assert.equal(et.outliers[0].value, 240);
});

test("opening attempts follow setup, motion and phase semantics even when rep is zero", () => {
  const action = (workload, controlName, phase, inputKind = "pointer") =>
    selectAction(0, 0, 24, { workload, controlName, phase, inputKind });
  const result = analyzeActions([
    action("p1", "host-variant-select", "mid-motion"),
    action("p1", "host-variant-select", "first-input"),
    action("p2", "host-variant-select", "first-input"),
    action("p2", "host-background-picker", "first-input", "touch"),
    action("p2", "host-background-picker", "warm", "keyboard"),
    action("p3", "host-variant-select", "first-input"),
    action("p3", "host-variant-select", "warm"),
    action("p3", "sort-notes-dropdown-menu", "first-input"),
    action("p3", "sort-notes-dropdown-menu", "warm"),
    action("p3", "sort-notes-dropdown-menu", "collision"),
    action("p3", "embed-menubar", "warm"),
  ]);
  assert.deepEqual(result.interactions.map((g) => g.openings[0].kind), [
    "first-open", "repeat-open", "repeat-open", "first-open", "repeat-open",
    "first-open", "repeat-open", "first-open", "repeat-open", "repeat-open", "repeat-open",
  ]);
});

test("legacy shared pre-scroll snapshots and companion results recover from exact copies only", () => {
  const shared = { readyEmbedFrames: 1, compactDeferredPlaceholders: 6, totalWasmBytes: 8192 };
  const detail = { workload: "p1", profile: "desktop-1280", condition: "full-gallery", visit: 0, passed: true };
  const legacy = { ...detail, preScrollSnapshot: "[Circular]", memorySnapshot: "[Circular]" };
  const analyze = (coldLoads, record = detail) => analyzeRun({
    rawResults: { workloads: { p1: {
      coldLoads,
      assertions: [{ name: "post-scroll-companions-ready", passed: true, detail: record }],
      companionChecks: ["[Circular]"],
    } } },
  });
  const live = { ...legacy, primaryReadiness: { preScrollSnapshot: shared, preScrollMemory: { totals: shared } } };
  const result = analyze([live]);
  assert.equal(result.coldLoading[0].preScrollDeferredPlaceholders.median, 6);
  assert.equal(result.coldLoading[0].totalWasmBytes.median, 8192);
  assert.equal(result.companionChecks[0].passCount, 1);
  assert.equal(result.budgets.find((b) => b.id === "resourceScope").status, "pass");
  const missing = analyze([legacy], "[Circular]");
  assert.equal(missing.coldLoading[0].preScrollReadyEmbedFrames.median, null);
  assert.equal(missing.companionChecks.length, 0);
  for (const attempt of [missing, analyze([live, legacy])]) {
    assert.equal(attempt.budgets.find((b) => b.id === "resourceScope").status, "unverified");
  }
  const eager = { ...legacy, preScrollSnapshot: { readyEmbedFrames: 2 } };
  assert.equal(analyze([live, live, eager]).budgets.find((b) => b.id === "resourceScope").status, "fail");
});

test("a first-only visit cannot establish a warm budget, including a fresh Composition visit", () => {
  const first = selectAction(0, 0, 320);
  const actions = analyzeActions([first, selectAction(0, 1, 32)]);
  assert.equal(actions.interactionBudgetsByClass["desktop-hw"].worstWarmEventTimingP95Ms, 32);
  const fresh = { ...first, workload: "p2", controlName: "host-variant-select", opening: "first-open", phase: "first-input" };
  const result = analyzeActions([first, fresh]);
  assert.equal(result.budgets.find((b) => b.id === "firstVisibleResponseDesktop").status, "unverified");
  assert.ok(result.interactions.every((g) => g.openings[0].kind === "first-open"));
});
