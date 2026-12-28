#!/usr/bin/env node
// Controlled read-only Select attribution probe against the preserved 5c61ff0 baseline release.
// Never modifies --docs-dir; performs in-memory CSS rule A/B via Playwright route interception.
import { pathToFileURL } from "node:url";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { launchBrowser, serveDir } from "../browser.mjs";

const DEFAULT_EXPECTED_HOST_SHA256 = "38e277d59bebe81cf2fe581d7a74d5a857f0972ef990779a87ad2282b6eecaa0";
const DEFAULT_EXPECTED_EMBED_SHA256 = "9b26f9f68bd6bbcee0476b46825db8205ad07c1464c93fa8fc2c26a582763a9e";
const VIEWPORT = { width: 1280, height: 900 };
const TRACE_CATEGORIES = [
  "devtools.timeline",
  "blink.user_timing",
  "v8.execute",
  "disabled-by-default-devtools.timeline",
  "disabled-by-default-devtools.timeline.frame",
  "disabled-by-default-devtools.timeline.stack",
  "disabled-by-default-devtools.timeline.invalidationTracking",
  "latencyInfo",
];

function parseArgs(argv) {
  const args = {
    docsDir: null,
    gpu: "hardware",
    outDir: null,
    label: "baseline 5c61ff0",
    expectedHostSha256: DEFAULT_EXPECTED_HOST_SHA256,
    expectedEmbedSha256: DEFAULT_EXPECTED_EMBED_SHA256,
    p3Check: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const tok = argv[i];
    if (!tok.startsWith("--")) throw new Error(`Unexpected argument: ${tok}`);
    const eq = tok.indexOf("=");
    const key = eq === -1 ? tok.slice(2) : tok.slice(2, eq);
    if (key === "morph-only") {
      args.morphOnly = true;
      continue;
    }
    if (key === "p3-check") {
      args.p3Check = true;
      continue;
    }
    const val = eq === -1 ? argv[++i] : tok.slice(eq + 1);
    if (key === "docs-dir") args.docsDir = val;
    else if (key === "gpu") args.gpu = val;
    else if (key === "out-dir") args.outDir = val;
    else if (key === "label") args.label = val;
    else if (key === "expected-host-sha256") args.expectedHostSha256 = val;
    else if (key === "expected-embed-sha256") args.expectedEmbedSha256 = val;
    else throw new Error(`Unknown flag: --${key}`);
  }
  if (!args.docsDir || !args.outDir) {
    throw new Error("--docs-dir and --out-dir are required");
  }
  return args;
}

function verifyHashes(docsDir, expectedHostSha256, expectedEmbedSha256) {
  const findWasm = (subdir) => {
    const d = path.join(path.resolve(docsDir), subdir);
    const files = fs.readdirSync(d).filter((f) => f.endsWith(".wasm"));
    if (files.length !== 1) throw new Error(`Expected 1 wasm in ${d}, found ${files.length}`);
    const buf = fs.readFileSync(path.join(d, files[0]));
    return {
      file: `${subdir}/${files[0]}`,
      bytes: buf.byteLength,
      gzip9Bytes: zlib.gzipSync(buf, { level: 9 }).byteLength,
      sha256: crypto.createHash("sha256").update(buf).digest("hex"),
    };
  };
  const host = findWasm("assets");
  const embed = findWasm("embed/assets");
  if (host.sha256 !== expectedHostSha256) {
    throw new Error(`Host SHA mismatch: expected ${expectedHostSha256}, got ${host.sha256}`);
  }
  if (embed.sha256 !== expectedEmbedSha256) {
    throw new Error(`Embed SHA mismatch: expected ${expectedEmbedSha256}, got ${embed.sha256}`);
  }
  return { host, embed };
}

function quantileR7(values, q) {
  const clean = values.filter((v) => typeof v === "number" && Number.isFinite(v)).sort((a, b) => a - b);
  if (clean.length === 0) return null;
  if (clean.length === 1) return Number(clean[0].toFixed(3));
  const pos = (clean.length - 1) * q;
  const lo = Math.floor(pos);
  const hi = Math.ceil(pos);
  return Number((clean[lo] + (clean[hi] - clean[lo]) * (pos - lo)).toFixed(3));
}

function summarize(values) {
  const clean = values.filter((v) => typeof v === "number" && Number.isFinite(v));
  if (clean.length === 0) return { count: 0, sum: 0, p50: null, p95: null, max: null };
  return {
    count: clean.length,
    sum: Number(clean.reduce((a, b) => a + b, 0).toFixed(3)),
    p50: quantileR7(clean, 0.5),
    p95: quantileR7(clean, 0.95),
    max: Number(Math.max(...clean).toFixed(3)),
  };
}

// Brace-aware CSS rule stripper for in-memory diagnostic A/B only.
function stripMatchingCssRules(cssText, shouldDropSelector) {
  let droppedRules = 0;
  let droppedBytes = 0;
  function processBlock(src) {
    let out = "";
    let i = 0;
    const len = src.length;
    while (i < len) {
      // Preserve comments verbatim.
      if (src[i] === "/" && src[i + 1] === "*") {
        const end = src.indexOf("*/", i + 2);
        if (end === -1) {
          out += src.slice(i);
          break;
        }
        out += src.slice(i, end + 2);
        i = end + 2;
        continue;
      }
      // Find next '{' or ';'.
      let j = i;
      let inStr = null;
      while (j < len) {
        const ch = src[j];
        if (inStr) {
          if (ch === "\\") {
            j += 2;
            continue;
          }
          if (ch === inStr) inStr = null;
        } else if (ch === '"' || ch === "'") {
          inStr = ch;
        } else if (ch === "/" && src[j + 1] === "*") {
          const end = src.indexOf("*/", j + 2);
          j = end === -1 ? len : end + 2;
          continue;
        } else if (ch === "{" || ch === ";") {
          break;
        }
        j += 1;
      }
      if (j >= len) {
        out += src.slice(i);
        break;
      }
      if (src[j] === ";") {
        out += src.slice(i, j + 1);
        i = j + 1;
        continue;
      }
      const prelude = src.slice(i, j);
      // Match closing '}'.
      let depth = 1;
      let k = j + 1;
      inStr = null;
      while (k < len && depth > 0) {
        const ch = src[k];
        if (inStr) {
          if (ch === "\\") {
            k += 2;
            continue;
          }
          if (ch === inStr) inStr = null;
        } else if (ch === '"' || ch === "'") {
          inStr = ch;
        } else if (ch === "/" && src[k + 1] === "*") {
          const end = src.indexOf("*/", k + 2);
          k = end === -1 ? len : end + 2;
          continue;
        } else if (ch === "{") depth += 1;
        else if (ch === "}") depth -= 1;
        k += 1;
      }
      const body = src.slice(j + 1, k - 1);
      const trimmed = prelude.trim();
      if (
        trimmed.startsWith("@layer") ||
        trimmed.startsWith("@media") ||
        trimmed.startsWith("@supports") ||
        trimmed.startsWith("@container") ||
        trimmed.startsWith("@scope")
      ) {
        out += `${prelude}{${processBlock(body)}}`;
      } else if (trimmed.startsWith("@")) {
        out += src.slice(i, k);
      } else if (shouldDropSelector(trimmed)) {
        droppedRules += 1;
        droppedBytes += k - i;
      } else {
        out += src.slice(i, k);
      }
      i = k;
    }
    return out;
  }
  const output = processBlock(cssText);
  return { output, droppedRules, droppedBytes };
}

