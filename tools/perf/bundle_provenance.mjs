// Explicit bundles always require valid provenance. Unit-only discovery is limited
// to this checkout's mirror and never scans other worktrees or legacy dx output.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { VALID_PROFILES, bundlePaths, verifyAppBundle, verifySiteBundle } from "../build-provenance.mjs";

const REPO_ROOT = fileURLToPath(new URL("../../", import.meta.url));
const RELEASE_PROFILES = ["release", "release-fast"];

export function isReleaseValidationRequired(env = process.env) {
  const value = env?.DOCS_REQUIRED;
  return typeof value === "string" && ["1", "true", "yes", "on"].includes(value.trim().toLowerCase());
}

export function requireOrSkipBundle(t, bundle, env = process.env) {
  if (bundle) return false;
  if (isReleaseValidationRequired(env)) {
    assert.fail("DOCS_REQUIRED is set, so missing docs bundle cannot be skipped");
  }
  t.skip("No checkout docs bundle found; set DOCS_PUBLIC_DIR");
  return true;
}

export function parseAllowedProfiles(env = process.env) {
  if (env.DOCS_ALLOWED_PROFILES === undefined) {
    return isReleaseValidationRequired(env) ? [...RELEASE_PROFILES] : null;
  }
  const profiles = env.DOCS_ALLOWED_PROFILES.split(",").map((s) => s.trim());
  for (const profile of profiles) {
    if (!VALID_PROFILES.includes(profile)) throw new Error(`Invalid DOCS_ALLOWED_PROFILES token: "${profile}"`);
  }
  return profiles;
}

function expectedSha(name, value) {
  const digest = value?.trim().toLowerCase();
  if (!digest) return null;
  if (!/^[0-9a-f]{64}$/.test(digest)) {
    throw new Error(`${name} must be a 64-character hex SHA-256 digest, got: ${value}`);
  }
  return digest;
}

function checkoutMirror(repoRoot, mirrorScript, mirrorPathResolver) {
  if (mirrorPathResolver) return mirrorPathResolver();
  const script = mirrorScript ?? path.join(repoRoot, "tools/mirror.sh");
  if (!fs.existsSync(script)) return null;
  try {
    return execFileSync("bash", [script, "--path"], {
      cwd: repoRoot, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  } catch {
    return null;
  }
}

export function resolveDocsBundle(opts = {}) {
  const { env = process.env, repoRoot = REPO_ROOT, mirrorScript, mirrorPathResolver } = opts;
  const options = {
    repoRoot, env, expectedBasePath: opts.expectedBasePath ?? null,
    expectedProfile: opts.expectedProfile ?? null,
    allowedProfiles: opts.allowedProfiles ?? parseAllowedProfiles(env),
    checkInputs: opts.checkInputs ?? true, checkWorktree: opts.checkWorktree ?? true,
    expectedHostSha256: expectedSha("DOCS_EXPECTED_HOST_SHA256", opts.expectedHostSha256 ?? env.DOCS_EXPECTED_HOST_SHA256),
    expectedEmbedSha256: expectedSha("DOCS_EXPECTED_EMBED_SHA256", opts.expectedEmbedSha256 ?? env.DOCS_EXPECTED_EMBED_SHA256),
  };
  const dir = env.DOCS_PUBLIC_DIR?.trim();
  if (dir) return { ...verifySiteBundle(dir, options), source: "DOCS_PUBLIC_DIR" };
  if (isReleaseValidationRequired(env)) {
    throw new Error("DOCS_REQUIRED is set: DOCS_PUBLIC_DIR must explicitly name the candidate docs bundle");
  }

  const mirror = checkoutMirror(repoRoot, mirrorScript, mirrorPathResolver);
  if (!mirror) return null;
  for (const profile of RELEASE_PROFILES) {
    const { publicDir } = bundlePaths(mirror, { profile });
    if (fs.existsSync(path.join(publicDir, "index.html"))) {
      const bundle = verifySiteBundle(publicDir, {
        ...options, expectedProfile: profile, expectedBasePath: options.expectedBasePath ?? "",
      });
      return { ...bundle, source: "checkout-mirror" };
    }
  }
  return null;
}

export function resolveGalleryBundle({
  env = process.env, docsBundle, mirrorScript, mirrorPathResolver, repoRoot = REPO_ROOT,
} = {}) {
  const allowedProfiles = parseAllowedProfiles(env);
  const explicit = env.GALLERY_PUBLIC_DIR?.trim();
  const required = isReleaseValidationRequired(env);
  if (!explicit && !required && docsBundle === undefined) {
    docsBundle = resolveDocsBundle({ env, repoRoot, mirrorScript, mirrorPathResolver });
  }
  let dir = explicit;
  if (!dir && docsBundle?.dir) {
    // Only derive a sibling from the canonical sites/docs/<profile>/<slug>/public layout.
    const root = path.resolve(docsBundle.dir, "../../../../../../..");
    const site = bundlePaths(root, { profile: docsBundle.profile, basePath: docsBundle.basePath });
    if (site.publicDir === path.resolve(docsBundle.dir)) {
      dir = bundlePaths(root, { kind: "app", app: "gallery", profile: docsBundle.profile }).publicDir;
    }
  }
  if (explicit || (dir && fs.existsSync(dir))) {
    return verifyAppBundle(dir, {
      app: "gallery", repoRoot, env, expectedBasePath: "", expectedProfile: docsBundle?.profile, allowedProfiles,
    });
  }
  if (required) throw new Error("DOCS_REQUIRED is set: GALLERY_PUBLIC_DIR or a same-build gallery bundle is required");
  return null;
}
