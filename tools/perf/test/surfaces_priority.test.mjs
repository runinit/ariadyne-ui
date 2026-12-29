// Browser regression suite for Wave 10C priority fixes:
//   1. Nested light-in-dark & dark-in-light ThemeScope isolation on /embed/?name=appearance&mode=dark
//      and /docs/appearance (Badge, Card, EmptyState, ButtonGroup, Button).
//   2. ThemeScope restores saved density and motion from ThemePreferences via localStorage.
//   3. Table responds to Density::Compact (--table-head 36px / --table-row 44px) while keeping
//      >= 44px touch targets on mobile.
//   4. Scope-level ThemeScope { surface: cut_diagonal(8.0) } propagates to Button, Card, Badge,
//      Input, Tabs, DialogContent, and watchlist row DropdownMenuContent while preserving
//      #wf-watchlist-order-price DOM identity, value, caret, and focus, plus NumericText,
//      ChangeIndicator, and watchlist-exec-tone.
//   5. WebGL2 priority yield pauses ShapeScene rAF draws while modal Dialog is open and resumes
//      cleanly on close with zero context loss or GL errors.
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html
// and embed/index.html). When unset and DOCS_REQUIRED is not set, probes ONLY this
// checkout's mirror via tools/mirror.sh --path (no cross-checkout cache scan) and
// skips cleanly for unit-only runs.
// Set DOCS_REQUIRED=1 for explicit release validation.

import assert from "node:assert/strict";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

