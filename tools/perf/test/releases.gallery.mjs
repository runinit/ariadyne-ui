// GALLERY_PUBLIC_DIR=... node --test tools/perf/test/releases.gallery.mjs
import assert from "node:assert/strict";
import { gallery } from "./gallery-fixture.mjs";

gallery("accordion", async (page) => {
  const first = page.locator('#acc-default-one [data-slot="accordion-trigger"]');
  const second = page.locator('#acc-default-two [data-slot="accordion-trigger"]');
  await second.evaluate(el => {
    el.dataset.disabled = "false";
    const nested = document.createElement("div");
    nested.dataset.slot = "accordion";
    nested.innerHTML = '<button data-slot="accordion-trigger">Nested</button>';
    el.closest("#acc-default-two").before(nested);
  });
  await first.press("ArrowDown");
  assert.equal(await second.evaluate(el => el === document.activeElement), true);
  await page.keyboard.press("ArrowDown");
  assert.equal(await first.evaluate(el => el === document.activeElement), true);
  await second.evaluate(el => el.dataset.disabled = "true");
  await page.keyboard.press("End");
  assert.equal(await first.evaluate(el => el === document.activeElement), true);
}, "Accordion skips nested and disabled triggers and honors data-disabled=false");

gallery("activity-calendar", async (page) => {
  await page.setViewportSize({ width: 320, height: 844 });
  const archive = page.getByRole("region", { name: "Archive updates" });
  await archive.waitFor();
  assert.equal(await archive.getByRole("cell").count(), 189);
  assert.equal(await archive.locator("td[data-date]").count(), 181);
  assert.ok(await archive.evaluate((el) => el.scrollWidth > el.clientWidth));
  await archive.press("ArrowRight");
  await page.waitForFunction(() => document.activeElement?.scrollLeft > 0);
  assert.ok(await archive.evaluate((el) => el.matches(":focus-visible")));
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0);
  assert.equal(await page.getByRole("region", { name: "Field notes" }).getAttribute("tabindex"), null);
});

gallery("activity-feed", async (page) => {
  await page.getByRole("button", { name: "Show 2 more" }).click();
  await page.locator('[data-activity-entry="draft"]:focus').waitFor();
  const brief = page.locator('[data-activity-entry="brief"]');
  const undo = page.locator("#undo-brief");
  await undo.click();
  await brief.waitFor({ state: "detached" });
  assert.equal(await page.locator("[data-leaving]").count(), 0);

  await page.locator("#btn-reset").click();
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.locator('[data-slot="activity-feed"]:not([data-motion-quiet])').waitFor();
  const leaving = page.locator('[data-activity-entry="brief"][data-leaving][data-moving][inert][aria-hidden="true"]');
  await undo.click();
  await leaving.evaluate(() => document.querySelector("#btn-reset").click());
  await page.locator('[data-activity-entry="brief"]:not([data-leaving], [data-moving])').waitFor();
  assert.equal(await brief.count(), 1);
  await undo.click();
  await leaving.waitFor({ state: "attached" });
  await brief.waitFor({ state: "detached" });
  assert.equal(await page.locator("ol [data-activity-entry]").count(), 4);

  // A new first entry after Clear gives the first day a new group key.
  await page.locator("#btn-clear").click();
  await page.getByText("No activity yet").waitFor();
  await page.locator("#btn-prepend").click();
  const groups = page.locator(".v-activity-feed__group");
  await page.locator(".v-activity-feed__group[data-leaving][data-moving]").waitFor({ state: "attached" });
  await page.locator("[data-leaving]").first().waitFor({ state: "detached" });
  assert.deepEqual(await groups.allTextContents(), ["8 September", "7 September"]);
}, "Activity Feed focuses revealed entries, reverses a removal and retires old group labels");

gallery("animated-icon", async (page) => {
  const control = page.locator("#btn-custom");
  const icon = control.locator('[data-slot="animated-icon"]');
  const loader = page.locator("#btn-loader-active [data-animated]");
  await control.evaluate(el => el.click());
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await loader.waitFor();
  assert.equal(await icon.getAttribute("data-animated"), null);

  await control.evaluate(el => el.setAttribute("data-flow", "off"));
  await control.hover();
  assert.equal(await icon.getAttribute("data-animated"), null);
  await control.evaluate(el => el.removeAttribute("data-flow"));
  await control.locator("[data-animated]").waitFor();
  await page.mouse.move(0, 0);
  await control.locator("[data-animated]").waitFor({ state: "detached" });

  await page.emulateMedia({ reducedMotion: "reduce" });
  await loader.waitFor({ state: "detached" });
  await control.focus();
  assert.equal(await icon.getAttribute("data-animated"), null);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await control.locator("[data-animated]").waitFor();
  await control.press("Enter");
  await control.locator('[data-icon-replay="1"]').waitFor();
}, "AnimatedIcon resumes focus without replaying a quiet click");

