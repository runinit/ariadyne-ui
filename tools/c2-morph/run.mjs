#!/usr/bin/env node
// Standalone Phase 9.2C C2 morph scaling benchmark runner.
// Strictly separate from tools/perf/; reuses tools/browser.mjs only.
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";
import { execFileSync } from "node:child_process";
import { launchBrowser, serveDir } from "../browser.mjs";
import { SCALE_COUNTS, SCALE_VISIBLE, SCALE_ACTIVES, SCALE_ACTIVITY_MS, evaluateScaleCase } from "./scale.mjs";

const VIEWPORT = { width: 1280, height: 900 };
const NEUTRAL_POINT = { x: 1278, y: 2 };
const WARMUP_MS = 400;
const MEASURE_MS = 1500;
const NEUTRAL_WAIT_MS = 1500;
const IDLE_WINDOW_MS = 1000;
const PRESENTATION_NOTE =
  "missing — no PipelineReporter presented-frame tracks; callback counts do not establish displayed frames";

const TRACE_CATEGORIES = [
  "devtools.timeline",
  "blink.user_timing",
  "v8.execute",
  "disabled-by-default-devtools.timeline",
  "disabled-by-default-devtools.timeline.frame",
  "disabled-by-default-devtools.timeline.stack",
  "disabled-by-default-devtools.timeline.invalidationTracking",
  "cc",
  "gpu",
];

function parseArgs(argv) {
  const args = {
    dir: null,
    mode: null,
    gpu: "hardware",
    seed: 20261227,
    outDir: null,
    scale: null,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const tok = argv[i];
    if (!tok.startsWith("--")) throw new Error(`Unexpected argument: ${tok}`);
    if (tok === "--only-500") {
      args.only500 = true;
      continue;
    }
    if (tok === "--scale" || tok.startsWith("--scale=")) {
      args.scale = tok === "--scale" ? SCALE_COUNTS : [Number(tok.slice(8))];
      if (!args.scale.every((n) => SCALE_COUNTS.includes(n))) {
        throw new Error(`--scale expects one of ${SCALE_COUNTS.join(", ")}`);
      }
      continue;
    }
    const eq = tok.indexOf("=");
    const key = eq === -1 ? tok.slice(2) : tok.slice(2, eq);
    const val = eq === -1 ? argv[++i] : tok.slice(eq + 1);
    if (key === "dir") args.dir = val;
    else if (key === "mode") args.mode = val;
    else if (key === "gpu") args.gpu = val;
    else if (key === "seed") args.seed = Number(val);
    else if (key === "out-dir") args.outDir = val;
    else throw new Error(`Unknown flag: --${key}`);
  }
  if (!args.dir) throw new Error("--dir=<gallery-public-dir> is required");
  if (args.mode !== "diagnostic" && args.mode !== "uninstrumented") {
    throw new Error("--mode must be 'diagnostic' or 'uninstrumented'");
  }
  if (args.scale && args.only500) throw new Error("--scale conflicts with --only-500");
  if (args.scale && args.mode !== "diagnostic") {
    throw new Error("--scale requires --mode=diagnostic");
  }
  if (args.gpu !== "hardware" && args.gpu !== "software") {
    throw new Error("--gpu must be 'hardware' or 'software'");
  }
  if (!Number.isSafeInteger(args.seed)) throw new Error("--seed must be an integer");
  if (!args.outDir) throw new Error("--out-dir=<path> is required");
  return args;
}

function quantileR7(values, q) {
  const clean = values.filter((v) => typeof v === "number" && Number.isFinite(v)).sort((a, b) => a - b);
  if (clean.length === 0) return null;
  if (clean.length === 1) return Number(clean[0].toFixed(3));
  const pos = (clean.length - 1) * q;
  const lo = Math.floor(pos);
  const hi = Math.ceil(pos);
  const frac = pos - lo;
  return Number((clean[lo] + (clean[hi] - clean[lo]) * frac).toFixed(3));
}

function summarizeSeries(values) {
  const clean = values.filter((v) => typeof v === "number" && Number.isFinite(v));
  if (clean.length === 0) {
    return { count: 0, sum: 0, p50: null, p95: null, max: null, gt16_7ms: 0, gt50ms: 0 };
  }
  const sum = clean.reduce((a, b) => a + b, 0);
  return {
    count: clean.length,
    sum: Number(sum.toFixed(3)),
    p50: quantileR7(clean, 0.5),
    p95: quantileR7(clean, 0.95),
    max: Number(Math.max(...clean).toFixed(3)),
    gt16_7ms: clean.filter((v) => v > 16.7).length,
    gt50ms: clean.filter((v) => v > 50.0).length,
  };
}

function inspectBundleWasm(dir) {
  const assetsDir = path.join(path.resolve(dir), "assets");
  const wasmFiles = fs.readdirSync(assetsDir).filter((f) => f.endsWith(".wasm"));
  if (wasmFiles.length !== 1) {
    throw new Error(`Expected exactly 1 .wasm file in ${assetsDir}, found ${wasmFiles.length}: ${wasmFiles.join(", ")}`);
  }
  const file = wasmFiles[0];
  const buf = fs.readFileSync(path.join(assetsDir, file));
  return {
    file,
    bytes: buf.byteLength,
    gzip9Bytes: zlib.gzipSync(buf, { level: 9 }).byteLength,
    sha256: crypto.createHash("sha256").update(buf).digest("hex"),
  };
}

function detectCompetingProcesses() {
  try {
    const out = execFileSync("pgrep", ["-af", "cargo|rustc|dx|wasm-opt"], { encoding: "utf8" });
    return out
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter(Boolean)
      .filter((l) => !l.includes("pgrep") && !l.startsWith(`${process.pid} `))
      .filter((l) => /(?:^|[\s"'/])(?:cargo|rustc|dx|wasm-opt)(?=$|[\s"'])/.test(l));
  } catch {
    return [];
  }
}

async function launchForGpu(gpu) {
  if (gpu === "software") {
    return launchBrowser({
      args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    });
  }
  return launchBrowser({
    args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
  });
}

async function probeGpu(page) {
  return page.evaluate(() => {
    const c = document.createElement("canvas");
    const gl = c.getContext("webgl2") || c.getContext("webgl");
    if (!gl) return { renderer: null, vendor: null, hardwareAccelerated: false };
    const ext = gl.getExtension("WEBGL_debug_renderer_info");
    const renderer = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
    const vendor = ext ? gl.getParameter(ext.UNMASKED_VENDOR_WEBGL) : gl.getParameter(gl.VENDOR);
    const text = String(renderer ?? "");
    return {
      renderer: text,
      vendor: String(vendor ?? ""),
      hardwareAccelerated: text.length > 0 && !/swiftshader|llvmpipe|software/i.test(text),
    };
  });
}

async function startTrace(cdp) {
  await cdp.send("Tracing.start", {
    categories: TRACE_CATEGORIES.join(","),
    transferMode: "ReturnAsStream",
  });
}

async function stopTrace(cdp) {
  const streamPromise = new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error("Tracing.tracingComplete timed out")), 30000);
    cdp.once("Tracing.tracingComplete", (ev) => {
      clearTimeout(timeout);
      resolve(ev.stream);
    });
  });
  await cdp.send("Tracing.end");
  const stream = await streamPromise;
  const chunks = [];
  while (true) {
    const res = await cdp.send("IO.read", { handle: stream, size: 1024 * 1024 });
    chunks.push(res.data);
    if (res.eof) break;
  }
  await cdp.send("IO.close", { handle: stream });
  return JSON.parse(chunks.join(""));
}

