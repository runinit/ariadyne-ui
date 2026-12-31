// Editorial showcase parity and live theme/presentation contract tests.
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

const HOST_INLINE_ROUTES = [
  { slug: "hero-button", selector: ".v-hero-demo" },
  { slug: "option-wheel", selector: ".v-wheel-example" },
  { slug: "number-input", selector: ".v-adjustment-example" },
  { slug: "native-select", selector: ".v-form-example" },
  { slug: "sidebar", selector: ".v-sidebar-example" },
  { slug: "questionnaire", selector: ".v-questionnaire-example" },
  { slug: "progress", selector: ".v-progress-example" },
  { slug: "alert", selector: ".v-message-example" },
  { slug: "spinner", selector: ".v-loader-example" },
  { slug: "skeleton", selector: ".v-loading-example" },
  { slug: "badge", selector: ".v-badge-example" },
  { slug: "dialog", selector: ".v-dialog-example" },
  { slug: "hover-card", selector: ".v-hovercard-example" },
  { slug: "linear-modal", selector: ".v-linear-example" },
];

const EMBED_ROUTES = [
  { slug: "calendar", selector: ".v-calendar-example" },
  { slug: "toast", selector: ".v-toast-demo" },
  { slug: "toggle", selector: ".v-toggle-example" },
  { slug: "select", selector: ".v-form-example" },
  { slug: "avatar", selector: ".v-identity-example" },
  { slug: "activity-feed", selector: ".v-activity-example" },
  { slug: "agent-chat", selector: ".v-agent-chat-demo" },
  { slug: "agent-state", selector: ".v-agent-state-demo" },
  { slug: "table", selector: ".v-table-demo" },
  { slug: "tree", selector: ".v-tree-example" },
  { slug: "item", selector: ".v-item-example" },
  { slug: "milestone-path", selector: ".v-milestone-example" },
  { slug: "tooltip", selector: ".v-tooltip-example" },
  { slug: "chart", selector: ".v-chart-example" },
  { slug: "chart-tooltip", selector: ".v-chart-tooltip-example" },
];

const ALL_ROUTES = [
  ...HOST_INLINE_ROUTES.map((route) => ({ ...route, kind: "host" })),
  ...EMBED_ROUTES.map((route) => ({ ...route, kind: "embed" })),
];

const VIEWPORTS = [
  {
    name: "desktop-1280",
    options: { viewport: { width: 1280, height: 900 }, hasTouch: false, isMobile: false },
    checkTouchTargets: false,
  },
  {
    name: "mobile-390",
    options: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
    checkTouchTargets: true,
  },
  {
    name: "mobile-320",
    options: { viewport: { width: 320, height: 844 }, hasTouch: true, isMobile: true },
    checkTouchTargets: false,
  },
];

const THEME_HOST_ROUTES = [
  { slug: "sidebar", selector: ".v-sidebar-example" },
  { slug: "progress", selector: ".v-progress-example" },
  { slug: "option-wheel", selector: ".v-wheel-example" },
  { slug: "alert", selector: ".v-message-example" },
];

const THEME_EMBED_ROUTES = [
  { slug: "calendar", selector: ".v-calendar-example" },
  { slug: "table", selector: ".v-table-demo" },
  { slug: "tree", selector: ".v-tree-example" },
  { slug: "chart", selector: ".v-chart-example" },
];

async function inspectRoot(scope, { selector, slug, checkTouchTargets }) {
  return scope.evaluate(
    ({ sel, routeSlug, touchCheck }) => {
      const root = document.querySelector(sel);
      if (!root) {
        return {
          found: false,
          width: 0,
          height: 0,
          scrollWidth: document.documentElement.scrollWidth,
          innerWidth: window.innerWidth,
          smallButtons: [],
        };
      }
      const rect = root.getBoundingClientRect();
      const smallButtons = [];
      if (touchCheck) {
        for (const btn of root.querySelectorAll("button.v-btn")) {
          if (btn.closest("[hidden], [inert]")) continue;
          const style = getComputedStyle(btn);
          if (style.display === "none" || style.visibility === "hidden") continue;
          const br = btn.getBoundingClientRect();
          if (br.width === 0 || br.height === 0) continue;
          if (br.height < 43.5) {
            const text = (btn.innerText || btn.getAttribute("aria-label") || "")
              .replace(/\s+/g, " ")
              .trim()
              .slice(0, 60);
            smallButtons.push({
              route: routeSlug,
              text,
              width: Number(br.width.toFixed(1)),
              height: Number(br.height.toFixed(1)),
              className: btn.className,
              slot: btn.getAttribute("data-slot"),
            });
          }
        }
      }
      return {
        found: true,
        width: Number(rect.width.toFixed(1)),
        height: Number(rect.height.toFixed(1)),
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
        smallButtons,
      };
    },
    { sel: selector, routeSlug: slug, touchCheck: checkTouchTargets },
  );
}