async function launchForGpu(gpu) {
  if (gpu === "software") {
    return launchBrowser({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  }
  return launchBrowser({
    args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
  });
}

function analyzeSelectTrace(traceData, markName) {
  const events = traceData.traceEvents ?? [];
  const mark = events.find((e) => e.cat?.includes("blink.user_timing") && e.name === markName);
  if (!mark) return { missingMark: true };
  const t0 = mark.ts;
  const tid = mark.tid;
  const win60 = events.filter((e) => e.tid === tid && e.ts >= t0 - 500 && e.ts <= t0 + 60000);
  const win400 = events.filter((e) => e.tid === tid && e.ts >= t0 - 500 && e.ts <= t0 + 400000);

  const byName = (arr, name) => arr.filter((e) => e.ph === "X" && e.name === name).map((e) => (e.dur ?? 0) / 1000);
  const stackHits = (arr, needle) =>
    arr.filter((e) => {
      const st = e.args?.data?.stackTrace || e.args?.beginData?.stackTrace || [];
      return st.some((f) => String(f.functionName ?? "").includes(needle));
    }).length;
  const hasInvalidations = (arr) => {
    const counts = { total: 0, html: 0, button: 0, other: 0 };
    for (const e of arr) {
      if (e.name === "StyleRecalcInvalidationTracking" && e.args?.data?.reason === "Affected by :has()") {
        counts.total += 1;
        const node = String(e.args?.data?.nodeName ?? "");
        if (node.startsWith("HTML")) counts.html += 1;
        else if (node.startsWith("BUTTON")) counts.button += 1;
        else counts.other += 1;
      }
    }
    return counts;
  };

  return {
    win60ms: {
      pointerdownEventDispatchMs: byName(win60, "EventDispatch").length
        ? Math.max(
            ...win60
              .filter((e) => e.ph === "X" && e.name === "EventDispatch" && e.args?.data?.type === "pointerdown")
              .map((e) => (e.dur ?? 0) / 1000),
            0,
          )
        : null,
      runMicrotasks: summarize(byName(win60, "RunMicrotasks")),
      updateLayoutTree: summarize(byName(win60, "UpdateLayoutTree")),
      layout: summarize(byName(win60, "Layout")),
      hasInvalidations: hasInvalidations(win60),
      morphTeardownOrAddCalls: {
        wbgRemove: stackHits(win60, "__wbg_remove_"),
        wbgRemoveAttr: stackHits(win60, "__wbg_removeAttribute_"),
        wbgAddClass: stackHits(win60, "__wbg_add_"),
        wbgPrepend: stackHits(win60, "__wbg_prepend_"),
      },
      fontsReadyCalls: stackHits(win60, "__wbg_ready_"),
      positionCalls: {
        getPropertyValue: stackHits(win60, "__wbg_getPropertyValue_"),
        getBoundingClientRect: stackHits(win60, "__wbg_getBoundingClientRect_"),
        showPopover: stackHits(win60, "showPopover"),
      },
    },
    win400ms: {
      updateLayoutTree: summarize(byName(win400, "UpdateLayoutTree")),
      layout: summarize(byName(win400, "Layout")),
      functionCall: summarize(byName(win400, "FunctionCall")),
      hasInvalidations: hasInvalidations(win400),
    },
  };
}

async function runVariant(browser, origin, { label, routePath, cssMode, tracesDir }) {
  const context = await browser.newContext({ viewport: VIEWPORT });
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  const cssStats = { filesIntercepted: 0, droppedRules: 0, droppedBytes: 0, originalBytes: 0 };

  if (cssMode !== "unmodified") {
    await page.route(/\/assets\/.*\.css(\?.*)?$/, async (route) => {
      const resp = await route.fetch();
      const body = await resp.text();
      cssStats.filesIntercepted += 1;
      cssStats.originalBytes += Buffer.byteLength(body);
      const matcher =
        cssMode === "no-morph-has"
          ? (sel) => sel.includes(":has(") && (sel.includes("v-morph") || sel.includes("data-morph-body"))
          : (sel) => sel.includes(":has(");
      const stripped = stripMatchingCssRules(body, matcher);
      cssStats.droppedRules += stripped.droppedRules;
      cssStats.droppedBytes += stripped.droppedBytes;
      await route.fulfill({ response: resp, body: stripped.output });
    });
  }

  await page.addInitScript(() => {
    window.__et = [];
    try {
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) {
          if (e.name === "pointerdown") {
            window.__et.push({
              duration: e.duration,
              processingStart: e.processingStart,
              processingEnd: e.processingEnd,
              startTime: e.startTime,
            });
          }
        }
      }).observe({ type: "event", buffered: false, durationThreshold: 0 });
    } catch {
      // Unsupported.
    }
  });

  try {
    await page.goto(`${origin}${routePath}`, { waitUntil: "domcontentloaded" });
    const isDocs = routePath.startsWith("/docs/");
    const scope = isDocs
      ? await (async () => {
          await page.waitForFunction(
            () => {
              const frames = [...document.querySelectorAll("iframe")];
              return frames.some((f) => {
                try {
                  return Boolean(f.contentDocument?.querySelector("#embed-rhythm-select"));
                } catch {
                  return false;
                }
              });
            },
            undefined,
            { timeout: 15000 },
          );
          const f = page.frames().find((fr) => fr !== page.mainFrame() && fr.url().includes("name=select"));
          if (!f) throw new Error("Select embed iframe not found");
          return f;
        })()
      : page.mainFrame();

    await scope.waitForSelector("#embed-rhythm-select", { timeout: 15000 });
    await page.waitForTimeout(400);

    const trigBox = await scope.locator("#embed-rhythm-select").boundingBox();
    if (!trigBox) throw new Error("Missing #embed-rhythm-select bbox");
    const cx = trigBox.x + trigBox.width / 2;
    const cy = trigBox.y + trigBox.height / 2;

    // Warm-up open/close.
    await page.mouse.click(cx, cy);
    await scope.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "visible", timeout: 4000 });
    await page.keyboard.press("Escape");
    await scope.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
    await page.waitForTimeout(250);

    // 10 warm untraced runs.
    const etDurs = [];
    const presDelays = [];
    const procDurs = [];
    const usableMs = [];
    for (let rep = 0; rep < 10; rep += 1) {
      await scope.evaluate(() => {
        if (window.__et) window.__et.length = 0;
        window.__usStart = null;
        window.addEventListener(
          "pointerdown",
          () => {
            window.__usStart = performance.now();
          },
          { capture: true, once: true },
        );
      });
      await page.mouse.click(cx, cy);
      const usable = await scope.evaluate(() => {
        return new Promise((resolve) => {
          const t0 = performance.now();
          const check = () => {
            const c = document.querySelector('[data-slot="select-content"][data-state="open"]');
            if (c && c.getBoundingClientRect().height > 0) {
              resolve(Number((performance.now() - (window.__usStart ?? t0)).toFixed(3)));
              return;
            }
            if (performance.now() - t0 > 4000) resolve(null);
            else requestAnimationFrame(check);
          };
          check();
        });
      });
      usableMs.push(usable);
      await page.waitForTimeout(120);
      const et = await scope.evaluate(() => window.__et?.[0] ?? null);
      etDurs.push(et ? et.duration : null);
      procDurs.push(et ? Number((et.processingEnd - et.processingStart).toFixed(3)) : null);
      presDelays.push(et ? Number((et.duration - (et.processingEnd - et.startTime)).toFixed(3)) : null);
      await page.keyboard.press("Escape");
      await scope.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
      await page.waitForTimeout(180);
    }

    // 1 traced open.
    await cdp.send("Tracing.start", { categories: TRACE_CATEGORIES.join(","), transferMode: "ReturnAsStream" });
    const streamPromise = new Promise((resolve) => {
      cdp.once("Tracing.tracingComplete", (ev) => resolve(ev.stream));
    });
    const markName = `select-attr-${label}`;
    await scope.evaluate((m) => performance.mark(m), markName);
    await page.mouse.click(cx, cy);
    await scope.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "visible", timeout: 4000 });
    await page.waitForTimeout(450);
    await cdp.send("Tracing.end");
    const stream = await streamPromise;
    const chunks = [];
    while (true) {
      const r = await cdp.send("IO.read", { handle: stream, size: 1024 * 1024 });
      chunks.push(r.data);
      if (r.eof) break;
    }
    await cdp.send("IO.close", { handle: stream });
    const traceData = JSON.parse(chunks.join(""));
    const traceFile = `${label}.trace.json.gz`;
    fs.writeFileSync(path.join(tracesDir, traceFile), zlib.gzipSync(JSON.stringify(traceData)));

    // Inspect whether embed-rhythm-select's svg.v-morph node identity changed on open!
    const triggerCheck = await scope.evaluate(() => {
      const btn = document.getElementById("embed-rhythm-select");
      return {
        hasMorphSvg: Boolean(btn?.querySelector(":scope > svg.v-morph")),
        className: btn?.className ?? "",
      };
    });

    return {
      label,
      routePath,
      cssMode,
      cssStats: cssMode === "unmodified" ? null : cssStats,
      eventTimingMs: summarize(etDurs),
      processingMs: summarize(procDurs),
      presentationDelayMs: summarize(presDelays),
      usableMenuMs: summarize(usableMs),
      trace: analyzeSelectTrace(traceData, markName),
      triggerCheck,
      traceFile: `traces/${traceFile}`,
    };
  } finally {
    await context.close().catch(() => {});
  }
}

