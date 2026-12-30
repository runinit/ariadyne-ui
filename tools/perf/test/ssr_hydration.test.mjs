// Hold the Wasm response while the user edits the actual server-rendered controls.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { bundlePaths, verifyAppBundle } from "../../build-provenance.mjs";
import { exerciseButton, exerciseSelect, submitLogin } from "../../dev-specimen.mjs";
import { attachErrors } from "../../smoke/helpers.mjs";

const repoRoot = fileURLToPath(new URL("../../../", import.meta.url));
const app = "dev-specimen";
const desktop = { width: 1280, height: 900 };
const contexts = {
  desktop: { viewport: desktop },
  "mobile-touch": { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
  "reduced-motion": { viewport: desktop, reducedMotion: "reduce" },
};

function resolveBundle() {
  const verify = (dir, expectedProfile) => verifyAppBundle(dir, {
    repoRoot, app, expectedBasePath: "", expectedProfile,
    features: ["hydration-fixture"], specimens: ["hydration"],
  });
  const dir = process.env.HYDRATION_PUBLIC_DIR?.trim();
  if (dir) return verify(dir);
  if (process.env.HYDRATION_REQUIRED === "1" || process.env.HYDRATION_PUBLIC_DIR !== undefined) {
    throw new Error("HYDRATION_PUBLIC_DIR must name a verified hydration bundle");
  }
  const mirror = execFileSync("bash", ["tools/mirror.sh", "--path"], { cwd: repoRoot, encoding: "utf8" }).trim();
  for (const profile of ["release", "release-fast", "dev-web"]) {
    const { publicDir } = bundlePaths(mirror, { kind: "app", app, profile, slug: "hydration" });
    if (fs.existsSync(publicDir)) return verify(publicDir, profile);
  }
}

const selectors = {
  root: "#hydration-root", input: "#hydrate-input", button: "#action", selectTrigger: "#sel-main",
  loginForm: '#hydrate-login-section form[method="post"]', loginEmail: '[data-testid="hydrate-login-email"]',
  loginPassword: '[data-testid="hydrate-login-password"]', loginSubmit: '[data-testid="hydrate-login-submit"]',
  presetA: "#hydrate-preset-a", presetB: "#hydrate-preset-b",
  colorA: "#hydrate-color-a", colorB: "#hydrate-color-b",
  view: "#hydrate-view", filters: "#hydrate-filters",
  records: "#hydrate-records", resourceSearch: "#hydrate-resource-search", capacity: "#hydrate-capacity",
  bulkHeader: "#hydrate-bulk-select-all", bulkA: "#hydrate-bulk-row-a", bulkB: "#hydrate-bulk-row-b",
  bulkLocked: "#hydrate-bulk-row-locked", bulkBar: "#hydrate-bulk-bar",
  readonlyRating: "#hydrate-readonly-rating", activityCalendar: "#hydrate-activity-calendar",
  codeComparison: "#hydrate-code-comparison", borderBeam: "#hydrate-border-beam", circuitBoard: "#hydrate-circuit-board",
};
const noteDraft = { key: "input", value: "hello world", start: 2, end: 7 };

function snapshot() {
  const ids = [...document.querySelectorAll("[id]")].map((node) => node.id);
  if (new Set(ids).size !== ids.length) throw new Error("Duplicate element ID");
  const references = ["for", "aria-controls", "aria-labelledby", "aria-describedby"];
  const keys = [...references, "aria-checked", "aria-expanded", "aria-label", "aria-pressed", "aria-required", "aria-autocomplete"];
  const aria = [...document.querySelectorAll(keys.map((key) => `[${key}]`).join(","))].map((node) => {
    for (const key of references) {
      if (!node.hasAttribute(key)) continue;
      for (const id of node.getAttribute(key).trim().split(/\s+/)) {
        if (!document.getElementById(id)) throw new Error(`Unresolved ${key}="${id}"`);
      }
    }
    return [node.tagName, node.id, ...keys.map((key) => node.getAttribute(key))];
  });
  return { ids, aria };
}

async function inspect(page, touch, draft) {
  await page.locator('#hydration-root[data-hydrated="false"]').waitFor();
  await page.locator('[data-testid="hydrate-login-submit"][disabled][aria-disabled="true"]').waitFor();
  const before = await page.evaluate(snapshot);
  await assertPresets(page);
  await assertRestingTraces(page);
  await page.evaluate(({ selectors, draft }) => {
    const nodes = window.__ssrNodes = {};
    for (const [key, selector] of Object.entries(selectors)) {
      nodes[key] = document.querySelector(selector);
      if (!nodes[key]) throw new Error(`Missing SSR node: ${selector}`);
    }
    if (!nodes.bulkBar.hidden || !nodes.bulkLocked.disabled || nodes.bulkHeader.getAttribute("aria-checked") !== "false") {
      throw new Error("Invalid initial bulk selection");
    }
    if (nodes.input.value !== "draft-0") throw new Error("Missing SSR draft");
    if (nodes.view.value !== "all" || !nodes.filters.hidden) throw new Error("Invalid initial team view");
    if (nodes.colorA.value !== "#265d83" || nodes.colorB.value !== "#20654a") throw new Error("Missing SSR colors");
    if (draft.earlyView) {
      nodes.view.focus();
      nodes.view.value = draft.earlyView;
      nodes.view.dispatchEvent(new Event("change", { bubbles: true }));
    }
    const input = nodes[draft.key];
    input.focus();
    input.value = draft.value;
    if (input === nodes.view) {
      input.dispatchEvent(new Event("change", { bubbles: true }));
      return;
    }
    input.setSelectionRange(draft.start, draft.end);
    if (input !== nodes.input) {
      input.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: draft.value }));
      return;
    }
    // Native input events without moving focus away from the draft selection.
    for (const [field, value] of [[nodes.loginEmail, "ada@example.com"], [nodes.loginPassword, "correct-horse-8"]]) {
      field.value = value;
      field.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: value }));
    }
  }, { selectors, draft });
  await assertDraft(page, draft);
  if (touch) await assertFits(page);
  return before;
}

