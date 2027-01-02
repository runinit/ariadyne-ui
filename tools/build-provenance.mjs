// Bundle identity and verification are shared by the builder and Rust-free browser jobs.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { resolveExecutableOnPath } from "./browser.mjs";

export const SCHEMA_VERSION = 2;
export const VALID_PROFILES = Object.freeze(["dev-web", "release-fast", "release"]);
// Honor the module's target features. Binaryen 134's --all-features emits compact imports that Chromium rejects.
export const WASM_OPT_FLAGS = Object.freeze(["-Oz"]);
const APPS = ["docs", "docs-embed", "gallery", "dev-specimen"];
// Cargo can write dep-info before it finishes copying the Wasm binary.
const DEP_INFO_MTIME_SKEW_MS = 10_000;
const shared = "crates/ariadyne-ui";
const sourcePrefix = `${shared}/src/`;
const sharedSourceRe = /^crates\/ariadyne-(?!attributes\/)[^/]+\/src\//;
const REPO_ROOT = fileURLToPath(new URL("../", import.meta.url));
export const sha256 = (data) => createHash("sha256").update(data).digest("hex");

export function normalizeBasePath(raw = "") {
  const value = raw.trim().replace(/\/+$/, "");
  return !value || value.startsWith("/") ? value : `/${value}`;
}

export function usesRuntimeAssetRoot(profile, app) {
  if (app === "gallery") return profile === "release";
  return (app === "docs" || app === "docs-embed") && (profile === "release" || profile === "dev-web");
}

