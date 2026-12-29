#!/usr/bin/env node
// Compare C2 morph scrolling under a parked pointer against baseline. Separate from timing runs.
import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "../browser.mjs";
import { fakeClock } from "../parity/clock.mjs";

const [baselineDir, candidateDir, outDir] = process.argv.slice(2);
assert(baselineDir && candidateDir && outDir, "Usage: scroll-control.mjs <baseline> <candidate> <new-output-dir>");
const viewport = { width: 1280, height: 900 };
const fixture = "/?fixture=c2-morph&count=500&visible=100&seed=20261227";
const steps = [10, 0, 10, 0, 10, 0, 10, 0];
const neutral = { x: 1278, y: 2 };
const advance = (page, ms) => page.evaluate((ms) => window.__advance(ms), ms);
const digest = (values) => crypto.createHash("sha256").update(JSON.stringify(values)).digest("hex");

async function paths(page) {
  const values = await page.evaluate(() => [...document.querySelectorAll("[data-c2-ctrl]")].map((el, i) =>
    el.id === `c2-ctrl-${i}` && el.querySelector(":scope > svg.v-morph path[data-morph-body]")?.getAttribute("d")));
  assert(values.length === 500 && values.every(Boolean), "Missing or reordered controls or body paths");
  return values;
}

async function flush(page, read, label) {
  const deadline = Date.now() + 5000;
  for (;;) {
    await advance(page, 0);
    const value = await read();
    if (value) return value;
    assert(Date.now() < deadline, `Timed out waiting for ${label}`);
  }
}

async function resetMetrics(page) {
  const prev = await page.getAttribute("#c2-metrics-json", "data-reset-seq");
  await page.evaluate(() => document.getElementById("c2-btn-reset")?.click());
  await flush(page, async () => await page.getAttribute("#c2-metrics-json", "data-reset-seq") !== prev, "metrics reset");
}

async function snapshotMetrics(page) {
  const prev = await page.getAttribute("#c2-metrics-json", "data-seq");
  await page.evaluate(() => document.getElementById("c2-btn-snapshot")?.click());
  const text = await flush(page, async () =>
    await page.getAttribute("#c2-metrics-json", "data-seq") !== prev
      ? await page.locator("#c2-metrics-json").textContent()
      : null, "metrics snapshot");
  const snapshot = JSON.parse(text || "null");
  assert(snapshot?.morph && Number.isFinite(snapshot.morph.body_steps_computed),
    "C2 fixture is not instrumented for computed-work measurement");
  return snapshot.morph;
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
  assert.equal(await page.getAttribute("#c2-status", "data-c2-instrumented"), "true",
    "C2 fixture was not built with c2-metrics");
  const counts = await page.evaluate(() => {
    const host = document.getElementById("c2-status").parentElement;
    const ctrls = [...document.querySelectorAll("[data-c2-ctrl]")];
    const visible = ctrls.filter((el) => {
      const r = el.getBoundingClientRect();
      return r.top < innerHeight && r.bottom > 0 && r.left < innerWidth && r.right > 0;
    });
    return { total: ctrls.length, connected: ctrls.filter((el) => el.isConnected).length, visible: visible.length, scrollTop: host.scrollTop };
  });
  assert.deepEqual(counts, { total: 500, connected: 500, visible: 100, scrollTop: 0 },
    "Expected 500 connected controls, 100 visible, scrollTop 0");
  await page.mouse.move(neutral.x, neutral.y);
  await advance(page, 1600);
  return counts;
}

const setScroll = (page, y) => page.evaluate((y) => {
  const host = document.getElementById("c2-status").parentElement;
  if (host.scrollTop === y) return;
  return new Promise((resolve) => {
    host.addEventListener("scroll", () => resolve(), { once: true });
    host.scrollTop = y;
  });
}, y);

async function scrollPhase(page) {
  await setScroll(page, 0);
  await page.mouse.move(neutral.x, neutral.y);
  await advance(page, 1600);
  await page.evaluate(() => window.scrollTo(0, 50));
  const windowY = await page.evaluate(() => window.scrollY);
  assert.equal(windowY, 0, "Window scroll should be a no-op in the fixture");
  const restTop = await page.evaluate(() => document.getElementById("c2-ctrl-0").getBoundingClientRect().top);
  await resetMetrics(page);
  const hashes = [];
  const moves = [];
  for (const y of steps) {
    await setScroll(page, y);
    await advance(page, 32);
    const move = await page.evaluate((y) => {
      const host = document.getElementById("c2-status").parentElement;
      return { scrollTop: host.scrollTop, top: document.getElementById("c2-ctrl-0").getBoundingClientRect().top };
    }, y);
    assert.equal(move.scrollTop, y, "scrollTop did not move to requested offset");
    assert(Math.abs((restTop - move.top) - y) <= 0.5, "Control host did not move with scroll container");
    moves.push({ y, scrollTop: move.scrollTop, shift: Number((restTop - move.top).toFixed(2)) });
    hashes.push(digest(await paths(page)));
  }
  const morph = await snapshotMetrics(page);
  assert.equal(morph.ticks, steps.length, "Expected one engine tick per verified scroll");
  assert.equal(morph.rect_reads, steps.length * 500, "Scroll skipped fresh positions");
  await setScroll(page, 0);
  await advance(page, 640);
  return { windowY, moves, hashes, morph };
}

