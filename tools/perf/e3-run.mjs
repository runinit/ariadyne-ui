// Two independent passes. Never charge the pose audit to the read-cost measurement.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser, serveDir } from "../browser.mjs";
import { resolveDocsBundle } from "./bundle_provenance.mjs";
import { mountFixture, viewport } from "./d3-fixture.mjs";
import { installPose, summarizePose } from "./e3-pose.mjs";
import { getMainEmbedFrame } from "./workloads/common.mjs";

const [dir, output, mode] = process.argv.slice(2);
assert(output && dir && ["pose", "cost"].includes(mode), "Expected <docs-dir> <fresh-output> pose|cost");
const bundle = resolveDocsBundle({ env: { ...process.env, DOCS_PUBLIC_DIR: dir, DOCS_REQUIRED: "1" } });
fs.mkdirSync(output);
const server = await serveDir(bundle.dir);
const browser = await launchBrowser({
  args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
});
const report = { bundle, mode, viewport, browser: browser.version(), events: [], errors: [] };
let main;
try {
  const page = await browser.newPage({ viewport });
  page.on("pageerror", error => report.errors.push(error.message));
  const cost = mode === "cost" ? await import("./e3-cost.mjs") : null;
  await page.addInitScript(cost ? cost.installCost : installPose);
  await mountFixture(page, server.origin, "assembly");
  main = await getMainEmbedFrame(page.frame({ name: "assembly" }));
  const root = main.locator('[data-slot="organism-assembly"]');
  const phase = name => main.locator(`[data-slot="organism-assembly"][data-phase="${name}"]`)
    .waitFor({ timeout: 6500 });
  const record = async action => report.events.push({ action, ...await root.evaluate(el => ({
    at: performance.now(), phase: el.dataset.phase,
    parts: [...el.querySelectorAll("[data-assembly-part]")].map(part => part.dataset.assemblyPart),
  })) });
  const replay = async () => {
    await root.locator('button[aria-label="Replay assembly"]').click({ timeout: 4000 });
    await phase("scattered");
    await record("replay");
    await phase("assembling");
    await record("gather");
  };
  await main.evaluate(() => (window.__e3Pose ?? window.__e3Cost).length = 0);
  await record("ready");
  await replay();
  if (cost) {
    await phase("usable");
    await record("settled");
  } else {
    await page.waitForTimeout(245);
    await page.locator('iframe[name="assembly"]').evaluate(el => el.style.width = "1140px");
    await record("resize");
    await phase("usable");
    await record("settled after resize");
    await replay();
    await page.waitForTimeout(180);
    await record("interrupt");
    assert.equal(report.events.at(-1).phase, "assembling");
    await replay();
    await phase("usable");
    await record("settled");
    // Use application-owned replacement. No private framework nodes are edited.
    await record("switch");
    const other = root.locator('[data-assembly-choice]:not([data-assembly-choice="profile"])').first();
    await other.click({ timeout: 3500 });
    await phase("usable");
    await record("changed composition");
    await root.locator('[data-assembly-choice="profile"]').click({ timeout: 3500 });
    await phase("usable");
    await record("returned to profile");
    await replay();
    await phase("usable");
    await record("settled again");
  }
  report.rows = await main.evaluate(() => window.__e3Pose ?? window.__e3Cost);
  if (cost) {
    report.summary = cost.summarizeCost(report.rows);
    report.getters = await main.evaluate(cost.sampleGetters);
  } else {
    report.summary = summarizePose(report.rows);
    report.gathering = summarizePose(report.rows.filter(row => row.phase === "assembling"));
    const at = action => report.events.find(e => e.action === action).at;
    const gathering = report.rows.filter(row => row.phase === "assembling");
    const segment = (from, to = Infinity) => summarizePose(gathering.filter(row =>
      row.drawTime >= from && row.drawTime < to));
    report.segments = {
      resize: segment(at("resize"), at("settled after resize")),
      interrupted: segment(at("interrupt"), at("settled")),
      switch: segment(at("switch"), at("returned to profile")),
      ordinary: segment(at("returned to profile")),
    };
    report.sizes = [...new Set(report.rows.map(row => row.size.join("x")))];
    assert(report.summary.replacements > 0, "No part identities changed");
    assert(report.rows.some(row => row.parts.some(p => p.read[4] !== null && p.read[4] !== 0)),
      "No rotating part was observed");
    assert(report.sizes.length > 1, "Canvas did not resize");
  }
  await page.locator('iframe[name="assembly"]').evaluate(el => el.remove());
  await page.waitForFunction(() => window.frames.length === 0, null, { timeout: 3000 });
  report.remainingFrames = page.frames().length;
  assert.equal(report.remainingFrames, 1);
  assert.deepEqual(report.errors, []);
  console.log(JSON.stringify({ summary: report.summary, gathering: report.gathering, sizes: report.sizes }));
} catch (error) {
  report.failure = error.stack;
  if (main) report.rows ??= await main.evaluate(() => window.__e3Pose ?? window.__e3Cost).catch(() => null);
  throw error;
} finally {
  fs.writeFileSync(path.join(output, mode + ".json"), JSON.stringify(report, null, 2));
  await browser.close();
  await server.close();
}
