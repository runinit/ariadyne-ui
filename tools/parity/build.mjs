// Builds the upstream half of the comparison into target/parity: one bundle per specimen, one stylesheet.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { build } from "esbuild";

const here = import.meta.dirname;
const tools = path.dirname(here);
const upstream = path.resolve(tools, "../upstream");
export const out = path.resolve(tools, "../target/parity");

export async function buildUpstream({ freshCss = false } = {}) {
  fs.mkdirSync(out, { recursive: true });
  stylesheet(freshCss);
  const baseModules = path.join(tools, "node_modules");
  const threeModules = ensureThree();
  const nodePaths = threeModules === baseModules ? [baseModules] : [baseModules, threeModules];
  await build({
    entryPoints: [path.join(here, "upstream.tsx")],
    outdir: path.join(out, "js"),
    bundle: true,
    splitting: true,
    format: "esm",
    jsx: "automatic",
    alias: { "@": upstream },
    nodePaths,
    define: { "process.env.NODE_ENV": '"production"' },
    logLevel: "error",
    logOverride: { "unsupported-directive": "silent" },
  });
}

const THREE_VERSION = "0.185.1";

function hasPinnedThree(modulesDir) {
  const pkgPath = path.join(modulesDir, "three/package.json");
  if (!fs.existsSync(pkgPath)) return false;
  try {
    return JSON.parse(fs.readFileSync(pkgPath, "utf8")).version === THREE_VERSION;
  } catch {
    return false;
  }
}

/** Reuse tools/node_modules/three when pinned, otherwise install into target/parity/three. */
function ensureThree() {
  const toolsModules = path.join(tools, "node_modules");
  if (hasPinnedThree(toolsModules)) return toolsModules;
  const threeDir = path.join(out, "three");
  const threeModules = path.join(threeDir, "node_modules");
  if (hasPinnedThree(threeModules)) return threeModules;
  fs.mkdirSync(threeDir, { recursive: true });
  execFileSync(
    "npm",
    [
      "install",
      "--no-save",
      "--no-package-lock",
      "--ignore-scripts",
      "--no-audit",
      "--no-fund",
      `three@${THREE_VERSION}`,
    ],
    { cwd: threeDir, stdio: "inherit" },
  );
  return threeModules;
}

/** Upstream's docs stylesheet, which carries every component, without the docs site itself. */
function stylesheet(freshCss) {
  const file = path.join(out, "upstream.css");
  const order = fs.readFileSync(path.join(upstream, "app/styles/docs.css"), "utf8");
  const input = `@layer theme, base, components, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;
@import "tailwindcss" source(none);
${["fonts", "tokens", "theme", "base"].map((n) => `@import "${upstream}/registry/cojeev/styles/${n}.css";`).join("\n")}
${order.match(/^@import .*;$/gm).join("\n").replaceAll("../../registry", `${upstream}/registry`)}
@import "${upstream}/registry/cojeev/styles/flow-press.css" layer(cojeev-flow);
@import "${upstream}/registry/cojeev/styles/morph.css" layer(cojeev-morph);
@source "${upstream}/registry/cojeev";
`;
  // Compiling takes seconds and the input is pinned, so rebuild only when it changes.
  const rev = execFileSync("git", ["-C", upstream, "rev-parse", "HEAD"], { encoding: "utf8" });
  const stamp = `/* ${createHash("sha256").update(input + rev + fs.readFileSync(path.join(tools, "package-lock.json"))).digest("hex")} */`;
  if (!freshCss && fs.existsSync(file) && fs.readFileSync(file, "utf8").startsWith(stamp)) return;
  const css = execFileSync(path.join(tools, "node_modules/.bin/tailwindcss"), ["-i", "-"], { cwd: tools, input, encoding: "utf8", maxBuffer: 1 << 28, stdio: ["pipe", "pipe", "ignore"] });
  fs.writeFileSync(file, `${stamp}\n${css}`);
}
