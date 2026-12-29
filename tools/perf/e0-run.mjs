#!/usr/bin/env node
// Diagnostic, one fresh context per case. Keep the sequence and verification identical across probes.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser } from "../browser.mjs";
import { openSource, observeAssets } from "./e0-source.mjs";
import { probeBrowserCapabilities } from "./env.mjs";
import { installConditionRoute } from "./server.mjs";
import { dispatchCheckedClick, inspectCheckedTarget, PROFILES, waitForPrimaryControlReady } from "./workloads/common.mjs";
import { probeCompositionResponse } from "./workloads/p2_composition.mjs";
import { installOverlay, splitOpenings } from "./workloads/e0-overlay.mjs";

const [source, dir, output, ...cases] = process.argv.slice(2);
assert(cases.length, "Expected live|snapshot|local, directory (- for live), new output directory, cases route:input:mode[:control]");
fs.mkdirSync(output);
const write = (file, data) => fs.writeFileSync(path.join(output, file + ".json"), JSON.stringify(data, null, 2), { flag: "wx" });
const assembly = '[data-slot="organism-assembly"]';
const follow = '[data-slot="organism-composition"] button[aria-pressed]';
const variant = "#studio-variant";
const dropdown = '[data-slot="dropdown-menu-trigger"]';
const routes = {
  composition: ["docs/organism-composition", follow, variant],
  sort: ["docs/dropdown-menu", dropdown, dropdown],
  select: ["docs/select", "#embed-rhythm-select", "#embed-rhythm-select"],
  solo: ["embed/?name=select&revision=0&compact=false", "#embed-rhythm-select", "#embed-rhythm-select"],
};
for (const name of ["scatter", "gather", "settled"]) {
  routes[name] = ["docs/organism-assembly", ".v-organism-assembly__transport button", variant];
}

function scrollLog() {
  const log = window.__e0Scroll = [];
  for (const type of ["scroll", "scrollend"]) {
    window.addEventListener(type, () => log.push({ type, y: scrollY, at: performance.now() }));
  }
}

function state() {
  const doc = document.querySelector(".docs-preview-stage iframe")?.contentDocument ?? document;
  const root = doc.querySelector('[data-slot="organism-assembly"]');
  const part = doc.querySelector('[data-slot="organism-composition"]');
  return { timeOrigin: performance.timeOrigin, at: performance.now(), y: scrollY,
    childY: doc.defaultView.scrollY, width: document.documentElement.clientWidth,
    phase: root?.dataset.phase, settled: part?.dataset.settled, particles: part?.dataset.particleCount,
    canvas: !!doc.querySelector('[data-slot="assembly-particles"]'), frames: window.length };
}

async function prepare(page, site, result) {
  const { route, input, control } = result;
  const [url, primary, selector] = routes[route];
  const host = selector === variant;
  const isAssembly = url.endsWith("assembly");
  const response = control === "handoff" || control === "no-menu";
  if (response) assert.equal(route, "composition");
  await page.addInitScript(scrollLog);
  const navStartMs = Date.now();
  const res = await page.goto(site.baseURL + url, { waitUntil: "domcontentloaded", timeout: 18000 });
  result.navigation = { status: res.status(), url: page.url() };
  const ready = await waitForPrimaryControlReady(page, {
    navStartMs, expectMainEmbed: route !== "solo", primaryRootSelector: isAssembly ? assembly : primary,
    primaryControlSelector: primary, hostControlSelector: host ? selector : null,
    probeResponse: response ? probeCompositionResponse : null, timeoutMs: 9000,
  });
  const child = ready.scope;
  result.ready = { ms: ready.primaryControlReadyMs, response: ready.responseDetail, pre: ready.preScrollSnapshot };
  assert(ready.ready, ready.failureReason);
  result.initial = await page.evaluate(state);
  if (isAssembly) {
    assert.equal(result.initial.phase, "scattered");
    assert(result.initial.canvas && Number(result.initial.particles) > 0);
    if (route !== "scatter") {
      await page.evaluate(() => scrollBy({ top: document.querySelector("#studio-variant").getBoundingClientRect().top - 32, behavior: "instant" }));
      for (const [target, phase] of [['[data-assembly-choice="profile"]', "usable"], ['button[aria-label="Replay assembly"]', "scattered"]]) {
        const click = await dispatchCheckedClick(page, child, { selector: target, scrollIfNeeded: false,
          inputKind: input === "touch" ? "touch" : "pointer" });
        assert(click.clicked, click.reason);
        await child.locator(assembly + '[data-phase="' + phase + '"]').waitFor({ timeout: 5000 });
        if (route === "settled") break;
      }
      if (route === "gather") await child.locator(assembly + '[data-phase="assembling"]').waitFor({ timeout: 4000 });
    }
  }
  const frame = host ? page.mainFrame() : child;
  result.beforeReturn = await page.evaluate(state);
  if (host) await page.evaluate(() => {
    const el = document.querySelector("#studio-variant");
    const r = el.getBoundingClientRect();
    if (r.top < 0 || r.bottom > innerHeight) el.scrollIntoView({ block: "nearest", behavior: "instant" });
  });
  result.returned = await page.evaluate(state);
  return { frame, selector };
}

