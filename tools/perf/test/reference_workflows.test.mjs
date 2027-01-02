// Browser regression suite for ARIADYNE Slice 3A reference workflows (/workflows):
//   1. Live presentation switch (Theme, Mode, Density, MotionPolicy, SurfaceStyle)
//      preserves workflow DOM nodes, input drafts, caret/focus, open DropdownMenu,
//      selected row, and multi-step draft without remounting.
//   2. Dashboard live batch tick updates metrics in place while preserving row DOM
//      identity, open row menu, selected row, and scroll position; accessible table
//      alternative renders cleanly with zero iframe.
//   3. Order workflow keeps partial decimal draft text intact across live price ticks,
//      computes exact scaled-integer totals, preserves drafts across Review/Edit back,
//      and enforces the duplicate-submit guard.
//   4. Login workflow exercises password reveal toggle, validation focus movement,
//      pending/retry state, error summary focus, and asserts zero password bytes in
//      localStorage, sessionStorage, or URL.
//   5. Narrow 390x844 touch mobile viewport renders all 4 workflows with zero horizontal
//      overflow and zero console/page errors.
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html
// and embed/index.html). When unset and DOCS_REQUIRED is not set, probes ONLY this
// checkout's mirror via tools/mirror.sh --path and skips cleanly for unit-only runs.
// Set DOCS_REQUIRED=1 for explicit release validation.

import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

async function openWorkflows(browser, origin, label, errors, options = {}) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 900 },
    hasTouch: false,
    isMobile: false,
    reducedMotion: "no-preference",
    ...options,
  });
  const page = await context.newPage();
  attachErrorCollectors(page, label, errors);
  await page.goto(`${origin}/workflows`, { waitUntil: "domcontentloaded" });
  await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
  await page.locator('[data-testid="wf-presentation-bar"]').waitFor({
    state: "visible",
    timeout: 10000,
  });
  await page.locator('[data-testid="wf-theme-scope"]').waitFor({
    state: "visible",
    timeout: 10000,
  });
  await page.locator('[data-testid="dashboard-rows-table"]').waitFor({
    state: "visible",
    timeout: 10000,
  });
  return { context, page };
}

