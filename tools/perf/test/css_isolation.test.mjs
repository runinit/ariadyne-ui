import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { launchBrowser, resolveChromiumPath, serveDir } from "../../browser.mjs";

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, "../../..");
const ASSETS_DIR = path.join(REPO_ROOT, "crates/ariadyne-ui/assets");
const EXPECTED_LAYER_ORDER = [
  "theme",
  "base",
  "components",
  "ariadyne-base",
  "utilities",
  "cojeev-states",
  "cojeev-flow",
  "cojeev-morph",
  "cojeev-accessibility",
];
const ALL_BUNDLES = [
  "ariadyne.css",
  "ariadyne-primitives.css",
  "ariadyne-organisms.css",
  "ariadyne-overlays.css",
  "ariadyne-charts.css",
  "ariadyne-effects.css",
  "ariadyne-webgl.css",
  "ariadyne-grid.css",
  "ariadyne-grid-embedded.css",
  "ariadyne-workflow-editor.css",
  "ariadyne-workflow-editor-embedded.css",
  "ariadyne-embedded.css",
  "ariadyne-primitives-embedded.css",
];
const TIERS_WITH_BASE_CSS = new Set([
  "ariadyne.css",
  "ariadyne-primitives.css",
  "ariadyne-organisms.css",
  "ariadyne-overlays.css",
  "ariadyne-charts.css",
  "ariadyne-grid.css",
  "ariadyne-grid-embedded.css",
  "ariadyne-workflow-editor.css",
  "ariadyne-workflow-editor-embedded.css",
  "ariadyne-embedded.css",
  "ariadyne-primitives-embedded.css",
]);
const EMBEDDED_BUNDLES = [
  "ariadyne-embedded.css",
  "ariadyne-primitives-embedded.css",
  "ariadyne-grid-embedded.css",
  "ariadyne-workflow-editor-embedded.css",
];
const ALLOWED_UNSCOPED_EMBEDDED = new Set([
  ':where([data-ariadyne-root], [data-slot="theme-scope"], [data-slot="toast"])',
  ':where([data-ariadyne-root], [data-slot="theme-scope"], [data-slot="toast"])[data-mode="dark"]',
  '[data-slot="theme-scope"], [data-slot="toast"][data-theme]',
  '[data-slot="theme-scope"][data-mode="light"], [data-slot="toast"][data-theme][data-mode="light"]',
  '[data-slot="theme-scope"][data-mode="dark"], [data-slot="toast"][data-theme][data-mode="dark"]',
]);
const BARE_ELEMENT_RE =
  /^(?:h[1-6]|button|input|select|textarea|a|p|ul|ol|li|hr|img|svg|code|pre|kbd|samp|small|sub|sup|b|strong|table|summary|progress|menu|figure|abbr|optgroup)(?::[a-z-]+)?$/i;
const GLOBAL_STAR_RE = /^\*(?:::[a-z-]+)?$/;
const GROUP_AT_RE = /^@(?:media|supports|container|layer|starting-style|scope)\b/i;
const GLOBAL_WRAP_AT_RE = /^@(?:keyframes|font-face|property)\b/i;

function resolveToolsNodeModules() {
  const local = path.join(REPO_ROOT, "tools/node_modules");
  if (fs.existsSync(local)) return local;
  try {
    const commonDir = execFileSync(
      "git",
      ["-C", REPO_ROOT, "rev-parse", "--git-common-dir"],
      { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
    ).trim();
    const resolvedCommon = path.resolve(REPO_ROOT, commonDir);
    const mainCandidate = path.resolve(resolvedCommon, "..", "tools/node_modules");
    if (fs.existsSync(mainCandidate)) return mainCandidate;
  } catch {
    // Fall through to missing-dependency error below.
  }
  throw new Error(
    `tools/node_modules not found relative to ${REPO_ROOT} or git common dir`,
  );
}

async function openChromium() {
  const localNodeModules = path.join(REPO_ROOT, "tools/node_modules");
  if (fs.existsSync(path.join(localNodeModules, "playwright-core"))) {
    return launchBrowser();
  }
  const req = createRequire(import.meta.url);
  const playwrightPath = path.join(resolveToolsNodeModules(), "playwright-core");
  return req(playwrightPath).chromium.launch({
    executablePath: resolveChromiumPath(),
    args: ["--disable-partial-raster"],
  });
}

function stripCommentsAndStrings(text) {
  return text.replace(
    /\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'/g,
    (match) => (match.startsWith("/*") ? " " : '""'),
  );
}

function splitTopLevelCommas(selector) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < selector.length; i++) {
    const ch = selector[i];
    if (ch === "(" || ch === "[") depth++;
    else if (ch === ")" || ch === "]") depth--;
    else if (ch === "," && depth === 0) {
      parts.push(selector.slice(start, i).trim());
      start = i + 1;
    }
  }
  parts.push(selector.slice(start).trim());
  return parts.filter(Boolean);
}

