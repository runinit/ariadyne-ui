#!/usr/bin/env node
// Desktop (1280x900), touch mobile (390x844), narrow mobile (320x844), and reduced-motion
// Chromium smoke verifier for the built docs site.
// Checks console/page errors, horizontal overflow, live ShapeStudio morphing, mobile Dock touch
// alignment + selection, ButtonGroup .v-seg surface, dark square TextareaComposer single-corner
// rendering, Breadcrumb Pocket separator/dropdown, NavigationMenu & HoverCard iframe click safety,
// Tabs glide animation (start/intermediate/end + reduced motion), inline scroll-linked demos,
// sculpture studio controls/file-import guard, mobile DatePicker hit targets & 6-row layout,
// BentoGrid Interlock & coarse-pointer swap/undo/redo, narrow 320px Tabs Rail / InputOTP / Shape
// containment, and preview toolbar a11y/obstruction.
//
// Usage: node tools/docs-smoke.mjs [--dir=target/dx/docs/release/web/public] [--base-path=]
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "./browser.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => {
  const prefix = `--${name}=`;
  for (let i = 0; i < args.length; i++) {
    const a = args[i];
    if (a.startsWith(prefix)) return a.slice(prefix.length);
    if (a === `--${name}`) {
      const next = args[i + 1];
      return next !== undefined && !next.startsWith("--") ? next : fallback;
    }
  }
  return fallback;
};

const dir = path.resolve(flag("dir", "target/dx/docs/release/web/public"));
const rawBase = flag("base-path", "").replace(/\/+$/, "");
const basePath = rawBase && !rawBase.startsWith("/") ? `/${rawBase}` : rawBase;

if (!fs.existsSync(path.join(dir, "index.html"))) {
  console.error(`docs bundle not found at ${dir}; run \`just docs-build\` first.`);
  process.exit(1);
}

const server = await serveDir(dir, { basePath });
const base = `${server.origin}${basePath}`;
const browser = await launchBrowser();
const failures = [];
const errors = [];

const check = (name, ok, detail = "") => {
  const status = ok ? "PASS" : "FAIL";
  console.log(`[${status}] ${name}${detail ? ` — ${detail}` : ""}`);
  if (!ok) failures.push(`${name}: ${detail}`);
};

const attachErrors = (page, label) => {
  page.on("pageerror", (e) => errors.push(`${label} pageerror: ${e.message}`));
  page.on("console", (m) => {
    if (m.type() === "error" && !m.text().includes("_dioxus")) {
      errors.push(`${label} console.error: ${m.text()}`);
    }
  });
};

async function waitEmbeds(page, { onlyInView = false } = {}) {
  await page.waitForFunction(
    (inView) => {
      const frames = [...document.querySelectorAll("iframe.docs-embed-frame")];
      return frames.every((f) => {
        const rect = f.getBoundingClientRect();
        const style = getComputedStyle(f);
        if (
          style.display === "none" ||
          style.visibility === "hidden" ||
          rect.width === 0 ||
          rect.height === 0
        ) {
          return true;
        }
        if (inView && (rect.bottom < -120 || rect.top > window.innerHeight + 120)) {
          return true;
        }
        const doc = f.contentDocument;
        if (!doc || doc.readyState !== "complete") return false;
        const stage = doc.getElementById("embed-stage");
        return Boolean(stage && stage.childElementCount > 0);
      });
    },
    onlyInView,
    { timeout: 15000 },
  );
}

async function untilReady(page, url) {
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(
    () =>
      Boolean(
        document.querySelector(".docs-preview-stage .docs-specimen, .launch-shape-studio-wrap, main"),
      ),
    undefined,
    { timeout: 15000 },
  );
  await page.evaluate(() => document.fonts.ready);
  const targetPath = new URL(url).pathname.replace(/\/+$/, "");
  const isHome = targetPath === basePath;
  await waitEmbeds(page, { onlyInView: isHome });
  await page.waitForTimeout(250);
}

async function primaryScope(page) {
  const embedded = (await page.locator(".docs-preview-stage iframe.docs-embed-frame").count()) > 0;
  return {
    embedded,
    scope: embedded
      ? page.frameLocator(".docs-preview-stage iframe.docs-embed-frame").first()
      : page.locator(".docs-preview-stage").first(),
  };
}

const MONTHS = [
  "january",
  "february",
  "march",
  "april",
  "may",
  "june",
  "july",
  "august",
  "september",
  "october",
  "november",
  "december",
];

function parseMonthYear(text) {
  const match = text.match(
    /\b(january|february|march|april|may|june|july|august|september|october|november|december)\s+(\d{4})\b/i,
  );
  if (!match) return null;
  const month = MONTHS.indexOf(match[1].toLowerCase()) + 1;
  const year = Number(match[2]);
  return year * 12 + (month - 1);
}

async function navigateCalendarTo(root, targetYear, targetMonth) {
  const target = targetYear * 12 + (targetMonth - 1);
  for (let i = 0; i < 36; i++) {
    const captionText = (await root.locator('[data-slot="calendar-caption"]').first().innerText()).trim();
    const current = parseMonthYear(captionText);
    if (current === target) return captionText;
    if (current === null) throw new Error(`unparseable calendar caption: "${captionText}"`);
    const navSel = current < target ? '[data-slot="calendar-next"]' : '[data-slot="calendar-previous"]';
    await root.locator(navSel).first().click();
    await root.locator('[data-slot="calendar-caption"]').first().waitFor({ state: "visible" });
    await new Promise((r) => setTimeout(r, 80));
  }
  throw new Error(`could not navigate calendar to ${targetYear}-${String(targetMonth).padStart(2, "0")}`);
}

