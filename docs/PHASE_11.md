# Phase 11 · Reusable UI for Dioxus applications

**Implemented (11A–11F complete; `v0.2.0` Git tag scope locked with `publish = false`) · 1 January 2027.** A team should be able to install one control in an existing app, give it an accessible name, connect application state, style the surrounding layout and upgrade without copying interaction code. Phase 11 builds on `main` at `c989a4c9`, after the Waves 0–4 large-list `content-visibility` fixes, cold-load static-head CSS consolidation, and [ADR-002](adr/ADR-002-internal-tier-subcrates.md) (which extracted seven feature-free internal tier subcrates behind the unchanged `ariadyne-ui` facade). Historical references to `d2cc3e7f` below cite the exploratory consumer findings in [RUST_UI_ARCHITECTURE.md](RUST_UI_ARCHITECTURE.md). The [Rust/UI inventory](RUST_UI_COMPARISON.md) supplies examples to evaluate.

Keep three responsibilities in the existing workspace crates and examples. Primitives and hooks own reusable behavior and cleanup. Styled controls expose typed Rust APIs, semantics and theme roles. Blocks compose controls while the application owns its records, drafts, navigation and external actions. Offer editable layout examples when consumers need to change the markup.

**Performance and build gates.** Work in 11B–11F must preserve the Waves 0–4 budgets: `just wasm-budget`, incremental `just check` and `just check-features` latency, desktop cold CLS, and large-list `RecalcStyle`. Re-check these gates whenever changing stylesheet layering, static-head assets or crate/feature boundaries, especially in 11C.

## Delivery order

