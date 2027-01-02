# ADR-004: Opt-in feature-tier crates excluded from default bundles

**Status:** Accepted
**Date:** 2027-01-01
**Touches:** `Cargo.toml`, `crates/ariadyne-grid/`, `crates/ariadyne-workflow-editor/`, `crates/ariadyne-ui/Cargo.toml`, `crates/ariadyne-ui/src/styles.rs`, `crates/ariadyne-ui/src/ui/mod.rs`, `tools/css.py`, `tools/build-provenance.mjs`, `tools/api-ledger.mjs`, `tools/quick.mjs`, `tools/check-displayed-snippets.sh`

## Context

Under [ADR-002](ADR-002-internal-tier-subcrates.md) and [ADR-003](ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md), the workspace consisted of 9 crates with 7 additive feature tiers (`primitives`, `organisms`, `core`, `overlays`, `charts`, `effects`, `webgl`) included in default `full` and in `crates/ariadyne-ui/assets/ariadyne.css`. Phase 11F added two heavier application-level builders — an editable virtualized data grid (`EditableDataGrid`) and a typed DAG workflow graph builder (`WorkflowEditor`, graduated for `v0.2.0`) — that minimal and `core` consumers should not compile, download, or pay CSS weight for unless requested explicitly.

## Decision

Keep opt-in builders in feature-free internal workspace crates strictly excluded from `primitives`, `core`, and default `full`:

- **Crates & features:** `crates/ariadyne-grid` behind `grid = ["primitives", "dep:ariadyne-grid"]` and `crates/ariadyne-workflow-editor` behind `workflow-editor = ["primitives", "dep:ariadyne-workflow-editor"]`, bringing the workspace to **11 crates** and **9 feature tiers**.
- **Facade re-exports:** Re-export opt-in UI modules from `crates/ariadyne-ui/src/ui/mod.rs` under matching `#[cfg(feature = "...")]` gates and pin every exported item in `crates/ariadyne-ui/tests/public_api_surface.rs`.
- **Opt-in CSS bundles:** Register opt-in stems in both `TIER_STEMS` and `OPT_IN_TIERS` in `tools/css.py`. `just css` excludes `OPT_IN_TIERS` from `ariadyne.css` and `ariadyne-embedded.css`, emitting standalone `ariadyne-<tier>.css` and `ariadyne-<tier>-embedded.css` bundles mounted via runtime `document::Stylesheet` (never `with_static_head(true)`).
- **Zero-cost stylesheet gating:** Gate `AriadyneStyles` in `crates/ariadyne-ui/src/styles.rs` with compile-time `#[cfg(...)]` arms rather than `if cfg!(feature = ...)` inside `rsx!` so minimal consumers incur zero CSS delta and no dynamic-slot Wasm overhead.
- **Hyphen-safe tooling & parity guard:** Match hyphenated tier names (`[\w-]+`, `[a-z-]+`, `replaceAll("-", "_")`) across `tools/build-provenance.mjs`, `tools/api-ledger.mjs`, and `tools/quick.mjs`, and assert tier-list parity across `justfile`, `.github/workflows/ci.yml`, `tools/check-displayed-snippets.sh`, and `tools/css.py` in `tools/perf/test/mirror_preflight.test.mjs`.
- **Release order:** Keep `publish = false` for Git tag `v0.2.0`; a future crates.io release publishes **11** workspace crates in topological order (`ariadyne-attributes` → `ariadyne-foundation` → `ariadyne-primitives` → `ariadyne-organisms` → `ariadyne-overlays` → `ariadyne-effects` → `ariadyne-charts` → `ariadyne-webgl` → `ariadyne-grid` → `ariadyne-workflow-editor` → `ariadyne-ui`).

## Ruled out

- **Including `grid` or `workflow-editor` in `default = ["full"]` or `ariadyne.css`:** Ruled out because it increases compile time, CSS size, and Wasm payload for consumers that only need standard controls and record tables.
- **Keeping `WorkflowEditor` docs-only in `apps/docs`:** Ruled out when external reusability was prioritized for `v0.2.0`.
- **Runtime `if cfg!(feature = ...)` slots in `AriadyneStyles`:** Ruled out after `just wasm-budget --json` measured `+69 B` raw Wasm overhead on `primitives-minimal` / `core-minimal`.

## Consequences

- `primitives-minimal` and `core-minimal` remain at **`0 B` CSS delta** (`466,693 B` / `68,702 B` gz9 and `562,910 B` / `84,314 B` gz9) and noise-floor Wasm delta (`+9 B` / `+7 B` raw at `v0.2.0`, `wasm-opt version 134 -Oz`).
- Opt-in consumers pay only for what they enable: `grid-minimal` (`581,479 B` `-Oz` / `241,292 B` gz9; `+8,257 B` raw / `+1,696 B` gz9 bundled CSS) and `workflow-editor-minimal` (`1,053,164 B` `-Oz` / `421,752 B` gz9; `+7,936 B` raw / `+1,808 B` gz9 bundled CSS).
- `just check-features`, `just check-snippets`, and CI cover all 9 feature tiers (and `just check-tools` prevents silent drift between `justfile` and CI).
- Accepted `ADR-002` and `ADR-003` remain unchanged as historical records of the 9-crate split and `dioxus-primitives` removal.
