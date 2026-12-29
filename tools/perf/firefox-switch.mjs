// Run with xvfb-run -a node tools/perf/firefox-switch.mjs DIR reload|reuse [cycles] [width] [firefox|chromium] [--footer].
// Match the original Firefox route check in both engines. Synthetic clicks only.
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { launchBrowser, serveDir } from "../browser.mjs";

async function probe({ cycles, width, reuse, footer }) {
  const tick = () => new Promise(requestAnimationFrame);
  const now = () => Math.round(performance.now());
  async function until(test, label) {
    const start = now();
    while (!test()) {
      if (now() - start > 8000) throw Error("timeout " + label);
      await tick();
    }
  }
  const comp = "organism-composition", asm = "organism-assembly";
  const rows = [];
  const result = { ua: navigator.userAgent, width, footer, rows };
  try {
    const host = document.createElement("iframe");
    host.width = width;
    host.height = 844;
    host.src = "/docs/" + comp;
    const frame = () => host.contentDocument?.querySelector(".docs-preview-stage iframe");
    const button = name => frame()?.contentDocument
      ?.querySelector('#embed-stage[data-name="' + name + '"][data-variant="profile"]')
      ?.querySelector(name === asm ? ".v-organism-assembly__transport button"
        : '[data-slot="organism-composition"] button[data-assembly-part=primary][aria-pressed]');
    let doc;
    for (let i = 0; i <= cycles * 2; i++) {
      const to = i % 2 ? asm : comp;
      const row = { i, to };
      rows.push(row);
      const before = frame(), previous = before?.contentDocument;
      const link = doc?.querySelector('main a[href="/docs/' + to + '"]');
      if (i && !link?.getBoundingClientRect().width) throw Error("missing related link");
      if (i && footer) {
        link.scrollIntoView({ block: "center", behavior: "instant" });
        await tick();
        await tick();
        row.fromY = host.contentWindow.scrollY;
        const r = link.getBoundingClientRect();
        if (!link.contains(doc.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)))
          throw Error("blocked related link");
      }
      const t = now();
      if (i) link.click();
      else document.body.append(host);
      await until(() => host.contentDocument?.querySelector('.docs-preview-stage [data-example="' + to + '"]'), "shell");
      row.shell = now() - t;
      doc ??= host.contentDocument;
      if (host.contentDocument !== doc || doc.location.pathname !== "/docs/" + to) throw Error("host changed");
      await until(() => button(to), "example");
      row.demo = now() - t;
      const el = button(to), f = frame();
      await el.ownerDocument.fonts.ready;
      await tick();
      await tick();
      row.ms = now() - t;
      row.sameFrame = before === f;
      row.sameDoc = previous === f.contentDocument;
      row.height = f.height;
      row.scroll = host.contentWindow.scrollY;
      if (reuse && (f.dataset.ready !== "true" || f.dataset.recoveries !== "0" ||
          f.dataset.request !== f.contentDocument.querySelector("#embed-stage").dataset.request))
        throw Error("missing current acknowledgement or unexpected fallback");
      if (i && footer) {
        await until(() => host.contentWindow.scrollY <= 1, "route scroll reset");
        row.readyAndTop = now() - t;
      }
      if (i && (row.sameFrame !== reuse || row.sameDoc !== reuse)) throw Error("wrong lifetime");
      if (!el.isConnected || !el.getBoundingClientRect().width || el.disabled || !f.title.includes(to))
        throw Error("stale control");
      const state = () => to === comp ? el.getAttribute("aria-pressed") : el.closest("[data-phase]")?.dataset.phase;
      if (state() !== (to === comp ? "false" : "scattered")) throw Error("state leak " + state());
      // The control starts below the fold on narrow layouts. Keep positioning outside timing.
      f.scrollIntoView({ block: "center", behavior: "instant" });
      await tick();
      const { x, y, width: w, height: h } = el.getBoundingClientRect();
      const a = x + w / 2, b = y + h / 2, box = f.getBoundingClientRect();
      if (!el.contains(el.ownerDocument.elementFromPoint(a,b)) ||
          doc.elementFromPoint(box.x+a, box.y+b) !== f) throw Error("blocked target");
      const top = host.contentWindow.scrollY;
      el.click();
      await until(() => state() === (to === comp ? "true" : "assembling"), "action");
      row.action = state();
      await new Promise(resolve => setTimeout(resolve, 320));
      row.jump = host.contentWindow.scrollY - top;
      if (Math.abs(row.jump) > 1) throw Error("unexpected scroll");
    }
  } catch (e) {
    result.error = String(e);
  }
  await fetch("/__report", { method: "POST", body: JSON.stringify(result) });
}

const [dir, mode, count = "2", viewport = "390", engine = "firefox", flag] = process.argv.slice(2);
const options = { cycles: Number(count), width: Number(viewport), reuse: mode === "reuse", footer: flag === "--footer" };
if ((flag && !options.footer) || !["reuse", "reload"].includes(mode) || !["firefox", "chromium"].includes(engine) ||
    !Number.isInteger(options.cycles) || !(options.cycles > 0) || !(options.width > 0))
  throw Error("expected DIR reload|reuse [cycles] [width] [firefox|chromium] [--footer]");
const { origin, server, close } = await serveDir(dir);
const [base] = server.listeners("request");
server.removeListener("request", base);
const done = Promise.withResolvers();
const requests = [];
server.on("request", (req, res) => {
  if (req.headers.host !== new URL(origin).host) return res.writeHead(403).end();
  if (req.url === "/__probe") {
    return res.writeHead(200, { "content-type": "text/html" }).end(
      '<!doctype html><style>body{margin:0}iframe{border:0}</style><body><script>(' +
      probe.toString() + ")(" + JSON.stringify(options) + ")</script>");
  }
  if (req.url === "/__report" && req.method === "POST" && req.headers.origin === origin) {
    let body = "";
    req.on("data", chunk => { if (body.length < 100000) body += chunk; });
    req.on("end", () => { res.writeHead(204).end(); done.resolve(body); });
    return;
  }
  requests.push(req.url);
  res.setHeader("Cache-Control", req.url.includes("/assets/") ? "public,max-age=3600" : "no-store");
  base(req, res);
});
const home = mkdtempSync(join(tmpdir(), "ariadyne-gecko-"));
let ff, exited, browser;
try {
  const url = origin + "/__probe";
  if (engine === "firefox") {
    ff = spawn(process.env.FIREFOX || "firefox", ["--no-remote", "--new-instance", "--profile", home, url], {
      env: { ...process.env, HOME: home, XDG_CONFIG_HOME: home, XDG_CACHE_HOME: home, XDG_DATA_HOME: home },
      stdio: "ignore",
    });
    exited = once(ff, "exit");
    exited.then(() => done.reject(Error("Firefox exited")), done.reject);
  } else {
    browser = await launchBrowser();
    const page = await browser.newPage({ viewport: { width: options.width, height: 844 } });
    await page.goto(url);
  }
  const result = JSON.parse(await Promise.race([done.promise,
    delay(20000 + 4000 * options.cycles, null, { ref: false }).then(() => { throw Error("probe timeout"); })]));
  console.log(JSON.stringify({ ...result, requests }));
  if (result.error || result.rows.length !== options.cycles * 2 + 1) process.exitCode = 1;
} finally {
  if (ff?.pid) {
    ff.kill("SIGTERM");
    await Promise.race([exited, delay(3000, null, { ref: false })]);
    if (ff.exitCode === null && ff.signalCode === null) ff.kill("SIGKILL");
    await exited;
  }
  await browser?.close();
  await close();
  rmSync(home, { recursive: true, force: true });
}
