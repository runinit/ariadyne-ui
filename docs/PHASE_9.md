# Phase 9 · Performance, Foundations & Blocks

**Status (2026-12-29)** — **Phase 9 is complete on `main`.** All six slices — 9.2A–9.2F performance foundations (`9b30d74`), **Slice 1 · Active motion & rendering** (`abb0a1b`), **Slice 2A · Themes, colour resolver & scope** (`569d607`), **Slice 2B · Surfaces, density & Rust exports** (`9b87c51`), **Slice 2C · Composition & Assembly smoothness** (`4726ea4`), **Slice 3A · Four reference workflows** (`5f85297`), and **Slice 3B · Blocks, API audit & release** (`e78ed8f`) — are shipped and verified on `main`. Only the non-blocking docs-site track remains ongoing.

ARIADYNE is an independent Rust and Dioxus design system. Cojeev provides the visual and behavioural baseline while we evolve toward idiomatic Rust APIs, fast runtime rendering, extensible theming, and clean geometry. Preserve attribution, familiar defaults, and full-fidelity motion.

[Decisions D17–D20](PLAN.md#decisions) set the architectural direction. Historical Phase 9.1–9.2F benchmark notes live in [PERFORMANCE.md](PERFORMANCE.md). Keep the generated [inventory](INVENTORY.md) focused on upstream.

---

## Completed on `main`

- **9.2A–9.2F performance foundation (`9b30d74`):** Deferred companion gallery iframes (`-15` to `-17 MiB` Wasm on load), static `<head>` embed CSS + shared host font URLs (`-307 KB` cold transfer), overlay/menu overhaul + zero idle rAF, resting/scroll morph caching, persistent primary preview iframe (Firefox p95 route switch `302 → 158 ms`, Chromium `245 → 169 ms`), immediate route scroll reset (`1,360 → 150 ms`), mobile desktop-nav deferral, sidebar stability, and `1×1` canvas teardown.
- **Slice 1 · Active motion & rendering (`aae92dc`, `abb0a1b`):**
  - Fast `mul_add`-exact 2-digit SVG path serializer (`write_path` / `push_fixed2` in [geometry.rs](../crates/ariadyne-ui/src/motion/geometry.rs)), verified bit-identical across 60,003 swept float edge cases.
  - Zero-allocation per-frame scratch buffer reuse (`Frame`, `Live::drawn`, echo path) and dead `sin()`/`exp()` skip in [body.rs](../crates/ariadyne-ui/src/motion/body.rs) and [morph.rs](../crates/ariadyne-ui/src/motion/browser/morph.rs).
  - Scoped `FlowGroup` CSS custom properties (`--glide-*`, `--hov-*`, `--trail-*`) directly onto their own `.v-glide__pill` / `.v-glide__hover` / `.v-glide__trail` spans with cached thousandths in [flow_group.rs](../crates/ariadyne-ui/src/motion/browser/flow_group.rs) (eliminating per-frame 114+ descendant style recalcs and CSSOM reads), plus cached style writes in [flow_presence.rs](../crates/ariadyne-ui/src/motion/browser/flow_presence.rs).
- **Slice 2A · Themes, colour resolver & scope (`c50992c..569d607`):**
  - Replaced `appearance_tokens.rs` with `ariadyne_ui::theme` (`Rgb`/`Rgba` checked parsing, data-driven `ThemeSpec`/`ThemeVariant`, WCAG 2.2 contrast diagnostics & saturation reporting, built-in Paper/Tide/etc. + Rosé Pine Dawn/main/Moon, `ThemeScope` nested subtree provider, portaled `Toast` style joining, and versioned `ThemePreferences` persistence).
  - Migrated all chart consumers off decorative accents onto dedicated `ChartRole` / `--chart-*` tokens (`4324b04`).
  - Added typed host↔embed `PreviewPresentation` messaging, Rosé Pine & custom theme showcase, and removed duplicated `docs.css` stage tokens (`35b510c`).
  - Added permanent 79-token `tokens.css` drift guard (`tests/theme_tokens_drift.rs`, `tools/tokens.py --check`) and real browser SSR hydration + nested scope test suite (`theme_scope_hydration.test.mjs`, 31/31 `perf-test` + 40/40 `docs-smoke` green) (`569d607`).
- **Slice 2B · Surfaces, density & Rust exports (`0225536..9b87c51`):**
  - Added `ariadyne_ui::surface` (`Corner`, `CornerSpec`, `SurfaceStyle`, `ContentClearance`, `ControlRadius`), rigid cut-corner `Button` / `ButtonGroupItem` with RTL mirroring, small-size clamping, stable rectangular hit bounds, 44 px touch targets, and unclipped focus rings (`1e2aa61`).
  - Fixed all 4 grouped-control radius bugs in `flow_group.rs` & `flow-press.css` (`0px` square preserved, `Place::differs` compares radius, style/surface observation without feedback loops) and added `BlendedPath` scratch reuse in `ShapeMorph` (`1e2aa61`).
  - Added independent `Density` (`Standard`/`Compact`), `MotionPolicy`, and `PresentationPreset` across `ThemeScope`, `AppearanceProvider`, and `PreviewPresentation` (`1e2aa61`, `9b87c51`).
  - Added Bento layout validation with unconditional hook order and replaced legacy React JSX generators in `bento_grid.rs` (`export_bento`) and `shape_artwork.rs` (`shape_artwork_code`) with `syn`-verified Rust/Dioxus 0.7 RSX exporters (`0225536`).
  - Added Slice 2B docs showcases & `surfaces_density.test.mjs` (`docs-smoke` 40/40, `perf-test` 35/35, 7/7 `check-features`, `button-group` 22/24 exact + 2 at 0 px) (`9b87c51`).
- **Slice 2C · Composition & Assembly smoothness (`9d5e81c..4726ea4`):**
  - Replaced per-frame `AssemblyPart` layout-box writes with GPU-composited `transform: translate3d(...) rotate(...) scale(...)` anchored once at destination, added `AssemblyPoseTable` numeric poses in `frame.rs`'s `repeat_late` phase, batched Canvas 2D particle arcs by quantized alpha + colour, and prevented `@layer cojeev-flow` from adding a 240 ms CSS `transform` transition to in-flight parts (`9d5e81c`).
  - Cached active `shape-rendering="auto"` (restoring `"geometricPrecision"` at rest) and cycling fill in `morph.rs` while skipping still-host pointer polling (`02055cd`).
  - Added `tools/perf/test/composition_smoothness.test.mjs` verifying gather `Layout` reflows fell from ~88 / ~223 ms to 4 / 0.70 ms (`maxLayoutBoxChanges: 0`), Canvas 2D particle calls fell from ~720/frame (~144 fills) to ~14/frame (4 fills), and `0` idle/offscreen/reduced-motion rAF callbacks (`perf-test` 38/38 at `--test-concurrency=2`, `docs-smoke` 40/40, 7/7 `check-features`, 112 `organism-composition`/`organism-assembly` parity frames verified) (`4726ea4`).
- **Slice 3A · Four reference workflows (`5c9c160..5f85297`):**
  - Added `/workflows` top-level showcase route, navigation links, and shared live `ThemeScope` presentation bar (Paper, Tide, Rosé Pine, Rosé Pine Moon, custom `ThemeSpec` `"Atelier"`, Light/Dark, `Density::Standard`/`Compact`, `MotionPolicy`, and cut-corner `SurfaceStyle` toggle) without remounting active workflow subtrees (`5c9c160`).
  - Built all four reference workflows on Slice 2A/2B foundations while keeping `apps/docs` free of `charts`/`webgl`: Standard Dashboard (live batch ticks preserving open row menus/selection/focus/scroll + `ChartRole` embed & chart-free table alternative), Order (exact checked `i64`/`i128` minor-unit arithmetic, separate raw draft vs committed parsed cents, review/edit-back, `SubmitGuard`), Login (native `<form>`, reveal toggle, inline + summary error focus, pending/retry, redacted `Debug`, zero password persistence), and Multi-Step Form (draft held above transient steps across Back/Next/validation/theme/density switches) (`1b59330`).
  - Added `/workflows` SSR coverage and `tools/perf/test/reference_workflows.test.mjs` (`check` 1,182 passed, 7/7 `check-features`, `docs-smoke` 40/40, `perf-test` 43/43 at `--test-concurrency=2` including 5/5 reference workflow tests) (`5f85297`).
- **Slice 3B · Blocks, API audit & release (`04983e9..e78ed8f`):**
  - Polished core control ergonomics (`ButtonType` enum on `Button` and forwarding wrappers, `ReadSignal<bool>` `disabled`, `#[props(into)]`/`#[props(default)]` on `Tabs`/`Select`/`Chart*`, `ThemeScope::preset`, checked constructors on `ThemeSpec`/`Chart*`, `#[must_use]`, enriched `prelude`) and documented breaking changes in [API_MIGRATION.md](API_MIGRATION.md) (`04983e9`, `e78ed8f`).
  - Extracted reusable `primitives`-only preset blocks into `ariadyne_ui::blocks` (`login`, `form_wizard`, `order` with exact `MoneyCents`/`DraftMoneyInput`/`SubmitGuard`, `dashboard` with `DashboardShell`/`MetricCard`/`SwitchableMetricsPanel`/shared `build_interval_series`) + token-based `styles/blocks.css`, and dogfooded them across `apps/docs/src/workflows/` and `apps/docs-embed` (`-1,021` net lines) (`7e10b1f`, `255249b`).
  - Added feature-gated compile + SSR snippet verification in `crates/ariadyne-ui/tests/doc_snippets.rs` (`primitives` 7/7, `core` 8/8, `overlays` 8/8, `charts` 9/9, `--all-features` 11/11), updated `NOTICES.txt` (Rosé Pine MIT attribution) and `README.md`, and verified clean external consumer builds + minimal-consumer Wasm budgets (`primitives-minimal` `319.1 KB` gz9, `core-minimal` `319.5 KB` gz9, `primitives-blocks-login` `421.9 KB` gz9 proving unused blocks DCE; D1 retains `publish = false` while `dioxus-primitives` stays pinned to `v0.7` `8db95e8`) (`e78ed8f`).
  - Full gates: `check` (`1,215` passed), `check-features` (7/7), `docs-smoke` (`40/40`), `perf-test` (`43/43` at `--test-concurrency=2`), and zero new regressions across 8-component `parity`.

---

## Six-slice execution & orchestration plan

Merge each slice to `main` on completion. Use **core-first + disjoint parallel fan-out** with **no nested orchestrators**: one coordinator lands the shared Rust types/contracts first, then fans out disjoint file ownership across **native Flash workers**, **Pi DeepSeek V4.1 Flash (high)**, and **Codex Astra Medium** once the core compiles cleanly. Each wave thread reports completion back to the coordinator thread (`notifyOnCompletion: true` + `t3_thread_send`) so the next wave merges, pushes, and launches automatically.

| Slice | Branch | Orchestration | Scope | Status |
| --- | --- | --- | --- | --- |
| **1 · Active motion** | `track-1-active-motion` | Solo | Fast `push_fixed2` serializer, zero-alloc `Body`/`Live` scratch, layer-scoped `FlowGroup`/`FlowPresence` | **Shipped (`abb0a1b`)** |
| **2A · Themes & scope** | `track-2a-themes` | Core first → 3 parallel workers | `ariadyne_ui::theme`, `ThemeScope`, Rosé Pine + custom themes, `ChartRole`/`--chart-*`, typed `PreviewPresentation`, `tokens.py` drift guard, browser SSR hydration | **Shipped (`569d607`)** |
| **2B · Surfaces, density & Rust exports** | `track-2b-surfaces` | Core first → mixed parallel workers | `CornerSpec`/`SurfaceStyle` contract, `flow_group` square-radius & style-update fixes, cut-corner `Button`, `ShapeMorph` `BlendedPath` scratch reuse, Bento layout validation, Rust/RSX exporters replacing React JSX in Bento & ShapeArtwork, independent density & motion presets | **Shipped (`9b87c51`)** |
| **2C · Composition & Assembly smoothness** | `track-2c-composition-smoothness` | Core first → targeted parallel checks | Eliminate per-frame `AssemblyPart` layout reflows (GPU-composited `transform` travel), batch Canvas 2D particle rendering + shared numeric part poses, active `morph.rs` `shape-rendering` hint | **Shipped (`4726ea4`)** |
| **3A · Reference workflows** | `track-3a-blocks` | Up to 4 mixed parallel workers (disjoint) | Four real apps built once on Slice 2A/2B APIs: Standard Dashboard, Login, Order, Multi-Step Form | **Shipped (`5f85297`)** |
| **3B · Blocks, API audit & release** | `track-3b-release` | Core first → targeted parallel polish | Reusable preset blocks (`ariadyne_ui::blocks`), idiomatic Rust/Dioxus 0.7 API audit (`API_MIGRATION.md`), compile-checked RSX doc snippets, minimal-consumer Wasm budget (`319 KB` gz9) + external consumer verification, D1/attribution check | **Shipped (`e78ed8f`)** |
| **Docs (Parallel)** | — | Independent | Docs-site delivery and UX polish (`apps/docs`, `apps/docs-embed`); never blocks library slices | Ongoing |

---

## Slice 2A · Themes, colour resolver and scope

Keep one crate, plain layered CSS, Rust geometry, pinned primitives where they fit, and Rust-owned browser rendering. Land the **final idiomatic Rust types directly** (no temporary legacy wrapper layer).

### Core phase (coordinator owns shared types & contracts)

1. **Checked colour & data-driven theme types:**
   - Checked `Rgb` / colour constructors with explicit validation errors (never silently turning malformed hex channels into `0`).
   - Data-driven `ThemeSpec` / `ThemeVariant` (separate surfaces, foreground seed, accents, and optional explicit role overrides) so applications supply complete custom themes without editing a built-in enum. Keep Paper and Tide defaults intact and add **Rosé Pine** (Dawn for light; main/Moon for dark) with pinned source colours and attribution.
2. **Pure Rust role resolver & contrast feasibility:**
   - Resolve surfaces, readable text, action face/foreground pairs, edges, focus, statuses, and independent semantic/chart roles (categorical series, sequential/diverging scales, positive/negative/neutral).
   - Separate **preferred contrast targets** (which may saturate on dark insets) from hard **WCAG 2.2 minimums** (`4.5:1` text, `3:1` required graphical boundaries) evaluated on final composited colours (including opacity treatments like Bento's 78% hint). Return achieved contrast and saturation diagnostics; reject unsafe explicit overrides with the affected role and background.
3. **Scoped Dioxus presentation (`ThemeScope`) & versioned persistence:**
   - Resolve each scope from explicit local overrides plus inherited defaults, emitting CSS custom properties on the scope container without clobbering sibling scopes or remounting subtrees (nested Paper outer shell + Tide inner panel retains DOM nodes, text input caret, open overlays, and chart selection across live switches).
   - Bridge effective presentation across top-layer portals where needed.
   - Store compact versioned choices (variant IDs by mode, contrast, explicit preferences)—never resolved token maps—with legacy `cojeev-appearance` migration and caller-owned or opt-out storage.

### Parallel fan-out (disjoint file ownership once core compiles)

- **Worker A — Chart role migration:** Migrate [chart_geometry.rs](../crates/ariadyne-ui/src/ui/chart_geometry.rs) and chart consumers off decorative accents onto dedicated chart roles (`--chart-*` / `ChartRole`), aligning CSS aliases and Rust cycles, preserving tooltips, legends, inactive 48% opacity, and series identity.
- **Worker B — Docs host/embed typed presentation & `docs.css` cleanup:** Share a typed, versioned, origin/source-validated presentation message across [apps/docs/src/examples/frame.rs](../apps/docs/src/examples/frame.rs) and [apps/docs-embed/src/main.rs](../apps/docs-embed/src/main.rs) (decoupled from demo reset keys so theme switches never remount examples); wire Rosé Pine & custom theme showcase; remove the duplicated/incomplete stage token blocks in [apps/docs/assets/docs.css](../apps/docs/assets/docs.css).
- **Worker C — Drift guard & real browser SSR hydration test:** Add a permanent unit test verifying all 79 resolved Paper defaults in light and dark (plus all 21 contrast slider stops and fractional/boundary inputs) against [tokens.css](../crates/ariadyne-ui/styles/tokens.css) (and add generator support for default colour declarations while keeping spacing/type/cascade authored). Add a real browser hydration test verifying saved preferences, deterministic IDs/ARIA, and retained edits.

---

## Slice 2B · Surfaces, density and Rust exports

Keep three geometric concerns separate, landing final idiomatic Rust types (`CornerSpec`, `SurfaceStyle`, `Density`, `MotionPolicy`):

| Kind | Source of truth | Derived work |
| --- | --- | --- |
| Decorative | Authored equation or canonical path ([shapes.rs](../crates/ariadyne-ui/src/motion/shapes.rs)) | Signature contours, morphs, export, WebGL extrusion |
| Interactive | Native control, semantic state, logical corners & treatment | Face, content-safe clearance, rectangular hit bounds, unclipped focus ring, press feedback |
| Layout | Validated Bento rectangles, tile identity, adjacency & seed ([bento_grid.rs](../crates/ariadyne-ui/src/ui/bento_grid.rs)) | Shared reversed seams, bounds, clearance, keyboard/tap editing |

### Core phase
- **Grouped-control surface agreement:** Fix the 4 grouped-control radius bugs in [flow_group.rs](../crates/ariadyne-ui/src/motion/browser/flow_group.rs) and [flow-press.css](../crates/ariadyne-ui/styles/flow-press.css) (`0px` square radius falling back to `999px` pill, `Place::differs` ignoring radius changes, missed style-only mutations, pill CSS override). Distinguish explicit square corners from unspecified radii; preserve deliberate Notebook/Underline tab indicators.
- **Cut & asymmetric corners:** Introduce `CornerSpec` / `SurfaceStyle` and prove it on `Button` (8 px top-end & bottom-start cuts: rigid non-interactive face, stable rectangular native hit bounds, conservative content padding, RTL mirroring, small-size clamping, unclipped focus rings, 44 px touch targets).
- **`ShapeMorph` scratch reuse:** Reuse `BlendedPath` scratch buffers in [shape.rs](../crates/ariadyne-ui/src/ui/shape.rs) (matching `ShapeArtwork`) so active shape morphs avoid per-frame path reparsing.

### Parallel fan-out
- **Worker A — Bento validation & Rust/RSX exporters:** Validate Bento layouts before geometry allocation with unconditional hook order, and replace the legacy React JSX code generators in [bento_grid.rs](../crates/ariadyne-ui/src/ui/bento_grid.rs) (`BentoBuilder` Copy layout) and [shape_artwork.rs](../crates/ariadyne-ui/src/ui/shape_artwork.rs) with idiomatic Rust/Dioxus RSX exporters sharing the normalized data model.
- **Worker B — Independent density & motion presets:** Compose colour theme, density (standard/compact), surface geometry, typography, and motion independently—changing one preserves the others and never resets drafts, focus, touch targets, or navigation history.

---

## Slice 2C · Composition & Assembly smoothness

Follow-up real-device performance pass based on Firefox Android (Galaxy S24 Ultra) feedback showing residual stutter during `OrganismComposition` and `OrganismAssembly` animations:

1. **Eliminate per-frame Layout reflows in `AssemblyPart` & stage height:** Replace per-frame `left`/`top`/`width`/`height` layout animations during scatter/gather travel with GPU-composited `transform: translate3d(...) scale(...) rotate(...)` (snapping to final layout boxes on settle), attacking the ~223 ms Layout cost measured in earlier Assembly Replay traces.
2. **Batch Canvas 2D particles & share numeric part poses:** Replace `ParticleRuntimeInner::read_frames()`'s per-frame 45 CSSOM string parses + `BTreeMap<String, _>` allocation with a small flat numeric pose buffer updated directly by part lanes, and batch particle arcs by colour/alpha instead of issuing 720 individual Canvas 2D calls per frame.
3. **Evaluate Gecko SVG rasterization under combined motion:** Once layout reflows and Canvas thrash are removed, verify whether `shape-rendering="geometricPrecision"` on actively deforming `svg.v-morph` outlines contributes remaining stutter on Firefox Android.
4. **Verify simply:** `just check`, `just check-features`, `just docs-build` + `just docs-smoke`, `just perf-test`, `just parity organism-composition organism-assembly`, and real device testing on Firefox Android.

---

## Slice 3A & 3B · Reference blocks, API polish and release

### Slice 3A · Four reference workflows (parallel fan-out)

Build the four workflows **once** directly on top of Slice 2A/2B foundations:

| Block | Workflow & ownership |
| --- | --- |
| **Standard dashboard** | Responsive nav, summary cards, chart + table alternative, filterable rows with stable IDs and per-row action menus. Live batch updates preserve open menus, selection, focus, and scroll. |
| **Login** | Labelled identifier/password, reveal toggle, native form submission, autocomplete, validation, pending state, error focus, retry. Caller owns auth; never persist passwords. |
| **Order** | Item selection, quantity, unit price, exact application-owned scaled totals (keeping raw draft text separate from committed value), review, edit, duplicate-submit guard. |
| **Multi-step form** | Contact/address fields, selects, dates, optional steps, review and error summary. Draft lives above transient panels so back/validation/theme/density changes preserve progress. |

### Slice 3B · Extraction, API audit & release readiness

- **Extract reusable blocks** from the four working apps with replaceable slots, icons, callbacks, and minimal Cargo feature requirements (login and ordinary forms require neither charts nor WebGL).
- **Idiomatic Rust & Dioxus 0.7 API audit:** Audit core controls (`Button`, `Select`, charts, inputs, blocks) and break remaining legacy React-shaped spellings where clearer Rust enums, checked constructors, or narrow reactive subscriptions improve ergonomics—recording explicit migration notes.
- **Docs & payload hygiene:** Compile-check displayed RSX doc snippets under their declared minimum Cargo features, and verify minimal consumer Wasm (~292 KiB gzip `primitives`/`core`) stays protected from unconditional theme/icon tables.
- **Release readiness:** Verify SSR + browser hydration, keyboard/touch/screen-reader flows, a clean external Dioxus consumer build, Cojeev attribution/licences, and the D1 crates.io vs pinned-Git publishing decision.

---

## Docs-site track (Non-blocking)

Docs-only work (`apps/docs` and `apps/docs-embed`) stays decoupled from library slices:
- Protect the persistent primary preview, shared font URLs, deferred companion gallery, and prompt route scroll reset via `just docs-smoke` and `just perf-test`.
- Investigate smaller initial docs transfers or selective embed splitting only when it yields a clear net win across deep links and repeat visits—never as a gate on `ariadyne-ui`.

---

## Verification & shipping rules

1. **Standard gate per slice:** `just check`, `just check-features`, `just docs-build` + `just docs-smoke --skip-build`, `DOCS_PUBLIC_DIR=target/dx/docs/release/web/public just perf-test`, and `just parity` on touched upstream components.
2. **One fast check for perf changes — no diagnostic paralysis:** Verify performance edits with one fast, focused check plus real hardware testing (e.g. Firefox on Android). No multi-hour synthetic benchmark suites.
3. **Keep clear CPU/memory wins** unless they cause a reproducible correctness, visual, or UX regression.
4. **Ship in small batches:** Merge each completed slice cleanly to `main` so improvements deploy immediately.

**Defer** — Large palette packs, named theme collections, a universal path compiler, new 3D dependencies, a component schema compiler, and automatic quality downgrading without physical-device evidence.
