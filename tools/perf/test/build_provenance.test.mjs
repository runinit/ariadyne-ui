// Synthetic checkouts only. These tests also run in Rust-free browser jobs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import {
  SCHEMA_VERSION, VALID_PROFILES, basePathSlug, bundlePaths, computeAppInputDigest,
  computeSiteInputDigests, locateManifestPath, normalizeBasePath, resolveSourceRoot,
  verifyAppBundle, verifySiteBundle, parseDepInfo, manifestInputs, publicBundleDigest,
} from "../../build-provenance.mjs";
import { parseAllowedProfiles, resolveDocsBundle, resolveGalleryBundle } from "../bundle_provenance.mjs";
import { resolveRequiredGalleryBundle } from "./gallery-fixture.mjs";

const hash = (data) => createHash("sha256").update(data).digest("hex");
const toolchain = { rustc: "rustc fixture", dx: "dx fixture", wasmOpt: null };
const shared = "crates/ariadyne-ui";
const apps = ["docs", "docs-embed", "gallery"];

function write(file, contents) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, contents);
}

function checkout(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "build-provenance-"));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  for (const name of [
    "Cargo.toml", "Cargo.lock", "docs/inventory.json", "tools/order_embed_css.py", "tools/docs-build.mjs", "tools/build-provenance.mjs",
    "apps/docs-embed/src/config.rs", "apps/docs-embed/src/examples/phase3_overlays/command.rs",
    "apps/docs-embed/src/examples/shape_studio.rs", "apps/docs-embed/src/routing.rs",
    `${shared}/Cargo.toml`, `${shared}/build.rs`, `${shared}/src/ui/button.rs`,
    `${shared}/styles/button.css`, `${shared}/assets/font.woff2`, "apps/docs/build.rs",
    ...apps.flatMap((app) => ["Cargo.toml", "Dioxus.toml", "src/x.rs", "assets/x.css"]
      .map((name) => `apps/${app}/${name}`)),
  ]) write(path.join(root, name), name);
  return root;
}

function fixture(root, { app, profile = "release", basePath = "", output = root, ...options } = {}) {
  const paths = bundlePaths(output, { kind: app ? "app" : "site", app, profile, basePath, ...options });
  const { publicDir, manifestPath } = paths;
  function wasm(prefix, data) {
    const name = `${prefix}assets/${data}.wasm`;
    const base = paths.basePath + (prefix ? "/embed" : "");
    const tag = base ? `<meta name="DIOXUS_ASSET_ROOT" content="${base.slice(1)}">` : "";
    write(path.join(publicDir, prefix, "index.html"), `<head>${tag}</head>`);
    write(path.join(publicDir, name), data);
    write(path.join(publicDir, prefix, "assets/app.css"), "body { color: red }");
    write(path.join(publicDir, prefix, "assets/app.js"), "console.log('ready')");
    return { path: name, bytes: data.length, sha256: hash(data), gzip9Bytes: null };
  }
  const manifest = {
    schemaVersion: SCHEMA_VERSION, kind: paths.kind, app: paths.app,
    profile, basePath: paths.basePath, wasmOptApplied: false,
    worktree: { sourceRoot: resolveSourceRoot(root, {}) }, toolchain,
  };
  if (app) {
    manifest.inputs = manifestInputs(computeAppInputDigest(root, app, { ...paths, ...options }));
    manifest.wasm = { ...wasm("", app), rawBytes: app.length, ozBytes: null, ozGzip9Bytes: null };
  } else {
    manifest.inputs = computeSiteInputDigests(root, paths);
    manifest.hostWasm = wasm("", "docs");
    manifest.embedWasm = wasm("embed/", "docs-embed");
  }
  manifest.publicSha256 = publicBundleDigest(publicDir);
  const save = () => write(manifestPath, JSON.stringify(manifest));
  save();
  const verify = (opts = {}) => (app ? verifyAppBundle : verifySiteBundle)(publicDir, {
    repoRoot: root, app, env: {}, ...opts,
  });
  return { ...paths, manifest, verify, save };
}

test("base paths normalize whitespace, roots, trailing slashes and slug collisions", () => {
  for (const raw of ["", "/", "  ", " /// "]) {
    assert.equal(normalizeBasePath(raw), "");
    assert.equal(basePathSlug(raw), "root");
  }
  for (const raw of ["ariadyne-ui", "/ariadyne-ui/", " ariadyne-ui/// "]) {
    assert.equal(normalizeBasePath(raw), "/ariadyne-ui");
    assert.equal(basePathSlug(raw), `bp-ariadyne-ui-${hash("/ariadyne-ui").slice(0, 8)}`);
  }
  assert.notEqual(basePathSlug("/nested/path"), basePathSlug("/nested-path"));
  assert.doesNotMatch(basePathSlug("/../../x y"), /[./ ]/);
});

test("profiles, sites and apps have isolated directories and private sibling manifests", (t) => {
  const root = checkout(t);
  assert.deepEqual(VALID_PROFILES, ["dev-web", "release-fast", "release"]);
  const dirs = new Set();
  for (const profile of VALID_PROFILES) {
    for (const basePath of ["", "/ariadyne-ui"]) {
      for (const app of [undefined, ...apps]) {
        const kind = app ? "app" : "site";
        const p = bundlePaths(root, { kind, app, profile, basePath });
        assert.equal(p.basePath, app === "gallery" ? "" : basePath);
        assert.equal(p.baseSlug, basePathSlug(p.basePath));
        assert.equal(p.rootDir, path.join(root, "target/bundles", `${kind}s`, app ?? "docs", profile, p.baseSlug));
        assert.equal(p.publicDir, path.join(p.rootDir, "public"));
        assert.equal(p.manifestPath, path.join(p.rootDir, "provenance.json"));
        assert.equal(locateManifestPath(p.publicDir), p.manifestPath);
        assert.equal(dirs.has(p.publicDir), app === "gallery" && basePath !== "");
        dirs.add(p.publicDir);
      }
    }
  }
  assert.throws(() => bundlePaths(root, { profile: "../debug" }), /profile/);
  assert.throws(() => bundlePaths(root, { kind: "app", app: "other" }), /app/);
  assert.throws(() => bundlePaths(root, { kind: "invalid" }), /kind/);
});

