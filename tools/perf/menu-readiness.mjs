// Compare verified release gallery bundles. Timings run serially in alternating order.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../browser.mjs";
import { verifyAppBundle } from "../build-provenance.mjs";
import { computeDistribution } from "./metrics.mjs";

const root = fileURLToPath(new URL("../..", import.meta.url));
const usage = "node tools/perf/menu-readiness.mjs --baseline DIR --baseline-root ROOT [--candidate DIR --candidate-root ROOT] [--baseline-sha SHA --candidate-sha SHA] [--visits N --opens N --reverse --motion --fresh-browser]";

function positiveInteger(value, minimum, name) {
  const parsed = Number(value);
  if (!Number.isSafeInteger(parsed) || parsed < minimum) throw new Error(`${name} must be an integer >= ${minimum}`);
  return parsed;
}

function bundle(dir, repoRoot, expectedSha) {
  if (!dir || !repoRoot) throw new Error(usage);
  if (expectedSha && !/^[a-f0-9]{64}$/i.test(expectedSha)) throw new Error("Expected SHA must contain 64 hexadecimal characters");
  const result = verifyAppBundle(path.resolve(dir), {
    app: "gallery", expectedProfile: "release", expectedBasePath: "", repoRoot: path.resolve(repoRoot),
    env: { ...process.env, ARIADYNE_SOURCE_ROOT: root },
  });
  if (expectedSha) assert.equal(result.wasmSha256, expectedSha.toLowerCase(), "Gallery Wasm SHA mismatch");
  return result;
}

function stats(rows, key) {
  const values = rows.map(({ sample, visit, rep }) => ({ value: sample?.[key], visit, rep }));
  const { validCount, missingCount, min, median, p95, max, iqr, perVisitSpread } = computeDistribution(values);
  return { validCount, missingCount, min, median, p95, worst: max, iqr, perVisitSpread };
}

export function summarize(visits, plannedOpens) {
  const rows = visits.flatMap((entry, visit) => entry.samples.map((sample, rep) => ({ sample, visit, rep })));
  const first = rows.filter(({ rep }) => rep === 0);
  const warm = rows.filter(({ rep }) => rep > 0);
  const measure = (group) => ({
    attempted: group.length,
    missed: group.filter(({ sample }) => !Number.isFinite(sample.hitMs)).length,
    ...Object.fromEntries(["hitMs", "ariaMs", "nodeMs", "firstFrameMs", "secondFrameMs", "framesToHit"]
      .map((key) => [key, stats(group, key)])),
  });
  return {
    planned: visits.length * plannedOpens, attempted: rows.length,
    notAttempted: visits.length * plannedOpens - rows.length,
    hit: rows.filter(({ sample }) => Number.isFinite(sample.hitMs)).length,
    missed: rows.filter(({ sample }) => !Number.isFinite(sample.hitMs)).length,
    ariaMissed: rows.filter(({ sample }) => !Number.isFinite(sample.ariaMs)).length,
    actionsPlanned: visits.length,
    actionsAttempted: visits.filter((v) => v.action !== null).length,
    actionsSucceeded: visits.filter((v) => v.action === true).length,
    actionsMissed: visits.filter((v) => v.action === false).length,
    actionsNotAttempted: visits.filter((v) => v.action === null).length,
    first: measure(first), warm: measure(warm),
  };
}

async function visit(browser, origin, opens, motion) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, reducedMotion: motion ? "no-preference" : "reduce" });
  const result = { samples: [], action: null, errors: [] };
  try {
    const page = await context.newPage();
    page.on("pageerror", (error) => result.errors.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400 && !response.url().endsWith("/favicon.ico")) result.errors.push(`${response.status()} ${response.url()}`);
    });
    await page.route((url) => url.origin !== origin, (route) => route.abort());
    await page.goto(`${origin}/?only=dropdown-menu&mode=light`);
    const trigger = page.locator("#open");
    await trigger.waitFor({ state: "visible", timeout: 15000 });
    assert.equal((await trigger.innerText()).trim(), "Note actions");
    assert.equal((await page.locator("#status").innerText()).trim(), "Ready");
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(250);
    for (let rep = 0; rep < opens; rep++) {
      assert.equal(await trigger.getAttribute("aria-expanded"), "false");
      await page.evaluate(() => {
        const trigger = document.querySelector("#open");
        window.__menuReadiness = null;
        trigger.addEventListener("pointerdown", () => {
          const start = performance.now();
          const sample = { ariaMs: null, nodeMs: null, firstFrameMs: null, secondFrameMs: null, hitMs: null, framesToHit: null };
          let frameCount = 0;
          const observer = new MutationObserver(() => {
            if (trigger.getAttribute("aria-expanded") === "true") sample.ariaMs ??= performance.now() - start;
            if (document.querySelector("#item-duplicate")) sample.nodeMs ??= performance.now() - start;
          });
          observer.observe(document.body, { childList: true, attributes: true, subtree: true, attributeFilter: ["aria-expanded"] });
          const finish = () => { observer.disconnect(); clearTimeout(timeout); window.__menuReadiness = sample; };
          const timeout = setTimeout(finish, 2000);
          function frame() {
            frameCount++;
            if (frameCount === 1) sample.firstFrameMs = performance.now() - start;
            if (frameCount === 2) sample.secondFrameMs = performance.now() - start;
            const item = document.querySelector("#item-duplicate");
            if (sample.hitMs === null && item && !item.closest('[inert],[hidden],[aria-disabled="true"]')) {
              const rect = item.getBoundingClientRect();
              const hit = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
              if (rect.width && rect.height && item.contains(hit)) {
                sample.hitMs = performance.now() - start;
                sample.framesToHit = frameCount;
              }
            }
            if (sample.hitMs !== null && frameCount >= 2) finish();
            else if (window.__menuReadiness === null) requestAnimationFrame(frame);
          }
          requestAnimationFrame(frame);
        }, { once: true, capture: true });
      });
      try {
        await trigger.click({ timeout: 3000 });
        await page.waitForFunction(() => window.__menuReadiness !== null, null, { timeout: 3500 });
        const sample = await page.evaluate(() => window.__menuReadiness);
        result.samples.push(sample);
        if (sample.hitMs === null) break;
        if (rep === opens - 1) {
          result.action = false;
          await page.locator("#item-duplicate").click({ timeout: 3000 });
          await page.waitForFunction(() => document.querySelector("#status")?.textContent.trim() === "Duplicated", null, { timeout: 3000 });
          result.action = true;
        } else {
          await page.keyboard.press("Escape");
        }
        await page.waitForFunction(() => document.querySelector("#open")?.getAttribute("aria-expanded") === "false", null, { timeout: 3000 });
        await page.waitForTimeout(motion ? 500 : 200);
      } catch (error) {
        if (result.samples.length === rep) result.samples.push({ hitMs: null });
        result.errors.push(error.message.split("\n")[0]);
        break;
      }
    }
    return result;
  } finally {
    await context.close();
  }
}

