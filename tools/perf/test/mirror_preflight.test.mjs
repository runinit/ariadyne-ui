// Isolated disposable-fixture regression tests for mirror npm isolation, preflight, and smoke expansion.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { decodeSafePathname, resolveChromiumPath, resolveStaticFile } from "../../browser.mjs";
import {
  checkBrowserPrereqs, checkBuildTools, ensureToolsDeps, runPreflight, toolsLockDigest,
} from "../../preflight.mjs";
import { planSmokeCommands } from "../../smoke-run.mjs";

const realRepoRoot = fileURLToPath(new URL("../../../", import.meta.url));
const realMirrorScript = path.join(realRepoRoot, "tools/mirror.sh");

function write(file, content = "") {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
}

function makeFakePkg(nmDir, name) {
  write(path.join(nmDir, name, "package.json"), JSON.stringify({ name, version: "1.0.0" }));
}

function makeCheckout(t, { withPackages = true, lockVersion = "1" } = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-preflight-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  write(path.join(root, "tools/package.json"), JSON.stringify({ name: "tools", devDependencies: {} }));
  write(path.join(root, "tools/package-lock.json"), JSON.stringify({ lockfileVersion: 3, version: lockVersion }));
  fs.copyFileSync(realMirrorScript, path.join(root, "tools/mirror.sh"));
  fs.chmodSync(path.join(root, "tools/mirror.sh"), 0o755);
  if (withPackages) {
    const nm = path.join(root, "tools/node_modules");
    makeFakePkg(nm, "playwright-core");
    makeFakePkg(nm, "axe-core");
    write(path.join(nm, "sentinel.txt"), "keep-source-safe");
  }
  return root;
}

function makeFakeBin(dir, name, body = "#!/bin/sh\nexit 0\n", executable = true) {
  const file = path.join(dir, name);
  write(file, body);
  fs.chmodSync(file, executable ? 0o755 : 0o644);
  return file;
}

test("Code tab checks keep identical sources, replace changed routes and reject failed exports", (t) => {
  const root = makeCheckout(t);
  const script = "tools/check-displayed-snippets.sh";
  fs.copyFileSync(path.join(realRepoRoot, script), path.join(root, script));
  for (const file of ["Cargo.toml", "Cargo.lock", "apps/docs-embed/Cargo.toml"]) write(path.join(root, file));
  makeFakeBin(root, "cargo", `#!/bin/sh
set -eu
if [ "$1" = test ]; then
  echo "mod $SNIPPET_ROUTES;" > "$SNIPPET_OUTPUT/lib.rs"
  [ "$SNIPPET_ROUTES" != broken ]
  touch "$SNIPPET_OUTPUT/$SNIPPET_ROUTES.rs"
else
  test "$1" = check
  cat target/displayed-snippets/apps/docs-embed/src/lib.rs
fi`);
  const run = (route) => execFileSync("bash", [script, route], {
    cwd: root, encoding: "utf8", env: { ...process.env, PATH: `${root}:${process.env.PATH}` },
  }).trim();
  const src = path.join(root, "target/displayed-snippets/apps/docs-embed/src");
  assert.equal(run("first"), "mod first;");
  const index = path.join(src, "lib.rs");
  fs.utimesSync(index, 100, 100);
  assert.equal(run("first"), "mod first;");
  assert.equal(fs.statSync(index).mtimeMs, 100000);
  assert.throws(() => run("broken"));
  assert.equal(fs.readFileSync(index, "utf8").trim(), "mod first;");
  assert.equal(run("second"), "mod second;");
  assert.deepEqual(fs.readdirSync(src).sort(), ["lib.rs", "second.rs"]);
});

