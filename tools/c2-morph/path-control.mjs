#!/usr/bin/env node
// Compare actual morph body paths at equal progress. Deliberately separate from timing runs.
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "../browser.mjs";
import { fakeClock } from "../parity/clock.mjs";

const [baselineDir, candidateDir, outDir] = process.argv.slice(2);
assert(baselineDir && candidateDir && outDir, "Usage: path-control.mjs <baseline> <candidate> <new-output-dir>");
const viewport = { width: 1280, height: 900 };
const fixture = "/?fixture=c2-morph&count=500&visible=100&seed=20261227";
const frames = [16, 64, 160, 320, 640];
const advance = (page, ms) => page.evaluate((ms) => window.__advance(ms), ms);
const digest = (values) => crypto.createHash("sha256").update(JSON.stringify(values)).digest("hex");

async function paths(page) {
  const values = await page.evaluate(() => [...document.querySelectorAll("[data-c2-ctrl]")].map((el, i) =>
    el.id === `c2-ctrl-${i}` && el.querySelector(":scope > svg.v-morph path[data-morph-body]")?.getAttribute("d")));
  assert(values.length === 500 && values.every(Boolean), "Missing or reordered controls or body paths");
  return values;
}

async function open(page, origin) {
  await page.route((url) => url.origin !== origin, (route) => route.abort());
  await page.addInitScript(fakeClock);
  await page.goto(origin + fixture, { waitUntil: "domcontentloaded" });
  const bodies = page.locator("[data-c2-ctrl] > svg.v-morph path[data-morph-body]");
  const deadline = Date.now() + 20000;
  while (await bodies.count() !== 500) {
    assert(Date.now() < deadline, "C2 fixture did not mount 500 outlines");
    await advance(page, 0);
  }
  await page.evaluate(() => document.fonts.ready.then(() => true));
  await page.mouse.move(1278, 2);
  await advance(page, 1600);
  await page.evaluate(() => {
    const visible = [...document.querySelectorAll("[data-c2-ctrl]")].filter((el) => {
      const r = el.getBoundingClientRect();
      return r.top < innerHeight && r.bottom > 0 && r.left < innerWidth && r.right > 0;
    });
    if (visible.length !== 100) throw new Error(`Expected 100 visible hosts, got ${visible.length}`);
    window.__bodyWrites = 0;
    const observer = new MutationObserver((records) => {
      for (const { target } of records) if (target.hasAttribute("data-morph-body")) window.__bodyWrites++;
    });
    observer.observe(document.body, { subtree: true, attributes: true, attributeFilter: ["d"] });
  });
}

async function idle(page) {
  const before = await page.evaluate(() => window.__bodyWrites);
  await advance(page, 960);
  assert.equal(await page.evaluate(() => window.__bodyWrites), before, "Settled paths still being written");
}

async function run(browser, origin, count) {
  const page = await browser.newPage({ viewport });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const shots = {};
  // Observers run on the browser clock. Flush them before advancing the fixture.
  const sample = async (name, expected = null) => {
    await advance(page, 0);
    const changed = new Set();
    let at = 0;
    for (const t of frames) {
      await advance(page, t - at);
      const shot = shots[`${name}-${t}`] = await paths(page);
      if (expected) shot.forEach((d, i) => { if (d !== expected[i]) changed.add(i); });
      at = t;
    }
    if (expected) assert.deepEqual([...changed].sort((a, b) => a - b), Array.from({ length: count }, (_, i) => i), name);
    await advance(page, 1200);
    shots[name] = await paths(page);
  };
  try {
    await open(page, origin);
    await idle(page);
    shots.rest = await paths(page);
    if (count === 100) {
      const key = (type) => page.evaluate((type) => {
        for (let i = 0; i < 100; i++) {
          document.getElementById(`c2-ctrl-${i}`).dispatchEvent(new KeyboardEvent(type, { key: " ", bubbles: true }));
        }
      }, type);
      await key("keydown");
      await sample("press", shots.rest);
      await key("keyup");
      await sample("release", shots.press);
    } else {
      const control = page.locator("#c2-ctrl-0");
      const box = await control.boundingBox();
      const enter = () => page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await enter();
      await sample("hover", shots.rest);
      const theme = (mode) => page.evaluate((mode) => {
        document.documentElement.dataset.mode = mode;
        return getComputedStyle(document.documentElement).getPropertyValue("--v-canvas");
      }, mode);
      const dark = await theme("dark");
      await sample("dark");
      assert.notEqual(await theme("light"), dark, "Theme did not change");
      await sample("light");
      const original = await control.getAttribute("style");
      await control.evaluate((el) => { el.style.width = "152px"; el.style.height = "56px"; });
      await sample("resize", shots.light);
      await control.evaluate((el, style) => el.setAttribute("style", style), original);
      await sample("restore");
      // Scrolling beneath a parked pointer over the grid would wake unrelated rows.
      await page.mouse.move(1278, 2);
      await advance(page, 1600);
      const scroll = (down) => page.locator("#c2-status").evaluate((el, down) => {
        el.parentElement.scrollTop = down ? el.parentElement.scrollHeight : 0;
      }, down);
      await scroll(true);
      assert((await control.boundingBox()).y + box.height < 0, "Control did not leave the viewport");
      await sample("offscreen");
      await scroll(false);
      await advance(page, 1600);
      shots.returned = await paths(page);
      await enter();
      await sample("reentry", shots.returned);
      await page.mouse.move(1278, 2);
      await advance(page, 1600);
    }
    shots.final = await paths(page);
    await idle(page);
    assert.deepEqual(await paths(page), shots.final, "Idle path drift");
    assert.deepEqual(errors, []);
    return shots;
  } finally {
    await page.close();
  }
}

fs.mkdirSync(outDir);
const browser = await launchBrowser();
const servers = [];
const report = { baselineDir, candidateDir, viewport, fixture, cases: {}, mismatches: [] };
try {
  for (const dir of [baselineDir, candidateDir]) servers.push(await serveDir(dir));
  for (const count of [1, 100]) {
    const baseline = await run(browser, servers[0].origin, count);
    const candidate = await run(browser, servers[1].origin, count);
    assert.deepEqual(Object.keys(candidate), Object.keys(baseline));
    const samples = report.cases[count] = {};
    for (const [name, a] of Object.entries(baseline)) {
      const b = candidate[name];
      const i = a.findIndex((value, i) => value !== b[i]);
      if (i !== -1) report.mismatches.push({ count, name, i, baseline: a[i], candidate: b[i] });
      samples[name] = { baseline: digest(a), candidate: digest(b) };
    }
  }
  assert.equal(report.mismatches.length, 0, "Body path mismatch");
  report.passed = true;
} catch (error) {
  report.failure = error.stack;
  throw error;
} finally {
  await browser.close();
  for (const server of servers) await server.close();
  fs.writeFileSync(path.join(outDir, "path-control.json"), JSON.stringify(report, null, 2));
}
