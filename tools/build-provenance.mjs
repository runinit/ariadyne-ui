// Bundle identity and verification are shared by the builder and Rust-free browser jobs.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const SCHEMA_VERSION = 1;
export const VALID_PROFILES = Object.freeze(["dev-web", "release-fast", "release"]);
const APPS = ["docs", "docs-embed", "gallery"];
const REPO_ROOT = fileURLToPath(new URL("../", import.meta.url));
const sha256 = (data) => createHash("sha256").update(data).digest("hex");

export function normalizeBasePath(raw = "") {
  const value = raw.trim().replace(/\/+$/, "");
  return !value || value.startsWith("/") ? value : `/${value}`;
}

export function basePathSlug(raw) {
  const base = normalizeBasePath(raw);
  if (!base) return "root";
  const sanitized = base.slice(1).replace(/[^a-zA-Z0-9_-]+/g, "-");
  return `bp-${sanitized}-${sha256(base).slice(0, 8)}`;
}

export function resolveSourceRoot(repoRoot, env = process.env) {
  const root = path.resolve(env.ARIADYNE_SOURCE_ROOT || repoRoot);
  try {
    return fs.realpathSync(root);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    return root;
  }
}

export function bundlePaths(repoRoot, {
  kind = "site", app = "docs", profile = "release", basePath = "",
} = {}) {
  if (!VALID_PROFILES.includes(profile)) throw new Error(`Invalid profile: ${profile}`);
  if (kind === "site" ? app !== "docs" : kind !== "app" || !APPS.includes(app)) {
    throw new Error(`Invalid bundle kind/app: ${kind}/${app}`);
  }
  basePath = app === "gallery" ? "" : normalizeBasePath(basePath);
  const baseSlug = basePathSlug(basePath);
  const rootDir = path.resolve(repoRoot, "target", "bundles", `${kind}s`, app, profile, baseSlug);
  const publicDir = path.join(rootDir, "public");
  return {
    rootDir, publicDir, manifestPath: locateManifestPath(publicDir),
    profile, basePath, baseSlug, kind, app,
  };
}

function walk(root, relative, files, ignore = []) {
  const dir = path.join(root, relative);
  if (!fs.existsSync(dir)) return;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const name = `${relative}/${entry.name}`;
    if (entry.isDirectory()) {
      if (!ignore.includes(entry.name)) walk(root, name, files, ignore);
    } else if (entry.isFile()) {
      files.push(name);
    } else {
      throw new Error(`Unsupported bundle input or asset: ${name}`);
    }
  }
}

export function computeAppInputDigest(repoRoot, app, { basePath = "" } = {}) {
  if (!APPS.includes(app)) throw new Error(`Invalid app: ${app}`);
  const shared = "crates/ariadyne-ui";
  const pkg = `apps/${app}`;
  const names = ["Cargo.toml", "Cargo.lock", `${shared}/Cargo.toml`];
  // The host imports both embed modules via #[path] in src/examples/{frame,mod}.rs.
  if (app === "docs") names.push("docs/inventory.json", "apps/docs-embed/src/config.rs", "apps/docs-embed/src/routing.rs");
  for (const name of [`${shared}/build.rs`, `${pkg}/Cargo.toml`, `${pkg}/Dioxus.toml`, `${pkg}/build.rs`]) {
    if (fs.existsSync(path.join(repoRoot, name))) names.push(name);
  }
  for (const dir of [`${shared}/src`, `${shared}/assets`, `${shared}/styles`, `${pkg}/src`, `${pkg}/assets`]) {
    walk(repoRoot, dir, names, ["target", ".git", "node_modules"]);
  }
  const hash = createHash("sha256");
  const files = names.sort().map((relPath) => {
    const data = fs.readFileSync(path.join(repoRoot, relPath));
    const fileHash = sha256(data);
    hash.update(`${relPath}\0${data.length}\0${fileHash}\n`);
    return { relPath, size: data.length, sha256: fileHash };
  });
  return {
    app, basePath: normalizeBasePath(basePath), digest: hash.digest("hex"),
    fileCount: files.length, files,
  };
}

