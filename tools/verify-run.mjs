#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import { availableParallelism } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual, parseArgs } from "node:util";
import {
  bundlePaths, normalizeBasePath, readToolchainVersions, resolveSourceRoot, verifyAppBundle, verifySiteBundle,
} from "./build-provenance.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const schemaVersion = 1;
const hydrationTest = "tools/perf/test/ssr_hydration.test.mjs";
const stages = ["build-root", "smoke-root", "test-docs", "perf-docs", "build-gallery", "perf-release",
  "build-hydration", "smoke-hydration", "build-pages", "smoke-pages"];

// Only independent functional tests share the browser slot. New measurements run alone.
const functional = new Set(["analyze_metrics.test.mjs", "bench_check.test.mjs", "build_provenance.test.mjs",
  "mirror_preflight.test.mjs", "verify_resume.test.mjs",
  "reference_workflows.test.mjs", "feedback.test.mjs", "resources.test.mjs", "releases.test.mjs",
  "phase92_corrections.test.mjs", "surfaces_density.test.mjs", "theme_scope_hydration.test.mjs",
  "showcase_parity.test.mjs", "systematic_parity.test.mjs", "upstream-accordion.test.mjs"]);

function releaseSuites(repoRoot) {
  const suites = { "test-docs": [], "perf-docs": [], "perf-release": [] };
  for (const file of fs.readdirSync(path.join(repoRoot, "tools/perf/test")).sort()) {
    const name = `tools/perf/test/${file}`;
    if (name === hydrationTest) continue;
    if (file.endsWith(".gallery.mjs")) {
      suites["perf-release"].push(name);
    } else if (file.endsWith(".test.mjs")) {
      suites[functional.has(file) ? "test-docs" : "perf-docs"].push(name);
    }
  }
  return suites;
}

function testCommand(suites, stage) {
  const shard = /^perf-docs-([12])$/.exec(stage);
  if (shard) stage = "perf-docs";
  if (!suites[stage]?.length) throw new Error(`No test suites for ${stage}`);
  // The three-worker trial covered a 16-CPU host. Keep smaller runners at two.
  const workers = {
    "test-docs": availableParallelism() >= 16 ? 3 : 2,
    "perf-docs": 1,
    "perf-release": 2,
  };
  return ["node", "--test", "--test-reporter=tap", `--test-concurrency=${workers[stage]}`,
    ...(shard ? [`--test-shard=${shard[1]}/2`] : []), ...suites[stage]];
}

// CI and perf-test-release consume already built bundles without writing resume state.
export function runReleaseTests(...groups) {
  const suites = releaseSuites(root);
  if (!groups.length) throw new Error("Expected a release test group");
  for (const stage of groups) {
    const { skipped } = execute({
      command: testCommand(suites, stage), repoRoot: root, env: { ...process.env, DOCS_REQUIRED: "1" },
    });
    if (skipped !== 0) throw new Error(`${stage} skipped=${skipped}`);
  }
}

function digestFiles(dir, files) {
  const hash = createHash("sha256");
  for (const name of [...files].sort()) {
    const data = fs.readFileSync(path.join(dir, name));
    hash.update(`${name}\0${data.length}\0`).update(data);
  }
  return hash.digest("hex");
}

