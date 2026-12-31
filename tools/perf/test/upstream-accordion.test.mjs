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

test("menu, date, legend and assembly actions reach their expected states", async () => {
  const server = http.createServer((req, res) => res.end(`<!doctype html>
    <button id="sel-main" aria-expanded="false">Daily</button>
    <button id="open" aria-expanded="false">Note actions</button>
    <div class="v-chart-legend"><button aria-pressed="true">Notes</button></div>
    <button data-assembly-choice="profile" aria-pressed="true">Profile</button>
    <button data-assembly-choice="focus" aria-pressed="false">Focus</button>
    <div id="cal-main"><button data-date="2026-09-12" data-state="active">12</button>
      <button data-date="2026-09-13" data-state="inactive">13</button></div>
    <script>
      const legend = document.querySelector(".v-chart-legend button");
      legend.onclick = () => legend.setAttribute("aria-pressed", legend.getAttribute("aria-pressed") !== "true");
      const choices = document.querySelectorAll("[data-assembly-choice]");
      for (const b of choices) b.onclick = () => {
        for (const other of choices) other.setAttribute("aria-pressed", other === b);
      };
      for (const id of ["sel-main", "open"]) {
        const b = document.getElementById(id);
        b.onpointerdown = () => b.setAttribute("aria-expanded", "true");
        document.addEventListener("keydown", e => { if (e.key === "Escape") b.setAttribute("aria-expanded", "false"); });
      }
      for (const b of document.querySelectorAll("#cal-main button")) b.onclick = () => {
        for (const other of document.querySelectorAll("#cal-main button")) other.dataset.state = "inactive";
        b.dataset.state = "active";
      };
    </script>`));
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const browser = await launchBrowser();
  try {
    const url = `http://127.0.0.1:${server.address().port}`;
    for (const component of ["select", "dropdown-menu", "calendar", "bar-chart", "organism-assembly"]) {
      const rows = await measureVisit(browser, url, 3, component, { touch: component === "bar-chart" });
      assert.equal(rows.length, 3);
      assert(rows.every((row) => row.ok), JSON.stringify(rows));
    }
    await assert.rejects(measureVisit(browser, url, 1, "missing"), /unknown component/);
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }
});
