#!/usr/bin/env node
// One-command visual & DOM inspector against the verified checkout/mirror docs bundle.
// Usage:
//   just mirror just inspect /docs/color-field --mode=dark --screenshot=out.png
//   just mirror just inspect /docs --selector="#docs-navigation" --click='#docs-navigation [data-slot="sidebar-trigger"]'
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { launchBrowser, serveDir } from "./browser.mjs";
import { VALID_PROFILES, bundlePaths, verifySiteBundle } from "./build-provenance.mjs";

const REPO_ROOT = fileURLToPath(new URL("../", import.meta.url));
const PROFILE_ORDER = ["dev-web", "release-fast", "release"];

function usage() {
  console.log(`Usage: node tools/inspect-page.mjs [route] [options]

Options:
  --mode=light|dark           Color scheme (default: dark)
  --viewport=WxH              Viewport size (default: 1440x900)
  --profile=NAME              Bundle profile (dev-web, release-fast, release)
  --wait=SELECTOR             Wait for selector before actions (default: #docs-main)
  --click=SELECTOR            Click selector before capture (repeatable)
  --hover=SELECTOR            Hover selector before capture
  --settle-ms=MS              Post-action settle wait in ms (default: 300)
  --selector=SELECTOR         Dump computed style & rect JSON for selector
  --eval=JS                   Evaluate JS expression/IIFE in page and include result in JSON
  --screenshot=PATH           Write PNG screenshot to PATH
  --full-page                 Capture full scrollable page screenshot
  --help                      Show this help`);
}

function parseOptions(argv) {
  const { values, positionals } = parseArgs({
    args: argv,
    allowPositionals: true,
    options: {
      help: { type: "boolean", short: "h", default: false },
      mode: { type: "string", default: "dark" },
      viewport: { type: "string", default: "1440x900" },
      profile: { type: "string" },
      wait: { type: "string", default: "#docs-main" },
      click: { type: "string", multiple: true, default: [] },
      hover: { type: "string" },
      "settle-ms": { type: "string", default: "300" },
      selector: { type: "string" },
      eval: { type: "string" },
      screenshot: { type: "string" },
      "full-page": { type: "boolean", default: false },
    },
  });

  if (values.help) {
    usage();
    process.exit(0);
  }
  if (positionals.length > 1) {
    throw new Error(`Unexpected extra positional argument(s): ${positionals.slice(1).join(", ")}`);
  }

  const viewportParts = values.viewport.split("x");
  const [width, height] = viewportParts.map(Number);
  if (
    viewportParts.length !== 2 ||
    !Number.isFinite(width) ||
    !Number.isFinite(height) ||
    width <= 0 ||
    height <= 0
  ) {
    throw new Error(`Invalid --viewport value: ${values.viewport}`);
  }

  if (values.profile !== undefined && !VALID_PROFILES.includes(values.profile)) {
    throw new Error(`Invalid --profile: ${values.profile}`);
  }

  const settleMs = Number(values["settle-ms"]);
  if (!Number.isFinite(settleMs)) {
    throw new Error(`Invalid --settle-ms value: ${values["settle-ms"]}`);
  }

  const rawRoute = positionals[0];
  const route = rawRoute ? (rawRoute.startsWith("/") ? rawRoute : `/${rawRoute}`) : "/docs";

  return {
    route,
    mode: values.mode,
    width,
    height,
    profile: values.profile ?? null,
    wait: values.wait,
    clicks: values.click,
    hover: values.hover ?? null,
    settleMs,
    selector: values.selector ?? null,
    evalExpr: values.eval ?? null,
    screenshot: values.screenshot ?? null,
    fullPage: values["full-page"],
  };
}

function findBundleDir(profile) {
  const explicit = process.env.DOCS_PUBLIC_DIR?.trim();
  if (explicit) return explicit;
  const profiles = profile ? [profile] : PROFILE_ORDER;
  for (const candidate of profiles) {
    const { publicDir } = bundlePaths(REPO_ROOT, { profile: candidate });
    if (fs.existsSync(path.join(publicDir, "index.html"))) {
      verifySiteBundle(publicDir, {
        repoRoot: REPO_ROOT,
        expectedProfile: candidate,
        allowedProfiles: [candidate],
        checkInputs: false,
        checkWorktree: false,
      });
      return publicDir;
    }
  }
  throw new Error(
    `No built docs bundle found under ${REPO_ROOT}/target/bundles/sites/docs/. Run \`just mirror just docs-build-dev\` first or set DOCS_PUBLIC_DIR.`,
  );
}

async function main() {
  const opts = parseOptions(process.argv.slice(2));
  const bundleDir = findBundleDir(opts.profile);
  const server = await serveDir(bundleDir);
  const browser = await launchBrowser();
  try {
    const ctx = await browser.newContext({
      viewport: { width: opts.width, height: opts.height },
      colorScheme: opts.mode === "light" ? "light" : "dark",
    });
    const page = await ctx.newPage();
    await page.goto(`${server.origin}${opts.route}`, { waitUntil: "domcontentloaded" });
    if (opts.wait) {
      await page.waitForSelector(opts.wait, { timeout: 15000 });
    }
    await page.waitForTimeout(Math.max(0, opts.settleMs));
    for (const sel of opts.clicks) {
      const target = page.locator(sel).first();
      await target.waitFor({ state: "visible", timeout: 10000 });
      await target.click();
      await page.waitForTimeout(Math.max(0, opts.settleMs));
    }
    if (opts.hover) {
      const target = page.locator(opts.hover).first();
      await target.scrollIntoViewIfNeeded();
      await target.hover();
      await page.waitForTimeout(Math.max(0, opts.settleMs));
    }
    if (opts.screenshot) {
      const outPath = path.resolve(opts.screenshot);
      fs.mkdirSync(path.dirname(outPath), { recursive: true });
      await page.screenshot({ path: outPath, fullPage: opts.fullPage });
    }
    const summary = {
      bundleDir,
      route: opts.route,
      mode: opts.mode,
      viewport: `${opts.width}x${opts.height}`,
      screenshot: opts.screenshot ? path.resolve(opts.screenshot) : null,
    };
    if (opts.selector) {
      summary.element = await page.evaluate((sel) => {
        const el = document.querySelector(sel);
        if (!el) return null;
        const cs = getComputedStyle(el);
        const r = el.getBoundingClientRect();
        return {
          tag: el.tagName,
          className: el.className,
          rect: {
            x: Math.round(r.x * 10) / 10,
            y: Math.round(r.y * 10) / 10,
            width: Math.round(r.width * 10) / 10,
            height: Math.round(r.height * 10) / 10,
          },
          color: cs.color,
          backgroundColor: cs.backgroundColor,
          borderRadius: cs.borderRadius,
          boxShadow: cs.boxShadow,
          display: cs.display,
          opacity: cs.opacity,
        };
      }, opts.selector);
    }
    if (opts.evalExpr) {
      summary.eval = await page.evaluate((code) => (0, eval)(code), opts.evalExpr);
    }
    console.log(JSON.stringify(summary, null, 2));
    await ctx.close();
  } finally {
    await browser.close();
    await server.close();
  }
}

main().catch((err) => {
  console.error(err?.stack || String(err));
  process.exit(1);
});
