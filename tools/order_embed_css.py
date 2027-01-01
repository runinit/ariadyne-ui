#!/usr/bin/env python3
"""Ensure docs-embed's static <head> links ariadyne-*.css before embed-*.css.

dx 0.7 emits `with_static_head(true)` CSS links in crate/path order, which puts
`apps/docs-embed/assets/embed.css` ahead of `crates/ariadyne-ui/assets/ariadyne.css`.
This build-time step verifies exactly one of each stylesheet link exists in `<head>`
and swaps their positions when needed while preserving hashes, base paths, and markup.
With --share-fonts, also serve the full stylesheet from the host assets directory
so relative font URLs reuse the same responses as the docs shell.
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
DOCS_RE = re.compile(r"/assets/docs-[^/]+\.css(?:\?|$)")


def order_embed_css(
    html: str,
    app_re: re.Pattern[str] = EMBED_RE,
    app_label: str = "embed-*.css",
) -> tuple[str, bool]:
    head_match = HEAD_RE.search(html)
    if not head_match:
        raise ValueError("Missing <head> section in HTML")

    head_open, head_body, head_close = head_match.groups()
    ariadyne_spans: list[tuple[int, int, str]] = []
    app_spans: list[tuple[int, int, str]] = []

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
        elif app_re.search(href):
            app_spans.append((match.start(), match.end(), tag))

    if len(ariadyne_spans) != 1:
        raise ValueError(
            f"Expected exactly 1 ariadyne-*.css stylesheet link in <head>, found {len(ariadyne_spans)}"
        )
    if len(app_spans) != 1:
        raise ValueError(
            f"Expected exactly 1 {app_label} stylesheet link in <head>, found {len(app_spans)}"
        )

    a_start, a_end, a_tag = ariadyne_spans[0]
    e_start, e_end, e_tag = app_spans[0]
    if a_start < e_start:
        return html, False

    new_head_body = (
        head_body[:e_start] + a_tag + head_body[e_end:a_start] + e_tag + head_body[a_end:]
    )
    new_html = html[: head_match.start()] + head_open + new_head_body + head_close + html[head_match.end() :]
    return new_html, True


def share_fonts(html_path: Path, html: str) -> str:
    """Serve the unchanged embed stylesheet beside the identical host fonts."""
    embed = html_path.parent
    assets = embed.parent / "assets"
    head = HEAD_RE.search(html)
    if embed.name != "embed" or not head:
        raise ValueError("Expected the assembled site's embed/index.html")
    hrefs = HREF_RE.findall(head.group())
    (href,) = [url for url in hrefs if ARIADYNE_RE.search(url)]
    (layout,) = [url for url in hrefs if EMBED_RE.search(url)]
    # Derive the base from the layout URL, which never moves. The base itself
    # may end with /embed, even when packaging an already prepared directory.
    prefix, marker, _ = layout.rpartition("/embed/assets/")
    name = href.rsplit("/", 1)[-1]
    shared = f"{prefix}/assets/{name}"
    if not marker or href not in (shared, f"{prefix}/embed/assets/{name}"):
        raise ValueError(f"Unexpected embed stylesheet paths: {href}, {layout}")
    if not re.fullmatch(r"ariadyne-[\w.-]+\.css", name):
        raise ValueError(f"Unexpected stylesheet name: {name}")
    source = embed / "assets" / name
    css = source.read_bytes()
    fonts = {"bricolage-grotesque-variable.woff2", "dm-sans-variable.woff2"}
    urls = re.findall(r"""url\(\s*['"]?([^'")\s]+)""", css.decode(), re.IGNORECASE)
    if {url for url in urls if not url.startswith("data:")} != fonts:
        raise ValueError("Check relative asset dependencies before relocating the embed stylesheet")
    for font in fonts:
        if (source.parent / font).read_bytes() != (assets / font).read_bytes():
            raise ValueError(f"Host and embed font differ: {font}")
    target = assets / name
    if target.exists() and target.read_bytes() != css:
        raise ValueError(f"Conflicting host asset: {target}")
    if not target.exists():
        target.write_bytes(css)
    return html[:head.start()] + head.group().replace(href, shared, 1) + html[head.end():]


def preload_host_fonts(html_path: Path, html: str) -> str:
    """Preload bundled variable fonts right after the host ariadyne-*.css stylesheet."""
    head = HEAD_RE.search(html)
    if not head:
        return html
    head_open, head_body, head_close = head.groups()
    target_span = None
    assets_prefix = None
    for match in LINK_RE.finditer(head_body):
        tag = match.group(0)
        if not REL_STYLESHEET_RE.search(tag):
            continue
        href_match = HREF_RE.search(tag)
        if not href_match:
            continue
        href = href_match.group(1)
        if ARIADYNE_RE.search(href):
            target_span = (match.start(), match.end())
            assets_prefix = href.rsplit("/", 1)[0]
            break
    if target_span is None or assets_prefix is None:
        return html
    inserts: list[str] = []
    for font in ("dm-sans-variable.woff2", "bricolage-grotesque-variable.woff2"):
        if not (html_path.parent / "assets" / font).is_file():
            continue
        font_href = f"{assets_prefix}/{font}"
        if f'href="{font_href}"' in head_body or f"href='{font_href}'" in head_body:
            continue
        inserts.append(
            f'<link rel="preload" as="font" type="font/woff2" href="{font_href}" crossorigin>'
        )
    if not inserts:
        return html
    _, end = target_span
    new_head_body = head_body[:end] + "".join(inserts) + head_body[end:]
    return html[: head.start()] + head_open + new_head_body + head_close + html[head.end() :]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("html_path", type=Path, help="Path to generated embed/index.html")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail instead of rewriting if stylesheet links are out of order",
    )
    parser.add_argument(
        "--share-fonts", action="store_true",
        help="Use the host asset directory for the full stylesheet in an assembled site",
    )
    parser.add_argument(
        "--host", action="store_true",
        help="Order ariadyne-*.css before docs-*.css in the host index.html",
    )
    args = parser.parse_args()
    if args.check and args.share_fonts:
        parser.error("--check cannot change packaging")
    if args.host and args.share_fonts:
        parser.error("--host cannot be combined with --share-fonts")

    html = args.html_path.read_text(encoding="utf-8")
    app_re, app_label = (DOCS_RE, "docs-*.css") if args.host else (EMBED_RE, "embed-*.css")
    ordered_html, changed = order_embed_css(html, app_re=app_re, app_label=app_label)

    if changed and args.check:
        print(
            f"{args.html_path}: {app_label} appears before ariadyne-*.css",
            file=sys.stderr,
        )
        return 1

    if args.share_fonts:
        ordered_html = share_fonts(args.html_path, ordered_html)
        changed = ordered_html != html
    elif args.host and not args.check:
        ordered_html = preload_host_fonts(args.html_path, ordered_html)
        changed = ordered_html != html

    if changed:
        args.html_path.write_text(ordered_html, encoding="utf-8")
        print(f"prepared static head stylesheets in {args.html_path}")
    else:
        print(f"static head stylesheets already ordered in {args.html_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