test("CI assembly requires two verified, matching optimized apps even with a cached site", (t) => {
  const root = checkout(t);
  for (const script of ["docs-build.mjs", "build-provenance.mjs", "browser.mjs"]) {
    fs.copyFileSync(new URL(`../../${script}`, import.meta.url), path.join(root, "tools", script));
  }
  write(path.join(root, "tools/order_embed_css.py"), "# No CSS in this fixture");
  const assemble = () => execFileSync(process.execPath, [
    "tools/docs-build.mjs", "--assemble-only", "--require-wasm-opt", "--print-path",
  ], { cwd: root, env: { PATH: process.env.PATH }, stdio: "pipe", encoding: "utf8" }).trim();
  const host = fixture(root, { app: "docs" });
  const embed = fixture(root, { app: "docs-embed", basePath: "/embed" });
  assert.throws(assemble, /wasm-opt policy changed/);
  for (const app of [host, embed]) {
    app.manifest.wasmOptApplied = true;
    app.manifest.toolchain = { ...toolchain, wasmOpt: "wasm-opt fixture" };
    const { wasm } = app.manifest;
    Object.assign(wasm, { gzip9Bytes: 10, ozBytes: wasm.bytes, ozGzip9Bytes: 8 });
    app.save();
  }
  const site = verifySiteBundle(assemble(), { repoRoot: root, env: {}, expectedToolchain: host.manifest.toolchain });
  assert.equal(site.wasmOptApplied, true);
  embed.manifest.toolchain.dx = "other dx";
  embed.save();
  assert.throws(assemble, /toolchain mismatch/);
  fs.unlinkSync(host.manifestPath);
  assert.throws(assemble, /Missing or malformed provenance/);
});

test("Pages optimization reuses only verified matching raw Wasm and optimizer", (t) => {
  const root = checkout(t);
  for (const script of ["docs-build.mjs", "build-provenance.mjs", "browser.mjs"]) {
    fs.copyFileSync(new URL(`../../${script}`, import.meta.url), path.join(root, "tools", script));
  }
  const bin = path.join(root, "bin");
  const command = (name, source) => {
    const file = path.join(bin, name);
    write(file, `#!/usr/bin/env node\n${source}`);
    fs.chmodSync(file, 0o755);
  };
  command("rustc", `console.log("rustc fixture")`);
  command("dx", `
    const fs = require("fs"), path = require("path");
    if (process.argv.includes("--version")) { console.log("dx fixture"); process.exit(); }
    const app = process.argv[process.argv.indexOf("--package") + 1];
    const dir = path.join("target/dx", app, "release/web/public");
    fs.mkdirSync(path.join(dir, "assets"), { recursive: true });
    fs.writeFileSync(path.join(dir, "index.html"), "<head></head>");
    fs.writeFileSync(path.join(dir, "assets/app.wasm"), process.env.FIXTURE_RAW || "raw-a");
  `);
  const optimizer = (suffix = "") => command("wasm-opt", `
    const fs = require("fs");
    if (process.argv.includes("--version")) { console.log("wasm-opt fixture"); process.exit(); }
    fs.appendFileSync(process.env.FIXTURE_COUNT, "x");
    fs.writeFileSync(process.argv[process.argv.indexOf("-o") + 1], Buffer.concat([fs.readFileSync(process.argv[3]), Buffer.from("-optimized") ]));
    // ${suffix}
  `);
  optimizer();
  const countPath = path.join(root, "count");
  const env = { PATH: `${bin}:${process.env.PATH}`, FIXTURE_COUNT: countPath };
  const build = (app, basePath, extra = [], raw = "raw-a") => {
    execFileSync(process.execPath, ["tools/docs-build.mjs", "--app", app, "--require-wasm-opt", "--base-path", basePath, ...extra], {
      cwd: root, env: { ...env, FIXTURE_RAW: raw }, stdio: "pipe",
    });
    const paths = bundlePaths(root, { kind: "app", app, profile: "release", basePath: app === "docs-embed" ? `${basePath}/embed` : basePath });
    return { paths, manifest: JSON.parse(fs.readFileSync(paths.manifestPath)) };
  };
  const count = () => fs.existsSync(countPath) ? fs.readFileSync(countPath, "utf8").length : 0;
  for (const app of ["docs", "docs-embed"]) {
    const rootApp = build(app, "");
    const initial = count();
    const pages = build(app, "/pages");
    assert.equal(count(), initial, `${app} should reuse optimization`);
    assert.equal(pages.manifest.wasm.sha256, rootApp.manifest.wasm.sha256);
    assert.match(fs.readFileSync(path.join(pages.paths.publicDir, "index.html"), "utf8"), /DIOXUS_ASSET_ROOT/);
    build(app, "/changed", [], "raw-b");
    assert.equal(count(), initial + 1, "same-size changed raw input must optimize");
    fs.writeFileSync(path.join(rootApp.paths.publicDir, rootApp.manifest.wasm.path), "corrupt");
    build(app, "/corrupt");
    assert.equal(count(), initial + 2, "corrupt source must optimize");
    build(app, "", ["--force"]);
    const beforeForce = count();
    build(app, "/force", ["--force"]);
    assert.equal(count(), beforeForce + 1, "force must optimize");
    optimizer(app);
    build(app, "/binary-change");
    assert.equal(count(), beforeForce + 2, "changed optimizer binary must optimize");
  }
});

