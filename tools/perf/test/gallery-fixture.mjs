// Keep the gallery suite independent of docs bundle discovery.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { resolveGalleryBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors } from "../workloads/common.mjs";

const REPO_ROOT = fileURLToPath(new URL("../../../", import.meta.url));
const MIRROR_SCRIPT = fileURLToPath(new URL("../../mirror.sh", import.meta.url));

export function resolveRequiredGalleryBundle({
  env = process.env, repoRoot = REPO_ROOT, mirrorScript = MIRROR_SCRIPT,
} = {}) {
  assert.ok(env.GALLERY_PUBLIC_DIR?.trim(), "Set GALLERY_PUBLIC_DIR to the built gallery");
  return resolveGalleryBundle({ env, repoRoot, mirrorScript });
}

let browser, server;
let hooksRegistered = false;
function ensureHooks() {
  if (hooksRegistered) return;
  hooksRegistered = true;
  before(async () => {
    const bundle = resolveRequiredGalleryBundle();
    const { launchBrowser, serveDir } = await import("../../browser.mjs");
    server = await serveDir(bundle.dir);
    browser = await launchBrowser();
  });
  after(() => Promise.all([browser?.close(), server?.close()]));
}

export function gallery(name, check, scenario = name) {
  ensureHooks();
  test(scenario, async (t) => {
    const page = await browser.newPage({ reducedMotion: "reduce" });
    const errors = [];
    t.after(async () => {
      await page.close();
      assert.deepEqual(errors, []);
    });
    page.setDefaultTimeout(6000);
    attachErrorCollectors(page, scenario, errors);
    await page.goto(`${server.origin}/?only=${name}`);
    await check(page);
  });
}
