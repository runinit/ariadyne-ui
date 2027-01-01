// Exercise the real manifest verifier with synthetic bundles. Never launch dx or Chromium.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { computeAppInputDigest, computeSiteInputDigests, manifestInputs, publicBundleDigest, SCHEMA_VERSION } from "../../build-provenance.mjs";
import { runVerify } from "../../verify-run.mjs";

const all = ["build-root", "smoke-root", "test-docs", "perf-docs", "build-gallery", "perf-release",
  "build-hydration", "smoke-hydration", "build-pages", "smoke-pages"];

function write(name, data = "content") {
  fs.mkdirSync(path.dirname(name), { recursive: true });
  fs.writeFileSync(name, data);
}

function publish(root, bundle, toolchain) {
  const { app, basePath, kind, profile, publicDir, manifestPath } = bundle;
  const manifest = {
    schemaVersion: SCHEMA_VERSION, app, kind, profile, basePath, toolchain,
    worktree: { sourceRoot: fs.realpathSync(root) }, wasmOptApplied: false,
  };
  function wasm(prefix, data) {
    const name = `${prefix}assets/app.wasm`;
    const base = basePath + (prefix ? "/embed" : "");
    const tag = base ? `<meta name="DIOXUS_ASSET_ROOT" content="${base.slice(1)}">` : "";
    write(path.join(publicDir, prefix, "index.html"), `<head>${tag}</head>`);
    write(path.join(publicDir, name), data);
    return { path: name, sha256: createHash("sha256").update(data).digest("hex"), bytes: data.length, gzip9Bytes: null };
  }
  if (kind === "site") {
    manifest.inputs = computeSiteInputDigests(root, bundle);
    manifest.hostWasm = wasm("", "docs");
    manifest.embedWasm = wasm("embed/", "docs-embed");
  } else {
    manifest.inputs = manifestInputs(computeAppInputDigest(root, app, bundle));
    manifest.wasm = { ...wasm("", app), rawBytes: app.length, ozBytes: null, ozGzip9Bytes: null };
  }
  manifest.publicSha256 = publicBundleDigest(publicDir);
  write(manifestPath, JSON.stringify(manifest));
}

function setup(t) {
  const repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), "resume-"));
  t.after(() => fs.rmSync(repoRoot, { recursive: true, force: true }));
  const file = (name) => path.join(repoRoot, name);
  for (const name of [
    "Cargo.toml", "Cargo.lock", "crates/ariadyne-ui/Cargo.toml", "crates/ariadyne-ui/src/lib.rs",
    "docs/inventory.json", "apps/docs-embed/src/config.rs", "apps/docs-embed/src/routing.rs",
    ...["docs", "docs-embed", "gallery", "dev-specimen"].map((app) => `apps/${app}/Cargo.toml`),
    "tools/package-lock.json", "tools/order_embed_css.py", "tools/dev-specimen.mjs", "tools/build-provenance.mjs",
    "tools/verify-run.mjs", "tools/docs-build.mjs", "tools/perf/test/ssr_hydration.test.mjs",
    "tools/perf/test/consumer_11a.test.mjs",
    "tools/perf/test/resources.test.mjs", "tools/perf/test/phase92_corrections.test.mjs",
    "tools/perf/test/systematic_parity.test.mjs",
    "tools/perf/test/g.gallery.mjs", "tools/perf/test/embed_layout_shift.test.mjs", "tools/smoke/helpers.mjs",
  ]) write(file(name));
  write(file("tools/docs-smoke.mjs"), 'import "./smoke/helpers.mjs";');
  write(file("tools/perf/test/a.test.mjs"), `const fixture = 'import "./synthetic.mjs";';`);
  const log = [], calls = [], outputs = {};
  const options = {
    repoRoot, log: (line) => log.push(line),
    toolchain: { rustc: "rustc 1", dx: "dx 1", node: "node 1", wasmOpt: null },
    env: { GITHUB_TOKEN: "github-test-secret", API_SECRET: "another-secret" },
  };
  function run(patch = {}, results = {}) {
    calls.length = log.length = 0;
    const settings = { ...options, ...patch };
    runVerify(settings, ({ stage, command, env, bundle }) => {
      calls.push(stage);
      if (stage.startsWith("build-")) {
        outputs[stage] = bundle;
        publish(repoRoot, bundle, settings.toolchain);
      } else if (["test-docs", "perf-docs", "perf-release"].includes(stage)) {
        assert.equal(env.DOCS_REQUIRED, "1");
        assert.equal(env.DOCS_ALLOWED_PROFILES, settings.profile ?? "release");
        const gallery = stage === "perf-release";
        assert.equal(env.DOCS_PUBLIC_DIR, gallery ? undefined : outputs["build-root"].publicDir);
        assert.equal(env.GALLERY_PUBLIC_DIR, gallery ? outputs["build-gallery"].publicDir : undefined);
        const functional = os.availableParallelism() >= 16 ? 3 : 2;
        const workers = stage === "test-docs" ? functional : gallery ? 2 : 1;
        assert.ok(command.includes(`--test-concurrency=${workers}`));
        assert.deepEqual(command.filter((arg) => arg.endsWith(".mjs")), gallery
          ? ["tools/perf/test/g.gallery.mjs"]
          : stage === "test-docs"
            ? ["tools/perf/test/phase92_corrections.test.mjs", "tools/perf/test/resources.test.mjs",
              "tools/perf/test/systematic_parity.test.mjs"]
            : ["tools/perf/test/a.test.mjs", "tools/perf/test/embed_layout_shift.test.mjs"]);
      } else if (stage === "smoke-hydration") {
        assert.equal(env.HYDRATION_REQUIRED, "1");
        assert.equal(env.HYDRATION_PUBLIC_DIR, outputs["build-hydration"].publicDir);
        assert.ok(command.includes("tools/perf/test/ssr_hydration.test.mjs"));
      }
      return typeof results[stage] === "function" ? results[stage]() : results[stage] ?? { skipped: 0 };
    });
    return [...calls];
  }
  const stateFile = file("target/bundles/verify/release/state.json");
  const state = () => JSON.parse(fs.readFileSync(stateFile, "utf8"));
  return { run, file, state, stateFile, log, outputs, options };
}

