#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual, parseArgs } from "node:util";
import {
  bundlePaths, normalizeBasePath, readToolchainVersions, resolveSourceRoot, verifyAppBundle, verifySiteBundle,
} from "./build-provenance.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const schemaVersion = 1;
const hydrationTest = "tools/perf/test/ssr_hydration.test.mjs";
const stages = ["build-root", "build-gallery", "build-pages", "build-hydration",
  "smoke-root", "smoke-hydration", "perf-release", "smoke-pages"];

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
  for (const stage of stages) {
    const build = stage.startsWith("build-");
    const perf = stage === "perf-release";
    const target = perf ? "root" : stage.split("-")[1];
    const bundle = bundles[target];
    const requiredEnv = { BASE_PATH: bundle.basePath };
    const dirs = {};
    const profileArg = `--profile=${profile}`;
    const command = ["node"];
    if (build) {
      if (target === "hydration") command.push("tools/dev-specimen.mjs", "hydration", "--build-only", profileArg);
      else command.push("tools/docs-build.mjs", profileArg,
        target === "gallery" ? "--app=gallery" : `--base-path=${bundle.basePath}`);
    } else if (perf || target === "hydration") {
      command.push("--test", "--test-reporter=tap");
      if (perf) {
        const suites = fs.readdirSync(path.join(repoRoot, "tools/perf/test")).sort()
          .filter((file) => file.endsWith(".test.mjs") || file.endsWith(".gallery.mjs"))
          .map((file) => `tools/perf/test/${file}`)
          .filter((file) => file !== hydrationTest);
        if (!suites.length) throw new Error("No release test suites");
        command.push("--test-concurrency=1", ...suites);
        Object.assign(requiredEnv, { DOCS_REQUIRED: "1", DOCS_ALLOWED_PROFILES: profile });
        Object.assign(dirs, { DOCS_PUBLIC_DIR: bundle.publicDir, GALLERY_PUBLIC_DIR: bundles.gallery.publicDir });
      } else {
        command.push(hydrationTest);
        requiredEnv.HYDRATION_REQUIRED = "1";
        dirs.HYDRATION_PUBLIC_DIR = bundle.publicDir;
      }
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
      const expected = { repoRoot, env, expectedProfile: profile, expectedToolchain: toolchain };
      const artifactHashes = Object.fromEntries((perf ? ["root", "gallery"] : [target]).map((key) => [
        key, artifacts(bundles[key], expected, selections),
      ]));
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
      }
    } else {
      log(`[REUSED] ${stage} — identical verified inputs, toolchain, tests, and artifacts`);
    }
    if (stopAfter === stage) break;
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
