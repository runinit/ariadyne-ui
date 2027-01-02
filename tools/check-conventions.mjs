#!/usr/bin/env node
// Lightweight UI convention drift guard for styles/, composite blocks, and opt-in UI crates.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const STYLES_DIR = path.join(ROOT, "crates/ariadyne-ui/styles");
const RUST_SCAN_DIRS = [
  "crates/ariadyne-primitives/src/blocks",
  "crates/ariadyne-grid/src/ui",
];

const CSS_PREFIX_ALLOWED_FILES = new Map([
  ["code-block.css", null], // Prism syntax-highlight token classes.
  // Pending sibling Organic Living Graph redesign branch migrates .wf-ed-* -> .v-workflow-*.
  ["workflow-editor.base.css", null],
  ["workflow-editor.css", null],
  ["alert-dialog.base.css", new Set(["absolute", "right-4", "top-4"])],
  ["drawer.base.css", new Set(["absolute", "right-4", "top-4"])],
  ["sheet.base.css", new Set(["absolute", "right-4", "top-4"])],
  ["command.base.css", new Set(["p-0"])],
  ["appearance.css", new Set(["docs-theme", "docs-theme-compact"])],
  ["preview.css", new Set(["docs-playground-actions"])],
]);
const ALLOWED_BARE_CLASSES = new Set(["core", "seed", "tp", "ap", "code", "sr-only", "prose", "u"]);
const PAIRED_CSS_EXEMPT = new Set(["layout"]);

function stripCssNoise(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'/g, "")
    .replace(/url\([^)]*\)/gi, "url()")
    .replace(/@[a-z-]+[^;{]*/gi, "");
}

function checkCssPrefixes(files) {
  const issues = [];
  for (const { name, text } of files) {
    const allowed = CSS_PREFIX_ALLOWED_FILES.get(name);
    if (allowed === null) continue;
    const clean = stripCssNoise(text);
    const selectors = clean.replace(/\{[^{}]*\}/g, ";");
    const re = /(?<![0-9.])\.([a-zA-Z_-][a-zA-Z0-9_-]*)/g;
    let match;
    while ((match = re.exec(selectors)) !== null) {
      const cls = match[1];
      if (
        cls.startsWith("v-") ||
        cls.startsWith("-") ||
        cls.startsWith("is-") ||
        cls.startsWith("has-") ||
        ALLOWED_BARE_CLASSES.has(cls) ||
        allowed?.has(cls)
      ) {
        continue;
      }
      issues.push(`${name}: non-.v-* class selector ".${cls}"`);
    }
  }
  return issues;
}

function checkPairedStateLayers(names) {
  const set = new Set(names);
  const issues = [];
  for (const name of names) {
    if (!name.endsWith(".base.css")) continue;
    const stem = name.slice(0, -".base.css".length);
    if (PAIRED_CSS_EXEMPT.has(stem)) continue;
    if (!set.has(`${stem}.css`)) {
      issues.push(`${name}: missing paired "${stem}.css" state layer`);
    }
  }
  return issues;
}

function checkRawControls(files) {
  const issues = [];
  const rawRe = /(?:^|[\s{,;])(button|svg)\s*\{/;
  const kwRe = /\b(?:match|if|while|for|let|fn|struct|enum|impl|trait|type|const|static|in|as|ref|mut|move|else)\s+(button|svg)\s*\{/;
  for (const { name, text } of files) {
    const lines = text.split("\n");
    for (let i = 0; i < lines.length; i += 1) {
      const line = lines[i];
      if (/^\s*#\[cfg\(test\)\]/.test(line)) break;
      const trimmed = line.trim();
      if (trimmed.startsWith("//")) continue;
      const match = rawRe.exec(line);
      if (!match) continue;
      if (kwRe.test(line)) continue;
      if (line.includes(`attributes!(${match[1]} {`)) continue;
      const optOut = `// convention: raw-${match[1]}-ok`;
      const prev = i > 0 ? lines[i - 1] : "";
      if (line.includes(optOut) || prev.includes(optOut)) continue;
      issues.push(`${name}:${i + 1}: undocumented raw "${match[1]} {" (add "${optOut}" if intentional)`);
    }
  }
  return issues;
}

function selfTest() {
  assert.deepEqual(
    checkCssPrefixes([
      { name: "widget.css", text: ".v-widget { opacity: .5; } .bad-box { color: red; } /* .ignored */" },
      { name: "widget.base.css", text: ".v-widget.-sm.is-open { opacity: .5; background: url(foo.bar); }" },
      { name: "chained.css", text: ".v-widget.bad-chained { color: red; }" },
    ]),
    [
      'widget.css: non-.v-* class selector ".bad-box"',
      'chained.css: non-.v-* class selector ".bad-chained"',
    ],
  );
  assert.deepEqual(
    checkPairedStateLayers(["alpha.base.css", "alpha.css", "layout.base.css", "beta.base.css"]),
    ['beta.base.css: missing paired "beta.css" state layer'],
  );
  assert.deepEqual(
    checkRawControls([
      {
        name: "block.rs",
        text: [
          "fn render() {",
          "    let a = attributes!(button { class: \"x\" });",
          "    match button { true => {}, false => {} }",
          "    if svg { }",
          "    // convention: raw-button-ok (header trigger)",
          "    button { \"ok\" }",
          "    rsx! { button { \"bad\" } }",
          "    svg { }",
          "}",
          "#[cfg(test)]",
          "mod tests { fn t() { button { \"ignored\" } } }",
        ].join("\n"),
      },
    ]),
    [
      'block.rs:7: undocumented raw "button {" (add "// convention: raw-button-ok" if intentional)',
      'block.rs:8: undocumented raw "svg {" (add "// convention: raw-svg-ok" if intentional)',
    ],
  );
}

if (process.argv.includes("--self-test")) {
  selfTest();
  process.exit(0);
}

const cssNames = fs.readdirSync(STYLES_DIR).filter((n) => n.endsWith(".css")).sort();
const cssFiles = cssNames.map((name) => ({
  name,
  text: fs.readFileSync(path.join(STYLES_DIR, name), "utf8"),
}));
const rustFiles = RUST_SCAN_DIRS.flatMap((relDir) => {
  const absDir = path.join(ROOT, relDir);
  return fs
    .readdirSync(absDir)
    .filter((n) => n.endsWith(".rs"))
    .sort()
    .map((name) => ({
      name: `${relDir}/${name}`,
      text: fs.readFileSync(path.join(absDir, name), "utf8"),
    }));
});

const issues = [
  ...checkCssPrefixes(cssFiles),
  ...checkPairedStateLayers(cssNames),
  ...checkRawControls(rustFiles),
];
if (issues.length > 0) {
  console.error("Convention drift found:\n" + issues.map((i) => `  - ${i}`).join("\n"));
  process.exit(1);
}
