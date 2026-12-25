// just parity <name>...: render a specimen with upstream's React and with our gallery, then compare
// structure, attributes, boxes, every computed style and pixels, in light and dark at 390px and 1280px.
// Flags: --skip-build, --state=<name>. Failing screenshots land in target/parity/<name>/.
import { execFile, execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { promisify } from "node:util";
import pixelmatch from "pixelmatch";
import { chromium } from "playwright-core";
import { PNG } from "pngjs";
import { buildUpstream, out } from "./build.mjs";
import { fakeClock } from "./clock.mjs";
import { compare } from "./compare.mjs";
import { snapshot } from "./snapshot.mjs";
import states from "./states.mjs";

const root = path.resolve(import.meta.dirname, "../..");
const gallery = path.join(root, "target/dx/gallery/debug/web/public");
const flags = Object.fromEntries(process.argv.slice(2).filter((a) => a.startsWith("--")).map((a) => a.slice(2).split("=")));
const names = process.argv.slice(2).filter((a) => !a.startsWith("--"));
if (!names.length) throw new Error("usage: just parity <component>...");
for (const name of names) {
  if (!fs.existsSync(path.join(import.meta.dirname, `specimens/${name}.tsx`))) throw new Error(`write tools/parity/specimens/${name}.tsx first`);
}

if (!("skip-build" in flags)) {
  const dx = promisify(execFile)("dx", ["build", "--package", "gallery", "--web"], { cwd: root, maxBuffer: 1 << 26 });
  const built = await Promise.allSettled([buildUpstream(), dx]);
  // dx prints compiler errors on stdout; a failed build must never fall back to the previous one.
  for (const b of built) if (b.status === "rejected") throw new Error(b.reason.stdout || b.reason.message);
}

const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".woff2": "font/woff2" };
// The empty div stands for the one dx adds, because a morphing outline is seeded by its place in the page.
const page = `<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="/upstream.css"></head><body><div></div><div id="main"></div><script type="module" src="/js/upstream.js"></script></body></html>`;
const server = http.createServer((req, res) => {
  const { pathname } = new URL(req.url, "http://localhost");
  if (pathname === "/upstream") return res.writeHead(200, { "content-type": "text/html" }).end(page);
  const file = [out, gallery].map((d) => path.join(d, pathname === "/" ? "index.html" : pathname)).find((f) => fs.existsSync(f));
  if (!file) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const chromiumPath = process.env.CHROMIUM ?? execFileSync("which", ["chromium"], { encoding: "utf8" }).trim();
// Redraw whole tiles: patched ones keep edges from earlier frames of an animation.
const browser = await chromium.launch({ executablePath: chromiumPath, args: ["--disable-partial-raster"] });

/** Every frame of one side: a DOM snapshot and a screenshot per sampled time. */
async function render(side, name, mode, width, state) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, reducedMotion: state.at ? "no-preference" : "reduce" });
  try {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("console", (m) => m.type() === "error" && !/_dioxus|WebSocket|Failed to load resource/.test(m.text()) && errors.push(m.text().split("\n\nStack:")[0]));
    // Google Fonts in the dx template is unrelated to the library and would need the network.
    await page.route((url) => url.origin !== origin, (route) => route.abort());
    page.on("response", (r) => r.status() >= 400 && !r.url().endsWith("/favicon.ico") && errors.push(`${r.status()} ${r.url()}`));
    await page.addInitScript(() => {
      const seed = () => (document.documentElement.dataset.seed = "42");
      if (document.documentElement) seed();
      else new MutationObserver((_, observer) => (seed(), observer.disconnect())).observe(document, { childList: true });
    });
    if (state.at) {
      await page.addInitScript(fakeClock);
      // Transitions would otherwise run on real time until the fake clock first sees them.
      const devtools = await context.newCDPSession(page);
      await devtools.send("Animation.enable");
      await devtools.send("Animation.setPlaybackRate", { playbackRate: 0 });
    }
    await page.goto(`${origin}/${side === "upstream" ? "upstream" : ""}?only=${name}&mode=${mode}`);
    const rendered = () => page.evaluate(
      (id) => document.getElementById(id)?.childElementCount && [...document.querySelectorAll("link[rel=stylesheet]")].every((l) => l.sheet),
      name,
    );
    for (const deadline = Date.now() + 15000; !(await rendered()); await page.waitForTimeout(30)) {
      if (Date.now() > deadline) throw new Error(`${side} never rendered: ${errors.join("\n") || "no error reported"}`);
      if (state.at) await page.evaluate(() => window.__advance(0));
    }
    await page.evaluate(() => Promise.all(["DM Sans", "Bricolage Grotesque"].map((f) => document.fonts.load(`400 16px "${f}"`))).then(() => document.fonts.ready));
    await page.mouse.move(0, 0);
    // Observers and both frameworks run on real time.
    const settle = () => page.waitForTimeout(80);
    await settle();
    const advance = (ms) => page.evaluate((ms) => window.__advance(ms), ms);
    // Fonts may arrive after the first render. Let what measured without them finish adjusting.
    if (state.at) await advance(960);
    await state.run?.(page, advance);
    await settle();
    const frames = [];
    let now = 0;
    for (const at of state.at ?? [null]) {
      if (at === null) await page.evaluate(() => document.getAnimations().forEach((a) => a.effect.getComputedTiming().endTime !== Infinity && a.finish()));
      else {
        await advance(at - now);
        now = at;
      }
      if (at === null) await settle();
      const dom = await page.evaluate(snapshot, name);
      // Chromium antialiases an element in its own layer differently, and a Web Animation gives it one.
      const style = at === null ? "" : '[style*="opacity"] { will-change: opacity !important }';
      frames.push({ at, dom, png: await page.screenshot({ fullPage: true, animations: "allow", style }) });
    }
    if (errors.length) throw new Error(`${side}: ${[...new Set(errors)].join("\n")}`);
    return frames;
  } finally {
    await context.close();
  }
}

