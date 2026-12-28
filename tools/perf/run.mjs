#!/usr/bin/env node
// Phase 9.1 performance runner. Orchestrates snapshot/bundle serving, browser
// capability probing, serial workloads, trace capture, analysis, and artifacts.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { launchBrowser } from "../browser.mjs";
import { prepareBundleServer, fetchPublishedSnapshot, installConditionRoute } from "./server.mjs";
import { collectEnvironment, probeBrowserCapabilities } from "./env.mjs";
import { createRunDirectory, writeTraceGzip, writeRunBundle } from "./artifacts.mjs";
import { incompleteVisits } from "./workloads/openings.mjs";
import { WORKLOADS, WORKLOAD_IDS, PROFILES } from "./workloads/index.mjs";
import { analyzeRun, parseTrace, renderMarkdownReport } from "./analyze.mjs";

const FULL_MATRIX_PROFILES = ["desktop-1280", "desktop-cpu4x", "mobile-390-touch", "mobile-320-touch"];
const VALID_CONDITIONS = ["full-gallery", "main-only", "isolated", "full-page"];
const PRESETS = {
  openings: {
    workloadsRaw: "p3",
    conditionsRaw: "full-page,isolated",
    profilesRaw: "desktop-1280",
    visitsRaw: "10",
    repsRaw: "1",
    noTraces: true,
    allCompanionVisits: false,
    skipMemoryCycles: true,
  },
  quick: {
    workloadsRaw: "p1,p2,p3",
    conditionsRaw: "full-gallery",
    profilesRaw: "desktop-1280",
    visitsRaw: "1",
    repsRaw: "5",
    noTraces: true,
    allCompanionVisits: false,
    skipMemoryCycles: true,
  },
  standard: {
    workloadsRaw: "p1,p2,p3",
    conditionsRaw: "full-gallery,main-only,isolated",
    profilesRaw: "desktop-1280",
    visitsRaw: "3",
    repsRaw: "10",
    noTraces: false,
    allCompanionVisits: false,
    skipMemoryCycles: false,
  },
  full: {
    workloadsRaw: "p1,p2,p3",
    conditionsRaw: "full-gallery,main-only,isolated",
    profilesRaw: "desktop-1280",
    visitsRaw: "5",
    repsRaw: "20",
    noTraces: false,
    allCompanionVisits: true,
    skipMemoryCycles: false,
  },
};

const USAGE = `Usage: node tools/perf/run.mjs [options]

Options:
  --source=local|published          Bundle source (default: local)
  --dir=<path>                      Local bundle directory (default: target/dx/docs/release/web/public)
  --base-path=<path>                Base path (default: "" local, "/ariadyne-ui" published)
  --published-url=<url>             Published URL (default: https://runinit.github.io/ariadyne-ui/)
  --snapshot-dir=<path>             Published snapshot cache (default: target/perf/published-snapshot)
  --refresh-snapshot                Force a fresh published snapshot download
  --gallery-dir=<path>              Optional separate gallery bundle directory
  --preset=quick|standard|full|openings  Run preset (default: standard)
  openings requires DOCS_EXPECTED_HOST_SHA256 and DOCS_EXPECTED_EMBED_SHA256.
  openings: fresh contexts, no traces. P1 startup + replay Variant, P2 initial Profile Variant,
            P3 Variant (full-gallery/main-only) or Sort notes and Select + Weekly (full-page/isolated).
            --reps controls settled Variant and Sort notes repeats. Does not replace the standard gate.
  --all-companion-visits            Verify post-scroll companions on every visit (default: true in full, false in quick/standard)
  --workloads=p1,p2,p3              Comma-separated workload IDs
  --conditions=full-gallery,main-only,isolated,full-page
                                    Comma-separated routing conditions
  --profiles=desktop-1280           Comma-separated profile IDs (default: desktop-1280)
  --full-matrix                     Use all four profiles:
                                    desktop-1280, desktop-cpu4x, mobile-390-touch, mobile-320-touch
  --visits=<n>                      Independent visits per condition (preset default: quick=1, standard=3, full=5)
  --reps=<n>                        Warm repetitions per condition (preset default: quick=5, standard=10, full=20)
  --seed=<n>                        Deterministic seed (default: 20261227)
  --out-dir=<path>                  Artifact output root (default: target/perf)
  --run-id=<id>                     Run ID (default: UTC timestamp + source + git short sha)
  --gpu=auto|swiftshader|hardware   GPU launch mode (default: auto)
  --no-traces                       Disable trace capture
  --allow-competing-load            Allow running with competing build processes
  --strict-idle                     Fail with exit code 2 if competing processes are detected
  --help                            Show this help
`;

