// Systematic parity regression suite covering Groups 1-9 and promoted fixes
// across desktop dark (1536x960), short screen (1280x600), and mobile (390x844).
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html
// and embed/index.html). When unset and DOCS_REQUIRED is not set, probes ONLY this
// checkout's mirror via tools/mirror.sh --path and skips cleanly for unit-only runs.
// Set DOCS_REQUIRED=1 for explicit release validation (zero skips permitted).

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

const DESKTOP_DARK = {
  viewport: { width: 1536, height: 960 },
  colorScheme: "dark",
  hasTouch: false,
  isMobile: false,
};

const SHORT_SCREEN = {
  viewport: { width: 1280, height: 600 },
  colorScheme: "dark",
  hasTouch: false,
  isMobile: false,
};

const MOBILE_390 = {
  viewport: { width: 390, height: 844 },
  colorScheme: "dark",
  hasTouch: true,
  isMobile: true,
};

async function installDarkModeInit(context) {
  await context.addInitScript(() => {
    const apply = () => {
      document.documentElement?.setAttribute("data-mode", "dark");
    };
    if (document.documentElement) {
      apply();
    } else {
      document.addEventListener("DOMContentLoaded", apply, { once: true });
    }
  });
}

async function openDocsRoute(page, origin, slug, { embedded = false } = {}) {
  await page.goto(`${origin}/docs/${slug}`, { waitUntil: "domcontentloaded" });
  await waitForDocsReady(page, {
    expectMainEmbed: embedded,
    expectedReadyEmbeds: embedded ? 1 : 0,
  });
  if (embedded) {
    const scope = await getMainEmbedFrame(page);
    assert.ok(scope, `/docs/${slug}: expected main embed frame`);
    await scope.waitForFunction(
      (expectedName) =>
        document.getElementById("embed-stage")?.getAttribute("data-name") === expectedName,
      slug,
      { timeout: 10000 },
    );
    return scope;
  }
  return page.mainFrame();
}

async function findWorkbenchTrigger(page, labelPattern) {
  const controls = page.locator(".docs-workbench-controls [role=\"combobox\"]");
  const count = await controls.count();
  for (let i = 0; i < count; i++) {
    const trigger = controls.nth(i);
    const meta = await trigger.evaluate((el) => {
      const aria = el.getAttribute("aria-label") || "";
      const id = el.getAttribute("id") || "";
      const label = id
        ? document.querySelector(`label[for="${CSS.escape(id)}"]`)?.textContent || ""
        : el.closest(".docs-workbench-choice")?.querySelector("label")?.textContent || "";
      return `${aria} ${label}`.trim();
    });
    if (labelPattern.test(meta)) return trigger;
  }
  throw new Error(`No workbench combobox matched ${labelPattern}`);
}

async function pickWorkbenchOption(page, labelPattern, optionName) {
  const trigger = await findWorkbenchTrigger(page, labelPattern);
  await trigger.click();
  await page.getByRole("option", { name: optionName, exact: true }).click();
  await page.locator('[data-slot="select-content"]').waitFor({ state: "detached", timeout: 5000 });
}

async function clickResetExample(page) {
  const reset = page.locator('[aria-label^="Reset"], button:has-text("Reset example")').first();
  await reset.waitFor({ state: "visible", timeout: 5000 });
  await reset.click();
}

