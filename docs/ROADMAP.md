# Roadmap

Live component status is in [INVENTORY.md](INVENTORY.md). Architecture decisions and the phase log are in [PLAN.md](PLAN.md). This document tracks the component wave history and the parallel live Rust/Dioxus documentation site (`apps/docs`) + GitHub CI/Pages track.

## Current status

- **Phases 0–8 complete.** All 172 Cojeev entries have live documentation. [PLAN.md](PLAN.md#phase-8-release-measurements) retains the historical measurements.
- **Shipped on `main`.** [Phase 9](PHASE_9.md), [all six Phase 10 waves](PHASE_10.md#completed-on-main), [expansion batches 1–5](EXPANSION.md#fifth-slice-integration-and-measurements), Waves 0–4 performance and architecture improvements ([ADR-002](adr/ADR-002-internal-tier-subcrates.md) internal tier subcrate split, large-list `content-visibility`, and cold-load static-head CSS consolidation), and [Phase 11 (11A–11F)](PHASE_11.md) (external consumer harness and control hardening, `ariadyne-base` CSS isolation and opt-in `embedded-styles`, [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md) dropping `dioxus-primitives`, layout primitives/hooks/source explorer/recipes, theme studio/form state/practical controls, opt-in `ariadyne-grid`, and graduated opt-in `ariadyne-workflow-editor`) are live on `main` as `v0.2.0` (`publish = false`).
- **Deferred past `v0.2.0`.** Crates.io publication (all 11 workspace crates, `publish = false` kept for now), Tier 2 manual assistive-technology walkthroughs (pre-crates.io gate), conditional `InputPhone`, `just new <component>` scaffold, and desktop/mobile packaging feasibility checks.
- The static site has two binaries. The host renders 81 inline examples and the embed renders 120 other examples (201 total: 172 ported + 29 native ARIADYNE extensions including 8 blocks), plus 5 embedded widgets. See [host dispatch](../apps/docs/src/examples/mod.rs), [shared routing](../apps/docs-embed/src/routing.rs), [docs tests](../apps/docs/src/tests.rs) and [embed tests](../apps/docs-embed/src/tests.rs).
- `just docs` serves the host alone. For the full optimized site, run `just docs-build` (or pass a base path such as `just docs-build /ariadyne-ui`).

---

## Independent development after the port

Library and docs-site work have separate milestones. Follow the [developer workflow](DEVELOPER_WORKFLOW.md) for verification, overlap between waves and feedback targets.

| Slice | Scope | Status |
| --- | --- | --- |
| [9.2A–F & Slice 1 · Active motion](PHASE_9.md#completed-on-main) | Deferred gallery, shared fonts, overlay/menu overhaul, zero idle rAF, persistent preview, fast `push_fixed2` serializer, zero-alloc morph scratch, layer-scoped `FlowGroup`/`FlowPresence` | **Shipped (`abb0a1b`)** |
| [Slice 2A · Themes & scope](PHASE_9.md#completed-on-main) | Checked `Rgb`/`ThemeSpec`/`ThemeScope`, WCAG resolver, Rosé Pine + custom themes, `ChartRole`/`--chart-*`, typed `PreviewPresentation`, `tokens.py` drift guard, browser SSR hydration | **Shipped (`569d607`)** |
| [Slice 2B · Surfaces, density & Rust exports](PHASE_9.md#completed-on-main) | `CornerSpec`/`SurfaceStyle`, `flow_group` square-radius fix, cut-corner `Button`, `ShapeMorph` `BlendedPath` reuse, Bento validation, Rust/RSX exporters replacing React JSX, independent density & motion presets | **Shipped (`9b87c51`)** |
| [Slice 2C · Composition & Assembly smoothness](PHASE_9.md#completed-on-main) | GPU-composited `AssemblyPart` travel (`Layout` 223 ms → 0.70 ms), batched Canvas 2D particles (720 → 14 calls/frame) + numeric poses, active `morph.rs` rendering hint | **Shipped (`4726ea4`)** |
| [Slice 3A · Reference workflows](PHASE_9.md#completed-on-main) | Four real apps built on Slice 2A/2B APIs (`/workflows`: Standard Dashboard, Login, Order, Multi-Step Form) with live `ThemeScope`/`Density`/`MotionPolicy` survival | **Shipped (`5f85297`)** |
| [Slice 3B · Blocks, API audit & release](PHASE_9.md#completed-on-main) | Reusable `primitives`-only `ariadyne_ui::blocks`, idiomatic Rust/Dioxus 0.7 API audit ([API_MIGRATION.md](API_MIGRATION.md)), feature-gated `doc_snippets`, minimal-consumer Wasm (`319 KB` gz9) + external consumer build, attribution & D1 check | **Shipped (`e78ed8f`)** |
| [Phase 10 · Waves 10A, 10B, 10B-2, 10C & 10C-2](PHASE_10.md#completed-on-main) | Assembly tail-settle & batched `morph.rs`, `[profile.release-fast]` + `[profile.dev-web]` + verified provenance reuse, `[data-morph-isolate]` + O(1) `morph.rs`, `blocks::virtual_table` & 10k `/workflows` watchlist, 13 audit correctness & live-chart fixes, scoped `SurfaceStyle`/density/nested light-in-dark, market tokens/typography & WebGL2 priority yield, 6-tier grouped tests, Composition clipping fix, selectable sleep-free smoke (`just quick`/`smoke`/`verify`), locked mirror LRU & parallel CI | **Shipped (`e1e1fd6`)** |
| [Phase 10 · Wave 10D](PHASE_10.md#completed-on-main) | Pre-1.0 API 1.0 unification (`Controlled<T>`, `form.rs`, `id.rs`, uniform `disabled`, native events, typed props, explicit CSS tier map + `[dir="rtl"]` sweep), real Chromium SSR→hydration shared with minimum-tier `just dev <name>` (`10.28 s` edit+smoke), Cargo `.d` dep-info reuse & resumable `just verify` (`110/110`, `0` skips), `just wasm-budget` & CI/Pages artifact reuse | **Shipped (`98b838f`)** |
| [11A–11D · Reusable UI](PHASE_11.md#delivery-order) | Independent consumer tests, API and accessibility review (incl. `Tabs` `force_mount` CSS parity), CSS layer fix and opt-in host isolation (L1 coexistence), opt-in Tailwind L2 evaluation (rejecting L3), and 11-crate (post-ADR-002/003 + `grid` + `workflow-editor`) versioned distribution | **Shipped (`v0.2.0` Git tag; `publish = false`)** |
| [11E · Layout & developer onboarding](PHASE_11.md#1-source-explorer-and-installation) | Source explorer (static on-demand fetch / SHA links), four `primitives` layout primitives (`Stack`, `Inline`, `Grid`, `Container`), curated responsive block recipes, public hooks index (incl. shared `use_media_query`), and tiered catalog status ledger | **Shipped (`f02f0f5c`)** |
| [11F · Application capabilities](PHASE_11.md#4-visual-theme-studio) | Visual theme studio (no `serde/derive` in foundation), non-macro form state and validation, opt-in editable Data Grid (`ariadyne-grid`), Toolbar, Bottom Nav, hold confirmation, conditional Input Phone (deferred), and graduated opt-in visual workflow editor (`ariadyne-workflow-editor`) | **Shipped (`v0.2.0`)** |
| [Developer workflow](DEVELOPER_WORKFLOW.md) | Isolated development and hydration specimens, dependency-aware reuse, resumable verification, browser selectors, CI artifact reuse and scaffolding | Ongoing |
| [Component, block and theme expansion](EXPANSION.md) | **Batches 1–5 shipped**: `primitives`-only components (`Meter`, `SearchHighlight`, `ColorSwatch`, `ColorContrast`, `ColorSwatchPicker`, `ColorField`, `Rating`, `AnnotatedText`, `ActivityCalendar`, `CodeComparison`, `BorderBeam`, `CircuitBoard`, `AppliedFilters`, `BulkActionBar`, `BulkSelectAllCheckbox`), blocks (`RecordsWorkspace`, `CapacityInspector`, `SavedViewPicker`), `use_persisted_preset`, `/workflows` tabs with applied filters, saved views and bulk selection, real SSR→hydration (`8/8`) | **Batches 1–5 shipped** |
| [Docs track (Parallel)](PHASE_9.md#docs-site-track-non-blocking) | Docs-site bundle size, cold-load polish and preview UX (`apps/docs`, `apps/docs-embed`); never blocks library slices | Ongoing |

## Component, block and theme expansion

Follow the [eight priorities from the architecture review](PHASE_11.md#expansion-after-the-first-consumer) for new work. The [first expansion](EXPANSION.md#first-slice) started from `006f316` and established these patterns.

- **Components.** Use `SearchHighlight` for matching record text and a bounded `Meter` for quota use. Include accessible text and edge cases.
- **Blocks.** Compose a records workspace and capacity inspector from reusable controls. Demonstrate editable sample data in `/workflows`. Applications retain ownership of records and drafts.
- **Theming.** Support opt-in persistence of named presentation presets independently of palette choice. Check invalid identifiers, independent scopes and a live switch preserving a draft and selection.

Keep original specimens separate from the generated Cojeev inventory and preserve familiar defaults. Check shared exports, CSS generation and browser selectors against the [consumer checklist](PHASE_11.md#component-checklist) and feature tiers.

---

## Parallel track: Live Rust documentation site (`apps/docs`) & GitHub CI / Pages

ARIADYNE’s Rust/Dioxus site is adapted from the original [Cojeev UI](https://github.com/luv-jeri/cojeev-ui) documentation (see **D15** and **D16** in [PLAN.md](PLAN.md)), separate from `apps/gallery` so isolated specimen and hydration builds stay fast and free of site chrome.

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
  - Hook-order guard (`cargo test -p ariadyne-ui --test hook_order --locked`), event-downcast guard (`cargo test -p ariadyne-ui --test event_downcast --locked`), zero-warning rustdoc (`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`), and native + wasm32 Clippy for all nine feature tiers (including opt-in `grid` and `workflow-editor`).
  - Build the root site, Pages site and gallery separately. Report both site binaries' raw and gzip -9 bytes before and after `wasm-opt -Oz`. Run root and Pages smoke and the browser regressions with zero skips.
- **`.github/workflows/pages.yml`** (`workflow_run` after CI on `main` + `workflow_dispatch`):
  - Reuses validated `pages-validated-<sha>` CI artifacts via `prepare-from-ci` when `BASE_PATH == /ariadyne-ui`, or builds via [the shared builder](../tools/docs-build.mjs) on manual dispatch / custom base paths.
  - Optimize both asset directories with `wasm-opt -Oz` and report both sizes.
  - Copy `index.html` → `404.html` (SPA fallback for deep links like `/docs/button`) and emit `.nojekyll`.
  - Deploy with `actions/upload-pages-artifact` + `actions/deploy-pages` (OIDC, no PATs).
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
- crates.io publishing decision (historical **D1** pin resolved in [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md); Git `v0.2.0` tagged with `publish = false`, 11-crate crates.io publishing deferred past `v0.2.0`).
