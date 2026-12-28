import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, before, describe, test } from "node:test";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { analyzeIdleTrace, analyzeTraceWindow, parseTrace } from "../analyze.mjs";
import { installConditionRoute } from "../server.mjs";
import {
  captureIdleTrace,
  installPerfObservers,
  measureMenuInteraction,
  startCdpTrace,
  stopCdpTrace,
} from "../workloads/common.mjs";

const FIXTURES = {
  "missing-control.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Missing control</title></head>
<body>
  <main><h1>No trigger here</h1></main>
</body>
</html>`,

  "broken-open.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Broken open</title></head>
<body>
  <button id="broken-trigger" type="button" aria-expanded="false">Open menu</button>
  <div id="broken-menu" role="menu" data-state="closed" hidden>
    <div role="menuitem" tabindex="-1">Item A</div>
  </div>
</body>
</html>`,

  "broken-escape.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Broken escape</title></head>
<body>
  <button id="trigger" type="button" aria-expanded="false">Open menu</button>
  <div id="menu" role="menu" data-state="closed" hidden>
    <button role="menuitem" type="button">Item A</button>
  </div>
  <script>
    const trig = document.getElementById("trigger");
    const menu = document.getElementById("menu");
    const item = menu.querySelector("[role=menuitem]");
    trig.addEventListener("click", () => {
      menu.hidden = false;
      menu.setAttribute("data-state", "open");
      trig.setAttribute("aria-expanded", "true");
      item.focus();
    });
    // Intentionally ignore Escape so dismissal fails.
  </script>
</body>
</html>`,

  "broken-focus-return.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Broken focus return</title></head>
<body>
  <button id="trigger" type="button" aria-expanded="false">Open menu</button>
  <div id="menu" role="menu" data-state="closed" hidden>
    <button role="menuitem" type="button">Item A</button>
  </div>
  <script>
    const trig = document.getElementById("trigger");
    const menu = document.getElementById("menu");
    const item = menu.querySelector("[role=menuitem]");
    trig.addEventListener("click", () => {
      menu.hidden = false;
      menu.setAttribute("data-state", "open");
      trig.setAttribute("aria-expanded", "true");
      item.focus();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        menu.hidden = true;
        menu.setAttribute("data-state", "closed");
        trig.setAttribute("aria-expanded", "false");
        // Intentionally drop focus onto document.body instead of returning to trigger.
        if (document.activeElement && document.activeElement.blur) {
          document.activeElement.blur();
        }
        document.body.tabIndex = -1;
        document.body.focus();
      }
    });
  </script>
</body>
</html>`,

  "thrash.html": `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Style & layout thrash</title>
  <style>
    .box { width: 100px; height: 20px; padding: 2px; border: 1px solid #999; display: inline-block; }
    .alt { width: 140px; height: 28px; padding: 6px; border: 2px solid #333; color: red; }
  </style>
</head>
<body>
  <button id="thrash-trigger" type="button">Open with storm</button>
  <div id="thrash-menu" role="menu" data-state="closed" hidden>
    <button role="menuitem" type="button">Ready</button>
  </div>
  <div id="stage"></div>
  <script>
    const stage = document.getElementById("stage");
    const nodes = [];
    for (let i = 0; i < 120; i++) {
      const d = document.createElement("div");
      d.className = "box";
      d.textContent = String(i);
      stage.appendChild(d);
      nodes.push(d);
    }
    let sink = 0;
    function deliberateStyleStorm() {
      for (let round = 0; round < 40; round++) {
        for (let i = 0; i < nodes.length; i++) {
          const n = nodes[i];
          n.classList.toggle("alt");
          n.style.marginLeft = ((round + i) % 10) + "px";
        }
        sink += nodes[round % nodes.length].offsetHeight;
      }
      return sink;
    }
    const trig = document.getElementById("thrash-trigger");
    const menu = document.getElementById("thrash-menu");
    const item = menu.querySelector("[role=menuitem]");
    trig.addEventListener("click", () => {
      performance.mark("neg:thrash-open");
      deliberateStyleStorm();
      menu.hidden = false;
      menu.setAttribute("data-state", "open");
      item.focus();
    });
  </script>
</body>
</html>`,

  "idle-leaky.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Leaky idle rAF</title></head>
<body>
  <div id="dot">running</div>
  <script>
    let frame = 0;
    function tick() {
      frame++;
      document.getElementById("dot").style.transform = "translateX(" + (frame % 20) + "px)";
      requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  </script>
</body>
</html>`,

  "idle-clean.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Clean idle</title></head>
<body>
  <div id="static">still</div>
</body>
</html>`,

  "embed/index.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Embed fixture</title></head>
<body>
  <div id="embed-stage"><span class="loaded-marker">embed loaded</span></div>
</body>
</html>`,

  "ab-host.html": `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>A/B route interception</title></head>
<body>
  <iframe id="main-embed" src="/embed/?compact=false&id=main"></iframe>
  <iframe class="companion" src="/embed/?compact=true&id=c1"></iframe>
  <iframe class="companion" src="/embed/?compact=true&id=c2"></iframe>
  <iframe class="companion" src="/embed/?compact=true&id=c3"></iframe>
</body>
</html>`,
};

describe("Phase 9.1 live Chromium negative controls", () => {
  let tmpDir;
  let server;
  let browser;

  before(async () => {
    tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-perf-neg-"));
    for (const [rel, content] of Object.entries(FIXTURES)) {
      const full = path.join(tmpDir, rel);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, content, "utf8");
    }
    server = await serveDir(tmpDir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
    if (tmpDir) fs.rmSync(tmpDir, { recursive: true, force: true });
  });

  test("missing control fails with controlPresent === false", async () => {
    const context = await browser.newContext();
    try {
      await installPerfObservers(context);
      const page = await context.newPage();
      await page.goto(`${server.origin}/missing-control.html`, { waitUntil: "load" });
      const res = await measureMenuInteraction({
        page,
        triggerSelector: "#missing-trigger",
        contentSelector: "#menu",
        itemSelector: "[role=menuitem]",
        openTimeoutMs: 600,
        closeTimeoutMs: 400,
      });
      assert.equal(res.passed, false);
      assert.equal(res.assertions.controlPresent, false);
      assert.ok(typeof res.failureReason === "string" && res.failureReason.length > 0);
    } finally {
      await context.close();
    }
  });

  test("broken open fails with opened === false", async () => {
    const context = await browser.newContext();
    try {
      await installPerfObservers(context);
      const page = await context.newPage();
      await page.goto(`${server.origin}/broken-open.html`, { waitUntil: "load" });
      const res = await measureMenuInteraction({
        page,
        triggerSelector: "#broken-trigger",
        contentSelector: "#broken-menu",
        itemSelector: "[role=menuitem]",
        openTimeoutMs: 600,
        closeTimeoutMs: 400,
      });
      assert.equal(res.passed, false);
      assert.equal(res.assertions.controlPresent, true);
      assert.equal(res.assertions.opened, false);
    } finally {
      await context.close();
    }
  });

  test("broken Escape leaves menu open and fails dismissed === false", async () => {
    const context = await browser.newContext();
    try {
      await installPerfObservers(context);
      const page = await context.newPage();
      await page.goto(`${server.origin}/broken-escape.html`, { waitUntil: "load" });
      const res = await measureMenuInteraction({
        page,
        triggerSelector: "#trigger",
        contentSelector: "#menu",
        itemSelector: "[role=menuitem]",
        dismissMode: "escape",
        expectFocusReturn: true,
        openTimeoutMs: 1000,
        closeTimeoutMs: 600,
      });
      assert.equal(res.passed, false);
      assert.equal(res.assertions.opened, true);
      assert.equal(res.assertions.dismissed, false);
    } finally {
      await context.close();
    }
  });

  test("broken focus return closes menu but fails focusReturned === false", async () => {
    const context = await browser.newContext();
    try {
      await installPerfObservers(context);
      const page = await context.newPage();
      await page.goto(`${server.origin}/broken-focus-return.html`, { waitUntil: "load" });
      const res = await measureMenuInteraction({
        page,
        triggerSelector: "#trigger",
        contentSelector: "#menu",
        itemSelector: "[role=menuitem]",
        dismissMode: "escape",
        expectFocusReturn: true,
        openTimeoutMs: 1000,
        closeTimeoutMs: 600,
      });
      assert.equal(res.passed, false);
      assert.equal(res.assertions.opened, true);
      assert.equal(res.assertions.dismissed, true);
      assert.equal(res.assertions.focusReturned, false);
    } finally {
      await context.close();
    }
  });

  test("injected style-recalc and forced-layout storm is captured and attributed", async () => {
    const context = await browser.newContext();
    try {
      await installPerfObservers(context);
      const page = await context.newPage();
      const cdp = await context.newCDPSession(page);
      await page.goto(`${server.origin}/thrash.html`, { waitUntil: "load" });

      await startCdpTrace(cdp);
      await page.click("#thrash-trigger");
      await page.waitForSelector('#thrash-menu[data-state="open"]', { timeout: 2000 });
      await page.waitForTimeout(100);
      const rawTrace = await stopCdpTrace(cdp);

      const parsed = parseTrace(rawTrace);
      const win = analyzeTraceWindow(parsed, { markName: "neg:thrash-open", windowMs: 1000 });
      assert.equal(win.found, true);
      assert.ok(win.updateLayoutTree.count > 0, `expected UpdateLayoutTree > 0, got ${win.updateLayoutTree.count}`);
      assert.ok(win.layout.count > 0, `expected Layout > 0, got ${win.layout.count}`);
      assert.ok(
        win.initiators.some((init) => /deliberateStyleStorm/i.test(init.functionName)),
        `expected deliberateStyleStorm in initiators, got ${JSON.stringify(win.initiators.slice(0, 5))}`,
      );
    } finally {
      await context.close();
    }
  });

  test("idle trace detects recurring rAF loop vs clean static page", async () => {
    const leakyContext = await browser.newContext();
    try {
      const page = await leakyContext.newPage();
      const cdp = await leakyContext.newCDPSession(page);
      await page.goto(`${server.origin}/idle-leaky.html`, { waitUntil: "load" });
      await page.waitForTimeout(100);
      const rawLeaky = await captureIdleTrace(cdp, 600);
      const leaky = analyzeIdleTrace(parseTrace(rawLeaky));
      assert.equal(leaky.hasRecurringRaf, true);
      assert.ok(leaky.fireAnimationFrameCount > 0);
    } finally {
      await leakyContext.close();
    }

    const cleanContext = await browser.newContext();
    try {
      const page = await cleanContext.newPage();
      const cdp = await cleanContext.newCDPSession(page);
      await page.goto(`${server.origin}/idle-clean.html`, { waitUntil: "load" });
      await page.waitForTimeout(100);
      const rawClean = await captureIdleTrace(cdp, 600);
      const clean = analyzeIdleTrace(parseTrace(rawClean));
      assert.equal(clean.hasRecurringRaf, false);
      assert.equal(clean.fireAnimationFrameCount, 0);
    } finally {
      await cleanContext.close();
    }
  });

  test("symmetric A/B route interception isolates main-only vs full-gallery", async () => {
    const mainOnlyCtx = await browser.newContext();
    try {
      const routeState = await installConditionRoute(mainOnlyCtx, { condition: "main-only" });
      const page = await mainOnlyCtx.newPage();
      await page.goto(`${server.origin}/ab-host.html`, { waitUntil: "networkidle" });
      assert.equal(routeState.interceptedCount(), 3);

      const frameCounts = await page.evaluate(() => {
        const main = document.getElementById("main-embed");
        const companions = [...document.querySelectorAll("iframe.companion")];
        return {
          mainHasMarker: Boolean(main?.contentDocument?.querySelector(".loaded-marker")),
          companionMarkers: companions.map((f) => Boolean(f.contentDocument?.querySelector(".loaded-marker"))),
        };
      });
      assert.equal(frameCounts.mainHasMarker, true);
      assert.deepEqual(frameCounts.companionMarkers, [false, false, false]);
    } finally {
      await mainOnlyCtx.close();
    }

    const fullCtx = await browser.newContext();
    try {
      const routeState = await installConditionRoute(fullCtx, { condition: "full-gallery" });
      const page = await fullCtx.newPage();
      await page.goto(`${server.origin}/ab-host.html`, { waitUntil: "networkidle" });
      assert.equal(routeState.interceptedCount(), 0);

      const frameCounts = await page.evaluate(() => {
        const main = document.getElementById("main-embed");
        const companions = [...document.querySelectorAll("iframe.companion")];
        return {
          mainHasMarker: Boolean(main?.contentDocument?.querySelector(".loaded-marker")),
          companionMarkers: companions.map((f) => Boolean(f.contentDocument?.querySelector(".loaded-marker"))),
        };
      });
      assert.equal(frameCounts.mainHasMarker, true);
      assert.deepEqual(frameCounts.companionMarkers, [true, true, true]);
    } finally {
      await fullCtx.close();
    }
  });
});
