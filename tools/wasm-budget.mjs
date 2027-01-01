#!/usr/bin/env node
// Build each package separately so Cargo never unifies the consumers' feature sets.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { WASM_OPT_FLAGS, readToolchainVersions } from "./build-provenance.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const consumers = [
  {
    name: "primitives-minimal", feature: "primitives", imports: "ui::{Button, Input}",
    render: 'Button { "Save" } Input { placeholder: "Name" }',
  },
  {
    name: "primitives-icon", feature: "primitives", imports: "ui::{Button, Icon, icons}",
    render: 'Button { Icon { icon: icons::CHECK } "Save" }',
  },
  {
    name: "core-minimal", feature: "core", imports: "ui::{Button, Table, TableBody, TableRow, TableCell}",
    render: 'Button { "Save" } Table { TableBody { TableRow { TableCell { "Row" } } } }',
  },
  {
    name: "organisms-composition", feature: "core", imports: "ui::OrganismComposition",
    render: "OrganismComposition {}",
  },
  {
    name: "primitives-blocks-login", feature: "primitives", imports: "blocks::{LoginAuthState, LoginBlock, LoginCredentials}",
    render: "LoginBlock { auth_state: LoginAuthState::Idle, on_submit: Callback::new(|_: LoginCredentials| {}) }",
  },
];