gallery("annotated-text", async (page) => {
  await page.setViewportSize({ width: 320, height: 844 });
  const wrapped = page.locator("#annotated-text-multiline");
  assert.ok(await wrapped.evaluate((el) => el.getClientRects().length > 1));
  assert.deepEqual(await page.locator("em[data-variant]").evaluateAll((marks) => marks.map((el) => el.dataset.variant)),
    ["underline", "circle", "brackets", "underline"]);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0);
});

gallery("border-beam", async (page) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  const input = page.getByRole("textbox", { name: "Review note" });
  await input.fill("Keep my draft");
  const original = await input.elementHandle();
  const button = page.getByRole("button", { name: "Replay border" });
  for (const key of [1, 2]) {
    // Trigger a replay without moving focus out of the editable child.
    await button.evaluate((el) => el.click());
    await page.locator(`[data-slot="border-beam"][data-replay="${key}"] [data-part="beam"]`).waitFor();
    assert.deepEqual(await input.evaluate((el, before) =>
      [el === before, document.activeElement === el, el.value], original), [true, true, "Keep my draft"]);
  }
  await page.locator('[data-part="beam"]').waitFor({ state: "detached", timeout: 3000 });
});

gallery("calendar", async (page) => {
  const calendar = page.locator('[data-slot="calendar"]').first();
  await calendar.evaluate(el => {
    const child = document.createElement("span");
    child.id = "custom-date";
    el.append(child);
  });
  await page.addStyleTag({ content: `
    @layer cojeev-states {
      #custom-date, #custom-date::before, #custom-date::after {
        animation-duration: 2s; animation-iteration-count: 3;
        transition-duration: 1s; scroll-behavior: smooth;
      }
    }
  ` });
  for (const reducedMotion of ["no-preference", "reduce"]) {
    await page.emulateMedia({ reducedMotion });
    const actual = await page.locator("#custom-date").evaluate(el =>
      [null, "::before", "::after"].map(pseudo => {
        const style = getComputedStyle(el, pseudo);
        return [style.animationDuration, style.animationIterationCount, style.transitionDuration, style.scrollBehavior];
      }));
    const expected = reducedMotion === "reduce" ? ["0s", "1", "0s", "auto"] : ["2s", "3", "1s", "smooth"];
    for (const values of actual) assert.deepEqual(values, expected);
  }
}, "Reduced motion covers custom Calendar children and both pseudo-elements");

gallery("calendar", async (page) => {
  const grid = page.locator("#cal-main");
  await grid.locator('[data-date="2026-09-19"]').focus();
  for (const [key, date] of [["ArrowRight", "2026-09-21"], ["PageDown", "2026-10-21"], ["PageUp", "2026-09-21"]]) {
    await page.keyboard.press(key);
    await grid.locator(`[data-date="${date}"][tabindex="0"]:focus`).waitFor();
    assert.equal(await grid.locator('[data-date][tabindex="0"]').count(), 1);
  }
}, "Calendar moves one tab stop past disabled days and across months");

gallery("command", async (page) => {
  const input = page.locator('#cmd-main [data-slot="command-input"]');
  await page.locator("#cmd-delete").evaluate((deletion) => {
    document.querySelector("#cmd-new-note").before(document.querySelector("#cmd-reading-list"));
    document.querySelector("#cmd-settings").before(deletion);
  });
  await input.press("Home");
  await page.locator('#cmd-reading-list[aria-selected="true"]').waitFor();
  await input.press("End");
  await page.locator('#cmd-settings[aria-selected="true"]').waitFor();
  assert.equal(await page.locator("#cmd-archive").getAttribute("aria-disabled"), "true");
}, "Command Home and End follow reordered enabled items");

gallery("combobox", async (page) => {
  const input = page.locator('#combo-main [data-slot="combobox-input"]');
  await input.click();
  const option = '[data-slot="combobox-item"]';
  await page.locator(`${option}[data-value="archive"]`).evaluate((archive) => {
    archive.before(archive.parentElement.querySelector('[data-value="notes"]'));
  });
  await input.press("Home");
  await page.locator(`${option}[data-value="ideas"][aria-selected="true"]`).waitFor();
  await input.press("End");
  await page.locator(`${option}[data-value="notes"][aria-selected="true"]`).waitFor();
  assert.equal(await page.locator("#combo-status").innerText(), "Selected collection: none");
}, "Combobox Home and End follow reordered enabled items");

