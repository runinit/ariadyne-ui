import assert from "node:assert/strict";
import { after, before, describe, test } from "node:test";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { SELECTORS, inspectFocusedInMenuViewport, assertItemVisibleInMenuViewport } from "./menu-viewport.mjs";
import { resolveRequiredGalleryBundle } from "./gallery-fixture.mjs";

describe("Phase 9.2 gallery regressions", () => {
  let galleryServer, browser;

  before(async () => {
    galleryServer = await serveDir(resolveRequiredGalleryBundle().dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await galleryServer?.close();
  });

  test("Accordion follows content changes when reduced motion changes while open", async (t) => {
    const context = await browser.newContext({ reducedMotion: "no-preference" });
    t.after(() => context.close());
    const page = await context.newPage();
    await page.goto(`${galleryServer.origin}/?only=accordion`);
    const item = page.locator("#acc-faq-two");
    const trigger = item.locator('[data-slot="accordion-trigger"]');
    const body = item.locator('[data-slot="accordion-content"]');
    await trigger.click();
    await page.waitForFunction(() => document.querySelector('#acc-faq-two [data-slot="accordion-trigger"]')?.getAttribute("aria-expanded") === "true");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.waitForFunction(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
    await body.locator('[data-disclosure-inner]').evaluate((inner) => {
      const extra = document.createElement("div");
      extra.id = "dynamic-content";
      extra.style.height = "80px";
      inner.appendChild(extra);
    });
    await page.waitForFunction(() => {
      const body = document.querySelector('#acc-faq-two [data-slot="accordion-content"]');
      const inner = body?.querySelector('[data-disclosure-inner]');
      return inner && body.getBoundingClientRect().height >= inner.getBoundingClientRect().height - 1;
    });
    await trigger.click();
    await page.waitForFunction(() => {
      const body = document.querySelector('#acc-faq-two [data-slot="accordion-content"]');
      return body && body.getBoundingClientRect().height <= 1 && body.hasAttribute("inert");
    });
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await trigger.click();
    await page.waitForFunction(() => {
      const body = document.querySelector('#acc-faq-two [data-slot="accordion-content"]');
      return body && body.getBoundingClientRect().height > 1 && !body.hasAttribute("inert");
    });
  });

  for (const [group, preceding, selected, next] of [
    ["radio-group", "rhythm-daily", "focus-make", "focus-rest"],
    ["toggle-group", "tone-balanced", "shape-clover", "shape-seed"],
  ]) {
    test(`${group}: Tab returns to the selected item after a child click`, async (t) => {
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

  test("Menu keyboard visibility: gallery DropdownMenu submenu and Menubar keep items visible at 390x220", async (t) => {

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
});
