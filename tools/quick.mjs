#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const repo = fileURLToPath(new URL("../", import.meta.url));
const crate = path.join(repo, "crates/ariadyne-ui");
const read = (name) => readFileSync(path.join(crate, name), "utf8");
const tiers = ["primitives", "organisms", "core", "overlays", "charts", "effects", "webgl", "grid", "workflow-editor"];
const usage = "node tools/quick.mjs [--no-wasm] <component-or-module> [filter ...] [-- --nocapture] | --list";
const started = performance.now();

function fail(message, code = 2) {
  console.error(message);
  process.exit(code);
}

function targets() {
  const result = new Map();
  const manifest = read("Cargo.toml");
  for (const entry of manifest.split(/^\s*\[\[test\]\]\s*$/m).slice(1)) {
    const block = entry.split(/^\[/m)[0];
    const name = block.match(/^name\s*=\s*"([^"]+)"/m)?.[1];
    const features = block.match(/^required-features\s*=\s*\[([^\]]*)\]/m)?.[1] ?? "";
    const tier = features.match(/"([^"]+)"/)?.[1] ?? "primitives";
    if (!name || !tiers.includes(tier)) fail(`Invalid test entry: ${block}`);
    const file = block.match(/^path\s*=\s*"([^"]+)"/m)?.[1] ?? `tests/${name}.rs`;
    if (!existsSync(path.join(crate, file))) continue;
    result.set(name, { tier, test: name });
    const tierDir = tier.replaceAll("-", "_");
    if (name === `tier_${tierDir}`) {
      for (const file of readdirSync(path.join(crate, "tests/tiers", tierDir))) {
        if (file.endsWith(".rs") && file !== "mod.rs" && file !== "common.rs") {
          const component = path.basename(file, ".rs");
          result.set(component, { tier, test: name, group: component });
        }
      }
    }
  }

  const uiFeatures = new Map([...read("src/ui/mod.rs").matchAll(
    /#\[cfg\(feature = "(\w+)"\)\]\s+(?:pub(?:\(\w+\))? )?mod (\w+);/g,
  )].map(([, tier, name]) => [name, tier]));
  const crateDirs = readdirSync(path.join(repo, "crates"), { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name.startsWith("ariadyne-"))
    .map((entry) => entry.name)
    .sort();
  for (const pkg of crateDirs) {
    const srcRoot = path.join(repo, "crates", pkg, "src");
    if (!existsSync(srcRoot)) continue;
    for (const file of readdirSync(srcRoot, { recursive: true }).sort()) {
      if (!file.endsWith(".rs") || !/^\s*#\[test\]/m.test(readFileSync(path.join(srcRoot, file), "utf8"))) continue;
      const parts = file.replace(/(?:\/mod)?\.rs$/, "").split("/");
      const [area, component] = parts;
      const tier = pkg === "ariadyne-ui"
        ? (area === "ui" ? uiFeatures.get(component) : "primitives")
        : pkg === "ariadyne-foundation" || pkg === "ariadyne-attributes"
          ? "primitives"
          : pkg.replace(/^ariadyne-/, "");
      if (!tier) continue;
      // Prefer the public component over a same-named private browser helper.
      const names = [parts.at(-1)];
      if (area === "ui") names.unshift(component);
      else names.push(area);
      for (const name of names) {
        if (name === "ui") continue;
        const module = parts.slice(0, parts.indexOf(name) + 1).join("::");
        const previous = result.get(name);
        if (previous?.lib && previous.lib.split("::").length <= module.split("::").length) continue;
        const features = module === "motion::metrics" ? "primitives,morph-metrics" : tier;
        result.set(name, { tier: features, ...previous, lib: module, libPkg: pkg });
      }
    }
  }
  return result;
}

function cargo(args) {
  console.log("$ cargo", args.join(" "));
  const run = spawnSync("cargo", args, { cwd: repo, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  if (run.error) throw run.error;
  if (!args.includes("--list") || run.status !== 0) process.stdout.write(run.stdout);
  if (run.status !== 0) fail("Cargo failed", 1);
  return run.stdout;
}

const args = process.argv.slice(2);
if (args.includes("--help") || args.includes("-h")) {
  console.log(usage);
  process.exit(0);
}
const catalog = targets();
if (args.includes("--list")) {
  for (const [key, { tier, test, lib, group }] of [...catalog].sort()) {
    const integration = test ? `--test ${test}${group ? " " + group + "::" : ""}` : "";
    console.log(`${key.replaceAll("_", "-")} [${tier}] ${integration}${lib ? " --lib " + lib + "::" : ""}`);
  }
  process.exit(0);
}
const [raw, ...extra] = args.filter((arg) => arg !== "--no-wasm");
const target = catalog.get(raw?.replaceAll("-", "_"));
if (!target) fail(`Missing or unknown quick target '${raw ?? ""}'. Use --list.`);
const { tier, test, group, lib, libPkg } = target;
console.log(`quick ${raw} [${tier}]`);
const flags = ["--no-default-features", "--features", tier, "--locked"];
const filters = [];
const options = [];
for (let i = 0; i < extra.length; i++) {
  const arg = extra[i];
  if (arg === "--" || arg === "--exact") continue;
  if (!arg.startsWith("-")) filters.push(arg);
  else {
    options.push(arg);
    if (["--skip", "--format", "--test-threads", "--color"].includes(arg)) {
      if (++i === extra.length) fail(`Missing value for ${arg}`);
      options.push(extra[i]);
    }
  }
}
let total = 0;

function native(kind, module, pkg = "ariadyne-ui") {
  const pkgFlags = pkg === "ariadyne-ui"
    ? flags
    : tier.includes("morph-metrics")
      ? ["--features", "morph-metrics", "--locked"]
      : ["--locked"];
  const command = ["test", "-p", pkg, ...pkgFlags, ...kind];
  let selection = module ? [`${module}::`] : [];
  const grouped = group && kind[0] === "--test";
  if (grouped || filters.length) {
    // libtest filters are ORed substrings: "button::" also matches "hero_button::".
    const listing = cargo([...command, "--", "--list"]);
    const names = [...listing.matchAll(/^([\w:]+): test$/gm)].map((m) => m[1]);
    const exact = extra.includes("--exact");
    const matches = names.filter((name) => {
      if (grouped && !name.split("::").slice(0, -1).includes(group)) return false;
      if (!grouped && module && !name.startsWith(`${module}::`)) return false;
      return !filters.length || filters.some((filter) => exact ? name === filter : name.includes(filter));
    });
    if (!matches.length) {
      if (filters.length) return;
      fail(`No tests found for ${module}`, 1);
    }
    selection = ["--exact", ...matches];
  }
  const harness = [...selection, ...options];
  const output = cargo(harness.length ? [...command, "--", ...harness] : command);
  const count = Number(output.match(/^test result: ok\. (\d+) passed;/m)?.[1]);
  if (!count) fail(`No native tests passed for ${kind.join(" ")}`, 1);
  total += count;
}

if (test) native(["--test", test], group);
if (lib) native(["--lib"], lib, libPkg ?? "ariadyne-ui");
if (!total) fail(`No native tests matched ${raw} ${filters.join(" ")}`, 1);
if (!args.includes("--no-wasm")) {
  cargo(["check", "-p", "ariadyne-ui", "--target", "wasm32-unknown-unknown", "--target-dir", "target/wasm-check", ...flags]);
}
console.log(`quick ${raw}: ${total} native tests passed in ${((performance.now() - started) / 1000).toFixed(2)} s`);