gallery("select", async (page) => {
  await page.locator("#sel-main").press("ArrowDown");
  const options = page.locator('select[name="rhythm"] option');
  await options.nth(4).waitFor({ state: "attached" });
  await page.locator('[role="option"]:focus').evaluate((daily) => {
    daily.before(daily.nextElementSibling);
  });
  await page.locator('select[name="rhythm"] option[value="weekly"]:first-child').waitFor({ state: "attached" });
  assert.deepEqual(await options.evaluateAll(nodes => nodes.map(node => node.value)),
    ["weekly", "daily", "monthly", "quarterly", "off"]);
  await page.keyboard.press("Home");
  assert.equal(await page.locator('[role="option"]:focus').innerText(), "Weekly");
  await page.keyboard.press("Enter");
  await page.locator("#sel-main:focus").waitFor();
  assert.equal(await page.locator('select[name="rhythm"]').inputValue(), "weekly");
}, "Select mirrors a live group reorder into the named form field");

gallery("select", async (page) => {
  const trigger = page.locator("#sel-main");
  await trigger.press("ArrowDown");
  const focused = page.locator('[role="option"]:focus');
  assert.equal(await focused.innerText(), "Daily");
  await page.keyboard.press("w");
  assert.equal(await focused.innerText(), "Weekly");
  await page.keyboard.press("ArrowDown");
  assert.equal(await focused.innerText(), "Quarterly");
  await page.keyboard.press("d");
  assert.equal(await focused.innerText(), "Daily");
  await page.keyboard.press("Escape");
  await page.locator("#sel-main:focus").waitFor();
}, "Select typeahead follows arrows and skips disabled options");

gallery("select", async (page) => {
  const trigger = page.locator("#sel-main");
  const focused = page.locator('[role="option"]:focus');
  await trigger.press("ArrowDown");
  assert.equal(await focused.innerText(), "Daily");
  await page.evaluate(() => {
    const compare = Node.prototype.compareDocumentPosition;
    window.optionComparisons = 0;
    Node.prototype.compareDocumentPosition = function (other) {
      if (this.getAttribute?.("role") === "option") window.optionComparisons++;
      return compare.call(this, other);
    };
  });
  await page.keyboard.press("Shift");
  await page.keyboard.press("Control+x");
  assert.equal(await focused.innerText(), "Daily");
  assert.equal(await page.evaluate(() => window.optionComparisons), 0);
  await page.keyboard.press("ArrowDown");
  assert.equal(await focused.innerText(), "Weekly");
  await page.keyboard.press("Control+Space");
  await page.locator("#sel-main:focus").waitFor();
  assert.match(await trigger.innerText(), /Weekly/);
}, "Select skips option sorting on ignored keys and still accepts modified Space");

gallery("toggle-group", async (page) => {
  const bold = page.locator("#fmt-bold");
  const italic = page.locator("#fmt-italic");
  await bold.press("ArrowRight");
  assert.equal(await italic.evaluate(el => el === document.activeElement), true);
  assert.equal(await italic.getAttribute("aria-pressed"), "false");
  await page.keyboard.press("Enter");
  await page.locator("#fmt-italic[aria-pressed=true]").waitFor();
  assert.equal(await bold.getAttribute("aria-pressed"), "true");
  await bold.click();
  await page.locator("#fmt-bold[aria-pressed=false]").waitFor();
  assert.equal(await italic.getAttribute("aria-pressed"), "true");
}, "Multiple toggles keep independent selections as focus moves");

gallery("code-comparison", async (page) => {
  const buttons = page.getByRole("button", { name: "Changes only" });
  await buttons.first().waitFor();
  assert.deepEqual(await buttons.evaluateAll((items) => items.map((el) => el.disabled)), [false, true, true, true]);
  await buttons.first().press("Space");
  await page.getByRole("button", { name: "Changes only", pressed: true }).waitFor();
  assert.equal(await page.getByRole("region", { name: "Unchanged" }).locator("tbody tr").count(), 1);
});

gallery("circuit-board", async (page) => {
  const button = page.getByRole("button", { name: "Replay signal" });
  await button.press("Enter");
  assert.equal(await page.locator('[data-slot="circuit-board"][data-replay]').count(), 0);
  const single = page.getByRole("group", { name: "Scheduled delivery" });
  assert.equal(await single.locator('[data-part="input"]').count(), 0);
  assert.equal(await single.locator('[data-part="output"]').count(), 2);
  assert.equal(await page.getByRole("group", { name: "Weather readings" }).locator('[data-part="input"]').count(), 3);
});

