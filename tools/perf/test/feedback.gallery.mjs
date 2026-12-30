// GALLERY_PUBLIC_DIR=... node --test tools/perf/test/feedback.gallery.mjs
import assert from "node:assert/strict";
import { gallery } from "./gallery-fixture.mjs";

async function submission(form, expected) {
  assert.deepEqual(await form.evaluate((el) => [...new FormData(el)]), Object.entries(expected));
}

gallery("color-field", async (page) => {
  const form = page.locator("#color-form");
  const border = form.locator('[name="border"]');
  const accent = form.locator('[name="accent"]');
  const preview = '[data-slot="color-swatch"]';
  async function checkBorder(value, color) {
    const label = form.locator("label").filter({ has: page.locator('[name="border"]') });
    if (color) await label.locator(`${preview}[aria-label="${color}"]`).waitFor();
    else await border.and(page.locator('[aria-invalid="true"]')).waitFor();
    assert.equal(await border.inputValue(), value);
    assert.equal(await border.evaluate((el) => el.validity.valid), Boolean(color));
    assert.equal(await border.getAttribute("aria-invalid"), color ? null : "true");
    assert.equal(await label.locator(preview).count(), color ? 1 : 0);
    await submission(form, { accent: "#aBc", border: value, shadow: "" });
  }

  assert.equal(await accent.inputValue(), "#536Ad1");
  assert.ok(await form.locator('[name="ink"]').isDisabled());
  await accent.fill("#aBc");
  await form.locator(`${preview}[aria-label="#aabbcc"]`).waitFor();
  await checkBorder("#582", "#558822");
  await border.fill("#123456");
  await checkBorder("#123456", "#123456");
  await border.fill("#12");
  await checkBorder("#12", null);
  await form.evaluate((el) => {
    el.addEventListener("reset", (event) => event.preventDefault(), { once: true });
    el.reset();
  });
  await checkBorder("#12", null);
  await form.getByRole("button", { name: "Reset fields" }).click();
  await checkBorder("#582", "#558822");
  assert.equal(await accent.inputValue(), "#aBc");
});

function radio(group, name) {
  return group.getByRole("radio", { name, exact: true });
}

async function selected(group, name) {
  await group.getByRole("radio", { name, exact: true, checked: true }).waitFor();
  assert.equal(await group.getByRole("radio", { checked: true }).count(), 1);
}

gallery("color-swatch-picker", async (page) => {
  const form = page.locator("#swatch-form");
  const accent = page.locator("#swatch-controlled");
  const toggle = page.locator("#swatch-toggle");
  await selected(accent, "Ocean");
  assert.ok(await radio(accent, "Clay").isDisabled());
  await radio(accent, "Ocean").press("ArrowRight");
  await selected(accent, "Grove");
  assert.equal(await page.locator("#swatch-status").textContent(), "#367660");
  await submission(form, { accent: "#367660" });
  await toggle.click();
  await accent.locator('[role="radiogroup"][aria-disabled="true"]').waitFor();
  assert.equal(await accent.locator('[role="radio"]:disabled').count(), 4);
  await submission(form, {});
  await toggle.click();
  await accent.locator('[role="radio"]:enabled').first().waitFor();
  await submission(form, { accent: "#367660" });
  await radio(accent, "Grove").press("ArrowLeft");
  await selected(accent, "Ocean");
  await submission(form, { accent: "#265d83" });

  const rtl = page.locator("#swatch-default");
  await radio(rtl, "Grove").press("ArrowRight");
  await selected(rtl, "Ocean");
});

gallery("rating", async (page) => {
  const form = page.locator("#rating-form");
  const group = (name) => form.getByRole("radiogroup", { name });
  const score = group("Your rating");
  const empty = group("Unselected");
  const rtl = group("Right to left");
  const toggle = form.getByRole("button", { name: "Disable rating" });
  await selected(score, "2 stars");
  await submission(form, { score: "2", rtl: "3" });
  await toggle.click();
  await score.locator("button:disabled").first().waitFor();
  assert.equal(await score.locator("button:disabled").count(), 5);
  await submission(form, { rtl: "3" });
  await toggle.click();
  await score.locator("button:enabled").first().waitFor();
  await submission(form, { score: "2", rtl: "3" });

  await radio(score, "4 stars").click();
  await selected(score, "4 stars");
  await page.keyboard.press("Tab");
  assert.ok(await form.getByRole("button", { name: "Clear" }).evaluate((el) => el.matches(":focus")));
  await page.keyboard.press("Shift+Tab");
  assert.ok(await radio(score, "4 stars").evaluate((el) => el.matches(":focus")));
  await radio(empty, "1 star").click();
  await selected(empty, "1 star");
  const reset = form.getByRole("button", { name: "Reset defaults" });
  await radio(rtl, "3 stars").press("ArrowRight");
  await selected(rtl, "2 stars");
  await submission(form, { score: "4", empty: "1", rtl: "2" });
  const preview = form.getByRole("button", { name: "Preview RTL score" });
  await preview.click();
  await rtl.waitFor({ state: "detached" });
  await submission(form, { score: "4", empty: "1" });
  await preview.click();
  await selected(rtl, "2 stars");
  await reset.click();
  await selected(rtl, "3 stars");
  await selected(score, "4 stars");
  assert.equal(await empty.getByRole("radio", { checked: true }).count(), 0);
  await submission(form, { score: "4", rtl: "3" });
});

gallery("rating", async (page) => {
  const group = page.getByRole("radiogroup", { name: "Unselected" });
  await radio(group, "1 star").click();
  await selected(group, "1 star");
  await page.getByRole("button", { name: "Reset defaults" }).focus();
  await page.keyboard.press("Tab");
  assert.ok(await radio(group, "1 star").evaluate((el) => el.matches(":focus-visible")));
}, "rating receives forward Tab on the selected star after pointer use");

gallery("color-swatch-picker", async (page) => {
  const form = page.locator("#swatch-form");
  await radio(form, "Grove").click();
  await selected(form, "Grove");
  await submission(form, { accent: "#367660" });
  await form.evaluate((el) => el.reset());
  await selected(form, "Grove");
  await submission(form, { accent: "#367660" });
}, "color-swatch-picker retains the named controlled selection after form reset");