async function exercise(page, frame, selector, result) {
  const { mode, input, control, route } = result;
  const menu = route === "sort";
  const content = menu ? '[data-slot="dropdown-menu-content"]' : '[data-slot="select-content"]';
  await frame.evaluate(installOverlay, { mode, kind: menu ? "menu" : "select", selector });
  if (input === "keyboard") await frame.locator(selector).focus();
  const target = await inspectCheckedTarget(page, frame, { selector });
  result.target = target;
  assert(target.actionable, target.failureReason);
  const { x, y } = target.centerInHost;
  const expected = { scatter: "scattered", gather: "assembling", settled: "usable" }[route];
  if (control === "no-menu") {
    await page.waitForTimeout(450);
    result.after = await page.evaluate(state);
    return;
  }
  const actions = result.actions;
  let previous;
  for (const step of ["first", "immediate", "repeat", "after-removal"]) {
    if (step === "after-removal") {
      await frame.locator(content).waitFor({ state: "detached", timeout: 2000 });
      assert((await frame.evaluate(() => window.__e0Overlay.check())).removed);
    }
    if (control === "cadence" && previous != null) {
      const remaining = previous + 320 - performance.now();
      if (remaining > 0) await page.waitForTimeout(remaining);
    }
    const before = await page.evaluate(state);
    const action = { step, before };
    actions.push(action);
    if (expected) assert.equal(before.phase, expected);
    previous = performance.now();
    if (input === "keyboard") await page.keyboard.press("Enter");
    else if (input === "touch") await page.touchscreen.tap(x, y);
    else await page.mouse.click(x, y);
    // Same final geometry check in both modes. The two frames do not prove presentation.
    action.open = await frame.evaluate(() => new Promise(resolve => requestAnimationFrame(() =>
      requestAnimationFrame(() => resolve(window.__e0Overlay.check())))));
    const o = action.open;
    action.during = await page.evaluate(state);
    if (!o.open) throw new Error("Input did not open " + selector);
    await page.keyboard.press("Escape");
    action.closed = await frame.evaluate(() => window.__e0Overlay.check());
    action.after = await page.evaluate(state);
    assert(o.usable && o.placed && (o.focused || o.highlighted), "Menu unusable, misplaced or missing focus/highlight");
    assert(action.closed.closed && action.closed.triggerFocused, "Dismissal or focus return failed");
    for (const s of [action.during, action.after]) {
      assert(Math.abs(s.y - before.y) <= 2 && Math.abs(s.childY - before.childY) <= 2 &&
        Math.abs(s.width - before.width) <= 1, "Scroll or width shifted");
    }
  }
  await frame.locator(content).waitFor({ state: "detached", timeout: 2000 });
  result.final = await frame.evaluate(() => window.__e0Overlay.check());
  assert(result.final.removed && result.final.triggerFocused);
}

async function visit(browser, site, spec, index) {
  const [route, input, mode, control = "natural", extra] = spec.split(":");
  assert(Object.hasOwn(routes, route) && ["pointer", "keyboard", "touch"].includes(input));
  assert(["natural", "cadence", "handoff", "no-menu", "main-only"].includes(control) && !extra);
  const { viewport, hasTouch, isMobile, reducedMotion } = PROFILES[input === "touch" ? "mobile-390-touch" : "desktop-1280"];
  const page = await browser.newPage({ viewport, hasTouch, isMobile, reducedMotion });
  if (control === "main-only") installConditionRoute(page, { condition: control });
  const assets = observeAssets(page);
  const result = { route, input, mode, control, source, viewport, at: new Date(), actions: [] };
  let frame;
  try {
    const prepared = await prepare(page, site, result);
    frame = prepared.frame;
    await exercise(page, frame, prepared.selector, result);
  } catch (err) {
    result.failure = err.stack;
  } finally {
    if (frame) {
      result.probe = await frame.evaluate(() => window.__e0Overlay?.read()).catch(() => null);
      if (result.probe) result.openings = splitOpenings(result.probe);
      result.scroll = await page.evaluate(() => window.__e0Scroll).catch(() => null);
    }
    result.assets = await assets();
    const { wasm, errors } = result.assets;
    if (errors.length || !wasm.child || (route !== "solo" && !wasm.host)) result.failure ??= "Asset or page error";
    if (source === "snapshot" && (wasm.child?.sha256 !== site.embedWasmSha256 ||
      (route !== "solo" && wasm.host?.sha256 !== site.hostWasmSha256))) result.failure ??= "Snapshot mismatch";
    write(index + "-" + spec.replaceAll(":", "-"), result);
    await page.close();
    if (result.failure) process.exitCode = 1;
    console.log(spec, result.failure?.split("\n")[0] ?? "pass", result.probe?.lifecycle.filter(e => e.name === "dom").map(e => e.reopen));
  }
}

const site = await openSource({ source, dir });
try {
  const browser = await launchBrowser({ args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"] });
  try {
    const gpu = await probeBrowserCapabilities(browser);
    write("environment", { source, dir, gpu, browser: browser.version(), cases });
    for (const [i, spec] of cases.entries()) await visit(browser, site, spec, i);
  } finally {
    await browser.close();
  }
} finally {
  await site.close();
}
