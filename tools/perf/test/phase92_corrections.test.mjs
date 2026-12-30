import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { SELECTORS, inspectFocusedInMenuViewport, assertItemVisibleInMenuViewport } from "./menu-viewport.mjs";
import { resolveDocsBundle } from "../bundle_provenance.mjs";
import { dispatchCheckedClick, getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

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

describe("Phase 9.2 docs regressions", () => {
  let docsServer, browser;

  before(async () => {
    const bundle = resolveDocsBundle();
    if (!bundle) return;
    docsServer = await serveDir(bundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await docsServer?.close();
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

  test("Menubar closing Edit wrapper passes pointer events through to reopened File -> Save", async (t) => {
    if (!docsServer) return t.skip("DOCS_PUBLIC_DIR unset");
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
