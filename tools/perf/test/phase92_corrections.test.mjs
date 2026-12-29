// Live Chromium product regression suite for Phase 9.2 re-review corrections (f56638c):
//   1. Menu keyboard visibility (nearest menu viewport scrolling only) for DropdownMenu,
//      Menubar, and nested submenus at short viewports (390x220 and 390x160).
//   2. PointerGestureResetGuard capture listener cleanup (pointerup/pointercancel) on
//      DropdownMenu, Select, and Menubar across Escape, outside click, and trigger toggle,
//      preserving same-gesture trailing click suppression and prompt shield release.
//   3. Docs gallery automatic Tab focus transfer, non-stealing on moved focus, explicit
//      activation, and mobile variant height reservation (reporting accumulated layout-shift
//      sum separately from session-window CLS, zero clipping, one eager iframe).
//   4. Mobile full-page /docs/select visible host∩iframe geometry at scrollY=0 (390x844 and
//      320x844 with real touchscreen coordinates, no scrolling/centering/forcing), partial
//      scroll (160px and 360px), keyboard disabled-item skip, isolated embed, and desktop.
//
// Provenance contract:
// - Uses shared `resolveDocsBundle` / `resolveGalleryBundle` from `../bundle_provenance.mjs`
//   (never scans ~/.cache/cojeev/* across checkouts).
// - Honors DOCS_REQUIRED=1, DOCS_PUBLIC_DIR, DOCS_EXPECTED_HOST_SHA256, DOCS_EXPECTED_EMBED_SHA256.
// - GALLERY_PUBLIC_DIR is validated strictly when set; otherwise probes only exact same-build
//   sibling paths relative to the resolved docs bundle. Fails closed when DOCS_REQUIRED=1 and absent.

