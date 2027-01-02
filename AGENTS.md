# Repository guidance

**ADRs:** yes — `docs/adr/` ([how to write one](docs/adr/AGENTS.md))

## Commands

Prepend `export PATH="$HOME/.cargo/bin:$PATH"` in non-login shells (`just` lives at `$HOME/.cargo/bin/just`).

- `just check` — fmt, CSS/token checks, native + `wasm32` Clippy (`-D warnings`), workspace tests, and rustdoc (`-D warnings`)
- `just check-features` — verify all 9 feature tiers including opt-in `grid` and `workflow-editor` (`native` + `wasm32`, including `--test public_api_surface`)
- `just check-snippets` — compile-check RSX doc snippets across feature tiers
- `just css` — regenerate `crates/ariadyne-ui/assets/ariadyne*.css` after editing `styles/` or `tools/css.py`
- `just smoke --dev desktop` — build and Playwright-smoke the docs site
- `just wasm-budget --json` — measure release raw/gz9 Wasm & CSS bundle sizes across minimal consumers

## Workspace layout

- `crates/ariadyne-ui` — public facade re-exporting 7 default feature tiers (`primitives`, `organisms`, `core`, `overlays`, `charts`, `effects`, `webgl`) plus opt-in `grid` and `workflow-editor` (9 total, excluded from `primitives`/`core`/`full`)
- `crates/ariadyne-{attributes,foundation,primitives,organisms,overlays,charts,effects,webgl,grid,workflow-editor}` — acyclic feature-free internal tier subcrates (ADR-002; `grid` and `workflow-editor` opt-in)
- `apps/{docs,docs-embed,gallery}` — Dioxus docs SPA, isolated iframe embed app, and specimen gallery
- `tools/` — CSS generator (`css.py`), docs bundler (`docs-build.mjs`), provenance verifier (`build-provenance.mjs`), and consumer harness (`consumer-check.mjs`)

## Documentation map

- Architecture & port decisions: `docs/PLAN.md` (numbered `D1–D21`; new decisions live in `docs/adr/`)
- Active roadmap & Phase 11 ledger: `docs/PHASE_11.md`
- Coding standards & CSS/Rust conventions: `docs/CODING_STANDARDS.md`
- Local verification & build workflow: `docs/DEVELOPER_WORKFLOW.md`
- API migration & theme catalog: `docs/API_MIGRATION.md`

## Component & docs page authoring (dogfooding rule)

- **Always load `.agents/skills/ariadyne-authoring/SKILL.md`** before creating or refreshing any library component, block, opt-in crate, or docs/studio page.
- **Dogfood Ariadyne components & motion:** Never use raw `<button>`, `<input>`, `<select>`, `<textarea>`, `<svg>`, or Unicode glyphs where Ariadyne primitives (`Button`, `Input`, `Select`, `Slider`, `ButtonGroup`, `Toolbar`, `Sheet`, `AnimatedIcon`, `ShapeArtwork`, `PatternBackground`) fit. Wire `use_morph` (and register `.v-*` classes in `crates/ariadyne-foundation/src/motion/browser/category.rs`), `use_flow_group` / `use_flow_press`, and `use_choreography` / reduced-motion guards on new interactive components.
- **Docs layout & stage contrast:** Keep all docs, guide, and studio routes inside `#[layout(DocsLayout)]` (only `/` Landing stays standalone), and always render live demos/specimens on recessed `--v-canvas` mats so `--v-paper` components never blend into the background in Light or Dark mode.
**Touches:** `crates/ariadyne-*/src/`, `crates/ariadyne-ui/styles/`, `apps/docs/src/`

## Theme engine invariants

- Overriding `ChartPaletteSpec.categorical`, dark `--v-paper`, or `--chart-positive` requires explicitly pinning `sequential` and `diverging` ramps when those scales must stay independent (`crates/ariadyne-foundation/src/theme/resolve.rs`).
- Changing decorative `ThemeVariant.accents` without pinning `ThemeVariant.semantics` mutates `--status-*`, `--v-market-*`, and `--v-exec-*` via `default_semantics()`; pin `SemanticSeeds` when status, market, and execution roles must stay unchanged.
**Touches:** `crates/ariadyne-foundation/src/theme/presets.rs`, `crates/ariadyne-foundation/src/theme/resolve.rs`

## Integration test Clippy rule

- `clippy.toml` (`allow-unwrap-in-tests = true`) exempts `#[test]` functions and `#[cfg(test)]` modules, not non-`#[test]` helper functions in `tests/tiers/**/*.rs`; avoid `.unwrap()`/`.expect()` in integration-test helpers so `just check` passes `-D clippy::unwrap-used`.
**Touches:** `crates/ariadyne-ui/tests/tiers/`, `clippy.toml`

## Feature-tier API surface

- Keep `ariadyne-ui` re-exports and `crates/ariadyne-ui/tests/public_api_surface.rs` aligned with the exact 9 feature tiers (`primitives`, `organisms`, `core`, `overlays`, `charts`, `effects`, `webgl`, opt-in `grid`, opt-in `workflow-editor`), and run `just check-features` (which compiles `--test public_api_surface` per tier) whenever changing public exports or feature gates.
**Touches:** `crates/ariadyne-ui/src/`, `crates/ariadyne-ui/tests/public_api_surface.rs`

## CSS bundle pipeline

- Editing or adding CSS under `crates/ariadyne-ui/styles/` requires updating `styles/order.txt` and `TIER_STEMS` in `tools/css.py` for new stems, then running `just css` to regenerate `crates/ariadyne-ui/assets/ariadyne*.css`. Never hand-edit generated asset bundles.
**Touches:** `crates/ariadyne-ui/styles/`, `crates/ariadyne-ui/assets/`, `tools/css.py`

## Docs catalog & Dioxus SSR quirks

- Adding components, extensions, or inline guides to `apps/docs` affects parity assertions in `apps/docs/src/tests.rs` and `docs/inventory.json`; update them together.
- Serialize `data-*` boolean attributes as `"true"` / `"false"` strings (raw Rust booleans render unquoted in Dioxus SSR), and note Dioxus SSR (`askama_escape`) encodes `"` as `&#34;` rather than `&quot;`.
**Touches:** `apps/docs/src/tests.rs`, `crates/ariadyne-primitives/src/ui/`

## Build provenance & `dev-web` profile

- Keep `strip = "none"` in `[profile.dev-web]` (`strip = true` strips `__wasm_bindgen_unstable` under `dx 0.7.10` + LLVM 23 in external consumers).
- Never let `.git/` or `target/` paths enter `tools/build-provenance.mjs` dep-info tracking (symbolic `refs/heads/main` vs detached-HEAD checkouts break Pages artifact verification).
**Touches:** `Cargo.toml`, `tools/build-provenance.mjs`, `apps/docs/build.rs`
