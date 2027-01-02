#!/usr/bin/env node
// Automated Phase 11A/11E public export & catalog coverage ledger for ariadyne-ui.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const UI_CRATE = path.join(ROOT, "crates/ariadyne-ui");
const TIERS_DIR = path.join(UI_CRATE, "tests/tiers");
const DOC_SNIPPETS_PATH = path.join(UI_CRATE, "tests/doc_snippets.rs");
const PUBLIC_API_TEST_PATH = path.join(UI_CRATE, "tests/public_api_surface.rs");
const INVENTORY_JSON_PATH = path.join(ROOT, "docs/inventory.json");
const DOCS_INVENTORY_RS_PATH = path.join(ROOT, "apps/docs/src/inventory.rs");

const FEATURE_TIERS = ["primitives", "organisms", "overlays", "charts", "effects", "webgl", "grid", "workflow-editor"];

function readText(filePath) {
  return fs.readFileSync(filePath, "utf8");
}

function rel(filePath) {
  return path.relative(ROOT, filePath).split(path.sep).join("/");
}

function toSnake(slug) {
  return slug.replaceAll("-", "_");
}

function toKebab(name) {
  return name.replaceAll("_", "-");
}

function stripCfgTestBlocks(source) {
  let out = "";
  let i = 0;
  while (i < source.length) {
    const idx = source.indexOf("#[cfg(test)]", i);
    if (idx === -1) {
      out += source.slice(i);
      break;
    }
    out += source.slice(i, idx);
    const braceStart = source.indexOf("{", idx);
    if (braceStart === -1) {
      break;
    }
    let depth = 0;
    let j = braceStart;
    while (j < source.length) {
      if (source[j] === "{") depth += 1;
      else if (source[j] === "}") {
        depth -= 1;
        if (depth === 0) {
          j += 1;
          break;
        }
      }
      j += 1;
    }
    i = j;
  }
  return out;
}

function splitExportList(listText) {
  const names = [];
  let current = "";
  let depth = 0;
  for (const ch of listText) {
    if (ch === "{") depth += 1;
    else if (ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      const token = current.trim();
      if (token) names.push(token);
      current = "";
    } else {
      current += ch;
    }
  }
  const tail = current.trim();
  if (tail) names.push(tail);

  return names.flatMap((token) => {
    if (token === "*" || token === "self") return [];
    const brace = token.indexOf("{");
    if (brace !== -1) {
      const inner = token.slice(brace + 1, token.lastIndexOf("}"));
      return splitExportList(inner);
    }
    const parts = token.split(/\s+as\s+/);
    const exported = (parts[1] ?? parts[0]).trim();
    return /^[A-Za-z_][A-Za-z0-9_]*$/.test(exported) ? [exported] : [];
  });
}

