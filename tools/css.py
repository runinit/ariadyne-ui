#!/usr/bin/env python3
"""Bundle crates/ariadyne-ui/styles into assets/ariadyne*.css. `--check` verifies instead of writing.

For each component in order.txt:
    <name>.base.css  base layout/variant rules emitted in `@layer ariadyne-base`
    <name>.css       state, interaction, and theme rules emitted in `@layer cojeev-states`

Dioxus writes `data-disabled="false"` for false Rust booleans, so the bundle narrows bare
boolean selectors: `[data-disabled]` becomes `[data-disabled="true"]`.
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
FOUNDATION = ("fonts", "tokens", "preflight", "base", "flow-press", "morph")
LAYER_DECL = "@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;\n"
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
        "avatar", "badge", "blocks", "border-beam", "bottom-nav", "breadcrumb",
        "bubble", "bulk-action-bar", "button", "button-group", "buy-me-coffee", "calendar",
        "card", "checkbox", "circuit-board", "code-block", "code-comparison",
        "collapsible", "color-contrast", "color-field", "color-swatch", "color-swatch-picker",
        "control-appearance", "density", "direction", "dock", "dropzone",
        "empty", "field", "hero-button", "hold-button", "icon", "input",
        "input-group", "input-otp", "item", "kbd", "label", "layout",
        "living-link", "marker", "message", "message-scroller", "meter",
        "native-select", "number-input", "pagination", "pattern-background", "presence",
        "progress", "radio-group", "rating", "reading-trail", "resizable",
        "scroll-area", "search-highlight", "separator", "shape", "sidebar",
        "skeleton", "slider", "spinner", "surface", "switch",
        "table", "tabs", "textarea", "theme-scope", "theme-toggle",
        "toggle", "toggle-group", "toolbar", "typography",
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
    "grid": frozenset({"editable-grid"}),
    "workflow-editor": frozenset({"workflow-editor"}),
}
OPT_IN_TIERS = frozenset({"grid", "workflow-editor"})


BASE_SCOPE = '@scope (:root, [data-slot="theme-scope"], [data-slot="toast"])'
DARK_SCOPE = (
    '@scope (:root[data-mode="dark"], [data-slot="theme-scope"][data-mode="dark"], '
    '[data-slot="toast"][data-mode="dark"]) to ([data-slot="theme-scope"][data-mode="light"], '
    '[data-slot="toast"][data-mode="light"])'
)
EMBEDDED_ROOT = '[data-ariadyne-root], [data-slot="theme-scope"], [data-slot="toast"]'
EMBEDDED_ROOT_WHERE = f":where({EMBEDDED_ROOT})"
EMBEDDED_BASE_SCOPE = f"@scope ({EMBEDDED_ROOT})"
EMBEDDED_DARK_SCOPE = (
    '@scope ([data-ariadyne-root][data-mode="dark"], '
    '[data-slot="theme-scope"][data-mode="dark"], '
    '[data-slot="toast"][data-mode="dark"]) to '
    '([data-ariadyne-root][data-mode="light"], '
    '[data-slot="theme-scope"][data-mode="light"], '
    '[data-slot="toast"][data-mode="light"])'
)
DARK_PREFIX = re.compile(r'(:root)?\[data-mode="dark"\](?=[\s>+~]|$)')
GLOBAL_ROOT_SELECTOR = re.compile(r'(?<![-\w])html(?![-\w])|::view-transition')
SCOPE_ROOT_PREFIX = re.compile(
    r':root(?=(?:\[(?:data-mode|data-flow="off")\]|\.-doc-hidden)?[\s>+~])'
)
EMBEDDED_SCOPE_ROOT_PREFIX = re.compile(
    r':root(?=(?:\[(?:data-mode(?:="[^"]*")?|data-flow(?:="[^"]*")?|data-flow-hover(?:="[^"]*")?)\]'
    r'|:not\(\[data-flow-hover="off"\]\)'
    r'|\.-doc-hidden)*[\s>+~])'
)
EMBEDDED_DROP_SELECTOR = re.compile(
    r'::view-transition|\bhtml\[data-page-scrollbar(?:-pending|="mounted")\]'
)
EMBEDDED_HTML_POLICY = re.compile(r'(?<![-\w])html(?=\[data-scrollbar-policy="cojeev"\])')
EMBEDDED_BARE_ROOT = re.compile(r'^:root$')
EMBEDDED_HEADER_TOKEN = re.compile(r'/\*.*?\*/|:root(?![-\w])', re.S)
GROUP_RULE = re.compile(r"@(?:media|supports|container|layer|starting-style)\b", re.I)
LIFTABLE_GROUP_RULE = re.compile(r"@(?:media|supports|container|starting-style)\b", re.I)
DECLARATIVE_ATRULE = re.compile(r"@(?:keyframes|property|font-face)\b", re.I)
POST_DARK_SEL = re.compile(
    r':scope|\[data-mode|:disabled|\[aria-disabled|\[aria-invalid|svg\.v-morph|\[data-surface-cut'
)
DECL_PROP = re.compile(r"(?:^|[;{\s])([a-zA-Z-]+|--[a-zA-Z0-9-]+)\s*:")
SHORTHAND_PREFIXES = (
    "background", "border", "outline", "padding", "margin", "inset", "font",
    "transition", "animation", "overflow", "text-decoration", "flex", "grid",
    "gap", "scroll", "mask", "-webkit-mask",
)
RM_HEADER = re.compile(r"@media\s*\(\s*prefers-reduced-motion\s*:\s*reduce\s*\)$", re.I)
PURE_REDUCED_MOTION_DECLS = {
    "animation-duration": frozenset({"0s", "0ms", "0"}),
    "animation-iteration-count": frozenset({"1"}),
    "transition-duration": frozenset({"0s", "0ms", "0"}),
    "scroll-behavior": frozenset({"auto"}),
    "animation": frozenset({"none"}),
    "transition": frozenset({"none"}),
}
EMBEDDED_IS_BODY = re.compile(r":is\(\s*body\s*,\s*")
LAYER_OR_ROOT_RE = re.compile(r"@layer\b|:root(?![-\w])", re.I)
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


def root_prop(prop):
    if prop.endswith("radius"):
        return prop
    for prefix in SHORTHAND_PREFIXES:
        if prop == prefix or prop.startswith(prefix + "-"):
            return prefix
    return prop


def chunk_header_and_props(chunk_text):
    idx = TRIVIA.match(chunk_text).end()
    for pos, tok in css_delimiters(chunk_text[idx:]):
        if tok == "{":
            header = chunk_text[idx:idx + pos].strip()
            body = CSS_COMMENT.sub("", chunk_text[idx + pos:])
            props = {
                m[1].lower()
                for m in DECL_PROP.finditer(body)
                if m[1].lower() not in ("http", "https", "data")
            }
            return header, props
    return "", set()


def scope_rule_chunks(header, block, commas, embedded=False):
    start = TRIVIA.match(header).end()
    if header.startswith("@", start):
        if DECLARATIVE_ATRULE.match(header, start):
            return [("atrule", header + block)]
        if GROUP_RULE.match(header, start):
            nested = scope_chunks(block[1:-1], embedded=embedded)
            if embedded and not any(k not in ("raw", "atrule") or s.strip() for k, s in nested):
                return []
            # Keep liftable group rules in source order when they share a scope with adjacent rules.
            if nested and LIFTABLE_GROUP_RULE.match(header, start):
                non_empty = [(k, s) for k, s in nested if s.strip()]
                if non_empty:
                    kind = non_empty[0][0]
                    if kind in ("base", "dark") and all(k == kind for k, _ in non_empty):
                        return [(kind, header + "{" + "".join(s for _, s in nested) + "}")]
            return [("raw", header + "{" + emit_scoped_chunks(nested, embedded=embedded) + "}")]
        return [("raw", header + block)]

    raw_sels, base_sels, dark_sels = [], [], []
    offset = start
    for end in [*commas, len(header)]:
        selector = header[offset:end].strip()
        offset = end + 1
        sel_start = TRIVIA.match(selector).end()
        sel_body = selector[sel_start:]
        if embedded and EMBEDDED_DROP_SELECTOR.search(sel_body):
            continue
        prefix = DARK_PREFIX.match(selector, sel_start)
        if prefix:
            # Preserve the original specificity of both root-qualified and bare selectors.
            root = ':scope[data-mode="dark"]' if prefix[1] else ':scope'
            dark_sels.append(selector[:prefix.start()] + root + selector[prefix.end():])
        elif embedded and EMBEDDED_BARE_ROOT.match(sel_body):
            raw_sels.append(selector[:sel_start] + EMBEDDED_ROOT_WHERE)
        elif embedded and EMBEDDED_HTML_POLICY.search(sel_body):
            rewritten = EMBEDDED_HTML_POLICY.sub(":scope", selector)
            base_sels.append(EMBEDDED_IS_BODY.sub(":is(", rewritten))
        elif GLOBAL_ROOT_SELECTOR.search(selector):
            if embedded:
                sys.exit(f"unscoped global selector in embedded CSS: {sel_body}")
            raw_sels.append(selector)
        elif ":root" in selector:
            root_pat = EMBEDDED_SCOPE_ROOT_PREFIX if embedded else SCOPE_ROOT_PREFIX
            root_prefix = root_pat.match(selector, sel_start)
            if root_prefix and ":root" not in selector[root_prefix.end():]:
                base_sels.append(selector[:root_prefix.start()] + ":scope" + selector[root_prefix.end():])
            else:
                if embedded:
                    sys.exit(f"unscoped :root selector in embedded CSS: {sel_body}")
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


def emit_scoped_chunks(chunks, embedded=False):
    base_scope = EMBEDDED_BASE_SCOPE if embedded else BASE_SCOPE
    dark_scope = EMBEDDED_DARK_SCOPE if embedded else DARK_SCOPE
    merged = []
    for kind, body in chunks:
        if merged and merged[-1][0] == kind:
            merged[-1] = (kind, merged[-1][1] + body)
        else:
            merged.append((kind, body))
    output = []
    for kind, body in merged:
        if kind in ("raw", "atrule"):
            output.append(body)
        elif kind == "base":
            output.append(f"{base_scope} {{\n{body.strip()}\n}}\n")
        else:
            output.append(f"{dark_scope} {{\n{body.strip()}\n}}\n")
    return "".join(output)


def scope_chunks(text, embedded=False):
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
                chunks.extend(
                    scope_rule_chunks(text[start:opening], text[opening:pos + 1], commas, embedded=embedded)
                )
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


def scope_dark_selectors(text, embedded=False):
    """Confine dark component rules to their nearest light boundary, including portals."""
    if not embedded and '[data-mode="dark"]' not in text:
        return text
    return emit_scoped_chunks(scope_chunks(text, embedded=embedded), embedded=embedded)


def is_pure_reduced_motion_block(body):
    clean = CSS_COMMENT.sub("", body)
    start = depth = opening = 0
    saw_rule = saw_decl = False
    for pos, tok in css_delimiters(clean):
        if tok == "{":
            if depth == 0:
                opening = pos
            depth += 1
        elif tok == "}":
            depth -= 1
            if depth == 0:
                sel = clean[start:opening].strip()
                # View-transition pseudo-elements live outside base.css's universal reset.
                if not sel or sel.startswith("@") or "::view-transition" in sel.lower():
                    return False
                inner = clean[opening + 1:pos].strip()
                if not inner:
                    return False
                for decl in inner.split(";"):
                    decl = decl.strip()
                    if not decl:
                        continue
                    if ":" not in decl:
                        return False
                    prop, val = decl.split(":", 1)
                    prop = prop.strip().lower()
                    val = val.strip().lower()
                    if prop not in PURE_REDUCED_MOTION_DECLS or val not in PURE_REDUCED_MOTION_DECLS[prop]:
                        return False
                    saw_decl = True
                saw_rule = True
                start = pos + 1
        elif depth == 0 and tok == ";":
            return False
    return saw_rule and saw_decl and not clean[start:].strip()


def sidecar_css(path):
    # base.css in full and primitives already resets every element and both pseudos
    # in the final accessibility layer. Omit blocks made solely of pure reset declarations.
    text = path.read_text()
    out = []
    start = depth = opening = keep_from = 0
    for pos, tok in css_delimiters(text):
        if tok == "{":
            if depth == 0:
                opening = pos
            depth += 1
        elif tok == "}":
            depth -= 1
            if depth == 0:
                header = text[start:opening]
                hstart = TRIVIA.match(header).end()
                hdr = WHITESPACE.sub(" ", header[hstart:].strip())
                if RM_HEADER.match(hdr) and is_pure_reduced_motion_block(text[opening + 1:pos]):
                    out.append(text[keep_from:start + hstart])
                    end = pos + 1
                    if end < len(text) and text[end] == "\n":
                        end += 1
                    keep_from = end
                start = pos + 1
        elif depth == 0 and tok == ";":
            start = pos + 1
    out.append(text[keep_from:])
    return "".join(out)


def layer(name, files, embedded=False):
    read = sidecar_css if name == "cojeev-states" else pathlib.Path.read_text
    base_scope = EMBEDDED_BASE_SCOPE if embedded else BASE_SCOPE
    dark_scope = EMBEDDED_DARK_SCOPE if embedded else DARK_SCOPE

    parsed = []
    layer_has_scope_base = embedded
    for f in files:
        if not f.exists():
            continue
        text = read(f).rstrip() + "\n"
        if not embedded and '[data-mode="dark"]' not in text:
            parsed.append(("plain", text))
            continue
        chunks = scope_chunks(text, embedded=embedded)
        has_bare_dark_scope = any(
            k == "dark" and re.search(r':scope(?!\[data-mode="dark"\])', chunk_header_and_props(b)[0])
            for k, b in chunks
        )
        seen_dark = False
        seen_dark_roots = set()
        has_base_post = False
        classified = []
        for k, b in chunks:
            if not b.strip():
                continue
            if k == "dark":
                seen_dark = True
                seen_dark_roots |= {root_prop(p) for p in chunk_header_and_props(b)[1]}
                classified.append(("dark", b))
            elif k == "base" and seen_dark:
                hdr, props = chunk_header_and_props(b)
                prop_roots = {root_prop(p) for p in props}
                if (
                    POST_DARK_SEL.search(hdr)
                    or (hdr.startswith("@") and POST_DARK_SEL.search(b))
                    or (prop_roots & seen_dark_roots)
                ):
                    has_base_post = True
                    classified.append(("base_post", b))
                else:
                    classified.append(("base", b))
            else:
                classified.append((k, b))
        file_has_scope_base = (
            embedded
            or has_base_post
            or has_bare_dark_scope
            or any(k == "base" and ":scope" in b for k, b in classified)
        )
        if file_has_scope_base:
            layer_has_scope_base = True
        parsed.append(("scoped", classified, file_has_scope_base))

    atrules, pre_raw, base, dark, base_post, post_raw = [], [], [], [], [], []
    for entry in parsed:
        if entry[0] == "plain":
            text = entry[1]
            clean = CSS_COMMENT.sub("", text)
            if LAYER_OR_ROOT_RE.search(clean):
                post_raw.append(text)
            elif layer_has_scope_base:
                base.append(text)
            else:
                pre_raw.append(text)
            continue
        _, classified, file_has_scope_base = entry
        for k, b in classified:
            if k == "atrule":
                atrules.append(b)
            elif k == "raw":
                post_raw.append(b)
            elif k == "dark":
                dark.append(b)
            elif k == "base_post":
                base_post.append(b)
            elif k == "base":
                if file_has_scope_base:
                    base.append(b)
                else:
                    pre_raw.append(b)

    out = [s.rstrip() + "\n" for s in atrules]
    out.extend(s.rstrip() + "\n" for s in pre_raw)
    if base:
        out.append(f"{base_scope} {{\n" + "\n".join(s.strip() for s in base) + "\n}\n")
    if dark:
        out.append(f"{dark_scope} {{\n" + "\n".join(s.strip() for s in dark) + "\n}\n")
    if base_post:
        out.append(f"{base_scope} {{\n" + "\n".join(s.strip() for s in base_post) + "\n}\n")
    out.extend(s.rstrip() + "\n" for s in post_raw)
    return f"@layer {name} {{\n{''.join(out)}}}\n"


def embedded_tokens_css():
    """Rewrite :root token blocks onto Ariadyne scopes so host :root vars are never overwritten."""
    def rewrite_header(header):
        return EMBEDDED_HEADER_TOKEN.sub(
            lambda m: m[0] if m[0].startswith("/*") else EMBEDDED_ROOT_WHERE,
            header,
        )

    def transform(src):
        out = []
        start = depth = opening = 0
        for pos, token in css_delimiters(src):
            if token == "{":
                if depth == 0:
                    opening = pos
                depth += 1
            elif token == "}":
                depth -= 1
                if depth == 0:
                    header = src[start:opening]
                    body = src[opening + 1:pos]
                    hdr_start = TRIVIA.match(header).end()
                    if header.startswith("@", hdr_start):
                        out.append(header + "{" + transform(body) + "}")
                    else:
                        out.append(rewrite_header(header) + "{" + body + "}")
                    start = pos + 1
            elif depth == 0 and token == ";":
                out.append(src[start:pos + 1])
                start = pos + 1
        if start < len(src):
            out.append(src[start:])
        return "".join(out)

    return transform((STYLES / "tokens.css").read_text())


def embedded_base_css():
    """Scoped replacement for preflight.css + base.css leaving host elements untouched.

    Element resets target `:where([data-slot], [data-slot] *)` inside `@scope` so plain host
    markup outside `<AriadyneRoot>` (and even slotted directly inside `<AriadyneRoot>` outside
    any `[data-slot]` component) keeps host typography, borders, and controls intact.
    """
    slot = ":where([data-slot], [data-slot] *)"
    return f"""/* Scoped embedded base: replaces global preflight.css and document-level base.css. */
