// Wave 10B browser regressions. Set DOCS_PUBLIC_DIR to a built host + embed
// bundle and DOCS_REQUIRED=1 for release validation.
import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, captureIdleTrace, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

const DESKTOP = {
  viewport: { width: 1280, height: 900 },
  hasTouch: false,
  isMobile: false,
  reducedMotion: "no-preference",
};
const VIEWPORT = '[data-testid="watchlist-viewport"]';
const ROW = '[data-testid="watchlist-row-inst-04500"]';
const SYMBOL = '[data-testid="watchlist-selected-symbol"]';
const PRICE = '[data-testid="watchlist-order-price"]';
const TOGGLE = '[data-testid="watchlist-stream-toggle"]';
const SCOPE = '[data-testid="wf-theme-scope"]';

async function openWatchlist(context, origin, label, errors, touch = false) {
  const page = await context.newPage();
  attachErrorCollectors(page, label, errors);
  await page.goto(`${origin}/workflows`, { waitUntil: "domcontentloaded" });
  await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
  const tab = page.locator('[data-testid="wf-tab-watchlist"]');
  if (touch) await tab.tap();
  else await tab.click();
  await page.locator(VIEWPORT).waitFor({ state: "visible" });
  await page.locator(`${VIEWPORT} [data-slot="virtual-table-row"]`).first().waitFor({ state: "attached" });
  return page;
}

async function assertBoundedRows(page) {
  const count = await page.locator(`${VIEWPORT} [data-slot="virtual-table-row"]`).count();
  assert.ok(count > 0 && count <= 45, `Expected 1–45 materialized rows, got ${count}`);
}

async function twoFrames(page) {
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
}

async function scrollToRow(page, index) {
  await page.locator(VIEWPORT).evaluate((viewport, index) => {
    const height = parseFloat(getComputedStyle(viewport).getPropertyValue("--vtable-row-h")) || 44;
    viewport.scrollTop = index * height;
    viewport.dispatchEvent(new Event("scroll"));
  }, index);
  await twoFrames(page);
  const id = `inst-${String(index).padStart(5, "0")}`;
  await page.locator(`${VIEWPORT} [data-testid="watchlist-row-${id}"]`).waitFor({ state: "attached" });
}

async function selectDeepRow(page) {
  await scrollToRow(page, 4500);
  assert.equal(await page.locator(ROW).getAttribute("aria-rowindex"), "4501");
  await assertBoundedRows(page);
  await page.locator(ROW).click();
  await page.locator(`${ROW}[data-selected="true"]`).waitFor({ state: "visible" });
  await page.waitForFunction((selector) => !!document.querySelector(selector)?.textContent.trim(), SYMBOL);
  return (await page.locator(SYMBOL).textContent()).trim();
}

async function tickCount(page) {
  const text = await page.locator('[data-testid="watchlist-tick-count"]').textContent();
  const match = text.match(/Tick\s+(\d+)/);
  assert.ok(match, `Unexpected tick badge: ${text}`);
  return Number(match[1]);
}

async function waitForTick(page, target) {
  await page.waitForFunction((target) => {
    const badge = document.querySelector('[data-testid="watchlist-tick-count"]');
    return Number(badge?.textContent.match(/Tick\s+(\d+)/)?.[1]) >= target;
  }, target);
}

// Avoid outside pointerdown and focus changes while exercising live updates.
async function batchTicks(page, count) {
  const start = await tickCount(page);
  for (let i = 1; i <= count; i++) {
    await page.locator('[data-testid="watchlist-batch-tick"]').evaluate((button) => button.click());
    await waitForTick(page, start + i);
  }
}

async function toggleStream(page, pressed) {
  await page.locator(TOGGLE).evaluate((button) => button.click());
  await page.locator(`${TOGGLE}[aria-pressed="${pressed}"]`).waitFor({ state: "attached" });
}

