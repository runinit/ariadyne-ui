// Environment, git/toolchain provenance, browser capability probing, and gap recording.
import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const HASHED_ASSET_EXTENSIONS = new Set([".wasm", ".js", ".css", ".woff2"]);

function execFileSafe(command, args, options = {}) {
  try {
    return execFileSync(command, args, {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: options.timeout ?? 5000,
      env: options.env ?? process.env,
      cwd: options.cwd,
      maxBuffer: 16 * 1024 * 1024,
    });
  } catch {
    return null;
  }
}

function walkFiles(root, current = root, out = []) {
  let entries;
  try {
    entries = fs.readdirSync(current, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const entry of entries) {
    const abs = path.join(current, entry.name);
    if (entry.isDirectory()) {
      walkFiles(root, abs, out);
    } else if (entry.isFile()) {
      out.push(abs);
    }
  }
  return out;
}

function hashFileBuffer(buf) {
  return {
    bytes: buf.byteLength,
    gzip9Bytes: zlib.gzipSync(buf, { level: 9 }).byteLength,
    sha256: crypto.createHash("sha256").update(buf).digest("hex"),
  };
}

export function hashDirectoryAssets(dir) {
  const resolvedDir = path.resolve(dir);
  const collected = [];
  for (const subdir of ["assets", "embed/assets"]) {
    const absSubdir = path.join(resolvedDir, ...subdir.split("/"));
    if (!fs.existsSync(absSubdir) || !fs.statSync(absSubdir).isDirectory()) continue;
    for (const absFile of walkFiles(absSubdir)) {
      if (!HASHED_ASSET_EXTENSIONS.has(path.extname(absFile).toLowerCase())) continue;
      const relPath = path.relative(resolvedDir, absFile).split(path.sep).join("/");
      collected.push({ relPath, absFile });
    }
  }
  collected.sort((a, b) => (a.relPath < b.relPath ? -1 : a.relPath > b.relPath ? 1 : 0));

  const files = collected.map(({ relPath, absFile }) => ({
    relPath,
    ...hashFileBuffer(fs.readFileSync(absFile)),
  }));

  const pickWasm = (pattern) => files.find((file) => pattern.test(file.relPath)) ?? null;
  const hostWasm = pickWasm(/^assets\/.*\.wasm$/i);
  const embedWasm = pickWasm(/^embed\/assets\/.*\.wasm$/i);
  const summary = {
    hostWasmPath: hostWasm?.relPath ?? null,
    hostWasmBytes: hostWasm?.bytes ?? null,
    hostWasmGzip9Bytes: hostWasm?.gzip9Bytes ?? null,
    hostWasmSha256: hostWasm?.sha256 ?? null,
    embedWasmPath: embedWasm?.relPath ?? null,
    embedWasmBytes: embedWasm?.bytes ?? null,
    embedWasmGzip9Bytes: embedWasm?.gzip9Bytes ?? null,
    embedWasmSha256: embedWasm?.sha256 ?? null,
    totalBytes: files.reduce((sum, file) => sum + file.bytes, 0),
    totalGzip9Bytes: files.reduce((sum, file) => sum + file.gzip9Bytes, 0),
  };

  return { dir: resolvedDir, files, summary };
}

function normalizeHeaderKey(key) {
  return String(key).toLowerCase().replace(/[^a-z0-9]/g, "");
}

function getHeader(headers, name) {
  if (!headers || typeof headers !== "object") return null;
  const wanted = normalizeHeaderKey(name);
  for (const [key, value] of Object.entries(headers)) {
    if (normalizeHeaderKey(key) !== wanted) continue;
    if (value == null) return null;
    return String(value);
  }
  return null;
}

function findSnapshotRootHeaders(snapshotMeta) {
  const headers = snapshotMeta?.headers;
  if (!headers || typeof headers !== "object") return null;
  for (const key of ["index.html", "/index.html", "/"]) {
    if (headers[key]) return headers[key];
  }
  const basePath = snapshotMeta?.basePath ?? "";
  for (const key of [`${basePath}/index.html`, `${basePath}/`, `${basePath || "/"}`]) {
    if (headers[key]) return headers[key];
  }
  const valueKeys = Object.keys(headers).map(normalizeHeaderKey);
  if (valueKeys.includes(normalizeHeaderKey("etag")) || valueKeys.includes(normalizeHeaderKey("last-modified"))) {
    return headers;
  }
  return null;
}

export async function verifyPublishedProvenance({ publishedUrl, snapshotMeta } = {}) {
  if (!publishedUrl) {
    return {
      status: "local-only",
      publishedUrl: null,
      deployment: null,
      workflowRun: null,
      liveHeaders: null,
      assetChecks: [],
      notes: ["Local bundle run; no published URL verified."],
    };
  }

  const notes = [];
  let deployment = null;
  let runs = null;
  let liveHeaders = null;

  const deploymentRaw = execFileSafe("gh", [
    "api",
    "repos/runinit/ariadyne-ui/deployments?environment=github-pages",
    "--jq",
    ".[0] | {id, sha, created_at, updated_at, environment, creator: .creator.login}",
  ]);
  if (!deploymentRaw) {
    notes.push("Could not query GitHub Pages deployments via gh CLI.");
  } else {
    try {
      const parsed = JSON.parse(deploymentRaw.trim());
      if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
        deployment = parsed;
      } else if (parsed === null) {
        notes.push("No GitHub Pages deployment metadata was returned.");
      } else {
        notes.push("Deployment response was not a JSON object.");
      }
    } catch {
      notes.push("Deployment response could not be parsed as JSON.");
    }
  }

  const runsRaw = execFileSafe("gh", [
    "run",
    "list",
    "-R",
    "runinit/ariadyne-ui",
    "-w",
    "pages.yml",
    "-L",
    "3",
    "--json",
    "databaseId,headSha,status,conclusion,createdAt,url",
  ]);
  if (!runsRaw) {
    notes.push("Could not query pages.yml workflow runs via gh CLI.");
  } else {
    try {
      const parsed = JSON.parse(runsRaw.trim());
      if (Array.isArray(parsed)) {
        runs = parsed;
      } else {
        notes.push("Workflow run response was not a JSON array.");
      }
    } catch {
      notes.push("Workflow run response could not be parsed as JSON.");
    }
  }

  const successfulRuns = Array.isArray(runs) ? runs.filter((run) => run && run.conclusion === "success") : [];
  const workflowRun = successfulRuns[0] ?? null;
  if (runs && !workflowRun) {
    notes.push("No successful pages.yml workflow run found in the latest 3 runs.");
  }

  const deploymentSha = typeof deployment?.sha === "string" ? deployment.sha.toLowerCase() : null;
  const runSha = typeof workflowRun?.headSha === "string" ? workflowRun.headSha.toLowerCase() : null;
  const deploymentShaMatches = Boolean(deploymentSha && runSha && deploymentSha === runSha);
  if (deployment && workflowRun && deploymentSha && runSha && !deploymentShaMatches) {
    notes.push(
      `Deployment SHA ${deployment.sha} does not match latest successful pages.yml run headSha ${workflowRun.headSha}.`,
    );
  }
  if (deployment && !deploymentSha) {
    notes.push("Deployment metadata is missing a sha.");
  }
  if (workflowRun && !runSha) {
    notes.push("pages.yml run metadata is missing a headSha.");
  }

  try {
    const response = await fetch(publishedUrl, {
      method: "HEAD",
      redirect: "follow",
      signal: AbortSignal.timeout(5000),
    });
    liveHeaders = {
      "last-modified": response.headers.get("last-modified"),
      etag: response.headers.get("etag"),
      "x-github-request-id": response.headers.get("x-github-request-id"),
      "cache-control": response.headers.get("cache-control"),
      date: response.headers.get("date"),
    };
    if (!response.ok && response.status !== 304) {
      notes.push(`Live HEAD request returned HTTP ${response.status}.`);
    }
  } catch (err) {
    notes.push(`Live HEAD request failed: ${err?.message ?? String(err)}`);
  }

  const snapshotHeaders = findSnapshotRootHeaders(snapshotMeta);
  const headerComparisons = {};
  for (const name of ["last-modified", "etag"]) {
    const snapshotValue = getHeader(snapshotHeaders, name);
    const liveValue = getHeader(liveHeaders, name);
    headerComparisons[name] = {
      snapshot: snapshotValue,
      live: liveValue,
      matches: snapshotValue && liveValue ? snapshotValue === liveValue : null,
    };
  }
  const comparable = Object.values(headerComparisons).filter((comparison) => comparison.matches !== null);
  let headersMatch = null;
  if (!liveHeaders) {
    headersMatch = null;
  } else if (!snapshotHeaders) {
    notes.push("Snapshot response headers are unavailable; live headers cannot be compared.");
  } else if (comparable.length === 0) {
    notes.push("No comparable ETag or Last-Modified header between snapshot and live response.");
  } else if (comparable.some((comparison) => !comparison.matches)) {
    headersMatch = false;
    for (const [name, comparison] of Object.entries(headerComparisons)) {
      if (comparison.matches === false) {
        notes.push(`Live ${name} header (${comparison.live}) differs from snapshot (${comparison.snapshot}).`);
      }
    }
  } else {
    headersMatch = true;
    const matchedNames = Object.entries(headerComparisons)
      .filter(([, comparison]) => comparison.matches === true)
      .map(([name]) => name)
      .join(", ");
    notes.push(`Live headers match snapshot (${matchedNames}).`);
    if (snapshotMeta?.reusedCache) {
      notes.push("Snapshot was reused from cache; live headers still matched the cached snapshot.");
    }
  }

  const assetChecks = Array.isArray(snapshotMeta?.files)
    ? snapshotMeta.files.map((file) => ({
        relPath: file.relPath,
        url: file.url ?? null,
        bytes: file.bytes ?? null,
        gzip9Bytes: file.gzip9Bytes ?? null,
        sha256: file.sha256 ?? null,
        contentType: file.contentType ?? null,
      }))
    : [];

  const status = deploymentShaMatches && headersMatch === true ? "verified" : "unknown";
  if (status !== "verified") {
    if (!deploymentShaMatches) {
      notes.push("Provenance unverified: deployment SHA does not match a successful pages.yml workflow run.");
    }
    if (headersMatch !== true) {
      notes.push("Provenance unverified: live response headers could not be confirmed to match the snapshot.");
    }
  } else {
    notes.push("Provenance verified: deployment SHA matches a successful pages.yml run and live headers match.");
  }

  return {
    status,
    publishedUrl,
    deployment,
    workflowRun,
    liveHeaders,
    assetChecks,
    notes,
  };
}

