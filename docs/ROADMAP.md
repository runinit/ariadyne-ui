# Roadmap

Live component status is in [INVENTORY.md](INVENTORY.md). Architecture decisions and the phase log are in [PLAN.md](PLAN.md). This document tracks the remaining wave-by-wave component schedule and the parallel live Rust/Dioxus documentation site (`apps/docs`) + GitHub CI/Pages track.

## Current status

- **Phases 0–2 complete:** **42/172 components done**, `0 wip` (`separator` from Phase 0/4; `icon`, `presence`, `shape`, `spinner`, `button` in Phase 1; all **36/36** Phase 2 core controls across waves 0–3).
- **`main`:** fast-forwarded cleanly to `2de03c6` with all checks green (`cargo fmt`, native + `wasm32-unknown-unknown` Clippy `-D warnings`, generated checks, and workspace tests).
- **Overlay architecture confirmed:** D6 is proven on `popover` (`src/position.rs` + `motion/browser/position.rs` + `popover="manual"` top layer + `use_flow_appearance`) and exercised end-to-end with `multi-select`.
- **Phase 2 release gallery wasm:** `2,930 KiB` raw (`3,000,500` bytes) / `1,009 KiB` gzip (`1,033,470` bytes, `gzip -9`), up from Phase 1's `877 KiB` raw / `363 KiB` gzip.

---

## Parallel track: Live Rust documentation site (`apps/docs`) & GitHub CI / Pages

A pure Rust/Dioxus clone of the `cojeev-ui` documentation site (see **D15** and **D16** in [PLAN.md](PLAN.md)), separate from `apps/gallery` so `just parity` stays fast and isolated from site chrome.

### Site architecture & route map

- **`/`** — Landing page: hero, live component count, featured interactive showcase, quickstart CTA, and later `ShapePlayground`.
- **`/getting-started`** — `Cargo.toml` setup, `CojeevStyles {}`, dark mode (`data-mode="dark"`), `dx serve`, and motion / reduced-motion guide.
- **`/docs`** — Full 172-component catalog grouped by category, synced with `docs/inventory.json` (`done` live pages vs upcoming phase badges).
- **`/docs/<component>`** — Interactive preview (variant, size, appearance, radius, theme, and viewport toggles), copyable Rust/RSX source, usage & accessibility notes adapted from `upstream/data/component-guides.json`, exported Rust API summary, `ReadingTrail` table of contents, and related links.
- **Shell chrome:** `DocsShell` (`Sidebar` + `ScrollArea`, responsive mobile drawer), `ThemeToggle` + `apply_theme` organic view-transition reveal, `⌘K` search, and live motion/appearance controls.
- **Explicitly excluded:** analytics/tracking, Cloudflare workers, `feedback-admin`, `requests`, reporting, `work-with-me`, `privacy`, shadcn JSON registry, and triage/gate apps.

### Incremental docs milestones (M1–M5)

| Milestone | When | Scope |
| --- | --- | --- |
| **M1** | Immediate (after Phase 2) | Stand up `.github/workflows/ci.yml`, `.github/workflows/pages.yml`, and `apps/docs` with all **42** Phase 0–2 live component pages using already-ported components (`Sidebar`, `ScrollArea`, `ThemeToggle`, `Button`, `Card`, `Badge`, `Input`, `InputGroup`, `Popover`, `ReadingTrail`, `Collapsible`, `MultiSelect`, etc.). |
| **M2** | With Phase 3 (60/172) | Upgrade preview pickers to `Select`, `⌘K` search to `Command` + `Dialog`, preview/code tabs to `Tabs`, hints to `Tooltip`, switches to `Switch`; add all **18** Phase 3 live pages. |
| **M3** | With Phase 4 (99/172) | Upgrade mobile nav to `MotionDrawer`, docs headings/prose to `Typography` + `Kbd`, API tables to `Table`; add all **39** remaining Phase 4 live pages. |
| **M4** | With Phase 5 (129/172) | Upgrade code tabs to syntax-highlighted `CodeBlock`, add live `Appearance` / `Adjuster` motion controls (`DocsMotion`) and `ArticleHeadings`; add all **30** Phase 5 live pages. |
| **M5** | With Phases 6–7 (172/172) | Swap in the full `Preview` studio (with subtle/shader background picker), `DocsAtmosphere` artwork, and `ShapePlayground` / `ShapeStudio`; add all **43** Phase 6–7 live pages. |

### GitHub Actions CI & GitHub Pages spec

- **`.github/workflows/ci.yml`** (every push and PR, no `upstream/` needed):
  - `python3 tools/css.py --check`
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo clippy --workspace --target wasm32-unknown-unknown --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - `dx build --package docs --web --release` and raw + gzip wasm size report.
- **`.github/workflows/pages.yml`** (push to `main` + `workflow_dispatch`):
  - Build `apps/docs` in release mode with `--base-path` support.
  - Run `wasm-opt -Oz` on the generated `.wasm`.
  - Copy `index.html` → `404.html` (SPA fallback for deep links like `/docs/button`) and emit `.nojekyll`.
  - Deploy with `actions/upload-pages-artifact` + `actions/deploy-pages` (OIDC, no PATs).
- **Optional parity workflow** (manual / scheduled): clone pinned `upstream/`, run `tools/inventory.py --check`, `tools/icons.mjs --check`, and the Playwright Chromium parity suite.
- **Activation checklist once a GitHub remote is added:**
  1. Push `main` to GitHub.
  2. Enable **Settings → Pages → Source: GitHub Actions**.

