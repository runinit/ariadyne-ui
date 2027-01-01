// Build one app or assemble a site from independently verified host and embed caches.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import {
  SCHEMA_VERSION, WASM_OPT_FLAGS, assetRootMeta, bundlePaths, computeAppInputDigest, computeSiteInputDigests,
  manifestInputs, normalizeBasePath, publicBundleDigest, readToolchainVersions, resolveSourceRoot, sha256,
  usesRuntimeAssetRoot, verifyAppBundle, verifySiteBundle,
} from "./build-provenance.mjs";

const repoRoot = fileURLToPath(new URL("../", import.meta.url));
const { values: flags } = parseArgs({
  options: {
    profile: { type: "string", default: "release" },
    "base-path": { type: "string", default: "" },
    app: { type: "string", default: "site" },
    features: { type: "string" },
    specimens: { type: "string" },
    slug: { type: "string" },
    "dep-info-path": { type: "string" },
    "assemble-only": { type: "boolean" },
    force: { type: "boolean" },
    "no-wasm-opt": { type: "boolean" },
    "require-wasm-opt": { type: "boolean" },
    "measure-gzip": { type: "boolean" },
    "print-path": { type: "boolean" },
    json: { type: "boolean" },
  },
});
const { profile } = flags;
const assembleOnly = flags["assemble-only"];
const basePath = normalizeBasePath(flags["base-path"]);
const specimen = {
  features: flags.features?.split(","), specimens: flags.specimens?.split(","), slug: flags.slug,
};
const depInfoPath = flags["dep-info-path"];
const measure = profile === "release" || flags["measure-gzip"];
const gzip9 = (data) => gzipSync(data, { level: 9 }).length;
const elapsed = (start) => ((performance.now() - start) / 1000).toFixed(2);
const log = flags.json || flags["print-path"] ? console.error : console.log;

function run(cmd, args, env = process.env) {
  execFileSync(cmd, args, {
    cwd: repoRoot, env, stdio: ["ignore", flags.json || flags["print-path"] ? 2 : 1, 2],
  });
}