function summarizeTraceWindow(traceData, startMarkName, endMarkName) {
  const events = traceData.traceEvents ?? [];
  const startMark = events.find(
    (e) => e.cat?.includes("blink.user_timing") && e.name === startMarkName,
  );
  const endMark = events.find(
    (e) => e.cat?.includes("blink.user_timing") && e.name === endMarkName,
  );
  if (!startMark || !endMark) {
    return { missingMarks: true, startFound: Boolean(startMark), endFound: Boolean(endMark) };
  }
  const t0 = startMark.ts;
  const t1 = endMark.ts;
  const tid = startMark.tid;
  const inWin = events.filter((e) => e.tid === tid && e.ph === "X" && e.ts >= t0 && e.ts <= t1);
  const dursMs = (name) => inWin.filter((e) => e.name === name).map((e) => (e.dur ?? 0) / 1000);
  return {
    windowMs: Number(((t1 - t0) / 1000).toFixed(3)),
    fireAnimationFrame: summarizeSeries(dursMs("FireAnimationFrame")),
    updateLayoutTree: summarizeSeries(dursMs("UpdateLayoutTree")),
    layout: summarizeSeries(dursMs("Layout")),
    functionCall: summarizeSeries(dursMs("FunctionCall")),
    hasInvalidations: inWin.filter(
      (e) => e.name === "StyleRecalcInvalidationTracking" && e.args?.data?.reason === "Affected by :has()",
    ).length,
    totalEventsInWindow: inWin.length,
  };
}

async function resetMetrics(page) {
  const prev = await page.getAttribute("#c2-metrics-json", "data-reset-seq");
  await page.evaluate(() => document.getElementById("c2-btn-reset")?.click());
  await page.waitForFunction(
    (oldSeq) => document.getElementById("c2-metrics-json")?.getAttribute("data-reset-seq") !== oldSeq,
    prev,
    { timeout: 5000 },
  );
}

async function snapshotMetrics(page) {
  const prev = await page.getAttribute("#c2-metrics-json", "data-seq");
  await page.evaluate(() => document.getElementById("c2-btn-snapshot")?.click());
  await page.waitForFunction(
    (oldSeq) => document.getElementById("c2-metrics-json")?.getAttribute("data-seq") !== oldSeq,
    prev,
    { timeout: 5000 },
  );
  const text = await page.locator("#c2-metrics-json").textContent();
  return JSON.parse(text || "null");
}

async function collectRafDeltas(page, durationMs) {
  return page.evaluate(
    (ms) =>
      new Promise((resolve) => {
        const deltas = [];
        let prev = null;
        const t0 = performance.now();
        const tick = (now) => {
          if (prev !== null) deltas.push(now - prev);
          prev = now;
          if (now - t0 >= ms) resolve(deltas);
          else requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
      }),
    durationMs,
  );
}

function perFrameRatios(morph) {
  if (!morph || !morph.ticks) return null;
  const t = morph.ticks;
  const div = (n) => Number((n / t).toFixed(3));
  return {
    live_visits_per_tick: div(morph.live_visits),
    rect_reads_per_tick: div(morph.rect_reads),
    style_or_box_reads_per_tick: div(morph.style_or_box_reads),
    body_steps_per_tick: div(morph.body_steps),
    body_steps_computed_per_tick: div(morph.body_steps_computed),
    body_steps_throttled_per_tick: div(morph.body_steps_throttled),
    path_changes_per_tick: div(morph.path_changes),
    path_attr_writes_per_tick: div(morph.path_attr_writes),
    aux_writes_per_tick: div(morph.aux_writes),
    transform_write_attempts_per_tick: div(morph.transform_write_attempts),
    transform_writes_per_tick: div(morph.transform_writes),
    layout_or_repaint_writes_per_tick: div(morph.layout_or_repaint_writes),
    active_host_frames_per_tick: div(morph.active_host_frames),
    visible_host_frames_per_tick: div(morph.visible_host_frames),
    offscreen_host_frames_per_tick: div(morph.offscreen_host_frames),
  };
}

async function getCdpMetricsMap(cdp) {
  const { metrics } = await cdp.send("Performance.getMetrics");
  const map = {};
  for (const m of metrics) map[m.name] = m.value;
  return {
    jsHeapUsedBytes: map.JSHeapUsedSize ?? null,
    jsHeapTotalBytes: map.JSHeapTotalSize ?? null,
    nodes: map.Nodes ?? null,
    jsEventListeners: map.JSEventListeners ?? null,
    layoutCount: map.LayoutCount ?? null,
    recalcStyleCount: map.RecalcStyleCount ?? null,
  };
}

async function checkNeutralGeometry(page) {
  return page.evaluate(
    ({ nx, ny }) => {
      const ctrls = [...document.querySelectorAll("[data-c2-ctrl]")];
      let visible = 0;
      let offscreen = 0;
      let minDist = Infinity;
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      for (const el of ctrls) {
        const r = el.getBoundingClientRect();
        const inView = r.right > 0 && r.left < vw && r.bottom > 0 && r.top < vh;
        if (inView) visible += 1;
        else offscreen += 1;
        const dx = Math.max(r.left - nx, 0, nx - r.right);
        const dy = Math.max(r.top - ny, 0, ny - r.bottom);
        const d = Math.hypot(dx, dy);
        if (d < minDist) minDist = d;
      }
      const ctrl0 = document.getElementById("c2-ctrl-0")?.getBoundingClientRect();
      const ctrl1 = document.getElementById("c2-ctrl-1")?.getBoundingClientRect();
      return {
        total: ctrls.length,
        visible,
        offscreen,
        minNeutralDistancePx: Number(minDist.toFixed(1)),
        ctrl0Rect: ctrl0 ? { x: ctrl0.x, y: ctrl0.y, width: ctrl0.width, height: ctrl0.height } : null,
        ctrl1Top: ctrl1 ? ctrl1.top : null,
        gapBelowCtrl0Px: ctrl0 && ctrl1 ? Number((ctrl1.top - ctrl0.bottom).toFixed(1)) : null,
      };
    },
    { nx: NEUTRAL_POINT.x, ny: NEUTRAL_POINT.y },
  );
}

async function openMorphPage(browser, origin, { count, visible, seed }) {
  const context = await browser.newContext({ viewport: VIEWPORT });
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("Performance.enable");
  const errors = [];
  page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));
  page.on("console", (msg) => {
    if (msg.type() === "error" && !msg.text().includes("_dioxus")) {
      errors.push(`console.error: ${msg.text()}`);
    }
  });
  try {
    await page.goto(`${origin}/?fixture=c2-morph&count=${count}&visible=${visible}&seed=${seed}`, {
      waitUntil: "domcontentloaded",
    });
    // A 5,000-host release mount can exceed the usual 20 s on this fixture.
    const timeout = count > 1000 ? 100000 : 20000;
    const fixture = page.locator("#c2-status[data-c2-count]");
    const reported = Number(await fixture.getAttribute("data-c2-count", { timeout }));
    if (reported !== count) {
      const mounted = await page.locator("[data-c2-ctrl]").count();
      throw new Error(`Requested ${count} hosts, fixture reported ${reported}, observed ${mounted}`);
    }
    await page.waitForFunction(
      (expected) =>
        document.querySelectorAll("[data-c2-ctrl]").length === expected &&
        document.querySelectorAll("[data-c2-ctrl] > svg.v-morph").length === expected,
      count,
      { timeout },
    );
    // Let initial fonts/layout settle.
    await page.waitForTimeout(250);
    return { context, page, cdp, errors };
  } catch (error) {
    await context.close().catch(() => {});
    throw error;
  }
}