function parsePublicReexports(source) {
  const clean = stripCfgTestBlocks(source).replace(/\/\/[^\n]*/g, "");
  const hiddenSymbols = new Set();
  const publicModules = new Set();
  const publicSymbols = new Set();
  const wildcardModules = new Set();

  // Match optional attribute block followed by `pub use ...;`
  const pubUseRe = /((?:#\[[^\]]*\]\s*)*)pub\s+use\s+([\s\S]*?);/g;
  let match;
  while ((match = pubUseRe.exec(clean)) !== null) {
    const attrs = match[1] ?? "";
    const isHidden = /#\[\s*doc\s*\(\s*hidden\s*\)\s*\]/.test(attrs);
    const expr = match[2].trim();
    if (expr.endsWith("::*")) {
      const modName = expr.slice(0, -3).trim().split("::").pop();
      if (modName) {
        if (isHidden) hiddenSymbols.add(`${modName}::*`);
        else wildcardModules.add(modName);
      }
      continue;
    }
    const modAlias = expr.match(/^(?:[A-Za-z0-9_]+::)*([A-Za-z_][A-Za-z0-9_]*)$/);
    if (modAlias && !expr.includes("{") && !expr.includes(" as ")) {
      if (isHidden) hiddenSymbols.add(modAlias[1]);
      else publicSymbols.add(modAlias[1]);
      continue;
    }
    const braceStart = expr.indexOf("{");
    if (braceStart !== -1) {
      const inner = expr.slice(braceStart + 1, expr.lastIndexOf("}"));
      for (const name of splitExportList(inner)) {
        if (isHidden) hiddenSymbols.add(name);
        else publicSymbols.add(name);
      }
    } else {
      for (const name of splitExportList(expr)) {
        if (isHidden) hiddenSymbols.add(name);
        else publicSymbols.add(name);
      }
    }
  }

  const pubModRe = /((?:#\[[^\]]*\]\s*)*)pub\s+mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;/g;
  while ((match = pubModRe.exec(clean)) !== null) {
    const attrs = match[1] ?? "";
    const isHidden = /#\[\s*doc\s*\(\s*hidden\s*\)\s*\]/.test(attrs);
    if (isHidden) hiddenSymbols.add(match[2]);
    else publicModules.add(match[2]);
  }

  return { publicModules, publicSymbols, wildcardModules, hiddenSymbols };
}

function parsePublicHooksFromFile(filePath, allowedNames = null) {
  const clean = stripCfgTestBlocks(readText(filePath)).replace(/\/\/[^\n]*/g, "");
  const hooks = [];
  const fnRe = /((?:#\[[^\]]*\]\s*)*)pub\s+(?:async\s+|const\s+)?fn\s+(use_[A-Za-z0-9_]+)\s*\(/g;
  let match;
  while ((match = fnRe.exec(clean)) !== null) {
    const attrs = match[1] ?? "";
    if (/#\[\s*doc\s*\(\s*hidden\s*\)\s*\]/.test(attrs)) continue;
    const name = match[2];
    if (allowedNames && !allowedNames.has(name)) continue;
    hooks.push({ name, file: rel(filePath) });
  }
  return hooks;
}

function parsePublicSymbolsFromFile(filePath) {
  const clean = stripCfgTestBlocks(readText(filePath)).replace(/\/\/[^\n]*/g, "");
  const symbols = new Set();
  const re =
    /((?:#\[[^\]]*\]\s*)*)pub\s+(?:(?:async|const|unsafe)\s+)?(?:fn|struct|enum|type|const|static)\s+([A-Za-z_][A-Za-z0-9_]*)\b/g;
  let match;
  while ((match = re.exec(clean)) !== null) {
    const attrs = match[1] ?? "";
    if (/#\[\s*doc\s*\(\s*hidden\s*\)\s*\]/.test(attrs)) continue;
    symbols.add(match[2]);
  }
  return [...symbols].sort();
}

function walkFiles(dirPath, predicate = () => true) {
  if (!fs.existsSync(dirPath)) return [];
  const out = [];
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) {
      out.push(...walkFiles(full, predicate));
    } else if (entry.isFile() && predicate(full)) {
      out.push(full);
    }
  }
  return out.sort();
}

function parseAriadyneExtensions(source) {
  const marker = "pub(crate) const ARIADYNE_EXTENSIONS: &[InventoryEntry] = &[";
  const start = source.indexOf(marker);
  if (start === -1) {
    throw new Error("Could not locate ARIADYNE_EXTENSIONS in apps/docs/src/inventory.rs");
  }
  const arrayStart = start + marker.length;
  const end = source.indexOf("\n];", arrayStart);
  if (end === -1) {
    throw new Error("Could not find end of ARIADYNE_EXTENSIONS in apps/docs/src/inventory.rs");
  }
  const body = source.slice(arrayStart, end);
  const entries = [];
  const blockRe = /InventoryEntry\s*\{([\s\S]*?)\n\s*\},/g;
  let match;
  while ((match = blockRe.exec(body)) !== null) {
    const block = match[1];
    const strField = (field) => {
      const m = block.match(new RegExp(`\\b${field}:\\s*"([^"]*)"`));
      return m ? m[1] : null;
    };
    const exportsMatch = block.match(/\bexports:\s*&\[([\s\S]*?)\]/);
    const exports = exportsMatch
      ? [...exportsMatch[1].matchAll(/"([^"]+)"/g)].map((m) => m[1])
      : [];
    const name = strField("name");
    if (!name) continue;
    entries.push({
      name,
      category: strField("category") ?? "",
      modulePath: strField("module_path") ?? "ariadyne_ui::ui",
      sourceFile: strField("source_file"),
      exports,
    });
  }
  return entries;
}

function parseFacadeReexports() {
  const libSrc = readText(path.join(UI_CRATE, "src/lib.rs"));
  const uiModSrc = readText(path.join(UI_CRATE, "src/ui/mod.rs"));
  const tierFeatures = [];
  const tierRe = /#\[cfg\(feature\s*=\s*"([^"]+)"\)\]\s*pub\s+use\s+ariadyne_([a-z]+)::ui::\*;/g;
  let match;
  while ((match = tierRe.exec(uiModSrc)) !== null) {
    tierFeatures.push({ feature: match[1], crateDir: `ariadyne-${match[2]}` });
  }
  const rootExports = parsePublicReexports(libSrc);
  const uiExports = parsePublicReexports(uiModSrc);
  const stylesSrc = readText(path.join(UI_CRATE, "src/styles.rs"));
  const hasEmbeddedRoot =
    /AriadyneRoot/.test(libSrc) && /feature\s*=\s*"embedded-styles"/.test(stylesSrc);
  return { tierFeatures, rootExports, uiExports, hasEmbeddedRoot };
}

function scanCrateUiModules() {
  const moduleMap = new Map();
  const symbolToModule = new Map();
  const hooks = [];

  for (const tier of FEATURE_TIERS) {
    const uiDir = path.join(ROOT, `crates/ariadyne-${tier}/src/ui`);
    const modPath = path.join(uiDir, "mod.rs");
    if (!fs.existsSync(modPath)) continue;
    const { publicModules, publicSymbols, wildcardModules } = parsePublicReexports(readText(modPath));
    const reexportedMods = new Set([...publicModules, ...wildcardModules]);

    // Map named re-exports back to their declaring module in mod.rs.
    const cleanMod = stripCfgTestBlocks(readText(modPath)).replace(/\/\/[^\n]*/g, "");
    const pubUseModRe = /((?:#\[[^\]]*\]\s*)*)pub\s+use\s+([a-z_][a-z0-9_]*)::/g;
    let m;
    while ((m = pubUseModRe.exec(cleanMod)) !== null) {
      if (/#\[\s*doc\s*\(\s*hidden\s*\)\s*\]/.test(m[1] ?? "")) continue;
      reexportedMods.add(m[2]);
    }

    for (const modName of [...reexportedMods].sort()) {
      const fileCandidate = path.join(uiDir, `${modName}.rs`);
      const dirCandidate = path.join(uiDir, modName, "mod.rs");
      const sourcePath = fs.existsSync(fileCandidate)
        ? fileCandidate
        : fs.existsSync(dirCandidate)
          ? dirCandidate
          : null;
      if (!sourcePath) continue;
      const relative = rel(sourcePath);
      const declaredSymbols = parsePublicSymbolsFromFile(sourcePath);
      const record = {
        key: `${tier}:ui:${modName}`,
        tier,
        kind: "ui",
        modName,
        rustPath: relative,
        isPubMod: publicModules.has(modName),
        symbols: declaredSymbols,
      };
      moduleMap.set(record.key, record);
      for (const sym of declaredSymbols) {
        if (!symbolToModule.has(sym)) {
          symbolToModule.set(sym, record);
        }
      }
      // Scan module file (and sibling dir files if dir module) for public hooks.
      const hookFiles = sourcePath.endsWith("/mod.rs")
        ? walkFiles(path.dirname(sourcePath), (f) => f.endsWith(".rs"))
        : [sourcePath];
      for (const hf of hookFiles) {
        for (const h of parsePublicHooksFromFile(hf)) {
          hooks.push({ ...h, tier, module: modName });
        }
      }
    }

    // Track public symbols explicitly listed in mod.rs `pub use foo::{Bar, ...}`
    for (const sym of publicSymbols) {
      if (symbolToModule.has(sym)) continue;
      for (const modName of reexportedMods) {
        const rec = moduleMap.get(`${tier}:ui:${modName}`);
        if (rec && rec.symbols.includes(sym)) {
          symbolToModule.set(sym, rec);
          break;
        }
      }
    }
  }

  // Scan blocks in ariadyne-primitives/src/blocks
  const blocksDir = path.join(ROOT, "crates/ariadyne-primitives/src/blocks");
  const blocksMod = path.join(blocksDir, "mod.rs");
  if (fs.existsSync(blocksMod)) {
    const { publicModules, publicSymbols } = parsePublicReexports(readText(blocksMod));
    for (const modName of [...publicModules].sort()) {
      const sourcePath = path.join(blocksDir, `${modName}.rs`);
      if (!fs.existsSync(sourcePath)) continue;
      const declaredSymbols = parsePublicSymbolsFromFile(sourcePath);
      const record = {
        key: `primitives:blocks:${modName}`,
        tier: "primitives",
        kind: "block",
        modName,
        rustPath: rel(sourcePath),
        isPubMod: true,
        symbols: declaredSymbols,
      };
      moduleMap.set(record.key, record);
      for (const sym of declaredSymbols) {
        if (publicSymbols.has(sym) || !symbolToModule.has(sym)) {
          symbolToModule.set(sym, record);
        }
      }
      for (const h of parsePublicHooksFromFile(sourcePath)) {
        hooks.push({ ...h, tier: "primitives", module: `blocks::${modName}` });
      }
    }
  }

  // Scan foundation public hooks (respecting #[doc(hidden)] re-exports in mod.rs files).
  const foundationDir = path.join(ROOT, "crates/ariadyne-foundation/src");
  for (const modName of ["hooks", "motion", "position", "surface", "theme"]) {
    const modDir = path.join(foundationDir, modName);
    const modFile = path.join(modDir, "mod.rs");
    const singleFile = path.join(foundationDir, `${modName}.rs`);
    if (fs.existsSync(modFile)) {
      const { publicSymbols } = parsePublicReexports(readText(modFile));
      const allowedHooks = new Set([...publicSymbols].filter((n) => n.startsWith("use_")));
      const files = walkFiles(modDir, (f) => f.endsWith(".rs"));
      const seen = new Set();
      for (const f of files) {
        for (const h of parsePublicHooksFromFile(f, allowedHooks)) {
          if (seen.has(h.name)) continue;
          seen.add(h.name);
          hooks.push({ ...h, tier: "foundation", module: modName });
        }
      }
    } else if (fs.existsSync(singleFile)) {
      for (const h of parsePublicHooksFromFile(singleFile)) {
        hooks.push({ ...h, tier: "foundation", module: modName });
      }
    }
  }

  // Deduplicate hooks by name + file.
  const hookSeen = new Set();
  const uniqueHooks = hooks.filter((h) => {
    const k = `${h.tier}:${h.name}`;
    if (hookSeen.has(k)) return false;
    hookSeen.add(k);
    return true;
  });

  return { moduleMap, symbolToModule, hooks: uniqueHooks.sort((a, b) => a.name.localeCompare(b.name)) };
}

function resolveTierFromPath(sourcePath) {
  if (!sourcePath) return null;
  const match = sourcePath.match(/^crates\/ariadyne-([a-z-]+)\//);
  return match ? match[1] : null;
}

function scanTests() {
  const tierFiles = new Map();
  for (const file of walkFiles(TIERS_DIR, (f) => f.endsWith(".rs"))) {
    const relative = rel(file);
    const stem = path.basename(file, ".rs");
    const tier = path.basename(path.dirname(file));
    tierFiles.set(`${tier}/${stem}`, relative);
  }
  const docSnippetsText = fs.existsSync(DOC_SNIPPETS_PATH) ? readText(DOC_SNIPPETS_PATH) : "";
  const publicApiText = fs.existsSync(PUBLIC_API_TEST_PATH) ? readText(PUBLIC_API_TEST_PATH) : "";
  return { tierFiles, docSnippetsText, publicApiText };
}

function hasWord(text, name) {
  if (!name || !text) return false;
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`\\b${escaped}\\b`).test(text);
}

function findTierTest(tierFiles, tier, modName, slug) {
  const snake = modName ?? toSnake(slug);
  if (tier) {
    const dir = tier.replaceAll("-", "_");
    if (tierFiles.has(`${dir}/${snake}`)) {
      return tierFiles.get(`${dir}/${snake}`);
    }
  }
  for (const t of FEATURE_TIERS) {
    const dir = t.replaceAll("-", "_");
    if (tierFiles.has(`${dir}/${snake}`)) return tierFiles.get(`${dir}/${snake}`);
  }
  return null;
}

function buildLedger() {
  const facade = parseFacadeReexports();
  const { moduleMap, symbolToModule, hooks } = scanCrateUiModules();
  const { tierFiles, docSnippetsText, publicApiText } = scanTests();
  const portedJson = JSON.parse(readText(INVENTORY_JSON_PATH));
  const extensions = parseAriadyneExtensions(readText(DOCS_INVENTORY_RS_PATH));

  const claimedModules = new Set();
  const entries = [];

  // 1. Ported entries from docs/inventory.json
  for (const slug of Object.keys(portedJson).sort()) {
    const meta = portedJson[slug];
    const snake = toSnake(slug);
    let modRec = null;
    for (const tier of FEATURE_TIERS) {
      if (moduleMap.has(`${tier}:ui:${snake}`)) {
        modRec = moduleMap.get(`${tier}:ui:${snake}`);
        break;
      }
    }
    if (!modRec) {
      for (const sym of meta.exports ?? []) {
        if (symbolToModule.has(sym)) {
          modRec = symbolToModule.get(sym);
          break;
        }
      }
    }
    if (modRec) claimedModules.add(modRec.key);
    const tier = modRec?.tier ?? null;
    const tierTestFile = findTierTest(tierFiles, tier, modRec?.modName, slug);
    const exportNames = meta.exports ?? [];
    entries.push({
      name: slug,
      origin: "ported",
      category: meta.category,
      tier: tier ?? "unknown",
      rustPath: modRec?.rustPath ?? null,
      docsSlug: slug,
      tierTestFile,
      docSnippetsCovered: exportNames.some((e) => hasWord(docSnippetsText, e)),
      publicApiPinned: exportNames.some((e) => hasWord(publicApiText, e)),
      exports: exportNames,
      status: meta.status,
    });
  }

  // 2. Original ARIADYNE extension UI components and blocks from apps/docs/src/inventory.rs
  for (const ext of [...extensions].sort((a, b) => a.name.localeCompare(b.name))) {
    const isBlock = ext.category === "Blocks" || ext.modulePath === "ariadyne_ui::blocks";
    let modRec = null;
    if (ext.sourceFile) {
      for (const rec of moduleMap.values()) {
        if (rec.rustPath === ext.sourceFile) {
          modRec = rec;
          break;
        }
      }
    }
    if (!modRec) {
      for (const sym of ext.exports) {
        if (symbolToModule.has(sym)) {
          modRec = symbolToModule.get(sym);
          break;
        }
      }
    }
    if (modRec) claimedModules.add(modRec.key);
    const tier = resolveTierFromPath(ext.sourceFile) ?? modRec?.tier ?? "primitives";
    const modName = modRec?.modName ?? (ext.sourceFile ? path.basename(ext.sourceFile, ".rs") : toSnake(ext.name));
    const tierTestFile = findTierTest(tierFiles, tier, modName, ext.name);
    entries.push({
      name: ext.name,
      origin: isBlock ? "block" : "extension-ui",
      category: ext.category,
      tier,
      rustPath: ext.sourceFile ?? modRec?.rustPath ?? null,
      docsSlug: ext.name,
      tierTestFile,
      docSnippetsCovered: ext.exports.some((e) => hasWord(docSnippetsText, e)),
      publicApiPinned: ext.exports.some((e) => hasWord(publicApiText, e)),
      exports: ext.exports,
      status: "done",
    });
  }

  // 3. Public subcrate modules not directly claimed by a catalog slug
  for (const rec of [...moduleMap.values()].sort((a, b) => a.rustPath.localeCompare(b.rustPath))) {
    if (claimedModules.has(rec.key)) continue;
    const tierTestFile = findTierTest(tierFiles, rec.tier, rec.modName, toKebab(rec.modName));
    entries.push({
      name: `${rec.tier}::${rec.kind === "block" ? "blocks::" : ""}${rec.modName}`,
      origin: "uncataloged-module",
      category: rec.kind === "block" ? "Blocks" : "Submodule",
      tier: rec.tier,
      rustPath: rec.rustPath,
      docsSlug: null,
      tierTestFile,
      docSnippetsCovered: rec.symbols.some((e) => hasWord(docSnippetsText, e)),
      publicApiPinned:
        hasWord(publicApiText, rec.modName) || rec.symbols.some((e) => hasWord(publicApiText, e)),
      exports: rec.symbols,
      status: null,
    });
  }

  // 4. Public hooks (non-doc-hidden `pub fn use_*`) across foundation & tier crates
  for (const hook of hooks) {
    const modBase = path.basename(hook.file, ".rs");
    const tierTestFile =
      hook.tier === "foundation" ? null : findTierTest(tierFiles, hook.tier, modBase, toKebab(modBase));
    entries.push({
      name: hook.name,
      origin: "hook",
      category: "Hook",
      tier: hook.tier,
      rustPath: `${hook.file}::${hook.name}`,
      docsSlug: null,
      tierTestFile,
      docSnippetsCovered: hasWord(docSnippetsText, hook.name),
      publicApiPinned: hasWord(publicApiText, hook.name),
      exports: [hook.name],
      status: null,
    });
  }

  const byOrigin = (origin) => entries.filter((e) => e.origin === origin);
  const ported = byOrigin("ported");
  const extensionUi = byOrigin("extension-ui");
  const blocks = byOrigin("block");
  const uncatalogedModules = byOrigin("uncataloged-module");
  const hookEntries = byOrigin("hook");
  const catalogEntries = [...ported, ...extensionUi, ...blocks];

  const byTier = {};
  for (const tier of ["foundation", ...FEATURE_TIERS, "unknown"]) {
    const subset = entries.filter((e) => e.tier === tier);
    if (!subset.length) continue;
    byTier[tier] = {
      total: subset.length,
      coveredTierTests: subset.filter((e) => Boolean(e.tierTestFile)).length,
      missingTierTests: subset.filter((e) => !e.tierTestFile).length,
    };
  }

  const summary = {
    ported: ported.length,
    extensionUi: extensionUi.length,
    blocks: blocks.length,
    uncatalogedModules: uncatalogedModules.length,
    hooks: hookEntries.length,
    totalEntries: entries.length,
    tierTestFiles: tierFiles.size,
    catalogTotal: catalogEntries.length,
    catalogCoveredTierTests: catalogEntries.filter((e) => Boolean(e.tierTestFile)).length,
    catalogMissingTierTests: catalogEntries.filter((e) => !e.tierTestFile).length,
    coveredTierTests: entries.filter((e) => Boolean(e.tierTestFile)).length,
    missingTierTests: entries.filter((e) => !e.tierTestFile).length,
    docSnippetsCovered: catalogEntries.filter((e) => e.docSnippetsCovered).length,
    publicApiPinned: catalogEntries.filter((e) => e.publicApiPinned).length,
    hasEmbeddedStylesRoot: facade.hasEmbeddedRoot,
    byTier,
  };

  return {
    facade: {
      tierFeatures: facade.tierFeatures,
      hasEmbeddedRoot: facade.hasEmbeddedRoot,
    },
    summary,
    entries,
  };
}

function renderMarkdown(ledger) {
  const { summary, entries } = ledger;
  const lines = [
    "# ARIADYNE Public Export & Catalog Coverage Ledger",
    "",
    `- Ported catalog entries (\`docs/inventory.json\`): **${summary.ported}**`,
    `- Extension UI entries (\`apps/docs/src/inventory.rs\`): **${summary.extensionUi}**`,
    `- Blocks (\`ariadyne_ui::blocks\`): **${summary.blocks}**`,
    `- Uncataloged public modules: **${summary.uncatalogedModules}**`,
    `- Public hooks (\`pub fn use_*\`, non-hidden): **${summary.hooks}**`,
    `- Tier test files (\`tests/tiers/**/*.rs\`): **${summary.tierTestFiles}**`,
    `- Catalog tier-test coverage: **${summary.catalogCoveredTierTests}/${summary.catalogTotal}** covered (**${summary.catalogMissingTierTests}** missing)`,
    `- All ledger entries tier-test coverage: **${summary.coveredTierTests}/${summary.totalEntries}** covered (**${summary.missingTierTests}** missing)`,
    `- \`doc_snippets.rs\` mentions (catalog): **${summary.docSnippetsCovered}/${summary.catalogTotal}**`,
    `- \`public_api_surface.rs\` pinned (catalog): **${summary.publicApiPinned}/${summary.catalogTotal}**`,
    `- \`AriadyneRoot\` (\`embedded-styles\`) present in \`lib.rs\`: **${summary.hasEmbeddedStylesRoot ? "yes" : "no"}**`,
    "",
    "## By Feature Tier",
    "",
    "| Tier | Entries | Covered tier tests | Missing tier tests |",
    "| --- | ---: | ---: | ---: |",
  ];

  for (const [tier, counts] of Object.entries(summary.byTier)) {
    lines.push(
      `| ${tier} | ${counts.total} | ${counts.coveredTierTests} | ${counts.missingTierTests} |`,
    );
  }

  const missingCatalog = entries.filter(
    (e) => ["ported", "extension-ui", "block"].includes(e.origin) && !e.tierTestFile,
  );
  lines.push("", `## Missing Catalog Tier Tests (${missingCatalog.length})`, "");
  if (missingCatalog.length === 0) {
    lines.push("_None._");
  } else {
    lines.push("| Entry | Origin | Tier | Rust path | Docs slug |");
    lines.push("| --- | --- | --- | --- | --- |");
    for (const e of missingCatalog) {
      lines.push(
        `| \`${e.name}\` | ${e.origin} | ${e.tier} | \`${e.rustPath ?? "—"}\` | \`${e.docsSlug ?? "null"}\` |`,
      );
    }
  }

  const uncataloged = entries.filter((e) => e.origin === "uncataloged-module");
  lines.push("", `## Uncataloged Public Modules (${uncataloged.length})`, "");
  if (uncataloged.length === 0) {
    lines.push("_None._");
  } else {
    lines.push("| Module | Tier | Rust path | Tier test | Public API pinned |");
    lines.push("| --- | --- | --- | --- | --- |");
    for (const e of uncataloged) {
      lines.push(
        `| \`${e.name}\` | ${e.tier} | \`${e.rustPath ?? "—"}\` | \`${e.tierTestFile ?? "missing"}\` | ${e.publicApiPinned ? "yes" : "no"} |`,
      );
    }
  }

  const hooks = entries.filter((e) => e.origin === "hook");
  lines.push("", `## Public Hooks (${hooks.length})`, "");
  if (hooks.length === 0) {
    lines.push("_None._");
  } else {
    lines.push("| Hook | Tier | Rust path | Tier test | `doc_snippets` |");
    lines.push("| --- | --- | --- | --- | --- |");
    for (const e of hooks) {
      lines.push(
        `| \`${e.name}\` | ${e.tier} | \`${e.rustPath}\` | \`${e.tierTestFile ?? "—"}\` | ${e.docSnippetsCovered ? "yes" : "no"} |`,
      );
    }
  }

  return lines.join("\n") + "\n";
}

function main() {
  process.stdout.on("error", (error) => {
    if (error.code === "EPIPE") process.exit(0);
    throw error;
  });
  const { values } = parseArgs({
    options: {
      json: { type: "boolean" },
    },
  });
  const ledger = buildLedger();
  if (values.json) {
    process.stdout.write(JSON.stringify(ledger, null, 2) + "\n");
  } else {
    process.stdout.write(renderMarkdown(ledger));
  }
}

const isMain =
  Boolean(process.argv[1]) &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMain) {
  try {
    main();
  } catch (error) {
    console.error(`api-ledger: ${error.message}`);
    process.exitCode = 1;
  }
}

export { buildLedger, renderMarkdown };