const VALUE_FLAG_KEYS = {
  preset: "preset",
  source: "source",
  dir: "dir",
  "base-path": "basePath",
  "published-url": "publishedUrl",
  "snapshot-dir": "snapshotDir",
  "gallery-dir": "galleryDir",
  workloads: "workloadsRaw",
  conditions: "conditionsRaw",
  profiles: "profilesRaw",
  visits: "visitsRaw",
  reps: "repsRaw",
  seed: "seedRaw",
  "out-dir": "outDir",
  "run-id": "runId",
  gpu: "gpu",
};
const BOOLEAN_FLAG_KEYS = {
  "refresh-snapshot": "refreshSnapshot",
  "full-matrix": "fullMatrix",
  "no-traces": "noTraces",
  "all-companion-visits": "allCompanionVisits",
  "allow-competing-load": "allowCompetingLoad",
  "strict-idle": "strictIdle",
  help: "help",
};

function splitList(value) {
  return String(value ?? "")
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);
}

function parseIntegerFlag(name, value, { min = null } = {}) {
  const text = String(value ?? "").trim();
  if (!/^-?\d+$/.test(text)) throw new Error(`--${name} must be an integer, got: ${value}`);
  const parsed = Number(text);
  if (!Number.isSafeInteger(parsed)) throw new Error(`--${name} is outside the safe integer range: ${value}`);
  if (min !== null && parsed < min) throw new Error(`--${name} must be >= ${min}, got: ${value}`);
  return parsed;
}

function parseCli(argv) {
  const parsed = {
    preset: "standard",
    source: "local",
    dir: "target/dx/docs/release/web/public",
    basePath: null,
    basePathProvided: false,
    publishedUrl: "https://runinit.github.io/ariadyne-ui/",
    snapshotDir: "target/perf/published-snapshot",
    refreshSnapshot: false,
    galleryDir: null,
    workloadsRaw: null,
    conditionsRaw: null,
    profilesRaw: null,
    fullMatrix: false,
    visitsRaw: null,
    repsRaw: null,
    seedRaw: "20261227",
    outDir: "target/perf",
    runId: null,
    gpu: "auto",
    noTraces: null,
    allCompanionVisits: null,
    allowCompetingLoad: false,
    strictIdle: false,
    help: false,
    providedFlags: new Set(),
  };

  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "-h") {
      parsed.help = true;
      continue;
    }
    if (!token.startsWith("--")) throw new Error(`Unexpected argument: ${token}`);
    let name = token.slice(2);
    let value = null;
    let hasValue = false;
    const equals = name.indexOf("=");
    if (equals !== -1) {
      value = name.slice(equals + 1);
      name = name.slice(0, equals);
      hasValue = true;
    }
    if (name in BOOLEAN_FLAG_KEYS) {
      let boolValue = true;
      if (hasValue) {
        const normalized = value.toLowerCase();
        if (["true", "1", "yes", "on"].includes(normalized)) boolValue = true;
        else if (["false", "0", "no", "off"].includes(normalized)) boolValue = false;
        else throw new Error(`Invalid boolean value for --${name}: ${value}`);
      }
      parsed[BOOLEAN_FLAG_KEYS[name]] = boolValue;
      parsed.providedFlags.add(name);
      continue;
    }
    if (!(name in VALUE_FLAG_KEYS)) throw new Error(`Unknown flag: --${name}`);
    if (!hasValue) {
      if (index + 1 >= argv.length || argv[index + 1].startsWith("--")) {
        throw new Error(`Missing value for --${name}`);
      }
      value = argv[++index];
    }
    const key = VALUE_FLAG_KEYS[name];
    parsed[key] = value;
    parsed.providedFlags.add(name);
    if (name === "base-path") parsed.basePathProvided = true;
  }
  return parsed;
}