async function driveCtrl0PointerPath(page, rect, durationMs) {
  const cx = rect.x + rect.width / 2;
  const cy = rect.y + rect.height / 2;
  const rx = Math.min(28, rect.width * 0.3);
  const ry = Math.min(10, rect.height * 0.25);
  const t0 = Date.now();
  let step = 0;
  while (Date.now() - t0 < durationMs) {
    const angle = (step * 0.37) % (Math.PI * 2);
    const x = cx + Math.cos(angle) * rx;
    const y = cy + Math.sin(angle * 2) * ry;
    await page.mouse.move(x, y);
    step += 1;
    await page.waitForTimeout(16);
  }
  return step;
}

async function runSweepA(browser, origin, args, tracesDir) {
  const counts = args.only500 ? [500] : [10, 100, 500];
  const results = [];
  for (const count of counts) {
    const expectedVisible = Math.min(count, 100);
    const expectedOffscreen = Math.max(0, count - 100);
    const session = await openMorphPage(browser, origin, { count, visible: 100, seed: args.seed });
    try {
      const { page, cdp, errors } = session;
      const geom = await checkNeutralGeometry(page);
      const geometryOk =
        geom.total === count &&
        geom.visible === expectedVisible &&
        geom.offscreen === expectedOffscreen &&
        geom.minNeutralDistancePx >= 150 &&
        (count < 2 || geom.gapBelowCtrl0Px >= 140);

      // Pre-stimulus neutral idle check.
      await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
      await page.waitForTimeout(NEUTRAL_WAIT_MS);
      if (args.mode === "diagnostic") await resetMetrics(page);
      await startTrace(cdp);
      await page.waitForTimeout(IDLE_WINDOW_MS);
      const preIdleTrace = await stopTrace(cdp);
      const preIdleSnap = args.mode === "diagnostic" ? await snapshotMetrics(page) : null;

      // Move inside Control #0 and warm up.
      await page.mouse.move(geom.ctrl0Rect.x + geom.ctrl0Rect.width / 2, geom.ctrl0Rect.y + geom.ctrl0Rect.height / 2);
      await driveCtrl0PointerPath(page, geom.ctrl0Rect, WARMUP_MS);

      const entry = {
        count,
        expectedVisible,
        expectedOffscreen,
        geometry: geom,
        geometryOk,
        preIdle: {
          pageFireAnimationFrameCount: (preIdleTrace.traceEvents ?? []).filter((e) => e.name === "FireAnimationFrame").length,
          morphTicks: preIdleSnap?.morph?.ticks ?? null,
        },
        errors,
      };

      if (args.mode === "diagnostic") {
        await resetMetrics(page);
        const moves = await driveCtrl0PointerPath(page, geom.ctrl0Rect, MEASURE_MS);
        const snap = await snapshotMetrics(page);
        const m = snap?.morph;
        const checks = {
          mountedMatches: m?.mounted_hosts === count,
          liveMatches: m?.live_hosts === count,
          visibleMatches: m?.last_tick_visible_hosts === expectedVisible,
          offscreenMatches: m?.last_tick_offscreen_hosts === expectedOffscreen,
          enoughTicks: (m?.ticks ?? 0) >= 40,
          activeExactly1: m?.last_tick_active_hosts === 1,
          enoughPathChanges: (m?.path_changes ?? 0) >= 20,
        };
        entry.pointerMoves = moves;
        entry.instrumented = snap?.instrumented ?? false;
        entry.morph = m;
        entry.perFrame = perFrameRatios(m);
        entry.activityChecks = checks;
        entry.activityVerified = Object.values(checks).every(Boolean);
      } else {
        // Pass 1: clean rAF deltas without CDP tracing.
        const rafPromise = collectRafDeltas(page, MEASURE_MS);
        const moves = await driveCtrl0PointerPath(page, geom.ctrl0Rect, MEASURE_MS);
        const rafDeltas = await rafPromise;
        entry.pointerMoves = moves;
        entry.rafDeltas = summarizeSeries(rafDeltas);
        entry.perfMetrics = await getCdpMetricsMap(cdp);
      }

      // Post-stimulus neutral idle check.
      await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
      await page.waitForTimeout(NEUTRAL_WAIT_MS);
      if (args.mode === "diagnostic") await resetMetrics(page);
      await startTrace(cdp);
      await page.waitForTimeout(IDLE_WINDOW_MS);
      const idleTrace = await stopTrace(cdp);
      const postIdleSnap = args.mode === "diagnostic" ? await snapshotMetrics(page) : null;
      const idleRafEvents = (idleTrace.traceEvents ?? []).filter((e) => e.name === "FireAnimationFrame").length;
      entry.postIdle = {
        pageFireAnimationFrameCount: idleRafEvents,
        morphTicks: postIdleSnap?.morph?.ticks ?? null,
      };
      results.push(entry);
    } finally {
      await session.context.close().catch(() => {});
    }

    // Separate Pass 2 trace in uninstrumented mode so latency deltas stay untraced.
    if (args.mode === "uninstrumented") {
      const traceSession = await openMorphPage(browser, origin, { count, visible: 100, seed: args.seed });
      try {
        const { page, cdp } = traceSession;
        const geom = await checkNeutralGeometry(page);
        await page.mouse.move(geom.ctrl0Rect.x + geom.ctrl0Rect.width / 2, geom.ctrl0Rect.y + geom.ctrl0Rect.height / 2);
        await driveCtrl0PointerPath(page, geom.ctrl0Rect, WARMUP_MS);
        await startTrace(cdp);
        await page.evaluate(() => performance.mark("c2-sweep-a-start"));
        await driveCtrl0PointerPath(page, geom.ctrl0Rect, MEASURE_MS);
        await page.evaluate(() => performance.mark("c2-sweep-a-end"));
        const traceData = await stopTrace(cdp);
        const traceFile = `sweep-a-count-${count}.trace.json.gz`;
        fs.writeFileSync(path.join(tracesDir, traceFile), zlib.gzipSync(JSON.stringify(traceData)));
        results[results.length - 1].traceFile = `traces/${traceFile}`;
        results[results.length - 1].traceSummary = summarizeTraceWindow(traceData, "c2-sweep-a-start", "c2-sweep-a-end");
      } finally {
        await traceSession.context.close().catch(() => {});
      }
    }
  }
  return results;
}