async function main() {
  const { values } = parseArgs({ options: {
    baseline: { type: "string" }, "baseline-root": { type: "string" }, "baseline-sha": { type: "string" },
    candidate: { type: "string" }, "candidate-root": { type: "string" }, "candidate-sha": { type: "string" },
    visits: { type: "string", default: "10" }, opens: { type: "string", default: "6" },
    reverse: { type: "boolean" }, motion: { type: "boolean" }, "fresh-browser": { type: "boolean", default: false },
  } });
  const visits = positiveInteger(values.visits, 1, "visits");
  const opens = positiveInteger(values.opens, 2, "opens");
  const sides = {};
  for (const side of ["baseline", "candidate"]) {
    if (!values[side] && !values[`${side}-root`] && !values[`${side}-sha`]) continue;
    const verified = bundle(values[side], values[`${side}-root`], values[`${side}-sha`]);
    sides[side] = { verified, repoRoot: path.resolve(values[`${side}-root`]), publicSha256: verified.manifest.publicSha256,
      manifestSha256: createHash("sha256").update(fs.readFileSync(verified.manifestPath)).digest("hex"), visits: [] };
  }
  const names = Object.keys(sides);
  if (!names.length) throw new Error(usage);
  if (names.length === 2) {
    const [a, b] = names.map((name) => sides[name].verified);
    assert.deepEqual(a.manifest.toolchain, b.manifest.toolchain, "Toolchain differs between bundles");
    assert.equal(a.wasmOptApplied, b.wasmOptApplied, "wasm-opt policy differs between bundles");
    assert.deepEqual(a.manifest.inputs.features, b.manifest.inputs.features, "Gallery features differ between bundles");
  }
  let browser;
  const servers = {};
  try {
    for (const name of names) servers[name] = await serveDir(sides[name].verified.dir);
    for (let index = 0; index < visits; index++) {
      const order = (Boolean(index % 2) !== Boolean(values.reverse)) ? [...names].reverse() : names;
      for (const name of order) {
        // Font fallback caches can survive a new browser context.
        if (!browser || values["fresh-browser"]) {
          await browser?.close();
          browser = await launchBrowser();
        }
        sides[name].visits.push(await visit(browser, servers[name].origin, opens, values.motion));
      }
    }
    for (const name of names) {
      const side = sides[name];
      const current = bundle(side.verified.dir, side.repoRoot, side.verified.wasmSha256);
      assert.equal(current.manifest.publicSha256, side.publicSha256, `${name} gallery changed during measurement`);
      assert.equal(createHash("sha256").update(fs.readFileSync(current.manifestPath)).digest("hex"), side.manifestSha256,
        `${name} provenance changed during measurement`);
    }
    const report = {
      metric: "pointerdown to successful center hit test; ARIA mutation and animation callbacks recorded separately, milliseconds",
      limits: "local release gallery; excludes input queue delay, first page load and presentation; hit testing can flush layout",
      configuration: { visits, opens, reverse: Boolean(values.reverse), freshBrowser: values["fresh-browser"],
        reducedMotion: !values.motion, viewport: "1280x900" },
      environment: { browser: browser.version(), node: process.version, platform: `${os.platform()} ${os.release()} ${os.arch()}`,
        cpu: os.cpus()[0]?.model, logicalCpus: os.availableParallelism(), loadAverage: os.loadavg(), timestamp: new Date().toISOString() },
      sides: Object.fromEntries(names.map((name) => {
        const side = sides[name], b = side.verified;
        return [name, { dir: b.dir, repoRoot: side.repoRoot, publicSha256: side.publicSha256, manifestSha256: side.manifestSha256, wasmSha256: b.wasmSha256,
          wasmOptApplied: b.wasmOptApplied, toolchain: b.manifest.toolchain, inputDigest: b.manifest.inputs.digest,
          visits: side.visits, summary: summarize(side.visits, opens) }];
      })),
    };
    console.log(JSON.stringify(report, null, 2));
    if (Object.values(report.sides).some(({ summary, visits: data }) => summary.missed || summary.ariaMissed || summary.notAttempted ||
      summary.actionsMissed || summary.actionsNotAttempted || data.some((v) => v.errors.length))) process.exitCode = 1;
  } finally {
    await browser?.close();
    for (const server of Object.values(servers)) await server.close();
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => { console.error(error); process.exitCode = 1; });
}