| Priority | Work | Evidence needed to finish |
| --- | --- | --- |
| P0 · 11A | Build the [independent consumer](#first-consumer) and start the [API review](#component-checklist). Decide whether to extend [wasm-budget.mjs](../tools/wasm-budget.mjs) with a Git-pinned settings-form fixture rather than maintaining two divergent consumer generators. | **Done (`dfc3535f` / `1b2f5f60`).** A reproducible settings form exposes incorrect focus, stale IDs, lost drafts, unwanted submissions and host style changes. Record current behavior before changing it. |
| P0 · 11B | Fix confirmed interaction and lifecycle gaps. Apply the checklist first to Tabs, Button, Input, Select, Combobox and Dialog, including `Tabs` `force_mount: true` visual parity on `notebook` and `rail` variants. | **Done (`f09f7b65` / `1b2f5f60`).** Regression tests cover each fix, including two instances and a parent that declines a change. Document any behavior change and migration. |
| P0 · 11C | Fix CSS layer placement (`<name>.base.css` moved below `@layer utilities`), pass the embedded-CSS architectural decision gate, offer [opt-in CSS isolation](#embedding-in-an-existing-app) (L1 coexistence), and evaluate the opt-in [Tailwind CSS 4](#tailwind-css-4) token-bridge recipe (L2) while rejecting L3 (`tw_merge`). | **Done (`8d3ed083` / `1b2f5f60`).** Plain host elements keep their styles in embedded mode. Existing full-page apps retain their appearance. Conflicting utility properties and `:root` token collisions are verified, and Waves 0–4 perf budgets hold. |
| P0 · 11D | Establish [versioned distribution](#distribution-and-upgrades). Verify fresh outside-workspace Git installs across the post-`ADR-002`/`ADR-003` 9-crate workspace and evaluate the exact `dioxus = "=0.7.10"` pin. | **Done (pre-tag) on `f5e59089`.** Clean Git installs (`primitives`, `overlays`, `embedded-styles`, `full`), `1b2f5f60 → f5e59089` upgrade, 136-byte `manganis` path check, missing-feature diagnostic, and `=0.7.10` pin evaluation verified; tag & crates.io publish remain explicit release decisions. |
| P1 · 11E | [Priorities 1–3](#1-source-explorer-and-installation) · Source explorer, **four native `primitives` layout primitives (`Stack`, `Inline`, `Grid`, `Container`)**, curated responsive block recipes and public hooks, plus a tiered catalog status ledger. | **Done.** `196/196` catalog tier tests covered (`0` missing) via [api-ledger.mjs](../tools/api-ledger.mjs); `23` public hooks indexed at `/hooks` (`use_media_query`, `use_clipboard`, `use_press_hold`); 4 layout primitives add `+534 B` CSS gz9 and `±0 B` minimal raw Wasm; on-demand static `sources/` source explorer (zero `include_str!`) and 25 search aliases live; 12 docs-only responsive block recipes across 6 families live at `/recipes`. |
| P2 · 11F | [Priorities 4–8](#4-visual-theme-studio) · Theme studio, form state, opt-in editable grid, practical controls (with conditional `InputPhone`) and an opt-in workflow editor prototype. | **Done (graduated for `v0.2.0`).** Wave 1: portable v1 JSON theme codec + `/theme-studio`, non-macro `form_state` engine, `Toolbar`/`BottomNav`/`HoldButton`. Wave 2+: opt-in `crates/ariadyne-grid` / `grid` feature (`EditableDataGrid`) and graduated opt-in `crates/ariadyne-workflow-editor` / `workflow-editor` feature (`WorkflowEditor`, `0 B` CSS delta and noise-floor Wasm delta on `primitives-minimal`/`core-minimal`, `201/201` catalog tier tests, `0` missing; `InputPhone`, `just new`, desktop/mobile packaging probe, and Tier 2 manual a11y sign-off deferred past `v0.2.0`). |

## First consumer

Keep one minimal Dioxus app outside the workspace. Before creating a separate fixture generator, evaluate extending [wasm-budget.mjs](../tools/wasm-budget.mjs) with a Git-rev mode and a settings-form consumer so external-build scaffolding stays in one place. Install `ariadyne-ui` by Git revision with defaults off and only `primitives`. Start with the [tested Tabs example](RUST_UI_ARCHITECTURE.md#two-tab-sets-inside-a-settings-form), render `AriadyneStyles` once, and add a plain heading, button and input outside the library UI. Use local submit counters and inspect `FormData`. No network actions are needed.

1. Put **Profile** and **Team** tab sets in one form. Repeat the same tab values in both. Type a native draft, leave the panel, change the theme and return. Check both sets before, during and after the switch.
2. Test default unmounting and retained panels separately. At `d2cc3e7f`, unmounting drops an uncontrolled draft and leaves an inactive trigger pointing at an absent panel. Resolve dangling relationships and document draft ownership. Preserve the current mount policy until the cost and compatibility of a change are reviewed.
3. For retention, control the selection and set `force_mount: true` plus `hidden` derived from selection on each panel. Verify the draft survives and inactive content cannot take focus. Hidden enabled fields still submit. Demonstrate disabling or excluding inactive fields when the application needs active-only submission. **Confirmed CSS regression for 11B:** [tabs.rs](../crates/ariadyne-primitives/src/ui/tabs.rs) omits `data-tabs-managed` when `force_mount: true`, which drops single-cell grid placement and `notebook`/`rail` panel chrome keyed on `> [data-tabs-managed]` in [tabs.css](../crates/ariadyne-ui/styles/tabs.css); 11B must restore `notebook`/`rail` layout parity under retained/force-mounted panels.
4. Assert unique IDs, named tablists, selected state, arrow-key focus, Tab into the active panel, no accidental submission, one explicit Save and predictable reset. Repeat with touch and reduced motion. Add an overlay-tier case for nested dismissal, focus restoration and scroll-lock cleanup.

## Component checklist

Start from the [195 documented entries](RUST_UI_ARCHITECTURE.md#1-how-similar-are-they) at `d2cc3e7f` (172 ports, 15 additions and eight blocks) and reconcile them with the facade exports in [lib.rs](../crates/ariadyne-ui/src/lib.rs), including subcomponents and hooks without pages. Keep the [generated port inventory](INVENTORY.md) intact. Split tracking into two tiers so 11E does not stall on a manual spreadsheet:

1. **Automated ledger:** Derive the public export and catalog inventory from [public_api_surface.rs](../crates/ariadyne-ui/tests/public_api_surface.rs) and [inventory.json](inventory.json), recording Rust path, feature, page, and automated tier, snippet and hydration coverage.
2. **Deep behavioral and screen-reader sign-off:** Prioritize manual keyboard checks, risk classification, disposition (verified, gap, intentional with reason, or untested) and recorded assistive-technology walkthroughs on high-risk form, focus, navigation and overlay controls before decorative entries.

| Check | What a consumer must be able to rely on |
| --- | --- |
| Install and learn | Show minimum features, imports, stylesheet, providers, default behavior, source link and a compiling example. Link the relevant hook, recipe and migration notes. |
| Own state | Document local defaults and controlled values where supported, including explicit empty values, external updates and reset. A callback requests a change once. A parent can decline without leaving stale visual state. |
| Compose | Identify the target element for `id`, `class`, styles, ARIA, data, form attributes and events. Exercise `Slot` and `AsChild` where supported. Check listener order, cancellation, disabled and busy behavior, and prevent nested interactive elements. |
| Use a form | Check native type, label, name, association, validation errors, submission, reset and disabled fields. State whether hiding or unmounting retains a draft, participates in submission or stops background work. |
| Navigate | Assert accessible name, role, value, expanded/selected state and valid ID relationships. Test expected keys, visible focus, Escape, focus return, touch, RTL, narrow layout, forced colors and reduced motion where applicable. Pair automated scans with keyboard tests and a recorded screen-reader walkthrough for complex controls. |
| Mount and remove | Check server rendering, hydration with pre-entered values, independent instances, nested themes, portals and remounts. Clean up observers, listeners, timers, animations and locks. Document browser-only behavior and the non-Wasm fallback. |

Use the existing [developer workflow](DEVELOPER_WORKFLOW.md). Iterate with `just quick <name>` and `just dev <name>` where registered, then run the relevant `just smoke` selectors. Add tier tests, hydration coverage and named browser scenarios where behavior lives. Compile displayed examples with `just check-displayed-snippets <route>`. The proposed `just new <component>` scaffold remains deferred in [DEVELOPER_WORKFLOW.md](DEVELOPER_WORKFLOW.md) and does not block 11B.

## Embedding in an existing app

The [bundler](../tools/css.py) includes [Preflight](../crates/ariadyne-ui/styles/preflight.css) and [document rules](../crates/ariadyne-ui/styles/base.css). Selecting fewer features reduces CSS but still changes the host page. Keep the full-page default. Borrow the non-interference principle from `DioxusLabs/components`: in embedded mode, components rely on self-contained resets with no forced global Preflight.

### Architectural decision gate before prototyping

Resolve these four verified codebase constraints before writing the embedded-mode prototype:

1. **Compile-time `with_static_head(true)` ([styles.rs](../crates/ariadyne-ui/src/styles.rs)):** `dx`/`manganis` collects `asset!()` metadata at compile time and injects `ariadyne.css` / `ariadyne-primitives.css` into `<head>` automatically. Embedded mode therefore cannot be purely a runtime prop on `AriadyneStyles` without the global reset still loading. Decide between a Cargo feature gate (accounting for the `just check-features` matrix and extra generated CSS bundles under `crates/ariadyne-ui/assets/`) versus decoupling static-head registration from `ariadyne-ui` while preserving D14 zero-FOUC for full-page apps.
2. **Global rules beyond `preflight.css` and `base.css`:** Scope or isolate all global touchpoints: `:root` token blocks in [tokens.css](../crates/ariadyne-ui/styles/tokens.css) (including shadcn-colliding aliases `--background`, `--foreground`, `--card`, `--popover`, `--primary`, `--secondary`, `--muted`, `--accent`, `--border`, `--input`, `--ring`, `--destructive`, `--sidebar`), unlayered disabled-cursor rules and document-wide `prefers-reduced-motion` resets in [base.css](../crates/ariadyne-ui/styles/base.css), the 52 component CSS files plus [flow-press.css](../crates/ariadyne-ui/styles/flow-press.css) and [scroll-area.css](../crates/ariadyne-ui/styles/scroll-area.css) referencing `:root`/`html`/`body`, and `document.body`-mounted runtime helpers ([morph_paint.rs](../crates/ariadyne-foundation/src/motion/browser/morph_paint.rs), [overlay.rs](../crates/ariadyne-foundation/src/motion/browser/overlay.rs), [toast.rs](../crates/ariadyne-overlays/src/ui/toast.rs)).
3. **Cascade layer hygiene ([css.py](../tools/css.py)):** Move `<name>.base.css` out of `@layer utilities` into a dedicated layer below `utilities` (for example, `@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;`). Host layout utilities then win deterministically regardless of load order while `cojeev-states`, `cojeev-flow`, `cojeev-morph` and `cojeev-accessibility` continue protecting interactive states, theme contrast, travelling paint and reduced motion. Require zero visual diff on full-page apps.
4. **Slot boundaries and browser support floor:** Distinguish unrelated host siblings *outside* the embedded root from plain host HTML *slotted inside* ARIADYNE containers (`TabsContent`, `Card`, `Dialog`). Define the exact Chromium, Firefox and Safari floor for `@scope` and `[popover="manual"]` before locking in the scoping mechanism.

Compare a host alone with the same host after mounting and removing ARIADYNE. Check computed heading, body, link, form and button styles, box sizing, scroll position and focus rings. Verify two independent scopes, nested light/dark overrides, overlays outside the subtree, initial paint and hydration. Include an existing host stylesheet in both load orders. Reject changes that alter unrelated siblings, regress Waves 0–4 perf budgets, or silently switch existing apps to embedded styling.

## Tailwind CSS 4

**Posture: L1 coexistence (mandatory in 11C) + opt-in L2 token-bridge recipe (evaluated after 11C); explicitly reject L3 component restyling.** Keep [plain CSS distribution](PLAN.md#decisions), the checked Rust theme resolver and the typed Rust API. A consumer without Tailwind should receive no additional tools, generated utilities or runtime dependency.

| Level | Commitment | Status in Phase 11 |
| --- | --- | --- |
| **L1 · Peaceful coexistence** | Move `<name>.base.css` below `@layer utilities` and offer opt-in embedded CSS with no global Preflight and no `:root` shadcn-token collisions. Supports existing `dx` + **unprefixed** Tailwind 4 hosts as well as plain-CSS hosts. | **Required in 11C.** |
| **L2 · Opt-in `@theme inline` token bridge** | A small (~25-line) host-owned CSS snippet mapping ARIADYNE tokens (`--v-canvas`, `--v-paper`, `--v-text`, `--v-border`, `--s-*`, `--r-*`, `--font-*`) to Tailwind utilities strictly for **page layout and custom wrappers** that follow `ThemeScope` light/dark/palette switches. Zero Tailwind CLI, Node or `tw_merge` in `ariadyne-ui`. | **Evaluate after 11C.** Consider a drift-checked generated bridge only if multiple apps need the same mappings. |
| **L3 · Component-level Tailwind restyling** | No `tw_merge!` and no promise that utility classes override component padding, radius, hover fill or dark-mode paint. Conflicts with `ShapeMorph` SVG outlines, `SurfaceStyle` geometry, `@layer cojeev-states`/`cojeev-flow`, WCAG-checked Rust themes and compiled Cargo crate distribution (even official `DioxusLabs/components` uses plain CSS Modules without Tailwind). | **Explicitly rejected.** |

For a host that already owns a Tailwind 4 pipeline (or adds one strictly for layout glue), an opt-in L2 bridge omits a second Preflight, scans Rust source explicitly and resolves aliases inside the active `ThemeScope`:

```css
@layer theme, base, components, ariadyne-base, utilities, cojeev-states, cojeev-flow, cojeev-morph, cojeev-accessibility;
@import "tailwindcss/theme.css" layer(theme) prefix(tw);
@import "tailwindcss/utilities.css" layer(utilities) source(none) prefix(tw);
@source "./src";

@theme inline {
  --color-ari-canvas: var(--v-canvas);
  --color-ari-paper: var(--v-paper);
  --color-ari-ink: var(--v-text);
  --color-ari-border: var(--v-border);
  --spacing-ari-1: var(--s-1);
  --spacing-ari-2: var(--s-2);
  --spacing-ari-4: var(--s-4);
  --radius-ari-md: var(--r-md);
  --font-ari-sans: var(--font-text);
}
```

With the Tailwind 4 CLI installed, run `tailwindcss -i utilities.css -o app.css --minify` from the app root before building, and load the generated sheet once alongside `AriadyneStyles {}`. Inside a `ThemeScope`, use complete utility names on host layout containers and custom wrappers so the scanner finds them. Prefer the [pure-Rust layout primitives](#2-layout-primitives-and-responsive-block-library) when an app does not already use Tailwind.

### Exploratory results

An external app used Git revision `d2cc3e7f`, `primitives`, Dioxus 0.7.10, Tailwind CLI 4.3.3 and Chromium 159. The web build succeeded despite a CLI version warning from `dx` 0.7.12.

| Variable | Cases |
| --- | --- |
| App CSS | Prefixed utilities only, prefixed full Tailwind, unprefixed full Tailwind |
| Stylesheet order | App before ARIADYNE, app after ARIADYNE |
| Viewport and input | 1024px with keyboard and pointer, 390px with keyboard, touch and reduced motion |

All 12 combinations produced the expected two or one columns without horizontal overflow. The forwarded `tw:w-full` filled the button container **only because default `.v-btn` in [button.base.css](../crates/ariadyne-ui/styles/button.base.css) never sets `width`**. At `c989a4c9`, ARIADYNE still emits `<name>.base.css` inside `@layer utilities` and `<name>.css` sidecars inside `@layer cojeev-states`, so colliding utilities were not actually exercised. Switching a nested scope from dark to light updated both utility colors while the outer scope stayed light. Arrow navigation worked and a retained tab draft survived the switch. Disabling only the app sheet left a plain heading at 15px and a plain button with a 0px border.

After transitions settled, axe reported no violations in the `main` element and could not establish the Save button background. A separate screenshot sample of that button in the unprefixed light theme gave approximately 13.7∶1 (`#f8f6f1` on `#26282d`). Other states and assistive technology still need review.

**Decision before documenting support.** Repeat the matrix in the permanent fixture with:

- **Conflicting properties** (`padding`, `height`, `border-radius`, `background`) across both stylesheet load orders, verifying that layout utilities beat `ariadyne-base` while `cojeev-states`/`cojeev-flow`/`cojeev-morph` keep protecting component state and motion.
- **Unprefixed Tailwind with shadcn-style `:root` tokens** (`--background`, `--foreground`, `--primary`, `--border`, `--ring`).
- Embedded mode (11C), overlays, production source detection, a plain-CSS control case, CSS and Wasm deltas against the same app without utilities, and other supported browsers.

Publish the L2 recipe only if the expanded matrix passes. Leave the default bundle and dependency graph unchanged.

## Distribution and upgrades

**Verified on `f5e59089` (11D complete; tag and crates.io publish held explicitly).** See the [Phase 11D Compatibility & Distribution Matrix](API_MIGRATION.md#phase-11d-compatibility--distribution-matrix) for full details.

1. Keep the tested Git revision path while [D1](API_MIGRATION.md#d1-publishing-status) holds `publish = false`. Following [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md), `dioxus-primitives` has been dropped and zero Git dependencies remain. The existing `v0.1.0` tag predates current modules and the [ADR-002](adr/ADR-002-internal-tier-subcrates.md) + [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md) 9-crate workspace split. **Exact `dioxus = "=0.7.10"` evaluation:** keep `=0.7.10` (`dioxus`, `dioxus-ssr`, `dioxus-rsx`) because crates.io's `0.7.x` line for those crates tops out at `0.7.10` (only `dioxus-asset-resolver` and `dx` CLI shipped `0.7.12`; next published crate versions are `0.8.0-alpha.*`). Re-evaluate when a newer stable Dioxus release lands.
2. Fresh minimal (`primitives`, `overlays`, `embedded-styles`) and default (`full`, no copied `Cargo.lock`) installs outside the workspace without path patches passed on `f5e59089` (`173/173` crates for `full`, fonts + `ariadyne.css` copied, `0` `focus-trap.js`, longest `manganis` `asset!()` path **136 bytes / 256 limit**, clear `E0432` diagnostic for missing `Dialog` under `primitives`). Upgrading a pinned consumer from `1b2f5f60 → f5e59089` via `rev` bump + `cargo update` removed `dioxus-primitives`, `dioxus-attributes`, `dioxus-sdk-time`, `palette*`, `phf*`, `tracing-*`, and related transitive crates from `Cargo.lock`, resolved `ariadyne-attributes v0.1.0`, rebuilt cleanly, and passed Playwright behavioral checks (tab IDs, `force_mount` drafts, `ThemeScope`, nested overlay `Escape`/focus return/scroll-lock).
3. The [release checklist](API_MIGRATION.md#release-checklist) tracks verified local gates (`just check`, `just check-features`, `just check-snippets`, `just doc`, `just wasm-budget --json`, clean install & upgrade, notices). Full optimized `just verify`, release tagging, and crates.io publication (9 workspace crates in topological order: `ariadyne-attributes` → `ariadyne-foundation` → tier crates → `ariadyne-ui` with explicit internal dependency versions) remain explicit release decisions.

## Expansion after the first consumer

These eight priorities translate the [architecture review](RUST_UI_ARCHITECTURE.md#11-what-to-do-next) into work for 11E and 11F, after the consumer foundations in 11A–11D. Use the [80-entry crosswalk](RUST_UI_ARCHITECTURE.md#10-component-crosswalk) to record which needs are covered, need a better example, warrant an extension or require a new API. Similar names alone tell us little about state ownership or keyboard behavior.

Keep shared behavior in the feature-tiered internal crates behind the `ariadyne-ui` facade. Preserve ARIADYNE's identity and Cojeev attribution, typed Rust APIs, scoped theme and surface geometry, shared overlay and motion lifecycles, and Rust chart and WebGL rendering. Apply the [component checklist](#component-checklist) to each addition. Keep optional editors and their dependencies out of `primitives` and `core`.

### 1. Source explorer and installation

**Done (Phase 11E Wave 2).** Added `.docs-install-card` (minimum feature, stylesheet bundle, `Cargo.toml` snippet, required setup), `.docs-source-explorer` fetching static copied `.rs` files on demand from `<site-public>/sources/` emitted by `tools/docs-build.mjs` (zero `include_str!`), stamped-SHA GitHub blob links via `ARIADYNE_GIT_REV`, `"layout"` catalog extension entry, and 25 search aliases in [search.rs](../apps/docs/src/search.rs) (including `DirectionProvider`, `TextareaComposer`, `use_scroll_lock`, `CopyButton`, `RadioGroup`, `Combobox`, `Stack`, `Inline`, `Container`). Verified `target/bundles/sites/docs/dev-web/root/public/sources/crates/ariadyne-primitives/src/ui/{button,layout}.rs` in `just smoke --dev desktop` and `67/67` `build_provenance.test.mjs` + `css_isolation.test.mjs` + `consumer_11a.test.mjs` tests.

[apps/docs/build.rs](../apps/docs/build.rs) already resolves `source_file` across all seven internal subcrates and [component.rs](../apps/docs/src/pages/component.rs) renders `CodePanel` (with stale `dioxus_primitives` metadata removed under [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md)). Extend the [catalog metadata](../apps/docs/src/inventory.rs) and component page with separate views of the running example and library implementation, linked to their exact revision. Show the Cargo dependency, minimum features, imports, providers, assets, related components and required setup beside the preview.

**Static Wasm constraint.** Do not use `include_str!` to bundle ~150k LOC of component `.rs` files into the `apps/docs` Wasm SPA. Emit static source files at `docs-build` time for on-demand `fetch()`, or link directly to GitHub at the stamped commit SHA.

**Acceptance.** Follow the displayed instructions for Button, Select and Tabs in a clean app. Verify the linked source and displayed examples match that release, compile and run with the advertised features, and compare changes with the previous version. Cover icon-only actions, busy submit and disabled links. Ship search aliases for Direction Provider, standalone prompt (`TextareaComposer`), copy (`CopyButton`), scroll lock (`use_scroll_lock`), Combobox and radio groups early as a low-risk quick win.

Use the [installation findings](RUST_UI_ARCHITECTURE.md#i-checked-the-published-artifacts-separately) to test every advertised command and artifact. Evaluate source diffs, CLI lookup and MCP access against the same versioned metadata. Keep a separate installer or registry conditional on a demonstrated gap in the Git or Cargo path.

### 2. Layout primitives and responsive block library

**Done (Phase 11E Wave 2).** Added `Stack`, `Inline`, `Grid`, and `Container` in [layout.rs](../crates/ariadyne-primitives/src/ui/layout.rs) (with `Space`, `LayoutAlign`, `LayoutJustify`, `ContainerSize`, `GridStackBelow`, `clamp_grid_columns`) and [layout.base.css](../crates/ariadyne-ui/styles/layout.base.css) inside `@layer ariadyne-base` (`+534 B` / `+0.52 KiB` CSS gz9, `±0 B` minimal raw Wasm), dogfooded in [consumer-check.mjs](../tools/consumer-check.mjs) and documented at `/docs/layout`. Added 12 curated docs-only editable RSX recipes at `/recipes` covering all 6 families (Login, Sidenav, Headers, Footers, FAQ, Integrations) without compiling them into `ariadyne-primitives::blocks`. Explicit non-goals retained: no `<Box>` and no `sm_*`/`md_*`/`lg_*` prop DSL.

Measured `just wasm-budget --json` (release, post-11E vs Stage B `ab488cd5`): `primitives-minimal` `702,512 B` raw (`±0 B`) / `304,097 B` gz9 (`−3 B`) / CSS `462,769 B` (`68,115 B` gz9, `+534 B`); `core-minimal` `696,946 B` raw (`±0 B`) / `302,458 B` gz9 (`−5 B`) / CSS `558,986 B` (`83,727 B` gz9, `+534 B`); `primitives-icon` `739,513 B` (`319,061 B` gz9); `organisms-composition` `1,312,378 B` (`525,576 B` gz9); `primitives-blocks-login` `855,218 B` (`361,822 B` gz9).

**Four pure-Rust `primitives` layout primitives first.** Give applications without Tailwind ergonomic, density-aware layout glue before authoring responsive blocks:

| Primitive | Role | Scope |
| --- | --- | --- |
| `Stack` | Vertical flow (forms, sections, card bodies) | Typed `Space` gap (`--s-*` plus density-aware `--card-gap`/`--card-pad`), `align`, `justify`, optional `padding`, `r#as: Option<AsChild>` for semantic landmarks (`<section>`, `<fieldset>`, `<form>`). |
| `Inline` | Wrapping horizontal rows (action bars, filter strips, card headers) | Typed `Space` gap, `align`, `justify`, `wrap` (default `true`), `r#as: Option<AsChild>`. |
| `Grid` | Responsive multi-column layouts | Intrinsic `auto-fit` CSS Grid (`minmax(min(100%, ...), 1fr)`) or fixed `columns` with a single stack-below width, typed `Space` gap, `align`, `r#as: Option<AsChild>`. |
| `Container` | Centered max-width page or section shell | `size` (`Reading`, `Narrow`, `Standard`, `Wide` / `--content-max`), `--shell-inset`, `r#as: Option<AsChild>` (for `<main>`). |

Bake in `min-width: 0`, ship ~1 KB of zero-JS SSR-safe CSS in `@layer ariadyne-base`, and dogfood them on the 11A settings form and responsive blocks. **Explicit non-goals:** no generic 50-prop `<Box>` and no per-prop responsive breakpoint DSL (`sm_*`/`md_*`/`lg_*`). Bespoke layouts use ordinary CSS or optional host Tailwind.

**Responsive block library boundary.** Cover all six families in [RUST_UI_COMPARISON.md](RUST_UI_COMPARISON.md#blocks): login, side navigation, headers, footers, FAQ and integrations. Keep marketing and page templates (footers, FAQ, integrations, header variants) as editable RSX recipes in `apps/docs`, **not** as compiled modules in `ariadyne-primitives::blocks`. Curate structurally distinct layouts instead of cloning all 31 overlapping templates 1-for-1. Applications own authentication, network requests, navigation and data.

**Acceptance.** Link every layout to a working example. Assemble a login and dashboard in the independent app using the layout primitives. Check keyboard access, collapsed navigation and focus return, 390px touch layout, alternate themes, compact vs standard density, reduced motion and static fallbacks. Keep example actions local.

### 3. Public hooks

**Done (Phase 11E Wave 2).** Added `ariadyne_ui::hooks` ([hooks.rs](../crates/ariadyne-foundation/src/hooks.rs)) exporting `use_media_query` (also replacing inline `matchMedia` in [tabs.rs](../crates/ariadyne-primitives/src/ui/tabs.rs)), `use_clipboard` (`ClipboardStatus`, `ClipboardHandle`, backed by `clipboard::copy_text`), and `use_press_hold` (`PressHoldState`, `PressHoldCore`, `PressHoldHandle`), all SSR-safe with cleanup on drop. Added the task-oriented 23-hook index with live playgrounds at `/hooks` ([hooks.rs](../apps/docs/src/pages/hooks.rs)) and closed all 5 missing block tier tests (`dashboard`, `form_wizard`, `login`, `order`, `virtual_table`) so [api-ledger.mjs](../tools/api-ledger.mjs) reports `196/196` catalog entries covered (`0` missing).

ARIADYNE already exports 25+ `use_*` hooks, and [tabs.rs](../crates/ariadyne-primitives/src/ui/tabs.rs) already implements inline `matchMedia` cleanup. Add a task-oriented hooks index with imports, minimum features, target support, lifetime and cleanup. Reconcile [all nine topics](RUST_UI_ARCHITECTURE.md#7-hooks-and-browser-integration). Prioritize clipboard results, configurable breakpoints and a shared `use_media_query` (refactoring `tabs.rs` to consume it), horizontal scrolling and cancellable press-and-hold. Document existing scroll locking and assess stable IDs across hydration. Evaluate parameter locks in the theme studio and history in the editor before generalizing them.

**Acceptance.** Show clipboard denial and reset, query changes and unmount, scroll boundaries, interrupted holds and nested lock release. Verify the server fallback and that remounting never doubles callbacks. Keep viewport size and touch capability independent.

### 4. Visual theme studio

**Done (Phase 11F Wave 1).** Added manual `serde_json::Value` codec ([portable.rs](../crates/ariadyne-foundation/src/theme/portable.rs), zero `serde` derive proc-macros) exporting `PORTABLE_THEME_VERSION`, `PortableThemeError`, `PortableThemePreset` (`from_theme_spec`, `to_json`, `from_json`, `to_theme_spec`, `to_presentation_preset`), and deterministic `export_theme_css`. Added `/theme-studio` ([theme_studio.rs](../apps/docs/src/pages/theme_studio.rs)) with live `ThemeScope` preview (real controls, `BarChart`, portaled `Dialog`), WCAG contrast diagnostics, generated CSS tab, and strict portable JSON import/export rejecting invalid or failing-contrast inputs without mutating the active theme or draft.

Build on [preset import and preview](EXPANSION.md#prioritized-follow-up) and the [theme resolver](../crates/ariadyne-foundation/src/theme/resolve.rs). Preview palette, typography, surfaces, density and motion on real controls, charts and a portaled dialog. Show contrast diagnostics. Export generated CSS for inspection and a versioned portable preset code for re-import.

**Dependency boundary.** [ariadyne-foundation/Cargo.toml](../crates/ariadyne-foundation/Cargo.toml) intentionally omits `serde` derive proc-macros (only `serde_json` is linked). Use a lightweight manual or `serde_json::Value` codec for the versioned portable preset format so root foundation compile times stay fast.

**Acceptance.** Round-trip the preset through a second app. Compare resolved roles, nested light and dark scopes, portal inheritance and chart colors. Reject malformed or unsupported inputs without replacing the current theme or losing a draft. Keep the checked Rust theme model authoritative.

### 5. Form state and validation

**Done (Phase 11F Wave 1).** Added non-macro typed form state engine ([form_state.rs](../crates/ariadyne-foundation/src/form_state.rs)) exporting `FormFieldSpec`, `FieldState`, `FormSubmitOutcome`, `FormState`, `FormHandle`, `use_form_state`, and SSR-safe `focus_first_invalid`. Preserves raw text verbatim (`"00123"`), distinguishes empty optional values (`None`), skips disabled fields, guards duplicate submissions, retains edits on rejected server saves, and is validated against `FormWizardShell` in [form_state.rs](../crates/ariadyne-ui/tests/tiers/primitives/form_state.rs).

Compose fields with reusable typed state for values, touched and dirty status, parsing, validation, server errors, reset and submit. Keep submission and persistence with the application. Keep v1 non-macro and validate it directly against the [form wizard](../crates/ariadyne-primitives/src/blocks/form_wizard.rs) and the 11A settings form before stabilizing. Defer general form generation pending a concrete need.

**Acceptance.** Complete a two-step form, preserve `00123` as text and distinguish empty optional values. Return from a rejected save with edits intact, error messages associated with their fields and focus on the first invalid field. Verify reset, disabled fields and duplicate-submit handling.

### 6. Editable Data Grid

**Done (Phase 11F Wave 2).** Kept `DataTable` for record listings and added a non-generic opt-in `EditableDataGrid` in a dedicated feature-free internal workspace crate ([crates/ariadyne-grid](../crates/ariadyne-grid)) behind `ariadyne-ui`'s opt-in `grid` feature (`grid = ["primitives", "dep:ariadyne-grid"]`, excluded from `primitives`, `core`, and default `full`). Split plain CSS lives in [editable-grid.base.css](../crates/ariadyne-ui/styles/editable-grid.base.css) (`@layer ariadyne-base`) and [editable-grid.css](../crates/ariadyne-ui/styles/editable-grid.css) (`@layer cojeev-states`), emitted exclusively as opt-in `ariadyne-grid.css` / `ariadyne-grid-embedded.css` (zero changes to `ariadyne.css`, `ariadyne-primitives*.css`, or `ariadyne-organisms.css`). Live showcase at `/docs/editable-grid` ([editable_grid_guide.rs](../apps/docs/src/examples/editable_grid_guide.rs)) exercises 1,000 rows × 16 columns with SSR tier tests ([editable_grid.rs](../crates/ariadyne-ui/tests/tiers/grid/editable_grid.rs)) and Playwright coverage ([phase11f_wave2.test.mjs](../tools/perf/test/phase11f_wave2.test.mjs)).

**Verified acceptance & measurements (`phase11f_wave2.test.mjs`, `dev-web` bundle; release Wasm optimized with `wasm-opt version 134 -Oz`):**
- **Virtualization & pinning:** 1,001 `aria-rowcount` × 16 cols renders **`13×8 = 104` DOM cells** on desktop (`1280×900`, `0.65%` of 16,000 logical cells) and **`78` DOM cells** on mobile touch (`390×844`, zero horizontal overflow); `pinnedLeftDriftPx: 0`, `pinnedRightDriftPx: 0` at `scrollLeft: 400`.
- **Interaction & latency:** keyboard nav `[46.31, 7.06, 49.58, 9.41] ms` (avg **`28.09 ms`**, max `49.58 ms`); non-drag range selection via `Shift+Arrow` (`4` cells) and Extend toggle button without Shift (`4` cells, returning focus to active cell), plus pointer drag (`4` cells); contextual action `copy-tsv` verified; inline edit (`F2` / double-click, `Escape` cancel, rejected `"-5"` keeping draft + `aria-invalid="true"` + `role="alert"`, valid `"777"` commit latency **`29.08 ms`**); sort, mid-scroll (`scrollTop: 19666`, edited row virtualized out), and jump-back preserve focus and value against stable `data-row-id`.
- **Release bundle sizes & zero core cost (`wasm-opt -Oz`):**
  - `primitives-minimal`: `703,256 B` raw / `304,315 B` gz9 → **`702,090 B` `-Oz` / `303,893 B` `-Oz` gz9** (`−6 B` raw / `−2 B` gz9 vs Wave 1 `703,262` / `304,317 B`); CSS `466,693 B` (`68,702 B` gz9, **`0 B` delta**).
  - `core-minimal`: `697,699 B` raw / `302,592 B` gz9 → **`696,546 B` `-Oz` / `302,107 B` `-Oz` gz9** (`+4 B` raw / `−11 B` gz9 vs Wave 1 `697,695` / `302,603 B`); CSS `562,910 B` (`84,314 B` gz9, **`0 B` delta**).
  - `primitives-icon`: `740,165 B` raw → **`738,933 B` `-Oz` / `318,971 B` `-Oz` gz9**; `organisms-composition`: `1,313,473 B` raw → **`1,311,496 B` `-Oz` / `525,428 B` `-Oz` gz9**; `primitives-blocks-login`: `855,900 B` raw → **`854,539 B` `-Oz` / `361,451 B` `-Oz` gz9**.
  - Isolated `grid-minimal` consumer (`features = ["grid"]`, `EditableDataGrid` only): `582,303 B` raw / `241,403 B` gz9 → **`581,479 B` `-Oz` / `241,292 B` `-Oz` gz9** (`−120,611 B` `-Oz` / `−62,601 B` `-Oz` gz9 smaller than `primitives-minimal` because it omits `Button`/`Input`/morph paint); dx-bundled `ariadyne-grid.css`: **`+8,257 B` raw / `+1,696 B` gz9** (source `ariadyne-grid.css` `9,499 B` / `1,833 B` gz9; `ariadyne-grid-embedded.css` `9,676 B` / `1,839 B` gz9).

Keep `DataTable` for record listings. Evaluate the [virtual table](../crates/ariadyne-primitives/src/blocks/virtual_table.rs) for a separate grid with stable row and column IDs, pinned columns, row and column virtualization, range and drag selection, cell editing and contextual actions. Keep the application in control of commits.

**Crate boundary ([ADR-002](adr/ADR-002-internal-tier-subcrates.md)).** Any graduated editable grid lives behind a dedicated opt-in internal crate/feature (for example, `grid`, excluded from `primitives` and `core`) or a separate companion crate so minimal and `core` consumers pay zero compile or Wasm cost.

**Acceptance.** Select a range without dragging, edit, cancel, commit, sort and scroll an edited row out of view and back. Check focus and selection against record IDs, pinned alignment and rejected edits. Measure input latency, rendered cells and memory on a representative dataset with keyboard and touch.

### 7. Toolbar, Bottom Nav, hold confirmation and conditional Input Phone

**Done (Phase 11F Wave 1).** Added `Toolbar` (`ToolbarOrientation`, `ToolbarGroup`, `ToolbarButton`, `ToolbarToggle`, `ToolbarSeparator`), `BottomNav` (`BottomNavItem` with `env(safe-area-inset-bottom)` and `44×44` targets), and `HoldButton` (reusing `use_press_hold`, with optional non-timed `instant_label` confirm button and reduced-motion support) in `ariadyne-primitives` with compact plain CSS (`+587 B` CSS gz9 combined), tier tests (`199/199` catalog tier tests covered, `0` missing in [api-ledger.mjs](../tools/api-ledger.mjs)), and inline docs guides. `InputPhone` remains intentionally deferred.

Measured `just wasm-budget --json` (release, post-11F Wave 1 vs 11E `f02f0f5c`): `primitives-minimal` `703,262 B` raw (`+750 B`) / `304,317 B` gz9 (`+220 B`) / CSS `466,693 B` (`68,702 B` gz9, `+587 B`); `core-minimal` `697,695 B` raw (`+749 B`) / `302,603 B` gz9 (`+145 B`) / CSS `562,910 B` (`84,314 B` gz9, `+587 B`); `primitives-icon` `740,185 B` (`319,276 B` gz9); `organisms-composition` `1,313,469 B` (`525,984 B` gz9); `primitives-blocks-login` `855,906 B` (`361,968 B` gz9).

| Control | Tier / status | Acceptance in a consuming app |
| --- | --- | --- |
| Toolbar | `primitives` | A named group supports orientation-aware arrow navigation, skips disabled items and exposes toggle state. |
| Bottom Nav | `primitives` | Links identify the current page and remain reachable with touch, keyboard, narrow screens and safe-area insets. |
| Hold confirmation | `primitives` | Reuse the press-and-hold hook. Show progress, cancel on interruption and activate once. Provide a keyboard path and an alternative without a timed hold. Respect reduced motion. |
| Input Phone | **Conditional / deferred** | Matching [RUST_UI_ARCHITECTURE.md](RUST_UI_ARCHITECTURE.md#the-23-rustui-names-without-an-exact-ariadyne-slug), build only if international entry is a target. Prefer caller-supplied or explicitly governed numbering metadata over bundling telecom tables, label country choices with accessible text rather than emoji flags, preserve the editable value and distinguish formatting from validation. |

### 8. Visual workflow editor

**Graduated (`v0.2.0`, opt-in crate & feature).** Extracted from `apps/docs/src/workflow_editor/` into a dedicated feature-free internal workspace crate ([crates/ariadyne-workflow-editor](../crates/ariadyne-workflow-editor)) behind `ariadyne-ui`'s opt-in `workflow-editor` feature (`workflow-editor = ["primitives", "dep:ariadyne-workflow-editor"]`, strictly excluded from `primitives`, `core`, and default `full`). Split plain CSS lives in [workflow-editor.base.css](../crates/ariadyne-ui/styles/workflow-editor.base.css) (`@layer ariadyne-base`) and [workflow-editor.css](../crates/ariadyne-ui/styles/workflow-editor.css) (`@layer cojeev-states`), emitted exclusively as opt-in `ariadyne-workflow-editor.css` / `ariadyne-workflow-editor-embedded.css` (`0 B` delta on default/primitives/core CSS bundles). Supports optional controlled `graph: Option<Signal<WorkflowGraph>>`, `initial_graph`, `on_change`, `show_header`, `show_snapshot_panel`, `title`, `subtitle`, `aria_label`, `class`, forwarded `attributes`, and unique per-instance IDs via `use_instance_id`. Docs host both the full-page `/workflow-editor` playground ([workflow_editor.rs](../apps/docs/src/workflow_editor.rs)) and catalog guide `/docs/workflow-editor` ([workflow_editor_guide.rs](../apps/docs/src/examples/workflow_editor_guide.rs)), with SSR tier tests ([workflow_editor.rs](../crates/ariadyne-ui/tests/tiers/workflow_editor/workflow_editor.rs)), `doc_snippets`, and `public_api_surface` coverage (`201/201` catalog tier tests, `0` missing).

**Verified acceptance & measurements (`phase11f_wave2.test.mjs`, release Wasm optimized with `wasm-opt version 134 -Oz`):**
- **Acceptance & accessibility:** pointer + keyboard (`"2"`) node creation, Arrow + `Shift+Arrow` move and pointer drag `(+60, +30)`, valid matching-type port connection (`node-1:event->node-6:event`), invalid typed rejection (`node-1:event(trigger-event)->node-2:record-in(data-record)`, `role="alert"` without changing edge count), atomic delete + undo/redo/undo (`node-1` + `["edge-1","edge-4"]` restored with exact IDs), v1 JSON snapshot export/mutate/reload + invalid snapshot rejection, shortcut isolation (`"123"` + `Backspace` inside `wf-ed-label-input`), polite live status (`role="status"`, `aria-live="polite"`), accessible edge list, and mobile touch (`390×844`, `scrollWidth: 390`, zero horizontal overflow).
- **Interaction latency:** add via click **`45.52 ms`**, add via key **`17.22 ms`**, undo **`46.29 ms`**, redo **`47.13 ms`**.
- **Release bundle sizes & zero core cost (`wasm-opt version 134 -Oz`, `v0.2.0` 11-crate workspace):**
  - `primitives-minimal`: `703,265 B` raw / `304,330 B` gz9 → **`702,099 B` `-Oz` / `303,903 B` `-Oz` gz9** (`+9 B` raw / `+10 B` gz9 `-Oz` vs Wave 2); CSS `466,693 B` (`68,702 B` gz9, **`0 B` delta**).
  - `core-minimal`: `697,706 B` raw / `302,602 B` gz9 → **`696,553 B` `-Oz` / `302,121 B` `-Oz` gz9** (`+7 B` raw / `+14 B` gz9 `-Oz` vs Wave 2); CSS `562,910 B` (`84,314 B` gz9, **`0 B` delta**).
  - `primitives-icon`: `740,178 B` raw → **`738,946 B` `-Oz` / `318,990 B` `-Oz` gz9**; `organisms-composition`: `1,313,477 B` raw → **`1,311,500 B` `-Oz` / `525,427 B` `-Oz` gz9**; `primitives-blocks-login`: `855,923 B` raw → **`854,562 B` `-Oz` / `361,484 B` `-Oz` gz9**.
  - Isolated `workflow-editor-minimal` consumer (`features = ["workflow-editor"]`, `AriadyneStyles {}` + `WorkflowEditor {}`): `1,055,844 B` raw / `422,684 B` gz9 → **`1,053,164 B` `-Oz` / `421,752 B` `-Oz` gz9** (`+351,065 B` `-Oz` / `+117,849 B` `-Oz` gz9 over `primitives-minimal`, including `Card`/`Badge`/`Alert`/`Input`/`Textarea`/`Separator`/layout controls and manual `serde_json::Value` codec); dx-bundled `ariadyne-workflow-editor.css`: **`+7,936 B` raw / `+1,808 B` gz9** (source `ariadyne-workflow-editor.css` `9,708 B` / `2,004 B` gz9; `ariadyne-workflow-editor-embedded.css` `9,878 B` / `2,051 B` gz9).

Prototype one local automation builder with nodes, edges, selection, movement, connection rules, snapshots and undo/redo. Keep graph editing separate from the [existing application workflows](RUST_UI_ARCHITECTURE.md#8-blocks-charts-and-workflows). The prototype edits data only.

**Crate boundary ([ADR-002](adr/ADR-002-internal-tier-subcrates.md)).** If graduated to a public API, place it behind a dedicated opt-in internal crate/feature (excluded from `primitives` and `core`) or a separate companion crate.

**Acceptance.** Create and connect nodes with pointer and keyboard, reject an invalid connection, undo and redo a deletion, then reload a snapshot and verify stable identities. Keep editor shortcuts local. Record accessibility, interaction cost and incremental bundle size before deciding whether to expose a public API.

### Evidence for broader claims

Follow [D9 and D19](PLAN.md#decisions) for responsive web and performance. Track desktop and native mobile packaging as a separate feasibility question. Require a packaged build and device checks before advertising platform support. Relative runtime performance remains unknown. A comparison needs equivalent apps, data, release settings and hardware, with repeated startup, payload and interaction measurements.
