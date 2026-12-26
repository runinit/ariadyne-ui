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

export async function buildUpstream() {
  fs.mkdirSync(out, { recursive: true });
  stylesheet();
  await build({
    entryPoints: [path.join(here, "upstream.tsx")],
    outdir: path.join(out, "js"),
    bundle: true,
    splitting: true,
    format: "esm",
    jsx: "automatic",
    alias: { "@": upstream },
    nodePaths: [path.join(tools, "node_modules")],
    define: { "process.env.NODE_ENV": '"production"' },
    logLevel: "error",
    logOverride: { "unsupported-directive": "silent" },
    plugins: [
      {
        name: "optional-three-stub",
        setup(b) {
          b.onResolve({ filter: /^three(\/.*)?$/ }, (args) => ({
            path: args.path,
            namespace: "three-stub",
          }));
          b.onLoad({ filter: /.*/, namespace: "three-stub" }, () => ({
            contents: 'throw new Error("three is not installed in the parity harness");',
            loader: "js",
          }));
        },
      },
    ],
  });
}

/** Upstream's docs stylesheet, which carries every component, without the docs site itself. */
function stylesheet() {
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
  if (fs.existsSync(file) && fs.readFileSync(file, "utf8").startsWith(stamp)) return;
  const css = execFileSync(path.join(tools, "node_modules/.bin/tailwindcss"), ["-i", "-"], { cwd: tools, input, encoding: "utf8", maxBuffer: 1 << 28, stdio: ["pipe", "pipe", "ignore"] });
  fs.writeFileSync(file, `${stamp}\n${css}`);
}
