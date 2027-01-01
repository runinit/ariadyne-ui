// Live Chromium regression suite for Phase 9.2B-1 overlay bugs:
//   1. host-background-picker scrollY shift (desktop 1280x900 & mobile 390x844 touch)
//   2. host-variant-select mouse pointerdown (swallowed click) -> Escape -> first touch tap
//   3. sort-notes dropdown menu touch tap at collision height (390x340)
//   4. Idle stillness after pointerleave on /docs/organism-assembly and /embed/?name=dropdown-menu
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html
// and embed/index.html). When DOCS_PUBLIC_DIR is unset and DOCS_REQUIRED is not set,
// the suite probes ONLY this checkout's mirror from tools/mirror.sh (no cross-checkout
// cache scan) and skips cleanly so unit-only `just perf-test` does not fail.
// Set DOCS_REQUIRED=1 for explicit release validation (requires DOCS_PUBLIC_DIR,
// rejects skips and missing/wrong bundles, and enforces optional
// DOCS_EXPECTED_HOST_SHA256 / DOCS_EXPECTED_EMBED_SHA256).

import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { analyzeIdleTrace, parseTrace } from "../analyze.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import {
  captureIdleTrace,
  findNeutralPointerPoint,
  getMainEmbedFrame,
  waitForDocsReady,
} from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

// Selectors verified against:
// - apps/docs/src/preview.rs (Picker #studio-*, Stage background popover)
// - apps/docs-embed/src/examples/phase3_overlays.rs (DropdownMenuDemo)
// - crates/ariadyne-ui/src/ui/{popover,dropdown_menu,select}.rs
// - tools/perf/workloads/{p1_assembly,p2_composition,p3_dropdowns}.mjs
const SELECTORS = {
  bgTrigger: 'button[aria-label^="Stage background:"]',
  bgPopover: '.docs-bg-popover[data-slot="popover-content"][data-state="open"]',
  bgPopoverAny: ".docs-bg-popover",
  variantTrigger: "#studio-variant",
  selectContentOpen: '[data-slot="select-content"][data-state="open"]',
  dropdownTrigger: '[data-slot="dropdown-menu-trigger"]',
  dropdownContentOpen: '[data-slot="dropdown-menu-content"][data-state="open"]',
};