function definitions(repoRoot, command, stage) {
  const files = new Set(["tools/verify-run.mjs", "tools/build-provenance.mjs",
    ...command.filter((arg) => arg.startsWith("tools/") && arg.endsWith(".mjs"))]);
  if (["build-root", "build-pages"].includes(stage)) files.add("tools/order_embed_css.py");
  if (!stage.startsWith("build-")) files.add("tools/package-lock.json");
  for (const file of files) {
    if (!file.endsWith(".mjs")) continue;
    const source = fs.readFileSync(path.join(repoRoot, file), "utf8");
    const imports = /(?:^(?:import|export)\s+(?:[^;"']*?\bfrom\s+)?|\bimport\(\s*)["'](\.[^"']+\.mjs)["']/gm;
    for (const [, dependency] of source.matchAll(imports)) {
      files.add(path.join(path.dirname(file), dependency));
    }
  }
  return digestFiles(repoRoot, files);
}

function artifacts(bundle, options, selections) {
  const expected = { ...options, expectedBasePath: bundle.basePath, app: bundle.app };
  const verified = bundle.kind === "site"
    ? verifySiteBundle(bundle.publicDir, expected)
    : verifyAppBundle(bundle.publicDir, expected);
  const { manifest, manifestPath, dir } = verified;
  const apps = bundle.kind === "site" ? manifest.inputs.apps : { [bundle.app]: manifest.inputs };
  for (const [name, inputs] of Object.entries(apps)) selections[name] = inputs.features;
  const files = fs.readdirSync(dir, { recursive: true }).filter((name) => fs.statSync(path.join(dir, name)).isFile());
  return {
    manifest: createHash("sha256").update(fs.readFileSync(manifestPath)).digest("hex"),
    public: digestFiles(dir, files),
    ...(bundle.kind === "site" ? { host: manifest.hostWasm.sha256, embed: manifest.embedWasm.sha256 }
      : { wasm: manifest.wasm.sha256 }),
  };
}

function execute({ command, repoRoot, env }) {
  const tests = command.includes("--test");
  const result = spawnSync(process.execPath, command.slice(1), {
    cwd: repoRoot, env, encoding: "utf8", stdio: tests ? ["ignore", "pipe", "inherit"] : "inherit",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (tests && result.stdout) process.stdout.write(result.stdout);
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${command[1]} failed (${result.signal ?? result.status})`);
  if (!tests) return { skipped: 0 };
  const skipped = [...result.stdout.matchAll(/^# skipped (\d+)$/gm)];
  if (skipped.length !== 1 || !/^# pass [1-9]\d*$/m.test(result.stdout)) throw new Error("Missing passing test or skip summary");
  return { skipped: Number(skipped[0][1]) };
}

function save(file, state) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const temp = `${file}.${process.pid}.tmp`;
  fs.writeFileSync(temp, JSON.stringify(state, null, 2) + "\n");
  fs.renameSync(temp, file);
}

function mismatch(previous, current) {
  if (!previous) return "no prior record";
  if (previous.status !== "passed") return previous.status === "failed" ? "status=failed" : "incomplete status";
  if (previous.skipped !== 0) return Number.isInteger(previous.skipped) ? `skipped=${previous.skipped}` : "missing skip count";
  for (const [key, value] of Object.entries(current)) {
    if (!isDeepStrictEqual(previous[key], value)) return key === "worktree" ? "wrong worktree" : `${key} changed`;
  }
}

export function runVerify({
  repoRoot = root, profile = "release", basePath = "/ariadyne-ui", features = null,
  resume = true, fresh = false, stopAfter, env = process.env, toolchain, log = console.log,
  stateFile = path.join(repoRoot, "target/bundles/verify", profile, "state.json"),
} = {}, executor = execute) {
  if (!["release", "release-fast"].includes(profile)) throw new TypeError(`Invalid verify profile: ${profile}`);
  if (stopAfter !== undefined && !stages.includes(stopAfter)) throw new TypeError("Unknown --stop-after stage");
  stateFile = path.resolve(stateFile);
  if (stateFile.split(path.sep).includes("public")) throw new TypeError("Verification state cannot be public");
  basePath = normalizeBasePath(basePath);
  const worktree = resolveSourceRoot(repoRoot, env);
  const { rustc, dx, wasmOpt = null, node = process.version } = toolchain ?? readToolchainVersions(env);
  toolchain = { rustc, dx, wasmOpt, node };
  const bundles = {
    root: bundlePaths(repoRoot, { profile }),
    pages: bundlePaths(repoRoot, { profile, basePath }),
    gallery: bundlePaths(repoRoot, { kind: "app", app: "gallery", profile }),
    hydration: bundlePaths(repoRoot, { kind: "app", app: "dev-specimen", profile, slug: "hydration" }),
  };
  let state = { schemaVersion, stages: {} };
  let reset = fresh || !resume ? "--fresh" : null;
  if (!reset && fs.existsSync(stateFile)) {
    try {
      const saved = JSON.parse(fs.readFileSync(stateFile, "utf8"));
      if (saved.schemaVersion !== schemaVersion || !saved.stages || typeof saved.stages !== "object" ||
          Array.isArray(saved.stages)) throw new Error();
      state = saved;
    } catch {
      reset = "corrupt or incomplete state";
    }
  }
  const suites = releaseSuites(repoRoot);
  const expected = { repoRoot, env, expectedProfile: profile, expectedToolchain: toolchain };
  for (const stage of stages) {
    const build = stage.startsWith("build-");
    const galleryTests = stage === "perf-release";
    const target = galleryTests ? "gallery" : suites[stage] ? "root" : stage.split("-")[1];
    const bundle = bundles[target];
    const requiredEnv = { BASE_PATH: bundle.basePath };
    const dirs = {};
    const profileArg = `--profile=${profile}`;
    let command = ["node"];
    if (build) {
      if (target === "hydration") command.push("tools/dev-specimen.mjs", "hydration", "--build-only", profileArg);
      else command.push("tools/docs-build.mjs", profileArg,
        target === "gallery" ? "--app=gallery" : `--base-path=${bundle.basePath}`);
    } else if (suites[stage]) {
      command = testCommand(suites, stage);
      Object.assign(requiredEnv, { DOCS_REQUIRED: "1", DOCS_ALLOWED_PROFILES: profile });
      dirs[galleryTests ? "GALLERY_PUBLIC_DIR" : "DOCS_PUBLIC_DIR"] = bundle.publicDir;
    } else if (target === "hydration") {
      command.push("--test", "--test-reporter=tap", hydrationTest);
      requiredEnv.HYDRATION_REQUIRED = "1";
      dirs.HYDRATION_PUBLIC_DIR = bundle.publicDir;
    } else {
      command.push("tools/docs-smoke.mjs", `--dir=${bundle.publicDir}`, profileArg);
      if (target === "pages") command.push(`--base-path=${basePath}`);
    }
    const fingerprint = {
      schemaVersion, stage, worktree, profile, basePath: bundle.basePath, command, requiredEnv,
      toolchain, testDefinitionsSha256: definitions(repoRoot, command, stage),
    };
    const inspect = () => {
      const selections = {};
      const artifactHashes = { [target]: artifacts(bundle, expected, selections) };
      return { features: features ?? selections, artifactHashes };
    };
    const previous = state.stages[stage];
    let reason = reset ?? mismatch(previous, fingerprint);
    let before;
    try {
      before = inspect();
      reason ??= mismatch(previous, before);
    } catch (error) {
      if (!build) throw error;
      reason ??= `missing output or invalid bundle (${error.message})`;
    }
    if (reason) {
      log(`[RERUN] ${stage} — ${reason}`);
      const record = { ...fingerprint, status: "running", skipped: null };
      state.stages[stage] = record;
      save(stateFile, state);
      const start = performance.now();
      try {
        const result = executor({ stage, command, repoRoot, bundle, env: { ...env, ...requiredEnv, ...dirs } });
        record.skipped = result?.skipped;
        if (result?.status && result.status !== "passed") throw new Error(`${stage} failed`);
        if (record.skipped !== 0) throw new Error(`${stage} skipped=${record.skipped}`);
        const after = inspect();
        if ((!build && !isDeepStrictEqual(before, after)) ||
            definitions(repoRoot, command, stage) !== fingerprint.testDefinitionsSha256) {
          throw new Error(`${stage} inputs changed while running`);
        }
        Object.assign(record, after, { status: "passed" });
      } catch (error) {
        record.status = "failed";
        throw error;
      } finally {
        save(stateFile, state);
        log(`[${record.status.toUpperCase()}] ${stage} in ${((performance.now() - start) / 1000).toFixed(2)}s`);
      }
    } else {
      log(`[REUSED] ${stage} — identical verified inputs, toolchain, tests, and artifacts`);
    }
    if (stopAfter === stage) break;
  }
  // Earlier checks can finish minutes before the last build. Don't pass a mixed revision.
  if (!stopAfter || stopAfter === stages.at(-1)) {
    if (!isDeepStrictEqual(releaseSuites(repoRoot), suites)) throw new Error("Release test list changed while running");
    const current = {};
    for (const stage of stages) {
      const record = state.stages[stage];
      if (definitions(repoRoot, record.command, stage) !== record.testDefinitionsSha256) {
        throw new Error(`${stage} definitions changed while running`);
      }
      for (const [key, hashes] of Object.entries(record.artifactHashes)) {
        current[key] ??= artifacts(bundles[key], expected, {});
        if (!isDeepStrictEqual(current[key], hashes)) throw new Error(`${stage} artifacts changed while running`);
      }
    }
  }
  return state;
}

if (path.resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  try {
    const bool = { type: "boolean" }, string = { type: "string" };
    const { values } = parseArgs({ options: {
      profile: string, fast: bool, release: bool, "base-path": string, resume: bool,
      fresh: bool, "no-resume": bool, "stop-after": string, "state-file": string,
    } });
    if ([values.fast, values.release, values.profile !== undefined].filter(Boolean).length > 1) {
      throw new TypeError("Choose one profile");
    }
    runVerify({
      profile: values.fast ? "release-fast" : values.profile, basePath: values["base-path"],
      fresh: values.fresh || values["no-resume"], stopAfter: values["stop-after"], stateFile: values["state-file"],
    });
  } catch (error) {
    console.error(`verify: ${error.message}`);
    process.exitCode = error instanceof TypeError ? 2 : 1;
  }
}
