// Regression suite for Phase 9.2 docs-embed D14 static-head stylesheet startup fix.
// Verifies:
//   1. Built embed/index.html links exactly one ariadyne-*.css and one embed-*.css in order.
//   2. Live DOM has no duplicate full or embed CSS link and keeps ariadyne-*.css before embed-*.css.
//   3. /docs/organism-composition (desktop 1280x900 & mobile 390x844 touch) does not shrink
//      width or re-disable the Chat input or Profile Follow button after first render.
//   4. Fonts (DM Sans, Bricolage Grotesque), dynamic variants, keyboard focus, and
//      prefers-reduced-motion all remain healthy with zero page errors.
//
// Set DOCS_PUBLIC_DIR to point at a built docs public bundle (containing index.html
// and embed/index.html). When unset and DOCS_REQUIRED is not set, probes ONLY this
// checkout's mirror via tools/mirror.sh --path (no cross-checkout cache scan) and
// skips cleanly for unit-only runs.
// Set DOCS_REQUIRED=1 for explicit release validation (requires DOCS_PUBLIC_DIR,
// rejects skips and missing/wrong bundles, and enforces optional
// DOCS_EXPECTED_HOST_SHA256 / DOCS_EXPECTED_EMBED_SHA256).

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { getMainEmbedFrame, waitForDocsReady } from "../workloads/common.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const MIRROR_SCRIPT = path.join(REPO_ROOT, "tools", "mirror.sh");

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

async function chooseVariant(page, label) {
  await page.locator("#studio-variant").first().click();
  const menu = page.locator('[data-slot="select-content"][data-state="open"]').first();
  await menu.waitFor({ state: "visible", timeout: 4000 });
  await menu.locator('[data-slot="select-item"]').filter({ hasText: label }).first().click();
}

function installEmbedStartupProbe(selector) {
  if (window.top === window) return;
  const state = {
    startedAt: null,
    samples: [],
    reDisableEvents: [],
    maxStageShrinkPx: 0,
    maxCompShrinkPx: 0,
    initialStageWidth: null,
    initialCompWidth: null,
    enabledAt: null,
    prevEnabled: null,
    done: false,
  };
  window.__embedStartupProbe = state;

  function isActionable(control) {
    if (!control) return false;
    if (control.disabled || control.getAttribute("aria-disabled") === "true") return false;
    if (control.closest("[inert],[hidden]")) return false;
    const style = getComputedStyle(control);
    if (style.display === "none" || style.visibility === "hidden" || style.pointerEvents === "none") {
      return false;
    }
    const r = control.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return false;
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    if (cx < 0 || cy < 0 || cx > window.innerWidth || cy > window.innerHeight) {
      return true;
    }
    const hit = document.elementFromPoint(cx, cy);
    return Boolean(hit && (hit === control || control.contains(hit)));
  }

  let observedDoc = null;
  let observedStage = null;
  let observedComp = null;

  function record(now) {
    const stage = document.getElementById("embed-stage");
    const comp = document.querySelector('[data-slot="organism-composition"]');
    const control = document.querySelector(selector);
    if (!comp || !control) return;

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
    const actionable = isActionable(control);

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
        disabled: Boolean(control.disabled),
        ariaDisabled: control.getAttribute("aria-disabled"),
        inert: Boolean(control.closest("[inert]")),
        pointerEvents: getComputedStyle(control).pointerEvents,
      });
    }
    if (actionable) state.enabledAt ??= now;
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
    // Profile is inert during its entrance. Keep observing for 1.8 s after the first hit.
    if (state.enabledAt !== null && now - state.enabledAt >= 1800) {
      state.done = true;
      clearInterval(intervalId);
      mo.disconnect();
      ro.disconnect();
    }
  }, 4);
}