test("input lists are POSIX sorted, content-addressed, and exclude tests and build products", (t) => {
  const root = checkout(t);
  const before = computeAppInputDigest(root, "docs");
  const names = before.files.map((f) => f.relPath);
  assert.deepEqual(names, [
    "Cargo.lock", "Cargo.toml", "apps/docs-embed/src/config.rs",
    "apps/docs-embed/src/examples/phase3_overlays/command.rs",
    "apps/docs-embed/src/examples/shape_studio.rs", "apps/docs-embed/src/routing.rs",
    "apps/docs/Cargo.toml", "apps/docs/Dioxus.toml",
    "apps/docs/assets/x.css", "apps/docs/build.rs", "apps/docs/src/x.rs",
    `${shared}/Cargo.toml`, `${shared}/assets/font.woff2`, `${shared}/build.rs`,
    `${shared}/src/ui/button.rs`, `${shared}/styles/button.css`, "docs/inventory.json", "tools/build-provenance.mjs", "tools/docs-build.mjs",
  ]);
  assert.equal(before.fileCount, names.length);
  const records = names.map((name) => `${name}\0${name.length}\0${hash(name)}\n`).join("");
  assert.equal(before.digest, hash(records));
  for (const dir of ["tests", "src/.git", "src/target", "src/node_modules"]) {
    write(path.join(root, shared, dir, "button.rs"), "ignored");
  }
  assert.deepEqual(computeAppInputDigest(root, "docs"), before);
  const inputs = computeSiteInputDigests(root, { profile: "release", basePath: " demo/ " });
  assert.equal(inputs.site, hash(JSON.stringify({
    schemaVersion: SCHEMA_VERSION, docs: before.digest, docsEmbed: inputs.docsEmbed, profile: "release",
    basePath: "/demo", wasmOptApplied: false, orderEmbedCssSha256: hash("tools/order_embed_css.py"),
  })));
});

for (const [name, changed] of [
  ["apps/docs/src/x.rs", ["docs"]],
  ["docs/inventory.json", ["docs"]],
  ["apps/docs-embed/src/config.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/examples/phase3_overlays/command.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/examples/shape_studio.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/routing.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/x.rs", ["docs-embed"]],
  ["apps/docs-embed/assets/x.css", ["docs-embed"]],
  ["apps/gallery/src/x.rs", ["gallery"]],
  [`${shared}/src/ui/button.rs`, apps],
  [`${shared}/styles/button.css`, apps],
  [`${shared}/assets/font.woff2`, apps],
  [`${shared}/tests/button.rs`, []],
  ["tools/docs-build.mjs", ["docs", "docs-embed", "gallery"]],
  ["tools/build-provenance.mjs", ["docs", "docs-embed", "gallery"]],
  ["tools/order_embed_css.py", []],
]) {
  test(`only dependent apps and sites become stale after editing ${name}`, (t) => {
    const root = checkout(t);
    const site = fixture(root);
    const bundles = apps.map((app) => fixture(root, { app }));
    write(path.join(root, name), "edited");
    const current = computeSiteInputDigests(root, site);
    const stale = changed.includes("docs") || changed.includes("docs-embed") || name.startsWith("tools/");
    assert.equal(current.site !== site.manifest.inputs.site, stale);
    if (stale) assert.throws(() => site.verify(), /Stale/);
    else site.verify();
    for (const bundle of bundles) {
      const { app } = bundle;
      const digest = computeAppInputDigest(root, app).digest;
      assert.equal(digest !== bundle.manifest.inputs.digest, changed.includes(app));
      if (app !== "gallery") assert.equal(current[app === "docs" ? "docs" : "docsEmbed"], digest);
      if (changed.includes(app)) assert.throws(() => bundle.verify(), /Stale/);
      else bundle.verify();
    }
  });
}

for (const app of [undefined, "gallery"]) {
  const kind = app ?? "site";
  test(`${kind} rejects missing, malformed or incomplete provenance`, (t) => {
    const root = checkout(t);
    const b = fixture(root, { app });
    b.verify();
    fs.unlinkSync(b.manifestPath);
    assert.throws(() => b.verify(), /provenance.json/);
    write(b.manifestPath, "{");
    assert.throws(() => b.verify(), /malformed/);
    for (const patch of [
      { schemaVersion: 1 }, { kind: "other" }, { inputs: {} }, { toolchain: {} },
      { worktree: null }, { wasmOptApplied: "false" }, { profile: "debug" },
      ...(app ? [{ app: "docs" }] : []),
    ]) {
      write(b.manifestPath, JSON.stringify({ ...b.manifest, ...patch }));
      assert.throws(() => b.verify({ checkInputs: false }), /provenance.json/);
    }
  });

  test(`${kind} checks index and exact Wasm count, path, size and hash`, (t) => {
    const root = checkout(t);
    const b = fixture(root, { app });
    for (const record of app ? [b.manifest.wasm] : [b.manifest.hostWasm, b.manifest.embedWasm]) {
      const file = path.join(b.publicDir, record.path);
      const index = path.join(path.dirname(file), "../index.html");
      const html = fs.readFileSync(index);
      fs.unlinkSync(index);
      assert.throws(() => b.verify(), /missing .*index.html/);
      write(index, html);
      const original = fs.readFileSync(file);
      fs.unlinkSync(file);
      assert.throws(() => b.verify(), /exactly 1 .*wasm/);
      write(file, "x".repeat(original.length + 1));
      assert.throws(() => b.verify(), /bytes mismatch/);
      write(file, "x".repeat(original.length));
      assert.throws(() => b.verify(), /SHA-256 mismatch/);
      write(file, original);
      const other = path.join(path.dirname(file), "nested", "extra.wasm");
      write(other, original);
      assert.throws(() => b.verify(), /exactly 1 .*wasm/);
      fs.unlinkSync(file);
      assert.throws(() => b.verify(), /path mismatch/);
      fs.renameSync(other, file);
    }
    fs.rmSync(b.publicDir, { recursive: true });
    assert.throws(() => b.verify(), /directory/);
  });

  test(`${kind} rejects missing, changed or added public assets`, (t) => {
    const b = fixture(checkout(t), { app });
    const digest = b.manifest.publicSha256;
    delete b.manifest.publicSha256;
    b.save();
    assert.throws(() => b.verify(), /Public bundle SHA-256 mismatch/);
    b.manifest.publicSha256 = digest;
    b.save();
    for (const prefix of app ? [""] : ["", "embed/"]) {
      for (const name of ["index.html", "assets/app.css", "assets/app.js"]) {
        const file = path.join(b.publicDir, prefix, name);
        const original = fs.readFileSync(file);
        write(file, Buffer.concat([original, Buffer.from("changed")]));
        assert.throws(() => b.verify(), /Public bundle SHA-256 mismatch/, name);
        fs.unlinkSync(file);
        assert.throws(() => b.verify(), name === "index.html" ? /missing .*index.html/ : /Public bundle SHA-256 mismatch/, name);
        write(file, original);
      }
      const extra = path.join(b.publicDir, prefix, "assets/extra.js");
      write(extra, "extra");
      assert.throws(() => b.verify(), /Public bundle SHA-256 mismatch/);
      fs.unlinkSync(extra);
    }
    b.verify();
  });

  test(`${kind} enforces base path, profile, worktree and optional toolchain`, (t) => {
    const root = checkout(t);
    const b = fixture(root, { app, basePath: "/ariadyne-ui" });
    const expected = { expectedToolchain: toolchain, expectedProfile: "release", expectedBasePath: b.basePath };
    b.verify(expected);
    assert.throws(() => b.verify({ expectedProfile: "release-fast" }), /profile mismatch/);
    assert.throws(() => b.verify({ allowedProfiles: ["dev-web"] }), /not allowed/);
    assert.throws(() => b.verify({ expectedBasePath: "/wrong" }), /base path/);
    for (const key of ["dx", "rustc"]) {
      assert.throws(() => b.verify({ expectedToolchain: { ...toolchain, [key]: "other" } }), /toolchain mismatch/);
    }
    const env = { ARIADYNE_SOURCE_ROOT: path.join(root, "other") };
    assert.equal(resolveSourceRoot(root, env), env.ARIADYNE_SOURCE_ROOT);
    assert.throws(() => b.verify({ env }), /worktree/);
    b.verify({ env, checkWorktree: false });
    fs.symlinkSync(root, env.ARIADYNE_SOURCE_ROOT);
    b.verify({ env });
  });
}