async function assertDraft(page, { key, value, start, end }) {
  assert.deepEqual(await page.evaluate(({ selectors, key: focused }) => {
    const nodes = window.__ssrNodes;
    for (const [key, selector] of Object.entries(selectors)) {
      if (nodes[key] !== document.querySelector(selector)) throw new Error(`Hydration replaced ${key}`);
    }
    const input = nodes[focused];
    return [document.activeElement === input, input.value, input.selectionStart, input.selectionEnd];
  }, { selectors, key }), [true, value, start, end]);
}

async function assertFits(page) {
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), true,
    "Horizontal overflow on mobile");
}

async function assertRestingTraces(page) {
  assert.equal(await page.locator('[data-slot="border-beam"][data-replay], [data-slot="circuit-board"][data-replay]').count(), 0);
  assert.equal(await page.locator('[data-part="beam"], [data-part="pulse"]').count(), 0);
  assert.deepEqual(await page.evaluate(() => document.getAnimations()
    .filter((anim) => anim.playState === "running" && /^v-(border|circuit)-/.test(anim.animationName))
    .map((anim) => anim.animationName)), []);
}

async function assertNoIdleRaf(page) {
  const rafCalls = await page.evaluate(async () => {
    await document.fonts.ready;
    const savedScrollY = window.scrollY;
    // Scroll expansion controls into view so Button specimen's `loading: true` spinners are offscreen.
    document.querySelector("#hydrate-expansion-section").scrollIntoView({ behavior: "instant" });
    await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const original = window.requestAnimationFrame;
    let calls = 0;
    try {
      window.requestAnimationFrame = (callback) => {
        calls++;
        return original.call(window, callback);
      };
      await new Promise((resolve) => setTimeout(resolve, 250));
      return calls;
    } finally {
      window.requestAnimationFrame = original;
      window.scrollTo({ top: savedScrollY, behavior: "instant" });
    }
  });
  assert.equal(rafCalls, 0, "Unexpected animation frames while idle");
}

async function assertPresets(page, ledger = false) {
  if (ledger) await page.locator('#hydrate-preset-a[data-density="compact"]').waitFor();
  assert.equal(await page.locator(selectors.presetA).getAttribute("data-density"), ledger ? "compact" : "standard");
  assert.equal(await page.locator("#hydrate-preset-a-id").textContent(), ledger ? "ledger" : "inherit");
  assert.equal(await page.locator(selectors.presetB).getAttribute("data-density"), "standard");
  assert.equal(await page.locator("#hydrate-preset-b-id").textContent(), "inherit");
}

