// Differences between two snapshots of the same specimen, as printable lines.

// React writes these as "" or omits them; Dioxus writes "true" or "false". Keep in step with BOOLEAN in tools/css.py.
const BOOLEAN = /^(data-(disabled|highlighted|open|placeholder|selected|today|unavailable)|disabled|checked|required|readonly|multiple|hidden|inert|open|autofocus|selected)$/;

function attributes(all) {
  const result = {};
  for (const [name, value] of Object.entries(all)) {
    if (!BOOLEAN.test(name)) result[name] = value;
    else if (value !== "false") result[name] = "on";
  }
  return result;
}

/** CSS Images Level 3 cardinal directions emitted differently after dx/lightningcss minification. */
const GRADIENT_DIRS = { "to top": "0deg", "to right": "90deg", "to bottom": "180deg", "to left": "270deg" };
const normalizeGradient = (value) =>
  value.replace(/linear-gradient\((to (?:top|right|bottom|left)),/g, (_, dir) => `linear-gradient(${GRADIENT_DIRS[dir]},`);

/** Equal apart from the last printed digit: the same text around numbers less than a thousandth apart. */
function same(a, b) {
  if (a === b) return true;
  const number = /-?\d+(\.\d+)?(e-?\d+)?/g;
  if (typeof a !== "string" || typeof b !== "string" || a.replace(number, "#") !== b.replace(number, "#")) return false;
  const [x, y] = [a.match(number) ?? [], b.match(number) ?? []];
  return x.every((v, i) => Math.abs(v - y[i]) < 0.001);
}

const AUTO_MARGIN = new Set(["margin-left", "margin-right", "margin-inline-start", "margin-inline-end"]);
const PX_VALUE = /^\d+(\.\d+)?px$/;
const sameBox = (x, y) => x.every((v, i) => Math.abs(v - y[i]) <= 0.01);

export function compare(theirs, ours) {
  const lines = [];
  const theirsByPath = new Map(theirs.map((e) => [e.path, e]));
  const oursByPath = new Map(ours.map((e) => [e.path, e]));
  const index = new Map(oursByPath);
  // Chromium 159 intermittently reports a stale "0px" for auto margins in getComputedStyle while
  // painting the element at its true inset position; allow only when boxes prove the inset matches.
  const staleAutoMargin = (p, a, b, s, t) => {
    if (!AUTO_MARGIN.has(p) || (s.position !== "static" && s.position !== "relative")) return false;
    if (!sameBox(a.box, b.box)) return false;
    const [va, vb] = [s[p], t[p]];
    if ((va === "0px") === (vb === "0px")) return false;
    const nonzero = va === "0px" ? vb : va;
    if (!PX_VALUE.test(nonzero)) return false;
    const n = parseFloat(nonzero);
    if (!(n > 0) || !a.path.includes("/")) return false;
    const parentPath = a.path.slice(0, a.path.lastIndexOf("/"));
    const [parentA, parentB] = [theirsByPath.get(parentPath), oursByPath.get(parentPath)];
    if (!parentA || !parentB || !sameBox(parentA.box, parentB.box)) return false;
    const rtl = s.direction === "rtl";
    const isLeft = p === "margin-left" || (p === "margin-inline-start" && !rtl) || (p === "margin-inline-end" && rtl);
    const inset = isLeft ? a.box[0] - parentA.box[0] : parentA.box[0] + parentA.box[2] - (a.box[0] + a.box[2]);
    return inset >= n - 0.5;
  };
  const report = (el, what, a, b) => {
    const name = el.attributes["data-slot"] ?? el.classes[0];
    lines.push(`${el.path || "root"}${name ? ` (${name})` : ""} ${what}: ${JSON.stringify(a)} upstream, ${JSON.stringify(b)} here`);
  };
  for (const a of theirs) {
    const b = index.get(a.path);
    index.delete(a.path);
    if (!b) {
      report(a, "element", "present", "missing");
      continue;
    }
    // Upstream also carries Tailwind utilities, which we write as CSS. Its own classes start with v- or -.
    const own = (list) => list.filter((c) => /^(v-|-)/.test(c) && !/[[:]/.test(c) && !/^-(m|inset|top|left|right|bottom|translate|rotate|z|space)-/.test(c)).sort().join(" ");
    if (own(a.classes) !== own(b.classes)) report(a, "class", own(a.classes), own(b.classes));
    const [x, y] = [attributes(a.attributes), attributes(b.attributes)];
    for (const key of new Set([...Object.keys(x), ...Object.keys(y)])) {
      // D6 keeps popover="manual" modal dialogs inside #main instead of hideOthers() on <body> siblings,
      // so we emit aria-modal="true" where Radix omits it.
      if (key === "aria-modal" && a.path.startsWith("overlay") && !a.path.includes("/") && (x.role === "dialog" || x.role === "alertdialog") && x[key] === undefined && y[key] === "true") continue;
      if (!same(x[key], y[key])) report(a, key, x[key], y[key]);
    }
    for (const key of Object.keys(a.state)) if (a.state[key] !== b.state[key]) report(a, key, a.state[key], b.state[key]);
    if (a.text !== b.text) report(a, "text", a.text, b.text);
    if (a.box.some((v, i) => Math.abs(v - b.box[i]) > 0.01)) report(a, "box", a.box, b.box);
    for (const pseudo of Object.keys(a.styles)) {
      const [s, t] = [a.styles[pseudo], b.styles[pseudo]];
      if (!s !== !t) report(a, pseudo, s ? "present" : "none", t ? "present" : "none");
      if (!s || !t) continue;
      const changed = Object.keys(s).filter((p) => !same(s[p], t[p]))
        // dx minifies `none` to `0 0`, which only differs while there is no image to place.
        .filter((p) => !(p.startsWith("background-position") && s["background-image"] === "none" && t["background-image"] === "none"))
        // dx (lightningcss) minifies `left bottom` / `0%` in `background-position` to `0`, which Chromium serializes as `0px`.
        .filter((p) => !(p.startsWith("background-position") && s[p].replace(/\b0%/g, "0px") === t[p].replace(/\b0%/g, "0px")))
        // dx (lightningcss) minifies cardinal `linear-gradient(to <side>, ...)` keywords to equivalent degree angles.
        .filter((p) => !((p === "background-image" || p === "mask-image" || p === "-webkit-mask-image") && same(normalizeGradient(s[p]), normalizeGradient(t[p]))))
        // Blink stale getComputedStyle cache for auto margins when rendered boxes prove identical inset.
        .filter((p) => !staleAutoMargin(p, a, b, s, t))
        // D6 places overlays in the browser top layer (`popover="manual"`), where Chromium sets `overlay: auto`.
        .filter((p) => !(p === "overlay" && a.path.startsWith("overlay") && !a.path.includes("/") && s[p] === "none" && t[p] === "auto"));
      for (const p of changed) report(a, `${pseudo}${pseudo ? " " : ""}${p}`, s[p], t[p]);
    }
  }
  for (const extra of index.values()) report(extra, "element", "missing", "present");
  return lines;
}
