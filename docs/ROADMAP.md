# Roadmap

Live component status is in [INVENTORY.md](INVENTORY.md). Architecture decisions and the phase log are in [PLAN.md](PLAN.md). This document tracks the component wave history and the parallel live Rust/Dioxus documentation site (`apps/docs`) + GitHub CI/Pages track.

## Current status

- **Phases 0–8 complete.** All 172 Cojeev entries have live documentation. [PLAN.md](PLAN.md#phase-8-release-measurements) retains the historical measurements.
- **Phase 9 performance foundation ready for `main` (9.2A–9.2F).** Deferred companion gallery iframes, static `<head>` embed CSS with shared host fonts (`-307 KB` cold transfer), overlay/menu style-recalc and touch/focus fixes, zero idle rAF, resting/scroll morph caching, persistent primary previews (Firefox p95 route switch `302 → 158 ms`), prompt route scroll resets (`1,360 → 150 ms` on Chromium), and mobile desktop-nav deferral are verified locally. Next work follows the simplified [three-track Phase 9 plan](PHASE_9.md#three-track-roadmap).
- The static site has two binaries. The host renders 47 inline examples. The embed renders 125 other examples plus widgets. See [host dispatch](../apps/docs/src/examples/mod.rs), [shared routing](../apps/docs-embed/src/routing.rs) and [embed tests](../apps/docs-embed/src/tests.rs).
- `just docs` serves the host alone. For the full optimized site, run `just docs-build` (or pass a base path such as `just docs-build /ariadyne-ui`).

---

## Independent development after the port

Library work and docs-site work are tracked separately so docs quirks never block component-library milestones. See [PHASE_9.md](PHASE_9.md) for details and verification rules.

| Track | Scope | Exit criteria | Status |
| --- | --- | --- | --- |
| [9.2A–F (Landed on branch)](PHASE_9.md#completed-performance-foundation-92a92f) | Deferred gallery iframes, static embed CSS + shared fonts, overlay/menu overhaul, zero idle rAF, resting/scroll morph skip, persistent primary preview, prompt scroll reset | `just check`, 7/7 feature tiers, `docs-smoke`, and browser regression tests pass; ready to merge to `main` and deploy | Ready for `main` |
| [Track 1 · Active motion](PHASE_9.md#track-1--active-motion-and-rendering) | Library-only active animation fix: separate static contour geometry from active deformation, re-land the 5.5× faster SVG path serializer, reduce per-frame overlay style recalcs | Smooth active morphs/overlays on desktop and Firefox Android (Galaxy S24 Ultra), `just check` and affected parity pass | Next |
| [Track 2 · Foundations](PHASE_9.md#track-2--themes-surfaces-and-density) | Scoped theme resolver, user-defined Rust palettes (incl. Rosé Pine), independent semantic/chart roles, explicit surface geometry (square/rounded/cut/asymmetric corners, Bento seams), independent density and motion presets | Default Cojeev parity preserved, accessible final colours, deterministic SSR + hydration, consistent focus/hit/geometry across live changes | Planned |
| [Track 3 · Blocks & v1 API](PHASE_9.md#track-3--reference-blocks-api-polish-and-release) | Build 4 real workflows (Dashboard, Login, Order, Form) once against Track 2 foundations, extract reusable preset blocks, polish idiomatic Rust/Dioxus APIs, verify release readiness | External Dioxus consumer builds cleanly, keyboard/touch/a11y pass, packaging and D1 decision recorded | Planned |
| [Docs track (Parallel)](PHASE_9.md#docs-site-track-non-blocking) | Docs-site bundle size, cold-load polish and preview UX (`apps/docs`, `apps/docs-embed`) | Never blocks library tracks | Ongoing as needed |

The workflow descriptions below record the existing CI and Pages setup.

---

## Parallel track: Live Rust documentation site (`apps/docs`) & GitHub CI / Pages

ARIADYNE’s Rust/Dioxus site is adapted from the upstream [Cojeev UI](https://github.com/luv-jeri/cojeev-ui) documentation (see **D15** and **D16** in [PLAN.md](PLAN.md)), separate from `apps/gallery` so `just parity` stays fast and isolated from site chrome.

### Site architecture & route map

- **`/`** — Landing page: hero, live component count, featured interactive showcase, quickstart CTA, and `ShapePlayground`.
- **`/getting-started`** — `ariadyne-ui` in `Cargo.toml`, `AriadyneStyles {}`, dark mode (`data-mode="dark"`), `dx serve`, and motion / reduced-motion guide.
- **`/docs`** — Full 172-component catalog grouped by category, synced with `docs/inventory.json`.
- **`/docs/<component>`** — Interactive preview (variant, size, appearance, radius, theme, and viewport toggles), copyable Rust/RSX source, usage & accessibility notes adapted from `upstream/data/component-guides.json`, exported Rust API summary, `ReadingTrail` table of contents, and related links.
- **Shell chrome:** `DocsShell` (`Sidebar` + `ScrollArea`, responsive mobile drawer), `ThemeToggle` + `apply_theme` organic view-transition reveal, `⌘K` search, and live motion/appearance controls.
- **Explicitly excluded:** analytics/tracking, Cloudflare workers, `feedback-admin`, `requests`, reporting, `work-with-me`, `privacy`, shadcn JSON registry, and triage/gate apps.

### Incremental docs milestones (M1–M5)

| Milestone | Implementation | Interactive guides | Scope |
| --- | --- | ---: | --- |
| M1 | Complete | 42 | Phases 0–2 examples, site shell, catalog, CI and Pages workflows |
| M2 | Complete | 60 | 18 overlay and selection pages, `Select`, `Command`, `Dialog`, `Tabs`, `Tooltip` and `Switch` |
| M3 | Complete | 99 | 39 content pages, mobile navigation, typography, `Kbd` and `Table` API summaries |
| M4 | Complete | 129 | 30 chart and tool pages, `CodeBlock`, appearance and motion controls, and `ArticleHeadings` |
| M5 | Complete | 172 | 43 effects and WebGL pages, preview studio, background picker, `DocsAtmosphere`, `ShapePlayground` and embedded previews |

### GitHub Actions CI & GitHub Pages spec

- **`.github/workflows/ci.yml`** (every push and PR, no `upstream/` needed):
  - `python3 tools/css.py --check`
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo clippy --workspace --target wasm32-unknown-unknown --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - Hook-order guard (`cargo test -p ariadyne-ui --test hook_order --locked`), event-downcast guard (`cargo test -p ariadyne-ui --test event_downcast --locked`), zero-warning rustdoc (`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`), and native + wasm32 Clippy for all seven feature tiers.
  - Run `dx build --package docs --web --release` and `dx build --package docs-embed --web --release --base-path /embed`. Report each binary’s raw and gzip -9 bytes before and after `wasm-opt -Oz --all-features` on temporary copies.
- **`.github/workflows/pages.yml`** (push to `main` + `workflow_dispatch`):
  - Build the host at the Pages base path (e.g. `/ariadyne-ui`) and the embed at `${BASE_PATH}/embed`. Copy `target/dx/docs-embed/release/web/public/` into `target/dx/docs/release/web/public/embed/`.
  - Optimize both asset directories with `wasm-opt -Oz --all-features` and report both sizes.
  - Copy `index.html` → `404.html` (SPA fallback for deep links like `/docs/button`) and emit `.nojekyll`.
  - Deploy with `actions/upload-pages-artifact` + `actions/deploy-pages` (OIDC, no PATs).
- **Optional parity workflow** (manual / scheduled): clone pinned `upstream/`, run `tools/inventory.py --check`, `tools/icons.mjs --check`, and the Playwright Chromium parity suite.
- **GitHub Pages activation:** `origin` is configured on GitHub (`runinit/ariadyne-ui`); **Settings → Pages → Source: GitHub Actions** deploys `main`.

---

## Completed component waves

Counts and waves follow `docs/inventory.json`.

### Phase 3 — Overlays and selection (18 components, 5 waves)

- **Wave 0 (4):** `radio-group`, `slider`, `switch`, `toggle`
- **Wave 1 (3):** `calendar`, `tabs`, `toggle-group`
- **Wave 2 (4):** `alert-dialog`, `date-picker`, `dialog`, `toast`
- **Wave 3 (6):** `command`, `context-menu`, `dropdown-menu`, `menubar`, `navigation-menu`, `select`
- **Wave 4 (1):** `combobox`
- **Exit criteria:** Focus is trapped and returned; nested overlays close one at a time; **Docs M2** live.

### Phase 4 — Content (39 added / 40 total, 6 waves)

`separator` shipped in Phase 0.

- **Wave 0 (14):** `agent-state`, `aspect-ratio`, `assembly-part`, `bento-grid`, `direction`, `drawer`, `item`, `kbd`, `marker`, `message`, `sheet`, `swapy`, `tooltip`, `typography`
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

- Public API review across `ariadyne-ui`.
- Full WCAG 2.2 accessibility audit.
- Wasm size optimization (`wasm-opt -Oz`, Cargo feature flags if needed).
- Verify all 172 live pages on GitHub Pages.
- crates.io publishing decision (revisit **D1** once Dioxus 0.8 and `dioxus-primitives` stabilize).