async function runKeyboardPulseLoop(page, activeCount, durationMs) {
  const t0 = Date.now();
  let pressed = false;
  let pulses = 0;
  while (Date.now() - t0 < durationMs) {
    pressed = !pressed;
    const type = pressed ? "keydown" : "keyup";
    await page.evaluate(
      ({ count, evType }) => {
        for (let i = 0; i < count; i += 1) {
          const el = document.getElementById(`c2-ctrl-${i}`);
          if (el) el.dispatchEvent(new KeyboardEvent(evType, { key: " ", bubbles: true }));
        }
      },
      { count: activeCount, evType: type },
    );
    pulses += 1;
    await page.waitForTimeout(120);
  }
  return { pulses, leftPressed: pressed };
}

async function releaseKeys(page, activeCount) {
  await page.evaluate((count) => {
    for (let i = 0; i < count; i += 1) {
      const el = document.getElementById(`c2-ctrl-${i}`);
      if (el) el.dispatchEvent(new KeyboardEvent("keyup", { key: " ", bubbles: true }));
    }
  }, activeCount);
}

async function runSweepB(browser, origin, args, tracesDir) {
  const activeCounts = [0, 1, 10, 100];
  const count = 500;
  const results = [];

  for (const active of activeCounts) {
    const session = await openMorphPage(browser, origin, { count, visible: 100, seed: args.seed });
    try {
      const { page, cdp, errors } = session;
      const geom = await checkNeutralGeometry(page);
      await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
      await page.waitForTimeout(NEUTRAL_WAIT_MS);

      const entry = { count, active, geometryOk: geom.visible === 100 && geom.offscreen === 400, errors };

      if (active === 0) {
        if (args.mode === "diagnostic") await resetMetrics(page);
        await startTrace(cdp);
        await page.waitForTimeout(MEASURE_MS);
        const traceData = await stopTrace(cdp);
        const fireCount = (traceData.traceEvents ?? []).filter((e) => e.name === "FireAnimationFrame").length;
        const snap = args.mode === "diagnostic" ? await snapshotMetrics(page) : null;
        entry.pageFireAnimationFrameCount = fireCount;
        entry.morph = snap?.morph ?? null;
        entry.activityVerified = fireCount === 0 && (args.mode !== "diagnostic" || snap?.morph?.ticks === 0);
        results.push(entry);
        continue;
      }

      // Warm up active hosts with alternating Space keydown/keyup.
      await runKeyboardPulseLoop(page, active, WARMUP_MS);

      if (args.mode === "diagnostic") {
        await resetMetrics(page);
        const loopInfo = await runKeyboardPulseLoop(page, active, MEASURE_MS);
        const snap = await snapshotMetrics(page);
        const m = snap?.morph;
        const ticks = m?.ticks ?? 0;
        const activeAvg = ticks > 0 ? m.active_host_frames / ticks : 0;
        const pathAvg = ticks > 0 ? m.path_changes / ticks : 0;
        const checks = {
          mountedMatches: m?.mounted_hosts === count,
          liveMatches: m?.live_hosts === count,
          visibleMatches: m?.last_tick_visible_hosts === 100,
          offscreenMatches: m?.last_tick_offscreen_hosts === 400,
          enoughTicks: ticks >= 40,
          lastTickActiveExact: m?.last_tick_active_hosts === active,
          activeAvgOk: activeAvg >= 0.85 * active,
          pathAvgOk: pathAvg >= 0.5 * active,
        };
        entry.pulses = loopInfo.pulses;
        entry.morph = m;
        entry.perFrame = perFrameRatios(m);
        entry.activityChecks = checks;
        entry.activityVerified = Object.values(checks).every(Boolean);
      } else {
        const rafPromise = collectRafDeltas(page, MEASURE_MS);
        const loopInfo = await runKeyboardPulseLoop(page, active, MEASURE_MS);
        const rafDeltas = await rafPromise;
        entry.pulses = loopInfo.pulses;
        entry.rafDeltas = summarizeSeries(rafDeltas);
        entry.perfMetrics = await getCdpMetricsMap(cdp);
      }

      // Release all active keys and verify neutral idle settle.
      await releaseKeys(page, active);
      await page.waitForTimeout(NEUTRAL_WAIT_MS);
      if (args.mode === "diagnostic") await resetMetrics(page);
      await startTrace(cdp);
      await page.waitForTimeout(IDLE_WINDOW_MS);
      const idleTrace = await stopTrace(cdp);
      const idleSnap = args.mode === "diagnostic" ? await snapshotMetrics(page) : null;
      entry.postIdle = {
        pageFireAnimationFrameCount: (idleTrace.traceEvents ?? []).filter((e) => e.name === "FireAnimationFrame").length,
        morphTicks: idleSnap?.morph?.ticks ?? null,
      };
      results.push(entry);
    } finally {
      await session.context.close().catch(() => {});
    }

    if (args.mode === "uninstrumented" && active > 0) {
      const traceSession = await openMorphPage(browser, origin, { count, visible: 100, seed: args.seed });
      try {
        const { page, cdp } = traceSession;
        await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
        await page.waitForTimeout(NEUTRAL_WAIT_MS);
        await runKeyboardPulseLoop(page, active, WARMUP_MS);
        await startTrace(cdp);
        await page.evaluate(() => performance.mark("c2-sweep-b-start"));
        await runKeyboardPulseLoop(page, active, MEASURE_MS);
        await page.evaluate(() => performance.mark("c2-sweep-b-end"));
        await releaseKeys(page, active);
        const traceData = await stopTrace(cdp);
        const traceFile = `sweep-b-active-${active}.trace.json.gz`;
        fs.writeFileSync(path.join(tracesDir, traceFile), zlib.gzipSync(JSON.stringify(traceData)));
        results[results.length - 1].traceFile = `traces/${traceFile}`;
        results[results.length - 1].traceSummary = summarizeTraceWindow(traceData, "c2-sweep-b-start", "c2-sweep-b-end");
      } finally {
        await traceSession.context.close().catch(() => {});
      }
    }
  }
  return results;
}