test("shared font packaging preserves a nested prefix and rejects mismatches", (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-fonts-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const host = path.join(dir, "assets");
  const child = path.join(dir, "embed", "assets");
  const html = path.join(dir, "embed", "index.html");
  const fonts = ["dm-sans-variable.woff2", "bricolage-grotesque-variable.woff2"];
  for (const dest of [host, child]) {
    fs.mkdirSync(dest, { recursive: true });
    for (const font of fonts) fs.writeFileSync(path.join(dest, font), font);
  }
  const css = fonts.map((font) => `url("${font}")`).join(" ");
  fs.writeFileSync(path.join(child, "ariadyne-test.css"), css);
  fs.writeFileSync(html, '<head><link rel="stylesheet" href="/site/embed/embed/assets/embed-test.css">' +
    '<link rel="stylesheet" href="/site/embed/embed/assets/ariadyne-test.css"></head>');
  const pack = () => spawnSync("python3", [path.join(REPO_ROOT, "tools/order_embed_css.py"),
    "--share-fonts", html], { encoding: "utf8" });
  for (let pass = 0; pass < 2; pass++) {
    const result = pack();
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(extractHeadStylesheets(fs.readFileSync(html, "utf8")), [
      "/site/embed/assets/ariadyne-test.css", "/site/embed/embed/assets/embed-test.css",
    ]);
    assert.equal(fs.readFileSync(path.join(host, "ariadyne-test.css"), "utf8"), css);
  }
  fs.writeFileSync(path.join(host, fonts[0]), "different font");
  assert.match(pack().stderr, /font differ/);
});

