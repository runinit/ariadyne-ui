// Dev-only E0 source selection and asset provenance for the performance lab.
// live: the real published docs site.
// snapshot: loopback published snapshot, fetched into a fresh dir or reusing a verified dir.
// local: loopback release bundle from an explicit directory.
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fetchPublishedSnapshot, prepareBundleServer } from "./server.mjs";

const PUBLISHED_URL = "https://runinit.github.io/ariadyne-ui/";
const SNAPSHOT_BASE_PATH = "/ariadyne-ui";
const SHA256_RE = /^[0-9a-f]{64}$/;
const ASSET_EXTENSIONS = new Set([".wasm", ".js", ".css", ".woff2", ".json", ".svg", ".png"]);

function requireExplicitDir(dir, source) {
  const value = typeof dir === "string" ? dir.trim() : "";
  if (!value) {
    throw new Error(`openSource({source:"${source}"}) requires an explicit dir`);
  }
  return path.resolve(value);
}

function sha256(buf) {
  return crypto.createHash("sha256").update(buf).digest("hex");
}

function withTrailingSlash(url) {
  return url.endsWith("/") ? url : `${url}/`;
}

function snapshotFileAbs(dir, relPath) {
  if (typeof relPath !== "string" || !relPath || relPath.includes("\0")) {
    throw new Error(`Invalid snapshot file path: ${JSON.stringify(relPath)}`);
  }
  const normalized = relPath.replaceAll("\\", "/");
  if (normalized.startsWith("/") || normalized.split("/").includes("..")) {
    throw new Error(`Unsafe snapshot file path: ${relPath}`);
  }
  const abs = path.resolve(dir, ...normalized.split("/"));
  if (abs !== dir && !abs.startsWith(dir + path.sep)) {
    throw new Error(`Unsafe snapshot file path: ${relPath}`);
  }
  return abs;
}

function verifySnapshotDir(dir) {
  const metaPath = path.join(dir, "snapshot-meta.json");
  if (!fs.statSync(metaPath, { throwIfNoEntry: false })?.isFile()) {
    throw new Error(`Snapshot directory is missing snapshot-meta.json: ${dir}`);
  }
  let meta;
  try {
    meta = JSON.parse(fs.readFileSync(metaPath, "utf8"));
  } catch (err) {
    throw new Error(`Invalid snapshot metadata in ${dir}: ${err?.message ?? err}`);
  }
  if (!meta || typeof meta !== "object" || !Array.isArray(meta.files)) {
    throw new Error(`Snapshot metadata has no file manifest: ${metaPath}`);
  }
  if (meta.publishedUrl !== PUBLISHED_URL || meta.basePath !== SNAPSHOT_BASE_PATH) {
    throw new Error(
      `Expected a snapshot of ${PUBLISHED_URL}`,
    );
  }
  for (const relPath of ["index.html", "embed/index.html"]) {
    const abs = path.join(dir, ...relPath.split("/"));
    if (!fs.statSync(abs, { throwIfNoEntry: false })?.isFile()) {
      throw new Error(`Snapshot directory is missing ${relPath}: ${dir}`);
    }
  }

  const hostWasms = meta.files.filter((file) => /^assets\/.*\.wasm$/i.test(String(file?.relPath ?? "")));
  const embedWasms = meta.files.filter((file) => /^embed\/assets\/.*\.wasm$/i.test(String(file?.relPath ?? "")));
  if (hostWasms.length !== 1 || embedWasms.length !== 1) {
    throw new Error(
      `Snapshot metadata must name one host and one embed wasm in ${dir}, got ${hostWasms.length} and ${embedWasms.length}`,
    );
  }

  const verified = new Map();
  for (const file of meta.files) {
    const relPath = file?.relPath;
    const expected = typeof file?.sha256 === "string" ? file.sha256.toLowerCase() : "";
    if (!SHA256_RE.test(expected)) {
      throw new Error(`Snapshot metadata has no valid sha256 for ${String(relPath)}`);
    }
    const abs = snapshotFileAbs(dir, relPath);
    if (!fs.statSync(abs, { throwIfNoEntry: false })?.isFile()) {
      throw new Error(`Snapshot file is missing: ${relPath}`);
    }
    const actual = sha256(fs.readFileSync(abs));
    if (actual !== expected) {
      throw new Error(`Snapshot sha256 mismatch for ${relPath}: expected ${expected}, got ${actual}`);
    }
    verified.set(relPath, actual);
  }

  return {
    meta,
    hostWasmSha256: verified.get(hostWasms[0].relPath),
    embedWasmSha256: verified.get(embedWasms[0].relPath),
  };
}

