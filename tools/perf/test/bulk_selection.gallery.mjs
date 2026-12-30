// Real keyboard, selection, focus and caller consent in the isolated specimen.
import assert from "node:assert/strict";
import { gallery } from "./gallery-fixture.mjs";

const header = "#bulk-select-all";
const bar = "#bulk-bar";
const part = (name) => `${bar} [data-part="${name}"]`;
const action = (id) => `${bar} [data-action-id="${id}"]`;
const checked = (page, selector, state) =>
  page.locator(`${selector}[aria-checked="${state}"]`).waitFor();
const focused = (page, selector) => page.locator(`${selector}:focus`).waitFor();

gallery("bulk-action-bar", async (page) => {
  await checked(page, header, "false");
  const locked = page.locator("#bulk-row-locked");
  assert.ok(await locked.isDisabled());
  await locked.evaluate((button) => button.click());
  assert.ok(await page.locator(bar).isHidden());
  await page.locator("#bulk-row-b").press("Space");
  await checked(page, header, "mixed");
  await page.locator(header).press("Space");
  await checked(page, header, "true");
  await checked(page, "#bulk-row-locked", "false");
  await page.locator(bar).getByText("2 records selected · 1 locked skipped", { exact: true }).waitFor();
  assert.ok(await page.locator(action("export")).isDisabled());
  await page.locator(action("tag")).click();
  await page.getByText("tag · items · 2 · confirmed=false · a, b", { exact: true }).waitFor();
  await page.locator(part("select-all-matching")).click();
  await page.locator(bar).getByText(/All 5 matching records selected/).waitFor();
  await page.locator("#bulk-page-2").click();
  await checked(page, "#bulk-row-c", "true");
  await page.locator("#bulk-row-d").click();
  await checked(page, header, "mixed");
  await page.locator(bar).getByText("4 of 5 matching records selected (1 excluded) · 1 locked skipped").waitFor();
  await page.locator(action("tag")).click();
  await focused(page, part("cancel-confirm"));
  await page.locator(part("confirm-bar")).getByText(/4 of 5 matching records selected \(1 excluded\)/).waitFor();
  await page.locator(part("confirm-action")).click();
  await page.getByText("tag · all-matching · 4 · confirmed=true · a, b, c, e", { exact: true }).waitFor();
  await page.locator(part("select-visible-only")).click();
  await checked(page, header, "true");
  await page.locator(bar).getByText("3 records selected · 1 locked skipped", { exact: true }).waitFor();
  await page.locator("#bulk-page-1").click();
  await checked(page, header, "false");
}, "bulk selection counts eligible rows across pages, resolves exclusions and narrows scope");

gallery("bulk-action-bar", async (page) => {
  await page.locator("#bulk-row-a").click();
  await page.locator("#bulk-filter-Active").click();
  await page.locator(bar).getByText("1 record selected (1 outside current view)").waitFor();
  await page.locator(action("tag")).click();
  await page.locator(part("confirm-bar")).getByText(/1 outside current view/).waitFor();
  await page.locator(part("confirm-action")).click();
  await page.getByText("tag · items · 1 · confirmed=true · a", { exact: true }).waitFor();
  await page.locator("#bulk-filter-Empty").click();
  assert.ok(await page.locator(header).isDisabled());
  await page.locator("#bulk-filter-All").click();
  await checked(page, "#bulk-row-a", "true");
  await page.locator(header).click();
  await page.locator(part("select-all-matching")).click();
  await page.locator("#bulk-filter-Active").click();
  await page.locator(bar).waitFor({ state: "hidden" });
  await checked(page, header, "false");
}, "explicit keys survive filters and query-wide selection expires");

gallery("bulk-action-bar", async (page) => {
  const archive = page.locator(action("archive"));
  await page.locator("#bulk-row-a").click();
  await archive.focus();
  await page.keyboard.down("Enter");
  await focused(page, part("cancel-confirm"));
  await page.keyboard.down("Enter");
  await page.keyboard.up("Enter");
  await page.locator(part("confirm-bar")).getByText(/Confirm Archive\? 1 record selected/).waitFor();
  await page.locator(part("cancel-confirm")).click();
  await focused(page, action("archive"));
  await archive.press("Enter");
  await focused(page, part("cancel-confirm"));
  await page.keyboard.down("Escape");
  await focused(page, action("archive"));
  await page.keyboard.down("Escape");
  await page.keyboard.up("Escape");
  await focused(page, action("archive"));
  assert.equal(await page.locator("#bulk-result").textContent(), "");
  await page.keyboard.press("Escape");
  await focused(page, header);
  assert.ok(await page.locator(bar).isHidden());
}, "Cancel and held Escape restore the command, a second Escape clears and restores the header");

