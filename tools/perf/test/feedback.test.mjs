// The five extension selectors share one live, form-backed example.
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { workflowFixture } from "./workflow-fixture.mjs";

const field = "#feedback-hex";
const palette = '[data-slot="color-swatch-picker"]';
const sample = '[data-slot="color-swatch"]';
const contrast = '[data-slot="color-contrast"]';
const rating = '[data-slot="rating"]';

async function checkFocus(item) {
  assert.ok(await item.evaluate((node) => {
    const css = getComputedStyle(node);
    return node.matches(":focus-visible") && css.outlineStyle !== "none" && parseFloat(css.outlineWidth) >= 2;
  }), "keyboard focus needs a visible outline on the item itself");
}

async function colors(banner) {
  return banner.evaluate((el) => [getComputedStyle(el).backgroundColor, getComputedStyle(el).color]);
}

describe("Feedback", () => {
  const { run, show, audit, checkTouchTargets, scope } = workflowFixture("feedback", rating);

  test("color-swatch-picker follows keyboard focus and synchronizes the hex value and preview", (t) =>
    run(t, async (page) => {
      const choices = page.getByRole("radiogroup", { name: "Banner presets" });
      const option = (name) => choices.getByRole("radio", { name });
      assert.equal(await choices.getByRole("radio").count(), 5);
      assert.equal(await option("Harbor").getAttribute("aria-checked"), "true");
      assert.equal(await choices.getByRole("img").count(), 0);
      await page.locator(field).press("Shift+Tab");
      await checkFocus(option("Harbor"));
      for (const [key, name, hex] of [
        ["ArrowRight", "Fern", "#20654a"], ["End", "Mist", "#cadfe4"],
        ["ArrowRight", "Harbor", "#265d83"], ["ArrowLeft", "Mist", "#cadfe4"],
        ["Home", "Harbor", "#265d83"],
      ]) {
        await page.keyboard.press(key);
        await choices.getByRole("radio", { name, checked: true }).waitFor();
        await checkFocus(option(name));
        assert.equal(await page.locator(field).inputValue(), hex);
        const swatches = page.locator(`${palette} [aria-checked="true"] ${sample}, [data-slot="color-field"] ${sample}`);
        const paint = await swatches.evaluateAll((nodes) => nodes.map((el) => getComputedStyle(el).backgroundColor));
        const [bg] = await colors(page.getByTestId("feedback-banner"));
        assert.deepEqual(paint, [bg, bg]);
      }
      await page.keyboard.press("Tab");
      assert.ok(await page.locator(`${field}:focus`).isVisible());
      await audit(page);
    }));

  test("color-field preserves drafts and color-contrast compares full precision before display", (t) =>
    run(t, async (page) => {
      const input = page.getByRole("textbox", { name: "Banner hex", exact: true });
      const banner = page.getByTestId("feedback-banner");
      const preview = page.locator(`[data-slot="color-field"] ${sample}`);
      for (const [hex, level, ratio, bg, fg] of [
        ["#70787c", "normal", "4.50:1", "rgb(112, 120, 124)", "rgb(255, 255, 255)"],
        ["#70787D", "large-only", "4.49:1", "rgb(112, 120, 125)", "rgb(0, 0, 0)"],
        ["#fff", "below", "1.00:1", "rgb(255, 255, 255)", "rgb(0, 0, 0)"],
      ]) {
        await input.fill(hex);
        const reading = page.locator(`${contrast}[data-level="${level}"] [data-part="ratio"]`);
        await reading.filter({ hasText: ratio }).waitFor();
        assert.equal(await reading.textContent(), ratio);
        assert.equal(await input.inputValue(), hex);
        assert.deepEqual(await colors(banner), [bg, fg]);
        assert.equal(await preview.evaluate((el) => getComputedStyle(el).backgroundColor), bg);
        assert.equal(await page.locator(`${palette} [aria-checked="true"]`).count(), 0);
      }
      const last = await colors(banner);
      for (const text of ["", "#12", "#12345678", " #fff", "var(--v-text)", "#x; color:red"]) {
        await input.fill(text);
        await input.press("Tab");
        await page.locator(`${field}[aria-invalid="true"]:invalid`).waitFor();
        assert.equal(await input.inputValue(), text);
        assert.equal(await preview.count(), 0);
        assert.deepEqual(await colors(banner), last);
      }
      await page.getByRole("button", { name: "Restore color" }).press("Enter");
      await page.locator(`${field}:valid:not([aria-invalid="true"])`).waitFor();
      assert.ok(await input.evaluate((el) => el.matches(":focus-visible")));
      assert.equal(await input.inputValue(), "#ffffff");
      assert.ok(await preview.isVisible());
    }));

  test("rating supports keyboard selection, form values, receipt, edit and controlled clear", (t) =>
    run(t, async (page) => {
      const group = page.getByRole("radiogroup", { name: "How was your pickup?" });
      const form = page.getByRole("form", { name: "Pickup survey" });
      const submitted = () => form.evaluate((node) => new FormData(node).getAll("pickup"));
      const submit = page.getByTestId("feedback-submit");
      assert.ok(await submit.isDisabled());
      assert.deepEqual(await submitted(), []);
      await page.locator(field).press("Tab");
      await checkFocus(group.getByRole("radio", { name: "1 star" }));
      for (const [key, score] of [["Space", 1], ["ArrowRight", 2], ["End", 5], ["Home", 1], ["ArrowLeft", 5], ["ArrowUp", 4]]) {
        await page.keyboard.press(key);
        const star = group.getByRole("radio", { name: score === 1 ? "1 star" : `${score} stars`, checked: true });
        await star.waitFor();
        await checkFocus(star);
        assert.deepEqual(await submitted(), [String(score)]);
        assert.equal(await group.locator("[data-filled]").count(), score);
        assert.equal(await group.locator('[data-slot="radio-group-indicator"]:visible').count(), 0);
      }
      await page.keyboard.press("Tab");
      assert.ok(await submit.evaluate((el) => document.activeElement === el));
      await page.keyboard.press("Enter");
      await page.locator(`${rating}[data-readonly="true"]`).waitFor();
      assert.equal(await group.count(), 0);
      assert.ok(await page.getByText("4 out of 5 stars").isVisible());
      assert.deepEqual(await submitted(), []);
      await page.getByRole("button", { name: "Edit response" }).click();
      await group.getByRole("radio", { name: "4 stars", checked: true }).waitFor();
      await page.getByRole("button", { name: "Clear rating" }).press("Space");
      await page.getByText("Not rated", { exact: true }).waitFor();
      await checkFocus(group.getByRole("radio", { name: "1 star" }));
      assert.equal(await group.getByRole("radio", { checked: true }).count(), 0);
      assert.deepEqual(await submitted(), []);
      assert.ok(await submit.isDisabled());
    }));

  test("a partial hex edit and selected rating survive live scope changes and tab switches", (t) =>
    run(t, async (page) => {
      await page.getByRole("radio", { name: "Saffron" }).click();
      const star = page.getByRole("radio", { name: "3 stars" });
      await star.click();
      const input = page.locator(field);
      await input.fill("#f2");
      await page.locator(`${field}[aria-invalid="true"]`).waitFor();
      const original = await input.elementHandle();
      await input.evaluate((el) => el.setSelectionRange(1, 3, "backward"));
      for (const [control, ready] of [
        ["wf-theme-tide", '[data-testid="wf-theme-scope"][data-theme="tide"]'],
        ["wf-mode-dark", '[data-testid="wf-theme-scope"][data-mode="dark"]'],
        ["wf-density-compact", '[data-testid="wf-theme-scope"][data-density="compact"]'],
        ["wf-motion-reduced", '[data-testid="wf-theme-scope"][data-motion-policy="reduced"]'],
        ["wf-surface-scope-cut", '[data-testid="wf-tab-feedback"][data-surface-cut="true"]'],
      ]) {
        // Trigger the control without moving the user's caret to the toolbar.
        await page.getByTestId(control).evaluate((el) => el.click());
        await page.locator(ready).waitFor();
        assert.deepEqual(await input.evaluate((el, before) => [
          el === before, el === document.activeElement, el.value,
          el.selectionStart, el.selectionEnd, el.selectionDirection,
        ], original), [true, true, "#f2", 1, 3, "backward"]);
        assert.equal(await star.getAttribute("aria-checked"), "true");
        assert.deepEqual(await colors(page.getByTestId("feedback-banner")), ["rgb(243, 189, 73)", "rgb(0, 0, 0)"]);
      }
      await audit(page);
      await page.getByTestId("wf-tab-resources").click();
      await page.getByTestId("resources").waitFor();
      await page.getByTestId("wf-tab-feedback").click();
      await star.waitFor();
      assert.equal(await input.inputValue(), "#f2");
      assert.equal(await star.getAttribute("aria-checked"), "true");
      await show(page);
      assert.equal(await input.inputValue(), "#265d83");
      assert.equal(await star.getAttribute("aria-checked"), "false");
    }));

  test("forced colors keep the swatches distinct and both groups visibly focusable", (t) =>
    run(t, async (page) => {
      await page.emulateMedia({ forcedColors: "active" });
      const swatches = page.locator(`${palette} ${sample}`);
      const fills = await swatches.evaluateAll((nodes) => nodes.map((el) => getComputedStyle(el).backgroundColor));
      assert.equal(new Set(fills).size, 5);
      await page.locator(field).press("Shift+Tab");
      await checkFocus(page.getByRole("radio", { name: "Harbor" }));
      await page.keyboard.press("Tab");
      await checkFocus(page.locator(field));
      await page.keyboard.press("Tab");
      await checkFocus(page.getByRole("radio", { name: "1 star" }));
      await page.keyboard.press("Space");
      await page.getByRole("radio", { name: "1 star", checked: true }).waitFor();
      assert.ok(await page.getByText("1 out of 5 stars", { exact: true }).isVisible());
    }));

  for (const width of [390, 320]) {
    test(`feedback responds to touch at ${width}px without clipping or motion`, (t) =>
      run(t, async (page) => {
        if (width === 320) await page.getByTestId("wf-mode-dark").tap();
        await page.locator(palette).getByText("Berry", { exact: true }).tap();
        assert.equal(await page.locator(field).inputValue(), "#9b325e");
        await page.getByRole("radio", { name: "5 stars" }).tap();
        await page.getByRole("radio", { name: "5 stars", checked: true }).waitFor();
        await checkTouchTargets(page, 13);
        const stars = page.locator(`${rating} [role="radio"]`);
        const rows = await stars.evaluateAll((nodes) => nodes.map((el) => el.getBoundingClientRect().y));
        assert.equal(new Set(rows).size, 1, "all five stars should fit side by side");
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth), 0);
        assert.equal(await page.locator(scope).evaluate((el) => el.scrollWidth - el.clientWidth), 0);
        assert.ok(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches));
        assert.ok(await page.locator(`${scope} [role="radio"]`).evaluateAll((items) =>
          items.every((item) => item.getAnimations({ subtree: true }).every((animation) => animation.playState !== "running"))));
        await audit(page);
        await page.getByTestId("feedback-submit").tap();
        await page.getByText("Thank you for rating your pickup.").waitFor();
        await page.getByTestId("feedback-submit").tap();
        await page.getByRole("radio", { name: "5 stars", checked: true }).waitFor();
      }, width));
  }
});