async function assertColors(page) {
  const preview = page.locator('label:has(#hydrate-color-a) [data-slot="color-swatch"][aria-label="#70787c"]');
  assert.equal(await preview.evaluate((el) => getComputedStyle(el).backgroundColor), "rgb(112, 120, 124)");
  assert.equal(await page.locator(selectors.colorA).inputValue(), "#70787c");
  assert.equal(await page.locator(selectors.colorB).inputValue(), "#20654a");
}

async function assertFiltered(page) {
  const records = page.locator(selectors.records);
  await page.locator(`${selectors.filters} [data-filter-id="query"]`).waitFor();
  assert.equal(await page.locator(selectors.view).inputValue(), "ops");
  assert.equal(await records.locator("mark").textContent(), "Ops");
  assert.equal(await records.locator("[data-record-id]").count(), 1);
}

async function exerciseExpansion(page, touch) {
  const activate = (button) => touch ? button.tap() : button.click();
  const rating = page.locator(selectors.readonlyRating);
  assert.equal(await rating.getAttribute("data-readonly"), "true");
  assert.match(await rating.textContent(), /4 out of 5 stars/);
  assert.equal(await rating.locator('[role="radio"], input').count(), 0);
  assert.equal(await page.locator(`${selectors.activityCalendar} td[data-count]`).count(), 14);

  await page.locator(selectors.colorA).fill("#70787c");
  await assertColors(page);
  const search = page.locator(selectors.resourceSearch);
  await search.fill("ops");
  await assertFiltered(page);
  if (touch) await assertFits(page);
  await activate(page.locator(selectors.records).getByRole("button", { name: "Clear search" }));
  await page.locator('#hydrate-records [data-record-id="archive"]').waitFor();
  assert.equal(await search.inputValue(), "");
  assert.ok(await search.evaluate((el) => el === document.activeElement));

  const view = page.locator(selectors.view);
  assert.equal(await view.inputValue(), "all");
  await view.selectOption("ops");
  await assertFiltered(page);
  await activate(page.locator(`${selectors.filters} [data-filter-id="query"]`));
  await page.locator(`${selectors.resourceSearch}:focus`).waitFor();
  assert.equal(await search.inputValue(), "");
  assert.equal(await view.inputValue(), "all");
  assert.ok(await page.locator(selectors.filters).isHidden());

  const bar = page.locator(selectors.bulkBar);
  await activate(page.locator(selectors.bulkHeader));
  await bar.getByText("2 teams selected · 1 locked skipped", { exact: true }).waitFor();
  for (const row of [selectors.bulkHeader, selectors.bulkA, selectors.bulkB]) {
    assert.equal(await page.locator(row).getAttribute("aria-checked"), "true");
  }
  assert.equal(await page.locator(selectors.bulkLocked).getAttribute("aria-checked"), "false");
  await activate(bar.getByRole("button", { name: "Select all 4 matching" }));
  await activate(bar.getByRole("button", { name: "Archive" }));
  await bar.locator('[data-part="cancel-confirm"]:focus').waitFor();
  await bar.locator('[data-part="confirm-bar"]').getByText(/All 4 matching teams selected/).waitFor();
  await page.evaluate(snapshot);
  if (touch) await assertFits(page);
  await activate(bar.getByRole("button", { name: "Confirm Archive" }));
  await page.locator("#hydrate-bulk-result").filter({ hasText: "Archived 4 teams" }).waitFor();
  await bar.getByRole("button", { name: "Archive" }).press("Escape");
  await page.locator(`${selectors.bulkHeader}:focus`).waitFor();
  assert.ok(await bar.isHidden());

  const toggle = page.locator(selectors.codeComparison).getByRole("button", { name: "Changes only" });
  assert.equal(await toggle.getAttribute("aria-pressed"), "false");
  await activate(toggle);
  await toggle.and(page.locator('[aria-pressed="true"]')).waitFor();
  await activate(page.locator("#hydrate-preset-a-ledger"));
  await assertPresets(page, true);
  assert.deepEqual(await page.evaluate(() => [
    localStorage.getItem("ariadyne-preset:hydrate-a"), localStorage.getItem("ariadyne-preset:hydrate-b"),
  ]), ["ledger", null]);
  if (touch) await assertFits(page);
}

