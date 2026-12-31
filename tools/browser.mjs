// Shared Chromium launcher and static file server for ad-hoc browser checks.
// Loads playwright-core from tools/node_modules and uses system chromium,
// matching tools/parity/run.mjs.
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);

function loadChromium() {
  return require("./node_modules/playwright-core").chromium;
}

export const MIME_TYPES = {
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

const CHROMIUM_CANDIDATES = [
  "chromium",
  "chromium-browser",
  "google-chrome",
  "google-chrome-stable",
];

/** Validate that a binary path exists, is a regular file, and is executable. */
export function assertExecutableFile(candidate, label = "binary") {
  const value = String(candidate ?? "").trim();
  if (!value) {
    throw new Error(`Invalid ${label}: empty path`);
  }
  let stat;
  try {
    stat = fs.statSync(value);
  } catch {
    throw new Error(`Missing ${label}: ${value}`);
  }
  if (!stat.isFile()) {
    throw new Error(`Invalid ${label} (not a file): ${value}`);
  }
  try {
    fs.accessSync(value, fs.constants.X_OK);
  } catch {
    throw new Error(`Non-executable ${label}: ${value}`);
  }
  return value;
}

/** Find an executable command on PATH without spawning a subprocess. */
export function resolveExecutableOnPath(cmd, env = process.env) {
  const pathEnv = env.PATH ?? "";
  for (const dir of pathEnv.split(path.delimiter).filter(Boolean)) {
    const candidate = path.join(dir, cmd);
    try {
      if (fs.statSync(candidate).isFile()) {
        fs.accessSync(candidate, fs.constants.X_OK);
        return candidate;
      }
    } catch {
      // Keep scanning PATH.
    }
  }
  throw new Error(`Required executable '${cmd}' not found on PATH`);
}

/** Resolve the system Chromium/Chrome binary path (override with CHROMIUM env var). */
export function resolveChromiumPath(env = process.env) {
  if (env.CHROMIUM !== undefined) {
    return assertExecutableFile(env.CHROMIUM, "CHROMIUM override");
  }
  for (const bin of CHROMIUM_CANDIDATES) {
    try {
      return resolveExecutableOnPath(bin, env);
    } catch {
      // Try next candidate.
    }
  }
  throw new Error("No Chromium/Chrome binary found on PATH; set CHROMIUM=/path/to/chromium");
}

/** Launch headless Chromium with partial-raster disabled for deterministic frames. */
export async function launchBrowser(options = {}) {
  const { args = [], ...rest } = options;
  return loadChromium().launch({
    executablePath: resolveChromiumPath(),
    args: ["--disable-partial-raster", ...args],
    ...rest,
  });
}

/** Decode a request URL pathname safely, returning null on malformed encoding or NUL bytes. */
export function decodeSafePathname(rawUrl) {
  if (typeof rawUrl !== "string") return null;
  const rawPath = rawUrl.split(/[?#]/, 1)[0];
  if (!rawPath.startsWith("/")) return null;
  let pathname;
  try {
    pathname = decodeURIComponent(rawPath);
  } catch {
    return null;
  }
  return pathname.includes("\0") ? null : pathname;
}

/**
 * Resolve a decoded request pathname to an existing regular file strictly contained
 * within one of `roots` (checked in order). Returns `{ status, file }`.
 */
export function resolveStaticFile(roots, pathname, { indexFile = "index.html" } = {}) {
  const rel = pathname === "/" ? indexFile : pathname.replace(/^\/+/, "");
  let blocked = false;
  for (const dir of roots) {
    const root = path.resolve(dir);
    const candidate = path.resolve(root, rel);
    if (!candidate.startsWith(root + path.sep) && candidate !== root) {
      blocked = true;
      continue;
    }
    if (fs.statSync(candidate, { throwIfNoEntry: false })?.isFile()) {
      return { status: 200, file: candidate };
    }
  }
  return { status: blocked ? 403 : 404, file: null };
}

/** Serve a built directory on 127.0.0.1 with optional base-path prefix and clean shutdown. */
export async function serveDir(dir, { basePath = "" } = {}) {
  const root = path.resolve(dir);
  const rawPrefix = String(basePath ?? "").trim().replace(/\/+$/, "");
  const prefix = rawPrefix && !rawPrefix.startsWith("/") ? `/${rawPrefix}` : rawPrefix;

  const server = http.createServer((req, res) => {
    const pathname = decodeSafePathname(req.url);
    if (pathname === null) {
      res.writeHead(400).end();
      return;
    }
    if (
      pathname === "/favicon.ico" &&
      !fs.statSync(path.join(root, "favicon.ico"), { throwIfNoEntry: false })?.isFile()
    ) {
      res.writeHead(204).end();
      return;
    }

    let mappedPath = pathname;
    if (prefix) {
      if (pathname === prefix || pathname.startsWith(`${prefix}/`)) {
        mappedPath = pathname.slice(prefix.length) || "/";
      } else {
        res.writeHead(404).end();
        return;
      }
    }

    const rel = mappedPath === "/" ? "index.html" : mappedPath.replace(/^\/+/, "");
    const candidate = path.resolve(root, rel);
    if (!candidate.startsWith(root + path.sep) && candidate !== root) {
      res.writeHead(403).end();
      return;
    }

    const index = fs.statSync(candidate, { throwIfNoEntry: false })?.isDirectory()
      ? path.join(candidate, "index.html")
      : candidate;

    let file = null;
    if (fs.statSync(index, { throwIfNoEntry: false })?.isFile()) {
      file = index;
    } else if (path.extname(mappedPath)) {
      res.writeHead(404).end();
      return;
    } else {
      const fallback = path.join(root, "index.html");
      if (fs.statSync(fallback, { throwIfNoEntry: false })?.isFile()) {
        file = fallback;
      }
    }

    if (!file) {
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
    url: origin,
    server,
    async close() {
      server.closeAllConnections?.();
      await new Promise((resolve) => server.close(resolve));
    },
  };
}
