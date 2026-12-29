// Slice 2C browser regressions. Set DOCS_PUBLIC_DIR to a built host + embed
// bundle and DOCS_REQUIRED=1 for release validation.
import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { isReleaseValidationRequired, resolveDocsBundle } from "../bundle_provenance.mjs";
import {
  attachErrorCollectors,
  captureIdleTrace,
  getMainEmbedFrame,
  startCdpTrace,
  stopCdpTrace,
  waitForDocsReady,
} from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

function requireOrSkipBundle(t, bundle) {
  if (bundle) return false;
  if (isReleaseValidationRequired()) {
    assert.fail("DOCS_REQUIRED is set, so missing docs bundle cannot be skipped");
  }
  t.skip("No checkout docs bundle found; set DOCS_PUBLIC_DIR");
  return true;
}

const DESKTOP = {
  viewport: { width: 1280, height: 900 },
  hasTouch: false,
  isMobile: false,
  reducedMotion: "no-preference",
};
const EMBED = "/embed/?name=organism-assembly&variant=profile";
const ASSEMBLY = '[data-slot="organism-assembly"]';
const STAGE = '[data-slot="organism-composition"]';
const TRANSPORT = ".v-organism-assembly__transport button";
const CANVAS = 'canvas[data-slot="assembly-particles"]';

async function waitForSettled(scope, kind) {
  await scope.locator(
    `${ASSEMBLY}[data-phase="usable"] ${STAGE}[data-kind="${kind}"][data-settled="true"]`,
  ).waitFor({ state: "attached", timeout: 10000 });
}

async function assertReleased(scope, checkBounds = false) {
  const parts = await scope.locator(STAGE).evaluate((stage) => {
    const box = stage.getBoundingClientRect();
    return [...stage.querySelectorAll("[data-assembly-part]")].map((part) => {
      const rect = part.getBoundingClientRect();
      return {
        name: part.dataset.assemblyPart,
        released: part.dataset.assemblyReleased,
        transform: getComputedStyle(part).transform,
        inside: [rect.x, rect.y, rect.width, rect.height].every(Number.isFinite) &&
          rect.width > 0 && rect.height > 0 &&
          rect.left >= box.left - 2 && rect.top >= box.top - 2 &&
          rect.right <= box.right + 2 && rect.bottom <= box.bottom + 2,
      };
    });
  });
  assert.ok(parts.length > 0, "Expected assembly parts");
  for (const part of parts) {
    assert.equal(part.released, "true", `${part.name} must be released`);
    assert.equal(part.transform, "none", `${part.name} must clear its transform`);
    if (checkBounds) assert.ok(part.inside, `${part.name} must fit inside the composition`);
  }
}

async function focusControl(control) {
  assert.ok(await control.isEnabled(), `${control} must be enabled`);
  await control.focus();
  assert.ok(await control.evaluate((el) => el === document.activeElement), `${control} must focus`);
}

async function pressPrimary(scope, label) {
  const primary = scope.locator('[data-assembly-part="primary"]');
  assert.ok((await primary.innerText()).includes(label), `Expected ${label} button`);
  await focusControl(primary);
  assert.equal(await primary.getAttribute("aria-pressed"), "false");
  await primary.click();
  await scope.locator('[data-assembly-part="primary"][aria-pressed="true"]').waitFor({
    state: "attached", timeout: 3000,
  });
}