async function measureScaleDom(page) {
  return page.evaluate(() => {
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const intersects = (el) => {
      const r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0 && r.right > 0 && r.left < vw && r.bottom > 0 && r.top < vh;
    };
    const ctrls = [...document.querySelectorAll("[data-c2-ctrl]")];
    const visibleZone = ctrls.filter((el) => el.getAttribute("data-c2-zone") === "visible");
    const offscreenZone = ctrls.filter((el) => el.getAttribute("data-c2-zone") === "offscreen");
    return {
      total: ctrls.length,
      connected: ctrls.filter((el) => el.isConnected).length,
      viewportIntersecting: ctrls.filter(intersects).length,
      visibleZone: visibleZone.length,
      visibleZoneConnected: visibleZone.filter((el) => el.isConnected).length,
      visibleZoneIntersecting: visibleZone.filter(intersects).length,
      offscreenZone: offscreenZone.length,
      offscreenZoneConnected: offscreenZone.filter((el) => el.isConnected).length,
      offscreenZoneIntersecting: offscreenZone.filter(intersects).length,
    };
  });
}

async function measureScaleScroll(page) {
  // The fixture owns a fixed scroll container. Window scroll is a no-op.
  await resetMetrics(page);
  const positions = await page.evaluate(async () => {
    const container = document.getElementById("c2-status").parentElement;
    const top = document.getElementById("c2-ctrl-0").getBoundingClientRect().top;
    const samples = [];
    for (const y of [10, 0, 10, 0, 10, 0, 10, 0]) {
      container.scrollTo({ top: y, behavior: "instant" });
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const movement = top - document.getElementById("c2-ctrl-0").getBoundingClientRect().top;
      if (container.scrollTop !== y || Math.abs(movement - y) > 0.5) throw new Error("Scroll did not move the host");
      samples.push(movement);
    }
    return samples;
  });
  const { morph } = await snapshotMetrics(page);
  if (!morph?.ticks || !morph.rect_reads) throw new Error("No geometry reads after scroll");
  return { positions, morph };
}

async function runScale(browser, origin, args) {
  const results = [];
  for (const count of args.scale) {
    let session = null;
    const start = performance.now();
    try {
      session = await openMorphPage(browser, origin, { count, visible: SCALE_VISIBLE, seed: args.seed });
      const { page, cdp, errors } = session;
      const setupMs = performance.now() - start;
      await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
      await page.waitForTimeout(NEUTRAL_WAIT_MS);
      for (const active of SCALE_ACTIVES) {
        const entry = { count, visible: SCALE_VISIBLE, active, setupMs };
        try {
          await resetMetrics(page);
          const rafPromise = collectRafDeltas(page, SCALE_ACTIVITY_MS);
          let pulses = 0;
          if (active > 0) {
            const loopInfo = await runKeyboardPulseLoop(page, active, SCALE_ACTIVITY_MS);
            pulses = loopInfo.pulses;
          }
          const rafDeltas = await rafPromise;
          const snap = await snapshotMetrics(page);
          entry.pulses = pulses;
          entry.instrumented = snap?.instrumented ?? false;
          entry.morph = snap?.morph ?? null;
          entry.perFrame = perFrameRatios(entry.morph);
          entry.dom = await measureScaleDom(page);
          entry.perfMetrics = await getCdpMetricsMap(cdp);
          entry.domNodes = await page.evaluate(() => document.getElementsByTagName("*").length);
          entry.frameIntervals = summarizeSeries(rafDeltas);
          if (active === 0) entry.scroll = await measureScaleScroll(page);
          entry.errors = [...errors];
          if (active > 0) await releaseKeys(page, active);
        } catch (err) {
          entry.error = String(err?.message ?? err);
          entry.errors = [...errors];
          if (active > 0) await releaseKeys(page, active).catch(() => {});
        }
        const verdict = evaluateScaleCase({
          expected: { count, visible: SCALE_VISIBLE, active },
          dom: entry.dom,
          morph: entry.morph,
          errors: entry.errors ?? [],
          error: entry.error ?? null,
        });
        entry.verified = verdict.verified;
        entry.mismatches = verdict.mismatches;
        results.push(entry);
        if (active !== SCALE_ACTIVES[SCALE_ACTIVES.length - 1]) {
          await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
          await page.waitForTimeout(NEUTRAL_WAIT_MS);
        }
      }
    } catch (err) {
      const message = String(err?.message ?? err);
      results.push({
        count,
        setupMs: performance.now() - start,
        visible: SCALE_VISIBLE,
        active: null,
        error: message,
        verified: false,
        mismatches: [{ name: "error", expected: null, actual: message }],
      });
    } finally {
      await session?.context.close().catch(() => {});
    }
  }
  return results;
}