test("stop after root smoke, resume remaining stages and persist no secrets", (t) => {
  const { run, state, log } = setup(t);
  assert.deepEqual(run({ stopAfter: "smoke-root" }), ["build-root", "smoke-root"]);
  assert.deepEqual(run(), all.slice(2));
  assert.equal(log.filter((line) => line.startsWith("[REUSED]")).length, 2);
  assert.deepEqual(run(), []);
  assert.doesNotMatch(JSON.stringify([state(), log]), /GITHUB_TOKEN|API_SECRET|github-test-secret|another-secret/);
  for (const record of Object.values(state().stages)) {
    assert.equal(record.skipped, 0);
    assert.equal(record.status, "passed");
    assert.ok(Object.keys(record.artifactHashes).length);
    assert.ok(Object.keys(record.requiredEnv).every((key) =>
      ["BASE_PATH", "DOCS_REQUIRED", "DOCS_ALLOWED_PROFILES", "HYDRATION_REQUIRED"].includes(key)));
  }
  assert.deepEqual(state().stages["perf-release"].features, { gallery: null });
});

test("only stages using changed test definitions rerun, including imported helpers", (t) => {
  const { run, file, log } = setup(t);
  run();
  write(file("tools/perf/test/a.test.mjs"), "v2");
  assert.deepEqual(run(), ["perf-docs"]);
  write(file("tools/perf/test/systematic_parity.test.mjs"), "v2");
  assert.deepEqual(run(), ["test-docs"]);
  write(file("tools/perf/test/resources.test.mjs"), "v2");
  assert.deepEqual(run(), ["test-docs"]);
  write(file("tools/perf/test/embed_layout_shift.test.mjs"), "v2");
  assert.deepEqual(run(), ["perf-docs"]);
  write(file("tools/perf/test/menu-viewport.mjs"), "v1");
  write(file("tools/perf/test/phase92_corrections.test.mjs"), 'import "./menu-viewport.mjs";');
  assert.deepEqual(run(), ["test-docs"]);
  write(file("tools/perf/test/g.gallery.mjs"), 'import "./menu-viewport.mjs";');
  assert.deepEqual(run(), ["perf-release"]);
  assert.ok(log.includes("[RERUN] perf-release — testDefinitionsSha256 changed"));
  write(file("tools/perf/test/menu-viewport.mjs"), "v2");
  assert.deepEqual(run(), ["test-docs", "perf-release"]);
  write(file("tools/perf/test/ssr_hydration.test.mjs"), "v2");
  assert.deepEqual(run(), ["smoke-hydration"]);
  write(file("tools/smoke/helpers.mjs"), "v2");
  assert.deepEqual(run(), ["smoke-root", "smoke-pages"]);
});

test("a docs suite cannot mask a missing gallery test group", (t) => {
  const { run, file } = setup(t);
  fs.unlinkSync(file("tools/perf/test/g.gallery.mjs"));
  assert.throws(() => run(), /No test suites for perf-release/);
});

