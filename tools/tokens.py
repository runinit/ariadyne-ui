#!/usr/bin/env python3
"""Generate or verify the default Paper token blocks in crates/ariadyne-ui/styles/tokens.css.

Mirrors `resolve_theme(&paper_theme(), mode, 60.0)` from `crates/ariadyne-foundation/src/theme/`
using JS half-up rounding (`math.floor(v + 0.5)`) and 18-step contrast bisection.

Only the light and dark @generated-tokens and @generated-market-tokens blocks are touched.

Usage:
  python3 tools/tokens.py          # rewrite generated blocks (same as --write)
  python3 tools/tokens.py --write  # rewrite generated blocks
  python3 tools/tokens.py --check  # exit 0 if up to date, non-zero with diff if stale
"""

import difflib
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOKENS_CSS = ROOT / "crates" / "ariadyne-ui" / "styles" / "tokens.css"

WCAG_TEXT_MIN = 4.5
BENTO_HINT_OPACITY = 0.78
DEFAULT_LIGHT_POLE = (0x08, 0x0A, 0x0D)
DEFAULT_DARK_POLE = (0xFF, 0xFF, 0xFF)
DEFAULT_ACCENT_INK = (0x14, 0x17, 0x1B)
DEFAULT_DEEP_POLE = (0x14, 0x17, 0x1B)
DEFAULT_CONTRAST = 60.0

PAPER_ACCENTS = [
    (0xF0, 0xA4, 0xCC),  # pink
    (0xA8, 0xBC, 0x75),  # olive
    (0x95, 0xBA, 0xE8),  # blue
    (0xF1, 0xD3, 0x69),  # yellow
]

PAPER_LIGHT = {
    "dark": False,
    "canvas": (0xF8, 0xF6, 0xF1),
    "paper": (0xFF, 0xFF, 0xFF),
    "inset": (0xEE, 0xE9, 0xE1),
    "seed": (0x72, 0x77, 0x81),
    "scrim": ((19, 24, 32), 0.46),
}

PAPER_DARK = {
    "dark": True,
    "canvas": (0x15, 0x17, 0x1A),
    "paper": (0x20, 0x24, 0x2A),
    "inset": (0x29, 0x2F, 0x37),
    "seed": (0x7E, 0x85, 0x8E),
    "scrim": ((0, 0, 0), 0.66),
}

STRUCTURE = {
    "surface": (0x14, 0x17, 0x1B),
    "foreground": (0xF9, 0xFA, 0xFC),
    "text": (0xE2, 0xE6, 0xED),
    "quiet": (0x24, 0x29, 0x31),
    "line": (0x56, 0x5D, 0x68),
    "muted": (0xB4, 0xBD, 0xCA),
    "glide_bg": (0x14, 0x17, 0x1B),
    "glide_fg": (0xF9, 0xFA, 0xFC),
}


def js_round(v: float) -> float:
    return math.floor(v + 0.5)


def mix(a: tuple[int, int, int], b: tuple[int, int, int], amount: float) -> tuple[int, int, int]:
    t = max(0.0, min(1.0, amount)) if math.isfinite(amount) else 0.0
    return tuple(
        max(0, min(255, int(js_round(af + (bf - af) * t))))
        for af, bf in zip(a, b)
    )


def relative_luminance(rgb: tuple[int, int, int]) -> float:
    def linear(ch: int) -> float:
        c = ch / 255.0
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    return (
        linear(rgb[0]) * 0.2126
        + linear(rgb[1]) * 0.7152
        + linear(rgb[2]) * 0.0722
    )


def contrast_ratio(a: tuple[int, int, int], b: tuple[int, int, int]) -> float:
    x = relative_luminance(a)
    y = relative_luminance(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)


def composited_contrast_ratio(
    fg: tuple[int, int, int], alpha: float, bg: tuple[int, int, int]
) -> float:
    return contrast_ratio(mix(bg, fg, alpha), bg)


def to_hex(rgb: tuple[int, int, int]) -> str:
    return f"#{rgb[0]:02x}{rgb[1]:02x}{rgb[2]:02x}"


def rgba_to_css(rgb: tuple[int, int, int], alpha: float) -> str:
    if alpha == 0.0:
        alpha_str = "0"
    elif abs(alpha - 1.0) < sys.float_info.epsilon:
        alpha_str = "1"
    else:
        formatted = f"{alpha:.4f}".rstrip("0").rstrip(".")
        alpha_str = f".{formatted[2:]}" if formatted.startswith("0.") else formatted
    return f"rgba({rgb[0]},{rgb[1]},{rgb[2]},{alpha_str})"


