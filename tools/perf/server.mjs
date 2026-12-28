// Bundle server, published-site snapshot fetcher, and symmetric condition routing
// for the Phase 9.1 performance runner.
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import zlib from "node:zlib";
import { launchBrowser, serveDir } from "../browser.mjs";

const SNAPSHOT_HEADER_NAMES = [
  "etag",
  "last-modified",
  "cache-control",
  "content-encoding",
  "x-github-request-id",
  "date",
  "content-type",
];

const ASSET_EXTENSIONS = new Set([".wasm", ".js", ".css", ".woff2", ".json", ".svg", ".png"]);
const SNAPSHOT_HTML_PATHS = new Set(["index.html", "404.html", "embed/index.html"]);
const SNAPSHOT_ROUTES = [
  "/",
  "/docs/organism-assembly",
  "/docs/organism-composition",
  "/docs/dropdown-menu",
  "/docs/select",
  "/docs/menubar",
];

function normalizeBasePath(input = "") {
  let value = String(input ?? "").trim();
  if (!value || value === "/") return "";
  value = value.replace(/\/+$/, "");
  if (!value.startsWith("/")) value = `/${value}`;
  return value;
}

function writeFileAtomic(filePath, data) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  const tmpPath = `${filePath}.tmp-${process.pid}`;
  fs.writeFileSync(tmpPath, data);
  fs.renameSync(tmpPath, filePath);
}

function pickHeaders(input) {
  const picked = {};
  if (!input) return picked;
  if (typeof input.get === "function") {
    for (const name of SNAPSHOT_HEADER_NAMES) {
      const value = input.get(name);
      if (value != null) picked[name] = String(value);
    }
    return picked;
  }
  for (const [key, rawValue] of Object.entries(input)) {
    const name = key.toLowerCase();
    if (!SNAPSHOT_HEADER_NAMES.includes(name) || rawValue == null) continue;
    picked[name] = Array.isArray(rawValue) ? rawValue.join(", ") : String(rawValue);
  }
  return picked;
}

function stripBasePath(basePath, pathname) {
  if (!basePath) return pathname || "/";
  if (pathname === basePath || pathname === `${basePath}/`) return "/";
  if (pathname.startsWith(`${basePath}/`)) return pathname.slice(basePath.length);
  return null;
}

function resolveSnapshotRelPath(basePath, pathname, cacheDir) {
  const stripped = stripBasePath(basePath, pathname);
  if (stripped === null) return null;
  let decoded;
  try {
    decoded = decodeURIComponent(stripped);
  } catch {
    return null;
  }
  if (decoded.includes("\0")) return null;
  let rel = decoded.replace(/^\/+/, "");
  if (!rel || rel.endsWith("/")) rel = `${rel}index.html`;
  if (rel === "embed") rel = "embed/index.html";
  const abs = path.resolve(cacheDir, rel);
  if (abs !== cacheDir && !abs.startsWith(cacheDir + path.sep)) return null;
  return path.relative(cacheDir, abs).split(path.sep).join("/");
}

function isAllowedSnapshotResponse(relPath) {
  if (SNAPSHOT_HTML_PATHS.has(relPath)) return true;
  return ASSET_EXTENSIONS.has(path.extname(relPath).toLowerCase());
}

function assertSafeCacheDir(cacheDir) {
  const parsed = path.parse(cacheDir);
  const home = path.resolve(os.homedir());
  const cwd = path.resolve(process.cwd());
  const tmp = path.resolve(os.tmpdir());
  if (cacheDir === parsed.root || cacheDir === home || cacheDir === tmp || cacheDir === cwd) {
    throw new Error(`Refusing to clean unsafe snapshot cache directory: ${cacheDir}`);
  }
}