async function runSweepC(browser, origin, args) {
  const count = 500;
  const session = await openMorphPage(browser, origin, { count, visible: 100, seed: args.seed });
  try {
    const { page, cdp, errors } = session;
    await cdp.send("HeapProfiler.enable");
    await page.mouse.move(NEUTRAL_POINT.x, NEUTRAL_POINT.y);
    await page.waitForTimeout(400);
    await cdp.send("HeapProfiler.collectGarbage");
    const before = {
      cdp: await getCdpMetricsMap(cdp),
      domNodes: await page.evaluate(() => document.getElementsByTagName("*").length),
      morphSvgs: await page.evaluate(() => document.querySelectorAll("svg.v-morph").length),
      morph: args.mode === "diagnostic" ? (await snapshotMetrics(page))?.morph ?? null : null,
    };

    // The first metrics read itself can install listeners. Keep the original
    // cold sample, then compare like-for-like snapshots after warming the probe.
    const listenerSamples = [];
    const sampleListeners = async (cycles) => {
      await cdp.send("HeapProfiler.collectGarbage");
      const { jsEventListeners } = await getCdpMetricsMap(cdp);
      listenerSamples.push({ cycles, jsEventListeners });
    };
    await sampleListeners(0);
    const t0 = Date.now();
    for (let cycle = 0; cycle < 20; cycle += 1) {
      await page.evaluate(() => document.getElementById("c2-btn-unmount")?.click());
      await page.waitForFunction(
        () =>
          document.querySelectorAll("[data-c2-ctrl]").length === 0 &&
          document.querySelectorAll("svg.v-morph").length === 0,
        undefined,
        { timeout: 10000 },
      );
      await page.evaluate(() => document.getElementById("c2-btn-mount")?.click());
      await page.waitForFunction(
        (expected) =>
          document.querySelectorAll("[data-c2-ctrl]").length === expected &&
          document.querySelectorAll("[data-c2-ctrl] > svg.v-morph").length === expected,
        count,
        { timeout: 15000 },
      );
      if (cycle === 0 || cycle === 9) await sampleListeners(cycle + 1);
    }
    const elapsedMs = Date.now() - t0;
    await sampleListeners(20);
    const after = {
      cdp: await getCdpMetricsMap(cdp),
      domNodes: await page.evaluate(() => document.getElementsByTagName("*").length),
      morphSvgs: await page.evaluate(() => document.querySelectorAll("svg.v-morph").length),
      morph: args.mode === "diagnostic" ? (await snapshotMetrics(page))?.morph ?? null : null,
    };

    // Final unmount verification.
    await page.evaluate(() => document.getElementById("c2-btn-unmount")?.click());
    await page.waitForFunction(
      () =>
        document.querySelectorAll("[data-c2-ctrl]").length === 0 &&
        document.querySelectorAll("svg.v-morph").length === 0,
      undefined,
      { timeout: 10000 },
    );
    await cdp.send("HeapProfiler.collectGarbage");
    const finalUnmounted = {
      cdp: await getCdpMetricsMap(cdp),
      domNodes: await page.evaluate(() => document.getElementsByTagName("*").length),
      morphSvgs: await page.evaluate(() => document.querySelectorAll("svg.v-morph").length),
      morph: args.mode === "diagnostic" ? (await snapshotMetrics(page))?.morph ?? null : null,
    };

    return {
      count,
      cycles: 20,
      listenerSamples,
      elapsedMs,
      before,
      after,
      finalUnmounted,
      deltas: {
        jsHeapUsedBytes:
          before.cdp.jsHeapUsedBytes != null && after.cdp.jsHeapUsedBytes != null
            ? after.cdp.jsHeapUsedBytes - before.cdp.jsHeapUsedBytes
            : null,
        domNodes: after.domNodes - before.domNodes,
        morphSvgs: after.morphSvgs - before.morphSvgs,
        jsEventListeners:
          before.cdp.jsEventListeners != null && after.cdp.jsEventListeners != null
            ? after.cdp.jsEventListeners - before.cdp.jsEventListeners
            : null,
      },
      unmountClean:
        finalUnmounted.morphSvgs === 0 &&
        (args.mode !== "diagnostic" ||
          (finalUnmounted.morph?.mounted_hosts === 0 && finalUnmounted.morph?.live_hosts === 0)),
      errors,
    };
  } finally {
    await session.context.close().catch(() => {});
  }
}

async function runSweepD(browser, origin, args) {
  const context = await browser.newContext({ viewport: VIEWPORT });
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("Performance.enable");
  const errors = [];
  page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));
  page.on("console", (msg) => {
    if (msg.type() === "error" && !msg.text().includes("_dioxus")) {
      errors.push(`console.error: ${msg.text()}`);
    }
  });
  await page.addInitScript(() => {
    window.__c2EventTiming = [];
    try {
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) {
          if (e.name === "pointerdown" || e.name === "pointerup" || e.name === "click") {
            window.__c2EventTiming.push({
              name: e.name,
              startTime: e.startTime,
              duration: e.duration,
              processingStart: e.processingStart,
              processingEnd: e.processingEnd,
            });
          }
        }
      }).observe({ type: "event", buffered: false, durationThreshold: 0 });
    } catch {
      // Event timing unsupported.
    }
  });

  try {
    await page.goto(`${origin}/?fixture=c2-composition-menu&seed=${args.seed}`, {
      waitUntil: "domcontentloaded",
    });
    await page.waitForSelector('[data-slot="organism-composition"]', { timeout: 15000 });
    await page.waitForSelector("#c2-comp-select", { timeout: 10000 });
    await page.waitForSelector("#c2-comp-dropdown", { timeout: 10000 });
    await page.waitForTimeout(500);

    const measureControl = async (name, triggerSel, contentSel, itemSel) => {
      const eventTimingDurations = [];
      const usableLatencies = [];
      const diagRecords = [];

      // Warm-up open/close.
      const trigBox = await page.locator(triggerSel).first().boundingBox();
      if (!trigBox) throw new Error(`Missing trigger ${triggerSel}`);
      const tx = trigBox.x + trigBox.width / 2;
      const ty = trigBox.y + trigBox.height / 2;
      await page.mouse.click(tx, ty);
      await page.locator(contentSel).first().waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await page.locator(contentSel).first().waitFor({ state: "hidden", timeout: 4000 });
      await page.waitForTimeout(250);

      for (let rep = 0; rep < 10; rep += 1) {
        if (args.mode === "diagnostic") await resetMetrics(page);
        await page.evaluate(() => {
          window.__c2EventTiming.length = 0;
          window.__c2UsableStart = null;
          window.addEventListener(
            "pointerdown",
            () => {
              window.__c2UsableStart = performance.now();
            },
            { capture: true, once: true },
          );
        });
        await page.mouse.click(tx, ty);
        const usable = await page.evaluate(
          ({ cSel, iSel }) =>
            new Promise((resolve) => {
              const tStart = performance.now();
              const check = () => {
                const c = document.querySelector(cSel);
                if (c) {
                  const cr = c.getBoundingClientRect();
                  const items = [...c.querySelectorAll(iSel)].filter((el) => {
                    const r = el.getBoundingClientRect();
                    return r.width > 0 && r.height > 0 && el.getAttribute("data-disabled") !== "true";
                  });
                  if (cr.width > 0 && cr.height > 0 && items.length > 0) {
                    const ir = items[0].getBoundingClientRect();
                    const hit = document.elementFromPoint(ir.left + ir.width / 2, ir.top + ir.height / 2);
                    if (hit && (items[0].contains(hit) || c.contains(hit))) {
                      const base = window.__c2UsableStart ?? tStart;
                      resolve(Number((performance.now() - base).toFixed(3)));
                      return;
                    }
                  }
                }
                if (performance.now() - tStart > 4000) resolve(null);
                else requestAnimationFrame(check);
              };
              check();
            }),
          { cSel: contentSel, iSel: itemSel },
        );
        usableLatencies.push(usable);
        await page.waitForTimeout(100);
        const et = await page.evaluate(() => {
          const pd = window.__c2EventTiming.find((e) => e.name === "pointerdown");
          return pd ? pd.duration : null;
        });
        eventTimingDurations.push(et);
        if (args.mode === "diagnostic") {
          diagRecords.push((await snapshotMetrics(page))?.morph ?? null);
        }
        await page.keyboard.press("Escape");
        await page.locator(contentSel).first().waitFor({ state: "hidden", timeout: 4000 });
        await page.waitForTimeout(150);
      }

      const avgDiag =
        args.mode === "diagnostic" && diagRecords.length > 0
          ? Object.fromEntries(
              [
                "ticks",
                "live_visits",
                "rect_reads",
                "path_changes",
                "transform_write_attempts",
                "transform_writes",
                "host_rebuilds",
                "host_in_place_repaints",
              ].map((k) => [
                k,
                Number((diagRecords.reduce((s, r) => s + (r?.[k] ?? 0), 0) / diagRecords.length).toFixed(2)),
              ]),
            )
          : null;

      return {
        name,
        reps: 10,
        eventTimingPresent: eventTimingDurations.filter((v) => v !== null).length,
        eventTimingMs: summarizeSeries(eventTimingDurations),
        usableMenuMs: summarizeSeries(usableLatencies),
        diagnosticMeanPerOpen: avgDiag,
      };
    };

    const selectRes = await measureControl(
      "c2-comp-select",
      "#c2-comp-select",
      '[data-slot="select-content"][data-state="open"]',
      '[data-slot="select-item"]',
    );
    const dropdownRes = await measureControl(
      "c2-comp-dropdown",
      "#c2-comp-dropdown",
      '[data-slot="dropdown-menu-content"][data-state="open"]',
      '[data-slot="dropdown-menu-item"]',
    );
    return { controls: [selectRes, dropdownRes], errors };
  } finally {
    await context.close().catch(() => {});
  }
}

