import assert from "node:assert/strict";
import test from "node:test";
import { launchBrowser } from "../../browser.mjs";
import { installFrames } from "../d3-frames.mjs";

test("D3 coordinates only the requested frame and honours cancellation and child clocks", async () => {
  const browser = await launchBrowser();
  try {
    for (const policy of ["fifo", "priority"]) {
      const page = await browser.newPage();
      await page.addInitScript(installFrames, { policy });
      await page.route("http://localhost/d3", route => route.fulfill({
        contentType: "text/html",
        body: '<iframe name="shape" srcdoc="scene"></iframe><iframe name="assembly" srcdoc="host"></iframe>',
      }));
      await page.goto("http://localhost/d3");
      const results = await page.evaluate(() => new Promise(resolve => {
        const { shape, assembly } = window.frames;
        const calls = [];
        const record = (win, label, t) => calls.push([label, t + win.performance.timeOrigin]);
        shape.requestAnimationFrame(t => record(shape, "shape", t));
        assembly.requestAnimationFrame(t => {
          record(assembly, "host", t);
          assembly.cancelAnimationFrame(cancelled);
          assembly.requestAnimationFrame(next => {
            record(assembly, "next", next);
            resolve(calls);
          });
        });
        const cancelled = assembly.requestAnimationFrame(t => record(assembly, "cancelled", t));
        assembly.requestAnimationFrame(t => record(assembly, "second", t));
      }));
      assert.deepEqual(results.map(([name]) => name), policy === "priority"
        ? ["host", "second", "shape", "next"]
        : ["shape", "host", "second", "next"]);
      assert(Math.abs(results[0][1] - results[2][1]) < 0.5);
      assert(results[3][1] > results[2][1]);
      await page.close();
    }
  } finally {
    await browser.close();
  }
});