test("mirror sync omits visual captures and unlinks legacy dependency symlinks without changing the source", (t) => {
  const source = makeCheckout(t);
  const mirrorRoot = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-mirror-root-"));
  t.after(() => fs.rmSync(mirrorRoot, { recursive: true, force: true }));
  const env = {
    ...process.env,
    ARIADYNE_MIRROR_ROOT: mirrorRoot,
    ARIADYNE_MIRROR_DISABLE_GC: "1",
    ARIADYNE_MIRROR_ROOT_ACTIVE: "",
  };
  const mirrorPath = execFileSync("bash", [path.join(source, "tools/mirror.sh"), "--path"], {
    cwd: source, env, encoding: "utf8",
  }).trim();

  write(path.join(source, "docs/inventory.json"), "inventory");
  write(path.join(source, "docs/visual-comparison/README.md"), "routes");
  const captures = ["runs/rev/page.png", "screenshots/page.png"];
  for (const name of captures) write(path.join(source, "docs/visual-comparison", name), "evidence");

  // Simulate an older mirror whose tools/node_modules was symlinked to the source checkout.
  fs.mkdirSync(path.join(mirrorPath, "tools"), { recursive: true });
  fs.symlinkSync(path.join(source, "tools/node_modules"), path.join(mirrorPath, "tools/node_modules"));
  assert.ok(fs.lstatSync(path.join(mirrorPath, "tools/node_modules")).isSymbolicLink());

  execFileSync("bash", [path.join(source, "tools/mirror.sh"), "true"], { cwd: source, env });
  assert.equal(fs.readFileSync(path.join(mirrorPath, "docs/inventory.json"), "utf8"), "inventory");
  assert.equal(fs.readFileSync(path.join(mirrorPath, "docs/visual-comparison/README.md"), "utf8"), "routes");
  for (const name of captures) {
    assert.equal(fs.existsSync(path.join(mirrorPath, "docs/visual-comparison", name)), false);
    assert.equal(fs.readFileSync(path.join(source, "docs/visual-comparison", name), "utf8"), "evidence");
  }
  assert.equal(fs.existsSync(path.join(mirrorPath, "tools/node_modules")), false);
  assert.equal(fs.readFileSync(path.join(source, "tools/node_modules/sentinel.txt"), "utf8"), "keep-source-safe");
});

test("mirror gives changed inputs fresh timestamps but leaves identical inputs untouched", (t) => {
  const source = makeCheckout(t);
  const mirrorRoot = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-sync-"));
  t.after(() => fs.rmSync(mirrorRoot, { recursive: true, force: true }));
  const sync = () => execFileSync("bash", [path.join(source, "tools/mirror.sh"), "pwd"], {
    cwd: source, encoding: "utf8",
    env: { ...process.env, ARIADYNE_MIRROR_ROOT: mirrorRoot, ARIADYNE_MIRROR_DISABLE_GC: "1",
      ARIADYNE_MIRROR_ROOT_ACTIVE: "" },
  }).trim();
  const input = path.join(source, "src/lib.rs");
  write(input, "old");
  const copy = path.join(sync(), "src/lib.rs");
  write(input, "new");
  fs.utimesSync(input, 1, 1);
  fs.utimesSync(copy, 1, 1);
  sync();
  assert.equal(fs.readFileSync(copy, "utf8"), "new");
  const changed = fs.statSync(copy).mtimeMs;
  assert.ok(changed > 1000);
  sync();
  assert.equal(fs.statSync(copy).mtimeMs, changed);
});