// An absent root means /assets. An empty meta value would resolve to //assets.
export function assetRootMeta(basePath) {
  if (!basePath) return "";
  const value = basePath.slice(1).replaceAll("&", "&amp;").replaceAll('"', "&quot;")
    .replaceAll("<", "&lt;").replaceAll(">", "&gt;");
  return `<meta name="DIOXUS_ASSET_ROOT" content="${value}">`;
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

function selection(values) {
  if (values == null) return null;
  if (!Array.isArray(values) || values.some((name) => typeof name !== "string" || !name.trim())) {
    throw new Error("Invalid features or specimens");
  }
  return [...new Set(values)].sort();
}

export function bundlePaths(repoRoot, {
  kind = "site", app = "docs", profile = "release", basePath = "",
  features, specimens, slug, specimenSlug, baseSlug: explicitSlug,
} = {}) {
  if (!VALID_PROFILES.includes(profile)) throw new Error(`Invalid profile: ${profile}`);
  if (kind === "site" ? app !== "docs" : kind !== "app" || !APPS.includes(app)) {
    throw new Error(`Invalid bundle kind/app: ${kind}/${app}`);
  }
  basePath = app === "gallery" ? "" : normalizeBasePath(basePath);
  const isolated = app === "dev-specimen";
  const identity = isolated ? { features: selection(features), specimens: selection(specimens) } : {};
  const baseSlug = isolated
    ? slug ?? specimenSlug ?? explicitSlug ?? `specimen-${sha256(JSON.stringify({ basePath, ...identity })).slice(0, 16)}`
    : basePathSlug(basePath);
  if (typeof baseSlug !== "string" || !/^[a-zA-Z0-9_+-]+$/.test(baseSlug)) throw new Error("Invalid bundle slug");
  const rootDir = path.resolve(repoRoot, "target", "bundles", `${kind}s`, app, profile, baseSlug);
  const publicDir = path.join(rootDir, "public");
  return {
    rootDir, publicDir, manifestPath: locateManifestPath(publicDir),
    profile, basePath, baseSlug, kind, app, ...identity,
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

// Hash names and contents together so missing, added and changed files all invalidate reuse.
export function digestFiles(dir, files) {
  const hash = createHash("sha256");
  for (const name of [...files].sort()) {
    const data = fs.readFileSync(path.join(dir, name));
    hash.update(`${name}\0${data.length}\0`).update(data);
  }
  return hash.digest("hex");
}

export function publicBundleDigest(dir) {
  const files = [];
  walk(dir, ".", files);
  return digestFiles(dir, files.map((name) => name.slice(2)));
}

function inside(root, name) {
  const rel = path.relative(root, name);
  return rel !== ".." && !rel.startsWith("../") && !path.isAbsolute(rel);
}

function real(name) {
  let parent = path.resolve(name);
  while (!fs.existsSync(parent)) parent = path.dirname(parent);
  return path.resolve(fs.realpathSync(parent), path.relative(parent, name));
}

// Cargo emits a primary Make rule and can include empty rules for prerequisites.
function dependencies(text) {
  const names = [];
  for (const line of text.replace(/\\\r?\n/g, " ").split(/\r?\n/)) {
    let word = "", target = true;
    for (let i = 0; i <= line.length; i++) {
      const c = line[i];
      if (c === "\\") {
        if (![" ", "\t", "$", "\\", "#", ":"].includes(line[++i])) throw new Error("invalid escape");
        word += line[i];
      } else if (c === "$" && line[i + 1] === "$") {
        word += "$";
        i++;
      } else if (c === "$") {
        throw new Error("unresolved Make variable");
      } else if (target && c === ":") {
        if (!word.trim()) throw new Error("empty target");
        target = false;
        word = "";
      } else if (c === undefined || c === "#" || (!target && /\s/.test(c))) {
        if (target && word.trim()) throw new Error("missing target separator");
        if (!target && word) names.push(word);
        word = "";
        if (c === "#") break;
      } else {
        word += c;
      }
    }
  }
  return new Set(names);
}

export function parseDepInfo(depFilePath, repoRoot, env = process.env, minMtimeMs = env.minMtimeMs) {
  try {
    const root = fs.realpathSync(repoRoot);
    const file = path.resolve(repoRoot, depFilePath);
    const stat = fs.statSync(file, { throwIfNoEntry: false });
    if (!stat?.isFile()) return { mode: "broad", reason: "missing dep-info" };
    const binary = file.endsWith(".d") && fs.statSync(file.slice(0, -2) + ".wasm", { throwIfNoEntry: false });
    if ((minMtimeMs != null && stat.mtimeMs < minMtimeMs) ||
        (binary && stat.mtimeMs + DEP_INFO_MTIME_SKEW_MS < binary.mtimeMs)) {
      return { mode: "broad", reason: "stale dep-info" };
    }
    const home = env.HOME ?? process.env.HOME;
    const external = [env.CARGO_HOME, env.RUSTUP_HOME, home && path.join(home, ".cargo"),
      home && path.join(home, ".rustup"), "/usr", "/lib", "/nix"].filter(Boolean).map(real);
    const files = new Set();
    let externalCount = 0;
    const contents = new TextDecoder("utf8", { fatal: true }).decode(fs.readFileSync(file));
    for (const raw of dependencies(contents)) {
      const resolved = path.resolve(root, raw);
      const name = real(resolved);
      if (inside(root, name)) {
        const rel = path.relative(root, name);
        if (rel.startsWith("target/") || rel === ".git" || rel.startsWith(".git/")) continue; // Generated OUT_DIR inputs and git repo metadata (e.g. symbolic vs detached HEAD) are not workspace source files.
        if (!fs.statSync(name, { throwIfNoEntry: false })?.isFile()) throw new Error("missing dependency");
        files.add(rel);
      } else if (!inside(root, resolved) && external.some((dir) => inside(dir, name))) {
        externalCount++;
      } else {
        throw new Error("unmapped dependency");
      }
    }
    if (!files.size) throw new Error("empty workspace dependency list");
    return { mode: "dep-info", files: [...files].sort(), externalCount };
  } catch (error) {
    return { mode: "broad", reason: error.code ?? error.message };
  }
}

export function computeDigestFromFiles(repoRoot, names) {
  const hash = createHash("sha256");
  const root = fs.realpathSync(repoRoot);
  const files = [...new Set(names)].sort().map((relPath) => {
    const name = path.resolve(root, relPath);
    if (!inside(root, name) || path.relative(root, name) !== relPath ||
        relPath.startsWith("target/") || relPath === ".git" || relPath.startsWith(".git/") ||
        fs.realpathSync(name) !== name) throw new Error(`Invalid tracked file: ${relPath}`);
    const data = fs.readFileSync(name);
    const fileHash = sha256(data);
    hash.update(`${relPath}\0${data.length}\0${fileHash}\n`);
    return { relPath, size: data.length, sha256: fileHash };
  });
  return { digest: hash.digest("hex"), fileCount: files.length, files };
}

function appFeatures(root, app, profile) {
  if (profile === "dev-web" && app === "docs") return ["default"];
  const file = path.join(root, "apps", app, "Cargo.toml");
  if (!fs.existsSync(file)) return null;
  const dependency = fs.readFileSync(file, "utf8").match(/^ariadyne-ui\s*=\s*\{([^}]+)\}/m)?.[1];
  if (!/default-features\s*=\s*false/.test(dependency)) return null;
  const list = dependency.match(/\bfeatures\s*=\s*(\[[^\]]*\])/)?.[1];
  if (!list) return null;
  try { return selection(JSON.parse(list)); } catch { return null; }
}

// Only narrow CSS when both the Cargo feature closure and generator's tier map are known.
function enabledStyles(root, features) {
  const generator = path.join(root, "tools/css.py");
  if (!features?.length || !fs.existsSync(generator)) return null;
  const requiredTiers = ["primitives", "organisms", "overlays", "charts", "effects", "webgl"];
  const tiers = [...requiredTiers, "grid", "workflow-editor"];
  const cargo = fs.readFileSync(path.join(root, shared, "Cargo.toml"), "utf8");
  const enabled = new Set(features);
  for (const feature of enabled) {
    if (![...tiers, "core"].includes(feature)) return null;
    const deps = cargo.match(new RegExp(`^${feature}\\s*=\\s*\\[([^\\]]*)\\]`, "m"))?.[1];
    if (deps === undefined) return null;
    for (const [, dep] of deps.matchAll(/"([^"/]+)"/g)) enabled.add(dep);
  }
  const source = fs.readFileSync(generator, "utf8");
  const mapping = source.match(/^TIER_STEMS = \{\n([\s\S]*?)^\}/m)?.[1];
  if (!mapping) return null;
  const assignments = new Map();
  const seen = new Set();
  const rest = mapping.replace(/"([\w-]+)":\s*(?:frozenset\()?\{([^}]*)\}\)?,?/g, (_, tier, stems) => {
    if (!tiers.includes(tier) || seen.has(tier) || stems.replace(/"[\w-]+"|[,\s]/g, "")) return "?";
    seen.add(tier);
    for (const [, stem] of stems.matchAll(/"([\w-]+)"/g)) {
      if (assignments.has(stem)) return "?";
      assignments.set(stem, tier);
    }
    return "";
  });
  const order = path.join(root, shared, "styles/order.txt");
  if (rest.trim() || requiredTiers.some((tier) => !seen.has(tier)) || !fs.existsSync(order)) return null;
  const stems = fs.readFileSync(order, "utf8").trim().split(/\s+/);
  if (stems.length !== assignments.size || stems.some((name) => !assignments.has(name))) return null;
  return (name) => {
    if (!name.startsWith(`${shared}/`)) return true;
    const asset = name.match(/\/assets\/ariadyne(?:-([\w-]+))?\.css$/);
    if (asset) {
      const key = asset[1]?.endsWith("-embedded")
        ? asset[1].slice(0, -"-embedded".length)
        : asset[1];
      return enabled.has(key);
    }
    const style = name.match(/\/styles\/([\w-]+)(?:\.base)?\.css$/);
    return !style || !assignments.has(style[1]) || enabled.has(assignments.get(style[1]));
  };
}

