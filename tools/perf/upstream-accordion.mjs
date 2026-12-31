// Matched local parity specimens. Build the release gallery first. The React build is outside the timing window.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { decodeSafePathname, launchBrowser, MIME_TYPES, resolveStaticFile } from "../browser.mjs";
import { verifyAppBundle } from "../build-provenance.mjs";
import { buildUpstream, out as upstream } from "../parity/build.mjs";
import { PROFILES } from "./workloads/common.mjs";
import { computeDistribution } from "./metrics.mjs";

const root = path.resolve(import.meta.dirname, "../..");
const components = {
  accordion: { trigger: '#acc-faq-two [data-slot="accordion-trigger"]', text: "Second question", attribute: "aria-expanded", initial: "false" },
  select: { trigger: "#sel-main", text: "Daily", attribute: "aria-expanded", initial: "false", event: "pointerdown" },
  "dropdown-menu": { trigger: "#open", text: "Note actions", attribute: "aria-expanded", initial: "false", event: "pointerdown" },
  calendar: { trigger: '#cal-main [data-date="2026-09-13"]', alternate: '#cal-main [data-date="2026-09-12"]', text: "13", attribute: "data-state", initial: "inactive", selected: "active" },
  "bar-chart": { trigger: ".v-chart-legend > button:first-of-type", text: "Notes", attribute: "aria-pressed", initial: "true" },
  "organism-assembly": { trigger: '[data-assembly-choice="focus"]', alternate: '[data-assembly-choice="profile"]', text: "Focus", attribute: "aria-pressed", initial: "false", selected: "true" },
};

export async function measureVisit(browser, url, count = 21, component = "accordion", { touch = false, motion = false } = {}) {
  const config = components[component];
  if (!Object.hasOwn(components, component)) throw new Error(`unknown component: ${component}`);
  const { viewport, hasTouch, isMobile } = PROFILES[touch ? "mobile-390-touch" : "desktop-1280"];
  const context = await browser.newContext({ viewport, hasTouch, isMobile, reducedMotion: motion ? "no-preference" : "reduce" });
  const errors = [];
  try {
    const page = await context.newPage();
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400 && !response.url().endsWith("/favicon.ico")) errors.push(`${response.status()} ${response.url()}`);
    });
    await page.route((u) => u.origin !== new URL(url).origin, (route) => route.abort());
    await page.goto(url);
    let button = page.locator(config.trigger);
    await button.waitFor({ state: "visible", timeout: 15000 });
    assert.equal(await button.count(), 1, `expected one ${component} trigger`);
    assert.equal((await button.innerText()).trim(), config.text);
    assert.equal(await button.getAttribute(config.attribute), config.initial, "unexpected initial state");
    if (config.alternate) assert.equal(await page.locator(config.alternate).getAttribute(config.attribute), config.selected);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(250);
    const rows = [];
    for (let i = 0; i < count; i++) {
      const selector = config.alternate && i % 2 ? config.alternate : config.trigger;
      button = page.locator(selector);
      const before = await button.getAttribute(config.attribute);
      if (config.alternate || config.event) assert.equal(before, config.initial, "action must start inactive");
      else assert(["true", "false"].includes(before), `invalid initial state: ${before}`);
      const expected = config.selected ?? (before === "true" ? "false" : "true");
      await page.evaluate(({ selector, expected, attribute, event }) => {
        const element = document.querySelector(selector);
        window.__interactionSample = null;
        element.addEventListener(event, () => {
          const start = performance.now();
          const observer = new MutationObserver(() => {
            if (element.getAttribute(attribute) !== expected) return;
            observer.disconnect();
            const mutationMs = performance.now() - start;
            requestAnimationFrame(() => requestAnimationFrame(() => {
              window.__interactionSample = { mutationMs, ms: performance.now() - start, state: element.getAttribute(attribute) };
            }));
          });
          observer.observe(element, { attributes: true, attributeFilter: [attribute] });
          setTimeout(() => observer.disconnect(), 2000);
        }, { once: true, capture: true });
      }, { selector, expected, attribute: config.attribute, event: config.event ?? "click" });
      try {
        if (touch) await button.tap({ timeout: 2000 });
        else await button.click({ timeout: 2000 });
        await page.waitForFunction(() => window.__interactionSample !== null, null, { timeout: 2000 });
        const sample = await page.evaluate(() => window.__interactionSample);
        rows.push({ expected, ...sample, ok: sample.state === expected });
      } catch (error) {
        rows.push({ expected, state: await button.getAttribute(config.attribute), ms: null, ok: false, error: error.message.split("\n")[0] });
      }
      if (rows.at(-1).ok && config.event === "pointerdown") {
        await page.keyboard.press("Escape");
        await button.waitFor({ state: "visible", timeout: 2000 });
        await page.waitForFunction(({ selector, attribute }) => document.querySelector(selector)?.getAttribute(attribute) === "false",
          { selector, attribute: config.attribute }, { timeout: 2000 });
      }
      // A failed action invalidates later state comparisons for this visit.
      if (!rows.at(-1).ok) break;
      if (motion) await page.waitForTimeout(500);
    }
    if (errors.length) throw new Error(errors.join("; "));
    return rows;
  } finally {
    await context.close();
  }
}