test("ensureToolsDeps refuses to run npm ci through a symlink and isolates mirror installs", (t) => {
  const source = makeCheckout(t);
  const mirror = makeCheckout(t, { withPackages: false });
  const fakeBinDir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-fake-npm-"));
  t.after(() => fs.rmSync(fakeBinDir, { recursive: true, force: true }));

  // Even a destructive npm ci (matching npm 12 deleting tools/node_modules/*) cannot touch source.
  const fakeNpm = makeFakeBin(fakeBinDir, "npm", `#!/usr/bin/env bash
set -euo pipefail
rm -rf tools/node_modules/*
mkdir -p tools/node_modules/playwright-core tools/node_modules/axe-core
printf '{"name":"playwright-core"}' > tools/node_modules/playwright-core/package.json
printf '{"name":"axe-core"}' > tools/node_modules/axe-core/package.json
`);

  fs.symlinkSync(path.join(source, "tools/node_modules"), path.join(mirror, "tools/node_modules"));
  assert.throws(
    () => ensureToolsDeps(mirror, { install: false, seedFrom: source }),
    /Refusing symlinked tools\/node_modules/,
  );

  // Force the npm path (no seedFrom) while symlink exists: symlink must be unlinked first.
  const installed = ensureToolsDeps(mirror, { install: true, seedFrom: "", npmBin: fakeNpm });
  assert.equal(installed.status, "installed");
  assert.ok(fs.lstatSync(path.join(mirror, "tools/node_modules")).isDirectory());
  assert.equal(fs.lstatSync(path.join(mirror, "tools/node_modules")).isSymbolicLink(), false);
  assert.equal(fs.readFileSync(path.join(source, "tools/node_modules/sentinel.txt"), "utf8"), "keep-source-safe");

  // Re-running with unchanged lockfile reuses the private mirror install.
  const reused = ensureToolsDeps(mirror, { install: true, seedFrom: "", npmBin: fakeNpm });
  assert.equal(reused.status, "reused");

  // Lockfile change invalidates the mirror install and re-installs cleanly.
  write(path.join(mirror, "tools/package-lock.json"), JSON.stringify({ lockfileVersion: 3, version: "2" }));
  assert.throws(() => ensureToolsDeps(mirror, { install: false, seedFrom: "" }), /Missing or stale/);
  const updated = ensureToolsDeps(mirror, { install: true, seedFrom: "", npmBin: fakeNpm });
  assert.equal(updated.status, "installed");
  assert.equal(updated.lockSha256, toolsLockDigest(mirror));

  // Matching source checkout seeds privately via copy without symlinking.
  const seededMirror = makeCheckout(t, { withPackages: false });
  const seeded = ensureToolsDeps(seededMirror, { install: true, seedFrom: source });
  assert.equal(seeded.status, "seeded");
  assert.equal(fs.lstatSync(path.join(seededMirror, "tools/node_modules")).isSymbolicLink(), false);
  fs.rmSync(path.join(seededMirror, "tools/node_modules/sentinel.txt"));
  assert.equal(fs.readFileSync(path.join(source, "tools/node_modules/sentinel.txt"), "utf8"), "keep-source-safe");
});

test("preflight rejects invalid CHROMIUM overrides, missing packages, and missing build tools", (t) => {
  const repo = makeCheckout(t);
  const binDir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-bin-"));
  t.after(() => fs.rmSync(binDir, { recursive: true, force: true }));
  const execChrome = makeFakeBin(binDir, "chromium");
  const nonExecChrome = makeFakeBin(binDir, "chrome-noexec", "#!/bin/sh\n", false);
  for (const tool of ["cargo", "rustc", "dx", "python3"]) makeFakeBin(binDir, tool);

  // Valid explicit CHROMIUM + build tools pass.
  const ok = runPreflight({
    repoRoot: repo,
    browser: true,
    build: true,
    install: false,
    seedFrom: "",
    env: { PATH: binDir, CHROMIUM: execChrome },
  });
  assert.equal(ok.browser.chromium, execChrome);
  assert.equal(ok.buildTools.dx, path.join(binDir, "dx"));

  // Missing, whitespace, directory, and non-executable CHROMIUM overrides all fail closed.
  for (const bad of [path.join(binDir, "missing-chrome"), "   ", binDir, nonExecChrome]) {
    assert.throws(() => resolveChromiumPath({ PATH: binDir, CHROMIUM: bad }));
    assert.throws(() => checkBrowserPrereqs(repo, { PATH: binDir, CHROMIUM: bad }));
  }

  // PATH fallback finds chromium without requiring `which` on PATH.
  assert.equal(resolveChromiumPath({ PATH: binDir }), execChrome);
  assert.equal(checkBrowserPrereqs(repo, { PATH: binDir }).chromium, execChrome);

  // Empty PATH with no Chromium fails.
  assert.throws(() => resolveChromiumPath({ PATH: "" }), /No Chromium\/Chrome/);
  assert.throws(() => checkBrowserPrereqs(repo, { PATH: "" }), /No Chromium\/Chrome/);

  // Missing required npm package fails closed.
  fs.rmSync(path.join(repo, "tools/node_modules/axe-core"), { recursive: true, force: true });
  assert.throws(
    () => runPreflight({ repoRoot: repo, browser: true, install: false, seedFrom: "", env: { PATH: binDir, CHROMIUM: execChrome } }),
    /Missing or stale/,
  );

  // Missing build tool fails closed before compilation.
  fs.rmSync(path.join(binDir, "dx"));
  assert.throws(() => checkBuildTools({ PATH: binDir }), /Required executable 'dx'/);
});