function traceMetrics({ traceEvents }) {
  assert.ok(traceEvents.length > 0, "Expected a non-empty CDP trace");
  let layoutCount = 0;
  let layoutUs = 0;
  let svgLayoutCount = 0;
  let svgLayoutUs = 0;
  let rafCount = 0;
  let maxRafUs = 0;
  let longRafCount = 0;
  let updateLayoutTreeCount = 0;
  let updateLayoutTreeUs = 0;
  // End events can omit the name. Preserve all nested synchronous spans per thread.
  const stacks = new Map();
  const isIsolatedSvgLayout = (ev) => {
    const total = ev?.args?.beginData?.totalObjects;
    return typeof total === "number" && total <= 10;
  };
  const recordSpan = (begin, durUs) => {
    if (begin.name === "Layout") {
      if (isIsolatedSvgLayout(begin)) svgLayoutUs += durUs;
      else layoutUs += durUs;
    } else if (begin.name === "UpdateLayoutTree") {
      updateLayoutTreeUs += durUs;
    } else if (begin.name === "FireAnimationFrame") {
      if (durUs > maxRafUs) maxRafUs = durUs;
      if (durUs >= 16_000) longRafCount++;
    }
  };
  for (const ev of traceEvents) {
    if (ev.ph === "B" || ev.ph === "E") {
      const key = `${ev.pid}:${ev.tid}`;
      if (ev.ph === "E") {
        const begin = stacks.get(key)?.pop();
        if (begin) recordSpan(begin, ev.ts - begin.ts);
        continue;
      }
      if (!stacks.has(key)) stacks.set(key, []);
      stacks.get(key).push(ev);
    } else if (ev.ph !== "X") {
      continue;
    }
    if (ev.name === "FireAnimationFrame") {
      rafCount++;
      if (ev.ph === "X") recordSpan(ev, ev.dur ?? 0);
    } else if (ev.name === "Layout") {
      if (isIsolatedSvgLayout(ev)) svgLayoutCount++;
      else layoutCount++;
      if (ev.ph === "X") recordSpan(ev, ev.dur ?? 0);
    } else if (ev.name === "UpdateLayoutTree") {
      updateLayoutTreeCount++;
      if (ev.ph === "X") recordSpan(ev, ev.dur ?? 0);
    }
  }
  return {
    layoutCount,
    layoutTotalMs: layoutUs / 1000,
    svgLayoutCount,
    svgLayoutTotalMs: svgLayoutUs / 1000,
    updateLayoutTreeCount,
    updateLayoutTreeMs: updateLayoutTreeUs / 1000,
    rafCount,
    maxRafMs: maxRafUs / 1000,
    longRafCount,
  };
}

async function assertIdle(cdp, state) {
  const { rafCount } = traceMetrics(await captureIdleTrace(cdp, 1000));
  assert.equal(rafCount, 0, `Unexpected FireAnimationFrame callbacks while ${state}`);
}

async function measureGather(frame, cdp, kind) {
  await startCdpTrace(cdp);
  let trace;
  const samples = [];
  try {
    for (let i = 0; i < 5; i++) {
      // Allow the first render to anchor every part before comparing inline boxes.
      await frame.waitForTimeout(i === 0 ? 40 : 120);
      const sample = await frame.evaluate((selector) => {
        const root = document.querySelector(selector);
        if (root.dataset.phase !== "assembling") return null;
        return [...root.querySelectorAll("[data-assembly-part]")].map((part) => {
          const { left, top, width, height, transform } = part.style;
          return {
            name: part.dataset.assemblyPart,
            box: [left, top, width, height],
            transformed: transform.includes("translate3d(") || getComputedStyle(part).transform !== "none",
          };
        });
      }, ASSEMBLY);
      if (!sample) break;
      samples.push(sample);
    }
    // Keep tracing all the way through the settle tail (+250 ms post-settle) so any
    // tail-end Dioxus re-render cascade, native_paint probe, or style flush is captured.
    await waitForSettled(frame, kind);
    await frame.waitForTimeout(250);
  } finally {
    trace = await stopCdpTrace(cdp);
  }

  const midGatherTransformedSamples = samples.filter((parts) => parts.some((p) => p.transformed)).length;
  let maxLayoutBoxChanges = 0;
  for (let i = 1; i < samples.length; i++) {
    const previous = new Map(samples[i - 1].map((p) => [p.name, p.box]));
    assert.equal(samples[i].length, previous.size, "Gather must retain all parts");
    const changes = samples[i].filter(({ name, box }) =>
      box.some((value, j) => value !== previous.get(name)?.[j]),
    );
    maxLayoutBoxChanges = Math.max(maxLayoutBoxChanges, changes.length);
  }
  const metrics = { ...traceMetrics(trace), midGatherTransformedSamples, maxLayoutBoxChanges };
  console.log(`[composition_smoothness] gather+settle ${JSON.stringify(metrics)}`);
  assert.ok(metrics.layoutCount <= 15, `Gather+settle exceeded 15 Layout events (${metrics.layoutCount})`);
  assert.ok(metrics.layoutTotalMs < 50, `Gather+settle spent at least 50ms in Layout (${metrics.layoutTotalMs}ms)`);
  assert.ok(
    metrics.maxRafMs < 35,
    `Gather+settle had a tail rAF spike >= 35ms (${metrics.maxRafMs.toFixed(2)}ms)`,
  );
  assert.ok(midGatherTransformedSamples >= 1, "Expected active transform travel");
  assert.ok(samples.length >= 2, "Need consecutive gather samples to compare layout boxes");
  assert.equal(maxLayoutBoxChanges, 0, "Gather must keep destination layout boxes fixed");
}