function sharedCrateDirs(repoRoot) {
  const cratesDir = path.join(repoRoot, "crates");
  if (!fs.existsSync(cratesDir)) return [shared];
  const dirs = fs.readdirSync(cratesDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name.startsWith("ariadyne-"))
    .map((entry) => `crates/${entry.name}`)
    .sort();
  return dirs.length ? dirs : [shared];
}

function appFiles(repoRoot, app, features, specimens) {
  const pkg = app === "dev-specimen" ? "apps/gallery" : `apps/${app}`;
  const crateDirs = sharedCrateDirs(repoRoot);
  const mandatory = ["Cargo.toml", "Cargo.lock", `${pkg}/Cargo.toml`];
  for (const crateDir of crateDirs) {
    if (fs.existsSync(path.join(repoRoot, crateDir, "Cargo.toml"))) {
      mandatory.push(`${crateDir}/Cargo.toml`);
    }
    if (fs.existsSync(path.join(repoRoot, crateDir, "build.rs"))) {
      mandatory.push(`${crateDir}/build.rs`);
    }
  }
  if (app === "docs") {
    mandatory.push("docs/inventory.json", "apps/docs-embed/src/config.rs", "apps/docs-embed/src/routing.rs");
    walk(repoRoot, "apps/docs-embed/src/examples/phase3_overlays", mandatory);
    if (fs.existsSync(path.join(repoRoot, "apps/docs-embed/src/examples/shape_studio.rs"))) {
      mandatory.push("apps/docs-embed/src/examples/shape_studio.rs");
    }
  }
  for (const name of [`${pkg}/Dioxus.toml`, `${pkg}/build.rs`]) {
    if (fs.existsSync(path.join(repoRoot, name))) mandatory.push(name);
  }
  if (app === "dev-specimen" && specimens?.includes("hydration")) {
    for (const name of ["apps/gallery/src/hydration_app.rs", "apps/gallery/src/bin/ssr_render.rs"]) {
      if (fs.existsSync(path.join(repoRoot, name))) mandatory.push(name);
    }
  }
  const sources = [];
  const ignore = ["target", ".git", "node_modules"];
  for (const crateDir of crateDirs) {
    // Host-compiled proc-macro crates may be omitted from wasm32 `.d` dep-info, so always hash them.
    if (crateDir === "crates/ariadyne-attributes") {
      walk(repoRoot, `${crateDir}/src`, mandatory, ignore);
    } else {
      walk(repoRoot, `${crateDir}/src`, sources, ignore);
    }
  }
  const dirs = app === "dev-specimen"
    ? [`${shared}/assets`, `${shared}/styles`, `${pkg}/assets`]
    : [`${shared}/assets`, `${shared}/styles`, `${pkg}/src`, `${pkg}/assets`];
  for (const dir of dirs) {
    walk(repoRoot, dir, mandatory, ignore);
  }
  const include = enabledStyles(repoRoot, features);
  return { mandatory: include ? mandatory.filter(include) : mandatory, sources };
}

