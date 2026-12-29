// Real Chromium actions. See firefox-switch.mjs for the matched synthetic timing probe.
import assert from "node:assert/strict";
import { launchBrowser, serveDir } from "../browser.mjs";
import { dispatchCheckedClick, installPerfObservers } from "./workloads/common.mjs";

const A = "organism-composition", B = "organism-assembly";
const primary = ".docs-preview-stage iframe.docs-embed-frame";
const controls = {
  [A]: { selector: '[data-slot="organism-composition"] button[data-assembly-part="primary"][aria-pressed]' },
  [B]: { selector: ".v-organism-assembly__transport button" },
  button: { containerSelector: ".docs-preview-stage", selector: "button", textIncludes: "Save changes" },
};

export function checkVisit(row, expect) {
  assert(row.host && Number.isFinite(row.shell) && row.shell >= 0 &&
    Number.isFinite(row.ready) && row.ready >= row.shell, "missing host or readiness");
  assert.equal(row.path, "/docs/" + row.to);
  assert.equal(row.name, row.to, "stale content");
  const inline = row.to === "button";
  assert.equal(row.count, inline ? 0 : 1);
  if (!inline) {
    assert.equal(row.starts, 1, "missing or repeated child Wasm startup");
    assert.equal(row.ack, true);
    assert.equal(row.recoveries, 0);
    const retained = row.kind === "switch" && expect === "reuse";
    if (retained) assert(Math.abs(row.scroll) <= 1, "route still scrolling at readiness");
    assert.equal(row.sameNode, retained, "wrong iframe lifetime");
    assert.equal(row.sameDoc, retained, "wrong child document lifetime");
  }
  assert.deepEqual([row.before, row.after], inline ? ["0", "1"] :
    row.to === A ? ["false", "true"] : ["scattered", "assembling"], "stale state or missed action");
}

export function summarizeRequests(log) {
  const wasm = log.filter(r => r.path.endsWith(".wasm"));
  return { wasm200: wasm.filter(r => r.status === 200).length,
    wasm304: wasm.filter(r => r.status === 304).length };
}

async function navigate(page, row) {
  const link = 'a[href$="/docs/' + row.to + '"]';
  let target = page.locator(".docs-related " + link);
  if (row.kind !== "switch") {
    target = page.locator("#docs-navigation " + link);
    if (!await target.isVisible()) {
      await page.locator("#docs-mobile-browse").click();
      target = page.locator(".docs-mobile-sidebar " + link);
    }
  }
  await target.evaluate(el => el.addEventListener("click", () => {
    window.switchStart = performance.now();
  }, { capture: true, once: true }));
  await target.click();
}

async function visit(page, row, expect) {
  const { to } = row;
  const shell = await page.waitForFunction(to =>
    document.querySelector('.docs-preview-stage [data-example="' + to + '"]') && performance.now(), to);
  const f = page.locator(primary);
  const inline = to === "button";
  if (!inline) await page.waitForFunction(({ primary, to, selector }) => {
    const el = document.querySelector(primary);
    const stage = el?.contentDocument?.querySelector("#embed-stage");
    return stage?.dataset.name === to && stage.querySelector(selector)?.offsetWidth &&
      el.dataset.ready !== "false";
  }, { primary, to, selector: controls[to].selector });
  const frame = inline ? page.mainFrame() : await (await f.elementHandle()).contentFrame();
  await frame.evaluate(() => document.fonts.ready);
  Object.assign(row, await page.evaluate(({ primary, shell, cold }) => {
    const node = document.querySelector(primary), doc = node?.contentDocument;
    const previous = window.previous;
    const start = cold ? 0 : window.switchStart;
    window.previous = { node, doc };
    return {
      shell: shell - start, ready: performance.now() - start, path: location.pathname, scroll: scrollY,
      host: cold || !!previous, count: document.querySelectorAll(primary).length,
      name: doc?.querySelector("#embed-stage")?.dataset.name ?? document.querySelector(".docs-preview-stage [data-example]")?.dataset.example,
      sameNode: !!node && node === previous?.node, sameDoc: !!doc && doc === previous?.doc,
      starts: node?.contentWindow.__perfWasm.instantiations.length,
      ack: cold && !node ? false : node?.dataset.ready === "true" &&
        doc.querySelector("#embed-stage").dataset.request === node.dataset.request,
      recoveries: Number(node?.dataset.recoveries ?? 0),
    };
  }, { primary, shell: await shell.jsonValue(), cold: row.kind === "cold" }));
  if (expect === "reload") row.ack = !await f.count() || await f.getAttribute("data-ready") === null;
  // The mobile drawer exits after route activation. Do not include its fade in readiness.
  await page.locator('[data-slot="motion-drawer-overlay"]').waitFor({ state: "hidden" });
  if (row.kind === "switch") {
    // Let the router reset the previous page's scroll before positioning the example.
    const reset = await page.waitForFunction(() => scrollY <= 1 && performance.now() - switchStart);
    row.top = await reset.jsonValue();
  }
  if (!inline) {
    await f.evaluate(async el => {
      el.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    });
  }
  const read = () => frame.evaluate(({to, selector}) => {
    if (to === "button") return document.querySelector('.docs-preview-stage [role="status"]')
      ?.textContent.match(/Activations:\s*(\d+)/)?.[1];
    const el = document.querySelector(selector);
    return el?.getAttribute("aria-pressed") ?? el?.closest("[data-phase]")?.dataset.phase;
  }, {to, selector: controls[to].selector});
  row.before = await read();
  const clicked = await dispatchCheckedClick(page, frame, controls[to]);
  assert(clicked.clicked, clicked.reason);
  if (to === B) await frame.waitForFunction(() => !!document.querySelector('[data-phase="assembling"]'), null, {timeout: 1500});
  else await frame.evaluate(() => new Promise(requestAnimationFrame));
  row.after = await read();
  checkVisit(row, expect);
}

