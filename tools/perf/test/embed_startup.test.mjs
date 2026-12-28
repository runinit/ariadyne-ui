// Regression suite for Phase 9.2 docs-embed D14 static-head stylesheet startup fix.
// Verifies:
//   1. Built embed/index.html links exactly one ariadyne-*.css and one embed-*.css in order.
//   2. Live DOM has no duplicate embed.css link and keeps ariadyne-*.css before embed-*.css.
//   3. /docs/organism-composition (desktop 1280x900 & mobile 390x844 touch) does not shrink
//      width or re-disable Follow after first render due to late-loading embed.css.
//   4. Fonts (DM Sans, Bricolage Grotesque), dynamic variants, keyboard focus, and
//      prefers-reduced-motion all remain healthy with zero page errors.
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html).
// When unset, probes tools/mirror.sh --path and ~/.cache/cojeev/*/target/dx/docs/release/web/public;
// skips cleanly if no bundle is present.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");
const DOCS_PUBLIC_REL = path.join("target", "dx", "docs", "release", "web", "public");

function hasDocsIndex(dir) {
  if (!dir) return false;
  return fs.statSync(path.join(dir, "index.html"), { throwIfNoEntry: false })?.isFile() ?? false;
}

function resolveDocsPublicDir() {
  const envDir = process.env.DOCS_PUBLIC_DIR;
  if (envDir !== undefined && envDir.trim() !== "") {
    const resolved = path.resolve(envDir);
    if (!fs.statSync(resolved, { throwIfNoEntry: false })?.isDirectory()) {
      throw new Error(`DOCS_PUBLIC_DIR does not exist or is not a directory: ${resolved}`);
    }
    if (!hasDocsIndex(resolved)) {
      throw new Error(`DOCS_PUBLIC_DIR is missing index.html: ${path.join(resolved, "index.html")}`);
    }
    return resolved;
  }

  try {
    const mirrorRoot = execFileSync("bash", [MIRROR_SCRIPT, "--path"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    const candidate = path.join(mirrorRoot, DOCS_PUBLIC_REL);
    if (hasDocsIndex(candidate)) return candidate;
  } catch {
    // Fall through to scanning cache root.
  }

  const cacheRoot = process.env.ARIADYNE_MIRROR_ROOT || path.join(os.homedir(), ".cache", "cojeev");
  try {
    const entries = fs.readdirSync(cacheRoot, { withFileTypes: true });
    let bestDir = null;
    let bestMtimeMs = -Infinity;
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      const candidate = path.join(cacheRoot, entry.name, DOCS_PUBLIC_REL);
      const stat = fs.statSync(path.join(candidate, "index.html"), { throwIfNoEntry: false });
      if (stat?.isFile() && stat.mtimeMs > bestMtimeMs) {
        bestMtimeMs = stat.mtimeMs;
        bestDir = candidate;
      }
    }
    if (bestDir) return bestDir;
  } catch {
    // No readable cache root.
  }

  return null;
}

function extractHeadStylesheets(html) {
  const headMatch = /<head\b[^>]*>([\s\S]*?)<\/head>/i.exec(html);
  assert.ok(headMatch, "Expected <head> element in embed/index.html");
  const headHtml = headMatch[1];
  const hrefs = [];
  const linkRe = /<link\b[^>]*>/gi;
  let match;
  while ((match = linkRe.exec(headHtml)) !== null) {
    const tag = match[0];
    if (!/\brel\s*=\s*["']stylesheet["']/i.test(tag)) continue;
    const hrefMatch = /\bhref\s*=\s*["']([^"']+)["']/i.exec(tag);
    if (hrefMatch) hrefs.push(hrefMatch[1]);
  }
  return hrefs;
}

function installEmbedStartupProbe() {
  if (window.top === window) return;
  const state = {
    startedAt: null,
    samples: [],
    reDisableEvents: [],
    maxStageShrinkPx: 0,
    maxCompShrinkPx: 0,
    initialStageWidth: null,
    initialCompWidth: null,
    sawEnabled: false,
    prevEnabled: null,
    done: false,
  };
  window.__embedStartupProbe = state;

  function isActionable(btn) {
    if (!btn) return false;
    if (btn.disabled || btn.getAttribute("aria-disabled") === "true") return false;
    if (btn.closest("[inert],[hidden]")) return false;
    const style = getComputedStyle(btn);
    if (style.display === "none" || style.visibility === "hidden" || style.pointerEvents === "none") {
      return false;
    }
    const r = btn.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return false;
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    if (cx < 0 || cy < 0 || cx > window.innerWidth || cy > window.innerHeight) {
      return true;
    }
    const hit = document.elementFromPoint(cx, cy);
    return Boolean(hit && (hit === btn || btn.contains(hit)));
  }

  let observedDoc = null;
  let observedStage = null;
  let observedComp = null;

  function record(now) {
    const stage = document.getElementById("embed-stage");
    const comp = document.querySelector('[data-slot="organism-composition"]');
    const btn = document.querySelector('[data-slot="organism-composition"] button[aria-pressed]');
    if (!comp || !btn) return;

    if (observedStage !== stage && stage) {
      observedStage = stage;
      ro.observe(stage);
    }
    if (observedComp !== comp) {
      observedComp = comp;
      ro.observe(comp);
    }

    if (state.startedAt === null) {
      state.startedAt = now;
    }
    const stageW = stage ? Math.round(stage.getBoundingClientRect().width * 10) / 10 : 0;
    const compW = Math.round(comp.getBoundingClientRect().width * 10) / 10;
    const actionable = isActionable(btn);

    if (stageW > 0) {
      if (state.initialStageWidth === null) state.initialStageWidth = stageW;
      const shrink = state.initialStageWidth - stageW;
      if (shrink > state.maxStageShrinkPx) state.maxStageShrinkPx = shrink;
    }
    if (compW > 0) {
      if (state.initialCompWidth === null) state.initialCompWidth = compW;
      const shrink = state.initialCompWidth - compW;
      if (shrink > state.maxCompShrinkPx) state.maxCompShrinkPx = shrink;
    }
    if (state.prevEnabled === true && !actionable) {
      state.reDisableEvents.push({
        tMs: Math.round((now - state.startedAt) * 10) / 10,
        stageW,
        compW,
        disabled: Boolean(btn.disabled),
        ariaDisabled: btn.getAttribute("aria-disabled"),
        inert: Boolean(btn.closest("[inert]")),
        pointerEvents: getComputedStyle(btn).pointerEvents,
      });
    }
    if (actionable) state.sawEnabled = true;
    state.prevEnabled = actionable;

    const last = state.samples[state.samples.length - 1];
    if (
      state.samples.length < 240 &&
      (!last || last.stageW !== stageW || last.compW !== compW || last.actionable !== actionable)
    ) {
      state.samples.push({
        tMs: Math.round((now - state.startedAt) * 10) / 10,
        stageW,
        compW,
        actionable,
      });
    }
  }

  const ro = new ResizeObserver(() => record(performance.now()));
  const mo = new MutationObserver(() => record(performance.now()));

  const intervalId = setInterval(() => {
    const now = performance.now();
    if (document && document !== observedDoc && document.documentElement) {
      observedDoc = document;
      mo.disconnect();
      mo.observe(document.documentElement, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: ["disabled", "aria-disabled", "inert", "style", "class"],
      });
    }
    record(now);
    if (state.startedAt !== null && now - state.startedAt >= 1800) {
      state.done = true;
      clearInterval(intervalId);
      mo.disconnect();
      ro.disconnect();
    }
  }, 4);
}

describe("Phase 9.2 docs-embed D14 static stylesheet startup", () => {
  let docsPublicDir = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsPublicDir = resolveDocsPublicDir();
    if (!docsPublicDir) return;
    server = await serveDir(docsPublicDir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("generated embed/index.html links one ariadyne CSS before one embed CSS in <head>", (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

    const embedHtmlPath = path.join(docsPublicDir, "embed", "index.html");
    const html = fs.readFileSync(embedHtmlPath, "utf8");
    const hrefs = extractHeadStylesheets(html);
    const ariadyneIdx = hrefs.findIndex((h) => /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(h));
    const embedMatches = hrefs.filter((h) => /\/assets\/embed-[^/]+\.css(?:\?|$)/.test(h));
    const ariadyneMatches = hrefs.filter((h) => /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(h));

    assert.equal(
      ariadyneMatches.length,
      1,
      `Expected exactly 1 ariadyne-*.css link in embed/index.html <head>, got ${JSON.stringify(hrefs)}`,
    );
    assert.equal(
      embedMatches.length,
      1,
      `Expected exactly 1 embed-*.css link in embed/index.html <head>, got ${JSON.stringify(hrefs)}`,
    );
    const embedIdx = hrefs.indexOf(embedMatches[0]);
    assert.ok(
      ariadyneIdx < embedIdx,
      `Expected ariadyne-*.css (index ${ariadyneIdx}) strictly before embed-*.css (index ${embedIdx}) in ${JSON.stringify(hrefs)}`,
    );
  });

  test("live DOM keeps single embed CSS after ariadyne CSS with no duplicate runtime link", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await context.newPage();
      await page.goto(`${server.origin}/embed/?name=organism-composition`, {
        waitUntil: "networkidle",
      });
      await page.waitForFunction(
        () => Boolean(document.querySelector('[data-slot="organism-composition"]')),
        undefined,
        { timeout: 10000 },
      );
      await page.waitForTimeout(300);

      const cssInfo = await page.evaluate(() => ({
        links: [...document.querySelectorAll('link[rel="stylesheet"]')].map((l) =>
          l.getAttribute("href") || "",
        ),
        sheets: [...document.styleSheets].map((s) => s.href || ""),
      }));

      const embedLinks = cssInfo.links.filter((h) => /\/assets\/embed-[^/]+\.css(?:\?|$)/.test(h));
      const firstAriadyneIdx = cssInfo.links.findIndex((h) =>
        /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(h),
      );
      const embedIdx = cssInfo.links.findIndex((h) => /\/assets\/embed-[^/]+\.css(?:\?|$)/.test(h));

      assert.equal(
        embedLinks.length,
        1,
        `Expected exactly 1 live embed-*.css <link>, got ${JSON.stringify(cssInfo.links)}`,
      );
      assert.ok(
        firstAriadyneIdx >= 0 && firstAriadyneIdx < embedIdx,
        `Expected ariadyne-*.css before embed-*.css in live DOM, got ${JSON.stringify(cssInfo.links)}`,
      );

      const embedSheets = cssInfo.sheets.filter((h) => /\/assets\/embed-[^/]+\.css(?:\?|$)/.test(h));
      assert.equal(
        embedSheets.length,
        1,
        `Expected exactly 1 embed-*.css in document.styleSheets, got ${JSON.stringify(cssInfo.sheets)}`,
      );
    } finally {
      await context.close();
    }
  });

  test("no late-CSS width collapse or Follow re-disable on desktop and mobile", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

    const viewports = [
      {
        name: "desktop-1280",
        options: { viewport: { width: 1280, height: 900 }, hasTouch: false, isMobile: false },
      },
      {
        name: "mobile-390-touch",
        options: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
      },
    ];

    for (const vp of viewports) {
      const context = await browser.newContext(vp.options);
      try {
        await context.addInitScript(installEmbedStartupProbe);
        const page = await context.newPage();
        await page.goto(`${server.origin}/docs/organism-composition`, {
          waitUntil: "domcontentloaded",
        });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const scope = await getMainEmbedFrame(page);
        assert.ok(scope, `${vp.name}: expected main embed frame`);

        await scope.waitForFunction(
          () => Boolean(window.__embedStartupProbe && window.__embedStartupProbe.done),
          undefined,
          { timeout: 10000 },
        );

        const probe = await scope.evaluate(() => ({
          sawEnabled: window.__embedStartupProbe.sawEnabled,
          reDisableEvents: window.__embedStartupProbe.reDisableEvents,
          initialStageWidth: window.__embedStartupProbe.initialStageWidth,
          initialCompWidth: window.__embedStartupProbe.initialCompWidth,
          maxStageShrinkPx: window.__embedStartupProbe.maxStageShrinkPx,
          maxCompShrinkPx: window.__embedStartupProbe.maxCompShrinkPx,
          sampleCount: window.__embedStartupProbe.samples.length,
        }));

        assert.equal(
          probe.sawEnabled,
          true,
          `${vp.name}: Follow button never became actionable (${JSON.stringify(probe)})`,
        );
        assert.equal(
          probe.reDisableEvents.length,
          0,
          `${vp.name}: Follow became disabled/inert after being actionable: ${JSON.stringify(probe.reDisableEvents)}`,
        );
        assert.ok(
          probe.maxStageShrinkPx <= 2,
          `${vp.name}: #embed-stage shrank by ${probe.maxStageShrinkPx}px after first render (initial ${probe.initialStageWidth}px)`,
        );
        assert.ok(
          probe.maxCompShrinkPx <= 2,
          `${vp.name}: organism-composition shrank by ${probe.maxCompShrinkPx}px after first render (initial ${probe.initialCompWidth}px)`,
        );

        const follow = scope
          .locator('[data-slot="organism-composition"] button[aria-pressed]')
          .first();
        const before = await follow.getAttribute("aria-pressed");
        if (vp.options.hasTouch) {
          await follow.tap();
        } else {
          await follow.click();
        }
        await scope.waitForFunction(
          (prev) => {
            const el = document.querySelector('[data-slot="organism-composition"] button[aria-pressed]');
            return Boolean(el && el.getAttribute("aria-pressed") !== prev);
          },
          before,
          { timeout: 3000 },
        );
        const after = await follow.getAttribute("aria-pressed");
        assert.notEqual(after, before, `${vp.name}: Follow aria-pressed did not toggle`);
      } finally {
        await context.close();
      }
    }
  });

  test("fonts, dynamic variants, keyboard focus, and reduced motion remain healthy", async (t) => {
    if (!docsPublicDir) {
      return t.skip("No built docs public bundle found; set DOCS_PUBLIC_DIR");
    }

    const errors = [];
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    try {
      const page = await context.newPage();
      page.on("pageerror", (err) => errors.push(`pageerror: ${err.message}`));
      page.on("console", (msg) => {
        if (msg.type() === "error" && !msg.text().includes("/_dioxus")) {
          errors.push(`console.error: ${msg.text()}`);
        }
      });

      await page.goto(`${server.origin}/docs/organism-composition`, {
        waitUntil: "domcontentloaded",
      });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame");

      const loadedFonts = await scope.evaluate(async () => {
        await document.fonts.ready;
        return [...document.fonts]
          .filter((f) => f.status === "loaded")
          .map((f) => f.family.replace(/["']/g, ""));
      });
      assert.ok(
        loadedFonts.some((f) => f.includes("DM Sans")),
        `Expected DM Sans loaded in embed, got ${JSON.stringify(loadedFonts)}`,
      );
      assert.ok(
        loadedFonts.some((f) => f.includes("Bricolage Grotesque")),
        `Expected Bricolage Grotesque loaded in embed, got ${JSON.stringify(loadedFonts)}`,
      );

      // Verify keyboard Tab/Enter focusability on Follow button.
      const follow = scope
        .locator('[data-slot="organism-composition"] button[aria-pressed]')
        .first();
      const beforeEnter = await follow.getAttribute("aria-pressed");
      await follow.focus();
      const focused = await scope.evaluate(
        () => document.activeElement?.getAttribute("aria-pressed") !== null,
      );
      assert.equal(focused, true, "Expected Follow button to accept keyboard focus");
      await page.keyboard.press("Enter");
      await scope.waitForFunction(
        (prev) => {
          const el = document.querySelector('[data-slot="organism-composition"] button[aria-pressed]');
          return Boolean(el && el.getAttribute("aria-pressed") !== prev);
        },
        beforeEnter,
        { timeout: 3000 },
      );

      // Switch host #studio-variant dynamically across profile -> chat -> focus.
      for (const [label, expectedSelector] of [
        ["Chat", 'input[aria-label="Your message"]'],
        ["Focus", 'button[aria-label="Reset focus session"]'],
      ]) {
        await page.locator("#studio-variant").first().click();
        const menu = page.locator('[data-slot="select-content"][data-state="open"]').first();
        await menu.waitFor({ state: "visible", timeout: 4000 });
        await menu.locator('[data-slot="select-item"]').filter({ hasText: label }).first().click();
        await scope.locator(expectedSelector).first().waitFor({ state: "visible", timeout: 5000 });
      }
    } finally {
      await context.close();
    }

    // Verify reduced motion loads cleanly with Follow actionable.
    const reducedCtx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      reducedMotion: "reduce",
    });
    try {
      const page = await reducedCtx.newPage();
      page.on("pageerror", (err) => errors.push(`reduced pageerror: ${err.message}`));
      await page.goto(`${server.origin}/docs/organism-composition`, {
        waitUntil: "domcontentloaded",
      });
      await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });
      const scope = await getMainEmbedFrame(page);
      assert.ok(scope, "Expected main embed frame under reducedMotion");
      const follow = scope
        .locator('[data-slot="organism-composition"] button[aria-pressed]')
        .first();
      await follow.waitFor({ state: "visible", timeout: 5000 });
      assert.equal(await follow.isEnabled(), true, "Expected Follow enabled under reducedMotion");
    } finally {
      await reducedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