def bisect_ink(
    seed: tuple[int, int, int],
    end: tuple[int, int, int],
    surfaces: list[tuple[int, int, int]],
    target: float,
) -> tuple[int, int, int]:
    if all(contrast_ratio(seed, bg) >= target for bg in surfaces):
        return seed
    low = 0.0
    high = 1.0
    for _ in range(18):
        mid = (low + high) / 2.0
        candidate = mix(seed, end, mid)
        if all(contrast_ratio(candidate, bg) >= target for bg in surfaces):
            high = mid
        else:
            low = mid
    return mix(seed, end, high)


def min_accent_hint_contrast(
    ink: tuple[int, int, int], accents: list[tuple[int, int, int]]
) -> float:
    return min(
        min(contrast_ratio(ink, bg), composited_contrast_ratio(ink, BENTO_HINT_OPACITY, bg))
        for bg in accents
    )


def lift_accent_for_ink(
    accent: tuple[int, int, int],
    ink: tuple[int, int, int],
    target_pole: tuple[int, int, int],
) -> tuple[int, int, int]:
    def clears(candidate: tuple[int, int, int]) -> bool:
        return (
            contrast_ratio(ink, candidate) >= WCAG_TEXT_MIN
            and composited_contrast_ratio(ink, BENTO_HINT_OPACITY, candidate) >= WCAG_TEXT_MIN
        )

    if clears(accent):
        return accent
    low = 0.0
    high = 1.0
    for _ in range(18):
        mid = (low + high) / 2.0
        if clears(mix(accent, target_pole, mid)):
            high = mid
        else:
            low = mid
    return mix(accent, target_pole, high)


def resolve_paper_accents(variant: dict):
    dark_min = min_accent_hint_contrast(DEFAULT_ACCENT_INK, PAPER_ACCENTS)
    if dark_min >= WCAG_TEXT_MIN:
        chosen_ink = DEFAULT_ACCENT_INK
    else:
        light_min = min_accent_hint_contrast((0xFF, 0xFF, 0xFF), PAPER_ACCENTS)
        chosen_ink = (0xFF, 0xFF, 0xFF) if light_min > dark_min else DEFAULT_ACCENT_INK

    lift_pole = (0xFF, 0xFF, 0xFF) if (chosen_ink == DEFAULT_ACCENT_INK and variant["dark"]) else (
        variant["paper"] if chosen_ink == DEFAULT_ACCENT_INK else DEFAULT_LIGHT_POLE
    )
    resolved_accents = [lift_accent_for_ink(c, chosen_ink, lift_pole) for c in PAPER_ACCENTS]
    return chosen_ink, resolved_accents