if (import.meta.main) {
  const [dir, ...args] = process.argv.slice(2);
  const cycles = Number(args.find(a => a.startsWith("--cycles="))?.split("=")[1] ?? 2);
  const expect = args.find(a => a.startsWith("--expect="))?.split("=")[1];
  assert(dir && ["reload","reuse"].includes(expect) && Number.isSafeInteger(cycles) && cycles > 0 &&
    args.every(a => /^(--narrow|--cycles=\d+|--expect=(reload|reuse))$/.test(a)),
    "node tools/perf/route-switch.mjs DIR --expect=reload|reuse [--cycles=N] [--narrow]");
  const site = await serveDir(dir);
  const [base] = site.server.listeners("request");
  site.server.removeListener("request", base);
  const rows = [], requests = [], errors = [];
  site.server.on("request", (req, res) => {
    const { pathname: path, searchParams } = new URL(req.url, site.origin);
    // The immutable snapshot has one representation per URL for this run.
    res.setHeader("Cache-Control", "no-cache");
    res.setHeader("ETag", '"snapshot"');
    const hit = req.headers["if-none-match"] === '"snapshot"';
    const entry = { path, status: hit ? 304 : 200 };
    if (path === "/embed/") {
      entry.example = searchParams.get("name");
      entry.compact = searchParams.get("compact");
    }
    requests.push(entry);
    if (hit) res.writeHead(304).end();
    else base(req, res);
  });
  const browser = await launchBrowser();
  try {
    const narrow = args.includes("--narrow");
    const context = await browser.newContext({ viewport: narrow ? {width:390,height:844} : {width:1280,height:900} });
    await installPerfObservers(context);
    const page = await context.newPage();
    page.on("pageerror", e => errors.push(String(e)));
    page.on("requestfailed", req => errors.push(req.url() + " " + req.failure().errorText));
    page.setDefaultTimeout(6000);
    const routes = [A, ...Array(cycles).fill([B,A]).flat(), "button", A];
    for (const [i,to] of routes.entries()) {
      const kind = i === 0 ? "cold" : i <= cycles*2 ? "switch" : to === "button" ? "inline" : "return";
      const row = {kind, to};
      rows.push(row);
      // A fragment can stay :target after pushState clears the URL hash.
      // A component switch must still reset the guide before the first click.
      if (narrow && i === 2) {
        await page.evaluate(() => { location.hash = "related-heading"; });
        await page.waitForFunction(() => document.querySelector("#related-heading:target")
          ?.getBoundingClientRect().top < innerHeight);
      }
      const first = requests.length;
      if (!i) await page.goto(site.origin + "/docs/" + to, { waitUntil: "commit" });
      else await navigate(page, row);
      await visit(page, row, expect);
      const batch = requests.slice(first);
      Object.assign(row, summarizeRequests(batch));
      row.primaryLoads = batch.filter(r => r.compact === "false").length;
      if (kind === "switch") assert.equal(row.primaryLoads, expect === "reuse" ? 0 : 1);
      if (kind === "inline") assert.equal(row.primaryLoads, 0);
    }
    if (narrow && expect === "reuse") {
      // The initially hidden desktop index should mount on the first wider viewport.
      const index = page.locator("#docs-navigation .docs-index-content");
      await page.setViewportSize({ width: 900, height: 844 });
      assert.equal(await index.count(), 0);
      await page.setViewportSize({ width: 901, height: 844 });
      await index.locator('a[aria-current="page"][href$="/docs/' + A + '"]').waitFor();
      const section = index.locator(".docs-library-trigger").first();
      await section.click();
      assert.equal(await section.getAttribute("aria-expanded"), "false");
      for (const width of [390, 1280]) await page.setViewportSize({ width, height: 844 });
      await section.waitFor();
      assert.equal(await section.getAttribute("aria-expanded"), "false");
      assert(await page.evaluate(() => previous.doc === previous.node.contentDocument && previous.node.isConnected));
    }
    assert.deepEqual(errors, []);
  } catch (e) {
    errors.push(String(e));
    process.exitCode = 1;
  } finally {
    console.log(JSON.stringify({ rows, requests, errors }));
    await browser.close();
    await site.close();
  }
}