for (const profile of ["release", "dev-web"]) {
  test(`${profile} docs reject missing, incorrect or duplicate runtime asset roots`, (t) => {
    const root = checkout(t);
    for (const basePath of ["", "/nested/pages"]) {
      for (const app of [undefined, "docs", "docs-embed"]) {
        const appBase = app === "docs-embed" ? `${basePath}/embed` : basePath;
        const b = fixture(root, { app, profile, basePath: appBase });
        const prefixes = app ? [""] : ["", "embed/"];
        for (const prefix of prefixes) {
          const file = path.join(b.publicDir, prefix, "index.html");
          const original = fs.readFileSync(file, "utf8");
          const tag = original.match(/<meta name="DIOXUS_ASSET_ROOT"[^>]*>/)?.[0];
          b.verify();
          const wrong = '<meta name="DIOXUS_ASSET_ROOT" content="wrong">';
          write(file, original.replace("<head>", `<head>${wrong}`));
          assert.throws(() => b.verify(), /asset root/);
          if (tag) {
            write(file, original.replace(tag, ""));
            assert.throws(() => b.verify(), /asset root/);
            write(file, original.replace(tag, tag + tag));
            assert.throws(() => b.verify(), /asset root/);
          }
          write(file, original);
        }
      }
    }
  });
}

test("site requires each digest independently even if the other two are valid", (t) => {
  const b = fixture(checkout(t));
  for (const key of ["docs", "docsEmbed", "site"]) {
    const original = b.manifest.inputs[key];
    b.manifest.inputs[key] = hash("different");
    b.save();
    assert.throws(() => b.verify(), /Stale/);
    b.manifest.inputs[key] = original;
  }
});

test("optimized app verification reports final gzip bytes and checks pre/post size metadata", (t) => {
  const b = fixture(checkout(t), { app: "docs" });
  b.manifest.wasmOptApplied = true;
  b.manifest.toolchain = { ...toolchain, wasmOpt: "fixture" };
  const { wasm } = b.manifest;
  Object.assign(wasm, { rawBytes: 12, gzip9Bytes: 32, ozBytes: wasm.bytes, ozGzip9Bytes: 24 });
  b.save();
  assert.equal(b.verify().wasmGzip9Bytes, 24);
  wasm.ozBytes++;
  b.save();
  assert.throws(() => b.verify(), /wasm-opt measurements/);
});

test("release policy validates every token and excludes dev by default for both bundles", (t) => {
  const repoRoot = checkout(t);
  const docs = fixture(repoRoot, { profile: "dev-web" });
  const gallery = fixture(repoRoot, { app: "gallery", profile: "dev-web" });
  const env = { DOCS_REQUIRED: "1", DOCS_PUBLIC_DIR: docs.publicDir, GALLERY_PUBLIC_DIR: gallery.publicDir };
  assert.deepEqual(parseAllowedProfiles(env), ["release", "release-fast"]);
  assert.equal(parseAllowedProfiles({}), null);
  assert.throws(() => resolveDocsBundle({ repoRoot, env }), /dev-web not allowed/);
  assert.throws(() => resolveGalleryBundle({ repoRoot, env }), /dev-web not allowed/);
  for (const value of ["", "release,", "foo", "release,,dev-web"]) {
    assert.throws(() => parseAllowedProfiles({ DOCS_ALLOWED_PROFILES: value }), /DOCS_ALLOWED_PROFILES/);
  }
  env.DOCS_ALLOWED_PROFILES = "release-fast, dev-web";
  const docsBundle = resolveDocsBundle({ repoRoot, env });
  assert.equal(resolveGalleryBundle({ repoRoot, env, docsBundle }).dir, gallery.publicDir);
});