async function runP3FirstSecondCheck(browser, origin, { label, routePath, tracesDir }) {
  const isDocs = routePath.startsWith("/docs/");
  const rep0Et = [];
  const rep0Inp = [];
  const rep0Proc = [];
  const rep0Pres = [];
  const rep0Usable = [];
  const rep1Et = [];
  const rep1Inp = [];
  const rep1Proc = [];
  const rep1Pres = [];
  const rep1Usable = [];
  const morphIdentityKept = [];
  let firstOpenTrace = null;
  let traceFile = null;

  const runOneVisit = async (visit, traced) => {
    const context = await browser.newContext({ viewport: VIEWPORT });
    const page = await context.newPage();
    const cdp = traced ? await context.newCDPSession(page) : null;
    if (!traced) {
      await page.addInitScript(() => {
        window.__et = [];
        try {
          new PerformanceObserver((list) => {
            for (const e of list.getEntries()) {
              if (e.name === "pointerdown") {
                window.__et.push({
                  duration: e.duration,
                  inputDelay: e.processingStart - e.startTime,
                  processingDuration: e.processingEnd - e.processingStart,
                  presentationDelay: e.duration - (e.processingEnd - e.startTime),
                  startTime: e.startTime,
                });
              }
            }
          }).observe({ type: "event", buffered: false, durationThreshold: 0 });
        } catch {
          // Unsupported.
        }
      });
    }
    try {
      await page.goto(`${origin}${routePath}`, { waitUntil: "domcontentloaded" });
      const scope = isDocs
        ? await (async () => {
            await page.waitForFunction(
              () =>
                [...document.querySelectorAll("iframe")].some((f) => {
                  try {
                    return Boolean(f.contentDocument?.querySelector("#embed-rhythm-select"));
                  } catch {
                    return false;
                  }
                }),
              undefined,
              { timeout: 15000 },
            );
            const f = page.frames().find((fr) => fr !== page.mainFrame() && fr.url().includes("name=select"));
            if (!f) throw new Error("Select embed iframe not found");
            return f;
          })()
        : page.mainFrame();

      await scope.waitForSelector("#embed-rhythm-select", { timeout: 15000 });
      await page.waitForTimeout(400);
      await scope.evaluate(() => {
        const btn = document.getElementById("embed-rhythm-select");
        window.__morphSvgRef = btn?.querySelector(":scope > svg.v-morph") ?? null;
      });
      const trigBox = await scope.locator("#embed-rhythm-select").boundingBox();
      if (!trigBox) throw new Error("Missing #embed-rhythm-select bbox");
      const cx = trigBox.x + trigBox.width / 2;
      const cy = trigBox.y + trigBox.height / 2;

      const measureOne = async (captureTrace) => {
        await scope.evaluate(() => {
          if (window.__et) window.__et.length = 0;
          window.__usStart = null;
          window.addEventListener(
            "pointerdown",
            () => {
              window.__usStart = performance.now();
            },
            { capture: true, once: true },
          );
        });
        let streamPromise = null;
        const markName = `p3-first-open-${label}-trace`;
        if (captureTrace && cdp) {
          await cdp.send("Tracing.start", { categories: TRACE_CATEGORIES.join(","), transferMode: "ReturnAsStream" });
          streamPromise = new Promise((resolve) => {
            cdp.once("Tracing.tracingComplete", (ev) => resolve(ev.stream));
          });
          await scope.evaluate((m) => performance.mark(m), markName);
        }
        await page.mouse.click(cx, cy);
        const usable = await scope.evaluate(() => {
          return new Promise((resolve) => {
            const t0 = performance.now();
            const check = () => {
              const c = document.querySelector('[data-slot="select-content"][data-state="open"]');
              if (c && c.getBoundingClientRect().height > 0) {
                resolve(Number((performance.now() - (window.__usStart ?? t0)).toFixed(3)));
                return;
              }
              if (performance.now() - t0 > 4000) resolve(null);
              else requestAnimationFrame(check);
            };
            check();
          });
        });
        await page.waitForTimeout(captureTrace ? 450 : 140);
        const et = captureTrace ? null : await scope.evaluate(() => window.__et?.[0] ?? null);
        const kept = await scope.evaluate(() => {
          const btn = document.getElementById("embed-rhythm-select");
          const cur = btn?.querySelector(":scope > svg.v-morph") ?? null;
          return Boolean(window.__morphSvgRef && cur && cur === window.__morphSvgRef);
        });
        if (captureTrace && cdp && streamPromise) {
          await cdp.send("Tracing.end");
          const stream = await streamPromise;
          const chunks = [];
          while (true) {
            const r = await cdp.send("IO.read", { handle: stream, size: 1024 * 1024 });
            chunks.push(r.data);
            if (r.eof) break;
          }
          await cdp.send("IO.close", { handle: stream });
          const traceData = JSON.parse(chunks.join(""));
          traceFile = `p3-first-open-${label}.trace.json.gz`;
          fs.writeFileSync(path.join(tracesDir, traceFile), zlib.gzipSync(JSON.stringify(traceData)));
          firstOpenTrace = analyzeSelectTrace(traceData, markName);
        }
        return { et, usable, kept };
      };

      const r0 = await measureOne(traced);
      if (traced) return;

      rep0Et.push(r0.et ? r0.et.duration : null);
      rep0Inp.push(r0.et ? Number(r0.et.inputDelay.toFixed(3)) : null);
      rep0Proc.push(r0.et ? Number(r0.et.processingDuration.toFixed(3)) : null);
      rep0Pres.push(r0.et ? Number(r0.et.presentationDelay.toFixed(3)) : null);
      rep0Usable.push(r0.usable);
      morphIdentityKept.push(r0.kept);

      await page.keyboard.press("Escape");
      await scope.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
      await page.waitForTimeout(200);

      const r1 = await measureOne(false);
      rep1Et.push(r1.et ? r1.et.duration : null);
      rep1Inp.push(r1.et ? Number(r1.et.inputDelay.toFixed(3)) : null);
      rep1Proc.push(r1.et ? Number(r1.et.processingDuration.toFixed(3)) : null);
      rep1Pres.push(r1.et ? Number(r1.et.presentationDelay.toFixed(3)) : null);
      rep1Usable.push(r1.usable);
      morphIdentityKept.push(r1.kept);
    } finally {
      await context.close().catch(() => {});
    }
  };

  // Three strictly untraced fresh visits for latency stats, then a separate 4th traced visit.
  for (let visit = 0; visit < 3; visit += 1) {
    await runOneVisit(visit, false);
  }
  await runOneVisit(3, true);

  return {
    label,
    routePath,
    visits: 3,
    rep0FirstOpen: {
      eventTimingMs: summarize(rep0Et),
      inputDelayMs: summarize(rep0Inp),
      processingMs: summarize(rep0Proc),
      presentationDelayMs: summarize(rep0Pres),
      usableMenuMs: summarize(rep0Usable),
    },
    rep1SecondOpen: {
      eventTimingMs: summarize(rep1Et),
      inputDelayMs: summarize(rep1Inp),
      processingMs: summarize(rep1Proc),
      presentationDelayMs: summarize(rep1Pres),
      usableMenuMs: summarize(rep1Usable),
    },
    morphSvgIdentityPreserved: morphIdentityKept.every(Boolean),
    morphSvgIdentityChecks: morphIdentityKept,
    firstOpenTrace,
    traceFile: traceFile ? `traces/${traceFile}` : null,
  };
}

