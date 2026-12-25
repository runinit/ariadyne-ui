#!/usr/bin/env python3
"""Regenerate docs/inventory.json and docs/INVENTORY.md from the pinned upstream checkout.

    python3 tools/inventory.py            rewrite both files, keeping recorded statuses
    python3 tools/inventory.py --check    fail if either file is stale
    python3 tools/inventory.py --set button=done tabs=wip

`status` and `note` in inventory.json are the only hand-owned fields; everything else is derived.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = (ROOT / "upstream" / "registry" / "cojeev").resolve()
JSON = ROOT / "docs" / "inventory.json"
MD = ROOT / "docs" / "INVENTORY.md"
STATUSES = ("todo", "wip", "done", "dropped")

# Upstream npm package -> what replaces it. Order matters only for display.
REPLACEMENTS = {
    "three": "three.js (D8)",
    "motion/react": "motion module",
    "motion": "motion module",
    "cmdk": "hand port",
    "react-day-picker": "primitives::calendar",
    "react-resizable-panels": "hand port",
    "input-otp": "hand port",
    "prismjs": "hand port",
}
# Modules that exist in dioxus-primitives at the pinned v0.7 revision.
PRIMITIVES = set(
    "accordion alert_dialog aspect_ratio avatar calendar checkbox collapsible color_picker combobox "
    "context_menu date_picker dialog drag_and_drop_list dropdown_menu hover_card label menubar navbar "
    "popover progress radio_group scroll_area select separator slider switch tabs tag_group toast "
    "toggle toggle_group toolbar tooltip virtual_list".split()
)
ALIASES = {"navigation_menu": "navbar"}
# Browser features that need web-sys or a renderer, not just rsx.
FEATURES = {
    "webgl": r"webgl|from \"three\"|import\(\"three\"\)",
    "canvas2d": r"getContext\(\s*[\"']2d",
    "raf": r"requestAnimationFrame|useAnimationFrame|useSpring|createMotionLane",
    "drag": r"setPointerCapture|useDragControls|\bdrag=",
    "observers": r"(?:Resize|Intersection|Mutation)Observer",
    "layout-anim": r"layoutId|LayoutGroup|<motion\.\w+[^>]*\blayout\b",
    "presence": r"AnimatePresence|MotionPresence",
    "scroll": r"useScroll|scrollIntoView|scrollTo\(",
    "portal": r"createPortal|\.Portal\b",
}

# Ported first because they prove the motion engine, icons and parity harness.
FIRST = {"presence", "spinner", "icon", "shape", "button"}

IMPORT = re.compile(r"""(?:^|[\s;])(?:import|export)\s+(type\s+)?(?:[^"';]*?\sfrom\s+)?["']([^"']+)["']|import\(\s*["']([^"']+)["']""", re.M)


def resolve(path, spec):
    if spec.startswith("@/registry/cojeev/"):
        base = SRC / spec.removeprefix("@/registry/cojeev/")
    elif spec.startswith("."):
        base = (path.parent / spec).resolve()
    else:
        return None
    return next((p for p in (base.with_name(base.name + e) for e in (".tsx", ".ts", "")) if p.is_file()), None)


def scan(path):
    text = path.read_text()
    local, packages = set(), set()
    for type_only, spec, dynamic in IMPORT.findall(text):
        spec = spec or dynamic
        target = resolve(path, spec)
        if target:
            if not type_only:
                local.add(target)
        else:
            packages.add(spec)
    return text, local, packages


def exports(text):
    names = set(re.findall(r"^export (?:default )?(?:async )?(?:function|const|class) ([A-Z]\w+)", text, re.M))
    for block in re.findall(r"^export \{([^}]*)\}", text, re.M):
        names |= {n.split(" as ")[-1].strip() for n in block.split(",") if n.strip()[:1].isupper()}
    return sorted(names)


def build():
    files = {p: scan(p) for d in ("ui", "lib", "motion") for p in sorted((SRC / d).glob("*.ts*"))}
    guides = json.loads((ROOT / "upstream/data/component-guides.json").read_text())
    ui = {p: p.stem for p in files if p.parent.name == "ui"}

    def helpers(path):
        """lib/ and motion/ files reachable without passing through another component."""
        seen, queue = set(), [path]
        while queue:
            for dep in files[queue.pop()][1]:
                if dep in files and dep not in ui and dep not in seen:
                    seen.add(dep)
                    queue.append(dep)
        return seen

    items = {}
    for path, name in ui.items():
        text, _, packages = files[path]
        support = helpers(path)
        deps = {ui[d] for f in {path, *support} for d in files[f][1] if d in ui} - {name}
        for f in support:
            packages = packages | files[f][2]
        everything = text + "".join(files[f][0] for f in support if f.parent.name == "lib")
        module = name.replace("-", "_")
        module = ALIASES.get(module, module)
        radix = any(p.startswith("@radix-ui/") and p.split("react-")[-1] not in ("slot", "direction") for p in packages)
        css = SRC / "styles" / f"{name}.css"
        items[name] = {
            "category": guides.get(name, {}).get("category", "Uncategorised"),
            "tsx": text.count("\n"),
            "css": css.read_text().count("\n") if css.exists() else 0,
            "exports": exports(text),
            "deps": sorted(deps),
            "support": sorted(str(f.relative_to(SRC)) for f in support),
            "primitive": module if module in PRIMITIVES else None,
            "radix": radix,
            "packages": sorted({REPLACEMENTS[p] for p in packages if p in REPLACEMENTS}),
            "features": sorted(k for k, rx in FEATURES.items() if re.search(rx, everything)),
        }
    assign_waves(items)
    return items