/**
 * Open one E0 source condition. Call close() before opening the next server.
 * Returns {source, baseURL, basePath, origin, dir, close, ...}.
 */
export async function openSource({ source, dir } = {}) {
  const kind = String(source ?? "").trim().toLowerCase();
  if (kind === "live") {
    return {
      source: "live",
      baseURL: PUBLISHED_URL,
      basePath: SNAPSHOT_BASE_PATH,
      origin: new URL(PUBLISHED_URL).origin,
      dir: null,
      async close() {},
    };
  }

  if (kind === "local") {
    const resolved = requireExplicitDir(dir, "local");
    const server = await prepareBundleServer({ dir: resolved, basePath: "" });
    return {
      source: "local",
      baseURL: withTrailingSlash(server.baseUrl),
      basePath: "",
      origin: server.origin,
      dir: server.siteRoot,
      async close() {
        await server.close();
      },
    };
  }

  if (kind === "snapshot") {
    const resolved = requireExplicitDir(dir, "snapshot");
    const stat = fs.statSync(resolved, { throwIfNoEntry: false });
    if (stat && !stat.isDirectory()) {
      throw new Error(`Snapshot path is not a directory: ${resolved}`);
    }
    let verification;
    let reusedSnapshot = false;
    if (stat && fs.readdirSync(resolved).length > 0) {
      // Never overwrite an existing evidence directory; reuse only when its manifest verifies.
      verification = verifySnapshotDir(resolved);
      reusedSnapshot = true;
    } else {
      await fetchPublishedSnapshot({ url: PUBLISHED_URL, cacheDir: resolved });
      verification = verifySnapshotDir(resolved);
    }
    const server = await prepareBundleServer({ dir: resolved, basePath: SNAPSHOT_BASE_PATH });
    return {
      source: "snapshot",
      baseURL: withTrailingSlash(server.baseUrl),
      basePath: SNAPSHOT_BASE_PATH,
      origin: server.origin,
      dir: server.siteRoot,
      reusedSnapshot,
      snapshotMeta: verification.meta,
      hostWasmSha256: verification.hostWasmSha256,
      embedWasmSha256: verification.embedWasmSha256,
      async close() {
        await server.close();
      },
    };
  }

  throw new Error(`source must be "live", "snapshot" or "local", got: ${String(source)}`);
}

/** Attach before navigation. Retain active assets only, without writing to the snapshot. */
export function observeAssets(page) {
  const entries = new Map();
  const errors = [];
  const pending = [];
  const revalidations = [];
  const received = new Set();
  const asset = url => ASSET_EXTENSIONS.has(path.extname(new URL(url).pathname).toLowerCase());
  page.on("pageerror", error => errors.push({ kind: "pageerror", message: error.message }));
  page.on("requestfailed", request => {
    const url = request.url();
    if (asset(url)) errors.push({ kind: "requestfailed", url, message: request.failure()?.errorText });
  });
  page.on("response", response => {
    const url = response.url();
    if (!asset(url)) return;
    const status = response.status();
    if (status === 304 && received.has(url)) {
      // No body on a cache hit. Resolve only against an earlier response in this visit.
      revalidations.push(url);
      return;
    }
    if (status < 200 || status >= 300) {
      errors.push({ kind: "response", url, status, message: `HTTP ${status}` });
      return;
    }
    if (status === 200) received.add(url);
    pending.push(response.body().then(bytes => {
      const pathname = new URL(url).pathname;
      const role = pathname.includes("/embed/") ? "child" : "host";
      const digest = sha256(bytes);
      entries.set(url + digest, {
        role, url, sha256: digest, bytes: bytes.byteLength,
        contentType: response.headers()["content-type"], wasm: pathname.endsWith(".wasm"),
      });
    }).catch(error => errors.push({ kind: "body", url, status, message: error.message })));
  });
  return async () => {
    await Promise.all(pending);
    const sorted = [...entries.values()].sort((a, b) => a.url.localeCompare(b.url));
    const host = sorted.filter(e => e.role === "host");
    const child = sorted.filter(e => e.role === "child");
    const wasm = list => list.find(e => e.wasm) ?? null;
    const failures = [...errors];
    const cached = revalidations.map(url => {
      const matches = sorted.filter(entry => entry.url === url);
      if (matches.length !== 1) {
        failures.push({ kind: "response", url, status: 304, message: "No unique body for revalidation" });
        return { url, status: 304, sha256: null };
      }
      return { url, status: 304, sha256: matches[0].sha256 };
    });
    return { host, child, wasm: { host: wasm(host), child: wasm(child) }, revalidations: cached, errors: failures };
  };
}