test("smoke selector expansion covers bulk-action-bar affected consumers without duplicates", () => {
  const bulkPlan = planSmokeCommands(["bulk-action-bar"], realRepoRoot);
  assert.deepEqual(
    bulkPlan.map((entry) => [entry.suite, entry.names]),
    [
      ["surfaces_priority", ["Table responds to Density::Compact while preserving touch-safe mobile targets"]],
      ["reference_workflows", ["dashboard bulk actions retain filtered picks and apply to the intended service IDs"]],
      ["resources", null],
    ],
  );

  // Overlapping selectors deduplicate per-suite test names and whole-suite requests.
  const combined = planSmokeCommands(["bulk-action-bar", "table", "workflows"], realRepoRoot);
  assert.deepEqual(
    combined.map((entry) => [entry.suite, entry.names]),
    [
      ["surfaces_priority", ["Table responds to Density::Compact while preserving touch-safe mobile targets"]],
      ["reference_workflows", null],
      ["resources", null],
    ],
  );

  const checkboxPlan = planSmokeCommands(["checkbox"], realRepoRoot);
  assert.deepEqual(
    checkboxPlan.map((entry) => [entry.suite, entry.names]),
    [
      ["surfaces_priority", ["Table responds to Density::Compact while preserving touch-safe mobile targets"]],
      ["reference_workflows", ["dashboard bulk actions retain filtered picks and apply to the intended service IDs"]],
    ],
  );
});

test("static file resolver blocks traversal, malformed encoding, and directory EISDIR reads", (t) => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-static-"));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const rootA = path.join(base, "out");
  const rootB = path.join(base, "gallery");
  write(path.join(base, "secret.txt"), "top-secret");
  write(path.join(rootA, "js/upstream.js"), "console.log(1);");
  write(path.join(rootB, "index.html"), "<!doctype html>");

  // Malformed percent-encoding and NUL bytes return null (HTTP 400).
  assert.equal(decodeSafePathname("/%E0%A4%A"), null);
  assert.equal(decodeSafePathname("/foo%00.js"), null);
  assert.equal(decodeSafePathname("not-a-path"), null);
  assert.equal(decodeSafePathname("/upstream?only=button&mode=dark"), "/upstream");
  assert.equal(decodeSafePathname("/%2e%2e/secret.txt"), "/../secret.txt");

  // Traversal attempts fail closed with 403 across all roots.
  assert.deepEqual(resolveStaticFile([rootA, rootB], "/../secret.txt"), { status: 403, file: null });
  assert.deepEqual(resolveStaticFile([rootA, rootB], "/js/../../secret.txt"), { status: 403, file: null });

  // Directories never match as files (prevents createReadStream EISDIR crashes).
  assert.deepEqual(resolveStaticFile([rootA, rootB], "/js"), { status: 404, file: null });

  // Valid files resolve in root priority order and map / -> index.html.
  assert.deepEqual(resolveStaticFile([rootA, rootB], "/js/upstream.js"), {
    status: 200,
    file: path.join(rootA, "js/upstream.js"),
  });
  assert.deepEqual(resolveStaticFile([rootA, rootB], "/"), {
    status: 200,
    file: path.join(rootB, "index.html"),
  });
});

test("CSS bundling preserves reduced-motion rules with component-specific behavior", () => {
  execFileSync("python3", ["-B", "-c", `
import pathlib, tempfile
from tools import css

with tempfile.TemporaryDirectory() as tmp:
    for stem in ("dropdown-menu", "calendar", "multi-select"):
        path = pathlib.Path(tmp) / (stem + ".css")
        original = (css.STYLES / path.name).read_text()
        path.write_text(original)
        assert css.sidecar_css(path).count("prefers-reduced-motion") == original.count("prefers-reduced-motion") - 1, stem
        changed = original.replace("animation-duration:", "animation-delay:")
        path.write_text(changed)
        assert css.sidecar_css(path) == changed, stem
`], { cwd: realRepoRoot });
});