gallery("context-menu", async (page) => {
  await page.locator("#ctx-trigger").press("Shift+F10");
  const share = page.locator("#ctx-sub-trigger");
  await share.press("ArrowRight");
  await page.getByRole("menuitem", { name: "Copy link" }).and(page.locator(":focus")).waitFor();
  await page.keyboard.press("Escape");
  await page.locator("#ctx-sub-trigger:focus").waitFor();
}, "Context Menu focuses the first submenu item and returns to the trigger");

gallery("menubar", async (page) => {
  const trigger = page.locator("#trigger-file");
  for (const [key, target] of [
    [null, "#content-file"], ["ArrowDown", "#item-new"], ["ArrowUp", "#item-delete"],
  ]) {
    if (key) await trigger.press(key);
    else await trigger.click();
    await page.locator(target + ":focus").waitFor();
    await page.keyboard.press("Escape");
    await page.locator("#trigger-file:focus").waitFor();
  }
}, "Menubar puts focus on the panel, first item or last item according to the opening action");

gallery("dropdown-menu", async (page) => {
  await page.locator("#open").click();
  const item = page.locator("#item-duplicate");
  const changes = await item.evaluate(async el => {
    const changes = [];
    const observer = new MutationObserver(records => changes.push(...records.map(r => r.oldValue)));
    observer.observe(el, { attributes: true, attributeOldValue: true, attributeFilter: ["style"] });
    el.dataset.morph = "none";
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    observer.disconnect();
    return changes.filter(value => value?.includes("transition-property"));
  });
  assert.deepEqual(changes, []);
  const outline = item.locator("svg.v-morph");
  await item.evaluate(el => {
    el.style.setProperty("transition-property", "color", "important");
    el.dataset.morph = "fill";
  });
  await outline.waitFor({ state: "attached" });
  assert.deepEqual(await item.evaluate(el => [
    el.style.transitionProperty, el.style.getPropertyPriority("transition-property"),
  ]), ["color", "important"]);
  await item.evaluate(el => delete el.dataset.morph);
  await outline.waitFor({ state: "detached" });
  await item.evaluate(el => {
    el.dataset.sw = "3";
    el.dataset.morph = "stroke";
  });
  await outline.locator('path[data-morph-body][stroke-width="3"]').waitFor({ state: "attached" });
  await item.evaluate(el => el.dataset.morph = "fill");
  await outline.locator("path[data-morph-body]:not([stroke])").waitFor({ state: "attached" });
  await item.evaluate(el => {
    el.style.overflowY = "auto";
    el.dataset.morph = "stroke";
  });
  await outline.waitFor({ state: "detached" });
}, "Inactive menu items leave transitions alone and still accept explicit morph changes");

gallery("dropdown-menu", async (page) => {
  await page.setViewportSize({ width: 900, height: 800 });
  const trigger = page.locator("#open");
  await trigger.waitFor();
  // The modal lock makes the body the absolute trigger's containing block.
  await page.addStyleTag({ content: `
    body { margin-top: 80px !important; height: 1800px; }
    #open { position: absolute; left: 250px; top: 70px; }
  ` });
  for (const side of ["bottom", "top"]) {
    await trigger.evaluate((button, side) => {
      if (side === "top") Object.assign(button.style, { top: "610px", width: "192px" });
      document.addEventListener("focusin", function record(event) {
        const menu = event.target;
        if (!menu.matches('[data-slot="dropdown-menu-content"]')) return;
        document.removeEventListener("focusin", record, true);
        const panel = menu.getBoundingClientRect(), anchor = button.getBoundingClientRect();
        const gap = side === "bottom" ? panel.top - anchor.bottom : anchor.top - panel.bottom;
        const width = getComputedStyle(menu).getPropertyValue("--radix-dropdown-menu-trigger-width");
        menu.dataset.atFocus = JSON.stringify({ gap, width: parseFloat(width), trigger: anchor.width });
      }, true);
    }, side);
    await trigger.click();
    const menu = page.locator('[data-slot="dropdown-menu-content"][data-at-focus]');
    const atFocus = JSON.parse(await menu.getAttribute("data-at-focus"));
    assert.equal(await menu.getAttribute("data-side"), side);
    assert.ok(Math.abs(atFocus.gap - 6) < 1, JSON.stringify(atFocus));
    assert.equal(atFocus.width, atFocus.trigger);
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "detached" });
    assert.equal(await trigger.evaluate(el => el === document.activeElement), true);
  }
}, "Dropdown Menu accounts for scroll lock before focus and remeasures on a flipped reopen");