export function computeSiteInputDigests(repoRoot, { profile, basePath = "", wasmOptApplied = false } = {}) {
  basePath = normalizeBasePath(basePath);
  const docs = computeAppInputDigest(repoRoot, "docs", { basePath });
  const docsEmbed = computeAppInputDigest(repoRoot, "docs-embed", { basePath: `${basePath}/embed` });
  const orderEmbedCssSha256 = sha256(fs.readFileSync(path.join(repoRoot, "tools/order_embed_css.py")));
  const site = sha256(JSON.stringify({
    schemaVersion: SCHEMA_VERSION, docs: docs.digest, docsEmbed: docsEmbed.digest,
    profile, basePath, wasmOptApplied: Boolean(wasmOptApplied), orderEmbedCssSha256,
  }));
  return {
    docs: docs.digest, docsFileCount: docs.fileCount,
    docsEmbed: docsEmbed.digest, docsEmbedFileCount: docsEmbed.fileCount,
    orderEmbedCssSha256, site,
  };
}

export function readToolchainVersions(env = process.env, probeWasmOpt = true) {
  const PATH = [env.PATH, env.HOME && `${env.HOME}/.cargo/bin`, env.HOME && `${env.HOME}/.local/bin`]
    .filter(Boolean).join(path.delimiter);
  function version(command) {
    try {
      return execFileSync(command, ["--version"], {
        env: { ...env, PATH }, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"],
      }).trim();
    } catch (error) {
      if (command === "wasm-opt" && error.code === "ENOENT") return null;
      throw error;
    }
  }
  return { rustc: version("rustc"), dx: version("dx"), wasmOpt: probeWasmOpt ? version("wasm-opt") : null };
}

export function locateManifestPath(publicDir) {
  return path.join(path.dirname(path.resolve(publicDir)), "provenance.json");
}

function readBundle(publicDir, kind, {
  repoRoot = REPO_ROOT, app, expectedProfile = null, allowedProfiles = null,
  expectedBasePath = null, checkInputs = true, checkWorktree = true,
  expectedToolchain = null, env = process.env,
}) {
  const dir = path.resolve(publicDir);
  if (!fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory()) {
    throw new Error(`Bundle directory does not exist or is not a directory: ${dir}`);
  }
  const indexes = kind === "site" ? ["index.html", "embed/index.html"] : ["index.html"];
  for (const index of indexes) {
    if (!fs.statSync(path.join(dir, index), { throwIfNoEntry: false })?.isFile()) {
      throw new Error(`Bundle is missing ${index}: ${dir}`);
    }
  }
  const manifestPath = locateManifestPath(dir);
  let manifest;
  try {
    manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  } catch (error) {
    throw new Error(`Missing or malformed provenance.json at ${manifestPath}: ${error.message}`);
  }
  if (manifest?.schemaVersion !== SCHEMA_VERSION || manifest.kind !== kind ||
      (kind === "app" && (!APPS.includes(app) || manifest.app !== app))) {
    throw new Error(`Wrong provenance.json schemaVersion, kind or app: ${manifestPath}`);
  }
  const { profile, basePath, wasmOptApplied, toolchain, worktree, inputs } = manifest;
  if (!VALID_PROFILES.includes(profile) || typeof basePath !== "string" ||
      basePath !== normalizeBasePath(basePath) || (app === "gallery" && basePath !== "") ||
      typeof wasmOptApplied !== "boolean" || (wasmOptApplied && profile !== "release") ||
      ![toolchain?.rustc, toolchain?.dx, worktree?.sourceRoot].every((s) => typeof s === "string" && s) ||
      (wasmOptApplied && !toolchain.wasmOpt)) {
    throw new Error(`Invalid or missing provenance.json fields (profile, base path, toolchain or worktree): ${manifestPath}`);
  }
  if (expectedProfile && profile !== expectedProfile) {
    throw new Error(`Bundle profile mismatch: expected ${expectedProfile}, got ${profile}`);
  }
  if (allowedProfiles && !allowedProfiles.includes(profile)) {
    throw new Error(`Bundle profile ${profile} not allowed (expected ${allowedProfiles.join(", ")})`);
  }
  if (expectedBasePath !== null && basePath !== normalizeBasePath(expectedBasePath)) {
    throw new Error(`Bundle base path mismatch: expected ${expectedBasePath || "/"}, got ${basePath || "/"}`);
  }
  if (checkWorktree && worktree.sourceRoot !== resolveSourceRoot(repoRoot, env)) {
    throw new Error(`Cross-worktree bundle mismatch: ${worktree.sourceRoot} in ${manifestPath}`);
  }
  if (expectedToolchain && (toolchain.rustc !== expectedToolchain.rustc || toolchain.dx !== expectedToolchain.dx)) {
    throw new Error(`Bundle rustc/dx toolchain mismatch: ${manifestPath}`);
  }
  const keys = kind === "site"
    ? ["docs", "docsFileCount", "docsEmbed", "docsEmbedFileCount", "orderEmbedCssSha256", "site"]
    : ["digest", "fileCount"];
  for (const key of keys) {
    const value = inputs?.[key];
    const valid = key.endsWith("Count") ? Number.isSafeInteger(value) && value > 0
      : typeof value === "string" && /^[a-f0-9]{64}$/.test(value);
    if (!valid) throw new Error(`Invalid provenance.json inputs.${key}: ${manifestPath}`);
  }
  if (checkInputs) {
    const current = kind === "site"
      ? computeSiteInputDigests(repoRoot, { profile, basePath, wasmOptApplied })
      : computeAppInputDigest(repoRoot, app, { basePath });
    for (const key of keys) {
      if (inputs[key] !== current[key]) throw new Error(`Stale ${app ?? kind} input ${key}: ${manifestPath}`);
    }
  }
  return { dir, manifestPath, manifest, profile, basePath, wasmOptApplied };
}