test("check_inline_size_containers inspects rules nested inside @scope", (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-css-scope-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const cssScript = path.join(realRepoRoot, "tools/css.py");

  const runCheck = (cssText) => {
    fs.writeFileSync(path.join(dir, "sample.css"), cssText);
    return execFileSync(
      "python3",
      [
        "-B",
        "-c",
        `import importlib.util, sys
spec = importlib.util.spec_from_file_location("css_tool", sys.argv[1])
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
mod.check_inline_size_containers(sys.argv[2])`,
        cssScript,
        dir,
      ],
      { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
    );
  };

  assert.throws(
    () => runCheck("@scope (.x) { .v-bad { container-type: inline-size; } }"),
    (err) => err.status !== 0 && String(err.stderr).includes(".v-bad"),
  );
  runCheck("@scope (.x) { .v-ok { container-type: inline-size; width: 100%; } }");
});

test("CSS bundler keeps media order and scope boundaries", () => {
  execFileSync("python3", ["-B", "-c", `
from css import BASE_SCOPE, DARK_SCOPE, scope_dark_selectors
dark = '[data-mode="dark"] .dark {color:white}'
media = '@media(max-width:480px) { .small {color:blue} }'
css = scope_dark_selectors('.first {color:red}' + media + '.last {color:green}' + dark)
assert css.count(BASE_SCOPE) == 1 and css.count(DARK_SCOPE) == 1
assert css.index(BASE_SCOPE) < css.index('.first') < css.index(media) < css.index('.last') < css.index(DARK_SCOPE)
mixed = scope_dark_selectors('@media print { .base {} ' + dark + ' html {} }')
assert mixed.index('@media') < mixed.index(BASE_SCOPE) < mixed.index(DARK_SCOPE) < mixed.index('html')
assert mixed.endswith('html {} }')
`], { cwd: path.join(realRepoRoot, "tools") });
});

test("ensureToolsDeps auto-seeds linked git worktrees from the primary checkout when seedFrom is undefined", (t) => {
  const primary = makeCheckout(t, { withPackages: true });
  const parent = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-wt-parent-"));
  const worktree = path.join(parent, "linked");
  t.after(() => fs.rmSync(parent, { recursive: true, force: true }));

  const cleanEnv = { ...process.env };
  for (const key of ["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_INDEX_FILE", "GIT_OBJECT_DIRECTORY"]) {
    delete cleanEnv[key];
  }
  const git = (cwd, args) => execFileSync("git", ["-C", cwd, ...args], { env: cleanEnv, stdio: ["ignore", "pipe", "pipe"] });
  git(primary, ["init"]);
  git(primary, ["config", "user.email", "test@example.com"]);
  git(primary, ["config", "user.name", "Test User"]);
  git(primary, ["add", "tools/package.json", "tools/package-lock.json", "tools/mirror.sh"]);
  git(primary, ["commit", "-m", "init"]);
  git(primary, ["worktree", "add", "-b", "wt-test", worktree]);

  // A surrounding mirror exports its own seed, which bypasses worktree discovery.
  const mirrorSeed = process.env.ARIADYNE_SOURCE_ROOT;
  if (mirrorSeed !== undefined) {
    delete process.env.ARIADYNE_SOURCE_ROOT;
    t.after(() => { process.env.ARIADYNE_SOURCE_ROOT = mirrorSeed; });
  }
  const seeded = ensureToolsDeps(worktree);
  assert.equal(seeded.status, "seeded");
  const wtNm = path.join(worktree, "tools/node_modules");
  assert.ok(fs.lstatSync(wtNm).isDirectory());
  assert.equal(fs.lstatSync(wtNm).isSymbolicLink(), false);
  fs.rmSync(path.join(wtNm, "sentinel.txt"));
  assert.equal(fs.readFileSync(path.join(primary, "tools/node_modules/sentinel.txt"), "utf8"), "keep-source-safe");
});

test("snippet checks share a job budget after export and propagate failures from either branch", (t) => {
  const root = makeCheckout(t);
  const script = "tools/check-displayed-snippets.sh";
  fs.copyFileSync(path.join(realRepoRoot, script), path.join(root, script));
  for (const file of ["Cargo.toml", "Cargo.lock", "apps/docs-embed/Cargo.toml"]) write(path.join(root, file));
  makeFakeBin(root, "cargo", `#!/bin/bash
set -eu
if [[ "$*" == *tests::displayed::export* ]]; then
  echo export >> trace
  [[ "$FAIL" != export ]] || exit 17
  touch "$SNIPPET_OUTPUT/lib.rs"
  exit 0
fi
echo "$1-start:$CARGO_BUILD_JOBS" >> trace
if [[ "$PARALLEL" == yes ]]; then
  for i in {1..200}; do
    [[ -f check && -f test ]] && break
    touch "$1"
    sleep .01
  done
  [[ -f check && -f test ]] || exit 18
fi
echo "$1-end" >> trace
[[ "$FAIL" != "$1" ]]
`);
  const run = (fail = "", parallel = true) => {
    for (const file of ["check", "test", "trace"]) fs.rmSync(path.join(root, file), { force: true });
    const env = { ...process.env, PATH: `${root}:${process.env.PATH}`, FAIL: fail,
      PARALLEL: parallel ? "yes" : "no", CARGO_BUILD_JOBS: parallel ? "3" : "1" };
    const invoke = () => execFileSync("bash", [script, "--with-tier-snippets"], { cwd: root, env, stdio: "pipe" });
    if (fail) assert.throws(invoke);
    else invoke();
    return fs.readFileSync(path.join(root, "trace"), "utf8").trim().split("\n");
  };
  const events = run();
  assert.equal(events[0], "export");
  const scriptText = fs.readFileSync(path.join(realRepoRoot, script), "utf8");
  const tierLoopMatch = scriptText.match(/for tier in ([^;]+); do/);
  assert.ok(tierLoopMatch, "check-displayed-snippets.sh must declare its tier loop");
  const expectedSnippetRuns = tierLoopMatch[1].trim().split(/\s+/).length + 1;
  assert.equal(events.filter(line => line === "test-start:2").length, expectedSnippetRuns);
  assert.ok(events.includes("check-start:1"));
  for (const failure of ["test", "check"]) {
    const trace = run(failure);
    assert.ok(trace.includes("check-end") && trace.includes("test-end"));
  }
  assert.deepEqual(run("export"), ["export"]);
  assert.deepEqual(run("", false).slice(-3), ["test-end", "check-start:1", "check-end"]);
});

function parseCiTierLoop(ciYmlText, stepName) {
  const escaped = stepName.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const match = ciYmlText.match(new RegExp(`- name: ${escaped}[\\s\\S]*?for tier in ([^;]+); do`));
  assert.ok(match, `ci.yml missing tier loop for step "${stepName}"`);
  return match[1].trim().split(/\s+/);
}

function assertTierListsAligned({ justfileText, ciYmlText, snippetsShText, cssPyText }) {
  const justMatch = justfileText.match(/^\s*tiers=\(([^)]+)\)/m);
  assert.ok(justMatch, "justfile missing tiers=(...)");
  const justTiers = justMatch[1].trim().split(/\s+/);

  const ciNative = parseCiTierLoop(ciYmlText, "Clippy across native feature tiers");
  const ciWasm = parseCiTierLoop(ciYmlText, "Clippy across wasm32 feature tiers");
  assert.deepEqual(ciNative, justTiers, "ci.yml native Clippy tiers diverged from justfile");
  assert.deepEqual(ciWasm, justTiers, "ci.yml wasm32 Clippy tiers diverged from justfile");

  const shMatch = snippetsShText.match(/for tier in ([^;]+); do/);
  assert.ok(shMatch, "check-displayed-snippets.sh missing tier loop");
  const shTiers = shMatch[1].trim().split(/\s+/);
  const ciSnippets = parseCiTierLoop(ciYmlText, "Compile-check RSX doc snippets");
  assert.deepEqual(ciSnippets, shTiers, "ci.yml doc_snippets tiers diverged from check-displayed-snippets.sh");
  for (const tier of shTiers) {
    assert.ok(justTiers.includes(tier), `snippet tier "${tier}" missing from justfile tiers`);
  }

  const cssBlock = cssPyText.match(/^TIER_STEMS = \{\n([\s\S]*?)^\}/m);
  assert.ok(cssBlock, "tools/css.py missing TIER_STEMS block");
  const cssTiers = [...cssBlock[1].matchAll(/^\s*"([\w-]+)":/gm)].map((m) => m[1]);
  assert.deepEqual(
    cssTiers,
    justTiers.filter((t) => t !== "core"),
    "tools/css.py TIER_STEMS keys diverged from justfile tiers (excluding core)",
  );
}