function collectionIds(collection, explicitIds = null) {
  if (Array.isArray(explicitIds) && explicitIds.length > 0) {
    return explicitIds
      .map((item) =>
        typeof item === "string" ? item : item?.id ?? item?.workloadId ?? item?.profileId ?? null,
      )
      .filter(Boolean);
  }
  if (Array.isArray(collection)) {
    return collection
      .map((item) =>
        typeof item === "string" ? item : item?.id ?? item?.workloadId ?? item?.profileId ?? null,
      )
      .filter(Boolean);
  }
  if (collection instanceof Map) return [...collection.keys()];
  if (collection && typeof collection === "object") return Object.keys(collection);
  return [];
}

function lookupEntry(collection, id) {
  if (!collection) return undefined;
  if (Array.isArray(collection)) {
    return collection.find(
      (item) => item === id || item?.id === id || item?.workloadId === id || item?.profileId === id,
    );
  }
  if (collection instanceof Map) return collection.get(id);
  if (typeof collection === "object") return collection[id];
  return undefined;
}

function defaultRunId(source) {
  const timestamp = new Date()
    .toISOString()
    .replace(/[-:]/g, "")
    .replace(/\.\d+Z$/, "Z");
  let shortSha = "nogit";
  try {
    const output = execFileSync("git", ["rev-parse", "--short", "HEAD"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
      timeout: 5000,
    }).trim();
    if (output) shortSha = output;
  } catch {
    // No git metadata available; still produce a unique run ID.
  }
  return `${timestamp}-${source}-${shortSha}`;
}