export async function prepareBundleServer({ dir, basePath = "" } = {}) {
  if (!dir) throw new Error("prepareBundleServer requires a bundle directory");
  const siteRoot = path.resolve(dir);
  if (!fs.existsSync(siteRoot) || !fs.statSync(siteRoot).isDirectory()) {
    throw new Error(`Bundle directory does not exist or is not a directory: ${siteRoot}`);
  }
  const indexHtml = path.join(siteRoot, "index.html");
  if (!fs.existsSync(indexHtml) || !fs.statSync(indexHtml).isFile()) {
    throw new Error(`Bundle directory is missing index.html: ${siteRoot}`);
  }

  const normalized = normalizeBasePath(basePath);
  if (!normalized) {
    const served = await serveDir(siteRoot);
    return {
      origin: served.origin,
      basePath: "",
      baseUrl: served.origin,
      siteRoot,
      close: () => served.close(),
    };
  }

  const mountRoot = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-perf-mount-"));
  let served = null;
  try {
    const mountTarget = path.join(mountRoot, ...normalized.split("/").filter(Boolean));
    fs.mkdirSync(path.dirname(mountTarget), { recursive: true });
    fs.symlinkSync(siteRoot, mountTarget, "dir");
    // serveDir falls back to its root index.html on deep SPA routes.
    fs.copyFileSync(indexHtml, path.join(mountRoot, "index.html"));
    served = await serveDir(mountRoot);
  } catch (err) {
    fs.rmSync(mountRoot, { recursive: true, force: true });
    if (served) await served.close().catch(() => {});
    throw err;
  }

  const origin = served.origin;
  return {
    origin,
    basePath: normalized,
    baseUrl: `${origin}${normalized}`,
    siteRoot,
    async close() {
      try {
        await served.close();
      } finally {
        fs.rmSync(mountRoot, { recursive: true, force: true });
      }
    },
  };
}

export async function fetchPublishedSnapshot({
  url = "https://runinit.github.io/ariadyne-ui/",
  cacheDir = "target/perf/published-snapshot",
  force = false,
} = {}) {
  const parsed = new URL(url);
  const rawPath = parsed.pathname.replace(/\/+$/, "");
  const basePath = rawPath === "/" ? "" : rawPath;
  const resolvedCacheDir = path.resolve(cacheDir);
  const metaPath = path.join(resolvedCacheDir, "snapshot-meta.json");
  const indexFile = path.join(resolvedCacheDir, "index.html");
  const embedIndexFile = path.join(resolvedCacheDir, "embed", "index.html");

  if (!force) {
    try {
      if (
        fs.existsSync(metaPath) &&
        fs.statSync(metaPath).isFile() &&
        fs.existsSync(indexFile) &&
        fs.statSync(indexFile).isFile() &&
        fs.existsSync(embedIndexFile) &&
        fs.statSync(embedIndexFile).isFile()
      ) {
        const meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));
        if (meta && typeof meta === "object" && Array.isArray(meta.files)) {
          return { ...meta, dir: resolvedCacheDir, reusedCache: true };
        }
      }
    } catch {
      // Corrupt or incomplete cache metadata: fall through and re-fetch.
    }
  }

  if (force && fs.existsSync(resolvedCacheDir)) {
    assertSafeCacheDir(resolvedCacheDir);
    fs.rmSync(resolvedCacheDir, { recursive: true, force: true });
  }
  fs.mkdirSync(resolvedCacheDir, { recursive: true });

  const directFiles = new Map();
  const headersMap = {};

  async function fetchDirect(relPath, targetUrl, { optional = false } = {}) {
    try {
      const response = await fetch(targetUrl, { redirect: "follow" });
      if (!response.ok && !(optional && response.status === 404)) {
        throw new Error(`HTTP ${response.status}`);
      }
      const buf = Buffer.from(await response.arrayBuffer());
      const headers = pickHeaders(response.headers);
      const contentType = response.headers.get("content-type");
      writeFileAtomic(path.join(resolvedCacheDir, relPath), buf);
      directFiles.set(relPath, { relPath, buf, url: response.url || targetUrl, contentType, headers });
      headersMap[relPath] = headers;
    } catch (err) {
      if (!optional) throw new Error(`Failed to fetch ${targetUrl}: ${err?.message ?? err}`);
    }
  }

  const siteRootUrl = new URL(parsed.origin);
  siteRootUrl.pathname = basePath ? `${basePath}/` : "/";
  const baseUrl = siteRootUrl.toString();

  await fetchDirect("index.html", baseUrl);
  await fetchDirect("404.html", new URL("404.html", baseUrl).toString(), { optional: true });
  await fetchDirect("embed/index.html", new URL("embed/index.html", baseUrl).toString());

  const browser = await launchBrowser();
  try {
    const context = await browser.newContext();
    const pendingAssets = new Map();

    const onResponse = (response) => {
      try {
        if (response.status() !== 200) return;
        const responseUrl = response.url();
        const responseParsed = new URL(responseUrl);
        if (responseParsed.origin !== parsed.origin) return;
        const relPath = resolveSnapshotRelPath(basePath, responseParsed.pathname, resolvedCacheDir);
        if (!relPath || !isAllowedSnapshotResponse(relPath)) return;
        if (directFiles.has(relPath) || pendingAssets.has(relPath)) return;
        const responseHeaders = response.headers();
        const contentType = responseHeaders?.["content-type"] ?? null;
        const headers = pickHeaders(responseHeaders);
        const bodyPromise = response
          .body()
          .then((buf) => ({ relPath, buf, url: responseUrl, contentType, headers }))
          .catch(() => null);
        pendingAssets.set(relPath, bodyPromise);
      } catch {
        // Ignore malformed or closing responses.
      }
    };

    context.on("response", onResponse);
    const page = await context.newPage();
    for (const route of SNAPSHOT_ROUTES) {
      const targetUrl = route === "/" ? baseUrl : new URL(route.replace(/^\/+/, ""), baseUrl).toString();
      try {
        await page.goto(targetUrl, { waitUntil: "load", timeout: 30000 });
        await page.waitForLoadState("networkidle", { timeout: 10000 }).catch(() => {});
        await page.waitForTimeout(300);
      } catch (err) {
        console.warn(`[perf] snapshot navigation failed for ${targetUrl}: ${err?.message ?? err}`);
      }
    }

    const captured = await Promise.all([...pendingAssets.values()]);
    for (const entry of captured) {
      if (!entry || !entry.buf) continue;
      const abs = path.resolve(resolvedCacheDir, entry.relPath);
      if (abs !== resolvedCacheDir && !abs.startsWith(resolvedCacheDir + path.sep)) continue;
      writeFileAtomic(abs, entry.buf);
      directFiles.set(entry.relPath, entry);
      headersMap[entry.relPath] = entry.headers;
    }
  } finally {
    await browser.close().catch(() => {});
  }

  const files = [];
  const headers = {};
  for (const relPath of [...directFiles.keys()].sort()) {
    const entry = directFiles.get(relPath);
    const buf = entry.buf;
    files.push({
      relPath,
      bytes: buf.byteLength,
      gzip9Bytes: zlib.gzipSync(buf, { level: 9 }).byteLength,
      sha256: crypto.createHash("sha256").update(buf).digest("hex"),
      url: entry.url,
      contentType: entry.contentType ?? null,
    });
    headers[relPath] = headersMap[relPath] ?? entry.headers ?? {};
  }

  const fetchedAt = new Date().toISOString();
  const meta = { publishedUrl: url, basePath, fetchedAt, headers, files };
  writeFileAtomic(metaPath, `${JSON.stringify(meta, null, 2)}\n`);
  return { ...meta, dir: resolvedCacheDir, reusedCache: false };
}

