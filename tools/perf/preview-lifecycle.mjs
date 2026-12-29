// Development-only interaction checks against a root-served docs + embed build.
import assert from "node:assert/strict";

const A = "organism-composition", B = "organism-assembly";
const primary = ".docs-preview-stage iframe.docs-embed-frame";
const variant = "#studio-variant";
const assembly = '[data-slot="organism-assembly"]';
const profile = '[data-slot="organism-composition"][data-kind="profile"]';
const follow = profile + " button[data-assembly-part=primary][aria-pressed]";
const related = name => `.docs-related a[href$="/docs/${name}"]`;

export function checkVisit(name, state, expect, reduced) {
  assert.equal(state.title, `Ariadyne ${name} example`);
  assert.equal(state.variant, "Profile");
  assert.equal(state.phase, name === B ? (reduced ? "usable" : "scattered") : null);
  if (name === A) assert.equal(state.pressed, "false", "Follow must start off");
  else assert.equal(state.disabled, reduced, "Unexpected Assembly transport state");
  if (state.previous) {
    assert.equal(state.sameDocument, expect === "reuse", "Unexpected primary document lifetime");
    if (expect === "reuse") assert(state.sameNode, "Primary iframe replaced");
    assert(!state.oldConnected, "Previous demo still connected");
  }
}

export function checkMenu(before, now, open, settled) {
  assert.equal(now.phase, settled ? "usable" : "assembling", "Wrong phase during Variant input");
  assert(Math.abs(now.y - before.y) <= 2 && Math.abs(now.childY - before.childY) <= 2,
    "Variant changed scroll position");
  assert.equal(now.expanded, String(open));
  if (open) assert(now.hit && now.active, "Menu blocked or missing focus/highlight");
  else assert(now.returned, "Escape did not return focus to Variant");
}

