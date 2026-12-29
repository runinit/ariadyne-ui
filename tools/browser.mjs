// Shared Chromium launcher and static file server for ad-hoc browser checks.
// Loads playwright-core from tools/node_modules and uses system chromium,
// matching tools/parity/run.mjs.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("./node_modules/playwright-core");

const MIME_TYPES = {
  ".css": "text/css; charset=utf-8",
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
};

/** Resolve the system Chromium/Chrome binary path (override with CHROMIUM env var). */
export function resolveChromiumPath() {
  if (process.env.CHROMIUM) return process.env.CHROMIUM;
  for (const bin of ["chromium", "chromium-browser", "google-chrome", "google-chrome-stable"]) {
    try {
      const found = execFileSync("which", [bin], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
      if (found) return found;
    } catch {
      // Try next candidate.
    }
  }
  throw new Error("No Chromium/Chrome binary found on PATH; set CHROMIUM=/path/to/chromium");
}

/** Launch headless Chromium with partial-raster disabled for deterministic frames. */
export async function launchBrowser(options = {}) {
  const { args = [], ...rest } = options;
  return chromium.launch({
    executablePath: resolveChromiumPath(),
    args: ["--disable-partial-raster", ...args],
    ...rest,
  });
}

/** Serve a built directory on 127.0.0.1 with clean shutdown helper. */
export async function serveDir(dir) {
  const root = path.resolve(dir);
  const server = http.createServer((req, res) => {
    const pathname = new URL(req.url, "http://127.0.0.1").pathname;
    const rel = pathname === "/" ? "index.html" : pathname.replace(/^\/+/, "");
    const candidate = path.resolve(root, rel);
    if (!candidate.startsWith(root + path.sep) && candidate !== root) {
      res.writeHead(403).end();
      return;
    }
    const index = fs.statSync(candidate, { throwIfNoEntry: false })?.isDirectory()
      ? path.join(candidate, "index.html")
      : candidate;
    const file = fs.statSync(index, { throwIfNoEntry: false })?.isFile()
      ? index
      : path.join(root, "index.html");
    if (!fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    const type = MIME_TYPES[path.extname(file)] ?? "application/octet-stream";
    res.writeHead(200, { "content-type": type });
    fs.createReadStream(file).pipe(res);
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const origin = `http://127.0.0.1:${server.address().port}`;
  return {
    origin,
    server,
    async close() {
      server.closeAllConnections?.();
      await new Promise((resolve) => server.close(resolve));
    },
  };
}