async function checkHydration(browser, origin, name, options, draft = noteDraft) {
  const context = await browser.newContext(options);
  const page = await context.newPage();
  const errors = [];
  attachErrors(page, name, errors);
  const { promise, resolve: release } = Promise.withResolvers();
  try {
    if (draft.savedLedger) {
      await page.addInitScript(() => localStorage.setItem("ariadyne-preset:hydrate-a", "ledger"));
    }
    await page.route("**/*.wasm", async (route) => {
      await promise;
      await route.continue();
    });
    await Promise.all([page.waitForRequest("**/*.wasm"), page.goto(origin, { waitUntil: "commit" })]);
    const before = await inspect(page, options.hasTouch, draft);
    release();
    await page.locator('#hydration-root[data-hydrated="true"]').waitFor();
    await page.locator('[data-testid="hydrate-login-submit"]:enabled:not([aria-disabled="true"])').waitFor();
    await assertPresets(page, draft.savedLedger);
    await assertRestingTraces(page);
    await assertNoIdleRaf(page);
    if (draft.key === "colorA") await assertColors(page);
    if (draft.earlyView) {
      assert.equal(await page.locator(selectors.view).inputValue(), "");
      assert.equal(await page.locator(`${selectors.records} mark`).textContent(), draft.value);
      assert.equal(await page.locator(`${selectors.records} [data-record-id]`).getAttribute("data-record-id"), "archive");
    } else if (draft.key === "resourceSearch" || draft.key === "view") {
      await assertFiltered(page);
    }
    await assertDraft(page, draft);
    const after = await page.evaluate(snapshot);
    if (draft.key === "input") {
      assert.deepEqual(after, before);
      if (options.hasTouch) await assertFits(page);
      await exerciseButton(page, options.hasTouch);
      await exerciseSelect(page);
      await submitLogin(page, options.hasTouch);
      await exerciseExpansion(page, options.hasTouch);
    }
    assert.equal(await page.evaluate(() => window.__ssrNodes.root === document.querySelector("#hydration-root")), true);
    assert.deepEqual(errors, []);
  } finally {
    release();
    await context.close();
  }
}

test("SSR markup hydrates in place", async (t) => {
  const bundle = resolveBundle();
  if (!bundle) return t.skip("No checkout hydration bundle found. Set HYDRATION_PUBLIC_DIR to run.");
  const { launchBrowser, serveDir } = await import("../../browser.mjs");
  const server = await serveDir(bundle.dir);
  t.after(() => server.close());
  const get = async () => {
    const response = await fetch(server.origin);
    assert.equal(response.status, 200);
    return response.text();
  };
  const html = await get();
  assert.equal(createHash("sha256").update(html).digest("hex"), bundle.manifest.indexSha256, "Stale SSR HTML");
  assert.match(html, /data-node-hydration=/);
  assert.equal(await get(), html);
  const browser = await launchBrowser();
  t.after(() => browser.close());
  for (const [name, options] of Object.entries(contexts)) {
    await t.test(name, () => checkHydration(browser, server.origin, name, options));
  }
  await t.test("saved-preset-and-focused-color-draft", (t) =>
    checkHydration(browser, server.origin, t.name, contexts.desktop,
      { key: "colorA", value: "#70787c", start: 1, end: 4, savedLedger: true }));
  await t.test("focused-resource-search-draft", (t) =>
    checkHydration(browser, server.origin, t.name, contexts.desktop,
      { key: "resourceSearch", value: "ops", start: 1, end: 3 }));
  await t.test("saved-view-selected-before-hydration", (t) =>
    checkHydration(browser, server.origin, t.name, contexts.desktop, { key: "view", value: "ops" }));
  await t.test("search draft takes precedence over an earlier view choice", (t) =>
    checkHydration(browser, server.origin, t.name, contexts.desktop,
      { key: "resourceSearch", value: "Café", earlyView: "ops", start: 1, end: 3 }));
});