describe("Phase 9.2 docs-embed D14 static stylesheet startup", () => {
  let docsBundle = null;
  let docsPublicDir = null;
  let server = null;
  let browser = null;

  before(async () => {
    docsBundle = resolveDocsBundle({ mirrorScript: MIRROR_SCRIPT });
    if (!docsBundle) return;
    docsPublicDir = docsBundle.dir;
    console.log(
      `[embed_startup] bundle=${docsBundle.dir} source=${docsBundle.source} host=${docsBundle.hostWasmSha256} embed=${docsBundle.embedWasmSha256}`,
    );
    server = await serveDir(docsPublicDir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  test("generated embed/index.html links one ariadyne CSS before one embed CSS in <head>", (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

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
    assert.equal(
      ariadyneMatches[0].split("/assets/")[0],
      embedMatches[0].split("/assets/")[0].replace(/\/embed$/, ""),
      "The full stylesheet should resolve fonts under the docs asset directory",
    );
    const embedIdx = hrefs.indexOf(embedMatches[0]);
    assert.ok(
      ariadyneIdx < embedIdx,
      `Expected ariadyne-*.css (index ${ariadyneIdx}) strictly before embed-*.css (index ${embedIdx}) in ${JSON.stringify(hrefs)}`,
    );
  });

  test("live DOM keeps single embed CSS after ariadyne CSS with no duplicate runtime link", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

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

      for (const list of [cssInfo.links, cssInfo.sheets]) {
        const full = list.filter((href) => /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(href));
        assert.equal(full.length, 1, `Duplicate or missing full stylesheet: ${JSON.stringify(list)}`);
      }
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

  async function checkStartup(t, variant, selector) {
    if (requireOrSkipBundle(t, docsBundle)) return;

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
        await context.addInitScript(installEmbedStartupProbe, selector);
        const page = await context.newPage();
        await page.goto(`${server.origin}/docs/organism-composition`, {
          waitUntil: "domcontentloaded",
        });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        const scope = await getMainEmbedFrame(page);
        assert.ok(scope, `${vp.name}: expected main embed frame`);

        if (variant === "Profile") await chooseVariant(page, variant);
        await scope.waitForFunction(
          () => Boolean(window.__embedStartupProbe && window.__embedStartupProbe.done),
          undefined,
          { timeout: 10000 },
        );

        const probe = await scope.evaluate(() => ({
          readyMs: window.__embedStartupProbe.enabledAt - window.__embedStartupProbe.startedAt,
          reDisableEvents: window.__embedStartupProbe.reDisableEvents,
          initialStageWidth: window.__embedStartupProbe.initialStageWidth,
          initialCompWidth: window.__embedStartupProbe.initialCompWidth,
          maxStageShrinkPx: window.__embedStartupProbe.maxStageShrinkPx,
          maxCompShrinkPx: window.__embedStartupProbe.maxCompShrinkPx,
          sampleCount: window.__embedStartupProbe.samples.length,
        }));

        assert.ok(
          probe.readyMs <= (variant === "Chat" ? 1800 : 5000),
          `${vp.name}: ${variant} became actionable too late (${JSON.stringify(probe)})`,
        );
        assert.equal(
          probe.reDisableEvents.length,
          0,
          `${vp.name}: ${variant} became disabled/inert after being actionable: ${JSON.stringify(probe.reDisableEvents)}`,
        );
        assert.ok(
          probe.maxStageShrinkPx <= 2,
          `${vp.name}: #embed-stage shrank by ${probe.maxStageShrinkPx}px after first render (initial ${probe.initialStageWidth}px)`,
        );
        assert.ok(
          probe.maxCompShrinkPx <= 2,
          `${vp.name}: organism-composition shrank by ${probe.maxCompShrinkPx}px after first render (initial ${probe.initialCompWidth}px)`,
        );

        if (variant === "Profile") {
          const follow = scope.getByRole("button", { name: "Follow", exact: true });
          if (vp.options.hasTouch) await follow.tap();
          else await follow.click();
          await scope.getByRole("button", { name: "Following", pressed: true }).waitFor({ timeout: 5000 });
          continue;
        }
        const input = scope.locator(selector);
        if (vp.options.hasTouch) {
          await input.tap();
        } else {
          await input.click();
        }
        await page.keyboard.type(`Startup ${vp.name}`);
        const send = scope.getByRole("button", { name: "Send message" });
        if (vp.options.hasTouch) await send.tap();
        else await send.click();
        await scope.getByRole("log").getByText(`Startup ${vp.name}`).waitFor({ timeout: 5000 });
        assert.equal(await input.inputValue(), "", `${vp.name}: chat input did not clear after sending`);
      } finally {
        await context.close();
      }
    }
  }

  for (const [variant, selector] of [
    ["Chat", '[data-slot="organism-composition"] input[aria-label="Your message"]'],
    ["Profile", '[data-slot="organism-composition"][data-kind="profile"] button[data-slot="button"][aria-pressed]'],
  ]) {
    test(`${variant} stays actionable without late CSS width collapse on desktop and mobile`,
      (t) => checkStartup(t, variant, selector));
  }

  test("fonts, dynamic variants, keyboard focus, and reduced motion remain healthy", async (t) => {
    if (requireOrSkipBundle(t, docsBundle)) return;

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

      // Verify the chat input accepts focus and sends with Enter.
      const input = scope.locator('[data-slot="organism-composition"] input[aria-label="Your message"]');
      await input.focus();
      assert.equal(await input.evaluate((el) => document.activeElement === el), true,
        "Expected chat input to accept keyboard focus");
      await page.keyboard.type("Keyboard startup check");
      await page.keyboard.press("Enter");
      await scope.getByRole("log").getByText("Keyboard startup check").waitFor({ timeout: 5000 });
      assert.equal(await input.inputValue(), "", "Expected chat input to clear after Enter");

      // Switch host #studio-variant dynamically across chat -> profile -> focus.
      for (const [label, expectedSelector] of [
        ["Profile", '[data-slot="organism-composition"] button[aria-pressed]'],
        ["Focus", 'button[aria-label="Reset focus session"]'],
      ]) {
        await chooseVariant(page, label);
        await scope.locator(expectedSelector).first().waitFor({ state: "visible", timeout: 5000 });
        if (label === "Profile") {
          await scope.getByRole("button", { name: "Follow", exact: true }).press("Enter", { timeout: 5000 });
          await scope.getByRole("button", { name: "Following", pressed: true }).waitFor({ timeout: 5000 });
        }
      }
    } finally {
      await context.close();
    }

    // Verify reduced motion loads cleanly with the chat input actionable.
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
      const input = scope
        .locator('[data-slot="organism-composition"] input[aria-label="Your message"]')
        .first();
      await input.waitFor({ state: "visible", timeout: 5000 });
      assert.equal(await input.isEnabled(), true, "Expected chat input enabled under reducedMotion");
      await chooseVariant(page, "Profile");
      await scope.getByRole("button", { name: "Follow", exact: true }).click();
      await scope.getByRole("button", { name: "Following", pressed: true }).waitFor({ timeout: 5000 });
    } finally {
      await reducedCtx.close();
    }

    assert.equal(errors.length, 0, `Unexpected runtime errors: ${errors.join(" | ")}`);
  });
});