test("explicit docs resolution enforces required directory, SHA pins and freshness", (t) => {
  const repoRoot = checkout(t);
  const docs = fixture(repoRoot);
  const env = { DOCS_REQUIRED: "1" };
  const resolve = (options = {}) => resolveDocsBundle({ env, repoRoot, ...options });
  assert.throws(() => resolve(), /DOCS_PUBLIC_DIR/);
  env.DOCS_PUBLIC_DIR = path.join(repoRoot, "missing");
  assert.throws(() => resolve(), /directory/);
  env.DOCS_PUBLIC_DIR = docs.publicDir;
  assert.throws(() => resolve({ expectedBasePath: "pages" }), /base path/);
  for (const [role, name] of [["HOST", "docs"], ["EMBED", "docs-embed"]]) {
    const key = `DOCS_EXPECTED_${role}_SHA256`;
    env[key] = "invalid";
    assert.throws(() => resolve(), /64-character/);
    env[key] = hash("wrong");
    assert.throws(() => resolve(), /SHA-256 mismatch/);
    env[key] = hash(name).toUpperCase();
  }
  assert.equal(resolve().source, "DOCS_PUBLIC_DIR");
  write(path.join(repoRoot, "docs/inventory.json"), "changed");
  assert.throws(() => resolve(), /Stale/);
  assert.equal(resolve({ checkInputs: false }).hostWasmSha256, hash("docs"));
});

test("unit discovery prefers this mirror's release, rejects stale candidates and ignores legacy output", (t) => {
  const repoRoot = checkout(t);
  const output = path.join(repoRoot, "mirror");
  const resolve = () => resolveDocsBundle({ repoRoot, env: {}, mirrorPathResolver: () => output });
  write(path.join(output, "target/dx/docs/release/web/public/index.html"), "legacy");
  fixture(repoRoot);
  assert.equal(resolve(), null);
  const fast = fixture(repoRoot, { output, profile: "release-fast" });
  assert.equal(resolve().dir, fast.publicDir);
  const gallery = fixture(repoRoot, { app: "gallery", output, profile: "release-fast" });
  const resolveGallery = () => resolveGalleryBundle({ repoRoot, env: {}, mirrorPathResolver: () => output });
  assert.equal(resolveGallery().dir, gallery.publicDir);
  const release = fixture(repoRoot, { output });
  assert.equal(resolve().dir, release.publicDir);
  assert.equal(resolveGallery(), null);
  assert.equal(resolve().source, "checkout-mirror");
  release.manifest.inputs.docs = hash("stale");
  release.save();
  assert.throws(() => resolve(), /Stale/);
  fs.unlinkSync(release.manifestPath);
  assert.throws(() => resolve(), /provenance.json/);
});

test("standalone gallery suites require an explicit, current bundle from this worktree and an allowed profile", (t) => {
  const repoRoot = checkout(t);
  const gallery = fixture(repoRoot, { app: "gallery" });
  const resolve = (env) => resolveRequiredGalleryBundle({ repoRoot, env });
  assert.throws(() => resolve({}), /Set GALLERY_PUBLIC_DIR to the built gallery/);
  assert.throws(() => resolve({ GALLERY_PUBLIC_DIR: "  " }), /Set GALLERY_PUBLIC_DIR/);
  assert.throws(() => resolve({ GALLERY_PUBLIC_DIR: path.join(repoRoot, "missing") }), /directory/);

  const env = { GALLERY_PUBLIC_DIR: gallery.publicDir };
  assert.equal(resolve(env).dir, gallery.publicDir);
  assert.throws(() => resolve({ ...env, ARIADYNE_SOURCE_ROOT: path.join(repoRoot, "other") }), /worktree/);
  fs.unlinkSync(gallery.manifestPath);
  assert.throws(() => resolve(env), /provenance.json/);
  write(gallery.manifestPath, "{");
  assert.throws(() => resolve(env), /provenance.json/);
  gallery.save();
  write(path.join(repoRoot, "apps/gallery/src/x.rs"), "changed");
  assert.throws(() => resolve(env), /Stale/);

  const dev = fixture(repoRoot, { app: "gallery", profile: "dev-web" });
  for (const policy of [{ DOCS_REQUIRED: "1" }, { DOCS_ALLOWED_PROFILES: "release" }]) {
    assert.throws(() => resolve({ GALLERY_PUBLIC_DIR: dev.publicDir, ...policy }), /dev-web not allowed/);
  }
});

test("gallery resolution requires the same profile and verifies explicit and sibling bundles", (t) => {
  const repoRoot = checkout(t);
  const output = path.join(repoRoot, "mirror");
  const docsBundle = fixture(repoRoot, { output }).verify();
  const env = { DOCS_REQUIRED: "1" };
  const resolve = () => resolveGalleryBundle({ env, docsBundle, repoRoot });
  const fast = fixture(repoRoot, { app: "gallery", profile: "release-fast", output });
  assert.throws(() => resolve(), /GALLERY_PUBLIC_DIR/);
  env.GALLERY_PUBLIC_DIR = fast.publicDir;
  assert.throws(() => resolve(), /profile mismatch/);
  env.GALLERY_PUBLIC_DIR = path.join(output, "missing");
  assert.throws(() => resolve(), /directory/);
  delete env.GALLERY_PUBLIC_DIR;
  const gallery = fixture(repoRoot, { app: "gallery", output });
  assert.equal(resolve().dir, gallery.publicDir);
  env.ARIADYNE_SOURCE_ROOT = output;
  assert.throws(() => resolve(), /worktree/);
  delete env.ARIADYNE_SOURCE_ROOT;
  write(path.join(repoRoot, "apps/gallery/src/x.rs"), "changed");
  assert.throws(() => resolve(), /Stale/);
  env.GALLERY_PUBLIC_DIR = gallery.publicDir;
  assert.throws(() => resolve(), /Stale/);
  fs.unlinkSync(gallery.manifestPath);
  assert.throws(() => resolve(), /provenance.json/);
});