describe("Phase 9.2B-1 overlay regressions", () => {
  let docsBundle = null;
  let docsPublicDir = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    docsPublicDir = docsBundle.dir;
    console.log(
      `[overlay_regressions] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsPublicDir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  for (const [width, height, touch] of [[1280, 578, false], [390, 620, true]]) {
    test(`Composition Variant: End stays above the scroll arrow at ${width}x${height}`, async (t) => {
      if (requireOrSkipBundle(t, docsBundle)) return;
      const context = await browser.newContext({
        viewport: { width, height },
        hasTouch: touch,
        isMobile: touch,
      });
      try {
        const page = await context.newPage();
        await page.goto(`${server.origin}/docs/organism-composition`);
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
        const trigger = page.locator(SELECTORS.variantTrigger);
        const content = page.locator('[data-slot="select-content"]');
        await trigger.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
        const before = await page.evaluate(() => scrollY);
        for (const reducedMotion of ["no-preference", "reduce"]) {
          await page.emulateMedia({ reducedMotion });
          if (touch) await trigger.tap();
          else await trigger.press("Enter");
          await content.locator("[data-highlighted]").first().waitFor({ state: "visible" });
          await page.keyboard.press("End");
          const last = content.locator('[data-slot="select-item"]').last();
          await last.and(page.locator(":focus")).waitFor({ state: "visible", timeout: 2000 });
          // Check the actual clip and hit after opening motion. Comparing the item
          // only with the inner scroll viewport misses clipping by its shorter parent.
          await page.waitForFunction(async () => {
            const content = document.querySelector('[data-slot="select-content"]');
            const viewport = content?.querySelector("[data-radix-select-viewport]");
            if (!viewport) return false;
            const settled = () => ["none", "1"].includes(getComputedStyle(content).scale);
            if (!settled()) return false;
            const bounds = viewport.getBoundingClientRect();
            const top = viewport.scrollTop;
            await new Promise(requestAnimationFrame);
            const next = viewport.getBoundingClientRect();
            return viewport.isConnected && settled() && top === viewport.scrollTop &&
              bounds.top === next.top && bounds.bottom === next.bottom;
          }, undefined, { timeout: 3000 });
          const state = await last.evaluate((el) => {
            const viewport = el.closest("[data-radix-select-viewport]");
            const content = el.closest('[data-slot="select-content"]');
            const clip = viewport.parentElement.getBoundingClientRect();
            const rect = el.getBoundingClientRect();
            const hit = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2);
            return {
              focused: el === document.activeElement,
              hit: el.contains(hit),
              withinClip: rect.top >= clip.top - 1 && rect.bottom <= clip.bottom + 1,
              rect: { top: rect.top, bottom: rect.bottom, height: rect.height },
              clip: { top: clip.top, bottom: clip.bottom, height: clip.height },
              vpHeight: viewport.clientHeight,
              vpOffsetHeight: viewport.offsetHeight,
              scale: getComputedStyle(content).scale,
              scrollHeight: viewport.scrollHeight,
              scrollTop: viewport.scrollTop,
              scrollbar: getComputedStyle(viewport).scrollbarWidth,
              scrollY,
            };
          });
          assert.ok(state.focused && state.hit && state.withinClip, JSON.stringify(state));
          assert.ok(state.scrollTop > 0, JSON.stringify(state));
          assert.equal(state.scrollbar, "none", JSON.stringify(state));
          assert.equal(state.scrollY, before, JSON.stringify(state));
          await page.keyboard.press("Escape");
          await content.waitFor({ state: "detached", timeout: 2000 });
          assert.ok(await trigger.evaluate((el) => el === document.activeElement));
        }
      } finally {
        await context.close();
      }
    });
  }

  test("Bug #1: host-background-picker does not shift scrollY and restores focus on Escape", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const viewports = [
      {
        name: "desktop-1280",
        contextOptions: { viewport: { width: 1280, height: 900 }, hasTouch: false, isMobile: false },
      },
      {
        name: "mobile-390-touch",
        contextOptions: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
      },
    ];

    for (const vp of viewports) {
      const context = await browser.newContext(vp.contextOptions);
      try {
        const page = await context.newPage();
        await page.goto(`${server.origin}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const trigger = page.locator(SELECTORS.bgTrigger).first();
        await trigger.waitFor({ state: "visible", timeout: 10000 });

        const initialScrollY = await page.evaluate(() => window.scrollY);
        assert.equal(initialScrollY, 0, `${vp.name}: expected initial window.scrollY === 0, got ${initialScrollY}`);

        if (vp.contextOptions.hasTouch) {
          await trigger.tap();
        } else {
          await trigger.click();
        }

        const popover = page.locator(SELECTORS.bgPopover).first();
        await popover.waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(250);

        const openScrollY = await page.evaluate(() => window.scrollY);
        assert.equal(openScrollY, 0, `${vp.name}: scrollY shifted while background popover open (${openScrollY})`);

        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.bgPopoverAny).first().waitFor({ state: "hidden", timeout: 4000 });
        await page.waitForTimeout(250);

        const closeState = await page.evaluate((triggerSel) => {
          const trig = document.querySelector(triggerSel);
          const active = document.activeElement;
          return {
            scrollY: window.scrollY,
            focusReturned: Boolean(trig && active === trig),
            activeDesc: active
              ? `${active.tagName.toLowerCase()}#${active.id || ""}[aria-label=${JSON.stringify(active.getAttribute("aria-label"))}]`
              : "null",
          };
        }, SELECTORS.bgTrigger);

        assert.equal(closeState.scrollY, 0, `${vp.name}: scrollY shifted after closing popover (${closeState.scrollY})`);
        assert.equal(
          closeState.focusReturned,
          true,
          `${vp.name}: expected focus to return to ${SELECTORS.bgTrigger}, got ${closeState.activeDesc}`,
        );
      } finally {
        await context.close();
      }
    }
  });

  test("Bug #2: host-variant-select opens on first touch tap after mouse open + Escape", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const context = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/docs/organism-composition`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const trigger = page.locator(SELECTORS.variantTrigger).first();
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await trigger.scrollIntoViewIfNeeded();

      const content = page.locator(SELECTORS.selectContentOpen).first();
      const box = await trigger.boundingBox();
      assert.ok(box && box.width > 0 && box.height > 0, "Expected #studio-variant to have a non-empty bounding box");

      // Open via real mouse pointerdown and release off-target so click is swallowed,
      // leaving handled_pointer_down = true if not cleared on Escape/close.
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down({ button: "left" });
      await content.waitFor({ state: "visible", timeout: 4000 });
      await page.mouse.move(1, 1);
      await page.mouse.up({ button: "left" });
      await page.waitForTimeout(50);
      assert.equal(await content.isVisible(), true, "Expected select content to remain open before Escape");

      await page.keyboard.press("Escape");
      await content.waitFor({ state: "hidden", timeout: 4000 });

      // First touch tap must immediately reopen the select (no swallowed tap).
      await trigger.tap();
      await content.waitFor({ state: "visible", timeout: 4000 });
      assert.equal(await content.isVisible(), true, "Expected #studio-variant to open on the first touch tap");

      await page.keyboard.press("Escape");
      await content.waitFor({ state: "hidden", timeout: 4000 });
    } finally {
      await context.close();
    }
  });

  test("Bug #3: sort-notes dropdown stays open without ghost-click selection on touch tap at collision height", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const context = await browser.newContext({
      viewport: { width: 390, height: 340 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/docs/dropdown-menu`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on /docs/dropdown-menu");

      const trigger = scope.getByRole("button", { name: "Sort notes", exact: true });
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await trigger.scrollIntoViewIfNeeded();

      const status = scope.getByRole("status").filter({ hasText: /^Sorted by / });
      assert.equal((await status.innerText({ timeout: 4000 })).trim(), "Sorted by Title");

      await trigger.tap();

      const content = scope.getByRole("menu", { name: "Sort notes" });
      await content.waitFor({ state: "visible", timeout: 4000 });
      // Leave the menu untouched through the delayed click window after touchend.
      await page.waitForTimeout(150);
      assert.ok(await content.isVisible(), "Sort notes must stay open after the opening tap");
      await content.getByRole("menuitemradio", { name: "Title", checked: true }).waitFor({ state: "visible", timeout: 4000 });
      assert.equal(
        (await status.innerText({ timeout: 4000 })).trim(),
        "Sorted by Title",
        "Opening Sort notes by touch must preserve the original selection",
      );

      await content.getByRole("menuitemradio", { name: "Last edited", checked: false }).tap({ timeout: 4000 });
      await content.waitFor({ state: "hidden", timeout: 4000 });
      await status.filter({ hasText: /^Sorted by Last edited$/ }).waitFor({ state: "visible", timeout: 4000 });

      await trigger.tap();
      await content.getByRole("menuitemradio", { name: "Last edited", checked: true }).waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("Escape");
      await content.waitFor({ state: "hidden", timeout: 4000 });
    } finally {
      await context.close();
    }
  });

  test("Idle stillness (pointer-neutral): zero FireAnimationFrame callbacks without synthetic pointerleave", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const targets = [
      { route: "/docs/dropdown-menu", expectMainEmbed: true, neutralWaitMs: 1500 },
      { route: "/embed/?name=dropdown-menu", expectMainEmbed: false, neutralWaitMs: 1500 },
      { route: "/embed/?name=organism-assembly", expectMainEmbed: false, neutralWaitMs: 1500, assemble: true },
    ];

    for (const target of targets) {
      const context = await browser.newContext({
        viewport: { width: 1280, height: 900 },
        hasTouch: false,
        isMobile: false,
      });
      try {
        const page = await context.newPage();
        await page.goto(`${server.origin}${target.route}`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, {
          expectMainEmbed: target.expectMainEmbed,
          expectedReadyEmbeds: target.expectMainEmbed ? 1 : 0,
        });

        if (target.assemble) {
          const initialPhase = await page
            .evaluate(
              () =>
                document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ??
                null,
            )
            .catch(() => null);
          if (initialPhase === "scattered") {
            const transport = page.locator(".v-organism-assembly__transport button").first();
            await transport.click();
          }
          await page.waitForFunction(
            () => {
              const el = document.querySelector('[data-slot="organism-assembly"]');
              return el?.getAttribute("data-phase") === "usable";
            },
            undefined,
            { timeout: 10000 },
          );
        }

        const neutralLocation = await findNeutralPointerPoint(page);
        assert.equal(
          neutralLocation.neutralVerified,
          true,
          `${target.route}: expected verified neutral pointer point, got ${JSON.stringify(neutralLocation)}`,
        );
        await page.waitForTimeout(target.neutralWaitMs);

        const cdp = await context.newCDPSession(page);
        const rawTrace = await captureIdleTrace(cdp, 1000);
        const verdict = analyzeIdleTrace(parseTrace(rawTrace));

        assert.equal(
          verdict.fireAnimationFrameCount,
          0,
          `${target.route} [pointer-neutral @${neutralLocation.x},${neutralLocation.y}]: expected idle FireAnimationFrame count === 0, got fireAnimationFrameCount=${verdict.fireAnimationFrameCount}, updateLayoutTreeCount=${verdict.updateLayoutTreeCount}, perSecondRafRate=${verdict.perSecondRafRate.toFixed(2)}`,
        );
      } finally {
        await context.close();
      }
    }
  });

  test("Idle stillness (pointer-outside-synthetic): zero FireAnimationFrame callbacks after pointerleave", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const targets = [
      { route: "/docs/dropdown-menu", expectMainEmbed: true, waitMs: 700 },
      { route: "/embed/?name=dropdown-menu", expectMainEmbed: false, waitMs: 700 },
      { route: "/embed/?name=organism-assembly", expectMainEmbed: false, waitMs: 900, assemble: true },
    ];

    for (const target of targets) {
      const context = await browser.newContext({
        viewport: { width: 1280, height: 900 },
        hasTouch: false,
        isMobile: false,
      });
      try {
        const page = await context.newPage();
        await page.goto(`${server.origin}${target.route}`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, {
          expectMainEmbed: target.expectMainEmbed,
          expectedReadyEmbeds: target.expectMainEmbed ? 1 : 0,
        });

        // OrganismAssembly starts scattered (intentional ambient float/orbit); assemble
        // to the settled `usable` state before checking post-settle idle stillness.
        if (target.assemble) {
          const initialPhase = await page
            .evaluate(
              () =>
                document.querySelector('[data-slot="organism-assembly"]')?.getAttribute("data-phase") ??
                null,
            )
            .catch(() => null);
          if (initialPhase === "scattered") {
            const transport = page.locator(".v-organism-assembly__transport button").first();
            await transport.click();
          }
          await page.waitForFunction(
            () => {
              const el = document.querySelector('[data-slot="organism-assembly"]');
              return el?.getAttribute("data-phase") === "usable";
            },
            undefined,
            { timeout: 10000 },
          );
        }

        await page.evaluate(() => {
          document.dispatchEvent(new PointerEvent("pointerleave", { bubbles: false }));
          for (const frame of document.querySelectorAll("iframe")) {
            try {
              frame.contentDocument?.dispatchEvent(
                new PointerEvent("pointerleave", { bubbles: false }),
              );
            } catch {
              // Ignore inaccessible or cross-origin iframes.
            }
          }
        });

        // Allow active animation settle tail (e.g., OrganismAssembly 530ms height/particle spring) to finish.
        await page.waitForTimeout(target.waitMs);

        const cdp = await context.newCDPSession(page);
        const rawTrace = await captureIdleTrace(cdp, 1000);
        const verdict = analyzeIdleTrace(parseTrace(rawTrace));

        assert.equal(
          verdict.fireAnimationFrameCount,
          0,
          `${target.route}: expected idle FireAnimationFrame count === 0, got fireAnimationFrameCount=${verdict.fireAnimationFrameCount}, updateLayoutTreeCount=${verdict.updateLayoutTreeCount}, perSecondRafRate=${verdict.perSecondRafRate.toFixed(2)}`,
        );
      } finally {
        await context.close();
      }
    }
  });

  test("dropdown-menu outside click releases pointer shield promptly so trigger reopens on first click", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
    });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/embed/?name=dropdown-menu`, { waitUntil: "domcontentloaded" });
      await page.locator(SELECTORS.dropdownTrigger).first().waitFor({ state: "visible", timeout: 10000 });

      const clickTrigger = async () => {
        const pt = await page.evaluate((sel) => {
          const r = document.querySelector(sel).getBoundingClientRect();
          return { cx: r.left + r.width / 2, cy: r.top + r.height / 2 };
        }, SELECTORS.dropdownTrigger);
        await page.mouse.click(pt.cx, pt.cy);
      };

      const content = page.locator(SELECTORS.dropdownContentOpen).first();
      await clickTrigger();
      await content.waitFor({ state: "visible", timeout: 4000 });

      await page.mouse.click(8, 8);
      await content.waitFor({ state: "hidden", timeout: 4000 });

      await page.setViewportSize({ width: 1280, height: 340 });
      await page.waitForTimeout(120);

      const shieldPresent = await page.evaluate(() =>
        Boolean(document.querySelector("[data-ariadyne-pointer-shield]")),
      );
      assert.equal(shieldPresent, false, "Expected pointer shield to be released within 120ms of outside click");

      await clickTrigger();
      await content.waitFor({ state: "visible", timeout: 4000 });
      assert.equal(await content.isVisible(), true, "Expected trigger to reopen on first click after outside dismiss");
    } finally {
      await context.close();
    }
  });

  test("dropdown-menu tracks transformed and scrolled trigger, fits after resize, and supports keyboard selection", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, reducedMotion: "reduce" });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/embed/?name=dropdown-menu`, { waitUntil: "domcontentloaded" });
      const trigger = page.getByRole("button", { name: "Note actions", exact: true });
      const menu = page.getByRole("menu", { name: "Note actions" });
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await page.evaluate(() => {
        document.body.style.paddingTop = "150px";
        document.body.style.paddingLeft = "200px";
        document.body.style.minHeight = "2000px";
      });
      await trigger.focus();
      await page.keyboard.press("ArrowDown");
      await menu.waitFor({ state: "visible", timeout: 4000 });

      const initial = await menu.boundingBox();
      assert.ok(initial, "Expected a positioned menu");
      await trigger.evaluate((el) => { el.style.transform = "translateX(30px)"; });
      await page.waitForFunction(({ x }) => {
        const menu = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().left - x - 30) < 2;
      }, initial, { timeout: 4000 });

      const beforeReflow = await menu.boundingBox();
      await page.evaluate(() => { document.body.style.paddingTop = "225px"; });
      await page.waitForFunction(({ y }) => {
        const menu = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().top - y - 75) < 2;
      }, beforeReflow, { timeout: 4000 });

      await page.setViewportSize({ width: 900, height: 900 });
      await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const beforeMovedAfterResize = await menu.boundingBox();
      await trigger.evaluate((el) => { el.style.transform = "translateX(50px)"; });
      await page.waitForFunction(({ x }) => {
        const menu = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().left - x - 20) < 2;
      }, beforeMovedAfterResize, { timeout: 4000 });

      const beforeScroll = await menu.boundingBox();
      await page.evaluate(() => window.scrollTo(0, 35));
      await page.waitForFunction(({ y }) => {
        const menu = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().top - y + 35) < 2;
      }, beforeScroll, { timeout: 4000 });

      await page.setViewportSize({ width: 390, height: 340 });
      await page.waitForFunction(() => {
        const rect = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]')?.getBoundingClientRect();
        return rect && rect.left >= -1 && rect.top >= -1 && rect.right <= innerWidth + 1 && rect.bottom <= innerHeight + 1;
      }, null, { timeout: 4000 });
      await page.keyboard.press("Home");
      await page.keyboard.press("Enter");
      await menu.waitFor({ state: "hidden", timeout: 4000 });
      await page.getByRole("status").filter({ hasText: "Example note duplicated" }).waitFor({ state: "visible", timeout: 4000 });
    } finally {
      await context.close();
    }
  });

  test("a menu follows its trigger inside the docs iframe without a resize", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${server.origin}/docs/dropdown-menu`, { waitUntil: "domcontentloaded" });
    await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
    const frame = await getMainEmbedFrame(page);
    assert.ok(frame);
    const trigger = frame.getByRole("button", { name: "Note actions", exact: true });
    const menu = frame.getByRole("menu", { name: "Note actions" });
    await trigger.scrollIntoViewIfNeeded();
    // Start clear of collision padding so the menu has room to follow the full translation.
    await trigger.evaluate((el) => { el.style.transform = "translateX(70px)"; });
    await trigger.focus();
    await page.keyboard.press("ArrowDown");
    await menu.waitFor({ state: "visible" });
    const left = await menu.evaluate((el) => el.getBoundingClientRect().left);
    await trigger.evaluate((el) => { el.style.transform = "translateX(105px)"; });
    await frame.waitForFunction((left) => {
      const menu = document.querySelector('[data-slot="dropdown-menu-content"][data-state="open"]');
      return menu && Math.abs(menu.getBoundingClientRect().left - left - 35) < 2;
    }, left, { timeout: 4000 });
  });

  test("Select populates the form before option focus and preserves the submitted value on close", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const page = await browser.newPage({ reducedMotion: "reduce" });
    try {
      await page.goto(`${server.origin}/embed/?name=select`);
      const trigger = page.locator("#embed-rhythm-select");
      const field = page.locator('select[name="rhythm"]');
      await field.evaluate(select => {
        document.addEventListener("focusin", function capture(event) {
          if (!event.target.matches('[role="option"]')) return;
          document.removeEventListener("focusin", capture);
          window.optionsAtFocus = Array.from(select.options, o => [o.value, o.disabled]);
        });
      });
      await trigger.press("ArrowDown");
      await page.locator('[role="option"]:focus').waitFor();
      assert.deepEqual(await page.evaluate(() => window.optionsAtFocus),
        [["Daily", false], ["Weekly", false], ["Monthly", true], ["Off", false]]);
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("Enter");
      await page.locator("#embed-rhythm-select:focus").waitFor();
      assert.equal(await field.inputValue(), "Weekly");
    } finally {
      await page.close();
    }
  });

  test("Select tracks a partially clipped trigger after transform and layout movement", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, reducedMotion: "reduce" });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/embed/?name=select`, { waitUntil: "domcontentloaded" });
      const trigger = page.locator('#embed-rhythm-select');
      const menu = page.locator(SELECTORS.selectContentOpen);
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await page.evaluate(() => {
        document.body.style.paddingTop = "150px";
        document.body.style.paddingLeft = "200px";
      });
      await trigger.evaluate((el) => {
        Object.assign(el.parentElement.style, { display: "inline-block", overflow: "hidden", width: "120px" });
        el.style.width = "180px";
      });
      await trigger.focus();
      await page.keyboard.press("ArrowDown");
      await menu.waitFor({ state: "visible", timeout: 4000 });
      const initial = await menu.boundingBox();
      assert.ok(initial, "Expected a positioned Select");
      await trigger.evaluate((el) => { el.style.transform = "translateX(25.5px)"; });
      await page.waitForFunction(({ x }) => {
        const menu = document.querySelector('[data-slot="select-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().left - x - 25.5) < 2;
      }, initial, { timeout: 4000 });

      const beforeReflow = await menu.boundingBox();
      await page.evaluate(() => { document.body.style.paddingTop = "225px"; });
      await page.waitForFunction(({ y }) => {
        const menu = document.querySelector('[data-slot="select-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().top - y - 75) < 2;
      }, beforeReflow, { timeout: 4000 });
      await trigger.evaluate((el) => { el.parentElement.style.width = "150px"; });
      await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const beforeClipChange = await menu.boundingBox();
      await trigger.evaluate((el) => { el.style.transform = "translateX(10px)"; });
      await page.waitForFunction(({ x }) => {
        const menu = document.querySelector('[data-slot="select-content"][data-state="open"]');
        return menu && Math.abs(menu.getBoundingClientRect().left - x + 15.5) < 2;
      }, beforeClipChange, { timeout: 4000 });
      await page.keyboard.press("Escape");
      await menu.waitFor({ state: "hidden", timeout: 4000 });
      await trigger.waitFor({ state: "visible" });
      assert.equal(await trigger.evaluate((el) => document.activeElement === el), true);
    } finally {
      await context.close();
    }
  });

  test("closing host-variant-select top-layer wrapper does not swallow touch tap on Stage background", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const context = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/docs/organism-composition`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const variant = page.locator(SELECTORS.variantTrigger).first();
      await variant.waitFor({ state: "visible", timeout: 10000 });
      await variant.focus();
      await page.keyboard.press("Enter");
      const selectContent = page.locator(SELECTORS.selectContentOpen).first();
      await selectContent.waitFor({ state: "visible", timeout: 4000 });

      await page.keyboard.press("Escape");
      await selectContent.waitFor({ state: "hidden", timeout: 4000 });

      // Immediately tap Stage background without waiting for select exit animation.
      const bgPt = await page.evaluate((sel) => {
        const r = document.querySelector(sel).getBoundingClientRect();
        return { cx: r.left + r.width / 2, cy: r.top + r.height / 2 };
      }, SELECTORS.bgTrigger);
      await page.touchscreen.tap(bgPt.cx, bgPt.cy);

      const bgPopover = page.locator(SELECTORS.bgPopover).first();
      await bgPopover.waitFor({ state: "visible", timeout: 4000 });
      assert.equal(
        await bgPopover.isVisible(),
        true,
        "Expected Stage background popover to open on first touch tap while select is closing",
      );
    } finally {
      await context.close();
    }
  });

  test("Dark-mode Select hover pill contrasts with listbox, ignores Shift, and injects zero <style> tags", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "dark",
    });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/docs/buy-me-coffee`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      const trigger = page.locator(SELECTORS.variantTrigger).first();
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await trigger.click();

      const selectContent = page.locator(SELECTORS.selectContentOpen).first();
      await selectContent.waitFor({ state: "visible", timeout: 4000 });
      await page.waitForFunction(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const checked = content?.querySelector('[data-slot="select-item"][data-state="checked"]');
        const pillI = content?.querySelector(":scope > .v-glide__pill > i");
        return Boolean(checked?.hasAttribute("data-glide-active") && pillI);
      }, undefined, { timeout: 3000 });

      // On open, the selected (checked) item must keep its pink selection fill even while highlighted,
      // and unselected options must resolve to --popover-foreground rather than an inherited muted color.
      const onOpenDiag = await page.evaluate(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const checked = content?.querySelector('[data-slot="select-item"][data-state="checked"]');
        const unchecked = content?.querySelector('[data-slot="select-item"][data-state="unchecked"]');
        const pillI = content?.querySelector(":scope > .v-glide__pill > i");
        const probe = document.createElement("span");
        probe.style.color = "var(--popover-foreground)";
        probe.style.backgroundColor = "color-mix(in oklab, var(--v-pink) 22%, var(--v-canvas))";
        document.body.appendChild(probe);
        const probeStyle = getComputedStyle(probe);
        const expectedPopoverFg = probeStyle.color;
        const expectedCheckedBg = probeStyle.backgroundColor;
        probe.remove();
        return {
          checkedHasGlideActive: checked?.hasAttribute("data-glide-active") ?? false,
          contentBg: content ? getComputedStyle(content).backgroundColor : null,
          pillBg: pillI ? getComputedStyle(pillI).backgroundColor : null,
          checkedBg: checked ? getComputedStyle(checked).backgroundColor : null,
          checkedColor: checked ? getComputedStyle(checked).color : null,
          uncheckedColor: unchecked ? getComputedStyle(unchecked).color : null,
          expectedPopoverFg,
          expectedCheckedBg,
        };
      });
      assert.equal(onOpenDiag.checkedHasGlideActive, true, `Expected checked item to own data-glide-active on open: ${JSON.stringify(onOpenDiag)}`);
      assert.ok(onOpenDiag.pillBg && onOpenDiag.pillBg !== "rgba(0, 0, 0, 0)", `Expected real .v-glide__pill face on open: ${JSON.stringify(onOpenDiag)}`);
      assert.equal(
        onOpenDiag.checkedBg,
        onOpenDiag.expectedCheckedBg,
        `Selected dark Select item must retain expected pink selection fill on open: ${JSON.stringify(onOpenDiag)}`,
      );
      assert.notEqual(
        onOpenDiag.checkedBg,
        onOpenDiag.pillBg,
        `Selected dark Select item fill must differ from hover pill fill: ${JSON.stringify(onOpenDiag)}`,
      );
      assert.equal(
        onOpenDiag.uncheckedColor,
        onOpenDiag.expectedPopoverFg,
        `Unselected Select item text must match resolved --popover-foreground: ${JSON.stringify(onOpenDiag)}`,
      );
      assert.equal(
        onOpenDiag.checkedColor,
        onOpenDiag.expectedPopoverFg,
        `Selected Select item text must match resolved --popover-foreground: ${JSON.stringify(onOpenDiag)}`,
      );

      const pinkItem = selectContent.locator('[data-slot="select-item"]').nth(1);
      await pinkItem.hover();
      await page.waitForFunction(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const pink = content?.querySelectorAll('[data-slot="select-item"]')[1];
        return Boolean(pink?.hasAttribute("data-glide-active"));
      }, undefined, { timeout: 3000 });

      // Pressing a bare modifier key (e.g. screenshot shortcut) must not flip to keyboard outline mode.
      await page.keyboard.press("Shift");
      await page.waitForTimeout(80);

      const diag = await page.evaluate(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const pillI = content?.querySelector(":scope > .v-glide__pill > i");
        const checked = content?.querySelector('[data-slot="select-item"][data-state="checked"]');
        const pink = content?.querySelectorAll('[data-slot="select-item"]')[1];
        return {
          mode: document.documentElement.getAttribute("data-mode"),
          inlineStyleTags: document.querySelectorAll("style").length,
          contentBg: content ? getComputedStyle(content).backgroundColor : null,
          pillBg: pillI ? getComputedStyle(pillI).backgroundColor : null,
          checkedBg: checked ? getComputedStyle(checked).backgroundColor : null,
          pointerInteraction: content?.hasAttribute("data-pointer-interaction") ?? false,
          pinkOutlineStyle: pink ? getComputedStyle(pink).outlineStyle : null,
        };
      });

      assert.equal(diag.mode, "dark", "Expected dark mode root attribute");
      assert.equal(diag.inlineStyleTags, 0, "Opening Select must not inject runtime <style> tags");
      assert.ok(diag.contentBg && diag.pillBg, `Expected listbox and flow pill fills: ${JSON.stringify(diag)}`);
      assert.notEqual(
        diag.pillBg,
        diag.contentBg,
        `Dark-mode Select hover pill must contrast with listbox background: ${JSON.stringify(diag)}`,
      );
      assert.equal(
        diag.checkedBg,
        onOpenDiag.checkedBg,
        `Selected dark Select item must keep identical pink fill while another item is hovered: ${JSON.stringify({ onOpenDiag, diag })}`,
      );
      assert.equal(diag.pointerInteraction, true, "Bare Shift key must preserve pointer-interaction mode");
      assert.equal(diag.pinkOutlineStyle, "none", "Hovered item must not show keyboard focus outline on Shift");

      // Also verify DropdownMenu checked + hover colors in dark mode.
      await page.goto(`${server.origin}/embed/?name=dropdown-menu&mode=dark`, { waitUntil: "domcontentloaded" });
      const ddTrigger = page.getByRole("button", { name: "Note actions", exact: true });
      await ddTrigger.waitFor({ state: "visible", timeout: 10000 });
      await ddTrigger.click();
      const ddContent = page.getByRole("menu", { name: "Note actions" });
      await ddContent.getByRole("menuitemcheckbox", { name: "Pin note", checked: false }).click({ timeout: 4000 });
      await ddContent.waitFor({ state: "hidden", timeout: 4000 });
      await page.getByRole("status").filter({ hasText: /^Note pinned$/ }).waitFor({ state: "visible", timeout: 4000 });
      await ddTrigger.click();
      const checkedPin = ddContent.getByRole("menuitemcheckbox", { name: "Pin note", checked: true });
      await checkedPin.hover({ timeout: 4000 });
      await checkedPin.and(page.locator("[data-glide-active]")).waitFor({ state: "visible", timeout: 3000 });
      const ddCheckedHover = await checkedPin.evaluate((checked) => {
        const content = checked.closest('[data-slot="dropdown-menu-content"]');
        const pillI = content.querySelector(":scope > .v-glide__pill > i");
        return {
          mode: document.documentElement.getAttribute("data-mode"),
          contentBg: getComputedStyle(content).backgroundColor,
          pillBg: pillI ? getComputedStyle(pillI).backgroundColor : null,
          checkedBg: getComputedStyle(checked).backgroundColor,
        };
      });
      assert.equal(ddCheckedHover.mode, "dark", "Expected dark mode in the DropdownMenu embed");
      assert.ok(ddCheckedHover.pillBg && ddCheckedHover.pillBg !== "rgba(0, 0, 0, 0)", `Expected a painted DropdownMenu hover pill: ${JSON.stringify(ddCheckedHover)}`);
      assert.notEqual(ddCheckedHover.checkedBg, "rgba(0, 0, 0, 0)", `Checked DropdownMenu item must keep pink fill when hovered: ${JSON.stringify(ddCheckedHover)}`);
      assert.notEqual(ddCheckedHover.checkedBg, ddCheckedHover.pillBg, `Checked DropdownMenu item fill must differ from hover pill: ${JSON.stringify(ddCheckedHover)}`);
      assert.notEqual(ddCheckedHover.pillBg, ddCheckedHover.contentBg, `Dark DropdownMenu hover pill must contrast with panel: ${JSON.stringify(ddCheckedHover)}`);

      // Verify D6 top-layer Popover and Combobox surfaces set --popover-foreground even inside a muted-color host.
      const checkMutedHostForeground = async (label, url, triggerSel, contentSel) => {
        await page.goto(url, { waitUntil: "domcontentloaded" });
        const trig = page.locator(triggerSel).first();
        await trig.waitFor({ state: "visible", timeout: 10000 });
        await trig.evaluate((el) => {
          const host = el.closest('[data-slot="popover"], [data-slot="combobox"]')?.parentElement ?? el.parentElement;
          if (host) host.style.color = "rgb(112, 118, 124)";
        });
        await trig.click();
        const surface = page.locator(contentSel).first();
        await surface.waitFor({ state: "visible", timeout: 4000 });
        const colors = await page.evaluate((sel) => {
          const el = document.querySelector(sel);
          const probe = document.createElement("span");
          probe.style.color = "var(--popover-foreground)";
          document.body.appendChild(probe);
          const expected = getComputedStyle(probe).color;
          probe.remove();
          return { actual: el ? getComputedStyle(el).color : null, expected };
        }, contentSel);
        assert.equal(
          colors.actual,
          colors.expected,
          `${label} content must resolve to --popover-foreground inside muted host: ${JSON.stringify(colors)}`,
        );
      };
      await checkMutedHostForeground(
        "popover",
        `${server.origin}/docs/popover`,
        '.docs-preview-stage [data-slot="popover-trigger"]',
        '[data-slot="popover-content"][data-state="open"]',
      );
      await checkMutedHostForeground(
        "combobox",
        `${server.origin}/embed/?name=combobox&mode=dark`,
        '[data-slot="combobox-input"]',
        '[data-slot="combobox-content"][data-state="open"]',
      );
    } finally {
      await context.close();
    }
  });

  test("Docs shell deduplicates static-head stylesheets and injects zero <style> tags across navigation", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/docs`, { waitUntil: "domcontentloaded" });
      await page.locator(".docs-catalog-card").first().waitFor({ state: "visible", timeout: 10000 });

      const checkShell = async (label) => {
        const state = await page.evaluate(() => {
          const hrefs = Array.from(document.querySelectorAll('link[rel="stylesheet"]')).map((l) => l.href);
          return {
            hrefs,
            uniqueHrefs: new Set(hrefs).size,
            inlineStyleTags: document.querySelectorAll("style").length,
          };
        });
        assert.equal(
          state.hrefs.length,
          state.uniqueHrefs,
          `${label}: duplicate stylesheet links found: ${JSON.stringify(state.hrefs)}`,
        );
        assert.equal(
          state.inlineStyleTags,
          0,
          `${label}: expected 0 runtime <style> tags, found ${state.inlineStyleTags}`,
        );
      };

      await checkShell("initial /docs");
      await page.locator('a[href$="/docs/button"]').first().click();
      await page.locator(".docs-preview-stage .docs-specimen").first().waitFor({ state: "visible", timeout: 10000 });
      await checkShell("after nav -> /docs/button");

      await page.locator('a[href$="/docs"]').first().click();
      await page.locator(".docs-catalog-card").first().waitFor({ state: "visible", timeout: 10000 });
      await checkShell("after nav -> /docs");
    } finally {
      await context.close();
    }
  });

  test("MotionControls keeps single active character paint and dropdown menus suppress overflowing halo bloom", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({ viewport: { width: 1440, height: 1000 } });
    try {
      const page = await context.newPage();
      await page.addInitScript(() => {
        localStorage.setItem("cojeev-docs-theme", "dark");
        document.documentElement.setAttribute("data-mode", "dark");
      });
      await page.goto(`${server.origin}/docs/direction`, { waitUntil: "domcontentloaded" });
      const launch = page.locator(".docs-motion-launch").first();
      await launch.waitFor({ state: "visible", timeout: 10000 });
      await launch.click();
      const charBtns = page.locator(".v-motion-controls__characters button");
      await charBtns.first().waitFor({ state: "visible", timeout: 5000 });

      for (const [label, expectedV] of [["Comet", "comet"], ["Ink drop", "drop"], ["Rubber", "rubber"], ["Comet", "comet"]]) {
        await charBtns.filter({ hasText: label }).first().click();
        await page.waitForFunction(
          (v) => document.querySelector('.v-motion-controls__preview [data-slot="tabs-list"]')?.getAttribute("data-flow-v") === v,
          expectedV,
          { timeout: 3000 },
        );
      }

      const charDiag = await page.evaluate(() => {
        const probe = document.createElement("span");
        probe.style.backgroundColor = "var(--v-pink)";
        probe.style.color = "var(--v-blue)";
        document.body.appendChild(probe);
        const pcs = getComputedStyle(probe);
        const expectedPink = pcs.backgroundColor;
        const expectedBlue = pcs.color;
        probe.remove();

        const buttons = [...document.querySelectorAll(".v-motion-controls__characters button")].map((b) => {
          const cs = getComputedStyle(b);
          const path = b.querySelector("svg.v-morph path[data-morph-body]");
          return {
            text: b.textContent.trim(),
            pressed: b.getAttribute("aria-pressed") === "true",
            bg: cs.backgroundColor,
            mfill: cs.getPropertyValue("--mfill").trim(),
            svgFill: path ? getComputedStyle(path).fill : null,
          };
        });
        const unselectedTabBg = [
          ...document.querySelectorAll('.v-motion-controls__preview [data-slot="tabs-trigger"]:not([data-glide-active])'),
        ].map((el) => getComputedStyle(el).backgroundColor);
        return { expectedPink, expectedBlue, buttons, unselectedTabBg };
      });

      const pressed = charDiag.buttons.filter((b) => b.pressed);
      assert.equal(pressed.length, 1, `Exactly one character button must be aria-pressed=true: ${JSON.stringify(charDiag.buttons)}`);
      assert.equal(pressed[0].text, "Comet");
      for (const b of charDiag.buttons) {
        const expected = b.pressed ? charDiag.expectedPink : charDiag.expectedBlue;
        assert.equal(
          b.svgFill,
          expected,
          `Character button "${b.text}" (pressed=${b.pressed}) must paint ${expected}, got ${JSON.stringify(b)}`,
        );
        assert.equal(
          b.bg,
          "rgba(0, 0, 0, 0)",
          `Morph-hosted character button "${b.text}" must hand surface paint to svg.v-morph: ${JSON.stringify(b)}`,
        );
      }
      for (const bg of charDiag.unselectedTabBg) {
        assert.equal(bg, "rgba(0, 0, 0, 0)", `MotionControls preview unselected tabs must stay transparent: ${JSON.stringify(charDiag.unselectedTabBg)}`);
      }

      // Switch to Halo and verify Select dropdown hover never spawns an overflowing outer bloom span.
      await charBtns.filter({ hasText: "Halo" }).first().click();
      await page.waitForFunction(
        () => document.documentElement.getAttribute("data-flow") === "halo",
        undefined,
        { timeout: 3000 },
      );
      const selectTrigger = page.locator('.docs-motion-panel [data-slot="select-trigger"]').first();
      await selectTrigger.scrollIntoViewIfNeeded();
      await selectTrigger.click();
      const clay = page.getByRole("option", { name: "Clay", exact: true });
      await clay.waitFor({ state: "visible", timeout: 4000 });
      await clay.hover();
      await page.waitForFunction(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const active = content?.querySelector('[data-slot="select-item"][data-glide-active]');
        return active?.textContent?.trim() === "Clay";
      }, undefined, { timeout: 3000 });

      const haloMenuDiag = await page.evaluate(() => {
        const content = document.querySelector('[data-slot="select-content"][data-state="open"]');
        const pillI = content?.querySelector(":scope > .v-glide__pill > i");
        return {
          flowV: content?.getAttribute("data-flow-v"),
          auraCount: pillI ? pillI.querySelectorAll("span").length : -1,
        };
      });
      assert.equal(haloMenuDiag.flowV, "halo", `Expected Select menu to reflect Halo flow variant: ${JSON.stringify(haloMenuDiag)}`);
      assert.equal(haloMenuDiag.auraCount, 0, `Dropdown/Select menus must not spawn overflowing bloom aura spans on hover: ${JSON.stringify(haloMenuDiag)}`);
    } finally {
      await context.close();
    }
  });

  test("NavigationMenu avoids trigger shift and panel remounts; Carousel, Icon Typecase, and Shape Studio render full layouts", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({ viewport: { width: 1440, height: 1000 } });
    try {
      const page = await context.newPage();

      // 1. NavigationMenu shelf: wide panel, zero trigger horizontal shift, zero destroy-then-remount on switch.
      await page.goto(`${server.origin}/embed/?name=navigation-menu&variant=shelf&mode=dark`, { waitUntil: "domcontentloaded" });
      const colTrig = page.locator('[data-slot="navigation-menu-trigger"]', { hasText: "Collections" });
      const resTrig = page.locator('[data-slot="navigation-menu-trigger"]', { hasText: "Resources" });
      await colTrig.waitFor({ state: "visible", timeout: 10000 });
      const beforeX = await page.evaluate(() => {
        window.__navAdded = [];
        const mo = new MutationObserver((recs) => {
          for (const r of recs) {
            for (const n of r.addedNodes) {
              if (n.nodeType === 1 && n.getAttribute?.("data-slot") === "navigation-menu-content") {
                window.__navAdded.push(n.id);
              }
            }
          }
        });
        mo.observe(document.body, { childList: true, subtree: true });
        return [...document.querySelectorAll('[data-slot="navigation-menu-trigger"]')].map((el) => el.getBoundingClientRect().x);
      });
      await colTrig.hover();
      await page.waitForFunction(
        () => document.querySelector('[data-slot="navigation-menu-viewport"][data-state="open"] .v-nav__shelf-content')?.getBoundingClientRect().width > 500,
        undefined,
        { timeout: 4000 },
      );
      const openX = await page.evaluate(() =>
        [...document.querySelectorAll('[data-slot="navigation-menu-trigger"]')].map((el) => el.getBoundingClientRect().x),
      );
      for (let i = 0; i < beforeX.length; i++) {
        assert.ok(Math.abs(openX[i] - beforeX[i]) < 0.5, `NavigationMenu trigger ${i} shifted horizontally: before=${beforeX[i]} open=${openX[i]}`);
      }
      // Switch Collections -> Resources -> Collections rapidly; departing panel must stay mounted in place (no remount).
      await resTrig.hover();
      await page.waitForFunction(
        () => document.querySelector('[data-slot="navigation-menu-content"][data-state="open"]')?.textContent?.includes("Find your next direction"),
        undefined,
        { timeout: 4000 },
      );
      const addedCount = await page.evaluate(() => window.__navAdded.length);
      assert.ok(addedCount <= 2, `Expected at most 2 content mounts for Collections -> Resources switch (no exit remount), got ${addedCount}`);

      // 2. Carousel editorial layout & Index thumbnails.
      await page.goto(`${server.origin}/docs/carousel`, { waitUntil: "domcontentloaded" });
      await page.locator(".v-carousel-example .v-carousel-note").first().waitFor({ state: "visible", timeout: 10000 });
      const carouselDiag = await page.evaluate(() => ({
        rootW: document.querySelector(".v-carousel-example")?.getBoundingClientRect().width ?? 0,
        slideW: document.querySelector(".v-carousel-example .v-carousel-note")?.getBoundingClientRect().width ?? 0,
        hasIntro: Boolean(document.querySelector(".v-carousel-example__intro")),
        hasFooter: Boolean(document.querySelector(".v-carousel-example__footer")),
        hasArtwork: Boolean(document.querySelector('.v-carousel-example [data-slot="shape-artwork"]')),
      }));
      assert.ok(carouselDiag.rootW > 650 && carouselDiag.slideW >= 360, `Expected full Carousel shelf width: ${JSON.stringify(carouselDiag)}`);
      assert.equal(carouselDiag.hasIntro && carouselDiag.hasFooter && carouselDiag.hasArtwork, true, `Expected full editorial Carousel parts: ${JSON.stringify(carouselDiag)}`);

      // 3. Icon Typecase full width & zero overlapping tiles.
      await page.goto(`${server.origin}/docs/icon`, { waitUntil: "domcontentloaded" });
      await page.locator(".v-icon-studio__grid button").first().waitFor({ state: "visible", timeout: 10000 });
      const iconDiag = await page.evaluate(() => {
        const studio = document.querySelector(".v-icon-studio");
        const rects = [...document.querySelectorAll(".v-icon-studio__grid button")].map((b) => b.getBoundingClientRect());
        let overlaps = 0;
        for (let i = 0; i < rects.length; i++) {
          for (let j = i + 1; j < rects.length; j++) {
            const a = rects[i];
            const b = rects[j];
            if (a.left < b.right - 1 && a.right > b.left + 1 && a.top < b.bottom - 1 && a.bottom > b.top + 1) overlaps++;
          }
        }
        return { studioW: studio?.getBoundingClientRect().width ?? 0, count: rects.length, overlaps };
      });
      assert.ok(iconDiag.studioW > 600, `Icon Typecase must span preview stage width (>600px), got ${JSON.stringify(iconDiag)}`);
      assert.equal(iconDiag.count, 24, `Expected 24 visible icons on page 1: ${JSON.stringify(iconDiag)}`);
      assert.equal(iconDiag.overlaps, 0, `Icon Typecase grid tiles must never overlap: ${JSON.stringify(iconDiag)}`);

      // 4. Shape Studio full desk, 12 silhouette tiles, SVG export, and 36-mask inventory.
      await page.goto(`${server.origin}/docs/shape`, { waitUntil: "domcontentloaded" });
      await page.locator(".v-shape-studio__desk").waitFor({ state: "visible", timeout: 10000 });
      const shapeDiag = await page.evaluate(() => ({
        studioW: document.querySelector(".v-shape-studio")?.getBoundingClientRect().width ?? 0,
        trayCount: document.querySelectorAll(".v-shape-studio__tray button").length,
        hasExport: Boolean(document.querySelector(".v-shape-studio__export button")),
        hasCode: Boolean(document.querySelector('.v-shape-studio [data-slot="code-block"]')),
      }));
      assert.ok(shapeDiag.studioW > 600, `Shape Studio must span preview stage width: ${JSON.stringify(shapeDiag)}`);
      assert.equal(shapeDiag.trayCount, 12, `Expected 12 signature silhouette tiles: ${JSON.stringify(shapeDiag)}`);
      assert.equal(shapeDiag.hasExport && shapeDiag.hasCode, true, `Expected export button and RSX CodeBlock: ${JSON.stringify(shapeDiag)}`);
    } finally {
      await context.close();
    }
  });

  test("Systemic Layer Fixes #1-#3: dark morph paint ownership, muted-host Command foreground, presentation container widths, and embed stages", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "dark",
    });
    try {
      const page = await context.newPage();
      const pageErrors = [];
      page.on("pageerror", (err) => pageErrors.push(err.message));
      await page.addInitScript(() => {
        localStorage.setItem("cojeev-docs-theme", "dark");
        const applyDark = () => document.documentElement?.setAttribute("data-mode", "dark");
        applyDark();
        if (!document.documentElement) {
          document.addEventListener("DOMContentLoaded", applyDark, { once: true });
        }
      });

      const inspectMorphSelector = (sel) =>
        page.evaluate((selector) => {
          const el = document.querySelector(selector);
          if (!el) return null;
          const cs = getComputedStyle(el);
          const body = el.querySelector(":scope > svg.v-morph path[data-morph-body]");
          return {
            mode: document.documentElement.getAttribute("data-mode"),
            dataMorph: el.getAttribute("data-morph"),
            dataMorphPainted: el.getAttribute("data-morph-painted"),
            bg: cs.backgroundColor,
            hasBody: Boolean(body),
            bodyFill: body ? getComputedStyle(body).fill : null,
            text: (el.textContent ?? "").trim(),
          };
        }, sel);

      const assertPaintedMorphHost = (label, diag) => {
        assert.ok(diag, `${label}: element not found`);
        assert.equal(diag.mode, "dark", `${label}: expected dark mode, got ${JSON.stringify(diag)}`);
        assert.equal(diag.dataMorphPainted, "true", `${label}: expected data-morph-painted="true", got ${JSON.stringify(diag)}`);
        assert.equal(diag.hasBody, true, `${label}: expected direct > svg.v-morph path[data-morph-body], got ${JSON.stringify(diag)}`);
        assert.ok(
          diag.bodyFill && diag.bodyFill !== "rgba(0, 0, 0, 0)" && diag.bodyFill !== "none",
          `${label}: expected non-transparent morph body fill, got ${JSON.stringify(diag)}`,
        );
        assert.equal(diag.bg, "rgba(0, 0, 0, 0)", `${label}: expected transparent host background, got ${JSON.stringify(diag)}`);
      };

      // 1. Dark-mode morph paint ownership: Button, Toggle, OptionWheel, plus Sidebar sanity.
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      const filledBtn = page.locator('.docs-preview-stage button.v-btn[data-slot="button"]', { hasText: "Save changes" }).first();
      await filledBtn.waitFor({ state: "visible", timeout: 10000 });
      await page.waitForFunction(() => {
        const el = [...document.querySelectorAll('.docs-preview-stage button.v-btn[data-slot="button"]')]
          .find((b) => (b.textContent ?? "").trim() === "Save changes");
        return Boolean(el?.querySelector(":scope > svg.v-morph path[data-morph-body]"));
      }, undefined, { timeout: 5000 });
      const btnDiag = await page.evaluate(() => {
        const inspect = (el) => {
          if (!el) return null;
          const cs = getComputedStyle(el);
          const body = el.querySelector(":scope > svg.v-morph path[data-morph-body]");
          return {
            mode: document.documentElement.getAttribute("data-mode"),
            dataMorph: el.getAttribute("data-morph"),
            dataMorphPainted: el.getAttribute("data-morph-painted"),
            bg: cs.backgroundColor,
            hasBody: Boolean(body),
            bodyFill: body ? getComputedStyle(body).fill : null,
            text: (el.textContent ?? "").trim(),
          };
        };
        const stage = document.querySelector(".docs-preview-stage");
        const allBtns = [...(stage?.querySelectorAll('[data-slot="button"].v-btn') ?? [])];
        const filled = allBtns.find((b) => b.textContent.trim() === "Save changes");
        const ghosts = allBtns.filter((b) => b.classList.contains("-ghost"));
        const outlines = allBtns.filter((b) => b.classList.contains("-outline"));
        return {
          filled: inspect(filled),
          ghosts: ghosts.map(inspect),
          outlines: outlines.map(inspect),
        };
      });
      assertPaintedMorphHost("dark filled Button", btnDiag.filled);
      assert.ok(btnDiag.ghosts.length > 0, "Expected at least one ghost Button on /docs/button");
      assert.ok(btnDiag.outlines.length > 0, "Expected at least one outline Button on /docs/button");
      for (const g of btnDiag.ghosts) {
        assert.notEqual(g.dataMorphPainted, "true", `Ghost Button must not set data-morph-painted="true": ${JSON.stringify(g)}`);
      }
      for (const o of btnDiag.outlines) {
        assert.notEqual(o.dataMorphPainted, "true", `Outline Button must not set data-morph-painted="true": ${JSON.stringify(o)}`);
      }

      await page.goto(`${server.origin}/embed/?name=toggle&mode=dark`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-slot="toggle"]').first().waitFor({ state: "visible", timeout: 10000 });
      await page.waitForFunction(
        () => Boolean(document.querySelector('[data-slot="toggle"] > svg.v-morph path[data-morph-body]')),
        undefined,
        { timeout: 5000 },
      );
      assertPaintedMorphHost("dark Toggle", await inspectMorphSelector('[data-slot="toggle"]'));

      await page.goto(`${server.origin}/docs/option-wheel`, { waitUntil: "domcontentloaded" });
      await page.locator('.v-option-wheel__option[aria-selected="true"]').first().waitFor({ state: "visible", timeout: 10000 });
      await page.waitForFunction(
        () => Boolean(document.querySelector('.v-option-wheel__option[aria-selected="true"] > svg.v-morph path[data-morph-body]')),
        undefined,
        { timeout: 5000 },
      );
      assertPaintedMorphHost(
        "dark selected OptionWheel option",
        await inspectMorphSelector('.v-option-wheel__option[aria-selected="true"]'),
      );

      await page.goto(`${server.origin}/docs/sidebar`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-slot="sidebar"]').first().waitFor({ state: "visible", timeout: 10000 });
      const sidebarDiag = await page.evaluate(() => {
        const el = document.querySelector('[data-slot="sidebar"]');
        const r = el?.getBoundingClientRect();
        return {
          mode: document.documentElement.getAttribute("data-mode"),
          width: r?.width ?? 0,
          height: r?.height ?? 0,
        };
      });
      assert.equal(sidebarDiag.mode, "dark", `Sidebar sanity expected dark mode: ${JSON.stringify(sidebarDiag)}`);
      assert.ok(
        sidebarDiag.width > 100 && sidebarDiag.height > 100,
        `Sidebar collapsed unexpectedly in dark mode: ${JSON.stringify(sidebarDiag)}`,
      );

      // 2. Command inside muted-color ancestor resolves --popover-foreground.
      await page.goto(`${server.origin}/embed/?name=command&mode=dark`, { waitUntil: "domcontentloaded" });
      const cmdTrigger = page.getByRole("button", { name: "Find an action" });
      await cmdTrigger.waitFor({ state: "visible", timeout: 10000 });
      await cmdTrigger.evaluate((el) => {
        const host = el.closest(".embed-demo") ?? el.parentElement;
        if (host) host.style.color = "rgb(112, 118, 124)";
      });
      await cmdTrigger.click();
      const palette = page.getByRole("dialog", { name: "Command palette" }).locator('[data-slot="command"]');
      await palette.waitFor({ state: "visible", timeout: 4000 });
      const cmdColors = await palette.evaluate((cmd) => {
        const probe = document.createElement("span");
        probe.style.color = "var(--popover-foreground)";
        document.body.appendChild(probe);
        const expected = getComputedStyle(probe).color;
        probe.remove();
        const item = cmd.querySelector('[data-slot="command-item"]');
        return {
          expected,
          cmdColor: getComputedStyle(cmd).color,
          itemColor: item ? getComputedStyle(item).color : null,
        };
      });
      assert.equal(cmdColors.cmdColor, cmdColors.expected, `Command must resolve to --popover-foreground: ${JSON.stringify(cmdColors)}`);
      assert.equal(cmdColors.itemColor, cmdColors.expected, `CommandItem must resolve to --popover-foreground: ${JSON.stringify(cmdColors)}`);
      assert.notEqual(cmdColors.cmdColor, "rgb(112, 118, 124)", `Command leaked muted host color: ${JSON.stringify(cmdColors)}`);
      assert.notEqual(cmdColors.itemColor, "rgb(112, 118, 124)", `CommandItem leaked muted host color: ${JSON.stringify(cmdColors)}`);

      // 3. Alert and ReadingTrail presentation widths inside a flex-start column parent.
      const checkFlexContainerWidth = async (label, selector) => {
        const width = await page.evaluate((sel) => {
          const el = document.querySelector(sel);
          if (!el || !el.parentElement) return null;
          const parent = el.parentElement;
          const wrapper = document.createElement("div");
          wrapper.style.display = "flex";
          wrapper.style.flexDirection = "column";
          wrapper.style.alignItems = "flex-start";
          wrapper.style.width = "640px";
          parent.insertBefore(wrapper, el);
          wrapper.appendChild(el);
          const w = el.getBoundingClientRect().width;
          parent.insertBefore(el, wrapper);
          wrapper.remove();
          return w;
        }, selector);
        assert.ok(
          width !== null && width > 200,
          `${label}: expected presentation container width > 200px inside flex column align-items:flex-start, got ${width}`,
        );
      };

      await page.goto(`${server.origin}/docs/alert`, { waitUntil: "domcontentloaded" });
      const variantTrigger = page.locator(SELECTORS.variantTrigger).first();
      await variantTrigger.waitFor({ state: "visible", timeout: 10000 });
      if ((await page.locator(".v-alert[data-slot][data-presentation]").count()) === 0) {
        await variantTrigger.click();
        const noteOption = page.locator(SELECTORS.selectContentOpen).locator('[data-slot="select-item"]', { hasText: /note/i }).first();
        await noteOption.waitFor({ state: "visible", timeout: 4000 });
        await noteOption.click();
      }
      await page.locator(".v-alert[data-slot][data-presentation]").first().waitFor({ state: "visible", timeout: 5000 });
      await checkFlexContainerWidth("Alert presentation", ".v-alert[data-slot][data-presentation]");

      await page.goto(`${server.origin}/docs/reading-trail`, { waitUntil: "domcontentloaded" });
      await page.locator(".v-reading-trail[data-presentation]").first().waitFor({ state: "visible", timeout: 10000 });
      await checkFlexContainerWidth("ReadingTrail presentation", ".v-reading-trail[data-presentation]");

      // 4. Command, Menubar, and Calendar fill the standalone stage inside its 16px side padding.
      for (const name of ["command", "menubar", "calendar"]) {
        await page.goto(`${server.origin}/embed/?name=${name}`, { waitUntil: "domcontentloaded" });
        await page.locator(".embed-demo").first().waitFor({ state: "visible", timeout: 10000 });
        const stage = await page.evaluate(() => {
          const el = document.querySelector(".embed-demo");
          if (!el) return null;
          return {
            maxWidth: getComputedStyle(el).maxWidth,
            width: el.getBoundingClientRect().width,
          };
        });
        assert.ok(stage, `${name}: missing .embed-demo`);
        assert.equal(stage.maxWidth, "none", `${name}: unexpected .embed-demo maxWidth: ${JSON.stringify(stage)}`);
        assert.equal(stage.width, 1248, `${name}: expected .embed-demo to fill the 1280px stage inside its padding, got ${JSON.stringify(stage)}`);
      }

      assert.deepEqual(pageErrors, [], `Unexpected pageerror(s): ${JSON.stringify(pageErrors)}`);
    } finally {
      await context.close();
    }
  });
});