async function checkNonOverlappingWeekDays(root) {
  return root.locator('[data-slot="calendar-grid"] tbody tr').evaluateAll((rows) => {
    const overlaps = [];
    rows.forEach((row, rowIndex) => {
      const rects = [...row.querySelectorAll('[data-slot="calendar-day"]')]
        .filter((el) => el.getBoundingClientRect().width > 0)
        .map((el) => {
          const r = el.getBoundingClientRect();
          return { text: el.textContent?.trim() || "", left: r.left, right: r.right };
        });
      for (let i = 0; i + 1 < rects.length; i++) {
        if (rects[i].right > rects[i + 1].left + 0.5) {
          overlaps.push({ rowIndex, a: rects[i], b: rects[i + 1] });
        }
      }
    });
    return { rowCount: rows.length, overlaps };
  });
}

async function recordGlideTrace(tabList, clickFn, durationMs = 700) {
  await tabList.evaluate((el, dur) => {
    const samples = [];
    const read = () =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x");
    window.__glideSamples = samples;
    const start = performance.now();
    const tick = () => {
      samples.push({ t: Math.round(performance.now() - start), raw: read() });
      if (performance.now() - start < dur) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }, durationMs);
  await clickFn();
  await new Promise((r) => setTimeout(r, durationMs + 120));
  return tabList.evaluate((el) => ({
    samples: window.__glideSamples || [],
    finalRaw: (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue(
      "--glide-x",
    ),
  }));
}

async function ensureDatePickerOpen(page) {
  const popup = page.locator('[data-slot="date-picker-content"]').first();
  if (!(await popup.isVisible().catch(() => false))) {
    const trigger = page.locator('[data-slot="date-picker-trigger"]').first();
    await trigger.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await page.waitForTimeout(150);
    await trigger.tap();
    await popup.waitFor({ state: "visible" });
    await page.waitForTimeout(250);
  }
  return popup;
}

try {
  // 1. Desktop (1280x900)
  {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    const page = await ctx.newPage();
    attachErrors(page, "desktop");

    // Home: hero OrganismAssembly + ShapeStudio live contour morphing
    await untilReady(page, `${base}/`);
    await page.waitForTimeout(1250);
    const homeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    check("desktop home zero overflow", homeOverflow <= 0, `overflow=${homeOverflow}px`);

    const studioWrap = page.locator(".launch-shape-studio-wrap");
    await studioWrap.scrollIntoViewIfNeeded();
    await waitEmbeds(page, { onlyInView: true });
    await page.waitForTimeout(1350);
    const studioFrame = page.frameLocator(".launch-shape-studio-wrap iframe.docs-embed-frame").first();
    const path1 = await studioFrame.locator('[data-slot="shape-artwork"] path').first().getAttribute("d");
    await page.waitForTimeout(600);
    const path2 = await studioFrame.locator('[data-slot="shape-artwork"] path').first().getAttribute("d");
    check("desktop ShapeStudio live morph", Boolean(path1 && path2 && path1 !== path2));

    // ButtonGroup: .v-seg class & pill radius preserved when optional class=None
    await untilReady(page, `${base}/docs/button-group`);
    const bg = await page.locator('[data-slot="button-group"]').first().evaluate((el) => ({
      hasSeg: el.classList.contains("v-seg"),
      radius: getComputedStyle(el).borderRadius,
      display: getComputedStyle(el).display,
    }));
    check(
      "desktop ButtonGroup .v-seg rail",
      bg.hasSeg && bg.radius !== "0px" && bg.display.includes("flex"),
      JSON.stringify(bg),
    );

    // Textarea: dark mode + Composer + Square corners -> zero duplicate inner corners
    await untilReady(page, `${base}/docs/textarea`);
    await page.evaluate(() => document.documentElement.setAttribute("data-mode", "dark"));
    await page.waitForTimeout(150);
    const taSels = page.locator('[data-slot="select-trigger"]');
    await taSels.nth(0).click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Composer" }).click();
    await page.waitForTimeout(200);
    await taSels.nth(2).click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Square" }).click();
    await page.waitForTimeout(250);
    const taEl = page.locator("textarea.v-textarea").first();
    await taEl.focus();
    await page.waitForTimeout(200);
    const taDiag = await taEl.evaluate((el) => ({
      radius: getComputedStyle(el).borderRadius,
      shadow: getComputedStyle(el).boxShadow,
      bg: getComputedStyle(el).backgroundColor,
      compRadius: getComputedStyle(el.closest('[data-slot="textarea-composer"]')).borderRadius,
    }));
    check(
      "dark square TextareaComposer single corner",
      taDiag.radius === "0px" &&
        taDiag.compRadius === "0px" &&
        taDiag.shadow === "none" &&
        taDiag.bg === "rgba(0, 0, 0, 0)",
      JSON.stringify(taDiag),
    );
    await page.evaluate(() => document.documentElement.setAttribute("data-mode", "light"));

    // Breadcrumb: Pocket hides trailing separator & opens ancestor dropdown
    await untilReady(page, `${base}/docs/breadcrumb`);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Pocket" }).click();
    await page.waitForTimeout(300);
    const hiddenSeps = await page
      .locator(
        '[data-slot="breadcrumb"][data-presentation="pocket"] [data-slot="breadcrumb-item"]:last-child > [data-slot="breadcrumb-separator"]',
      )
      .evaluateAll((els) => els.map((e) => getComputedStyle(e).display));
    await page.locator(".v-breadcrumb-overflow").first().click();
    await page.waitForTimeout(200);
    const ancestorItems = await page.locator('[role="menuitem"]').allInnerTexts();
    check(
      "Breadcrumb Pocket separator hidden + dropdown",
      hiddenSeps.length > 0 && hiddenSeps.every((d) => d === "none") && ancestorItems.length >= 2,
      JSON.stringify({ hiddenSeps, ancestorItems }),
    );

    // NavigationMenu: open Shelf & click destination without iframe 404
    await untilReady(page, `${base}/docs/navigation-menu`);
    const navFrame = page.frameLocator("iframe.docs-embed-frame").first();
    await navFrame.getByRole("button", { name: "Collections" }).click();
    await page.waitForTimeout(300);
    await navFrame.getByRole("link", { name: /Ideas/ }).click();
    await page.waitForTimeout(300);
    const navText = await navFrame.locator(".v-navigation-example__result").innerText();
    const navBody = await navFrame.locator("body").innerText();
    check(
      "NavigationMenu click updates locally without 404",
      navText.includes("Collection: Ideas") && !navBody.includes("404"),
      navText.replace(/\s+/g, " "),
    );

    // HoverCard: click trigger stays inside iframe (no 404)
    await untilReady(page, `${base}/docs/hover-card`);
    const hcFrame = page.frameLocator("iframe.docs-embed-frame").first();
    await hcFrame.locator('[data-slot="hover-card-trigger"]').first().click();
    await page.waitForTimeout(250);
    const hcBody = await hcFrame.locator("body").innerText();
    check("HoverCard click stays in embed (no 404)", !hcBody.includes("404"));

    // Tabs: Notebook glide moves --glide-x cleanly with intermediate frame between start and end
    await untilReady(page, `${base}/docs/tabs`);
    const tabsFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const tabList = tabsFrame.locator('[data-slot="tabs-list"]').first();
    const xBefore = await tabList.evaluate((el) =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x"),
    );
    const trace = await recordGlideTrace(
      tabList,
      () => tabsFrame.locator('[data-slot="tabs-trigger"]').nth(2).click(),
      650,
    );
    const xAfter = trace.finalRaw;
    const startNum = Number.parseFloat(xBefore) || 0;
    const endNum = Number.parseFloat(xAfter) || 0;
    const lo = Math.min(startNum, endNum) + 0.5;
    const hi = Math.max(startNum, endNum) - 0.5;
    const intermediate = trace.samples
      .map((s) => Number.parseFloat(s.raw))
      .filter((v) => Number.isFinite(v) && v > lo && v < hi);
    check(
      "Tabs glide updates --glide-x",
      xBefore !== xAfter && Boolean(xAfter) && intermediate.length > 0,
      `${xBefore} -> [${intermediate.slice(0, 3).map((v) => `${v.toFixed(1)}px`).join(", ")}] (${intermediate.length} mid) -> ${xAfter}`,
    );

    // BentoGrid: Interlock renders visible SVG in both primary BentoBuilder & Variants gallery, and Reshape morphs paths
    await untilReady(page, `${base}/docs/bento-grid`);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Interlock" }).click();
    await page.waitForTimeout(350);
    await waitEmbeds(page);
    const bentoPrimary = page.frameLocator("iframe.docs-embed-frame").first();
    const b1 = await bentoPrimary.locator("svg.v-bento__paint").first().evaluate((svg) => ({
      display: getComputedStyle(svg).display,
      w: svg.getBoundingClientRect().width,
      paths: svg.querySelectorAll("path").length,
      d0: svg.querySelector("path")?.getAttribute("d") || "",
    }));
    await bentoPrimary.getByRole("button", { name: /Reshape edges/i }).click();
    await page.waitForTimeout(600);
    const b1After = await bentoPrimary.locator("svg.v-bento__paint path").first().getAttribute("d");
    const bentoVariantsInterlockWrap = page
      .locator('.docs-specimen[data-compact="true"][data-variant="interlock"]')
      .first();
    await bentoVariantsInterlockWrap.scrollIntoViewIfNeeded();
    await bentoVariantsInterlockWrap.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
    await waitEmbeds(page, { onlyInView: true });
    const bentoVariantsInterlock = bentoVariantsInterlockWrap.frameLocator("iframe.docs-embed-frame").first();
    const bVar = await bentoVariantsInterlock.locator("svg.v-bento__paint").first().evaluate((svg) => ({
      display: getComputedStyle(svg).display,
      w: svg.getBoundingClientRect().width,
      paths: svg.querySelectorAll("path").length,
    }));
    check(
      "desktop BentoGrid Interlock primary + Reshape + Variants SVG",
      b1.display === "block" &&
        b1.w > 200 &&
        b1.paths === 6 &&
        Boolean(b1After && b1After !== b1.d0) &&
        bVar.display === "block" &&
        bVar.w > 200 &&
        bVar.paths === 6,
      JSON.stringify({ b1: { ...b1, d0: b1.d0.slice(0, 32) }, reshaped: b1After !== b1.d0, bVar }),
    );

    // MotionDrawer: inline full-viewport drawer + Stack 4-card tabs + Escape close
    await untilReady(page, `${base}/docs/motion-drawer`);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Stack" }).click();
    await page.waitForTimeout(250);
    await page.getByRole("button", { name: "Choose a chapter" }).first().click();
    await page.waitForTimeout(500);
    const mdDiag = await page.evaluate(() => {
      const panel = document.querySelector(".v-motion-drawer__panel");
      const tabs = [...document.querySelectorAll(".v-motion-drawer__stack-tab")];
      return {
        iframeCount: document.querySelectorAll("iframe.docs-embed-frame").length,
        panelH: panel ? panel.getBoundingClientRect().height : 0,
        tabCount: tabs.length,
      };
    });
    await page.locator(".v-motion-drawer__stack-tab").nth(1).click();
    await page.waitForTimeout(250);
    const tab1Selected = await page
      .locator(".v-motion-drawer__stack-tab")
      .nth(1)
      .getAttribute("aria-selected");
    await page.keyboard.press("Escape");
    const mdClosed = await page
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), undefined, {
        timeout: 2500,
      })
      .then(() => true)
      .catch(() => false);
    check(
      "desktop MotionDrawer inline full-viewport Stack + Escape",
      mdDiag.iframeCount === 0 &&
        mdDiag.panelH > 400 &&
        mdDiag.tabCount === 4 &&
        tab1Selected === "true" &&
        mdClosed,
      JSON.stringify({ mdDiag, tab1Selected, mdClosed }),
    );

    // Motion settings drawer (sidebar): stacked header, high-contrast active Glide button, Close button works
    await page.locator(".docs-sidebar .docs-motion-launch").first().click();
    await page.waitForTimeout(500);
    const msDiag = await page.evaluate(() => {
      const sheet = document.querySelector(".docs-motion-panel");
      const title = sheet?.querySelector('[data-slot="sheet-title"]')?.getBoundingClientRect();
      const desc = sheet?.querySelector('[data-slot="sheet-description"]')?.getBoundingClientRect();
      const glide = [...(sheet?.querySelectorAll("button") || [])].find(
        (b) => b.textContent?.trim() === "Glide",
      );
      const closeBtn = sheet?.querySelector('[data-slot="sheet-close"]')?.getBoundingClientRect();
      return {
        stacked: Boolean(title && desc && desc.top >= title.bottom - 2),
        glideColor: glide ? getComputedStyle(glide).color : null,
        closeW: closeBtn ? closeBtn.width : 0,
      };
    });
    await page.locator('.docs-motion-panel [data-slot="sheet-close"]').first().click();
    await page.waitForTimeout(450);
    const msClosed = (await page.locator(".docs-motion-panel").count()) === 0;
    check(
      "desktop Motion settings drawer header, button contrast, Close",
      msDiag.stacked &&
        msDiag.glideColor !== "rgb(70, 73, 81)" &&
        msDiag.closeW >= 40 &&
        msClosed,
      JSON.stringify({ msDiag, msClosed }),
    );

    // Inline scroll-organism: 0 embed iframes + native host scroll moves transform
    await untilReady(page, `${base}/docs/scroll-organism`);
    const soIframes = await page.locator("iframe.docs-embed-frame").count();
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await page.waitForTimeout(300);
    const soBefore = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await page.waitForTimeout(450);
    const soAfter = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    check(
      "desktop scroll-organism inline native scroll",
      soIframes === 0 && Boolean(soAfter) && soBefore !== soAfter,
      JSON.stringify({ soIframes, soBefore, soAfter }),
    );

    // Inline scroll-expand: 0 embed iframes + native host scroll updates data-progress
    await untilReady(page, `${base}/docs/scroll-expand`);
    const seIframes = await page.locator("iframe.docs-embed-frame").count();
    const seEl = page.locator('[data-slot="scroll-expand"]').first();
    const seDocTop = await seEl.evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.85, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, seDocTop);
    await page.waitForTimeout(250);
    const seBefore = await seEl.evaluate((el) => ({
      progress: el.getAttribute("data-progress"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
    }));
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.15, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, seDocTop);
    await page.waitForTimeout(250);
    const seAfter = await seEl.evaluate((el) => ({
      progress: el.getAttribute("data-progress"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
    }));
    check(
      "desktop scroll-expand inline native scroll",
      seIframes === 0 &&
        Boolean(seBefore.progress && seAfter.progress) &&
        (seBefore.progress !== seAfter.progress || seBefore.transform !== seAfter.transform),
      JSON.stringify({ seIframes, seBefore, seAfter }),
    );

    // Embedded scroll-reveal: real scrollable container updates word opacity/blur
    await untilReady(page, `${base}/docs/scroll-reveal`);
    const srFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const srScroller = srFrame.locator('[aria-label="Scrollable reveal demo"]').first();
    const readWords = () =>
      srScroller.evaluate((el) =>
        [...el.querySelectorAll('[data-slot="scroll-reveal"] span')].map((s) => ({
          opacity: getComputedStyle(s).opacity,
          filter: getComputedStyle(s).filter,
        })),
      );
    await srScroller.evaluate((el) => {
      el.scrollTop = 0;
      el.dispatchEvent(new Event("scroll"));
    });
    await page.waitForTimeout(250);
    const srWordsBefore = await readWords();
    await srScroller.evaluate((el) => {
      el.scrollTop = Math.max(120, el.scrollHeight - el.clientHeight);
      el.dispatchEvent(new Event("scroll"));
    });
    await page.waitForTimeout(250);
    const srWordsAfter = await readWords();
    const srChanged =
      srWordsBefore.length > 0 &&
      srWordsBefore.length === srWordsAfter.length &&
      srWordsBefore.some(
        (w, i) => w.opacity !== srWordsAfter[i].opacity || w.filter !== srWordsAfter[i].filter,
      );
    check(
      "desktop scroll-reveal native container scroll",
      srChanged,
      JSON.stringify({ wordCount: srWordsBefore.length, srChanged }),
    );

    // Sculpture studios: orbit, sliders, Pause/Resume aria-pressed, invalid .glb guard, Stir/Scatter
    for (const name of ["flow-sculpture", "particle-sculpture", "glyph-sculpture"]) {
      await untilReady(page, `${base}/docs/${name}`);
      const { scope, embedded } = await primaryScope(page);
      const orbitCount = await scope.locator('[data-slot="sculpture-orbit"]').count();
      const sliderCount = await scope.locator('[role="slider"], input[type="range"]').count();
      const toggleBtn = scope.getByRole("button", { name: /^(Pause|Resume)\b/i }).first();
      const pressedBefore = await toggleBtn.getAttribute("aria-pressed");
      await toggleBtn.click();
      await page.waitForTimeout(150);
      const pressedAfter = await toggleBtn.getAttribute("aria-pressed");
      await toggleBtn.click();
      await page.waitForTimeout(150);

      const fileInput = scope.locator('input[type="file"]').first();
      await fileInput.setInputFiles({
        name: "broken.glb",
        mimeType: "model/gltf-binary",
        buffer: Buffer.from("invalid glb bytes"),
      });
      await page.waitForTimeout(300);
      const stageText = embedded
        ? await scope.locator("body").innerText()
        : await scope.innerText();
      const hasUnchanged = /unchanged/i.test(stageText);
      const sculptureAlive = (await scope.locator(`[data-slot="${name}"]`).count()) >= 1;

      let impulseOk = true;
      let impulseDetail = "n/a";
      if (name === "flow-sculpture" || name === "particle-sculpture") {
        const activeWebgl =
          (await scope.locator(`[data-slot="${name}"][data-renderer="webgl"][data-moving="true"]`).count()) > 0;
        if (activeWebgl) {
          const impulseBtn = scope.getByRole("button", { name: /\b(Stir|Scatter)\b/i }).first();
          const enabled = await impulseBtn.isEnabled();
          await impulseBtn.click();
          await page.waitForTimeout(120);
          impulseOk = enabled;
          impulseDetail = `webgl-active enabled=${enabled}`;
        } else {
          impulseDetail = "not-moving-webgl";
        }
      }

      check(
        `desktop ${name} studio controls + invalid .glb`,
        orbitCount >= 1 &&
          sliderCount >= 1 &&
          pressedBefore !== null &&
          pressedAfter !== null &&
          pressedBefore !== pressedAfter &&
          hasUnchanged &&
          sculptureAlive &&
          impulseOk,
        JSON.stringify({ orbitCount, sliderCount, pressedBefore, pressedAfter, hasUnchanged, sculptureAlive, impulseDetail }),
      );
    }

    // Presence: loads cleanly with MotionSurface
    await untilReady(page, `${base}/docs/presence`);
    const presenceCount = await page.locator('[data-slot="motion-surface"]').count();
    check("desktop presence MotionSurface", presenceCount >= 1, `count=${presenceCount}`);

    await ctx.close();
  }

  // 2. Mobile touch (390x844)
  {
    const ctx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    const page = await ctx.newPage();
    attachErrors(page, "mobile");

    await untilReady(page, `${base}/`);
    await page.waitForTimeout(1350);
    const mobHomeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    check("mobile home zero overflow", mobHomeOverflow <= 0, `overflow=${mobHomeOverflow}px`);

    const dock = page.locator('[data-slot="dock"]').first();
    await dock.scrollIntoViewIfNeeded();
    await page.waitForTimeout(300);
    const dockBefore = await dock.evaluate((el) => ({
      lblTops: [...el.querySelectorAll('[data-part="label"]')].map((l) =>
        Math.round(l.getBoundingClientRect().top),
      ),
      lblTransforms: [...el.querySelectorAll('[data-part="label"]')].map(
        (l) => getComputedStyle(l).transform,
      ),
    }));
    await dock.locator('[data-part="item"]').nth(1).tap();
    await page.waitForTimeout(250);
    const dockAfter = await dock.evaluate((el) => ({
      status: el.closest(".launch-dock-demo")?.querySelector(".launch-dock-selection")?.textContent,
      engagedTransform: getComputedStyle(
        el.querySelectorAll('[data-part="label"]')[1],
      ).transform,
    }));
    const topsUniform =
      dockBefore.lblTops.length === 4 &&
      dockBefore.lblTops.every((t) => t === dockBefore.lblTops[0]);
    check(
      "mobile Dock labels aligned & tap updates cleanly",
      topsUniform && dockAfter.status === "Files" && dockAfter.engagedTransform === "none",
      JSON.stringify({ dockBefore, dockAfter }),
    );

    for (const route of ["/docs/button-group", "/docs/breadcrumb", "/docs/bento-grid", "/docs/motion-drawer"]) {
      await untilReady(page, `${base}${route}`);
      const ov = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      check(`mobile ${route} zero overflow`, ov <= 0, `overflow=${ov}px`);
    }

    // Mobile BentoGrid Interlock renders full scrollable SVG puzzle + coarse-pointer swap/undo/redo
    await untilReady(page, `${base}/docs/bento-grid`);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Interlock" }).click();
    await page.waitForTimeout(350);
    await waitEmbeds(page);
    const mobBentoFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const mobBento = await mobBentoFrame
      .locator("svg.v-bento__paint")
      .first()
      .evaluate((svg) => ({
        display: getComputedStyle(svg).display,
        w: svg.getBoundingClientRect().width,
        paths: svg.querySelectorAll("path").length,
      }));
    check(
      "mobile BentoGrid Interlock renders visible SVG",
      mobBento.display === "block" && mobBento.w > 200 && mobBento.paths === 6,
      JSON.stringify(mobBento),
    );

    const compactInterlock = page
      .locator('.docs-specimen[data-compact="true"][data-variant="interlock"]')
      .first();
    await compactInterlock.scrollIntoViewIfNeeded();
    await compactInterlock.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
    await waitEmbeds(page, { onlyInView: true });
    const compactFrame =
      (await compactInterlock.locator("iframe.docs-embed-frame").count()) > 0
        ? compactInterlock.frameLocator("iframe.docs-embed-frame").first()
        : compactInterlock;
    const compactDiag = await compactFrame.locator("svg.v-bento__paint").first().evaluate((svg) => {
      let scroller = false;
      for (let node = svg.parentElement; node; node = node.parentElement) {
        const ox = getComputedStyle(node).overflowX;
        if (ox === "auto" || ox === "scroll") {
          scroller = true;
          break;
        }
      }
      return {
        display: getComputedStyle(svg).display,
        paths: svg.querySelectorAll("path").length,
        scroller,
      };
    });
    const builderText = await mobBentoFrame.locator(".v-bento-builder").first().innerText();
    const firstTile = mobBentoFrame.locator("[data-bento-tile]").first();
    const tileOrder = () =>
      mobBentoFrame
        .locator("[data-bento-tile]")
        .evaluateAll((els) => els.map((e) => `${e.dataset.bentoTile}:${e.style.gridColumn}:${e.style.gridRow}`));
    const beforeSwap = await tileOrder();
    await firstTile.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
    await page.waitForTimeout(150);
    await firstTile.tap();
    await page.waitForTimeout(200);
    const afterTapStatus = await mobBentoFrame.locator('[role="status"]').allInnerTexts();
    const swapSelect = mobBentoFrame.getByLabel("Swap with", { exact: true });
    const swapOpts = await swapSelect.locator("option").evaluateAll((os) => os.map((o) => o.value).filter(Boolean));
    await swapSelect.selectOption(swapOpts[0]);
    await mobBentoFrame.getByRole("button", { name: "Swap tiles", exact: true }).tap();
    await page.waitForTimeout(200);
    const afterSwap = await tileOrder();
    await mobBentoFrame.getByRole("button", { name: "Undo", exact: true }).tap();
    await page.waitForTimeout(200);
    const afterUndo = await tileOrder();
    await mobBentoFrame.getByRole("button", { name: "Redo", exact: true }).tap();
    await page.waitForTimeout(200);
    const afterRedo = await tileOrder();
    check(
      "mobile BentoGrid compact scroller + coarse-pointer hint + swap/undo/redo",
      compactDiag.display === "block" &&
        compactDiag.paths === 6 &&
        compactDiag.scroller &&
        builderText.includes("Tap to select") &&
        !builderText.includes("Drag to swap") &&
        !afterTapStatus.some((t) => /Drag cancelled/i.test(t)) &&
        JSON.stringify(beforeSwap) !== JSON.stringify(afterSwap) &&
        JSON.stringify(beforeSwap) === JSON.stringify(afterUndo) &&
        JSON.stringify(afterSwap) === JSON.stringify(afterRedo),
      JSON.stringify({ compactDiag, hasTapHint: builderText.includes("Tap to select"), afterTapStatus, swapped: JSON.stringify(beforeSwap) !== JSON.stringify(afterSwap) }),
    );

    // Mobile MotionDrawer opens across full mobile viewport
    await untilReady(page, `${base}/docs/motion-drawer`);
    await page.getByRole("button", { name: "Explore chapters" }).first().tap();
    await page.waitForTimeout(500);
    const mobDrawerH = await page
      .locator(".v-motion-drawer__panel")
      .first()
      .evaluate((el) => el.getBoundingClientRect().height);
    await page.locator(".v-motion-drawer__close").first().tap();
    const mobDrawerClosed = await page
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), undefined, {
        timeout: 2500,
      })
      .then(() => true)
      .catch(() => false);
    check(
      "mobile MotionDrawer full-viewport open + close",
      mobDrawerH > 400 && mobDrawerClosed,
      JSON.stringify({ mobDrawerH, mobDrawerClosed }),
    );

    // Mobile DatePicker: inline (0 iframes), Dec 2026 day-24 hit targets (+5, +14, -5), Escape focus return, Range mode, 6-row month
    await untilReady(page, `${base}/docs/date-picker`);
    const dpIframes = await page.locator("iframe.docs-embed-frame").count();
    const dpTrigger = page.locator('[data-slot="date-picker-trigger"]').first();
    const tapResults = [];
    for (const offset of [5, 14, -5]) {
      const popup = await ensureDatePickerOpen(page);
      await navigateCalendarTo(popup, 2026, 12);
      // Select day 10 first when day 24 is already selected so single-mode tap commits 24 rather than toggling off.
      const prevText = await dpTrigger.innerText();
      if (/\b24\b/.test(prevText)) {
        await popup.locator('[data-slot="calendar-day"][data-date="2026-12-10"]').first().tap();
        await page.waitForTimeout(200);
        await ensureDatePickerOpen(page);
        await navigateCalendarTo(popup, 2026, 12);
      }
      const day24 = popup.locator('[data-slot="calendar-day"][data-date="2026-12-24"]').first();
      await day24.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
      await page.waitForTimeout(120);
      const box = await day24.boundingBox();
      await page.touchscreen.tap(box.x + box.width / 2 + offset, box.y + box.height / 2);
      await page.waitForTimeout(250);
      const selected = (await dpTrigger.innerText()).trim();
      tapResults.push({ offset, selected, ok: /\b24\b/.test(selected) && !/\b25\b/.test(selected) });
    }
    const escPopup = await ensureDatePickerOpen(page);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(250);
    const escClosed = !(await escPopup.isVisible().catch(() => false));
    const focusReturned = await page.evaluate(() =>
      Boolean(document.activeElement?.matches?.('[data-slot="date-picker-trigger"]')),
    );

    const sixRowPopup = await ensureDatePickerOpen(page);
    await navigateCalendarTo(sixRowPopup, 2026, 11);
    const sixRowCheck = await checkNonOverlappingWeekDays(sixRowPopup);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(200);

    let rangeOk = true;
    let rangeDetail = "no-mode-control";
    const rangeControl = page.locator(".docs-workbench-controls [data-slot='select-trigger']").first();
    if ((await rangeControl.count()) > 0) {
      await rangeControl.click();
      await page.waitForTimeout(150);
      const rangeOpt = page.getByRole("option", { name: /^Range$/i });
      if ((await rangeOpt.count()) > 0) {
        await rangeOpt.click();
        await page.waitForTimeout(250);
        const rPopup = await ensureDatePickerOpen(page);
        const modeAttr = await rPopup.locator('[data-slot="calendar"]').first().getAttribute("data-mode");
        rangeOk = modeAttr === "range";
        rangeDetail = `mode=${modeAttr}`;
        await page.keyboard.press("Escape");
        await page.waitForTimeout(150);
      } else {
        await page.keyboard.press("Escape");
      }
    }

    check(
      "mobile DatePicker inline day-24 taps + Escape + 6-row + range",
      dpIframes === 0 &&
        tapResults.every((t) => t.ok) &&
        escClosed &&
        focusReturned &&
        sixRowCheck.rowCount === 6 &&
        sixRowCheck.overlaps.length === 0 &&
        rangeOk,
      JSON.stringify({ dpIframes, tapResults, escClosed, focusReturned, sixRowCheck, rangeDetail }),
    );

    // Mobile scroll-organism & scroll-expand
    await untilReady(page, `${base}/docs/scroll-organism`);
    const mobSoIframes = await page.locator("iframe.docs-embed-frame").count();
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
    await page.waitForTimeout(250);
    const mobSoBefore = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await page.waitForTimeout(450);
    const mobSoAfter = await page
      .locator('[data-slot="scroll-organism"] > div')
      .first()
      .evaluate((el) => getComputedStyle(el).transform);
    check(
      "mobile scroll-organism host scroll",
      mobSoIframes === 0 && Boolean(mobSoAfter) && mobSoBefore !== mobSoAfter,
      JSON.stringify({ mobSoIframes, mobSoBefore, mobSoAfter }),
    );

    await untilReady(page, `${base}/docs/scroll-expand`);
    const mobSeIframes = await page.locator("iframe.docs-embed-frame").count();
    const mobSe = page.locator('[data-slot="scroll-expand"]').first();
    const mobSeTop = await mobSe.evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.85, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, mobSeTop);
    await page.waitForTimeout(250);
    const mobSeBefore = await mobSe.getAttribute("data-progress");
    await page.evaluate((top) => {
      const y = Math.max(0, Math.min(top - window.innerHeight * 0.15, document.documentElement.scrollHeight - window.innerHeight));
      window.scrollTo({ top: y, behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    }, mobSeTop);
    await page.waitForTimeout(250);
    const mobSeAfter = await mobSe.getAttribute("data-progress");
    check(
      "mobile scroll-expand host scroll",
      mobSeIframes === 0 && Boolean(mobSeBefore && mobSeAfter) && mobSeBefore !== mobSeAfter,
      JSON.stringify({ mobSeIframes, mobSeBefore, mobSeAfter }),
    );

    // Mobile toolbar a11y + non-obstruction by .docs-mobile
    await untilReady(page, `${base}/docs/button-group`);
    const toolBtns = page.locator(".docs-preview-tools button");
    const toolCount = await toolBtns.count();
    const toolIssues = [];
    for (let i = 0; i < toolCount; i++) {
      const btn = toolBtns.nth(i);
      await btn.scrollIntoViewIfNeeded();
      await page.waitForTimeout(80);
      const info = await btn.evaluate((el) => {
        const aria = el.getAttribute("aria-label") || "";
        const text = (el.innerText || "").replace(/\s+/g, " ").trim();
        const r = el.getBoundingClientRect();
        const cx = r.left + r.width / 2;
        const cy = r.top + r.height / 2;
        const hit = document.elementFromPoint(cx, cy);
        const insideSelf = Boolean(hit && (hit === el || el.contains(hit)));
        const hitMobileHeader = Boolean(hit?.closest?.(".docs-mobile"));
        return { aria, text, insideSelf, hitMobileHeader };
      });
      if (/[()]/.test(info.aria)) toolIssues.push({ i, reason: "parens", ...info });
      if (info.aria && info.text && !info.aria.toLowerCase().includes(info.text.toLowerCase())) {
        toolIssues.push({ i, reason: "label-mismatch", ...info });
      }
      if (!info.insideSelf || info.hitMobileHeader) {
        toolIssues.push({ i, reason: "obscured", ...info });
      }
    }
    check(
      "mobile preview toolbar aria-labels + unobstructed",
      toolCount > 0 && toolIssues.length === 0,
      JSON.stringify({ toolCount, toolIssues }),
    );

    await ctx.close();
  }

  // 3. Narrow mobile touch (320x844)
  {
    const ctx = await browser.newContext({
      viewport: { width: 320, height: 844 },
      hasTouch: true,
      isMobile: true,
    });
    const page = await ctx.newPage();
    attachErrors(page, "mobile-320");

    // DatePicker 320px: non-overlapping week cells, +5px tap selects 24, zero overflow
    await untilReady(page, `${base}/docs/date-picker`);
    const popup320 = await ensureDatePickerOpen(page);
    await navigateCalendarTo(popup320, 2026, 12);
    const grid320 = await checkNonOverlappingWeekDays(popup320);
    const day24 = popup320.locator('[data-slot="calendar-day"][data-date="2026-12-24"]').first();
    await day24.evaluate((el) => el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
    await page.waitForTimeout(120);
    const box24 = await day24.boundingBox();
    await page.touchscreen.tap(box24.x + box24.width / 2 + 5, box24.y + box24.height / 2);
    await page.waitForTimeout(250);
    const selected320 = (await page.locator('[data-slot="date-picker-trigger"]').first().innerText()).trim();
    const ov320 = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    check(
      "narrow 320px DatePicker non-overlapping + +5px tap + zero overflow",
      grid320.overlaps.length === 0 &&
        /\b24\b/.test(selected320) &&
        !/\b25\b/.test(selected320) &&
        ov320 <= 0,
      JSON.stringify({ overlaps: grid320.overlaps.length, selected320, ov320 }),
    );

    // Tabs Rail 320px: horizontal tablist, story + Save collection fit inside bounds, ArrowRight changes tab
    await untilReady(page, `${base}/docs/tabs`);
    const railHost = page.locator('.docs-specimen[data-variant="rail"]').first();
    await railHost.scrollIntoViewIfNeeded();
    if ((await railHost.locator('[data-embed-state]').count()) > 0) {
      await railHost.locator("iframe.docs-embed-frame").first().waitFor({ state: "attached", timeout: 10000 });
      await waitEmbeds(page, { onlyInView: true });
    }
    const railHasIframe = (await railHost.locator("iframe.docs-embed-frame").count()) > 0;
    const railFrameEl = railHasIframe ? railHost.locator("iframe.docs-embed-frame").first() : railHost;
    const railScope = railHasIframe ? railHost.frameLocator("iframe.docs-embed-frame").first() : railHost;
    const railTablist = railScope.locator('[role="tablist"]').first();
    const orientation = await railTablist.getAttribute("aria-orientation");
    const railBounds = await railFrameEl.evaluate((container) => {
      const doc = container.tagName === "IFRAME" ? container.contentDocument : container;
      const limit =
        container.tagName === "IFRAME"
          ? container.clientWidth
          : container.getBoundingClientRect().right;
      const saveBtn = [...doc.querySelectorAll("button")].find(
        (b) => b.textContent?.trim() === "Save collection",
      );
      const panel = doc.querySelector('[role="tabpanel"]:not([hidden])');
      return {
        limit,
        saveRight: saveBtn ? saveBtn.getBoundingClientRect().right : null,
        panelRight: panel ? panel.getBoundingClientRect().right : null,
      };
    });
    const firstRailTab = railScope.locator('[role="tab"]').first();
    await firstRailTab.focus();
    const tabBefore = await railScope.locator('[role="tab"][aria-selected="true"]').first().innerText();
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(150);
    const tabAfter = await railScope.locator('[role="tab"][aria-selected="true"]').first().innerText();
    check(
      "narrow 320px Tabs Rail horizontal + fits + ArrowRight",
      orientation === "horizontal" &&
        railBounds.saveRight !== null &&
        railBounds.saveRight <= railBounds.limit + 0.5 &&
        railBounds.panelRight !== null &&
        railBounds.panelRight <= railBounds.limit + 0.5 &&
        tabBefore !== tabAfter,
      JSON.stringify({ orientation, railBounds, tabBefore, tabAfter }),
    );

    // Input OTP 320px: all 6 slots + focused outline fit within preview card bounds, typing 6 digits works
    await untilReady(page, `${base}/docs/input-otp`);
    const otpStage = page.locator(".docs-preview-stage .docs-specimen").first();
    const otpInput = otpStage.locator('input[aria-label="Verification code"]').first();
    await otpInput.evaluate((el) => el.scrollIntoView({ block: "center", behavior: "instant" }));
    await otpInput.tap();
    await page.waitForTimeout(120);
    const otpFit = await otpStage.evaluate((el) => {
      const card = el.closest(".docs-preview-stage") || el;
      const cardRect = card.getBoundingClientRect();
      const slots = [...el.querySelectorAll('[data-slot="input-otp-slot"]')];
      const pad = 2; // focus outline width
      const clipped = slots.filter((s) => {
        const r = s.getBoundingClientRect();
        return r.left - pad < cardRect.left - 0.5 || r.right + pad > cardRect.right + 0.5;
      });
      return { count: slots.length, clipped: clipped.length, cardRight: cardRect.right };
    });
    await page.keyboard.type("483621", { delay: 40 });
    await page.waitForTimeout(200);
    const otpValue = await otpInput.inputValue();
    check(
      "narrow 320px Input OTP fits + accepts 6 digits",
      otpFit.count === 6 && otpFit.clipped === 0 && otpValue === "483621",
      JSON.stringify({ otpFit, otpValue }),
    );

    // Shape 320px: all shape controls fit within preview card right edge
    await untilReady(page, `${base}/docs/shape`);
    const shapeFit = await page.locator(".docs-preview-stage").first().evaluate((stage) => {
      const limit = stage.getBoundingClientRect().right;
      const overflowControls = [...stage.querySelectorAll("button, [role='radio'], [role='combobox'], input, select")]
        .filter((el) => el.getBoundingClientRect().width > 0)
        .filter((el) => el.getBoundingClientRect().right > limit + 0.5)
        .map((el) => ({ text: el.textContent?.trim(), right: el.getBoundingClientRect().right, limit }));
      return { overflowControls, limit };
    });
    check(
      "narrow 320px Shape controls fit preview right edge",
      shapeFit.overflowControls.length === 0,
      JSON.stringify(shapeFit),
    );

    await ctx.close();
  }

  // 4. Reduced motion (390x844)
  {
    const ctx = await browser.newContext({
      viewport: { width: 390, height: 844 },
      reducedMotion: "reduce",
    });
    const page = await ctx.newPage();
    attachErrors(page, "reduced-motion");

    // Tabs glide jumps directly to final position (no intermediate --glide-x values)
    await untilReady(page, `${base}/docs/tabs`);
    const redTabsFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const redTabList = redTabsFrame.locator('[data-slot="tabs-list"]').first();
    const rxBefore = await redTabList.evaluate((el) =>
      (el.querySelector(":scope > .v-glide__pill") || el).style.getPropertyValue("--glide-x"),
    );
    const redTrace = await recordGlideTrace(
      redTabList,
      () => redTabsFrame.locator('[data-slot="tabs-trigger"]').nth(2).click(),
      400,
    );
    const rxAfter = redTrace.finalRaw;
    const rStart = Number.parseFloat(rxBefore) || 0;
    const rEnd = Number.parseFloat(rxAfter) || 0;
    const rMid = redTrace.samples
      .map((s) => Number.parseFloat(s.raw))
      .filter((v) => Number.isFinite(v) && v > Math.min(rStart, rEnd) + 0.5 && v < Math.max(rStart, rEnd) - 0.5);
    check(
      "reduced-motion Tabs glide jumps directly",
      rxBefore !== rxAfter && rMid.length === 0,
      JSON.stringify({ rxBefore, rxAfter, intermediateCount: rMid.length }),
    );

    // scroll-organism quiet + empty/none transform after scroll
    await untilReady(page, `${base}/docs/scroll-organism`);
    await page.evaluate(() => {
      window.scrollTo({ top: Math.min(480, document.documentElement.scrollHeight - window.innerHeight), behavior: "instant" });
      window.dispatchEvent(new Event("scroll"));
    });
    await page.waitForTimeout(250);
    const redSo = await page.locator('[data-slot="scroll-organism"]').first().evaluate((el) => ({
      quiet: el.getAttribute("data-quiet"),
      transform: el.firstElementChild ? getComputedStyle(el.firstElementChild).transform : "",
      inlineTransform: el.firstElementChild ? el.firstElementChild.style.transform : "",
    }));
    check(
      "reduced-motion scroll-organism quiet + still transform",
      redSo.quiet === "true" && (redSo.inlineTransform === "" || redSo.transform === "none"),
      JSON.stringify(redSo),
    );

    // scroll-expand data-progress="1.000"
    await untilReady(page, `${base}/docs/scroll-expand`);
    const redSe = await page.locator('[data-slot="scroll-expand"]').first().getAttribute("data-progress");
    check("reduced-motion scroll-expand progress=1.000", redSe === "1.000", `data-progress=${redSe}`);

    // scroll-reveal data-running="false" (runs in embed with real scroll container)
    await untilReady(page, `${base}/docs/scroll-reveal`);
    const redSr = await page
      .frameLocator("iframe.docs-embed-frame")
      .first()
      .locator('[data-slot="scroll-reveal"]')
      .first()
      .getAttribute("data-running");
    check("reduced-motion scroll-reveal running=false", redSr === "false", `data-running=${redSr}`);

    await ctx.close();
  }

  check("zero console/page errors", errors.length === 0, errors.join(" | "));
} finally {
  await browser.close();
  await server.close();
}

if (failures.length > 0) {
  console.error(`\ndocs-smoke FAILED (${failures.length} checks).`);
  process.exit(1);
}
console.log("\ndocs-smoke PASSED.");
