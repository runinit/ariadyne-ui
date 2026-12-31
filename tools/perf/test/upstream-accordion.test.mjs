import assert from "node:assert/strict";
import http from "node:http";
import { test } from "node:test";
import { launchBrowser } from "../../browser.mjs";
import { measureVisit, summarize } from "../upstream-accordion.mjs";

test("summary excludes failed samples and retains missing actions", () => {
  const s = summarize([[{ ok: true, ms: 10, mutationMs: 2 }, { ok: true, ms: 20, mutationMs: 4 }, { ok: false, ms: null }]], 20);
  assert.deepEqual([s.planned, s.notAttempted, s.attempted, s.succeeded, s.missed], [20, 17, 3, 2, 1]);
  assert.equal(s.firstUse.mutation.medianMs, 2);
  assert.equal(s.warm.mutation.medianMs, 4);
  assert.equal(s.warm.twoFrames.p95Ms, 20);
});

test("actual pointer clicks must change accordion state", async () => {
  const server = http.createServer((req, res) => res.end(`<!doctype html><div id="acc-faq-two"><button data-slot="accordion-trigger" aria-expanded="false">Second question</button></div><script>const b=document.querySelector('button'); b.onclick=()=>b.setAttribute('aria-expanded',b.getAttribute('aria-expanded')==='true'?'false':'true');</script>`));
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const browser = await launchBrowser();
  try {
    const rows = await measureVisit(browser, `http://127.0.0.1:${server.address().port}`, 3);
    assert.deepEqual(rows.map((row) => row.state), ["true", "false", "true"]);
    assert(rows.every((row) => row.ok && Number.isFinite(row.ms) && Number.isFinite(row.mutationMs) && row.ms >= row.mutationMs));
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }
});
