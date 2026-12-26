/** Runs in the page: every element of the specimen, and of anything it put in the body or top layer. */
export function snapshot(name) {
  const section = document.getElementById(name);
  // Upstream portals overlays to the body; we keep them in place, in the top layer. Compare them as
  // separate trees, in the order they were opened, wherever each side put them.
  const overlays = [...document.querySelectorAll('[data-parity-overlay], [popover], [data-radix-popper-content-wrapper], [data-slot="dialog-overlay"], [data-slot="dialog-content"], [data-slot="alert-dialog-overlay"], [data-slot="alert-dialog-content"], [data-slot="drawer-overlay"], [data-slot="drawer-content"], [data-slot="sheet-overlay"], [data-slot="sheet-content"], [data-slot="motion-drawer-overlay"], [data-slot="motion-drawer-content"], .v-linear-modal__overlay, .v-linear-modal__detail, [data-slot="bento-edit-feedback"]')];
  const roots = [section, ...overlays.filter((el) => !overlays.some((o) => o !== el && o.contains(el)))];
  const paths = new Map();
  const elements = [];
  function walk(el, path) {
    paths.set(el, path);
    elements.push([el, path]);
    let i = 0;
    for (const child of el.children) if (!roots.includes(child)) walk(child, `${path}/${child.tagName.toLowerCase()}${i++}`);
  }
  roots.forEach((el, i) => walk(el, i ? `overlay${i}` : ""));

  // References differ by generated id, so compare what they point at.
  const reference = (value) => value.split(/\s+/).map((id) => paths.get(document.getElementById(id)) ?? `missing`).join(" ");
  const REFERENCES = new Set(["for", "aria-controls", "aria-labelledby", "aria-describedby", "aria-activedescendant", "aria-owns", "list"]);
  const originRe = location.origin.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const urlRefRe = new RegExp(`url\\((["']?)(?:${originRe}[^)"']*)?#([^)"']+)\\1\\)`, "g");
  const urlReference = (value) => value.includes("url(") && value.includes("#")
    ? value.replace(urlRefRe, (_, _q, id) => `url(${paths.get(document.getElementById(id)) ?? "missing"})`)
    : value;
  const SKIP = new Set(["class", "style", "id", "data-dioxus-id", "popover"]);
  const styles = (el, pseudo) => {
    const cs = getComputedStyle(el, pseudo);
    if (pseudo && cs.content === "none") return null;
    // Custom properties are inputs: dx rewrites their text when it minifies, and what they set is compared.
    return Object.fromEntries([...cs].filter((p) => !p.startsWith("--")).map((p) => [p, urlReference(cs.getPropertyValue(p))]));
  };
  return elements.map(([el, path]) => {
    const box = el.getBoundingClientRect();
    return {
      path,
      tag: el.tagName.toLowerCase(),
      id: el.id,
      classes: [...el.classList],
      attributes: Object.fromEntries(
        [...el.attributes].filter((a) => !SKIP.has(a.name) && !a.name.startsWith("on")).map((a) => [a.name, REFERENCES.has(a.name) ? reference(a.value) : urlReference(a.value)]),
      ),
      state: { value: el.value, checked: el.checked, indeterminate: el.indeterminate, focused: el === document.activeElement, inert: el.inert },
      text: [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join("").trim(),
      box: [box.x + scrollX, box.y + scrollY, box.width, box.height],
      styles: { "": styles(el), "::before": styles(el, "::before"), "::after": styles(el, "::after"), ...(el.matches("input,textarea") && { "::placeholder": styles(el, "::placeholder") }) },
    };
  });
}