@layer base {{
  {EMBEDDED_BASE_SCOPE} {{
    :scope {{
      color: var(--foreground);
      font-family: var(--font-text);
      font-size: var(--fs-body);
      line-height: var(--lh-body);
      font-weight: var(--fw-body);
      -webkit-font-smoothing: antialiased;
      text-rendering: optimizeLegibility;
      box-sizing: border-box;
    }}
    {slot}, {slot}::before, {slot}::after, {slot}::backdrop, {slot}::file-selector-button {{
      box-sizing: border-box;
      margin: 0;
      padding: 0;
      border: 0 solid;
    }}
    {slot}:where(hr) {{ height: 0; color: inherit; border-top-width: 1px; }}
    {slot}:where(abbr:where([title])) {{ -webkit-text-decoration: underline dotted; text-decoration: underline dotted; }}
    {slot}:where(h1, h2, h3, h4, h5, h6) {{ font-size: inherit; font-weight: inherit; margin: 0; }}
    {slot}:where(h1, h2, h3, h4) {{ text-wrap: balance; }}
    {slot}:where(p) {{ text-wrap: pretty; }}
    {slot}:where(h1, h2, h3, h4, p, figure, ul, ol) {{ margin: 0; }}
    {slot}:where(b, strong) {{ font-weight: bolder; }}
    {slot}:where(code, kbd, samp, pre) {{ font-family: var(--font-mono); font-size: 1em; }}
    {slot}:where(small) {{ font-size: 80%; }}
    {slot}:where(sub, sup) {{ font-size: 75%; line-height: 0; position: relative; vertical-align: baseline; }}
    {slot}:where(sub) {{ bottom: -0.25em; }}
    {slot}:where(sup) {{ top: -0.5em; }}
    {slot}:where(table) {{ text-indent: 0; border-color: inherit; border-collapse: collapse; }}
    {slot}:where(progress) {{ vertical-align: baseline; }}
    {slot}:where(summary) {{ display: list-item; }}
    {slot}:where(ol, ul, menu) {{ list-style: none; }}
    {slot}:where(img, svg, video, canvas, audio, iframe, embed, object) {{ display: block; vertical-align: middle; }}
    {slot}:where(img, svg, video) {{ max-width: 100%; }}
    {slot}:where(img, video) {{ height: auto; }}
    {slot}:where(button, input, select, optgroup, textarea), {slot}::file-selector-button {{
      font: inherit;
      font-feature-settings: inherit;
      font-variation-settings: inherit;
      letter-spacing: inherit;
      color: inherit;
      border-radius: 0;
      background-color: transparent;
      opacity: 1;
    }}
    {slot}:where(button) {{ background: none; border: 0; padding: 0; cursor: pointer; }}
    {slot}:where(button, input:where([type="button"], [type="reset"], [type="submit"])), {slot}::file-selector-button {{ appearance: button; }}
    {slot}:where(select:is([multiple], [size])) optgroup {{ font-weight: bolder; }}
    {slot}:where(select:is([multiple], [size])) optgroup option {{ padding-inline-start: 20px; }}
    {slot}::file-selector-button {{ margin-inline-end: 4px; }}
    {slot}::placeholder {{ opacity: 1; }}
    @supports (not (-webkit-appearance: -apple-pay-button)) or (contain-intrinsic-size: 1px) {{
      {slot}::placeholder {{
        color: currentcolor;
        @supports (color: color-mix(in lab, red, red)) {{
          color: color-mix(in oklab, currentcolor 50%, transparent);
        }}
      }}
    }}
    {slot}:where(textarea) {{ resize: vertical; }}
    {slot}:where(a) {{ color: var(--foreground); text-underline-offset: 2px; }}
    {slot}:where(a:any-link) {{ text-decoration-line: underline; }}
    {slot}:where(a:hover) {{ color: var(--v-text-2); }}
    {slot}:where(a[href], area[href], summary, label[for], label:has(input), select, input:is([type="checkbox"], [type="radio"], [type="range"], [type="button"], [type="submit"], [type="reset"], [type="file"]), [role="button"], [role="checkbox"], [role="radio"], [role="switch"], [role="tab"], [role="option"], [role="menuitem"], [role="menuitemcheckbox"], [role="menuitemradio"]) {{ cursor: pointer; }}
    :where(button, a[href], summary, [role="button"], [role="tab"], [role^="menuitem"], [role="option"], [role="checkbox"], [role="radio"], [role="switch"])
      :where([data-slot="icon"][aria-hidden="true"], [data-slot="animated-icon"]:has([data-slot="icon"][aria-hidden="true"]), [data-slot="shape"][aria-hidden="true"], [data-slot="state-chevron"][aria-hidden="true"]) {{ pointer-events: none; }}
    :where([data-slot]) {{ -webkit-tap-highlight-color: initial; }}
    :where([popover="manual"]) {{ -webkit-tap-highlight-color: transparent; color: var(--popover-foreground); }}
    {slot}:focus-visible {{ outline: 2px solid var(--ring); outline-offset: 2px; border-radius: var(--r-sm); }}
    {slot}::selection {{ background: var(--v-pink); color: var(--ink-fixed); }}
  }}
}}
@layer components {{
  {EMBEDDED_BASE_SCOPE} {{
    .v-body-2 {{ font-size: var(--fs-body); line-height: 1.5; color: var(--muted-foreground); }}
    .v-meta {{ font-size: var(--fs-meta); line-height: 1.3; color: var(--muted-foreground); }}
    .v-id {{ font-variant-numeric: tabular-nums; letter-spacing: .02em; }}
    .v-icon {{ width: var(--icon-md); height: var(--icon-md); flex: none; stroke-width: var(--icon-stroke); fill: none; }}
  }}
}}
@layer cojeev-states {{
  {EMBEDDED_BASE_SCOPE} {{
    {slot}:is(:disabled, [aria-disabled="true"], [data-disabled]:not([data-disabled="false"])),
    {slot}:where(label:has(input:disabled)) {{ cursor: not-allowed; }}
    {slot}:is([aria-disabled="true"], [data-disabled]:not([data-disabled="false"]), label:has(input:disabled)) :where(span, svg, path) {{ cursor: inherit; }}
  }}
}}
@layer cojeev-accessibility {{
  {EMBEDDED_BASE_SCOPE} {{
    {slot}[hidden]:not([hidden="until-found"]) {{ display: none; }}
    .v-sr {{ position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0 0 0 0); clip-path: inset(50%); white-space: nowrap; border: 0; inset-inline-start: 0; inset-block-start: 0; }}
    @media (prefers-reduced-motion: reduce) {{
      {slot}, {slot}::before, {slot}::after {{ animation-duration: 0s; animation-iteration-count: 1; transition-duration: 0s; scroll-behavior: auto; }}
    }}
    :scope.-doc-hidden {slot}, :scope.-doc-hidden {slot}::before, :scope.-doc-hidden {slot}::after {{ animation-play-state: paused !important; }}
  }}
}}
"""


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
    opt_in = set().union(*(TIER_STEMS[tier] for tier in OPT_IN_TIERS))
    default_order = [n for n in order if n not in opt_in]
    text = (
        "/* Generated by `just css`; edit styles/ instead. */\n"
        # Upstream's order. Later layers win, and unlayered application CSS beats them all.
        + LAYER_DECL
        + (STYLES / "fonts.css").read_text()
        + (STYLES / "tokens.css").read_text()
        + (STYLES / "preflight.css").read_text()
        + (STYLES / "base.css").read_text()
        + layer("ariadyne-base", [STYLES / f"{n}.base.css" for n in default_order])
        + layer("cojeev-states", [STYLES / f"{n}.css" for n in default_order])
        + layer("cojeev-flow", [STYLES / "flow-press.css"])
        + layer("cojeev-morph", [STYLES / "morph.css"])
    )
    return normalize_css(text)


def bundle_embedded(stems, label=None):
    header = (
        f"/* Generated by `just css` (tier: {label}); edit styles/ instead. */\n"
        if label
        else "/* Generated by `just css` (embedded); edit styles/ instead. */\n"
    )
    text = (
        header
        + LAYER_DECL
        + (STYLES / "fonts.css").read_text()
        + embedded_tokens_css()
        + embedded_base_css()
        + layer("ariadyne-base", [STYLES / f"{n}.base.css" for n in stems], embedded=True)
        + layer("cojeev-states", [STYLES / f"{n}.css" for n in stems], embedded=True)
        + layer("cojeev-flow", [STYLES / "flow-press.css"], embedded=True)
        + layer("cojeev-morph", [STYLES / "morph.css"], embedded=True)
    )
    return normalize_css(text)


def bundle_tiers(order):
    by_tier = {tier: [n for n in order if n in stems] for tier, stems in TIER_STEMS.items()}
    opt_in = set().union(*(TIER_STEMS[tier] for tier in OPT_IN_TIERS))
    default_order = [n for n in order if n not in opt_in]
    outputs = {}
    outputs[ASSETS / "ariadyne-primitives.css"] = normalize_css(
        "/* Generated by `just css` (tier: primitives); edit styles/ instead. */\n"
        + LAYER_DECL
        + (STYLES / "fonts.css").read_text()
        + (STYLES / "tokens.css").read_text()
        + (STYLES / "preflight.css").read_text()
        + (STYLES / "base.css").read_text()
        + layer("ariadyne-base", [STYLES / f"{n}.base.css" for n in by_tier["primitives"]])
        + layer("cojeev-states", [STYLES / f"{n}.css" for n in by_tier["primitives"]])
        + layer("cojeev-flow", [STYLES / "flow-press.css"])
        + layer("cojeev-morph", [STYLES / "morph.css"])
    )
    outputs[ASSETS / "ariadyne-embedded.css"] = bundle_embedded(default_order)
    outputs[ASSETS / "ariadyne-primitives-embedded.css"] = bundle_embedded(
        by_tier["primitives"], label="primitives, embedded"
    )
    for tier in TIER_STEMS:
        if tier == "primitives":
            continue
        stems = by_tier[tier]
        outputs[ASSETS / f"ariadyne-{tier}.css"] = normalize_css(
            f"/* Generated by `just css` (tier: {tier}); edit styles/ instead. */\n"
            + LAYER_DECL
            + layer("ariadyne-base", [STYLES / f"{n}.base.css" for n in stems])
            + layer("cojeev-states", [STYLES / f"{n}.css" for n in stems])
        )
        if tier in OPT_IN_TIERS:
            outputs[ASSETS / f"ariadyne-{tier}-embedded.css"] = normalize_css(
                f"/* Generated by `just css` (tier: {tier}, embedded); edit styles/ instead. */\n"
                + LAYER_DECL
                + layer("ariadyne-base", [STYLES / f"{n}.base.css" for n in stems], embedded=True)
                + layer("cojeev-states", [STYLES / f"{n}.css" for n in stems], embedded=True)
            )
    return outputs


def main():
    order = load_order()
    outputs = {BUNDLE: bundle_full(order), **bundle_tiers(order)}
    if "--check" not in sys.argv:
        for path, text in outputs.items():
            path.write_text(text)
        return
    problems = []
    for path, text in outputs.items():
        if not path.exists() or path.read_text() != text:
            rel = path.relative_to(CRATE)
            problems.append(f"{rel} is stale; run `just css`")
    sys.exit("\n".join(problems) or 0)


if __name__ == "__main__":
    main()
