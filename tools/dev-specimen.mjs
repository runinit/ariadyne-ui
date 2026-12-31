#!/usr/bin/env node
// Build a selected subset of gallery, keeping its bundle independent of the full gallery.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import {
  SCHEMA_VERSION, VALID_PROFILES, bundlePaths, computeAppInputDigest, manifestInputs,
  publicBundleDigest, readToolchainVersions, resolveSourceRoot, verifyAppBundle,
} from "./build-provenance.mjs";
import { attachErrors } from "./smoke/helpers.mjs";

const repoRoot = fileURLToPath(new URL("../", import.meta.url));
const app = "dev-specimen";
const registry = {
  button: { features: ["specimen-button"], slug: "button", specimen: true },
  select: { features: ["specimen-select"], slug: "select", specimen: true },
  input: { features: ["specimen-input"], slug: "input", specimen: true },
  "login-block": { features: ["specimen-login-block"], slug: "login-block", specimen: true },
  hydration: { features: ["hydration-fixture"], slug: "hydration", hydration: true },
};

function run(command, args, env = process.env) {
  execFileSync(command, args, { cwd: repoRoot, env, stdio: ["ignore", 2, 2] });
}

function digest(file) {
  return createHash("sha256").update(fs.readFileSync(file)).digest("hex");
}

function verifySpecimen(dir, options) {
  const bundle = verifyAppBundle(dir, { app, repoRoot, expectedBasePath: "", ...options });
  assert.equal(digest(path.join(dir, "index.html")), bundle.manifest.indexSha256, "Stale specimen HTML");
}

function build(paths, hydration, flags) {
  const { profile, features, specimens, rootDir, publicDir } = paths;
  const expected = { expectedProfile: profile, features, specimens };
  if (flags["skip-build"]) {
    verifySpecimen(publicDir, expected);
    return true;
  }
  const toolchain = readToolchainVersions(process.env, false);
  expected.expectedToolchain = toolchain;
  if (!flags.force && fs.existsSync(paths.manifestPath)) {
    try {
      // Each selection has its own saved inputs. A later gallery build can overwrite gallery.d.
      verifySpecimen(publicDir, expected);
      return true;
    } catch (error) {
      console.error(`Cache rejected: ${error.message}`);
    }
  }

  const cargoProfile = profile === "release" ? "wasm-release" : profile;
  const depInfoPath = `target/wasm32-unknown-unknown/${cargoProfile}/gallery.d`;
  const snapshot = () => computeAppInputDigest(repoRoot, app, { ...paths, saved: { mode: "broad" } }).digest;
  const before = snapshot();
  const candidates = [...new Set(["debug", "release", profile])].map((name) =>
    path.join(repoRoot, "target/dx/gallery", name, "web/public"));
  for (const dir of candidates) fs.rmSync(dir, { recursive: true, force: true });
  run("dx", ["build", "--package", "gallery", "--web", "--no-default-features", "--features", features.join(","),
    ...(profile === "release" ? ["--release"] : ["--profile", profile, "--debug-symbols", "false"])]);
  const outputs = candidates.filter((dir) => fs.existsSync(path.join(dir, "index.html")));
  assert.equal(outputs.length, 1, "Expected exactly one fresh gallery output");

  fs.mkdirSync(path.dirname(rootDir), { recursive: true });
  const stage = fs.mkdtempSync(`${rootDir}.stage-`);
  const dir = path.join(stage, "public");
  const previous = `${stage}.previous`;
  try {
    fs.cpSync(outputs[0], dir, { recursive: true });
    const index = path.join(dir, "index.html");
    if (hydration) {
      run("cargo", ["run", "-p", "gallery", "--bin", "ssr_render", "--no-default-features",
        "--features", "ssr-render", "--locked", "--", index]);
    }
    const inputs = manifestInputs(computeAppInputDigest(repoRoot, app, { ...paths, depInfoPath }));
    assert.equal(snapshot(), before, "Source changed during build, retry");
    const assets = fs.readdirSync(path.join(dir, "assets"), { recursive: true }).filter((name) => name.endsWith(".wasm"));
    assert.equal(assets.length, 1, "Expected exactly one gallery wasm");
    const wasmPath = path.join("assets", assets[0]);
    const wasm = path.join(dir, wasmPath);
    const bytes = fs.statSync(wasm).size;
    const manifest = {
      schemaVersion: SCHEMA_VERSION, kind: "app", app, profile, basePath: "", inputs, toolchain,
      worktree: { sourceRoot: resolveSourceRoot(repoRoot) }, wasmOptApplied: false, indexSha256: digest(index),
      publicSha256: publicBundleDigest(dir),
      wasm: { path: wasmPath, sha256: digest(wasm), bytes, rawBytes: bytes, gzip9Bytes: null, ozBytes: null, ozGzip9Bytes: null },
    };
    fs.writeFileSync(path.join(stage, "provenance.json"), JSON.stringify(manifest, null, 2) + "\n");
    verifySpecimen(dir, expected);
    if (fs.existsSync(rootDir)) fs.renameSync(rootDir, previous);
    try {
      fs.renameSync(stage, rootDir);
    } catch (error) {
      if (fs.existsSync(previous)) fs.renameSync(previous, rootDir);
      throw error;
    }
    fs.rmSync(previous, { recursive: true, force: true });
  } finally {
    fs.rmSync(stage, { recursive: true, force: true });
  }
  return false;
}

export async function exerciseButton(page, touch = false) {
  const action = page.locator("#action");
  if (touch) await action.tap();
  else await action.click();
  await action.getByText("Pressed 1", { exact: true }).waitFor();
}