async function runHeroTransparencyCheck(browser, origin) {
  const results = [];
  for (const mode of ["light", "dark"]) {
    const context = await browser.newContext({ viewport: VIEWPORT });
    const page = await context.newPage();
    try {
      await page.goto(`${origin}/embed/?widget=hero-assembly&mode=${mode}`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector("#embed-stage[data-widget='hero-assembly']", { timeout: 15000 });
      await page.waitForTimeout(300);
      const state = await page.evaluate(() => ({
        htmlWidget: document.documentElement.getAttribute("data-widget"),
        htmlMode: document.documentElement.getAttribute("data-mode"),
        htmlBg: getComputedStyle(document.documentElement).backgroundColor,
        bodyBg: getComputedStyle(document.body).backgroundColor,
      }));
      results.push({
        mode,
        ...state,
        passed:
          state.htmlWidget === "hero-assembly" &&
          state.htmlBg === "rgba(0, 0, 0, 0)" &&
          state.bodyBg === "rgba(0, 0, 0, 0)",
      });
    } finally {
      await context.close().catch(() => {});
    }
  }
  return results;
}

async function runThemeSyncCheck(browser, origin) {
  const context = await browser.newContext({ viewport: VIEWPORT });
  const page = await context.newPage();
  try {
    await page.goto(`${origin}/docs/select`, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(
      () =>
        [...document.querySelectorAll("iframe")].some((f) => {
          try {
            return Boolean(f.contentDocument?.querySelector("#embed-rhythm-select > svg.v-morph path[data-morph-body]"));
          } catch {
            return false;
          }
        }),
      undefined,
      { timeout: 15000 },
    );
    const scope = page.frames().find((fr) => fr !== page.mainFrame() && fr.url().includes("name=select"));
    if (!scope) throw new Error("Select embed iframe not found for theme sync check");
    await page.waitForTimeout(300);
    const readSnapshot = async () => {
      const hostMode = await page.evaluate(() => document.documentElement.getAttribute("data-mode"));
      const frame = await scope.evaluate(() => {
        const btn = document.getElementById("embed-rhythm-select");
        const path = btn?.querySelector(":scope > svg.v-morph path[data-morph-body]");
        return {
          iframeMode: document.documentElement.getAttribute("data-mode"),
          mfill: btn?.style.getPropertyValue("--mfill") ?? "",
          mstroke: btn?.style.getPropertyValue("--mstroke") ?? "",
          computedMfill: btn ? getComputedStyle(btn).getPropertyValue("--mfill").trim() : "",
          computedMstroke: btn ? getComputedStyle(btn).getPropertyValue("--mstroke").trim() : "",
          pathFill: path ? getComputedStyle(path).fill : "",
          pathStroke: path ? getComputedStyle(path).stroke : "",
          hasMorphSvg: Boolean(path),
        };
      });
      return { hostMode, ...frame };
    };
    const settle = async (expectedMode) => {
      await page.waitForFunction(
        (m) => {
          const f = [...document.querySelectorAll("iframe")].find((el) => el.src.includes("name=select"));
          return document.documentElement.getAttribute("data-mode") === m && f?.contentDocument?.documentElement.getAttribute("data-mode") === m;
        },
        expectedMode,
        { timeout: 5000 },
      );
      await page.waitForTimeout(450);
    };
    const initialMode = await page.evaluate(() => document.documentElement.getAttribute("data-mode") || "light");
    const toggledMode = initialMode === "dark" ? "light" : "dark";
    const s0 = await readSnapshot();
    await page.locator(".v-theme-toggle").first().click();
    await settle(toggledMode);
    const s1 = await readSnapshot();
    await page.locator(".v-theme-toggle").first().click();
    await settle(initialMode);
    const s2 = await readSnapshot();
    const synced =
      s0.hostMode === s0.iframeMode &&
      s1.hostMode === s1.iframeMode &&
      s2.hostMode === s2.iframeMode &&
      s1.iframeMode === toggledMode &&
      s0.hasMorphSvg &&
      s1.hasMorphSvg &&
      s2.hasMorphSvg &&
      s0.pathFill !== s1.pathFill &&
      s0.pathFill === s2.pathFill &&
      s0.pathStroke === s2.pathStroke;
    return { passed: synced, steps: [s0, s1, s2] };
  } finally {
    await context.close().catch(() => {});
  }
}

// Compare the unpadded viewBox AND the rendered path to the button. The SVG is
// deliberately larger by --mpad on all sides. Allow CSS border/rounding error.
export function outlineFits({ w, h, viewBox, svg, body }) {
  const parts = viewBox?.trim().split(/[ ,]+/).map(Number);
  if (parts?.length !== 4 || !parts.every(Number.isFinite)) return false;
  const [x, y, width, height] = parts;
  const close = (a, b) => Math.abs(a - b) <= 1.1;
  return w > 0 && h > 0 && x < 0 && y === x &&
    close(width + 2 * x, w) && close(height + 2 * y, h) &&
    close(svg.w, width) && close(svg.h, height) &&
    close(body.x, 0) && close(body.y, 0) && close(body.w, w) && close(body.h, h);
}

export function resizedAndRestored(before, mid, after) {
  return [before, mid, after].every((s) => s.d && outlineFits(s)) &&
    before.w - mid.w >= 50 && after.w === before.w && after.h === before.h &&
    before.viewBox === after.viewBox && before.d === after.d && before.d !== mid.d;
}

function readOutline() {
  const el = document.getElementById("embed-rhythm-select");
  const svg = el.querySelector(":scope > svg.v-morph");
  const body = svg.querySelector("path[data-morph-body]");
  const host = el.getBoundingClientRect();
  const box = (node) => {
    const r = node.getBoundingClientRect();
    return { x: r.left - host.left, y: r.top - host.top, w: r.width, h: r.height };
  };
  return {
    w: host.width, h: host.height, viewBox: svg.getAttribute("viewBox"),
    svg: box(svg), body: box(body), d: body.getAttribute("d"),
  };
}

// Run in a fresh isolated embed for each stimulus. Capture events on the same
// host throughout, including any accidental pointer entry or layout invalidation.
async function observeTrigger(el, kind) {
  await document.fonts.ready;
  let peer;
  if (kind.startsWith("edge")) {
    // Give the Select wrapper two equal rows. Prime the cache with a real
    // size change BEFORE the trial. Only the blank peer moves during it.
    Object.assign(el.parentElement.style, {
      display: "grid", width: "320px", rowGap: "220px", paddingTop: "120px",
    });
    peer = document.createElement("div");
    peer.style.height = el.offsetHeight + "px";
    el.after(peer);
  }
  if (kind === "offscreen" || kind === "hidden") {
    // Calm Select is static by default. Opt into drift so a visible control
    // must write a different path when a far pointer wakes the engine.
    el.dataset.lobes = "3";
    el.dataset.depth = "0.06";
    if (kind === "offscreen") document.body.style.minHeight = "300vh";
  }
  const frame = () => new Promise(requestAnimationFrame);
  await frame();
  await frame();
  const path = el.querySelector(":scope > svg.v-morph path[data-morph-body]");
  const events = [];
  for (const type of ["pointerenter", "pointerdown", "pointercancel", "pointerup", "pointerleave"]) {
    el.addEventListener(type, (e) => events.push({ type, id: e.pointerId, trusted: e.isTrusted, input: e.pointerType }));
  }
  let moves = 0, writes = 0, changes = 0, scrolls = 0, resizes = 0;
  let lastMove;
  document.addEventListener("pointermove", (e) => {
    if (e.isTrusted) {
      moves++;
      lastMove = [e.clientX, e.clientY];
    }
  }, true);
  window.addEventListener("scroll", () => scrolls++, true);
  window.addEventListener("resize", () => resizes++);
  new ResizeObserver((entries) => { resizes += entries.length; }).observe(el);
  new MutationObserver((records) => {
    writes += records.length;
    if (records.some((record) => record.oldValue !== path.getAttribute("d"))) changes++;
  }).observe(path, {
    attributes: true, attributeOldValue: true, attributeFilter: ["d"],
  });
  const box = (node) => {
    const { x, y, width: w, height: h } = node.getBoundingClientRect();
    return { x, y, w, h };
  };
  const initialD = path.getAttribute("d");
  const read = () => {
    const current = el.querySelector(":scope > svg.v-morph path[data-morph-body]");
    if (!el.isConnected || !current?.getAttribute("d") || current.getBBox().width <= 0) {
      throw new Error("Missing outline");
    }
    if (current !== path && kind !== "pointerLeave") throw new Error("Replaced outline");
    return {
      host: box(el), peer: peer && box(peer), top: current.getBBox().y,
      samePath: current === path, initialShape: current.getAttribute("d") === initialD,
      height: document.documentElement.scrollHeight, scrollX, scrollY, scrolls, resizes,
      hidden: document.hidden, visibility: document.visibilityState,
      focused: el === document.activeElement, hover: el.hasAttribute("data-hover"), cssHover: el.matches(":hover"),
      transform: current.ownerSVGElement.style.transform, open: el.getAttribute("aria-expanded"),
      events: [...events], moves, lastMove, writes, changes, time: performance.now(),
    };
  };
  window.c3 = {
    read, swap: () => el.before(peer),
    // Cover the 250 ms idle refresh threshold even on high-refresh displays.
    async sample(ms = 0) {
      const start = performance.now();
      let count = 0;
      do {
        await frame();
        count++;
      } while (count < 3 || performance.now() - start < ms);
      return read();
    },
  };
}

const sample = (page, ms = 0) => page.evaluate((duration) => window.c3.sample(duration), ms);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

async function probeEdge(page, kind, info) {
  const settled = info.settled = await sample(page);
  const before = info.before = await sample(page, 260);
  if (kind !== "edgeStationary") await page.evaluate(() => window.c3.swap());
  const moved = info.moved = await sample(page);
  const target = kind === "edgeOld" ? before.host : moved.host;
  const point = info.point = [Math.round(target.x + target.w / 2), Math.round(target.y - 5)];
  await page.mouse.move(...point);
  const after = info.after = await sample(page, 500);
  info.rise = moved.top - after.top;
  return edgeResponded(kind, info);
}

export function edgeResponded(kind, info) {
  const { settled, before, moved, point, after } = info;
  const swapped = kind === "edgeStationary"
    ? same(before.host, moved.host) && same(before.peer, moved.peer)
    : same(before.host, moved.peer) && same(before.peer, moved.host);
  const unchanged = [moved, after].every((s) =>
    s.height === before.height && s.scrollX === before.scrollX && s.scrollY === before.scrollY &&
    s.scrolls === before.scrolls && s.resizes === before.resizes && !s.hover && !s.cssHover && !s.events.length);
  const rise = moved.top - after.top;
  const target = kind === "edgeOld" ? before.host : moved.host;
  return point[1] < target.y && target.y - point[1] <= 6 &&
    Math.abs(point[0] - target.x - target.w / 2) <= 0.5 &&
    settled.writes === before.writes && same(settled.host, before.host) &&
    swapped && unchanged && before.peer.y - before.host.y > 200 &&
    same(moved.host, after.host) && moved.writes === before.writes &&
    after.moves > moved.moves && same(after.lastMove, point) &&
    (kind === "edgeOld" ? after.writes === moved.writes && rise === 0 : after.writes > moved.writes && rise > 0.5);
}

async function probeDrawing(page, kind, info) {
  // Cross two idle refresh boundaries under identical neutral pointer traffic.
  const phase = async (name) => {
    const rows = info[name] = [await sample(page)];
    for (const x of [20, 30]) {
      await sample(page, 260);
      await page.mouse.move(x, 800);
      rows.push(await sample(page));
    }
    return rows;
  };
  const initial = await phase("visible");
  const hidden = kind === "hidden";
  info.visibilityStimulus = hidden ? "synthetic document visibility" : "window scroll";
  if (hidden) {
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { configurable: true, value: true });
      Object.defineProperty(document, "visibilityState", { configurable: true, value: "hidden" });
      document.dispatchEvent(new Event("visibilitychange"));
    });
  } else {
    await page.evaluate(() => window.scrollTo({ top: innerHeight, behavior: "instant" }));
  }
  const away = await phase("away");
  if (hidden) {
    await page.evaluate(() => {
      delete document.hidden;
      delete document.visibilityState;
      document.dispatchEvent(new Event("visibilitychange"));
    });
  } else {
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
  }
  const restored = await phase("restored");
  const visible = (s) => !s.hidden && s.visibility === "visible" && s.host.y >= 0 && s.host.y + s.host.h <= VIEWPORT.height;
  const drawing = (rows) => rows.every(visible) &&
    rows[1].changes > rows[0].changes && rows[2].changes > rows[1].changes;
  const stimulated = (rows) => rows[1].moves > rows[0].moves && rows[2].moves > rows[1].moves;
  return [initial, away, restored].every(stimulated) && drawing(initial) && drawing(restored) &&
    away.every((s) => hidden ? s.hidden && s.visibility === "hidden" : !s.hidden && s.host.y + s.host.h < 0) &&
    away[2].writes === away[0].writes && same(initial[0].host, restored[2].host) && !restored[2].events.length;
}