test("changing gallery assets or docs sources reruns dependent builds and consumers", (t) => {
  const { run, file } = setup(t);
  run();
  write(file("apps/gallery/assets/a.css"));
  assert.deepEqual(run(), ["build-gallery", "perf-release", "build-hydration", "smoke-hydration"]);
  write(file("apps/docs/src/main.rs"));
  assert.deepEqual(run(), ["build-root", "smoke-root", "test-docs", "perf-docs", "build-pages", "smoke-pages"]);
});

test("profile, features and each tool version participate in fingerprints", (t) => {
  const { run, options } = setup(t);
  assert.deepEqual(run(), all);
  options.features = ["primitives"];
  assert.deepEqual(run(), all);
  for (const key of ["dx", "rustc", "node", "wasmOpt", "wasmOptSha256"]) {
    options.toolchain[key] = key + " 2";
    assert.deepEqual(run(), all);
    assert.deepEqual(run(), []);
  }
  assert.deepEqual(run({ profile: "release-fast", stateFile: path.join(options.repoRoot, "custom.json") }), all);
});

test("a different Pages base path only affects Pages", (t) => {
  const { run } = setup(t);
  run();
  assert.deepEqual(run({ basePath: "preview/" }), ["build-pages", "smoke-pages"]);
  assert.deepEqual(run({ basePath: "/preview" }), []);
});

test("partial state and invalid success records cannot authorize reuse", (t) => {
  const { run, state, stateFile } = setup(t);
  for (const data of ["{", "{}", "null", '{"schemaVersion":1,"stages":[]}']) {
    write(stateFile, data);
    assert.deepEqual(run(), all);
  }
  for (const patch of [{ worktree: "wrong" }, { status: "failed" }, { skipped: 1 }, { skipped: null },
    { artifactHashes: {} }, { command: [] }, { testDefinitionsSha256: null }]) {
    const saved = state();
    Object.assign(saved.stages["smoke-root"], patch);
    write(stateFile, JSON.stringify(saved));
    assert.deepEqual(run(), ["smoke-root"]);
  }
});

test("missing or corrupt artifacts cause rebuilds, changed public assets invalidate smoke", (t) => {
  const { run, outputs } = setup(t);
  run();
  const gallery = outputs["build-gallery"];
  fs.unlinkSync(path.join(gallery.publicDir, "assets/app.wasm"));
  assert.deepEqual(run(), ["build-gallery"]);
  write(path.join(outputs["build-pages"].publicDir, "assets/app.wasm"), "oops");
  assert.deepEqual(run(), ["build-pages"]);
  write(path.join(outputs["build-hydration"].publicDir, "index.html"), "modified");
  assert.deepEqual(run(), ["build-hydration"]);
  fs.unlinkSync(outputs["build-root"].manifestPath);
  assert.deepEqual(run(), ["build-root"]);
});

test("skips and failures during execution fail closed and are retried", (t) => {
  const { run, state } = setup(t);
  assert.throws(() => run({}, { "perf-docs": { skipped: 1 } }), /skipped=1/);
  assert.equal(state().stages["perf-docs"].status, "failed");
  assert.deepEqual(Object.keys(state().stages), all.slice(0, 4));
  assert.throws(() => run({}, { "perf-release": { status: "failed", skipped: 0 } }), /failed/);
  assert.throws(() => run({}, { "perf-release": {} }), /skipped/);
  assert.throws(() => run({}, { "smoke-hydration": { skipped: 1 } }), /skipped=1/);
  assert.equal(state().stages["smoke-hydration"].status, "failed");
  assert.deepEqual(run(), ["smoke-hydration", "build-pages", "smoke-pages"]);
});

test("fresh and no-resume ignore all previous records", (t) => {
  const { run } = setup(t);
  run();
  assert.deepEqual(run({ fresh: true }), all);
  assert.deepEqual(run({ resume: false }), all);
});

test("late changes cannot pass against an earlier root smoke", (t) => {
  const { run, outputs, file } = setup(t);
  assert.throws(() => run({}, { "smoke-pages"() {
    write(path.join(outputs["build-root"].publicDir, "index.html"), "changed");
    return { skipped: 0 };
  } }), /Public bundle SHA-256 mismatch/);
  assert.throws(() => run({ fresh: true }, { "smoke-pages"() {
    write(file("tools/perf/test/new.test.mjs"));
    return { skipped: 0 };
  } }), /test list changed/);
});

test("reject development profiles and invalid controls before executing any stage", (t) => {
  const { run, stateFile, file } = setup(t);
  for (const profile of ["dev-web", "debug", ""]) assert.throws(() => run({ profile }), /profile/);
  assert.throws(() => run({ stopAfter: "unknown" }), /stage/);
  assert.throws(() => run({ stateFile: file("public/state.json") }), /public/);
  assert.ok(!fs.existsSync(stateFile));
});
