#!/usr/bin/env node
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { bundlePaths, normalizeBasePath, VALID_PROFILES, verifySiteBundle } from "./build-provenance.mjs";
import { attachErrors } from "./smoke/helpers.mjs";
import { scenarios } from "./smoke/scenarios.mjs";

export const repoRoot = fileURLToPath(new URL("../", import.meta.url));
const contexts = {
  desktop: { viewport: { width: 1280, height: 900 } },
  mobile: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
  "mobile-320": { viewport: { width: 320, height: 844 }, hasTouch: true, isMobile: true },
  "reduced-motion": { viewport: { width: 390, height: 844 }, reducedMotion: "reduce" },
};

export function usageError(message) {
  console.error(message);
  process.exit(2);
}

export function smokeOptions(suiteTags = [], { requireDir = suiteTags.length > 0 } = {}) {
  const focused = suiteTags.length > 0;
  let args;
  try {
    args = parseArgs({
      allowPositionals: focused,
      options: {
        help: { type: "boolean", short: "h" }, list: { type: "boolean" },
        dir: { type: "string" }, profile: { type: "string" }, "base-path": { type: "string" },
        only: { type: "string", multiple: true },
      },
    });
  } catch (error) {
    usageError(error.message);
  }
  const { values, positionals } = args;
  if (values.help) {
    const usage = focused ? "smoke-run.mjs --dir=PATH (--only=CSV | selector ...)" :
      "docs-smoke.mjs [--dir=PATH] [--only=CSV]";
    console.log(`node tools/${usage} [--base-path=PATH] [--profile=${VALID_PROFILES.join("|")}] [--list]`);
    process.exit(0);
  }
  if (values.list) {
    for (const { id, tags } of scenarios) console.log(`${id}  [${tags.join(", ")}]`);
    if (focused) console.log(`Browser suite selectors: ${suiteTags.join(", ")}`);
    process.exit(0);
  }
  const selectors = [...(values.only ?? []), ...positionals].flatMap((s) => s.split(",").map((v) => v.trim()));
  if (!selectors.length && !focused) selectors.push("all");
  if (!selectors.length || selectors.includes("")) usageError("Missing selector. Use --list.");
  const matches = (s, key) => s.id === key || s.tags.includes(key);
  for (const key of selectors) {
    if (!suiteTags.includes(key) && !scenarios.some((s) => matches(s, key))) {
      usageError(`Unknown smoke selector: ${key}. Use --list.`);
    }
  }
  if ((requireDir && !values.dir) || values.dir === "") usageError("--dir=PATH is required.");
  const profile = values.profile;
  if (profile !== undefined && !VALID_PROFILES.includes(profile)) usageError(`Invalid profile: ${profile}`);
  const basePath = normalizeBasePath(values["base-path"]);
  const dir = values.dir ?? bundlePaths(repoRoot, { profile, basePath }).publicDir;
  const selected = scenarios.filter((s) => selectors.some((key) => matches(s, key)));
  return { selectors, selected, profile, basePath, dir };
}

export function verifiedBundle({ dir, profile, basePath }) {
  return verifySiteBundle(dir, {
    repoRoot, expectedProfile: profile || null, expectedBasePath: basePath,
    checkInputs: true, checkWorktree: true,
  });
}

export async function runScenarios(selected, { dir, basePath }) {
  if (!selected.length || selected.some((s) => !Object.hasOwn(contexts, s.context))) {
    usageError("Empty selection or unknown browser context.");
  }
  const started = performance.now();
  console.log(`docs-smoke (${selected.length}): ${selected.map((s) => s.id).join(", ")}`);
  const { launchBrowser, serveDir } = await import("./browser.mjs");
  const server = await serveDir(dir, { basePath });
  const base = `${server.origin}${basePath}`;
  const errors = [];
  let checks = 0;
  let failures = 0;
  function check(name, ok, detail = "") {
    checks++;
    if (!ok) failures++;
    console.log(`[${ok ? "PASS" : "FAIL"}] ${name}${detail ? ` — ${detail}` : ""}`);
  }

  let browser;
  try {
    browser = await launchBrowser();
    const runContext = async (context) => {
      const group = selected.filter((s) => s.context === context);
      if (!group.length) return { lines: [], errors: [], checks: 0, failures: 0 };
      const lines = [];
      const ctxErrors = [];
      let ctxChecks = 0;
      let ctxFailures = 0;
      const ctxCheck = (name, ok, detail = "") => {
        ctxChecks++;
        if (!ok) ctxFailures++;
        lines.push(`[${ok ? "PASS" : "FAIL"}] ${name}${detail ? ` — ${detail}` : ""}`);
      };
      const ctx = await browser.newContext(contexts[context]);
      try {
        const page = await ctx.newPage();
        page.setDefaultTimeout(15000);
        attachErrors(page, context, ctxErrors);
        for (const { id, run } of group) {
          const start = performance.now();
          const before = ctxFailures + ctxErrors.length;
          const count = ctxChecks;
          try {
            await run({ page, base, check: ctxCheck });
            if (ctxChecks === count) throw new Error("No checks ran");
          } catch (error) {
            ctxCheck(id, false, error.stack);
          }
          const ok = before === ctxFailures + ctxErrors.length;
          lines.push(`[${ok ? "PASS" : "FAIL"}] ${id} (${Math.round(performance.now() - start)} ms)`);
        }
      } finally {
        await ctx.close();
      }
      return { lines, errors: ctxErrors, checks: ctxChecks, failures: ctxFailures };
    };
    // Run desktop in parallel with the mobile/reduced-motion lane (at most two contexts active)
    // and replay output in canonical context order.
    const [desktopResult, mobileResults] = await Promise.all([
      runContext("desktop"),
      (async () => {
        const out = [];
        for (const name of ["mobile", "mobile-320", "reduced-motion"]) {
          out.push(await runContext(name));
        }
        return out;
      })(),
    ]);
    for (const part of [desktopResult, ...mobileResults]) {
      for (const line of part.lines) console.log(line);
      errors.push(...part.errors);
      checks += part.checks;
      failures += part.failures;
    }
    check("zero console/page errors", errors.length === 0, errors.join(" | "));
  } finally {
    await browser?.close();
    await server.close();
  }
  console.log(`docs-smoke: ${checks - failures}/${checks} checks passed in ${Math.round(performance.now() - started)} ms`);
  if (failures) throw new Error(`docs-smoke failed ${failures} checks`);
}

if (path.resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const options = smokeOptions();
  await runScenarios(options.selected, verifiedBundle(options));
}