describe("Wave 10C surface inheritance, nested mode isolation, density tables, and WebGL yield", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[surfaces_priority] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("nested light-in-dark and dark-in-light ThemeScopes isolate component colours", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      const verifyIsolation = async (scope, label) => {
        await scope.locator('[data-testid="nested-mode-isolation"]').waitFor({
          state: "visible",
          timeout: 10000,
        });

        const styles = await scope.evaluate(() => {
          const read = (testId) => {
            const el = document.querySelector(`[data-testid="${testId}"]`);
            if (!el) return null;
            const cs = getComputedStyle(el);
            return {
              color: cs.color,
              backgroundColor: cs.backgroundColor,
            };
          };
          return {
            lightInDarkMode:
              document.querySelector('[data-testid="light-in-dark-scope"]')?.getAttribute("data-mode") ??
              null,
            darkInLightMode:
              document.querySelector('[data-testid="dark-in-light-scope"]')?.getAttribute("data-mode") ??
              null,
            ref: {
              badgePinkSoft: read("ref-badge-pink-soft"),
              badgeDashed: read("ref-badge-dashed"),
              cardCream: read("ref-card-cream"),
              emptyPartial: read("ref-empty-partial"),
              btngroupActive: read("ref-btngroup-active"),
              btnPrimary: read("ref-btn-primary"),
            },
            lid: {
              badgePinkSoft: read("lid-badge-pink-soft"),
              badgeDashed: read("lid-badge-dashed"),
              cardCream: read("lid-card-cream"),
              emptyPartial: read("lid-empty-partial"),
              btngroupActive: read("lid-btngroup-active"),
            },
            dil: {
              badgePinkSoft: read("dil-badge-pink-soft"),
              cardCream: read("dil-card-cream"),
              btnPrimary: read("dil-btn-primary"),
            },
          };
        });

        assert.equal(styles.lightInDarkMode, "light", `${label}: expected light-in-dark mode="light"`);
        assert.equal(styles.darkInLightMode, "dark", `${label}: expected dark-in-light mode="dark"`);

        for (const key of [
          "badgePinkSoft",
          "badgeDashed",
          "cardCream",
          "emptyPartial",
          "btngroupActive",
        ]) {
          assert.ok(styles.ref[key], `${label}: missing ref.${key}`);
          assert.ok(styles.lid[key], `${label}: missing lid.${key}`);
          assert.equal(
            styles.lid[key].color,
            styles.ref[key].color,
            `${label}: lid.${key} color (${styles.lid[key].color}) must match light ref (${styles.ref[key].color})`,
          );
          assert.equal(
            styles.lid[key].backgroundColor,
            styles.ref[key].backgroundColor,
            `${label}: lid.${key} backgroundColor (${styles.lid[key].backgroundColor}) must match light ref (${styles.ref[key].backgroundColor})`,
          );
        }

        assert.ok(styles.dil.badgePinkSoft, `${label}: missing dil.badgePinkSoft`);
        assert.ok(styles.dil.btnPrimary, `${label}: missing dil.btnPrimary`);
        assert.ok(
          styles.dil.badgePinkSoft.color !== styles.ref.badgePinkSoft.color ||
            styles.dil.badgePinkSoft.backgroundColor !== styles.ref.badgePinkSoft.backgroundColor,
          `${label}: dil-badge-pink-soft must differ from light ref`,
        );
        assert.ok(
          styles.dil.btnPrimary.color !== styles.ref.btnPrimary.color ||
            styles.dil.btnPrimary.backgroundColor !== styles.ref.btnPrimary.backgroundColor,
          `${label}: dil-btn-primary must differ from light ref`,
        );
      };

      const page = await context.newPage();
      attachErrorCollectors(page, "nested-mode-isolation-embed", errors);
      await page.goto(`${server.origin}/embed/?name=appearance&mode=dark`, {
        waitUntil: "domcontentloaded",
      });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await verifyIsolation(page.mainFrame(), "embed-dark");

      await page.goto(`${server.origin}/docs/appearance`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
      const embedFrame = await getMainEmbedFrame(page);
      assert.ok(embedFrame, "Expected main embed frame on /docs/appearance");
      await verifyIsolation(embedFrame, "docs-appearance");
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("ThemeScope restores saved density and motion from ThemePreferences", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      await context.addInitScript(() => {
        if (localStorage.getItem("ariadyne-test-scope-prefs") === null) {
          localStorage.setItem(
            "ariadyne-test-scope-prefs",
            JSON.stringify({
              v: 1,
              light: "tide-light",
              dark: "tide-dark",
              contrast: 70,
              density: "compact",
              motion: "reduced",
            }),
          );
        }
      });

      const page = await context.newPage();
      attachErrorCollectors(page, "persisted-scope-prefs", errors);
      await page.goto(`${server.origin}/embed/?name=appearance&mode=light`, {
        waitUntil: "domcontentloaded",
      });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      const scope = page.locator('[data-testid="persisted-theme-scope"]');
      await scope.waitFor({ state: "visible", timeout: 10000 });
      await page.waitForFunction(
        () => {
          const el = document.querySelector('[data-testid="persisted-theme-scope"]');
          return (
            el?.getAttribute("data-theme") === "tide" &&
            el?.getAttribute("data-density") === "compact" &&
            el?.getAttribute("data-motion-policy") === "reduced"
          );
        },
        undefined,
        { timeout: 5000 },
      );

      const attrs = await scope.evaluate((el) => ({
        theme: el.getAttribute("data-theme"),
        density: el.getAttribute("data-density"),
        motionPolicy: el.getAttribute("data-motion-policy"),
        flow: el.getAttribute("data-flow"),
        motion: el.getAttribute("data-motion"),
      }));
      assert.deepEqual(attrs, {
        theme: "tide",
        density: "compact",
        motionPolicy: "reduced",
        flow: "off",
        motion: "off",
      });
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Table responds to Density::Compact while preserving touch-safe mobile targets", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Desktop Standard -> Compact table density verification.
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "table-density-desktop", errors);
      await page.goto(`${server.origin}/workflows`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 1 });

      // Switch metrics panel to Table so both default Table (dashboard-chart-table) and Ledger
      // Table (dashboard-rows-table) are mounted on the Dashboard tab.
      await page.locator('[data-testid="dashboard-view-table"]').click();
      await page.locator('[data-testid="dashboard-chart-table"]').waitFor({
        state: "visible",
        timeout: 5000,
      });

      const readTableMetrics = () =>
        page.evaluate(() => {
          const scope = document.querySelector('[data-testid="wf-theme-scope"]');
          const scopeCs = scope ? getComputedStyle(scope) : null;
          const chartHead = document.querySelector(
            '[data-testid="dashboard-chart-table"] [data-slot="table-head"]',
          );
          const chartCell = document.querySelector(
            '[data-testid="dashboard-chart-table"] [data-slot="table-cell"]',
          );
          const rowsHead = document.querySelector(
            '[data-testid="dashboard-rows-table"] [data-slot="table-head"]',
          );
          const rowsCell = document.querySelector(
            '[data-testid="dashboard-rows-table"] [data-slot="table-cell"]',
          );
          return {
            density: scope?.getAttribute("data-density") ?? null,
            tableHeadVar: scopeCs?.getPropertyValue("--table-head").trim() ?? null,
            tableRowVar: scopeCs?.getPropertyValue("--table-row").trim() ?? null,
            chartHeadHeight: chartHead?.getBoundingClientRect().height ?? 0,
            chartCellHeight: chartCell?.getBoundingClientRect().height ?? 0,
            rowsHeadHeight: rowsHead?.getBoundingClientRect().height ?? 0,
            rowsCellHeight: rowsCell?.getBoundingClientRect().height ?? 0,
          };
        });

      const standard = await readTableMetrics();
      assert.equal(standard.density, "standard");
      assert.equal(standard.tableHeadVar, "44px");
      assert.equal(standard.tableRowVar, "60px");
      assert.equal(Math.round(standard.chartHeadHeight), 44);
      assert.equal(Math.round(standard.chartCellHeight), 60);
      assert.equal(Math.round(standard.rowsHeadHeight), 44);

      await page.locator('[data-testid="wf-density-compact"]').click();
      await page.waitForFunction(
        () =>
          document.querySelector('[data-testid="wf-theme-scope"]')?.getAttribute("data-density") ===
          "compact",
        undefined,
        { timeout: 5000 },
      );

      const compact = await readTableMetrics();
      assert.equal(compact.density, "compact");
      assert.equal(compact.tableHeadVar, "36px");
      assert.equal(compact.tableRowVar, "44px");
      assert.ok(
        compact.chartHeadHeight < 44 && Math.round(compact.chartHeadHeight) === 36,
        `Expected compact table-head height 36px (<44px), got ${compact.chartHeadHeight}`,
      );
      assert.ok(
        compact.chartCellHeight < 60 && Math.round(compact.chartCellHeight) === 44,
        `Expected compact table-cell height 44px (<60px), got ${compact.chartCellHeight}`,
      );
      assert.ok(
        compact.rowsHeadHeight < 44 && Math.round(compact.rowsHeadHeight) === 36,
        `Expected compact ledger table-head height 36px (<44px), got ${compact.rowsHeadHeight}`,
      );
      // Ledger cells contain a 44px-tall Checkbox target; under border-collapse, the 1px
      // border-bottom yields 45px in Compact (down from 54px in Standard).
      assert.ok(
        compact.rowsCellHeight < standard.rowsCellHeight &&
          Math.round(compact.rowsCellHeight) >= 44 &&
          Math.round(compact.rowsCellHeight) <= 45,
        `Expected compact ledger table-cell height 44-45px (<${standard.rowsCellHeight}px), got ${compact.rowsCellHeight}`,
      );
    } finally {
      await context.close();
    }

    // 2. Mobile touch context keeps >= 44px cells and interactive buttons under Compact density.
    const touchCtx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await touchCtx.newPage();
      attachErrorCollectors(page, "table-density-touch", errors);
      await page.goto(`${server.origin}/workflows`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 1 });

      await page.locator('[data-testid="wf-density-compact"]').tap();
      await page.waitForFunction(
        () =>
          document.querySelector('[data-testid="wf-theme-scope"]')?.getAttribute("data-density") ===
          "compact",
        undefined,
        { timeout: 5000 },
      );

      const touchMetrics = await page.evaluate(() => {
        const table = document.querySelector('[data-testid="dashboard-rows-table"]');
        const cells = [...(table?.querySelectorAll('[data-slot="table-cell"]') ?? [])].map((el) =>
          el.getBoundingClientRect().height,
        );
        const buttons = [
          ...(table?.querySelectorAll(
            '[data-slot="table-head"] button, [data-slot="table-cell"] button',
          ) ?? []),
        ].map((el) => {
          const r = el.getBoundingClientRect();
          return { width: r.width, height: r.height };
        });
        return {
          minCellHeight: Math.min(...cells),
          buttonCount: buttons.length,
          minButtonHeight: Math.min(...buttons.map((b) => b.height)),
          minButtonWidth: Math.min(...buttons.map((b) => b.width)),
        };
      });
      assert.ok(
        touchMetrics.minCellHeight >= 44,
        `Expected mobile touch table-cell height >= 44px, got ${touchMetrics.minCellHeight}`,
      );
      assert.ok(touchMetrics.buttonCount > 0, "Expected interactive buttons inside table cells");
      assert.ok(
        touchMetrics.minButtonHeight >= 44 && touchMetrics.minButtonWidth >= 44,
        `Expected touch table buttons >= 44x44, got ${touchMetrics.minButtonWidth}x${touchMetrics.minButtonHeight}`,
      );
    } finally {
      await touchCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("ThemeScope cut surface propagates across controls and overlays while retaining watchlist input, financial typography, and execution tone", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "scope-surface-propagation", errors);
      await page.goto(`${server.origin}/workflows`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 1 });

      await page.locator('[data-testid="wf-tab-watchlist"]').click();
      await page.locator('[data-testid="watchlist-viewport"]').waitFor({
        state: "visible",
        timeout: 10000,
      });

      const priceInput = page.locator("#wf-watchlist-order-price");
      await priceInput.click();
      await priceInput.fill("123.");
      await page.evaluate(() => {
        const el = document.querySelector("#wf-watchlist-order-price");
        el.focus();
        el.setSelectionRange(3, 3);
        window.__watchlistPriceInput = el;
      });

      // Toggle scope-level cut_diagonal(8.0) via DOM click so focus stays on #wf-watchlist-order-price.
      await page.locator('[data-testid="wf-surface-scope-cut"]').evaluate((el) => el.click());
      await page.waitForFunction(
        () => {
          const btn = document.querySelector('[data-testid="watchlist-batch-tick"]');
          return btn?.getAttribute("data-surface-cut") === "true";
        },
        undefined,
        { timeout: 5000 },
      );

      const state = await page.evaluate(() => {
        const priceEl = document.querySelector("#wf-watchlist-order-price");
        const inputSurface = priceEl?.closest('[data-slot="input-surface"]');
        const button = document.querySelector('[data-testid="watchlist-batch-tick"]');
        const card = document.querySelector('[data-testid="watchlist-order-ticket"]');
        const badge = document.querySelector('[data-testid="watchlist-tick-count"]');
        const tab = document.querySelector('[data-testid="wf-tab-watchlist"]');
        const numeric = document.querySelector('[data-slot="numeric-text"]');
        const change = document.querySelector(
          '[data-testid="watchlist-viewport"] [data-slot="change-indicator"]',
        );
        const execTone = document.querySelector('[data-testid="watchlist-exec-tone"]');
        const scope = document.querySelector('[data-testid="wf-theme-scope"]');

        const readSurface = (el) =>
          el
            ? {
                cut: el.getAttribute("data-surface-cut"),
                role: el.getAttribute("data-surface-role"),
                hasFace: Boolean(el.querySelector('[data-slot="surface-face"]')),
              }
            : null;

        return {
          price: {
            sameNode: Boolean(priceEl && priceEl === window.__watchlistPriceInput),
            value: priceEl?.value ?? null,
            selectionStart: priceEl?.selectionStart ?? null,
            selectionEnd: priceEl?.selectionEnd ?? null,
            focused: priceEl === document.activeElement,
          },
          button: readSurface(button),
          card: readSurface(card),
          badge: readSurface(badge),
          inputSurface: readSurface(inputSurface),
          tab: readSurface(tab),
          numericFontVariant: numeric ? getComputedStyle(numeric).fontVariantNumeric : null,
          change: change
            ? {
                direction: change.getAttribute("data-direction"),
                hasIcon: Boolean(change.querySelector("svg.v-change__icon")),
                srText: change.querySelector(".v-change__sr")?.textContent?.trim() ?? null,
                valueText: change.querySelector(".v-change__value")?.textContent?.trim() ?? null,
                color: getComputedStyle(change).color,
                scopeTextColor: scope ? getComputedStyle(scope).color : null,
              }
            : null,
          execTone: execTone
            ? {
                tone: execTone.getAttribute("data-exec-tone"),
                color: getComputedStyle(execTone).color,
                backgroundColor: getComputedStyle(execTone).backgroundColor,
              }
            : null,
        };
      });

      assert.deepEqual(state.price, {
        sameNode: true,
        value: "123.",
        selectionStart: 3,
        selectionEnd: 3,
        focused: true,
      });

      for (const [label, expectedRole, target] of [
        ["Button", "action", state.button],
        ["Card", "panel", state.card],
        ["Badge", "badge", state.badge],
        ["Input", "field", state.inputSurface],
        ["Tabs", "action", state.tab],
      ]) {
        assert.ok(target, `Expected ${label} surface element`);
        assert.equal(target.cut, "true", `${label} must inherit data-surface-cut="true"`);
        assert.equal(target.role, expectedRole, `${label} must emit data-surface-role="${expectedRole}"`);
        assert.equal(target.hasFace, true, `${label} must render [data-slot="surface-face"]`);
      }

      assert.ok(
        state.numericFontVariant && state.numericFontVariant.includes("tabular-nums"),
        `Expected NumericText tabular-nums, got ${state.numericFontVariant}`,
      );
      assert.ok(state.change, "Expected ChangeIndicator in watchlist row");
      assert.equal(state.change.hasIcon, true, "Expected ChangeIndicator icon");
      assert.ok(
        state.change.srText && ["Up", "Down", "Unchanged"].includes(state.change.srText),
        `Unexpected ChangeIndicator sr text: ${state.change.srText}`,
      );
      if (state.change.direction === "up" || state.change.direction === "down") {
        assert.match(
          state.change.valueText ?? "",
          /^[+-]/,
          `Expected signed value for ${state.change.direction} ChangeIndicator, got ${state.change.valueText}`,
        );
        assert.notEqual(
          state.change.color,
          state.change.scopeTextColor,
          "Expected directional ChangeIndicator to use market colour rather than plain body ink",
        );
      }
      assert.ok(state.execTone?.tone, "Expected watchlist-exec-tone data-exec-tone");

      // Watchlist row DropdownMenuContent inherits overlay cut geometry.
      await page.locator('[data-testid="watchlist-row-menu-inst-00000"]').click();
      const rowMenu = page.locator(
        '[data-testid="watchlist-row-menu-content-inst-00000"][data-state="open"]',
      );
      await rowMenu.waitFor({ state: "visible", timeout: 5000 });
      const menuAttrs = await rowMenu.evaluate((el) => ({
        slot: el.getAttribute("data-slot"),
        cut: el.getAttribute("data-surface-cut"),
        role: el.getAttribute("data-surface-role"),
        hasFace: Boolean(el.querySelector('[data-slot="surface-face"]')),
      }));
      assert.deepEqual(menuAttrs, {
        slot: "dropdown-menu-content",
        cut: "true",
        role: "overlay",
        hasFace: true,
      });
      await page.keyboard.press("Escape");
      await rowMenu.waitFor({ state: "hidden", timeout: 5000 });

      // Scope modal DialogContent inherits overlay cut geometry.
      await page.locator('[data-testid="wf-scope-dialog-trigger"]').click();
      const dialog = page.locator('[data-testid="wf-scope-dialog-content"][data-state="open"]');
      await dialog.waitFor({ state: "visible", timeout: 5000 });
      const dialogAttrs = await dialog.evaluate((el) => ({
        cut: el.getAttribute("data-surface-cut"),
        role: el.getAttribute("data-surface-role"),
        hasFace: Boolean(el.querySelector('[data-slot="surface-face"]')),
      }));
      assert.deepEqual(dialogAttrs, {
        cut: "true",
        role: "overlay",
        hasFace: true,
      });
      await page.locator('[data-testid="wf-scope-dialog-close"]').click();
      await dialog.waitFor({ state: "hidden", timeout: 5000 });
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("WebGL2 ShapeScene yields rAF draws while modal Dialog is open and resumes on close", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
      reducedMotion: "no-preference",
    });
    try {
      await context.addInitScript(() => {
        const stats = (window.__glStats = {
          draws: 0,
          glErrors: 0,
          contextLost: 0,
        });
        window.addEventListener(
          "webglcontextlost",
          () => {
            stats.contextLost += 1;
          },
          true,
        );
        if (typeof WebGL2RenderingContext !== "undefined") {
          const proto = WebGL2RenderingContext.prototype;
          for (const method of ["drawArrays", "drawElements"]) {
            const orig = proto[method];
            if (typeof orig !== "function") continue;
            proto[method] = function (...args) {
              stats.draws += 1;
              const result = orig.apply(this, args);
              if (typeof this.getError === "function" && this.getError() !== 0) {
                stats.glErrors += 1;
              }
              return result;
            };
          }
        }
      });

      const page = await context.newPage();
      attachErrorCollectors(page, "webgl-priority-yield", errors);
      await page.goto(`${server.origin}/embed/?name=shape-scene&mode=light`, {
        waitUntil: "domcontentloaded",
      });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      await page.locator('[data-slot="shape-scene"][data-renderer="webgl"]').waitFor({
        state: "visible",
        timeout: 15000,
      });
      await page.waitForFunction(
        () => (window.__glStats?.draws ?? 0) >= 3,
        undefined,
        { timeout: 10000 },
      );

      await page.locator('[data-testid="webgl-yield-dialog-trigger"]').click();
      const dialog = page.locator('[data-testid="webgl-yield-dialog-content"]');
      await dialog.waitFor({ state: "visible", timeout: 5000 });

      // Wait for any in-flight rAF frame to finish before snapshotting drawsAtOpen.
      await page.waitForTimeout(120);
      const atOpen = await page.evaluate(() => ({ ...window.__glStats }));

      await page.waitForTimeout(450);
      const whileOpen = await page.evaluate(() => ({ ...window.__glStats }));
      assert.equal(
        whileOpen.draws,
        atOpen.draws,
        `Expected WebGL2 draws to pause while modal Dialog is open (${atOpen.draws} -> ${whileOpen.draws})`,
      );
      assert.equal(whileOpen.contextLost, 0, "Expected zero WebGL context losses while open");
      assert.equal(whileOpen.glErrors, 0, "Expected zero WebGL errors while open");

      await page.locator('[data-testid="webgl-yield-dialog-close"]').click();
      await dialog.waitFor({ state: "hidden", timeout: 5000 });

      await page.waitForTimeout(450);
      const afterClose = await page.evaluate(() => ({ ...window.__glStats }));
      assert.ok(
        afterClose.draws > atOpen.draws + 2,
        `Expected WebGL2 draws to resume after modal close (${atOpen.draws} -> ${afterClose.draws})`,
      );
      assert.equal(afterClose.contextLost, 0, "Expected zero WebGL context losses after close");
      assert.equal(afterClose.glErrors, 0, "Expected zero WebGL errors after close");
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