async function exercise(page, { origin, touch, reduced, expect }) {
  const frame = page.locator(primary);
  const child = page.frameLocator(primary);
  const trigger = page.locator(variant);
  const activate = locator => touch ? locator.tap() : locator.click();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  // Withhold one real acknowledgement in the same window. The observer is
  // installed before Wasm so a delayed reply cannot win a listener race.
  if (expect === "reuse") await page.addInitScript(() => {
    if (window !== top) return;
    addEventListener("message", event => {
      if (window.discard && event.source === window.discard) {
        event.stopImmediatePropagation();
        return;
      }
      if (!event.isTrusted || !window.hold || event.source !== document.querySelector(".docs-preview-stage iframe")?.contentWindow) return;
      if (/^ariadyne-embed-(mounted|height):/.test(event.data)) {
        event.stopImmediatePropagation();
        if (event.data.startsWith("ariadyne-embed-mounted:")) window.reply = event;
      }
    }, true);
  });
  await page.goto(origin + "/docs/" + A);
  await page.evaluate(() => { window.previewVisits = []; });

  async function visit(name) {
    await page.waitForURL(origin + "/docs/" + name);
    await child.locator(name === B ? ".v-organism-assembly__transport button" : follow).waitFor();
    await child.locator(profile).waitFor();
    if (expect === "reuse") await page.waitForFunction(({primary, name}) => {
      const node = document.querySelector(primary);
      const stage = node?.contentDocument?.querySelector("#embed-stage");
      return node?.dataset.ready === "true" && node.dataset.recoveries === "0" &&
        stage?.dataset.name === name && stage.dataset.request === node.dataset.request;
    }, {primary, name});
    const state = await frame.evaluate((node, { assembly, profile, follow, variant }) => {
      const doc = node.contentDocument;
      const old = window.previewVisits.at(-1);
      const root = doc.querySelector(assembly) ?? doc.querySelector(profile);
      window.previewVisits.push({ node, doc, root, source: node.contentWindow });
      return {
        title: node.title, variant: document.querySelector(variant + ' [data-slot="select-value"]').textContent.trim(),
        phase: root.dataset.phase ?? null, pressed: doc.querySelector(follow)?.getAttribute("aria-pressed"),
        disabled: doc.querySelector(".v-organism-assembly__transport button")?.disabled,
        previous: !!old, sameNode: node === old?.node, sameDocument: doc === old?.doc,
        oldConnected: old?.root.isConnected && old.doc === doc,
      };
    }, { assembly, profile, follow, variant });
    checkVisit(name, state, expect, reduced);
    console.log(name, state.previous ? (state.sameDocument ? "reused" : "reloaded") : "cold");
  }

  async function edit() {
    await activate(child.locator(follow));
    await child.locator(follow + '[aria-pressed="true"]').waitFor();
  }

  await visit(A);
  await edit();
  await activate(page.locator('[aria-label^="Preview theme:"]'));
  await child.locator('html[data-mode="dark"]').waitFor();
  assert.equal(await child.locator(follow).getAttribute("aria-pressed"), "true");
  await activate(page.locator('[aria-label="Reset example"]'));
  await child.locator(follow + '[aria-pressed="false"]').waitFor();
  assert(await frame.evaluate(node => node.contentDocument === window.previewVisits[0].doc),
    "Reset restarted the preview");
  await trigger.focus();
  await page.keyboard.press("Shift+Tab");
  assert(!await trigger.evaluate(el => el.contains(document.activeElement)));
  await page.keyboard.press("Tab");
  assert(await trigger.evaluate(el => el.contains(document.activeElement)), "Tab skipped Variant");
  await page.keyboard.press("Enter");
  await activate(page.locator('[data-slot="select-item"]').filter({ hasText: /^Dock$/ }));
  await child.locator('[data-slot="organism-composition"][data-kind="dock"]').waitFor();
  await activate(page.locator('[aria-label="Reset example"]'));
  await child.locator(follow + '[aria-pressed="false"]').waitFor();
  assert.equal((await trigger.locator('[data-slot="select-value"]').textContent()).trim(), "Profile");
  await edit();
  await activate(page.locator(related(B)));
  await visit(B);

  // Position once before starting. Raw input avoids auto-scrolling or retrying a missed reopen.
  await trigger.evaluate(el => scrollBy({ top: el.getBoundingClientRect().top - 80, behavior: "instant" }));
  if (!reduced) {
    await activate(child.locator('[data-assembly-choice="profile"]'));
    await child.locator(assembly + '[data-phase="assembling"]').waitFor();
  }
  const sample = () => trigger.evaluate((el, { primary, assembly }) => {
    const doc = document.querySelector(primary).contentDocument;
    const menu = document.getElementById(el.getAttribute("aria-controls"));
    const hit = [...menu?.querySelectorAll('[data-slot="select-item"]') ?? []].some(item => {
      const r = item.getBoundingClientRect();
      return r.width && r.height && item.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
    });
    const r = el.getBoundingClientRect();
    return {
      x: r.x + r.width / 2, centerY: r.y + r.height / 2, y: scrollY, childY: doc.defaultView.scrollY,
      phase: doc.querySelector(assembly)?.dataset.phase, expanded: el.getAttribute("aria-expanded"),
      returned: el.contains(document.activeElement), hit,
      active: !!(menu?.contains(document.activeElement) || menu?.querySelector('[data-highlighted="true"]')),
    };
  }, { primary, assembly });
  const before = await sample();
  for (const keyboard of [false, false, true]) {
    if (keyboard) await page.keyboard.press("Enter");
    else if (touch) await page.touchscreen.tap(before.x, before.centerY);
    else await page.mouse.click(before.x, before.centerY);
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    checkMenu(before, await sample(), true, reduced);
    await page.keyboard.press("Escape");
    checkMenu(before, await sample(), false, reduced);
  }
  await activate(page.locator(related(A)));
  await visit(A);
  await edit();
  await page.goBack();
  await visit(B);
  // Repeat after the animation settles, then leave with Variant still open.
  if (!reduced) {
    await activate(child.locator('[data-assembly-choice="profile"]'));
    await child.locator(assembly + '[data-phase="assembling"]').waitFor();
    await child.locator(assembly + '[data-phase="usable"]').waitFor();
  }
  await trigger.evaluate(el => scrollBy({ top: el.getBoundingClientRect().top - 80, behavior: "instant" }));
  const settled = await sample();
  await activate(trigger);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  checkMenu(settled, await sample(), true, true);
  await page.goForward();
  await visit(A);
  assert.equal(await page.locator('[data-slot="select-content"]:visible').count(), 0);
  await edit();

  // Separate race probe. Follow both real hrefs without waiting for B's child to start.
  await page.locator(related(B)).evaluate(link => link.click());
  await page.waitForURL(origin + "/docs/" + B);
  await page.locator(related(A)).evaluate(link => link.click());
  await visit(A);
  await edit();

  if (expect === "reuse") {
    await page.evaluate(() => { window.hold = true; });
    await frame.evaluate(node => { window.oldId = node.dataset.request; });
    await page.locator(related(B)).evaluate(link => link.click());
    await page.waitForFunction(() => !!window.reply);
    await frame.evaluate(async node => {
      const dispatch = (data, source = node.contentWindow, origin = location.origin) =>
        dispatchEvent(new MessageEvent("message", { source, origin, data }));
      const id = node.dataset.request;
      if (id === window.oldId || window.reply.data.split(":")[1] !== id) throw Error("No new request");
      dispatch("ariadyne-embed-mounted:" + oldId + ":777");
      dispatch("ariadyne-embed-height:" + oldId + ":777");
      dispatch(window.reply.data, window);
      dispatch(window.reply.data, node.contentWindow, "https://wrong.invalid");
      dispatch("ariadyne-embed-height:" + id + ":601");
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      if (["777", "601"].includes(node.height) || node.dataset.ready !== "false")
        throw Error("Accepted stale, premature or wrong-source reply");
      window.hold = false;
      dispatch(window.reply.data);
    });
    await visit(B);
    await page.locator(related(A)).evaluate(link => link.click());
    await visit(A);
    await edit();
  }
  await frame.evaluate(async node => {
    const { source } = window.previewVisits[0];
    const initial = node.height;
    if (node.dataset.request) {
      const child = node.contentWindow;
      const current = node.dataset.request;
      const send = (id, source, origin) => child.dispatchEvent(new MessageEvent("message", {
        data: "ariadyne-embed-config:" + id + ":999:name=organism-assembly&variant=profile&mode=light",
        source, origin,
      }));
      send(1, window, location.origin);
      send(999, child, location.origin);
      send(999, window, "https://wrong.invalid");
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      if (child.document.querySelector("#embed-stage").dataset.request !== current)
        throw Error("Stale or foreign configuration replaced the live demo");
    }
    for (const data of ["ariadyne-embed-ready", "ariadyne-embed-height:777",
      "ariadyne-embed-height:1:777", "ariadyne-embed-mounted:1:777"]) {
      dispatchEvent(new MessageEvent("message", { source, origin: location.origin, data }));
    }
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    if (node.height !== initial || initial === "777") throw Error("Stale reply changed height");
  });
  assert.equal(await child.locator(follow).getAttribute("aria-pressed"), "true");

  if (expect === "reuse" && !touch && !reduced) {
    // Drop every reply from this window. Only a replacement can recover.
    await frame.evaluate(node => { window.discard = node.contentWindow; });
    await page.locator(related(B)).evaluate(link => link.click());
    await page.locator(primary + '[data-ready="true"][data-recoveries="1"]').waitFor();
    await child.locator(assembly + '[data-phase="scattered"]').waitFor();
    assert(await frame.evaluate(node => node.contentDocument !== window.previewVisits.at(-1).doc));
    await activate(child.locator(".v-organism-assembly__transport button"));
    await child.locator(assembly + '[data-phase="assembling"]').waitFor();
  }
  assert.deepEqual(errors, []);
}

if (import.meta.main) {
  const [directory, ...args] = process.argv.slice(2);
  assert(directory && !directory.startsWith("--") && args.every(arg => /^(--expect=(reload|reuse)|--touch|--reduced)$/.test(arg)),
    "Usage: node tools/perf/preview-lifecycle.mjs <directory> [--expect=reload|reuse] [--touch] [--reduced]");
  const touch = args.includes("--touch"), reduced = args.includes("--reduced");
  const expect = args.find(arg => arg.startsWith("--expect="))?.split("=")[1] ?? "reload";
  const { launchBrowser, serveDir } = await import("../browser.mjs");
  const site = await serveDir(directory);
  let browser;
  try {
    browser = await launchBrowser();
    const page = await browser.newPage({
      viewport: touch ? { width: 390, height: 844 } : { width: 1280, height: 900 },
      hasTouch: touch, isMobile: touch, reducedMotion: reduced ? "reduce" : "no-preference",
    });
    page.setDefaultTimeout(8000);
    await exercise(page, { origin: site.origin, touch, reduced, expect });
    console.log("Preview lifecycle passed", { expect, touch, reduced });
  } finally {
    await Promise.all([browser?.close(), site.close()]);
  }
}