const ui = `${shared}/src/ui`;
function depCheckout(t, profile = "release") {
  const root = checkout(t);
  const dir = path.join(root, "target/wasm32-unknown-unknown", profile === "release" ? "wasm-release" : profile);
  for (const module of ["mod", "bar_chart", "shape_scene"]) write(path.join(root, ui, `${module}.rs`), module);
  for (const app of apps) {
    const extras = app === "docs" ? "" : ` ${ui}/bar_chart.rs ${ui}/shape_scene.rs`;
    write(path.join(dir, `${app}.d`),
      `${app}.wasm: apps/${app}/src/x.rs ${ui}/mod.rs ${ui}/button.rs${extras} /usr/rust/lib.rs\n`);
  }
  return { root, dir };
}

for (const [file, affected] of [
  [`${ui}/button.rs`, apps],
  [`${ui}/mod.rs`, apps],
  [`${ui}/bar_chart.rs`, ["docs-embed", "gallery"]],
  [`${ui}/shape_scene.rs`, ["docs-embed", "gallery"]],
  ["apps/docs-embed/src/config.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/examples/phase3_overlays/command.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/examples/shape_studio.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/routing.rs", ["docs", "docs-embed"]],
  ["apps/docs/src/new.rs", ["docs"]],
  ["apps/docs/assets/new.css", ["docs"]],
  [`${shared}/assets/fonts/new.woff2`, apps],
  [`${shared}/styles/new.css`, apps],
]) {
  test(`dep-info invalidates only consumers of ${file}, even without Cargo outputs`, (t) => {
    const { root } = depCheckout(t);
    const output = path.join(root, "download");
    const site = fixture(root, { output });
    const bundles = apps.map((app) => fixture(root, { app, output }));
    for (const b of bundles) {
      assert.equal(b.manifest.inputs.mode, "dep-info");
      b.verify({ checkDepInfo: true });
    }
    assert.deepEqual(bundles[0].manifest.inputs.depInfoCoverage, {
      depFile: "target/wasm32-unknown-unknown/wasm-release/docs.d",
      narrowedFrom: 4, tracked: 2, externalCount: 1, reason: null,
    });
    fs.rmSync(path.join(root, "target"), { recursive: true });
    site.verify();
    for (const b of bundles) b.verify();
    write(path.join(root, file), "changed");
    for (const b of bundles) {
      if (affected.includes(b.app)) assert.throws(() => b.verify(), /Stale/);
      else b.verify();
    }
    assert.throws(() => site.verify(), /Stale/);
  });
}

test("chart and WebGL edits invalidate both full dev apps and preserve the isolated Button", (t) => {
  const profile = "dev-web";
  const { root, dir } = depCheckout(t, profile);
  write(path.join(dir, "gallery.d"), `gallery.wasm: ${ui}/mod.rs ${ui}/button.rs\n`);
  fs.appendFileSync(path.join(dir, "docs.d"), `docs.wasm: ${ui}/bar_chart.rs ${ui}/shape_scene.rs\n`);
  const button = fixture(root, { app: "dev-specimen", profile, features: ["specimen-button"], specimens: ["button"] });
  const bundles = ["docs", "docs-embed"].map((app) => fixture(root, { app, profile }));
  for (const name of ["bar_chart", "shape_scene"]) {
    for (const b of bundles) b.verify({ checkDepInfo: true });
    write(path.join(root, ui, `${name}.rs`), "edited");
    for (const b of bundles) assert.throws(() => b.verify(), /Stale/);
    button.verify({ checkDepInfo: true });
    write(path.join(root, ui, `${name}.rs`), name);
  }
});

test("Make escaping, comments, continuations, normalized paths and known external roots", (t) => {
  const root = checkout(t);
  const file = path.join(root, "inputs.d");
  const name = "apps/docs/src/with space$#\\name.rs";
  write(path.join(root, name), "escaped");
  write(file, `target\\:x: apps/docs/src/with\\ space\\$\\#\\\\name.rs \\\r\n ` +
    `${root}/${ui}/../ui/button.rs /opt/cargo/registry/a.rs /opt/rustup/b /usr/include/c /lib/d /nix/e # end\n` +
    `${ui}/button.rs:\n# env-dep:KEY=value\n`);
  assert.deepEqual(parseDepInfo(file, root, { CARGO_HOME: "/opt/cargo", RUSTUP_HOME: "/opt/rustup" }), {
    mode: "dep-info", files: [name, `${ui}/button.rs`], externalCount: 5,
  });
});

test("dep-info tolerates up to 10 seconds of Wasm copy skew but respects the exact minimum mtime", (t) => {
  const { root, dir } = depCheckout(t);
  const dep = path.join(dir, "docs.d");
  const binary = path.join(dir, "docs.wasm");
  write(binary, "new");
  fs.utimesSync(binary, 11.5, 11.5);
  fs.utimesSync(dep, 11, 11);
  assert.equal(computeAppInputDigest(root, "docs").mode, "dep-info");
  assert.match(parseDepInfo(dep, root, { minMtimeMs: 11_001 }).reason, /stale/);
  fs.utimesSync(dep, 1.5, 1.5);
  assert.equal(computeAppInputDigest(root, "docs").mode, "dep-info");
  fs.utimesSync(dep, 1, 1);
  assert.equal(computeAppInputDigest(root, "docs").mode, "broad");
});

