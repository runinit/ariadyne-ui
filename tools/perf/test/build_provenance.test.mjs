// Synthetic checkouts only. These tests also run in Rust-free browser jobs.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import {
  SCHEMA_VERSION, VALID_PROFILES, basePathSlug, bundlePaths, computeAppInputDigest,
  computeSiteInputDigests, locateManifestPath, normalizeBasePath, resolveSourceRoot,
  verifyAppBundle, verifySiteBundle,
} from "../../build-provenance.mjs";
import { parseAllowedProfiles, resolveDocsBundle, resolveGalleryBundle } from "../bundle_provenance.mjs";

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
    "Cargo.toml", "Cargo.lock", "docs/inventory.json", "tools/order_embed_css.py",
    "apps/docs-embed/src/config.rs", "apps/docs-embed/src/routing.rs",
    `${shared}/Cargo.toml`, `${shared}/build.rs`, `${shared}/src/ui/button.rs`,
    `${shared}/styles/button.css`, `${shared}/assets/font.woff2`, "apps/docs/build.rs",
    ...apps.flatMap((app) => ["Cargo.toml", "Dioxus.toml", "src/x.rs", "assets/x.css"]
      .map((name) => `apps/${app}/${name}`)),
  ]) write(path.join(root, name), name);
  return root;
}

function fixture(root, { app, profile = "release", basePath = "", output = root } = {}) {
  const paths = bundlePaths(output, { kind: app ? "app" : "site", app, profile, basePath });
  const { publicDir, manifestPath } = paths;
  function wasm(prefix, data) {
    const name = `${prefix}assets/${data}.wasm`;
    write(path.join(publicDir, prefix, "index.html"), "<html></html>");
    write(path.join(publicDir, name), data);
    return { path: name, bytes: data.length, sha256: hash(data), gzip9Bytes: null };
  }
  const manifest = {
    schemaVersion: SCHEMA_VERSION, kind: paths.kind, app: paths.app,
    profile, basePath: paths.basePath, wasmOptApplied: false,
    worktree: { sourceRoot: resolveSourceRoot(root, {}) }, toolchain,
  };
  if (app) {
    const { digest, fileCount } = computeAppInputDigest(root, app, paths);
    manifest.inputs = { digest, fileCount };
    manifest.wasm = { ...wasm("", app), rawBytes: app.length, ozBytes: null, ozGzip9Bytes: null };
  } else {
    manifest.inputs = computeSiteInputDigests(root, paths);
    manifest.hostWasm = wasm("", "docs");
    manifest.embedWasm = wasm("embed/", "docs-embed");
  }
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

test("input lists are POSIX sorted, content-addressed, and exclude tests and build products", (t) => {
  const root = checkout(t);
  const before = computeAppInputDigest(root, "docs");
  const names = before.files.map((f) => f.relPath);
  assert.deepEqual(names, [
    "Cargo.lock", "Cargo.toml", "apps/docs-embed/src/config.rs", "apps/docs-embed/src/routing.rs",
    "apps/docs/Cargo.toml", "apps/docs/Dioxus.toml",
    "apps/docs/assets/x.css", "apps/docs/build.rs", "apps/docs/src/x.rs",
    `${shared}/Cargo.toml`, `${shared}/assets/font.woff2`, `${shared}/build.rs`,
    `${shared}/src/ui/button.rs`, `${shared}/styles/button.css`, "docs/inventory.json",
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
    schemaVersion: 1, docs: before.digest, docsEmbed: inputs.docsEmbed, profile: "release",
    basePath: "/demo", wasmOptApplied: false, orderEmbedCssSha256: hash("tools/order_embed_css.py"),
  })));
});

for (const [name, changed] of [
  ["apps/docs/src/x.rs", ["docs"]],
  ["docs/inventory.json", ["docs"]],
  ["apps/docs-embed/src/config.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/routing.rs", ["docs", "docs-embed"]],
  ["apps/docs-embed/src/x.rs", ["docs-embed"]],
  ["apps/docs-embed/assets/x.css", ["docs-embed"]],
  ["apps/gallery/src/x.rs", ["gallery"]],
  [`${shared}/src/ui/button.rs`, apps],
  [`${shared}/styles/button.css`, apps],
  [`${shared}/assets/font.woff2`, apps],
  [`${shared}/tests/button.rs`, []],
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
      { schemaVersion: 2 }, { kind: "other" }, { inputs: {} }, { toolchain: {} },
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
      fs.unlinkSync(index);
      assert.throws(() => b.verify(), /missing .*index.html/);
      write(index, "index");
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