function prepare(dir) {
  const original = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
  const profiles = ["release", "wasm-release", "release-fast"].map((name) => {
    const header = `[profile.${name}]`;
    const section = original.split(header)[1]?.split(/^\[/m)[0].replace(/^#.*$/gm, "").trim();
    assert.ok(section, `Missing ${header}`);
    return `${header}\n${section}`;
  });
  const pins = ["dioxus", "dioxus-primitives"].map((name) => {
    const entry = original.match(new RegExp(`^${name} = \\{.*\\}$`, "m"))?.[0];
    assert.ok(entry && /version = "=|rev = "[0-9a-f]{40}"/.test(entry), `Missing ${name} pin`);
    return entry;
  });
  const library = path.join(root, "crates/ariadyne-ui");
  assert.ok(fs.statSync(path.join(library, "Cargo.toml")).isFile());
  const workspace = `[workspace]
resolver = "3"
members = ${JSON.stringify(consumers.map((app) => app.name))}

[workspace.dependencies]
${pins.join("\n")}

${profiles.join("\n\n")}
`;
  fs.writeFileSync(path.join(dir, "Cargo.toml"), workspace);
  fs.copyFileSync(path.join(root, "Cargo.lock"), path.join(dir, "Cargo.lock"));
  // dx varies this unused metadata per binary, invalidating dioxus-cli-config and its dependents.
  fs.mkdirSync(path.join(dir, ".cargo"));
  fs.writeFileSync(path.join(dir, ".cargo/config.toml"),
    '[env]\nDIOXUS_PRODUCT_NAME = { value = "AriadyneBudget", force = true }\n');
  for (const { name, feature, imports, render } of consumers) {
    const app = path.join(dir, name);
    fs.mkdirSync(path.join(app, "src"), { recursive: true });
    fs.writeFileSync(path.join(app, "Cargo.toml"), `[package]
name = "${name}"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
ariadyne-ui = { path = ${JSON.stringify(library)}, default-features = false, features = ["${feature}"] }
dioxus = { workspace = true, features = ["minimal", "lib", "web"] }
`);
    fs.writeFileSync(path.join(app, "Dioxus.toml"), `[application]\nname = "${name}"\n`);
    fs.writeFileSync(path.join(app, "src/main.rs"), `use ariadyne_ui::{AriadyneStyles, ${imports}};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(|| rsx! {
        AriadyneStyles {}
        ${render}
    });
}
`);
    for (const file of ["Cargo.toml", "Dioxus.toml", "src/main.rs"]) {
      assert.ok(fs.statSync(path.join(app, file)).size > 0, `Missing ${name}/${file}`);
    }
  }
  return pins;
}

function sizes(files) {
  let bytes = 0, gzip9Bytes = 0;
  const breakdown = [];
  for (const file of files) {
    const data = fs.readFileSync(file);
    assert.ok(data.length, `Empty output: ${file}`);
    const gz = gzipSync(data, { level: 9 }).length;
    bytes += data.length;
    gzip9Bytes += gz;
    breakdown.push({ file: path.basename(file), bytes: data.length, gzip9Bytes: gz });
  }
  return { bytes, gzip9Bytes, files: breakdown };
}

function measure(dir, app, env, optimize, runTwiggy) {
  const run = ([cmd, ...args]) => execFileSync(cmd, args, { cwd: dir, env, stdio: ["ignore", 2, 2] });
  run(app.command);
  const output = path.join(dir, "target/dx", app.name);
  const candidates = fs.readdirSync(output).map((p) => path.join(output, p, "web/public"))
    .filter((p) => fs.existsSync(path.join(p, "index.html")));
  assert.equal(candidates.length, 1, `Expected one fresh public directory for ${app.name}`);
  const files = fs.readdirSync(candidates[0], { recursive: true }).map((file) => path.join(candidates[0], file));
  const wasm = files.filter((file) => file.endsWith(".wasm"));
  const css = files.filter((file) => file.endsWith(".css"));
  assert.equal(wasm.length, 1, `Expected one Wasm for ${app.name}`);
  assert.ok(css.length, `Missing CSS for ${app.name}`);
  app.rawWasm = sizes(wasm);
  app.css = sizes(css);
  app.wasmOptApplied = optimize;
  if (optimize) {
    const optimized = path.join(dir, app.name + ".oz.wasm");
    run(["wasm-opt", ...WASM_OPT_FLAGS, wasm[0], "-o", optimized]);
    app.optimizedWasm = sizes([optimized]);
  }
  if (runTwiggy) {
    app.twiggyTop = execFileSync("twiggy", ["top", "-n", "20", wasm[0]], { cwd: dir, env, encoding: "utf8" });
  }
}

function markdown(report) {
  const { dryRun, profile, toolchain, apps } = report;
  console.log(`## Minimal consumers (${profile}${dryRun ? ", dry run" : ""})\n`);
  if (dryRun) {
    for (const app of apps) console.log(`- ${app.name} (${app.feature}) — \`${app.command.join(" ")}\``);
  } else {
    console.log(`${toolchain.rustc}, ${toolchain.dx}, ${toolchain.wasmOpt ?? "no wasm-opt"}, Node ${toolchain.node}\n`);
    console.log("| Consumer | Wasm B | gzip -9 B | -Oz B | -Oz gzip -9 B | CSS B | CSS gzip -9 B |");
    console.log("| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (const { name, rawWasm, optimizedWasm, css } of apps) {
      console.log(`| ${name} | ${rawWasm.bytes} | ${rawWasm.gzip9Bytes} | ${optimizedWasm?.bytes ?? "—"} | ${optimizedWasm?.gzip9Bytes ?? "—"} | ${css.bytes} | ${css.gzip9Bytes} |`);
    }
  }
  if (report.tempDir) console.log(`\nWorkspace retained at ${report.tempDir}`);
}

function main() {
  const bool = { type: "boolean" };
  const { values } = parseArgs({ options: {
    profile: { type: "string", default: "release" }, "no-wasm-opt": bool, "require-wasm-opt": bool,
    json: bool, "dry-run": bool, "keep-temp": bool, twiggy: bool,
  } });
  const { profile } = values;
  if (!["release", "release-fast"].includes(profile)) throw new TypeError("Expected release or release-fast");
  if (values["no-wasm-opt"] && values["require-wasm-opt"]) throw new TypeError("Conflicting wasm-opt options");
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "awb-"));
  try {
    const pins = prepare(dir);
    const args = profile === "release" ? ["--release"] : ["--profile", profile, "--debug-symbols", "false"];
    const apps = consumers.map(({ name, feature }) => ({
      name, feature, command: ["dx", "build", "--web", "--package", name, ...args],
    }));
    const report = {
      dryRun: Boolean(values["dry-run"]), profile, pins, apps,
      wasmOptPolicy: values["no-wasm-opt"] ? "disabled" : values["require-wasm-opt"] ? "required" : "if-installed",
      ...(values["keep-temp"] && { tempDir: dir }),
    };
    if (!report.dryRun) {
      // Reuse Cargo intermediates only. Each dx invocation still publishes into a fresh workspace.
      const env = {
        ...process.env,
        CARGO_TARGET_DIR: path.join(dir, "target"),
        CARGO_BUILD_BUILD_DIR: process.env.CARGO_BUILD_BUILD_DIR || path.join(root, "target/wasm-budget"),
      };
      if (env.HOME) env.PATH = [env.PATH, `${env.HOME}/.cargo/bin`, `${env.HOME}/.local/bin`].join(path.delimiter);
      report.toolchain = { ...readToolchainVersions(env, !values["no-wasm-opt"]), node: process.version };
      const optimize = Boolean(report.toolchain.wasmOpt);
      if (!optimize && values["require-wasm-opt"]) throw new Error("Required wasm-opt not found");
      for (const app of apps) measure(dir, app, env, optimize, Boolean(values.twiggy));
    }
    if (values.json) console.log(JSON.stringify(report, null, 2));
    else markdown(report);
  } finally {
    if (!values["keep-temp"]) fs.rmSync(dir, { recursive: true, force: true });
  }
}

try {
  main();
} catch (error) {
  console.error(`wasm-budget: ${error.message}`);
  process.exitCode = error instanceof TypeError ? 2 : 1;
}