test("ambiguous, missing, corrupt and empty dep-info all use broad coverage", (t) => {
  const { root, dir } = depCheckout(t);
  const dep = path.join(dir, "docs.d");
  fs.unlinkSync(dep);
  fs.symlinkSync(os.tmpdir(), path.join(root, "escape"));
  for (const text of [null, "", "no colon", "docs:", "docs: /usr/lib/lib.rs",
    `docs: ${ui}/button.rs /unmapped/file`, `docs: ${ui}/button.rs escape/other`,
    `docs: ${ui}/button.rs missing.rs`, `docs: ${ui}/button.rs\nbad`, "docs: apps/docs/src/x.rs"]) {
    if (text !== null) write(dep, text);
    const b = fixture(root, { app: "docs" });
    assert.equal(b.manifest.inputs.mode, "broad", text);
    assert.ok(b.manifest.inputs.trackedFiles.includes(`${ui}/shape_scene.rs`));
    b.verify({ checkDepInfo: true });
  }
});

test("builder notices changed dependency sets, profiles, and malformed coverage", (t) => {
  for (const profile of VALID_PROFILES) {
    const { root, dir } = depCheckout(t, profile);
    const b = fixture(root, { app: "docs", profile });
    assert.equal(b.manifest.inputs.mode, "dep-info");
    fs.appendFileSync(path.join(dir, "docs.d"), `docs: ${ui}/bar_chart.rs\n`);
    assert.throws(() => b.verify({ checkDepInfo: true }), /Stale/);
    b.verify();
    for (const field of ["mode", "features", "depInfoCoverage", "trackedFiles"]) {
      const inputs = { ...b.manifest.inputs };
      delete inputs[field];
      write(b.manifestPath, JSON.stringify({ ...b.manifest, inputs }));
      assert.throws(() => b.verify(), /provenance/);
    }
  }
});

test("isolated specimens normalize feature sets, validate selections and isolate directories", (t) => {
  const { root, dir } = depCheckout(t);
  write(path.join(root, "apps/gallery/src/hydration_app.rs"), "hydration");
  write(path.join(root, "apps/gallery/src/bin/ssr_render.rs"), "ssr");
  write(path.join(root, "apps/gallery/src/specimens/unrelated.rs"), "unrelated");
  const options = { app: "dev-specimen", slug: "button+select",
    features: ["primitives", "overlays"], specimens: ["select", "button"],
    depInfoPath: path.join(dir, "docs.d") };
  const b = fixture(root, options);
  assert.equal(b.baseSlug, "button+select");
  assert.equal(b.manifest.inputs.mode, "dep-info");
  assert.deepEqual(b.manifest.inputs.specimens, ["button", "select"]);
  assert.equal(b.manifest.inputs.depInfoCoverage.tracked >= 1, true);
  assert.equal(b.manifest.inputs.trackedFiles.includes("apps/gallery/src/specimens/unrelated.rs"), false);
  b.verify({ expectedFeatures: ["overlays", "primitives"], expectedSpecimens: ["button", "select"] });
  const hyd = fixture(root, { app: "dev-specimen", slug: "hydration",
    features: ["hydration-fixture"], specimens: ["hydration"], depInfoPath: path.join(dir, "docs.d") });
  assert.equal(hyd.manifest.inputs.trackedFiles.includes("apps/gallery/src/hydration_app.rs"), true);
  assert.equal(hyd.manifest.inputs.trackedFiles.includes("apps/gallery/src/bin/ssr_render.rs"), true);
  assert.equal(hyd.manifest.inputs.trackedFiles.includes("apps/gallery/src/specimens/unrelated.rs"), false);
  hyd.verify({ expectedFeatures: ["hydration-fixture"], expectedSpecimens: ["hydration"] });
  write(path.join(root, "apps/gallery/src/bin/ssr_render.rs"), "edited");
  assert.throws(() => hyd.verify({ expectedFeatures: ["hydration-fixture"], expectedSpecimens: ["hydration"] }), /Stale/);
  assert.throws(() => bundlePaths(root, { kind: "app", app: "dev-specimen", slug: "../bad" }), /slug/);
  const fallback = computeAppInputDigest(root, "dev-specimen", {
    profile: "dev-web", features: ["specimen-button"], specimens: ["button"],
  });
  assert.equal(fallback.mode, "broad");
  assert.equal(fallback.depInfoCoverage.depFile, "target/wasm32-unknown-unknown/dev-web/gallery.d");
  assert.equal(fallback.files.some((f) => f.relPath === "apps/gallery/src/specimens/unrelated.rs"), true);
  assert.throws(() => b.verify({ features: ["core"] }), /features mismatch/);
  assert.throws(() => b.verify({ specimens: ["button"] }), /specimens mismatch/);
  const paths = (patch) => bundlePaths(root, { ...options, kind: "app", slug: undefined, ...patch });
  assert.equal(paths({ slug: "button+select" }).rootDir, b.rootDir);
  assert.equal(paths({ features: ["overlays", "primitives"] }).rootDir, paths({ features: ["primitives", "overlays"] }).rootDir);
  assert.notEqual(paths({ features: ["core"] }).rootDir, b.rootDir);
  assert.notEqual(paths({ specimens: ["select"] }).rootDir, b.rootDir);
  assert.equal(paths({ slug: "hydration" }).baseSlug, "hydration");
  assert.throws(() => paths({ slug: "../x" }), /slug/);
  const broad = fixture(root, { ...options, depInfoPath: "absent.d" });
  write(path.join(root, "apps/gallery/src/specimens/button.rs"), "changed");
  assert.throws(() => broad.verify(), /Stale/);
});

