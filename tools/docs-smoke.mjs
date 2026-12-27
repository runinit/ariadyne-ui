#!/usr/bin/env node
// Desktop (1280x900) and touch mobile (390x844) Chromium smoke verifier for the built docs site.
// Checks console/page errors, horizontal overflow, live ShapeStudio morphing, mobile Dock touch
// alignment + selection, ButtonGroup .v-seg surface, dark square TextareaComposer single-corner
// rendering, Breadcrumb Pocket separator/dropdown, NavigationMenu & HoverCard iframe click safety,
// and Tabs glide animation.
//
// Usage: node tools/docs-smoke.mjs [--dir=target/dx/docs/release/web/public] [--base-path=]
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "./browser.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => {
  const hit = args.find((a) => a.startsWith(`--${name}=`));
  return hit ? hit.slice(name.length + 3) : fallback;
};

const dir = path.resolve(flag("dir", "target/dx/docs/release/web/public"));
const rawBase = flag("base-path", "").replace(/\/+$/, "");
const basePath = rawBase && !rawBase.startsWith("/") ? `/${rawBase}` : rawBase;

if (!fs.existsSync(path.join(dir, "index.html"))) {
  console.error(`docs bundle not found at ${dir}; run \`just docs-build\` first.`);
  process.exit(1);
}

const server = await serveDir(dir);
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

try {
  // 1. Desktop (1280x900)
  {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    const page = await ctx.newPage();
    attachErrors(page, "desktop");

    // Home: hero OrganismAssembly + ShapeStudio live contour morphing
    await page.goto(`${base}/`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1500);
    const homeOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    check("desktop home zero overflow", homeOverflow <= 0, `overflow=${homeOverflow}px`);

    const studioWrap = page.locator(".launch-shape-studio-wrap");
    await studioWrap.scrollIntoViewIfNeeded();
    await page.waitForTimeout(1600);
    const studioFrame = page.frameLocator(".launch-shape-studio-wrap iframe.docs-embed-frame").first();
    const path1 = await studioFrame.locator('[data-slot="shape-artwork"] path').first().getAttribute("d");
    await page.waitForTimeout(600);
    const path2 = await studioFrame.locator('[data-slot="shape-artwork"] path').first().getAttribute("d");
    check("desktop ShapeStudio live morph", Boolean(path1 && path2 && path1 !== path2));

    // ButtonGroup: .v-seg class & pill radius preserved when optional class=None
    await page.goto(`${base}/docs/button-group`, { waitUntil: "networkidle" });
    await page.waitForTimeout(800);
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
    await page.goto(`${base}/docs/textarea`, { waitUntil: "networkidle" });
    await page.waitForTimeout(800);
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
    await page.goto(`${base}/docs/breadcrumb`, { waitUntil: "networkidle" });
    await page.waitForTimeout(800);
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
    await page.goto(`${base}/docs/navigation-menu`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1000);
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
    await page.goto(`${base}/docs/hover-card`, { waitUntil: "networkidle" });
    await page.waitForTimeout(900);
    const hcFrame = page.frameLocator("iframe.docs-embed-frame").first();
    await hcFrame.locator('[data-slot="hover-card-trigger"]').first().click();
    await page.waitForTimeout(250);
    const hcBody = await hcFrame.locator("body").innerText();
    check("HoverCard click stays in embed (no 404)", !hcBody.includes("404"));

    // Tabs: Notebook glide moves --glide-x cleanly
    await page.goto(`${base}/docs/tabs`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1000);
    const tabsFrame = page.frameLocator("iframe.docs-embed-frame").first();
    const tabList = tabsFrame.locator('[data-slot="tabs-list"]').first();
    const xBefore = await tabList.evaluate((el) => el.style.getPropertyValue("--glide-x"));
    await tabsFrame.locator('[data-slot="tabs-trigger"]').nth(2).click();
    await page.waitForTimeout(350);
    const xAfter = await tabList.evaluate((el) => el.style.getPropertyValue("--glide-x"));
    check("Tabs glide updates --glide-x", xBefore !== xAfter && Boolean(xAfter), `${xBefore} -> ${xAfter}`);

    // BentoGrid: Interlock renders visible SVG in both primary BentoBuilder & Variants gallery, and Reshape morphs paths
    await page.goto(`${base}/docs/bento-grid`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1100);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Interlock" }).click();
    await page.waitForTimeout(600);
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
    const bentoVariantsInterlock = page.frameLocator("iframe.docs-embed-frame").nth(2);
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
    await page.goto(`${base}/docs/motion-drawer`, { waitUntil: "networkidle" });
    await page.waitForTimeout(800);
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
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), { timeout: 2500 })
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

    await page.goto(`${base}/`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1600);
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
      await page.goto(`${base}${route}`, { waitUntil: "networkidle" });
      await page.waitForTimeout(800);
      const ov = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      check(`mobile ${route} zero overflow`, ov <= 0, `overflow=${ov}px`);
    }

    // Mobile BentoGrid Interlock renders full scrollable SVG puzzle in primary preview
    await page.goto(`${base}/docs/bento-grid`, { waitUntil: "networkidle" });
    await page.waitForTimeout(900);
    await page.locator('[data-slot="select-trigger"]').first().click();
    await page.waitForTimeout(150);
    await page.getByRole("option", { name: "Interlock" }).click();
    await page.waitForTimeout(600);
    const mobBento = await page
      .frameLocator("iframe.docs-embed-frame")
      .first()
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

    // Mobile MotionDrawer opens across full mobile viewport
    await page.goto(`${base}/docs/motion-drawer`, { waitUntil: "networkidle" });
    await page.waitForTimeout(800);
    await page.getByRole("button", { name: "Explore chapters" }).first().tap();
    await page.waitForTimeout(500);
    const mobDrawerH = await page
      .locator(".v-motion-drawer__panel")
      .first()
      .evaluate((el) => el.getBoundingClientRect().height);
    await page.locator(".v-motion-drawer__close").first().tap();
    const mobDrawerClosed = await page
      .waitForFunction(() => !document.querySelector(".v-motion-drawer__panel"), { timeout: 2500 })
      .then(() => true)
      .catch(() => false);
    check(
      "mobile MotionDrawer full-viewport open + close",
      mobDrawerH > 400 && mobDrawerClosed,
      JSON.stringify({ mobDrawerH, mobDrawerClosed }),
    );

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