function parseConfiguration(argv) {
  const parsed = parseCli(argv);
  if (parsed.help) return { help: true };

  const presetName = String(parsed.preset ?? "standard").trim().toLowerCase();
  if (!Object.hasOwn(PRESETS, presetName)) {
    throw new Error(
      `--preset must be one of ${Object.keys(PRESETS).join(", ")}, got: ${parsed.preset}`,
    );
  }
  const preset = PRESETS[presetName];
  const provided = parsed.providedFlags;

  const source = String(parsed.source).toLowerCase();
  if (source !== "local" && source !== "published") {
    throw new Error(`--source must be "local" or "published", got: ${parsed.source}`);
  }
  const gpu = String(parsed.gpu).toLowerCase();
  if (!["auto", "swiftshader", "hardware"].includes(gpu)) {
    throw new Error(`--gpu must be "auto", "swiftshader", or "hardware", got: ${parsed.gpu}`);
  }

  const visitsRaw = provided.has("visits") ? parsed.visitsRaw : preset.visitsRaw;
  const repsRaw = provided.has("reps") ? parsed.repsRaw : preset.repsRaw;
  const workloadsRaw = provided.has("workloads") ? parsed.workloadsRaw : preset.workloadsRaw;
  const conditionsRaw = provided.has("conditions") ? parsed.conditionsRaw : preset.conditionsRaw;
  const profilesRaw = provided.has("profiles") ? parsed.profilesRaw : preset.profilesRaw;
  const noTraces = provided.has("no-traces") ? Boolean(parsed.noTraces) : preset.noTraces;
  const allCompanionVisits = provided.has("all-companion-visits")
    ? Boolean(parsed.allCompanionVisits)
    : preset.allCompanionVisits;
  const skipMemoryCycles = preset.skipMemoryCycles;

  const visits = parseIntegerFlag("visits", visitsRaw, { min: 1 });
  const reps = parseIntegerFlag("reps", repsRaw, { min: 1 });
  const seed = parseIntegerFlag("seed", parsed.seedRaw);

  const knownWorkloadIds = collectionIds(WORKLOADS, WORKLOAD_IDS);
  const selectedWorkloads = splitList(workloadsRaw);
  if (selectedWorkloads.length === 0) throw new Error("--workloads must name at least one workload");
  for (const id of selectedWorkloads) {
    if (knownWorkloadIds.length > 0 && !knownWorkloadIds.includes(id)) {
      throw new Error(`Unknown workload "${id}". Known: ${knownWorkloadIds.join(", ")}`);
    }
    if (!lookupEntry(WORKLOADS, id)) {
      throw new Error(`Workload "${id}" is not exported by workloads/index.mjs`);
    }
  }

  const selectedConditions = splitList(conditionsRaw);
  if (selectedConditions.length === 0) throw new Error("--conditions must name at least one condition");
  for (const condition of selectedConditions) {
    if (!VALID_CONDITIONS.includes(condition)) {
      throw new Error(`Unknown condition "${condition}". Known: ${VALID_CONDITIONS.join(", ")}`);
    }
  }

  if (presetName === "openings") {
    if (!noTraces || allCompanionVisits) {
      throw new Error("openings is untraced and excludes companion checks");
    }
    if (selectedWorkloads.some((id) => id !== "p3") &&
        selectedConditions.some((c) => c !== "full-gallery" && c !== "main-only")) {
      throw new Error("P1/P2 openings require full-gallery or main-only");
    }
    if (new Set(selectedConditions).size !== selectedConditions.length ||
        new Set(selectedWorkloads).size !== selectedWorkloads.length) {
      throw new Error("Duplicate workload or condition in openings");
    }
  }

  const knownProfileIds = collectionIds(PROFILES);
  const selectedProfiles = parsed.fullMatrix ? [...FULL_MATRIX_PROFILES] : splitList(profilesRaw);
  if (selectedProfiles.length === 0) throw new Error("--profiles must name at least one profile");
  if (presetName === "openings" && new Set(selectedProfiles).size !== selectedProfiles.length) {
    throw new Error("Duplicate profile in openings");
  }
  const selectedProfileObjects = selectedProfiles.map((id) => {
    const profile = lookupEntry(PROFILES, id);
    if (profile === undefined || profile === null) {
      throw new Error(`Unknown profile "${id}". Known: ${knownProfileIds.join(", ")}`);
    }
    return profile;
  });

  const outDir = String(parsed.outDir ?? "target/perf");
  const runId = parsed.runId ? String(parsed.runId) : defaultRunId(source);

  return {
    help: false,
    preset: presetName,
    source,
    dir: String(parsed.dir),
    basePathProvided: parsed.basePathProvided,
    basePath: parsed.basePathProvided ? String(parsed.basePath ?? "") : null,
    publishedUrl: String(parsed.publishedUrl),
    snapshotDir: String(parsed.snapshotDir),
    refreshSnapshot: Boolean(parsed.refreshSnapshot),
    galleryDir: parsed.galleryDir == null ? null : String(parsed.galleryDir),
    selectedWorkloads,
    selectedConditions,
    selectedProfiles,
    selectedProfileObjects,
    fullMatrix: Boolean(parsed.fullMatrix),
    visits,
    reps,
    seed,
    outDir,
    runId,
    gpu,
    noTraces,
    allCompanionVisits,
    skipMemoryCycles,
    allowCompetingLoad: Boolean(parsed.allowCompetingLoad),
    strictIdle: Boolean(parsed.strictIdle),
    rawCliArgs: argv.slice(),
  };
}

