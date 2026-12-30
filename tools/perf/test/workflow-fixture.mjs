// Each docs workflow owns a browser and isolates its scenarios in fresh contexts.
import assert from "node:assert/strict";
import { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import axe from "axe-core";
import { launchBrowser, serveDir } from "../../browser.mjs";
import { requireOrSkipBundle, resolveDocsBundle } from "../bundle_provenance.mjs";
import { attachErrorCollectors, waitForDocsReady } from "../workloads/common.mjs";

const mirrorScript = fileURLToPath(new URL("../../mirror.sh", import.meta.url));

export function workflowFixture(id, ready) {
  const scope = `[data-testid="${id}"]`;
  let bundle, server, browser;

  before(async () => {
    bundle = resolveDocsBundle({ mirrorScript });
    if (!bundle) return;
    console.log(`[${id}] bundle=${bundle.dir} host=${bundle.hostWasmSha256} embed=${bundle.embedWasmSha256}`);
    server = await serveDir(bundle.dir);
    browser = await launchBrowser();
  });

  after(async () => {
    await browser?.close();
    await server?.close();
  });

  async function run(t, check, width = 1280) {
    if (requireOrSkipBundle(t, bundle)) return;
    const touch = width < 600;
    const context = await browser.newContext({
      viewport: { width, height: 844 }, hasTouch: touch, isMobile: touch,
      reducedMotion: touch ? "reduce" : "no-preference",
    });
    const errors = [];
    try {
      const page = await context.newPage();
      page.setDefaultTimeout(10000);
      attachErrorCollectors(page, t.name, errors);
      await show(page, touch);
      await check(page);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  }

  async function show(page, touch = false) {
    await page.goto(`${server.origin}/workflows`, { waitUntil: "domcontentloaded" });
    await waitForDocsReady(page, { expectedReadyEmbeds: 1 });
    const tab = page.getByTestId(`wf-tab-${id}`);
    if (touch) await tab.tap();
    else await tab.click();
    await page.locator(`${scope} ${ready}`).waitFor();
  }

  async function audit(page) {
    await page.addScriptTag({ content: axe.source });
    const result = await page.locator(scope).evaluate(async (el) => {
      const { violations, passes } = await window.axe.run(el, {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"] },
      });
      return {
        passes: passes.length,
        violations: violations.flatMap(({ id, nodes }) =>
          nodes.map(({ target, failureSummary }) => ({ id, target, failureSummary }))),
      };
    });
    assert.ok(result.passes > 0, `axe must evaluate the visible ${id} scope`);
    assert.deepEqual(result.violations, []);
  }

  async function checkTouchTargets(page, minCount) {
    const sizes = await page.locator(`${scope} button, ${scope} input:not([aria-hidden="true"])`).evaluateAll((nodes) =>
      nodes.map((el) => [el.offsetWidth, el.offsetHeight]));
    assert.ok(sizes.length >= minCount && sizes.every(([w, h]) => w >= 44 && h >= 44), JSON.stringify(sizes));
  }

  return { run, show, audit, checkTouchTargets, scope };
}