def resolve_paper_core_79(variant: dict, contrast: float = DEFAULT_CONTRAST) -> list[tuple[str, str]]:
    clamped = max(0.0, min(100.0, contrast))
    amount = clamped / 100.0
    dark = variant["dark"]
    canvas = variant["canvas"]
    paper = variant["paper"]
    inset = variant["inset"]
    seed = variant["seed"]
    end = DEFAULT_DARK_POLE if dark else DEFAULT_LIGHT_POLE
    surfaces = [canvas, paper, inset]

    chosen_ink, resolved_accents = resolve_paper_accents(variant)
    pink, olive, blue, yellow = resolved_accents

    negative = (0xD7, 0x47, 0x3C)
    negative_fill = (0xB9, 0x2D, 0x28)
    negative_ink_seed = (0xDB, 0x51, 0x46)
    alert_surface = (0xE8, 0x8B, 0x7A)

    text = bisect_ink(seed, end, surfaces, 8.0 + amount * 7.0)
    secondary = bisect_ink(seed, end, surfaces, 5.0 + amount * 4.0)
    muted = bisect_ink(seed, end, surfaces, 4.6 + amount * 2.4)
    edge = bisect_ink(inset, end, surfaces, 3.1 + amount * 1.8)
    line = bisect_ink(inset, end, surfaces[:2], 1.45 + amount * 0.9)
    brand = bisect_ink(pink, end, surfaces, 4.6)
    accent_text = bisect_ink(pink, end, surfaces, 4.6 + amount * 2.0)
    olive_text = bisect_ink(olive, end, surfaces, 4.6 + amount * 2.0)
    danger_text = bisect_ink(negative_ink_seed, end, surfaces, 4.6)

    default_weight = 0.12 if dark else 0.13

    def tint(accent: tuple[int, int, int], weight: float) -> tuple[int, int, int]:
        return mix(paper, accent, weight)

    selection = tint(pink, 0.17 if dark else 0.24)
    selection_ink = bisect_ink(text, end, [selection], 7.0 + amount * 3.0)
    selection_edge = bisect_ink(pink, end, [canvas, paper, inset, selection], 3.1)

    text_hex = to_hex(text)
    secondary_hex = to_hex(secondary)
    muted_hex = to_hex(muted)
    edge_hex = to_hex(edge)
    line_hex = to_hex(line)
    paper_hex = to_hex(paper)
    canvas_hex = to_hex(canvas)
    inset_hex = to_hex(inset)
    accent_ink_hex = to_hex(chosen_ink)
    scrim_rgb, scrim_alpha = variant["scrim"]

    core_vars = [
        ("--v-canvas", canvas_hex),
        ("--v-paper", paper_hex),
        ("--v-beige", inset_hex),
        ("--v-beige-2", to_hex(mix(canvas, paper, 0.45) if dark else mix(canvas, inset, 0.55))),
        ("--v-cream-pill", paper_hex),
        ("--v-text", text_hex),
        ("--v-text-2", secondary_hex),
        ("--v-text-3", muted_hex),
        ("--v-ink", text_hex),
        ("--v-ink-soft", secondary_hex),
        ("--v-on-ink", canvas_hex),
        ("--v-border", line_hex),
        ("--v-edge", edge_hex),
        ("--v-on-accent", accent_ink_hex),
        ("--v-brand", to_hex(brand)),
        ("--v-accent-ink", to_hex(accent_text)),
        ("--v-olive-ink", to_hex(olive_text)),
        ("--v-disabled-face", inset_hex),
        ("--v-disabled-ink", muted_hex),
        ("--v-disabled-edge", edge_hex),
        ("--v-disabled-fill", inset_hex),
        ("--btn-disabled-ink", muted_hex),
        ("--unavail-ink", muted_hex),
        ("--alert-ink", secondary_hex),
        ("--nav-group-ink", muted_hex),
        ("--v-skel-face", inset_hex),
        ("--v-skel-sheen", paper_hex),
        ("--v-skel-edge", line_hex),
        ("--sel-bg", to_hex(selection)),
        ("--sel-ink", to_hex(selection_ink)),
        ("--sel-edge", to_hex(selection_edge)),
        ("--switch-knob", paper_hex),
        ("--switch-knob-on", accent_ink_hex),
        ("--v-structure", to_hex(STRUCTURE["surface"])),
        ("--on-structure", to_hex(STRUCTURE["foreground"])),
        ("--structure-text", to_hex(STRUCTURE["text"])),
        ("--structure-quiet", to_hex(STRUCTURE["quiet"])),
        ("--structure-line", to_hex(STRUCTURE["line"])),
        ("--sidebar-muted", to_hex(STRUCTURE["muted"])),
        ("--surface-quiet", paper_hex),
        ("--surface-work", to_hex(tint(blue, default_weight))),
        ("--surface-automation", to_hex(tint(yellow, default_weight))),
        ("--surface-memory", to_hex(tint(olive, default_weight))),
        ("--surface-library", to_hex(tint(pink, default_weight))),
        ("--surface-ai", to_hex(tint(blue, default_weight))),
        ("--surface-alert", to_hex(tint(alert_surface, default_weight))),
        ("--v-danger", to_hex(negative)),
        ("--v-danger-fill", to_hex(negative_fill)),
        ("--v-danger-ink", to_hex(danger_text)),
        ("--v-danger-soft", to_hex(tint(negative, default_weight))),
        ("--v-scrim", rgba_to_css(scrim_rgb, scrim_alpha)),
        ("--glide-bg", to_hex(STRUCTURE["glide_bg"])),
        ("--glide-fg", to_hex(STRUCTURE["glide_fg"])),
        ("--card", "var(--v-paper)"),
        ("--popover", "var(--v-paper)"),
        ("--accent-foreground", "var(--v-on-accent)"),
        ("--destructive", "var(--v-danger-fill)"),
    ]

    tone_keys = [
        ("--v-pink", "--v-pink-deep", "--v-pink-soft"),
        ("--v-olive", "--v-olive-deep", "--v-olive-soft"),
        ("--v-blue", "--v-blue-deep", "--v-blue-soft"),
        ("--v-yellow", "--v-yellow-deep", "--v-yellow-soft"),
    ]
    soft_weight = 0.15 if dark else 0.24
    for (base_k, deep_k, soft_k), color in zip(tone_keys, resolved_accents):
        core_vars.append((base_k, to_hex(color)))
        core_vars.append((deep_k, to_hex(mix(color, DEFAULT_DEEP_POLE, 0.12))))
        core_vars.append((soft_k, to_hex(tint(color, soft_weight))))

    status_defs = [
        ("--status-ok-bg", "--status-ok-ink", olive),
        ("--status-warn-bg", "--status-warn-ink", yellow),
        ("--status-danger-bg", "--status-danger-ink", negative),
        ("--status-info-bg", "--status-info-ink", blue),
        ("--status-pending-bg", "--status-pending-ink", secondary),
    ]
    for bg_k, ink_k, status_seed in status_defs:
        bg = tint(status_seed, default_weight)
        ink = bisect_ink(status_seed, end, [bg], 5.0 + amount * 2.0)
        core_vars.append((bg_k, to_hex(bg)))
        core_vars.append((ink_k, to_hex(ink)))

    assert len(core_vars) == 79, f"Expected 79 core tokens, got {len(core_vars)}"
    return core_vars