test("feature tier lists stay aligned across justfile, CI, snippet checks, and css.py", () => {
  const fixture = {
    justfileText: fs.readFileSync(path.join(realRepoRoot, "justfile"), "utf8"),
    ciYmlText: fs.readFileSync(path.join(realRepoRoot, ".github/workflows/ci.yml"), "utf8"),
    snippetsShText: fs.readFileSync(path.join(realRepoRoot, "tools/check-displayed-snippets.sh"), "utf8"),
    cssPyText: fs.readFileSync(path.join(realRepoRoot, "tools/css.py"), "utf8"),
  };
  assertTierListsAligned(fixture);

  assert.throws(() => assertTierListsAligned({
    ...fixture,
    ciYmlText: fixture.ciYmlText.replace(
      /(- name: Clippy across native feature tiers[\s\S]*?for tier in [^\n;]*?) workflow-editor(; do)/,
      "$1$2",
    ),
  }), /native Clippy tiers/);

  assert.throws(() => assertTierListsAligned({
    ...fixture,
    ciYmlText: fixture.ciYmlText.replace(
      /(- name: Clippy across wasm32 feature tiers[\s\S]*?for tier in [^\n;]*?) grid([^\n;]*?; do)/,
      "$1$2",
    ),
  }), /wasm32 Clippy tiers/);

  assert.throws(() => assertTierListsAligned({
    ...fixture,
    ciYmlText: fixture.ciYmlText.replace(
      /(- name: Compile-check RSX doc snippets[\s\S]*?for tier in [^\n;]*?) workflow-editor(; do)/,
      "$1$2",
    ),
  }), /doc_snippets tiers/);

  assert.throws(() => assertTierListsAligned({
    ...fixture,
    cssPyText: fixture.cssPyText.replace(/^\s*"workflow-editor":.*\n/m, ""),
  }), /TIER_STEMS keys/);
});