export function summarize(visits, plannedPerVisit = 21) {
  const rows = visits.flat();
  function stats(samples, key) {
    const distribution = computeDistribution(samples.filter((row) => row.ok).map((row) => row[key]));
    return { medianMs: distribution.median, p95Ms: distribution.p95, maxMs: distribution.max };
  }
  const first = visits.map((visit) => visit[0]).filter(Boolean);
  const warm = visits.flatMap((visit) => visit.slice(1));
  const successful = rows.filter((row) => row.ok && Number.isFinite(row.ms) && Number.isFinite(row.mutationMs));
  return { planned: visits.length * plannedPerVisit, notAttempted: visits.length * plannedPerVisit - rows.length,
    attempted: rows.length, succeeded: successful.length, missed: rows.length - successful.length,
    firstUse: { mutation: stats(first, "mutationMs"), twoFrames: stats(first, "ms") },
    warm: { mutation: stats(warm, "mutationMs"), twoFrames: stats(warm, "ms") },
    visits: visits.map((visit) => ({ attempted: visit.length, missed: visit.filter((row) => !row.ok).length,
      warmMutation: stats(visit.slice(1), "mutationMs"), warmTwoFrames: stats(visit.slice(1), "ms") })) };
}

function digest(dir) {
  const hash = createHash("sha256");
  function visit(base, rel = "") {
    for (const entry of fs.readdirSync(path.join(base, rel), { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
      const name = path.join(rel, entry.name);
      if (entry.isDirectory()) visit(base, name);
      else if (entry.isFile()) hash.update(name).update("\0").update(fs.readFileSync(path.join(base, name)));
    }
  }
  visit(dir);
  return hash.digest("hex");
}

function git(dir, ...args) {
  return execFileSync("git", ["-C", dir, ...args], { encoding: "utf8" }).trim();
}

function sources() {
  const reference = path.join(root, "upstream");
  assert.equal(git(reference, "status", "--porcelain"), "", "benchmark needs a clean upstream checkout");
  return {
    revision: git(root, "rev-parse", "HEAD"),
    dirty: git(root, "status", "--porcelain"),
    upstreamRevision: git(reference, "rev-parse", "HEAD"),
    paritySources: digest(path.join(root, "tools/parity")),
  };
}

async function main() {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { component: { type: "string", multiple: true }, touch: { type: "boolean" }, motion: { type: "boolean" } },
  });
  const component = values.component?.[0] ?? "accordion";
  const galleryArg = positionals[0] ?? process.env.GALLERY_PUBLIC_DIR;
  if (!galleryArg || positionals.length > 1 || values.component?.length > 1 || !Object.hasOwn(components, component)) {
    throw new Error(`usage: node tools/perf/upstream-accordion.mjs [gallery-public-dir] [--component=${Object.keys(components).join("|")}] [--touch] [--motion]`);
  }
  const gallery = path.resolve(galleryArg);
  const bundle = verifyAppBundle(gallery, { app: "gallery", expectedProfile: "release" });
  const source = sources();
  await buildUpstream({ freshCss: true });
  const gallerySha256 = digest(gallery), upstreamSha256 = digest(upstream);
  const page = '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><link rel="stylesheet" href="/upstream.css"></head><body><div></div><div id="main"></div><script type="module" src="/js/upstream.js"></script></body></html>';
  const server = http.createServer((req, res) => {
    const pathname = decodeSafePathname(req.url);
    if (pathname === null) return res.writeHead(400).end();
    if (pathname === "/upstream") return res.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end(page);
    const resolved = resolveStaticFile([upstream, gallery], pathname);
    if (!resolved.file) return res.writeHead(resolved.status).end();
    res.writeHead(200, { "content-type": MIME_TYPES[path.extname(resolved.file)] ?? "application/octet-stream" });
    fs.createReadStream(resolved.file).pipe(res);
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  let browser;
  try {
    browser = await launchBrowser();
    const origin = `http://127.0.0.1:${server.address().port}`;
    const results = { upstream: [], ariadyne: [] };
    for (let visit = 0; visit < 5; visit++) {
      const order = visit % 2 ? ["ariadyne", "upstream"] : ["upstream", "ariadyne"];
      for (const side of order) {
        const url = `${origin}/${side === "upstream" ? "upstream" : ""}?only=${component}&mode=light`;
        results[side].push(await measureVisit(browser, url, 21, component, values));
      }
    }
    assert.deepEqual(sources(), source, "source checkout changed during comparison");
    verifyAppBundle(gallery, { app: "gallery", expectedProfile: "release" });
    assert.equal(digest(gallery), gallerySha256, "gallery changed during measurement");
    assert.equal(digest(upstream), upstreamSha256, "upstream changed during measurement");
    const report = {
      metric: `${components[component].event ?? "click"} capture to ${components[component].attribute} mutation and second animation frame after mutation, milliseconds; first interaction separate`,
      component, profile: values.touch ? "mobile-390-touch" : "desktop-1280",
      reducedMotion: !values.motion,
      limits: "local specimens; does not measure input queue delay, first load, presentation, or full docs pages",
      provenance: { ...source,
        galleryPath: gallery, gallerySha256, upstreamPath: upstream, upstreamSha256,
        wasmSha256: bundle.wasmSha256, wasmOptApplied: bundle.wasmOptApplied, toolchain: bundle.manifest.toolchain,
        browser: browser.version(), node: process.version, platform: `${os.platform()} ${os.release()} ${os.arch()}`,
        cpu: os.cpus()[0]?.model, logicalCpus: os.availableParallelism(), loadAverage: os.loadavg(), timestamp: new Date().toISOString() },
      visits: results, summary: Object.fromEntries(Object.entries(results).map(([side, visits]) => [side, summarize(visits)])),
    };
    console.log(JSON.stringify(report, null, 2));
    if (Object.values(report.summary).some((side) => side.missed > 0)) process.exitCode = 1;
  } finally {
    await browser?.close();
    await new Promise((resolve) => server.close(resolve));
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => { console.error(error); process.exitCode = 1; });
}