export async function exerciseSelect(page) {
  const trigger = page.locator("#sel-main");
  await trigger.focus();
  await page.keyboard.press("Enter");
  await page.locator('#sel-main[aria-expanded="true"]').waitFor();
  await page.getByRole("listbox").waitFor();
  await page.locator('[role="option"]:focus').waitFor();
  await page.keyboard.press("ArrowDown");
  await page.getByRole("option", { name: "Weekly", exact: true }).and(page.locator(":focus")).waitFor();
  await page.keyboard.press("Escape");
  await page.locator('#sel-main[aria-expanded="false"]:focus').waitFor();
  await page.getByRole("listbox").waitFor({ state: "hidden" });
}

export async function submitLogin(page, touch = false) {
  const submit = page.getByTestId("hydrate-login-submit");
  if (touch) await submit.tap();
  else await submit.click();
  await page.getByTestId("login-specimen-result").filter({ hasText: "ada@example.com (15 characters)" }).waitFor();
}

async function smokeGallery(origin, specimens, launchBrowser) {
  const browser = await launchBrowser();
  try {
    const page = await browser.newPage();
    const errors = [];
    attachErrors(page, "specimen", errors);
    for (const name of specimens) {
      await page.goto(`${origin}/?only=${name}`);
      await page.locator(`section#${name}`).waitFor();
      if (name === "button") await exerciseButton(page);
      if (name === "select") await exerciseSelect(page);
      if (name === "input") {
        const control = page.locator("#clear-control");
        await control.fill("Edited note");
        assert.equal(await control.inputValue(), "Edited note");
        await page.locator("#clear-btn").click();
        await page.waitForFunction(() => document.querySelector("#clear-control").value === "");
      }
      if (name === "login-block") {
        await page.getByTestId("hydrate-login-email").fill("ada@example.com");
        await page.getByTestId("hydrate-login-password").fill("correct-horse-8");
        await submitLogin(page);
      }
      assert.deepEqual(errors, []);
    }
  } finally {
    await browser.close();
  }
}

async function main() {
  const start = performance.now();
  const bool = { type: "boolean" };
  const { values: flags, positionals } = parseArgs({ allowPositionals: true, options: {
    list: bool, "build-only": bool, smoke: bool, serve: bool, force: bool, "skip-build": bool,
    json: bool, "print-path": bool, profile: { type: "string", default: "dev-web" },
  } });
  const { profile } = flags;
  if (!VALID_PROFILES.includes(profile)) throw new TypeError(`Invalid profile: ${profile}`);
  const specimens = [...new Set(positionals)].sort();
  const selected = specimens.map((name) => {
    if (!Object.hasOwn(registry, name)) throw new TypeError(`Unknown specimen: ${name}`);
    return registry[name];
  });
  if (flags.list) {
    console.log(flags.json ? JSON.stringify(registry) : Object.keys(registry).join("\n"));
    return;
  }
  if (!selected.length) throw new TypeError("Select at least one specimen (see --list)");
  const hydration = selected.some((entry) => entry.hydration);
  if (hydration && selected.length > 1) throw new TypeError("Run hydration separately");
  if (flags.force && flags["skip-build"]) throw new TypeError("Choose --force or --skip-build");
  if ([flags.serve, flags.smoke, flags["build-only"]].filter(Boolean).length > 1) {
    throw new TypeError("Choose --serve, --smoke or --build-only");
  }
  const features = [...new Set(selected.flatMap((entry) => entry.features))].sort();
  const slug = selected.map((entry) => entry.slug).join("+");
  const paths = bundlePaths(repoRoot, { kind: "app", app, profile, slug, features, specimens });
  const serve = flags.serve || !(flags.smoke || flags["build-only"] || flags.json || flags["print-path"]);
  if (flags.smoke) {
    const { runPreflight } = await import("./preflight.mjs");
    runPreflight({ repoRoot, browser: true, build: !flags["skip-build"] });
  } else if (serve) {
    const { ensureToolsDeps } = await import("./preflight.mjs");
    ensureToolsDeps(repoRoot);
  }
  const reused = build(paths, hydration, flags);
  const { publicDir } = paths;
  let url;
  if (serve || flags.smoke) {
    if (hydration && flags.smoke) {
      run(process.execPath, ["--test", "tools/perf/test/ssr_hydration.test.mjs"],
        { ...process.env, HYDRATION_REQUIRED: "1", HYDRATION_PUBLIC_DIR: publicDir });
    } else {
      const { launchBrowser, serveDir } = await import("./browser.mjs");
      const server = await serveDir(publicDir);
      if (serve) {
        url = server.origin + (selected.length === 1 && !hydration ? `/?only=${slug}` : "/");
      } else {
        try {
          await smokeGallery(server.origin, specimens, launchBrowser);
        } finally {
          await server.close();
        }
      }
    }
  }
  const elapsedMs = Math.round(performance.now() - start);
  if (flags.json) console.log(JSON.stringify({ publicDir, profile, slug, features, specimens, reused, elapsedMs, url }));
  else if (flags["print-path"]) console.log(publicDir);
  else console.log(`${slug} (${profile}) ${reused ? "reused" : "built"}${flags.smoke ? ", smoke passed" : ""} in ${elapsedMs} ms — ${url ?? publicDir}`);
}

if (path.resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(`dev-specimen: ${error.message}`);
    process.exitCode = error instanceof TypeError ? 2 : 1;
  });
}
