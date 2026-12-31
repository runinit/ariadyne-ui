#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { repoRoot, runScenarios, smokeOptions, usageError, verifiedBundle } from "./docs-smoke.mjs";

// Only docs-backed suites belong here.
export const suites = {
  overlay_regressions: [
    [["overlay", "overlays"]],
    [["composition", "select"], "Composition Variant: End stays above the scroll arrow at 1280x578"],
    [["composition", "select"], "Composition Variant: End stays above the scroll arrow at 390x620"],
    [["select"], "Bug #2: host-variant-select opens on first touch tap after mouse open + Escape"],
    [["select", "popover"], "closing host-variant-select top-layer wrapper does not swallow touch tap on Stage background"],
    [["popover"], "Bug #1: host-background-picker does not shift scrollY and restores focus on Escape"],
    [["dropdown-menu"], "Bug #3: sort-notes dropdown stays open without ghost-click selection on touch tap at collision height"],
    [["dropdown-menu"], "dropdown-menu outside click releases pointer shield promptly so trigger reopens on first click"],
    [["dropdown-menu"], "dropdown-menu tracks transformed and scrolled trigger, fits after resize, and supports keyboard selection"],
    [["select", "dropdown-menu"], "Dark-mode Select hover pill contrasts with listbox, ignores Shift, and injects zero <style> tags"],
  ],
  surfaces_density: [
    [["button"], "cut-corner Button preserves rigid polygon face, LTR/RTL mirroring, clamping, native hit box, focus ring, touch size, and reduced motion"],
    [["button-group", "tabs"], "ButtonGroup live soft-to-square radius toggle updates .v-glide__pill and Tabs keep Notebook/Underline indicators"],
    [["bento-grid"], "BentoBuilder edits tile label, exports Rust/Dioxus RSX without React JSX, and supports mobile touch swap"],
    [["sidebar"], "Sidebar collapse/expand animates smoothly and nav flow pill tracks items without getting stuck"],
  ],
  surfaces_priority: [
    [["table", "checkbox", "bulk-action-bar"], "Table responds to Density::Compact while preserving touch-safe mobile targets"],
    [["webgl", "shape-scene", "dialog"], "WebGL2 ShapeScene yields rAF draws while modal Dialog is open and resumes on close"],
  ],
  theme_scope_hydration: [
    [["theme", "appearance"]],
    [["popover"], "nested ThemeScope updates stay isolated while retaining DOM, caret, open popover, and chart"],
  ],
  composition_smoothness: [[["composition"]]],
  reference_workflows: [
    [["workflows"]],
    [["bulk-action-bar", "checkbox"], "dashboard bulk actions retain filtered picks and apply to the intended service IDs"],
  ],
  resources: [[["resources", "search-highlight", "meter", "records-workspace", "capacity-inspector", "applied-filters", "saved-view-picker", "bulk-action-bar"]]],
  feedback: [[["feedback", "color-swatch", "color-swatch-picker", "color-field", "color-contrast", "rating"]]],
  releases: [[["releases", "activity-calendar", "annotated-text", "border-beam", "circuit-board", "code-comparison"]]],
  trading_streaming: [[["watchlist"]]],
  embed_startup: [[["embeds"]]],
};

export function planSmokeCommands(selectors, rootDir = repoRoot) {
  const commands = [];
  for (const [suite, rules] of Object.entries(suites)) {
    const matches = rules.filter(([tags]) => tags.some((tag) => selectors.includes(tag)));
    const wholeSuite = selectors.includes("all") || matches.some(([, name]) => !name);
    if (!wholeSuite && !matches.length) continue;
    const file = `tools/perf/test/${suite}.test.mjs`;
    if (!existsSync(path.join(rootDir, file))) usageError(`Missing suite: ${file}`);
    const args = ["--test", "--test-reporter=tap"];
    const names = wholeSuite ? null : [...new Set(matches.map(([, name]) => name))];
    if (names) {
      const alternatives = names.map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
      args.push(`--test-name-pattern=^(?:${alternatives.join("|")})$`);
    }
    commands.push({ suite, file, args: [...args, file], expected: names ? names.length : null, names });
  }
  return commands;
}

async function main() {
  const started = performance.now();
  const suiteTags = [...new Set(Object.values(suites).flatMap((rules) => rules.flatMap(([tags]) => tags)))];
  const rawArgs = process.argv.slice(2);
  const validateOnly = rawArgs.includes("--validate-only");
  if (validateOnly) {
    const idx = rawArgs.indexOf("--validate-only");
    process.argv.splice(idx + 2, 1);
  }
  const options = smokeOptions(suiteTags, { requireDir: !validateOnly });
  const { selected, selectors } = options;
  const commands = planSmokeCommands(selectors, repoRoot);
  if (!selected.length && !commands.length) usageError("No runnable checks.");
  if (validateOnly) process.exit(0);

  console.log(`smoke [${selectors.join(", ")}] docs-smoke: ${selected.map((s) => s.id).join(", ") || "(none)"}`);
  for (const { args } of commands) console.log("node", args.join(" "));
  if (!commands.length) console.log("node --test: (none)");
  const bundle = verifiedBundle(options);
  const env = { ...process.env, DOCS_PUBLIC_DIR: bundle.dir, DOCS_REQUIRED: "1" };
  if (options.profile) env.DOCS_ALLOWED_PROFILES = options.profile;
  try {
    if (selected.length) await runScenarios(selected, bundle);
    for (const { args, expected } of commands) {
      const result = spawnSync(process.execPath, args, {
        cwd: repoRoot, env, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"],
      });
      if (result.error) throw result.error;
      process.stdout.write(result.stdout);
      if (result.status !== 0) throw new Error(`${args.at(-1)} failed`);
      const passed = Number(result.stdout.match(/^# pass (\d+)$/m)?.[1]);
      // Node can report the test file itself as one pass when no subtests match.
      if (!/^# suites [1-9]\d*$/m.test(result.stdout) || !passed || (expected !== null && passed !== expected)) {
        usageError(`Expected ${expected ?? "at least one"} passing test in ${args.at(-1)}, got ${passed}`);
      }
      if (!/^# skipped 0$/m.test(result.stdout)) throw new Error("Skipped smoke tests");
    }
  } finally {
    console.log(`smoke elapsed: ${((performance.now() - started) / 1000).toFixed(2)} s`);
  }
}

if (path.resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  await main();
}