def resolve_paper_market_20(variant: dict, contrast: float = DEFAULT_CONTRAST) -> list[tuple[str, str]]:
    amount = max(0.0, min(100.0, contrast)) / 100.0
    dark = variant["dark"]
    end = DEFAULT_DARK_POLE if dark else DEFAULT_LIGHT_POLE
    surfaces = [variant["canvas"], variant["paper"], variant["inset"]]
    secondary = bisect_ink(variant["seed"], end, surfaces, 5.0 + amount * 4.0)
    _, (_, positive, info, warning) = resolve_paper_accents(variant)
    down = (0xC7, 0x43, 0x54)
    market = [
        ("up", positive),
        ("down", down),
        ("flat", secondary),
        ("bid", mix(info, positive, 0.45)),
        ("ask", mix(warning, down, 0.45)),
    ]
    execution = [
        ("filled", positive),
        ("partial", info),
        ("working", warning),
        ("stale", secondary),
        ("rejected", (0xA8, 0x3B, 0x62)),
    ]
    tokens = []
    for group, roles, suffix, base in [
        ("market", market, "soft", 4.8),
        ("exec", execution, "bg", 5.0),
    ]:
        for name, seed in roles:
            key = f"--v-{group}-{name}"
            bg = mix(variant["paper"], seed, 0.12 if dark else 0.13)
            backgrounds = [*surfaces, bg]
            ink = bisect_ink(seed, end, backgrounds, base + amount * 2.0)
            if any(contrast_ratio(ink, surface) < WCAG_TEXT_MIN for surface in backgrounds):
                raise ValueError(f"{key} cannot meet the minimum contrast")
            tokens.extend([(key, to_hex(ink)), (f"{key}-{suffix}", to_hex(bg))])
    assert len(tokens) == 20, f"Expected 20 market and execution tokens, got {len(tokens)}"
    return tokens


def replace_block(text: str, marker: str, declarations: list[tuple[str, str]]) -> str:
    start_marker = f"/* @generated-{marker}:start */"
    end_marker = f"/* @generated-{marker}:end */"
    start_count = text.count(start_marker)
    end_count = text.count(end_marker)
    if start_count != 1 or end_count != 1:
        raise ValueError(
            f"Expected exactly 1 pair of markers for {marker!r} in {TOKENS_CSS}, "
            f"found {start_count} start and {end_count} end marker(s)."
        )
    start_idx = text.index(start_marker) + len(start_marker)
    end_idx = text.index(end_marker)
    if end_idx < start_idx:
        raise ValueError(f"End marker precedes start marker for {marker!r} in {TOKENS_CSS}.")
    body = "\n" + "\n".join(f"{name}:{value};" for name, value in declarations) + "\n"
    return text[:start_idx] + body + text[end_idx:]


def main(argv: list[str]) -> int:
    if argv not in ([], ["--write"], ["--check"]):
        print("usage: python3 tools/tokens.py [--write|--check]", file=sys.stderr)
        return 2

    check_only = argv == ["--check"]
    if not TOKENS_CSS.is_file():
        print(f"error: missing {TOKENS_CSS}", file=sys.stderr)
        return 1

    original = TOKENS_CSS.read_text(encoding="utf-8")
    try:
        updated = original
        for mode, variant in [("light", PAPER_LIGHT), ("dark", PAPER_DARK)]:
            updated = replace_block(updated, f"tokens:{mode}", resolve_paper_core_79(variant))
            updated = replace_block(updated, f"market-tokens:{mode}", resolve_paper_market_20(variant))
    except ValueError as err:
        print(f"error: {err}", file=sys.stderr)
        return 1

    if check_only:
        if original != updated:
            diff = "".join(
                difflib.unified_diff(
                    original.splitlines(keepends=True),
                    updated.splitlines(keepends=True),
                    fromfile="tokens.css (current)",
                    tofile="tokens.css (expected)",
                )
            )
            print("tokens.css generated blocks are out of date; run `just tokens`:\n" + diff, file=sys.stderr)
            return 1
        return 0

    if original != updated:
        TOKENS_CSS.write_text(updated, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