export async function probeBrowserCapabilities(
  browser,
  { viewport = { width: 1280, height: 900 }, hasTouch = false } = {},
) {
  const context = await browser.newContext({ viewport, hasTouch });
  try {
    const page = await context.newPage();
    const probe = await page.evaluate(async () => {
      const canvas = document.createElement("canvas");
      let gl = canvas.getContext("webgl2");
      let webglVersion = gl ? "webgl2" : null;
      if (!gl) {
        gl = canvas.getContext("webgl");
        webglVersion = gl ? "webgl" : null;
      }
      let renderer = null;
      let vendor = null;
      if (gl) {
        const debugInfo = gl.getExtension("WEBGL_debug_renderer_info");
        if (debugInfo) {
          renderer = gl.getParameter(debugInfo.UNMASKED_RENDERER_WEBGL) ?? null;
          vendor = gl.getParameter(debugInfo.UNMASKED_VENDOR_WEBGL) ?? null;
        } else {
          renderer = gl.getParameter(gl.RENDERER) ?? null;
          vendor = gl.getParameter(gl.VENDOR) ?? null;
        }
      }

      const deltas = await new Promise((resolve) => {
        const samples = [];
        let previous = null;
        let done = false;
        let timer = null;
        const finish = () => {
          if (done) return;
          done = true;
          if (timer) clearTimeout(timer);
          resolve(samples);
        };
        timer = setTimeout(finish, 8000);
        const tick = (now) => {
          if (done) return;
          if (previous !== null) {
            samples.push(now - previous);
            if (samples.length >= 45) {
              finish();
              return;
            }
          }
          previous = now;
          requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
      });

      const sorted = deltas.filter((delta) => Number.isFinite(delta) && delta > 0).sort((a, b) => a - b);
      let median = null;
      if (sorted.length > 0) {
        const middle = Math.floor(sorted.length / 2);
        median = sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
      }
      const measuredRefreshHz =
        median !== null && median > 0 ? Math.round((1000 / median) * 10) / 10 : null;

      return {
        renderer: renderer == null ? null : String(renderer),
        vendor: vendor == null ? null : String(vendor),
        webglVersion,
        devicePixelRatio: window.devicePixelRatio ?? null,
        userAgent: navigator.userAgent ?? null,
        hardwareConcurrency: navigator.hardwareConcurrency ?? null,
        measuredRefreshHz,
        sampleFrameDeltasMs: deltas,
      };
    });

    const renderer = probe?.renderer ?? null;
    const rendererText = typeof renderer === "string" ? renderer.trim() : "";
    const hardwareAccelerated =
      rendererText.length > 0 && !/swiftshader|llvmpipe|software|basic render|subzero/i.test(rendererText);

    return {
      renderer,
      vendor: probe?.vendor ?? null,
      webglVersion: probe?.webglVersion ?? null,
      devicePixelRatio: probe?.devicePixelRatio ?? null,
      userAgent: probe?.userAgent ?? null,
      hardwareConcurrency: probe?.hardwareConcurrency ?? null,
      measuredRefreshHz: probe?.measuredRefreshHz ?? null,
      hardwareAccelerated,
      sampleFrameDeltasMs: probe?.sampleFrameDeltasMs ?? [],
    };
  } finally {
    await context.close().catch(() => {});
  }
}

function findRepoRoot() {
  const moduleRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
  if (fs.existsSync(path.join(moduleRoot, "Cargo.toml"))) return moduleRoot;
  let current = path.resolve(process.cwd());
  while (true) {
    if (fs.existsSync(path.join(current, "Cargo.toml"))) return current;
    const parent = path.dirname(current);
    if (parent === current) return moduleRoot;
    current = parent;
  }
}

function stripInlineTomlComment(line) {
  let quote = null;
  for (let index = 0; index < line.length; index += 1) {
    const char = line[index];
    if (quote) {
      if (char === "\\" && quote === '"') {
        index += 1;
        continue;
      }
      if (char === quote) quote = null;
    } else if (char === '"' || char === "'") {
      quote = char;
    } else if (char === "#") {
      return line.slice(0, index).trim();
    }
  }
  return line.trim();
}

function parseTomlSections(text) {
  const sections = {};
  let current = null;
  for (const rawLine of text.split(/\r?\n/)) {
    const line = stripInlineTomlComment(rawLine);
    if (!line) continue;
    const header = /^\[([^\]]+)\]$/.exec(line);
    if (header) {
      current = header[1].trim();
      sections[current] = {};
      continue;
    }
    if (!current) continue;
    const equals = line.indexOf("=");
    if (equals <= 0) continue;
    const key = line.slice(0, equals).trim();
    const value = line.slice(equals + 1).trim();
    if (key) sections[current][key] = value;
  }
  return sections;
}

