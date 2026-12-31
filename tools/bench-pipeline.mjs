#!/usr/bin/env node
// Timing report for the full ARIADYNE integration pipeline.
// Records toolchain versions, cache state, per-stage durations, test counts, skips, and bundle sizes.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { readToolchainVersions, resolveSourceRoot } from "./build-provenance.mjs";

const repoRoot = fileURLToPath(new URL("../", import.meta.url));
const ALL_STAGES = ["check", "check-features", "check-snippets", "verify", "wasm-budget"];
const VALID_STAGES = [...ALL_STAGES, "docs-build-dev"];

function parseTestSummary(output) {
  let passed = 0;
  let failed = 0;
  let ignored = 0;
  let skipped = 0;
  for (const m of output.matchAll(/test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;/g)) {
    passed += Number(m[1]);
    failed += Number(m[2]);
    ignored += Number(m[3]);
  }
  for (const m of output.matchAll(/^# pass (\d+)$/gm)) passed += Number(m[1]);
  for (const m of output.matchAll(/^# fail (\d+)$/gm)) failed += Number(m[1]);
  for (const m of output.matchAll(/^# skipped (\d+)$/gm)) skipped += Number(m[1]);
  for (const m of output.matchAll(/docs-smoke: (\d+)\/(\d+) checks passed/g)) passed += Number(m[1]);
  return { passed, failed, ignored, skipped };
}

function parseVerifySubStages(output) {
  const sub = [];
  for (const m of output.matchAll(/^\[(PASSED|FAILED)\] ([a-z-]+) in ([0-9.]+)s$/gm)) {
    sub.push({ stage: m[2], status: m[1].toLowerCase(), seconds: Number(m[3]) });
  }
  for (const m of output.matchAll(/^\[REUSED\] ([a-z-]+) — /gm)) {
    sub.push({ stage: m[1], status: "reused", seconds: 0 });
  }
  return sub;
}

export function parseCheckSubStages(output) {
  return [...output.matchAll(/^\[CHECK-TIMING\] (native-clippy|native-test|native-doc|wasm-clippy) (\d+) ([0-9.]+)$/gm)]
    .map((m) => ({ stage: m[1], status: m[2] === "0" ? "passed" : "failed", exitCode: Number(m[2]), seconds: Number(m[3]) }));
}

function parseWasmBudget(output) {
  const start = output.indexOf('{\n  "dryRun"');
  if (start === -1) return null;
  try {
    return JSON.parse(output.slice(start));
  } catch {
    return null;
  }
}

function dirSizeKiB(dir) {
  if (!fs.existsSync(dir)) return 0;
  const res = spawnSync("du", ["-sk", "-x", dir], { encoding: "utf8" });
  if (res.status !== 0) return null;
  return Number(res.stdout.trim().split(/\s+/)[0]);
}

function gitRev(cwd) {
  const res = spawnSync("git", ["rev-parse", "--short", "HEAD"], { cwd, encoding: "utf8" });
  return res.status === 0 ? res.stdout.trim() : "unknown";
}

function runStage(name, command, args, env) {
  const started = performance.now();
  const proc = spawnSync(command, args, {
    cwd: repoRoot,
    env: name === "check" ? { ...env, ARIADYNE_CHECK_TIMING: "1" } : env,
    encoding: "utf8",
    maxBuffer: 128 * 1024 * 1024,
  });
  const seconds = Number(((performance.now() - started) / 1000).toFixed(2));
  const combined = `${proc.stdout ?? ""}\n${proc.stderr ?? ""}`;
  const entry = {
    stage: name,
    command: [command, ...args].join(" "),
    status: proc.status === 0 ? "passed" : "failed",
    exitCode: proc.status ?? 1,
    seconds,
    counts: parseTestSummary(combined),
  };
  if (name === "check") entry.subStages = parseCheckSubStages(combined);
  if (name === "verify") entry.subStages = parseVerifySubStages(combined);
  if (name === "wasm-budget") entry.budget = parseWasmBudget(proc.stdout ?? "");
  if (name === "docs-build-dev") entry.profile = "dev-web";
  if (proc.status !== 0) {
    entry.tail = combined.trim().split("\n").slice(-30).join("\n");
  }
  return entry;
}

function formatMarkdown(report) {
  const lines = [
    `### Pipeline Benchmark (${report.label})`,
    `- Revision: \`${report.revision}\` · Verify profile: \`${report.verifyProfile}\` · Toolchain: \`${report.toolchain.rustc}\`, \`${report.toolchain.dx}\`, \`node ${report.toolchain.node}\`, \`wasm-opt: ${report.toolchain.wasmOpt ?? "none"}\``,
    `- Host: ${report.host.cpus} CPUs, ${report.host.memGiB} GiB RAM · Target size: ${report.targetKiBBefore} KiB → ${report.targetKiBAfter} KiB`,
    "",
    "| Stage | Status | Seconds | Passed | Ignored | Skipped |",
    "| --- | --- | ---: | ---: | ---: | ---: |",
  ];
  for (const s of report.stages) {
    lines.push(`| \`${s.stage}\` | ${s.status} | ${s.seconds.toFixed(2)} | ${s.counts.passed} | ${s.counts.ignored} | ${s.counts.skipped} |`);
  }
  lines.push(`| **Total** | ${report.status} | **${report.totalSeconds.toFixed(2)}** | | | |`);
  const check = report.stages.find((s) => s.stage === "check" && s.subStages?.length);
  if (check) {
    lines.push("", "| Check sub-stage | Status | Seconds |", "| --- | --- | ---: |");
    for (const sub of check.subStages) {
      lines.push(`| \`${sub.stage}\` | ${sub.status} | ${sub.seconds.toFixed(2)} |`);
    }
  }
  const verify = report.stages.find((s) => s.stage === "verify" && s.subStages?.length);
  if (verify) {
    lines.push("", "| Verify sub-stage | Status | Seconds |", "| --- | --- | ---: |");
    for (const sub of verify.subStages) {
      lines.push(`| \`${sub.stage}\` | ${sub.status} | ${sub.seconds.toFixed(2)} |`);
    }
  }
  return lines.join("\n");
}

function main() {
  const { values: flags } = parseArgs({
    options: {
      stages: { type: "string", default: ALL_STAGES.join(",") },
      profile: { type: "string", default: "release" },
      label: { type: "string", default: "warm" },
      out: { type: "string" },
      "verify-fresh": { type: "boolean", default: false },
      json: { type: "boolean", default: false },
    },
  });
  const selected = flags.stages.split(",").map((s) => s.trim()).filter(Boolean);
  for (const s of selected) {
    if (!VALID_STAGES.includes(s)) throw new Error(`Unknown stage '${s}'. Valid: ${VALID_STAGES.join(", ")}`);
  }
  const env = { ...process.env };
  const { HOME, PATH } = env;
  if (HOME) env.PATH = [PATH, `${HOME}/.cargo/bin`, `${HOME}/.local/bin`].join(path.delimiter);

  const sourceRoot = resolveSourceRoot(repoRoot, env);
  const toolchain = { ...readToolchainVersions(env, true), node: process.version };
  const targetDir = path.join(repoRoot, "target");
  const targetKiBBefore = dirSizeKiB(targetDir);
  const started = performance.now();
  const results = [];

  for (const stage of selected) {
    let args;
    if (stage === "verify") {
      args = ["verify", `--profile=${flags.profile}`, ...(flags["verify-fresh"] ? ["--fresh"] : [])];
    } else if (stage === "wasm-budget") {
      args = ["wasm-budget", "--json"];
    } else {
      args = [stage];
    }
    console.error(`[bench] running just ${args.join(" ")} ...`);
    const result = runStage(stage, "just", args, env);
    console.error(`[bench] ${stage}: ${result.status} in ${result.seconds.toFixed(2)}s`);
    results.push(result);
    if (result.status !== "passed") break;
  }

  const totalSeconds = Number(((performance.now() - started) / 1000).toFixed(2));
  const report = {
    schemaVersion: 1,
    timestamp: new Date().toISOString(),
    label: flags.label,
    revision: gitRev(sourceRoot),
    sourceRoot,
    verifyProfile: flags.profile,
    toolchain,
    host: {
      cpus: os.cpus().length,
      memGiB: Math.round(os.totalmem() / (1024 ** 3)),
      loadAvg1m: Number(os.loadavg()[0].toFixed(2)),
    },
    targetKiBBefore,
    targetKiBAfter: dirSizeKiB(targetDir),
    status: results.every((r) => r.status === "passed") && results.length === selected.length ? "passed" : "failed",
    totalSeconds,
    stages: results,
  };

  if (flags.out) {
    fs.mkdirSync(path.dirname(flags.out), { recursive: true });
    fs.writeFileSync(flags.out, JSON.stringify(report, null, 2) + "\n");
  }
  if (flags.json) {
    console.log(JSON.stringify(report, null, 2));
  } else {
    console.log(formatMarkdown(report));
  }
  if (report.status !== "passed") process.exitCode = 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (error) {
    console.error(`bench-pipeline: ${error.message}`);
    process.exitCode = 1;
  }
}