export function computeAppInputDigest(repoRoot, app, {
  basePath = "", profile = "release", depInfoPath, features,
  specimens, env = process.env, minMtimeMs, saved,
} = {}) {
  if (!APPS.includes(app)) throw new Error(`Invalid app: ${app}`);
  if (!VALID_PROFILES.includes(profile)) throw new Error(`Invalid profile: ${profile}`);
  features = selection(features === undefined ? appFeatures(repoRoot, app, profile) : features);
  specimens = selection(specimens);
  const { mandatory, sources } = appFiles(repoRoot, app, features, specimens);
  if (usesRuntimeAssetRoot(profile, app)) {
    mandatory.push("tools/docs-build.mjs", "tools/build-provenance.mjs");
  }
  const cargoProfile = profile === "release" ? "wasm-release" : profile;
  const depName = app === "dev-specimen" ? "gallery" : app;
  const depFile = path.relative(repoRoot, path.resolve(repoRoot,
    depInfoPath ?? `target/wasm32-unknown-unknown/${cargoProfile}/${depName}.d`));
  let dep = saved ?? parseDepInfo(depFile, repoRoot, env, minMtimeMs);
  const tracked = saved?.trackedFiles ?? dep.files ?? [];
  const subset = tracked.filter((name) => sharedSourceRe.test(name));
  const broad = new Set(sources);
  const entrypoints = [`${sourcePrefix}lib.rs`, `${sourcePrefix}ui/mod.rs`];
  if (dep.mode === "dep-info" && (!subset.length || subset.some((name) => !broad.has(name)) ||
      entrypoints.some((name) => broad.has(name) && !subset.includes(name)))) {
    if (saved) throw new Error(`Stale ${app} input file list`);
    dep = { mode: "broad", reason: "incomplete library dependency list" };
  }
  const narrow = dep.mode === "dep-info";
  const names = mandatory.concat(narrow ? tracked : sources);
  // Isolated binaries import gallery modules by path, including their helpers.
  if (app === "dev-specimen" && !narrow) walk(repoRoot, "apps/gallery/src", names, ["target", ".git", "node_modules"]);
  const result = computeDigestFromFiles(repoRoot, names);
  const depInfoCoverage = saved?.depInfoCoverage ?? {
    depFile, narrowedFrom: sources.length, tracked: narrow ? subset.length : sources.length,
    externalCount: dep.externalCount ?? 0, reason: dep.reason ?? null,
  };
  return {
    app, basePath: normalizeBasePath(basePath), ...result, mode: dep.mode, features,
    ...(specimens && { specimens }), depInfoCoverage, trackedFiles: result.files.map((f) => f.relPath),
  };
}

