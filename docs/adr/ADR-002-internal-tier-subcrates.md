# ADR-002: Split monolithic `ariadyne-ui` into acyclic feature-free internal tier subcrates

**Status:** Accepted
**Date:** 2027-01-01
**Touches:** `Cargo.toml`, `crates/ariadyne-ui/Cargo.toml`, `crates/ariadyne-ui/src/`, `tools/css.py`, `tools/build-provenance.mjs`

## Context

Previously, all 281 Rust source files (~151k LOC) lived inside a single `crates/ariadyne-ui` crate gated by six Cargo feature tiers (`primitives`, `organisms`, `overlays`, `charts`, `effects`, `webgl`) plus `core` and `full`. Because Cargo hashes a crate per active feature set, `just check-features` (14 native + `wasm32` feature checks), `just check-snippets`, and workspace builds repeatedly compiled the same modules under different feature fingerprints and serialized codegen inside one monolithic crate (~152 s `just check`, ~103 s `just check-features`, ~255 s combined on a shared `button.rs` body edit).

## Decision

Extract seven internal workspace crates behind the unchanged `ariadyne-ui` public facade (implemented in commits `bb7763c5..3ea7dba3`):

- `crates/ariadyne-foundation` (theme engine, surface geometry, positioning, motion runtime, shared hooks; only `morph-metrics` feature).
- Six feature-free UI tier crates matching the public Cargo feature DAG: `ariadyne-primitives` (UI primitives + `blocks`), `ariadyne-organisms`, `ariadyne-overlays`, `ariadyne-effects`, `ariadyne-charts`, and `ariadyne-webgl` (owning the 13 `web-sys/WebGl*` + `ImageBitmap` features).
- Retain `crates/ariadyne-ui` as a thin ~233-LOC facade (`lib.rs`, `styles.rs`, `ui/mod.rs`) that re-exports all public modules, types, and `blocks`, keeps all public Cargo feature names unchanged, and retains `assets/`, `styles/`, and `tests/` so `manganis::asset!()` paths and integration test harnesses remain stable.
- Set `[lib] doc = false` and `[lib] doctest = false` on the seven internal crates so `cargo doc --workspace --no-deps` documents the complete inlined public API once through `ariadyne-ui` (and apps) with `-D warnings` rather than eight times.
- Scan `crates/ariadyne-*/src/` across AST guards (`hook_order.rs`, `event_downcast.rs`), `tools/css.py`, `tools/quick.mjs`, `tools/build-provenance.mjs`, and `apps/docs/build.rs`.

## Ruled out

- **Moving `styles.rs`, `styles/`, or `assets/` out of `crates/ariadyne-ui`:** Ruled out because `manganis::asset!()` embeds literal crate-relative paths and downstream CSS bundling/provenance assumes `crates/ariadyne-ui/assets/`.
- **Splitting `icon/data.rs` (1,722 icons) behind Cargo features:** Ruled out after minimal-consumer release DCE probes showed fat LTO already dead-strips unused icons (`primitives-icon` +19.3 KB gz9 vs `icons::ALL` +143.2 KB gz9).
- **Keeping `[lib] doc = true` on internal subcrates:** Ruled out because `cargo doc --workspace` ran eight `rustdoc` passes (inlining every re-exported item a second time in `ariadyne-ui`), inflating `native-doc` to 92.4 s vs 50.6 s cold / 43.5 s warm.

## Consequences

- Matched edit latency dropped from ~152 s `just check` / ~103 s `just check-features` (~255 s combined) to **111.09 s / 40.28 s (151.36 s, −40.6%)** on a shared `button.rs` edit and **74.89 s / 2.98 s (77.87 s, −69.5%)** on a leaf-tier `bar_chart.rs` edit.
- Release minimal-consumer Wasm sizes stayed within LTO parity (`just wasm-budget --json`).
- Any cross-tier internal helper needed by a downstream tier crate must be bridged explicitly via `#[doc(hidden)] pub mod __internal` (never by widening public glob re-exports in `ui/mod.rs`), and tooling that tracks library sources must match `crates/ariadyne-*/src/` rather than hardcoding `crates/ariadyne-ui/src/`.