describe("Wave 10B 10k-row streaming watchlist & scoped morph invalidation", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[trading_streaming] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("grid navigation preserves focus and nested menu keys", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const context = await browser.newContext({ ...DESKTOP, reducedMotion: "reduce" });
    try {
      const page = await openWatchlist(context, server.origin, "watchlist-keys", errors);
      const viewport = page.locator(VIEWPORT);
      const firstAction = page.locator('[data-testid="watchlist-row-menu-inst-00000"]');
      await viewport.focus();
      await page.keyboard.press("ArrowDown");
      await page.waitForFunction((selector) => {
        const grid = document.querySelector(selector);
        return grid?.getAttribute("aria-activedescendant") === "wf-watchlist-row-1"
          && document.getElementById("wf-watchlist-row-1")?.dataset.active === "true";
      }, VIEWPORT);
      assert.equal(await viewport.evaluate((el) => document.activeElement === el), true);

      await page.keyboard.press("End");
      await page.waitForFunction((selector) => {
        const grid = document.querySelector(selector);
        const row = document.getElementById("wf-watchlist-row-9999");
        return grid?.getAttribute("aria-activedescendant") === row?.id
          && row?.dataset.active === "true" && document.activeElement === grid;
      }, VIEWPORT);
      await assertBoundedRows(page);
      await page.keyboard.press("Home");
      await page.waitForFunction((selector) => {
        const grid = document.querySelector(selector);
        return grid?.getAttribute("aria-activedescendant") === "wf-watchlist-row-0"
          && document.getElementById("wf-watchlist-row-0")?.dataset.active === "true";
      }, VIEWPORT);

      await firstAction.focus();
      await page.keyboard.press("End");
      await twoFrames(page);
      assert.equal(await firstAction.evaluate((el) => document.activeElement === el), true);
      assert.equal(await viewport.getAttribute("aria-activedescendant"), "wf-watchlist-row-0");
      assert.equal(await viewport.evaluate((el) => el.scrollTop), 0);
      await page.keyboard.press("ArrowDown");
      const menu = page.locator('[data-testid="watchlist-row-menu-content-inst-00000"][data-state="open"]');
      await menu.waitFor({ state: "visible" });
      assert.equal(await viewport.getAttribute("aria-activedescendant"), "wf-watchlist-row-0");
      await page.keyboard.press("Escape");
      await menu.waitFor({ state: "hidden" });
      await page.waitForFunction(() => document.activeElement?.getAttribute("data-testid") === "watchlist-row-menu-inst-00000");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("bounded deep scroll and sustained ticks preserve selection, menu, draft and caret with zero idle rAF", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      const page = await openWatchlist(context, server.origin, "watchlist-stream", errors);
      const viewport = page.locator(VIEWPORT);
      assert.equal(await viewport.getAttribute("aria-rowcount"), "10000");
      assert.equal(await viewport.getAttribute("data-morph-isolate"), "");
      await assertBoundedRows(page);
      const symbol = await selectDeepRow(page);
      await page.evaluate(([row, price]) => {
        window.__selectedWatchRow = document.querySelector(row);
        window.__orderPriceInput = document.querySelector(price);
      }, [ROW, PRICE]);
      const price = page.locator(PRICE);
      await price.fill("123.");
      await page.locator('[data-testid="watchlist-row-menu-inst-04500"]').click();
      const menu = page.locator('[data-testid="watchlist-row-menu-content-inst-04500"]');
      const openMenu = page.locator('[data-testid="watchlist-row-menu-content-inst-04500"][data-state="open"]');
      await openMenu.waitFor({ state: "visible" });

      const beforeTick = await tickCount(page);
      const beforeScrollTop = await viewport.evaluate((el) => el.scrollTop);
      await batchTicks(page, 6);
      const manualTick = await tickCount(page);
      assert.equal(manualTick, beforeTick + 6);
      await toggleStream(page, true);
      await waitForTick(page, manualTick + 2);
      await toggleStream(page, false);
      assert.ok((await tickCount(page)) >= beforeTick + 8);
      await assertBoundedRows(page);
      const afterScrollTop = await viewport.evaluate((el) => el.scrollTop);
      assert.ok(Math.abs(afterScrollTop - beforeScrollTop) <= 2, "Viewport shifted during ticks");
      assert.equal(await page.locator(ROW).evaluate((row) => row === window.__selectedWatchRow), true);
      assert.equal(await page.locator(ROW).getAttribute("data-selected"), "true");
      assert.equal(await menu.getAttribute("data-state"), "open");
      assert.equal(await price.inputValue(), "123.");
      assert.equal((await page.locator(SYMBOL).textContent()).trim(), symbol);

      await page.keyboard.press("Escape");
      await openMenu.waitFor({ state: "hidden" });
      await price.evaluate((input) => {
        input.focus();
        input.setSelectionRange(2, 2);
      });
      await batchTicks(page, 5);
      const caret = await price.evaluate((input) => ({
        sameInput: input === window.__orderPriceInput,
        focused: document.activeElement === input,
        start: input.selectionStart,
        end: input.selectionEnd,
        value: input.value,
      }));
      assert.deepEqual(caret, { sameInput: true, focused: true, start: 2, end: 2, value: "123." });

      // Let menu exit and pointer-release springs settle before measuring idle.
      await page.mouse.move(1270, 890);
      await page.waitForTimeout(1400);
      const stoppedTick = await tickCount(page);
      const cdp = await context.newCDPSession(page);
      const { traceEvents } = await captureIdleTrace(cdp, 800);
      assert.ok(traceEvents.length > 0, "Expected a non-empty CDP trace");
      assert.equal(traceEvents.filter((event) => event.name === "FireAnimationFrame").length, 0);
      assert.equal(await tickCount(page), stoppedTick, "Stream kept ticking while stopped");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Rosé Pine Moon to Atelier, compact density and reduced motion mid-stream, plus 390px touch layout", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      const page = await openWatchlist(context, server.origin, "watchlist-presentation", errors);
      const symbol = await selectDeepRow(page);
      await page.locator(PRICE).fill("456.");
      const viewport = page.locator(VIEWPORT);
      const beforeScrollTop = await viewport.evaluate((el) => el.scrollTop);
      assert.ok(beforeScrollTop > 100000, `Expected deep scroll, got ${beforeScrollTop}`);
      const beforeTick = await tickCount(page);
      await toggleStream(page, true);
      await waitForTick(page, beforeTick + 1);

      await page.evaluate(() => {
        document.querySelector('[data-testid="wf-mode-dark"]').click();
        document.querySelector('[data-testid="wf-theme-rose-pine-moon"]').click();
      });
      await page.locator(`${SCOPE}[data-theme="rose-pine-moon"][data-mode="dark"]`)
        .waitFor({ state: "visible" });
      await page.evaluate(() => {
        document.querySelector('[data-testid="wf-theme-custom"]').click();
        document.querySelector('[data-testid="wf-density-compact"]').click();
        document.querySelector('[data-testid="wf-motion-reduced"]').click();
      });
      await page.locator(
        `${SCOPE}[data-theme="atelier-custom"][data-density="compact"][data-motion-policy="reduced"][data-motion="off"]`,
      ).waitFor({ state: "visible" });
      await page.waitForFunction(() =>
        /paused/i.test(document.querySelector('[data-testid="watchlist-stream-state"]')?.textContent),
      );
      await twoFrames(page);
      assert.equal((await page.locator(SYMBOL).textContent()).trim(), symbol);
      assert.equal(await page.locator(PRICE).inputValue(), "456.");
      assert.ok((await viewport.evaluate((el) => el.scrollTop)) > 100000, "Lost deep scroll");
      await assertBoundedRows(page);
      assert.match(await page.locator('[data-testid="watchlist-stream-state"]').textContent(), /paused/i);
      const height = await viewport.evaluate((el) => getComputedStyle(el).getPropertyValue("--vtable-row-h").trim());
      assert.equal(height, "36px");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);

    const mobile = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await openWatchlist(mobile, server.origin, "watchlist-mobile", errors, true);
      await twoFrames(page);
      const { scrollWidth, innerWidth } = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      }));
      assert.ok(scrollWidth <= innerWidth, `Watchlist overflow: ${scrollWidth} > ${innerWidth}`);
      await assertBoundedRows(page);
    } finally {
      await mobile.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("isolated row churn leaves resting Button geometry untouched while non-isolated churn advances layoutEpoch", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const context = await browser.newContext(DESKTOP);
    try {
      const page = await openWatchlist(context, server.origin, "watchlist-morph", errors);
      assert.equal(await page.locator(VIEWPORT).getAttribute("data-morph-isolate"), "");
      await page.mouse.move(1270, 890);
      // Synchronize the engine's last scroll height after switching tabs.
      await page.waitForTimeout(300);
      await twoFrames(page);

      let before;
      try {
        before = await page.evaluate(() => {
          const probes = (window.__watchlistProbes = []);
          for (const id of ["wf-scope-dialog-trigger", "watchlist-order-submit"]) {
            const button = document.querySelector(`[data-testid="${id}"]`);
            const svg = button?.querySelector("svg.v-morph");
            if (!svg && id === "watchlist-order-submit") continue;
            const pathD = svg?.querySelector("path[data-morph-body]")?.getAttribute("d");
            if (!pathD?.trim()) throw new Error(`${id} needs a painted morph body`);
            if (button.closest("[data-morph-isolate]")) throw new Error(`${id} must be outside isolation`);
            const original = button.getBoundingClientRect;
            const descriptor = Object.getOwnPropertyDescriptor(button, "getBoundingClientRect");
            const probe = { id, button, svg, pathD, descriptor, reads: 0 };
            probes.push(probe);
            button.getBoundingClientRect = function (...args) {
              probe.reads++;
              return original.apply(this, args);
            };
          }
          return { ...window.__ariadyneMorphDiag };
        });
        assert.ok(Number.isFinite(before.layoutEpoch), "Missing numeric morph layoutEpoch");
        assert.ok(Number.isFinite(before.scopedInvalidations), "Missing numeric scopedInvalidations");

        for (const index of [0, 2000, 4500, 7000, 4500]) {
          await scrollToRow(page, index);
        }
        await batchTicks(page, 4);
        await page.mouse.move(1265, 885);
        await twoFrames(page);
        const after = await page.evaluate(() => ({
          ...window.__ariadyneMorphDiag,
          hosts: window.__watchlistProbes.map(({ id, button, svg, pathD, reads }) => {
            const current = document.querySelector(`[data-testid="${id}"]`);
            const currentSvg = current?.querySelector("svg.v-morph");
            return {
              id,
              reads,
              sameButton: current === button,
              sameSvg: currentSvg === svg,
              samePath: currentSvg?.querySelector("path[data-morph-body]")?.getAttribute("d") === pathD,
            };
          }),
        }));
        assert.equal(after.layoutEpoch, before.layoutEpoch, "Isolated churn invalidated global layout");
        assert.ok(after.scopedInvalidations > before.scopedInvalidations, "No scoped invalidation observed");
        for (const host of after.hosts) {
          assert.equal(host.reads, 0, `${host.id} was remeasured`);
          assert.equal(host.sameButton, true, `${host.id} was replaced`);
          assert.equal(host.sameSvg, true, `${host.id} morph SVG was replaced`);
          assert.equal(host.samePath, true, `${host.id} morph body changed`);
        }
      } finally {
        await page.evaluate(() => {
          for (const { button, descriptor } of window.__watchlistProbes ?? []) {
            if (descriptor) Object.defineProperty(button, "getBoundingClientRect", descriptor);
            else delete button.getBoundingClientRect;
          }
          delete window.__watchlistProbes;
        });
      }

      // A disabled observer would also leave the epoch unchanged. Exercise its global path.
      try {
        await page.evaluate(() => {
          const control = document.createElement("div");
          control.dataset.testid = "morph-positive-control";
          control.style.cssText = "position:fixed;top:0;left:0;width:0;height:0;pointer-events:none";
          const first = document.createElement("span");
          const second = document.createElement("span");
          control.append(first, second);
          document.body.append(control);
          if (control.closest("[data-morph-isolate]")) throw new Error("Positive control is isolated");
          first.remove();
          control.append(first);
        });
        await twoFrames(page);
        const epoch = await page.evaluate(() => window.__ariadyneMorphDiag.layoutEpoch);
        assert.ok(epoch > before.layoutEpoch, "Non-isolated child swap did not advance layoutEpoch");
      } finally {
        await page.evaluate(() => document.querySelector('[data-testid="morph-positive-control"]')?.remove());
      }
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