import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import {
  resolveGalleryBundle,
  resolveDocsBundle,
} from "../bundle_provenance.mjs";
import { dispatchCheckedClick, getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

const SELECTORS = {
  dropdownTrigger: '[data-slot="dropdown-menu-trigger"]',
  dropdownContentOpen: '[data-slot="dropdown-menu-content"][data-state="open"]',
  dropdownSubContentOpen: '[data-slot="dropdown-menu-sub-content"][data-state="open"]',
  menuViewport: '[data-radix-scroll-area-viewport],.v-scroll__viewport',
  selectTrigger: "#embed-rhythm-select",
  selectContentOpen: '[data-slot="select-content"][data-state="open"]',
  selectItem: '[data-slot="select-item"]',
  menubarTrigger: '[data-slot="menubar-trigger"]',
  menubarContentOpen: '[data-slot="menubar-content"][data-state="open"]',
  menubarSubContentOpen: '[data-slot="menubar-sub-content"][data-state="open"]',
  embedStatus: "output.embed-status",
  deferredBtn: '.docs-embed-slot[data-embed-state="deferred"] .docs-embed-activate',
};

function computeSessionWindowCls(entries) {
  let maxSession = 0;
  let sessionValue = 0;
  let sessionStart = -Infinity;
  let prevTime = -Infinity;
  for (const entry of entries) {
    if (entry.hadRecentInput) continue;
    const t = entry.startTime;
    if (t - prevTime <= 1000 && t - sessionStart <= 5000) {
      sessionValue += entry.value;
    } else {
      sessionValue = entry.value;
      sessionStart = t;
    }
    prevTime = t;
    if (sessionValue > maxSession) maxSession = sessionValue;
  }
  return maxSession;
}

function computeVisibleIntersection(hostVp, frameRect, childRect) {
  const visLeft = Math.max(0, frameRect.left);
  const visTop = Math.max(0, frameRect.top);
  const visRight = Math.min(hostVp.width, frameRect.right);
  const visBottom = Math.min(hostVp.height, frameRect.bottom);
  const hostLeft = frameRect.left + childRect.left;
  const hostTop = frameRect.top + childRect.top;
  const hostRight = frameRect.left + childRect.right;
  const hostBottom = frameRect.top + childRect.bottom;
  const ixLeft = Math.max(visLeft, hostLeft);
  const ixTop = Math.max(visTop, hostTop);
  const ixRight = Math.min(visRight, hostRight);
  const ixBottom = Math.min(visBottom, hostBottom);
  const fullyVisible =
    hostLeft >= visLeft - 0.5 &&
    hostRight <= visRight + 0.5 &&
    hostTop >= visTop - 0.5 &&
    hostBottom <= visBottom + 0.5;
  const cx = hostLeft + childRect.width / 2;
  const cy = hostTop + childRect.height / 2;
  const centerVisible = cx >= visLeft && cx <= visRight && cy >= visTop && cy <= visBottom;
  return {
    visRect: { left: visLeft, top: visTop, right: visRight, bottom: visBottom },
    hostRect: { left: hostLeft, top: hostTop, right: hostRight, bottom: hostBottom },
    ixRect: { left: ixLeft, top: ixTop, right: ixRight, bottom: ixBottom },
    centerInHost: { x: cx, y: cy },
    fullyVisible,
    centerVisible,
  };
}

async function inspectFocusedInMenuViewport(page, contentSel) {
  return page.evaluate(
    ({ cSel, vpSel }) => {
      const content = document.querySelector(cSel);
      const vp = content?.querySelector(vpSel);
      const active = document.activeElement;
      const vpRect = vp?.getBoundingClientRect();
      const activeRect = active?.getBoundingClientRect();
      return {
        docScrollY: window.scrollY,
        activeText: active?.textContent?.trim() ?? null,
        activeId: active?.id ?? null,
        activeInsideContent: Boolean(content && active && content.contains(active)),
        vp: vp && vpRect
          ? {
              scrollTop: vp.scrollTop,
              scrollHeight: vp.scrollHeight,
              clientHeight: vp.clientHeight,
              top: vpRect.top,
              bottom: vpRect.bottom,
            }
          : null,
        activeRect: activeRect
          ? {
              top: activeRect.top,
              bottom: activeRect.bottom,
              height: activeRect.height,
            }
          : null,
      };
    },
    { cSel: contentSel, vpSel: SELECTORS.menuViewport },
  );
}

function assertItemVisibleInMenuViewport(state, label) {
  assert.equal(state.activeInsideContent, true, `${label}: focused element must be inside open menu`);
  assert.ok(state.vp, `${label}: expected menu scroll viewport`);
  assert.ok(state.activeRect, `${label}: expected focused item bounding rect`);
  assert.equal(state.docScrollY, 0, `${label}: document/host scrollY shifted to ${state.docScrollY}`);
  assert.ok(
    state.activeRect.top >= state.vp.top - 1.5 && state.activeRect.bottom <= state.vp.bottom + 1.5,
    `${label}: focused item ${JSON.stringify(state.activeText)} [${state.activeRect.top.toFixed(1)}, ${state.activeRect.bottom.toFixed(1)}] outside menu viewport [${state.vp.top.toFixed(1)}, ${state.vp.bottom.toFixed(1)}] (scrollTop=${state.vp.scrollTop}, scrollHeight=${state.vp.scrollHeight}, clientHeight=${state.vp.clientHeight})`,
  );
}

async function installCaptureListenerTracker(context) {
  await context.addInitScript(() => {
    const tracked = new Set(["pointerup", "pointercancel"]);
    const live = { pointerup: new Set(), pointercancel: new Set() };
    const totalAdded = { pointerup: 0, pointercancel: 0 };
    const origAdd = Document.prototype.addEventListener;
    const origRemove = Document.prototype.removeEventListener;

    const isCapture = (opts) => (typeof opts === "boolean" ? opts : Boolean(opts?.capture));

    Document.prototype.addEventListener = function addTracked(type, listener, options) {
      if (this === document && tracked.has(type) && isCapture(options) && listener) {
        if (!live[type].has(listener)) {
          live[type].add(listener);
          totalAdded[type] += 1;
        }
      }
      return origAdd.call(this, type, listener, options);
    };

    Document.prototype.removeEventListener = function removeTracked(type, listener, options) {
      if (this === document && tracked.has(type) && isCapture(options) && listener) {
        live[type].delete(listener);
      }
      return origRemove.call(this, type, listener, options);
    };

    window.__ariadyneCaptureStats = () => ({
      livePointerUp: live.pointerup.size,
      livePointerCancel: live.pointercancel.size,
      addedPointerUp: totalAdded.pointerup,
      addedPointerCancel: totalAdded.pointercancel,
    });
  });
}

describe("Phase 9.2 re-review product regressions", () => {
  let docsDir = null;
  let galleryDir = null;
  let docsServer = null;
  let galleryServer = null;
  let browser = null;

  before(async () => {
    const docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    docsDir = docsBundle?.dir ?? null;
    galleryDir = resolveGalleryBundle({ docsBundle, mirrorScript: MIRROR_SCRIPT })?.dir ?? null;
    if (docsDir) {
      docsServer = await serveDir(docsDir);
    }
    if (galleryDir) {
      galleryServer = await serveDir(galleryDir);
    }
    if (docsServer || galleryServer) {
      browser = await launchBrowser();
    }
  });

  after(async () => {
    await browser?.close();
    await galleryServer?.close();
    await docsServer?.close();
  });

  for (const [group, preceding, selected, next] of [
    ["radio-group", "rhythm-daily", "focus-make", "focus-rest"],
    ["toggle-group", "tone-balanced", "shape-clover", "shape-seed"],
  ]) {
    test(`${group}: Tab returns to the selected item after a child click`, async (t) => {
      if (!galleryServer) return t.skip("GALLERY_PUBLIC_DIR unset");
      const page = await browser.newPage();
      t.after(() => page.close());
      await page.goto(`${galleryServer.origin}/?only=${group}`);
      for (const alreadyFocused of [false, true]) {
        const item = page.locator(`#${selected}`);
        if (alreadyFocused) await item.focus();
        await item.click();
        await page.locator(`#${selected}[aria-checked=true]`).waitFor();
        await page.locator(`#${preceding}`).focus();
        await page.keyboard.press("Tab");
        assert.equal(await page.evaluate(() => document.activeElement.id), selected, `already focused: ${alreadyFocused}`);
        await page.keyboard.press("ArrowRight");
        await page.locator(`#${next}:focus`).waitFor({ timeout: 3000 });
      }
    });
  }

  test("radio-group: form reset respects controlled, uncontrolled and cancelled selections", async (t) => {
    if (!galleryServer) return t.skip("GALLERY_PUBLIC_DIR unset");
    const page = await browser.newPage();
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=radio-group&fixture=radio-form`);
    const form = page.locator("#radio-form");
    const check = async (rhythm, layout) => {
      const state = await form.evaluate((form) => {
        const values = (selector) => [...form.querySelectorAll(selector)].map((el) => el.value);
        return {
          aria: values('#rhythm [aria-checked="true"], #card-group [aria-checked="true"]'),
          native: values('input[name]:checked'),
          data: [...new FormData(form)],
        };
      });
      assert.deepEqual(state, {
        aria: [rhythm, layout], native: [rhythm, layout], data: [["rhythm", rhythm], ["layout", layout]],
      });
    };
    await form.locator('input[name="layout"]:checked').waitFor({ state: "attached" });
    await check("daily", "sketch");
    await page.locator("#rhythm-weekly").click();
    await page.locator('#card-group [role="radio"][value="bare"]').click();
    await check("weekly", "bare");
    await form.evaluate(async (form) => {
      form.addEventListener("reset", (event) => event.preventDefault(), { once: true });
      form.reset();
      // The component checks cancellation after dispatch, then Dioxus commits on a frame.
      await new Promise((resolve) => setTimeout(() => requestAnimationFrame(() => requestAnimationFrame(resolve)), 0));
    });
    await check("weekly", "bare");
    await form.evaluate((form) => form.reset());
    await page.locator('#card-group [value="sketch"][aria-checked="true"]').waitFor({ timeout: 3000 });
    await check("weekly", "sketch");
  });

  test("Menu keyboard visibility: standalone DropdownMenu scrolls nearest menu viewport only at 390x220 and 390x160", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    for (const height of [220, 160]) {
      const ctx = await browser.newContext({ viewport: { width: 390, height } });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/embed/?name=dropdown-menu`, {
          waitUntil: "domcontentloaded",
        });
        const trigger = page.locator(SELECTORS.dropdownTrigger).first();
        await trigger.waitFor({ state: "visible", timeout: 10000 });
        await trigger.focus();

        // Open via ArrowDown, jump to End ("Word count"), verify viewport scrolled & item visible.
        await page.keyboard.press("ArrowDown");
        await page.locator(SELECTORS.dropdownContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(80);
        await page.keyboard.press("End");
        await page.waitForTimeout(80);

        const endState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(endState.activeText, "Word count", `390x${height}: End should focus Word count`);
        assert.ok(endState.vp && endState.vp.scrollHeight > endState.vp.clientHeight, `390x${height}: menu viewport must overflow`);
        assert.ok(endState.vp.scrollTop > 0, `390x${height}: expected menu viewport scrollTop > 0 after End, got ${endState.vp.scrollTop}`);
        assertItemVisibleInMenuViewport(endState, `390x${height} End`);

        // Home scrolls back to "Title".
        await page.keyboard.press("Home");
        await page.waitForTimeout(80);
        const homeState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(homeState.activeText, "Title", `390x${height}: Home should focus Title`);
        assertItemVisibleInMenuViewport(homeState, `390x${height} Home`);

        // Stepping down keeps every focused item visible.
        for (const expected of ["Last edited", "Created", "Word count"]) {
          await page.keyboard.press("ArrowDown");
          await page.waitForTimeout(50);
          const stepState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
          assert.equal(stepState.activeText, expected, `390x${height}: ArrowDown should focus ${expected}`);
          assertItemVisibleInMenuViewport(stepState, `390x${height} ArrowDown -> ${expected}`);
        }

        // ArrowUp returns cleanly inside viewport.
        await page.keyboard.press("ArrowUp");
        await page.waitForTimeout(50);
        const upState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(upState.activeText, "Created", `390x${height}: ArrowUp should focus Created`);
        assertItemVisibleInMenuViewport(upState, `390x${height} ArrowUp`);

        // Home then typeahead "w" focuses and scrolls "Word count" into view.
        await page.keyboard.press("Home");
        await page.waitForTimeout(50);
        await page.keyboard.type("w");
        await page.waitForTimeout(80);
        const taState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(taState.activeText, "Word count", `390x${height}: typeahead 'w' should focus Word count`);
        assertItemVisibleInMenuViewport(taState, `390x${height} typeahead 'w'`);

        // Escape dismisses and returns focus to trigger without outer scroll.
        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.dropdownContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        const afterEsc = await page.evaluate((sel) => ({
          scrollY: window.scrollY,
          focusedTrigger: document.activeElement === document.querySelector(sel),
        }), SELECTORS.dropdownTrigger);
        assert.equal(afterEsc.scrollY, 0, `390x${height}: Escape must not scroll document`);
        assert.equal(afterEsc.focusedTrigger, true, `390x${height}: Escape must return focus to trigger`);
      } finally {
        await ctx.close();
      }
    }
  });

  test("Menu keyboard visibility: gallery DropdownMenu submenu and Menubar keep items visible at 390x220", async (t) => {
    if (!galleryServer) return t.skip("GALLERY_PUBLIC_DIR unset");

    // DropdownMenu with submenu
    {
      const ctx = await browser.newContext({ viewport: { width: 390, height: 220 } });
      try {
        const page = await ctx.newPage();
        await page.goto(`${galleryServer.origin}/?only=dropdown-menu`, { waitUntil: "domcontentloaded" });
        const trigger = page.locator("#open").first();
        await trigger.waitFor({ state: "visible", timeout: 10000 });
        await trigger.focus();
        await page.keyboard.press("ArrowDown");
        await page.locator(SELECTORS.dropdownContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(80);

        await page.keyboard.press("End");
        await page.waitForTimeout(80);
        const endState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(endState.activeId, "item-delete", "gallery dropdown End should focus #item-delete");
        assertItemVisibleInMenuViewport(endState, "gallery dropdown End");

        await page.keyboard.press("ArrowUp");
        await page.waitForTimeout(80);
        const subTrigState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(subTrigState.activeId, "sub-share", "ArrowUp from Delete (skipping disabled Archive) should focus #sub-share");
        assertItemVisibleInMenuViewport(subTrigState, "gallery dropdown #sub-share");

        await page.keyboard.press("ArrowRight");
        await page.locator(SELECTORS.dropdownSubContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(80);
        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.dropdownSubContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        await page.waitForTimeout(80);
        const retState = await inspectFocusedInMenuViewport(page, SELECTORS.dropdownContentOpen);
        assert.equal(retState.activeId, "sub-share", "submenu Escape must return focus to #sub-share");
        assertItemVisibleInMenuViewport(retState, "gallery dropdown submenu return");

        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.dropdownContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
      } finally {
        await ctx.close();
      }
    }

    // Menubar with submenu
    {
      const ctx = await browser.newContext({ viewport: { width: 390, height: 220 } });
      try {
        const page = await ctx.newPage();
        await page.goto(`${galleryServer.origin}/?only=menubar`, { waitUntil: "domcontentloaded" });
        const fileTrigger = page.locator("#trigger-file").first();
        await fileTrigger.waitFor({ state: "visible", timeout: 10000 });
        await fileTrigger.focus();
        await page.keyboard.press("ArrowDown");
        await page.locator(SELECTORS.menubarContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(80);

        await page.keyboard.press("End");
        await page.waitForTimeout(80);
        const endState = await inspectFocusedInMenuViewport(page, SELECTORS.menubarContentOpen);
        assert.equal(endState.activeId, "item-delete", "menubar End should focus #item-delete");
        assertItemVisibleInMenuViewport(endState, "menubar End");

        await page.keyboard.press("Home");
        await page.waitForTimeout(80);
        const homeState = await inspectFocusedInMenuViewport(page, SELECTORS.menubarContentOpen);
        assert.equal(homeState.activeId, "item-new", "menubar Home should focus #item-new");
        assertItemVisibleInMenuViewport(homeState, "menubar Home");

        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
        await page.waitForTimeout(80);
        const subTrigState = await inspectFocusedInMenuViewport(page, SELECTORS.menubarContentOpen);
        assert.equal(subTrigState.activeId, "sub-share", "menubar ArrowDown should reach #sub-share");
        assertItemVisibleInMenuViewport(subTrigState, "menubar #sub-share");

        await page.keyboard.press("ArrowRight");
        await page.locator(SELECTORS.menubarSubContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(80);
        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.menubarSubContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        await page.waitForTimeout(80);
        const retState = await inspectFocusedInMenuViewport(page, SELECTORS.menubarContentOpen);
        assert.equal(retState.activeId, "sub-share", "menubar submenu Escape must return focus to #sub-share");
        assertItemVisibleInMenuViewport(retState, "menubar submenu return");

        await page.keyboard.press("Escape");
        await page.locator(SELECTORS.menubarContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
      } finally {
        await ctx.close();
      }
    }
  });

  test("Gesture cleanup: DropdownMenu, Select, and Menubar release document capture listeners and preserve click suppression", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    const cases = [
      {
        name: "dropdown-menu",
        url: `${docsServer.origin}/embed/?name=dropdown-menu`,
        triggerSel: SELECTORS.dropdownTrigger,
        contentSel: SELECTORS.dropdownContentOpen,
      },
      {
        name: "select",
        url: `${docsServer.origin}/embed/?name=select`,
        triggerSel: SELECTORS.selectTrigger,
        contentSel: SELECTORS.selectContentOpen,
      },
      {
        name: "menubar",
        url: `${docsServer.origin}/embed/?name=menubar`,
        triggerSel: SELECTORS.menubarTrigger,
        contentSel: SELECTORS.menubarContentOpen,
      },
    ];

    for (const c of cases) {
      const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
      await installCaptureListenerTracker(ctx);
      try {
        const page = await ctx.newPage();
        await page.goto(c.url, { waitUntil: "domcontentloaded" });
        const trigger = page.locator(c.triggerSel).first();
        await trigger.waitFor({ state: "visible", timeout: 10000 });

        const clickTrigger = async () => {
          const pt = await page.evaluate((sel) => {
            const r = document.querySelector(sel).getBoundingClientRect();
            return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
          }, c.triggerSel);
          await page.mouse.click(pt.x, pt.y);
        };

        const content = page.locator(c.contentSel).first();
        for (let cycle = 0; cycle < 3; cycle++) {
          // Cycle A: mouse click open (same-gesture trailing click must NOT immediately close) + Escape
          await clickTrigger();
          await content.waitFor({ state: "visible", timeout: 4000 });
          await page.waitForTimeout(80);
          assert.equal(await content.isVisible(), true, `${c.name} cycle ${cycle}: trailing click must not double-toggle closed`);
          await page.keyboard.press("Escape");
          await content.waitFor({ state: "hidden", timeout: 4000 });
          await page.waitForTimeout(80);

          // Cycle B: mouse click open + outside click dismiss (shield must release promptly)
          await clickTrigger();
          await content.waitFor({ state: "visible", timeout: 4000 });
          await page.mouse.click(8, 8);
          await content.waitFor({ state: "hidden", timeout: 4000 });
          await page.waitForTimeout(120);
          if (c.name === "dropdown-menu") {
            const shieldLeft = await page.evaluate(() => Boolean(document.querySelector("[data-ariadyne-pointer-shield]")));
            assert.equal(shieldLeft, false, `${c.name} cycle ${cycle}: pointer shield must be released after outside click`);
          }
        }

        const stats = await page.evaluate(() => window.__ariadyneCaptureStats());
        assert.equal(
          stats.livePointerUp,
          0,
          `${c.name}: leaked ${stats.livePointerUp} document capture pointerup listener(s) (total added=${stats.addedPointerUp})`,
        );
        assert.equal(
          stats.livePointerCancel,
          0,
          `${c.name}: leaked ${stats.livePointerCancel} document capture pointercancel listener(s) (total added=${stats.addedPointerCancel})`,
        );
      } finally {
        await ctx.close();
      }
    }
  });

  test("Gallery focus transfer: real Tab into deferred Profile preserves focus and avoids stealing moved focus", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    for (const vp of [
      { name: "desktop-1280", width: 1280, height: 900, hasTouch: false, isMobile: false },
      { name: "mobile-390", width: 390, height: 844, hasTouch: true, isMobile: true },
    ]) {
      const ctx = await browser.newContext({
        viewport: { width: vp.width, height: vp.height },
        hasTouch: vp.hasTouch,
        isMobile: vp.isMobile,
      });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const preIframeCount = await page.locator("iframe.docs-embed-frame").count();
        assert.equal(preIframeCount, 1, `${vp.name}: expected exactly 1 eager iframe before scroll`);

        // Focus last control inside main Assembly preview iframe and Tab with real keyboard input.
        const mainScope = await getMainEmbedFrame(page);
        assert.ok(mainScope, `${vp.name}: missing main embed frame`);
        const lastMainControl = mainScope.locator("button, [href], input, select, textarea, [tabindex]:not([tabindex='-1'])").last();
        await lastMainControl.focus();

        let hitDeferred = false;
        let autoActivated = false;
        for (let step = 0; step < 12; step++) {
          await page.keyboard.press("Tab");
          await page.waitForTimeout(80);
          const state = await page.evaluate(() => {
            const active = document.activeElement;
            const slot = document.querySelector('.docs-embed-slot[data-embed-variant="profile"]');
            return {
              activeTag: active?.tagName?.toLowerCase() ?? null,
              activeClass: active?.className?.toString?.() ?? "",
              profileState: slot?.getAttribute("data-embed-state") ?? null,
              focusInsideProfile: Boolean(slot && active && slot.contains(active)),
            };
          });
          if (state.activeClass.includes("docs-embed-activate") || state.focusInsideProfile) {
            hitDeferred = true;
          }
          if (hitDeferred && state.profileState === "active") {
            autoActivated = true;
            break;
          }
          if (hitDeferred) {
            await page.waitForTimeout(450);
            const afterWait = await page.evaluate(() => ({
              profileState: document.querySelector('.docs-embed-slot[data-embed-variant="profile"]')?.getAttribute("data-embed-state") ?? null,
            }));
            if (afterWait.profileState === "active") {
              autoActivated = true;
              break;
            }
          }
        }
        assert.equal(hitDeferred, true, `${vp.name}: real Tab must reach deferred Profile control`);
        assert.equal(autoActivated, true, `${vp.name}: Tabbing to deferred Profile should auto-activate via IntersectionObserver`);

        await page.waitForTimeout(150);
        const postFocus = await page.evaluate(() => {
          const active = document.activeElement;
          const slot = document.querySelector('.docs-embed-slot[data-embed-variant="profile"]');
          return {
            tag: active?.tagName?.toLowerCase() ?? null,
            isBody: active === document.body || active === document.documentElement || active === null,
            inProfileSlot: Boolean(slot && active && slot.contains(active)),
          };
        });
        assert.equal(
          postFocus.isBody,
          false,
          `${vp.name}: focus dropped to ${postFocus.tag} after IntersectionObserver auto-activation`,
        );
        assert.equal(postFocus.inProfileSlot, true, `${vp.name}: focus should stay on activated Profile iframe/slot`);

        // Shift+Tab must traverse back out of the activated iframe cleanly without trapping.
        let exitedIframe = false;
        let exitWasBody = false;
        for (let step = 0; step < 20; step++) {
          await page.keyboard.press("Shift+Tab");
          await page.waitForTimeout(60);
          const afterShiftTab = await page.evaluate(() => {
            const slot = document.querySelector('.docs-embed-slot[data-embed-variant="profile"]');
            const active = document.activeElement;
            return {
              isBody: active === document.body || active === document.documentElement || active === null,
              stillInSlot: Boolean(slot && active && slot.contains(active)),
            };
          });
          if (!afterShiftTab.stillInSlot) {
            exitedIframe = true;
            exitWasBody = afterShiftTab.isBody;
            break;
          }
        }
        assert.equal(exitedIframe, true, `${vp.name}: Shift+Tab should leave activated iframe without trapping`);
        assert.equal(exitWasBody, false, `${vp.name}: Shift+Tab exit must land on a host control, not body`);

        // Explicit activation on another deferred card still works.
        const secondDeferred = page.locator(SELECTORS.deferredBtn).first();
        if ((await secondDeferred.count()) > 0) {
          const targetVariant = await secondDeferred.evaluate((el) =>
            el.closest(".docs-embed-slot")?.getAttribute("data-embed-variant"),
          );
          const slotSelector = `.docs-embed-slot[data-embed-variant="${targetVariant}"]`;
          const btnSelector = `${slotSelector} ${SELECTORS.deferredBtn}`;
          await page.locator(slotSelector).evaluate((el) => {
            el.scrollIntoView({ block: "center", behavior: "instant" });
          });
          if ((await page.locator(btnSelector).count()) > 0) {
            const clickRes = await dispatchCheckedClick(page, page.mainFrame(), {
              selector: btnSelector,
              inputKind: vp.hasTouch ? "touch" : "pointer",
              scrollIfNeeded: false,
            });
            if (!clickRes.clicked) {
              const slotState = await page.locator(slotSelector).getAttribute("data-embed-state");
              if (slotState !== "active") {
                assert.equal(
                  clickRes.clicked,
                  true,
                  `${vp.name}: failed to click ${btnSelector} while state=${slotState}: ${clickRes.reason}`,
                );
              }
            }
          }
          await page
            .locator(`${slotSelector}[data-embed-state="active"] iframe`)
            .waitFor({ state: "attached", timeout: 8000 });
        }
      } finally {
        await ctx.close();
      }
    }

    // Non-stealing: scrolling a deferred card into view while focus rests on another control
    // (outside that slot) must NOT steal focus onto the auto-activated iframe.
    {
      const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/docs/organism-assembly`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
        const keepFocus = page.locator("#studio-variant").first();
        await keepFocus.focus();
        await page.locator('.docs-embed-slot[data-embed-variant="profile"]').evaluate((el) => {
          el.scrollIntoView({ block: "center", behavior: "instant" });
        });
        await page
          .locator('.docs-embed-slot[data-embed-variant="profile"][data-embed-state="active"] iframe')
          .waitFor({ state: "attached", timeout: 8000 });
        await page.waitForTimeout(120);
        const retained = await page.evaluate(() => document.activeElement?.id ?? null);
        assert.equal(retained, "studio-variant", "Auto-activation must not steal focus from #studio-variant");
      } finally {
        await ctx.close();
      }
    }
  });

  test("Gallery height reservation: mobile post-scroll layout shifts and clipping stay clean", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    for (const slug of ["organism-composition", "organism-assembly"]) {
      for (const vp of [
        { width: 390, height: 844 },
        { width: 320, height: 844 },
      ]) {
        const ctx = await browser.newContext({
          viewport: vp,
          hasTouch: true,
          isMobile: true,
        });
        try {
          const page = await ctx.newPage();
          await page.goto(`${docsServer.origin}/docs/${slug}`, { waitUntil: "domcontentloaded" });
          await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

          await page.evaluate(() => {
            window.__p92LayoutShifts = [];
            try {
              const po = new PerformanceObserver((list) => {
                for (const entry of list.getEntries()) {
                  window.__p92LayoutShifts.push({
                    value: entry.value,
                    startTime: entry.startTime,
                    hadRecentInput: Boolean(entry.hadRecentInput),
                  });
                }
              });
              po.observe({ type: "layout-shift", buffered: false });
            } catch {
              window.__p92LayoutShifts = null;
            }
          });

          const slots = page.locator(".docs-embed-slot");
          const count = await slots.count();
          assert.ok(count > 0, `${slug} ${vp.width}x${vp.height}: expected deferred gallery slots`);
          for (let i = 0; i < count; i++) {
            await slots.nth(i).scrollIntoViewIfNeeded();
            await page.waitForTimeout(300);
          }
          await page.waitForFunction(
            () => {
              const all = [...document.querySelectorAll(".docs-embed-slot")];
              return all.every((s) => {
                const iframe = s.querySelector("iframe");
                return (
                  s.getAttribute("data-embed-state") === "active" &&
                  iframe?.contentDocument?.getElementById("embed-stage") != null
                );
              });
            },
            undefined,
            { timeout: 20000 },
          );
          await page.waitForTimeout(500);

          const report = await page.evaluate(() => {
            const shifts = window.__p92LayoutShifts ?? [];
            const accumulated = shifts
              .filter((e) => !e.hadRecentInput)
              .reduce((sum, e) => sum + e.value, 0);
            const clipped = [];
            for (const s of document.querySelectorAll(".docs-embed-slot")) {
              const iframe = s.querySelector("iframe");
              const stageH = iframe?.contentDocument?.getElementById("embed-stage")?.offsetHeight ?? 0;
              const iframeH = iframe?.getBoundingClientRect().height ?? 0;
              if (stageH > 0 && iframeH < stageH - 2) {
                clipped.push({
                  variant: s.getAttribute("data-embed-variant"),
                  stageH,
                  iframeH,
                });
              }
            }
            const overflowX = document.documentElement.scrollWidth > window.innerWidth + 1;
            return { shifts, accumulated, clipped, overflowX };
          });

          const sessionCls = computeSessionWindowCls(report.shifts);
          assert.deepEqual(
            report.clipped,
            [],
            `${slug} ${vp.width}x${vp.height}: clipped gallery embeds ${JSON.stringify(report.clipped)}`,
          );
          assert.equal(report.overflowX, false, `${slug} ${vp.width}x${vp.height}: horizontal overflow detected`);
          assert.ok(
            sessionCls <= 0.05 && report.accumulated <= 0.05,
            `${slug} ${vp.width}x${vp.height}: post-scroll layout shift too high (sessionWindowCLS=${sessionCls.toFixed(4)}, accumulatedSum=${report.accumulated.toFixed(4)}, shifts=${report.shifts.length})`,
          );
        } finally {
          await ctx.close();
        }
      }
    }
  });

  test("Mobile /docs/select at scrollY=0: real touch opens Weekly inside visible host∩iframe intersection (390x844 and 320x844)", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    for (const vp of [
      { width: 390, height: 844 },
      { width: 320, height: 844 },
    ]) {
      const ctx = await browser.newContext({
        viewport: vp,
        hasTouch: true,
        isMobile: true,
      });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/docs/select`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const initial = await page.evaluate((sel) => {
          const iframe = document.querySelector("iframe.docs-embed-frame");
          const trig = iframe?.contentDocument?.querySelector(sel);
          const ir = iframe?.getBoundingClientRect();
          const tr = trig?.getBoundingClientRect();
          return {
            hostScrollY: window.scrollY,
            hostVp: { width: window.innerWidth, height: window.innerHeight },
            frameRect: ir && { left: ir.left, top: ir.top, right: ir.right, bottom: ir.bottom, width: ir.width, height: ir.height },
            trigRect: tr && { left: tr.left, top: tr.top, right: tr.right, bottom: tr.bottom, width: tr.width, height: tr.height },
          };
        }, SELECTORS.selectTrigger);

        assert.equal(initial.hostScrollY, 0, `${vp.width}x${vp.height}: expected fresh page at scrollY=0`);
        assert.ok(initial.frameRect && initial.trigRect, `${vp.width}x${vp.height}: missing iframe/trigger rect`);
        const trigGeom = computeVisibleIntersection(vp, initial.frameRect, initial.trigRect);
        assert.equal(
          trigGeom.centerVisible,
          true,
          `${vp.width}x${vp.height}: trigger center ${JSON.stringify(trigGeom.centerInHost)} not visible in host ${JSON.stringify(trigGeom.visRect)}`,
        );

        await page.touchscreen.tap(trigGeom.centerInHost.x, trigGeom.centerInHost.y);
        const scope = await getMainEmbedFrame(page);
        assert.ok(scope, `${vp.width}x${vp.height}: missing main embed frame`);
        await scope.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(180);

        const openState = await page.evaluate(() => {
          const iframe = document.querySelector("iframe.docs-embed-frame");
          const doc = iframe?.contentDocument;
          const ir = iframe?.getBoundingClientRect();
          const weekly = [...(doc?.querySelectorAll('[data-slot="select-item"]') ?? [])].find((el) =>
            el.textContent?.trim() === "Weekly",
          );
          const wr = weekly?.getBoundingClientRect();
          const hitEl =
            doc && wr
              ? doc.elementFromPoint(wr.left + wr.width / 2, wr.top + wr.height / 2)
              : null;
          const hostHit =
            ir && wr
              ? document.elementFromPoint(ir.left + wr.left + wr.width / 2, ir.top + wr.top + wr.height / 2)
              : null;
          return {
            hostScrollY: window.scrollY,
            frameRect: ir && { left: ir.left, top: ir.top, right: ir.right, bottom: ir.bottom, width: ir.width, height: ir.height },
            weeklyRect: wr && { left: wr.left, top: wr.top, right: wr.right, bottom: wr.bottom, width: wr.width, height: wr.height },
            childHitInsideWeekly: Boolean(weekly && hitEl && (hitEl === weekly || weekly.contains(hitEl))),
            hostHitIsIframe: Boolean(iframe && hostHit === iframe),
          };
        });

        assert.equal(openState.hostScrollY, 0, `${vp.width}x${vp.height}: tapping trigger must not scroll host page`);
        assert.ok(openState.weeklyRect, `${vp.width}x${vp.height}: missing Weekly option rect`);
        const weeklyGeom = computeVisibleIntersection(vp, openState.frameRect, openState.weeklyRect);
        assert.equal(
          weeklyGeom.fullyVisible,
          true,
          `${vp.width}x${vp.height}: Weekly option host rect ${JSON.stringify(weeklyGeom.hostRect)} outside visible host∩iframe ${JSON.stringify(weeklyGeom.visRect)}`,
        );
        assert.equal(openState.childHitInsideWeekly, true, `${vp.width}x${vp.height}: child elementFromPoint did not hit Weekly`);
        assert.equal(openState.hostHitIsIframe, true, `${vp.width}x${vp.height}: host elementFromPoint at Weekly center did not hit iframe`);

        await page.touchscreen.tap(weeklyGeom.centerInHost.x, weeklyGeom.centerInHost.y);
        await scope.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        const selected = await scope.evaluate((sel) => ({
          value: document.querySelector(sel)?.textContent?.trim() ?? "",
          caption: document.querySelector("p.embed-status")?.textContent?.trim() ?? "",
        }), SELECTORS.selectTrigger);
        assert.equal(selected.value, "Weekly", `${vp.width}x${vp.height}: trigger should show Weekly`);
        assert.equal(
          selected.caption,
          "Leave room for work; review the week together.",
          `${vp.width}x${vp.height}: caption should update for Weekly`,
        );
      } finally {
        await ctx.close();
      }
    }
  });

  test("Select partial scroll, disabled-item keyboard skip, isolated embed, and desktop full-page", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");

    // Partial scroll on mobile 390x844 (scrollY = 160 and scrollY = 360)
    for (const scrollTarget of [160, 360]) {
      const vp = { width: 390, height: 844 };
      const ctx = await browser.newContext({ viewport: vp, hasTouch: true, isMobile: true });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/docs/select`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
        await page.evaluate((y) => window.scrollTo({ top: y, behavior: "instant" }), scrollTarget);
        await page.waitForTimeout(120);

        const pre = await page.evaluate((sel) => {
          const iframe = document.querySelector("iframe.docs-embed-frame");
          const ir = iframe?.getBoundingClientRect();
          const tr = iframe?.contentDocument?.querySelector(sel)?.getBoundingClientRect();
          return { ir: ir && { left: ir.left, top: ir.top, right: ir.right, bottom: ir.bottom, width: ir.width, height: ir.height }, tr: tr && { left: tr.left, top: tr.top, right: tr.right, bottom: tr.bottom, width: tr.width, height: tr.height } };
        }, SELECTORS.selectTrigger);
        const trigGeom = computeVisibleIntersection(vp, pre.ir, pre.tr);
        assert.equal(trigGeom.centerVisible, true, `scrollY=${scrollTarget}: trigger center must be visible`);

        await page.touchscreen.tap(trigGeom.centerInHost.x, trigGeom.centerInHost.y);
        const scope = await getMainEmbedFrame(page);
        await scope.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        await page.waitForTimeout(180);

        const open = await page.evaluate(() => {
          const iframe = document.querySelector("iframe.docs-embed-frame");
          const ir = iframe?.getBoundingClientRect();
          const weekly = [...(iframe?.contentDocument?.querySelectorAll('[data-slot="select-item"]') ?? [])].find((el) =>
            el.textContent?.trim() === "Weekly",
          );
          const wr = weekly?.getBoundingClientRect();
          return {
            ir: ir && { left: ir.left, top: ir.top, right: ir.right, bottom: ir.bottom, width: ir.width, height: ir.height },
            wr: wr && { left: wr.left, top: wr.top, right: wr.right, bottom: wr.bottom, width: wr.width, height: wr.height },
          };
        });
        const weeklyGeom = computeVisibleIntersection(vp, open.ir, open.wr);
        assert.equal(weeklyGeom.fullyVisible, true, `scrollY=${scrollTarget}: Weekly must stay inside visible host∩iframe`);
        await page.touchscreen.tap(weeklyGeom.centerInHost.x, weeklyGeom.centerInHost.y);
        await scope.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        const value = (await scope.locator(SELECTORS.selectTrigger).first().innerText()).trim();
        assert.equal(value, "Weekly", `scrollY=${scrollTarget}: expected Weekly selected`);
      } finally {
        await ctx.close();
      }
    }

    // Keyboard skips disabled Monthly · unavailable and reaches Off
    {
      const ctx = await browser.newContext({ viewport: { width: 390, height: 844 } });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/embed/?name=select`, { waitUntil: "domcontentloaded" });
        const trig = page.locator(SELECTORS.selectTrigger).first();
        await trig.waitFor({ state: "visible", timeout: 10000 });
        await trig.focus();
        await page.keyboard.press("Enter");
        await page.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "visible", timeout: 4000 });
        const visited = [];
        for (let i = 0; i < 4; i++) {
          await page.keyboard.press("ArrowDown");
          await page.waitForTimeout(40);
          visited.push(
            await page.evaluate(
              () =>
                document
                  .querySelector('[data-slot="select-content"][data-state="open"] [data-highlighted], [data-slot="select-content"][data-state="open"] :focus')
                  ?.textContent?.trim() ?? "",
            ),
          );
        }
        assert.equal(
          visited.some((v) => v.includes("Monthly")),
          false,
          `Disabled option must be skipped, visited=${JSON.stringify(visited)}`,
        );
        assert.equal(visited.includes("Off"), true, `Expected Off to be reachable, visited=${JSON.stringify(visited)}`);
        await page.keyboard.press("Enter");
        await page.locator(SELECTORS.selectContentOpen).first().waitFor({ state: "hidden", timeout: 4000 });
        assert.equal((await trig.innerText()).trim(), "Off");
      } finally {
        await ctx.close();
      }
    }

    // Isolated (390x844, 320x844, 1280x900) & Desktop full-page (1280x900)
    for (const c of [
      { label: "isolated-390", url: `${docsServer.origin}/embed/?name=select`, vp: { width: 390, height: 844 }, embed: false, touch: true },
      { label: "isolated-320", url: `${docsServer.origin}/embed/?name=select`, vp: { width: 320, height: 844 }, embed: false, touch: true },
      { label: "isolated-1280", url: `${docsServer.origin}/embed/?name=select`, vp: { width: 1280, height: 900 }, embed: false, touch: false },
      { label: "desktop-full-1280", url: `${docsServer.origin}/docs/select`, vp: { width: 1280, height: 900 }, embed: true, touch: false },
    ]) {
      const ctx = await browser.newContext({ viewport: c.vp, hasTouch: c.touch, isMobile: c.touch });
      try {
        const page = await ctx.newPage();
        await page.goto(c.url, { waitUntil: "domcontentloaded" });
        if (c.embed) {
          await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
        } else {
          await page.locator(SELECTORS.selectTrigger).first().waitFor({ state: "visible", timeout: 10000 });
        }
        const scope = c.embed ? await getMainEmbedFrame(page) : page.mainFrame();
        const trig = scope.locator(SELECTORS.selectTrigger).first();
        if (c.touch) {
          await trig.tap();
        } else {
          await trig.click();
        }
        const content = scope.locator(SELECTORS.selectContentOpen).first();
        await content.waitFor({ state: "visible", timeout: 4000 });
        const weekly = content.locator(SELECTORS.selectItem).filter({ hasText: "Weekly" }).first();
        if (c.touch) {
          await weekly.tap();
        } else {
          await weekly.click();
        }
        await content.waitFor({ state: "hidden", timeout: 4000 });
        assert.equal((await trig.innerText()).trim(), "Weekly", `${c.label}: expected Weekly`);
        assert.equal(
          (await scope.locator("p.embed-status").first().innerText()).trim(),
          "Leave room for work; review the week together.",
          `${c.label}: caption mismatch`,
        );
      } finally {
        await ctx.close();
      }
    }
  });

  test("Menubar closing Edit wrapper passes pointer events through to reopened File -> Save", async () => {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await ctx.newPage();
      await page.goto(`${docsServer.origin}/embed/?name=menubar`, { waitUntil: "domcontentloaded" });
      await page.locator(SELECTORS.menubarTrigger).first().waitFor({ state: "visible", timeout: 10000 });
      const fileBtn = page.locator(SELECTORS.menubarTrigger).filter({ hasText: "File" }).first();
      const content = page.locator(SELECTORS.menubarContentOpen).first();

      await fileBtn.click();
      await content.waitFor({ state: "visible", timeout: 4000 });
      await page.keyboard.press("ArrowRight");
      await page.waitForTimeout(80);
      await page.keyboard.press("Escape");
      await content.waitFor({ state: "hidden", timeout: 4000 });

      await fileBtn.click();
      await content.waitFor({ state: "visible", timeout: 4000 });
      const saveInfo = await page.evaluate(() => {
        const item = [...document.querySelectorAll('[data-slot="menubar-item"]')].find((el) =>
          el.textContent?.includes("Save"),
        );
        if (!item) return { found: false };
        const r = item.getBoundingClientRect();
        const cx = r.left + r.width / 2;
        const cy = r.top + r.height / 2;
        const hit = document.elementFromPoint(cx, cy);
        return {
          found: true,
          cx,
          cy,
          hitInsideItem: Boolean(hit && (hit === item || item.contains(hit))),
          hitTag: hit?.tagName?.toLowerCase() ?? null,
          hitPopover: hit?.getAttribute?.("popover") ?? null,
        };
      });
      assert.equal(saveInfo.found, true, "Save item must exist in reopened File menu");
      assert.equal(
        saveInfo.hitInsideItem,
        true,
        `Save item must not be occluded by closing Edit wrapper (hit=${saveInfo.hitTag}, popover=${saveInfo.hitPopover})`,
      );
      await page.mouse.click(saveInfo.cx, saveInfo.cy);
      await content.waitFor({ state: "hidden", timeout: 4000 });
      const status = (await page.locator("output").first().innerText()).trim();
      assert.match(status, /Save/, `Expected output status to mention Save, got "${status}"`);
    } finally {
      await ctx.close();
    }
  });
});