function parseStyleRules(cssText) {
  const clean = cssText.replace(/\/\*[\s\S]*?\*\//g, "");
  const rules = [];
  function walk(text, insideScope, layer) {
    let start = 0;
    let depth = 0;
    let opening = 0;
    let inString = null;
    for (let i = 0; i < text.length; i++) {
      const ch = text[i];
      if (inString) {
        if (ch === "\\") i++;
        else if (ch === inString) inString = null;
        continue;
      }
      if (ch === '"' || ch === "'") {
        inString = ch;
        continue;
      }
      if (ch === "{") {
        if (depth === 0) opening = i;
        depth++;
      } else if (ch === "}") {
        depth--;
        if (depth === 0) {
          const header = text.slice(start, opening).replace(/\s+/g, " ").trim();
          const body = text.slice(opening + 1, i);
          if (header.startsWith("@")) {
            if (GLOBAL_WRAP_AT_RE.test(header)) {
              // Keyframes, font-face, and property rules do not match arbitrary elements.
            } else if (GROUP_AT_RE.test(header)) {
              const nextScope = insideScope || /^@scope\b/i.test(header);
              const layerMatch = header.match(/^@layer\s+([\w-]+)$/i);
              const nextLayer = layerMatch ? layerMatch[1] : layer;
              walk(body, nextScope, nextLayer);
            }
          } else {
            rules.push({ selector: header, body, insideScope, layer });
          }
          start = i + 1;
        }
      } else if (depth === 0 && ch === ";") {
        start = i + 1;
      }
    }
  }
  walk(clean, false, null);
  return rules;
}

function parseLayerDecl(cssText) {
  const clean = cssText.replace(/\/\*[\s\S]*?\*\//g, "");
  const match = clean.match(/@layer\s+([^;{]+);/);
  assert.ok(match, "missing @layer declaration statement");
  return match[1].split(",").map((name) => name.trim());
}

test("all generated CSS bundles declare ariadyne-base strictly before utilities and state layers after", () => {
  for (const name of ALL_BUNDLES) {
    const file = path.join(ASSETS_DIR, name);
    assert.ok(fs.existsSync(file), `missing generated bundle ${name}; run python3 tools/css.py`);
    const text = fs.readFileSync(file, "utf8");
    const layers = parseLayerDecl(text);
    assert.deepEqual(layers, EXPECTED_LAYER_ORDER, `unexpected layer order in ${name}`);
    const ariadyneBaseIdx = layers.indexOf("ariadyne-base");
    const utilitiesIdx = layers.indexOf("utilities");
    assert.ok(ariadyneBaseIdx < utilitiesIdx, `${name}: ariadyne-base must precede utilities`);
    for (const later of ["cojeev-states", "cojeev-flow", "cojeev-morph", "cojeev-accessibility"]) {
      assert.ok(
        layers.indexOf(later) > utilitiesIdx,
        `${name}: ${later} must follow utilities`,
      );
    }
    const rules = parseStyleRules(text);
    if (TIERS_WITH_BASE_CSS.has(name)) {
      assert.ok(
        rules.some((rule) => rule.layer === "ariadyne-base"),
        `${name}: expected component base rules in @layer ariadyne-base`,
      );
    }
    assert.ok(
      !rules.some((rule) => rule.layer === "utilities"),
      `${name}: component base rules must no longer be emitted inside @layer utilities`,
    );
  }
});

test("embedded CSS bundles contain zero unscoped :root, html, body, view-transition, bare element, or global * rules", () => {
  for (const name of EMBEDDED_BUNDLES) {
    const text = fs.readFileSync(path.join(ASSETS_DIR, name), "utf8");
    const rules = parseStyleRules(text);
    const violations = [];
    for (const rule of rules) {
      const stripped = stripCommentsAndStrings(rule.selector);
      if (/(?<!\\):root(?![-\w])/.test(stripped)) {
        violations.push(`:root in ${rule.selector}`);
      }
      if (/(?<![-\w.#:\[\]])(?:html|body)(?![-\w])/.test(stripped)) {
        violations.push(`html/body in ${rule.selector}`);
      }
      if (stripped.includes("::view-transition")) {
        violations.push(`::view-transition in ${rule.selector}`);
      }
      for (const part of splitTopLevelCommas(stripped)) {
        if (GLOBAL_STAR_RE.test(part)) {
          violations.push(`global * in ${rule.selector}`);
        }
        if (BARE_ELEMENT_RE.test(part)) {
          violations.push(`bare element "${part}" in ${rule.selector}`);
        }
      }
      if (!rule.insideScope && !ALLOWED_UNSCOPED_EMBEDDED.has(rule.selector)) {
        violations.push(`unscoped rule: ${rule.selector}`);
      }
    }
    assert.deepEqual(violations, [], `${name} leaked global selectors:\n${violations.join("\n")}`);
  }
});

function compileTailwind(twBin, inputFile, outputFile) {
  execFileSync(twBin, ["--input", inputFile, "--output", outputFile], {
    stdio: "pipe",
    encoding: "utf8",
  });
}

function buildHtml({ title, stylesheets, rootMode = "light", prefix = "" }) {
  const links = stylesheets
    .map((href) => `<link rel="stylesheet" href="/${href}">`)
    .join("\n  ");
  const p = prefix ? `${prefix}:` : "";
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>${title}</title>
  ${links}
</head>
<body>
  <header id="host-outside">
    <h1 id="host-h1">Host Heading</h1>
    <button id="host-btn" type="button">Host Button</button>
    <input id="host-input" type="text" value="Host Input">
  </header>

  <div data-ariadyne-root="" data-mode="${rootMode}" id="ari-root" style="width: 360px;">
    <h1 id="slotted-host-h1">Slotted Host Heading</h1>
    <button id="slotted-host-btn" type="button">Slotted Host Button</button>

    <button id="ari-btn-util" type="button" data-slot="button"
      class="v-btn ${p}p-2 ${p}h-8 ${p}rounded-md ${p}w-full">Override</button>

    <kbd id="ari-kbd-util" data-slot="kbd" class="v-kbd ${p}rounded-md">K</kbd>

    <button id="ari-btn-disabled" type="button" data-slot="button" disabled
      class="v-btn ${p}bg-blue-500 ${p}text-white ${p}cursor-pointer">Disabled</button>

    <button id="ari-btn-aria-disabled" type="button" data-slot="button" aria-disabled="true"
      class="v-btn ${p}bg-blue-500 ${p}text-white ${p}cursor-pointer">Aria Disabled</button>

    <div id="ari-alias-light" class="${p}bg-ari-canvas ${p}text-ari-ink">Light Scope</div>

    <div id="ari-dark-scope" data-slot="theme-scope" data-mode="dark">
      <button id="ari-btn-dark" type="button" data-slot="button"
        class="v-btn ${p}bg-blue-500 ${p}text-white">Dark Button</button>
      <div id="ari-alias-dark" class="${p}bg-ari-canvas ${p}text-ari-ink">Dark Scope</div>
    </div>
  </div>
</body>
</html>
`;
}

async function readSnapshot(page) {
  return page.evaluate(() => {
    const pick = (id, props) => {
      const el = document.getElementById(id);
      const cs = getComputedStyle(el);
      const out = { widthPx: el.getBoundingClientRect().width };
      for (const prop of props) out[prop] = cs[prop];
      return out;
    };
    const hostProps = [
      "fontSize",
      "fontWeight",
      "borderWidth",
      "paddingLeft",
      "paddingRight",
      "backgroundColor",
      "color",
      "boxSizing",
    ];
    const rootStyle = getComputedStyle(document.documentElement);
    return {
      hostVars: {
        background: rootStyle.getPropertyValue("--background").trim(),
        primary: rootStyle.getPropertyValue("--primary").trim(),
        border: rootStyle.getPropertyValue("--border").trim(),
        ring: rootStyle.getPropertyValue("--ring").trim(),
      },
      outside: {
        h1: pick("host-h1", hostProps),
        btn: pick("host-btn", hostProps),
        input: pick("host-input", hostProps),
      },
      slottedHost: {
        h1: pick("slotted-host-h1", hostProps),
        btn: pick("slotted-host-btn", hostProps),
      },
      rootWidth: document.getElementById("ari-root").getBoundingClientRect().width,
      btnUtil: pick("ari-btn-util", [
        "paddingTop",
        "paddingRight",
        "paddingBottom",
        "paddingLeft",
        "height",
        "borderTopLeftRadius",
      ]),
      kbdUtil: pick("ari-kbd-util", ["borderTopLeftRadius"]),
      btnDisabled: pick("ari-btn-disabled", ["backgroundColor", "color", "cursor"]),
      btnAriaDisabled: pick("ari-btn-aria-disabled", ["backgroundColor", "color", "cursor"]),
      btnDark: pick("ari-btn-dark", ["backgroundColor", "color"]),
      aliasLight: pick("ari-alias-light", ["backgroundColor", "color"]),
      aliasDark: pick("ari-alias-dark", ["backgroundColor", "color"]),
    };
  });
}

test("embedded CSS isolates host styles and coexists with Tailwind CSS 4 L1/L2 in both load orders", async (t) => {
  const nodeModules = resolveToolsNodeModules();
  const twBin = path.join(nodeModules, ".bin/tailwindcss");
  assert.ok(fs.existsSync(twBin), `missing tailwindcss binary at ${twBin}`);

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "ariadyne-css-isolation-"));
  t.after(() => fs.rmSync(tmpDir, { recursive: true, force: true }));

  fs.copyFileSync(
    path.join(ASSETS_DIR, "ariadyne-primitives-embedded.css"),
    path.join(tmpDir, "ariadyne-primitives-embedded.css"),
  );

  // Fixture HTML files are written first so Tailwind CSS 4 @source scans real utility usages.
  const variants = [
    {
      name: "L1 prefix(tw) host-only",
      file: "l1-host.html",
      stylesheets: ["tw-prefixed.css"],
      prefix: "tw",
      embedded: false,
      checkHostVars: false,
    },
    {
      name: "L1 prefix(tw) app before ariadyne",
      file: "l1-app-first.html",
      stylesheets: ["tw-prefixed.css", "ariadyne-primitives-embedded.css"],
      prefix: "tw",
      embedded: true,
      checkHostVars: false,
    },
    {
      name: "L1 prefix(tw) ariadyne before app",
      file: "l1-ari-first.html",
      stylesheets: ["ariadyne-primitives-embedded.css", "tw-prefixed.css"],
      prefix: "tw",
      embedded: true,
      checkHostVars: false,
    },
    {
      name: "L2 full Tailwind host-only",
      file: "l2-host.html",
      stylesheets: ["tw-full.css"],
      prefix: "",
      embedded: false,
      checkHostVars: true,
    },
    {
      name: "L2 full Tailwind app before ariadyne",
      file: "l2-app-first.html",
      stylesheets: ["tw-full.css", "ariadyne-primitives-embedded.css"],
      prefix: "",
      embedded: true,
      checkHostVars: true,
    },
    {
      name: "L2 full Tailwind ariadyne before app",
      file: "l2-ari-first.html",
      stylesheets: ["ariadyne-primitives-embedded.css", "tw-full.css"],
      prefix: "",
      embedded: true,
      checkHostVars: true,
    },
  ];
  for (const variant of variants) {
    fs.writeFileSync(path.join(tmpDir, variant.file), buildHtml(variant));
  }

  const twPkgCss = path.join(nodeModules, "tailwindcss");
  const prefixedIn = path.join(tmpDir, "tw-prefixed.in.css");
  const prefixedOut = path.join(tmpDir, "tw-prefixed.css");
  fs.writeFileSync(
    prefixedIn,
    `@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;
@import "${path.join(twPkgCss, "theme.css")}" layer(theme) prefix(tw);
@import "${path.join(twPkgCss, "utilities.css")}" layer(utilities) prefix(tw);
@source "${path.join(tmpDir, "l1-host.html")}";
@theme inline {
  --color-ari-canvas: var(--v-canvas);
  --color-ari-ink: var(--v-ink);
}
`,
  );
  compileTailwind(twBin, prefixedIn, prefixedOut);

  const fullIn = path.join(tmpDir, "tw-full.in.css");
  const fullOut = path.join(tmpDir, "tw-full.css");
  fs.writeFileSync(
    fullIn,
    `@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;
@import "${path.join(twPkgCss, "index.css")}";
@source "${path.join(tmpDir, "l2-host.html")}";
:root {
  --background: #123456;
  --primary: #abcdef;
  --border: #223344;
  --ring: #556677;
}
@theme inline {
  --color-ari-canvas: var(--v-canvas);
  --color-ari-ink: var(--v-ink);
}
`,
  );
  compileTailwind(twBin, fullIn, fullOut);

  const server = await serveDir(tmpDir);
  t.after(() => server.close());

  const browser = await openChromium();
  t.after(() => browser.close());

  const page = await browser.newPage();
  await page.route("**/*.woff2", (route) => route.fulfill({ status: 204, body: "" }));

  const snapshots = new Map();
  for (const variant of variants) {
    await page.goto(`${server.origin}/${variant.file}`, { waitUntil: "load" });
    snapshots.set(variant.file, await readSnapshot(page));
  }

  for (const [baselineFile, pairFiles] of [
    ["l1-host.html", ["l1-app-first.html", "l1-ari-first.html"]],
    ["l2-host.html", ["l2-app-first.html", "l2-ari-first.html"]],
  ]) {
    const base = snapshots.get(baselineFile);
    for (const file of pairFiles) {
      const snap = snapshots.get(file);

      // 1. Plain host elements outside [data-ariadyne-root] keep identical computed styles.
      // Plain host elements slotted directly inside [data-ariadyne-root] outside any [data-slot]
      // avoid all element resets (box-sizing, border, padding, background, heading weight); only
      // inheritable :scope typography/color (`15px` / `--foreground`) reaches them (and in L2,
      // Tailwind's own Preflight inherits font/color onto <button> and font-size onto <h1>).
      assert.deepEqual(snap.outside, base.outside, `${file}: outside host styles changed`);
      for (const prop of ["fontWeight", "borderWidth", "paddingLeft", "paddingRight", "backgroundColor", "boxSizing"]) {
        assert.equal(
          snap.slottedHost.h1[prop],
          base.slottedHost.h1[prop],
          `${file}: slotted host <h1> ${prop} outside [data-slot] was reset`,
        );
        assert.equal(
          snap.slottedHost.btn[prop],
          base.slottedHost.btn[prop],
          `${file}: slotted host <button> ${prop} outside [data-slot] was reset`,
        );
      }
      if (baselineFile === "l1-host.html") {
        assert.deepEqual(
          snap.slottedHost.btn,
          base.slottedHost.btn,
          `${file}: slotted host <button> outside [data-slot] changed`,
        );
        assert.equal(snap.slottedHost.h1.fontSize, "30px", `${file}: slotted host <h1> 2em scale`);
      } else {
        assert.equal(snap.slottedHost.btn.fontSize, "15px", `${file}: slotted host <button> inherited :scope size`);
        assert.equal(snap.slottedHost.h1.fontSize, "15px", `${file}: slotted host <h1> inherited :scope size`);
      }
      assert.equal(
        snap.slottedHost.h1.color,
        "rgb(38, 40, 45)",
        `${file}: slotted host <h1> did not inherit :scope foreground color`,
      );

      // 2. Host :root shadcn-style tokens are never overwritten.
      if (baselineFile === "l2-host.html") {
        assert.deepEqual(
          snap.hostVars,
          {
            background: "#123456",
            primary: "#abcdef",
            border: "#223344",
            ring: "#556677",
          },
          `${file}: host :root tokens were overwritten`,
        );
      }

      // 3. Utility classes beat @layer ariadyne-base in both load orders (including rounded-md
      // on .base.css-only .v-kbd), while @layer cojeev-states protects .v-btn's inherited corner
      // contract (`control-appearance.css`: var(--v-control-radius, var(--r-pill))).
      assert.equal(snap.btnUtil.paddingTop, "8px", `${file}: p-2 paddingTop lost to ariadyne-base`);
      assert.equal(snap.btnUtil.paddingRight, "8px", `${file}: p-2 paddingRight lost to ariadyne-base`);
      assert.equal(snap.btnUtil.paddingBottom, "8px", `${file}: p-2 paddingBottom lost to ariadyne-base`);
      assert.equal(snap.btnUtil.paddingLeft, "8px", `${file}: p-2 paddingLeft lost to ariadyne-base`);
      assert.equal(snap.btnUtil.height, "32px", `${file}: h-8 lost to ariadyne-base`);
      assert.ok(
        Math.abs(snap.btnUtil.widthPx - snap.rootWidth) < 1,
        `${file}: w-full (${snap.btnUtil.widthPx}) did not fill root (${snap.rootWidth})`,
      );
      assert.equal(
        snap.kbdUtil.borderTopLeftRadius,
        "6px",
        `${file}: rounded-md on .base.css-only .v-kbd lost to ariadyne-base`,
      );
      assert.equal(
        snap.btnUtil.borderTopLeftRadius,
        "999px",
        `${file}: .v-btn corner contract in @layer cojeev-states was clobbered by rounded-md`,
      );

      // 4. @layer cojeev-states still protects disabled and dark state paint over utility overrides.
      assert.equal(
        snap.btnDisabled.backgroundColor,
        "rgb(238, 233, 225)",
        `${file}: disabled background lost to utility`,
      );
      assert.equal(
        snap.btnDisabled.color,
        "rgb(82, 86, 94)",
        `${file}: disabled color lost to utility`,
      );
      assert.equal(
        snap.btnDisabled.cursor,
        "not-allowed",
        `${file}: disabled cursor lost to utility`,
      );
      assert.equal(
        snap.btnAriaDisabled.backgroundColor,
        "rgb(238, 233, 225)",
        `${file}: aria-disabled background lost to utility`,
      );
      assert.equal(
        snap.btnAriaDisabled.color,
        "rgb(82, 86, 94)",
        `${file}: aria-disabled color lost to utility`,
      );
      assert.equal(
        snap.btnAriaDisabled.cursor,
        "not-allowed",
        `${file}: aria-disabled cursor lost to utility`,
      );
      assert.equal(
        snap.btnDark.backgroundColor,
        "rgb(240, 164, 204)",
        `${file}: dark-mode button background lost to utility`,
      );
      assert.equal(
        snap.btnDark.color,
        "rgb(20, 23, 27)",
        `${file}: dark-mode button ink lost to utility`,
      );

      // 5. @theme inline aliases resolve dynamically across nested ThemeScope light -> dark.
      assert.equal(
        snap.aliasLight.backgroundColor,
        "rgb(248, 246, 241)",
        `${file}: outer light bg-ari-canvas mismatch`,
      );
      assert.equal(
        snap.aliasLight.color,
        "rgb(38, 40, 45)",
        `${file}: outer light text-ari-ink mismatch`,
      );
      assert.equal(
        snap.aliasDark.backgroundColor,
        "rgb(21, 23, 26)",
        `${file}: nested dark bg-ari-canvas mismatch`,
      );
      assert.equal(
        snap.aliasDark.color,
        "rgb(243, 244, 244)",
        `${file}: nested dark text-ari-ink mismatch`,
      );
    }
  }
});
