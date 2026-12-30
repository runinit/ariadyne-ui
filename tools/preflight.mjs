#!/usr/bin/env node
// Validate private tools/node_modules, browser executability, and build tools before compilation.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const defaultRepoRoot = fileURLToPath(new URL("../", import.meta.url));
const LOCK_STAMP = ".ariadyne-lock.sha256";
export const REQUIRED_NPM_PACKAGES = ["playwright-core", "axe-core"];
export const REQUIRED_BUILD_TOOLS = ["cargo", "rustc", "dx", "python3"];

export function toolsLockDigest(repoRoot) {
  const hash = createHash("sha256");
  for (const rel of ["tools/package.json", "tools/package-lock.json"]) {
    const file = path.join(repoRoot, rel);
    if (!fs.existsSync(file)) throw new Error(`Missing ${rel}`);
    const data = fs.readFileSync(file);
    hash.update(`${rel}\0${data.length}\0`).update(data);
  }
  return hash.digest("hex");
}

function hasRequiredPackages(nodeModulesDir, packages = REQUIRED_NPM_PACKAGES) {
  return packages.every((pkg) =>
    fs.statSync(path.join(nodeModulesDir, pkg, "package.json"), { throwIfNoEntry: false })?.isFile(),
  );
}

function isRealDir(dir) {
  try {
    return fs.lstatSync(dir).isDirectory();
  } catch {
    return false;
  }
}

function isSymlink(target) {
  try {
    return fs.lstatSync(target).isSymbolicLink();
  } catch {
    return false;
  }
}

function readStamp(nodeModulesDir) {
  try {
    return fs.readFileSync(path.join(nodeModulesDir, LOCK_STAMP), "utf8").trim();
  } catch {
    return null;
  }
}

function writeStamp(nodeModulesDir, digest) {
  const stamp = path.join(nodeModulesDir, LOCK_STAMP);
  const temp = `${stamp}.${process.pid}.tmp`;
  fs.writeFileSync(temp, `${digest}\n`);
  fs.renameSync(temp, stamp);
}

function canSeedFrom(seedRoot, expectedDigest, packages) {
  if (!seedRoot) return false;
  const seedNm = path.join(seedRoot, "tools/node_modules");
  if (!isRealDir(seedNm) || !hasRequiredPackages(seedNm, packages)) return false;
  try {
    return toolsLockDigest(seedRoot) === expectedDigest;
  } catch {
    return false;
  }
}

/**
 * Ensure `tools/node_modules` is a private, non-symlinked directory matching `tools/package-lock.json`.
 * Never lets `npm ci` follow a symlink into a shared checkout.
 */
export function ensureToolsDeps(repoRoot = defaultRepoRoot, {
  install = true,
  seedFrom = process.env.ARIADYNE_SOURCE_ROOT,
  env = process.env,
  packages = REQUIRED_NPM_PACKAGES,
  npmBin = "npm",
} = {}) {
  const toolsDir = path.join(repoRoot, "tools");
  const nmDir = path.join(toolsDir, "node_modules");
  const expected = toolsLockDigest(repoRoot);

  if (isSymlink(nmDir)) {
    if (!install) {
      throw new Error(`Refusing symlinked tools/node_modules at ${nmDir}; migrate to a private install`);
    }
    fs.unlinkSync(nmDir);
  }

  if (isRealDir(nmDir) && hasRequiredPackages(nmDir, packages)) {
    const stamp = readStamp(nmDir);
    if (stamp === expected) {
      return { status: "reused", lockSha256: expected };
    }
    // Preserve an existing direct checkout install that has no stamp yet once verified.
    const isMirror = Boolean(seedFrom && path.resolve(seedFrom) !== path.resolve(repoRoot));
    if (stamp === null && !isMirror) {
      writeStamp(nmDir, expected);
      return { status: "stamped", lockSha256: expected };
    }
  }

  if (!install) {
    throw new Error(`Missing or stale tools/node_modules in ${repoRoot}; run npm --prefix tools ci --include=dev --ignore-scripts --no-audit --no-fund`);
  }

  const sameRoot = seedFrom && path.resolve(seedFrom) === path.resolve(repoRoot);
  if (seedFrom && !sameRoot && canSeedFrom(seedFrom, expected, packages)) {
    const stage = fs.mkdtempSync(path.join(toolsDir, ".node_modules.stage-"));
    const stagedNm = path.join(stage, "node_modules");
    const previous = path.join(stage, "previous");
    try {
      execFileSync("cp", ["-a", "--reflink=auto", path.join(seedFrom, "tools/node_modules"), stagedNm], {
        stdio: ["ignore", "inherit", "inherit"],
      });
      writeStamp(stagedNm, expected);
      if (fs.existsSync(nmDir)) fs.renameSync(nmDir, previous);
      try {
        fs.renameSync(stagedNm, nmDir);
      } catch (error) {
        if (fs.existsSync(previous)) fs.renameSync(previous, nmDir);
        throw error;
      }
      return { status: "seeded", lockSha256: expected };
    } finally {
      fs.rmSync(stage, { recursive: true, force: true });
    }
  }

  if (fs.existsSync(nmDir) && !isRealDir(nmDir)) {
    fs.rmSync(nmDir, { recursive: true, force: true });
  }
  execFileSync(npmBin, ["--prefix", "tools", "ci", "--include=dev", "--ignore-scripts", "--no-audit", "--no-fund"], {
    cwd: repoRoot, env, stdio: ["ignore", "inherit", "inherit"],
  });
  if (!isRealDir(nmDir) || !hasRequiredPackages(nmDir, packages)) {
    throw new Error(`tools/node_modules is still missing required packages (${packages.join(", ")}) after npm ci`);
  }
  writeStamp(nmDir, expected);
  return { status: "installed", lockSha256: expected };
}