async function launchBrowserForGpu(gpuMode) {
  if (gpuMode === "swiftshader") {
    const browser = await launchBrowser({
      args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    });
    return { browser, gpuFallbackReason: null };
  }
  if (gpuMode === "hardware") {
    try {
      const browser = await launchBrowser({
        args: ["--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=vulkan", "--enable-features=Vulkan"],
      });
      return { browser, gpuFallbackReason: null };
    } catch (err) {
      const browser = await launchBrowser();
      return {
        browser,
        gpuFallbackReason: `Hardware GPU launch failed: ${err?.message ?? String(err)}; fell back to default Chromium launch.`,
      };
    }
  }
  const browser = await launchBrowser();
  return { browser, gpuFallbackReason: null };
}

function profileThrottleRate(profile, id) {
  const candidate =
    profile?.cpuThrottleRate ?? profile?.cpuThrottle ?? profile?.cpuThrottleMultiplier ?? profile?.throttle?.cpu;
  if (typeof candidate === "number" && Number.isFinite(candidate) && candidate > 0) return candidate;
  const match = /cpu(\d+(?:\.\d+)?)x/i.exec(String(id));
  return match ? Number(match[1]) : 1;
}

async function runWorkload(id, ctx) {
  const entry = lookupEntry(WORKLOADS, id);
  if (typeof entry === "function") return entry(ctx);
  if (entry && typeof entry.run === "function") return entry.run(ctx);
  if (entry && typeof entry.execute === "function") return entry.execute(ctx);
  if (entry && typeof entry.handler === "function") return entry.handler(ctx);
  if (entry && typeof entry.default === "function") return entry.default(ctx);
  throw new Error(`Workload "${id}" is not runnable (expected a function or { run(ctx) }).`);
}

function countAssertions(analysis) {
  const summaryCounts = analysis?.assertionsSummary;
  if (
    summaryCounts &&
    typeof summaryCounts === "object" &&
    (typeof summaryCounts.passed === "number" || typeof summaryCounts.failed === "number")
  ) {
    return {
      pass: typeof summaryCounts.passed === "number" ? summaryCounts.passed : null,
      fail: typeof summaryCounts.failed === "number" ? summaryCounts.failed : 0,
    };
  }
  const arrays = [
    analysis?.assertions,
    analysis?.assertionResults,
    analysis?.checks,
    analysis?.results?.assertions,
  ];
  for (const list of arrays) {
    if (!Array.isArray(list)) continue;
    let pass = 0;
    let fail = 0;
    for (const item of list) {
      let ok;
      if (typeof item === "boolean") {
        ok = item;
      } else if (item && typeof item === "object") {
        if (typeof item.pass === "boolean") ok = item.pass;
        else if (typeof item.passed === "boolean") ok = item.passed;
        else if (typeof item.ok === "boolean") ok = item.ok;
        else if (typeof item.status === "string") {
          ok = item.status === "pass" || item.status === "passed" || item.status === "ok";
        }
      }
      if (ok === true) pass += 1;
      else if (ok === false) fail += 1;
    }
    return { pass, fail };
  }
  const assertionsObject =
    analysis?.assertions && typeof analysis.assertions === "object" && !Array.isArray(analysis.assertions)
      ? analysis.assertions
      : null;
  const summary = analysis?.summary && typeof analysis.summary === "object" ? analysis.summary : {};
  const numeric = (...values) => values.find((value) => typeof value === "number") ?? null;
  const pass = numeric(
    summary.assertionsPassed,
    summary.passedAssertions,
    summary.pass,
    analysis?.assertionsPassed,
    analysis?.passCount,
    assertionsObject?.passed,
    assertionsObject?.pass,
  );
  const fail = numeric(
    summary.assertionsFailed,
    summary.failedAssertions,
    summary.fail,
    analysis?.assertionsFailed,
    analysis?.failCount,
    assertionsObject?.failed,
    assertionsObject?.fail,
    Array.isArray(analysis?.failures) ? analysis.failures.length : undefined,
  );
  return { pass, fail: fail ?? 0 };
}

