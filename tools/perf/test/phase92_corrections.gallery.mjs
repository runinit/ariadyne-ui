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

  for (const [name, pause] of [["pigment-field", "#pigment-pause"], ["portal-field", "#pf-pause"]]) {
    test(`${name} redraws on demand while paused and stops after unmount`, async (t) => {
      const page = await browser.newPage({ reducedMotion: "no-preference" });
      t.after(() => page.close());
      const errors = [];
      page.on("pageerror", error => errors.push(error.message));
      await page.goto(galleryServer.origin);
      const filter = page.locator("#gallery-filter");
      await filter.fill(name);
      await page.locator(`#${name} canvas`).evaluate(canvas => {
        const prototype = WebGL2RenderingContext.prototype;
        const draw = prototype.drawArrays;
        window.fieldDraws = 0;
        prototype.drawArrays = function (...args) {
          if (this.canvas === canvas) window.fieldDraws++;
          return draw.apply(this, args);
        };
      });
      const afterFrames = () => page.evaluate(async () => {
        for (let i = 0; i < 5; i++) await new Promise(resolve => requestAnimationFrame(resolve));
        return window.fieldDraws;
      });
      await page.waitForFunction(() => window.fieldDraws >= 3);
      await page.locator(pause).click();
      const paused = await afterFrames();
      assert.equal(await afterFrames(), paused);
      await page.getByText("Warm", { exact: true }).click();
      await page.waitForFunction(count => window.fieldDraws > count, paused);
      const repainted = await afterFrames();
      assert.equal(await afterFrames(), repainted);
      await page.locator(pause).click();
      await page.waitForFunction(count => window.fieldDraws >= count + 3, repainted);
      await page.locator(`#${name} canvas`).evaluate(canvas => {
        window.contextLoss = canvas.getContext("webgl2").getExtension("WEBGL_lose_context");
        window.contextLoss.loseContext();
      });
      await page.locator(`#${name} [data-renderer="lost"]`).waitFor();
      const lost = await afterFrames();
      assert.equal(await afterFrames(), lost);
      await page.evaluate(() => window.contextLoss.restoreContext());
      await page.locator(`#${name} [data-renderer="webgl"]`).waitFor();
      await page.waitForFunction(count => window.fieldDraws >= count + 3, lost);

      await filter.fill("accordion");
      await page.locator(`#${name} canvas`).waitFor({ state: "detached" });
      const removed = await page.evaluate(() => window.fieldDraws);
      assert.equal(await afterFrames(), removed);
      assert.deepEqual(errors, []);
    });
  }

  test("Combobox exposes names for default and composed inputs", async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=combobox`);
    for (const [id, name] of [
      ["combo-main", "Choose a collection"],
      ["combo-preset", "Saved collection"],
      ["combo-grouped", "Grouped collections"],
    ]) {
      const input = page.locator(`#${id} [role="combobox"]`);
      await input.waitFor({ state: "visible" });
      assert.match(await input.ariaSnapshot(), new RegExp(`combobox "${name}"`));
    }
  });

  test("organism composition releases the correct parts and retains keyed item state", async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=organism-composition`);
    const variants = {
      profile: ["surface", "cover", "avatar", "badge", "identity", "stats", "primary", "secondary", "save"],
      "side-panel": ["surface", "identity", "cover", "badge", "task-0", "task-1", "task-2", "progress", "secondary"],
      dock: ["surface", "identity", "avatar", "tool-0", "tool-1", "tool-2", "caption"],
      chat: ["surface", "avatar", "identity", "save", "badge", "thread", "composer", "caption"],
      focus: ["surface", "identity", "cover", "stats", "progress", "badge", "primary", "secondary", "caption"],
      invite: ["surface", "cover", "identity", "stats", "participants", "caption", "primary", "secondary"],
      dashboard: ["surface", "identity", "cover", "badge", "task-0", "task-1", "task-2", "progress", "secondary"],
    };
    for (const [kind, expected] of Object.entries(variants)) {
      await page.locator(`#kind-${kind}`).click();
      await page.waitForFunction(({ kind, expected }) => {
        const root = document.querySelector(`[data-slot="organism-composition"][data-kind="${kind}"]`);
        const parts = [...(root?.querySelectorAll("[data-assembly-part]") ?? [])];
        const ids = new Set(parts.map((part) => part.dataset.assemblyPart));
        return parts.length === expected.length && expected.every((id) => ids.has(id)) &&
          parts.every((part) => part.dataset.assemblyReleased === "true" &&
            part.hasAttribute("inert") === ["surface", "cover"].includes(part.dataset.assemblyPart));
      }, { kind, expected });
    }
    await page.locator("#kind-dock").click();
    const tool = page.locator('[data-assembly-part="tool-1"]');
    await tool.click();
    assert.equal(await tool.getAttribute("aria-pressed"), "true");
    assert.equal(await page.locator('[data-assembly-part="tool-0"]').getAttribute("aria-pressed"), "false");
    await page.locator("#toggle-particles").click();
    assert.equal(await tool.getAttribute("aria-pressed"), "true");
    await page.locator("#kind-side-panel").click();
    const task = page.locator('[data-assembly-part="task-1"]');
    await task.click();
    assert.equal(await task.getAttribute("aria-pressed"), "true");
    await page.locator("#toggle-particles").click();
    assert.equal(await task.getAttribute("aria-pressed"), "true");
    assert.equal(await page.locator('[data-assembly-part="task-2"]').getAttribute("aria-pressed"), "false");
  });

  for (const [component, triggerSelector] of [
    ["accordion", '#acc-faq-two [data-slot="accordion-trigger"]'],
    ["collapsible", "#default-trigger"],
  ]) {
    test(`${component} follows content and motion changes while open`, async (t) => {
      const page = await browser.newPage({ reducedMotion: "no-preference" });
      t.after(() => page.close());
      await page.goto(`${galleryServer.origin}/?only=${component}`);
      const trigger = page.locator(triggerSelector);
      await trigger.click();
      const id = await trigger.getAttribute("aria-controls");
      const fits = () => page.waitForFunction((id) => {
        const body = document.getElementById(id);
        const inner = body?.querySelector("[data-disclosure-inner]");
        return inner && !body.inert && !body.hasAttribute("aria-hidden") &&
          Math.abs(body.getBoundingClientRect().height - inner.getBoundingClientRect().height) <= 1;
      }, id);
      for (const reducedMotion of ["reduce", "no-preference"]) {
        await page.emulateMedia({ reducedMotion });
        await page.waitForFunction(({ id, quiet }) => {
          const root = document.getElementById(id)?.closest('[data-slot="accordion"],[data-slot="collapsible"]');
          return root?.hasAttribute("data-motion-quiet") === quiet;
        }, { id, quiet: reducedMotion === "reduce" });
        await page.evaluate((id) => {
          const extra = document.createElement("div");
          extra.style.height = "80px";
          document.getElementById(id).querySelector("[data-disclosure-inner]").appendChild(extra);
        }, id);
        await fits();
      }
      for (const reducedMotion of ["no-preference", "reduce"]) {
        await page.emulateMedia({ reducedMotion });
        await trigger.click();
        await page.waitForFunction((id) => {
          const body = document.getElementById(id);
          return body.inert && body.getAttribute("aria-hidden") === "true" && body.getBoundingClientRect().height <= 1;
        }, id);
        await trigger.click();
        await fits();
      }
      await page.emulateMedia({ reducedMotion: "no-preference" });
      await page.evaluate((id) => {
        const old = document.getElementById(id).querySelector("[data-disclosure-inner]");
        const replacement = old.cloneNode(true);
        replacement.style.height = "220px";
        old.replaceWith(replacement);
      }, id);
      await fits();
      await page.evaluate((id) => {
        document.getElementById(id).querySelector("[data-disclosure-inner]").style.height = "260px";
      }, id);
      await fits();
    });
  }

  test("AnimatedIcon follows live motion preferences and keeps its SVG through toggles", async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=animated-icon`);
    const loader = page.locator('#btn-loader-active [data-slot="animated-icon"]');
    const svg = await loader.locator('svg[data-slot="icon"]').elementHandle();
    assert.equal(await loader.getAttribute("data-animated"), null);
    for (const reducedMotion of ["no-preference", "reduce", "no-preference"]) {
      await page.emulateMedia({ reducedMotion });
      await page.waitForFunction((running) =>
        document.querySelector('#btn-loader-active [data-slot="animated-icon"]')?.hasAttribute("data-animated") === running,
      reducedMotion === "no-preference");
      assert.ok(await svg.evaluate((node) => node.isConnected && node.getAttribute("aria-hidden") === "true"));
    }
    await page.locator('#btn-custom [data-icon-treatment="duotone"] [data-icon-accent]').first().waitFor({ state: "attached" });
    await page.locator("#chev-toggle").click();
    await page.locator('#chev-toggle [data-open="true"] svg[data-slot="icon"]').waitFor();
  });

  test("Button reuses its outline on state changes and keeps focus through retuning", async (t) => {
    const page = await browser.newPage();
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=button`);
    const button = page.locator("button").first();
    await button.locator("svg.v-morph").waitFor();
    const result = await button.evaluate(async (el) => {
      const settle = () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const outline = () => el.querySelector("svg.v-morph");
      el.focus();
      await settle();
      const original = outline();
      el.setAttribute("aria-pressed", "true");
      await settle();
      const pressed = outline();
      el.setAttribute("data-reach", "42");
      await settle();
      const tuned = outline();
      el.removeAttribute("aria-pressed");
      await settle();
      return {
        reused: original === pressed && tuned === outline(),
        retuned: pressed !== tuned && !!tuned?.querySelector("path[d]"),
        focused: document.activeElement === el,
        outlines: el.querySelectorAll("svg.v-morph").length,
      };
    });
    assert.deepEqual(result, { reused: true, retuned: true, focused: true, outlines: 1 });
  });

  test("motion overrides reach skeleton, spinner and chart descendants", async (t) => {
    const page = await browser.newPage({ reducedMotion: "no-preference" });
    t.after(() => page.close());
    for (const [specimen, selectors] of [
      ["skeleton", ["#fx-shimmer .v-skel__sheen"]],
      ["spinner", [".v-pulse .seed"]],
      ["chart", [".v-ring circle", ".v-bars > i"]],
    ]) {
      await page.goto(`${galleryServer.origin}/?only=${specimen}`);
      if (specimen === "chart") {
        await page.getByRole("combobox", { name: "Sample data" }).click();
        await page.getByRole("option", { name: "Compact" }).click();
      }
      for (const selector of selectors) await page.locator(selector).first().waitFor({ state: "attached" });
      for (const [reducedMotion, flow, expected] of [
        ["reduce", "on", "paused"], ["no-preference", "off", "paused"], ["no-preference", "on", "running"],
      ]) {
        await page.emulateMedia({ reducedMotion });
        const states = await page.evaluate(({ flow, selectors }) => {
          document.documentElement.dataset.flow = flow;
          return selectors.map(selector => getComputedStyle(document.querySelector(selector)).animationPlayState);
        }, { flow, selectors });
        assert.deepEqual(states, selectors.map(() => expected), `${specimen} ${reducedMotion} flow=${flow}`);
      }
    }
  });

  test("Bloom spinners settle and resume together while a paused spinner stays still", async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=spinner`);
    const paths = page.locator('[data-slot="spinner"] path.seed');
    await paths.first().waitFor();
    const rest = await paths.evaluateAll((nodes) => nodes.map((n) => n.getAttribute("d")));
    assert.equal(rest.length, 3);
    for (const reducedMotion of ["no-preference", "reduce", "no-preference"]) {
      await page.emulateMedia({ reducedMotion });
      await page.waitForFunction(({ rest, moving }) => {
        const paths = document.querySelectorAll('[data-slot="spinner"] path.seed');
        return rest.every((d, i) => (paths[i].getAttribute("d") !== d) === (moving && i < 2));
      }, { rest, moving: reducedMotion === "no-preference" });
    }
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

  test("tabs: arrow navigation follows live order and skips nested tablists", async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=tabs`);
    const list = page.getByRole("tablist", { name: "Default views" });
    const overview = list.getByRole("tab", { name: "Overview" });
    const activity = list.getByRole("tab", { name: "Activity" });
    const settings = list.getByRole("tab", { name: "Settings" });
    await activity.evaluate(tab => tab.insertAdjacentHTML("beforebegin", `
      <div><div role="tablist" data-slot="tabs-list">
        <button role="tab" data-slot="tabs-trigger">Nested</button>
      </div></div>`));
    await overview.press("ArrowRight");
    assert.ok(await activity.evaluate(tab => tab === document.activeElement));
    assert.equal(await activity.getAttribute("aria-selected"), "true");
    await list.evaluate(root => {
      const [, activity, settings] = root.querySelectorAll(':scope > [role="tab"]');
      activity.before(settings);
    });
    await overview.press("ArrowRight");
    assert.ok(await settings.evaluate(tab => tab === document.activeElement));
    assert.equal(await settings.getAttribute("aria-selected"), "true");
    assert.equal(await overview.getAttribute("aria-selected"), "false");
  });

  test("toggle-group: roving focus can be enabled and disabled after mount", async (t) => {
    const page = await browser.newPage();
    t.after(() => page.close());
    await page.goto(`${galleryServer.origin}/?only=toggle-group&fixture=live-roving`);
    // The second group focuses its root synchronously in its public mount callback.
    await page.locator("#shape-daisy:focus").waitFor({ timeout: 3000 });
    const toggle = page.locator("#toggle-roving");
    const group = await page.locator("#tone-group").elementHandle();
    await toggle.click();
    await page.locator('#tone-group[tabindex="0"]').waitFor();
    await page.keyboard.press("Tab");
    await page.locator("#tone-balanced:focus").waitFor({ timeout: 3000 });
    await page.keyboard.press("ArrowRight");
    await page.locator("#tone-warm:focus").waitFor({ timeout: 3000 });
    await toggle.click();
    await page.locator("#tone-group:not([tabindex])").waitFor();
    await page.keyboard.press("Tab");
    await page.locator("#tone-balanced:focus").waitFor({ timeout: 3000 });
    await page.keyboard.press("Tab");
    await page.locator("#tone-warm:focus").waitFor({ timeout: 3000 });
    assert.ok(await group.evaluate((node) => node.isConnected), "group should stay mounted");
  });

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
