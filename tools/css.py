#!/usr/bin/env python3
"""Bundle crates/ariadyne-ui/styles into assets/ariadyne.css. `--check` verifies instead of writing.

For each component in order.txt:
    <name>.base.css  its upstream Tailwind classes, written as plain CSS
    <name>.css       the upstream sidecar, byte for byte

A sidecar that has to differ starts with `/* deviates: <reason> */`.

React omits a false data attribute and Dioxus writes data-disabled="false", so the bundle
narrows bare boolean selectors: [data-disabled] becomes [data-disabled="true"].
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates" / "ariadyne-ui"
STYLES = CRATE / "styles"
ASSETS = CRATE / "assets"
BUNDLE = ASSETS / "ariadyne.css"
UI_MOD = CRATE / "src" / "ui" / "mod.rs"
UPSTREAM = ROOT / "upstream" / "registry" / "cojeev" / "styles"
FOUNDATION = ("fonts", "tokens", "preflight", "base", "flow-press", "morph")
LAYER_DECL = "@layer theme, base, components, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;\n"
BOOLEAN = re.compile(r"\[(data-(?:disabled|highlighted|open|placeholder|selected|today|unavailable))\]")
CSS_COMMENT = re.compile(r"/\*.*?\*/", re.S)
UI_MOD_RE = re.compile(r'#\[cfg\(feature = "(\w+)"\)\]\s+(?:pub(?:\(\w+\))?\s+)?mod (\w+);')
TIER_MOD_RE = re.compile(r'^(?:pub(?:\(\w+\))?\s+)?mod (\w+);', re.M)
# dx's lightningcss pass collapses `backdrop-filter` followed by `-webkit-backdrop-filter`
# down to only the prefixed property. Putting the prefixed line first preserves both.
BACKDROP_ORDER = re.compile(
    r"([ \t]*)(backdrop-filter:[^;]+;\n)([ \t]*)(-webkit-backdrop-filter:[^;]+;)"
)

NON_MODULE_STEMS = frozenset({"control-appearance", "theme-scope", "surface", "density", "blocks"})

# Exhaustive tier assignment for every stem in styles/order.txt.
TIER_STEMS = {
    "primitives": frozenset({
        "accordion", "activity-calendar", "adjuster", "agent-state", "alert",
        "animated-icon", "animated-number", "annotated-text", "applied-filters", "aspect-ratio", "attachment",
        "avatar", "badge", "blocks", "border-beam", "breadcrumb",
        "bubble", "bulk-action-bar", "button", "button-group", "buy-me-coffee", "calendar",
        "card", "checkbox", "circuit-board", "code-block", "code-comparison",
        "collapsible", "color-contrast", "color-field", "color-swatch", "color-swatch-picker",
        "control-appearance", "density", "direction", "dock", "dropzone",
        "empty", "field", "hero-button", "icon", "input",
        "input-group", "input-otp", "item", "kbd", "label",
        "living-link", "marker", "message", "message-scroller", "meter",
        "native-select", "number-input", "pagination", "pattern-background", "presence",
        "progress", "radio-group", "rating", "reading-trail", "resizable",
        "scroll-area", "search-highlight", "separator", "shape", "sidebar",
        "skeleton", "slider", "spinner", "surface", "switch",
        "table", "tabs", "textarea", "theme-scope", "theme-toggle",
        "toggle", "toggle-group", "typography",
    }),
    "organisms": frozenset({
        "assembly-part", "agent-chat", "bento-builder", "data-table", "organism-assembly",
        "organism-composition", "activity-feed", "milestone-path", "questionnaire",
        "bento-grid", "swapy", "tree", "carousel",
    }),
    "overlays": frozenset({
        "linear-modal", "motion-drawer", "alert-dialog", "combobox", "command",
        "context-menu", "date-picker", "dialog", "drawer", "dropdown-menu",
        "hover-card", "menubar", "navigation-menu", "popover", "select",
        "sheet", "toast", "tooltip", "multi-select", "item-adornment", "appearance",
    }),
    "charts": frozenset({"chart"}),
    "effects": frozenset({
        "semantic-bloom", "image-masking", "article-headings", "dither-dissolve",
        "wave-wipe", "grain-dissolve", "option-wheel", "accordion-gallery",
        "infinite-spiral", "meta-balls", "image-trail", "strands", "click-spark",
        "ghost-cursor", "magic-rings", "target-cursor", "orbit-images", "pixel-swap",
        "swarm-cursor", "elastic-mesh", "ripple-distortion", "scroll-expand",
        "zoom-words", "caret-swap", "word-stream", "variable-proximity",
        "scroll-reveal", "falling-text", "warp-text", "particle-text",
        "typography-vortex", "word-relay", "text-reveal", "text-ribbon",
        "ambient-background", "marquee", "shape-artwork", "scroll-organism",
        "depth-background", "float-layer", "writing-caret", "guided-pointer",
    }),
    "webgl": frozenset({
        "portal-field", "preview", "pigment-field", "contour-field",
        "glyph-sculpture", "sculpture-orbit", "shape-scene", "glass-sculpture",
    }),
}


BASE_SCOPE = '@scope (:root, [data-slot="theme-scope"], [data-slot="toast"])'
DARK_SCOPE = (
    '@scope (:root[data-mode="dark"], [data-slot="theme-scope"][data-mode="dark"], '
    '[data-slot="toast"][data-mode="dark"]) to ([data-slot="theme-scope"][data-mode="light"], '
    '[data-slot="toast"][data-mode="light"])'
)
DARK_PREFIX = re.compile(r'(:root)?\[data-mode="dark"\](?=[\s>+~]|$)')
GLOBAL_ROOT_SELECTOR = re.compile(r'(?<![-\w])html(?![-\w])|::view-transition')
SCOPE_ROOT_PREFIX = re.compile(r':root(?=(?:\[(?:data-mode|data-flow="off")\])?[\s>+~])')
GROUP_RULE = re.compile(r"@(?:media|supports|container|layer|starting-style)\b", re.I)
CONTAINER_CHECK_GROUP_RULE = re.compile(
    r"@(?:media|supports|container|layer|starting-style|scope)\b", re.I
)
INLINE_SIZE_CONTAINER = re.compile(
    r"(?<![-\w])(?:container-type\s*:\s*inline-size|container\s*:[^;]*\binline-size)\b",
    re.I,
)
INLINE_SIZING_DECL = re.compile(r"(?<![-\w])(?:width|inline-size|flex|flex-basis)\s*:", re.I)
WHITESPACE = re.compile(r"\s+")
# Rules that declare inline-size containment without their own width/inline-size/flex/flex-basis:
# - `.v-bento__tile:has(> .v-bento__label)`: grid cell stretched by `.v-bento` column tracks.
# - `.v-number-input__field`: grid area child sized by `.v-number-input` column tracks.
# - `.v-preview`: grid container block used inside layout slots rather than shrink-wrap flex rows.
CONTAINER_INLINE_SIZE_EXEMPT = frozenset({
    ".v-bento__tile:has(> .v-bento__label)",
    ".v-number-input__field",
    ".v-preview",
})
TRIVIA = re.compile(r"(?:\s|/\*.*?\*/)*", re.S)
CSS_TOKEN = re.compile(r"""/\*.*?\*/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\\.|[()\[\]{},;]""", re.S)


def css_delimiters(text):
    """Yield structural punctuation outside comments, strings, functions and attributes."""
    depth = 0
    for match in CSS_TOKEN.finditer(text):
        token = match[0]
        if token in ("(", "["):
            depth += 1
        elif token in (")", "]"):
            depth -= 1
        elif not depth and token in ("{", "}", ",", ";"):
            yield match.start(), token


def scope_rule_chunks(header, block, commas):
    start = TRIVIA.match(header).end()
    if header.startswith("@", start):
        if GROUP_RULE.match(header, start):
            nested = scope_chunks(block[1:-1])
            # Keep media rules in source order when they share a scope with adjacent rules.
            if nested and header.startswith("@media", start):
                kind = nested[0][0]
                if kind != "raw" and all(k == kind or not text.strip() for k, text in nested):
                    return [(kind, header + "{" + "".join(s for _, s in nested) + "}")]
            return [("raw", header + "{" + emit_scoped_chunks(nested) + "}")]
        return [("raw", header + block)]

    raw_sels, base_sels, dark_sels = [], [], []
    offset = start
    for end in [*commas, len(header)]:
        selector = header[offset:end].strip()
        offset = end + 1
        sel_start = TRIVIA.match(selector).end()
        prefix = DARK_PREFIX.match(selector, sel_start)
        if prefix:
            # Preserve the original specificity of both root-qualified and bare selectors.
            root = ':scope[data-mode="dark"]' if prefix[1] else ':scope'
            dark_sels.append(selector[:prefix.start()] + root + selector[prefix.end():])
        elif GLOBAL_ROOT_SELECTOR.search(selector):
            raw_sels.append(selector)
        elif ":root" in selector:
            root_prefix = SCOPE_ROOT_PREFIX.match(selector, sel_start)
            if root_prefix and ":root" not in selector[root_prefix.end():]:
                base_sels.append(selector[:root_prefix.start()] + ":scope" + selector[root_prefix.end():])
            else:
                raw_sels.append(selector)
        else:
            base_sels.append(selector)

    lead = header[:start]
    chunks = []
    for kind, sels in (("raw", raw_sels), ("base", base_sels), ("dark", dark_sels)):
        if sels:
            chunks.append((kind, lead + ", ".join(sels) + " " + block))
            lead = "\n"
    return chunks


def emit_scoped_chunks(chunks):
    merged = []
    for kind, body in chunks:
        if merged and merged[-1][0] == kind:
            merged[-1] = (kind, merged[-1][1] + body)
        else:
            merged.append((kind, body))
    output = []
    for kind, body in merged:
        if kind == "raw":
            output.append(body)
        elif kind == "base":
            output.append(f"{BASE_SCOPE} {{\n{body.strip()}\n}}\n")
        else:
            output.append(f"{DARK_SCOPE} {{\n{body.strip()}\n}}\n")
    return "".join(output)


def scope_chunks(text):
    """Split normal, dark and unscoped rules without changing their order."""
    chunks = []
    start = depth = 0
    commas = []
    for pos, token in css_delimiters(text):
        if token == "{":
            if depth == 0:
                opening = pos
            depth += 1
        elif token == "}":
            depth -= 1
            if depth == 0:
                chunks.extend(scope_rule_chunks(text[start:opening], text[opening:pos + 1], commas))
                start = pos + 1
                commas = []
        elif depth == 0:
            if token == ",":
                commas.append(pos - start)
            else:  # Statement at-rule, e.g. @layer or @import.
                chunks.append(("raw", text[start:pos + 1]))
                start = pos + 1
                commas = []
    if start < len(text):
        chunks.append(("raw", text[start:]))
    return chunks


def scope_dark_selectors(text):
    """Confine dark component rules to their nearest light boundary, including portals."""
    if '[data-mode="dark"]' not in text:
        return text
    return emit_scoped_chunks(scope_chunks(text))


def sidecar_css(path):
    # base.css in full and primitives already resets every element and both pseudos
    # in the final accessibility layer. Only omit exact copies of the upstream rules.
    slot = path.stem
    if slot == "calendar":
        reset = ('@media(prefers-reduced-motion:reduce) { [data-slot="calendar"] *, '
                 '[data-slot="calendar"] *::before, [data-slot="calendar"] *::after '
                 '{ animation-duration:0s; transition-duration:0s; } }')
    elif slot == "multi-select":
        reset = ('@media (prefers-reduced-motion:reduce) { .v-multi-select *, .v-multi-select__popover * '
                 '{ transition-duration:0s; animation-duration:0s; } }')
    else:
        reset = f"""@media (prefers-reduced-motion: reduce) {{
  [data-slot="{slot}"],
  [data-slot^="{slot}-"],
  [data-slot="{slot}"]::before,
  [data-slot="{slot}"]::after,
  [data-slot^="{slot}-"]::before,
  [data-slot^="{slot}-"]::after {{
    animation-duration: 0s;
    animation-iteration-count: 1;
    transition-duration: 0s;
    scroll-behavior: auto;
  }}
}}"""
    return path.read_text().replace(reset + "\n", "")


def layer(name, files):
    read = sidecar_css if name == "cojeev-states" else pathlib.Path.read_text
    body = "".join(read(f).rstrip() + "\n" for f in files if f.exists())
    return f"@layer {name} {{\n{scope_dark_selectors(body)}}}\n"


def iter_style_rules(text):
    """Yield (selector, body) pairs recursively across group at-rules."""
    start = depth = opening = 0
    for pos, token in css_delimiters(text):
        if token == "{":
            if depth == 0:
                opening = pos
            depth += 1
        elif token == "}":
            depth -= 1
            if depth == 0:
                header = text[start:opening]
                body = text[opening + 1:pos]
                hdr_start = TRIVIA.match(header).end()
                if header.startswith("@", hdr_start):
                    if CONTAINER_CHECK_GROUP_RULE.match(header, hdr_start):
                        yield from iter_style_rules(body)
                else:
                    yield header, body
                start = pos + 1
        elif depth == 0 and token == ";":
            start = pos + 1


def check_inline_size_containers(styles_dir=STYLES):
    problems = []
    for path in sorted(pathlib.Path(styles_dir).glob("*.css")):
        clean = CSS_COMMENT.sub("", path.read_text())
        for selector, body in iter_style_rules(clean):
            if not INLINE_SIZE_CONTAINER.search(body):
                continue
            norm = WHITESPACE.sub(" ", selector).strip()
            if norm in CONTAINER_INLINE_SIZE_EXEMPT:
                continue
            if not INLINE_SIZING_DECL.search(body):
                problems.append(f"{path.name}: {norm}")
    if problems:
        sys.exit(
            "inline-size container missing explicit width/inline-size/flex/flex-basis: "
            + "; ".join(problems)
        )


def normalize_css(text):
    text = BOOLEAN.sub(r'[\1="true"]', text)
    return BACKDROP_ORDER.sub(r"\3\4\n\1\2", text)


def load_order():
    order = (STYLES / "order.txt").read_text().split()
    known = {*order, *FOUNDATION}
    stray = [f.name for f in STYLES.glob("*.css") if f.name.removesuffix(".css").removesuffix(".base") not in known]
    if stray:
        sys.exit(f"not in styles/order.txt: {', '.join(sorted(stray))}")

    stem_to_tiers = {}
    for tier, stems in TIER_STEMS.items():
        for stem in stems:
            stem_to_tiers.setdefault(stem, []).append(tier)
    duplicates = sorted(f"{stem} ({', '.join(tiers)})" for stem, tiers in stem_to_tiers.items() if len(tiers) > 1)
    if duplicates:
        sys.exit(f"TIER_STEMS has duplicate stems across tiers: {', '.join(duplicates)}")

    order_set = set(order)
    all_tier_stems = set(stem_to_tiers)
    unknown = sorted(all_tier_stems - order_set)
    if unknown:
        sys.exit(f"TIER_STEMS names unknown styles not in order.txt: {', '.join(unknown)}")
    unassigned = sorted(order_set - all_tier_stems)
    if unassigned:
        sys.exit(f"styles in order.txt not assigned to any tier in TIER_STEMS: {', '.join(unassigned)}")

    mod_tiers = {
        mod_name.replace("_", "-"): feature
        for feature, mod_name in UI_MOD_RE.findall(UI_MOD.read_text())
    }
    for tier in TIER_STEMS:
        tier_ui_mod = ROOT / "crates" / f"ariadyne-{tier}" / "src" / "ui" / "mod.rs"
        if tier_ui_mod.exists():
            for mod_name in TIER_MOD_RE.findall(tier_ui_mod.read_text()):
                stem = mod_name.replace("_", "-")
                if stem in mod_tiers and mod_tiers[stem] != tier:
                    sys.exit(
                        f"CSS tier / Cargo feature mismatch: {stem} declared in both "
                        f"{mod_tiers[stem]} and ariadyne-{tier}"
                    )
                mod_tiers[stem] = tier
    mismatches = []
    for stem in order:
        if stem in NON_MODULE_STEMS:
            continue
        expected_tier = stem_to_tiers[stem][0]
        actual_feature = mod_tiers.get(stem)
        if actual_feature is None:
            mismatches.append(f"{stem} (TIER_STEMS={expected_tier}, missing from ui/mod.rs)")
        elif actual_feature != expected_tier:
            mismatches.append(f"{stem} (TIER_STEMS={expected_tier}, ui/mod.rs={actual_feature})")
    if mismatches:
        sys.exit(f"CSS tier / Cargo feature mismatch: {', '.join(mismatches)}")

    dir_selectors = [
        f.name
        for f in sorted(STYLES.glob("*.css"))
        if ":dir(" in CSS_COMMENT.sub("", f.read_text())
    ]
    if dir_selectors:
        sys.exit(f"forbidden :dir(...) selector in styles/: {', '.join(dir_selectors)}")

    check_inline_size_containers()

    return order


def bundle_full(order):
    text = (
        "/* Generated by `just css`; edit styles/ instead. */\n"
        # Upstream's order. Later layers win, and unlayered application CSS beats them all.
        + LAYER_DECL
        + (STYLES / "fonts.css").read_text()
        + (STYLES / "tokens.css").read_text()
        + (STYLES / "preflight.css").read_text()
        + (STYLES / "base.css").read_text()
        + layer("utilities", [STYLES / f"{n}.base.css" for n in order])
        + layer("cojeev-states", [STYLES / f"{n}.css" for n in order])
        + layer("cojeev-flow", [STYLES / "flow-press.css"])
        + layer("cojeev-morph", [STYLES / "morph.css"])
    )
    return normalize_css(text)


def bundle_tiers(order):
    by_tier = {tier: [n for n in order if n in stems] for tier, stems in TIER_STEMS.items()}
    outputs = {}
    outputs[ASSETS / "ariadyne-primitives.css"] = normalize_css(
        "/* Generated by `just css` (tier: primitives); edit styles/ instead. */\n"
        + LAYER_DECL
        + (STYLES / "fonts.css").read_text()
        + (STYLES / "tokens.css").read_text()
        + (STYLES / "preflight.css").read_text()
        + (STYLES / "base.css").read_text()
        + layer("utilities", [STYLES / f"{n}.base.css" for n in by_tier["primitives"]])
        + layer("cojeev-states", [STYLES / f"{n}.css" for n in by_tier["primitives"]])
        + layer("cojeev-flow", [STYLES / "flow-press.css"])
        + layer("cojeev-morph", [STYLES / "morph.css"])
    )
    for tier in TIER_STEMS:
        if tier == "primitives":
            continue
        stems = by_tier[tier]
        outputs[ASSETS / f"ariadyne-{tier}.css"] = normalize_css(
            f"/* Generated by `just css` (tier: {tier}); edit styles/ instead. */\n"
            + LAYER_DECL
            + layer("utilities", [STYLES / f"{n}.base.css" for n in stems])
            + layer("cojeev-states", [STYLES / f"{n}.css" for n in stems])
        )
    return outputs


def edited_sidecars():
    if not UPSTREAM.is_dir():
        return []
    ours = (f for f in STYLES.glob("*.css") if not f.name.endswith(".base.css"))
    return [
        f.name
        for f in sorted(ours)
        if not f.read_text().startswith("/* deviates:")
        and (UPSTREAM / f.name).exists()
        and f.read_bytes() != (UPSTREAM / f.name).read_bytes()
    ]


def main():
    order = load_order()
    outputs = {BUNDLE: bundle_full(order), **bundle_tiers(order)}
    edited = edited_sidecars()
    if "--check" not in sys.argv:
        if edited:
            sys.exit(f"differs from upstream without a `/* deviates: */` line: {', '.join(edited)}")
        for path, text in outputs.items():
            path.write_text(text)
        return
    problems = []
    for path, text in outputs.items():
        if not path.exists() or path.read_text() != text:
            rel = path.relative_to(CRATE)
            problems.append(f"{rel} is stale; run `just css`")
    if edited:
        problems.append(f"differs from upstream without a `/* deviates: */` line: {', '.join(edited)}")
    sys.exit("\n".join(problems) or 0)


if __name__ == "__main__":
    main()