async function main(argv) {
  let config;
  try {
    config = parseConfiguration(argv);
  } catch (err) {
    console.error(`[perf] ${err?.message ?? String(err)}\n\n${USAGE}`);
    return 2;
  }
  if (config.help) {
    console.log(USAGE);
    return 0;
  }

  const startedAt = new Date().toISOString();
  let browser = null;
  let bundleServer = null;
  let galleryServer = null;

  try {
    let snapshot = null;
    let snapshotMeta = null;
    let bundleDir;
    if (config.source === "published") {
      snapshot = await fetchPublishedSnapshot({
        url: config.publishedUrl,
        cacheDir: config.snapshotDir,
        force: config.refreshSnapshot,
      });
      snapshotMeta = snapshot;
      bundleDir = snapshot.dir;
    } else {
      bundleDir = path.resolve(config.dir);
    }

    const requestedBasePath = config.basePathProvided
      ? config.basePath
      : config.source === "published"
        ? snapshot?.basePath ?? "/ariadyne-ui"
        : "";
    bundleServer = await prepareBundleServer({ dir: bundleDir, basePath: requestedBasePath });
    const effectiveBasePath = bundleServer.basePath;

    const resolvedGalleryDir = config.galleryDir ? path.resolve(config.galleryDir) : null;
    if (resolvedGalleryDir) {
      galleryServer = await prepareBundleServer({ dir: resolvedGalleryDir, basePath: "" });
    }

    const launched = await launchBrowserForGpu(config.gpu);
    browser = launched.browser;
    let gpuFallbackReason = launched.gpuFallbackReason;
    const gpuProbe = await probeBrowserCapabilities(browser);
    if (config.gpu === "hardware" && !gpuProbe.hardwareAccelerated && !gpuFallbackReason) {
      gpuFallbackReason = `Hardware GPU requested but Chromium reported software rendering (${gpuProbe.renderer ?? "unknown renderer"}).`;
    }
    let browserVersion = null;
    try {
      const version = typeof browser.version === "function" ? browser.version() : null;
      const resolvedVersion = version && typeof version.then === "function" ? await version : version;
      browserVersion = typeof resolvedVersion === "string" ? resolvedVersion : null;
    } catch {
      browserVersion = null;
    }

    const profileById = new Map(config.selectedProfiles.map((id, index) => [id, config.selectedProfileObjects[index]]));
    const cpuThrottleRate = config.selectedProfiles.reduce((maximum, id) => {
      const rate = profileThrottleRate(profileById.get(id), id);
      return rate > maximum ? rate : maximum;
    }, 1);

    const environment = await collectEnvironment({
      bundleDir,
      galleryDir: resolvedGalleryDir,
      publishedUrl: config.source === "published" ? config.publishedUrl : null,
      snapshotMeta,
      browserInfo: { version: browserVersion },
      gpuProbe,
      cpuThrottleRate,
      profiles: config.selectedProfiles,
      cliArgs: config.rawCliArgs,
      seed: config.seed,
      source: config.source,
      wasmOptApplied: null,
      gpuMode: config.gpu,
      gpuFallbackReason,
    });

    if (config.preset === "openings") {
      const assets = environment.assets?.bundle?.summary;
      for (const role of ["host", "embed"]) {
        const key = `DOCS_EXPECTED_${role.toUpperCase()}_SHA256`;
        const expected = process.env[key];
        if (!expected || !/^[a-f0-9]{64}$/i.test(expected) ||
            expected.toLowerCase() !== assets?.[`${role}WasmSha256`]) {
          throw new Error(`openings requires ${key} matching the measured bundle`);
        }
      }
      if (config.gpu === "hardware" && !gpuProbe.hardwareAccelerated) {
        throw new Error(gpuFallbackReason ?? "Hardware acceleration unavailable");
      }
    }

    const competingProcesses = environment.hostMachine.competingProcesses;
    if (competingProcesses.length > 0) {
      console.warn(
        `[perf] WARNING: ${competingProcesses.length} competing build process(es) detected on this host:`,
      );
      for (const line of competingProcesses) console.warn(`[perf]   ${line}`);
      if (config.strictIdle || config.preset === "openings") {
        console.error("[perf] --strict-idle: aborting before measurements because competing processes are running.");
        return 2;
      }
      if (config.allowCompetingLoad) {
        console.warn("[perf] --allow-competing-load: continuing despite competing processes.");
      }
    }

    if (config.preset === "openings" &&
        (!/^[a-zA-Z0-9_-]+$/.test(config.runId) || fs.existsSync(path.join(config.outDir, config.runId)))) {
      throw new Error("openings requires a fresh alphanumeric run ID (dash/underscore allowed)");
    }
    const runDirInfo = createRunDirectory({ outRoot: config.outDir, runId: config.runId });
    const parsedArgs = {
      preset: config.preset,
      source: config.source,
      dir: config.dir,
      basePath: effectiveBasePath,
      publishedUrl: config.publishedUrl,
      snapshotDir: config.snapshotDir,
      refreshSnapshot: config.refreshSnapshot,
      galleryDir: config.galleryDir,
      workloads: config.selectedWorkloads,
      conditions: config.selectedConditions,
      profiles: config.selectedProfiles,
      fullMatrix: config.fullMatrix,
      visits: config.visits,
      reps: config.reps,
      seed: config.seed,
      outDir: config.outDir,
      runId: runDirInfo.runId,
      gpu: config.gpu,
      noTraces: config.noTraces,
      allCompanionVisits: config.allCompanionVisits,
      skipMemoryCycles: config.skipMemoryCycles,
      allowCompetingLoad: config.allowCompetingLoad,
      strictIdle: config.strictIdle,
    };

    const savedTraces = [];
    const ctx = {
      browser,
      baseUrl: bundleServer.baseUrl,
      origin: bundleServer.origin,
      basePath: effectiveBasePath,
      galleryBaseUrl: galleryServer?.baseUrl ?? null,
      source: config.source,
      profiles: config.selectedProfileObjects,
      conditions: config.selectedConditions,
      installConditionRoute,
      options: {
        preset: config.preset,
        visits: config.visits,
        warmReps: config.reps,
        seed: config.seed,
        captureTraces: !config.noTraces,
        allCompanionVisits: config.allCompanionVisits,
        skipMemoryCycles: config.skipMemoryCycles,
      },
      writeTraceGzip: async (...traceArgs) => {
        let name;
        let traceEvents;
        let metadata;
        if (
          traceArgs.length === 1 &&
          traceArgs[0] &&
          typeof traceArgs[0] === "object" &&
          !Array.isArray(traceArgs[0])
        ) {
          const arg = traceArgs[0];
          name = arg.name;
          traceEvents = Array.isArray(arg.traceEvents) ? arg.traceEvents : [];
          metadata = arg.metadata ?? {};
        } else {
          name = traceArgs[0];
          const traceData = traceArgs[1];
          metadata = traceArgs[2] ?? traceData?.metadata ?? {};
          if (Array.isArray(traceData)) traceEvents = traceData;
          else if (traceData && Array.isArray(traceData.traceEvents)) traceEvents = traceData.traceEvents;
          else traceEvents = [];
        }
        const info = writeTraceGzip({
          tracesDir: runDirInfo.tracesDir,
          name,
          traceEvents,
          metadata,
        });
        const saved = { ...info, path: info.relPath };
        savedTraces.push({ name, ...saved, metadata });
        return saved;
      },
    };

    const rawResults = { workloads: {}, errors: [], rejectedRuns: [] };
    for (const id of config.selectedWorkloads) {
      const workloadStartedAt = new Date().toISOString();
      try {
        const result = await runWorkload(id, ctx);
        rawResults.workloads[id] = result ?? null;
        if (config.preset === "openings") {
          rawResults.rejectedRuns.push(...incompleteVisits(id, result, ctx));
        }
      } catch (err) {
        const record = {
          workloadId: id,
          message: err?.message ?? String(err),
          stack: err?.stack ?? null,
          startedAt: workloadStartedAt,
          at: new Date().toISOString(),
        };
        rawResults.errors.push(record);
        rawResults.rejectedRuns.push(record);
        console.error(`[perf] workload ${id} failed: ${record.message}`);
      }
    }

    const finishedAt = new Date().toISOString();
    const manifestAssets = [];
    const bundleSummary = environment.assets?.bundle?.summary;
    if (bundleSummary?.hostWasmPath) {
      manifestAssets.push({
        name: "host.wasm",
        path: bundleSummary.hostWasmPath,
        role: "host",
        bytes: bundleSummary.hostWasmBytes,
        gzipBytes: bundleSummary.hostWasmGzip9Bytes,
        gzip9Bytes: bundleSummary.hostWasmGzip9Bytes,
        sha256: bundleSummary.hostWasmSha256,
      });
    }
    if (bundleSummary?.embedWasmPath) {
      manifestAssets.push({
        name: "embed.wasm",
        path: bundleSummary.embedWasmPath,
        role: "embed",
        bytes: bundleSummary.embedWasmBytes,
        gzipBytes: bundleSummary.embedWasmGzip9Bytes,
        gzip9Bytes: bundleSummary.embedWasmGzip9Bytes,
        sha256: bundleSummary.embedWasmSha256,
      });
    }
    const provenance = environment.provenance ?? {};
    const manifest = {
      schemaVersion: "2.0",
      preset: config.preset,
      runId: runDirInfo.runId,
      command: process.argv.join(" "),
      args: parsedArgs,
      seed: config.seed,
      targetUrl:
        config.source === "published"
          ? provenance.publishedUrl ?? config.publishedUrl
          : bundleServer.baseUrl,
      deploymentSha: provenance.deployment?.sha ?? null,
      deploymentStatus: provenance.status ?? null,
      assets: manifestAssets,
      environment,
      savedTraces,
      startedAt,
      finishedAt,
    };

    const traceLoader = (relPath) => {
      const candidate = path.resolve(runDirInfo.runDir, relPath);
      if (candidate !== runDirInfo.runDir && !candidate.startsWith(runDirInfo.runDir + path.sep)) {
        throw new Error(`Refusing to load trace outside run directory: ${relPath}`);
      }
      const buf = fs.readFileSync(candidate);
      return parseTrace(buf);
    };

    const analysis = await analyzeRun({ manifest, rawResults, traceLoader });
    const markdownReport = await renderMarkdownReport({ manifest, analysis });
    const bundlePaths = writeRunBundle({
      runDir: runDirInfo.runDir,
      latestLink: runDirInfo.latestLink,
      latestPointerPath: runDirInfo.latestPointerPath,
      manifest,
      rawResults,
      analysis,
      markdownReport,
    });

    const { pass, fail } = countAssertions(analysis);
    console.log(`[perf] run dir: ${runDirInfo.runDir}`);
    console.log(`[perf] summary: ${bundlePaths.summaryPath}`);
    console.log(`[perf] provenance: ${environment.provenance?.status ?? "unknown"}`);
    console.log(`[perf] gpu renderer: ${environment.browser.renderer ?? "unknown"}`);
    console.log(`[perf] assertions: ${pass ?? 0} passed, ${fail} failed`);
    console.log(`[perf] traces: ${savedTraces.length}`);
    if (rawResults.errors.length > 0) {
      console.error(`[perf] workload errors: ${rawResults.errors.length}`);
    }

    const analysisFailureCount = Array.isArray(analysis?.failures) ? analysis.failures.length : 0;
    return analysisFailureCount > 0 || rawResults.errors.length > 0 ? 1 : 0;
  } catch (err) {
    console.error(`[perf] fatal: ${err?.stack ?? err}`);
    return 1;
  } finally {
    if (browser) await browser.close().catch(() => {});
    if (galleryServer) await galleryServer.close().catch(() => {});
    if (bundleServer) await bundleServer.close().catch(() => {});
  }
}

main(process.argv.slice(2))
  .then((code) => {
    process.exitCode = code;
  })
  .catch((err) => {
    console.error(`[perf] fatal: ${err?.stack ?? err}`);
    process.exitCode = 1;
  });
