// Shared docs-bundle resolution and provenance verification for browser
// regression suites (`overlay_regressions.test.mjs`, `embed_startup.test.mjs`).
//
// Policy:
// - Never scan unrelated checkouts in `~/.cache/cojeev/*` by mtime.
// - Unit-only runs (DOCS_REQUIRED unset) may probe only this checkout's own
//   mirror via `tools/mirror.sh --path` and return `null` when absent.
// - Explicit release validation (DOCS_REQUIRED=1/true) requires DOCS_PUBLIC_DIR,
//   rejects missing/malformed bundles, and enforces optional expected SHA-256
//   digests (`DOCS_EXPECTED_HOST_SHA256`, `DOCS_EXPECTED_EMBED_SHA256`).

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { hashDirectoryAssets } from "./env.mjs";

const DOCS_PUBLIC_REL = path.join("target", "dx", "docs", "release", "web", "public");
const SHA256_HEX_RE = /^[0-9a-f]{64}$/i;

function isTruthyFlag(value) {
  if (typeof value !== "string") return false;
  return ["1", "true", "yes", "on"].includes(value.trim().toLowerCase());
}

export function isReleaseValidationRequired(env = process.env) {
  return isTruthyFlag(env?.DOCS_REQUIRED);
}

/**
 * Skip the current test when no docs bundle is available in unit-only mode,
 * or fail immediately when explicit release validation is required.
 */
export function requireOrSkipBundle(t, bundle, env = process.env) {
  if (bundle) return false;
  if (isReleaseValidationRequired(env)) {
    assert.fail("DOCS_REQUIRED is set, so missing docs bundle cannot be skipped");
  }
  t.skip("No checkout docs bundle found; set DOCS_PUBLIC_DIR");
  return true;
}

function isFile(filePath) {
  return fs.statSync(filePath, { throwIfNoEntry: false })?.isFile() ?? false;
}

function isDirectory(dirPath) {
  return fs.statSync(dirPath, { throwIfNoEntry: false })?.isDirectory() ?? false;
}

function normalizeExpectedSha(name, raw) {
  if (raw === undefined || raw === null || String(raw).trim() === "") return null;
  const trimmed = String(raw).trim().toLowerCase();
  if (!SHA256_HEX_RE.test(trimmed)) {
    throw new Error(`${name} must be a 64-character hex SHA-256 digest, got: ${raw}`);
  }
  return trimmed;
}

function validateBundle(bundleDir, source, env) {
  const resolved = path.resolve(bundleDir);
  if (!isDirectory(resolved)) {
    throw new Error(`Docs bundle directory does not exist or is not a directory: ${resolved}`);
  }
  const indexHtml = path.join(resolved, "index.html");
  if (!isFile(indexHtml)) {
    throw new Error(`Docs bundle is missing index.html: ${indexHtml}`);
  }
  const embedIndexHtml = path.join(resolved, "embed", "index.html");
  if (!isFile(embedIndexHtml)) {
    throw new Error(`Docs bundle is missing embed/index.html: ${embedIndexHtml}`);
  }

  const assets = hashDirectoryAssets(resolved);
  const hostWasms = assets.files.filter((f) => /^assets\/.*\.wasm$/i.test(f.relPath));
  const embedWasms = assets.files.filter((f) => /^embed\/assets\/.*\.wasm$/i.test(f.relPath));
  if (hostWasms.length !== 1) {
    throw new Error(
      `Expected exactly 1 host wasm under assets/ in ${resolved}, found ${hostWasms.length}: ${hostWasms.map((f) => f.relPath).join(", ") || "none"}`,
    );
  }
  if (embedWasms.length !== 1) {
    throw new Error(
      `Expected exactly 1 embed wasm under embed/assets/ in ${resolved}, found ${embedWasms.length}: ${embedWasms.map((f) => f.relPath).join(", ") || "none"}`,
    );
  }

  const hostWasm = hostWasms[0];
  const embedWasm = embedWasms[0];

  const expectedHost = normalizeExpectedSha(
    "DOCS_EXPECTED_HOST_SHA256",
    env?.DOCS_EXPECTED_HOST_SHA256,
  );
  if (expectedHost && hostWasm.sha256.toLowerCase() !== expectedHost) {
    throw new Error(
      `Host wasm SHA-256 mismatch for ${resolved} (${hostWasm.relPath}): expected ${expectedHost}, got ${hostWasm.sha256}`,
    );
  }

  const expectedEmbed = normalizeExpectedSha(
    "DOCS_EXPECTED_EMBED_SHA256",
    env?.DOCS_EXPECTED_EMBED_SHA256,
  );
  if (expectedEmbed && embedWasm.sha256.toLowerCase() !== expectedEmbed) {
    throw new Error(
      `Embed wasm SHA-256 mismatch for ${resolved} (${embedWasm.relPath}): expected ${expectedEmbed}, got ${embedWasm.sha256}`,
    );
  }

  return {
    dir: resolved,
    source,
    hostWasmPath: hostWasm.relPath,
    hostWasmBytes: hostWasm.bytes,
    hostWasmSha256: hostWasm.sha256,
    embedWasmPath: embedWasm.relPath,
    embedWasmBytes: embedWasm.bytes,
    embedWasmSha256: embedWasm.sha256,
  };
}

/**
 * Resolve and validate the docs bundle for browser regression suites.
 * Never falls back to scanning unrelated checkouts under `~/.cache/cojeev/*`.
 */
export function resolveDocsBundle({
  env = process.env,
  mirrorScript = null,
  mirrorPathResolver = null,
} = {}) {
  const required = isReleaseValidationRequired(env);
  const envDir = env?.DOCS_PUBLIC_DIR;

  if (envDir !== undefined && String(envDir).trim() !== "") {
    return validateBundle(String(envDir).trim(), "DOCS_PUBLIC_DIR", env);
  }

  if (required) {
    throw new Error(
      "DOCS_REQUIRED is set: DOCS_PUBLIC_DIR must explicitly name the candidate docs bundle (cross-checkout fallback and skips are disallowed).",
    );
  }

  // Unit-only mode: probe ONLY this checkout's own mirror (never other checkouts).
  let mirrorRoot = null;
  if (typeof mirrorPathResolver === "function") {
    mirrorRoot = mirrorPathResolver();
  } else if (mirrorScript && isFile(mirrorScript)) {
    try {
      mirrorRoot = execFileSync("bash", [mirrorScript, "--path"], {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      }).trim();
    } catch {
      mirrorRoot = null;
    }
  }

  if (mirrorRoot) {
    const candidate = path.join(mirrorRoot, DOCS_PUBLIC_REL);
    if (isFile(path.join(candidate, "index.html"))) {
      return validateBundle(candidate, "checkout-mirror", env);
    }
  }

  return null;
}