function installCanvasStats() {
  if (window.__particleCanvasStats) return;
  const proto = CanvasRenderingContext2D.prototype;
  const tracked = (ctx) => ctx.canvas?.matches?.('canvas[data-slot="assembly-particles"]');
  let current = null;
  const frames = [];
  window.__particleCanvasStats = {
    frames,
    reset() {
      frames.length = 0;
      current = null;
    },
    snapshot() {
      // Include the latest completed draw without counting it again at the next clear.
      return current?.fills ? [...frames, { ...current }] : [...frames];
    },
  };
  const clearRect = proto.clearRect;
  proto.clearRect = function (...args) {
    if (tracked(this)) {
      if (current?.fills) frames.push(current);
      current = { fills: 0, beginPaths: 0, alphaSets: 0, fillStyleSets: 0 };
    }
    return clearRect.apply(this, args);
  };
  for (const [method, counter] of [["beginPath", "beginPaths"], ["fill", "fills"]]) {
    const original = proto[method];
    proto[method] = function (...args) {
      if (current && tracked(this)) current[counter]++;
      return original.apply(this, args);
    };
  }
  for (const [prop, counter] of [["fillStyle", "fillStyleSets"], ["globalAlpha", "alphaSets"]]) {
    const descriptor = Object.getOwnPropertyDescriptor(proto, prop);
    Object.defineProperty(proto, prop, {
      ...descriptor,
      set(value) {
        if (current && tracked(this)) current[counter]++;
        descriptor.set.call(this, value);
      },
    });
  }
}

async function particlePixels(page) {
  return page.locator(CANVAS).evaluate((canvas) => {
    const { width, height } = canvas;
    if (!width || !height) return { count: 0, overlaps: false };
    const { data } = canvas.getContext("2d").getImageData(0, 0, width, height);
    let count = 0;
    let minX = width, minY = height, maxX = -1, maxY = -1;
    for (let i = 0; i < width * height; i++) {
      if (!data[i * 4 + 3]) continue;
      count++;
      const x = i % width;
      const y = Math.floor(i / width);
      minX = Math.min(minX, x);
      maxX = Math.max(maxX, x);
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
    }
    const rect = canvas.getBoundingClientRect();
    const parts = [...document.querySelectorAll("[data-assembly-part]")].map((el) =>
      el.getBoundingClientRect(),
    );
    const overlaps = rect.left + minX * rect.width / width < Math.max(...parts.map((r) => r.right)) &&
      rect.left + (maxX + 1) * rect.width / width > Math.min(...parts.map((r) => r.left)) &&
      rect.top + minY * rect.height / height < Math.max(...parts.map((r) => r.bottom)) &&
      rect.top + (maxY + 1) * rect.height / height > Math.min(...parts.map((r) => r.top));
    return { count, overlaps };
  });
}

async function assertParticles(page, phase) {
  assert.equal(await page.locator(ASSEMBLY).getAttribute("data-phase"), phase);
  const pixels = await particlePixels(page);
  assert.ok(pixels.count > 0, `Expected visible particles while ${phase}`);
  assert.ok(pixels.overlaps, `Particle bounds must overlap parts while ${phase}`);
}

function assertBatched(frames) {
  const nonEmptyFrames = frames.length;
  assert.ok(nonEmptyFrames > 0, "Expected non-empty particle draws");
  const average = (field) => frames.reduce((sum, frame) => sum + frame[field], 0) / nonEmptyFrames;
  const stats = {
    nonEmptyFrames,
    avgFillsPerFrame: average("fills"),
    maxFillsPerFrame: Math.max(...frames.map((frame) => frame.fills)),
    avgBeginPathsPerFrame: average("beginPaths"),
    avgAlphaSetsPerFrame: average("alphaSets"),
    avgFillStyleSetsPerFrame: average("fillStyleSets"),
  };
  console.log(`[composition_smoothness] canvas ${JSON.stringify(stats)}`);
  assert.ok(stats.maxFillsPerFrame <= 16, "Particle batching exceeded 16 fills per frame");
}