def assign_waves(items):
    """wave = longest dependency chain; components in a cycle share a wave."""
    order, low, stack, component, counter = {}, {}, [], {}, [0]

    def tarjan(v):
        order[v] = low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        for w in items[v]["deps"]:
            if w not in order:
                tarjan(w)
                low[v] = min(low[v], low[w])
            elif w in stack:
                low[v] = min(low[v], order[w])
        if low[v] == order[v]:
            members = stack[stack.index(v):]
            del stack[stack.index(v):]
            depth = 1 + max((items[d]["wave"] for m in members for d in items[m]["deps"] if d not in members), default=-1)
            for m in members:
                items[m]["wave"] = depth
                component[m] = members

    for name in items:
        if name not in order:
            tarjan(name)


def phase(name, item):
    """Delivery phase by kind; main() then orders dependencies. See docs/PLAN.md."""
    if name in FIRST:
        return 1
    if "webgl" in item["features"]:
        return 7
    if item["category"] in ("3D", "Backgrounds", "Subtle backgrounds", "Effects", "Visual effects", "Creative"):
        return 6
    if item["category"] in ("Charts", "Motion", "Typography", "Tools"):
        return 5
    if item["category"] in ("Conversation", "Composition", "Layout", "Data display"):
        return 4
    return 3 if item["radix"] or item["primitive"] or "portal" in item["features"] else 2


def render(items):
    total = len(items)
    done = sum(i["status"] == "done" for i in items.values())
    lines = [
        "# Inventory",
        "",
        "Generated by `just inventory`; do not edit. Change a status with `python3 tools/inventory.py --set button=done`.",
        "",
        f"**{done} of {total} components done.** Upstream source: {sum(i['tsx'] for i in items.values()):,} lines of component TSX, "
        f"{sum(i['css'] for i in items.values()):,} lines of component CSS.",
        "",
    ]
    for number in sorted({i["phase"] for i in items.values()}):
        group = {n: i for n, i in items.items() if i["phase"] == number}
        lines += [
            f"## Phase {number} ({sum(i['status'] == 'done' for i in group.values())}/{len(group)})",
            "",
            "| Component | Status | Wave | TSX | CSS | Primitive | Replaces | Needs | Depends on |",
            "| --- | --- | --: | --: | --: | --- | --- | --- | --- |",
        ]
        for name, i in sorted(group.items(), key=lambda kv: (kv[1]["wave"], kv[0])):
            lines.append(
                f"| {name} | {i['status']} | {i['wave']} | {i['tsx']} | {i['css']} | {i['primitive'] or ''} | "
                f"{', '.join(i['packages'])} | {', '.join(i['features'])} | {', '.join(i['deps'])} |"
            )
        lines.append("")
    return "\n".join(lines)


def main(args):
    if not SRC.is_dir():
        sys.exit("upstream/ is missing; run `just upstream`")
    items = build()
    old = json.loads(JSON.read_text()) if JSON.exists() else {}
    for name, item in items.items():
        item["phase"] = phase(name, item)
        item["status"] = old.get(name, {}).get("status", "todo")
        item["note"] = old.get(name, {}).get("note", "")
    changed = True
    while changed:  # a dependency lands with its earliest user, except WebGL, which holds its users back
        changed = False
        for item in items.values():
            for dep in (items[d] for d in item["deps"]):
                late, early = (dep, item) if dep["phase"] > item["phase"] else (None, None)
                if late is None:
                    continue
                if late["phase"] == 7:
                    early["phase"] = 7
                else:
                    late["phase"] = early["phase"]
                changed = True
    if args[:1] == ["--set"]:
        for pair in args[1:]:
            name, _, status = pair.partition("=")
            if name not in items or status not in STATUSES:
                sys.exit(f"bad assignment {pair!r}; status is one of {', '.join(STATUSES)}")
            items[name]["status"] = status
    output = {JSON: json.dumps(items, indent=1) + "\n", MD: render(items)}
    if args[:1] == ["--check"]:
        stale = [p.name for p, text in output.items() if not p.exists() or p.read_text() != text]
        sys.exit(f"stale: {', '.join(stale)}; run `just inventory`" if stale else 0)
    for path, text in output.items():
        path.write_text(text)


if __name__ == "__main__":
    main(sys.argv[1:])