function stripTomlQuotes(value) {
  if (typeof value !== "string") return value;
  const trimmed = value.trim();
  if (
    (trimmed.startsWith('"') && trimmed.endsWith('"')) ||
    (trimmed.startsWith("'") && trimmed.endsWith("'"))
  ) {
    return trimmed.slice(1, -1);
  }
  return trimmed;
}

function toolchainEnv() {
  const home = os.homedir();
  const extraPaths = [path.join(home, ".cargo", "bin"), path.join(home, ".local", "bin")];
  const pathValue = [...extraPaths, process.env.PATH ?? ""].filter(Boolean).join(path.delimiter);
  return { ...process.env, PATH: pathValue };
}

function detectPhysicalCores() {
  const output = execFileSafe("lscpu", [], { env: { ...process.env, LANG: "C", LC_ALL: "C" } });
  if (!output) return null;
  const coresPerSocket = /^\s*Core\(s\) per socket:\s*(\d+)/im.exec(output);
  const sockets = /^\s*Socket\(s\):\s*(\d+)/im.exec(output);
  if (!coresPerSocket || !sockets) return null;
  const total = Number(coresPerSocket[1]) * Number(sockets[1]);
  return Number.isFinite(total) && total > 0 ? total : null;
}

function readPowerMode() {
  try {
    const governor = fs
      .readFileSync("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor", "utf8")
      .trim();
    return governor || "unknown";
  } catch {
    return "unknown";
  }
}

