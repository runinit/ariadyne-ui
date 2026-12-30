// GALLERY_PUBLIC_DIR=... node --test tools/perf/test/views.gallery.mjs
import assert from "node:assert/strict";
import { gallery } from "./gallery-fixture.mjs";

async function selected(select, value) {
  await select.locator(`option[value="${value}"]:checked`).waitFor({ state: "attached" });
  assert.equal(await select.inputValue(), value);
}

gallery("saved-view-picker", async (page) => {
  const normal = page.locator("#view-normal");
  const stale = page.locator("#view-stale");
  const form = page.locator("#view-form");
  await selected(normal, "all");
  await selected(stale, "");
  assert.ok(await stale.locator("option:checked").isDisabled());
  await normal.selectOption("ops");
  await selected(normal, "ops");
  assert.deepEqual(await form.evaluate((el) => {
    el.reset();
    return [...new FormData(el)];
  }), []);
  await selected(normal, "ops");
  await selected(stale, "");

  await page.locator("#view-custom").click();
  await selected(normal, "");
  await stale.selectOption("ops");
  await selected(stale, "ops");
  await selected(normal, "");
  await normal.selectOption("all");
  await selected(normal, "all");
  await selected(stale, "ops");
}, "saved-view-picker preserves controlled selection on form reset and isolates custom and stale views");

gallery("saved-view-picker", async (page) => {
  const declined = page.locator("#view-declined");
  const request = page.locator("#view-request");
  await selected(declined, "all");
  assert.equal(await request.textContent(), "none");
  await declined.evaluate((el) => {
    el.add(new Option("Retired", "retired"));
    el.value = "retired";
    el.dispatchEvent(new Event("change", { bubbles: true }));
  });
  await selected(declined, "all");
  assert.equal(await request.textContent(), "none");
  await declined.selectOption("ops");
  await request.filter({ hasText: /^ops$/ }).waitFor();
  await selected(declined, "all");
  await selected(page.locator("#view-normal"), "all");
  const locked = page.locator("#view-disabled");
  assert.ok(await locked.isDisabled());
  await locked.evaluate((el) => {
    el.value = "all";
    el.dispatchEvent(new Event("change", { bubbles: true }));
  });
  await selected(locked, "ops");
  assert.equal(await request.textContent(), "ops");
  await selected(page.locator("#view-empty"), "");
  assert.ok(await page.locator("#view-empty").isDisabled());
}, "saved-view-picker restores a declined choice and disables locked or empty lists");

function removal(page, id) {
  const group = id === "owner" ? "#filters-deferred" : "#filters-active";
  return page.locator(`${group} button[data-filter-id="${id}"]`);
}

gallery("applied-filters", async (page) => {
  const region = removal(page, "region");
  const team = removal(page, "team");
  const status = removal(page, "status");
  await region.press("Control+Delete");
  await region.press("Shift+Backspace");
  assert.ok(await region.evaluate((el) => el.matches(":focus")));
  await page.keyboard.down("Delete");
  await region.waitFor({ state: "detached" });
  await team.and(page.locator(":focus")).waitFor();
  await page.keyboard.down("Delete");
  await page.keyboard.up("Delete");
  assert.ok(await team.evaluate((el) => el.matches(":focus")));
  await status.press("Backspace");
  await status.waitFor({ state: "detached" });
  await team.and(page.locator(":focus")).waitFor();
  await page.keyboard.press("Enter");
  await team.waitFor({ state: "detached" });
  await page.locator("#filters-reset:focus").waitFor();
  assert.ok(await removal(page, "policy").isDisabled());
}, "applied-filters skips locked filters, ignores modifiers and repeats, and restores focus after removal");

gallery("applied-filters", async (page) => {
  const owner = removal(page, "owner");
  await owner.press("Space");
  await page.locator("#filters-requests").filter({ hasText: /\b1$/ }).waitFor();
  assert.ok(await owner.evaluate((el) => el.matches(":focus")));
  const active = page.locator("#filters-active");
  await active.locator('[data-part="clear-all"]').click();
  await page.locator("#filters-reset:focus").waitFor();
  assert.deepEqual(await active.locator("[data-filter-id]").evaluateAll((items) =>
    items.map((el) => el.dataset.filterId)), ["policy"]);
  assert.ok(await removal(page, "policy").isDisabled());
  assert.ok(await owner.isVisible());
  assert.ok(await page.locator("#filters-disabled button:disabled").count() > 0);
  assert.equal(await page.locator("#filters-disabled button:enabled").count(), 0);
  assert.equal(await page.locator("#filters-empty[hidden]").count(), 1);
  assert.equal(await page.locator("#filters-empty button").count(), 0);
}, "applied-filters keeps pending removals focused and clears only enabled filters");

gallery("applied-filters", async (page) => {
  const owner = removal(page, "owner");
  const reset = page.locator("#filters-reset");
  const approve = page.locator("#filters-approve");
  for (const moveFocus of [false, true]) {
    await owner.press("Enter");
    await owner.filter({ hasText: "(pending)" }).waitFor();
    assert.ok(await owner.evaluate((el) => el.matches(":focus")));
    const other = removal(page, "region");
    if (moveFocus) await other.focus();
    // Simulate a later approval arriving without a new pointer or keyboard event.
    await approve.evaluate((el) => el.click());
    await owner.waitFor({ state: "detached" });
    await (moveFocus ? other : reset).and(page.locator(":focus")).waitFor();
    await reset.click();
  }
}, "applied-filters restores focus after a deferred removal unless the user moved it");
