// Replay the ten C2 retained-hover states against an explicit release gallery.
// Each pointer mode uses a fresh page. Touch cancellation must reach the same
// trigger before activation. The mouse check runs the original parity action.
import fs from "node:fs";
import { launchBrowser, serveDir } from "../browser.mjs";
import states from "../parity/states.mjs";

const cases = [
  ["multi-select", "open", "#ms-main"],
  ["multi-select", "search", "#ms-main"],
  ["organism-composition", "scatter", "#toggle-assembled"],
  ["organism-composition", "follow", '[data-assembly-part="primary"]'],
  ["organism-composition", "profile-composer", '[data-assembly-part="secondary"]'],
];

async function check(browser, origin, row) {
  const { name, mode, state, selector, touch } = row;
  const context = await browser.newContext({
    viewport: { width: 1280, height: 900 }, reducedMotion: "reduce", hasTouch: touch,
  });
  try {
    const page = await context.newPage();
    page.on("pageerror", (error) => row.errors.push(error.message));
    await page.goto(`${origin}/?only=${name}&mode=${mode}`);
    const target = page.locator(selector).first();
    await target.waitFor({ state: "visible", timeout: 15000 });
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
    await target.scrollIntoViewIfNeeded();
    await target.evaluate((el) => {
      const host = el.closest("button.v-morph-host") ?? el.querySelector("button.v-morph-host");
      if (!host) throw new Error("Missing morph button");
      const events = [];
      for (const type of ["pointerenter", "pointerdown", "pointerleave", "pointercancel", "click"]) {
        host.addEventListener(type, (e) => {
          if (e.isTrusted) events.push([type, e.pointerType, e.pointerId]);
        });
      }
      window.readHover = () => ({
        connected: host.isConnected,
        hovered: host.hasAttribute("data-hover"),
        cssHover: host.matches(":hover"),
        events: [...events],
      });
    });
    const read = () => page.evaluate(() => window.readHover());
    row.start = await read();
    if (touch) {
      const cdp = await context.newCDPSession(page);
      const { x, y, width, height } = await target.boundingBox();
      await cdp.send("Input.dispatchTouchEvent", {
        type: "touchStart", touchPoints: [{ x: x + width / 2, y: y + height / 2 }],
      });
      row.active = await read();
      await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    } else {
      await states[name].find((s) => s.name === state).run(page);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      row.active = await read();
      await page.mouse.move(1278, 2);
    }
    await page.waitForFunction(() => window.readHover().events.some(([event]) => event === "pointerleave"),
      undefined, { timeout: 2000 });
    row.end = await read();
    const { events } = row.end;
    const kind = touch ? "touch" : "mouse";
    const down = events.find(([type, input]) => type === "pointerdown" && input === kind);
    const sequence = events.filter(([, input, id]) => input === kind && id === down?.[2]).map(([event]) => event);
    const action = touch
      ? row.active.hovered && sequence.includes("pointercancel") && !sequence.includes("click")
      : sequence.includes("click") && row.active.hovered === row.active.cssHover;
    return action && !row.start.hovered && row.active.connected && row.end.connected &&
      sequence.indexOf("pointerenter") >= 0 && sequence.indexOf("pointerenter") < sequence.indexOf("pointerdown") &&
      sequence.lastIndexOf("pointerleave") > sequence.indexOf("pointerdown") && !row.end.hovered && !row.end.cssHover;
  } finally {
    await context.close();
  }
}

const [, , dir, output] = process.argv;
if (!dir || !output) throw new Error("Usage: node tools/c2-morph/hover.mjs <gallery-dir> <new-output.json>");
const server = await serveDir(dir);
const browser = await launchBrowser();
const results = [];
try {
  for (const [name, state, selector] of cases) {
    for (const mode of ["light", "dark"]) {
      for (const touch of [false, true]) {
        const row = { name, mode, state, selector, touch, errors: [], passed: false };
        results.push(row);
        try {
          row.passed = await check(browser, server.origin, row) && !row.errors.length;
        } catch (error) {
          row.errors.push(error.message);
        }
        if (!row.passed) process.exitCode = 1;
      }
    }
  }
  fs.writeFileSync(output, JSON.stringify({ dir, results }, null, 2), { flag: "wx" });
  console.log(`${results.filter((r) => r.passed).length}/${results.length} hover checks passed`);
} finally {
  await browser.close();
  await server.close();
}