test("Cargo feature closure selects foundation and active CSS, ambiguous tier maps track every style", (t) => {
  const { root } = depCheckout(t);
  write(path.join(root, "apps/docs/Cargo.toml"),
    'ariadyne-ui = { path = "../../crates/ariadyne-ui", default-features = false, features = ["core"] }');
  write(path.join(root, shared, "Cargo.toml"),
    '[features]\nprimitives = []\norganisms = ["primitives"]\ncore = ["organisms"]\n');
  const tiers = { primitives: "button", organisms: "tree", overlays: "select", charts: "chart", effects: "trail", webgl: "shape-scene" };
  const generator = path.join(root, "tools/css.py");
  write(generator, "TIER_STEMS = {\n" + Object.entries(tiers)
    .map(([tier, stem]) => `    "${tier}": frozenset({"${stem}"}),`).join("\n") + "\n}");
  write(path.join(root, shared, "styles/order.txt"), Object.values(tiers).join("\n"));
  const files = ["styles/fonts.css", "styles/tree.base.css", "styles/chart.css", "styles/shape-scene.base.css",
    "assets/ariadyne-primitives.css", "assets/ariadyne-organisms.css", "assets/ariadyne-charts.css", "assets/ariadyne.css"];
  for (const file of files) write(path.join(root, shared, file), file);
  const b = fixture(root, { app: "docs" });
  assert.deepEqual(b.manifest.inputs.features, ["core"]);
  const fast = fixture(root, { app: "docs", profile: "release-fast" });
  const dev = fixture(root, { app: "docs", profile: "dev-web" });
  assert.deepEqual(dev.manifest.inputs.features, ["default"]);
  for (const file of files) {
    const active = !/chart|shape-scene|ariadyne\.css/.test(file);
    assert.equal(b.manifest.inputs.trackedFiles.includes(`${shared}/${file}`), active, file);
    write(path.join(root, shared, file), "edit");
    for (const narrow of [b, fast]) {
      if (active) assert.throws(() => narrow.verify(), /Stale/);
      else narrow.verify();
    }
    assert.throws(() => dev.verify(), /Stale/);
    write(path.join(root, shared, file), file);
  }
  for (const name of ["tools/docs-build.mjs", "tools/build-provenance.mjs"]) {
    write(path.join(root, name), "changed builder");
    assert.throws(() => dev.verify(), /Stale/);
    write(path.join(root, name), name);
  }
  write(generator, 'TIER_STEMS = {\n"primitives": {"button"},\n"charts": {"button"},\n}');
  assert.throws(() => b.verify(), /Stale/);
  const broad = computeAppInputDigest(root, "docs");
  for (const file of files) assert.ok(broad.trackedFiles.includes(`${shared}/${file}`));
});

test("a new valid dependency set replaces broad builder coverage without weakening CI verification", (t) => {
  const root = checkout(t);
  const site = fixture(root);
  const b = fixture(root, { app: "docs" });
  write(path.join(root, b.manifest.inputs.depInfoCoverage.depFile), `docs.wasm: ${ui}/button.rs\n`);
  for (const candidate of [b, site]) {
    assert.throws(() => candidate.verify({ checkDepInfo: true }), /Stale/);
    candidate.verify();
  }
});

test("provenance tracks and verifies source files across internal ariadyne-* subcrates", (t) => {
  const root = checkout(t);
  const primBtn = "crates/ariadyne-primitives/src/ui/button.rs";
  const foundTheme = "crates/ariadyne-foundation/src/theme/resolve.rs";
  write(path.join(root, primBtn), "pub fn button() {}\n");
  write(path.join(root, foundTheme), "pub fn resolve() {}\n");
  const b = fixture(root, { app: "docs" });
  assert.ok(b.manifest.inputs.trackedFiles.includes(primBtn));
  assert.ok(b.manifest.inputs.trackedFiles.includes(foundTheme));
  b.verify();
  write(path.join(root, primBtn), "pub fn button() { let _ = 1; }\n");
  assert.throws(() => b.verify(), /Stale/);
  write(path.join(root, primBtn), "pub fn button() {}\n");
  b.verify();
  const tampered = structuredClone(b.manifest);
  tampered.inputs.depInfoCoverage.tracked -= 1;
  write(b.manifestPath, JSON.stringify(tampered));
  assert.throws(() => b.verify(), /Invalid provenance\.json input coverage or tracked files/);
});

test("provenance always invalidates on host proc-macro ariadyne-attributes edits in dep-info mode", (t) => {
  const { root } = depCheckout(t);
  const macroLib = "crates/ariadyne-attributes/src/lib.rs";
  write(path.join(root, "crates/ariadyne-attributes/Cargo.toml"), "[package]\nname = \"ariadyne-attributes\"\n");
  write(path.join(root, macroLib), "pub fn attributes() {}\n");
  const b = fixture(root, { app: "docs" });
  assert.equal(b.manifest.inputs.mode, "dep-info");
  assert.ok(b.manifest.inputs.trackedFiles.includes(macroLib));
  b.verify();
  write(path.join(root, macroLib), "pub fn attributes() { /* edited */ }\n");
  assert.throws(() => b.verify(), /Stale/);
  write(path.join(root, macroLib), "pub fn attributes() {}\n");
  b.verify();
});

test("dep-info ignores git metadata so branch and detached-HEAD checkouts match", (t) => {
  const { root, dir } = depCheckout(t);
  const head = path.join(root, ".git/HEAD");
  write(head, "ref: refs/heads/main\n");
  fs.appendFileSync(path.join(dir, "docs.d"), `docs.wasm: ${head}\n`);
  const parsed = parseDepInfo(path.join(dir, "docs.d"), root, {});
  assert.equal(parsed.mode, "dep-info");
  assert.equal(parsed.files.includes(".git/HEAD"), false);
  const site = fixture(root);
  assert.equal(site.manifest.inputs.apps.docs.mode, "dep-info");
  assert.equal(site.manifest.inputs.apps.docs.trackedFiles.includes(".git/HEAD"), false);
  site.verify();
  // Simulate Pages workflow_run detached-HEAD checkout at the same commit.
  write(head, "f7566307c0bc0a346a97576da5c5ac36eb3a1769\n");
  site.verify({ checkWorktree: false });
  // Also ensure .git paths cannot be injected via tampered manifests.
  const tampered = structuredClone(site.manifest);
  tampered.inputs.apps.docs.trackedFiles = [".git/HEAD", ...tampered.inputs.apps.docs.trackedFiles];
  tampered.inputs.apps.docs.fileCount += 1;
  write(site.manifestPath, JSON.stringify(tampered));
  assert.throws(() => site.verify({ checkWorktree: false }), /Invalid tracked file/);
});