async function probePointer(page, kind, info) {
  const start = info.start = await sample(page);
  const { x, y, w, h } = start.host;
  const center = { x: x + w / 2, y: y + h / 2 };
  if (kind === "pointerCancel") {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [center] });
    await page.waitForFunction(() => window.c3.read().transform.startsWith("scale("), null, { timeout: 2000 });
    info.pressed = await sample(page);
    await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    await page.waitForFunction(() => {
      const s = window.c3.read();
      return !s.transform && s.initialShape;
    }, null, { timeout: 2000 });
    const end = info.end = await sample(page);
    return !start.hover && info.pressed.hover && !!info.pressed.transform && !end.hover && !end.transform && end.initialShape &&
      end.open === "false" && end.events.every((e) => e.input === "touch" && e.trusted && e.id === end.events[0].id) &&
      same(end.events.map((e) => e.type), ["pointerenter", "pointerdown", "pointercancel", "pointerleave"]);
  }
  await page.mouse.move(center.x, center.y);
  const entered = info.entered = await sample(page);
  // Repaint the focused control while the mouse is still over it.
  await page.locator("#embed-rhythm-select").focus();
  // aria-busy exercises the same state-only Host::sync path as opening
  // without a modal shield taking the pointer away from the trigger.
  await page.locator("#embed-rhythm-select").evaluate((el) => el.setAttribute("aria-busy", "true"));
  const focused = info.focused = await sample(page);
  await page.mouse.move(10, 800);
  const end = info.end = await sample(page);
  return !start.hover && entered.hover && entered.cssHover && focused.focused && focused.hover && focused.cssHover && focused.samePath &&
    !end.hover && !end.cssHover && end.events.every((e) => e.input === "mouse" && e.trusted) &&
    same(end.events.map((e) => e.type), ["pointerenter", "pointerleave"]);
}