function extractNodeCommands(block, label) {
  const syntaxCheck = "git ls-files -z 'tools/*.mjs' 'tools/**/*.mjs' | sort -zu | xargs -0 -n1 node --check";
  assert.ok(block.includes(syntaxCheck), `${label} missing Node syntax check line`);
  const cmds = block
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.startsWith("node "));
  assert.ok(cmds.length > 0, `${label} missing node commands`);
  return cmds;
}

function assertCheckToolsCiParity({ justfileText, ciYmlText }) {
  const justMatch = justfileText.match(/^check-tools:\n((?:(?:    .*|\s*)\n)*)/m);
  assert.ok(justMatch, "justfile missing check-tools recipe");
  const ciMatch = ciYmlText.match(
    /- name: Check tool syntax and bundle provenance\n[\s\S]*?run: \|\n((?:          .*\n)+)/,
  );
  assert.ok(ciMatch, "ci.yml missing Check tool syntax and bundle provenance step");
  const justNodeCmds = extractNodeCommands(justMatch[1], "justfile check-tools");
  const ciNodeCmds = extractNodeCommands(ciMatch[1], "ci.yml lint-and-static");
  assert.deepEqual(
    ciNodeCmds,
    justNodeCmds,
    "ci.yml lint-and-static Node checks diverged from justfile check-tools",
  );
}

test("check-tools Node checks stay aligned with CI lint-and-static", () => {
  const fixture = {
    justfileText: fs.readFileSync(path.join(realRepoRoot, "justfile"), "utf8"),
    ciYmlText: fs.readFileSync(path.join(realRepoRoot, ".github/workflows/ci.yml"), "utf8"),
  };
  assertCheckToolsCiParity(fixture);

  assert.throws(
    () =>
      assertCheckToolsCiParity({
        ...fixture,
        ciYmlText: fixture.ciYmlText.replace("          node tools/check-conventions.mjs\n", ""),
      }),
    /ci\.yml lint-and-static Node checks diverged/,
  );
});
