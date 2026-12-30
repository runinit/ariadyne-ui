// Run with DOCS_REQUIRED=1 against a built docs host and embed bundle.
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { workflowFixture } from "./workflow-fixture.mjs";

const diff = '[data-slot="code-comparison"]';
const calendar = '[data-slot="activity-calendar"]';
const border = '[data-slot="border-beam"]';
const board = '[data-slot="circuit-board"]';
const filter = (page) => page.getByRole("button", { name: "Changes only" });
const trace = (page) => page.getByRole("button", { name: "Trace release" });

async function centerPanel(page) {
  await page.locator(border).evaluate((el) => {
    el.scrollIntoView({ block: "center", behavior: "instant" });
    // Let the visibility observer deliver the new intersection before requesting a pulse.
    return new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
  });
}

async function resting(page) {
  await page.locator(`${border}[data-replay], ${board}[data-replay]`).first().waitFor({ state: "detached", timeout: 3000 });
  assert.deepEqual(await page.locator(border).evaluate((el) => [
    el.querySelectorAll('[data-part="beam"], [data-part="pulse"]').length,
    el.getAnimations({ subtree: true }).filter((a) => /^v-(border|circuit)-/.test(a.animationName)).length,
  ]), [0, 0]);
}

describe("Releases", () => {
  const { run, show, audit, checkTouchTargets, scope } = workflowFixture("releases", diff);

  test("code-comparison filters with the keyboard and preserves selection when the release reverses", (t) =>
    run(t, async (page) => {
      const review = page.getByRole("button", { name: "Review rollback" });
      const rows = page.locator(`${diff} tbody tr`);
      const changes = () => rows.evaluateAll((items) => items.map((row) => [
        row.dataset.change, row.cells[0].textContent, row.cells[1].textContent, row.querySelector("code").textContent,
      ]));
      assert.equal(await rows.count(), 8);
      await review.press("Tab");
      assert.ok(await filter(page).evaluate((el) => el.matches(":focus-visible")));
      await page.keyboard.press("Space");
      await page.locator(`${diff} button[aria-pressed="true"]`).waitFor();
      assert.deepEqual(await changes(), [
        ["removed", "2", "", "cache_seconds = 60"],
        ["added", "", "2", "cache_seconds = 300"],
        ["added", "", "3", "stale_if_error = 30"],
      ]);
      await review.click();
      await page.locator(`${diff} [role="status"]`).filter({ hasText: "1 added · 2 removed" }).waitFor();
      assert.deepEqual(await changes(), [
        ["removed", "2", "", "cache_seconds = 300"],
        ["removed", "3", "", "stale_if_error = 30"],
        ["added", "", "2", "cache_seconds = 60"],
      ]);
      assert.deepEqual(await page.locator(`${scope} [data-slot="annotated-text"]`).allTextContents(), ["1.8.0", "1.7.2"]);
      await page.getByRole("list", { name: "Outputs from Release 1.7.2" }).waitFor();
      await filter(page).press("Enter");
      await page.locator(`${diff} tr[data-change="unchanged"]`).first().waitFor();
      assert.equal(await rows.count(), 8);
      await audit(page);
    }));

  test("activity-calendar exposes exact dates and counts and retains keyboard focus across themes", (t) =>
    run(t, async (page) => {
      const region = page.getByRole("region", { name: "Successful builds" });
      assert.equal(await region.locator("td[data-count]").count(), 28);
      assert.equal(await region.locator("caption strong").textContent(), "Successful builds · 69 total");
      assert.equal(await region.getByRole("cell", { name: "2026-06-24, 8" }).getAttribute("data-level"), "4");
      assert.equal(await region.locator('[data-date="2026-06-28"]').textContent(), "0");
      await filter(page).press("Enter");
      await page.keyboard.press("Tab");
      const original = await region.elementHandle();
      for (const setting of ["wf-mode-dark", "wf-theme-tide", "wf-density-compact"]) {
        await page.getByTestId(setting).evaluate((el) => el.click());
        await page.locator(`[data-testid="${setting}"][aria-pressed="true"]`).waitFor();
        assert.ok(await region.evaluate((el, before) => el === before && el.matches(":focus-visible"), original));
        assert.equal(await filter(page).getAttribute("aria-pressed"), "true");
      }
      await checkTouchTargets(page, 3);
      await audit(page);
      await page.emulateMedia({ forcedColors: "active" });
      const annotation = page.locator(`${scope} [data-variant="circle"]`);
      assert.equal(await annotation.evaluate((el) => getComputedStyle(el).textDecorationLine), "underline");
      assert.equal(await region.getByRole("cell", { name: "2026-06-24, 8" }).textContent(), "8");
    }));

  test("border-beam and circuit-board replay once, preserve focus and stop when their panel hides", (t) =>
    run(t, async (page) => {
      await centerPanel(page);
      await resting(page);
      const button = trace(page);
      const original = await button.elementHandle();
      assert.deepEqual(await page.locator(`${board} [data-part="input"]`).allTextContents(), ["Tests", "Site bundle"]);
      assert.deepEqual(await page.locator(`${board} [data-part="output"]`).allTextContents(), ["Registry", "Preview"]);
      for (const key of [1, 2]) {
        await button.press("Enter");
        await page.locator(`${border}[data-replay="${key}"] ${board}[data-replay="${key}"]`).waitFor();
        const names = await page.locator(border).evaluate((el) => el.getAnimations({ subtree: true })
          .filter((a) => a.playState === "running").map((a) => a.animationName));
        for (const name of ["v-border-lap", "v-circuit-forward", "v-circuit-hub"]) {
          assert.ok(names.includes(name), `missing ${name} from ${names}`);
        }
        const beam = page.locator(`${border} [data-part="beam"]`);
        assert.deepEqual(await beam.evaluate((el) => [el.getAttribute("aria-hidden"), getComputedStyle(el).pointerEvents]), ["true", "none"]);
        assert.ok(await button.evaluate((el, before) => el === before && el.matches(":focus-visible"), original));
        if (key === 1) await resting(page);
      }
      await page.getByTestId("wf-tab-resources").evaluate((el) => el.click());
      await page.locator(scope).waitFor({ state: "hidden" });
      await resting(page);
      await page.getByTestId("wf-tab-releases").click();
      await centerPanel(page);
      await page.getByText(/Registry and Preview receive the same build/).waitFor();
      await resting(page);
    }));

  test("scoped reduced motion and global motion off consume release traces without deferred work", (t) =>
    run(t, async (page) => {
      await page.getByTestId("wf-motion-reduced").click();
      await page.locator('[data-testid="wf-theme-scope"][data-motion="off"]').waitFor();
      await centerPanel(page);
      await trace(page).click();
      await page.getByText(/Registry and Preview receive the same build/).waitFor();
      await resting(page);
      await page.getByTestId("wf-motion-inherit").evaluate((el) => el.click());
      await centerPanel(page);
      await resting(page);
      await page.evaluate(() => localStorage.setItem("v-motion", JSON.stringify({ v: 3, mode: "off" })));
      await show(page);
      await centerPanel(page);
      await trace(page).click();
      await page.getByText(/Registry and Preview receive the same build/).waitFor();
      await resting(page);
    }));

  for (const width of [390, 320]) {
    test(`annotated-text, comparisons and routing stay readable by touch with reduced motion at ${width}px`, (t) =>
      run(t, async (page) => {
        await checkTouchTargets(page, 3);
        await filter(page).tap();
        await page.locator(`${diff} button[aria-pressed="true"]`).waitFor();
        await trace(page).tap();
        await page.getByText(/Registry and Preview receive the same build/).waitFor();
        await resting(page);
        assert.ok(await page.locator(`${scope} [data-slot="annotated-text"]`).evaluateAll((items) =>
          items.length === 2 && items.every((el) => el.tagName === "EM" && el.getBoundingClientRect().width > 0)));
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0);
        for (const selector of [scope, diff, board, calendar]) {
          assert.equal(await page.locator(selector).evaluate((el) => el.scrollWidth - el.clientWidth), 0, selector);
        }
        assert.equal(await page.locator(`${calendar} td[data-count]`).count(), 28);
        await audit(page);
      }, width));
  }
});
