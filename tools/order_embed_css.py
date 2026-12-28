#!/usr/bin/env python3
"""Ensure docs-embed's static <head> links ariadyne-*.css before embed-*.css.

dx 0.7 emits `with_static_head(true)` CSS links in crate/path order, which puts
`apps/docs-embed/assets/embed.css` ahead of `crates/ariadyne-ui/assets/ariadyne.css`.
This build-time step verifies exactly one of each stylesheet link exists in `<head>`
and swaps their positions when needed while preserving hashes, base paths, and markup.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

HEAD_RE = re.compile(r"(<head\b[^>]*>)([\s\S]*?)(</head>)", re.IGNORECASE)
LINK_RE = re.compile(r"<link\b[^>]*>", re.IGNORECASE)
REL_STYLESHEET_RE = re.compile(r"""\brel\s*=\s*["']stylesheet["']""", re.IGNORECASE)
HREF_RE = re.compile(r"""\bhref\s*=\s*["']([^"']+)["']""", re.IGNORECASE)
ARIADYNE_RE = re.compile(r"/assets/ariadyne-[^/]+\.css(?:\?|$)")
EMBED_RE = re.compile(r"/assets/embed-[^/]+\.css(?:\?|$)")


def order_embed_css(html: str) -> tuple[str, bool]:
    head_match = HEAD_RE.search(html)
    if not head_match:
        raise ValueError("Missing <head> section in embed HTML")

    head_open, head_body, head_close = head_match.groups()
    ariadyne_spans: list[tuple[int, int, str]] = []
    embed_spans: list[tuple[int, int, str]] = []

    for match in LINK_RE.finditer(head_body):
        tag = match.group(0)
        if not REL_STYLESHEET_RE.search(tag):
            continue
        href_match = HREF_RE.search(tag)
        if not href_match:
            continue
        href = href_match.group(1)
        if ARIADYNE_RE.search(href):
            ariadyne_spans.append((match.start(), match.end(), tag))
        elif EMBED_RE.search(href):
            embed_spans.append((match.start(), match.end(), tag))

    if len(ariadyne_spans) != 1:
        raise ValueError(
            f"Expected exactly 1 ariadyne-*.css stylesheet link in <head>, found {len(ariadyne_spans)}"
        )
    if len(embed_spans) != 1:
        raise ValueError(
            f"Expected exactly 1 embed-*.css stylesheet link in <head>, found {len(embed_spans)}"
        )

    a_start, a_end, a_tag = ariadyne_spans[0]
    e_start, e_end, e_tag = embed_spans[0]
    if a_start < e_start:
        return html, False

    new_head_body = (
        head_body[:e_start] + a_tag + head_body[e_end:a_start] + e_tag + head_body[a_end:]
    )
    new_html = html[: head_match.start()] + head_open + new_head_body + head_close + html[head_match.end() :]
    return new_html, True


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("html_path", type=Path, help="Path to generated embed/index.html")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail instead of rewriting if stylesheet links are out of order",
    )
    args = parser.parse_args()

    html = args.html_path.read_text(encoding="utf-8")
    ordered_html, changed = order_embed_css(html)

    if changed and args.check:
        print(
            f"{args.html_path}: embed-*.css appears before ariadyne-*.css",
            file=sys.stderr,
        )
        return 1

    if changed:
        args.html_path.write_text(ordered_html, encoding="utf-8")
        print(f"reordered static head stylesheets in {args.html_path}")
    else:
        print(f"static head stylesheets already ordered in {args.html_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