gallery("popover", async (page) => {
  await page.setViewportSize({ width: 660, height: 500 });
  const trigger = page.locator("#side-top");
  await trigger.evaluate(el => {
    Object.assign(el.style, { position: "fixed", left: "310px", top: "400px", width: "150px" });
    document.addEventListener("beforetoggle", event => {
      const wrapper = event.target;
      wrapper.dataset.seed = wrapper.style.getPropertyValue("--radix-popper-anchor-width");
      Object.assign(el.style, { top: "20px", width: "180px" });
    }, { once: true, capture: true });
  });
  await trigger.click();
  const panel = page.locator('[data-slot="popover-content"][data-side="bottom"]');
  await panel.waitFor();
  const { seed, width, gap } = await panel.evaluate(el => {
    const wrapper = el.closest("[popover]");
    const anchor = document.querySelector("#side-top").getBoundingClientRect();
    return {
      seed: wrapper.dataset.seed,
      width: wrapper.style.getPropertyValue("--radix-popper-anchor-width"),
      gap: el.getBoundingClientRect().top - anchor.bottom,
    };
  });
  assert.equal(seed, "150px");
  assert.equal(width, "180px");
  assert.ok(Math.abs(gap - 10) < 1);
}, "Popover remeasures a moved anchor and flips after preparing top placement");

gallery("popover&fixture=live-position", async (page) => {
  const trigger = page.locator("#open");
  await trigger.waitFor();
  await page.evaluate(() => { document.body.style.paddingTop = "260px"; });
  await trigger.click();
  const move = page.locator("#move");
  await move.focus();
  await move.evaluate((button) => {
    const wrapper = button.closest("[popover]");
    wrapper.addEventListener("beforetoggle", () => { wrapper.dataset.toggled = "true"; });
  });
  for (const above of [true, false]) {
    await page.keyboard.press("Enter");
    await page.waitForFunction((above) => {
      const anchor = document.querySelector("#open").getBoundingClientRect();
      const panel = document.querySelector('[data-slot="popover-content"]').getBoundingClientRect();
      const gap = above ? anchor.top - panel.bottom : panel.top - anchor.bottom;
      return Math.abs(gap - (above ? 18 : 6)) < 2;
    }, above);
    assert.equal(await move.evaluate((button) =>
      button === document.activeElement && !button.closest("[popover]").dataset.toggled), true);
  }
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => document.activeElement === document.querySelector("#open"));
}, "changing an open Popover's side and offset preserves focus and the top layer");

gallery("data-table", async (page) => {
  const table = page.locator("#data-table-demo");
  await table.waitFor();
  const allBtn = table.getByRole("button", { name: "All 6" });
  const readyBtn = table.getByRole("button", { name: "Ready 3" });
  const emptyBtn = table.getByRole("button", { name: "Empty 0" });
  const rows = table.locator("tbody tr[data-row-id]");
  const status = table.locator('[role="status"].v-meta');

  assert.equal(await allBtn.getAttribute("aria-pressed"), "true");
  assert.equal(await rows.count(), 3);
  assert.equal(await status.innerText(), "1\u20133 of 6 records");
  assert.equal(await table.locator('[data-slot="pagination"]').getAttribute("data-pages"), "2");

  await readyBtn.click();
  assert.equal(await readyBtn.getAttribute("aria-pressed"), "true");
  assert.equal(await allBtn.getAttribute("aria-pressed"), "false");
  assert.equal(await rows.count(), 3);
  assert.equal(await status.innerText(), "1\u20133 of 3 records \u00b7 6 total");

  await emptyBtn.click();
  await table.locator('[data-slot="data-table-empty"]').waitFor();
  assert.equal(await status.innerText(), "0 records \u00b7 6 total");

  await table.getByRole("button", { name: "Clear filters" }).click();
  assert.equal(await allBtn.getAttribute("aria-pressed"), "true");
  assert.equal(await rows.count(), 3);
  assert.equal(await status.innerText(), "1\u20133 of 6 records");

  const row01 = table.locator('tbody tr[data-row-id="01"]');
  await row01.getByRole("button", { name: "Pin Morning notes" }).click();
  assert.equal(await page.locator("#dt-pinned").innerText(), "Pinned: 1");
  assert.equal(await page.locator("#dt-selected").innerText(), "Selected: none");

  await row01.locator("td").first().click();
  assert.equal(await page.locator("#dt-selected").innerText(), "Selected: Morning notes");
}, "DataTable filters, recovers via Clear filters, and separates row clicks from Pin actions");