function isIgnorableRouteError(err) {
  const message = String(err?.message ?? err ?? "");
  return /target.*closed|browser has been closed|context has been closed|page has been closed|route is already handled|request is already handled|frame was detached|net::ERR_ABORTED/i.test(
    message,
  );
}

async function safeRouteCall(operation) {
  try {
    await operation();
  } catch (err) {
    if (!isIgnorableRouteError(err)) {
      console.warn(`[perf] condition route error ignored: ${err?.message ?? err}`);
    }
  }
}

export function installConditionRoute(contextOrPage, { condition, basePath = "" } = {}) {
  void basePath;
  let intercepted = 0;
  let continued = 0;
  let disposed = false;
  const handler = async (route) => {
    let matched = false;
    try {
      const request = route.request();
      const u = new URL(request.url());
      if (
        condition === "main-only" &&
        request.resourceType() === "document" &&
        u.pathname.includes("/embed/") &&
        u.searchParams.get("compact") === "true"
      ) {
        matched = true;
        intercepted += 1;
        await safeRouteCall(() =>
          route.fulfill({
            status: 200,
            contentType: "text/html; charset=utf-8",
            body: '<!doctype html><html lang="en"><body></body></html>',
          }),
        );
      }
    } catch {
      matched = false;
    }
    if (!matched) {
      continued += 1;
      await safeRouteCall(() => route.continue());
    }
  };

  contextOrPage.route("**/*", handler);

  return {
    interceptedCount: () => intercepted,
    continuedCount: () => continued,
    getStats: () => ({
      condition,
      intercepted,
      continued,
      interceptedCount: intercepted,
      continuedCount: continued,
      total: intercepted + continued,
    }),
    async dispose() {
      if (disposed) return;
      disposed = true;
      try {
        await contextOrPage.unroute("**/*", handler);
      } catch (err) {
        if (!isIgnorableRouteError(err)) {
          console.warn(`[perf] condition unroute error ignored: ${err?.message ?? err}`);
        }
      }
    },
  };
}
