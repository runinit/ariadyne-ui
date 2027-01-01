import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { waitForDocsReady } from "../workloads/common.mjs";

function computeSessionWindowCls(entries) {
  let maxSession = 0;
  let sessionValue = 0;
  let sessionStart = -Infinity;
  let prevTime = -Infinity;
  for (const entry of entries) {
    if (entry.hadRecentInput) continue;
    const t = entry.startTime;
    if (t - prevTime <= 1000 && t - sessionStart <= 5000) {
      sessionValue += entry.value;
    } else {
      sessionValue = entry.value;
      sessionStart = t;
    }
    prevTime = t;
    if (sessionValue > maxSession) maxSession = sessionValue;
  }
  return maxSession;
}

test("Gallery height reservation: mobile post-scroll layout shifts and clipping stay clean", async (t) => {
  const bundle = resolveDocsBundle();
  if (requireOrSkipBundle(t, bundle)) return;
  const docsServer = await serveDir(bundle.dir);
  t.after(() => docsServer.close());
  const browser = await launchBrowser();
  t.after(() => browser.close());

  for (const slug of ["organism-composition", "organism-assembly"]) {
    for (const vp of [
      { width: 390, height: 844 },
      { width: 320, height: 844 },
    ]) {
      const ctx = await browser.newContext({
        viewport: vp,
        hasTouch: true,
        isMobile: true,
      });
      try {
        const page = await ctx.newPage();
        await page.goto(`${docsServer.origin}/docs/${slug}`, { waitUntil: "domcontentloaded" });
        await waitForDocsReady(page, { expectMainEmbed: true, expectedReadyEmbeds: 1 });

        await page.evaluate(() => {
          window.__p92LayoutShifts = [];
          try {
            const po = new PerformanceObserver((list) => {
              for (const entry of list.getEntries()) {
                window.__p92LayoutShifts.push({
                  value: entry.value,
                  startTime: entry.startTime,
                  hadRecentInput: Boolean(entry.hadRecentInput),
                });
              }
            });
            po.observe({ type: "layout-shift", buffered: false });
          } catch {
            window.__p92LayoutShifts = null;
          }
        });

        const slots = page.locator(".docs-embed-slot");
        const count = await slots.count();
        assert.ok(count > 0, `${slug} ${vp.width}x${vp.height}: expected deferred gallery slots`);
        for (let i = 0; i < count; i++) {
          await slots.nth(i).scrollIntoViewIfNeeded();
          await page.waitForTimeout(300);
        }
        await page.waitForFunction(
          () => {
            const all = [...document.querySelectorAll(".docs-embed-slot")];
            return all.every((s) => {
              const iframe = s.querySelector("iframe");
              return (
                s.getAttribute("data-embed-state") === "active" &&
                iframe?.contentDocument?.getElementById("embed-stage") != null
              );
            });
          },
          undefined,
          { timeout: 20000 },
        );
        await page.waitForTimeout(500);

        const report = await page.evaluate(() => {
          const shifts = window.__p92LayoutShifts ?? [];
          const accumulated = shifts
            .filter((e) => !e.hadRecentInput)
            .reduce((sum, e) => sum + e.value, 0);
          const clipped = [];
          for (const s of document.querySelectorAll(".docs-embed-slot")) {
            const iframe = s.querySelector("iframe");
            const stageH = iframe?.contentDocument?.getElementById("embed-stage")?.offsetHeight ?? 0;
            const iframeH = iframe?.getBoundingClientRect().height ?? 0;
            if (stageH > 0 && iframeH < stageH - 2) {
              clipped.push({
                variant: s.getAttribute("data-embed-variant"),
                stageH,
                iframeH,
              });
            }
          }
          const overflowX = document.documentElement.scrollWidth > window.innerWidth + 1;
          return { shifts, accumulated, clipped, overflowX };
        });

        const sessionCls = computeSessionWindowCls(report.shifts);
        assert.deepEqual(
          report.clipped,
          [],
          `${slug} ${vp.width}x${vp.height}: clipped gallery embeds ${JSON.stringify(report.clipped)}`,
        );
        assert.equal(report.overflowX, false, `${slug} ${vp.width}x${vp.height}: horizontal overflow detected`);
        assert.ok(
          sessionCls <= 0.05 && report.accumulated <= 0.05,
          `${slug} ${vp.width}x${vp.height}: post-scroll layout shift too high (sessionWindowCLS=${sessionCls.toFixed(4)}, accumulatedSum=${report.accumulated.toFixed(4)}, shifts=${report.shifts.length})`,
        );
      } finally {
        await ctx.close();
      }
    }
  }
});