describe("Editorial showcase parity and live theme engine", () => {
  let docsBundle = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    console.log(
      `[showcase_parity] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsBundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  for (const vp of VIEWPORTS) {
    test(`Editorial showcase layout and non-collapse at ${vp.name}`, async (t) => {
      if (requireOrSkipBundle(t, docsBundle)) return;

      const errors = [];
      const failures = [];
      const smallButtons = [];
      const context = await browser.newContext(vp.options);
      try {
        const page = await context.newPage();
        attachErrorCollectors(page, vp.name, errors);

        for (const route of ALL_ROUTES) {
          const isEmbed = route.kind === "embed";
          await page.goto(`${server.origin}/docs/${route.slug}`, {
            waitUntil: "domcontentloaded",
          });
          await waitForDocsReady(page, {
            expectMainEmbed: isEmbed,
            expectedReadyEmbeds: isEmbed ? 1 : 0,
          });

          const hostOverflow = await page.evaluate(() => ({
            scrollWidth: document.documentElement.scrollWidth,
            innerWidth: window.innerWidth,
          }));
          if (hostOverflow.scrollWidth > hostOverflow.innerWidth + 1) {
            failures.push(
              `${vp.name} /docs/${route.slug} host horizontal overflow: scrollWidth=${hostOverflow.scrollWidth} > innerWidth=${hostOverflow.innerWidth}`,
            );
          }

          if (isEmbed) {
            const scope = await getMainEmbedFrame(page);
            if (!scope) {
              failures.push(`${vp.name} /docs/${route.slug}: missing main embed frame`);
              continue;
            }
            await scope.locator("#embed-stage").waitFor({ state: "attached", timeout: 10000 });
            await scope.waitForFunction(
              (expectedName) =>
                document.getElementById("embed-stage")?.getAttribute("data-name") === expectedName,
              route.slug,
              { timeout: 10000 },
            );
            await scope.locator(route.selector).first().waitFor({
              state: "visible",
              timeout: 10000,
            });
            const report = await inspectRoot(scope, {
              selector: route.selector,
              slug: route.slug,
              checkTouchTargets: vp.checkTouchTargets,
            });
            if (!report.found) {
              failures.push(
                `${vp.name} /docs/${route.slug} (embed): missing root ${route.selector}`,
              );
            } else if (report.width <= 200 || report.height <= 20) {
              failures.push(
                `${vp.name} /docs/${route.slug} (embed): collapsed root ${route.selector} (${report.width}x${report.height})`,
              );
            }
            if (report.scrollWidth > report.innerWidth + 1) {
              failures.push(
                `${vp.name} /docs/${route.slug} (embed) iframe horizontal overflow: scrollWidth=${report.scrollWidth} > innerWidth=${report.innerWidth}`,
              );
            }
            smallButtons.push(...report.smallButtons);
          } else {
            const scopedSelector = `.docs-preview-stage ${route.selector}`;
            await page.locator(scopedSelector).first().waitFor({
              state: "visible",
              timeout: 10000,
            });
            const report = await inspectRoot(page, {
              selector: scopedSelector,
              slug: route.slug,
              checkTouchTargets: vp.checkTouchTargets,
            });
            if (!report.found) {
              failures.push(
                `${vp.name} /docs/${route.slug} (host): missing root ${scopedSelector}`,
              );
            } else if (report.width <= 200 || report.height <= 20) {
              failures.push(
                `${vp.name} /docs/${route.slug} (host): collapsed root ${scopedSelector} (${report.width}x${report.height})`,
              );
            }
            smallButtons.push(...report.smallButtons);
          }
        }
      } finally {
        await context.close();
      }

      assert.equal(errors.length, 0, `${vp.name} runtime errors: ${errors.join(" | ")}`);
      assert.deepEqual(failures, [], `${vp.name} layout failures:\n${failures.join("\n")}`);
      if (vp.checkTouchTargets) {
        assert.deepEqual(
          smallButtons,
          [],
          `${vp.name} button.v-btn touch targets below 44px height:\n${smallButtons
            .map(
              (b) =>
                `  /docs/${b.route}: "${b.text}" (${b.width}x${b.height}, class=${JSON.stringify(b.className)}, slot=${JSON.stringify(b.slot)})`,
            )
            .join("\n")}`,
        );
      }
    });
  }

  test("Live color and theme engine propagates Rosé Pine, compact density, and reduced motion across host and embed showcases", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];

    // 1. Host inline showcases + per-stage ThemeScope isolation (light -> dark -> light).
    const hostCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      await hostCtx.addInitScript(() => {
        if (window.top !== window) return;
        if (localStorage.getItem("ariadyne-theme") === null) {
          localStorage.setItem(
            "ariadyne-theme",
            JSON.stringify({
              v: 1,
              light: "rose-pine-dawn",
              dark: "rose-pine-moon",
              contrast: 60,
              density: "compact",
              motion: "reduced",
            }),
          );
        }
      });
      const page = await hostCtx.newPage();
      attachErrorCollectors(page, "theme-host-inline", errors);

      for (const route of THEME_HOST_ROUTES) {
        await page.goto(`${server.origin}/docs/${route.slug}`, {
          waitUntil: "domcontentloaded",
        });
        await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 0 });
        await page.locator(`.docs-preview-stage ${route.selector}`).first().waitFor({
          state: "visible",
          timeout: 10000,
        });

        await page.waitForFunction(
          () => {
            const root = document.documentElement;
            return (
              root.getAttribute("data-variant") === "rose-pine-dawn" &&
              root.getAttribute("data-density") === "compact" &&
              root.getAttribute("data-flow") === "off" &&
              root.getAttribute("data-motion-policy") === "reduced"
            );
          },
          undefined,
          { timeout: 10000 },
        );

        const initial = await page.evaluate((sel) => {
          const root = document.documentElement;
          const stage = document.querySelector(".docs-preview-stage");
          const showcase = document.querySelector(`.docs-preview-stage ${sel}`);
          return {
            rootMode: root.getAttribute("data-mode"),
            rootVariant: root.getAttribute("data-variant"),
            rootCanvas: getComputedStyle(root).getPropertyValue("--v-canvas").trim().toLowerCase(),
            rootDensity: root.getAttribute("data-density"),
            rootFlow: root.getAttribute("data-flow"),
            rootMotion: root.getAttribute("data-motion-policy"),
            stageCanvas: stage
              ? getComputedStyle(stage).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            showcaseCanvas: showcase
              ? getComputedStyle(showcase).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
          };
        }, route.selector);

        assert.equal(initial.rootMode, "light", `${route.slug}: expected host data-mode="light"`);
        assert.equal(initial.rootCanvas, "#faf4ed", `${route.slug}: expected Rosé Pine Dawn canvas`);
        assert.equal(initial.rootDensity, "compact", `${route.slug}: expected compact density on host`);
        assert.equal(initial.rootFlow, "off", `${route.slug}: expected data-flow="off" on host`);
        assert.equal(initial.rootMotion, "reduced", `${route.slug}: expected reduced motion on host`);
        assert.equal(initial.stageCanvas, "#faf4ed", `${route.slug}: expected stage Dawn canvas`);
        assert.equal(
          initial.showcaseCanvas,
          "#faf4ed",
          `${route.slug}: expected showcase root to inherit Dawn canvas`,
        );

        // ComponentPreview owns local StageDensity (defaults to Standard); toggle to Compact.
        await page.locator('[data-testid="preview-density-toggle"]').click();
        await page.waitForFunction(
          () =>
            document.querySelector(".docs-preview-stage")?.getAttribute("data-density") ===
            "compact",
          undefined,
          { timeout: 5000 },
        );

        // Cycle per-stage ThemeScope: Auto -> Dark. Must not mutate documentElement data-mode.
        await page.locator('[aria-label^="Preview theme:"]').first().click();
        await page.waitForFunction(
          () => {
            const stage = document.querySelector(".docs-preview-stage");
            return (
              stage?.getAttribute("data-mode") === "dark" &&
              stage?.getAttribute("data-variant") === "rose-pine-moon"
            );
          },
          undefined,
          { timeout: 5000 },
        );

        const darkStage = await page.evaluate((sel) => {
          const root = document.documentElement;
          const stage = document.querySelector(".docs-preview-stage");
          const showcase = document.querySelector(`.docs-preview-stage ${sel}`);
          return {
            rootMode: root.getAttribute("data-mode"),
            rootCanvas: getComputedStyle(root).getPropertyValue("--v-canvas").trim().toLowerCase(),
            stageCanvas: stage
              ? getComputedStyle(stage).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            showcaseCanvas: showcase
              ? getComputedStyle(showcase).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            stageDensity: stage?.getAttribute("data-density") ?? null,
            stageFlow: stage?.getAttribute("data-flow") ?? null,
          };
        }, route.selector);

        assert.equal(
          darkStage.rootMode,
          "light",
          `${route.slug}: per-stage ThemeScope dark switch must not mutate documentElement data-mode`,
        );
        assert.equal(
          darkStage.rootCanvas,
          "#faf4ed",
          `${route.slug}: per-stage ThemeScope dark switch must not mutate documentElement --v-canvas`,
        );
        assert.equal(
          darkStage.stageCanvas,
          "#232136",
          `${route.slug}: expected Rosé Pine Moon canvas inside .docs-preview-stage`,
        );
        assert.equal(
          darkStage.showcaseCanvas,
          "#232136",
          `${route.slug}: expected showcase root to inherit Moon canvas`,
        );
        assert.equal(darkStage.stageDensity, "compact", `${route.slug}: expected compact stage`);
        assert.equal(darkStage.stageFlow, "off", `${route.slug}: expected data-flow="off" on stage`);

        // Cycle per-stage ThemeScope: Dark -> Light.
        await page.locator('[aria-label^="Preview theme:"]').first().click();
        await page.waitForFunction(
          () => {
            const stage = document.querySelector(".docs-preview-stage");
            return (
              stage?.getAttribute("data-mode") === "light" &&
              stage?.getAttribute("data-variant") === "rose-pine-dawn"
            );
          },
          undefined,
          { timeout: 5000 },
        );
        const restoredStage = await page.evaluate(() => ({
          rootMode: document.documentElement.getAttribute("data-mode"),
          stageCanvas: getComputedStyle(document.querySelector(".docs-preview-stage"))
            .getPropertyValue("--v-canvas")
            .trim()
            .toLowerCase(),
        }));
        assert.equal(restoredStage.rootMode, "light");
        assert.equal(restoredStage.stageCanvas, "#faf4ed");
      }
    } finally {
      await hostCtx.close();
    }

    // 2. Iframe embed showcases: live PreviewPresentation propagation without remount.
    const embedCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      await embedCtx.addInitScript(() => {
        if (window.top !== window) return;
        if (localStorage.getItem("ariadyne-theme") === null) {
          localStorage.setItem(
            "ariadyne-theme",
            JSON.stringify({
              v: 1,
              light: "rose-pine-dawn",
              dark: "rose-pine-moon",
              contrast: 60,
              motion: "reduced",
            }),
          );
        }
      });
      const page = await embedCtx.newPage();
      attachErrorCollectors(page, "theme-embed", errors);

      for (const route of THEME_EMBED_ROUTES) {
        await page.goto(`${server.origin}/docs/${route.slug}`, {
          waitUntil: "domcontentloaded",
        });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
        const scope = await getMainEmbedFrame(page);
        assert.ok(scope, `${route.slug}: expected main embed frame`);
        await scope.locator(route.selector).first().waitFor({ state: "visible", timeout: 10000 });

        await scope.waitForFunction(
          () => {
            const root = document.documentElement;
            const stage = document.getElementById("embed-stage");
            return (
              root.getAttribute("data-mode") === "light" &&
              root.getAttribute("data-variant") === "rose-pine-dawn" &&
              root.getAttribute("data-flow") === "off" &&
              root.getAttribute("data-motion-policy") === "reduced" &&
              stage?.getAttribute("data-flow") === "off"
            );
          },
          undefined,
          { timeout: 10000 },
        );

        const lightState = await page.evaluate((sel) => {
          const hostRoot = document.documentElement;
          const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
          const doc = iframe?.contentDocument ?? null;
          const embedRoot = doc?.documentElement ?? null;
          const embedShowcase = doc?.querySelector(sel) ?? null;
          window.__parityEmbed = { doc, embedShowcase };
          return {
            hostCanvas: getComputedStyle(hostRoot).getPropertyValue("--v-canvas").trim().toLowerCase(),
            embedCanvas: embedRoot
              ? getComputedStyle(embedRoot).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            embedFlow: embedRoot?.getAttribute("data-flow") ?? null,
            embedDensity: embedRoot?.getAttribute("data-density") ?? null,
          };
        }, route.selector);

        assert.equal(lightState.hostCanvas, "#faf4ed", `${route.slug}: expected host Dawn canvas`);
        assert.equal(lightState.embedCanvas, "#faf4ed", `${route.slug}: expected embed Dawn canvas`);
        assert.equal(lightState.embedFlow, "off", `${route.slug}: expected embed data-flow="off"`);
        assert.equal(lightState.embedDensity, "standard", `${route.slug}: expected initial standard density`);

        // Toggle compact density live and verify propagation via PreviewPresentation.
        await page.locator('[data-testid="preview-density-toggle"]').click();
        await scope.waitForFunction(
          () =>
            document.documentElement.getAttribute("data-density") === "compact" &&
            document.getElementById("embed-stage")?.getAttribute("data-density") === "compact",
          undefined,
          { timeout: 5000 },
        );

        // Toggle stage mode Auto -> Dark and verify Moon canvas propagates without remount.
        await page.locator('[aria-label^="Preview theme:"]').first().click();
        await scope.waitForFunction(
          () =>
            document.documentElement.getAttribute("data-mode") === "dark" &&
            document.documentElement.getAttribute("data-variant") === "rose-pine-moon",
          undefined,
          { timeout: 5000 },
        );

        const darkState = await page.evaluate((sel) => {
          const check = window.__parityEmbed;
          const hostRoot = document.documentElement;
          const stage = document.querySelector(".docs-preview-stage");
          const iframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
          const doc = iframe?.contentDocument ?? null;
          const embedRoot = doc?.documentElement ?? null;
          const embedStage = doc?.getElementById("embed-stage") ?? null;
          const embedShowcase = doc?.querySelector(sel) ?? null;
          return {
            sameDocument: Boolean(check.doc && doc === check.doc),
            sameShowcase: Boolean(check.embedShowcase && embedShowcase === check.embedShowcase),
            hostMode: hostRoot.getAttribute("data-mode"),
            stageMode: stage?.getAttribute("data-mode") ?? null,
            stageCanvas: stage
              ? getComputedStyle(stage).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            embedMode: embedRoot?.getAttribute("data-mode") ?? null,
            embedVariant: embedRoot?.getAttribute("data-variant") ?? null,
            embedCanvas: embedRoot
              ? getComputedStyle(embedRoot).getPropertyValue("--v-canvas").trim().toLowerCase()
              : null,
            embedDensity: embedRoot?.getAttribute("data-density") ?? null,
            embedStageDensity: embedStage?.getAttribute("data-density") ?? null,
            embedFlow: embedRoot?.getAttribute("data-flow") ?? null,
          };
        }, route.selector);

        assert.equal(darkState.sameDocument, true, `${route.slug}: PreviewPresentation must not remount iframe`);
        assert.equal(darkState.sameShowcase, true, `${route.slug}: PreviewPresentation must keep showcase DOM`);
        assert.equal(darkState.hostMode, "light", `${route.slug}: host documentElement data-mode must stay light`);
        assert.equal(darkState.stageMode, "dark", `${route.slug}: stage data-mode must be dark`);
        assert.equal(darkState.stageCanvas, "#232136", `${route.slug}: expected stage Moon canvas`);
        assert.equal(darkState.embedMode, "dark", `${route.slug}: embed data-mode must be dark`);
        assert.equal(darkState.embedVariant, "rose-pine-moon", `${route.slug}: embed variant must be rose-pine-moon`);
        assert.equal(darkState.embedCanvas, "#232136", `${route.slug}: expected embed Moon canvas`);
        assert.equal(darkState.embedDensity, "compact", `${route.slug}: expected embed compact density`);
        assert.equal(darkState.embedStageDensity, "compact", `${route.slug}: expected #embed-stage compact density`);
        assert.equal(darkState.embedFlow, "off", `${route.slug}: expected embed data-flow="off"`);
      }
    } finally {
      await embedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });

  test("Atelier custom theme resolves light and dark across /workflows ThemeScope and embedded chart", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

    const errors = [];
    const context = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      colorScheme: "light",
    });
    try {
      const page = await context.newPage();
      attachErrorCollectors(page, "atelier-custom-workflows", errors);

      await page.goto(`${server.origin}/workflows`, { waitUntil: "domcontentloaded" });
      await page.locator('[data-testid="wf-theme-scope"]').waitFor({
        state: "visible",
        timeout: 10000,
      });
      await waitForDocsReady(page, { expectMainEmbed: false, expectedReadyEmbeds: 1 });

      const chartFrameHandle = await page.locator(".wf-scope-stage iframe.docs-embed-frame").first().elementHandle();
      const chartFrame = await chartFrameHandle?.contentFrame();
      assert.ok(chartFrame, "Expected embedded workflow-dashboard-chart frame on /workflows");

      await page.evaluate(() => {
        const iframe = document.querySelector(".wf-scope-stage iframe.docs-embed-frame");
        window.__wfChartDoc = iframe?.contentDocument ?? null;
      });

      await page.locator('[data-testid="wf-theme-custom"]').click();
      await page.waitForFunction(
        () => {
          const scope = document.querySelector('[data-testid="wf-theme-scope"]');
          return (
            scope?.getAttribute("data-theme") === "atelier-custom" &&
            scope?.getAttribute("data-variant") === "atelier-custom-light"
          );
        },
        undefined,
        { timeout: 5000 },
      );
      await chartFrame.waitForFunction(
        () => document.documentElement.getAttribute("data-variant") === "atelier-custom-light",
        undefined,
        { timeout: 5000 },
      );

      const lightState = await page.evaluate(() => {
        const scope = document.querySelector('[data-testid="wf-theme-scope"]');
        const iframe = document.querySelector(".wf-scope-stage iframe.docs-embed-frame");
        const doc = iframe?.contentDocument ?? null;
        return {
          hostMode: document.documentElement.getAttribute("data-mode"),
          scopeCanvas: scope
            ? getComputedStyle(scope).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          embedCanvas: doc?.documentElement
            ? getComputedStyle(doc.documentElement).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          sameDocument: Boolean(window.__wfChartDoc && doc === window.__wfChartDoc),
        };
      });

      assert.equal(lightState.hostMode, "light");
      assert.equal(lightState.scopeCanvas, "#f6f2ec", "Expected Atelier custom light canvas on /workflows scope");
      assert.equal(lightState.embedCanvas, "#f6f2ec", "Expected Atelier custom light canvas in dashboard chart embed");
      assert.equal(lightState.sameDocument, true, "Switching to Atelier custom must not remount chart iframe");

      await page.locator('[data-testid="wf-mode-dark"]').click();
      await page.locator('[data-testid="wf-density-compact"]').click();
      await page.locator('[data-testid="wf-motion-reduced"]').click();

      await page.waitForFunction(
        () => {
          const scope = document.querySelector('[data-testid="wf-theme-scope"]');
          return (
            scope?.getAttribute("data-mode") === "dark" &&
            scope?.getAttribute("data-variant") === "atelier-custom-dark" &&
            scope?.getAttribute("data-density") === "compact" &&
            scope?.getAttribute("data-flow") === "off"
          );
        },
        undefined,
        { timeout: 5000 },
      );
      await chartFrame.waitForFunction(
        () => {
          const root = document.documentElement;
          return (
            root.getAttribute("data-mode") === "dark" &&
            root.getAttribute("data-variant") === "atelier-custom-dark" &&
            root.getAttribute("data-density") === "compact" &&
            root.getAttribute("data-flow") === "off"
          );
        },
        undefined,
        { timeout: 5000 },
      );

      const darkState = await page.evaluate(() => {
        const scope = document.querySelector('[data-testid="wf-theme-scope"]');
        const iframe = document.querySelector(".wf-scope-stage iframe.docs-embed-frame");
        const doc = iframe?.contentDocument ?? null;
        return {
          hostMode: document.documentElement.getAttribute("data-mode"),
          scopeCanvas: scope
            ? getComputedStyle(scope).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          embedCanvas: doc?.documentElement
            ? getComputedStyle(doc.documentElement).getPropertyValue("--v-canvas").trim().toLowerCase()
            : null,
          sameDocument: Boolean(window.__wfChartDoc && doc === window.__wfChartDoc),
        };
      });

      assert.equal(darkState.hostMode, "light", "Workflows ThemeScope must not mutate documentElement data-mode");
      assert.equal(darkState.scopeCanvas, "#191614", "Expected Atelier custom dark canvas on /workflows scope");
      assert.equal(darkState.embedCanvas, "#191614", "Expected Atelier custom dark canvas in dashboard chart embed");
      assert.equal(darkState.sameDocument, true, "Switching Atelier custom to dark must not remount chart iframe");
    } finally {
      await context.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