function buildDx({ app, basePath, features, specimens }) {
  const output = path.join(repoRoot, "target/dx", app);
  const cleaned = new Set(["debug", "release", profile]);
  for (const name of cleaned) {
    fs.rmSync(path.join(output, name), { recursive: true, force: true });
  }
  const args = ["build", "--package", app, "--web"];
  if (profile === "release") args.push("--release");
  else args.push("--profile", profile, "--debug-symbols", "false");
  // Keep per-app metadata out of rustc's inputs. Dioxus 0.7.10 reads the base from HTML in this mode.
  if (usesRuntimeAssetRoot(profile, app)) {
    const cargoProfile = profile === "release" ? "wasm-release" : profile;
    args.push(`--cargo-args=--config=profile.${cargoProfile}.package.dioxus-cli-config.debug-assertions=true`);
  }
  // Match the two dev dependency graphs without changing the release host or direct dx builds.
  if (profile === "dev-web" && (app === "docs" || app === "docs-embed")) {
    args.push("--features", app === "docs" ? "ariadyne-ui/default,web-sys/UrlSearchParams" : "dioxus/router");
  }
  if (basePath) args.push("--base-path", basePath);
  if (features?.length) args.push("--no-default-features", "--features", features.join(","));
  run("dx", args, specimens?.length ? { ...process.env, ARIADYNE_SPECIMENS: specimens.join(",") } : process.env);

  const candidates = fs.readdirSync(output, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .filter((name) => fs.statSync(path.join(output, name, "web/public/index.html"), { throwIfNoEntry: false })?.isFile());
  if (candidates.length !== 1 || !cleaned.has(candidates[0])) {
    throw new Error(`Expected exactly 1 fresh web/public/index.html under ${output}, found ${candidates.join(", ") || "none"}`);
  }
  return path.join(output, candidates[0], "web/public");
}

function rootWasm(app, config, rawSha256, rawBytes) {
  if (!basePath || (app !== "docs" && app !== "docs-embed")) return null;
  const root = bundlePaths(repoRoot, {
    kind: "app", app, profile, basePath: app === "docs-embed" ? "/embed" : "",
  });
  // The verified builder digest covers the flags. dx still generates the base-specific assets.
  const wasm = reuse(root, config)?.wasm;
  if (wasm?.rawSha256 !== rawSha256 || wasm.rawBytes !== rawBytes) return null;
  const data = fs.readFileSync(path.join(root.publicDir, wasm.path));
  return sha256(data) === wasm.sha256 ? data : null;
}

function stageWasm(dir, app, config) {
  const optimize = config.wasmOptApplied;
  const assets = path.join(dir, "assets");
  const files = fs.readdirSync(assets, { recursive: true }).filter((name) => /\.wasm$/i.test(name));
  if (files.length !== 1) throw new Error(`Expected exactly 1 wasm under ${assets}, found ${files.length}`);
  const name = path.join(assets, files[0]);
  const raw = fs.readFileSync(name);
  const rawSha256 = sha256(raw);
  let data = raw;
  if (optimize) {
    const cached = rootWasm(app, config, rawSha256, raw.length);
    if (cached) {
      data = cached;
      fs.writeFileSync(name, data);
      log(`${app}: reused verified root optimization for identical raw Wasm`);
    } else {
      run("wasm-opt", [...WASM_OPT_FLAGS, name, "-o", `${name}.oz`]);
      fs.renameSync(`${name}.oz`, name);
      data = fs.readFileSync(name);
    }
  }
  return {
    path: path.relative(dir, name).split(path.sep).join("/"),
    bytes: data.length, sha256: optimize ? sha256(data) : rawSha256,
    rawBytes: raw.length, rawSha256, gzip9Bytes: measure ? gzip9(raw) : null,
    ozBytes: optimize ? data.length : null, ozGzip9Bytes: optimize ? gzip9(data) : null,
  };
}

function describe(wasm) {
  const sizes = `${wasm.rawBytes} raw` + (wasm.gzip9Bytes ? ` / ${wasm.gzip9Bytes} gzip -9` : "");
  return sizes + (wasm.ozBytes ? ` → ${wasm.ozBytes} -Oz / ${wasm.ozGzip9Bytes} gzip -9` : "") + " bytes";
}

function siteWasm(wasm, prefix = "") {
  return {
    path: prefix + wasm.path, bytes: wasm.bytes, sha256: wasm.sha256,
    gzip9Bytes: wasm.ozGzip9Bytes ?? wasm.gzip9Bytes,
  };
}

function verify(paths, dir, config) {
  const options = {
    repoRoot, expectedProfile: profile, expectedBasePath: paths.basePath,
    expectedToolchain: config.toolchain, checkDepInfo: true, depInfoPath,
    expectedFeatures: paths.features, expectedSpecimens: paths.specimens,
  };
  const { manifest } = paths.kind === "site"
    ? verifySiteBundle(dir, options)
    : verifyAppBundle(dir, { ...options, app: paths.app });
  if (manifest.wasmOptApplied !== config.wasmOptApplied) throw new Error("wasm-opt policy changed");
  return manifest;
}

function reuse(paths, config) {
  if (flags.force || !fs.existsSync(paths.manifestPath)) return null;
  let manifest;
  try {
    manifest = verify(paths, paths.publicDir, config);
  } catch (error) {
    log(`${paths.kind === "site" ? "site" : paths.app}: cache rejected — ${error.message}`);
    return null;
  }
  // Measuring a previously unmeasured dev bundle needs neither dx nor repackaging.
  if (measure && !manifest.wasmOptApplied) {
    const records = paths.kind === "site" ? [manifest.hostWasm, manifest.embedWasm] : [manifest.wasm];
    const missing = records.filter((record) => record.gzip9Bytes === null);
    if (missing.length) {
      for (const record of missing) {
        record.gzip9Bytes = gzip9(fs.readFileSync(path.join(paths.publicDir, record.path)));
      }
      const temp = `${paths.manifestPath}.${process.pid}`;
      fs.writeFileSync(temp, JSON.stringify(manifest, null, 2) + "\n");
      fs.renameSync(temp, paths.manifestPath);
    }
  }
  return manifest;
}

function publish(paths, config, stage) {
  fs.mkdirSync(paths.rootDir, { recursive: true });
  const temp = fs.mkdtempSync(path.join(paths.rootDir, ".stage-"));
  const dir = path.join(temp, "public");
  const stagedManifest = path.join(temp, "provenance.json");
  const previous = path.join(temp, "previous");
  try {
    const manifest = {
      schemaVersion: SCHEMA_VERSION, kind: paths.kind, app: paths.app, profile,
      basePath: paths.basePath, ...config, ...stage(dir),
    };
    manifest.publicSha256 = publicBundleDigest(dir);
    fs.writeFileSync(stagedManifest, JSON.stringify(manifest, null, 2) + "\n");
    verify(paths, dir, config);
    if (fs.existsSync(paths.publicDir)) fs.renameSync(paths.publicDir, previous);
    try {
      fs.renameSync(dir, paths.publicDir);
      fs.renameSync(stagedManifest, paths.manifestPath);
    } catch (error) {
      if (fs.existsSync(paths.publicDir)) fs.renameSync(paths.publicDir, dir);
      if (fs.existsSync(previous)) fs.renameSync(previous, paths.publicDir);
      throw error;
    }
    return manifest;
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

function buildApp(app, config) {
  const paths = bundlePaths(repoRoot, {
    kind: "app", app, profile, basePath: app === "docs-embed" ? `${basePath}/embed` : basePath, ...specimen,
  });
  const start = performance.now();
  if (assembleOnly) return { ...paths, manifest: verify(paths, paths.publicDir, config) };
  const cached = reuse(paths, config);
  if (cached) {
    log(`${app}: reused verified ${profile} bundle (${paths.baseSlug}) in ${elapsed(start)}s — ${describe(cached.wasm)}`);
    return { ...paths, reused: true, manifest: cached };
  }
  // Protect against concurrent edits even when dx changes the dependency set.
  const snapshot = () => computeAppInputDigest(repoRoot, app, { ...paths, saved: { mode: "broad" } }).digest;
  const before = snapshot();
  const output = buildDx(paths);
  const inputs = manifestInputs(computeAppInputDigest(repoRoot, app, { ...paths, depInfoPath }));
  if (snapshot() !== before) throw new Error(`Source changed while building ${app}, retry the build`);
  const buildTime = elapsed(start);
  const packStart = performance.now();
  const manifest = publish(paths, config, (dir) => {
    fs.cpSync(output, dir, { recursive: true });
    if (paths.basePath && (profile === "release" || usesRuntimeAssetRoot(profile, app))) {
      const index = path.join(dir, "index.html");
      const html = fs.readFileSync(index, "utf8");
      fs.writeFileSync(index, html.replace("</head>", () => assetRootMeta(paths.basePath) + "</head>"));
    }
    return { inputs, wasm: stageWasm(dir, app, config) };
  });
  log(`${app}: rebuilt ${profile} (${paths.baseSlug}) — build/link ${buildTime}s, wasm-opt/pack ${elapsed(packStart)}s, ${describe(manifest.wasm)}`);
  return { ...paths, reused: false, manifest };
}

function copyRsTree(repoRoot, sourceDir, destRoot) {
  if (!fs.existsSync(sourceDir)) return;
  const entries = fs.readdirSync(sourceDir, { withFileTypes: true })
    .sort((a, b) => a.name.localeCompare(b.name));
  for (const entry of entries) {
    const full = path.join(sourceDir, entry.name);
    if (entry.isDirectory()) {
      copyRsTree(repoRoot, full, destRoot);
    } else if (entry.isFile() && entry.name.endsWith(".rs")) {
      const relPosixPath = path.relative(repoRoot, full).split(path.sep).join("/");
      const dest = path.join(destRoot, "sources", relPosixPath);
      fs.mkdirSync(path.dirname(dest), { recursive: true });
      fs.copyFileSync(full, dest);
    }
  }
}

function copyLibrarySources(repoRoot, destRoot) {
  const cratesDir = path.join(repoRoot, "crates");
  if (!fs.existsSync(cratesDir)) return;
  const entries = fs.readdirSync(cratesDir, { withFileTypes: true })
    .sort((a, b) => a.name.localeCompare(b.name));
  for (const entry of entries) {
    if (!entry.isDirectory() || !entry.name.startsWith("ariadyne-")) continue;
    for (const sub of ["ui", "blocks"]) {
      copyRsTree(repoRoot, path.join(cratesDir, entry.name, "src", sub), destRoot);
    }
  }
}

function buildSite(paths, config) {
  const cached = !assembleOnly && reuse(paths, config);
  if (cached) {
    log(`site: reused verified ${profile} bundle (${paths.baseSlug}) — 0 repackaging`);
    if (measure) {
      for (const [app, wasm] of [["docs", cached.hostWasm], ["docs-embed", cached.embedWasm]]) {
        log(`${app}: reused ${wasm.bytes} bytes / ${wasm.gzip9Bytes} gzip -9`);
      }
    }
    return { ...paths, reused: true, manifest: cached };
  }
  const docs = buildApp("docs", config);
  // Assembly runs without Rust. Require the embed to match the verified host toolchain.
  config.toolchain ??= docs.manifest.toolchain;
  const embed = buildApp("docs-embed", config);
  const start = performance.now();
  const inputs = computeSiteInputDigests(repoRoot, { profile, basePath, wasmOptApplied: config.wasmOptApplied });
  if (inputs.docs !== docs.manifest.inputs.digest || inputs.docsEmbed !== embed.manifest.inputs.digest) {
    throw new Error("Source changed while building docs and embed, retry the build");
  }
  const manifest = publish(paths, config, (dir) => {
    fs.cpSync(docs.publicDir, dir, { recursive: true });
    fs.cpSync(embed.publicDir, path.join(dir, "embed"), { recursive: true });
    copyLibrarySources(repoRoot, dir);
    run("python3", ["tools/order_embed_css.py", "--host", path.join(dir, "index.html")]);
    run("python3", ["tools/order_embed_css.py", "--share-fonts", path.join(dir, "embed/index.html")]);
    fs.writeFileSync(path.join(dir, ".nojekyll"), "");
    fs.copyFileSync(path.join(dir, "index.html"), path.join(dir, "404.html"));
    return {
      inputs, hostWasm: siteWasm(docs.manifest.wasm),
      embedWasm: siteWasm(embed.manifest.wasm, "embed/"),
    };
  });
  log(`site: rebuilt ${profile} bundle (${paths.baseSlug}) — pack ${elapsed(start)}s`);
  return { ...paths, reused: false, manifest };
}

function main() {
  if (flags.json && flags["print-path"]) throw new Error("Choose --json or --print-path");
  if (flags["require-wasm-opt"] && (flags["no-wasm-opt"] || profile !== "release")) {
    throw new Error("--require-wasm-opt requires release without --no-wasm-opt");
  }
  const site = flags.app === "site";
  if (assembleOnly && (!site || flags.force || !flags["require-wasm-opt"])) {
    throw new Error("--assemble-only requires a site with --require-wasm-opt and without --force");
  }
  if (flags.app !== "dev-specimen" && Object.values(specimen).some((value) => value !== undefined)) {
    throw new Error("--features, --specimens and --slug require --app=dev-specimen");
  }
  if (site && depInfoPath) throw new Error("--dep-info-path requires an individual app");
  const paths = bundlePaths(repoRoot, {
    kind: site ? "site" : "app", app: site ? "docs" : flags.app, profile, basePath, ...specimen,
  });
  const { HOME, PATH } = process.env;
  if (HOME) process.env.PATH = [PATH, `${HOME}/.cargo/bin`, `${HOME}/.local/bin`].join(path.delimiter);
  const toolchain = assembleOnly ? null : readToolchainVersions(process.env, profile === "release" && !flags["no-wasm-opt"]);
  if (!assembleOnly && flags["require-wasm-opt"] && !toolchain.wasmOpt) throw new Error("Required wasm-opt not found");
  const config = {
    worktree: { sourceRoot: resolveSourceRoot(repoRoot) }, toolchain,
    wasmOptApplied: assembleOnly || (profile === "release" && !flags["no-wasm-opt"] && Boolean(toolchain.wasmOpt)),
  };
  const result = site ? buildSite(paths, config) : buildApp(flags.app, config);
  if (flags.json) console.log(JSON.stringify(result));
  else if (flags["print-path"]) console.log(result.publicDir);
}

try {
  main();
} catch (error) {
  console.error(`docs-build: ${error.message}`);
  process.exitCode = 1;
}
