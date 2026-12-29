# Roadmap

Live component status is in [INVENTORY.md](INVENTORY.md). Architecture decisions and the phase log are in [PLAN.md](PLAN.md). This document tracks the component wave history and the parallel live Rust/Dioxus documentation site (`apps/docs`) + GitHub CI/Pages track.

## Current status

- **Phases 0–8 complete.** All 172 Cojeev entries have live documentation. [PLAN.md](PLAN.md#phase-8-release-measurements) retains the historical measurements. The SSR smoke tests compare server renders. Browser hydration and sustained interaction performance need separate evidence.
- **Phase 9.2F is at local review.** [Paired full guides](PERFORMANCE.md#92f-component-navigation-and-startup) reached usable controls sooner on desktop Firefox and Chromium. The primary frame survives compatible route changes, the desktop index waits for a wide viewport, and the assembled site shares font URLs. The [Galaxy S24 Ultra report](PERFORMANCE.md#firefox-component-switching) still needs physical verification. Keep Full motion. Hold before active morph work and device validation. See the [execution order](PHASE_9.md#execution-order).
- The static site has two binaries. The host renders 47 inline examples. The embed renders 125 other examples plus widgets. See [host dispatch](../apps/docs/src/examples/mod.rs), [shared routing](../apps/docs-embed/src/routing.rs) and [embed tests](../apps/docs-embed/src/tests.rs). The number of live iframe instances on a page depends on the variant gallery.
- `just docs` serves the host alone. For the full optimized site, run `just docs-build` (or pass a base path such as `just docs-build /ariadyne-ui`).

---

## Independent development after the port

| Wave | Deliverable | Decision at review |
| --- | --- | --- |
| [9.2D1](PHASE_9.md#92d1--menu-style-recalculation) | Menu style recalculation | Can a narrower update speed up reopening during Assembly? |
| [9.2D2](PHASE_9.md#92d2--dense-svg-motion) | Dense SVG motion | Can path work fall while preserving geometry and sparse performance? |
| [9.2D3](PHASE_9.md#92d3--frame-priorities) | Combined controls, Canvas and WebGL workload | Which decorative work can yield without changing interaction, timing or fidelity? |
| [9.2E0](PHASE_9.md#92e0--published-docs-and-measurement) | Live docs, replay and probe controls | Where does time go between input and visible feedback? |
| [9.2E1](PHASE_9.md#92e1--overlay-lifecycle) | First open, exit reversal and remount | Which setup or layout work can we remove safely? |
| [9.2E2](PHASE_9.md#92e2--scaling-and-invalidation) | Up to 5,000 verified mounted controls | Does traversal, invalidation or drawing dominate? |
| [9.2E3](PHASE_9.md#92e3--shared-animated-geometry) | Particle and HTML alignment | Would shared geometry save work without a frame offset? |
| [9.2E4](PHASE_9.md#92e4--rendering-efficiency) | Conditional serialization and rendering experiments | Can we retain a resource saving without hurting input? |
| [9.2E5](PHASE_9.md#92e5--low-end-hardware-and-quality) | Device validation and quality options | Full fidelity retained. Device validation continues in 9.2H. |
| [9.2F](PHASE_9.md#92f--component-navigation-and-startup) | Persistent primary preview, demo teardown, cold startup and asset delivery | [Retain locally](PERFORMANCE.md#92f-component-navigation-and-startup). Delivery size, host memory growth and phone evidence remain open. |
| [9.2G](PHASE_9.md#92g--active-motion-and-geometry) | Active geometry, invalidation and rendering during morphs | Which frame costs can we remove while retaining the full motion and responsive controls? |
| [9.2H](PHASE_9.md#92h--firefox-and-device-validation) | Firefox on Android, lower-end hardware, frame pacing and quality review | Do the retained changes hold up on physical devices? Review outstanding 9.1 and 9.2 evidence before 9.3. |
| [9.3](PHASE_9.md#93-and-96--preset-blocks) | Live dashboard, login, order entry and multi-step form | Can applications keep drafts, selection, focus and scroll during updates? |
| [9.4](PHASE_9.md#94--colour-generation-and-scope) and [9.5](PHASE_9.md#95--surfaces-density-and-motion) | Scoped themes, chart roles, surface geometry, density and motion | Do the same workflows survive presentation changes and hydration? |
| [9.6](PHASE_9.md#93-and-96--preset-blocks) | Reusable blocks extracted from working applications | Can a consumer replace data, callbacks and visuals without copying behaviour? |
| [9.7](PHASE_9.md#97--rust-and-dioxus-api-review) | Idiomatic Rust APIs, examples and migration guide | Can a separate Dioxus application adopt and upgrade the library? |
| [9.8](PHASE_9.md#98--release-readiness) | Browser, device, accessibility and distribution evidence | Which configurations are supported and what still blocks publication? |

Use [focused checks](PHASE_9.md#verification-throughout-phase-9) during development. The [dashboard workload](PHASE_9.md#93-acceptance-workload) targets 30–60 seconds for 20 cycles. Reserve longer investigations for observed issues. The workflow descriptions below record the existing CI and Pages setup.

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
