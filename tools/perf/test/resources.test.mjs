// Docs-backed scenarios shared by the resources, component and block selectors.
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { workflowFixture } from "./workflow-fixture.mjs";

const key = "ariadyne-preset:resources";
const workspace = '[data-slot="records-workspace"]';
const inspector = '[data-slot="capacity-inspector"]';
const meter = '[data-slot="meter"]';
const search = "#resource-search";
const limit = "#resource-limit";
const bulk = "#resource-bulk-bar";
const header = "#resource-select-visible";
const promote = `${bulk} [data-part="select-all-matching"]`;
const reset = `${bulk} [data-action-id="reset"]`;
const view = "#resource-view";
const filters = '[data-slot="applied-filters"]';
const removeQuery = `${filters} [data-filter-id="query"]`;
const removeFull = `${filters} [data-filter-id="full"]`;

async function assertView(page, id, query, records) {
  await page.locator(`${view} option[value="${id}"]:checked`).waitFor({ state: "attached" });
  assert.equal(await page.locator(view).inputValue(), id);
  assert.equal(await page.locator(search).inputValue(), query);
  assert.deepEqual(await page.locator(`${workspace} [data-record-id]`).evaluateAll((rows) =>
    rows.map((el) => el.dataset.recordId)), records);
}

describe("Resources", () => {
  const { run, show, audit, checkTouchTargets, scope } =
    workflowFixture("resources", `${workspace} ${inspector} ${meter}`);

  test("applied-filters removes a single criterion or clears all and leaves the draft mounted", (t) =>
    run(t, async (page) => {
      const picker = page.locator(view);
      const draft = page.locator(limit);
      await draft.fill("123.");
      const original = await draft.elementHandle();
      await picker.press("End");
      await assertView(page, "full-ops", "Ops", ["platform"]);
      assert.ok(await page.getByText("Selection outside results", { exact: false }).isVisible());
      assert.ok(await page.getByRole("button", { name: "Remove Search: Ops" }).isVisible());
      await page.emulateMedia({ forcedColors: "active" });
      assert.ok(await picker.evaluate((el) => el.matches(":focus-visible") && getComputedStyle(el).appearance === "auto"));
      await page.locator(removeQuery).press("Delete");
      await assertView(page, "full", "", ["platform"]);
      await page.locator(`${removeFull}:focus`).waitFor();
      assert.ok(await page.locator(removeFull).evaluate((el) =>
        el.matches(":focus-visible") && parseFloat(getComputedStyle(el).outlineWidth) >= 2));
      await page.keyboard.press("Backspace");
      await page.locator(`${search}:focus`).waitFor();
      await assertView(page, "all", "", ["design", "media", "platform", "archive"]);
      await picker.selectOption("full-ops");
      await page.locator(removeFull).press("Space");
      await assertView(page, "ops", "Ops", ["design", "platform"]);
      await page.locator(`${removeQuery}:focus`).waitFor();
      await picker.selectOption("full-ops");
      await page.locator(`${filters} [data-part="clear-all"]`).press("Enter");
      await page.locator(`${search}:focus`).waitFor();
      assert.ok(await page.locator(filters).isHidden());
      await assertView(page, "all", "", ["design", "media", "platform", "archive"]);
      assert.ok(await draft.evaluate((el, old) => el === old, original));
      assert.equal(await draft.inputValue(), "123.");
      assert.ok(await page.getByTestId("save-limit").isDisabled());
    }));

  test("saved-view-picker saves, replaces and forgets custom filters only in this session", (t) =>
    run(t, async (page) => {
      const picker = page.locator(view);
      const save = page.getByTestId("resource-save-view");
      assert.ok(await save.isDisabled());
      await picker.selectOption("full");
      await page.locator(search).fill("Plat");
      await assertView(page, "", "Plat", ["platform"]);
      await save.click();
      await assertView(page, "mine", "Plat", ["platform"]);
      await picker.selectOption("ops");
      await assertView(page, "ops", "Ops", ["design", "platform"]);
      await page.getByTestId("wf-tab-feedback").click();
      await page.getByTestId("wf-tab-resources").click();
      await picker.selectOption("mine");
      await assertView(page, "mine", "Plat", ["platform"]);
      assert.ok(await page.locator(removeFull).isVisible());
      await page.locator(removeFull).click();
      await page.locator(search).fill("Café");
      await assertView(page, "", "Café", ["archive"]);
      assert.equal(await save.textContent(), "Replace My view");
      await save.click();
      await picker.selectOption("all");
      await picker.selectOption("mine");
      await assertView(page, "mine", "Café", ["archive"]);
      assert.equal(await page.locator(removeFull).count(), 0);
      await save.click();
      await assertView(page, "", "Café", ["archive"]);
      assert.equal(await picker.locator('[value="mine"]').count(), 0);
      await save.click();
      await assertView(page, "mine", "Café", ["archive"]);
      await page.locator('[data-preset="ledger"]').click();
      await page.locator(`${scope}[data-density="compact"]`).waitFor();
      await page.getByTestId("wf-mode-dark").click();
      await page.locator(`${scope}[data-mode="dark"]`).waitFor();
      await assertView(page, "mine", "Café", ["archive"]);
      await audit(page);
      await show(page);
      await page.locator(`${scope}[data-density="compact"]`).waitFor();
      await assertView(page, "all", "", ["design", "media", "platform", "archive"]);
      assert.equal(await picker.locator('[value="mine"]').count(), 0);
    }));

  test("saved-view-picker uses committed capacity and distinguishes a filtered list from an empty source", (t) =>
    run(t, async (page) => {
      await page.locator(view).selectOption("full");
      await page.locator('[data-record-id="platform"]').click();
      await page.locator(limit).fill("95");
      await assertView(page, "full", "", ["platform"]);
      await page.getByTestId("save-limit").click();
      await page.getByText("No matching records", { exact: false }).waitFor();
      await assertView(page, "full", "", []);
      assert.equal(await page.locator(inspector).getAttribute("aria-label"), "Platform Ops");
      assert.equal(await page.locator(limit).inputValue(), "95");
      await page.locator(removeFull).click();
      await page.locator('[data-record-id="platform"][aria-current="true"]').waitFor();
      assert.equal(await page.locator(meter).getAttribute("aria-valuetext"), "80 of 95 GB");
    }));

  test("holding Enter cannot undo a save or remove the next filter", (t) =>
    run(t, async (page) => {
      const save = page.getByTestId("resource-save-view");
      await page.locator(search).fill("Plat");
      await save.focus();
      await page.keyboard.down("Enter");
      await assertView(page, "mine", "Plat", ["platform"]);
      await page.keyboard.down("Enter");
      await page.keyboard.up("Enter");
      assert.equal(await save.textContent(), "Forget My view");
      await page.locator(view).selectOption("full-ops");
      await page.locator(removeQuery).focus();
      await page.keyboard.down("Enter");
      await page.locator(`${removeFull}:focus`).waitFor();
      await page.keyboard.down("Enter");
      await page.keyboard.up("Enter");
      await assertView(page, "full", "", ["platform"]);
    }));

  test("search-highlight and records-workspace filter, activate and recover by keyboard", (t) =>
    run(t, async (page) => {
      const input = page.locator(search);
      await input.fill("oPS");
      const marks = page.locator(`${workspace} [data-slot="search-highlight"] mark`);
      await marks.first().waitFor();
      assert.deepEqual(await marks.allTextContents(), ["Ops", "Ops"]);
      await input.press("Tab");
      assert.equal(await page.locator(":focus").textContent(), "Clear search");
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      assert.equal(await page.locator(":focus").getAttribute("data-record-id"), "platform");
      assert.ok(await page.locator('[data-record-id="platform"]:focus-visible').isVisible());
      await page.keyboard.press("Enter");
      await page.locator(`${inspector}[data-state="full"]`).waitFor();
      assert.equal(await page.locator('[aria-current="true"][data-record-id]').getAttribute("data-record-id"), "platform");
      await input.fill("[.*");
      await page.getByText("No matching records", { exact: false }).waitFor();
      assert.equal(await page.locator("[data-record-id]").count(), 0);
      assert.equal(await page.locator(inspector).getAttribute("aria-label"), "Platform Ops");
      await input.press("Tab");
      await page.keyboard.press("Space");
      await page.locator('[data-record-id="archive"]').waitFor();
      assert.equal(await input.inputValue(), "");
      assert.ok(await input.evaluate((el) => el === document.activeElement));
      await input.fill("fé");
      await marks.first().waitFor();
      assert.deepEqual(await marks.allTextContents(), ["fé"]);
      await audit(page);
    }));

  test("meter and capacity-inspector preserve per-team drafts and commit only valid limits", (t) =>
    run(t, async (page) => {
      const draft = page.locator(limit);
      const apply = page.getByTestId("save-limit");
      const reading = page.getByRole("meter", { name: "Storage used" });
      assert.equal(await reading.getAttribute("aria-valuetext"), "72 of 100 GB");
      for (const value of ["", "71", "72.", "1001"]) {
        await draft.fill(value);
        await page.locator(`${limit}[aria-invalid="true"]`).waitFor();
        assert.ok(await apply.isDisabled());
        assert.equal(await reading.getAttribute("max"), "100");
      }
      await page.locator('[data-record-id="media"]').click();
      await page.locator(`${meter}[max="200"]`).waitFor();
      assert.equal(await draft.inputValue(), "200");
      await page.locator('[data-record-id="design"]').click();
      await page.locator(`${meter}[max="100"]`).waitFor();
      assert.equal(await draft.inputValue(), "1001");
      await draft.fill("120");
      await apply.press("Enter");
      await page.locator(`${meter}[max="120"]`).waitFor();
      assert.equal(await reading.getAttribute("aria-valuetext"), "72 of 120 GB");
      assert.ok(await page.getByText("48 GB available").isVisible());
      assert.ok(await page.getByText("Limit applied to Design Ops.").isVisible());
    }));

  test("resources preserve editor identity and selection through scoped presets and live themes", (t) =>
    run(t, async (page) => {
      const outer = page.getByTestId("wf-theme-scope");
      const inner = page.locator(scope);
      await page.evaluate(() => localStorage.setItem("ariadyne-preset:billing", "quiet"));
      await page.locator(search).fill("Ops");
      await page.locator('[data-record-id="platform"]').click();
      await page.locator(`${inspector}[data-state="full"]`).waitFor();
      const draft = page.locator(limit);
      await draft.fill("123.");
      const original = await draft.elementHandle();
      assert.ok(original);
      await draft.evaluate((el) => el.setSelectionRange(1, 3, "backward"));
      // Trigger the actual callbacks without transferring focus to the controls.
      for (const [selector, ready] of [
        ['[data-preset="ledger"]', `${scope}[data-density="compact"] [data-surface-corners="square"]`],
        ['[data-testid="wf-theme-tide"]', `${scope}[data-theme="tide"]`],
        ['[data-testid="wf-mode-dark"]', `${scope}[data-mode="dark"]`],
        ['[data-testid="wf-surface-scope-cut"]', '[data-testid="wf-tab-resources"][data-surface-cut="true"]'],
      ]) {
        await page.locator(selector).evaluate((el) => el.click());
        await page.locator(ready).first().waitFor();
        const state = await draft.evaluate((el, before) => [
          el === before, el === document.activeElement, el.value,
          el.selectionStart, el.selectionEnd, el.selectionDirection,
        ], original);
        assert.deepEqual(state, [true, true, "123.", 1, 3, "backward"]);
        assert.equal(await page.locator(search).inputValue(), "Ops");
        assert.equal(await page.locator(inspector).getAttribute("aria-label"), "Platform Ops");
      }
      assert.equal(await outer.getAttribute("data-density"), "standard");
      assert.equal(await inner.getAttribute("data-density"), "compact");
      const surface = page.locator(`[data-slot="input-surface"]:has(> ${limit})`);
      assert.equal(await surface.getAttribute("data-surface-corners"), "square");
      assert.equal(await draft.evaluate((el) => getComputedStyle(el).borderTopLeftRadius), "0px");
      const active = page.locator('[data-record-id="platform"]');
      assert.equal(await active.evaluate((el) => getComputedStyle(el).borderTopLeftRadius), "0px");
      assert.equal(await page.evaluate((k) => localStorage.getItem(k), key), "ledger");
      await audit(page);
      await show(page);
      await page.locator(`${scope}[data-density="compact"]`).waitFor();
      assert.equal(await draft.inputValue(), "100");
      await page.locator('[data-preset="quiet"]').click();
      await page.locator(`${scope}[data-motion-policy="reduced"][data-density="standard"]`).waitFor();
      await page.locator('[data-preset="inherit"]').click();
      await page.locator(`${scope}[data-motion-policy="inherit"]`).waitFor();
      assert.equal(await page.evaluate((k) => localStorage.getItem(k), key), null);
      assert.equal(await page.evaluate(() => localStorage.getItem("ariadyne-preset:billing")), "quiet");
    }));

  test("resources tolerate missing, malformed and retired presets and blocked storage", (t) =>
    run(t, async (page) => {
      for (const id of [null, "bad id", "retired"]) {
        if (id !== null) {
          await page.evaluate(([k, v]) => localStorage.setItem(k, v), [key, id]);
          await show(page);
        }
        await page.locator('[data-preset="inherit"][aria-pressed="true"]').waitFor();
        assert.equal(await page.locator(scope).getAttribute("data-density"), "standard");
        assert.equal(await page.evaluate((k) => localStorage.getItem(k), key), id);
      }
      // Blocking just this key avoids affecting unrelated docs settings.
      await page.addInitScript((key) => {
        for (const method of ["getItem", "setItem", "removeItem"]) {
          const original = Storage.prototype[method];
          Storage.prototype[method] = function (k, ...args) {
            if (k === key) throw new DOMException("Storage denied", "SecurityError");
            return original.call(this, k, ...args);
          };
        }
      }, key);
      await show(page);
      await page.locator('[data-preset="ledger"]').click();
      await page.locator(`${scope}[data-density="compact"]`).waitFor();
      await page.locator('[data-preset="inherit"]').click();
      await page.locator(`${scope}[data-density="standard"]`).waitFor();
    }));

  test("bulk-action-bar resolves eligible allocations across pages without overwriting drafts", (t) =>
    run(t, async (page) => {
      const draft = page.locator(limit);
      await draft.fill("123.");
      const original = await draft.elementHandle();
      const bar = page.locator(bulk);
      await page.locator(header).press("Space");
      await bar.getByText("3 allocations selected · 1 locked skipped", { exact: true }).waitFor();
      await page.locator(promote).click();
      await page.locator("#resource-next").click();
      const locked = page.locator("#resource-select-audit");
      assert.ok(await locked.isDisabled());
      assert.equal(await locked.getAttribute("aria-checked"), "false");
      await page.locator("#resource-select-research").click();
      await bar.getByText(/4 of 5 matching allocations selected \(1 excluded\)/).waitFor();
      await bar.getByRole("button", { name: "+10 GB" }).click();
      await bar.locator('[data-part="confirm-bar"]').getByText(/4 of 5 matching allocations/).waitFor();
      for (const [selector, state] of [
        ['[data-preset="ledger"]', '[data-density="compact"]'],
        ['[data-testid="wf-theme-tide"]', '[data-theme="tide"]'],
        ['[data-preset="quiet"]', '[data-motion-policy="reduced"]'],
      ]) {
        await page.locator(selector).click();
        await page.locator(`${scope}${state}`).waitFor();
        assert.equal(await bar.getAttribute("data-state"), "confirming");
        assert.ok(await draft.evaluate((node, old) => node === old, original));
        assert.equal(await draft.inputValue(), "123.");
      }
      await bar.locator('[data-part="confirm-action"]').click();
      await page.locator(`${meter}[max="110"]`).waitFor();
      assert.equal(await draft.inputValue(), "123.");
      assert.equal(await page.locator("#resource-bulk-status").textContent(), "Increased limits for 4 allocations.");
      for (const [id, value] of [["archive", 60], ["research", 60], ["audit", 100]]) {
        await page.locator(`[data-allocation="${id}"]`).getByText(`${value} GB`).waitFor();
      }
      await page.locator("#resource-previous").click();
      await page.locator("#resource-select-design").click();
      await page.locator(reset).press("Enter");
      await page.locator(`${bulk} [data-part="cancel-confirm"]:focus`).waitFor();
      assert.equal(await page.locator(meter).getAttribute("max"), "110");
      await page.keyboard.press("Escape");
      await page.locator(`${reset}:focus`).waitFor();
      await page.keyboard.press("Escape");
      await page.locator(`${search}:focus`).waitFor();
      assert.ok(await bar.isHidden());
      await page.locator("#resource-select-design").click();
      await page.locator(reset).click();
      await bar.getByRole("button", { name: "Confirm Reset limits" }).click();
      await page.locator(`${meter}[max="100"]`).waitFor();
      assert.equal(await draft.inputValue(), "123.");
    }));

  test("bulk-action-bar retains explicit picks through search and revokes all matching on a saved view change", (t) =>
    run(t, async (page) => {
      await page.locator("#resource-select-design").click();
      await page.locator(search).fill("missing");
      await page.getByText("No allocations match the active filters.").waitFor();
      assert.ok(await page.locator(header).isDisabled());
      await page.locator(bulk).getByText("1 allocation selected (1 outside current view)").waitFor();
      await page.locator(view).selectOption("all");
      await page.locator('#resource-select-design[aria-checked="true"]').waitFor();
      await page.locator(header).click();
      await page.locator(promote).click();
      await page.locator(`${bulk}[data-scope="all-matching"]`).waitFor();
      await page.locator(view).selectOption("full");
      await page.locator(bulk).waitFor({ state: "hidden" });
      assert.deepEqual(await page.locator("[data-allocation]").evaluateAll((rows) =>
        rows.map((row) => row.dataset.allocation)), ["platform"]);
      await page.locator(header).click();
      await page.locator(bulk).getByRole("button", { name: "+10 GB" }).click();
      await page.getByText("No allocations match the active filters.").waitFor();
      assert.ok(await page.locator(bulk).isHidden());
    }));

  for (const width of [390, 320]) {
    test(`resources respond to touch at ${width}px with reduced motion`, (t) =>
      run(t, async (page) => {
        await page.locator(view).selectOption("full-ops");
        await assertView(page, "full-ops", "Ops", ["platform"]);
        assert.ok(await page.locator(view).evaluate((el) => el.offsetWidth >= 44 && el.offsetHeight >= 44));
        await checkTouchTargets(page, 10);
        await page.locator(removeQuery).tap();
        await assertView(page, "full", "", ["platform"]);
        await page.locator(search).fill("x".repeat(90));
        await page.locator(`${filters} [data-part="clear-all"]`).waitFor();
        assert.equal(await page.locator(scope).evaluate((el) => el.scrollWidth - el.clientWidth), 0);
        assert.ok(await page.locator(removeQuery).evaluate((el) => {
          const label = el.querySelector("span").getBoundingClientRect();
          const button = el.getBoundingClientRect();
          return label.top >= button.top && label.bottom <= button.bottom;
        }), "the wrapped search text must stay inside its button");
        await page.locator(`${filters} [data-part="clear-all"]`).tap();
        await page.locator(`${search}:focus`).waitFor();
        await page.locator(search).fill("ops");
        const clear = page.locator(`${workspace} [data-part="clear-search"]`);
        await clear.waitFor();
        await checkTouchTargets(page, 9);
        await clear.tap();
        await page.locator('[data-record-id="media"]').waitFor();
        await page.locator('[data-preset="ledger"]').tap();
        await page.locator(`${scope}[data-density="compact"]`).waitFor();
        const record = page.locator('[data-record-id="media"]');
        await record.tap();
        await page.locator(`${meter}[value="144"]`).waitFor();
        await page.locator(limit).fill("240");
        await page.getByTestId("save-limit").tap();
        await page.locator(`${meter}[max="240"]`).waitFor();
        assert.ok(await page.getByText("96 GB available").isVisible());
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth), 0);
        assert.equal(await page.locator(scope).evaluate((el) => el.scrollWidth - el.clientWidth), 0);
        await checkTouchTargets(page, 10);
        assert.ok(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches));
        assert.ok(await record.evaluate((el) => {
          const style = getComputedStyle(el);
          return [style.transitionDuration, style.animationDuration].every((times) =>
            times.split(",").every((duration) => parseFloat(duration) === 0));
        }), "reduced motion must disable record transitions and animations");
        await page.locator(header).tap();
        await page.locator(promote).waitFor();
        await checkTouchTargets(page, 16);
        await page.locator(promote).tap();
        await page.locator("#resource-next").tap();
        await page.locator(reset).tap();
        await page.locator(`${bulk} [data-part="cancel-confirm"]:focus`).waitFor();
        await checkTouchTargets(page, 14);
        for (const selector of [scope, ".wf-allocations", "#resource-allocations", bulk]) {
          assert.equal(await page.locator(selector).evaluate((el) => el.scrollWidth - el.clientWidth), 0, selector);
        }
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth), 0);
        await audit(page);
      }, width));
  }
});
