// Live Chromium regression suite for Phase 9.2B-1 overlay bugs:
//   1. host-background-picker scrollY shift (desktop 1280x900 & mobile 390x844 touch)
//   2. host-variant-select mouse pointerdown (swallowed click) -> Escape -> first touch tap
//   3. sort-notes dropdown menu touch tap at collision height (390x340)
//   4. Idle stillness after pointerleave on /docs/organism-assembly and /embed/?name=dropdown-menu
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html).
// When DOCS_PUBLIC_DIR is unset, the suite probes the checkout mirror path from
// tools/mirror.sh and then ~/.cache/cojeev/*/target/dx/docs/release/web/public; if
// none exists, tests skip cleanly so bare `just perf-test` does not spuriously fail.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { analyzeIdleTrace, parseTrace } from "../analyze.mjs";
import {
  captureIdleTrace,
  getMainEmbedFrame,
  waitForDocsReady,
} from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");
const DOCS_PUBLIC_REL = path.join("target", "dx", "docs", "release", "web", "public");

// Selectors verified against:
// - apps/docs/src/preview.rs (Picker #studio-*, Stage background popover)
// - apps/docs-embed/src/examples/phase3_overlays.rs (DropdownMenuDemo output.embed-status)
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
  embedStatus: "output.embed-status",
};

function hasDocsIndex(dir) {
  if (!dir) return false;
  return fs.statSync(path.join(dir, "index.html"), { throwIfNoEntry: false })?.isFile() ?? false;
}

function resolveDocsPublicDir() {
  const envDir = process.env.DOCS_PUBLIC_DIR;
  if (envDir !== undefined && envDir.trim() !== "") {
    const resolved = path.resolve(envDir);
    if (!fs.statSync(resolved, { throwIfNoEntry: false })?.isDirectory()) {
      throw new Error(`DOCS_PUBLIC_DIR does not exist or is not a directory: ${resolved}`);
    }
    if (!hasDocsIndex(resolved)) {
      throw new Error(`DOCS_PUBLIC_DIR is missing index.html: ${path.join(resolved, "index.html")}`);
    }
    return resolved;
  }

  try {
    const mirrorRoot = execFileSync("bash", [MIRROR_SCRIPT, "--path"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    const candidate = path.join(mirrorRoot, DOCS_PUBLIC_REL);
    if (hasDocsIndex(candidate)) return candidate;
  } catch {
    // Fall through to scanning mirror root.
  }

  const cacheRoot = process.env.ARIADYNE_MIRROR_ROOT || path.join(os.homedir(), ".cache", "cojeev");
  try {
    const entries = fs.readdirSync(cacheRoot, { withFileTypes: true });
    let bestDir = null;
    let bestMtimeMs = -Infinity;
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      const candidate = path.join(cacheRoot, entry.name, DOCS_PUBLIC_REL);
      const indexPath = path.join(candidate, "index.html");
      const stat = fs.statSync(indexPath, { throwIfNoEntry: false });
      if (stat?.isFile() && stat.mtimeMs > bestMtimeMs) {
        bestMtimeMs = stat.mtimeMs;
        bestDir = candidate;
      }
    }
    if (bestDir) return bestDir;
  } catch {
    // No readable cache directory.
  }

  return null;
}

describe("Phase 9.2B-1 overlay regressions", () => {
  let docsPublicDir = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsPublicDir = resolveDocsPublicDir();
    if (!docsPublicDir) return;
    server = await serveDir(docsPublicDir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("Bug #1: host-background-picker does not shift scrollY and restores focus on Escape", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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

      const trigger = scope.locator(SELECTORS.dropdownTrigger).first();
      await trigger.waitFor({ state: "visible", timeout: 10000 });
      await trigger.scrollIntoViewIfNeeded();

      const status = scope.locator(SELECTORS.embedStatus).first();
      const initialStatus = (await status.innerText({ timeout: 4000 })).trim();
      assert.ok(initialStatus.length > 0, "Expected initial output.embed-status text to be non-empty");

      await trigger.tap();

      const content = scope.locator(SELECTORS.dropdownContentOpen).first();
      await content.waitFor({ state: "visible", timeout: 4000 });
      await page.waitForTimeout(150);

      assert.equal(
        await content.isVisible(),
        true,
        "Expected sort-notes dropdown menu to remain open 150ms after touch tap (no ghost-click close)",
      );
      const afterTapStatus = (await status.innerText({ timeout: 4000 })).trim();
      assert.equal(
        afterTapStatus,
        initialStatus,
        `Expected output.embed-status to remain ${JSON.stringify(initialStatus)}, got ${JSON.stringify(afterTapStatus)}`,
      );

      await page.keyboard.press("Escape");
      await content.waitFor({ state: "hidden", timeout: 4000 });
    } finally {
      await context.close();
    }
  });

  test("Idle stillness: zero FireAnimationFrame callbacks after pointerleave", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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

  test("closing host-variant-select top-layer wrapper does not swallow touch tap on Stage background", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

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
});
