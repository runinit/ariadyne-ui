#!/usr/bin/env node
// One-command visual & DOM inspector against the verified checkout/mirror docs bundle.
// Usage:
//   just mirror just inspect /docs/color-field --mode=dark --screenshot=out.png
//   just mirror just inspect /docs --selector="#docs-navigation" --click='#docs-navigation [data-slot="sidebar-trigger"]'
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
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

function parseArgs(argv) {
  const opts = {
    route: "/docs",
    mode: "dark",
    width: 1440,
    height: 900,
    profile: null,
    wait: "#docs-main",
    clicks: [],
    hover: null,
    settleMs: 300,
    selector: null,
    evalExpr: null,
    screenshot: null,
    fullPage: false,
  };
  for (const arg of argv) {
    if (arg === "--help" || arg === "-h") {
      usage();
      process.exit(0);
    } else if (arg.startsWith("--mode=")) {
      opts.mode = arg.slice("--mode=".length);
    } else if (arg.startsWith("--viewport=")) {
      const [w, h] = arg.slice("--viewport=".length).split("x").map(Number);
      if (!Number.isFinite(w) || !Number.isFinite(h) || w <= 0 || h <= 0) {
        throw new Error(`Invalid --viewport value: ${arg}`);
      }
      opts.width = w;
      opts.height = h;
    } else if (arg.startsWith("--profile=")) {
      const p = arg.slice("--profile=".length);
      if (!VALID_PROFILES.includes(p)) throw new Error(`Invalid --profile: ${p}`);
      opts.profile = p;
    } else if (arg.startsWith("--wait=")) {
      opts.wait = arg.slice("--wait=".length);
    } else if (arg.startsWith("--click=")) {
      opts.clicks.push(arg.slice("--click=".length));
    } else if (arg.startsWith("--hover=")) {
      opts.hover = arg.slice("--hover=".length);
    } else if (arg.startsWith("--settle-ms=")) {
      opts.settleMs = Number(arg.slice("--settle-ms=".length));
    } else if (arg.startsWith("--selector=")) {
      opts.selector = arg.slice("--selector=".length);
    } else if (arg.startsWith("--eval=")) {
      opts.evalExpr = arg.slice("--eval=".length);
    } else if (arg.startsWith("--screenshot=")) {
      opts.screenshot = arg.slice("--screenshot=".length);
    } else if (arg === "--full-page") {
      opts.fullPage = true;
    } else if (!arg.startsWith("--")) {
      opts.route = arg.startsWith("/") ? arg : `/${arg}`;
    } else {
      throw new Error(`Unknown option: ${arg}`);
    }
  }
  return opts;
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
  const opts = parseArgs(process.argv.slice(2));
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
