#!/usr/bin/env node
// Diagnostic only. node tools/perf/d1-menu.mjs <docs-root> <new-output-dir> [desktop|touch]
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "../browser.mjs";
import { installConditionRoute } from "./server.mjs";
import {
  PROFILES, createPageContext, dispatchCheckedClick, getMainEmbedFrame, startCdpTrace,
  stopCdpTrace, waitForPrimaryControlReady,
} from "./workloads/common.mjs";

const [root, output, device = "desktop"] = process.argv.slice(2);
assert(root && output && ["desktop", "touch"].includes(device), "Expected docs root, new output directory and desktop or touch");
const touch = device === "touch";
const profile = PROFILES[touch ? "mobile-390-touch" : "desktop-1280"];
const condition = touch ? "main-only" : "full-gallery";

// Only intercept the host Select. Never change writes in the Assembly iframe.
function installHook(arm) {
  if (window !== window.top) return;
  const log = (window.__d1 = { enabled: true, writes: [] });
  const owners = new WeakMap();
  const style = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "style");
  Object.defineProperty(HTMLElement.prototype, "style", {
    ...style,
    get() {
      const value = style.get.call(this);
      owners.set(value, this);
      return value;
    },
  });
  const proto = CSSStyleDeclaration.prototype;
  const set = proto.setProperty;
  proto.setProperty = function (name, value, ...rest) {
    const el = owners.get(this);
    if (el?.dataset.slot !== "select-content") return set.call(this, name, value, ...rest);
    const before = this.getPropertyValue(name);
    const group = /^--(glide|hov|trail)-/.test(name) ? "layers"
      : ["scale", "translate", "opacity"].includes(name) ? "presence" : "other";
    const suppressed = log.enabled && group === arm;
    if (!suppressed) set.call(this, name, value, ...rest);
    const after = this.getPropertyValue(name);
    if (suppressed || before !== after) {
      log.writes.push({ time: performance.now(), name, group, before, value, after, suppressed, restored: !log.enabled });
    }
  };
}

function summarizeTrace(events, hostId) {
  const start = events.find((e) => e.name === "d1-reopen")?.ts;
  assert(Number.isFinite(start), "Missing reopen mark");
  const buckets = { host: [], children: [] };
  for (const e of events) {
    if (e.name !== "UpdateLayoutTree" || e.ts < start || e.ts >= start + 400000) continue;
    const frame = e.args.beginData.frame;
    assert(frame);
    buckets[frame === hostId ? "host" : "children"].push({
      frame, offsetMs: (e.ts - start) / 1000, ms: e.dur / 1000, elements: e.args.elementCount,
    });
  }
  assert(buckets.host.length && buckets.children.length, "Missing host or child style events");
  return buckets;
}

async function runArm(browser, origin, arm) {
  const errors = [];
  const { context, page, cdp } = await createPageContext(browser, profile, {
    condition, basePath: "", installConditionRoute, errors, label: `d1-menu-${arm}`,
  });
  const shared = arm === "dropdown";
  const trigger = shared ? '[data-slot="dropdown-menu-trigger"]' : "#studio-variant";
  const popup = shared ? '[data-slot="dropdown-menu-content"]' : '[data-slot="select-content"]';
  const item = shared ? '[data-slot="dropdown-menu-item"]' : '[data-slot="select-item"]';
  const result = { arm, errors };
  try {
    if (!shared) await page.addInitScript(installHook, arm);
    await page.goto(origin + (shared ? "/docs/dropdown-menu" : "/docs/organism-assembly"), {
      waitUntil: "domcontentloaded",
    });
    if (!shared) {
      const ready = await waitForPrimaryControlReady(page, {
        workload: "p3", condition, expectMainEmbed: true,
        primaryRootSelector: '[data-slot="organism-assembly"]',
        primaryControlSelector: ".v-organism-assembly__transport button", hostControlSelector: trigger,
      });
      assert(ready.ready, ready.failureReason);
    } else {
      await page.locator(".docs-preview-stage iframe.docs-embed-frame").first().waitFor({ state: "attached" });
    }
    const frame = shared ? await getMainEmbedFrame(page) : page.mainFrame();
    await frame.waitForSelector(trigger, { state: "visible" });
    const open = async (scrollIfNeeded) => {
      const click = await dispatchCheckedClick(page, frame, {
        selector: trigger, inputKind: touch ? "touch" : "pointer", scrollIfNeeded,
      });
      assert(click.clicked, click.reason);
      await frame.waitForSelector(`${popup}[data-state="open"] ${item}`, { state: "visible", timeout: 4000 });
    };
    const dismiss = async () => {
      await page.keyboard.press("Escape");
      await frame.waitForSelector(popup, { state: "detached", timeout: 3000 });
      assert(await frame.evaluate((s) => document.querySelector(s).contains(document.activeElement), trigger));
    };
    const host = (await cdp.send("Page.getFrameTree")).frameTree.frame.id;
    if (!shared) await startCdpTrace(cdp);
    await open(true);
    const mounted = await frame.locator(popup).elementHandle();
    await page.keyboard.press("ArrowDown");
    await frame.waitForSelector(`${popup} [data-highlighted], ${popup} ${item}:focus`, { timeout: 2000 });
    await page.keyboard.press("Escape");
    assert(await mounted.evaluate((e) => e.isConnected && e.dataset.state === "closed"), "Expected exiting popup");
    await frame.evaluate(() => performance.mark("d1-reopen"));
    await open(false);
    assert(await mounted.evaluate((e) => e.isConnected && e.dataset.state === "open"), "Popup remounted");
    // Outlive the first exit callback and the entire trace window before the final close.
    await page.waitForTimeout(420);
    assert(await mounted.evaluate((e) => e.isConnected && e.dataset.state === "open" && e.contains(document.activeElement)));
    if (!shared) result.styles = summarizeTrace((await stopCdpTrace(cdp)).traceEvents, host);
    await dismiss();
    if (!shared) {
      if (arm !== "baseline") {
        await page.evaluate(() => { window.__d1.enabled = false; });
        await open(true);
        await page.keyboard.press("ArrowDown");
        await dismiss();
      }
      result.writes = await page.evaluate(() => window.__d1.writes);
      for (const group of ["layers", "presence"]) {
        const writes = result.writes.filter((w) => w.group === group);
        assert(writes.some((w) => w.suppressed) === (group === arm), `Unexpected filter on ${group}`);
        assert(writes.some((w) => !w.suppressed && w.restored === (group === arm)), `Missing ${group} writes`);
      }
    }
    assert.deepEqual(errors, []);
    result.passed = true;
  } catch (error) {
    result.failure = String(error.stack);
  } finally {
    await context.close();
  }
  return result;
}

fs.mkdirSync(output);
const server = await serveDir(root);
try {
  const browser = await launchBrowser({
    args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
  });
  try {
    const runs = [];
    for (const arm of ["baseline", "layers", "presence", "dropdown"]) {
      runs.push(await runArm(browser, server.origin, arm));
    }
    fs.writeFileSync(path.join(output, "d1-menu.json"), JSON.stringify({ profile, condition, runs }, null, 2));
    for (const run of runs) assert(run.passed, run.failure);
  } finally {
    await browser.close();
  }
} finally {
  await server.close();
}