function assertExecutable(candidate, label) {
  const value = String(candidate ?? "").trim();
  if (!value) throw new Error(`Invalid ${label}: empty path`);
  let stat;
  try {
    stat = fs.statSync(value);
  } catch {
    throw new Error(`Missing ${label}: ${value}`);
  }
  if (!stat.isFile()) throw new Error(`Invalid ${label} (not a file): ${value}`);
  try {
    fs.accessSync(value, fs.constants.X_OK);
  } catch {
    throw new Error(`Non-executable ${label}: ${value}`);
  }
  return value;
}

export function resolveExecutableOnPath(cmd, env = process.env) {
  const pathEnv = env.PATH ?? "";
  for (const dir of pathEnv.split(path.delimiter).filter(Boolean)) {
    const candidate = path.join(dir, cmd);
    try {
      if (fs.statSync(candidate).isFile()) {
        fs.accessSync(candidate, fs.constants.X_OK);
        return candidate;
      }
    } catch {
      // Keep scanning PATH.
    }
  }
  throw new Error(`Required executable '${cmd}' not found on PATH`);
}

export function checkBuildTools(env = process.env, tools = REQUIRED_BUILD_TOOLS) {
  const resolved = {};
  for (const tool of tools) {
    resolved[tool] = resolveExecutableOnPath(tool, env);
  }
  return resolved;
}

export function checkBrowserPrereqs(repoRoot = defaultRepoRoot, env = process.env) {
  const nmDir = path.join(repoRoot, "tools/node_modules");
  if (isSymlink(nmDir) || !isRealDir(nmDir) || !hasRequiredPackages(nmDir)) {
    throw new Error(`Browser preflight requires private tools/node_modules with ${REQUIRED_NPM_PACKAGES.join(", ")}`);
  }
  if (env.CHROMIUM !== undefined) {
    return { chromium: assertExecutable(env.CHROMIUM, "CHROMIUM override") };
  }
  for (const bin of ["chromium", "chromium-browser", "google-chrome", "google-chrome-stable"]) {
    try {
      return { chromium: resolveExecutableOnPath(bin, env) };
    } catch {
      // Try next candidate.
    }
  }
  throw new Error("No Chromium/Chrome binary found on PATH; set CHROMIUM=/path/to/chromium");
}

export function runPreflight({
  repoRoot = defaultRepoRoot,
  browser = false,
  build = false,
  install = true,
  seedFrom = process.env.ARIADYNE_SOURCE_ROOT,
  env = process.env,
} = {}) {
  const result = {};
  if (browser) {
    result.deps = ensureToolsDeps(repoRoot, { install, seedFrom, env });
    result.browser = checkBrowserPrereqs(repoRoot, env);
  }
  if (build) {
    result.buildTools = checkBuildTools(env);
  }
  return result;
}

if (path.resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const { values: flags } = parseArgs({
    options: {
      browser: { type: "boolean", default: false },
      build: { type: "boolean", default: false },
      "no-install": { type: "boolean", default: false },
      "repo-root": { type: "string", default: defaultRepoRoot },
      json: { type: "boolean", default: false },
    },
  });
  try {
    const out = runPreflight({
      repoRoot: path.resolve(flags["repo-root"]),
      browser: flags.browser,
      build: flags.build,
      install: !flags["no-install"],
    });
    if (flags.json) console.log(JSON.stringify(out));
  } catch (error) {
    console.error(`preflight: ${error.message}`);
    process.exitCode = 1;
  }
}