async function checkElementResize(page) {
  const trigger = page.locator("#embed-rhythm-select");
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const before = await readSettledOutline(page);
  const saved = await trigger.evaluate((el) => {
    const style = el.parentElement.style;
    const original = [style.width, style.getPropertyPriority("width")];
    style.width = Math.round(el.offsetWidth * 0.65) + "px";
    return original;
  });
  const mid = await readSettledOutline(page);
  await trigger.evaluate((el, [width, priority]) => {
    el.parentElement.style.setProperty("width", width, priority);
  }, saved);
  const after = await readSettledOutline(page);
  return { before, mid, after, passed: resizedAndRestored(before, mid, after) };
}

async function readSettledOutline(page) {
  // Allow the ResizeObserver notification and the next batched draw.
  await page.evaluate(async () => {
    for (let i = 0; i < 3; i++) await new Promise(requestAnimationFrame);
  });
  const box = await page.evaluate(readOutline);
  box.d = box.d && crypto.createHash("sha256").update(box.d).digest("hex");
  return box;
}

async function runGeometryChecks(browser, origin) {
  const results = {};
  for (const kind of ["elementResize", "edgeStationary", "edgeNew", "edgeOld", "offscreen", "hidden", "pointerLeave", "pointerCancel"]) {
    const context = await browser.newContext({ viewport: VIEWPORT, hasTouch: kind === "pointerCancel" });
    const info = results[kind] = { passed: false, errors: [] };
    try {
      const page = await context.newPage();
      page.on("pageerror", (e) => info.errors.push(e.message));
      await page.goto(`${origin}/embed/?name=select&revision=0&compact=false`);
      await page.waitForSelector("#embed-rhythm-select > svg.v-morph path[data-morph-body][d]", { timeout: 15000 });
      await page.mouse.move(10, 800);
      if (kind === "elementResize") {
        Object.assign(info, await checkElementResize(page));
        continue;
      }
      await page.locator("#embed-rhythm-select").evaluate(observeTrigger, kind);
      const probe = kind.startsWith("edge") ? probeEdge : kind.startsWith("pointer") ? probePointer : probeDrawing;
      info.passed = await probe(page, kind, info);
    } catch (error) {
      info.errors.push(error.message);
    } finally {
      await context.close();
      if (info.errors.length) info.passed = false;
    }
  }
  return results;
}