gallery("bulk-action-bar", async (page) => {
  await page.locator(header).click();
  await page.locator(action("archive")).click();
  await focused(page, part("cancel-confirm"));
  await page.locator("#bulk-row-a").click();
  await page.locator(`${bar}[data-state="active"]`).waitFor();
  await page.locator("#bulk-row-a").click();
  await checked(page, header, "true");
  assert.equal(await page.locator(part("confirm-action")).count(), 0);
  await page.locator(action("archive")).click();
  await focused(page, part("cancel-confirm"));
  await page.locator("#bulk-page-2").click();
  await page.locator(`${bar}[data-state="active"]`).waitFor();
  await page.locator("#bulk-page-1").click();
  await checked(page, header, "true");
  assert.equal(await page.locator(part("confirm-action")).count(), 0);
  assert.equal(await page.locator("#bulk-result").textContent(), "");
}, "changed selection or page counts permanently invalidate a pending confirmation");

gallery("bulk-action-bar", async (page) => {
  await page.locator("#bulk-empty[hidden]").waitFor({ state: "attached" });
  assert.equal(await page.locator("#bulk-empty button").count(), 0);
  const clear = '#bulk-declined [data-part="clear"]';
  await page.locator(clear).click();
  await page.getByText("Approve clear (1)").waitFor();
  await focused(page, clear);
  await page.locator("#bulk-approve").click();
  await page.locator("#bulk-declined").waitFor({ state: "hidden" });
  await focused(page, "#bulk-approve");
  const tag = '#bulk-veto [data-action-id="tag"]';
  await page.locator(tag).press("Escape");
  await focused(page, tag);
  await page.locator("#bulk-veto-toggle").click();
  await page.locator(tag).press("Escape");
  await page.locator("#bulk-veto").waitFor({ state: "hidden" });
  assert.equal(await page.locator("#bulk-disabled button:enabled").count(), 0);
  await page.locator("#bulk-disabled button").evaluateAll((buttons) => {
    for (const button of buttons) {
      button.click();
      button.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    }
  });
  assert.equal(await page.locator("#bulk-disabled").getAttribute("data-state"), "active");
}, "controlled-empty, declined clears, moved focus, veto and disabled state respect caller intent");

gallery("bulk-action-bar", async (page) => {
  const tag = '#bulk-rtl [data-action-id="tag"]';
  const archive = '#bulk-rtl [data-action-id="archive"]';
  await page.locator(tag).press("ArrowLeft");
  await focused(page, archive);
  await page.keyboard.press("ArrowRight");
  await focused(page, tag);
  await page.keyboard.press("End");
  await focused(page, '#bulk-rtl [data-part="clear"]');
  await page.keyboard.press("ArrowRight");
  await focused(page, archive);
  await page.keyboard.press("Home");
  await focused(page, tag);
}, "inherited RTL flips arrows and skips disabled commands");

gallery("bulk-action-bar", async (page) => {
  await page.locator('#bulk-declined [data-part="clear"]').press("Space");
  await page.locator("#bulk-approve:enabled").evaluate((el) => el.click());
  await focused(page, header);
  const url = page.url();
  const browser = page.context().browser();
  for (const width of [320, 390]) {
    const touchContext = await browser.newContext({
      viewport: { width, height: 844 },
      hasTouch: true,
      isMobile: true,
      reducedMotion: "reduce",
    });
    try {
      const touchPage = await touchContext.newPage();
      await touchPage.goto(url);
      await touchPage.locator(header).tap();
      await touchPage.locator(part("select-all-matching")).waitFor();
      const badTargets = await touchPage.locator(`${bar} button, ${header}`).evaluateAll((nodes) =>
        nodes.filter((node) => node.offsetWidth < 44 || node.offsetHeight < 44)
          .map((node) => [node.textContent, node.offsetWidth, node.offsetHeight]));
      assert.deepEqual(badTargets, []);
      assert.equal(await touchPage.locator(bar).evaluate((el) => el.scrollWidth - el.clientWidth), 0);
    } finally {
      await touchContext.close();
    }
  }
}, "deferred clear restores abandoned focus and the page controls fit narrow viewports");