describe("Slice 3A reference workflows (/workflows)", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[reference_workflows] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("live presentation switch preserves DOM identity, drafts, caret/focus, open menu, selection, and multi-step draft", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(
      browser,
      server.origin,
      "wf-presentation-switch",
      errors,
    );
    try {
      // Seed Multi-Step Form draft through Step 2 first.
      await page.locator('[data-testid="wf-tab-multi-step"]').click();
      await page.locator('[data-testid="msf-name"]').fill("Ada Lovelace");
      await page.locator('[data-testid="msf-email"]').fill("ada@example.com");
      await page.locator('[data-testid="msf-next"]').click();
      await page.locator('[data-testid="msf-street"]').waitFor({ state: "visible" });
      await page.locator('[data-testid="msf-street"]').fill("1450 Market St");

      // Return to Dashboard, edit search, select svc-checkout, and open its row DropdownMenu.
      await page.locator('[data-testid="wf-tab-dashboard"]').click();
      const search = page.locator('[data-testid="dashboard-search"]');
      await search.waitFor({ state: "visible" });
      await search.fill("svc");
      await page.evaluate(() => {
        window.__dashSearch = document.querySelector('[data-testid="dashboard-search"]');
        const scope = document.querySelector('[data-testid="wf-theme-scope"]');
        window.__standardCtlMd = scope
          ? getComputedStyle(scope).getPropertyValue("--ctl-md").trim()
          : "";
      });

      await page.locator('[data-testid="dashboard-select-svc-checkout"]').click();
      await page.waitForFunction(
        () =>
          document
            .querySelector('[data-row-id="svc-checkout"]')
            ?.getAttribute("data-selected") === "true",
      );

      await page.locator('[data-testid="dashboard-row-menu-svc-checkout"]').click();
      await page
        .locator('[data-testid="dashboard-row-menu-content-svc-checkout"][data-state="open"]')
        .waitFor({ state: "visible", timeout: 5000 });

      // Programmatically click presentation bar controls so non-pointerdown switches
      // update ThemeScope without dismissing the open top-layer menu.
      await page.evaluate(() => {
        document.querySelector('[data-testid="wf-mode-dark"]')?.click();
        document.querySelector('[data-testid="wf-theme-rose-pine-moon"]')?.click();
      });
      await page.waitForFunction(() => {
        const s = document.querySelector('[data-testid="wf-theme-scope"]');
        return (
          s?.getAttribute("data-theme") === "rose-pine-moon" &&
          s?.getAttribute("data-variant") === "rose-pine-moon" &&
          s?.getAttribute("data-mode") === "dark"
        );
      });

      await page.evaluate(() => {
        document.querySelector('[data-testid="wf-theme-custom"]')?.click();
        document.querySelector('[data-testid="wf-density-compact"]')?.click();
        document.querySelector('[data-testid="wf-motion-reduced"]')?.click();
        document.querySelector('[data-testid="wf-surface-cut-toggle"]')?.click();
      });
      await page.waitForFunction(() => {
        const s = document.querySelector('[data-testid="wf-theme-scope"]');
        return (
          s?.getAttribute("data-theme") === "atelier-custom" &&
          s?.getAttribute("data-variant") === "atelier-custom-dark" &&
          s?.getAttribute("data-density") === "compact" &&
          s?.getAttribute("data-motion-policy") === "reduced" &&
          s?.getAttribute("data-motion") === "off"
        );
      });

      const midCheck = await page.evaluate(() => {
        const scope = document.querySelector('[data-testid="wf-theme-scope"]');
        const input = document.querySelector('[data-testid="dashboard-search"]');
        const menu = document.querySelector(
          '[data-testid="dashboard-row-menu-content-svc-checkout"]',
        );
        const row = document.querySelector('[data-row-id="svc-checkout"]');
        const tickBtn = document.querySelector('[data-testid="dashboard-live-tick"]');
        const cs = scope ? getComputedStyle(scope) : null;
        return {
          canvas: cs?.getPropertyValue("--v-canvas").trim().toLowerCase() ?? "",
          compactCtlMd: cs?.getPropertyValue("--ctl-md").trim() ?? "",
          standardCtlMd: window.__standardCtlMd,
          sameInput: input === window.__dashSearch,
          inputValue: input?.value ?? "",
          menuState: menu?.getAttribute("data-state") ?? null,
          rowSelected: row?.getAttribute("data-selected") ?? null,
          surfaceCut: tickBtn?.getAttribute("data-surface-cut") ?? null,
        };
      });

      assert.equal(midCheck.canvas, "#191614", `unexpected Atelier dark canvas: ${midCheck.canvas}`);
      assert.notEqual(
        midCheck.compactCtlMd,
        midCheck.standardCtlMd,
        `expected compact --ctl-md to differ from standard (${midCheck.standardCtlMd})`,
      );
      assert.equal(midCheck.sameInput, true, "dashboard-search DOM node was remounted");
      assert.equal(midCheck.inputValue, "svc", "dashboard-search draft value lost");
      assert.equal(midCheck.menuState, "open", "open row DropdownMenu closed on theme switch");
      assert.equal(midCheck.rowSelected, "true", "row selection lost on theme switch");
      assert.equal(midCheck.surfaceCut, "true", "cut surface toggle did not apply to primary CTA");

      // Dismiss menu, focus search input with caret at (2, 2), and switch back to Paper/Light/Standard.
      await page.keyboard.press("Escape");
      await page.evaluate(() => {
        const input = document.querySelector('[data-testid="dashboard-search"]');
        input.focus();
        input.setSelectionRange(2, 2);
        document.querySelector('[data-testid="wf-theme-paper"]')?.click();
        document.querySelector('[data-testid="wf-mode-light"]')?.click();
        document.querySelector('[data-testid="wf-density-standard"]')?.click();
      });
      await page.waitForFunction(() => {
        const s = document.querySelector('[data-testid="wf-theme-scope"]');
        return (
          s?.getAttribute("data-theme") === "paper" &&
          s?.getAttribute("data-mode") === "light" &&
          s?.getAttribute("data-density") === "standard"
        );
      });

      const caretCheck = await page.evaluate(() => {
        const input = document.querySelector('[data-testid="dashboard-search"]');
        return {
          sameInput: input === window.__dashSearch,
          isFocused: document.activeElement === input,
          selectionStart: input?.selectionStart,
          selectionEnd: input?.selectionEnd,
          value: input?.value ?? "",
        };
      });
      assert.equal(caretCheck.sameInput, true);
      assert.equal(caretCheck.isFocused, true, "focus dropped across presentation switch");
      assert.equal(caretCheck.selectionStart, 2);
      assert.equal(caretCheck.selectionEnd, 2);
      assert.equal(caretCheck.value, "svc");

      // Multi-Step Form must still be on Step 2 with both Step 1 and Step 2 drafts preserved.
      await page.locator('[data-testid="wf-tab-multi-step"]').click();
      await page.locator('[data-testid="msf-street"]').waitFor({ state: "visible" });
      assert.equal(await page.locator('[data-testid="msf-street"]').inputValue(), "1450 Market St");
      await page.locator('[data-testid="msf-back"]').click();
      await page.locator('[data-testid="msf-name"]').waitFor({ state: "visible" });
      assert.equal(await page.locator('[data-testid="msf-name"]').inputValue(), "Ada Lovelace");
      assert.equal(await page.locator('[data-testid="msf-email"]').inputValue(), "ada@example.com");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("dashboard bulk actions retain filtered picks and apply to the intended service IDs", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(browser, server.origin, "wf-dashboard-bulk", errors);
    try {
      const bar = page.locator("#wf-dashboard-bulk-bar");
      const search = page.getByTestId("dashboard-search");
      const header = page.getByTestId("dashboard-select-visible");
      await page.getByTestId("dashboard-select-svc-ledger").click();
      await page.locator('[data-testid="dashboard-select-visible"][aria-checked="mixed"]').waitFor();
      await search.fill("checkout");
      await bar.getByText("1 service selected (1 outside current view)").waitFor();
      await header.click();
      await page.getByTestId("dashboard-selected-count").filter({ hasText: "2 selected" }).waitFor();
      await bar.getByRole("button", { name: "Flag" }).click();
      await bar.getByRole("button", { name: "Confirm Flag" }).click();
      await search.fill("");
      for (const id of ["checkout", "ledger"]) {
        await page.locator(`[data-row-id="svc-${id}"]`).getByText("Flagged").waitFor();
      }
      await header.click();
      await bar.getByText("6 services selected").waitFor();
      await bar.getByRole("button", { name: "Archive" }).click();
      await bar.getByRole("button", { name: "Confirm Archive" }).click();
      await bar.waitFor({ state: "hidden" });
      assert.equal(await page.getByTestId("dashboard-rows-table").getByText("Archived", { exact: true }).count(), 6);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  });

  test("dashboard live batch tick preserves row identity, open menu, selection, scroll, and table alternative renders cleanly", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(
      browser,
      server.origin,
      "wf-dashboard-tick",
      errors,
    );
    try {
      await page.locator('[data-testid="dashboard-select-svc-ledger"]').click();
      await page.waitForFunction(
        () =>
          document
            .querySelector('[data-row-id="svc-ledger"]')
            ?.getAttribute("data-selected") === "true",
      );

      await page.locator('[data-testid="dashboard-row-menu-svc-checkout"]').click();
      await page
        .locator('[data-testid="dashboard-row-menu-content-svc-checkout"][data-state="open"]')
        .waitFor({ state: "visible", timeout: 5000 });

      const before = await page.evaluate(() => {
        const row = document.querySelector('[data-row-id="svc-checkout"]');
        window.__checkoutRow = row;
        return {
          tick: document.querySelector('[data-testid="dashboard-tick-count"]')?.textContent?.trim(),
          rowText: row?.textContent?.trim() ?? "",
          scrollY: window.scrollY,
        };
      });

      await page.evaluate(() => {
        document.querySelector('[data-testid="dashboard-live-tick"]')?.click();
      });
      await page.waitForFunction(
        () =>
          document.querySelector('[data-testid="dashboard-tick-count"]')?.textContent?.trim() ===
          "Tick 1",
      );

      const after = await page.evaluate(() => {
        const row = document.querySelector('[data-row-id="svc-checkout"]');
        const menu = document.querySelector(
          '[data-testid="dashboard-row-menu-content-svc-checkout"]',
        );
        const ledger = document.querySelector('[data-row-id="svc-ledger"]');
        return {
          sameRowNode: row === window.__checkoutRow,
          rowText: row?.textContent?.trim() ?? "",
          menuState: menu?.getAttribute("data-state") ?? null,
          ledgerSelected: ledger?.getAttribute("data-selected") ?? null,
          scrollY: window.scrollY,
        };
      });

      assert.equal(before.tick, "Tick 0");
      assert.equal(after.sameRowNode, true, "svc-checkout row DOM node was replaced on tick");
      assert.notEqual(after.rowText, before.rowText, "row metrics did not update on live tick");
      assert.equal(after.menuState, "open", "open row menu closed on live batch tick");
      assert.equal(after.ledgerSelected, "true", "selected row cleared on live batch tick");
      assert.equal(after.scrollY, before.scrollY, "scroll position shifted on live batch tick");

      await page.keyboard.press("Escape");
      await page.locator('[data-testid="dashboard-view-table"]').click();
      await page.locator('[data-testid="dashboard-chart-table"]').waitFor({ state: "visible" });

      const tableInfo = await page.evaluate(() => {
        const table = document.querySelector('[data-testid="dashboard-chart-table"]');
        const card = table?.closest('[data-slot="card"]');
        const rows = table ? [...table.querySelectorAll("tbody tr")] : [];
        return {
          rowCount: rows.length,
          firstWindow: rows[0]?.querySelector("td")?.textContent?.trim() ?? "",
          lastWindow: rows.at(-1)?.querySelector("td")?.textContent?.trim() ?? "",
          iframesInTable: table?.querySelectorAll("iframe").length ?? 0,
          iframesInCard: card?.querySelectorAll("iframe").length ?? 0,
        };
      });

      assert.equal(tableInfo.rowCount, 6);
      assert.equal(tableInfo.firstWindow, "−25 min");
      assert.equal(tableInfo.lastWindow, "Now");
      assert.equal(tableInfo.iframesInTable, 0);
      assert.equal(tableInfo.iframesInCard, 0, "chart iframe should unmount in table view");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("order workflow preserves partial decimal draft across live price ticks, computes exact totals, and blocks duplicate submit", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(browser, server.origin, "wf-order", errors);
    try {
      await page.locator('[data-testid="wf-tab-order"]').click();
      await page.locator('[data-testid="order-price-input-0"]').waitFor({ state: "visible" });

      assert.equal(
        (await page.locator('[data-testid="order-subtotal"]').textContent())?.trim(),
        "$49.00",
      );
      assert.equal(
        (await page.locator('[data-testid="order-tax"]').textContent())?.trim(),
        "$4.04",
      );
      assert.equal(
        (await page.locator('[data-testid="order-total"]').textContent())?.trim(),
        "$53.04",
      );

      // Type partial decimal "12." and advance market quotes twice.
      await page.locator('[data-testid="order-price-input-0"]').fill("12.");
      await page.locator('[data-testid="order-price-tick"]').click();
      await page.locator('[data-testid="order-price-tick"]').click();
      await page.waitForFunction(
        () =>
          document.querySelector('[data-testid="order-subtotal"]')?.textContent?.trim() ===
          "$49.25",
      );

      assert.equal(
        await page.locator('[data-testid="order-price-input-0"]').inputValue(),
        "12.",
        "partial decimal draft was overwritten by live market tick",
      );
      assert.equal(
        (await page.locator('[data-testid="order-tax"]').textContent())?.trim(),
        "$4.06",
      );
      assert.equal(
        (await page.locator('[data-testid="order-total"]').textContent())?.trim(),
        "$53.31",
      );

      // Complete price & qty and confirm exact integer totals across Review / Edit back.
      await page.locator('[data-testid="order-price-input-0"]').fill("12.50");
      await page.locator('[data-testid="order-qty-input-0"]').fill("3");
      await page.waitForFunction(
        () =>
          document.querySelector('[data-testid="order-subtotal"]')?.textContent?.trim() ===
          "$61.75",
      );
      assert.equal(
        (await page.locator('[data-testid="order-tax"]').textContent())?.trim(),
        "$5.09",
      );
      assert.equal(
        (await page.locator('[data-testid="order-total"]').textContent())?.trim(),
        "$66.84",
      );

      await page.locator('[data-testid="order-review-btn"]').click();
      await page.locator('[data-testid="order-submit-btn"]').waitFor({ state: "visible" });
      assert.equal(
        (await page.locator('[data-testid="order-subtotal"]').textContent())?.trim(),
        "$61.75",
      );
      assert.equal(
        (await page.locator('[data-testid="order-tax"]').textContent())?.trim(),
        "$5.09",
      );
      assert.equal(
        (await page.locator('[data-testid="order-total"]').textContent())?.trim(),
        "$66.84",
      );

      await page.locator('[data-testid="order-edit-back-btn"]').click();
      await page.locator('[data-testid="order-price-input-0"]').waitFor({ state: "visible" });
      assert.equal(await page.locator('[data-testid="order-price-input-0"]').inputValue(), "12.50");
      assert.equal(await page.locator('[data-testid="order-qty-input-0"]').inputValue(), "3");

      await page.locator('[data-testid="order-review-btn"]').click();
      await page.locator('[data-testid="order-submit-btn"]').click();
      await page.locator('[data-testid="order-receipt"]').waitFor({ state: "visible" });
      const receiptIdBefore = (
        await page.locator('[data-testid="order-receipt-id"]').textContent()
      )?.trim();
      const chargedTotalBefore = (
        await page.locator('[data-testid="order-charged-total"]').textContent()
      )?.trim();
      const tickBadgeBefore = (
        await page.locator('[data-testid="order-tick-badge"]').textContent()
      )?.trim();
      const tickNumBefore = Number.parseInt(tickBadgeBefore?.match(/\d+/)?.[0] ?? "0", 10);
      assert.equal(chargedTotalBefore, "$66.84");
      assert.equal(
        (await page.locator('[data-testid="order-idempotency-key"]').textContent())?.trim(),
        "ord-3a-0001",
      );
      assert.match(
        (await page.locator('[data-testid="order-submit-count"]').textContent()) ?? "",
        /\b1\b/,
      );

      // Post-submit market ticks must never alter the snapshotted receipt or charged total.
      await page.locator('[data-testid="order-price-tick"]').click();
      await page.locator('[data-testid="order-price-tick"]').click();
      await page.waitForFunction(
        (expected) =>
          document.querySelector('[data-testid="order-tick-badge"]')?.textContent?.trim() ===
          expected,
        `Quote tick ${tickNumBefore + 2}`,
      );
      assert.equal(
        (await page.locator('[data-testid="order-charged-total"]').textContent())?.trim(),
        "$66.84",
        "post-submit price tick mutated the displayed charged total",
      );
      assert.equal(
        (await page.locator('[data-testid="order-receipt-id"]').textContent())?.trim(),
        receiptIdBefore,
        "post-submit price tick mutated the receipt id",
      );

      await page.locator('[data-testid="order-duplicate-submit-btn"]').click();
      await page.locator('[data-testid="order-duplicate-submit-btn"]').click();
      await page.locator('[data-testid="order-duplicate-notice"]').waitFor({ state: "visible" });
      assert.match(
        (await page.locator('[data-testid="order-submit-count"]').textContent()) ?? "",
        /\b1\b/,
      );
      assert.match(
        (await page.locator('[data-testid="order-blocked-count"]').textContent()) ?? "",
        /2 blocked/,
      );
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("login workflow exercises password reveal, validation focus, pending/retry, and never persists passwords", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const secret = "Sup3rS3cret!Pass99";
    const { context, page } = await openWorkflows(browser, server.origin, "wf-login", errors);
    try {
      await page.locator('[data-testid="wf-tab-login"]').click();
      await page.locator('[data-testid="login-email"]').waitFor({ state: "visible" });
      const formMethod = await page
        .locator('[data-testid="login-workflow"] form')
        .getAttribute("method");
      assert.equal(
        formMethod?.toLowerCase(),
        "post",
        "login form must explicitly submit via POST",
      );

      // Empty submit focuses the first invalid field.
      await page.locator('[data-testid="login-submit"]').click();
      await page.locator('[data-testid="login-error-summary"]').waitFor({ state: "visible" });
      assert.equal(
        await page.evaluate(() => document.activeElement?.id ?? ""),
        "wf-login-email",
      );

      await page.locator('[data-testid="login-email"]').fill("ada@example.com");
      await page.locator('[data-testid="login-password"]').fill(secret);

      const toggle = page.locator('[data-testid="login-reveal-toggle"]');
      await toggle.click();
      assert.equal(await toggle.getAttribute("aria-pressed"), "true");
      assert.equal(await page.locator('[data-testid="login-password"]').getAttribute("type"), "text");
      await toggle.click();
      assert.equal(await toggle.getAttribute("aria-pressed"), "false");
      assert.equal(
        await page.locator('[data-testid="login-password"]').getAttribute("type"),
        "password",
      );

      // Pending scenario -> disabled/busy submit -> deterministic failure focuses error summary -> retry preserves email.
      await page.locator('[data-testid="login-scenario-pending"]').click();
      await page.locator('[data-testid="login-submit"]').click();
      await page.waitForFunction(() => {
        const btn = document.querySelector('[data-testid="login-submit"]');
        return (
          btn?.getAttribute("aria-busy") === "true" &&
          btn?.getAttribute("aria-disabled") === "true"
        );
      });

      await page.locator('[data-testid="login-resolve-fail"]').click();
      await page.locator('[data-testid="login-error-summary"]').waitFor({ state: "visible" });
      await page.waitForFunction(
        () => document.activeElement?.id === "wf-login-error-summary",
        undefined,
        { timeout: 5000 },
      );

      await page.locator('[data-testid="login-retry"]').click();
      assert.equal(await page.locator('[data-testid="login-email"]').inputValue(), "ada@example.com");

      const leaked = await page.evaluate((pw) => {
        const ls = JSON.stringify(localStorage);
        const ss = JSON.stringify(sessionStorage);
        return ls.includes(pw) || ss.includes(pw) || window.location.href.includes(pw);
      }, secret);
      assert.equal(leaked, false, "password must never be persisted to storage or URL");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("multi-step form advances StepIndicator progress and clears confirmation on edit-back", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(
      browser,
      server.origin,
      "wf-multi-step-progress",
      errors,
    );
    try {
      await page.locator('[data-testid="wf-tab-multi-step"]').click();
      await page.locator('[data-testid="msf-name"]').waitFor({ state: "visible" });

      const progressBar = page.locator('[role="progressbar"][aria-label="Step progress"]');
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "33");

      await page.locator('[data-testid="msf-name"]').fill("Ada Lovelace");
      await page.locator('[data-testid="msf-email"]').fill("ada@example.com");
      await page.locator('[data-testid="msf-next"]').click();
      await page.locator('[data-testid="msf-street"]').waitFor({ state: "visible" });
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "67");

      await page.locator('[data-testid="msf-street"]').fill("1450 Market St");
      await page.locator('[data-testid="msf-city"]').fill("San Francisco");
      await page.locator('[data-testid="msf-next"]').click();
      await page.locator('[data-testid="msf-review-summary"]').waitFor({ state: "visible" });
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "100");

      const confirm = page.locator('[data-testid="msf-confirm-checkbox"]');
      await confirm.click();
      assert.equal(await confirm.getAttribute("aria-checked"), "true");

      // Navigating back from Review to edit clears confirmation while keeping draft fields.
      await page.locator('[data-testid="msf-jump-step-0"]').click();
      await page.locator('[data-testid="msf-name"]').waitFor({ state: "visible" });
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "33");
      assert.equal(await page.locator('[data-testid="msf-name"]').inputValue(), "Ada Lovelace");
      assert.equal(await page.locator('[data-testid="msf-email"]').inputValue(), "ada@example.com");

      await page.locator('[data-testid="msf-next"]').click();
      await page.locator('[data-testid="msf-street"]').waitFor({ state: "visible" });
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "67");
      assert.equal(await page.locator('[data-testid="msf-street"]').inputValue(), "1450 Market St");

      await page.locator('[data-testid="msf-next"]').click();
      await page.locator('[data-testid="msf-review-summary"]').waitFor({ state: "visible" });
      assert.equal(await progressBar.getAttribute("aria-valuenow"), "100");
      assert.equal(await confirm.getAttribute("aria-checked"), "false");
      assert.equal(await confirm.getAttribute("data-state"), "unchecked");

      // Submitting without re-confirming must be blocked with the error summary.
      await page.locator('[data-testid="msf-submit"]').click();
      await page.locator('[data-testid="msf-error-summary"]').waitFor({ state: "visible" });
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("narrow 390x844 mobile viewport renders all 4 workflows with zero horizontal overflow", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;
    const errors = [];
    const { context, page } = await openWorkflows(
      browser,
      server.origin,
      "wf-mobile-390",
      errors,
      {
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        isMobile: true,
      },
    );
    try {
      const checkOverflow = async (label) => {
        const metrics = await page.evaluate(() => ({
          scrollWidth: document.documentElement.scrollWidth,
          innerWidth: window.innerWidth,
        }));
        assert.ok(
          metrics.scrollWidth <= metrics.innerWidth,
          `${label} overflowed horizontally: scrollWidth=${metrics.scrollWidth} > innerWidth=${metrics.innerWidth}`,
        );
      };

      await checkOverflow("dashboard-chart");
      await page.locator('[data-testid="dashboard-view-table"]').tap();
      await page.locator('[data-testid="dashboard-chart-table"]').waitFor({ state: "visible" });
      await checkOverflow("dashboard-table");

      await page.locator('[data-testid="wf-tab-order"]').tap();
      await page.locator('[data-testid="order-price-input-0"]').waitFor({ state: "visible" });
      await checkOverflow("order");

      await page.locator('[data-testid="wf-tab-login"]').tap();
      await page.locator('[data-testid="login-email"]').waitFor({ state: "visible" });
      await checkOverflow("login");

      await page.locator('[data-testid="wf-tab-multi-step"]').tap();
      await page.locator('[data-testid="msf-name"]').waitFor({ state: "visible" });
      await checkOverflow("multi-step-form");
    } finally {
      await context.close();
    }
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