test("Desktop cold-load CLS stays low and host shares static ariadyne.css with embed", async (t) => {
  const bundle = resolveDocsBundle();
  if (requireOrSkipBundle(t, bundle)) return;

  const extractLinks = (html) => {
    const head = html.match(/<head\b[^>]*>([\s\S]*?)<\/head>/i)?.[1] ?? "";
    const links = [];
    for (const tag of head.match(/<link\b[^>]*>/gi) ?? []) {
      if (!/\brel\s*=\s*["']stylesheet["']/i.test(tag)) continue;
      const href = tag.match(/\bhref\s*=\s*["']([^"']+)["']/i)?.[1];
      if (href) links.push(href);
    }
    return links;
  };

  const hostLinks = extractLinks(fs.readFileSync(path.join(bundle.dir, "index.html"), "utf8"));
  const embedLinks = extractLinks(fs.readFileSync(path.join(bundle.dir, "embed", "index.html"), "utf8"));
  const hostAriadyne = hostLinks.findIndex((h) => /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(h));
  const hostDocs = hostLinks.findIndex((h) => /\/assets\/docs-[^/]+\.css(?:\?|$)/.test(h));
  assert.ok(
    hostAriadyne >= 0 && hostDocs > hostAriadyne,
    `Expected ariadyne-*.css before docs-*.css in host <head>: ${JSON.stringify(hostLinks)}`,
  );
  const hostFile = hostLinks[hostAriadyne].split("/").pop();
  const embedFile = embedLinks.find((h) => /\/assets\/ariadyne-[^/]+\.css(?:\?|$)/.test(h))?.split("/").pop();
  assert.equal(hostFile, embedFile, "Host and embed should share the identical ariadyne-*.css asset");

  const docsServer = await serveDir(bundle.dir);
  t.after(() => docsServer.close());
  const browser = await launchBrowser();
  t.after(() => browser.close());

  for (const [slug, expectEmbed] of [["button", false], ["organism-composition", true]]) {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 }, reducedMotion: "reduce" });
    try {
      const page = await ctx.newPage();
      await page.addInitScript(() => {
        window.__coldShifts = [];
        try {
          new PerformanceObserver((list) => {
            for (const entry of list.getEntries()) {
              window.__coldShifts.push({
                value: entry.value,
                startTime: entry.startTime,
                hadRecentInput: Boolean(entry.hadRecentInput),
                sources: (entry.sources ?? []).slice(0, 5).map((s) => ({
                  node: s.node
                    ? `${s.node.tagName || "#text"}.${String(s.node.className?.baseVal ?? s.node.className ?? "")}#${s.node.id || ""}`
                    : null,
                  prev: s.previousRect
                    ? { x: Math.round(s.previousRect.x), y: Math.round(s.previousRect.y), w: Math.round(s.previousRect.width), h: Math.round(s.previousRect.height) }
                    : null,
                  curr: s.currentRect
                    ? { x: Math.round(s.currentRect.x), y: Math.round(s.currentRect.y), w: Math.round(s.currentRect.width), h: Math.round(s.currentRect.height) }
                    : null,
                })),
              });
            }
          }).observe({ type: "layout-shift", buffered: true });
        } catch {}
      });
      await page.goto(`${docsServer.origin}/docs/${slug}`, { waitUntil: "domcontentloaded" });
      await waitForDocsReady(page, { expectMainEmbed: expectEmbed, expectedReadyEmbeds: expectEmbed ? 1 : 0 });
      await page.waitForTimeout(300);
      const shifts = await page.evaluate(() => window.__coldShifts ?? []);
      const sessionCls = computeSessionWindowCls(shifts);
      assert.ok(
        sessionCls <= 0.05,
        `desktop /docs/${slug} cold CLS ${sessionCls.toFixed(4)} > 0.05; shifts=${JSON.stringify(shifts)}`,
      );
    } finally {
      await ctx.close();
    }
  }
});