function detectCompetingProcesses() {
  const output = execFileSafe("pgrep", ["-af", "cargo|rustc|dx|wasm-opt"]);
  if (!output) return [];
  const buildCommandPattern = /(?:^|[\s"'/])(?:cargo|rustc|dx|wasm-opt)(?=$|[\s"'])/;
  return output
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .filter((line) => {
      const match = /^(\d+)\s+/.exec(line);
      if (match && Number(match[1]) === process.pid) return false;
      if (/\bpgrep\b/.test(line)) return false;
      const commandLine = match ? line.slice(match[0].length) : line;
      return buildCommandPattern.test(commandLine);
    });
}

export async function collectEnvironment({
  bundleDir,
  galleryDir = null,
  publishedUrl = null,
  snapshotMeta = null,
  browserInfo = {},
  gpuProbe = null,
  cpuThrottleRate = 1,
  profiles = [],
  cliArgs = [],
  seed = null,
  source = "local",
  wasmOptApplied = null,
  gpuMode = "auto",
  gpuFallbackReason = null,
} = {}) {
  const env = toolchainEnv();

  const gitOutput = (args) =>
    execFileSafe("git", args, { timeout: 5000 });
  const commitRaw = gitOutput(["rev-parse", "HEAD"]);
  const parentRaw = gitOutput(["rev-parse", "HEAD^"]);
  const branchRaw = gitOutput(["rev-parse", "--abbrev-ref", "HEAD"]);
  const statusRaw = gitOutput(["status", "--porcelain"]);
  const git = {
    commit: commitRaw ? commitRaw.trim() || null : null,
    parentCommit: parentRaw ? parentRaw.trim() || null : null,
    branch: branchRaw ? branchRaw.trim() || null : null,
    dirty: statusRaw === null ? null : statusRaw.trim().length > 0,
  };

  const versionOutput = (command, args = ["--version"]) => {
    const output = execFileSafe(command, args, { env, timeout: 5000 });
    return output ? output.trim() || null : null;
  };
  const chromiumVersion =
    (typeof browserInfo?.version === "string" && browserInfo.version) ||
    versionOutput(process.env.CHROMIUM || "chromium");
  const toolchain = {
    node: process.version,
    rustc: versionOutput("rustc"),
    cargo: versionOutput("cargo"),
    dx: versionOutput("dx"),
    wasmOpt: versionOutput("wasm-opt"),
    chromium: chromiumVersion || null,
  };
  Object.defineProperty(toolchain, "toString", {
    enumerable: false,
    value: () =>
      `node ${toolchain.node}; rustc ${toolchain.rustc ?? "none"}; cargo ${toolchain.cargo ?? "none"}; dx ${toolchain.dx ?? "none"}; wasm-opt ${toolchain.wasmOpt ?? "none"}; chromium ${toolchain.chromium ?? "none"}`,
  });

  let cargoToml = "";
  const repoRoot = findRepoRoot();
  try {
    cargoToml = fs.readFileSync(path.join(repoRoot, "Cargo.toml"), "utf8");
  } catch {
    cargoToml = "";
  }
  const tomlSections = cargoToml ? parseTomlSections(cargoToml) : {};
  const resolvedWasmOptApplied =
    wasmOptApplied === null || wasmOptApplied === undefined
      ? source === "published"
        ? true
        : Boolean(toolchain.wasmOpt)
      : Boolean(wasmOptApplied);
  const releaseFlags = {
    "profile.release": tomlSections["profile.release"] ?? {},
    "profile.wasm-release": tomlSections["profile.wasm-release"] ?? {},
    wasmOptApplied: resolvedWasmOptApplied,
  };
  const docsVersionRaw = tomlSections["workspace.package"]?.version;
  const docsVersion = docsVersionRaw ? stripTomlQuotes(docsVersionRaw) : null;

  const provenance = await verifyPublishedProvenance({ publishedUrl, snapshotMeta });
  const assets = {
    bundle: hashDirectoryAssets(bundleDir),
    gallery: galleryDir ? hashDirectoryAssets(galleryDir) : null,
  };

  const cpus = os.cpus();
  const competingProcesses = detectCompetingProcesses();
  const hostMachine = {
    osType: os.type(),
    osRelease: os.release(),
    platform: os.platform(),
    arch: os.arch(),
    cpuModel: cpus[0]?.model ?? null,
    logicalCpus: cpus.length,
    physicalCores: detectPhysicalCores(),
    totalMemBytes: os.totalmem(),
    freeMemBytes: os.freemem(),
    loadavg: os.loadavg(),
    powerMode: readPowerMode(),
    competingProcesses,
  };

  const renderer = gpuProbe?.renderer ?? null;
  const devicePixelRatio = gpuProbe?.devicePixelRatio ?? null;
  const measuredRefreshHz = gpuProbe?.measuredRefreshHz ?? null;
  const browser = {
    name: "chromium",
    engine: "blink",
    version: browserInfo?.version ?? null,
    cleanProfile: true,
    extensions: [],
    gpuMode,
    gpuFallbackReason,
    renderer,
    vendor: gpuProbe?.vendor ?? null,
    webglVersion: gpuProbe?.webglVersion ?? null,
    hardwareAccelerated: gpuProbe?.hardwareAccelerated ?? false,
    devicePixelRatio,
    measuredRefreshHz,
    cpuThrottleRate,
    profiles,
  };
  const display = { dpr: devicePixelRatio, refreshHz: measuredRefreshHz };
  const host = {
    cpu: hostMachine.cpuModel,
    cpus: hostMachine.logicalCpus,
    physicalCores: hostMachine.physicalCores,
    totalMemBytes: hostMachine.totalMemBytes,
    freeMemBytes: hostMachine.freeMemBytes,
    loadAvg: hostMachine.loadavg,
    powerMode: hostMachine.powerMode,
  };

  const gaps = [];
  if (!browser.hardwareAccelerated) {
    gaps.push(
      `Software rendering detected (${browser.renderer ?? "no WebGL renderer"}); no hardware-accelerated desktop evidence was captured.`,
    );
  }
  gaps.push("A physical lower-end mobile browser/device was not tested; mobile profiles use emulated viewport and touch.");
  gaps.push("A second browser engine (Firefox/Gecko, WebKit/Safari) was not tested.");
  gaps.push("The user's actual extensions, power mode, display refresh rate, and network/cache conditions are unverified.");
  if (Number(cpuThrottleRate) > 1) {
    gaps.push(
      `Desktop CPU throttling (${cpuThrottleRate}x) does not emulate mobile GPU, memory pressure, or thermal throttling.`,
    );
  }
  if (competingProcesses.length > 0) {
    gaps.push(`Competing build processes were detected on the host (${competingProcesses.length}).`);
  }
  if (source === "local" && !releaseFlags.wasmOptApplied) {
    gaps.push(
      "wasm-opt is not applied to the local bundle; asset size differs from the CI pages.yml optimized (Oz) bundle.",
    );
  }

  return {
    timestampUtc: new Date().toISOString(),
    command: process.argv.join(" "),
    cliArgs,
    seed,
    source,
    git,
    toolchain,
    releaseFlags,
    docsVersion,
    provenance,
    assets,
    hostMachine,
    host,
    display,
    cpuThrottleRate,
    gpuRenderer: renderer,
    wasmOpt: toolchain.wasmOpt,
    browser,
    gaps,
  };
}
