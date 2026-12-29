// Browser hydration, preference migration, nested ThemeScope isolation, and typed
// PreviewPresentation postMessage regression tests for ARIADYNE Slice 2A.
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
import { isReleaseValidationRequired, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");
const PRESENTATION_PREFIX = "ariadyne-embed-presentation:";

function requireOrSkipBundle(t, bundle) {
  if (bundle) return false;
  if (isReleaseValidationRequired()) {
    assert.fail("DOCS_REQUIRED is set, so missing docs bundle cannot be skipped");
  }
  t.skip("No checkout docs bundle found; set DOCS_PUBLIC_DIR");
  return true;
}

describe("Slice 2A theme scope hydration and typed preview presentation", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[theme_scope_hydration] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("saved v1 preferences apply by mode and legacy cojeev-appearance migrates cleanly", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Legacy cojeev-appearance migration.
    const legacyCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      await legacyCtx.addInitScript(() => {
        if (window.top !== window) return;
        if (
          localStorage.getItem("ariadyne-theme") === null &&
          localStorage.getItem("cojeev-appearance") === null
        ) {
          localStorage.setItem(
            "cojeev-appearance",
            JSON.stringify({ palette: "tide", contrast: 80 }),
          );
        }
      });
      const page = await legacyCtx.newPage();
      attachErrorCollectors(page, "legacy-migration", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      await page.waitForFunction(
        () =>
          document.documentElement.getAttribute("data-palette") === "tide" &&
          Boolean(localStorage.getItem("ariadyne-theme")),
        undefined,
        { timeout: 10000 },
      );

      const legacyState = await page.evaluate(() => {
        const root = document.documentElement;
        const mode = root.getAttribute("data-mode") || "light";
        const canvas = getComputedStyle(root).getPropertyValue("--v-canvas").trim().toLowerCase();
        const raw = localStorage.getItem("ariadyne-theme");
        return { mode, canvas, raw, parsed: raw ? JSON.parse(raw) : null };
      });

      const expectedCanvas = legacyState.mode === "dark" ? "#101b24" : "#f1f6f9";
      assert.equal(
        legacyState.canvas,
        expectedCanvas,
        `Expected Tide canvas ${expectedCanvas} in ${legacyState.mode} mode, got ${legacyState.canvas}`,
      );
      assert.ok(legacyState.raw, "Expected migrated ariadyne-theme localStorage entry");
      assert.equal(legacyState.parsed.v, 1);
      assert.equal(legacyState.parsed.light, "tide-light");
      assert.equal(legacyState.parsed.dark, "tide-dark");
      assert.equal(legacyState.parsed.contrast, 80);
      assert.equal(legacyState.raw.includes("--v-"), false);
      assert.equal(legacyState.raw.includes("--chart-"), false);
      for (const key of Object.keys(legacyState.parsed)) {
        assert.ok(
          !key.startsWith("--v-") && !key.startsWith("--chart-"),
          `Migrated preferences must not persist token key ${key}`,
        );
      }
    } finally {
      await legacyCtx.close();
    }

    // 2. Saved compact v1 preferences (Rosé Pine Dawn light -> Moon dark).
    const savedCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      await savedCtx.addInitScript(() => {
        if (window.top !== window) return;
        if (localStorage.getItem("ariadyne-theme") === null) {
          localStorage.setItem(
            "ariadyne-theme",
            JSON.stringify({
              v: 1,
              light: "rose-pine-dawn",
              dark: "rose-pine-moon",
              contrast: 65,
            }),
          );
        }
      });
      const page = await savedCtx.newPage();
      attachErrorCollectors(page, "saved-v1", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      await page.waitForFunction(
        () => document.documentElement.getAttribute("data-variant") === "rose-pine-dawn",
        undefined,
        { timeout: 10000 },
      );

      const lightCanvas = await page.evaluate(() =>
        getComputedStyle(document.documentElement).getPropertyValue("--v-canvas").trim().toLowerCase(),
      );
      assert.equal(lightCanvas, "#faf4ed", `Expected Rosé Pine Dawn canvas, got ${lightCanvas}`);

      await page.evaluate(() => {
        document.documentElement.setAttribute("data-mode", "dark");
      });
      await page.waitForFunction(
        () => document.documentElement.getAttribute("data-variant") === "rose-pine-moon",
        undefined,
        { timeout: 10000 },
      );

      const darkCanvas = await page.evaluate(() =>
        getComputedStyle(document.documentElement).getPropertyValue("--v-canvas").trim().toLowerCase(),
      );
      assert.equal(darkCanvas, "#232136", `Expected Rosé Pine Moon canvas, got ${darkCanvas}`);
    } finally {
      await savedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("appearance embed preserves deterministic IDs and resolving ARIA links across fresh loads", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const summaries = [];

    for (let run = 0; run < 2; run++) {
      const context = await browser.newContext({
        viewport: { width: 1280, height: 900 },
        colorScheme: "light",
      });
      try {
        const page = await context.newPage();
        attachErrorCollectors(page, `appearance-fresh-${run}`, errors);
        await page.goto(`${server.origin}/docs/appearance`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const scope = await getMainEmbedFrame(page);
        assert.ok(scope, `run ${run}: expected main embed frame`);

        const report = await scope.evaluate(() => {
          const labels = [...document.querySelectorAll("label[for]")];
          const brokenFor = [];
          const forTargets = [];
          for (const label of labels) {
            const targetId = label.getAttribute("for") || "";
            const target = targetId ? document.getElementById(targetId) : null;
            if (!target) {
              brokenFor.push(targetId);
            } else {
              forTargets.push(target.getAttribute("role") || target.tagName.toLowerCase());
            }
          }

          const labelled = [...document.querySelectorAll("[aria-labelledby]")];
          const brokenLabelledBy = [];
          const labelledRoles = [];
          for (const el of labelled) {
            const raw = el.getAttribute("aria-labelledby") || "";
            for (const token of raw.trim().split(/\s+/).filter(Boolean)) {
              if (!document.getElementById(token)) {
                brokenLabelledBy.push({
                  host: el.getAttribute("data-slot") || el.tagName.toLowerCase(),
                  token,
                });
              }
            }
            labelledRoles.push(el.getAttribute("role") || el.tagName.toLowerCase());
          }

          return {
            labelForCount: labels.length,
            brokenFor,
            forTargets,
            labelledCount: labelled.length,
            brokenLabelledBy,
            labelledRoles,
            comboboxCount: document.querySelectorAll('[role="combobox"]').length,
            sliderCount: document.querySelectorAll('[role="slider"]').length,
          };
        });

        assert.ok(report.labelForCount > 0, `run ${run}: expected label[for] elements`);
        assert.deepEqual(report.brokenFor, [], `run ${run}: broken label[for] targets`);
        assert.ok(report.labelledCount > 0, `run ${run}: expected [aria-labelledby] elements`);
        assert.deepEqual(
          report.brokenLabelledBy,
          [],
          `run ${run}: broken aria-labelledby references`,
        );
        assert.ok(report.comboboxCount >= 1, `run ${run}: expected role="combobox"`);
        assert.ok(report.sliderCount >= 1, `run ${run}: expected role="slider"`);
        summaries.push(report);
      } finally {
        await context.close();
      }
    }

    assert.deepEqual(
      summaries[0],
      summaries[1],
      "Expected identical resolved ID/ARIA structure across two fresh loads",
    );
    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("nested ThemeScope updates stay isolated while retaining DOM, caret, open popover, and chart", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "nested-theme-scope", errors);
      await page.goto(`${server.origin}/docs/appearance`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on /docs/appearance");

      await scope.locator('[data-testid="theme-scope-showcase"]').waitFor({
        state: "visible",
        timeout: 10000,
      });

      const initial = await scope.evaluate(() => {
        const outer = document.querySelector('[data-testid="scope-outer"]');
        const inner = document.querySelector('[data-testid="scope-inner"]');
        const input = document.querySelector("#scope-retained-input");
        const chartSvg = document.querySelector('[data-testid="scope-chart"] svg');
        window.__scopeHandles = { outer, inner, input, chartSvg };
        return {
          hasAll: Boolean(outer && inner && input && chartSvg),
          outerCanvas: outer
            ? getComputedStyle(outer).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          innerCanvas: inner
            ? getComputedStyle(inner).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          outerMode: outer?.getAttribute("data-mode") ?? null,
        };
      });
      assert.equal(initial.hasAll, true, "Expected outer, inner, input, and chart SVG handles");

      const input = scope.locator("#scope-retained-input");
      await input.fill("hello world");
      await scope.evaluate(() => {
        const el = document.querySelector("#scope-retained-input");
        el.focus();
        el.setSelectionRange(5, 5);
      });

      await scope.locator('[data-testid="scope-popover-trigger"]').click();
      await scope.locator('[data-testid="scope-popover-content"]').waitFor({
        state: "visible",
        timeout: 5000,
      });

      // Switch outer to Rosé Pine and toggle outer mode without dispatching outside pointerdown.
      await scope.locator('[data-testid="outer-rose-pine"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        () =>
          document.querySelector('[data-testid="scope-outer"]')?.getAttribute("data-theme") ===
          "rose-pine",
        undefined,
        { timeout: 5000 },
      );
      const afterOuterRose = await scope.evaluate(() =>
        getComputedStyle(document.querySelector('[data-testid="scope-outer"]'))
          .getPropertyValue("--v-canvas")
          .trim()
          .toLowerCase(),
      );

      await scope.locator('[data-testid="outer-mode-toggle"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        (prevMode) =>
          document.querySelector('[data-testid="scope-outer"]')?.getAttribute("data-mode") !==
          prevMode,
        initial.outerMode,
        { timeout: 5000 },
      );
      const afterOuterToggle = await scope.evaluate(() =>
        getComputedStyle(document.querySelector('[data-testid="scope-outer"]'))
          .getPropertyValue("--v-canvas")
          .trim()
          .toLowerCase(),
      );
      assert.notEqual(
        afterOuterToggle,
        afterOuterRose,
        "Expected outer --v-canvas to update after toggling outer mode",
      );

      // Switch inner to custom theme, then Rosé Pine Moon.
      const beforeInnerCustom = await scope.evaluate(() => ({
        theme: document.querySelector('[data-testid="scope-inner"]')?.getAttribute("data-theme"),
        canvas: getComputedStyle(document.querySelector('[data-testid="scope-inner"]'))
          .getPropertyValue("--v-canvas")
          .trim()
          .toLowerCase(),
      }));
      await scope.locator('[data-testid="inner-custom"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        (prevTheme) =>
          document.querySelector('[data-testid="scope-inner"]')?.getAttribute("data-theme") !==
          prevTheme,
        beforeInnerCustom.theme,
        { timeout: 5000 },
      );
      const afterInnerCustom = await scope.evaluate(() => ({
        outerCanvas: getComputedStyle(document.querySelector('[data-testid="scope-outer"]'))
          .getPropertyValue("--v-canvas")
          .trim()
          .toLowerCase(),
        innerCanvas: getComputedStyle(document.querySelector('[data-testid="scope-inner"]'))
          .getPropertyValue("--v-canvas")
          .trim()
          .toLowerCase(),
      }));
      assert.equal(
        afterInnerCustom.outerCanvas,
        afterOuterToggle,
        "Inner custom theme change must not clobber outer --v-canvas",
      );
      assert.notEqual(
        afterInnerCustom.innerCanvas,
        beforeInnerCustom.canvas,
        "Expected inner --v-canvas to update on inner-custom click",
      );

      await scope.locator('[data-testid="inner-rose-pine-moon"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        () =>
          document.querySelector('[data-testid="scope-inner"]')?.getAttribute("data-variant") ===
          "rose-pine-moon",
        undefined,
        { timeout: 5000 },
      );

      const finalState = await scope.evaluate(() => {
        const handles = window.__scopeHandles;
        const outer = document.querySelector('[data-testid="scope-outer"]');
        const inner = document.querySelector('[data-testid="scope-inner"]');
        const inputEl = document.querySelector("#scope-retained-input");
        const popover = document.querySelector('[data-testid="scope-popover-content"]');
        const chartSvg = document.querySelector('[data-testid="scope-chart"] svg');
        const popoverVisible = Boolean(
          popover &&
            getComputedStyle(popover).display !== "none" &&
            getComputedStyle(popover).visibility !== "hidden" &&
            popover.getBoundingClientRect().width > 0,
        );
        return {
          sameOuter: outer === handles.outer,
          sameInner: inner === handles.inner,
          sameInput: inputEl === handles.input,
          sameChartSvg: chartSvg === handles.chartSvg,
          inputValue: inputEl?.value ?? null,
          selectionStart: inputEl?.selectionStart ?? null,
          selectionEnd: inputEl?.selectionEnd ?? null,
          outerCanvas: outer
            ? getComputedStyle(outer).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          innerCanvas: inner
            ? getComputedStyle(inner).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          popoverVisible,
          popoverCanvas: popover
            ? getComputedStyle(popover).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
        };
      });

      assert.equal(finalState.sameOuter, true, "Expected outer scope DOM node to be retained");
      assert.equal(finalState.sameInner, true, "Expected inner scope DOM node to be retained");
      assert.equal(finalState.sameInput, true, "Expected #scope-retained-input DOM node identity");
      assert.equal(finalState.inputValue, "hello world", "Expected retained input value");
      assert.equal(finalState.selectionStart, 5, "Expected retained caret selectionStart");
      assert.equal(finalState.selectionEnd, 5, "Expected retained caret selectionEnd");
      assert.equal(finalState.sameChartSvg, true, "Expected scope chart SVG node identity");
      assert.equal(
        finalState.outerCanvas,
        afterOuterToggle,
        "Outer --v-canvas must remain unchanged after inner switches",
      );
      assert.equal(
        finalState.innerCanvas,
        "#232136",
        `Expected inner Rosé Pine Moon canvas #232136, got ${finalState.innerCanvas}`,
      );
      assert.notEqual(
        finalState.outerCanvas,
        finalState.innerCanvas,
        "Outer and inner scopes must remain strictly independent",
      );
      assert.equal(finalState.popoverVisible, true, "Expected scope popover to remain open");
      assert.equal(
        finalState.popoverCanvas,
        finalState.innerCanvas,
        "Expected open popover to inherit updated inner scope tokens",
      );
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("host to embed typed PreviewPresentation updates live without remount and rejects spoofs", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "preview-presentation", errors);
      await page.goto(`${server.origin}/docs/bar-chart`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on /docs/bar-chart");

      const firstLegend = scope.locator("button.v-chart-legend__item[aria-pressed]").first();
      await firstLegend.waitFor({ state: "visible", timeout: 10000 });
      await firstLegend.click();
      await scope.waitForFunction(
        () =>
          document
            .querySelector("button.v-chart-legend__item[aria-pressed]")
            ?.getAttribute("aria-pressed") === "false",
        undefined,
        { timeout: 5000 },
      );

      await page.evaluate(() => {
        const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
        const doc = iframe?.contentDocument ?? null;
        window.__embedCheck = {
          iframe,
          doc,
          svg: doc?.querySelector('[data-slot="chart-plot"] svg') ?? null,
        };
      });

      // Host cycle: Auto -> Dark.
      await page.locator('[aria-label^="Preview theme:"]').first().click();
      await scope.waitForFunction(
        () => document.documentElement.getAttribute("data-mode") === "dark",
        undefined,
        { timeout: 5000 },
      );

      const afterThemeSwitch = await page.evaluate(() => {
        const check = window.__embedCheck;
        const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
        const doc = iframe?.contentDocument ?? null;
        const svg = doc?.querySelector('[data-slot="chart-plot"] svg') ?? null;
        const legendPressed =
          doc
            ?.querySelector("button.v-chart-legend__item[aria-pressed]")
            ?.getAttribute("aria-pressed") ?? null;
        return {
          sameDocument: Boolean(check.doc && doc === check.doc),
          sameSvg: Boolean(check.svg && svg === check.svg),
          legendPressed,
          mode: doc?.documentElement?.getAttribute("data-mode") ?? null,
          variant: doc?.documentElement?.getAttribute("data-variant") ?? null,
          contrast: doc?.documentElement?.getAttribute("data-contrast") ?? null,
        };
      });

      assert.equal(afterThemeSwitch.sameDocument, true, "Preview theme switch must not remount iframe");
      assert.equal(afterThemeSwitch.sameSvg, true, "Preview theme switch must retain chart SVG node");
      assert.equal(
        afterThemeSwitch.legendPressed,
        "false",
        "Preview theme switch must preserve toggled legend state",
      );

      // Dispatch spoofed typed presentation messages directly at the iframe window.
      await scope.evaluate((prefix) => {
        const validPayload = {
          v: 1,
          mode: "light",
          light: "tide-light",
          dark: "tide-dark",
          contrast: 80,
        };
        const events = [
          // Wrong origin
          new MessageEvent("message", {
            data: prefix + JSON.stringify(validPayload),
            origin: "https://wrong.invalid",
            source: window.parent,
          }),
          // Wrong source (self instead of parent)
          new MessageEvent("message", {
            data: prefix + JSON.stringify(validPayload),
            origin: window.location.origin,
            source: window,
          }),
          // Unsupported schema version
          new MessageEvent("message", {
            data: prefix + JSON.stringify({ ...validPayload, v: 99 }),
            origin: window.location.origin,
            source: window.parent,
          }),
          // Invalid out-of-range contrast
          new MessageEvent("message", {
            data: prefix + JSON.stringify({ ...validPayload, contrast: 999 }),
            origin: window.location.origin,
            source: window.parent,
          }),
        ];
        for (const ev of events) {
          window.dispatchEvent(ev);
        }
      }, PRESENTATION_PREFIX);

      await scope.waitForTimeout(150);

      const afterSpoofs = await scope.evaluate(() => ({
        mode: document.documentElement.getAttribute("data-mode"),
        variant: document.documentElement.getAttribute("data-variant"),
        contrast: document.documentElement.getAttribute("data-contrast"),
      }));

      assert.equal(
        afterSpoofs.mode,
        afterThemeSwitch.mode,
        "Spoofed presentation messages must not change data-mode",
      );
      assert.equal(
        afterSpoofs.variant,
        afterThemeSwitch.variant,
        "Spoofed presentation messages must not change data-variant",
      );
      assert.equal(
        afterSpoofs.contrast,
        afterThemeSwitch.contrast,
        "Spoofed presentation messages must not change data-contrast",
      );
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