export function manifestInputs({ digest, fileCount, mode, features, specimens, depInfoCoverage, trackedFiles }) {
  return { digest, fileCount, mode, features, ...(specimens && { specimens }), depInfoCoverage, trackedFiles };
}

function siteDigest(repoRoot, { docs, docsEmbed }, profile, basePath, wasmOptApplied) {
  const orderEmbedCssSha256 = sha256(fs.readFileSync(path.join(repoRoot, "tools/order_embed_css.py")));
  const site = sha256(JSON.stringify({
    schemaVersion: SCHEMA_VERSION, docs, docsEmbed,
    profile, basePath, wasmOptApplied: Boolean(wasmOptApplied), orderEmbedCssSha256,
  }));
  return { orderEmbedCssSha256, site };
}

export function computeSiteInputDigests(repoRoot, {
  profile, basePath = "", wasmOptApplied = false, env, features,
} = {}) {
  basePath = normalizeBasePath(basePath);
  const docs = computeAppInputDigest(repoRoot, "docs", { profile, basePath, env, features });
  const docsEmbed = computeAppInputDigest(repoRoot, "docs-embed", { profile, basePath: `${basePath}/embed`, env, features });
  const digests = { docs: docs.digest, docsEmbed: docsEmbed.digest };
  return {
    ...digests, docsFileCount: docs.fileCount, docsEmbedFileCount: docsEmbed.fileCount,
    apps: { docs: manifestInputs(docs), "docs-embed": manifestInputs(docsEmbed) },
    ...siteDigest(repoRoot, digests, profile, basePath, wasmOptApplied),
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
  const wasmOpt = probeWasmOpt ? version("wasm-opt") : null;
  return {
    rustc: version("rustc"), dx: version("dx"), wasmOpt,
    ...(wasmOpt && { wasmOptSha256: sha256(fs.readFileSync(resolveExecutableOnPath("wasm-opt", { PATH }))) }),
  };
}

export function locateManifestPath(publicDir) {
  return path.join(path.dirname(path.resolve(publicDir)), "provenance.json");
}

function checkSelection(inputs, features, specimens) {
  const { mode, trackedFiles, depInfoCoverage: coverage } = inputs ?? {};
  if (!["broad", "dep-info"].includes(mode) || !Array.isArray(trackedFiles) ||
      trackedFiles.length !== inputs.fileCount || trackedFiles.some((name, i) =>
        typeof name !== "string" || !name || (i && name <= trackedFiles[i - 1])) ||
      !isDeepStrictEqual(inputs.features, selection(inputs.features)) ||
      (inputs.specimens !== undefined && !isDeepStrictEqual(inputs.specimens, selection(inputs.specimens))) ||
      typeof coverage?.depFile !== "string" || !coverage.depFile ||
      ![coverage.tracked, coverage.narrowedFrom, coverage.externalCount].every((n) => Number.isSafeInteger(n) && n >= 0) ||
      coverage.tracked !== trackedFiles.filter((name) => sharedSourceRe.test(name)).length ||
      coverage.tracked > coverage.narrowedFrom ||
      (mode === "dep-info" ? !coverage.tracked || coverage.reason !== null :
        coverage.tracked !== coverage.narrowedFrom || typeof coverage.reason !== "string" || !coverage.reason)) {
    throw new Error("Invalid provenance.json input coverage or tracked files");
  }
  if (features !== undefined && !isDeepStrictEqual(inputs.features, selection(features))) {
    throw new Error("Bundle features mismatch");
  }
  if (specimens !== undefined && !isDeepStrictEqual(inputs.specimens ?? null, selection(specimens))) {
    throw new Error("Bundle specimens mismatch");
  }
}

function readBundle(publicDir, kind, {
  repoRoot = REPO_ROOT, app, expectedProfile = null, allowedProfiles = null,
  expectedBasePath = null, checkInputs = true, checkWorktree = true,
  expectedToolchain = null, env = process.env,
  features, specimens, expectedFeatures = features, expectedSpecimens = specimens,
  checkDepInfo = false, depInfoPath,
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
  if (usesRuntimeAssetRoot(profile, kind === "site" ? "docs" : app)) {
    for (const index of indexes) {
      const html = fs.readFileSync(path.join(dir, index), "utf8");
      const expected = assetRootMeta(index === "index.html" ? basePath : `${basePath}/embed`);
      const tags = html.match(/<meta\b[^>]*\bname\s*=\s*["']?DIOXUS_ASSET_ROOT\b[^>]*>/gi) ?? [];
      if (tags.join("") !== expected) throw new Error(`Wrong Dioxus asset root in ${index}`);
    }
  }
  if (checkWorktree && worktree.sourceRoot !== resolveSourceRoot(repoRoot, env)) {
    throw new Error(`Cross-worktree bundle mismatch: ${worktree.sourceRoot} in ${manifestPath}`);
  }
  if (expectedToolchain && (toolchain.rustc !== expectedToolchain.rustc || toolchain.dx !== expectedToolchain.dx ||
      (wasmOptApplied && (expectedToolchain.wasmOpt !== toolchain.wasmOpt ||
        expectedToolchain.wasmOptSha256 !== toolchain.wasmOptSha256)))) {
    throw new Error(`Bundle toolchain mismatch: ${manifestPath}`);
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
  const apps = kind === "site" ? ["docs", "docs-embed"] : [app];
  for (const name of apps) {
    const record = kind === "site" ? inputs.apps?.[name] : inputs;
    checkSelection(record, expectedFeatures, expectedSpecimens);
    if (!checkInputs) continue;
    if (name !== "dev-specimen" && expectedFeatures === undefined &&
        !isDeepStrictEqual(record.features, appFeatures(repoRoot, name, profile))) {
      throw new Error(`Stale ${name} features`);
    }
    const current = computeAppInputDigest(repoRoot, name, {
      profile, env, depInfoPath, features: record.features, specimens: record.specimens,
      saved: checkDepInfo ? undefined : record,
    });
    const key = name === "docs" ? "docs" : "docsEmbed";
    if (record.digest !== current.digest || record.fileCount !== current.fileCount ||
        record.mode !== current.mode || !isDeepStrictEqual(record.trackedFiles, current.trackedFiles) ||
        (kind === "site" && (inputs[key] !== current.digest || inputs[key + "FileCount"] !== current.fileCount))) {
      throw new Error(`Stale ${name} input digest, mode or tracked files: ${manifestPath}`);
    }
  }
  if (checkInputs && kind === "site") {
    const { orderEmbedCssSha256, site } = siteDigest(repoRoot, inputs, profile, basePath, wasmOptApplied);
    if (inputs.orderEmbedCssSha256 !== orderEmbedCssSha256 || inputs.site !== site) {
      throw new Error(`Stale site input digest: ${manifestPath}`);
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
  verifyPublicBundle(bundle);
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
  verifyPublicBundle(bundle);
  return {
    ...bundle, wasmPath: wasm.path, wasmBytes: wasm.bytes, wasmSha256: wasm.sha256,
    wasmGzip9Bytes: bundle.wasmOptApplied ? wasm.ozGzip9Bytes : wasm.gzip9Bytes,
  };
}

function verifyPublicBundle(bundle) {
  const expected = bundle.manifest.publicSha256;
  if (typeof expected !== "string" || !/^[a-f0-9]{64}$/.test(expected) ||
      publicBundleDigest(bundle.dir) !== expected) {
    throw new Error(`Public bundle SHA-256 mismatch: ${bundle.dir}`);
  }
}