const hit = (page, point) => page.evaluate(({ x, y }) => {
  const target = document.getElementById("c2-ctrl-0");
  const at = document.elementFromPoint(x, y);
  return {
    inside: Boolean(at && (target === at || target.contains(at))),
    hit: at ? `${at.tagName.toLowerCase()}${at.id ? `#${at.id}` : ""}` : null,
    cssHover: target.matches(":hover"),
    hovered: target.hasAttribute("data-hover") || Boolean(target.querySelector("[data-hover]")),
  };
}, point);

async function pointerPhase(page) {
  await setScroll(page, 0);
  await page.mouse.move(neutral.x, neutral.y);
  await advance(page, 640);
  const rest = digest(await paths(page));
  const box = await page.locator("#c2-ctrl-0").boundingBox();
  assert(box, "Control #0 has no box");
  // Near the bottom edge, scrolling 10px moves the control clear from under the parked pointer.
  const point = { x: box.x + box.width / 2, y: box.y + box.height - 2 };
  const samples = { rest };
  const hits = {};
  await page.mouse.move(point.x, point.y);
  await advance(page, 640);
  hits.hover = await hit(page, point);
  assert(hits.hover.inside && hits.hover.cssHover && hits.hover.hovered,
    "Real pointer did not hover #c2-ctrl-0");
  samples.hover = digest(await paths(page));
  assert.notEqual(samples.hover, rest, "Hovered path did not respond to pointer");

  await setScroll(page, 10);
  await advance(page, 640);
  hits.scrolledOut = await hit(page, point);
  assert(!hits.scrolledOut.inside, "Control should scroll out from under the parked pointer");
  samples.scrolledOut = digest(await paths(page));

  await setScroll(page, 0);
  await advance(page, 640);
  hits.scrolledBack = await hit(page, point);
  assert(hits.scrolledBack.inside, "Control should scroll back under the parked pointer");
  samples.scrolledBack = digest(await paths(page));

  await page.mouse.move(neutral.x, neutral.y);
  await advance(page, 640);
  hits.left = await hit(page, neutral);
  assert(!hits.left.inside && !hits.left.cssHover && !hits.left.hovered, "Pointer should have left the control");
  samples.left = digest(await paths(page));

  await page.mouse.move(point.x, point.y);
  await advance(page, 640);
  hits.reentry = await hit(page, point);
  assert(hits.reentry.inside && hits.reentry.cssHover && hits.reentry.hovered,
    "Pointer re-entry did not hit #c2-ctrl-0");
  samples.reentry = digest(await paths(page));
  assert.notEqual(samples.reentry, rest, "Re-entered path did not respond to pointer");
  return { point, samples, hits };
}

async function run(browser, origin) {
  const page = await browser.newPage({ viewport });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  try {
    const counts = await open(page, origin);
    const scroll = await scrollPhase(page);
    const pointer = await pointerPhase(page);
    assert.deepEqual(errors, [], "Page errors during scroll control");
    return { counts, scroll, pointer };
  } finally {
    await page.close();
  }
}

fs.mkdirSync(outDir);
const browser = await launchBrowser();
const servers = [];
const report = { baselineDir, candidateDir, viewport, fixture, baseline: {}, candidate: {}, mismatches: [] };
try {
  for (const dir of [baselineDir, candidateDir]) servers.push(await serveDir(dir));
  report.baseline = await run(browser, servers[0].origin);
  report.candidate = await run(browser, servers[1].origin);
  const compare = (label, a, b) => {
    if (a !== b) report.mismatches.push({ label, baseline: a, candidate: b });
  };
  compare("counts", JSON.stringify(report.baseline.counts), JSON.stringify(report.candidate.counts));
  compare("scroll.moves", JSON.stringify(report.baseline.scroll.moves), JSON.stringify(report.candidate.scroll.moves));
  report.baseline.scroll.hashes.forEach((hash, i) => compare(`scroll.step${i}`, hash, report.candidate.scroll.hashes[i]));
  for (const [name, hash] of Object.entries(report.baseline.pointer.samples)) {
    compare(`pointer.${name}`, hash, report.candidate.pointer.samples[name]);
  }
  compare("pointer.hits", JSON.stringify(report.baseline.pointer.hits), JSON.stringify(report.candidate.pointer.hits));
  const work = (r) => r.scroll.morph.body_steps_computed;
  report.work = {
    baselineComputed: work(report.baseline),
    candidateComputed: work(report.candidate),
    baselineThrottled: report.baseline.scroll.morph.body_steps_throttled,
    candidateThrottled: report.candidate.scroll.morph.body_steps_throttled,
    dropped: work(report.baseline) - work(report.candidate),
  };
  assert.equal(report.mismatches.length, 0, "Scroll control mismatch");
  assert(work(report.candidate) <= work(report.baseline), "Candidate computed more morph work than baseline");
  report.passed = true;
} catch (error) {
  report.failure = error.stack;
  throw error;
} finally {
  await browser.close();
  for (const server of servers) await server.close();
  fs.writeFileSync(path.join(outDir, "scroll-control.json"), JSON.stringify(report, null, 2));
}