async function runMorphRuntimeChecks(browser, origin) {
  const results = {};

  // 1. Scroll-into-view wakeup: scroll a morphed host button into view on /docs/select and hover it.
  {
    const context = await browser.newContext({ viewport: VIEWPORT });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    try {
      await page.goto(`${origin}/docs/select`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector(".v-morph-host.v-morph-live > svg.v-morph path[data-morph-body]", { timeout: 15000 });
      await page.waitForTimeout(300);
      const targetInfo = await page.evaluate(() => {
        const nodes = [...document.querySelectorAll("button.v-morph-host.v-morph-live")].filter((el) => {
          const p = el.querySelector(":scope > svg.v-morph path[data-morph-body]");
          return p && (p.getAttribute("d") ?? "").length > 0 && el.getBoundingClientRect().width > 20;
        });
        const chosen = nodes[nodes.length - 1];
        if (!chosen) return null;
        chosen.scrollIntoView({ block: "center", behavior: "instant" });
        chosen.setAttribute("data-c2-scroll-target", "1");
        return {
          beforeD: chosen.querySelector(":scope > svg.v-morph path[data-morph-body]")?.getAttribute("d") ?? "",
          text: (chosen.textContent ?? "").trim().slice(0, 40),
        };
      });
      if (!targetInfo) {
        results.scrollWakeup = { passed: false, reason: "no morphed button found on /docs/select" };
      } else {
        await page.waitForTimeout(120);
        const btn = page.locator('[data-c2-scroll-target="1"]').first();
        const box = await btn.boundingBox();
        if (!box) {
          results.scrollWakeup = { passed: false, reason: "scroll target missing bounding box" };
        } else {
          await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
          await page.waitForTimeout(250);
          const after = await btn.evaluate((el) => ({
            afterD: el.querySelector(":scope > svg.v-morph path[data-morph-body]")?.getAttribute("d") ?? "",
            hasHover: el.hasAttribute("data-hover"),
          }));
          results.scrollWakeup = {
            passed: errors.length === 0 && after.afterD.length > 0 && after.afterD !== targetInfo.beforeD,
            changedPath: after.afterD !== targetInfo.beforeD,
            hasHover: after.hasHover,
            text: targetInfo.text,
            errors,
          };
        }
      }
    } finally {
      await context.close().catch(() => {});
    }
  }

  // 2. Viewport resize & visibility re-entry on isolated Select.
  {
    const context = await browser.newContext({ viewport: VIEWPORT });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    try {
      await page.goto(`${origin}/embed/?name=select&revision=0&compact=false`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector("#embed-rhythm-select > svg.v-morph path[data-morph-body]", { timeout: 15000 });
      await page.waitForTimeout(250);

      const before = await readSettledOutline(page);
      await page.setViewportSize({ width: 320, height: 700 });
      const mid = await readSettledOutline(page);
      await page.setViewportSize(VIEWPORT);
      const after = await readSettledOutline(page);

      const trigger = page.locator("#embed-rhythm-select");
      await trigger.click();
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
      results.viewportResize = {
        passed: errors.length === 0 && resizedAndRestored(before, mid, after),
        before,
        mid,
        after,
        errors,
      };

      // Visibility re-entry: simulate hidden -> visible transitions via visibilitychange and verify Select stays live.
      await page.evaluate(() => {
        const origState = Object.getOwnPropertyDescriptor(Document.prototype, "visibilityState");
        const origHidden = Object.getOwnPropertyDescriptor(Document.prototype, "hidden");
        Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
        Object.defineProperty(document, "hidden", { configurable: true, get: () => true });
        document.dispatchEvent(new Event("visibilitychange"));
        setTimeout(() => {
          if (origState) Object.defineProperty(document, "visibilityState", origState);
          else delete document.visibilityState;
          if (origHidden) Object.defineProperty(document, "hidden", origHidden);
          else delete document.hidden;
          document.dispatchEvent(new Event("visibilitychange"));
        }, 60);
      });
      await page.waitForTimeout(220);
      await trigger.click();
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
      results.visibilityReentry = { passed: errors.length === 0, errors };
    } finally {
      await context.close().catch(() => {});
    }
  }

  // 3. Reduced motion: resting path renders, Select opens/closes, and 1 s idle trace has 0 FireAnimationFrame.
  {
    const context = await browser.newContext({ viewport: VIEWPORT, reducedMotion: "reduce" });
    const page = await context.newPage();
    const cdp = await context.newCDPSession(page);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    try {
      await page.goto(`${origin}/embed/?name=select&revision=0&compact=false`, { waitUntil: "domcontentloaded" });
      await page.waitForSelector("#embed-rhythm-select > svg.v-morph path[data-morph-body]", { timeout: 15000 });
      await page.waitForTimeout(400);
      const restingD = await page.evaluate(
        () => document.querySelector("#embed-rhythm-select > svg.v-morph path[data-morph-body]")?.getAttribute("d") ?? "",
      );
      const trigger = page.locator("#embed-rhythm-select");
      await trigger.click();
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await page.locator('[data-slot="select-content"][data-state="open"]').waitFor({ state: "hidden", timeout: 4000 });
      await page.waitForTimeout(300);

      await cdp.send("Tracing.start", { categories: "devtools.timeline", transferMode: "ReturnAsStream" });
      const streamPromise = new Promise((resolve) => {
        cdp.once("Tracing.tracingComplete", (ev) => resolve(ev.stream));
      });
      await page.waitForTimeout(1000);
      await cdp.send("Tracing.end");
      const stream = await streamPromise;
      const chunks = [];
      while (true) {
        const r = await cdp.send("IO.read", { handle: stream, size: 1024 * 1024 });
        chunks.push(r.data);
        if (r.eof) break;
      }
      await cdp.send("IO.close", { handle: stream });
      const traceData = JSON.parse(chunks.join(""));
      const fireAfCount = (traceData.traceEvents ?? []).filter((e) => e.name === "FireAnimationFrame").length;
      results.reducedMotion = {
        passed: errors.length === 0 && restingD.length > 0 && fireAfCount === 0,
        restingPathLength: restingD.length,
        idleFireAnimationFrameCount: fireAfCount,
        errors,
      };
    } finally {
      await context.close().catch(() => {});
    }
  }

  return { ...results, ...(await runGeometryChecks(browser, origin)) };
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const outDir = path.resolve(args.outDir);
  const tracesDir = path.join(outDir, "traces");
  fs.mkdirSync(tracesDir, { recursive: true });

  const hashes = verifyHashes(args.docsDir, args.expectedHostSha256, args.expectedEmbedSha256);
  const server = await serveDir(args.docsDir);
  const browser = await launchForGpu(args.gpu);
  try {
    const runs = args.morphOnly && !args.p3Check ? [] : [
      await runVariant(browser, server.origin, {
        label: "isolated-unmodified",
        routePath: "/embed/?name=select&revision=0&compact=false",
        cssMode: "unmodified",
        tracesDir,
      }),
      await runVariant(browser, server.origin, {
        label: "isolated-no-morph-has",
        routePath: "/embed/?name=select&revision=0&compact=false",
        cssMode: "no-morph-has",
        tracesDir,
      }),
      await runVariant(browser, server.origin, {
        label: "isolated-no-all-has",
        routePath: "/embed/?name=select&revision=0&compact=false",
        cssMode: "no-all-has",
        tracesDir,
      }),
      await runVariant(browser, server.origin, {
        label: "docs-full-unmodified",
        routePath: "/docs/select",
        cssMode: "unmodified",
        tracesDir,
      }),
    ];
    let p3Checks = null;
    let heroTransparency = null;
    let themeSync = null;
    let morphRuntimeChecks = null;
    if (args.p3Check) {
      p3Checks = [
        await runP3FirstSecondCheck(browser, server.origin, {
          label: "isolated",
          routePath: "/embed/?name=select&revision=0&compact=false",
          tracesDir,
        }),
        await runP3FirstSecondCheck(browser, server.origin, {
          label: "docs-full",
          routePath: "/docs/select",
          tracesDir,
        }),
      ];
      heroTransparency = await runHeroTransparencyCheck(browser, server.origin);
      themeSync = await runThemeSyncCheck(browser, server.origin);
    }
    if (args.p3Check || args.morphOnly) {
      morphRuntimeChecks = await runMorphRuntimeChecks(browser, server.origin);
    }
    const result = {
      timestampUtc: new Date().toISOString(),
      label: args.label,
      hashes,
      gpu: args.gpu,
      runs,
      p3Checks,
      heroTransparency,
      themeSync,
      morphRuntimeChecks,
    };
    fs.writeFileSync(path.join(outDir, "select-attribution.json"), JSON.stringify(result, null, 2));

    const lines = [
      `# Select Attribution Probe (${args.label})`,
      "",
      `- Host SHA-256: \`${hashes.host.sha256}\` (${hashes.host.bytes} raw / ${hashes.host.gzip9Bytes} gz-9, verified)`,
      `- Embed SHA-256: \`${hashes.embed.sha256}\` (${hashes.embed.bytes} raw / ${hashes.embed.gzip9Bytes} gz-9, verified)`,
      "",
      "| Label | Route | CSS Mode | ET p50/p95/max | Proc p95 | Pres p95 | Usable p95 | 60ms ULT cnt/sum/max | 60ms :has() (html/btn/tot) | 400ms ULT cnt/sum/max |",
      "| --- | --- | --- | --- | ---: | ---: | ---: | --- | --- | --- |",
    ];
    for (const r of runs) {
      const u60 = r.trace?.win60ms?.updateLayoutTree ?? {};
      const h60 = r.trace?.win60ms?.hasInvalidations ?? {};
      const u400 = r.trace?.win400ms?.updateLayoutTree ?? {};
      lines.push(
        `| \`${r.label}\` | \`${r.routePath}\` | \`${r.cssMode}\` | ${r.eventTimingMs.p50}/${r.eventTimingMs.p95}/${r.eventTimingMs.max} | ${r.processingMs.p95} | ${r.presentationDelayMs.p95} | ${r.usableMenuMs.p95} | ${u60.count}/${u60.sum}/${u60.max} | ${h60.html}/${h60.button}/${h60.total} | ${u400.count}/${u400.sum}/${u400.max} |`,
      );
    }
    if (p3Checks) {
      lines.push(
        "",
        "## P3-Matching First-Open (`rep=0`) & Second-Open (`rep=1`) (3 fresh visits)",
        "",
        "| Route | Rep | ET p50/p95/max | Inp p95 | Proc p95 | Pres p95 | Usable p95 | Morph SVG kept | 60ms ULT cnt/sum/max | 60ms :has() (html/btn/tot) |",
        "| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- |",
      );
      for (const c of p3Checks) {
        const u60 = c.firstOpenTrace?.win60ms?.updateLayoutTree ?? {};
        const h60 = c.firstOpenTrace?.win60ms?.hasInvalidations ?? {};
        lines.push(
          `| \`${c.label}\` | \`rep=0\` | ${c.rep0FirstOpen.eventTimingMs.p50}/${c.rep0FirstOpen.eventTimingMs.p95}/${c.rep0FirstOpen.eventTimingMs.max} | ${c.rep0FirstOpen.inputDelayMs.p95} | ${c.rep0FirstOpen.processingMs.p95} | ${c.rep0FirstOpen.presentationDelayMs.p95} | ${c.rep0FirstOpen.usableMenuMs.p95} | ${c.morphSvgIdentityPreserved} | ${u60.count}/${u60.sum}/${u60.max} | ${h60.html}/${h60.button}/${h60.total} |`,
          `| \`${c.label}\` | \`rep=1\` | ${c.rep1SecondOpen.eventTimingMs.p50}/${c.rep1SecondOpen.eventTimingMs.p95}/${c.rep1SecondOpen.eventTimingMs.max} | ${c.rep1SecondOpen.inputDelayMs.p95} | ${c.rep1SecondOpen.processingMs.p95} | ${c.rep1SecondOpen.presentationDelayMs.p95} | ${c.rep1SecondOpen.usableMenuMs.p95} | ${c.morphSvgIdentityPreserved} | — | — |`,
        );
      }
    }
    if (heroTransparency) {
      lines.push("", "## Hero Assembly Transparency Check", "");
      for (const h of heroTransparency) {
        lines.push(`- \`${h.mode}\`: passed=${h.passed}, data-widget=\`${h.htmlWidget}\`, htmlBg=\`${h.htmlBg}\`, bodyBg=\`${h.bodyBg}\``);
      }
    }
    if (themeSync) {
      lines.push("", "## Live Theme Sync Check (`/docs/select`)", "");
      lines.push(`- passed=${themeSync.passed}`);
      for (const [idx, s] of themeSync.steps.entries()) {
        lines.push(`  - step ${idx}: host=\`${s.hostMode}\`, iframe=\`${s.iframeMode}\`, fill=\`${s.pathFill}\`, stroke=\`${s.pathStroke}\`, --mfill=\`${s.computedMfill}\`, --mstroke=\`${s.computedMstroke}\``);
      }
    }
    if (morphRuntimeChecks) {
      lines.push("", "## Morph Runtime Contract Checks", "");
      for (const [name, info] of Object.entries(morphRuntimeChecks)) {
        lines.push(`- \`${name}\`: passed=${info.passed} ${JSON.stringify(info)}`);
      }
    }
    const md = `${lines.join("\n")}\n`;
    fs.writeFileSync(path.join(outDir, "select-attribution.md"), md);
    console.log(md);
    if (morphRuntimeChecks && Object.values(morphRuntimeChecks).some((check) => check.passed !== true)) {
      process.exitCode = 1;
    }
  } finally {
    await browser.close().catch(() => {});
    await server.close().catch(() => {});
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