function renderSummary(data) {
  const lines = [
    `# C2 Morph Scaling Run (${data.mode})`,
    "",
    `- **Wasm:** \`${data.wasm.file}\` (${data.wasm.bytes.toLocaleString()} raw / ${data.wasm.gzip9Bytes.toLocaleString()} gzip-9 bytes, SHA-256 \`${data.wasm.sha256}\`)`,
    `- **GPU:** \`${data.gpu.renderer}\` (hwAccel=${data.gpu.hardwareAccelerated})`,
    `- **Seed:** \`${data.seed}\` · **Viewport:** \`1280×900\` · **Loadavg:** \`${data.host.loadavg.map((v) => v.toFixed(2)).join(", ")}\``,
    `- **Competing build processes:** ${data.host.competingProcesses.length}`,
    `- **Presentation data:** ${data.presentationData}`,
    "",
  ];
  if (data.scale) {
    lines.push(
      "## Scale arm · N mounted, 100 visible, 0/1/100 active (keyboard Space pulse)",
      "",
      "| N | Active | Verified | DOM conn/vis | Mounted/Live | Peak active | Ticks | Heap (MiB) | DOM nodes | Frame p50/p95/max (ms) | Mismatches / error |",
      "| ---: | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |",
    );
    for (const r of data.scale) {
      const heap = r.perfMetrics?.jsHeapUsedBytes ? (r.perfMetrics.jsHeapUsedBytes / 1048576).toFixed(2) : "null";
      const fi = r.frameIntervals ?? {};
      const bad = r.mismatches?.length
        ? r.mismatches.map((m) => `${m.name}=${JSON.stringify(m.actual)}`).join("; ")
        : r.error ?? "";
      lines.push(
        `| ${r.count} | ${r.active ?? "—"} | ${r.verified ? "yes" : "NO"} | ${r.dom?.connected ?? "—"}/${r.dom?.viewportIntersecting ?? "—"} | ${r.morph?.mounted_hosts ?? "—"}/${r.morph?.live_hosts ?? "—"} | ${r.morph?.peak_active_hosts ?? "—"} | ${r.morph?.ticks ?? "—"} | ${heap} | ${r.domNodes ?? "—"} | ${fi.p50 ?? "—"}/${fi.p95 ?? "—"}/${fi.max ?? "—"} | ${bad || "ok"} |`,
      );
    }
    return `${lines.join("\n")}\n`;
  }
  lines.push("", "## Sweep A · Mount scaling (active=1, pointer inside Control #0)", "");
  if (data.mode === "diagnostic") {
    lines.push(
      "| N | Vis/Off | Verified | Ticks | Visits/t | Rect/t | Steps (comp/thr)/t | PathChg/t | PathW/t | XformAtt/W/t | PostIdle rAF/t |",
      "| ---: | --- | --- | ---: | ---: | ---: | --- | ---: | ---: | --- | --- |",
    );
    for (const r of data.sweepA) {
      const p = r.perFrame ?? {};
      lines.push(
        `| ${r.count} | ${r.morph?.last_tick_visible_hosts}/${r.morph?.last_tick_offscreen_hosts} | ${r.activityVerified ? "yes" : "NO"} | ${r.morph?.ticks} | ${p.live_visits_per_tick} | ${p.rect_reads_per_tick} | ${p.body_steps_per_tick} (${p.body_steps_computed_per_tick}/${p.body_steps_throttled_per_tick}) | ${p.path_changes_per_tick} | ${p.path_attr_writes_per_tick} | ${p.transform_write_attempts_per_tick}/${p.transform_writes_per_tick} | ${r.postIdle.pageFireAnimationFrameCount}/${r.postIdle.morphTicks} |`,
      );
    }
  } else {
    lines.push(
      "| N | rAF delta p50/p95/max (ms) | Stalls >50ms | FireAF p50/p95/max (ms) | ULT cnt/sum (ms) | JS Heap (MiB) | PostIdle rAF |",
      "| ---: | --- | ---: | --- | --- | ---: | ---: |",
    );
    for (const r of data.sweepA) {
      const faf = r.traceSummary?.fireAnimationFrame ?? {};
      const ult = r.traceSummary?.updateLayoutTree ?? {};
      const heap = r.perfMetrics?.jsHeapUsedBytes ? (r.perfMetrics.jsHeapUsedBytes / 1048576).toFixed(2) : "null";
      lines.push(
        `| ${r.count} | ${r.rafDeltas.p50}/${r.rafDeltas.p95}/${r.rafDeltas.max} | ${r.rafDeltas.gt50ms} | ${faf.p50}/${faf.p95}/${faf.max} | ${ult.count}/${ult.sum} | ${heap} | ${r.postIdle.pageFireAnimationFrameCount} |`,
      );
    }
  }

  lines.push("", "## Sweep B · Active scaling (N=500, 100 vis / 400 off, keyboard Space pulse)", "");
  if (data.mode === "diagnostic") {
    lines.push(
      "| Active | Verified | Ticks | Visits/t | Rect/t | Steps (comp/thr)/t | PathChg/t | ActFrames/t | PostIdle rAF/t |",
      "| ---: | --- | ---: | ---: | ---: | --- | ---: | ---: | --- |",
    );
    for (const r of data.sweepB) {
      if (r.active === 0) {
        lines.push(`| 0 | ${r.activityVerified ? "yes" : "NO"} | ${r.morph?.ticks} | 0 | 0 | 0 | 0 | 0 | ${r.pageFireAnimationFrameCount}/0 |`);
      } else {
        const p = r.perFrame ?? {};
        lines.push(
          `| ${r.active} | ${r.activityVerified ? "yes" : "NO"} | ${r.morph?.ticks} | ${p.live_visits_per_tick} | ${p.rect_reads_per_tick} | ${p.body_steps_per_tick} (${p.body_steps_computed_per_tick}/${p.body_steps_throttled_per_tick}) | ${p.path_changes_per_tick} | ${p.active_host_frames_per_tick} | ${r.postIdle.pageFireAnimationFrameCount}/${r.postIdle.morphTicks} |`,
        );
      }
    }
  } else {
    lines.push(
      "| Active | rAF delta p50/p95/max (ms) | Stalls >50ms | FireAF p50/p95/max (ms) | ULT cnt/sum (ms) | JS Heap (MiB) | PostIdle rAF |",
      "| ---: | --- | ---: | --- | --- | ---: | ---: |",
    );
    for (const r of data.sweepB) {
      if (r.active === 0) {
        lines.push(`| 0 | — | 0 | — | — | — | ${r.pageFireAnimationFrameCount} |`);
      } else {
        const faf = r.traceSummary?.fireAnimationFrame ?? {};
        const ult = r.traceSummary?.updateLayoutTree ?? {};
        const heap = r.perfMetrics?.jsHeapUsedBytes ? (r.perfMetrics.jsHeapUsedBytes / 1048576).toFixed(2) : "null";
        lines.push(
          `| ${r.active} | ${r.rafDeltas.p50}/${r.rafDeltas.p95}/${r.rafDeltas.max} | ${r.rafDeltas.gt50ms} | ${faf.p50}/${faf.p95}/${faf.max} | ${ult.count}/${ult.sum} | ${heap} | ${r.postIdle.pageFireAnimationFrameCount} |`,
        );
      }
    }
  }

  const c = data.sweepC;
  lines.push(
    "",
    "## Sweep C · 20 mount/unmount cycles (N=500)",
    "",
    `- Elapsed: \`${c.elapsedMs} ms\` · Unmount clean: \`${c.unmountClean}\``,
    `- Δ JS Heap (post-GC): \`${c.deltas.jsHeapUsedBytes}\` bytes · Δ DOM nodes: \`${c.deltas.domNodes}\` · Δ morph SVGs: \`${c.deltas.morphSvgs}\` · Δ JS event listeners: \`${c.deltas.jsEventListeners}\``,
    "",
  );
  if (!data.sweepD) return lines.join("\n");
  lines.push(
    "## Sweep D · Busy Composition + Menu Control",
    "",
    "| Control | ET present | ET p50/p95/max (ms) | Usable p50/p95/max (ms) | Diagnostic mean/open |",
    "| --- | ---: | --- | --- | --- |",
  );
  for (const ctl of data.sweepD.controls) {
    const diag = ctl.diagnosticMeanPerOpen ? JSON.stringify(ctl.diagnosticMeanPerOpen) : "—";
    lines.push(
      `| \`${ctl.name}\` | ${ctl.eventTimingPresent}/10 | ${ctl.eventTimingMs.p50}/${ctl.eventTimingMs.p95}/${ctl.eventTimingMs.max} | ${ctl.usableMenuMs.p50}/${ctl.usableMenuMs.p95}/${ctl.usableMenuMs.max} | ${diag} |`,
    );
  }
  return `${lines.join("\n")}\n`;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const outDir = path.resolve(args.outDir);
  const tracesDir = path.join(outDir, "traces");
  fs.mkdirSync(tracesDir, { recursive: true });

  const wasm = inspectBundleWasm(args.dir);
  const server = await serveDir(args.dir);
  const browser = await launchForGpu(args.gpu);
  try {
    const probeCtx = await browser.newContext({ viewport: VIEWPORT });
    const probePage = await probeCtx.newPage();
    const gpu = await probeGpu(probePage);
    await probeCtx.close();

    const host = {
      loadavg: os.loadavg(),
      freeMemBytes: os.freemem(),
      totalMemBytes: os.totalmem(),
      competingProcesses: detectCompetingProcesses(),
    };

    const scale = args.scale ? await runScale(browser, server.origin, args) : null;
    const sweepA = args.scale ? null : await runSweepA(browser, server.origin, args, tracesDir);
    const sweepB = args.scale ? null : await runSweepB(browser, server.origin, args, tracesDir);
    const sweepC = args.scale ? null : await runSweepC(browser, server.origin, args);
    const sweepD = args.scale || args.only500 ? null : await runSweepD(browser, server.origin, args);

    const data = {
      timestampUtc: new Date().toISOString(),
      mode: args.mode,
      seed: args.seed,
      gpu,
      host,
      wasm,
      presentationData: PRESENTATION_NOTE,
      sweepA,
      sweepB,
      sweepC,
      sweepD,
    };
    if (scale) data.scale = scale;
    fs.writeFileSync(path.join(outDir, "results.json"), JSON.stringify(data, null, 2));
    const md = renderSummary(data);
    fs.writeFileSync(path.join(outDir, "summary.md"), md);
    console.log(md);
    if (scale?.some((row) => !row.verified)) process.exitCode = 1;
  } finally {
    await browser.close().catch(() => {});
    await server.close().catch(() => {});
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