---

## Remaining component phases (wave-by-wave)

Counts and waves match `docs/inventory.json`. Port in strict phase then wave order.

### Phase 3 — Overlays and selection (18 components, 5 waves)

- **Wave 0 (4):** `radio-group`, `slider`, `switch`, `toggle`
- **Wave 1 (3):** `calendar`, `tabs`, `toggle-group`
- **Wave 2 (4):** `alert-dialog`, `date-picker`, `dialog`, `toast`
- **Wave 3 (6):** `command`, `context-menu`, `dropdown-menu`, `menubar`, `navigation-menu`, `select`
- **Wave 4 (1):** `combobox`
- **Exit criteria:** Focus is trapped and returned; nested overlays close one at a time; **Docs M2** live.

### Phase 4 — Content (39 remaining / 40 total, 6 waves)

`separator` is already done.

- **Wave 0 (14 left):** `agent-state`, `aspect-ratio`, `assembly-part`, `bento-grid`, `direction`, `drawer`, `item`, `kbd`, `marker`, `message`, `sheet`, `swapy`, `tooltip`, `typography`
- **Wave 1 (5):** `accordion`, `attachment`, `hover-card`, `resizable`, `table`
- **Wave 2 (5):** `avatar`, `bubble`, `message-scroller`, `motion-drawer`, `tree`
- **Wave 3 (2):** `bento-builder`, `linear-modal`
- **Wave 4 (5):** `activity-feed`, `agent-chat`, `data-table`, `milestone-path`, `organism-composition`
- **Wave 5 (8):** `action-dock`, `compact-dashboard`, `conversation-panel`, `focus-session`, `invite-card`, `organism-assembly`, `profile-card`, `work-side-panel`
- **Exit criteria:** Reflows cleanly at 390px; `table`, `data-table`, and `tree` handle long data; **Docs M3** live.

### Phase 5 — Charts, type and tools (30 components, 6 waves)

- **Wave 0 (18):** `article-headings`, `caret-swap`, `depth-background`, `falling-text`, `float-layer`, `particle-text`, `pattern-background`, `scroll-reveal`, `semantic-bloom`, `text-reveal`, `text-ribbon`, `typography-vortex`, `variable-proximity`, `warp-text`, `word-relay`, `word-stream`, `writing-caret`, `zoom-words`
- **Wave 1 (1):** `ambient-background`
- **Wave 2 (1):** `code-block`
- **Wave 3 (2):** `adjuster`, `chart-tooltip`
- **Wave 4 (2):** `appearance`, `chart`
- **Wave 5 (6):** `area-chart`, `bar-chart`, `line-chart`, `pie-chart`, `radar-chart`, `radial-chart`
- **Exit criteria:** Chart maths matches upstream tests; **Docs M4** live (`CodeBlock` + `Appearance` / `Adjuster`).

### Phase 6 — Effects (32 components, 3 waves)

- **Wave 0 (20):** `accordion-gallery`, `click-spark`, `dither-dissolve`, `elastic-mesh`, `ghost-cursor`, `grain-dissolve`, `image-masking`, `image-trail`, `infinite-spiral`, `magic-rings`, `meta-balls`, `orbit-images`, `pixel-swap`, `ripple-distortion`, `scroll-expand`, `shape-artwork`, `strands`, `swarm-cursor`, `target-cursor`, `wave-wipe`
- **Wave 1 (10):** `contours-background`, `dots-background`, `folds-background`, `grid-background`, `guided-pointer`, `pebbles-background`, `scroll-organism`, `sprouts-background`, `sunwash-background`, `weave-background`
- **Wave 2 (2):** `marquee`, `sculpture-orbit`
- **Exit criteria:** Zero animation offscreen or with reduced motion; Canvas 2D contexts cleaned up.

### Phase 7 — WebGL and 3D (11 components, 3 waves)

- **Wave 0 (5):** `contour-field`, `glass-sculpture`, `glyph-sculpture`, `pigment-field`, `portal-field`
- **Wave 1 (5):** `dither-sculpture`, `flow-sculpture`, `ink-sculpture`, `particle-sculpture`, `shape-scene`
- **Wave 3 (1):** `preview` (depends on `ambient-background`, `pattern-background`, `depth-background`, `pigment-field`, `code-block`, `tabs`, `typography`)
- **Exit criteria:** D8 decided and recorded; still fallback and WebGL context cleanup verified; **Docs M5** live (172/172).

### Phase 8 — Release

- Public API review across `cojeev-ui`.
- Full WCAG 2.2 accessibility audit.
- Wasm size optimization (`wasm-opt -Oz`, Cargo feature flags if needed).
- Complete live `apps/docs` site (172/172 pages) deployed on GitHub Pages.
- crates.io publishing decision (revisit **D1** once Dioxus 0.8 and `dioxus-primitives` stabilize).

---

## Recommended execution order going forward

1. **Docs M1 + GitHub CI & Pages** (`apps/docs` initial launch with all 42 Phase 0–2 live components + `.github/workflows/{ci,pages}.yml`).
2. **Phase 3 (Overlays & Selection)** + **Docs M2** upgrade.
3. **Phase 4 (Content)** + **Docs M3** upgrade.
4. **Phase 5 (Charts, Type & Tools)** + **Docs M4** upgrade.
5. **Phases 6 & 7 (Effects + WebGL/3D)** + **Docs M5** upgrade.
6. **Phase 8 (Release)**.