function pixels(a, b) {
  const [x, y] = [PNG.sync.read(a), PNG.sync.read(b)];
  if (x.width !== y.width || x.height !== y.height) return { count: Infinity, size: `${x.width}x${x.height} upstream, ${y.width}x${y.height} here` };
  const diff = new PNG({ width: x.width, height: x.height });
  const count = pixelmatch(x.data, y.data, diff.data, x.width, x.height, { threshold: 0.1, includeAA: true });
  return { count, png: PNG.sync.write(diff) };
}

const jobs = [];
for (const name of names) {
  fs.rmSync(path.join(out, name), { recursive: true, force: true });
  const all = [{ name: "rest" }, ...(states[name] ?? [])].filter((s) => !flags.state || s.name === flags.state);
  for (const state of all) for (const mode of ["light", "dark"]) for (const width of [390, 1280]) jobs.push({ name, state, mode, width });
}
let failed = 0;
const seen = new Set();
async function worker() {
  for (let job; (job = jobs.shift()); ) {
    const { name, state, mode, width } = job;
    const label = `${name} ${state.name} ${mode} ${width}`;
    try {
      const [theirs, ours] = await Promise.all(["upstream", "gallery"].map((side) => render(side, name, mode, width, state)));
      theirs.forEach((frame, i) => {
        const differences = compare(frame.dom, ours[i].dom);
        const delta = pixels(frame.png, ours[i].png);
        const title = frame.at === null ? label : `${label} @${frame.at}ms`;
        const ok = !differences.length && delta.count === 0;
        console.log(`${ok ? "pass" : "FAIL"} ${title}: ${frame.dom.length} elements, ${differences.length} differences, ${delta.size ?? `${delta.count} pixels`}`);
        if (ok) return;
        failed++;
        // The same mistake shows in every theme and width; print each line once.
        const fresh = differences.filter((line) => !seen.has(`${name} ${line}`));
        for (const line of fresh.slice(0, 40)) console.log(`     ${line}`);
        if (fresh.length > 40) console.log(`     ... ${fresh.length - 40} more`);
        for (const line of fresh) seen.add(`${name} ${line}`);
        const base = path.join(out, name, `${state.name}-${mode}-${width}${frame.at === null ? "" : `-${frame.at}`}`);
        fs.mkdirSync(path.dirname(base), { recursive: true });
        for (const [side, png] of [["upstream", frame.png], ["gallery", ours[i].png], ["diff", delta.png]]) if (png) fs.writeFileSync(`${base}-${side}.png`, png);
      });
    } catch (error) {
      failed++;
      console.log(`FAIL ${label}: ${error.message}`);
    }
  }
}
await Promise.all(Array.from({ length: 6 }, worker));
await browser.close();
server.close();
if (failed) console.log(`${failed} comparisons failed; screenshots in target/parity/`);
process.exit(failed ? 1 : 0);
