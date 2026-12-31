// Browser regression suite for ARIADYNE Slice 2B:
//   1. Cut-corner Button geometry, LTR/RTL mirroring, clamping, native hit bounds,
//      unclipped :focus-visible ring, touch targets, and reduced-motion stillness.
//   2. Live ButtonGroup soft -> square radius toggling on .v-glide__pill and Tabs
//      Notebook / Underline deliberate indicators.
//   3. BentoBuilder live label edit, Rust/Dioxus RSX export (no React JSX), and
//      mobile touch tap-to-select + Swap with / Swap tiles.
//   4. Independent Density + Theme + Motion switching inside nested ThemeScope
//      without losing input DOM identity, value, caret, or focus, plus host
//      preview-density-toggle updates across inline and embedded stages.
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

describe("Slice 2B surface geometry, live flow radius, bento RSX export, and density/motion scopes", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[surfaces_density] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("cut-corner Button preserves rigid polygon face, LTR/RTL mirroring, clamping, native hit box, focus ring, touch size, and reduced motion", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Desktop LTR/RTL, clamping, rectangular hit bounds, and unclipped :focus-visible ring.
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
      reducedMotion: "no-preference",
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "cut-button-desktop", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      const showcase = page.locator('[data-testid="cut-surface-showcase"]');
      await showcase.waitFor({ state: "visible", timeout: 10000 });

      const inspectCutButton = async (testId) => {
        const locator = page.locator(`[data-testid="${testId}"]`);
        await locator.waitFor({ state: "visible", timeout: 5000 });
        return locator.evaluate((btn) => {
          const cs = getComputedStyle(btn);
          const face = btn.querySelector('[data-slot="surface-face"]');
          const fill = face?.querySelector(".v-surface-face__fill");
          const faceCs = face ? getComputedStyle(face) : null;
          const fillCs = fill ? getComputedStyle(fill) : null;
          const rect = btn.getBoundingClientRect();
          return {
            surfaceCut: btn.getAttribute("data-surface-cut"),
            morph: btn.getAttribute("data-morph"),
            hasStableHit: btn.hasAttribute("data-stable-hit"),
            stableHit: btn.getAttribute("data-stable-hit"),
            morphSvgs: btn.querySelectorAll("svg.v-morph").length,
            hasFace: Boolean(face),
            faceAriaHidden: face?.getAttribute("aria-hidden") ?? null,
            facePointerEvents: faceCs?.pointerEvents ?? null,
            fillClipPath: fillCs?.clipPath ?? null,
            cutTl: cs.getPropertyValue("--v-cut-tl").trim(),
            cutTr: cs.getPropertyValue("--v-cut-tr").trim(),
            cutBr: cs.getPropertyValue("--v-cut-br").trim(),
            cutBl: cs.getPropertyValue("--v-cut-bl").trim(),
            overflow: cs.overflow,
            width: rect.width,
            height: rect.height,
          };
        });
      };

      const ltr = await inspectCutButton("cut-btn-ltr");
      assert.equal(ltr.surfaceCut, "true");
      assert.equal(ltr.morph, "none");
      assert.equal(ltr.hasStableHit, true);
      assert.equal(ltr.stableHit, "");
      assert.equal(ltr.morphSvgs, 0);
      assert.equal(ltr.hasFace, true);
      assert.equal(ltr.faceAriaHidden, "true");
      assert.equal(ltr.facePointerEvents, "none");
      assert.notEqual(ltr.fillClipPath, "none");
      assert.equal(ltr.cutTr, "8px");
      assert.equal(ltr.cutTl, "0px");

      const outline = await inspectCutButton("cut-btn-outline");
      assert.equal(outline.surfaceCut, "true");
      assert.equal(outline.morph, "none");
      assert.equal(outline.hasStableHit, true);
      assert.equal(outline.morphSvgs, 0);
      assert.equal(outline.facePointerEvents, "none");
      assert.equal(outline.faceAriaHidden, "true");

      const rtl = await inspectCutButton("cut-btn-rtl");
      assert.equal(rtl.cutTl, "8px");
      assert.equal(rtl.cutTr, "0px");

      const clamped = await inspectCutButton("cut-btn-clamped");
      assert.ok(
        clamped.height < 48,
        `Expected small clamped cut button height < 48px on desktop, got ${clamped.height}`,
      );
      assert.equal(clamped.cutTr, "24px");
      assert.ok(
        clamped.fillClipPath &&
          clamped.fillClipPath !== "none" &&
          clamped.fillClipPath.includes("polygon("),
        `Expected polygon clip-path clamping on small cut button, got ${clamped.fillClipPath}`,
      );

      // Rectangular native hit bounds: clicking inside top-right chamfer corner still fires onclick.
      const ltrBtn = page.locator('[data-testid="cut-btn-ltr"]');
      await ltrBtn.scrollIntoViewIfNeeded();
      const ltrBox = await ltrBtn.boundingBox();
      assert.ok(ltrBox && ltrBox.width > 12 && ltrBox.height > 12, "Expected cut-btn-ltr box");
      assert.equal(await page.locator('[data-testid="cut-clicks"]').textContent(), "0");
      await page.mouse.click(ltrBox.x + ltrBox.width - 2, ltrBox.y + 2);
      await page.waitForFunction(
        () => document.querySelector('[data-testid="cut-clicks"]')?.textContent?.trim() === "1",
        undefined,
        { timeout: 3000 },
      );

      // Keyboard focus moves onto cut-btn-outline and activates unclipped :focus-visible ring.
      await page.keyboard.press("Tab");
      const focusState = await page.evaluate(() => {
        const active = document.activeElement;
        const cs = active ? getComputedStyle(active) : null;
        const fill = active?.querySelector('[data-slot="surface-face"] .v-surface-face__fill');
        const fillCs = fill ? getComputedStyle(fill) : null;
        return {
          testId: active?.getAttribute("data-testid") ?? null,
          outlineWidth: cs?.outlineWidth ?? null,
          overflow: cs?.overflow ?? null,
          fillClipPath: fillCs?.clipPath ?? null,
        };
      });
      assert.equal(focusState.testId, "cut-btn-outline");
      assert.equal(focusState.outlineWidth, "2px");
      assert.equal(focusState.overflow, "visible");
      assert.notEqual(focusState.fillClipPath, "none");
    } finally {
      await context.close();
    }

    // 2. Mobile touch target >= 44px on coarse pointer.
    const touchCtx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await touchCtx.newPage();
      attachErrorCollectors(page, "cut-button-touch", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await page.locator('[data-testid="cut-surface-showcase"]').waitFor({
        state: "visible",
        timeout: 10000,
      });

      for (const testId of ["cut-btn-ltr", "cut-btn-clamped"]) {
        const box = await page.locator(`[data-testid="${testId}"]`).boundingBox();
        assert.ok(box, `Expected boundingBox for ${testId}`);
        assert.ok(
          box.height >= 44 && box.width >= 44,
          `Expected touch target >= 44x44 for ${testId}, got ${box.width}x${box.height}`,
        );
      }
    } finally {
      await touchCtx.close();
    }

    // 3. Reduced-motion stillness on surface-face.
    const reducedCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      reducedMotion: "reduce",
    });
    try {
      const page = await reducedCtx.newPage();
      attachErrorCollectors(page, "cut-button-reduced", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await page.locator('[data-testid="cut-btn-ltr"]').waitFor({
        state: "visible",
        timeout: 10000,
      });

      const motion = await page.locator('[data-testid="cut-btn-ltr"]').evaluate((btn) => {
        const face = btn.querySelector('[data-slot="surface-face"]');
        const fill = face?.querySelector(".v-surface-face__fill");
        return {
          faceTransition: face ? getComputedStyle(face).transitionDuration : null,
          fillTransition: fill ? getComputedStyle(fill).transitionDuration : null,
        };
      });
      assert.equal(motion.faceTransition, "0s");
      assert.equal(motion.fillTransition, "0s");
    } finally {
      await reducedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("ButtonGroup live soft-to-square radius toggle updates .v-glide__pill and Tabs keep Notebook/Underline indicators", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "button-group-and-tabs", errors);
      await page.goto(`${server.origin}/docs/button-group`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      const groupSelector = '[data-slot="button-group"][aria-label="Schedule range"]';
      const group = page.locator(groupSelector).first();
      await group.waitFor({ state: "visible", timeout: 10000 });
      await group.locator(".v-glide__pill").waitFor({ state: "attached", timeout: 5000 });

      const readGroupState = async () =>
        group.evaluate((root) => {
          const pill = root.querySelector(".v-glide__pill");
          const items = [...root.querySelectorAll('[data-slot="button-group-item"]')];
          const pressed = items.find((el) => el.getAttribute("aria-pressed") === "true");
          const pillRect = pill?.getBoundingClientRect() ?? null;
          const groupRect = root.getBoundingClientRect();
          const pillCs = pill ? getComputedStyle(pill) : null;
          return {
            selectedText: pressed?.textContent?.trim() ?? null,
            pillBorderRadius: pillCs?.borderRadius ?? null,
            pillLeft: pillRect?.left ?? null,
            pillWidth: pillRect?.width ?? null,
            pillHeight: pillRect?.height ?? null,
            groupWidth: groupRect.width,
            groupHeight: groupRect.height,
          };
        });

      const initial = await readGroupState();
      assert.equal(initial.selectedText, "Week");
      assert.equal(initial.pillBorderRadius, "8px");

      // Toggle Soft (8px) -> Square (0px).
      const toggleBtn = page.locator('[data-testid="group-radius-toggle"]').first();
      await toggleBtn.click();
      await page.waitForFunction(
        (sel) => {
          const pill = document.querySelector(`${sel} .v-glide__pill`);
          return pill && getComputedStyle(pill).borderRadius === "0px";
        },
        groupSelector,
        { timeout: 5000 },
      );

      const squared = await readGroupState();
      assert.equal(squared.selectedText, "Week", "Week selection must persist across radius toggle");
      assert.equal(squared.pillBorderRadius, "0px");
      assert.notEqual(squared.pillBorderRadius, "999px");

      // Toggle Square (0px) -> Soft (8px) at identical dimensions.
      await toggleBtn.click();
      await page.waitForFunction(
        (sel) => {
          const pill = document.querySelector(`${sel} .v-glide__pill`);
          return pill && getComputedStyle(pill).borderRadius === "8px";
        },
        groupSelector,
        { timeout: 5000 },
      );

      const restored = await readGroupState();
      assert.equal(restored.pillBorderRadius, "8px");
      assert.ok(
        Math.abs(restored.groupWidth - initial.groupWidth) <= 1 &&
          Math.abs(restored.groupHeight - initial.groupHeight) <= 1,
        `Expected identical ButtonGroup dimensions after round-trip, got ${initial.groupWidth}x${initial.groupHeight} -> ${restored.groupWidth}x${restored.groupHeight}`,
      );

      // Select Month and verify pill travels with matching 8px radius.
      await group.locator('[data-slot="button-group-item"]', { hasText: "Month" }).click();
      await page.waitForFunction(
        ({ sel, prevLeft }) => {
          const root = document.querySelector(sel);
          const pill = root?.querySelector(".v-glide__pill");
          const month = [...(root?.querySelectorAll('[data-slot="button-group-item"]') ?? [])].find(
            (el) => el.textContent?.includes("Month"),
          );
          if (!pill || !month || month.getAttribute("aria-pressed") !== "true") return false;
          return pill.getBoundingClientRect().left > prevLeft + 10;
        },
        { sel: groupSelector, prevLeft: restored.pillLeft },
        { timeout: 5000 },
      );
      const afterMonth = await readGroupState();
      assert.equal(afterMonth.selectedText, "Month");
      assert.equal(afterMonth.pillBorderRadius, "8px");

      // Verify /docs/tabs Notebook and Underline deliberate indicators.
      await page.goto(`${server.origin}/docs/tabs`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
      const tabsScope = await getMainEmbedFrame(page);
      assert.ok(tabsScope, "Expected main embed frame on /docs/tabs");

      const notebookList = tabsScope.locator('[data-slot="tabs-list"].-notebook');
      await notebookList.waitFor({ state: "visible", timeout: 10000 });
      await notebookList.locator(".v-glide__pill").waitFor({ state: "attached", timeout: 5000 });

      const notebookState = await notebookList.evaluate((list) => {
        const pill = list.querySelector(".v-glide__pill");
        const cs = pill ? getComputedStyle(pill) : null;
        return {
          flowKind: list.getAttribute("data-flow-kind"),
          borderBottomLeftRadius: cs?.borderBottomLeftRadius ?? null,
          borderBottomRightRadius: cs?.borderBottomRightRadius ?? null,
          pillHeight: pill?.getBoundingClientRect().height ?? 0,
        };
      });
      assert.equal(notebookState.flowKind, "pill");
      assert.ok(
        notebookState.pillHeight >= 30,
        `Expected full-sheet Notebook indicator height >= 30px, got ${notebookState.pillHeight}`,
      );

      // Switch host variant picker to Underline.
      await page.locator("#studio-variant").first().click();
      const menu = page.locator('[data-slot="select-content"][data-state="open"]').first();
      await menu.waitFor({ state: "visible", timeout: 4000 });
      await menu.locator('[data-slot="select-item"]').filter({ hasText: "Underline" }).first().click();

      const underlineList = tabsScope.locator('[data-slot="tabs-list"].-underline');
      await underlineList.waitFor({ state: "visible", timeout: 5000 });
      await underlineList.locator(".v-glide__pill").waitFor({ state: "attached", timeout: 5000 });

      const underlineInitial = await underlineList.evaluate((list) => {
        const pill = list.querySelector(".v-glide__pill");
        const cs = pill ? getComputedStyle(pill) : null;
        const rect = pill?.getBoundingClientRect();
        return {
          flowKind: list.getAttribute("data-flow-kind"),
          borderRadius: cs?.borderRadius ?? null,
          height: rect?.height ?? 0,
          left: rect?.left ?? 0,
        };
      });
      assert.equal(underlineInitial.flowKind, "bar");
      assert.equal(underlineInitial.borderRadius, "2px");
      assert.ok(
        underlineInitial.height > 0 && underlineInitial.height <= 4,
        `Expected Underline bar indicator height <= 4px, got ${underlineInitial.height}`,
      );

      await underlineList.locator('[data-slot="tabs-trigger"]', { hasText: "Ideas" }).click();
      await tabsScope.waitForFunction(
        (prevLeft) => {
          const list = document.querySelector('[data-slot="tabs-list"].-underline');
          const pill = list?.querySelector(".v-glide__pill");
          const ideas = [...(list?.querySelectorAll('[data-slot="tabs-trigger"]') ?? [])].find(
            (el) => el.textContent?.includes("Ideas"),
          );
          return Boolean(
            pill &&
              ideas?.getAttribute("aria-selected") === "true" &&
              pill.getBoundingClientRect().left > prevLeft + 10,
          );
        },
        underlineInitial.left,
        { timeout: 5000 },
      );
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("BentoBuilder edits tile label, exports Rust/Dioxus RSX without React JSX, and supports mobile touch swap", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Desktop label edit + clipboard Rust RSX export.
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      await context.addInitScript(() => {
        window.__copiedTexts = [];
        const writeText = async (text) => {
          window.__copiedTexts.push(String(text));
        };
        try {
          Object.defineProperty(navigator, "clipboard", {
            configurable: true,
            value: { writeText },
          });
        } catch {
          if (navigator.clipboard) {
            navigator.clipboard.writeText = writeText;
          }
        }
      });

      const page = await context.newPage();
      attachErrorCollectors(page, "bento-builder-desktop", errors);
      await page.goto(`${server.origin}/docs/bento-builder`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on /docs/bento-builder");

      const builder = scope.locator('[data-slot="bento-builder"]');
      await builder.waitFor({ state: "visible", timeout: 10000 });

      const editedLabel = "Field Notes Export";
      const labelInput = builder.locator('input[id$="-label"]');
      await labelInput.fill(editedLabel);
      await builder.getByRole("button", { name: "Save label" }).click();

      await scope.waitForFunction(
        (expected) => {
          const firstTile = document.querySelector(".v-bento-builder__tile .v-bento__label");
          return firstTile?.textContent?.trim() === expected;
        },
        editedLabel,
        { timeout: 5000 },
      );

      await builder.getByRole("button", { name: "Copy layout" }).click();
      await scope.waitForFunction(
        () => Array.isArray(window.__copiedTexts) && window.__copiedTexts.length > 0,
        undefined,
        { timeout: 5000 },
      );

      const exported = await scope.evaluate(() => window.__copiedTexts.at(-1) ?? "");
      assert.ok(exported.includes("use ariadyne_ui::ui::{"), "Expected Rust ariadyne_ui::ui import");
      assert.ok(exported.includes("BentoGrid"), "Expected BentoGrid in exported RSX");
      assert.ok(exported.includes("BentoLayout"), "Expected BentoLayout in exported RSX");
      assert.ok(exported.includes("rsx!"), "Expected rsx! macro in exported snippet");
      assert.ok(exported.includes(editedLabel), "Expected edited tile label in exported RSX");

      for (const reactToken of [
        "import { BentoGrid",
        "export default function",
        "className",
        "@/components/ui/",
      ]) {
        assert.equal(
          exported.includes(reactToken),
          false,
          `Exported Bento snippet must not contain React JSX token ${reactToken}`,
        );
      }
    } finally {
      await context.close();
    }

    // 2. Mobile touch tap selection + Swap with / Swap tiles.
    const touchCtx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await touchCtx.newPage();
      attachErrorCollectors(page, "bento-builder-touch", errors);
      await page.goto(`${server.origin}/docs/bento-builder`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on mobile /docs/bento-builder");

      const builder = scope.locator('[data-slot="bento-builder"]');
      await builder.waitFor({ state: "visible", timeout: 10000 });

      const tiles = builder.locator(".v-bento-builder__tile");
      const firstLabelBefore = await tiles.nth(0).locator(".v-bento__label").textContent();
      const secondLabelBefore = await tiles.nth(1).locator(".v-bento__label").textContent();

      await tiles.nth(1).tap();
      await scope.waitForFunction(
        () =>
          document
            .querySelectorAll(".v-bento-builder__tile")[1]
            ?.getAttribute("aria-pressed") === "true",
        undefined,
        { timeout: 5000 },
      );

      const swapSelect = builder.locator('select[id$="-swap"]');
      const targetOption = await swapSelect.evaluate((sel) => {
        const opt = [...sel.options].find((o) => o.value !== "");
        return opt ? opt.value : "";
      });
      assert.ok(targetOption, "Expected non-empty Swap with option");
      await swapSelect.selectOption(targetOption);
      await builder.getByRole("button", { name: "Swap tiles" }).tap();

      await scope.waitForFunction(
        ({ firstBefore, secondBefore }) => {
          const labels = [...document.querySelectorAll(".v-bento-builder__tile .v-bento__label")].map(
            (el) => el.textContent?.trim(),
          );
          return labels[0] === secondBefore && labels[1] === firstBefore;
        },
        {
          firstBefore: firstLabelBefore?.trim() ?? "",
          secondBefore: secondLabelBefore?.trim() ?? "",
        },
        { timeout: 5000 },
      );
    } finally {
      await touchCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Density, Theme, and MotionPolicy switch independently without losing draft text/caret and host preview-density-toggle updates stages", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Nested ThemeScope density + theme + motion isolation on /docs/appearance.
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: false,
      isMobile: false,
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "density-motion-isolation", errors);
      await page.goto(`${server.origin}/docs/appearance`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame on /docs/appearance");

      await scope.locator('[data-testid="theme-scope-showcase"]').waitFor({
        state: "visible",
        timeout: 10000,
      });

      const input = scope.locator("#scope-retained-input");
      await input.click();
      await input.fill("Quarterly revenue draft");
      await scope.evaluate(() => {
        const el = document.querySelector("#scope-retained-input");
        el.focus();
        el.setSelectionRange(10, 10);
        window.__retainedInput = el;
      });

      // Switch inner density to Compact without stealing focus from #scope-retained-input.
      await scope.locator('[data-testid="inner-density-compact"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        () =>
          document.querySelector('[data-testid="scope-inner"]')?.getAttribute("data-density") ===
          "compact",
        undefined,
        { timeout: 5000 },
      );

      const afterDensity = await scope.evaluate(() => {
        const outer = document.querySelector('[data-testid="scope-outer"]');
        const inner = document.querySelector('[data-testid="scope-inner"]');
        return {
          innerDensity: inner?.getAttribute("data-density") ?? null,
          innerCtlMd: inner ? getComputedStyle(inner).getPropertyValue("--ctl-md").trim() : null,
          innerTheme: inner?.getAttribute("data-theme") ?? null,
          outerDensity: outer?.getAttribute("data-density") ?? null,
          outerCtlMd: outer ? getComputedStyle(outer).getPropertyValue("--ctl-md").trim() : null,
        };
      });
      assert.equal(afterDensity.innerDensity, "compact");
      assert.equal(afterDensity.innerCtlMd, "34px");
      assert.equal(afterDensity.innerTheme, "tide");
      assert.equal(afterDensity.outerDensity, "standard");
      assert.equal(afterDensity.outerCtlMd, "40px");

      // Switch inner theme to Botanical (custom) while density remains compact.
      await scope.locator('[data-testid="inner-custom"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        () =>
          document.querySelector('[data-testid="scope-inner"]')?.getAttribute("data-theme") ===
          "botanical-custom",
        undefined,
        { timeout: 5000 },
      );
      assert.equal(
        await scope.locator('[data-testid="scope-inner"]').getAttribute("data-density"),
        "compact",
      );

      // Switch inner motion to Reduced while density and theme remain intact.
      await scope.locator('[data-testid="inner-motion-reduced"]').evaluate((el) => el.click());
      await scope.waitForFunction(
        () => {
          const inner = document.querySelector('[data-testid="scope-inner"]');
          return (
            inner?.getAttribute("data-flow") === "off" &&
            inner?.getAttribute("data-motion") === "off"
          );
        },
        undefined,
        { timeout: 5000 },
      );

      const retained = await scope.evaluate(() => {
        const inner = document.querySelector('[data-testid="scope-inner"]');
        const el = document.querySelector("#scope-retained-input");
        return {
          innerDensity: inner?.getAttribute("data-density") ?? null,
          innerTheme: inner?.getAttribute("data-theme") ?? null,
          innerFlow: inner?.getAttribute("data-flow") ?? null,
          innerMotion: inner?.getAttribute("data-motion") ?? null,
          sameNode: Boolean(el && window.__retainedInput === el),
          value: el?.value ?? null,
          selectionStart: el?.selectionStart ?? null,
          selectionEnd: el?.selectionEnd ?? null,
          focused: el === document.activeElement,
        };
      });
      assert.equal(retained.innerDensity, "compact");
      assert.equal(retained.innerTheme, "botanical-custom");
      assert.equal(retained.innerFlow, "off");
      assert.equal(retained.innerMotion, "off");
      assert.equal(retained.sameNode, true, "Expected #scope-retained-input DOM node identity");
      assert.equal(retained.value, "Quarterly revenue draft");
      assert.equal(retained.selectionStart, 10);
      assert.equal(retained.selectionEnd, 10);
      assert.equal(retained.focused, true, "Expected #scope-retained-input to retain focus");

      // Host preview-density-toggle updates embedded /docs/appearance stage without remounting.
      await page.evaluate(() => {
        const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
        window.__appearanceEmbedDoc = iframe?.contentDocument ?? null;
      });
      await page.locator('[data-testid="preview-density-toggle"]').first().click();
      await scope.waitForFunction(
        () => document.documentElement.getAttribute("data-density") === "compact",
        undefined,
        { timeout: 5000 },
      );
      const embedAfterHostToggle = await page.evaluate(() => {
        const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
        const doc = iframe?.contentDocument ?? null;
        return {
          sameDocument: Boolean(window.__appearanceEmbedDoc && doc === window.__appearanceEmbedDoc),
          embedDensity: doc?.documentElement?.getAttribute("data-density") ?? null,
          outerDensity:
            doc?.querySelector('[data-testid="scope-outer"]')?.getAttribute("data-density") ?? null,
        };
      });
      assert.equal(
        embedAfterHostToggle.sameDocument,
        true,
        "preview-density-toggle must not remount embed iframe",
      );
      assert.equal(embedAfterHostToggle.embedDensity, "compact");
      assert.equal(embedAfterHostToggle.outerDensity, "compact");

      // Host preview-density-toggle updates inline /docs/button stage.
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      const inlineStage = page.locator(".docs-preview-stage").first();
      await inlineStage.waitFor({ state: "visible", timeout: 10000 });
      assert.equal(await inlineStage.getAttribute("data-density"), "standard");
      const standardCtlMd = await inlineStage.evaluate((el) =>
        getComputedStyle(el).getPropertyValue("--ctl-md").trim(),
      );
      assert.equal(standardCtlMd, "40px");

      await page.locator('[data-testid="preview-density-toggle"]').first().click();
      await page.waitForFunction(
        () =>
          document.querySelector(".docs-preview-stage")?.getAttribute("data-density") === "compact",
        undefined,
        { timeout: 5000 },
      );
      const compactCtlMd = await inlineStage.evaluate((el) =>
        getComputedStyle(el).getPropertyValue("--ctl-md").trim(),
      );
      assert.equal(compactCtlMd, "34px");
    } finally {
      await context.close();
    }

    // 2. Touch devices preserve >= 44px button height even when compact density is toggled on.
    const touchCtx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    try {
      const page = await touchCtx.newPage();
      attachErrorCollectors(page, "density-touch-floor", errors);
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });

      await page.locator('[data-testid="preview-density-toggle"]').first().click();
      await page.waitForFunction(
        () =>
          document.querySelector(".docs-preview-stage")?.getAttribute("data-density") === "compact",
        undefined,
        { timeout: 5000 },
      );

      const primaryBtnBox = await page
        .locator('.docs-preview-stage [data-slot="button"]')
        .first()
        .boundingBox();
      assert.ok(primaryBtnBox, "Expected primary button bounding box under touch + compact");
      assert.ok(
        primaryBtnBox.height >= 44,
        `Expected touch button height >= 44px under compact density, got ${primaryBtnBox.height}`,
      );

      const cutBtnBox = await page.locator('[data-testid="cut-btn-clamped"]').boundingBox();
      assert.ok(cutBtnBox, "Expected cut-btn-clamped bounding box under touch + compact");
      assert.ok(
        cutBtnBox.height >= 44,
        `Expected cut touch button height >= 44px under compact density, got ${cutBtnBox.height}`,
      );
    } finally {
      await touchCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Sidebar collapse/expand animates smoothly and nav flow pill tracks items without getting stuck", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({ viewport: { width: 1280, height: 840 } });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "sidebar-motion", errors);

      // 1. Standalone Folio Sidebar on /docs/sidebar animates width and paints a single blue pill.
      await page.goto(`${server.origin}/docs/sidebar`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await page.waitForSelector('.docs-preview-stage [data-slot="sidebar"] [data-slot="sidebar-content"].v-glide', {
        timeout: 10000,
      });

      const demo = await page.evaluate(async () => {
        const rail = document.querySelector('.docs-preview-stage [data-slot="sidebar"]');
        const nav = rail.querySelector('[data-slot="sidebar-content"]');
        const trigger = rail.querySelector('[data-slot="sidebar-trigger"]');
        const active = nav.querySelector('[aria-current="page"]');
        const pill = nav.querySelector(".v-glide__pill");
        const pillFace = nav.querySelector(".v-glide__pill > i");
        const before = {
          width: Math.round(rail.getBoundingClientRect().width),
          transition: getComputedStyle(rail).transition,
          itemBg: getComputedStyle(active).backgroundColor,
          pillBg: getComputedStyle(pill).backgroundColor,
          pillFaceBg: getComputedStyle(pillFace).backgroundColor,
        };
        const measureTransition = (expectedState) =>
          new Promise((resolve, reject) => {
            const startWidth = Math.round(rail.getBoundingClientRect().width * 10) / 10;
            const timer = setTimeout(() => {
              obs.disconnect();
              reject(new Error(`Timed out waiting for Folio sidebar ${expectedState} transition`));
            }, 3000);
            const obs = new MutationObserver(() => {
              if (rail.getAttribute("data-state") !== expectedState) return;
              obs.disconnect();
              const anim = rail
                .getAnimations()
                .find((a) => a instanceof CSSTransition && a.transitionProperty === "width");
              if (!anim) {
                clearTimeout(timer);
                reject(new Error(`Expected width CSSTransition on Folio sidebar ${expectedState}`));
                return;
              }
              const timing = anim.effect.getTiming();
              const delay = Number(timing.delay || 0);
              const duration = Number(timing.duration || 0);
              anim.pause();
              anim.currentTime = delay + duration / 2;
              const midWidth = Math.round(rail.getBoundingClientRect().width * 10) / 10;
              anim.play();
              Promise.race([
                anim.finished,
                new Promise((_, rej) => setTimeout(() => rej(new Error("Folio transition did not finish")), 2000)),
              ])
                .then(() => new Promise((r) => requestAnimationFrame(() => r())))
                .then(() => {
                  clearTimeout(timer);
                  const endWidth = Math.round(rail.getBoundingClientRect().width * 10) / 10;
                  const svg = trigger.querySelector("svg");
                  const svgRect = svg ? svg.getBoundingClientRect() : { width: 0, height: 0 };
                  resolve({
                    startWidth,
                    midWidth,
                    endWidth,
                    duration,
                    triggerIcon: { w: Math.round(svgRect.width), h: Math.round(svgRect.height) },
                  });
                })
                .catch((err) => {
                  clearTimeout(timer);
                  reject(err);
                });
            });
            obs.observe(rail, { attributes: true, attributeFilter: ["data-state"] });
            trigger.click();
          });

        const collapse = await measureTransition("collapsed");
        const expand = await measureTransition("expanded");
        return { before, collapse, expand };
      });

      assert.match(demo.before.transition, /width/, `Expected sidebar width transition, got ${demo.before.transition}`);
      assert.equal(demo.before.itemBg, "rgba(0, 0, 0, 0)", "Active Folio sidebar item must not double-paint behind .v-glide__pill");
      assert.equal(demo.before.pillBg, "rgba(0, 0, 0, 0)", "Outer .v-glide__pill must stay transparent on Folio sidebar");
      assert.notEqual(demo.before.pillFaceBg, "rgba(0, 0, 0, 0)", "Expected visible active pill face on Folio sidebar");
      assert.notEqual(demo.before.pillFaceBg, "rgba(251, 244, 230, 0.1)", "Folio sidebar pill face must use light blue token, not dark rail ghost");
      assert.ok(demo.collapse.duration > 0, `Expected positive Folio collapse duration, got ${JSON.stringify(demo.collapse)}`);
      assert.ok(
        demo.collapse.midWidth > 134 && demo.collapse.midWidth < 240,
        `Expected intermediate Folio collapse width, got ${JSON.stringify(demo.collapse)}`,
      );
      assert.equal(demo.collapse.endWidth, 134, "Folio sidebar should settle at 134px collapsed");
      assert.ok(
        demo.collapse.triggerIcon.w > 0 && demo.collapse.triggerIcon.h > 0,
        `Collapsed Folio sidebar trigger icon must stay visible, got ${JSON.stringify(demo.collapse.triggerIcon)}`,
      );
      assert.ok(demo.expand.duration > 0, `Expected positive Folio expand duration, got ${JSON.stringify(demo.expand)}`);
      assert.ok(
        demo.expand.midWidth > 134 && demo.expand.midWidth < 240,
        `Expected intermediate Folio expand width, got ${JSON.stringify(demo.expand)}`,
      );
      assert.equal(demo.expand.endWidth, 240, "Folio sidebar should settle at 240px expanded");
      assert.ok(
        demo.expand.triggerIcon.w > 0 && demo.expand.triggerIcon.h > 0,
        `Expanded Folio sidebar trigger icon must stay visible, got ${JSON.stringify(demo.expand.triggerIcon)}`,
      );

      // 2. Docs shell rail + main column animate smoothly in lockstep.
      await page.goto(`${server.origin}/docs/button`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await page.waitForSelector('#docs-navigation [data-slot="sidebar-content"].v-glide', { timeout: 10000 });
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__pill")?.style.getPropertyValue("--glide-o") || "0") === 1,
        undefined,
        { timeout: 3000 },
      );

      const shellAnim = await page.evaluate(async () => {
        const shell = document.querySelector(".docs-shell");
        const rail = document.querySelector("#docs-navigation");
        const main = document.querySelector("#docs-main");
        const trigger = rail.querySelector('[data-slot="sidebar-trigger"]');
        const measureShellTransition = (expectedNav) =>
          new Promise((resolve, reject) => {
            const startRailW = Math.round(rail.getBoundingClientRect().width * 10) / 10;
            const startMainL = Math.round(main.getBoundingClientRect().left * 10) / 10;
            const timer = setTimeout(() => {
              obs.disconnect();
              reject(new Error(`Timed out waiting for .docs-shell ${expectedNav} transition`));
            }, 3000);
            const obs = new MutationObserver(() => {
              if (shell.getAttribute("data-navigation") !== expectedNav) return;
              obs.disconnect();
              const anim = shell
                .getAnimations()
                .find((a) => a instanceof CSSTransition && a.transitionProperty === "grid-template-columns");
              if (!anim) {
                clearTimeout(timer);
                reject(new Error(`Expected grid-template-columns CSSTransition on .docs-shell ${expectedNav}`));
                return;
              }
              const timing = anim.effect.getTiming();
              const delay = Number(timing.delay || 0);
              const duration = Number(timing.duration || 0);
              anim.pause();
              anim.currentTime = delay + duration / 2;
              const midRailW = Math.round(rail.getBoundingClientRect().width * 10) / 10;
              const midMainL = Math.round(main.getBoundingClientRect().left * 10) / 10;
              anim.play();
              Promise.race([
                anim.finished,
                new Promise((_, rej) => setTimeout(() => rej(new Error("Docs shell transition did not finish")), 2000)),
              ])
                .then(() => new Promise((r) => requestAnimationFrame(() => r())))
                .then(() => {
                  clearTimeout(timer);
                  const endRailW = Math.round(rail.getBoundingClientRect().width * 10) / 10;
                  const endMainL = Math.round(main.getBoundingClientRect().left * 10) / 10;
                  const svg = trigger.querySelector("svg");
                  const svgRect = svg ? svg.getBoundingClientRect() : { width: 0, height: 0 };
                  resolve({
                    startRailW,
                    startMainL,
                    midRailW,
                    midMainL,
                    endRailW,
                    endMainL,
                    duration,
                    triggerIcon: { w: Math.round(svgRect.width), h: Math.round(svgRect.height) },
                  });
                })
                .catch((err) => {
                  clearTimeout(timer);
                  reject(err);
                });
            });
            obs.observe(shell, { attributes: true, attributeFilter: ["data-navigation"] });
            trigger.click();
          });
        const collapsed = await measureShellTransition("collapsed");
        const expanded = await measureShellTransition("expanded");
        return { collapsed, expanded };
      });
      assert.ok(shellAnim.collapsed.duration > 0, `Expected positive docs shell collapse duration, got ${JSON.stringify(shellAnim.collapsed)}`);
      assert.ok(
        shellAnim.collapsed.midRailW > 148 && shellAnim.collapsed.midRailW < 276,
        `Expected intermediate docs rail collapse width, got ${JSON.stringify(shellAnim.collapsed)}`,
      );
      assert.ok(
        shellAnim.collapsed.midMainL > 160 && shellAnim.collapsed.midMainL < 288,
        `Expected intermediate docs main collapse left, got ${JSON.stringify(shellAnim.collapsed)}`,
      );
      assert.ok(
        Math.abs((shellAnim.collapsed.midMainL - shellAnim.collapsed.midRailW) - 12) <= 2,
        `Expected rail and main lockstep (~12px gap) on collapse, got ${JSON.stringify(shellAnim.collapsed)}`,
      );
      assert.equal(shellAnim.collapsed.endRailW, 148);
      assert.equal(shellAnim.collapsed.endMainL, 160);
      assert.ok(
        shellAnim.collapsed.triggerIcon.w > 0 && shellAnim.collapsed.triggerIcon.h > 0,
        `Collapsed docs sidebar trigger icon must stay visible, got ${JSON.stringify(shellAnim.collapsed.triggerIcon)}`,
      );

      assert.ok(shellAnim.expanded.duration > 0, `Expected positive docs shell expand duration, got ${JSON.stringify(shellAnim.expanded)}`);
      assert.ok(
        shellAnim.expanded.midRailW > 148 && shellAnim.expanded.midRailW < 276,
        `Expected intermediate docs rail expand width, got ${JSON.stringify(shellAnim.expanded)}`,
      );
      assert.ok(
        shellAnim.expanded.midMainL > 160 && shellAnim.expanded.midMainL < 288,
        `Expected intermediate docs main expand left, got ${JSON.stringify(shellAnim.expanded)}`,
      );
      assert.ok(
        Math.abs((shellAnim.expanded.midMainL - shellAnim.expanded.midRailW) - 12) <= 2,
        `Expected rail and main lockstep (~12px gap) on expand, got ${JSON.stringify(shellAnim.expanded)}`,
      );
      assert.equal(shellAnim.expanded.endRailW, 276);
      assert.equal(shellAnim.expanded.endMainL, 288);
      assert.ok(
        shellAnim.expanded.triggerIcon.w > 0 && shellAnim.expanded.triggerIcon.h > 0,
        `Expanded docs sidebar trigger icon must stay visible, got ${JSON.stringify(shellAnim.expanded.triggerIcon)}`,
      );

      // 2b. Verify all three collapsed styles (Ribbon fold-down index, Mini 3-icon row, Icon dock)
      // plus expanded 3-column labeled footer.
      const expandedFooter = await page.evaluate(() => {
        const btns = [...document.querySelectorAll("#docs-navigation .docs-rail-settings .v-btn")];
        return btns.map((b) => {
          const r = b.getBoundingClientRect();
          return { text: b.textContent.trim(), top: Math.round(r.top), w: Math.round(r.width) };
        });
      });
      assert.equal(expandedFooter.length, 3, `Expected 3 expanded footer controls, got ${JSON.stringify(expandedFooter)}`);
      assert.deepEqual(
        expandedFooter.map((b) => b.text),
        ["Theme", "Colours", "Motion"],
        `Expected labeled Theme/Colours/Motion footer controls, got ${JSON.stringify(expandedFooter)}`,
      );
      assert.ok(
        expandedFooter.every((b) => Math.abs(b.top - expandedFooter[0].top) <= 2 && Math.abs(b.w - expandedFooter[0].w) <= 3),
        `Expected evenly spaced expanded footer row, got ${JSON.stringify(expandedFooter)}`,
      );

      // Collapse into default Ribbon style and verify Components disclosure + Escape folding.
      await page.locator('#docs-navigation [data-slot="sidebar-trigger"]').click();
      await page.waitForFunction(
        () => Math.round(document.querySelector("#docs-navigation").getBoundingClientRect().width) === 148,
        undefined,
        { timeout: 2500 },
      );
      const ribbonClosedH = await page.evaluate(() => Math.round(document.querySelector("#docs-navigation").getBoundingClientRect().height));
      assert.ok(ribbonClosedH < 460, `Expected compact floating ribbon card (< 460px), got ${ribbonClosedH}`);
      await page.locator("#docs-compact-disclosure").click();
      await page.waitForFunction(
        () => document.querySelector("#docs-navigation").getBoundingClientRect().height > 700,
        undefined,
        { timeout: 2500 },
      );
      await page.keyboard.press("Escape");
      await page.waitForFunction(
        () => document.querySelector("#docs-navigation").getAttribute("data-compact-index") === "closed",
        undefined,
        { timeout: 2000 },
      );

      // Switch to Mini style and verify 3 evenly spaced icon controls on one horizontal row.
      await page.locator('#docs-navigation .docs-collapsed-style-pill', { hasText: "Mini" }).click();
      await page.waitForFunction(
        () => Math.round(document.querySelector("#docs-navigation").getBoundingClientRect().width) === 164,
        undefined,
        { timeout: 2500 },
      );
      const miniFooter = await page.evaluate(() => {
        const btns = [...document.querySelectorAll("#docs-navigation .docs-rail-settings .v-btn")];
        return btns.map((b) => {
          const r = b.getBoundingClientRect();
          return { left: Math.round(r.left), top: Math.round(r.top), w: Math.round(r.width) };
        });
      });
      assert.equal(miniFooter.length, 3, `Expected 3 Mini footer icon buttons, got ${JSON.stringify(miniFooter)}`);
      assert.ok(
        miniFooter.every((b) => Math.abs(b.top - miniFooter[0].top) <= 2 && Math.abs(b.w - miniFooter[0].w) <= 3),
        `Expected 3 evenly spaced Mini footer icons in one row, got ${JSON.stringify(miniFooter)}`,
      );

      // Switch to Icon dock style, verify 68px slim rail, then cycle back to Ribbon and re-expand.
      await page.locator('#docs-navigation .docs-collapsed-style-pill', { hasText: "Icon" }).click();
      await page.waitForFunction(
        () => Math.round(document.querySelector("#docs-navigation").getBoundingClientRect().width) === 68,
        undefined,
        { timeout: 2500 },
      );
      await page.locator("#docs-navigation .docs-collapsed-style-cycle").click();
      await page.waitForFunction(
        () => document.querySelector("#docs-navigation").getAttribute("data-collapsed-style") === "ribbon",
        undefined,
        { timeout: 2000 },
      );
      await page.locator('#docs-navigation [data-slot="sidebar-trigger"]').click();
      await page.waitForFunction(
        () => Math.round(document.querySelector("#docs-navigation").getBoundingClientRect().width) === 276,
        undefined,
        { timeout: 2500 },
      );

      // 3. Hovering a nav item shows .v-glide__hover; moving to CollapsibleTrigger clears it; scrolling clears active hover.
      const wfBox = await page.locator("#docs-navigation a.docs-nav-item", { hasText: /^Workflows/ }).first().boundingBox();
      await page.mouse.move(wfBox.x + wfBox.width / 2, wfBox.y + wfBox.height / 2);
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__hover").style.getPropertyValue("--hov-o") || "0") > 0.5,
        undefined,
        { timeout: 1500 },
      );

      const firstGroupBox = await page.locator("#docs-navigation .docs-library-trigger").first().boundingBox();
      await page.mouse.move(firstGroupBox.x + firstGroupBox.width / 2, firstGroupBox.y + firstGroupBox.height / 2);
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__hover").style.getPropertyValue("--hov-o") || "0") === 0,
        undefined,
        { timeout: 1500 },
      );

      await page.mouse.move(wfBox.x + wfBox.width / 2, wfBox.y + wfBox.height / 2);
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__hover").style.getPropertyValue("--hov-o") || "0") > 0.5,
        undefined,
        { timeout: 1500 },
      );
      await page.evaluate(() => {
        document.querySelector('#docs-navigation [data-slot="scroll-area-viewport"]').scrollTop = 260;
      });
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__hover").style.getPropertyValue("--hov-o") || "0") === 0,
        undefined,
        { timeout: 1500 },
      );

      // 4. Collapsing a group above active keeps the pill locked; collapsing active's own group hides it.
      const waitForPillAligned = async (label, expectedText = null) => {
        await page.waitForFunction(
          (targetText) => {
            const nav = document.querySelector('#docs-navigation [data-slot="sidebar-content"]');
            const pill = nav?.querySelector(".v-glide__pill");
            const act = nav?.querySelector('[aria-current="page"]');
            if (!nav || !pill || !act) return false;
            if (targetText && act.querySelector(".v-nav__label")?.textContent?.trim() !== targetText) return false;
            const actRect = act.getBoundingClientRect();
            const navRect = nav.getBoundingClientRect();
            const pillY = parseFloat(pill.style.getPropertyValue("--glide-y") || "NaN");
            const pillH = parseFloat(pill.style.getPropertyValue("--glide-h") || "NaN");
            const pillO = parseFloat(pill.style.getPropertyValue("--glide-o") || "0");
            const face = pill.querySelector("i");
            const faceTransform = face ? getComputedStyle(face).transform : "none";
            return (
              pillO === 1 &&
              Math.abs(pillY - (actRect.top - navRect.top)) <= 1.5 &&
              Math.abs(pillH - actRect.height) <= 1.5 &&
              pill.classList.length === 1 &&
              pill.classList.contains("v-glide__pill") &&
              faceTransform === "none"
            );
          },
          expectedText,
          { timeout: 3500 },
        );
        const settled = await page.evaluate(() => {
          const nav = document.querySelector('#docs-navigation [data-slot="sidebar-content"]');
          const pill = nav.querySelector(".v-glide__pill");
          const act = nav.querySelector('[aria-current="page"]');
          const actRect = act.getBoundingClientRect();
          const navRect = nav.getBoundingClientRect();
          return {
            text: act.querySelector(".v-nav__label")?.textContent?.trim() ?? act.textContent.trim(),
            pillO: parseFloat(pill.style.getPropertyValue("--glide-o") || "0"),
            deltaY: Math.abs(parseFloat(pill.style.getPropertyValue("--glide-y") || "0") - (actRect.top - navRect.top)),
            deltaH: Math.abs(parseFloat(pill.style.getPropertyValue("--glide-h") || "0") - actRect.height),
            classes: [...pill.classList],
          };
        });
        assert.equal(settled.pillO, 1, `${label}: expected visible pill`);
        assert.ok(settled.deltaY <= 1.5, `${label}: expected deltaY <= 1.5, got ${settled.deltaY}`);
        assert.ok(settled.deltaH <= 1.5, `${label}: expected deltaH <= 1.5, got ${settled.deltaH}`);
        assert.deepEqual(settled.classes, ["v-glide__pill"], `${label}: expected no stuck phase classes`);
        if (expectedText) assert.equal(settled.text, expectedText, `${label}: expected active destination ${expectedText}`);
      };

      const foundationTrig = page.locator("#docs-navigation .docs-library-trigger", { hasText: "Foundation" }).first();
      await foundationTrig.scrollIntoViewIfNeeded();
      await foundationTrig.click();
      await page.waitForFunction(() => {
        const group = [...document.querySelectorAll("#docs-navigation .docs-library-group")].find((g) =>
          g.querySelector(".docs-library-trigger")?.textContent?.includes("Foundation"),
        );
        const body = group?.querySelector('[data-slot="collapsible-content"]');
        return body?.getAttribute("data-state") === "closed" && body.getBoundingClientRect().height < 1;
      }, undefined, { timeout: 2500 });
      await waitForPillAligned("after collapsing group above");

      await foundationTrig.click();
      await page.waitForFunction(() => {
        const group = [...document.querySelectorAll("#docs-navigation .docs-library-group")].find((g) =>
          g.querySelector(".docs-library-trigger")?.textContent?.includes("Foundation"),
        );
        const body = group?.querySelector('[data-slot="collapsible-content"]');
        return body?.getAttribute("data-state") === "open" && body.getBoundingClientRect().height > 20;
      }, undefined, { timeout: 2500 });
      await waitForPillAligned("after expanding group above");

      const ownGroupName = await page.evaluate(() => {
        const act = document.querySelector('#docs-navigation [aria-current="page"]');
        return act.closest(".docs-library-group").querySelector(".docs-library-trigger span").textContent;
      });
      const ownTrig = page.locator("#docs-navigation .docs-library-trigger", { hasText: ownGroupName }).first();
      await ownTrig.scrollIntoViewIfNeeded();
      await ownTrig.click();
      await page.waitForFunction(
        () => parseFloat(document.querySelector("#docs-navigation .v-glide__pill").style.getPropertyValue("--glide-o") || "0") === 0,
        undefined,
        { timeout: 1500 },
      );
      await ownTrig.click();
      await waitForPillAligned("after reopening own group", "Button");

      // 5. Rapid clicks across flow variants settle with exact alignment and zero idle mutations.
      // Pin data-flow on #docs-navigation (flow::variant intentionally ignores documentElement).
      for (const variant of ["glide", "stretch", "drop"]) {
        await page.evaluate((v) => document.querySelector("#docs-navigation").setAttribute("data-flow", v), variant);
        await page.waitForFunction(
          (v) => document.querySelector('#docs-navigation [data-slot="sidebar-content"]')?.getAttribute("data-flow-v") === v,
          variant,
          { timeout: 1500 },
        );
        for (const name of ["Alert", "Badge", "Dialog", "Button"]) {
          const item = page.locator("#docs-navigation a.docs-nav-item", { hasText: new RegExp(`^${name}$`) }).first();
          await item.scrollIntoViewIfNeeded();
          await item.click();
          await page.waitForTimeout(45);
        }
        await waitForPillAligned(variant, "Button");
      }

      const idleMutations = await page.evaluate(async () => {
        const nav = document.querySelector('#docs-navigation [data-slot="sidebar-content"]');
        let count = 0;
        const obs = new MutationObserver((recs) => {
          count += recs.length;
        });
        obs.observe(nav, { attributes: true, subtree: true, attributeFilter: ["style", "class"] });
        await new Promise((r) => setTimeout(r, 300));
        obs.disconnect();
        return count;
      });
      assert.equal(idleMutations, 0, "Expected zero idle style/class mutations after sidebar glide settles");
    } finally {
      await context.close();
    }

    // 6. Reduced motion snaps both sidebar rails immediately with zero active CSS transitions.
    const reducedCtx = await browser.newContext({
      viewport: { width: 1280, height: 840 },
      reducedMotion: "reduce",
    });
    try {
      const page = await reducedCtx.newPage();
      attachErrorCollectors(page, "sidebar-reduced-motion", errors);
      await page.goto(`${server.origin}/docs/sidebar`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
      await page.waitForSelector('.docs-preview-stage [data-slot="sidebar"]', { timeout: 10000 });
      const reduced = await page.evaluate(async () => {
        const shell = document.querySelector(".docs-shell");
        const docsRail = document.querySelector("#docs-navigation");
        const docsTrigger = docsRail.querySelector('[data-slot="sidebar-trigger"]');
        const folioRail = document.querySelector('.docs-preview-stage [data-slot="sidebar"]');
        const folioTrigger = folioRail.querySelector('[data-slot="sidebar-trigger"]');
        const durations = {
          shell: getComputedStyle(shell).transitionDuration,
          rail: getComputedStyle(folioRail).transitionDuration,
        };
        const snapCheck = async (target, attr, expected, trigger, animEl, prop) => {
          trigger.click();
          await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
          const active = animEl
            .getAnimations()
            .filter((a) => a instanceof CSSTransition && a.transitionProperty === prop);
          return {
            attr: target.getAttribute(attr),
            width: Math.round(
              (target === shell ? docsRail : folioRail).getBoundingClientRect().width,
            ),
            activeTransitions: active.length,
          };
        };
        const folioCollapse = await snapCheck(folioRail, "data-state", "collapsed", folioTrigger, folioRail, "width");
        const folioExpand = await snapCheck(folioRail, "data-state", "expanded", folioTrigger, folioRail, "width");
        const docsCollapse = await snapCheck(shell, "data-navigation", "collapsed", docsTrigger, shell, "grid-template-columns");
        const docsExpand = await snapCheck(shell, "data-navigation", "expanded", docsTrigger, shell, "grid-template-columns");
        return { durations, folioCollapse, folioExpand, docsCollapse, docsExpand };
      });
      assert.equal(reduced.durations.shell, "0s", "Expected reduced-motion .docs-shell transitionDuration 0s");
      assert.equal(reduced.durations.rail, "0s", "Expected reduced-motion sidebar transitionDuration 0s");
      assert.deepEqual(reduced.folioCollapse, { attr: "collapsed", width: 134, activeTransitions: 0 });
      assert.deepEqual(reduced.folioExpand, { attr: "expanded", width: 240, activeTransitions: 0 });
      assert.deepEqual(reduced.docsCollapse, { attr: "collapsed", width: 148, activeTransitions: 0 });
      assert.deepEqual(reduced.docsExpand, { attr: "expanded", width: 276, activeTransitions: 0 });
    } finally {
      await reducedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