async function waitAnimationFrames(scope, count = 2) {
  await scope.evaluate(
    (n) =>
      new Promise((resolve) => {
        let remaining = n;
        const step = () => {
          remaining -= 1;
          if (remaining <= 0) resolve();
          else requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      }),
    count,
  );
}

describe("Ariadyne systematic parity regressions", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[systematic_parity] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("Group 1: stateful controls retain selection across workbench switches and reset cleanly", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(context);
      const page = await context.newPage();
      attachErrorCollectors(page, "group1", errors);

      // Accordion: 2nd FAQ stays open across Chapters / Editorial, indicator icon changes, Reset resets.
      let scope = await openDocsRoute(page, server.origin, "accordion", { embedded: true });
      const secondTrigger = scope.locator('[data-slot="accordion-trigger"]').nth(1);
      await secondTrigger.click();
      await scope.waitForFunction(
        () =>
          document
            .querySelectorAll('[data-slot="accordion-trigger"]')[1]
            ?.getAttribute("aria-expanded") === "true",
        undefined,
        { timeout: 5000 },
      );
      const faqIndicator = await scope.evaluate(() =>
        document.querySelector('[data-slot="accordion-indicator"]')?.innerHTML || "",
      );
      await pickWorkbenchOption(page, /Appearance/i, "Chapters");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="accordion-trigger"]').nth(1).getAttribute("aria-expanded"),
        "true",
        "accordion: 2nd item must stay open on Chapters",
      );
      await pickWorkbenchOption(page, /Appearance/i, "Editorial");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="accordion-trigger"]').nth(1).getAttribute("aria-expanded"),
        "true",
        "accordion: 2nd item must stay open on Editorial",
      );
      const editorialIndicator = await scope.evaluate(() =>
        document.querySelector('[data-slot="accordion-indicator"]')?.innerHTML || "",
      );
      assert.notEqual(
        editorialIndicator,
        faqIndicator,
        "accordion: indicator icon should update across appearances",
      );
      await clickResetExample(page);
      await scope.waitForFunction(
        () =>
          document
            .querySelectorAll('[data-slot="accordion-trigger"]')[1]
            ?.getAttribute("aria-expanded") === "false",
        undefined,
        { timeout: 5000 },
      );

      // Radio group: 2nd Chip stays checked across Row / Card, layout toggles horizontal <-> vertical, Reset resets.
      scope = await openDocsRoute(page, server.origin, "radio-group", { embedded: true });
      await pickWorkbenchOption(page, /Appearance|Variant|Layout/i, "Chip");
      await waitAnimationFrames(scope, 2);
      await scope.locator('[data-slot="radio-group-item"]').nth(1).click();
      await scope.waitForFunction(
        () =>
          document
            .querySelectorAll('[data-slot="radio-group-item"]')[1]
            ?.getAttribute("aria-checked") === "true",
        undefined,
        { timeout: 5000 },
      );
      const chipTops = await scope.evaluate(() => {
        const items = [...document.querySelectorAll('[data-slot="radio-group-item"]')];
        return items.slice(0, 2).map((el) => Math.round(el.getBoundingClientRect().top));
      });
      await pickWorkbenchOption(page, /Appearance|Variant|Layout/i, "Row");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="radio-group-item"]').nth(1).getAttribute("aria-checked"),
        "true",
        "radio-group: 2nd item must stay checked on Row",
      );
      const rowTops = await scope.evaluate(() => {
        const items = [...document.querySelectorAll('[data-slot="radio-group-item"]')];
        return items.slice(0, 2).map((el) => Math.round(el.getBoundingClientRect().top));
      });
      assert.ok(
        Math.abs(chipTops[0] - chipTops[1]) < 12 && Math.abs(rowTops[0] - rowTops[1]) > 16,
        `radio-group: expected horizontal Chip vs vertical Row layout (chip=${chipTops}, row=${rowTops})`,
      );
      await pickWorkbenchOption(page, /Appearance|Variant|Layout/i, "Card");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="radio-group-item"]').nth(1).getAttribute("aria-checked"),
        "true",
        "radio-group: 2nd item must stay checked on Card",
      );
      await clickResetExample(page);
      await scope.waitForFunction(
        () =>
          document
            .querySelectorAll('[data-slot="radio-group-item"]')[1]
            ?.getAttribute("aria-checked") !== "true",
        undefined,
        { timeout: 5000 },
      );

      // Switch: off Rocker stays off on Latch / Capsule, morph SVG rebuilds, Reset resets.
      scope = await openDocsRoute(page, server.origin, "switch", { embedded: true });
      await pickWorkbenchOption(page, /Appearance|Variant/i, "Rocker");
      await waitAnimationFrames(scope, 2);
      const switchEl = scope.locator('[data-slot="switch"], [role="switch"]').first();
      await switchEl.click();
      await scope.waitForFunction(
        () =>
          document
            .querySelector('[data-slot="switch"], [role="switch"]')
            ?.getAttribute("aria-checked") === "false",
        undefined,
        { timeout: 5000 },
      );
      const rockerFace = await scope.evaluate(() => {
        const face = document.querySelector('[data-slot="switch-face"]');
        return {
          appearance: face?.getAttribute("data-appearance") ?? "",
          radius: face ? getComputedStyle(face).borderRadius : "",
          hasRocker: Boolean(document.querySelector('[data-slot="switch-rocker"]')),
        };
      });
      assert.equal(rockerFace.appearance, "rocker", "switch: expected rocker data-appearance");
      assert.equal(rockerFace.hasRocker, true, "switch: expected switch-rocker part");
      await pickWorkbenchOption(page, /Appearance|Variant/i, "Latch");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="switch"], [role="switch"]').first().getAttribute("aria-checked"),
        "false",
        "switch: off state must persist on Latch",
      );
      const latchFace = await scope.evaluate(() => ({
        appearance: document.querySelector('[data-slot="switch-face"]')?.getAttribute("data-appearance") ?? "",
        hasLatch: Boolean(document.querySelector('[data-slot="switch-latch"]')),
      }));
      assert.equal(latchFace.appearance, "latch", "switch: expected latch data-appearance");
      assert.equal(latchFace.hasLatch, true, "switch: expected switch-latch part");
      await pickWorkbenchOption(page, /Appearance|Variant/i, "Capsule");
      await waitAnimationFrames(scope, 3);
      assert.equal(
        await scope.locator('[data-slot="switch"], [role="switch"]').first().getAttribute("aria-checked"),
        "false",
        "switch: off state must persist on Capsule",
      );
      const capsuleFace = await scope.evaluate(() => {
        const face = document.querySelector('[data-slot="switch-face"]');
        return {
          appearance: face?.getAttribute("data-appearance") ?? "",
          radius: face ? getComputedStyle(face).borderRadius : "",
          hasThumb: Boolean(document.querySelector('[data-slot="switch-thumb"]')),
        };
      });
      assert.equal(capsuleFace.appearance, "capsule", "switch: expected capsule data-appearance");
      assert.equal(capsuleFace.hasThumb, true, "switch: expected switch-thumb part");
      assert.notEqual(
        capsuleFace.radius,
        rockerFace.radius,
        `switch: expected borderRadius change (${rockerFace.radius} -> ${capsuleFace.radius})`,
      );
      await clickResetExample(page);
      await scope.waitForFunction(
        () =>
          document
            .querySelector('[data-slot="switch"], [role="switch"]')
            ?.getAttribute("aria-checked") === "true",
        undefined,
        { timeout: 5000 },
      );

      // Toggle group: Multiple + Italic stays pressed on Pink with pink style, Reset resets.
      scope = await openDocsRoute(page, server.origin, "toggle-group", { embedded: true });
      await pickWorkbenchOption(page, /Mode/i, "Multiple");
      await waitAnimationFrames(scope, 2);
      const italicBtn = scope.getByRole("button", { name: "Italic", exact: true }).first();
      await italicBtn.click();
      await scope.waitForFunction(
        () => {
          const btn = [...document.querySelectorAll('[data-slot="toggle-group-item"]')].find((el) =>
            (el.getAttribute("aria-label") || el.textContent || "").includes("Italic"),
          );
          return btn?.getAttribute("aria-pressed") === "true";
        },
        undefined,
        { timeout: 5000 },
      );
      const beforePink = await scope.evaluate(() => {
        const italic = [...document.querySelectorAll('[data-slot="toggle-group-item"]')].find((el) =>
          (el.getAttribute("aria-label") || el.textContent || "").includes("Italic"),
        );
        return italic ? { cls: italic.className, variant: italic.getAttribute("data-variant") } : null;
      });
      await pickWorkbenchOption(page, /Variant|Tone/i, "Pink");
      await waitAnimationFrames(scope, 3);
      const afterPink = await scope.evaluate(() => {
        const italic = [...document.querySelectorAll('[data-slot="toggle-group-item"]')].find((el) =>
          (el.getAttribute("aria-label") || el.textContent || "").includes("Italic"),
        );
        return {
          pressed: italic?.getAttribute("aria-pressed"),
          cls: italic?.className || "",
          variant: italic?.getAttribute("data-variant") || "",
        };
      });
      assert.equal(afterPink.pressed, "true", "toggle-group: Italic must stay pressed on Pink");
      assert.ok(
        afterPink.cls.includes("-pink") ||
          afterPink.variant === "pink" ||
          afterPink.cls !== beforePink?.cls,
        `toggle-group: expected pink style (before=${JSON.stringify(beforePink)}, after=${JSON.stringify(afterPink)})`,
      );
      await clickResetExample(page);
      await scope.waitForFunction(
        () => {
          const btn = [...document.querySelectorAll('[data-slot="toggle-group-item"]')].find((el) =>
            (el.getAttribute("aria-label") || el.textContent || "").includes("Italic"),
          );
          return btn?.getAttribute("aria-pressed") !== "true";
        },
        undefined,
        { timeout: 5000 },
      );

      // Item control regression.
      scope = await openDocsRoute(page, server.origin, "item", { embedded: true });
      const itemRect = await scope.evaluate(() => {
        const el = document.querySelector(".v-item-example");
        if (!el) return null;
        const r = el.getBoundingClientRect();
        return { w: r.width, h: r.height };
      });
      assert.ok(itemRect && itemRect.w > 200 && itemRect.h > 40, `item regression: ${JSON.stringify(itemRect)}`);
      await pickWorkbenchOption(page, /Layout/i, "Cover");
      await waitAnimationFrames(scope, 2);
      const itemAfter = await scope.evaluate(() => {
        const el = document.querySelector(".v-item-example");
        return el ? el.getBoundingClientRect().height : 0;
      });
      assert.ok(itemAfter > 40, "item: Cover layout must remain visible");
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Group 1 runtime errors: ${errors.join(" | ")}`);
  });

  test("Group 2: stage width, intro spacing, live galleries, buy-me-coffee, empty, and mobile Browse drawer", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const desktopCtx = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(desktopCtx);
      const page = await desktopCtx.newPage();
      attachErrorCollectors(page, "group2-desktop", errors);

      for (const slug of ["alert", "accordion"]) {
        await openDocsRoute(page, server.origin, slug, { embedded: slug === "accordion" });
        const metrics = await page.evaluate(() => {
          const stage = document.querySelector(".docs-preview-stage");
          const intro = document.querySelector(".docs-page-head, .docs-intro, .docs-guide-header");
          const stageRect = stage?.getBoundingClientRect();
          const introRect = intro?.getBoundingClientRect();
          return {
            stageW: stageRect ? Math.round(stageRect.width) : 0,
            introGap: stageRect && introRect ? Math.round(stageRect.top - introRect.bottom) : null,
            gallery: document.querySelectorAll(".docs-specimen-card").length,
          };
        });
        assert.ok(
          metrics.stageW >= 780 && metrics.stageW <= 960,
          `${slug}: expected stage width ~854px at 1536x960, got ${metrics.stageW}px`,
        );
        if (metrics.introGap !== null) {
          assert.ok(
            metrics.introGap >= 12,
            `${slug}: expected intro spacing >= 12px, got ${metrics.introGap}px`,
          );
        }
        if (slug === "accordion") {
          assert.equal(metrics.gallery, 3, "accordion: expected 3 live gallery cards");
        }
      }

      await openDocsRoute(page, server.origin, "radio-group", { embedded: true });
      assert.equal(
        await page.locator(".docs-specimen-card").count(),
        3,
        "radio-group: expected 3 live gallery cards",
      );

      // buy-me-coffee: gallery cards >= 360px wide and cup artwork does not overlap headline.
      await openDocsRoute(page, server.origin, "buy-me-coffee", { embedded: false });
      const bmcChecks = await page.evaluate(() =>
        [...document.querySelectorAll(".docs-specimen-card")].map((card) => {
          const cardRect = card.getBoundingClientRect();
          const cup = card.querySelector("svg")?.getBoundingClientRect();
          const headline = card.querySelector("h2, h3, strong, [class*='title']")?.getBoundingClientRect();
          const overlaps =
            cup &&
            headline &&
            cup.left < headline.right - 2 &&
            cup.right > headline.left + 2 &&
            cup.top < headline.bottom - 2 &&
            cup.bottom > headline.top + 2;
          return { width: Math.round(cardRect.width), overlaps: Boolean(overlaps) };
        }),
      );
      assert.ok(bmcChecks.length >= 1, "buy-me-coffee: expected gallery cards");
      for (const card of bmcChecks) {
        assert.ok(card.width >= 360, `buy-me-coffee: card width ${card.width}px < 360px`);
        assert.equal(card.overlaps, false, "buy-me-coffee: cup overlaps headline");
      }

      // empty: single stacked showcase without gallery.
      await openDocsRoute(page, server.origin, "empty", { embedded: false });
      assert.equal(await page.locator(".docs-specimen-card").count(), 0, "empty: expected gallery === 0");
    } finally {
      await desktopCtx.close();
    }

    // Mobile 390x844 header & Browse drawer.
    const mobileCtx = await browser.newContext(MOBILE_390);
    try {
      await installDarkModeInit(mobileCtx);
      const page = await mobileCtx.newPage();
      attachErrorCollectors(page, "group2-mobile", errors);
      await openDocsRoute(page, server.origin, "accordion", { embedded: true });
      const browse = page.locator("#docs-mobile-browse").first();
      await browse.waitFor({ state: "visible", timeout: 10000 });
      await browse.tap();
      const drawer = page.locator(".docs-mobile-sidebar").first();
      await drawer.waitFor({ state: "visible", timeout: 5000 });
      await page.waitForFunction(
        () => {
          const panel = document.querySelector(".v-motion-drawer__panel");
          return panel && Math.round(panel.getBoundingClientRect().left) === 12;
        },
        undefined,
        { timeout: 5000 },
      );
      await waitAnimationFrames(page.mainFrame(), 2);
      const drawerMetrics = await page.evaluate(() => {
        const panel = document.querySelector(".v-motion-drawer__panel");
        const scroll = document.querySelector(".docs-mobile-drawer-scroll");
        const footer = document.querySelector('.docs-mobile-sidebar [data-slot="sidebar-footer"]');
        const pr = panel?.getBoundingClientRect();
        const sr = scroll?.getBoundingClientRect();
        const fr = footer?.getBoundingClientRect();
        return {
          top: pr ? Math.round(pr.top) : 0,
          left: pr ? Math.round(pr.left) : 0,
          width: pr ? Math.round(pr.width) : 0,
          height: pr ? Math.round(pr.height) : 0,
          scrollH: sr ? Math.round(sr.height) : 0,
          scrollToFooterGap: sr && fr ? Math.round(fr.top - sr.bottom) : 999,
          footerToPanelGap: pr && fr ? Math.round(pr.bottom - fr.bottom) : 999,
        };
      });
      assert.ok(
        drawerMetrics.width >= 320 && drawerMetrics.width <= 360,
        `mobile drawer width out of range: ${JSON.stringify(drawerMetrics)}`,
      );
      assert.ok(
        drawerMetrics.height >= 790 && drawerMetrics.height <= 835,
        `mobile drawer height out of range: ${JSON.stringify(drawerMetrics)}`,
      );
      assert.ok(
        drawerMetrics.top >= 8 && drawerMetrics.left >= 8,
        `mobile drawer expected inset panel: ${JSON.stringify(drawerMetrics)}`,
      );
      assert.ok(
        drawerMetrics.scrollH >= 500 &&
          drawerMetrics.scrollToFooterGap <= 24 &&
          drawerMetrics.footerToPanelGap <= 24,
        `mobile drawer scroll area leaves dead gap: ${JSON.stringify(drawerMetrics)}`,
      );

      await drawer.getByRole("button", { name: "Search components", exact: true }).tap();
      const input = page.locator(".docs-search-dialog input");
      await input.waitFor();
      await waitAnimationFrames(page.mainFrame(), 2);
      // Typing on the page exposes a stolen focus that input.fill() would conceal.
      await page.keyboard.type("accordion");
      assert.equal(await input.inputValue(), "accordion");
      await page.keyboard.press("Escape");
      await input.waitFor({ state: "hidden" });
      await page.locator("#docs-mobile-browse:focus").waitFor({ timeout: 3000 });
    } finally {
      await mobileCtx.close();
    }

    assert.equal(errors.length, 0, `Group 2 runtime errors: ${errors.join(" | ")}`);
  });

  test("Groups 3 & 4: inline viewport overlays render full-viewport unclipped and sidebar holds", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(context);
      const page = await context.newPage();
      attachErrorCollectors(page, "groups34-desktop", errors);

      // Dialog: all 3 appearances inline, full-viewport backdrop, body height > 100px.
      await openDocsRoute(page, server.origin, "dialog", { embedded: false });
      assert.equal(await page.locator("iframe.docs-embed-frame").count(), 0, "dialog must be inline");
      for (const appearance of ["Confirmation", "Editor", "Exhibit"]) {
        await pickWorkbenchOption(page, /Appearance|Variant/i, appearance);
        await page.locator('[data-slot="dialog-trigger"]').first().click();
        const content = page.locator('[data-slot="dialog-content"]').first();
        await content.waitFor({ state: "visible", timeout: 5000 });
        await waitAnimationFrames(page.mainFrame(), 2);
        const metrics = await page.evaluate(() => {
          const overlay = document.querySelector('[data-slot="dialog-overlay"]');
          const dlg = document.querySelector('[data-slot="dialog-content"]');
          const or = overlay?.getBoundingClientRect();
          const dr = dlg?.getBoundingClientRect();
          return {
            overlayW: or ? or.width : 0,
            overlayH: or ? or.height : 0,
            vw: window.innerWidth,
            vh: window.innerHeight,
            bodyH: dr ? dr.height : 0,
          };
        });
        assert.ok(
          metrics.overlayW >= metrics.vw - 2 && metrics.overlayH >= metrics.vh - 2,
          `dialog ${appearance}: overlay not full viewport ${JSON.stringify(metrics)}`,
        );
        assert.ok(
          metrics.bodyH > 100,
          `dialog ${appearance}: body clipped (${metrics.bodyH}px)`,
        );
        await page.keyboard.press("Escape");
        await content.waitFor({ state: "hidden", timeout: 5000 });
      }

      // Hover card: Preview (>240), Identity (>=170), Media (>280) inline with zero internal scroll clipping.
      await openDocsRoute(page, server.origin, "hover-card", { embedded: false });
      assert.equal(await page.locator("iframe.docs-embed-frame").count(), 0, "hover-card must be inline");
      for (const [appearance, minHeight] of [
        ["Preview", 240],
        ["Identity", 170],
        ["Media", 280],
      ]) {
        await pickWorkbenchOption(page, /Appearance|Variant/i, appearance);
        const trigger = page.locator('[data-slot="hover-card-trigger"]').first();
        await trigger.click();
        const card = page.locator('[data-slot="hover-card-content"]').first();
        await card.waitFor({ state: "visible", timeout: 5000 });
        await waitAnimationFrames(page.mainFrame(), 2);
        const metrics = await card.evaluate((el) => {
          const vp = el.querySelector('[data-slot="scroll-area-viewport"]') || el;
          return {
            height: el.getBoundingClientRect().height,
            contentScrollOverflow: el.scrollHeight - el.clientHeight,
            vpScrollOverflow: vp.scrollHeight - vp.clientHeight,
          };
        });
        assert.ok(
          metrics.height >= minHeight,
          `hover-card ${appearance}: height < ${minHeight} (${JSON.stringify(metrics)})`,
        );
        assert.ok(
          metrics.vpScrollOverflow <= 2,
          `hover-card ${appearance}: unexpected viewport scroll clipping (${JSON.stringify(metrics)})`,
        );
        await page.keyboard.press("Escape");
        await card.waitFor({ state: "hidden", timeout: 5000 }).catch(async () => {
          await page.mouse.click(4, 4);
          await card.waitFor({ state: "hidden", timeout: 5000 });
        });
      }

      // Alert dialog inline.
      await openDocsRoute(page, server.origin, "alert-dialog", { embedded: false });
      assert.equal(await page.locator("iframe.docs-embed-frame").count(), 0, "alert-dialog must be inline");
      await page.locator('[data-slot="alert-dialog-trigger"]').first().click();
      const alertDlg = page.locator('[data-slot="alert-dialog-content"]').first();
      await alertDlg.waitFor({ state: "visible", timeout: 5000 });
      await page.keyboard.press("Escape");
      await alertDlg.waitFor({ state: "hidden", timeout: 5000 });

      // Drawer inline full-viewport width and description contrast (dark & light).
      await openDocsRoute(page, server.origin, "drawer", { embedded: false });
      assert.equal(await page.locator("iframe.docs-embed-frame").count(), 0, "drawer must be inline");
      await page.locator('[data-slot="drawer-trigger"], .v-drawer-example button').first().click();
      const drawerContent = page.locator('[data-slot="drawer-content"], [data-slot="drawer-overlay"]').first();
      await drawerContent.waitFor({ state: "visible", timeout: 5000 });
      const drawerDark = await page.evaluate(() => {
        const el =
          document.querySelector('[data-slot="drawer-overlay"]') ||
          document.querySelector('[data-slot="drawer-content"]');
        const title = document.querySelector('[data-slot="drawer-title"]');
        const desc = document.querySelector('[data-slot="drawer-description"]');
        return {
          width: el ? el.getBoundingClientRect().width : 0,
          titleColor: title ? getComputedStyle(title).color : "",
          descColor: desc ? getComputedStyle(desc).color : "",
          vOnInk: desc ? getComputedStyle(desc).getPropertyValue("--v-on-ink").trim() : "",
        };
      });
      assert.ok(drawerDark.width >= 1530, `drawer: expected full-viewport width, got ${drawerDark.width}px`);
      assert.ok(drawerDark.descColor, "drawer dark: missing description color");
      assert.equal(
        drawerDark.descColor,
        drawerDark.titleColor,
        `drawer dark: description color ${drawerDark.descColor} must match title/on-ink ${drawerDark.titleColor} (${drawerDark.vOnInk})`,
      );
      const drawerLight = await page.evaluate(() => {
        const root = document.documentElement;
        const scope = document.querySelector('[data-slot="theme-scope"]');
        const prevRoot = root.getAttribute("data-mode");
        const prevScope = scope?.getAttribute("data-mode");
        root.setAttribute("data-mode", "light");
        if (scope) scope.setAttribute("data-mode", "light");
        const title = document.querySelector('[data-slot="drawer-title"]');
        const desc = document.querySelector('[data-slot="drawer-description"]');
        const result = {
          titleColor: title ? getComputedStyle(title).color : "",
          descColor: desc ? getComputedStyle(desc).color : "",
          vOnInk: desc ? getComputedStyle(desc).getPropertyValue("--v-on-ink").trim() : "",
        };
        if (prevRoot === null) root.removeAttribute("data-mode");
        else root.setAttribute("data-mode", prevRoot);
        if (scope) {
          if (prevScope === null) scope.removeAttribute("data-mode");
          else scope.setAttribute("data-mode", prevScope);
        }
        return result;
      });
      assert.ok(drawerLight.descColor, "drawer light: missing description color");
      assert.equal(
        drawerLight.descColor,
        drawerLight.titleColor,
        `drawer light: description color ${drawerLight.descColor} must match title/on-ink ${drawerLight.titleColor} (${drawerLight.vOnInk})`,
      );
      await page.keyboard.press("Escape");

      // Linear modal inline full-viewport backdrop and unclipped centered width.
      await openDocsRoute(page, server.origin, "linear-modal", { embedded: false });
      assert.equal(await page.locator("iframe.docs-embed-frame").count(), 0, "linear-modal must be inline");
      await page.locator(".v-linear-example button, [data-slot=\"linear-modal-trigger\"]").first().click();
      const linearOverlay = page.locator('[data-slot="linear-modal-overlay"], .v-linear-modal__backdrop, [role="dialog"]').first();
      await linearOverlay.waitFor({ state: "visible", timeout: 5000 });
      const linearMetrics = await page.evaluate(() => {
        const backdrop = document.querySelector('[data-slot="linear-modal-overlay"], .v-linear-modal__backdrop');
        const dialog = document.querySelector('[role="dialog"]');
        return {
          backdropW: backdrop ? backdrop.getBoundingClientRect().width : 0,
          dialogW: dialog ? dialog.getBoundingClientRect().width : 0,
          vw: window.innerWidth,
        };
      });
      assert.ok(
        linearMetrics.dialogW >= 320 &&
          (linearMetrics.backdropW === 0 || linearMetrics.backdropW >= linearMetrics.vw - 2),
        `linear-modal: ${JSON.stringify(linearMetrics)}`,
      );
      await page.keyboard.press("Escape");

      // Sidebar regression check.
      await openDocsRoute(page, server.origin, "sidebar", { embedded: false });
      const sidebarBox = await page.locator(".docs-preview-stage .v-sidebar-example").first().boundingBox();
      assert.ok(sidebarBox && sidebarBox.width > 200 && sidebarBox.height > 120, "sidebar regression");
    } finally {
      await context.close();
    }

    // Short screen 1280x600: dialog scrollable and Escape returns focus.
    const shortCtx = await browser.newContext(SHORT_SCREEN);
    try {
      await installDarkModeInit(shortCtx);
      const page = await shortCtx.newPage();
      attachErrorCollectors(page, "groups34-short", errors);
      await openDocsRoute(page, server.origin, "dialog", { embedded: false });
      const trigger = page.locator('[data-slot="dialog-trigger"]').first();
      await trigger.click();
      const dlg = page.locator('[data-slot="dialog-content"]').first();
      await dlg.waitFor({ state: "visible", timeout: 5000 });
      const shortState = await dlg.evaluate((el) => {
        const scroller = el.querySelector('[data-slot="scroll-area-viewport"]') || el;
        return {
          overflowY: getComputedStyle(scroller).overflowY,
          scrollHeight: scroller.scrollHeight,
          clientHeight: el.clientHeight,
          scrollerClientHeight: scroller.clientHeight,
          maxH: parseFloat(getComputedStyle(el).maxHeight) || window.innerHeight,
        };
      });
      assert.ok(
        shortState.clientHeight <= 600 &&
          (shortState.overflowY === "auto" ||
            shortState.overflowY === "scroll" ||
            shortState.scrollHeight <= shortState.scrollerClientHeight + 2),
        `dialog short-screen 1280x600: ${JSON.stringify(shortState)}`,
      );
      await page.keyboard.press("Escape");
      await dlg.waitFor({ state: "hidden", timeout: 5000 });
      const focusBack = await page.evaluate(() =>
        Boolean(document.activeElement?.matches?.('[data-slot="dialog-trigger"]')),
      );
      assert.equal(focusBack, true, "dialog: Escape must return focus to trigger");
    } finally {
      await shortCtx.close();
    }

    assert.equal(errors.length, 0, `Groups 3 & 4 runtime errors: ${errors.join(" | ")}`);
  });

  test("Groups 5, 6, 7: patterns, transitions, accordion-gallery, image-trail, and ripple-distortion", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(context);
      const page = await context.newPage();
      attachErrorCollectors(page, "groups567", errors);

      for (const slug of ["folds-background", "weave-background"]) {
        const scope = await openDocsRoute(page, server.origin, slug, { embedded: true });
        const text = await scope.evaluate(() => document.body.innerText);
        assert.ok(text.includes("Pattern spacing"), `${slug}: missing Pattern spacing slider`);
        assert.ok(text.includes("Pattern strength"), `${slug}: missing Pattern strength slider`);
        assert.ok(text.includes("24 px"), `${slug}: expected 24 px default spacing readout`);
        assert.ok(text.includes("16%"), `${slug}: expected 16% default strength readout`);
        const spacingSlider = scope.getByRole("slider", { name: "Pattern spacing" }).first();
        const strengthSlider = scope.getByRole("slider", { name: "Pattern strength" }).first();
        for (let i = 0; i < 4; i++) await spacingSlider.press("ArrowRight");
        for (let i = 0; i < 2; i++) await strengthSlider.press("ArrowRight");
        await scope.waitForFunction(
          () => document.body.innerText.includes("40 px") && document.body.innerText.includes("18%"),
          undefined,
          { timeout: 5000 },
        );
        await scope.getByRole("button", { name: "Add a note", exact: true }).first().click();
        await scope.waitForFunction(
          () => document.body.innerText.includes("1 note added."),
          undefined,
          { timeout: 5000 },
        );
      }

      for (const slug of ["dither-dissolve", "pixel-swap"]) {
        const scope = await openDocsRoute(page, server.origin, slug, { embedded: true });
        const artworkCount = await scope.locator('[data-slot="shape-artwork"]').count();
        assert.ok(artworkCount >= 1, `${slug}: expected illustrated ShapeArtwork scene`);
        const toggleBtn = scope.getByRole("button", { name: /Change scene|Swap the study/i }).first();
        const before = await toggleBtn.getAttribute("aria-pressed");
        await toggleBtn.click();
        await scope.waitForFunction(
          (prev) => {
            const btn = [...document.querySelectorAll("button")].find((b) =>
              /Change scene|Swap the study/i.test(b.innerText || ""),
            );
            return btn?.getAttribute("aria-pressed") !== prev;
          },
          before,
          { timeout: 5000 },
        );
      }

      // accordion-gallery vertical height > 500px.
      let scope = await openDocsRoute(page, server.origin, "accordion-gallery", { embedded: true });
      await pickWorkbenchOption(page, /Variant|Orientation|Appearance/i, "Vertical");
      await waitAnimationFrames(scope, 3);
      const galleryHeight = await scope.evaluate(() => {
        const el = document.querySelector('[data-slot="accordion-gallery"], .v-accordion-gallery');
        return el ? Math.round(el.getBoundingClientRect().height) : 0;
      });
      assert.ok(galleryHeight > 500, `accordion-gallery: expected vertical height > 500px, got ${galleryHeight}px`);

      // image-trail: empty active canvas at rest.
      scope = await openDocsRoute(page, server.origin, "image-trail", { embedded: true });
      const trailState = await scope.evaluate(() => {
        const canvas = document.querySelector("canvas");
        const rect = canvas?.getBoundingClientRect();
        const trailImgs = document.querySelectorAll('[data-slot="image-trail"] img[data-active="true"]').length;
        return {
          hasCanvas: Boolean(canvas && rect && rect.width > 100 && rect.height > 100),
          trailImgs,
        };
      });
      assert.equal(trailState.hasCanvas, true, "image-trail: expected active canvas");
      assert.equal(trailState.trailImgs, 0, "image-trail: expected empty trail at rest");

      // ripple-distortion: 320px height.
      scope = await openDocsRoute(page, server.origin, "ripple-distortion", { embedded: true });
      const rippleH = await scope.evaluate(() => {
        const el = document.querySelector('[data-slot="ripple-distortion"], canvas');
        return el ? Math.round(el.getBoundingClientRect().height) : 0;
      });
      assert.ok(
        rippleH >= 300 && rippleH <= 340,
        `ripple-distortion: expected height ~320px, got ${rippleH}px`,
      );
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Groups 5-7 runtime errors: ${errors.join(" | ")}`);
  });

  test("Group 8: bar-chart and radar-chart share modes, 7-day data, Sample data, Show data, and legend state", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(context);
      const page = await context.newPage();
      attachErrorCollectors(page, "group8", errors);

      for (const [slug, seriesA, seriesB, expectedRows] of [
        ["bar-chart", "Notes", "Ideas", 14],
        ["radar-chart", "This month", "Last month", 10],
      ]) {
        const scope = await openDocsRoute(page, server.origin, slug, { embedded: true });
        const bodyText = await scope.evaluate(() => document.body.innerText);
        assert.ok(
          bodyText.includes(seriesA) && bodyText.includes(seriesB),
          `${slug}: missing ${seriesA}/${seriesB}`,
        );
        assert.ok(bodyText.includes("Sample data"), `${slug}: missing Sample data control`);

        // Stacked Variants gallery should expose 3 live cards (Analysis / Brief / Ledger).
        const galleryCount = await page.evaluate(
          () => document.querySelectorAll(".docs-specimen-gallery .docs-specimen-card").length,
        );
        assert.equal(galleryCount, 3, `${slug}: expected 3 stacked gallery cards, got ${galleryCount}`);

        // Show data table toggle reveals expected rows.
        const showDataBtn = scope.getByRole("button", { name: /Show data/i }).first();
        await showDataBtn.click();
        await scope.locator("table").first().waitFor({ state: "visible", timeout: 5000 });
        const rowCount = await scope.locator("table tbody tr").count();
        assert.equal(rowCount, expectedRows, `${slug}: expected ${expectedRows} data rows, got ${rowCount}`);

        // Legend toggle preserved across Analysis -> Brief -> Ledger AND internal side-by-side grid holds.
        const legendBtn = scope.locator("button.v-chart-legend__item[aria-pressed]").first();
        await legendBtn.click();
        await scope.waitForFunction(
          () =>
            document
              .querySelector("button.v-chart-legend__item[aria-pressed]")
              ?.getAttribute("aria-pressed") === "false",
          undefined,
          { timeout: 5000 },
        );
        for (const mode of ["Brief", "Ledger"]) {
          await pickWorkbenchOption(page, /\bVariant\b/i, mode);
          await waitAnimationFrames(scope, 3);
          assert.equal(
            await scope.locator("button.v-chart-legend__item[aria-pressed]").first().getAttribute("aria-pressed"),
            "false",
            `${slug}: legend toggle must persist on ${mode}`,
          );
          if (slug === "bar-chart") {
            const layout = await scope.evaluate((m) => {
              const leftEl =
                m === "Brief"
                  ? document.querySelector(".v-chart-frame .v-chart-summary")
                  : document.querySelector(".v-chart-frame .v-chart-frame__content");
              const rightEl =
                m === "Brief"
                  ? document.querySelector(".v-chart-frame .v-chart-frame__content")
                  : document.querySelector(".v-chart-frame .v-chart-frame__table");
              const lr = leftEl?.getBoundingClientRect();
              const rr = rightEl?.getBoundingClientRect();
              return {
                leftRight: lr ? Math.round(lr.right) : 0,
                leftTop: lr ? Math.round(lr.top) : 0,
                leftBottom: lr ? Math.round(lr.bottom) : 0,
                rightLeft: rr ? Math.round(rr.left) : 0,
                rightTop: rr ? Math.round(rr.top) : 0,
                rightBottom: rr ? Math.round(rr.bottom) : 0,
              };
            }, mode);
            assert.ok(
              layout.leftRight > 0 &&
                layout.rightLeft >= layout.leftRight - 2 &&
                layout.leftTop < layout.rightBottom &&
                layout.rightTop < layout.leftBottom,
              `${slug} ${mode}: expected side-by-side internal layout, got ${JSON.stringify(layout)}`,
            );
          }
        }
      }
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Group 8 runtime errors: ${errors.join(" | ")}`);
  });

  test("Group 9 & promoted fixes: select, tree, action-dock, checkbox, and agent-chat", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext(DESKTOP_DARK);
    try {
      await installDarkModeInit(context);
      const page = await context.newPage();
      attachErrorCollectors(page, "group9-promoted", errors);

      // Select: Field / Action (Apply) / Rich (descriptions).
      let scope = await openDocsRoute(page, server.origin, "select", { embedded: true });
      await pickWorkbenchOption(page, /Variant/i, "Action");
      await waitAnimationFrames(scope, 2);
      await scope.getByRole("button", { name: /Apply/i }).first().waitFor({ state: "visible", timeout: 5000 });
      await pickWorkbenchOption(page, /Variant/i, "Rich");
      await waitAnimationFrames(scope, 2);
      await scope.locator('[data-slot="select-trigger"]').first().click();
      const descCount = await scope.locator(".v-select__description").count();
      assert.ok(descCount > 0, "select Rich: expected .v-select__description items");
      await page.keyboard.press("Escape");

      // Tree: Branch ledger / Loading / Empty / Failed retry resolves to source-note.md.
      scope = await openDocsRoute(page, server.origin, "tree", { embedded: true });
      for (const variant of ["Loading branch", "Empty branch", "Failed branch"]) {
        await pickWorkbenchOption(page, /Variant/i, variant);
        await waitAnimationFrames(scope, 2);
      }
      const retry = scope.locator('[data-slot="tree-retry"]').first();
      await retry.waitFor({ state: "visible", timeout: 5000 });
      await retry.click();
      await scope.waitForFunction(
        () => document.body.innerText.includes("source-note.md"),
        undefined,
        { timeout: 10000 },
      );

      // Action dock: circular selected pill (border-radius >= 99px).
      scope = await openDocsRoute(page, server.origin, "action-dock", { embedded: true });
      const pillRadii = await scope.evaluate(() => {
        const pill = document.querySelector('.v-organism[data-kind="dock"] .v-glide__pill');
        const pillI = document.querySelector('.v-organism[data-kind="dock"] .v-glide__pill > i');
        return {
          pill: pill ? parseFloat(getComputedStyle(pill).borderRadius) || 0 : 0,
          pillI: pillI ? parseFloat(getComputedStyle(pillI).borderRadius) || 0 : 0,
        };
      });
      assert.ok(
        pillRadii.pill >= 99 && pillRadii.pillI >= 99,
        `action-dock: expected circular selected pill radius >= 99px, got ${JSON.stringify(pillRadii)}`,
      );

      // Checkbox: horizontal Card / Chip layouts.
      scope = await openDocsRoute(page, server.origin, "checkbox", { embedded: false });
      for (const variant of ["Card", "Chip"]) {
        await pickWorkbenchOption(page, /Variant|Appearance/i, variant);
        await waitAnimationFrames(scope, 2);
        const tops = await page.evaluate(() => {
          const items = [...document.querySelectorAll('.docs-preview-stage [data-slot="checkbox"]')];
          return items.slice(0, 2).map((el) => Math.round(el.getBoundingClientRect().top));
        });
        assert.ok(
          tops.length >= 2 && Math.abs(tops[0] - tops[1]) <= 16,
          `checkbox ${variant}: expected horizontal layout, got tops=${JSON.stringify(tops)}`,
        );
      }

      // Agent chat: typed composer submission succeeds with zero console/page errors.
      scope = await openDocsRoute(page, server.origin, "agent-chat", { embedded: true });
      const composer = scope.locator(".v-agent-chat__input, textarea").first();
      await composer.waitFor({ state: "visible", timeout: 5000 });
      await composer.fill("Summarize this week's notes.");
      await scope.locator("button.v-agent-chat__send, button[type=\"submit\"]").first().click();
      await scope.waitForFunction(
        () => document.body.innerText.includes("Summarize this week's notes."),
        undefined,
        { timeout: 5000 },
      );
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Group 9 & promoted runtime errors: ${errors.join(" | ")}`);
  });
});
