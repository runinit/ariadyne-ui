#!/usr/bin/env node
// Controlled read-only Select attribution probe against the preserved 5c61ff0 baseline release.
// Never modifies --docs-dir; performs in-memory CSS rule A/B via Playwright route interception.
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { launchBrowser, serveDir } from "../browser.mjs";

const EXPECTED_HOST_SHA256 = "38e277d59bebe81cf2fe581d7a74d5a857f0972ef990779a87ad2282b6eecaa0";
const EXPECTED_EMBED_SHA256 = "9b26f9f68bd6bbcee0476b46825db8205ad07c1464c93fa8fc2c26a582763a9e";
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
  };
  for (let i = 0; i < argv.length; i += 1) {
    const tok = argv[i];
    if (!tok.startsWith("--")) throw new Error(`Unexpected argument: ${tok}`);
    const eq = tok.indexOf("=");
    const key = eq === -1 ? tok.slice(2) : tok.slice(2, eq);
    const val = eq === -1 ? argv[++i] : tok.slice(eq + 1);
    if (key === "docs-dir") args.docsDir = val;
    else if (key === "gpu") args.gpu = val;
    else if (key === "out-dir") args.outDir = val;
    else throw new Error(`Unknown flag: --${key}`);
  }
  if (!args.docsDir || !args.outDir) {
    throw new Error("--docs-dir and --out-dir are required");
  }
  return args;
}

function verifyHashes(docsDir) {
  const findWasm = (subdir) => {
    const d = path.join(path.resolve(docsDir), subdir);
    const files = fs.readdirSync(d).filter((f) => f.endsWith(".wasm"));
    if (files.length !== 1) throw new Error(`Expected 1 wasm in ${d}, found ${files.length}`);
    const buf = fs.readFileSync(path.join(d, files[0]));
    return {
      file: `${subdir}/${files[0]}`,
      bytes: buf.byteLength,
      sha256: crypto.createHash("sha256").update(buf).digest("hex"),
    };
  };
  const host = findWasm("assets");
  const embed = findWasm("embed/assets");
  if (host.sha256 !== EXPECTED_HOST_SHA256) {
    throw new Error(`Host SHA mismatch: expected ${EXPECTED_HOST_SHA256}, got ${host.sha256}`);
  }
  if (embed.sha256 !== EXPECTED_EMBED_SHA256) {
    throw new Error(`Embed SHA mismatch: expected ${EXPECTED_EMBED_SHA256}, got ${embed.sha256}`);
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

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const outDir = path.resolve(args.outDir);
  const tracesDir = path.join(outDir, "traces");
  fs.mkdirSync(tracesDir, { recursive: true });

  const hashes = verifyHashes(args.docsDir);
  const server = await serveDir(args.docsDir);
  const browser = await launchForGpu(args.gpu);
  try {
    const runs = [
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
    const result = { timestampUtc: new Date().toISOString(), hashes, gpu: args.gpu, runs };
    fs.writeFileSync(path.join(outDir, "select-attribution.json"), JSON.stringify(result, null, 2));

    const lines = [
      "# Select Attribution Probe (baseline 5c61ff0)",
      "",
      `- Host SHA-256: \`${hashes.host.sha256}\` (verified)`,
      `- Embed SHA-256: \`${hashes.embed.sha256}\` (verified)`,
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
    const md = `${lines.join("\n")}\n`;
    fs.writeFileSync(path.join(outDir, "select-attribution.md"), md);
    console.log(md);
  } finally {
    await browser.close().catch(() => {});
    await server.close().catch(() => {});
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