function verifyWasm(dir, label, record, expectedSha256) {
  const assets = label === "Embed" ? "embed/assets" : "assets";
  const files = [];
  walk(dir, assets, files);
  const wasms = files.filter((name) => /\.wasm$/i.test(name));
  if (wasms.length !== 1) {
    throw new Error(`Expected exactly 1 ${label.toLowerCase()} wasm under ${assets}/ in ${dir}, found ${wasms.length}`);
  }
  const [name] = wasms;
  if (record?.path !== name) throw new Error(`${label} wasm path mismatch: ${name} in ${dir}`);
  const data = fs.readFileSync(path.join(dir, name));
  if (!data.length || data.length !== record.bytes) throw new Error(`${label} wasm bytes mismatch: ${name}`);
  const digest = sha256(data);
  if (record.sha256 !== digest || (expectedSha256 != null && expectedSha256.toLowerCase() !== digest)) {
    throw new Error(`${label} wasm SHA-256 mismatch: ${name} in ${dir}`);
  }
  if (record.gzip9Bytes !== null && !(Number.isSafeInteger(record.gzip9Bytes) && record.gzip9Bytes > 0)) {
    throw new Error(`Invalid ${label} gzip9Bytes: ${name}`);
  }
}

export function verifySiteBundle(publicDir, options = {}) {
  const bundle = readBundle(publicDir, "site", options);
  const { hostWasm, embedWasm } = bundle.manifest;
  verifyWasm(bundle.dir, "Host", hostWasm, options.expectedHostSha256);
  verifyWasm(bundle.dir, "Embed", embedWasm, options.expectedEmbedSha256);
  return {
    ...bundle,
    hostWasmPath: hostWasm.path, hostWasmBytes: hostWasm.bytes,
    hostWasmSha256: hostWasm.sha256, hostWasmGzip9Bytes: hostWasm.gzip9Bytes,
    embedWasmPath: embedWasm.path, embedWasmBytes: embedWasm.bytes,
    embedWasmSha256: embedWasm.sha256, embedWasmGzip9Bytes: embedWasm.gzip9Bytes,
  };
}

export function verifyAppBundle(publicDir, options = {}) {
  const bundle = readBundle(publicDir, "app", options);
  const { wasm } = bundle.manifest;
  verifyWasm(bundle.dir, "App", wasm);
  if (bundle.wasmOptApplied) {
    if (wasm.ozBytes !== wasm.bytes || !wasm.gzip9Bytes ||
        !Number.isSafeInteger(wasm.rawBytes) || wasm.rawBytes <= 0 ||
        !Number.isSafeInteger(wasm.ozGzip9Bytes) || wasm.ozGzip9Bytes <= 0) {
      throw new Error(`Invalid wasm-opt measurements: ${bundle.manifestPath}`);
    }
  } else if (wasm.rawBytes !== wasm.bytes || wasm.ozBytes !== null || wasm.ozGzip9Bytes !== null) {
    throw new Error(`Invalid raw wasm measurements: ${bundle.manifestPath}`);
  }
  return {
    ...bundle, wasmPath: wasm.path, wasmBytes: wasm.bytes, wasmSha256: wasm.sha256,
    wasmGzip9Bytes: bundle.wasmOptApplied ? wasm.ozGzip9Bytes : wasm.gzip9Bytes,
  };
}