describe("Slice 2C composition & assembly smoothness", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[composition_smoothness] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("OrganismAssembly replay gathers with stable layout and releases interactive controls", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "assembly-replay", errors);
      const cdp = await context.newCDPSession(page);
      await page.goto(`${server.origin}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
      const frame = await getMainEmbedFrame(page);
      assert.ok(frame, "Expected main assembly embed");
      const transport = frame.locator(TRANSPORT);
      const replay = frame.locator('[aria-label="Replay assembly"]');
      assert.equal(await frame.locator(ASSEMBLY).getAttribute("data-phase"), "scattered");
      assert.equal((await transport.innerText()).trim(), "Assemble");
      await transport.click();
      await waitForSettled(frame, "profile");

      await replay.click();
      await page.mouse.move(0, 0);
      await frame.locator(`${ASSEMBLY}[data-phase="scattered"] ${STAGE}[data-assembled="false"]`)
        .waitFor({ state: "attached", timeout: 1200 });
      await frame.locator(`${ASSEMBLY}[data-phase="assembling"] ${STAGE}[data-assembled="true"]`)
        .waitFor({ state: "attached", timeout: 5000 });
      await measureGather(frame, cdp, "profile");
      await assertReleased(frame, true);

      const variant = page.locator("#studio-variant").first();
      await focusControl(variant);
      await variant.click();
      const menu = page.locator('[data-slot="select-content"][data-state="open"]').first();
      await menu.waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await menu.waitFor({ state: "hidden", timeout: 4000 });

      await pressPrimary(frame, "Follow");
      assert.equal((await transport.innerText()).trim(), "Scatter");
      await focusControl(transport);
      await focusControl(replay);
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Canvas particles batch and overlap parts, with zero idle callbacks settled, offscreen or reduced", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      await context.addInitScript(installCanvasStats);
      const page = await context.newPage();
      attachErrorCollectors(page, "assembly-particles", errors);
      const cdp = await context.newCDPSession(page);
      await page.goto(`${server.origin}${EMBED}`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page);
      await page.waitForTimeout(350);
      await assertParticles(page, "scattered");
      const scatter = await page.evaluate(() => {
        const stats = window.__particleCanvasStats;
        const frames = stats.snapshot();
        stats.reset();
        return frames;
      });

      const transport = page.locator(TRANSPORT);
      await transport.click();
      await page.waitForTimeout(150);
      await assertParticles(page, "assembling");
      await waitForSettled(page, "profile");
      await page.mouse.move(0, 0);
      // Alpha keeps decaying after the last part settles.
      await page.waitForTimeout(1200);
      const gather = await page.evaluate(() => window.__particleCanvasStats.snapshot());
      assertBatched([...scatter, ...gather]);
      assert.equal((await particlePixels(page)).count, 0, "Settled particles must fade out");
      await assertIdle(cdp, "settled");

      await transport.click();
      await page.locator(`${ASSEMBLY}[data-phase="scattered"]`).waitFor({ state: "attached" });
      await page.mouse.move(0, 0);
      await page.evaluate(() => {
        if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
        const spacer = document.createElement("div");
        spacer.style.cssText = "height: 3000px; min-height: 3000px; flex: none";
        document.body.prepend(spacer);
        window.scrollTo(0, 0);
      });
      await page.waitForFunction(
        (selector) => document.querySelector(selector).getBoundingClientRect().top > window.innerHeight,
        STAGE,
        { timeout: 3000 },
      );
      // Let the clicked Scatter button's press-release morph spring finish before
      // verifying that continuously-looping scatter drift and particles are 0 rAF offscreen.
      await page.waitForTimeout(1400);
      await assertIdle(cdp, "scattered offscreen");
    } finally {
      await context.close();
    }

    const reducedCtx = await browser.newContext({ ...DESKTOP, reducedMotion: "reduce" });
    try {
      const page = await reducedCtx.newPage();
      attachErrorCollectors(page, "assembly-reduced", errors);
      const cdp = await reducedCtx.newCDPSession(page);
      await page.goto(`${server.origin}${EMBED}`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page);
      assert.equal(await page.locator(ASSEMBLY).getAttribute("data-phase"), "usable");
      assert.equal((await particlePixels(page)).count, 0, "Reduced motion must leave the canvas blank");
      await assertIdle(cdp, "reduced motion");
    } finally {
      await reducedCtx.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Rapid switching across all six choices settles on an interactive, idle Invite", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "assembly-switching", errors);
      const cdp = await context.newCDPSession(page);
      await page.goto(`${server.origin}${EMBED}`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page);
      for (const kind of ["side-panel", "dock", "chat", "focus", "invite", "profile", "invite"]) {
        await page.locator(`[data-assembly-choice="${kind}"]`).click();
        await page.waitForTimeout(80);
      }
      await waitForSettled(page, "invite");
      await assertReleased(page);
      await pressPrimary(page, "I'll be there");
      await page.mouse.move(0, 0);
      // Wait for both the clicked RSVP button's morph press spring and particle fade tail.
      await page.waitForTimeout(1600);
      await assertIdle(cdp, "settled after rapid switching and RSVP");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
