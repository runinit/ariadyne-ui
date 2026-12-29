#!/usr/bin/env node
// Development-only renderer comparison. Each condition gets a fresh page and storage.
import assert from "node:assert/strict";
import fs from "node:fs";
import { createHash } from "node:crypto";
import path from "node:path";
import { gzipSync } from "node:zlib";
import { launchBrowser, serveDir } from "../browser.mjs";
import { probeBrowserCapabilities } from "./env.mjs";
import { startCdpTrace, stopCdpTrace } from "./workloads/common.mjs";
import { exercise, mountFixture, viewport } from "./d3-fixture.mjs";
import { installFrames } from "./d3-frames.mjs";

const [root, output, ...cases] = process.argv.slice(2);
assert(root && output && cases.length, "Expected docs root, new directory, then kind:policy:input[:trace] ...");
fs.mkdirSync(output);

function collect(reset) {
  const frames = [];
  function visit(win, id) {
    if (win.__d3) {
      if (reset) win.__d3.reset();
      else frames.push({ id, url: win.location.pathname + win.location.search, ...win.__d3.snapshot() });
    }
    for (let i = 0; i < win.frames.length; i++) visit(win.frames[i], id + "/" + (win.frames[i].name || i));
  }
  visit(window, "top");
  return frames;
}

async function stimulate(page, kind, inputKind) {
  if (kind === "combined" || kind === "gather") return exercise(page, { inputKind, gather: kind === "gather" });
  const frame = page.frame({ name: kind });
  if (kind === "assembly") {
    const preview = frame.frameLocator(".docs-preview-stage iframe.docs-embed-frame");
    await preview.locator('button[aria-label="Replay assembly"]').click({ timeout: 4000 });
  } else if (kind === "composition") {
    await frame.locator('[data-slot="organism-composition"] button[aria-pressed]').first().click({ timeout: 4000 });
  } else if (kind === "chart") {
    await frame.getByRole("button", { name: "Writing", exact: true }).click({ timeout: 4000 });
  }
}

function verifyActivity({ kind, frames, phases }) {
  const find = label => frames.find(frame => frame.label === label);
  if (phases || kind === "assembly") assert(find("assembly")?.arcs > 0, "Missing Assembly particles");
  if (phases || kind === "composition") assert(find("composition")?.executed > 0, "Missing Composition motion");
  if (kind === "chart") assert(find("chart")?.executed > 0, "Missing chart update");
  for (const name of ["shape", "shader"]) {
    if (phases || kind === name) assert(find(name)?.draws > 0, `Missing ${name} draws`);
  }
  if (phases) {
    const batches = find("shell").order.filter(({ labels }) => labels.includes("host") && labels.includes("shape"));
    assert(batches.length, "No shared host and scene frame");
    if (find("shell").policy === "priority") {
      assert(batches.every(({ labels }) => labels.lastIndexOf("host") < labels.indexOf("shape")), "Host ran after scene");
    }
  }
}

async function sample(browser, server, spec, index) {
  const [kind, policy, inputKind, trace] = spec.split(":");
  assert(["assembly", "composition", "chart", "shape", "shader", "combined", "gather"].includes(kind));
  assert(["native", "fifo", "priority"].includes(policy));
  assert(["pointer", "keyboard", "touch"].includes(inputKind));
  assert(!trace || trace === "trace");
  if (!["combined", "gather"].includes(kind)) assert.equal(inputKind, "pointer", "Solo controls use pointer input");
  const page = await browser.newPage({ viewport, hasTouch: inputKind === "touch" });
  const cdp = await page.context().newCDPSession(page);
  const errors = [];
  const result = { kind, policy, inputKind, trace: Boolean(trace), errors };
  const prefix = path.join(output, String(index) + "-" + spec.replaceAll(":", "-"));
  page.on("pageerror", (error) => errors.push(error.message));
  let tracing = false;
  try {
    await page.addInitScript(installFrames, { policy });
    await mountFixture(page, server.origin, kind === "gather" ? "combined" : kind);
    result.initial = await page.evaluate(collect, false);
    if (trace) {
      await startCdpTrace(cdp);
      tracing = true;
    }
    await page.evaluate(collect, true);
    const start = await page.evaluate(() => performance.mark("d3-start").startTime);
    result.phases = await stimulate(page, kind, inputKind);
    const remaining = 1500 - (await page.evaluate(() => performance.now()) - start);
    if (remaining > 0) await page.waitForTimeout(remaining);
    result.duration = await page.evaluate(() => performance.mark("d3-end").startTime) - start;
    result.frames = await page.evaluate(collect, false);
    if (result.phases) {
      result.actions = await page.frame({ name: "assembly" }).evaluate(() => window.__d3Menu);
      assert.equal(result.actions.inputs.length, 2, "Missing Variant input");
      const main = page.frame({ name: "assembly" }).frameLocator(".docs-preview-stage iframe.docs-embed-frame");
      await main.locator('[data-slot="organism-assembly"][data-phase="usable"]').waitFor({ timeout: 6000 });
    }
    verifyActivity(result);
    assert.deepEqual(errors, []);
    result.passed = true;
  } catch (error) {
    result.failure = error.stack;
    throw error;
  } finally {
    try {
      if (tracing) fs.writeFileSync(prefix + ".trace.json.gz", gzipSync(JSON.stringify(await stopCdpTrace(cdp))));
    } finally {
      fs.writeFileSync(prefix + ".json", JSON.stringify(result, null, 2));
      await page.close();
    }
  }
}

const browser = await launchBrowser({
  args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
});
const server = await serveDir(root);
try {
  const wasm = ["assets", "embed/assets"].map(dir => {
    const files = fs.readdirSync(path.join(root, dir)).filter(f => f.endsWith(".wasm"));
    assert.equal(files.length, 1, `Expected a single Wasm file in ${dir}`);
    return createHash("sha256").update(fs.readFileSync(path.join(root, dir, files[0]))).digest("hex");
  });
  const gpu = await probeBrowserCapabilities(browser);
  fs.writeFileSync(path.join(output, "environment.json"), JSON.stringify({ root, wasm, viewport, gpu, browser: browser.version(), cases }, null, 2));
  assert(gpu.hardwareAccelerated, "Expected hardware rendering");
  for (const [index, spec] of cases.entries()) {
    await sample(browser, server, spec, index);
    console.log("pass", spec);
  }
} finally {
  await browser.close();
  await server.close();
}
